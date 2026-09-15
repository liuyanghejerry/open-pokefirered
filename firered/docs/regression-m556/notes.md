# M556：音频补满 —— BGM 55→90 首、SE 76→223 条、循环 SE 语义（残血提示音）

M555 结束时曲库 55/92、音效 76/255，且"会循环的 SE"还没有语义。这一轮把曲库
补到只剩一首、音效翻近三倍，并把残血提示音这条**会循环**的 SE 从数据层一直接到
战斗里。

## 1. BGM：55 → 90 首（本轮新增 35 首 / 16.7 MB）

- **选曲**：`BGM_SONGS` 补上表里剩下的 35 首——开场/结局的短句
  （`mus_new_game_instruct`/`new_game_exit`/`rival_exit`/`caught_intro`/
  `intro_fight`）、道具与升级家族（`mus_obtain_berry`/`heal_unused`/`too_bad`/
  `move_deleted`/`dex_rating`/`photo`/`game_freak`）、事件与设施
  （`mus_follow_me`/`jigglypuff`/`poke_flute`/`berry_pick`/`mystery_gift`/
  `poke_jump`/`teachy_tv_menu`/`teachy_tv_show`/`slow_pallet`/
  `trainer_tower`/`union_room`/`net_center`）、**七岛六首**
  （`mus_sevii_route`/`123`/`45`/`67`/`cave`/`dungeon`）、
  代欧奇希斯两首（`mus_vs_deoxys`/`encounter_deoxys`）与 RS 版对战两首。
- **体积**：整集 **90 首 / 51.6 MB**（54 126 672 B），本轮新增 16.7 MB
  （≤ 25 MB 护栏）；单曲仍走 1 MB 闸门，单首最大 `mus_sevii_123` 975 280 B
  ≤ 1.5 MB。降采样：七岛洞窟 92 s → 2500 Hz、七岛地牢 105 s → 2000 Hz、
  训练家塔/七岛 67 → 6000 Hz、代欧奇希斯战 65 s → 4000 Hz。
- **一首明确跳过**：`mus_credits` 循环 **249 s**，即使降到阶梯底 2000 Hz 也要
  1.90 MB，超过单曲 1 MB 闸门（要 1.5 MB 得压到 ~1.5 kHz，已经没有可用音质）。
  按里程碑"降采样后仍超限就说明并跳过"处理：`assets/bgm/index.json` 新增
  `skipped` 列表记下原因，数据层用 `skipped_songs()` 断言它被记名而不是悄悄
  漏掉。**BGM 现在是 90/92**（92 = 91 首真曲 + `mus_dummy` 静音占位）。
- **渲染器修的两处坑**：
  - 每个 voicegroup 的表尾都有汇编指示（`.align 2`，voicegroup128 还有
    `.include`），某些歌的 program 索引正好落在那一格，渲染器把它当成 voice
    名而报错（`mus_sevii_67` 撞上）。现在 `resolve_voice` 与 SE 渲染器都把它
    当"这一格没有音"（返回 None / 跳过），索引位置不变。
- **接上的请求点**（都是本来就有的通路，缺的只是样本）：
  - 进图 `crates/firered-app/src/game.rs:11966-11973`——425 张图的 35 个
    music id 里 **34 个**能出声（M555 是 24 个；白名单只剩 `MUS_NONE`）；
  - 标题 `main.rs:637`、捕获 `ball_anim.rs:182-183`、名人堂 `game.rs:30706`、
    进化 `game.rs:7015/7158`（`MUS_EVOLUTION_INTRO` 现在也有样本了）、
    对战 `game.rs:12023`（`MUS_VS_WILD`）与 `battle.rs:2005`（球动画的 BGM
    请求）、`game.rs:31588`（FLY 的目的地 BGM）。

## 2. SE：76 → 223 条（本轮新增 147 条 / 3.8 MB 里的大部分）

