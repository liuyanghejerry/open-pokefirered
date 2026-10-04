# M1071 —— 音频（二）：4 组重复文件去重 + 前奏（intro）落地

日期：2026-10-04。仓库 HEAD `a1aa6ef0`（M1070 之后）。作业单
`.kimi-code/m1071-workorder.md`；完整计划 `.kimi-code/m1058-workorder.md`
（它的基线数字过时，以 M1071 为准）。原作参考只读
`/Users/liuyanghe02/develop/pokefirered`。**不提交、不推送**（改动留工作树）。

**状态：绿。** A 段（逐字节重复的去重）与 B 段（前奏渲染）都落地，门控全实测（§4）。

## 1. 结果一览

| | 前（M1056） | 后（M1071） | 差 |
|---|---:|---:|---:|
| BGM 总字节 | 63,721,632（60.77 MiB） | **65,873,494（62.82 MiB）** | **+2,151,862 B（+2.05 MiB）** |
| 占 64 MiB 闸门 | 95.0% | **98.2%** | +3.2 个百分点（余 **1.18 MiB**）|
| 前奏在文件里 | **0 首 / 0.0 s**（56 首被丢） | **56 首 / 282.1 s** | +56 首 / +282.1 s |
| `assets/bgm/*.wav` | 91 个 | **88 个** | −3（去重删掉的冗余副本）|
| 索引形状 | 每行 = 自己的文件（隐含）| 每行带 `file`（label → 文件）| 3 行指向别人的文件 |

账（自己重算，与实测一致）：
`63,721,632`（M1056 的循环全集）+ `6,132,802`（56 首前奏，**实测**逐首相加）
− `3,980,940`（去重省下的 3 个冗余副本）= **65,873,494 B = 62.82 MiB** ✓
（M1058 计划里的估算是 62.69 MiB —— 差 0.13 MiB：它按 **4 组**去重算，
而第 4 组的两个文件渲了前奏就不再相同，净差 142,888 B，见 §2.1）。

### 1.1 逐首（前 → 后，含前奏秒数）

