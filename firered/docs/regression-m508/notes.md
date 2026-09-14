# M508 — EASY CHAT 的选词 / 写信屏（邮件终于能带文面）

M506/M507 的缺口是"新邮件文面为空、带文面的邮件只能靠存档注入"，根因就是没有写信屏。
这轮照 decomp 把 **EASY CHAT 的邮件写入这条路径**做出来：字段面板 + 分组列表 +
词列表 + 底部 DEL. ALL / CANCEL / OK 与三个 YES/NO，确认后九个词进邮件档，
读信屏直接印出来。

## 原作依据

- **入口**（两条，都在队伍 GIVE 里）：
  - 队伍页：`Task_ChooseMonToGiveItem` → 是邮件则 `GiveItemToMon` +
    `Task_WriteMailToGiveMonAfterText` → `CB2_WriteMailToGiveMon`
    （src/party_menu.c:3513-3543）→ `DoEasyChatScreen(EASY_CHAT_TYPE_MAIL,
    gSaveBlock1Ptr->mail[id].words, CB2_ReturnToPartyMenuFromWritingMail)`；
  - 背包：`CB2_WriteMailToGiveMonFromBag`（src/party_menu.c:5516）→ 同一屏，
    回调 `CB2_ReturnToPartyOrBagMenuFromWritingMail`。
  - 写信屏本身：`DoEasyChatScreen`（src/easy_chat_2.c:108）→ `ResetTasks` +
    `CreateTask(Task_InitEasyChat)` → `CB2_EasyChatScreen`；
    `Task_InitEasyChatInternal` 依次 `InitEasyChatSelection` / `EasyChat_
    AllocateResources` / `InitEasyChatGraphicsWork` / `LoadEasyChatGraphics`。
- **模板**（src/easy_chat_2.c:351）：MAIL = **2 列 × 5 行**（`numColumns` 2、
  `numRows` 5），`numWords = min(10, 9)` = 9 个词（`MAIL_WORDS_COUNT`），
  第十格在 `HandleJoypad_SelectField` 里被跳过
  （`GetEasyChatScreenFrameId() == 2 && column == 1 && row == 4`）；
  `frameId = 2`。文案：`gText_CombineNineWordsOrPhrases` /
  `gText_AndMakeAMessage`（说明）、`gText_TheMailMessage` /
  `gText_IsAsShownOkay`（确认）、`gText_StopGivingPkmnMail`（取消）、
  `gText_AllTextBeingEditedWill` / `gText_BeDeletedThatOkay`（DEL. ALL）。
- **屏幕**（`sEasyChatBgTemplates` / `sEasyChatWindowTemplates` /
  `sPhraseFrameDimensions[2]`）：
  - BG3 = 底图 `gEasyChatWindow_Gfx` + `_Tilemap`（`graphics/easy_chat/window.png`
    → `window.bin`），上面两块窗：**字段窗 (3, 0) 24x10 格 = (24, 0) 192x80**
    （palette 11，`FillWindowPixelBuffer(…, PIXEL_FILL(1))` = 白）与
    **页脚窗 (4, 11) 24x2 = (32, 88) 192x16**，印 `gText_DelAllCancelOk`
    （`{CLEAR_TO 0x57}` / `0xA4` → 三格 x = 0 / 87 / 164）；
  - BG1 = 框（`sTextInputFrame_Gfx`，橙色 `text_input_frame_orange.pal`）：
    `DrawECFrameInTilemapBuffer` 的 frameId 2 支 = 每行在 `left - 1` 放 tile 5、
    `left..left+width` 放 tile 0、`left + width` 放 tile 7，**没有上下横条**；
  - BG2 = 列表窗 (1, 0) 28x32（palette 3 = `text.pal`，填白），
    分组名 `PrintECGroupsMenu` 印在 `x * 84 + 10`、词 `PrintECRowsWin2`
    （`PrintECWordsMenu`）印在 `(x * 13 + 3) * 8`，都从 y 96 起、行距 16，
    一次 4 行（`ShouldDrawECUpArrow/DownArrow` 的门槛是 `rowsAbove + 4`）；
  - BG0 = 说明/确认框 (4, 15) 22x4 = (32, 120) 176x32，`EC_AddTextPrinter
    Parameterized` 给 FONT_NORMAL_COPY_1 加 +2 的 y 偏移；进菜单时 `HideBg(0)`
    （`ECInterfaceCmd_09`），所以菜单开着时不画它；
  - YES/NO 窗 `sEasyChatYesNoWindowTemplate` (22, 9) 5x4 = (176, 72) 40x32；
  - 光标：字段 ▶ = `sSpriteTemplate_TriangleCursor`，位置
    `(left * 8 + 13, (top + 1 + row) * 8 + 1)`（`CreateSelectDestFieldCursor
    Sprite`）；菜单选中项 = `sRectangleCursor_Gfx` 的红框；
  - 空字段 = 7 个 `CHAR_UNDERSCORE`（0x09，include/characters.h:209）印在
    `TEXT_COLOR_RED` = 调色板 4 号（include/characters.h:254，text.pal 里是
    (65,139,74)）。
