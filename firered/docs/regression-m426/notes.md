# M426 — 招式动画两处边角修正（无图工具模板 / `fadetobgfromset`）

M424/M425 把 `fx_log` 的两大类效果接完；本轮清掉审计 §4.2 里剩下的两条：

## 1. 7 个无图工具模板不再画"色点"

审计记「4 个无图的辅助模板被误当粒子，在 77 招（22%）里画出一个 5px 杂点」。
对着资产核了一遍：脚本里 `createsprite` 用到、而 `move_anim_sprites.json` 里没有
模板的共 18 个，其中频次最高的 9 个全是**没有自己图形的工具模板**：

| 模板 | 用它的脚本数 | 它的视觉是什么 |
|---|---|---|
| `gSimplePaletteBlendSpriteTemplate` | 105 | 调色板混合（寄存器操作，`BlendBattleAnimPal`） |
| `gComplexPaletteBlendSpriteTemplate` | 32 | 同上（两条混合） |
| `gSlideMonToOriginalPosSpriteTemplate` | 35 | 宝可梦本体位移（`mon_sprite_offsets`） |
| `gHorizontalLungeSpriteTemplate` | 35 | 同上（冲）
| `gSlideMonToOffsetSpriteTemplate` | 29 | 同上
| `gSlideMonToOffsetAndBackSpriteTemplate` | 2 | 同上
| `gVerticalDipSpriteTemplate` | 18 | 同上（下沉）
| `gBowMonSpriteTemplate` | 12 | 同上（鞠躬）
| `gShakeMonOrTerrainSpriteTemplate` | 10 | 同上（抖动）

渲染器对它们**跳过绘制**（原来会走"无表模板回退色点"），并加了一个测试钉住
"这些模板确实没有图形表、且脚本确实在用"——避免以后误删真图。

## 2. `fadetobgfromset` 按目标方选背景

原作 `Cmd_fadetobgfromset`（src/battle_anim.c:1045）带三个背景 id，按
`GetBattlerSide(gBattleAnimTarget)` 取值：目标是玩家一侧取 **bg2**，否则取 **bg1**
（第三个是比赛模式用的）。我们此前一律取第一个 ✗。已按此修正并加测试
（同一脚本在 `target_is_player` 两个取值下得到不同背景）。

## 复测

| 电池 | 结果 |
|---|---|
| `cargo test` | 689 全绿（app 535 + data 154） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11 / m01–m05 |
