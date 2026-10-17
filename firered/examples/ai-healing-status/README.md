# AI 条件回复样例

真实 Codex 任务 `9d5e87d0dd624771a76256159b2ef453` 创建两项内容：中毒低血量时回合末回复的特性，以及灼伤低血量受击后回复并消耗的携带道具；道具仍可主动回复 20 HP。

`request.json` 为原始请求，`proposal.json` 为未经修改的模型方案。`runtime-report.json` 记录共享校验、临时工程保存、原生构建及三项实际运行测试；`browser-results.json` 和 `editor-preview.png` 对应历史任务应用、表单、刷新及撤销重做。

复验浏览器使用 `STUDIO_HEAL_JOB_ID` 与 `test_studio_ai_healing_status_browser.cjs`。运行复验使用 `check_studio_proposal_runtime.py --proposal firered/examples/ai-healing-status/proposal.json --output 新的临时目录 --healing-status-probe`。模型不会重新调用，保存仅发生在临时工程。

测试比较相同战斗输入下健康、中毒和灼伤的结果，并检查双打健康邻位不误触发。普通用药通过实际用药函数验证，未走背包菜单；不代表全章节、所有受击时机或历史存档兼容验收。
