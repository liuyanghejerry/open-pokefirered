# M512 — 音频输出后端：M511 渲的 SE 第一次真的可听（默认关，`audio` feature 打开）

M511 把 3 个 SE 离线渲成了 wav，但端口没有任何输出端。这轮接上 **cpal**，
`cargo build -p firered-app --features audio` 时才会编译/链接；默认构建
（`cargo build`/`cargo test`/回归脚本）完全不含音频依赖，行为与 M511 逐位一致。

**听感我无法验证**（没有耳朵在这台机器上），但设备这条链路在本机跑通了：
feature 打开时 `AudioOut::open()` 真的连上了 `cpal default device @ 48000 Hz`
并把流跑起来了（一条 feature-gated 测试会打印状态行）。后端仍然做成"没有设备就
静默并说明原因"的形态，而不是启动即失败——无头/CI 机器走那个分支。见第四节。

## 一、后端选型与线程模型

- **选 cpal 而不是 rodio**：rodio 自带解码器（还要拉 symphonia/hound 一类），
  而这里的输入只有 7 个自己渲的 16-bit 单声道 WAV——解码就是"跳过 44 字节头、
  按小端读 i16"（`firered_data::sfx::parse_wav` + `WAV_RATE = 13379`），自己写
  反而更少依赖、更容易解释。cpal 只负责"把帧交给系统"。
- **线程模型**：主的游戏线程只做 `play`：`SfxBus::request` →（门放行时）
  `audio.play_id(id, volume, pan)` → 往 `Mixer.voices` 推一条 `Voice`（O(1)：
  PCM 是 `include_bytes!` 的 `&'static [u8]`，缓存里解一次成 `&'static [i16]`，
  不分配、不读盘）。声音卡的**回调线程**（cpal 自己的线程）每帧从同一个
  `Arc<Mutex<Mixer>>` 取一条混合结果；两边都只短暂持锁，回调里不分配、不做 IO。
- **播放细节**：设备采样率与 13379 Hz 不同（本机常见 44100/48000），
  `Voice.step = 13379 / device_rate`，线性插值取样本；设备声道数 1 时取
  `(l+r)/2`，≥2 时第 0 声道左、第 1 声道右（环形布局，超过 2 声道也只填前两个）。
- **音量/声像**：`gains(volume, pan)` = 模块主音量 0.55 × 曲子的 `VOL` 标度
  （`midi.cfg -V`，事件里已经带着）再乘线性 pan（`PlaySE*WithPanning` 的 ±64，
  0 居中）；`volume = 0` 就是静音。
- **同一 player 的替换**：`MPlayStart` 会重启 player，所以往同一个
  `gMPlayTable` 槽推新 voice 时，先把该槽上还在响的 voice 丢掉——被门拦下的请求
  根本不会走到后端（`SfxBus` 先判门）。
- 设备格式支持 f32 与 i16 两种输出（其余格式记成"不支持"并静默）；建流/启动失败
  都不 panic，`AudioOut::status()` 会给出原因。

## 二、feature 门怎么隔离

- `crates/firered-app/Cargo.toml`：`audio = ["dep:cpal"]`，`cpal = { version = "0.15",
  optional = true }`；**不在 default 里**。
- `main.rs`：`#[cfg(feature = "audio")] mod audio;`——整个后端模块（含 cpal 调用）
  在默认构建里根本不参与编译。
- `SfxBus` 多一个字段 `#[cfg(feature = "audio")] audio: Option<crate::audio::AudioOut>`，
  默认构建里这个字段不存在（`Option<T>` 的 `Default` 让 `#[derive(Default)]` 两种
  情况下都成立）。
- 设备只在**开窗跑**的那条路径打开：`main.rs` 里 `run(config, TitleScreen::new(game))`
  之前调用 `game.enable_audio()` 并打印状态；`--screenshot` / `--script` /
  `--debug-port`（回归 harness）这些无头路径都不会碰它，测试更不会
  （测试自己造 `SfxBus::default()`，`audio` 为 `None`）。
- 打开失败不报错退出：`audio: silent: no default output device` 这样的状态行会打到
  标准输出，游戏照常跑。

## 三、已接的 SE 清单（把 `play(id)` 映射到 wav）

后端只用 **id → label → `assets/sfx/<label>.wav`**（`firered_data::sfx::wav`）这条
通路，所以能出声的就是有渲染的那几个；本轮按 M511 的流程又渲了 4 个
（方波/采样/噪声三类音色都覆盖到了，噪声与 ch1 sweep 是新加进渲染器的）：

| SE | id | 文件 | 字节 | 长度 | 音色 |
|---|---|---|---|---|---|
| `SE_SELECT` | 5 | `se_select.wav` | 5394 | 0.200 s | 方波 duty 2 + sweep 119 |
| `SE_WALL_HIT` | 7 | `se_wall_hit.wav` | 6854 | 0.255 s | 方波 duty 2（decay 2） |
| `SE_BALL_THROW` | 54 | `se_ball_throw.wav` | 10770 | 0.401 s | directsound `sc88pro_wind` |
| **`SE_BAG_CURSOR`** | 245 | `se_bag_cursor.wav` | 1812 | 0.066 s | directsound `ethnic_flavours_ohtsuzumi` + 噪声 |
| **`SE_DOOR`** | 241 | `se_door.wav` | 9894 | 0.368 s | 方波 duty 0 + 噪声 |
| **`SE_EXP`** | 27 | `se_exp.wav` | 10790 | 0.402 s | directsound `sc88pro_square_wave` |
| **`SE_FAINT`** | 16 | `se_faint.wav` | 22192 | 0.828 s | 采样 `unknown_synth_snare` + 方波 + 噪声 |

