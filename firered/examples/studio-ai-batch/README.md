# 实际 Codex 批量创作到引擎执行

通过真实 `studio_assistant.start` 和本机 Codex 登录调用模型，得到 10 个操作、6 个内容草稿：两张地图、对话文本/脚本、NPC、背景交互、条件踩格事件、传送图块和双向出口。`assistant-result.json` 保留实际模型输出及后端预览结果，不是模拟响应。

这份输出的 `plan` 未经手工改写，直接交给隔离保存与引擎测试。`report.json` 为实际运行报告，验证 NPC 对话、背景按键交互、未满足/满足变量条件时的踩格行为，以及两端传送往返。`npc.png` 和 `house.png` 已目视检查。游戏源资产未改变，不使用用户存档。

复现（各输出目录必须不存在，第一条需要本机 Codex 登录并消耗模型用量）：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_assistant_batch.py --output firered/target/ai-plan-check
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_dialogue_runtime.py \
  --ai-plan firered/target/ai-plan-check/result.json --output firered/target/ai-play-check
```

第一阶段检查 `assets/editor`、`assets/text`、`assets/scripts` 的内容哈希未变；第二阶段使用临时资产副本保存、编译和执行。试玩测试针对上述固定验收任务，不代表任意 AI 方案都能运行，也不验证 ImageGen 配置或完整游戏新增能力。截图展示功能测试地图，不是完成美术设计的关卡。
