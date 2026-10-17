# 未保存上下文的 CLI / Codex 联合验收

CLI新增 `preview --context context.json`，Studio任务自动通过 `STUDIO_PREVIEW_CONTEXT_FILE` 注入完整任务快照。`context.json`来自前一轮未保存地图草稿；`plan.json`为原迷宫方案。实际CLI运行结果`cli-proposal.json`与前一轮服务端proposal逐字段一致。

真实Codex任务`2d26a314791c4313ac38f72df0fe78e2`退出0，返回单一map.maze操作。模型notes报告stdin预览使用自动上下文成功；服务端独立共享preview同样通过。任务记录没有保留逐条命令输出，因此模型执行说明是模型自述；实际CLI一致性测试及环境注入回归提供独立证据。

浏览器恢复真实任务、应用到已有新地图草稿、整组撤销及刷新恢复通过，0额外请求/正式保存/页面错误，见browser-results.json及review.png。没有构建或操控玩家通关，不作为游戏内完整通行验收。

10项CLI/助手回归通过：显式文件与自动环境、参数优先级、缺失文件不回退、非对象拒绝、原上下文不变，子进程获得0600完整快照及提示；既有图片附件/取消/错误处理等助手测试保持通过。
