# M573：把音频缺口收干净 —— `MUS_CREDITS` 进库、SE 255/255、叫声 388/388

M556 之后音频只剩三件事没做完：结局曲没渲（通关是无声的）、SE 库差 32 个 id、
叫声表差 2 个样本。这一轮全清，外加 M556 记下的"双打残血提示"。

## 1. `MUS_CREDITS`：为什么这么渲、多大

- **它在原作里怎么播**：`IndigoPlateau_Exterior` 的 ON_TRANSITION 里
  `call_if_eq VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR, 1, …_EventScript_PlayCreditsMusic`
  → `playbgm MUS_CREDITS, 0`（data/maps/IndigoPlateau_Exterior/scripts.inc:6-13，
  第二个参数是 `save`，0 = 不记为地图音乐）。玩家被
  `SetWarpsToRollCredits`（src/hall_of_fame.c:699-707）送到联盟门口那一刻起响。
- **循环还是单次**：`.mid` 的 `[`/`]` 标记是 `(0, 11648)` ticks，正好覆盖整首
  249.181 s（`loop_end_tick` 等于最后一个音符的结束 tick），所以**"一个循环"
  就是全曲**，按循环渲不会丢内容；端口的分支里它会一直循环下去（与原作把这首
  交给 BGM 播放器一致）。
- **体积取舍（本轮唯一的破例）**：
  - 默认的单曲闸门是 1 MB（M554 定的）。249 s 在 1 MB 下只能取 ~1.5 kHz——
    按里程碑的说法那已经"听不出原曲"了。
  - 于是给这一首**单独 8 MB 上限**（`convert.py` 的 `BGM_SONG_CAP_OVERRIDES`），
    采样率阶梯因此取到顶档：**8 kHz 立体声、16-bit、7 973 828 B（7.6 MiB）**，
    `rate_capped: false`（没有降采样）。
  - 没走"降成单声道"（体积减半）：库里其余 90 首都是立体声渲染、混音器按
    立体声声像播放，这首唯一破例会让它听起来和别处不是一套东西。
  - 没走"再压采样率"：同上，且这是全游戏最长的一首，也是最该保真的一首。
  - 整集上限 55 → **64 MiB**；现在 **91 首 / 59.2 MiB（62 031 280 B）**。
  - **本轮 assets/bgm 新增 7 973 828 B（7.6 MiB）**，就这一个文件。
- **转换器顺手加的 resume**：index 里已有、WAV 也还在的曲子不再重渲——本轮
  只渲了这 1 首（15.8 s），其余 90 首原样保留（条目与字节数都对得上才复用）。
- **接线**（这是真正的缺口，不只是资产）：M564 把过场做通了，但那次让音乐跨图
  延续（`keep_music_on_map_load = true`），ROM 的 `playbgm MUS_CREDITS, 0`
  **从没发出去**。现在 `enter_map` 的"音乐跨图保留"分支里按原作补上：目标是
  `IndigoPlateau_Exterior` 且 `VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR == 1` 时
  发 `PlayBGM(MUS_CREDITS)`（`crates/firered-app/src/game.rs`，enter_map 的音乐
  段）——效果就是殿军战/Hall of Fame 的曲子一直响到落地，落地即接上结局曲。

## 2. SE：223 → 255（整库渲满）

- **缺口逐个查清**（M556 之后差的 32 个 id，全部有 MIDI、全部可渲）：
  | 类别 | 条数 | 例子 | 结论 |
  |---|---|---|---|
  | ROM 的代码/脚本**都不播**（原作自己的死条目） | 21 | `SE_FU_ZAKU`、`SE_TRUCK_STOP/UNLOAD/DOOR`、`SE_BALLOON_BLUE/YELLOW`、`SE_ROULETTE_BALL/2`、`SE_TAILLOW_WING_FLAP`、`SE_CONTEST_CONDITION_LOSE/HEART/CURTAIN_RISE/ICON_CHANGE/ICON_CLEAR`、`SE_BERRY_BLENDER`、`SE_BRIDGE_WALK`、`SE_ICE_STAIRS`、`SE_INTRO_BLAST`、`SE_ORB`、`SE_POKENAV_OFF`、`SE_DEX_SEARCH` | 渲（成本 ~0.4 MB，且以后接系统就有声） |
  | ROM 会播、端口暂时没有系统 | 11 | 宝可梦笛的七个音 `SE_NOTE_D/E/F/G/A/B/C_HIGH`、天气床 `SE_THUNDERSTORM`/`SE_DOWNPOUR`、`SE_M_ENCORE2`、`SE_POKE_JUMP_SUCCESS` | 渲（同上） |
  | 不在 SE 库里的 | 1 | id 0 = `MUS_DUMMY`（音乐库的哑歌） | 不适用 |
