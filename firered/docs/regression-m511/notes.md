# M511 — 音效覆盖面：两处旧日志汇入总线 + 原作门槛建模 + 离线渲染第一步

M510 建了 `SfxBus`（55 个 `PlaySE` 调用点）但留了三块空白：战斗/招式动画各自的
日志没进总线、野外与战斗的事件音（撞墙、命中、效果绝佳…）与 BGM 一个没接、
`PlaySE` 自己的门槛（忙时丢弃、优先级、音量/声像）没建模。这轮把三块补上，
并把 3 个 SE **离线渲染成 wav**（第二步）。

**仍然不出声**：端口没有音频后端（不引依赖、不动 vendored 引擎），wav 是数据，
落在 `assets/sfx/`，由一条测试钉住"存在、是合法 WAV、长度非零、不是静音"。

## 一、两处旧日志统一进总线（各自语义不丢）

| 旧日志 | 语义 | 现在 |
|---|---|---|
| `Battle::sfx_log: Vec<(u32, BallSfx)>` | 球动画的**逻辑**音效，帧号是**战斗相对帧**，`BallSfx` 是类型化枚举 | 原样保留（差分 harness 钉着它）；同时在产出点把同一批 cue 映射成 `SfxRequest` 入 `Battle::pending_sfx` |
| `MoveAnim::sfx_log: Vec<SfxEvent{frame,song,pan}>` | 招式动画脚本 `playsound`/`playse` 的**动画相对帧** + `song`(i32 SE id) + `pan`(±64) | 原样保留（帧表被 `move_animation_differential` 用）；`Battle::update` 里每帧 diff「新追加的那几条」→ `SfxRequest{ id, pan, source: MoveAnim }` |

统一表示是总线自己的 `SfxEvent`：`{frame(游戏帧), id, name, pan, volume, source,
started}`。两处旧日志的帧是**子系统的相对帧**（战斗帧/动画帧），总线记的是
**游戏帧**（`GameLoop::update` 的调用次数，与 debug trace 的 `f` 同源）——所以
映射发生在"这一帧的 update 里产生的事件"这个边界上：`BallAnim::tick` /
`MoveAnim::tick` 刚返回的那批 cue，就属于当前这一帧。

- 球的事件带 pan：`TossBallAnimation` 的抛球是 `PlaySE12WithPanning(SE_BALL_THROW, 0)`
  （src/battle_anim_special.c:794），其余是普通 `PlaySE`（OPEN 1438、TRADE 883、
  BOUNCE 961），收服是 `MUS_CAUGHT`（src/battle_message.c:475 的
  `{PLAY_BGM MUS_CAUGHT}`，所以它走 `SfxSource::PlayBgm` 而不是 SE）。
- 管线：`Battle::update` 收集 → `Battle::take_sfx_requests()` → `GameLoop::update`
  在 `b.update(...)` 之后 drain → `SfxBus::request()`。

## 二、新接的调用点（逐条标 decomp 行号）

**野外**
- 撞墙：`PlayerNotOnBikeCollide` → `PlayCollisionSoundIfNotFacingWarp` →
  `PlaySE(SE_WALL_HIT)`（src/field_player_avatar.c:884-888、1013-1035），带原作的
  排除表（正前方是箭头 warp / 门的格子不出声）；原作每个"原地踏步周期"重发一次
  collide 动作，端口按 `BUMP_FRAMES = 16`（`MOVE_SPEED_NORMAL` 一格）重复。
- 骑车：`ItemUseOnFieldCB_Bicycle` 上车时 `PlaySE(SE_BIKE_BELL)`（src/item_use.c:275-281；
  端口是 B 键上下车，与 ROM 的"从背包用车"路径不同，已注明）。
- 地图音乐：进图时按 map header 的 `music` 请求 BGM
  （`GetCurrLocationDefaultMusic` → `PlayNewMapMusic` → `MapMusicMain` 的
  `PlayBGM(sCurrentMapMusic)`，src/overworld.c:996-1044、src/sound.c:75-88）。

**战斗**
- 命中效果：`Cmd_effectivenesssound`（src/battle_script_commands.c:1884-1924）——
  20 → `SE_SUPER_EFFECTIVE`、5 → `SE_NOT_EFFECTIVE`、其余 → `SE_EFFECTIVE`；
  miss 与"没有效果"不出声。cue 从**被打的一方**的 controller 发出，pan 因此指向
  那一侧（`PlayerHandlePlaySE` → `PlaySE12WithPanning(…, SOUND_PAN_*)`，
  src/battle_controller_player.c:2678-2689）。
