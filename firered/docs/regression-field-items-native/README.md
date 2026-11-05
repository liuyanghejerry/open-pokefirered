# 场地道具：驱虫喷雾任务与设备返回

2026-10-23。本批继续普通 START 背包迁移，修正驱虫喷雾立即消耗、设备打开
后立即被关闭，以及使用消息期间提前刷新列表的问题。整体游戏复刻未完成。

## 实现

`party_bag_game::field_bag::repel`（`field_repel.rs`）保留原作三个函数的任务
顺序：`FieldUseFunc_Repel`、`Task_UseRepel`、`RemoveUsedItem`。没有残留效果时
播放 SE_REPEL，下一任务等待实际 SE 播放状态解除；随后按顺序记录 UsedItem、
设置步数、扣除一次、重算口袋数量、校正光标、准备道具名和使用文字、显示消息。
已有效果时直接显示拒绝文字，不播放喷雾音效、不扣除、不覆盖步数、不记录
第二次使用。UsedItem 的 species／param 均为原作 NULL 分支的 0xffff。

原作 REPEL／SUPER REPEL／MAX REPEL 的持续步数 100／200／250、SE 编号 41、
使用和残留文字均从固定原作版本提取，保留 PLAYER／STR_VAR_2 占位符、换行和
PAUSE_UNTIL_PRESS 控制码。消息继续使用原生打印器：A/B 解除文字暂停，结束后
背包返回任务只接受新的 A。最后一瓶消耗后能重建空列表并通过 CANCEL 返回。
Studio 显式自定义道具效果仍走其现有路径，本批没有声称移植了编辑器全部效果。

`Resources.field_message_list` 保存使用消息前的列表内容。库存和导航元数据
已经更新时，原作 ListMenu 的文字尚未重建，因此消息期间仍显示旧数量；
消息返回回调才刷新。只保留列表字段，新消息框及其 VBlank 发布继续执行。
测试和实际截图同时检查库存 1／画面 2，确认后画面为 1，避免混淆逻辑状态与
已显示图像。发布检查等待实际 VBlank，而不是在主回调刚设置任务时读取旧帧。

TOWN MAP 和 FAME CHECKER 按 fieldUseFunc 进入保留外层背包回调的子界面，
不再被空字符串的通用退出分支关闭，也不再要求队伍非空。退出重新装载原生
关键道具口袋。FAME CHECKER 的使用事件接入现有 Quest Log 准入规则。

**两个设备的 UI 仍为旧实现。** 名人记录器截图存在文字重叠；城镇地图的
原生资源、输入、装载和完整返回时序也尚未迁移。本批证明打开／存活／返回的
接线，不能称这两个设备已经复刻完成。旧 Town Map 测试原先直接调用使用函数、
期待回到 START；已改为真实 Bag 输入，并按原作 `UseTownMapFromBag` 保存的
`CB2_BagMenuFromStartMenu` 检查返回背包，同时保留不能 FLY 的断言。

## 原作对照和检查

原作固定提交为 `037335f4c725d7c9aecdac87066f2002b4bd7e14`。
独立 C 门面运行三个函数，覆盖初始步数 0／1／99／65535、三种持续步数和
64 组 SE 忙碌序列，共 768 案例、5,376 帧回调。Rust 实际使用的任务控制器
对比任务、步数及有序副作用序列。这里的 SE 状态是显式输入，不证明混音器
播放时长或硬件周期相等。

生成的函数、C 门面、案例、原始文字和道具参数重新提取后逐字节一致：

```bash
python3 firered/tools/compare/reproduce_field_repel_original.py \
  --decomp /tmp/open-pokefirered-audit-reference --out /tmp/field-repel-original
```

245 项相关 Rust 检查全部通过，涵盖喷雾、设备、三口袋、队伍／树果袋给予、TM、商店和存储。
新增受控 Game 测试验证三个喷雾、原始文字控制码、SE 等待、成功／拒绝事件、
最后一瓶、设备空队伍、保留子界面和返回；结果见 `acceptance.json`。
Linux debug-server、Web wasm32 和测试构建通过，未运行全量测试。

## 真实存档与两端验证

从前批真实 TM28 普通存档出发，正常穿回被盗房屋、步行进入华蓝商店，花
700 元购买两瓶 REPEL 后普通 SAVE 7→8。原输入未编辑。步行跨过亲密度步数
阈值，RATTATA 亲密度自然 +1，其余完整队伍字段和 PC 不变；该变化记录在
采购报告，没有通过存档编辑抹去。

采购后输入 SHA256 为
`009d0a6ec0a096425b0cba62f1402b8b5baa73d56af65fcda8da6aaa58a867b7`。
Linux 和网页从同一份结果开始，打开名人记录器、空闲等待仍保持打开、取消后
回到原生背包；使用 REPEL 时先保留数量 2／步数 0，音效结束后数量 1／步数
100，消息中列表继续显示 2，确认后才为 1。B 解除文字暂停但不直接关闭背包
消息任务；再次使用显示原作残留效果文字，数量和步数不变。

两端普通 SAVE 8→9、冷加载／标题 Continue、普通 SAVE 9→10。完整序列化
队伍、PC、背包含顺序、金钱、注册道具、旗标、变量和喷雾步数保持；统计只增加
保存次数。两端首次保存的这些载荷和统计也相等。默认未注册道具时该 JSON 键
可能省略，按 None 比较，未填充或重写源存档。

Linux 使用 debug 协议的实际输入处理与帧推进；网页使用 Playwright 键盘。
没有传送、运行时 setter 或调试导出存档。网页两次实际下载的 WASM 摘要
匹配构建，页面错误为空，点击移动关闭。使用／拒绝消息、确认后列表和保存后
画面已目视，不作软件渲染 FPS 性能验收、可听音频或跨浏览器稳定性声明。
真实输入没有 TOWN MAP，也没有 SUPER／MAX REPEL；这些分支仅有受控测试。

初次采购探针误走未砍掉的树，之后改为穿回房屋；另修正了步行亲密度变化、
调试接口将旧设备统一标为 `other`、未注册键省略和 VBlank 发布等待等探针
假设。列表保留初版还错误保留了消息框可见性，截图发现后改为仅保留列表，
补了消息框发布断言再重新构建和验证。失败及中间构建证据均保留。

证据目录：
`/home/jerry/develop/firered-recreation-validation-20261019/field-items-native-20261023/`。
`acquire-repel/report.json`、`live/report.json`、`web/report.json`、
`tests-accepted.log`、`selected-tests.json` 及两端输入轨迹／截图为主要记录。
默认用户存档和 ROM 未改动，未提交或部署。
最终检查点的 653 份 Rust 源码摘要在验证期间保持一致；运行时构建后仅修正了
一处测试夹具的 VBlank 等待，单独记录在 `test-only-source-update.json`。

仍待完成其他场地道具回调，包括寻宝器的原作搜索／方向任务、Poké Flute、
VS SEEKER 的原作效果与动作、设备原生 UI，以及 FieldUse 场地回调／WIN0、
完整 DMA／VRAM／OAM 和失败路径、ROM 整帧像素及音频。原作自行车在 Cycling
Road 旗标设置时无条件拒绝，而现有后端还额外检查正在骑车；该边界也待修正。
