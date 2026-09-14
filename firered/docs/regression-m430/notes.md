# M430 — 双打界面·第三刀：四个血条框上屏

M429 抽好 doubles 血条框素材后，本轮把它们放到原作的位置上。

## 位置：`InitBattlerHealthboxCoords`（battle_interface.c:726）

原作把框的**精灵中心**放在写死的坐标上（单打：对手 (44,30)、玩家 (158,88)；
双打：玩家左 (159,75)、玩家右 (171,100)、对手左 (44,19)、对手右 (32,44)），
再减去 64×32 精灵的 centre-to-corner 向量 (32,16) 就是美术的左上角：

| 槽位 | 中心 | 左上角 |
|---|---|---|
| 玩家左 | (159,75) | (127,59) |
| 对手左 | (44,19) | (12,3) |
| 玩家右 | (171,100) | (139,84) |
| 对手右 | (32,44) | (0,28) |

顺手把这层关系写进数据层：`HEALTHBOX_CENTERS_SINGLES/DOUBLES` +
`healthbox_origin()`；单打的两个中心减向量后正是我们此前按像素标定的
(126,72)/(12,14) ✓——即单打的坐标也回到原作的来源上。

## 画法

`draw_field` 在四只宝可梦之后画四个框（我方两槽用 `healthbox_doubles_player`、
敌方两槽用 `..._opponent`，各 128×32 = 两个 64×32 精灵并排）；`blit_mon` 泛化成
`blit_sprite(fb, art, w, h, x, y)` 以支持非方形素材。

测试在原有双打场地测试里补了四条"中心 → 左上角"的断言。

## 复测

| 电池 | 结果 |
|---|---|
| `cargo test` | 691 全绿（app 536 + data 155） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins 双打）/ m01–m05 |

## 下一刀

框内的**内容**（名字、血条、HP 数字——`UpdateNickInHealthbox` 的 7 格、
`UpdateHpTextInHealthboxInDoubles`、血条元素走 `elements.bin` 的
`HEALTHBAR_TYPE_PLAYER_DOUBLE` 槽）与"玩家右框延迟 20 帧滑入"
（`SpriteCB_HealthboxSlideInDelayed`）；然后才是双打菜单与退掉文字面板。
