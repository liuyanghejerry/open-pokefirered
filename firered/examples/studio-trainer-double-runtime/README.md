# 双打训练师制作与绑定验证

复现：`python3 firered/tools/check_studio_dialogue_runtime.py --output /tmp/新目录 --trainer-double --trainer-sight`。仅交谈分支可去掉 `--trainer-sight` 单独验证。

隔离副本中整组创建双打训练师、四段文本、战斗脚本并绑定视线 NPC。验证一只可战斗宝可梦加一枚蛋时显示配置的不足提示、不降级为单打；补齐队伍后选择第 0、3 槽首发，跳过蛋与倒下的成员；主动走近后进入双打，真实输入赢得战斗；不重复挑战，战后交谈和移动正常。源项目素材未改变。

`battle.png` 为双打开场，`after.png` 为战后对话。验证不覆盖战败重试或全部战斗机制。双打模块回归 223 项通过、1 项原有忽略；视线相关筛选回归 16 项通过。