| 曲目 | 前字节 | 后字节 | Δ | 前奏秒 | 循环秒 | 文件 |
|---|---:|---:|---:|---:|---:|---|
| `mus_pallet` | 948758 | 948758 | +0 | 0.00 | 43.64 |  |
| `mus_route1` | 539830 | 545446 | +5616 | 0.26 | 24.83 |  |
| `mus_viridian_forest` | 2282844 | 2287940 | +5096 | 0.23 | 105.00 | → `mus_sevii_dungeon.wav` |
| `mus_pewter` | 1325212 | 1335560 | +10348 | 0.48 | 60.95 | → `mus_sevii_123.wav` |
| `mus_route3` | 673314 | 783788 | +110474 | 5.08 | 30.97 |  |
| `mus_mt_moon` | 2002252 | 2002252 | +0 | 0.00 | 92.09 |  |
| `mus_gym` | 733816 | 733816 | +0 | 0.00 | 33.75 |  |
| `mus_vs_trainer` | 1789884 | 2214594 | +424710 | 19.53 | 82.33 |  |
| `mus_vs_gym_leader` | 1178260 | 1234368 | +56108 | 2.58 | 54.19 |  |
| `mus_celadon` | 806434 | 853884 | +47450 | 2.18 | 37.09 |  |
| `mus_ss_anne` | 1373156 | 1556248 | +183092 | 8.42 | 63.16 |  |
| `mus_rocket_hideout` | 1565400 | 1605544 | +40144 | 1.85 | 72.00 |  |
| `mus_poke_tower` | 1246094 | 1285042 | +38948 | 1.79 | 57.31 |  |
| `mus_silph` | 1205144 | 1285250 | +80106 | 3.68 | 55.43 |  |
| `mus_fuchsia` | 695752 | 739250 | +43498 | 2.00 | 32.00 |  |
| `mus_vermillion` | 809710 | 809710 | +0 | 0.00 | 37.24 |  |
| `mus_cinnabar` | 739250 | 782722 | +43472 | 2.00 | 34.00 |  |
| `mus_victory_road` | 613904 | 700250 | +86346 | 3.97 | 28.23 |  |
| `mus_vs_champion` | 1304516 | 1607858 | +303342 | 13.95 | 60.00 |  |
| `mus_poke_center` | 719750 | 719750 | +0 | 0.00 | 33.10 |  |
| `mus_vs_wild` | 688108 | 974810 | +286702 | 13.19 | 31.65 |  |
| `mus_victory_wild` | 298212 | 338980 | +40768 | 1.88 | 13.71 |  |
| `mus_victory_trainer` | 306974 | 351746 | +44772 | 2.06 | 14.12 |  |
| `mus_heal` | 43282 | 43282 | +0 | 0.00 | 1.99 |  |
| `mus_level_up` | 17542 | 17542 | +0 | 0.00 | 0.81 |  |
| `mus_obtain_item` | 46688 | 46688 | +0 | 0.00 | 2.15 |  |
| `mus_evolution` | 347898 | 695752 | +347854 | 16.00 | 16.00 |  |
| `mus_evolved` | 75054 | 75054 | +0 | 0.00 | 3.45 |  |
| `mus_game_corner` | 929258 | 938176 | +8918 | 0.41 | 42.74 |  |
| `mus_title` | 894548 | 978398 | +83850 | 3.86 | 41.14 |  |
| `mus_new_game_intro` | 260954 | 260954 | +0 | 0.00 | 12.00 |  |
| `mus_oak` | 260954 | 554442 | +293488 | 13.50 | 12.00 |  |
| `mus_oak_lab` | 347898 | 369660 | +21762 | 1.00 | 16.00 |  |
| `mus_route11` | 673314 | 757476 | +84162 | 3.87 | 30.97 |  |
| `mus_route24` | 442252 | 453302 | +11050 | 0.51 | 20.34 |  |
| `mus_cycling` | 739900 | 744762 | +4862 | 0.22 | 34.03 |  |
| `mus_surf` | 626202 | 704462 | +78260 | 3.60 | 28.80 |  |
| `mus_lavender` | 1630634 | 1793680 | +163046 | 7.50 | 75.00 |  |
| `mus_poke_mansion` | 1106864 | 1423102 | +316238 | 14.55 | 50.91 |  |
| `mus_school` | 809710 | 809710 | +0 | 0.00 | 37.24 |  |
| `mus_caught` | 298212 | 302866 | +4654 | 0.21 | 13.71 |  |
| `mus_encounter_boy` | 135582 | 203338 | +67756 | 3.12 | 6.23 |  |
| `mus_encounter_girl` | 120008 | 146242 | +26234 | 1.21 | 5.52 |  |
| `mus_encounter_rival` | 372754 | 434868 | +62114 | 2.86 | 17.14 |  |
| `mus_encounter_rocket` | 143018 | 187686 | +44668 | 2.05 | 6.58 |  |
| `mus_encounter_gym_leader` | 127314 | 190962 | +63648 | 2.93 | 5.85 |  |
| `mus_victory_gym_leader` | 907496 | 1043918 | +136422 | 6.27 | 41.74 |  |
| `mus_vs_mewtwo` | 688108 | 974810 | +286702 | 13.19 | 31.65 |  |
| `mus_vs_legend` | 688108 | 974810 | +286702 | 13.19 | 31.65 |  |
| `mus_obtain_badge` | 105136 | 105136 | +0 | 0.00 | 4.83 |  |
| `mus_obtain_tmhm` | 64498 | 64498 | +0 | 0.00 | 2.96 |  |
| `mus_obtain_key_item` | 49730 | 49730 | +0 | 0.00 | 2.29 |  |
| `mus_hall_of_fame` | 583614 | 617960 | +34346 | 1.58 | 26.84 |  |
| `mus_slots_jackpot` | 88834 | 88834 | +0 | 0.00 | 4.08 |  |
| `mus_slots_win` | 45362 | 45362 | +0 | 0.00 | 2.08 |  |
| `mus_new_game_instruct` | 173984 | 179418 | +5434 | 0.25 | 8.00 |  |
| `mus_new_game_exit` | 32674 | 32674 | +0 | 0.00 | 1.50 |  |
| `mus_rival_exit` | 372754 | 403824 | +31070 | 1.43 | 17.14 |  |
| `mus_caught_intro` | 77394 | 77394 | +0 | 0.00 | 3.56 |  |
| `mus_evolution_intro` | 21806 | 21806 | +0 | 0.00 | 1.00 |  |
| `mus_obtain_berry` | 38108 | 38108 | +0 | 0.00 | 1.75 |  |
| `mus_heal_unused` | 44738 | 44738 | +0 | 0.00 | 2.06 |  |
| `mus_too_bad` | 48066 | 48066 | +0 | 0.00 | 2.21 |  |
| `mus_move_deleted` | 51160 | 51160 | +0 | 0.00 | 2.35 |  |
| `mus_dex_rating` | 64602 | 64602 | +0 | 0.00 | 2.97 |  |
| `mus_photo` | 20428 | 20428 | +0 | 0.00 | 0.94 |  |
| `mus_game_freak` | 185580 | 185580 | +0 | 0.00 | 8.53 |  |
| `mus_intro_fight` | 239426 | 239426 | +0 | 0.00 | 11.01 |  |
| `mus_follow_me` | 143018 | 357440 | +214422 | 9.86 | 6.58 | → `mus_teachy_tv_show.wav` |
| `mus_jigglypuff` | 132592 | 132592 | +0 | 0.00 | 6.10 |  |
| `mus_poke_flute` | 146814 | 146814 | +0 | 0.00 | 6.75 |  |
| `mus_berry_pick` | 916700 | 925514 | +8814 | 0.41 | 42.16 |  |
| `mus_mystery_gift` | 336692 | 378760 | +42068 | 1.94 | 15.48 |  |
| `mus_poke_jump` | 983130 | 992568 | +9438 | 0.43 | 45.22 |  |
| `mus_teachy_tv_menu` | 72532 | 81580 | +9048 | 0.42 | 3.33 |  |
| `mus_teachy_tv_show` | 143018 | 357440 | +214422 | 9.86 | 6.58 |  |
| `mus_slow_pallet` | 1159566 | 1159566 | +0 | 0.00 | 53.33 |  |
| `mus_trainer_tower` | 733816 | 733816 | +0 | 0.00 | 33.75 |  |
| `mus_union_room` | 1012458 | 1022208 | +9750 | 0.45 | 46.57 |  |
| `mus_net_center` | 732386 | 732386 | +0 | 0.00 | 33.68 |  |
| `mus_sevii_route` | 715408 | 810074 | +94666 | 4.35 | 32.90 |  |
| `mus_sevii_123` | 1325212 | 1335560 | +10348 | 0.48 | 60.95 |  |
| `mus_sevii_45` | 1043606 | 1136010 | +92404 | 4.25 | 48.00 |  |
| `mus_sevii_67` | 719750 | 944650 | +224900 | 10.34 | 33.10 |  |
| `mus_sevii_cave` | 2002252 | 2002252 | +0 | 0.00 | 92.09 |  |
| `mus_sevii_dungeon` | 2282844 | 2287940 | +5096 | 0.23 | 105.00 |  |
| `mus_vs_deoxys` | 1417226 | 1770670 | +353444 | 16.26 | 65.19 |  |
| `mus_encounter_deoxys` | 326162 | 326162 | +0 | 0.00 | 15.00 |  |
| `mus_rs_vs_trainer` | 1686612 | 1950148 | +263536 | 12.12 | 77.58 |  |
| `mus_rs_vs_gym_leader` | 1384362 | 1650576 | +266214 | 12.24 | 63.67 |  |
| `mus_credits` | 5417456 | 5417456 | +0 | 0.00 | 249.18 |  |
| **合计 91 首** | **63721632** | **69854434** | **+6132802** | 282.1 | 2930.7 | |

