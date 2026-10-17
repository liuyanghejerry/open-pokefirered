# 新增 NPC 的实际游戏验收

2026-10-14，以当前工作树源码和独立资产副本运行：

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py \
  --new-npc --output /tmp/studio-new-npc-proof
```

通过 `text.create`、`script.dialogue`、`npc.create` 新建一名 WOMAN_1 角色，
放在真新镇 `(4,11)`，完整保存后编译真实引擎。从右侧按键交互，验证新角色
显示 `Studio runtime proof.`、面向玩家、对话时持有控制锁；关闭对话后脚本结束，
玩家继续移动。两张截图已目视检查，原有 NPC 也保留在场景中。

`report.json` 记录通过结果和源资产未修改。另有后端测试验证已有对象逐项保持不变、
重复标识/位置/外观校验和回滚；浏览器测试验证图片选择、位置输入、提案、
草稿以及文本/脚本/事件的实际保存。没有读取或改动用户存档。

覆盖的是普通固定朝向 NPC；删除、复杂移动和自制 OW 绑定不在本次完成范围内。
