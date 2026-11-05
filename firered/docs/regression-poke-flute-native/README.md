# 宝可梦之笛场地回调审计（2026-10-24）

普通背包 USE 和注册 SELECT 已接入原作场地宝可梦之笛流程。本批验收范围
是队伍睡眠效果、文字与音乐任务、原界面返回及保存重载；完整复刻仍在进行。

实现位于 `crates/firered-app/src/game/poke_flute.rs`，入口 `game.rs` 为
477 行（HEAD 为 113,105 行）。背包持有自己的窗口、列表与返回回调；SELECT
使用共享场地消息窗口，完成后解锁对象，不打开 START。

## 原作行为与比较边界

原作源码固定为 pret/pokefirered 提交
`037335f4c725d7c9aecdac87066f2002b4bd7e14`。生成器保留并编译原样的
`FieldUseFunc_PokeFlute`、两段后续任务、文字结束回调、队伍计数、状态清除
及音乐轮询函数。`assets/poke_flute_native/` 包含原文、C 源码、宿主服务、
结果与来源哈希，可通过以下命令重新生成到独立目录：

```sh
python3 firered/tools/compare/reproduce_poke_flute_original.py \
  --decomp /path/to/pokefirered-at-fixed-commit \
  --out /path/to/independent-output
```

- 遍历至首个空队伍槽，最多六个。原作 Awakening 表只有睡眠效果位；
  场地调用没有 HP、蛋或 Soundproof 门禁，不能复用战斗中的笛子过滤器。
  效果在第一条文字之前发生，只清除睡眠；原始状态字的其他位保持不变。
- 有成员被唤醒才记录 UsedItem，种族与参数均为 `0xffff`。打印 Played
  完成后，在同一次任务回调开始笛声；450 次未完成轮询后，下一次轮询
  才打印 Awakened。Quest Log 回放状态 2 使用 255 次轮询且不开始新的音乐。
- 最后提示由原文的 A／B 暂停控制，结束后直接返回。背包没有额外 A-only
  门禁。无人睡眠（包括空队伍）使用 Catchy 的两页原文，没有笛声或事件。
- 打印器在任务阶段推进，AnimateSprites 不在同一帧再次推进该打印器。
  音乐等待期间的 B、方向键和 START 不提前结束任务。

1,272 个序列、421,354 帧的状态和有序服务调用指纹与原作 C 一致；覆盖
0–6 个成员的睡眠组合、Bag／SELECT、回放状态、文字延迟及随机原始状态字。
八个生成文件独立重现一致，O0／O2 输出一致，ASan／UBSan 没有诊断。
队伍存储、打印器／窗口就绪和声音设备是明确提供的宿主服务；该比较不等同
于执行完整 GBA ROM，也不证明完整文字渲染、OAM 分配或音频混音一致。

## 回归与实际运行

128 项唯一相关测试全部通过，覆盖新场地任务、既有战斗笛子、寻宝器、
三口袋背包和用药／升级／树果等返回路径。新增集成检查覆盖濒死、蛋、
隔音、Sleep(0)、无效／空队伍、Quest Log、音乐完整等待与 B 返回。
Linux `cargo build --profile mobile --features debug-server` 和 Web
`make -C firered/crates/firered-web debug` 均通过。当前测试清单为 4,599 项，
本批没有运行全量测试。首次测试构建的枚举通配导入问题已修正，失败日志保留。

睡眠存档来自实际游玩：从既有 Vermilion 普通存档走到 Route11，遇到催眠貘，
用两个 X DEFEND 回合等待催眠后 RUN，再普通 SAVE。得到 Route11 `(15,13)`、
CHARIZARD HP `182/215`、`Sleep(2)` 的检查点。使用上一批已验证的二进制完成
取得流程；四条产品验收路径均使用本批新构建。输入存档未编辑，来源哈希为
`7e86f853c7743673aba1468793c8cdaa137833c29cc7384c5b13645adac756a3`。

