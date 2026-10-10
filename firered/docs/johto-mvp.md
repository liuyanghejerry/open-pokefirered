# 城都独立地图试玩

开发预览：<http://127.0.0.1:8080/?mode=johto>，默认在本地验证修改。
正式入口：<https://liuyanghejerry.github.io/open-pokefirered/?mode=johto>，明确要求发布时更新；本批未发布远端。
网页顶部也提供“城都地图体验”入口。默认入口继续使用火红标题流程。
开发分支为 `feat/johto-mvp`，本次 MVP 单独保存在该分支。

## 范围

- 若叶镇 ⇄ 29 号道路 ⇄ 吉花市 ⇄ 30 号道路 ⇄ 31 号道路 ⇄ 桔梗市：步行连接的六张室外地图。
- 二十一张室内地图：原 MVP 的十张，加上 30 号道路两间民居、桔梗市两间民居、中心、商店、道馆、学校和喇叭芽之塔三层。
- 第三批增加桧皮镇和七张配套室内／洞穴地图，通过同一试玩菜单进入；目前合计 35 张地图。
- NPC、路牌、单次树果采集、单向跳台、治疗动画与实际购物。
- 初始同行宝可梦为 5 级火球鼠；按住 X 奔跑。
- 空格或 Enter 打开地图菜单；右 Shift 或 Backspace 切换昼夜预览。

## 验收修正与位置恢复（2026-10-10）

网页城都 MVP 自动记录地图、格子位置、朝向和昼夜设置。刷新后恢复上次完成的行走位置，
包括房屋、道馆、塔内和井下；地图更新占用了旧落点时，选择附近不被建筑、NPC 或传送口占用的格子。
浏览器使用独立的 `firered.johto.review.v1` 位置记录，物品和剧情仍属于本次试玩会话。

本轮调整：

- 桧皮镇的钢铁先生家、炭窑和关卡改用灰绿瓦、浅色灰泥与杉木护墙，钢铁先生门牌嵌在外墙上。
- 井口采用暖灰石材、内壁暗部和向下收窄的台阶；球果保留果梗、完整圆润轮廓与奶白色高光。
- 民居使用细木地板和连续灰泥墙，关卡另用石砖地面；入口地毯直接连接出口，移除重复柱子和箭头条。
- 井内按连续岩壁轮廓组合原生洞穴像素，补上窄隔墙的岩顶平台，将外侧黑色空区恢复为完整岩层，保留原版通路与水池；见[平台修正对比](images/johto-well-platform-comparison.png)。水岸随后改用原生 Gen3 的岸壁、转角与水下阴影组件，去掉原先裁切碎石地面形成的锯齿边，岩台贴水处保留动态水面底层；见[水岸前后对比](images/johto-well-water-comparison.png)和[当前实机取景](images/johto-well-water-gameplay.png)。
- 厚岩层进一步改为“下层岩壁—中间台面—上层岩壁—岩顶”，外围与中央岩台均有分层。上层按原生像素尺度组合，薄隔墙保持原占地；不足以支承上层的尖角和短突出部不强行叠高。见[岩层前后对比](images/johto-well-rock-terraces.png)和[原生参考与实机](images/johto-well-rock-gameplay.png)。
- 喇叭芽之塔从 128 像素加高到 176 像素；保留屋檐和门的像素尺度，补足楼层墙面、窗格，重新连接岛岸与桥。
- 桔梗道馆依据水晶原版 10×16 布局重做折返平台、训练家位置和入口雕像。
  上部与入口的成对装饰恢复为[浮雕石墩](images/johto-violet-stone-posts.png)，使用原版纹样和倒角石质轮廓。修正地板将石墩、雕像阻挡格误判为空洞的问题，去掉装饰外围多余的平台边线。

[本轮实机总览](images/johto-review-refinements.png)、[加高后的塔](images/johto-tower-taller.png)、
[桔梗道馆原版对照](images/johto-violet-gym-comparison.png)、[井下完整地图](images/johto-slowpoke-well.png)。

前一轮的生成一致性与 38 项定向测试通过，包含位置恢复、失效落点回退、真实按键穿过道馆并往返、
登塔往返、井下往返、门动画、遮挡及地图边界。另用独立无头 Chromium 完成实际按键移动、
刷新恢复坐标、恢复朝向、切换并恢复昼夜的检查，页面无运行异常。本轮只更新本地预览。

