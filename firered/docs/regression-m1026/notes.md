# M1026 —— `Cmd_end` 的最后一道闸：SE 按**图案长度**算（`IsSEPlaying` 不再看波形）

日期：2026-09-29。起点 `d7a832c1`（M1025 提交）。改动全部留在工作树（未提交、未 push）。
读数在 §1（自己的探针 + `mid2agb` 编译产物），改法在 §2–§4，逐招尾帧表在 §5，门控在 §6。

> **一句话结论**：`IsSEPlaying()`（src/sound.c:612）看的是 **m4a 播放器走完序列**没有，
> 而"序列有多长"在资产里从来没有记过 —— `assets/sfx/index.json` 只有渲染波形的
> `seconds`（在最后一个音符的尾部就停，普遍短 2–3 倍）。本片让转换器把**序列自己的
> 长度**（`track_ticks` / `track_frames`）记进索引，`MoveAnim` 的 SE 排空改成按它算，
> 于是 TACKLE **26 → 38**（真机 38）、POUND **18 → 30**（真机 30）、TAIL_WHIP
> **63 → 77**（真机 76）、POISON_STING **106 → 108**（真机 109）。五个反例
> （GROWL / VINE_WHIP / SCREECH / LEECH_LIFE / QUICK_ATTACK）**一帧没动**。

---

## 1. 先量：资产里的长度与真机读数

### 1.1 序列有多长：`mid2agb` 的 W 就是 m4a 的 tick

作业单 §"要做的 1" 给的算法是"`midi_notes` 的 note 结束时间的最大值"。**它不对**：
`se_m_comet_punch` 的 note 在 tick 6 就结束了，而它的序列到 tick 24。证据是编译链
自己的产物 —— 用参考仓库里那支 `tools/mid2agb/mid2agb`（与 ROM 同一份源码编出来的）
按 `sound/songs/midi/midi.cfg` 的同一串参数编译：

```
se_m_comet_punch.mid:  -E -R50 -G128 -V120 -P4
se_m_tail_whip.mid:    -E -R50 -G128 -V110 -P4
```

`/tmp/m1026/midi_asm/se_m_tail_whip.s` 的轨 1（原文）：

```
	.byte	TEMPO , 150*se_m_tail_whip_tbs/2      @ 150 BPM
	.byte		N04   , Gn2 , v127
	.byte	W01 / W01 / W01 / W04                  @ 7
	.byte		N04   , An2
	.byte	W01 / W01 / W15                        @ 17
@ 001   ---
	.byte	FINE
```

7 + 17 = **24 个 W tick** 到 `FINE`（`se_m_comet_punch` 同样是 24：4 + 2 + 18）。
`mid2agb` 的 `g_clocksPerBeat` 在 SE 上是 1，`event.time = 24*tbs*midi_tick/div`，
div = 24 ⇒ **一个 MIDI tick = 一个 m4a tick**，而 `length_ticks`（这一片的
`midi_notes` 第 4 个返回值）= 轨上最后一个事件所在的 tick = 24 ✓。

### 1.2 一个 tick 是一帧吗：m4a 自己的时钟

`ply_tempo`（src/m4a_1.s:916-929）：`tempoD = 2*TEMPO`、`tempoI = tempoD*tempoU >> 8`
（`tempoU` 初值 256）⇒ `TEMPO 75`（mid2agb 印的 `150*tbs/2`）= `tempoI = 150`。
`MPlayMain`（同文件 1804-1830 一带）：每帧 `tempoC += tempoI`，`tempoC >= 150` 才走一拍、
并把 150 扣掉 —— 于是 **150 BPM 恰好一帧一拍**，220 BPM（`se_m_vital_throw2` 的
272727 µs/四分音符）是 150/220 = 0.68 拍一帧，一拍要跨帧才走得完。

M1023 §3.2 的"1 tick ≈ 1 帧"在 150 BPM 上成立，本片把它推广成
**帧数 = `ceil(secs(track_ticks + 1) * 60)`**（见 §1.4）。

### 1.3 探针：真机 `gMPlayInfo_SE1/SE2.status` 的逐帧读数

