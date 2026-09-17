# M595 — 地图自带的家具：`GetInteractedMetatileScript` 通道

方向不变：**不推剧情，先把前期剧情用到的功能特性对齐**。M593/M594 做完了消息框本身
（蓝框 / 石板 / 笔位 / 下箭头 / 动 tile 时钟），这一轮补上**消息框的第三个来源**：
按 A 面对的不是 NPC（对象事件）、也不是 bg event，而是**地图自己的家具** ——
书架、厨房、梳妆台、商店货架、商店/中心门口那块牌子。

在此之前端口的 A 键只有前两条路（对象 / bg event），家具一律沉默。

## 一、原作配方：`GetInteractedMetatileScript`

`TryStartInteractionScript`（`src/field_control_avatar.c:370-380`）的查找顺序是
**对象事件 → bg event → metatile → 水**，这一轮补的是第三条
（`GetInteractedMetatileScript`，`:515-599`）：一串
`if (MetatileBehavior_IsX(metatileBehavior, direction)) return EventScript_Y;`，
X 是 metatile **behavior**（`constants/metatile_behaviors.h` 的 `MB_*`）。

绝大多数 Y 是统一形状的"风味台词"脚本（`data/scripts/flavor_text.inc`）：

```
EventScript_Kitchen::
	msgbox Text_Kitchen, MSGBOX_SIGN
	end
```

一共 30 行、其中 25 行是这种台词（其余 5 行打开真正的界面：PC、无线俱乐部两块屏、
战斗塔监视器、问卷、对战记录 —— 这轮没做，端口当作"这块砖没话说"）。

抓出来的表（behavior → 文本标签，`north` = 原作还要求朝北，`sign` = 原作调了
`MsgSetSignpost()`，即**画灰石板**）：

| behavior | `MB_*` | north | sign | 文本 |
|---|---|---|---|---|
| 0x82 | MART_SHELF | | | `Text_PokeMartShelf` |
| 0x86 | TELEVISION | ✔ | | `Text_PlayerFacingTVScreen` |
| 0x87 | POKEMON_CENTER_SIGN | ✔ | ✔ | `Text_PokecenterSign` |
| 0x88 | POKEMART_SIGN | ✔ | ✔ | `Text_PokemartSign` |
| 0x89 | CABINET | | | `Text_DishesPlatesNeatlyLinedUp` |
| 0x8a | KITCHEN | | | `Text_Kitchen` |
| 0x8b | DRESSER | | | `Text_Dresser` |
| 0x8c | SNACKS | | | `Text_Snacks` |
| 0x90 | FOOD | | | `Text_Food` |
| 0x91/0x92 | INDIGO_PLATEAU_SIGN_1/2 | | ✔ | `Text_Indigo_*` |
| 0x93 | BLUEPRINTS | | | `Text_Blueprints` |
| 0x94 | PAINTING | | | `Text_Painting` |
| 0x95 | POWER_PLANT_MACHINE | | | `Text_PowerPlantMachine` |
| 0x96 | TELEPHONE | | | `Text_Telephone` |
| 0x97 | COMPUTER | | | `Text_Computer` |
| 0x98 | ADVERTISING_POSTER | | | `Text_AdvertisingPoster` |
| 0x99 | TASTY_FOOD | | | `Text_TastyFood` |
| 0x9a | TRASH_BIN | | | `Text_TrashBin` |
| 0x9b | CUP | | | `Text_Cup` |
| 0x9e | POLISHED_WINDOW | | | `Text_PolishedWindow` |
| 0x9f | NEATLY_LINED_UP_TOOLS | | | `Text_NeatlyLinedUpTools` |
| 0xa0 | IMPRESSIVE_MACHINE | | | `Text_ImpressiveMachine` |
| 0xa1 | VIDEO_GAME | | | `Text_VideoGame` |
| 0xa2 | BURGLARY | | | `Text_Burglary` |

（`GetInteractedMetatileScript` 里还有 0x8d/0x8e 无线俱乐部、0x8f 问卷、0xa3 战斗塔
监视器、0x83 PC —— 见上。）

关键点：**只有两块牌子（和靛蓝高原那两块）调 `MsgSetSignpost()`**，所以
**家具是蓝框、牌子是灰石板** —— 和 M594 的判定同源，两边对得上。

## 二、改了什么

- `crates/firered-data/src/metatile_texts.rs`（新）：上表 + `for_behavior(behavior,
  facing_north)`。文本走已有的 `text_lines::line(label)`（`assets/text/lines.json`
  里本来就有这些标签 ✓）。
- `game.rs` 的 A 键分发：在 bg event 那条 `if let Some(text) = text { … }` 之后
  补 metatile 这条（原作的顺序：对象 → bg event → metatile），
  `self.msg_signpost = flavor.signpost`（石板/蓝框按表走）。
- **走进招牌**（`TrySetUpWalkIntoSignpostScript`，`src/field_control_avatar.c:745`）：
  原作里**按住一个已经朝向的方向顶着牌子走**会直接读牌（不用按 A），这一帧也不走
  路（脚本接管）。端口在 `actor.update` 之前补上同样的判定（`facing_signpost_row`，
  只认两块牌子 + 靛蓝高原那两块；家具不参与）。
- oracle 新场景 `field_furniture`（第 24 个）：ROM 从 `house_1f.ss1` 走到厨房台面
  （(10,5) → 上行 → 左到第 1 列 → 上行到 (1,2) 朝北）按 A，端口 warp 同格。
  室内没有动 tile，单帧比较即可。

## 三、验证

- `field_furniture` **0 px** —— 蓝框、`Text_Kitchen` 两行、**没有下箭头**
  （消息打完打印机就结束，M594 的规则在这里第二次被真机印证）。
- 全电池 **24 个场景 21 个零差异**（余下 `summary_flip` 26 px 判 pass 与既有两条
  招式动画 223/371 px），校准 3/3；`field_sign`/`field_dialogue` 仍 0 px。
- 单测 `the_maps_furniture_answers_to_a`：1F 的厨房台面（(1,1) `MB_KITCHEN`）与
  碗柜（(3,1) `MB_CABINET`）出蓝框台词；**Viridian 的商店牌子 (34,19)**（metatile
  本身就是招牌）出石板 `Text_PokemartSign`；普通地板沉默；**站 (34,20) 只按住 ↑
  也会读牌**（转方向那一帧不读、第二帧读 —— 与 `dpadDirection == playerDirection`
  的判定一致）。
- 内容回归 **23/23**（19.9s，`/tmp/m595-content`）；连续流程 **pass**：11/11 里程碑
  （m01–m09 + m11 + m10）、**553** 场战斗、10 次白屏、wall **496.9s** —— 这一趟跑的
  是含"走进招牌"的最终二进制（`/tmp/m595-play2`，`docs/regression-m595/
  playthrough_report.json`），说明按住方向撞牌子的新通道没有干扰脚本化导航。

## 四、留着没做的

- 表里那 5 行通向真界面的（PC、无线俱乐部、战斗塔、问卷、对战记录）没接：
  端口没有对应界面，先按"没话说"落下（原作会打开 PC 的存取界面等）。
- 开场三屏（操作说明 / 皮卡丘页 / Oak 讲话）的窗口模板与笔位；
  YES/NO 框的用户框型；地图名横幅的像素覆盖。
