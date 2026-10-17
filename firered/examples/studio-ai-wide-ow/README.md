# 真实 Codex 绑定较大 OW

隔离素材库包含 `bundle.json` 中的 32×48 九帧测试精灵。真实 Codex 读取素材和 PalletTown 事件，通过 `npc.bind-ow` 生成 `plan.json`。方案原样保存，只修改目标 NPC 的外观；其他事件字段及素材所有像素均保持不变。

首次验证脚本在模型完成后因模块引用错误中断；修正后使用同一模型结果在全新隔离副本中重新校验，没有重新生成方案。

复现：

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_wide_ow.py --output firered/target/ai-wide-new
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --ow-plan firered/target/ai-wide-new/result.json --output firered/target/ai-wide-runtime-new
```

输出目录须不存在。像素是用于核对锚点和镜像的诊断图形，并非新角色成品。测试仅写隔离副本，不修改项目地图或玩家存档。

`runtime/` 已通过实际引擎验证：使用原始模型绑定方案，四方向全部像素位置与预期一致，对话开启、结束和恢复行走正常，截图已目视检查。