- 濒死：`PlaySE12WithPanning(SE_FAINT, SOUND_PAN_ATTACKER/TARGET)`
  （src/battle_controller_player.c:2263、src/battle_controller_opponent.c:1206）。
- 经验：`PlaySE(SE_EXP)`（src/battle_controller_player.c:1088）。
- 升级：`fanfare MUS_LEVEL_UP`（data/battle_scripts_1.s:3114）。
- 开战：`PlayBattleBGM` → `GetBattleBGM`（src/pokemon.c:5850-5887）——野生
  `MUS_VS_WILD`、道馆馆主/四天王 `MUS_VS_GYM_LEADER`、冠军 `MUS_VS_CHAMPION`、其余
  训练家 `MUS_VS_TRAINER`（按 `TrainerData.class`）。
- 胜利：`PlayBGM(MUS_VICTORY_WILD)`（src/battle_script_commands.c:3219）/
  `MUS_VICTORY_TRAINER`・`MUS_VICTORY_GYM_LEADER`（src/battle_main.c:3739-3758）。

**其它界面**
- 治疗：`EventScript_OutOfCenterPartyHeal` 的 `playfanfare MUS_HEAL`
  （data/event_scripts.s:1087-1093）。
- 进化：`PlayBGM(MUS_EVOLUTION)`（src/evolution_scene.c:1137）→ 完成时
  `MUS_EVOLVED`（:777，端口走 fanfare）。
- 孵蛋：`Task_EggHatchPlayBGM` 的 `MUS_EVOLUTION_INTRO` → `MUS_EVOLUTION`
  （src/daycare.c:1864-1876），破壳时 `MUS_EVOLVED`。
- 名人堂：`PlayBGM(MUS_HALL_OF_FAME)`（src/hall_of_fame.c:353）。

**脚步/跑步：原作没有这个音**（如实记录，没有自造）。`grep -c PlaySE
src/event_object_movement.c` = 0；`field_player_avatar.c` 里与移动有关的声音只有
ledge（907/1482 `SE_LEDGE`）、Acro 自行车跳（960-984 `SE_BIKE_HOP`）与撞车
（984/1030 `SE_WALL_HIT`）。端口没实现跳台阶与 Acro 车，所以 `SE_LEDGE` /
`SE_BIKE_HOP` 没有调用点（见"未做"）。

## 三、`PlaySE` 的原作门槛（在总线里建模）

1. **优先级门**（`MPlayStart`，src/m4a.c:611-666 + src/m4a.c:87 的 `unk_B`）：
   某个 player 正忙时，新请求只有在**优先级 >= 正在播的那首**时才会开始，否则
   被 **丢弃**；BGM(0) 与 SE3(3) 两个 player 的 `unk_B == 0`，从不拦。
   - 优先级来自 `sound/songs/midi/midi.cfg` 的 `-P`（SE 多为 4/5，`se_wall_hit` 是 2）。
   - player 表来自 `sound/music_player_table.inc` 的 `gMPlayTable`（BGM 10 轨/
     SE1 3 轨/SE2 9 轨/SE3 1 轨；`unk_A` = 1,1,0 决定谁有门）。
   - **忙多久**：该 SE 自己的序列长度（`midi.cfg` + MIDI 速度图换算成 GBA 帧，
     16777216/280896 Hz），从 `sound/songs/midi/*.mid` 抽出来（如 `se_bag_cursor`
     4 帧、`se_wall_hit` 16 帧、`se_door` 33 帧）。
   - fanfare 用 `sFanfares` 自己的时长（src/sound.c:49-64：`FANFARE_HEAL` =
     `{MUS_HEAL, 160}`），抽进 `songs.json` 的 `fanfares`。
2. **音量/声像**：每次请求带 `pan`（`PlaySE*WithPanning` 的 ±64 =
   `SOUND_PAN_ATTACKER`/`TARGET`，include/constants/battle_anim.h:317-318），事件
   带 `pan` 与该曲自己的 `VOL` 标度（`midi.cfg -V`，0..127；缺省 127 是 mid2agb
   的默认，src/../tools/mid2agb/main.cpp:37）。
