# 当前编辑位置的真实 AI 验收

提示词不重复文本标识，模型根据 `editing` 定位当前对话，提交增量修改，同时保留其他草稿。

真实任务 `ba88e34e8ef9436b8775912d5ac9f801` 退出码 0，共享校验通过。`request.json`、`proposal.json`、`validated-proposal.json` 和 `success.json` 保留请求、原始方案及结果；`content.firered.json` 是导出的内容包。

此前两次容量失败见 `attempts.json`；另一次模型重复已有 create 操作被共享校验拒绝，见 `rejected-plan.json`。随后明确工具和提示词的增量语义，再次真实生成得到成功方案，没有手工修补模型结果。

浏览器从实际任务历史恢复方案，验证应用、目标文本、无关草稿保留、共享校验、刷新及撤销重做。继续手工编辑时曾被后面的 AI 操作覆盖；修正手工提交为更新最后一条匹配操作后，表单及后端最终投影、刷新和撤销均通过。截图为撤销手工修改后回到 AI 结果。

复现使用 `test_studio_ai_selection_browser.cjs`，需本地任务库仍包含该任务，并用 STUDIO_SELECTION_JOB / STUDIO_SELECTION_REQUEST 指定任务结果和请求 JSON。验证没有发起新模型请求或保存游戏内容；未做本样例的正式构建及游戏对话验收，不代表全编辑器完成。
