# M629 — 存档流程：统计窗 + 询问 + 覆盖询问 + SAVING… + 结果

进 START 菜单选 SAVE 之后，原作是一整段对话框（`Task_SaveDialog`，
src/start_menu.c:600-840），端口原来只是"按下即写文件 + 弹个 Saved! 提示"。
这一轮把它接成原作的形状，并拿真机帧逐像素核了统计窗。

## 一、原作侧的事实

- 统计窗（`PrintSaveStats`，:966）：`sSaveStatsWindowTemplate` = bg 0、(1,1)
  14x9、palette 13 → **内容 (8,8) 112x72**，std 边框（`LoadStdWindowGfx
  0x21D` + `DrawStdFrameWithCustomTileAndPalette`）——和地图名横幅同一套
  `std` 瓦片、同一套 3x3 贴法，正好复用 M628 抽出来的 `draw_std_tiles_window`。
- 窗内文字：
  - 第一行：地点名（`SaveStatToString(SAVE_STAT_LOCATION)` = 地区图段名），
    FONT_NORMAL，居中 `(112 - GetStringWidth)/2`，笔位 y=0；颜色由字符串自带的
    控制码决定 = 调色板 8/9 → **(49,82,206) / (165,198,247)**（蓝色）。
  - 四行：笔位 y = 14 / 28 / 42 / 56，标签 x=2、值 x=60，FONT_SMALL，
    颜色 (99,99,99)/(214,214,206)（字符串控制码 2/3 覆盖 `sTextColor_StatValue`
    的 4/5）。`POKéDEX` 行只在拿到图鉴后出现（后续行顺延到 56）。
  - **玩家名**是唯一用 FONT_NORMAL 的"值"（`Menu_PrintFormatIntlPlayerName`，
    src/menu2.c:495：名字不是 5 字时走 `AddTextPrinterParameterized`）。这一点
    真机帧上量得很清楚：7 个 A 从 x=68 到 108（41 px = FONT_NORMAL），端口最初
    用 SmallFont 只有 34 px ✗。
- 流程：`PrintSaveStats` → "Would you like to save the game?" + `DisplayYesNoMenuDefaultYes`
  → YES 时（已有存档）"There is already a saved file. Is it okay to overwrite it?"
  + YES/NO → "SAVING…\nDON'T TURN OFF THE POWER." → 真正的写入 → 文本打完时
  `PlaySE(SE_SAVE)` → "{PLAYER} saved the game." → 等 60 帧（或按住 A）
  → `CloseSaveStatsWindow_`。NO 分支只关窗。

## 二、真机帧（`save_prompt` savestate）

bedroom 存档 → START → DOWN×2 → A 之后的帧：统计窗在 (0,0)-(127,86)（外沿含
透明两格），内容 (8,8) 112x72；地点行墨迹 (31,11)-(95,18)、PLAYER 行 25..32、
BADGES 40..46、TIME 54..60（没有 POKéDEX 行，因为该存档没拿图鉴）；右下是
YES/NO 框，下面是 "Would you like to save the game?"。

端口接上后：**230 → 2 px（0.005%，pass）**（那 2 px 在窗口右下角）。

## 三、端口落上的

- `draw_std_tiles_window()`：把 M628 的 std 边框贴图提成通用函数，横幅和统计窗
  共用。
- `SaveDialog { stage, timer, failed }` + `SaveStage::{Ask, Overwrite, Saving, Result}`，
  接在 START 菜单的 `MenuAction::Save` 上：先起统计窗和询问（`pending_choice`
  走既有的 YES/NO 机制，因此框、光标、位置都复用 M626 那套），YES → 有存档则
  覆盖询问 → `SAVING…` + 写入 + SE_SAVE → "{PLAYER} saved the game." →
  60 帧后自己收场（`tick_save_dialog`）。NO 分支只收窗。
- 统计数据：地点 = `region_map::section_of_map`、玩家名、`badge_count()`、
  图鉴数（有图鉴才有那行）、`play_hours()/play_minutes()`（新增后者）。
- 单测 `menu_save_and_load_via_input` 改成走新流程（询问 → YES → 覆盖询问 →
  自动收场），并断言写出的文件仍能被读回。

## 四、回归

- `cargo test -p firered-app`：**1110 通过 / 0 失败 / 5 忽略**。
- oracle 新增第 30 个场景 `save_prompt`：**2 px（0.005%，pass）**。
- 全电池（`--strict`）：**30 场景 28 pass**，与基线相同的两个 `needs_review`
  （`battle_move_anim` 223 px、`battle_move_anim_growl` 371 px），其余全 0 px。
- `content_regression.py`：**23/23 通过**。
- `playthrough_frlg.py`：**11/11 里程碑通过**（553 场战斗、10 次白屏重规划，
  493 s）。

## 五、下一轮

- `starter_yesno` 残 20 px（玩家精灵在消息框下沿横向差 2 px）。
- 横幅的滑动相位真机帧（12/121/12 的时长来自源码，退出段实测 2 px/帧）。
- 命名屏残余：键盘光标形状、右侧框闪烁态、顶部条 531 px。
- 其它前期界面：PC / 商店 / 图鉴。
