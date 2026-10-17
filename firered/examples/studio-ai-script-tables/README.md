# 真实 Codex 三类脚本提案与引擎运行

实际调用 Studio 的 Codex worker，得到 13 个操作及 9 个目标草稿，包含对象／地图入场／触发脚本、两次分支重命名、新地图和 NPC／踩格／告示牌绑定。codex-result.json 保存模型原始 plan 与工具预览，未手工改写。

原始 plan 由 `check_studio_dialogue_runtime.py --script-flow-plan` 直接在隔离副本保存并编译。真实引擎验证进图变量 11、NPC 的调用／条件分支与对话、标记和解锁、存读档、踩格变量 55、告示牌变量 77。report.json 和 test.log 记录通过，原项目素材未改变。

该在线任务使用启动时的工具文档和目录。随后新增的“显式注入仓库 SKILL.md”路径由 AssistantTests 验证；本证据不冒充该后续提示词版本的另一次在线任务。ImageGen、任意剧情及其他内容编辑能力不在此验收范围内。
