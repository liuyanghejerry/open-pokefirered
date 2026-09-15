# M529 — 宝可梦的叫声（`PlayCry`）：渲染花名册 + 接线

M510–M512 做了音效与事件总线，M528 做了 BGM 渲染与循环播放；这轮补上叫声——
`PlayCry` 是原作里出现频率最高的一类声音（战斗放出/濒死、摘要页、孵蛋、进化、
标题画面），而 M510 的调用点普查里一个都没接。

## 一、渲染方法（`convert.py::extract_cry_wavs`，逐条标行号）

叫声**不是序列**，是**一个采样**：

- `sound/cry_tables.inc` 给每个物种一个 `cry Cry_<Species>` 表项
  （`asm/macros/music_voice.inc:142-146`：type 0x20、key 60、采样指针、包络
  255/0/255/0）；`Cry_<Species>` 是 `sound/direct_sound_data.inc:307+` 的
  `.incbin "sound/direct_sound_samples/cries/<species>.bin"`。
- 播放参数来自 `PlayCryInternal`（src/sound.c:374-482）：13 种 `CRY_MODE_*`
  各自的 `length`/`release`/`pitch`/`chorus`/`volume`（+ `reverse`），
  `SetPokemonCryPitch`（src/m4a.c:1711-1718）把 pitch 拆成 key 与 1/64 半音的
  tune，cry player 的 song 模板（src/m4a_tables.c:259-287）只有一条 `TIE`。
- **checkout 里的采样本来就是 8-bit 单声道 10512 Hz**（GBA 的叫声采样率），
  所以资源**保持 8-bit**：它是 ROM 自己数据的逐字节拷贝（转 16-bit 只会让体积
  翻倍、音质不变）。**模式差异不在资源里**：`PlayCryInternal` 是把参数交给
  m4a 播放器，同一份采样服务所有模式——所以模式（音高/音量/时长/release/
  reverse/chorus）在**播放时**由 mixer 施加（见第三节）。
- **花名册**（护栏）：只渲**本端口真正会用到的**物种——`assets/encounters.json`
  的野生表 ∪ `assets/trainers.json` 的训练家队伍 ∪ 端口场景点名的 fixture
  （三只初学者、三兽、蛋/孵蛋相关、常见测试物种）。**已渲 188 个 / 全表 388 个
  采样**，合计 **1.50 MB**（中位 8.1 KB，最小 1.9 KB，最大 23.6 KB；时长中位
  0.765 s、最长 2.238 s）。`assets/cries/index.json` 登记
  species/cry_id/帧数/时长/字节/峰值/来源 + 两个计数，另生成
  `crates/firered-data/src/cries_gen.rs`（`include_bytes!` 表）。
- cry id 用 `SpeciesToCryId`（src/pokemon.c:5234-5243）：OLD_UNOWN 段之前是
  **恒等映射**，花名册整段都在其中（dex 序号 1..248），所以 `cry_id` 就是
  dex 序号。

## 二、数据层（`firered-data::cries`）

- `cries()` / `cry(species)` / `cry_of_id` / `species_of_id` / `roster_len`。
- **模式表**：`CryMode`（13 种）→ `CryParams{length, release, pitch, volume,
  chorus, reverse}`，逐值照 `PlayCryInternal`；`CRY_VOLUME` = 120
  （include/constants/sound.h:41）。
- `pitch_semitones()`：`val + 0x80` 拆成 key（每级半音）与 1/64 半音的 tune，
  `semis = (key − 60) + (tune − 64)/64`。15360 = 原调；FAINT 的 14440 =
  **−3.1875 半音**；HIGH_PITCH 的 15800 = +1.4375。
- `chorus_semitones()` = chorus/64（`SetPokemonCryChorus` 让第二条轨的 tune
  偏移 val，src/m4a.c:1745-1756）。
- `should_play_normal` / `mode_for`：照 `ShouldPlayNormalMonCry`
  （src/battle_gfx_sfx_util.c:1045-1061）——有异常或血条到黄色及以下 → WEAK。

## 三、播放语义（`audio` feature，逐条标行号）

- **不走优先级门**：叫声跑在 m4a 自己的 cry player 上
  （`gPokemonCryMusicPlayers`，`SetPokemonCryTone` 选空闲轨、否则抢 clock 最大的，
  `MAX_POKEMON_CRIES` = 2，src/m4a.c:1660-1700、include/gba/m4a_internal.h:377），
  所以它不会顶掉 BGM/SE，最多两条同时响（第三条抢最旧的）。
- **音高**：`2^(semis/12)` 乘到采样步长上（`MidiKeyToFreq` 的等音律曲线，
  src/m4a.c:23-43）。
- **时长**：先按 `length` 帧（60 fps → 设备帧）保持，然后按 `xRELE` 的**速率**
  淡出（每帧 `release/256`，所以 225 几乎是硬切、100 慢些、0 = 不淡直到采样
  自己播完，`xRELE` 的语义见 src/m4a_tables.c:282-284 与 m4a 的 RELEASE 处理）。
- **reverse**：`CRY_MODE_ECHO_START` / `…_GROWL_1` 的样本倒放（读游标从末尾
  往头走）。
- **chorus**：`chorus != 0` 时再叠一条按 `chorus/64` 升半音的采样
  （`SetPokemonCryChorus` 的 trackCount = 2）。
- 顺带修了 M512 的一个老 bug：`decode` 之前把**整个 WAV（含 44 字节头）**当采样
  解，16-bit 的 SE 一直白放 22 个头部样本；现在只解 `data` chunk，并按位宽
  支持 8-bit（叫声）。