后续井内平台修正保持全部 360 格的碰撞与高度一致，另复查实际输入往返、室内楼梯与 NPC 可达性。
水岸组件修正也保持 360 格碰撞与高度一致，生成一致性和井下往返测试通过；检查了两个水池全图与不同动画帧，原生动画目的瓦片未移动。本地 WASM 已重建并通过 HTTP 逐字节核对。此次浏览器工具没有可用会话，未重复浏览器试玩。
岩层分层修正沿用同样的碰撞与高程；逐格对照地面、梯口及水域的实机像素，确认分层只改变岩层。另复查生成一致性、井下实际输入往返、整图和带人物的局部视图，再重建并核对本地网页产物。
用户提供的 [Pokémon Paint 视频与组件制作方法](references/johto/map-authoring-tool-references.md)已记入制作与 review skill；先在井下应用原生成套组件和邻接选择，后续新组件仍须按实际使用范围验收。
地图审查经验已整理为 [firered-map-review](../../.agents/skills/firered-map-review/SKILL.md)。
桧皮民居的 [imagegen 参考稿](../assets/johto/source_art/azalea-house-concept-v1.png)及[生成记录](../assets/johto/source_art/azalea-house-concept-v1.json)已保留，等待用户审阅后再制作地图素材。

## 第三批试玩：桧皮镇（2026-10-09）

本批新增桧皮镇、钢铁先生的家、炭窑、桧皮道馆、宝可梦中心、商店、栎树林关卡和呆呆兽之井 B1F。
按 **Enter → AZALEA TOWN → Z** 进入。城镇与既有地图共用独立试玩会话；
32 号道路、互连洞和 33 号道路尚未接通。

推荐先看[桧皮镇实机全图](images/johto-azalea-town.png)，再沿街试玩：

1. 镇中心向西北进入钢铁先生的家，检查左侧起居区、右侧工具台和 NPC 对话。
2. 向南进入道馆，沿原版树丛围成的环形通道到达阿笔，再从入口返回。
3. 向东调查井边路牌，从单格井口下到 B1F，沿弯曲通道找到呆呆兽，再返回镇上。
4. 进入炭窑、中心、商店和西侧关卡；中心可治疗，商店可购买物品。

[八处普通游戏视角](images/johto-azalea-gameplay.png)使用 2 倍整数放大，包含人物与实际镜头范围。

城镇保留《水晶》的主要建筑与井口坐标，南侧增留四行用于完整的 Gen3 林带。
中心、商店与公共路牌沿用已确认的材质；民居、工坊与关卡采用桧皮镇专用木构立面。
钢铁先生家的大木博士照片与森林守护者神龛保留原版像素轮廓，转为暖色木构色阶，均可调查。
道馆使用原版 10×16 通路；钢铁先生家使用 16×8 分区；呆呆兽之井 B1F 使用原版 20×18 的通路和水池。
井下 B2F 和关卡外的栎树林留到后续批次。道馆目前提供探索与对话，人物使用现有 Gen3 素材；
阿笔专用人物、道馆战斗、徽章、火箭队事件及球果制球尚未接入。

布局对照：[城镇](images/johto-azalea-town-comparison.png)、
[道馆](images/johto-azalea-gym-comparison.png)、
[钢铁先生家](images/johto-azalea-kurt-comparison.png)。
原版几何图由 `pret/pokecrystal` 的 block 和 tileset 数据拼合，使用灰度表示布局；
来源及转换说明见[参考记录](references/johto/azalea-sources.md)。
实际全图由重叠引擎截图合成，场景与 NPC 均来自游戏渲染。

验证：生成一致性检查及 33 项城都测试通过，包含新增建筑的开关门、路牌遮挡、
井底往返、道馆环路和工作区往返；另外查看六张新绘完整地图、普通游戏视角及桧皮镇 14 个边缘视角。
本地 WASM 已更新；浏览器控制工具当前没有连接的浏览器，使用原生输入测试及 HTTP 产物比对验证，未部署远端。

## 第二批试玩：通往桔梗市

本批新增 **30 号道路、31 号道路、桔梗市**，以及十一张配套室内地图。
与既有 MVP 保持同一独立体验和会话进度，不连接火红地区。

推荐审核顺序：

