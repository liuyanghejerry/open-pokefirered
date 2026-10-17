# 自制 OW 保存、绑定与运行验收

2026-10-14，在独立资产副本中创建 NPC 和对话，再保存一个 16×32 九帧索引精灵，
用 `npc.bind-ow` 绑定到该 NPC。测试素材使用原生 WOMAN_1 的轮廓，将粉色衣服改成蓝色，
用于明确区分是否仍显示原生素材；它不是一次 ImageGen 请求或用户的终稿。

```sh
PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py \
  --new-npc --custom-ow --output /tmp/studio-custom-ow-proof
```

真实游戏读取自制素材标识，精灵表为九帧。按键交互后显示原对话、角色面向玩家，
关闭后脚本释放控制，玩家可继续移动。两张截图已检查，蓝色角色确实替代原外观。
`report.json` 和 `test-result.txt` 记录通过结果，用户存档未读取或修改。

另有 Python 测试验证地图预览及使用中的素材不能删除或改为不兼容帧数；
Rust 单元测试验证索引颜色、透明度和帧序；浏览器测试从独立素材库选择自制角色，
实际保存 NPC 事件。普通 16×32 九帧外观已接通，其他规格仍可编辑、导出，尚未接入此格式。
