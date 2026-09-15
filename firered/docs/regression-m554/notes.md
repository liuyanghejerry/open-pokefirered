# M554：铺开音频覆盖面 —— BGM 29 首、叫声铺满全表、动画/双打叫声与 BGM duck

M528/M529 把音频管道接上了（`SfxBus` → 混音器 → 设备），但**曲库只有 4 首、
叫声只有 188 个物种**，而且三处调用点一直记在缺口里（招式动画里的叫声、
双打放出时的叫声、叫声期间压低 BGM）。这一轮把覆盖面铺开并把这三处接上。

## 1. BGM：4 → 29 首，按玩家实际遇到顺序

- **转换器**（`firered/tools/firered-asset-converter/convert.py`）：
  - `BGM_SONGS`（:4489）按**旅程顺序**列 25 首；加上 M528 已渲的 4 首
    （`mus_pallet` / `mus_poke_center` / `mus_route1` / `mus_vs_wild`），
    库里 29 首。
  - `BGM_RATE_LADDER = [8000, 6000, 5000, 4000, 3000, 2500, 2000]`（:4506）：
    每首先用 `midi_parse` 算出循环秒数，再从阶梯里取**满足单首 ≤ 1 MB
    的最高采样率**；`BGM_SONG_BYTES_CAP`（:4507）/ `BGM_TOTAL_BYTES_CAP`（:4510）
    是硬闸门，超总量直接 `ValueError`（不会悄悄写盘）。
  - 每首渲**一个循环**（`extract_bgm_wavs`，:4513），index.json 多了
    `total_bytes` / `song_bytes_cap` / `total_bytes_cap`，每首多 `rate_capped`。
  - `write_music_gen`（:4739）把 WAV 表生成成 `crates/firered-data/src/music_gen.rs`
    （`MUSIC_FILES`），`crates/firered-data/src/sfx.rs` 的写死数组改成读它。
- **结果**：29 首、**20.9 MiB**（21 905 104 B；闸门 21.5 MiB），
  单首最大 `mus_pallet` 1 047 316 B（< 1 MiB 上限）。

| 曲目 | 循环 | Hz | 降采样 | 曲目 | 循环 | Hz | 降采样 |
|---|---|---|---|---|---|---|---|
| mus_pallet | 43.6s | 6000 | ✔ | mus_fuchsia | 32.0s | 8000 | — |
| mus_route1 | 24.8s | 8000 | — | mus_vermillion | 37.2s | 6000 | ✔ |
| mus_viridian_forest | 105.0s | 2000 | ✔ | mus_cinnabar | 34.0s | 6000 | ✔ |
| mus_pewter | 61.0s | 4000 | ✔ | mus_victory_road | 28.2s | 8000 | — |
| mus_route3 | 31.0s | 8000 | — | mus_vs_champion | 60.0s | 4000 | ✔ |
| mus_mt_moon | 92.1s | 2500 | ✔ | mus_poke_center | 33.1s | 6000 | ✔ |
| mus_gym | 33.8s | 6000 | ✔ | mus_vs_wild | 31.6s | 8000 | — |
| mus_vs_trainer | 82.3s | 3000 | ✔ | mus_victory_wild | 13.7s | 8000 | — |
| mus_vs_gym_leader | 54.2s | 4000 | ✔ | mus_victory_trainer | 14.1s | 8000 | — |
| mus_celadon | 37.1s | 6000 | ✔ | mus_heal | 2.0s | 8000 | — |
| mus_ss_anne | 63.2s | 4000 | ✔ | mus_level_up | 0.8s | 8000 | — |
| mus_rocket_hideout | 72.0s | 3000 | ✔ | mus_obtain_item | 2.1s | 8000 | — |
| mus_poke_tower | 57.3s | 4000 | ✔ | mus_evolution | 16.0s | 8000 | — |
| mus_silph | 55.4s | 4000 | ✔ | mus_evolved | 3.5s | 8000 | — |
| | | | | mus_game_corner | 42.7s | 6000 | ✔ |

  降采样最多的是常磐森林（105 s → 2000 Hz）与月见山（92.1 s → 2500 Hz），
  训练家战 82.3 s → 3000 Hz——都是长度压着 1 MB 上限，取到能收下的最低档；
  2 kHz 的森林曲听感明显发闷，这是本轮**体积约束下的取舍**（见 §7）。

