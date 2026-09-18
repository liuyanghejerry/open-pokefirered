# M699 — harness：MtMoon 的两半要走楼梯；招式表读战斗自己的招式数

M698（把 M696 的功能抄回来）实测暴露了两处 **harness** 的问题，这一轮都修了
（功能代码仍按纪律回退，见 docs/regression-m696）。

## 一、MtMoon_B1F 的两半要靠 B2F 的楼梯连通

M697 的 `no path (…)(start 'w', goal 'g', blocked 0, size 49x40)` 定位到了：
从 B1F 入口 (3,3)（西半）到东出口 (45,5) **根本没有直达路** —— 用端口的
`map_snapshot` 跑同一套 BFS，可达格只有 127 个，前沿被 `#` 和 (22,18) 的 `w`
挡住，而 (22,18) 正是下 B2F 的楼梯。也就是说：**两半是隔着 B2F 的**，harness
原来用 `not has_fossil()` 决定要不要走楼梯 —— 一旦"化石已在包里、人却在西半"
（白屏后从 1F 再进来），那一跳被跳过，接着直接 nav 去东出口 → 必然 no path。

改成按**地形**判断：

```python
def east_half():
    """B1F 的东出口从脚下能不能走到（BFS 试一次）。两半是隔 B2F 的，
    走不到就意味着该走楼梯 —— 与化石在不在包里无关。"""
```

## 二、招式表要读**战斗自己**的招式数

修完上面那条，m09 又断在 `the move list never reached slot 2`：`battle_move_to`
原来用 `party[0]["moves"]` 的长度当数量，而**战斗中换人后**出战的那只可能比
队伍行短（配上 M686 的位语义，DOWN/RIGHT 会被数量检查拒掉，walk 就卡死）。

- `game.rs` 的战斗 json 补 `move_count`（`Battle::debug_move_count()`，M686 就有）；
- `frlg.py` 的 `battle_move_to` 优先读它，读不到再退回队伍行；
- `playthrough_frlg.py` 的 `fight()` 同样。

## 验证

harness-only 的这一版：playthrough **11/11**（553 战、10 次白屏、491.0 s）；
单测 1158、`firered-data` 285。（M698 的功能代码不在这一版里。）

## 下一步

M696/M698 的功能（野生战失败的三页 + 共享扣钱公式 + 那个逐页断言的单测）现在
可以重放一次了 —— 两份 harness 修复都在，之前卡住的两处都已排除。