「前奏秒」= `loop_start_frame / rate`（tempo map 精算，全 56 首合计 **282.08 s**；
用索引自己的「循环秒 ÷ 循环 tick」外推是 **279.87 s**，两者差 2.21 s —— 曲内速度
变化没有建模，两种口径都记在这里）。「循环秒」= 索引的 `loop_seconds`。
「文件」列标出 3 行 alias（它们的音频在别人的文件里）。表的合计是**逐行**相加；
整集按**文件**只计一次 = 65,873,494 B。

## 2. 目标 A：去重（省 3,980,940 B = 3.80 MiB）

### 2.1 先核 sha256：4 组里 3 组是真重复，第 4 组被前奏拆开

| 组 | 保留 | 删掉的副本 | 副本（重渲前）字节 | 重渲后的副本字节 |
|---|---|---|---:|---:|
| 1 | `mus_sevii_123` | `mus_pewter` | 1,325,212 | 1,335,560 |
| 2 | `mus_sevii_dungeon` | `mus_viridian_forest` | 2,282,844 | 2,287,940 |
| 3 | `mus_teachy_tv_show` | `mus_follow_me` | 143,018 | 357,440 |
| 4 | —（**不再重复**） | `mus_encounter_rival` / `mus_rival_exit` | 372,754 | 434,868 / 403,824 |
| | | **实省** | | **3,980,940** |

