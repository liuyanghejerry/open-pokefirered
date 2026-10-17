# 真实 AI 地图自动脚本提案

Codex任务 `5dd1576cd68f4af29b8e225218f42ebf`。prompt/context/job/proposal均保留；模型原始方案未手工修改。创建8×8测试房间、五个变量与四个回调脚本。房间仅用来验收逻辑，非完成美术的游戏地图。

- `runtime/report.json`：共享校验、隔离保存、原生构建和实际游戏场景通过。首次载入load/resume计数1，逐帧条件只触发一次；生成存档读回后enter为1、load/resume为2、frame/once仍为1。源资源哈希不变，不访问玩家存档。
- 浏览器测试将该原始方案写入独立浏览器测试草稿，通过编辑器的脚本预览入口运行当前WASM；这是草稿执行验证，不声称测试了助手历史列表的应用按钮。
- `test_studio_ai_map_callbacks_browser.cjs` 选择transition作为显式预览入口，所以ENTER应为2（自动初始化1次、显式预览1次），LOAD/RESUME/FRAME/ONCE为1。覆盖即时及条件回调的链接名称映射。浏览器0保存请求。
- `runtime/scenario-005.png`和`preview.png`已目视检查；像素图为单一测试地面，不作为完整地图美术验收。

仍缺：有等待指令的立即阶段语义、所有进出场景/战斗返回组合、条件顺序与变量比较的端到端用例、脚本及变量改名迁移。本批证据不证明整个编辑器或全游戏已完成。
