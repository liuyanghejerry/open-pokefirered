# M537 — 双打 oracle 场景从 3179px 收到 343px（三块 + 单测）

M536 把第 19 个场景 `double_battle` 接进来时留了 3179px = 8.28%，notes §4 拆成三块。
本轮按那三块逐块收，并把每一块落成能撤销即红的单测。

## 1. 逐块的 px 变化

| 步骤 | 改动 | `double_battle` |
|---|---|---|
| 起点（M536 末） | — | **3179px = 8.28%** |
| 第一块 a | 双打血条框内文字改 healthbox.pal 的 color[]={2,1,3} | 2830px = 7.37% |
| 第一块 b | 血条框的 `HP` 标签用 `hp_label_x`（玩家侧 32，此前硬编码 24） | 1042px = 2.71% |
| 第二块 | 行动菜单补成 ROM 的四格 FIGHT / BAG / POKéMON / RUN + 光标走 2×2 | 468px = 1.22% |
| 第三块 | Nidoran 的名字印成 `NIDORAN♂` / `NIDORAN♀` | **343px = 0.89%** |

（第一块原本还包含框摆动本身：它把「框与立绘的相位」从不匹配变成可匹配，是后面几块
能生效的前提。）

## 2. 三块各做了什么

### 2.1 双打的框摆动（`DoBounceEffect`）

`HandleInputChooseAction`（`battle_controller_player.c:219`）对 `gActiveBattler`
的血条框与立绘各起一条正弦：`DoBounceEffect(battler, BOUNCE_HEALTHBOX/BOUNCE_MON,
7, 1)`，`SpriteCB_BounceEffect`（`battle_main.c:2160-2168`）每帧
`y2 = Sin(index, 1) + 1`、`index = (index + 7) & 0xFF`，框从 128 起步、立绘从 192
起步（相差半周期）；动作提交时 `EndBounceEffect` 把 `y2` 钉回 0。

端口照单打的 `bounce_t` 建模（`battle.rs:9069` 的同一套 `bounce_index`/`sin_scaled`，
本轮把 `bounce_index` 提为 `pub(crate)`）：

- `bounce_t: Option<u32>` 开菜单时置 `Some(0)`（intro 结束进 Choose、每个 battler
  的 `choose_action`/`choose_switch` 各起一次），离开 Choose 相位即清掉（＝
  `EndBounceEffect`）；
- 绘制只作用于**被指挥的那一个 player slot**（`bouncing_slot()`），框内的昵称/等级/
  血条/异常徽章都随框同一个 `oy` 走；
- 偏移取 `y2 - 1`（＝裸正弦），因为双打两片美术是在框**静止**时量出来的
  （`docs/regression-m535`），静止位就是 `y2 = 1` 那一相位；这正是 ROM 帧对得上的
  那一档（换成 `y2` 反而从 343px 掉到 864px，实测后回退）。

### 2.2 亮色/暗色：血条框的文字调色板

双打框内文字此前用 `MENU_INK` (74,74,74)/(214,214,206)，ROM 用的是
`AddTextPrinterAndCreateWindowOnHealthbox` 的 `color[] = {2, 1, 3}` 打在
`healthbox.pal` 上 ⇒ **(64,64,64)/(216,208,176)**。单打早就用
`healthbox_color(HEALTHBOX_INK/_SHADOW)`（`battle.rs:9119`），双打漏了。

同一条里还修了 `HP` 标签：端口把 `hp_label_x`（玩家 32 / 对手 24）算出来了却没用，
写死 `ox + 24` ⇒ 玩家侧两个框的 `HP` 标签整体错 8px（编译器的 `unused variable`
警告指的就是它）。

### 2.3 行动菜单补成四格

