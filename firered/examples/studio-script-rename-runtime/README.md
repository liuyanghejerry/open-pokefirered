# 脚本分支重命名运行验证

固定工具提案在隔离副本中创建脚本，然后使用 `script.rename-label` 将 `_Add` 改为 `_Increment`、`_Done` 改为 `_Finished`，再绑定新 NPC。`operations.json` 是输入，`proposal.json` 是工具输出。提案由测试代码构造，不代表一次新的在线模型生成。

实际引擎执行重命名后的 call/return、条件跳转和对话，验证变量值 5、完成标记、解除脚本锁、恢复移动及存档读写。report.json 记录通过且原项目素材未变化；test.log 和 flow.png 保留执行结果。

命令：`PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --script-flow --output firered/target/studio-script-rename-runtime-1`。
