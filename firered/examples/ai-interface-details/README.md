# AI 滚动菜单与选项说明

真实 Codex 任务 `605f5651774140ea968a2b0b1ed94f2a` 生成 `proposal.json`，包含20项/4行菜单、每项说明和剧情脚本。原始提案未经改写，没有调用 ImageGen。

初始选项18显示两行任务说明，选项0显示一行关闭说明。选项19未解锁，方向键跳过并循环到0。选择18设置任务标记，0直接返回，B取消返回127。

网页验证覆盖刷新恢复同一任务、共享后端校验、两项应用、表单加载、实际WASM预览选择和取消分支、详情准确像素及整组撤销。复测复用原任务，不重复调用模型。游戏内容保存接口被拦截。

`runtime-proposal.json` 在原始提案后仅追加测试NPC入口（PalletTown 8,9），不是模型生成内容。`playthrough.json` 使用普通NPC交互按键验证取消、循环选择、接受和任务标记存读档。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-interface-details/runtime-proposal.json \
  --scenario firered/examples/ai-interface-details/playthrough.json \
  --output /tmp/studio-ai-details-check
```

输出目录须不存在。本例仅证明这些菜单、说明和剧情能力，不代表完整游戏或任意UI组件均已验收。

正式工具隔离保存、引擎构建和实际游戏场景已通过，报告与轨迹见 runtime-check.json、runtime-trace.json。取消127、选择0、接受18与任务标记JSON存读档通过，原项目资产摘要保持。runtime-menu.png 为正式构建截图。
