# M528 — BGM 渲染第一刀：把渲染器扩到多轨乐曲，并接上循环播放

M511/M512 的渲染器只会渲**单旋律 SE**（一条通道、一个 voicegroup、没有循环点）。
这轮把它扩到**乐曲**：多轨混音、每轨的音量/声像、鼓组（噪声）、keysplit 与
programmable wave 音色、`[`/`]` 循环点，并把渲染出来的循环接进 `audio` feature
的播放端（循环 + 淡出/切换）。**默认构建仍然不发声**（不引依赖、不碰设备）。

## 一、渲染管线（`convert.py`，逐条标行号）

新代码在 `convert.py` 的 "multi-track music rendering (M528)" 一节，与 SE 共用
`_adsr` / `voicegroup_programs` / `tick_to_seconds`：

1. **完整解析 `midi_parse`**：每个 `MTrk` 是一条轨道；音符记
   `(start, len, key, velocity, program)`（program = 该轨当前的 m4a `VOICE n`，
   mid2agb 把 MIDI 的 program change 翻成它，`tools/mid2agb/agb.cpp:512`）；
   CC7 与 CC10 各自记时间线；track 0 的 **Marker meta 事件（0x06）**给出循环点
   （`[` 与 `]`，.mid 文件 69e963f 的循环标记改动就是这么写的）；
   tempo 事件（0x51）给速度图。
2. **每轨的音量与声像**（原作逐条对应）：
   - CC7 → m4a `VOL , n*<label>_mvl/mxv`（`tools/mid2agb/agb.cpp:358`），
     m4a 混音时 `x = (vol * volX) >> 5`（`TrkVolPitSet`，`src/m4a.c:772`）；
     每轨初始 `VOL = 127*<label>_mvl/mxv` 就是曲子的 `-V`（`agb.cpp:443`）。
   - CC10 → `PAN c_v(value-64)`（`agb.cpp:361`），m4a 里 `y = 2*pan` 截断到
     ±128，左右增益 `volML = (127-y)*x >> 8`、`volMR = (y+128)*x >> 8`
     （`src/m4a.c:780-783`）——渲染器用的就是这两条式子。
   - 音符力度（`NOTE , key, velocity`）再乘一层 `velocity/127`。
   - **CC1（调制）与 pitch bend 没做**（见缺口）。
3. **音色解析 `resolve_voice`**（每通道的 voicegroup 选择）：
   - 曲子用自己的 voicegroup（`midi.cfg -G`），轨道的 program 是组内的下标；
   - `voice_keysplit <group>, <table>`：按
     `sound/keysplit_tables.inc` 的"键 → 组内 program"表**换到另一个
     voicegroup**（`asm/macros/music_voice.inc:130-134`）；
   - `voice_keysplit_all <group>`：整段换组、保留 program
     （`music_voice.inc:136-140`）。
   三层以内的嵌套都跟，超过就报错（不当静音糊过去）。
4. **合成**（四种音色，都在 `_synth_note` 里）：
   - 方波（duty 0-3 + ch1 的 sweep 寄存器）；
   - 噪声（15/7-bit LFSR，按音符频率打拍）——**鼓组主力**；
   - directsound（decomp 自己的 `sound/direct_sound_samples/*.wav`，8-bit
     13379 Hz，按 `2^((key-base_key)/12)` 变调）；
   - **programmable wave**（新增）：`sound/programmable_wave_samples/NN.pcm`
     的 16 字节 = 32 个 4-bit 样本当一个波形周期，按音符频率循环播放，
     音色表在 `sound/programmable_wave_data.inc`（`ProgrammableWaveData_N`）。
5. **循环**：只渲 `[`..`]` 这一段（`mus_vs_wild` 的前奏就落在循环点之前，被
   丢掉）；**跨过循环末的音符回绕到文件开头继续写**——这正是 ROM 循环跳转的
   效果（尾巴叠在头上），所以文件本身就是一条无缝循环，不需要淡入淡出补丁。
   实测四首的循环缝跳变都小于文件内 99.9 分位的采样跳变（不是硬切）。
