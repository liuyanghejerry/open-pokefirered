# AI 训练师生命周期样例

真实 Codex 任务 `d7738b2fddca496a815e4c1f4b5008ab` 生成六项共享事务操作：复制训练师、复制测试副本、新建对话、新建战斗脚本、改名训练师、删除测试副本。`proposal.json` 是未改写的原始提案；初始脚本使用 OLD 标识，由工具迁移至 FINAL。

`content.firered.json` 是共享工具导出的可导入内容包，包含基础项目指纹。它没有 NPC 或地图绑定，不是一段完整章节。删除策略只针对同组创建的 SPARE 副本；导入只进入草稿，保存和构建后才改变项目。

## 验证

- 浏览器从真实任务历史恢复，六项整组应用、训练师字段、旧候选移除、脚本引用迁移、草稿引用查询、正式校验、刷新和撤销重做通过；测试拦截并确认零生成/保存请求。
- 原始提案经共享工具隔离保存并构建实际引擎，检查模板队伍、改名脚本进入战斗、旧胜利与再战记录迁移、副本进度清理及再次JSON存读档。
- `runtime-report.json` 记录原始提案摘要和 `source_assets_unchanged:true`。未读写真实玩家存档。
- 验收只证明该样例与当前JSON存档场景，不代表全部历史存档、完整章节、美术或全部编辑器能力完成。没有 ImageGen 调用。

复现（输出目录须不存在）：

```sh
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/ai-trainer-lifecycle/proposal.json --trainer-lifecycle-probe --output /tmp/studio-ai-trainer-check-new
STUDIO_TRAINER_JOB_ID=d7738b2fddca496a815e4c1f4b5008ab PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_ai_trainer_lifecycle_browser.cjs
```

浏览器复现需要当前本地服务保留该任务；运行测试不重新请求模型。模型用量及原始提示词见 `provenance.json`。