- **按键**（`EasyChatScreen_HandleJoypad`）：字段屏 A 开分组列表、B 问
  "Stop giving the POKéMON MAIL?"、START 问确认、方向键走 2x5 网格，越到第 6 行
  （`numRows`）就落到页脚；页脚三列 A = DEL. ALL / CANCEL / OK；分组列表 A 开组、
  B 退回；词列表 A = `PlaceSelectedWord`（把词放进当前字段并回到字段屏）、B 回分组；
  三个 YES/NO 走 `Menu_ProcessInputNoWrapClearOnChoose` —— 确认的 YES 把
  `gSpecialVar_Result = HasECMessageChanged()`（**文面没改就算没写**），
  取消的 YES 是 0，两者都 `CommitECWords()` 后关屏。
- **词表**：`sEasyChatGroups`（src/data/easy_chat/easy_chat_groups.h）22 组，
  词在 `easy_chat_group_*.h`（`.text`/`.enabled` 或指针表），POKéMON /
  POKéMON2 / MOVE 1 / MOVE 2 是 species/move 值表，经 `gSpeciesNames` /
  `gMoveNames` 解析；`PopulateECGroups`（src/easy_chat.c:483）决定可选组：
  见过东西才有 POKéMON、恒有 TRAINER..ADJECTIVES、通关加 EVENTS / MOVE 1 /
  MOVE 2、全国图鉴加 POKéMON2；`EasyChat_GetNumWordsInGroup` 把 POKéMON 组
  截到"见过的数量"。

## 本端口实现

- **资产**：`convert.py` 新增 `extract_easy_chat` → `assets/easy_chat/`
  （`window.bin` 240x160 底图、`frame.bin` 32x24 框（index 0 透明）、
  `cursor_triangle.bin` / `cursor_rectangle.bin` / `scroll.bin` / `buttons.bin`
  / `words.json`（22 组 × 词表，species/move 组已在抽取时解析成名字））。
- **数据**：`firered-data/src/easy_chat.rs`（`WordDb` + 全部 art 取用 +
  `TEXT_PAL` / `TEXT_COLOR_RED`），两条用例钉住 22 组、TRAINER 25/26、
  EVENTS 19/28、TRENDY 0 与各 sheet 尺寸。
- **屏**：`crates/firered-app/src/easy_chat.rs` —— 状态机照上表（
  `Stage::{Field, Footer, Group, Word}` + `Dialog::{Cancel, DeleteAll, Confirm}`，
  光标/滚动/放置/清空/确认全按原作），绘制按上面的窗口与坐标（底图 → 白字段窗 +
  9 字段（空字段画 7 个 0x09 下划线，红绿 = text.pal 4 号）→ ▶ → 页脚 →
  框（字段框或列表框）→ 列表（4 行 × 2 列 + 红框光标）→ 说明/确认框 → YES/NO）。
