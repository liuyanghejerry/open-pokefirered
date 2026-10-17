# 像素素材 → 新种族 → 实际战斗

复现：

```sh
mkdir -p firered/target/studio-browser-tmp
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --species-art --output /path/to/new-output-directory
```

测试使用隔离工作区，在同一方案中保存三个像素素材集、新种族、训练师、对话和 NPC 战斗绑定。蓝色精灵是用于区分原图和自制绑定的测试素材，非项目正式美术。

运行时逐字节验证正面、背面和菜单图标的两帧数据与像素素材一致；battle.png 显示新种族作为双方参战者的正背面、显示名称和透明背景。实际完成战斗、胜利、战后对话与移动控制恢复。source_assets_unchanged 为 true。

此验证覆盖素材绑定和游戏读取，不代表音频导入或全游戏内容编辑已完成。
