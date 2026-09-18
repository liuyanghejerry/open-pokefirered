# M747 — 被体积上限压到 2 kHz 的那 38 首，把字节花在"深度"上换回 2 倍采样率

音频这一条（M736 之后一直挂在候选里）：曲库 91 首，其中 **38 首**因为每首 1 MB 的
体积上限被采样率阶梯一路压到 2–6 kHz —— 前期最常听到的那几首正好在里面
（`MUS_VIRIDIAN_FOREST` 2 kHz、`MUS_MT_MOON` 2.5 kHz、`MUS_VS_TRAINER` 3 kHz、
`MUS_PEWTER`/`MUS_VS_GYM_LEADER` 4 kHz、`MUS_PALLET`/`MUS_POKE_CENTER` 6 kHz）。

这一轮把它们改成 **8-bit 采样、2 倍采样率**：同样 4 字节/立体声帧 → 8-bit 每帧 2 字节，
于是同样的字节数可以买到 2 倍的采样率。

## 一、规则（`tools/firered-asset-converter/convert.py`）

新增 `plan_bgm_format(loop_seconds, cap)`：

1. 先按 16-bit 阶梯（`BGM_RATE_LADDER`，顶格 8 kHz）挑最高能塞进上限的档；
2. **顶格塞得下** → 16-bit 8 kHz，不动；
3. **得往下退档** → 改走 `BGM_RATE_LADDER_8BIT`（`[13379, 12000, 10000, 8000,
   6000, 5000, 4000]`，顶格就是 ROM 自己混音器的 `SOUND_MODE_FREQ_13379`），
   挑最高能塞下的档，写成 8-bit WAV（无符号字节，`(s16 >> 8) + 128`）。

于是：105 s 的森林曲 2 kHz/16-bit → **4 kHz/8-bit**（同样 840 KB）；43.6 s 的
常磐镇 6 kHz → **12000 Hz**；道馆曲 6 kHz → **13379 Hz**（= ROM 自己的带宽）。

- `bits` 进了 `assets/bgm/index.json`（16-bit 的行不写这个字段，serde 默认 16），
  重跑时的 resume 键也把它算上 —— 2 kHz/16-bit 和 4 kHz/8-bit 的字节数**相同**，
  只看大小会把该重录的跳过。
- 只有那 38 首会重录；另外 53 首（已经站在 16-bit 顶格）字节不变，资产不动。
- 总量 62.0 → 63.1 MB，仍在 `BGM_TOTAL_BYTES_CAP`（64 MB）之内。

## 二、端口侧

只动了读法，没有新格式：

- `firered-data/src/sfx.rs`：`MusicLoop` 多一个 `bits`；
  `Wav::i16_samples` 对 8-bit 走 GBA 自己的无符号字节约定
  （`(b - 128) << 8`，和 cries 一样），16-bit 照旧直读。
- `firered-app/src/audio.rs` 的解码路径**本来就**处理 8-bit（cries 用它），这一轮
  没有改它，只加了一条测试钉住"8-bit 的曲子按表读出来一致"。

## 三、测试

- `sfx::tests::the_rendered_music_is_one_real_loop_each` 扩了两条规则：
  16-bit 只允许出现在 8 kHz 顶格；8-bit 的档必须在 4000..=13379 Hz，且
  `loop_seconds × rate × bytes-per-sample × 2 ≤ cap`（同样的字节预算）。
  另外它现在按 `m.bits` 校验 WAV 头、峰值与"左右不同"（38 首 8-bit 也过）。
- `audio::tests::an_eight_bit_music_asset_decodes_as_the_table_reads_it`
  （`--features audio`）：8-bit 资产解码出的样本数与表一致，16-bit 的照旧。

## 四、电池

app **1204**（`--features audio` 时 1215）/ data **305** / content 23/23 /
playthrough 11/11；审计三件套与 `--calibrate` 4/4 不变。

## 五、没做（下一步候选）

- 4-bit ADPCM 在同样的字节里能拿到 4 倍采样率（8 kHz），但实测 IMA ADPCM 在这份
  素材上的重建信噪比只有 ~14 dB（噪声明显），而 8-bit 直读是 ~48 dB；带宽 vs 噪声
  的取舍这一步选了噪声更小的一侧。要做的话是"每样本 6 bit + 2.67 倍率"这类中间档。
- 更根本的做法是**移植 m4a 的合成器**（ROM 存的是序列、播放时合成，13379 Hz 输出），
  那样既不占体积也不失真，是另一个量级的工作。
- `data/scripts/*.inc` 的共享动作标签（`SHARED_FILES` 之外的）与后期地图的动作清单。
- Elite Four / Champion 的 mugshot。
