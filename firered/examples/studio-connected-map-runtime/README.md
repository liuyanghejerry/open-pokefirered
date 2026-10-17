# Studio 新地图与地区连接运行时验证

同一内容方案创建新地图、NPC、文本、对话脚本与双向地区连接。保存后编译隔离游戏副本，并执行真实移动与交互：

1. 从真新镇东侧走入新地图，确认新地图身份及唯一新 NPC。
2. 与新 NPC 对话，确认文本、交互锁和关闭后的控制恢复。
3. 沿反向连接走回真新镇。

调试定位仅设置地图内的起步位置；两次跨地图都由移动输入触发。`report.json` 记录通过结果和源素材哈希不变；`proposal.json` 为实际保存方案。`entered.png`、`dialogue.png`、`returned.png` 已目视检查。测试场地是功能夹具，不是正式地图美术交付。

复现（输出目录须不存在）：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --connected-map --output "$PWD/firered/target/studio-connected-map-check"
```

范围：验证普通左右连接与 NPC 对话链路；全部方向/偏移、出口传送、新地图所有剧情和游戏系统不由该测试覆盖。
