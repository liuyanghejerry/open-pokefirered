# 初始存储盒配置与 AI 验收

开局配置可设置十四个盒子的名字和壁纸；名字最多8个游戏字体字符，壁纸支持全部十六种，并显示原生参考。可恢复原生默认值和撤销。只有启用自定义开局后，新游戏交接使用配置；继续游戏、显式地图预览和已有存档不套用这些默认值。

证据：

- `live-ui-verified/`：手工设置盒1为MANUAL／雪地6后，实际Codex返回四个定向record.patch，盒2为SKY／天空11、盒14为RESERVE／简约15。整组应用、撤销、原样保存、刷新及恢复默认值再撤销均通过；其他开局字段保持不变，源项目资源未被测试修改。
- `runtime-verified/`：同一组完整提案草稿编译进游戏。实际标题菜单的NEW GAME应用配置，CONTINUE保留已有盒名、壁纸和宝可梦；显式地图预览仍是原生默认。实际存储画面显示三个配置盒的对应壁纸，隔离玩家存档往返保留后续修改。
- `native-intro-runtime/`：先保存同一提案草稿，再仅把隔离配置intro改为native；运行完整原作开场及RED／BLUE命名，交接后十四个盒子和再读档结果正确。这是派生测试配置，未冒充原样模型结果。
- `backend-cached-final.log`：14项后端检查，包括旧字段省略兼容、自定义值保护、无效数据不写入、原有开局依赖／出生点／剧情回归、图片缓存响应隔离及源文件修改后刷新。
- `main-smoke.json`：本地8081十四行／十六选项、原生图片解码、手工编辑与撤销，无POST写入。
- `current-build/`：重新构建本地WASM后的启动、FPS、键盘移动和刷新位置恢复。

复现实际模型UI（消耗Codex额度，输出目录必须不存在）：

```bash
TMPDIR="$PWD/firered/target/test-tmp" PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright python3 firered/tools/check_studio_assistant_focus_browser.py --output firered/examples/studio-storage-defaults/new-ui-run --browser-script test_studio_storage_defaults_browser.cjs --plan firered/examples/studio-storage-defaults/seed-plan.json
PYTHONPATH=firered/tools python3 firered/tools/check_studio_storage_defaults_runtime.py --output firered/examples/studio-storage-defaults/new-runtime-run --submitted firered/examples/studio-storage-defaults/new-ui-run/submitted.json
```

此项不增加存储盒数量、改变容量或新增游戏内壁纸选择菜单。原生参考图不代替已绑定素材的实际游戏显示；素材显示与覆盖优先级的完整证据见 `../studio-storage-wallpapers/`。整个游戏制作目标尚未完成。
