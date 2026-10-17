# 真实 Codex 赠蛋 NPC 联合验收

真实 Studio 助手任务：`21c765810b174c769d2cdef4ff63a785`。请求、回执和终态保存在本目录；`proposal.json` 是原始模型方案，未人工修改。七项内容操作包含状态、四段文本、脚本和 PalletTown 事件追加，所有原有事件和地图保持不变。

`chapter.firered.json` 可通过编辑器内容包导入。导入先成为可撤销草稿；这次验收没有保存进实际项目。内容包带当前基础文件指纹，未来基础内容变化时应重新预览，不能绕过冲突。

实际执行验收使用临时工程：通过正式内容工具保存模型原始方案，构建原生游戏，以普通 NPC 对话输入完成领取、关闭、JSON 存读档、重访；`party_eggs` 只读断言验证收到未孵化蛋。另一个满队场景验证拒绝、领取标记保持 false、无新增成员及读档。两份报告检查源项目资产不变；不改用户存档。

复现：

```sh
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/ai-gift-egg/proposal.json --scenario firered/examples/ai-gift-egg/playthrough.json --output /tmp/ai-egg-normal-new
python3 firered/tools/check_studio_proposal_runtime.py --proposal firered/examples/ai-gift-egg/proposal.json --scenario firered/examples/ai-gift-egg/playthrough-full.json --output /tmp/ai-egg-full-new
```

联合验收补齐 getpartysize 的表单和草稿场景支持，以及 PARTY_SIZE 条件常量。1/5/6 队员的草稿分支引擎测试通过；8项共享脚本校验、10项只读场景格式测试通过。新增 party_eggs 是验收观察，不能设置队伍或变更玩家存档。

首次请求使用非UUID幂等标识，被接口拒绝，未启动模型；改用有效UUID后仅启动一次真实Codex任务。首次内容包导出缺少revision，被拒绝；重新读取当前revision后导出并通过导入预览。第一轮截图处于逐字显示中，已将场景等待延长到240帧重新运行，以完整文字截图验收。没有调用ImageGen；本样例不代表完整编辑器或整款游戏验收完成。
