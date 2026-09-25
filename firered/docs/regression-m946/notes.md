# M946 — NIGHTMARE 的两句文案换回原作

日期：2026-09-25。M939 那轮跨引擎审计的最后一条残留是措辞：双打把梦魇的每回合那句写成
"is tormented!"。这一片顺着把 **NIGHTMARE 的两句**（落下那一下 + 每回合）在两套引擎里
都换成原作的原文。

| 场合 | 原作 | 单打（改前） | 双打（改前） |
|---|---|---|---|
| 落下 | `STRINGID_PKMNFELLINTONIGHTMARE` = "{X} fell into a NIGHTMARE!"（`src/battle_message.c:198`，脚本 `BattleScript_NightmareWorked`，`data/battle_scripts_1.s:1461-1469`） | "The foe began to have nightmares!" | "{X} began having a nightmare!" |
| 每回合 | `STRINGID_PKMNLOCKEDINNIGHTMARE` = "{X} is locked in a NIGHTMARE!"（`:199`，脚本 `BattleScript_NightmareTurnDmg`，`:3791-3792`） | "It is being tormented by its nightmare!" | "{X} is tormented!" |

改后四句都按原作的句式，并带上目标/受害者的名字（沿用端口既有的名字约定：玩家一侧直接
用 `display_name()`，对手一侧用 `foe_name()`）。

## 1. 顺带的一处结构修正

单打的 `ent_nightmares` 原来是「先拿 `&mut self.player.hp`，再在旁边算名字」——加上名字之后
借用冲突（`cannot borrow self.player as immutable because it is also borrowed as mutable`），
所以把名字提到 HP 借用**之前**取。这不是行为变化，只是把取名的时机往前挪。

## 2. 测试

* 既有的 PRESENT/NIGHTMARE 测试里那句断言跟着改成
  `ends_with("fell into a NIGHTMARE!")`；
* 同一测试的**第二个** `plan_turn`（每回合那一跳）原来把步列表丢掉了，现在留下来断言
  `ends_with("is locked in a NIGHTMARE!")` —— 于是两句都被钉住。

## 3. 还剩下的（靶子顺序不变）

* `tryfaintmon_spikes` 的级联（M945 笔记 §3 那条：被账单打死的补位应当场倒下再挑下一只）；
* 脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 161 帧整段 53848 px）；
* 音频码率（单曲 1 MB 上限）、像素尾巴（`f000..f078` 14396 / `f079..f093` 14224 px）；
* `ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN)`（先有 WHITE_HERB / MENTAL_HERB 才有它）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1409 passed / 0 failed / 10 ignored**（与 M945 同数：本片是换措辞 + 补断言，没有新增测试函数） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M945 逐项相同 |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，864.5s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，35 分 56 秒（证据 `/tmp/m946/battery/`） |
