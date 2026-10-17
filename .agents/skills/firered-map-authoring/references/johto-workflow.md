# 城都实现与验证

以下路径与命令针对 open-pokefirered 仓库。命令默认从仓库根目录执行；带 `cd firered` 的代码块在该子目录执行。实现改变后，以实际代码和最新 AGENTS.md 为准。

## 修改入口

| 任务 | 入口 |
| --- | --- |
| 布局、素材、调色板、地形过渡、森林、门帧 | `firered/tools/build_johto_maps.py` |
| 塔、洞口、桥阶、木构室内与家具 | `firered/tools/johto_landmark_art.py` |
| 桧皮镇井口、球果树与工作区道具 | `firered/tools/johto_azalea_art.py` |
| 井下岩顶、侧壁与水岸组件选择 | `firered/tools/johto_cave_art.py`、`firered/tools/johto_water_brush.py` |
| 井下厚岩层的上层岩台与退台轮廓 | `firered/tools/johto_rock_terraces.py` |
| 地标原始 PNG、生成提示词与来源 | `firered/assets/johto/source_art/` |
| 生成的地图、瓦片、调色板、门动画 | `firered/assets/johto/` |
| 生成的地图与门动画注册表 | `firered/crates/firered-data/src/johto_maps_gen.rs`、`johto_doors_gen.rs` |
| 独立试玩与共享行走、交互接入 | `firered/crates/firered-app/src/johto.rs` |
| 素材、岸线、连接与边界回归 | `firered/crates/firered-data/src/johto_map_tests.rs` |
| 人物遮挡、行走、门与交互回归 | `firered/crates/firered-app/src/johto_tests.rs` |
| 实际引擎边缘截图 | `firered/tools/render_johto_edges.py` |
| 地标实际渲染与确认原画并排对照 | `firered/tools/render_johto_landmarks.py` |
| 桧皮镇整图与原版几何对照 | `firered/tools/render_johto_azalea.py` |

功能范围、运行入口和历史画面见 [城都 MVP 说明](../../../../firered/docs/johto-mvp.md)。历史截图是取景与故障案例，验收新修改时需重新生成对应画面。

## 容易遗漏的实现约束