* 作业单的 4 组（sha256 逐字节相同，本片又核了一遍）里，前三组的 `.mid` 源文件
  **本身就是同一个文件**（`sha256` 相同：`mus_sevii_123`/`mus_pewter` =
  `a76788e7…`、`mus_sevii_dungeon`/`mus_viridian_forest` = `c8d24a81…`、
  `mus_teachy_tv_show`/`mus_follow_me` = `2e256a44…`），两首的 `volume`/`voicegroup`
  也相同 —— 渲染器是这些输入的纯函数，所以输出**必然**逐字节相同（渲染一次就够）。
* **第 4 组不是**：`mus_rival_exit.mid` 与 `mus_encounter_rival.mid` 是**两个不同的
  文件**（`c6a41c15…` 对 `2a602d4a…`），它们的**循环段**相同（都是 17.14 s 的同一段
  音乐，循环-only 时代渲出来逐字节一样），但**前奏不同**：`rival_exit` 的 `[` 在
  tick 96、`encounter_rival` 在 tick 192（差 96 tick = 1.43 s）。M1071 把前奏渲进来
  之后这两个文件就**不再相同**（403,824 对 434,868 B）—— 要保住去重就得丢掉
  `encounter_rival` 自己那 1.43 s 前奏，那是行为改动，不做。于是这一组保留两个文件，
  去重省下的从计划的 4,123,828 B 变成 **3,980,940 B**：这一组少省 372,754 B，
  前三组的副本又因前奏变大（+10,348 + 5,096 + 214,422 = +229,866 B），
  净差 372,754 − 229,866 = **142,888 B**。