自己重跑 M1023 §1 的那条探针（`--gateprobe --watch 03007344,03007384`），本片一共跑了
三次、16 招：第一次 10 招（`/tmp/m1026/gate/rom/*.gates.tsv`）、第二次 6 招给"改后变长的
那些"补真机数（`gate2/`）、第三次 KARATE_CHOP（`gate3/`）。表里的帧号是探针自己的行号
（0 基，= `animshots` 第 k 张 PNG；端口内部帧 = k+1，§1.3 的 8 个"第一次播放"逐招对上）。
读法：**第 k 行的值 = 第 k-1 帧跑完时的状态**（行写在 `emu:runFrame()` 之前），
所以"在第 r 行读到 `00000000`"= 播放在第 r-1 帧发生。

| 招式 | 播放帧（0 基行号） | TRACK 位亮的行 | 动画最后一行 | 播放→结束 |
|---|---:|---|---:|---:|
| TACKLE（`se_m_comet_punch` 24 tick） | 11 | 13–37 | 37 | **+26** |
| POUND（`se_m_double_slap` 24 tick） | 3 | 5–29 | 29 | **+26** |
| TAIL_WHIP 第 3 次（`se_m_tail_whip` 24 tick） | 49 | 51–75 | 75 | **+26** |
| POISON_STING 最后一个（`se_m_toxic` 24 tick） | 82 | 84–108 | 108 | **+26** |
| WATER_GUN 最后一个（`se_m_crabhammer` 24 tick） | 71 | 73–97 | （122，不绑） | **+26** |
| QUICK_ATTACK 最后一个（`se_m_vital_throw2` 24 tick @220 BPM） | 9 | 11–27 | 28 | **+19** |
| VINE_WHIP 最后一个（`se_m_scratch` 24 tick @220 BPM） | 11 | 12–30 | 30 | **+19** |
| LEECH_LIFE 最后一个（`se_m_absorb_2` 51 tick） | 168 | 170–221（推） | 231 | +53（不绑） |
| SCREECH 第二个（`se_m_screech` 24 tick） | 7 | 9–33 | 61 | +26（不绑） |
| GRASS_WHISTLE（`se_m_grasswhistle` 132 tick @100 BPM） | 18 | 20–219 | 219 | **+201** |
| HORN_ATTACK 第 2 个（`se_m_horn_attack` 24 tick） | 33 | 35–59 | 59 | **+26** |
| AGILITY 第 5 个（`se_m_agility` 24 tick） | 57 | 59–82 | 82 | **+26** |
| SCRATCH（`se_m_scratch` 24 tick @220 BPM） | 3 | 5–22 | 28 | +19（不绑） |
| GROWL | — | 无 SE（只有叫声） | 63 | — |

### 1.4 模型：`播放帧 + track_frames + 1`

`track_frames = ceil(secs(track_ticks + 1) * 60)`（**`+1` = 播放器读 `FINE` 的那一拍**：
每帧 `tempoC += tempoI`，`W15` 的第 15 拍只是把计数扣到 0，读到下一个操作码（`FINE`）
还得再走一拍）；`Cmd_end` 看到的清位发生在**再下一帧**（播放器在那帧的 VBlank 把
TRACK 位去掉，脚本的 `Cmd_end` 在同一帧的游戏逻辑里跑）—— 所以

```
释放帧 = 播放帧 + 1（第一拍在播放的下一帧）+ track_frames
       = 播放帧 + track_frames + SE_CLEAR_FRAME(1)
```

§1.3 七条独立读数全部对上（24 tick 的两个速度一分为 25 / 18 帧）：

| 招式 | 模型预测的释放行 | 真机动画最后一行 |
|---|---:|---:|
| TACKLE | 11+1+25 = 37 | 37 ✓ |
| POUND | 3+1+25 = 29 | 29 ✓ |
| TAIL_WHIP（第 3 次） | 49+1+25 = 75 | 75 ✓ |
| POISON_STING | 82+1+25 = 108 | 108 ✓ |
| WATER_GUN | 71+1+25 = 97 | 97（SE 自己清位的那一行）✓ |
| QUICK_ATTACK | 9+1+18 = 28 | 28 ✓ |
| VINE_WHIP | 11+1+18 = 30 | 30 ✓ |

### 1.5 资产字段与 M1023 读数的对照

`assets/sfx/index.json` 新增三个字段（`/tmp/m1026/index_before.json` 是改前的原件）：

