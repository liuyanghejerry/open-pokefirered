# M770 — 薰衣草镇 NAME RATER 回语料：改名整条走脚本

薰衣草镇 2 号民居的姓名鉴定师此前是手写的一条龙（自造问候、自造"哪一只"、自造两个
尾声）。原作是 `LavenderTown_House2_EventScript_NameRater` + 三个小 special。这轮补齐、
让他跑自己的脚本；手写那条留作脚本缺失时的兜底。

## 一、原作执行层（照抄用）

- 脚本（data/maps/LavenderTown_House2/scripts.inc:4-60）：问候 YES/NO → `ChoosePartyMon`
  + `waitstate` → `GetPartyMonSpecies` 挡蛋 → `BufferMonNickname` + `IsMonOTIDNotPlayers`
  （按 OT id）→ `IsMonOTNameNotPlayers`（按 OT 名，`gStringVar1`）→ "要给它更好的名字吗"
  YES/NO → `call EventScript_ChangePokemonNickname`（`fadescreen` + `special
  ChangePokemonNickname` + `waitstate`）→ `NameRaterWasNicknameChanged` 分两个尾声。
- 三个 special（都在 src/field_specials.c）：`IsMonOTIDNotPlayers`（:1677-1683，OT id 比
  `GetPlayerTrainerId()`）、`IsMonOTNameNotPlayers`（:529-537，OT 名比 `playerName`，顺带把
  OT 名写进 `gStringVar1`）、`NameRaterWasNicknameChanged`（:1619-1627，拿 `gStringVar3`
  ——命名屏开屏时的那份名字——和当前昵称比；当前昵称同时写进 `gStringVar1`，两个尾声的
  `{STR_VAR_1}` 都读它）。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| A 键分支 | 直接进手写 `name_rater_interact` | 先 `start_object_script`（语料），不成就回手写 |
| special | 无 | 三个都落地：`IsMonOTIDNotPlayers`（比 `Mon.ot_id != trainer_id`）、`IsMonOTNameNotPlayers`（比 `player_name`，OT 名进 STR_VAR_1）、`NameRaterWasNicknameChanged`（比 `script_strings[2]` 与当前昵称，昵称进 STR_VAR_1） |
| 抽取器 | — | `SPECIALS` +3，重生成：`LavenderTown_House2_EventScript_NameRater` 从 `runnable: false` 变 true（object scripts 1228 → **1229**，非可跑脚本的 gap 列表 22 → **21** 条） |

两个接口上的细节值得记：

1. 脚本走的是 `special ChoosePartyMon`（端口的 `PartyPick::ScriptChooseMon`，答案进
   VAR_0x8004），**不是**端口手写那条 `PartyPick::NameRater`——所以语料流程与手写流程在
   队伍页这一步就分开了。
2. 命名屏是 `ScriptOverlay::Naming`，键盘的 `NameEntry` 住在 overlay 里面（不是
   `FireRedGame::name_entry`，那是新游戏命名用的）。原来那条测试按 `name_entry` 找键盘，
   改成按 overlay 找才通。

## 三、手写那条的去留

`name_rater_interact` / `name_rater_answer` / `rater_picked` /
`name_rater_rename_answer`（以及 `ChoiceAction::NameRater*`、`PartyPick::NameRater`）留着
当兜底，与 M768/M769 的育婴屋手写路径同一个政策：语料脚本在时它不可达，测试里那条同名的
用例（`the_name_rater_keeps_the_same_name_too`）直接调它，注释里写明它测的是兜底。将来若
要清掉，删这四个函数 + 两个 `ChoiceAction` + 一个 `PartyPick` + 它们的 dispatch 臂即可。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**（改名那条与两条
  拒绝都改成真按键跑语料；同名的兜底用例保留并注明）
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts 1229 runnable、
  gap 列表 22 → **21** 条、校准 4/4
