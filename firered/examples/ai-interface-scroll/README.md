# AI 滚动菜单样例

真实 Codex 任务 `73ab55204130466989e3a6a3a41e1134` 生成 `proposal.json`，包含20项自定义菜单和调用脚本，原始提案未经改写，没有调用 ImageGen。

菜单显示5行，从 OPTION 18 开始。OPTION 19 依赖未解锁标记，方向键会跳过它并循环到 OPTION 0。选择 OPTION 18 返回18并设置任务标记；选择 OPTION 0 返回0；B取消返回127。

真实网页已验证正式后端校验、刷新恢复同一任务、两项应用、载入表单、实际WASM预览三条返回路径和整组撤销。没有保存到用户游戏内容。

`runtime-proposal.json` 只在原始提案末尾追加明确的测试NPC入口（PalletTown 8,9），这项不是模型生成。`playthrough.json` 从8,10开始，以普通按键验证NPC交互、取消、循环选择、接受和任务标记存读档。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-interface-scroll/runtime-proposal.json \
  --scenario firered/examples/ai-interface-scroll/playthrough.json \
  --output /tmp/studio-ai-scroll-check
```

输出目录须不存在。本例覆盖滚动菜单与脚本联动，不能代替完整游戏或通用UI验收。

隔离保存、正式引擎构建和普通NPC输入场景已通过，见 `runtime-check.json` 和 `runtime-trace.json`。取消127、跳过禁用项后返回0、接受18及任务标记JSON存读档均验证通过；原项目资产摘要保持不变。`runtime-menu.png` 来自正式构建。
