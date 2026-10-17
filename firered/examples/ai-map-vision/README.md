# 地图画布视觉上下文验收

真实任务 `e18716ec751049a7af23e9c1110f4f5a`，退出0。`request.json` 来自真实浏览器地图画布上下文，仅替换只读审阅提示；`proposal.json` 是模型原样 plan，operations 为空。`job.json` 包含终态、共享校验结果、使用量和图片清单。

`observed-map.png` 从捕获请求经正式附件函数生成，SHA256 与实际任务附件一致。模型正确描述三栋建筑、三个初始人物和下方水域，明确区分编辑器辅助显示与运行时画面。没有保存或应用游戏修改，不代表 AI 已经修复地图或实际试玩。

26项 Python 渲染/助手/请求/指南回归通过。`browser-results.json` 验证普通地图的完整原始画布、叠加元数据、无存储修改、切页清除、新建项目洞穴，以及重算等待/失败时省略旧图和成功后恢复。`history-results.json` 验证真实任务历史、地图标识/尺寸/提交时标签和空提案；禁止再次调用模型或正式保存。两张编辑器截图已目视检查。

首次浏览器测试切换内容页后未等待异步载入，已有加载保护阻止请求；增加加载完成等待后通过，原地图上下文回归同步修复该测试等待。最终洞穴浏览器还覆盖模拟预览失败后的恢复。

复现：

```sh
PYTHONPATH=firered/tools python3 -m unittest test_studio_assistant_visuals test_studio_assistant test_studio_ai_requests test_studio_guide
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_map_vision_browser.cjs
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright STUDIO_MAP_VISION_JOB_ID=e18716ec751049a7af23e9c1110f4f5a node firered/tools/test_studio_ai_map_vision_browser.cjs
```

历史复现需要本机仍保留该任务。地图附件上限为每边4096原始像素及12000000字符PNG data URL；超限会说明未附图，不假装已完成目视检查。整组素材/地图批量视觉任务、网页ImageGen配置和完整游戏编辑能力仍需继续。
