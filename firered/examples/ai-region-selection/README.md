# 地区选中地点 AI 验收

浏览器采集的未保存地点上下文存于 request.json。首次实际任务返回完整 atlas，但城都 cells 仅291格，共享校验以“地区底图格无效”拒绝，未应用；原始请求和拒绝结果保留于 attempt1-*。

已新增 world.location.patch 增量工具避免重写300格底图。同一任务已通过新工具再次提交，当前状态以 assistant-job 查询为准。成功后运行 `python3 firered/tools/check_studio_region_ai_proposal.py firered/examples/ai-region-selection/request.json firered/examples/ai-region-selection/status.json`，并执行 test_studio_ai_region_selection_browser.cjs；运行中不计验收通过。未保存正式内容或玩家存档。

## 实际验收结果

任务 `3af12082a9a341a48c0279747e7db408` 已成功终止，使用 world.location.patch；完整比对确认只将选中 PLACE_1 名称改为 SELECTED GARDEN。浏览器通过真实任务历史应用、显式解决同一未保存新地点的冲突、整组校验、刷新和手工区域名精修，撤销/重做保持 AI 地点。首次浏览器测试未等待异步冲突弹窗创建，补齐等待后通过；最终扩展流程再次通过。没有新模型请求、正式保存、构建或实机大地图验收。仍会把同一未保存新地点的模型修改视为需用户确认的冲突，尚未消除这种额外交互。

后续验证：`test_studio_region_snapshot_browser.cjs` 使用此实际模型原始plan，经新版正式preview补充生成快照，再应用不再产生额外冲突。验证了等待期手工修改拦截、AI撤销恢复未保存地点、再次应用及精修。任务历史原始结果保持不变，没有重新生成或正式保存。
