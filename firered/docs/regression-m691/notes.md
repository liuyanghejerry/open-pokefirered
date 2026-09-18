# M691 — 两条电梯用例改走原作脚本；`ListMenu` 成了唯一的路障

M690 让「面朝踏板按 A → 原作脚本」通了，但三条手写电梯用例还都停在手写菜单上。
这一轮把它们改写成**踏板驱动**，顺手查清了第三条（Silph Co）为什么改不了。

## 一、改写的两条

`hideout_elevator_floor_select` / `department_store_elevator_floor_select`：

1. 站 (0,3) 面朝上，A → 脚本起（`open_floor_list`：先把 "Which floor?" 框翻完，
   再等 `multichoicedefault` 的列表）；
2. 列表里选楼层（**注意方向**：原作的百货列表是 `5F, 4F, 3F, 2F, 1F, EXIT`
   降序，旧手写菜单是升序且光标在最后一格 —— 所以是 **Down** 到 4F，不是 Up）；
3. 选择只做 `setdynamicwarp` + 抖动 —— **车是门带走的**：走上 (2,5) 的
   `MAP_DYNAMIC` warp 才真的到所选楼层（`ride_the_elevator`），落地在那一层的
   电梯口踏板上（百货 4F 的 (6,1)、基地 B2F 的 (28,16)）。

火箭队基地那条还要先 `setflag FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`：脚本开头
`goto_if_unset …_NeedKey`（scripts.inc:4），没钥匙只会得到那句拒绝 —— 这也是
**原作**的行为，端口照跑。

## 二、Silph Co 改不了：它用的是 `special ListMenu`

读脚本才发现三条电梯不是一个写法：

```
RocketHideout_Elevator / CeladonCity_DepartmentStore_Elevator:
    … specialvar VAR_RESULT, InitElevatorFloorSelectMenuPos
    multichoicedefault 0, 0, MULTICHOICE_…, N, FALSE

SilphCo_Elevator (scripts.inc:14-17):
    setvar VAR_0x8004, LISTMENU_SILPHCO_FLOORS
    specialvar VAR_RESULT, InitElevatorFloorSelectMenuPos
    special ListMenu          <-- 端口的 SPECIALS 里没有
    waitstate
```

`ListMenu` 是那只**可滚动的列表菜单**（`LISTMENU_*` 一族，还有徽章大叔、Day Care
等在用），端口还没建。所以 Silph 那条的脚本仍是 `runnable = false`，M690 的后备
路径照旧作答 —— 这正是那层后备存在的意义。用例里写明了这条与「`ListMenu` 落地后
改用踏板驱动」的条件。

## 三、现在的分工

| 电梯 | 选层窗口 | 驱动 |
|---|---|---|
| 百货大楼 | `multichoicedefault` | **原作脚本**（踏板） |
| 火箭队基地 | `multichoicedefault` | **原作脚本**（踏板） |
| 训练家塔 | `multichoicedefault` | 原作脚本（同族，未单独写用例） |
| 西尔佛公司 | `special ListMenu` | 手写菜单（等 `ListMenu`） |

`ElevatorMenu` 因此还不能删：它是 Silph 的实现，也是 M690 后备路径的载体。

电池：`firered-app --lib` **1154 通过**、`firered-data` 285、视觉 oracle 41/41
（strict）、content regression 23/23、playthrough 11/11。

## 下一块

`special ListMenu`（西尔佛电梯 + 华蓝的徽章大叔 + Day Care 一族），做完再回头
把 Silph 也改成踏板驱动、并删掉手写 `ElevatorMenu`。
