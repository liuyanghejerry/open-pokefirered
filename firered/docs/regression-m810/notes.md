# M810 — 推石头那一幕（原作的小场景，不是瞬移）

## 缺口

`FLAG_SYS_USE_STRENGTH` 抬起之后，端口推石头是把对象坐标**直接写过去**：
石头瞬间到新格、没有动画、没有声音、没有尘土，落点结算（落洞 / 胜利之路开关 /
持久化）也在同一帧做完。原作不是这样 —— `TryPushBoulder`
（src/field_player_avatar.c:623-640）只负责判定，真动的是
`StartStrengthAnim` → `Task_BumpBoulder`（:1400-1456）。

## 原作形状（本次照抄的对象）

| 步骤 | 原作 | 端口 |
|---|---|---|
| `DoBoulderInit` | `LockPlayerFieldControls` + `preventStep = TRUE` | 移动任务在跑，输入本身就是死的（`update` 里 `movements` 非空即喂 idle）；`player_in_place` 另按 `DoBoulderDust` 的 16 帧挡按键 |
| `DoBoulderDust` | **玩家**原地踏步（`GetWalkInPlaceNormalMovementAction`，`walk_in_place_normal` = 16 帧）、**石头**自己按 `MOVE_SPEED_SLOWER` 走一格（24 帧）、旧格子冒 `FLDEFF_DUST`、响 `SE_M_STRENGTH` | 石头：一条 `Instruction::Walk { speed: Slower }` 的移动任务；玩家：`player_in_place`（16 帧，`step_frame` 出迈步帧）；尘土：`DustPuff`（`tx/ty/frame`）；声音：`sfx.play(SE_M_STRENGTH)` |
| `DoBoulderFinish` | 两个动作都结束才结算：`HandleBoulderFallThroughHole` + `HandleBoulderActivateVictoryRoadSwitch` | `finish_boulder_push()`，在 `movements` 清空后的那一帧跑（`update` 里紧接移动任务 tick） |

尘土（`FldEff_Dust`，src/field_effect_helpers.c:1112-1128）：
`sPicTable_GroundImpactDust` 三张 16x8（`ANIMCMD_FRAME(i, 8)`，共 24 帧），画在
**它离开的那一格**、偏移 (8, 12)，用的是共享的 `gFieldEffectObjectPalette0`。

## 落地

1. **素材**（`tools/firered-asset-converter/convert.py`）：`extract_field_effects`
   追加 `dust.bin`（`graphics/field_effects/pics/ground_impact_dust.png`，16x24 =
   三张 16x8，192 字节）与 `dust.pal`（ROM 自己的
   `graphics/field_effects/palettes/general_0.pal`，不是 PNG 里那份内嵌的 ——
   两者一致，但原作加载的是这个 tag）；`write_field_effects_gen` 追加
   `DUST_GFX` / `DUST_PALETTE`。重跑只走了这两个函数（整份 convert.py 会顺带
   重渲染音乐/地图，本轮不需要）：既有 pokecenter / hof 文件按原样字节不变。
2. **执行**（`game.rs`）：`BoulderPush`（在飞的那一次推：npc、地图、起/终格、
   是否落洞、是否开关）、`DustPuff`、`player_in_place`；`try_push_boulder` 只起
   这一幕，`finish_boulder_push` 接管结算；`draw_dust` 画在 NPC 之后、玩家之前
   （原作按高度的 subpriority，与对象同一套顺序）。

## 测试

- `game.rs::the_push_is_the_roms_own_little_scene`（新）：推的一瞬间石头**在路
  上**（`px` 在起终格之间）、尘土在旧格子且是第一张图、玩家朝推的方向原地踏步、
  `SE_M_STRENGTH` 在总线上、落点结算还没发生；8 帧后尘土进第二张图；16 帧后
  玩家的踏步结束而尘土还在；24 帧后尘土消失；随后结算落地（`home` 与
  `boulder_moves`）。
- 既有五条推石头单测（Mt. Ember / 胜利之路 3F / 胜利之路开关 / 两处 Seafoam）
  与 M809 的队伍菜单那条，改成"起推 → `wait_for_the_push` → 再断言"，Seafoam
  那条还要再走一步进旧格。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1228 passed / 0 failed / 5 ignored**（本轮 +1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **34/34** |
| `scripts/playthrough_frlg.py` | **13/13**（475.4 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems；`--calibrate` 4/4 |

上面四条都在**最终代码**上跑过（含落点结算那两处越界保护）；通流程与内容回归各
多跑了一遍过渡版本，也都绿。