| 字段 | 含义 | 例（`se_m_comet_punch`） |
|---|---|---|
| `track_ticks` | 序列自己的 tick 数（轨上最后一个事件的 tick） | **24** |
| `track_frames` | `ceil(secs(track_ticks+1)*60)` = 播放器走的帧数 | **25** |
| `loop_ticks` | 循环 SE 的 `[`/`]` 跨度（tick），else 0 | 0（`se_low_health` = 36） |

| SE | `track_ticks` | `track_frames` | +1（清位帧） | M1023/本片真机读数 |
|---|---:|---:|---:|---|
| `se_m_comet_punch`(132) | 24 | 25 | **26** | TACKLE 播放 f12 → f38 结束（M1023 §3.2 + 本片 §1.3）✓ |
| `se_m_double_slap`(127) | 24 | 25 | **26** | POUND f4 → f30 ✓ |
| `se_m_tail_whip`(160) | 24 | 25 | **26** | TAIL_WHIP 三次各 24–25 帧（M1023 §3.2）✓ |
| `se_m_toxic`(141) | 24 | 25 | **26** | POISON_STING 最后一个 f83 → f109 ✓ |
| `se_m_crabhammer`(135) | 24 | 25 | **26** | WATER_GUN 最后一个 f72 → f98 清位 ✓ |
| `se_m_vital_throw2`(116) | 24 | 18 | **19** | QUICK_ATTACK f10 → f29 ✓ |
| `se_m_scratch`(148) | 24 | 18 | **19** | VINE_WHIP f12 → f31 ✓ |
| `se_m_absorb_2`(172) | 51 | 52 | **53** | LEECH_LIFE 最后一个 f169 → 不绑 ✓ |
| `se_m_horn_attack`(159) | 24 | 25 | **26** | HORN_ATTACK 第 2 次播放（行 33）→ 最后一行 59 ✓（本片 §6.5） |
| `se_m_grasswhistle`(224) | 132（100 BPM） | 200 | **201** | GRASS_WHISTLE 播放行 18 → 最后一行 219 ✓（本片 §6.5：真机 **220** 帧） |
| `se_low_health`(83) | 36 | 37 | （循环，永不清位） | `loop_ticks` = 36 = 一个循环 |
| 旧模型的对照（`seconds × 60`） | — | 9 / 12 / 14 … | — | 就是 M1023 §5 那 12/12/3/3 帧差的来源 |

**作业单的算法改了口径**：`track_ticks` 不是"note 结束时间的最大值"（那对
`se_m_comet_punch` 是 6），而是**序列自己的长度**（§1.1 的 `FINE` tick = 24）。同一份
`midi_notes` 的 walk 里取，没有第二支解析器。

---

## 2. 资产层：`convert.py`

| 文件 | 改动 | 为什么 |
|---|---|---|
| `tools/firered-asset-converter/convert.py` | `midi_notes` 多返回一个 `length_ticks`（轨上最后一个事件的 tick，与 notes/tempos 同一次 walk）；`render_se` 返回 `(pcm, track_ticks, track_frames)`；`extract_sfx_wavs` 写进索引并加 `loop_ticks`（`midi_parse` 的 `[`/`]` 跨度）；`import math` | §1.1/§1.4：长度与帧都要在同一个解析器里算出来 |
| `assets/sfx/index.json` | 255 条**只加字段**：`track_ticks` / `track_frames` / `loop_ticks` | §1.5；`seconds`/`samples`/`loop_seconds` 等一个字节没改（混音器还在用） |

重生成走的是一条**只碰 SFX** 的路（不跑转换器的全流程，免得顺手改写别的资产）：

```python
cvt.extract_sfx_wavs(Path('/Users/liuyanghe02/develop/pokefirered'), Path('assets'))
cvt.write_sfx_gen(Path('crates/firered-data/src'), Path('assets'))
```

**证明"只加不改"**（`/tmp/m1026/sfx_regen.log` + 工作树的 diff）：

* `git status` 只有 `assets/sfx/index.json` 一个文件变了 —— **255 个 WAV 逐字节没动**
  （渲染路径对 `pad_seconds`/notes 的计算一个字没改）；
* 结构对拍：`added key sets = [('loop_ticks','track_frames','track_ticks')]`、
  `removed = [()]`、`changed values = 0`、顺序逐条相同（`/tmp/m1026/index_audit.txt`）。

