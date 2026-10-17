# 定点教学兼容性

成长页面包含 18 项教学兼容选项；AI `growth.replace` 的可选 `tutors` 使用 `choices.tutor` 中的编号，省略时保留、空列表清空。新增物种继承模板位图。原作三个御三家教学槽改为读取已存在的位图，默认表与此前硬编码行为逐项一致。

验证包括 13 项成长后端测试、真实浏览器勾选/撤销/保存/重载、新建物种回归、真实 Codex 原样方案保存及编译后的兼容性判断。实际游戏 `script_tutor_pick` 已验证学习 MEGA_PUNCH/FRENZY_PLANT（含 PP、成功结果），以及拒绝移除的 SWORDS_DANCE。此处直接调用游戏教学处理，未走完整教师 NPC 对话。

证据分别位于 `browser-runtime/`、`ai/`、`ai-runtime/`、`game/`。截图已目视检查，本地试玩构建成功；正式内容和玩家存档未修改。

复现入口：`test_studio_growth.py`、`check_studio_tutors.py`、`check_studio_assistant_tutors.py`；游戏验证运行 `check_studio_dialogue_runtime.py --tutors --output 新目录`。也可传入 `--tutor-plan 模型结果.json` 验证模型原始方案。
