# M507 — 邮件读信屏进 visual oracle（第 17 个场景）

M506 把邮件读信屏做出来时，是与真机帧**手比**的 0px。这轮把它注册成 oracle 的
常驻场景，往后每轮回归自动比对。

## 原作依据

- 入口：`FieldUseFunc_Mail`（src/item_use.c:239）→ `CB2_CheckMail`（:245）→
  `ReadMail(&mail, CB2_BagMenuFromStartMenu, FALSE)`（:250）——`CB2_CheckMail` 只填
  了 `mail.itemId`，`messageExists` 是 FALSE，所以这一屏就是信纸本身；
- 屏幕：`sBgTemplates`（BG2 填信纸图 tile 1 的条纹场）+ `sWindowTemplates`
  （窗口 0 (24,32) 192x80、窗口 1 (120,120) 104x24，本屏 `FALSE` 时两块窗都不上
  图）；`ShowMailCB_WaitFadeIn` 16 帧淡入后 `ShowMailCB_WaitButton` 等按键 —— 等
  按键就是稳定态，正合 oracle 的"settled menu"要求；
- M506 已核实的另一半（窗口 `PIXEL_FILL(0)` 与信纸 tile index 0 都不上色、条纹场
  取 `sGenderPals`）见 `docs/regression-m506/notes.md`。

## 场景驱动方式

ROM 侧（`visual.lua` + `rom_mail_scene_lines`）：

1. **fixture 在 setup 里做，不在场景里做**。原版新游戏的袋子里没有邮件、真新镇也
   捡不到，所以一次性 setup 驱动结尾多一段：
   `load states/bedroom.ss1` → `bag_item 121 1` → `save states/mail.ss1`。
   `bag_item` 是 `visual.lua` 唯一写内存的命令（把 ITEMS 袋首格 = SaveBlock1 +
   0x310、global.h:778 写成 ITEM_ORANGE_MAIL），是调试端口 `give_item` 的 ROM 侧
   孪生；`gSaveBlock1Ptr` 从 `trace.lua` 验证过的槽位（03005008 / 0300500C，
   见 docs/DEBUG_PROTOCOL.md）里挑**通过合理性检查**的那个，挑不到就报错而不是乱
   写 EWRAM。场景运行时只 `load` savestate，本身全是输入。
2. 场景：`load states/mail.ss1` → START → A（背包页，该 savestate 的光标本就停在
   BAG，与 `bag_open` 同一个性质）→ A（CHECK/GIVE/TOSS/CANCEL）→ A（CHECK）→
   等淡入 → 抓帧 + 30 帧后再抓一张稳定性帧（两帧逐像素相等，已核）。

Rust 侧（`rust_scenes` 的 `mail_read` 分支）：

- 与 `bag_open` 一样自足：warp 到卧室 (6,7) → `give_item ORANGE_MAIL 1`
  （并 `get_bag` 断言它确实是 ITEMS 页第一行）→ START → 光标从顶走到 BAG
  （7 次 UP + 2 次 DOWN，`bag_open` 同一套走法）→ A（背包页）→ A（A 菜单）→
  A（CHECK）→ `wait(screen=mail)` → 多等 40 帧（本方 16 帧淡入的余量）→ 抓帧。

## 比对结果

`python3 firered/scripts/visual_oracle.py --output /tmp/m507-vo`（整轮 89.1s，
setup 稳定性 0px）：

| 场景 | 差 |
|---|---|
| **mail_read（新）** | **0px（0.0000%）offset=[0,0]** |
| 其余十五个（bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_moves / battle_sendout / menu_start / bag_open / field_party / field_party_menu / summary_info / summary_skills / summary_moves / summary_moves_info） | **0px** |
| summary_flip | 26px（0.0677%）—— 与 M465 起的记录一致，未受影响 |

- 场景数 16 → **17**；`calibration_ok: true`（ROM 自比 0、Rust 自比 0、8x8 注入
  检出 64px，3/3）；
- 证据：`report.json`（本轮全量）+ `cmp_mail_read.png`（ROM / 本端口 / 差分三联）
  + 两侧原帧 `rom_mail_read.png` / `ours_mail_read.png`。

## 顺手修掉的一处：空队伍读信

接场景时发现本端口的 `use_bag_item_on` 在**队伍为空**时直接回
"You have no POKéMON!"，而原作的 `FieldUseFunc_Mail` 根本不看队伍（oracle 的
ROM 侧 savestate 就是空队伍读信）。现在 MAIL 分支和 BERRY POUCH 一样提到队伍检查
之前（`use_bag_item_on_mon` 里那份重复的分支删掉了：能走到的调用点都不带邮件）。

## 缺口

- 场景只覆盖**背包读信**这一屏（原作的 `FALSE` 支）：队伍页 MAIL → READ 的
  `TRUE` 支（正文 9 个词 + `From <名>` + BEAD/DREAM 持有者图标）没有 oracle 场景
  ——要进场景得先让 ROM 侧有一封**带文面的**邮件（`EASY CHAT` 写信屏，端口还没
  做，M506 的那两屏是存档注入截的）；
- ROM 侧的 fixture 是"一次性 setup + savestate"，所以 `bag_item` 只在 setup 里跑；
  以后要更多"袋里有东西"的场景时，这段应该抽成可复用的 setup 步骤；
- 邮件图标的两帧动画、TAKE 的 PC 邮件格分支等 M506 记的缺口照旧。
