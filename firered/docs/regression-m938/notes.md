# M938 — 双打的中毒/灼伤一直在**沉默里**扣血（外加两条顺序钉住测试）

日期：2026-09-25。本片的开题是复核一份全测报告里点名的两条战斗类偏差：

> ① 双打回合末"先扣中毒、再回剩饭"，而且回血处没有排除零血量；② 觉醒力量固定 60 威力，
> 原作按个体值算威力与属性。

两条都**已经过期**（见 §1）。复核过程中真正捡到的是一个跨引擎的不一致：双打的回合末伤害
在扣血，但不打任何消息（§2）。顺带做了一轮跨引擎审计，给下一片排好了靶子（§4）。

## 1. 两条开题说法都是过期的

* **回合末顺序**：单打 `battle.rs:13227-13246` 与双打 `double_battle.rs:6146-6163` 的
  `ent_battler_chain` **逐项完全一致**，且与原作的枚举顺序一致
  （`src/battle_util.c:722-741`）：

  ```
  INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON → BAD_POISON → BURN →
  NIGHTMARES → CURSE → WRAP → UPROAR → THRASH → DISABLE → ENCORE → LOCK_ON →
  CHARGE → TAUNT → YAWN → ITEMS2
  ```

  ITEMS1（剩饭）在 POISON 之前 ⇒ 满血上限 160、当前 5 HP 的中毒携带剩饭者，**先回 10 再扣 10，
  最终 5 HP**（不是"从 0 回到 10"）。两套引擎都已经是这个顺序。

* **剩饭的判定**：原作是 `hp < maxHP && !moveTurn`（`src/battle_util.c:2626-2638`），
  **没有 `hp > 0`** 这一条。端口单打多写了一个 `*hp > 0 &&`（`battle.rs:12650` 那一带）——
  在那个位置它无害（链头已经跳过倒下的），双打与原件一致。留着不动，只在笔记里记一笔。

* **觉醒力量**：自 M569 起就按个体值算属性与威力，测试
  `hidden_power_uses_the_attackers_ivs` 一直绿。这份报告的这一条也是过期的。

## 2. 真正的缺口：双打的毒/烧不打消息

单打把中毒/灼伤走 `Step::Residual`，渲染时按状态给"（宝可梦名）hurt by poison! (N dmg)"
（`battle.rs:5313-5320`）；双打的 `ent_poison_burn`（`double_battle.rs:6315` 起）**只扣血**，
一条消息都不推 —— 玩家在双打里看到血条掉了一格，没有任何文字解释它为什么掉。

对原作：回合末伤害统一走 `BattleScript_DoTurnDmg` → 各状态自己的脚本
（`data/battle_scripts_1.s` 的 `BattleScript_PoisonTurnDmg` / `BattleScript_BurnTurnDmg`），
都会 `printstring` 一条 `STRINGID_PKMNHURTBYPOISON` / `STRINGID_PKMNHURTBYBURN`
（`src/battle_message.c:71-72` 那一带的 gBattleStringsTable）。也就是说原作**一定**会打。

改动（`double_battle.rs`，`b.mon.hp = b.mon.hp.saturating_sub(chip);` 之后）：

```rust
let name = b.mon.display_name().to_string();
let noun = match b.status {
    StatusCondition::Poison => "is hurt by poison!",
    StatusCondition::Burn => "is hurt by its burn!",
    _ => "is hurt!",
};
self.messages.push(format!("{name} {noun}"));
```

（坏毒与普通的毒共用 `StatusCondition::Poison` 这一支，原作也是同一个脚本分支。）

## 3. 两条顺序钉住测试

顺序这种东西一旦有人"顺手调一下"就会静悄悄地翻过去，所以给两套引擎各钉一条：
**判别的例子就是开题报告里那个**（满血 160、当前 5 HP、中毒 + 剩饭）—— 顺序错了会出现
"从 0 回到 10"这种明显不可能的画面，所以它值得一条测试。

* 单打 `the_end_turn_heals_before_it_poisons`（`battle.rs`）：`test_battle(42)`、max_hp 160、
  hp 100、speed 999、`LEFTOVERS` + `player_status = Poison`，断言 LEFTOVERS 那条
  `Step::ShowText` 的下标 < 玩家 `Step::Residual { status: Poison }` 的下标。
* 双打 `the_doubles_end_turn_heals_before_it_poisons`（`double_battle.rs`）：`session()`、
  `player[0]` 带 LEFTOVERS、`hp = max_hp - 40`、`status = Poison`、`player[1]` 换成 GASTLY，
  断言 `b.messages` 里 LEFTOVERS 那一行在 "hurt by poison" 那一行之前（这条同时也覆盖了 §2
  的修复 —— 之前它根本找不到那行 poison 消息）。

## 4. 顺带产出：一轮跨引擎审计（M939 的靶子）

沿着"双打里还有哪些 `ent_*` 缺消息/缺分支"这个角度扫了一遍（双打的 `ent_*` 逐个对原作
`battle_util.c` 的同一个 case 与它的 `BattleScript_*`），拿到七条有据可查的偏差，
**本片不落地，登记为下一片**：

| # | 位置 | 偏差 |
|---|---|---|
| 1 | `double_battle.rs:6108-6123` | `ent_weather` 算出 `immune` 后 `let _ = immune;` 丢掉 —— 沙暴照打岩石/地面/钢、冰雹照打冰系，还多打一条 "buffeted" |
| 2 | `double_battle.rs:6139-6162` | 双打没有 SPEED_BOOST 的回合末分支（单打有，`battle.rs:12659`）；NINJASK 在双打里永远慢一档 |
| 3 | `double_battle.rs:5868-5935` | 回合末伤害打倒宝可梦时不打 "fainted!"（只有换人那条），单打会打 |
| 4 | `double_battle.rs:6286-6311` + `battle.rs:12990` | 种子施加者倒下后仍然继续吸血打消息（原作 `battle_util.c:789-803` 要求接收方 `hp != 0`） |
| 5 | `battle.rs:13128-13145` | 单打的 REFLECT/LIGHT SCREEN/MIST/SAFEGUARD 到期**一条消息都不打**（双打会打） |
| 6 | `battle.rs:13110` | 单打的沙暴/冰雹复用 `Step::SeedDrain`，画面上是"is felled by the seed!" |
| 7 | `battle.rs` 九处换人（如 `9259-9267`） | 单打换人踩撒菱扣血不打消息（双打 `spikes_bill` 会打） |

下一片（M939）按"改一次能解锁多少"取 1、2、4、5、6：全部集中在回合末那条链上，
互相不冲突，且都能单测钉住。3、7 留到再下一片（3 会动到双打的消息顺序，7 有九处调用点）。

## 5. 还剩下的

* 那七条里未落地的 3、7；
* 原作的每回合场地天气续报（"…continues to fall"，`src/battle_util.c:624-711`）两套引擎都没有；
* 双打的 ENCORE 在 PP 归零时静默解锁（原作会打 "ENCORE ended!"），两套引擎同病；
* 措辞小差：双打写 "buffeted by the hail!"（原作 "pelted by HAIL!"）、梦魇写 "is tormented!"
  （原作 "is locked in a NIGHTMARE!"）。

## 6. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1393 passed / 0 failed / 10 ignored**（M932 的 1391 + 本片两条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M932 逐项相同 |
| playthrough | **13/13 里程碑**，592 战 / 5 白屏，1281.7s |
| 电池 21 阶段 | **全部 PASS**，43 分 04 秒（证据 `/tmp/m938/battery/`） |
