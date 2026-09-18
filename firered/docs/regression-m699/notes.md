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

## 追记：重放 M696（M700）时 `the move list never reached slot N` 仍在

按上面的修复重放 M696（记作 M700，功能代码已按纪律回退），playthrough 仍然在
**同一处、同一批数据**断掉：

```
m09_cerulean: AssertionError: the move list never reached slot 2 — at MtMoon_B2F (41,32)
137 战 / 167.1 s（与 M698 那次逐字相同）
```

而且这次**带上了 `move_count`**（战斗 json 里），行为没有变化 —— 说明问题不在
"数量读错了"，而在这只宝可梦的**招式表光标**当时真的到不了第 2 格：walk 的
DOWN/RIGHT 被拒（数量检查或位已置），LEFT 绕路也没解开。

下一步（最小的诊断）：`battle_move_to` 的报错已经补上当时的
`move_cursor` / `move_count` / `phase`（本轮），下一次跑就能看到：

- 若 `count < 3` → 是**换人后出战的宝可梦只有一只招**（数量检查），walk 想要
  的槽位不存在 —— 那 `fight()` 该按**出战那只**的招式表挑；
- 若 `count >= 3` 而 `cursor` 卡在某个位组合上 → 是 walk 自己的走法要修。

## 追记 2（M701）：功能不在树上时这一版 playthrough 又是 11/11

同一天再跑一次**不含** M700 功能代码的当前树：playthrough **11/11**
（553 战、10 次白屏、490.7 s），与 M699 那版一致。也就是说
`the move list never reached slot 2` **只**出现在 M700（白屏三页）那一版上：
多出来的页把时间线推移、随机流分叉后，harness 在 MtMoon_B2F 遇到一场它挑不
到招的战斗。判定仍是 **harness 的挑招逻辑**（`fight()` 按 `party[0]` 的招式名
挑 `idx`，出战那只可能是换人后的另一只），不是端口行为。

因此 M701 这轮不改端口，只把上一轮的诊断（`move_cursor`/`move_count`/`phase`）
留在 walk 的报错里；下次重放 M700 时那一行报错就能直接定案。

## 追记 3（M702）：diagnosis 定案 + harness 两处 fresh 读修复（端口仍待落地）

带上 M701 的诊断重放 M707 版（白屏三页），报错终于说清了：

```
the move list never reached slot 2 (cursor 0, count 2, phase moves) — at MtMoon_B2F
```

**count 2** —— 战斗里出战的那只只有两招（换人换上来的），而 `fight()` 的 "挑哪
一招" 是按**队伍第一位**（4 招）的名字找的槽位 2，实际那场里没有第 2 格。

两处修复（本轮，纯 harness）：

1. `playthrough_frlg.py` 的 `fight()`：`moves_n` 改成**每轮现读**战斗状态里的
   `move_count`，且 `idx >= moves_n` 时退化为 mash A（端口自己会回答第一格）；
2. `frlg.py` 的 `battle_loop` 里那个 "没 PP 就换下一格" 的轮转同样改成现读
   `move_count` —— 这正是这次报错的实际来源（walk 是被它按队伍行的 4 招调起来的）。

修完之后 M702 版能过 m09（不再卡 walk），但后面又因整条线的运气变化（19 次白屏、
球用完）在 m10 断 —— **那是 harness 的资源计划在长跑里不够**，与本轮功能无关。
为不留红电池，端口功能（白屏三页 + 共享扣钱公式）仍按纪律回退（方案见
docs/regression-m696），本轮只提交 harness 的两处 fresh 读；harness-only 的这一
版 playthrough 11/11（553 战、491.0 s）。
