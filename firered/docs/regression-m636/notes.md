# M636（取证完成，待实现）— START 菜单的 OPTION 屏：端口还是 2 行占位

## 一、真机帧（`docs/regression-m636/rom_option.png`）

从 bedroom savestate：START → DOWN×3 → A，得到原作的 OPTION 屏：

- 顶部条：`✚PICK ✚SWITCH ⒷⒶCANCEL`（`gText_PickSwitchCancel` =
  `"{DPAD_UPDOWN}PICK {DPAD_LEFTRIGHT}SWITCH {A_BUTTON}{B_BUTTON}CANCEL"`）；
- 标题窗 "OPTION"（`sOptionMenuWinTemplates[0]`：bg 1、(2,3) 26x2）；
- 列表窗（`[1]`：bg 0、(2,7) 26x12）里**七行**：
  TEXT SPEED / BATTLE SCENE / BATTLE STYLE / SOUND / BUTTON MODE / FRAME / CANCEL，
  值分别为 MID / ON / SHIFT / MONO / HELP / TYPE 1 /（空），**值用红字**；
- 列表窗的边框是**玩家自选框**（`DrawOptionMenuBg` 把
  `GetUserWindowGraphics(option[MENUITEM_FRAMETYPE])` 的瓦片贴到 bg1 的 0x1AA），
  标题窗用 std 框（`LoadStdWindowGfxOnBg(1, 0x1B3, …)`）。

## 二、端口现状（crates/fired-app/src/battle.rs:15885-15905）

`MenuState::Option` 只画一块深色面板 + 两行：`TEXT SPEED`（值 SLOW/MID/FAST）与
`BATTLE ANIM`（ON/OFF），没有顶部条、没有七行、没有红字、没有 FRAME/BUTTON MODE/
SOUND/BATTLE STYLE/CANCEL。**与原作差距很大**（这是前期必用菜单）。

## 三、原作侧的清单（实现时要的都在这里）

- 行数与每行的取值个数：`sOptionMenuItemCounts = {3, 2, 2, 2, 3, 10, 0}`
  = TEXT SPEED 三档、BATTLE SCENE 二档、BATTLE STYLE 二档、SOUND 二档、
  BUTTON MODE 三档、FRAME 十档、CANCEL 无值。
- 行名：`gText_TextSpeed` / `gText_BattleScene` / `gText_BattleStyle` /
  `gText_Sound` / `gText_ButtonMode` / `gText_Frame` / `gText_OptionMenuCancel`。
- 取值：`SLOW/MID/FAST`、`ON/OFF`、`SHIFT/SET`、`MONO/STEREO`、`HELP/L=A/LR`、
  `TYPE <n>`（`gText_FrameType` + 数字）。
- 三个窗口模板：`sOptionMenuWinTemplates[0..2]`（bg 1 (2,3) 26x2 / bg 0 (2,7) 26x12 /
  bg 2 (0,0) 30x2）。

## 四、下一轮

1. 按上面的清单重画 `MenuState::Option`（标题窗 std 框、列表窗 `draw_user_window`、
   七行 + 红字值 + ▶ 光标、顶部条复用 `draw_keypad_icon`）；
2. 行为：UP/DOWN 走七行、LEFT/RIGHT 改值（TEXT SPEED 接现成的 `text_speed`、
   BATTLE SCENE 接 `battle_anim`，其余先落到新增的运行时字段）、CANCEL/A/B 退出；
3. 把 ROM 的那个 probe（START → DOWN×3 → A）接成 oracle 场景 `option_menu`。
