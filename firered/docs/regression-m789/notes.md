# M789 — 训练家旗标与殿堂入口：`cleartrainerflag` / 清旗标 / 两个 special

这一轮把联盟那两段"整段都是数据、端口缺件"的链条补齐：**殿堂 `OnFrame`** 与它调用的
`EventScript_SetDefeatedEliteFourFlagsVars`。缺的件是四个小东西，补完之后殿堂的进入脚本
第一次在抽取器里变成 `runnable`。

## 一、原作执行层（照抄用）

- `ScrCmd_settrainerflag` / `ScrCmd_cleartrainerflag`（`src/scrcmd.c:1919-1933`）→
  `SetTrainerFlag`/`ClearTrainerFlag`（`src/battle_setup.c:886-894`）：**同一个位**
  （`TRAINER_FLAGS_START + id`）的置/清。`EventScript_ResetEliteFour`
  （`data/scripts/hall_of_fame.inc:24-37`）用五个 `clearflag FLAG_DEFEATED_*`、六个
  `cleartrainerflag TRAINER_CHAMPION_*` 与 `setvar VAR_MAP_SCENE_POKEMON_LEAGUE, 0`
  把四天王与冠军复位（再战流程）。
- `EventScript_SetDefeatedEliteFourFlagsVars`（:1-8）：`clearflag
  FLAG_HIDE_POSTGAME_GOSSIPERS` → `call EventScript_ResetEliteFour` →
  **`special Script_UpdateTrainerFanClubGameClear`**（`trainer_fan_club.c:59-72`：把
  脱粉计时器减半、置状态，并清四位后期成员的隐藏旗标）→
  `specialvar VAR_RESULT, IsNationalPokedexEnabled` → 没有全国图鉴就把
  `VAR_MAP_SCENE_PALLET_TOWN_OAK` 置 2（大木的升级场景）→ `EventScript_ResetLegendaries`。
- **`special EnterHallOfFame`**（`src/post_battle_event_funcs.c:12-72`）：`HealPlayerParty`
  → `FLAG_SYS_GAME_CLEAR`（首次置位，之后只读）→ `GAME_STAT_FIRST_HOF_PLAY_TIME`（只在
  0 时写首次进殿的时分秒）→ `SetContinueGameWarpStatus` +
  `SetContinueGameWarpToHealLocation(HEAL_LOCATION_PALLET_TOWN)` → **每个健康非蛋的
  队员拿一枚冠军缎带**（有就给 `GAME_STAT_RECEIVED_RIBBONS` 与 `FLAG_SYS_RIBBON_GET`）
  → 进殿堂画面。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 执行器 | 只有 `settrainerflag` | 加 `cleartrainerflag`（把该训练家从 `defeated_trainers` 里去掉并清 `blocked_gates`）；抽取器 `SUPPORTED` 同步 |
| `clear_flag` | 只动 `flags`/`story_flags` | 遇到 `FLAG_DEFEATED_<TID>` 时**同时清掉训练家记录**（原作是同一个位，两种拼法必须一起走） |
| `special` 派发 | 有 `Script_IsFanClubMemberFanOfPlayer` 等 | 加 `Script_UpdateTrainerFanClubGameClear`（复用端口已有的 `fan_club_game_clear`）与 `EnterHallOfFame` |
| 冠军流程 | 内联的"记录 + 粉丝club + 国图鉴 + 片尾" | 抽成 `enter_hall_of_fame()`（**原作 `EnterHallOfFame` 的全部步骤** + 端口自己的场面胶水），冠军败战与 `special` 共用一份 |
| `Mon` | 没有缎带字段 | 加 `champion_ribbon: bool`（`#[serde(default)]`，旧存档默认 false） |

结果：`PokemonLeague_HallOfFame_OnFrame` 从 `gap: command cleartrainerflag` 一路走到
**`runnable: true`**（map_scripts 的 runnable 计数 181 → **182**）。

## 三、一处刻意的例外：殿堂房间仍走手写

脚本 `runnable` 之后，殿堂房间的 `OnFrame` 会在进房时接管场面——但它的中段是
`dofieldeffect FLDEFF_HALL_OF_FAME_RECORD`（**殿堂录像特效**，端口还没做），脚本会停在
那里。所以 `PokemonLeague_HallOfFame` 进了 `MAP_SCRIPTS_HAND_WRITTEN` 表（带原因），
手写的问候/记录场面仍是这一房间的权威——等录像特效落地再摘。

## 四、测试

新增 `league_reset_and_hall_of_fame_entry`：跑语料的 `EventScript_ResetEliteFour`
（两种拼法的旗标都被清）、`EventScript_SetDefeatedEliteFourFlagsVars`（散去的吃瓜群众、
粉丝club 的场景变量、大木的国图鉴行），以及 `enter_hall_of_fame()` 的治伤、
`FLAG_SYS_GAME_CLEAR`、全员缎带 + `FLAG_SYS_RIBBON_GET`、首次进殿的时间戳（第二次不再写）
与记录逐条入册。

## 五、留着的差距

1. `FLDEFF_HALL_OF_FAME_RECORD`（殿堂录像：六只队员的展示屏）未实现——殿堂房间因此仍是
   手写。
2. 原作的首次进殿还会发 AURORA/MYSTIC TICKET（REVISION ≥ 0xA 分支）；端口把这两张票交给
   一岛的 Celio 场景，保留现状并在本轮注明。

## 六、电池

- `cargo test -p firered-app --lib`：**1221 passed / 0 failed / 5 ignored**（+1 新用例）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**12/12**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