- **接线**：`game.rs` 的 `MailWrite`（mon / item / from_bag + 屏）；背包 GIVE 与
  队伍 GIVE 的邮件分支都转进写信屏；完成时 `wrote` 决定：写入
  `Mon::mail` 的词表（读信屏随即印出来）或把信退回袋子（`TakeMailFromMon` +
  `AddBagItem(item)`），页面回背包页 / 队伍页。`mode` 报 `"chat"`，
  `debug_state` 多一段 `chat:{stage,fields,item,from_bag,message}`。

## 自测截图（`chat-*.png`，4 张）

驱动 `/tmp/m508_easychat_shots.py`（`frlg.Game`：warp + `give_pokemon` +
`give_item` + 按键 + `capture_frame`，过程中用 `st()["chat"]` 断言状态）：

| 帧 | 看到什么 |
|---|---|
| `chat-1-fields` | 写信屏首帧：底图网格 + 橙框白字段窗 + 9 格空字段（每格 7 个下划线）+ ▶ + 页脚 DEL. ALL / CANCEL / OK + "Combine nine words or phrases and make a message." |
| `chat-2-groups` | 分组列表：TRAINER/STATUS/BATTLE/GREETINGS/PEOPLE/VOICES/SPEECH/ENDINGS 两列 4 行 + VOICES 上的红框光标（说明框已按 `HideBg(0)` 收起） |
| `chat-3-words` | VOICES 组的词列表（"!" "!!" "?" "?!" …）同样两列 4 行 |
| `chat-5-read` | 读信屏：刚写进去的 "! TRADE" + "From RED" —— **邮件现在带文面** |

## 电池

- `cargo test` **790 全绿**（app 610 + data 180；基线 782 = app 604 + data 178，
  本轮 +8：`easy_chat` 模块 4 条、`firered-data/easy_chat` 2 条、
  `game::mail_write_screen_*` 2 条）；内容回归 13/13；
- visual oracle **十七场景照旧**（十六 0px + `summary_flip` 26px）、校准 3/3
  （本轮改了 `game.rs` 的绘制/状态分支，重跑确认没有影响）。

## 缺口

- **A-Z 键盘模式（`isAlphaMode` / `PrintEasyChatKeyboardText`）没做**：分组列表
  的"模式行"（光标在框外第 0 行 / SELECT）在端口里是个空动作；
  同处的**删除行**（`DeleteSelectedWord`）做了、BACK 做了；
- **模式窗与 START/SELECT 翻页键、滚动箭头**都没画：原作是 (208, 80) 的
  `mode.png` 模式窗、(220, 84/156) 的翻页键、(96, 80/156) 的上下箭头精灵
  （`CreateSelectGroupHelpSprite` / `CreateStartSelectButtonSprites` /
  `CreateVerticalScrollArrowSprites`）；端口在 (200, 84/100/116) 用自己的
  GRP / DEL / BACK 三个短标签代替，红框光标直接画成 1px 方框（不用
  `rectangle_cursor.png` 的分帧盒）；
- **框的展开动画**（`StartWin2FrameAnim` / `AnimateFrameResize` 的 20 余帧矩形
  序列）与 BG2 的逐行滚动动画没做，列表直接在定格矩形 (1, 10, 23, 10) 里画；
- 其余 EASY CHAT 类型（PROFILE / 战斗开始·胜利·失败 / BARD / 神秘事件问卷 /
  趋势语）与 PC 侧入口（`ShowEasyChatScreen` 的 `gSpecialVar_0x8005`）没做，
  词表里 TRENDY SAYING 组恒空（原作要解锁）；
- 读信屏本身（M506/M507）的缺口照旧（TAKE 的 PC 邮件格、图标两帧动画等）。
