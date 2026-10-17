# AI 条件交互界面样例

真实 Codex 任务 `e8076e5d6d8640c4b2a0610657cd7c43` 生成了 `proposal.json`：索引像素徽章、三按钮自定义界面、条件剧情脚本。没有调用 ImageGen。

ACCEPT 依赖 `FLAG_STUDIO_AI_READY`，BONUS 依赖 `VAR_STUDIO_AI_PROGRESS >= 3`，OPEN 始终可选。初次打开只有 OPEN 可选；选择后脚本设置标记和变量并再次打开，此时 ACCEPT 返回 42 并设置接受标记，BONUS 返回 21，取消返回 127。

真实浏览器已验证刷新恢复、正式提案校验、三项成组应用、精确徽章像素、锁定导航、解锁及分支、取消和整组撤销。没有将测试提案保存到用户项目。

`runtime-proposal.json` 在原始提案末尾追加一个明确的测试用 NPC 绑定（PalletTown 8,9），这项不是模型生成。`playthrough.json` 从 8,10 面向 NPC 开始，以普通按键验证三个分支及接受后读档。它不直接执行脚本或设置结果。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-interface-conditions/runtime-proposal.json \
  --scenario firered/examples/ai-interface-conditions/playthrough.json \
  --output /tmp/studio-ai-conditions-check
```

输出目录需不存在。本例只覆盖指定条件菜单，不能代替完整游戏验收。

隔离保存/编译/实际输入场景已通过，见 `runtime-check.json`。三条分支、每次打开重新计算条件、接受标记读档持久化和原资产摘要不变均已验证；两张 runtime 图片来自正式构建。