* 证据（一次性、独立渲染，见 §4 的门控记录）：把 `BGM_DUPLICATE_OF` 关掉、让渲染器
  照常渲 alias，渲出来的字节与 owner 的文件 sha256 相同 ——

  | alias（独立渲染）| owner（集合里的文件）| sha256 |
  |---|---|---|
  | `mus_pewter` | `mus_sevii_123.wav` | `f0ce2f64ccf890c04325ba24e90d706a4e2a3c498104d6221b43cccd679b5e71` |
  | `mus_viridian_forest` | `mus_sevii_dungeon.wav` | `7005dd092b741f8ea7d391ff68078cb2800987b58e7e2c2235a7919404814e7d` |
  | `mus_follow_me` | `mus_teachy_tv_show.wav` | `5cb09f14ce54f6e078ec06ffdfdeb3125c6c7f806a0793dbb503ced095b0bc22` |

### 2.2 做法：索引变成 label → 文件，映射在转换器里断言

* `assets/bgm/index.json` 的每一行多一个 **`file`**（`mus_sevii_123.wav`）——
  label → 文件的映射。共享一行的两个 label 只**存一份** WAV。
* 转换器（`convert.py`）新增 `BGM_DUPLICATE_OF = {alias: owner}`（3 条）：
  alias 不渲染自己的文件，它的行是 owner 行的副本 —— 音频字段（`file`/`bytes`/
  `rate`/`bits`/`frames`/`seconds`/循环点/`track`/`notes`…）全是 owner 的，
  只有 `label`/`name`/`id`/`voicegroup`/`volume`/`song_bytes_cap` 是自己的，
  所以每个 `PlayBGM` id 照常解析、每条 label 照常能查。
* `_same_render()` 在**每次运行**时重核这张表的依据：两个 `.mid` 文件必须逐字节
  相同、`volume`/`voicegroup` 必须相同，否则**直接报错**（一个改动过的曲子不会
  悄悄播放另一个的音频）。alias 自己的 cap 若会把它plan到另一档采样率，也报错。
* 集合的总量（`total_bytes` 与 64 MiB 闸门）**按文件算一次**；`bgm_audit.py`
  同样按文件去重后再比总量，并逐行检查「这一行的 `file` 要么是自己的，要么是
  另一个 label 的；共享文件的行的音频字段必须逐项相同」。
* 删掉的冗余文件（`mus_pewter.wav`、`mus_viridian_forest.wav`、`mus_follow_me.wav`）
  由转换器在 alias 处理时**从盘上删掉**，不再留在目录里。
* Rust 侧：`music_gen.rs`（生成）从「一个 label 一项」变成「一个**文件**一项」，
  `MusicLoop` 多一个 `file`，`music_wav(label)` 先查 label 的行、再按 `file` 取字节
  ——于是 wasm 里这一份音频**只编进去一次**。新单测
  `sfx::tests::the_duplicate_labels_share_one_render` 钉死：三个 alias 与 owner
  指向同一个 `file`、`music_wav` 拿回的是**同一个静态切片**（`ptr::eq`）、
  解码后的样本逐字节相同，并断言 91 首只编了 88 个文件。

## 3. 目标 B：前奏落地（56 首 / 282.1 s）

* `render_music` 现在从序列的 **tick 0** 渲到 `]`（原来是 `[` 到 `]`），
  `loop_start_frame = round(secs([) * rate)` 就是前奏的帧数；混音器不用改 ——
  M1056 已经把读取侧做好（`play_music` 收 `loop_start_frame`，回绕
  `pos = pos - end + loop_start`，`loop_start == 0` 时与原行为逐位等价）。
* **规划器口径**：文件的「前奏 + 循环」整段秒数才是要装进单曲 cap 的东西，
  所以 `plan_bgm_format` 的入参从「循环秒」改成「整段秒数」。实测 91 首**没有一首
  因此换档**（全部仍是 13379 Hz / 6-bit BFP）；只有 `mus_route1`（cap 600 KB）
  等三个 override 行的余量变小了（§6）。
* **resume 判据**：旧行能不能留，现在看它是不是**同一个渲染** ——
  `loop_start_frame` 与 `frames` 都要等于这次计划的（BFP 的 16 帧块补齐算进
  `frames`）。于是 56 首带前奏的曲子全部重渲，35 首 `[` 在 tick 0 的曲子
  （含 249 s 的 `mus_credits`）**一行没动**（字节相同，直接复用）。
