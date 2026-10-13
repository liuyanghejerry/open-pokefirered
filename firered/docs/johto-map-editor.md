# 本地地图工坊

启动 `make -C firered/crates/firered-web serve`，访问
<http://127.0.0.1:8080/editor/>。MVP 页面显示「游戏编辑器 · 本地」入口，进入 [FireRed Studio](firered-studio.md) 后选择「地图制作」。
这是本地开发工具，不随 GitHub Pages 发布；游戏本身仍可静态托管。
需要项目已有的 Python 3、Pillow、Rust/WASM 构建工具。

## 第一版支持的项目

- **呆呆兽之井 B1F**：20×18 地形，16px 地面、底层岩石、水域；8px 上层岩台。
  画笔、矩形、填充、吸管；自动生成退台后可手动调整；网格、阻挡、上层占地叠加。
  L 形、T 形、阶梯、斜接、小孔、图边和窄墙共七组样板，每组四方向，并排检查基层与叠层；保留旧规则以便对照。
- **桧皮镇房屋**：瓦片、屋脊、灰泥、木护墙、石墙基、窗、门、烟囱的索引像素编辑；
  16 色调色板、瓦片行距，三种建筑和 OW 人物同时预览。保留旧建筑对照。
  画布组件右键为透明色。门的尺寸、坐标及动画孔位保持固定。

素材面板提供六个地面选项（原生碎石的四种翻转变体，加上弧纹、斜纹地面）和
四种岩石道具（圆岩、裂岩、矮岩、碎裂岩堆），均带缩略图。道具独立存储在 `props`
图层，放置后阻挡行走；擦除道具保留地面。切换为岩层/水面会清除该格道具。旧 JSON
没有 `props` 时按空图层读取，不覆盖旧草稿。

上层默认用 48×32px 完整岩台笔刷，落点吸附到完整 16px 组件的网格。关闭该选项可逐格微调。原生岩壁需要
侧壁、岩顶和下层退台空间，过窄或无支承部分以红色标记，预览与导出共用修整后的轮廓；
源数据不自动改写。「修整过窄 / 无支承岩台」可接受该轮廓，也可撤销。修整只删去无法
容纳的部分，不填洞、不自动扩张到道路。基层使用四向加斜向邻接，内角不再遗漏；上层
轮廓使用完整 16px 组件（相对地形格偏移 8px，保留退台），不再逐像素裁剪或混合内角补片。

第一版不支持移动 NPC、出口、地图尺寸或任意建筑布局。水笔刷沿用当前完整素材族：
南岸需要岩层，不能直接接平地；不支持的水岸会报错，不能保存。上层岩石必须有底层
支承。井下出口、B2F 岩石、NPC 位置受保护，保存时检查 NPC 可达调查位置。

## 制作到试玩

1. 打开项目，先看右侧原作/参考稿，再编辑。一次拖动画笔作为一次撤销；
   `Ctrl+Z` 撤销、`Ctrl+Shift+Z` 重做。
2. 地形修改后按需要重新生成上层，检查转角样板和整图；建筑修改后检查三栋房屋。
3. **保存源文件**只写 `firered/assets/johto/editor/*.json`；
   **保存并更新试玩**先验证并导出地图，再构建本地 WASM。构建状态显示在下方。
4. 返回试玩并刷新，在游戏里检查人物比例、动画、实际碰撞与遮挡。
   游戏验收位置/存档不由编辑器改写。
5. 导出 JSON 可以备份或交给 CLI 重放。未保存草稿使用独立浏览器键
   `johto.map-editor.draft.v1.<项目>`；重新载入会明确询问是否丢弃当前草稿。
   多窗口保存使用内容哈希检查冲突，避免覆盖其他窗口的修改。

预览和游戏导出共用 `johto_cave_art.py`、`johto_rock_terraces.py`、
`johto_building_components.py`。编辑器是静态材质预览，NPC 用坐标标记显示；
水面动画、人物遮挡、门动画必须继续在引擎内验收。

