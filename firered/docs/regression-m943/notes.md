# M943 — 天气每回合的那句"还在下"与 ENCORE 的第二个出口

日期：2026-09-25。M942 那份复核把"两套引擎还缺的原作文案"列成了两条：**每回合的场地天气续报**
与 **ENCORE 的 PP 归零解锁**。本片把这两条补齐（纯文案 + 分支，不改数值）。

## 1. 天气：原作每回合都报一次，收场时各说各的

原作的场地段（`src/battle_util.c:624-711`）每个天气都有自己的三句：

| 天气 | 起（原有，不动） | **每回合续报** | **收场** |
|---|---|---|---|
| 雨 | It started to rain!（既有） | `Rain continues to fall.` | `The rain stopped.` |
| 大晴天 | The sunlight turned harsh!（既有） | `The sunlight is strong.` | `The sunlight faded.` |
| 沙暴 | A sandstorm brewed!（既有） | `The sandstorm rages.` | `The sandstorm subsided.` |
| 冰雹 | It started to hail!（既有） | `Hail continues to fall.` | `The hail stopped.` |

出处：`gRainContinuesStringIds` / `gSandstormHailContinuesStringIds`
（`src/battle_message.c:922-946`）、`gSandstormHailEndStringIds`（`:931-935`）、
`BattleScript_SunlightContinues` / `BattleScript_SunlightFaded` /
`BattleScript_RainContinuesOrEnds`（`data/battle_scripts_1.s:3150-3198`）。

端口原来只有一句笼统的收场（"The weather cleared out!"），**每回合一句都不打**。改成：

* 计时归零那一回合 → 各自那句收场；
* 其余回合（还在场） → 各自那句续报；
* `weather_permanent`（永久天气）不递减，但原作的**报句在时长判断之外**
  （`battle_util.c:640-652` 那几支），所以照报。

顺序也对得上：原作是"先报这一句，再进 `BattleScript_DamagingWeatherContinues` 的
逐只掉血循环"（`data/battle_scripts_1.s:3158-3180`），端口就是把续报推在
`ent_weather_chip` 那几个 `Step::Chip` 之前 —— 所以"沙暴还在肆虐"排在"谁被吹到了"之前。

两个引擎共用两张表（`battle::weather_continues_line` / `weather_ended_line`，
`pub(crate)`）。

## 2. ENCORE：PP 归零那条路也要出声

原作 `ENDTURN_ENCORE`（`src/battle_util.c:1006-1013`）有**两个**出口：计时归零，
以及**被锁的那招 PP 归零**（`pp[...] == 0` → `encoredMove = 0; encoreTimer = 0`），
两个都跑 `BattleScript_EncoredNoMore`，也就是都打 `{X}'s ENCORE ended!`。端口只在前一个
出口出声，后一个悄悄解锁 —— 单打（`battle.rs` 的 `ent_encore`）与双打
（`double_battle.rs` 的同名函数）都补上了。

## 3. 测试

| 测试 | 钉住什么 |
|---|---|
| `battle::tests::the_field_pass_announces_the_weather_each_turn` | 沙暴还在时打 "The sandstorm rages."，最后一回合改打 "The sandstorm subsided." 且天气归零 |
| `battle::tests::an_encore_that_runs_out_of_pp_announces_itself` | PP 归零的出口解掉锁并打那句 |
| `double_battle::tests354::an_encore_that_runs_out_of_pp_announces_itself_in_doubles` | 同上（双打侧） |
| `double_battle::tests354::weather_applies_in_doubles`（改） | 原来断言的是那句笼统收场；现在断言 "The sandstorm rages." 与 "The sandstorm subsided." |

## 4. 还剩下的

* 双打的天气起手文案与单打各自一份（`Rain started to fall!` 等），没有像收场/续报这样共用；
  两边目前一致，但值得哪天抽成同一张表。
* `B_WEATHER_RAIN_DOWNPOUR`（"The downpour continues."）在 FRLG 的正片里用不到，没做。
* 上一片（M942 笔记 §2）列的其余靶子不变：音频码率、送出场景的像素尾巴、
  补位路径的 `tryfaintmon_spikes` 级联、`ITEMEFFECT_ON_SWITCH_IN`。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1407 passed / 0 failed / 10 ignored**（M941 的 1404 + 本片三条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M941 逐项相同 |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，864.7s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，36 分 14 秒（证据 `/tmp/m943/battery/`） |
