# M555：继续铺开音频 —— BGM 29→55 首、SE 7→76 条、野外中毒的叫声接线

M554 把音管道铺到了 29 首曲 / 386 个叫声 / 75 条里的 7 条 SE。这一轮把曲库、
音效库都往前推一大步，并把这一轮新渲的东西接到真实请求点上。

## 1. BGM：29 → 55 首（按旅程顺序再补 26 首）

- **选曲**：`convert.py` 的 `BGM_SONGS` 追加 26 首（**本轮新增 14.0 MB**）——
  标题/开场（`mus_title`/`mus_new_game_intro`）、大木与研究所（`mus_oak`/
  `mus_oak_lab`）、11/24 号道路（`mus_route11`/`mus_route24`）、自行车道与冲浪
  （`mus_cycling`/`mus_surf`）、紫苑镇与宝可梦屋（`mus_lavender`/
  `mus_poke_mansion`）、学校（`mus_school`）、捕获成功（`mus_caught`）、
  五个"训练家看见你"的短曲（`mus_encounter_boy`/`girl`/`rival`/`rocket`/
  `gym_leader`）、馆主胜利（`mus_victory_gym_leader`）、超梦与传说
  （`mus_vs_mewtwo`/`mus_vs_legend`）、徽章/招式机/关键道具
  （`mus_obtain_badge`/`obtain_tmhm`/`obtain_key_item`）、名人堂
  （`mus_hall_of_fame`）、老虎机（`mus_slots_jackpot`/`slots_win`）。
- **体积护栏照 M554**：单曲仍用 **1 MB** 闸门（比里程碑的 1.5 MB 更严），
  采样率从 `BGM_RATE_LADDER`（8000→2000 Hz）里取满足闸门的最高档。
  整集 **55 首 / 34.8 MB**（33 633 132 B），本轮新增 14.0 MB ≤ 25 MB，
  单首最大 `mus_poke_mansion` 1 018 224 B ≤ 1.5 MB。新曲里被降采样的是
  紫苑镇（75 s → 3000 Hz）、宝可梦屋（50.9 s → 5000 Hz）、馆主胜利
  （41.7 s → 6000 Hz）、标题（41.1 s → 6000 Hz）、自行车道（34 s → 6000 Hz）、
  学校（37.2 s → 6000 Hz）；其余 8000 Hz 原速。
- **接上的请求点**（端口本来就在这些地方发 `PlayBgm`，缺的只是样本）：
  - 进图：`crates/firered-app/src/game.rs:11966-11973`
    （`GameMap::music(map)` → `self.sfx.bgm(music)`）——425 张图里
    **24 个不同 music id** 现在能出声（本轮新点亮紫苑镇/大木研究所/11 号道路/
    24 号道路/宝可梦屋，见 §4 的测试）；
  - 标题：`crates/firered-app/src/main.rs:633`（`m4aSongNumStart(MUS_TITLE)`）；
  - 捕获成功：`crates/firered-app/src/ball_anim.rs:182-183`（`{PLAY_BGM MUS_CAUGHT}`，
    src/battle_message.c:475）；
  - 名人堂：`crates/firered-app/src/game.rs:30685`；
  - 徽章台词：`{PLAY_BGM}{MUS_OBTAIN_BADGE}`（game.rs:17538-17553 的测试）。

## 2. SE：7 → 76 条（本轮新增 69 条）

- **选法两条并集**（`convert.py` 的 `SFX_LABELS`，:4079 起）：
  1. **app 自己会请求的每个 `SE_*`**（先把调用点扫出来）——菜单/背包/PC/商店/
     精灵球/野外/战斗效果音；M555 之前只有 7 条有样本，其余全是"日志有、耳朵没有"；
  2. **招式脚本的音**：统计 356 个招式动画脚本的 `playse`/`panse` 参数
     （`assets/move_anims.json`，70 个不同 id），按出现频率取前 39 个
     （`SE_M_BUBBLE2` 16 次、`SE_M_TAIL_WHIP` 11、`SE_M_HORN_ATTACK` 8、
     `SE_M_POISON_POWDER` 7、`SE_M_DOUBLE_TEAM` 6、…）。