6. **混音与归一化**：所有轨相加，然后归一化到 0.89 峰值（各曲原始峰值
   0.55–1.87，不归一化要么削顶要么响度差一倍；m4a 自己的输出级也起这个作用）。

## 二、渲出来的曲子（`assets/bgm/`）

**采样率 8000 Hz 立体声**（SE 保持 GBA 原生的 13379 Hz 单声道）：真新镇的
循环 43.6 s，13379 Hz 立体声要 2.33 MB，超了"每首 ≤ ~1.5 MB"的预算；8000 Hz
下四首都达标（同时保留声像——CC10 在这些曲子里用得很多，是真效果）。

| 曲子 | `MUS_*`(id) | 字节 | 时长/循环 | 轨 | 音符 | 渲染器要点 |
|---|---|---|---|---|---|---|
| `mus_pallet` | MUS_PALLET (300) | 1,396,408 | 43.64 s（tick 0..1536） | 7 | 520 | 钢琴/吉他采样 + 方波伴奏 + keysplit 钢琴 |
| `mus_poke_center` | MUS_POKE_CENTER (303) | 1,059,352 | 33.10 s（tick 0..1536） | 11 | 695 | 风琴采样 + programmable wave 铃 + 拨弦贝斯 |
| `mus_route1` | MUS_ROUTE1 (291) | 794,528 | 24.83 s（tick 12..1164） | 9 | 538 | 弦乐采样 + 鼓组（噪声） |
| `mus_vs_wild` | MUS_VS_WILD (298) | 1,012,792 | 31.65 s（tick 960..3264） | 9 | 1108 | 战斗曲：程序波形主旋律 + 噪鼓 + 贝斯（循环点前有 960 tick 前奏被丢掉） |

`assets/bgm/index.json` 记下每首的 id/name/循环 tick/帧数/时长/轨道数/音符数/
峰值/字节，`firered_data::sfx` 的 `music_loops()` / `music_for(id)` /
`music_wav(label)` 暴露给 app。

## 三、播放语义（`audio` feature，逐条标行号）

- **请求 → 循环**：`SfxBus::request` 里门放行后，`PlayBgm` 的请求若命中
  `sfx::music_for(id)` 就交给 `AudioOut::play_music_id`（`crates/firered-app/src/sfx.rs`）；
  没有渲染的曲子（如 `MUS_TITLE`）照旧只进事件日志、不出声。
- **切换**：`PlayBGM` → `m4aSongNumStart` → `MPlayStart(gMPlayInfo_BGM)`
  （`src/sound.c:568-575`、`src/m4a.c:107-115`）**重启 BGM player**，所以后端
  在同一个 player 槽上换 voice（旧的立刻停）；overworld 的换图音乐也是先停
  后起（`MapMusicMain` case 6 等 `IsBGMStopped()`，`src/sound.c:88-97`）。
- **循环**：voice 播到末尾回到开头（`Voice.looping`），BGM 的循环长度就是 wav
  的帧数。
- **淡出/淡入**：`FadeOutBGM(speed)` / `FadeInBGM(speed)`（`src/sound.c:301-309`
  → `m4aMPlayFadeOut`/`FadeIn`，`src/m4a.c:202-230`）；实际斜率在
  `FadeOutBody`（`src/m4a.c:692-762`）：音量按 `fadeOV >> FADE_VOL_SHIFT`
  （0..64）每 `speed` 个**游戏帧**走 1/4 步，所以 speed 4 = 64→48→32→16→0，
  16 个游戏帧；到 0 就停轨并暂停 player（`src/m4a.c:715-745`），后端据此丢掉
  voice。`speed` 按设备采样率折算成设备帧。
- **调用点**：标题开屏 `m4aSongNumStart(MUS_TITLE)`（`src/title_screen.c:389`）；
  离开标题 `FadeOutBGM(4)`（`src/title_screen.c:722-730`）；名人堂/演职员表结束
  `FadeOutBGM(4)`（`src/hall_of_fame.c:649-655`，端口把 HOF 与 credits 合在一起）。
