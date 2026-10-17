# 存储盒壁纸与 AI 验收

修复：存档已有 wallpaper 编号，但 PcMenu 一直使用 Forest 整屏静态图。现在按盒子编号显示完整原生壁纸 tilemap，图层位于(80,16)，保留滚动背景、原生菜单、盒名、光标和宝可梦图标。原有 storage_bg 整屏覆盖仍优先。

原图素材库与像素编辑器可复制和精修十六种160×144壁纸。`source-proof.json` 记录原作源文件哈希与提交；提取器仍生成逐字节一致的旧资源，只新增完整壁纸和干净界面平面。不是重复铺设 atlas。

证据：

- `native-runtime-verified/`：十六种原生壁纸、三个滚动时刻，共48次实际游戏绘制；按键切换盒子和隔离存档读写保留壁纸编号与名称。
- `actual-ai/`：真实 Codex48操作，复制／指定改色／绑定十六种壁纸，方案原样保存；`ai-runtime/` 编译同一方案并检查48次画面。每种壁纸确实有像素变化，见 `ai-pixel-differences.json`。
- `global-priority-runtime/`：同一AI方案加三个确定性整屏覆盖操作，检查48次画面，证明旧整屏覆盖的优先级保留。
- 三种运行时比较每次检查超过20000像素，排除动态盒名与光标所在区域；不宣称逐像素全画面一致。
- `manual-ui/`：真实HTTP精修、撤销重做、绑定、保存刷新、绑定删除保护、恢复原图和重新绑定；原项目资源未被测试修改。
- `catalog-ui/`、`catalog-backend.log`：全部原图预览和复制回归；当前目录184项。
- `main-smoke.json`：8081只读复制及本机浏览器草稿绑定／解除，没有正式保存。
- `native-regression.log`：16项存储相关原生测试通过。`native-data.log`另含2项完整壁纸／原始森林兼容检查。
- `current-build/`：本地WASM重新构建后，启动、FPS、键盘移动和刷新位置恢复通过。

复现实际AI和编译验收（输出目录必须不存在）：

```bash
PYTHONPATH=firered/tools python3 firered/tools/check_studio_assistant_wallpaper_art.py --output firered/examples/studio-storage-wallpapers/new-ai-run
PYTHONPATH=firered/tools python3 firered/tools/check_studio_wallpaper_runtime.py --output firered/examples/studio-storage-wallpapers/new-runtime-run --plan firered/examples/studio-storage-wallpapers/new-ai-run/result.json
```

本报告记录壁纸阶段；盒子开局默认名字与壁纸分配已在后续 `../studio-storage-defaults/` 单独验收。游戏内壁纸选择菜单未增加，完整游戏制作目标尚未完成。
