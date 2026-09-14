# M432 — 双打界面·第五刀：四框入场滑入

M430/M431 把四个框与框内内容画好后，本轮补上**入场**：原作
`StartHealthboxSlideIn`（pokeball.c:1230）。

## 原作的入场

- 我方框：`x2 = +0x73 = 115`、`sSpeedX = 5`，每帧 `x2 -= speed` ⇒ 从右侧 115px 处
  滑进来，23 帧到位（与单打 M408 同一套数字）；
- 敌方框：`x2 = -115`、`sSpeedX = -5` ⇒ 从左侧滑进来；
- **`B_POSITION_PLAYER_RIGHT` 的框延迟 20 帧**（`SpriteCB_HealthboxSlideInDelayed`）。

## 实现

- `DoubleBattle` 新增 `box_entry_t`（战斗画面出现起算的帧数，`update_ui` 每帧 +1）；
- `box_slide_dx(slot, is_opponent)`：槽位序与 `HEALTHBOX_CENTERS_DOUBLES` 一致
  （玩家左/对手左/玩家右/对手右），玩家右侧槽扣掉 20 帧，其余按 115−5t 收敛到 0；
- `draw_field` 的四个框（以及框内内容，它们共用同一 `ox`）按该偏移整体平移。

## 验证

新增测试 `boxes_slide_in_with_the_rom_timing`：t=0 四个框都在 ±115；
20 帧时右侧框仍停在 115；21 帧时它开始走（110）而其余已到 10；再 22 帧后它归零
（比同伴晚 20 帧）。M431 的框内像素测试先走完入场再看（否则框还在屏外）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 692 全绿（app 537 + data 155） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 下一刀

双打菜单（行动/招式/换人布局）与退掉文字面板；此后可考虑给双打加 oracle 场景
（需要 ROM 侧的双打 savestate，路由 14 的 twins 是最近的一个）。
