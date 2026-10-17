# 新地图背景交互和坐标触发器实机验证

同一 Studio 方案创建地图、文本、对象脚本、NPC、背景交互、条件触发器和双向地图连接。保存到隔离项目后编译真实引擎；原始资产哈希未改变。

验证步骤：从真新镇走入新地图；与 NPC 对话并结束；面向 `(7,4)` 按 A，执行背景交互脚本；走入 `(8,7)` 时变量未满足，保持无对话；设置 `VAR_STUDIO_TRIGGER=1` 后再次走入该格，执行脚本；关闭对话，走回真新镇。截图 `sign.png`、`trigger.png` 已目视确认。

变量条件由测试设置，实际触发使用按键和步行，不直接调用事件脚本。此测试没有覆盖新增出口、所有原作触发器或任意脚本编译。

复现（输出目录必须不存在）：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_dialogue_runtime.py --connected-map \
  --output firered/target/studio-map-events-check
```
