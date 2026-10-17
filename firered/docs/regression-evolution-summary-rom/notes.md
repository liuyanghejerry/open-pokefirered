# 进化 Summary 的零售 ROM 逐帧基准

2026-10-08。使用用户提供的 BPRE rev0 ROM 的隔离副本和 mGBA headless。
不提交 ROM、存档或截图。可复用探针：`../../tools/mgba/evolution_summary_probe.lua`。
原版源码参考 `pokemon_summary_screen.c`，进化任务参考 `evolution_scene.c`。

## 复现

在仓库根目录创建被忽略的输出目录，把 ROM 复制为该目录中的 `rom.gba`。
不要直接指向用户 ROM：headless 会自动读取相邻 `.sav`。

```sh
SUMMARY_STATE="$PWD/assets/recreation-oracle-group1/states/battle_oaks_lab_rival.ss1" \
SUMMARY_DIR="$PWD/assets/recreation-evolution-summary-rom" \
/tmp/mgba-headless assets/recreation-evolution-summary-rom/rom.gba \
  firered/tools/mgba/evolution_summary_probe.lua \
  > assets/recreation-evolution-summary-rom/mgba.log 2>&1
```

夹具从一次原版战斗后的室外状态开始，只修改内存中的队伍与背包：
第一只改为 Caterpie 6、EXP 342，招式 CUT/TACKLE/SNORE/SWIFT，放一个 Rare Candy。
保留 PID、OT、昵称（因此画面仍显示自定义昵称 CHARMANDER）。
按原版道具流程升级至 Metapod 7、学习 HARDEN，选择删除招式并打开 Summary。
对 HM 警告、移动光标、退出和返回各保存截图；保存一个交互就绪的临时状态。
探针断言未选招式不变、返回接受之前 TACKLE 不变，最终该槽变为 HARDEN。

## 实测与当前端口差距

`retail-bpre-rev0.tsv` 是成功探针的逐硬件帧 RAM 记录，帧号来自 mGBA。
它不是端口的输出，也不是仅按源码推算的 callback 计数。

* 删除 Yes/No 就绪 f23198；加载入口 f23221（`CB2_SetUpPSS` 0x08135C35）。
* Summary setup 在 f23221..23267，运行入口 f23268（0x08137EE9）。
  这段跨 47 个硬件帧。源码的 36 次 setup callback 是逻辑次数，不能称为 36 帧。
  BG 子步骤 3 重复；主步骤 7、8、9、12 也跨多个硬件帧。
  渲染/解压函数的执行可能跨 VBlank；不能把重复观察一律解释成新的 callback。
* 输入状态 2（可交互）在 f23290。加载过程中开始的 fade 到此才解除输入门控。
* CUT 被拒绝，在 Summary 留下 HM 警告；DOWN 后状态 3 跨多个帧，
  f23315 为提交状态 4，f23316 才恢复状态 2。前两次试验在重印期间按 A，
  按键被忽略，未退出；成功探针等待真实状态 2 后再按 A。
* 退出后的返回加载 callback（0x080CE0E9）在 f23342..23346，
  f23347 才转进化更新 callback（0x080CE711）。源码的一次返回加载 callback
  实际跨 5 个硬件帧。f23369 的进化任务学招子状态从 6 转 7，招式此时才写入。
* 已逐张检查 HM 警告、TACKLE 说明和返回画面；正常招式说明恢复，返回显示 Metapod。
  返回截图处在新招式写入后、下一条文本打印前，空文本框符合此取样点。

端口目前按一次 update 对应一次逻辑 callback，实现加载 36 次、重印 2 次和返回加载 1 次。
已有测试证明这套逻辑次序；本记录证明它尚未对齐零售 ROM 的硬件帧耗时。
下一步需要明确渲染、VBlank 与回调推进的映射，并用不同长度文本/物种夹具校准。
不能只把全部路径硬编码为本夹具的 47/12/5 帧；它们可能依赖实际执行负载。
这次没有游戏运行时代码变更，也不新增“逐帧完成”的结论。
