# 保存后调整 NPC 外观与朝向

2026-10-14，在独立项目副本中先创建并保存 NPC，再通过 `npc.update` 将其外观
改为 `OBJ_EVENT_GFX_BALDING_MAN`、移动方式改为 `MOVEMENT_TYPE_FACE_UP`，再次保存。
使用真实游戏循环验证载入的角色资源为 `balding_man`，初始朝向为上；与玩家交互时
转向玩家，原对话正确显示，关闭后控制释放且玩家可以继续移动。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py \
  --new-npc --update-npc --output /tmp/studio-updated-npc-proof
```

截图已目视检查。`report.json` 记录通过结果及源资产未修改；没有读取或修改用户存档。
此次只覆盖普通 NPC 的已有外观与固定朝向，不覆盖自制 OW 绑定或复杂移动行为。
