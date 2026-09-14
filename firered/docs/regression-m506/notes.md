# M506 — 邮件（MAIL）的读信 / 附信界面

M503/M505 把背包的 MAIL 行做成了 CHECK / GIVE / TOSS / CANCEL，但"读信"还只是
一行提示文字。这轮照 `src/mail.c` 的 `ReadMail` 把整屏做出来：信纸 + 文本 +
按键，并且**用真机帧把它钉死**（见下"原作帧"）。

## 原作

- 入口两条：
  - 背包：`FieldUseFunc_Mail`（src/item_use.c:239）→ `CB2_CheckMail`（:245）→
    `ReadMail(&mail, CB2_BagMenuFromStartMenu, FALSE)` —— 只填了 `itemId`，
    `messageExists` 是 **FALSE**：信纸之外什么都不画（`AddMailMessagePrinters`
    整个函数都在 `if (messageExists)` 里，src/mail.c:576-585），关屏回背包页；
  - 队伍页：`CursorCB_Mail`（src/party_menu.c:3616）打开 `sMailReadTakeWindowTemplate`
    （(19,13) 10x6 格 = (152,104) 80x48）的 READ / TAKE / CANCEL
    （`sPartyMenuAction_ReadTakeMailCancel`），页面行是 `gText_DoWhatWithMail`
    = "Do what with the MAIL?"；READ → `CursorCB_Read`（:3628）→
    `CB2_ReadHeldMail`（:3637）→ `ReadMail(&gSaveBlock1Ptr->mail[mon->mail],
    CB2_ReturnToPartyMenuFromReadingMail, **TRUE**)`，关屏后
    `CB2_ReturnToPartyMenuFromReadingMail` 重新 `InitPartyMenu(…, PARTY_MSG_DO_
    WHAT_WITH_MON, Task_TryCreateSelectionWindow, …)` —— 回来还是邮件窗。
- 屏幕结构（`sBgTemplates` / `sWindowTemplates` / `DoInitMailView`）：
  BG2 整屏填信纸图的 **tile 1**（`FillBgTilemapBufferRect_Palette0(2, 0x001, 0, 0,
  30, 20)`），BG1 是信纸的 32x20 地图（`CopyToBgTilemapBuffer(1, …, 0, 0x000)`），
  BG0 是两块文字窗：窗口 0 (3,4) 24x10 格 = (24,32) 192x80（正文）、窗口 1
  (15,15) 13x3 格 = (120,120) 104x24（`From <名>`）。文字属性
  `sTextColor[] = {0, 10, 11}`：**0 号色是透明**，10 号是字墨、11 号是描边，
  两者由每张信纸自己的 `textpals` 覆盖（`gPlttBufferUnfaded[BG_PLTT_ID(15)+10/
  +11]`）——所以 HARBOR / MECH / WOOD / BEAD / SHADOW 这五张（底色深）用白字，
  其余七张（底色浅）用深字，正是照各自书写区的明暗配的。
- 正文：`BufferMailMessage` + `ConvertEasyChatWordsToString(…, 2, 1)`——每行 2 个
  词、最后一行 1 个（`sLayout_5x2`），词之间一个空格、空词连空格都不落；打印在
  `messageLeft 8 / messageTop 3`，行距 16，**空行不推进 y**（src/mail.c:669-676）；
  署名在 `messageLeft` 对侧：每张信纸自己的 `nameX / nameY`
  （`sMessageLayouts_5x2`，src/mail.c:341-438），先印 `gText_From` = "From " 再
  紧接贴名字（宽度用 `GetStringWidth` 算）。
- BEAD / DREAM 两张还会画持有者的 32x32 图标：`CreateMonIcon_HandleDeoxys(iconId,
  SpriteCallbackDummy, 0x60, 0x80 /* BEAD */ 或 0x28, 0x80 /* DREAM */, …)`
  （src/mail.c:598-606），只在 `MailSpeciesToSpecies` 合法时。
- 按键/淡入淡出：`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`
  16 帧淡入 → `ShowMailCB_WaitButton` 收 A/B（`JOY_NEW(A_BUTTON | B_BUTTON)`）
  → 16 帧淡出 → `ShowMailCB_Teardown` 交回 `savedCallback`。

## 原作帧（本轮硬证据）