- **体积**：76 条合计 **825 948 B（0.79 MB）**，最短 0.029 s、最长 1.159 s
  （都是序列自己的长度，16-bit 单声道 13379 Hz，与 M511 同规格）。
- **索引与代码生成**：新增 `assets/sfx/index.json`（label/name/id/player/volume/
  voicegroup/rate/bytes/samples/seconds/peak），新增 `write_sfx_gen`
  （convert.py:4200 附近）生成 `crates/firered-data/src/sfx_gen.rs` 的
  `SE_FILES`；`crates/firered-data/src/sfx.rs` 删掉写死的 7 项数组，改读它，并
  新增 `se_files()`/`se_for(id)`。
- **渲染器补课**：`se_contest_place` 用 `voice_keysplit`，单通道渲染器原先直接
  `ValueError`；现在在音符循环里认出 `voice_keysplit`/`voice_keysplit_all` 时
  转调音乐渲染器自己的 `resolve_voice`（按 key 查 `sound/keysplit_tables.inc`）。
- **接上的请求点**：
  - **野外中毒**（本轮唯一新写的调用点）：原作 `FldEffPoison_Start`
    闪一下时 `PlaySE(SE_FIELD_POISON)`（src/fldeff_poison.c:33-37），端口在
    每步中毒的循环里补上 `crates/firered-app/src/game.rs:12889-12893`
    （常量 `SE_FIELD_POISON = 72` 加在 `crates/firered-data/src/sfx.rs:230-233`）；
  - 其余 35 个 SE 本来就有调用点，样本一渲就出声。代表行号：
    `SE_SELECT` game.rs:644/648/651、`SE_BAG_CURSOR` game.rs:3421、
    `SE_BAG_POCKET` game.rs:29691、`SE_SHOP` game.rs:2500、
    `SE_USE_ITEM` battle.rs:4574、`SE_PC_LOGIN` game.rs:660、
    `SE_PC_OFF` game.rs:775、`SE_SAVE` game.rs:31013、
    `SE_EXP` game.rs:10675、`SE_FAINT` battle.rs:1644、
    `SE_EFFECTIVE`/`SE_NOT_EFFECTIVE`/`SE_SUPER_EFFECTIVE` battle.rs:2722-2724、
    `SE_BIKE_BELL` game.rs:33763、`SE_VEND` game.rs:26560、
    `SE_RS_SHOP`/`SE_PIN`/`SE_CONTEST_PLACE` slot_machine.rs:1007/1146/1054、
    `SE_BALL_*`（throw/open/trade/bounce 1-4/ball）ball_anim.rs:173-180；
  - **招式音**：动画层的 `playse`（`crates/firered-app/src/move_anim.rs` 的
    `cmd_playse` 一族）→ `battle.rs:2148-2166` 每帧 diff → 总线
    （`SfxSource::MoveAnim`）。

## 3. 测试

- data（`crates/firered-data/src/sfx.rs`）：
  - `the_rendered_ses_are_real_wavs_with_sound_in_them`：76 条逐个解析 WAV——
    单声道/16-bit/13379 Hz、长度 = 索引、峰值 = 索引且非静音（下限 200，
    `se_bike_bell` 本身就是很轻的一记铃，367/32767）、id/name 与名表一致、
    `se_for(id)` 查得到；生成表与索引同序；**15 个必在的 id**（菜单/PC/商店/
    球/效果音/招式音的常客）；`SE_COUNT` 不是 SE。
  - `the_rendered_music_is_one_real_loop_each`：扩到 **55 首**、整集 ≤ 40 MB、
    单首 ≤ 1 100 000 B、采样率 2000..8000、逐首"文件 = 一个循环"，
    并补 26 个本轮标签。
