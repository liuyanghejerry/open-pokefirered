# M922 — 用户 `cargo run` 撞到的 panic：NidoranF 现身后那一半调色板的系数下溢

日期：2026-09-24。用户在运行的端口里撞到：

```
thread 'main' panicked at crates/firered-app/src/game.rs:6208:20:
attempt to subtract with overflow
```

这一片把它定位、修掉，并把**让它溜过去的那段覆盖缺口**补上（场景窗口正好停在出事前一帧）。

## 1. 根因

`Nidoran::mon_tint`（game.rs，精灵那一半调色板的混色系数）：

```rust
if self.frame >= f && (self.frame - f) % 2 == 0 {
    (true, (16 - (self.frame - f)).min(16) as u8)     // ← 旧写法
```

`f` = `MON_FADE_START` = 55：`Task_FadeMon_ToNormal` 把系数从 16 一路减到 0 就**停在 0**
（那条任务到 0 就结束），所以第 55+16 = **71** 帧之后系数应当恒为 0。可旧写法先把
`frame - 55` 从 16 里减，帧号一过 71 就是一次 u32 下溢：

* debug / `overflow-checks`（`cargo run` 就是这条）→ **panic**，正是用户那条；
* release → 绕成 `u32::MAX`，`as u8` 截成 **255** 的系数 —— 不崩，但那张精灵的调色板
  从第 72 帧起一直是错的（每帧 688 px 的可见差，见 §3）。

而精灵**不会**在 71 帧后消失：它一直留在场上，直到玩家翻到「I study POKéMON」那页
（`Task_OakSpeech_ReturnNidoranFToPokeBall`）才回收 —— 期间 `draw_nidoran` 每帧都调
`mon_tint`，越界是必然的，不是偶发。

修法：饱和减（`16u32.saturating_sub(self.frame - f)`）。语义上系数到 0 停住，
偶数帧那半给 `(true, 0)`、奇数帧那半给 `(false, fade().1)`（那时整屏那条淡也早走完），
两边都是"不混"，与原作一致。

## 2. 为什么以前的测试/场景没照到

* **单测** `the_nidoran_release_walks_the_roms_chain` 走满 `SCENE_CHAIN_FRAMES = 72` 帧
  —— 帧号 0..71，恰好**停在出事前一帧**；
* **oracle** 的 `intro_nidoran` 场景窗口也是 `SCENE_INTRO_NIDORAN_FRAMES = 72`，
  同样到 71 为止；
* **playthrough** 跑的是 release，绕过去了（不 panic，但画面错），而它不看像素。

## 3. 覆盖缺口补上：`intro_nidoran` 窗口 72 → 120

`SCENE_INTRO_NIDORAN_FRAMES = 120`（两侧驱动都用这一个常量：ROM 侧一帧一 `shot`、
端口侧一帧一 `capture_frame`），场景仍在 `SEQUENCE_EXACT_SCENES` 里 → 每一帧都要 0 px。

两条证据（都用 `--scenes bedroom,intro_nidoran` 实跑）：

| 树 | intro_nidoran |
|---|---|
| 修好后（饱和减） | **0 px**（120 帧全过） |
| 临时还原旧写法（release 下绕） | 第 73..119 帧的**偶数帧各 688 px**，断言原文：`frames must be 0 px, got f73=688px, f75=688px, …` |

也就是说：这段新覆盖**本来就能照出**这个 bug；旧窗口把它挡住了。

## 4. 顺手扫了同类写法

`frame - 常量` 这类减法在开场那几条链里还有三处，逐个看过都在窗口内或已设了门：

* `Flip::eva`（`2 * (frame - PRINT + 1)`）：`Flip` 在 `frame >= IN_END`（26）时被丢，
  画的时候取不到 → 上界 25，安全；
* `text_cursor_y2`：`if frames < 17 { return 0 }` 已经挡住负数侧；
* 交换那台的 `frame - TRADE_PARTNER_AT`：同样有 `frame >=` 的门，且 `.min(12)`。

## 5. 顺手清掉的环境债（不是代码问题，但会伪造"红电池"）

第一次跑这一片的电池时 oracle 阶段崩在：

```
ConnectionRefusedError: [Errno 61] Connection refused   (frlg.py → DebugClient._connect)
```

不是 Scene 的问题：机器上**积了 37 个陈旧的 `firered-app --debug-port`** 进程（最早的是
三天前的，来自 `/tmp/m893-*`、`/tmp/pswap2`、`/var/folders/**/frlg-run-*` 这些早就结束的
临时目录），端口与资源被它们占着，新起的服务器连不上。全部 `kill` 掉之后重跑，oracle
一次通过。

> 记一笔：这类残留会让"电池红"看起来像回归。要么在电池前清一遍，要么以后给驱动加
> "起来前先看端口/进程"。这一次的处置是直接清干净（那些进程对应的临时目录都已不存在
> 于当前工作流里）。

## 6. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1391 passed / 0 failed / 10 ignored**（1390 → +1 条：`the_nidoran_tint_saturates_past_the_white_flash`） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；`intro_nidoran` **120 帧全 0 px** |
| playthrough | **13/13 里程碑**，1126s |
| 电池 21 阶段 | **全部 PASS**，40 分 34 秒（证据 `/tmp/m922/battery/`） |

> 用户报告的那条 panic 在这棵树里已经消失：`cargo run`（debug / `overflow-checks`）走
> 到第 72 帧不再下溢，而 release 下那 688 px/帧 的错色也被 `intro_nidoran` 的新窗口钉住。