用 mGBA headless 直接跑原版 ROM 抓了这一屏（`rom-mail-read.png`）：savestate
进游戏后把 `ORANGE_MAIL` 写进 SaveBlock1 的 ITEMS 袋（`+0x310`，global.h:778），
再走 START → BAG → A（CHECK/GIVE/TOSS/CANCEL）→ A，落地就是邮件屏
（`docs/regression-m506/` 的脚本取自 `/tmp/m506_mail_probe.lua` 一系）。

它一次回答了两个"看代码看不出来"的问题：

1. **窗口 0/1 的 `PIXEL_FILL(0)` 不上色**——`mail-2-read-stationery.png` 与
   `rom-mail-read.png` **5-bit 逐像素 0 差异（38400 像素全等）**。也就是说
   palette 15 的 0 号色（`stdpal_0` 的 (115,205,164) 薄荷绿）在这块屏上等于透明：
   信纸的书写区原样透出来，字直接印在信纸上。BG1 地图里 tile index 0 的那圈
   （信纸四周的"边框带"）同理透明，露出 BG2 的 **tile 1 条纹场**，而条纹用的是
   palette 0 的 10/11 号色——正是 `case 12` 写进去的 `sGenderPals`，所以**边框
   条纹随玩家性别变色**（男：5-bit (13,22,26) / (5,13,20) → 8-bit (107,181,214)
   / (41,107,165)）。
2. 信纸图里那圈"边框带"不是灰色底——`graphics/mail/<名>/tiles.png` 的 tile 0
   全是 palette index 0，本端口原先按"不透明灰蓝"合成是错的，现在提取成
   **alpha=0**，由运行时铺条纹场兜底（见 `firered-data/src/mail.rs`）。

## 本端口实现

- 资产：`tools/firered-asset-converter/convert.py` 新增 `extract_mail` →
  `assets/mail/<12 张>.bin`（240x160 RGBA，tile index 0 透明）+ `pattern.bin`
  （8x8 一字节一像素的条纹场索引 10/11）；`firered-data/src/mail.rs` 收
  `sGfxHeaders` 的 textpals、`sMessageLayouts_5x2` 的 nameX/nameY、
  `GENDER_PALS`（= `sGenderPals`）与两张有图标的信纸坐标，并带"资产已抽取"用例。
- 画面：`crates/firered-app/src/mail_view.rs` —— 先铺 `pattern()`（按性别取色，
  5-bit 展开用 `v<<3|v>>2`，与真机帧一致），再叠信纸（跳 alpha=0），再印正文
  （`sLayout_5x2` 分行、空行不推进）与 `From <名>`，最后按 `mail::icon_pos` 画
  持有者图标；`fade` 参数走 16 帧黑场。
- 状态机：`game.rs` 的 `MailView`（`FadeIn(16) → Shown → FadeOut(16)`，A/B 触发），
  输入优先级在背包/浆果袋之上、绘制盖住一切；`mode` 报 `"mail"`、
  `debug_state` 多一段 `mail:{item,message,words,author,stage,fade}`。
- 两条入口都接上：
  - 背包 CHECK（`MenuAction::BagUse` → `use_bag_item_on_mon` 的 MAIL 分支）→
    `ReadMail(…, FALSE)`：只有信纸，关屏回背包页（`menu.state = Bag`）；
  - 队伍页 MAIL → 新的 `MenuState::MailMenu { row }`（READ / TAKE / CANCEL，
    窗口 (152,104) 80x48、页面行 "Do what with the MAIL?"；`ActionMenu` 多
    `rect` / `message` 两个字段）→ READ → `MenuAction::ReadMail(mon)` →
    `read_held_mail`：读该成员自己的邮件（`Mon::mail` 的 9 个词 + 持有者），
    关屏回邮件窗（`MailMenu{row:0}`，对应原作的 `InitPartyMenu(…,
    Task_TryCreateSelectionWindow, …)`）。
- 附信（GIVE）：`give_held_item` 里对 `_MAIL` 分配一格空的 `MonMail`
  （`CB2_WriteMailToGiveMonFromBag` 的 `GiveItemToMon` + 邮件格分配）；原作随后
  开的 **EASY CHAT 写信屏没做**，所以新邮件是空的——正文区空着、只剩 `From 名`
  （缺口见下）。TAKE：`take_held_item` 对带邮件的成员印
  `gText_MailTakenFromPkmn`（"MAIL was taken from the POKéMON."）并清掉
  `Mon::mail`（`TakeMailFromMon` 语义：信回来了、文面没了）。

