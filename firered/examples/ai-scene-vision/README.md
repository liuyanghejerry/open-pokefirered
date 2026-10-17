# Codex 实际场景图片诊断

真实任务 `15c5415cbb7a4c259ec807a27d0a0cd8` 完成，退出码0；原样返回空修改方案并通过共享校验。

输入由浏览器正常启动草稿场景、按Start打开菜单、定位第60帧，再按编辑器“生成修改方案”捕获。浏览器专项先拦截请求验证截图与当前canvas.toDataURL逐字节相同，再将这份请求原样交给真实服务（仅替换为只读视觉审阅提示）。没有伪造游戏画面或运行状态。

- `request.json`：实际浏览器上下文，含240×160原始PNG、运行状态和脚本来源。
- `observed-scene.png` / `attachments.json`：最近邻三倍附件及来源/帧号/过期标记/SHA256，重新生成后的散列与真实任务一致。
- `job.json` / `proposal.json`：真实任务终态和未修改的模型结果。模型识别红顶房屋、人物位置、右侧五个菜单选项、箭头和底部说明，并正确区分单帧预览与完整试玩。
- `browser-results.json` / `editor-review.png`：任务历史恢复和附图来源说明的实际浏览器验收，没有再次调用模型或保存项目。

助手只向模型图片通道发送截图；base64不混入文字提示。服务拒绝PNG格式/尺寸/帧号不匹配、错误场景和缺失版本状态。草稿变化后的截图保留为历史诊断证据并标记过期；关闭或替换预览会移除旧观测。该能力覆盖实际预览中的地图、NPC、菜单和战斗画面，不等于地图编辑画布自动附图或完整游戏验收。

复现：

```sh
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_scene_context_browser.cjs
STUDIO_SCENE_VISION_JOB_ID=15c5415cbb7a4c259ec807a27d0a0cd8 PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_ai_scene_vision_browser.cjs
```