- **结果：255/255**（SE 库的 id 是 1..255，id 0 属于音乐库），
  **4 440 400 B（4.23 MiB）**，本轮新增 32 条 / 485 448 B。
  数据层断言改成"1..255 全有样本 + 48 个必在 id"。
- **哪些真的有调用点**：端口代码点名的仍是 43 条（M556 的数）；这 32 条里
  `SE_NOTE_*`（宝可梦笛）、天气两首在端口的对应系统做完之前不会有调用点，
  其余 21 条原作自己也不播，**渲它们只是让"任何请求都不会落到没有样本的 id"**，
  这是本轮"收干净"的口径。

## 3. 叫声：386 → 388（整表渲满）

- 差的两个是 `gCryTable` 的第 265/268 项：`Cry_Unused265` / `Cry_Unused268`。
  它们**有各自的样本文件**（`sound/direct_sound_samples/cries/unused_265.wav`
  与 `unused_268.wav`），但落在 OLD_UNOWN 段（251..275），而原作把这一整段都
  指向未知图腾的 200 号叫声（`cries::cry_id_map` 的同一段规则），**任何物种都
  够不到它们**——不是端口漏渲，是这两条本来就没有物种。
- 现在照样渲出来，index 里标 `unreachable: true`，`cry_of_id(265/268)` 能解析；
  合成名字是 `UNUSED_265` / `UNUSED_268`（它们不是物种，`pokedex` 里没有）。
- **结果：388/388、3 166 881 B（3.02 MiB）**，本轮新增 ~10 KB。

## 4. 双打残血提示（M556 记的缺口，本轮补上）

- **原作**：`HandleLowHpMusicChange`（src/battle_gfx_sfx_util.c:811-832）在双打里
  多一层条件——进红带时只有**搭档没在响**才 `PlaySE(SE_LOW_HEALTH)`；出红带时
  单打直接停，双打要**搭档也没在响**才 `m4aSongNumStop(SE_LOW_HEALTH)`
  （`battlerId ^ BIT_FLANK`）。
- **端口**：`DoubleBattle` 新增 `low_hp_song: [bool; 2]` 与 `sync_low_hp_sound`
  （`crates/firered-app/src/double_battle.rs`），`update_ui` 每帧照两只玩家宝可梦
  的血条等级起停，`DPhase::Done`（战斗结束）也停。请求照旧走 `pending_sfx` →
  `game.rs` 的同帧 drain → 总线 → 混音器的循环声部（M556 建的
  `LoopSe`/`LoopSeStop` 语义）。
- 测试 `the_low_hp_beep_covers_both_player_battlers` 把原作的三个分支都钉住：
  一号位进红带起一次 → 二号位也红**不重起** → 一号位回血**不停**（搭档还红）→
  二号位回血才停 → 再进红带后战斗结束停。

## 5. 测试

- **data（261 条）**：
  - `the_rendered_ses_are_real_wavs_with_sound_in_them`：255 条逐个解析
    （格式/长度/峰值/索引/名表一致 + **1..255 全有样本** + 48 个必在 id）；
  - `the_rendered_music_is_one_real_loop_each`：**91 首**、整集 ≤ 64 MiB、
    每首按自己的上限（`mus_credits` 8 MB、其余 1.1 MB）、**`skipped` 为空**，
    并逐项钉住 credits（id 290、8 kHz 立体声、`loop_start_tick 0` /
    `loop_end_tick 11648` / 249.181 s / 7 973 828 B）；
  - `the_roster_is_rendered_and_the_full_table_is_not`：**388/388**，
    `UNUSED_265`/`UNUSED_268` 能按 id 解析、且是 index 里唯二标
    `unreachable` 的条目。