- **选法是三条并集**（`convert.py` 的 `SFX_LABELS`）：
  1. **ROM 的 C 代码会播的每个 id**（`PlaySE*`/`m4aSongNumStart(SE_*)`，82 条）；
  2. **ROM 的脚本会播的每个 id**（`data/**/*.inc` 的 `playse SE_*`，47 条——
     PC 开机、老虎机、告示牌、事件演出这些**只出现在脚本里**，第一轮选法漏掉了）；
  3. 招式脚本里剩余的 id（招式音现在覆盖 `assets/move_anims.json` 里 70 个
     id 的全部）。
- **体积**：**223 条 / 3.77 MB**（3 954 952 B），最短 0.029 s、最长 6.31 s
  （`se_truck_move`），仍是 16-bit 单声道 13379 Hz。
- **索引与生成**：`assets/sfx/index.json` 多了 `loops`/`loop_seconds`
  （见 §3），`write_sfx_gen` 生成 `crates/firered-data/src/sfx_gen.rs` 的
  `SE_FILES`（223 项），`sfx.rs` 的 `se_files()/se_for(id)/loops(id)` 读它。
- **接上的请求点（本轮新写的三处，逐条行号）**：
  - **PC 终端开机**：`playse SE_PC_ON`（`EventScript_PC` 在 `AnimatePcTurnOn`
    之后，data/scripts/pc.inc:7-9）→ `crates/firered-app/src/game.rs:33429-33436`
    （原先错用了 `SE_PC_LOGIN`；那条的真身是 `Task_ShowPokeStorage`，
    pokemon_storage_system_tasks.c:615，只在进箱子时响，端口保留在
    `game.rs:660`）；
  - **蛋孵化**：`SpriteCB_Egg_4` 敲壳时 `PlaySE(SE_EGG_HATCH)`
    （src/daycare.c:2088-2091）→ `game.rs:7166-7173` 的 phase 1→2 转换；
  - **对战开场球条**：`CreatePartyStatusSummarySprites` 建条时
    `PlaySE12WithPanning(SE_BALL_TRAY_ENTER, 0)`（src/battle_interface.c:1247）
    → `battle.rs:2051-2059`；球的滑走音（`:1428-1432`）在端口是"每条侧一次、
    滑动开始时发"（`queue_tray_exit_se`，`battle.rs` 的 send-out 分支），
    **这是近似**：原作是逐球在滑动结束时发，端口的球是整条一起滑的。
  - 前一轮已有的野外中毒 `SE_FIELD_POISON`（`game.rs:12889-12893`）继续有效。
- **已渲但没有调用点的**：223 条里端口代码**点名**的只有 43 条
  （`SE_SELECT`/`SE_DOOR`/`SE_PC_*`/`SE_SHOP`/`SE_USE_ITEM`/`SE_BALL_*`/
  `SE_M_*`/…）；其余 180 条是 ROM 自己会播、但端口还没有对应系统或已经用别的
  音项着的（竞赛 `SE_CONTEST_*`、卡片 `SE_CARD_*`、气球 `SE_BALLOON_*`、
  隐藏基地 `SE_UNLOCK`、`SE_TEACHY_TV` 家族…）。它们渲好放着：系统接上就能响，
  现在至少不会"日志里有、设备里没有"。

## 3. 循环 SE 的语义：残血提示音（本轮的重点）

- **原作**：残血提示不是一次性音效，是一条**会循环到被叫停**的 SE。
  `HandleLowHpMusicChange`（src/battle_gfx_sfx_util.c:811-832）：玩家自己的
  宝可梦血条进**红带**且它/搭档都还没在响时 `PlaySE(SE_LOW_HEALTH)` 并置
  `lowHpSong = 1`；出红带时清标志并 `m4aSongNumStop(SE_LOW_HEALTH)`
  （单打；双打看搭档）。战斗结束时 `BattleStopLowHpSound`
  （battle_main.c:1470 的 `FreeRestoreBattleData`、:3937 的收尾）同样叫停。
  红带判据是 `GetHPBarLevel` 的第二档（`GetScaledHPFraction(hp, max, 48)`
  落在 10..24 是黄、1..9 是红、0 是**空**）。