* 前奏账（实测，逐首相加）：56 首、**282.08 s**、**6,132,802 B**；最长的是
  `mus_vs_trainer` 19.53 s、`mus_vs_deoxys` 16.26 s、`mus_evolution` 16.00 s、
  `mus_poke_mansion` 14.55 s、`mus_vs_champion` 13.95 s、`mus_oak` 13.50 s。
  最短的一批（`mus_caught` 0.21 s、`mus_cycling` 0.22 s、`mus_viridian_forest` 0.23 s）
  也在文件里。
* **前奏是真的音频，不是补零**：抽查 `mus_oak`（13.50 s 前奏）的前奏区，
  BFP 解码后峰值 28,672、96.1% 的样本非零（单测
  `sfx::tests::an_intro_song_carries_its_own_opening` 钉了同一件事，并断言前奏
  区**不是**把循环段复制了一遍）。
* `scripts/bgm_audit.py` 的 `intros:` 行从 "the files hold 0.0 s" 变成
  **"the files hold 282.1 s — every intro is rendered (M1071)"**（§4），并新增：
  带前奏的曲子 `loop_start_frame > 0`、`[` 在 tick 0 的曲子 `loop_start_frame == 0`、
  每首前奏帧数落在索引外推估计的宽松带内（最大的偏差是 `mus_silph`：文件里 3.68 s
  对估计 2.94 s，它的前奏比循环慢）、全集合计 282.1 s 对 279.9 s。

## 4. 门控（全实测；报告 `/tmp/m1071/gates/`）

| 门 | 命令 | 结果 |
|---|---|---|
| data 单测 | `cargo test -p firered-data --lib` | **325 passed / 0 failed**（基线 324，**+1**：`sfx::tests::the_duplicate_labels_share_one_render`）|
| app 单测 | `cargo test -p firered-app --lib` | **1588 passed / 0 failed / 11 ignored**（基线 1587，**+1**：`sfx::tests::an_intro_song_carries_its_own_opening`；另有 2 条按新现状改写，见 §3）|
| 音频自检 | `python3 scripts/bgm_audit.py` | **exit 0**：`91 songs? 91   total 65873494 bytes = 62.82 MiB of 64 MiB (98.2%)`、`rates: [13379]   depths: [6]`、`files: 88 WAVs for 91 songs — 3 rows play another label's render (M1071)`、`intros: 56 songs carry one, 279.9 s of sequence (the constant-tempo estimate); the files hold 282.1 s — every intro is rendered (M1071)`、`largest: mus_credits 5417456 bytes` |
| 内容回归 | `python3 scripts/content_regression.py --output /tmp/m1071/gates/content` | **40/40 pass**、exit 0（93.6 s）|
| oracle | `python3 scripts/visual_oracle.py --output /tmp/m1071/gates/oracle` | **79 场景**、`strict=true`、`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`，exit 0（898.5 s）；唯一非零仍是 `battle_transition_trainer` 的 **2 px**（`worst_frame` 73，M1007 起的老账，没有变差）|
| 单腿 | `playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints --from m25_volcano_badge --until m26_earth_badge` | **PASS**：32.4 s、11 战、0 白屏、`reached=["m26"]` |
| 并行门 | `playthrough_parallel.py --jobs 8 --budget 700 --plan scripts/playthrough-plan.json` | **PASS 34/34 段 = 29/29 里程碑**：最慢段 **676.3 s**（`seg28_m27e_seeker8`）、整趟 **1070.4 s**、**723 战 / 18 白屏**、`failed: []`（与 M1070 的段/里程碑/战斗数逐项相同）|
| 电池 | `bash scripts/battery.sh --out /tmp/m1071/battery` | 见 §4.1 |