- **app（995 条，`--features audio` 1005 条）**：
  - `the_champion_warps_to_the_league_door_and_the_scene_rolls`（M564 的过场
    测试扩写）：过场跑完后总线里有 `MUS_CREDITS`、它有循环、循环 > 249 s、
    文件 > 7 MB；
  - `the_low_hp_beep_covers_both_player_battlers`（新，见 §4）；
  - `sfx::a_bgm_request_carries_a_rendered_loop`：`MUS_CREDITS` 从"没渲的例子"
    变成"能起声"，表外 id（`0xFFFE`）接替它当反例；
  - `audio::a_music_request_loops_on_the_bgm_player`（`--features audio`）：
    同上，`0xFFFE` 起不了声、credits 能；
  - `audio::only_the_rendered_ids_reach_the_mixer`：SE 库渲满后，反例改成
    `SE_COUNT`（音乐库的第一个 id）。
- **撤销即红**：把 `enter_map` 里那三行 `PlayBGM(MUS_CREDITS)` 去掉 → 过场那条
  测试立刻红；把 `sync_low_hp_sound` 的搭档判断去掉 → 双打测试的"不重起/不停"
  两条断言红；`mus_credits` 从 `BGM_SONG_CAP_OVERRIDES` 里删掉 → 它渲不出来，
  data 的 credits 断言红。

## 6. 回归（本目录内的报告）

- `cargo test -p firered-data -p firered-app`：**app 995 + data 261 = 1256 全绿**
  （先前基线 994 + 261）；`cargo test -p firered-app --features audio`：
  **app 1005 全绿**（基线 1004）。
- `content_regression`：**21/21**（`content_report.json`）。
- `playthrough_frlg`：**m01–m05**（`playthrough_report.json`）。
- `visual_oracle`：**十九场景**（`visual_report.json`）——十八个 **0px**、
  `summary_flip` **26px = 0.0677%**、校准 3/3。音频不进 oracle，这条是确认
  "没动的渲染没被带坏"。
- 三份报告与 `battery.log` 都在本目录。

## 7. 没能验证的部分

- **听感**：本机没有可用的音频设备。`MUS_CREDITS` 是不是"那首曲子"、7.6 MiB
  值不值，只能由人来听；这里能证明的只是：它是 ROM 的 MIDI 在 8 kHz 立体声下
  的一整圈（长度 = `[`/`]` 的 11648 ticks = 249.181 s）、WAV 合法、能被
  `music_for(MUS_CREDITS)` 取到、结局过场真的请求了它。
- **`mus_credits` 的循环行为**：`.mid` 的循环标记覆盖全曲，端口因此会一直循环
  下去；原作是不是在"THE END"之后停下没有实测（原作那一段的停止在
  `m4aSongNumStop`/场景切换里，端口没有对应的停播点）。
- 新渲的 32 条 SE 与 2 条叫声**也没听过**；只有长度/峰值/索引一致性可证。
- 双打残血提示的**时机**仍是每帧轮询（原作挂在血条动画回调上），端点一致但
  起响的具体帧可能有几帧出入。

## 8. 仍未做

- **`MUS_CREDITS` 之外的音频系统**：宝可梦笛（`SE_NOTE_*`）、天气床
  （`SE_THUNDERSTORM`/`SE_DOWNPOUR`）、`SE_ORB`、`SE_POKENAV_OFF`、
  `SE_DEX_SEARCH` 等有样本但没有系统；`SE_LEDGE`/`SE_BIKE_HOP` 仍缺
  `MB_JUMP_*` 台阶与越野跳的机制。
- 叫声表里那两条 `UNUSED_*` 永远不会被播（没有物种），渲它们只为补齐 id 空间。
- 音频之外的既有缺口照旧：`AI_CheckViability` 余下的入口、双打敌方用道具、
  `hpNumbersNoBars`。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `b424f8c`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **995 通过 /
0 失败**、`-p firered-data` **261 通过**、`--features audio` **1005 通过**。