## 四、接线点（各标行号）

| 时机 | 原作 | 端口 |
|---|---|---|
| 野生开场敌方出现 | `SpriteCB_MoveWildMonToRight` → `PlayCry_Normal(species, 25)`（src/battle_main.c:1891-1902） | intro lead-in 结束（或被按键跳过）时补一次，一次性标志；pan +25 |
| 双方放出 | `Task_PlayCryWhenReleasedFromBall`（src/pokeball.c:680-702），NORMAL/WEAK 由 `ShouldPlayNormalMonCry` 决定 | 球的 `FOE_BALL_OPEN` 时刻（敌方，+25）与 `SEND_OUT_BOX_IN`（我方，−25） |
| 双方濒死 | `playfaintcry` → `PlayCry_ByMode(…, ±25, CRY_MODE_FAINT)`（data/battle_scripts_1.s:2801-2812、src/battle_script_commands.c:5075-5083、battle_controller_player.c:2696-2699 / opponent.c:1611-1616） | `Step::Faint`（敌方 +25、我方 −25） |
| 摘要页打开 | `PlayCry_ByMode(…, 0, NORMAL/WEAK)`（src/pokemon_summary_screen.c:5183-5188） | 队伍页 SUMMARY 按下时（pan 0） |
| 孵蛋 | `PlayCry_Normal(species, 0)` + `IsCryFinished`（src/daycare.c:1913-1918） | 场景 state 3；等待时长改用样本自身长度（没渲染的物种回退旧的 60 帧常量） |
| 进化 | `PlayCry_Normal(preEvoSpecies, 0)` / `PlayCry_Normal(postEvoSpecies, 0)`（src/evolution_scene.c:686、768） | 场景开场与完成时 |
| 标题画面 | `PlayCry_Normal(TITLE_SPECIES, 0)`，`TITLE_SPECIES = CHARIZARD`（src/title_screen.c:31、708-716） | 标题屏初始化时 |

## 五、测试

- data（213 = 208 + 1 + 4）：花名册/全表计数与 index 一致、每个 WAV 合法
  （8-bit 单声道 10512 Hz、帧数对上、不是静音、时长 0.15–2.5 s）、模式表逐值
  对 `PlayCryInternal`（含 pitch → 半音换算与 `should_play_normal` 判定）。
- app（797）：`a_cry_request_names_the_species_and_its_mode`（事件带物种名、
  cry_id、模式、pan、CRY_VOLUME，且 debug JSON 里 `source: "cry"` +
  `cry_mode`）、`the_battle_cries_on_sendout_and_faint`（野生战斗里敌方放出
  （+25、NORMAL）与我方放出（−25）各叫一次，濒死时 `cry_mode == "faint"`）。
- `--features audio`（805）：`a_cry_plays_with_its_modes_pitch_and_length`
  ——NORMAL 播满样本长度（8184 帧）、DOUBLES 被 20 帧的 `length` 截断、
  FAINT 低 3.19 半音因此播放更久（比值 = 2^(3.1875/12)）、reverse 从样本
  末尾开始。

## 六、证据

```text
cargo test -p firered-data -p firered-app
  → app 797 passed（M528 795 + 2）/ data 213 passed（M528 209 + 4）
cargo test -p firered-app --features audio
  → app 805 passed（797 + 8 条 audio 单测）
cargo build -p firered-app / --features audio
  → 都通过（默认构建不含音频 crate）
python3 scripts/content_regression.py --output /tmp/m529-content   → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m529-play        → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m529-vo             → 18/18、校准 3/3
python3 -c "import convert; convert.extract_cry_wavs(ref, assets)"
  → 188 个物种 / 全表 388，1.50 MB
```

## 七、没能验证的部分（如实说明）

- **听感**：我没有听过任何一个叫声（也没有耳朵在这台机器上）。能证明的是：
  采样数据与 ROM 的 `.wav` 逐字节相同（渲染就是拷贝）、模式参数逐值对表、
  播放的时长/音高**数学**对（单测）、设备能开（`cpal default device @ 48000 Hz`，
  M512 起就验证过）。
- **m4a 的 cry 播放细节**：chorus 在 ROM 里是两条轨（`trackCount = 2`）同时跑，
  我用两条 voice 近似；`xRELE` 的确切单位（我按 1/256 每帧的速率实现）与
  m4a 的 `RELEASE` 指令细节没有真机 A/B。
- **花名册之外**：没渲染的物种（其余 200 个）叫不出声——只记事件（`id` 0、
  `name` "UNKNOWN_SPECIES"）。

## 八、缺口 / 未做

- **叫声只覆盖花名册 188 / 388**；Hoenn 段（`SpeciesToCryId` 要查
  `sHoennSpeciesIdToCryId`，src/data/pokemon/cry_ids.h）没渲。
- 招式动画里的 cry（`battle_anim_sound_tasks.c:154-270` 的 HIGH_PITCH /
  ROAR / GROWL / ECHO 族，对应 Howl/Roar/Growl/Hyper Voice）没接——那些招的
  动画脚本还没进端口。
- `PlayCry_ReleaseDouble`（双打的两只轮叫，src/pokeball.c:706-770）没接；
  双打画面本身也还没做。
- BGM 在叫声期间被压低（`m4aMPlayVolumeControl(&gMPlayInfo_BGM, TRACKS_ALL, 85)`
  + `Task_DuckBGMForPokemonCry`，src/sound.c:311-345）没做。
- 叫声仍然只在 `audio` feature 打开时出声；默认构建只记事件。