三张重活是**串行**跑的（`/tmp/m1071/run_gates.sh`，PID 42260：单腿 → 并行 → oracle），
电池单起（PID 84109），在它们都跑完之后才开（重活不并发）。

### 4.1 电池

**22 阶段全 PASS、总时长 48 分 7 秒、exit 0**（`/tmp/m1071/battery-run.log`，
证据 `/tmp/m1071/battery/`）：app **1588**/0 failed/11 ignored（127 s）、data **325**
（27 s）、web_check 25 s、内容 **40/40**（77 s）、oracle **949 s**（79 场景严格）、
playthrough **1076 s**（34 段 / **29/29** 里程碑）、boot 27 s、title 77 s、menu 48 s、
field_move 350 s、level_up 13 s、dex 28 s、evolution 32 s、coverage 2 s + calibrate 9 s、
story_text / pokemon_data / trainers_data / field_moves_table 各 0 s、move_anim 19 s、
**bgm_audit 0 s**（新口径：label→文件映射 + `intros: … 282.1 s — every intro is
rendered`）、blocking REPORT。

第一趟的 oracle 假红（`target/release/firered-app` 被并发重建端走）与重跑见 §5.6；
本表是第二趟（`battery-run.log`）的数字，两趟的其余阶段一致。

### 4.2 为什么这些门【不该】被本片影响

* 本片改的全是**离线音频资产与索引**（`assets/bgm/*.wav`、`index.json`、
  `music_gen.rs`）加三个读取点（`firered-data::sfx::music_wav`、
  `convert.py`、`scripts/bgm_audit.py`）；游戏逻辑、地图数据、脚本、战斗一行没动。
* **音频默认关**：`audio` feature 不在默认构建里（`Cargo.lock` 里没有音频 crate），
  `SfxBus` 的建模只记录事件、不发声；回归脚本与截图路径从不打开设备。所以
  「渲染出的字节变了」对 oracle / playthrough / 内容回归都没有可见路径。
* 运行期唯一可能可见的是**混音器的回绕点**（`play_music` 的 `loop_start`）——它不在
  默认构建的代码路径上，且 M1056 就有合成 WAV 的逐帧钉
  （`audio::tests::a_music_loop_rewinds_to_the_indexs_loop_point`），本片没改它。
* 实测数字与 M1070 逐项相同（单腿 32.4 s、723 战 / 18 白屏、oracle 唯一非零同为
  2 px、内容 40/40）——**没有掀动轨迹**。

## 5. 为什么这么选（边界与取舍）

1. **alias 映射 vs「都渲一遍再比内容」**：映射省掉 3 首重复渲染（约 5% 的渲染时间，
   本片实测整集 222.6 s），并且文件的名字由**计划**决定而不是「谁先渲到」。
   安全性由两道兜底：转换器 `_same_render` 用**输入等价**（`.mid` 字节 +
   volume/voicegroup ⇒ 确定性渲染器输出等价）在每次运行时断言；本片另做了一次
   **独立渲染**的 sha256 对拍（§2.1 表）作为一次性证据。
2. **保留 `mus_sevii_dungeon` 而不是 `mus_viridian_forest`**：名字是任意的
   （字节一样），跟随作业单 §1 的「保留」列。`bgm_audit.py` 的两条规则
   （`file` 是别人时 owner 必须存在、且 owner 自己的行也必须指向它）保证映射不会
   指来指去。
3. **第 4 组不去重**（§2.1）：保住两首歌各自的前奏，比省 372 KB 重要。
   将来若要两全，需要「共享循环体 + 各自前奏」的文件格式（或让 alias 的循环体指向
   别人的文件里的偏移量）——那是格式改动，不在本片。
4. **为什么前奏不是按 M1056 §3 的账（62.69 MiB）落地**：M1056 的最差值按 4 组去重
   算，且假设每首前奏的字节与「循环 ↔ tick 外推」一致；实测（§1）多出 0.13 MiB，
   仍然离 64 MiB 有余（1.18 MiB）。
