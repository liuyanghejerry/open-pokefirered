# M697 — harness 的寻路：地图说「过不去」时先等一下再重算

M696（野生战失败的三页）回退的直接原因是 playthrough 的 m09：
`no path (3, 3) -> (45, 5) — at MtMoon_B1F (3,3)`，而且是在**放宽过 NPC 位置、
清空过 learned_blocks** 之后仍然没有路 —— 也就是说 *地图快照本身*说这条走廊
不通。地图数据没有变，所以最可能的是：进洞的 warp 刚落地、对象/脚本还在动，
`debug_map_snapshot` 那一刻的格子还没稳定。

这一轮给 `Game.nav_to` 的 BFS 失败阶梯补了最后一档：

```
 1) 忽略 NPC 位置（它们会走）
 2) 清掉 learned_blocks（自己学到的"这格走不过去"可能是误判）
 3) **原地等 20 帧再读一次快照**（最多两次）   <- 新增（M697）
 4) 都试过才 raise
```

第 3 档等过之后重算；`settle` 在每次成功找到路时清零，所以它只在**真的**卡住
时消耗。

顺手把 `no path` 的报错做得更响：现在带上起点/终点格子的字符、blocked 的数量
和网格尺寸，下一步再看这类失败时不必猜是"墙"还是"NPC"：

```
no path (3, 3) -> (45, 5) (start 'g', goal '_', blocked 12, size 48x43)
```

## 验证

playthrough 在本轮树上照常通过：**11/11**（553 战、10 次白屏、491.3 s）。
（本轮没有功能改动，所以 oracle / content / 单测与上一版一致；单测在改动前后都
是 1158 通过。）

## 下一步

M696 的功能（野生战失败的三页：白屏台词 + 扣钱页 + "…whited out!"，以及把白屏
扣钱公式抽成 `firered_data::battle::whiteout_money_loss` 供战斗与地面共用）代码
方案与测试都记在 `docs/regression-m696/notes.md` 里，可以照抄回来；先在本轮这版
harness 上跑一次 playthrough，确认 m09 不再断。
