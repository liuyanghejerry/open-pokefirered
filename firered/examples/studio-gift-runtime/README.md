# 一次性 NPC 道具赠送：实机证据

`proposal.json` 通过 Studio 内容工具创建独立道具、三段文本、赠送脚本，并绑定真新镇 NPC。隔离项目保存后，由真实游戏引擎执行 NPC 对话和脚本；原项目资产哈希保持不变，测试不使用玩家存档。

已验证：

- 堆叠已有 998 个道具时，赠送 2 个失败，数量不变且不设置领取标志（`full.png`）。
- 移除 1 个后重试，成功领取至 999 个并设置领取标志（`received.png`）。
- 再次交互不会重复领取。
- 写入实际存档文件再读回，即使移除 2 个腾出空间，仍显示已领取，数量保持 997（`restored.png`、`restored.json`）。
- 同批 `record.patch` 修改地图入场脚本，把 NPC 的 X 坐标从 5 改为 7；真实读档后 NPC 位于 `(7,15)`。
- 结束对话后解除脚本锁，玩家可以移动。

三个截图已目视检查。`report.json` 记录验证范围及源资产未改变的检查结果。

复现（在仓库根目录，输出目录必须尚不存在）：

```sh
mkdir -p firered/target/studio-browser-tmp
TMPDIR="$PWD/firered/target/studio-browser-tmp" PYTHONPATH=firered/tools \
  python3 firered/tools/check_studio_dialogue_runtime.py \
  --gift-npc --output firered/target/studio-gift-runtime-check
```

范围限制：背包初始数量由测试设置，验证的是单项堆叠容量，不代表已覆盖口袋种类容量或其他奖励机制。原作地图入场脚本会重新摆放 NPC。测试验证同批保存的入场脚本参数确实执行，再按 NPC 实际位置交互；其他生命周期类型和触发器执行需分别验证。
