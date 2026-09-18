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

## M697 的诊断在一次实测里就有回报（同一轮内）

把 M696 的功能照抄回来（记作 M698）再跑一次 playthrough，m09 仍然断，但这次的
报错把关键信息带出来了：

```
no path (3, 3) -> (45, 5) (start 'w', goal 'g', blocked 0, size 49x40) — at MtMoon_B1F (3,3)
```

- `size 49x40` = MtMoon_B1F 的真实尺寸（`assets/maps/MtMoon_B1F/meta.json`），
  所以**不是**快照拿错地图；
- `blocked 0` = NPC 与 learned_blocks 都不是原因（三级放宽都跑过了）；
- `start 'w'`、`goal 'g'`：起点是**传送格**（`NAV_BLOCKED = set("#lwa~")` 里的
  `w`，`scripts/frlg.py:22`），终点是普通格。BFS 把传送格当墙，是**对**的
  （踩上去会被传走），所以这条 no-path 指向的是：**B1F 里从入口 (3,3) 到
  东出口 (45,5) 的走法，在这个状态下必须经过一格传送格**（MtMoon 的洞里本来就
  是上下层来回 = 走楼梯传送格）。

也就是说：这里卡的既不是端口的地图数据，也不是 M696 的功能，而是 **harness 的
m09 路线假设**——它按 hop 走（1F→B1F→B2F 取化石→回 B1F→Route 4），但 B1F 内部
那一段 nav 的起点/终点组合要求 BFS 穿过传送格。

下一步（下一轮）：先把这一格真实是哪种传送（楼梯 `w` 还是单向 `a`）在端口里查
出来，再决定是修 harness 的路线（让它按 hop 继续走楼梯）还是修 `NAV_BLOCKED`
（比如把 `a` 单向箭头格按方向放行）。M696/M698 的功能代码仍按
`docs/regression-m696/notes.md` 待落地。
