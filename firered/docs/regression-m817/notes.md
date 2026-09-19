# M817 — 捕获时的起名问句（顺手把 M816 那两行挪进战斗脚本）

## 缺口

`BattleScript_SuccessBallThrow`（data/battle_scripts_2.s:72-95）在那条链上还有两件：

```
	printstring STRINGID_PKMNDATAADDEDTODEX      ← "…data was added to the POKéDEX."
	waitstate
	setbyte gBattleCommunication, 0
	displaydexinfo                                ← 图鉴条目页（仍未做）
BattleScript_CaughtPokemonSkipNewDex::
	printstring STRINGID_GIVENICKNAMECAPTURED     ← "Give a nickname to the captured …?"
	waitstate
	setbyte gBattleCommunication, 0
	trygivecaughtmonnick BattleScript_CaughtPokemonSkipNickname
```

`trygivecaughtmonnick`（src/battle_script_commands.c:9789-9850）在**战斗里**开一个
YES/NO 窗口（(23,8)-(29,13)，`gText_BattleYesNoChoice` = "Yes\nNo"，光标默认第 0 行
＝YES，上下切换、A 确认、B 也算 NO），YES 走
`DoNamingScreen(NAMING_SCREEN_CAUGHT_MON, …)` 起名，NO 直接收下原名。

M816 把图鉴那行和"送电脑"那行放在了**战后 banner** 上，顺序也就跟原作错开了
（原作两行都在战斗里）。这一轮把它们挪回战斗脚本，并按原作加上起名问句。

## 落地

- `battle.rs`：
  - 新 `Step::NicknameAsk` 与 `BattlePhase::NicknameAsk { cursor }`——问句文字是
    `sText_GiveNicknameCaptured`（"Give a nickname to the\ncaptured {谁}?"），
    上下切换/确认都响 `SE_SELECT`（走既有的 `pending_sfx` 队列），YES 置
    `nicknaming`；
  - 三个由调用方预设的字段：`caught_new_dex`（新物种才印图鉴那行）、
    `transfer_line`（队伍满时那条"送到电脑"的整句——**盒子归场地层所有**，所以
    由它在开战时就算好名字，见下）、`nicknaming`；
  - 捕获脚本按原作顺序拼：Gotcha →（新物种）图鉴那行 →（非 SAFARI BALL）起名问句
    →（队伍满）送电脑那行 → End。
- `game.rs`：
  - 开野战时算出 `caught_new_dex` 与目标盒子（`pc_catch_destination`，即
    `SendMonToPC` 的那趟搜索：当前盒子起、满则顺延绕回），并把整句
    `transfer_line` 交给战斗（"Someone's PC" / `FLAG_SYS_NOT_SOMEONES_PC` 时
    "BILL'S PC"，盒名带 `“”`）；全满时那句明说 PC 满；
  - 战后按 `pending_catch_box` 把宝可梦放进**那句话点名的盒子**，
    `nicknaming` 为真时打开场地的起名画面（`ScriptOverlay::Naming`：队伍新成员，
    或刚落进盒子的那一只）。
  - M816 那两行 banner 输出随之删掉（现在由战斗脚本印）。

## 测试

- `game.rs::the_catch_asks_for_a_nickname_in_the_battle`（新）：用一个"空闲帧推进
  + 只在问句出现时按键"的驱动跑两次捕获——**NO**（下移一行再 A）留下物种名、不开
  起名画面；**YES**（直接 A）战后 `script_overlay_kind() == Some("naming")`。
  （注意 `finish_turn` 每帧按 A，会把问句直接答成 YES，所以这里改用空闲帧。）
- `game.rs::a_full_party_sends_the_caught_mon_to_the_pc`（M816 那条）：断言改成
  "战斗结束、宝可梦进了盒子"——原文那两行现在由战斗脚本印。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1230 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（486.8 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 顺带修掉：起名画面在调试状态里"看不见"

跑通流程时 m08 卡在 Route 3（抓第二只宝可梦那条差事之后"走不动"）：端口的状态
`mode` 只把**开场**的起名键盘（`name_entry`）报成 `"name"`，
`ScriptOverlay::Naming`（场地那条起名画面，M576 起就有、M817 第一次在主线里被自动
触发）落到了默认分支——驱动看不见它，却一直被它吃掉按键。现在两种起名画面都报
`"name"`；跑通流程里 `fight` / `catch_mon` 都按 NO 答那一问，`nav_to` /
`clear_prompts` 也会 B 掉遗留的起名画面。

## 还欠的

- **`displaydexinfo`**：新物种那条**图鉴条目页动画**（全屏条目 + 页眉）仍缺，是这条
  脚本上最后一块。
- SAFARI BALL 那条分支另走 `BattleScript_SafariNoIncGameStat`，本轮的实现按原作的
  "跳过计数、也不问起名"处理。