| 平台／入口 | 实际验证结果 |
| --- | --- |
| Linux／Bag USE | 解除睡眠、完整音乐等待、B 返回同一列表，再次使用两页无效果提示 |
| Linux／注册 SELECT | 普通 Bag 注册后在场地使用，消息期间不移动，结束解锁，再次使用 |
| Web／Bag USE | 有界面 Chromium、实际键盘，完成与 Linux 相同的背包流程 |
| Web／注册 SELECT | 有界面 Chromium、实际键盘，完成与 Linux 相同的场地流程 |

四条路径均完成 SAVE（计数 10→11）、冷启动 Continue、SELECT 无睡眠分支及
再 SAVE（11→12）。队伍除睡眠外逐字段保持，HP 仍为 182；笛子数量保持 1。
输入记录只有按键、推进／等待、读取和截帧，没有运行时状态设置。
网页两次加载的 WASM 哈希与本地构建一致，无脚本或加载错误。

每个入口的两次保存分别比较 12 类关键字段：party、bag、pc_boxes、money、
map、x、y、registered_item、repel_steps、flags、vars、game_stats，均一致。
全量 JSON 比较仍有 `play_frames`、`field_objects` 的朝向、
`object_animation_pause_backups` 和 `quest_log_object_components` 差异；
具体差异完整保存，没有将它们删去后宣称整个存档一致，也未在本批判定其根因。

已查看催眠战斗、Linux／Web 的唤醒和无效果提示、背包恢复及冷加载后的场地
截图。原生即时返回帧为过渡空白；追加一次实际背包使用验证，在返回 12 帧后
道具图标与说明正常恢复，网页稳定返回截图也正常。文字位于对应消息窗内，
场地消息关闭后画面恢复。
截图检查不构成与 ROM 逐像素、音频或性能的比较。

## 驱动修正与保留证据

首轮普通游玩驱动没有等待 `encounter` 开场进入 battle，导致等待循环无推进；
修正驱动后重跑，实际取得睡眠存档。一次旁路只读连接尝试被服务拒绝，未发送
任何推进或状态修改命令。原失败记录没有计入通过结果。

首轮两端均已成功使用和保存，但断言把背包空槽压缩误判为物品变化。原作
`All_CalculateNItemsAndMaxShowed` 会对三个主口袋执行 `BagPocketCompaction`；
现有移植的 `CalculateAllBagListSizes` 也会清除它们的 physical_holes。输入
检查点有一个 POKE_BALLS 空槽，打开 Bag 后应被压缩。修正的是检查预期，
仍完整比较其他背包字段、物品顺序及数量，没有修改产品来迁就测试。

第二轮 Linux 生成了与前次逐字节相同的有效 SAVE，旧驱动仅比较内容哈希，
误报未保存。改为观察本次文件写入时间后，两条 Linux 路径均通过。
失败日志、脚本版本与存档保留；最终通过报告和日志使用独立文件名。

## 证据位置与剩余范围

外部证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/poke-flute-native-20261024/`。
仓库内的 `acceptance.json` 汇总结果，`source-sha256.json` 固定本批源码版本。

- `acquire-sleep/`：来源、实际野战输入、睡眠普通存档及截图。
- `native/{bag,registered}/`、`web/{bag,registered}/`：驱动、最终报告、截图、
  普通与冷加载存档；浏览器另有键盘动作记录。
- `oracle-validation.json`、`independent-original/`：独立 C 比较与重现结果。
- `test-results.json`、`test-inventory.txt`、构建日志：128 项回归及构建记录。
- `save-comparison.json`、`save-differences.json`、`input-audit.json`、
  `protected-files.json`：保存比较、完整差异、输入及保护文件核对。
- `bag-hole-review.json`、`native-save-driver-review.json`：驱动误判分析；
  `before/` 保留本批修改前的文件。

本批未覆盖新的卡比兽剧情、全剧情通关、完整 Quest Log 回放音画、ROM 像素／
音频／OAM 一致性或其他尚未移植的场地道具。此前七项其他测试失败和一次网页
冷启动后 START 崩溃未宣称修复。用户存档、ROM 与工作树归档未改，点击移动
仍关闭，未提交、合并或部署。完整复刻目标保持进行中。
