# M947 — 把总预算的余量花在**玩家最早听到的那几首**上（早期曲目回到 13379 Hz）

日期：2026-09-25。M942 那份复核把音频留成"仍然成立"的一条：单曲 1 MB 的编码上限把长曲压到
低采样率，`mus_viridian_forest` 只有 6000 Hz。这一片把 64 MB 总预算里剩下的余量
（61.4 → 64 MB）按**遇见的先后**重新分配，早期曲目拿回 GBA 自己的混音率 13379 Hz。

## 1. 先弄清"超预算会怎样"

`convert.py` 的 `extract_bgm_wavs`（`:7481-7485`）在写盘前就 `raise ValueError` ——
**拒绝**，既不跳过也不降级别的曲子；索引每首写完就落盘，所以一次超预算的运行只会让
已服务的曲子保持新值、越界那首不动。也就是说"某首偷偷从别的曲子身上拿字节"这件事不会发生，
唯一的杠杆就是**每首自己的上限**。

## 2. 改了什么（`tools/firered-asset-converter/convert.py`）

`BGM_SONG_CAP_OVERRIDES` 增加三条，并按"玩家遇见的顺序"写在注释里
（`mus_pallet` → `mus_route1` → `mus_viridian_forest` → `mus_pewter`，够了就停；四首都够，
净增 1.3 MB）：

| 曲子 | 上限 | 为什么 |
|---|---|---|
| `mus_pallet` | 不需要（默认 1 MB 已到 13379 Hz） | 本来就满档 |
| `mus_route1` | 600 KB | 故意**低于**它 8 kHz/16-bit 那版的 794 KB —— 在这个上限下规划器会把同一笔预算花在 13379 Hz 的 BFP 档上（540 KB：**更小且更宽**） |
| `mus_viridian_forest` | 2.5 MB | 105 秒的长曲，要越过 1 MB 才够顶档 |
| `mus_pewter` | 1.5 MB | 同上 |

两处顺带修正：`plan_bgm_format` 只要 16-bit/8000 装得下就返回它，
所以上限必须**卡在它下面**才能逼出 13379 Hz 的 BFP 档；`rate_capped` 的定义是
`rate != 8000`，所以四首都会标 `true`（它们其实已经在顶档）。`extract_bgm_wavs` 的
docstring 也过期了（还写着"只给 credits 用、Viridian 会掉到 2.5 kHz"），一并改掉。

## 3. 复量的结果（`assets/bgm/index.json`，`total_bytes` 61,384,552 → 62,723,576，上限 67,108,864）

| 曲子 | 改前 | 改后 | 自己的上限 |
|---|---|---|---|
| mus_pallet | 13379 Hz / 948,758 B | 不变（已满档） | 1,048,576 |
| mus_route1 | 8000 Hz/16-bit / 794,528 B | **13379 Hz/6-bit BFP / 539,830 B** | 614,400 |
| mus_viridian_forest | 6000 Hz / 1,023,794 B | **13379 Hz/6-bit BFP / 2,282,844 B** | 2,621,440 |
| mus_pewter | 10000 Hz / 990,540 B | **13379 Hz/6-bit BFP / 1,325,212 B** | 1,572,864 |

校验：四首的 `rate` 全部上升（pallet 本来就顶档）、每首都在自己的上限内、
`total_bytes ≤ total_bytes_cap`、`skipped` 仍为空、只有三行变化、**没有任何一首的码率或体积下降**；
WAV 头重解析（2ch / 13379 / 6-bit、载荷是 13 字节块的整数倍、与索引的 `frames` 一致），
BFP 解码正常，SNR 32.9–33.7 dB —— 与该编解码器文档标称的 32–34 dB 一致。

重生成用的是 `convert.py` 的正常入口（它没有 BGM-only 开关，`extract_bgm_wavs` 在 425 张地图
之后被调用），跑在一份 `assets/` 的写时复制克隆上，只把 BGM 那几个产物拷回仓库 ——
其余 88 首经 SHA-256 校验**逐字节未变**。

## 4. 顺手修掉的一条红测试

`crates/firered-data/src/sfx.rs` 的 `the_rendered_music_is_one_real_loop_each` 把上限
**写死**成 `if m.label == "mus_credits" { 8 MB } else { 1_100_000 }`，于是
Viridian 的 2.28 MB 立刻把它顶红。改成从索引里**查**（新增
`music_song_cap(label)`：读 `song_bytes_cap` + `song_cap_overrides`），
这样以后再做预算重分配就不必动测试 —— 测试问的是"有没有超编解码自己的上限"，而不是某一个魔数。

## 5. 还剩下的

* 报告 §4 那条"压缩存储 + 流式解码、保留前奏／循环段"仍是根治手段：现在四首已经吃掉了
  余量（62.7/64 MB），**再想提别的曲子就必须先换编解码或流式加载**，单纯调上限已经没空间。
* 两条与本片无关的既有毛病（复现过、未修）：`convert.py:7973` 调的 `write_intro_gen`
  不存在（`--gen-src` 走到那里会崩，产物在此之前已写完，所以不影响本片）；
  `crates/firered-app/src/audio.rs:726` 还在找 `bits == 8` 那一行，而 M800 之后没有 8-bit 行了
  （它在 `audio` feature 后面，默认电池不编译）。

## 6. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `cargo test -p firered-app --lib` | **1409 passed / 0 failed / 10 ignored** |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2） |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，866.2s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，35 分 54 秒（证据 `/tmp/m947/battery/`） |
