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

## 三、结论：Viridian 商店**没有**柜台菜单（而端口早就是对的）

追到底发现最后那一步本来就不存在：`ViridianCity_Mart_EventScript_Clerk`
（scripts.inc:10-30）是

```
lock / faceplayer
goto_if_eq VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 1, …_SayHiToOak
message Text_MayIHelpYou / waitmessage / pokemart ViridianCity_Mart_Items …
```

——包裹剧情把那个 var 置 1 之后，店员**只**说
`ViridianCity_Mart_Text_SayHiToOakForMe`（"Okay, thanks! Please say hi to PROF. OAK
for me, too."），不再开店。也就是说：**Viridian 商店在首访之后没有商店菜单**，
真正的第一家可买东西的店是 **Pewter City 商店**（端口 playthrough 就是去那儿买的：
`nav_to(28,19)` → 进门 → `nav_to(2,5)` → A → `shop_open`）。

端口这边**已经**按原作的规则实现了：`game.rs:47559` 的注释写着"A clerk's own branch
line comes before the counter（Viridian 商店的店员在包裹剧情跑过之后只回一句
'Say hi to OAK'）"，走 `say_branch_line`。所以这一轮追到的帧（`setup_shop.png`）
正好是**端口规则已被验证**的那一帧：真机也停在同一句话上。

## 四、状态

- 驱动代码在 `scripts/visual_oracle.py::rom_setup_shop_lines`（setup 末尾，不影响
  任何既有 savestate）。
- 现在能稳定走到**商店屋内**并翻掉首访剧情；但最后几步（(4,7) → 柜台下 (2,5)）
  还差一口气：`setup_shop.png` 显示玩家停在屋子中间、A 读到的是货架
  （"All sorts of tools are lined up neatly."）。
- 所以 `shop.ss1` **不是**商店菜单，别当场景用。

## 五、下一轮

1. 商店场景改挂 **Pewter City 商店**：在 Viridian 的某个门口再盖一次戳
   （`gMapGroup_TownsAndRoutes = 3` / `PewterCity = 2`），进城后照端口
   playthrough 的走位 `nav_to(28,19)` → 进门 → `(2,5)` 面朝上 → A；
2. 宝可梦中心柜台同理（Viridian 的中心在 (26,26)，是另一个门）；
3. 这份 `shop.ss1` 改名/正名为"包裹剧情之后站在 Viridian 商店柜台前"的状态
   （真机与端口都停在同一句 SayHiToOak 上）。