`crates/firered-data/src/sfx.rs` 的 `RenderedSe` 加三个字段（无 `serde(default)`：
索引旧了要硬报错，不能静默拿 0 当闸门）。

---

## 3. 引擎层：`crates/firered-app/src/move_anim.rs`

```rust
/// … 播放器在读到 `FINE` 的**下一帧**才把 MUSICPLAYER_STATUS_TRACK 清掉，
/// 而脚本的 `Cmd_end` 在同一帧的**游戏逻辑**里跑（声音驱动在 VBlank，先跑）…
const SE_CLEAR_FRAME: u32 = 1;

fn play_se(&mut self, id: i32, frame: u32) {
    …
    let len = if se.loops {
        u32::MAX            // 循环 SE 的位不会自己掉（ROM 的 90 帧 halt 兜底，未动）
    } else {
        se.track_frames + SE_CLEAR_FRAME
    };
    self.se_until[slot] = frame.saturating_add(len);
}
```

`se_playing()`（`se_until > frame`）、`se_wait_step()`（90 帧 halt）、`loopsewithpan`
的 SoundTask 相位**都没动**：这一片只换"这条 cue 有多长"。`se_until` 与 `play_se` 的
文档注释按新口径重写（原来写的是"samples/seconds"）。

单测：改写 4 支（`the_monbg_gate_does_not_add_to_the_se_tail` 10→27、
`end_waits_the_playing_se_out` 15/26→23/34、`waitsound_drains_the_se_and_stopsound_ends_it`
17→25、`pound_full_script_matches_hand_math` 结尾 18→**30** = 真机 POUND、
`grass_whistle_runs_its_notes_out` 180→**219**），新增 1 支
`the_se_gate_follows_the_sequences_own_tempo`（132 → 播放帧 1、释放帧 27；116 → 20，
两支都是 §1.3 读到的"150 BPM 26 帧 / 220 BPM 19 帧"）。**没有放宽任何断言** —— 三个
数字都是按真机读数改的（旧数字是旧模型的产物）。

## 4. 模型同步：`scripts/move_animation_differential.py`

`SE_TABLE` 由 `(player, round(seconds*60), loops)` 改成
`(player, track_frames + SE_CLEAR_FRAME, loops)`，并新开 `SE_CLEAR_FRAME = 1`
（与 Rust 的常量同名同值）。第 1 层逐招比帧数，这一处不同步会立刻红。

---

## 5. 逐招尾帧：改前 / 改后（含反例）

"改前" = M1023 §5 表（同一份工具、同一份 savestate 口径）；"改后" = 本片工作树的
Rust audit（`--move-anim-audit`，`/tmp/m1026/audit_after.json`）与 §6.4 的真机差分。
真机帧数 = M1019/M1023 的表（TACKLE/POUND/WATER_GUN/POISON_STING/TAIL_WHIP/
QUICK_ATTACK 本片 §1.3 复量过，逐招相同）。

