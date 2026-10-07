# 城都独立地图 MVP

开发预览：<http://127.0.0.1:8080/?mode=johto>，默认在本地验证修改。
正式入口：<https://liuyanghejerry.github.io/open-pokefirered/?mode=johto>，明确要求发布时更新。
网页顶部也提供“城都地图体验”入口。默认入口继续使用火红标题流程。
开发分支为 `feat/johto-mvp`，本次 MVP 单独保存在该分支。

## 范围

- 若叶镇 ⇄ 29 号道路 ⇄ 吉花市：步行连接的三张室外地图。
- 十张室内地图：空木研究所、玩家家两层、民居、宝可梦中心、商店。
- NPC、路牌、单次树果采集、单向跳台、治疗动画与实际购物。
- 初始同行宝可梦为 5 级火球鼠；按住 X 奔跑。
- 空格或 Enter 打开地图菜单；右 Shift 或 Backspace 切换昼夜预览。

这是按水晶地理关系制作的样板地图，采用 GBC 的简洁建筑轮廓、薄荷绿色屋顶、
米白墙面与道路，结合现有 Gen3 树木、人物和室内素材。尺寸与摆设为 MVP 适配，
尚未逐格还原原版；室内素材后续可以独立替换。

室外材质包括分层屋面、窗框与玻璃反光、砖墙和木门细节、草地与碎石路面变体、
灰色路牌、岩岸及沙滩内外转角。森林按完整树冠、树身和树根组合放置，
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
九个室外门各有独立的 16×32 三帧开合素材，进门时开门、走入、关门后切换地图，
出门时开门、走出、关门。木门按右侧铰链向内转动，自由边向室内收进，
下沿形成斜角；门框和铰链保持固定，全开时门扇只露出侧边厚度。
门动画按当前地图的瓦片集查找，避免与火红的门编号冲突。
路牌也绘制在前方人物的下层，读取文字与路牌本身的阻挡不变。
宝可梦中心使用红白精灵球标志，商店使用蓝底 MART 门牌。
29 号道路的单向跳台使用连续土石坡沿与两端收边，保留原有向下跳跃行为。
边界树林沿用 Pallet Town 的 2×2 元瓦片组合，以 32×32 像素连续循环，
图内和图外按同一坐标相位排列，不再混用三格树行或半棵树错位。
林带接触镇内空地时使用原有树冠、侧边与树根收边瓦片，自然搭接树形，
不填充方块状的深色灌木底色；树身、树根和图外林带绘制在前方人物下层。
资源表记录边框宽高，
读取器按实际尺寸平铺，避免镜头靠近边缘时出现缺少顶部的树冠。

暂未接入主线、野生遭遇、训练家战斗、道馆、冲浪或后续路线。
昼夜是手动色调预览，尚未影响 NPC、遭遇或时间事件。
所有进度保留在当前会话，不读取或写入火红存档，刷新后重置。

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

`tools/build_johto_maps.py` 是地图布局、事件和新增像素瓦片的可编辑源。
生成内容位于 `assets/johto/`，注册表为
`crates/firered-data/src/johto_maps_gen.rs`，与 ROM 转换器的生成内容分开。
门动画数据位于 `assets/johto/door_anims/`，注册表为
`crates/firered-data/src/johto_doors_gen.rs`，由同一个生成脚本产生。
室外遵循原引擎的 8×8 瓦片、16×16 元瓦片与索引调色板格式。

`firered-app::johto::JohtoDemo` 使用共享的行走、碰撞、跳台、地图连接、
出入室内、脚本治疗及商店逻辑，另有独立的试玩菜单。
测试覆盖资源索引、入口可达性、连接、每个前门往返、楼梯、治疗、购买、
单次采集、跳台和存档隔离。边界测试另外覆盖四个方向、负坐标、循环排列，
逐像素对照 Pallet Town 的树林瓦片，并检查实际地图接缝两侧的排列相位与右下转角收边。
材质测试读取实际瓦片像素，检查水塘右岸、两个转角的水陆分界，
以及道路接触花坛、森林和斜向花坛边角时的草色过渡。
池塘西侧道路逐格检查岩岸过渡，另检查路牌下的道路底色与碰撞。
人物渲染回归将实际画面中的人物像素与独立人物绘制比较，覆盖所有建筑前沿和
四种朝向、草丛内部及下方；真实行走检查民居左侧通路和花丛。
所有九个门双向检查开合帧顺序、实际渲染变化、落点及动画结束后的控制解锁。
门素材还检查右侧铰链固定、自由角回收和全开通道；七处路牌逐像素检查
四种朝向的人物绘制，并验证读取文字和阻挡。边界检查树冠、树身和树根组合完整，
另验证若叶镇右下通路的终点、民居左侧草地和树冠边缘的行走，以及北侧树根前方的人物遮挡。
跳台回归同时检查连续土石像素与实际跳跃。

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
[路牌前的人物](images/johto-sign-head-fixed.png)、
[密林边界](images/johto-town-boundary-fixed.png)。
木门素材的四个状态放大图：[关闭、开启与全开](images/johto-door-swing-frames.png)。
