# M458 — 修好转解说器的一个真 bug：`call`/`return` 丢了标签名（两条差分电池红了）

摘要页那几轮之后，本轮把**长期没跑的差分电池**（open-pokered 那套 testing 手法）捡起来：
`scripts/move_animation_differential.py --selftest` 与 `scripts/item_animation_differential.py --selftest`。

## move-animation 差分：`SWALLOW` 不一致（已修）

```
LAYER1 cross-check FAIL (2 moves):
   SWALLOW: frames rust=148 python=133
   SWALLOW: sfx rust=[(7,145,-64),(47,225,-64),(99,172,-64)]
                python=[(7,145,-64),(47,225,-64),(84,172,-64)]
```

（Layer-2 decomp 保真与 Layer-3 SFX 白名单一直是 PASS，红的只有这一条。）

**定位**：给 Rust 解释器加临时逐帧 trace（frame / turn / sprites / tasks / sfx / entry / pc）
跑 `SWALLOW`，看到第一次 `call SwallowEffect` 的 `return` 之后，**entry 又回到了
`SwallowEffect` 的 pc 2**，于是它把整个特效**又跑了一遍**（多 5 个蓝球、多 15 帧），
再 `goto SwallowContinue` ✓ 与 15 帧 / SFX 差 15 帧完全吻合。

**根因**：脚本内存是线性的，标签跑出自身结尾时会**落到内存里下一个标签**。解释器用
`entry_name` 去查下一个标签，但 `call` 只把 `(entry 切片, 返回 pc)` 压栈、`return` 只恢复
`entry`/`pc`——**`entry_name` 没跟着回来**。SWALLOW 的 `Move_SWALLOW` 最后两条
`jumpifmoveturn` 之后就是 `SwallowContinue`（内存序：Move_SWALLOW → SwallowContinue →
SwallowEffect → …），可当时 `entry_name` 还是 `SwallowEffect`，于是"下一个标签"查成了
`SwallowGood` → 又 `call SwallowEffect`。

**修法**：调用栈改成存**标签名**（`Vec<(String, usize)>`），`return` 时按名字查回 `entry`
并同步 `entry_name`；加了回归测试 `call_fallthrough_uses_the_callers_label`（构造一个
`call` 后跑出自身结尾的脚本，断言落到调用者的下一个标签而不是被调者的下一个）。
`SWALLOW` 148 → **133** ✓ 与 Python 参考一致。

修后：

```
LAYER1 cross-check PASS: 356 moves, frames + SFX identical
LAYER2 decomp fidelity PASS: 30 sampled moves match the .s source
LAYER3 SFX sanity PASS: all song ids defined (347 ids in songs.h)
ALL PASS
```

**影响面**：这个 bug 只在"被调标签跑出自身结尾 + 之后有 `jumpifmoveturn`/分支"的脚本上
显形，356 招里只有 SWALLOW ✓（其它招的帧数本来就一致）。对游玩的影响是 SWALLOW 的
动画多播一遍蓝球特效。

## item-animation 差分：**仍红**（下一轮）

`item_animation_differential.py --selftest` 报 6 条 SFX 全缺（`SE_BALL_THROW`、
`SE_BALL_OPEN`、`SE_BALL_TRADE`、`SE_BALL_BOUNCE_1`、`SE_BALL`、`MUS_CAUGHT`）。查下来
不是 SFX 表的问题：`firered-app --ball-flow DIR` 现在**只写出 1 帧**（`meta.json` 的
`choreo`/`sfx` 都空），即那条"遇敌 → 菜单 → 背包 → 投球"的驱动**在现在的启动流程下已经
不再进战斗**（`game.battle` 一直是 None）。这是驱动过期，不是渲染回归——留给下一轮，
先记档（本轮不动 `main.rs`，避免半成品）。

## 电池

`cargo test` **725 全绿**（app 561 + data 164，另 4 ignored；新增那一条回归测试）、
十五个 oracle 场景全部 pass、校准 3/3、内容回归 11/11、playthrough m01–m05 未受影响。
