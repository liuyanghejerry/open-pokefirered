# M728 — 训练家战的开场过渡（共用的 `Task_Intro` + 两行表的选段）

M723/M727 把**野生**遇敌的开场交还了原作（选段 + SLICE + 山洞黑幕），但训练家战
在端口里一直是"说完话直接进战斗"：原作那条 `CreateBattleStartTask(
GetTrainerBattleTransition(), 0)` 的完整开场——灰闪、本体、压黑——一格都没有。

## 一、原作是什么

`src/battle_setup.c:296`（`DoStandardTrainerBattle` 一类的入口）与
`GetTrainerBattleTransition`（:627-658）：

```
训练家类覆盖（先看类，不看地图）：
  TRAINER_CLASS_ELITE_FOUR → B_TRANSITION_LORELEI / BRUNO / AGATHA / LANCE
  TRAINER_CLASS_CHAMPION   → B_TRANSITION_BLUE
  （秘密基地对手 → BLUE；端口把这一族都并成 Transition::Mugshot，仍是缺口）
否则：
  minPartyCount = 双打 ? 2 : 1
  transitionType = GetBattleTransitionTypeByMap()        // 与野生同一套
  enemyLevel  = GetSumOfEnemyPartyLevel(id, minPartyCount)
  playerLevel = GetSumOfPlayerPartyLevel(minPartyCount)
  enemyLevel < playerLevel ? 行[0] : 行[1]
```

两个求和函数的细节（端口此前只有野生的那条、而且还取错了）：

- `GetSumOfEnemyPartyLevel`（:511-540）：训练家队伍定义里**前 `minPartyCount` 只**
  的等级和，`partySize` 不足时取全部；
- `GetSumOfPlayerPartyLevel`（:542-556）：队伍里前 `minPartyCount` 只
  **未倒下（HP != 0）、非蛋、非空**的等级和 —— 不是全队等级和。

行表（:95-101）：

```
                     [0]                 [1]
TRANSITION_TYPE_NORMAL  POKEBALLS_TRAIL   ANGLED_WIPES
TRANSITION_TYPE_CAVE    SHUFFLE           BIG_POKEBALL
TRANSITION_TYPE_FLASH   BLUR              GRID_SQUARES
TRANSITION_TYPE_WATER   SWIRL             RIPPLE
```

选出来的本体和野生一样走 `sTaskHandlers`：`Transition_StartIntro` 起
`Task_Intro`（`CreateIntroTask(0, 0, 2, 2, 2)`，32 帧两次灰闪）→
`Transition_WaitForIntro` 等它结束 → `Transition_StartMain` 起本体 →
`Transition_WaitForMain` 等本体结束（本体自己收尾时 `FadeScreenBlack()`）。

### `POKEBALLS_TRAIL` 本体（顺带把语义查清了，这一轮没做）

- `PokeballsTrail_Init`：把 BG0 的**图块**前两格换成 `sliding_pokeball.bin`
  （tile0 全 0、tile1 全 0xF），`CpuFill32(0, tilemap, BG_SCREEN_SIZE)` 清掉 BG0
  的整张 tilemap，并把 `sliding_pokeball.pal` 装进调色板 15（其中 index 15 = 黑）。
- 场地**不在 BG0**：`src/field_camera.c:79-81` 只滚 BG1HOFS/BG2HOFS，`HBlankCB_Slice`
  也是滚 BG1/BG2/BG3 —— 所以 BG0 是过渡自己的图层，清掉它不会抹掉场地，
  球飞过时在场上（BG0）留下的黑条才看得见。
- `PokeballsTrail_Main`：5 个球，`x` 从 `-16`（左）或 `256`（右）开始，`y = i*32+16`，
  延迟 `{0, 16, 32, 8, 24}`，首球侧 `Random() & 1`、之后逐球翻转。
- `SpriteCB_FldEffPokeballTrail`：速度 `±8` 像素/帧，每跨进一个新的 tile 列就在
  **该列**写 4 格高的黑条（`SET_TILE(ptr, posY-2..posY+1, posX, 1)`，调色板 15）——
  于是整屏被 5 条 32 像素高的横带依次抹黑。

