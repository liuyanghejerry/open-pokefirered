# 普通 START 背包三口袋接线

2026-10-23。普通 START→BAG 改用现有原生 Bag 装载、列表和资源生命周期，
不再进入旧五页背包。三口袋为 ITEMS／KEY ITEMS／POKé BALLS；TM CASE 和
BERRY POUCH 从关键道具打开。口袋不首尾循环，导航位置与商店、队伍给予和
电脑道具入口共享，只存在于运行时，冷加载清零。

`party_bag_game::field_bag` 持有进入、操作、子界面和返回阶段；
`storage_item_bag_render::field_context` 绘制普通操作菜单、丢弃数量／确认／
回执、注册和 SELECT 移动道具窗口。丢弃先显示回执，新的 A/B 才扣数量；
SELECT 只改变本口袋顺序。取消重载场地并返回选中 BAG 的 START 菜单。
自行车／可使用钓竿的动作推迟到场地重载后执行。

TM CASE 的 USE／GIVE／取消返回沿用原生 TM 和教学场景，退出后重装三口袋
背包。普通道具的给予复用原生选人父任务；药品使用、树果袋、邮件和设备等
部分子界面继续使用现有实现，外层背包保留返回回调并把输入交给活动子界面。
这些接线不代表所有道具效果与原作的时序、资源和音频已经逐项等价。

## 独立对照与回归

- 固定原作源码提交 `037335f4c725d7c9aecdac87066f2002b4bd7e14`，提取
  `OpenContextMenu`、`Task_SelectQuantityToToss` 和
  `AdjustQuantityAccordingToDPadInput` 的原函数与菜单数组，运行 432 组操作菜单
  决策和 768 组数量／按键优先级／音效调用案例。Rust 实现与这些预期比较通过。
  它们不是渲染、完整道具效果或整套资源生命周期证明。
- 226 项相关回归全部通过，包括 12 项普通背包集成测试、2 项上述 C 对照测试，
  以及已有的队伍／背包／树果袋／TM／商店／存储等检查。树果袋位置、取消、
  给予后的返回使用受控初始夹具；本批真实存档没有树果袋。
- 修改后的验证驱动 71 项单元测试通过，Linux desktop/debug-server、Web
  wasm32 和测试构建通过。未运行全量测试。
- 移动道具线条使用原始索引图和 RGB555 调色板，提取脚本重新生成的三个文件
  与资源逐字节相同；未对素材做缩放或重绘。

重现原作案例和素材：

```bash
python3 firered/tools/compare/reproduce_field_bag_original.py \
  --decomp /tmp/open-pokefirered-audit-reference --out /tmp/field-bag-original
python3 firered/tools/compare/extract_field_bag_art.py \
  --source-root /tmp/open-pokefirered-audit-reference --output /tmp/field-bag-art
```

## 同一真实存档的 Linux／Web 操作

输入来自之前通过被盗房屋／火箭队战斗、取得 TM28 后普通保存的结果，未编辑：
`tm-case-field-native-20261022/acquire-tm28/save.json`，SHA256
`bac769a12f94b8b5072db2fdc7fa0c2698b1f7a887a720ab49a3c1452fb2bf97`。
Linux 用 debug 协议调用实际输入处理和帧推进，网页用 Playwright 键盘；
不将 Linux 协议输入称为操作系统手动键盘。两端均使用隔离副本，没有传送、
运行时状态设置或调试导出存档。

两端完成三口袋边界、解毒药给予／使用选人后取消、数量 2 的丢弃确认和回执、
将 TM CASE 移到关键道具末尾、注册、进入／取消 TM CASE、重新打开并让火恐龙
第二招 SCARY FACE→DIG，最后普通 SAVE 7→8。回执确认前解毒药仍为 3，确认后
为 1；仅再消耗 TM28，被替换行 PP10、PP Up0、亲密度+1。

两端新进程／标题 Continue 后普通 SAVE 8→9，完整序列化队伍、电脑箱、背包
含顺序、金钱、注册道具、旗标和变量保持；统计只增加保存次数。Linux 和网页的
首次保存有效载荷在这些字段及统计上也相等。网页页面错误为空，实际下载的
两次 WASM 摘要均匹配本次构建，点击移动关闭。列表、菜单、数量、确认、
移动线条、注册标记、TM 返回、教学场景与保存后画面已经目视；软件渲染 FPS
不是性能验收，未作可听音频或跨浏览器稳定性声明。

## 发现与边界

初次收尾复核的两项树果袋测试因旧就绪判断超时：外层 START 背包现在保留，
`ready` 仍描述暂停的原生列表。等待条件现在检查活动树果袋取得输入且处于
列表，原有给予／取消／完整数据断言保留，扩大回归通过。

真实流程首次探针错误假定关键道具只有四项，漏掉实际存档的 DOME FOSSIL；
改为从输入存档推导顺序后重跑。第二次找到验证驱动在 TM `FieldContext` 等待
只描述 `ListInput` 的 `ready`，修正驱动后第三次通过。两次失败记录保留，
没有改动游戏状态或减少真实流程步骤以绕过问题。

仍待完成：所有道具的原作 FieldUse 回调与效果逐项审计、兼容子界面的完整
迁移／时序验证、完整 GBA 临时图块／DMA／VRAM／OAM 分配和失败路径、
ROM 整帧像素与音频对照。本批不能证明完整背包，更不能证明整体游戏复刻完成。

证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/field-bag-native-20261023/`。
其中 `tests-recovery.log`、`selected-recovery.json`、`live/report.json`、
`web/report.json`、两端操作轨迹及截图为本批主要证据。652 份 Rust 源码在构建
和验证期间摘要一致；默认用户存档和 ROM 摘要不变，未提交或发布远端。
