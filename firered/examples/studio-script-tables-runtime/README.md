# 三类结构脚本制作与运行验证

测试构造工具提案，在隔离副本中新建对象、地图入场和触发脚本，并绑定新地图、NPC、踩格事件和告示牌。它不是一次新的在线模型生成。

实际引擎验证：进入地图执行地图脚本设置变量 11；NPC 执行经重命名的调用和分支；存档恢复后走到踩格事件设置变量 55；交互告示牌执行触发脚本设置变量 77。对话、标记、解锁和存档也通过，原项目素材未改变。

operations.json 是工具输入，proposal.json 是保存提案，report.json / test.log 为运行结果。命令：`PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --script-flow --output firered/target/studio-script-tables-runtime-2`。