## 二、这一轮做了什么

- `crates/firered-app/src/game.rs`：
  - `TrainerIntro { transition, frame, faded }`：训练家战**照旧先把战斗建好**
    （脚本的 `trainerbattle` 等待、端口的各种 `battle.is_some()` 判定都不用改），
    但场地持有帧，直到 32 帧灰闪 + 本体（缺口：立刻结束）+ 一帧
    `FadeScreenBlack` 走完，下一帧才把帧交给战斗。tick 分支放在**双打分支之前**
    （双打也是训练家战，同样要等开场）；
  - 行选择：`GetTrainerBattleTransition` 的类覆盖 + `minPartyCount` 两边的等级和；
  - 顺带修了**野生**侧的一处规则：`GetSumOfPlayerPartyLevel(1)` 是第一只未倒下的
    队伍成员的等级，端口原来拿的是全队等级和（背包里有高等级后备时选段会错）；
  - 绘制：开场期间不画战斗（场地照画、`apply_palette_fade` 照旧）。
- 调试协议：模式多一个 `trainer_intro`（`mode` 链里排在 `battle` 之前），状态多
  一个 `tintro`（frame / id）；`not_battle` 判定把 `trainer_intro` 也算进"战斗链"。
  harness 侧 `frlg.py` 的 `in_battle_chain`、`playthrough_frlg.py` 与
  `content_regression.py` 里枚举"战斗链模式"的几处同步加上。
- 测试助手：`pump_trainer_intro`（`press` / `step` / `pump_sight` 的尾部都会调用），
  `assets/golden/sight.jsonl` 按新时序重生成。

## 三、测试

- app：`trainer_battle_intro_runs_the_blinks_then_hands_over`（32 帧灰闪 + 本体 +
  一帧黑 = 34 帧，期间 `battle` 已在但持有帧的是场地，之后交给战斗）；
  `trainer_battle_intro_picks_the_row_by_levels`（同一位 L6 训练家对 L5/L30 先手
  分别取 ANGLED_WIPES / POKEBALLS_TRAIL；双打按**两只**求和所以 L30+L5 对
  L24+L24 取行[1]；同一组人换到山洞地图走 CAVE 行取 BIG_POKEBALL）。
- golden trace：`assets/golden/sight.jsonl` 重生成（Route 3 的 Calvin：sight →
  trainer_intro 12 条记录（`tintro.id = 0x15`）→ battle）。
- harness：`in_battle_chain` / `wait_until("not_battle")` 等把 `trainer_intro`
  与 `encounter`/`sight` 同等对待。

## 四、电池

- `cargo test -p firered-app --lib`：**1179 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**295 通过**。
- content regression：**23/23**（`/tmp/cr-m728/report.json`）。
- playthrough：**11/11 pass**，469 战、8 次白屏、447.9s
  （`/tmp/pt-m728/`；训练家战（含双打）全程走新的开场，节拍与上一轮一致）。
- `extract_object_scripts.py --check` / `extract_movements.py` /
  `extract_heal_locations.py` / `extract_local_ids.py` / `extract_texts.py`
  全部 "up to date"；`verify_story_text.py` 191 行、0 差异。

## 五、还没做的（下一轮候选）

- **`POKEBALLS_TRAIL` 本体**：语义已在上文查清，缺的是 32x32 的球美术
  （`graphics/battle_transitions/sliding_pokeball.png` + `.pal`，端口还没有这个
  资产）与"球列上的 4 格黑条"这条绘制路径（端口是 RGBA 后处理，照
  `slice_transition`/`clockwise_wipe` 的写法即可，不需要真的动 tilemap）。
- CAVE 行的 `SHUFFLE` / `BIG_POKEBALL` 与水档 `SWIRL` / `RIPPLE`、闪档
  `BLUR` / `GRID_SQUARES` 仍全是缺口。
- Elite Four / Champion 的 mugshot（`Transition::Mugshot`，端口只到"选出来"）。
- 野生路径的 `FadeScreenBlack` 与建战斗**同帧**（M723 留下的形状），训练家路径
  跨了一帧；两边要完全一致得再动一次野生时序。
