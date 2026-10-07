# 城都实现与验证

以下路径与命令针对 open-pokefirered 仓库。命令默认从仓库根目录执行；带 `cd firered` 的代码块在该子目录执行。实现改变后，以实际代码和最新 AGENTS.md 为准。

## 修改入口

| 任务 | 入口 |
| --- | --- |
| 布局、素材、调色板、地形过渡、森林、门帧 | `firered/tools/build_johto_maps.py` |
| 生成的地图、瓦片、调色板、门动画 | `firered/assets/johto/` |
| 生成的地图与门动画注册表 | `firered/crates/firered-data/src/johto_maps_gen.rs`、`johto_doors_gen.rs` |
| 独立试玩与共享行走、交互接入 | `firered/crates/firered-app/src/johto.rs` |
| 素材、岸线、连接与边界回归 | `firered/crates/firered-data/src/johto_map_tests.rs` |
| 人物遮挡、行走、门与交互回归 | `firered/crates/firered-app/src/johto_tests.rs` |
| 实际引擎边缘截图 | `firered/tools/render_johto_edges.py` |

功能范围、运行入口和历史画面见 [城都 MVP 说明](../../../../firered/docs/johto-mvp.md)。历史截图是取景与故障案例，验收新修改时需重新生成对应画面。

## 容易遗漏的实现约束

- 素材使用 8×8 硬件瓦片、16×16 元瓦片与索引调色板。`Tileset.tile` 检查硬件瓦片预算，保留去重与预算检查。
- 原生树木、草丛和部分花叶共用调色板 0；改树叶色阶会影响共享颜色。调色板 10 的岸线与路牌使用不同色段，修改前检查实际索引。其他调色板的分工查看 `Tileset.__init__`。
- `covered=True` 在此生成器中将物件放在前方人物下层；名称不能代替实际渲染验证。房屋按屋顶与立面分段，树冠与树根也有不同处理。
- `TREE` 描述独立树的 2×3 组合；密林的 `Map.finish_forest` 采用 Pallet Town 的 2×2 重复组合。不要把两者的行距与收口规则混用。
- `finish_outdoors` 当前先按西至东组合吉花市、29 号道路、若叶镇，再生成森林和过渡。新增南北连接时需扩展世界坐标组合方式，不能直接套用当前水平排列。
- 当前 `BORDER_PAD = 16`，每张地图保存周围场景，沿用可变尺寸 `border.bin` 格式。边界修复同时检查地图内部与图外，避免内部正确、镜头一靠边就露馅。
- `Tileset.on_ground` 把已完成过渡的地面放在装饰下。跳台、花朵、草丛的行为与动画属性需要在换图时保留。
- 当前木门为右侧铰链、16×32 三帧开合素材。这是现有木门的实现，不是所有后续门的统一规格。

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

修改整片森林、岸线或连接规则时，运行现有三张地图的完整边缘取景：

```bash
cd firered
python3 tools/render_johto_edges.py --output /tmp/johto-edge-audit
```

工具当前生成 43 个实际渲染视角及三张汇总图。查看汇总图，必要时打开单张检查。部分取景点刻意位于不可行走的树内或水面，不能将这种截图当作通路可达的证明；行走需另行验证。新增地图时扩展工具中的地图与取景样本。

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