## 2. 叫声：188 → 386 个物种（含 Hoenn 段）

- **`cry_id_map`**（convert.py:4606）按原作三段算出 **gCryTable 下标**：
  - `internal = i if i <= 251 else i + 25`（Treecko 之后隔了 25 个空位）；
  - `id0 = internal - 1`；`id0 < 251` → **恒等**；
  - `251..=275`（OLD_UNOWN 段）→ **200**（未知图腾的一个音）；
  - 其余查 `sHoennSpeciesIdToCryId`（`src/data/pokemon/cry_ids.h`）→
    `include/constants/hoenn_cries.h` 的 `CRY_*` 值。
  - 抽查：BULBASAUR 0、UNOWN 200、CELEBI 250、KECLEON 251、TREECKO 273、
    CHIMECHO 387、DEOXYS 386；无重复、范围 0..387。
- **`extract_cry_wavs`**（:4682）现在渲整张全国图鉴：**386 个物种、3.01 MiB**
  （`assets/cries/index.json`：`roster = 386`、`total_species = 388`——原作有
  388 个叫声文件，端口按物种名索引 386 个）。
- `crates/firered-data/src/cries.rs`：`cry_id` 的文档改成"gCryTable 下标"；
  测试钉 `roster == 386`、`cry_id < 388`、6 个抽查值。
- `crates/firered-app/src/sfx.rs` 新增 `NO_CRY = u16::MAX`：表外物种的叫声请求
  仍记事件，但 id 用 `NO_CRY`，不会伪装成某个真实物种。

## 3. 招式动画里的叫声（M529 缺口一）

- **原作**：`data/battle_anim_scripts.s` 的 `createvisualtask SoundTask_PlayCryHighPitch`
  / `…PlayDoubleCry` / `…PlayCryWithEcho` / `…WaitForCry`，实现在
  `src/battle_anim_sound_tasks.c:126-300`：HighPitch = 叫声（Howl）、
  DoubleCry = 两个模式先后（Roar/Growl，第二个等 `IsCryPlaying()` 变假）、
  Echo = 倒放 + 尾音（Hyper Voice）、WaitForCry = 等叫声结束。
- **端口**：
  - `crates/firered-app/src/move_anim.rs`：新 `CryCue { frame, mode, side }`
    与 `cry_log`（:91/:498）；`cmd_createvisualtask` 里四个分支
    （:1272 / :1282 / :1306 / :1325）分别产出 HighPitch / Roar1+Roar2 /
    Growl1+Growl2 / EchoStart+EchoEnd；第二个 cue 由 `pending_cries`
    （:501）在 `CRY_HOLD_FRAMES = 45`（:102，≈ 一个叫声的长度）之后放出。
    `DOUBLE_CRY_ROAR = 2` / `DOUBLE_CRY_GROWL = 255`
    （`include/constants/sound.h:34-35`）是第二个参数的取值。
  - **`WaitForCry` 是收敛的**：原作是"先放两帧，再等 `IsCryPlaying()` 变假"；
    端口没有可轮询的叫声播放器，就用固定长度代替——**本动画没请求过叫声时
    只等 2 帧**（`IsCryPlaying` 按构造就是假），有叫声才等 45 帧。
    （本轮修过一个真 bug：这四个分支最初忘了 `self.pc += 1`，脚本指针不动，
    `RunAnimScriptCommand` 的 do-while 会在**同一帧里空转**，测试因此挂死。）
  - `crates/firered-app/src/battle.rs:2151`：battle 每帧 diff `cry_log`，
    按 cue 的 `side`（0/2 = 攻击方，1/3 = 目标）解析成 `player.species` /
    `enemy.species`，pan 用 `SOUND_PAN_ATTACKER`(-64) / `SOUND_PAN_TARGET`(63)
    （`BattleAnimAdjustPanning`，include/constants/battle_anim.h:317-318），
    再走 `queue_cry` → `take_sfx_requests` → 总线。