## CLI（同一份项目和校验）

在仓库根目录：

```bash
python3 firered/tools/johto_map_editor.py preview --input firered/assets/johto/editor/azalea-houses.json --output /tmp/houses.png
python3 firered/tools/johto_map_editor.py validate --input /tmp/edited-project.json
python3 firered/tools/johto_map_editor.py import --input /tmp/edited-project.json
python3 firered/tools/johto_map_editor.py export
make -C firered/crates/firered-web debug
```

导出先在内存完成整批编译和瓦片预算检查，再逐文件替换产物；素材预算失败不会写入
半批地图。保存不会自动提交代码或发布远端。手工改 JSON 后也应通过上述校验/导入。

## 本次应用与验证

已通过工具导入并生成桧皮镇房屋组件和井下原生转角方案。屋顶错缝、窗台、分格木门、
烟囱顶盖、石墙基取代旧占位结构；上层岩台凹角使用月见山 667/668/675/676 原生组件。

- [建筑新旧组件对照](images/johto-editor-houses.png)
- [房屋实际引擎画面](images/johto-editor-house-game.png)
- [四方向双层转角样板](images/johto-editor-corners.png)
- [阶梯、斜接与小孔样板](images/johto-editor-boundaries.png)
- [新增原生素材](images/johto-editor-materials.png)
- [井下实际引擎画面](images/johto-editor-cave-game.png)

自动检查：后端预览/校验/保存冲突/HTTP、前端编辑与撤销草稿行为、资源确定性、井下
进出流程、房门动画和地图入口可达性。后续 [Studio 集成](firered-studio.md)已使用 Playwright 检查工坊嵌入与预览画面；
原工坊所有绘制工具的浏览器回归尚未覆盖。引擎截图与 HTTP/脚本行为检查不替代这项检查。

```bash
python3 -m unittest discover -s firered/tools -p test_johto_editor.py
node firered/tools/test_johto_editor_ui.cjs
python3 firered/tools/build_johto_maps.py --check
```


## 岩壁与水岸复查（2026-10-11）

原生火红月见山确实有独立单层岩体；它有完整岩顶和立面，不能用“单层”来解释本工具
此前过扁的墙状岩条。此前基层将侧壁压到 4px、正面保留 8px，比例失衡；本次改成
方向比例一致的紧凑基层。该基层是适配 Crystal 窄地形的派生组件，不宣称是原作未改动
的岩体。上层继续采用原尺寸的原生岩壁。

- 邻水岩格不再整格铺水底，水动画只出现在 WATER 格内。岩脚空隙由干燥地面承接。
- 上层完整组件从占地阶段对齐，不再在合成阶段按像素距离争抢或裁掉内角。
  自动生成与手工画笔使用相同网格；最小 48×32px 给两侧立面之间留出岩顶。
- 通过工具重新生成井下上层源数据，保留地形碰撞、NPC 与出口坐标。
- 新增测试：替换水动画瓦片后，所有岩格画面保持不变；8px 阶梯草稿修整后，
  内角必须由完整 16px 组件承接。十项后端测试（含 HTTP）、编辑行为测试、井下通行测试通过。
- 权限恢复后已重启 `open-pokefirered-dev.service`；实际 HTTP 预览无错误或警告，
  服务返回的 HTML、JS 与 WASM 均与最新本地构建逐字节一致。后续 Studio 集成已补验浏览器中的工坊预览。

参考与证据：

- [原生月见山单层岩体（引擎截图）](images/johto-native-single-tier.png)
- [阶梯与叠层的新旧规则对照（工具预览）](images/johto-rock-contact-comparison.png)
- [当前井下全图（工具预览）](images/johto-well-contact-full.png)
- [当前井下引擎画面](images/johto-editor-cave-game.png)

原生参考使用项目中的 `MtMoon_1F` 资产，其布局与洞穴 tileset 对应关系见
[pret/pokefirered 的 layouts.json](https://github.com/pret/pokefirered/blob/master/data/layouts/layouts.json)。
