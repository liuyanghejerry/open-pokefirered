# M428 — 双打界面·第一刀：双打场地与四只宝可梦

审计 §4.1 #5（双打仍是文字屏）的第一刀：把**双打场地**画出来。

## 做了什么

1. `battle_bg` 增加双打坐标与原点：
   - `sBattlerCoords[IS_DOUBLE_BATTLE]`（battle_anim_mons.c:39-44）四个中心——
     玩家左 (32,80)、对手左 (200,40)、玩家右 (90,88)、对手右 (152,32)；
   - `player_pic_origin_doubles(species, right)` / `enemy_pic_origin_doubles(...)`：
     与单打同公式（64×64 画布、`MonCoords.y_offset`、我方 +1 静止位、敌方的 elevation），
     只是把中心换成双打槽位。
2. `double_battle.rs` 新增 `draw_field()`：先铺 `BattleTerrain` 场地，再按四个槽位画
   我方两张背图（左/右）与对手两张正面图；无背图时退回 32×32 图标（与单打同规则）。
   `draw()` 先调它，**文字面板仍然画在上面**——交互/菜单是下一刀，这一步只把场地接上。
3. 新测试 `field_draws_four_battlers_at_the_doubles_coordinates`：在四个画布区域内
   数"与场地底色不同"的像素（要求 >200），并钉住四个原点的 x（0 / 168 / 58 / 120）
   与 y 公式（`80 + back_y - 32 + 1`）。

## 复测

| 电池 | 结果 |
|---|---|
| `cargo test` | 690 全绿（app 536 + data 154） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11 / m01–m05（含 `route14-twins-double-battle`） |

## 下一刀（双打界面剩余）

- doubles 专用血条框美术（`healthbox_doubles_{player,opponent}.png`，尚未抽取）
  与四个框的位置/元素（`UpdateHpTextInHealthboxInDoubles`）；
- 行动菜单/招式列表/换人界面的双打布局（`B_WIN_*` 的双打槽位）；
- 把上面的文字面板退掉。
