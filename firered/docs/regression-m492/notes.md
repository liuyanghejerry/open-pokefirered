# M492 — 道具图标的槽位核清（bag 行首没有图标）+ item_pc 的 7px 修正

长期记档里挂着一条"`bag` 列表行首是否也带图标未核"。这轮把它核清了，顺带修掉一处
7px 的偏。

## 1. bag 的列表行首**没有**图标

`src/item_menu.c` 的 `BagListMenuMoveCursorFunc`（光标一动就重建图标）与
`BagListMenuItemPrintFunc`（行只印名字，`BagListMenuGetItemNameColored`）说明：
图标不属于列表行，而是挂在**下面的说明窗**上——光标移动时
`DestroyItemMenuIcon(itemMenuIcon ^ 1)` 再 `CreateItemMenuIcon(道具, itemMenuIcon)`，
并把另一格清掉（双缓冲，避免闪烁），同一支函数里再
`PrintItemDescriptionOnMessageWindow(itemIndex)`。本端口早就照这个画了
（`battle.rs` 的 bag 页，图标在说明窗左侧），所以**行首不需要补图标**。

## 2. 图标的屏幕位置：`CreateItemMenuIcon` 的 (8, 124)

`src/item_menu_icons.c`：

```
spriteId = CreateSprite(&sSpriteTemplate_ItemIcon, 0, 0, 0);
gSprites[spriteId].x2 = 24;
gSprites[spriteId].y2 = 140;
```

`src/sprite.c` 的 OAM 装配是 `oam.x = sprite->x + sprite->x2 + centerToCornerVecX`，
而图标用的 `sOamData_ItemIcon` 是 32x32（`SPRITE_SHAPE(32x32)` / `SPRITE_SIZE(32x32)`）
→ `sCenterToCornerVecTable[0][2]` = **(-16, -16)**。于是 24x24 的图案左上角落在
**(0+24-16, 0+140-16) = (8, 124)**。

**修正**：`item_pc.c` 的 `ItemPc_MoveCursorFunc` 调的是普通 `CreateItemMenuIcon`
（不是 `CreateBerryPouchItemIcon`，后者的 `y2 = 147` 才是 (8, 131)），
本端口 item_pc 原先把图标画在 (8, 131)——用的是浆果袋的槽位。现在改回 (8, 124)，
并把三处绘制（bag / mart / item_pc）统一成 `battle::draw_item_icon` +
`ITEM_MENU_ICON` / `BERRY_POUCH_ICON` 两个常量（常量旁写着上面这段推导）。

## 3. 新增定锚测试

`item_pc_icon_rides_the_item_menu_slot`：把 PC 的道具页画进 `FrameBuffer`，逐像素比对
光标那一行的道具图案必须落在**字面量 (8, 124)** 上（不引用常量，否则常量一动测试跟着动）。
校准过：把常量改成 (8, 131) 时该测试失败（`POTION's picture pixel (11,2) is not at the
slot`），改回即过。

## 自测截图（`docs/regression-m488/` 重拍）

PC 道具柜的九张截图按新槽位重拍；道具图案整体上移 7px
（`ours-pc-3-deposit-list` / `ours-pc-4-withdraw-list` 等）。
bag / 商店 / 兑奖台 / 购买台的截图不受影响（它们的槽位本来就是 (8, 124)，或本来就不画图标）。

## 电池

- `cargo test` **755 全绿**（app 581 + data 174）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 记下的缺口

- 浆果袋（Berry Pouch）本身还没做，所以 `BERRY_POUCH_ICON` 目前只是一个有出处的常量；
- 三处屏幕仍没有 ROM 侧 oracle 帧（这条记档不变）。