5. **前奏秒数的两种口径**：索引自己的「循环秒 ÷ 循环 tick × `[` tick」外推
   （279.87 s）与 tempo map 精算（282.08 s）差 2.21 s，都是估计 —— `bgm_audit.py`
   打印前者、与文件里的后者对比时用宽松带（见 §3 的 `mus_silph` 例）。

## 6. 遗留与量化余量

1. **`mus_rival_exit` / `mus_encounter_rival` 的循环段仍然逐字节相同**（只差 96 tick
   的前奏偏移）：要再省 372 KB，得让两首共享一份「循环体 + 各自前奏」的文件
   （或让 alias 指向文件内的偏移量），那是**格式改动**，不在本片。
2. **cap 余量最紧的三行**：`mus_route1` 545,446 / 614,400 = **88.8%**（余 67 KB）、
   `mus_viridian_forest` 2,287,940 / 2,621,440 = **87.3%**（余 326 KB）、
   `mus_pewter` 1,335,560 / 1,572,864 = **84.9%**（余 232 KB）—— 再多几秒前奏
   或再长一点，这三行就要动 cap 或掉档。全集余量 **1,235,370 B = 1.18 MiB**。
3. **量化余量（听感侧）**：91 首**全部**在顶层档（13379 Hz / 6-bit BFP），
   本片没有动编解码器 —— 想更好只能加预算（换编解码器，或把 BGM 移出 wasm
   按需取），与 M1056 §2.2/§5.2 的结论相同。BFP 实测 32–34 dB，
   奈奎斯特 6.69 kHz。
4. **前奏秒数的两种口径**：索引自己的「循环秒 ÷ 循环 tick × `[` tick」外推
   279.87 s，tempo map 精算 **282.08 s**（差 2.21 s，曲内速度变化没有建模）。
   `bgm_audit.py` 打印前者、与后者用「50% + 0.25 s」的宽带对比 —— 最宽的偏差是
   `mus_silph`（前奏比循环慢：文件里 3.68 s、估计 2.94 s，+25%）。
5. **听感仍未验证**（沿 M1056 §5.2）：仓库里没有任何与 ROM 的音频差分，本片只保证
   字节层面的账（去重的独立渲染对拍、前奏的非零率、`bgm_audit` 全绿）。
   「前奏 → 循环的接缝听起来是否连续」没有实测：渲染仍在文件末尾截断尾音，
   与循环-only 时代同一个取舍（混音器不淡出）。
6. **电池第一趟的插曲（如实记录，日志留在 `/tmp/m1071/battery-run1.log`）**：
   第一趟跑到 oracle 阶段，79 张对照**全过**（用的是盘上那个二进制），
   随后 `[calibration]` 那一步 `Popen` 拿到 ENOENT
   （`target/release/firered-app` 不存在，见 `/tmp/m1071/battery/oracle.log` 结尾），
   该阶段 exit 1。事实链：失败发生在 16:27:30，二进制的 mtime 是 **16:28**
   —— 它正在被重建。触发者是 `scripts/frlg.py` 的 `ensure_binary()`：
   M1071 刚重渲过 `assets/`，二进制（M1070 时代）比资产旧，于是有别处的调用者起了
   `cargo build --release --features debug-server`，rustc 落盘的那一瞬文件短暂消失。
   **这不是代码/资产的红门，是「构建」与「运行」并发的竞态**。第二趟电池
   （§4.1）在同一目录、用同一条命令重跑：此时二进制已是 M1071 的构建
   （`scripts/.debug-binary-sha` 与二进制 sha 一致、资产不再更新），不会再触发重建。
   留给下一片的一句话：`ensure_binary()` 的重建最好在跑门之前显式做掉
   （或在 `battery.sh` 的 oracle 阶段前加一次），本片没有动它。
