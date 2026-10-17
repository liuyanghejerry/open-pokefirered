# AI 再战样例

真实编辑器 Codex 任务 `80fc8fdabd324e6e926a8ccae344601c` 的原始提案，未手工改写。包含七项创建：三名训练师（3/5/8级波波）、两段文本、一条再战链和一个再战脚本。

- `proposal.json`：模型原始输出。
- `content.firered.json`：通过共享校验、可在编辑器导入的内容包。
- `provenance.json`：任务、提示词、实际用量、原提案SHA256与验证范围。
- `editor-preview.png` / `browser-results.txt`：任务历史恢复、七项草稿、阶段显示、校验、刷新和整组撤销重做。
- `runtime-report.json` / `runtime-results.txt`：隔离保存与正式构建后的实际游戏测试。

运行验证：

```sh
python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-rematch/proposal.json \
  --rematch-probe --output /tmp/ai-rematch-new-report
```

测试读取共享工具正式保存的数据，以80级喷火龙通过实际战斗输入完成三场胜利：FIRST（5级）→ FINAL（8级）→ FINAL。检查胜利文本、基础训练师进度、其他训练师进度保持和每场JSON存读档。没有直接设定胜利或降低敌方HP。初始已胜、再战次数及每次就绪为测试夹具，通过脚本入口开战；该样例没有地图NPC绑定，不代表从初战、步行充能、背包使用VS SEEKER开始的完整流程，也不代表全游戏编辑能力验收。

所有保存发生在临时工程。浏览器只应用本机草稿；没有保存正式游戏数据、修改玩家存档、调用ImageGen或部署。第一次运行的测试实际通过，但逐帧日志打断结果行导致验收器拒绝；去掉成功测试的即时日志输出后，用同一原始提案完整重跑通过。
