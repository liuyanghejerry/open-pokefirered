# Studio 本机 Codex 内置生图验收

入口：本地 Studio 的图像方案 → “通过本机 Codex 生成这些草稿” → 图像草稿库 → 像素精修。

`report.json` 只证明此入口的实现与验收，不代表整个游戏制作能力完成。`final-ui/` 包含真实生图任务、透明原图、草稿库和手工精修截图；原始模型名未知，不虚构。`live-ui-verified/` 是修正目录选择前的成功流程，用于保留诊断历史；最终以 `final-ui/` 为准。`main-smoke.json` 为本地8081只读入口验证，未在正式项目发起生图。

后端测试：

```bash
TMPDIR="$PWD/firered/target/test-tmp" PYTHONPATH=firered/tools python3 -m unittest test_studio_codex_images test_studio_assistant test_studio_assistant_repair
```

真实模型验收（消耗 Codex 额度，输出目录必须不存在）：

```bash
TMPDIR="$PWD/firered/target/test-tmp" PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright python3 firered/tools/check_studio_assistant_focus_browser.py --output firered/examples/studio-codex-imagegen/new-live-run --browser-script test_studio_codex_imagegen_browser.cjs --plan firered/examples/studio-codex-imagegen/plan.json
```

不会自动改走 Images API。模型输出只是原始草稿，用户仍掌控裁帧、改色、逐像素调整、保存和绑定。
