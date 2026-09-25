# M948 — `audio` feature 下那条**永远找不到素材**的测试

日期：2026-09-25。M947 换 BGM 码率时顺带撞见两个既有毛病，本片修掉其中一个（可验证的那个）：

* `crates/firered-app/src/audio.rs:726` 的测试还在找 `music_loops()` 里 `bits == 8` 的那一行，
  而 **M800 的 BFP 编解码之后已经没有 8-bit 行了**（顶档 16-bit、压缩档 6-bit BFP）。
  它在 `audio` feature 后面，默认电池不编译，所以一直没人发现——也就是说这条测试
  **自 M800 起就是红的**，只是没人跑。
* 另一个（`convert.py:7973` 调的 `write_intro_gen` 不存在）没修，登记在 §2。

## 1. 改了什么

把那条测试改成对**编解码的约定**提问，而不是对某个魔数：

* 找 `bits == 6`（BFP 压缩档）而不是 `bits == 8`；
* 断言 `parse_wav` 读到的 `bits` 与索引里那一行的 `bits` 一致（**表头说了它是几位，就按几位解**，
  没有按歌名特判）；
* 文档注释跟着改（M747 的 8-bit 档 → M800 的 BFP 档），测试名从
  `an_eight_bit_music_asset_decodes_as_the_table_reads_it` 改成
  `a_capped_music_asset_decodes_as_the_table_reads_it`。

`decode` 本来就有 `bits == 6` 的 BFP 分支（`audio.rs:471-486`），所以只是**测试的取数条件**过期。

## 2. 验证

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --features audio --lib audio::` | **11 passed / 0 failed**（改前这条必然是 panic：`the capped songs are on the 8-bit rungs`） |
| `cargo check -p firered-app --features audio` | 通过（该 feature 本身能编译） |
| 默认构建 `cargo test -p firered-app --lib` | **1409 passed / 0 failed / 10 ignored**（这条测试不在默认构建里） |
| 电池 21 阶段 | **全部 PASS**，35 分 20 秒（证据 `/tmp/m948/battery/`；本片只动 feature 后面的测试代码，结果与 M947 逐项一致） |

未修、登记在那儿的：

* **`convert.py:7973` 的 `write_intro_gen` 不存在** —— `--gen-src` 走到那一步会崩；
  资产在此之前已经写完，所以不影响任何产物，但那条路是坏的，值得哪天顺手修掉。
* 音频的下一步是复核报告 §4 的根治手段（换编解码 / 流式加载）：M947 已经把 64 MB 总预算的
  余量花完（62.7/64 MB），**再想提别的曲子必须先换编解码**，调上限已经没空间。