- **端口**（照 `pause_bgm` 的路子把"循环 + 停"扩进三层）：
  - **混音器**（`crates/firered-app/src/audio.rs`）：`Voice` 记住 `song` id；
    `Mixer::play_loop`（:231-246）起一个 `looping` 声部（跑到文件尾就回绕），
    `Mixer::stop_song(id)`（:252-256）把它摘掉并报告摘掉几个；
    `AudioOut::play_loop_id`/`stop_id`。
  - **总线**（`crates/firered-app/src/sfx.rs`）：新 `SfxSource::LoopSe` /
    `LoopSeStop`（事件名 `loop-se` / `loop-se-stop`）、`SfxBus::loop_se`（:293）/
    `stop_se`（:300）、`SfxRequest::loop_se`/`stop_loop_se`；`request()` 把
    `LoopSeStop` 转交 `stop_se`（停不是起：它**释放**播放器而不是占用），
    `LoopSe` 走与 `PlaySE` 同一个优先级门，有声卡时起循环声部（:505-508）。
  - **战斗**（`crates/firered-app/src/battle.rs`）：`low_hp_song` 标志 +
    `sync_low_hp_sound`（:1639-1660）每帧照玩家当前宝可梦的血条等级做
    "进红带起、出红带停"，`outcome` 已定（战斗结束）也停；队列照旧由
    `game.rs:30420` 的同帧 drain 灌进总线。**红带才算**：刚倒下的空血条是
    `Empty` 档，不响。
  - **数据层**：`battle::hp_bar_level` 五档（`Full/Green/Yellow/Red/Empty`，
    `scaled_hp_fraction` 照抄"还活着至少一像素"）、`sfx::loops(id)`、
    `SE_LOW_HEALTH = 83` 常量。
- **循环点是对的**：`se_low_health` 的 MIDI 循环是 0..36 ticks = **0.6 s**，
  但它的最后一个音符 0.45 s 就收尾了——`LOOPING_SE` 里的 SE 会把 WAV **补零到
  循环长度**，所以混音器回绕就是原作的循环（data 测试断言
  `seconds == loop_seconds == 0.6`）。这是全表唯一一条循环 SE。

## 4. 测试

- **data**：
  - `the_rendered_ses_are_real_wavs_with_sound_in_them`：223 条逐个解析
    （单声道/16-bit/13379 Hz、长度=索引、峰值=索引且非静音、id/name 与名表
    一致、生成表同序），48 个**必在的 id** 覆盖菜单/背包/PC/商店/野外/战斗/
    招式六个族；**唯一一条循环 SE** 是 `se_low_health`，且
    `loops(SE_LOW_HEALTH)` 为真、`loops(SE_SELECT)` 为假、文件长度 = 循环长度。
  - `the_rendered_music_is_one_real_loop_each`：扩到 **90 首**、整集 ≤ 55 MB、
    单首 ≤ 1 100 000 B、逐首"文件 = 一个循环"，并断言 `mus_credits` **不在**
    表里但**在** `skipped_songs()` 名单里。
  - `the_healthbar_levels_follow_the_rom_bands`：五档（53/52/21/20/1/0/满血）。