3. **`PlayBGM` 自己的两个坑**：`MUS_NONE(0xFFFF)` → `mus_dummy`(0)、`gDisableMusic`
   置位时整条 BGM 请求不发出（src/sound.c:568-575 + :66）。两者都在
   `SfxBus::bgm` 里建模。

未建模（写在缺口里）：`PlaySE` 的两道判断（`gDisableMapMusicChangeOnMapLoad` /
quest-log 播放态）、`m4aMPlayVolumeControl` 的 BGM 压低（ducking）、
`SE12PanpotControl` 的"事后改 pan"、m4a 的 8 位输出级。

## 四、离线渲染（第二步）：3 个 SE 变成 wav

`convert.py::extract_sfx_wavs` → `assets/sfx/`，无新依赖（Python stdlib 的
`wave`），数据全部来自 decomp：

| 文件 | 字节 | 长度 | 来源 |
|---|---|---|---|
| `se_select.wav` | 5394 | 0.200 s（2675 帧） | `se_select.mid` + voicegroup127 program 87（`voice_square_1_alt`，duty 2） |
| `se_wall_hit.wav` | 6854 | 0.255 s（3405 帧） | `se_wall_hit.mid` + voicegroup127 program 89（方波，decay 2） |
| `se_ball_throw.wav` | 10770 | 0.401 s（5363 帧） | `se_ball_throw.mid` + voicegroup128 program 22（`voice_directsound` → `sound/direct_sound_samples/sc88pro_wind.wav`） |

格式：16-bit 单声道 13379 Hz = `SOUND_MODE_FREQ_13379`（src/m4a.c:79），也就是
GBA 自己的混音率——decomp 的直读采样本来就是 8-bit/13379 Hz，所以采样那一路
**不需要重采样基准**，只有音高比例 `2^((note-base_key)/12)`。

**忠实于原作的部分**：音符序列与时值（MIDI 速度图；每个 `midi.cfg` 条目都带 `-E`，
mid2agb 的短时长 LUT 关掉，所以 gate time 未被量化——`tools/mid2agb/midi.cpp:635`、
`agb.cpp:507`）、每个音符选的音色（voicegroup program）、音高（十二平均律；m4a 的
`gScaleTable`/`gFreqTable` 与它是同一条曲线，src/m4a_tables.c:67-100）、decomp
自己的采样波形、整曲的 `VOL` 标度（`-V`）。

**明确是近似的部分**（notes 里写清、代码里也写了）：包络——方波/噪声走 GB 硬件那
套 15 级、每周期 1/64 s 的包络，这里按线性处理；directsound 走"每采样向目标靠拢
`param/256`"（255 = 立刻、0 = 保持），因为 `voice_directsound … 255, 0, 255, 127`
这类参数在 m4a 里就是"立刻到满、保持、结尾按 127/256 衰减"；`release` 是渲染器
自己加的短淡出（≤1/16 s，CGB 通道没有硬件 release）；m4a 的逐通道混音、8 位输出级、
`-R` 混响、pan 与 `m4aMPlayVolumeControl` 都没做。

**不支持**（渲染器直接报错，不当成静音糊过去）：noise / programmable-wave /
keysplit 音色——本轮挑的 3 个 SE 都不需要它们。

## 五、途中发现的**既有 bug**（与音效无关，但会串到 SE 上）

`firered_data::battle::TypeChart::effectiveness`（crates/firered-data/src/battle.rs:876-906）
对 `defender.type_ids` **逐项相乘**，而端口的数据里单属性物种两个槽是同一个属性
（`assets/pokedex.json`：`MAGIKARP: ["TYPE_WATER","TYPE_WATER"]`、`CHARMANDER:
["TYPE_FIRE","TYPE_FIRE"]`——这正是 ROM 的存法，summary 屏也靠
`types[0] != types[1]` 判断要不要画第二个属性，见 src/pokemon_summary_screen.c:3367）。
结果是**单属性精灵的属性相性被平方**：0.5×0.5 → 0.25（×10 记法里 10→5→2）、
2×2 → 4（10→20→40，整数截断）。

原作两处都做了去重：
- 伤害：`if (TYPE_EFFECT_DEF_TYPE(i) == type2 && type1 != type2)`（src/battle_script_commands.c:1543-1544）
- AI：同一条守卫（src/battle_ai_switch_items.c:418-421）

