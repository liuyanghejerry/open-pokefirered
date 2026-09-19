# M822 — 升级触发的进化要播过场（战斗收尾那条）

## 缺口

端口此前把"升级进化"当成一次静默的换种族：`apply_exp` 里算出目标就直接
`growth.evolve_to(mon, …)`，再压一行 `Evolved into X!` 的 notice。也就是说，玩家在
战斗里打赢升级，回到地面时宝可梦**已经**是新形态了。

原作不是这样。`Cmd_getexp` 只记一笔 `gLeveledUpInBattle |= gBitTable[i]`；等战斗收尾
（`FreeResetData_ReturnToOvOrDoEvolutions`，`src/battle_main.c:3861-3894`）在
`gLeveledUpInBattle != 0 && gBattleOutcome == B_OUTCOME_WON` 时把主循环交给
`TryEvolvePokemon`（`:3882-3903`），后者按队伍顺序逐只
`GetEvolutionTargetSpecies(mon, EVO_MODE_NORMAL, levelUpBits)`，够条件就
`EvolutionScene(&gPlayerParty[i], species, 0x81, i)` 并把地面交给
`WaitForEvoSceneToFinish`（`:3904-3909`）——**一只演完再演下一只**，都演完才
`ReturnFromBattleToOverworld` 交还地面（脚本、地图、走路都在那之后）。

`0x81` 是第三个参数 `canStopEvo`，非 0 即"可停"：`Task_EvolutionScene` 只在
`EVOSTATE_WAIT_CYCLE_MON_SPRITE` 里认 B（`src/evolution_scene.c:655-667`），所以战斗
升级这条是**能按 B 拦下来**的（和道具/糖果那条一样，只有石化那条 `force`）。

## 落地

- `FireRedGame::pending_evolutions: Vec<(usize, String, String)>`（队员下标、进化前
  物种、目标物种）：战斗里只记账，不换种族。
- `apply_exp` 不再原地进化、也不再写 `Evolved into …!` 的 notice，改为把目标物种作
  第四个返回值交出去；`grant_exp_from_foes` 把 `(i, before_species, to)` 压进队列
  （同一只只记一次，正是 `gBitTable[i]` 那个比特）。
- `update` 里在进化过场 tick 之前加启动钩子：`evolution_scene` 空、`battle`/
  `double_battle` 都空、`pending_learns` 也空时，取队首起场景（`force: false`、
  `consume_item: None`、`pre_text: None`）。起之前核对队伍里那一格的物种仍是
  `from`，对不上就丢弃（换过/放掉过就不演了）。
  - `pending_learns` 空这条对应原作次序：升级要学的招式是战斗脚本自己问完的，
    过场在战斗收尾之后。
- 过场本身的取消/确认在 `tick_evolution` 里已有（B 取消留旧形态，A/超时确认），
  这次只是让战斗升级这条也走它。
- 调试协议：`mode` 新增值 `"evolution"`（过场自己占屏）。驱动器/测试据此按键。
- 测试侧：新增 `drain_evolutions` / `settle_field` 两个 helper（过场 + 战后那个
  对话框都要放行，测试才能接着走），并把五个"打完就走路"的旧测试改成先 settle。
- 驱动器：`scripts/frlg.py`（`battle_loop` 战后收尾、`nav_to` 的 mode 链）、
  `scripts/playthrough_frlg.py`（`fight`、`clear_prompts`）、
  `scripts/content_regression.py`（联盟那条的 fight）都加了 `evolution` 分支——一律
  按 A 确认（按 B 会拒绝进化，那是玩家的选择，不是驱动器的）。

## 测试

- `game.rs::battle_level_up_evolution_plays_after_the_fight`（新）：小火龙在 16 级
  进化，`grant_exp_from_foes` 之后物种**仍是** CHARMANDER、队列里躺着
  `(0, CHARMANDER, CHARMELEON)`；下一帧 `update` 过场接管；`finish_evolution` 跑完
  才变 CHARMELEON、图鉴记上、notice 是 "Congratulations!"。
- `game.rs::battle_level_up_evolution_can_be_stopped`（新）：窗口里按 B → 场景结束、
  形态不变、队列清空、notice 是 "Huh? … stopped evolving!"。
- `shedinja_shell_joins_on_nincada_evolution`（改）：先断言物种没变、队列里有
  NINCADA→NINJASK，跑完过场才是 NINJASK。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1235 passed / 0 failed / 5 ignored**（+2） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35**（48.6 s） |
| `scripts/playthrough_frlg.py` | **13/13**（500.2 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems（`applymovement` 1977 sites / 0 kept / 0 missing；`story_text` 191 行 0 problems） |

## 取舍与已知差异

- **SHEDINJA 的空壳仍在记完账时立刻生成**（`grant_exp_from_foes` 里那段），而不是等
  过场确认后。原作是 `CreateShedinja` 从过场里调。土居忍士是后盘内容，且两种次序下
  壳的种族/等级/个体值一致（招式也同——升级学的那招本来就排在队列里没落地），所以
  先留着，notes 里记明。
- **战后脚本的起手时刻**：原作是"过场全部演完 → 脚本才恢复"；端口里战斗收尾那帧就
  先把脚本/地图 on_resume 跑起来了，过场只是把后续帧抢走。结果是过场结束后脚本接着
  走（次序正确），但脚本开头的第一个框可能在过场前闪一帧。真要对齐得给"战斗收尾的
  脚本恢复"加一个延后位；本轮没做。
- **进化时新形态在那一级学的招**：原作 `Task_EvolutionScene` 里
  `MonTryLearningNewMove(mon, TRUE)`（`src/evolution_scene.c:791`）在**进化后**用新
  物种的表再问一遍当前等级——绿毛虫→铁甲蛹→巴大蝴那条链上，"巴大蝴 10 级学念力"就是
  这么来的。端口目前只在升级那一刻按**当时物种**的表问过，所以这一招仍会漏。下一轮
  的候选（M823）。
