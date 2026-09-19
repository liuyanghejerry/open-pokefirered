# M761 — `fadescreen`：整屏混色这条机制（前期那些治疗/过场一直缺的那一下）

前期场景里到处都是 `fadescreen`：妈妈/宝可梦中心的治疗
（`EventScript_OutOfCenterPartyHeal`）、5F 净化区、Easy Chat 名片屏
（`Common_ShowEasyChatScreen`）、各种过场。端口原来把它当**空操作**
（`"fadeout" | "fadescreen" => {}`），于是那 118 处（黑出 79 / 黑入 35 / 白 2+2）
既没有画面上的那一下，也没有原作自带的那一小段"按住"。

## 一、原作怎么跑的

`ScrCmd_fadescreen`（src/scrcmd.c:626-631）：

```c
FadeScreen(ScriptReadByte(ctx), 0);
SetupNativeScript(ctx, IsPaletteNotActive);
```

`FadeScreen`（src/field_weather.c:691-757）按模式选颜色与方向——`FADE_FROM_BLACK`(0) /
`FADE_TO_BLACK`(1) / `FADE_FROM_WHITE`(2) / `FADE_TO_WHITE`(3)——然后
`BeginNormalPaletteFade(PALETTES_ALL, delay, startY, targetY, color)`：一段 16 步的整屏
混色。`UpdatePaletteFade`（src/palette.c:396-430）每帧处理一半调色板（BG 与 OBJ 交替），
所以默认速度下**每两帧走一格**，一次完整混色约 32 帧；`fadescreenspeed` 的 delay 是每格
多加的帧数。`SetupNativeScript(IsPaletteNotActive)` 让脚本停在原地，混完那一帧才继续。

## 二、这一轮实现

* `ScreenFade { mode, y, frames, speed }` + `start_screen_fade` / `tick_screen_fade`
  （每帧在 field tick 里走，M757 的传送门任务旁边）；
* 驱动的是端口**已有**的 `fade_level` / `fade_color` 一对（过场与战斗淡入淡出用的就是
  它们），所以画面那边一行都不用改；
* `ScriptWait::Fade`：`fadescreen` 之后脚本被按住，直到混色落位；
* `fadescreenspeed MODE, SPEED` 一起做了（白名单也加上）；`fadeout` 这个端口拼写按
  "混到黑"处理；
* 读图时丢掉未完成的混色（原作的地图加载同样重置 palette fade）。

抽取器那边只动了白名单：`fadescreenspeed` 进 `SUPPORTED`。冠军之路那几条
`PokemonLeague_HallOfFame_OnFrame` 仍是 `runnable=false`——卡在 `cleartrainerflag`
（下一步可以做，见下）。

## 三、测试

* 新增 `fadescreen_blends_the_whole_screen_and_holds_the_script`：先量机制
  （`FADE_TO_BLACK` 每两帧一格、32 帧落位、`fade_level` 1.0、颜色黑；`FADE_FROM_WHITE`
  从 16 数回 0、颜色白），再走一个真场景：5F 净化区的
  `PokemonTower_5F_EventScript_PurifiedZone`——白出、`HealPlayerParty`、白入、自己的
  台词与 `VAR_TEMP_1`，脚本在两次混色里各被按住一次。
* 原来把 `fadescreen` 当空操作来驱动的用例跟着改：`tower_5f_purified_zone_heals` 先
  `until_dialogue`；Easy Chat 名片屏的两个用例（`talk_to_profile_woman` 与取消分支）
  在混色期间改成空转等待（`Common_ShowEasyChatScreen` 是
  `fadescreen` → 屏 → `fadescreen` 的三明治）。
* 记一笔观察：`option_frame_row_switches_the_user_window_art` 依赖一个跨用例共享的
  全局（`user_frame_type`），在并行全测里偶发失败、单跑与第二轮全测都过——与本轮改动
  无关，先记着。

## 四、电池

- `cargo test -p firered-app --lib`：**1208 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` "up to date"；`verify_script_coverage.py`
  尾行不变（early-game 34 maps / 6 hand-written、applymovement 1977 sites 0 missing、
  story_text 191 行 0 问题）。

## 五、下一步

1. `cleartrainerflag`（`EventScript_SetDefeatedEliteFourFlagsVars` 里用到）：补上之后
   `PokemonLeague_HallOfFame_OnFrame` 就是可跑脚本，联盟殿堂那段就能整条回语料——
   它同时把这条"冠军之后的房间"从手写里摘出来。
2. `Route20` 的碎岩重置（补 `FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT` 同步 + 定
   `boulder_moves` 归属）。
3. 交互分支里剩下的手写体继续筛；队列里仍是非前期的音频中间档与 Elite Four /
   Champion mugshot。
