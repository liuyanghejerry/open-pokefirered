# 区域编辑器 AI 附图验收

区域总览和玩家地区大地图均可在助手勾选“附上当前画面”。图像和区域数据一起交给模型，返回定向工具方案，由用户应用、撤销或保存。

`live-ui/` 是两次实际 Codex 图像请求：读取含未保存 NPC 图片的地图总览后使用 region.place；读取20×15大地图后使用 world.paint。两者均验证整组应用和撤销、保留手工名称和无关草稿，没有保存正式内容。截图中的黄色块是刻意设置的诊断 NPC。`main-ui/` 在本地8081回放上述真实模型结果，没有新模型调用或正式写入。

`guards.json` 使用真实浏览器和受控缩略图延迟，验证等候完整图像、视口或关联事件变化时拒绝旧图、加载失败时拒绝占位图，以及大地图地点选择框。`backend-final.log` 包含24项后端及助手回归测试。`cache-regression.log` 验证旧缩略图晚到时不会覆盖新图。

复现后端：

```bash
TMPDIR="$PWD/firered/target/test-tmp" PYTHONPATH=firered/tools python3 -m unittest test_studio_region_visuals test_studio_editor_visuals test_studio_assistant_visuals test_studio_assistant test_studio_assistant_repair
```

复现真实模型验收（输出目录必须不存在，消耗 Codex 额度）：

```bash
TMPDIR="$PWD/firered/target/test-tmp" PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright python3 firered/tools/check_studio_assistant_focus_browser.py --output firered/examples/studio-region-visuals/new-live-run --browser-script test_studio_region_visuals_browser.cjs --plan firered/examples/studio-region-visuals/plan.json
```

此报告只证明当前区域附图功能；完整游戏制作目标仍未完成。
