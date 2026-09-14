# M459 — 修 `--ball-flow` 捕获驱动 + 投球在血条框之上：item 差分转绿

M458 把 `move_animation_differential.py --selftest` 修绿，同时记档了
`item_animation_differential.py --selftest` 仍红（`--ball-flow` 只写 1 帧）。本轮把它修绿。

## 症状与定位

`firered-app --ball-flow DIR` 只写 1 帧（`meta.json` 的 `choreo`/`sfx` 都空）：
驱动是"遇敌 → 40 帧 → A（进菜单）→ Down/A（背包）→ A（投球）"，加临时探针看到
**battle 起来了，但 phase 一直停在 `intro`**——战斗开场的球条/血条框滑入现在要几百帧
（M408–M419 那条线做长的），40 帧远不够，后面那记 A 落在开场里、什么都没发生。

## 修法

驱动改成"等到真的能动"：

1. 设 `pending_encounter` 后**空转到 battle 出现**（遇敌闪烁 33 帧）；
2. 再空转到 `debug_phase() == "menu"`，若还不成则**逐次 A**（每次 10 帧）直到菜单起来
   ——与 visual oracle 驱动战斗的做法一致；
3. 然后 Down → A（背包）→ A（投球）。

修后捕获 **462 帧**、`choreo` 10 段、`sfx` 9 条 ✓ 与解包的 SFX 表一致。

## 第二个问题：投球被血条框挡住（差分自己抓到的）

SFX 全对之后位置审计仍报 2 帧失败（frame 11/12 找不到球）。逐帧看：那两帧球正好飞到
**敌方血条框**的位置——我们的绘制顺序把球画在血条框**之前**，于是被盖住。ROM 里投出的球
是 OBJ、飞在血条框**之上** ✓ 把投球（`SpriteCB_ThrowBall_*`）的绘制挪到两个血条框之后。

修后：`passed 467 failed 0 verdict PASS` ✓（球的位置逐帧对齐 choreography 的弧线 + 抖动）。

## 两条差分电池现状

- `move_animation_differential.py --selftest`：**ALL PASS**（356 招帧数 + SFX 一致，M458 修）；
- `item_animation_differential.py --selftest`：**PASS**（467/467；本轮修）。

## 电池

`cargo test` 725 全绿（app 561 + data 164，另 4 ignored）；十五个 oracle 场景全部 pass、
校准 3/3、内容回归 11/11、playthrough m01–m05 未受影响（投球绘制顺序只在"抛出中"的帧上
可见，场景抓拍都在落球之后）。

## 未做

- item 差分的 `--reference DIR`（ROM 侧逐帧参考序列）仍缺：解包那条 mGBA 状态配方没接，
  画的是"自洽"（渲染 vs choreography 数学 + SFX 表），不是"对 ROM 逐像素"；
- 摘要页翻页动画与选招/遗忘模式（M455/M456 记档的余量）。
