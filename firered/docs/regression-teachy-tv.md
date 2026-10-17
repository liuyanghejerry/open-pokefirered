# Teachy TV

本轮完成 FireRed 教学电视六个节目的独立控制器、原作素材与对白、POKé DUDE 演示战斗，以及自动背包、TM CASE 和队伍操作。支持普通背包 USE 与真实 REGISTER 后 SELECT 两种入口，分别回到原背包和场地。演示使用独立临时数据；真实队伍、背包、PC、图鉴、钱包与剧情内容按完整保存审计保留。注册道具独立保存，旧档缺字段时按未注册处理。

教学转场接实际场地 camera-object 的像素计数，包括行走、地图连接、换跟随对象和 panning。独立原 C 的640行轨迹覆盖物理 Sprite 顺序、u8溢出和重置；缺失的废弃或非对象 Sprite RAM 明确为未知。战斗加载、Reshow 回调、RNG 与音乐 ResetMapMusic/AllStop 交接分开处理。TYPE MATCHUPS 的原程序越过该段输入表读取后续 CATCHING 数据，现以有界连续 ROM 数据表示，没有虚构循环输入。教学对白使用原 FONT_MALE、两行布局及原滚动步幅。

实际验证修正了三类显示问题：共享数量从误用字符 Q 改为原 ×；全部58个 TM/HM 说明改读实际 gItems 指向的招式说明，不再使用未被引用的道具英文描述；TV 与教学背包的下箭头保留色索引0的透明性。317个非 TM/HM 说明字节保持。教学状态改为堆上独立持有，修复 Linux 默认8MiB栈启动溢出。

## 最终源码与检查

最终选定输入为 `assets/recreation-teachy-tv/provenance/source-frozen-final-007.json`，4737项及不可变副本，SHA `8854ac1d434fb6dce26534b440bf10f1a4f57f5e379d00f94a797ff679343a03`。这是选定输入集合，不是编译器全部传递依赖闭包。

| 检查 | 最终证据 | 实际结果 |
| --- | --- | --- |
| 相关 App 回归 | `validation/regression-030/` | 185 passed，0 failed，0 ignored，3101未选择 |
| 完整 Data 单元测试 | `validation/data-001/` | 566 passed，0 failed，0 ignored；412项数据输入与最终源一致 |
| Linux release | `validation/linux-release-031.json` | 实际构建0；保留溢出检查 |
| Web release | `validation/web-release-032.json` | 实际构建0；保留溢出检查 |

共751个不同测试通过，不代表完整 App 或全游戏测试通过。历史广回归3197 passed／21 failed／11 ignored且 `source_stable=false` 的记录继续保留，不能作为当前整库绿灯。

独立原 C 对照包括403820行控制器、117场景／48082行演示、640行相机、22组／844800像素背景、28组／1075200像素背包、928行／434176像素精灵、6组／2496像素数量、58组／534528像素 TM 说明、12组／1440像素箭头。原 ROM 指针另行证明 TM 文本来源；受控图形／系统服务叶子边界在各 oracle 凭证中声明，不把宿主对照称为整机 ARM／PPU 周期证明。

## 平台实际运行

Linux `runtime/native-actual-007/` 实际退出0，在默认8MiB栈下完成49288对生产更新／绘制：六课自然完成、TV／battle／voice／bag／TM／party六种真实 B 取消、普通背包注册再 SELECT、USE 后原背包返回、普通 SAVE，以及新进程冷读后 SELECT。独立 `native-arrow-actual-001` 另3395对更新／绘制，TV与TM完整对白各自然空输入等待12／21／30／39／48帧，验证完整文字与箭头背景、动画相位。两个驱动只在启动使用私有夹具，运行中不注入状态。

网页 `runtime/browser-actual-008/` 同一上下文依次完成真实 REGISTER、六课自然结束、普通 SAVE、完整 document 重载、Continue 和 SELECT，实际退出0，整段804.97秒。六种取消分别由 `browser-cancel-*-004` 完成；另 `browser-register-save-001` 独立补证注册和保存流程。这8轮均实际等待退出0，浏览器与上下文均关闭，页面／加载错误为空。四项实际请求的 HTTP200资源实体摘要与最终032 bundle匹配；全部使用物理键盘事件和自然RAF，不修改运行中的游戏状态。

两端完整 SAVE 比较82个顶层字段并逐项分类。BOX1物理第29格的私有夹具宝可梦保留全部42个字段；原队伍既有字段、背包、PC、图鉴、flags／vars／Quest Log 本体保持。只允许真实注册、普通 SAVED_GAME加1、自然时钟、明确旧档默认值，以及原 Continue／菜单对象备份产生的已逐值审计变化。网页因自然空闲后冻结，在NPC物理槽1／3／4保存 anim-pause backup及Quest Log对应0x2000位；其他位和成员完整相等，原 freeze/unfreeze 不清除这些备份。没有把空箱当作非空Mon保留证明，也没有把14项状态投影代替完整存档并集审计。

## 目视验收与边界

原生截图状态和VBlank可见缓冲相差一次回调。早期索引把当前 owner 的 waiting 当作可见全文完成，结论已撤回；原文件保留。独立整窗像素证明后续原图中的 `HELLO!`、`It's me!`、`types.` 完整存在，排除持续漏字。仍在14像素滚动的帧只证明字形存在，不算静止全文。

最终采用 `runtime/native-actual-007/review-pages-003/index.json`：117帧，包含8个TV静止全文页、28个BattleVO、10个Bag、61个样式和10个自然暂停箭头样本。Root直接查看更正后的TV页；其余109个源PNG与此前亲看原图逐项SHA相同。91组观察到的文字尚无合格的完整可见保留截图，不声称穷尽逐页或逐帧像素证明。网页最终15图已审核，Root另直接查看完整TM两行对白、四行 WATER PULSE 说明和透明箭头。

普通宿主背包仍是既有界面：实际注册与准确返回已验证，但其数量字形和注册标记尚未达到原生演示背包的视觉程度，列为后续父界面待办。原生运行使用生产 update/draw 的无窗口路径，不代表 Linux 桌面事件循环、GPU 或实体音频验收；网页未做稳定60FPS或其他平台性能结论。

## 复查与后续

在仓库根目录运行 `python3 assets/recreation-teachy-tv/verify-final.py`，核对当前选定源码、不可变副本、测试原日志、最终构建、运行终态／资源／取消／完整保存证据，以及旧Quest Log705／Pokedex4796／Photo2301／Slot2217项证据和旧台账前缀。

最终入口为 `assets/recreation-teachy-tv/acceptance.json`、`final-integrity.json`；原始运行结果中的 pending-visual 状态不改写，由独立最终视觉与运行审计补充。所有早期编译、驱动、截图资格和修复前候选保留，未冒充最终验收。自建8087服务器已实际等待回收，默认8080未动；ROM、规范检查点、包内存档、根存档保持本阶段起点字节，根槽先前历史例外继续保留。

本小部分完成，完整复刻仍未完成。邮件信箱、广剧情活动、普通父界面、广回归失败及其他 dotzuki 平台继续推进，版本差异和联机暂缓。本轮无提交、合并、分支切换或正式网页发布。
