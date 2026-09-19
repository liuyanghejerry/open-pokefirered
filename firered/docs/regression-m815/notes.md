# M815 — 「放出宝可梦」那一拍的室内变体，以及 TELEPORT / DIG 先演再走

## 缺口

两件同族的事：

1. M814 只做了**室外**那套（窗口从屏幕正中一个点擦开）。原作按地图类型分派
   （`FldEff_FieldMoveShowMon`，src/field_effect.c:2577-2586）：`MAP_TYPE_UNDERGROUND`
   这类室内走 `Task_ShowMon_Indoors`（:2750-2850）——窗口本身就是固定的一条带，
   streak 以**横幅**滑进来。洞窟里的碎岩（华蓝洞、冠军之路、双子岛）用的正是这一套。
2. M811 的 TELEPORT / DIG 是"YES 了就立刻传送"，少了原作那一拍：原作
   `FieldCallback_Teleport` / `FieldCallback_Dig` 都是**先起效果**
   （`FieldEffectStart(FLDEFF_USE_TELEPORT/_DIG)`），真正的 warp 在效果的收尾回调里
   （`StartTeleportFieldEffect` src/fldeff_teleport.c:47-52 / `StartDigFieldEffect`
   fldeff_dig.c:43-49）。

## 原作形状（室内那套）

- `…_Indoors_1`：只记下 BG0 的滚动与 vblank 回调（窗口不设成点）；
- `…_2`：装室内 streak（`sFieldMoveStreaksIndoors_Gfx` 8×32 四块 + 自己那份 10×32
  tilemap）到 BG0，写在 `screenbase + 0x140`（0x140 字节 = 160 项 = 第 5 行）；
- `…_3`：`SlideIndoorBannerOnscreen` 每帧把 data[4] 加 2（0→32，十六帧），
  横幅滑满才把 WIN1 设成 `WIN1H=(0x00,0xF0)` / `WIN1V=(0x28,0x78)`（＝ y 40..120 那条
  固定带）并放宝可梦出来；`AnimateIndoorShowMonBg` 同时把 BG0 的 x 每帧 −16；
- `…_5`：`WIN1H/V` 直接置 `0xFFFF`（关掉）并还原 WININ；
- `…_6`：`SlideIndoorBannerOffscreen` 把横幅滑回去。

## 落地

- **素材**：`extract_field_effects` 追加室内三件套（gfx / map / pal），
  生成常量 `STREAKS_INDOORS_GFX` / `STREAKS_INDOORS_MAP` / `STREAKS_INDOORS_PALETTE`。
- **执行**：`ShowMonEffect` 加 `indoor` 与 `banner` 两个字段；`start_show_mon` 按
  `GameMap::map_type` 是否 `MAP_TYPE_OUTDOOR` 分派。室内时窗口固定为
  `(0,0x28,0xF0,0x78)`，step 2 推进 banner（每帧 2，共 32），step 4 反向滑出。
- **画面**：`draw_show_mon` 在室内用室内那套 gfx/map/pal，可见 x 范围按
  `banner * 16` 从右缘裁（对应原作"横幅还没滑进来"的部分是空的）；tilemap 的行基准
  也随之不同（室内写在 `+0x140`＝第 5 行 → 屏幕 y 0x28 起，室外第 10 行 → 0x50 起）。
- **TELEPORT / DIG**：新增 `ShowMonAfter::{Teleport,Dig}(地图,x,y)`，随效果一起起；
  效果的**最后一步**才 `enter_map`（也就是原作的 `StartTeleport/DigFieldEffect`）。
  顺带去掉 M811 那两句端口自造的 notice（"Teleported to …"），原作这一拍没有文字，
  画面就是传送本身。

## 测试

- `game.rs::a_field_move_indoors_slides_the_banner_in`（新）：在华蓝洞对着石头按 A，
  逐帧记录——`indoor` 为真、横幅每帧 +2 直到自己的宽度、窗口**全程**是
  `(0,0x28,0xF0,0x78)`（固定带）、滑动中画过帧、收尾石头碎掉且
  `GAME_STAT_USED_ROCK_SMASH == 1`。
- `game.rs::the_party_page_runs_the_other_field_moves`（改）：TELEPORT 段在 YES 之后
  先断言效果起来了（Route 1 是室外 → `indoor == false`）再等它走完才看落点；
  DIG 段在 Mt. Moon（地下）断言 `indoor == true`，并用新的 `wait_for_show_mon` 等完
  那一拍再看 warp。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1228 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（495.8 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明与还欠的

- 室内那句"横幅滑进来"在端口是**直接画**的（原作用 tilemap 搬运 + BG0 滚动实现同一
  观感），可见范围按 banner 从右缘裁；行基准与窗口都照原作的寄存器值。
- FLY / SURF / WATERFALL 的队伍页入口仍未接（FLY 要用城都地图那套页面）。
