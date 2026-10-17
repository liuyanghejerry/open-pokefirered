# 玉虹游戏厅 ROM 元数据与默认 warp 到达流程

基准为用户提供的 BPRE rev0 ROM（SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`），地图 `CeladonCity_GameCorner`，南出口 `(9,13)`，玉虹市目标门 `(34,21)`，原版出门动作结束位置 `(34,22)`。证据位于 `assets/recreation-game-corner-rom/`，验收详情与文件摘要见 `acceptance.json`。

## ROM 核对

`extract_rom.py` 用唯一匹配的原地图 block 数据定位 ROM MapLayout，经指针链接读取 MapHeader、MapEvents、warp 数组，并验证 group 10 / map 14 的实际 group table 引用。原 ROM 南侧三条 warp 是 x=9/10/11、y=13；当前运行时一致。只读 decomp 参考的 x=10/11/12 与这份 ROM 不一致，不能据此修改运行时坐标。本批没有修改地图元数据。

## 原版与 Linux 路线

`native_probe.lua` 读取受保护的 Pallet 存档，在独立 ROM 副本的 RAM 中复制 Pallet 的事件头及 warp 数组，仅将一条 Pallet 门目标改为游戏厅。之后用正常按键进游戏厅、从原出口出门、从原玉虹市门返回。游戏厅和玉虹市原 ROM 的事件、图块与 warp 保持不变。不能将这一准备流程当成原版自然主线通关。

原版 SaveBlock1 在传送时会重定位，探针必须重新读取指针。前两次错误断言及截图留在 `initial-native/` 和 `second-native/`。最终原版观察：游戏厅到达 `(9,13)`；玉虹市出门动作结束 `(34,22)`；正常 Up 返回游戏厅。

Linux 使用自然 m10c 的私有副本，仅 debug 准备游戏厅 `(9,12)`，后续实际按键出门、返回、走至室内、START/B。初次实际出门停在 `(34,21)`，对应生产缺口，保留 `initial-linux/`。修复不降低期望坐标。

## 实现范围

Door 和 Fade 出发路径在实际地图切换后按到达地块选择默认到达任务。建筑门隐藏玩家、冻结对象和操作，25 次回调后开门、等待开门结束、通过共用 held movement 执行 normal down，第14次走路阶段回调启动关门，等待移动、门、淡入和向外 wipe 完成，再清 finished held 状态、解冻和解锁。洞口等待淡入和天气后沿朝向执行 normal held walk；普通箭头到达不自动走一步。Fall、Stairs 和 Escalator 保持各自的专用到达 owner。

默认到达淡入使用现有 `PaletteFade` 的双 bank 调度及 active finishing tail，不再把固定16帧作为解锁条件；向外 wipe 在软件 framebuffer 中按原窗口边界扩展。打开的 scene door 在动画任务结束后保持最后一帧，直到关闭。

这不是完整 GBA 调度或 GPU 仿真证明：当前场地最终 framebuffer 仍用统一淡入系数，未证明 BG/OBJ 每帧独立颜色、原 Task 优先级及所有天气状态完全等价。Directional stair 的默认 callback、所有 warp/special producer、滑动门的 sound type、全部 map preview/QL playback header 仍需继续对齐和验收。

## 画面检查

`comparison.png`：左原版、右当前 Linux；三行依次为玉虹市出门结束、游戏厅 `(9,12)` 朝上、游戏厅返回出口格。`comparison-2x-detail.png` 是最近邻2倍图。正常图和细节已实际打开检查，地图布局、材质拼接、角色定位一致；不同时间点 NPC 动作不作逐像素相等断言。

验证结果以 `acceptance.json` 为准。网页检查只证明 wasm 编译，不证明浏览器实际操作或正式 Pages 已发布。没有提交或部署，没有修改用户原始 ROM 与受保护存档。
