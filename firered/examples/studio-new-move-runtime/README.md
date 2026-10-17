# 新增招式运行时验证

复现：`python3 firered/tools/check_studio_dialogue_runtime.py --output /tmp/新目录 --custom-move`。

在隔离副本中以 TACKLE 为模板新建 CUSTOM_RUNTIME_STRIKE，设置威力 80、命中率 100；同一方案将新招式配置给新训练师并绑定 NPC。真实游戏验证新招式位于追加编号、动画入口可加载，玩家使用它赢得战斗并消耗 PP。原项目资产未修改。

只覆盖基于 EFFECT_HIT 的新招式、继承动画和队伍引用，不代表任意新机制已实现，也不证明按名称特殊处理的原招式被复制后行为完全相同。
