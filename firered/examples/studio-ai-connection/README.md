# 当前工作树的 Codex 接入验收

2026-10-14 在 `faef/open-pokefirered` 工作树调用实际 `studio_assistant.start`，
使用本机 Codex 登录、只读沙箱与结构化输出。任务要求读取 `species:1` 并返回空操作列表。
`read-only-result.json` 是实际返回结果，不是模拟响应：BULBASAUR，基础 HP 45，
后端提案校验成功。另行运行内容读取 CLI 确认该数值。未保存游戏内容。

恢复行为由 `tools/test_studio_assistant_recovery_browser.cjs` 使用真实前端模块与
模拟传输验证：临时请求失败后查询同一任务、刷新恢复、完成提案不自动应用、
取消后终止、服务明确返回未知任务时清除句柄并保留草稿。测试不调用模型。

```sh
PYTHONPATH=firered/tools python3 -m unittest test_studio_assistant
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright \
  node firered/tools/test_studio_assistant_recovery_browser.cjs
```

这份证据只证明读取和提案通路，以及列出的恢复行为；不代表全部游戏内容已可新增、
所有提案已通过保存与试玩验证，或 ImageGen 服务已经配置。后端任务仍在内存中，
服务重启无法继续该任务；已保存的图像草稿不受影响。
