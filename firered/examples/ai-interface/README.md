# AI 交互界面验收样例

`proposal.json` 保留真实 Codex 任务 `c05ad386b9a64b0d9e375c0b23d1307f` 的原始提案：8×8 索引像素徽章、双按钮界面和分支脚本。徽章由 Codex 输出像素数据，未调用 ImageGen。

浏览器已验证同一任务刷新恢复、三项成组应用、准确橙色图片像素、接受返回 42 并设置任务标记、取消返回 127，以及整组撤销。测试未保存到真实游戏。

`runtime-proposal.json` 在原始提案后追加测试用 NPC 绑定；这项是验收夹具，不是模型生成内容。NPC 位于 PalletTown (8,9)，玩家从 (8,10) 开始，通过普通 A/B/方向输入验证取消、稍后、接受三条路径，最后保存读档检查任务标记。`playthrough.json` 只操作输入和读取断言，不直接执行脚本或设置任务结果。

运行隔离保存和构建验收（输出目录必须不存在）：

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-interface/runtime-proposal.json \
  --scenario firered/examples/ai-interface/playthrough.json \
  --output /tmp/studio-ai-interface-runtime
```

此样例只证明这些指定交互，不代表完整 UI 系统或全部游戏编辑能力已经完成。

本轮隔离验收已通过：见 `runtime-check.json` 和 `runtime-interface.png`。三种选择返回值、任务标记、界面期间玩家位置及接受后的读档持久化均通过；原项目资产摘要保持不变。
