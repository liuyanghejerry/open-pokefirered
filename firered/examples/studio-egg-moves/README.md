# 遗传招式编辑与 AI

宝可梦成长页支持增删遗传招式，`growth.replace` 接收可选 `egg_moves`。省略时保留列表，空列表清空；新宝可梦继承模板列表。保存与其他成长文件一起校验版本并回滚。

证据：11 项后端测试，真实浏览器编辑/撤销/保存/重载及新建宝可梦回归，真实 Codex 原样方案保存。两次隔离编译运行 `daycare::make_egg`：皮丘继承新加入的 SPLASH，不再继承从池中移除的 BIDE；其他种族保持不变。截图已目视检查。

复现：

```sh
python3 -m unittest discover -s firered/tools -p test_studio_growth.py -v
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright python3 firered/tools/check_studio_egg_moves.py --output firered/target/egg-browser-new
python3 firered/tools/check_studio_assistant_egg_moves.py --output firered/target/egg-ai-new
python3 firered/tools/check_studio_egg_moves.py --ai-plan firered/target/egg-ai-new/result.json --output firered/target/egg-ai-runtime-new
```

输出目录须不存在。浏览器测试需要 Playwright，可按安装位置设置环境变量。测试不修改正式内容或玩家存档。
