# M917 — 送出时钟的 **6 帧压缩落地**：先把两条双打测试的脆弱点去掉

日期：2026-09-24。M916 那条 +6 的改动做完了却红了两条双打单测（正是 M916 笔记记下的
两个怀疑点），这一片先把测试的脆弱点修掉，再把 +6 落下来。

## 1. 两条测试的根因（终于查清）

* `tests325`（选中敌人闪烁）：它的比较帧 `lit` 是在"等材质化走完"的循环之后直接取的，
  `target_t` 落在哪个相位取决于送出的时钟 —— 一移 6 帧，`lit` 就掉进"闪烁灭"的那 8 帧里，
  `sprite_diff` 自然是 **0 px**（那个 diff 只数原画颜色，灭掉时两个帧都空）。
  **修法**：取 `lit` 前显式等到 `target_t % 16 == 0`（亮相位），再去等灭相位取 `dark`
  —— 这正是测试注释里"starting visible"的本意。
* `tests535`（四个立绘站位）：阈值写死 `t >= 126`，而注释自己写着这个点的来历是
  「玩家右侧那只的释放等 `RELEASE2_DELAY = 25`，再走材质化」。
  **修法**：改成跟着共享常量走 ——
  `SEND_OUT_MATERIALIZE + SEND_OUT_MATERIALIZE_LEN + RELEASE2_DELAY`（= 132），
  以后时钟平移自动跟随。顺带把断言消息带上 `sendout` 的读数，下次红了能直接看。

（M916 那次我把 8 处 `for _ in 0..45` 的沉降循环也一起 +6，那是**多余且有害**的尝试：
`tests325` 的根因是相位而不是帧数，动那些循环只会把别的测试一起搅乱。）

## 2. +6 落地

`battle.rs` 玩家侧整条 +6（相对间距全不变）：

```
SEND_OUT_BALL_START 21→27   SEND_OUT_BALL_END 64→70
SEND_OUT_RELEASE    67→73   SEND_OUT_FLASH    81→87
SEND_OUT_BOX_IN     84→90   SEND_OUT_MATERIALIZE 91→97
SEND_OUT_DARK_START 117→123 SEND_OUT_LEN      147→153
```

`visual_oracle.py` 的驱动改成「走一次时钟、按需取窗」：`clock = [-66]`
（t=0 在 tap 后 66 帧 —— 这是**量出来的**：M916 那版按 78 算，结果 `battle_sendout`
抓到的是暗场第一步，整屏暗 15%，报了 99.57% 的假红；回到 66 后
`battle_sendout` 在 `t=116` 与真机 0 px）。`battle_throw` 场景的驱动也一并带着，
但**不登记**（见 §4）。

## 3. 量到的效果（`battle_throw` 窗口，未登记、离线比对）

| 帧段 | M916 前 | M917 落地后 |
|---|---|---|
| f00..f03 | ~1500 px（教练立绘区域） | 1300–1546 px |
| f04..f12 | — | 1231 → 299 px |
| f18..f42 | 55–238 px | 60–230 px（球本身 ±2–4 px） |

即：+6 把整条送出时钟与真机对齐（`battle_sendout` 0 px 是硬证据），剩下的三块小的
还没收（§4）。

## 4. 还差什么（`battle_throw` 才能登记为门控）

1. **f00..f12 的那条宽带**（x0..213、y52..112，~1400 px 起、逐帧衰减）：与教练立绘
   同区，但横跨到对手血条那侧；怀疑是立绘的**抛球姿势帧**（原作在抛球那一格
   `StartSpriteAnim(sprite, 1)`，端口的 `red_back_pic.bin` 只有 1 帧）＋ 立绘走位的
   起点相位。
2. **球自己的 ±2–4 px**（M913 §4 那条弧线尾部的尾巴）。
3. 场景的登记：现在 `SCENE_THROW_FIRST/SCENE_THROW_FRAMES`、
   `rom_battle_throw_scene_lines`、`capture_throw` 与派发都**留在树里当脚手架**，
   但不在 `SCENES`/`SEQUENCE_*` 里 —— 要量它得临时加进 `SCENES`（M917 就是这么量的）。
   三块收完再登记，那时应当直接绿。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | 1389 passed / 0 failed / 10 ignored |
| 受影响场景（bedroom/battle_intro/battle_sendout/double_battle） | 全 0 px |
| oracle 全 70 场景（严格模式） | 全 pass |
| `playthrough_frlg.py` | 13/13（**592 战 / 5 白屏，1246.6s**） |
| 电池（21 阶段，`/tmp/m917/battery/`） | **全部 PASS**（42 分 58 秒） |

> playthrough 的形状变了（基线是 467 战 / 6 白屏 / ~838s）：它的驱动是**按帧**按压的，
> 游戏内时间线整体平移 6 帧之后，同样的按压落在不同的帧上，于是走位、遇敌与战斗数都变了
> —— 13 个里程碑仍然全过，报告里的战斗数/白屏数本来就不是门控项。**这个新数字即新的基线**，
> 后续对比用它。