- **默认构建**：`fade_music` 与 `bgm` 一样两种构建都存在（默认构建里只是没有
  后端可转发），设备只在开窗路径打开。

## 四、测试

- data（默认构建）：`the_rendered_music_is_one_real_loop_each` —— 四首都是
  立体声 16-bit、**帧数 = index 记录的帧数**、`帧数/采样率 ≈ loop_seconds`
  （= 循环点之间的时长）、峰值 > 4000、左右声道确有差异（声像真的生效）、
  是 `MUS_*` 而非 SE、能被 `music_for(id)` 按 id 查到。
- app（默认构建）：`a_bgm_request_carries_a_rendered_loop`（事件 → 循环 →
  wav 帧数 = 循环帧数、时长 = 循环时长、`MUS_TITLE` 没有渲染但仍记事件、
  换曲是同一个 player 槽上的两条事件）、`fading_the_music_is_not_a_sound_event`
  （淡入淡出不进事件日志）。
- app（`--features audio`）：`a_music_request_loops_on_the_bgm_player`（播过自身
  长度仍在响 = 真循环；换曲顶替后仍只有一条 BGM voice）、
  `music_fades_move_in_quarter_steps`（48 kHz 上 speed 4 = 每 3200 设备帧一步、
  四步后 voice 消失、fade-in 能把声音拉回来）。

## 五、没能验证的部分（如实说明）

- **听感**：我没有听过这四首曲子（也没有听过 M512 的 SE）。能验证的是：循环
  文件的长度/声道/峰值/左右差异、循环缝的跳变统计、混音数学、播放语义
  （循环真的会回绕、淡出真的会在 4×speed 帧后停）、设备能打开
  （本机 `cpal default device @ 48000 Hz`，流已 `play()` 成功）。
- **音是否"对"**：渲染器对 m4a 的近似（包络、directsound 的 level 逼近、
  噪声的时钟频率、programmable wave 的周期解释）没有真机 A/B；我只能保证
  音符序列/时值/音高/循环点/音量声像这些**结构性**的东西与原作数据一致。
- **CC1（调制）与 pitch bend 未实现**：原作里用于颤音/滑音，本渲染器直接忽略。
- **8000 Hz 的降采样**：高频会有混叠、采样类音色偏闷（这是为了每首 ≤1.5 MB
  的取舍，见第二节）。

## 六、证据

```text
cargo test -p firered-data -p firered-app
  → app 795 passed（M527 793 + 2）/ data 209 passed（M527 208 + 1）
cargo test -p firered-app --features audio
  → app 802 passed（795 + 7 条 audio 单测）
cargo build -p firered-app / --features audio
  → 都通过（默认构建不含 cpal）
python3 scripts/content_regression.py --output /tmp/m528-content   → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m528-play        → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m528-vo             → 18/18、校准 3/3
python3 -c "import convert; convert.extract_bgm_wavs(ref, assets)"  → 四首（见第二节表格）
```

## 七、缺口 / 未做

- 92 首曲子里只渲了 **4 首**；`MUS_TITLE`/`MUS_CREDITS`/`MUS_HEAL` 等常用曲目
  仍然只记事件不出声。**叫声（`PlayCry`）没有渲染也没有播放**（M510–M528 一直
  没做）。
- 渲染器不做：m4a 的逐通道混音与 8 位输出级、混响（`-R`）、CC1/pitch bend、
  ADSR 的逐 tick 精确模拟、`voice_noise` 的 7-bit/周期表精确映射。
- 播放端不做：SE 与 BGM 的优先级抢占（门在总线）、限幅器（只 clip）、
  设备热插拔、多设备选择；BGM 的 `savedMusic`/冲浪覆盖等换曲规则仍缺
  （M511 就记过）。
- 音效侧的 `Cmd_playse`/`SE_FLEE`/球类音、fanfare 剧本路径照旧未接。
