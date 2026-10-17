# Studio 新地图野生遭遇运行时验证

通过同一内容方案创建自建物种、草丛地图和遭遇表，再编译隔离游戏副本。玩家走动触发野生战斗，敌方为 `CUSTOM_WILD_SPARK`（显示名 SPARK），等级位于配置的 3–7 级范围；战斗进入操作菜单，胜利后返回新地图且未留下脚本锁。

`proposal.json` 为实际保存方案，`report.json` 记录通过与源素材哈希不变；截图及前后状态一并保留。已目视检查战斗图片（本次为 4 级）与返回草丛的画面。测试场地用于功能验证，不是正式地图美术。

复现（输出目录必须尚不存在）：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --wild-map --output "$PWD/firered/target/studio-wild-map-check"
```

范围仅覆盖草地遭遇触发及战斗；水面、钓鱼、碎岩触发和概率分布统计未由该样例证明。
