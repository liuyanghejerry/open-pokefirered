# M679 — 招式动画的 BLDALPHA 混合权重写错（SCRATCH 场景转 pass）

查 SCRATCH 场景那 223 px 时发现真正的毛病不在贴图，而在**混合权重**：端口把
`setalpha` 的第二系数当成了「1 − 第一系数」。

## 一、`setalpha` 的两个系数

```c
// src/battle_anim.c（Cmd_setalpha）
gBattleAnimArgs[0] → EVA，args[1] → EVB，写进 BLDALPHA：
    结果 = (src * EVA + dst * EVB) / 16        // 每通道，5bit 饱和
```

`setalpha 12, 8` 是招式动画里最常见的写法（SCRATCH、GROWL 都用它）。端口此前
只存了 EVA，画的时候用 `dst * (16 - EVA)` —— 12/8 时变成 **12/4**，精灵比真机
明显更实（更亮的黄），于是：

- 逐像素看，多出来的都是「端口有色、真机是底色」的边缘；
- 用「黄像素」阈值数，端口 189 个、真机 156 个（同一帧、同一位置）。

改成 `dst * EVB`（并补上 5bit 饱和的 clamp）后，同一帧两张图的黄像素变成
**218 vs 216**，SCRATCH 场景 223 → **191 px（0.497%）**，第一次进了 `pass`
（阈值 0.5%）。剩下的 191 px 是精灵内部少数像素的形状差（曲线/边缘），不是
权重问题。

## 二、影响面

这条混合是**所有带 `setalpha` 的招式动画**共用的（打击、爪击、许多物理招），
所以属于底层机制修复，不只是 SCRATCH 一个场景。GROWL 场景不受影响（它的
差异是脚本前几帧的锚点，见 M677/M678 笔记），仍是 329 px。

## 三、改动

- `MoveAnim` 存 `blend_eva` + `blend_evb`，`alpha_blend()` 返回 `(EVA, EVB)`；
- `draw_anim_sprite_blended` 用 `(src*EVA + dst*EVB)/16`，每通道 clamp 255。

电池：`firered-app --lib` 1145 通过；战斗类场景（intro / sendout / moves /
action menu / double / 两个招式动画）逐项复查，除 GROWL 外全部 0 px 或更好。
