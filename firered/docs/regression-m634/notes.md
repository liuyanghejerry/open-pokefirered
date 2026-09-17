# M634（进行中）— ROM 侧走到宝可梦商店柜台：差最后一步

## 一、做到了哪

在 M633 的 `viridian.ss1` 上继续写 `rom_setup_shop_lines()`：

- 用端口自己的 BFS 路径（(24,36) → 商店门口，**上 5、左 2、上 11、右 14**）把玩家
  从南侧走道带到 Viridian 的宝可梦商店门前。两条腿用**墙**兜底对齐（第 30 行的
  ledge 挡住"上 5"、第 31 行 x=20 的墙挡住"左 2"），另外两条按 16 帧/格精确走。
- 结果：`setup_mart_door.png` / `setup_mart_inside.png` 显示玩家确实站在商店门前
  （牌子写着 "All your item needs fulfilled! POKéMON MART"）✓。

## 二、走过两次弯路（都记下来）

1. **门口那格要"走上去"而不是"按 A"**：第一版在门前按 A，读到的是店招
   （metatile 招牌脚本），而且那个对话框会吃掉之后的方向键（后续 `hold UP/DOWN`
   全部无效），于是一直卡在店门口。
2. **右移那条腿改成"先顶东墙再左移 5 格"**（东侧 x=42 是墙），列位置就与前面的
   走位漂移无关了；再在门口按掉框、走一格上垫子——**这次进门了** ✓。
3. 进屋后撞上**首访剧情**：`ViridianCity_Mart_EventScript_Clerk` 先给 OAK'S PARCEL
   （"You know PROF. OAK, right?"）。用 20 次 A 翻完，包裹事件就此完成（这一份
   savestate 因此带上了包裹旗标，做商店场景无所谓——商店帧不显示它）。

## 三、状态

- 驱动代码在 `scripts/visual_oracle.py::rom_setup_shop_lines`（setup 末尾，不影响
  任何既有 savestate）。
- 现在能稳定走到**商店屋内**并翻掉首访剧情；但最后几步（(4,7) → 柜台下 (2,5)）
  还差一口气：`setup_shop.png` 显示玩家停在屋子中间、A 读到的是货架
  （"All sorts of tools are lined up neatly."）。
- 所以 `shop.ss1` **不是**商店菜单，别当场景用。

## 四、下一轮

1. 收尾：进门 → 到柜台下 (2,5) 面朝上 → A → 存 `shop.ss1`；
2. 然后用它建第一个商店场景（端口侧 `warp ViridianCity_Mart` + 同样的走位）；
3. 之后是同一条驱动线上的宝可梦中心柜台。