- 原画落地前先按 OW 人物与单格门的尺寸定比例；洞口参考现有 Gen3 洞口，不能直接照搬概念图中的巨型拱门。使用 AI 素材时保留原始 PNG 和提示词，再按固定像素网格采样、二值透明度与索引调色板转换。
- 陈设先核对原版地图。概念图出现的家具不代表原作存在：喇叭芽之塔应保留喇叭芽雕像，不能用民居书架填充。不要只照抄物件数量；围栏分区、缺口、中央柱与楼梯连接同样属于原版结构。当前三层采用原版 20×16 格和 2/1/4 座雕像，布局数据在 `assets/johto/source_maps/sprout-tower-crystal.json`，版本对照图与雕像参考在 `docs/references/johto/`。
- 跨楼层路线不能用“每层内部都连通”验收。喇叭芽之塔登塔要经过 `1F→2F→1F→2F→3F`；可达性按三层加楼梯的整体图检查，并实际按键走完往返。底部雕像位于最后一行，应检查侧面调查，不在地图外虚构站立格。
- 室内楼梯对照现有 Gen3 地图的入口宽度与 OW 人物大小；缩小图案时同时撤销旧的多格碰撞，复查上楼、下楼、落点控制和旁边的通道。地标审阅脚本会额外输出 `johto-tower-stair-scale.png` 与 `johto-tower-stairs-and-statues.png`。
- 重复木地板先确定板宽、连续长缝与错开的端缝，再在板内画木纹；结构和木纹都必须使用同一重复周期。素板、淡纹、长纹与少量节疤应有疏密变化，只把同一组笔画平移几像素仍会显得机械。复制采样图的最外一行或列不能修复内部错位的木板。单格楼梯的踏步和侧梁优先在原生网格重画，避免直接缩图留下断点。
- 栏杆的可见宽度应接近它占用的阻挡格，检查人物左右贴边时的空隙。地板、透明栏杆、雕像组成三层时，先用 `Tileset.flatten_ground` 合成同调色板的前两层，再叠加雕像；重复调用 `on_ground` 会丢失栏杆下的地板。顶层挂画画的是喇叭芽，不能用随意符号代替。
- 复古装饰优先核对原版的像素轮廓、比例和有限色阶。喇叭芽挂画的画心是夹在木栏中的 16×16 方形，原始像素见 `docs/references/johto/sprout-tower-painting-crystal.png`；保留四阶明暗与姿态，比改成宽画框里的彩色图标更贴近原作。
- 美术交付需要原画与同场景实际渲染并排检查。逐项核对建筑层数、檐口间墙面、柱子粗细、材质明暗、摆设网格与人物比例；测试通过只能证明对应行为，不能证明视觉接近原画。
- 素材使用 8×8 硬件瓦片、16×16 元瓦片与索引调色板。`Tileset.tile` 检查硬件瓦片预算，保留去重与预算检查。
- 室外使用 `common`，新绘公共室内使用独立的 `rooms`，桧皮镇室内另用 `azalea_rooms`，桔梗道馆用 `violet_gym`，井下用 `well` 控制各组预算。生成器去重静态 General 瓦片、回收未引用位置，并保留动画写入范围。新增原生元瓦片前必须登记 `NATIVE_METATILES`；不要移动水面、岸线、花朵的动画目的位置。不能提高 1024 上限绕过引擎的 10 位索引限制。
- 原生树木、草丛和部分花叶共用调色板 0；改树叶色阶会影响共享颜色。室外调色板 2 用于桥阶、3 用于洞口、6 用于桔梗市蓝灰屋顶；室内 5 用于木构与地板。调色板 10 的岸线与路牌使用不同色段，修改前检查实际索引。地图只支持 0–12 号调色板，不能新增第 13 号。其他分工查看 `Tileset.__init__` 和 `johto_landmark_art.py`。
- 室外调色板 12 同时用于生成后的草地与植被，不能当作空闲道具色板覆盖；桧皮镇井口与球果使用已核实空闲的室外调色板 1，专用民居使用 5；不要把石头或白果强行映射为金属灰、草地绿。抽取原生树木时先合成元瓦片的两个图层，再移除草地色，否则只剩零散叶片高光。室内树和雕像要叠在不透明地板上，不能再叠到另一件透明道具上。
- `covered=True` 在此生成器中将物件放在前方人物下层；名称不能代替实际渲染验证。房屋按屋顶与立面分段，树冠与树根也有不同处理。
- `TREE` 描述独立树的 2×3 组合；密林的 `Map.finish_forest` 采用 Pallet Town 的 2×2 重复组合。不要把两者的行距与收口规则混用。
- `finish_outdoors` 接收 `(map, world_x, world_y)`，将六张室外地图组合成二维场景，再统一生成森林和过渡。尺寸和原点保持偶数，以对齐森林网格；空白陆地区域延续密林。连接的 `offset` 与世界坐标保持一致，并验证反向连接和周边场景。
- 当前 `BORDER_PAD = 16`，每张地图保存周围场景，沿用可变尺寸 `border.bin` 格式。边界修复同时检查地图内部与图外，避免内部正确、镜头一靠边就露馅。
- `Tileset.on_ground` 把已完成过渡的地面放在装饰下。跳台、花朵、草丛的行为与动画属性需要在换图时保留。
- 岸线本身有透明前景和动态水面底层；桥扶手叠在岸线上时必须合成两个前景并保留水面底层，不能按普通不透明草地处理，否则透明区域会变黑。桥面、石阶、护墙同时核对宽度、中心线与碰撞。
- 井内岩层由 `johto_cave_art.py` 组合原生洞穴元瓦片。单格隔墙不能只裁左右侧壁的外半边，须保留中间岩顶；原版外围空白的碰撞标记虽为 FLOOR，转换后应成为不可走的外围岩层，不能与井内地面或 B2F 岛屿混为一类。改变外侧填充时保持出入口、池塘与通路，并初始化图外暗色边框所用色板。
- 厚岩层在 `upper_rock_terrace` 中按 8px 网格向内退台，再叠加原生尺寸的岩壁。当前组件需要至少 40×32px 的支承范围，留下上层岩顶以及下层平台；南向退台要容纳正面岩壁和中间台面。形态计算先延续图外岩层再裁出地图，不能仅夹取最终结果，否则靠边的上层可能消失。窄隔墙保持原占地，通道、水域和碰撞独立验证；[分层前后实机](../../../../firered/docs/images/johto-well-rock-terraces.png)。
- 井下水岸由 `CaveWaterBrush` 导入 General 的原生岸壁、内角和水下阴影，根据正交与对角邻接选择 8×8 组件。静态瓦片从原始文件重新导入并去重；动画条目保留原生硬件索引，不能将某帧截图烘焙为静态瓦片。专用 `well` 的调色板 6 恢复原生阴影色，不能照搬室外屋顶色。南侧接岩台时由相邻岩顶遮住水面；接平地时使用翻转的原生岸壁前景闭合南岸，水面底层保持原生方向和动画索引。岩台贴水时去掉侧壁边缘的碎石底色，让动态水面露出；不得影响干地侧或复制外圈像素掩盖接缝。
- `coast(direction)` 指定的是水面方向：封闭池塘的左岸用 `right`、上岸用 `down`；岛屿边缘朝外。检查四岸与角落的实际水陆像素，不能只看岸线是否存在。湖内新放的岛屿需单独补岸线。
- 当前木门为右侧铰链、16×32 三帧开合素材。这是现有木门的实现，不是所有后续门的统一规格。
- 使用 `rooms` 瓦片集的新绘室内注册为室内；不要用瓦片集判断是否室外。当前 `public_room` 底部出口使用 `0x65` 行为，楼梯使用 `0x61`；检查进入、离开和楼梯两端的可达性。室内夜间色调依据地图类型判断。

