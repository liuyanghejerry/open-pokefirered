# M823 — 进化过场自己那一课（新形态在当前等级学的招）

## 缺口

进化时**新形态**在当前等级学的招，原作是在过场里教的：`EVOSTATE_SET_MON_EVOLVED`
把物种换掉之后，`EVOSTATE_TRY_LEARN_MOVE` 再调一次 `MonTryLearningNewMove(mon, TRUE)`
（`src/evolution_scene.c:781-831`），此时 `GetMonData(mon, MON_DATA_SPECIES)` 已经是新
物种，于是查的是**新表在它当前等级上的那一行**；满四招就走"要不要换掉一招"那套。
`src/pokemon.c:2288-2313` 的扫描条件是 `(lv << 9) == level << 9`，所以只认**正好这一
等级**的行，早先拒绝过的旧招不会再问。

端口此前只在升级那一刻按**当时物种**的表问过，于是：

- 绿毛虫 7 级进化成铁甲蛹：铁甲蛹 L7 的 HARDEN 没人教；
- 铁甲蛹 10 级进化成巴大蝴：巴大蝴 L10 的 CONFUSION 没人教（历代名场面）；
- 独角虫/铁壳蛹（BEEDRILL L10 FURY_ATTACK）、火恐龙→喷火龙（CHARIZARD L36
  WING_ATTACK）同理。

## 落地

- `Growth::learn_moves_at_current_level(mon, dex)`（`crates/firered-data/src/growth.rs`）：
  按新物种查 `moves_at_exact_level(species, mon.level)`（新增的"正好这一级"取表），
  走和升级学习同一套落位规则（空位直接学、满四招回一个待问列表），返回
  `(learned, asks)`。
- 三级学习流水线合并成 `learn_moves_in_range` + `place_level_move`：升级那条保持原样
  （累积取表 + 已会就跳过），进化这条用精确取表。
- `tick_evolution` 确认时：`evolve_to` → `learn_moves_at_current_level` → 记图鉴 →
  `IncrementGameStat(GAME_STAT_EVOLVED_POKEMON)`（`src/evolution_scene.c:784`）→
  号角/叫声/Congratulations → 学会的写 `Learned X!` 的 notice，满四招的进
  `pending_learns` 并开 summary 的 `PSS_MODE_SELECT_MOVE`。
- **一次输入吞掉**（`StartMenu::swallow_input`）：被确认进化那个 A 不能顺带把过场自己
  开的学习问句也答了——ROM 的提示框等的是"新按下的键"，所以屏幕起来的这一帧不读输入。
  `announce_learn_ask`（战斗结算与过场共用）都会置 1。
  - 这不是凭空的：不吞的话，脚本/驱动器一路按 A 就会让新招**悄悄顶掉第一格**——本轮
    实测到过（训练中的小拉达进化成拉达时 SCARY_FACE 顶掉 TACKLE，驱动器只会按 A 的
    战斗循环于是再也打不出伤害，m11 一路雪崩到 1207 场战斗 47 次全灭）。吞掉之后
    驱动器看到的是 `menu`，按 B 退出，和玩家一样。

## 测试

- `growth.rs::evolution_scene_learns_the_new_species_level_move`（新）：绿毛虫→铁甲蛹
  在 7 级学 HARDEN（绿毛虫自己 L7 是空的）、铁甲蛹→巴大蝴在 10 级学 CONFUSION、
  火恐龙 L16 那一行是空的所以什么都不学、已经会的不再问、满四招回一个 ask。
- `game.rs::evolution_scene_teaches_the_new_species_move`（新）：整条链——升级 →
  过场 → 学会 HARDEN（notice 是 `Learned HARDEN!`）、`GAME_STAT_EVOLVED_POKEMON`
  记 1；满四招那一路是队列 + summary 页，A 落在第 0 格。
- `game.rs::evolution_scene_learn_ask_ignores_the_confirming_press`（新）：一路按 A，
  确认那一帧的 A **不**落在刚起来的学习页上，队列还在。
- `game.rs::level_up_learns_ask_through_the_summary`（改）：学习页起来的这一帧吞输入，
  所以要点两下——第二下才落位。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1237 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **308 passed**（+1） |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（489.2 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明

- 进化过场自己的时长/取消窗口没动（M822 的形状）：`force=false` 那条可被 B 拦下，
  没人按键时按端口的窗口自动确认（原作是循环动画自己走完，A 并不能跳过）。
- 学习问句在端口里是"场上 summary 页"而不是过场里的对白框，所以它出现在过场**之后**
  的那一帧（`Congratulations!` 那行 notice 会被 `wants to learn …` 顶掉，和升级学习
  的既有取舍一致）。
