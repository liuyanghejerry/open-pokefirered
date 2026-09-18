# M680 — GROWL 场景收敛：锚点在工具里，不在引擎里

M677/M678 之后 GROWL 还差 329 px，一直以为是「真机动画开始前那段前置延迟」。
这轮把旋钮一个个试过（`MOVE_ANIM2_PRESS_OFFSET` 102/103/104/107 → 329/329/
593/558 px），发现**旋钮根本没接上**：真正卡住的是端口侧等待条件里的 label。

## 一、卡住的地方

```python
# scripts/visual_oracle.py（改前）
if anim and anim["label"] == MOVE_ANIM2_LABEL and anim["frame"] >= MOVE_ANIM2_FRAME:
    break
```

GROWL 的脚本是 `call RoarEffect` —— 音波线活着的那十几帧里，端口报的 label 是
**`RoarEffect`**，不是 `Move_GROWL`。于是条件最早也要等子程序 `return` 之后成
立，端口**永远停在它自己的第 21 帧**：把阈值从 20 改成 19/18 抓到的帧逐字节
相同（实测三次，0 px 差）。逐帧轮询本身是 1 帧粒度（实测 14,15,16,…），所以
问题只在 label 这一条。

## 二、改法

条件改成只看动画自己的帧（GROWL 的载荷在子程序里，label 本来就该忽略）：

```python
if anim and anim["frame"] >= MOVE_ANIM2_FRAME:
    break
```

端口因此停在它自己的第 20 帧 —— 与真机侧 `PRESS_OFFSET(102) + 20` 落在同一
个脚本帧上。

## 三、结果

| | 改前 | 改后 |
|---|---|---|
| `battle_move_anim_growl` | 329 px（0.86%，needs_review） | **9 px（0.023%，pass）** |

剩下那 9 px 是血条上的一小簇绿色（x 97..99, y 33..35：真机 (115,255,173) vs
端口 (82,106,90)），与本轮无关，另记。

全量 oracle 41 个场景**全部 pass**（先前唯一一个 needs_review 就是它）。
`firered-app --lib` 1145 通过。

## 四、留给后面的结论

- 「动画里的子程序会改变 label」这件事对其它 `call ...` 型招式同样成立；
  以后写按帧对齐的场景时，锚点不要带 label 条件（或者改用「帧精确相等」）。
- 真机侧的锚点仍是从注释里的常数来的（102 与 107 两个数本身就矛盾）。这轮
  的结果说明 **102 是对的**；要更硬地钉住，可以用探针读 `sBattleAnimScriptPtr`。
