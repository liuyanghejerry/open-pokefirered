# M814 — 秘传技的「放出宝可梦」那一拍（`Task_ShowMon_Outdoors`）

## 缺口

从 M808 起，砍树/碎岩/用 STRENGTH 时脚本里的 `dofieldeffect FLDEFF_USE_*` 在端口是
**空操作**：原作的这一条会先演一整拍"把宝可梦放出来"（`Task_FieldEffectShowMon_*` →
`Task_ShowMon_Outdoors`，src/fldeff_rocksmash.c:39-96 + src/field_effect.c:2601-2730），
端口的场景则是直接从"CHANARMANDER 用了 CUT！"跳到树倒下。

## 原作形状（本次照抄的对象）

1. `Task_FieldEffectShowMon_Init`：先锁住场地，玩家播**投掷姿势**
   （`MOVEMENT_ACTION_START_ANIM_IN_DIRECTION` → `sAnim_FieldMove` =
   `ANIMCMD_FRAME(0..3, 4)` + `ANIMCMD_FRAME(4, 8)`，共 24 帧）。
2. `ShowMonEffect_Outdoors_1..7`：
   - 窗口（WIN0）从屏幕正中一个 2×2 的点 `(0xF0,0x50)-(0xF1,0x51)` 起；
   - 把 streak 图层装进 BG0（`sFieldMoveStreaksOutdoors_Gfx` + 10×32 的 tilemap，
     每个 tile 都 `| 0xF000`＝调色板 15），调色板装到 `BG_PLTT_ID(15)`；
   - 每帧窗口左扩 16px、上下各 2px 到 `(0,0x28)-(0xF1,0x78)`，同一时间 BG0 的 x
     滚动每帧 −16（数据在 `task->data[5]`，vblank 写 `BG0HOFS`）；
   - 宝可梦前图从 x=0x140 每帧 20px 滑到 0x78（10 帧），停 30 帧并播叫声
     （`PlayCry_Normal`），再每帧 20px 滑到 x < −0x40；
   - 窗口每帧上下各收 6px 回到 `0x50..0x51`，清 BG0、还原窗口/调色板、销毁精灵。
3. 收尾时 `FieldEffectActiveListRemove` + `ScriptContext_Enable` —— 脚本的
   `waitstate` 就是等它。
4. 顺手计数：`FldEff_UseCutOnTree` / `FldEff_UseRockSmash` 里各有一次
   `IncrementGameStat(GAME_STAT_USED_CUT / USED_ROCK_SMASH)`。

## 落地

- **素材**（`convert.py::extract_field_effects`）：`field_move_streaks.bin`
  （32×32 = 16 个 4bpp tile）、`field_move_streaks_map.bin`（ROM 自己那份 640 字节
  tilemap）、`field_move_streaks.pal`（PNG 的调色板）；新的
  `extract_player_field_move` 抽玩家的投掷姿势 `player_field_move.bin`
  （`graphics/object_events/pics/people/red_item.png` 的前 5 帧，16×32）。
  生成的 Rust 常量走 `write_field_effects_gen`（`STREAKS_GFX` / `STREAKS_MAP` /
  `STREAKS_PALETTE`）+ `SpriteSheet::player_field_move()`。
- **执行**（`game.rs`）：`ShowMonEffect`（toss/step/window/scroll/mon_x/mon_step/hold）
  逐帧推进；`start_show_mon` 由 `run_field_effect` 里那六条 `FLDEFF_USE_*` /
  `FLDEFF_SWEET_SCENT` 触发，并把 `script_overlay` 设成新的
  `ScriptOverlay::ShowMon` —— `waitstate` 因此**真的等**，收尾那一步清掉 overlay
  脚本才继续（对应原作的 `ScriptContext_Enable`）。宝可梦取
  `field_effect_args[0]`（队伍槽；对树/岩/石按 A 的那条路由
  `setfieldeffectargument 0, VAR_RESULT` 写入，队伍菜单那条路由
  `field_move_from_party` 写入）。
- **画面**：`draw_show_mon` 画在场地与洞窟暗幕之上——窗口内的 streak 图层
  （tilemap 的 10..19 行＝屏幕 y 0x50..0x9F，滚动偏移见上）＋宝可梦 64×64 前图；
  投掷期间 `draw_player` 改用 `player_field_move` 的对应帧。
- 计数：`GAME_STAT_USED_CUT` / `GAME_STAT_USED_ROCK_SMASH`。

## 测试

- `game.rs::a_field_move_opens_with_the_show_mon_beat`（新）：对着华蓝那棵树按 A，
  逐帧记录——**先有投掷**（`toss > 0`）；`waitstate` 期间 `script_overlay_kind()`
  是 `show_mon`；窗口经过 step 1/2/3/4；宝可梦的 x 从 0x140 一路滑到 0x78、在那里
  **停满 30 帧**、再滑到 −0x3C 之外；窗口开着的那几帧**画面两两不同**（BG0 每帧
  滚 16px）；收尾后 `GAME_STAT_USED_CUT == 1`、树已倒、`show_mon` 与 overlay 都清空。
- 内容回归 `cut-tree-grows-back-with-the-map` 的等待预算按新节奏调大
  （这一拍约 100 帧 + 倒下 56 帧）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1227 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（476.8 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems；`--calibrate` 4/4 |

## 还欠的

- **室内变体**（`Task_ShowMon_Indoors`，src/field_effect.c:2750-2850）：那是"横幅滑入"
  的另一套画面 + 室内 streak 素材，本轮只做了室外那套（Kanto 的砍树/碎岩绝大多数
  在室外；室内那套留作下一轮）。
- 玩家的投掷姿势只在"这一拍"里画；原作在场地锁定时也会用它（`start_anim_in_direction`
  这个 movement action 的其它调用点）。
- FLY / SURF / WATERFALL 的队伍页入口仍未接。