- app：
  - `every_maps_music_id_has_a_rendered_loop`（新）：425 张图的 `music` 字段
    共 35 个不同 id，**24 个有循环**，其余 11 个（Sevii 六首、连线房间、
    训练家塔、慢板新叶、`MUS_NONE`）写进白名单逐一核对——进图必出声。
  - `the_ses_the_port_plays_have_samples`（新）：真按菜单（`SE_SELECT`）、
    背包换口袋（`SE_BAG_POCKET`）、进出门（`SE_DOOR`）三个动作，把总线上
    所有 `PlaySe`/`PannedSe` 事件捞出来，逐条断言 `se_for(id)` 有样本。
  - `field_poison_and_whiteout_chain`（旧）补断言：中毒那一步真的发了
    `SE_FIELD_POISON` 且它有样本。
  - `the_move_anims_sound_cues_reach_the_bus`（旧）补断言 `SE_M_SCRATCH`(148)
    现在有样本。
  - `--features audio`：`a_music_request_loops_on_the_bgm_player` 改成
    先证明 `MUS_CREDITS`（249 s，仍未渲）无声、再证明 `MUS_TITLE` 本轮起声；
    `only_the_rendered_ids_reach_the_mixer` 把"未渲染"的举例从 `SE_SHOP`
    （本轮渲了）换成 `SE_DEOXYS_MOVE`。
- **撤销即红**：删掉 `SFX_LABELS` 里任一条 → 它的 WAV 不再生成，data 测试
  立刻报 "… is embedded"／"has no sample"；删掉 `BGM_SONGS` 里任一条 →
  `music_loop_of(label)` 断言失败；把 `game.rs` 的 `SE_FIELD_POISON` 那两行
  去掉 → `field_poison_and_whiteout_chain` 的 `unwrap_or_else` 直接 panic。

## 4. 回归（本目录内的报告 JSON）

- `cargo test -p firered-data -p firered-app`：**app 883 + data 239 = 1122 全绿**
  （M554 末：881 + 239 = 1120；本轮 +2 条 app 测试）；
  `cargo test -p firered-app --features audio`：**app 892 全绿**（M554 末 890）。
- `content_regression`：**13/13 pass**（`content_regression.json`）。
- `playthrough_frlg`：**m01–m05 pass**（`playthrough_first_clear.json`）。
- `visual_oracle`：**十九场景全部 pass**（`visual_oracle.json`）：十八个 **0px**、
  `summary_flip` **26px = 0.0677%**（带排除带）、校准 3/3。
- 跑 oracle 前要有 `/tmp/mgba-headless`（脚本会提示重建命令）。

## 5. 没能验证的部分

- **听感**：本机没有可用的音频设备。这一轮把曲库和音效库都扩了一大截，
  但**一首也没听过**：只证明了 WAV 能被解析（格式/长度/峰值）、索引与生成表
  一致、id 能查到样本、请求点真的发了事件。降采样后的曲子（紫苑镇 3 kHz、
  宝可梦屋 5 kHz）与 69 条新 SE 是否"像"，只能由人来听。
- 曲子的循环点是否无缝：只保证"一个循环"的长度与波形来自 ROM，没做接缝试听。
- SE 的相对音量：混音器用的是序列的 `-V` 与 velocity 近似，没有与 ROM 并排听。

## 6. 仍未做

- BGM **55/92**：还剩 37 条曲目条目（36 首真曲子 + `mus_dummy`）：`mus_credits`
  （249 s，1 MB 闸门下要 2 kHz，本轮故意留着）、`mus_intro_fight`、
  `mus_evolution_intro`、`mus_caught_intro`、其余 `mus_obtain_*`、
  `mus_too_bad`/`mus_move_deleted`/`mus_dex_rating`/`mus_photo`/`mus_game_freak`、
  `mus_follow_me`/`mus_jigglypuff`/`mus_poke_flute`、`mus_sevii_*` 六首、
  `mus_trainer_tower`、`mus_net_center`/`mus_union_room`/`mus_mystery_gift`/
  `mus_poke_jump`/`mus_berry_pick`/`mus_teachy_tv_*`、三首 RS 版对战曲。
  这些大多在端口里也没有请求点（Sevii 后篇、连线、教学电视）。
- SE **76/255**：`SE_LEDGE`/`SE_BIKE_HOP` 这类已经渲了但端口**没有对应的移动
  机制**（`MB_JUMP_*` 台阶仍是硬墙），所以没有调用点可接；`SE_LOW_HEALTH`
  （战斗低血量的循环提示音，src/battle_gfx_sfx_util.c:818-830）需要"循环 SE +
  `m4aSongNumStop`"的语义，端口的总线还没建模，未接。
- 野外中毒只有"闪一下 + 一声"，原作同时把画面做马赛克（`AdjustBgMosaic`），
  端口不画这个效果。