- **app**：
  - `the_low_hp_beep_loops_until_the_bar_leaves_the_red`（battle）：满血不响 →
    进红带**响一次**（且 `loops(id)` 为真）→ 回血**停一次** → 再进红带 →
    战斗结束停。
  - `a_looping_se_starts_and_stops_by_hand`（sfx）：起→替换不叠声→停（报告
    切掉了）→对空停是 no-op；队列形状 `SfxRequest::loop_se/stop_loop_se`
    走同一漏斗。
  - `a_looping_se_rewinds_until_stopped`（audio，`--features audio`）：
    跑到文件长度三倍仍在响且可闻，`stop_id` 摘掉声部并报告 1，再停报告 0。
  - `the_pc_terminal_boots_with_its_own_cue`：开机那一帧是 `SE_PC_ON`
    （有样本），进箱子是 `SE_PC_LOGIN`。
  - `the_party_tray_plays_its_own_cues`：开场球条 ENTER/EXIT 都在总线里且有样本。
  - `the_egg_hatch_cutscene_runs_through_to_the_message`：补断言敲壳那一下发了
    `SE_EGG_HATCH` 且有样本。
  - `every_maps_music_id_has_a_rendered_loop`：白名单缩到 `MUS_NONE` 一个。
  - `the_ses_the_port_plays_have_samples`（M555）继续守着"真按出来的动作都有样本"。
- **撤销即红**：删 `LOOPING_SE` 里那条 → `se_low_health` 不再补零，data 的
  "文件 = 一个循环"断言立刻红；把 `sync_low_hp_sound` 的红带判据改成
  "小于满血" → 满血不响那条断言先红；去掉 `game.rs` 的 `SE_PC_ON` → PC 那条红。

## 5. 回归（本目录内的报告 JSON）

- `cargo test -p firered-data -p firered-app`：**app 887 + data 240 = 1127 全绿**
  （M555 末 883 + 239 = 1122；本轮 +4 app、+1 data）；
  `cargo test -p firered-app --features audio`：**app 897 全绿**（M555 末 892；
  本轮 +4 默认测试 + 循环声部那条）。
- `content_regression`：**13/13 pass**（`content_regression.json`）。
- `playthrough_frlg`：**m01–m05 pass**（`playthrough_first_clear.json`）。
- `visual_oracle`：**十九场景全部 pass**（`visual_oracle.json`）：十八个 **0px**、
  `summary_flip` **26px = 0.0677%**、校准 3/3。

## 6. 没能验证的部分

- **听感**：本机没有可用的音频设备。这一轮把曲库推满、音效翻近三倍，还新建了
  "循环 + 停"这条路，但**一首曲子、一条音效、一次残血提示都没听过**。能证明的
  只是：WAV 合法（格式/长度/峰值/确实是 0.6 s 的一个循环）、索引与生成表一致、
  id 查得到样本、请求点真的发了事件、总线/混音器的声部增减符合预期。
- **残血提示的时机**：端口是"每帧照血条等级判一次"，原作是在血条动画的回调里
  判；端点（进红带/出红带/战斗结束）一致，但**具体哪一帧起响**可能有 ±几帧的
  出入，也没法用耳朵确认。
- 球条 EXIT 的近似（逐球 vs 每侧一次）见 §2。
- 降采样后的长曲（七岛地牢 2 kHz、洞窟 2.5 kHz）是否还能听，只能由人评。

## 7. 仍未做

- **SE 223/255**：还剩 32 条没渲——大多是端口的系统压根没有的
  （`SE_APPLAUSE`、气球三色、`SE_DEOXYS_MOVE`、`SE_MUGSHOT` 这些）或
  `mus_*` 之外的杂项；要不要渲取决于系统接不接。
- **BGM 90/92**：只差 `mus_credits`（249 s，见 §1）。
- `SE_LEDGE`/`SE_BIKE_HOP` 已经有样本，但端口**没有对应机制**
  （`MB_JUMP_*` 台阶仍是硬墙、没有越野自行车的跳），所以没有调用点可接；
  `SE_LOW_HEALTH` 的双打分支（搭档在响就不重复起）没建模——端口的双打是
  另一套 `DoubleBattle`，没有残血提示。
- 音效的 `m4aSongNumStop` 只用在残血提示这一条；`SE_TEACHY_TV` 那类
  "边播边等"的循环用法没有用例。
- 既有缺口照旧：`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、
  `hpNumbersNoBars`。
