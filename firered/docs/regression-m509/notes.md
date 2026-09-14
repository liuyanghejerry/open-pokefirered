# M509 — 带文面的邮件读信屏进 visual oracle（第 18 个场景）

M507 把读信屏（`messageExists` FALSE，只有信纸）注册成场景；M508 做出了写信屏。
这轮把两者合起来：一封**真写过文面**的邮件，两侧各用自己的写信流程造出来，
比对图相同的读信屏（`messageExists` TRUE，正文 + `From <名>`）。

## 原作依据

- 读信屏两条支：背包 CHECK 走 `CB2_CheckMail` → `ReadMail(…, FALSE)`
  （src/item_use.c:245-250，只有信纸，M507 场景）；**队伍页 MAIL → READ** 走
  `CB2_ReadHeldMail` → `ReadMail(&gSaveBlock1Ptr->mail[mon->mail], …, 1)`
  （src/party_menu.c:3628-3637）——`messageExists` TRUE 才会
  `BufferMailMessage` + `AddMailMessagePrinters`（src/mail.c:576-585）印正文与
  `From <playerName>`。本场景走这条。
- 写信屏（M508 已做）：`Task_ChooseMonToGiveItem` → 邮件时 `GiveItemToMon` +
  `Task_WriteMailToGiveMonAfterText` → `CB2_WriteMailToGiveMon`
  （src/party_menu.c:3513-3543）→ `DoEasyChatScreen(EASY_CHAT_TYPE_MAIL,
  gSaveBlock1Ptr->mail[id].words, CB2_ReturnToPartyMenuFromWritingMail)`
  （src/easy_chat_2.c:108）；确认时 `gSpecialVar_Result = HasECMessageChanged()`
  （src/easy_chat_2.c:1053-1063），真要写过才算数。
- 词列表的**显示顺序**：`GetUnlockedWordsInECGroup`（src/easy_chat.c）遍历词表数组
  但交出去的是 `EC_WORD(group, wordInfo[i].alphabeticalOrder)`，而 EC 下标又解析回
  该编号的数组项——净效果是**按 `alphabeticalOrder` 置换后的顺序**（TRAINER 组显示为
  BAG / CENTER / EGG / ENCYCLOPEDIA / …，与真机帧一致）。M509 顺手把端口的词序照此
  修正（M508 之前是词表顺序）。

## 两侧各怎么造出这封邮件

**ROM 侧：真的用 ROM 自己的写信屏写一封**（不是注入文面——理由：注入要同时改
`Mail.words` 与 BoxPokemon 里**加密**的持有道具字段，还要对 `MON_DATA_MAIL` 编号；
写信流程是纯输入驱动、只依赖 savestate，且与端口侧的流程同构，比对的是同一个行为）。

一次性 setup 驱动（`rom_setup_states` 末尾）从 battle 的 savestate 起：
打完整场对手战 → START → POKéMON（队伍页）→ `bag_item 121 1`（M507 的袋内 fixture，
把 ORANGE MAIL 塞进 ITEMS 袋）→ B → START 菜单 → BAG → A（袋页）→ A（A 菜单）→
DOWN（GIVE）→ A（选人）→ A（交给 CHARMANDER，EASY CHAT 打开）→ A（分组列表）→
RIGHT（POKéMON → TRAINER）→ A（词列表）→ A（把首个显示词 "BAG" 放进第一格）→
START → A（YES，`HasECMessageChanged` 为真）→ 队伍页 → MAIL → READ →
**存成 `states/mail_text.ss1`**（该 savestate 就停在读信屏上）。
场景本身只 `load` + 等淡入 + 抓帧 + 30 帧后的稳定性帧（两帧逐像素相等，已核）。

**Rust 侧：用本端口自己的写信屏写同一封**（同样不注入存档字段）：`set_name player
AAAAAAA`（对齐 savestate 的玩家名，读信屏会印 `From AAAAAAA`）→ warp 到卧室 →
`give_pokemon CHARMANDER Lv5` + `give_item ORANGE_MAIL 1` → START → BAG → A → A →
DOWN（GIVE）→ A → A（此刻 `mode = chat`）→ A（分组列表）→ **按 `debug_state` 的
`chat.group` 自适应走到 TRAINER**（端口此刻没有图鉴条目，列表从 TRAINER 起；
ROM 侧有条目所以多一个 POKéMON，驱动因此查状态而不是死记方向键）→ A →
**断言 `chat.word == "BAG"`**（与 ROM 侧同一个词）→ A（落格）→ START → A（YES）→
回袋页 → B → START 菜单光标走到 POKéMON → A（队伍页）→ A（动作窗）→ DOWN（MAIL）→
A（READ/TAKE/CANCEL）→ A（READ）→ `wait(screen=mail)` → 抓帧。

## 比对结果

`python3 firered/scripts/visual_oracle.py --output /tmp/m509-vo2`：

| 场景 | 差 |
|---|---|
| **mail_read_text（新，第 18 个）** | **0px（0.0000%）offset=[0,0]** |
| 其余十六个（bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_moves / battle_sendout / menu_start / bag_open / mail_read / field_party / field_party_menu / summary_info / summary_skills / summary_moves / summary_moves_info） | **0px** |
| summary_flip | 26px（0.0677%）—— 与既有记录一致 |

- 场景数 17 → **18**；`calibration_ok: true`（ROM 自比 0、Rust 自比 0、8x8 注入检出
  64px，3/3）；整轮 87.6s；
- 证据：`report.json` + `cmp_mail_read_text.png`（ROM / 本端口 / 差分三联）+
  两侧原帧。

### 途中的一处回归（已修，记档）

把新场景塞进共享的 Rust 驱动后，三个战斗场景各差 **74px**（bbox
[191,79]-[221,105] = 敌方血条尾段）：新场景要花上千帧写信，而战斗场景的 RNG 流
（对手那只 SQUIRTLE 是开战时现滚的）**对帧数敏感**。修法照 `battle_intro` 的先例：
`mail_read_text` 与它一起列进"自带 server/save 的场景"（`own_run`），共享驱动里
不再跑它——之后三个战斗场景回到 0px。

## 缺口

- 场景只覆盖 ORANGE MAIL 的读信屏（`sGfxHeaders` 的 12 张里其余 11 张没进场景），
  也没有 BEAD/DREAM 那种"印持有者图标"的场景——ROM 侧要造的话得让持有者物种
  对上（BEAD/DREAM 才会画图标）；
- 读信屏的旧缺口照旧（TAKE 的 PC 邮件格 / MAILBOX 屏、图标两帧动画、联网规则）；
- 写信屏的旧缺口照旧（A-Z 键盘模式、模式窗与翻页键精灵、框展开与列表滚动动画、
  其余 EASY CHAT 类型）；
- ROM 侧的 fixture 仍是"setup 里 `bag_item` + 真写信"，因此 setup 时间变长
  （多约 1.3 万帧）；以后要更多"袋/队伍里有东西"的场景，值得把这段抽成可复用的
  setup 步骤；
- M508 目录里的截图是**修正词序前**抓的（词列表顺序当时是词表序），文字说明仍成立，
  但词序与本轮的实现不同，仅此差异。
