# M944 — 自动补位那一步也要看撒菱的脸色（入场特性分支）

日期：2026-09-25。M941 把 `Cmd_switchineffects`（`src/battle_script_commands.c:4968-5016`）的
`if / else` 读出来时留了一个尾巴：**`Step::AutoSwitchBackup` 的显示处理器**（玩家倒下后
自动补位那一步）没有 `Pokedex`（`apply_step_text` 手上没有），所以"踩到撒菱就闭嘴"这条规则
在那里一直没生效，而且它走的是旧的 `switchin_ability_texts`（只有气象/TRACE），
**补位上场的那只永远不会触发 INTIMIDATE**。本片把这个尾巴收掉。

## 1. 让显示路径也能判断"有没有踩到菱"

`Battle` 上早就有一个缓存类型 id 的先例：`steel_type_id`（`battle.rs:2802`，`MAGNET_PULL`
的逃脱画面用；在 `update` 里从 dex 取一次，`battle.rs:3744`）。照它加一个
`flying_type_id`（默认 255）并在同一行一起取。

于是显示路径可以用不依赖 `Pokedex` 的三条判断复现原作的闸门
（`:4971-4975` + `:5014-5016`）：

```rust
let claimed = self.enemy_spikes > 0
    && self.player.ability.as_deref() != Some("LEVITATE")
    && !self.is_type(&self.player, self.flying_type_id);
```

`claimed` 为真时**不放**入场特性那句（原作走撒菱分支、`else` 里的
`AbilityBattleEffects(ABILITYEFFECT_ON_SWITCHIN)` 根本跑不到）；为假时走
`switchin_lines`，也就是 M941 新加的那条"这一只自己的入场特性"路径 —— 所以
**补位上场的那只现在会真正降对手一档攻击**，而不是像以前那样只在气象/TRACE 里挑一句。

## 2. 测试

`the_auto_switch_fires_intimidate_unless_spikes_claim_it`（`battle.rs`）：沿用既有的
`Step::AutoSwitchBackup` 驱动手法（自己写脚本、`phase = Resolving`、按 A 跑满一回合），
队里带一只 INTIMIDATE 的 GROWLITHE：

| 场景 | 断言 |
|---|---|
| 场上没有撒菱 | 补位上来之后 `enemy_stages.attack == -1` |
| 玩家一侧铺了一层撒菱 | `enemy_stages.attack == 0`（特性被账单挡下） |

## 3. 这片**没有**解决的部分（下一片的靶子）

* **`tryfaintmon_spikes` 的级联**（M940/M941 笔记里那条"计划与显示要挑同一只"）：
  补位路径仍然是"计划时按 `hp > 0` 挑第一只、显示时再挑一次"，如果账单正好把那一只打到 0，
  两者会挑到不同的宝可梦，踩菱那句就可能报错名字。真正的修法是把"挑哪一只"在计划时定死
  并随 `Step::AutoSwitchBackup` 传下去（该步目前无字段，11 处 push + 5 处测试要一起改）。
* `ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN)`（原作 `else` 分支的第二半）没建模：
  它只有两个持有物分支 —— `HOLD_EFFECT_DOUBLE_PRIZE`（AMULET_COIN，换人不做事）与
  `HOLD_EFFECT_RESTORE_STATS`（WHITE_HERB / MENTAL_HERB 换人时消掉下降的能力），
  而端口本来就没有这两件道具的战斗语义（M939 那轮审计也记过），所以它是"先有道具再有它"。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1408 passed / 0 failed / 10 ignored**（M943 的 1407 + 本片一条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M943 逐项相同 |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，865.2s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，36 分 13 秒（证据 `/tmp/m944/battery/`） |