## 4. 双打放出时的叫声（M529 缺口二）

- **原作**：`Task_PlayCryWhenReleasedFromBall` 的双打分支
  （`src/pokeball.c:706-770`）走 `PlayCry_ReleaseDouble`（`src/sound.c:349-361`）：
  `ShouldPlayNormalMonCry`（`src/battle_gfx_sfx_util.c:1045-1061`，无异常状态
  且血量在黄线以上）为真 → `CRY_MODE_DOUBLES`，否则 `CRY_MODE_WEAK_DOUBLES`；
  等这只叫声结束（state 31）后再放**第二声**：`CRY_MODE_NORMAL` / `CRY_MODE_WEAK`。
- **端口**：`crates/firered-app/src/double_battle.rs`
  - `queue_sendout_cries`（:933）在 intro 第 1/2 页各放一对（player 侧 pan −25、
    enemy 侧 +25，与单打放出同号），并排下 `pending_second_cry`（:392）；
  - `queue_second_cries`（:954）在 `SECOND_CRY_FRAMES = 54`（:5866：原作 6 帧 +
    一声叫 + 3 帧）后放出第二声；
  - `take_sfx_requests`（:973）由 `game.rs:30237` 每帧灌进总线。

## 5. 叫声期间压低 BGM（M529 缺口三）

- **原作**：`PlayCry_Normal`/`PlayCry_ByMode` 调
  `m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 85)`，
  `gPokemonCryBGMDuckingCounter = 2`，`Task_DuckBGMForPokemonCry`
  （`src/sound.c:311-345`、:547-562）在叫声播完后恢复到 256。
- **端口**：`crates/firered-app/src/audio.rs`
  - `Mixer` 加 `bgm_duck` / `duck_hold`（:136/:139，`Default` 手写成 1.0——
    derive 会给 0.0，那会让 BGM 直接哑掉）；`play_cry` 里压到
    `BGM_DUCK = 85/256`（:394）并持有 2 帧（:247-248）；
  - `next_frame` 里只有 `player == BGM_PLAYER` 的声音乘 `duck`（:296），
    帧末按 `duck_hold` → "还有叫声在响吗" 的顺序恢复（:347-351）；
  - 观察面：`Mixer::bgm_duck()`（:360）/ `AudioOut::bgm_duck()`（:632）。

## 6. 测试

- data：`the_rendered_music_is_one_real_loop_each` 扩到 29 首 / 单首 ≤ 1 100 000 B /
  采样率 2000..8000 / 整集 ≤ 21 MiB / 生成表与 index 顺序一致 / 23 个必须存在的标签；
  `the_roster_is_rendered_and_the_full_table_is_not` 钉 386/388 与抽查 id。
- app：`move_anim::tests::cry_tasks_log_their_side_and_mode`（四个任务的 mode/side/
  第二声间隔）、`the_sound_moves_emit_their_cries`（HOWL/ROAR/GROWL/HYPER_VOICE
  跑真脚本，Hyper Voice 因为脚本调了两遍 `HyperVoiceEffect` 所以是两组回声）、
  `game::tests::the_move_anims_own_cries_reach_the_bus`（总线里看到
  `high-pitch` 的 CHARMANDER、pan −64；`growl-1` 与 `growl-2` 相隔 ≥ 45 帧）、
  `game::tests::doubles_sendout_plays_each_released_mons_cry`（4 声 `doubles`
  ±25，随后 4 声 `normal`）、`move_anim::tests::every_move_terminates_within_budget`
  仍然全绿（挂死回归的哨兵）。
