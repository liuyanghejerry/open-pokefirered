# 地形与建筑组件制作参考

用户于 2026-10-10 提供两段 ranbla（@ranbpa0）的 Pokémon Paint 演示。
以下记录来自实际视频画面；视频用于研究制作方法，不作为《水晶》地图布局证据。

| 来源 | 画面可见的操作 | 留存取景 |
| --- | --- | --- |
| [Procedurally generated Pokemon town tools](https://x.com/ranbpa0/status/2106997955387604993/video/1) | 笔刷清出林间空地，放置房屋，拖动尺寸控制点，分别调整屋顶、墙面、墙基、柱、门及门框等属性，铺路并接桥。 | [建筑组件面板，约 18 秒](pokemon-paint-building-components.png) |
| [What tools do you need to make your dream Pokémon game?](https://x.com/ranbpa0/status/2105949491581108579/video/1) | 地形笔刷修改岩层、水面和道路时，相邻边缘随轮廓更新；树、人物、路牌与桥按物件放置。水池使用连续岸壁与水下暗边。 | [水池与岩层，约 18 秒](pokemon-paint-terrain-components.png) |

原 X 页面未由网页读取工具成功加载；通过公开的帖子元数据找到 `video.twimg.com` 视频后抽帧检查。这里只记录可见功能，不据此判断后台算法、AI 参与方式或工具是否开源。

## 在本项目采用

1. 以原版布局建立地形语义：岩顶、低处地面、水域与通路分别记录；碰撞是独立结果。
2. 优先使用完整的原生 Gen3 素材族，记录组件来源、方向、调色板和动画约束。缺少某种边缘时先补齐素材族，不能用随机纹理填补。
3. 用正交与对角邻接选择直段、转角和凸出端点；水域变化时同时更新岸线、阴影及相邻岩台。
4. 先验证小样，再铺整图。实机检查直岸、凹角、岩水接触、南侧遮挡和多帧动画，然后检查通路。
5. 建筑采用一致尺度的屋顶、墙体、门窗和墙基组件；原画负责方向，最终验收依靠带人物的引擎渲染。

本次先应用于呆呆兽之井 B1F。`johto_water_brush.py` 从 FireRed General 导入 288、289、291、296、298、299、304、305 号元瓦片的组件；`johto_cave_art.py` 处理相邻岩台与动态水面的叠层。南岸由抬高的岩台收口，尚未覆盖平地南岸这一组件族，生成器对此显式报错。现有室外地图和建筑没有因此批量重画，也没有新增可视化编辑器。

当前证据：[反馈截图](slowpoke-well-water-review-user.png)、[修复前后实机对照](../../images/johto-well-water-comparison.png)、[井下全图](../../images/johto-slowpoke-well.png)。

## 岩层结构补充

用户随后指出，洞穴还需要层叠岩层。另取本项目原生 `MtMoon_1F` 在 `(6,3)` 的[引擎画面](gen3-cave-tiering-reference.png)核对岩壁像素和层次；它是 Gen3 材质与高差参考，不作为井下几何依据。

`johto_rock_terraces.py` 在原有岩层范围内建立退后的上层，保留下层台面。较厚外围和中央岩台形成两级结构，窄隔墙不扩大；上层沿用原生洞穴 648–650、656–658、664–666 的岩顶和侧壁像素。小于组件支承要求的上层突出部不生成；形态计算包含图外连续岩层。见[前后对比](../../images/johto-well-rock-terraces.png)与[带人物的实机取景](../../images/johto-well-rock-gameplay.png)。
