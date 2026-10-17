# 新建训练师绑定 NPC 的战斗验证

复现：`python3 firered/tools/check_studio_dialogue_runtime.py --output /tmp/新目录 --trainer-battle`。

隔离副本中整组创建训练师、三段文本、单打战斗脚本并绑定真新镇 NPC。编译真实游戏，通过交谈触发战斗、真实输入击败对手，验证胜利标记、脚本结束、再次交谈显示战后文本而不重战，以及玩家恢复移动。源项目素材未改变。

`battle.png` 为开战过场，`after.png` 为胜利后再次交谈。测试用 100 级喷火龙缩短战斗；不覆盖双打、视线主动挑战或失败后重试。
