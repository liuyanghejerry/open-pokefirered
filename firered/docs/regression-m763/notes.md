# M763 — 玩家房间那台 PC：开机闪屏 + 物品存储屏

M762 量出来的表上，前期 scope 还剩两条；这一轮做的是**最早的那条**——玩家卧室里那台
PC（游戏里第一个可交互的东西）。它只卡在两个 special：

* `special AnimatePcTurnOn`（开机时屏幕闪五下）；
* `special BedroomPC`（物品存储屏）。

补完这两样，`PalletTown_PlayersHouse_2F_EventScript_PC` 整条就是语料自己的：
`lockall` → `Script_SetHelpContext`（HELPCONTEXT_BEDROOM_PC）→ `AnimatePcTurnOn` →
`playse SE_PC_ON` → "booted up the PC" → `BedroomPC` → `waitstate` →
`SetHelpContextForMap` → `releaseall` → `end`。

## 一、闪屏（原作怎么闪的）

`Task_AnimatePcTurnOn`（src/field_specials.c:225-240）：每 6 帧写一次砖，五个状态
（`tState & 1`）——0 亮、1 灭、2 亮、3 灭、4 亮，然后自毁，所以**停在那块"亮"的砖**上。
写的是哪一格、写哪块砖由 `PcTurnOnUpdateMetatileId`（:243-281）定：格子是"玩家面前那格"
（北 `(0,-1)`、西 `(-1,-1)`、东 `(+1,-1)`——原作那个 switch 没有南向分支，朝南时它写的是
原地），砖由 `gSpecialVar_0x8004` 选：0 是普通机（`METATILE_Building_PC{Off,On}`
0x062/0x063），1/2 是玩家自己那台（`METATILE_GenericBuilding1_PlayersPC{Off,On}`
0x28F/0x28A，include/constants/metatile_labels.h:5-6,74-75），并且都带碰撞位。
`AnimatePcTurnOff`（:281-330）是同一张表的**一次直写**，没有任务。

端口这边照抄这三点：`pc_screen_tile` / `pc_metatile` / `write_pc_screen` 三个小函数 +
`pc_anim: Option<(state, timer)>` 与 `tick_pc_anim`。地图里那格本来就是 0x68F
（`PlayersPCOff` + 碰撞位），与动画终态（0x28A）是同一条链上的两块砖。

## 二、存储屏（端口早就有了，缺的是那根线）

`BedroomPC` / `PlayerPC`（src/player_pc.c:151-170）= `CreatePCMenu()` 的物品存储屏。
端口其实**已经**有整块 PC 屏（`PcMenu`：物品存取、数量选择、箱子、开关机那 87 帧，
M653/M654 那几轮的产物），只是一直只有宝可梦中心那格手写分支能开它。这一轮把两个
special 接上去（`pc_menu = Some(PcMenu::new())` + `run.wait = ScriptWait::Overlay`），
并把 `ScriptWait::Overlay` 的解除条件加上 `pc_menu.is_some()`——`waitstate` 等的就是它。

顺带把 `SetHelpContextForMap` 归进那组"帮助系统的上下文"空操作（端口没有帮助查看器，
`Script_SetHelpContext` / `BackupHelpContext` / `RestoreHelpContext` 本来就在那组里），
抽取器白名单跟着补上。

## 三、抽取器与覆盖

四个 special 进 `SPECIALS`（`AnimatePcTurnOn` / `AnimatePcTurnOff` / `BedroomPC` /
`PlayerPC` + `SetHelpContextForMap`），重新生成资产：触发器表 472 → **473** 条可跑，
`verify_script_coverage.py` 的"前期手写脚本"计数 **6 → 4**。

## 四、测试

新增 `the_bedroom_pc_flickers_on_and_opens_the_storage`：从站位按 A 起走完整条真脚本——
断言地图那块是 `PlayersPCOff`、闪屏任务起来、`VAR_0x8004` 是 1、第 8 帧屏幕已点亮
（0x28A）且仍带碰撞、五次之后任务自毁且停在亮的砖、开机那句之后 `pc_menu` 起来、
脚本停在 `ScriptWait::Overlay`、B →「继续吗」→ Down+A（离开）→ 关机链跑完、
脚本自己 `releaseall`/`end`。

## 五、电池

- `cargo test -p firered-app --lib`：**1210 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行：early-game 34 maps / **4 hand-written**、applymovement 1977 sites 0 missing、
  story_text 191 行 0 问题。

## 六、下一步

前期 scope 只剩**一条**：

1. `special ShowBerryCrushRankings`（`CeruleanCity_House5_EventScript_BerryCrushRankings`）
   ——Berry Crush 记录屏（原作读存档里的记录并排榜）。它是无线小游戏的门面，端口里那片
   记录状态还没建，要做得先决定记录模型。

再往后（不在前期 scope）：`cleartrainerflag`（联盟殿堂那条 OnFrame）、`Route20` 碎岩、
交互分支里剩下的手写体、音频中间档、Elite Four / Champion mugshot。