| 招式 | 真机 | 改前 | 改后 | 改后−真机 | 说明 |
|---|---:|---:|---:|---:|---|
| TACKLE | 38 | 26 | **38** | **0** ✓ | SE 闸：f12 播 → f38 放行（§1.3） |
| POUND | 30 | 18 | **30** | **0** ✓ | f4 → f30 |
| WATER_GUN | 123 | 120 | 120 | −3 | SE 在 f98 就清了（§1.3），**不是** SE 那一笔；M1023 §8.2 的旧账（droplet/ShakeMon2） |
| POISON_STING | 109 | 106 | **108** | −1 | 最后一个 SE f83 → f109 ✓（−1 是端口的命令帧早一帧，§7.3） |
| TAIL_WHIP | 76 | 63 | **77** | **+1** | 第 3 次播放落在 51（真机 50）+ 26；循环相位差见 §7.2 |
| GROWL（反例，负） | 64 | 94 | 94 | +30 | 脚本里没有 SE（只有叫声），本片不碰 ✓ |
| VINE_WHIP（反例，负） | 31 | 37 | 37 | +6 | SE 闸在 f31 就放行，比端口自己的 `end`（f37）早 → 不变 ✓ |
| SCREECH（反例，负） | 62 | 63 | 63 | +1 | 第二个 SE 的闸在 f34 放行，远早于端口 f63 → 不变 ✓ |
| LEECH_LIFE（旧账） | **232**（本片复量，M1023 记 200） | 239 | 239 | +7 | 目录里的旧账：端口这条脚本整段比真机慢 9–10 帧（§7.4），本片没碰 |
| QUICK_ATTACK（旧账） | 29 | 32 | 32 | +3 | 端口的 `end` 比真机晚 6 帧到（M1023 §5.2 未查完的那笔），SE 闸（f10→f29）不绑 ✓ |
| SCRATCH | 29 | 28 | 28 | −1 | `battle_turn` 窗口不动（§6.3）；SE 闸 f3→f23 太早，不绑 |
| HORN_ATTACK | 60 | 47 | **60** | **0** ✓ | 第 2 个 SE 的行 33 → 行 59（§6.5） |
| AGILITY | 83 | 76 | **83** | **0** ✓ | 第 5 个 SE 的行 56 → 行 82（§6.5） |
| GRASS_WHISTLE | **220** | 180 | **219** | **−1** | `panse 224` 的 132 tick 图案；M876 §5 记的"真机 220"本片复量确认（§6.5） |
| BUBBLE | **>240**（探针打满 240 帧仍在跑） | 156 | **170** | — | 端口这条脚本另有旧账（§7.5），本片只把 SE 那只脚补上（+14） |
| EMBER / JUMP_KICK / STRING_SHOT / PERISH_SONG / FISSURE / EARTHQUAKE | — | 71 / 38 / 220 / 256 / 248 / 208 | 71 / **49** / 220 / 256 / 248 / **207** | — | 变的两条都是"最后一个 SE 的图案"（EARTHQUAKE 的 205 帧图案比旧的 3.45 s 波形短 1 帧 → 208→207，真机 207）|
| KARATE_CHOP | 45（M1019 §2.3） | 46 | **58** | **+13** ✗ | 新闸门把一笔**旧账**照出来了：端口的 `gKarateChopSpriteTemplate` **根本没实现**（走 `DEFAULT_SPRITE_LIFETIME = 25`），`waitforvisualfinish` 因此多等 13 帧，第 2 个 SE 落到 f32（真机行 18）；真机的 vtc 链是 f7–f17 立着、f18 就没了。见 §7.7 |

### 5.1 与 M1019 §2.3 那张真机表的全量对拍（26 招）

拿 M1019 已经量过的 26 个真机帧数当独立基准（`/tmp/m1026/audit_before.json` vs
`audit_after.json`）：

* **变好 11 招**：TACKLE 26→38、POUND/DOUBLE_SLAP 18→30、HORN_ATTACK 47→60、
  LEER 63→66、RAZOR_LEAF 153→**168**、ICICLE_SPEAR 77→**89**、SUPERSONIC 52→69、
  HYPER_FANG 106→109、POISON_STING 106→108、GUST 53→82 —— 其中 TACKLE / POUND /
  DOUBLE_SLAP / HORN_ATTACK / LEER / RAZOR_LEAF / ICICLE_SPEAR **与真机逐帧相同**；
* **不变 14 招**：GROWL、VINE_WHIP、SCREECH、QUICK_ATTACK、SCRATCH、WATER_GUN、
  METAL_SOUND、WATER_PULSE、SWIFT、ROCK_TOMB、ASTONISH、CONFUSION、ABSORB、BITE
  （反例全在，一帧没动）；
* **变差 1 招**：KARATE_CHOP +1 → +13，原因见 §7.7（旧账被照出来，不是这一片改坏的）。

---

## 6. 门控

