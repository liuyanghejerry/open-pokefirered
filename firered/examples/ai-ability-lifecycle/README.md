# AI 自制特性生命周期样例

真实 Codex 任务 `38ab764fa8404d55a3eb2ee48f5d22f1` 生成了五项关联操作：
创建雨天伤害特性、创建引用它的物种、复制特性、重命名原特性、删除原特性并替换为副本。
`proposal.json` 保留原始模型提案，没有手工修改物种引用或规则。来源、用量和摘要见 `provenance.json`。

浏览器验证了任务刷新恢复、真实后端校验、整组应用、最终物种引用和规则字段、整组撤销。
`editor-preview.png` 为实际应用后的画面。测试不保存源项目内容。

隔离验收对原始提案调用正式保存工具，再构建真实引擎。`playthrough.json` 检查
新物种特性为 `STUDIO_AI_LIFECYCLE_KEEP`，保存重载后仍一致；这是只读断言，
不会修改运行中的特性。报告及状态轨迹见 `runtime-check.json`、`runtime-trace.json`。
源项目资产哈希保持一致，没有读取或修改用户存档。

复现命令（输出目录必须不存在）：

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_proposal_runtime.py \
  --proposal firered/examples/ai-ability-lifecycle/proposal.json \
  --scenario firered/examples/ai-ability-lifecycle/playthrough.json \
  --output /tmp/ai-ability-lifecycle-check
```

本样例验证 AI 跨资源生命周期方案及其构建结果，不代表完整章节或任意游戏规则已完成。
旧标识存档迁移、天气增伤和原生替代效果由独立的 `check_studio_authoring_runtime.py`
集成测试覆盖；本样例的场景只检查新物种与重载后的特性身份。没有 ImageGen 调用。
