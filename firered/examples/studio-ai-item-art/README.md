# 真实 Codex 自制道具图标流程

通过 Studio 的真实助手 worker 读取道具和工具，返回四项操作：复制 POTION 图标、创建 AI_ART_POTION、绑定素材、调整价格。原样应用方案并整组保存于隔离项目。

确认显示名 Blue Tonic、回复量 35、价格 450、独立素材引用和效果模板 POTION；原有道具记录保持不变。助手生成方案阶段没有写入内容，原项目内容哈希未变。icon.png 已目视检查。

运行：`TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_item_art.py --output 新的证据目录`

这次真实模型输出未单独进行背包画面测试。保存后游戏数据层和前端图标选择另见 `../studio-item-art/`。