## 生成与定向检查

修改生成源后：

```bash
cd firered
python3 tools/build_johto_maps.py
python3 tools/build_johto_maps.py --check
```

按改动选择现有测试，测试名和过滤结果以当前代码为准；确认实际运行了测试。

| 改动 | 现有测试筛选示例 |
| --- | --- |
| 建筑前方切头 | `cargo test -p firered-app johto_building_fronts` |
| 路牌遮挡、阻挡与读牌 | `cargo test -p firered-app johto_sign_fronts` |
| 草丛遮挡或花丛通行 | `cargo test -p firered-app johto_tall_grass`、`cargo test -p firered-app johto_flower_beds` |
| 道路、花坛及池塘边的过渡 | `cargo test -p firered-data johto_roads_blend`、`cargo test -p firered-data johto_pond` |
| 森林拼接、图外接缝与海岸 | `cargo test -p firered-data johto_forest`、`cargo test -p firered-data johto_connected_surroundings`、`cargo test -p firered-data johto_cherrygrove_sea` |
| 可见树间通路与民居侧边行走 | `cargo test -p firered-app johto_southeast_crown_path`、`cargo test -p firered-app johto_neighbor_house` |
| 门资源与进出动画 | `cargo test -p firered-data johto_wooden_doors`、`cargo test -p firered-data johto_doors_resolve`、`cargo test -p firered-app johto_every_door` |
| 桥阶、柱子、瓦片重排 | `cargo test -p firered-data johto_bridge_steps`、`cargo test -p firered-app johto_landmark_walkways`、`cargo test -p firered-data johto_repacked_tiles` |

涉及多类行为或新增地图时，可运行两个包的 `johto` 测试集。纯素材调整通常使用生成一致性检查与实际画面验证即可；不要为固定色值添加脆弱测试。

## 实际画面与边缘巡检