`HandleInputChooseAction` 的 D-pad 分支（`:246-300`）：LEFT/RIGHT 翻
`gActionSelectionCursor` 的 bit 0（列），UP/DOWN 翻 bit 2（行），四格依次是
FIGHT 0 / BAG 1 / POKéMON 2 / RUN 3；光标是贴进窗口 BG 的 ▶，
`ActionSelectionCreateCursorAt`（`:1448`）把它放在 tile
`(16 + 7*(cursor&1), 35 + (cursor&2))` ⇒ 屏幕 x 129/185、y 124/140。端口此前是
两项 FIGHT/SWITCH、光标 x 固定，本轮换成四格 + 光标走格；RUN 在训练家战里按
`sText_NoRunningFromTrainers`（`battle_message.c:332`，由
`BattleScript_PrintCantRunFromTrainer` `battle_main.c:3243` 执行）拒绝，
`box_text()` 优先显示 `menu_msg`、下一次输入收回；**BAG 槽可达但按下无动作**——
双打引擎还没有自己的背包（见 §4）。

### 2.4 Nidoran 的性别字形在名字里

ROM 的物种名表里那两条就叫 `NIDORAN♀` / `NIDORAN♂`
（`src/data/text/species_names.h:31/34`），并且 `UpdateNickInHealthbox`
（`battle_interface.c:1503`）只有在昵称**等于**这两条名字时才不再追加单独的性别
符号——一对名字就是分辨这两只的唯一手段。端口把 `SPECIES_*` 常量名当显示名印成
`NIDORAN M/F`；本轮在 `firered-data` 增 `species_display_name()`（
`NIDORAN_M/F` → 带字形），`Mon::display_name()` 走它，`gender_symbol()` 本来就对
这两只返回 `None`，两边一致。

## 3. 单测（`double_battle.rs` 的 `tests537` 六条 + `firered-data` 一条）

| 测试 | 断言（撤销实现即红） |
|---|---|
| `the_action_menu_lists_the_roms_four_actions` | 四格各自的 `MENU_INK` 像素 > 10（两项版留下排空）；光标墨 (41,49,49) 从 FIGHT 的格子走到 RUN 的格子 |
| `the_action_cursor_walks_the_two_by_two_grid` | RIGHT/DOWN/LEFT/UP 依次把 cursor 走成 1/3/2/0 |
| `running_from_a_trainer_battle_is_refused` | `box_text()` = ROM 原文、菜单不关、下一次输入收回 |
| `the_commanded_slot_bounces_its_box_and_mon` | t=0 框在静止位、立绘高一像素；t=18 框高一像素（逐像素按 1px 平移比对，`shifted > plain + 300`）；伙伴框与对手框逐像素不动；收盘后无被指挥者 |
| `the_boxes_print_in_the_healthbox_palette` | 框内出现 `healthbox_color(HEALTHBOX_INK)`、且 `MENU_INK` 在框内出现 0 次 |
| `the_nidoran_boxes_print_their_gendered_names` | `display_name()` = `NIDORAN♂`/`NIDORAN♀`、`gender_symbol()` 为 `None`、玩家的 CHARMANDER 仍走普通路径 |
| `firered-data::the_nidoran_species_print_their_gender_glyphs` | 映射三条 + 昵称优先 |

## 4. 剩余 343px = 0.89%（未到 0，如实记）

| 区域 | px | 原因 |
|---|---|---|
| 玩家右侧立绘的火焰 | ~250 | ROM 的每只 battler 精灵各有自己的**两帧动画**（尾焰），而两侧的送出相差 ~25 帧 ⇒ 同一个时刻左右两只的动画帧可以不同；端口每只只画**一张固定美术**（`icons.back_for` 无帧参数），本帧左侧那只恰好与 ROM 同帧、右侧那只差一帧（逐像素看是火焰 1px 的错位）。修它要给战斗立绘接两帧动画与各自的相位起点（`docs/regression-m449/450` 的送出时序是现成依据）。 |
| 玩家两个框左边框 ~4px 宽的一条 | ~90 | ROM 的双打玩家框左框比端口的美术宽约 4px（美术提取差异，非坐标）；`healthbox_doubles_player` 的提取要重对一次。 |
| 其余（天空/场地/球条/血条框/菜单/消息框） | **0** | — |

## 5. 复测

见 `report.json`（19 场景的逐场景数字；校准三态）与 PROGRESS.md 的 M537 小节。