渲染器本轮补的两块（M511 的 notes 把它们列在"不支持"里）：
- **噪声通道**（`voice_noise` / `voice_noise_alt`）：15-bit（或 period 位=1 时的
  7-bit）LFSR，按 1 位反馈 `(lfsr ^ (lfsr >> 1))` 移位，时钟用音符自己的频率
  （m4a 也是拿同一张 key 表驱动噪声通道）；包络沿用 GB 那套。
- **ch1 的 sweep 寄存器**（`voice_square_1` 的 `pan_sweep` 字节）：每 `time/128` 秒
  频率按 `f >> shift` 升/降（bit 3 为方向）。

其它 id（`SE_SHOP`、BGM…）仍会进总线、进 `sfx` 列表，但**不出声**：没有 wav。
`MUS_*` 一律不出声（没有任何音乐渲染）。

## 四、验证到什么程度、什么没验证（如实说明）

**验证到了**：
- 依赖能拉能编：`cargo build -p firered-app --features audio` 与
  `--release --features "audio debug-server"` 都通过（cpal 0.15 + coreaudio-sys）。
- **设备真的打开了**：`AudioOut::open()` 在本机返回
  `cpal default device @ 48000 Hz`，`is_live()` 为真——也就是说 CoreAudio 的
  默认输出设备被找到、`build_output_stream` 建起来了、`stream.play()` 成功了。
  这条是 feature-gated 的 `opening_the_default_device_never_panics` 测试跑的
  （它会把状态行打出来：`cargo test -p firered-app --features audio --
  opening_the_default_device -- --nocapture`）。
- 混音数学：`gains`（音量/声像）、`Mixer`（voice 播完自清、重采样比例、
  同 player 顶替）、"只有渲过的 id 进 mixer"都有单元测试，全部不需要设备。

**没有验证**：
- **听感**：我没有听过任何一个 SE。能证明的只是"帧被送进了设备"——波形对不对、
  音量大小、左右声道、削顶（我只有 clip 到 ±1，没有限幅器）、under-run 都无从判断。
- **系统混音链路的下游**：设备实际输出到耳机/扬声器、系统音量、独占模式等。
- 无设备分支（`silent: …`）只由单元测试构造的假后端覆盖过，没有在真·无设备机器上跑过。

## 五、证据

```text
cargo build -p firered-app                     # 默认：不含 cpal，13 warning（与 M511 相同）
cargo test  -p firered-data -p firered-app     # app 631 + data 187 = 818 全绿（与 M511 基线一致）
cargo build -p firered-app --features audio    # 通过（拉取并编译 cpal 0.15/coreaudio-sys）
cargo test  -p firered-app --features audio    # app 636 全绿（631 + 5 条 audio 单测）
python3 firered/scripts/content_regression.py --output /tmp/m512-content   # 13/13
python3 firered/scripts/visual_oracle.py --output /tmp/m512-vo             # 18/18、校准 3/3
```

新增测试（5 条，都在 `audio` feature 下）：
- `gains_follow_volume_and_pan`：居中相等、目标侧偏右、攻击侧偏左、`VOL` 标度、
  `volume = 0` 静音。
- `the_mixer_plays_a_voice_out_and_stops`：`se_select` 解出样本（非静音）、
  播完自己消失、mixed frame 计数。
- `a_higher_device_rate_plays_the_same_voice_longer`：48000 Hz 下同一条 voice
  被拉长（重采样比例）。
- `only_the_rendered_ids_reach_the_mixer`：没渲染的 id（`SE_SHOP`）不发声、
  渲染过的 id 会进 mixer、同一 player 的新 SE 把旧的顶掉（SE2 的 `se_select`
  与 SE1 的 `se_door` 并存）。
- `opening_the_default_device_never_panics`：唯一碰系统音频层的一条——开默认设备
  （本机 `cpal default device @ 48000 Hz`），状态行非空、`play_id` 不 panic。

默认构建下这 4 条不存在（模块不编译），所以基线仍是 **818**。

## 六、缺口 / 未做

- **只有 7 个 SE 能出声**，且**没有任何 BGM/音乐**（渲染器不处理 `MUS_*`；
  `PlayBGM`/`PlayFanfare` 只进总线）。
- 没有做：m4a 的多轨混音与 8 位输出级、混响（`-R`）、BGM ducking、循环 SE
  （`SE_RAIN` 那类 SE3 循环音）、cry（`PlayCry` 完全没接）、
  programmable-wave / keysplit 音色的渲染。
- 后端不做优先级抢占的声音级联（门的判断在总线，后端只按"同 player 顶替"处理）；
  也没有限幅器（只有 clip 到 ±1），密集事件同时响起时可能削顶。
- 设备选择只取系统默认输出设备，没有设备切换/热插拔处理（cpal 的
  `devicechanged` 事件没接）。
- `--screenshot`/`--script` 等无头路径刻意不发声；真机上想听需要
  `--features audio` 开窗跑。