先构建原生截图程序，随后从需要的位置取景：

```bash
cd firered
cargo build -p firered-app
target/debug/firered-app --map Johto_NewBarkTown --spawn=12,1 --frames 120 --screenshot /tmp/johto-north.png
target/debug/firered-app --map Johto_NewBarkTown --spawn=8,9 --hold up --frames 120 --screenshot /tmp/johto-sign.png
target/debug/firered-app --map Johto_NewBarkTown --spawn=16,9 --frames 120 --screenshot /tmp/johto-pond.png
```

北侧取景检查森林收口；路牌取景检查前方人物；池塘取景检查右岸。新问题选择对应坐标，不机械地重跑所有示例。

修改整片森林、岸线或连接规则时，运行现有六张地图的完整边缘取景：

```bash
cd firered
python3 tools/render_johto_edges.py --output /tmp/johto-edge-audit
```

工具当前生成 107 个实际渲染视角及七张汇总图，包含桧皮镇的 14 个取景；长地图的东西边按高度增加样本。查看汇总图，必要时打开单张检查。部分取景点刻意位于不可行走的树内或水面，不能将这种截图当作通路可达的证明；行走需另行验证。新增地图时扩展工具中的地图与取景样本。

桧皮镇使用 `python3 firered/tools/render_johto_azalea.py` 生成城镇、四间自绘室内和井下 B1F 的完整引擎图，以及城镇、道馆、钢铁先生家的原版布局对照。新地点需要边界森林时，可在 `forest_fill` 指定连续区域；区域不能只覆盖某棵独立树的树根，须覆盖整棵树或调整其位置。

调整塔、桥阶和洞口时，运行 `python3 tools/render_johto_landmarks.py`，查看生成的
`/tmp/johto-landmarks-review/johto-landmarks-v2-comparison.png`。实际画面固定使用整数倍放大，
洞口行以现有 Gen3 岩山隧道入口为尺度参考。塔内还需检查 `johto-crystal-tower-layout-comparison.png`
的三层全图；工具按引擎输出的镜头坐标拼合重叠视角，并检查每个像素都有覆盖。
布局变化后必须更新可行走的取景坐标，避免截图人物站在新围栏或镂空区。变更确认的原画后同步更新取景与对照范围。

## 本地预览与连接拒绝

从仓库根目录执行：

```bash
make -C firered/crates/firered-web serve
```

服务已运行时，仅重新构建并刷新：

```bash
make -C firered/crates/firered-web debug
```

入口为 <http://127.0.0.1:8080/?mode=johto>。提供链接前检查页面、`firered_web.js` 与 `firered_web_bg.wasm` 能正常读取且对应最新构建；请求 localhost 时避免被环境代理转发。

遇到连接拒绝，先检查 8080 是否监听，再检查服务日志。启动时使用能保持运行的后台进程或已有服务管理器；不要启动第二个占用相同端口的实例。此前本机使用的用户级服务名为 `open-pokefirered-dev.service`，使用前先检查其是否存在及启动命令是否仍指向当前仓库。它是环境状态，不是其他机器必备的依赖。

浏览器工具可用时检查实际加载、画面和键盘响应；不可用时分别报告已完成的原生截图、交互测试和 HTTP 验证，不宣称完成浏览器操作。


网页城都验收位置由 `JohtoDemo::review_checkpoint` / `restore_review_checkpoint` 提供，
web shell 保存在独立的 `firered.johto.review.v1`。只记录完成移动后的地图、格子、朝向和昼夜，
恢复时校验地图白名单，并避开新版碰撞、NPC 和传送口；不要调用火红正式存档覆盖验收位置。

桔梗道馆以 `source_maps/violet-gym-crystal.json` 的折返通路为准，横向面对通道的训练家从侧面调查。
塔外观为 7×11 格，门位于桔梗市 `(23,10)`，桥从第 11 行接到原有第 14 行石阶；
塔变高时保持门、檐口瓦片尺度，检查岛岸、前景和往返落点。
