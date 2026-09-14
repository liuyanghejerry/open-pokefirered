# M483 — MOVE DELETER 的两条 msgbox + 翻页 26px 的定位分析

两件事：把 M473 记档的 MOVE DELETER 缺框补上；把 oracle 里最后一个像素缺口
（`summary_flip` 26px）定位到具体像素。

## 1. MOVE DELETER 的两条 msgbox

原作脚本（`FuchsiaCity_House3_EventScript_MoveDeleter`）是三段消息夹着两次选择：

```
msgbox Text_WouldYouLikeToForgetMove, MSGBOX_YESNO      ← 已有
→ ChooseMonForMoveDeleter:
  msgbox Text_WhichMonShouldForgetMove                  ← 本轮补
  special ChoosePartyMon                                ← 已有（M479 的 PartyPick）
→ msgbox Text_WhichMoveShouldBeForgotten                ← 本轮补
  special SelectMoveDeleterMove                         ← 已有（摘要页 PSS_MODE_FORGET_MOVE）
```

补法沿用 M479 的 `pending_party_pick`（关框后开队伍页），并新增 `pending_deleter_move`
（"Which move should be forgotten?" 关框后开摘要页）。两条拒绝分支（蛋 / 只剩一招）
按脚本 `release` 直接结束、**不**回到队伍那一步（这点和 MOVE MANIAC 不同）。

测试跟着改成"按 A 直到队伍页/摘要页出现"，两条用例仍全绿（含"从摘要页 B 退回队伍那一步"）。

## 2. `summary_flip` 的 26px 定位

oracle 的 `summary_flip` 现在是十六个场景里唯一的非零项：**worst frame 9 = 26px**，
另 frames 10/11/29/30/31 各 1–2px（frames 10/11 的绝大部分落在 `SCENE_EXCLUDE` 的
EXP 条带 (150,126,240,138) 里）。逐帧表：

| 帧 | 0-8 | 9 | 10 | 11 | 12-28 | 29 | 30 | 31 | 32-39 |
|---|---|---|---|---|---|---|---|---|---|
| 差异像素 | 0 | **26** | 1 | 1 | 0 | 2 | 16 | 16 | 0 |

（30/31 的 16px 也都在 EXP 条那条被排除的带里：`(239,18..29)` 与 `(179,18..29)` =
EXP 条左端描边。）

把 ROM 与我们的第 9 帧按 oracle 的 5-bit 量化逐像素比，26 个差异都在
**x 176..183、y 32..37** 这一小片（ROM 与我们的颜色对照）：

```
                        176 177 178 179 180 181 182 183
rom  y=32  灰灰灰灰灰 | 纸纸纸    ours y=32  灰灰灰灰灰灰灰灰 | 纸纸
rom  y=33  灰纸纸灰灰 | 纸          ours y=33  灰纸纸灰灰灰灰纸
rom  y>=34 灰纸纸灰灰 | 纸          ours y>=34 灰纸纸灰灰（+若干灰点）
```

（"灰" = (96,104,120) 的标签底板色，"纸" = (248,232,208) 的纸面。）

读法是：这一帧是翻页的**第一帧内容**（本端口 `flip_phase` 的 `NewHead`，即 ROM 的
第 9 帧 = 我们计数 9）：ROM 在这一格里把**来页（SKILLS）标签底板的右端**裁在 x=180，
我们多画了 2–3px（181..183）；而 179/180 这两列 ROM 是灰、我们是别的色，即我们的
底板边缘整体比 ROM 宽 2px。

已排除的可能：

- **不是平移相位差**：第 10–13 帧（滑动 60/120/180/240）逐像素全 0，纸面边缘位置
  逐帧实测与 ROM 完全一致（第 8 帧都在 x=121..122、第 9 帧都在 x=181..182）；
- **不是调色板**：两边同色集合一致；
- **不是整页 tilemap**：settled 的 INFO/SKILLS 页场景都是 0px。

结论：这是**来页标签底板在翻页第一帧的边界**上差 2–3px（底板右端的圆角/描边在
滑入前的那一帧，ROM 少露 2px），不是系统性的偏移，也不影响其余 39 帧。
留档待做：要修得先弄到"翻页第一帧 ROM 的窗口/BG 分层到底谁盖谁"的证据
（这一帧 ROM 同时清了 BG0/BG1/BG2 的若干区域，见 `Task_PokeSum_FlipPages` 的
case 1）。

## 电池

- `cargo test` **750 全绿**（app 579 + data 171；两条 MOVE DELETER 用例按新流程改写）。
- visual oracle **十六场景全部 pass**（`summary_flip` 仍是 26px/0.0677%，未变差）、校准 3/3；
  内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 翻页第一帧那 2–3px 的底板边界（上面那份定位）。
- [ ] `learn_move.c` 的专用整屏界面（M482 的缺口）。
- [ ] 商店 / PC 道具柜的图标与说明（M481 的缺口）。
