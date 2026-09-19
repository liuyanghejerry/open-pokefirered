# M795 — 圣安奴号舱室道具：一次没跑通的用例，留下的是一条 harness 线索

目标：给前期内容补覆盖——圣安奴号的舱室与四颗道具球（m13 那条腿只沿走廊走过，
舱室的门、房里的 NPC、1F Room 2 的 TM31、2F Room 4 的 X_ATTACK、厨房的 GREAT_BALL
都没有真实按键的场景）。

第一次没做成（`face(up) failed: down`）；**同一轮里定位并修掉了**：拿球场景在最后一个
盒子之后还要走一次 `waitfanfare`（是 delay）才 `releaseall` 交还场地，调用方紧接着拿
第二颗球时按在锁定帧上、`face` 被丢掉。给 `take_itemball` 补上收尾 settle（等
`mode == "overworld"` 且不 locked、无 script）之后用例就绿了（2.5 s，连拿三颗）。

## 一、查到的原作事实（下次直接用）

| 事实 | 出处 |
|---|---|
| 1F 走廊的门格 (5/8/11/14/17/20/23, 10) 分别进 Room1..7；2F 的 (6/10/14/18, 10) 进 Room1..4 | `SSAnne_1F_Corridor/2F_Corridor` 的 `events.json` warps |
| TM31 在 1F Room 2 的 **(5,7)**（房间 6x8，最底行，只能从上面 (5,6) 朝下拿） | `SSAnne_1F_Room2/events.json` 物件 + `flag FLAG_HIDE_SSANNE_1F_ROOM2_TM31` |
| X_ATTACK 在 2F Room 4 的 (2,4)（下面 (2,5) 可站）；GREAT_BALL 在厨房 (1,10) | 同上两个地图 |
| Room 2 里 WOMAN_2 在 (2,6)，从 (2,7) 朝上对话会说 "We are cruising around the world, my children and I." | 实跑（调试协议） |

## 二、端口侧的改动

- **`take_itemball` 加了 `approach="up" | "down"`**（默认 `up`，行为不变）：`down`
  是给「球在房间最底行、下面没有可站格」的情形用的（船的 TM31 就是），实现在
  站立格上取 `y - 1`、朝向反过来。既有用例（Veridian 的 POTION 球等）走默认值，
  30/30 不变。

## 三、没跑通的地方（留给下一次）

`ss-anne-cabin-items`（三颗球连拿）先挂在**第二次拿球**的 `face(up) failed: down`：

- 单步探针里，三处站立格分别 `face("up"/"down")` 都正常（(5,6) 朝下拿 TM31 ✓、
  (2,5) 朝上 ✓、(1,11) 朝上 ✓），门也走得通（(8,11) 朝上进 Room 2 ✓、(2,2) 朝上
  出回走廊 ✓，NPC 对话 ✓）；
- 连拿两颗球时第一颗（TM31）能拿到，第二颗的 warp + face 卡住 ⇒ 拿球场景的
  `waitfanfare`（delay）尾巴还没 `releaseall`，`face` 连按八次全落在锁定帧上；
- 修法：`take_itemball` 在最后一个盒子之后加 120 轮 settle（`mode == "overworld"`
  且 not locked 且无 script 才退出），用例随即 **pass**（2.5 s）。

用例保留（`ss-anne-cabin-items`，内容回归 **31/31**），`approach` 这个 harness 改动
一并留着。

## 四、电池

内容回归 **31/31**（新增舱室道具用例）；其余未动（app 1224 / data 306 /
通流程 13/13 / 审计不变）。
