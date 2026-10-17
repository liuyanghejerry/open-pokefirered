# 新种族关联与运行时验证

复现：使用工作区内可写临时目录，运行：

```sh
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --custom-species --output /path/to/new-output-directory
```

隔离项目通过同一方案创建新种族、训练师、文本、战斗脚本并绑定 NPC。实际交谈触发战斗，新种族使用模板精灵出场，玩家获胜后恢复对话与移动控制。验证基础能力、正背面和菜单图标字节、等级招式、经验曲线及技能机兼容性；源资源哈希保持不变。

限制：图片仍沿用模板，自定义图片及导入音频尚未验证；独立显示名称已修复：SPARK 在血条中正常显示，CUSTOM_RUNTIME_MOUSE 保留为内部 ID。before-display-name.png 为修复前对照。此次通过不代表整个新种族制作链路完成。

独立名称验证：表单编辑、刷新恢复和保存通过浏览器测试；隔离运行时验证 species_display_name 与 Mon::display_name 返回 SPARK，实际战斗截图确认名称和等级不再重叠；原版昵称优先级测试通过。

叫声增补：新种族使用 RAICHU 叫声模板。浏览器验证切换后音频来源为 assets/cries/RAICHU.wav、刷新草稿保留绑定；隔离运行时验证音频字节、cry_id、采样率与原生 RAICHU 一致，并完成真实训练师战斗。原生叫声 4 项回归测试通过。尚不包括自定义音频导入。