影响：单属性精灵之间的克制伤害（例：水打小火龙 4 倍而非 2 倍；同样地
`SE_NOT_EFFECTIVE` 这类事件音在单属性目标上会被算成"普通"）。**本轮没有改它**
（属于战斗数值，不在音效里程碑范围内，而且会动到战斗帧 → 视觉电池），只在这里
记录：修法就是在 `effectiveness` 里对 `type_ids[0] == type_ids[1]` 只算一次
（或者在数据抽取时把重复的第二个属性去掉）。本轮的音效测试特意挑了**双属性**
目标（`TENTACOOL` = WATER/POISON、`BELLSPROUT` = GRASS/POISON）来避开它。

## 六、证据

```text
cargo test -p firered-data -p firered-app
  → app 631 passed（M510 619 + 新增 12）/ data 187 passed（M510 184 + 新增 3）
python3 firered/scripts/content_regression.py --output /tmp/m511-content
  → 13/13 pass（report.json 见 content_report.json）
python3 firered/scripts/visual_oracle.py --output /tmp/m511-vo
  → 18 场景全 pass、校准 3/3（report.json 见 visual_report.json）
python3 -c "import convert; convert.extract_sfx_wavs(ref, assets)"
  → se_select.wav / se_wall_hit.wav / se_ball_throw.wav（大小见上表）
```

新增测试（15 条）：
- data 3：`entries_carry_the_m4a_playback_metadata`（-P/-V/-G 与帧长）、
  `the_player_and_fanfare_tables_match_the_rom`（gMPlayTable 的 4 行 + sFanfares
  14 行）、`the_rendered_ses_are_real_wavs_with_sound_in_them`（WAV 头/采样率/
  峰值/长度）。
- app 12：总线 5 条（忙时按优先级丢弃、BGM/SE3 不拦、`MUS_NONE`→`mus_dummy`、
  fanfare 时长、pan 透传）+ game 6 条（命中效果音按 20/5/10 三类 + 无效不出声、
  球动画 cue 进总线、招式动画 cue 进总线、进图请求地图音乐、撞墙 SE_WALL_HIT 与
  16 帧节奏、门槛端到端）+ battle 1 条（球动画的 cue 以总线形状排队、
  `take_sfx_requests` 取完即空）。

## 七、缺口 / 未做

- **仍然没有任何声音**：wav 只是资产（没有解码/播放代码，没有音频依赖）。
  要真出声还差：① feature 后面的输出后端（cpal 之类）② 把 `SfxBus::request`
  的事件喂给它 ③ 采样表/序列播放器（本轮只渲了 3 个，其余 SE 仍是"没有音"）。
- 脚步/跑步：原作没有这个音（见第二节），没有自造；`SE_LEDGE`（跳台阶）与
  `SE_BIKE_HOP`（Acro 车）因对应机制未实现而没有调用点。
- 战斗侧还有没接的：`playfanfare`/`PlayFanfare` 之外的 `PlayFanfareByFanfareNum`
  调用点（`obtain_item` 的获得道具、徽章、TMHM 等脚本 fanfare——端口还没有对应的
  "获得道具 jingle" 脚本路径）；`SE_FLEE`（逃跑）、`SE_BALL_*` 之外的球类
  （`SE_BALL_CLICK`/`SE_BALL_TRAY_*`）、战斗中的 `PlaySE` 控制器指令
  （`Cmd_playse`，招式动画之外的那批）。
- BGM：只接了地图音乐/战斗音乐/胜利/进化/孵蛋/治疗/名人堂；`savedMusic`
  （换上冲浪/钓竿音乐覆盖）、`Overworld_MusicCanOverrideMapMusic` 的天气/冲浪
  覆盖、`MUS_OBTAIN_ITEM` 等 fanfare 剧本路径、`gDisableMapMusicChangeOnMapLoad`
  的两道判断都没接。
- 总线没建模：m4a 的 BGM ducking（`m4aMPlayVolumeControl`）、`SE12PanpotControl`
  的事后改 pan、`PlaySE` 的 `gQuestLogState` 播放态判断、`sFanfareCounter` 结束后
  的 BGM **恢复**（ROM 是 `m4aMPlayContinue` 续播，不是重新请求）。
- 渲染器：noise/programmable-wave/keysplit 音色、混响（`-R`）、pan、m4a 的
  8 位输出级与逐通道混音都没做；`_adsr` 的 release 是渲染器自己的选择。
- **上面第五节的属性相性平方 bug 仍未修**（战斗数值，建议单独一刀）。
