# 地图回调引用与旧存档迁移

基于 `../ai-map-callbacks/proposal.json` 原始AI提案，人工追加两项验收操作：将帧回调脚本改名为 `Studio_AI_CallbackRoom_tick`、将持久变量 `VAR_STUDIO_CB_ONCE` 改名为 `VAR_STUDIO_CB_DONE`。此追加部分不声称由AI生成。

共享迁移器现在识别 `map_settings.callbacks` 的立即脚本引用、条件行脚本，以及条件两侧变量。只改类型明确的字段，保留说明文字；未知引用仍拒绝。4项回调测试和5项原有脚本/状态迁移回归通过。

`runtime/report.json` 状态passed：隔离构建新版内容，从上一版隔离运行输出读取带哈希校验的测试存档，再加载、等待、保存和重载。ENTER/LOAD/RESUME正常递增，DONE保持1，FRAME保持1，没有重复触发一次性事件。源资源哈希不变，未访问任何真实玩家存档。

仍未覆盖所有地图初始化阶段、等待指令和跨战斗返回组合。
