# AI 商店端到端验证

真实 Codex 读取内容工具和 PalletTown 事件，生成库存、店员脚本与 NPC 绑定三项操作。`plan.json` 为原始方案；在隔离副本保存，项目原始内容不变。

`runtime/` 使用该方案编译实际引擎并操作 NPC：打开商店、购买 POTION、确认余额从 5000 降为 4700 且背包增加一个道具、退出商店并恢复行走。`shop.png` 已目视检查。

复现：

```sh
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_assistant_shop.py --output firered/target/shop-ai-new
TMPDIR="$PWD/firered/target/test-tmp" python3 firered/tools/check_studio_dialogue_runtime.py --shop-plan firered/target/shop-ai-new/result.json --output firered/target/shop-ai-runtime-new
```

输出目录须尚不存在。测试修改隔离副本，不会在正式 PalletTown 新增商店。
