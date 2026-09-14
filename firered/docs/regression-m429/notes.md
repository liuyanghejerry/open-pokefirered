# M429 — 双打界面·第二刀：doubles 血条框素材入库

双打场地（M428）之后，把双打专用血条框的**素材**抽出来并接上数据层。

## 做了什么

1. **抽取**：`extract_battle_interface` 增加两份 doubles 美术——
   `healthbox_doubles_player.png` / `healthbox_doubles_opponent.png`（各 128×32），
   走与对手单打框相同的 `compose_healthbox(..., 8, 4, 2, scratch)`：
   两个 64×32 精灵并排，昵称窗口（tile 1 起 7 格）与等级窗口（tile 32 起 3 格）
   按 `UpdateNickInHealthbox`/`UpdateLvlInHealthbox` 的写入范围清成面板底色
   （前者只盖底部 3 行、后者整格，另有 +8 的第二半）。
2. **数据层**：`battle_gen::{HEALTHBOX_DOUBLES_PLAYER,HEALTHBOX_DOUBLES_OPPONENT}` +
   `battle_bg::{healthbox_doubles_player(),healthbox_doubles_opponent()}` 与
   `HEALTHBOX_DOUBLES_H = 32`。
3. **测试** `doubles_healthboxes_compose`：尺寸 128×32×4、有效像素 >500、
   昵称/等级窗口的空白区域确为面板底色（tile 映射按"每个 64×32 精灵 8 格一行"
   的 sprite 序，即抽取器重排后的坐标）。

`doubles_boxes.png` 是两份成品拼图：可见 64×32 的框体（含角与投影），
原图自带的 "Lv" 已被清掉。

## 复测

| 电池 | 结果 |
|---|---|
| `cargo test` | 691 全绿（app 536 + data 155） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins 双打）/ m01–m05 |

## 下一刀

- 四个框的**屏上位置**（原作由 `CreateHealthboxSprite` 建在 (240,160) 再滑入，
  稳态坐标在 `UpdateHealthboxAttribute`/滑入结束时确定）与画法（名字、血条、
  HP 数字走 `UpdateHpTextInHealthboxInDoubles`）；
- 双打菜单/招式列表/换人布局；
- 退掉文字面板。
