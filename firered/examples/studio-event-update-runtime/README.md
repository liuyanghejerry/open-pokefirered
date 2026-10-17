# 地图事件改绑实机验证

同批创建背景交互和踩格事件，再通过 `event.update` 改绑另一份对话脚本，并把触发变量值从 1 改为 2。真实游戏中，面向背景格按 A 显示新文本；变量未设置时走过触发格无对话，设置为 2 后再次走上该格显示新文本。结束交互后可继续移动，原有地图连接和双向出口仍可往返。

`sign.png`、`trigger.png` 已目视核对新文本；`report.json` 记录通过及源资产未变。测试变量由用例设置，交互由按键和实际步行触发。

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_dialogue_runtime.py --connected-map \
  --output firered/target/studio-event-update-check
```

输出目录必须不存在。后端另有保存后改绑、原作普通事件显式转换、条件/重叠/无效脚本拒绝测试；浏览器覆盖告示牌下拉改绑、保存和关联面板更新。原作全部特殊事件和完整剧情编排不在此次范围内。
