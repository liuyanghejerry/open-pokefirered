# M540 — 双打 oracle 归零：伙伴位少了 ROM 的 `y2 = 0` 抬升

M539 收尾时 `double_battle` = **253px = 0.6589%**（差 61px 过 0.5% 门限），差值全部
在玩家**右侧**立绘（bbox x 67..114 / y 77..112）。本轮定位到根因并修掉：**0px =
0.0%**。

## 1. 怎么找到的（先测量）

M539 的 OAM dump 已经给出「两只都是单位矩阵、无翻转、只差 (58,8) 的位置与调色板槽」；
本轮改走**进程内**测量：在 `draw_field` 的玩家循环里加一段临时 debug（写
`/tmp/dbg_mon.log`，跑完即回退），打印每只的实际绘制输入：

```
player slot=0 art=0x…91a len=16384 ox=0  oy=58/59 scale=1 rise=0 blend=16 bounce_t=Some(54..69)
player slot=1 art=0x…91a len=16384 ox=58 oy=67    scale=1 rise=0 blend=16 bounce_t=Some(…)
```

- 两只的 **art 指针、长度、scale、rise、blend 完全相同**（⇒ M538 排掉的缩放/送出/
  混合再次被证伪）；`bounce_t` 非空说明菜单在跑，只有 slot 0 会被 `bouncing_slot()`
  选中。
- **bare 原点：左 (0,59)、右 (58,67)**——差 (58,8) 与 ROM 的 OAM 一致（58 vs 66 hmm：
  ROM 的 OAM y 是 58/66，端口 bare 是 59/67，都 +1，见下）。
- 被指挥的左只在有 bounce 的帧会 `-1`（oy 58），无 bounce 的帧是 59。

## 2. 根因

ROM 的立绘 `y2 = Sin(index, 1) + 1`（`DoBounceEffect`，`battle_main.c:2091`），
**没有 bounce 跑时 `y2` 被钉在 0**——也就是比美术的标定位（`y2 = 1`）**高一像素**。
单打的 `bounce_off` 早就实现了这条（`None -> -1`，见 `battle.rs` 的注释「With no
bounce running the ROM pins y2 = 0, i.e. one pixel up」）。双打的绘制只把这个偏移
给了**正在被指挥**的那一格（`bouncing_slot()`），伙伴那格写死 `0`：

- 被指挥的左只：bare 59 + bounce(该帧 -1) = 58 ✓（与 ROM 的 58 一致 ⇒ 一直 0px）；
- 伙伴的右只：bare 67 + 0 = 67 ✗（ROM 是 66 ⇒ 恒低 1px ⇒ 那 253px）。

## 3. 修

`draw_field` 玩家立绘的 else 分支由 `0` 改成 `-1`（伙伴位带 `y2 = 0` 的抬升）。
一行；`tests540::the_partner_mon_carries_the_roms_y2_zero_lift` 按**美术的不透明
掩码**比较两只立绘（避开地形渐变；跳过被敌方血条框盖住的 3 行），`bounce_t = None`
时两者都应带抬升——去掉 `-1` 即 FAILED（已验撤销即红）。

## 4. 结果

| | M538/M539 | M540 |
|---|---|---|
| `double_battle` | 253px = 0.6589%（needs_review） | **0px = 0.0%（pass）** |

其余 18 场景原样（十七个 0px + `summary_flip` 26px）、校准 3/3；单打的三个战斗场景
（`battle_intro` / `battle_oaks_lab_rival` / `battle_moves` / `battle_sendout`）仍
**0px**（改动只在 `double_battle.rs`）。电池：`cargo test` **829 / 229**
（`--features audio` 837）全绿、内容回归 13/13、playthrough m01–m05。