- `--features audio`：`a_cry_ducks_the_bgm_and_restores_it`（叫 → 85/256 →
  叫完 → 1.0；另外两个**同时**推进的混音器，同一个 BGM、一个 ducked，逐帧找到
  左声道未削顶的一格，断言 `ducked == plain × 85/256`——只读字段是证明不了
  "真的缩了混音"的）。**撤销即红**：把 `g *= duck` 短路成 `false` 实测 FAILED
  （已恢复）；同理去掉 `bgm_duck` 的赋值／`duck_hold` 的恢复、删掉四个分支里的
  任一 `self.pc += 1`（这一条表现为挂死）、去掉 `queue_sendout_cries` 的调用，
  对应测试都会红。

## 7. 没能验证的部分

- **听感**：本机没有可用的音频设备，`--features audio` 只证明**设备能开或
  优雅降级**（`AudioOut::status`）、混音器参数逐值与 ROM 对表（85/256、
  DOUBLE_CRY 常量、`CRY_HOLD_FRAMES` 是估的），**没有实际听过**任何一首曲子、
  任何一声叫。降采样（尤其森林 2 kHz）到底多难听，只能由人来评。
- 循环点是否无缝：只保证"一个循环"的长度与波形来自 ROM，没有做接缝试听。
- 招式叫声用的是 `CRY_HOLD_FRAMES = 45` 的估长，不是真的 `IsCryPlaying()`；
  叫声实际长度随物种变化（0.4–1.0 s），所以第二声的间隔与原作有出入。

## 8. 回归（本目录内的报告 JSON）

- `cargo test -p firered-data -p firered-app`：**app 881 + data 239 = 1120 全绿**；
  `cargo test -p firered-app --features audio`：**app 890 全绿**
  （M553 末：app 877 / data 239 / feature 885）。
- `content_regression`：**13/13 pass**（`content_regression.json`，30.2 s）。
- `playthrough_frlg`：**m01–m05 pass**（`playthrough_first_clear.json` +
  `playthrough_progress.json`）。
- `visual_oracle`：**十九场景全部 pass**（`visual_oracle.json`，98.4 s）：
  十八个 **0px**、`summary_flip` **26px = 0.0677%**（带排除带）、
  校准 3/3（ROM 自比 0px、端口自比 0px、注入 64px 被抓）。
- 跑 oracle 前要先有 `/tmp/mgba-headless`（本机这次被清掉了，按脚本自己的提示
  重建：`clang tools/mgba/headless.c -o /tmp/mgba-headless
  -I$(brew --prefix)/include -L$(brew --prefix)/lib -lmgba`）。

## 9. 仍未做

- BGM 只渲了 29/92 首：常磐/深灰/华蓝/玉虹/浅红/金黄/枯叶各城、1 号道路系、
  森林、洞窟、道馆、馆主战、四天王/冠军、Game Corner、宝可梦中心/商店已覆盖，
  但**还有 62 首真曲子**（另有 `mus_dummy` 静音占位）未渲：`mus_lavender`、
  `mus_poke_mansion`、`mus_surf`、`mus_title`、`mus_oak_lab`、`mus_hall_of_fame`、
  `mus_credits`、`mus_vs_mewtwo`/`mus_vs_legend`/`mus_vs_deoxys`、各 `mus_encounter_*`、
  `mus_sevii_*` 六首、`mus_route11`/`mus_route24`、`mus_caught`/`mus_obtain_*` 家族等。
- 双打轮叫只用 `Doubles/WeakDoubles/…2` 四种模式，没有按 `BATTLE_TYPE_MULTI`
  走 `PlayCry_ReleaseDouble` 的 `MULTI` 分支（`src/sound.c:349-361` 的多打
  音量例外）。
- 招式叫声只在单打的动画层解析 side：`ANIM_ATK_PARTNER` / `ANIM_DEF_PARTNER`
  退化成攻击方/目标方（端口动画层本来是单打布局）。
- 既有缺口照旧：SE 只渲了 7/255 条。