1. 在地图菜单选择 `CHERRYGROVE CITY`，从中心与商店之间的北出口进入 30 号道路。
2. 沿池塘北上，进入树果民居；岔路向东到宝可梦爷爷的家，西侧继续北上进入 31 号道路。
3. 31 号道路向西进入桔梗市；检查道馆、学校、中心、商店及两间民居的进出。
4. 桔梗市北侧过桥进入喇叭芽之塔，沿原版路线在一、二层折返后登上三层，与长老对话后返回。

也可按 Enter 打开菜单，用上下键滚动至 `ROUTE 30`、`ROUTE 31`、`VIOLET CITY`
或 `SPROUT TOWER`，按 Z 确认直达；X 关闭菜单。菜单保留昼夜预览，室内保持自身配色。

桔梗市使用紫色屋顶、木桥、石阶和分层塔檐；塔、道馆和学校采用暖色木地板与梁柱。
其余民居、中心和商店继续复用成熟的 Gen3 室内素材。
地图方向与主要入口参考原版 [地图连接](https://github.com/pret/pokecrystal/blob/master/data/maps/attributes.asm)、
[30 号道路](https://github.com/pret/pokecrystal/blob/master/maps/Route30.asm)、
[31 号道路](https://github.com/pret/pokecrystal/blob/master/maps/Route31.asm)、
[桔梗市](https://github.com/pret/pokecrystal/blob/master/maps/VioletCity.asm)；尺寸和摆设适配本项目。

这是地图探索批次：道馆可进入，训练家与长老提供对话，战斗、徽章和主线事件尚未接入。
黑暗洞穴入口设有围栏；32、36 号道路留待后续批次，有路牌说明。下一批在本批审核后继续。

实际引擎画面：[本批地点与室内总览](images/johto-northern-batch-review.png)。

### 桥板与入口材质调整（2026-10-09）

[四处实机细节](images/johto-entry-material-details.png)：桥面使用完整的 32×96 像素组合，
十二块横向木板保留统一结构，交错安排素板、长短纹理和少量节疤，固定钉缩为低对比的小点。
喇叭芽之塔改用带竖板、横撑和环形拉手的实木门；保留右侧铰链和原开合流程，
[进门动画实机帧](images/johto-tower-door-opening.png) 检查三种开门角度。
一层出口按试玩反馈恢复原先的红色门垫，保留两格出口行为。
吉花市、桔梗市的精灵球标志上移 4 个原生像素，在标志下缘与门框之间留出墙面。
生成一致性及六项定向检查通过，覆盖木门铰链、门资源、入口可达性、十八处门进出、
木桥往返与塔内上下楼返回城外。

### 洞口护栏、精灵球门头与桥阶细化（2026-10-09）

[三处实机画面与整数倍细节](images/johto-exterior-material-details.png) 使用无遮挡取景检查。
洞口护栏改为完整的三柱双横梁，补齐两端收口、柱头切面和接合阴影，木纹按柱子区分。
吉花市、桔梗市的宝可梦中心共用新的精灵球门头：17 像素直径、清晰的分色线和中心按钮，
红色底座嵌入屋檐，门框与开门区域保留完整。
桥头四级石阶按原生 32×32 像素重画，连续踏面贯穿两列，亮色踏步边缘与阴影立面分开；
两侧护墙增加压顶、内侧阴影、石缝和落地基脚。
生成一致性、桥阶拼接与往返、洞口阻挡、建筑前方人物、门动画及地图可达性检查通过。

### 塔内木构与顶层细节修正（2026-10-09）

[木地板、楼梯、栏杆与顶层实机图](images/johto-tower-timber-details.png) 同时检查塔内、道馆和学校。
木地板改为原生像素绘制的连续木板：统一板宽、错开端缝，木纹在完整板内延伸，并按同一周期跨过贴图边界。
128×128 像素的组合包含素板、短纹、长纹和分叉纹，只有两块板带小节疤；纹理位置与朝向交错，
避免每块板都出现同一组刻痕。道馆、学校和它们的出口同步使用同一坐标下的地板。
单格楼梯重新绘制连续的两侧木梁和完整踏步，保留上、下行的纵深区别。
竖向栏杆从窄线扩展到接近阻挡格的宽度，避免把不可走的半格画成空地。

顶层挂画按《水晶》的原生 16×16 方形四阶色图案还原，保留圆头、双眼、倾斜姿态与枝叶轮廓，
使用暖色木刻色阶，并嵌在木栏之间。[原版挂画与实机对照](images/johto-tower-retro-details.png)
同时展示整个大厅的地板纹理分布。
北侧雕像先合成完整的地板与栏杆背景，再叠加雕像，修复透明缝隙露出黑底的问题。
定向回归覆盖楼梯往返、背景合成、公共房间通路和资源有效性；生成一致性检查通过。

### 原版塔内布局与室外标识修正（2026-10-09）

喇叭芽之塔三层使用《水晶》的 **20×16 格平面和碰撞分区**。
[Crystal 原图与三层实机全图对照](images/johto-crystal-tower-layout-comparison.png)
逐层核对围栏、楼板缺口、贯穿中央柱、七座雕像、顶层挂画及楼梯坐标。
实机全图由引擎的重叠视角拼合，只从其他视角选取被玩家挡住的像素，场景与 NPC 保留实际渲染。
普通游戏视角见[塔内实机图](images/johto-tower-stairs-and-statues.png)。

- 1F 恢复内院围栏、南侧开口和外圈通道；2F 恢复中央柱四周的楼板缺口；3F 恢复两侧镂空、中央窄通道与北侧大厅。
- 登塔路线为 `1F → 2F → 1F → 2F → 3F`；上、下行楼梯有不同图案，10 个楼梯/出口事件保留原始对应关系。
- 移除之前的通用墙板、灯笼、多根圆柱与地毯摆设；入口保留红色门垫，顶层保留原图位置的挂画。
- NPC 位置参考原版；本批仍为地图试玩，使用现有人物素材和对话，不接入训练家战斗、道具或劲敌剧情。

原始布局和事件转换为可审阅的 `assets/johto/source_maps/sprout-tower-crystal.json`，
其中逐格字符布局对应 [pret/pokecrystal 的塔地图](https://github.com/pret/pokecrystal/tree/master/maps)
及原生碰撞表。用户提供的版本对照图保存在 `docs/references/johto/sprout-tower-version-layouts-user.png`。

[洞口护栏与道馆外观实机图](images/johto-violet-details.png)：护栏增加木柱切面、双横梁、木纹、
榫接阴影与固定钉；桔梗道馆增加嵌在屋檐上的 `GYM` 门头，保留蓝紫屋顶、原门和进出动画。
30 项城都回归检查通过，包含实际按键走完登塔折返与返回城外、雕像调查、围栏和柱前遮挡、
道馆门动画、地图可达性及共享瓦片。另检查生成一致性并重新构建本地 WASM；未部署远端。

### 地标美术更新历史（2026-10-08）

上一轮先修正了楼梯大小与七座喇叭芽雕像；以下为当时的布局记录，现已被上面的原版平面替代。
按《水晶》原始地图移除了三层的书架，补回铜色喇叭芽与灰色石座：一层入口两侧两座、
二层南侧一座、三层南北各两座。摆放关系适配现有 14×14 试玩房间；圆头、喇叭嘴、
两片叶子与石座使用原版 16×32 像素轮廓，增加铜色明暗。雕像可调查，底座阻挡，
前方人物完整显示。原版依据：[一层](https://github.com/pret/pokecrystal/blob/master/maps/SproutTower1F.asm)、
[二层](https://github.com/pret/pokecrystal/blob/master/maps/SproutTower2F.asm)、
[三层](https://github.com/pret/pokecrystal/blob/master/maps/SproutTower3F.asm)、
[原生塔素材](https://github.com/pret/pokecrystal/blob/master/gfx/tilesets/tower.png)。

楼梯从 32×32 改为单格 16×16，撤销旧外框占用的碰撞格，保持既有上下楼坐标。
[尺度对照](images/johto-tower-stair-scale.png)包含火红主角家、宝可梦塔与当前楼梯的同倍率实际渲染。
移开了入口附近两根辅助柱，给雕像和通道留出空间；中心柱与两侧支柱保留。
已检查七座雕像前方四朝向、调查与阻挡、楼梯旁通行、三层往返和入口可达性。

以下为第二次材质调整记录，旧概念图中的书架已按上述原版核对结果移除：

第二次材质调整以[原画与实机并排对照](images/johto-landmarks-v2-comparison.png)验收。
塔、木构室内和桥阶从确认的设计稿提取独立素材，经过固定尺寸采样、透明边缘处理及
每组 15 色量化，再输出原生瓦片。保留三层弯曲屋檐之间的木构墙面、瓦垄、柱面与石座、
灯笼和书架细节；墙板按 32 像素模组对齐，长木板接缝避免形成贯穿房间的方格。
黑暗洞穴按用户反馈改用现有 Gen3 岩壁组合与单格入口，使洞口接近 OW 人物高度。
对照图中洞口一行使用岩山隧道的实际渲染作为尺度参考，其余三行使用确认的原画。

最新完整取景见[第二版实机总览](images/johto-landmarks-v2-in-game.png)。原始素材及生成提示词
保存在 `assets/johto/source_art/`；转换逻辑仍位于 `tools/johto_landmark_art.py`，可重复生成。
采用内置 imagegen 生成素材，参考了 [SpriteGrid 的网格采样流程](https://github.com/marksverdhei/spritegrid)；
本项目使用现有 Pillow 完成转换，没有引入第三方运行时依赖。

以下为第一版改动记录：

按用户确认的[四场景设计稿](reviews/johto-landmarks-preview-v1.png)制作了原生像素素材，
已装载到同一批试玩地图。第一版画面见[实机对照图](images/johto-landmarks-in-game.png)：

- 喇叭芽之塔外观：深蓝灰色三层瓦檐、逐片瓦纹、木构与米白墙面、格栅窗和推门动画。
- 塔内三层：长木地板、带石座的圆木柱、木框墙面、灯笼、挂轴、书架和带扶手的楼梯。
- 塔前木桥：连续木扶手，桥面与四级石阶同宽，两侧石护墙对齐；岸边扶手下保留水面。
- 31 号道路黑暗洞穴：不规则岩壁、苔藓、拱形洞口与暗部纵深，入口保留木围栏。

本次没有新增地图或开放洞穴内部。设计稿用于轮廓、材质和空间组织，实机素材按现有
16×16 元瓦片与人物比例重绘。实机对照图中的塔外观使用固定镜头展示完整屋顶；
通路、碰撞和出入由行走测试另行验证。

## 材质与行为

这是按水晶地理关系制作的样板地图，采用 GBC 的简洁建筑轮廓、薄荷绿色屋顶、
米白墙面与道路，结合现有 Gen3 树木、人物和室内素材。尺寸与摆设为 MVP 适配，
尚未逐格还原原版；室内素材后续可以独立替换。

室外材质包括分层屋面、窗框与玻璃反光、砖墙和木门细节、草地与碎石路面变体、
灰色金属告示牌、岩岸及沙滩内外转角。路牌的顶盖、两侧框柱和下横梁连成
完整轮廓，内凹蓝灰色面板保留足够高度，以成组的小告示替代零散亮点；
框柱下端仅露出短脚，底部留一像素地面缝隙。
森林按完整树冠、树身和树根组合放置，
与建筑、水面或道路相交时清理整棵树，避免残缺的树块。
若叶镇水塘四边均铺设岩岸，右岸及上下转角在地图边界前闭合，
避免水面直接撞上地图外的森林。道路按相邻草地、草丛、花丛和树木底色
生成 2–4 像素的参差草边，并处理花坛的斜向接触和道路圆角。
岸线的陆地侧也参与道路过渡，水面侧保持水岸形状；路牌保留原位置的
道路或草地底色，并在完成地面过渡后叠加，避免草色方块切断道路。
花朵仍使用原有动画瓦片，可直接走过。草丛保留原始碰撞与遭遇属性，
装饰草叶放在人物下层，人物走入草丛时仍由原引擎的草叶扰动效果遮挡脚部。
建筑墙面、门框与前沿同样放在人物下层，避免站在门前或外墙前时切掉头部；
屋顶上沿仍保留前景层。树冠上排允许从后方穿过，树身和树根保持阻挡，
解决若叶镇左下民居旁可见空地走不通的问题。
十八个室外门各有独立的 16×32 三帧开合素材，进门时开门、走入、关门后切换地图，
出门时开门、走出、关门。木门按右侧铰链向内转动，自由边向室内收进，
下沿形成斜角；门框和铰链保持固定，全开时门扇只露出侧边厚度。
门动画按当前地图的瓦片集查找，避免与火红的门编号冲突。
路牌也绘制在前方人物的下层，读取文字与路牌本身的阻挡不变。
宝可梦中心使用红白精灵球标志，商店使用蓝底 MART 门牌。
29 号道路的单向跳台使用连续土石坡沿与两端收边，保留原有向下跳跃行为。
林带内部沿用 Pallet Town 的 2×2 元瓦片组合，以 32×32 像素排列。
六张室外地图按二维世界坐标组成完整场景，支持带偏移的南北与东西连接，
再统一生成树冠、侧边和树根收口；地图矩形之间未占用的陆地延续为密林。
图外也检查相邻地形，树林遇到空地时以完整树根结束，不留下接不到树身的树尖。
吉花市的西侧和南侧海面延伸到图外，岸线弯角闭合，海中不保留多余的岸线窄条。
树身、树根和图外林带绘制在前方人物下层。
每张地图保存向外延伸 16 格的周边场景，使用原有可变尺寸边框格式；
无需改变原地图读取器，镜头可见范围内的四边和转角都有各自的收边。

暂未接入主线、野生遭遇、训练家及道馆战斗、冲浪或后续路线。
昼夜是手动色调预览，尚未影响 NPC、遭遇或时间事件。
浏览器记住城都验收位置、朝向与昼夜；物品与剧情进度仍在刷新后重置。

## 美术参考图

以下三张图片由用户提供，于 2026-10-08 按原始 PNG 文件归档，保留原分辨率。

| 参考图 | 使用方向 |
| --- | --- |
| [室外地图与素材合集](references/johto/outdoor-maps-and-tilesets.png) | 城镇建筑、树木与自然物、道路、岸线、桥梁和区域配色 |
| [场景氛围与事件演出](references/johto/memorable-scenes-and-atmosphere.png) | 昼夜色阶、事件构图、人物站位、对话留白；底部远景用于插画或过场参考 |
| [室内地图与家具合集](references/johto/indoor-maps-and-furniture.png) | 民居、研究所、中心与商店的室内材质、家具比例和空间组织 |

图片用于美术与构图参考。具体地图布局、连接关系、场景名称、剧情和人物配置，
制作时另按《水晶》原版核对；既有的大树较深配色偏好继续保留。

另外保存了[原版塔顶挂画的 32×16 原生像素参考](references/johto/sprout-tower-painting-crystal.png)，
其中画心为 16×16，其余为两侧木栏。此图由 `pret/pokecrystal` 的塔瓦片与 3F 地图数据组装，
保留原始四阶灰度，便于逐像素核对轮廓。

## 开发入口与资源

启动本地网页（在项目根目录执行）：

```bash
make -C firered/crates/firered-web serve
```

修改 Rust 或地图资源后，执行 `make -C firered/crates/firered-web debug`，再刷新浏览器。

```bash
cd firered
cargo run -p firered-web -- --johto
python3 tools/build_johto_maps.py
python3 tools/build_johto_maps.py --check
cargo test -p firered-data johto
cargo test -p firered-app johto
```

`tools/build_johto_maps.py` 是地图布局、事件和新增像素瓦片的可编辑源，
塔、洞口、桥阶与塔内家具的绘制源为 `tools/johto_landmark_art.py`。
构建原生程序后，`python3 tools/render_johto_landmarks.py` 可重新生成原画与实机对照图。
生成内容位于 `assets/johto/`，注册表为
`crates/firered-data/src/johto_maps_gen.rs`，与 ROM 转换器的生成内容分开。
门动画数据位于 `assets/johto/door_anims/`，注册表为
`crates/firered-data/src/johto_doors_gen.rs`，由同一个生成脚本产生。
室外遵循原引擎的 8×8 瓦片、16×16 元瓦片与索引调色板格式。
室外使用 `assets/johto/common/`，新绘公共室内使用独立的 `assets/johto/rooms/`。
生成器去重静态 General 瓦片并回收未使用的位置，保留 `NATIVE_METATILES` 声明的原生
地形及动画写入位置；每个瓦片集仍遵守 1024 个硬件瓦片的限制。

`firered-app::johto::JohtoDemo` 使用共享的行走、碰撞、跳台、地图连接、
出入室内、脚本治疗及商店逻辑，另有独立的试玩菜单。
测试覆盖资源索引、入口可达性、连接、每个前门往返、楼梯、治疗、购买、
单次采集、跳台和存档隔离。边界测试扫描整张地图和向外 8 格的可见范围，
检查每片原生树冠、树身、树根及左右半棵树都能接完整，覆盖四边和全部转角；
还检查相邻地图周边场景一致、海面与岸线连续，并覆盖若叶镇北侧树根收口。
材质测试读取实际瓦片像素，检查水塘右岸、两个转角的水陆分界，
以及道路接触花坛、森林和斜向花坛边角时的草色过渡。
池塘西侧道路逐格检查岩岸过渡，另检查路牌下的道路底色与碰撞。
人物渲染回归将实际画面中的人物像素与独立人物绘制比较，覆盖所有建筑前沿和
四种朝向、草丛内部及下方；真实行走检查民居左侧通路和花丛。
所有十八个门双向检查开合帧顺序、实际渲染变化、落点及动画结束后的控制解锁。
门素材还检查右侧铰链固定、自由角回收和全开通道；十八处路牌逐像素检查
四种朝向的人物绘制，并验证读取文字和阻挡。边界检查树冠、树身和树根组合完整，
另验证若叶镇右下通路的终点、民居左侧草地和树冠边缘的行走，以及北侧树根前方的人物遮挡。
跳台回归同时检查连续土石像素与实际跳跃。
新增南北连接的双向行走和坐标偏移、喇叭芽之塔的楼梯往返与长老对话、
新绘室内从入口到楼梯和 NPC 的可达性，以及滚动菜单直达每个地点和存档隔离检查。
新池塘检查四岸及四角的水陆方向，塔前半岛另查侧岸和桥边收口，避免反向岸线或草地硬边。
地标更新后，两个包共 29 项城都检查通过；新增回归覆盖桥面两列往返、连续石阶、
岸边扶手下的水面、洞口围栏阻挡，以及三层塔内柱子前方四朝向的人物完整性。
瓦片重排另与原生素材逐像素比较，并检查动画目的位置没有被覆盖。

边界画面回归可用游戏实际渲染器抓取（生成 PNG 后直接退出）：

```bash
cargo run -p firered-app -- --map Johto_Route29 --spawn=30,0 --frames 120 --screenshot /tmp/johto-border.png
cargo run -p firered-app -- --map Johto_NewBarkTown --spawn=19,12 --hold right --frames 120 --screenshot /tmp/johto-boundary.png
cargo run -p firered-app -- --map Johto_NewBarkTown --spawn=16,9 --frames 120 --screenshot /tmp/johto-pond.png
cargo run -p firered-app -- --map Johto_NewBarkTown --spawn=8,14 --frames 120 --screenshot /tmp/johto-flowers.png
cargo run -p firered-app -- --map Johto_NewBarkTown --spawn=3,4 --hold up --frames 120 --screenshot /tmp/johto-building.png
cargo run -p firered-app -- --map Johto_Route29 --spawn=10,7 --frames 120 --screenshot /tmp/johto-grass.png
cargo run -p firered-app -- --map Johto_NewBarkTown --spawn=6,4 --hold up --frames 20 --screenshot /tmp/johto-door.png
```

实际渲染截图：[建筑前沿](images/johto-lab-head-fixed.png)、
[民居左侧](images/johto-neighbor-walk-fixed.png)、
[中心与商店](images/johto-center-mart-fixed.png)、
[草丛与跳台](images/johto-grass-ledge-fixed.png)、
[门开启](images/johto-door-opening.png)、
[花丛通行](images/johto-walkable-flowers.png)、
[金属告示牌](images/johto-sign-noticeboard.png)、
[路牌前的人物](images/johto-sign-head-fixed.png)、
[密林边界](images/johto-town-boundary-fixed.png)、
[若叶镇北侧收口](images/johto-town-north-fixed.png)。
路牌瓦片放大图：[道路与草地上的完整框架](images/johto-sign-detail.png)。
木门素材的四个状态放大图：[关闭、开启与全开](images/johto-door-swing-frames.png)。

完整边缘巡检用 93 个实际渲染视角覆盖六张室外地图的四边、四角和地图连接处：
[若叶镇](images/johto-new-bark-edges.png)、
[29 号道路](images/johto-route29-edges.png)、
[吉花市](images/johto-cherrygrove-edges.png)、
[30 号道路](images/johto-route30-edges.png)、
[31 号道路](images/johto-route31-edges.png)、
[桔梗市](images/johto-violet-edges.png)。
取景坐标包含不可行走的树内或海面位置，仅用于固定镜头检查边缘。

```bash
cargo build -p firered-app
python3 tools/render_johto_edges.py --output /tmp/johto-edge-audit
```