## 自测截图（`mail-*.png`，4 张 + 1 张原作帧）

| 帧 | 看到什么 |
|---|---|
| `mail-1-bag-check` | 背包 ITEMS 页选中 ORANGE MAIL 的 A 菜单（CHECK / GIVE / TOSS / CANCEL）+ "ORANGE MAIL is selected." |
| `mail-2-read-stationery` | 背包 CHECK 的读信屏：ORANGE MAIL 信纸 + 性别色条纹底（**与 `rom-mail-read.png` 逐像素 0 差异**） |
| `mail-5-party-mail-window` | 队伍页 MAIL 的 READ / TAKE / CANCEL 窗 + "Do what with the MAIL?"（窗口 (152,104) 80x48） |
| `mail-6-read-message` | BEAD MAIL 的读信屏：5 行词（2+2+2+2+1）、白字墨（该信纸的 textpals）、"From RED"、持有者 CHARMANDER 的图标在 (96,128) |
| `rom-mail-read.png` | 真机帧（mGBA headless，ROM 自己走 START→BAG→CHECK），对照用 |

（驱动脚本 `/tmp/m506_mail_shots.py`：`sys.path.insert(0, "firered/scripts")` +
`frlg.Game`，用 `give_item` / `give_pokemon` / `save` / `get_bag` / `tap` /
`capture_frame`。文面词是"在游戏里存一次档、把 `mail.words` 补进 JSON、再
`--load` 回来"注入的——端口还没有写信屏，所以没有对应的调试命令。）

## 电池

- `cargo test` **782 全绿**（app 604 + data 178；基线 773 = app 597 + data 176，
  本轮 +9：mail_view 5 条、mail.rs 2 条、game.rs 端到端 2 条）；
  内容回归 13/13。
- 新增：`mail_view::*`（分行/空行不推进、信纸+条纹底与性别换色、字墨与窗口
  (24,32)/(120,120)、淡入帧、BEAD/DREAM 图标落点）、`data::mail::*`（12 张
  240x160、边框带透明、pattern 只有 10/11、各表数值）、
  `game::mail_read_screen_opens_from_the_bag_and_closes`（START→BAG→CHECK→
  淡入→A 关屏→回背包页、不消耗）、`game::mail_read_screen_reads_a_held_mail`
  （MAIL→READ/TAKE/CANCEL 窗→READ→正文/署名/图标上屏→回邮件窗→TAKE 把信
  收回且文面清掉）、`game::mail_give_attaches_and_allocates_the_message`。
  既有用例 `mail_reads_and_attaches` 按新行为重写成上面这条（背包的 A 不再是
  "直接附到首位成员"，原作里背包的 CHECK 就是**读信**，附信走 GIVE）。

## 简化与缺口

- **写信屏（EASY CHAT，`DoEasyChatScreen` / EASY_CHAT_TYPE_MAIL）没做**：新给的
  邮件 `words` 是空的，正文区空着；本轮靠存档注入才截到带文面的一屏。这是这条
  链唯一还在的空白。
- TAKE 只走了原作的两问里的"文面丢失"那支（信回背包、`Mon::mail` 清空），
  **"Send the removed MAIL to your PC?" 与 `TakeMailFromMon2` 的 PC 邮件格
  （`gSaveBlock1Ptr->mail[PARTY_SIZE..MAIL_COUNT]`，14 格）没做**，也没有
  "Your PC's MAILBOX is full."；玩家 PC 的 MAILBOX 屏同样还没做。
- 主菜单 `START → MAIL` 的屏幕：`ReadMail` 的 `MAIL_ICON_BEAD/DREAM` 图标按
  sprite 中心 (0x60/0x28, 0x80) 落点画 32x32；图标自身两帧动画没有（原作那屏用
  `SpriteCallbackDummy` 定住，本端口也定在第 0 帧）。
- 收音/联网相关（`MenuHelpers_IsLinkActive` 的等待、`Overworld_LinkRecvQueue
  LengthMoreThan2` 的等待、邮件不能寄存/交换的规则、`ItemIsMail` 的寄存拒绝）
  都没做。
- 本屏还没有 visual oracle 场景（本轮是"真机帧 + 0px 手比"），要进 oracle 得先
  让它可复现地进到读信屏。
