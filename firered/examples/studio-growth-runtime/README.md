# Studio 成长编辑运行时验证

通过 `growth.replace` 保存独立成长数据，再编译隔离游戏副本。验证自建种族经验曲线、初始招式、升级学习、25 级进化判定及进化后的种族/等级/招式、58 项技能机兼容性及种族位图；随后通过 NPC 对话进入训练师战斗、胜利与战后流程。源素材哈希不变。

复现（输出目录必须尚不存在）：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --species-growth --output "$PWD/firered/target/studio-growth-runtime-check"
```

`growth-proposal.json` 是实际保存的修改方案，`report.json` 记录结果。截图记录战斗流程；进化动画、全部进化条件及完整菜单交互不在本项验证范围。