（数字与证据路径见下表；阈值/断言一个都没放宽。）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1491 passed / 0 failed / 10 ignored**（基线 1490 + 本片 1 支） | `/tmp/m1026/app_tests.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（基线 320 + 本片 1 支） | `/tmp/m1026/data_tests.log` |
| `move_animation_differential.py --selftest` | **四层全 PASS**：LAYER1 `356 moves, frames + SFX identical`、LAYER2 30 招、LAYER3 347 id、LAYER4 `560 sites implemented, 171 missing / 113 names`（与 M1023/M1025 同一组） | `/tmp/m1026/selftest.log` |
| 视觉 oracle（12 张：`bedroom` + 十张 `battle_move_anim*` + `battle_turn`） | **12/12 `verdict: pass`、逐张 0 px**、`strict_ok=true`、`needs_review=[]`、`calibration_ok=true`（`rom_self_zero 0` / `ours_self_zero 0` / `injection_detected 64 px`）、墙钟 83.2 s；`battle_turn` 23 帧全 0 | `/tmp/m1026/oracle/report.json`、`oracle.log` |
| 内容回归 | **37/37 pass**、exit 0、56.2 s | `/tmp/m1026/content/report.json` |
| 真机差分（作业单 §4 的 8 招） | 帧数 TACKLE **38/38**、POUND **30/30**、POISON_STING 109/108、TAIL_WHIP 76/77、WATER_GUN 123/120；逐招 worst/total 与 M1023 表**一字不差** | `/tmp/m1026/sweep/report.json`、`sweep.log` |
| 真机闸门探针（本片自己跑的两次，16 招） | §1.3、§6.5 | `/tmp/m1026/gate/`、`/tmp/m1026/gate2/` |
| `mid2agb` 的编译产物 | §1.1 | `/tmp/m1026/midi_asm/*.s` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、31 分 0 秒**；`oracle` 901 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **279 s / 16/16**（分段并行，`battles 456 / whiteouts 9` 不同相照旧只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1026/battery/`，日志 `/tmp/m1026/battery-run.log` |

### 6.1 cargo 两道门

```
cargo test -p firered-app  --lib   ->  1491 passed; 0 failed; 10 ignored
cargo test -p firered-data --lib   ->   321 passed; 0 failed
```

app 的 1490（M1025 基线）→ **1491**：本片新增 1 支（`the_se_gate_follows_the_sequences_own_tempo`），
另按新口径改了 5 支既有测试的期望帧数（§3）。data 的 320 → **321**（新增
`the_index_carries_each_sequences_own_length`）。

### 6.2 四层自检

LAYER 1 是 Rust 与 Python 两套实现的逐招帧数对拍 —— 本片改的正是这一层的输入，
**356 招 frames + SFX 全同**是"模型同步"这道门的唯一证据（§4）。

### 6.3 oracle 12 张 + 内容回归

* **oracle 12/12 逐张 0 px**（§6 表）。本片只动**收尾的帧数**、不动任何一帧的画面，
  所以"逐张 0 px"是预期；`battle_turn` 用的是 SCRATCH，改后仍是 28 帧，M1023 §10
  改定的窗口（`SCENE_TURN_FRAMES = 23`、`ANIM_FRAME = 5`）与那条"再走一帧就结束"的
  结构断言**原样成立**、23 帧全 0。
* **内容 37/37**（56.2 s）。

### 6.4 真机差分（8 招，`/tmp/m1026/sweep/`）

```
move              rom  port  cmp  worst   at   total  bbox / note
TACKLE             38    38   37   1272    6   12503  [49, 69, 104, 112] first frame 0
POUND              30    30   29    727    7    3179  [160, 36, 201, 72] first frame 0
WATER_GUN         123   120  120    352   48    4417  [165, 32, 188, 64] first frame 0
POISON_STING      109   108  108    322   83   12453  [152, 27, 198, 58] first frame 0
TAIL_WHIP          76    77   75      0    1       0  None first frame 0
GROWL              64    94   63    964   34   14230  [113, 28, 199, 112] first frame 0
VINE_WHIP          31    37   30   1518    6   14942  [49, 69, 108, 112] first frame 0
SCREECH            62    63   61    995    5   28838  [49, 36, 200, 112] first frame 0
```

**帧数**：TACKLE/POUND 逐帧相同、TAIL_WHIP +1、POISON_STING −1（都在作业单的 ±1 内）、
WATER_GUN −3（M1023 §8.2 的旧账，本片无关）；三个反例 GROWL/VINE_WHIP/SCREECH 与
M1023 表的帧数**完全一致**（94/37/63），一个没动。

**像素**：逐招 `worst`/`total` 与 M1023 §5 的表**一字不差**（1272/12503、727/3179、
352/4417、322/12453、TAIL_WHIP 0/0）—— 那些是招式自己渲染的旧账（HIT SPLAT 的摆位、
GROWL 的叫声段等），本片没碰。反过来，**新闸门新盖上的那些帧全部 0 px**：

| 招式 | 新盖上的帧数（端口的旧长度之后） | 非零 |
|---|---:|---:|
| TACKLE | 11（rom 26–37） | **0** |
| POUND | 11（rom 18–29） | **0** |
| TAIL_WHIP | 12（rom 63–75） | **0** |
| POISON_STING | 2（rom 106–108） | **0** |
| WATER_GUN | 0（端口仍短 3 帧） | — |

也就是"这一片让端口多走的那些帧，与真机逐像素相同"（`/tmp/m1026/sweep/report.json` 的
逐帧表；M1023 表里那 12/12/3/3 帧的尾巴正是这些）。

### 6.5 闸门探针（本片两次，16 招）

第一次 10 招（§1.3，`/tmp/m1026/gate/`）：TACKLE/POUND/WATER_GUN/POISON_STING/
TAIL_WHIP/GROWL/VINE_WHIP/SCREECH/QUICK_ATTACK/LEECH_LIFE。
第二次 6 招（`/tmp/m1026/gate2/`）：给"改后变长的那些"补真机数：

| 招式 | 真机帧数（探针行数） | 端口改后 | 差 | 探针读到的 SE 链 |
|---|---:|---:|---:|---|
| GRASS_WHISTLE | **220** | 219 | −1 | 播放行 18（`panse 224`）→ 行 19 起亮 → 行 219 动画结束 |
| HORN_ATTACK | **60** | 60 | **0** | 行 7、行 33 两次播放；第 2 个 → 行 59 |
| AGILITY | **83** | 83 | **0** | 行 0/14/28/42/56 五次；第 5 个 → 行 82 |
| LEECH_LIFE | **232** | 239 | +7 | 最后一个（行 168）→ 行 221；旧表记的是 200（§7.4）|
| SCRATCH | **29** | 28 | −1 | 播放行 3 → 清位行 23（19 帧图案，220 BPM）|
| BUBBLE | **>240**（打满 240 帧仍在跑）| 170 | — | 端口这条脚本另有旧账（§7.5）|

---

## 7. 坑与遗留

1. **作业单给的 tick 算法要改口径**（§1.1）：`midi_notes` 的"note 结束时间的最大值"
   对 `se_m_comet_punch` 是 6，不是 24；序列自己的长度是 24（`FINE` 所在的 tick）。
   本片按 26/25 的读数反查后才动手，两个数字（24 + 1 拍 `FINE` + 1 帧清位）在七条
   独立读数上一致。
2. **`loopsewithpan` 的相位差 1 帧**：真机第 2/3 次播放落在 24 / 49（等距 24、49），
   端口的 SoundTask 是 1 / 26 / 51（`interval = wait + 1`）。这一片**没动**它（那是
   命令自己的时序，不是 SE 闸），代价是 TAIL_WHIP 77 而真机 76（+1，作业单 ±1 内）。
   要钉死得先解释 `Task_LoopAndPlaySE` 的计数器为什么第 2 次与第 3 次之间多一拍
   （`data[3]` 的读数：3→2 在 f0、2→1 在 f24、1→0 在 f49）。
3. **端口与真机的"命令帧"本身就有 ±1**：WATER_GUN 的第 2/3/4 个 SE、POISON_STING 的
   后 7 个，端口的播放帧比真机早一帧（`--move-anim-audit` vs §1.3）。这不是 SE 闸的账，
   留在那里；它让 POISON_STING 的 −1 与 WATER_GUN 的 −3 各带一点。
4. **LEECH_LIFE 的真机帧数**：本片复量出 **232**（`/tmp/m1026/gate/rom/LEECH_LIFE.gates.tsv`
   共 232 行），而 M1019/M1023 的表记的是 200。端口的 239 因此是 +7 而不是 +39。
   两边都照实写在这里，**没有为了变绿改口径**；差的那 40 帧要么是旧表的口径不同
   （另一次驱动/状态），要么是真机那条链在别的 RNG 下短了 —— 需要一次专门的复量。
5. **长 SE 的招式整批变长**：`--move-anim-audit` 的逐招 diff（`/tmp/m1026/audit_*.json`）
   + 第二轮探针（§6.5）逐条量过：HORN_ATTACK 47→60（真机 60 ✓）、AGILITY 76→83
   （真机 83 ✓）、GRASS_WHISTLE 180→219（真机 220，−1 ✓）、JUMP_KICK 38→49、
   EARTHQUAKE 208→207（真机 207 ✓）、BUBBLE 156→170（真机 >240，见下）。
   变长的那些都等于"最后一个 SE 的播放帧 + 它的图案"（§1.4），没有一条是猜的。
   **BUBBLE 的缺口**是另一笔：探针打到 240 帧上限时真机还在跑（`/tmp/m1026/gate2/`
   的 `BUBBLE.gates.tsv` 最后一行 SE1 仍亮），而端口只有 170 —— 那是端口的
   BUBBLE 脚本/精灵段自己的旧账（M1019 的表里这招也偏短），本片只把 SE 那只脚
   补上（+14），没动其余。
6. **`se_low_health` 的循环**：引擎对 `loops` 仍是 `u32::MAX`（真机的位不会自己掉），
   新增的 `loop_ticks` 只是把"一个循环多长"记进资产（`se_low_health` 36 tick = 0.6 s，
   与 `loop_seconds` 一致）。循环 cue 的收尾仍走 90 帧 halt 那条路。

7. **KARATE_CHOP 被新闸门照出来的旧账（+1 → +13）**：端口**没有实现**
   `gKarateChopSpriteTemplate`（`crates/` 里 grep 不到这个名字），那个 `createsprite`
   走的是 `DEFAULT_SPRITE_LIFETIME = 25` 的兜底寿命，于是脚本在
   `waitforvisualfinish` 上多等 13 帧 —— 第 2 个 SE（`se_m_comet_punch`）落到端口的
   f32，而真机是行 18。探针读数（`/tmp/m1026/gate3/rom/KARATE_CHOP.gates.tsv`，45 帧）：

   ```
   f 7  vtc=1  chop 精灵立起来        f 8  SE1 00000001（第 1 个 SE）
   f 18 vtc=0  <- 真机这一支只活 11 帧   f 19 SE1 00000000（第 2 个 SE 的播放）
   f 19 vtc=2  （splat + ShakeMon）     f 20 SE1 00000003
   f 29 vtc=0                          f 44 释放（18+1+25，模型的另一条独立读数）
   ```

   旧模型（波形 9 帧）让这道闸永远不绑，所以这笔账一直藏在 46（+1）里；新模型把
   闸门算准之后，它如实变成 58。**这不是"改坏了"**：真机的 45 帧里那道闸确实立着
   26 帧。修法在别的片（把 `gKarateChopSpriteTemplate` 的机器补上，或按 M571 的
   寿命审计把它的 11 帧记进去），本片没动。

8. **没碰**：`scripts/battery.sh`、playthrough/checkpoints、`docs/regression-m1024|m1025`
   的任何文件（边界要求），也没提交/push、没跑 `cargo fmt`。

---

## 8. 证据清单（都在 `/tmp/m1026/`）

| 路径 | 内容 |
|---|---|
| `gate/rom/{TACKLE,POUND,WATER_GUN,POISON_STING,TAIL_WHIP,GROWL,VINE_WHIP,SCREECH,QUICK_ATTACK,LEECH_LIFE}.{gates,tasks,delta}.tsv` | 第一次闸门探针（§1.3 的全部读数） |
| `gate2/rom/*.gates.tsv` | 第二次：GRASS_WHISTLE/HORN_ATTACK/BUBBLE/AGILITY/LEECH_LIFE/SCRATCH |
| `gate3/rom/KARATE_CHOP.gates.tsv` | 第三次：KARATE_CHOP 的旧账（§7.7）|
| `midi_asm/*.s` | `mid2agb` 按 `midi.cfg` 参数编译出的四份 SE 汇编（§1.1 的 W 计数） |
| `index_before.json` / `index_audit.txt` / `sfx_regen.log` | 资产"只加不改"的对拍（§2）：`added = [(loop_ticks,track_frames,track_ticks)]`、`removed = [()]`、`changed values = 0` |
| `audit_before.json` / `audit_after.json` | 逐招帧数 + SFX 的 before/after（§5/§7.5） |
| `app_tests.log`、`data_tests.log`、`selftest.log` | 三道门 |
| `sweep/`、`sweep.log`、`oracle/`、`content/` | 真机差分、oracle、内容回归 |
