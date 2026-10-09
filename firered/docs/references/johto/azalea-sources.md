# 桧皮镇参考来源

原版布局来自 [pret/pokecrystal](https://github.com/pret/pokecrystal) 的 Crystal 地图数据，2026-10-09 核对。

| 内容 | 原始来源 | 本地参考 |
| --- | --- | --- |
| 城镇入口、NPC 与地理关系 | [AzaleaTown.asm](https://github.com/pret/pokecrystal/blob/master/maps/AzaleaTown.asm)、[AzaleaTown.blk](https://github.com/pret/pokecrystal/blob/master/maps/AzaleaTown.blk) | `azalea-town-crystal-layout.png` |
| 道馆树丛通路 | [AzaleaGym.asm](https://github.com/pret/pokecrystal/blob/master/maps/AzaleaGym.asm)、[AzaleaGym.blk](https://github.com/pret/pokecrystal/blob/master/maps/AzaleaGym.blk) | `azalea-gym-crystal-layout.png` |
| 钢铁先生家分区 | [KurtsHouse.asm](https://github.com/pret/pokecrystal/blob/master/maps/KurtsHouse.asm)、[KurtsHouse.blk](https://github.com/pret/pokecrystal/blob/master/maps/KurtsHouse.blk) | `kurts-house-crystal-layout.png` |
| 井下一层通路与水池 | [SlowpokeWellB1F.asm](https://github.com/pret/pokecrystal/blob/master/maps/SlowpokeWellB1F.asm)、[SlowpokeWellB1F.blk](https://github.com/pret/pokecrystal/blob/master/maps/SlowpokeWellB1F.blk) | `assets/johto/source_maps/azalea-crystal.json` |

三张布局 PNG 根据每个 `.blk` 字节对应的 32×32 block、16 个 8×8 图块拼合：
城镇采用 `johto_modern`，道馆采用 `elite_four_room`，钢铁先生家采用 `traditional_house`。
PNG 保留仓库图块的灰度色阶，供几何比对；不作为本项目的配色依据，也不是原游戏的彩色截图。
逐格碰撞由对应的 `data/tilesets/*_collision.asm` 转换并保存在 JSON 中。
图外空白 block 虽带 FLOOR 碰撞，井下生成时只清除与外边界连通的空白区，保留封闭水池内的小岛。

Gen3 风格继续参考用户保存的 `outdoor-maps-and-tilesets.png` 与 `indoor-maps-and-furniture.png`。
已确认的房屋、门、路牌和地面直接复用；道馆树叶与雕像、洞穴沿用仓库已有 FireRed 素材。
石井、球果树和工作区道具的可编辑像素源是 `tools/johto_azalea_art.py`。
钢铁先生家的照片与神龛从本地原版布局图提取完整的 32×16／16×32 轮廓，映射到四阶暖木色；
其含义分别核对 `KurtsHouseOakPhotoText` 和 `KurtsHouseCelebiStatueText`，可以在游戏中调查。

本批的适配：城镇由 40×18 扩为 40×22，以容纳南部完整林带；西侧关卡改用正面入口。
炭窑和关卡室内是紧凑的 Gen3 适配，中心与商店复用成熟室内。
NPC 使用现有素材和探索对话，井下采用救援后的安静状态，没有接入原版剧情或战斗。


## 桔梗道馆布局校正

`violet-gym-crystal-layout.png` 与 `assets/johto/source_maps/violet-gym-crystal.json`
来自 [VioletGym.blk](https://github.com/pret/pokecrystal/blob/master/maps/VioletGym.blk)、
[事件坐标](https://github.com/pret/pokecrystal/blob/master/maps/VioletGym.asm) 及 `elite_four_room` 瓦片集。
灰度图只用于核对通路几何。游戏采用同一 10×16 格布局，以 Gen3 木板平台、边沿和原生雕像重绘。
井下岩壁像素来自本仓库 FireRed `MtMoon_1F` 的连续洞穴岩壁组合，按半格边界组装收口；
水面保留动态底层，四边与斜向角补上碎石岸线。
