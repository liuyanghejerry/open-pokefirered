自制训练师立绘完整战斗验收。

复现：

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --trainer-art --output firered/target/studio-trainer-art-battle-new
```

隔离保存素材、训练师及剧情绑定，实机对话进入战斗、胜利、战后对话与行走。battle.png 的 1903 个不透明像素与 portrait.png 完全一致；两张游戏截图已目视检查。原项目素材和用户存档未改变。
