# 台账（FRLG 复刻的进度与剩余任务）

> 这一页是**汇总**：全局进度、当前的门控数字、剩余的活。逐片的细节在
> `docs/PROGRESS.md`（每个里程碑的施工记录）与各片的
> `docs/regression-mNNNN/notes.md`（现场、证据、遗留）；门控的完整口径在
> `docs/TEST_REGRESSION.md`。本轮原作参考固定为 `pret/pokefirered`
> `037335f4c725d7c9aecdac87066f2002b4bd7e14`，目标为美版 BPRE revision 0；
> 可独立重跑的源码片段与范围说明随各批原 C 夹具保存。
>
> 当前状态更新于 2026-10-19；下方 M1090 等里程碑数字保留为历史证据。

## 当前交付状态（2026-10-19，整合后的 main）

**完整复刻尚未完成。** 城都、原火红与点击移动工作区的内容已整合到 main，
整合基线为 `53e46ab4`。十个旧 worktree 已回收，目前只在
`/home/jerry/develop/open-pokefirered` 开发；传统方向键与 A/B 仍是默认输入。
ROM、原始存档与历史验证资料保存在相邻的 `open-pokefirered-worktree-archive-20261018`。

本轮按用户 BPRE revision 0 参考修复：

* 删除十一条绕过船员和通行证条件的码头免费传送；枯叶市船员优先执行完整原脚本，
  不再被旧单行文本截走。实际原脚本测试已覆盖首次红莲岛 Bill 出航、Celio 初会取得
  Tri Pass、正常往返及 Rainbow Pass 菜单。活动岛路线检查道具与 enable flag 的组合；
  早先该路线的夹具代表已收到票，不能单独作为活动分发流程的实现证据。
* 删除名人堂自动赠送双活动船票的 Switch revision 0xA 专属行为；保留已有存档中的票。
  名人堂测试改由完整未改的原 C 函数以 `REVISION=0` 编译产生的 72 组输入输出约束，
  包含勋章、记录、统计、双票及完整相关旗标。原 revision 10 数据仅保留为版本对照。
* 解除四岛过时的手写地图脚本屏蔽，恢复原版劲敌接近、蛋的介绍、离场与 scene 1；
  删除每次进城就显示劲敌的替身。真实港口门首访及返港重访测试已通过。
* 单打补上 Snatch/Magic Coat 布置时遗漏的 PP；双方布置只扣 1，最后行动布置失败。
  单打与双打拦截分别支付原技能与 Pressure 对布置招式的额外 PP，保留永久 PP 同步和
  零值饱和。双打 Snatch 按原回合顺序检查四个位置，含同伴及连续抢夺。
* 双打 Magic Coat 检查真正被选中、经 Follow Me 改向后的目标；反射只按反射者对侧
  Follow Me 决定终点，不再重新经过 Lightning Rod。24 项新增布置／拦截验收已全部通过，
  不能据此宣称群体招式的逐目标流程已完整。
* 冒险回顾的真实标题／CONTINUE 四场景测试改用自给且含非空队伍、背包和箱子的私有
  存档，不依赖临时运行夹具。脚本覆盖检查修正动态文本空指针与已过时的校准注入；
  正常检查及四种故障校准均通过。这些覆盖数字只说明资产声明，不证明实际剧情可玩。
* Linux 调试程序启动前原先集中预留约 14.2 MiB 的主函数栈帧，默认 8 MiB 环境即崩溃。
  各启动模式和屏幕交棒拆入独立函数后，当前主分派局部栈降为 824 B；未扩大进程栈，
  窗口仍在主线程。默认栈的九种 CLI 路径、正常窗口启动及实际存档路线均已通过。
* 通关驱动的场景招式动作定位改为读取实际游标；原菜单循环，重复八次 Up 并不能
  将游标钳在顶部。真实路线已验证正确选中 Surf、教学 Waterfall 和后续剧情。

Linux 默认 8 MiB 栈的存档路线已实际完成：从原红宝石交付 checkpoint 出发，真实
Rainbow Pass 乘船、四岛首访、返港重访、独立进程冷读档、冲浪、薄冰／滑冰迷宫、
HM07 拾取和教学、攀瀑、科拿剧情及火箭队战斗；一战、零次白化，无 warp 或剧情值
注入。源 checkpoint 与冷读档的私有槽位字节校验一致。网页 Release 的实际 CONTINUE、
首访／返港重访、传统按键与点击无移动已通过，场景显示 60 FPS，未见加载错误；
截图已实际目视。本批应用回归 3831 项通过、零失败，11 项既有 ignored；最新运行仅
跳过本轮未改动的两项 PC 释放穷举检查（218624／258048 原 C 输入），两项均已在本轮
较早的完整基线运行中实际通过。默认功能的 Linux 构建、默认栈帮助／截图与缺少
debug-server 时的错误分支也已验证。验证记录保存在相邻的
`firered-recreation-validation-20261018`，不写入用户默认存档。

活动分发续批已接入真实商店问卷、独立标题菜单、两张美版英文卡片的离线接收、原始
876／1004 字节存档区及信使 RAM 脚本。社区保存的两张 WC3 信封在接收时按原 C
初始化收件人 CRC；直接读取旧存档不修复 CRC 或改写原始字节。卡片有效脚本前缀与
用户 ROM 一致；未用固定发票分支替代 RAM 指令。实际字段回归 9 项已通过，包含原
信使、原道具标准脚本／文本／fanfare、重复对话、背包满后重试、普通 SAVE、冷读档、
替换卡片后保留双票及队伍／PC／邮件／殿堂。问卷 5 项、混合 RAM／编译脚本返回栈
8 项、菜单保存／取消／失败事务 8 项、标题入口 7 项与私有存档槽回归均已通过。
两平台的实际窗口链已完成，详见下述验收；离线卡片载体不代表无线传输已实现。

双打群体招式已按原 MoveEnd 逐目标重入 canceller，含反射后的后续目标、原 chosen
身份、Pressure 与 Choice Band 归属；20 项专项及双打 553 项回归通过。单打保留原
ActionContext 交接，Choice 与 LastMoves 分别按原 MoveEnd 阶段归属，补齐 Encore
实际 accuracy／PP 顺序；14 项专项、5 项 called followup 及两条旧回归通过，三条
旧“拦截不能覆盖布置招式记录”的期待按独立原 C 修正。战斗部分已提交 `cad21d5d`。
活动菜单延迟 DMA 源失效已修，23 项菜单测试通过，含独立原 C 的 155 个完整回调、
626 条 palette API 命令／315 份三 bank 观察，以及原保存事务。Arc 持有源测试不等于
原 GBA 堆地址复用、完整 Main／IRQ／PPU 或全部菜单像素已证明。

卡片文本入口另补只读验证：拒绝末尾截断的统计字段；原始存档中的不支持文本进入
已有错误消息，不修复原始字节或 CRC、不替换待接收卡、不保存。四项新增回归保留了
真实卡死、首次保护后错误页仍留在加载状态的失败记录，修正后全部通过；合法完整
统计字段及原作对完整未知统计 ID 的跳过行为仍保留。

实际画面发现 font4 欢迎文本破损，已修正共享原生字形解码器左右半行的字节顺序，
未修改字体选择、配色或对白。3400 个原 C 字形记录逐一比较完整 packed 数据与裁切
像素，8 项回归从 6 红／2 绿修正为全部通过；字体修复已提交 `8eb178d8`。只读 debug
投影另有回归，确认读取状态不推进原生 printer／RAM／play time 或存档。

包含字体与异常卡片保护的最新冻结源应用回归为 3935 通过、零失败、11 ignored，
本次启用 debug-server，包含其 14 项既有接口测试；仅跳过上述两项未改 PC 释放穷举。
数据层同源运行 749 通过、零失败、1 ignored。Linux 默认 8 MiB 栈
与网页 Release 均已构建，六项本地 HTTP 产物逐一 hash 一致。两个平台均实际完成
Aurora／Mystic 两张卡片的标题入口、RECEIVE、CONTINUE、原信使领票、普通 SAVE、
独立进程／页面冷重启；首访还实际完成原 TEALA 教程，替换卡片后保留双票与原队伍、
PC、邮件和殿堂。验证只使用声明了问卷已解锁的私有 m34 副本，不是全新存档通关；
问卷自然输入另有 5 项应用测试。旧存档仅接受明确列出的 serde 默认字段迁移，
首次接收后的 canonical 数据则逐字段严格相等。ROM、用户默认存档与原 checkpoint
哈希均未变。两平台关键卡片、蓝字、KEY ITEMS 文本与冷读档场景已实际目视；网页
三次实测 60 FPS，零 JS／HTTP 错误，真实点击后 134 回调内位置与存档不变。
这不等于完整菜单像素、原 GBA Main／堆生命周期或全部活动剧情已经验收。

Linux 随后从上述真正领票后的普通 SAVE 副本出发，实际步行穿过森林、使用 CUT、
穿过地鼠洞到枯叶市；原船员完成脐之岩与诞生之岛的登岸、到达室外、返航和最终
普通 SAVE，途中六场真实野生战斗，未发生全队倒下。两个 SHOWN 旗标由原船员写入，
双票仍各一张；诞生之岛真实走近后看见原三角岩，没有注入剧情值或触发解谜。
返航截图中捕到淡出的画面未用于清晰视觉证据，改看下一次原船员菜单和最终码头。
这条路线不包含岛上解谜或传奇战斗；首次远距离 NPC 流式范围断言的失败记录保留。

Encore 执行入口续批已保留选中物理槽位，在真正出手前按原优先级读取无可用招式、
实际连招／充能锁和 Encore；不重排已经冻结的行动顺序。同名招式仍重新选目标，
槽位被覆盖时执行该槽新招式并解除 Encore，重复招式不能替换原槽位的 PP 归属。
真实 Metronome 叫出的 Hyper Beam／Skull Bash 保留与 LastMoves 不同的实际锁定 ID。
本批同时补齐 Recover 成功及满血失败前的 PP，终局后在目标重算前停止慢方行动，
以及 Lightning Rod 在睡眠、无 PP、obedience 和拦截检查后的提示时机。

新增专项 31 项全部通过，包含 Recover 双方／血量／PP／Pressure／执行方式的 48 组
控制，真实 Spore、Spite 形成的取消分支，及双方 eager／live 的终局 KO、自爆。
独立原 C 的 38 条执行入口记录已实际复现；双打 13 条逐项比较目标、槽位、RNG 和
redirected 标记。原回合末完整函数仅作为源码证据保存，未宣称整个原 C 战斗引擎、
伤害与控制器已运行。应用广泛回归为 3966 通过、零失败、11 ignored，仅沿用前述
两项未改 PC 释放穷举的过滤口径。
可独立重跑的[原 C 夹具](../assets/recreation-battle-pp/encore-execution-native/README.md)
保留完整提取来源及可执行范围。

Linux 默认 8 MiB 栈实际遇敌已先复现旧行为：Rattata 上回合 Tail Whip，Wobbuffet
快速 Encore 成功后 Rattata 却仍用 Tackle；修复后的实际按键流程已重复 Tail Whip。网页
Release 同场景也已实际通过，速度 71 大于 8，Encore 成功后同回合只用 Tail Whip；
冷刷新再 CONTINUE 恢复原私有存档，三次实测 60 FPS，零 JS／HTTP／请求错误。
六项本地 HTTP 产物与磁盘 hash 一致，浏览器实际加载的 WASM 也逐次校验。两平台
均只使用声明了队伍与位置的隔离普通 SAVE，遇敌与回合使用真实方向键、A/B，
没有注入 LastMoves、Encore 或排队动作；这些场景不代表整段主线已经通关。
用户 ROM、默认存档和原 checkpoint 哈希保持不变。外部浏览器驱动的响应缓存、
遇敌过渡等待失败与中途打印截图均保留，未作为产品回归或完整消息视觉通过。
最终按实际消息存在期间连续取图，两平台的 Encore 成功及前后 Tail Whip 完整消息
均已逐张目视，网页还查看了实际 FPS 与冷读档回场；完整动画和原 PPU 分拍仍未据此
宣称等价。

治疗与双打叫招续批补齐了天气布置、WeatherHeal、Rest、Stockpile／Swallow、
Heal Bell／Aromatherapy 的单次 PP 前缀，保留物理槽、叫招与拦截重放的不同归属。
晨光／光合作用／月光统一使用原整数运算：晴天为 `20 * maxHP / 30`，其他天气
为四分之一，无天气或存活的 Cloud Nine／Air Lock 压制时为一半；最低 1，再钳到上限。
Rest 按原失败优先级处理 Uproar、Soundproof、Insomnia／Vital Spirit 与满血，成功
写入三次睡眠计数。晨光星簇的父子回调、共享随机数与清理已按原 C 生命周期接入。

双打从实际招式游标保留物理格到选择目标、排队和恢复行动；Metronome 与 Nature Power
由实际叫出的招式脚本支付调用者 PP，使用叫出后真正目标的 Pressure，不再重复扣除。
原 chosen／current／printed／last／resulting 各记录分别交接；接棒换入清理 current 的
原行为和 MoveEnd 的 Choice Band／历史记录阶段另有成功、失败及叫招对照，未用全场
快照回滚覆盖换入状态。43 项本批专项、31 项既有 Encore 专项均通过；广泛应用回归
4009 通过、零失败、11 ignored，仍只过滤前述两项已实际通过、此次未改的 PC 穷举。
978 个构建输入在测试及两平台构建前后哈希一致，Linux 保持默认 8 MiB 主线程栈。

可自给重跑的[本批原 C 夹具](../assets/recreation-battle-pp/native-action-followups-002/README.md)
已由独立命令重编并校验六模块、七份 trace 共 414 行。完整原函数与实际执行分支、
宿主允许的入口条件、只保存未执行的源码均有明确边界；HP 应用、完整 MoveEnd／
战斗 VM、原图像／OAM 调度和整回合不能从这些片段的通过推定等价。

最终 Linux 与网页产物均真实遇敌并执行 Sunny Day→Moonlight：声明的私有 Clefable
存档 HP 38／155 回复到 141，月光 PP 5→4；旧产物实测只到 76 且未扣 PP 的失败
保留。Linux 的独立 Morning Sun 场景从 34／148 回复到 132，PP 5→4，星簇出现与
消失的实际截图已目视。网页实际加载的 WASM、六项 HTTP 产物均与冻结构建哈希一致，
三次显示 60 FPS，零 JS／HTTP／请求错误，冷刷新 CONTINUE 恢复原私有槽位。
该批当时仍有 HP 在招式文本／动画期间提前更新的问题；下述控制器续批修复了
成功回复分支的交接，回复量、PP 和星簇生命周期本身不作为完整治疗时序的证明。

治疗控制器续批已将单打 WeatherHeal、HealHalf、Rest 与 Swallow 的成功分支接入
实际脚本／控制器推进：原生打印器结束后播放真实动画 VM；含替身时执行本体／替身
切换；血条使用永久队伍旧 HP 和原始有符号回复量，等待原 HpBar 的终端回调后才在
datahpupdate／SetMonData 阶段提交战斗与队伍 HP，下一回调开始原生编号 75 恢复文本。
Rest 保留旧状态图标直至原状态控制器，并写三次睡眠；关闭动画保留原 32 次暂停，
SE 忙碌的第 30 次观察实际停止两个 SE 播放器。Main 动画的脚本与精灵／任务尾部
分阶段调用，脚本 EOF 后仍运行同帧尾部；未改其他动画调用者的既有 tick 顺序。

可自给重跑的[原 C 控制器夹具](../assets/recreation-battle-pp/healing-controller-native-003/README.md)
四份 trace 共 6134 行均实际重编一致，含 2992 次血条回调的逐条 Rust 对照。
新增与校准后的治疗专项 14 项、既有前缀 23 项、Encore 31 项、动画阶段 3 项和真实
SfxBus 停止测试均通过；当前广泛应用回归为 4027 通过、零失败、11 ignored，仅跳过
上述两项此前实际通过且本轮未改的 PC 穷举。测试、Linux 调试／默认功能构建、网页
Release 构建的 30727 项可见输入初末哈希均一致。旧提前提交失败与旧 Step::Attack
观察器失败均保留；旧观察器改为验证真实 Main VM，没有以 Arm 意图替代动画完成。

实际 Linux 路线进一步发现伤害后的永久队伍 HP 未更新：Tackle 后战斗 HP 为 34，
队伍仍 37，导致随后血条 37→135 后跳到 132。已在伤害 datahp 最终生存钳制后补原
REQUEST_HP_BATTLE 的永久 HP 写入；替身命中不写本体，变身只写原成员 HP，保留身份与
招式。新增真实 Sunny Day→Tackle→Morning Sun 回归在治疗动作创建前即检查同步。
新 Linux 产物默认 8 MiB 栈同路实测 34→132：242 次 Main 电影观察保持 34，99 次
血条观察正确起止，终端确认仍为旧 HP，下一 CB1 战斗与队伍同为 132，再显示完整
恢复文本；PP 5→4，后续敌人正常行动、菜单返回及新进程冷读档均通过。

网页真实 CONTINUE→遇敌→Sunny Day→Morning Sun 的本次敌人使用 Tail Whip，HP
37→135，238 次电影与 97 次血条观察、完整恢复文本、PP 5→4、冷刷新 CONTINUE 均
通过；不能把此路线当成网页 Tackle 数据同步的单独证明。六项 HTTP 产物与本地哈希
一致，两次实际浏览器 WASM 响应均校验，三次实测 60 FPS，零 JS／HTTP／请求错误。
两平台关键电影、血条中间值／终点和完整文本均已目视。Linux 默认功能另通过默认
栈帮助、Route1 实际渲染与缺少 debug-server 时的错误分支。所有实际验证使用私有
普通 SAVE，冷读前后槽位字节相同；ROM、用户默认存档和原 checkpoint 未改。
记录在相邻 `firered-recreation-validation-20261019/healing-controller-runtime` 与
`healing-controller-qa`。这些证明成功回复尾部，尚不证明完整攻击取消／PP 前缀的
逐帧交接、整个战斗 VM、全局 Main／IRQ／PPU 或完整游戏；该治疗批当时尚未接通
Present 独立入口，下述续批才补入单打的随机数／类型和动画分支。

Present 续批从已完成的攻击取消边界接入单打独立脚本：命中检查、原生 used-move
打印、物理槽位 PP 控制器、类型检查之后，才抽一次原低字节选择 40／80／120 威力
或目标最大 HP 四分之一回复。未命中、Protect、Lock-On、半无敌及 Ghost／Wonder
Guard 的原标志与 RNG 次序分别保留；满血保留原标志并打印原生编号 76，受伤治疗
只清 DOESNT_AFFECT_FOE，不将 Wonder Guard 的 MISSED 一并清除。成功回复继续使用
真实目标控制器，等待影片和血条结束后才提交 HP，并输出完整原生编号 75。

伤害分支使用完整原版 NORMAL 基础算式的整数顺序，保留暴击的攻防阶段旁路、
Reflect／灼伤、徽章、能力及道具的先后取整，再执行类型与随机调整；Studio 的
两类能力规则及持有物规则仍只应用一次。动画包保留调整后的有符号 32 位值，包括
替身、过量伤害和保命后为零的边界；共享 HP／Bide 累加器仍有 u16 适配边界，不能
据此称整个原生伤害 ABI 已完成。Present 的即时治疗查询、礼物飞行／停留、治疗粒子
和爆炸／蓝星的原 image-END 生命周期已接入真实动画 VM。双打仅补实时与排队动画的
实际伤害包绑定，双打 Present 的完整选择器、目标回复和满血脚本仍未实现。

可自给重跑的原 C 证据分别为
[选择／类型](../assets/recreation-battle-pp/present-branch-native-004/README.md) 16608 行、
[命中／打印／PP 前缀](../assets/recreation-battle-pp/present-branch-native-004/prefix/README.md)
6672 行、[基础伤害](../assets/recreation-battle-pp/present-damage-native/README.md) 15272 行
与独立高伤害诊断一行，以及[动画回调](../assets/recreation-battle-pp/present-animation-native/README.md)
3834 行，均已实际编译一致。这些分别是明确准备输入下的原命令／算式／回调证明，
不是完整 GBA 战斗 VM、堆／OAM／VRAM、可听 PCM 或整回合的 C 重放。

当前冻结源的 Present 动作专项 17 项、动画 3 项、算式 2 项、双打包 2 项及既有
治疗／前缀／Encore 68 项均通过；广泛应用回归更新为 4051 通过、零失败、11 ignored，
仍仅跳过上述两项本批未改的 PC 穷举。新增测试先前的即时任务存活观察器错误及
自定义名称夹具校验失败均保留，修正后没有删除倍率、阶段或 VM 分支断言。测试、
Linux 调试／默认功能及网页 Release 四次构建的 30765 项输入初末哈希均相同。
Linux 默认功能在原 8 MiB 栈通过帮助、Route1 渲染与缺少 debug-server 的错误分支。

实际 Linux 从合法普通 SAVE 副本出发，真实遇敌、False Swipe 降到 1 HP、换上
Delibird 后，第 4 次自然 Present 回复目标 1→4、PP12→11。253 份 Main 影片和
13 份血条观测保持战斗／永久队伍旧 HP，终端回调后才提交到 4，随后完整显示原 75。
初审错误地要求没有文字任务的影片帧也具备 printer 投影；原 inconclusive 原样保留，
新审计器通过同一 654 行真实动作重审，并在同一未改私有槽位另起实际进程补齐冷读。
两进程均以实际 /proc/exe 哈希及原 8 MiB 栈核验，冷读回 Route1，槽位仍为原始字节。

网页实际标题 CONTINUE、草丛遇敌、False Swipe、换人后，第 2 次自然 Present 回复
目标 1→5、PP14→13；248 份 Main 与 11 份血条观测保留两类旧 HP，Q8 显示值从
256 到 1280，数据提交后再完整显示原 75。首载与冷刷新两次实际 WASM 响应均匹配
新产物，六项完整 HTTP 产物哈希一致，三次实测 60 FPS，零 JS／HTTP／请求错误，
私有 SAVE 冷读前后字节相同。原浏览器驱动的入场竞态、结算时多按 A 及缺少一次
入场确认三次失败均保留；新驱动仅确认一次原初始问候，行动结算被动等待，不自动
再次选招。两平台影片、血条、完整文本与冷读场景及网页 FPS 已实际目视。

满血独立对照也实际完成：Linux 第 13 次自然选招才抽到 FullHp，之前保留十一场
伤害及一次命中失败；目标 15／15、PP3→2，202 份控制器观测无影片、血条及
HealthBar／DataHp／HP 控制器阶段，完整显示原 76，再另进程冷读原私有 SAVE。
该首审同样因合法无 printer 帧中止，原报告保留，新报告重审同一动作并独立补冷读。
网页第 9 次抽到 FullHp，目标 14／14、PP7→6，198 份控制器观测无上述 HP 流程，
完整原 76、冷刷新、两次实际 WASM 响应和三次 60 FPS 均通过，零加载／JS 错误。
两平台全部实际验证保持 ROM、默认存档与原 checkpoint，记录在相邻
`firered-recreation-validation-20261019/present-runtime-qa`。这些是声明了队伍／招式的
合法 SAVE 实际动作验收，不是自然取得 Delibird、全新主线通关或全局 Main／IRQ／PPU
及完整游戏已完成的证明；动态 Enigma、原生链接标志及完整双打脚本仍有独立边界。

诞生之岛在同一最终 Linux 产物上从先前真正领到双票的普通 SAVE 副本继续：实际船员
登岛、十一处三角岩交互、Deoxys Lv30 遭遇、消耗已有 Master Ball 捕获入 PC、普通
SAVE 均通过。新进程冷读档保留捕获／隐藏旗标及完整 Deoxys 数据，再走真实出口与
轮渡回枯叶市 SAVE；没有 warp 或剧情／捕获注入。驱动按 A 产生的昵称为
`AAAAAAAAAA`，未宣称默认昵称保持。这条路线承接 m34 之后的验收，不是全新主线
通关；脐之岩的凤王／洛奇亚此前尚未遭遇，下述普通存档续行已补这一范围。ROM、默认存档、原 checkpoint
哈希均未变；本轮仅在唯一 main 工作区推进，没有新建 worktree 或发布远端网页。

脐之岩随后使用上述单打续批 Linux 产物（SHA `2d43f038…`），从真正返回枯叶市的
普通 SAVE 副本连续推进。真实护士、PC 换队及商店售出已有 X_ATTACK／购球后，
由原船员出航，实际走完港口、洞穴分岔、凤王山顶与洛奇亚地下路线共 22 张地图；
原坐标演出和对象交互分别进入两只 Lv70 战斗。凤王自然投 7 球、洛奇亚自然投 4 球
均未捕获，之后均正常 RUN；洛奇亚实际被 Spore 催眠，离图重进后对象仍可见，
未错误设置捕获／击败隐藏旗标。这不证明捕获成功后的隐藏与后续分支。

同一续行真实乘船返回枯叶市 `(23,32)`、普通 START／SAVE，并另起默认 8 MiB 栈
进程冷读。最终私有槽 `d2be4024…` 的队伍 HP／PP、旗标、双票与图鉴严格一致，
新增 seen 仅 HO_OH／LUGIA，caught 没有增加；此前捕获的完整 Deoxys 数据保持。
源 SAVE、ROM、默认存档和原 checkpoint 的哈希不变，未注入移动、战斗、HP、RNG
或剧情结果。实际演出、战斗、睡眠与返回／冷读截图已目视，详细动作和原驱动失败
记录保存在相邻 `firered-recreation-validation-20261019/navel-rock-continuation-native-001`。
这是已有合法活动票存档的连续遭遇／逃跑验收，未声称自然捕获成功、全新通关、网页
脐之岩实测或完整原生战斗／地图资源生命周期已完成。

上述单打批次后的双打 Present 候选 005，已接入四个原物理位置的命中／文字／
物理 PP／属性／随机效果前缀、负伤害回复与满血失败脚本、实际 Main 动画、目标血条及
DataHp 提交，再交回目标 MoveEnd。共享 NORMAL 基础算式保留原双打 Reflect 的
`2 * (damage / 3)` 顺序与 absent 判定；永久 PP 按实际物理招式槽回写，修正重复招式
串槽及临时招式污染。单打同时补普通随机未命中时 Ghost／Wonder Guard 的原结果旗标。
新增原 C／原字面串证据为 18120 行双打基础伤害、2760 行命中边界、88 行血框受击回调
及 12 条原文本字节；挺住、气势头带及不太有效的提示保留原前缀、换行和单个省略号。

当前专项 58 项全通过；应用回归 4074 通过、零失败、11 既有 ignored，仍仅跳过前述
两项旧 PC 穷举。测试、Linux 调试／默认功能、网页 Release 四次构建的 30794 项输入
初末哈希相同；单元测试线程使用 64 MiB，Linux 实测主线程保持原 8 MiB。最终 Linux 调试产物为 `5aa3ee3f…`，网页
gzip 为 `997ee057…`，未发布远端。构建前的生命周期借用错误及此前所有失败轮次均保留。

实际方向键／A／B 已从声明队伍的普通 SAVE 进入 Route8 原训练师双打：Linux 同场
第二次自然 Present 将队友 Scyther 41→61／82，PP14→13，498 份 owner、253 份
实际 Main VM、22 份血条及原 75 完整通过；网页自然 Present 将敌方 Clefairy
1→16／62，PP15→14，523 份 owner、244 份 VM、16 份血条及原 75 完整通过。
两次动画和血条阶段均保持目标战斗旧 HP，到真实 DataHp 才提交。实际影片、血条与原提示
截图已目视。玩家场合同时检查真实 `player_party` 物理格；敌方 host 尚无独立全局 party bank，
其队伍值是原活跃目标数据的保留投影，不能据此认证完整敌方队伍存储。
网页该动作因旧审计器误拒合法 `HealingEffect2` 子调用而先失败，原件保留，
按完整原调用链修正的只读审计器 `388099c5…` 对同一原始记录独立重审通过；另开新
context 补普通 SAVE 冷读、六 HTTP、两次实际 WASM 响应及三次 60 FPS，槽位字节不变。
这不是原失败进程同 context 的刷新，也不证明未保存战斗状态持久化。

验证脚本的短方向键、松键回调漏采、旧式结算分页及关闭竞态均保留原失败记录。
审计器另按原 Main 每 callback 一次 VBlank Random 与实际帧差核对完整 LCG，不能冻结
全局随机数；原 Random C 的 88 行、5 个合成正控与 36 个负控及独立复核通过，
这些合成记录不作为游戏实测。网页随后同场第二次自然 Present 将队友 74→82／82，
PP14→13，241 份实际 VM、10 份血条和原 75 通过；独立满血试验保持 82／82、
PP15→14，250 份 owner 完整显示原 76，没有 VM／血条／HP 控制器。两场也完成
六 HTTP、实际首载／冷载 WASM、普通槽冷读及 FPS 检查；同场首招的自然伤害结果保留，
未把整场 `requested_full_pass=false` 改写成通过。Linux 另一次自然伤害试验已正常获胜、
回 Route8、普通 START／SAVE，并用同一默认 8 MiB 产物另起进程冷读：
`TWINS_ELI_ANNE` 已保留，训练师计数 175，Scyther HP82／PP[38,34,30,30] 与
Delibird HP67／Present PP14 保留；私有普通槽为 `35e940c8…`，原 checkpoint、ROM、
默认存档及准备 fixture 均未变。这条分支不是敌方治疗。
Linux 随后的 `full-013` 在同一默认 8 MiB 产物中正常使用两瓶 Super Potion、
两瓶 Potion；第五次自然 Present 触发满血原 76，82／82 保持不变、PP11→10，
243 份 owner、165 个连续真实 VBlank／LCG 交接通过，实际 VM／动画／血条均为零。
实际满血文字、药品回复页面已目视，独立重审零违规／零缺样；正常获胜后 SAVE
`dbe16e53…` 再另起进程冷读，位置、全队、背包、钱、训练师、旗标及图鉴一致，
保护文件不变。此前四次自然伤害完整保留。旧 Linux 敌方回复采样的 40 个目录均已终止，
敌方回复仍未通过；新的 29 HP 前置不冒充此前 1 HP 场景通过。
完整明细位于相邻 `firered-recreation-validation-20261019/double-present-native-runtime-002`
与 `double-present-runtime-qa`。未据此宣称原 ARM IRQ、完整战斗 VM、全新通关或全部平台完成。

双打随后接入每个选定行动的结束所有权：实际招式／文字／控制器返回后，才处理
倒下、经验、升级／学招与替补，再放行后续行动和回合末。行动者自己的 incoming move／
type 在该边界清除，独立 source 保留；晚到攻击可合法跨回合留下记录，不能整回合清空。
普通换人走 End2→TryFinish，AI 药品和宝可梦之笛走 FinishAction；被替换位置的旧行动
取消，第四个行动也必须完成清理后才进入天气。内部单独招式效果入口保留其 MoveEnd
边界，不再冒充完整选定行动。真实升级／SMOKESCREEN 学招选择期间不装入替补。

Conversion2 的双打消费者改用共享原表选择器，包含 LastLanded 与真实 MULTIPLETURNS
资格、原随机行拒绝、1000 次有效候选及原回退细节。独立原 C／BPRE0 ROM 地址对照保留
5276 个选择场景的完整随机流；其中严格 C 域的 728 个越界场景仅在真实 ROM 地址域验证，
不冒充严格 C 通过。355 个原招式效果的两回合判定另行对照。新增 15 项实际四行动队列
回归及 4 项选择器回归通过；双打 623 项通过，完整应用 4094 项通过、零失败、11 项既有
ignored，仅未重跑前述两项不变的 PC 穷举。新 test／Linux 调试／默认功能／Web 四构建
30846 项输入初末一致；调试 Linux 为 `0492b013…`。只读自动观测已接通两宿主的
行动结束、四个 incoming bank 与回合字段。初版网页 `8cc41989…` 实测完成 12 次行动，
但 rAF／重绘发布在三个结束点缺帧，原 exit2 与记录保留。实际 Dotzuki 事件循环可合并
重绘，故网页调试状态改在每次真实 update 后发布，并发出只读事件；draw 不再重复发布。
这次 Web 独立构建的输入初末一致，应用源码与已通过回归／Linux 产物完全相同，最终
网页 gzip 为 `c391f3e9…`。新事件观察实测 4430 次连续发布，其中 3879 个战斗回调、
12 次行动结束，零缺样／零违规；六 HTTP、首载／冷载实际 WASM、普通槽原字节冷读与
保护检查通过。软件渲染且启用调试的 FPS 为 52／56／58，不据此称正式平台稳定 60 FPS。
三次 Present 是未命中、40 和 80 伤害，未取得治疗或满血 76 样本。实际文字、影片／血条、
传统命令菜单和冷读场地 PNG 已目视。原失败 RED／早期 14 项整合失败全部保留，未发布远端。

同一 `0492b013…` Linux 产物以私有普通 SAVE 中声明的合法 Porygon／Delibird 队伍，
实际方向键／A／B 进入原 Route8 双打。Agility 后原 Jigglypuff 的晚到 POUND 将
Porygon 79→73，并留下新 Normal 命中；下一回合 Conversion2 物理槽 PP30→29、
实际变为 Ghost，后续 Normal 招式真实无效。八次行动均结算，行动结束清除 move／type
并保留清理前的独立 source；这是晚到命中的正对照，没有冒充无晚到命中的失败场景。
第一次清场遇到合法 Disable 提示，外部驱动误要求目标选择而 exit1，原记录保留。
第二次仅让外部驱动依实际可用招式选择，正常药品／攻击获胜、START／SAVE，再另起
进程冷读；普通槽 `6b63506c…`，位置、队伍、PP、背包、钱、训练师、旗标和图鉴一致，
`TWINS_ELI_ANNE` 保留，Porygon73／PP[27,29,20,18]、Delibird67／Present11。
主线程实测仍为默认 8 MiB；不把未捕获的冷读 `/proc` 冒充独立资源采样。声明 fixture、
原检查点、ROM 与默认存档保持。实际成功提示、战斗和冷读 PNG 已目视；详细记录在
相邻 `firered-recreation-validation-20261019/double-action-finished-native-runtime-002`
及 `action-finished-runtime-qa`，完整主线与活动并未据此完成。

上述产物暴露的双打通用 MoveEnd 历史缺口已在续批修复：实际脚本逐目标提交
Choice→SWAP→LastMoves／Resulting／Landed／type／独立 source，再进入选定行动的
ActionFinished。记录来自实际目标和结果位，不用 HP 增减判断命中；自身状态、失败、
首段蓄力、替身及群体招式也走该生产入口。失败保留原 type 的边界与更早的命中检查
主动清空两寄存器的边界分开；NONE 与 UNAVAILABLE 保持区别。Bide 释放的两个原脚本
再次进入 canceller 时补齐 OBEYS，中间储能回合保持原语义，不重抽服从或重复扣 PP。

双打 Conversion2 已接完整控制器流程：原 used4 打印／ACK→物理槽 PP／永久 PP ACK→
原选择器→真实四位置动画／替身退回→原 73 与冻结 FD03/type/FF 缓冲→打印 ACK 后
64 次等待→MoveEnd／ActionFinished。失败走 32 次暂停、FAILED、原 229 与相同等待；
关闭动画走原 32 次暂停／返回。原短属性名 FIGHT／ELECTR／PSYCHC 保留，叫招只付
调用者物理槽的 PP。Conversion2 方块、image／affine 与 alpha 回调已从固定占位转为
实际 VM 执行；8545 条原回调、8 组原 image／affine 4200 行及有限像素帧另行对照。
通用历史、Choice／SWAP 和真实命中前缀各有可重跑的完整原 C 函数夹具，未称整条战斗 VM。

最终 candidate006：Bide 三项、双打 643 项及完整应用 4118 项通过、零失败；11 项既有
ignored 与前述两项未变 PC 穷举不计通过。test／Linux 调试／默认功能／Web 四构建均
实际退出 0，同一 30935 项源码和证据输入初末一致，集合 SHA 为 `fa0621d5…`。
新增测试曾有段落末尾空页和跨回合旧 receipt 两种观察错误，均保留失败再按真实显示页／
实际回合序号修正；candidate005 的已知失败全量重跑在 7 秒时主动终止，未计作通过。

Linux `d02808bc…` 实际完成原 Twins 六回合、Conversion2 变 ROCK、单次 PP30→29、
451 连续动作回调及正常胜利／SAVE／新进程冷读，普通槽为 `c1729f7c…`；独立 26 项
审计通过。该完整实跑产物在 Bide 窄修之前，不能冒充后续新二进制；两者生产差异已逐
字节核为仅 Bide 的 OBEYS 补位。最终 Linux `aead5119…` 另实际跑标题、CONTINUE、
回 Route8 与独立冷读元数据，四个进程各自捕获实际 executable 和默认 8 MiB 栈；
保存内容／保护件不变。标题截图流程与调试元数据进程分开，不冒充同进程可观测交棒。

最终 Web gzip `1a974d1a…`：试验 002 实际变 STEEL，516 连续 C2 回调、73／动画／
PP／64 次等待和命令返回独立核验通过，后因验证脚本截图重名退出 1，原失败保留。
修订脚本仅增加真实背包退出的只读等待及截图中的实际队员槽号；试验 003 实际没有
可用 incoming 记录，自然走失败分支，264 回调、32 次暂停、229 和 64 次等待通过。
003 报告截点的 4492 次发布与完整 raw 的 4754 次发布均独立核实连续；其中 3951 个
战斗回调审计前缀／12 次行动结束无缺样／违规。六 HTTP、
首载／冷载实际 WASM 门禁及保护检查通过，软件渲染调试 FPS 为 52／58／60。
003 清场遇到自然倒下后按预设停止，没有完成新战斗 SAVE；冷读的仅是原普通 fixture
`a4fe777a…`，不能算作新进度保存。成功／失败／冷读和 FPS 实际 PNG 均已目视。
详细边界、哈希和原失败记录见 `docs/regression-double-conversion2/acceptance.json`，
原始运行材料在相邻 `firered-recreation-validation-20261019/double-conversion2-director-runtime-001`。

上述双打批次仍没有完成全部 raw battle-script 寄存器／栈、SpecialStatus 字节 ABI 或一般入场
道具／特性脚本对原全局 attacker 的副作用。单打仍缺独立 LastLanded／source 与统一
行动结束所有权，其 Conversion2 仍使用旧简化选择流程，须继续迁移；网页本批新进度
SAVE 的自然倒下后完整清场验证亦未完成。未发布远端，完整复刻目标仍在推进。

### 单打行动收尾与 Conversion2（2026-10-19）

在上述双打基线上，本批已接单打 LastLanded／LastResulting／source、
真实结果标志与动态属性，以及独立 selected-action 所有权。MoveEnd 先于经验和替补；
叫招沿用同一行动，Pursuit 只走切换子脚本的部分 MoveEnd，随后保留追击者的 TryFinish
行动槽。玩家倒下后走真实方向键／A/B 必选队伍菜单。Conversion2 已转入原生 used4／
物理 PP 与永久队伍 ACK／完整原表选型／真实动画／73 或 229 打印／64 回调等待流程。

首轮候选 004 的全应用回归为 **4141 通过、14 失败、11 忽略、2 项既有 PC 穷举过滤**；
原失败记录仍保存在相邻验证目录 `healing-controller-runtime/single-moveend-c2-full-004`。
随后已补 Present 实际前缀／失败标志，旧夹具改为真实命令 pass、行动结束和必选替补
回调，并明确区分 NONE／UNAVAILABLE。旧 C2 用真实 Water Gun 提供 incoming 历史；
golden 只补原介绍阶段的构造空闲字段，不由实际回放生成预期。

候选 `single-moveend-c2-candidate-006` 编译通过，30944 文件构建前后相同；二进制
SHA256 为 `e4091843a9b65ac5c7ae563c4b00e60e225c4812ac7d841e5d2fadaf416b86f1`。
10 项 MoveEnd（含完整原 C 的 24／10／40 行两 bank 对照）、9 项行动 owner 已通过；
本轮 9 项原生单打／6 项双打 Conversion2，以及真实 Game 倒下／必选替补／Revive
回归通过。全应用回归为 **4158 通过、1 失败、11 忽略、2 项既有 PC 穷举过滤**。
唯一失败是新增真实 AI 道具用例暴露的永久队伍持物提交遗漏；现已仅同步真实消费的
持物与治疗的主状态字段，保留 Transform／临时招式和物理 PP。普通道具的 End／
TryFinish 与投球失败、幽灵躲球的 FinishAction 已明确分开。候选 007 全应用回归
**4160 通过、0 失败、11 忽略、2 项既有 PC 穷举过滤**，Linux 调试／默认与网页
构建通过且均使用同一 `b5af376d…` 输入快照。

007 实际网页走通自然 C2 失败（264 回调）和 BITE／DARK 入击后的 FIGHT 成功
（516 回调），完整原 C 选型、LCG、PP、电影、32／64 等待、各自 MM／AF 已独立
审计；全 raw 为 5355 次首载与 500 次冷载连续发布，实际 FPS 56／60／59。
Linux 首次脚本只按一帧方向键而停在转身，原失败保留；仅修脚本保持方向至实际移动
后的第二次运行走通失败／STEEL 成功、胜利、新普通 SAVE 和冷读。两端新存档分别为
`7d2abffc…`／`a64f2aa8…`，HP／物理 PP 与保存经验字节核对通过，个人存档和源
fixture 均未变；未据未公开的 live XP 字段宣称实时经验观测。

实际终场审查又发现 007 仅记录 9 次 AF：最后一击后提前进入胜利；原作还会对剩余
敌方 selected slot 执行保留 actual attacker 的 Outcome override AF，之后才交给
BattleWon。008 已补独立 pending outcome 与实际队列收尾，并增加玩家／敌方先手
最终 KO、末位 KO、Pursuit 后替补踩 Spikes 最终倒下四项真实队列回归；不会向旧记录
捏造第 10 次回调。原 007 C2 局部链路通过与这一终场修复验收分开记录。

最终 `single-moveend-c2-candidate-008` 全应用回归 **4164 通过、0 失败、11 忽略、
2 项既有 PC 穷举过滤**；45 项新增单打模块测试包含 MoveEnd10／owner9／flow17／
C2单打9，原双打 C2 六项同时保留。测试、Linux 调试／默认与 Web 构建均实际退出 0，
30944 文件输入初末相同，集合 SHA `fc5b06c7…`；测试二进制 `781c18e7…`，
Linux 调试 `980a2873…`，默认 `344b180a…`，Web gzip `8cbe7132…`。

新 Web002 实际标题 CONTINUE、方向键／A/B 到 Paige 单打，自然走 C2 失败264回调，
DOUBLE_KICK／FIGHT 命中后成功变 BUG508回调；完整原 C 选择器恰为2次随机抽取。
5586 次首载与503次冷载发布连续，10次 AF 均真实记录；第9→10次仅两次VBlank随机
推进，没有再次使用敌方招式、改写历史或重复扣玩家PP，之后才交胜利流程。
实际清场／SAVE／页面冷载后的标题 CONTINUE 成功，新普通槽 `8475ad1c…`，
Porygon HP43、物理PP[28,27,20,16]，Paige已击败；六HTTP与实际首／冷载gzip核对
通过，实测FPS49／58／60。报告中的5355次是FPS采样前截点，不冒充完整raw总数。

新 Linux003 使用同一008不可变产物，实际 C2 失败264回调、BITE／DARK 后变 STEEL
516回调，原C选择与全LCG流独立核对；4254条warm记录包含1条起点快照及4253次
真实input_frame，另1条新进程cold只读快照不称输入回调或网页发布。真实第9次AF
frame11980434，第10次frame11980436保留attacker0并收尾selected enemy1，再进胜利。
普通SAVE `a64f2aa8…`、HP52／PP[28,27,20,16]与冷读一致；两个实际子进程分别捕获
`/proc/PID/limits` 原文，栈soft均8388608字节，没有提高Native栈。Native使用普通槽
调试host入口，未据此宣称原生标题交棒；清场末截图为fade黑帧，不冒充可见回场画面。

两端新SAVE中的Porygon经验27337→28202已核保存字节；运行时未公开live EXP，
不以等级代替经验观察。敌方普通PP未在Single调试wire公开，直接不扣敌方PP的证据
来自真实队列单测；运行审计覆盖其余可见的无额外行动／历史／HP／RNG／动画副作用。
原229、属性73、方块动画与实际冷读PNG均已目视；独立原C／打印器ACK及全局AF／
SAVE审计通过，个人存档、ROM、原检查点和c172源fixture保持。详见
`docs/regression-single-conversion2/acceptance.json`，原始失败与实跑证据留在相邻
`firered-recreation-validation-20261019/single-conversion2-director-runtime-001`。
最终验收后只更新文档，编译过的源码／资产／测试输入逐字节保持。未发布远端。

原 case6 特性的 pending-flags／逐个脚本回调、全部原始寄存器／脚本栈 ABI、其他
历史读取者仍需后续迁移；训练师挡球的消费、动画和行动入口仍是独立缺口，本批没有
补齐。完整主线、支线、活动剧情连续通关及全部 dotzuki 平台交付
仍保持原范围，完整复刻目标尚未完成。

仍需完成的实质工作包括：完整主线、支线和活动剧情的连续通关；原生 Main、地图加载、
门与回场的完整回调／资源所有权（轮渡仍有固定 160 帧替代）；
双打 Present 剩余自然分支验收、单打其余历史读取者与完整入场／道具脚本迁移、
独立敌方队伍 bank、完整共享伤害寄存器 ABI、治疗其余失败／前缀的逐帧交接、Refresh／Pain Split 等其余 PP 前缀，
Sleep Talk／Assist／Mirror Move 等其他叫招与历史记录读取者；活动菜单其余 prompt
分拍、新闻箭头／stamp 与原堆／主回调接入；其余活动岛解谜与传奇遭遇的连续验收；其余 dotzuki
平台交付。活动 RAM 的其他生产指令与新闻内容也未据此宣称完整。

## 历史交付状态（2026-10-17，progress033）

**完整复刻尚未完成，当前仍有实质流程缺口。** 已接入产品的近期修复包括学招后的
Summary／Reshow 返回和按键图标绘制；地图菜单、共享回场与 TM 新流程仍在候选整合中。
候选已实际通过地图打开／区域切换／地点预览／关闭后行动四流程，TM学习／替换／取消
六流程、拒绝／返回三流程及原徽章门卫剧情。常青道馆原跳跃缺影子发布、特定取消时机
资源生命周期与场景DMA专项的一个失败仍需真实验收修复；新修复候选不预报通过。

完整主线、支线／活动剧情的连续通关、当前全量回归和网页／Linux运行验收仍未完成。
下方里程碑数字是各自历史证据；最新详情见 `assets/recreation-navel-rock/progress-033.json`
及本页末尾记录。候选验证通过与产品完整交付分开记录。

## PC MARK 小块完成（2026-10-14，工作树未提交）

普通 WITHDRAW／DEPOSIT／MOVE 的真实宝可梦动作菜单已接入原作 MARK，
完成四图形、OK／CANCEL、组合按键优先级、取消保留原始字节、确认低四位
及同帧左栏刷新。箱子按 30 个物理格子保存，抓取、交换、手持编辑及放置
保持唯一对象，旧存档连续格子迁移和非法格子拒绝读取均有回归。

专项 38、data 527、app 2831 通过，11 项既有 ignored；Linux 构建和 Web
wasm32 检查实际退出 0，567 个检查输入初末及当前哈希一致。九组 Linux
私有存档场景保存后完整重启，严格核对队伍、背包及 14 箱全字段；驱动
实际 0／273.15 秒，18 应用主动 SIGTERM，实际 -15 且已回收。1461 张截图、
65 张联系图全部实际目视，九张原尺寸样本另查；118 张 MARK 捕获的 813336
个原作不透明 RGBA 像素一致。原始 v57 存档未改。

本小块已收尾，完整复刻仍活动未完成。群组 MOVE、MOVE ITEMS、壁纸／完整
箱滚动、SHIFT 完整轨迹、释放动画、选箱时钟及 PC SUMMARY／命名返回加载
仍待后续；首帧场外加载朝向动画差异单独记录。保留所有真实失败及修正收据，
未提交、合并或部署。详见 [PC 标记编辑](regression-storage-markings.md)，
总验收为 `assets/recreation-storage-markings/acceptance.json`。

## 当前复刻范围与重新核验（2026-10-08，工作树未提交）

用户确认目标为使用 dotzuki 完整复刻火红本体的全部剧情、支线和活动剧情。
版本差异暂不纳入，联机暂缓；最终覆盖 dotzuki 支持的平台，当前先交付网页和 Linux。
下面原有里程碑及六道门数字为历史记录，不能作为本轮完成证明。

原版 ROM 已在工作树根目录 `assets/` 解压并校验：美版 v1.0，BPRE，
16 MiB，SHA-1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`，与参考项目一致。
ROM 与模拟器存档属于本地验证输入，由 `.gitignore` 排除。

本轮已实现并验证：

* 双打手动换人接入踩影、沙穴、磁力限制；与单打共用特性判定。
  保留飞行/漂浮的沙穴豁免、第三世代踩影规则以及队友磁力限制。
* 单打/双打训练家 AI 补上磁力的全场钢系检查；保留原版 AI
  未检查沙穴飞行/漂浮豁免的行为。五项新测试覆盖实际动作提交和回合结算。
* 冰瀑洞窟 1F 的 OnResume/OnLoad/OnFrame 三条脚本接通；首次踩薄冰
  延迟裂开，再次踩裂冰破洞，由原版脚本隐藏玩家并落至 B1F 同坐标。
  两项新测试覆盖正常步行、脚本释放及地图离开后的临时旗标重置。
* 科拿/火箭队原版坐标事件与 OnTransition 接通；删除进入 Back 就隐藏
  研究员、让科拿回家的替身。新测试实际完成对话、战斗和离场，验证结束才解锁。
  m35 内容用例也改为步行触发事件并完成战斗；新版整条宝石交付链已通过。
* 修复城镇手写地图脚本标记误拦室内地图：仅 TrainerTower 标记仍覆盖地图族。
* Linux 对照驱动使用可用 C 编译器与系统库路径，允许 MGBA_CFLAGS /
  MGBA_LDFLAGS 配置；FRLG_PROFILE=dev 正确读取 target/debug 可执行文件。

* 点之穴门删除持有 CUT 就按 A 开门的手写替身，恢复原版问答/盲文和
  队伍菜单 CUT；在展示宝可梦后修改门块并写原版旗标，重访与旧存档迁移有测试。
  FONT_BRAILLE 已使用原版 64 个点字字形与 16px 字宽；阅读结束的按键不再重复触发门。
* 五岛蛋先生接通原版脚本：首个非蛋成员须 255 亲密度，满队伍记录回来领取的承诺；
  给真实 TOGEPI 蛋，孵化前不计入图鉴，领取后按物种和 OT 判断 Daisy 台词。
  `giveegg`、原版蛋语言/孵化元数据、存档兼容及领取旗标迁移已实现。
  孵化计时按原版 u8 周期运行：降至零后下次检查才孵化，一次只处理首个准备好的蛋。

* Selphy 删除进洞/进家就提前显示她和管家的手写替身；原版失落洞窟
  战斗、护送、门动画和回家旗标接通。回家后的请求也改由原版脚本运行：
  按原版物种 ID 范围抽样已见物种（100 次后向下搜索），预选完整的七种奖励，
  250 步到期，同次拜访不能重复领取；未孵化的蛋不能满足请求。
  四项新增单测及全量单测通过；新增真实输入用例已通过，实际完成战斗、
  护送、请求和管家发奖。隐藏旗标从存档读取，避免将调试接口的剧情标记当成完整旗标表。
* 熔岩山原版偷听密码坐标事件接通；删除手写洞口拦截。Celio 请求后由
  OnLoad 打开洞块，入口前两名成员的原版战斗脚本负责离场。
  原有红宝石测试改为正常踩点听到 GOLDEEN、完成两场战斗，再步行进入洞口。
* 诞生之岛删除八次触摸/50 级代欧奇希斯的手写替身。原版三角脚本接通：
  11 次交互、十段步数上限、超步数退回起点、99 步计数回绕、5/60 帧移动，
  十一套原版调色板与碎片资源、震动/背景闪白/碎裂任务、靠近和鸣叫。
  最后生成原版 30 级活动遭遇；击倒走 FLEW_AWAY，捕获写 FOUGHT_DEOXYS。
  重访、慢速退回和捕获均有验证；旧 deoxys_fought/lugia_fought 存档迁移为原版旗标。
* `seteventmon` 按原宏展开为变量和 CreateEnemyEventMon，在脚本指定时刻生成
  人格、两组打包 IV、玩家 OT 和 modernFatefulEncounter；捕获与存档保留活动标记，
  旧普通宝可梦默认不带标记。洛奇亚删除抢先开战的手写入口，接通原版震动、
  鸣叫、70 级活动遭遇及战后分支，新增测试验证活动元数据和旧存档兼容。

* 战斗服从判定原先整体缺失，现由单打/双打共用 `obedience.rs`：
  实际玩家 OT、第二/四/六/八枚徽章的原版旗标、梦幻/代欧奇希斯的
  modernFatefulEncounter、等级上限及原版随机分支均接入行动。
  不服从可改用合法招式、睡着、自伤或显示四种拒绝台词；选择其他招式
  检查 PP、Disable、Torment、Taunt、Imprison、Encore 和 Choice Band，
  保留拒绝采样及 signed subtraction，不服从的招式不建立 Choice Band 锁。
  睡眠招式、催眠免疫、全场 Uproar、多回合锁均有对应处理。
  守住从提前生效改为实际行动时判定，并补扣其 PP；自伤独立显示原版台词，
  命中反馈和血条指向自身，不再误播念力动画。
  双打随机改招在判定时生成目标，后续不重复抽样；自然之力的调用不重复判定服从。
  六项新增 app 测试覆盖实际回合、活动标记、PP、守住、自伤显示、
  双打改招目标及真实徽章上下文；四项 data 测试覆盖分支/随机调用次数、
  OT/徽章/活动门槛和自伤伤害。原版逐帧服从 oracle 尚未运行，不能视为画面门控通过。
  仍须核验完整 atkCanceller 的顺序及单打/双打自伤显示的逐帧表现。
  隔音优先于服从的阻断与混乱旧伤害/计数路径已在下述追加修正中替换。

混乱/不服从自伤追加核验（同日，工作树未提交）：

* 核对 `BattleScript_DoSelfConfusionDmg`、`CANCELLER_CONFUSED` 与
  `Cmd_adjustnormaldamage2`，修正上一轮不服从自伤漏掉随机伤害修正的问题。
  单打/双打混乱与不服从自伤共用基础伤害和调整规则：先取 85%–100%，
  再检查气势头带；非致命伤害和替身存在时也消耗气势头带随机数。
  替身不受自伤，但存在替身时原版不会执行挺住/气势头带的残血保护。
* 混乱在行动取消判定时先减计数，归零直接解除、不抽自伤随机数；
  删除单打回合末递减。Disable/Taunt/Imprison 等拦截在混乱之前。
  双打混乱继续时仍检查麻痹，不再跳过主状态；麻痹/迷恋概率使用
  原版 `% 4`/`% 2`，迷恋移动至混乱/麻痹之后。
* 自伤取消忍耐、吵闹、连续攻击和蓄力锁，清除连滚/连切计数；
  忍耐先被取消，不再把自伤错误累计到其储存伤害中。
  单打混乱使用自身血条与 `SelfHit` 显示路径；双打显示时序仍待逐帧核验。
* 新增五项 app 与两项 data 测试，覆盖最终混乱计数、提前拦截保留计数、
  主状态继续判定、自身血条、连续行动取消、伤害随机数顺序和残血保护。
  **尚未完成**完整 atkCanceller 顺序、单打主状态与
  混乱并存的状态模型、全部状态与其他取消判定组合及
  自伤逐帧 ROM oracle；本次规则回归不能替代这些门控。

隔音阻断追加核验（同日，工作树未提交）：

* 单打/双打按原版 `AbilityBattleEffects(MOVES_BLOCK)` 在无 PP 检查和服从
  之前处理隔音。共用原版十个声音招式的表，阻断变化与伤害招式，显示
  `{目标名及前缀}'s SOUNDPROOF / blocks {招式显示名}!`；初次阻断支付 PP，
  吵闹等连续行动的阻断不再次扣 PP，不建立新的 Choice Band 锁。
* 双打扩散招式逐个处理目标，保留 `MOVEEND_NEXT_TARGET`：先被隔音挡住的
  目标不影响另一个目标，另一目标仍需检查此前跳过的服从规则。扣 PP 一次，
  并保留扩散招式对另一只压迫感宝可梦的额外扣减。
  第一个目标无 PP 的脚本也继续第二个目标；第二段带 `NO_ATTACKSTRING`，
  跳过无 PP 检查和再次扣减。这项原版行为未按通常直觉抹平。
* 双打吵闹在取消判定前按原版奇数左/偶数右选择随机目标，并缓存供效果
  使用，避免隔音检查与实际命中分别抽样。盟友目标也检查自身隔音。
  单打/双打借助、梦话、挥指、鹦鹉学舌的调用路径接入声音阻断。
* 魔法反射改变目标后返回同一 `attackcanceler`，仍需检查新目标的隔音，
  但不重新进行行动能力/服从判定或额外扣 PP。修正反射/抢夺脚本漏扣原
  使用者 PP 的问题。两项历史测试曾将这一漏扣当作预期，现按原版
  `BattleScript_MagicCoatBounce`/`BattleScript_SnatchedMove` 的 `ppreduce`
  修正预期，保留反射者/抢夺者不消耗被反射/抢夺招式 PP 的断言。
* 新增十二项 app 测试覆盖十种招式、不带活动标记的梦幻、变化招式、
  调用/反射/盟友目标、两种扩散目标次序、零/一/七 PP、压迫感、
  首次阻断后第二目标服从判定、随机目标调用次数和连续吵闹。
  隔音消息的 32 帧 pause、64 帧 wait、完整四槽显示仍需逐帧 ROM oracle；
  完整取消判定顺序、单打复合状态和全部状态组合仍未完成；主状态与双打忍耐取消顺序见下述追加核验。

睡眠/冰冻与连续行动取消追加核验（同日，工作树未提交）：

* 单打/双打共用 `abilities::primary_action_gate`，按原版先推进睡眠计数，
  梦话/打鼾也消耗睡眠回合；仍睡着时可用这两个招式，醒来则当回合继续
  取消判定与行动。早起消耗两回合，醒来清除恶梦；吵闹先行叫醒，隔音
  宝可梦保留豁免。单打梦话醒来/无可调用招式的失败路径也补扣自身 PP。
* 冰冻每次行动先取 `Random() % 5`，火焰轮/神圣之火同样取这个随机数。
  自然解冻先清状态并继续行动；未自然解冻的解冻招式保留冰冻，等畏缩、
  禁止、挑衅、封印、混乱、麻痹、迷恋等取消判定通过后才自行解冻。
  保留原版冰冻设置 `NO_ATTACKSTRING`、不设置 `UNABLE_TO_USE_MOVE` 的区别。
* 双打主状态判定移到懒惰/硬直/畏缩和连续行动之前；忍耐不再在物品/换人
  和行动能力检查之前直接结算。有效的忍耐锁强制当前招式为 BIDE；
  修正原先多蓄力一回合的问题：两回合存储、第三次行动释放或无储能失败。
  两项已有忍耐回归改为验证第三次行动释放、两倍实际储存伤害和无储能失败。
* 单打畏缩/硬直/禁止/封印/迷恋取消路径移除错误攻击步骤；按原版将
  挑衅置于封印之前。两种战斗共用各自的连续行动取消方法，畏缩、禁止、
  挑衅、封印、迷恋、懒惰、硬直和自伤取消对应锁与连滚/连切计数。
  保留火红麻痹不直接取消连续行动的行为。
* 新增八项 app 与三项 data 测试，覆盖醒来当回合行动、恶梦清除、两种
  睡眠招式计数/醒来失败与 PP、早起/吵闹/隔音、自然解冻随机次数、
  解冻招式与禁止/畏缩、冰冻标记差异、睡眠拦截忍耐及混乱自伤阻断释放。
  单打物品后敌方行动也接入新的主状态规则。
  **未完成**单打主状态与混乱并存的模型、
  单打忍耐所有取消路径与计时、双打忍耐目标
  和其他多回合锁、全部状态动画及醒来/解冻消息逐帧 ROM oracle。

* 懒惰取消判定改为只读计数，单打普通回合与双打在回合末特性槽更新；
  睡眠/冰冻拦住行动也不暂停交替，濒死宝可梦不再更新。初始出场计数为零，
  实际换入初始化为一；主动换入经历当前回合末后归零，濒死替换在回合末后
  上场，下一次行动先休息。单打主动换人的提前返回分支也补上计数更新。
  端口提前规划/替换的濒死入场以标记避免错误更新新成员计数；双打撒菱
  连续换入继承这一时机，单打吼叫换入与濒死换入分别处理。
* 单打跃起的提前返回补扣 1 PP 并记录最后招式，原来跳过通用 PP 结算。
  改写两项原有懒惰测试，新增五项，覆盖实际行动/PP、睡眠醒来仍休息、
  主动换人的动作提交、濒死替换和死亡不计数。
* 新增 `tools/mgba/truant_probe.lua`。BPRE v1.0 受控 ROM 夹具的断言通过：
  四回合 PP 为 39/39/38/38，睡眠两回合后醒来休息，再行动；主动换入下一次
  扣 PP，毒伤濒死替换下一次不扣 PP、再下一次扣 PP。每个菜单阶段均普通
  按键推进，输出计数/状态/PP 与截图。
  **夹具初始化注入队伍及 BattleMons，不能作为正常开局或完整剧情通过证据。**
  使用的 `pallet_outdoor.ss1` 实测 `gPlayerPartyCount=0`；此前“post-starter”
  命名不能证明已合法领取初始宝可梦，原版剧情基线仍需另建并验证队伍。
* 懒惰剩余：技能互换/角色扮演/变身等改变特性的组合、专注猛击准备段
  与逐帧消息。单打物品/未捕获球等分支现接入共同的行动与回合末流程，见下。
  双打仍提前替换倒下成员，其他特性的行动/场地/残余时机不能由上述计数
  标记证明正确；需要单独修正整个倒下替换生命周期。

* 删除单打物品/未捕获球后的简化伤害通道，改走正常 `strike_inner`：
  敌方招式效果、睡眠/冰冻/懒惰/禁止/挑衅/封印/混乱等行动判定、已有
  PP 结算、命中/要害/伤害范围/特性、普通倒下与替补处理不再独立维护。
  玩家此时不执行招式，不扣自身招式 PP；双方共用 `finish_turn` 处理延迟
  攻击、连续行动计时、回合末两张表和战斗回合计数。
* 主动换人恢复普通敌方招式命中新上场成员的顺序；追打在离场前走正常
  行动判定、命中/要害/PP，并以两倍基础威力计算，不再简单将最终伤害乘二。
  追打击倒时取消原本的主动换人。敌方连续行动/再来一次/吵闹锁在换人分支
  前恢复；手动换人也走完整回合末。道具/换人动作的残余顺序使用 MOVE_NONE
  的零优先级与当前速度重新排序，不沿用道具先行动的顺序。
* 含战斗结束步骤时不再执行回合末，避免击败最后一名敌人后继续扣毒伤，
  或再次计天气和懒惰。四项旧测试修改了错误夹具：天气/神秘守护/延迟攻击
  使用能活到断言回合的成员，消耗树果的游戏测试先完成一回合再结束战斗，
  不再依靠打败最后一名敌人后仍吃 HP 树果的行为。
* 新增十二项专项测试，覆盖实际药品队伍画面确认、失败投球、敌方 PP、
  毒/猛毒/状态招式与行动限制、睡眠和懒惰计数、攻击倒下后的健康替补、
  普通换人目标/顺序、追打睡眠、连续行动锁、残余速度顺序与胜利跳过回合末。
  `tools/mgba/item_turn_probe.lua` 的 BPRE v1.0 受控 ROM 断言通过：
  100/500 HP 中毒成员用伤药先到 120 HP，敌方睡眠减一、不扣 PP，再扣 62
  点毒伤至 58 HP，懒惰计数翻为一；原版击倒最后一名敌人并回到野外后
  仍为 100 HP、懒惰计数为零。队伍、物品和异常在夹具初始化时注入，
  道具选择/确认与战斗返回使用普通按键；不能作为正常剧情通关或逐帧通过。
* 单打仍有共同流程本身的缺口，不能由通道统一证明全部正确：状态招式等
  提前返回分支的 PP、主状态/混乱并存、动作之间的 MOVEEND 树果、追打击倒
  换人及撒菱连锁的完整倒下生命周期。回合末毒伤等的健康替补/敌方后备
  本轮接入共同处理，见下；其他生命周期缺口仍保留。敌方 AI 在道具已生效后才决定动作的快照、
  全回合共享 QUICK_CLAW 随机数与原版输入收集时机、全部特效/消息逐帧
  对照也仍未完成。双打的倒下替换和全剧情/平台验收任务继续保留。

* 单打毒/灼伤、沙暴/冰雹、恶梦、诅咒、束缚、寄生种子的伤害分支不再
  直接判胜负。场地/成员残余阶段完成后，统一记录敌方倒下与经验，再检查
  整支队伍并发送健康替补；倒下消息在伤害处只公告一次。成员被伤害击倒
  后跳过其剩余残余槽，新入场成员不再吃这一回合的残余伤害。残余导致
  双方倒下时，玩家队伍已耗尽就不再发送敌方后备。
* 残余替换接入原有撒菱连锁：低 HP 替补可被入场账单击倒，继续找下一名；
  没有可用成员才结束。蛋不计入可战斗后备，撒菱遍历跳过蛋；单打手动换人
  的队伍界面/公开方法也拒绝换入蛋，回放替补的兜底选择同样排除蛋。
* 修复寄生种子在目标只剩少量 HP 时仍转移满 `maxHP/8` 的问题：原版
  `datahpupdate` 后将实际损失的 `gHpDealt` 复制到恢复/污泥浆反伤量。
  自身受种子的伤害仍按原始账单记入忍耐，污泥浆对施放者的账单则使用
  实际转移量。污泥浆现在也公告施放者倒下；两者同时倒下时按原版先目标
  （脚本 attacker），后施放者（target）的顺序公告。
* 新增七项专项测试，其中两项矩阵分别覆盖七种残余在玩家/训练家侧的
  健康替补与仅一次倒下/经验登记。其余覆盖实际回放换入及下一回合行动、
  撒菱连锁和蛋、只有蛋的队伍、同时倒下不发送敌方、污泥浆施放者倒下及
  仅 1 HP 的转移上限/双方倒下消息顺序。
* `tools/mgba/residual_faint_probe.lua` 的 BPRE v1.0 受控 ROM 断言通过：
  沙暴击倒主力后替补以 500 HP、懒惰计数一入场，下一回合休息/扣 31 HP
  至 469，再下一回合出招/扣 31 HP 至 438；污泥浆目标剩 1 HP 时倒下，
  剩 2 HP 的施放者仅反伤 1 点并存活。敌方初始动作可能已缓存，探针通过
  普通按键推进到重新选择注入的天气/寄生种子招式，未将夹具初始化当作
  正常玩法验证。ROM、截图与断言日志仍是受控规则证据，非剧情/逐帧通过。
* 本轮未完成所有倒下生命周期：普通攻击导致的替换仍存在提前规划，
  延迟攻击与普通残余的全局时机仍需调整，灭亡之歌与其他同时倒下路径未
  统一；玩家选择替补/野外放弃逃跑、敌方替补的原版 AI 选择、双方队伍
  同时耗尽的 DRAW 结果、全部主/易变状态清除仍需补齐。敌方提前规划
  换入还会影响回放中旧成员的名字、叫声、精灵/HP 展示与新成员入场特性
  对玩家替补的作用，须以完整动作回放状态和逐帧 ROM 对照解决，不能由
  这些规则回归认定已正确。双打的倒下替换仍独立，继续列为未完成项。

进化学招与场景结束时恢复地图音乐（2026-10-08）：

* 对照 evolution_scene.c:EVOSTATE_TRY_LEARN_MOVE / END（787-835），
  sound.c:StopMapMusic / PlayNewMapMusic / MapMusicMain（73-141）和
  main.c:215。StopMapMusic 与 Overworld_PlaySpecialMapMusic 在同一
  callback 后交给 MapMusicMain，只播放最终选定歌曲，不插入伪暂停
  或 MUS_DUMMY 请求。本轮在对应场景 callback 请求该地图音乐。
* 每次当前等级学招行（包括 MON_ALREADY_KNOWS_MOVE）恢复 saved BGM、
  允许覆盖的 SURF 或默认地图曲，并记录 learn_music_restored；有学招
  的场景 END 不再重复恢复，没有学招时在 END 淡出完成后才恢复。
  这说明场景仍持有输入/剧情时就可以恢复地图音乐，不能把音乐恢复
  简化成必须等待场地控制权返回。
* 保存的普通单打返回若进化已恢复同一歌曲，则跳过重复 PlayBGM，
  仍发布结果、恢复场地淡入和脚本；歌曲选择提取为
  special_map_music_id，其他既有 play_special_map_music 调用保持行为。
  当前 B 取消快捷返回也恢复地图音乐，避免进化曲/静音遗留；原版
  取消文字与淡出尚未实现，因此取消路径的恢复帧仍不是 ROM 校准结果。
* 新音乐回归覆盖已有 DOUBLE_TEAM / FURY_CUTTER 行与新 SCREECH 行
  各恢复 saved MUS_FOLLOW_ME、已有招式无 learned fanfare、新招式
  下一 callback 才请求 fanfare、END 不重播。强化双场景回归为各无招
  场景 END 播曲且最终场地返回不重播；取消实际战斗也只恢复一次。
  纠正旧回归读到 map_music=None 导致等待断言无法验证音乐的问题。
* 验证：进化相关 25 passed / 0 failed / 2 ignored；firered-app
  全量 1894 passed / 0 failed / 11 ignored。网页 debug WASM 和
  Linux debug-server 开发构建通过；git diff --check 通过，本地
  8081 HTTP 200。证据为忽略目录
  assets/recreation-evolution-map-music-{targeted,full,web,linux}.log。
  本轮未重跑浏览器交互或完整 ROM 剧情验收，未发布远端。
* 未完成：Summary 往返及 HM 重试、进化取消场景、打印/EOS/音频
  release 的逐帧 ROM 校准；Overworld_PlaySpecialMapMusic 的冠军房
  保留胜利曲、地图音乐禁用状态等完整特殊分支仍需整体审计。
  实际音频听感、双打交接、全部剧情与 dotzuki 全平台交付继续未完成。

进化后的空位学招逐条消息与等待（2026-10-08）：

* 对照 pokemon.c:MonTryLearningNewMove / GiveMoveToBoxMon（2213-2228、
  2287-2317），evolution_scene.c:EVOSTATE_TRY_LEARN_MOVE /
  LEARNED_MOVE / TRY_LEARN_ANOTHER_MOVE（787-814、863-879）。
  不再调用批量 learn_moves_at_current_level 一次性填入所有空槽，
  而是先保留新物种当前等级的原版表行，逐 callback 处理队列头。
* 已有招式只跳过当前行，下一 callback 才继续扫描；有空槽时只写入
  当前招式及基础 PP，进入 StartLearned，后续 callback 才请求
  MUS_LEVEL_UP 并显示 learned 页。确认和 64 个 SE 空闲 callback
  等待完成后移除该行，再由 TryNext callback 判断下一招的空槽。
* 因而多招同级可以先分别填空槽，待四招满后再走三段文字、YES/NO
  与 Summary；不重学之前等级的招式，下一招不能在前一招的文字或
  等待期间提前加入。放弃与替换成功后的下一招也走同一扫描入口。
  场景及保存的单打返回继续持有，脱壳忍者仍在所有处理后复制。
* 新完整进化回归：NINCADA 等级 20、初始两招，DOUBLE_TEAM 以 PP15
  填第三槽，FURY_CUTTER 以 PP20 填第四槽；逐招核对 learned 文字、
  乐曲共两次、64 callback 内下一槽不变化、StartLearned 分开执行，
  再对 SCREECH 提示并放弃。生成 SHEDINJA 后验证最终招式一致。
  进化相关 24 passed / 0 failed / 2 ignored。
* 验证：firered-app 全量 1893 passed / 0 failed / 11 ignored；
  网页 debug WASM 和 Linux debug-server 开发构建通过；
  git diff --check 通过，本地 8081 HTTP 200。证据为忽略目录
  assets/recreation-evolution-free-learn-{targeted,full,web,linux}.log。
  本轮未重跑浏览器交互或完整 ROM 剧情验收，未发布远端。
* 未完成：Summary 往返原版淡出/加载/淡入、HM 重试、学招时及场景
  结束时的地图音乐恢复、消息加速/EOS/SE release 的逐帧 ROM 校准。
  本轮依据参考源码推进逐行与等待状态，未据此认定所有 callback
  时序、音频听感或全部进化场景已经符合 ROM；进化取消、双打、
  完整主支线和活动剧情及 dotzuki 全平台交付仍须继续实现和验收。

进化换招成功消息、声音与下一招等待（2026-10-08）：

* 对照 evolution_scene.c:MVSTATE_HANDLE_MOVE_SELECT / FORGET_MSG_1 /
  FORGET_MSG_2 / LEARNED_MOVE（986-1028）、EVOSTATE_LEARNED_MOVE /
  TRY_LEARN_ANOTHER_MOVE（863-879），及 battle_message.c 的
  123Poof / PkmnForgotMove / AndEllipsis / PkmnLearnedMove。
* 选择可替换槽位后记录旧招式，按 RemoveMonPPBonus / SetMonMoveSlot
  写入新招式及基础 PP、清槽位 PP Up；队列不立即移除，也不直接开
  下一招。共享 write_learn_move 仅执行写入，原通用学招路径继续自行
  消费队列，进化路径继续持有正在显示的招式。
* 在进化消息框依次显示“1, 2, and… … … Poof!”、旧招式 forgotten、
  “And…”与 learned 新招式。Poof 先暂停 32 callback，再按文本控制
  位置暂停五次 15 callback，最后一个暂停后请求 SE_BALL_BOUNCE_1；
  learned 页请求 MUS_LEVEL_UP fanfare，分页保留新 A/B 确认及 SE 空闲门控。
* learned 页确认后进入 Next，只有 SE 空闲时才递减 64 callback
  计数；归零后消费当前队列头并显示下一招提示，或进入结束淡出。
  整段仍由进化 callback 持有场地/单打返回，SHEDINJA 在末尾复制。
* 强化实际 NINCADA 战斗回归：核对四段完整文字、初始 32 callback
  不显示字符、Poof/level-up 请求各一次、64 callback 前后队列数量、
  VAR_RESULT 仍被持有且未生成壳，再完成剩余选择并验证壳的最终招式。
  进化相关 23 passed / 0 failed / 2 ignored；序列专项通过。
* 验证：firered-app 全量 1892 passed / 0 failed / 11 ignored；
  网页 debug WASM 和 Linux debug-server 开发构建通过，
  git diff --check 通过，本地 8081 HTTP 200。证据为忽略目录
  assets/recreation-evolution-learn-success-{targeted,sequence,full,web,
  linux}.log。本轮未重跑浏览器交互或完整 ROM 剧情验收，未发布远端。
* 未完成：原版 Summary 往返的淡出/加载/淡入、HM 选择返回进化消息
  框重试、空位学招逐条 fanfare/文字/计数与音乐恢复，以及消息打印机
  A/B 加速、EOS/控制字符和 SE release 的逐帧 ROM 校准。本轮只按
  参考源码补状态与控制位置，尚无实际音频听感和全流程逐帧 ROM 验收。
  进化取消、双打、全部剧情和 dotzuki 全平台交付仍未完成。

进化后满招式的三段提示与停止学招确认（2026-10-08）：

* 对照 evolution_scene.c:MVSTATE_INTRO_MSG_1..HANDLE_YES_NO、
  ASK_CANCEL / CANCEL（881-954、1022-1035）及 battle_message.c 的
  sText_TryToLearnMove1/2/3、StopLearningMove、DidNotLearnMove。
  不再直接打开 Summary，先在进化战斗消息框显示原版两段按键分页
  与第三段删除提示，再出现 YES/NO，YES 才进入换招 Summary。
* 删除提示选择 NO 或 B、Summary 返回 B，均转到停止学招询问；停止
  提示选择 NO 或 B 则回到第一段，保留待学招。YES 显示 did-not-learn
  页，玩家确认后才移除队列头并启动下一招。停止提示按原版暂停 32
  callbacks 后打印，正在打印时的单次确认不瞬间推进分页。
* 复用捕获命名的 HandleBattleWindow(23,8,29,13) 窗口及 ROM 光标
  素材，保持默认 YES、上下饱和移动及 SE_SELECT。同时按 A/B 时，B
  对应原版后执行的 NO 分支；文本等待页显示消息框的按键箭头。
* 新回归覆盖两段/删除文字、提前 A 不跨页、删除 NO、停止页 32
  callback 暂停、停止 NO 的重问、Summary B 后保留队列、停止 YES
  的未学会文字及确认后才移除。既有实际战斗与 SHEDINJA 最终招式
  回归继续通过；完整场地/进化驱动更新为回答这些实际提示。
* 验证：进化相关 23 passed / 0 failed / 2 ignored；firered-app
  全量 1892 passed / 0 failed / 11 ignored。网页 debug WASM 与
  Linux debug-server 开发构建通过；git diff --check 通过，本地
  8081 HTTP 200。证据为忽略目录
  assets/recreation-evolution-learn-prompts-{targeted,full,web,linux}.log。
  本轮未重跑浏览器交互、完整 ROM 剧情验收，未发布远端。
* 未完成：Summary 前后原版淡出/加载/淡入与 HM 选择后的进化窗口
  重试、忘招/And/已学会消息和 fanfare、空位学招逐条及 64 callback
  等待、文字控制器的完整按键加速/EOS 时钟和音乐恢复。当前换招成功
  仍直接记录选择并开始下一提示，不能视为学招场景完整复刻。
  进化取消、双打交接、全部剧情及 dotzuki 平台验收继续未完成。

进化后学招仍持有场景与脱壳忍者复制最终招式（2026-10-08）：

* 对照 evolution_scene.c:EVOSTATE_SET_MON_EVOLVED / TRY_LEARN_MOVE /
  SHOW_MOVE_SELECT / HANDLE_MOVE_SELECT / END（772-835、958-1002）。
  species swap 不再提前学新物种招式或打开菜单：祝贺确认后进入
  EVO_LEARN_MOVES，才按新物种当前等级表扫描学招。
* EVO_LEARN_MOVES 保留 EvolutionScene，自己驱动 Summary 的换招/
  放弃请求。所有 ask 完成后，下一个 callback 才切至 EVO_END，随后
  结束淡出并创建脱壳忍者；保存的单打返回仍等待该场景，场地、
  VAR_RESULT 和等待战斗的剧情不会在换招期间恢复。
* 提取既有菜单绘制为 draw_active_menu，进化的 Summary 显示在场景
  之上；退出 Summary 后回到同一进化 callback，未转交场地。首个
  输入吞掉机制继续保留，祝贺确认不能兼作替换槽位选择。
* 新实际战斗回归：等级 19 NINCADA 获胜升级到 20 后，对照原版
  NINJASK 表顺序提出 DOUBLE_TEAM / FURY_CUTTER / SCREECH；选择
  替换第一招并放弃后两招，期间保持场景、黑屏返回状态及旧结果，
  全部处理后生成 SHEDINJA，复制与 NINJASK 相同的最终招式。
  同时验证 Summary 的绘制优先级。更新既有 full-moveset 及驱动等待。
* 验证：进化相关 22 passed / 0 failed / 2 ignored；firered-app
  全量 1891 passed / 0 failed / 11 ignored。网页 debug WASM 和
  Linux debug-server 开发构建通过；git diff --check 通过，本地
  8081 HTTP 200。证据为忽略目录
  assets/recreation-evolution-owned-learn-{targeted,full,web,linux}.log。
  本轮未重跑浏览器交互或完整 ROM 剧情验收。
* 未完成：本轮修正 callback 所属与复制时序，现有学招 UI 仍直接
  进入 Summary；原版三段提示、delete/stop-learning YES/NO、取消重问、
  忘招/已学会文字、提示控制字符及 Summary 往返加载淡入淡出均需补齐。
  空位学招的逐条 fanfare/文字/64 callback 等待仍未复刻。进化取消
  场景、双打交接、全部剧情及平台验收继续未完成，本轮未发布远端。

成功进化末尾生成脱壳忍者与进化身份数据纠正（2026-10-08）：

* 对照 evolution_scene.c:CreateShedinja（550-585）及 EVOSTATE_END
  （816-835）。删除单打、双打 exp_shell 预发记录和场地经验结算中的
  提前复制路径；共同进化场景成功结束淡出后才执行生成，B 取消路径
  不执行，队伍满六只时不生成。FRLG 此函数没有精灵球条件或消耗。
* 复制成功进化后的 NINJASK，改变 SHEDINJA 的物种/属性/特性，保留
  PID、OT、个体值、努力值、招式、剩余 PP、PP Up、捕获来源等；
  清空昵称为物种默认名（日本语言使用原版ヌケニン）、持有物、状态、
  邮件与已建模的冠军缎带。生成时登记图鉴及 personality，不额外插入
  原版没有的“shell joined”提示。未建模的 markings / 其他缎带字段
  仍不能视为完整 Pokemon 数据复制验收。
* Growth.evolve_to 原先用 Mon::new 重建并只复制部分字段，会丢失
  昵称、OT、来源、PP Up、状态、缎带等；改为在原成员上更换物种，
  重算物种类型/能力/性别与属性，保留身份，默认物种昵称按原版重命名。
  HP 改用 CalculateMonStats 的容量差值加到当前 HP，保留倒下状态及
  SHEDINJA 的一 HP 规则，替代原先比例缩放。减容量时使用 u16 wrapping
  对应未启用 BUGFIX 的原版运算；未据此声称所有 HP 属性路径一致。
* 更新脱壳忍者成功回归：动画前无壳、动画结束后复制数据、满队伍
  场景完成后仍无壳；新增实际获胜后 B 取消的回归，验证仍是等级 20
  的 NINCADA、无壳/图鉴登记且战斗结果正常返回。扩充进化身份回归。
* 针对性验证：shedinja 三项与 firered-data evolution 六项均通过；
  全量 firered-app 1890 passed / 0 failed / 11 ignored；firered-data
  343 passed / 0 failed。网页 debug WASM 和 Linux debug-server 开发
  构建通过，git diff --check 通过，本地 8081 HTTP 200。证据为忽略
  目录 assets/recreation-shedinja-{targeted,identity-full,identity-web,
  identity-linux}.log 与 recreation-evolution-identity-data.log；本轮
  未重跑浏览器交互或完整 ROM 剧情验收。
* 未完成：原版进化取消的白色淡入、旧物种动画与文字、场景加载及
  音乐返回；满招式时进化后学招仍用延后 Summary 路径，CreateShedinja
  尚未等待该路径的玩家换招选择，壳复制最终招式的精确时序须继续
  修正。双打返回交接及全部剧情、平台验收仍未完成。本轮未发布。

普通单打胜利音乐时机、分类与返回恢复纠正（2026-10-08）：

* 对照 battle_script_commands.c:Cmd_getexp case 2（3213-3221）与
  battle_main.c:HandleEndTurn_BattleWon（3728-3768）。去掉 Game 在
  ReturnFromBattle 已恢复地图音乐后重新播放胜利曲或 MUS_CAUGHT 的路径。
* 野生经验流程新增 WildVictoryMusic 步骤，规划时不改变实时音频；
  倒下回放后，在发经验行之前执行。原版音乐资格在受领者 HP 检查前，
  因此按 sent-in / EXP_SHARE 与等级 <100 决定是否进入此步骤，实际执行
  再检查场上玩家 HP 非零。全员等级 100 不切曲；符合条件但已倒下的
  受领者即使没有经验行，也能在场上玩家仍存活时触发音乐。
* 训练家胜利曲在插入战胜台词之前请求，首领与冠军使用
  MUS_VICTORY_GYM_LEADER；精英四天王、普通训练家和训练家之塔单打
  使用 MUS_VICTORY_TRAINER。纠正此前冠军走普通曲、四天王走首领曲。
* victory_music_started 每场仅触发一次，并停止低 HP 循环；台词期间
  即使仍在红血也不重启。第二次 End 不重播，快速退出淡出和返回后的
  地图音乐沿用既有交接，进化前后的返回等待继续生效。
* 新增原版音乐资格/规划与回放分离、五类训练家曲目及红血声音、实际
  野生战斗经验时点与地图恢复共三项回归，针对性测试均通过。
* 验证：firered-app 全量 1889 passed / 0 failed / 11 ignored；网页
  debug WASM 与 Linux debug-server 开发构建通过；git diff --check
  通过，本地 8081 HTTP 200。证据保存在忽略目录
  assets/recreation-victory-music-{targeted,full,web,linux}.log。
  本轮未重跑浏览器交互、实际听感或完整 ROM 剧情验收。
* 未完成：双打胜利音乐同类审计、各音频曲目及控制器时钟逐帧/听感
  ROM 对照、战斗内学招窗口和进化场景加载/取消等差异；完整主线、
  支线、活动剧情及 dotzuki 全平台交付仍须继续验收。此次未发布远端。

普通单打获胜后的进化先于场地返回（2026-10-08）：

* 对照 battle_main.c 的 FreeResetData_ReturnToOvOrDoEvolutions /
  TryEvolvePokemon / WaitForEvolutionScene / ReturnFromBattleToOverworld。
  获胜且有升级进化时，保留战斗返回状态，先同步一次队伍数据，按队伍
  下标播放进化；全部结束后再发布 VAR_RESULT 并交还场地。
* 新增 BattleEvolutionReturn 与 Learn / Wait / TryNext / Return 交接。
  进化结束后的观察、扫描及返回分属不同 callback，中间画面持续黑色。
  最终返回不再重复 Battle.finish，避免覆盖进化后的属性和招式。
* ScriptWait::Battle 同时等待保存的进化返回状态。释放战斗渲染器后，
  训练家或事件脚本仍不能提前继续，场地淡入及地图音乐请求也延后。
  原有满招式学招菜单先于进化处理，当前仍使用 Summary 兼容路径。
* 实际野生战斗回归让小火龙与携带 EXP_SHARE 的妙蛙种子同时升级：
  验证顺序、黑屏间隔、结果及脚本等待、返回后的进化属性。既有
  满招式升级回归验证学招阶段仍持有返回，且未开始进化或场地淡入。
  首轮全量测试有 11 个剧情回归在战斗 renderer 释放时提前结束驱动；
  更新对应道馆、冠军、训练家之塔和仓库驱动，等待进化交接完成后再
  检查原有标记、徽章、结局及奖励断言，没有放宽这些剧情断言。
* 验证：firered-app 全量 1886 passed / 0 failed / 11 ignored；
  新增进化与脚本等待回归通过；网页 debug WASM 与 Linux debug-server
  开发构建通过；git diff --check 通过，本地 8081 预览 HTTP 200。
  证据为忽略目录 assets/recreation-battle-evolution-return-* 与
  recreation-battle-evolution-script-wait.log。本轮未重跑浏览器操作
  或完整 ROM 剧情验收，未发布远端。
* 未完成：原版战斗内学招窗口及其淡出前时序、进化场景精确加载与
  取消返回、取消土居忍士进化时脱壳忍者生成条件、原版胜利音乐请求
  时机，以及双打的同类退出交接。此次不能认定完整进化或整游戏复刻完成。

普通单打退出的快速淡出与返回回调纠正（2026-10-08）：

* 对照 battle_main.c:HandleEndTurn_FinishBattle / BattleMainCB2 /
  FreeResetData_ReturnToOvOrDoEvolutions / ReturnFromBattleToOverworld，
  palette.c:BeginFastPaletteFadeInternal / UpdateFastPaletteFade。
  去掉旧 BATTLE_EXIT_FADE_FRAMES=16 与整屏 fade_level 比例变暗，
  改为 BattleExitFade 保存 FastBlackFade 及下一返回 callback 状态。
* BeginFastPaletteFade 的当帧 BG pass 之后，同 callback 的 CB2 再
  处理 OBJ，因此第一帧两银行均减 2；以后交替从 RGB555 各通道减 2。
  Battle.draw_with_fast_fade 复用原 BG/OBJ 层的 mix：背景、消息窗口
  使用 BG，精灵及血条/名字/HP 使用 OBJ。移除退出时第二次整屏系数
  fade，捕获命名返回本来已黑的画面仍持续全黑。
* CB1 只读取上一个 CB2 的 active。以开始淡出 callback 为 0：
  30 末尾填黑两银行，31..35 完成尾帧（35 才清 active），36 的
  FreeResetData 观察 inactive 并选择下一主函数，37 才执行返回、
  发布结果并把场地交还。音乐淡出请求仍仅在启动时发一次。
* 退出期间改用 tick_exit_visuals 推进画面/血条/经验条时钟与
  低 HP 声音状态，不再执行战斗脚本或玩家指令。普通未升级返回
  的 FreeResetData/Return 选择节拍已建模；实际 VRAM/窗口资源清理
  仍由 CPU 端对象生命周期承担，没有模拟 GBA 的资源分配操作。
* 增强实际战斗获胜回归：逐 callback 检查两个减色量、active 与
  下一返回函数状态，核对整个消息窗 BG 像素及血条框不透明区域
  OBJ 像素的独立 RGB555 减法；组合键不推进文字、不提前写回
  队伍/结果，37 后才返回场地。现有捕获链验证命名返回持续黑屏。
* 普通退出与捕获专项通过，whiteout 专项 10 通过；最终全量 app
  1885 通过、0 失败、11 忽略，网页 debug / Linux dev 构建通过，
  git diff --check 通过，本地 8081 HTTP 200。
  证据：assets/recreation-battle-exit-fast-*.log。
  本轮未重跑浏览器冒烟，未提交/发布。
* 仍需 ROM 完整普通/逃跑/失败/捕获退出链逐帧与音频实测；本轮
  快速 fade 起始银行固定为 BG，前置调色板状态还需全链路验证。
  升级后的 TryEvolvePokemon / WaitForEvoSceneToFinish 仍未完整对齐
  原版先演化、再返回场地的 callback 链；场地 FadeInFromBlack
  仍沿用旧 16 帧模型，实际加载/天气调色板也未全面建模。
  双打与特殊教学退出路径需独立审计。不能据此判定完整复刻完成。

命名满字符动画与 BACK 保留调色板（2026-10-08）：

* 对照 naming_screen.c:MainState_MoveToOKButton / SpriteCB_Cursor，
  sprite.c:AnimateSprites / BeginAnim / ContinueAnim / AnimCmd_end：
  RunTasks 读取前一 callback 的 animEnded，随后 sprite callback
  检查是否重启，最后才 AnimateSprite。此前 NameEntry 在任务前
  把动画推进至 16 并立即清除，导致满字符提前一帧移动到 OK。
* 新 cursor_anim_beginning 区分 BeginAnim 与 ContinueAnim，动画计时
  移到任务处理之后。以填入最后字符的按键 callback 为 0：0..7
  显示 tile 4，8..15 显示 tile 8，16 读取 END、仍保留 tile 8，
  17 的任务才观察结束并移到 OK；该 callback 的 input task 先前
  仍禁用，18 才接收确认按键。未填满时，17 的 SpriteCB 才回默认
  outline。确认后锁定输入的 tick_locked 同样使用统一动画时钟。
* 对照 Task_UpdateButtonFlash / TryStartButtonFlash：禁止闪烁时
  不写调色板，应保留最后值。删除的一次性 BACK 闪烁最后写入
  k=4 后将内部 ramp 推到 0 并关闭 allow，并未真的写入 k=0；
  port 不再在后续 callback 把它强制归零。字符键的非中断 COUNT
  请求继续保留该颜色，切换按钮或中断 COUNT 才恢复旧按钮颜色。
* 新回归遍历角色/对手/盒子/精灵的字符上限，核对按键 callback、
  全部动画阶段、END、下一任务观察、输入锁定与音效静默；补非满
  名称返回 outline 的节拍。按钮回归核对完整 33 次 palette 写入、
  RGB555 实际环像素、停止后的保留、字符按键不恢复，以及切换
  按钮和中断 COUNT 的恢复。原满字符测试已按源码节拍纠正。
* 命名专项 14 通过，满字符与实际捕获专项通过；最终全量 app
  1885 通过、0 失败、11 忽略。网页 debug 与 Linux dev 构建通过，
  git diff --check 通过，本地 8081 HTTP 200。
  证据：assets/recreation-naming-cursor-*.log。
  本轮未重跑浏览器冒烟，未提交/发布。
* 尚未完成 ROM 命名完整链逐帧像素/音频对照，以及各非捕获
  命名模板的装载、确认保存与返回转换。其他场地 Dialogue 加速、
  普通战斗旧 16 帧淡出与完整游戏/所有平台验收仍待推进。

命名音效、换页任务与 ROM 键盘空位纠正（2026-10-08）：

* 直接核对用户 ROM 的 sKeyboardChars 连续 96 字节，偏移 0x3e22d0。
  短行缺失列均为 0x00（CHAR_SPACE），不是 0xff（EOS）；
  tools/preproc/c_file.cpp 的 __() 不追加终止符，C 初始化器再补零。
  因而字母页后两行末列、符号页第 0/1/3 行末列都能输入空格。
  已纠正此前“短行空位不输入”的实现、测试与台账断言。
  证据：assets/recreation-naming-audio-keyboard-rom.json。
* 按 naming_screen.c:AddTextCharacter / DeleteTextCharacter /
  KeyboardKeyHandler_OK 补字符及 OK 的 SE_SELECT、删除的 SE_BALL
  请求；空名称删除也请求删除音。方向键和 START 不请求音效。
  换页请求 callback 无声音，下一 MainState_StartPageSwap 才请求
  SE_WIN_OPEN，后续滚动不重放。NameEntry.update_with_sound 将当帧
  请求一次性送入 SfxBus，全部生产入口（IntroScene、孵化、脚本
  昵称、姓名评定与玩家名字、PC 盒子）已接入；移除捕获入口重复
  的 OK 音效。这里验证的是音效事件路由，未完成波形/播放时长对照。
* 换页不再把初始化混进滚动：按键帧只改变状态，下一 callback
  创建并显式调用 task Init（计数仍为 0），后续 32 callback 各加 4；
  在 64 交换层优先级，128 后的 callback 才销毁优先级 0 的任务。
  同 callback 的 naming task（优先级 2）观察完成、恢复输入；
  input task（优先级 1）此前仍运行在禁用状态，所以下一个 callback
  才处理新按键。依据 naming_screen.c 与 task.c:RunTasks 的链表顺序。
* 光标在请求帧仍可见，从开始换页 callback 到完成前保持隐藏并
  重置闪烁时钟；完成恢复默认动画。页宽变化时原按钮列跟随到
  新按钮列，原字符列越界则夹到最后字符列，避免把字母列 6/7
  错放到符号页按钮列，或把符号按钮留在字母字符列。
* 新专项逐 callback 核对初始化、32 帧滚动、销毁/恢复、组合键
  锁定、音效次数、光标像素隐藏/恢复及各页宽位置；遍历 ROM 空位。
  原回调测试追加脚本/姓名评定/盒子/孵化 OK 事件路由断言。
  命名专项 12 通过，捕获与符号页专项通过；最终全量 app
  1883 通过、0 失败、11 忽略，网页 debug 与 Linux dev 构建通过，
  git diff --check 通过。证据：assets/recreation-naming-audio-*.log。
* 本地 8081 Chromium 冒烟通过：WASM 200，约 56–60 FPS，无 JS 异常；
  截图核对 Enter 从标题到 CONTROLS、Z 到下一控制页。
  favicon.ico 仍 404，未影响游戏加载；隔离浏览器已关闭。
  证据：assets/recreation-naming-audio-browser-*。未提交/发布。
* 仍需完整 ROM 命名链路逐帧/音频对照；角色/评定/孵化/盒子
  的独立装载与确认返回、填满字符后的 squish/任务顺序、BACK 原版
  残留浅色、其他场地 Dialogue 加速及普通战斗旧 16 帧淡出仍待审计。
  本轮不能证明完整游戏与所有平台已完成复刻。

捕获命名电脑提示的原版打印器节拍（2026-10-08）：

* 对照 naming_screen.c:DisplaySentToPCMessage / MainState_WaitSentToPCMessage，
  text.c:RenderText / TextPrinterWaitWithDownArrow，以及
  text_printer.c:RunTextPrinters / RenderFont。新 NamingPcPrinter 为这条
  已知只含字符、换行、分页与 EOS 的提示保留独立打印状态，继续用
  Dialogue 的文本窗口渲染；不再调用会瞬间补全当前段落的 advance。
* 新按 A/B 只在 delayCounter 非零的分支设置 sped_up 并清除延迟，
  按键 callback 不出新字；此后按住 A/B 每 callback 出一个字。
  没有延迟时按键不会设置加速标志，松开恢复所选速度。
  CHAR_NEWLINE 通过同 callback 的 RenderFont 重入再次检查延迟与按键，
  而不是把换行当作普通可见字符。命名电脑提示建立前把原普通换行
  转为 GameText 的 CHAR_NEWLINE，修正这条提示的两行解析与排版。
* CHAR_PROMPT_CLEAR 单独消耗 token，下一 WAIT callback 才画箭头。
  分页需要新的 A/B；按住不能跳页。分页释放播放一次 SE_SELECT，
  CLEAR 只清缓冲区，旧页与当帧箭头保持到下一页首字的 VRAM copy，
  中间 callback 冻结箭头像素相位；加速标志跨页保留。
* EOS 也需在最后可见字之后独立读取，打印器 inactive 后仅新 A
  进入下一 fade-start 任务；B 不退出。最后一字 callback 的 A 不再
  因 Dialogue.printer_done 的简化判断而提前退出，最终关闭不播放
  分页专用的确认音。
* 新专项检查三档速度的明确逐 callback 字数、换行、分页延迟、
  A/B 新按/按住、加速标志、箭头保留、EOS；通过实际 overlay 验证
  末字与 EOS 的 A/B 退出门槛及分页音效一次性。实际捕获链追加
  B 不补全段落、不提前交付，以及两页均正确分成两行的断言。
* 最终专项通过，全量 app 1882 通过、0 失败、11 忽略；网页 debug
  与 Linux dev 构建、git diff --check 通过，本地 8081 HTTP 200。
  证据：assets/recreation-naming-pc-printer-*.log。
  本轮未重跑浏览器交互冒烟，未提交/发布。
* 范围仍未完成：其他场地 Dialogue 输入仍有瞬间补全的旧行为，
  此专用打印器不支持任意脚本控制码或滚动文本；字符/删除/换页
  命名音效、其他命名模板装载、普通战斗退出旧 16 帧淡出，以及
  ROM 完整捕获/命名链路逐帧像素与音频对照仍需继续。
  源码节拍与规则回归不能替代完整游戏/全部平台验收。

捕获命名 OK 确认任务与键盘输入纠正（2026-10-08）：

* 对照 naming_screen.c 的 KeyboardKeyHandler_OK / MainState_PressedOK：
  按 A 的 callback 只进入 CaughtNamingPressedOk，播放一次 SE_SELECT，
  保留 OK 按钮当帧色阶 4；下一 callback 才复制确认名称至脚本文本、
  停止按钮闪烁，进入电脑提示或 CaughtNamingFadeStart。
  FadeStart 的后一个 callback 才开始正常淡出；电脑提示最后一次 A
  同样只改变任务状态，不在按键当帧提前启动 fade。
* 确认后的 entry 仍推进精灵/按钮时钟，但禁用键盘输入。
  电脑提示建立时不预先标记 printer_started，下一 callback 首次
  RunTextPrinters 即打印首字。捕获对象与实际安置仍由返回流程处理。
* 补齐命名 B 删除、SELECT 换键盘、START 跳到 OK（不确认）。
  输入优先级为 A → B → SELECT → START → D-pad；组合键 A+方向
  使用移动前光标。字符键支持真实空格；当时误把符号页短行空位
  视为 EOS 不录入，后续 ROM 核对已纠正为 CHAR_SPACE（见本轮记录）。
  BACK/OK/换页按键不再跳过当帧闪烁与光标时钟。
* 新快捷键回归覆盖组合键、空格默认名/有效名称、两次换页、短行空位、
  性别符号及 BACK。捕获流程回归核对 OK 当帧像素色阶/音效次数、
  延后保存/首字/淡出、锁定输入与原捕获对象、队伍/电脑两条路径。
* 快捷键与实际捕获专项通过，全量 app 1881 通过、0 失败、
  11 忽略；网页 debug、Linux dev 构建及 git diff --check 通过，
  本地 8081 HTTP 200。本轮未重跑浏览器交互冒烟，未发布。
  证据：assets/recreation-capture-naming-ok-*.log。
* 待办：电脑提示 A/B 加速仍会瞬间补全文字，需对齐原版打印器；
  字符/删除/换页等命名音效仍需补齐，其他命名模板装载、普通
  战斗退出的旧 16 帧淡出及 ROM 完整链路逐帧/音频对照尚未完成。
  这些回归不能证明完整游戏已复刻完成。

捕获命名装载与 CB1/CB2 调色板节拍（2026-10-08）：

* 对照 naming_screen.c:CB2_LoadNamingScreen：case 0 初始化
  命名数据，1 初始化 BG/窗口，2 重置 fade，3 重置 sprites，
  4 重置 tasks，5 调色板，6 图块/精灵素材，7 创建 sprites
  并启用 BG，8 创建 helper/naming tasks 并换 CB2_NamingScreen。
  后一个命名 callback 才执行 MainState_FadeIn。
* 新 CaughtNamingLoading 保留 entry/下一 callback 阶段。
  建立 entry 对应切换 callback 当帧的 case 0；之后逐 callback
  经过其余装载阶段，第一命名 callback 才开始淡入。
  装载阶段保持硬件黑屏的可见结果、不推进 NameEntry 的
  AnimateSprites 时钟、不接受 A/B/方向键/Start，不安置成员。
  CPU 端素材仍复用现有静态资源，并未模拟 GBA 的 VRAM DMA。
* 同时纠正 CB2_NamingScreen 的 RunTasks → AnimateSprites →
  BuildOamBuffer → UpdatePaletteFade 顺序。启动命名淡入/淡出
  的 callback 内，Begin 自带一 pass，末尾 Update 再一 pass；
  任务只能看到上一 callback 的 active。active 当帧刚清除时
  仍保留 fade overlay，下一 callback 才启用输入或切回调。
  启用闪烁的同一 callback，光标由 sColorDelay=1 进入 color=2。
* 战斗入口同步遵守 main.c 的 CB1 → CB2：YES 在脚本中
  BeginFastPaletteFade 后，当帧 BattleMainCB2 也 Update 一次。
  新 caught_naming_ready 记录 case 2 对前一 CB2 active 的读取，
  不在末尾 Update 刚清除 active 时提前启动命名装载。
  因而 YES 帧 BG/OBJ 都减 2，后续仍交替；35 次后快 fade
  完成，36 次的 case 2 callback 才建立命名装载。
* 实际捕获回归覆盖队伍/电脑与图鉴新/已登记：逐阶段检查
  装载全黑、未闪烁/未计时/未录入/未安置；淡入/淡出逐帧
  核对 BG/OBJ 独立系数及背景/图标/半透明光标；检查完成后
  留一 callback 才启用输入/退出，及首个闪烁 callback 的颜色。
  原快速淡出整屏形态回归继续覆盖普通/闪光与 Unown/Spinda。
* 最终专项与全量 app 1880 通过、0 失败、11 忽略；
  网页 debug 与 Linux dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。本轮未重跑浏览器交互冒烟。
  证据：assets/recreation-capture-naming-load-*.log。
* 仍待 ROM 完整链路逐帧与音频对照、确认 OK 后
  STATE_PRESSED_OK/保存文本/电脑提示的任务节拍、其他命名
  模板的装载转换，以及普通战斗结束的旧 16 帧全屏淡出。
  本轮只补捕获命名装载与已核对的 callback 顺序，不宣称
  完整命名链路或完整游戏已复刻完成。

捕获命名返回回调与黑屏连续性纠正（2026-10-08）：

* 纠正前几轮待办里的“捕获命名后返回战斗重建/淡入”：
  naming_screen.c:MainState_Exit 直接 SetMainCallback2(returnCallback)，
  Cmd_trygivecaughtmonnick 传入的是 BattleMainCB2；这条路径
  没有调用 ReshowBattleScreenAfterMenu（那是背包/队伍菜单的
  返回路径）。命名淡出后原版保留黑色调色板，写昵称、安置
  捕获成员、结束战斗都在黑屏下完成，随后才返回场地。
  不应为这个捕获分支添加战斗重建/淡入动画。
* main.c:CallCallbacks 先 CB1 后 CB2；MainState_Exit 在 CB2
  的命名任务中换回调，因此当前帧 CB1 已经见过旧回调。
  新 CaughtNamingReturn 保留一帧黑屏与待写昵称，下一帧才
  执行 Cmd_trygivecaughtmonnick case 3 的写回/脚本推进。
  不在退出淡出刚清除 active 的同一帧提前改成员记录。
* Battle.caught_naming_returned 从回调切换起持续保持黑屏，
  包括昵称写回、GiveCaughtMon 安置和最终战斗退出。
  此前 clear overlay/clear naming fade 后旧战斗立即重绘，
  会在场地返回前短暂闪回战斗；现在直到 field callback
  接手才显示场地。普通 NO 路径和其他菜单返回未改。
* 扩展实际捕获回归：队伍与电脑、新登记与已登记物种，
  逐帧核对回调切换帧仍保留旧名与原 party/box 数量；
  下一帧才写回且仍未安置；安置及最终退出的每帧画面
  都严格 RGBA(0,0,0,255)，输入不提前推进或重复安置。
  退出后确认返回 Route1，保留新昵称、原成员与原盒内成员。
* 专项与全量 app 1880 通过、0 失败、11 忽略；
  网页 debug 与 Linux dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。本轮未重跑浏览器交互冒烟。
  证据：assets/recreation-capture-naming-return-*.log。
* 仍待：进入命名的资源装载节拍、命名切换全过程的 ROM
  精确帧相位与音频对照；普通战斗结束仍使用旧 16 帧
  全屏退出淡出，尚未统一到原版快速淡出的双 bank 节拍。
  本轮只纠正捕获命名返回行为，不宣称整条捕获链已对齐。

捕获命名前的战斗快速黑色淡出（2026-10-08）：

* 对照 battle_script_commands.c:Cmd_trygivecaughtmonnick case 1/2，
  YES 先 BeginFastPaletteFade(3)，等 active 清除才 DoNamingScreen；
  YES/NO 窗口没有提前销毁。端口此前直接切至命名淡入。
* 新 FastBlackFade 对照 palette.c:BeginFastPaletteFadeInternal/
  UpdateFastPaletteFade：开始时立即处理一 bank，RGB555 每通道
  减 2 并钳至 0，BG/OBJ 交替，y=31 每 OBJ pass 减 2；
  y=0 时两 bank 全部填黑，随后五次软件收尾才清除 active。
  同时支持 OBJ-first；此调用使用 BG-first（普通淡入最终
  OBJ pass 后的 bank），全流程精确 ROM 帧相位仍需复核。
* Battle 持有 caught_naming_enter_fade；CaughtNaming 期间
  忽略所有输入、保持脚本位置和捕获成员，快速淡出完成才
  awaiting_caught_naming。此时 Game 才建立原有命名淡入。
  战斗绘制按现有 BG/OBJ 的分类分别减通道，YES/NO 用同一
  BG 调色板路径保留到黑色，命名返回完成后清除此淡出状态。
* 新算法回归覆盖所有 32 个通道值、BG/OBJ 两种开始顺序、
  最终两 bank 填黑和五次收尾，并明确减法不同于普通混合。
  整屏逐帧回归覆盖 Rattata/Unown/Spinda 的普通/闪光捕获图像，
  背景、消息与 YES/NO 窗口，验证 36 次后才允许进入命名。
  实际捕获回归覆盖队伍/电脑与图鉴已登记/新登记：背景、
  捕获图像或健康框、选择窗口像素逐帧检查；按 A/B/方向键
  不改变选择、提前写昵称或安置成员，两 bank 结束时整屏黑。
* 专项和全量 app 1880 通过、0 失败、11 忽略；网页 debug
  与 Linux dev 构建通过，git diff --check 通过。
  Chromium 使用本轮隔离临时 profile 访问本地 8081，WASM HTTP 200、
  加载提示消失、错误提示隐藏、无 JS exception/网络加载失败；
  最终冒烟采样 56–60 FPS。截图确认标题画面，画布获得焦点后
  Enter 进入操作说明，Z 使说明翻至按键介绍，验证真实键盘输入。
  页面按键说明此前把 Enter 错标为 A、Backspace 错标为 B；
  对照 dotzuki-renderer 0.8.2 的 keycode_to_gb_button，修正为
  Z=A、X=B、Enter/Space=Start、Backspace/Right Shift=Select，
  浏览器 DOM 验证新说明。只改说明，不改变共享键盘映射。
  证据：assets/recreation-capture-naming-fast-fade-*.log/json/png。
* 仍待：命名资源装载的原版节拍、返回战斗重建/淡入、
  完整转换的 ROM 帧序和音频对照。本轮未替换普通战斗
  结束的旧淡出，也不宣称完整捕获链或完整复刻已完成。

捕获命名淡入与输入锁定（2026-10-08）：

* 对照 naming_screen.c:MainState_FadeIn/WaitFadeIn，命名画面
  先将 BG/OBJ 置黑，再用 BeginNormalPaletteFade(ALL,0,16,0,BLACK)
  淡入；gPaletteFade.active 清除后才启用输入与光标闪烁。
  新 CaughtNamingFadeIn 复用 PaletteFade 的交替 bank 和收尾，
  保留捕获战斗；淡入阶段不执行 NameEntry.update，按键不录入。
* 命名淡入/淡出共用 apply_naming_fade。可见的半透明光标
  必须在背景淡入后按 OBJ bank 淡入其前景调色板，再以
  BLDALPHA(12,8) 混合。抽出 draw_cursor/draw_base 避免先混合
  最终画面再套 BG 系数。光标闪烁禁用时保留原调色板。
  光标 alpha 同步改为 RGB555 计算、饱和、展开，而非 RGB888
  直接运算；正常键盘也使用相同的硬件通道公式。
* 扩展实际捕获回归：队伍与满队电脑命名（新/已登记物种）
  逐帧检查首帧全黑、BG/OBJ 交替、图标和半透明光标颜色、
  20 帧以上淡入与收尾。反复按 A/方向键不输入字符、不移动
  光标、不写回成员或提前安置；结束才交给可操作的命名页。
* 专项回归通过；全量 app 1878 通过、0 失败、11 忽略；
  网页 debug 与 Linux dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。本轮未验证浏览器 FPS/键盘运行表现。
  证据：assets/recreation-capture-naming-entry-*.log。
* 仍未接入命名前战斗的 FAST_FADE_OUT_TO_BLACK、命名资源
  装载节拍及返回战斗重建/淡入。此处只补普通命名淡入，
  ROM 帧序与音频的完整转换对照仍待完成。

捕获命名退出的双 bank 淡出与延迟写回（2026-10-08）：

* 对照 naming_screen.c:MainState_FadeOut/Exit 和
  Cmd_trygivecaughtmonnick case 3：命名退出使用
  BeginNormalPaletteFade(PALETTES_ALL,0,0,16,BLACK)，
  淡出结束后才回到 BattleMainCB2 并写回 gEnemyParty。
  端口此前确认时立即写回并切换至战斗。
* 新 CaughtNamingFadeOut 保留键盘、可选电脑提示、待写昵称
  和已有 PaletteFade 模型。淡出期间忽略按键，成员尚未
  更名/安置；BG/OBJ 两 bank 与 softwareFadeFinishing 完成
  后才写回 captured member 并推进 GiveCaughtMon。
* 满队命名提示使用 scratch 昵称合成文本，捕获成员记录
  在两页提示期间保留原名，提示关闭后走同一个退出淡出。
  普通 Party/Boxed 脚本命名本轮未改其退出流程。
* 稳定退出帧的 OBJ ownership 由图标/玩家、输入箭头、
  下划线和按钮透明像素确定；其余背景/窗口按 BG 系数。
  电脑标准窗口遮住下方按钮，其区域恢复 BG ownership。
  仅用于已确认、无 page swap 且光标在 OK 的退出场景，
  不以单一全屏系数近似原版的交替调色板。
* 实际捕获退出回归按帧对比独立 RGB555 黑色混合公式的
  背景/彩色图标像素，验证两 bank 交错、提示覆盖按钮、
  20 帧以上淡出与收尾、输入锁定及延迟写回和安置。
  全量 app 1878 通过、0 失败、11 忽略；加严后的 bank
  像素专项再次通过；网页 debug 与 Linux dev 构建通过，
  本地 8081 HTTP 200，git diff --check 通过。
  证据：assets/recreation-capture-naming-fade-*.log。
* 捕获命名进入的 FAST_FADE_OUT_TO_BLACK 逐通道减 2，
  与普通黑色混合不是同一算法，本轮只核实源码未接入。
  命名装载/淡入、返回战斗重建/淡入和 ROM 精确帧比较
  仍待继续完成，不宣称命名转换全过程已完整对齐。

成功捕获统计先于 Gotcha/图鉴/命名（2026-10-08）：

* 对照 BattleScript_SuccessBallThrow：先按 gLastUsedItem
  是否 ITEM_SAFARI_BALL 跳过，然后 incrementgamestat，才
  打印 Gotcha 并进入图鉴/命名。端口此前在结束淡出之后
  才计数，命名和图鉴期间统计仍是旧值。
* finish_ball_throw 成功分支提交一次 capture_stat_requested，
  Game 在同一更新消费并计数。失败投球不提交，消费之后
  多帧图鉴、命名、提示以及结束回调均不重复计数；移除
  旧结束回调的增量。caught_in_safari 同样按球种记录，
  不依据 pending.safari 战斗流程标志判断统计豁免。
* 新 Battle 回归覆盖 POKE/MASTER/SAFARI × 两种战斗标志、
  一次性消费和逃球，验证统计请求在图鉴/结束之前产生。
  实际捕获回归逐帧检查成员一旦 caught 就能读到新计数，
  新/已有图鉴、YES/NO、入队/满队换箱均保持一次。
* 新实际 Safari THROW BALL 回归使用固定可捕获的 HP/因子
  夹具，验证成功捕获而非只逃走，并完成图鉴/NO/入队，
  全流程 GAME_STAT_POKEMON_CAPTURES 均保持原值。
  全量 app 1878 通过、0 失败、11 忽略；网页 debug 与
  Linux dev 构建通过，本地 8081 HTTP 200，git diff --check
  通过。
  证据：assets/recreation-capture-stat-*.log。
* 成功计数的指令顺序已修正，精确到 ROM 帧的 ball 脚本
  交接仍需比较；命名淡出/返回和分页释放边界仍待继续对齐。

满队捕获 NO 电脑提示四分支与分页（2026-10-08）：

* 对照 battle_message.c 的 gCaughtMonStringIds，NO 捕获的
  printfromtable 使用与 naming_screen 相同的 pc_transfer.inc
  四个模板。此前端口用开战时拼接的四行固定句子，缺少
  原箱已满说明，也未保留原 \p 的按键分页。
* GiveCaughtMon 安置请求由 Game 消费前，NO 满队使用已有
  caught_pc_transfer_message 更新真实昵称、目的箱变量和
  满箱警告状态，再将该场战斗的旧 transfer 文本替换为
  CaughtPcPage：一页两行，中间页等待 A/B，不会自动超时；
  最后一页按原 waitmessage B_WAIT_TIME_LONG 继续，不再画
  中间页的等待光标。翻页发送原 SE_SELECT。
* YES 命名提示路径仍跳过战斗里的重复文本；NO 文本显示前
  已安置成员，完成后不重复添加。安置仍保留 original caught
  成员资料，文本不再依赖开战时的固定种类串。
* 实际投球回归扩展为 Someone/Bill × 当前箱可用/已满 ×
  新/已有图鉴八种 NO 组合，检查两个页面的原始行、120 帧
  等待不跳页、B 翻页及最终唯一入箱。全量 app 1876 通过、
  0 失败、11 忽略；网页 debug 与 Linux dev 构建通过，
  本地 8081 HTTP 200，git diff --check 通过。
  证据：assets/recreation-capture-no-pc-*.log。
* 仍需 ROM 逐帧校验分页释放、加速打印与最后等待帧的边界，
  本轮只对齐文本、分页等待和脚本顺序；命名淡入淡出与
  捕获统计时机仍待继续实现。

捕获脚本安置成员先于提示与结束淡出（2026-10-08）：

* 对照 BattleScript_SuccessBallThrow/SkipNickname 和
  Cmd_givecaughtmon：NO 满队分支先 givecaughtmon，再打印
  电脑提示；YES 从命名回调返回后同样先 givecaughtmon，
  再设置结束结果。此前端口等到结束淡出完成才入队/入箱。
* 增加捕获脚本 GiveCaughtMon 步，Battle 提交一次安置请求；
  Game 在绘制后续提示/启动结束淡出前消费请求，设置原成员
  捕获来源并入队或入箱。Battle 保留已交付成员的原始信息，
  caught_delivered 阻止 finish/end 回调再次添加。
* 独立 Battle 客户端仍可由 finish 结算未消费的捕获；游戏
  实际脚本路径在 GiveCaughtMon 消费请求，完成回调只同步
  原队伍的 HP/状态/PP 等，保留此前已安置的新成员。
* 扩展实际捕获回归：YES 队伍与满队换箱在命名返回后的
  下一更新安置、结束淡出尚未开始；NO 满队在电脑文本阶段
  就能读取箱内成员，战斗未结束。新/已有图鉴均覆盖，检查
  昵称、原队伍/已有箱成员及结束前后数量不变，防止重复入箱。
  全量 app 1876 通过、0 失败、11 忽略；网页 debug 与
  Linux dev 构建通过，本地 8081 HTTP 200，git diff --check
  通过。
  证据：assets/recreation-capture-delivery-*.log。
* 指令顺序已修正，但原作同帧脚本执行与端口请求交接的
  精确帧数仍需 ROM 比较；命名淡出/返回节拍、NO 文本四分支
  和捕获统计 incrementgamestat 的时机也待继续对齐。

满队捕获命名画面电脑提示（2026-10-08）：

* 对照 naming_screen.c:DisplaySentToPCMessage 与
  MainState_WaitSentToPCMessage：满队捕获的 YES 命名确认后，
  在同一命名画面画标准对话窗口，文本用新昵称；打印机
  完成后仅 A 能退出，B 仅能加速打印/释放中间分页等待。
  新 CaughtPcMessage 持有成员键盘与独立 Dialogue，保留
  Battle/caught，未关闭前不结束战斗、不入箱。
* 使用 pc_transfer.inc 原四种文本：Someone/Bill × 当前
  箱可用/已满。按 IsDestinationBoxFull 维护目的箱变量与
  FLAG_SHOWN_BOX_WAS_FULL_MESSAGE，已提示的满箱不重复
  警告；成员昵称（包括首尾空格）与两个箱名均原样保留。
* 标准窗口使用固定 DARK_GRAY/WHITE/LIGHT_GRAY 文本与
  普通边框，不继承场地 NPC 的说话颜色或 signpost 标志。
  提示画在键盘上，原成员图标继续显示。
* YES 回调推进到捕获结束路径，跳过战斗中重复的 transfer
  文本；NO 保持原有战斗提示路径。本轮未重写 NO 文本。
* 新四模板/重复警告回归，以及实际捕获→命名→两页提示→
  B 不能结束→A 返回并安置的回归通过；图鉴新/已有均覆盖，
  验证窗口白底、成员图标像素、原队伍/箱成员不被更名。
  全量 app 1876 通过、0 失败、11 忽略；网页 debug、Linux
  dev 构建通过；本地 8081 HTTP 200，git diff --check 通过。
  证据：
  assets/recreation-capture-pc-message-*.log。
* 命名淡出/返回节拍与 givecaughtmon 精确指令帧安置仍待
  核对；B/A 加速打印沿用共享 Dialogue，尚未对本画面做
  ROM 逐帧比较，不宣称捕获命名全过程已完全一致。

捕获命名保留战斗并先写回原成员（2026-10-08）：

* 对照 Cmd_trygivecaughtmonnick case 2/3：YES 的命名目标
  仍在 gEnemyParty，命名回调返回 BattleMainCB2，写回原成员
  后才执行 givecaughtmon。端口此前先结束战斗并安置到
  队伍/电脑，再在场地打开命名，顺序不符。
* 新 CaughtNaming 阶段保持 Battle/caught 与脚本位置。
  Game 的 CaughtBattle 命名目标直接使用 battle.caught，
  命名覆盖活跃战斗的画面、独占输入，确认后写回同一成员，
  finish_caught_naming 才推进战斗脚本。未确认时不会触发
  战斗结束淡出、入队或入箱。普通脚本 Party/Boxed 命名保留。
* 删除旧 pending_nickname、caught_naming_target 与场地
  open_caught_mon_naming 的路径，结束回调不再二次命名。
  回归验证实际投球到图鉴/YES，命名闲置 120 帧不结束，
  Game.draw 完整画面等于命名画面，成员安置前可读到新名，
  后续入队/自动换箱保留该昵称且不修改原队伍/已有箱成员。
* 首次与已有图鉴、队伍与满队换箱专项通过；全量 app
  1875 通过、0 失败、11 忽略；网页 debug 与 Linux dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  证据：assets/recreation-capture-naming-order-*.log。
* 尚未对齐命名进入/返回的原生淡出节拍、满队命名画面上
  DisplaySentToPCMessage 及 YES 返回后跳过战斗 PC 文本。
  当前满队提示仍由战斗脚本打印；givecaughtmon 的实际入队
  入箱仍在战斗结束回调，精确指令帧安置需进一步调整。

命名原样写入及箱名空白模板（2026-10-08）：

* 对照 naming_screen.c:SaveInputText，源码虽注释为“从首个
  非空格复制”，实际仅用该字符判断是否保存，然后从整个
  textBuffer 起点复制。修正 trim() 删除首尾空格的偏差；
  新 confirmed_name 只将空缓冲/全 CHAR_SPACE 视为不覆盖，
  任何含其他字符的输入均保留完整内容。
* 玩家/劲敌、捕获/箱内成员脚本、手写改名、孵化以及 PC
  箱名确认回调统一使用该规则。孵化回调此前即便空白也会
  清空旧 nickname，现保留其原 destination；改名对话与
  实际存储使用相同结果，成员变量缓冲也保留原样字符串。
* sPcBoxNamingScreenTemplate 同样 copyExistingString = FALSE。
  修正新箱名输入框预填旧箱名的偏差，更新键盘回归为从
  空白输入八字符、满格移向 OK 后 DEL 的原版行为。
* 新真实确认回调回归覆盖空输入、全空格、前/后空格、
  两端和中间空格，验证队伍/电脑、改名、箱名、孵化及
  玩家/劲敌结果。全量 app 1875 通过、0 失败、11 忽略；
  网页 debug、Linux dev 构建通过；本地 8081 HTTP 200，
  git diff --check 通过。
* 捕获命名时序与满队命名屏提示尚未完成；本轮已核对
  原版 trygivecaughtmonnick 的 YES 回到 SkipNickname 路径，
  命名先修改 gEnemyParty，givecaughtmon 才安置成员。
  端口当前在结束后安置并命名，仍需重构这段场景交接。
  证据：assets/recreation-naming-input-*.log。

成员命名屏图标、性别与空白输入（2026-10-08）：

* 对照 naming_screen.c 的 sMonNamingScreenTemplate、
  DrawMonTextEntryBox、NamingScreen_CreateMonIcon 和 DrawGenderIcon：
  原版标题使用物种名，输入框 copyExistingString = FALSE，
  精灵图标中心 (56,40)，性别位于 WIN_TEXT_ENTRY 的 (0x68,1)。
  修正端口一直绘制玩家图像、缺少性别和错误预填昵称的问题。
* 新 mon_identity 保存种类/性格值；命名图标取原 32x32 首帧，
  SpriteCallbackDummy 不切换帧，不按 shiny 改配色，Unown 按
  性格值选形态。男女符号按原 keyboard.pal 索引 9/8 与 5/4
  转为 GBA 5-bit 颜色；无性别不绘符号。标题独立于旧昵称。
* 捕获/箱内/脚本命名、手写改名入口及孵化命名共用成员模板，
  从空白开始；空白确认保留原成员名。手写改名回调此前先
  将 typed（可能为空）写入 nickname，再只在对话里保留旧名，
  现先确定最终名称再写回。修正旧测试基于预填内容的断言，
  并让改名驱动在 overlay 打开时停止确认，避免继续输入 A。
* 新像素回归覆盖六种种类/性格组合 × 队伍/电脑 × 普通/闪光，
  检查图标全部非透明像素、性别区域、物种标题及空白确认。
  全量 app 1874 通过、0 失败、11 忽略；网页 debug 与 Linux
  dev 构建通过，本地 8081 HTTP 200，git diff --check 通过。
* 仍待核对捕获命名发生在安置成员前的时序、满队命名屏
  DisplaySentToPCMessage、命名返回战斗和淡入/淡出节拍。
  证据：assets/recreation-naming-identity-*.log。

捕获昵称写回目标（2026-10-08）：

* 原命名入口优先取队伍最后一只；满队捕获已送入电脑时，
  pending_catch_box 又已清空，导致昵称误写第六只队伍成员。
  现在在捕获实际入队/入箱时记录精确 Party/Boxed 槽位，
  命名入口消费该目标，NO 或下一场战斗清除瞬时状态。
* 扩展实际投球回归：YES 入队命名、满队且当前箱满自动换箱、
  下一箱已有两只，以及首次/已有图鉴记录。确认命名回调只
  修改新捕获成员，已有箱成员及全部队伍昵称保持原值；
  目标消费后不能再次打开无关成员命名。
* 原 Cmd_trygivecaughtmonnick 命名的是 gEnemyParty 的原捕获
  成员，再由 givecaughtmon 交付。端口仍在结束战斗并安置
  成员后打开场地命名，本次修正写回对象；原版命名时序、
  返回战斗画面及命名屏成员图像仍待继续核对，未宣称完成。
* 全量 app 1873 通过、0 失败、11 忽略；网页 debug 与 Linux
  dev 构建通过，本地 8081 HTTP 200，git diff --check 通过。
  证据：assets/recreation-capture-naming-*.log。

捕获图鉴关闭后的背景、闪光图像和昵称选项（2026-10-08）：

* 对照 Cmd_displaydexinfo 的 case 3/4/5：重建捕获背景与原
  成员图像后，脚本继续进入昵称询问，背景不会恢复为完整
  战场。端口此前在 DexInfo 清空时丢失重建状态。新增瞬时
  caught_backdrop，完成关闭后保持该背景，直到战斗交还场景。
* 重建捕获图像使用原成员种类/性格值产生形态，再按成员
  shiny 应用自身配色，修正闪光捕获图回落为普通颜色的遗漏。
* 原昵称阶段只有输入逻辑、没有选项绘图。接入原版
  HandleBattleWindow(23,8,29,13) 的用户边框、B_WIN_YESNO
  文本位置和 BattleCreateYesNoCursorAt 的两块原始光标瓦片。
  原框内留出第 24 列给光标，文字从第 25 列开始；光标两行
  间隔 16 像素，窗口绘在重建背景之上。
* 光标以原 textbox 索引像素保存，由新增提取脚本重新生成。
  LoadBattleMenuWindowGfx 用用户边框 palette 替换 BG palette 1，
  故渲染使用当前用户边框配色，不能固定用 textbox2.pal。
* 新回归从实际成功捕获脚本进入图鉴，关闭并继续到昵称阶段，
  覆盖 CHARMANDER、UNOWN B、SPINDA 12345678 × 普通/闪光，
  正面图逐像素正确且空闲帧保持。另一个实际输入回归验证
  默认 YES 可见、Down 移至 NO、原光标瓦片绘到新行且旧行
  清除、A 选择 NO 结束捕获，未打开命名。
* 验证：capture_ 专项 5 passed / 3 ignored；firered-app 全量
  1873 passed / 0 failed / 11 ignored。网页 debug WASM、Linux dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根 assets/ 下 recreation-capture-backdrop-{targeted,
  full,web-build,linux-build}.log。data 本轮未修改。
* 原版文字打印时序、用户边框的逐帧对照、场景命名屏及
  其他界面配色、实际浏览器 FPS/输入、完整剧情和全部
  dotzuki 平台验收仍需继续，不能由这些静态回归认定完成。

队伍详情闪光正面配色与原版星标（2026-10-08）：

* 核对 PokeSum_CreateMonPicSprite：原版传递成员 OT_ID 与
  personality 选择精灵调色板。端口队伍详情此前未传 shiny，
  仅显示普通图。PageText 接收实际成员 shiny，普通详情和
  翻页的正面图先生成个体形态/斑点，再应用自身闪光配色。
  招式详情的菜单图标不替换成闪光配色，符合原版 CreateMonIcon。
* 提取 graphics/summary_screen/shiny_star.png 的第 1 帧，
  8×8，按 gbapal 的 5 位色扩展；CreateShinyStarObj 使用该
  静态帧，非闪烁替代图。HideShowShinyStar 的中心 (106,40)
  / 招式详情 (8,24) 对应左上 (102,36)/(4,20)，仅 shiny 且
  非蛋时显示；Info/Skills/Moves 普通翻页期间保持对象。
* 新绘图回归覆盖 CHARMANDER、UNOWN B、SPINDA 12345678
  三类的三张正面详情页，逐像素验证闪光图，原 8×8 星标
  遮罩和硬件配色、四个普通翻页方向全帧以及蛋/普通成员隐藏。
  实际场景队伍菜单绘图回归验证传入 shiny、原调色板的橙色
  斑点变为 shiny.pal 的绿色和星标，取消 shiny 后星标消失。
* 验证：原总结专项 10 passed；新增闪光专项 2 passed；
  firered-app 全量 1871 passed / 0 failed / 11 ignored；网页
  debug WASM、Linux dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。日志为根 assets/ 下 recreation-summary-shiny-
  {targeted,full,web-build,linux-build}.log；data 本轮未修改。
* 总结页特殊招式详情出入的动画时序、精灵弹跳、其他界面的
  闪光配色、实际浏览器 FPS/输入、原版逐帧、完整剧情和
  全部 dotzuki 平台验收仍未完成，继续独立核对。

晃晃斑原版动态正面斑点（2026-10-08）：

* 提取 graphics/spinda_spots 四个 16×16 原遮罩、SPINDA 正面
  索引像素与调色板，新增 extract_spinda_spots.py，可从只读
  原版源码参考目录重新生成三个资源。没有绘制替代斑点。
* 实现 pokemon.c DRAW_SPINDA_SPOTS：四个字节分别控制遮罩
  x/y 的 −8..+7 偏移，仅索引 1..3 转为 5..7，重叠已着色
  像素不重复染色；背图和菜单小图标保持静态，透明度保持。
  IconDb::front_for 返回借用/拥有像素，普通种类不复制，
  SPINDA 动态生成并随调用释放，不以永久泄漏缓存保存个体。
* 所有既有正面图调用适配动态图像，包含单/双打、捕获询问、
  图鉴登记/分类/详情/分布、总结、孵化、交换及场景图像。
  单打闪光缓存仍以当前种类和外形性格值作键，先生成斑点再
  替换自己的闪光调色板；双打也沿用相同顺序。
* 将原版 C 宏独立编译，对原 4bpp 瓦片运行后转为 RGBA。
  数据回归与九个性格值的原版输出 FNV-1a 64 位哈希一致，
  包含 0、88888888、FFFFFFFF、12345678、DEADBEEF、87654321、
  1、F0F0F0F0、0F0F0F0F。独立参考源码/工具/结果保存在
  根 assets/recreation-spinda-native-oracle.{c,json} 和工具文件。
* 闪光回归按原 shiny.pal 三个斑点色检查，保留 alpha；总结
  实际绘图回归覆盖三个性格值的水平翻转逐像素结果，并确认
  相比静态基础图发生至少 20 个斑点像素变化。
* 验证：数据专项 2 passed，总结专项 1 passed；firered-app
  全量 1869 passed / 0 failed / 11 ignored，firered-data 全量
  343 passed / 0 failed。网页 debug WASM 与 Linux dev 构建通过，
  本地 8081 HTTP 200，git diff --check 通过；三个资源重新
  提取的 SHA-256 均保持一致。
  日志为根 assets/ 下 recreation-spinda-{check,data-targeted,
  app-targeted,data-full,app-full,web-build,linux-build}.log。
* 上条晃晃斑动态斑点缺口已补齐。各 UI 的闪光配色、个体
  动画、实际浏览器 FPS/输入、原版逐帧、完整剧情及全部
  dotzuki 平台验收仍未完成，不能由本轮静态像素回归认定。

图鉴首次见到/捕获性格值与未知图腾形态（2026-10-08）：

* 对照 pokemon.c HandleSetPokedexFlag：UNOWN / SPINDA 首次
  SET_SEEN 和首次 SET_CAUGHT 各写入该成员 personality，之后
  不再覆盖；DexScreen_GetDefaultPersonality 读取保存值，图鉴
  使用普通配色。新增 DexPersonalities 与兼容旧存档的默认值，
  保存/读取同步未知图腾与晃晃斑的两项记录。
* 野生遭遇在完成实际 personality 生成后登记；移除钓鱼、甜甜
  香气、陆地/水上及碎岩遇敌在生成成员前的提前 seen，避免其
  抢先占据首次登记。原成员首次捕获时更新记录，并在捕获页
  尚未返回场景前使用该成员的 personality。礼物、交换、进化
  与既有训练家成员登记传递实际个体值。
* 登记页、普通详情、分类页、分布页前图/小图标统一使用保存
  的形态，替代固定 UNOWN A。首次捕获登记页的详情和分类
  捕获标记按 RegisterMonToPokedex 已设置的状态绘制，避免
  返回场景前依赖旧捕获列表而显示身高、体重等问号。
* 三项回归覆盖首次见到/再次见到/首次捕获/再次捕获的更新
  规则、JSON 存档往返与旧文件默认值、未知图腾 B 详情前图
  像素及实际战斗覆盖页的 B 形态和已捕获资料区域像素。
  既有普通/Safari/Unown 遭遇接线回归也检查首次形态记录。
  钓鱼旧回归的提前 seen 断言改为实际两个阶段：待战斗时尚未
  登记，实际生成敌方进入战斗后才 seen；专项 1 passed。
* 验证：专项 3 passed；firered-app 全量 1868 passed /
  0 failed / 11 ignored；firered-data 全量 341 passed / 0 failed。
  网页 debug WASM、Linux dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。日志在根目录
  assets/ 下 recreation-dex-personality-{targeted,full,data,
  web-build,linux-build}.log。
* 晃晃斑的动态斑点渲染仍未实现，本轮仅补齐其 personality
  记录。训练家替补的 seen 时序、图鉴动画逐帧、完整剧情、
  音频/输入和全部 dotzuki 平台的实际验收仍须继续。

捕获图鉴页面与变身重复球修正（2026-10-08）：

* Cmd_trysetcaughtmondexflags / Cmd_displaydexinfo 读取原
  gEnemyParty[0] 种类；端口成功捕获脚本此前把 display_name
  传给 DexInfo，自定义昵称使种类查找失败。页面改用恢复后
  原成员的 species；Gotcha 与登记台词仍保留原昵称，符合
  B_OPPONENT_MON1_NAME，不把昵称改成页面种类名。
* Cmd_handleballthrow 的 REPEAT_BALL 按当前 BattlePokemon
  species 查询已捕获标记。移除开局 enemy_already_caught 单布尔，
  Battle 接收完整 caught_species 快照并在使用时查当前种类；
  普通野生、Safari、Tanoby 未知图腾提前返回路径统一接入。
* 新回归覆盖 DITTO 默认/自定义昵称 × 变身前/后，成功捕获
  的登记台词仍显示原名，真实 DexInfo 状态始终打开 DITTO。
  重复球回归覆盖原种类/复制种类捕获标记的四种组合，变身
  前后分别读取对应种类。场景接线回归覆盖普通/Safari/Unown
  三条分支，以及新种类标记和快照不随场景列表变动。
* 验证：capture_ 专项 3 passed / 3 ignored；firered-app 全量
  1865 passed / 0 failed / 11 ignored。网页 debug WASM 与 Linux
  dev 构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志在根目录 assets/ 下 recreation-capture-dex-{targeted,full,
  web-build,linux-build}.log。data 本轮未修改。
* 原版登记页面的个体图像/形态、捕获动画恢复战场、完整
  剧情、浏览器视觉/FPS/输入、音频、ROM 逐帧与全部 dotzuki
  平台验收仍须继续，不能以本轮规则测试认定完成。

单打敌方变身换出与捕获身份恢复（2026-10-08）：

* 核对 Cmd_ppreduce 的 MOVE_IS_PERMANENT：变身复制的招式不
  写回永久队伍；Cmd_givecaughtmon 给予原 gEnemyParty 成员。
  单打敌方原换出直接将活动副本存入 enemy_queue，导致复制的
  种类、IV、能力、招式永久保留。新增回归先复现 NIDORAN_M
  未恢复 DITTO 的失败，再修正为使用变身前原成员副本。
* 共用 enemy_party_mon 恢复原身份、昵称、性格值、IV、能力、
  招式和 PP Up，叠加活动 HP、主状态和持有物变化；保留变身
  自身已付出的 PP，舍弃复制招式的 PP 消耗。换出和再次上场
  均覆盖，变身及临时外形标记随换人清除。
* 普通捕获成功与截图捕获辅助均使用原成员写回，避免把野生
  百变怪复制的身份存入队伍。实际成功动画结果回归验证原
  DITTO、TRANSFORM 9 PP、当前受伤/睡眠/持有物及最终入队。
* Cmd_handleballthrow 刻意使用当前战斗种类和属性计算捕获率
  与 NET_BALL 加成，与最终给予原成员不同；回归固定复制
  MAGIKARP 后的捕获率与 3 倍捕网球加成，未将其改为原身份。
* 验证：变身专项 16 passed；firered-app 全量 1862 passed /
  0 failed / 11 ignored。网页 debug WASM 与 Linux dev 构建
  通过，本地 8081 HTTP 200，git diff --check 通过。日志在根目录
  assets/ 下 recreation-transform-switch-{before,targeted,full,
  web-build,linux-build}.log。本轮未修改 data。
* AI 无伤害招式队伍的替补选择、临时招式/能力的完整恢复、
  换人回放时序仍需独立核对。剧情、浏览器视觉/FPS/输入、
  ROM 逐帧与全部 dotzuki 平台验收仍未完成。

变身性别显示、迷人与 AI 判定核对（2026-10-08）：

* 纠正上一条初步推断：Cmd_tryinfatuating 从 gPlayerParty /
  gEnemyParty 读取原成员种类和性格值，Cute Charm 亦读取原成员；
  只有 AI Cmd_get_gender 使用当前 BattlePokemon。保持实际招式的
  原成员性别缓存，将单打迷人 AI 评分改为当前种类 + 性格值。
* 对照 UpdateNickInHealthbox，单/双打血条性别使用变身前成员，
  单打敌方保存原成员副本，双打沿用 pre_transform。尼多兰仅
  默认种类名不追加性别符号，自定义昵称追加原性别符号。
* 新回归覆盖单打性别显示、AI 与实际迷人判定的差异，以及双打
  双方 × 左右槽 × 原无性别/原男性变身成相反性别类别。回归发现
  双打迷人原判断未排除无性别使用者，已补齐双方均有性别的条件。
* 验证：专项 2 passed；firered-app 全量 1860 passed /
  0 failed / 11 ignored，git diff --check 通过。网页 debug WASM 和 Linux
  dev 构建通过，本地 8081 HTTP 200。日志在根目录 assets/ 下
  recreation-transform-gender-{targeted,full,web-build,linux-build}.log。
* 本轮未修改 data。永久身份恢复、换人回放时序、剧情、浏览器
  视觉/FPS/输入、ROM 逐帧及全部 dotzuki 平台验收仍未完成。

变身原名与目标种类台词修正（2026-10-08）：

* 对照 BattlePokemon 复制范围：nickname 位于 pp 之后，不随
  变身复制。Mon::display_name 的空昵称回退依赖 species，此前
  变身会使未取昵称者改用目标名。变身前在活动副本固定原始
  默认名，自定义昵称保持；永久队伍的空昵称表示仍保留。
* 单/双打共用 apply_transform，统一已修正的名字、IV、种类、
  属性、能力、招式 PP 与阶段复制，避免双打再次遗漏字段。
  对照 PREPARE_SPECIES_BUFFER，变身完成台词使用目标种类名，
  不使用其昵称；单打敌方使用已有 Wild/Foe 前缀，与原版
  B_ATK_NAME_WITH_PREFIX 一致。
* 对照 UpdateNickInHealthbox 直接读取 MON_DATA_NICKNAME，移除
  单/双打敌方血条框额外附加的未知图腾字母后缀；字母形态仍
  由精灵图像表示，变身后的原名不会追加目标形态字母。
* 两项新回归覆盖单打双方、双打双方 × 左右槽 × 空/自定义
  昵称，目标自定义昵称 BUBBLES：完成台词正确报告 MAGIKARP，
  后续 SPLASH 出招仍显示 SMEARGLE/INK；单打直接写回和换人
  后写回、双打 outgoing_party_mon 均保留原昵称表示。
* 验证：名称专项 2 passed；firered-app 全量 1858 passed /
  0 failed / 11 ignored；网页 debug WASM 与 Linux 原生 dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根目录 assets/ 下 recreation-transform-name-{targeted,full,
  web-build,linux-build}.log。data 本轮未修改。
* 上条名称缺口已修正。继续核对 UpdateNickInHealthbox 与
  Cmd_tryinfatuating：此前将迷人推断为读取当前战斗种类，
  该推断不正确，后续性别核对条目已纠正。实际迷人与血条框
  都读取原队伍成员；只有 AI Cmd_get_gender 读取战斗种类。
  完整复制/换人时序、剧情、浏览器视觉/FPS/输入、ROM 逐帧
  和所有 dotzuki 平台验收仍未完成。

变身临时外形与未知图腾闪光资源修正（2026-10-08）：

* 对照 battle_gfx_sfx_util.c 的前/背图加载：外形使用目标的
  gTransformedPersonalities，配色仍根据变身者自己的 OT/性格
  判定闪光。单打双方和 DoubleBattler 保存临时 picture_personality，
  正/背图及图标读取目标值，Mon 自身性格和闪光标志不改写。
  单打换人清除该值，双打新入场构造清除；原队伍保持自身性格。
* 单打闪光缓存增加外形性格键，避免同种未知图腾从 A 变 B
  沿用旧图像。双打原先未使用闪光配色，现以活动成员自身
  shiny 标志重着色，变身后不会继承目标的闪光状态。
* 像素回归发现 shiny_map 没有未知图腾：转换器只查顶层
  front.png，而该种族图片在字母子目录。转换器改用 a/front.png
  生成共享配色；补入原版 unown 四对颜色，重新提取对照显示
  其余既有条目无变化。新增数据回归验证 28 种形态的正/背图
  均能重着色且保留透明度。
* 两项应用回归覆盖单打双方与双打双方 × 左右槽 × 自身闪光
  两状态，目标为不同字母/相反闪光状态。实际精灵区像素与
  目标外形对照一致；双打等待发球实体化后验证自身闪光导致
  像素变化，避免空白画面通过。检查永久性格、单打清除和
  双打敌方变身换出再入场后的临时值清除/原性格恢复。
* 验证：外形专项 2 passed；firered-app 全量 1856 passed /
  0 failed / 11 ignored；firered-data 341 passed / 0 failed；网页
  debug WASM 与 Linux 原生 dev 构建通过，本地 8081 HTTP 200，
  git diff --check 与转换器 Python 编译检查通过。日志为根目录
  assets/ 下 recreation-transform-picture-{check,targeted,data,full,
  web-build,linux-build}.log。
* 此项解决上条形态选择，仍未证明完整变身动画/闪光音效与
  ROM 逐帧等价。继续发现未取昵称的 Mon::display_name 随变身
  后 species 改变，而原版 nickname 位于复制范围之后并保留；
  变身后的原名显示仍需修正。完整战斗生命周期、全部剧情、
  浏览器视觉/FPS/输入及所有 dotzuki 平台验收继续未完成。

变身复制 IV 与永久队伍隔离修正（2026-10-08）：

* 对照 BattlePokemon 布局及 Cmd_transformdataexecution：复制到
  offsetof(pp) 的范围包含六项 IV；Cmd_hiddenpowercalc 使用
  战斗者 IV 计算类型/威力。单打 apply_transform 和双打变身
  分支现在复制目标 IV；其余位于范围之后的 PP Up 仍保留自身。
* 扩展两项变身专项：单打双方与双打双方 × 两槽，变身者原
  IV 全 0、目标全 31，活动成员 IV 变为全 31，实际出招共用的
  dynamic_move_view 返回觉醒力量威力 70 / 恶属性 17。原
  复制 PP 与自身 PP Up 的断言保留。
* 单打分别检查直接战斗结束写回、换人后写回，永久成员 IV
  都是原来的全 0；双打检查 outgoing_party_mon 恢复原 IV。
  扩展既有双打敌方变身/换出/再入场回归，活动时复制玩家全 0
  IV，再入场恢复原 DITTO 的全 31 IV 与原招式/PP。
* 验证：变身专项 2 passed；firered-app 全量 1854 passed /
  0 failed / 11 ignored；网页 debug WASM 与 Linux 原生 dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根目录 assets/ 下 recreation-transform-ivs-{targeted,full,
  web-build,linux-build}.log。未新增测试数，只扩展已有回归。
* 上条 IV 缺口已修正，尚非变身后所有实战伤害的 ROM 逐帧
  证明。继续发现渲染仍使用变身者自身 personality；原版将
  transformedMonPersonality 送到 gTransformedPersonalities，
  battle_gfx_sfx_util.c 的精灵外形读取这个目标值。变身为未知
  图腾等性格决定的外形仍需核查修正，不能直接改写永久性格。
  完整复制/换人时序、剧情、浏览器视觉/FPS/输入、ROM 逐帧
  和所有 dotzuki 平台验收仍未完成。

变身复制招式的 PP 初始化修正（2026-10-08）：

* 对照 Cmd_transformdataexecution：复制招式的初始 PP 是
  min(招式基础 PP, 5)，不读取目标已消耗的 PP。新增共享
  transform_move_pp，单打 apply_transform 与双打变身分支
  均使用它，目标 0 PP 不再导致复制招式也不可用。
* 两项新回归覆盖单打双方与双打双方 × 两活动槽：目标
  TACKLE/RECOVER/SKETCH/SPLASH 分别剩 0/1/0/4 PP，复制后
  得到 5/5/1/5。变身者自身 PP Up 仍为 [3,2,1,0]，不复制
  目标加成（BattlePokemon 的 ppBonuses 位于复制范围之后）。
  单打换人并写回后仍是 SMEARGLE/TRANSFORM 9 PP；双打
  persistent_moves 同样保留 TRANSFORM 9 PP。
* 验证：变身专项 2 passed；firered-app 全量 1854 passed /
  0 failed / 11 ignored；网页 debug WASM 和 Linux 原生 dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根目录 assets/ 下 recreation-transform-pp-{targeted,full,
  web-build,linux-build}.log。data 本轮未修改。
* 上条变身 PP 缺口已修正。继续检查 BattlePokemon 布局发现
  原版复制范围包含目标 IV，而单/双打当前没有复制 IV；
  Cmd_hiddenpowercalc 读取战斗者 IV，端口也读取活动成员 IV，
  因此变身后的觉醒力量类型/威力仍需修正。完整复制字段与
  换人生命周期、剧情、ROM 逐帧、浏览器视觉/FPS/输入和
  所有 dotzuki 平台验收继续未完成，未部署或提交在途工作。

战斗菜单与概要页的 PP 加成显示修正（2026-10-08）：

* 对照 battle_main.c 的 ChooseMove 数据与
  pokemon_summary_screen.c 的概要行，二者最大 PP 均调用
  CalculatePPWithBonus。新增共享 move_window_info 读取活动
  成员各槽的加成，双打的换人/回合与道具刷新使用它。
* 移除单打开战时捕获的 player_move_info 缓存；FIGHT 绘制
  根据当前成员生成信息，避免换人和招式变化后仍显示旧招。
  概要四个现有招式行提取为 summary_move_rows，并显示对应
  加成上限；第五个待学习招式仍按原版显示基础 PP。
* 两项新增回归覆盖概要/战斗行的 56/24/1/64 上限与当前 PP，
  单打主力与换人后的实际 PP/TYPE 窗口内部像素对照（排除
  继承战斗背景的外角），双打两个活动槽及真实换人/回合刷新
  后的成员加成上限。像素对照是端口渲染回归，非 ROM 逐帧对照。
* 验证：绘制专项 1 passed；firered-app 全量 1852 passed /
  0 failed / 11 ignored；网页 debug WASM 和 Linux 原生 dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根目录 assets/ 下 recreation-pp-display-{check,targeted,
  full,web-build,linux-build}.log。data 未新增变化或重复全量测试。
* 继续检查发现单/双打 Transform 用目标当前 PP 的 min(5)
  初始化复制招式，原版使用招式基础 PP 的 min(5)，目标耗尽
  不应限制复制招式；这个差异待修正。PP 菜单/其他恢复入口、
  完整战斗生命周期、剧情、正常游玩/ROM 逐帧、浏览器 FPS/
  输入与所有 dotzuki 平台的验收仍未完成。

永久学习覆盖与遗忘招式的 PP Up 归属修正（2026-10-08）：

* 对照 battle_script_commands.c / evolution_scene.c / party_menu.c：
  普通升级、进化、技能机与教学覆盖在 SetMonMoveSlot 前调用
  RemoveMonPPBonus。place_pending_learn（升级/进化/满槽导师
  共用）、技能机 finish_move_choice 与回忆师替换现在清除目标
  槽加成，其他槽不变。脚本 setmonmove 仅调用 SetMonMoveSlot，
  写生也传回原 ppBonuses，两者保留原版差异，不统一清除。
* 新增 Mon::remove_move_slot 将剩余招式与 PP Up 一起前移，
  尾槽清零；手写删除确认、MoveDeleterForgetMove 脚本 special
  和两个旧教学辅助流程使用它。数据层自动遗忘最早招式的接口
  按 DeleteFirstMoveAndGiveMoveToMon 前移后将新招放到尾槽。
* 发现 place_level_move 将四槽 PP 全耗尽当作不学习新招的条件，
  原版 MonTryLearningNewMove / GiveMoveToMon 没有此限制，已移除。
* 新增应用回归覆盖两种删除入口 × 四槽的名字/PP/加成前移与
  script setmonmove 保留加成；扩展真实升级选择、回忆师和技能机
  替换回归，确认只清除旧招式槽及治疗后不继承旧加成。新增数据
  回归覆盖全耗尽时仍提出学习、自动遗忘路径前移及尾槽基础 PP。
* 验证：删除专项 1 passed；firered-app 全量 1850 passed /
  0 failed / 11 ignored；firered-data 340 passed / 0 failed；网页
  debug WASM 与 Linux 原生 dev 构建通过，本地 8081 HTTP 200，
  git diff --check 通过。日志为根目录 assets/ 下
  recreation-learn-pp-{targeted,data,full,web-build,linux-build}.log。
* 此项解决上条永久覆盖的加成残留，不代表全部 PP 显示/恢复、
  所有导师和进化正常游玩路径已逐帧对照；这些仍需扩大验收。
  完整剧情、战斗时序与替补、浏览器视觉/FPS/输入、所有 dotzuki
  平台验收仍未完成，未部署远端或提交其他在途修改。

整队治疗恢复 PP Up 加成修正（2026-10-08）：

* 对照 script_pokemon_util.c 的 HealPlayerParty 与 pokemon.c
  的 CalculatePPWithBonus：每个招式槽按自己的 PP Up 次数恢复
  base + floor(base * 20 * ups / 100)。heal_party 不再只恢复
  基础 PP，复用道具恢复已有的 max_pp_with_bonus，保留加成。
  检查到的整队治疗入口均调用此共享函数。
* 新增六成员 × 四招式槽回归，0/1/2/3 次加成分别恢复
  TACKLE 35、RECOVER 24、SKETCH 1、SPLASH 64，涵盖向下
  取整并确认加成和持有道具不变。扩展宝可梦中心护士真实脚本
  为 SCRATCH 三次加成恢复 56；劲敌原地治疗恢复 49；塔内
  单/双打平局返回大厅恢复 TACKLE 56；单/双打 Lost/Drew
  第 120 帧后分别恢复 SPLASH 48/56，前 119 帧仍保留旧 PP。
* 验证：槽位专项 1 passed；firered-app 全量 1849 passed /
  0 failed / 11 ignored；网页 debug WASM 和 Linux 原生 dev
  构建通过，本地 8081 HTTP 200，git diff --check 通过。
  日志为根目录 assets/ 下 recreation-heal-pp-{targeted,full,
  web-build,linux-build}.log。构建通过不代表完整平台交付验收。
* 上条治疗遗漏加成已修正。进一步检查 place_pending_learn
  发现覆盖招式未清除该槽 PP Up；原版战斗/进化学习调用
  RemoveMonPPBonus。学习覆盖及其他换招入口仍需核查修正。
  浏览器视觉/FPS/输入、正常游玩/ROM 逐帧、完整剧情与战斗
  全局时序、所有 dotzuki 平台门槛继续未完成。

单打败北写回与白屏恢复时机修正（2026-10-08）：

* 对照 overworld.c 的 CB2_WhiteOut / DoWhiteOut：前 119 帧
  尚未扣款、治疗或传送，第 120 帧统一执行。移除 Battle::finish
  依据 Lost/Drew 提前治疗主力的分支；全部结果按战斗状态写回，
  已有 origin 映射保留活动成员和替补的 HP/status/PP/道具。
  治疗由场景自己的白屏、劲敌回调或塔内脚本负责。
* 扩展原平局返回测试为单/双打 × Lost/Drew：构造倒下且烧伤、
  剩余 1 PP 的整队，逐帧检查白屏前 HP/status/PP 和金钱、地图
  不变，第 120 帧后才扣款、整队治疗/补 PP 并传送；结果码和
  不发训练家胜利标记继续验证。劲敌和塔内例外回归仍通过。
* 验证：恢复时机专项 1 passed；firered-app 全量 1848 passed /
  0 failed / 11 ignored；网页 debug WASM 构建通过，本地 8081
  HTTP 200，git diff --check 通过。日志为根目录 assets/ 下
  recreation-whiteout-writeback-{targeted,full,web-build}.log。
* 此项解决上条发现的提前治疗，不证明倒下动画或逐帧 ROM
  等价。另发现 heal_party 使用基础 PP，未读取 PP Up 加成，
  而 script_pokemon_util.c 的 HealPlayerParty 调用
  CalculatePPWithBonus；有加成的整队恢复仍需修正。浏览器
  接口本轮 apps/browsers 均为空，视觉/FPS/输入未验证。
  完整剧情、战斗替补/全局时序和全平台门槛仍未完成。

平局返回地图的特殊脚本与劲敌标记修正（2026-10-08）：

* 核对 CB2_EndTrainerBattle：早期劲敌失败/平局且不带
  RIVAL_BATTLE_HEAL_AFTER 时直接进入白屏，尚未执行
  SetBattledTrainerFlag。修正此前提前设置训练家标记的问题；
  战后治疗分支仍原地治疗、返回“玩家被击败”布尔值并设置标记。
* ScriptWait::Battle 现在把结果 2 和 3 均视为普通失败，终止原
  训练家脚本；单打塔内失败也明确保留脚本，与双打塔内一致。
  对照 trainer_tower.c 的返回回调与 trainer_tower.inc 的结果
  switch，平局由 WarpToLobbyLost 治疗、记录失败并返回大厅。
* 三项新增回归覆盖劲敌 Lost/Drew × HEAL_AFTER 两分支的
  标记/白屏/结果/治疗，单打和双打通过真实塔楼层触发脚本进入
  战斗后平局返回大厅、保持金钱且不计通关，以及 BPRE rev0
  游走兽平局停用、同步 HP/迁移且不捕获后进入白屏。
* 验证：塔内专项 1 passed；firered-app 全量 1848 passed /
  0 failed / 11 ignored；网页 debug WASM 构建通过，本地 8081
  HTTP 200，git diff --check 通过。日志为根目录 assets/ 下
  recreation-draw-special-{tower,full,web-build}.log。
* 上条所列塔内平局脚本和劲敌返回分支已补充上述受控回归，
  尚非正常游玩/ROM 逐帧证明。进一步发现单打 write_back_party
  提前治疗主力，而 CB2_WhiteOut 在 120 帧后 DoWhiteOut 才
  治疗整队；此恢复时机差异待修正。完整倒下/替补时序、剧情、
  浏览器视觉/FPS/输入及所有平台验收继续未完成。

双方队伍耗尽的平局结果修正（2026-10-08）：

* 对照 Cmd_checkteamslost、sEndTurnFuncsTable 与 IsPlayerDefeated：
  双方整队均无可战成员时，原版组合 WON/LOST 位得到 DREW=3；
  非联机场景使用失败台词，并按失败返回白屏恢复。新增 Drew
  结果，单打整队检查与回合结束归一、双打 faint_pass/回合结束
  接通结果 3，战斗结束写回 battle_outcome 和 VAR_RESULT。
* 单打与双打沿用失败台词和恢复路径，不发训练家胜利奖励。
  保留早期劲敌的失败分支。BPRE rev0 游走兽返回检查 WON 位，
  因此平局也停用游走兽；此分支按源码修正，尚未新增直接回归。
* 三项新增测试覆盖双方自爆导致整队耗尽的单打结果/失败台词、
  双打全队耗尽与失败台词，以及两种战斗返回地图的结果码、
  120 帧白屏后扣款/治疗、训练家胜利标记未设置。
* 验证：draw 专项 53 passed；firered-app 全量 1845 passed /
  0 failed / 11 ignored；网页 debug WASM 构建通过，本地 8081
  HTTP 200，git diff --check 通过。日志为根目录 assets/ 下
  recreation-draw-{targeted,full,web-build}.log。
* 本项取代此前 DRAW 缺口的基础结果码与本地失败收尾部分，
  不代表所有模式和倒下生命周期已验证。训练家之塔/早期劲敌
  平局的完整脚本路径、普通攻击/残余/灭亡之歌的全局时序、
  替补选择与回放仍待核验；完整剧情、逐帧与全平台门槛未完成。
  浏览器视觉、FPS 和输入验证仍未执行。

双打自爆全目标与使用者倒下规则修正（2026-10-08）：

* 发现双打把自爆类当作一般范围攻击，缺少湿气与使用者
  HP 置零。现按 BattleScript_EffectExplosion 独立处理：
  Cmd_tryexplosion 的四槽湿气扫描（PP 已扣），通过后置零
  使用者，按战斗者编号对另外三个存活目标逐一 strike，
  使用者虽然已 0 HP 仍允许完成该系列。FOES_AND_ALLY 不
  使用 TARGET_BOTH 的半伤害，基础防御减半仍读共享核心。
* 各目标倒下按 sweep 顺序显示，最后宣布使用者倒下并设置
  faint_announced，后续 faint_pass 同步队伍和 EXP、不重复
  宣布。目标的守住/幽灵/替身不保全使用者；贝壳之铃也不能
  复活已 0 HP 的使用者。睡眠等行动取消仍在 PP/自爆前处理。
* 四项新专项覆盖双方 × 左右槽 × 两招的三目标全威力范围、
  末次物理伤害/来源/PP/贝壳之铃，四槽任一湿气的全场阻断，
  守住+幽灵+替身混合场景、目标全倒下顺序及睡眠不扣 PP。
* 这些是规则回归，不证明 ROM 帧一致。原版 crit/damage/
  variance/accuracy 顺序、动作动画/瞬间血条、湿气文本前缀、
  全目标未命中的原版提示、双打替补选择/入场与 DRAW 仍需
  核验或补齐；完整剧情、逐帧、全平台门槛仍未完成。
* 验证：firered-app 全量 1842 passed / 0 failed / 11 ignored；
  网页 debug WASM 构建通过，8081 本地预览 HTTP 200，
  git diff --check 通过。浏览器接口仍无可用浏览器，视觉、
  FPS 和输入验证未执行。日志在根目录 assets/ 下
  recreation-double-explosion-{targeted,full,web-build}.log。

单打自爆使用者 HP 与倒下路径修正（2026-10-08）：

* 原版 tryexplosion / setatkhptozero 在湿气检查后、动画和各
  目标判定前将使用者 HP 置零。此前仅成功伤害分支执行自爆
  倒下，失败会存活且敌方自爆直接结束战斗，忽略训练家替补。
  现新增 ExplosionHpZero（瞬间显示 0，空步骤无额外 64 帧
  等待），成功通过湿气后独立处理；命中、未命中、幽灵免疫、
  守住仍倒下，湿气/行动取消保留 HP。半无敌的失败分支也移
  到该 HP 步骤后，不再跳过自爆；其原版 RNG 顺序尚待核验。
* 移除成功伤害内重复自爆倒下块和原版不存在的 “It blew
  itself up!”。目标/使用者的 Faint 在目标效果之后依次生成，
  用共享队伍结算处理 EXP、双方替补及胜负。自爆后取消本回合
  其余招式，避免提前规划的替补被同回合另一个动作攻击。
* 两项新增专项覆盖两招 × 双方方向的命中/幽灵/守住/32 种
  命中判定种子（含未命中）/双方湿气/睡眠、PP 和 HP 置零
  回放端点，另覆盖
  双方都有替补时目标存活/倒下的顺序及剩余行动取消。
* 单打守住/半无敌的动画流程、原版 accuracy 在伤害/随机数
  之后的顺序、HP 瞬降准确帧、替补选择和动画对象仍待修正；
  同时全队耗尽的 DRAW 尚未实现，双打自爆全目标/自我倒下
  流程仍待核验。不能据此认定完整自爆或完整游戏复刻已完成。
* 验证：firered-app 全量 1838 passed / 0 failed / 11 ignored，
  两项新专项通过；网页 debug WASM 构建通过，8081 本地
  预览 HTTP 200，git diff --check 通过。旧自爆回归删除虚构
  台词要求，改查 HP 置零先于攻击且明确使用者倒下，伤害断言
  保留。日志在根目录 assets/recreation-explosion-faint-{new,full,web-build}.log。

自爆类原始防御减半修正（2026-10-08）：

* 原版 CalculateBaseDamage 在能力等级前对 EFFECT_EXPLOSION
  的原始 Defense 执行 /=2。原先共享核心遗漏该修正；现在
  SELF_DESTRUCT / EXPLOSION 都先减半防御，再算等级和基础
  公式，避免用最终伤害翻倍误改取整与尾部 +2。
* 极低防御及负等级可能令分母为 0。核对 agbcc 的 ARM
  __divsi3 / __div0：除零处理返回 0，物理公式随后最低 1
  再 +2，得到 3；共享核心用 checked_div(...).unwrap_or(0)
  保留该路径，避免 Rust 除零崩溃。编译器源码证据保存在
  根目录 assets/recreation-explosion-agbcc-division.txt，包含
  固定提交的来源 URL。
* 新专项覆盖两招的奇数防御 51→25（26 基础伤害）、正一级
  25→37（18，区别于先等级再减半）、防御 1 / 防御 3 且
  负六级的零分母（3）。此项只验证伤害核心，自爆使用者的
  倒下时机、未命中/免疫也倒下、双打全目标结算/替换及完整
  动作回放仍需独立核验，不能认定自爆招式已完整复刻。
* 验证：firered-app 全量 1836 passed / 0 failed / 11 ignored，
  firered-data 全量 339 passed / 0 failed；网页 debug WASM
  构建通过，8081 本地预览 HTTP 200，git diff --check 通过。
  日志在根目录 assets/recreation-explosion-defense-{targeted,full,web-build}.log。

灼伤与毅力基础伤害修正（2026-10-08）：

* 核对原版 CalculateBaseDamage：毅力在能力等级前把原始
  Attack 乘 150/100；灼伤在物理公式除以 50 后减半，排除
  毅力，之后才执行最低 1 与尾部 +2。此前直接减半攻击值，
  毅力又在能力等级后乘 1.5，既改变取整又错误减弱灼伤毅力。
  现共享基础核心按上述顺序执行，特殊攻击不应用这些修正。
* 新数值专项覆盖 Attack=17 的正常 104 / 灼伤 53；负三级
  毅力原始攻击 17→25→阶段 10，基础伤害 62，五类异常状态
  一致（含灼伤）；专爱头带 17→25、毅力 25→37、阶段 14
  得 86；特殊攻击保持 32。普通伤害与基础拆分返回一致，
  能力等级/尾部 +2 的取整差异都有明确断言。
* 此项未验证全部原版基础公式：暴击忽略能力等级、屏障、
  双打分摊、天气、其他特性与道具的完整顺序仍待继续核验，
  完整通关及 ROM 逐帧一致性仍未完成。
* 验证：firered-app 全量 1836 passed / 0 failed / 11 ignored，
  firered-data 全量 338 passed / 0 failed；网页 debug WASM
  构建通过，8081 本地预览 HTTP 200，git diff --check 通过。
  证据日志在根目录 assets/recreation-burn-guts-{targeted,full,web-build}.log。

低血量特性基础威力修正（2026-10-08）：

* 原版 CalculateBaseDamage 在基础公式前将茂盛/猛火/激流/
  虫之预感对应招式威力乘 150/100（HP <= maxHP/3）。此前
  calc_damage_ctx 在伤害尾部乘 1.5，会连同 +2 及属性取整
  一起放大。现移到 calc_base_damage_with_power 的威力阶段，
  calc_damage_ctx 不再重复加成，普通与 16 位动态威力共用。
  future_attack_damage 移除独立威力乘法，统一读取基础核心；
  正常预知未来/破灭之愿的超能/钢属性本身不会触发这些特性。
* 新增四种特性的准确数值专项：maxHP=10 的 HP=4/3 阈值，
  威力 35→52、基础伤害 6→8（不等于最终伤害乘 1.5），
  STAB 后 12、动态威力 300→450 得 56、非对应属性不增强。
  既有茂盛测试由错误的伤害倍率近似改为固定数值 21/28。
* 本项只纠正低血量特性的位置；运动、暴击、天气、道具等
  完整基础公式顺序与 ROM 逐帧、完整剧情通关仍待验证。
* 验证：firered-app 全量 1836 passed / 0 failed / 11 ignored，
  firered-data 全量 337 passed / 0 failed；网页 debug WASM
  构建通过，8081 本地预览 HTTP 200，git diff --check 通过。
  证据日志位于根目录 assets/recreation-pinch-power-{full,web-build}.log。

属性伤害取整与极端倍率反馈修正（2026-10-08）：

* 核对原版 Cmd_typecalc / ModulateDmgByType：先 STAB，再按
  gTypeEffectiveness 表顺序逐项乘除，每个非免疫项最低 1 HP。
  原先把汇总 ×10 倍率直接用于伤害，双重抵抗截成 2/10，
  同时先算属性再 STAB，均会改变实际伤害。现在保留汇总值
  用于免疫/AI/展示分类，伤害独立按原表逐项取整并跳过重复类型。
* 修正单打结果文字、有效性音效和受击色调的分类：所有 >10
  为克制、0<倍率<10 为抵抗，包含 40 和截断摘要 2；连续命中
  的最终结果文字也使用该分类。双打原有分类已覆盖这两种倍率。
* 新增数据专项验证四分之一、最低 1、重复类型、属性槽交换
  不改变表顺序，以及固定基础伤害 7 的 STAB→半减/双重抵抗/
  四倍结果。反馈专项覆盖双方方向的 0/2/5/10/20/40 音效和
  结果文字，连续命中顺序专项扩展至四倍与双重抵抗。
* 此项未证明完整伤害公式正确；猛火/茂盛等仍放在伤害尾部，
  原版在基础计算中改威力，通用暴击、道具、天气及完整顺序
  仍需继续核验；原版逐帧和完整剧情通关仍待完成。
* 验证：firered-app 全量 1836 passed / 0 failed / 11 ignored，
  firered-data 全量 336 passed / 0 failed；网页 debug WASM
  构建通过，8081 本地预览 HTTP 200，git diff --check 通过。
  日志位于根目录 assets/recreation-typecalc-{full,web-build}.log；
  数值及反馈专项日志分别为 recreation-typecalc-targeted.log、
  recreation-typecalc-app-targeted.log。

单打连续命中有效性文字顺序修正（2026-10-08）：

* 核对原版 BattleScript_MultiHitPrintStrings：resultmessage 在
  循环结束后一次显示，再打印命中次数，最后才 tryfaintmon。
  此前 MultiAttack 共用单击回放，每击重复显示有效性结果。
  现改为逐击只处理动画/血条，系列规划结束后插入一次有效性
  文字，位于末击之后、次数之前；普通单击以及初次未命中/
  无效果的提示继续由原有结果流程处理。
* 新增双方方向 × 三类有效性 × 正常结束/目标倒下专项，
  验证各击没有有效性结果页、最终文字仅一次、结果→次数→
  倒下的步骤顺序和次数回放。仍需核验逐击暴击提示、全部
  moveend/道具/接触状态消息顺序及原版等待时间与像素帧。
* 验证：firered-app 全量 1835 passed / 0 failed / 11 ignored，
  网页 debug WASM 构建通过，8081 本地预览 HTTP 200，
  git diff --check 通过。证据日志位于根目录 assets/ 下
  recreation-single-multihit-results-{targeted,full,web-build}.log。
  完整剧情通关、ROM 逐帧一致性和浏览器人工验证仍待完成。

单打连续命中回放血条与受击侧修正（2026-10-08）：

* 原版 BattleScript_MultiHitLoop 每击依次 waitanimation、
  hitanimation BS_TARGET、healthbarupdate BS_TARGET；无动画脚本
  也必须进入同一击的血条阶段。检查发现此前无脚本路径没有
  释放 hp_show，且 strike_show_side / pending_hit / hit_anim 的
  目标侧写反，使攻击者代替目标抖动。现已修正目标侧，抽出
  release_strike_hp，使动画结束和无脚本转入 Bar 共用逐击端点。
* 新增 update 逐帧回放专项，覆盖双方攻击方向 × 有/无脚本，
  验证两击分别滚到 170/140 HP、接触伤害显示分别到 190/180，
  抖动只施加于受击侧，且每击完成后无遗留待处理 HP 端点。
  这证明端口回放状态，不等于 ROM 动画时长或逐帧像素一致；
  双方同时掉血仍只有一个滚动槽，另一侧跳到本击端点。
* 验证：firered-app 全量 1834 passed / 0 failed / 11 ignored；
  网页 debug WASM 构建通过，8081 本地预览 HTTP 200，
  git diff --check 通过。日志位于根目录 assets/ 下
  recreation-single-multihit-replay-{targeted,full,web-build}.log。
  本轮重新检查浏览器接口仍无可用浏览器，未进行人工视觉、
  FPS 和输入验证；完整剧情通关及 ROM 逐帧对照继续待完成。

单打连续命中逐击规划与 HP 端点修正（2026-10-08）：

* 删除连续招式仅返回一次且除以次数的缩小伤害。单打现在
  使用 series → strike_once，为每击独立计算全威力伤害、处理
  替身/本体、更新末次实际伤害和接触能力，PP/行动取消只跑一次。
  普通 2–5 次按原版两阶段 Random()&3 取数，二连固定两次；
  三连踢逐击判命中、10/20/30 威力，后续未命中停止且不追加
  普通未命中动画步骤。倒下/挺住/粗糙皮肤等也终止系列。
* 新增 MultiAttack 步骤携带每击双方 HP 前后值及 first 标记。
  第一击打印招式，后续击不重复使用招式文字；脚本动画完成
  的血条处理读取这一击的端点，保留中间显示值，避免第一击
  直接滚到整次连击最终 HP。打破替身的本击端点保持本体不变，
  下一击才伤本体。命中次数文字放到倒下/EXP 之前。
* 双针结束只判一次中毒，包含无附加效果的最终 RNG；遵守
  替身、神秘守护、鳞粉、免疫、钢系毒免疫，并接入同步反射。
* 五项新双向专项覆盖四类招式各 16 种分散种子的逐击数值、
  2–5 次全部次数、末次反击记录、PP/下一 RNG、HP 端点与
  不重复使用文字；三连踢各 32 种种子的 0/1/2/3 击，替身后
  反击、倒下/挺住/粗糙皮肤中止，以及双针七类状态场景。
* 数值/RNG 隔离测试以战斗盔甲排除通用暴击；帧测试仍未完成。
  出场替换与动画对象、全部非脚本动画/残留血条、异常服从
  改选连续招式、完整 moveend/道具/暴击顺序、正常玩法和 ROM
  逐帧仍待核验；当前不能宣称完整连续命中或游戏复刻已完成。
* 验证：firered-app 全量 1833 passed / 0 failed / 11 ignored，
  包含五项新专项、既有连续招式与双针回归；网页 debug WASM
  构建通过，本地 8081 预览 HTTP 200。下一回合菜单清理逐击
  中间 HP 和待处理端点也纳入专项断言。当前无可用浏览器，
  标题、FPS、输入及动画视觉检查尚未执行。日志保留于根目录
  assets/recreation-single-multihit-full.log 与
  assets/recreation-single-multihit-web-build.log（不进入版本库）。

双打连续命中逐击结算修正（2026-10-08）：

* 核验发现双打普通连续命中原本仅结算一击，双针第二击直接
  扣 HP，单打则只结算被次数除小的一次伤害。当前先接通双打
  series → strike_once：每击独立计算伤害、处理替身/本体、
  覆盖最后实际伤害和来源，执行接触能力并检查是否继续。
* 普通 2–5 次招式按 Cmd_setmultihitcounter 的两阶段 Random()&3
  取次数（2/3 各 3/8，4/5 各 1/8），只判一次命中；二连踢
  和双针固定两次，不额外掷次数。三连踢逐次判命中并使用
  10/20/30 威力，后续未命中结束系列且显示实际命中次数。
* 目标倒下/挺住、攻击者倒下或新陷入睡眠停止后续命中。替身
  破裂的本击不溢出，但下一击可伤本体；反击只读取末次本体
  实际损失。粗糙皮肤击倒攻击者时不显示后续命中次数。
* 原版 MultiHitEnd / TripleKickEnd 均在系列结束调用一次
  seteffectwithchance，包括无附加效果的 RNG 消耗。双针因此
  结束后只判一次中毒，删除原先每击一次的假实现与误导注释。
  其末次效果遵守替身、神秘守护、鳞粉、免疫和钢系毒免疫。
* 五项新专项覆盖双方四类招式各 16 种分散种子的逐击伤害、
  最后一击记录、2–5 次全部次数和下一 RNG，三连踢各 32 种
  种子的 0/1/2/3 次命中与逐次威力，替身后反击、挺住/倒下/
  粗糙皮肤中止，以及双针五类阻挡中毒场景。
* 数值/RNG 对照使用战斗盔甲排除通用暴击问题：既有通用路径
  的暴击/伤害波动顺序、气势头带与道具掷值、单打全部逐击、
  连击消息/能力/道具的完整 moveend 顺序、正常玩法和 ROM
  逐帧仍需完成；不能由当前规则回归认定连续命中已完全复刻。

双打连续命中最新证据：app **1828 passed / 0 failed / 11 ignored**；
专项 **57 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-double-multihit-{full,targeted,new,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

双打固定伤害统一 typecalc 顺序修正（2026-10-08）：

* 固定值、等级伤害和愤怒门牙现在与反击/蛮干共用命中后的
  typecalc gate，不再提前返回跳过准确率 RNG。精神波保留其
  特殊路径：在命中后掷数值，再报告类型/能力结果。
* 所有固定伤害的神奇守护检查使用识破处理后的类型：不会
  把原本幽灵免疫的音爆/门牙误当成可穿过神奇守护；地球上投
  对幽灵/一般解除免疫后有效才放行。识破不改变黑夜魔影对
  一般系的免疫，也不改变龙之怒的属性关系。
* 两项新专项在双方覆盖五种招式的免疫/神奇守护、各 8 种
  种子的命中/未命中消息与下一 RNG，以及识破、固定数值、
  墙壁/帮助/聚气和属性提示。修正前两项均失败，日志为 ignored
  `assets/recreation-double-fixed-typecalc-before.log`。
* 测试边界同时更正：原版 -6 命中比率为 33/100，90% 基础
  准确率取整为 29%，并非精确 3/9 得到的 30%。单打上轮
  两招的测试预期也改为 29；伤害实现本来就使用正确的比例表。
* 连续命中末次伤害、非普通伤害来源、半无敌、正常玩法及
  ROM 逐帧仍待核验，当前规则/构建不能证明完整复刻完成。

双打固定伤害 typecalc 最新证据：app **1823 passed / 0 failed / 11 ignored**；
专项 **52 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-double-fixed-typecalc-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器工具 inventory 为 apps/browsers
空列表，未验收画面/FPS/输入；ROM 逐帧验收亦未完成。

单打固定伤害神奇守护/识破时机修正（2026-10-08）：

* 重新核对后确认普通固定伤害本来就使用去除幽灵免疫的识破
  防御方副本；上一条记录把问题泛称为属性检查未处理识破并不
  精确。真正遗漏是更早的神奇守护 gate 使用原始类型并先于命中。
* 龙之怒/音爆、等级伤害、愤怒门牙现在跳过提前 gate，在命中
  后用识破处理后的防御方检查神奇守护。普通属性免疫保留独立
  结果，不显示神奇守护消息；能力消息改为原版 avoided damage。
* 两项新专项双向覆盖识破后的音爆/门牙/地球上投/蛮干固定
  数值、幽灵/一般双属性与神奇守护（地球上投有效才放行），
  以及五种招式各 16 种种子的命中/未命中能力消息和下一 RNG。
  用不同速度排除同速随机判定，对手睡眠排除另一动作的随机消耗。
* 修正前两项失败日志位于 ignored
  `assets/recreation-single-fixed-typecalc-before.log`；规则回归
  不能代替 ROM 正常玩法和逐帧证据。双打其他固定伤害的提前
  类型/能力 gate、连续命中末次伤害与非普通来源仍需继续核验。

单打固定伤害 typecalc 最新证据：app **1821 passed / 0 failed / 11 ignored**；
专项 **18 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-single-fixed-typecalc-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

双打蛮干 typecalc 时机与识破修正（2026-10-08）：

* 原版 Endeavor script 在 setdamagetohealthdifference 后先执行
  accuracycheck，再执行 typecalc，最后恢复 HP 差额并 adjustsetdamage。
  双打现在按此顺序在命中后检查幽灵免疫/神奇守护；不再提前
  返回而遗漏命中 RNG 或在未命中时错误显示免疫/能力消息。
* 识破后的神奇守护检查使用已解除幽灵免疫的类型：一般招式
  对单幽灵变为中性，仍由神奇守护挡下；没有神奇守护则造成
  原本固定 HP 差额。无需更改已正确的差额无效提前失败路径。
* 两项新增双方专项覆盖 7 种类型/能力/识破场景各 16 种种子，
  验证 20/101 HP 成功后固定余 20、命中/未命中消息、压迫 PP、
  墙壁/帮助/聚气不介入及下一 RNG；另验证相等/较高使用者 HP
  的失败先于守住、免疫和神奇守护，按原版仍支付压迫 PP。
  修正前失败证据保存在 ignored `assets/recreation-double-endeavor-typecalc-before.log`。
* 单打固定伤害家族仍有未处理识破的属性检查，需继续修正；
  其他固定伤害的能力/命中时机、半无敌、正常玩法与 ROM 逐帧
  验收仍未完成，本次规则回归不作为完整复刻完成证明。

双打蛮干 typecalc 最新证据：app **1819 passed / 0 failed / 11 ignored**；
专项 **50 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-double-endeavor-typecalc-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

双打反射招式 typecalc2 顺序修正（2026-10-08）：

* 反击和镜面反射保留固定双倍数值，但不再显示属性拔群/不佳。
  原版 `Cmd_typecalc2` 用局部 flags 检查神奇守护，不把这些倍率
  flags 写入 resultmessage；它与普通 typecalc 的效果提示不同。
* 双打反射路径现在先判命中，再判属性免疫/神奇守护；未命中
  不显示免疫或能力消息，仍消耗原版 accuracycheck 的一次 RNG。
  不再由提前 return 跳过该掷值。
* 识破去除反击的幽灵免疫后，使用去除该免疫的类型重新判神奇守护。
  单幽灵解除免疫后仍为中性，不能穿过神奇守护；幽灵/一般解除
  幽灵免疫后对一般有效，才可以命中。此规则在双方均有用例。
* 三项新增专项先执行真实定值攻击建立伤害记录，再反射；覆盖
  双方两招的拔群/抵抗仍固定 80 HP、墙壁/帮助/聚气不介入且
  没有效果/暴击提示，及免疫/神奇守护的各 32 种种子命中/未命中
  消息和下一 RNG 值，另覆盖识破与神奇守护的双属性交互。
* 单/双打非普通伤害来源、连续命中末次伤害、半无敌、全部原版
  文本/动画/RNG 和正常玩法/逐帧仍待核验；双打蛮干等独立
  固定伤害的 typecalc 时机仍需继续检查。

双打反射 typecalc2 最新证据：app **1817 passed / 0 failed / 11 ignored**；
专项 **48 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-double-reflections-typecalc-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

单打反击/镜面反射通用结算修正（2026-10-08）：

* 删除两条独立直接扣 HP、独立倒下/替补以及重复零伤害 Attack
  的旧分支。两招从当前回合对应伤害记录取双倍，命中后进入通用
  替身/本体 HP、气势头带、伤害记录和倒下结算，动画步骤携带真实
  反射伤害。撤掉原版没有的 mirror reflected / counter struck back 文本。
* 按原版 Counter/MirrorCoat script 的 calculator → accuracycheck →
  typecalc2 → adjustsetdamage 顺序补上幽灵/恶免疫和神奇守护，
  识破解除反击的幽灵免疫；属性只控制免疫/神奇守护，不缩放双倍
  数值、不产生效果拔群/不佳文字，墙壁、暴击和伤害波动不介入。
* 无同类伤害时先失败，不掷命中也不动画；按 calculator 的
  ppNotAffectedByPressure 标记只扣 1 PP，成功路径仍支付压迫加价。
* 五项新增专项双向覆盖两招的固定伤害与属性/神奇守护、墙壁、
  PP、识破、打破替身不溢出、失败的文字/RNG/动画，以及各 32
  种种子的命中/未命中 RNG、气势头带保命/倒下和持有物保留。
  两项旧测试改为观察实际伤害步骤，移除对非原版自造文字的依赖。
* 连续命中末次伤害、非普通伤害来源和来源同侧判定、半无敌、
  神奇守护/免疫的全部消息与调整 RNG、正常玩法与 ROM 逐帧仍
  待核验；双打的反射属性提示也需继续对照 typecalc2，未宣称完成。

通用反射结算最新证据：app **1814 passed / 0 failed / 11 ignored**；
专项 **16 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-single-reflections-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

单打反击/镜面反射伤害记录修正（2026-10-08）：

* 普通命中路径不再累加公式伤害；替身吸收的伤害不入桶，本体记录
  使用挺住/气势头带调整后的实际 HP 损失，按物理/特殊类别覆盖。
  依据 `Cmd_datahpupdate` 的 `gHpDealt` 截断和 ProtectStruct 赋值。
* 新回合统一清空四个伤害记录，防止上一回合命中被再次反射。
  原版 `TurnValuesCleanUp(FALSE)` 清空整个 ProtectStruct。
  `SwitchInClearSetData` 不清空该结构，因此普通换人和接棒均保留
  当前回合记录；未添加偏离原版的换入清零规则。
* 四项新增测试覆盖双方实际命中后反击双倍、新回合无命中不反击、
  打破 1 HP 替身不伤本体且不触发反击、挺住后实际 19 HP 特殊
  伤害，以及双方普通换人/接棒的回合记录保留。
* 此修正只覆盖普通伤害路径的记录生命周期。反击/镜面反射独立
  直接扣 HP 分支仍需改为原版通用结算，核验免疫、替身、濒死调整、
  PP/失败顺序和动画；连续命中按末次伤害、非普通伤害来源等仍需
  对照。规则测试不能代替正常剧情或 ROM 逐帧验收。

伤害记录最新证据：app **1809 passed / 0 failed / 11 ignored**；专项
**11 passed / 0 failed**，Web debug / wasm-bindgen 构建及
`git diff --check` 通过。日志位于根目录 ignored
`assets/recreation-single-counter-buckets-{full,targeted,web-build}.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧未验收。

单打蛮干固定差额与失败顺序修正（2026-10-08）：

* 蛮干现在扣 PP 后先检查双方本体 HP 差额，目标不高于使用者即
  显示原版失败，不掷命中也不先提示神奇守护。依据 Endeavor script
  的 setdamagetohealthdifference 在 accuracycheck / typecalc 前。
* 成功路径继续使用目标 HP - 使用者 HP，但排除原先会介入的暴击
  和墙壁减半；补上幽灵免疫。神奇守护在命中后阻挡，采用原版
  avoided damage 文本。蛮干仍走 adjustsetdamage，未照搬门牙例外。
* 两项专项双向验证 20/101 HP 固定扣至 20、墙壁/聚气不影响、
  幽灵/神奇守护零伤害、下一 RNG 值不含暴击/波动，及相等/较低
  目标 HP 失败、PP 消费、没有命中/能力提示 RNG。测试为回合规划
  规则证据，未认定正常剧情或 ROM 逐帧通过。
* 守住/失败提示优先级、全部替身与伤害桶细节、反击等剩余单打
  路径、特殊招式 PP 归属、伤害调整时机及动画/音效仍须核验。

单打蛮干最新证据：app **1805 passed / 0 failed / 11 ignored**；两项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-single-endeavor-full.log`、
`assets/recreation-single-endeavor-targeted.log`、`assets/recreation-single-endeavor-web-build.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

单打精神波免疫、墙壁与威力采样顺序修正（2026-10-08）：

* 单打精神波不再在命中检查前由神奇守护提前返回，命中后进行
  原版拒绝采样；自然免疫及神奇守护阻挡伤害但仍消耗威力随机数，
  未命中则不采样。其数值分支原先硬编码类型效果 10，补上恶免疫。
* 精神波跳过普通墙壁减半，保留等级*(50+bucket*10)/100 的整数
  固定值及不掷暴击/普通伤害波动；神奇守护提示采用原版 avoided /
  damage with WONDER GUARD 文本与防御者前缀，不沿用旧自创解释。
* 专项在双方正常回合规划中，各跑正常/恶免疫/神奇守护三种目标
  与 32 个 seed，共 192 个回合，核对 7 级精确伤害、墙壁、命中/
  未命中、拒绝重抽、下一随机值及能力提示。测试同时计入现有
  野生 AI 一槽评分和选择的 RNG，未把规则夹具当作正常剧情证据。
* 原版依据为 Psywave script 的 accuracycheck → typecalc →
  psywavedamageeffect → adjustsetdamage，以及威力命令拒绝 11..15
  后的等级整数计算。其他固定伤害路径保持自己的免疫处理。
* 伤害调整/气势头巾在免疫时的随机数分支、全部消息和动画时机、
  极低等级取整、蛮干/反击单打特殊路径、音效与 ROM 正常玩法和
  逐帧验收仍需完成；专项没有证明整个单打已完成。

单打精神波最新证据：app **1803 passed / 0 failed / 11 ignored**；
192 回合专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-single-psywave-full.log`、
`assets/recreation-single-psywave-targeted.log`、`assets/recreation-single-psywave-web-build.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

单打音爆/龙之怒/等级伤害的免疫与墙壁修正（2026-10-08）：

* 单打 FixedDamage / LevelDamage 原先固定返回属性效果 10，导致
  音爆、地球上投穿过幽灵，黑夜魔影穿过普通系；现在保留属性
  无效时零伤害，其他克制/抵抗仍保持固定 20/40/使用者等级。
* 这两类效果跳过普通墙壁减半，与已修正的愤怒门牙保持各自固定值；
  原版 Dragon Rage / LevelDamage scripts 先 typecalc，再清除克制/
  抵抗标志，然后设置数值并 adjustsetdamage，未走普通伤害公式。
  其忍耐/气势头巾入口继续保留。
* 两项新增专项双向覆盖四招受到 Reflect/Light Screen、聚气和
  克制/抵抗类型时的精确 HP，以及三种自然类型免疫的零 HP 损失
  和零效果攻击记录。旧 fixed_damage_family 的 Night Shade 等级
  数值夹具从免疫的 Snorlax 改为 Mew，保留 42 点断言，免疫另测。
* 精神波的神奇守护/自然免疫与 RNG 顺序、蛮干及反击的单打路径、
  特殊伤害桶与调整时机、实际消息/音效/动画及 ROM 正常玩法/逐帧
  验收仍需完成；固定数值规则测试不能证明整个战斗流程已复刻。

单打固定伤害最新证据：app **1802 passed / 0 failed / 11 ignored**；
两项新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-single-fixed-full.log`、
`assets/recreation-single-fixed-targeted.log`、`assets/recreation-single-fixed-web-build.log`。
本地 8081 已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

单打愤怒门牙墙壁、免疫与伤害调整例外（2026-10-08）：

* 单打双方愤怒门牙跳过忍耐/气势头巾的救活与随机数处理，跟随原版
  effect script 不调用 adjustsetdamage 的路径；1 HP 的最低一伤害
  可击倒。其他固定伤害的调整入口未被这条专属规则改写。
* 愤怒门牙不再被 Reflect/Light Screen 的普通伤害减半处理影响；
  101 HP 扣 50 至 51，墙壁不能再将这次固定值降成 25。其固定值
  分支原先把属性效果硬编码为 10，补上幽灵类型无效，免疫时零伤害。
* 两项专项双向覆盖真实回合中先使用忍耐/持有气势头巾仍被击倒、
  有无头巾下一随机值一致，以及墙壁/幽灵免疫的 HP。依据原版
  Super Fang script 的 typecalc / damagetohalftargethp 和直接动画入口。
* 首次完整回归只有旧 fixed_damage_family 失败，它预期对 Gengar
  的门牙造成半血伤害；这与普通系对幽灵免疫冲突。数值测试改用
  Mew 并保留 400 点断言，新增专项继续独立检查幽灵零伤害。首次
  失败日志保留，修正后的完整回归另存日志。
* 此轮检查还确认单打精神波有同类剩余问题：神奇守护提前返回，
  数值分支把效果记为 10，普通墙壁也仍介入。精神波及其他固定伤害
  的免疫/RNG/调整入口需继续按各自脚本修正，未由门牙专项认定完成。
* 愤怒门牙的神奇守护命中/消息时机、识破免疫例外、反伤/伤害桶、
  动画/音效与原版正常玩法/逐帧仍待核验。

单打门牙最新证据：app **1800 passed / 0 failed / 11 ignored**；两项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
最终根目录 ignored 日志为 `assets/recreation-single-fang-full-final.log`、
`assets/recreation-single-fang-targeted.log`、`assets/recreation-single-fang-web-build.log`。
首次失败日志另保留为 `assets/recreation-single-fang-full.log`。本地 8081
已刷新，HTTP 200；浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打精神波免疫 RNG 与愤怒门牙伤害调整例外（2026-10-08）：

* 精神波对神奇守护及类型无效不再提前返回，先命中检查，成功则
  进行原版拒绝采样，再报告免疫；未命中只消耗命中随机数、不采样
  威力。依据 Psywave effect script：accuracycheck → typecalc →
  psywavedamageeffect；typecalc 标记失败但不跳过威力命令。
* 愤怒门牙不调用 adjustsetdamage，独立跳过忍耐与气势头巾救活/
  随机数处理；目标 1 HP 时最低一伤害可击倒。Dragon Rage 等固定
  数值脚本仍调用 adjustsetdamage，并继续受忍耐保护，未通用禁用。
* 三项专项覆盖精神波对恶属性/神奇守护各 16 个 seed 的采样后 RNG、
  64 个 seed 的命中/未命中与免疫消息顺序，愤怒门牙 1 HP 忍耐/
  气势头巾不救活且不额外耗 RNG，以及 Dragon Rage 的忍耐对照。
* 本轮没有完成所有伤害调整的 RNG 顺序：其他招式气势头巾在未
  击倒时的采样及原版分支位置、其他免疫消息/特性记录、蛮干消息
  时机、单打对应例外、动画/音效和 ROM 逐帧仍需核验。

特殊伤害例外最新证据：app **1798 passed / 0 failed / 11 ignored**；
三项新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-special-exception-full.log`、
`assets/recreation-special-exception-targeted-final.log`、
`assets/recreation-special-exception-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打精神波、愤怒门牙与蛮干数值修正（2026-10-08）：

* 三种特殊伤害原先落入普通威力公式；现在愤怒门牙使用目标当前
  本体 HP/2、最低 1；蛮干使用目标 HP - 使用者 HP，目标不高于
  使用者时失败。替身仍吞下整次攻击，不按替身 HP 计算差额/一半。
* 精神波命中后从 Random()%16 拒绝 11..15，计算
  level*(50+bucket*10)/100；禁用普通伤害波动/暴击和墙壁/帮助等
  修正。沿用共享固定伤害的类型、神奇守护和替身/倒下结算。
* 固定数值类普通路径不再额外显示克制/抵抗消息，遵循这些脚本
  清除 SUPER_EFFECTIVE / NOT_VERY_EFFECTIVE 标志的行为；反击仍
  保留其 typecalc2 路径，未以通用规则清除所有招式的类型消息。
* 原版依据为 damagetohalftargethp、setdamagetohealthdifference、
  psywavedamageeffect 及三种 effect scripts。两项专项覆盖奇数 HP、
  1 HP、蛮干正/零/负差额、PP/替身，以及精神波 32 个 seed 的
  拒绝采样、7 级整数取整和下一次 RNG 值，确认未额外掷波动/暴击。
* 本条记录时精神波免疫采样顺序及愤怒门牙不调用 adjustsetdamage
  的例外未完成，已由上条修正；蛮干失败与守住消息先后、单打规则、全部
  动画/音效与 ROM 逐帧/正常玩法验收仍待完成。

特殊伤害最新证据：app **1795 passed / 0 failed / 11 ignored**；两项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-special-damage-full.log`、
`assets/recreation-special-damage-targeted.log`、
`assets/recreation-special-damage-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打反击最后伤害来源与目标修正（2026-10-08）：

* 双打物理/特殊伤害桶从整回合相加改为最后一次该类本体 HP 缺额，
  分别保存来源 battler。替身命中不覆盖；忍耐/气势头巾和 HP 上限
  调整后记实际 HP 损失。回合开始及换入新 battler 清除来源。
* Counter / Mirror Coat 按本类来源选目标，忽略菜单任意目标；来源
  必须是对方且仍存活，之后才检查看我嘛重定向。队友或已倒下来源
  失败，不随意改打另一个敌方。失败消息改为原版 `But it failed!`。
* PP 在本轮中按实际反击目标的压迫感消费；无合法反击时只扣基础
  一点，遵循 counterdamagecalculator / mirrorcoatdamagecalculator 的
  `ppNotAffectedByPressure` 失败例外。原版依据为这两条命令及
  `Cmd_datahpupdate` 的 physicalDmg / specialDmg 赋值与来源记录。
* 三项专项覆盖双方类别受到两位敌方连续攻击后的最后伤害/来源、
  菜单目标覆盖、看我嘛重定向到压迫感目标，以及队友/倒下来源的
  失败与 PP。既有固定反击夹具补上明确来源，与新生命周期一致。
* 混乱自伤、反伤、延迟攻击等非普通 strike 来源、原版控制器/消息
  顺序、单打伤害桶、RNG 和完整逐帧仍需核验。本轮规则回归不代表
  全部反击或正常剧情已验收。

反击来源最新证据：app **1793 passed / 0 failed / 11 ignored**；三项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-counter-source-full.log`、
`assets/recreation-counter-source-targeted.log`、
`assets/recreation-counter-source-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打固定伤害与反击共享结算修正（2026-10-08）：

* 双打 Sonic Boom / Dragon Rage / Seismic Toss / Night Shade 原先按基础
  威力走普通伤害公式；现在分别使用 20/40/使用者等级的固定值。
  不受暴击、伤害随机变动、墙壁、帮助、本系/类型倍率、天气增幅，
  仍先检查命中、类型免疫和神奇守护，再进入替身/本体及倒下处理。
* Counter / Mirror Coat 原先绕过普通 strike 直接扣目标 HP，现在使用
  共享固定值结算，恢复类型免疫、神奇守护、替身、忍耐/气势头巾及
  伤害桶等共用处理。两种反击不受守住阻挡：原版招式 flags 都没有
  `FLAG_PROTECT_AFFECTED`。首次测试假设守住阻挡，被源码否定后修正
  预期，没有添加违背原版的通用守住限制。
* 两项专项覆盖四种固定伤害在聚气/墙壁/帮助下的精确数值，
  反击遇幽灵、镜面反射遇恶、双方反击遇替身/守住/神奇守护和 PP。
  非克制镜面反射被神奇守护阻挡，克制普通系的反击继续固定 60 点。
* 原版依据为相应 effect scripts 的 setword / dmgtolevel / typecalc(2)
  和直接进入 attackanimation；两种反击 flags 依据 battle_moves.h。
* 此条记录时未修正反击来源/目标/看我嘛及失败压迫感，已由上条补上
  普通 strike 路径；Psywave、Endeavor、Super Fang、
  Bide 等固定/特殊伤害尚需核验。基础伤害与消息/RNG 顺序、音效动画、
  ROM 正常玩法与逐帧验收均未由本轮规则测试证明完成。

双打固定伤害最新证据：app **1790 passed / 0 failed / 11 ignored**；
两项专项、Web debug / wasm-bindgen 构建与 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-double-fixed-full.log`、
`assets/recreation-double-fixed-targeted-final.log`、
`assets/recreation-double-fixed-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打神奇守护伤害阻挡修正（2026-10-08）：

* 双打普通 strike 原先未检查神奇守护，非克制攻击会伤害持有者。
  现在按每个目标的实际属性和动态招式属性判断，中性/抵抗阻挡，
  克制继续结算；类型本来无效保留其独立消息。状态招式不受此检查。
  依据原版 typecalc / typecalc2 的能力、克制标志和非零基础威力条件。
* 范围攻击分别判断，不因一个目标受保护而跳过另一目标，且 PP
  仍由原出招处理一次；连续滚动受阻清除计数，不扣后续回合 PP。
* 提示采用原版 `sText_AvoidedDamage`，含敌方前缀及换行：
  `Foe SHEDINJA avoided\ndamage with WONDER GUARD!`，不另创提示。
* 两项专项覆盖 Shedinja 受到水/草/火攻击、Growl 降能力、Surf 双目标、
  普通目标持有神奇守护时取消滚动、永久 PP 及精确消息。精灵 HP 放大
  夹具为规则验证，未把此结果认定为正常剧情或原版逐帧证据。
* 固定伤害/反击等绕过普通 strike 的双打路径、伤害类招式的全部
  动态属性与未命中时能力消息/RNG 顺序仍需核验；动画、音效及 ROM
  逐帧、正常玩法验收未完成。

双打神奇守护最新证据：app **1788 passed / 0 failed / 11 ignored**；
两项专项、含精确消息断言的完整回归、Web debug / wasm-bindgen 构建与
`git diff --check` 通过。根目录 ignored 日志为
`assets/recreation-double-wonder-full.log`、`assets/recreation-double-wonder-targeted.log`
及 `assets/recreation-double-wonder-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

滚动提前返回与单打替身溢出修正（2026-10-08）：

* 单打滚动计数/锁由命中后各项伤害处理的末尾移到 HP/替身/倒下前，
  未命中也走取消分支，避免失败仍保留旧计数。守住和神奇守护提前
  返回处取消连续状态；后续失败回合仍不重复消费 PP，下次新发动消费。
* 双打滚动在通过命中检查后、HP/替身/倒下前推进五次计数，不再把
  计数作为命中本体后的附加效果，补上替身提前返回和击倒路径。
  守住及普通类型无效明确取消，未命中保持已有清零行为。
* 单打双方替身破裂后不再把剩余伤害溢出至本体，修正所有普通攻击
  共用路径；原版 `Cmd_datahpupdate` 替身分支只耗替身 HP，且不进入
  本体分支。本条没有把替身吞下的伤害认定为正确的全部反伤/桶统计。
* 原版滚动脚本在 accuracycheck / typecalc2 后运行
  `Cmd_rolloutdamagecalculation`，`MOVE_RESULT_NO_EFFECT` 包含未命中、
  类型无效、失败；成功则在攻击结算前推进计数。本轮据此调整顺序。
* 六项新增规则回归涵盖双方单打替身破裂 HP/计数、守住后新发动 PP、
  神奇守护取消、低命中率确定观测到的未命中取消，双打替身及击倒
  前推进、守住/类型无效取消。岩石无自然类型免疫，双打类型无效测试
  使用受控地面属性滚动/飞行目标夹具，不宣称真实玩法中的该组合。
* 双打神奇守护、全部特性免疫、守住消息/动画、替身伤害桶与反伤、
  菜单锁定及其他强制动作路径仍须核验；ROM 正常玩法/逐帧未完成。

滚动失败/替身最新证据：app **1786 passed / 0 failed / 11 ignored**；
六项新增专项、Web debug / wasm-bindgen 构建与 `git diff --check` 通过。
根目录 ignored 日志为 `assets/recreation-rollout-gates-full.log`、
`assets/recreation-rollout-gates-targeted-final.log`、
`assets/recreation-rollout-gates-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

单打滚动双方计数、动态威力与防卫卷修正（2026-10-08）：

* 单打敌方原先读取玩家滚动计数，且只更新玩家计数；现在分别保存
  双方五次序列，后续不重复扣 PP，第五次清零并解除各自 forced move，
  第六次开始新序列再次消费。取消连续状态只清除本方计数，换入清除。
* 双方使用共享 16 位动态威力计算入口，原版 30..480 五段和防卫卷
  倍增在伤害公式整数除法之前完成，替代最多四倍的最终伤害乘法；
  `Step::Attack.dyn_power` 同时携带实际威力供动画读取。
* 防卫卷保存独立状态，即使防御已满仍设置；取消连续攻击不清除，
  换入包括接力均清除。依据原版 `Cmd_setdefensecurlbit`、滚动脚本和
  `SwitchInClearSetData` 的状态保留掩码，未以 ROM 逐帧验证此实现。
* 四项新增回归覆盖双方同回合不同威力、首次 PP/第五次解锁/第六次
  再消费、960 威力按独立公式的伤害范围、仅本方取消及双方实际使用
  防卫卷/满阶段/接力不继承。正常整回合测试不替代通关和逐帧对照。
* 滚动免疫、守住、替身破裂、击倒及早退分支的计数时机仍未全部
  统一到原版脚本位置；菜单及全部强制动作路径、被调用招式归属、
  音效与动画逐帧仍待完成。其他连续招式的单打 PP 也需继续核验。

单打滚动最新证据：app **1780 passed / 0 failed / 11 ignored**；四项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。根目录
ignored 日志为 `assets/recreation-single-rollout-full.log`、
`assets/recreation-single-rollout-targeted-final.log`、
`assets/recreation-single-rollout-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打滚动威力与防卫卷修正（2026-10-08）：

* 双打滚动从“伤害计算后乘、最多四倍”改为原版动态基础威力，依次
  30/60/120/240/480，防卫卷再倍增至最高 960。共享伤害层增加 16 位
  动态威力入口，保留 ROM 8 位招式表；增幅进入整数除法与末尾 +2
  之前，避免截断到 255 或连同 +2/取整后的结果一起放大。
* 双打防卫卷除防御阶段外保存独立状态，即使防御已满仍设置，黑雾
  不清除、换人清除。原版 `Cmd_setdefensecurlbit` / `Cmd_rolloutdamagecalculation`
  及 Baton Pass 清理掩码是依据；防卫卷位不在接力保留掩码中。
* 新增伤害回归使用 40 级、攻击/防御各 100、无本系/特性、岩石中性
  目标，按独立公式 floor(18*power/50)+2 与 85..100% 变动范围核对
  五次攻击及防卫卷，涵盖超过 255 的 480/960 威力；另测满阶段仍设置、
  黑雾保留和换人清除。既有连续 PP 与第五次清零回归继续保留。
* 本条记录时仅修正双打路径；单打旧四倍伤害/共用计数已由上条修正，
  连续招式菜单锁定、免疫/替身/守住等终止时机和 ROM 逐帧仍须补齐。
  共享伤害基础公式的其他修正不在本条完成范围内。

滚动威力最新证据：app **1776 passed / 0 failed / 11 ignored**，data
**335 passed / 0 failed**；两项专项、Web debug / wasm-bindgen 构建及
`git diff --check` 通过。根目录 ignored 日志：
`assets/recreation-rollout-power-full.log`、`assets/recreation-rollout-power-data.log`、
`assets/recreation-rollout-power-targeted.log`、`assets/recreation-rollout-curl-targeted.log`
及 `assets/recreation-rollout-power-web-build.log`。本地 8081 已刷新，HTTP 200；
浏览器画面/FPS/输入与 ROM 逐帧验收仍未完成。

双打连续回合 PP 与自身压迫感修正（2026-10-08）：

* 双打正常出招分支原先无条件再扣 PP，绕过此前已算出的连续回合标记。
  蓄力第二回合、暴走/吵闹/滚动的后续行动现在保留 PP；首次发动仍按
  目标压迫感扣除并保存永久槽 PP。依据原版 `BattleScript_TwoTurnMovesSecondTurn`
  的 `NO_PPDEDUCT` 和 Rampage / Uproar / Rollout 的 `MULTIPLETURNS` 分支。
* 滚动计数在第五次成功攻击后清零，下一次发动重新消费 PP；此前计数
  一直增长会使新增连续回合判定永不结束。此条记录时滚动伤害倍率仍有
  四倍旧限制，已由上条修正；仍不认定整个招式已完成。
* 默认目标的压迫感计数排除使用者自身，对实际伙伴目标仍额外消费。
  依据 `Cmd_ppreduce` 的 `gBattlerAttacker != gBattlerTarget` 条件。
* 四项专项覆盖双方四种连续招式的首次/后续和永久 PP、畏缩中断及重启、
  滚动第五/第六次与自身/伙伴压迫感。初版睡眠中断断言被源码否定：睡眠
  阻止行动不会在该分支取消连续状态，因此未改为错误的通用取消规则。
  初版滚动测试也因正常命中随机失败，改为提高命中率建立确定的连续状态。
* 尚未完成连续招式选择窗口锁定、全部被调用招式的 PP 槽归属、声音和
  动画及 ROM 逐帧验证；这些专项是规则证据，不代表正常战斗完整验收。

连续回合 PP 最新证据：app **1774 passed / 0 failed / 11 ignored**；四项
新增专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。最终
日志为根目录 ignored `assets/recreation-multi-pp-full.log`、
`assets/recreation-multi-pp-targeted-verified.log` 和
`assets/recreation-multi-pp-web-build.log`。本地 8081 服务已刷新，HTTP 200；
实际浏览器画面/FPS/输入及 ROM 逐帧验收仍未完成。

PP Up / PP Max 当前 PP 增量修正（2026-10-08）：

* 共用效果按原版 `PokemonUseItemEffects` 增加新旧最大 PP 的差额，
  保持原有缺额；不再只提升上限、保持当前 PP 不变。PP Up 每次提升
  一档，PP Max 直接提升至三档，已三档拒绝且不消费。
* 原版 PP Up 分支要求当前最大 PP 大于 4，候选检查及使用效果均补上
  此条件；PP Max 分支没有该限制。保留 Sketch 的原版差异：PP Up
  拒绝，PP Max 可将增量档位设为三，但取整后最大和当前 PP 仍为 1。
  依据参考源码 `src/pokemon.c`，本轮未以 ROM 实机探针验证此差异。
* 三项新增回归覆盖有缺额时逐档/直接提升、满档拒绝、Sketch 两种道具
  的候选及效果区别、只修改所选槽；既有满 PP 测试改为精确增量断言。
* 仍需验证 Quest Log、使用音效/动画、全部菜单消息及异常分支，且
  规则测试不替代正常玩法和原版/端口逐帧验收。

PP 增量最新证据：app **1770 passed / 0 failed / 11 ignored**；三项新增
专项、Web debug / wasm-bindgen 构建及 `git diff --check` 通过。日志为根目录
ignored `assets/recreation-pp-boost-full.log`、`assets/recreation-pp-boost-targeted.log`
及 `assets/recreation-pp-boost-web-build.log`。本地 8081 服务已刷新，HTTP 200；
实际浏览器画面/FPS/输入及 ROM 逐帧验收仍未完成。

PP 恢复菜单与 PP Up 上限修正（2026-10-08）：

* 单打选择成员后，Ether/Max Ether 继续进入招式窗口，Elixir/Max Elixir
  按原版 `ITEM4_HEAL_PP_ONE` 分支直接恢复全部招式，不再要求无效的槽
  选择；全部恢复走共用效果处理，而非只支持单槽的 finish_move_choice。
* PP 恢复成功显示队伍结果页，确认 A/B 后才返回战斗并提交道具回合；
  无效果也关闭招式窗口、显示结果页，确认后仍留在队伍选择，不扣道具
  或提交回合。依据 `TryUsePPItemInBattle` / `Task_ClosePartyMenuAfterText`。
* 共用 Ether/Elixir 缺额检查及恢复上限采用每个槽自己的 PP Up 增量，
  不再把已有高于基础 PP 的值降低或错误判断已满。Max 系恢复完整上限。
  该效果层同时供字段及单打/双打使用，本轮并未宣称全部相关界面完成。
* 两项实际 UI 按键回归覆盖 Elixir 跳过窗口/结果确认及 Ether 单槽选择/
  拒绝返回；两项共用效果测试覆盖高于基础 PP 时仍能恢复、单槽 56 PP、
  全槽各自 56/64 PP 上限及已满拒绝。旧“临时槽空”的拒绝测试保持数据
  与不消费断言，改为检查原版结果页而非一直保留招式窗口。
* 本条记录时未完成 PP Up / PP Max 当前 PP 增量，已由上条补齐；Quest Log、
  使用道具音效/动画与所有消息逐帧、双打结果页及全部异常分支。native
  按键/数学证据不替代正常玩法和原版/端口逐帧验收。

PP 菜单修正最新证据：app **1767 passed / 0 failed / 11 ignored**；四项新增
专项通过，Web debug / wasm-bindgen 构建与 `git diff --check` 通过。最终日志
为根目录 ignored `assets/recreation-pp-menu-full.log`、
`assets/recreation-pp-menu-input-targeted.log`、`assets/recreation-pp-menu-caps-targeted.log`
及 `assets/recreation-pp-menu-web-build.log`。本地 8081 服务已刷新，HTTP 200；
实际浏览器画面/FPS/输入、道具音效/动画及 ROM 逐帧验收仍未完成。

单打复制期间 PP 道具修正（2026-10-08）：

* 单打 PP 道具从直接作用于当前 battle copy 改为作用于永久队伍行，
  恢复后只同步非变身且招式仍匹配的正常槽 PP；不再用当前模仿/变身
  招式整套覆盖永久行。原始槽已满时，即使临时复制槽 PP 为零，也拒绝
  使用且不消耗道具，与原版 `PokemonUseItemEffects` / `MOVE_IS_PERMANENT`
  的恢复路径一致。
* 模仿/写生与变身共用复制前 PP 扣除辅助逻辑，补上变身扣除及原始
  槽保存；变身后的恢复仍保留临时复制槽 PP，换出恢复永久身份与招式。
* 三项新增回归覆盖真实模仿后 Ether、变身 PP/恢复/换出/结算和“永久槽
  满但临时槽空”的拒绝；复制来源、扣除、永久行及临时槽均保留断言。
  当前数据/规则证据不是本轮 ROM 逐帧或完整道具菜单验收。
* 仍需核验全部恢复道具/PP_UP/消息动画、模仿与变身的多次交互、调用
  招式的 PP 所属槽、敌方单打永久身份/PP，以及其他提前退出特效的 PP
  扣除。现有普通药品路径与本轮 PP 道具修正不能视为整套道具已完成。

单打复制道具修正最新证据：app **1763 passed / 0 failed / 11 ignored**；三项
新增专项、Web debug / wasm-bindgen 构建与 `git diff --check` 通过。最终日志
为根目录 ignored `assets/recreation-single-copy-items-full.log`、
`assets/recreation-single-copy-items-targeted.log` 与
`assets/recreation-single-copy-items-web-build.log`。本地 8081 服务已刷新，HTTP
200；浏览器画面/FPS/输入、完整道具菜单与 ROM 逐帧验收仍未完成。

双打永久招式与临时副本保存修正（2026-10-08）：

* 双打扣 PP 时按原始招式槽与 `MOVE_IS_PERMANENT` 条件保留永久 PP；
  模仿原始槽先付账，复制招式的五 PP 与后续消耗不回写原始槽。保存
  同时读取永久招式和仍匹配的正常槽 PP，不再只按当前临时招式名同步。
* 玩家换人/倒下、道具使用前同步、战斗结算统一读取永久招式数据；
  药品/PP 道具更新队伍数据时仅同步非变身、未被临时改名的槽 PP，
  不再把复制/变身中的招式整套替换回原始招式。写生的永久修改仍保存。
* 敌方手动换人、强制换人、接棒均导出永久招式；变身前保留原始成员
  数据，换出恢复其原始物种、特性、类型、能力值与招式，并保存实际
  HP、主状态、持有物和永久 PP。此逻辑不再把变身目标身份带回后备。
* 五项新增专项走实际动作/换人/道具以及 Game 结算/存档数据：模仿压力
  PP、Ether/Potion/变身中的 PP 道具、敌方变身换出再换入、写生后变身
  换出、结算原始模仿 PP。现有写生回归预检通过。依据原版
  `Cmd_ppreduce`、控制器 PP 写入及 `MOVE_IS_PERMANENT` 的约束。
  旧“无伤害敌方”测试夹具同时更新当前招式与永久招式，明确它是初始
  队伍设置；否则只改 battle copy 会被新逻辑正确视为临时改招。该夹具
  曾使全量中一项失败，修订后同模块 25 项已通过，真实还原断言保留。
* 本轮没有证明整个临时复制生命周期：升级学习招式与永久副本同步、
  多次复制/变身、替身/动画/反弹的完整记录、PP_UP 及全部恢复道具分支、
  Natural Cure 与变身特性交互、敌方稳定队伍身份/顺序仍需核验。
  这些原版源码/native 证据也不替代正常玩法与 ROM 逐帧验收。

双打副本保存修正最新证据：app **1760 passed / 0 failed / 11 ignored**；五项
新增专项、相关模块 25 项通过；Web debug / wasm-bindgen 构建和
`git diff --check` 通过。最终日志为根目录 ignored
`assets/recreation-double-copy-persistence-full-final.log`、
`assets/recreation-double-copy-persistence-targeted.log`、
`assets/recreation-double-copy-persistence-module.log` 与
`assets/recreation-double-copy-persistence-web-build.log`。本地 8081 预览已刷新，
HTTP 200；实际浏览器画面/FPS/输入、ROM 逐帧及正常玩法验收仍未完成。

单打 SKETCH 独立规则与归属修正（2026-10-08）：

* 单打写生独立读取最后打印招式，使用完整基础 PP，并允许复制 MIMIC /
  METRONOME；不再共用模仿禁用表及五 PP 上限。新增双方打印记录，通过
  实际 attack step、提前退出的 attackstring 与隔音打印接入；交换成员
  清除该成员的记录，后续取消行动保留其此前打印值。
* 写生执行时立即修改自己的永久队伍行。换人清除当前出场成员的写生
  注记，结算直接按队伍 origin 写回永久行，避免给另一名成员写入复制
  招式或重置剩余 PP。结算的永久队伍行与变身后的临时 battle copy 区分，
  因此先写生再变身也保留写生所得招式。删除非原版的“永久学会”额外消息。
* 单打复制阶段在替身/复制失败前扣除 PP，并将模仿重命名前的原始槽
  扣除保存在永久行，压力特性按两 PP 结算；成功的临时复制仍为五 PP。
  单打/双打复制都补上目标替身阻断，消息分别显示原版 `learned` /
  `SKETCHED` 和复制招式名，删除泛指“learned the move”的替身消息。
* 五项新增回归覆盖完整 PP/禁用表、真实隔音阻断后复制已打印招式、出招
  扣 PP/换人/结算归属、写生后变身结算、模仿原始槽压力 PP；旧写生测试按完整 PP 与打印来源
  修订，保留模仿的五 PP 断言。依据原版 `Cmd_copymovepermanently` /
  `Cmd_mimicattackcopy` 和 native 回归，尚无本轮 ROM 逐帧证明。
* 复制与打印生命周期仍未全部对齐：反弹/抢夺路径打印归属、调用招式
  与多回合招式的完整记录时序、双打/其他异常分支模仿 PP 的保存、复制/等级学习
  交互、已知招式与 PP_UP 元数据及玩家/敌方全部换出还原继续待审计。
  这些遗留不因规则专项通过而认定完成。

单打复制修正最新证据：app **1755 passed / 0 failed / 11 ignored**；五项新增
专项通过，Web debug / wasm-bindgen 构建与 `git diff --check` 通过。最终日志
为根目录 ignored `assets/recreation-single-sketch-full-final.log`、
`assets/recreation-single-sketch-targeted-final.log` 和
`assets/recreation-single-sketch-web-build-final.log`。本地 8081 预览已刷新，HTTP
200；原版/端口逐帧、浏览器 FPS/输入等验收仍未完成；data 本轮未修改。

双打 SKETCH 独立规则修正（2026-10-08）：

* 拆分写生与模仿的复制规则：写生用完整基础 PP，允许 MIMIC/METRONOME，
  仅拒绝 SKETCH/STRUGGLE/空/不可用招式与变身使用者；模仿保持其原版
  四项禁用表及 `min(basePP, 5)`。共同拒绝已学会的复制目标。
* 新增 `last_printed_move`，正常 attackstring、隔音阻断、零 PP 和已打印
  的调用招式登记此值；写生读取此值，模仿继续读取 last_move。后续睡眠
  等取消行动不清除此前已打印的招式，隔音清除 last_move 也不再误挡写生。
* 玩家写生在执行时立即写入永久队伍行及借助读取的永久招式副本；换出
  保存和下一次换入保留复制招式及已消耗 PP。`finish_double` 不再把写生
  后消耗的 PP 重置成刚复制时的 PP，存档数据也保留剩余值。
* 四项新增专项覆盖写生允许/禁止表和完整 PP、实际隔音与后续睡眠取消、
  写生后出招/手动换出再换回、Game 的战斗结算及 `to_save` 数据。已有
  写生/借助回归继续通过；此证据来自原版 `Cmd_copymovepermanently` /
  `Cmd_mimicattackcopy` 与 native 测试，未建立 ROM 逐帧 oracle。
* 全部招式记录时序尚未结案：SNATCH/MAGIC_COAT 等反弹路径的原始打印、
  多目标/叫声/动画及 NoPP 细节仍需核验；单打对应规则也须重新检查。
  MIMIC/TRANSFORM 完整换出还原、复制招式与等级学习交互、PP_UP 数据及
  复制后再次临时改招的结算仍为独立遗留，不能据本轮断言宣称全部复制
  生命周期一致。

SKETCH 修正最新证据：app **1750 passed / 0 failed / 11 ignored**；写生相关
七项专项通过（含四项新增），Web debug / wasm-bindgen 构建和
`git diff --check` 通过。最终日志为根目录 ignored
`assets/recreation-sketch-rules-full.log`、`assets/recreation-sketch-rules-targeted-verified.log`
及 `assets/recreation-sketch-rules-web-build.log`。本地 8081 服务已刷新，HTTP 200；
浏览器画面/FPS/输入和 ROM 逐帧验证仍未完成；data 本轮未修改。

双打 ASSIST 候选池修正（2026-10-08）：

* “借助”候选池对双方都排除蛋和空招式，仍允许倒下成员及零 PP 招式，
  与原版 `Cmd_assistattackselect` 的 `MON_DATA_SPECIES_OR_EGG`/招式 ID
  扫描一致；不把“能否参战”的后备资格错误套用到借助。
* 玩家按稳定队伍行顺序收集，跳过当前使用者的实际队伍索引，换人后不再
  先枚举场上成员再枚举后备。随机选择仍使用低字节乘候选数再右移八位，
  保留重复招式权重。场上成员保存永久队伍招式副本，临时 MIMIC/TRANSFORM
  招式不进入借助池；SKETCH 更新永久副本，队友可在同一战斗中立即借用。
* 四项新增专项走真实 `execute_action`：双方蛋/倒下/零 PP、只有蛋时失败、
  32 个种子下玩家换人后的候选顺序与临时副本排除、写生后的立即调用。
  旧测试的自定义招式设置同步永久队伍招式；现有单打/双打借助测试亦通过。
* 本轮尚未证明敌方稳定队伍身份/候选顺序、被调用招式的完整 GetMoveTarget
  时序、MIMIC/TRANSFORM 换出后的完整还原、SKETCH PP 等复制细节与 ROM
  逐帧表现。永久招式副本用于本轮借助读取，不代表这些生命周期已完成。

ASSIST 修正最新证据：app **1746 passed / 0 failed / 11 ignored**；借助相关
八项专项通过（含四项新增）。Web debug / wasm-bindgen 构建与
`git diff --check` 通过；最终日志为根目录 ignored
`assets/recreation-assist-party-full.log`、`assets/recreation-assist-party-targeted.log`
与 `assets/recreation-assist-party-web-build.log`。本地 8081 预览已刷新，HTTP 200，
实际浏览器画面/FPS/输入及 ROM 逐帧验证仍未完成；data 本轮未修改。

双打队伍候选与主状态修正（2026-10-08）：

* 修复手动换人将队伍第 0、1 行永久排除的问题：候选由当前出场索引、
  HP 与蛋标记决定，原先出场的成员换下后可正常从队伍界面换回。
  公开换人接口也检查另一位置的预约，拒绝两槽选择同一名替补；队伍
  界面的蛋拒绝提示直接显示在该界面，保留选择而不消耗动作。
* 玩家普通倒下、撒菱连锁、强制换人和接棒共用后备资格；敌方强制换人
  与接棒同样排除蛋。Roar 的队伍存活计数使用当前场上 HP 与健康非蛋
  后备，避免出场成员的旧队伍行错误增加计数。
* 玩家强制换人/接棒前同步换出成员的 HP、主状态与 PP；敌方手动换人、
  强制换人和接棒在退回后备时保存实际主状态。`DoubleBattler::new`
  不再把主状态清成 None，开战和再次入场均读取保存的主状态。
* 七项专项覆盖实际队伍界面换回第 0 行、公开预约去重、界面蛋提示、
  双方强制换人/接棒后主状态保存、撒菱跳过蛋与实时计数，以及五种
  主状态的开战/入场加载。依据原版 `TrySwitchInPokemon`、
  `MON_CAN_BATTLE`、控制器 `MON_DATA_STATUS` 读取与 native 回归。
* 这些修正不代表完整换人系统已对齐。强制换人的原版按六个队伍行拒绝
  采样及 RNG 消耗、敌方稳定队伍身份、接棒的玩家选择界面与全部易变
  状态传递、双打开场排除蛋/倒下成员的选择、TOXIC
  主状态与计数的完整保存、变身/技能复制换出还原等仍需逐项补齐。
  本轮没有双打 ROM 逐帧对照；实际浏览器验证仍因可用清单为空而缺失。

双打队伍修正最新证据：app **1742 passed / 0 failed / 11 ignored**，包含七项
新增专项；Web debug / wasm-bindgen 构建及 `git diff --check` 通过。最终日志
为根目录 ignored `assets/recreation-double-party-full-verified.log` 与
`assets/recreation-double-party-web-build-verified.log`。data 本轮未修改。
新构建已刷新本地 8081 预览，HTTP 入口返回 200；这只证明静态服务可达，
不证明浏览器画面、FPS、键盘或逐帧对照通过。

双打倒下替换本轮修正（2026-10-08）：

* `faint_pass` 仅登记倒下、经验及队伍耗尽；普通攻击不再立即发送替补。
  场地/成员残余结束后统一发送替补，再处理灭亡之歌的阶段；因此替补不会
  执行旧成员已缓存的动作，也不会承受入场前那一回合的天气/成员残余。
* 队伍存活判定包含健康后备且排除蛋；替补按原版 battler index 顺序发送，
  玩家两槽不会重复选同一队伍行，撒菱连锁保留到下一名健康成员的行为。
  手动换人也拒绝蛋。同步所有倒下玩家的队伍行后再计算敌方倒下经验，
  避免同时倒下的成员凭旧 HP 获得经验。
* 双打寄生种子恢复/污泥浆反伤使用目标实际损失的 HP，并公告两侧倒下。
  成员倒下后停止其余残余槽；寄生种子及污泥浆的忍耐账单分别采用原始
  伤害与实际转移量，其他双打残余的忍耐入账仍待审计。
* 七项专项覆盖旧动作/天气、双方玩家独立替补、敌方替补懒惰、经验资格、
  蛋、寄生种子/污泥浆与手动拒绝蛋。两项旧撒菱测试调整为回合剩余动作
  完成后才发送替补，保留连锁顺序、扣 HP、队伍行及只扣一次的断言。
* 时序依据为原版 `BattleTurnPassed` / `HandleFaintedMonActions` 与 native
  回归；本轮未建立双打 ROM 逐帧 oracle。自动选择玩家替补、敌方替补 AI、
  DRAW、完整状态清除、Future Sight/灭亡之歌全局顺序和回放画面状态仍待
  对齐，不能把该修正认作整个双打生命周期或全部剧情已通过。
* Web debug 构建通过，新工作树本地预览使用 `http://127.0.0.1:8081/`
  （8080 已由旧工作树占用），HTTP 入口返回 200。本会话 Computer Use
  浏览器清单为空，因此未验证实际画面、FPS、键盘响应和加载错误。

双打倒下替换最新证据：app **1735 passed / 0 failed / 11 ignored**；七项专项
通过，Web WASM 检查、Web debug 构建与 `git diff --check` 通过。全量日志为
根目录 ignored `assets/recreation-double-faint-full-verified.log`，专项为
`assets/recreation-double-faint-targeted-final.log`，WASM 检查为
`assets/recreation-double-faint-wasm.log`，构建为
`assets/recreation-double-faint-web-build.log`。旧 `full-complete.log` 因两个进程
同时输出而混入旧断言失败，不能作为最终证据；采用独立重跑的 verified 日志。

残余倒下修正最新证据：app **1728 passed / 0 failed / 11 ignored**；七项专项
回归通过，Web WASM 检查与 `git diff --check` 通过。最新全量日志为根目录
ignored `assets/recreation-residual-faint-full-complete.log`，专项为
`assets/recreation-residual-faint-targeted-complete.log`，编译为
`assets/recreation-residual-faint-wasm-complete.log`；data 本轮未修改。

残余倒下 ROM 证据为根目录 ignored `assets/recreation-residual-rom/verified-complete.log`
和同目录截图；输入沿用受控 `controlled-menu.ss1`，不是正常开局存档。

物品/换人修正最新证据：app **1721 passed / 0 failed / 11 ignored**；十二项
专项回归通过，Web WASM 检查及 `git diff --check` 通过。全量日志为根目录
ignored `assets/recreation-item-action-full-complete.log`，专项为
`assets/recreation-item-action-targeted-complete.log`，编译为
`assets/recreation-item-action-wasm-complete.log`；data 本轮未修改。

物品/换人 ROM 证据为根目录 ignored `assets/recreation-item-rom/verified.log`
及同目录截图，探针输入是上一节懒惰夹具的 `controlled-menu.ss1`。

懒惰修正最新证据：app **1709 passed / 0 failed / 11 ignored**；七项专项
测试通过，Web WASM 检查与 `git diff --check` 通过。最新全量日志为根目录
ignored `assets/recreation-truant-full-terminal.log`，编译日志为
`assets/recreation-truant-wasm-terminal.log`；data 本轮未修改。

懒惰 ROM 证据为根目录 ignored `assets/recreation-truant-rom/verified.log` 与
同目录截图、受控 savestate。该证据与剧情/逐帧场景验收分开登记。

主状态/取消判定修正最新证据：app **1704 passed / 0 failed / 11 ignored**，
data **335 passed / 0 failed**；Web WASM 检查和 `git diff --check` 通过。
日志为根目录 ignored `assets/recreation-primary-full-complete-final.log`、
`assets/recreation-primary-data.log`、`assets/recreation-primary-wasm-complete-final.log`。
这些是规则回归与编译证据，未作为剧情全覆盖或逐帧 oracle 完成证明。

隔音修正最新证据：app **1696 passed / 0 failed / 11 ignored**；
Web WASM 检查通过，`git diff --check` 通过。
日志为根目录 ignored `assets/recreation-soundproof-full-terminal.log` 与
`assets/recreation-soundproof-wasm-terminal.log`。data 本轮未修改，前轮 332 项
通过的证据保留；没有将这些规则测试记为逐帧 oracle 或完整复刻通过。

自伤修正最新证据：app **1684 passed / 0 failed / 11 ignored**，
data **332 passed / 0 failed**，Web WASM 检查通过；`git diff --check` 通过。
日志为根目录 ignored `assets/recreation-canceller-full-final.log`、
`assets/recreation-canceller-data.log`、`assets/recreation-canceller-wasm.log`。

服从规则这一轮最新证据：app **1679 passed / 0 failed / 11 ignored**，
data **330 passed / 0 failed**；Web WASM 检查通过。
日志为根目录 ignored `assets/recreation-obedience-{full,data,wasm}-final.log`。

本轮证据：app **1673 passed / 0 failed / 11 ignored**，data **326 passed / 0 failed**；
Web WASM `cargo check` 通过。本轮脚本覆盖检查及四项注入校准通过。
mGBA 实际步行对照 `(1/111,8,4) → (1/111,8,3) → (1/111,8,4) → (1/112,8,3)`
与端口新测试一致。ROM 基准存档生成成功且自比较稳定差异为 0 px。
新版 m35（科拿到蓝宝石交付）以及新增蛋先生真实输入内容用例均通过。
此前完整内容回归与 79 场景 oracle 收到终止信号（exit 143），未生成完整报告，
不能算门控通过。内容回归留下前 37 项通过证据；余下 12 项已补跑，其中 11 项通过，
Selphy 用例的隐藏旗标读取修正后单独重跑通过。共 49 个用例已有通过证据，
但这些来自不同构建快照，不能替代当前工作树一次完整回归。
新增熔岩山真实输入用例通过（56.985 秒），覆盖密码、两场战斗、离场和入洞；
新增诞生之岛用例通过（130.043 秒），只设置着陆位置/队伍，正常步行完成
 11 次交互并实际捕获 30 级活动宝可梦，验证捕获旗标和存档元数据。
当前集合已增至 51 项，全部已有分批通过证据，完整一次性门控仍待重跑。
原版 BPRE ROM 探针 `tools/mgba/deoxys_puzzle_probe.lua` 使用相同正常步行路线，
十次移动的阶段变量均匹配；解密原版敌队确认 species=410、level=30、fateful=1。
本地原版与端口截图中的三角第 0/1 阶段可见前景颜色和位置匹配（0 px）；
未按相同帧时钟驱动全场景，水面等动画有差异，不算完整画面门控通过。
碎裂、闪白和震动还需逐帧 oracle；活动标记已接入服从判定，其逐帧对照仍待执行。
oracle 分组重跑的 bedroom、field_typing_nl、starter_yesno 三场景通过，
严格模式 `needs_review=[]`，校准通过；场景判据内差异均为 0 px，
starter_yesno 排除的光标区域另有 20 px 差异。其余 76 场景仍待本轮验证。
活动脚本改动后全量 app 单测为 1673 passed / 0 failed / 11 ignored，
Web WASM 检查和脚本覆盖检查均通过。
之前的一轮 oracle 曾因磁盘配额中断；已清理临时副本的构建缓存，本轮输出改放
工作树 ignored `assets/recreation-*`。临时权限期间的测试修复已合回 main 工作树。
分段/连续流程、电池尚未在本轮重跑。本轮不发布远端，不将局部验证视为完整复刻完成。

仍需实现或修正：其余 36 条不可运行脚本及手写替身需逐条核验。
任务动画仍有 109 个缺失任务名、155 处调用（影响 111 招式）；还需完整任务记录、
活动内容、网页音频，以及各平台的运行验收。盲文等待光标精灵仍待补齐。
复刻目标尚未完成。

独立审计已纠正两处历史判断：地图已有 `set_block` 动态修改能力；
实际 91 首 BGM 均为 13379 Hz / 6-bit BFP，历史“38 首 ≤8 kHz”不再成立。

## 1. 判据（什么叫"对齐"）

一切以 **原作的脚本与数据**为准：`data/maps/*/scripts.inc`、`data/scripts/*.inc`、
`src/*.c` 的行为语义。端口不写"等价"的手写替身时，就写一条数据缺口并记在台账里；
每片收尾时**六道门**必须全绿（红门不许提交）：

| 门 | 命令 | 当前数字 |
|---|---|---|
| app 单测 | `cargo test -p firered-app --lib` | **1655 passed / 0 failed / 11 ignored** |
| data 单测 | `cargo test -p firered-data --lib` | **326 passed / 0 failed** |
| 内容回归 | `python3 scripts/content_regression.py` | **47/47**、0 fail |
| oracle（画面） | `python3 scripts/visual_oracle.py` | **79 场景**、严格模式、`needs_review=[]` |
| playthrough（并行） | `python3 scripts/playthrough_parallel.py --jobs 8 --budget 700 --plan scripts/playthrough-plan.json` | **48 段 = 34/34 里程碑**、`failed: []` |
| 电池 | `bash scripts/battery.sh --out <dir>` | 22 阶段（含上面几门 + boot/title/menu/场外招式/音频审计…） |

## 2. 进度总表

| 层面 | 现状 |
|---|---|
| **里程碑** | **m01_boot … m34_ruby 共 34 条**（`playthrough_frlg.py` 的 `MILESTONES`）：真新镇 → 八徽章 → 联盟（m29） → 后日谈 m30–m32（七之岛/回关都） → m33 全国图鉴升级 → m34 熔岩山路取 RUBY |
| **抓档** | `scripts/playthrough-checkpoints/` **107 档**（34 里程碑 + 73 子边界），并行门按 `playthrough-plan.json` 的 **48 段**切跑 |
| **地图/素材** | **427** 张地图（原作全量）；训练家表 **742** 条；`pokedex.json` 的 386 成长率、14 张碎岩表等都已逐点核过 |
| **画面** | oracle 79 场景严格 0 px（含 8 张逐帧窗口：开场、战斗切换、抛球、草、撞墙、NPC 名次、招式动画…） |
| **音频** | 91 个音轨条目；**已知短板**：38 首采样率 ≤8 kHz（最低 2 kHz），默认构建关闭音频 |
| **捕猎团（m33）** | 按 species 去重真抓：**dex 捕获 8 → 63**；Oak 的 60 种闸门因此放行（`m33_national_dex`） |
| **后日谈宝石线** | 前半 **m34_ruby 已进表**（四~七岛开港）；后半 m35_sapphire **卡在端口缺口上**（见 §4 P1） |

## 3. 最近十片的账（完整列表见 `docs/PROGRESS.md`）

| 提交 | 片 | 一句话 |
|---|---|---|
| `d7d83031` | M1090 | G3/G4 两处缺口修掉（口令旗标互认、GIDEON 宝石只发一颗）+ m35 的冰面下落链现场与施工图 |
| `d96fe406` | M1089 | 多连线 span 规则（WaterPath 西边缘）+ 冰瀑洞 `hidden_on_entry`；内容第 47 例走通整条宝石链 |
| `6e876219` | M1088 | m34_ruby：熔岩山路取 RUBY → CELIO → RAINBOW PASS + 四~七岛开港 |
| `8c3edd67` | M1087 | 华蓝洞窟的闸门=守卫的身体（M1081 §7.1.1 结案）；内容第 46 例 |
| `25b68fce` | M1086 | `battle_loop` 学会挑"打得动"的一格；改正 M1085 的错误结论 |
| `68d76164` | M1085 | 塔站真因排查 + 钱（Safari 票）与政策密度两修 |
| `f249c1b2` | M1084 | PP 进调试面；捕猎团"该回就回"（Center 政策） |
| `639bde39` | M1083 | 驱动能以 warp 格为终点（塔 2F 口袋解开）+ 东口/落点两处修正 |
| `f1896fcc` | M1082 | Dunsparce 隧道两态合一（`OnTransition` 交还原作） |
| `e905925b` | M1081 | m33 开线：第一套"真抓"腿 + 捕获 8 → 61 + Oak 升级进表 |

## 4. 剩余任务（按优先级，每条带入口与现场）

### P1 冰瀑洞的**薄冰下落链**（挡住 m35，端口侧）
`FourIsland_IcefallCave_1F` 的北半（冰面房、HM07 的球、通往 Back 的门）在端口里
**步行不可达**：`setstepcallback` / `SetIcefallCaveCrackedIceMetatiles` / `warphole`
三条脚本在 `assets/scripts/map_scripts.json` 里是 not runnable。后果：M1089 修好的
`hidden_on_entry` 举不起来（Back 进不去）→ Ruin Valley 的 braille 门被研究员堵死 →
m35 一步都走不了。
现场、侦察与**腿的施工图**：`docs/regression-m1090/notes.md`。做完它就能登记
`m35_sapphire`（五个子边界 + 抓档 + 并行门）。

### P2 braille 门那一幕（G5，端口手写替身）
原作是 `SixIsland_RuinValley_EventScript_DottedHoleDoor`（YESNO → braille 页）+
野外 CUT 钩子（`CutMoveRuinValleyCheck` / `CutMoveOpenDottedHoleDoor`，
`src/field_specials.c:2296-2318`）。端口把它并成手写的一按（`game.rs:82612` 一带）。
`braillemessage`/`waitbuttonpress` 端口都已支持（`game.rs:22887` / `:21193`），可行。

### P3 Mt. Ember Exterior 的"火箭队拦路"行
那一段脚本没接线（端口读到的 var 恒为 1），m34 的腿绕开了它。
现场：`docs/regression-m1088/notes.md` §3。

### P4 捕猎团的**替补续航**
m33 的队是"一只 L77 主力 + 五只 L5..24 替补"，长链（宝可梦塔、熔岩山路的洞）
主力一倒就崩 —— 塔那一站、洞窟那一站都因此没接线。可选修法：给替补练级
（VS SEEKER 机制已有）、或让巡猎只打野怪绕开训练家。
相关：`docs/regression-m1085/notes.md` §5（真因排查）、M1086（挑招）。

### P5 队列（较小 / 各自独立）
* **红莲 → 枯叶的长走或 FLY**：让一岛港菜单的 `VERMILION` 行由**腿**走满
  （现档无会飞的怪）——`docs/regression-m1080/notes.md` §7。
* **Celio/DottedHole 的尾巴**：随 P1/P2 一起收口（m35 之后机器接通、守卫撤走）。
* **五岛蛋先生那批缺口表条目**（`docs/regression-m1080/notes.md` §7）。
* **音频**：38 首 ≤8 kHz —— 评估压缩存储 + 流式解码，保留"前奏＋循环段"。
* **单打/双打共享结算**：审计点名过（回合末、入场伤害、异常、倒下判定各自维护）；
  若仍分叉，按"招式 × 特性 × 道具 × 场地"组合生成案例对齐。
* **CASTFORM/FORECAST**：引擎里可做，但 FRLG 里拿不到（图鉴外），优先级最低。

### 小账（文档级）
* `scripts/playthrough-checkpoints/manifest.json` 的 `command` 字段只记**最近一次**
  `--write-set` 的抓档命令（现在只剩 m34 那趟），早先几趟的 provenance 被覆盖了；
  下次抓档时把历史命令一并写回，或改成追加式记录。

## 5. 证据与约定

* 每片的证据在 `/private/tmp/mNNNN/`（门控日志、探针、抓档），**提交后清理**；
  只保留功能性缓存：`m863-rom`、`mgba-headless`、`move-anim-audit`。
* 每片的施工记录/现场/遗留：`docs/regression-mNNNN/notes.md`（M1064 以来每片一份）。
* 收尾自检：`pgrep -fl "playthrough|firered-app|content_regression|visual_oracle|battery"`
  必须为空（测试会留下帧转储 `/tmp/m845`、`/tmp/m846`，一起清）。
* 提交纪律：中文信息；`git status` 里不得混进 `.kimi-code/*`、`save.json`、`codex-*`；
  不跑 `cargo fmt`。

进化换招的 HM 拒绝与重试（2026-10-08）：

* 对照 evolution_scene.c:986-1007 / 1043-1046 与 pokemon.c:sHMMoves。
  进化 Summary 选择 CUT / FLY / SURF / STRENGTH / FLASH / ROCK_SMASH /
  WATERFALL / DIVE 时，回到仍存活的进化消息框，显示原版
  “HM moves can't be\nforgotten now.”，不写入新招、不清除 PP Up、
  不消费 pending_learns。警告打印完成并等待新 A/B 与 SE 结束后，
  进入 RetrySummary；下一 callback 直接重新打开同一换招界面，
  不重新询问 Delete 或 Stop learning。提示使用既有向下箭头。
* 新回归逐一覆盖八种 HM、拒绝时保留剩余 PP / PP Up / known_moves /
  待学队列、早按不能跳过提示、B 确认警告、下一 callback 重试、
  重试不自动选中，以及改选普通招式后只清除被替换槽的 PP Up。
* 验证：进化专项 26 passed / 0 failed / 2 ignored；firered-app
  全量 1895 passed / 0 failed / 11 ignored。网页 debug WASM 和 Linux
  debug-server 构建通过；git diff --check 通过。证据在忽略目录
  assets/recreation-evolution-hm-{targeted,full,web,linux}.log。
* 尚未完成：Summary 初次进入与返回的 ROM 淡出/加载/淡入时序、
  进化取消场景与打印/EOS/音频 release 的逐帧校准。本轮没有重跑
  浏览器交互或完整 ROM 剧情验收，没有发布远端；不据此认定复刻完成。

进化取消场景生命周期（2026-10-08）：

* 对照 evolution_scene.c:652-662 / 836-862 与 evolution_graphics.c:
  ChooseNext / ShrinkOrExpand / PreEvoVisible_PostEvoInvisible_KillTask。
  按 B 不再即时退出或生成场地 notice。只在可取消的循环窗口、图形
  任务仍活跃且 raw held keys 恰为 B 时设置 cancelled；B+A 不取消。
* 停止移动背景并恢复 BG3，图形任务按当前函数完成旧形态显现/新形态
  隐藏：ChooseNext 当 callback 清理，ShrinkOrExpand 先切换清理函数，
  下 callback 才销毁。场景继续等待图形任务完成后停音乐/SE，执行
  0x6001C 白色 16→0 淡变，结束后播放旧物种正常叫声；叫声结束后
  在进化框显示昵称对应的 “Huh? …\nstopped evolving!” 与等待箭头。
  需新 A/B 确认才进入全调色板黑色淡出，完成后恢复地图音乐和保存的
  战斗返回；取消不学新形态招式、不变更物种、不生成 Shedinja。
* SfxBus::stop_all 保留逻辑 BGM 为暂停状态并停止活跃 SE，不请求
  MUS_DUMMY；audio 后端停止当前音乐声音，场景 END 的新地图曲请求
  解除暂停。网页目前仍无音频后端，本轮不宣称实际听觉通过。
* 新动画回归覆盖两种停止任务函数；强化实际野战 Nincada 回归为
  B+A 不取消、取消提示/淡出期间 VAR_RESULT 保持未发布、旧形态与
  队伍不变、旧形态叫声、提示等待确认、黑色淡出后恢复地图曲一次。
  增加 stop_all 的音乐/SE 门控与不启动 dummy 回归。
* 验证：进化专项 28 passed / 0 failed / 2 ignored；firered-app 全量
  1897 passed / 0 failed / 11 ignored。网页 debug WASM 和 Linux
  debug-server 构建通过。系统音频开发依赖不齐的首次 audio check
  失败；使用现有 /tmp/pokered-build-deps 的 pkg-config / ALSA 开发
  依赖后，audio,debug-server 编译检查通过，未安装系统包。
  证据在 assets/recreation-evolution-cancel-{targeted,full,web,linux,
  audio,audio-local}.log（忽略目录）；git diff --check 通过。
* 未完成：取消路径逐帧 ROM/实际声音/浏览器画面验收、未开放全国图鉴
  的自动取消分支（原版显示 …?）、Summary 往返加载与淡入淡出，以及
  打印/EOS/音频 release 的完整校准。本轮未发布远端，完整复刻仍未完成。

全国图鉴进化自动取消与亲密度上限（2026-10-08）：

* 对照 evolution_scene.c:640-650 / 852-861。形态循环窗口先检查全国
  图鉴与目标物种编号：未开放且目标非关都物种时，即使 force 也自动
  取消，走既有完整取消图形/白色淡变/旧物种叫声/结束淡出路径。文本
  使用 battle_message.c:gText_EllipsisQuestionMark 的 “……?”，不会
  使用玩家 B 取消的昵称提示。检查目标编号，Pichu→Pikachu 不拦截。
  当前使用现有 national_dex_enabled 的 VAR_NATIONAL_DEX=0x6258 与
  FLAG_SYS_NATIONAL_DEX 合取；原版独立 SaveBlock2 nationalMagic 字节
  仍由端口 var 表示，未声称原生存档字节级一致。
* 新实际战斗 Golbat 升级回归覆盖无图鉴、仅旗标、仅魔数、完整开放
  四种状态：前三种取消且等待期间不发布 VAR_RESULT、不登记 Crobat
  或进化统计；完整开放成功进化。另测强制 Gloom→Bellossom 仍受限、
  Pichu→Pikachu 和 Bulbasaur→Ivysaur 不受限。Nincada 成功进化与玩家
  B 取消夹具显式开放图鉴，不再依赖旧代码遗漏此限制。
* 新回归暴露 Growth::grant_exp 的亲密度 u8 加法先溢出再 min(255)：
  调试版 panic，release 可回绕破坏亲密度进化。改为正向升级奖励的
  saturating_add，新增 253/254/255 升级后为 255 且仍产生 Crobat 目标
  的数据回归，对应 pokemon.c:5503-5506 的上下限处理。
* 验证：进化专项 30 passed / 0 failed / 2 ignored；firered-data 全量
  344 passed / 0 failed；firered-app 全量 1899 passed / 0 failed /
  11 ignored。网页 debug WASM 和 Linux debug-server 构建通过；
  git diff --check 通过。证据为忽略目录
  assets/recreation-evolution-dex-{targeted,data,full,web,linux}.log。
* 未完成：全国图鉴原生存档独立 nationalMagic 表示/校验、取消场景
  ROM 逐帧与实际声音验收、Summary 往返加载淡入淡出、网页音频；
  升级亲密度的安抚之铃/豪华球/相遇地区奖励仍需统一到完整原版规则。
  本轮没有浏览器交互验收或远端发布，完整复刻仍未完成。

纠正 Summary 的 HM 拒绝位置与 DIVE 例外（2026-10-08）：

* 此条纠正此前“进化换招的 HM 拒绝与重试”将八种 HM 都经由进化框
  提示的描述。深入核对 pokemon_summary_screen.c:3767-3776 /
  3853-3873 / 3891-3904 后确认：正常 SELECT_MOVE 在 Summary 内
  调用 IsMoveHm、播放 SE_FAILURE，下一 task callback 将警告直接
  写到说明窗 (7,98)，保持界面和选中行，不进入进化消息框。
* party_menu.c:IsMoveHm（4724-4731）扫描 NUM_HIDDEN_MACHINES-1，
  明确排除 DIVE。七种 FRLG HM 在 Summary 内拒绝；DIVE 被 Summary
  允许返回，但进化的 IsHMMove2 八种检查会拒绝它，经由 HmWarning /
  RetrySummary 回到换招。保留这两种原版不同路径，未将两个函数合并。
* 共享 StartMenu Summary SELECT_MOVE 使用七种检查：等级学招与
  TM/HM 教学不能误删七种 HM；FORGET_MOVE（遗忘人）允许删除。
  bag_use 的机器替换也按七种规则允许 DIVE，避免 Summary 已允许
  后被旧八种保护再拒绝。加入 SE_FAILURE=26 并核对歌曲表。
* 修正选择模式上下行循环（首行↔第五行、跳过空行）和 Up/Down/A/B
  分支优先级，START 不再作为选择模式退出键。警告保持至重选行；
  重复确认 HM 仍失败。open_select_move_summary 现在把 party_cursor
  指向实际 target，避免队伍非首位学招却显示首位的招式与精灵。
* 七 HM 实际进化学招回归使用队伍第二位，验证选择失败仍在 Summary、
  下一 callback 警告可见、原 PP/PP Up/known_moves/队列不变、失败音效、
  START 不退出、重复失败、随后替换普通槽、首位不被改动。另测 DIVE
  返回进化八种保护并重试、三种 purpose 与稀疏行循环、机器替换七种
  拒绝/DIVE 成功。截图 assets/recreation-summary-hm-warning.png 经
  查看确认警告位于说明窗、光标保持 CUT 行、精灵/昵称为实际 Metapod。
* 验证：Summary 专项 20 passed / 0 failed；进化专项 31 passed /
  0 failed / 2 ignored；道具专项 30 passed / 0 failed；歌曲常量核对
  1 passed / 0 failed；firered-app 全量 1902 passed / 0 failed /
  11 ignored。网页 debug WASM 与 Linux debug-server 构建通过；
  git diff --check 通过。证据在忽略目录
  assets/recreation-summary-hm-{summary,targeted,bag,data,full,web,linux}.log。
* 尚未完成：Summary 进入/退出黑色淡变、CB2_SetUpPSS 的图形与精灵
  加载/字符串回调链、返回进化单 callback 重载与淡入、Summary 叫声
  与选择行的两 callback 重印时序；普通战斗学招返回后 DIVE 的八种
  防御流程仍需审计。截图不是 ROM 像素/逐帧或浏览器交互验收。本轮
  未发布远端，完整复刻仍未完成。

进化与 Summary 的淡变/回调交接（2026-10-08）：

* 对照 evolution_scene.c:954-1008、CB2_EvolutionSceneLoadGraphics
  （313-384）及 pokemon_summary_screen.c:CB2_SetUpPSS（1892-2000）、
  HandleLoadBgGfx / HandleCreateSprites / BufferStrings、SelectOrForgetMove
  状态 0/1/6/default 和 CB2_RunPokemonSummaryScreen（2996-3002）。
* Delete YES 不再直接显示 Summary：进化页以 PALETTES_ALL 0→16 黑色
  淡出完成后进入 SummaryLoad。保留原版 17 个顶层 setup callback、
  BG 7 个额外 callback、精灵 9 个、字符串 3 个，共 36 个源码下限
  callback；期间保持黑色、丢弃选择输入。端口资源已预解压，尚未
  模拟 FreeTempTileDataBuffersIfPossible 的额外异步 DMA 等待，因此
  36 是当前源码回调模型，不是实际 ROM 总加载帧校准结果。
* Summary 入场任务开始 16→0 淡入，结束后按 HP/状态选 normal/weak
  叫声，蛋不叫；下一 callback 才接受选择。其回调先 RunTasks 再
  UpdatePaletteFade，而进化仍先 palette 再 task，分别执行两种顺序。
* 选择普通槽或取消后保留 Summary 与已选答案，不立即写招或退出：
  下一 callback 开始 0→16 淡出，完成后单 callback 重载进化画面、
  清除旧文字并开始 16→0 淡入，结束后才处理答案。正常替换此时清除
  原槽 PP Up 并开始 Poof；取消此时进入 StopText；DIVE 返回的八种 HM
  拒绝也延后到此时。队列、保存的战斗结果和剧情等待仍归进化持有。
* Summary 渲染使用本场景的 RGB555 PaletteFade：通过 OBJ 掩码把
  精灵、光标、星标与 BG 的独立系数区分，不能整屏用一个 alpha。
  系数相同不额外构造 OBJ 掩码，完全淡入后的普通显示不增加该开销。
  场景往返只拷贝到 Summary 菜单，避免影响场地其他菜单。
* 新实际野战 Nincada 回归验证连续 A/Down 或 B/Down 在全部交接阶段
  无法提前选择/取消或写招、黑色加载、36 callback 源码模型、入场
  weak cry、返回后才替换、期间 VAR_RESULT=12345 且 Shedinja 尚未
  生成，最终返回才发布结果。新渲染回归覆盖 BG 已暗但 OBJ 光标仍
  原色的交错 pass，以及完全黑色；旧往返/取消/HM/三招学习回归保留。
  测试 press 辅助器仅排空已选答案的返回阶段；加载输入时序测试使用
  原始 update 单步，不由该辅助器掩盖等待。
* 验证：Summary 专项 23 passed / 0 failed；firered-app 全量
  1904 passed / 0 failed / 11 ignored。网页 debug WASM 和 Linux
  debug-server 构建通过；git diff --check 通过。证据在忽略目录
  assets/recreation-evolution-summary-fade-{summary,targeted,full,web,linux}.log。
* 未完成：ROM 逐帧/像素校准、异步 DMA 额外等待、Summary 行切换的
  两 callback 重印、实际音频和浏览器交互验收，普通战斗学招自身
  的 Summary 返回/DIVE 防御；源码模型与规则回归不等于这些验收通过。
  本轮未发布远端，完整复刻仍未完成。

Summary 选择行重印与输入锁定（2026-10-08）：

* 对照 pokemon_summary_screen.c:Task_InputHandler_SelectOrForgetMove
  的输入状态 2、重印状态 3、VRAM 提交状态 4（3795-3890）。
  Up/Down 当 callback 移动 OBJ 光标，随后两 callback 只缓冲说明、
  提交窗口，不读取选择/取消/方向输入。端口新增 summary_move_refresh
  与独立 summary_detail_row，光标行不能直接替代已显示的说明行。
* 移动后旧说明或 HM 警告保持至第二 callback 提交，届时更新说明行
  并清除 HM 警告；连续按 A/B/方向不能在这两 callback 提前选择或
  跳过行。Up 到已有前一槽按原版同一 callback 的两次 SE_SELECT
  请求执行；首行向上循环第五行保持一次请求。联机队列等待暂按
  非联机路径，不据此宣称联机状态 4 完成。
* 学招、TM/HM、遗忘人与导师打开选择模式时重置说明缓存与重印状态；
  普通 Summary 不使用选择模式遗留的说明行。测试 press 辅助器会
  排空重印回调以便旧流程测试继续按完整操作执行；新时序回归直接
  用原始 update 单步，不靠该辅助器通过。
* 新回归先在 Summary 拒绝 CUT，再移动到 TACKLE：左窗像素仍保留
  HM 警告；第一次重印 callback 不改变窗口，第二次提交才更新。
  期间 A+B+Down 全部被忽略，招式与待学队列保持；下一次 A 才进入
  进化返回淡变并最终替换 TACKLE。验证光标/说明分离，而非仅断言
  内部计数器。已有三种 purpose、空槽跳过/循环与 HM 例外回归保留。
* 验证：Summary 专项 24 passed / 0 failed；firered-app 全量
  1905 passed / 0 failed / 11 ignored。网页 debug WASM 与 Linux
  debug-server 构建通过；git diff --check 通过。证据在忽略目录
  assets/recreation-summary-refresh-{targeted,full,web,linux}.log。
* 未完成：VRAM/VBlank 像素显示延迟与全部 Summary 加载/返回的 ROM
  逐帧校准、异步 DMA 等待、实际音频/浏览器交互，以及普通战斗学招
  的 DIVE 返回防御。源码 callback 与渲染回归不是完整 ROM 验收。
  本轮没有远端发布，完整复刻仍未完成。

零售 ROM 的进化 Summary 硬件帧核验（2026-10-08）：

* 新增 evolution_summary_probe.lua，用隔离 ROM 副本、内存夹具与原版
  Rare Candy 流程走 Caterpie → Metapod → HARDEN 替换。验证 CUT 拒绝、
  TACKLE 正常选择、未选槽不变，以及进化返回接受之前不写新招式。
* mGBA 探针成功退出，截图确认 HM 警告与普通说明恢复，RAM 确认
  HARDEN 最终写到 TACKLE 槽。逐帧记录和复现方法见
  docs/regression-evolution-summary-rom/notes.md 与 retail-bpre-rev0.tsv。
* 修正此前验收口径：36 次加载 callback、2 次重印 callback、1 次
  返回加载 callback 不等于硬件帧。此夹具加载跨 47 帧，重印任务状态
  跨十多帧，单次返回加载跨 5 帧；重印期间按 A 被原版忽略。
  端口按逻辑回调推进仍快于本夹具的零售 ROM，不算逐帧完成。
* 尚需跨物种/文本长度采样与回调/VBlank 映射校准，不把一个夹具的
  硬件耗时直接套成全局常数。本轮仅工具、实测记录和验收口径更新；
  未重跑未变动的 Rust 全量测试，未发布，完整复刻仍未完成。

普通战斗升级学招的八 HM 返回校验（2026-10-08）：

* 对照 battle_script_commands.c:Cmd_yesnoboxlearnmove 的返回状态 3、
  警告等待状态 5。Summary 的 IsMoveHm 只有七 HM（不含 DIVE），
  战斗返回的 IsHMMove2 有八 HM；此前 place_pending_learn 会直接
  覆盖 DIVE 并消费队列。现在写入前按八 HM 校验。
* 拒绝时保留招式、当前 PP、PP Up、known_moves 和队列，关闭 Summary
  并显示 HM 警告。打印期间输入不能选择另一槽或跳过待学招式；
  打印完成后的下一回调自动重开原来的学招选择，不额外要求 A/B。
  清理旧 notice，避免旧学招提示叠在警告上。
* 导师路径继续使用队伍菜单的七 HM 规则；MOVE MANIAC 与 TM/HM
  有独立分发，未将战斗的八 HM 限制套到它们上。进化有独立返回
  校验，原有 DIVE 防御回归保持通过。
* 新回归通过实际升级授予入口、Summary 输入、警告与重试：DIVE
  保留，随后改选 SCRATCH 才写入 EMBER，PP Up 仅清除被替换槽。
  另一回归确认导师仍可替换 DIVE 并正确发布 VAR_RESULT。
* 最新专项 4 passed / 0 failed（含现有进化 DIVE 与名称匹配的
  debug 测试）；网页 debug WASM 与 Linux debug-server 构建通过。
  已检查 assets/recreation-battle-dive-warning.png 的完整警告文字。
  最终 firered-app 全量 1907 passed / 0 failed / 11 ignored，
  记录 assets/recreation-battle-dive-final-full.log；最新专项及两平台
  构建记录 assets/recreation-battle-dive-{targeted,web,linux}.log。
  git diff --check 通过。
* 限制：当前普通升级学招队列仍由战斗结束时交给菜单处理；警告
  使用现有 Dialogue 和野外画面，尚未完成原版战斗内学招、Summary
  返回重建、淡变和硬件帧时序。数据防御与重试通过不等于这些视觉
  和回调路径完成。未发布；完整复刻仍未完成。

普通升级按等级行学习与单打活动副本同步（2026-10-08）：

* 对照 pokemon.c:MonTryLearningNewMove（2287-2312），普通升级
  与进化一样只扫描等级恰好等于当前等级的表行。Growth 的
  learn_moves_in_range 改为逐等级取 moves_at_exact_level，修复
  累积表重放导致较早未学招式重新出现、同一次多级经验奖励重复
  排队的错误。初始化招式表仍走 initial_moveset_at_level。
* 数据回归：仅有 SCRATCH 的 Charmander 6→13 只学习 7 级 EMBER
  与 13 级 METAL_CLAW，不补回 1 级 GROWL；四招满时同一奖励
  只各排队一次，继续到 18 级不会重问已拒绝的行。招式、PP Up
  保持不变。增长专项 28 passed；数据层全量 346 passed / 0 failed。
* 单打 grant_faint_exp 对空槽中新学到的招式同步活动战斗副本，
  修复只能在战斗结束后使用的问题。仅追加新槽，不刷新既有槽的
  PP 或临时 MIMIC 复制；TRANSFORM 副本不改动，永久队伍照常学习。
  新回归验证战斗未结束时 EMBER 已在活动副本，旧零 PP 和复制槽
  保持，结束结算不会把永久 GROWL 覆盖成 TWISTER。专项通过。
* 原 Shedinja 测试依赖错误行为：稀疏 Nincada 19→20 回补 14 级
  FURY_SWIPES。按原版 Nincada 无 20 级行改为断言无待学请求，
  保留原有 Ninjask/Shedinja、最终招式、身份、丝带、道具和满队伍
  验证。该专项重新通过，未为旧错误添加兼容分支。
* 最终应用全量 1908 passed / 0 failed / 11 ignored；网页 debug
  WASM 与 Linux debug-server 构建通过。证据在忽略目录
  assets/recreation-exact-level-{growth,data-full,active,evolution,
  app-final,web,linux}.log。git diff --check 通过。
* 尚未完成：满招选择目前仍排到战后；普通学会招式的独立消息/
  fanfare、逐次升级真正暂停战斗、双打活动副本同步，以及 ROM
  逐帧时序。此次修正是这些路径的前提，不证明战斗内学招完成。
  未发布；完整复刻仍未完成。

双打空槽学招、永久缓存与换位身份（2026-10-08）：

* 对照 battle_script_commands.c:Cmd_handlelearnnewmove 的左右玩家
  位置匹配和 STATUS2_TRANSFORMED 分支。grant_faint_exp 先同步
  经验领取者的永久队伍行及已消耗 PP，再按 slot_party_index 找
  当前场上位置。空槽新招式立即追加到对应活动副本，另一位不变。
* 更新 DoubleBattler.party_moves；ASSIST 候选池、PP 道具和离场
  快照读取该缓存，不能只追加 mon.moves。TRANSFORM 时仅更新
  永久缓存和 pre_transform 的升级记录，临时招式不覆盖；原有
  MIMIC 复制槽与 PP 保持。经验处理后刷新双侧 move_info。
* 新回归将队伍第 3 只放到左或右场上位置，分别验证普通/变身
  两种状态：EMBER 同步给正确位置，原零 PP 与 TWISTER 临时槽
  不变，永久 GROWL 不被替换；队伍回写和离场快照保留 EMBER，
  move_info 与活动招式数量一致。
* EXP_SHARE 后备回归验证后备学习 EMBER，两位场上宝可梦及其
  永久缓存不受影响；后备换入的 DoubleBattler 从队伍行读取新招式。
  两项新双打回归与原单打空槽回归均通过。
* 最终 firered-app 全量 1910 passed / 0 failed / 11 ignored；
  网页 debug WASM 与 Linux debug-server 构建通过。证据在忽略目录
  assets/recreation-double-free-learn-{targeted,bench,full,web,linux}.log。
  git diff --check 通过。
* 尚未完成：单双打满四招的学习请求仍排到战后；经验奖励中的
  多级升级尚未逐次暂停等待选择，普通学会招式的专属文本/音乐
  与完整 Summary 返回时序也未完成。此次修复活动副本和永久
  缓存一致性，不把它算成完整战斗内学招复刻。未发布。

单打升级满招选择接入仍在进行的战斗（2026-10-08）：

* grant_faint_exp 在每个升级统计窗口后的脚本位置插入
  Step::LearnMoveAsk，满招请求不再写入单打战后 exp_learns。
  当前行已经知道时跳过；其余请求保留 game slot 和招式，
  Battle::update 暂停，未达到胜负结果，也不交还野外脚本。
* 新 move_learning_mon / finish_move_learning 接口按 origin
  队伍身份取永久记录，选择结果写到所属队伍槽；同步可永久修改
  的活动槽，清 PP Up 并记住旧招式。MIMIC/TRANSFORM 临时槽保持。
  教会后在原脚本位置接上学会文本与 MUS_LEVEL_UP，再继续结算。
* 应用层保留 battle 并由独立菜单入口处理 Summary；学习期间
  既不驱动战斗也不驱动地图。DIVE 返回仍过八 HM 校验，在保留
  战斗背景上打印警告后重试。Summary B/第五行转停止学习 YES/NO，
  NO 回到选择，YES 才丢弃当前请求并显示未学会文本。
* 新引擎回归验证请求位于升级统计窗口之后、暂停 120 帧不推进
  battle.frame、替换只改永久槽与该槽 PP Up，临时复制/变身不覆盖。
  实际训练家战斗回归在胜负未定时打开 Summary，选择后继续原
  战斗并在最终结算保留新招式。另一实际战斗回归覆盖 DIVE 拒绝、
  自动重试、停止学习 NO/YES 与 VAR_RESULT 未提前发布。专项通过。
* 三岛剧情回归改为同时观察战斗文本和野外对话；PaxtonDefeat 的
  “We'll leave like you wanted” 按原版在战斗页面打印，不能仅在
  Dialogue 收集器中寻找。原四场战斗、退出台词、移除人物和奖励
  验证保留并通过。未用兼容分支把学招挪回战后。
* 已检查 assets/recreation-live-learn-hm.png：HM 警告保留当前
  战斗画面。截图是受控测试，debug 弱化夹具的 3000 HP 非正常
  游戏数据；这不是零售 ROM 像素校准或浏览器验收。
* 最终 firered-app 全量 1912 passed / 0 failed / 11 ignored；
  网页 debug WASM 与 Linux debug-server 构建通过。证据在忽略目录
  assets/recreation-live-learn-{check,engine,game,hm,story,
  final-full,web,linux}.log；git diff --check 通过。
* 未完成：当前直接进入 Summary，原版三段提示及删除 YES/NO
  尚未接上；POOF/忘招等成功页面、学招窗口的 battle 原版样式、
  Summary 淡变/返回重建、精确按键/音乐时序也未完成。多级 EXP
  仍在规划期整笔更新记录，菜单可能读取最终等级，必须继续改为
  逐级结算并由前一次选择决定后续行；双打满招仍走战后队列。
  本轮只证明单打暂停/选择/恢复主路径成立，不算完整战斗内学招
  或完整复刻完成。未发布。

单打满招学习的原版提示与删除确认（2026-10-08）：

* 对照 battle_message.c 的 TRYTOLEARNMOVE1/2/3 与
  STOPLEARNINGMOVE，满招请求不再直接打开 Summary。先显示
  “{mon} is trying to / learn {move}.”、
  “But, {mon} can't learn / more than four moves.”，两页各自
  等待确认；第三页打印“Delete a move to make / room for {move}?”
  后建立删除 YES/NO。确认 YES 才进入 Summary；NO/B 转停止学习确认。
* 停止学习 NO/B 回到第一段学招提示，仍保留同一请求；YES 才
  接上未学会文本并恢复战斗。停止提示包含原版 PAUSE 32 控制码。
  页面确认、有效方向移动和选择使用 SE_SELECT；方向与 A/B
  可以在同一回调处理，保持原版 YES/NO 的顺序。
* 新回归用昵称 FLAME 的真实训练家战斗：前两页各空等 400 帧
  不推进，确认只进入下一页；第三页两行文本及删除 NO 保留
  队列、招式与 battle.frame；停止学习 NO 从首段重试，最终选择
  GROWL 槽才写入 SMOKESCREEN，并保持昵称。DIVE 和取消回归保留。
* 截图检查发现最初的普通换行被 GameText 当作行内文字，导致
  删除提示被截断。新增提示、停止提示和 HM 警告改为游戏文本
  的转义换行控制码；回归直接验证 Delete 页的两行数组，已检查
  assets/recreation-live-learn-delete.png，文本完整显示。旧警告
  的文本断言同步为正确分行后的完整文字，没有保留截断行为。
* 最新专项 2 passed / 0 failed，升级战斗回归通过；最终应用全量
  1913 passed / 0 failed / 11 ignored。网页 debug WASM 与 Linux
  debug-server 构建通过；git diff --check 通过。证据在忽略目录
  assets/recreation-live-learn-intro-{targeted,game,final-full,web,linux}.log。
* 限制：仍复用 Dialogue 的字段消息框与字体打印器，YES/NO 的
  位置/材质及按键加速需按战斗窗口和 ROM 校准；Summary 淡变/
  返回重建、POOF/忘招成功页、逐级 EXP 数据更新和双打满招
  流程仍未完成。此次验证逻辑顺序和可见文字，不证明逐帧或
  像素级完整复刻。未发布。

单打学招提示改用战斗窗口（2026-10-08）：

* 对照 Cmd_yesnoboxlearnmove / Cmd_yesnoboxstoplearningmove 的
  HandleBattleWindow(23,8,29,13) 与 B_WIN_YESNO，删除与停止确认
  复用现有战斗选择窗口、原版光标资源和玩家边框。学招提示及
  HM 警告覆盖战斗 textbox_frame，使用战斗文字/阴影色，文字
  起点 (10,122)，第二行 y=138，字距 0；不再画字段消息框。
* 前两段等待确认时显示战斗红色下箭头，等待期间独立推进
  九帧相位的 0/-1/0/+1 位移，battle.frame 仍保持暂停；删除、
  停止选择及 HM 警告不会混入页末箭头。打印共享两行 revealed
  预算，未打印完不会提前绘制 YES/NO。
* 新渲染回归检查战斗底色、文字起点与两行预算、九帧箭头
  位移、右侧窗口覆盖和两行光标变化。已有真实训练家场景
  的删除/取消重试、HM 拒绝与暂停恢复回归继续通过。已目视
  检查 assets/recreation-live-learn-{delete,hm}.png：战斗框和
  两行完整文字可见。截图为调试战斗，非零误差 ROM 像素对照。
* 专项 3 passed / 0 failed；网页 debug WASM 和 Linux debug-server
  构建通过。应用全量 1914 passed / 0 failed / 11 ignored；
  git diff --check 通过。日志位于忽略目录
  assets/recreation-live-learn-window-{targeted,full,web,linux}.log。
* 限制：此次替换窗口渲染，不代表原版打印器加速、Summary
  淡变/返回重建或 ROM 逐帧校准已完成；POOF/忘招成功页、
  逐级 EXP 数据更新和双打满招仍待继续实现。未发布。

单打忘招成功与放弃页的战斗脚本（2026-10-08）：

* 对照 BattleScript_ForgotAndLearnedNewMove、LearnedNewMove 与
  sText_123Poof / PkmnForgotMove / AndEllipsis / PkmnLearnedMove /
  DidNotLearnMove，不再选择后直接显示 learned。依次打印
  “1, 2, and… … … Poof!”、昵称 forgot / 旧招式、And…、
  昵称 learned / 新招式，每页等待新 A/B 确认。
* 新战斗学招页面复用控制码打印器，Poof 开头 PAUSE 32，
  后续五段 PAUSE 15 和 SE_BALL_BOUNCE_1 按文字位置执行；
  A/B 只加速文字，不能跳过停顿或同时确认刚完成的页面。
  MUS_LEVEL_UP 移到 learned 页入口，WAIT_SE 等待学招页面
  触发且仍在播放的 SE；最终确认后才计 waitmessage 的 64 帧。
  取消学习的 did not learn 页等待确认，无成功庆祝或额外 64 帧。
* 空槽直接学会也在升级框之后插入 learned 页与庆祝音效，
  不再缺少提示。既有永久记录、PP/PP Ups 和临时复制招式
  的写入边界保持现有逻辑，仍需逐级 EXP 重构。
* 新引擎回归验证 held A 不吞首段 32 帧停顿、Poof 页空等
  600 帧不推进、球音只触发一次、庆祝仅在 learned 页开始、
  忘招/And/学会三页各自空等保持、最终确认后精确 64 次
  逻辑更新才接后续脚本；放弃页保持招式且确认立即继续。
  既有实际训练家回归验证四段成功文本在战斗完成前依次出现。
* 已目视检查 assets/recreation-live-learn-success.png，Poof
  页面使用战斗框和等待箭头；图片来自调试战斗，不是零误差
  ROM 像素/逐帧对照。专项成功页、放弃页各 1 passed，学招
  游戏专项 3 passed；应用全量 1916 passed / 0 failed / 11 ignored。
  网页 debug WASM 与 Linux debug-server 构建通过，
  git diff --check 通过。
  日志在忽略目录 assets/recreation-live-learn-success-*.log。
* 限制：此处是逻辑回调与页面/控制码顺序，不证明 VBlank/
  DMA/控制器交接逐帧相同；文字加速、WAIT_SE 对其他声音
  玩家通道的同步、Summary 淡变/重建仍需 ROM 校准。
  逐级 EXP 记录尚整笔预更新、双打满招仍在战后，完整复刻
  未完成。本轮未发布。

单打逐级 EXP 记录提交与实时学招检查（2026-10-08）：

* 移除 grant_faint_exp 对永久队伍整笔 grant_exp 的预写入。
  规划阶段仅保存各段经验的数字结果；EXP/等级/六项属性/
  亲密度在经验条落定时提交，替补无经验条时在对应奖励段
  提交。EV 随奖励段入口落到记录。升级资格在实际等级变化
  时进入演化队列，不再提前登记未来等级的演化。
* 每次升级的学招行都在升级框之后检查实时永久招式。已会的
  跳过，有空槽才即时填入；满槽才暂停并请求 Summary。
  后续经验段只提交数字，不覆盖先前选择写入的招式/PP/历史。
  普通游戏同步当前等级、HP 与全部战斗属性；保留 debug_weaken
  工具显式提高的战斗属性，避免测试工具篡改正常游戏规则。
* 新连续升级回归：PIDGEY 从 4 级接受多级奖励，5 级学
  SAND_ATTACK 时忘掉 GUST，9 级重新收到 GUST 提示，13 级
  放弃 QUICK_ATTACK，19 级学 WHIRLWIND。各次暂停验证当前
  等级、恰好该等级阈值的 EXP、永久和战斗属性，空等 120 次
  更新不推进；最终数字奖励完整、招式选择仍保留，18 级以前
  未提前登记 PIDGEOTTO 演化。
* 同一回合可以预排多次击倒奖励，新增待提交数字记录防止
  后一笔从旧 EXP 开始并覆盖前一笔。撒菱真实回归分别验证
  有幸存敌人、队列全部倒下两条路径：两笔奖励在各自演出
  完成后累加，分别在出场/胜利前完成，规划时队伍保持原值。
* 旧“文字显示时已得到全部经验”的断言改为先证明尚未提交，
  再推进到经验条和升级/学招完成，验证得到精确奖励。
  败战保留已获得经验验证等待前一奖励流程完成后再进入败战。
  经验条像素回归驱动新增学会页确认，不删除原有像素断言。
* 发奖资格使用出场宝可梦实际战斗 HP 和持有物，而非过期
  队伍副本；新回归验证倒下的参加者不获得 EXP/EV，活着的
  EXP SHARE 替补仍获得正确半份奖励和 EV。
* 专项：原经验条 5 项、连续升级、撒菱累计、经验条跨级、
  战内发奖与败战保留、空槽学习及倒下参加者资格回归通过。
  最终应用全量 1918 passed / 0 failed / 11 ignored，网页
  debug WASM 与 Linux debug-server 构建通过，git diff --check
  通过；日志在忽略目录 assets/recreation-exp-commit-*.log，
  最终完整结果以 final-{full,web,linux}.log 为准。
* 限制：此轮改正单打数据写入阶段和选择对后续行的影响。
  经验条回归沿用已有 ROM 画面/帧数基线，并非新增硬件逐帧
  采样；替补 controller 交接、Summary 淡变和重建仍需校准。
  双打仍整笔授予并战后处理满招请求；完整复刻尚未完成。
  未发布。

双打满招请求接入当前战斗的选择与返回（2026-10-08）：

* 双打 grant_faint_exp 的满招请求不再写入 exp_learns 战后
  队列；在对应升级消息后建立当前分辨页事件。翻到该事件
  时保存收件人队伍索引及招式，暂停 update_ui 的消息和画面
  时钟。外层复用已有三段提示、Delete YES/NO、Summary、
  DIVE/HM 拒绝与停止/重试确认；双打会话保持存在，脚本
  VAR_RESULT 和结算回调继续等待会话关闭。
* 确认写入永久队伍与 PP/PP Ups/忘招历史；按 slot_party_index
  定位实际收件人。同步 party_moves 缓存与 pre_transform，
  仅在非 TRANSFORM 且该槽仍是原招式时更新临时战斗槽，
  不覆盖 MIMIC 拷贝或伙伴的招式。选择后刷新 move_info。
* 在原消息位置插入 Poof / forgot / And / learned，或未学会
  页；复用控制码打印器，逐页确认、停顿、球音、学会庆祝
  与确认后 64 次逻辑更新等待。双打成功页使用战斗框、
  逐字显示和红色等待箭头，之后继续已有消息队列。
* 引擎回归覆盖左右位置、右侧 MIMIC/TRANSFORM、EXP SHARE
  替补五种收件人情况，暂停 120 次更新、DIVE 拒绝、永久
  数据/缓存与临时槽写入边界、成功页完整可达。游戏回归从
  双打入场开始，经实际两次攻击取得经验，验证 HM 重试、
  取消重试、右侧 Summary 选择和结束后无重复战后学招。
  结束前 VAR_RESULT 保持 12345，会话结束后才变为获胜 1。
* 专项各 1 passed；已目视检查忽略目录
  assets/recreation-double-learn-success.png。初次截图的回归
  跳过了入场导致血条尚未滑入，驱动改为完成入场并等待
  血条稳定后才攻击，最新该专项 1 passed，已重新生成和检查。
  应用全量 1920 passed / 0 failed / 11 ignored，网页 debug WASM
  与 Linux debug-server 构建通过，git diff --check 通过。
  日志在 assets/recreation-double-learn-*.log。
* 限制：双打仍预计算整回合动作并整笔更新 EXP/最终等级；
  这里暂停的是消息队列和选择交接，不能声称后续动作尚未
  发生或学招能影响同回合剩余动作。多级 EXP、逐级升级框、
  实时扫描后续学招行和剩余动作恢复仍需重构；Summary
  淡变/重建及 ROM 帧数校准也未完成。完整复刻未完成，未发布。

双打学招后恢复尚未执行的回合动作（2026-10-08）：

* resolve_turn 保存四个原动作、排序结果及下一动作位置。
  移动/物品/换入撒菱产生满招请求后，在该动作与 faint_pass
  完成处停止；未执行动作不再预先发生。学招和成功页完成，
  且前段消息被确认后，继续同一排序与位置，最后才执行
  原有 residual 链和回合计数。UI 不重新选择 AI 或重建排序。
* check_teams_lost 在学招事件/页面运行时延迟；返回续行前
  检查已经完成的击倒。最后敌人倒下时，先完成学习或放弃，
  再生成获胜页；不执行剩余玩家招式，也不运行回合末效果。
  没有动作续行的消息收尾同样重新检查胜负，防止遗漏结算。
* 对照 VARIOUS_UPDATE_CHOICE_MOVE_ON_LVL_UP（commands.c:6097）
  仅在收件人的 learned 页完成后清除不再存在的 CHOICE BAND
  锁定，其他玩家槽与有效锁定保持。该命令不负责重新选择
  已排入的动作。
* 进一步核对 HandleAction_UseMove（battle_main.c:3980-4019）：
  实际执行重新读取选定槽位，不能假设此前选定的招式 ID
  永久不变。保存选定位置，非连续技/充能/充电锁定动作在
  执行时读取当前槽；替换后重取目标，保持原行动顺序。
  新回归同时验证保留 EMBER 槽时执行 EMBER、PP 7→6；
  替换该槽时执行 SMOKESCREEN、PP 20→19，敌人不受到
  EMBER 伤害，而不是错误地执行旧招式或不扣 PP。
* 动作暂停回归验证后续敌人 HP=1000、待用 PP=7、RNG 调用
  数、reflect 计时=2、turn=0 和排序在选择期间保持；恢复后
  该动作才发生，原排序保持，reflect→1、turn→1。
  最后敌人回归用 ROCK_SLIDE 同时击倒两敌，选择放弃新招，
  验证学招前 outcome 未确定、结束后 Won、剩余 EMBER 的
  PP 仍为 7，reflect/turn 不推进。实际游戏回归也验证第二敌
  在选择期间仍为 1 HP，右侧 EMBER 尚未使用。
* 动作暂停、最后敌人、游戏交接专项各 1 passed。最终应用
  全量 1922 passed / 0 failed / 11 ignored；网页 debug WASM 与
  Linux debug-server 构建通过，git diff --check 通过。日志在
  忽略目录 assets/recreation-double-resume-*.log，最终完整验证
  以 final-{full,web,linux}.log 为准。
* 限制：此轮增加的是动作间的学招交接，不是完整帧级动作
  演出管线；没有学招的阶段仍批量演算。双打 EXP 仍整笔
  授予、五项战斗属性刷新和逐级统计/学招扫描待继续修正。
  residual 链内部的逐效果交接、ENCORE 被替换和特殊目标
  的完整重取规则及 ROM 帧数校准仍需验证。完整复刻未完成。
  未发布。

双打升级刷新战斗能力与经验音效分支（2026-10-08）：

* 对照原版 Cmd_getexp 的升级刷新分支（battle_script_commands.c:
  3319-3355），当前参战收件人在升级后复制永久记录的等级、
  HP、最大 HP、攻击、防御、速度和特攻，左侧同时复制特防。
  以 BPRE rev0 为目标保留原版右侧遗漏特防的行为，不能套用
  decomp 的 BUGFIX 分支。此前五项数值都未刷新，导致升级后
  后续招式继续使用旧能力。
* TRANSFORM 不阻止原版的数值刷新，但临时招式、属性、能力
  阶段和状态保持；非升级 EXP 不刷新战斗能力。永久招式缓存
  和变身前记录仍沿用已有的同步流程，不替换临时招式。
* 对照 Task_GiveExpToMon（battle_controller_player.c:1028-1088），
  双打全部绕过经验条，只在单打经验条分支播放 SE_EXP。
  删除双打整笔奖励时额外发出的经验条音效；升级 fanfare 保留。
* 新增实际 grant_faint_exp 回归，交叉覆盖左右站位、变身与
  是否升级（8 种组合），检查能力数值、右侧特防、HP 增量、
  EXP、临时招式/属性、阶段/中毒、非收件人状态及音效请求。
* 最终代码应用全量测试 1923 passed / 0 failed / 11 ignored；
  Web debug WASM 和 Linux debug-server 构建通过，git diff --check
  通过。忽略目录 assets/recreation-double-stat-final-{full,web,linux}.log
  保存对应结果；本轮没有宣称浏览器演出或 ROM 帧级对照完成。
* 限制：数值仍整笔提前授予；逐级 EXP 提交、逐级统计框、
  动态后续学招扫描、升级闪光/音效与消息精确时序仍未完成。
  本轮不表示完整双打结算或完整游戏复刻已完成；未发布。

双打逐级 EXP、统计框与实时学招扫描（2026-10-08）：

* 替换 grant_faint_exp 的整笔即时写入：击倒时仅计算收件人
  与奖励并排队 EXP 字幕/控制器事件。奖励字幕确认后按下个
  等级门槛提交 EXP，升级重算能力并刷新实际参战收件人，
  显示 grew to / LV. X!；确认统计框及该等级的学招后，剩余
  EXP 再走下一次控制器。不走经验条，保留 BPRE rev0 右侧
  特防遗漏。入队之前同步当前 HP/持有物，避免按过期记录
  判断经验资格、学习装置及 MACHO BRACE。
* 复用单打原版 LevelUpBox 的资源和渲染，两次新的 A/B 按键
  依次确认能力增量/当前能力。框内停留不提交剩余 EXP，
  不运行后续动作、回合末效果或提前确定胜负。所有 EXP
  控制器事件都暂停动作续行，不只满招请求；仍沿用保存的
  动作、排序及下一动作位置。
* 每次升级只插入该等级招式候选，到达候选事件时检查当时
  的永久招式表：已会则跳过，有空槽则以基础 PP/零 PP Up
  学会并显示 native learned 页，满槽进入现有选择/放弃流程。
  更新永久缓存及变身前记录，MIMIC/TRANSFORM 临时槽保护
  保持。先遗忘未来等级招式后，到那个等级会重新提出请求，
  不再使用整笔奖励开始时的静态 asks 列表。
* EV 每个收件人每次击倒只授予一次；剩余 EXP 分段不重复
  发 EV。到等级 100 截断本笔剩余量，并跳过后来排入的
  奖励控制器及其字幕，避免超出经验上限或再获 EV。
  分配份数仍按原版包括活着的 100 级参与者/学习装置持有者，
  不因该收件人不再拿 EXP 而错误增加其他人的份额。
* 连续三笔 BLISSEY 奖励回归覆盖左/右/后备收件人，验证
  入队时 EXP/等级/EV 未改变、逐级两页框、框内 EXP/RNG
  停止、19 级学 SMOKESCREEN 时遗忘 SCARY FACE、25 级
  再次提出 SCARY FACE、最终累计 EXP/EV/能力与预期一致。
  等级上限回归验证 99→100 只有一组框、后续奖励不超限。
  原有能力刷新、免费学招、回合动作、胜利、塔和撒菱替补
  回归改为先完成实际 EXP 交接，再检查后续状态；没有引入
  测试专用的即时结算分支。
* 渲染快照 assets/double-level-page-{1,2}.png 已目视检查，
  窗口、增量/当前能力值、原版字体及升级字幕可见。截图由
  实际双打控制器专项产生，不代表完整浏览器操作或 ROM
  帧级对照。
* 最终应用全量 1925 passed / 0 failed / 11 ignored；Web debug
  WASM、Linux debug-server 构建及 git diff --check 通过。
  assets/recreation-double-exp-final2-{full,web,linux}.log 为最终
  代码的验证日志；pages.log 与 cap.log 为画面/等级上限专项。
* 限制：双打一般消息仍即时展示；升级闪光、消息/统计框
  的进入时序和 fanfare 帧数需要继续对照。residual 链及
  撒菱连续替补内部仍批量执行，未获得逐效果暂停控制器。
  完整游戏复刻未完成，未发布。
* 后续核对点：原版 Cmd_getexp case 0（commands.c:3128-3135）
  对 TRAINER_TOWER/BATTLE_TOWER 等战斗完全禁用 EXP；当前
  双打奖励入口还未携带该类型门禁，需继续修正并回归塔内
  永久记录（EXP/EV/等级/招式）不变化。

训练家塔单打/双打禁用经验与 EV（2026-10-08）：

* 对照 Cmd_getexp case 0（battle_script_commands.c:3128-3135）：
  BATTLE_TYPE_TRAINER_TOWER 在奖励入口整体跳过，不能仅在
  战斗结束时丢弃学招/进化；否则塔内仍会升级、加 EV 和改变
  当前战斗能力。此前两个引擎缺少这一门禁。
* 单打 Battle 和 DoubleBattle 增加显式 grants_exp 会话开关，
  默认普通战斗开启。start_tower_battle 按挑战类型创建单打/
  双打会话时关闭，两个 grant_faint_exp 在分配或计划奖励前
  返回。淘汰赛经相同单打入口，因此每个连续对手都关闭。
  这不是按名字或 TOWER_ 前缀推断的经验规则；类型由开战
  入口明确传入。击倒、剩余动作、胜负和楼层脚本仍运行。
* 扩展实际地图触发脚本回归：单打、双打、淘汰赛都把主力
  放在下一等级门槛前 1 点，并携带满招/接近 19 级的后备
  CHARMANDER（EXP_SHARE）。通关后比较整队 species/level/
  EXP/EV/friendship/招式名/PP Up；战斗造成的 HP、状态与 PP
  消耗不作为禁用成长的判断依据。双打还检查没有 EXP 字幕、
  满招请求银行或进化银行；三种挑战仍正常计入楼层通关。
* 最终全量 1925 passed / 0 failed / 11 ignored；Web debug WASM、
  Linux debug-server 构建及 git diff --check 通过。忽略目录
  assets/recreation-tower-exp-{full,web,linux}.log 保存结果。
* 下一核对点：原版 Cmd_tryswapitems（commands.c:8801）对
  TRAINER_TOWER 禁止双方 TRICK，不能仅复用普通训练家战斗
  中禁止敌方换物的规则；需继续核对塔内持有物不被交换。
* 完整复刻仍未完成：此轮修正奖励门禁，不代表训练家塔的
  全部战斗类型规则、奖励/AI/演出已对照完毕。未发布。

TRICK 的训练家塔/敌方门禁与 PP、Choice 锁定（2026-10-08）：

* 对照 Cmd_tryswapitems（battle_script_commands.c:8801-8808）：
  TRAINER_TOWER 禁止双方交换；普通本地战斗的敌方也不得
  主动使用 TRICK 换物。两个引擎此前都允许塔内交换，且
  都允许普通敌方交换。新增 trick_allowed 会话规则，由
  start_tower_battle 对单打/双打明确关闭；普通会话默认允许
  玩家使用，敌方仍在命令入口失败。没有按显示名字猜类型。
* 单打 TRICK 分支补上 ppreduce，成功与命令失败都消费 PP，
  复用现有带 PRESSURE/永久槽同步的扣 PP 函数；失败只输出
  attackstring/But it failed，不安排 attackanimation。双打
  沿用动作前已有的 PP 消耗，门禁失败不更改任何持有物。
* 对照命令成功分支（commands.c:8861-8865），交换后清空
  双方 choicedMove。单打、双打都只在成功交换时清除；塔内
  或普通敌方失败保留有效 CHOICE BAND 锁定。
* 新增引擎实际行动回归：单打 allowed×行动方 4 种组合；
  双打 allowed×行动方×左右站位 8 种组合。检查双方物品、
  PP 消耗、失败消息、选择锁定；单打还检查失败不出现
  TRICK 的 Attack 演出步骤。训练家塔实际楼层脚本回归也
  检查单打、双打和每个淘汰赛会话都关闭该规则。
* 最终全量 1927 passed / 0 failed / 11 ignored；Web debug WASM、
  Linux debug-server 构建及 git diff --check 通过。日志在忽略
  目录 assets/recreation-tower-trick-{target,full,web,linux}.log。
* 限制：此轮对应 tryswapitems 的战斗类型门禁及上述状态；
  完整 TRICK 效果仍需修正目标侧 STICKY HOLD、邮件/ENIGMA
  禁止交换、KNOCK OFF 按永久队伍槽的标记、替身/命中检查、
  原版交换后文字和 changedItems 提交时序。联机等未实现
  战斗类型的交换例外也尚未接入。完整复刻未完成，未发布。

TRICK 的共享持有物/目标特性判定（2026-10-08）：

* 对照 Cmd_tryswapitems（commands.c:8826-8844）：双方无物品、
  任一方 ENIGMA BERRY、任一方邮件先进入普通失败；其后只
  检查目标 STICKY HOLD。此前单打把使用者的 STICKY HOLD
  也视为阻止条件，双打则直接交换，漏掉全部这些条件。
* 数据层增加 trick_item_check，两个引擎共用其 Allowed /
  Failed / StickyHold 结果。邮件通过原版 ORANGE MAIL 到
  RETRO MAIL 的 12 项表判断，不用名字后缀近似。战斗类型
  门禁仍先于持有物/特性检查；Knock Off 标记尚待补齐。
* STICKY HOLD 进入原版 STRINGID_PKMNSXMADEYINEFFECTIVE
  的两行消息（目标名与特性 / made TRICK ineffective!），
  不再用 But it failed 代替。单打失败不安排 TRICK 攻击动画，
  双打不改变物品；双方无物品或邮件等先失败时不误报特性。
* 数据专项验证全部 12 种邮件和 ENIGMA BERRY，分别置于
  使用者/目标（26 种），并让目标具有 STICKY HOLD 检查判定
  优先级；另验证使用者特性不阻止、目标特性阻止和双空失败。
  单打行动专项覆盖 9 种组合；双打交叉左右使用者及敌人/伙伴
  目标，共 36 种，验证结果、物品、PP 与两种失败文本。
  此轮 TRICK 应用专项 5 passed，数据专项 1 passed。
* 最终全量应用 1929 passed / 0 failed / 11 ignored，数据层
  347 passed / 0 failed；Web debug WASM 与 Linux debug-server
  构建、git diff --check 通过。日志在忽略目录
  assets/recreation-trick-items-{target,data,data-full,full,web,linux}.log。
* 限制：替身/命中检查、KNOCK OFF 的永久队伍槽标记、能力
  发动记录、交换成功文本与 changedItems 提交时序仍待校准。
  本轮不代表 TRICK 完整帧级流程或完整游戏复刻已经完成。
  未发布。

TRICK 替身/保护/命中与随机数顺序（2026-10-08）：

* 对照 BattleScript_EffectTrick（battle_scripts_1.s:2326-2335）：
  attackcanceler/attackstring/ppreduce 后先检查目标替身，再进入
  accuracycheck，最后才进入 tryswapitems。之前单打、双打均
  在 TRICK 特殊分支绕过替身/命中，双打还在选取目标和命中
  前提前拒绝塔内/敌方 TRICK，导致后续 RNG 流错位。
* 两个引擎现在按上述顺序执行：替身输出普通失败；保护输出
  protected itself；普通失手输出原版 attack missed 两行，
  不交换物品、仍扣 PP。替身/保护、已有锁定命中状态不花
  普通命中随机数；没有这些早退时，即使之后会被塔内或
  敌方门禁阻止，也先花一次命中随机数。单打保留现有玩家
  半无敌状态的早退和锁定优先关系。
* 数据层共享 TRICK 的原版 100 命中/Normal 类型计算：能力
  阶段合并后截断，FORESIGHT 忽略目标闪避，COMPOUND EYES、
  SAND VEIL、HUSTLE、BRIGHT POWDER/LAX INCENSE 各自依次
  整数截断。HUSTLE 按物理类型判断，TRICK 的 0 威力不会
  豁免；不是合并百分比一次乘法，避免 33→42→33 被算成 34。
* 新增单打 32 个 seed 下的普通、替身、塔内与锁定对照，
  验证调用数相差恰好一、已知 33% 阈值命中/失手、物品/PP
  与失手文本；另通过实际敌方 PROTECT 的优先级行动检查
  失败无 TRICK 攻击动画。双打交叉 32 seeds、敌人/伙伴、
  普通/替身/保护/锁定、允许/塔内，共 512 次实际行动，检查
  RNG 调用数、物品、PP 与失败文本。应用 TRICK 专项 7 passed，
  数据专项 2 passed。
* 最终全量应用 1931 passed / 0 failed / 11 ignored，数据层
  348 passed / 0 failed；Web debug WASM、Linux debug-server 构建
  和 git diff --check 通过。日志在忽略目录
  assets/recreation-trick-accuracy-{target,data,data-full,full,web,linux}.log。
* 限制：双打 LOCK_ON 仍是现有使用者计时状态，需要后续
  改成绑定原目标的标记；双打及敌方单打 FLY/DIG/DIVE 状态
  管线仍未补齐，本轮不伪造其半无敌记录。自定义 ENIGMA 的
  闪避 holdEffect、KNOCK OFF 队伍槽标记、能力记录、交换
  成功文本及 changedItems/演出时序仍需继续完成。完整游戏
  复刻未完成，未发布。

双打 LOCK_ON / MIND_READER 的目标、使用者与换人生命周期（2026-10-08）：

* 对照 Cmd_setalwayshitflag（battle_script_commands.c:7758）：
  两回合必中标记存于目标，battlerWithSureHit 记录使用者。
  双打此前存于使用者，导致切换攻击目标仍必中，并漏掉目标
  换人和原使用者换人后的清理。现在每个目标独立存计时器与
  使用者 side/slot；只有原使用者攻击该目标才跳过命中随机数。
  伤害和已有状态招式命中入口均改用目标绑定判定。
* 对照 BattleScript_EffectLockOn：LOCK_ON / MIND_READER 本身
  先检查替身、保护、命中，再写入标记。与 TRICK 共用固定
  Normal / 100 accuracy 的 normal_status_accuracy；失败不覆盖
  其他使用者已有的标记，仍扣 PP。计时在目标回合末递减，
  攻击命中不消耗计时次数，到零清除使用者记录。
* 对照 SwitchInClearSetData（battle_main.c:2330-2390）：统一
  11 处生产换入入口。普通换人清除离场使用者在其他目标上
  的标记，换入目标也不继承旧标记。接棒保留自身作为目标的
  标记及使用者，并把离场使用者施加于对方的标记恢复到 2；
  同侧目标的计时不延长。该变更仅补齐必中标记的接棒规则，
  接棒的其余状态传递与玩家选择接收者仍需单独完善。
* 新增 3 项回归：双方左右使用者与原目标/其他目标/伙伴的
  随机数消费和标记独立性；实际强制换人和接棒的清理、保留
  与对方计时延长；16 seeds × 普通/替身/保护的旧标记保留、
  PP 和 33% 命中判定。两个旧夹具改为先成功锁定再升闪避，
  或在建立最终目标后写入目标标记，移除攻击者全局必中假设。
* 全量应用 1934 passed / 0 failed / 11 ignored，数据层
  348 passed / 0 failed；补充双方左右槽位后 LOCK_ON 专项
  5 passed / 0 failed。Web debug WASM、Linux debug-server 构建
  与 git diff --check 通过。日志位于忽略目录
  assets/recreation-lock-target-{full,data-full,sides,web,linux}.log。
* 限制：双打及敌方单打 FLY/DIG/DIVE 半无敌状态管线仍待
  完成，不能用本轮必中修正证明其流程正确；其他状态招式的
  完整原版命中/保护流程仍待逐项校准。TRICK 的 KNOCK_OFF
  队伍槽标记、能力记录、自定义 ENIGMA holdEffect、交换
  成功文本和 changedItems/演出时序仍未完成。完整复刻未完成，
  未发布。

双打接棒的状态传递与寄生种子接收者槽位（2026-10-08）：

* 对照 SwitchInClearSetData 的 status2/status3 保留掩码与
  DisableStruct 拷贝：除上一轮必中标记外，接棒现在还保留
  能力等级、混乱计数、聚气、替身 HP、逃跑禁止、诅咒、
  寄生种子及来源、灭亡之歌计时、扎根、玩泥巴和玩水。
  普通换入仍清除这些状态；噩梦、束缚、充电、哈欠、识破、
  变圆、蓄力、挑衅、着迷和 Choice 锁不随接棒保留。
* 传递移入 install_battler，发生在撒菱和入场能力之前。
  先前 execute_action 在整个换入链完成后才复制能力等级，
  接收者若被撒菱击倒，会把等级错误赋给后续替补。现在只
  对最初接收者传递；后续普通替补不继承（原版
  FaintClearSetData:2433 也在倒下时清除等级和挥发状态）。
* 对照 STATUS3_LEECHSEED_BATTLER 和 ENDTURN_LEECH_SEED
  （battle_util.c:789-804）：来源改存于每个受种目标的
  seeded_by，不再在播种者身上只保留最后一个 leech_target。
  多个目标可各自向同一槽位吸血；播种者换人后该槽位的
  替补接收治疗，倒下的接收者仍不吸血。受种目标接棒保留
  来源，普通换人清除，来源无需依赖播种者旧实例。
* 新增 3 项回归：双方左右槽位 × 接棒/普通换入的保留与
  清除掩码（8 次换入）；双方左右播种者对两个实际目标播种
  后换入的治疗与扣血（8 次播种）；实际 BATON_PASS 行动的
  接收者撒菱倒下后能力等级清理。原寄生种子夹具迁移为原版
  目标侧来源表示，没有额外兼容分支。接棒专项 6 passed，
  寄生种子专项 8 passed；之后加入的撒菱回归由全量测试覆盖。
* 全量应用 1937 passed / 0 failed / 11 ignored；Web debug
  WASM、Linux debug-server 构建和 git diff --check 通过。
  日志位于忽略目录 assets/recreation-baton-state-
  {target,seed,full,web,linux}.log。此轮没有改动数据层逻辑。
* 限制：玩家接棒目前仍自动选择首个可用接收者，需要补齐
  原版队伍选择和行动暂停；逃跑禁止、束缚、着迷仍缺完整
  来源追踪与离场清理，本轮只保留既有逃跑禁止标记，不能
  宣称其生命周期完整。寄生种子施放的保护/替身/命中流程、
  快速旋转清除和演出时序仍待校准。完整复刻未完成，未发布。

双打逃跑禁止、束缚与着迷的来源和离场清理（2026-10-08）：

* 对照 SwitchInClearSetData / FaintClearSetData：双打新增
  trapped_by、bound_by、infatuated_by，分别在 MEAN_LOOK、
  束缚效果、ATTRACT / CUTE_CHARM 成功时记录实际施加者槽位。
  普通换人和倒下解除该施加者造成的逃跑禁止；接棒保留。
  束缚与着迷在施加者所有离场方式下均解除，伙伴施加的
  状态不受影响。接棒也保留受困目标的 trapped_by。
* 11 处统一换入入口调用来源清理，另在 faint_pass 和撒菱
  倒下入口清理，避免等到下回合替补才解除来源状态。黑色
  目光按实际选定的 side/slot 写入，修正伙伴目标被误写到
  对方的问题；重复施放失败并保留原来源。ATTRACT 不覆盖
  已有着迷来源，并拒绝 OBLIVIOUS；莓果解除着迷时清来源。
* 对照 MOVE_EFFECT_WRAP（commands.c:2482-2494）和
  ENDTURN_WRAP（battle_util.c:872-903）：初始内部计数改为
  3..6，回合末先减再伤害，对应 2..5 次伤害和最终解除。
  删除特殊招式分支的第二次束缚设置，避免重复计时随机数。
  已束缚目标仍消耗效果判定随机数，但不重掷持续时间，
  不覆盖原来源/招式。SHIELD_DUST 只拦截效果编号 <= 9，
  不阻止 WRAP（13）。解除及替身解除束缚时清理关联字段。
* 新增两项回归：双方左右施加者 × 普通换人/接棒/倒下，
  通过实际 MEAN_LOOK / ATTRACT 记录来源，检查伙伴标记
  不被清除和重复 MEAN_LOOK 不改变原来源（12 种离场）；
  32 seeds 的实际 WRAP，覆盖 3..6 计数、鳞粉、重复命中
  少一次持续时间随机数、原来源保留、残血扣除和到期清理。
  来源专项 5 passed（含 3 项既有来源回归）；随后增加的
  MEAN_LOOK 重复施放断言由最终全量测试覆盖。
* 最终全量应用 1939 passed / 0 failed / 11 ignored，Web
  debug WASM、Linux debug-server 构建和 git diff --check 通过。
  日志在忽略目录 assets/recreation-trap-source-
  {initial,target,full,web,linux}.log。未修改数据层逻辑。
* 限制：黑色目光/着迷仍缺完整原版替身、保护、命中与
  特性消息/记录流程；倒下清理沿用当前行动末 faint_pass
  时序，不能据此证明原版逐帧 faint controller 对齐。双打
  接棒的接收者选择与暂停、快速旋转清除流程、半无敌状态
  和其它尚记载的项目仍待完成。完整复刻未完成，未发布。

单打/双打 RAPID_SPIN 的清除对象和命中边界（2026-10-08）：

* 对照 BattleScript_EffectRapidSpin（scripts_1.s:1711）的
  MOVE_EFFECT_RAPIDSPIN | AFFECTS_USER | CERTAIN，以及
  Cmd_rapidspinfree（commands.c:8435-8472）：命中后依次解除
  使用者束缚、寄生种子、己方撒菱，每项一条消息。此前
  单打误清己方 REFLECT / LIGHT_SCREEN、未清撒菱，双打
  则没有 RAPID_SPIN 清除分支。现在两个引擎均按原版对象
  清除，保留墙、逃跑禁止、诅咒和其他成员的状态。
* 单打按既有撒菱字段方向清除：玩家使用清 enemy_spikes，
  敌人使用清 player_spikes（字段指铺设者，非受害侧）。
  双打用使用者所在侧索引清 spikes；并清 bound_by、
  wrap_move、seeded_by，避免残留来源关联。清除消息沿用
  STRINGID_PKMNGOTFREE / PKMNSHEDLEECHSEED /
  PKMNBLEWAWAYSPIKES 的两行文本和顺序。
* MISS、PROTECT、Ghost 免疫不触发；替身吸收伤害仍触发
  使用者清除，目标倒下也不阻止。双打在替身返回路径和
  普通命中路径接入；普通路径位于目标倒下与接触特性之前，
  对齐 EffectHit 的 seteffectwithchance → tryfaintmon → moveend。
  CERTAIN 的使用者效果不额外消耗效果概率随机数。
* 新增两个回归：单打双方 × 普通/免疫/替身/保护（8 次实际
  回合），检查撒菱侧别、束缚/寄生种子和双墙；双打双方左右
  × 普通/替身/免疫/保护/失手/击倒（24 次实际行动），检查
  来源清理、PP、伙伴状态、双方撒菱、墙、逃跑禁止、诅咒，
  三条消息顺序和击倒前清除消息。旧“快速旋转清墙”断言改成
  保留 REFLECT，移除与原版矛盾的测试预期。
* 专项 3 passed；消息与倒下顺序修正后的最终全量应用
  1941 passed / 0 failed / 11 ignored。Web debug WASM、Linux
  debug-server 构建和 git diff --check 通过。最终日志在忽略
  目录 assets/recreation-rapid-spin-final-{full,web,linux}.log，
  专项为 assets/recreation-rapid-spin-target.log。未改数据层逻辑。
* 限制：单打沿用现有计划回合/消息队列，接触特性与效果
  计划的整体时序仍需另行校准；快速旋转动画、释放束缚的
  文本前缀和各页等待帧数尚无新增 ROM 逐帧验证。双打接棒
  接收者选择、半无敌招式和其余台账项目仍未完成。完整复刻
  未完成，未发布。

MEAN_LOOK / SPIDER_WEB / BLOCK 的 NO_ACC_CALC 与失败门禁（2026-10-08）：

* 对照 BattleScript_EffectMeanLook（scripts_1.s:1440-1453）：
  attackstring/ppreduce 后 accuracycheck NO_ACC_CALC，随后
  依次检查已有 ESCAPE_PREVENTION、SUBSTITUTE，成功才动画
  和设置来源。其列出的 100 accuracy 不意味着普通命中判定。
  Cmd_accuracycheck（commands.c:1020-1029）的 NO_ACC_CALC
  不消耗普通命中随机数、不受命中/闪避等级或粉末影响。
* 单打提前走独立脚本分支，删除原先 move_hits / next(100)
  判定；失败仍扣 PP，已有逃跑禁止不重设，替身阻止施放。
  对既有玩家半无敌状态先失败，即使已有 LOCK_ON 标记也不
  豁免（NO_ACC_CALC 不同于 NO_ACC_CALC_CHECK_LOCK_ON）。
  然后检查保护，再检查已有禁止/替身；保护使用原版两行
  protected itself，其他门禁 But it failed，无成功攻击动画。
* 双打补保护、替身检查，保持原版保护优先于重复/替身失败，
  成功才写 trapped_by，且不走普通准确率计算。两引擎成功
  文本改为 STRINGID_TARGETCANTESCAPENOW 的两行
  “目标 can't / escape now!”。三种同效果招式共用同一路径，
  SPIDER_WEB 的 Bug 类型不会误套 Normal 准确率修正。
* 新增两个回归：双打双方左右使用者 × 敌人/伙伴目标 ×
  三种招式 × 普通/替身/保护/保护加替身/重复/保护加重复，
  共 144 次实际行动，验证 RNG 调用不增加、PP、原来源保留
  与失败优先级；单打双方 × 三种招式 × 普通/替身/重复/
  保护/保护加重复与替身 × 8 seeds，共 240 次实际回合，
  验证低命中/高闪避仍成功、替身/保护失败、重复状态保留和
  扣 PP。初次专项 4 passed，扩展保护组合后由全量验证。
* 最终全量应用 1943 passed / 0 failed / 11 ignored，Web
  debug WASM、Linux debug-server 构建和 git diff --check 通过。
  日志在忽略目录 assets/recreation-mean-look-
  {initial,target,full,web,linux}.log。此轮未改数据层逻辑。
* 限制：双打及敌方单打 FLY/DIG/DIVE 半无敌状态管线尚未
  补齐，本轮无法证明 NO_ACC_CALC 对这些目标的交互完整。
  MAGIC_COAT 的完整控制器/演出、原版文本前缀及动画等待
  帧数仍需逐帧校准；接棒接收者选择与其余台账项目仍待
  完成。完整复刻未完成，未发布。

ATTRACT 的命中/特性顺序和单打着迷生命周期（2026-10-08）：

* 对照 BattleScript_EffectAttract（scripts_1.s:1641-1651）：
  attackstring/ppreduce 后 ACC_CURR_MOVE，再 tryinfatuating，
  成功才动画。此脚本没有替身门禁，不能复用 TRICK /
  LOCK_ON 的先检查替身流程。单打此前在命中之前检查迟钝，
  双打则直接按性别写入状态，未检查命中和保护。
* 两引擎现在先保护、锁定/既有半无敌、普通命中计算，再
  检查 OBLIVIOUS，最后性别和已有着迷。普通命中使用固定
  Normal / 100 的共享计算，包括等级、HUSTLE、SAND_VEIL、
  粉末等逐次整数截断。普通失败仍花一次命中随机数；保护
  或正确使用者的 LOCK_ON 命中不花普通命中随机数。失手
  不显示迟钝提示，不覆盖着迷来源，失败仍扣 PP。
* ATTRACT 穿过目标替身但不损伤替身。OBLIVIOUS 成功阻止
  时使用 STRINGID_PKMNPREVENTSROMANCEWITH 的两行
  “目标's OBLIVIOUS / prevents romance!”；成功使用
  STRINGID_PKMNFELLINLOVE 的“目标 / fell in love!”。
  单打不再用 Confusion(0) 的状态消息代理着迷，不在失败
  的迟钝/性别/重复分支安排攻击动画。
* 对照 STATUS2_INFATUATED_WITH 和 CANCELLER_INFATUATION：
  着迷是来源标记，没有持续时间计数。单打 player_love /
  enemy_love 改为非零状态标记，删除回合末倒计时；ATTRACT
  与 CUTE_CHARM 成功不再掷 2..5 回合随机数。换人和 Mental
  Herb 的既有清除保持。双打原已有无计时和来源清理。
* 新增 2 项回归：双打双方左右 × 8 seeds × 普通/替身/保护/
  锁定 × 成功/迟钝/同性别/无性别/已有来源，共 640 次行动，
  检查 33% 命中、RNG、PP、保护优先、失手不显示特性、原
  来源保留及替身不阻止；单打 32 seeds 的锁定迟钝对照、
  普通迟钝、普通可兼容替身目标，检查命中随机数与无持续
  时间随机数，再以实际成功着迷验证 12 回合后仍存在。
  旧消息断言迁移为原版两行页面。专项 7 passed。
* 最终全量应用 1945 passed / 0 failed / 11 ignored，含既有
  CUTE_CHARM 的原版 %3 firing-set 回归；Web debug WASM、
  Linux debug-server 构建和 git diff --check 通过。日志在忽略
  目录 assets/recreation-attract-{initial,target,full,web,linux}.log。
  此轮未修改数据层逻辑。
* 限制：双打和敌方单打 FLY/DIG/DIVE 状态管线未补齐，
  不能据本轮宣称其半无敌交互完整；能力发动记录、着迷阻止
  行动的完整消息/动画、接触特性与单打效果计划时序、文本
  前缀和 ROM 逐帧演出仍待校准。接棒接收者选择及其余台账
  项目仍未完成。完整复刻未完成，未发布。

LEECH_SEED 的施放判定、Grass 命中计算和消息表（2026-10-08）：

* 对照 BattleScript_EffectLeechSeed（scripts_1.s:1153-1166）：
  PP 后先检查替身，再 accuracycheck，进入 setseeded 后才
  检查重复和 Grass 免疫。双打此前完全跳过替身/保护/命中，
  单打使用一般状态分支，漏替身并在失手时仍误显示草免疫。
  两引擎现在按专用脚本分支执行，失败仍扣 PP，未成功不
  写播种者；既有目标来源不被重复施放覆盖。
* 数据层从固定 Normal / 100 的 helper 提取 status_accuracy，
  原 normal_status_accuracy 委托且数值保持。寄生种子使用
  90 / special 分类，HUSTLE 不惩罚 Grass；阶段、复眼、沙隐、
  粉末依次整数截断。原版最低等级是 33/100，90 命中得到
  29 而非按 1/3 近似成 30；新增测试核对 29→37→29→26。
* 对照 Cmd_setseeded（commands.c:6436-6455）和
  gLeechSeedStringIds：失手、保护拦截或已播种进入
  “目标 evaded / the attack!”；只有命中且未重复时，草类型
  才显示“It doesn't affect / 目标…”；成功显示 was seeded。
  普通命中先花一次随机数，即使随后被重复/草类型阻止。
  替身先失败，保护及锁定无需普通命中随机数。
* 补齐组合优先级：保护的 attackcanceler MISS 标记在替身
  早退后仍存在，Cmd_resultmessage 优先显示 protected itself。
  因此替身加保护用保护消息，单纯保护没有替身时才走种子
  消息表。单打通过双方实际 PROTECT 行动验证两种路径；
  双打控制状态组合验证对应页面和 RNG 不增加。
* 新增数据 1 项、应用 2 项回归：双打双方左右 × 8 seeds ×
  普通/替身/保护/锁定/替身加锁定/替身加保护 × 正常/Grass/
  已播种，共 576 次实际行动，检查 29% 命中、HUSTLE 不误减、
  来源、PP、消息与 RNG；单打 32 seeds 的替身锁定基线和
  正常/Grass/已播种 Grass 对照，加双方保护组合。旧草免疫
  夹具明确先锁定再核对免疫消息；旧来源多目标夹具先建立
  每个目标的锁定，避免用“寄生种子必定成功”错误前提。
* 最终应用全量 1947 passed / 0 failed / 11 ignored，数据层
  349 passed / 0 failed。最终 Web debug WASM、Linux debug-server
  构建和 git diff --check 通过。组合扩展前专项 10 passed，
  完整组合以最终全量为准；日志在忽略目录
  assets/recreation-seed-cast-final-{full,web,linux}.log，数据为
  assets/recreation-seed-cast-data-full.log。
* 限制：双打及敌方单打半无敌状态仍待补齐；本轮仅沿用
  单打既有玩家状态与锁定优先关系。完整 attackcanceler 标记
  管线、种子动画、文本前缀和逐帧等待仍需校准。接棒选择、
  原版能力记录和其他台账项目仍未完成。完整复刻未完成，
  未发布。

双打两回合招式和半无敌基础状态（2026-10-08）：

* 双打 FLY、DIG、DIVE、BOUNCE 保存第一回合的行动、招式和目标。
  玩家 UI、敌方 AI、行动排序和执行入口沿用保存的行动，第二回合
  不重复扣 PP，第一回合将 PP 用尽也能继续。普通 ChargeUp 同样
  保存行动；敌方蓄力期间不主动选择道具或换人。
* 第一回合建立半无敌状态并显示对应消息，第二回合攻击前解除。
  畏缩、麻痹不能行动、退场和倒下清理保存的行动；麻痹取消依据
  BattleScript_MoveUsedIsParalyzed 中的 cancelmultiturnmoves。
  双方左右槽位的精灵在半无敌期间隐藏，取消后恢复，血条保留。
* 普通攻击及 SWIFT 无法命中半无敌目标，精确到来源槽位的锁定
  可以命中。FLY/BOUNCE 对 GUST/TWISTER、DIG 对 EARTHQUAKE/
  MAGNITUDE、DIVE 对 SURF/WHIRLPOOL 使用二倍伤害；THUNDER 和
  SKY_UPPERCUT 可命中飞空目标。沿用现有伤害整数计算管线，
  本轮不宣称完整原版伤害舍入已对齐。
* 补齐一般状态命中入口以及寄生种子、吸引、戏法、锁定和
  黑色目光相关半无敌判断；黑色目光按 NO_ACC_CALC 不由锁定
  覆盖半无敌。其他专用状态脚本仍需逐项核对。
* 新增 3 项应用回归，覆盖双方左右槽位的 16 种蓄力行动、原目标
  与单次 PP、SWIFT 和锁定来源、特殊可命中招式、自动续行动及
  畏缩/麻痹/换人清理。伤害对照测试隔离其他存活目标，避免把
  扩散招式对另一目标消耗的随机数误判为半无敌判定消耗。
* 应用全量 1950 passed / 0 failed / 11 ignored；Web debug WASM
  和 Linux debug-server 构建通过。之后仅扩展画面测试夹具，
  双方左右精灵隐藏/恢复专项 1 passed / 0 failed；先清除入场
  动画状态，再比较战场像素。git diff --check 通过。日志位于
  assets/recreation-double-semi-{full,web,linux}.log 和
  assets/recreation-double-semi-render-final.log。
* 尚待完成：敌方单打半无敌流程、其他专用状态脚本、BOUNCE
  麻痹附加效果、调用招式的两回合状态、完整原版伤害舍入和
  逐帧动画。接棒接收者选择及其他台账项目继续待实现。
  完整复刻未完成，未发布。

单打半无敌命中例外与 PP 顺序（2026-10-08）：

* 对照原版 AccuracyCalcHelper（battle_script_commands.c:958-1001）：
  来源匹配的锁定先于半无敌检查，而 ALWAYS_HIT 在半无敌之后。
  修正单打敌方攻击隐藏玩家时的早退，使 LOCK_ON/MIND_READER
  能覆盖半无敌失手，SWIFT 仍不能覆盖。
* 补齐 semi_invul_bonus：FLY/BOUNCE 对 GUST/TWISTER 二倍，
  THUNDER/SKY_UPPERCUT 正常伤害；DIG 对 EARTHQUAKE/MAGNITUDE
  二倍；DIVE 对 SURF/WHIRLPOOL 二倍。依据原版对应招式脚本的
  HITMARKER_IGNORE_* 和 sDMG_MULTIPLIER。BOUNCE 在此仅核对
  已建立飞空状态的命中交互，不代表两回合和附加效果完整。
* 之前普通半无敌失手在 PP 扣减和最后招式记录之前返回，
  导致失败攻击不耗 PP。移到现有 PP/能力/保护判定之后；
  保留爆炸自损流程，保护优先于半无敌失手页面。
* 新增 1 项回归：4 种隐藏状态 × 10 个攻击招式 × 有无锁定，
  共 80 次真实 plan_turn，核对伤害是否落地、单次 PP 和最后
  招式记录，另核对映射倍率。专项 5 passed / 0 failed；
  应用全量 1951 passed / 0 failed / 11 ignored。Web debug WASM、
  Linux debug-server 构建和 git diff --check 通过。日志在
  assets/recreation-single-semi-{target-final,full,web,linux}.log。
* 限制：敌方单打两回合状态尚未实现；专用状态招式、伤害计算
  的原版整数舍入、失败页面和逐帧演出仍需核对。本轮没有将
  这些项目认定完成。完整复刻仍未完成，未发布。

敌方单打半无敌两回合基础流程（2026-10-08）：

* 对照 BattleScript_EffectSemiInvulnerable（scripts_1.s:1969-2008），
  接入敌方 FLY/DIG/DIVE/BOUNCE 的准备与释放。复用 enemy_chargeup
  保存原招式；选招提前返回保存招式，不花 AI 选招随机数，即使
  PP 已为零也继续释放。蓄力时不主动选择道具或换人，行动排序
  在 Encore/Choice 等已有选招处理后仍沿用保存的招式。
* 半无敌准备回合按对方 Pressure 扣 PP，释放回合不重复扣 PP；
  同时修正玩家这类招式准备回合提前返回而没有扣 PP 的问题。
  双方隐藏状态持续到自身释放行动，在攻击前解除，不能在
  回合开始就解除：速度较慢者释放前仍能避开普通攻击。
* 统一目标半无敌查询，扩展既有状态命中入口和 Transform，
  攻击例外及锁定判断支持敌方隐藏目标。SOLAR_BEAM 保存的
  玩家蓄力锁不再误算作半无敌。双方绘制时隐藏对应精灵。
* 新增 1 项回归，4 招式 × 敌方快/慢，核对准备无伤害、第二
  回合原招式释放、零 PP 续行动、另一招式 PP 不动、选招 RNG
  不增加、准备/释放前后的 SWIFT/TACKLE 命中及取消/换入清理。
  旧 Gust 交互夹具明确敌方先行动，避免释放之后仍期待半无敌。
  专项 6 passed / 0 failed；应用全量 1952 passed / 0 failed /
  11 ignored。Web debug WASM、Linux debug-server 构建和
  git diff --check 通过。日志 assets/recreation-enemy-semi-
  {target,full,web,linux}.log。
* 尚待修正：单打完全麻痹分支未调用 cancel_multi_turn；原版
  BattleScript_MoveUsedIsParalyzed:3713-3718 明确取消多回合。
  睡眠/冰冻等取消路径、BOUNCE 麻痹附加效果、原版准备消息、
  专用状态招式、伤害整数舍入与精灵动画帧序仍需逐项核对。
  本轮构建和行为测试不证明完整演出对齐，完整复刻未完成，
  未发布。

单打完全麻痹取消、睡眠/冰冻延期释放（2026-10-08）：

* 对照 BattleScript_MoveUsedIsParalyzed（scripts_1.s:3713-3718），
  原版在麻痹消息和状态动画后调用 cancelmultiturnmoves；
  battle_util.c 的对应 C 分支虽注释掉直接调用，不能据此认为
  最终脚本不取消。单打现在通过 prevent_action 取消共享的
  多回合状态并记录不能行动，修正此前“麻痹不取消”注释。
* 睡眠与冰冻脚本（3657、3695）和 atkCanceller 的对应分支
  不调用 CancelMultiTurnMoves。修正玩家半无敌 phase 1 的
  回合末自动清除：现在由真正释放或取消清除，因此阻止行动
  会延期释放。敌方保存行动同样保留；沿用现有 SolarBeam
  阶段流程，本轮没有宣称该招式完整对齐。
* 新增 1 项回归：双方 × FLY/DIG/DIVE/BOUNCE × 32 个分散种子
  的完全麻痹行动，验证确实覆盖阻止与正常释放两种结果、
  锁定解除和零 PP 不重复消费；另对双方四招式各 8 个种子
  检查睡眠/冰冻保留状态，并在恢复行动后释放清除。
  初始相邻种子未覆盖两种麻痹结果，最终使用乘法分散种子，
  明确断言两条路径均被执行；提高命中等级隔离普通失手。
* 最终专项 1 passed / 0 failed；应用全量 1953 passed /
  0 failed / 11 ignored，Web debug WASM、Linux debug-server
  构建及 git diff --check 通过。日志位于
  assets/recreation-multi-status-{target-final,full,web,linux}.log。
* 剩余：其他多回合招式在各取消入口的细节、BOUNCE 附加麻痹、
  原版消息页面与逐帧状态/招式动画、调用招式和其他专用状态
  脚本仍需校准。全量测试通过不代表完整游戏复刻完成。
  完整复刻未完成，未发布。

BOUNCE 释放回合的附加麻痹（2026-10-08）：

* 对照 SemiInvulnerable 第二回合脚本的 MOVE_EFFECT_PARALYSIS、
  MOVE_BOUNCE 表项 secondaryEffectChance=30，以及
  Cmd_seteffectwithchance（commands.c:2774-2808）。单打和双打
  现在在释放命中的伤害处理后施加麻痹，准备回合不施加。
* 专用抽签使用原版 Random()%100 <= chance，天恩将30提高到60；
  抽签先于鳞粉、神秘守护、替身、已有异常状态、柔软和倒下
  检查。因此这些防护仍花一次附加效果随机数；替身即使被打破
  也不对本体麻痹，KO 后不写状态。落空/保护早退不进入命中
  附加效果。单打在 Endure/Focus Band 调整 HP 后判定，双打在
  tryfaintmon/接触特性钩子前判定。沿用或接入同步反射，并对
  反射来源的柔软免疫作检查。
* 新增3项回归：单打双方 × 天恩有无 × 0/30/31/60/61/99 边界
  ×7类防护，168次抽签，检查含防护时仍消费一次RNG；单打
  双方32种子实际准备与释放，验证出现麻痹和未触发两条路径；
  双打双方左右 × 天恩有无 ×7类防护 ×8种子，448组两回合
  行动，核对原目标状态、释放RNG数量及单次PP。
* 扩展单打实际流程之前专项5 passed /0 failed；最终应用全量
  1956 passed /0 failed /11 ignored（包含新增全部3项）。
  Web debug WASM、Linux debug-server 构建和 git diff --check
  通过。日志 assets/recreation-bounce-{target,full,web,linux}.log。
* 限制：单打既有接触特性钩子的随机数顺序、同步消息页面、
  其他招式通用附加效果分支与原版动画仍需校准。本轮仅补齐
  BOUNCE 附加麻痹，不把这些关联项目视为完成。完整复刻
  未完成，未发布。

单打 ChargeUp 家族的行动锁定与 PP（2026-10-08）：

* 对照 BattleScriptFirstChargingTurn 与 TwoTurnMovesSecondTurn
  （scripts_1.s:778-810）：准备回合 ppreduce，第二回合设置
  HITMARKER_NO_PPDEDUCT。修正 SKULL_BASH/RAZOR_WIND/SKY_ATTACK
  提前返回而不扣 PP 的问题，准备按对方 Pressure 扣一次，
  释放不重复扣；准备记录实际最后招式。
* 玩家行动排序前沿用 player_chargeup 保存的原招式，不再允许
  准备后直接改招；释放的零 PP 检查和服从判定不重复进入。
  玩家菜单遇到这类保存行动自动启动释放脚本，无需再次选择，
  避免 PP 已用尽时被选招界面拦住。敌方沿用既有蓄力锁定选招。
* 新增1项回归：双方 ×3招式 × Pressure有无，共12组两回合，
  核对准备无伤害且PP用尽、原招式释放、替代招式PP不动、
  状态清理，SKULL_BASH仅准备提升一次防御。玩家覆盖实际
  update(Menu, idle) 自动进入 Resolving；敌方加入可选TACKLE
  验证仍释放原招式。最终 charge 专项13 passed /0 failed。
* 应用全量1957 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server 构建和 git diff --check 通过。日志位于
  assets/recreation-charge-family-{target-final,full,web,linux}.log。
* 剩余：SKY_ATTACK释放后的畏缩、SOLAR_BEAM双方统一蓄力、
  调用招式/取消入口、其他多回合自动行动、原版准备消息和
  动画仍需校准。完整复刻未完成，未发布。

SKY_ATTACK 释放后的畏缩（2026-10-08）：

* 对照 TwoTurnMovesSecondTurn:784-792，SKY_ATTACK 的第二回合
  设置 MOVE_EFFECT_FLINCH，准备回合不设置。单打与双打现在在
  命中伤害及 Endure/Focus Band 调整之后、倒下/道具钩子之前
  执行专用附加效果；替身分支同样抽签但不写本体畏缩。
* 对照 Cmd_seteffectwithchance 与 SetMoveEffect 的 FLINCH 分支
  （commands.c:2419-2440）：抽签 Random()%100 <=30，天恩提高
  到60；鳞粉、精神力、替身和倒下目标阻止畏缩。神秘守护不
  覆盖 FLINCH，不能沿用异常状态的守护检查。仅目标本回合
  尚未行动时设置标记；单打依据实际先手方，双打依据本回合
  last_order 中来源与目标位置。抽签先于这些防护检查。
* 新增2项回归：单打双方 ×天恩有无 ×6概率边界 ×7防护/
  行动条件，另双方32种子实际准备/释放，验证未触发和目标
  行动被阻止两条路径；双打双方左右 ×天恩有无 ×7条件 ×
  8种子，共448组两回合行动，核对RNG次数、目标是否已行动、
  神秘守护不阻止及单次PP。专项2 passed /0 failed。
* 最终应用全量1959 passed /0 failed /11 ignored；Web debug
  WASM、Linux debug-server 构建及 git diff --check 通过。
  日志 assets/recreation-sky-attack-{target,full,web,linux}.log。
* 限制：原版准备与畏缩页面、动画、调用招式、其他附加效果
  管线和其他多回合自动行动仍需校准。SOLAR_BEAM双方统一蓄力
  等台账项目继续待实现。完整复刻未完成，未发布。

SOLAR_BEAM 双方普通蓄力与晴天释放（2026-10-08）：

* 对照 BattleScript_EffectSolarBeam:1900-1915，先检查场上
  CLOUD_NINE/AIR_LOCK，再判断晴天是否即时释放。单打此前仅
  玩家借用 invuln_phase，敌方与双打没有准备分支；现在单打
  双方使用普通 chargeup 锁，双打使用 charging_action 保存
  行动，沿用零PP续行动、原招式/目标、取消和玩家自动释放。
* 晴天且天气未被压制时直接攻击并扣一次PP；其余情况准备
  回合扣PP、释放回合不重复扣。准备后转晴仍释放原行动，不
  再准备或重复扣PP。日光束不建立半无敌或隐藏精灵，单打
  不再使用半无敌阶段字段。沿用原有其他天气伤害减半计算。
* 新增2项回归：单打双方 ×5天气 ×压制有无，共20组行动，
  核对晴天即时、其余准备、无半无敌、零PP续原招式、准备后
  转晴和替代招式PP不动；双打双方左右 ×5天气 ×场上4槽位
  压制或无压制，共100组，核对保存目标、零PP释放、晴天
  即时及半无敌为空。使用 CLOUD_NINE 和 AIR_LOCK 两种能力。
  SolarBeam 专项4 passed /0 failed（含既有伤害减半回归）。
* 最终应用全量1961 passed /0 failed /11 ignored，Web debug
  WASM、Linux debug-server 构建和 git diff --check 通过。
  日志 assets/recreation-solar-beam-{target,full,web,linux}.log。
* 限制：原版准备消息页面、逐帧动画、调用招式和其他多回合
  自动行动/取消细节仍需校准。所有平台和完整剧情/活动等
  最终范围仍需继续验证。完整复刻未完成，未发布。

单打多回合自动续行动与睡眠回合末取消更正（2026-10-08）：

* 对照 battle_main.c:3125-3132，MULTIPLETURNS/RECHARGE 不进入
  普通选择动作；3989-3994 在 Encore 前选择 gLockedMoves。
  统一查询忍耐、半无敌、蓄力、连续攻击、吵闹及恢复回合的
  保存招式，单打菜单自动启动后续行动。最终行动排序前恢复
  锁定招式，避免 Encore/Choice 选招处理覆盖多回合锁。
  敌方锁定时不再选招抽签，也不主动选道具或切换。
* 更正前文“睡眠延期释放”的结论：此前仅核对睡眠阻止行动
  脚本，没有覆盖 BattleBeginTurn（battle_main.c:2941-2942）。
  该函数在 BattleTurnPassed 的残余效果之前，明确对
  SLEEP + MULTIPLETURNS 调用 CancelMultiTurnMoves。单打
  finish_turn 与双打 residual 入口现实现这项清除；冻结分支
  没有相同回合末清除，仍能延期。既有异常状态回归同步更正。
* 新增2项回归：单打6类保存行动验证无按键自动进Resolving、
  恢复回合消息，以及敌方不花选招RNG；睡眠清除敌方多回合
  锁。双打双方左右槽位核对蓄力行动、忍耐计数、横冲直撞、
  吵闹与滚动状态被回合末睡眠清除，且不把清除当成醒来。
  multi_turn 专项7 passed /0 failed。全量也包含修订后的
  双方4种半无敌异常状态回归。
* 第一轮全量进程退出143，没有完整报告；确认无存活测试
  进程后重跑。最终应用1963 passed /0 failed /11 ignored；
  Web debug WASM、Linux debug-server 构建和git diff --check
  通过。日志 assets/recreation-auto-multi-target.log、
  assets/recreation-auto-multi-full-final.log 及同前缀
  -web.log / -linux.log；首轮-full.log仅保留中断记录。
* 剩余：多回合状态与调用招式/取消入口的完整校准、原版
  菜单与动画帧序，以及其他台账项目仍需推进。完整复刻
  未完成，未发布。

双打多回合保存行动与自动续行动（2026-10-08）：

* 对照 battle_main.c:3125-3132 的 MULTIPLETURNS/RECHARGE 自动
  选择动作及3989-3994的gLockedMoves优先级。原先双打仅为蓄力
  保存完整行动；现将私有charging_action扩为locked_action，
  在BIDE、ROLLOUT、Rampage、UPROAR和Recharge建立状态时保存
  行动。forced_action只在对应状态仍生效时返回，不能被已结束
  状态中的旧保存值锁住。蓄力和半无敌沿用同一保存入口。
* 玩家选择/空输入UI自动入队，敌方选招提前返回，不选择道具
  或主动切换；排序前在Choice处理之后恢复保存行动，执行前
  也恢复，避免手动传入另一招式/目标破坏多回合锁。
  随机目标和FollowMe/LightningRod仍由pick_target按每次执行
  重算，不把保存控制器目标当作随机招式的最终受击者。
* Bide释放、蓄力释放、Rampage结束、Rollout第五击及取消
  对应结束或解除锁定；Recharge阻止行动时清除保存动作。
  Uproar计数结束时forced_action不再返回保存值。换人沿用
  新DoubleBattler清空状态，睡眠回合末取消沿用上一轮修复。
* 新增1项回归：双方左右 ×5种状态，共20组真实首次行动，
  核对保存原招式与目标、玩家slot0无按键入队、敌方选招/
  道具/换人入口不花RNG、传入SCRATCH仍续原动作、PP单次消费
  和取消清除；另跑Rollout完整五击，确认随后可用SCRATCH并
  正常扣PP。新专项1 passed /0 failed；实现期间既有multi_turn
  专项7 passed /0 failed。
* 最终应用全量1964 passed /0 failed /11 ignored；Web debug
  WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-double-lock-{target,full,web,linux}.log。
* 限制：Bide释放目标/伤害细节、Rampage/Uproar计数和取消脚本
  的完整校准、调用招式、菜单与原版演出仍需继续核对。本轮
  不以自动续行动通过认定这些行为已全部对齐。完整复刻
  未完成，未发布。

双打 BIDE 的伤害来源与固定伤害释放（2026-10-08）：

* 对照 CANCELLER_BIDE（battle_util.c:1483-1508）：释放目标是
  gTakenDmgByBattler，只有来源已离场时才GetMoveTarget，且反击
  可能指向造成伤害的队友。新增bide_source记录双方槽位；
  本体实际扣HP后计入伤害并更新最后来源，替身分支不计入。
  Endure/Focus Band调整后按实际存活损失积累，避免原先用
  未调整的伤害数。寄生种子与Liquid Ooze的现有积累入口同步
  写入对应伤害来源。开始、释放及取消清空该来源。
* 替换直接选择第一个对手扣血：优先存活来源；已离场则先
  采用存活FollowMe目标，否则按Random()%4排除己方和空槽。
  依据BattleScript_BideAttack:3251-3273，进入现有固定伤害
  管线，伤害为积累×2，处理普通命中、保护、属性免疫、识破、
  半无敌、锁定、替身、Endure/Focus Band及倒下/接触钩子。
  不再绕过这些规则，也不加入普通伤害波动/暴击。
* 新增2项回归：双方左右 ×最后来源为对手/队友 ×8种命中
  条件，共64组实际准备与受伤后释放，核对累计数、最后来源、
  固定伤害、PP、保护/替身/幽灵/识破/半无敌/锁定/挺住；
  来源离场的16种子有无FollowMe共32组，核对目标选择和命中
  的完整RNG次数及状态。修订旧Bide集成夹具，按实际来源检查
  HP，释放时另一队友用SPLASH隔离同目标额外伤害。
* 专项新增2 passed /0 failed；修改初期既有bide专项10 passed。
  最终应用全量1966 passed /0 failed /11 ignored；Web debug
  WASM、Linux debug-server构建和git diff --check通过。
  日志assets/recreation-double-bide-{target,full,web,linux}.log。
* 限制：其他被动伤害和自损的完整积累/来源管线、原版能量
  消息与动画，以及其他台账项目仍需校准。本轮不把未覆盖的
  HP更新来源视为完成。完整复刻未完成，未发布。

单打/双打 BIDE 的回合末伤害排除（2026-10-08）：

* 进一步核对 battle_util.c:744-751 的 DoBattlerEndTurnEffects：
  每次残余脚本入口设置 HITMARKER_SKIP_DMG_TRACK；
  battle_script_commands.c:1799-1811 的正伤害更新先消费该标志，
  不增加 gTakenDmg 或更换来源。毒、灼伤、恶梦、诅咒、束缚
  均走此入口；天气脚本也为每次扣血设置该标志。
* 修正单打上述残余与天气伤害误计入 Bide 的入口，保留实际
  扣血和状态处理。修正双打寄生种子直接扣血误计累计及来源。
  更正上一条“寄生种子与 Liquid Ooze 同步写入来源”的表述：
  只有污泥浆导致接收者第二次正伤害更新会计入；第一次对被
  寄生者的扣血已消费跳过标志。正常治疗不计入。单打的第二次
  污泥浆扣血同样保留积累。反作用力脚本未设置此标志，继续
  计入，不将所有被动/自损一概排除。
* 新增单打双方 ×10种残余、双打双方左右 ×10种残余共60组
  校验：Poison/Burn/Toxic/Curse/Wrap/Sand/Hail/Leech Seed/
  Liquid Ooze/Nightmare；核对HP确实减少、Bide累计保持、替身
  未受损及双打来源保持。只有污泥浆接收者增加累计并更新来源。
  恶梦用直接残余入口核对标志，真实回合睡眠取消多回合状态
  沿用此前修复。修订旧单打反作用力/毒测试，纠正其错误预期。
* Bide专项14 passed /0 failed；应用全量1968 passed /0 failed /
  11 ignored；Web debug WASM、Linux debug-server构建及
  git diff --check通过。日志assets/recreation-bide-skip-
  {target,full,web,linux}.log。
* 限制：其他HP更新来源、单打Bide目标释放管线、原版消息与
  动画仍需继续校准。完整剧情、活动和全平台复刻尚未完成，
  本轮未发布。

单打 BIDE 的 PP、储能与固定伤害释放（2026-10-08）：

* 对照 BattleScript_EffectBide:575-583、BideStoringEnergy:
  3246-3249、BideAttack:3251-3273、BideNoEnergyToAttack:
  3275-3281及battle_util.c:1483-1508。首次准备扣PP并重置累计；
  续储能及释放不再重复扣PP。储能/空累计失败先于目标命中
  检查处理，不因目标半无敌而停止储能。释放前清空累计与锁，
  保护/半无敌导致释放失败后也不会继续锁定。
* 原先单打释放返回固定数值时绕过命中和免疫；现保留释放
  能量提示后进入普通命中、保护、半无敌与Lock-On、typecalc
  免疫/识破/Wonder Guard、替身、Endure/Focus Band及现有扣HP
  和接触管线。伤害固定为累计×2，不受Reflect、抗性、暴击或
  波动缩放。BIDE表中power=1、target=USER；释放实际指向对方，
  因而保护需作用于释放，Wonder Guard仍会阻止其Normal伤害。
* 回归发现零PP检查误读取玩家的Bide/半无敌/强制锁，导致敌方
  最后一点PP准备后不能释放；改为检查行动者自身multi_turn_move，
  同时避免玩家的多回合状态错误豁免敌方的零PP检查。
* 新增3项回归：双方×10种释放场景核对三回合、仅一点PP也能
  续行动、固定74伤害、保护/幽灵/识破/Wonder Guard/替身/
  Fly/Lock-On/Endure/岩石抗性与清锁；双方×保护或半无敌
  核对储能；双方×64种子×有无Lock-On核对普通命中有命中及
  失手、Lock-On忽略命中阶段/闪避道具且准确少一个命中随机数。
  专项17 passed /0 failed。
* 应用全量1971 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-single-bide-hit-{target,full,web,linux}.log。
* 限制：单打累计伤害与Endure/Focus Band的更新顺序、其他
  HP更新来源、换人/离场来源规则、原版消息及动画帧序仍需
  后续校准；本轮测试不证明这些已完全对齐。完整剧情、活动
  和全平台复刻未完成，未发布。

单打 BIDE 的生存减免后累计（2026-10-08）：

* 对照 battle_script_commands.c 的 Cmd_adjustnormaldamage /
  Cmd_adjustsetdamage：Endure、Focus Band或False Swipe在目标
  无替身且会受致命伤害时，先将gBattleMoveDamage限制到hp-1；
  随后的Cmd_datahpupdate:1799-1811才把调整后的伤害加到
  gTakenDmg。该累计与gHpDealt不同：无生存减免的致命一击
  仍记录完整gBattleMoveDamage，而不是仅记录剩余HP。
* 单打此前在Endure/Focus Band处理之前按原damage填Bide，
  False Swipe也误填未限制数值。现将双方本体的bide_feed移到
  生存处理之后，存活为1HP时使用限制后的伤害；保留无减免
  致命伤害的原始累计。替身分支仍不填Bide；Counter/Mirror
  Coat的现有实际HP损失记录不混用此累计。
* 新增1项回归，双方×1/20/100HP×普通Dragon Rage/Focus Band/
  False Swipe/Endure×64个分散种子，共1536组：前三类通过
  实际Bide准备先于受击建立状态，Endure夹具用已存活的累计
  标记直接隔离共享HP更新入口。核对非致命40伤害、20HP
  生存仅计19、1HP生存计0、无减免致命计完整伤害、Focus Band
  触发/未触发都出现且物品保留。专项1 passed /0 failed。
* 应用全量1972 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-bide-adjust-{target,full,web,linux}.log。
* 限制：其他HP更新入口、双打致命伤害累计、完整伤害/接触
  钩子顺序、消息与动画仍需校准。该专项不证明虚拟Endure
  夹具可由正常Bide选招形成，也不证明上述未覆盖入口已完成。
  完整剧情、活动及全平台复刻尚未完成，未发布。

双打伤害调整、BIDE累计与Focus Band随机数（2026-10-08）：

* 对照battle_script_commands.c Cmd_adjustnormaldamage /
  Cmd_adjustsetdamage及Cmd_datahpupdate:1799-1828。更正此前
  双打Bide按实际HP损失累计的实现：生存减免后累计调整伤害，
  无减免致命伤害仍累计完整伤害；Counter/Mirror Coat维持
  gHpDealt实际损失记录。Bide最后来源沿用受击来源，替身
  仍提前返回不填累计或更换来源。
* 修正Focus Band仅致命伤害抽签：每次进入伤害调整的命中
  在替身/Endure/致命判断之前抽取一次，即使替身受击、伤害
  非致命或Endure已生效也消费随机数。保留Endure消息优先级，
  Band物品不消费；Super Fang没有调整命令，不抽签也不受
  Endure/Band减免。未命中/保护分支仍不进入调整。
* 补上双打False Swipe本体hp-1限制：在替身提前返回后限制
  伤害，因而1HP本体仍可被命中的点到为止击破替身；本体
  1HP时实际伤害0，记录0累计及当前来源。
* 新增1项双方左右回归：10种条件包括普通致命、Endure、
  Protect、替身、非致命、Endure+Band、False Swipe、1HP
  False Swipe、1HP Super Fang及1HP本体/替身False Swipe。
  每条件比较有无Band的RNG次数、伤害累计、实际损失、最后
  来源、HP、替身、Band保留与Endure消息。普通致命使用32个
  分散种子覆盖Band触发/未触发，其余使用2种子，共400组。
  均通过真实Bide准备建立累计状态，随后直接设置护盾/Endure
  以隔离受击管线，不宣称这些组合都可由正常选招形成。
  专项1 passed /0 failed。
* 应用全量1973 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-double-adjust-{target,full,web,linux}.log。
* 限制：伤害波动和接触钩子的完整RNG顺序、其他HP更新来源、
  原版动画与消息帧序仍需校准。完整剧情、活动和全平台复刻
  尚未完成，未发布。

双打普通伤害暴击/波动顺序（2026-10-08）：

* 对照BattleScript_HitFromCritCalc:252-256：critcalc → damagecalc
  → typecalc → adjustnormaldamage；ApplyRandomDmgMultiplier:
  1558-1570为100-(Random()%16)，整数除100且非零伤害至少1。
  当前共享damage_spread比例正确，但双打把它放在critcalc
  之前、墙与Helping Hand倍率之前，改变同种子下暴击与取整。
* 将双打普通伤害的波动抽取移到现有暴击、Charge、墙和
  Helping Hand倍率处理之后，Focus Band抽签之前。固定伤害
  与现有OHKO的无波动分支保留。本轮不改未核对的基础伤害
  公式或特殊招式脚本。
* 新增1项回归，双方左右×6条件×16个分散种子共384组：
  Pound普通、Battle Armor、Reflect、Reflect+Helping Hand、
  Battle Armor+Helping Hand及Water Gun+Light Screen。由
  命中抽签、原版focus-energy暴击概率、现有基础伤害、墙/
  帮助倍率、最后波动、Focus Band抽签独立预测HP与暴击提示，
  核对完整RNG次数和后续随机数状态；同时覆盖暴击与非暴击。
  专项1 passed /0 failed。
* 应用全量1974 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-double-spread-{target,full,web,linux}.log。
* 限制：免疫/能力退出时的RNG、OHKO独立脚本、暴击道具与
  基础伤害倍率/整数顺序的完整校准、消息动画仍需继续核对。
  专项使用现有基础伤害核心验证此次抽取点，不证明整个伤害
  公式已完全等同ROM。完整剧情、活动和全平台复刻尚未完成，
  未发布。

双打暴击道具与当前物种限制（2026-10-08）：

* 对照battle_script_commands.c Cmd_critcalc:1183-1206：
  Focus Energy+2，高暴击效果+1，Scope Lens+1，Chansey的
  Lucky Punch+2，Farfetch'd的Stick+2，最终上限stage4；
  分母表16/8/4/3/2。双打此前仅计算聚焦能量/招式，现补齐
  三种道具并按行动者当前mon.species限制物种专属道具。
* 保留Battle Armor/Shell Armor不抽取暴击随机数及现有
  固定伤害不判暴击/不抽波动规则；不额外消费道具抽签。
* 新增1项回归：双方左右×7种物种/道具组合×有无Focus
  Energy×Pound/Slash×8种分散种子，共896组。覆盖Scope
  Lens、Lucky Punch正确/错误物种、Stick正确/错误物种、
  无道具和叠加超过上限；按原版分母表独立预测暴击、基于
  现有核心的伤害及波动，并核对完整RNG次数/后续状态。
  另双方左右×Battle Armor/Shell Armor/无能力×Pound/
  Dragon Rage共24组验证能力与固定伤害例外，总920组。
  专项1 passed /0 failed。
* 应用全量1975 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-double-critical-items-{target,full,web,linux}.log。
* 限制：该专项验证当前物种限制，不以直接设置species夹具
  代替完整Transform集成验证；Enigma Berry自定义效果、
  OHKO独立脚本、免疫退出RNG和基础伤害/暴击阶段忽略规则、
  消息动画仍需继续核对。完整剧情、活动和全平台复刻尚未
  完成，未发布。

双打OHKO独立命中与生存脚本（2026-10-08）：

* 对照BattleScript_EffectOHKO:761-775及Cmd_tryKO:7104-7193：
  NO_ACC_CALC_CHECK_LOCK_ON只处理保护/半无敌，typecalc无效
  则跳过tryKO；tryKO先抽Focus Band，再检查Sturdy，再检查
  Random()%100+1 < 基础命中率+等级差，且攻击方等级必须不低。
  自己施加的Lock-On只在等级允许时免抽命中；其他来源的
  ALWAYS_HITS或低等级仍抽签并检查等级。无暴击/伤害波动。
* 单独处理双打OHKO：跳过普通命中阶段/闪避道具/命中能力
  修正和暴击计算；Band先于Sturdy/命中抽签，失败也保留
  正确RNG消费。成功时Endure优先于Band，固定hp或hp-1，
  后续不再抽第二次Band；1HP目标生存时保留0伤害，不把它
  强制增为1。Endure/Band调整发生在替身更新之前，进入现有
  固定伤害扣血/来源/累计管线。现有Foresight类型处理同步
  包含OHKO；该类型特殊组合仍需进一步专项覆盖。
* 新增1项回归，双方左右×17种场景：基准、Band、Endure、
  两者同时、Sturdy+Band、低等级、他人Lock-On、自己Lock-On、
  Lock-On低等级、替身、1HP Endure、Guillotine幽灵免疫、
  Fly半无敌、Lock-On命中Fly、阶段/能力/闪避道具、Protect、
  正等级差。自己Lock-On用32种子覆盖Band结果，其余8种子，
  共640组。核对HP/替身、Bide累计和来源、Band消息优先级、
  不打印暴击、完整RNG次数及后续状态。专项1 passed /0 failed；
  修复初期既有ohko专项2 passed。
* 应用全量1976 passed /0 failed /11 ignored；Web debug WASM、
  Linux debug-server构建及git diff --check通过。日志
  assets/recreation-double-ohko-{target,full,web,linux}.log。
* 限制：单打OHKO同类完整校准、Foresight/Wonder Guard组合、
  Enigma Berry自定义效果、原版结果消息/动画及其他伤害退出
  分支仍需继续核对。完整剧情、活动和全平台复刻尚未完成，
  未发布。

单打OHKO独立命中/免疫与生存脚本（2026-10-08）：

* 对照BattleScript_EffectOHKO:761-775及Cmd_tryKO:7104-7193。
  单打原先按普通命中率命中即扣全部HP，Sturdy在类型/保护
  之前拦截，Focus Band在扣HP时抽签。现独立Ohko效果分支：
  保护/半无敌先行，类型/Levitate/Wonder Guard无效则跳过
  tryKO，Band先于Sturdy与等级命中；Random()%100+1严格小于
  基础命中率+等级差，低等级必失败并保留抽签。自己Lock-On
  且等级允许才免命中抽签；阶段/闪避道具/命中能力不改概率。
* 成功时先按Endure优先于Band得到hp-1，否则hp；调整早于
  替身扣血，1HP生存保留0伤害。后续不再抽Band，失败与
  Sturdy分支不进入攻击动画。普通伤害计算器中的OHKO近似
  分支移除，固定结果不判暴击、不抽伤害波动。
* 新增1项双方18条件回归，共336组：基础/Band/Sturdy/
  低等级/Lock-On/Lock-On低等级/Endure+Band/替身/幽灵免疫/
  Fly/Lock-On命中Fly/1HP Endure/飞行免疫/正等级差/阶段与
  闪避道具/Protect/Foresight幽灵/Foresight幽灵+Wonder Guard。
  覆盖HP、替身、Band消息优先级、不暴击、命中失败与完整
  RNG次数/后续状态。沉睡目标用来隔离对方行动；Endure和
  Protect通过真实回合行动建立。Fly敌方锁定免AI抽签也按
  当前行动入口计入预测。专项1 passed /0 failed。
* 修正2个旧测试夹具：原“OHKO命中致命”以低等级Wooper用
  Fissure攻击较高等级Pidgey，违背等级与飞行免疫；改为较高
  等级Wooper攻击Rattata。原Sturdy无动画测试也用Pidgey，
  类型免疫应先于Sturdy；改为可被地面命中的Rattata，保留
  同一Sturdy消息与无攻击动画断言。旧记录不证明这两种
  错误夹具对应的原版行为成立。
* 最终应用全量1977 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0，外层命令exit0；Web debug WASM、Linux
  debug-server构建及git diff --check通过。日志
  assets/recreation-single-ohko-target.log、-full-verified.log、
  -web.log、-linux.log。-full.log保留旧动画夹具失败；
  -full-final.log保留退出143中断；-full-complete.log虽完整
  报告通过但外层143，最终以显式退出码验证日志为准。
* 限制：OHKO接触特性钩子、原版结果消息和动画帧序、
  Levitate独立专项、Enigma Berry自定义效果仍需继续校准。
  完整剧情、活动和全平台复刻尚未完成，未发布。

单打/双打OHKO主结果消息与先后顺序（2026-10-08）：

* 对照battle_message.c sText_AttackMissed:65、PkmnUnaffected:
  179、PkmnEnduredHit:207、OneHitKO:314、PkmnHungOnWithX:501，
  gKOFailedStringIds:1112-1115及Cmd_resultmessage:1930-2017。
  补齐成功且无生存减免的“It's a one-hit KO!”；等级不足用
  目标“is/unaffected!”，命中失败用攻击者“'s/attack missed!”。
  单打使用玩家/野生或训练家对方的实际名字前缀，双打对方
  使用Foe前缀，保留原版换行。失败不进入攻击动画。
* OHKO生存结果改为目标“ENDURED/the hit!”或“hung on/
  using its FOCUS BAND!”；Endure优先于Band，不同时打印
  一击必杀提示。单打结果从普通riders拆出，在替身消息后、
  Grudge/倒下处理前入队；0伤害生存另有一次结果入队。
  双打也将生存消息由扣血前移到本体/替身伤害后，成功无
  减免消息走同一结果入口，随后再处理倒下。
* 扩展既有单打336组和双打640组OHKO回归：核对准确文本、
  玩家/对方前缀、换行、消息只出现一次，失败不产生Attack，
  结果晚于Attack及替身消失、早于Faint。原HP、累计、来源
  和完整RNG断言继续通过。ohko专项4 passed /0 failed。
* 应用全量1977 passed /0 failed /11 ignored，显式CARGO_EXIT=0
  及外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-ohko-messages-
  {target,full,web,linux}.log。
* 限制：本轮只校准主结果页和计划事件顺序，不证明整套原版
  动画帧序。进一步确认BattleScriptPushCursor保存当前指令，
  Endure/Focus Band的结果脚本return后还会处理剩余属性
  标志；非中性属性+生存标志的后续消息与效果音、Focus Band
  动画、OHKO接触钩子等需继续校准。完整剧情、活动和全平台
  复刻尚未完成，未发布。

单打/双打OHKO属性标志、效果音与生存后续消息（2026-10-08）：

* 对照Cmd_effectivenesssound:1884-1924、Cmd_resultmessage:
  1973-2017、BattleScriptPushCursor:292-295及EnduredMsg、
  OneHitKOMsg、FocusBandActivates脚本。普通一击必杀成功清除
  属性结果标志；Endure/Band只清除生存标志，返回当前结果
  指令后继续处理属性消息。单独弱点/抗性标志分别显示效果
  绝佳/效果不好；两者同时存在时没有后续属性消息。
* 单打按各防御属性保留原版标志，效果音优先弱点、其次抗性、
  否则普通命中；双属性倍率抵消仍可播放效果绝佳音。OHKO
  固定伤害不受该音效标志缩放。新增PlannedAttackResult
  控制步骤携带声音信息，实际Attack消费一次，并关闭自动
  结果消息，避免生存提示前提前显示或重复显示属性消息。
  此控制步骤不依赖招式显示名称，直接随本次攻击计划传递。
* 单打/双打生存后追加剩余属性结果页；无减免成功只显示
  一击必杀主结果。结果仍在替身消失后、倒下之前处理。
  新增单打32组和双打64组，覆盖双方、双打目标槽位、普通/
  弱点/抗性/双属性抵消，以及直接成功/Endure/Band/Band加
  替身。单打实际执行Attack显示入口，核对声音队列、元数据
  消费及自动消息抑制；双打核对生存提示与属性消息顺序。
  既有336组单打、640组双打HP和完整RNG断言继续通过。
* OHKO专项6 passed /0 failed；应用全量1979 passed /
  0 failed /11 ignored，显式CARGO_EXIT=0及外层exit0。
  Web debug WASM和Linux debug-server构建通过。日志
  assets/recreation-ohko-flags-{target,full,web,linux}.log。
* 限制：本轮验证单打效果音队列与两种战斗的结果消息，未
  验证完整双打音效流程、Focus Band动画或整套原版帧序。
  OHKO接触钩子及调用招式的完整集成仍需继续校准。完整
  剧情、活动和全平台复刻尚未完成，未发布。

双打受击后特性存活门槛与OHKO接触回归（2026-10-08）：

* 对照battle_util.c ABILITY_COLOR_CHANGE:1967-1980及
  ABILITY_CUTE_CHARM:2065-2082。双打共用move-end入口现要求
  变色目标存活，并排除STRUGGLE；迷人之躯的目标HP门槛放在
  Random()%3之前，避免倒下后触发或多消耗随机数。静电、
  粗糙皮肤等原版允许在目标倒下后触发的分支保留，不统一
  加目标存活限制。修正同时作用于普通伤害与OHKO招式。
* 新增断头钳/地裂专项：双方、各目标槽位、迷人之躯/变色/
  粗糙皮肤/静电，六条件（致命命中、挺住、替身、1HP挺住、
  非接触地裂、保护）及八种种子，共768组。通过真实行动入口
  核对攻击者HP、状态、着迷、目标属性和完整RNG次数/状态；
  静电致命命中另检查目标倒下消息早于接触状态提示。另有
  挣扎独立入口回归，确认存活目标也不触发变色。两项专项
  各1 passed /0 failed。
* 应用全量1981 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0且外层exit0；Web debug WASM、Linux
  debug-server构建及git diff --check通过。日志
  assets/recreation-contact-life-{target,struggle,full,web,linux}.log。
* 限制：本轮修正双打目标存活门槛；单打独立OHKO分支绕过
  接触特性的缺口仍待处理。双打Effect Spore睡眠抽签与状态
  免疫处理也需继续校准；这些结果不证明全部接触特性或完整
  动画帧序已复刻。完整剧情、活动和全平台目标仍未完成，
  未发布。

双打接触状态免疫、孢子睡眠抽签与连续招式取消（2026-10-08）：

* 对照battle_util.c接触特性:1997-2064、
  BattleScript_ApplySecondaryEffect:4162-4165及SetMoveEffect:
  2132-2369。接触特性保留先抽触发、孢子再抽非零状态类型
  的顺序；将睡眠时长从状态选择分支移至接受状态后，按
  (Random()&3)+2得到2～5回合，已有状态或睡眠免疫时不
  多抽时长。睡眠成功立即调用cancel_multi_turn清除连续
  招式、蓄力及Bide累计，不等到回合末。
* 接触状态现在检查攻击者的属性及特性免疫：毒/钢防毒、
  火防烧伤，Immunity/Water Veil/Limber/Insomnia/Vital
  Spirit各自阻挡对应状态。吵闹阻止睡眠，隔音保留例外。
  按原版HITMARKER_STATUS_ABILITY_EFFECT，接触特性仍绕过
  Safeguard与Shield Dust，孢子不套用后世草属性免疫。
* 新增共用move-end入口矩阵：双方、各槽位、四种接触状态
  特性、14种防御条件、512种种子，共114688组，核对状态、
  连续招式取消、消息产生与完整RNG次数/状态；覆盖孢子
  状态重抽及全部四种睡眠时长。首版64种种子的状态/RNG
  断言通过，但未覆盖全部睡眠时长，因此扩充种子并保留
  initial失败日志，最终专项1 passed /0 failed。
* 另有144组真实断头钳行动，验证致命命中后孢子的三种状态、
  全部睡眠时长、已有状态、特性免疫、Safeguard+Shield
  Dust、吵闹与隔音；核对目标HP、攻击者状态及完整RNG。
  行动专项1 passed /0 failed。既有双打OHKO与接触存活
  门槛矩阵继续通过。
* 应用全量1983 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志
  assets/recreation-contact-status-{initial,target,action,full,web,linux}.log。
* 限制：未校准接触状态消息的完整原版文本/动画，同步特性
  的状态反弹及共用move-end道具顺序仍需核对。单打OHKO
  接触入口缺口仍待处理。完整剧情、活动和全平台复刻尚未
  完成，未发布。

双打接触状态同步反弹与接收方免疫（2026-10-08）：

* 对照battle_util.c ABILITYEFFECT_SYNCHRONIZE及
  ATK_SYNCHRONIZE:2185-2218、Cmd_moveend:4121-4141及
  SetMoveEffect:2132-2369。接触状态成功施加后现接入攻击者
  同步，反弹给刚受击的特性持有者。睡眠/冰冻不反弹；接收方
  已倒下或已有状态则拒绝，不波及同伴，不额外抽随机数。
* synchronize_reflect共用入口现在接收dex并检查接收方属性
  和特性免疫，修复普通状态招式、攻击附加状态、Bounce及
  多段命中等既有调用入口的反弹免疫缺口。保留原版反弹绕过
  Safeguard/Shield Dust的行为；地面/电属性本身不拒绝
  麻痹，毒/钢拒绝毒，火拒绝烧伤，各对应特性免疫生效。
* 新增192组真实断头钳行动：双方各槽位、六种接触能力/状态
  组合、八条件（存活、倒下、攻击者已有状态、来源属性、
  来源已有状态、无同步、替身、1HP挺住），核对双方及同伴
  状态、反弹提示先后和完整RNG次数/状态。另有320组共用
  反弹入口回归，覆盖五种状态、16条件，包括特性/属性免疫、
  已有状态、接收方倒下、Safeguard+Shield Dust、双方同步、
  用户替身与同步持有者倒下等。同步专项5 passed /0 failed，
  既有普通反弹与剧毒降为普通毒的回归继续通过。
* 最终应用全量1985 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建及git diff --check通过。日志
  assets/recreation-synchronize-contact-{target,full-verified,web,linux}.log。
  full.log保留首次退出143中断，缺最终汇总；确认无残留进程
  后重跑，以full-verified日志为准。
* 限制：同步反弹的完整原版状态/免疫预防提示、动画及共用
  move-end道具顺序仍待校准。单打OHKO接触入口缺口仍待
  处理。完整剧情、活动和全平台复刻尚未完成，未发布。

双打接触特性之后的王者之证与贝壳之铃（2026-10-09）：

* 对照Cmd_moveend:4121-4185及ItemBattleEffects
  ITEMEFFECT_KINGSROCK_SHELLBELL:2994-3030。将攻击者道具
  从move_end_other_hook拆成独立阶段，放在接触状态及同步
  反弹后处理；不再让道具先抽随机数或先于接触状态打印回血。
* 王者之证在本体实际受伤后先Random()%100，再检查招式
  FLAG_KINGS_ROCK_AFFECTED、目标HP及Inner Focus；未标记
  招式和致命命中也消耗这一次随机数，替身或零伤害不抽。
  保留原版不以攻击者存活为抽签门槛的行为。
* 贝壳之铃使用Cmd_datahpupdate记下的实际扣血量，修正
  过量伤害导致的过多回血；替身也按实际扣除的替身HP计入。
  替身分支现在执行道具阶段再返回。回1/8、最低1、上限
  maxHP，已倒下或满血者不回血，排除自身为受伤目标与
  0xFFFF无效哨兵。接触反伤、接触状态及同步提示先于回血。
* 新增576组真实OHKO+王者之证行动：双方各槽位、六种
  特性、六种本体/替身/零伤害/倒下条件、四种种子，核对
  状态、着迷及完整RNG；种子覆盖孢子不触发与三种状态，
  防止仅以随机数调用数验证顺序。另有8组已成功抽签下的
  招式标志/目标HP/Inner Focus门槛。贝壳之铃有32组真实
  固定伤害行动及1组接触状态→同步→回血提示顺序，覆盖
  过量伤害、替身、最低回血、满血、粗糙皮肤及反伤倒下。
  两项最终专项各1 passed /0 failed。
* 应用全量1987 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志
  assets/recreation-move-end-items-{kings,kings-final,shell,full,web,linux}.log。
* 限制：本轮校准这两种攻击者道具的接触先后及扣血量，未
  校准全部招式结束阶段、其他道具/树果、特殊多段命中累计
  或完整原版提示/动画。单打OHKO接触入口等仍待处理。
  完整剧情、活动和全平台复刻尚未完成，未发布。

双打粗糙皮肤反伤的忍耐记录与被动伤害边界（2026-10-09）：

* 对照BattleScript_RoughSkinActivates:4147-4155及
  Cmd_datahpupdate:1785-1856。原脚本同时设IGNORE_SUBSTITUTE
  和PASSIVE_DAMAGE：反伤绕过攻击者替身、计入gTakenDmg，
  以BS_ATTACKER将来源记为原受击目标；被动标志禁止覆盖
  physicalDmg/specialDmg和对应来源。双打先前只扣HP，现
  在忍耐活动期间加入完整maxHP/16（最低1）反伤及来源。
  过量反伤累计仍用调整前反伤量，保持返拳/镜面反射记录。
* 新增336组共用受击后入口回归：双方、各攻击者/目标槽位、
  三种忍耐阶段、七条件（通常、替身、过量反伤、最低反伤、
  攻击者倒下、目标倒下、零伤害）、物理/特殊接触招式，核对
  HP、忍耐累计/来源、两种反射伤害及来源、替身和完整RNG。
  专项1 passed /0 failed。
* 另有16组准备状态的伤害→释放路径回归，验证反伤记录
  进入忍耐后释放为双倍累计，并在来源倒下时选择存活对手；
  同伴不受伤。该夹具注入活动忍耐记录后直接调用伤害入口，
  不证明合法选招流程允许忍耐锁定期间选用接触招式。
  释放专项1 passed /0 failed。
* 应用全量1989 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志
  assets/recreation-rough-skin-bide-{initial,target,release,full,web,linux}.log。
  initial日志保留新增测试括号不匹配的编译失败，已修正。
* 限制：本轮校准粗糙皮肤的忍耐与被动伤害记录，未证明
  全部受击后脚本、原版提示/动画或合法动作组合均已复刻。
  单打OHKO接触入口等仍待处理。完整剧情、活动和全平台
  复刻尚未完成，未发布。

双打接触状态/同步原版消息与三行提示滚动（2026-10-09）：

* 对照battle_message.c状态文本:83-105、预防文本:297-299、
  gGotPoisoned/gGotParalyzed/gFellAsleep/gGotBurnedStringIds:
  1076-1100、预防表:1211-1230及字符串角色展开:1951-1965/
  2024-2033。接触状态不再使用泛化“ability gave”提示，
  显示实际特性名称（空格格式）、来源/接收方名字和Foe前缀，
  使用made sleep/poisoned/burned/paralyzed的原版文本，
  麻痹保留“It may be unable to move!”第三行。
* 同步成功使用同一原版能力状态表；类型免疫显示同步
  “had no effect on …”，对应特性免疫显示“prevents …
  from working!”。按SetMoveEffect:2140-2355保留先HP、
  后免疫、再已有状态的门槛顺序。新增from_contact区分
  同步方向；预防字符串固定使用原攻击者/目标占位符，不
  改写原版接触方向下看似相反的角色文本。
* 移除Bounce调用方重复免疫拦截，使共用同步入口能够显示
  原版预防提示。接触特性原始的seteffectsecondary仍在免疫
  拒绝时保持静默，不套用同步的seteffectprimary提示。
* 三行正常Resolve消息现在只绘制两行；有后续行时显示
  等待箭头，确认后滚动一行并播放SE_SELECT，保留消息队列
  及事件位置，最终两行确认后才弹出该消息。学习/升级事件
  保留独立入口。对照text.c CHAR_PROMPT_SCROLL:800-804及
  TextPrinterWaitWithDownArrow:550-570。本轮实现两行窗口
  行为，尚未校准逐字打印、箭头摆动和滚动动画帧序。
* 新增160组精确消息入口回归：双方各槽位、四种接触状态、
  两种同步方向、三种反弹状态及六种成功/免疫/已有状态/HP
  条件；另有Framebuffer比对与队列滚动回归，以及Bounce
  的LIMBER预防文本/状态/RNG回归。三项各1 passed /
  0 failed；同步专项5 passed /0 failed。既有接触回归改为
  检查原版成功提示，并将免疫预防提示与成功反弹区分。
* 最终应用全量1992 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志
  assets/recreation-contact-text-{sync-target,exact,scroll,bounce,
  full-final,web-final,linux-final}.log。full/web/linux为Bounce
  调用方补改前的通过记录（全量1991）；最终以final为准。
* 限制：完整原版文本打印/滚动时序、状态动画，以及普通
  状态招式/附加状态的非同步主消息等仍需继续校准。单打
  OHKO接触入口等缺口仍待处理。完整剧情、活动和全平台
  复刻尚未完成，未发布。

双打攻击附加状态的免疫、抽签与接触顺序（2026-10-09）：

* 对照BattleScript_HitFromAtkAnimation:256-272、
  Cmd_seteffectwithchance:2774-2805和SetMoveEffect:
  2132-2479。StatusHit现独立入口：先抽Random()%100并按
  Serene Grace翻倍概率（原版含等号），再检查鳞粉、替身、
  HP及状态门槛。位置在伤害/结果后、tryfaintmon及接触/
  道具之前；替身分支也消耗该抽签，不因鳞粉或倒下省略。
* 补齐烧伤/毒/麻痹/冰冻/睡眠的属性和特性免疫，Safeguard、
  吵闹/隔音与晴天/天气压制例外。睡眠按2～5回合抽签并
  取消连续招式，冰冻也取消连续招式。混乱独立记录在
  confusion，不覆盖主状态，检查Own Tempo及已有混乱，
  接受后才抽2～5回合。对应成功消息使用原版文本及Foe前缀。
* 三重攻击现通过触发门槛后，在已有主状态检查之后抽
  Random()%3+3选择烧伤/冰冻/麻痹，再进入状态门槛；
  Safeguard按递归效果阻止，因此仍保留这次选择抽签。
  剧毒牙设置toxic=1，显示原版严重中毒提示；同步反弹
  仍降为普通毒。Certain附加效果保留相应特性预防提示，
  三重攻击递归不套用Certain提示。
* 对照MOVE_EFFECT_FLINCH=8及SetMoveEffect鳞粉范围<=9，
  补上王者之证畏缩的鳞粉拒绝，仍先抽道具随机数。
* 新增425984组共用附加状态入口矩阵：双方各槽位、八种
  效果、26种条件、512种种子，覆盖全部睡眠时长、三重
  攻击选择、免疫、主状态与混乱并存、连续招式取消、同步
  及完整RNG。睡眠效果使用定制effect夹具，不证明现实
  招式选招组合。初版使用不存在的THUNDERSHOCK键失败，
  改为数据真实键THUNDER_SHOCK；initial日志保留。
* 另有640组固定伤害攻击接入回归：火焰拳/冰冻拳/雷电拳/
  剧毒牙，检查附加状态→静电→同步→王者之证的状态与
  完整RNG，涵盖鳞粉、替身、倒下及已有状态；固定伤害
  夹具隔离伤害计算，不证明普通伤害公式帧序。Certain
  电磁炮预防提示及王者之证鳞粉专项也通过。三项各
  1 passed /0 failed。
* 应用全量1995 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志
  assets/recreation-secondary-status-{compile,gates-initial,gates,
  order,certain,full,web,linux}.log。
* 限制：普通类型无效路径的暴击/伤害波动/附加抽签完整
  顺序仍需校准，其他附加能力变化/畏缩等分支与原版状态
  动画也未在本轮完成。单打对应状态分支及OHKO接触入口
  等仍待检查。完整剧情、活动和全平台复刻尚未完成，未发布。

双打畏缩附加效果与王者之证的行动顺序（2026-10-09）：

* 对照Cmd_seteffectwithchance:2774-2805、SetMoveEffect:
  2132-2148/2400-2443及MOVE_EFFECT_FLINCH=8。普通
  FlinchHit从招式结束链移到tryfaintmon及接触/道具之前，
  与神鸟猛击复用secondary_flinch：先抽Random()%100，
  按Serene Grace翻倍并保留含等号判定，再拒绝替身、倒下、
  鳞粉、已有畏缩或精神力；仅目标尚未行动时设置畏缩。
  不因免疫或已经行动而少抽随机数。Safeguard不阻挡畏缩。
* 精神力在Certain效果下显示原版“INNER FOCUS/prevents
  flinching!”；已有畏缩位时不重复显示该提示。王者之证
  在原有抽签/标志/HP/能力检查后共用目标行动顺序门槛。
  原640组隔离状态接入夹具显式将受测攻击者排在首位，以
  保留原本“目标未行动”的前提，不将默认数组顺序视为行动。
* 新增3888组门槛矩阵：双方各攻击者/目标槽位、两种行动
  顺序、九种条件、三种概率、九个精确概率边界种子，核对
  畏缩、Certain预防提示及完整RNG。320组头锤固定伤害
  接入回归核对畏缩→接触状态→道具的状态及完整RNG。
  两项专项各1 passed /0 failed。
* 最终覆盖检查确认原版头锤无FLAG_KINGS_ROCK_AFFECTED，
  因此补充16组抓的道具阶段回归（原版抓有该标志），强制
  成功抽签并覆盖双方各槽位与目标行动前后，直接验证
  王者之证新增门槛。扩充后的同一门槛专项通过，共3904组。
* 应用全量1997 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建和git diff --check通过。全量之后仅
  扩充上述#[cfg(test)]断言，生产代码未改；已重跑该专项。
  日志assets/recreation-double-flinch-{gates,gates-final,order,
  full,web,linux}.log。
* 限制：Fake Out第一回合条件等特殊畏缩路径、普通类型
  无效路径的完整RNG、其他附加能力变化、原版动画及打印
  时序仍待校准；单打OHKO接触入口等仍有缺口。完整剧情、
  活动和全平台复刻尚未完成，未发布。


双打击掌奇袭的出场窗口与必定畏缩（2026-10-09）：

* 对照BattleScript_EffectFakeOut及ButItFailedAtkStringPpReduce
  （battle_scripts_1.s:2044-2060）、Cmd_jumpifnotfirstturn及
  battle_main.c的isFirstTurn初始化/TurnValuesCleanUp。每只
  DoubleBattler在初始出场和switch_in时计数2，每轮开始递减；
  仅计数非零可用。暂停续接不重复递减，睡眠或未能行动仍过期。
  当轮换入保持2，下一轮可用，随后过期。
* 首回合失败在攻击取消门槛之后、命中流程之前退出，保留
  已有使用提示、PP/Pressure扣除和失败提示，不抽命中、伤害
  或畏缩随机数。成功路径以MOVE_EFFECT_CERTAIN直接应用
  畏缩，不抽概率；与普通畏缩共享替身、HP、鳞粉、精神力、
  已有畏缩及目标尚未行动检查，位于倒下/接触/道具之前。
* 3项专项通过：56组固定伤害接入覆盖双方两槽、七种条件
  和行动顺序，核对效果、精神力提示及完整RNG；8组非首回合
  失败覆盖双方两槽和Pressure，核对PP/HP/提示/完整RNG；
  真实选招回合覆盖睡眠导致窗口过期、switch_in计数重置、
  手动换人当轮保留资格及下一轮可用/再下一轮失败。
  原版第三世代FAKE_OUT没有接触标志，夹具显式断言该标志，
  并验证持有STATIC的目标不会触发接触抽签。
* 应用全量2000 passed /0 failed /11 ignored，CARGO_EXIT=0
  及外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-double-fake-out-
  {targeted,full,web,linux}.log。
* 后续核查已确认单打仍使用battle_turn>1判断击掌奇袭，
  AI评分亦使用整场回合数；换入后的首回合资格及单打附加
  畏缩入口仍需修正。普通类型无效路径的完整RNG、其他附加
  能力变化、单打OHKO接触入口、原版动画及打印时序等仍待
  校准。完整剧情、活动和全平台复刻尚未完成，未发布。


单打击掌奇袭出场资格、失败PP与必定畏缩（2026-10-09）：

* 对照BattleScript_EffectFakeOut:2044-2060、
  Cmd_jumpifnotfirstturn、battle_main.c的isFirstTurn初始化及
  TurnValuesCleanUp、AI_CBM_FakeOut与AI的is_first_turn_for。
  增加双方独立出场计数，初始和switch_in_clear时为2，
  clear_turn_flags每轮开始递减。弃用整场battle_turn作为
  FAKE_OUT可用条件，AI_CHECK_BAD_MOVE亦读取敌方出场计数。
  睡眠/未能行动仍消耗窗口，手动换入当轮保留2，下一轮可用。
* 新增失败PP回归实际发现旧路径在统一ppreduce之前返回，
  没有消耗PP。失败分支现复用spend_copy_pp扣除PP/Pressure，
  更新实际尝试招式记录，保留使用提示与But it failed，
  不进入Attack动画。玩家未变身时同步party[0]的PP。
* 必定畏缩从提前生成的riders移至HP/替身结算之后，跳过
  概率抽签，拒绝替身、死亡、已有畏缩、鳞粉及精神力，
  仅目标尚未行动时置位。精神力保留Certain预防提示。
  移除提前生成的“The foe flinched!”：原版该提示在目标
  attackcanceler才打印，睡眠先于畏缩检查。
* 5项新增专项：28组双方/免疫/行动顺序门槛验证效果、提示
  及零RNG消耗；12组完整plan_turn覆盖正常、鳞粉、精神力、
  破替身、倒下及幽灵无效；实际睡眠→过期→手动换人→次轮
  可用→再下一轮失败；4组失败PP/Pressure覆盖双方并核对
  使用/实际招式记录及玩家party PP；9组AI战斗年龄/出场
  计数组合与敌方switch_in_clear重置。击掌奇袭专项9 passed。
* 初次全量2004 passed /1 failed /11 ignored，唯一失败为
  旧charge_revenge_fakeout要求提前显示畏缩提示；对照原版
  attackcanceler顺序，改为验证睡眠场景的畏缩标志且无提前
  提示。修订后全量2005 passed /0 failed /11 ignored，
  CARGO_EXIT=0及外层exit0。Web debug WASM、Linux
  debug-server构建和git diff --check通过。日志assets/
  recreation-single-fake-out-{targeted,full-initial,full,web,linux}.log。
* 限制：普通FlinchHit与王者之证单打路径的免疫、概率抽签
  及行动顺序仍需统一核对；其他AI首回合分支、普通类型无效
  的完整RNG、附加能力变化、单打OHKO接触、原版动画和打印
  时序等仍待校准。当前测试未证明所有招式调用渠道的原版
  PP/RNG一致性。完整剧情、活动和全平台复刻尚未完成，未发布。


单打普通畏缩、神鸟猛击与王者之证（2026-10-09）：

* 对照Cmd_seteffectwithchance（battle_script_commands.c:2774）、
  SetMoveEffect的鳞粉/HP/替身/已有畏缩/精神力/行动顺序门槛
  （:2132-2148/2393-2441），以及ITEMEFFECT_KINGSROCK_SHELLBELL
  （battle_util.c:2995-3012）。普通FlinchHit不再通过提前的
  riders直接设置畏缩。其概率与神鸟猛击统一为先抽Random()%100，
  Serene Grace翻倍、保留含等号判定；抽中时保存Certain标记，
  在真实HP/替身结算后调用与Fake Out共用的apply_flinch。
* FlinchHit/神鸟猛击的概率抽签移至接触特性抽签之前；这些
  路径的FOCUS_BAND抽签亦提前到概率之前，并在后续HP保护
  分支复用结果，不重复抽签。精神力只在Certain效果下显示
  预防提示；已有畏缩不重复提示，Safeguard不阻挡畏缩。
* 王者之证仅对当前身体伤害进入抽签，替身不抽；抽签后才
  检查招式标志和存活HP，再走共用免疫/行动顺序门槛，
  不提前打印畏缩提示。倒下、精神力、鳞粉、已经行动、
  无招式标志仍保留已进入此阶段的抽签消耗。
* 3项新增回归：2016组普通概率边界/Serene Grace/七种条件/
  双方与行动顺序，核对畏缩、Certain提示和完整RNG；256组
  王者之证概率边界/标志/八种条件/双方与行动顺序，核对
  抽签及完整RNG；256组真实头锤plan_turn验证存活目标的
  AI选招→命中→暴击→伤害波动→FOCUS_BAND→畏缩→STATIC→
  王者之证顺序、状态、畏缩标志和完整RNG。
  原版头锤无王者之证标志，仍消耗道具抽签；原有TACKLE
  概率夹具验证有标志的实际道具接入。
* 原概率夹具改为观察真实畏缩标志，移除提前生成的
  “The foe flinched!”依赖；王者之证夹具明确攻击者先行动。
  畏缩专项12 passed，王者之证专项6 passed，头锤顺序专项
  1 passed。初次全量2007 passed /1 failed /11 ignored：
  识破类型夹具依赖HYPER_FANG在固定种子必中，而原版命中率
  是90%。在该类型测试中保留+6命中以隔离概率，显式断言
  原数据accuracy=90；生产命中逻辑未改。
* 修订后全量2008 passed /0 failed /11 ignored，显式
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux
  debug-server构建与git diff --check通过。平台构建后
  仅修改上述类型测试前提，生产代码未再改。
  日志assets/recreation-single-flinch-{targeted,kings,order,
  full-initial,full,web,linux}.log。
* 限制：上述完整RNG接入断言覆盖普通类型存活目标；尚未
  证明类型无效路径的暴击/伤害波动全部抽签与原版一致。
  单打接触特性仍在提前的riders阶段处理，其倒下/替身/
  状态顺序和其他附加效果、OHKO接触入口、原版动画与打印
  时序仍需继续校准。完整剧情、活动与全平台复刻未完成，未发布。


单打接触状态与迷人之躯的伤害门槛（2026-10-09）：

* 对照ABILITYEFFECT_ON_DAMAGE的EFFECT_SPORE/POISON_POINT/
  STATIC/FLAME_BODY/CUTE_CHARM（battle_util.c:1997-2084）及
  SetMoveEffect状态门槛（battle_script_commands.c:2132-2337）。
  四种状态特性和迷人之躯移出提前生成的riders，在实际HP/
  替身结算后、王者之证之前调用contact_status_after_hit。
  仅接触身体伤害且攻击者存活时进入抽签；替身（包括击破
  替身）不抽签，攻击者自己的替身不阻挡能力状态。
* 静电/火焰之躯/毒刺/孢子允许防守方倒下后触发；迷人之躯
  要求防守方存活，先检查HP再抽Random()%3，随后检查性别、
  无性别、迟钝和已有迷恋。状态抽签后再检查已有状态、
  类型/能力免疫。能力状态绕过Safeguard/Shield Dust。
  孢子仍为Random()%10和Random()&3重抽零值，但睡眠时长
  仅在免疫/已有状态/Uproar判定接受后抽，成功睡眠取消
  多回合动作；Soundproof绕过Uproar的睡眠阻挡。
* 接触状态成功后按MOVEEND_ATK_SYNCHRONIZE接入同步反射，
  仅毒/烧伤/麻痹反射，拒绝倒下、已有状态或免疫的接收方，
  不新增随机数。当前提示仍复用StatusInflict/原迷恋文案，
  原版能力来源、同步失败提示及打印时序未在本轮完成。
* 3项新增专项：26624组状态能力/双方/十三种门槛/256种子，
  核对状态、同步反射、取消动作及完整RNG，覆盖孢子三种
  结果和四种睡眠时长；432组迷人之躯门槛与完整RNG；
  288组实际SCRATCH plan_turn覆盖双方、静电/迷人之躯、
  正常/破替身/致命命中，核对状态、迷恋及完整RNG。
  三项专项均通过；既有头锤抽签顺序专项亦通过。
* 初次全量2009 passed /2 failed /11 ignored，两个旧夹具
  将毒属性NIDORAN_M当作可中毒：毒刺的中毒集合实际为空，
  孢子毒结果15/23/31应免疫。保留原物种与种子，将这三组
  明确断言为None；其余静电、烧伤及孢子睡眠/麻痹的固定
  种子断言保留。生产概率未改。修订后全量2011 passed /
  0 failed /11 ignored，CARGO_EXIT=0及外层exit0。
* Web debug WASM、Linux debug-server构建和git diff --check
  通过；构建后仅修订上述#[cfg(test)]前提，生产代码未再改。
  日志assets/recreation-single-contact-{gates,cute,pipeline,
  order,full-initial,full,web,linux}.log。
* 限制：ROUGH_SKIN仍在旧的提前riders阶段，其攻击者倒下/
  健康替补/双倒下处理尚未修正；目标tryfaintmon与接触提示
  的完整顺序仍需重构，OHKO接触入口仍待接入；单打混乱与
  主状态的表示、其他附加效果、普通类型无效的完整RNG及
  原版动画/打印亦待校准。完整剧情、活动与全平台复刻未完成，
  未发布。


单打粗糙皮肤身体命中、整队胜负与替补（2026-10-09）：

* 对照ABILITY_ROUGH_SKIN（battle_util.c:1982-1996）、
  BattleScript_RoughSkinActivates的datahpupdate/tryfaintmon
  以及checkteamslost/HandleFaintedMonActions。移除提前riders
  中的粗糙皮肤扣血和直接Won/Lost，改在实际HP/替身结算后、
  接触状态与攻击者道具之前调用rough_skin_after_hit。
  仅有效接触身体伤害且攻击者存活时触发；击破替身仍不
  触发，攻击者自己的替身不保护自身，防守方倒下仍触发。
* 扣maxHP/16、最少1；Bide累计完整chip而非当前HP截断值，
  不覆盖Counter/Mirror Coat的物理/特殊伤害记录。不抽RNG。
  倒下时只宣布攻击者Faint并记录待处理状态，不在hook中
  直接结束。任一方在粗糙皮肤接触后倒下，会停止本轮剩余
  strike，避免已倒下成员或立即换入的敌方替补继续旧动作。
* finish_turn在目标伤害/旧目标尾部处理后重新检查整队，
  覆盖仍有健康替补、单队耗尽和双队耗尽（Drew）。仍有双方
  可战斗成员时，将接触倒下状态带入endturn_tables的存活
  快照，在回合末伤害之后复用resolve_residual_faints/
  faint_tail安排替补；新换入敌方不承受旧成员的回合末状态。
* 4项新增回归：96组隔离身体门槛/HP边界/Bide完整chip/
  Counter记录/零RNG；32组真实SCRATCH回合覆盖双方攻击、
  攻击者/目标是否倒下、双方是否有健康替补，核对唯一
  胜负、Faint次数、替补与旧动作截止；8组实际双方替身
  组合，验证攻击者替身与被击破目标替身的差异；1组
  粗糙皮肤倒下后对方再因中毒倒下的真实回合，验证中毒
  在替补之前，带毒敌方替补当轮保持原HP。四项通过，
  粗糙皮肤专项10 passed /0 failed。
* 应用全量2015 passed /0 failed /11 ignored，CARGO_EXIT=0
  及外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-single-rough-skin-
  {gates,targeted,full,web,linux}.log。
* 限制：本轮未完成目标tryfaintmon、粗糙皮肤提示、Grudge/
  Destiny Bond等特殊脚本之间的全部原版顺序，亦未验证这些
  特殊脚本的组合；旧目标尾部仍有独立替补逻辑，需继续统一。
  接触能力来源文案、OHKO接触入口、混乱/主状态共存、其他
  附加效果、普通类型无效完整RNG、动画及打印时序等仍有
  缺口。完整剧情、活动和全平台复刻尚未完成，未发布。


单打tryfaintmon、怨念、同命与接触顺序（2026-10-09）：

* 对照Cmd_tryfaintmon（battle_script_commands.c:2831-2916）、
  BattleScript_DestinyBondTakesLife:3332-3339与GrudgeTakesPp:
  3602-3605。堆栈顺序为怨念扣PP/提示→同命带走攻击者及
  攻击者倒下→目标倒下→招式结束接触特性。新增
  target_faint_before_contact，在普通伤害HP结算/附加畏缩
  之后、粗糙皮肤/接触状态/道具之前执行，保留攻击者存活
  门槛及STRUGGLE不受怨念影响。目标未倒下时不执行。
* 主流程目标倒下只宣布一次；原目标尾部保留经验与替补
  工作并抑制重复Faint。同命带走攻击者后，粗糙皮肤和
  接触状态以攻击者HP=0拒绝，不额外扣血/抽签/重复倒下。
  已倒下攻击者不再进入后续自伤扣血分支。
* 待处理倒下/动作截止字段从rough_skin_*重命名为
  move_end_*，同命复用前轮整队胜负与回合末替补检查，
  不在同命脚本内立刻换人。修正旧夹具要求野生对手整队
  耗尽后仍换入玩家替补的预期：玩家还有健康成员则直接Won，
  不额外AutoSwitchBackup。
* 将延迟的一击必杀结果文字移至该目标倒下入口之前，
  保留零伤害存活路径末尾的结果输出。Explosion仍由已有
  专用finish_explosion管理，不调用这个普通目标倒下入口。
* 新增64组隔离堆栈回归，覆盖双方、怨念/同命组合、攻击者
  存活、STRUGGLE和目标存活，核对PP、精确消息/Faint顺序、
  待处理位及零RNG；16组真实SCRATCH回合覆盖双方、怨念/
  同命、粗糙皮肤是否致命，核对唯一倒下、提示顺序、同命
  抑制粗糙皮肤，以及双方有健康替补时无错误End。
  堆栈专项1 passed，组合专项1 passed，既有怨念/同命专项
  2 passed，粗糙皮肤专项10 passed。
* 应用全量2017 passed /0 failed /11 ignored，CARGO_EXIT=0
  及外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-single-faint-order-
  {stack,combinations,existing,skin,full,web,linux}.log。
* 限制：尚未统一所有普通目标尾部的替补与经验流程；自伤
  招式的自伤与接触先后顺序、特殊招式调用渠道的原始PP槽、
  爆炸等专用路径仍需继续核对。能力来源文案、OHKO接触
  完整覆盖、混乱/主状态共存、其他附加效果、类型无效RNG
  和动画/打印仍有缺口。完整剧情、活动和全平台复刻未完成，
  未发布。


### 2026-10-09 单打反作用力：实际HP损失与目标倒下前结算

* 对照原版battle_scripts_1.s:896-900、3899-3910及
  battle_script_commands.c:1751-1850、2508-2515、2711-2718：
  反作用力由seteffectwithchance执行，在目标tryfaintmon、
  moveend接触特性之前；取gHpDealt的1/4或DOUBLE_EDGE的1/3，
  至少1HP。gHpDealt为目标本体或替身实际损失，溢出伤害
  与存活修正前伤害不作为反作用力基数。
* 新增recoil_before_target_faint，双方普通命中分支保存替身
  命中前HP，在存活修正后以本体/替身实际差值调用。石头脑袋
  豁免普通反作用力，挣扎仍自伤。攻击者自身替身不吸收自伤。
  PASSIVE_DAMAGE不覆盖双倍奉还/镜面反射记录，但未设置
  SKIP_DMG_TRACK，仍按完整自伤量加入忍耐累计伤害。
* 删除原来位于目标倒下、接触和换人之后的重复自伤尾部。
  自伤提示先于攻击者倒下；致命自伤复用move_end待处理位，
  不在自伤脚本内立即判胜负/换人。之后目标倒下仍宣布，
  怨念、同命、粗糙皮肤及接触状态通过攻击者存活门槛拒绝。
* 新增288组隔离回归：双方、四种招式、石头脑袋、六种实际
  HP损失、三种攻击者HP，检查比例、最小扣血、零RNG、
  忍耐及反伤记录、待处理倒下。24组真实回合覆盖双方、
  三种自伤招式、小替身/本体、致命/非致命自伤、怨念和同命，
  检查消息/倒下顺序、触发抑制、替身实际自伤及整队仍可战斗。
* 专项2 passed；应用全量2019 passed /0 failed /11 ignored，
  CARGO_EXIT=0及外层exit0。Web debug WASM、Linux debug-server
  构建及git diff --check通过。日志assets/recreation-single-recoil-
  {targeted,full,web,linux}.log。
* 限制：普通目标尾部经验与替补流程仍未全面统一；吸取/污泥浆、
  爆炸等独立结算、能力文案与动画/打印节奏仍需核对。
  完整剧情、活动内容、所有平台复刻仍未完成，未发布。


### 2026-10-09 单打吸取：实际转移量、污泥浆与倒下顺序

* 原版证据：battle_scripts_1.s:325-365的EffectAbsorb先
  datahpupdate目标、negativedamage、污泥浆符号翻转、
  datahpupdate攻击者/打印，再tryfaintmon攻击者→目标。
  battle_script_commands.c:6643-6650取gHpDealt/2，至少1HP；
  gHpDealt是本体/替身实际HP损失，包括存活修正及溢出截断。
* 新增drain_before_target_faint，共用前轮保存的本体/替身
  实际HP差值，移至目标怨念/同命/倒下之前；删除旧尾部
  按名义伤害吸取及直接End胜负分支。回血以饱和加法计算并
  截至maxHP。污泥浆致命伤害先打印、宣布攻击者倒下，再
  处理目标；复用move_end待处理位检查双方整队与替补。
* 食梦脚本（battle_scripts_1.s:427-464）没有污泥浆跳转，
  明确排除该反伤；保留已有睡眠/目标替身使用门槛。
  污泥浆只设置IGNORE_SUBSTITUTE，没有PASSIVE_DAMAGE：
  本轮补齐按实际攻击者HP损失更新物理/特殊反伤记录，
  忍耐仍累计完整扣血量。普通回血不写这些记录、不抽RNG。
* 360组隔离测试覆盖双方、吸取/食梦/普通招式、污泥浆、
  伤害分类、零到u16上限的实际损失、攻击者不同HP与自身
  替身，检查回血上限、最小转移、食梦例外、忍耐和反伤
  记录、倒下和零RNG。24组真实回合覆盖小替身/本体、
  食梦、致命/非致命污泥浆、怨念和同命，核对转移→特殊
  倒下顺序、整队仍可战斗时无End，以及存活者实际HP。
  8组真实忍耐回合核对实际损失0/3时仍仅转移1HP。
* 专项3 passed；既有污泥浆专项5 passed；全量2022 passed
  /0 failed /11 ignored，CARGO_EXIT=0与外层exit0。
  Web debug WASM、Linux debug-server构建及git diff --check
  通过。日志assets/recreation-single-drain-
  {targeted,existing,full,web,linux}.log。
* 限制：受伤标记与反伤伤害桶的统一仍需核对；普通目标尾部
  经验/替补、Color Change及道具先后、食梦文案、HP动画时机
  和双打对应路径仍需审计。完整剧情、活动与全平台复刻
  尚未完成，本轮未发布。


### 2026-10-09 单打受伤判定：真气拳与报复共用伤害桶

* 原版battle_script_commands.c:8757-8763的jumpifnodamage
  读取physicalDmg/specialDmg非零，8946-8956的报复还核对
  伤害来源为当前目标；单打的本体受击与污泥浆均由唯一
  对手记账。替身不写这两个桶；PASSIVE_DAMAGE的反作用力
  与粗糙皮肤同样不覆盖已有记录。
* 删除player/enemy_hurt_this_turn的独立布尔值，新增
  took_body_damage读取已有双倍奉还/镜面反射实际HP损失
  记录。真气拳与报复统一使用该判定，消除替身命中甚至
  打破替身时错误打断真气拳/报复加倍的差异；实际损失为0
  不触发，污泥浆第二次HP更新自然计入，回合开始清空记录。
* 对照BattleScript_EffectFocusPunch:2255-2261，失去集中力
  仅扣PP、打印，不执行attackstring或攻击动画。删除旧的
  零伤害Step::Attack；补齐这个早返回原本漏掉的PP消耗，
  遵循压迫额外扣除及rebound/followup免扣门槛。
* 8组伤害桶测试覆盖双方、物理/特殊桶组合、回合清空及
  反作用力/粗糙皮肤/污泥浆连续记账；24组真实真气拳回合
  覆盖双方、物理/特殊来袭、本体/小替身破裂/大替身、压迫，
  核对是否中断、是否产生攻击步骤、PP及伤害记录。
  12组真实报复回合比较本体与两种替身伤害，确认仅本体
  受伤加倍。三个专项各1 passed，既有真气拳专项1 passed。
* 应用全量2025 passed /0 failed /11 ignored，CARGO_EXIT=0
  与外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-single-damage-gates-
  {buckets,focus,revenge,existing,full,web,linux}.log。
* 限制：双打须保留每个伤害桶的原始来源及目标身份，尚需
  对照核验；真气拳准备提示/动画与原版失去集中力文案等
  显示时机仍需补齐。普通目标经验/换人及能力/道具先后仍
  未全面统一，完整剧情、活动与全平台复刻未完成，未发布。


### 2026-10-09 双打真气拳/报复：本体伤害及实际目标来源

* 核对原版battle_script_commands.c:8757-8763的jumpifnodamage
  与8946-8956的doubledamagedealtifdamaged，以及
  battle_scripts_1.s:2255-2261、2409-2411。双打此前没有
  真气拳打断与报复加倍专用分支，均作为普通攻击执行。
* 在动作取消/PP处理之后、attackstring之前加入真气拳
  判定：任一物理/特殊本体伤害桶非零即失去集中力，不打印
  used、不更新last_printed_move、不进入攻击/命中RNG。
  保留已经发生的PP及压迫额外消耗；消息采用原版
  sText_PkmnLostFocus的带名字两行格式。
* 伤害流程加入报复倍率：分别检查took_phys/physical_source
  与took_spec/special_source，非零且来源等于实际目标时
  加倍。在pick_target之后比较，因此看我嘛重定向后的目标
  才参与；选中的队友也按原版来源判定，不把所有本回合
  受伤泛化为任意目标加倍。新增分支不抽RNG。
* 48组真实先受击→真气拳动作覆盖双方两个槽位、物理/特殊
  来袭、队友/对手来源、本体/小替身破裂/大替身，检查中断、
  提示、唯一PP消耗及压迫、last_printed_move和失败零RNG。
  288组报复动作与同种无伤害记录控制组比较，覆盖双方槽位、
  两个对手或队友目标、来源缺失/另一个对手/队友、两个
  分类及不同来源并存、看我嘛重定向，核对实际目标伤害
  倍率及精确RNG状态。两个专项各1 passed。
* 应用全量2027 passed /0 failed /11 ignored，CARGO_EXIT=0
  与外层exit0；Web debug WASM、Linux debug-server构建及
  git diff --check通过。日志assets/recreation-double-damage-gates-
  {focus,revenge,full,web,linux}.log。
* 限制：真气拳准备提示/动画和整回合开场排序仍需补齐；
  双打吸取/污泥浆与反作用力、怨念/同命的结算顺序和记录
  更新尚需继续对照，不能由本轮普通本体受击测试推定完成。
  完整剧情、活动内容、全平台复刻仍未完成，本轮未发布。


### 2026-10-09 双打攻击者HP：反作用力/吸取在目标倒下前执行

* 对照原版EffectAbsorb:325-365、EffectDreamEater:427-464、
  MoveEffectRecoil:3899-3910，以及battle_script_commands.c的
  negativedamage:6643-6650、RECOIL_25:2508-2515、RECOIL_33:
  2711-2718。双打原来在目标倒下/接触/道具之后用名义伤害
  自伤或吸取，替身提前返回则完全跳过这些效果。
* 新增user_hp_before_target_faint，本体存活修正后取实际HP
  差值，替身取实际损失；两条路径均在接触/道具前执行。
  普通自伤1/4、DOUBLE_EDGE补齐1/3、吸取1/2，至少1HP。
  石头脑袋豁免普通反作用力，挣扎仍自伤；自身替身不吸收
  扣血；回血使用饱和加法并封顶maxHP。
* 反作用力PASSIVE_DAMAGE保留物理/特殊反伤记录，污泥浆
  更新实际攻击者损失及目标来源；两种扣血均向忍耐记录
  完整伤害与原始目标来源。食梦独立脚本不触发污泥浆，
  并补齐目标替身拒绝门槛。
* 攻击者自伤提示→攻击者倒下→目标怨念/同命/倒下→接触。
  修正原来先打印目标倒下再处理怨念/同命的顺序；同命
  立即宣布攻击者倒下，复用faint_announced避免回合末重复。
  源攻击者已倒下时怨念/同命/接触特性通过存活门槛拒绝。
  怨念同步归零匹配的party_moves槽，临时变身/复制保留
  现有永久槽保护；经验/替补继续由已有回合末流程完成。
* 960组隔离回归覆盖双方槽位、六种招式、五种实际损失、
  两种攻击者HP、石头脑袋、污泥浆、自身替身、记录及零RNG。
  112组真实动作覆盖小替身/本体、四类招式、致命/非致命
  自伤、怨念/同命、粗糙皮肤/污泥浆，核对消息、唯一倒下
  顺序、PP持久记录及存活HP。48组真实忍耐回合核对实际
  损失0/3仍仅转移1HP；8组食梦替身门槛核对无HP变化、
  扣PP与零命中RNG。专项3 passed，既有石头脑袋1 passed。
* 全量2030 passed /0 failed /11 ignored，CARGO_EXIT=0及
  外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-double-user-hp-
  {targeted,existing,full,web,linux}.log。
* 限制：招式动画/HP变动时机、原版能力来源文案、零本体
  损失时接触门槛、特殊调用渠道原始PP槽，以及所有普通
  经验/替补路径仍需核对。完整剧情、活动和全平台复刻未
  完成，本轮未发布。


### 2026-10-09 零本体伤害：接触特性/变色/王者之证门槛

* 原版include/battle.h:478的TARGET_TURN_DAMAGED读取
  gSpecialStatuses目标的physicalDmg/specialDmg非零；
  battle_util.c:1966-2083的变色、粗糙皮肤和接触状态能力、
  :2995-3007的王者之证均先检查此门槛再触发或抽签。
  SpecialStatusesClear（battle_main.c:3657-3668、4457）按
  动作清空，不能用跨动作累计的受伤标记替代当前实际损失。
* 单打普通命中在目标存活修正/目标倒下处理之后，以命中前
  本体HP差及未命中替身为门槛调用粗糙皮肤、接触状态能力
  与王者之证。1HP忍耐、气势头巾等实际损失为0时拒绝，
  不因名义伤害>0额外扣血、附状态、抽能力/王者之证RNG。
* 单打变色块移至存活修正和目标倒下处理之后，与接触能力
  共用实际本体损失门槛；补齐STRUGGLE排除。解决此前
  替身命中错误变色，以及先扣至0、后忍耐至1的非零损失
  命中被误判为目标已倒下、漏掉变色的问题。
* 双打move_end_other_hook主流程传入当前目标实际本体损失，
  其零伤害入口统一挡住变色和接触能力；既有双打道具路径
  本身已用实际损失并在0时返回，专项验证保持一致。
  不改变前轮吸取/反作用力脚本最小1HP规则。
* 单打56组、双打112组真实动作与无特性/无道具控制组比较，
  覆盖双方、双打槽位、1HP忍耐/小替身破裂、七种接触或
  变色能力、王者之证，核对本体/攻击者HP、类型、消息和
  精确RNG状态。单打8组、双打16组真实变色动作覆盖忍耐
  实际损失0/3与挣扎，检查变色在存活消息之后及排除条件。
  零伤害门槛专项2 passed；变色相关专项8 passed。
* 全量2034 passed /0 failed /11 ignored，CARGO_EXIT=0及
  外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-contact-zero-
  {gates,color,full,web,linux}.log。
* 限制：完整多次命中/特殊调用渠道的所有moveend门槛仍需
  继续审计；原版能力来源文案、动画/HP变动/打印时机及
  普通经验/替补流程尚未全面统一。完整剧情、活动内容与
  全平台复刻仍未完成，本轮未发布。


### 2026-10-09 单打贝壳之铃：实际损失及存活门槛

* 核对battle_util.c:3013-3031的HOLD_EFFECT_SHELL_BELL：
  SpecialStatuses.dmg非零且非0xFFFF、攻击者与目标不同、
  攻击者存活且未满HP时取记录/8，整除0才按1回血；
  ItemHealHP_Ret（battle_scripts_1.s:4327-4334）忽略自身
  替身，使用sText_PkmnsItemRestoredHPALittle两行提示。
* 单打原本直接按名义damage/8回血，导致本体/替身溢出
  伤害放大回血、忍耐实际损失0时仍回1HP，且无道具提示。
  新增shell_bell_after_hit，双方命中分支按本体或替身实际
  HP差调用，拒绝0/0xFFFF、倒下、满HP及未持有道具。
  回血饱和加法封顶maxHP，不计入忍耐或物理/特殊反伤记录，
  不消费道具和RNG，增加带攻击者名称的原版两行提示。
* 调用位于接触能力之后，保留粗糙皮肤先扣血、贝壳之铃
  再回血；同命或接触反伤致命后拒绝回血。核验爆炸流程在
  命中前已把攻击者HP设0，同样通过存活门槛拒绝。
* 112组隔离测试覆盖双方、七种实际损失（含0及哨兵）、
  四种HP、是否持有道具、自身替身、回血上限、提示、
  伤害记录及零RNG。16组真实回合覆盖溢出击倒、小替身、
  替身8HP、忍耐实际损失0/3、同命、致命/非致命粗糙皮肤，
  核对精确回血、提示及先后、道具保留。专项2 passed；
  既有持有道具测试1 passed。
* 全量2036 passed /0 failed /11 ignored，CARGO_EXIT=0及
  外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-single-shell-bell-
  {targeted,existing,full,web,linux}.log。
* 限制：多次命中时原版SpecialStatuses.dmg首击记录保留及
  道具触发后清零仍需独立核对；道具动画、HP变动和打印
  帧序、双打提示文案及特殊调用渠道尚未全面统一。
  完整剧情、活动和全平台复刻未完成，本轮未发布。


### 2026-10-09 多次命中贝壳之铃：保留首击记录至成功回血

* 原版Cmd_datahpupdate（battle_script_commands.c:1763-1849）
  仅在SpecialStatuses.dmg为0时记录本体或替身实际损失；
  贝壳之铃成功触发后将该记录清零（battle_util.c:3027）。
  MultiHitLoop每击moveendto MOVEEND_NEXT_TARGET包含道具
  钩子（battle_scripts_1.s:606-649），但不自动清空首击记录。
* 修正前轮按当前击实际损失调用贝壳之铃的剩余差异：满血
  攻击者先击破小替身时无回血，记录仍保留；下一击命中
  本体后遭粗糙皮肤扣血，此次回血应使用此前替身损失，
  成功后才为第三击重新记录。本轮单打HitSeries增加局部
  bell_record，shell_bell_after_hit返回实际触发结果决定清零。
* 双打strike_with_fixed_damage使用按目标/序列局部记录，
  每击传递至strike_once；保留首个非零损失，成功道具回血
  后清零。普通单击同样在局部记录内完成，不泄漏至下次
  动作。王者之证继续读取当前击实际损失，零损失不处理
  道具，避免把贝壳之铃的保留记录误用于畏缩门槛。
* 新增单打8组、双打8组真实TRIPLE_KICK回归，覆盖双方、
  双打两个槽位、满血/未满血、先替身后本体/直接本体及
  粗糙皮肤。单打逐击检查MultiAttack前后HP快照和回血次数；
  双打用最后物理记录与目标总损失还原中间命中，检查精确
  最终HP和2/3次回血提示。两者与无道具控制组精确比较
  RNG状态，专项2 passed；既有单打贝壳之铃2 passed。
* 全量2038 passed /0 failed /11 ignored，CARGO_EXIT=0与
  外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志assets/recreation-multi-shell-bell-
  {targeted,existing,full,web,linux}.log。
* 限制：多目标/特殊调用的其他SpecialStatuses记录生命周期、
  完整道具/接触钩子门槛，以及动画/HP/打印帧序仍需继续
  核对。双打道具提示文案尚未统一原版。完整剧情、活动与
  全平台复刻未完成，本轮未发布。


### 2026-10-09 真气拳回合准备：固定编号顺序与单打原版动画脚本

* 原版CheckFocusPunch_ClearVarsBeforeTurnStarts（battle_main.c:3670-3688）
  在普通行动前遍历原生battler id；选中FOCUS_PUNCH且非睡眠、
  非懒惰休息、非noValidMoves时运行准备脚本，并不按速度排序。
  BattleScript_FocusPunchSetUp（battle_scripts_1.s:3649-3655）先清空
  消息，再播放B_ANIM_FOCUS_PUNCH_SETUP，打印两行tightening focus提示。
* 单打plan_turn_action在行动步骤前按玩家、对手顺序加入准备阶段，
  换人分支同样保留对手准备；不出招、睡眠、休息、HP为0、全PP
  耗尽或STRUGGLE不准备。冻结与麻痹不提前取消准备，不抽战斗RNG。
  通过PlayLabelAnim调用已有General_FocusPunchSetUp原版动画脚本，
  清除旧消息及pending_hit/strike_show_side/strike_result，避免准备
  动画带入上一次伤害的HP与结果步骤；动画结束后打印两行提示。
* 双打resolve_turn在continue_turn前加入准备提示，按玩家左、对手左、
  玩家右、对手右顺序，独立于actions数组排序与速度。换人、道具、
  睡眠、休息、HP为0、全PP耗尽及STRUGGLE排除；经验结算后的
  continue_turn不重复准备。本轮双打仍使用消息队列，未接入准备动画。
* 新增4项回归：单打双方各8组准备门槛、原版动画label及旧伤害状态
  清理；敌方更快时准备仍为玩家先、受击失焦仍只扣一次PP；双打
  4槽位各8组门槛与打乱actions后的原生编号顺序；真实resolve_turn
  中4条准备提示全部早于普通动作。准备函数的RNG状态与调用数不变。
  专项4 passed，既有失焦/替身/PP回归3 passed。
* 全量2042 passed /0 failed /11 ignored，CARGO_EXIT=0与外层exit0；
  Web debug WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-focus-setup-{targeted,existing,full,web,linux}.log。
* 限制：noValidMoves在原版来自完整CheckMoveLimitations，本轮只
  处理全PP耗尽及已选STRUGGLE；定身法、无理取闹、挑衅、封印、
  再来一次、专爱头巾组合导致全招式不可用的选择/挣扎流程仍需统一。
  HITMARKER_RUN与换人/道具选择时序尚需审计。单打动画脚本已接入，
  声音、颜色、精灵及逐帧打印时序尚未完成画面对照；双打动画待补。
  完整剧情、活动与全平台复刻未完成，本轮未发布。


### 2026-10-09 单打选招限制：拒绝非法选择、全部不可用时挣扎

* 原版CheckMoveLimitations（battle_util.c:361-400）统一读取PP、定身法、
  无理取闹、挑衅、封印、再来一次和专爱头巾；AreAllMovesUnusable
  （:405-424）在选择FIGHT后先检查全部槽位，全部不可用时显示
  NoMovesLeft选择脚本，行动阶段以STRUGGLE替代（battle_main.c:3982）。
  仍有可用招式时再来一次直接确定动作，不打开招式菜单（:3156-3163）。
* 单打新增双方共用move_limited/all_moves_unusable，用于FIGHT入口、
  单打AI初始掩码、AI无可用招式回退及真气拳准备门槛。对手全部不可用
  时不再先运行AI打分/随机选择而重复选中非法招式，直接返回STRUGGLE。
  这也补齐了前轮单打准备阶段只判断全PP耗尽的缺口。
* TrySetCantSelectMoveBattleScript（battle_util.c:302-358）对非法选择
  按定身法→无理取闹→挑衅→封印→专爱头巾→PP顺序覆盖提示。
  单打MoveSelect现用原版两行提示，不消耗回合；选招消息有独立等待
  状态，隐藏动作/招式菜单，打印未完成时按键快进，打印完成后A/B返回
  原光标。无招式可用提示完成后A/B确定STRUGGLE，PP选择道具保留
  原有流程。无理取闹的选择拒绝同时执行CancelMultiTurnMoves。
* 专爱头巾锁定招式耗尽PP不应解除锁定：MOVEEND_CHOICE_MOVE的
  原版重扫（battle_script_commands.c:4155-4161）仅检查招式是否仍在
  moveset。本轮单打保留耗尽PP的锁定，选择流程使用STRUGGLE，
  再来一次与直接调用的专爱锁定也不再覆盖已经确定的STRUGGLE。
* 新增3项真实输入回归：7组全招式不可用的FIGHT提示/确认/挣扎/PP与
  真气拳准备检查；6组叠加限制的原版提示优先级、绘制窗口遮挡、返回
  光标和随后合法TACKLE动作；再来一次自动选招及对手7组全部不可用
  时不抽AI随机数。提示/拒绝期间精确核对HP、PP、限制计时和RNG。
  专项3 passed，既有真气拳准备2 passed，相关旧回归9 passed。
* 首次全量2041 passed /4 failed /11 ignored：4项旧用例把下一回合
  无可用招式的预期写成持续失败。对照原版修正为下一回合STRUGGLE；
  保留本回合已选GROWL遭新TAUNT/DISABLE的取消行动检查，并新增
  无理取闹后STRUGGLE不扣GROWL PP、下一回合GROWL恢复可选的检查。
  保留日志assets/recreation-move-selection-full-first.log。
* 最终全量2045 passed /0 failed /11 ignored，CARGO_EXIT=0与外层
  exit0；Web debug WASM、Linux debug-server构建及git diff --check
  通过。日志assets/recreation-move-selection-{compile,targeted,existing,
  full,web,linux}.log。代码仅最后调整了说明注释，未改变验证后的行为。
* 限制：本轮为单打选择流程；双打的菜单拒绝、完整无招式可用判断、
  随机目标与专爱耗尽PP锁定仍待统一。未实现自定义谜之果的持有物
  效果替代，尚未通过ROM截图/输入逐帧对照证明选择脚本的时序与音效
  完全一致；再来一次与接棒的交互及特殊调用渠道仍需继续审计。
  完整剧情、活动和全平台复刻未完成，本轮未发布。


### 2026-10-09 双打选招限制：挣扎两阶段目标与槽位内拒绝提示

* 原版CheckMoveLimitations（battle_util.c:361-400）覆盖PP、定身法、
  无理取闹、挑衅、双方封印列表、再来一次及专爱头巾；本轮双打新增
  move_limited/all_moves_unusable，用于FIGHT入口、敌方候选招式与
  无可用招式回退，以及真气拳准备门槛。敌方仍有合法替代招式时不再
  因为仅过滤PP而重复选择非法招式；全部不可用时回退STRUGGLE。
* AreAllMovesUnusable（battle_util.c:405-424）在双打选招阶段无条件
  抽一次Random() & BIT_FLANK，临时目标可以是缺席槽位。行动阶段
  HandleAction_UseMove（battle_main.c:3982-3987）又调用GetMoveTarget
  （battle_util.c:3054-3095）重新确定STRUGGLE目标，跟随看我嘛，或
  按原生编号Random()%4拒绝自身/同侧/缺席目标。本轮struggle_action
  实现临时目标抽取，continue_turn在存活行动的execute_action前按
  原版重新确定目标；既不沿用临时目标，也不以均匀活目标数组代替
  原版拒绝抽样。无活目标返回None，已有胜负检查负责结束回合。
* 玩家两个槽位选择FIGHT时先检查全招式不可用，显示原版两行
  “has no/moves left!”并等待A/B，确认后提交STRUGGLE再进入下一槽位
  或结算；PP不从moveset扣除。再来一次仍有可用招式时直接提交锁定
  招式，不打开招式或目标菜单。显式STRUGGLE提交API同样允许无PP
  回退动作；原有直接提交其他动作的接口仍供预选动作/测试渠道使用。
* 招式菜单新增原版选择拒绝提示，按定身法→无理取闹→挑衅→封印→
  专爱头巾→PP的覆盖顺序；选择消息期间隐藏菜单窗口、显示等待箭头，
  A/B返回原槽位及光标，方向键不推进。无理取闹拒绝执行
  CancelMultiTurnMoves。专爱锁定重扫仅检查招式是否仍在moveset，
  不再因PP耗尽清除；continue_turn的再来一次不覆盖STRUGGLE，
  也不改写道具/换人动作。缺席敌方槽位不再抽取选招随机数。
* 新增5项回归：两个玩家槽位各7组全部不可用条件的真实FIGHT输入、
  临时目标/RNG、等待确认、整回合STRUGGLE、PP与准备提示；两个
  槽位各6组叠加拒绝优先级、绘制菜单遮挡、返回光标、不推进HP/PP/
  回合/RNG、后续合法TACKLE目标选择；两个敌方槽位各7组无招式
  可用时只抽临时目标及缺席槽位不抽RNG；再来一次自动提交与两槽位
  各5组敌方合法替代招式；双方×3种缺席布局×32种种子的行动目标
  拒绝抽样、看我嘛及无活目标RNG检查。专项5 passed，既有准备阶段
  2 passed。全部不可用与准备门槛已包含前轮仅判断全PP耗尽的缺口。
* 全量2050 passed /0 failed /11 ignored，CARGO_EXIT=0与外层exit0；
  Web debug WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-double-selection-{compile,targeted,full,web,linux}.log。
* 限制：双打选择消息沿用当前立即显示的文字界面，未实现与ROM逐字
  打印、快进、逐帧音效完全一致的控制器；准备动画仍待接入。普通
  双打AI仍为简化打分，完整原版AI脚本、评分掩码恢复、普通目标抽取
  时序及全部选择控制器尚未统一。自定义谜之果、特殊直接提交/调用
  渠道及再来一次与接棒的交互仍需审计。完整剧情、活动与全平台复刻
  未完成，本轮未发布。


### 2026-10-09 双打选招消息：接入逐字打印、等待箭头与确认音效

* 原版PlayerHandlePrintSelectionString复用PlayerHandlePrintString
  （battle_controller_player.c:2379-2400），以BattlePutTextOnWindow
  （battle_message.c:2715-2788）的文字速度启动B_WIN_MSG打印器，
  CompleteOnInactiveTextPrinter2等待打印器结束（:1291-1296）。
  选择提示的末尾\p等待新A/B并播放SE_SELECT（text.c:550-568）。
* 前轮MoveSelectionPage立即绘制全文并接受A/B，本轮改为持有现有
  BattleLearnPage控制码打印器及独立se_left。创建页面时按OPTION
  文字速度注册第一字，后续update_ui更新打印器，只有其确认完成
  才返回招式菜单或提交预先保存的STRUGGLE动作；该确认不额外增加
  学招消息的64帧等待。确认产生的音效交给已有pending_sfx通道。
* draw优先使用选择页打印器绘制已显示字符及等待箭头，保持动作/
  招式窗口隐藏，打印未完成时不显示等待箭头。箭头使用现有战斗
  字体/框体与9帧一相位的0/-1/0/+1像素节拍。A/B加速不能在打印
  最后一字的同一帧确认，打印完成后持续按住不提交，需新按键确认。
* 新增2项真实输入回归：双方玩家槽位×三个文字速度×无招式/非法
  选择共12组，逐帧按原版字距和换行停顿公式检查已显示字符数及
  完成门槛；打印期间不推进回合、不扣PP、不抽战斗RNG，四相位
  等待箭头和A/B确认后的单个SE_SELECT请求；分别用A、B逐字加速，
  检查最后字的新按键不会同帧提交、持续按住也不能关闭页面。
  音效检查只统计SE_SELECT，允许同时进行的送出哭声通道。
* 既有5项双打选招测试改为等待真实打印器完成后确认，仍覆盖提示
  优先级、菜单遮挡、槽位/光标、STRUGGLE两阶段目标、PP、RNG、
  再来一次与合法替代招式。既有专项5 passed，新增专项2 passed。
* 全量2052 passed /0 failed /11 ignored，CARGO_EXIT=0与外层exit0；
  Web debug WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-double-selection-printer-{targeted,new,full,web,
  linux}.log。
* 剩余已知差异：共享BattleLearnPage在打印过程中直接读取HELD
  来决定加速，而原版text.c:639-649先由JOY_NEW设置
  hasPrintBeenSpedUp，按键启动帧会清除delayCounter并返回，再由
  HELD维持。因此快进启动状态及该帧的计数器仍需在共享打印层统一；
  本轮不宣称加速输入的所有帧与ROM完全一致。选招脚本末尾\p的
  清窗/控制器返回帧尚需ROM逐帧对照，单打选择提示及双打其他消息
  通道仍待统一；双打准备动画、完整AI、完整剧情/活动和全平台复刻
  未完成，本轮未发布。


### 2026-10-09 战斗共享打印器：原版快进标志与字间/换行计数器

* 原版RenderText HANDLE_CHAR（text.c:638-666）先检查HELD与
  hasPrintBeenSpedUp；未启动快进时，只有非零delayCounter分支的
  JOY_NEW才设置标志并清零，该帧返回RENDER_UPDATE，不打印字符。
  字符已就绪时的NEW正常打印但不启动快进。AddTextPrinter
  （text_printer.c:70-85）注册时清零subUnion，标志不带入下一提示。
* 共享BattleLearnPage此前以HELD直接切换Dialogue.tick的per为1，
  快进启动帧会立即多打印一字，且丢失松开后的原始换行延迟。本轮
  增加独立delay_counter/newline_pending/sped_up，保持文字速度，
  按原版状态机推进：NEW清零但该帧不打印；启动后HELD每帧清零；
  松开恢复原字距，标志保留，之后HELD无需另一个NEW即可继续快进。
* CHAR_NEWLINE按RENDER_REPEAT在同一帧重新进入字间等待；快进
  只清计数器，不把原始textSpeed改为0，因此在快进打印行末后立即
  松开，下一行仍保留原版per-1的额外等待。Dialogue继续负责页面
  内容与控制码，PAUSE/WAIT_SE/滚动回调不读取快进按键、不清等待。
  确认音效、等待箭头及学招消息的确认后64帧等待保留原有通道。
* 新增2项共享打印器回归：三种速度×A/B检查未启动的HELD、NEW
  启动帧、已就绪字符上的NEW不启动、松开后的字距、再次HELD恢复、
  新提示标志清零；MID/SLOW×A/B检查快进行末后松开的下一行节拍、
  换行RENDER_REPEAT上的NEW、PAUSE和真实WAIT_SE字符串回调
  中NEW不启动快进。按原版源码推导各帧字符数，不以立即全文快进
  或只比较最终文字替代启动/释放时序。
* 既有双打加速输入测试修正首个NEW的预期：仍为原来的一字，该帧
  不提交动作，然后逐帧继续检查尾字按键不确认、持续按住不关闭与
  新按键确认的单个SE_SELECT。既有双打三速度/两槽位/两类提示
  的正常打印帧数及箭头检查仍通过。专项5 passed（2新增、3既有）。
* 全量2054 passed /0 failed /11 ignored，CARGO_EXIT=0与外层exit0；
  Web debug WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-battle-printer-latch-{targeted,full,web,linux}.log。
* 限制：本轮修正BattleLearnPage通道，单打一般提示/选招及其他
  Dialogue调用者尚需逐个统一。末尾PROMPT_CLEAR/EOS的计数器、
  清窗和控制器完成回调帧，以及其他控制码回调返回时序仍需ROM
  逐帧对照；不宣称整个文字系统已完全一致。双打准备动画、完整AI、
  完整剧情/活动和全平台复刻未完成，本轮未发布。


### 2026-10-09 双打选招末尾：PROMPT_CLEAR、EOS与控制器/脚本返回

* 原版CHAR_PROMPT_CLEAR（text.c:796-800）只进入CLEAR状态并初始化
  箭头，下一次打印器回调才调用TextPrinterWaitWithDownArrow；最后
  一个字与\p之间仍有textSpeed计数器。CLEAR确认后回到HANDLE_CHAR
  （:864-871），再经过计数器读取EOS（:813-814），RunTextPrinters
  才标记inactive（text_printer.c:123-139）。前轮在最后字立即等待，
  以及确认立即提交动作/返回菜单的行为均提前。
* BattleLearnPage新增明确的new_selection末尾模式，用于无尾部\p
  的展开选择消息；正文打印完成后按原版计数器读取PROMPT_CLEAR，
  该回调不读取确认按键，也不提前绘制等待箭头。Prompt回调接受NEW
  A/B并发SE_SELECT，确认后继续处理EOS，不再马上完成选择页。
  已启动的HELD快进仍可缩短EOS前的字间等待，但不能跳过之后状态。
* BattleMainCB1先运行gBattleMainFunc再运行控制器（battle_main.c:
  2203-2209），CB2运行打印器（:1447-1454）；因此EOS后的下一帧
  才能由CompleteOnInactiveTextPrinter2应答，再下一帧执行
  Cmd_endselectionscript，随后STATE_SELECTION_SCRIPT返还选择状态
  （:3367-3382）。本轮模式逐帧保留Controller→ScriptEnd→ScriptReturn
  三个回调，直到选择状态返回才交给现有双打菜单/行动入口。
* 清窗显示不能简单视为“立即消失”或“始终保留”：CLEAR填窗口缓冲，
  本身不调用CopyWindowToVram；箭头每9回调重画时却已排队拷贝同一
  tileData。CopyWindowToVram（window.c:223-239）经LoadBgTiles/
  RequestDma3Copy保存源指针（bg.c:184、dma3_manager.c:90-104），
  VBlank再读取该缓冲，因此由源码推导：确认恰遇箭头重画回调时，
  排队DMA会读到已清空的像素；其余回调保留上次显示的文字/箭头。
  本轮按这一相位条件冻结或清空消息显示，直到选择状态返回。
* 新增3项回归：FAST/MID/SLOW×A/B×三个箭头确认相位，检查最后字
  后的等待计数、读取\p同帧按键不确认、下一回调的单个SE_SELECT、
  EOS后per+3的返回时间、缓冲/显存显示分支与后续冻结；MID/SLOW
  已启动快进下的EOS缩短但仍保留三个控制器/脚本回调；两个玩家槽位
  ×三个速度×无招式/拒绝提示，共12组真实UI逐帧检查确认后仍不提交
  动作、不推进HP/PP/回合/RNG，直到返回状态才进下一槽位/结算或
  原光标招式菜单。原版普通脚本消息保留既有独立路径。
* 既有选择提示测试同步等待PROMPT_CLEAR及EOS/返回阶段，修正箭头
  首次绘制的相位；相关专项13 passed（3新增、10既有）。全量2057
  passed /0 failed /11 ignored，CARGO_EXIT=0与外层exit0；Web debug
  WASM、Linux debug-server构建及git diff --check通过。
  日志assets/recreation-selection-terminal-{targeted,full,web,linux}.log。
* 限制：本轮为双打原版\p选择提示的末尾模式；普通学招/其他EOS
  消息的完成与脚本等待尚未全量统一。显存分支来自源码指针/回调
  顺序推导，尚未以ROM逐帧截图证实全部场景；请求队列拥塞、返回
  选择状态后的菜单注册/DMA、四控制器整体选择/待机/行动调度仍需
  继续核对。单打提示、双打准备动画、完整AI、完整剧情/活动及全
  平台复刻未完成，本轮未发布。


### 2026-10-09 单打选招提示：共享打印器与原版末尾返回

* 单打“没有招式可用”与Disable/Torment/Taunt/Imprison/Choice Band/
  PP拒绝提示此前仍走typed_frames：NEW按键立即补完整页，下一次
  确认立即提交STRUGGLE或恢复招式菜单。本轮改用BattleLearnPage的
  new_selection模式，保留第一字注册、三档字间/换行计数、NEW在
  非零延迟时启动快进、HELD逐字加速与松键恢复原速的共享流程。
* SingleMoveSelectionPage保存打印器、STRUGGLE标记及SE等待状态；
  主更新转发打印器音效，只在EOS→Controller→ScriptEnd→ScriptReturn
  完成后进入原有行动入口或恢复原招式光标。最后字后的PROMPT_CLEAR
  读取回调不确认；Prompt只接受NEW A/B并发一次SE_SELECT。确认后
  普通放键需per+3回调，已启动的长按快进需4回调，不跳过控制器/
  脚本返回。依据与上一节相同：text.c:638-666、796-814、864-871，
  text_printer.c:123-139，battle_controller_player.c:1291与
  battle_main.c:3367-3382。
* 绘制改由共享打印器承担，避免旧typed_frames文字/箭头及菜单覆盖；
  确认后的清窗/保留显示沿用上一节按箭头重画相位推导的DMA行为，
  直到返回状态才恢复菜单。保留message元数据供现有检查使用。
* 新增2项真实单打UI回归：三速度×无招式/拒绝×三个确认相位，共
  18组，检查逐字注册、等待确认、单个音效、整段末尾返回帧数、
  实际底部绘制与清窗/保留显示、回调期间HP/PP/RNG稳定及光标/
  Disable计数保留；MID/SLOW×A/B检查早按不补整页、HELD逐字打印
  但不确认、NEW确认后仍经过4回调。既有全不可用和拒绝优先级测试
  改为等待真实打印与结束状态，Encore/AI选择回归保持通过。
* 专项5 passed；全量2059 passed /0 failed /11 ignored，CARGO_EXIT=0
  与外层exit0；Web debug WASM、Linux debug-server构建及
  git diff --check通过。日志：
  assets/recreation-single-selection-printer-{targeted,full,web,linux}.log。
* 限制：本轮只统一单打选招提示；普通单打战斗消息、学习/其他EOS
  消息仍有独立路径，不能据此称全部文字时序一致。确认清窗分支
  尚需ROM逐帧截图验证；菜单注册/DMA与全控制器调度、双打准备动画、
  完整AI、剧情/活动和全部平台仍未完成。本轮未发布或提交。


### 2026-10-09 双打气合拳：原版准备动画、提示等待与行动阻塞

* 原版CheckFocusPunch_ClearVarsBeforeTurnStarts按battler id逐个执行
  BattleScript_FocusPunchSetUp，再进入RunTurnActionsFunctions
  （battle_main.c:3670-3701）。此前双打仅在messages前排提示文字，
  continue_turn已提前消耗PP、进行伤害/RNG和回合末尾结算。本轮为
  每个准备提示附带位置/槽位事件，保存next=0的TurnContinuation；
  全部准备脚本完成后才进入动作结算。已有EXP/学招的中途暂停继续
  使用原有续行入口。无准备的回合保留现有路径。
* FocusSetupPage依次运行EMPTYSTRING3与waitmessage 1、通用动画、
  动画控制器应答、提示注册/打印、waitmessage 64、end2后的回调栈
  返回与下一battler扫描；最后扫描后下一帧再运行行动。原版脚本
  data/battle_scripts_1.s:3649-3655，消息battle_message.c:224/502，
  waitmessage与end2在battle_script_commands.c:2041-2060、3805，
  PopCallbacksStack在battle_main.c:3942-3955。活动页不接受page()
  快进，UI按键只交给逐字打印；头部准备事件尚未注册时不绘制其
  整页队列文字，避免动画前或两个准备脚本之间闪现下一条完整提示。
* 复用MoveAnim::from_label执行General_FocusPunchSetUp（原版
  data/battle_anim_scripts.s:10858-10871）：SE_M_DRAGON_RAGE，三次
  EndureEffect共15个能量粒子，ShakeMon2与BlendColorCycle红色循环。
  使用is_done判断脚本完成，tick的true表示仍在运行，不能作为结束。
  解释器使用双打四槽坐标与各槽物种图片偏移；渲染将其两侧模型的
  单个攻击者映射到实际槽位，只该宝可梦抖动/变色。四张宝可梦图片
  和粒子按原版subpriority 30/40/20/50排序，粒子相对攻击者的偏移
  随槽位映射（battle_anim_mons.c:1908-1922）。健康条不套用变色。
* TryHandleLaunchBattleTableAnimation在behindSubstitute且不属于
  ShouldAnimBeDoneRegardlessOfSubsitute时直接应答，气合拳准备不在
  例外列表（battle_gfx_sfx_util.c:208-263）。双打准备因此在现存
  sub_hp>0时跳过动画/音效，继续提示打印与固定等待，不跳过准备
  脚本。替身图像本身仍是双打整体绘制待补的一部分。
* BattleLearnPage新增new_script_wait：普通EOS保留末字后的延迟，
  下一回调控制器应答，再执行固定waitmessage计数；返回true对应
  下一脚本指令。空字符串EOS在注册帧完成。此模式没有确认箭头/
  SE_SELECT，NEW/HELD不能确认提示或缩短固定等待，仍共用原版
  字间/换行计数与快进锁存；原有选择、学招页面保持各自模式。
* 新增4项回归：三速度×四槽真实UI检查动画坐标、可见渲染变化、
  15粒子与无fallback生命周期、抖动/红色循环/音效声道、等待期间
  HP/PP/RNG稳定、注册前不闪整页及自动返回；四只同时气合拳按
  0/1/2/3准备且全部结束前不进入行动；四槽替身跳过动画但保留提示/
  等待；共享普通EOS打印器检查末字延迟、控制器、64帧等待、空消息
  的1帧等待与按键不缩短。既有无头page()测试更新为显式翻过
  准备消息后再核对行动，不要求结算提前发生。
* 专项7 passed（6气合拳、1普通EOS）；最终全量2063 passed /0 failed
  /11 ignored，181.83s，CARGO_EXIT=0与外层exit0。Web debug WASM、
  Linux debug-server构建及git diff --check通过。首轮全量进程收到
  终止信号退出143、没有完整结果，不计为通过；原日志保存在
  assets/recreation-double-focus-animation-full-before-final.log。
  最终日志assets/recreation-double-focus-animation-{targeted,printer,
  full,web,linux}.log。导出并查看四槽实际画面：
  assets/regression-double-focus-animation/slot-{0,1,2,3}.png。
* 限制：本轮依据原版脚本/回调及现有动画解释器，未做ROM逐帧截图
  或音频采样对照；通用动画发射前IsBattleSEPlaying、完整四控制器
  调度与窗口注册/DMA的全局时序仍需核对。准备以外的双打动画/
  逐字打印/替身图像尚未统一；单打通用动画的替身跳过条件也需
  后续核对。完整AI、剧情/活动与全部平台复刻仍未完成。本轮未
  提交或发布，没有改动ROM或存档。


### 2026-10-09 单打通用动画：替身控制器门控与规划时点快照

* TryHandleLaunchBattleTableAnimation先检查activeBattler的
  behindSubstitute，再将gBattleAnimAttacker/Target设为调用参数并
  发射general脚本；目标随后可被脚本改写。ShouldAnimBeDoneRegardlessOf
  Subsitute仅允许SUBSTITUTE_FADE、RAIN/SUN/SANDSTORM/HAIL_CONTINUES
  和SNATCH_MOVE在替身后继续（battle_gfx_sfx_util.c:208-263）。单打
  start_label_anim此前没有这一控制器门控，气合拳准备与延迟攻击等
  通用动画会错误播放。
* move_anim新增共享general_animation_skipped_behind_substitute，
  按general表标签落实这六项例外；单打公开启动入口按所指定控制器
  的替身状态判断，目标的替身不参与该门控。双打准备页也改用同一
  helper，代替上一节的气合拳专用条件。普通招式/status表没有套用
  general表例外规则，仍需按它们各自原版控制器核对。
* 单打plan_turn提前执行逻辑结算，不能让UI播放时的player_sub/
  enemy_sub替代原版控制器启动时点：气合拳准备时的替身可能已被
  后续规划攻击打破。Step::PlayLabelAnim为气合拳准备和未来预知/
  破灭之愿落点保存controller_behind_substitute；PendingAnim::Label
  也保存该状态。即时与待前文打印完再启动的两条路径都使用快照，
  不回读之后的逻辑值。跳过动画不删除脚本步骤/提示，既有strike
  续行仍负责进入后续消息和伤害阶段；公开API签名保留。
* 新增3项回归：两侧控制器×自身/目标替身组合，检查9种普通通用
  动画及6种原版例外、目标替身不抑制发射、无注册时点的战斗RNG/
  HP/音效副作用；两侧完整回合规划中后续TACKLE已打破1HP替身，
  气合拳步骤仍捕获true并跳过动画，后续“its focus!”提示保持；
  两侧×有/无替身的延迟打印入口，故意令当前替身状态与保存状态
  相反，检查PendingAnim结束后仍按保存状态启动或跳过。
* 专项20 passed（single_general_animation 2，focus 18，含单/双打
  准备与既有气合拳/气势头带/BIDE回归），两轮CARGO_EXIT=0。最终
  全量2066 passed /0 failed /11 ignored，160.27s，CARGO_EXIT=0与
  外层exit0；Web debug WASM、Linux debug-server构建和
  git diff --check通过。日志：
  assets/recreation-general-substitute-{targeted,full,web,linux}.log。
* 限制：behindSubstitute快照目前从现有逻辑替身HP模型导出，尚未
  独立复刻原版替身/宝可梦图片临时切换的全部图形控制器状态。
  单打整回合提前规划仍存在；本轮修正通用动画启动条件，未统一
  普通消息的EOS/脚本等待、发射前SE等待或全控制器/DMA时序，也未
  做ROM逐帧图像/音频对照。完整AI、剧情/活动与全部平台仍未完成；
  本轮未提交或发布，ROM及存档未改动。


### 2026-10-09 AI坏招式评分：威力分类控制流、免疫分支与耗尽槽比较

* 原版AI_CheckBadMove先get_how_powerful_move_is；若结果为
  MOVE_POWER_DISCOURAGED，直接跳至CheckSoundproof，跳过属性/
  吸收/神奇守护分支（battle_ai_scripts.s:52-104）。该分类包含
  power<=1及sDiscouragedPowerfulMoveEffects（AI命令:966-1028）。
  单打此前无条件检查chart免疫，导致对Ghost使用GROWL等状态招式、
  SEISMIC_TOSS/SONIC_BOOM等固定威力招式、EXPLOSION/FOCUS_PUNCH
  等原版排除效果被过早扣分，没进入它们自己的效果脚本。本轮仅
  power>1且不属于排除表时执行这条属性/能力判断链。
* TypeCalc与吸收脚本分开：移除本次属性计算目标的FLASH_FIRE/
  WATER_ABSORB/VOLT_ABSORB免疫折叠，让原版对应脚本分支给出-12；
  真实类型免疫先退出-10。识破只为Normal/Fighting移除Ghost免疫。
  原版CheckIfWonderGuardCancelsMove只接受AI_EFFECTIVENESS_x2，
  x4仍落入-10，本轮保留这个零售版行为，不用实战“超有效即可”
  规则代替。依据battle_ai_scripts.s:58-89、AI命令:1240-1274、
  battle_script_commands.c:1455-1511。
* CheckSoundproof按原版九招列表，保留GROWL/ROAR/SING/SUPERSONIC/
  SCREECH/SNORE/UPROAR/METAL_SOUND/GRASS_WHISTLE；不再套用更大的
  实战sound-move表。HYPER_VOICE/HEAL_BELL/PERISH_SONG的运行时
  Soundproof效果不变，其AI评分不会因这条原版不存在的分支扣分。
* Cmd_get_how_powerful_move_is遍历全部占用的可排名伤害槽，未检查
  当前PP/禁用（AI命令:988-1009）；ai_most_powerful移除PP==0时
  跳过的条件。耗尽的强招式仍影响其他招式的威力排名，但自身初始
  分数0且跳过效果评分；现有全不可用/STRUGGLE路径保留。
* 新增3项回归：Ghost与状态/固定伤害/排除效果、后续效果检查仍
  执行、识破及AI九招Soundproof名单；三种吸收能力-12、属性免疫
  优先-10、Levitate、Wonder Guard x1/x2/x4；耗尽BODY_SLAM仍使
  TACKLE在TryToFaint得99分而自身0，实际选招不选耗尽槽，以及
  WATER_ABSORB下SURF 88/GROWL 100的完整评分/选择入口。
  专项ai_共34 passed（3新增、31既有）。
* 全量2069 passed /0 failed /11 ignored，159.70s，CARGO_EXIT=0与
  外层exit0；Web debug WASM、Linux debug-server及
  git diff --check通过。日志：
  assets/recreation-ai-bad-move-flow-{targeted,full,web,linux}.log。
* 本轮进一步核实的待办：BattleAI_SetupAIData固定给四个槽生成
  simulatedRNG（AI命令:298-311），单打目前按moves.len()生成；
  OpponentHandleChooseMove普通野生分支用Random()&3对空槽做拒绝
  采样（battle_controller_opponent.c:1350-1401），当前pick_enemy_move
  尚把普通野生与训练家都交给评分。必须继续修正这两条选择/RNG
  路径，并重新核对受影响的种子回归，不以现有随机调用数为原版
  证据。get_ability的战斗历史/未知双能力猜测与其RNG仍未统一
  （AI命令:1138起）；ai_move_damage仍复用实战伤害计算，并非
  AI_CalcDmg/TypeCalc的完整复刻。
* 双打enemy_action仍使用power×effectiveness、自身增益/状态的
  简化打分，没有复用已核对的单打CBM/CV/TTF脚本；台账的完整AI
  缺口没有因此完成。普通trainer数据742条当前只有flags 1或7，
  不代表所有特殊战斗/AI状态已核对。完整剧情/活动与全平台仍
  未完成；本轮未提交或发布，ROM/存档未改动。


### 2026-10-09 单打选招控制器：野生空槽拒绝采样与训练家四槽随机数

* 按只读原版battle_controller_opponent.c:1350-1401拆开普通野生与
  训练家选招入口。普通野生用Random()&3抽槽，仅拒绝MOVE_NONE；
  不执行AI评分、不记录AI招式历史，也不在选招阶段过滤占用但PP为0
  的槽。已有全不可用STRUGGLE和锁定动作入口保留。
  非零debug aiFlags仍可显式调用评分，普通野生运行数据为0。
* BattleAI_SetupAIData固定初始化MAX_MON_MOVES四个simulatedRNG，
  包括空槽/耗尽槽（battle_ai_script_commands.c:298-311）；单打
  ai_damage_rolls由按moves.len()抽取改为四次Random()%16，再取
  有效槽的估计值。最终赢家即使只有一个，也保留一次随机选择。
* 新增Battle.roamer类型标记，并在start_roamer_battle设置，避免
  特殊游走战斗误走普通野生采样；该标记只区分控制器入口，尚未
  实现AI_SCRIPT_ROAMING的逃跑策略，不能算游走AI完成。
* 新增3项回归：64个种子覆盖单槽/双槽/内部空槽的拒绝采样，
  对比选择、精确RNG状态/调用数、PP和AI历史；1至4槽、32个种子
  核对训练家四次模拟抽取和一次赢家抽取；真实回合选择耗尽TACKLE
  后进入已有无PP脚本，不伤害、不扣PP、不替换为另一可用招式。
  native_wild 2 passed、native_trainer_ai 1 passed、ai_ 35 passed
  （后者包含训练家新测试，不重复计为新增），全部CARGO_EXIT=0。
* 重新核对受影响的旧回归：单槽野生选择预期改为独立原版拒绝
  采样参考，保留命中、伤害、状态及后续精确RNG断言。接触特性
  用原版随机流推导触发集合，设置命中/睡眠前提避免种子误报；
  解冻测试先固定自然解冻失败，再测试命中解冻；延迟攻击固定
  落地命中抽取；恢复回合只检查玩家撞击；连续切割按10/20/40
  威力分别核对取整/浮动后的伤害和RNG。战败白化用1 HP成员和
  明确伤害招式验证真实战败链。MAGIC_COAT样本集合随四槽抽取
  更新为98/99/100，仍符合原版两个随机分支，不回退运行时流程。
* 初轮全量25 failed、后续全量1 failed的日志分别保留于
  assets/recreation-native-choice-rng-full-before-regression-fix.log与
  assets/recreation-native-choice-rng-full-before-fury-fix.log。
  最终全量2072 passed /0 failed /11 ignored，157.73s，
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux debug-server
  构建和git diff --check通过。最终证据：
  assets/recreation-native-choice-rng-{targeted,full,web,linux}.log。
* 本轮没有补齐get_ability的历史/未知双能力猜测、AI_CalcDmg/
  TypeCalc完整计算、双打CBM/CV/TTF脚本及特殊AI；普通消息/
  控制器时序、整回合提前规划和完整剧情/活动及全部平台也仍有
  待办。没有ROM逐帧图像/音频对照；本轮未提交或发布，ROM与
  存档未改动。


### 2026-10-09 游走AI逃跑动作、执行时束缚复查与MON_FLED结果

* 新增EnemyChoice::Move/Run，实际plan_turn_action走动作选择入口，
  游走战斗不再只从普通评分中挑招。AI_Roaming按原版
  battle_ai_scripts.s:3226-3240检查WRAPPED、ESCAPE_PREVENTION、
  目标SHADOW_TAG、自身LEVITATE及目标ARENA_TRAP；INGRAIN、
  MAGNET_PULL和Flying类型不额外替代原版条件。锁定动作和全
  不可用STRUGGLE仍绕过AI选择。
* 游走AI先花四次simulatedRNG；对有招式且PP>0的槽逐一执行
  Roaming脚本，分数为0的受限槽仍可触发逃跑。空/耗尽槽跳过
  脚本。逃跑立即停止处理且不抽赢家；被阻止时平分合法槽，再抽
  一次赢家。目标真实踩影/磁力/沙穴立即已知，其余未知双能力按
  Cmd_get_ability（AI命令:1138-1196）每次独立Random()%2猜测；
  两次get_ability不缓存同一猜测。已观察能力的历史仍未接通，
  该新查询只用于游走分支，不能视为全AI能力查询已完成。
* RUN参与原版排序：选中动作没有招式优先级，玩家正优先级/较快
  普通招式可先执行，换人/物品在前。执行时仅复查WRAPPED/
  ESCAPE_PREVENTION（battle_main.c:4283-4332），因此先手
  MEAN_LOOK/BIND可阻止已选的逃跑；換人后新出现SHADOW_TAG不会
  改写已选RUN。逃跑不走睡眠/冰冻/麻痹attackcanceler、不花PP，
  成功后跳过另一动作和回合末伤害；先手击倒仍走胜利链。捕获
  失败和物品消耗入口共用这条动作流程。
* 原版STATE_WAIT_ACTION_CASE_CHOSEN收到RUN会设置HITMARKER_RUN，
  CheckFocusPunch_ClearVarsBeforeTurnStarts跳过整个气合拳准备
  （battle_main.c:3262-3342、3671起）。本轮同时抑制玩家准备
  动画/文本，保留PP；不是仅抑制敌方准备。
* 新增BattleOutcome::Fled，code=6（B_OUTCOME_MON_FLED）；游走
  和狩猎区敌方逃跑使用它，玩家逃跑仍为Ran/code4。Step::End
  对Fled保留已经打印的Wild ... fled!，不再追加Got away safely!；
  返回地图后battle_outcome及VAR_RESULT均为6。已有捕获7、狩猎
  球耗尽8的路径没有改成敌方逃跑。
* 新增5项回归：11组选择门控×32种子精确RNG；未知TRAPINCH双
  能力在1至4槽/首槽耗尽、128种子下逐槽猜测与停止；正常/睡眠/
  冰冻/麻痹RUN、无回合末毒伤、准备门控、先手束缚、正优先级及
  先手击倒；捕获失败与换入踩影的已选动作；真实游走遭遇经UI
  选择、逃跑文本和返回地图，核对PP、存续、HP/毒状态、重新
  移动、图鉴和结果6。roamer_共9 passed；safari_19 passed /
  1 ignored及既有球后观察/逃跑1 passed，均外层exit0。
* 最终全量2077 passed /0 failed /11 ignored，163.33s，
  CARGO_EXIT=0及外层exit0；Web debug WASM、Linux debug-server
  构建和git diff --check通过。证据：
  assets/recreation-roamer-ai-{targeted,safari,full,web,linux}.log。
  两次后续修正前的通过日志保留于full-before-focus-gate和
  full-before-fled-outcome.log，不作为最终源码的验证结果。
* 限制：能力历史仍没有完整RecordAbilityBattle/切换重置；普通
  训练家AI仍有直接读真实能力的分支，AI_CalcDmg/TypeCalc与双打
  脚本AI仍不完整。捕获失败后才选择敌方动作的既有时机尚未改成
  原版投球前选择，故本轮不是完整捕获回合RNG复刻；普通消息
  的原版waitmessage/EOS、结束淡出和控制器时序尚未全部统一，
  未做ROM逐帧图像/音频对照。完整剧情/活动及全平台仍未完成；
  本轮未提交或发布，ROM/存档未改动。

### 2026-10-09 捕获回合：投球前选招、摇动 RNG 与大师球 ROM 校验

* 普通投球现在先选择敌方动作，再计算捕获结果，并保存选择。捕获成功
  丢弃敌方动作，不消耗敌方 PP；失败沿用投球前的选择，不重新选择、
  不二次清理回合标志、不重复抽取 Quick Claw 或准备 Focus Punch。
  Focus Punch 准备步骤通过 BeginBallThrow 接到投球动画之前，控制器
  与动画完成后才进入投球。保存的流浪宝可梦 Run 也不会因动画期间
  能力变化而被重新选择。
* 捕获数据层新增 try_capture_with_rng，按原版最多四次检查，第一次失败
  即停止。三次通过、第四次失败为 BrokeOut(3)；自动捕获不抽取摇动 RNG。
  阈值使用两次整数平方根：1048560 / sqrt(sqrt(16711680 / odds))。
  odds 为零时仍抽取一次并失败，符合零除结果为零的零售 ROM 行为。
  Safari 的逃跑/观察判定前补上原版四次模拟槽位 RNG 消耗。
* 大师球仍必定成功，但先消耗一次摇动 RNG。已用用户提供的 BPRE v1.0
  ROM 验证：SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc；捕获倍率表
  位于 0x08250892，大师球读取的前一字节 0x08250891 为零。零售 unsigned
  division 0x081E4018 在两处分母为零时均返回零；运行
  0x0802D750..0x0802D76C 的摇动循环及大师球覆盖路径，确认调用
  Random(0x08044EC8) 一次后结果为 4。
* 可重跑只读工具 firered/tools/compare/verify_capture_rng_rom.py，依赖
  Python unicorn。此次依赖安装在 /tmp/fire-red-rom-inspect，命令为：
  PYTHONPATH=/tmp/fire-red-rom-inspect python3
  firered/tools/compare/verify_capture_rng_rom.py
  assets/recreation-oracle-resumed/rom.gba。
  输出保存在 assets/recreation-capture-turn-rom.json；这是算术与控制流
  切片验证，不是完整游戏回放或逐帧对照，工具不会写入 ROM 或存档。
* 新增 4 项应用测试、2 项数据测试：覆盖每个摇动失败位置、边界值、
  精确 RNG 消耗、自动捕获、大师球、失败后沿用选择、Focus Punch 实际
  动画推进及保存 Run。最终 firered-app 全量 2081 passed / 0 failed /
  11 ignored，163.25s；firered-data 全量 351 passed / 0 failed /
  0 ignored，3.24s。Web debug 与 Linux 构建均成功，git diff --check
  通过。日志为 assets/recreation-capture-turn-{native,full,data-full,web,linux}.log。
  full-before-master-rng.log 的 2080 项通过记录是大师球修正前结果，
  不作为最终源码的验证依据。
* 剩余差异：Quick Claw 仍沿用每侧抽取，尚未统一原版共享的
  gRandomTurnNumber 与全局帧 RNG；其他使用道具/治疗的敌方选招时机
  仍待审核，训练家、幽灵及教程投球分支尚未完整校验。能力历史、普通
  AI 的隐藏信息读取、完整 AI_CalcDmg/TypeCalc 与双打脚本 AI 仍未完成。
  普通消息 waitmessage/EOS、结束淡出、控制器与整回合提前规划仍有
  差异。完整剧情/活动、全平台及 ROM 逐帧图像/音频验证仍未完成。
  本轮未提交或发布；用户 ROM、原始存档未改动。

### 2026-10-09 共享回合随机数与双方先制之爪排序

* 原版依据：src/battle_main.c 的 BattleBeginFirstTurn:2926 与
  BattleTurnPassed:2999 在行动选择前无条件设置 gRandomTurnNumber =
  Random()；GetWhoStrikesFirst:3451、3476 对双方使用同一 u16，判定为
  gRandomTurnNumber < (0xFFFF * 20) / 100，即严格小于 13107。触发时
  有效速度为 UINT_MAX，双方都触发时不再比较基础速度，而是走原版
  Random() & 1 的速度平局判定；招式优先级仍在速度之前。
* 普通行动规划与普通投球现在在选敌方动作前无条件抽取一个共享 u16，
  不再按先制之爪持有者分别抽取 next(100)，没有持有者也消耗一次。
  捕获失败沿用已保存的回合值，不二次抽取。Safari 的逃跑/观察选择
  现在依次消耗共享回合值、四次模拟槽位值及 Safari 本身的随机判定。
* 行动顺序与回合末排序都把已触发先制之爪的速度视为 UINT_MAX，
  双方触发时各次排序分别抽取平局币。回合末重新检查当前持有物，
  沿用同一回合值，避免交换/移除持有物后仍使用旧的持有者标记。
* 新增三项测试：共享 u16 的精确状态/调用数及 13106/13107 边界，
  当前持有物变化不重新抽取，双方不同基础速度但同时触发时的平局，
  招式优先级跳过速度币，完整普通回合先抽共享值再选招，无持有者
  连续两回合与 Safari 消耗。捕获测试也更新为包含回合值的原版序列。
  完整回合的既有参考模型通过 advance_wild_turn_choice_rng 纳入
  回合值；单独测试 OpponentHandleChooseMove 的模型保持只抽选招值。
  逐种子、逐调用数和最终 RNG 状态断言均保留。
* 第一轮旧模型全量为 2068 passed / 13 failed / 11 ignored，见
  assets/recreation-turn-rng-first.log；这 13 项旧模型未计入共享回合值，
  不作为最终验证。更新模型后战斗回归 929 passed / 0 failed /
  3 ignored（143.66s）；包含第三项新增测试的最终应用全量为
  2084 passed / 0 failed / 11 ignored（171.77s），CARGO_EXIT=0。
  日志为 assets/recreation-turn-rng-{quick,battle,full}.log。
* make -C firered/crates/firered-web build 的 WASM release 构建成功，
  cargo build -p firered-app 的 Linux dev 构建成功，均 BUILD_EXIT=0。
  日志为 assets/recreation-turn-rng-{web,linux}.log；git diff --check
  通过。更正上一条台账：上一轮实际 Web 构建是 debug，此轮才是
  已核验的 release 构建。未发布远端。
* 尚未完成原版完整时序：当前在确认行动并进入规划时抽取回合值，
  尚未移到原版显示行动菜单之前，也未与全局逐帧 RNG 统一；逃跑、
  逃脱道具与 Safari RUN 路径尚未接入完整回合准备，双打仍有独立
  排序/抽取实现待审核。其他道具、治疗与敌方行动选择的时序仍需
  对照控制器和原版 party_menu，不能由本轮修正推定已正确。
  完整 AI、剧情/活动、全平台及 ROM 逐帧图像/音频验证仍未完成。
  本轮未提交或发布，用户 ROM 与原始存档未改动。

### 2026-10-09 双打共享回合值、原版逐对排序与乱击持续时间

* 将双打从“每个持有者分别 next(100)，四个行动各预抽一个排序值”
  改为选敌方行动前无条件抽取一个共享 u16。先制之爪严格使用
  random_turn_number < 13107，将有效速度视为 UINT_MAX；没有持有者
  也抽取回合值。继续执行 Focus Punch 准备/升级教学暂停后的已选行动
  不重抽回合值。此处仍是在确认双方玩家行动后的规划入口抽取，
  尚未等同于原版显示菜单前抽取及全局逐帧 RNG。
* 原版依据为 src/battle_main.c 的 SetActionsAndBattlersTurnOrder:
  3584-3620：按原版 id（玩家左、敌方左、玩家右、敌方右）收集道具/
  换人行动，再收集招式行动；前两者保持编号顺序且在招式之前。
  招式按 i/j 逐对比较并交换，每次优先级及有效速度都相同时才抽取
  Random() & 1，删除四次预抽取排序值和 sort_by_key。内部 action
  数组仍是玩家左、玩家右、敌方左、敌方右，排序显式转换原版编号，
  不能把存储顺序当作原版编号。非招式行动的回合末优先级为零。
* ENDTURN_ORDER（src/battle_util.c:485-509）也沿用共享回合值和当前
  持有物，并按原版对全部四个编号排序；倒下/缺席者在实际天气和
  宝可梦效果处理时跳过，而非提前从排序中删除。双方/四方先制之爪
  同时触发时都按 UINT_MAX 平局，各次排序重新抽取平局币。
* 回归揭示真实的乱击持续时间错误：execute_action 与 ent_thrash
  各递减一次，且初始值是 1..2，使短持续时间在第一回合即耗尽。
  按 Cmd_setmoveeffect 的 MOVE_EFFECT_THRASH（src/battle_script_commands.c:
  2719-2728）改为初始化 2..3，仅 ENDTURN_THRASH 递减；延续攻击不
  再修改计数。结束时清除已锁定动作并只触发一次疲劳混乱；无法行动
  取消多回合锁，已有混乱或 OWN_TEMPO 时不追加混乱持续时间 RNG。
* 新增五项测试：四方共享阈值边界，六次逐对平局币的固定排列与 LCG
  状态，非平局不抽排序 RNG，道具/换人及高优先级招式的编号顺序，
  改变 action 存储顺序不改变排序，回合末包含倒下编号及当前持有物，
  Focus Punch 准备/延续保留共享值，以及双方两个位置的 THRASH /
  PETAL_DANCE / OUTRAGE 持续时间、唯一回合末递减和疲劳 RNG。
  这五项全部通过（8.38s），原先失败的乱击测试也通过（0.09s）。
* 调整旧测试的场景前提，保留机制断言：Focus Band 的 miss 判断限定
  到被测攻击而非整回合任一攻击；COUNTER 固定单一伤害来源；屏障/
  替身只测已知攻击与目标；盟友攻击用无伤害敌人隔离光标目标；
  治疗测试验证不花 PP、治疗在玩家攻击前，并隔离另一敌人的攻击；
  乱击用足够 HP 防止结束战斗，随机目标测试扩大种子范围。塔流程
  测试固定命中及敌方无防御行动，继续检查原版楼层选怪、双打入口、
  胜利结果、VAR_RESULT 与由脚本计数楼层，针对性通过（0.22s）。
* 最终 firered-app 全量 2089 passed / 0 failed / 11 ignored（163.71s），
  CARGO_EXIT=0，日志 assets/recreation-double-turn-rng-full.log。
  WASM release 与 Linux dev 构建均成功、BUILD_EXIT=0，日志
  assets/recreation-double-turn-rng-{web,linux}.log；覆盖所有运行时代码
  改动，之后仅调整塔的 cfg(test) 场景。git diff --check 通过。
  native-final、rampage、tower.log 保存针对性结果；first、double、
  full-before-tower 及两个 before-rampage 构建日志为修正前记录，
  不作为最终验证依据。
* 限制：双打敌方 AI 仍有独立的手工评分/目标选择实现，未完整移植
  原版 AI 脚本及模拟伤害 RNG；本轮证明的是排序与回合值规则，不是
  双打整场 RNG 序列。乱击效果初始化与命中/伤害脚本的精确时点、
  能力记录和消息控制器仍须继续审核。行动菜单前准备、逃跑路径、
  全局帧 RNG、完整剧情/活动、全平台与 ROM 逐帧图像/音频验证仍未
  完成。本轮未提交或发布，用户 ROM 与原始存档未改动。

### 2026-10-09 双打乱击的命中后效果、免疫 RNG 与实际目标 PP

* 原版依据：data/battle_scripts_1.s 的 BattleScript_EffectRampage:
  585-593 先做 accuracycheck，成功才跳入 HitFromCritCalc；该段
  251-271 在 critcalc / damagecalc / typecalc / adjustnormaldamage /
  HP 更新和结果消息后执行 seteffectwithchance，然后 tryfaintmon。
  src/battle_script_commands.c 的 Cmd_confuseifrepeatingattackends:
  6849-6855 只在没有 LOCK_CONFUSE 时设置 THRASH|AFFECTS_USER；
  Cmd_seteffectwithchance:2775-2809 仍先消耗 Random()%100，续击效果
  字节为零或 typecalc NO_EFFECT 时也消耗它。三种乱击的原版概率均
  为 100，因此首个有效命中随后才额外抽取 2+(Random()&1) 的持续时间。
* 删除双打在命中判定前建立乱击锁的代码；将用户效果放到伤害后、
  tryfaintmon / 接触能力 / King's Rock 之前。命中替身（攻击者或
  目标的替身都不阻止 AFFECTS_USER）和击倒目标仍能建立锁，续击
  只花效果判定值、不重新抽持续时间。删除原版没有的“thrashing
  about”开始消息，原有测试改为检查实际的 OUTRAGE 使用消息。
* 未命中、保护和半无敌不会启动乱击，且不进入伤害后的效果判定。
  保护按 Cmd_attackcanceler:898-905 取消多回合动作。乱击的普通
  类型免疫 / Wonder Guard 判定改走命中后的路径：成功的 accuracy
  之后仍执行 critical / variance / Focus Band / 效果判定的 RNG，
  不改变 HP，不显示暴击消息，不建立新锁；已有锁不重新抽取持续时间。
  这是本轮对乱击路径的修改，不推定所有其他招式免疫路径已对齐。
* PrintMoveMissed:277-285 包含无条件 ppreduce，故普通续击成功时
  不花 PP，而续击未命中或被保护时仍花 PP。乱击首击及这些未命中
  分支读取本次实际随机目标来计费，符合 Cmd_ppreduce:1127-1167 的
  PRESSURE 默认分支，而非读取用户原先选择的目标。Called/bounced
  通道沿用 NO_PPDEDUCT：MIRROR_MOVE 复制乱击只扣镜子招式自己的
  PP，即使复制的招式也在用户另一槽中。执行结束清理临时计费通道，
  避免它泄漏到下一行动。
* 新增五项测试，覆盖双方两个位置和 THRASH / PETAL_DANCE / OUTRAGE：
  精确 LCG 状态及调用顺序、效果值与持续时间值的位置、替身、
  目标 KO、Destiny Bond、Focus Band 后的效果值与 King's Rock 前的
  持续时间、续击不重抽、类型免疫/Wonder Guard、保护/半无敌/普通
  未命中、实际随机目标的压力计费、镜子招式调用的槽位及永久 PP。
  全部通过（50.82s），日志
  assets/recreation-rampage-effects-targeted-all.log。
* 最终 firered-app 全量 2094 passed / 0 failed / 11 ignored（179.77s），
  CARGO_EXIT=0，日志 assets/recreation-rampage-effects-full.log。
  Web WASM release 和 Linux dev 构建均 BUILD_EXIT=0，日志
  assets/recreation-rampage-effects-{web,linux}.log；git diff --check
  通过。native、targeted、targeted-final 及两个 before-called-pp 构建
  日志是后续计费通道修正前记录，最终依据为 targeted-all、full 与
  不带 before 后缀的构建日志。本轮没有执行完整 ROM 游戏回放。
* 限制：当前仍提前规划整回合，随机目标的抽取尚未整体移到原版
  HandleAction_UseMove 的进入时点；首击 PP 在 strike 入口更新，
  还没有精确模拟命中判定后的 controller 更新时点。免疫叠加未命中
  的原版消息/能力观察、单打乱击的效果 RNG、疲劳混乱的独立状态及
  消息/控制器时序仍需继续审核。完整 AI、菜单前共享回合值、全局帧
  RNG、完整剧情/活动、全平台和 ROM 逐帧图像/音频验证仍未完成。
  本轮未提交或发布，用户 ROM 与原始存档未改动。

### 2026-10-09 单打乱击的命中后效果、免疫 RNG 与续击 PP

* 原版依据：data/battle_scripts_1.s:585-593 的
  BattleScript_EffectRampage 先检查命中，成功后仅非 MULTIPLETURNS
  路径执行 ppreduce，再进入 HitFromCritCalc；其 seteffectwithchance
  在 HP 更新后、tryfaintmon 前。src/battle_script_commands.c:
  2775-2809 即使效果字节为零或 NO_EFFECT 仍抽 Random()%100；
  MOVE_EFFECT_THRASH:2719-2731 仅在未锁定时抽 2+(Random()&1)。
  PrintMoveMissed 的 ppreduce 不受续击标志限制；保护取消多回合动作。
* 单打原先在击倒/接触处理后启动乱击，且续击也抽取持续时间。
  新的 rampage_hit_effect 在 HP/替身/气势头带结算后，目标击倒、
  Destiny Bond、接触能力及 King's Rock 前执行：每个命中消耗效果
  判定值，仅首次有效命中且用户存活时抽持续时间。用户或目标的
  替身不阻止 AFFECTS_USER，击倒目标仍能建立锁；续击不重新抽取。
* 单打乱击的 Wonder Guard 改走命中后路径。类型免疫和 Wonder
  Guard 的成功命中仍消耗暴击、浮动、目标气势头带（持有时）及
  效果 RNG，不改变 HP、不显示暴击消息、不启动新锁。未命中、
  保护、半无敌不进入命中后效果；保护取消现有乱击锁。
  此处只修改乱击，不将这些结论外推到其他招式的免疫分支。
* 成功续击不再扣 PP；普通未命中、半无敌和保护仍按目标 PRESSURE
  计费。首次命中/未命中保留正常计费，called/rebound 通道保留
  NO_PPDEDUCT。当前 PP 更新仍提前于原版命中后的 controller 时点。
* 新增三项单打集成测试，覆盖双方、THRASH/PETAL_DANCE/OUTRAGE、
  首击和续击、两个持续时间、双方替身、KO、Destiny Bond、
  Focus Band/King's Rock 相对顺序、免疫/Wonder Guard、普通未命中、
  保护、半无敌和 PRESSURE。命中及免疫逐项检查精确 LCG 状态与
  调用数，另检查 HP、锁定及 PP；全部通过（7.57s）。日志：
  assets/recreation-single-rampage-targeted.log。战斗已经结束时不再
  执行 end-turn，所以 KO 测试检查未递减的效果计数。
* 最终 firered-app 全量 2097 passed / 0 failed / 11 ignored
  （185.67s），CARGO_EXIT=0；日志
  assets/recreation-single-rampage-full.log。Web WASM release 与 Linux
  dev 构建均 BUILD_EXIT=0，日志
  assets/recreation-single-rampage-{web,linux}.log；git diff --check
  通过。compile 日志仅是开发过程记录，不作为最终测试依据。
* 待续：单打仍将混乱复用在 primary status 中；疲劳混乱会覆盖
  中毒/灼伤等状态，固定持续时间且缺少 Own Tempo 判定。需要完整
  引入独立 volatile confusion，并统一处理招式/浆果/疲劳产生、
  行动取消、道具治疗、AI、普通换人清除、Baton Pass 传递和存档
  回写，不能仅改疲劳一处。乱击免疫叠加未命中的原版消息、能力
  观察、菜单前共享回合值、随机目标进入时点、全局帧 RNG、完整
  AI/剧情/活动、全平台及 ROM 逐帧图像/音频仍未全部验证。
  本轮未运行完整 ROM 回放，未提交或部署，用户 ROM/原始存档未改动。

### 2026-10-09 单打混乱改为独立易失状态，修正疲劳、治疗与接棒

* 原版依据：src/battle_script_commands.c:2406-2421 将混乱写入
  status2；Own Tempo 或已有混乱在持续时间 RNG 前返回，其余为
  2+(Random()%4)。src/battle_util.c:953-977 的 ENDTURN_THRASH
  是作用于用户的 primary effect；不受替身、Safeguard、Shield Dust
  阻止。src/battle_main.c:2362-2376 的 Baton Pass whitelist 保留
  status2 混乱，不能替换接收者的 status1。道具方面，
  battle_util.c:2768-2817 的 Persim 只清混乱，Lum 清 status1 与
  混乱；battle_scripts_1.s:4346-4358 的味道浆果使用 primary 用户
  混乱。ABILITYEFFECT_IMMUNITY 的 Own Tempo 分支另清 status2。
* 单打新增 player_confusion / enemy_confusion 计数。主要异常镜像
  只保留 status1；混乱的产生、行动取消、AI 判断与治疗均转为读取
  独立计数。疲劳不再覆盖中毒、灼伤、麻痹、睡眠或冰冻；持续时间
  从固定 2 改为原版 2..5，已有混乱/Own Tempo/无法行动不消耗
  新持续时间 RNG。混乱在行动 gate 自行递减；睡眠等更早的取消
  保留计数，混乱恢复不清主要异常，混乱后仍能检查完全麻痹。
* 普通换人清混乱；接棒仅在 battler 上保留计数，删除向 incoming
  party row 写 Confusion 的旧实现。接收者的主要状态保留，离场者
  的主要状态仍写回自身记录。finish、敌方 party snapshot、经验及
  招式学习的回写继续只使用主要异常镜像，混乱不进入队伍/存档。
  构造和换人读取永久记录时忽略不应存在的 Confusion 变体。
* Confuse Ray 等纯混乱招式不再因目标已中毒/灼伤等而失败；按原版
  将 Own Tempo/替身/已有混乱 gate 放在 accuracy 前、Safeguard
  放在 accuracy 后。Swagger / Flatter 先提升对应能力再混乱；
  同时修正 Flatter 错升攻击两级为特攻一级，保留替身、Own Tempo、
  Safeguard 和已混乱且能力满级的失败分支。
* 伤害招式的混乱副效果延后到实际 HP/替身/Focus Band 结算后，
  击倒与替身不会产生混乱，主要状态不阻止混乱。命中后的概率
  判定仍消耗 RNG，包括 Shield Dust/Own Tempo/Safeguard 的防御；
  duration 仅在有效产生时抽取。持有 Focus Band 时先抽生存值。
  Skill Swap 等取得 Own Tempo 后在 move-end 清混乱，保留主要状态。
* 新增 active-battler medicine wrapper，独立处理 status2 与永久
  Mon 记录。Persim 只治混乱，Antidote/Pecha 等只治对应主要异常，
  Full Heal/Lum/Full Restore 治两者；单独混乱也能用药。修正共享
  表的 Full Restore 在满 HP 时提前拒绝状态治疗；主要状态真正
  恢复后清毒计数/梦魇，Persim 不清仍有效的毒计数。训练家用药
  组合两个状态的 cure flags；味道浆果也不再覆盖主要状态。
* 新增七项集成测试：双方与六类主要状态的疲劳并存、2..5 全部
  持续时间及精确 LCG、already/Own Tempo/couldn't move gate、
  用户替身/Safeguard/Shield Dust 不阻止疲劳、行动中的中毒/灼伤
  残留伤害与睡眠/混乱/麻痹顺序、普通换人/接棒/finish 回写、
  玩家药品和双方持有浆果的分开/共同治疗与消耗、满 HP 及无效果
  用药、纯混乱/Swagger/Flatter、取得 Own Tempo、混乱副效果的
  替身/KO/能力/屏障/Focus Band 与精确 RNG、味道浆果及训练家治疗。
  全部通过（9.98s），日志
  assets/recreation-independent-confusion-targeted-final.log。
* 最终 firered-app 全量 2104 passed / 0 failed / 11 ignored
  （186.91s），CARGO_EXIT=0，日志
  assets/recreation-independent-confusion-full.log。Web WASM release
  与 Linux dev 构建均 BUILD_EXIT=0，日志
  assets/recreation-independent-confusion-{web,linux}.log；
  git diff --check 通过。first / targeted / full-first 是开发过程
  或最终 Swagger/fixture 修正前结果，不作为最终验证依据。
* 限制：消息/控制器仍是提前规划，Own Tempo 的能力观察历史尚未
  完整移植；普通伤害的类型免疫等路径尚未全部对齐原版 RNG，
  此轮副效果精确 RNG 证明限定于测试覆盖的有效命中路径。
  双打背包药品仍有独立的活跃/队伍记录路径，需要继续检查混乱
  治疗；此轮修正并证明的是单打独立状态与共同 medicine 表。
  完整 AI、菜单前回合随机值、全局帧 RNG、剧情/活动、全平台与
  ROM 逐帧图像/音频对照仍未完成。本轮未执行完整 ROM 回放，
  未提交或部署，用户 ROM 与原始存档未改动。

### 2026-10-09 双打玩家/训练家的混乱用药与浆果目标选择

* 原版依据：src/pokemon.c:4181-4196 的 PokemonUseItemEffects
  分别处理 status1 与 ITEM3_CONFUSION，后者仅在 battleMonId 对应
  场上成员时清 status2。src/battle_ai_switch_items.c:605-639 的
  ShouldUseItem 分别累加主要状态和混乱的 flags。src/data/items.json:
  2245-2256 的 Persim 是 BAG_MENU / OakStopsYou（场外用途），但
  battleUsage=1 且 battleUseFunc=BattleUseFunc_Medicine；
  src/item_use.c:789-810 从浆果袋和普通背包进入对应的选目标流程。
* 双打原先只把主要异常同步至队伍记录并调用永久 Mon 治疗表，
  漏掉场上成员的独立 confusion。玩家用药现在根据
  slot_party_index 查找实际场上位置，调用 active-battler wrapper
  处理混乱，替补仍调用永久记录表。主要状态与混乱分别治疗，
  Persim 不清中毒/灼伤/睡眠等状态，也不清仍有效的毒计数/梦魇；
  真正解除主要状态时清毒计数/梦魇。药品目标与消耗行动的使用者
  仍分开：治同伴只花使用者的行动，结算时不会重复用药。
* AiItemContext 现在携带独立混乱计数；共用 ai_battler_cure_flags
  组合 status1 与 status2 的条件（单打也使用它）。双打训练家
  能因仅有混乱选择条件治疗药，并在执行时分别更新两个状态。
  Full Restore 保留原版低 HP 选择阈值，未改成仅混乱就选择。
* 双打药品入口原先误用 classify_bag_use 的场外分派，Persim
  无法打开目标界面。改按 battleUsage=1 分派，X items/Guard Spec
  等专用分支仍先处理。浆果袋中的 Persim 现在可经真实按键流程
  使用。共享 medicine 表的 All cure 不再将 Some(None) 当作异常，
  健康且满 HP、没有混乱时保留 Full Heal/Full Restore/Lum 等药品。
  缺少库存的过期目标选择也在改变状态前返回。
* 新增五项集成测试：双方玩家位置与五种主要异常/Persim/对应
  单项药/Full Heal/Full Restore/Lum 的独立治疗、主要镜像与队伍
  记录同步、毒/梦魇及库存；满 HP 仅混乱、真正无效果、缺少药品、
  替补和位置替换后的 party-index 映射；两位训练家的混乱单独/
  叠加中毒决定、flags、阈值和执行；治疗本身不引入 RNG。
  背包测试从两个使用者的动作菜单打开浆果袋，选择同伴、关闭
  背包并完成回合，验证只清同伴混乱，保留灼伤及后续残留伤害，
  使用者混乱 gate 不被 item action 递减，库存仅消耗一次。
  全部通过（2.16s），日志
  assets/recreation-double-medicine-targeted-final.log。
* 最终 firered-app 全量 2109 passed / 0 failed / 11 ignored
  （187.55s），CARGO_EXIT=0，日志
  assets/recreation-double-medicine-full.log。Web WASM release 与
  Linux dev 均 BUILD_EXIT=0，日志
  assets/recreation-double-medicine-{web,linux}.log；
  git diff --check 通过。first 的 trainer_item filter 没有匹配测试，
  targeted 是路由/fixture 修正前结果，均不作为最终验证依据。
* 待续：检查发现双打 play_poke_flute 仍把非睡眠主要异常一并清除，
  双打和单打 use_item 还会消耗 POKE_FLUTE，均与原版不符。
  native item_use.c:749-753 不移除该关键道具，
  battle_script_commands.c:6157-6205 只清睡眠/梦魇并检查 Soundproof。
  彩色笛子效果、训练家已预留药品但执行时条件变化的消息/控制器
  仍需审核。本轮没有完整 ROM 回放；整体 AI/全局帧 RNG、完整
  剧情/活动、全平台和逐帧图像/音频仍未完成。未提交或部署，
  用户 ROM 与原始存档未改动。


### 2026-10-09：笛子治疗与复用、单打药品结果页交还行动

* 对照本地原版反编译 src/item_use.c:749-753、
  src/battle_script_commands.c:6157-6205、data/battle_scripts_2.s:192-209，
  POKE_FLUTE 不移除库存；现场只清睡眠及梦魇，不能清中毒、灼伤、
  麻痹或冰冻，也不改变混乱、着迷及毒计数。单打与双打均修正。
  双方后备队伍的睡眠也纳入处理，蛋和永久种族/特性槽的隔音被排除。
  现场使用当前特性判断隔音；队伍使用永久种族与 personality 对应的
  特性槽。消息选择器来自玩家队伍，只有敌方苏醒时仍是 catchy tune。
* 彩色笛子对照 src/party_menu.c:4412-4416、4497-4505 和
  src/pokemon.c:4081-4085、4189-4196：蓝笛治睡眠，黄笛治场上混乱，
  红笛治场上着迷。三者成功均保留库存，产生 SE_GLASS_FLUTE=110。
  单打不再直接拒绝黄/红笛；双打可选择同伴，红笛同时清着迷来源。
  替补只有蓝笛可治疗睡眠，黄/红笛不把临时状态写入永久 Mon。
  红笛没有加入训练家 cure_spec，保留原版 AI 不识别 ITEM0_INFATUATION
  的分类规则；蓝/黄笛沿用主要状态/混乱的条件治疗分类。
  场外蓝笛的成功也使用玻璃笛音效；本轮未做音频波形比对。
* 真实结果页输入检查暴露单打无 HP 变化治疗的旧问题：成功后
  apply_medicine 提前清 item_party，结果行不再拥有输入，无法消费行动。
  改为保留目标界面直到结果页确认，由原有 item_screen_input 交还行动。
  补入库存预检，避免过期目标选择先修改状态再发现缺少道具。
* 新增六项测试覆盖单/双打三种彩色笛子的重复治疗、独立状态、
  替补拒绝、库存与音效；单打目标页/结果确认到敌方回合；双打两个
  使用者从背包经按键选择同伴、关闭背包并完成行动，只占使用者动作，
  不递减其混乱 gate，也不再应用第二次道具；POKE_FLUTE 双方场上与
  后备、五种主要状态、隔音、蛋及敌方单独苏醒的消息选择器。
  针对性最终六项通过（0.37s），日志
  assets/recreation-flutes-targeted-final.log（文字最终调整前）。
* Web WASM release 与 Linux dev 均 BUILD_EXIT=0，日志
  assets/recreation-flutes-{web,linux}.log；声音编号映射测试一项通过，
  assets/recreation-flutes-sfx-table.log。完整回归结果在下条补入。
* 仍需继续：POKE_FLUTE 当前仍通过提前效果/现有道具消息流程执行，
  原版关闭背包后的 battle script、分段文字、MUS_POKE_FLUTE 演奏与
  waitfanfare、控制器等待、临时特性造成 live/party 状态分离的后续
  写回都需要完整核对；本轮不能作为这些时序已复刻的证据。
  整体 AI/全局帧 RNG、完整剧情/活动、全平台和逐帧图像/音频仍未完成。
  本轮未提交或部署；用户 ROM 与原始存档未改动。

* 首次全量结果 2114 passed / 1 failed / 11 ignored（191.10s）：
  game::tests::battle_flute_wakes_sleeping_lead 仍断言库存从 1 变 0。
  已依据 item_use.c:749-753 的无 RemoveBagItem 分支修正此错误预期为
  保留 1，测试仍覆盖实际背包输入、唤醒与回到行动菜单。首次结果日志
  assets/recreation-flutes-full.log 不作为最终通过证明；修正后完整回归
  使用 assets/recreation-flutes-full-final.log。

* 最终完整回归 2115 passed / 0 failed / 11 ignored（183.95s），
  CARGO_EXIT=0，日志 assets/recreation-flutes-full-final.log。
  六项新测试及修正后的实际背包唤醒测试均通过。
  最后 git diff --check 通过；构建后的唯一 Rust 修改是 cfg(test) 内
  修正笛子库存断言，未改变已验证的 Web/Linux 生产逻辑。


### 2026-10-09：宝可梦之笛共用文字/演奏脚本与延后行动

* 对照 data/battle_scripts_2.s:192-209：checkpokeflute 后分玩家队伍
  苏醒和 catchy tune 分支。苏醒时先显示玩家演奏文字，等待 64 帧，
  发 MUS_POKE_FLUTE=338，按 src/sound.c:62 的 450 帧表等待，再显示
  苏醒文字并等待；无玩家队伍苏醒时显示包含 CHAR_PROMPT_CLEAR 的
  两段文字，不发演奏。新增 poke_flute.rs 的共用脚本，两个布局均使用
  现有 BattleLearnPage 打印器，文本速度、fresh A/B 翻页与固定等待分开。
  BattleLearnPage 的 script-wait 路径补上段落中的按键等待和光标，
  在最后 EOS 之后才开始 waitmessage；不会把段落误当作消息结束。
* 单打用笛子后不立即 plan_enemy_free_hit；文字、演奏和苏醒页完成
  才启动后续步骤，并注册其第一页，避免把后续攻击提前结算。
  双打在背包中只选定道具，自动退出背包；真正到玩家道具行动时才
  执行唤醒。pending_turn 保存剩余行动，脚本结束后继续执行。
  有更早换人消息时先停在笛子行动之前，等已有文字退出才唤醒，
  不把这些消息覆盖在笛子页下面。page() 不能跳过演奏等待。
* 新增六项测试：三种文本速度的 450 帧不可跳过演奏与一次音频请求；
  catchy 段落等待 fresh press、翻到 tune 页且不发演奏；单打后续
  HP/PP/逻辑 RNG 在脚本期间不结算、结尾才发动敌方行动；catchy 也
  占道具行动，保持混乱/中毒/库存；双打两位使用者真实背包按键路径，
  选择时不唤醒、关闭后暂停后续动作、结束才继续，并保留库存与
  使用者混乱；先换人再笛子的消息次序。原有游戏集成测试增加声音总线
  请求次数/source/450 帧等待检查，等待预算扩为 2000 帧以包含演奏。
  最终 flute 筛选 17 passed / 0 failed（0.74s），CARGO_EXIT=0，日志
  assets/recreation-flute-script-targeted-final.log。
* Web WASM release、Linux dev 均 BUILD_EXIT=0，日志
  assets/recreation-flute-script-{web,linux}.log；firered-data 声音数据
  测试 10 passed / 0 failed（4.86s），日志
  assets/recreation-flute-script-sfx.log。原版资产索引存在 id338 的
  mus_poke_flute.wav，3 tracks / 24 notes / 6.75s，与 450 帧脚本等待
  分开。完整回归结果另补。
* 新发现待实现的实际音频缺口：firered-web/src/lib.rs:67 明示网页无
  audio backend；native sfx.rs 的 PlayFanfare 输出落入 AudioOut::play_id，
  它只查 SE_FILES，取不到 MUSIC_FILES 中的 mus_poke_flute。因此本轮
  的声音总线测试证明事件与等待，不能证明网页/Linux 已听到演奏。
  下一步应接入 Web Audio，并使 native 演奏使用音乐样本的一次播放，
  暂停/恢复 BGM，不误当循环背景音乐。现有音频波形尚未与 ROM 比对。
* 仍需继续：单打 plan_turn_action 的 AI/切换/道具选择仍在后续整回合
  规划里，尚未拆为原版唤醒前的行动选择与唤醒后的执行；状态图标更新、
  控制器返回/等待、临时特性导致 live/party 分离后的写回、全局帧 RNG
  与 ROM 演出逐帧对照仍未完成。共用脚本采用原版时长表，但不能代替
  完整帧时间差分证据。完整剧情/活动与全部平台仍待完成。
  未提交或部署，用户 ROM 和原始存档未改动。

* 最终 firered-app 全量 2121 passed / 0 failed / 11 ignored（192.99s），
  CARGO_EXIT=0，日志 assets/recreation-flute-script-full.log。
  git diff --check 通过；构建完成后仅更新台账，没有再改生产代码。


### 2026-10-09：网页实际音频、原生演奏/BGM 恢复及 PCM 混音修正

* 音频输出此前的缺口已复核：AudioOut::play_id 只取 SE_FILES，
  PlayFanfare 的 MUS_POKE_FLUTE 在 MUSIC_FILES，原生演奏无样本输出；
  网页没有音频后端；暂停/恢复音乐仅在 SfxBus 留逻辑状态。
* 加入 audio-mixer feature，将不依赖 cpal 的 Mixer/资产解码用于网页。
  AudioCommand 输送声音总线已接受的 Request、Fade、Pause、Resume、
  StopAll；独立队列只在外部后端注册时开启，不依赖最近 64 项日志窗口，
  每帧取走一次。原生 cpal 与网页都走 Mixer::command，优先级未获准的
  请求不输出。TitleScreen 和 BootScreens 提供声音总线的外部取走接口，
  同一个游戏随标题/开场画面交接保留注册及待输出命令。
* Mixer 对 PlayFanfare 读取音乐表的立体声样本，在 gSongTable 的实际
  player（id338 为 SE2/player2）播放一次；暂存 BGM Voice 的完整游标，
  不循环 6.75s 的笛子样本。按 sFanfares 450 帧对应的设备样本时长，
  Task_Fanfare 结束后从原位置恢复 BGM。更换背景音乐会丢弃旧的暂存
  曲目，不在演奏结束时回到旧地图音乐。Resume/Task_Fanfare 的继续
  行为对照 src/sound.c:190-203、249-266。Pause/Resume、淡入淡出、
  音效、循环音效停止、叫声也接入相同输出路径；MUS_DUMMY 清背景声。
* 浏览器实际采样暴露原有 Mixer 两处失真：i16 直接作为 f32 混音后
  clip 到 ±1，导致几乎全幅削顶；立体声插值使用相邻 interleaved
  声道样本。改为 PCM /32768，并按 +channels 插值同一声道的下一帧。
  合成的左右半幅输入测试钉住输出范围及中间采样，不能再把两声道混合。
* firered-web/src/audio.rs 使用 Web Audio 的双声道 ScriptProcessorNode
  拉取同一 Mixer。dotzuki GameLoop::on_user_gesture 在画布取得焦点的
  按键上恢复 AudioContext；暂停上下文时用游戏帧推进静音样本，解锁
  后从当前音乐位置播放。输出上下文跨标题/开场转换保留，初始化失败
  时控制台报告且队列继续排空。README 更新网页解锁方式、Linux
  --features audio 和 pkg-config/ALSA 开发依赖；原生默认静音构建仍保留。
* 六项新增测试：音乐表演奏的真实非零 PCM、原版 player、一次播放及
  等待后的精确 BGM 游标恢复；暂停/继续与更换曲目不恢复旧 BGM；SE/
  cry/StopAll 的输出；PCM 归一化和立体声插值；外部输出包含控制命令
  且优先级拒绝不发送；超过最近日志窗口的 100 项命令无丢失且只取一次。
  原生音频筛选 16 passed / 0 failed（1.05s），日志
  assets/recreation-audio-native-targeted-final.log；外部传输两项通过，
  assets/recreation-audio-transport.log。音频 feature 的完整最终回归
  2139 passed / 0 failed / 11 ignored（187.79s），CARGO_EXIT=0，日志
  assets/recreation-audio-full-final.log。首次 full 在 PCM 修正前为 2138
  项通过，仅作为阶段记录；它和浏览器初始/失败日志不替代最终验证。
* Web WASM release 与 Linux --features audio dev 均 BUILD_EXIT=0，
  assets/recreation-audio-{web-final,linux}.log。原生输出设备实际打开为
  cpal default device @ 44100 Hz，单项通过，assets/recreation-audio-device.log。
  本机缺 pkg-config/ALSA 开发包，包下载解压至 /tmp/firered-audio-deps，
  构建显式使用其中 pkgconf、alsa.pc 与现有 libasound.so.2；未安装系统包。
* 浏览器独立上下文测试本地 8081：强制暂停 AudioContext 模拟受限的
  自动播放环境，画布取得焦点后真实按键恢复为 running，48000Hz。
  最终 698 个回调/714752 样本，能量非零，峰值 0.503729，无 pageerror，
  QA_EXIT=0；日志 assets/recreation-audio-browser-title.log。标题画面、
  Enter 响应到新游戏 CONTROLS 说明画面均截图并目视检查，约 60 FPS，
  assets/recreation-audio-browser-{title,menu}.png。首个成功音频检查为
  assets/recreation-audio-browser-final.log。早期检查未等待画布焦点，
  无法验证按键解锁；另一个早期检查发现削顶，均已纠正后重新检查。
  原工作树 8080 预览占用端口，本工作树保留 http://127.0.0.1:8081/。
* 限制/待续：浏览器当前采用主线程 ScriptProcessorNode，尚需 AudioWorklet
  或等效稳定输出、重负载/后台标签/移动端及其它 dotzuki 平台验证。
  本轮没有浏览器内战斗使用笛子的完整通关流程；声音资产与混音仍未做
  ROM 波形差分，原生设备打开和浏览器非零 PCM 不能证明完全相同音频。
  拆分单打行动选择/执行、图标/控制器等待、全局帧 RNG、完整剧情与活动、
  全平台及逐帧图像/音频一致性仍未完成。本轮未提交或部署，用户 ROM
  与原始存档未改动。最后 git diff --check 通过。

* 后续复核开场路径发现 BootCue::Se(MUS_GAME_FREAK)：原版
  src/intro.c:1174 同样调用 PlaySE(MUS_GAME_FREAK)，不应因 API 名称
  就只查 SE_FILES。Mixer 的通用声音分支增加 MUSIC_FILES 样本回退，
  保留实际 player、rate/channels、一次播放，不附加演奏等待或自动
  暂停 BGM。增加真实曲目输出测试，原生音频筛选最终 17 passed /
  0 failed（0.47s），日志 assets/recreation-audio-native-targeted-complete.log。
  因这一生产修改，重新构建并运行完整回归；下条 complete 日志才是
  包含 logo 曲修正的最终证明，之前 full-final 等记录仅覆盖修正前版本。
* 包含 GAME FREAK 样本路由的完整音频回归实际终止成功：2140 passed /
  0 failed / 11 ignored（189.71s），CARGO_EXIT=0，
  assets/recreation-audio-full-complete.log。最新 Linux 音频版与 Web release
  构建成功，assets/recreation-audio-{linux,web}-complete.log。
  最新浏览器复核 QA_EXIT=0：699 回调/715776 样本，48000Hz，峰值
  0.531564、能量非零，无 pageerror；按键由 suspended 恢复 running，
  标题与新游戏 CONTROLS 截图更新，assets/recreation-audio-browser-complete.log。
  这些结果覆盖下一条叫声压音修改之前的版本。

### 2026-10-09：叫声压音按游戏帧计时，双打模式保留原音量

* 原版 src/sound.c:319-345、547-560：PlayCry_Normal/ByMode 将 BGM
  音量设为 85/256，Task_DuckBGMForPokemonCry 先跳过两个游戏帧，
  此后每个任务帧检查叫声结束并恢复 256。仅 CRY_MODE_DOUBLES 在
  ByMode 中不启动压音；WEAK_DOUBLES 仍压音。
* 旧 Mixer 将 duck_hold=2 在每个设备采样帧递减，且所有模式都压音。
  现以整数累加器按设备采样率产生 60Hz 任务节拍；短叫声提前结束仍
  保留两次计数等待，然后在任务检查时恢复。已存在任务接到新叫声
  只重设等待计数；ByMode 的 Doubles 不新建、不重设、不清除压音。
  原生 play_cry_id 与网页共享 command 分派，避免两个后端分歧。
* 新增提前结束短叫声在 12000/13379/44100/48000Hz 的任务计时回归，
  以及真实 Charizard Doubles/WeakDoubles 的压音区别与既有任务保持。
  原生音频针对性 19 passed / 0 failed（0.44s），CARGO_EXIT=0，
  assets/recreation-audio-cry-targeted.log。旧长叫声测试按任务节拍等待
  恢复，避免继续把设备采样帧误当游戏帧。
* 仍待修正：play_voice 当前按单个 CRY_PLAYER 清理旧 voice，实际会
  删掉另一叫声与合唱的第一轨；而原版 src/m4a.c:1660-1699 有两个
  独立叫声播放器，各有两轨。当前压音结束检测全部 cry voices，也
  不是原版 gMPlay_PokemonCry 最近播放器指针。xRELE 包络、任务节拍
  与全局原版帧调度、Script/ReleaseDouble/NormalNoDucking 调用差别、
  ROM 波形、AudioWorklet 输出仍未证明。本条修正只覆盖上述 ByMode
  与 Normal 路径；不声称完整 m4a 一致性。
* 修改后 Linux 音频版与 Web release 均构建成功（BUILD_EXIT=0），
  assets/recreation-audio-cry-{linux,web}.log。最新浏览器 QA_EXIT=0：
  48000Hz、706 回调/722944 样本，能量 2794.991996、峰值 0.496093，
  无 pageerror；真实键盘解锁 AudioContext，标题进入 CONTROLS 正常，
  assets/recreation-audio-cry-browser.log。未提交、未部署。
* 最终完整音频 feature 回归实际终止成功：2142 passed / 0 failed /
  11 ignored（194.66s），CARGO_EXIT=0，assets/recreation-audio-cry-full.log。
  最后 git diff --check 通过。复刻总目标仍进行中，后续优先处理叫声
  播放器与合唱轨，再继续原版逐帧/剧情/平台覆盖验证。

### 2026-10-09：两个叫声播放器、合唱双轨及最近主轨压音恢复

* 对照原版 src/m4a.c:1660-1699、1735-1756：SetPokemonCryTone 先扫描
  两个播放器的第一轨，只有序列与主声道均结束才可释放；忙时取 clock
  较大的播放器，严格 > 的比较使同钟时选择 0。每个播放器可有两轨，
  第二轨不会重新启动播放器。IsPokemonCryPlaying 检查传入播放器的
  第一轨；sound.c:547-560 的压音任务读取 gMPlay_PokemonCry 最近指针。
* Mixer 为叫声分配独立播放器 4/5（不占用 BGM/SE 的 0..3），一个调用
  只清除所选播放器一次，随后追加主轨和合唱轨，最多四条叫声采样轨。
  记录序列长度/设备帧起点：样本提前结束仍不立即释放等待中的序列，
  玩家时钟按 60Hz 映射并在序列结束附近截断。第三次叫声替换所选
  播放器的整组轨，保留另一个播放器的游标。压音任务只检查最近调用
  的主轨，其他叫声和合唱尾音不延长它；Doubles 的不压音规则仍保留。
* cries::chorus_semitones 改为用实际 pitch 的 tune 值计算
  ((tune + chorus) & 0x7F) - tune；此前直接 chorus/64 错误。原版
  SetPokemonCryPitch/Chorus 均保留七位。EchoStart/EchoEnd 的 192 在
  其各自 tune 值下差 +1 半音，而默认 tune=64 的 192 差 -1 半音；
  Encounter 的 20 差 0.3125 半音。历史 M529 笔记的 chorus/64 与
  “两条 voice 已实现同时播放”描述由本条修正，不作为当前实现证据。
* 新回归使用不同偏移的低音量常值 PCM，检查两个合唱轨对左右 PCM
  的贡献、第二次调用保留原游标、第三次替换最旧的一组轨、同钟取 0、
  样本结束但序列仍等待，以及旧主轨/当前合唱尾音存在时压音恢复。
  首次测试把 pan=63 误当完全右偏，断言失败；核对实际 63/64 残留
  左声道后修正期望，未修改增益实现。最终音频针对性 22 passed /
  0 failed（0.43s），CARGO_EXIT=0，assets/recreation-cry-pool-targeted-final.log。
  数据全量 351 passed / 0 failed（5.86s），CARGO_EXIT=0，
  assets/recreation-cry-pool-data-full.log；四项叫声数据筛选也通过。
* Linux --features audio 与 Web release 均 BUILD_EXIT=0，
  assets/recreation-cry-pool-{linux,web}.log。最新浏览器 QA_EXIT=0：
  48000Hz、707 回调/723968 样本，能量 2785.543464、峰值 0.509477，
  无 pageerror；真实键盘解锁 AudioContext，标题进入 CONTROLS 正常，
  assets/recreation-cry-pool-browser.log。未提交、未部署。
* 限制：序列播放器时钟仍由设备样本/60Hz 推算，并非完整原版 MPlayMain
  与全局帧调度执行器；xWAIT/FINE 精确边界、释放声道包络、全部调用
  API 的差别与 ROM 音频波形对照尚未验证。ScriptProcessorNode 仍待
  替换与重负载平台检查，完整剧情/全平台覆盖未完成。
* 当前资源另做权威状态复核：index.json 有 388 行，目录有 388 个 WAV，
  cries_gen.rs 有 388 条 include_bytes!；数据全量测试覆盖整表，历史
  M529 的 188/388 描述已过时。逐条比较当前 WAV 与原版源码
  sound/direct_sound_samples 下对应 WAV，参数与 PCM 全部一致（388
  项、0 差异），assets/recreation-cry-pool-asset-audit.json。此证据证明
  源码采样覆盖，不替代零售 ROM 数据位置与最终混音波形的差分。
* 最终应用完整音频回归实际终止成功：2145 passed / 0 failed /
  11 ignored（189.96s），CARGO_EXIT=0，assets/recreation-cry-pool-full.log。
  最后 git diff --check 通过。复刻总目标仍进行中。

### 2026-10-09：叫声尾音采用原版整数乘法释放包络

* 原版 src/m4a_1.s:219-237 的 SoundMain STOP 分支读取 release，
  envelopeVolume = envelopeVolume * release >> 8；乘法后为零且无
  pseudoEcho 时释放声道。叫声轨默认 pseudoEcho 为 0，模板 xRELE
  由 PlayCryInternal 模式赋值。数值大的 release 保留更多音量，
  衰减更慢；不是线性每帧减 release/256。
* 旧混音实现把 256/release 四舍五入成一两个设备采样帧，并线性
  削减声音，导致双打/吼叫在 length 到点后几乎立刻截断。现为每轨
  CryEnvelope 保存 8 位音量（255 起始）、模式 length/release，
  用整数设备采样累加器产生 60Hz 节拍；held 段之后每拍按原版乘法
  向下取整，零值停止。Normal 的 release=0 在 held 段末立即停止，
  其通常更短的原始采样仍可以先自然结束；主/合唱轨各自持续播放。
* 新 PCM 回归覆盖 12000/13379/44100/48000Hz 及 release 0/100/225/255，
  包括非整采样率的节拍边界；对照固定阶梯 255→224→196→172（225）
  和 255→99→38→14→5→1→0（100），检查左右实际输出及释放时长。
  真实 Bulbasaur Doubles 的尾音持续到采样自然结束，不再在 20 帧
  硬切；Roar1 的 length=10、release=100 路径约 15 帧后结束。
  原生音频针对性 23 passed / 0 failed（0.46s），CARGO_EXIT=0，
  assets/recreation-cry-envelope-targeted.log。数据层仅修正文档字段含义，
  参数未改。历史 M529 的线性释放描述与旧时长断言由此条修正。
* 限制：上述节拍仍由设备采样/60Hz 推算，未实现完整原版 SoundMain
  帧相位/主音量和左右声道整数舍入、硬件重采样与零售 ROM 波形差分。
  SfxBus::log_cry 的逻辑等待目前仍按原始 samples 秒数计算，不考虑
  模式音高与 held/release；它和场景固定 release 尾时长仍需原版核验。
  未提交、未部署，完整剧情/全平台复刻仍进行中。
* 最新 Linux 音频版与 Web release 均 BUILD_EXIT=0，
  assets/recreation-cry-envelope-{linux,web}.log。浏览器 QA_EXIT=0：
  48000Hz、707 回调/723968 样本，能量 2792.532509、峰值 0.496478，
  无 pageerror；真实键盘解锁音频、标题进入 CONTROLS 正常，
  assets/recreation-cry-envelope-browser.log。
* 下一步具体缺口：objects.json 有 11 处 CRY_MODE_ENCOUNTER、27 处
  NORMAL；game.rs::playmoncry 当前只识别 WEAK/FAINT，其余回退 Normal，
  因而事件遭遇的 pitch/chorus/volume 不正确。原版 sound.c:502-513
  的 IsCryFinished 等待 Task_DuckBGMForPokemonCry 退出后清理叫声
  序列，不是裸样本秒数；scrcmd.c:2090-2101 使用 PlayCry_Script 与
  IsCryFinished，Script 的压音语义也需与 ByMode 区分。已定位实际
  脚本/等待路径，下一轮按此修正并建立脚本与音频时钟的一致性证据。
* 最终应用完整音频回归实际终止成功：2146 passed / 0 failed /
  11 ignored（193.22s），CARGO_EXIT=0，assets/recreation-cry-envelope-full.log。
  最后 git diff --check 通过。复刻总目标仍进行中。

### 2026-10-09：剧情遭遇叫声模式、脚本专用压音与动态等待

* 原版 include/constants/sound.h 的 13 个 CRY_MODE（0..12）已完整
  映射，playmoncry 按符号、数字或 VarGet 风格变量解析；变量赋值
  token_value 也识别模式常量。先前仅识别 WEAK/FAINT，所有 ENCOUNTER
  回退 Normal，导致静态遭遇叫声的 volume=90、pitch/chorus 未生效。
* 输出新增 ScriptCry 请求来源，对应 sound.c:363-373 PlayCry_Script：
  包括 DOUBLES 在内都会压音、重设两拍计数；ByMode DOUBLES 仍不
  新建压音任务。SfxEvent 保留原 cry 分类与 JSON 形状，接受后的
  AudioCommand 携带 ScriptCry，原生/网页共用该分派。
* 数据层 primary_game_frames 对样本音高及 8 位乘法释放包络计算主轨
  结束估计；SfxBus 维护最新主轨终点与独立压音任务。每拍先跳过两个
  计数帧，此后主轨结束才撤任务。新普通/双打叫声仍更新最新指针，
  ScriptCry 与非双打 ByMode 可重设计数。legacy 裸样本 gate 保留给
  之前校准的进化/开场场景，未用未经 ROM 校验的新时长替换它们。
* waitmoncry 现在设置 ScriptWait::Cry，每帧轮询压音任务；即使当前
  无叫声也先让出一帧，符合 SetupNativeScript 的入口。等待途中新
  叫声延长任务会继续阻塞，不再只冻结调用当时的 run.delay 截止值。
* 数据叫声筛选 5 passed / 0 failed（0.08s），CARGO_EXIT=0，
  assets/recreation-script-cry-data-final.log；模式 ID/符号与边界回归通过。
  脚本/等待/分派四项 4 passed / 0 failed（0.24s），CARGO_EXIT=0，
  assets/recreation-script-cry-assets.log。首轮测试使用 VecDeque.last()
  编译失败，改为 back() 后重跑；失败日志不作为验证证据。
  音频 24 passed / 0 failed（0.44s），assets/recreation-script-cry-audio.log，
  含 4 个物种全部 13 模式的逻辑主轨时长与实际输出对照；当前差异
  不超过 1 游戏帧，明确只证明近似时钟一致，不证明逐帧 ROM 一致。
* objects.json 的 11 处 ENCOUNTER 已从真实编译语句执行并验证：
  Deoxys/Mewtwo/三鸟/Lugia/两处 Electrode/两处 Snorlax/Lostelle Hypno，
  均产生正确物种、encounter 模式、volume=90、pan=0 与 ScriptCry 输出。
  继续复核 triggers.json 又定位 Lorelei 场景 Lapras 与 Ho-Oh 两处；
  其测试夹具已追加至同一目标测试，最终补充结果见后续日志。
* 最新 Linux 音频版与 Web release 均 BUILD_EXIT=0，
  assets/recreation-script-cry-{linux,web}.log。浏览器 QA_EXIT=0：
  48000Hz、710 回调/727040 样本，能量 2816.875370、峰值 0.509477，
  无 pageerror；真实键盘解锁音频、标题进入 CONTROLS 正常，
  assets/recreation-script-cry-browser.log。
* 限制：压音任务和音频仍分别由游戏帧与设备样本推算，SoundMain/
  RunTasks 的真实相位、主轨边界与 ROM 场景逐帧未验证。IsCryFinished
  成功时 ClearPokemonCrySongs 的可变序列清零、Quest Log playback
  下 ScriptCry 不播放但仍建任务的分支、ReleaseDouble/NoDucking
  API 尚未完整实现；不能将本条视作完整原版音频控制器复刻。
  全剧情/全平台及 ROM 图像/音频差分仍未完成，未提交或部署。
* 补充两处触发场景的真实语句验证通过：统一遭遇夹具现在覆盖全部
  13 处（11 对象脚本 + 2 触发脚本），1 passed / 0 failed（0.58s），
  CARGO_EXIT=0，assets/recreation-script-cry-all-assets-final.log。
  这次只扩展测试夹具，未变更生产行为；完整回归进程覆盖相同最终
  生产代码，13 处补充覆盖由此目标日志证明。
* 最终 app/data 完整回归实际终止成功：app 2151 passed / 0 failed /
  11 ignored（191.31s），data 352 passed / 0 failed（3.07s），CARGO_EXIT=0，
  assets/recreation-script-cry-full.log。最后 git diff --check 通过。
  复刻总目标仍进行中。


## 2026-10-09：零售 ROM 主轨关联探针与剧情叫声等待帧修正

* 在独立 BPRE rev0 副本上新增 tools/mgba/cry_timing_probe.lua 和
  tools/compare/verify_cry_timing_rom.py。ROM SHA1 为
  41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc；从零售命令表核验
  PlayCry_Script / IsCryFinished 地址，临时 RAM Thumb callback 调用
  原函数后恢复并执行正常 callback2。原 ROM、原电池存档不写入；
  输入状态为 recreation-oracle-resumed/states/pallet_outdoor.ss1。
* 38 个原版测例通过，进程实际 exit 0，证据为
  assets/recreation-cry-rom/verification.{json,log} 与 trace TSV：
  BULBASAUR/CHARIZARD 各全部 13 模式、静态遭遇 11 个不同物种，
  加一例旧 Normal + 新 Roar1 重叠。频率、PCM 配置 224/627、
  主轨关联、压音任务、脚本轮询、序列清零及分离尾音均直接读 RAM。
  此探针只证明受控场景中的 CPU/声道/任务行为，非全剧情或 PCM 波形差分。
* 修正上一条台账的近似模型：IsPokemonCryPlaying 检查 track/channel
  关联，FINE 解除关联后 release 尾音仍能播放。SoundMain 的 Q23
  采样推进与 MidiKeyToFreq 的整数插值决定自然结束帧；脚本在
  RunTasks 前轮询，任务移除要到下一帧才能观察到。
  数据新增 native_frequency / primary_link_frames；原 audible helper
  primary_game_frames 保留，避免把音频尾音时长混入脚本等待。
* SfxBus 使用关联端点、ScriptCry 同帧任务计数递减及下一帧可见性。
  ROM 观测 golden 覆盖 37 个关联端点与 26 个脚本轮询终点，均通过。
  BULBASAUR Roar1 第 11 帧解关联、第 12 帧放行；旧近似第 15 帧。
  CHARIZARD Faint 第 67 帧移除任务、第 68 帧放行。无样本路径仍
  最少等待 3 帧；新叫声覆盖最新主轨端点，ByMode Doubles 不建任务。
  opening/evolution 的旧校准裸样本 gate 未按未经验证的相位替换。
* 数据目标回归 6 passed / 0 failed，assets/recreation-cry-link-data.log；
  bus 目标回归 3 passed / 0 failed，assets/recreation-cry-link-bus.log。
  Linux audio 与 Web release 构建实际 exit 0，
  assets/recreation-cry-link-{linux,web}.log。浏览器 QA 实际 exit 0，
  assets/recreation-cry-link-browser.log：真实按键把 suspended 音频
  解锁为 running，48000Hz、708 回调/724992 样本、峰值 0.513992，
  无 pageerror，标题进入 CONTROLS 正常。本轮未提交或部署。
* 尚未修正的原版差异：IsCryFinished 成功会清零两份可变序列。
  重叠探针第 12 帧成功时旧主轨仍关联，第 13 帧才因清零结束；
  新 Roar1 尾音 envelope 从 38 到 14 继续播放。当前 AudioCommand
  尚未实现该副作用，混音器压音仍看 audible voice，player 复用
  仍会删除分离尾音。后续必须同步改造序列状态/关联/输出时钟，
  本条只修复剧情逻辑等待，不宣称完整原版音频控制器复刻。
  Quest Log 分支、全剧情/平台与像素/音频差分等总目标仍未完成。
* 完整回归实际 exit 0：app（audio-mixer）2140 passed / 0 failed /
  11 ignored（198.64s），data 353 passed / 0 failed（3.05s），
  assets/recreation-cry-link-full.log。另将剧情 VM 的宽松长时间等待
  改为原版 67/68 帧边界断言，目标 1 passed / 0 failed（0.52s），
  assets/recreation-cry-link-vm.log；此目标在完整回归编译后细化了
  测试，生产行为相同。git diff --check 与 Python 语法检查通过。
* Native audio feature 的补充目标回归实际 exit 0：24 passed /
  0 failed（0.45s），assets/recreation-cry-link-audio.log，涵盖 portable
  mixer 与 cpal 后端配置下的原有音频回归。最终 git diff --check 通过。


## 2026-10-09：剧情叫声序列清零、主轨压音与分离尾音

* 继续修正上一条的已验证差异。SfxBus 的 script_cry_finished 成功
  时输出 ClearCrySongs，日志不增加伪声音事件；失败轮询不发送。
  指令经现有同一输出管线到 Linux/Web portable Mixer。
* CryClock/Voice 区分主轨关联端点与实际 audible channel。ScriptCry
  用零售 ROM 验证过的 primary_link_frames，在端点恢复 BGM，而
  非等待 release 音量归零；按受控 field callback 的相位延迟到
  下一 SoundMain tick 开始输出，同帧 task 初始计数已经从 2 减为 1。
  generic ByMode 播放保留既有设备相位，改为 held note 结束便不再
  把释放尾音算作关联。BGM 仍只观察最新 primary，不跟其他叫声/chorus。
* ClearCrySongs 两个序列在下一音频游戏帧才结束；仍关联的声道
  进入自身 release，已解除关联的尾音保持。player 复用仅停止仍
  关联的声道，保留分离尾音；新请求重写一个 player 的模板会取消
  该 player 的待清零动作，另一 player 的待动作保留。
* portable 目标 14 passed / 0 failed（0.24s），实际 exit 0，
  assets/recreation-cry-detach-audio-final.log。含 2 物种 x 13 模式 x
  4 设备 rate（12000/13379/44100/48000）的 ROM 主轨结束帧压音恢复，
  以及旧 BULBASAUR Normal + 新 CHARIZARD Roar1 重叠测例：第 12
  帧尾音 envelope=38、清零时旧主轨仍关联，第 13 帧旧主轨终止、
  尾音 envelope=14，并验证两次 player 复用后分离尾音仍保留。
  golden 来源为 recreation-cry-rom 的零售 ROM trace/verification。
* 首轮目标 11 passed / 1 failed，失败是旧 duration 测试把
  cry_primary_playing 当作 audible duration；新语义正确返回
  Doubles 关联 21 帧而非尾音 47 帧。保留失败日志
  assets/recreation-cry-detach-audio.log；改为读取实际 primary voice
  的输出寿命，并加上一帧 ScriptCry 输出启动相位，再运行通过。
  未以放宽关联帧边界代替修正。
* Linux audio 与 Web release 构建均实际 exit 0，
  assets/recreation-cry-detach-{linux,web}.log。本轮未提交或部署。
* 限制：这是受控场景的关联/任务/序列停止与释放尾音复刻，仍非
  零售 PCM 逐样本一致。实际 PCM 的浮点插值/音高、设备音频与
  游戏帧异步相位、GBA 真实 VBlank 频率、SoundMain 12 声道优先级
  与抢占、Quest Log 抑制播放分支、其他 API 的调用相位尚未完整
  验证。全剧情、全平台和像素/音频差分的总目标仍进行中。
* 最终 app（audio feature）/data 完整回归实际 exit 0：app
  2155 passed / 0 failed / 11 ignored（190.27s），data 353 passed /
  0 failed（3.07s），assets/recreation-cry-detach-full.log。含新增成功
  poll 输出 ClearCrySongs 的 bus 回归及全部 26 项 portable/native
  音频回归。生产/测试源码在完整回归启动后未再修改。
* 浏览器 QA 实际 exit 0，assets/recreation-cry-detach-browser.log：
  真实键盘解锁 suspended -> running，48000Hz、710 回调/727040
  样本、峰值 0.533713，无 pageerror，标题进入 CONTROLS 正常。
  最终 git diff --check 通过，完整复刻目标仍未完成。


## 2026-10-09：零售整数音高接入实际叫声播放

* 复核当前状态发现 primary_link_frames 已采用 MidiKeyToFreq 整数
  表，但真实 PCM 播放仍用 2.powf 的等温指数近似，合唱轨再乘
  一次指数偏移；声音的实际频率与等待模型尚不相同。
* 扩展 cry_timing_probe.lua 记录第二 track 的关联与 SoundChannel
  frequency（MusicPlayerTrack stride 0x50）；verify_cry_timing_rom.py
  对每个测例同时核对主轨及 chorus 的独立整数插值。38 个零售
  BPRE 测例实际 exit 0，assets/recreation-cry-pitch-rom.log 与
  assets/recreation-cry-pitch-rom/verification.json/trace TSV。
  覆盖两物种全 13 模式、11 个静态遭遇物种及一例重叠；19 个
  带合唱的单叫声测例均读取实际两声道频率，非只用源码推算。
* CryParams 新增 native_chorus_frequency，与主轨共用整数系数
  表，但先独立执行 tune 的 7-bit wrap 与向 key 借位。实际
  SfxRequest Cry/ScriptCry 输出通路为每个新轨指定对应整数 Hz /
  device_rate，不改旧的 detached tail；Linux/Web 共用此 Mixer。
  primary_game_frames 的自然样本部分也改为整数频率除法。
  带自定义 semis 的低层合成/测试 API play_cry 保留指数参数语义；
  当前游戏实际调用均经 command 路径。
* 零售频率 golden 示例：Encounter 主轨/合唱=11058/11261Hz，
  HighPitch=11426/11633Hz，EchoStart=11058/11716Hz，
  EchoEnd=10834/11478Hz，Faint 主轨=8746Hz，Normal=10512Hz。
  旧 Encounter 指数计算为 11056.9528/11258.3509Hz；此次修正的是
  原版表内插与指数近似的实际区别，不是任意调音。
* 数据目标 7 passed / 0 failed（0.08s），实际 exit 0，
  assets/recreation-cry-pitch-data.log；音频目标 27 passed / 0 failed
  （0.49s），实际 exit 0，assets/recreation-cry-pitch-audio.log。
  新目标验证 13 模式 x 4 设备 rate x Cry/ScriptCry 的实际新轨
  pitch step，使用读取 ROM 的频率 golden，反向/合唱/尾音与
  主轨结束帧的既有音频回归也通过。
* 限制：本条证明名义音高与原版整数频率一致，未证明最终波形
  逐样本一致。输出位置/插值仍为 float，GBA Q23 重采样及真实
  VBlank/设备相位、12 声道优先级/抢占、Quest Log 分支等未完整
  复刻。全剧情/全平台/像素和音频差分总目标仍进行中；未提交或部署。
* Linux audio/Web release 构建均实际 exit 0，
  assets/recreation-cry-pitch-{linux,web}.log。浏览器 QA 实际 exit 0，
  assets/recreation-cry-pitch-browser.log：真实按键解锁音频，
  48000Hz、711 回调/728064 样本、峰值 0.542117，无 pageerror，
  标题进入 CONTROLS 正常。
* 最终 app（audio feature）/data 完整回归实际 exit 0：app
  2156 passed / 0 failed / 11 ignored（192.98s），data 354 passed /
  0 failed（3.05s），assets/recreation-cry-pitch-full.log。最终
  git diff --check 及 Python 语法检查通过，总目标保持进行中。


## 2026-10-09：叫声音频帧边界的分数样本相位修正

* 从当前代码建立会失败的回归，复现非整除 60Hz 的设备采样率
  相位错误：先旧 Normal、6 个游戏帧后新 CHARIZARD Roar1，
  44117Hz 相对第 12 帧的包络读到 99，零售 ROM golden 应为 38。
  目标实际 exit 101，assets/recreation-cry-phase-before.log；
  不是通过放宽音量容差掩盖差异。
* 原因是每次 command 使用 now + ceil(rate/60) 重建时钟，包络
  又从零余数独立计时；这丢失起始帧向设备样本取整后的余量，
  可能把一次整数 envelope 更新延迟一个游戏帧。ClearCrySongs
  也可能比共享下一帧边界多等一个设备样本。
* Mixer 统一下一 SoundMain 边界为全局设备样本/60Hz 网格；
  ScriptCry 开始、primary/chorus 关联端点、duck clock 与释放
  envelope 携带同一网格余量。CryClock 年龄改为全局 tick 之差，
  不再独立对 now-start 取整；清零两模板在下一共享 tick 生效。
  已释放尾音不重置，既有请求/播放器选择/音高逻辑不替换。
* 音频目标 28 passed / 0 failed（0.51s），实际 exit 0，
  assets/recreation-cry-phase-audio.log。新回归核对 13379/44117/
  48001Hz 的同一原版重叠场景：第 12 帧包络 38、第 13 帧 14，
  旧主轨在成功 poll 后的下一游戏 tick 解除关联，前一设备样本
  仍关联；原有各模式音高、主轨压音、分离尾音等回归保持通过。
* 限制：这是移植的 60Hz 音频网格及分数样本量化修正，未证明
  游戏线程与真实音频设备回调完全相位同步，也未把原 GBA 的
  VBlank/PCM Q23 波形和 12 声道抢占复刻为逐样本一致。
  本轮复核 game.rs 亦确认旅程回顾 Quest Log 尚未记录/播放，
  goto_if_questlog 恒 false，多处 Recording/CutRecording special
  仍为 no-op；完整游戏交付不能用正常游玩分支测试替代该缺项。
  总目标仍进行中，本轮未提交或部署。
* 最终 app（audio feature）完整回归实际 exit 0：2157 passed /
  0 failed / 11 ignored（190.39s），assets/recreation-cry-phase-full.log。
  本轮未修改数据 crate，不重复其上一轮 354 项已通过的回归。
  Linux audio/Web release 构建均实际 exit 0，
  assets/recreation-cry-phase-{linux,web}.log。
* 浏览器 QA 实际 exit 0，assets/recreation-cry-phase-browser.log：
  真实按键解锁 suspended -> running，48000Hz、709 回调/726016
  样本、峰值 0.502458，无 pageerror，标题进入 CONTROLS 正常。
  最终 git diff --check 通过，完整复刻目标保持进行中。


## 2026-10-09：旅程回顾原版场景／命令数据格式

* 在 Quest Log 仍未接入游戏的当前状态上，先实现后续记录和回放
  必需的原版数据格式。新增 firered-data::quest_log，保留四场景、
  单场景 0x668 字节、256 字节混排脚本及 32 命令扫描上限。
  NativeScene 保留完整原始 bytes，并提供 start/map/warp/有符号
  坐标、320 字节对象、384 字节旗标、208 变量及 256 字节模板访问。
* 实现 Input/Movement/GfxChange/Wait/SceneEnd 的动作解码和编码，
  normal event 的 action index、count nibble 与重复 payload。
  QL_SkipCommand 对 Champion 的 count nibble 作为 battle flavor
  使用，长度计算必须忽略该 nibble；Movement loader 比较整个
  header 而非只低 12 位。这两项原版细节均有独立回归。
  SceneEnd 为回放 runner 的终止动作，而非原版脚本扫描的终止符，
  解码扫描仍按 32 次/边界/无效 id 停止，保留零填充 Input。
* 新增只读 tools/mgba/quest_log_scene_probe.lua；隔离 BPRE rev0
  副本加载 pallet_outdoor.ss1，读取 gSaveBlock1Ptr 的四场景，
  不写原 ROM/电池存档。实际提取场景 0 start=2、map=3.0、warp=0、
  x=6/y=7，其他三槽空；首场景为离开家的记录，含 Departed
  header=35、action index=2、payload=[88,0] 及 native NPC 动作。
* docs/regression-quest-log-rom/pallet_scene.bin 为 1640 字节真实
  RAM 快照，SHA256=
  ffb8186dee15472d2369996545134f46148f5afeaf3af1b218b9273a0456d1c7。
  它仍在录制，脚本后部为零 Input，未人工补 SceneEnd。回归验证
  byte identity、全部段长、32 条读取/254 字节消费及命令重编码
  与前 254 字节完全相等。
* tools/compare/verify_quest_log_scene_rom.py 实际 exit 0，证据为
  assets/recreation-quest-log-rom/{probe.log,verification.log,verification.json,scenes.bin}；
  校验 BPRE SHA1、ROM 唯一的 43 项命令长度表（0x08456aa0）与
  移植常量相等、固定原版 fixture byte identity 及源代码推导的
  扫描结果。具体复现和验证范围在该 regression 目录 README.md。
  此校验未直接运行原版 decoder/playback 函数，不冒充 CPU 回放证明。
* 目标回归 5 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-data.log；完整数据回归最终实际 exit 0，
  359 passed / 0 failed（3.07s），assets/recreation-quest-log-full-data.log。
  新模块 rustfmt、Python 语法检查及 git diff --check 通过。
* 本条只完成原版场景数据层。游戏的记录触发、输入/人物动作
  采集、四槽环形轮转、SaveQuestLogData、GetQuestLogState 和
  goto_if_questlog 实际状态、Continue 自动回顾、文字/灰度/过渡、
  跳过与最后场景恢复尚需接入并核验；不能标记 Quest Log 已完成。
  本轮没有修改现有游戏存档 schema/流程或 UI，不重复音频/浏览器
  验证；未提交或部署，完整游戏/平台复刻目标仍进行中。


## 2026-10-09：旅程回顾动作播放器与暂停计时

* 新增 firered-app::quest_log::ActionPlayer，直接消费上一条原版
  Command 解码结果，滤出动作、保留 32 槽零初始化缓冲；事件
  描述仍留给场景控制器。ResetActions 初始即将首动作 raw[3]
  排入玩家 slot 0，不推进 cursor，输入初始为零。
* 按 reference quest_log.c 的 ResetActions / QL_TryRunActions
  实现：非零 delay 每帧只递减，减到零后的下一帧才执行；后续
  duration=0 或 0xffff 动作可在同一帧连续执行，而首动作
  duration=0xffff 仍正常倒数。SceneEnd 停止时不推进该动作
  cursor；Empty 转 ACTION_END 并推进到下一个动作供恢复。
* field controls lock 保留计数与当前四字节 FieldInput；文字/
  escalator 的 transition pause 在 RUNNING(1)/ACTION_END(3)
  之间切换，STOPPED(0) 不恢复。Movement/GfxChange 排入 32 个
  local-id 槽，同帧写同槽按原版覆盖，字段由对象消费后重置
  0xff；非法 local id/超过 32 动作输入显式拒绝。
* 原版真新镇 fixture 的回放帧边界目标通过：NPC local id 2 的
  动作于 15/143/160/192/209/337/369/386/450/482/546 帧排入，
  这是读取真实 RAM 记录后按原版 C 规则推导的计时，不是直接
  执行零售 QL_TryRunActions 的 CPU 观测。一个事件滤出后剩 31
  动作，零初始化的第 32 槽也按原版执行并结束，未用 Vec 长度
  提前截断回放。另覆盖正等待/零链、锁和暂停、哨兵和 Empty
  恢复、同槽覆盖及非法输入。
* 目标 5 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-player.log。WASM Web cargo check 实际
  exit 0（5.73s），assets/recreation-quest-log-player-web-check.log；
  现有代码 warnings 未作为本轮无关清理。零售场景/表 verifier
  重跑实际 exit 0，assets/recreation-quest-log-rom/verification.log。
  新文件 rustfmt 与最终 git diff --check 通过。
* 限制：这是可在 Linux/Web 编译并测试的动作播放器核心，尚未
  接到 FireRedGame 的 NPC/avatar/input、场景恢复、事件文字与
  Continue 流程；GetQuestLogState 等仍未接入实际 recording/
  playback state。存档轮转、记录触发、读档回顾、灰度/窗口/跳过/
  恢复以及零售 CPU/图像回放差分仍需完成。本轮没有改变当前
  Game UI/存档/音频行为，不以浏览器标题检查代替缺失的回顾验证。
  未提交或部署，完整复刻总目标保持进行中。


## 2026-10-09：旅程回顾动作记录器与原版有界脚本写入

* 新增 ActionRecorder，按 ResetActions / QL_TryRunActions 与 field
  capture 函数建立初始 face movement + 零 Input；32 动作上限，
  unlocked recording tick 累加 u16 delay（原版 wrapping），locked
  tick 不计时，容量满在下一 unlocked tick 转 STOPPED。
* 记录输入按 0x00ff00f3 过滤，不录 START/SELECT 等无关位；locked
  输入仍可写并使下一 delay=1。普通 player face(0..3) 去重，
  walk 等 >3 动作即使重复仍记录。普通 NPC/player 被锁时不写；
  explicit-duration 与 graphics 路径保留原版绕过锁/去重的差异。
  NPC 的 local/mapNum/mapGroup/movement 字节顺序保持原版。
* escalator out 写 Empty、进入 RECORDING_NO_DELAY(4)，in 恢复
  RECORDING(2)。这些是 gQuestLogPlaybackState 编号，与供脚本
  使用的 gQuestLogState（recording=1）区分。Empty 在 flush 中
  按 TryRecordActionSequence 的 default 分支序列化为 Input。
  Cut 输出 flush + Wait(1) + SceneEnd，普通 Finish 只补 SceneEnd；
  完成后重复 finish/cut 不再次追加。
* 新增数据 ScriptWriter，256 字节、零填充、按命令原子提交；
  空间/编码失败后模拟 NULL recording pointer，后续更小的命令
  也不可恢复写入。恰好写到第 256 字节允许，再写 SceneEnd 失败；
  32 动作已满时 flush 的自动 SceneEnd 失败并停止，与原版上限相同。
* 从动作捕获调用与事件复合输出重建真实 pallet_scene.bin 的完整
  256 字节 script：初始两动作、Departed(event35/actionIndex2/
  payload88,0)、NPC1 与 NPC2 11 组 movement/delay，已写 118 字节，
  后部零填充与零售 RAM fixture 完全一致。此结果证明输出字节，
  不宣称直接执行原版 recording 函数的 CPU 时序验证。
* app Quest Log 目标 10 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-recorder.log；数据完整回归 361 passed /
  0 failed（3.04s），实际 exit 0，assets/recreation-quest-log-recorder-data.log。
  Native cargo check 实际 exit 0，assets/recreation-quest-log-recorder-check.log；
  Web WASM cargo check 实际 exit 0（5.61s），
  assets/recreation-quest-log-recorder-web-check.log。零售场景/表 verifier
  重跑 exit 0，新文件 rustfmt 与最终 git diff --check 通过。
* 记录/回放核心现已具备原版动作/脚本规则，但尚未接入真实 field
  tick、NPC/avatar/input hooks、事件触发与重复事件归并、四槽
  snapshot/ring/save、GetQuestLogState、Continue 回顾与文字/灰度/
  跳过/恢复。当前 Game 存档 schema/UI 没有变化，不用标题画面
  验证替代这些缺项。未提交或部署；Quest Log 与完整复刻目标
  都保持未完成，下一步需实际连接记录触发和场景存档。


## 2026-10-09：旅程回顾四槽轮转与场景起始限制

* 复核原版 SetQuestLogEvent / ShouldRegisterEvent_HandlePartyActions：
  Used Pkmn Center 与 Used Field Move 不能单独启动一个场景，仅
  已经有记录时能写事件。因此不能把护士 special 直接当无条件
  记录入口。新增 party_action_blocks_scene_start，只表达原版
  party 起始 gate：未 GAME_CLEAR 的队伍排序/野战/普通训练师，
  未 CAN_LINK_WITH_RS 的用道具/持有物/部分 PC 操作被阻止；
  rival/champion/boss 等故事训练师保留例外。
* 新增 NativeScene SceneBank，四个完整 0x668 字节场景与独立
  EWRAM cursor：准备好的完整 scene 替换当前槽，结束递增模 4，
  保存按 SortQuestLogInSav1 从 next cursor 开始遍历并压紧
  startType 非零的场景，剩余槽清零，next=count%4。脚本更新
  只覆盖当前槽的 0x568..0x668，保留对象/旗标/变量等 snapshot。
  原版四段原始 bytes 不含 EWRAM cursor，RAM import 必须另给
  cursor，不能从一个已满/回卷的数组猜测。
* 新回归覆盖连续六场景后的实体槽 [4,5,2,3]、保存顺序
  [2,3,4,5] 与下一场覆盖后的 [3,4,5,6]；对每槽用真实 Pallet
  snapshot 加 map 标记并比较全部原始 bytes，验证排序不损失
  metadata/script。另覆盖空/部分 bank 清零、raw round trip、
  非法 cursor、只改当前脚本，以及 GAME_CLEAR/CAN_LINK_WITH_RS/
  story trainer 的起始 gate 四组状态矩阵。
* Quest Log 数据目标 11 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-bank.log；完整数据回归 365 passed /
  0 failed（3.16s），实际 exit 0，assets/recreation-quest-log-bank-full-data.log。
  app 记录/回放目标仍 10 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-bank-app.log。Web WASM cargo check
  实际 exit 0（5.73s），assets/recreation-quest-log-bank-web-check.log。
  ROM 场景/表 verifier 重跑 exit 0；新模块 rustfmt 与最终
  git diff --check 通过。
* 验证范围：bank/gate 的规则来自原版 C，排序轨迹为移植测试，
  不是直接调用零售 SortQuestLogInSav1 的 CPU 轨迹；fixtures
  的场景内容与格式已有零售 RAM/ROM 验证。不能将两者混为原版
  完整回顾证明。
* 尚未接入：Game 实际触发、现场 snapshot capture、地图限制/
  link/deferred battle/static wild/departure 等其余 gates、重复
  事件合并、JSON/原生存档流程、脚本 QL state、Continue 回顾、
  描述/画面/跳过/恢复。当前场景 bank 是数据层，Game save schema
  与 UI 未改，不宣称游戏已开始记录；未提交或部署，完整复刻
  目标保持进行中。

## 2026-10-09：修正旅程回顾人物动作槽范围

* 复核原版 quest_log.c 的 sMovementScripts 与 global.h：人物待执行
  movement/graphics 按 OBJECT_EVENT_TEMPLATES_COUNT=64 分配；场景动作
  缓冲为 32，现场活动对象为 16，三个上限不同。此前 app 的
  OBJECT_SLOTS=32 错误拒绝有效 localId 32..63，本次改为 64。
  保留 MAX_COMMANDS=32，不扩大原版单场景动作容量。
* 新增记录到脚本再解码回放的回归：localId 32/63、同帧重复动作
  覆盖、消费后清空；另覆盖高编号 graphics 与 movement 独立槽、
  graphics 同帧覆盖以及 64/255 非法编号。记录器拒绝非法编号时
  不增加动作数。graphics 测试验证底层原版 pending 数组格式，
  不表示已增加 NPC 换装的游戏入口。
* app Quest Log 目标 12 passed / 0 failed，实际 exit 0，日志
  assets/recreation-quest-log-template-slots.log；Web WASM cargo check
  实际 exit 0（1.13s），日志
  assets/recreation-quest-log-template-slots-web-check.log。
  新模块 rustfmt 与 git diff --check 通过。范围依据为原版 C
  数组/索引与移植回归，未直接执行零售 ROM 的高编号对象回放。
* 当前修正仍属于未接入 Game 的记录/回放核心。现场快照、事件
  触发、存档与 Continue 回顾等缺项继续保留；未提交或部署，
  完整复刻目标仍未完成。

## 2026-10-09：旅程回顾场景快照构造与模板坐标格式

> 后续复核已纠正本条的 flags/vars 分界：下述 384 字节/208 个
> 源自过期偏移注释，实际为 288 字节/256 个。详见后续 ROM
> 边界验证记录；此前完整字节往返不能证明字段含义正确。

* 新增 SceneSnapshot 与 NativeScene::capture/snapshot。按原版
  0x668 格式保存场景起始类型、地图/warp、玩家 signed16 坐标、
  16 个 20 字节 QuestLogObjectEvent、384 字节 flags、208 个
  little-endian vars、64 个 4 字节模板。构造时脚本 256 字节清零，
  后续通过场景 bank 写脚本。对象输入为原版压缩记录，不把较大
  的现场 ObjectEvent 内存直接当作 Quest Log 对象。
* ObjectTemplate 按原版 u32 bitfields 编解码：x/y 各 8 位绝对值，
  各有独立符号位，elevation 6 位，movementType 8 位。捕获
  模拟 C 赋值截断（包括 -32768），导入保留完整 raw word，
  不丢失负零符号位。app pending 槽改用共享模板数量常量。
* 回归覆盖所有 65536 个 signed16 坐标、固定预期编码字节、
  elevation 截断与负零；验证第 16 对象、第 384 flag 字节、
  第 208 var、第 64 模板及负 warp/玩家坐标的明确字节偏移。
  从已验证零售 Pallet fixture 读取快照，再捕获并写入原 script，
  全部 1640 字节一致；另核对前三个真实模板坐标、高度和动作类型。
* 数据完整回归 368 passed / 0 failed（3.03s），实际 exit 0，
  assets/recreation-quest-log-snapshot-data.log；app Quest Log
  目标 12 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-snapshot-app.log；Web WASM cargo check
  exit 0（16.15s），assets/recreation-quest-log-snapshot-web-check.log。
  两个 Quest Log 模块 rustfmt 与 git diff --check 通过。
* 此处验证快照格式与导入/重建，尚未从 Game 现场采集对象。
  Game 变量当前以名称存储，仍需原版数字槽映射；采集前还需
  SetPokemonCounts/BackUpTrainerRematches/BackUpMapLayout，以及
  对象状态与 template 来源。事件触发、存档/Continue/回放恢复
  仍未接入，不将字节重建等同于实际游戏回顾完成。未提交或部署，
  完整复刻目标保持进行中。

## 2026-10-09：纠正旅程回顾旗标/变量分界并用零售 RAM 验证

* 核对 vars.h 后发现此前读取 global.h 的过期偏移注释有误：
  FLAGS_COUNT=0x900，NUM_FLAG_BYTES=0x120（288），VARS_COUNT=256。
  QuestLogScene 的 flags 实际位于 0x148..0x268，vars 位于
  0x268..0x468；此前 0x2c8 分界把最前 48 个变量误当旗标，
  384/208 两个计数均错误。对象模板和脚本偏移仍分别为 0x468、
  0x568，整场景仍为 0x668，所以只做全字节往返无法发现此错。
* 修正数据常量、getter、snapshot 采集/构造与边界测试。新
  固定 fixture 断言读取真实 VAR_MASSAGE_COOLDOWN_STEP_COUNTER
  =500、VAR_MAP_SCENE_PALLET_TOWN_PLAYERS_HOUSE_2F=1、
  VAR_QLBAK_MAP_LAYOUT=78，避免重建/解码互相一致但字段错位。
* mGBA 只读探针新增 live-flags-vars.bin：读取 SaveBlock1 原版
  flags@0xEE0 长 0x120、vars@0x1000 长 0x200。零售 Pallet
  固定 state 中场景全部 256 个变量与现场逐字节一致；旗标只有
  byte257 的 bit0 不同，正是 FLAG_SYS_QL_DEPARTED=2056，场景
  保留 1、现场清除为 0。verifier 检查这项精确差异、三个变量
  固定值、完整场景 identity 与原有脚本表。未写原 ROM/save。
* ROM verifier 实际 exit 0，证据
  assets/recreation-quest-log-boundaries-rom/verification.json，日志
  assets/recreation-quest-log-boundaries-rom.log。完整数据回归
  368 passed / 0 failed（3.09s），实际 exit 0，
  assets/recreation-quest-log-boundary-data.log；app Quest Log 目标
  12 passed / 0 failed，实际 exit 0，
  assets/recreation-quest-log-boundary-app.log；Web WASM check
  exit 0（2.63s），assets/recreation-quest-log-boundary-web-check.log。
  rustfmt 与 git diff --check 通过，fixture README 已补充正确边界，
  前一条错误计数已加更正说明。
* 本次验证了原版字段边界，未执行原版 CPU 回放。变量名称到
  数字槽映射、Game 实际捕获、事件触发、存档/Continue 回顾仍
  待接入。未提交或部署，完整复刻目标保持未完成。

## 2026-10-09：原版变量编号映射接入脚本存储与回顾快照

* 新增 scripts/extract_vars.py 与 assets/vars.json，从参考
  include/constants/vars.h 解析所有名字/表达式，覆盖 0x4000..
  0x40FF 共 256 个存档槽、0x8000..0x8014 共 21 个特殊槽。
  VAR_QLBAK_TRAINER_REMATCHES 只有数组基址名字，另外三个槽
  0x40AB..AD 补数字名；生成器对缺槽/额外槽/重复编号显式检查，
  --check 验证资产与参考一致，不索引源码或修改参考 checkout。
* VarStore 现有 get/set/clear 接入 canonical 编号解析：真实
  VAR_* 名称、VAR_0xNNNN、hex/decimal 数字共享同一值。保留
  项目自有未知符号键；JSON 保存已知槽使用规范名称，读取历史
  数字名称也能回到原槽。现有 Game::var_value 直接走该存储，
  不仅增加一个未调用的独立转换工具。
* 修正原有按前缀判断 special 的缺项：VAR_RESULT、VAR_ITEM_ID、
  VAR_LAST_TALKED、VAR_MON_BOX_ID/POS、VAR_TEXT_COLOR 等全部
  按原版 21 槽判定为 EWRAM，不写电池保存，但跨地图保留。
  历史 JSON 中错误保存的 special/temp 读入时忽略，避免错误
  复活 scratch。其余持久剧情变量保留原有存档行为。
* 新增 native_snapshot/restore_native_snapshot 桥接全部 256
  存档槽：含 16 个 map-temp 槽，不含特殊 EWRAM 或项目自有
  符号。恢复原数组不会清除特殊变量或强制触发换图；零值清除
  对应槽，真实地图转换仍只清除 temp。回归涵盖全部编号的
  名称/数字一致性、全槽捕获/恢复/清零与三组生命周期，及
  用真实零售 fixture 验证按摩计步器、玩家二楼剧情、地图布局
  备份通过脚本名称可读，导出全数组与零售 snapshot 一致。
* 变量表 --check 实际 exit 0，日志
  assets/recreation-quest-log-vars-table-check.log；完整数据回归
  372 passed / 0 failed（3.06s），exit 0，
  assets/recreation-quest-log-vars-data.log；因改变现有 Game 变量
  行为，运行完整 app（audio-mixer）回归：2157 passed /
  0 failed / 11 ignored（193.35s），实际 exit 0，
  assets/recreation-quest-log-vars-full-app.log。Web WASM cargo check
  exit 0（10.44s），assets/recreation-quest-log-vars-web-check.log。
  vars.rs rustfmt 与 git diff --check 通过。
* 已接入的是脚本变量存储与 snapshot 桥接；Game 尚未采集
  Quest Log 场景，仍需完整对象状态/模板、备份 vars、记录事件
  触发、原存档与 Continue 回顾/文字/灰度/跳过/恢复。完整 app
  回归不等同于原版回顾 CPU/画面证据，未提交或部署，完整
  复刻目标继续保持未完成。

## 2026-10-09：旅程回顾旗标桥接与再战/地图/宝可梦数量备份

* FlagSet 新增 native_snapshot/restore_native_snapshot，覆盖原版
  0x900 bits / 288 bytes，按 bit0..7 原样保存包含临时/无名称
  数字旗标。恢复先替换全部 native bits，保留 0x900 以上的
  EWRAM/其他数字位；不自行换图或 ClearTempFieldEventData。
  回归逐位检查 2304 bits、末字节/零值覆盖、临时旗标和
  FLAG_DONT_SHOW_MAP_NAME_POPUP 的不同生命周期。
* 新增 prepare_scene_vars：按 QL_StartRecordingAction 顺序将
  partyCount<<12 + boxMonCount、四组再战 bit words、mapLayoutId
  写入真实 VarStore。数量由 owner 提供，按 SANITY_HAS_SPECIES
  包含蛋而不是使用图鉴数量。再战数组原长 100，只备份前 64
  元素，任何非零状态压成 1；restore_scene_backups 按原版
  RestoreTrainerRematches 将 bit 展开为 30/0，不改后 36 bytes。
  layout 备份为零时返回地图 header 默认值。回归有非零边界
  slot0/15/16/31/32/47/48/63、slot64/99 不进入备份、6/420
  数量编码 0x61A4、零备份/default-layout 与特殊变量保留。
* SceneSnapshot::capture_state 从现有 FlagSet/VarStore 采集，
  NativeScene::restore_state 恢复对应状态与再战/layout，现场
  对象/template/location 和派生 story mirror 仍由 owner 负责。
  使用零售 fixture 重建 flags/vars，验证场景记录保留 departed
  flag、恢复剧情计步器/临时变量，EWRAM/项目自有键不被替换。
* 只读 ROM 探针新增 live-scene-backups.bin，从 SaveBlock1
  layout@0x32 和 rematches@0x63A 读 102 bytes，verifier 检查
  layout=78 与四组零再战 word 与 scene 对应 vars 一致。
  实际 exit 0，证据 assets/recreation-quest-log-state-rom/
  verification.json，日志 assets/recreation-quest-log-state-rom.log。
  此固定场景仅证明零再战备份；非零再战恢复/数量编码规则为
  原版 C 移植测试，没有宣称零售 CPU 轨迹。
* 完整数据回归 375 passed / 0 failed（3.07s），exit 0，
  assets/recreation-quest-log-state-data.log；app Quest Log 目标
  12 passed / 0 failed，exit 0，
  assets/recreation-quest-log-state-app.log；Web WASM check exit 0
  （5.51s），assets/recreation-quest-log-state-web-check.log。
  新增桥接尚未调用于 Game 实际场景捕获，未改变既有 field/UI
  行为，因此未重复前条已通过的完整 app suite。模块 rustfmt
  与 git diff --check 通过，fixture README 已补充验证范围。
* Game 对象状态/模板采集、旗标派生 mirror 的同步、记录触发、
  场景存档、Continue 回顾/跳过/恢复仍待接入。当前增加的是
  faithful state bridge，不宣称游戏已有回顾；未提交或部署，
  完整复刻目标仍保持进行中。

## 2026-10-09：旅程回顾对象记录格式与原版恢复规则

* 新增数据 quest_log_objects 模块，移植 QL_RecordObjects 的
  20 字节记录：16 个具名旗标、fixedPriority/4 位 facing、
  4+4 位 elevation、graphics/movement/trainer/localId/map、
  signed16 currentCoords、trainerRange/previousBehavior/
  directionSequenceIndex/playerCopyableMovement。后者不能用
  当前 sprite animation frame 代替。新捕获按清空场景规则将
  unused bits/两字节 alignment padding 留零；raw import 原样
  保留它们。SceneSnapshot::capture_objects 与 NativeScene::objects
  桥接全部 16 槽，未丢弃 inactive/sentinel 记录。
* ObjectRecord::restore 按 QL_LoadObjects：模板以 localId 匹配，
  遍历 64 槽无 break（最后匹配者决定初始坐标/范围），模板
  坐标加 MAP_OFFSET=7、rangeX/Y 按 4 位保留。重新读取当前
  地形行为，previousCoords 按 current/left/right/up/down 顺序
  找 previousMetatileBehavior；无匹配保留清零的 (0,0)，不是
  任意相邻位置。signed16 网格调用边界按原版截断/回绕。
* 固定编码字节验证全部 16 个旗标位置、方向/高度截断、
  signed16 两端、unused/padding 的 import 与新 capture 区别；
  原版来源恢复规则测试覆盖模板末槽/重复 localId、五邻域
  优先级、未匹配模板/地形、坐标回绕。零售 Pallet scene
  逐字节重建全部 320 对象 bytes，核对玩家 localId255/
  padded(13,14)/facing1/movement11 与 NPC localId1/
  graphics23/movement7/(12,22)/elevation3，其他槽保留
  inactive localId/mapNum255。该证据来自只读零售 fixture，
  不是执行原版 QL_LoadObjects 的 CPU/画面轨迹。
* 完整数据回归 379 passed / 0 failed（3.05s），实际 exit 0，
  assets/recreation-quest-log-objects-data.log；app Quest Log 目标
  12 passed / 0 failed，exit 0，
  assets/recreation-quest-log-objects-app.log；Web WASM cargo check
  exit 0（5.59s），assets/recreation-quest-log-objects-web-check.log。
  只读 ROM verifier 重跑 exit 0，
  assets/recreation-quest-log-objects-rom/verification.json 与
  assets/recreation-quest-log-objects-rom.log。新模块 rustfmt 与
  git diff --check 通过，fixture README 补充对象验证范围。
* 尚未将此对象状态接入 Game：其 Npc 当前使用像素插值与
  简化移动状态，不能拿零值填充缺失的 native flags 就宣称
  完整采集。还需维护现场 native 对象状态/模板，恢复精灵与
  saved object array、派生剧情 mirrors、记录触发/存档及
  Continue 回顾/跳过/恢复。此次新增格式/恢复桥接，不改
  field/UI，因此未重复前次完整 app suite；未提交或部署，
  完整复刻目标继续进行中。

## 2026-10-09：修正实际 NPC 生成中的变量图像占位

* 检查 Game 现场采集的元数据时发现 spawn_npcs 将所有
  OBJ_EVENT_GFX_VAR_* 无条件渲染为 youngster（原 Trainer Tower
  占位逻辑），并且 token_value 未解析 OBJ_EVENT_GFX_* 常量。
  因此地图脚本不能用真实编号初始化图像，NPC 图像也不随
  VAR_OBJ_GFX_ID_0..F 的值选择。本次修正实际生成路径和脚本
  常量求值，不仅新增回顾数据 helper。
* 新增 extract_object_graphics.py 与 object_graphics.json，
  解析参考 event_objects.h 的 152 个静态图像、16 个变量图像
  编号，生成与 --check 检查范围/缺项/别名。数据 ObjectGraphics
  实现 VarGetObjectEventGraphicsId 的真实 vars 0x4010..401F
  读取、u16 截断到 u8，以及 GetObjectEventGraphicsInfo 的
  单次解析：非法 >=152 图像回退为 LITTLE_BOY=16，不递归解析
  变量指向另一变量。resolve 仍保留非法原编号，以区分对象
  graphicsId 与用于取图像信息的 fallback id。
* Game::spawn_npcs 变量图像读取真实 vars，支持模板数字 token，
  选择对应 sprites；沿用已有 meteorite 的 boulder 资产替代，
  未宣称此资产本身已经忠实复刻。Game::token_value 现可将
  OBJ_EVENT_GFX_* 转为原编号，地图脚本 setvar 得到真实值。
  原版来源：event_data.c::VarGetObjectEventGraphicsId 与
  event_object_movement.c::GetObjectEventGraphicsInfo/
  SetObjectEventDynamicGraphicsId，不将源码移植当零售 CPU 轨迹。
* 数据回归覆盖全部 16 槽、0x100+id 截断、变量链不递归、
  非法 152/200/239 fallback、未知 token；Game 回归实际调用
  spawn_npcs，检查槽 F、数字模板255、scientist/woman_1 的
  NPC/sprite 选择、little_boy fallback 与截断，并核对脚本常量
  SCIENTIST=55、VAR_F=255。这是实际生成路径测试，尚无这些
  变量场景的零售像素/帧轨迹对照。
* 表 --check 实际 exit 0，日志
  assets/recreation-object-graphics-table-check.log。完整数据回归
  381 passed / 0 failed（3.00s），exit 0，
  assets/recreation-object-graphics-data.log。因改变现有 Game
  生成/脚本行为，完整 app（audio-mixer）回归 2158 passed /
  0 failed / 11 ignored（187.21s），实际 exit 0，
  assets/recreation-object-graphics-full-app.log；Web WASM check
  exit 0（6.07s），assets/recreation-object-graphics-web-check.log。
  新数据模块 rustfmt、git diff --check 通过，未格式化巨大
  game.rs 或改动其他在途模块，README 已说明验证范围。
* 实际变量图像选择已修正，但 Game 仍未采集 Quest Log 场景；
  native 对象状态/槽、模板现场修改、记录触发、存档与
  Continue 回顾/跳过/恢复仍待接入。此次未提交或部署，完整
  复刻目标保持进行中。

## 2026-10-09：训练家之塔楼层职业图像、双打双人入口与缺失贴图

* 追踪真实地图进入流程确认：通用变量图像解析已经接入，但
  TrainerTower 地图脚本仍由手写流程接管，InitTrainerTowerFloor
  未执行原版 SetTrainerTowerNPCGraphics，变量没有写入职业值。
  新增 extract_tower_graphics.py 与 trainer_tower_graphics.json，
  完整提取原版 83 条单人/10 条双人 facility class 表。
  trainer_tower_graphics 支持资源中的 trailing comma、原名字
  与 FACILITY_CLASS_*，未知职业按原版回退 YOUNGSTER=18，
  区别于非法 object graphics info 的 LITTLE_BOY=16 回退。
* prepare_floor_graphics 按原版仅写选中的 slots：单打 1；
  双打从首名训练家的 paired class 写 0/3（两人的图像可不同）；
  淘汰赛按三名训练家写 2/0/1。其他 vars 保留。Game 当前
  楼层初始化/dispatcher 路径调用此规则并更新已生成 NPC 的
  sheet，不重建/清空运动状态。双打此前只启用第一名，现在
  两个对象可见，分别设置 opponent0/1。测试直接调用战斗后端
  验证 index1 的联合 doubles party；这不证明 A 交互会开始战斗，
  原版对象交互为对话，开战来自坐标触发。其他楼层脚本/站位/
  时序未由此宣称完成。
* 新 Game 回归直接从 Lobby 带 SINGLE/DOUBLE/KNOCKOUT/MIXED
  run 进入 1F，检查 sailor/little_girl/biker/cooltrainer_f
  真实 NPC/sprite、双打第二对象显示及战斗后端的联合队伍。数据
  检查图像表/未知职业、不同双人组合、确切变量槽与保留值。
  初始 Cue Ball 测试误预期 black_belt，核对原表实际为 biker
  后只修正预期；实现一直按提取表正确映射，未为过测改规则。
* 额外检查原版表实际需要 34 张 sheet，发现 TUBER_M_LAND
  在转换资源中缺失（只有变量使用，静态 map 事件收集漏掉）。
  从参考原版 people/tuber_m_land.png 用现有 indexed_png_to_rgba
  导出 160x16、10240 bytes，登记 npc_index 与 sprites_gen，
  两处生成文件仅新增 4/6 行，不重写其他贴图。SHA256
  62a2dcc38050dd20d86e76a048d453142f122eac71fb7c1d5c8534f76406a54f。
  converter 现额外收集两张 native tower 表，isolated temp 输出
  metas=[] 仍收集全部 34 sprites，新增 sheet byte identity
  exit 0，assets/recreation-tower-sprites-converter-check.log。
  数据回归逐职业检查 sheet 存在且 frame0 有可见像素。
* 表 --check exit 0，assets/recreation-tower-graphics-table-check.log。
  最终完整数据 383 passed / 0 failed（5.69s），exit 0，
  assets/recreation-tower-graphics-data.log。新增贴图后重跑完整
  app（audio-mixer）：2159 passed / 0 failed / 11 ignored
  （188.81s），实际 exit 0，assets/recreation-tower-graphics-full-app.log。
  最终 Web WASM check exit 0（5.35s），
  assets/recreation-tower-graphics-web-check.log。新模块 rustfmt
  与 git diff --check 通过，未格式化巨大 game.rs；未提交或部署。
* 验证范围为原版 C 表/PNG 导入、Game 实际 map entry 与战斗
  构造测试，未执行零售楼层脚本 CPU/完整像素帧对照。塔内
  手写 map flow 仍需替换/核验，Quest Log 实际对象采集/记录
  触发/存档/Continue 回顾仍未接入，完整复刻目标持续未完成。

## 2026-10-09：训练家之塔楼层 OnTransition 接回原版脚本

* 仅放行 TrainerTower_1F..8F 的 on_transition，执行现有编译好的
  TrainerTower_OnTransition / SetObjectsSingles / SetObjectsDoubles /
  SetObjectsKnockout。新地图事件模板先载入，InitTrainerTowerFloor
  写职业 graphics vars，脚本写模板坐标、movement、隐藏 flags 和
  VAR_TEMP_E/F，之后再生成 NPC。Lobby/Roof 与其余回调维持原状态。
* 移除运行时 apply_tower_floor_npcs 的手写 visibility/graphics 更新：
  该实现错误地把淘汰赛的另外两名训练家隐藏，并没有使用双打
  已通关分支站位。当前 post-spawn 仅保留诊断用 opponent 标记，
  不改变脚本所决定的可见性、图像和运动。已有 battle fixtures
  通过 cfg(test) helper 实际重进地图，不再使用手写初始化。
* 新回归从 Lobby 实际进入八层楼逐一检查：单打 (15,13)/左；
  双打 (10,12)、(10,13)/左；淘汰赛同时三人 (10,10)/下、
  (14,13)/左、(10,16)/上；相应触发 gate、home facing 均一致。
  回访已通关双打为 (10,12)、(11,12)/下，清除诊断 opponent；
  无挑战时四名 trainer 均隐藏、owner 模板仍可见、两组 gate 禁用。
  初次无挑战测试直接用构造器绕过地图进入，误计五个对象；修正
  fixture 为 Lobby→实际 enter_map，且按原脚本保留 owner，未改
  运行时规则迎合测试。此前 A 交互/直接后端开战的台账表述已纠正。
* 最终完整 app（audio-mixer）2160 passed / 0 failed / 11 ignored，
  185.44s，实际 exit 0；assets/recreation-tower-native-init-full-app.log。
  含原有坐标触发单打、双打/淘汰赛、败北返回与八层循环，以及
  新增 native transition 回归。Web wasm32 check exit 0（13.23s），
  assets/recreation-tower-native-init-web-check.log。git diff --check 通过。
  未格式化巨大 game.rs，未提交或部署。
* 范围限制：这是原版脚本解释器的 map-entry 状态验证，不是零售
  ROM CPU/完整像素时序对照。InitTrainerTowerFloor 原版还会按
  sFloorLayouts 切换单打/双打/淘汰赛布局；当前仅携带每层默认
  layout，此逻辑仍待接入。其余楼层 OnResume/OnFrame、屋顶/
  Lobby 流程与计时细节仍需完整核验。Quest Log 实际记录、对象
  状态采集、存档与 Continue 回顾未完成，完整复刻目标继续推进。

## 2026-10-09：训练家之塔三类楼层布局与零售 ROM 数据核对

* 核对原版 InitTrainerTowerFloor / sFloorLayouts：每层 SINGLE /
  DOUBLE / KNOCKOUT 三种完整布局，MIXED run 使用 CURR_FLOOR
  自身的 challengeType，无独立混合布局。新增可重复导入脚本
  scripts/extract_tower_layouts.py 与 assets/trainer_tower_layouts.json，
  导入 8x3 选择表及 24 份完整 grid/border/dimensions/tileset 名字。
  单打的 grid/border 同时与现有转换资产逐 byte 核对。导入保留
  原始 u16 collision/elevation/metatile 信息，不只复制图像差异。
* trainer_tower_layouts 数据模块按楼层/挑战类型选择布局；GameMap
  在身份与 tileset 匹配时替换整份 grid/border 并重置 metatile
  undo 基线，保留事件模板及 tileset 动画资源。Game 的原版
  on_transition→FUNC_INIT_FLOOR 在图像变量与 NPC 生成之前切换
  布局，修复所有挑战此前都使用默认单打布局的问题。
* 两项数据回归遍历 24 份完整 grid、负坐标 border wrapping，
  验证 setmetatile/restore_blocks 回到所选布局、切回 SINGLE 及
  非塔地图拒绝替换。新增 Game 回归从 Lobby 对四种 run、八层
  楼实际 enter_map，逐块比对选择结果并检查保留五个事件模板。
  1F (7,11) 原始 block：单打 0x32EE 可走；双打 0x0780 不可走；
  淘汰赛 0x338A 可走；实际 collision 与重载结果均核验。
* 新只读 verifier tools/compare/verify_tower_layout_rom.py 对用户
  BPRE rev0（SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc）
  定位完整选择表 0x0847A284，并从完整 grid 查找 MapLayout 头，
  交叉定位唯一 gMapLayouts 表 0x0834EB8C；按 24 个布局 ID 的
  指针核对完整 grid/border/dimensions，验证共 7344 grid words /
  96 border words，同一 tileset pair 0x082D4BB4 / 0x082D5094。
  exit 0，assets/recreation-tower-layouts-rom-check.log。只读 supplied
  ROM，无复制/修改存档；这是静态 ROM 数据/指针证明，不是 CPU
  执行或完整像素时序证明。
* 提取 --check exit 0，assets/recreation-tower-layouts-table-check.log。
  塔相关 app 21 passed / 0 failed（22.25s），exit 0，
  assets/recreation-tower-layouts-app-target.log。完整数据 385 passed /
  0 failed（6.61s），exit 0，assets/recreation-tower-layouts-full-data.log。
  完整 app（audio-mixer）2161 passed / 0 failed / 11 ignored
  （188.63s），实际 exit 0，assets/recreation-tower-layouts-full-app.log。
  Web wasm32 check exit 0（13.99s），
  assets/recreation-tower-layouts-web-check.log；Linux audio/debug-server
  check exit 0（20.80s），assets/recreation-tower-layouts-linux-check.log。
  新模块 rustfmt 与 git diff --check 通过，未格式化巨大已有文件，
  未提交或部署。
* 内建挑战的 24 个楼层布局切换已接入；超出短 e-Reader 挑战层数
  的 roof-layout 分支（版本/额外卡组差异）未在此实现。楼层其余
  OnResume/OnFrame、Lobby/Roof 全流程与计时仍待完整核验，Quest
  Log 实际对象采集/记录/存档/Continue 仍未接入。完整复刻未完成。

## 2026-10-09：训练家之塔 OnResume/OnFrame 与计时器边界

* 放行 1F..8F 原版 OnResume / OnFrame。OnResume 将 VAR_TEMP_2
  置零并调用真实 ResumeTimer；OnFrame 的 EnterFloor 行只执行一次，
  已通关楼层禁用 VAR_TEMP_E/F，当前楼层保留原来的挑战 gate。
  新 Game 回归覆盖四种挑战、八层楼，核对首次进入、不中途重复、
  resume 后重新检查，以及回访走过两种 battle row 不再触发战斗。
* 修复 RunScriptImmediately 上下文：即时地图回调此前使用普通
  start_script，遇到等待中的战斗/对象脚本直接拒绝执行。当前临时
  使用独立 immediate 执行模式，执行后恢复 pending ScriptRun，
  不触发普通脚本启动的对话重置、结束的自动 lock cleanup。保持
  原版回调对 flags/vars 的实际写入；一个尚有 pending 主脚本的
  即时回调必须同步执行完毕，否则明确失败，不悄悄丢失主脚本。
  Tower double finish 原来漏执行 field resume，现与单打一致接入。
* 新回归通过实际双打 coordinate row 开战，finish_double 后检查
  OnResume 写 VAR_TEMP_2=0，同时保留主脚本 label/frames/wait/delay
  与 battle VAR_RESULT=1。测试另显式设置 lock/owner/all 和对话
  状态，验证独立上下文不清空它们；塔坐标脚本自身没有 lockall
  指令，其输入锁来自运行中的 field context，不宣称该 row
  原本就拥有字节码显式锁。
* 新增 volatile tower_timer_running，模拟 gMain.vblankCounter1
  binding：StartChallenge / SetUpTrainerTowerBattleStruct 启动；
  GetOwnerState 停止；Resume 未见 owner 且 timer<215999 才 re-arm。
  native Resume 在 >=MAX 时只 clamp，既不重新启动已停表的计时器，
  也不解除仍活跃的 binding；GetCurrentTime 达 MAX 才 clamp+stop。
  VBlank/tick 使用原版 u32 wrapping increment，单独增量不暗中
  clamp，战斗/菜单帧继续计数。数据回归核对 wrap 与 MAX+1；
  Game 回归覆盖活跃/停表 Resume、GetTime 上限与 owner 停表。
* 原版 PRINT_TOWER_TIME 的 minutes/seconds 是空格右对齐，只有
  centiseconds leading zero；修正原先全用零填充，1:03.50 的
  string vars 现在是 " 1" / " 3" / "50"。CheckFinalTime 未存在
  port record 时按原版 MAX_TIME 初始纪录比较，满表相等不是新
  纪录，仍设置 checkedFinalTime；新增回归覆盖这种平局。
* 旧 clock-board fixture 在 owner dialogue 未完时强制换地图，
  新独立回调正确保留了该脚本；测试现先实际结束对话，再进入
  楼层并消费一次 EnterFloor，避免四帧 special stub 后的 map row
  覆盖 VAR_RESULT。没有为通过旧预期恢复错误的 map callback。
  塔相关回归最终 24 passed / 0 failed（22.37s），context 最终
  定向测试 exit 0（0.34s）。最早 full app 因追加时间格式/纪录
  修复而明确中断，最终以完成代码重新跑完，不引用中断日志。
* 最终完整数据 386 passed / 0 failed（5.97s），exit 0，
  assets/recreation-tower-callbacks-full-data.log。最终完整 app
  （audio-mixer）2164 passed / 0 failed / 11 ignored（186.63s），
  实际 exit 0，assets/recreation-tower-callbacks-full-app.log。
  Web WASM check exit 0（15.56s），
  assets/recreation-tower-callbacks-web-check.log；Linux audio/debug-server
  check exit 0（11.99s），assets/recreation-tower-callbacks-linux-check.log。
  git diff --check 通过，未格式化巨大源码，未提交或部署。
* 依据为 native script.c/main.c/trainer_tower.c/string_util.c 与
  应用流程回归，尚无零售 CPU 逐帧计时/地图返回对照。Lobby/Roof
  callbacks、结果板初始纪录及完整展示仍待核验；Quest Log 的
  实际采集/记录/存档/Continue 未接入，完整复刻目标仍未完成。

## 2026-10-09：训练家之塔大厅/屋顶回调、原版奖品与领取存档

* 核对 Lobby 原版五个回调和 Roof 两个回调并放行；Lobby 之前
  即使移出独立列表，也仍被 TrainerTower family 屏蔽，现明确
  放行五种 tag。Roof 运行共享 OnResume/OnFrame。原版 Lobby
  OnResume 仅因不可达的 setobjectxy 分支被编译器拒绝，新增
  opcode 后使用临时目录编译，确认目标 statements 完全一致。
  只提升该 root 的 runnable/gap 与计数，并更新 supported 表，
  保留既有 objects/trigger 内容。隔离复核确认全份 map_scripts
  与 native extractor 一致，含全部 7 个 Lobby/Roof callbacks；
  assets/recreation-tower-lobby-script-check.log。完整 extractor
  --check 在修改前已报告 triggers.json stale，此项仍待独立审计，
  没有借重生成覆盖已有触发表的变更。
* 原版 getplayerxy 读取 gSaveBlock1.pos，地图对象生成前也已是
  目标坐标。新增 transition_player_coords 的临时读取上下文，
  不再从旧地图 actor tile 决定 Lobby 电梯入口。实际 Route1→
  Lobby (17,9) 回归确认 OnTransition 的 world-map flag / TEMP_D，
  OnLoad 在 (17,10) 打开 0x287 地板、OnFrame 走下两格到 (17,11)，
  再关闭 0x2B4 barrier / collision 并清 TEMP_D。普通入口保留
  关闭状态，OnReturnToField 恢复五名 Lobby 对象。
* 败北 Lobby OnFrame 消费 hasLost，接待对话后向下走到 (9,8)，
  将 VAR_MAP_SCENE_TRAINER_TOWER 清零；原版 TEMP_0 gate 防止
  OnResume 重复接待。新增回归驱动完整消息/移动流程。旧 clock
  special fixture 先消费原版 entry row，避免跨四帧测试 special
  的结果被随后进层脚本覆盖，不改原版 callback 的寄存器行为。
* 移除屋顶 A 交互之前的随机维生素/全局 tower_prize 接管，实际
  Owner 对话调用原版奖品表、fanfare、物品收到/收纳和纪录脚本。
  GiveChallengePrize 现在尊重 Bag.add 的容量结果，失败返回1，
  不设置 receipt，之后可重试。四种类型的实际 Owner 对话回归
  各自检查对应物品、纪录及停表；满 stack 的对话分支完成后，
  释放背包空间再与 Owner 对话可以领到此前未收到的奖品。
  测试每次 A 后执行释放帧，让最后消息的 return/end 正常完成，
  避免连续人工 fresh-edge 在关闭对话时重新开启同一 NPC。
* 进一步追踪 StartTrainerTowerChallenge 与 TRAINER_TOWER 宏：
  receivedPrize 属于按挑战类型存储的 record，重新报名不清除，
  不是每个 run 可重领。新增 Game / SaveState.tower_prize_modes，
  成功发放时持久记录，StartChallenge 恢复该类型 receipt。
  回归验证四类各领一次、同类型重新报名结果2且不加物品、
  JSON save/continue 保留四个 receipts。serde default 支持旧
  存档缺失此字段；旧随机 tower_prize marker 无法确定原类型，
  不凭它伪造四种 native receipt。未写用户原有存档。
* 修复 native reserved local IDs：PLAYER=255 / CAMERA=127 /
  NONE=0（旧 PLAYER 错为0）；variable/decimal operands 同样可
  指向玩家/相机。setobjectxy 支持 active object 的 live position、
  s16 坐标，不改 home/template，不移动 inactive NPC；新回归
  覆盖变量/原始玩家 ID、负坐标、相机及重进地图恢复模板。
  原版 ResetObjectEventFldEffData 的 held movement/完整 ground
  effects 重置仍待补齐，当前 Lobby 分支因 ShouldWarpToCounter
  恒 FALSE 不会执行该移动，不据此宣称完整 ObjectEvent 复刻。
  StartChallenge 非法 mode 按原版回退 SINGLE，不再取模。
* 塔相关最终 27 passed / 0 failed（22.24s），
  assets/recreation-tower-lobby-target.log；setobjectxy 定向1项通过
  （0.28s），assets/recreation-tower-lobby-setxy-check.log。因追加
  receipt 存档修正明确停止了中间 full app，最终重新运行：完整
  数据 388 passed / 0 failed（3.26s），实际 exit 0，
  assets/recreation-tower-lobby-full-data.log；完整 app（audio-mixer）
  2168 passed / 0 failed / 11 ignored（186.81s），实际 exit 0，
  assets/recreation-tower-lobby-full-app.log。最终 Web WASM check
  exit 0（36.43s），assets/recreation-tower-lobby-web-check.log；
  Linux audio/debug-server check exit 0（27.95s），
  assets/recreation-tower-lobby-linux-check.log。git diff --check 通过，
  local_ids 单文件 rustfmt，未格式化巨大源码，未提交/部署。
* 验证为原版源码、隔离地图脚本编译及应用实际交互，未执行
  零售 CPU 领奖/电梯逐帧对照。核对原版发现 ttower_showresults /
  TIME BOARD 无地图调用；大厅成绩标牌实际调用 ShowBattleRecords，
  当前 trigger gap 仍为 special ShowBattleRecords，需以
  PrintTrainerTowerRecords 的实际屏幕为下一步入口，不能把
  未使用的窗口修复当作标牌完成。活动剧情整体、Quest Log 实际
  采集/记录/存档/Continue 与其他平台仍未完成，完整目标持续推进。

### 训练家之塔成绩标牌：原始画面资源与独立绘制模块

* 按实际 ShowBattleRecords / PrintTrainerTowerRecords 入口整理画面，
  新增 scripts/extract_battle_records.py 和 assets/battle_records/。
  提取 BG3 六个 8x8 瓦片（192字节）、1024项 tilemap（2048字节）、
  背景调色板及固定 GetTextWindowPalette(0) 的文字调色板（各32字节）。
  不使用玩家选择的边框调色板；PNG/PAL 的 RGB888 按 gbagfx 转为
  RGB555，瓦片左像素存低 nibble，支持 tilemap 的 H/V flip。
* 在获授权使用的 BPRE rev0 ROM（SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc）
  中匹配四份完整字节串：tiles 0x083F6388、BG palette 0x083F6448、
  tilemap 0x083F6468、text palette 0x08471DEC。提取与 --check / --rom
  校验均通过，assets/recreation-tower-records-assets.log。此验证证明
  静态资源一致，不等于零售 CPU 截图或交互时序对照。
* 新增 trainer_tower_records.rs 独立画面绘制：窗口内容原点(16,8)，
  标题相对(74,0)，标签(24,36+20i)，时间(96,36+20i)，四种挑战
  正确顺序、同一行基线。透明背景保留 BG3 条纹，文字为原版普通
  字体/1像素字距/灰色与浅灰阴影。未取得纪录由调用方传入 MAX_TIME，
  显示 59MIN. 59.99SEC.，不显示横杠；分钟/秒右对齐空格，百分秒
  为剩余帧*168/100，两位零填充。
* 两项针对性测试通过（计时字符串边界及四行绘制），
  assets/recreation-tower-records-render-test.log。生成并实际查看
  assets/recreation-tower-records-render.png（240x160 最近邻放大），
  确认标题、四行及原始边框布局。Web WASM check exit0（1.23s）和
  Linux audio/debug-server check exit0（5.38s），对应 records-web-check /
  records-linux-check 日志；Python编译、git diff --check 通过。
* 当前仅完成资源与绘制模块，尚未接入游戏 overlay 或提升大厅
  ShowRecords trigger 的 runnable。初始化8阶段、淡入、新按键A/B
  退出（Start不退出）、下一任务帧淡出及恢复大厅脚本/音乐仍待接入。
  未据静态画面宣称实际标牌可用；未重新运行完整 app 套件，未提交、
  未部署、未写用户存档。完整游戏目标继续保留。

### 训练家之塔成绩标牌：接入真实入口与返回大厅链

* game.rs 的 ShowBattleRecords 在 VAR_0x8004 非零时打开独立
  TowerRecords overlay。按模式读取 tower_records，缺失模式填
  MAX_TIME；不再用没有地图调用的 TowerBoard 代替实际标牌。
  新画面按 native MainCB2_SetUp 的8阶段初始化，再用共享
  PaletteFade 淡入，RunTasks 先检查上一次 fade.active 状态。
  只有新的 A/B 边沿退出，Start无效；SE_SELECT 在按键帧播放，
  淡出在下一任务帧启动。黑屏期间执行 ReturnToFieldLocal 的阶段，
  on_resume / on_return_to_field 与地图音乐恢复后，等待大厅淡入
  完成再清 overlay；等待的标牌脚本随后 releaseall/end，退出按键
  不会在同帧重新开启标牌。
* scripts/extract_object_scripts.py 不将 ShowBattleRecords 加入全局
  SPECIALS。仅放行 TrainerTower_Lobby_EventScript_ShowRecords 的
  精确 native 前缀（lockall/fadescreen/setvar VAR_0x8004,1/special）。
  临时目录全量提取，确认现有目标 statements 和 fresh 完全一致，
  只替换该 trigger 的 runnable/gap 与 runnable计数，保留其他表。
  复核 assets/recreation-tower-records-script-check.log；CableClub 的
  链接成绩脚本不在当前编译地图表中，也没有实现/宣称支持。
* 新实际 BG 交互回归从大厅(8,11)面朝北读(8,10)标牌，测试长按
  开画面的A跨越初始化/淡入不退出、Start不退出、保存计数结构的
  DOUBLE/MIXED记录和其他模式默认值在整屏像素中正确显示；分别
  A/B退出，检查按键帧仍为完整原画面、异步淡出/大厅淡入期间
  script_lock_all 保持、退出回调后待执行脚本仍在、下一帧解锁、
  坐标不变、地图音乐恢复、5名大厅对象在场、再次A可以重开。
  OnResume 的 ttower_shouldexit 原版写 VAR_0x8004=18，测试尊重
  这一共享寄存器结果，不错误要求返回后仍为开屏参数1。
* 定向3项通过（0.44s），assets/recreation-tower-records-flow-target.log。
  最终完整 app/audio-mixer 实际 exit0：2171 passed / 0 failed /
  11 ignored（193.54s），assets/recreation-tower-records-full-app.log；
  完整数据实际 exit0：388 passed / 0 failed（5.91s），
  assets/recreation-tower-records-full-data.log。Web WASM check实际
  exit0（8.83s），assets/recreation-tower-records-flow-web-check.log；
  Linux audio/debug-server check实际 exit0（27.15s），
  assets/recreation-tower-records-flow-linux-check.log。原始资源的
  --check / --rom 再次通过；Python编译、git diff --check 通过。
  仅格式化独立 screen 模块，未格式化巨大 game.rs，未提交/部署。
* 本次证明实际标牌交互可达并完整返回，仍没有零售 CPU 逐帧
  screen/field callback 对照。返回大厅绘制仍使用既有全场景
  fade_level 合成，尚不能证明 BG/OBJ 分银行调色在所有中间帧
  完全一致；native 对象重建、天气任务与 Quest Log 恢复尚未
  全部复刻。setobjectxy 的 held movement/ground effects 重置、
  活动剧情整体、Quest Log live记录/存档/Continue和其他平台
  仍待推进；完整复刻目标继续保留。

### setobjectxy：清除已发出的移动动作并保留后续队列

* 核对原版 MoveObjectEventToMapCoords / ResetObjectEventFldEffData
  （event_object_movement.c:2265/:1934）及 ScriptMovement_TakeStep
  （script_movement.c:202）：改坐标会清除 held/single movement，
  但不删除 movement script。原版在发出动作时即推进脚本指针，
  下一动作从新坐标开始；port 原先仍保留旧 lerp，下一帧会被
  拉回旧路径。新增 MovementTask.clear_held_action，取消当前
  timer/lerp/jump执行状态，只跳过已发出的动作。尚未发出的动作
  不跳过，第二次坐标写入不会错误跳过下一项；waited关系保留。
* setobjectxy 分别重置玩家、active NPC 和 active camera 对应
  task，不清除其他目标的队列。NPC 清掉旧 walking_to、原地步行
  和 script_step，并重置 cooldown，防止旧 AI 步落地；玩家清
  script_dir/run/in-place 并 place 为静止状态。保持 facing、
  home/template与无关对象状态。跳跃的已缓存 sprite y2 没有
  在 native MoveObjectEventToMapCoords / ClearHeldMovement 中清零，
  此处也不凭空把 jump_z 重置为零；仅取消旧动作的后续弧线更新。
* 新回归驱动玩家/NPC/相机 RIGHT 动作进行中改到(5,6)，确认
  后续 DOWN 的插值起点/终点为(80,96)→(80,112)，最终到(5,7)，
  队列正常结束；覆盖连续两次改坐标、保留未发出的首项、AI旧步
  取消和其他对象不受影响。测试用单次实际 step_script 调度，
  不能使用原 run_stmt_stub（它会额外推进4个 field frame）；
  后者已经开始下一动作，会导致对“刚重置”状态的检查失真。
  定向4项最终通过（0.55s），assets/recreation-setobjectxy-reset-target.log。
* Web WASM check实际 exit0（3.42s），
  assets/recreation-setobjectxy-reset-web-check.log；Linux audio /
  debug-server check实际 exit0（14.99s），
  assets/recreation-setobjectxy-reset-linux-check.log。git diff --check
  通过，无数据格式/原始存档修改，未格式化巨大源码、未提交/部署。
* 最终完整 app/audio-mixer 实际 exit0：2173 passed / 0 failed /
  11 ignored（186.84s），assets/recreation-setobjectxy-reset-full-app.log。
  本次仅改 app 的移动执行和指令调度，未改 data crate；没有将
  上一轮388项数据结果冒充本轮重跑结果。
* 地面效果的原版 hasShadow/hasReflection/inShortGrass/
  inShallowFlowingWater/inSandPile/inHotSprings 及完整 spawn/move
  trigger 状态未在现有对象模型中完整表示，本次不宣称完整重置。
  额外确认另一个缺口：MovementTask 落地目前写 NPC.home，原版
  ShiftObjectEventCoords 只写 current/previous coords、不写
  initialCoords；脚本步行后的巡游原点仍需按原版修正和验证。
  Script_ClearHeldMovement special 仍为 no-op，需要另行接入
  selected object 语义。上述项目、Quest Log 与剧情/平台整体均
  未完成，完整目标持续推进。

### NPC 当前坐标、巡游原点与模板坐标的原版区分

* 复核 event_object_movement.c 的 InitNpcForMovement / ShiftObjectEventCoords
  （:5308/:2249）：普通脚本步行只改变 current/previous coords，不
  修改 initialCoords。删除 MovementTask 落地自动改 NPC.home 的
  行为；后续步仍按当前位置执行，巡游范围继续围绕原出生点。
* 两条永久坐标命令原先也混淆了 live home 与模板：原版
  ScrCmd_setobjectxyperm → SetObjEventTemplateCoords 只改保存模板，
  ScrCmd_copyobjectxytoperm → TryOverrideObjectEventTemplateCoords →
  OverrideTemplateCoordsForObjectEvent 将 active 对象 currentCoords
  复制到模板，同样不写 initialCoords。前者不再移动 live home，
  后者从只写 home 改为实际 record_template_write；新对象生成
  才把模板位置作为自己的当前位置和初始巡游原点。
* 模板命令的数值/变量 localId 从当前 events 模板列表解析，避免
  OnTransition 尚未生成新对象时从旧 live NPC 获取名字；native
  SetObjEventTemplateCoords 的 u8参数对 VarGet u16截断一次。
  坐标按 s16 写入。VAR_LAST_TALKED 仍由当前脚本 owner 决定；
  无名字的模板及更完整的 selected-object 寄存器规则尚待审计。
* 修正旧 Miguel 测试的错误 home 预期：实际 DomeFossil 语句
  copyobjectxytoperm 保持 live home，记录新的 template position，
  当前地图中移除旧对象实例再 respawn 后读到新位置/新 home。
  新回归验证 NPC 连走 LEFT/DOWN 后 home 不变、没有隐式模板
  写入；setobjectxyperm 通过变量 localId（带高字节）写到(5,6)，
  原实例位置/home 不变，新实例使用模板(5,6)。Tower 原有3模式
  ×8层的 OnTransition 对象位置/朝向/触发门检查仍通过。
* 最终步行/模板定向1项通过（0.28s），
  assets/recreation-npc-home-step-target.log；Miguel指令定向1项
  通过（0.24s），assets/recreation-npc-home-copy-target.log；Tower
  24组合定向1项通过（0.73s），assets/recreation-npc-home-tower-target.log。
  Web WASM check实际exit0（3.66s），assets/recreation-npc-home-web-check.log；
  Linux audio/debug-server check实际exit0（15.30s），
  assets/recreation-npc-home-linux-check.log；git diff --check通过。
* 初次完整 app 揭示3项旧断言错误使用 home 充当步行/跳跃/滑行
  的终点（2171通过/3失败/11忽略，187.75s），保留日志
  assets/recreation-npc-home-initial-full-app.log。修正这三项检查为
  实际 tile 到达目标且 home 保持出生点，保留迈腿/跳跃弧线/
  滑行时间/玩家跑步等原动画检查；跳跃中间帧的 home 检查明确
  改称 initialCoords 不变，不把它冒充 currentCoords 半程切换。
  三项修正后的定向测试分别1项通过（0.17/0.16/0.17s），对应
  npc-home-jump/walk/slide-target.log；随后重新运行完整 app。
* 最终完整 app/audio-mixer 实际exit0：2174 passed / 0 failed /
  11 ignored（187.30s），assets/recreation-npc-home-full-app.log。
  本次未改data crate，没有重复数据套件或把先前结果当作新验证。
* 此处证明当前地图对象生成能消费模板写入，并未证明保存/
  Continue 的完整模板恢复。ObjectTemplateWrites 与 Quest Log
  live Game / SaveState 的衔接、current/previous coords 在移动
  中间帧的完整 native 表示、地面效果和 Script_ClearHeldMovement
  仍待完成。当前 hidden 字段混用 inactive 与 invisible，隐藏但
  active 对象的坐标/模板命令仍需分离状态后核对。其他手写场景/
  巨石/Deoxys 对 home 的赋值需要继续
  独立审计，未把删除脚本步行的写入当作所有对象状态已一致。
  未修改data crate、用户存档，未格式化巨大源码，未提交/部署。
  全剧情、活动剧情和其他平台仍未完成，完整目标继续保留。

### Continue 对象模板审计与完整原版模板容器

* 追踪 CB2_ContinueSavedGame（overworld.c:1691）：先加载保存的
  map header，再 LoadSaveblockObjEventScripts，只刷新64个模板的
  script字段，不调用 LoadObjEventTemplatesFromHeader。随后
  InitMapFromSavedGame（fieldmap.c:96）恢复地图视图并运行
  OnLoad，ReturnToFieldLocal 恢复对象、OnResume/OnReturnToField。
  正常 Continue 不执行普通换图的 OnTransition；continue-warp
  分支才通过 WarpIntoMap/CB2_LoadMap 走普通地图加载。
  当前 app.load_save 调用 enter_map，会丢模板、重跑OnTransition，
  属于实际缺口；不能在这条错误流程之后只补坐标来冒充原版恢复。
* 新增 firered-data/object_templates.rs：SaveBlock1 0x8E0起的
  64×0x18=0x600字节完整 ObjectEventTemplate 容器，终点0xEE0
  是 flags；与 QuestLog 的4字节压缩模板明确区分。保留整条
  24字节记录、padding、normal/clone union、图形ID、flag和script。
  坐标位于4/6，normal movementType在9，script指针在16，flag在20。
  SetCoordinates/SetMovementType 按原版遍历64项、仅修改首个
  localId匹配项；没有擅自去重或拒绝localId0。Continue刷新脚本
  按槽位顺序替换4字节指针，保留所有其他字节；调用方必须提供
  原版表读取的64个pointer word，模块不伪造未使用槽的脚本地址。
* 新增只读 tools/compare/verify_object_templates_rom.py，以 native
  PalletTown/map.json和常量头逐项匹配3个连续模板的非script
  字段与padding，并检查非零脚本在ROM范围、Oak的script为零。
  BPRE rev0 SHA1核验后唯一匹配0x083B4D84，72字节样本位于
  docs/regression-object-templates-rom/pallet_templates.bin，SHA256
  c52ada1ecee1a66a2efb72775627b49fb2aeaaf87c47a7ec606b465f7448dc77。
  assets/recreation-object-templates-rom-check.log；这是ROM静态
  模板验证，不是CPU运行中的存档对象数组或Continue帧对照。
* 4个新测试覆盖64槽全字节往返、正负s16边界、重复ID首项写入、
  不匹配ID不改状态、脚本刷新保留所有非script字节，及零售3条
  实际模板的图形/坐标/运动范围/flag/pointer解码。初始3项定向
  通过，assets/recreation-object-templates-target.log；添加零售
  fixture后完整数据实际exit0：392 passed/0 failed（3.05s），
  assets/recreation-object-templates-full-data.log。Web WASM check
  实际exit0（5.75s），assets/recreation-object-templates-web-check.log；
  Linux audio/debug-server check实际exit0（14.69s），
  assets/recreation-object-templates-linux-check.log。Python编译、
  git diff --check通过，仅格式化新模块，未提交/部署。
* 本次完成的是完整原版模板容器与原版Continue流程的缺口定位，
  尚未接入app/SaveState或替换load_save的普通进图路径，未运行
  完整app套件、未改用户存档，也未据data测试宣称读档位置已修复。
  另一已确认缺口：VAR_TEMP_0..F位于SaveBlock1.vars的前16槽，
  原版保存它们，普通换图才清；VarStore.saved_pairs/from_saved_pairs
  目前把TEMP排除，enter_map又清TEMP，必须和Continue恢复一起修正。
  当前实例/可见性/模板及完整地图视图的持久化仍待接入，Quest Log、
  全剧情/活动与其他平台未完成，完整目标持续推进。

### 电池存档保留 TEMP 变量，普通换图清理与持久化分开

* 按 SaveBlock1.vars（global.h:0x1000，256个u16）及
  CB2_ContinueSavedGame / ClearTempFieldEventData 核对：TEMP_0..F
  是SaveBlock内前16槽，原版电池存档保留，普通换图才清；
  gSpecialVars 在EWRAM，是另一种不存档的scratch。VarStore原先
  把二者都视为非存档，现在 saved_pairs 合并实际native TEMP槽，
  from_saved_pairs 恢复TEMP，saved_len计入它们；输出排序稳定。
  clear_temp仍清普通地图TEMP，与EWRAM的跨地图存活规则无冲突。
* 保留legacy兼容边界：VarStore里FLAG_TEMP_*是旧flag shim，不
  当native变量写入vars；actual flag由独立FlagSet保存。未知
  VAR_TEMP符号也不伪装成native前16槽。gSpecialVars仍不会从
  旧JSON恢复。修正VarStore和SaveState文档中“TEMP不存档”的
  错误说明，也纠正TEMP flags本来就属于flags save block的说明。
* 更新原有变量生命周期测试，保存TEMP后可由VarStore正确恢复；
  app.to_save也实际包含VAR_TEMP_2=9，不再维护“不保存TEMP”的
  错误预期。未将app.load_save仍走enter_map的TEMP清零编码成
  正确Continue断言，这条loader缺口留待原版路径接入。
  新测试把全部256槽的非零值经过JSON往返，恢复完整native
  snapshot，再clear_temp仅前16槽变零；同时验证VAR_RESULT和
  legacy FLAG_TEMP shim不进入变量存档、数字ID别名仍读同一槽。
* 初始变量定向8项通过，assets/recreation-temp-save-target.log；
  新增全256槽JSON回归后的完整data实际exit0：393 passed /
  0 failed（3.02s），assets/recreation-temp-save-full-data.log。
  Web WASM check实际exit0（37.82s），
  assets/recreation-temp-save-web-check.log；Linux audio/debug-server
  check实际exit0（50.32s），assets/recreation-temp-save-linux-check.log。
  git diff --check通过，仅格式化小型vars模块，未提交/部署。
* 最终完整app/audio-mixer实际exit0：2174 passed / 0 failed /
  11 ignored（187.74s），assets/recreation-temp-save-full-app.log。
* 这是snapshot/变量容器的native持久化修正，尚未替换Continue
  loader。app.load_save仍调用普通enter_map，可能再次清TEMP、
  丢模板并重跑OnTransition；完整对象模板、saved map view、
  对象实例/可见性、Continue-warp和Quest Log恢复仍待接入。
  未写用户存档、未据data JSON回归宣称实际Continue已完整修复。
  全剧情、活动剧情和其他平台未完成，完整目标继续保留。

### 普通 Continue 独立加载入口，保留 TEMP 与现有模板修改

* 原版流程证据：overworld.c:1691 的 CB2_ContinueSavedGame 调用
  LoadSaveblockMapHeader / LoadSaveblockObjEventScripts，后者仅按槽刷新
  script pointer；普通分支不调用 ClearTempFieldEventData、
  LoadObjEventTemplatesFromHeader、RunOnTransitionMapScript 或 warp table。
  fieldmap.c:96 的 InitMapFromSavedGame 运行 OnLoad；随后
  ReturnToFieldLocal / ResumeMap(FALSE) 运行 OnResume，再运行
  OnReturnToField。只有 UseContinueGameWarp 分支重新走普通地图加载。
* load_save 改用独立 continue_saved_map，不再进入 enter_map，也没有
  在错误回调执行后补写 TEMP 的做法。恢复 party/bag/money 后才执行
  读档回调；保留 TEMP、普通换图会清的系统 flags、FLASH、巨石推移和
  当前实现中的模板修改。不执行 Route20 重置、Seafoam 落层标记、
  revealed_on_entry、fan-club 换图镜像等普通进图行为。
* Overworld_ResetStateOnContinue 明确清 Safari 模式和入口 scene var，
  roamer 更新历史并跳另一区域组；EWRAM Safari steps 不从旧JSON延续。
  新入口清任务/脚本锁/运动队列等瞬态上下文，恢复地图回调顺序为
  OnLoad -> OnResume -> OnReturnToField，不执行 OnTransition/warp table。
* SaveState 增加 serde(default) object_template_writes，记录当前 app
  的坐标/运动类型修改。ObjectTemplateWrite 移至 data/save 模块并在
  app 旧公开路径 re-export，JSON 往返保留，缺字段旧存档默认空。
  这只是已有 symbolic mutations 的持久化桥接，不是上节完整64槽
  native ObjectTemplates 的 app 接入，不伪造完整原版模板保存。
* 三个新增 app 回归：Pallet 全16个 TEMP 槽、TEMP/system flags、
  FLASH、sign-lady 模板坐标/朝向保留，scene=1 不被 OnTransition
  改成2；普通 enter_map 仍清TEMP并重载模板。Tower Lobby 保存
  player x=9/TEMP_D=17，OnLoad 读取后者打开 barrier，OnResume
  按原脚本把 TEMP_2 清零。Safari Continue 清模式/入口 scene，
  不清无关 TEMP 和 Strength。新增 data 测试覆盖模板修改 JSON
  往返及旧存档缺字段。修改先前错误的“Continue重置巨石”和
  “Continue保留Safari模式”测试预期，普通换图巨石重置仍受测试。
* 定向 Continue 5项实际通过（0.44s），另含原有 credits/main-menu
  两项；assets/recreation-continue-callback-tests.log。MtEmber 巨石
  实际按键推移/JSON/Continue 定向1项通过（0.41s），
  assets/recreation-continue-target.log。完整 data 394 passed / 0 failed，
  实际 exit0（6.18s），assets/recreation-continue-full-data.log。
  Web WASM check 实际 exit0（12.24s），
  assets/recreation-continue-web-check.log；Linux audio/debug-server check
  实际 exit0（30.55s），assets/recreation-continue-linux-check.log。
* 当前仍从 registry 重建地图并构造对象句柄，尚未恢复原版 saved map
  view/mapLayoutId 和完整 saved ObjectEvents。为了让 OnResume 的
  removeobject/setobjectxy 找到句柄，app 构造对象后执行该回调；原版
  此时已有存档对象实例，随后才重建 sprites。普通 NPC 当前位置、
  inactive/invisible 区分、avatar/完整 native 模板字节、Continue-warp、
  返回场景逐帧淡入及 Quest Log 接入仍待完成；未据回调测试宣称
  完整 Continue 或逐帧一致性。未改用户原存档、未提交/部署。
  全剧情/活动与其他平台完整复刻仍未完成，目标持续推进。
* 首轮完整 app/audio-mixer 实际 exit101：2176 passed / 1 failed /
  11 ignored（190.10s），assets/recreation-continue-full-app.log。
  唯一失败 rock_smash_breaks_and_persists 仍把 Continue 视作普通
  进图，断言岩石重生；依据存档 TEMP flag 与原版加载路径修正为
  Continue 保持移除，随后普通 enter_map 清 flag 并重生，保留
  实际 ROCK SMASH 剧情/徽章/动作/JSON 流程验证，未改运行代码
  来迎合旧断言。最终完整复验结果另记下方。
* 补查 global.h 的 SaveBlock1.savedMusic 位于0x002C，以及
  overworld.c:1039/1048 读写：它属于电池存档，不是瞬态 scratch。
  SaveState 增加默认空 saved_bgm，to_save/load_save 保留非零值，
  独立 Continue 入口保留它，普通 enter_map 仍清除。扩展实际
  Cinnabar OnTransition 的 savebgm MUS_FOLLOW_ME / Bill 模板测试，
  覆盖 JSON 后在另一地图的 game 中 Continue，BGM 与 Bill 模板保持。
  零值按原版无 override 解释，旧JSON缺字段默认无 override。
  saved map view 的后续证据：fieldmap.c:452/494 按玩家位置保存/
  恢复 MAP_OFFSET_W×MAP_OFFSET_H 的视野到 SaveBlock2.mapView，
  不是整张地图；load_save.c:177/188 保存/恢复全部16个 ObjectEvent。
* 存档对象后续接入的字段依据：global.fieldmap.h:212，ObjectEvent
  每项0x24字节，16项总0x240字节，SaveBlock1 0x06A0..0x08E0。
  active（bit0）与 invisible（bit13）不同；initial/current/previous
  坐标位于0x0C/0x10/0x14，facing/movement direction 共享0x18字节，
  还需保留全部状态bits、elevation、movementActionId、ground-effect
  标记和0x23尾padding。mapView 是256个u16，只写15×14=210项，
  原版 SavedMapViewIsEmpty 有越界读至512项的已标注BUG，后续实现
  不能把“保存整张地图”替代原版视野恢复。上述尚为审计证据，未接入。
* 包含 savedMusic 的最终 data 实际 exit0：394 passed / 0 failed
  （6.95s），assets/recreation-continue-full-data-final.log；最终
  Web WASM check 实际 exit0（38.67s），
  assets/recreation-continue-web-check-final.log；Linux audio/debug-server
  check 实际 exit0（51.66s），assets/recreation-continue-linux-check-final.log。
  实际 Cinnabar savedMusic/模板 Continue 定向1项通过（0.44s），
  assets/recreation-continue-saved-music-target-final.log。碎岩断言修正后
  的中间完整 app 实际 exit0：2177 passed / 0 failed / 11 ignored
  （193.88s），assets/recreation-continue-full-app-final.log；包含
  savedMusic 的最终完整 app 验证仍以另一个 terminal 结果为准。
* 包含 savedMusic 的最终完整 app/audio-mixer 实际 exit0：
  test result: ok. 2177 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 189.25s
  assets/recreation-continue-full-app-music-final.log。最终 git diff --check
  通过，保留完整复刻目标，未据本轮存档修正宣称全游戏完成。

### Continue 恢复原版保存的 15×14 地图视野

* 核对 fieldmap.c:452 SaveMapView、:494 LoadSavedMapView、:800
  GetCameraFocusCoords，以及 InitBackupMapLayoutData 的七格偏移：
  SaveBlock2.mapView 是256个u16（512 bytes），只写15×14=210项，
  其余46项原样保留。转换到 app map-local 坐标，保存窗口为玩家
  x-7..x+7 / y-7..y+6；不是整张地图或全部 setmetatile 修改。
* 新增 data/map_view.rs 原始容器，全512字节 LE 往返，capture 仅
  改210项，restore 按上述坐标写210项后清全部256槽；JSON 严格
  要求256个word。原版 SavedMapViewIsEmpty 误读至512项的BUG
  单独通过实际 adjacent_words 参数重现，不做 Rust 越界访问。
  app 当前无完整 SaveBlock2 的相邻256词，因此仅对自己的256词
  判空；全零 buffer 被相邻原版字段触发恢复的边界尚未接入。
* SaveState 增加默认空 map_view；to_save 从当前 virtual grid 采样，
  普通地图边缘按实际连接取邻图块，未填充的 padding 保存原始
  MAPGRID_UNDEFINED=0x03FF，不把 border art 写进 native raw buffer。
  独立 Continue 入口在初始化布局后、OnLoad 前恢复视野。旧JSON
  缺字段保留原布局。加载时使用已保存副本，不修改用户原存档。
* GameMap 视野恢复直接写原始地块而不注册 setmetatile undo；窗口
  外仍用 header grid。边缘 padding 保留在当前地图的虚拟格中，
  tile_source 使用它们渲染，连接碰撞读取保存的 collision bits，
  不被 registry 邻图覆盖。UNDEFINED 显示 native border metatile，
  elevation=0/collision=1，重新保存时仍取raw undefined；普通进图
  和重新设置 Tower layout 清掉这批 padding。
* 三个新 data 容器测试覆盖全字节/46项尾部保留、精确矩形及消费后
  全零、相邻尾部导致原版空buffer被恢复的BUG路径；另增 SaveState
  JSON/旧字段缺失测试。两个新 app 测试覆盖 Tower Lobby 视野两角
  的碰撞/层级原值、窗口外修改不保存、恢复先于 OnLoad（保存的
  closed barrier 随后由 TEMP_D=17 的 OnLoad 打开）、普通进图重建、
  旧存档回退；Pallet 北连接 native Route1(12,39) 采样，连接 padding
  保存内容用于渲染/碰撞，并在再次保存时保留原字。未用实现自身
  代替原版坐标范围，也没有保存整图来掩盖原版边界。
* 定向 data 3项实际通过，assets/recreation-map-view-target-data.log；
  定向 Continue 7项实际通过（0.44s），
  assets/recreation-map-view-target-app.log。完整 data 实际 exit0：
  398 passed / 0 failed（6.79s），assets/recreation-map-view-full-data.log。
  Web WASM check 实际 exit0（27.25s），
  assets/recreation-map-view-web-check.log。仅 rustfmt 新 map_view 模块，
  git diff --check 通过；未提交/部署。完整 app/Linux 结果随后记录。
* 这是 native 矩形视野恢复的接入，不是完整读档完成：完整16个
  ObjectEvent、active/invisible、保存的mapLayoutId、完整64个
  object templates、avatar、Continue-warp、Quest Log 仍未接入。
  app 原先的任意虚拟 padding setmetatile 写入规则仍待完整审计；
  目前保留和显示的是加载的视野 padding。未作 ROM CPU 逐帧对照，
  未据单元测试宣称所有连接布局、镜头锁定或全游戏恢复一致。
  主线/活动与其他平台的完整复刻目标仍在推进。
* Linux audio/debug-server check 实际 exit0（43.92s），
  assets/recreation-map-view-linux-check.log。首轮完整 app 实际 exit101：
  2178 passed / 1 failed / 11 ignored（188.37s），
  assets/recreation-map-view-full-app.log。唯一失败自行车链 fixture
  直接把旧室内存档的 map/x/y 改到另一地图，携带的 saved viewport
  因而覆盖新地图并挡住骑行；这是非法迁移旧视野的测试准备方式。
  改为实际 enter_map 后再保存/Continue，保留兑换、骑行速度与
  再次读档的完整流程断言，未删除视野来迎合测试。定向自行车1项
  实际通过（0.71s），assets/recreation-map-view-bike-target.log。
  连接视野测试补充修改前 Route1(12,39) 确实可进入的断言，再验证
  保存的 collision bits 能阻止同一个入口。最终完整复验另记下方。
* 再核对 CameraMove（fieldmap.c:656）：跨连接前 SaveMapView，
  LoadMapFromCameraTransition 后 MoveMapViewToBackup(direction) 搬移
  保存窗口的部分区域。这条原版跨图缓存逻辑尚未接入；当前普通
  enter_map 清本轮 restored padding 是 app 现状，不据此宣称原版
  所有连接进图都丢弃视野。后续需与 Continue 恢复分别核验。
  补强连接可达断言后的最终 Continue 定向7项通过（0.44s），
  assets/recreation-map-view-target-app-final.log。
* 最终完整 app/audio-mixer 实际 exit0：
  test result: ok. 2179 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 186.24s
  assets/recreation-map-view-full-app-final.log。最终 git diff --check
  通过，未改原用户存档、未提交/部署；完整复刻目标继续保留。

### Continue 保留 native mapLayoutId，完整布局表取代地块差异列表

* 原版依据：overworld.c:492 GetMapLayout 用 SaveBlock1.mapLayoutId
  的一基索引访问 gMapLayouts；LoadCurrentMapData(:551) 重置为地图
  header 默认编号，LoadSaveblockMapHeader(:558) 则保留存档编号。
  SetCurrentMapLayout(:978) 保存该编号；scrcmd.c:711 的命令操作数
  先 VarGet，所以符号、数字以及变量引用都需选中相同原版表项。
* 新增独立 extract_map_layouts.py，只生成 assets/map_layouts/table.json
  与 blocks.bin，不重生成现有地图图形/事件或其他生成文件。按
  native layouts.json 原顺序保留383槽（365个布局、18个NULL空槽），
  收集完整 grid/border 原字共487886字节；425个当前 map meta 的
  default symbol 与 native map.json 核对，包含 FireRed alternate
  layout list 的首项。ID不因空槽或未使用布局而重排。
* 用只读零售 BPRE rev0 ROM（SHA1已核验）逐项读取0x0834EB8C的
  gMapLayouts pointer，验证所有365条 header 的尺寸、border尺寸、
  完整 grid 与 border 字节，以及18个NULL pointer。数据里一批
  未使用Hoenn布局的native border尺寸为0但文件仍有8字节，原样
  保留且仍对照ROM，不把它们擅自改成2×2来假称可加载。
  assets/recreation-map-layouts-rom.log / recreation-map-layouts-check.log，
  --check同时逐字节核对生成物。未写/修改ROM或用户原存档。
* 新 data/map_layouts.rs 提供数字ID、symbol和map默认编号查找，
  完整地块/边框从raw LE数据读取。GameMap记录当前layout_id，
  apply_layout选择完整 grid/border/尺寸；tileset pair变化时使用现有
  同pair图形资产，保留当前地图identity/events/header性质。425个
  header默认布局均有可用图形且border尺寸非零。无图形或border=0
  的未使用布局保留数据但不伪装成可运行，app记录gap；NULL/越界
  ID同样不假装有效加载，不仿造原版非法索引解引用。
* SaveState新增serde(default) map_layout_id；新快照保存native编号，
  Continue先选存档完整layout，再应用非布局的OnLoad兼容镜像、
  恢复15×14 saved map view、执行OnLoad/OnResume/OnReturnToField。
  有明确存档编号时不重复Dunsparce/Seafoam的OnTransition布局选择；
  旧JSON缺字段保留旧回退。普通进图仍从header默认布局开始。
* setmaplayoutindex替换原3地图差异清单，支持全表symbol/数字及
  native VarGet数字变量引用。Dunsparce/Seafoam布局镜像也使用完整
  表项并设置编号；Tower原有8×3选择表仍决定具体layout symbol，
  然后走完整通用布局加载。修正旧测试把原版有效的SevenIsland
  door-open布局当成unknown/no-op的错误断言。未声称任意现场
  脚本调用的中间帧virtual-grid重建时序均已对照原版。
* 两项新app回归：全部24个Tower布局经过实际JSON/另一game中的
  Continue，全图逐word比较（包含15×14窗口之外），窗口内人为
  修改保留；Dunsparce saved DUG_OUT 即使当前无National Dex也
  不被OnTransition重新选择，普通进图恢复default，数字VAR8004
  引用能切回DUG_OUT，旧JSON回退仍可用。此处只证明layout/view，
  不据此宣称Tower活动challenge状态、对象实例或timer已完整读档。
* 新data测试保留NULL槽与一基编号，425个嵌入map的尺寸、完整raw
  grid、默认编号及图形可用性与native表核对；原有24个Tower完整
  layout测试仍通过。SaveState现有JSON/旧字段缺失回归加入layout
  ID。初始layout定向data 6项通过（0.10s），
  assets/recreation-map-layout-target-data.log；补强完整425图核对后的
  表定向1项通过（0.11s），assets/recreation-map-layout-table-target.log。
  Continue定向9项通过（0.46s），assets/recreation-map-layout-target-app.log。
  完整data实际exit0：399 passed / 0 failed（6.55s），
  assets/recreation-map-layout-full-data.log。Web WASM check实际exit0
  （41.84s），assets/recreation-map-layout-web-check.log；Linux
  audio/debug-server check实际exit0（20.54s），
  assets/recreation-map-layout-linux-check.log。Python编译、git diff
  --check通过，仅格式化新小模块和Tower布局helper，未提交/部署。
* 完整app结果随后记录。当前完整saved ObjectEvents、active/invisible、
  64槽native templates、avatar、Continue-warp、跨连接视野搬移、
  Quest Log与Tower活动挑战状态仍未全部接入，未作本轮Continue
  CPU逐帧比对。布局ROM字节验证不等于全剧情/活动/所有平台完成，
  完整复刻目标继续推进。
* 首轮完整 app 实际 exit101：2180 passed / 1 failed / 11 ignored
  （190.74s），assets/recreation-map-layout-full-app.log。唯一失败的
  Dunsparce prospector fixture 在当前访问中只改National Dex flags，
  然后错误地要求Continue重选DUG_OUT；原版仅OnTransition选择，
  Continue保留原saved mapLayoutId。补充直接Continue仍关闭走廊的
  断言，之后用实际enter_map执行SetLayoutDugOut再保存/读档，保留
  原来NPC对话、NUGGET领取及防重复领取流程。未改加载器迎合旧
  断言。定向实际1项通过（0.66s），
  assets/recreation-map-layout-dunsparce-target.log；最终完整复验另记。
  当前构造器/旧存档无完整对象实例时仍有Prospector按Dex的spawn
  镜像，模板写入优先于该镜像；不能据layout修复证明任意旧快照
  中NPC位置均已恢复。完整对象/模板接入将继续审计该边界。
* 最终完整 app/audio-mixer 实际 exit0：
  test result: ok. 2181 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 186.49s
  assets/recreation-map-layout-full-app-final.log。最终 git diff --check
  通过，未改原用户存档、未提交/部署；完整复刻目标继续保留。


### 跨地图连接保留 native 视野缓存（2026-10-09）

* 核对原版 `src/fieldmap.c:452-579,656-684`：CameraMove 在跨界
  位移之前 SaveMapView，LoadMapFromCameraTransition 与位移之后
  MoveMapViewToBackup。南北复制15×13=195个raw word，东西复制
  14×14=196个；北/西目标起点偏移一格，南/东源起点偏移一格，
  新露出的整行/列不覆盖，完成后清空全部256个word。
* SavedMapView新增四方向搬移，GameMap共用不写undo的raw-grid/
  padding写入。实际on_arrive连接路径用跨界前一格为capture中心，
  目的图OnLoad/OnResume后搬移缓存，保留地块ID、collision及
  elevation全部16bit；搬移后的到达地块重新判断surfing/BGM。
  没有把越界后的actor坐标误用作旧图窗口中心。
* data定向5项通过（0.02s），包括四方向复制数量、首末坐标/raw
  word、新行/列不覆盖、全部缓存清空及已有JSON/Continue检查；
  assets/recreation-connection-view-target-data.log。app新增两项
  实际按键回归均通过（0.32s），
  assets/recreation-connection-view-target-app.log：Pallet→Route1
  修改移入padding，JSON保存/另一Game Continue后返回Pallet仍
  保留，普通enter_map重新加载；Route3→Pewter→Route3验证原版
  -10/+10 connection offset、完整raw word保留及新列基线。
* 当前仅接入视野搬移。原版overworld.c:752的camera加载不重新
  初始化全部ObjectEvents，不走普通warp的完整重置/warp-table；
  port连接仍复用enter_map，该对象与callback差异未在这里解决。
  一格cardinal crossing已验证，camera锁定/多格跳跃/Avatar与
  ground-effects时序、16个完整saved对象、64个native templates、
  Quest Log、Tower挑战快照仍须继续；未作本轮CPU逐帧oracle。
  不能以这两项回归证明完整剧情/活动/所有平台完成。未提交/部署。
* 完整app/data与Web/Linux构建结果随后补记。
* 最终完整app/audio-mixer实际exit0：2183 passed / 0 failed /
  11 ignored（190.29s），assets/recreation-connection-view-full-app.log。
  完整data实际exit0：400 passed / 0 failed（6.51s），
  assets/recreation-connection-view-full-data.log。Web WASM check
  实际exit0（42.80s），assets/recreation-connection-view-web-check.log；
  Linux audio/debug-server check实际exit0（17.45s），
  assets/recreation-connection-view-linux-check.log。最终git diff --check
  通过，未改原用户存档、未提交/部署；完整复刻目标继续保留。
* 下一步对象连接审计定位到event_object_movement.c:2299-2322,
  2349-2353及1819-1856：原版先按camera delta搬移所有active实例
  的initial/current/previous坐标，再TrySpawn，最后根据当前或
  initial坐标是否仍在窗口移除实例；不能用目的图全部重建替代。


### Camera connection 保留对象地图身份及运行状态（2026-10-09）

* 核对原版event_object_movement.c:1276-1300,1340-1374,
  1819-1856,2299-2353：活动对象由mapGroup/mapNum/localId标识，
  camera delta同时搬移initial/current/previous；TrySpawn之后
  RemoveOutsideView，当前或initial坐标任一仍在窗口则不移除。
  窗口换算到map-local：player X−9..X+10，Y−7..Y+9，边界包含。
  InitObjectEventStateFromTemplate先检查已有map/localId及可用槽，
  所以addobject不重新显示已active但invisible的对象。
* Npc新增object_map及active，和绘制hidden分开。连接分支保留
  旧实例与sprite sheets，平移像素、home/initial、walking_to、
  movement task的插值端点及camera-object/grass-rustle坐标；不
  重置保留实例的facing、home_facing、movement、route phase、
  cooldown、jump、walk parity。目的图候选在窗口内才激活，同
  map/localId已有active实例不重建；先尝试spawn（player占一槽，
  当前限制15个active NPC），后按current/home两个位置cull。
  inactive同身份的旧placeholder用新template候选替换，避免
  再访addobject拿到旧坐标。新实例才seed dock/spawn草效果。
* 当前map的numeric/localId/script查找过滤object_map，active
  实例优先，避免两张图相同localId互相冒充。Collide用active
  判断占格，invisible仍可挡路；Npc AI/occupied及grass owner
  lifetime忽略inactive，addobject对已有active实例直接返回。
  实际add/spawn镜像同时激活，未把SetVisible当成新建对象。
  Tower Lobby return测试的人工脱场fixture改为active=false，
  对应native absent实例，而不是把invisible误当作inactive。
* 连接跳过普通run_map_warp_into_table、player/bike/leg/turn/
  grass/fade重置以及普通户外warp的Flash flag清除。仍执行
  TEMP清理、目的图template/OnTransition/OnLoad/OnResume与
  正常roamer connection move。临时地块视野搬移保留上一轮路径。
* 两项对象定向回归初版实际exit0（0.28s），
  assets/recreation-connection-objects-target-new.log。补充移动
  插值后定向实际exit0（0.96s），
  assets/recreation-connection-objects-target-final.log：真实
  on_arrive连接入口/南北往返，隐形active旧图对象保留地图身份、
  shifted current/home/walking_to及插值timer/endpoints、facing/
  cooldown/leg，自行车/Flash保留，numeric句柄不误指旧图对象，
  普通warp恢复默认对象；当前/initial分别留在窗口、两者都出
  窗口cull，含八个边界坐标与inactive无AI callback。
  后续补充addobject保持invisible及local_id_name过滤，完整回归
  以最终日志为准，结果随后记录。
* 仍非完整native ObjectEvents运行时：Vec与template placeholder
  尚不是固定16槽36-byte实例，previousCoords/elevation及全体
  native bitfields未接入，实例未保存到SaveState；npc remove
  仍可能移动Vec索引，通用add/respawn未全部按16槽/视野调度。
  此轮对象merge/shift位于目的图对象阶段，原版CameraUpdate
  是camera loader回调之后，OnLoad/OnResume和在途脚本的精确
  访问时序仍需CPU oracle与专用camera loader修正。自由步的
  TrySpawn/RemoveOutsideView、camera锁定、多格跳跃、完整Avatar/
  ground effects、原图primary tileset动画保留仍未全部完成。
  不能据此证明跨连接全部帧一致，Quest Log、Tower挑战完整
  快照和全剧情/活动/所有平台仍继续推进。未改原存档/提交/部署。
* 首轮完整app实际exit101：2184 passed / 1 failed / 11 ignored
  （234.26s），assets/recreation-connection-objects-full-app.log；
  插值/句柄补强后的同一失败完整轮实际exit101：2184/1/11
  （220.31s），assets/recreation-connection-objects-full-app-final.log。
  唯一失败Route24_25_chain的桥上sight battle：目的图远处NPC
  已正确不spawn，但端口旧自由步故意跳过TrySpawn，靠近后仍
  不出现。原版field_camera.c CameraUpdate每次delta!=0均调用
  UpdateObjectEventsForCameraUpdate，不因脚本/自由步而分流。
* 已恢复自由步camera生成/移除。respawn_objects按map/localId
  保留active实例，按当前窗口生成缺失/重建inactive候选，限制
  active数量，seed dock/草spawn仅对新实例，随后以current或
  initial任一坐标在窗内为保留条件。旧测试明确记录为了walker
  绕过native生成，现更名free_steps_respawn_unflagged_removed_
  objects_like_native_camera_update并按原版要求断言MtMoon
  无旗标MIGUEL在自由步后回来，不继续固化该兼容偏差。
  Route24_25_chain修正后实际exit0（1.26s），
  assets/recreation-connection-objects-route24-fixed.log。
* 调试teleport无普通原版camera动作对应，补充spawn保证定位到
  连接目的图远处后可交互；该调试辅助保留已存在fixture实例，
  不主动cull。真实on_arrive/free-step和连接始终执行cull。
  初次把debug teleport也cull的专项轮实际exit101：851 passed /
  12 failed / 5 ignored（47.58s），
  assets/recreation-connection-objects-camera-game-tests.log；12项
  动画/剧情fixture依赖直接定位时仍能检查既有实例。恢复该debug
  行为后的完整game::tests实际exit0：863 passed / 0 failed /
  5 ignored（79.48s），assets/recreation-connection-objects-camera-
  game-final.log，包含Route24链、自由步重生、对象/视野连接、
  Lobby return与原有NPC/草/剧情动画。未删除失败用例。
* 以上补充替代本节先前“自由步TrySpawn/RemoveOutsideView未完成”
  的部分：已接入自由步pass；仍须修正原版loader后CameraUpdate
  的精确帧调度，普通加载目前仍非完整16槽/窗口spawn模型、
  inactive模板和脚本scene_object fallback并非native真实实例。
  未声称所有对象生成、移除、camera锁定与完整快照已经原版一致。
* 最终Web WASM check实际exit0（7.27s），
  assets/recreation-connection-objects-web-complete.log；Linux
  audio/debug-server check实际exit0（27.30s），
  assets/recreation-connection-objects-linux-complete.log。
  最终完整app结果另记；未改原用户存档、提交/部署。
* 最终完整app/audio-mixer实际exit0：
  test result: ok. 2185 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 215.01s
  assets/recreation-connection-objects-full-app-complete.log。最终
  git diff --check通过，未提交/部署。对象快照/16槽运行时、
  callback时序、Quest Log与Tower challenge完整持久化仍须继续，
  完整复刻目标保持进行中。


### Continue 恢复当前运行时已有的活动 NPC 字段（2026-10-09）

* 原版证据：load_save.c:180-205 SaveObjectEvents/LoadObjectEvents
  复制全部16×36-byte实例；global.fieldmap.h:212-268列出active/
  invisible、map/localId、initial/current/previous、graphics/
  movement、range、facing与directionSequenceIndex。Continue
  overworld.c:1691先保留实例、Unfreeze、InitMapFromSavedGame
  OnLoad，ReturnToFieldLocal:1936 ResumeMap(FALSE)/OnResume之后
  SpawnObjectEventsOnReturnToField/OnReturn。对象重建精灵后
  ResetObjectEventFldEffData（event_object_movement.c:1934-1944）
  清single movement/held movement与field effects；sprite data的
  interpolation、AI delay不是保存实例，不应继续旧脚本任务。
  InitNpcForMovement:5309-5323先把currentCoords移到目标格，再
  做sprite步行，所以步中Continue在目标格重画，而非保存小数像素。
* 新field_objects.rs显式作为当前Npc逻辑字段桥梁，非native二进制
  ObjectEvents块。SaveState新增serde(default) field_objects:
  Option<Vec<FieldObjectSnapshot>>：None为旧JSON回退，Some([])
  表示确实没有active NPC。只保存active实例，包括当前图之外
  跨连接保留的原图对象；存map/localId、resolved sprite、movement
  token、initial/current、range、facing/original_direction、
  invisible、trainer type/range、direction sequence index。
  当前坐标用walking_to目标（如有）或站立tile，不保留fractional
  sprite、cooldown、held/script action、jump/leg动画与任务队列。
* Npc补充movement_type原token（实际脚本改type与fan-club镜像
  同步），图形保存使用当前resolved sheet名称。Continue构造
  readonly header/script句柄后用快照覆盖physical实例字段；
  current-map placeholder全部inactive，snapshot没有的对象不
  被模板重生，跨图实例从其原图header重建脚本/句柄而坐标仍
  位于当前virtual grid。导入后实例存在于OnLoad之前，OnResume/
  OnReturn仍可找到并移除/移动它们。fresh sprite delay重建，
  不继承旧插值；旧JSON保持原template/boulder fallback。
* 新app三项回归：JSON→另一Game Continue恢复隐藏active NPC
  的目标格/initial/range/facing/type/route index/trainer字段，
  清walking/jump/held task与旧delay，再次保存逻辑快照一致；
  Pallet→Route1存档/Continue→Pallet保留隐形原图localId1实例，
  当前图localId1不误指它；显式空snapshot不spawn，下一camera
  update允许再生成，旧None仍使用模板回退。
* 初始Continue定向exit101：9 passed / 1 failed（0.55s），
  assets/recreation-field-objects-target-continue.log。旧Pallet
  fixture只record_template_write到8,8，却要求保存的live lady
  也重画到8,8；原版template与ObjectEvent各自保存。修正为
  explicit snapshot保留当时live位置/朝向，同时保留8,8模板写入
  并增加旧None模板fallback的8,8/Right断言，普通entry仍重新
  执行OnTransition。未改loader去覆盖保存的现场对象。
* 最终Continue定向实际exit0：13 passed（0.57s），
  assets/recreation-field-objects-target-app.log。data新JSON测试
  实际exit0：1 passed（0.02s），assets/recreation-field-objects-
  target-data.log，含signed连接坐标、全部bridge字段及缺失/
  empty区别。完整data实际exit0：401 passed / 0 failed（6.00s），
  assets/recreation-field-objects-full-data.log。Web WASM check
  实际exit0（12.94s），assets/recreation-field-objects-web-check.log；
  Linux audio/debug-server实际exit0（30.80s），
  assets/recreation-field-objects-linux-check.log。完整app结果另记。
* 此桥梁不能代表完整native16槽实例：仍缺previousCoords/
  elevation/graphics原编号/player record/多数bitfields/padding、
  fixed-slot和object/sprite slot顺序；原版64槽完整template块
  仍未接入Game。Sprite reset发生于ReturnToField精确阶段的
  scheduling与原版NPC状态机也未完成CPU逐帧核对；当前bridge
  提前清held/task状态，不能声称OnLoad/OnResume访问在途对象
  的所有时序已一致。Tower挑战状态/Quest Log/Continue-warp仍
  不完整，map移除Vec索引问题仍待修正。数据原生布局与logical
  persistence需继续统一，不能据本轮存档测试证明完整复刻。
  未改原用户存档，未提交/部署，完整目标持续进行中。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。
* 补强返程/顺序前的完整app实际exit0：2188 passed / 0 failed /
  11 ignored（192.29s），assets/recreation-field-objects-full-app-final.log。
  补强后的最终完整app/audio-mixer实际exit0：
  test result: ok. 2189 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 185.03s
  assets/recreation-field-objects-full-app-complete.log。最终Web WASM
  check实际exit0（19.30s），assets/recreation-field-objects-web-
  complete.log；Linux audio/debug-server实际exit0（6.31s），
  assets/recreation-field-objects-linux-complete.log。最终git diff
  --check通过，未改原用户存档、提交/部署。完整native对象/
  template块、Continue-warp、Quest Log与Tower challenge持久化
  仍须继续；完整复刻目标未缩减，继续进行。


### 移除对象不再压缩运行时索引（2026-10-09）

* 核对原版event_object_movement.c:1514-1538：RemoveObjectEvent
  仅将active置FALSE并DestroySprite，其他ObjectEvent槽位保持
  原编号；RemoveObjectEventByLocalIdAndMap先按active map/localId
  查找、立对应flag，然后停用。ScriptMovement保存objEventId，
  场地效果/锁定目标也不能因为前一个NPC被删而改指另一个对象。
* 移除NPC原来用Vec::remove/retain压缩，导致MovementTask.target、
  ScriptRun.owner、script_lock_owner、RustleOwner::Npc、emote/
  boulder等索引整体错位。新增deactivate_object仅active=false/
  hidden=true以适应当前renderer，不移除Vec元素。所有生产期
  self.npcs.remove(i)及三个bulk retain路径均改为停用：编译
  removeobject、item pickup、Cut/Rock Smash fallback、Seafoam
  hole boulder、fossil fallback、scriptless static legendary、
  story trainer aftermath、Sapphire fallback均不移动其他slot。
  removeobject对已inactive实例不立flag（原版active查找失败）。
* addobject遇到active实例仍是no-op（包括invisible）；遇到inactive
  同身份句柄时，从当前saved template创建fresh Npc并替换原位置，
  不把旧instance的推移坐标、walking target、jump/leg/route phase
  当作新spawn。忽略hide flag、legacy picked与boulder push链，
  template position/movement写入仍有效，fresh dock/grass spawn
  保留原生成规则，其他NPC索引不动。相机respawn的inactive
  replacement路径已采用同身份替换，此处补齐显式addobject。
* 两项新增真实运行时回归：remove localId1之后Vec长度不变，
  queued MovementTask target1实际turn仍改变原NPC1而非NPC2，
  lock/emote target不改，inactive对象不进入logical save快照；
  再add时读取8,8/FaceRight模板、清旧walking/jump/leg/route，
  其他slot不移动，再次add已active invisible仍不显示它。
  定向object_实际exit0：10 passed（0.54s），
  assets/recreation-object-slot-target.log。git diff --check通过。
* 唯一余留生产期self.npcs.remove在restore_field_objects的构造
  阶段，用于消费inactive header候选；该阶段已清tasks/effects/
  locks且尚未发布新的实例列表，不是live对象移除。少量测试
  fixture仍直接删除Vec以构造缺失对象，不作为native行为。
* 仍非完整native固定16槽引擎：目前按identity保留端口Vec位置，
  未实现全局first-inactive allocation/player/camera对象槽、
  36-byte raw记录/all bitfields/previous/elevation，也未解决
  所有inactive句柄被scene_object模板fallback识别为live的边界。
  未改变native script movement对原objEventId的关联语义，不以
  本轮稳定索引宣称任意删除/复用时任务结束帧均已CPU验证。
  actor/NPC完整二进制快照、64槽template、Continue-warp、Quest
  Log与Tower挑战保存仍须继续。未提交/部署或改原用户存档。
  完整app与Web/Linux检查结果随后补记，完整复刻目标保持进行中。
* CutsceneStep::Add人工scene镜像也改用同一add_object模板spawn，
  保留原center_camera调用，避免显式script与人工剧情对inactive
  的恢复策略分叉。新增回归通过实际start_cutscene/tick_cutscene
  验证9,8新模板生效且slot不变。补强后的object_定向实际exit0：
  10 passed（1.13s），assets/recreation-object-slot-target-final.log。
* 首轮完整app实际exit101：2189 passed / 2 failed / 11 ignored
  （224.26s），assets/recreation-object-slot-full-app.log。两个失败
  Oak starter与DottedHole并非未退场，而是fixture把Vec中保留的
  inactive槽当成仍在场：starter用未经active过滤的any判断球
  “仍存在”；thief_tile未经active过滤，退场后仍返回保留坐标。
  各自定向复现实际exit101（0.68s/1.21s），
  assets/recreation-object-slot-oak_lab_starter_choice.log及
  assets/recreation-object-slot-dotted_hole_sapphire_and_warehouse_door.log。
  原版移除只清active，完整36-byte槽并未从16个数组元素中消失。
  修改断言以active判在场；thief初始inactive时另保留模板5,9
  检查，全部九格降落、台词、退场、仓库门与starter授予/球移除/
  rival行为断言仍运行。修正后各自实际exit0（1.43s/2.70s），
  对应assets/recreation-object-slot-<testname>-fixed.log。
* 最终生产代码Web WASM check实际exit0（54.05s），
  assets/recreation-object-slot-web-final.log；Linux audio/debug-
  server实际exit0（31.01s），assets/recreation-object-slot-linux-final.log。
  之后仅更改上述test断言，未改运行时代码；最终完整回归结果另记。
* scene Add补强但旧“容器元素应消失”断言尚未更新的完整轮
  实际exit101：2189 passed / 2 failed / 11 ignored（286.13s），
  assets/recreation-object-slot-full-app-final.log；仍仅上述两个
  表示层断言失败。最终更新断言后的完整app/audio-mixer实际
  exit0：2191 passed / 0 failed / 11 ignored（250.55s），
  assets/recreation-object-slot-full-app-complete.log。最终git diff
  --check通过，所有进程已实际终止，无悬而未决的测试handle。
  未改原用户存档、提交/部署；完整16槽/原生对象与模板块等
  待办继续保留，完整复刻目标未缩减。

### 2026-10-09：脚本移动只查找活动对象，等待指定对象

* 本轮依据本地原版 `src/event_object_movement.c:1276-1300`、
  `src/script_movement.c:23-48` 与 `src/scrcmd.c:983-1035` 修正。
  localId/map 查找必须匹配 active 对象；不可把供 addobject 使用的
  inactive 模板 fallback 当成可执行移动的实例。新增 live_scene_object，
  保留 scene_object 的模板用途；隐形但 active 的对象仍能移动。
  数字及 VarGet 结果按原版 u8 参数取低字节，PLAYER=255、CAMERA=127
  也通过变量/数字解析；last_movement_local_id 保留完整 u16。
* applymovement 即使因对象不存在而失败，仍记录请求编号。
  waitmovement 的非零参数更新该编号，0 复用最后请求；每次记录
  当前 map，并只轮询指定对象的移动，不等待整个 movement Vec。
  即使对象已完成/不存在，SetupNativeScript 也先让出一帧。
  人工 Cutscene 的 Move(wait=true)/Wait 同步选择指定对象任务，
  不再在失败请求后误标记最后一个无关任务。
* 新增回归覆盖 inactive 数字/符号/脚本别名/变量/owner、addobject
  后再次移动、invisible active 目标、257/258/511 低字节转换与
  sMovingNpcId 完整半字；另外覆盖指定对象不会被另一对象的 Delay
  阻塞、跨 map 查询不误命中、最后失败请求仍供 waitmovement 0 使用、
  Cutscene 失败请求不等待其他任务。引擎设置 last_talked_object
  而没有 script owner 时，script_handle 也保留该编号，新增实际
  applymovement/waitmovement 回归验证护士鞠躬仍阻塞 callback。
* 首轮完整 app/audio-mixer：2191 passed / 2 failed / 11 ignored，
  187.88s，assets/recreation-live-movement-full-app.log。诊断发现
  badge fixture 在等待守卫转身的脚本结束后立即检查玩家落点，
  而玩家完整步行尚未结束；改为先证明该玩家任务仍在，再等待落地。
  跑鞋 fixture 仅改场景变量，没有执行 Brock 战后清除助手 hide flag
  的前置条件，旧 inactive fallback 掩盖了助手从未生成；补齐
  FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY 的清除。尼比引导+跑鞋
  完整场景 fixture 同步补齐；转向、60 帧气泡、两格接近、授予、
  信件及离场检查均保留。定向 guard 1 passed（0.60s）、running_shoes
  2 passed（0.68s）、pewter guide/aide 1 passed（0.70s），对应
  assets/recreation-live-{guard,aide,pewter}-fixed.log。
* 本轮不是完整原生对象/脚本任务系统：固定 16 槽分配、重复
  applymovement 的 native task slot 复用/拒绝、applymovementat/
  waitmovementat 显式外地图、删除后槽复用的逐帧 CPU 对照仍待完成。
  faceplayer 原版使用选中 active 对象并取玩家朝向反方向，目前
  移植仍按双方坐标判方向，单独待修；不混同 operand localId 查找。
  原生对象与模板存档、Quest Log 接入、Continue-warp、Tower 挑战
  保存仍是完整复刻待办。未修改原用户存档、提交或部署。
  最终检查结果在进程实际结束后补记。
* owner-less LastTalked 新测试首轮 2 passed / 1 failed（1.04s），
  assets/recreation-live-waitmovement-final.log；失败原因是测试把
  shared label 当成 corpus 入口，step_script 早退而未执行 stub，
  不是编号转换失败。改用既有 synthetic dispatcher 的有效入口，
  增加 ScriptFlow::Continue 断言证明命令实际运行。最终 waitmovement
  3 passed / 0 failed（0.88s），assets/recreation-live-waitmovement-
  complete.log。此前版本完整 app：2193 passed / 0 failed / 11 ignored
  （191.18s），assets/recreation-live-movement-full-app-complete.log。
* 最终生产代码 Web WASM check exit0（2.80s），
  assets/recreation-live-movement-web-complete.log；Linux audio/debug-server
  check exit0（13.38s），assets/recreation-live-movement-linux-complete.log。
  src/script_movement.c:70-103 明确拒绝同 objEventId 未完成脚本的新
  请求，完成后复用其槽，空槽不足也失败；当前移植仍直接 push，
  下一步修正需保留 sMovingNpcId 即使该请求失败的本轮行为。
* 最终完整 app/audio-mixer 实际 exit0：2194 passed / 0 failed /
  11 ignored（187.24s），assets/recreation-live-movement-full-app-final.log。
  git diff --check 通过，全部测试/构建 handle 已实际终止。
  这些检查证明本轮脚本对象查找和等待回归，不证明完整原生对象
  系统或全游戏复刻已完成；完整复刻目标保持进行中。

### 2026-10-09：重复脚本移动请求与选中对象朝向动作

* 对照本地原版 `src/script_movement.c:70-103`：同 objEventId 的
  unfinished script 使新请求失败，原指针及进度不重置。给运行中
  MovementTask 区分 scripted sequence 与单个 engine-held action；
  compiled applymovement 的 NPC/player/camera 和人工场景 start_movement
  统一 queue_script_movement。同一事件的未完成脚本不被替换，也
  不创建并行序列；不同事件独立。Player 与 Camera 虽然内部都
  target=None，但 camera 位区分身份。未 SpawnCameraObject 的请求
  失败；保持本轮前已修正的失败请求仍写入完整 sMovingNpcId 语义。
* `ScrCmd_faceplayer`（src/scrcmd.c:1143-1151）选择的是
  gSelectedObjectEvent 的 active 槽，不是 localId/current-map 再查找。
  `ObjectEventFaceOppositeDirection`（event_object_movement.c:5193-5196）
  通过 ObjectEventSetHeldMovement 发出玩家朝向反方向的 face action。
  移植改为 selected owner active 检查 + 单个 held Face action，
  动作到对象更新时执行，删除坐标向量推算。已有 held task 或
  single walking_to 时请求失败；不覆盖动作，不移动对象位置。
  这不同于 movement 指令自身的 FacePlayer，未混改其独立语义。
* 生命周期检查发现 `ScrCmd_release/releaseall`（scrcmd.c:1230-1255）
  调用 ScriptMovement_UnfreezeObjectEvents，原版销毁序列驱动任务，
  不强制取消未完成 held action。新增 release_script_movements：
  丢弃未发出首动作的请求，已开始的序列只保留当前动作，释放其
  script ownership/人工 waited 标记。新脚本可重新注册，但其首次
  发出动作前必须等同对象已有 engine-held action 或 single walk
  结束。原版依据 script_movement.c:202-226 以及
  event_object_movement.c:5033-5063；本轮不再让 release 后旧序列
  的后续动作继续执行，或让两个序列同时改变同一个对象坐标。
* 新增实际 dispatcher 回归：NPC 的 Delay48 执行中再请求右转，
  原序列、timer 保持，257 的失败请求仍完整记录；人工脚本别名
  请求也失败；player/camera 分别拒绝自身重复、彼此独立，未
  spawn camera 失败，结束后 NPC 新请求实际转右。该定向
  exit0：1 passed（0.25s），assets/recreation-movement-ownership-
  target-final.log。初次编译因测试误用不存在的 NpcMovement::FaceRight
  失败，修为既有 Fixed（faceplayer-target 时已使用该最终 fixture）。
* faceplayer 定向把选中 active 对象设为 Route1 来源而当前地图为
  Pallet，并让坐标所指方向与玩家朝向反向不一致：验证选中对象、
  延后执行的 Face、已有 held 请求不覆盖、inactive 无动作、正在
  single walk 无动作。exit0：1 passed（0.24s），
  assets/recreation-faceplayer-target.log。
* release/releaseall 定向分别运行实际命令：玩家已开始两步向下，
  NPC 首动作尚未发出；释放后 NPC 请求被丢弃，玩家只落第一步。
  新注册的向右序列先等待已发出的动作，再执行；最终位置只向下
  一格、向右一格，旧第二步永未执行。exit0：1 passed（0.65s），
  assets/recreation-movement-release-target.log。
* 此为原生脚本任务行为的一阶段接入，仍不能宣称完整 task/ObjectEvent
  系统完成：16 个 movement slot 的已完成槽持续占用/first free/
  exhausted 失败与 step_end 后 frozen flag 尚未完整映射；对象
  slot 固定分配、sprite held/single 完整 flags、已完成 held action
  与 faceplayer/release 清理的边界、原生 callback 调度逐帧 CPU 对照
  仍须补齐。正常 NPC AI 与脚本 held 动作的完整调度也待继续核对。
  不以这些逻辑测试替代完整复刻验收。原生对象存档、64模板、
  Continue-warp、Quest Log 与 Tower 挑战保存继续推进。
  最终全量与平台检查结果随后补记。未改原用户存档、提交或部署。
* 初轮完整 app/audio-mixer exit101：2194 passed / 2 failed /
  11 ignored（205.54s），assets/recreation-movement-ownership-full-app.log。
  两个失败为 flag_and_var_driven_npcs_change_their_lines 和
  silph_staff_change_lines_after_the_rockets_leave。各自单测重现
  第二次交互没有对话，assets/recreation-movement-{lines,staff}-
  diagnostic.log。对应 BikeShop Youngster / Silph Worker 原版脚本
  是 lock; faceplayer; msgbox; release; end；fixture 直接清空 dialogue
  紧接着按 A，前一次 face held action 仍未更新、release 也尚未
  执行，那个 A 因移动 held 而不能开始第二次交互。旧同步改 facing
  的实现掩盖了这个非真实交互时序。改用 close_box 实际按键完成
  对话、等 release/end，并断言脚本与 held task 均已释放，再改变
  变量/标记并重新交互；原 before/after 台词分支断言全部保留。
  修正后分别 exit0：1 passed（0.56s/0.45s），
  assets/recreation-movement-lines-fixed.log、
  assets/recreation-movement-staff-fixed.log。
* 加入 release 生命周期后的最终生产代码 Web WASM check exit0
  （16.19s），assets/recreation-movement-ownership-web-final.log；
  Linux audio/debug-server check exit0（12.11s），
  assets/recreation-movement-ownership-linux-final.log。
  随后只有上述 fixture 时序更新，运行时代码未再修改。
* release/held 等待代码完成但对话 fixture 尚未改的全量轮 exit101：
  2194 passed / 3 failed / 11 ignored（207.80s），
  assets/recreation-movement-ownership-full-app-final.log。对话 fixture
  修正后的全量轮 exit101：2196 passed / 1 failed / 11 ignored
  （188.53s），assets/recreation-movement-ownership-full-app-complete.log。
  剩余失败是新增 ownership 测试用 Pallet 随机行走的男孩，64 帧
  之后他自己的 single walk 仍可能在执行，新注册的 face 必须
  等它结束，不能在固定 10 帧后假定已转向。ownership fixture
  将其设为 Fixed 并清除独立 walking_to，隔离原序列的拒绝/重用；
  定向 exit0：1 passed（0.25s），
  assets/recreation-movement-ownership-target-complete.log。
* 不仅延长等待或省略上述行为验证：新增独立实际 applymovement
  回归显式设置向右 single walk 的 16px 目标，验证 8 帧行走8px
  而已注册脚本尚未 started，16 帧落地仍保持脚本未开始，下一帧
  才执行向上朝向动作。exit0：1 passed（0.24s），
  assets/recreation-movement-single-walk-target.log。
  后续只改测试 fixture/新增测试，最终生产代码平台 check 仍为
  本节已记录的最终版本。最终全量进程结果另记。
* 后续固定对象槽接入的源码入口已核实：
  event_object_movement.c:1489-1514 的 GetAvailableObjectEventId 选
  第一个 inactive 槽，同时扫描后续全部 active 槽排除相同
  localId/mapNum/mapGroup；不是找同身份旧模板所在索引。
  :1312-1388 的 InitObjectEventStateFromTemplate 清整个槽，填
  initial/current/previousCoords（template+MAP_OFFSET）、双方 elevation、
  movement/trainer/range/previousMovementDirection，再解析动态 gfx。
  后续固定16槽实现须保留该分配规则及 NPC/player/camera 共享槽，
  不能仅增加一个 active 数量上限来代替原生对象生命周期。
* 最终完整 app/audio-mixer 实际 exit0：2198 passed / 0 failed /
  11 ignored（186.74s），assets/recreation-movement-ownership-full-app-
  verified.log。最终 git diff --check 通过，所有测试/构建 handle
  均已实际结束。无部署、提交或原用户存档修改；本轮仅证明上述
  移动请求、朝向与释放生命周期回归，完整复刻目标继续保持进行中。

### 2026-10-09：玩家、NPC、相机共享固定对象槽

* 原版 InitObjectEventsLocal（overworld.c:2134-2148）先 ResetObjectEvents、
  InitPlayerAvatar，再 TrySpawnObjectEvents。GetAvailableObjectEventId
  （event_object_movement.c:1489-1514）使用固定16槽、首个 inactive 槽，
  全表排除同 localId/map 身份；TrySpawnObjectEvents（:1792-1815）按
  template+7 与保存视野坐标判断范围。接入 object_slots[16]，玩家
  初次加载占0，NPC 和 SpawnCameraObject 共享其余槽。正常加载只
  分配视野内未隐藏对象；满池失败不生成对象，也不抽 fresh dock RNG。
  inactive header/template 继续作为句柄，不能计入活动槽。
* addobject、普通相机更新和连接地图生成统一 spawn_runtime_npc，
  拒绝活动身份重复，使用首个空槽。旧 inactive 实例仍被自己的旧
  槽引用时，若新实例分配的是另一个空槽，则另建实例，避免让旧
  物理槽跟着同身份模板迁移。其他对象槽不会因删除而压缩/改变。
  相机生成/删除也分配/释放同一池，满池不产生无槽相机。
* ScriptMovement 捕获 physical slot + generation + pool epoch。
  同槽 unfinished script 在新对象复用该槽后仍拒绝新请求，等待
  也按槽关联；新 spawn 清除了旧 held action，任务跳过已发出的
  动作，按已推进的原生脚本指针执行下一动作到新对象。正常
  ResumeMap 的 ResetTasks 对应清移动队列并换 epoch；连接地图
  保留池及 epoch，继续原任务。faceplayer 单个 held action 绑定
  槽后在 spawn 重建时取消，不把旧动作直接写入新实例。
* FieldObjectSnapshot 增加 serde(default) 的可选 object_slot：
  新逻辑存档记录活动 NPC 槽号，Continue 恢复有效槽与空洞；旧
  逻辑存档无该字段时按已有对象顺序分配。仍是逻辑桥，不是原生
  16×36-byte 存档：inactive 完整记录、player/camera 完整数据、
  bitfields/elevation/gfx ID/previousCoords 等仍待原生块接入。
* 新定向覆盖17个候选仅15个NPC活动、player占0、满池相机失败、
  相机复用槽1、NPC复用槽6/槽1、重复身份拒绝；另外验证先删除1/3
  后 add3 分配槽1而旧slot3保持inactive，别的slot不移动，snapshot
  槽号/空洞恢复；不同对象复用旧移动槽时，旧 unfinished script
  保持关联，旧 held walk 不落到新实例，下一 FaceRight 实际执行。
  分别 allocator 2 passed（0.17s）、movement 1 passed（0.17s），
  assets/recreation-physical-slots-{allocator,movement}-final.log。
  新视野回归验证远处超梦只有模板，靠近后有活动槽；object_ 合计
  15 passed（0.55s），assets/recreation-physical-slots-object-complete.log。
* 初次定向 object_：10 passed / 2 failed，旧超梦测试站(34,3)却假定
  (7,12)已生成；相关旗标/移除检查改到(7,13)，保留远处不生成的新
  回归。新增容量测试初次编译因为 Npc 尚无 Clone 失败，增加仅 test
  的 cfg_attr derive(Clone) 供人工候选 fixture；生产无Clone要求。
* 初轮完整 app exit101：2191 passed / 11 failed / 11 ignored
  （188.78s），assets/recreation-physical-slots-full-app.log。
  连接地图漏掉未生成当前地图模板是生产问题：新增
  keep_inactive_template_handle 保留 lookup/addobject 所需模板，
  但不占物理槽。其余 fixture 改为检查实际视野内生成对象：化石
  (13,8)、超梦(7,13)、海双子两石(27,13)、Miriam(30,10)；挖洞人
  Continue 在西侧不生成东侧对象，靠近后验证(23,2)及金块完整剧情。
  正常NPC步行动画选择 active 实例；障碍动画取 Vec 索引，修复
  on_field 过滤后的 position 误当原始索引的问题。Route2保持全部
  5个模板，加载两棵同标签近树，从上方面向第二棵执行真实CUT，
  再逐处相机更新检查其他4树未误砍，临时旗标断言仍保留。
  金黄市使用真实入城而非 debug teleport 的保留集合，按原版
  civilian flag 计数，避免把视野外 MAN 与附近 BOY/PIDGEOT混为一谈。
  连接回归的普通重入检查也在原模板附近，Flash/invisible/运行相位
  与跨地图身份的所有原断言继续运行。最终上述失败定向均exit0，
  对应 assets/recreation-physical-slots-*-fixed/complete.log。
* golden_sight 原记录整图对象，新增视野生成使帧1 NPC列表不同。
  保留旧基线到 assets/recreation-physical-slots-golden-*-before.jsonl，
  运行既有 regenerate_golden_traces，并逐记录比较：smoke 79/79
  完全不变；sight 138/138记录，137条仅st.npcs变化，其他字段完全
  一致。仅更新 sight.jsonl；golden定向 exit0（1.31s），
  assets/recreation-physical-slots-golden-final.log。此为移植行为
  基线，不以生成后的基线宣称已经通过零差异原生CPU对照。
* 数据层完整 exit0：401 passed（3.17s），
  assets/recreation-physical-slots-data.log。最终生产版本的全量与
  Web/Linux检查在实际结束后补记。16-slot ScriptMovement 已完成
  槽持续占用/冻结、inactive无sprite时held任务的原生停留规则、
  field effect/emote所存objectEventId绑定、clone模板身份以及完整
  0x240原生保存块还须继续；不以本轮共享槽池代替这些验收。
  完整复刻目标仍进行中；未修改原用户存档、提交或部署。
* 最终完整 app/audio-mixer 实际 exit0：2202 passed / 0 failed /
  11 ignored（185.60s），assets/recreation-physical-slots-full-app-final.log。
  最终生产代码 Web WASM check exit0（3.84s），
  assets/recreation-physical-slots-web-final.log；Linux audio/debug-server
  check exit0（14.91s），assets/recreation-physical-slots-linux-final.log。
  最终 git diff --check 通过，全部测试/构建 handle 已实际结束。
  除本节已列的 effect/emote 外，gSelectedObjectEvent 对槽复用后的
  新实例选择也需继续核对：当前 ScriptRun owner 仍是模板/Vec句柄，
  不能把新共享槽池宣称为所有 selected-event 命令已完整原生绑定。
  本轮共享分配、生成视野、移动关联及逻辑槽存档取得进展，完整
  复刻尚未通过全范围验收，目标保持进行中。

### 2026-10-09：图标特效按本地身份查找与上弹动画

* 核对零售版对应源码 trainer_see.c 的 SetIconSpriteData /
  SpriteCB_TrainerIcons：图标保存 localId、mapNum、mapGroup，每帧
  TryGetObjectEventIdByLocalIdAndMap，而非保存固定对象槽或 Vec 句柄。
  纠正上一节把 emote 一概列为 objectEventId 绑定的待办描述；
  gSelectedObjectEvent 与移动任务的槽引用仍是独立未完成项。
* start_icon_effect 修正 LOCALID_PLAYER=255（原实现错用0并把255
  转成Vec254），参数按u8截断，玩家忽略地图参数，NPC使用本地ID
  加地图身份。移动指令和训练家视线统一捕获同一身份，气泡每帧
  重新解析 active 对象；同身份重建可跟随新实例，身份消失即结束，
  槽复用为其他身份不继承图标，invisible 与 inactive 区分处理。
* 补 SpriteCB_TrainerIcons 的纵向积分：初速度-5，位移回0前每帧
  加速1，11次回调后归0；绘制叠加对象跳跃偏移。保留现有4/4/52
  图像动画与60帧寿命。新增原版递推对照及跨运行句柄身份回归。
* 数据层402 passed（3.08s），assets/recreation-icon-data.log；
  既有60帧动画定向1 passed（0.17s），recreation-icon-target.log。
  Web check exit0（7.50s），recreation-icon-web.log；Linux
  audio/debug-server check exit0（19.94s），recreation-icon-linux.log。
* 草丛特效当前仍按RustleOwner中的Vec句柄跟随，须继续改为
  localId/map；相机图标、多气泡并发、原生CPU逐像素对照，以及
  selected-event、完整0x240保存块等未完成，不把本轮单气泡修正
  宣称为全部对象特效或完整游戏复刻完成。未提交、部署或改原存档。
* 最终完整 app/audio-mixer 实际 exit0：2203 passed / 0 failed /
  11 ignored（184.98s），assets/recreation-icon-full-app.log。新增
  icon_effect_resolves_local_identity_instead_of_vector_or_slot 包含
  重建、更换身份、缺失后不复活、地图不符、隐藏玩家及255截断验证，
  已随全量通过。git diff --check通过；本轮所有构建与测试均已结束。

### 2026-10-09：草丛特效按原版身份跟随活动对象

* 核对 field_effect_helpers.c:292-332 的 UpdateTallGrassFieldEffect
  与351-366的 FindTallGrassFieldEffectSpriteId：data[3..4]保存
  本地ID、来源地图，每帧查找活动对象，重复出生特效亦按该身份
  加格坐标判断；对象不可见不等于对象不存在。
* GrassRustle新增固定identity，owner仅缓存当帧解析到的运行句柄；
  两个回调阶段均按身份重新解析。与气泡共用 field_effect_identity /
  field_effect_owner，不让Vec或物理槽复用改变特效身份。玩家隐藏
  不再立即删除草丛特效；停留、动画结束和离开格的原有逻辑保留。
  连接时既有坐标平移仍保持来源identity不变。
* 新增3个回归：同身份换运行句柄并隐藏，出生去重及地图身份
  不符停止、停止后不复活；真实池分配的不同身份占回原物理槽
  不继承草丛；隐藏玩家停留60帧保留、离开后已播完的动画结束。
  定向rustle筛选16 passed / 0 failed（0.43s），
  assets/recreation-rustle-target.log；隐藏玩家用例随完整app运行。
* Web check exit0（4.77s），assets/recreation-rustle-web.log；
  Linux audio/debug-server check已exit0，recreation-rustle-linux.log。
  全量app结果待实际结束后补记。数据源码无本轮修改。
* 这次按原生查找身份改进，不代替原生CPU逐像素验收或完整
  36字节对象状态：previousCoords当前仍由每帧格迁移追踪，完整
  raw对象快照、selected-event与相机/多图标特效仍待继续。
  完整复刻目标进行中，未提交、部署或修改用户原存档。
* 最终完整app/audio-mixer实际exit0：2206 passed / 0 failed /
  11 ignored（186.36s），assets/recreation-rustle-full-app.log。
  隐藏玩家与两个新增身份用例均实际通过，原有气泡身份回归也
  同时通过。Linux检查耗时18.03s。git diff --check通过；本轮
  所有测试和构建handle已实际结束。后续检查原生选中槽引用：
  scrcmd.c的faceplayer、lock、release，以及battle_setup / field
  specials中的gSelectedObjectEvent，不以ScriptRun owner替代。

### 2026-10-09：选中事件保存固定槽，转向与清除动作特殊命令

* 源码 scrcmd.c:1143-1151、event_object_lock.c:105-113均直接读
  gSelectedObjectEvent，和前两轮气泡/草丛的localId/map查找不同。
  增加selected_object_slot全局，初始0，按A交互/对象脚本入口与
  训练家视线捕获物理槽；普通无owner脚本不重设该全局。A交互
  开始及ResetContextNpcTextColor归0，对应field_specials.c:1544。
* faceplayer解析当前槽的active持有者，不再解析ScriptRun.owner；
  同槽新NPC取得命令，原身份换槽不迁移选择，inactive槽不执行。
  保留忙碌动作拒绝转向和事件更新时执行held action的时序。
* Script_FacePlayer改用交互保存VAR_FACING的反向，而不是对象/玩家
  坐标向量；Script_ClearHeldMovement接入清除当前动作，移动请求
  已发指令的cursor前进、下一指令在下一任务tick继续，其他对象
  任务不变。特殊命令与faceplayer均读取同一全局选中槽。
* 新增2个定向选中槽回归，selected_event筛选2 passed（0.24s），
  assets/recreation-selected-target.log；覆盖真实池复用、更换身份、
  同身份另一槽、owner为空仍保持选择、保存方向、清除已发Delay
  继续Face、重置玩家槽。原faceplayer用例显式设置原生selected槽。
* Web check exit0（4.15s），assets/recreation-selected-web.log；
  Linux audio/debug-server check exit0（16.04s），
  recreation-selected-linux.log。完整app实际结束后补记。
* 核对event_object_lock.c后仍确认冻结差距：lock应冻结其他对象，
  等待玩家和选中对象singleMovementActive结束后才恢复脚本；
  lockall立即冻结非玩家再等玩家。当前script_lock_owner及AI门仍
  不能代替每对象原生frozen标志，release/releaseall的完成held标志
  清理还缺完整native状态。这些未在本节宣称完成，须继续推进。
  相机方向、精确heldMovementFinished状态、训练家全部配置入口、
  全0x240保存与CPU对照亦未完整验收。未提交部署，目标继续。
* 初次完整app实际2207 passed / 1 failed / 11 ignored（187.04s），
  recreation-selected-full-app.log。失败是商店测试：原None owner
  未建立店员选择，补为实际active店员后仍失败，证明也有生产问题。
  faceplayer已保持的Face/StepEnd动作被对话UI的早返回截住，动作
  留在队列并吞掉A键，问候打印未加速而未在预期帧进入商店。
  新tick_selected_faces在帧入口持续更新这些槽绑定单独转向动作，
  对话不再阻止其完成。其余长移动队列流程不在此 helper中推进。
  保留购入、扣款、物品入袋、结束菜单、店员道别全部断言；修后
  商店定向1 passed（0.25s），recreation-selected-mart-fixed.log。
  另对象脚本启动拒绝忙碌context前不改变selected槽。最终生产
  全量与Web/Linux检查重新运行，实际完成后补记，未重写golden。
* 最终完整app/audio-mixer实际exit0：2208 passed / 0 failed /
  11 ignored（186.30s），assets/recreation-selected-full-app-final.log。
  最终Web check exit0（3.32s），recreation-selected-web-final.log；
  最终Linux audio/debug-server check exit0（14.18s），
  recreation-selected-linux-final.log。商店完整流程、既有faceplayer
  与新增2项选中槽用例均随最终全量通过；git diff --check通过。
  本轮所有测试/构建handle实际结束。继续完整复刻，下一轮推进
  lock的逐对象冻结与等待及release原生动作标志处理。

### 2026-10-09：逐对象冻结、lock回调停步等待与字段输入门禁

* 核对event_object_lock.c的FreezeObjects_WaitForPlayerAndSelected /
  Task_WaitPlayerAndTargetNPCStopMoving，以及event_object_movement.c
  :8771-8822：FreezeObjectEvent拒绝已有held动作，普通single动作
  冻结在当前像素；lock冻结其他对象，等待选中single动作和玩家
  tile transition停下；lockall冻结所有非玩家，等待玩家。静止时
  仍SetupNativeScript并yield，不允许后续命令在lock同帧全部执行。
* Npc新增frozen_frame，作为当前对象frozen状态及暂停图像；冻结
  发生在走路更新之前，既暂停像素也暂停AI/dock/图像。新对象从
  模板建立时为None，避免全局锁把后续生成对象也误冻结。
  ScriptWait::Freeze分别锁存player_stopped/selected_stopped；
  选中对象按固定槽查询，script_lock_owner只作任务记录，实际冻结
  不再用这个Vec句柄全局门。release/releaseall均解除活动对象的
  frozen状态和字段锁；未完成单步保留并能继续。
* ObjectEventSetHeldMovement对应的begin解除该对象冻结；脚本
  StepEnd完成后重新冻结。tick_npcs对当前held动作优先、跳过普通
  AI，与UpdateObjectEventCurrentMovement的分支优先级对应。
  这不是完整heldMovementActive/Finished与持续ScriptMovement池。
* 新增3个回归：其他对象停在半步，选中对象走完后才恢复脚本，
  与owner不同仍按全局选中槽，release继续被暂停的步；新对象不
  继承freezeall、脚本动作解除冻结且结束后冻结；实际玩家跨格未
  中断、后续setvar等到玩家停下才执行。冻结定向5 passed（4.47s）
  recreation-freeze-target.log；玩家定向1 passed（0.24s），
  recreation-freeze-player.log。
* 初次完整app实际2155 passed / 56 failed / 11 ignored（186.39s），
  recreation-freeze-full-app.log。大量旧流程fixture在按键帧立刻
  要求lock后的对话/结果。测试press/step流程helper等待新native
  freeze回调，14个直接启动工作流同样先等回调；原剧情断言保留。
  原始update逐帧用例不走这些helper，新3个冻结回归仍验证yield。
* 逐帧窗口回归以按键帧为锚，保持原ROM测得第4帧落框，第5帧
  首字及随后4帧字间隔；debug_proto亦从交互帧而非延后一帧建立
  的Dialogue对象开始计时，保留换行停顿断言。box筛选10 passed
  （0.46s），recreation-freeze-box-fixed.log；打字1 passed（0.74s），
  recreation-freeze-printer-fixed.log；没有重写golden。
* 逐步全game筛选：874 passed / 15 failed / 5 ignored（43.29s），
  recreation-freeze-game-adjusted.log；其后888 passed / 1 failed /
  5 ignored（43.40s），recreation-freeze-game-final.log。博物馆柜台
  在lock回调后验证原4帧转向；黛西长美容完成释放后已走动，测试
  改为接近她的当前格再验证冷却和亲密度台词。白屏醒来脚本也
  等待lock后验证护士第一句。结果、奖励与持续剧情断言未删。
* 富士失败另外揭示生产问题：lock等待的无对话帧仍能触发未败
  Rocket视线战斗，截住送回家脚本。核对overworld.c DoCB1_Overworld
  的字段锁门禁，check_sight_trainer在field_controls_locked时拒绝
  新视线战斗，已保持的移动仍更新；富士测试补正确活动对象选择，
  实际warp定向1 passed（0.26s），recreation-freeze-fuji-fixed.log。
* 最终app全量与Web/Linux构建已重新运行，实际结束后补记。
  完整held完成标志、播放器StopPlayerAvatar细节、原生sprite备份
  位/affine状态、相机freeze、原生0x240保存和CPU逐像素仍须继续。
  当前逻辑冻结不是完整native ObjectEvent字节状态的验收。
  目标继续进行中，未提交、部署或修改原用户存档。
* 最终完整app/audio-mixer实际exit0：2211 passed / 0 failed /
  11 ignored（185.76s），assets/recreation-freeze-full-app-final.log。
  最终Web check exit0（18.47s），recreation-freeze-web-final.log；
  最终Linux audio/debug-server check exit0（5.99s），
  recreation-freeze-linux-final.log。3个冻结用例及全部原剧情回归、
  debug_proto::golden_traces_hold均实际通过；未更新golden。最终
  git diff --check通过，所有测试/构建handle已实际结束。
  仍须推进原生heldMovementActive/heldMovementFinished保存和释放
  分支，而非以当前任务Vec消失等同于完成held标志的精确清理。

### 2026-10-09：保持动作的Running/Finished状态独立于执行队列

* 核对event_object_movement.c:5024-5100：heldMovementFinished置起
  后heldMovementActive仍保留，ObjectEventSetHeldMovement继续拒绝
  替换；FreezeObjectEvent也拒绝这种已完成但仍active的动作。
  ObjectEventExecHeldMovementAction只置Finished、不清Active。
  scrcmd.c:1232-1254的release仅对选中对象+玩家ClearIfFinished，
  releaseall只对玩家ClearIfFinished；未完成动作不会因此取消。
* 新增每物理槽object_held(None/Running/Finished)，与movement Vec
  解耦。绑定动作开始记Running；单独engine-held动作结束记Finished，
  不因任务从Vec消失而放开AI或新转向。分配/重建槽及地图重置
  清旧标志，连接仍随原槽保留。freeze与faceplayer查询该状态。
* ScriptMovement_TakeStep在下一次发动作前会清Finished；当前
  脚本任务入口也清完成的engine-held状态后启动自己的下一动作。
  脚本StepEnd清其completed动作再freeze；release销毁驱动后，
  已发动作继续执行，完成状态仍在对象上，旧下一动作不再发出。
  setobjectxy及Script_ClearHeldMovement也清对象上的held状态。
  玩家正常字段输入对应TryInterruptObjectEventSpecialAnim的
  ClearIfFinished；字段锁定时不从该路径提前清掉玩家状态。
* 已接入原版脚本的对象不再在A入口直接写facing绕过held门禁，
  由lock后的faceplayer发动作。新发出的单独Face动作也在脚本
  执行后的精灵阶段完成，避免对话早返回造成额外延期。
  未接入脚本的旧手写入口仍保留其fallback转向，不称为所有对象
  动作均已经原生化。
* 新增3项回归：任务已消失但Finished仍阻止AI/第二次Face/Freeze，
  显式清理后可Face，复用槽不继承；release清selected+player，
  releaseall只清player，其他NPC保留；release不取消已发Walk，
  落地后保留Finished且旧脚本下一Face不执行，再次release可清。
  原选中槽回归增加显式清已完成Face后再发Special_FacePlayer。
  held定向16 passed / 0 failed（0.45s），
  assets/recreation-held-target.log；完整game/剧情892 passed /
  0 failed / 5 ignored（43.64s），recreation-held-game.log。
* 此为槽绑定执行器的逻辑held状态，不代替36字节原生ObjectEvent：
  raw movementActionId与flag备份、普通玩家/全部手写engine动作的
  完整状态、相机方向/冻结、ScriptMovement固定16槽持续占用及
  原生Task/Sprite严格逐帧先后仍待补；当前advance的瞬间指令链
  和下一动作时序也不是已通过CPU零差异验收的原生调度器。
  原生0x240保存块尚未接入，逻辑Continue仍按既有重建清动作。
  完整复刻目标进行中，未提交、部署或修改用户原存档。
* 完整app/audio-mixer及Web/Linux检查已启动，实际结束后补记。
* 最终完整app/audio-mixer实际exit0：2214 passed / 0 failed /
  11 ignored（186.96s），assets/recreation-held-full-app.log。
  Web check exit0（6.47s），recreation-held-web.log；Linux
  audio/debug-server check exit0（22.13s），recreation-held-linux.log。
  三个新增保持状态用例、原有剧情与debug_proto::golden_traces_hold
  全部实际通过；未重写golden，git diff --check通过。本轮所有
  测试/构建handle已实际结束，后续继续原生对象保存与动作调度。


### 2026-10-09：原生完整16槽ObjectEvents字节模型与菜单保存证据

* 继续完整复刻目标，补齐原生ObjectEvent的完整36字节布局；此前
  field_objects.rs仅保存活动NPC逻辑视图，不能替代完整对象数组。
  新增object_events.rs：16×0x24=0x240，SaveBlock1偏移0x6A0；
  28个原生标志、剩余高4位、全部字段、初始/当前/前一坐标、
  elevation/direction/range半字节对以及末尾填充保持原始字节。
  坐标保留MAP_OFFSET=7，不在字节层转为端口坐标。
* SaveObjectEvents/LoadObjectEvents原生源码复制全部16槽；数据API
  from_save_block/write_to_save_block覆盖0x6A0..0x8E0，保留相邻数据，
  过短输入不产生部分写入；不会筛除玩家、相机或未使用槽的旧值。
* 从现有pallet_outdoor、route1_slice检查点提取实时和保存数组，
  检查点与零售BPRE rev0 ROM摘要均固定验证。实时数组活动槽分别
  为0/1/2和0/1；保存数组均全零，明确不混淆实时与已保存状态。
  玩家实时标志含heldActive+heldFinished，作为上一轮独立held状态
  的原生观察证据，不推断所有头像/相机/动作调度已实现。
* 使用新的临时目录ROM副本，通过原生START菜单正常键输入完成
  Pallet保存；没有RAM写入、直接调用原生函数或修改用户ROM/存档。
  原生提示saved the game；实时数组、SaveBlock1保存数组、实际Flash
  section1中的576字节全相同。物理sector16/counter1、signature
  0x08012025、3968字节校验和58467均验证。隔离Flash输出仅为
  assets/recreation-object-events/pallet-save-verification/native-save.sav。
  该字段检查点菜单没有图鉴/队伍，玩家名AAAAAAA，不作为正常通关证据。
* 可复查工具：tools/mgba/object_events_probe.lua及
  tools/compare/verify_object_events_rom.py；--save仅对Pallet固定
  检查点执行原生菜单保存。二进制样本、摘要、复现与验收边界见
  docs/regression-object-events-rom/notes.md。验证脚本不刷新样本。
* 新增5项数据回归，最终firered-data全部407 passed / 0 failed /
  0 ignored；日志assets/recreation-object-events-data.log。Web wasm32
  check与Linux audio/debug-server check均实际exit0，日志分别为
  recreation-object-events-web.log与recreation-object-events-linux.log。
  git diff --check通过。新增模块首次编译因[u8;36]不实现Default失败，
  改为显式零数组Default后通过；所有本轮进程handle已实际结束。
* 这一步完成完整字节模型与原生保存Oracle，尚未接入Game的状态源或
  JSON存档。玩家/相机/未使用槽及完整动作字段同步、Continue原生
  恢复、模板数组运行时接入、精确任务调度仍待实现。完整复刻目标
  保持进行中，未提交、部署或宣称存档系统全部完成。


### 2026-10-09：冷启动Continue原生证据与不可见活动对象坐标修复

* 前一轮已完成完整对象字节模型与原生菜单保存，是实际进展。本轮
  继续读取原生Continue/ReturnToField/对象重建路径；完整复刻目标
  保持原范围，存档/剧情/精确任务调度仍未整体验收。
* 修复真实运行时错误：setobjectxy的NPC分支曾以!hidden判断对象
  是否存在，导致不可见但active的对象无法移动或清除已发动作。
  原生TryGetObjectEventIdByLocalIdAndMap只检查active/localId/map。
  现改为active；保持隐藏标志、initialCoords和模板坐标不变，仍
  清除当前held/single动作，后续移动脚本指令与waitmovement继续。
  原有测试曾把hidden当inactive，修正为分别检查不可见活动对象
  能移动、deactivate_object后的真正未使用对象不能移动。
  现有移动队列回归增加不可见NPC分支，确认当前RIGHT被取消、
  后续DOWN从新坐标继续，第二次setobjectxy不跳过未发出的动作。
* 新增object_events_continue_probe.lua；verify_object_events_rom.py
  --continue先生成独立原生菜单存档，再以同一临时ROM/Flash启动
  第二个mGBA进程。第二进程不加载savestate或注入RAM，仅按键
  进入CONTINUE，B跳过原生Quest Log。两进程都不修改用户ROM/存档。
  原生最终彩色字段截图为assets/recreation-object-events/
  continue-verification/returned-field.png，Flash在Continue前后不变。
* 跳过回顾后38帧捕获第一次完整保存数组精灵重建帧；实时对象
  pallet-reloaded.bin摘要aea848a423c8dfb138cfa429fdde50b8a68ffd3bf23596bb12f29ae21c7ad937。
  保存数组与原Flash576字节完全一致。按原生ResetObjectEventFldEffData
  清除held/single/特效位、置groundEffectsOnMove、actionId=255；
  单独Unfreeze清Frozen，暂停动画备份位不清。位置/身份/方向序号
  等持久字段不变，13个未使用槽全字节保持。新spriteId和玩家
  warpArrow属于精灵池重新分配，由实际原生快照提供；不声称
  数据模块独立实现了精灵分配。详见regression-object-events-rom/notes.md。
* object_events.rs增加上述字段级reset/reposition/unfreeze接口；
  首帧完整576字节与源代码变换一致。回顾中途的压缩对象重建数组
  不用于完整保存恢复比较；晚600帧玩家已重新发Face动作，故只
  在准确重建首帧检查清动作，避免把原生后续动作误判为未恢复。
* setobjectxy针对性3 tests passed；完整app/audio-mixer实际exit0，
  2214 passed / 0 failed / 11 ignored（185.08s），日志
  assets/recreation-object-events-xy-full-app.log。新增2项原生数据
  回归后firered-data全部409 passed / 0 failed / 0 ignored（3.15s），
  recreation-object-events-continue-data.log。Web wasm32和Linux
  audio/debug-server check实际exit0，分别continue-web.log、
  continue-linux.log。原生--continue验证实际exit0，continue-verifier.log；
  git diff --check通过。所有本轮进程handle已实际终止，未修改golden。
* 仍待：Game完整原生对象数组作为状态源、JSON保存/恢复接入，
  玩家/相机/未使用槽及全部动作字段同步，以及复刻端逐帧Continue
  对照。当前完成的是原生冷启动恢复Oracle、字段变换和真实脚本
  缺陷修复，不能当作整个原生对象存档集成完成。未提交或部署。


### 2026-10-09：玩家/相机进入JSON恢复路径，保存脚本动作的真实终点

* 上轮真实setobjectxy修复与冷启动Continue证据属于进展；本轮检查
  当前Game/SaveState后补齐已表示的非NPC对象状态，完整复刻目标
  不缩减为逻辑存档或本轮通过的测试。
* 新增auxiliary_objects可缺省JSON字段：player_invisible、相机
  物理slot、原map、initial/current、facing；FieldObjectSnapshot
  仍是NPC桥接，两者均不是原生16×36字节固定数组。
  Continue恢复相机占槽和持久字段，清动作；ReturnToFieldLocal
  会SetCameraToTrackPlayer，故保留相机事件但camera_locked=false。
  玩家隐藏位在重建后保持，旧JSON没有辅助字段仍使用旧默认。
* 玩家/相机脚本移动的currentCoords应为已发动作的终点，保存
  不再取中途像素位置。玩家top-level x/y与mapView均使用终点；
  只读取当前epoch/generation/owner有效的动作，忽略旧槽绑定。
  相机Face和Walk更新facing；连接平移相机home和current/动作
  端点，保留出生地图身份；普通warp清空旧相机再重新分配对象池。
* 新增2项完整JSON/运行时回归：NPC槽洞被相机复用，玩家与相机
  同时走到一半保存，恢复到动作终点，玩家隐藏/相机槽位保持，
  动作队列与held清除、镜头跟随玩家、旧JSON默认；Pallet→Route1
  连接保留generation/map/facing和home平移，再普通warp清相机。
* 独立原生受控Flash恢复工具verify_auxiliary_objects_continue_rom.py
  对原生菜单保存副本设置玩家隐藏与槽3相机并重算section1校验和。
  冷启动零售ROM，普通按键CONTINUE/B跳过回顾，原生保留玩家
  隐藏和相机slot/map/coords/direction；实际字段画面无玩家图像。
  受控Flash前后不变。不是正常剧情保存状态或调用SpawnCameraObject
  的证据；首次受控样本gfx误填19，常量校验纠正为原生Youngster18
  后重新采样，再运行固定样本验收实际exit0。样本/复现/限制见
  docs/regression-object-events-rom/notes.md。
* 实际完成：辅助状态2 tests passed（0.44s）；完整app/audio-mixer
  2216 passed / 0 failed / 11 ignored（189.14s），日志
  assets/recreation-auxiliary-full-app.log；firered-data409 passed /
  0 failed / 0 ignored（3.20s），auxiliary-data.log；Web wasm32与
  Linux audio/debug-server check exit0，auxiliary-web/linux.log；
  原生受控验收exit0，auxiliary-native-verifier.log。git diff --check
  通过，所有进程handle已实际结束，未重写golden、提交或部署。
* 当前仍只补齐表示过的逻辑状态，不是原生完整数组接入：raw所有
  字段/未使用槽/玩家和相机全部位/精灵ID/地面特效状态同步仍待补。
  相机完整Jump/Visible/AI/冻结行为、跨地图多个local127实例、
  原生continue-warp、QuestLog和精确任务顺序仍未整体验收。
  完整复刻继续进行，不把本轮范围当作完成条件。


### 2026-10-09：ScriptMovement固定16槽持续登记及休眠对象指针

* 上轮玩家/相机逻辑存档是实际进展。本轮读取原生script_movement.c，
  实现目前执行器缺少的固定登记表；完整复刻目标未缩减，原生完整
  ObjectEvents/QuestLog/全部剧情/精确任务调度仍未整体验收。
* 原生移动任务data[1]起的16个对象ID和data[0] finished bitmask
  独立于Sprite当前held动作。STEP_END只设置finished，不释放ID；
  相同物理对象slot在finished时重用原登记index，unfinished时拒绝，
  新对象使用第一个未登记槽。release/releaseall销毁整个任务，
  地图任务重建与Continue也重置登记。slot绑定不由localId字符串
  或执行队列是否为空代替。
* Game新增script_movement_slots[16]，MovementTask记录script_slot。
  完成动作队列后仍保留finished登记；重复请求按登记判断，旧finished
  登记复用时保持原顺序而非追加到最新请求末尾。waitmovement先
  解析当前活动身份到物理slot，再读取finished；未激活对象查询
  仍按原生TryGetObjectEventId失败视为结束。手写旧场景的未登记
  engine任务继续使用已有fallback，尚不宣称全部场景已统一原生驱动。
* 原生驱动仍访问未激活对象的保存ID，SetHeldMovement可以消耗
  指令并置heldActive，但被移除Sprite没有回调来结束动作。执行器
  现在保留这些请求和heldRunning；不向旧NPC像素写入或凭计时结束。
  槽重用时生成号变化会丢弃已发的held动作，脚本从下一条指令继续，
  unfinished登记不允许新请求抢占。release销毁登记时保留已发
  engine动作但清掉后续脚本；非活动动作不再阻止玩家输入/推石收尾。
* 新增2项行为回归：完成登记在Vec为空后仍存在、同对象复用原index、
  完成index0在活动index1之前执行、重复拒绝、release/warp清表；
  移除对象后首次驱动只消耗RIGHT且40帧不移动旧像素，inactive
  wait查询结束，解锁玩家可正常按Down起步，重建同槽后拒绝抢占，
  继续LEFT并完成。现有不同localId重用同物理槽的回归同样通过。
* 第一次移动filter为12通过/1失败，原因是旧测试直接把camera_object
  tuple设置Some而没有创建ObjectEvent物理槽；改为真正spawn_camera_object
  初始化，保持测试意图“玩家和相机各占不同槽”。后续新增filter
  验收15 passed / 0 failed（0.55s），日志
  assets/recreation-movement-registration-target.log。未放宽原生规则。
* 以上是源码对应的逻辑登记/指针实现，未宣称CPU逐帧零差异；
  active任务advance仍有同帧瞬间指令链，Task优先级/Sprite完整
  分帧顺序、inactive的rawFrozen/动画备份/全部SingleMovement位
  及动作ID仍待接入。当前raw36字节数组尚非Game状态源。
  完整app/audio-mixer及Web/Linux检查已启动，真实结束后补记。

* 首次完整app为2217 passed / 1 failed / 11 ignored（188.98s）。
  dotted_hole_sapphire_and_warehouse_door暴露真实生产问题：手写
  thief_drops_in仅把隐藏模板句柄active=true，未通过对象池创建
  ObjectEvent，因此物理slot必需的登记无法受理，盗贼停在(5,0)。
  原生脚本先setobjectxyperm(5,0)、addobject再applymovement；
  现改用record_template_write和add_object共享路径分配实际槽位，
  不再把活跃标志当作创建对象。专项剧情实际passed（0.60s），
  recreation-movement-registration-sapphire.log。没有弱化登记规则
  或把30帧滑落断言延长。新生产修复后的完整回归/平台检查已重跑。

* 修正后的完整app/audio-mixer实际exit0：2218 passed / 0 failed /
  11 ignored（190.15s），assets/recreation-movement-registration-full-app.log。
  包含新增登记/休眠指针用例、蓝宝石盗贼剧情与原有golden_traces_hold。
  Web wasm32 check exit0（3.30s），movement-registration-web.log；
  Linux audio/debug-server check exit0（13.94s），registration-linux.log。
  git diff --check通过，本轮所有测试/构建handle均实际结束。
  未提交、部署、改写golden或修改用户原ROM/存档。完整复刻继续，
  下一阶段仍须接入完整原生对象字段与严格Task/Sprite调度，不能
  把登记表、测试通过或单条剧情恢复当作整个游戏完成。


### 2026-10-09：原版248帧held时间线及移动脚本动作完成边界

* 上轮固定登记表/休眠指针与蓝宝石对象池修复属于实际进展。本轮
  读取原生Task/Sprite路径并新增原生逐帧Oracle；完整复刻目标仍
  保留全部剧情/活动和最终平台范围，不以单段动作对齐作为结束。
* 新增held_driver_timeline_probe.lua：受控Pallet检查点只设置
  VAR_MAP_SCENE_PALLET_TOWN_OAK=2，原版OnFrame脚本真实创建博士、
  登记priority50移动Task，Sprite执行原版13段normal走+4帧原地
  步。没有注入动作字节或补丁ROM。原生3..250帧共248条CSV，
  完整样本/复现/摘要/验收边界见regression-driver-timeline-rom。
  原生第18帧只标heldFinished，19开始第二动作；210最后walk结束，
  211..214原地步，215消费STEP_END并finished/Frozen，直到250
  完成登记仍保持。源代码与CPU记录均证明不应同帧推进下一指令。
* MovementTask的注册scripted路径现在完成动作后保留完成状态，
  下一帧清理已发held并推进指令；不再同帧串起零时长Face/flag链
  或在落地帧提前开始下一动作/标记脚本结束。未注册legacy动作
  暂保留原推进器，未声称所有任务已经原生逐帧统一。
* 完成状态独立于object_held保存；玩家控制器可能先清heldFinished，
  不能因此让三段delay16永久停在第一段。NPC保存快照同时补用
  有效脚本lerp的目标坐标，符合原生动作开始即写currentCoords。
* 新增逐帧原版对照用例：真实模板写入/addobject创建博士，已有
  移动标签执行，从首个已发动作归一后248帧的currentCoords、
  held状态、登记finished、Frozen均逐帧相同。没有比较Sprite
  屏幕坐标或整个绝对ScriptContext起始帧，禁止扩大零差异结论。
* 首次movement filter13通过/2失败：槽重用Face原断言要求首帧
  同时结束脚本，现改为检查首帧heldFinished/登记未完成、下一帧
  STEP_END；另一个暴露玩家提前清held标志导致指针不进，已增加
  独立action_finished状态。最终movement filter15通过（0.54s）。
* Game filter896通过/1失败/5ignored（43.84s），唯一博物馆动画
  原地步完成帧重画起步腿。in_place_left对action_finished返回None
  使用站立图，专项实际pass（0.30s），保留原[7,7,2,2]绘图断言。
  原版CSV复跑验证实际exit0；完整app及Web/Linux检查已启动，
  实际结束后補记。未改golden、用户ROM/存档、提交或部署。

* 最终完整app/audio-mixer实际exit0：2219 passed / 0 failed /
  11 ignored（195.29s），assets/recreation-driver-timeline-full-app.log。
  包含新的原版248帧逐帧用例、原有剧情与golden_traces_hold。
  Web wasm32 exit0（3.79s），driver-timeline-web.log；Linux
  audio/debug-server exit0（15.18s），driver-timeline-linux.log。
  git diff --check通过，所有本轮handle已实际结束。没有重写golden、
  提交、部署或修改用户原ROM/存档。完成的是这个NPC动作段的四类
  状态边界；ScriptContext绝对相位、玩家/legacy行为、原生完整
  对象保存块、全部剧情与活动及完整平台交付仍须继续，目标未完成。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。

* 首次完整app为2220 passed / 1 failed / 11 ignored（200.03s），
  camera-identity-full-app-initial.log。唯一新增NPC等待用例在
  Pallet原位置离边界较远，连接时已按视野规则卸载，不能作为
  活跃连接对象验证身份；修正测试设置到(13,1)，并明确检查
  连接后active和出生地图仍为Pallet。没有改变卸载规则或
  允许失活对象等待。修正后专项实际1 passed（0.17s），
  camera-identity-wait-target.log；最终完整回归已重跑。
  Web wasm32检查exit0（4.41s），camera-identity-web.log；
  Linux audio/debug-server检查exit0（15.56s），identity-linux.log。

* 下一步对象池审计发现两项实质缺口：原生GetAvailableObjectEventId
  (event_object_movement.c:1489-1514)只拒绝同localId+同地图的
  重复事件，不拒绝其他地图127，因此全局相机singleton需替换。
  原生RemoveObjectEventsOutsideView(:1819-1860)遍历全部活跃非玩家
  对象，127相机也适用current或initial任一坐标在视野才保留的
  规则；复刻当前连接卸载仅遍历NPC，相机不在循环中。后续应
  将多相机、视野卸载、每实例物理槽动作绑定、Continue快照一并
  对齐，不能把本轮查找/删除修复认定为相机对象全部完成。

* 最终完整app/audio-mixer实际exit0：2221 passed / 0 failed /
  11 ignored（205.80s），assets/recreation-camera-identity-full-app.log。
  包含两个新增跨地图用例、前轮原生248帧动作对照及原有剧情/
  golden_traces_hold。Web/Linux检查均exit0，如上；git diff
  --check通过，本轮所有测试/构建handle均实际结束。没有改写
  golden、提交、部署或修改用户原ROM/存档。完整复刻仍在进行，
  此结果只证明本轮对象身份修复及现有回归，不能证明多相机、
  原生全字段/保存调度、所有剧情/活动及最终平台范围完成。


### 2026-10-09：多地图相机对象、物理槽绑定与视野卸载

* 上轮实际完成地图身份查找/删除范围修复及回归，属于进展。
  本轮继续原生相机对象池缺口，完整复刻目标和全剧情/活动及
  最终平台范围不变。
* CameraEventState列表代替单一事件存储；ObjectSlotOwner和
  ScriptObject带实例索引，MovementTask绑定具体相机。实例独立
  保留出生地图/initial/current/像素/facing，并占共享16物理槽。
  script登记、重复拒绝、engine-held阻塞、selected face、held
  清除和setobjectxy均按实例；连接平移所有相机及任务端点。
  失活逻辑索引不会被重新激活而污染另一物理槽；原槽重用仍按
  generation/epoch消费已发动作，剩余脚本转给新对象。
* 保存camera+additional_cameras（serde缺省兼容），Continue保留
  全部活动相机及物理槽，清held/任务并跟随玩家；普通warp清空。
  current独立于Sprite插值，在walk开始即写目的地，因此即便
  update临时取走movement Vec，视野判定及保存仍用正确终点。
* 相机加入所有视野卸载路径：current或initial任一在视野就
  保留。相机Walk开始时，跟随实例也刷新模板对象及卸载旧事件。
  视野/再次Spawn的逻辑中心取当前跟随事件；追踪field_camera.c
  CameraUpdate及fieldmap.c CameraMove发现原生SB1.pos是独立镜头
  网格，切换跟随后残留offset/精确相位、相机驱动地图连接与保存
  网格仍须继续接入，不能把逻辑中心 helper 当作完整原生镜头。
* 原版受控Continue Oracle在原生Pallet菜单Flash副本槽3/4加入
  127相机（地图3.0/3.19），冷启动真实ROM普通Continue，无RAM/
  ROM补丁。物理槽、地图、坐标、方向、invisible均重建保留，
  saved数组与Flash未变。首次录样和再次固定样本复跑均exit0，
  multi-camera-native.log；校验和49606，样本摘要/说明/命令在
  regression-object-events-rom/notes.md。仅证明受控恢复，不是
  正常剧情生成样本或双移动CPU时间线。
* 新回归覆盖两个相机同时相反方向移动且不覆盖镜头、连接坐标、
  单相机操作不影响其他地图、双实例JSON恢复物理槽/清任务、旧
  字段兼容、warp清空、原槽重用、较早空槽新建不复活旧槽，以及
  current/initial边界、已发目的地与休眠驱动、pan自行视野刷新。
  首个相机filter9通过/1失败：旧pan用例直接push未绑定相机，
  改走生产登记路径并保留(6,4)断言；其后10通过。首次完整app
  2224通过/1失败/11ignored（197.21s），另一setobjectxy用例也
  直接push未绑定对象，现统一走queue_script_movement，保留
  两次坐标写入、动作终点、home和完成断言。后续相机filter
  10通过/1失败暴露测试原槽重用前已有较早NPC视野空槽；原生
  first-free规则应选较早槽，现把该重用用例早期NPC initial保留
  在视野，并另加较早空槽用例明确验证旧槽仍失活。未弱化原生
  槽分配/卸载/脚本规则。最终Game/app和平台结果实际结束后补记。
* 原生全字段、未用槽旧字节、完整相机动作/AI/Freeze/field
  effects/图形池与独立镜头网格、全剧情/活动和跨平台交付仍未
  完成。没有改golden、提交、部署或用户原ROM/存档。

* 最终Game filter实际exit0：904 passed / 0 failed / 5 ignored
  （44.78s），assets/recreation-multi-camera-game.log；最终camera
  filter12 passed / 0 failed（1.21s），multi-camera-target.log。
  firered-data实际exit0：409 passed（6.50s），multi-camera-data.log。
  新代码后的Web wasm32 exit0（4.89s），multi-camera-web.log；
  Linux audio/debug-server exit0（15.42s），multi-camera-linux.log。
  完整app已重跑，实际结束后补记；独立镜头网格和完整对象字段
  等上列缺口仍保持待实现，不扩大逻辑桥接与受控Oracle的结论。

* 最终完整app/audio-mixer实际exit0：2226 passed / 0 failed /
  11 ignored（192.21s），assets/recreation-multi-camera-full-app.log。
  包含原有剧情/原版248帧动作对照/golden_traces_hold及所有新增
  多相机/槽位/视野/Continue用例。原版固定样本复跑、数据层与
  Web/Linux检查均exit0，如上；git diff --check通过，所有本轮
  测试/构建handle实际结束。未改写golden、提交、部署或用户
  原ROM/存档。完成的是多相机逻辑对象及其物理槽桥接；独立
  镜头网格/offset/相位、原生全部字段与全剧情活动等未完成，
  完整复刻目标继续保持活动。


### 2026-10-09：原版镜头网格52帧CPU记录与独立步进模型

* 上轮多相机对象池/存档/视野修复及原生双相机Continue验证为
  实际进展。本轮从独立镜头网格缺口继续，完整复刻目标未缩小。
* 新camera_grid_probe.lua加载固定Pallet检查点，在临时ROM副本
  上向原生主精灵坐标输入受控流；原生helper2跟随玩家0/NPC1，
  普通NPC AI冻结，ROM未改。识别gFieldCamera=03005050及原生
  callback0805AB31。原版CameraUpdate实际执行52帧，记录53行
  Sprite位置、速度、signed余数、SB1网格及跟随重置。
* 实际CPU证明Y半格反向回到边界时原版写deltaX，网格从(6,8)
  经上下8像素变成(5,9)，不能猜测为源码笔误并改写成deltaY。
  跟随重置不跳网格；第42帧也不清(8,-8)非零余数。此前用当前
  跟随ObjectEvent.currentCoords推断SB1网格不成立，接入必须
  保留独立状态、基线与原版分支。样本摘要/边界/复现/范围说明
  见regression-camera-grid-rom/notes.md。
* 新verify_camera_grid_rom.py检查ROM/检查点摘要、每帧真实速度
  等于请求、独立边界期望，并全CSV固定样本对比；首次录样及
  后续严格复跑实际exit0，assets/recreation-camera-grid-native.log。
  样本SHA256 fdfd44aa22a87206a6e2fefbd0adc01bbbe551aff96f126f2d230bd16f907272。
* 新firered-data field_camera::CameraGrid保留独立i16网格、i32
  signed余数、i16精灵基线，sample返回速度/tile delta，follow
  不清网格/余数，连接可set_position不改采样基线。完整保留
  原版Y分支和C负余数；逐行CPU对照与短整型回绕2项专项通过。
* 这是受控RAM精灵流，非正常按键/剧情生成，不代表原版special
  调用或整个Task/Sprite相位一致。模型尚未接入FireRedGame；
  下一步必须正确放到隐形helper采样阶段，兼顾对象Sprite在helper
  之后的读取延迟，以及独立渲染偏移、玩家/相机跟随、地图连接、
  SB1镜头位置和保存视窗。没有改golden、用户ROM/存档、提交或
  部署。整套数据与Web/Linux编译检查实际结束后补记。

* 最终firered-data实际exit0：411 passed / 0 failed（3.18s），
  assets/recreation-camera-grid-data.log；包含新增原版53行状态
  对照与短整型回绕用例。Web wasm32 exit0（6.03s），grid-web.log；
  Linux audio/debug-server exit0（9.42s），grid-linux.log；固定
  原版CSV严格复跑exit0。git diff --check通过，本轮所有handle
  实际结束。没有改变Game运行时行为，所以没有把上轮app2226
  通过当成本轮新增镜头模型的运行时接入证明；该接入仍待做。
  完整复刻未完成，继续保持全部剧情/活动与最终平台目标。


### 2026-10-09：原版helper采样的真实精灵顺序及两组248帧对照

* 上轮52帧原版网格Oracle和CameraGrid模型为实际进展。本轮
  补接入前的Sprite相位证据，保留完整复刻范围，不缩成模型完成。
* camera_follow_order_probe.lua真实触发原版VAR4050=2 OnFrame
  博士脚本与移动Task，不注入新动作/脚本或创建对象。受控请求
  helper2跟随新博士精灵，原生对象槽3实际是精灵槽4（原先试验
  误假定3为空，原版检查直接拒绝；已改为扫描真实first-free）。
* late保留精灵4；early在第3帧后搬迁完整原生精灵到槽1，令旧
  占用对象失活并更新spriteId/helper目标，保留helper采样基线。
  这是受控RAM布局，不是正常剧情或原版分配/销毁special调用。
  两组各248帧博士像素/currentCoords/heldFinished均与前轮固定
  原生博士时间线完全相同，证明移动脚本/计数未被探针替换。
* 原版AnimateSprites按真实Sprite ID递增回调。helper2先于目标4，
  读前一帧；后于目标1，读本帧。第51帧转向时late仍速度(-1,0)
  /网格(3,8)，early已(0,-1)/(3,7)；210动作完成帧late尚X余数
  -15、211才读最后像素，而early210已完成采样。固定延迟一帧
  或直接整帧最终坐标均不对；16槽对象ID也不能当64槽精灵ID。
* 新verify_camera_follow_order_rom.py检ROM/检查点摘要，逐行比
  原博士Oracle/固定CSV，并独立检查转向、完成、末帧边界。
  首次录样与严格复跑均exit0，assets/recreation-camera-order-native.log。
  两份摘要及控制范围/复现见regression-camera-grid-rom/notes.md。
* CameraGrid新增sample_sprite_pass，按真实helper/target精灵ID
  选择对象Sprite回调前或后坐标，再走已验证网格算法。新增两组
  逐行CPU速度/余数/网格/tile delta对照；全data实际412 passed /
  0 failed（3.18s），camera-order-data.log。
* Game尚缺64槽Sprite身份、分配/销毁、helper与field effects
  生命周期，必须先补这些身份再接CameraGrid，不可用对象槽或
  渲染排序猜一个总固定延迟。本轮尚未改变Game运行时行为；
  完整原生对象/镜头网格/保存视窗/全剧情活动与最终平台仍未
  完成。未提交、部署、改golden或用户原ROM/存档。平台编译
  检查实际结束后补记。

* 最终Web wasm32实际exit0（2.91s），assets/recreation-camera-order-web.log；
  Linux audio/debug-server实际exit0（7.97s），camera-order-linux.log。
  两组固定原生CSV严格复跑和data412项均exit0；git diff --check
  通过，本轮所有handle实际结束。采样接口仍未接入Game，不能
  用编译/模型/原版Oracle代替运行时验证。完整复刻保持活动；
  接下来补真实精灵身份与生命周期，再应用这组已验证相位规则。


### 2026-10-09：运行时对象精灵身份与返回场地的分配顺序

* 前轮精灵顺序CPU Oracle与模型验证是实际进展。继续完整复刻，
  本轮补Game的64槽精灵身份，独立于16槽ObjectEvent；普通对象
  与隐形helper从前端first-free分配，玩家warp arrow从尾端分配。
  分配/删除/失活回收/重建覆盖玩家、NPC、多个相机对象与helper。
* 隐藏仍保留对象精灵；删除释放精灵但不清除helper所持目标ID，
  后续复用同一精灵槽会改变该ID对应对象。相机创建/移除切换
  helper目标；对象槽耗尽与精灵槽耗尽分别处理，失败不留下活跃
  相机事件。地图连接保留幸存者身份，普通换图重置资源表。
* Continue按物理对象槽重建精灵。新回归发现Tower返回脚本会
  再生成NPC，helper提前占槽会导致后续对象精灵次序偏移；已
  按overworld.c的ResumeMap/ReloadObjectsAndRunReturnToFieldMapScript/
  SetCameraToTrackPlayer拆分：OnResume后重建对象、OnReturn后
  创建helper。战斗返回同样重建对象，并恢复跟随玩家；早期劲敌
  返回分支也覆盖，直接whiteout分支沿用原流程。
* 新增3项运行时回归：隐藏/删除/目标ID复用与对象/精灵ID不同，
  Continue低槽相机与物理顺序，受控填满64槽后的失败/释放再分配。
  填满用例是合成资源保留，不是游戏会生成64个warp arrow。
  扩充真实战斗fade返回回归，检查返回恢复跟随玩家、保留相机
  事件且清掉合成battle-era资源。3项定向回归实际全部通过。
* 这里仍是资源身份/生命周期表，不是完整原生Sprite模拟：草丛、
  影子等效果、tile/palette资源和全部callback尚未统一接入64槽；
  CameraGrid及helper采样相位也尚未接入Game。不能用本轮分配
  表或模型测试宣称完整场地精灵/镜头行为完成。完整剧情、活动、
  全平台交付目标继续保持活动。未提交、部署或修改用户ROM/存档。

* 最终完整app实际exit0：2229 passed / 0 failed / 11 ignored
  （191.26s），assets/recreation-field-sprites-app.log；包含新增3项
  生命周期回归及扩充的真实战斗fade返回断言。data实际exit0：
  412 passed / 0 failed（5.87s），field-sprites-data.log。Web wasm32
  exit0（29.80s），field-sprites-web.log；Linux audio/debug-server
  exit0（22.23s），field-sprites-linux.log。所有handle已实际结束，
  git diff --check通过。这里的Game分配/返回验证不代表未接入的
  field effects、完整Sprite回调顺序和镜头网格已经验证完成。


### 2026-10-09：草丛与推石灰尘共用64槽场地精灵池

* 前轮运行时对象精灵身份/Continue与战斗返回回归是实际进展。
  本轮继续补场地效果，而非把分配表当作完整Sprite系统完成。
* TallGrass、GroundImpactDust按field_effect_helpers.c的原版
  CreateSpriteAtEnd从池尾分配，草丛持有独立spriteId；出生去重
  发生在分配之前。精灵池满时不创建效果，且与对象的前端分配
  真实争用同一64槽；效果结束释放槽后对象/效果均可再分配。
* 草丛因对象身份不存在、地块不再是草或flag+动画结束销毁时，
  都释放自己的精灵。clear路径也释放，不再只清逻辑Vec。
  原有身份/隐藏/动画/遮挡验证保留，并扩充地块改变和对象身份
  消失的资源释放断言。
* 灰尘由单Option改为Vec，多团有各自spriteId/24帧动画，不再
  新生成覆盖旧团。排序与绘制逐团处理。地图连接保留槽并平移
  灰尘/草丛坐标；warp、Continue与战斗返回重建清理旧效果。
* ResetSpriteData在OnResume前执行，之后重建对象、OnReturn、
  helper，再重建在草上站立对象的出生效果。修正普通换图原先
  在对象池重置前分配玩家草丛的问题，避免把新效果随后清掉。
* 新增3项Game回归：尾端分配/去重/多灰尘独立结束与槽复用，
  实际灰尘填满64槽后草丛与相机失败/释放再生，地图连接保持
  效果槽位与坐标、Continue/warp清理。定向3项实际全部通过。
  中间14项grass筛选测试全部通过；最终完整回归另记。
* 尚无独立跳跃shadow效果实现；surf等其他效果仍未接入本池，
  tile/palette资源及完整Sprite callback相位仍缺。绘制保持原有
  OAM排序近似，未声称解决原版跨帧stable tie次序。CameraGrid
  尚未接Game。这里是源代码驱动的运行时回归，未新增原版CPU
  生命周期Oracle。完整主支线/活动/最终平台目标继续保持活动，
  未提交、部署或修改用户原ROM/存档。

* 最终完整app实际exit0：2232 passed / 0 failed / 11 ignored
  （192.01s），assets/recreation-effect-pool-app.log；包含新增3项
  精灵池验证、原有草丛动画/遮挡/身份测试，以及前轮对象生命周期
  与真实战斗返回回归。Web wasm32实际exit0（9.91s），
  effect-pool-web.log；Linux audio/debug-server实际exit0（7.41s），
  effect-pool-linux.log。未修改data；本轮不重跑不变的数据层。
  git diff --check通过；全部handle已实际结束。最后仅将草丛说明
  注释移回spawn方法、更新灰尘字段注释，未再改变执行逻辑。


### 2026-10-09：独立跳跃影子与原版CPU/VRAM证据

* 前轮草丛/灰尘共享精灵池回归是实际进展。本轮补原版独立
  Shadow效果，不把资源表当作完整场地精灵系统完成。
* 新extract_field_shadows.py提取四种原生PNG遮罩，以及152项
  ObjectEventGraphicsInfo的height/shadowSize；严格--check通过。
  field_shadows数据接口含高度/尺寸/固定data[3]偏移及原版地面
  抑制规则。所有152项实际只用S/M，L/XL原生资源仍完整保留。
* Game按DoShadowFieldEffect先设hasShadow再尝试池尾分配，满池
  失败后同一动作不重试。Shadow用localId+出生map查找对象，
  跟随main x/y、不跟随跳跃y2；保存创建时尺寸/偏移，当前对象
  高度决定主精灵中心（16高对象main y+8，32高对象不加）。
  草仅检查current，水/反射检查current和previous；跳跃开始和
  far halfway按原生InitJump位移更新影子的当前/之前坐标。
  对象消失、地面抑制或hasShadow清除后释放影子槽；换图/读档/
  返回场地清掉旧影子与flags。隐藏对象本身不终止native影子。
* 接入普通脚本玩家/NPC跳跃、台阶32帧跳跃与相机对象跳跃。
  NPC落地原先无条件清player_jump_z，现只清对应玩家；新增
  16帧NPC+32帧玩家并发回归。相机旧专用分支忽略Jump，现
  实际插值/更新current及facing/创建影子，保证不改玩家像素或
  跳跃高度。不是前述错误推断“旧相机jump直接移动玩家”。
* 新增5项运行时回归全部通过：原生medium64黑像素/地面位置/
  落地释放，相机隔离/提前current目标，NPC与玩家并发，16高
  item-ball中心与隐藏/移除，满池flag和草地终止。初始item-ball
  测试token写错导致fallback、已用原表ITEM_BALL并严格复测。
* field_shadow_probe.lua受控RAM请求原生held action52，不改ROM
  脚本/动作表、不声称正常操作或native SetHeldMovement调用。
  原生callbacks实际生成slot60（检查点61..63已占），main y+12、
  subpriority148、palette0/index15黑；frame16清flag并销毁。
  最初错误假定62被CPU拒绝，按真实first-free基线修正。首帧
  VRAM还没复制、frame2下一VBlank后读取原生2tile64字节，独立
  tile/nibble转换逐像素匹配提取mask。verifier首录与固定CSV
  严格复跑实际exit0；摘要/控制范围见regression-field-shadow-rom。
* 最终完整app实际exit0：2237 passed / 0 failed / 11 ignored
  （209.64s），assets/recreation-shadow-app.log；data实际exit0：
  414 passed / 0 failed（7.45s），shadow-data.log。Web wasm32
  exit0（61s），shadow-web.log；Linux audio/debug-server exit0
  （10.54s），shadow-linux.log。native严格复跑exit0，shadow-native.log。
  git diff --check通过，全部handle实际结束。未提交/部署或修改
  用户ROM/存档。
* Shadow仍沿现有场地效果pass更新，尚未统一全部64槽callback
  顺序；动态palette0替换、stable OAM跨帧tie、surf等其他效果/
  tile资源仍缺。没有把本轮CPU受控请求与Game测试宣称成逐帧
  完整运行时对齐。CameraGrid、保存视窗/完整原生ObjectEvents
  与主支线/活动、最终全平台交付继续推进；完整复刻未完成。

* 最后复核MoveObjectEventToMapCoords调用ResetObjectEventFldEffData：
  setobjectxy取消跳跃时还必须清hasShadow（普通ClearHeldMovement
  本身不清此flag）。已补玩家/NPC/相机3条坐标命令路径，并新增
  中途NPC跳跃setobjectxy后flag/影子资源释放、后续不复活回归。
  上述完整app2237项是这处最后修正之前的结果，不能宣称最终
  二进制跑过全app；修正后重新跑全部Game与两个平台编译，
  实际结果另记。不修改已经通过的native固定Oracle和data层。

* 最后setobjectxy修正后的全部Game实际exit0：916 passed /
  0 failed / 5 ignored（50.08s），assets/recreation-shadow-game-final.log；
  包含新增第6项中途取消影子回归和所有既有场地/剧情/战斗返回
  测试。最终Web wasm32 exit0（3.81s），shadow-web-final.log；
  Linux audio/debug-server exit0（16.03s），shadow-linux-final.log。
  所有handle均实际结束；git diff --check通过。data414项与原生
  CPU/VRAM严格Oracle未改，先前证据继续有效；完整复刻仍活动。


### 2026-10-09：影子回调前后采样与跳跃弧线首帧修正

* 前轮独立影子/原版VRAM与完整Game回归是实际进展。本轮继续
  补回调顺序，完整复刻目标不缩成场地采样模型完成。
* 新原版shadow-order探针受控请求NPC held jump-right51。late保留
  owner1/shadow60；early第4帧前搬完整原生68字节owner到dummy61，
  更新ObjectEvent.spriteId并清旧inUse。原生callback/动作/ROM不变。
  2×21行owner像素/y2/hasShadow完全一致；early从第4帧读前一帧
  的main像素，16帧owner清flag但effect还活、17帧才销毁；late
  同帧采样并16帧销毁。严格verifier录样/固定复跑均实际exit0，
  摘要及控制范围见regression-field-shadow-rom/notes.md。
* Game在对象运动前捕获影子目标像素/flag/地面判定，按64槽真实
  spriteId选运动前或后样本；新建到当前cursor之后已经经过的
  低槽影子暂不跑callback，保持原生创建x/y=0直到下个pass。
  地图连接平移已捕获像素，warp/Continue池重置丢弃旧采样。
* 新Game回归直接驱动MovementTask executor（不是ScriptMovement
  全帧phase），逐行比2×20个原生callback样本：运动像素归一化
  原点/y2/flag/影子存活/采样像素偏移。实际ID因baseline不同而
  不同，只保持early/late的真实顺序关系，不宣称全资源布局一致。
* 逐行CPU比较先拒绝了Game首帧y2=-4（原版normal第一帧-2）：
  executor/ledge把一基elapsed直接当native零基sTimer用了。已在
  两个调用点以elapsed-1读弧线，数据API仍零基；不是改fixture
  或删断言绕过。7项影子定向测试实际全部通过。
* 这是采样行为接入，不是完整统一AnimateSprites scheduler。
  实际释放仍在旧effect pass，跨callback的分配/复用时机、其他
  effects、tasks/script绝对相位、tile复制/OAM排序和镜头仍缺。
  CameraGrid尚未接Game，完整原生对象/保存视窗、全部剧情活动
  与最终全平台交付继续保持活动。未提交、部署或修改用户ROM/存档。
  最终全Game与Web/Linux检查实际结束后补记。

* 最终全部Game实际exit0：917 passed / 0 failed / 5 ignored
  （46.58s），assets/recreation-shadow-phase-game.log；包含新增
  40样本CPU对照、全部既有跳跃/场地/剧情回归。Web wasm32
  exit0（6.18s），shadow-phase-web.log；Linux audio/debug-server
  exit0（20.88s），shadow-phase-linux.log。两个固定原生timeline
  严格复跑exit0，shadow-order-native.log；git diff --check通过。
  全部handle已实际结束。本轮未改data，未重复数据层测试。
  不能用这些通过结果替代未完成的全Sprite scheduler/镜头接入。


### 2026-10-09：移动对象及关联影子的实际精灵回调循环

* 前轮影子采样CPU对照/弧线修正为实际进展；本轮进一步迁移
  执行顺序，仍保留全部剧情活动与最终平台的完整复刻目标。
* 移动任务与关联Shadow迁入live ascending spriteId pass；每个
  ID读取当时真实occupancy，不预生成静态callback清单。原有
  held/普通NPC步行仲裁、槽generation/epoch复用和失活driver
  行为保留；失活事件无Sprite callback仍驱动ScriptMovement。
  新效果在尚未经过的高槽本帧执行，低槽等下一pass；影子实际
  callback就释放槽，不再等所有对象移动后统一释放。
* processed-ID标记阻止旧effect pass再执行关联影子，包含同帧
  销毁后低槽复用的replacement。自由玩家/ledge、NPC AI及其他
  效果仍在旧phase，不能把局部迁移宣称完整统一scheduler完成。
* 新增两对象受控runtime回归：反转任务Vec顺序，旧影子低槽
  callback释放60，后面相机jump实际复用60；replacement保留0,0
  且旧effect pass不能二次执行，下帧先采前一像素再移动owner。
* native shadow-order新增reuse case：early原轨迹0..16完全不变，
  frame17受控请求原生第二个jump51；旧Shadow60先读清flag释放，
  owner61新动作再分60，当帧保持创建0,0，frame18读取owner17
  像素。原ROM/回调/动作表不改，不是正常输入/脚本special调用。
  固定late/early摘要不变；reuse摘要6e00144e4fb306382b33d67af70d9413
  66f490fbfe90819083d8e69aa3c714a3。verifier加新fixture只写缺失
  文件、已有Oracle严格比较不覆盖。首次录样与严格复跑均exit0，
  assets/recreation-shadow-order-reuse-native.log。
* 原Game CPU对照现驱动实际pass，扩展3×20原生callback样本，
  第二次动作使用绑定ScriptMovement以在落地后一帧开始。影子
  cache改为自身sprite centre，解决出生回调尚未运行时原生0,0
  被重复加偏移的问题；普通callback/16高对象/遮罩绘制不变。
  7项影子+1项新复用定向回归实际均通过。
* 本轮仍缺free actor/AI/草丛灰尘/helper全部迁移、原生Task与
  ScriptContext绝对相位、tile/palette/OAM与镜头网格/保存视窗。
  未提交、部署或改用户原ROM/存档；最终全部Game及Web/Linux
  检查实际结束后补记。完整复刻尚未完成。

* 最终全部Game实际exit0：918 passed / 0 failed / 5 ignored
  （45.74s），assets/recreation-movement-pass-game.log。Web wasm32
  实际exit0（4.27s），movement-pass-web.log；Linux audio/debug-server
  实际exit0（16.14s），movement-pass-linux.log。三组固定原生CSV
  严格复跑exit0，shadow-order-reuse-native.log；git diff --check通过。
  全部handle已实际结束，未改data所以不重复不变的数据层测试。
  上述证据证明已迁移对象/Shadow回调与复用边界，不能代表全部
  Sprite/Task/镜头已接完或完整游戏复刻完成。

### 2026-10-09：草丛/灰尘原版动画结束边界与数据层时钟

* 新增 `field_effect_animation_probe.lua` 和严格 ROM verifier，使用
  Route1 grass 检查点重启原生草丛 callback/动画；灰尘复用既有
  jump-impact 分配并设置原 ROM dust template，未替换 ROM 代码。
  范围是受控 callback/动画生命周期，不证明正常输入出生、资源
  分配或替换模板的视觉结果。原 ROM、存档和状态不写入。
* 原生实测从受控 frame0 起：普通草丛 command 在11/21/31/41
  切换，51标记 animEnded、52销毁；Seek(4) 状态11结束、12
  销毁；灰尘9/17换图、25结束、26销毁。callback 先读 ended，
  再 AnimateSprite，不能用50/10/24的总时长直接销毁。
* 三组56行固定证据位于 regression-field-effect-animation-rom，
  verifier 对全部活跃延迟、command、alive、ended边界检查后
  byte-for-byte比较；录样只创建缺失文件，不覆盖旧证据。
  槽销毁后可能被无关效果复用，轨迹按原效果生命周期终止。
* 新增数据层 field_animation::FieldAnimation，保留 command、
  delay、beginning、ended，Seek状态保留原生额外一个delay。
  Rust测试逐行对照三组独立原生CPU轨迹；不是只测自身实现。
* 全部 data 测试实际 exit0：415 passed / 0 failed（3.17s），
  assets/recreation-effect-animation-data.log；原版严格复跑exit0，
  recreation-effect-animation-native.log；Python编译及diff检查通过。
* Game尚未接入新时钟。下一步须与effect出生当帧、sprite-ID
  callback pass一起迁移，否则只改总帧数仍会错位。原Game草丛
  与灰尘计数器、自由actor/AI/helper迁移等仍待实现；本轮未改
  Game，不重复此前Game/Web/Linux检查，也不宣称完整复刻完成。

### 2026-10-09：灰尘实际 Sprite callback 接入原生动画时钟

* DustPuff 持有 FieldAnimation::dust；绘制读取 command，不再用
  frame/8推测图片。UpdateJumpImpactEffect callback先读ended，
  保留 end command 当帧，第26次pass才释放其精灵槽。
* movement sprite pass加入Dust，并在无movement但有dust时运行；
  每帧processed-ID防止普通field fallback二次推进。普通输入
  当帧新生dust在walker后的fallback初始化BeginAnim；后续归入
  精灵ID pass。删除NPC后旧计数推进，避免跳过出生当帧。
* full frame初始化及资源池重置均清processed记录；不同实例
  独立动画，池满抑制与销毁后可复用回归保留。灰尘实例独立
  到期测试按原版26次pass修正，Strength推石流程通过。
* 新Game原版CPU轨迹回归逐行比较alive/command/delay/beginning/
  ended以及真实槽释放，先验证直接sprite pass，后提升为完整
  idle游戏帧，另调用fallback确保不重复推进。
* 全部Game实际exit0：919 passed / 0 failed / 5 ignored（47.36s），
  assets/recreation-dust-game.log；最终完整frame版定向复验exit0，
  recreation-dust-frame.log。Web wasm32实际exit0（28.41s），
  recreation-dust-web.log；Linux audio/debug-server exit0（25.74s），
  recreation-dust-linux.log。后续改动仅测试驱动与注释，生产代码
  不变。git diff --check通过，所有本轮handle均已结束。
* 草丛计时仍未接入新时钟；free actor/AI与Task/ScriptContext
  顺序仍需完整迁移，普通field出生fallback不是全局原生相位
  已完成的证据。完整复刻仍未完成，未提交或部署。

### 2026-10-09：草丛迁移中断后的源代码恢复与验证

* 草丛迁移脚本误用全文件同名注释作区间起点，误删约83万字节：
  从FireRedGame结构末段至草丛动画方法，涉及构造与剧情方法。
  编译立即暴露问题；未将其提交或部署。未完成的草丛迁移撤回，
  保留此前已通过原版CPU对照的灰尘实现。
* 从Git基线及本地完整操作记录，在隔离副本重放修改，补回缺失
  区间。早期恢复试验未完整隔离直接open调用，产生重复的测试、
  模块/字段与旧塔布局方法；逐项清理，并保留恢复前副本、重放
  日志及删去的重复测试供审阅。恢复过程没有逐字一致的旧文件
  摘要，因此证据限于实际编译、回归和原版对照，不能把测试当作
  全部实现已原样还原或完整复刻完成的证明。
* 首次完整应用回归实际结束：2223 passed / 2 failed / 11 ignored
  （238.65s），recreation-recovery-app.log。失败仅为已完成held动作
  的FreezeObjectEvent排除，以及24种塔布局读档的layout ID。
  恢复held_state.is_some排除与塔布局通过apply_layout统一装载后，
  全部Game复跑：919 passed / 0 failed / 5 ignored（62.36s），
  recreation-recovery-game-final.log。完整应用没有再整组重跑，
  不应将首次2失败日志描述为全量通过。
* 最终全部data实际exit0：415 passed / 0 failed（4.00s），
  recreation-recovery-data-final.log。Web wasm32 exit0（28.39s），
  recovery-web-final.log；Linux audio/debug-server exit0（21.98s），
  recovery-linux-final.log。动画与三组影子固定ROM轨迹严格复验
  exit0，recovery-animation-native.log及recovery-shadow-native.log；
  git diff --check通过。上述日志均在根目录assets/。
* 本轮恢复文件摘要和验证范围记录于assets/recreation-recovery-audit.json，
  核验后源码副本保存在/tmp/firered-recovery-verified。所有本轮
  实际启动的进程均已结束。下一次修改前先保留源码副本、限制
  替换到确切函数并断言唯一边界，再继续草丛时钟/回调接入。
  全剧情、镜头网格、完整Sprite/Task相位与全平台交付仍待完成。


## 2026-10-09：叫声音频帧边界的分数样本相位修正

* 从当前代码建立会失败的回归，复现非整除 60Hz 的设备采样率
  相位错误：先旧 Normal、6 个游戏帧后新 CHARIZARD Roar1，
  44117Hz 相对第 12 帧的包络读到 99，零售 ROM golden 应为 38。
  目标实际 exit 101，assets/recreation-cry-phase-before.log；
  不是通过放宽音量容差掩盖差异。
* 原因是每次 command 使用 now + ceil(rate/60) 重建时钟，包络
  又从零余数独立计时；这丢失起始帧向设备样本取整后的余量，
  可能把一次整数 envelope 更新延迟一个游戏帧。ClearCrySongs
  也可能比共享下一帧边界多等一个设备样本。
* Mixer 统一下一 SoundMain 边界为全局设备样本/60Hz 网格；
  ScriptCry 开始、primary/chorus 关联端点、duck clock 与释放
  envelope 携带同一网格余量。CryClock 年龄改为全局 tick 之差，
  不再独立对 now-start 取整；清零两模板在下一共享 tick 生效。
  已释放尾音不重置，既有请求/播放器选择/音高逻辑不替换。
* 音频目标 28 passed / 0 failed（0.51s），实际 exit 0，
  assets/recreation-cry-phase-audio.log。新回归核对 13379/44117/
  48001Hz 的同一原版重叠场景：第 12 帧包络 38、第 13 帧 14，
  旧主轨在成功 poll 后的下一游戏 tick 解除关联，前一设备样本
  仍关联；原有各模式音高、主轨压音、分离尾音等回归保持通过。
* 限制：这是移植的 60Hz 音频网格及分数样本量化修正，未证明
  游戏线程与真实音频设备回调完全相位同步，也未把原 GBA 的
  VBlank/PCM Q23 波形和 12 声道抢占复刻为逐样本一致。
  本轮复核 game.rs 亦确认旅程回顾 Quest Log 尚未记录/播放，
  goto_if_questlog 恒 false，多处 Recording/CutRecording special
  仍为 no-op；完整游戏交付不能用正常游玩分支测试替代该缺项。
  总目标仍进行中，本轮未提交或部署。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。


## 2026-10-09：叫声音频帧边界的分数样本相位修正

* 从当前代码建立会失败的回归，复现非整除 60Hz 的设备采样率
  相位错误：先旧 Normal、6 个游戏帧后新 CHARIZARD Roar1，
  44117Hz 相对第 12 帧的包络读到 99，零售 ROM golden 应为 38。
  目标实际 exit 101，assets/recreation-cry-phase-before.log；
  不是通过放宽音量容差掩盖差异。
* 原因是每次 command 使用 now + ceil(rate/60) 重建时钟，包络
  又从零余数独立计时；这丢失起始帧向设备样本取整后的余量，
  可能把一次整数 envelope 更新延迟一个游戏帧。ClearCrySongs
  也可能比共享下一帧边界多等一个设备样本。
* Mixer 统一下一 SoundMain 边界为全局设备样本/60Hz 网格；
  ScriptCry 开始、primary/chorus 关联端点、duck clock 与释放
  envelope 携带同一网格余量。CryClock 年龄改为全局 tick 之差，
  不再独立对 now-start 取整；清零两模板在下一共享 tick 生效。
  已释放尾音不重置，既有请求/播放器选择/音高逻辑不替换。
* 音频目标 28 passed / 0 failed（0.51s），实际 exit 0，
  assets/recreation-cry-phase-audio.log。新回归核对 13379/44117/
  48001Hz 的同一原版重叠场景：第 12 帧包络 38、第 13 帧 14，
  旧主轨在成功 poll 后的下一游戏 tick 解除关联，前一设备样本
  仍关联；原有各模式音高、主轨压音、分离尾音等回归保持通过。
* 限制：这是移植的 60Hz 音频网格及分数样本量化修正，未证明
  游戏线程与真实音频设备回调完全相位同步，也未把原 GBA 的
  VBlank/PCM Q23 波形和 12 声道抢占复刻为逐样本一致。
  本轮复核 game.rs 亦确认旅程回顾 Quest Log 尚未记录/播放，
  goto_if_questlog 恒 false，多处 Recording/CutRecording special
  仍为 no-op；完整游戏交付不能用正常游玩分支测试替代该缺项。
  总目标仍进行中，本轮未提交或部署。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。

* 最终完整app实际exit0：2232 passed / 0 failed / 11 ignored
  （192.01s），assets/recreation-effect-pool-app.log；包含新增3项
  精灵池验证、原有草丛动画/遮挡/身份测试，以及前轮对象生命周期
  与真实战斗返回回归。Web wasm32实际exit0（9.91s），
  effect-pool-web.log；Linux audio/debug-server实际exit0（7.41s），
  effect-pool-linux.log。未修改data；本轮不重跑不变的数据层。
  git diff --check通过；全部handle已实际结束。最后仅将草丛说明
  注释移回spawn方法、更新灰尘字段注释，未再改变执行逻辑。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。

* 最终完整app实际exit0：2232 passed / 0 failed / 11 ignored
  （192.01s），assets/recreation-effect-pool-app.log；包含新增3项
  精灵池验证、原有草丛动画/遮挡/身份测试，以及前轮对象生命周期
  与真实战斗返回回归。Web wasm32实际exit0（9.91s），
  effect-pool-web.log；Linux audio/debug-server实际exit0（7.41s），
  effect-pool-linux.log。未修改data；本轮不重跑不变的数据层。
  git diff --check通过；全部handle已实际结束。最后仅将草丛说明
  注释移回spawn方法、更新灰尘字段注释，未再改变执行逻辑。
* 首轮完整app实际exit101：2185 passed / 3 failed / 11 ignored
  （188.98s），assets/recreation-field-objects-full-app.log。三项
  分别为lorelei_dolls_hof_gated、saffron_rockets_scatter_after_
  giovanni、tanoby_key_seven_switches；各自定向复现实际exit101
  （0.29/0.31/0.32s），assets/recreation-field-objects-<testname>.log。
  原版FourIsland_LoreleisHouse仅OnTransition调用UpdateLorelei
  DollCollection，field_specials.c:2512按HOF统计清doll旗标；
  SaffronCity没有OnLoad/OnResume移除Rockets，仅新对象spawn
  才读隐藏旗标；TanobyKey的MoveBouldersToSolvedPos只位于
  OnTransition，不在Continue重放。三个旧fixture均直接修改
  当前访问的记录/flags，然后误把load_save当作重新进图。
* 补充直接Continue保留未生成MEOWTH/current Rockets/current
  Tanoby stones的断言，再用实际enter_map执行header spawn/
  OnTransition后JSON存读，保留原有玩偶门槛、火箭队退场/平民
  出现、解锁七开关与solved ring检查。loader同时去掉显式
  field_objects路径的update_lorelei_dolls镜像，避免Continue
  改写本应只由OnTransition清除的旗标；旧JSON构造fallback
  暂时保留原行为。新断言检查真实旗标0x0A5
  FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL仍为true，不以不存在
  的标志名称作为证据。修正后的完整game::tests实际exit0：
  866 passed / 0 failed / 5 ignored（61.05s），
  assets/recreation-field-objects-game-final.log。
* 进一步native对象phase核对：event_object_movement.c:3842-3900
  往返NPC将返程保存在ObjectEvent.directionSequenceIndex；重建
  sprite的Step1在其非零时选择initial方向的反向。bridge从
  back_forth_leg编码该逻辑phase并恢复，新增第四项app回归在
  Continue后实际tick继续朝home返回而非回到初始往外的方向。
  此处只保存端口已表示的两向phase，非逐byte完整原版counter。
  初版4项定向实际exit0（0.90s），
  assets/recreation-field-objects-target-final.log。
* 按saved active实例顺序重建对象，再附加inactive current-map
  template句柄，避免跨连接原图NPC在Continue后被目的图header
  顺序挤到后面、改变AI/draw次序。跨图回归增加整个field_objects
  Vec二次保存相等断言；补强后的4项定向实际exit0（0.91s），
  assets/recreation-field-objects-target-complete.log。此顺序只保留
  relative active顺序，不冒充原版固定16槽中的inactive槽位置。
  新field_objects.rs已单独格式化，未格式化大game.rs。
  最终完整app与最终平台构建结果随后补记。


### 2026-10-09：连接地图相机身份及移动等待的地图查找

* 上轮新增原版248帧移动Oracle并修正动作完成边界属于实际进展；
  本轮继续检查对象身份，完整复刻目标保持不变。
* 原生event_object_movement.c:1258-1300证明localId<255必须匹配
  localId/mapNum/mapGroup，127相机不是忽略地图的保留例外；
  玩家255才按localId查询。field_specials.c:325-330先跟随玩家，
  再仅删除当前地图的127对象。
* 修正script_object_arg的命名/数字/变量相机操作数：相机不存在
  或出生地图不是当前地图时返回None；脚本相机入队也检查地图。
  连接后setobjectxy/applymovement不再误操作原地图相机。
  RemoveCameraObject无条件恢复玩家跟随，但保留其他地图相机。
* 移动等待/任务查找统一使用map+localId身份；连接前地图的NPC
  与相机仍可被指定该地图的等待查询到，当前地图相同localId
  不能冒名。玩家等待忽略地图，并保留原生u8截断规则。
* 新增连接/往返相机回归：Pallet生成、Route1命名/数字/变量拒绝、
  原地图等待仍有效、新地图删除仅改跟随、返回后原物理槽再次
  可查、原地图删除才失活。另新增连接NPC及玩家地图查询回归。
  相机专项实际1 passed（0.30s），camera-identity-target.log；
  完整app及平台检查实际结束后补记。
* 验证依据是上述原生源码和复刻运行回归；本轮没有新增原版CPU
  跨地图相机时间线，不能声称原版CPU逐帧对照已覆盖此路径。
  当前相机仍是单实例，多个连接地图同时各有127相机仍须接入
  对象池及存档；完整raw对象字段、调度、全剧情/活动和最终
  平台交付也仍未完成。没有改golden、提交、部署或用户存档。

* 最终完整app实际exit0：2232 passed / 0 failed / 11 ignored
  （192.01s），assets/recreation-effect-pool-app.log；包含新增3项
  精灵池验证、原有草丛动画/遮挡/身份测试，以及前轮对象生命周期
  与真实战斗返回回归。Web wasm32实际exit0（9.91s），
  effect-pool-web.log；Linux audio/debug-server实际exit0（7.41s），
  effect-pool-linux.log。未修改data；本轮不重跑不变的数据层。
  git diff --check通过；全部handle已实际结束。最后仅将草丛说明
  注释移回spawn方法、更新灰尘字段注释，未再改变执行逻辑。


### 2026-10-09：草丛原版动画时钟与跳跃离场顺序

* 草丛使用 FieldAnimation 的 Begin/Continue/Seek 时钟，回调先检查
  旧 flag/animEnded 再更新人物坐标，最后推进动画；绘制读取推进后
  命令，subpriority读取回调开始时命令。避免用累计帧数猜原版边界。
* 移动任务关联的草丛接入递增精灵槽回调；已执行槽不在后备阶段
  重复推进。普通玩家/NPC AI仍有独立阶段，未宣称完成全局调度。
* 新增原版CPU控制实验：Route1 NPC原生JumpLeft、已结束草丛57，
  分别让人物精灵在草丛之前及之后执行。原版落地16帧，late草丛
  16帧置flag/17帧销毁，early草丛17帧置flag/18帧销毁。
  tools/mgba/field_grass_order_probe.lua与严格verifier保存独立CSV，
  此实验修改RAM请求/精灵槽位置，未修改ROM代码，不冒充自然剧情。
* 对照发现script_step是腿部动画状态，跳跃时false会误判静止。
  新增独立逻辑跳跃current/previous坐标，开始、长跳中点、落地、
  对象释放及池重置更新，不依赖阴影分配成功或jump_z非零。
  Game回归核对两种执行顺序的坐标/flag/动画结束/销毁和槽释放。
* 严格原版verifier实际exit0：recreation-grass-order-native.log；
  完整Game实际exit0：921 passed / 0 failed / 5 ignored（47.07s），
  assets/recreation-grass-clock-game-final.log。Web wasm32与Linux
  audio/debug-server均实际exit0，grass-clock-web/linux.log。
  Python编译检查与git diff --check通过。未重跑完整app所有模块，
  本轮未修改数据层执行逻辑；没有提交、部署或写入用户ROM/存档。
* CodeGraph 1.6.2已接入Codex并建立当前main工作树索引。CLI可用；
  MCP须新会话加载。其1MB硬限制仍排除约4.5MB的game.rs，故核心
  文件暂需CodeGraph尝试后按需搜索。完整调度、全剧情/活动、相机
  网格与最终各平台交付继续推进，完整复刻尚未完成。


### 2026-10-09：脚本走路/滑行坐标及长跳中点的草丛对照

* 上轮完成草丛动画及普通跳跃离场顺序，本轮延伸到普通走路、
  滑行、两格长跳。原生InitNpcForMovement先ShiftObjectEventCoords，
  UpdateMovementNormal落地ShiftStillObjectEventCoords；草丛读取
  逻辑current/previous，不能拿像素位置或script_step替代。
* 将跳跃逻辑坐标扩展为object_movement_coords，脚本walk/slide/run
  开始记录目的格/出发格，lerp结束清除；跳跃中点/落地及对象池
  重置保留已有规则。这些坐标当前服务草丛，其他world消费者、
  普通NPC AI/玩家自由移动仍待统一原版调度，不冒充全局迁移。
* 原版CPU工具增加WALK_NORMAL_LEFT 0x12、SLIDE_LEFT 0x3B与
  JUMP_2_LEFT 0x16，共8条轨迹。滑行原版2帧落地，late草丛3帧
  销毁/early4帧；两格长跳16帧中点即离开旧草，late17/early18帧
  销毁，32帧才落地。原有普通跳跃CSV字节保持不变，新建6个
  独立动作fixture。全部严格verifier实际exit0，
  assets/recreation-grass-movement-native-strict.log。
* 扩展Game回归检查每帧人物current/previous，包括草丛销毁后的
  长跳后半段，以及两种顺序的回调缓存/flag/销毁/槽释放；新增
  玩家脚本walk/slide回归，验证Actor未自由行走时仍读逻辑坐标。
  新CPU实验对象是NPC，未声称玩家路径新增了独立CPU采样。
* 完整Game实际exit0：922 passed / 0 failed / 5 ignored（47.51s），
  assets/recreation-grass-movement-game.log。Web wasm32实际exit0
  （19.15s），grass-movement-web.log；Linux audio/debug-server
  实际exit0（14.04s），grass-movement-linux.log。Python编译及
  git diff --check通过，所有本轮测试/检查handle已结束。
  全app所有模块未重跑；未提交、部署或修改用户ROM/存档。
  完整剧情/活动、全局调度及最终多平台交付仍未完成。


### 2026-10-09：脚本起步草丛创建与出生回调游标

* 审查发现MovementTask::start_step记录逻辑坐标却未触发目的格
  草丛，只有自由玩家/NPC AI及部分手写接近场景触发。补上脚本
  walk/slide/run起步草丛创建，使用目的格、出发格和原始对象身份。
* 新field_callback_cursor记录移动精灵pass的当前槽；在已越过的
  低槽分配草丛/灰尘/阴影时标记本帧后备阶段不可再次执行。空槽
  也适用，避免人物61创建草丛59后被fallback提前推进一帧。
* 新field_grass_birth_probe.lua仅控制NPC原版walk/slide请求和
  人物精灵顺序，草丛由ROM地面回调自然创建，未重写草丛状态。
  原版late人物2当帧创建59并Begin(delay9)；early人物61创建59
  后当帧保留beginning=true/delay0，次帧才Begin。4个独立CSV，
  verifier全帧边界及字节检查实际exit0：
  assets/recreation-grass-birth-native-strict.log。
* 修正实验说明：检查点61–63是占用中的SpriteCallbackDummy
  预留槽，不是未占用槽。early将人物替换到61，属于控制顺序
  实验；不宣称此轨迹证明任意场景分配结果。Game回归显式占用
  尾槽，真实起步创建59，核对21帧原版动画状态及单次创建。
* 完整Game实际exit0：923 passed / 0 failed / 5 ignored（51.29s），
  assets/recreation-grass-birth-game.log。Web wasm32实际exit0
  （11.97s），grass-birth-web.log；Linux audio/debug-server实际
  exit0（26.72s），grass-birth-linux.log。Python编译及diff检查
  通过，本轮所有测试/检查进程已实际结束；未重跑完整app模块。
  未提交、部署或修改用户ROM/存档。
* 脚本跳跃落地草丛/独立跳跃冲击仍须接入，NPC AI/玩家自由移动
  仍未融入完整精灵调度。全剧情/活动、相机网格及最终多平台
  交付仍未完成，完整复刻目标保持。


### 2026-10-09：脚本跳跃落地草丛及独立草屑冲击

* 原生GroundEffect_JumpOnTallGrass先创建JumpTallGrass冲击，再用
  FindTallGrassFieldEffectSpriteId检查同身份/格子的草丛，仅缺少
  时Seek普通草丛命令4。本轮脚本NPC/玩家跳跃与自由玩家ledge
  落地共用spawn_jump_grass：创建独立冲击并保留已有草丛动画。
  当前相机动作仍未生成此可见效果，是待对齐路径，不算完成。
* 冲击沿用原版UpdateJumpImpactEffect调度/停止规则，和Strength
  dust共享端口回调槽类型但单独标记、绘制素材/调色板与4×8时钟。
  原生16x8 OAM中心tile+(8,12)，草屑绘制top-left取tile+(0,8)。
  既有dust绘制偏移本轮未修正；全局OAM/subpriority仍待核对。
* CPU出生probe增加原版JUMP_LEFT与JUMP_2_LEFT及独立冲击采样，
  16/32帧落地，late草丛59当帧command4/delay9，early延后一帧；
  impact60 late在landing+32 ended、+33销毁，early都晚一帧。
  新4个草丛及4个impact CSV，各71行。严格verifier实际exit0，
  assets/recreation-jump-grass-native-strict.log；原有walk/slide
  fixture未覆盖或改写。控制请求/精灵顺序，原版自行生成效果。
* probe读取原版4帧图像表的256个ROM字节，verifier转换GBA tile
  4bpp后逐pixel与新jump_tall_grass.bin比对。同步asset converter
  及生成Rust常量；GENERAL_1复用草丛原版palette。此为素材和
  回调轨迹证据，本轮未新增原版/端口完整画面截图比对。
* 完整Game实际exit0：924 passed / 0 failed / 5 ignored（47.86s），
  assets/recreation-jump-grass-game.log；data层415 passed（3.24s），
  jump-grass-data.log。Web wasm32实际exit0（38.45s），
  jump-grass-web.log；Linux audio/debug-server实际exit0（20.80s），
  jump-grass-linux.log。随后新增去重/非草地专项，初版误选Route1
  草地当作裸地导致断言失败；改用并断言PalletTown真实裸地后，
  专项实际1 passed（0.31s），jump-grass-dedup-final.log。最终只改
  新测试用例位置，执行逻辑仍是完整Game和平台检查已覆盖版本。
  未宣称最终925项整组跑过。Python编译和git diff --check通过。
* 所有本轮进程已实际结束，未提交、部署或改用户ROM/存档。
  全局调度、相机地面效果、其他落地地形、视觉端到端、全剧情/
  活动及最终多平台交付仍待实现/验证，完整复刻目标继续。


### 2026-10-09：隐藏相机地面效果纠偏及slide/run移动

* 上轮把“相机不生成草丛”列作缺口不正确。本轮先尝试共用草丛
  身份/回调，随后原版CPU受控实验显示invisible local127从不
  创建草丛；回查event_object_movement.c:8687-8696发现原生
  DoFlaggedGroundEffects明确过滤localId==127 && invisible。
  因此已完整撤回本轮相机草丛修改，保留原先正确的抑制行为，
  将这项从待实现判断中移除，不能为了补功能偏离原版。
* CPU实验改Route1对象localId=127、invisible bit13，保留原始
  movement与callback；非实际调用SpawnCameraObject。原生special
  源码设置同样身份/隐藏条件，二者结合说明相机地面效果规则。
  walk/slide/run/normal jump/far jump×late/early共10条无效果轨迹，
  同时保存current/previous和sprite像素delta。正常步16帧、slide
  2帧、run8帧；所有strict行及字节检查exit0：
  assets/recreation-camera-grass-native-strict.log。
* 发现实际行为缺口：MovementTask::begin的camera分支只处理
  Walk/Face/Jump，Slide/PlayerRun指令耗时却不移动。新增这两条
  共用start_step，按Fastest/Fast时钟移动，不改玩家位置/run状态。
  Game实生成camera的回归在两种精灵顺序驱动5种动作，比较逻辑
  current坐标、walk/slide/run原版像素delta，并全帧检查无草丛/
  landing impact。jump像素、previous持久化及全动作未由本测试
  完整覆盖，不扩大证据范围。
* 最终game.rs相对本轮开始快照仅生产增加2个match分支、增加1项
  回归，无相机草丛身份/创建等试验代码残留。完整Game实际exit0：
  926 passed / 0 failed / 5 ignored（45.75s），
  assets/recreation-camera-actions-game.log；Web wasm32 exit0
  （5.29s），camera-actions-web.log；Linux audio/debug-server
  exit0（16.35s），camera-actions-linux.log。Python编译与diff
  检查通过，所有本轮进程实际结束，未改data层执行逻辑故未重跑。
* 未提交、部署或写用户ROM/存档。完整相机grid、全局调度、其他
  地形落地效果、视觉端到端、全剧情/活动及最终多平台交付仍未
  完成；隐藏相机草丛抑制已由原生源码/CPU/端口回归确认正确。


### 2026-10-09：原版逐像素步速及慢步完成边界

* 上轮隐藏相机规则纠偏及slide/run修复是实际进展；本轮核对
  所有8档held步速，发现MovementTask统一匀速lerp与原版慢步/
  Fast2像素表不一致，Slower/Slow完整动作时长也错为32/24。
* 新原版field_step_speed_probe.lua请求8种原生向左held动作，
  此后不写pixels/coords/动画；记录每帧sprite位移、current/
  previous x、heldFinished直到结束后3帧。严格verifier检查
  整行及fixture字节，实际exit0：
  assets/recreation-step-speed-native-strict.log。RAM控制请求，
  原始ROM/checkpoint/save只读；不冒充自然剧情完整采样。
* CPU确认Slowest160帧每10回调1px；Slower从首帧起move/pause，
  第31帧第16px完成；Slow按move/move/pause，第23帧完成；
  Normal16/Fast8/Fast2六帧(2,3,3,2,3,3)/Faster4/Fastest2。
  Step0立即调用Step1，末次移动后直接完成，不再等下一停顿。
* data Speed新增pixels(elapsed)，Slower/Slow frames改31/23。
  Game脚本Walk/Slide/PlayerRun的共用插值读该逐像素位移，
  jump仍用自身时钟。原版walk-in-place时钟独立，未改。
  端口回归玩家/NPC/相机×8速度，共24条真实movement pass，
  每帧比对像素及任务退场边界；data回归也直接读独立CPU CSV。
* 初次完整Game结果925 passed / 2 failed / 5 ignored（45.93s），
  recreation-step-speed-game.log：两旧速度测试hardcode32/24。
  依据新CPU证据改31/23（中点及落地检查保留），不修改golden。
  随后最终完整app而非仅Game实际exit0：2233 passed / 0 failed /
  11 ignored（189.99s），assets/recreation-step-speed-app-final.log。
  最终data416 passed / 0 failed（6.27s），step-speed-data-final.log。
  Web wasm32 exit0（34.74s），step-speed-web.log；Linux audio/
  debug-server exit0（27.92s），step-speed-linux.log。平台检查后
  只改旧测试期望，无执行逻辑变化；Python编译及diff检查通过。
* 本轮所有进程已实际结束。没有提交、部署或改用户ROM/存档。
  证据来自NPC向左held原版步速与跨对象端口回归，未完成自由
  玩家输入/NPC AI步速、完整腿部动画、全局调度、相机grid、
  全剧情/活动、视觉端到端及最终多平台验收；完整复刻继续。

## 2026-10-10：蓝宝石冰瀑洞实驱、菜单观测与活动对象推石

* 完整目标仍包括原版全部剧情及活动，版本差异/联机暂缓，Web/Linux优先。
  没有以局部单测代替完整通关。细节见 regression-sapphire-playthrough/notes.md。
* 新 icefall_playthrough.py 用按键从真实 Rainbow Pass/CELIO 状态5存档
  经四岛、两次薄冰下落、逐落点滑冰、HM07领取/教学、SURF/WATERFALL，
  完成科拿原版火箭队战斗。源存档只读复制，SHA256前后相同。
  初跑194.42秒；治疗修正后最终复跑185.93秒，均1场战斗/0次团灭/exit0。
  assets/recreation-icefall-render-final 有协议、阶段存档、截图与report。
  原入口检查点Mt.Ember状态1，故只证明Icefall自身前置，不证明仓库密码
  或整条Sapphire。后续活动对象修正早于最终全链验证，尚需分开记录版本。
* 菜单只读导出光标/消息及party condition；驱动等待进入动画后按当前光标
  选择，拒绝无效果药品或不兼容HM时正常返回。实驱 medicine/machine
  两组通过，recreation-menu-driver-verified/run.log；未注入药品或招式。
* 原版HealPlayerParty仅恢复队伍，音乐由调用脚本负责。移除额外notice
  与fanfare，增强既有PP bonus测试。实际查看最终HM07/科拿结束截图，
  旧的治疗顶栏不再残留；没有据此宣称音频及全部画面验收完成。
* 偷听事件等待完整步后分页，明确断言Mt.Ember变量2；两场火箭队战斗
  通过。推石列表先到操作位置再读取镜头对象，修复远距离跳过gallery。
  但连续红宝石复跑仍在B3F(16,13)失败，459.8秒/2战/0团灭，
  recreation-ruby-camera-final-chain.log。隔离warp能推石不算连续通过。
* 比较原版GetObjectEventIdByXY及碰撞仅检查active对象，发现端口推石
  读已回收模板。回归保留不可见但活动对象的碰撞；非活动目的地模板
  修正前失败，修正后通过。邻接与占用均改检查active，没有放宽地图。
  recreation-strength-active-before/after.log。其是否解决连续卡点待实驱。
* 新字段导致完整app 2232 passed/1 failed/11 ignored：失败为golden schema。
  更新记录后逐行排除仅新增字段，79 smoke/138 sight条原状态完全相同；
  golden_traces_hold单独exit0。保持既有原状态比较与全部断言。
* 活动对象修正后Web wasm32检查exit0，Linux audio/debug-server检查exit0，
  recreation-strength-web/linux-final.log。完整app及红宝石连续重跑进行中，
  未将运行中视为通过。Python编译和git diff --check通过。
* 未提交、未发布，原ROM/用户存档及原checkpoint集保留。后续仍需蓝宝石
  Dotted Hole、完整仓库/Gideon、CELIO网络、活动剧情、全局调度及多平台
  视觉/音频/存档连续验收。完整复刻目标未完成。
* 后续完整app已实际退出0：2234 passed/0 failed/11 ignored，216.94秒，
  assets/recreation-strength-app-final.log。上述“进行中”状态已由本结果更新。
  红宝石实驱已通过原B3F卡点并正常拾取RUBY，仍在原路返回与交付阶段；
  此中间观察尚不是整段通过。原checkpoint集git状态仍无改动。
* 六岛后续连续段新增 icefall_to_six_island，CLI可选
  --continue-to-six-island。科拿结束真实存档离洞、SURF下瀑、四岛回港、
  原版分页目的地菜单、实际航行与出港：76.66秒/0战/0团灭/exit0，
  recreation-six-island-leg-verified/report.json，源SHA256不变，截图已查看。
  首次试航错误把第一页当七岛全列表而选到EXIT，未冒充通过；根据原版
  seagallop.inc及script_menu.c排除当前岛的两页列表，MORE后第二页选SIX。
  证据分开保留，尚未以这一段证明Dotted Hole或网络修复。
* 红宝石活动对象修正跑次已取得RUBY，返程B2F驱动先走被碎岩石占据的
  楼梯下方，500 replans仍原地；主动中断exit130保留轨迹，不计通关。
  leave_map_by_warp优先未占据的近处入口，保留有NPC入口为fallback；
  不修改地形、奖励或存档。修正后的独立连续复跑仍进行中，结果待补。
* 更新：带楼梯入口排序的红宝石实驱已实际exit0，472.4秒/3战/0团灭，
  recreation-ruby-stair-final-chain/first-clear-report.json。正常拾取、推石
  返程、出洞、Kindle Road回一岛并交付；新m34_ruby真实存档SHA256
  24103b2ea62582e3c9f82183f8ccd0c083e8bac0fc80ec4cd0d124f08070ad99，
  OneIsland_PokemonCenter_1F(15,7)，Mt.Ember变量2、CELIO变量5，
  Rainbow Pass1、Ruby已交出、roamer=None。源是m34c_ember，本结果不等于
  从标题画面全程验收。旧驱动成功会删除protocol，此跑仅保留日志/报告/
  阶段存档，不冒称有完整输入轨迹。用新存档连跑Icefall至SixIsland已启动，
  其报告和完整输入另存recreation-sapphire-fresh-ruby-to-six，结果待补。
* 新红宝石检查点到SixIsland完整衔接已实际exit0，262.74秒/1战/0团灭，
  recreation-sapphire-fresh-ruby-to-six/report.json，scope=icefall_to_six_island。
  六个阶段真实存档/截图和完整protocol都保留，源SHA256未变。末尾实际
  Mt.Ember变量2、CELIO变量5、Icefall Back变量1、HM07=1，位置SixIsland
  (11,23)。再次查看新跑次HM07和SixIsland截图，无残留治疗顶栏。
* 推石同一回归增强为独立验证前方非活动对象（清空目的地）和目的地
  非活动对象，防止两种错误互相遮盖；增强后单测exit0，0.19秒，
  recreation-strength-active-independent.log。完整app2234/0/11来自此前
  同一生产逻辑；随后仅增强测试/更新注释及Python驱动，没有新Rust执行逻辑。
* 本轮上述实驱、回归与平台检查进程均已结束；Python编译/diff检查通过。
  未提交、未部署、未覆盖原checkpoint集。Dotted Hole、Warehouse/Gideon、
  Sapphire网络及活动等完整目标仍待连续验收，本轮不宣称全部复刻完成。

* 2026-10-10 六岛点之穴实驱实际pass，221.62秒/2战/0团灭，源存档未变；
  recreation-sapphire-theft-native-full/report.json。CUT/四条方向盲文、原版
  Sapphire窃贼完整台词、末尾第二密码均观察到；阶段存档/截图/完整输入保留。
  删除旧手写Sapphire A覆盖分支，使用原版对象脚本；仓库必须A运行门脚本
  设置FLAG_UNLOCKED_ROCKET_WAREHOUSE后才可步行进入。原房间独立场景
  pass8.84秒。InitRoamer读取VAR_STARTER_MON并按原版映射/钳制，五种索引
  回归；小火龙对应水君，旧前缀匹配误中starter_chosen已修正。
  上述生产逻辑全app2235/0/11（213.56秒）与Web/Linux检查完成。
  截图发现旧锁门HUD残留，已另行修正步行撞门为静默，保留原版A对话，
  新修正验证另记。真实被抢存档至五岛/Gideon连续驱动已启动，尚不认定
  仓库或网络机器完成。详见regression-sapphire-playthrough/notes.md。

* 锁门HUD修正最终结果：silent-gates-route/report.json实际pass/exit0，
  228.27秒/2战/0团灭；六岛→原版盲文/CUT→窃贼剧情完整复跑，源未变。
  已查看CUT和结束截图，顶部旧提示消失。增强门控3项回归通过，app补跑
  2235/0/11、202.27秒/exit0；初次全量exit143不计通过，日志保留。
  首次仓库返程已实际离洞、打赢STANLY（正常X_DEFEND×2/X_ATTACK×1）、
  3战0团灭到六岛港口，但驱动目的地列表错误选EXIT，整段报告fail。
  依据原版script_menu.c修正固定页长；真实到港存档后续已实际航行到五岛，
  目前空地通行诊断中，仓库/Gideon/网络不宣称通过，未提交或部署。

* 五岛海岸狭道(19,12)CUT树阻断寻路，已补正常绕过战后训练家与队伍CUT；
  实际砍树阶段存档生成。下一场战斗暴露零PP拒绝页未关闭即移动光标，
  修正frlg.py battle_move_to先A关闭；复跑已观察拒绝页关闭后cursor3并
  打完该场，继续至空地南侧下一场GRUNT。warehouse-pp-fixed仍运行中，
  仓库迷宫/Gideon/锦辉网络不计完成。驱动中断后异常处理先写fail再观察，
  避免连接读取错误留下running状态；旧中断证据另附termination-audit。

* 仓库夺回分段warehouse-pp-fixed实际pass/exit0，442.14秒/6战/0团灭，
  源SHA256未变；原版A密码门/旋转迷宫60步/Gideon战斗及giveitem完成，
  SAPPHIRE一颗，截图已查看。此路线未战ADMIN_2，两项撤离旗标仍false，
  不认定全部仓库剧情完成。新增干部战斗/原版撤离旗标断言。
  交付初跑network-first实际fail15.12秒：ADMIN已翻向上的东侧箭头让玩家
  返回原点；改西侧箭头正常返程。admin-exit-fixed当前已实际开始第二
  干部战斗，完整交付及最新路线连续验收仍待完成。原版视线检测/脚本
  释放帧顺序另需ROM专项验证，显式A不会被当作其一致性证明。

* ADMIN_2补战实际团灭（111.94秒/源未变），未计完成。新路线按正常玩法
  离仓、中心恢复PP、乘船六岛买全复药再回来；不设HP/等级/旗标。
  旧连续recovery-network-chain实际fail690.87秒/10战/0团灭，在夺回
  Sapphire后旧东箭头退出失败，不宣称网络完成。西箭头真实刹车(23,21)
  精确断言修正后，restock-exit-fixed已正常离仓，补给/交付仍待最终验收。

* 2026-10-10 第二干部撤离及网络交付分段network-fresh-boss实际pass/exit0，
  148.17秒/2战/0团灭，源未变。正常战斗/强化/药品、原版撤离、出仓海岸
  CUT、乘船一岛、Sapphire交付/LANETTE联络/网络完成；撤离及完成截图
  已查看。最终两项仓库撤离旗标、CAN_LINK_RS、HIDE_CERULEAN_CAVE_GUARD、
  HIDE_LORELEI均true，锦辉变量6，Sapphire0，Lv50活动水君/Route3。
  此为真实返仓存档的分段通过，不宣称联机已做或整游戏完成。
  town-seam-fixed此前真实护士恢复PP/HP、奖金购6瓶全复药（22366→4366），
  但原返仓单次方向输入不足整条箭头使其报告fail；阶段证据分开保留。
  已据真实地图与前向连接落点修正(0,12)通镇及(26,21)箭头入口，并保留
  原失败记录。最新six-to-network-final-chain已从真实SixIsland起点开启，
  单一Game按原版顺序完成第二干部/Gideon/交付，结果待读，不以分段替代。

* 2026-10-10 游走神兽原版差异修正：CreateBoxMon先Random32（低16位、
  高16位）再两次Random各拆三项IV；InitRoamer含初始位置共5次抽取，
  不再先六次独立IV再倒序性格字。固定LCG向量seed12345678验证得到
  personality80a16e37、IV[6,3,22,0,30,0]、Route7、末state633e15dc。
  原版pokemon.c SetBoxMonData(MON_DATA_IVS)非BUGFIX分支仅读*data：
  遇敌重建为[HP,Attack&7,0,0,0,0]；保存的Roamer全30位IV保持完整，
  不在初始化或保存时截断。携带HP/状态/性格/逃跑测试保留。
  定向13项pass/0fail（recreation-roamer-native-ivs-tests.log）；新增
  celio_approach实存档续跑入口只复用原生交付，不置剧情旗标。
  新全量app、Web编译及真实交付场景正在运行，最终证据待追加。
  先前网络分段的种类/剧情证明有效，但其旧IV/RNG不作为本修正证明；
  原six-to-network-final-chain进程保持运行旧二进制，不混淆新旧版本。

* 新代码真实celio_approach交付场景pass/exit0，8.26秒/0战/0团灭，
  源SHA7020e711f97c06725b45e4d6cf086a804107db076a5a9f1cc687b2f2070166e9
  未变，源roamer=None。原版所有交付文本及最终旗标通过，新存档水君
  Lv50active、IV[29,25,9,17,0,19]、personality3905698865、174HP、Route23。
  截图已查看；此为新初始化实际场景证据，不是遭遇截断的现场验证。
  现场遇敌截断由携带状态回归覆盖。证据recreation-roamer-native-celio-scene。
  新Web wasm编译exit0；同场景构建Linux/audio/debug-server成功并运行。
  全量app仍运行，连续六岛链仍运行旧二进制；未虚称这两项通过。

* 2026-10-10 游走IV/RNG修正后的全量app实际exit0：2236pass/0fail/11ignored，
  242.64秒，recreation-roamer-native-full-app.log。后续新增视线优先级
  回归尚未计入这个结果。原版ProcessPlayerFieldInput先检测训练家，
  再ON_FRAME、步进事件、A/START/SELECT；当前检测在玩家移动之后。
  同帧START回归已复现错误抢开菜单；仓库坐标触发回归正在细化真实
  前置（第一干部已败），不将前置错误当作生产缺陷证明。

* 2026-10-10 仓库第二干部自动触发缺口已定位并修复：地图与triggers.json
  均有Admin2Trigger且runnable，但run_coord_script没有仓库分支，导致
  正常经过(22..24,11)不运行转身/变量1，旧驱动A补战掩盖了缺口。
  新回归真实路径从(24,12)持续上行，第一干部已败；修前变量仍0并
  走到(24,9)，修后单独接入坐标脚本已自动转身/视线挑战并停(24,11)。
  所以未声称脚本接入后仍存在同一逃走缺陷。另独立Route3同帧START
  抢开菜单已fail证明检测优先级问题；将视线检测移至菜单/SELECT/
  交互/移动之前、已开启UI/消息保留callback，视线相关22pass/0fail。
  原版field_control_avatar.c:209先视线再后续field输入；ON_FRAME与
  其他回调的全帧顺序仍待ROM专项验证，不以此单测宣称全部一致。
  驱动补给前移到(24,12)，(24,11)必须自动胜利/撤离，不再按A补漏。
  正从旧连续跑真实warehouse_resupplied存档用新二进制验自动触发；
  新全量app/Web也已开始，结果待读。旧six-to-network进程保留原代码。

* 新版自动干部真实分段native-auto-admin-zero-default实际pass/exit0，
  88.31秒/1战/0团灭，源SHA31335e0df7181b2e6ed80fa62722c2ca87608b3b56d7a2eca5848a0a6a53880a
  未变。从真返仓(26,19)步行(24,12)后只按上，不A接战，原版坐标转身、
  视线/战斗、离场对白及两个撤离旗标全部通过，末(24,11)，截图已查看。
  初次驱动fail因省略未置变量的saved_var=None，与原版VarGet默认0
  不同；已按默认0读取，不写变量，原失败报告保留。
  新全量app当前仅发现golden_traces_hold失败：第9帧旧尾部检测先于
  新帧首检测1帧，后续视线/步进/开战随之移1帧。保存改前两基准，
  逐条差异manifest记录138条不变、smoke逐字节不变；原版输入前检测
  与新增同帧START/仓库回归支持此有意顺序修正。更新sight基准后
  golden单项exit0；未降低diff字段或忽略失败。首全量最终结果待读。
  原版全帧ROM测量仍待完成，不用自生成基准冒充ROM一致性证明。

* 旧版本连续six-to-network-final-chain实际pass/exit0，1331.74秒、
  12战、0团灭、源未变。单Game贯通Six→点之穴盲文/盗宝→五岛门/迷宫
  →真实中心/六岛商店补给→第二干部/Gideon→返一岛/锦辉交付，
  全协议/阶段文件及SHA保留，最终图已查看。该版本第二干部仍A补战，
  游走RNG仍旧，不把此完整路线当作新原版触发/IV证明。最新
  recreation-sapphire-native-auto-final-chain已从同一真实Six源启动，
  含自动触发、触发前补给、修正游走初始化，最终报告仍待完成。

* 自动干部修复首全量实际exit101：2237pass/1fail/11ignored，189.67秒；
  唯一失败已定位旧sight golden，更新后单项通过。首报告保留，当前
  recreation-warehouse-native-full-app-final重新跑全量以检验完整结果，
  不将失败全量称为通过。Web新编译exit0；自动干部实驱Linux/audio/
  debug-server已新构建运行。未提交、部署或改共享存档/checkpoint。

* 最新原生自动干部连续链首次启动实际exit143，进程表确认驱动/server
  均已终止，日志仅构建完成，无阶段/最终report；不是观察超时，不计
  通过。SIGTERM来源未确定，保留termination-audit.json。确认终止后
  以独立native-auto-final-chain-retry输出目录重跑同一只读Six源。
  全量final复查进程仍活跃；均需后续读取实际终态。

* 2026-10-10 自动干部/视线优先级最终全量实际pass/exit0：2238pass/0fail/
  11ignored，200.08秒，recreation-warehouse-native-full-app-final.log。
  前一轮仅旧golden失败的报告继续保留，不能替换或混称通过。

* 主输入验收接入m35_sapphire（原表末m34_ruby）：调用已实驱的冰瀑洞、
  正常出口/船到Six、点之穴失窃、仓库夺回、返一岛/交付；新增五个
  sub-boundaries m35a_icefall/b_six/c_stolen/d_recovered/e_celio。54段plan
  连续性、边界顺序、注册函数及Python编译/diff检查通过。
  Sapphire驱动拆return_to_celio与celio_handover以让主流程真正恢复
  最后边界，不复制剧情/置旗标。回调闭包绑定当前主实例的边界hooks，
  避免__main__与被导入playthrough模块的全局hooks分裂。
  从只读真实Celio存档直接调用主m35(resume=m35e_celio)实际pass/exit0，
  7.67秒/0战/0团灭，源未变，最终m35_sapphire登记；保留协议及截图，
  recreation-main-m35-celio-resume。此只证明主函数最后节点恢复，
  不是CLI/完整Ruby→m35端到端验收。其它节点/CLI仍需实际跑通。
  最新native-auto-final-chain-retry继续真实Six→Network，不修改在跑进程。

* 主CLI m35e_celio→m35_sapphire实际pass/exit0，7.8秒/0战/0团灭，
  reproduction recreation-main-m35-celio-cli。当前主函数在__main__下
  导入helpers也正确完成原版交付并登记m35；真实源复制到独立私有set，
  provenance记录原SHA，CLI后逐文件核实源未改。新增--keep-protocol
  只保留成功协议，默认仍保持旧清理行为；本CLI协议实际保留。
  _checkpoint_argv也记录此开关以支持后续manifest复现。
  主CLI m34_ruby→m35b_six真实前半段已启动，--write-set仅私有assets
  set写新a/b档，不写用户/旧共享set，最终报告待读。主CLI整Ruby→m35
  尚未完成；不以注册/最后一段替代完整主流程证据。

* 主CLI Ruby→Six首轮实际fail/exit1，184.8秒/1战/0团灭；真实Icefall/HM07/
  科拿撤离已完成，失败在m35a捕获：icefall_leg事先g.save后重复保存
  字节相同，sub-boundary捕获错误当作no-op。旧报告/协议保留。
  修正capture_checkpoint：与前一个归档内容不同即可接受已有保存，
  milestone的内容必须变化检查保留；新增存档map/x/y与实时场景一致
  检查，避免旧坐标存档混入。孤立捕获guard三项pass：已保存新内容
  接受、错误实时位置拒绝、与先前归档不变且未写拒绝；这是捕获器
  单独探针，不是游戏剧情证明。真实主CLI重跑capture-fixed正在运行。

* 新network_operational→cerulean_return阶段只从真实新初始化交付档
  开始：原版护士/离岛/船驶Vermilion；真实vermilion_return落点
  VermilionCity(23,32)，与native src/seagallop.c sSeag完全匹配。
  sail修正关都目的地直接城市，不假设不存在的VermilionCity_Harbor。
  当前正常地下通道/Route5返华蓝还在走，洞口实进入尚未验收。
  证据recreation-network-to-cerulean，未直接warp或改旗标。

* 继续原版创建随机数审计发现另一未修缺口（不计完成）：
  start_wild_battle先取额外seed再六项独立IV、最后nature/PID，Random32
  高/低顺序也反；native GenerateWildMon先nature目标/PID拒绝采样，
  CreateBoxMon随后两次Random拆IV。scripted_event_mon虽已创建却又被
  该尾部nature/PID覆盖，原版CreateScriptedWildMon实例应保持其性格。
  已定位game.rs start_wild_battle/prepare_scripted_event_mon，原版
  pokemon.c CreateMonWithNature/CreateBoxMon、wild_encounter.c GenerateWildMon。
  UNOWN原版letter依已选slot，当前chamber helper另抽letter；需一并
  审计真实slot传递，不声称当前野生创建随机数已完整复刻。

* 原生网络交付后正常回关都/华蓝实际pass/exit0：147.65秒、0战、0团灭、
  源未变，network_operational_to_cerulean_return；One护士、原生Vermilion
  船、Route6/地下通道/Route5/CUT、华蓝中心均正常输入，末City(22,19)。
  从该真实cerulean_return继续Nugget Bridge/河道SURF/洞口真实通行
  实驱已开始：recreation-cerulean-cave-native-entry，待读最终结果。
  只以旗标或城市返程不证明洞内进入；不直接warp/改旗标。
  Ruby→Six capture-fixed已真实产生m35a_icefall档，SHA前缀aa729f1ff8eb，
  科拿真实位置(13,15)；最终Six节点及退出报告仍待完成。

* 主CLI Ruby→Six capture-fixed实际pass/exit0：262.3秒/1战/0团灭，
  正常科拿剧情/洞穴出口/原生船，m35a/b归档成功，末Six(11,23)。
  private初始m34/m35e源SHA仍相同；新b档SHA9fc83522fbc1与早前
  standalone真实Six源逐字节一致。manifest含--keep-protocol。证据
  recreation-main-m35-ruby-to-six-capture-fixed，原失败不覆盖。
  主CLI从该真b档→m35全后半段已启动，另私有chain-checkpoints set，
  不覆盖此前用于交付前CLI验证的m35e导入源；末报告待完成。

* 实际华蓝河道入洞首跑fail/exit1，57.79秒/源未变：正常走Route24/
  SURF南渡到City(16,0)，导航(1,13)无路。只读真实两档地图观察发现
  City(9..11,2)等角落水面变墙；原版CeruleanCity/map.bin实际0x1123
  水面、碰撞0。定位：tile_source复用仅限合法步行接缝的
  resolve_connection，排除了原版FillSouthConnection虚拟padding角落。
  SaveMapView→MoveMapViewToBackup随后将缺失/边框字覆盖入新地图，
  真实水面断开，不能用驱动绕行/warp掩盖。
  增加resolve_connection_view按原版Fill*Connection矩形（offset7，
  width+15/height+14，南/北/西7、东8）取图，后连接覆盖前连接；
  仅tile_source/视窗采用此span，walk接缝resolve_connection保持。
  新河道相机跨界回归先fail（0x471≠0x1123）后pass，包含负坐标
  view角落正确/合法步行仍拒绝/虚拟范围外拒绝的数据回归。
  app连接10pass、data连接5pass；新全量app/data/Web与同真City源
  corner-fixed实冲浪入洞正在运行，待读结果。旧两条Six长跑仍保留
  启动时旧二进制，不以其通过声称本地图衔接修正被验过。

* 2026-10-10 新自动干部蓝宝石连续链实际pass：1367.03秒、12战、0团灭，
  Six真实源SHA9fc83522fbc1未变；原生自动Admin2、Gideon、Celio及修正
  游走初始化均随正常输入完成。证据recreation-sapphire-native-auto-final-chain-retry。
  此进程早于地图角落修正，不能证明该修正。
* 华蓝角落修正后从同一真实City档正常SURF/洞口warp实际pass：59.19秒、
  0战、0团灭、源未变，终点CeruleanCave_1F(33,21)，截图已查看。
  证据recreation-cerulean-cave-corner-fixed；仅证明入洞，未证明超梦捕获。
  新全量data417pass/0fail、Web编译exit0；app日志最终2239pass/0fail/
  11ignored、228.39秒。wrapper handle7091返回143，保留该终态与成功
  测试日志，不混称wrapper exit0。
* 主CLI Six→m35长跑handle17531实际SIGTERM/exit143，无最终report；
  系统进程表确认驱动/server已终止，途中记录c失窃及warehouse maze40。
  原因未知，保留原日志/协议/私有checkpoint，不计通过。

* 2026-10-10 野生创建随机数新修正：普通GenerateWildMon先Random()%25目标
  nature，随后Random32低16/高16拒绝采样PID，最后两个Random拆六项IV；
  不再额外抽seed和六次独立IV。Battle本地随机流仍独立，改用已生成PID
  初始化以避免虚增field创建draw；统一field/battle流仍未验收，不能称
  整体RNG逐帧与ROM一致。Tanoby UNOWN槽位传递仍待修，暂保留旧分支。
* CreateEnemyEventMon入战保持完整预创建mon，不再覆盖PID/OT/招式或抽
  nature。setwildbattle对照scrcmd.c/script_pokemon_util.c改为命令当场
  CreateMon（非targeted PID、player OT、2个packed IV word、可选held item），
  dowildbattle只使用该实例；CreateEventMon另设置fateful标记。
  新测试先实际2fail（PID对不上及事件PID被覆盖），修正后3pass：
  普通固定向量PID1644bec8/IV[26,3,15,29,20,16]/107draw/statec29d1e4a，
  已创建event零draw保持所有数据，实际PowerPlant脚本setwildbattle
  4draw/PID80a16e37/IV[6,3,22,0,30,0]且入战不再创建。
  证据recreation-wild-creation-before/after/scripted.log；新全量app/Web
  仍在运行。此前失败路径编辑命令因cwd错误未写文件，后绝对路径编辑
  及新编译回归已确认真实生效，不能使用误跑旧代码结果。
* 中断主CLI确认terminal后，仅复制真m35b到独立wild-fixed私有set重跑
  Six→m35；原始档及旧失败协议不覆盖。证据recreation-main-m35-wild-fixed-cli，
  新进程仍活跃，最终report待收。没有部署/提交。

* 野生创建修正首全量实际exit101：2240pass/2fail/11ignored，189.63秒；
  golden通过，两个失败为玩家招式音效观测测试，日志只见先手敌方动画。
  原低等级音效fixture未保证玩家先手且仅idle400帧，新生成stats/PID
  改变回合顺序。改为自然创建L50 CHARMANDER，并显式断言玩家speed
  大于新生成敌方；未改生产回合/动画/随机数规则，所有音效断言保留。
  两项定向实际pass/exit0，recreation-wild-creation-audio-fixtures.log。
  新最终全量recreation-wild-creation-full-app-final在跑，首失败报告保留。
  Web本轮编译已实际exit0、4.65秒，recreation-wild-creation-web.log。

* 2026-10-10 普通野生创建修正最终全量实际exit0：2242pass/0fail/11ignored，
  190.14秒，recreation-wild-creation-full-app-final.log；原音效fixture
  失败日志保留。本结果早于UNOWN/固定等级draw新修正。
* UNOWN原版GenerateWildMon读取已选择land槽位的sUnownLetterSlots，
  原复刻另均匀抽槽位，导致Monean?与Viapois!从原1%偏成1/12；新增
  roll_with_slot保留槽位，经pending_encounter_slot贯穿intro，正常land
  与Sweet Scent携带（Sweet Scent自身rate规则仍未在此修正）。
  Unown拒绝采样保留原版high word先、low word后，与普通Random32区别；
  PID生成后再两个packed IV word，无额外seed/六个IV/第二个slot draw。
  ChooseWildMonLevel按原版始终Random，包括min==max；陆地/水面/钓鱼/
  碎岩共用roll_level并处理反向min/max。
* 新稀有slot回归在真实导入地图的on_arrive+intro中先实际fail（形态A
  不等于?）；修正后app Unown五项pass、data全量418pass/0fail3.11秒，
  Web编译exit0/10秒。独立LCG向量seed2372：rate10/slotroll99/slot11，
  PID18951ecb、IV[31,18,3,28,16,26]、137draw、state6a1cc99c。此为
  runtime单测及原版算法独立重放，不替代ROM逐帧或连续七岛实驱证明。
  首测试编译因方法/Direction命名错误失败，保留before.log；真正修正前
  失败证据为before-compiled.log。新全量app recreation-unown-slot-full-app
  待收。debug/test手工注入无槽位UNOWN默认slot0，实际land携带原槽位。
* 新增真实cave entry→Mewtwo捕获端点：原存档已获得Silph MASTER_BALL1，
  未添球/添mon/warp或改剧情flag；迷宫与原版静态脚本均正常输入。
  recreation-cerulean-cave-mewtwo-native在跑，未计通过。原Seven长跑
  recreation-main-m35-wild-fixed-cli仍活跃，启动时旧二进制，不用其结果
  证明新Unown/等级draw规则。未提交/部署/改原始存档。

* Unown/固定等级draw新全量实际pass/exit0：2243pass/0fail/11ignored，
  199.39秒，recreation-unown-slot-full-app.log；Web10秒/data418pass均已
  接收终态。没有放宽golden检查，真实field slot11单测已通过。
* Mewtwo洞窟首实驱实际fail/exit1：40.87秒/1战/0团灭/源未变，已正常
  SURF并到2F(33,4)，失败为驱动指定楼梯南邻(5,7)实际墙；不能称游戏
  通行错误。原报告及2F图已查看/保留。新增ladder从实时网格/BFS/
  elevation与NPC占位选原生楼梯可达邻格，用真实SURF/方向输入进warp；
  同一只读entry源重跑ladder-fixed在跑，终态待收，不改原存档。

* Mewtwo ladder-fixed第二实驱实际fail/exit1：21.6秒/0战/0团灭/源未变；
  原2F东入口warp0是独立分区，指定西warp5没有BFS通路。保留失败。
  首路由观察误用g.grid(map_name)：helper忽略该参数，三个文件实际均1F，
  不作2F/B1F证据。另从真实2F checkpoint只读观察，assert map==2F，
  实际2F仅warp4(23,10)↔warp5(5,6)可通、68步；1F入口区域可达warp6
  (24,11)，其原版dest_warp4。改走1F24,11→2F23,10→5,6→1F2,4→
  B1F，route-fixed重跑在跑。此修正是驱动路线，不改游戏地图。

* route-fixed当前真实抵达2F(23,10)、1F西侧(2,4)、B1F(5,7)，并正常走
  地下层遇敌/战斗；末只读协议观察B1F(29,6)与MAGNETON55战斗，尚未
  超梦接近/捕获终态。两源SHA再次核实未变。主CLI仍活跃，已正常
  六岛购买补给后返回仓库捷径(26,19)，完整末report待收。
* 后续已确认另一未修差异：native wild_encounters.json water_mons/
  rock_smash_mons encounter_rates均[60,30,5,4,1]，ChooseWildMonIndex_WaterRock
  Random()%100按累计阈值；当前roll_water/roll_rock_smash均匀next(len)
  选槽（5槽各20%）。固定等级draw已修，不代表水面/碎岩槽概率已修。
  场景/战斗独立RNG流、Sweet Scent rate等仍待完整对照。

* 2026-10-10 主CLI m35b_six→m35_sapphire actualpass/exit0：1292.7秒、
  11战、0团灭，recreation-main-m35-wild-fixed-cli/first-clear-report.json。
  同一个Game正常走失窃、原生自动干部/仓库/补给/夺回/返一岛/Celio；
  c/d/e及最终m35均真实capture完成，协议成功保留。源与私有b导入SHA
  均不变。检查最终FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE/HIDE_FIVE_ISLAND_ROCKETS/
  HIDE_CERULEAN_CAVE_GUARD/SYS_CAN_LINK_WITH_RS全部true、SAPPHIRE0、Celio6，
  真实defeated_trainers含TEAM_ROCKET_ADMIN、TEAM_ROCKET_ADMIN_2、SCIENTIST_GIDEON。
  SUICUNE50active、PID1515527907、IV[17,29,17,27,29,8]、Route11，最终
  SHAa2bf51ca7ce97c189fb52449a5f70e27d3ba86a3d2e5c43322e9a5d22e574b1f。
  这与之前主CLI Ruby→Six通过组成两段边界恢复证据，仍不是同一Game
  全Ruby→交付或全游戏首通。进程早于Unown/固定等级/水面概率新修，
  不用其结果声称后续生成修正验收。
* 水面/碎岩槽概率新修：converter从原版wild_encounters.json导入两组
  [60,30,5,4,1]元数据；运行时各自读权重、Random()%100累计选槽，陆地
  复用同一weighted_slot但既有land权重不变。真正调用extract_wild_encounters
  输出到隔离目录，逐值比较124个maps及所有旧top-level keys完全相同，
  主资产仅增加两个元数据字段；证据recreation-water-rock-slot-extraction。
  新两向量先actual2fail（Golduck44/Graveler44而非Psyduck34/Geodude34），
  改后data全量421pass/0fail3.18秒，含100roll精确计数和阈值边界。
  seed205原算法rate23/slotroll31/slot0/level34，3draw/state2427e0eb。
  Web新编译exit0/12.20秒。新app全量recreation-water-rock-slots-full-app
  在跑；超梦route-fixed仍使用启动时旧二进制、不重启、不作新水面规则证明。

* 水面/碎岩权重新app全量actualpass/exit0：2243pass/0fail/11ignored，
  190.12秒，recreation-water-rock-slots-full-app.log。Data421pass及Web
  编译通过均已收终态，golden未放宽。新二进制从真实m35最终档只读
  开场观察/capture Celio交付后画面，截图已查看，源SHA保持不变；
  recreation-main-m35-final-observe只证明保存后的场景恢复/画面，不
  冒充新二进制重跑整七岛剧情。超梦实驱仍活跃，最新B1F(33,20)
  遇Kadabra58，尚未捕获终态。

* 2026-10-10 超梦route-fixed实际fail/exit1：835.98秒/19战/1团灭、源未变，
  已正常走到B1F，但无Repel的物理招式队伍在地下层连续野生战后团灭，
  未触发超梦。原报告/协议及阶段存档保留，不计捕获通过。
  新驱动以同一entry源先正常出洞/护士恢复PP/商店购买Repel再入洞。
  resupplied第一回返城fail/exit1，2.61秒/0战/0团灭：洞口河岸不能在
  City单地图内走至中心。改反向SURF到City16,0→原生北连接Route24→
  8,15上岸→桥南连接City→护士/商店，river-fixed新跑正在运行。
* SweetScentWildEncounter对照原版wild_encounter.c:464-505：有效header/
  land-water属性先TryStartRoamerEncounter，再TryGenerateWildMon flags0，
  无步行rate/entering/Repel测试，也无has_surf party门槛。新增generate_land/
  generate_water只消费槽位、等级；步行roll继续自己做原有rate后调用。
  先actualfail（Route1 seed0遭遇失败），修正后native_sweet_scent3pass：
  草地/水面必遇且无驱虫挡、无表0draw；游走优先成功只1draw且pending
  species/level为真实RAIKOU50；Tanoby稀有slot11经该入口保持为?形态。
  seed0两draw/stateac2115d3：Route1Rattata3、水面Psyduck40；roamer seed2
  一draw/stateeaf82b9a。首/后/roamer/slot四份日志保留。全量app/data/Web
  已启动，末报告待收。这里只修遭遇逻辑，Sweet Scent原版场景动画/
  fade/delay仍未在此项验收；全局field/battle随机流仍待完整对照。

* 新Sweet Scent Data全量actualexit0：421pass/0fail3.31秒；Webactualexit0
  11.01秒。App首次全量及Mewtwo resupply-river-fixed同时收到SIGTERM/
  exit143，进程表确认均终止、没有最终report/完整test结果；来源未知，
  不是观察超时，不计通过，分别保存termination-audit。
  原驱动最后只读协议实际City(23,9)，已逆向北连接Route24再上岸过桥
  回City，末日志提Route2412,18避视线重规划后fallback正常继续；未到
  护士/商店checkpoint。确认terminal后另retry输出重跑同一只读entry；
  App完整重跑另log。没有源存档/原checkpoint修改或失败覆盖。

* 2026-10-10 Sweet Scent app全量重跑实际exit0：2246pass/0fail/11ignored，212.08秒，
  assets/recreation-sweet-scent-full-app-retry.log；与Data421pass、Web编译exit0
  合并接受。首次SIGTERM记录仍保留，不覆盖、不计通过。
  超梦resupply-river-retry实际护士/商店checkpoint：Charizard80 HP221/221、
  PP35/30/15/35；money6126→1926、REPEL12，正常购买12×350，
  既有MASTER_BALL仍保留。已正常重新入洞并经2F/西侧1F到B1F；
  handle41254当前poll确认live，捕获终态待收，尚不计超梦通过。

* 超梦resupply-river-retry实际pass/exit0：521.11秒/3战/0团灭，
  report.source_unchanged=true。原生正常出洞返城、护士补PP、实际买12Repel，
  再进洞1F24,11→2F23,10→2F5,6→1F2,4→1F1,7→B1F5,7，
  B1F7,13对话触发原静态MEWTWO70，既有Silph MASTER_BALL消耗后进入PC；
  FOUGHT_MEWTWO=true、末REPEL8，源SHA2f351114…未变。最终档
  mewtwo_caught SHA92184aea27dc40e4357df432d08aacd7aab4b2efacbce4f88a31e0275f62bae0，
  PID3792669267、IV[9,29,21,27,2,24]、HP234，招式SWIFT/RECOVER/SAFEGUARD/PSYCHIC。
  approach/caught截图均查看，caught仍有原作没有的Mewtwo disintegrated HUD
  notice，列为实测发现待修，不宣称画面完全一致。此前fail/团灭/SIGTERM记录
  保留。此证据是洞口真实存档段落，不是从新游戏或从Celio一条完整连续证明。
* 主驱动新增m36_mewtwo及m36a_cerulean/m36b_cave两个边界：正常船/道路回城、
  原生Surf洞口、三层阶梯及大师球捕获；注册/order/segment/resume导入验证通过。
  首次检查误用partial_leg单参把from当until导致检查assert失败，改为实际
  二参调用并验证resume_boundary后通过；游戏段落实跑尚待启动，不以注册代替验收。

* 超梦实测截图发现并修正原作没有的HUD提示：原版CeruleanCave_B1F捕获分支
  setflag FOUGHT_MEWTWO/release/end，无disintegrated文本。新增真实开战/背包
  MASTER_BALL/捕获/回野外测试，修前实际fail（notice为invented文本），
  修后mewtwo两测试pass0.87秒；球消耗、70级个体入队、旗标及对象撤除均验。
  notice-before/after日志保留；完整app/Web检查已启动。
  m36主CLI已用真实m35最终档SHAa2bf51ca…复制到私有checkpoint集启动
  m35_sapphire→m36_mewtwo单Game正常输入验收，保留协议、边界及最终档；
  不修改原m35源档或scripts/playthrough-checkpoints，终态待收。
* 原版StandardWildEncounter审计定位另一个待修差异：步行land/water均
  rate成功后先TryStartRoamerEncounter，成功则以roamer level检查Repel，
  不生成普通槽位/等级。现on_arrive先生成普通Mon并以普通level检查Repel
  再试roamer，抽数与Repel选择均偏离；此次仅记录，尚未修正或验收。

* m36主CLI首跑实际exit1：Game构造三次native启动均已exit1，
  相对assets/.../play.json在native ROOT cwd下不存在，未开始剧情、无final
  report。startup-failure-audit.json保留，原m35与私有复制档字节一致。
  主CLI现将checkpoint和output在启动Game前resolve，避免save/trace路径跨cwd
  错配；path-fixed-cli仍用相对CLI参数实际已正常加载，handle47546 poll确认
  live。此修正为驱动路径，不是游戏剧情故障；最终连续段报告仍待收。
  Mewtwo notice修后Web check实际exit0/2.74秒；app全量handle80922仍live。

* Mewtwo notice修后app完整实际pass/exit0：2247pass/0fail/11ignored，
  188.66秒，assets/recreation-mewtwo-notice-full-app.log；Webcheck实际exit0
  已收，git diff --check通过。m36 path-fixed主CLI handle47546再次poll确认
  live，道路寻路遇Route24NPC视线约束后正常fallback继续；没有终态，不计
  Celio→超梦连续段通过。超梦洞口捕获另capture-acceptance.json以实际源SHA、
  PC个体70、大师球消耗及FOUGHT旗标核验接受，保留旧画面notice局限说明。

* 2026-10-10 普通步行游走神兽/驱虫/水面global-gate修正：原版
  StandardWildEncounter rate→TryStartRoamerEncounter→roamer level Repel；
  失败才生成普通slot/level。新test_step_rate分离gate/rate，on_arrive走
  roll_step_encounter保持该顺序；成功roamer pending写真实species/level且
  不抽普通槽。Repel共用原版first HP>0 && !egg，RockSmash同用。
  水面behavior不同也先global%100<60。新三runtime on_arrive测试修前
  before-gate-vector实际3fail（首版water seed1同样1draw失败不足区分，
  换独立有效seed236向量后复现），修后3pass/0.57秒。
  land seed1 rate95→roamer5144%4=0，仅2draw/state1418796c；water seed236
  rate22→roamer33840%4=0，仅2draw/state8430e6df。lead40可遇50，lead60
  阻挡并无普通fallback；水面entering seed236先global22后rate240失败。
  faint80/egg80后首有效2允许Pidgey3，3draw/state58f2fb6f。
  encounter rate modifiers/failure buff仍未实现，本次不宣称完整native随机
  时序。完整app/data/Web检查已启动；m36主CLI仍启动前二进制、不重启，
  其正常回城/洞口两边界已实际capture，不作为本项新规则证明。

* 新步行修正Data全量实际exit0：421pass/0fail3.21秒，Webcheck实际exit0
  11.61秒。App handle93237仍live，m36主CLI handle47546仍live。
  进一步原版wild_encounter.c审计明确本项向量的界限：DoWildEncounterRateDiceRoll
  使用独立WildEncounterRandom（ISO_RANDOMIZE2），不是全局Random；new_game.c
  以Random()一次seed。TryStandardWildEncounter还含HandleWildEncounterCooldown
  （初始步数/5%突破）、骑车80%、白/黑笛、Cleanse Tag、Stench/Illuminate及
  无Repel失败buff。现table base-rate仍用EncounterRng，未完整对齐这些。
  前条seed/state是当前port随机流下隔离的原版顺序回归证据，不是原版整个
  TryStandardWildEncounter或ROM帧级随机流证明。后续需完整实现/实测此差异，
  不以本次三项绿色覆盖更宽范围。

* 后续遇敌率实现的原版入口已明确：include/random.h ISO_RANDOMIZE2=
  RAND_MULT*state+12345（与全局Random加0x6073不同），SeedWildEncounterRng
  在ResetMenuAndMonGlobals由Random()播16bit种；RestartWildEncounterImmunitySteps
  调用ResetEncounterRateModifiers清buff/steps。这些尚未实装，此记录为下一
  项依据。m36主CLI正常返城实际购买Repel后再入洞，已在2F；重访m36b
  checkpoint保留第一次合法边界，不覆盖。同一进程继续，没有重启。

* 新步行规则app全量实际pass/exit0：2250pass/0fail/11ignored，202.23秒，
  assets/recreation-step-roamer-full-app.log。Data421pass、Webcheck exit0均
  已收终态，git diff --check通过，没有放宽golden。m36主CLI handle47546
  再次poll确认live，最新B1F27,17补Repel，尚未连续捕获终态；不计主段通过。

* 2026-10-10 主CLI m35_sapphire→m36_mewtwo同一Game实际pass/exit0：
  723.0秒/4战/0团灭。正常Celio终档→船/道路→City→Surf入洞→普通
  出洞护士/商店补给→再入洞三层→原静态MEWTWO70→既有大师球捕获。
  m36最终SHA89960a0d3737843035fd9a47a41cb72217271a25ba884442b71f82a2eb919e90；
  实际PC保留70级超梦、MASTER_BALL无、FOUGHT_MEWTWO真；原m35终档及
  私有起跑档均SHAa2bf51ca…不变。完整报告/协议与m36a/b/final保存。
  已用后续二进制只读恢复最终场景并查看caught.png，超梦对象撤除、无
  invented notice，source unchanged。恢复画面只证明恢复，不冒充新二进制
  全剧情重跑。m36实驱启动前版本，不证明后续roamer顺序/独立rate新改动；
  仍不是从新游戏全first-clear，也没有完成全部活动剧情。
* 新encounters/rate.rs实现WildEncounterState：独立ISO_RANDOMIZE2(+12345)、
  fixed-point冷却/突破率、骑车80%→buff→白黑笛→CleanseTag→特性→1600cap，
  失败无Repel wrapping u16累积/有Repel清零，reset仅buff/steps不reseed，
  缓存leading item/ability与原版相同。Data三个原版向量实际3pass：seed1
  首state41c67ea6/roll838失败、次967eb0e7/126成功；black/tag/Stench
  min32/break0、white/tag/Illuminate min2/break10；混合rate174、
  ignoreAbility348、buff wrap65530+21=15与cap。
  已接步行冷却/global gate/独立rate/roamer与普通Repel失败buff，碎岩
  independent rate(ignoreAbility)/普通slot，map/battle reset，新游戏入场
  播种一次，字段运行时不写save。旧native_step向量在新算法下fail记录
  保留；更新为分别核对两随机流的原版向量，新增冷却/失败/换图runtime
  测试，after app目标运行中；完整回归尚待启动，不宣称该机制已完全验收。

* 完整rate接入后的Data全量actualpass/exit0：424pass/0fail3.21秒；
  Webcheck actualexit0/34.48秒。App native_step四runtime目标actual4pass/
  0.57秒：冷却global/独立rate不串流、失败buff21、换图重置不reseeding、
  roamer以独立rate后仅global1draw、驱虫跳过faint/egg、水面global失败
  不消耗rate流。native_unown field向量改为独立rate0/global seed50
  首slot99/固定level/高word优先PID，独立Python重放得到PID9c4dbeef、
  IV[19,6,10,0,25,21]、336globaldraw/state5720d8a3；完整app将再验该项。
  App全量handle63534仍live，尚无终态；不得借旧2250pass认定新rate全量通过。
  m36主段capture-acceptance.json亦已归档真实起跑SHA/PC70/球消耗/旗标，
  proof范围含旧版本说明，goal保持active。

* rate新全量App首跑实际fail/exit101：2248pass/3fail/11ignored198.27秒，
  full-app.log保留；currents与waterfall实际被中途野生战打断，rock_smash
  fixture仅改变global流无法再得到quiet。原版FieldGetPlayerInput(:99,143-149)
  用MetatileBehavior_IsForcedMovementTile禁止tookStep/checkStandard，
  metatile_behavior.c:266-276列0x40..48/50..53/13/23/54..57。
  现on_arrive在这些tile仍更新滑动方向/地块传送，但不执行普通遇敌及
  field步数/Repel/毒/蛋等计数，calm endpoint恢复正常；是运行时修正，
  不以屏蔽野生战的fixture绕过。原水流路径目标修后初次actualpass；
  加强其全局draw/独立rate/步骤不变断言后currents/waterfall/rock目标复查
  正在运行。rock fixture now seeded independent ISO stream，原有两种
  encounter/quiet及真实脚本/战斗断言保留。完整再回归待目标终态。

* rate后的forced-tile修正目标actualexit0：currents1pass0.59秒（含
  forced期间field步骤/global RNG/独立rate均无消耗加强断言），waterfall
  1pass0.29秒，rock_smash2pass0.60秒。原完整失败及前/后日志均保留。
  新完整app retry、Web forced-fixed已启动，终态待收；没有重复已通过且
  行为未变的Data424检查，未提交/部署，也未改原存档。

* forced-fixed Web check actualexit0/5.89秒，app全量retry handle44420
  与新rate真实m36b洞口→m36捕获实驱handle35576均poll确认live；不重启。
  新实驱取已通过连续主段的真实m36b原档，私有copy并write-set保存后续
  证据，原m36 checkpoint集不改。首次准备误读map_name（实际save为map）
  导致Python KeyError、随后CLI缺起跑档preflight失败/exit1、未启动游戏；
  两份失败输出保留，修key后另空输出source-fixed-cli实际启动新binary。
  这些不是剧情通过/游戏故障；真正新rate捕获终态仍待收。

* 独立rate+forced-field修正后完整app retry actualpass/exit0：2251pass/
  0fail/11ignored201.02秒，assets/recreation-encounter-rate-full-app-retry.log；
  新native Unown稀有slot field vector亦实际pass，全量forced/current/waterfall/
  rock保留原断言。Data424pass、Webforced-fixed exit0均收终态。新rate实际
  m36b实驱handle35576仍live/正常出洞SURF返城，源原档保护，capture终态
  待收。此处只接受上述覆盖，原版全部global RNG统一、NPC/trainer时序、
  所有活动剧情及新游戏完整first-clear仍未被这些检查证明完成。

* 新独立rate/forced-field版真实m36b→m36主CLI实际pass/exit0：513.8秒/
  4战/0团灭；原m36b source-audit外部源SHA核验未变（write-set私有边界
  会随再次入洞另capture更新，并非外部源）。MEWTWO70实际保留PC、
  MASTER_BALL消耗、FOUGHT真，最终SHAcce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  全部输入协议/报告保留；不是从新游戏first-clear或全部剧情证明。
* 黑白笛真实Bag USE修前actualfail：WHITE_FLUTE active=false，日志
  recreation-encounter-flute-before.log。原item_use.c:582-613即时切换
  white/black mutually exclusive flags，不消费；Task ++data8>7才SE_GLASS_FLUTE
  并DisplayItemMessageInBag。Bag窗口原bag.c template5 (2,15)26x4。
  正在接该metadata fieldUseFunc路径（含无party也能使用），8frame task与
  既有Dialogue逐字/分页/结束PAUSE，正确Bag消息窗口；首次target待收。
  这里未实现item-use QuestLog记录（原FieldUseFunc首行会记录），仍列未验
  项，不宣称黑白笛的所有原作关联机制已完整完成。

* 黑白笛修正证据补记：首轮before/after的raw USE未重置ReadKeys，不能单独
  证明真实新按键进入使用处理。fresh-input与after-routing均实际fail/exit101，
  WHITE旗标仍false；根因既有classify_bag_use和StartMenu::item_needs_target
  两个入口都优先PARTY_MENU，而原metadata虽然为PARTY_MENU，其callback
  FieldUseFunc_BlackWhiteFlute直接运行Bag task，不打开party chooser。
  两个入口修正后actual目标pass/exit0/0.58秒，包含Black无party、互斥旗标、
  无消费、8frames音效、打印/分页/确认以及保存恢复rate504/168断言。
  环境可选截图首次因缺RenderConfig import编译失败（日志保留），补import
  后目标pass/0.68秒并生成4张真实FrameBuffer图。视检发现第一段实际换行
  被GameText当空白合并，改为原\n控制码，并加精确两行断言；该最新修正
  尚待capture及完整回归终态，不借先前green认定最新代码通过。
  新rate m36b→m36的capture-acceptance.json已补归档并再次直接核验报告pass、
  外部原档SHA、PC MEWTWO70、MASTER_BALL消耗和FOUGHT旗标。
  测试fixture物品/旗标仅证明笛子机制，不算剧情实驱；QuestLog used-item
  关联仍未实现，目标保持active，未提交/发布。

* 黑白笛换行修正后目标actualexit0：1pass/0fail/1.45秒，日志
  recreation-encounter-flute-line-fixed-frames.log。4张可选实际FrameBuffer图
  已生成，White/Black used首段复视确认两行与箭头，effect页确认lured/
  repelled；acceptance.json记录SHA与窄范围，不宣称ROM逐帧/逐像素匹配。
  最新Web actualexit0/2.86秒（line-fixed-web.log）；新完整App
  line-fixed-full-app.log handle66080已确认live，终态待收。
  先前full-app handle82941为换行修正前binary，单独保留，不等同最新验证。

* 黑白笛最新换行修正版本完整App终态actualpass/exit0：2252pass/0fail/
  11ignored226.12秒，assets/recreation-encounter-flute-line-fixed-full-app.log；
  Web最新2.86秒exit0，目标1pass及4张消息图均已收。修正前full亦2252pass/
  254.33秒，日志独立保留。acceptance.json记录最新完整测试和Web终态。
  接受本次Bag路由/互斥旗标/无消费/8frame音效/逐字分页/正确换行/保存后
  遇敌倍率修复；仍不接受QL_EVENT_USED_ITEM记录、ROM逐帧画面一致性或
  完整剧情验收。本次无需重复未修改Data层424项，未提交/部署；goal active。

* QuestLog缺口复核：当前game.rs没有SceneBank/ActionRecorder运行时所有者，
  相关special仍为空实现，SaveState亦无QuestLog场景保存字段；现有data/app
  组件及ROM格式测试不等于游戏已接入。黑白笛的USED_ITEM必须随完整
  场景记录/存档/回放接入推进，不能以单独追加摘要代替原版回忆功能。
* Sweet Scent运行时补齐中：原fldeff_sweetscent.c展示所选mon，再SE、
  排除玩家OAM palette的RGB(31,0,0) fade(delay4,0→8)，淡入结束后
  data0计数64，下一task call才roll；失败8→0再原EventScript_FailSweetScent。
  新Effect运行该时序，party→ShowMonAfter回调→SweetScent overlay；原失败
  script已按extract_object_scripts engine roots编译，只追加对应engine条目，
  无HUD替代消息。消息本来就在text/lines.json。
  原ObjectEventGraphicsInfo的152个paletteSlot已提取独立asset，可再生工具
  extract_object_palette_slots.py --check actualexit0。BG逐像素按fade BGbank，
  OBJ分层按OBJbank混色并保留原sprite/顶层遮挡，palette0排除，Surf blob
  单独仍染色。未用整屏滤镜后重画玩家的遮挡近似。
  native_sweet_scent目标actual5pass/exit0/0.44秒：原slot/roamer/rate绕过向量
  仍成立；新真实party输入证明展示/淡入/64计数前无RNG或field步骤消耗、
  输入锁定、玩家palette保色、进入战斗清除field视觉；失败还原后原script
  与原文。party其他fieldmove回归1pass/exit0/1.33秒。
  三张实际FrameBuffer normal/sweet-scent/failure已视检，源对齐而非ROM
  逐帧像素证据；全量App/Data/Web正运行，终态待收，不借前轮green。

* Sweet Scent代码复查补齐第二入口：run_field_effect原FLDEFF_SWEET_SCENT
  只start_show_mon(None)，没有遇敌任务回调；现party和field-effect入口共用
  该函数并指定ShowMonAfter::SweetScent。原失败ScriptContext_SetupScript
  替换旧context，现同样清旧run再执行原失败root。新增第2只ODDISH实际
  field-effect args1显示/回调/失败script测试；共享版本native目标6pass/
  exit0/0.97秒，源脚本与原文本真实存在，不用硬编码HUD句子替代。
  OBJ混色layer优化为一次draw复用透明buffer，不为每个sprite重分配，
  保持原composite次序。该最新版本完整App handle88547/共享Web95041
  正在跑；先前完整App56155为共享入口修正前binary，不能替代最新终态。
  Data424pass/0fail/6.94秒、前Web9.83秒均实际exit0；Data后未改变。
  证据acceptance.json区分源级/绘制验证与仍待ROM逐帧/天气palette验证。

* Sweet Scent共享入口/复用OBJ layer的最终完整App actualpass/exit0：
  2255pass/0fail/11ignored215.52秒，recreation-sweet-scent-shared-full-app.log。
  native6目标、party其他fieldmove回归、Data424pass/6.94秒和共享Web
  exit0/16.25秒均有终态。完整新binary的3张图SHA与已视检图逐一相同，
  acceptance.json收录最终检查结果；原失败engine root与临时native提取
  输出再次语义比对一致，palette slots工具 --check亦再验证152条。
  接受所选mon展示、声效、BG/OBJ独立淡入/回退、玩家palette排除与遮挡、
  64计数后遇敌、原室内失败脚本及两入口修复。未以此认定天气palette
  备份或ROM逐帧一致已完成，QuestLog运行时、新游戏连续完整first-clear、
  所有活动剧情验收仍待补。未提交/部署，目标保持active。

* QuestLog原生保存基础推进：USED_ITEM三u16 payload（black42/white43、NULL
  species/paramffff）及ScriptWriter RecordEventHeader合并逻辑；同id/actionIdx
  共享header，最多5payload，第6次移除最早，移位前仍按原版额外payload大小
  检查room，不能把满256字节时的第6次移位当作免费成功。失败pointer sticky。
  SavedScenes保存排序后的4×0x668原生字节，serde严格校验长度，不把事件
  改存摘要；Game持有SceneBank，to_save/load_save接该字段，空历史省略字段
  兼容旧JSON；普通Continue不恢复历史场景到当前游戏，新游戏在原
  ResetMenuAndMonGlobals初始化点清历史。
  Data QuestLog目标23pass/exit0；首App目标编译fail为原测试完整SaveState
  literal少新字段，补None后真实1pass/exit0/0.31秒；新游戏原流程加强
  历史清除断言1pass/exit0/0.45秒，失败日志保留。
  原ROM pallet_scene fixture注入是单元验证，7段保留最新4段、历史flags/
  objects/raw字节与used-item command可往返；不是实际Bag使用已产生
  QuestLog事件。运行时scene捕获/动作记录/事件发射/active录制Save cut/
  用户可见回放仍待接，不能据此认定黑白笛回忆关联或整个QuestLog完成。
  full Data36192/Web11978/App13249已实际启动，终态待收；goal active。

* QuestLog保存基础：full Data actual427pass/0fail/exit0/3.17秒，Web actual
  exit0/15.41秒。Linux实驱handle30516 actualexit0：原m36 final档保护SHA
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5未变；
  私有copy导入既有retail Pallet回忆fixture并通过原core Save命令实际落盘，
  完整6560个history字节保留，当前CeruleanCave_B1F与live flags/PC boxes
  均未被历史Pallet(3,0)覆盖。日志/trace/acceptance归档，Game finally close。
  这是导入历史的实际保存接口验证，不是自然游玩生成scene、实际黑白笛
  事件发射或用户可见原版回放证明。App完整13249仍live，终态待收。

* QuestLog保存基础最终完整App actualpass/exit0：2256pass/0fail/
  11ignored192.52秒，recreation-quest-log-persistence-full-app.log。
  Data427pass、Webexit0、Linux实际保存及目标检查均已收终态，综合
  acceptance.json归档。接受事件编码/原重复与溢出行为、原生history
  数据结构/排序/存档往返/旧档兼容/新游戏清除基础；未接受scene运行时
  捕获、自然事件发射、活跃录制Save cut、完整回放/所有剧情完成。
  当前字段不自动伪造新回忆事件，QuestLog余下接口继续推进；未提交/部署。

* QuestLog实时采集前置的模板所有者接入：BPRE rev0 SHA1校验后，从ROM
  gMapGroups/header/events提取425张地图1648条完整24字节原始ObjectEventTemplate，
  对照decomp逐条核验正常/clone记录全部非script字段，并核验script空值/ROM范围；
  另保存Continue原LoadSaveblockObjEventScripts读取的64个script words（含count后）。
  可再生extract_object_template_headers.py --check actualexit0，assets新增
  object_template_headers.json/object_movement_types.json；未重索引CodeGraph。
  Game现在持有64槽原生ObjectTemplates；普通入口仅覆盖header count前缀、保留
  原版尾槽，clone按目标raw模板复制并覆写身份/坐标/union重叠字段；真实脚本
  坐标/移动类型写入bank，SaveState完整1536字节兼容旧档，Continue只刷新script
  words，NPC重建读bank坐标和movement（不只依赖符号化override），压缩QuestLog
  templates直接读取实际bank。未知/合成地图不伪造header。
  初次定向Data失败为测试误认clone目标localId=1，ROM/decomp实际是7，按原数据
  修正断言后5pass；初次App命令因测试尚未写入而0匹配，未当验收。实际新目标
  首fail为测试误认重入Pallet后SignLady保留header(3,10)，真实OnTransition写
  (5,15)/FACE_UP，修正期望后actual1pass/0.45秒。失败/0匹配日志独立保留。
  初版完整App2257pass/0fail/11ignore194.11秒，Data428pass，Web19.34秒exit0；
  Linux真实m36档私有copy连续两次core Save/Continue验证1536字节非script字段
  保留/64script刷新、liveflags/PC不变、外部原档SHA不变，accepted scope单独归档。
  原版再战backup按当前map localId而非全局训练家表，先前推测native table排序
  是误解；运行时映射尚待后续scene owner接入。
* 模板脚本继续对齐：原ScrCmd_setobjectmovementtype只有SetObjEventTemplateMovementType，
  删除当前移植版立即改变liveNPC movement/facing的行为；编号0或超出当前map
  header count的写入也扫描完整64槽（含保留尾槽），VarGet u16到u8 truncation。
  新actual ScriptRun目标首fail揭示token_value把负数-10当0；现按native halfword
  解析signed literal后转换u16，再由坐标命令转s16。修正后actual1pass/0.31秒；
  原NewGameInitData ClearSav1清bank再载入无对象卧室，原intro完整测试加强尾槽
  清除断言。最终全量App22744/Data78894/Web4789及最新Linux70489已确认live，
  终态待收；此前测试不替代最新binary验收。
  当前仅模板bank/坐标与movement消费已接入；自然QuestLog场景捕获、全16对象
  live bitfields/高程/previous behavior、自然事件/动作/SaveCut/用户可见回放仍待接。
  clone完整运行时graphics/flag等字段消费、null-header script源读取的硬件行为
  仍未验收。未提交/部署，完整复刻目标active。

* 原生模板所有者/脚本修正最终完整App actualexit0：2258pass/0fail/11ignored
  198.81秒，recreation-native-templates-final-full-app.log。加强的intro/newgame、
  真实script write与raw bank/Save/Continue/respawn检查全部通过。最终Data
  428pass/0fail/6.33秒；Webexit0/15.76秒；最新Linux70489已actualexit0，最新
  binary在私有copy实际Continue/core Save保留1536字节及liveflags/PC，source
  SHA不变；初版2循环亦保留且验证64script words刷新。综合acceptance更新终态。
  接受本轮原生模板bank保存/切图/union/真实坐标movement写入与消费、0/尾槽
  查找、signed halfword解析及newgame清除修正。自然QuestLog场景及16对象完整
  live flags/高程等采集、事件/动作/SaveCut/回放仍未接入；clone graphics/flag
  完整消费与null-source硬件读仍未验收。未提交/部署，完整复刻goal active。

* QuestLog现场对象前置继续推进：对照原InitObjectEventStateFromTemplate确认clone
  在加载存档模板时先混合union，生成live对象时又从目标原始header读取normal
  字段/脚本/身份；不能把保存clone的targetLocalId当高程、target map当trainer。
  ObjectTemplates::for_spawn按这个二次解引用返回原target模板，只有坐标取当前
  保存的clone包装模板；wrapper movement override在live生成时被原版丢弃。
  Data原ROM headers驱动目标1pass/0.01秒，覆盖9个clone全部能解引用、原身份/
  script/nonmixed union/坐标以及clone movement override语义。
  Game spawn使用registry的目标事件绑定脚本/台词/item/flag符号，用native字段
  消费图形/坐标/移动类型/range/trainer属性/flag，live object_map/localId属于
  目标而非wrapper；TemplateIsObstacleAndWithinView克隆cut/smash抑制条件接入。
  原gRangedMovementTypes81项/42TRUE提取为object_ranged_movement.json，工具
  --check actualexit0。原版fresh live对象对ranged的零range补1，模板自身不改；
  真实资产仅OakLab local2及Viridian local6有一轴零range，新Game目标验证后者
  raw0x20/live(1,2)，随后改变rawgfx/range/flag也真实作用于spawn。actual1pass/
  0.18秒。clone实际Game目标初1pass/0.45秒；新增Route4守卫真实A输入执行
  CeruleanCity原台词、hideflag作用于clone，最终native_clone2pass/0.48秒。
  Route21→Pallet实际连接检查目标localId2只有一个active对象，不重复生成。
  全量Data76527 actual429pass/0fail/6.53秒，Web29912 actualexit0/19.14秒。
  Linux51492 actualexit0：私有m36 copy明确构造Route21边界fixture（不是正常
  旅行或fresh-game first-clear），真实Continue/core Save的field_objects中
  clone为PalletTown local2/slot1/initial(13,-3)/range(6,2)/fat_man/wander，
  flags/PC保持，真正m36外部源SHA不变；acceptance与trace归档。
  完整App44079已确认live，终态待收。源级及真实引擎证据不等于ROM CPU帧/
  像素对照。自然QuestLog recording/actions/events/SaveCut/playback及16槽
  完整live bitfields/高程/previous behavior仍待接。另新确认动态gfx初始化
  SetObjectEventDynamicGraphicsId与后续GetGraphicsInfo是两个独立resolve阶段，
  当前移植vars-chain仍缺前阶段；已明确下一修正点，不宣称所有动态图形一致。
  未提交/部署，完整复刻goal active。

* clone全量App44079终态actualexit101：2260pass/1fail/11ignore192.21秒；唯一失败
  the_cut_tree_in_front_is_the_one_that_falls旧测试把Route2(6,85)的ViridianCity
  localId8克隆树当作普通树，teleport到旁边后要求仍active，违背原
  TemplateIsObstacleAndWithinView。实现不回退；测试保留3棵未砍普通树的
  实际respawn检查，另核对该clone身份/home/近处inactive且flag未set，修订
  目标actual1pass/0.29秒。失败日志保留；最新完整App正在运行。此次之后仅
  cfg(test)验收改变，运行时/Data/Web/Linux binary不变，已有终态证据仍有效。

* clone/runtime template字段消费最终完整App97461 actualexit0：2261pass/0fail/
  11ignored188.40秒，recreation-clone-spawn-final-full-app.log。Data429pass/
  6.53秒、Webexit0/19.14秒、Linux边界fixture实际Continue/Save及目标均已
  收终态，综合acceptance.json更新。接受9个clone原target解引用、map/localId
  身份/脚本/台词/flag/range/图形、真实A守卫对话、连接不重复生成、近处障碍
  clone抑制、普通模板字段消费及fresh ranged零范围补1的修正。此前唯一失败
  的旧砍树测试已按原函数修订，原fail记录保留。未据此认定ROM CPU逐帧/
  像素、所有动态图形或完整QuestLog/剧情first-clear完成。下一明确源码缺口
  为动态graphics两阶段resolve和全16对象live状态采集；goal active，未提交/部署。

* 动态graphics live身份所有者接入：原InitObjectEventStateFromTemplate调用
  SetObjectEventDynamicGraphicsId把VarGet结果截断u8存入ObjectEvent.graphicsId；
  创建sprite独立GetObjectEventGraphicsInfo再单次resolve并对非法>=152 fallback16。
  Npc新增graphics_id:Option<u8>，fresh对象两阶段执行，FieldObjectSnapshot保存
  live ID与当前sprite_name分离；Continue恢复ID后只执行sprite阶段，旧快照缺ID
  保留旧sheet并保留None，不从名字伪造历史nativeID。shadow graphics info使用
  liveID（legacy仍按sheet fallback）。pre-init edge obstacle判定检查raw模板
  gfx95/96，不能提前resolve VAR指向cut再触发原本不存在的边缘障碍flag。
  actual目标首次1pass/0.33秒；扩展stage2截断及raw obstacle判定后最终1pass/
  0.32秒：TPL240→VAR0(497)→live241→VAR1(23)→woman；改VAR0=55与VAR1=283
  后Continue保持241/drawfatman，真正fresh再读VAR0→55/scientist；链到VAR2
  不递归，legacy保持旧woman并None。Data原save对象兼容测试增强raw241往返/
  字段缺失保留旧sheet，未改为新dummy test。
  full Data58633 actual429pass/0fail/5.96秒；Web99917 actualexit0/15.09秒。
  Linux31217 actualexit0：私有m36 copy明确构造Pallet动态图形fixture，并实际
  Continue/FrameBuffer/core Save三阶段验证241woman/241fatman/55scientist。
  三张240×160 PNG均已视检，左侧NPC发生对应外观变化、scene保持，trace/
  保存文件/acceptance含SHA；liveflags/PC保留、外部真m36档SHA未变。这不是
  自然剧情或ROM CPU逐帧/像素证明。完整App77007已确认live，终态待收。
  此次仅补live graphics ID，现场对象完整flag/elevation/previous behavior等
  与自然QuestLog recording/actions/events/SaveCut/playback仍待接。未提交/部署，
  完整复刻goal active。

* 原生对象高程状态层补齐（运行时接入仍待完成）：逐项对照原作
  event_object_movement.c:8346-8441/8721-8774、global.fieldmap.h:249-250。
  ObjectEvent.update_elevation保留完整36字节，只更新byte0x0B；当前或前一格
  elevation15阻止两个写入，当前0清低nibble但保留最近非零高程，其他值更新
  两项。ground callback包装另外处理FixedPriority，直接update不检查此flag；
  15阻止写入时仍由cached previousElevation设置OAM/subsprite优先级。
  新增对象到地图与对象到对象两个独立碰撞谓词：地图目标15是通配，对象15
  不是通配。3个新增测试覆盖跨0/15序列、fixedPriority两条路径、全部65536组
  old/map高程及其他字节保留、全部256碰撞组合和16项优先级表。
  目标10pass；完整Data实际exit0：432pass/0fail/3.11秒，证据
  assets/recreation-object-elevation-data.log。没有据此宣称Game高程/遮挡、
  ROM CPU像素、自然QuestLog已完成。当前Game Collide仍从脚下地图读高程，
  logicalNpc尚无cached elevation；seed_return_ground_effects仅草效果，需要
  按spawn/begin/finish trigger顺序接入所有现场对象并保存，还要处理Continue
  和固定优先级。overworld.c的两处直接update属联机对象，不应误接普通玩家。
  未提交/部署，完整复刻goal active。

* live graphics首轮完整App77007 actualexit101：2261pass/1fail/11ignored208.92秒。
  唯一失败field_shadow_small_object旧fixture只把receptionist的sprite_name改为
  item_ball，但对象live graphics ID仍为receptionist；此前借sheet名字代替
  NativeGetGraphicsInfo掩盖了状态不一致。对照ObjectEventSetGraphicsId原函数，
  fixture同时设置原ITEM_BALL ID，保持原16px height/+4影偏移/隐藏不结束而
  removal结束sprite-slot释放验收。修正目标actual1pass/0.30秒；失败完整log
  保留。之后只有cfg(test)fixture改动，Data/Web/实际Linux生产binary及已视检
  PNG代码不变；最终完整App已实际启动，终态待收。

* 动态graphics live ID最终完整App17387 actualexit0：2262pass/0fail/11ignored
  223.52秒，recreation-live-graphics-final-full-app.log。Data429pass/5.96秒、
  Webexit0/15.09秒、真实Linux三阶段FrameBuffer/Continue/core Save及目标均已
  收终态；三张已视检PNG、source原档SHA保护与raw241身份证据由综合acceptance
  收录。原阴影旧fixture不一致失败保留，更新fixture后原完整阴影验收通过。
  接受两阶段单次resolve/截断/非递归、liveID与sprite分离及保存、Continue
  不重初始化、legacy未知ID明确None、shadow按liveID、pre-init raw obstacle
  判定修正。没有据此认定完整liveObjectEvent或自然QuestLog/全剧情完成。
  flag/elevation/previous behavior等live状态与录制/回放仍待接；未提交/部署，
  完整复刻goal active。

* NPC现场高程接入实际移动/保存（仍非完整ObjectEvents owner）：Npc拥有可选
  FieldElevationSnapshot(current/previous/previous_coords/fixed_priority)。新对象
  从template高程初始化4bit字段；legacy缺字段保留None，非法nibble回退未知。
  普通AI拒绝与live currentElevation不匹配的目标格；普通步/脚本步/接近步与
  jump begin/halfway更新缓存。finish按原作UpdateMovementNormal/UpdateJumpAnim
  先ShiftStillObjectEventCoords，再执行ground elevation更新。Continue保留
  saved previousCoords，故步开始时15造成的缓存抑制和正常完成步后的更新
  区分开。快照优先读取object_movement_coords，修复far jump途中误存最终
  插值端点（应第一格，halfway才第二格）。fixedPriority缓存与保存保留，但
  movement set_fixed_priority动作及OAM/subsprite渲染接入仍待完成。
  最初目标exit101是fixture局部移动task未登记，快照读不到in-flight目的坐标；
  改用queue_script_movement/tick_movement_sprite_pass。后续核对原作发现
  finish前ShiftStill必须同步前一坐标，修正代码与测试预期，不以初版全绿
  代替source fidelity。原full10687虽2263pass/11ignored/238.41秒，但不作为
  最新代码验收。最终目标52859实际2pass/0fail/0.67秒，覆盖3→0→4→15→3的
  begin/finish区别、两次in-flight Save/Continue、live缓存AI碰撞、legacy未知；
  far jump begin/halfway/finish、第一格保存及Continue也验证。
  最终完整App87451实际exit0：2264pass/0fail/11ignored/195.84秒，
  assets/recreation-npc-elevation-full-app-current.log；Data47698实际exit0：
  432pass/0fail/8.18秒；Web13095实际exit0/34.06秒；Linux25988编译exit0/
  23.78秒（首次误写不存在的firered-cli包失败，已改用workspace firered-app）。
  Linux62385重新build debug-server(13.52秒)后实际Continue/core Save/FrameBuffer
  exit0：仅私有Pallet固定优先级高程fixture，saved current3,10，cache4/4、
  previous2,10/fixed true保留。PNG240x160已视检，原m36 SHA
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5未变；
  trace/private-save/acceptance在assets/recreation-npc-elevation-cli/。
  这不是自然旅程、ROM CPU逐帧或像素等价证明。玩家/摄像机缓存、方向/位置
  重置的完整callback接入、渲染高程优先级、全16槽原生flag/state以及自然
  QuestLog录制/事件/SaveCut/回放仍待完成。未提交/部署，完整复刻goal active。

* 摄像机高程现场接入：对照field_specials.c:318-323及
  SpawnSpecialObjectEventParameterized，camera出生template elevation=3（玩家
  InitPlayerAvatar使用0，二者不能混用）。CameraEventState与CameraObjectSnapshot
  增加可选高程cache/previousCoords/fixedPriority；legacy保持None，非法nibble
  回退未知。ground_spawn_pending是重建sprite的瞬态，出生和Continue均重新
  触发，不序列化。不可见camera也执行spawn地面高程回调；实际world更新条件
  纳入待出生camera，修正只在有movement/dust时运行sprite pass而漏掉静止
  camera的情况。普通camera walk begin/finish、Face的ShiftStill、jump begin/
  halfway/finish按native坐标更新缓存；共用halfway helper接入时去掉原camera
  分支重复递增，保证far jump第二格只前进一次。Continue保留高程和前格，
  active各map-local camera独立保存，仍不恢复旧held task/跟随状态。
  初compile filter multiple_camera实际0 tests，仅作为编译，不算回归；新目标
  使用实际queue/sprite task路径，出生检查改为idle_frames推进真实Game帧。
  最终目标69703实际exit0：1pass/0fail/0.78秒；覆盖出生3→map0/cache0,3、
  walk4、far jump中途15/保存第一格、Continue、半程仅shift一次、完成步3、
  legacy未知。初完整52498虽2265pass/11ignored/255.75秒，属于world出生调度
  修正前，不作为最新代码验收。最终App49356实际exit0：2265pass/0fail/
  11ignored/223.41秒，assets/recreation-camera-elevation-full-app-current.log。
  Data96370实际exit0：432pass/0fail/7.55秒；最新Web71171实际exit0/4.86秒。
  Linux22185重新build当前debug-server(34.32秒)后，实际Continue/core Save/
  capture exit0：私有Pallet fixedPriority camera fixture，slot3/current3,10、
  cache4/4/previous2,10/fixed true仍保存。240x160 PNG已视检，trace/save/
  acceptance在assets/recreation-camera-elevation-cli/，原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  仅source及显式fixture验证，没有自然剧情、ROM CPU逐帧或像素等价声明。
  玩家cached elevation、地图连接/方向位置重置的完整原生callback、OAM/
  subsprite高程渲染、全16槽flag/state以及自然QuestLog录制/事件/SaveCut/
  playback仍待完成；camera出生坐标来源也需与gSaveBlock1.pos继续审计。
  未提交/部署，完整复刻goal active。

* 玩家高程cache与连接前格接入：依据InitPlayerAvatar template elevation=0、
  ObjectEventUpdateElevation/IsElevationMismatchAt及UpdateObjectEventCoordsForCameraUpdate。
  Game与AuxiliaryObjectSnapshot保存可选player_elevation；新对象从0初始化、
  地面pass更新，Continue保留cache/previousCoords/fixedPriority，legacy缺字段
  保持None并明确沿用旧map-based碰撞fallback。实际player Collide使用live
  cached currentElevation；普通步begin/finish、脚本步、jump begin/halfway/
  finish保存更新。saved_player_position优先native movement_coords，修复
  far jump途中把最终lerp落点当currentCoord。连接同时平移玩家/NPC/camera
  的previousCoords，cache值不重初始化。FaceDirection专门ShiftStill而不
  立即更新高程，WalkInPlace/SetObjectEventDirection保留原语义；新测试证明
  Face后保存→Continue的地面spawn更新区别。
  摄像机出生来源审计：field_specials.c用gSaveBlock1.pos，而fieldmap.c
  CameraMove会随跟随镜头更新pos，不能把它直接改成固定player坐标。
  object_view_center已有逻辑来源依据，切换followed sprite后保留像素/格偏移
  的完整相机pos仍未证明，不能据此认定原生camera完整。
  初编辑计数断言及Collide逗号编译错误已修正并保留log；首次player目标在
  另一held movement尚登记时排第二个jump被正确拒绝，改为独立Game fixture。
  初完整20545 actualexit101：2266pass/1fail/11ignored/239.44秒；Face加入后
  18669 actualexit101：2266pass/1fail/11ignored/210.01秒。相同失败为旧多camera
  connection整体AuxiliaryObjectSnapshot往返，player cache0→Continue3。
  根因旧map范围外直接读边框值，漏掉原生虚拟grid的connected map padding。
  修正field_elevation_at复用SaveMapView的backup cell/tile_source/UNDEFINED
  规则，而非删改原往返断言；原失败目标84866 actual1pass/0.47秒，当前玩家
  目标actual1pass/0.61秒。连接三个owner前格平移目标actual1pass/0.17秒。
  最终完整App58198 actualexit0：2267pass/0fail/11ignored/189.66秒，
  assets/recreation-player-elevation-full-app-final.log；Data65132 actualexit0：
  432pass/0fail/3.21秒；最终Web9436 actualexit0/4.78秒。
  Linux62091重新build当前debug-server(21.57秒)后实际Continue/core Save/
  capture exit0：私有Pallet fixedPriority player fixture，pos8,10/cache4/4/
  previous7,10/fixed true保留，240x160 PNG已视检；trace/save/acceptance在
  assets/recreation-player-elevation-cli/。原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  不据此宣称自然通关或ROM CPU逐帧/像素等价。NPC/camera范围外高程还需统一
  virtual-grid读取；setobjectxy等reposition/完整callback时序、对象间兼容高程
  碰撞与previous占位、OAM/subsprite渲染、全16槽flag/state、自然QuestLog
  录制/actions/events/SaveCut/playback及全剧情连续验收仍待完成。
  未提交/部署，完整复刻goal active。

* 所有现场owner统一虚拟grid高程：virtual_grid_elevation复用SaveMapView读取规则，
  本图/已保存padding优先，再resolve_connection_view读取相邻地图，未定义格
  保持MAPGRID_UNDEFINED。Npc/CameraEventState全部ground更新调用，包括spawn/
  Continue、walk begin/finish、approach、jump begin/halfway/finish及普通NPC的
  elevation拒绝，都接同一map/events/registry读取路径；玩家也复用同一函数。
  对照fieldmap.c:347-356确认MAPGRID_UNDEFINED=0x03ff返回0，不是15；修正
  上轮helper注释，原mask结果本就为0，无需改变此运行语义。真正elevation15
  仍抑制两项cache写入。目标94978 actualexit0：2pass/0fail/0.47秒，验证
  Pallet北侧neighbor Route1 elevation3、saved15/undefined覆盖neighbor优先、
  undefined0、NPC/camera实际queued walk越出本图begin/finish/Save/Continue。
  首完整75791实际exit143（终止信号），没有完成报告/没有已报告assert失败；
  pgrep确认已无该测试进程后重新运行，保留中断log，原因未证实。最终完整
  App25493 actualexit0：2269pass/0fail/11ignored/185.83秒，
  assets/recreation-shared-grid-elevation-full-app-final.log。Web65946 actual
  exit0/4.33秒。此轮仅改Game，Data源码未变，沿用上一轮432pass/0fail/3.21秒
  证据，不把未重跑的Data称为此轮新验证。
  Linux41472重建当前debug-server(21.19秒)后actual exit0：私有boundary fixture
  NPC(local1)/camera(slot3)均在Pallet(12,-1)，输入cache0/3、previous12,0；
  Continue实际从Route1读取3/3，core Save保留越界坐标/previous/fixed false。
  此case不依赖fixedPriority掩盖读取，旧NPC/camera local-border路径会保留0而
  不满足断言。240x160 PNG已视检，trace/save/acceptance位于
  assets/recreation-shared-grid-elevation-cli/。原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  这是显式边界fixture和source规则验证，不是自然完整旅程或ROM CPU像素证明。
  尚待对象间兼容高程/previous占位碰撞、reposition/全部callback与flags、
  相机保留偏移/OAM/subsprite渲染及自然QuestLog录制/事件/SaveCut/回放、
  全剧情连续通关验收。未提交/部署，完整复刻goal active。


### 2026-10-10 原作对象碰撞：逻辑双格占位与高程兼容

- 依据原作 `event_object_movement.c:4898` 的 `DoesObjectCollideWithObjectAt` 和 `AreElevationsCompatible`：检查所有活动对象，排除自身；当前格和前一格都占位，隐形对象/相机对象也参与；仅高程 0 通配，15 不通配。
- 当前四处玩家运行时碰撞入口读取 16 个物理槽的对象快照；普通 NPC AI 共用规则，并在每个对象起步/结束后更新本帧占位，防止后处理对象进入已预约的目标格。脚本/跳跃使用已有逻辑坐标，普通 NPC 行走也维护该坐标；跨地图同步平移当前/前一格坐标。旧存档缺少高程历史仍保守保留占位；静态路径规划视图保留既有桥接，不作为运行时原作规则验收。
- 三项专项测试通过（`assets/recreation-object-collision-target-v3.log`）：实际玩家移动的同高程/不同高程/0/15/隐形/非活动 NPC 与相机；真实队列脚本行走双格占位至完成；同一帧两个普通 NPC 争用同一目标格。已有跨地图三类对象测试扩展检查逻辑坐标银行平移。
- Web wasm 检查通过（6.74s）。当前源码构建 Linux debug-server，通过私有固定对象存档 Continue→方向输入→核心 Save→capture，分别验证高程3阻挡、高程4可进入、高程0隐形 NPC 阻挡，三张 240×160 PNG 已查看；原 m36 存档 SHA256 仍为 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。证据 `assets/recreation-object-collision-cli/acceptance.json`。仅专项私有状态，不宣称自然剧情或 ROM 像素一致。
- 首次专项编译两次暴露夹具错误（冻结字段名及元组类型），已修正，原失败日志保留。首轮 Linux 驱动只输入一次方向、仅完成转身，不能证明通行；保留原 trace/log，第二次明确再输入后全部通过，地图 grid 证实目标可行走，未为驱动问题改运行时规则。
- 完整 app 首轮收到终止信号 exit143，没有汇总，原因未知，不算通过；确认进程已终止后以 8 测试线程重跑（不跳测试），结果待补。数据层源码本轮未改，先前432项证据复用，不宣称本轮重新运行。
- 尚未完成物理槽调度/RNG全局顺序、OAM/subsprite渲染优先级、完整原始对象状态及重定位回调、自然 Quest Log 录制/回放、从新游戏覆盖全部剧情的连续验收。无提交或正式网页部署。


补充验收：降低并发后的完整 app 测试已终止并 exit0：`test result: ok. 2272 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 203.56s`（`assets/recreation-object-collision-full-app-final.log`），包含本轮新增三项及扩展跨地图测试；不再有运行中的测试任务。首轮 exit143 仍保留且原因未证明。


### 2026-10-10 高程渲染：OBJ 优先级与现场效果排序

- 按原作 `event_object_movement.c:8364-8429` 接入 previousElevation→priority(0/1/2) 与 subpriority 基数(0/83/115)，不再把所有对象按 priority2 排序；当前高程0或15时仍使用缓存的前一高程。最终排序使用 `sprite.c` 的 priority/subpriority、OAM y（8位回绕，>=160减256）及真实精灵槽号；NPC inactive 不参与绘制。历史同键稳定排序仍未补。
- 草叶记录出生时的 previousElevation，priority固定2；尘土记录出生时主人高程/priority（Strength按原作 boulder 的字段，跳草 priority2）；影子在既有物理槽回调前后采样中复制主人 priority。草叶 handoff 按活动物理对象顺序检查，包含隐形对象/相机，并按实际 graphics height 算中心与边界。
- 三项最新专项测试通过（`assets/recreation-elevation-render-target-current.log`）：不同 current/previous 的真正共享像素前后绘制检查；草叶出生高程保留与影子 callback priority1→0；尘土分配失败不修改同格已有效果。此前三项 field_sprite 生命周期测试也通过。首次新增测试编译失败为夹具 RenderConfig 未限定命名空间；第一次影子夹具在草地被原作抑制机制移除，改为独立普通地面夹具，未修改抑制规则，失败日志均保留。
- 最终源码 Web wasm 检查 exit0，2.25s。当前 Linux debug-server 已重新构建，私有存档给出合法保存视图高程0与缓存前一高程3/4/13（fixedPriority=false），实际 Continue/核心Save/capture 保留这些值，三张240×160图已查看：3为玩家在前，4/13为NPC在前。证据 `assets/recreation-elevation-render-cli/acceptance.json`，没有自然剧情或ROM逐帧像素声明。m36原始存档SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 尘土创建参数在分配前传入，避免分配失败时以 last_mut 修改另一只旧效果。该最后修正前完整 app 为2274通过/0失败/11忽略（211.29s），保留日志 `assets/recreation-elevation-render-full-app.log`；最终源码完整回归另起于 `assets/recreation-elevation-render-full-app-final.log`，结果待补。本轮数据层源码未改，复用既有432项证据，不宣称重新运行。
- 未完成背景/subsprite分层、fixedPriority独立精灵priority及冻结subpriority保存、历史同键排序、完整物理槽调度/RNG；完整剧情/自然Quest Log仍未验收。无提交或部署。


最终源码补充验收：完整 app 已 exit0，`test result: ok. 2275 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 203.02s`（`assets/recreation-elevation-render-full-app-final.log`），含尘土分配失败防护及本轮三项新增测试。Web最终检查和当前Linux重建运行验证也均exit0；所有本轮运行任务已结束，未提交/部署。


### 2026-10-10 固定优先级：独立瞬态精灵值与脚本命令

- 原作 `SetObjectSubpriority` (`event_object_movement.c:2089`) 设置 ObjectEvent.fixedPriority 并只写 sprite.subpriority；`ResetObjectSubpriority`(:2104) 只清标记、置地面移动触发，命令执行时不写精灵排序值。`ScrCmd_setobjectsubpriority` (`scrcmd.c:1122`) 的输入 byte+83 再截断u8，宏参数为localId/map/subpriority。Continue 按对象保存的固定标记重建精灵，OAM回到模板priority2、subpriority按缓存previousElevation及创建时坐标重算，不保存旧sprite值。
- 增加按16个物理槽持有的瞬态固定精灵priority/subpriority：移动及相机平移不再重新计算固定值；释放、重新分配、Return-to-field/Continue清理并初始化。尘土/影子/角色排序均读取这份固定值。接入 setobjectsubpriority/resetobjectsubpriority 的真实脚本dispatch、map/localId定位及byte溢出；Reset保留已有精灵值到下次sprite回调，排入stationary ground trigger再恢复高度排序。
- 两项专项通过：真实脚本设置250→sub77且保留priority1，队列真实走格/相机变化保持77，Save→Continue固定标记保留但priority2/customsub不保留；Reset通过真实dispatch检查命令时仍sub93/priority1、随后callback重采样Pallet height3并恢复priority2/自动sub，异地图对象不误改。首次Reset测试用run_stmt_stub已推进四帧，因此pending已执行，改为仅dispatch一条命令检查命令与回调间状态，未削弱运行时规则。原失败 `assets/recreation-fixed-priority-reset-target.log` 保留。
- Web wasm exit0，5.01s。当前源码 Linux debug-server 已重建；显式私有fixedPriority保存视图0/previous4状态，普通NPC横向行走从(9,10)逻辑到(10,10)，核心Save→Continue仍(current0,previous4,fixed=true)，两张240×160图已查看。证据 `assets/recreation-fixed-priority-cli/acceptance.json`；该CLI不直接暴露瞬态sprite字段，瞬态值证据由真实dispatch/移动/Save/Continue专项测试提供，不宣称自然剧情或ROM逐帧像素一致。m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 首轮CLI向下走8帧未启动，保留原log/trace，不断言已移动；改用可行走横向列并有界检查实际像素位置开始变化后验证，未为夹具修改AI。Continue初始延迟和完整物理回调调度仍待原作核对。完整app正在8线程回归，结果待补；数据层本轮未修改，复用此前432项，不宣称重跑。
- fixedPriority数据层缺失的旧存档在首次显式新优先级动作时才由当前grid建立live cache，无法恢复缺失的历史。完整原始ObjectEvent flags保存/触发时点仍未连接，因此Reset pending的逐时点存档原作一致性不作完成声明。
- 尚缺 movement set_fixed_priority/clear_fixed_priority提取及动作、Buried priority3/特殊精灵操作、创建camera偏移精确对齐、历史同键排序、背景/subsprite分层、完整物理调度/RNG、自然Quest Log与完整新游戏剧情验收。未提交/部署。


最终验收补充：完整app已exit0：`test result: ok. 2277 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 224.50s`（`assets/recreation-fixed-priority-full-app.log`）。本轮所有任务均已结束，最终源码Web检查及Linux重建/真实行走/Save/Continue/capture也已exit0。无提交或部署。


### 2026-10-10 固定优先级 movement 宏：提取→解析→held action

- 按原作 `asm/macros/movement.inc:113-114` 和 `MovementAction_Set/ClearFixedPriority_Step0` (`event_object_movement.c:7191-7203`) 接入两个动作：只写 fixedPriority 标记，Step0→Finish 同回调完成，不自带等待或地面触发。提取器从unsupported移出两宏，Instruction解析为FixedPriority(bool)，held executor在player/NPC/camera分支共用执行。
- Clear动作与ScrCmd_resetobjectsubpriority不同：清标记后，该回调的ObjectEventUpdateSubpriority恢复自动subpriority，但保留已有sprite OAM priority直到实际OnSpawn/Begin/Finish地面触发。固定sprite缓存现在允许这一非固定过渡状态；补齐玩家、NPC普通AI/脚本完成/Trainer approach、相机OnSpawn/步进、跳跃开始/中点、Return-to-field等地面更新后释放旧OAM值。Reset仍保留命令时旧sub至pending callback，不变成movement Clear的语义。
- 两项真实队列专项通过（`assets/recreation-priority-movement-target.log`）：三类对象Clear→Delay→Walk均不产生Reset地面触发，previous4保持且既有OAM3不被强制改写、sub自动更新；真实步进地面高度3后priority2。另一个Set→Walk→Clear→Delay验证移动中冻结sub及previous4、Clear不主动重采样；OAM3为显式瞬态夹具值，不宣称实现原作Buried回调。
- 原作故事文件没有引用这两个宏，只有宏定义。因此没有新增自然剧情序列或更改movements.json；提取完整校验仍匹配152 common/614 map labels，资源SHA256 ea9d6de675c5502fcc54a86c7d1d794e64aa6791d236528fc0aa4f07e48c8b4b。file-local macro fixture验证freeze/walk/clear/step_end全部保留，证据 `assets/recreation-priority-movement-extraction/acceptance.json`，未丢掉半条序列。
- 本轮数据层重新运行432项通过（5.01s），Web wasm检查exit0（14.98s）。Linux当前源码重新构建后复跑普通fixed NPC真实走格→核心Save→Continue→capture，两张240×160图已查看，证据复制到独立 `assets/recreation-priority-movement-cli/`，日志 `assets/recreation-priority-movement-linux.log`。新动作本身由真实held队列专项验证，CLI不冒称自然剧情调用；原m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 完整app正在8线程回归，结果待补。仍欠Buried实际回调/priority3及subsprite ignore、BG/subsprite分层、完整raw ObjectEvent flags触发保存/物理调度/RNG、创建camera offset和历史同键排序、自然Quest Log及从新游戏覆盖全部剧情连续验收。未提交或部署。


最终验收补充：完整app已exit0：`test result: ok. 2279 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 207.31s`（`assets/recreation-priority-movement-full-app.log`）。本轮全部任务已结束，数据432/Web/Linux均通过，无提交/部署。


### 2026-10-10 原作 BG 三层合成与 OBJ 同优先级胜出

- 核对 `field_camera.c:242` DrawMetatile 与 `overworld.c:1299-1349`：原作 buffer2 绑定 BG1(priority1)，buffer1 绑定 BG2(priority2)，buffer3 绑定 BG3(priority3)。NORMAL 分别 upper/lower/0x3014，COVERED 为 tile0/upper/lower，SPLIT 为 upper/tile0/lower。数据层新增 bg_entries，保留原始 tile entry 与 palette/flip，而不是把空层直接假设为 RGBA 空白。
- 普通现场绘制现在分别生成三个背景平面，先按现有 OAM 顺序决定前方 OBJ 像素，再与最近的非透明 BG 比较 priority；同优先级 OBJ 胜出。门动画接入 BG2。Slice HBlank 分支与 debug overlay_top=false 继续走已有路径，本轮不宣称修复 Slice 寄存器。已有配色、Sweet Scent、UI/暗场/淡入淡出沿用。
- 实际 Pallet 树冠共享像素专项验证：previous3 的 OBJ2 被 BG1 遮挡，previous4 的 OBJ1 胜出；找到真实位置(0,1)，不是仅检查排序数字。数据完整433项通过(3.42s)，首版完整app2280通过/0失败/11忽略(218.88s)，日志 assets/recreation-native-bg-full-data.log 与 recreation-native-bg-full-app.log。
- 减少合成无效扫描：普通 NPC 使用实际 sheet 尺寸/lift、浮点坐标 round 与 jump_z，Deoxys 三角使用原特殊32x32范围，草叶16x16、尘土16x8、影子使用实际 mask；清理上一精灵写入区域，仅扫描当前区域。玩家包含独立冲浪 blob 和招式动画，仍保留整屏范围防止漏绘。新增全屏扫描参考对照，分别比较最终 RGBA 与胜出 OBJ priority，覆盖两地图、NPC跳跃/特殊三角、草叶/两种尘土/影子、部分越界/全越界相机和 Sweet Scent。首轮两个专项通过(0.94s)；随后将 Sweet Scent 夹具推进至实际红色淡入，最终完整app回归正在运行，结果待补。
- 最终 Web wasm exit0(12.88s)。当前 Linux debug-server 重新构建(18.97s)，私有保存视图 current0/previous3或4 的 Continue→核心Save→capture exit0，两PNG与优化前 SHA256 完全相同，且均已查看优化前画面；证据 assets/recreation-native-bg-bounded-cli/acceptance.json。m36存档 SHA256 仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。capture耗时包含PNG/通信，不作为FPS验收。
- 此轮仅对齐普通地面 uniform subsprite1/2；long-grass/special分段 subsprite priority、Buried priority3/ignore mode、额外效果如Deoxys碎片的BG比较仍待补。原作地图没有引用MOVEMENT_TYPE_BURIED，不能把宏存在当作恢复自然剧情。完整对象flags/调度/RNG、Quest Log自然录制/回放与全部新游戏剧情连续验收仍未完成。未提交/部署，完整复刻goal保持active。


审计更正：继续沿用长草函数名前先核对火红行为实现，`metatile_behavior.c:440` 的 MetatileBehavior_IsLongGrass 始终返回 FALSE；因此原作火红不会自然进入上面所述 long-grass subsprite4/5 分支。这不是当前火红剧情复刻的已证明缺口，不以补通用长草机制作为下一优先任务。未支持的通用分段表仍保留技术边界，但需逐项证明原作可达再决定补齐；Buried地图无引用同理。


最终验收补充：完整app最终源码已exit0，2281 passed / 0 failed / 11 ignored，213.03s（assets/recreation-native-bg-full-app-final.log），包含推进至实际红色淡入后的全屏扫描参考对照测试。最终Web与Linux也均exit0，433项数据测试通过；本轮运行任务全部结束。未提交或部署，完整复刻仍未达到全剧情连续验收。


### 2026-10-10 Quest Log 录制场景生命周期与事件溢出指针

- 上一goal turn为实际进展：普通BG合成与扫描优化已改源码，完整2281 app/433 data/Web/Linux证据通过。本轮推进自然Quest Log所需录制owner，不将单元组件当作自然录制已经完成。
- 核对原作 quest_log.c:301,407,414,1280,1294,1331 与 quest_log_events.c:463,747,830,852,964,1248。事件RecordEvent返回NULL时旧recording pointer仍保留，随后Finish仍尝试补SceneEnd；动作序列写失败才会把指针设NULL。原writer把事件满空间也永久failed，现事件容量拒绝保留指针，允许剩余2字节写SceneEnd；动作失败仍保留NULL语义。
- 恢复中心事件编号11新增命名常量，并按原作RecordEvent_UsedPkmnCenter先去重再检查空间，同一动作索引不写repeat-count header。首次实现错用36(实际是field move)，专项立即失败，已查constants/quest_log.h修正；失败日志保留，没有扩大接受payload来掩盖错误。
- 新 RecordingScene 连接已有ActionRecorder与SceneBank：只接受调用方提供的完整原生snapshot、初始face合法值；清空旧script并写两条初始动作。事件按当前action索引先写，callback再flush本帧动作；callback溢出/Finish/Cut按原作分别处理SceneEnd、Wait1和cursor，重复结束无二次advance。Save先Cut再sort四场景，snapshot的对象/flags/vars/templates不被重建或伪造。Finish/Cut在flush返回false时仍尝试其后native写入，区别于此前短路&&。
- 三项owner专项覆盖真实retail Pallet scene snapshot逐字节保留、事件和pending input交错/center去重、250字节event溢出仍补SceneEnd并新场景重试、32动作callback溢出一次advance与四场景环形保存顺序。第二次失败为测试把256B尾部零填充解析为Input命令，改为对writer实际cursor范围断言，运行时decoder未变。最终quest_log过滤16项通过(0.33s)，日志 assets/recreation-quest-log-owner-target-v3.log。数据完整434项通过(3.12s)，日志 recreation-quest-log-owner-full-data-final.log，原失败日志均保留。
- 完整app/Web检查已启动，结果待补。本轮无图像绘制变化，不另起PNG验收。下一步仍须原生现场快照采集、Game自然事件资格/延期触发与每帧输入/动作钩子，再实现Continue实际回放；RecordingScene尚未作为Game自然录制入口使用，不能据此声称游戏现已产生回忆或回放。所有剧情连续验收仍未完成。未提交/部署。


验收补充：完整app已exit0，2284通过/0失败/11忽略，204.97s（assets/recreation-quest-log-owner-full-app.log）。该完整运行启动后又补了record_event对Stopped状态的入口保护及扩展同一测试的Stopped→Cut分支，因此完整日志覆盖保护前源码；最新源码另有16项Quest Log专项全部通过(0.55s，recreation-quest-log-owner-target-current.log)与Web编译exit0(1.84s，recreation-quest-log-owner-web-final.log)。数据434项通过对应当前未再修改的数据源码。所有本轮任务均已结束；没有把较早完整运行标作最后保护后的完整重跑。自然Game录制/播放入口仍未接入。


### 2026-10-10 浅红市呆呆兽：慢速普通 AI 与游走落地回调

- 上一goal turn完成Quest Log录制owner/溢出/保存组件，属于实际进展，Game自然录制与回放仍缺。继续核对现场动作数据时发现显式未对齐：NpcMovement::parse把WANDER_AROUND_SLOWER作为普通16回调行走。原作仅FuchsiaCity呆呆兽(local2, graphics128,36,15,range4/1)自然使用此类型；不是只存在于宏定义的功能。
- 核对event_object_movement.c:2696-2772,5350-5382,8952-8973：普通wander决定/随机等待相同，Step5Slower启动WalkSlower，每隔一回调移动1像素，第一回调就移动，16像素在第31回调到达。AI新增捕获本次步进的slow tDelay，复用已与retail CPU CSV逐行验证的Speed::Slower.pixels；冻结保持phase，正常脚本held对象仍走原分支。普通NPC其余16回调步进保持原cadence，慢步结束保留起始腿。
- 游走完成回调原有实现提前抽dock：原作Step6设置Step1并返回FALSE，所以落地回调不抽RNG、不递减新等待，下一callback才Face→Step2抽一次medium delay→Step3首次递减。当前wander around/vertical/horizontal共用pending dock并在下一回调执行；拒绝行走时仍按原作在同一回调重新抽等待。原旧wander测试关于落地同帧抽等待的解释不符合这段source，改为检查下一callback，并保留16帧到达断言。全局NPC/战斗共用RNG与全物理sprite调度仍未对齐，不把本修正当作全时序完成。
- WalkSlower的sAnim_Go*是四个8-frame命令（legA/still/legB/still）；普通16callback步只走半动画，慢步31callback跨两条腿，不能只把旧first-half pose拉长。源码接入elapsed分段，Slowpoke实际pic table把walk帧别名到三张朝向图，实际rendered sheet仍只有3帧，测试同时确认抽象命令和真实图片alias，不宣称呆呆兽产生原作不存在的迈腿外观。
- 实际原图NPC专项自然AI选可走目标，逐回调对照regression-field-step-speed-rom/slower.csv的位移与完成标记，检查pause时双格占位、真实freeze/unfreeze API保持phase、落地无RNG直到下一callback。wander过滤4项通过(0.58s，assets/recreation-slower-npc-target-final.log)。后续增加Slowpoke真实sheet alias断言，最终完整app正在运行；首版完整app2285通过/0失败/11忽略(210.92s，recreation-slower-npc-full-app.log)，该轮早于最终动画修正，不作最终源码完整回归声明。
- 最终Web wasm exit0(2.89s)。当前Linux debug-server已重建(18.37s)，由m36私有副本转到真实Fuchsia，未覆写NPC移动类型或剧情标记；原Slowpoke自然AI开始向上，从576,240到576,224，31次实际step/get_state严格符合move/pause位移，核心Save保留current36,14、initial36,15、height3、原类型和range4/1。callback1/17/31的240x160 PNG已查看，证据assets/recreation-slower-npc-cli/acceptance.json。这是私有checkpoint定位和自然普通NPC行为，不是从新游戏走到浅红市或ROM逐帧像素等价。
- 首轮Linuxfixture误设field_objects=[]，Continue正确恢复为没有活动NPC，因而查询失败；保留原日志与trace/private-save.first-attempt。第二次用None表示没有导入旧现场，让真实地图创建对象并验证，通过后未为夹具更改运行时加载语义。protected m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 本轮未修改数据层源码，复用此前434项data证据不冒称重跑。slow tDelay/pending dock是瞬态sprite callback状态，没有声称在Continue恢复完整原始ObjectEvent。完整现场flags/behavior快照、自然Quest Log Game入口/回放、完整剧情连续验收仍需推进。未提交/部署。


最终验收补充：最终源码完整app已exit0，2285通过/0失败/11忽略，203.96s（assets/recreation-slower-npc-full-app-final.log），包含真实Slowpoke sheet alias断言以及慢步/冻结/原生CPU轨迹/下一callback抽等待。最终Web检查及当前Linux重建运行也exit0。本轮所有任务结束，原m36保护未变，无提交或部署。


### 2026-10-10 现场地面行为缓存：玩家/NPC/相机与保存

- 上一goal turn慢速呆呆兽/游走redock修正为实际进展，最终2285 app/Web/Linux均通过。本轮推进Quest Log现场快照所需的current/previousMetatileBehavior，尚不宣称接入自然录制或回放。
- 原作event_object_movement.c:8023-8066在OnSpawn/BeginStep/FinishStep的GetAllGroundEffectFlags中分别查询currentCoords与previousCoords；fixedPriority只抑制高程/排序更新，不抑制该行为更新。FieldElevationSnapshot新增可选FieldBehaviorSnapshot(current/previous byte)，每个已有三类对象ground入口更新，旧存档缺省None而不伪造历史，9位metatile行为赋值按原作u8截断。Save/Continue沿已有对象高程桥接携带；这仍不是完整16×36原始ObjectEvent保存。
- 虚拟地图块读取提取为共享helper，高程继续保留UNDEFINED→0；行为按fieldmap.c:370-393/432读取虚拟块ID并使用当前地图tileset属性（包含连接地图拷来的ID），UNDEFINED用当前border属性。草叶出生/跳草/普通NPC或Trainer approach起步检测与草叶callback的地面判断也改为共享virtual grid及u8行为，与缓存更新使用相同来源。未更改地图材质或资源。
- 两项Game专项通过(0.84s，assets/recreation-ground-behavior-target-v2.log)：三类对象真实队列Walk，在fixedPriority保持高程3时BeginStep仍行为2/0；修改两格地图后非ground回调不改缓存，核心Save仍保存2/0；Continue OnSpawn依据保存view与previous坐标重采样为0/2；Finish先ShiftStill使行为0/0。另项验证连接/当前tileset、saved padding优先、UNDEFINED边界以及F3FF有效grid字与raw03FF的区别。
- 首次专项失败是把Route1(12,13)误当作草地，此点实际行为0；改为由真实Pallet tileset选择已确认行为2的metatile用于显式两格fixture。native NUM_METATILES_TOTAL=1024，掩码后的ID1023有效，未把F3FF误称为越界ID；不可读转换属性的FF防御不作为原作非法grid场景完成证据。原失败日志recreation-ground-behavior-target.log保留。
- 数据层完整435项通过(3.14s，assets/recreation-ground-behavior-full-data.log)，含fixedPriority与行为独立、原生byte截断、缺省legacy字段与序列化往返。Web wasm exit0(15.40s，recreation-ground-behavior-web.log)。完整app当前运行中，结果待补。
- Linux最终运行时源码重建(18.91s)并actual exit0：私有m36副本定位到真实Route1(18,12)，新保存字段仍从缺省behaviors开始，OnSpawn实际读0/0；一帧真实Down开始进入草地(18,13)，核心Save保存2/0、previous18,12；15回调到达后Save为2/2、previous18,13；重新Continue步进中存档，OnSpawn保持2/0及previous18,12。begin/finish的240×160 PNG已查看，第三张continue也生成，证据assets/recreation-ground-behavior-cli/acceptance.json。不是从新游戏到Route1的剧情验收或ROM逐帧像素等价。原m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 当前缓存依附已表示的高程对象；旧逻辑存档连高程状态都缺失时仍不杜撰完整历史，完整原生对象flags/调度/保存时点待接入。现场完整compressed object捕获、自然Quest Log事件及输入动作入口/实际Continue回放、全部剧情连续验收仍未完成。未提交/部署。


最新状态核对：现场地面行为缓存完整 app 回归已经结束，exit101，2284通过/3失败/11忽略，231.39s（assets/recreation-ground-behavior-full-app.log）。失败项为 continue_field_objects_preserve_live_state_but_rebuild_held_movement、continue_field_objects_restore_connected_map_identity_and_return_without_respawn、tanoby_key_seven_switches；尚未修正或完成最终重跑，不能将本轮标记为全部通过。数据435项、Web构建及Linux专项通过的证据仍有效。


### 2026-10-10 Continue 回归断言与地面缓存刷新

- 上一状态核对轮未推进实现；本轮复查完整失败日志，三项失败的对象列表在剔除新增behaviors字段后逐字一致，不是对象位置、槽位、顺序或七岛剧情状态变化。
- 原作SpawnObjectEventOnReturnToField调用ResetObjectEventFldEffData（event_object_movement.c:1870-1945），设置triggerGroundEffectsOnMove；随后DoGroundEffects_OnSpawn:8721调用GetAllGroundEffectFlags_OnSpawn:8023，重采样current/previousMetatileBehavior。因此Continue不保证地面缓存字节原封不动。
- 三项旧测试改用共享断言：恢复后每个有高程状态的对象必须有地面缓存，比较所有其余FieldObjectSnapshot字段及列表顺序。没有修改运行时或取消对象状态比较。具体缓存值仍由已有native_ground_behavior两项独立专项验证，包括地面变更后保存旧2/0、Continue重采样0/2、Finish为0/0及连接地图/保存padding来源。
- continue_field_objects过滤4项通过(0.46s，assets/recreation-ground-behavior-continue-final.log)，tanoby_key_seven_switches通过（assets/recreation-ground-behavior-tanoby_key_seven_switches-final.log），native_ground_behavior两项通过(0.84s，assets/recreation-ground-behavior-native_ground_behavior-final.log)。完整app最终重跑已启动，结果待补。运行时未改变，前轮数据435/Web/Linux证据仍对应当前运行时。未提交/部署。


最终验收补充：最终源码完整app已exit0，2287通过/0失败/11忽略，208.91s（assets/recreation-ground-behavior-full-app-final.log）。三项旧Continue比较失败均已修正，并保留地面缓存具体值的两项专项与所有其余对象字段/顺序比较。此轮只修改测试，当前运行时仍对应此前435项data、Web wasm和Linux实际步进/Save/Continue证据，没有冒称重新运行。protected m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。所有本轮运行已结束。完整原生对象状态、自然Quest Log Game录制/回放入口及全剧情连续验收仍未完成；目标保持进行中，无提交/部署。


### 2026-10-10 Quest Log 事件资格与禁录地图切断

- 上一goal turn为实际进展：修正Continue缓存重采样断言，最终完整2287 app全部通过。本轮继续补原作SetQuestLogEvent的事件资格，未把组件当作自然Game录制已完成。
- 核对quest_log_events.c:463-725/753-768/1834-1850/2003-2035与constants/quest_log.h，复用数据层已有party_action_blocks_scene_start，新增EventPolicy/EventContext/EventRequest。按原顺序处理首个disabled-until-depart离开事件、启用steps副作用、playback/合法ID/禁录位置、link延期优先于active-link拒绝、trainer延期、特殊野战种族、游戏厅slot状态、Stopped场景资格/离开去重、正在录制时忽略story-item。
- Trainer延期结果区分DeferTrainer与DiscardDeferredTrainer：普通通关前且Stopped战斗仍必须清空旧延期槽，即便不保存新战斗。延期数据所有权/复制/战后Wait1与Finish仍由未来Game事件owner接入，当前policy只返回精确决策。特定野战列表用原生种族ID：Snorlax143、三鸟144/145/146、Mewtwo150、Lugia249、Ho-Oh250、Deoxys410；不把全国图鉴386错用作原生Deoxys，也不误排除游走Raikou。
- RecordingScene新增begin_admitted：只有Start且snapshot原生startType匹配才创建场景，拒绝不改bank；Departed使用warp2，普通story-item使用normal1。cut_on_map_change用原作禁录名单实际Cut录制脚本；七岛TrainerTower室外不禁录，Lobby及楼层/屋顶/电梯禁录，FanClub/七岛房屋/其他电梯名单核对现有资源真实map名称。
- 六项新测试覆盖前后通关与RS资格、录制中对比、普通/剧情Trainer延期决策、两种wild species字段、地点/link判断优先顺序、slots消费与departure历史、steps在拒绝之前启用、实际录制owner保持原snapshot字节/正确startType/场景Cut与重复Cut不二次advance。Quest Log过滤共22项通过(0.33s，assets/recreation-quest-log-admission-target-final.log)，Web wasm exit0(5.36s，assets/recreation-quest-log-admission-web.log)。完整app正在运行，结果待补。证据assets/recreation-quest-log-admission/acceptance.json。
- 未改数据层，435项前轮证据保留，不冒称重跑。此次无Game自然入口/渲染变化，未重复Linux画面验收。仍缺完整现场对象flags与snapshot、实际延期payload/战后处理、写事件后的steps模式/全部原生事件编码、Game自然事件及每帧动作输入入口、Continue真实回放和全剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2293通过/0失败/11忽略，207.27s（assets/recreation-quest-log-admission-full-app.log），包含六项新增事件资格/录制owner测试。Web wasm与22项Quest Log专项均通过；所有本轮运行结束，证据acceptance.json已补齐最终结果。protected m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。自然Game事件录制与回放尚未接入，全剧情连续验收仍缺，目标保持进行中。未提交/部署。


### 2026-10-10 Quest Log 延后训练家战、冠军事件与战后结束顺序

- 上一goal turn为实际进展：原作事件资格policy/录制owner入口/禁录位置Cut，最终2293 app/22专项/Web通过。本轮推进DeferredTrainerEvent实际拥有战斗payload、按资格复制/替换/清空，并接入现有RecordingScene；Game真实battle-end入口与全现场snapshot仍未接入。
- 对照include/quest_log.h:120-128与quest_log_events.c:1728-1745/1851-1881/1915-1919，新增TrainerBattle输入，普通Gym/E4/Trainer事件编码为opponent species、player species、trainer ID、mapSec、HP fraction（与输入struct trainer-first顺序不同）。冠军header固定0x2021，只有一份6B payload，对应三段叙述，不伪造三份payload；最后word高字节保留原写入位置padding。data新增字节级测试，数据完整436项通过(3.07s，assets/recreation-quest-log-deferred-full-data.log)。
- DeferredTrainerEvent.defer真正复制拥有输入，与EventPolicy相连：DeferTrainer替换旧槽、DiscardDeferredTrainer清槽；早于TryDeferTrainer的playback/location/link拒绝保持旧槽。该组件只处理trainer portion，未来link owner须在替换共享槽时清它，不宣称完成联机事件。
- end_battle按quest_log_events.c:728-750：仅action recording stopped时取战后新snapshot并reset lastDeparture，正常startType1；已有录制继续原snapshot。Missing/wrong snapshot保留pending、bank不变，避免伪造现场。实际writer先event→Wait1，Wait直接增加CurActionIdx；ResetActions初始化的未用槽为durationFFFF/typeSCENE_END/data0，而TryRecordActionSequence默认分支将其写为Input，所以保留这一原生sentinel。随后clear deferred→Finish pending actions→SceneEnd→一次bank advance。
- deferred路径是直接赋值RecordEvent结果，事件满空间时将pointer=NULL，区别于普通SetQuestLogEvent保留旧指针。新增clear_recording_pointer用于准确表达此控制流；无法追加Wait/SceneEnd仍消费pending并advance scene。32动作边界证明容量在读取额外cursor槽之前失败，实际script256B，没有虚假SceneEnd，也没有读出范围动作。
- 六项deferred测试覆盖数据Copy/替换/普通前通关清槽/禁录早期保留、四种event从新scene开始的完整手写byte序列、已有scene未flush input晚于Wait写入、事件overflow NULL与仅一次advance、32动作容量、旧scene结束后采用战后新vars/face到下一槽。当前Quest Log过滤28项通过(0.34s，assets/recreation-quest-log-deferred-target-current.log)。先前target-final同28项通过后又将clear pending精确移到Finish之前，因此最终证据使用current日志，不混淆版本。
- 完整app与Web正在运行，结果待补。证据assets/recreation-quest-log-deferred/acceptance.json。本轮依据retail对应原作source和现有scene fixture做序列断言，未冒称运行ROM CPU战后trace或自然游戏通关。未修改画面，无新Linux截图验收。仍欠Game完整现场对象flags/snapshot与事件生成/输入动作钩子、其他事件编码与自然Quest Log、真实Continue回放/UI、全剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2299通过/0失败/11忽略，235.66s（assets/recreation-quest-log-deferred-full-app.log）。最终28项Quest Log专项、436项完整data、Web wasm exit0(9.52s)也通过，receipt已补齐。所有本轮运行结束。保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前进展为实际延后trainer数据owner和原生序列writer，仍未接入Game真实battle-end事件/完整snapshot，也没有自然录制/回放或全部剧情连续验收证据；目标保持进行中，无提交/部署。


### 2026-10-10 Quest Log 战后原版 CPU 探针与刷新起点修正

- 上一goal turn为实际进展：延后trainer payload与战后writer，最终2299 app/436 data/Web通过。本轮把源码推导提升为原版CPU证据，未将组件验证冒称Game自然回忆或全剧情验收。
- 在用户ROM的隔离副本上以mGBA执行原版Thumb QL_StartRecordingAction(08110AEC)、TryDeferTrainerBattleEvent(08113954)、QuestLogEvents_HandleEndTrainerBattle(081139BC)。ROM opcode不改；输入ss1只读，每case重载，直接函数调用期间屏蔽IRQ，控制RAM输入/容量，明确不是自然训练家战。新增C探针与只比对、不更新仓库fixtures的verify_quest_log_deferred_rom.py。
- 九case真实执行：Gym/E4/Champion/Trainer、已有未flush input、Stopped重取战后vars、250B event overflow、32 pending actions、Champion非零padding。每case导出完整256B script和7个phase，逐阶段记录pointer/action index/scene cursor/quest state/deferred ID/flush start。复现脚本自动编译/临时复制ROM/执行CPU/比较仓库goldens及独立手写原生byte序列，最终exit0；原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入state SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b前后相同。证据assets/recreation-quest-log-deferred-rom-verified/verification.json；repo fixtures/docs/regression-quest-log-deferred-rom说明全部范围和依赖。
- CPU确认event→Wait1→未flush动作→FFFF Input sentinel→SceneEnd；Champion header2021仅一payload且保留paddingAB；event overflow在event后pointer=NULL，Wait只增index，不写Wait/SceneEnd，deferred清零、cursor只advance一次。32动作写满256B时在额外slot前失败，无SceneEnd。
- 实际发现并修正runtime差异：ActionRecorder.flush原逐条更新flushed，而原版TryRecordActionSequence只有完整成功后才更新sRecordSequenceStartIdx；32动作失败场景原版保持2。现在local遍历，完整成功才commit刷新起点，失败/Stopped保持旧起点。更新旧容量断言不是扩大接受范围，而是由retail phase CSV提供独立值2。
- App新增一项矩阵测试，八份原版256B脚本与最终action index/flush start/slot/state逐一对照；data新增Champion AB padding的第九完整script对照。最终Quest Log过滤29项通过(0.33s)，数据完整437项通过(3.10s)，日志recreation-quest-log-deferred-cpu-target.log/full-data.log。完整app/Web当前运行中，结果待补。
- 工具失败亦保留：系统无pip时复用既有capstone依赖；首次probe launcher缺libzip exit127，补正确LD_LIBRARY_PATH；随后probe执行完清理时误free mCore（mGBA deinit已处理）导致SIGSEGV，GDB定位并移除多余free，probe-final-nine与最终复现器均exit0。复现器首次链接缺transitive libzip，保留build-first-attempt.log，添加rpath-link/构建env后通过。未把失败运行当作验收。
- 无渲染变化，不新增Linux截图；原作CPU语义与Linux Rust专项确已执行。仍欠完整Game现场对象flags/snapshot、真实battle/events/input/action钩子、自然录制和Continue回放/UI，以及从新游戏覆盖全部剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2300通过/0失败/11忽略，235.38s（assets/recreation-quest-log-deferred-cpu-full-app.log），包括原版脚本矩阵与刷新起点修正。29项Quest Log专项、437项完整data、Web wasm exit0(12.91s)、九组retail CPU复现器均通过；receipt已补齐。所有本轮运行结束，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。CPU验证范围为隔离RAM下执行原版函数，Game自然录制/回放入口和全剧情连续验收仍未完成。未提交/部署，目标保持进行中。


### 2026-10-10 原作朝向锁定：冠军让路、三类对象与 Continue

- 上一状态说明轮属于 verified wait：具体 app session38290仍存活；本轮最终收齐其结果2303通过/0失败/11忽略209.26s。此较早完整运行发生于最终招牌朝向修正之前，不作为最终源码完整回归。
- 原 movement extractor 已保留 lock_facing_direction/unlock_facing_direction，但 Instruction::parse 丢弃，导致原作 IndigoPlateau_Exterior_Movement_PushPlayerOutOfWay 的 FaceRight→Lock→WalkLeft→Unlock 失效。新增 FacingLocked(bool)，保持完整五条动作；未修改地图资源或重新抽取。Native event_object_movement.c SetObjectEventDirection 在锁定时仍更新 movementDirection，但不更新 facingDirection；锁/解锁本身只更新 bit。
- Player actor 拆分视觉 facing 与 movement_direction，NPC/Camera guard 转向写入；实际 MovementTask/过场/普通 AI 使用锁定。玩家 pad turn/bump interrupt/bike turn 对照 field_player_avatar.c 使用 movementDirection，招牌输入对照 field_control_avatar.c:201/249 使用 GetPlayerFacingDirection；本轮复查并撤销一处误把招牌 facing_at_start 改成 movementDirection 的修改。lock/unlock 不立即转向。
- Player/NPC/Camera 保存桥携带锁定 bit，player 另存 movement direction；旧字段缺省保持 false/None。Continue 恢复独立方向，fresh warp 清锁，地图连接保留现场。当前是逻辑 snapshot 扩展，尚非完整原生 36B ObjectEvent flags/sprite callback 历史。
- 最终5专项通过0.88s（assets/recreation-facing-lock-target-current.log）：真实原作五条 push 16callback朝右走左；冠军战结束进入真实 start_credits_scene owner 的让路/落地解锁；三类对象核心 Save/Continue/Face guard/解锁；普通 Left pad 无无限转向；视觉北/移动南锁定时按南不误读北方木牌。冠军测试使用既有 weakened enemy 夹具，不当作从新游戏自然通关。
- 完整 data 438项通过3.18s（recreation-facing-lock-full-data.log），最终 Web wasm exit0 1.70s（recreation-facing-lock-web-final.log）。最终完整 app 正在 session7512 运行，日志 recreation-facing-lock-full-app-final.log，结束后补结果。
- Linux 当前 debug-server 重建通过，实际 Continue 受控私有 m36 副本：定位 PalletTown(8,10)，预设 player lock=true/视觉Right/移动Left，40帧实际 Left pad 走到(5,10)，核心 Save 保持 lock/Right/Left。start.png 与 walk-left-facing-right.png 两张240×160已查看；证据 assets/recreation-facing-lock-pad-cli/acceptance.json。此证据范围是 Continue 与普通输入，不是自然结局触发或 ROM逐帧像素等价。protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 失败保留：最初 vars 当 dict 导致未进入游戏；改为 pair list 后尝试在 Continue 用 scene var1 触发联盟 OnFrame，399帧未启动，当前结局由冠军 completion 直接启动，不能把此失败称为自然脚本通过（recreation-facing-lock-linux.log/credits.jsonl）。替代 Linux pad 夹具首轮使用不存在 release 命令协议失败，改用既有 press_sequence(['left']*40)；recreation-facing-lock-linux-final.log保留错误，current日志才是通过证据。首次加专项使用错误相对 cwd，FileNotFound 未写入；随后绝对路径成功，target-current才包含5项。
- 尚缺 Game 完整现场 flags/snapshot、自然 Quest Log 事件/输入钩子及 Continue 回放/UI、从新游戏覆盖全剧情的连续验收。另已识别 AnimPaused/disable_anim 当前 executor 未实现，native 实为 inanimate/graphics-info restore，后续需推进，不将朝向锁定等同完整动作集。未提交/部署，目标保持进行中。


最终验收补充：当前源码完整 app 已 exit0，2305通过/0失败/11忽略，222.31s（assets/recreation-facing-lock-full-app-final.log），含最终招牌视觉朝向修正与五项朝向锁定专项。438项完整 data、最终 Web wasm 与 Linux controlled Continue/Left pad 也通过；两张截图已查看，receipt 已补齐。所有本轮任务结束。尚未完成完整原生现场快照、自然 Quest Log 录制/回放或全剧情连续验收。下轮明确缺口为 SapphireRoom ThiefFallIn 原序列 face_down→disable_anim→slide_down×9→restore_anim；event_object_movement.c:7040-7052 设置/恢复 inanimate，4751/4770 决定移动动画初始化，1590/1992 从graphicsInfo初始化。未提交/部署，目标保持进行中。


### 2026-10-10 disable_anim / restore_anim 的原生 inanimate 状态

- 上一 goal turn 为实际进展：朝向锁定最终2305 app/438 data/Web/Linux通过。本轮沿用真实 SapphireRoom ThiefFallIn 使用的 disable_anim/restore_anim，处理对象状态与默认图形元数据；不将本轮宣称为完整 sprite animation 已对齐。
- 原作 event_object_movement.c:7040-7052 设置 ObjectEvent.inanimate=TRUE，恢复时读 GetObjectEventGraphicsInfo(graphicsId)->inanimate，完全不写 sprite.animPaused；这个位与 ObjectEvent.disableAnim/enableAnim、facingDirectionLocked 独立。SetStepAnim/SetStepAnimHandleAlternation:4751/4770 在该位为真时跳过动画选择，但显式 FaceDirection/StartSpriteAnim 仍可运行。原 movement::AnimPaused 命名和文档错误，已改 Inanimate(bool)，实际动作执行器写 Player/NPC/Camera 的真实逻辑位。
- 新 extract_object_inanimate.py 从原图形 info/pointer 两表按152个ID提取默认位，严格检查重复/缺失/TRUE|FALSE；生成 assets/object_inanimate.json（16个true），--check 对原 decomp通过。ObjectGraphics::inanimate 使用既有单次VarGet/invalid→LittleBoy fallback。数据专项验证 Scientist false/CutTree true、动态指向Tree true、动态链与无效ID false及所有14玩家图形false。
- NPC spawn 初始化图形默认位，restore_anim 每次读取当前live graphics ID。逻辑 Save snapshots新增可选 inanimate 字段，legacy absent保持未知；Aux 同样保存 Player/Camera。当 Continue 创建精灵时，native line1590覆写 ObjectEvent.inanimate=graphicsInfo.inanimate，所以 NPC按恢复后的图形ID重新初始化、玩家/Youngster相机false，而非错误保留disable override；不保存 sprite动画phase，仍沿用原sprite重建。地图连接保持已有NPC位，fresh warp玩家清回默认。
- 两项 Game 专项通过0.31s（assets/recreation-inanimate-target-current.log）：真实原作13条ThiefFallIn序列注册到sprite owner，bit为真期间核心snapshot保存true、九格下落后恢复Scientist false；三类对象保存override、Continue默认重建，改变NPC图形为CutTree后restore仍true，FaceUp不受此bit影响。完整data439通过3.09s（recreation-inanimate-full-data.log），Web wasm exit0 17.33s（recreation-inanimate-web.log）。完整 app session39702当前运行，日志 recreation-inanimate-full-app.log，结果待补。
- Linux debug-server重建并真实A按钮拾取原Sapphire脚本：私有m36副本定位7,8/向北，显式重置gem/password/recovered相关flags，没有直接调用下落动作。原脚本setobjectxyperm5,0/addobject/applymovement后在第173个idle采样读inanimate=true/current5,0，19次1callback采样后第192读false/current5,9。两张240×160 disabled/restored PNG已查看；证据 assets/recreation-inanimate-cli/acceptance.json。原protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。这是受控剧情阶段与状态采样，未跑整个被盗后的password/离场链或新游戏全剧情，也非ROM逐帧像素等价。
- 失败保留：初次Vec读取误用serde不支持的152长度固定数组，compile exit101，改为Vec；首次Game专项引用不存在add_scene_object，target.log编译失败，改用实际add_object/live_scene_object后通过。Linux首轮每次press A + step1触发debug_step末尾release flush，实际每轮2callbacks，仅10次采样，>=18断言失败（linux.log/observed.log）；核对 debug_srv.rs:197-209 后只用一次初始A、随后idle step1，采样19次并通过。没有为夹具修改协议/游戏时序或降低断言。
- 已明确剩余实质差异：现有renderer按位移/script_step/当前facing推断图片，没有完整独立 native sprite animNum/animCmdIndex/delay/paused；inanimate 现在已执行/保存/恢复，但 renderer 尚未用它跳过 SetStepAnim 并继续已有动画。Slide当前常用still，Sapphire场景外观可巧合一致，不能将两截图当作该动画机制完成证明。后续须对齐独立动画选择与推进，显式Face仍可重启，恢复不强制动画变化。完整Game现场flags/snapshot、自然Quest Log钩子和回放、全剧情连续验收仍缺。未提交/部署，目标保持进行中。


最终验收补充：当前源码完整 app 已 exit0，2307通过/0失败/11忽略，207.79s（assets/recreation-inanimate-full-app.log）。两项Game状态专项、439完整data、Web wasm与Linux原脚本inanimate/9格落地采样均通过，receipt补齐；所有本轮任务结束。实现范围是inanimate元数据和对象状态执行/保存/Continue默认初始化，独立sprite动画选择/phase仍未完成，不能标作完整动画禁用复刻。未提交/部署，目标保持进行中。


### 2026-10-10 场景对象动画命令解释器与原版 CPU 轨迹

- 上一 goal turn 为实际进展：inanimate状态/图形默认值/Continue语义，最终2307 app/439 data/Web/Linux通过；明确renderer尚未按该位控制独立动画选择。本轮建立实际动画程序和独立sprite状态，不把此组件等同Game画面完成。
- 新 extract_object_animations.py 提取原 object_event_anims.h 的全部124段非affine AnimCmd 程序、16张指针表（含unused）、全部152图形到表绑定、8个SetStepAnim animPos。FRAME保留image与duration6/hFlip/vFlip编码，JUMP/LOOP/END保留原四字节union word；不存在的指针槽保持null。按原常量求值，严格检查图形缺失/重复和引用/命令，--check与decomp一致。新 assets/object_animations.json；未修改地图材质或人物像素图。
- 新 data::object_animation 提供 ObjectAnimations 与独立 ObjectAnimation：number/command/delay/loop/beginning/ended/paused/image/OAM flips与sprite base flips，原 Start/StartIfDifferent、Begin/Continue、Seek、End/Jump/Loop控制流。Start保留旧cursor/delay/loop/image直到下一Begin；Begin即使paused也读取首帧，入口END保持beginning且不设ended；paused Continue保留delay但仍应用flip；Seek暂时取消paused执行Continue再非零delay加1，恢复paused，counter按6位；End回退一command保持图片，后续不是强制停止callback。畸形无限control cycle显式返回error，未对合法原表伪造fallback。
- SetStepAnim两分支精确按native sStepAnimTables（standard1/3/0/2、unknown3/7/0/4）选择Seek；inanimate只早退动画选择，不暂停已选择programme、不禁止显式Start。无stepTable时plain只改animNum，alternation仍Seek，保持原作两函数的区别。
- 实际核对 sprite.c:1236 发现输出OAM flip是command flip XOR sprite自身hFlip/vFlip，不是直接赋command位；模型增加独立base fields。在affine mode跳过OAM flip写入；image既可数组pic index也可sheet tile offset，图片表alias映射仍需Game侧处理。
- 新原版C CPU探针在输入ss1只读副本上重载每case，隔离RAM fake usingSheet Sprite/AnimCmd/指针表，IRQmasked期间调用原Thumb AnimateSprite08007824（包含Begin/Continue）、StartSpriteAnim0800838C、SeekSpriteAnim080083C0；地址通过当前ROM Thumb disassembly及native字段读写核对。普通动画与affine-mode flip suppression在普通sprite函数里执行，gAffineAnimsDisabled仅RAM设1以不跑独立affine interpreter；没有补丁ROMopcode。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入ss1 SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b前后保持不变。
- 11组264phase：standard go循环、paused Begin、有限Loop/End、入口End、Seek duration63/1/0与Seek到Loop、paused时base flip变化、affine不写flip、活跃paused动画Start保留再Begin、多个Loop段。cases.json输入与trace.csv真实CPU输出存 docs/regression-object-animation-rom；README完整说明范围及复现。verify_object_animation_rom.py临时编译/复制/调用，只比较existingfixture不自动更新。最终exit0，traceSHA256 a5d50a0fe9fb87a61e6f816fc895d9abf1bbc7e14d405569a36b151d991f8fdc，assets/recreation-object-animation-rom-verified/verification.json。
- Rust新增4项有意义专项：全部原节目2048tick控制路径、Step选择/inanimate/显式face、End/Jump/Loop/零时长/affine边界、11case所有10输出字段逐phase完全匹配retail CSV，全部通过0.02s（recreation-object-animation-cpu-target-current.log）。最终完整data443通过3.36s（recreation-object-animation-full-data-final.log），当前app lib/no-default-features cargo check exit0 11.75s（recreation-object-animation-app-check.log），Web wasm exit0 25.95s（recreation-object-animation-web.log）。此次未修改Game runtime，未重复2307 app完整回归或Linux画面，不冒称为本轮重跑。
- 失败/修正记录：初次写模块使用firered cwd下重复firered相对路径，shell找不到目录而lib声明已更新，初次target编译失败；改绝对路径后3专项通过。首次--check同相对cwd错误，后续绝对路径检查通过。探针初次CPU执行成功但fixture尚未创建，verifier在读取fixture失败；检查11组phase后一次性存golden，重新执行strict verifier成功。首次cp fixture重复相对路径失败，CPU矩阵编译因include_str缺文件失败；绝对cp后最终4专项及完整data通过。所有失败日志保留，未将缺fixture运行当作最终验收。
- 尚欠真实Game Player/NPC/Camera object callbacks接入此clock、SetStep选择及冻结/Continue sprite初始化、原picTable到RGBA frame alias映射、实际sprite回调后Animate顺序。现有NPC converter直接保存原PNG顺序（extract_npc_sprites:320-364），不是通用pic alias展开；Game仍使用旧位移/script_step/facing推断，尚未替换。无新的游戏视觉行为或完整animation修复声明。完整现场flags/snapshot、自然Quest Log与回放、全部剧情连续/平台验收仍缺。protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。无提交/部署，目标保持进行中。


### 2026-10-10 原生对象图片表、图块打包与 NPC 绘制接入

- 上一轮为状态说明，没有实现进展；本轮核对真实工作树后继续此前图片表实现，未重新定义完整复刻目标。新增 extract_object_pictures.py、ObjectPictures 与独立 object_pictures.json/bin，保留原旧 NPC 资源。解析全部 SpriteFrameImage 表、152 graphicsInfo 指针绑定，保留重复图片别名和跨 PNG 来源，原 RedNormal 跑步图片来自 RedSurfRun；护士 bow 原图片编号9对应源PNG第3帧。
- 图块按原 spritesheet_rules.mk 的 mwidth/mheight 转为 metatile→8x8 tile 流，再依据原图片表宽高/索引重建；TownMap PNG横排32x16而原图片16x32，不能直接裁切。所有源图片的索引图块字节与临时编译的原 gbagfx 4bpp 输出逐一相同，最终 --check --verify-gbagfx 通过（assets/recreation-object-pictures-check-final.log）。这是提取/打包证据，不冒称 Game 与 ROM 逐帧像素等价。
- Linux截图后追加全图形调色板审计：5个graphicsInfo的PNG authoring palette与原paletteTag不同（RSMay/WorkerM/OldMan2/TeachyTVHost/UnusedWoman）。提取器按原 sObjectEventSpritePalettes 和 JASC-PAL 为不同颜色创建别名表，4张变体表、14张不同图片；最终875 unique pictures、155 tables、152 graphics、1,845,248 RGBA bytes。WorkerM texel6,11使用NPC_WHITE的57/57/24，而非PNG的82/82/32，新增专项。仍不把静态tag色等同现场palette槽重用、反射、fade全部机制。
- draw_npc 对有graphicsId的对象实际使用原图片表，并按原16px anchor中心计算横向左边界；32x32 Snorlax不再被旧SpriteSheet::npc的16px帧宽截掉右半部。护士bow编号9、Slowpoke/地面道具alias与default-inanimate boulder图片0使用新选择桥；尚沿用旧位移/动作计时选择，Player/NPC/Camera独立动画clock并未接入，不宣称完整动画机制对齐。
- 发现 graphics ID0是Red，不是无图。原 MOVEMENT_TYPE_INVISIBLE 在sprite创建时与其Step0设置invisible，但 Journal仍存在、占位、可交互；端口旧透明sheet偶然隐藏它，新绘制路径会画Red。新增视觉 sprite_invisible 与逻辑hidden分离，模板初始化、显式set_visible/set_invisible和逻辑Save/Continue持久化；legacy absent按movementType默认补值。现有port hidden仍承担旧交互状态，不把此新增字段宣称为完整native36B对象状态或全部隐形对象交互修复。
- 三项Game专项通过0.60s（recreation-object-pictures-app-target-current.log）：完整Snorlax32x32像素及anchor56/64；护士bow/默认inanimate boulder；Journal不绘制但逻辑仍可交互，Continue保持隐形、显式显示后绘制并再保存恢复可见。既有实际A按钮Journal正文测试保留，第一轮完整app2310通过/0失败/11忽略212.00s（recreation-object-pictures-full-app.log）。此完整运行在追加调色板修正前编译，不能当最终版本；最终完整app另启动，日志recreation-object-pictures-full-app-final.log，待补终态。
- 最终完整data446通过/0失败4.20s（recreation-object-pictures-full-data-final.log）；Web wasm exit0 3.18s（recreation-object-pictures-web-final.log）。Linux最终debug-server重建，私有m36副本定位Route12 14,72并清Snorlax hide flag，Continue后对象14,70/graphics109/visible，实际240x160截图已查看，右半部完整。证据recreation-object-pictures-cli/acceptance.json，linux-final.log。这是受控地图检查，不是自然新游戏流程或原ROM同场景像素比较，网页仅编译，未浏览器视觉验收。
- 失败及纠正：初次图片提取直接裁切TownMap失败，改按native规则；原gbagfx make因系统png.h/pkg-config缺失失败，复用已有host libpng头并链接系统libpng/z后原工具编译成功，失败和最终日志均保留。两次辅助读取因firered cwd下重复firered相对路径找不到文件，未写文件，最终使用绝对路径。调色板审计首次猜测object_event_palettes.h文件不存在，实际表在event_object_movement.c，已按真实源解析。
- 未提交/部署。仍缺Game原生动画clock/动作选择与冻结恢复、完整现场flags/snapshot、自然Quest Log事件与输入钩子及Continue回放/UI、全部主支线/活动剧情连续新游戏验收与各平台验收；目标保持进行中。


最终验收补充：调色板修正后的最终源码完整app已exit0，2310通过/0失败/11忽略，205.92s（assets/recreation-object-pictures-full-app-final.log）；包含三项native_picture_bank专项和实际A按钮Journal正文交互测试。最终446项完整data、Web wasm、原gbagfx逐源图块核对及Linux重建截图均通过；receipt见assets/recreation-object-pictures-acceptance.json。所有本轮运行已终止，protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前完成的是原图片表/尺寸/静态tag调色板与NPC实际绘制桥，尚无完整独立Game动画clock、自然Quest Log或全部剧情连续验收，目标保持进行中。未提交/部署。


### 2026-10-10 NPC 独立动画 clock 接入与原版 Oak 回调逐帧比对

- 上一 goal turn 为实际进展：原图片表/图块打包/静态paletteTag与NPC绘制，最终2310 app/446 data/Web/Linux通过。本轮继续实际NPC动画状态、动作选择和每帧推进，未将组件对齐等同完成全部动画/剧情。
- Npc新增独立 ObjectAnimation、每帧推进标记、冻结前paused及错误诊断。spawn/Continue从graphicsInfo默认inanimate与当前facing创建sprite状态，Continue不恢复动画cursor/delay/图片phase。Game update外层重置标记；真实held动作在升序physical sprite pass中先callback再advance，已推进的对象不在外层重复推进；其他活动NPC在其现有AI/input流程结束后advance，即使停留在field dialogue。battle/double-battle不补空闲NPC推进。普通AI/Player/effect全部物理回调顺序仍未统一，未宣称完整AnimateSprites调度完成。
- 普通walk/slower/slow/slowest选Go4方向组；Fast/Fast2选8、Faster12、Fastest16，Slide同Fastest仍选择SetStep（除非inanimate）。walk/jump/in-place的动作开始用SetStepAnimHandleAlternation、unpause；落地/原地步结束在本次AnimateSprite之前pause。普通Face/FacePlayer/FaceAway/FaceOriginal用plain SetStepAnim再pause，方向锁定后的visual facing决定方向组。slower AI保持独立clock，不按每隔一回调位移停顿动画；slow in-place按原回调每隔一帧加animDelayCounter。跳跃开始Go4，成对原地跳中途plain SetStep换朝向。
- 更正此前inanimate台账里的事实错误：普通显式Face不是StartSpriteAnim；event_object_movement.c:5276-5282调用受inanimate限制的SetStepAnim。inanimate不禁止直接StartSpriteAnim API，但普通Face动作图片选择仍受限制；NurseBow直接Start20，ObstacleBreak启动1。这次实际Game Face图片行为已按原作分开，旧inanimate专项只测logical facing，不能当作Face动画不受bit限制的证明。
- NurseBow不再仅按48帧FRAME时长结束：原MovementAction_WaitSpriteAnim在callback观察animEnded，frame49的AnimateSprite执行END，frame50下一callback观察结束再PauseSpriteAnim。新专项验证图片0×8/9×32/0×10、49仍held Running未pause、50held Finished/paused。Obstacle图片解释器已运行，但blink/完成仍是旧callback计时桥，需后续对齐END观察与blink起点，未把它记作完整removal时序修复。
- freeze_npc保存原paused并置true，解冻或新held动作发出前还原paused；frozen_frame仅保留旧AI冻结标记/兼容helper，不再作为native图片输出。draw_npc实际读取animation.image与OAM hFlip/vFlip，再走原picTable；增加纵翻绘制。已知native ID如果图片越界不再伪装成旧PNG水平帧。旧npc_picture_number位移选择器删除，前轮护士图片专项改为真正NurseBow动作推进到9帧并逐像素检查bow绘制，boulder默认inanimate真实选择/advance检查0。
- 新 npc_animation_timeline_probe.lua在Pallet state设置原map-scene var2，原脚本/priority50任务/held callbacks/AnimateSprite正常执行，未注入动作或改ROMopcode。248帧3..250导出原9项动画字段，与旧12字段held/coords fixture逐字一致。verify_npc_animation_timeline_rom.py临时复制ROM、核对输入前后hash、严格比较两份fixture，不更新。最终verify exit0；traceSHA25612173d321f2ed49cfc2ccf9b892516f995e2f20d4b719a17db8bb7df991c98a1，docs/regression-npc-animation-rom/oak-animation.csv/README.md与assets/recreation-npc-clock-rom-verified/verification.json。Game新增矩阵逐帧比较全部9字段，248帧完全一致，包括落地paused前保留delay1、换腿和最后frozen。
- 4项native_npc_clock专项通过0.33s（recreation-npc-clock-target-current.log）：原版Oak逐帧矩阵；inanimate时Slide方向/坐标变而动画仍保留Right programme并推进另一腿、Continuephase重建；Face受bit限制/freeze还原paused；Nurse真实END观察。最终native_picture_bank3项通过0.79s（recreation-npc-clock-picture-target-current.log）。后续只调整空闲AI首次face初始化与像素验收helper，最终完整app另跑，待补。
- 第一轮完整app2313通过/1失败/11忽略213.01s（recreation-npc-clock-full-app.log）。失败是player_vs_npc_pixels仍比较旧npc_sheet_frame的logical facing图片，Game实际初始native image为0，Mom首个callback前尚未切Left，旧oracle在两处实际透明像素误判player穿透。两个NPC像素compositor检查helper改用实际native picTable/clock flip/宽度中心anchor；所有原assert（玩家在上方不得赢opaque overlap、NPC必须有赢的像素，反向遮挡/旁边排序）保持。17项the_player过滤通过0.43s（recreation-npc-clock-occlusion-target.log），原失败日志保留，未放宽遮挡标准。
- 最终Web wasm exit0 3.49s（recreation-npc-clock-web-current.log）；Linux debug-server重建，用新私有m36副本实际A拾取原Sapphire script，active采样19callbacks，frame173 inanimate true5,0/num4 cmd1 delay8 paused/image0，frame191仍true/num4 cmd2 delay7 paused/image4，frame192恢复false5,9。19次无动画error，图片集合0/4，三张disabled/continued-leg/restored 240x160PNG已查看。证据recreation-npc-clock-cli/acceptance.json、linux-current.log。这是受控剧情阶段与实际Game动画采样，不是自然新游戏全链或ROM同场景像素等价。
- 编译/工具失败保留：首次纵翻替换命中另一个更早sheet.pixel函数，vflip/fh不存在而check exit101，改为限定draw_actor_flips函数后编译成功；首次fixture cp/mkdir相对cwd重复firered导致include_str缺文件/target编译失败，改绝对路径并清理仅本轮创建的空目录后通过。两次辅助tail/head重复相对cwd找不到文件，未修改源码。首轮ROM采样直接读原ROM，严格verifier后续执行隔离副本且输入hash保持；没有改原ROM/ss1。
- 本轮未修改data，沿用前轮446项数据与原独立CPU解释器证据，不冒称重跑。保护m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。仍缺Player/Camera独立动画clock、完整free-AI/effect物理回调调度、Obstacle原生blink/完成时序、部分特殊动作、完整现场flags/snapshot、自然Quest Log事件与输入钩子及Continue回放/UI、全部主支线/活动剧情连续新游戏与平台验收。未提交/部署，目标保持进行中。


最终验收补充：最终源码完整app exit0，2314通过/0失败/11忽略，210.16s（assets/recreation-npc-clock-full-app-final.log）。包含4项native_npc_clock、更新后3项native_picture_bank与原失败遮挡测试；前轮失败log保留。最终Web wasm、Linux 19callback实际Sapphire动画采样和248帧原版Oak严格fixture核对均通过，三张最终PNG已查看。receipt：assets/recreation-npc-clock-acceptance.json。本轮数据源码未改，446项为此前证据，不冒称新重跑。所有本轮运行结束，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前完成NPC独立clock和主要动作接入；Player/Camera及完整free-AI物理排序、Obstacle回调时序、自然Quest Log和全剧情连续验收仍未完成。未提交/部署，目标保持进行中。


### 2026-10-10 砍树、碎岩的原生 END 等待、闪烁与完成边界

- 此前实现轮已修改障碍物回调并启动验证，上一状态说明轮仅报告进度、没有新增实现。本轮核对当前源码与终态日志，完整 app session33568 读取到 exit0，补齐验收证据与台账，不把状态说明视作功能进展。
- ObstacleBreak 不再用图片总时长加32帧提前结束。NPC 持有独立 phase/delay：动作开始按原 SetAndStartSpriteAnim 选择1并 Seek(0)、解除 paused；先等待 AnimateSprite 执行 END，下一 callback 观察 END 并设置 delay32，再下一 callback 才首次翻转 sprite_invisible。最后一次翻转强制隐藏，另等一个 callback 才设置 held Finished。MovementAction_Finish 不置 paused；后续脚本 StepEnd/冻结独立处理。移除旧 elapsed 绘制闪烁桥，render 使用实际 sprite_invisible。
- 原版 event_object_movement.c:7134-7192、9171 对应行为通过原 ROM CPU 实测。新增 obstacle_animation_cpu.c / verify_obstacle_animation_rom.py 与 docs/regression-obstacle-animation-rom/trace.csv、README.md。两种动作各80帧，共160帧，每帧14项动画/可见性/held完成/phase/delay输出严格一致；Game 矩阵逐项比较。树 END25、等待26、首次隐藏27、最后闪烁58、完成59；岩石分别33/34/35/66/67。trace SHA256 a30cd17ba3f832d24d172c433adb6a3529f1551a814a1c9465d5a1226c6c6911。
- CPU 探针使用只读 Pallet state 的隔离 ROM 副本，控制活对象的 RAM held action、sprite data 与动画指针；程序数据来自原 ROM，opcode 未改，直接调用期间屏蔽 IRQ。usingSheet 仅用于图片索引诊断，不是图片拷贝或同屏像素证明。8帧程序在 ROM 有三个字节相同副本，选择第一份不证明符号绑定。严格复现器通过并保持 ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入state SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b。
- 最终专项4项通过/0失败(0.46s)，完整 app 2315通过/0失败/11忽略(210.44s)，Web wasm 编译通过(5.68s)。日志 recreation-obstacle-clock-target-final.log、full-app.log、web.log。数据源码本轮未变，446项为前轮结果，没有冒称本轮重跑。Web 仅编译，尚未浏览器画面验收。
- Linux 重建后私有 m36 副本定位华蓝市树前，仅重置 FLAG_TEMP_13，保留已有喷火龙 CUT/徽章；实际 A/YES 走原 Cut field-effect/script，而非直接调用移除动作。58次动画采样、31次 delay<32 的 phase2 采样严格交替隐藏/显示，最终真正移除并保存 FLAG_TEMP_13。first/last/blink_off/blink_on/removed 五张240×160截图已检查。此为受控 Continue 剧情点，不是新游戏自然抵达，也不等同原 ROM 同屏像素；未声称 Linux 自然碎岩场景已验收。证据 recreation-obstacle-clock-cli/acceptance.json。
- 失败保留：首轮8帧程序唯一性假设失败，改为允许字节相同的 ROM 副本；首次探针因该失败缺输入退出2，成功复现器独立重跑。两次 Game 矩阵在59帧仅 held Finished 错，因为测试创建未绑定 object_slot 的 task；诊断后按真实 owner slot/generation/epoch 绑定，未改 runtime 时序或放宽断言。失败日志 target.log、target-current.log 与 ROM initial 目录保留，最终以 target-final 与 rom-verified 计。mGBA 启动 DMA warning 不用作通过证据，逐项输出和 verifier 终态才是依据。
- 汇总 receipt：assets/recreation-obstacle-clock-acceptance.json。protected m36 SHA256 仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。本轮没有提交或部署。剩余 Player/Camera 独立动画 clock、完整 free-AI/effect 回调调度、完整现场快照、自然 Quest Log 事件与输入录制及 Continue 回放/UI、从新游戏覆盖全部主支线/活动剧情和各平台验收；完整复刻目标继续进行中。


### 2026-10-10 隐藏剧情相机的独立动画与原地踏步（验证进行中）

- 上一 goal turn 补齐了障碍物修正的终态验证/台账，为验收进展。本轮实际修改 CameraEventState 与其 held callback：原 SpawnCameraObject 使用 Youngster graphics、movementType FaceDown(8)，只是 invisible=true，并非无动画或 Invisible AI。新增原生 ObjectAnimation 与初始化/推进/冻结备份/错误字段；spawn/Continue 按原 facing Start，Continue 重建 sprite phase 而非恢复旧 cursor/delay。
- 相机 Walk/Slide/PlayerRun/Jump 实际选择方向/速度程序并 unpause，落地在本次 Animate 前 pause；原来被忽略的 WalkInPlace 已执行，Slow 在奇数倒计时增加 animDelay，原地步结束 pause。原地跳中途转向用 plain SetStep。inanimate 跳过 SetStep 但仍运行已有程序；FacingLocked 后用视觉方向选程序。普通首次 callback 执行 face 动画。相机每个实际物理精灵回调后推进一次，wrapper 只补未推进的活动相机；battle 不补推进。其余 Player/free-NPC/effect 调度仍未统一。
- ScriptMovement StepEnd 现在冻结相机并备份 paused；lock/lockall 对已有相机执行原 FreezeObjectEvent 规则，held active 不冻结，发出新相机 held action 先解冻还原，release 对所有相机还原 paused。debug_server_state 新增 camera_objects 诊断，输出真实 phase/image/paused/error/坐标/frozen，未修改用户画面流程。
- 新增3专项，camera 过滤最终21项通过/0失败(3.46s)，包含连接地图多相机/slot复用/碰撞/高程等旧测试。新测试用原 Oak 248帧9字段轨迹验证共用 held 动画；显式确认 Oak/Youngster table 相同。该证据证明通用动作路径，不声称 CPU 采样的是原版相机场景。另覆盖原生 inanimate 后连续滑行和 Continue phase 重建、空闲 face/冻结恢复/32回调 slow WalkInPlace。首次专项2通过1失败是测试假设第一腿图片5，实际 paused cmd1 经 animPos{1,3,0,2}换腿到cmd2、原 GoNorth FRAME6；按原程序与位置表改为6，没有修改运行时或缩小断言。失败 target.log 保留，target-current.log 为最终21项。
- 当前 Web wasm 已通过(5.74s)，app 初步 check 通过(3.69s)。最终完整 app 仍在 session96734，Linux debug-server 实际 Bill PC 流程仍在 session11057；终态待补，不把启动或截图片段当完整验收。Linux 使用私有 m36 relocated SeaCottage4,6、TEMP_2 已进入机器的受控剧情点，实际 A 运行原 CellSeparator 脚本，无直接动作调用。待收齐往返平移、冻结等待、真正移除与剧情完成旗标。
- 本轮 data 未改，446项为此前证据；未提交或部署。Player独立动画/完整free-AI与effect物理顺序、部分特殊动作、完整现场对象快照、自然Quest Log录制/Continue回放、全部主支线/活动连续新游戏与平台验收仍欠，完整复刻目标保持进行中。


最终验收补充：最终源码完整 app session96734 已 exit0，2318通过/0失败/11忽略，245.08s（assets/recreation-camera-clock-full-app.log）；camera专项21项与Web wasm编译(5.74s)通过。Linux session11057 首次真实输入剧情运行 exit0，887次相机采样/8坐标/120未暂停/726冻结，无动画错误，原脚本完成相机移除、写 HELPED_BILL 并清 TEMP_2。截图复查发现首次waiting采集条件只按paused取了出生后的静止画面，并非机器前等待；保留首次成功状态证据及三图于cli/initial-capture，修正采集条件为位置6,4且frozen、pan为移动到6,4，再运行session93146至exit0，同样887次/8坐标通过。最终pan/waiting/completed三张240×160PNG均已查看，确实展示平移、机器前等待与结束。仅修改本轮验证采集脚本，没有改变Game或重复完整回归。最终Linux日志recreation-camera-clock-linux-current.log。

汇总receipt：assets/recreation-camera-clock-acceptance.json；范围说明：docs/regression-camera-animation/README.md。保护m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5；本轮所有验证进程已结束。原版证据仍是通用Oak held动画，未采集原版比尔相机场景CPU/同屏像素。数据446项为此前结果，本轮未重跑；Web仅编译。Player动画及完整调度、自然Quest Log、所有剧情从新游戏连续及各平台验收仍欠，完整复刻目标保持进行中。未提交/部署。


### 2026-10-10 玩家独立动画状态与原版图片表（最终验证进行中）

- 上一轮完成隐藏相机动画并收齐2318 app/Web/Linux验收，为实际进展。本轮实际新增 Game.player_animation/graphics/每帧推进/冻结备份/错误状态，普通输入与脚本 Walk/Slide/PlayerRun/WalkInPlace/Jump/Face 共用原解释器。转身、墙撞、推石原地步和普通走路在动作入口选择程序，结束在Animate前 pause；原地跳中途转向 plain SetStep，ledge启动Go/落地pause。inanimate跳过图片选择但继续既有程序，facing lock按visual direction选方向。StepEnd备份paused、发出新动作/普通avatar动作/释放还原。teleport/fresh warp/Continue重建phase，连接地图保留phase。
- 常规 draw_player 读取原图片表/动画image/h/v flips及原宽高/中心anchor，使用 Red/Green normal/bike graphics，替换普通位移推算。跑步真正选20方向组，原 RunSouth程序9×5、10×3，首次8callback逐图片验证。Surf、Fishing、show-mon toss仍有既有专用绘制桥，DoorWarp入门stage1仍暂留旧task选图；Spin/其他特殊Avatar/完整实际sprite调度与palette槽行为未在本轮宣称完成。普通free player目前在其现有阶段选/执行后由wrapper推进，held player在physical sprite pass后推进一次，尚不是完整所有对象/effects调度。
- 三项初步 native_player_clock通过(0.53s，target-final.log)：原Oak 248帧9项共用held动画矩阵（显式验证玩家/原Oak前20个program相同，此为通用动作证据，不声称CPU采样是原玩家剧情）；原run 5/3图片并逐不透明像素核对当前实际render；禁用动画后滑行与Continue新phase。另将旧 consecutive_walk_in_place 从无owner的engine多指令夹具改为真实queue_script_movement和held Finished边界，保留完整64帧图片断言。
- 首轮完整app2319通过/2失败/11忽略(208.37s，full-app.log)。连续slow夹具只有script_lock_all而没有真实script_lock，普通input dispatcher清了Finished；补真实锁后专项通过0.17s。博物馆真实脚本失败暴露了运行时错误：此前错误沿用NPC首次callback face初始化，玩家MOVEMENT_TYPE_PLAYER实际调用field_player_avatar.c:126-135的NoMovement2，锁定中不应凭空Face。删除隐式玩家Face初始化，保留输入dispatcher/held动作显式选择，保持Start cursor0，未修改博物馆的7/7、2/2逐帧断言。修正后完整app session48239仍在运行（full-app-final.log），此运行早于下述墙撞delay修正，不能冒称最新源码全量结果。
- 复查发现普通slow墙撞最后callback必须先加delay再Pause，同原MovementAction_WalkInPlaceSlow_Step1；修正此前else-if跳过最后加delay的问题。新增32callback矩阵，普通墙撞与真实scripted Slow action每个完整ObjectAnimation状态对照，且最终paused/delay应为true/2。最终4专项当前session58884（target-current-final.log），最终Web当前session34376（web-final.log）；结果待补。最终源码完整app需待专项通过后运行并收齐终态。
- Linux普通pad首次失败不是按键无效：每次step1在debug输入后额外release callback，16次实际推进32callback走两格。保留initial-input/run.py/trace/三图与失败log，改一次Right按键后14次idle：初始press+release为2callback，总16callback、15次采样，私有m36 Pallet8,10向右一格到9,10，图片8/2、无error，保护m36不变。cli/acceptance.json/current.log通过，两张walking/landed已检查（standing待最终补），不声称原ROM同屏像素、Linux跑步/冲浪/钓鱼验收。这份Linux发生在最终删除隐式锁中face和墙撞delay修正前，最终需重建再采样。
- 两次编辑脚本exact anchor失败且均未写源码；初次walk-target编译错误是误用非导出Locomotion路径，改用实际actor.is_running。新专项初次编译引用其他test内的局部layer、usize/u32相加错误，改真实FrameBuffer与显式转换；首张run像素夹具camera偏移也修正使图片在可见区域。首次矩阵215帧被无script_lock的普通Face改成Go5，补与原锁定场景一致的fixture后通过。所有失败日志保留，没有放宽native字段或图片断言。
- 本轮data未变，446项为既有证据；Web初步编译通过16.24s（web.log），不当作最终Web。保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。完整对象快照、特殊avatar动画、完整调度、自然QuestLog与Continue回放、全剧情连续新游戏及全部平台验收仍欠。未提交/部署，目标保持进行中。


验证纠正补充：修正隐式玩家Face之后的较早完整app session48239已exit0，2321通过/0失败/11忽略，221.00s（full-app-final.log），原博物馆7/7、2/2断言保留并通过；此编译早于最终墙撞delay顺序修正，仍不作为最终源码全量验收。最终墙撞32callback完整状态矩阵逐帧已一致，但新增手算delay2断言错误：已由原CPU核对过的ContinueAnim加载FRAME使用duration-1，最后slow延迟增量后正确值为1，而非2。runtime修正保留，最终断言改true/1，4专项通过0.32s（target-accepted.log）。失败target-current-final.log保留；没有把该失败当验收，也不把此手算纠正说成独立原ROM墙撞CPU证据。

最终Web代码编译已通过20.91s（web-final.log），终态exit0。最终完整app session76856正在运行（full-app-current.log），最终Linux debug-server重建/普通pad session96057正在运行（linux-final.log），待补终态。新增docs/regression-player-animation/README.md说明精确覆盖及限制。目标保持进行中。


Linux最终补充：session96057已exit0，最终debug-server重建后实际一次Right输入+idle，15次采样覆盖16callback，(8,10)→(9,10)，首采样GoRight7/cmd2/delay6/image8/unpaused，末GoRight7/cmd3/delay1/image2/paused；无animation error。最终standing/walking/landed三张240×160截图均已查看，证据cli/acceptance.json与linux-final.log。保护m36 hash保持。四专项和最终Web均已通过；最终完整app session76856仍运行，receipt暂标running、不当作完成。先前delay2手算说明由后续true/1解释替代，全部历史失败保留。


最终验收补充：最终源码完整 app session76856已exit0，2322通过/0失败/11忽略，213.58s（assets/recreation-player-clock-full-app-current.log），包含最终墙撞delay顺序与32callback全状态矩阵、原博物馆断言、真实ScriptMovement两段slow64帧、玩家原248帧共用held轨迹、原run5/3图片/渲染及inanimate/Continue。最终四专项(0.32s)、Web wasm(20.91s)、Linux重建后15采样/16callback真实Right步行与三张最终PNG均通过；receipt已从running更新passed，Game源码SHA256与启动最终验收时一致。所有本轮验证进程已终止，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。

范围仍为玩家普通/主要held动画与normal/bike原图片绘制；原ROM证据为共用Oak held字段，不是原版玩家场景或跑步同屏CPU/像素。Surf/Fishing/show-mon/其他special avatar与DoorWarp选图桥、完整free-player/NPC/effect回调调度、完整现场对象快照、自然QuestLog/Continue回放、全部剧情从新游戏连续与所有平台验收仍未完成。本轮data未改，446项为旧证据，没有新重跑。未提交/部署，完整复刻目标继续进行中。证据assets/recreation-player-clock-acceptance.json、docs/regression-player-animation/README.md；首轮/手算/夹具/采集失败均保留。


### 2026-10-10 冲浪原生动画与速度修正（验证进行中）

- 上一轮仅报告进度，没有新增实现。本轮继续此前未验收的 Surf 改动；核对原版 field_player_avatar.c:510 的 PlayerWalkFast，水上一步改为8回调，B鞋不设置冲浪dash；旧16回调瀑布夹具初步6通过/1失败，改初始步进8后原水流6回调/半格断言保持并通过。
- 骑乘 graphics 选择Red/Green Surf原图片bank，实际图片/翻转来自player_animation。上下水直接Start20..23（不受inanimate SetStep限制），发出动作当帧执行首jump回调；第32回调pause保留delay1，下水保留骑乘图片/blob直到下一任务回调切normal并清理，上水下一回调face。逻辑actor坐标仍在落地提交，不等同原InitJump开始shift；完整调度和自然原版Surf任务采样仍待。
- 新 surf_jump_animation_cpu.c 与 verify_surf_animation_rom.py：8原版held action ×40回调/320行，每帧15字段包含图片/动画、held完成/step、sprite位移和高弧。严格verifier通过，trace SHA256 4ae7f965871c4ef3012aae37d3e910cdae578d51a895bf7ac425c894b77863d9；ROM/state输入前后hash保持。只控制现有Pallet对象RAM/action/动画table，用原ROM程序与callback/AnimateSprite，无opcode补丁；usingSheet用于图片索引，不证明自然Surf任务或同屏像素。证据docs/regression-surf-animation-rom与assets/recreation-surf-clock-rom-verified。
- 初探针将原sprite.h的0x20/0x22/0x24/0x26坐标偏移误写20/22/24/26，最初xyz全0无效；发现后改32/34/36/38重新采样，只将corrected trace入fixture，原输出保留。Game矩阵对前32回调15字段逐项一致，清理断言初次因mount四方向落点有陆地失败；移到海中后dismount在海中触发update_surfing再骑乘而失败。改受控mount海中、dismount陆地四方向且保留真实Route19岸边input流程，不修改runtime绕过on_arrive，也不放宽字段。失败target-current/target-final保留，最终target-accepted在运行。
- 本轮完整app/Web/Linux尚待最终验证，不冒称2322前轮结果覆盖当前Surf改动；data446仍此前证据。没有提交/部署；目标继续进行中。


验证补充：target-accepted仍7通过/1失败，因为Route19预设“陆地”坐标并不适合四方向清理；最终controlled dismount用Pallet8,10四向陆地，mount用Route19海中，矩阵32回调15字段和33清理断言8case通过。surf过滤最终8通过/0失败1.51s（target-land.log），真实Route19海岸input测试未改为受控调用。Web wasm exit0 3.77s。完整app session42919仍运行，不当作通过。

Linux session70751岸边A未触发任何dialog/script，保留initial-a记录并Ctrl-C结束（finally关闭Game），待修复原GetInteractedWaterScript的EventScript_UseSurf入口。改用真实队伍菜单KRABBY第4槽SURF；首次session50809因未等待party entry fade-out而断言失败，保留initial-menu-fade.log，采集脚本等待40回调后通过。最终session22668 exit0：218采样，无动画error，mount20/pic9、dismount21/pic10、原8callback水上一步、回岸后normal；shore/mount/surfing/dismount/landed五PNG均已查看。private m36副本，仅重定位，不改已有party moves/徽章；protected SHA256保持。不是新游戏或原版同屏比较。receipt暂标full-app-running：assets/recreation-surf-clock-acceptance.json。没有提交/部署，目标继续进行中。


首轮完整app session42919 exit101：2320通过/3失败/11忽略214.55s（full-app.log）。三个失败route3_route4_connection_roundtrip、fuchsia_city_koga、celadon_fuchsia_west_loop皆偏一格；核对原overworld.c:878-895表明GetAdjustedInitialTransitionFlags在surfable入口自动Surf。连接夹具含水格，旧固定16推进在8速下多走一格，不是运行时连接坐标错误。仅这三组fixture按当前g.surfing选择8或STEP16，每个原map/tile断言保持；native速度不回退。route3_route4专项1通过0.32s，fuchsia过滤4通过0.71s（connection.log、fuchsia.log）。最终完整app session26314仍运行（full-app-final.log）；receipt更新full-app-final-running。Web/Linux成功对应相同runtime，最后只改tests。本轮目标进行中；岸边A Surf询问入口缺失、waterfall原脚本问询桥、特殊avatar与逻辑jump起始coords、完整调度及全剧情/平台验收仍欠。


最终验收补充：完整app session26314 exit0，2323通过/0失败/11忽略，246.98s（assets/recreation-surf-clock-full-app-final.log），包含全部原落点连接断言、8case原Surf15字段与第33回调清理、真实海岸/party/瀑布测试。8专项、原ROM320callback严格verifier、Web wasm3.77s、Linux218采样真实队伍菜单及8callback水上步/下水均通过；五PNG已查看，protected m36 hash保持。receipt源码hash核对后更新passed，所有本轮会话已终止。Web仅编译，data446旧证据没有重跑。本轮完成Surf图片clock/速度与上下水动画边界，仍缺岸边A询问入口、自然原版任务/像素、逻辑起跳坐标及完整调度、其他特殊Avatar、QuestLog、全部剧情连续新游戏与各平台验收。未提交/部署，完整复刻目标继续进行中。


### 2026-10-10 岸边A按钮Surf原脚本入口（验证进行中）

- 上轮完成Surf动画/速度，2323 app通过，为实际进展。本轮核对原field_control_avatar.c:599-613与data/scripts/surf.inc，新增原EventScript_UseSurf/CurrentTooFast engine roots，经现有extract_object_scripts.py提取完整closure。实际A dispatch放在NPC/bg/furniture之后；FAST_WATER且PartyHasMonSurf先拒绝，不要求徽章；普通Surf要求BADGE05、party/not-surfing、既有shore/elevation predicate。原文本/YESNO/checkpartymove/昵称buffer/fieldarg/release/end均走现有executor，不另建简化询问。
- run_field_effect实现FLDEFF_USE_SURF，start音乐+已有task，direct入口hold0/fade16，去除party返回黑屏/淡入；party入口仍走既有fade。UseSurfEffect1真正freeze非player NPC/Camera sprite animation（held active不冻结），结束解冻并face。
- 3项surf_interaction真实A测试通过0.58s：B取消并release不骑乘；YES+正确KRABBY槽1/原used文本/完整效果；无badge、无move、已骑乘、面对陆地不触发；Seafoam fast-current无需徽章优先拒绝。补taskfreeze/restoration后surf过滤11项通过0失败1.57s（target-final.log），包含原8case15字段fixture与海岸party/瀑布旧测试。完整data446通过3.15s，本轮真正重跑（data.log）。
- 提取器重跑另改变triggers/map_references中的旧Cinnabar拼写别名、HoOh记录，属在途已有数据，已从本轮before快照精确恢复；objects仅engine根改变，全部9既有engine entries逐JSON核对不变。before快照、extract.log保留，不声称全仓库--check一致。旧测试对FLDEFF_USE_SURF“不支持”断言改实际支持且direct hold0/fade16，FLASH不支持断言保留。
- 完整app session80166、Web session20466、Linux session77137已启动，待终态。Linux私有m36 Route19岸边现有KRABBY SURF/徽章，不改原存档，计划真实A询问/B取消/YES/used文本/水上8callback/返回下水。receipt暂verifying，docs/regression-surf-interaction/README.md注明证据范围。未采原ROM自然A/YES任务或同屏像素；既有shore predicate仍不等同完整GetCollisionAtCoords，QuestLog、起跳logical coords、toss/完整scheduler、所有剧情连续新游戏及平台验收仍欠。未提交/部署，完整复刻目标进行中。


验证补充：Web wasm session20466 exit0 4.14s，data session39954 exit0 446项3.15s。Linux初次session77137 exit1不是取消逻辑失败：截图文字只到“Would you like to SURF”未画YESNO，trace shown52/53，固定200callback不够当前文字速度，B用于跳过文字而不是取消。保留initial-printer/run/trace/prompt/linux.log，只改采集等待400callback，不改游戏。最终session66967 exit0：178动画采样无error，实际A→原深蓝水询问+YESNO→B取消→再次A/YES→KRABBYAAAA昵称usedSURF→无菜单淡入的mount→8callback水上步→返回/Up下水，最终Route19(15,13)normal，所有script/dialog结束。prompt/cancelled/used-surf/mount/surfing/dismount/landed七PNG均查看。protected m36 SHA256保持cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。full-app session80166仍在运行，receipt暂full-app-running，不把启动或阶段通过当全量验收。


最终验收补充：完整app session80166 exit0，2326通过/0失败/11忽略，230.03s（assets/recreation-surf-interaction-full-app.log），包含原Surf 8case15字段、三项新interaction、所有原连接/party/剧情回归与修改后的实际field-effect支持。源码SHA与启动验证时一致，receipt更新passed：assets/recreation-surf-interaction-acceptance.json。最终11项Surf专项、完整data446、Web wasm4.14s、Linux178采样A询问/B取消/YES完整上下水与七张PNG均通过，所有本轮session终止。未采原ROM自然A/YES场景CPU或同屏像素；仍缺完整collision谓词、特殊toss/其他Avatar动画、起跳logical coords与全部调度、自然QuestLog/Continue回放、全部主支线/活动连续新游戏及各平台验收。本轮未提交/部署，完整复刻目标继续进行中。


### 2026-10-10 原版攀瀑询问与WalkSlower任务边界（验证进行中）

- 上轮完成岸边Surf原脚本，为实际进展。本轮去掉A-waterfall早于NPC/bg的notice/direct-effect桥，GetInteractedWaterScript在Surf/current分支之后、NPC/bg/furniture之后，用BADGE07与SurfingNorth分派EventScript_Waterfall或CantUseWaterfall；无WATERFALL由原checkpartymove跳CrashingDown。新增两engine roots来自原field_moves.inc，existing engine/非engine JSON逐项不变；触发/引用数据从before快照恢复，保留在途旧Cinnabar/HoOh数据。run_field_effect接FLDEFF_USE_WATERFALL，原询问/B取消/YES/昵称used文本/release走executor。
- 原UpdateWalkSlowerAnim与此前原ROM slower.csv证实16th pixel在31回调完成，不是旧WATERFALL_STEP_FRAMES32。攀瀑发出WalkSlower方向程序并同帧先移动1pixel，后续隔帧移动，31落地pause，下一task回调观察完成再续下一格或结束；最后任务解锁回调仍占field，不吞pad。8格抵达原坐标13..20，每格间隙31断言替代旧31..33容忍。逻辑coords仍落地提交，未冒称完整native ObjectEvent/Task调度。
- 初waterfall2专项0.29s通过；加取消/非North拒绝与31callback逐像素native slower fixture+Sprite animation/pause测试后4专项通过0.32s。最终31状态：Surf program5/pic1，frame31 paused/delay30，下次task先move第17pixel；顶部31pause、下一callback结束。此为共用原移动CPU fixture与图片程序证据，不是原瀑布自然场景CPU。data446通过3.15s，Web较早源码4.42s通过。
- Linux初session56595断言gfx2失败；最初推测起点17,21非水，随后逐map.bin/attributes解析证明16..18列y21确为MB_POND_WATER0x10/elevation1。真正缺陷是Continue/enter_map已derive surfing却未同步player_riding/blob/bank。修正update_surfing相等分支也同步骑乘与blob，地图加载之后调用并在gfx改变时reset clock；到陆地清骑乘与blob。新增男女Continue水池/原Surf gfx2/9及离水正常bank测试。初avatar失败log/trace保留initial-avatar，未改map素材或原m36。
- 修正avatar后4专项0.49s通过（target-avatar.log），新增Continue测试target-accepted session41938仍运行；较早完整app session6199仍运行，不代表最新avatar源码；Linux重建后session32095在执行真实A/B取消/YES/攀瀑私有m36。最终完整app与Web需再验。未提交/部署，完整复刻目标进行中。


验证补充：新增Continue男女测试后5项专项通过1.12s（target-accepted.log）。首完整app session6199 exit0 2328通过/0失败/11忽略236.11s，为avatar同步之前源码，不冒称最终。avatar同步后的Web session84863 exit0 3.29s，第二完整app session46793在full-app-final.log运行。Linux session32095 exit0：真实base水池Continue立即Surf gfx2/Up image1、A询问/B取消/YES、HORSEA昵称used、334采样攀8格至17,13，输入m36 hash保持。

五PNG检查发现实际渲染问题：climbing时人物在瀑布中而blob仍固定底部，pre-blob保存此状态/trace/acceptance/log。原field_effect_helpers.c:1046-1073 CreateBobbingEffect在BOB_PLAYER_AND_MON每Sprite回调同步blob x/y到player；get-on/off BOB_MON_ONLY才固定水面。draw_surf_blob现按player px/py逐像素跟随骑乘，仅surf_effect/stop_surf时使用blob水格；Waterfall overlay推进blob clock，之前被overlay门槛停住。新增全opaque图像位置与下水固定位置对照，6项最终waterfall专项通过1.16s（target-blob.log）。Linux重建后session50882重新采集，最终完整app/Web仍需重跑最新blob源码，receipt暂verifying-after-blob-fix。没有把初截图问题当验收通过，所有失败/旧成功范围保留。docs/regression-waterfall-interaction/README.md。


最终源码验证补充：第二完整app session46793已terminal exit143，没有test result，不记为通过，原因未证实（frlg.close仅terminate其自身proc）。先前描述“在运行”由此终态替代；日志保留full-app-final.log。最新blob源码Linux session50882 exit0，334采样完整A/B/YES攀至17,13，climbing/completed两PNG重查确认blob与player同行，之前三prompt/cancel/used仍已查看且未变，protected hash保持。最新完整app session31275运行full-app-accepted.log，最新Web session54955运行web-accepted.log。receipt标final-full-running；启动重验依据为已改blob源码和旧handle明确143终态，不因观察超时重启。没有提交/部署，目标进行中。


最终验收补充：最新源码完整app session31275 exit0，2330通过/0失败/11忽略，233.42s（assets/recreation-waterfall-full-app-accepted.log），包含新三项waterfall取消/31callback/Continue、blob全opaque像素测试及全部原Surf/party/剧情回归。最新Web session54955 exit0 1.96s（web-accepted.log），6项waterfall专项1.16s、完整data446项3.15s均通过。Linux最新blob版session50882已exit0，334采样真实A/B取消/YES/HORSEA used攀8格到17,13；五最终prompt/cancelled/used/climbing/completed PNG已查看（后三种旧/新climbing前后证据保留），blob确实跟随。protected m36 hash保持，receipt源码hash与启动时一致，更新passed：assets/recreation-waterfall-acceptance.json。所有本轮session已终态；第二full143没有结果，不作为通过。

当前实现范围为原攀瀑交互脚本/31回调动作与任务完成边界、map-entry/Continue骑乘图形及blob恢复、骑乘逐像素blob跟随与clock；仍缺原自然瀑布场景CPU/同屏像素、原起跳/步进logical coordinate时点和全部对象任务调度、其他special avatar、完整水边collision（仍有直接步行入水兼容）、自然QuestLog及Continue回放、全部主支线/活动从新游戏连续与平台验收。没有提交/部署，完整复刻目标继续进行中。


### 2026-10-10 水边碰撞原版顺序与实际Surf导航（验证进行中）

- 上一轮仅核对并报告进度，按goal审计为no-progress；本轮恢复在途水边碰撞修正。Collide移除party knows Surf绕过碰撞，统一FieldCollision先raw collision/undefined/连接/单向阻挡，再cached elevation，再对象；方向behavior使用virtual grid。岸边Surf询问要求cached3及ElevationMismatch，StopSurf仅转换ElevationMismatch且目标3、当前位置无active兼容高程对象（包括invisible）。未声称完整native range/camera任务限制。
- 新3项water_collision测试通过0.33s：会Surf也不能步行入水，实际A/YES后8callback水步；hard collision先于高程，高程先于对象，缓存高程/0/15；hard wall/invisible shore object/Seafoam单向阻挡不可下船。最初surf过滤12通过1失败（旧AlreadySurf夹具直接走水），改为合法水上map entry，最终13通过0失败1.29s。旧elevation测试改实际A Surf且保留raw碰撞断言，1通过0.26s；Seafoam outlet原raw可走断言改ElevationMismatch+Surf转换，其负向bank断言保持，5通过0.43s。
- frlg.nav_to(water=True)不再假设party Surf允许步行入水：真实face/A原询问script后等待上下水动作，水路小步闭环防8callback超走；debug_server_state添加surfing/water_action观测，不添加调试状态注入。BFS水路规划仍仅候选，实际HM拒绝视为失败，不能warp绕过。
- 完整app session28328、Linux私有m36 Route19闭环session22580已启动；Web session8543 exit0。最终app/Linux仍待验证，所有启动/局部通过不视为最终验收。无data变更/重跑、没有提交/部署，完整复刻目标仍进行中。

验证补充：Linux session22580 exit0，实际pad步行入水拒绝→water=True导航实际A确认Surf→准确15,16→回岸15,13完整清理，三个PNG均已查看；没有修改existing party/moves/badges。Web5.79s通过。full-app session28328仍live，无结果；运行后仅修改源码注释，不改变行为。receipt暂full-app-running并钉住runtime/driver SHA；docs/regression-water-collision/README.md记录native范围/fixture迁移/实际运行限制。没有提交/部署。

最终验收补充：完整app session28328 exit0，2333通过/0失败/11忽略，226.30s（assets/recreation-water-collision-full-app.log），覆盖3项新增collision及既有Surf/连接/party/剧情回归。最终Surf13、elevation1、Seafoam5专项，Web wasm5.79s与Linux真实pad/A Surf/精准水格/完整回岸通过，三个PNG已查看。源码只有验证启动后注释调整，runtime/driver SHA核对一致；receipt更新passed。protected m36 hash保持。所有本轮会话terminal，没有提交/部署。

当前完成碰撞优先级、移除party Surf步行绕过、缓存高程询问及invisible对象上岸限制、导航实际HM转换。仍缺native movement range/camera全部限制、原自然水边场景CPU/同屏、完整对象/任务/特殊Avatar、QuestLog自然录制与Continue回放、全剧情从新游戏连续及全部平台验收；完整复刻目标继续进行中。


### 2026-10-10 Quest Log原ROM动作录制CPU矩阵

- 上轮水边碰撞完整2333通过并完成Linux/Web验收，为progress。本轮从实际Game审计确认quest_log仅保存SceneBank，未持有RecordingScene或自然field-input捕获，Continue无回放owner；CutRecording、StartRecordingInputsAfterDeferredEvent、SetUsedPkmnCenterQuestLogEvent仍空操作。现有module通过不能证明实际回顾可用。
- 新quest_log_actions_cpu.c执行原BPRE Thumb函数，15阶段采完整256-byte action buffer及index/delay/state：初始face/input、tick3、face去重/新face、lock阻止tick/player/NPC、lock期间masked input与nextdelay1、显式duration绕lock、graphics绕lock、unlocktick、NPC、重复walk、32满缓冲tick停止。源码与retail反汇编核对routine地址；lock实际0x03000f9c，最初编辑时占位0x03000e3c已在第一次运行之前纠正，没把错误地址采样当证据。
- 临时审计checkout无ELF/map且系统无ARM objdump；system Python无capstone，记录初尝失败，使用隔离/tmp/firered-quest-log-disasm venv装capstone仅作本地反汇编。初受控probe直接加载existing ROM/state，无ROM地址写入；后strict verifier必须隔离ROM/state副本，前后校验输入hash。ROM/state及protected m36均hash保持。
- verify_quest_log_actions_rom.py重采15阶段、逐CSV及256-byte bin严格匹配，另断言原mask0x00ff00f3和duration原bytes，通过。新Rust测试每阶段逐active action数据/时长/type及index/delay/state与CPUfixture一致，quest_log过滤29通过/0失败0.00s（assets/recreation-quest-log-actions-target.log）。证据docs/regression-quest-log-actions-rom，最终原采样assets/recreation-quest-log-actions-rom-verified。
- 本轮增加原ROM证据与回归测试，未改runtime，未重跑全量app/Web/Linux，不冒称新完整验收。仍需把精确live对象snapshot/事件policy/自然输入与movement/gfx录入Game，再接Continue状态回放/UI及恢复最终save；其他special avatar/全部任务调度、全剧情新游戏连续及平台验收仍待。无提交/部署，完整复刻目标继续进行中。


### 2026-10-10 Game侧Quest Log场景状态备份接口

- 上轮新增15阶段原ROM动作录制CPU证据与29项回归，为progress。本轮核对actual Game存储：完整ObjectTemplates/FlagSet/VarStore已有，尚无全部native object flags/playerCopyableMovement、实际warpId及100-byte rematch owner；不能把其缺失状态默认为0冒称准确现场。
- 新capture_quest_log_scene_state连接Game实际map_numeric/保存logical coords、64slot模板、288flags/256vars与party/14-box occupied count；先prepare原MON_COUNTS/4 rematch words/layout vars再capture。调用者必须提供native warpId、16 exact ObjectState及100 rematch bytes，避免sprite插值、目标坐标guess warpId或trainer-name readiness list替代原array。参数无效在所有save vars写入之前拒绝；此方法不做event admission、不创建scene、不改history。
- 新Game测试：2party含HP0和egg、3PC含egg、dex为空，count2/3；rematch0/15/16/63打包且64/99不入备份；signed template(-5,9)、temp VAR与special VAR_RESULT、全部flags/vars/templates与supplied objects保留，start type1/2与warpId5/-1；invalid type前后native vars完全不变，history空。exact objects来自先前Pallet原bin，仅证明传入记录不丢失，不是当前test Game的自然对象快照或完整原scene字节比较。
- 单项target1通过0.30s；全部quest_log过滤31通过0失败0.33s（assets/recreation-quest-log-scene-owner-all.log），Web wasm exit0 2.16s。本轮没有重复完整app、Linux自然recap或data测试；2333前轮完整结果未冒称新增入口验收。docs/regression-quest-log-scene-owner/README.md。
- 场景状态备份接口已完成，但自然Gameplay尚不调用；必须继续实现精确对象/warp/rematch owners与事件录制lifecycle、动作/输入hooks、Continue回放UI和最终save恢复。没有提交/部署，完整复刻目标继续进行中。


### 2026-10-10 原生warpId与电梯目的地保存（验证进行中）

- 上轮完成Game scene状态备份接口/31QuestLog tests与Web，为progress。本轮将location.warpId接入真实Game事件、coordinate entry和SaveState。动画发起保存target id，到map switch之前一直保留source id，进入目标map前更新以供map scripts/QuestLog capture读；门/fade/stairs/fall/escalator/direct event共享路径，普通coordinate/connection/heal/fieldmove/ferry为-1。Continue保留ID和当前pos，legacy absent不猜入口。
- script formatwarp支持map-only、ID-only、XY、ID+XY；validID优先，其后validXY，再center，native signed-byte转换。dynamic origin取真实source event index，目标warp dynamic return时记录，不依赖Elevator字符串。新保存originID/selected dest/id，Continue不丢已选楼层；原SetWarpDestinationToDynamicWarp仅copy，旧consume行为改保留，下一次dynamic entry覆盖selection，newgame清旧数据。Game仍是两字段origin/selection表示，不声称原WarpData整体字节一致。
- 初命令误在repo root跑cargo exit101/no Cargo.toml，保留target.log，切firered正确cwd后原warp24通过2.31s。新tests首次25通过1失败：误把Route1 north预期Pallet，实际events up Viridian offset-12/down Pallet0；修正预期且metadata=-1断言保留，26通过2.35s。旧dynamic consumed断言依据原overworld.c复制不清除改为Some，地图/落点断言保留。最后统一dynamic origin validID坐标优先、强化新return位置断言后启动最新全量，不能把早target当最终源码验收。
- data新增optional metadata/legacy/signed范围测试，447通过0失败3.12s；Web最新20.45s通过。Linux session5357 exit0：私有m36只重定位Pallet6,8，真实Up进门4,8/ID1，80callback map-switch身份检查，walk4,7/save/Continue仍4,7/ID1，实际出门Pallet6,7/ID0，五PNG已查看、无animation error，protected m36 hash保持。不是fresh-game或原CPU同屏。
- 最新full app session2833仍live，在assets/recreation-warp-identity-full-app.log；未冒称完整通过。所有其他session已terminal。docs/regression-warp-identity，scene-owner当前文档更新warpId来源。无提交/部署，完整复刻仍进行中；精确objects/rematch owner、自然QuestLog录制/Continue回顾和完整剧情/平台仍欠。

最终验收补充：完整app session2833 exit0，2337通过/0失败/11忽略，207.18s，包含最新dynamic origin ID优先落点、全部formatwarp与door/Continue metadata、scene-owner capture以及既有全剧情/战斗回归。原26target是final consolidation之前的范围，最新完整suite覆盖最终source；data447与Web20.45s/LINUX实际5stage80callback/5PNG通过。source/save SHA核对一致，receipt更新passed，所有本轮会话terminal，没有提交/部署。

本轮完成实际地图入口warp身份、可保存的动态origin/选层目标及ID、原macro形参形式/索引优先级、QuestLog从Game取warpId；Game仍没有完整原WarpData字节owner与自然QuestLog录制/ContinueUI，exact live object/rematch以及全任务调度/特殊Avatar/全剧情新游戏连续/全平台仍待，完整复刻目标继续进行中。


### 2026-10-10 原版再战六槽数据与实际队伍选择（验证进行中）

- 上轮只是进度核对，为no-progress；本轮恢复再战修正。新extract_native_rematches.py保留221行全部六trainer槽、SKIP和终止0，原版ROM唯一地址0x0845318c整表3536byte一致，包含map group/num；table SHA256 5ed90d881a855d70c7873f89c7ec1ae497a2121baf9d9add233eb6d48ec48692。前序首次probe错读trainers.h无法找BEN常量，改opponents.h后通过，本轮再次--check/--rom通过。不是原自然VS SEEKER任务时序证据。
- NativeRematches按个体trainer击败flags与原selected-tier单次剧情gate选队，保留SKIP；Game脚本再战及A交互fallback均改用原规则，ShouldTryRematchBattle从rematch_wins改读base defeated flag。旧win计数保留统计，不决定这两条开战路径。BEN slot2 SKIP/slot3 Fuchsia；CHAZ slots1..4 SKIP/slot5 RS-link gate，原旧注释错误已修。
- TrainerRematches新严格100-byte/local-ID类型，完整serde及错误长度拒绝，尚未接入Game/Save owner；不能冒称待再战状态可Continue。data449通过0失败3.13s；初app rematch五通过0.60s后新增实际CHAZ script gate/zero-wins选CHAZ_2测试，最新full app session17021仍live，Web session待终态。docs/regression-native-rematches。没有提交/部署。
- 剩余native100slots自然owner/随机响应/可见7x5/无eligible保留charge/地图reset及100step过期/response与idle tasks；目前vector ready和开战前consume尚在，QuestLog自然录制/Continue回顾、全部对象/任务/全剧情连续/全平台仍待。完整复刻目标继续进行中。


最终验收补充：full app session17021 exit0，2338通过/0失败/11忽略241.88s，覆盖CHAZ实际script slot5 gate/zero-wins选CHAZ_2及BEN完整各剧情gate/击败flags/误导wins99；data449通过3.13s、Web session39430 exit0 8.42s，原221row/3536byte verifier通过。source SHA与测试期间一致，protected m36/ROM hash保持；git diff --check通过，receipt assets/recreation-native-rematches-acceptance.json标passed（范围仅六槽数据与实际队伍选择，不包含native readiness owner/task时序）。所有本轮session terminal，没有提交/部署或新Linux视觉运行。下一步100 local-ID自然owner及Save/Continue/过期/切图/随机响应，完整复刻仍进行中。


### 2026-10-10 VS SEEKER native local-ID状态owner与保存（验证进行中）

- 上轮六槽原数据/实际开战队伍已完整2338通过，为progress。本轮Game移除ready-name Vec，使用100-byte TrainerRematches/local ID；SaveState保存全部raw100及high-byte expiry，legacy absent默认0，Continue独立map路径保留；正常warp/connection clear全部raw、CHARGING/high但保留low charge，新游戏清旧数据。QuestLog capture从Game owner读raw100，不再caller传入（exact16 objects仍需要caller，未自然录制）。
- VS用原7x5 logical范围/active当前map+live slot，未打过不抽RNG，fought/candidate每instance抽Random()%100，29 NO/30 YES，duplicates先抽再沿用首visible答复，接受后标记当前map同trainer offscreen实例。无eligible保留charge/RNG/raw，拒绝不清旧raw；回应YES设CHARGING/high0，use后low0。实际on_arrive步进high到100即清所有状态，与bag是否持有独立。Script owner/local-ID及VAR_LAST_TALKED check，开战不consume，victory清匹配实例及LastTalked。
- 初compile ObjectEvent index误传owner API E0308，第一次修正误cwd未编辑，第二compile仍101；corrected编译运行后4pass/2fail：second NPC没live slot，Continue面对Down单Right是turn且未等step。修fixture实际spawn/reset slots、Right facing+20callbacks，保留所有旧范围/coords/state断言；最终6pass0fail0.80s。data449通过3.11s，Web session64148 exit0 7.51s；full app session60266、Linux session41245 live，不能提前视验收。Linux actual CALVIN base战/VS真实bag use/SaveContinue目前ready/continued已采，100实际步仍运行。docs/regression-rematch-owner。没有提交/部署。
- 仍缺原use field-effect任务与15/16/11 beeps/48responsewait/NPC responses/raised-hand idle及随机face-reset draw；目前state规则不声称这些native task RNG/timing一致。propagate/clear使用current NPC instances，未完整未spawn template owner。QuestLog exact objects/自然动作/events/Continue回顾、全部task/avatar/全剧情连续/全平台仍待；完整复刻目标继续进行中。


验证补充：首full session60266 exit101，2340通过/1失败/11忽略213.37s；唯一golden diff明确st.trainer_rematches/st.vs_seeker_ready_steps缺失，新baseline仅补zero100/high0，逐record去除两新key验证全部旧值完全相等，原断言保留。golden专项session52887 exit0，1通过5.87s。最终full session94177在运行full-app-accepted.log，尚无结果。
Linux初session41245 exit1，actual CALVIN base fight/真实bag use已接受raw local3/6且SaveContinue保持，之后误选30,11 raw#墙导致BFS拒绝；保存日志/trace并finally关闭Game。新resume session41814 exit0，从已保存ready状态继续，不重跑初战，grid选择29,11↔28,11相邻可走lane；exact总steps增100、charge100/high0/raw100全0，无animation error，ready/continued/expired三PNG已查看。原m36只有私有副本重定位，原party/moves/badges/defeated flags未注入。receipt仍final-full-app-running；no commit/deploy，完整目标进行中。


最终验收补充：最新full app session94177 exit0，2341通过/0失败/11忽略232.83s，包含100slots/high SaveContinue/real-step expiry、RNG范围及duplicates、CHAZ/CALVIN实际script/胜利清状态、QuestLog Game-owned rematch capture和修正metadata golden。data449/3.11s、Web7.51s、golden target1/5.87s与Linux session41814实际100step/SaveContinue均通过；ready/continued/expired三PNG已查看，raw3/6从ready到Continue保持、期满raw100全零，protected m36/ROM保持。source SHA与测试启动相同，receipt passed，所有本轮session已terminal。

剩余原VS任务/idle/reset movement与其随机draw、全部template owner、自然QuestLog/Continue回顾、全部task/avatar/全剧情连续/全平台仍待。后续也应审计非runnable A fallback的LastTalked赋值、普通胜利与native rematch callback清理边界，当前主要通过compiled owner/script及现有instance匹配；本轮测试不作为所有trainer callback全覆盖。没有提交/部署，完整复刻继续进行中。


### 2026-10-10 Trainer finish原template清理与rematch callback边界（验证进行中）

- 上轮100槽owner完整2341通过并完成Linux100真实步，为progress。本轮核对原battle_main.c HandleEndTurn_FinishBattle在所有trainer outcome、BeginFastFade之前调用ClearRematchStateByTrainerId；CB2_EndRematchBattle才非defeat额外清LastTalked。移除旧胜利后live-NPC扫描/无条件LastTalked clear，改读取当前mutable templates的normal/buried type与实际script指针/native table行，未spawn也clearlocal槽；每match保留原被丢弃Random()%4 draw，active对象/模板写cardinal movement type。
- 新extract_trainer_script_ids.py从原ROM script+2/+3读取raw flag。初raw-clone null pointer assert失败且未写asset，原native header load会resolveclone，修读target header script后434template/434pointer、2clone-union无symbol rawIDs库存通过--check；asset SHA256 4f6f4b15254124e2e60b6076c351cf9328ec7f5cb521465d6a316f85c853ab3c。不是原自然battle callback CPU采样。
- 新rematch callback bool独立party ID，脚本和A fallback均识别single/double；普通callback不误清stale LastTalked，非defeat rematchcallback清该槽；A交互即记录numeric local-ID，不依赖runnable script。其他battle entry/Continue清transient marker。Doubles使用现有finish边界，原double fade仍欠。
- 初5target0.80s通过、expanded7/0.81s通过，最终8/0.81s通过（含unspawned mutable BEN->CALVIN pointer两个槽+2draw一次、won/lost/drew beforefade、normal/rematch单/双callback、实际A fallback stale99保留）。data450/3.08s通过。full app79214/Web57249/Linux9580 live，未当作通过；Linux复制上轮真实ready只读checkpoint、实际Calvin rematch/另local3保留/SaveContinue。docs/regression-rematch-callback。没有提交/部署，完整目标进行中。
- 仍欠原use/beeps/48frame/NPC response/raised-hand tasks、FaceDown下一callback dock及inactive fallback/全部movement native flags、inventory外动态脚本指针、double fade、自然QuestLog与全剧情连续/全平台。未以部分callback修正冒称完整原任务复刻。


最终验收补充：full app session79214 exit0，2344通过/0失败/11忽略210.22s，覆盖最终fallback/单双callback区别/全部template清理时点及discarded RNG、原battle/剧情/QuestLog/golden回归。data450/3.08s、最终target8/0.81s、ROM pointer inventory --check、Web session57249 exit0 8.19s通过。Linux session9580 exit0，从上一轮actual-ready checkpoint只读复制，用原队伍/moves/badges实际CALVIN rematch，raw local6从1清0而local3保持1，SaveContinue仍6=0/3=1；ready/won/continued三PNG已查看，无animation error。源ready checkpoint、protected m36及ROM hash保持，runtime/source SHA与测试启动一致；receipt passed，所有本轮会话terminal，没有提交/部署。

本轮修正template+script身份、未spawn状态/所有trainer结果beforefade清理、原每match discarded face draw、LastTalked只有rematch callback清理与A fallback编号。仍缺原VS use/beeps/response等待/举手idle任务、next-callback FaceDown dock/完整native movement flags与inactive object fallback、动态inventory外script、double fade、自然QuestLog录放和全剧情新游戏连续/全平台验收。完整复刻目标继续进行中。


### 2026-10-10 VS SEEKER 动画原 CPU 证据与当前模板身份修正（验证进行中）

- 上一目标轮为状态核对，无新增实现。本轮新 verify_vs_seeker_animation_rom.py 用原 BPRE CPU 执行隔离 sprite；男女 foot/bike 两套原 AnimCmd 字节在0x083a2fa8/0x083a2fd8一致，8组960快照，foot85次AnimateSprite结束/bike89次，17次pause延后17次调用。固定原CPU轨迹＋Rust全字段比较，不把QuestLog89当作固定field-effect寿命；首次采样在固定fixture尚不存在时FileNotFound退出，审查结果后保存fixture，再重验exit0。非自然avatar选择/held/task调度证据。
- Game VS可见训练家按当前mutable templates顺序和normal/buried type、actual script pointer读取身份；同trainer传播也读全部当前模板，不依赖cached NPC trainer_id或live实例。保持active/live-slot/原7x5 logical visibility边界。新test保留cached BEN但script指CALVIN，验证模板顺序/两draw/未spawn匹配槽/非trainer模板拒绝；旧duplicate fixture同步实际script＋type，保留原RNG和范围断言。第一次compile local u16/u8比较失败，显式转换修正，初失败日志保留。自然响应/举手传播仍即时，原等待任务尚未接入，不能冒称完成task复刻。
- 原CPU重验通过；data新动画专项1pass。完整data/target app、Web/full app等待终态，后续补最终验收。docs/regression-vs-seeker-animation-rom。没有提交/部署。自然VS任务/QuestLog录放/完整连续剧情与全平台仍待，完整复刻目标继续。

验证补充：data451通过/0失败3.10s。target第一次compile u16/u8错误修正后6通过/1失败0.80s：新fixture把BEN硬编码为local8，而实际NPC为local9；修为按真实local查template，原顺序/identity/RNG断言保留，再跑target accepted日志。未改原运行数据以迎合测试，失败日志保留。

最终验收：full app session21375 exit0，2345通过/0失败/11忽略230.21s；VS target session40169 exit0，7通过0失败0.80s；data session69682 exit0，451通过0失败3.10s；Web session89665 exit0 3.95s。原CPU二次运行与固定960快照完全一致，ROM/ss1/m36哈希保持，git diff --check通过。receipt assets/recreation-vs-seeker-template-acceptance.json passed，所有本轮进程terminal，没有新Linux视觉运行、提交或部署。

本轮完成当前模板script/type/order身份和未spawn匹配状态传播、男女步行/骑车/暂停原CPU动画时钟证据。原 use/beeps/held恢复/48frame响应等待/举手idle仍未接入（响应传播仍即时）；dynamic库存外script、其他native movement细节、double fade、自然QuestLog录放、全剧情新游戏连续和全平台仍待。完整复刻目标保持进行中。


### 2026-10-10 VS SEEKER 自然使用动画、蜂鸣与响应等待任务（验证进行中）

- 上轮模板身份+原CPU动画证据为progress。Game从即时use改成独立VS使用task及player field-effect阶段：use初始化15callback，随后16/11间隔两次SE_CONTEST_MONS_TURN；item task先读取effect-active，低优先级effect等待前held完成，再用原VS foot/bike gfx5/6/12/13及anim0，实际动画END后恢复normal/bike/surf gfx并执行Face held，恢复完成才remove effect。响应只在effect移除后抽取、消耗charge，YES发SE_PIN及charging；未战/拒绝/接受分别queue原exclamation/X/walk_in_place_faster_down+double-icon脚本，player三段delay16+StepEnd完成才传播snapshot同trainer readiness并解锁。失败charge/noeligible仍保持原状态，无RNG。
- 新StartAnimInDirection Instruction重启当前anim，MovementTask WaitSpriteAnim读取ended而非固定timer；复用原held/脚本registration/sprite pass。原CPU960snapshot证据仍成立。VS snapshot记录原模板trainer身份，包括offscreen/未spawn匹配槽；新增多图标按原local-ID/map identity绑定、共享已有图标clock，避免多个响应互相覆盖和跨地图误贴旧NPC。surf draw保持blob且用VS footpictures，结束恢复surf；Continue/newgame清transient task/override/icons。debug仅活动时含vs_seeker_task detail，不改变inactivegolden。
- playthrough seeker_use识别task，按状态等待响应，不再要求即时responding message；noresponse原TRAINERS not ready对话由task接管，A/B读到关闭才解锁。成功/未战无新增message。背包返回field沿用当前instant handoff，未称原bag fade完成。VS item最后finish帧保留field input ownership，避免同帧又开始NPC sight。
- 初compile字符串\p转义错误已修；旧专项适配真实Game updates后6pass/1fail，mutable BEN fixture在解锁帧开始普通sight进而增加RNG；修原input-release边界后7pass。新男女foot/bike/surf、100callback暂停不提前抽RNG、31/42beeps、actualheld恢复、47callback不提前offscreen传播专项8pass。首次多图标patch因hunk顺序失败原子未改，修后8pass/1.13s；再补local/map identity绑定8pass/1.29s。data451pass/3.37s，旧Web20.04s通过；最终Web/full session运行，旧full因后续icon identity source变动仅作中间结果不能验收。Linux实际100step/真实bag/动画/response/SaveContinue session80517仍live。没有提交/部署。
- 剩余原raise-hand Jump/Swim/Stop idle loop及其template/native对象覆盖、use自然原CPU全任务时序/背包fade/运动中注册项guard/field-sprite pool分配细节、FaceDown docking/inactive fallback/dynamic库存外script/double fade、自然QuestLog录放、全部剧情新游戏连续和全平台验收。完整复刻目标继续进行中，未冒称VS完整复刻。

阶段验收补充：最终target session82796 exit0，8通过0失败1.29s；data session18699 exit0，451通过0失败3.37s；最终Web session38488 exit0 4.01s。Linux session80517 exit0，私有实际ready存档走100真实步后从bag use，一次自然响应接受local3/6；125活动task快照显示phase0/1保持charge100/VSgfx5，phase2 effect3才charge0/恢复gfx0，SaveContinue仍raw3/6=1且无transienttask。avatar/response/ready/continued四PNG已查看，无animation error。原CPU960快照再次重验通过。
旧full session28004 exit0 2346通过/0失败/11忽略299.55s，但对应icon identity补丁之前代码，仅中间结果。最终full session97973仍live，不提前标passed；source摘要存assets/recreation-vs-seeker-task-source.json用于最终确认。没有提交/部署，完整复刻目标继续。

最终验收：final full app session97973 exit0，2346通过/0失败/11忽略275.65s；target8/1.29s、data451/3.37s、final Web4.01s、原CPU960snapshot再验证、Linux真实100步/真实bag use/响应/SaveContinue及四PNG查看均通过。source SHA与运行期间保持一致，protected ROM/m36/ss1及原actual-ready只读来源保持，receipt assets/recreation-vs-seeker-task-acceptance.json passed。所有本轮会话terminal，没有提交/部署。

本轮完成异步use field-effect/avatar/held恢复、15/16/11 beeps、响应动作、player三delay16等待、结束帧input ownership、多图标身份和snapshot延迟传播。原raised-hand Jump/Swim/Stop idle/nativetemplate movement override、完整原自然Task CPU时间轴、bagfade/移动中注册项/nativeflags/field-sprite pool等仍欠；QuestLog自然录放/全新游戏连续全部剧情/所有平台仍欠。完整复刻目标继续进行中。


### 2026-10-10 VS SEEKER 举手待机原 CPU 与恢复（验证进行中）

- 上轮状态核对没有新增实现，为no-progress。本轮继续实际动作修正，新增原 RaiseHand Stop/Jump/Swim 回调 CPU 固定903快照，逐 movement/action stage、动作ID/四数据槽、偏移/flags及精灵动画共21列比较；verifier重采与immutable fixture一致，原ROM/ss1保护哈希保持。Jump最高-5px、Swim整数位移-2..1，不以通用Jump替代。docs/regression-trainer-idle-rom。
- 新data trainer_idle模块和Game callback接入，使用任务结束将原raw graphics选定type写live对象/当前模板，最后接受duplicate类型获胜；逻辑tile不移动，x2/y2进入绘制/图标锚点。Continue保留模板type但重启sprite-local动作。菜单和冻结保留阶段；原ObjectEventClearHeldMovement明确清sprite.data1/data2，新增共享held-clear恢复入口，脚本Face结束重启举手动作。
- 第100步先清readiness/charging，等待玩家站定及singleMovementActive对象落地，按physical slot冻结，逐所有raised normal/buried模板（含未spawn）消费方向RNG、恢复并解锁。切图live raised对象随机朝向并zero偏移，战后cardinal face在下一正常回调dock。完整inactive flags/retired objects仍欠，不声称全16原ObjectEvent字节一致。
- 首integration脚本Python字符串语法错误未修改Game；首新增test错误save_state方法compile失败，修为to_save。中间VS10项与Game903快照1项通过；最终held-clear专项11通过/0失败1.07s。data453通过/0失败5.40s，Web通过16.57s；完整app session5110与Linux session46534仍运行，不能提前当完成验收。
- expiry与中毒/孵蛋/Safari step handler优先级仍待审计，本轮未修正整个dispatcher；bagfade/registered movement guard/nativeflags/fieldspritepool/dynamic script/doublefade、自然QuestLog录放、全部剧情从新游戏连续及全平台仍欠。没有提交/部署，完整复刻目标继续。


最终验收：full app session5110 exit0，2350通过/0失败/11忽略273.18s，包含最终held-clear恢复、Game三类903逐字段CPU快照、duplicate末项type/SaveContinue/menu冻结、100步真实arrival等待落地与未spawn模板RNG；专项session91538 exit0，11通过1.07s。data453/5.40s、Web16.57s、原CPU最终903快照重验均通过。
Linux session46534 exit0：只读复制上一轮actual-ready checkpoint，真实走100步充电、实际背包VS使用后local3/6均原Jump类型；峰值y2=-5/image9，第一次落地phase1/image0、第二次停顿phase2/image0，Save/Continue仍ready且重建动作，继续走100真实步（86221→86321）raw100全0/high0/charge100、raised对象动作清除。六PNG已查看，无animation error。不是新游戏全剧情或原自然完整任务CPU证明。
最终source SHA与运行期间一致，protected m36/ROM/ss1及只读ready源哈希保持，git diff --check通过。receipt assets/recreation-trainer-idle-acceptance.json passed；所有本轮进程terminal，没有提交/部署。下一步核对VS expiry与其他step事件优先级及native对象边界，再继续自然QuestLog录放和全剧情/平台验收；完整复刻目标继续进行中。


### 2026-10-10 场地步进事件优先级及 Repel 提示（验证进行中）

- 上轮RaiseHand原CPU/完整2350回归/Linux实际过期验收已完成，为progress。本轮按原field_control_avatar.c TryStartStepCountScript控制流修正VS到期→poison faint→egg hatch→Safari顺序，首个接管事件即return，阻止后续计数/野生遭遇；普通毒伤未faint继续。daycare_step_tick返回孵化bool；forced endpoint只保留global/happiness/Safari，script lock移动不计普通输入步数。
- 原ProcessPlayerFieldInput的global/renewable/massage/Selphy/Birth计数在coord/warp之前；传送接管仍计global但不推进VS/poison/egg/Repel。野生遭遇移至step事件和Repel之后。最后Repel步启用原EventScript_RepelWoreOff MSGBOX_SIGN并结束当前step输入，不额外抽遭遇。
- 提取器新增Repel engine入口。误运行旧--help被当普通生成且默认source不存在，暂时生成空表；立即用/tmp/open-pokefirered-audit-reference重建完整数据，再补argparse/有效源码目录guard，帮助/无效路径exit0/2且五资源哈希不变。较新decomp Quiz1拼写与已打包地图Quz1不同，定义/引用统一旧ID，已验证第一题左右map events均有runnable脚本。原作source未改，不删除历史dirty工作。
- 初target命令cwd在root没有Cargo.toml exit101，corrected后新test读private RNG field/Dialogue method compile失败，改用state()/text()。前三项通过0.81s；新增warp专项初3pass/1fail，驱动已settle切图导致high byte清0，修预期并保留low31“不充电”和HP/egg/Repel/global断言，最终专项4pass/0fail1.27s。首full session53247仍旧warp断言，2353pass/1fail/11ignored247.34s，不能作为最终验收；最终full session71085运行中。data首次453/4.34s、Web5.71s通过，最终canonical脚本后的data453/4.40s与Web10.40s通过。
- Linux首session37411 exit1：VS第100步保留HP1/毒counter4/Repel1、SaveContinue及下一步毒faint已过；Repel drive只press一次导致转向而未走，assertsteps未+1而退出。finally关闭Game；修为turn tap后实际第二press迈步，session42603重跑，未提前标通过。原日志/first script保留。
- docs/regression-field-step-priority。原C控制流+Game条件矩阵，不是原自然CPU整个dispatch；现有walking friendship精确算法/完整counter owner、UnionRoom/QL playback gates、全部native avatar flags、跨连接落点、trainer sight/OnFrame/tookStep调度及自然QuestLog/全剧情连续/全平台仍待。没有提交/部署，完整复刻目标继续。


最终验收：final full app session71085 exit0，2354通过/0失败/11忽略239.74s，覆盖最终warp断言、canonical Quiz脚本、五分支竞争矩阵/实际第100步/forced与script lock/global计数及旧战斗/剧情/QuestLog/golden回归。专项4/1.27s、最终data453/4.40s、Web10.40s、提取器--check/最终help和invalid-source无写入哈希检查、第一题已打包map event与runnable script ID检查通过。
Linux session42603 exit0：私有边界fixture首步86121→86122先VS到期，HP1/Repel1不变，SaveContinue仍相同；下一步86123才HP0并由EventScript_FieldPoison接管。另fixture实际最后Repel步86122/repel0启动原EventScript_RepelWoreOff并可关闭。补session42666 exit0，等150帧完整打印“REPEL’s effect wore off…”已截图查看，关闭/save/Continue仍repel0且无重复对话。八PNG已查看，无animation error。fixture明确设置poisonHP1/counter4/VS99/Repel1，属于真实步进边界QA，不是自然全剧情或原CPU全调度证明。
最终源码及脚本资源SHA保持，protected m36/ROM/ss1和只读actual-ready来源保持，git diff --check通过；receipt assets/recreation-step-priority-acceptance.json passed，所有本轮进程terminal，无提交/部署。当前完成步进事件及Repel/wild先后、coord/warp前global计数、脚本/forced gate、原Repel提示入口和安全提取；完整friendship算法/计数owner、native flags/UnionRoom/QL playback与全部field调度仍欠。接下来继续自然QuestLog录放及新游戏全剧情/全平台验收，完整复刻目标保持进行中。


### 2026-10-10 Quest Log 可复制动作 owner 与原对象记录桥接（最终验收）

- 上一目标轮只是进度说明，为 no-progress；本轮核对实际日志与 PNG，完成前序可复制动作里程碑记录，再新增原 ObjectEvent 到 Quest Log 的精确转换。完整复刻仍进行中。
- Game 独立保存全部16 physical-slot playerCopyableMovement 字节，不混用精灵动画号/图像/held action。普通转向1、步行/跑步/撞墙/水流2、ledge8、forced spin3；script/held clear/freeze保持，trainer movement override清0，新分配清本槽、切图清全部、connection保留issued walk。Save/Continue保留包括retired槽位的16字节，legacy absent归零，坏宽度/u8越界拒绝；只读 get_copyable_movements RPC不改变普通golden输出。
- 原 BPRE PlayerSetAnimId 0x0805c024/getter0x0805bfe0、17 wrappers×4directions×5override共340原CPU样本，blocked single/held/finished保留seed90，frozen可接受，direct held/clear保留90。fixture SHA256 526f22af33a1d1d0004ea485f01cf86af721184aae905953252a4e3b1ea79c63；二次verifier一致。这是隔离原CPU调用，不声称Game全部override矩阵/完整自然scheduler一致。docs/regression-player-copyable-rom。
- 最终 full app 2357通过/0失败/11忽略209.76s；data454/3.17s、Web12.99s、Game专项3/0.89s。前序json宏import/Camera local_id compile错误已修；restore重建误清component在最终测试前纠正。Linux实际输入standing/turn/walkstart/mid/Continue before input/idle/wall bump七阶段通过、七PNG本轮已查看；midwalk保存使用debug save API，不作为native菜单保存或完整剧情证据。只读actual-ready来源和protected ROM/ss1/m36哈希保持。receipt recreation-copyable-acceptance.json passed。
- 新 ObjectState::from_native 与 SceneSnapshot::capture_native_objects 显式映射原flags到压缩flags，全部16槽包含inactive；currentCoords不由精灵/模板推断，copyable独立读取，Fresh capture清spare/alignment。原QL_RecordObjects0x0815a008 CPU输出35×16=560 records：原存档数组、32个单bit、全位/交替组合，输入576byte+输出320byte每组；scene头/尾CC保护不变。独立source mapping审计后固定fixture，再二次CPU重验完全一致，SHA256 631faf36042cbffe190a368566404c2f39e79e1f11690de10a8f296851ae9800。Rust逐全部11200压缩bytes对比、dirty destination覆盖/inactive/raw source不变/flagsvars边界通过。docs/regression-quest-log-objects-rom。
- 本轮首edit cwd误用firered前缀FileNotFound未修改，corrected绝对路径后新增test；新test误调用不存在NativeScene::default导致data compile101，改from_bytes零scene后最终data455通过/0失败3.10s；app QuestLog34通过/0失败0.90s，Web8.56s。前序2357完整app结果对应动作owner实现，不冒称是新增data桥接后的full app重跑；新增桥接目前无自然runtime调用。receipt recreation-quest-log-objects-acceptance.json passed。所有启动session已terminal，git diff --check通过，无提交/部署。
- 仍欠Game完整原对象live/retired owner和ground/animation flags、自然Quest Log admission/actions/recording、Continue recap及最终restore、native field scheduling/avatar/friendship、完整新游戏主支线活动连续验收和全平台交付。未用补零快照提前接通自然录制，完整目标保持active。


### 2026-10-10 Quest Log 对象冻结与动画暂停备份（验证进行中）

- 上轮原对象记录桥接560 CPU records/455 data验收完成，为progress。本轮审计 Game真实freeze状态，发现原UnfreezeObjectEvent保留两备份bit，而原Option take只保留冻结期间的普通动画暂停，缺独立affine pause与持久备份。新增 ObjectEvent::freeze_animation/unfreeze_animation 精确guard与flags操作，AnimationPause pair；Game16槽pause backup bank +独立live affine paused，统一player/NPC/camera脚本/held/VS/UI解冻。selected face接受held时立即unfreeze，不再只清NPC frozen_frame等下一callback。
- 原BPRE FreezeObjectEvent0x080688e4/Unfreeze0x080689f4，8状态×4livepause×4backup=128 inputs，freeze/repeat/unfreeze/repeat共512records；原flags与Sprite2C其他bits保持。source独立审计后固定fixture，二次CPUverifier一致；SHA256 b3535796d5f2e01a1040edee73d89560e459c9d0c03366d80873e314400e4e8f。非原自然scheduler/完整affine程序证据。docs/regression-object-freeze-rom。
- SaveState保留16槽两bool backup，legacy absentfalse、坏宽度/非bool拒绝；retired保留、reuse本槽清、正常map reset全清；Continue重建live Sprite状态与保留backup分开。只读 get_object_animation_pauses 不修改ordinary golden schema。不是完整native对象保存，也没有接入补零自然QuestLog快照。
- 首既有freeze专项12通过4.48s；新三专项3通过0.58s后补selected immediate测试与修正，最终四专项4通过/0失败0.59s。data457通过/0失败3.16s；Web25.06s通过。full app session79767和Linux session57261仍live，尚不标最终passed。新save测试sample函数名在执行前改为实际sample_state，无compile失败；生产full验收期间源码SHA已记录。
- Game完整native live/retired owner、ground flags与Frozen/held完整Continue、affine movement/transform程序和native field scheduler、自然QuestLog录制/Continue recap、完整新游戏主支线活动连续/全平台仍待。本轮独立pause component不能冒称以上完成，无提交/部署，完整复刻保持active。


验证补充：首full app session79767 exit0，2361通过/0失败/11忽略240.01s；Linux session57261 exit0，实际100步/真实bag VS冻结时三NPC sprite anim/affine均true、backup anim=true/affine=false；释放后两bit分别恢复、backup仍保留；API Save/Continue保存全16backup且live Sprite独立重建。frozen/released/continued_before_input/continued_standing四PNG已查看。
随后源码审计发现组件在Continue地图回调之后恢复，可能覆盖OnLoad/OnResume/OnReturn字段改动。将copyable与pause backup移到已恢复物理对象之后、OnLoad之前；legacy template fallback在分配池后、OnResume前恢复。原2361完整结果仅中间结果，不用于最终代码验收。final full app session35630仍live，final Web session87204 exit0 16.48s；final Linux session4447运行中。最终源码SHA另存source-final.json；没有提交/部署，完整目标保持active。


最终验收：final full app session35630 exit0，2361通过/0失败/11忽略256.44s，包含最终Continue回调前恢复、四个pause owner专项、旧对象/VS/script/剧情/战斗/golden回归。data457/3.16s、final Web16.48s、原CPU512固定record二次重采全部一致。final Linux session4447 exit0，实际100步后真实bag VS自然拒绝响应，冻结/释放/SaveContinue pause component四阶段通过；四PNG已查看，不能冒称接受再战或新游戏全剧情验收。final source SHA与测试期间一致、protected ROM/ss1/m36及只读actual-ready来源保持，git diff --check通过。receipt assets/recreation-object-freeze-acceptance.json passed；所有启动session已terminal，无提交/部署。

本轮完成两份pause backup的真实16-slot owner/解冻保留/held接受时恢复、live affine paused独立状态，以及Continue在地图回调前恢复component。仍欠完整native live/retired字段、ground-effect flags/Frozen/held完整保存、affine动作/变换程序、自然QuestLog录制/Continue回顾、全新游戏主线支线活动连续及全平台验收。下轮继续Game完整对象快照；完整复刻目标保持active。


### 2026-10-10 普通跳跃落地效果与原对象禁止标志（验证进行中）

- 上一目标轮为状态说明，属于no-progress；本轮重验最新日志后继续实际实现。补普通/script Jump与ledge落地的Dust/SmallSplash/BigSplash选择，保留TallGrass普通草去重与既有birth/order；Surf special与VS RaiseHand仍用原独立路径。依据原current behavior u8选择，使用cached previousElevation及owner OAM priority；Tall/Long原固定priority2。16×8 centre(8,12)与corner(-8,-4)的实际draw origin为(0,8)，修正既有Strength Dust错把centre当top-left；16×16为(0,0)，排序使用实际corner高度。
- 原BPRE GetGroundEffectFlags_JumpLanding0x08067f2c全256行为×landing×disable共1024 records，已有flags0x804及object其他bits保持；五原template AnimateSprite0x08007824共405 records。独立decomp规则/原program审计与immutable hash二次CPU重采通过。selection SHA256 4a2f65e53e5260e10501440b3d687f8356eca68fb315a2b35044910a88f1b085，animations fda11f7246205fee6882b4c33efb5d2c2cddc265aaae1f08e82fd4b0f3e96571。verifier逐原ROMpic pointers/sizes/runtime bytes、palette tags、callback及program commands通过。docs/regression-jump-landing-rom。
- 原LongGrass predicate在FireRed始终FALSE，不添加自然长草路径。原LongGrass图像表0/1/2/3/4/6越过六帧source array，实际last08399788读相邻unused_grass首帧。首verifier因converter空第六帧失败；从原source adjacent PNG恢复768byte并二次ROM验证通过，不能以预期第5帧“修正”原版行为。
- movement enable/disable command接入真实16-slot persistent bank、脚本提取器不再拒绝命令；retired保留/reuse本槽清/map reset清/sprite rebuild保留。Save/Continue在map callbacks前恢复，legacy absentfalse，坏width/type拒绝。新read-only get_jump_landing_state，不改变ordinary golden输出。不是完整native objects/自然QuestLog快照。
- 首专项shell cwd误导致redirect失败无运行；新测试player_elevation误当non-Option导致compile101，改as_ref后最终jump专项5通过/0失败1.06s，包含原既有grass lifecycle、实际script surface selection/slot命令/Continue与全部picture精确draw。data461通过/0失败3.20s，Web15.42s，extractor原资源--check通过。full app session23973仍live，尚不标最终passed。
- Linux session32418 exit0：只读actual-ready来源复制私有save，debug warp放到Route1台阶上方，然后真实down按键。bare(2,4)→(2,6)Dust与grass(10,4)→(10,6)TallGrass实际生成原slot tail effect且55frames后回收；四PNG已查看、无animation error。是placement fixture +真实jump输入，不是全新游戏连续剧情或原完整scheduler一致证明。
- 剩余完整native live/retired字段、ground flags/Frozen/held完整保存与affine程序、自然QuestLog admission/录制/Continue回顾、完整主支线活动连续与全平台验收。无提交/部署，完整目标继续active。


最终验收：full app session23973 exit0，2365通过/0失败/11忽略239.12s；最终data461/3.20s、Web15.42s、jump专项5/1.06s、extractor--check及命令序列保留检查通过。第三次原CPU immutable1024+405 records复采、五组ROM图像/animationprogram/实际OAM尺寸检查通过。Linux session32418 exit0，实际Route1裸地/草地ledge生成与回收、四PNG查看完成。测试期间app/data源码SHA保持，protected ROM/ss1/m36及只读actual-ready来源保持，git diff --check通过；receipt assets/recreation-jump-landing-acceptance.json passed。所有启动session已terminal，无提交/部署。完整原对象状态/自然QuestLog录制及Continue回顾、主支线活动连续与全平台仍待，完整复刻目标继续active。


### 2026-10-10 原对象 offScreen 与精灵独立显示状态（验证进行中）

- 上轮jump落地完成验收，为progress。本轮继续自然QuestLog所需实时对象状态，发现Game没有独立native offScreen component，不能从hidden或图片尺寸推断。新增152原graphicsInfo dimensions安全提取器与CPU对照，含SS ANNE128×64、Seagallop64×64、TownMap32×16；动态ID保持原一次resolve/fallback。
- 原UpdateObjectEventVisibility080679f8/CalcWhetherObjectIsOffscreen08067a10/UpdateObjEventSpriteVisibility08067b0c，GetObjectEventGraphicsInfo0805f2c8。六geometry×26x×20y×coordoffset×currentSSAnnexmap×invisible=24960 CPU calls，alternating old offscreen及其他object/sprite bits marker保留。16bit signed origin/right/bottom回绕，边界x>=256/y>=176/right<-16/bottom<-16，仅currentmap0401且local1左边界-32；非graphicsID或home-map gate。独立source算术审计全部一致，immutable fixture二次CPU重采通过。dimensions152 SHA2564aa35e920237fad7d06d7ed7a19a74afa9a3861a63c7cd4fecd48773914a0c00；visibility bc7895ad228ef36b31fbc24a2e20ee5684cea4d0e1a0283249ac0866c7417484。docs/regression-object-visibility-rom。
- Game16-slot object_offscreen与新Sprite clipping独立，retired保留/reuse清本槽/map reset全清；held/script在实际sprite callback采样、其他free对象沿用existing field phase，frozen仍更新。Camera保留独立jump y2，不驱动player或camera-follow coords。Save/Continue恢复ObjectEvent bit，重建Sprite clipping默认false，下一callback实际计算；原SpawnObjectEventOnReturnToField不重算此bit。新增read-only get_object_visibility。不是完整native live/retired owner或自然QuestLog快照。
- 首compile错误reset_animation anchor命中Npc缺sprite_y2，corrected精确Camera impl后app check4.13s通过；首Game专项2pass/1fail是误把InPlace原high jump首beat当Normal(-2)，改用已验证InPlace arc首beat(-4)后3pass/0fail0.32s。data463/3.40s，补Save严格16boolshape后最终data464/3.73s。Web25.27s、extractor--check、原CPU复采通过。
- Linux首session13731 exit0，readonly actual-ready来源复制私有save，实际(29,11)→(28,11)→(29,11)；Continue仅私有16bit seededtrue fixture，输入前原bit全保留而Sprite clipping全false；首callback player恢复false、inactive保持true。五PNG已查看、无animationerror。不是自然产生16offscreen、native完整scheduler或连续全剧情证据。
- 审查发现新player裁剪会同时隐藏独立Surf blob，修正为只裁剪body，新专项包含normal/VS rider两个分支，最终四专项4pass/0fail0.56s。首full app session84371仍live但对应修正前代码，首Web/Linux仅中间结果；最终需重验修正后完整app/Web/Linux，不能冒称早期结果证明最终代码。source-final SHA已更新，无提交/部署。
- 仍欠完整native object owner其余flags/坐标/metadata、Frozen/held完整Continue、affine程序/native调度、自然QuestLog录制与Continue回顾、全部主支线活动连续与全平台验收。完整目标继续active。


最终验收：首full app session84371 exit0，2368通过/0失败/11忽略271.06s仅对应Surf独立Sprite修正前版本，不作为final证据。最终full app session76697 exit0，2369通过/0失败/11忽略263.35s，包含最终四visibility专项及已有剧情/战斗/对象/VS/脚本/golden回归；data464/3.73s，final Web session41218 exit0 2.53s。final Linux session28693 exit0，实际两步/Continue object bank与新Sprite分离/首callback刷新及inactive保留，最终五PNG已查看。原24960visibility+152dimensions二次CPU重采与extractor--check保持通过。final source SHA保持、protected ROM/ss1/m36与readonly actual-ready来源保持，git diff --check通过；receipt assets/recreation-object-visibility-acceptance.json passed。所有启动进程已terminal，无提交/部署。

本轮完成独立offScreen component、graphicsInfo尺寸与signed boundary原规则、真实callback/state/save生命周期、camera jump y2和surf blob独立精灵保护。Game使用当前重建的sprite layout作输入，完整native Sprite/OAM corner历史（动态graphics变量变化）、free/native调度及raw对象完整字段仍未完成。下一步ground-pass触发/covering/landing flags与native metatile缓存、disable/enable animation flags，再做完整live/inactive快照与自然QuestLog录制/Continue回顾；具体flag缺口另记录assets/recreation-native-object-coverage.json。完整主支线活动连续及全平台仍待，完整复刻目标保持active。


### 2026-10-10 地面流程门控、覆盖状态与16槽缓存（验证进行中）

- 上轮状态说明属于 no-progress；本轮核对当前日志后继续实现。原 ROM Spawn/Begin/Finish 共3072、Cover/Puddle过滤512、覆盖谓词20480 CPU样本通过独立算术审计与 immutable 二次复采。只比较八个 owned flags 与缓存；reflection、tracks、ripple、seaweed、水面覆盖效果渲染和完整 native scheduler 不在此证据范围。
- GroundState固定16槽保存move/stop/disableCover/landingJump、四种cover状态与current/previous u8；inactive保留、reuse清本槽、map reset全清、sprite rebuild只做原reset。Save严格16记录/字节/bool；Continue在地图回调前恢复，第一次Sprite callback才采样。
- 首Continue专项发现renderer seed_grass_on_spawn提前消费Spawn，移除该hook后五专项通过。随后审查发现旧elevation.behaviors重复缓存，移除独立网格更新，改为新bank触发后兼容镜像；旧存档缺bank从已知镜像迁移。修正旧Continue测试为回调前保留缓存、实际Spawn回调再刷新。不是改预期掩盖故障，时序依据原CPU gate/reset证据。
- 普通玩家、held/script三类对象移动、长跳两次shift与落地、free NPC和trainer sight普通地面开始接入；jump impact使用ground-pass缓存。完整Surf/Waterfall special路径仍需核查。read-only get_object_ground不会推进状态。
- 统一缓存后五专项5通过/0失败0.88s，data469/3.21s，Web14.63s，第三次原CPU复采通过。full app session86376与Linux session1489当前运行中，尚不标最终验收。
- 剩余完整原对象字段/坐标历史、Frozen/held完整Continue、affine程序及native调度、自然QuestLog录制/Continue回顾、全新游戏主支线活动连续及全平台验收。无提交/部署，完整复刻目标保持active。


最终验收：full app session86376 exit0，2372通过/0失败/11忽略239.76s；data469/3.21s、Web14.63s、统一缓存专项5/0.88s、第三次immutable原CPU3072+512+20480样本复采通过。Linux session1489 exit0，真实两步和Route1两次台阶跳跃、私有16槽Continue/reset/首次callback/inactive保持通过；九PNG contact sheet已查看。原地形缓存时序分别59/0→0/59→0/0和59/0→2/59→2/2，独立timeline audit通过。最终源码hash与测试期间一致、ROM/ss1/m36/readonly checkpoint保持、git diff --check通过；receipt assets/recreation-object-ground-acceptance.json passed。当前启动验证进程均terminal，无提交/部署。

本轮完成ground组件与重复缓存纠偏，不宣称完整ground视觉效果/native调度或自然QuestLog快照。下一步核查special ground路径，独立拥有disableAnim/enableAnim及原callback消费，补完整对象坐标/字段后接自然QuestLog录制与Continue回顾。后续仍需全新游戏主支线活动连续及全平台验收；完整复刻目标继续active。


### 2026-10-10 独立disableAnim/enableAnim与实际Sprite暂停（验证进行中）

- 上轮ground组件完成验收，为progress。本轮原CPU直接调用Pause080679ac/Enable080679c8，4顺序×4flags×256Spritebyte共4096记录；全其余bits保留。原算术独立审计及private-ROM immutable复采通过，fixed SHA2567f28129af01092a1d63fb0e2b454623f0e0a363eee1d37a5ed8de66fb72b3a36。
- 新16槽animation_control保存独立disable/enable，inactive保留、reuse本槽清、map reset全清；重建Sprite不清对象flags，Continue地图回调前恢复，first actualcallback消费enable。它与inanimate/Freeze pause backup/live animPaused/affine pause分离，movement DisableAnimation仍只控制inanimate。
- TryEnable在movement前运行，解除pause并清两个flags；finish callback在ground后、图片推进前仅根据disable置pause，不主动解除原pause。RaiseHand实际动画重启清disable。原冰面强制滑行置disable，退出/撞墙ForcedMovement_None置enable；普通玩家分派清disable。Avatar完整collision分类及其他special/slide路径仍未覆盖。
- 初实现compile发现ObjectEvent private bytes/public has_flag与测试debug_warp_to/sample_state命名，已修正。首次三owner专项2pass1fail发现finish control依赖animation_advanced，改到每次实际callback结束独立执行；地面pending stop同时在advance前处理。最终专项3pass/0fail0.45s，涵盖三owner运动继续但动画暂停、16slot SaveContinue/retired/reuse/mapreset、自然ice slide停止/恢复。最终补瞬态guard和forced状态在重建/地图继续重置，完整full session18946运行中。
- data/Web session61229和Linux session82248验证进行中，未标最终验收。原CPU evidence不是完整PlayerStep/native scheduler/QuestLog自然录制证明。完整raw字段/坐标历史、自然QuestLog/Continue回顾、全新游戏主支线活动连续及全平台仍待。无提交/部署，完整目标继续active。


最终验收：full app session18946 exit0，2375通过/0失败/11忽略213.81s，含最终Sprite重建guard和Continue/map reset强制标志清理；最终data471/5.04s、Web9.84s，三专项3/0.45s包含在full中。第三次private-ROM immutable4096 records复采通过。首Linux session82248 exit1：单次press只完成转向，100frames停在15,2；依据debug press的一帧队列语义改逐帧实际输入，不改生产代码/预期。最终Linux session9896 exit0，实际两步、私有16槽Continue/首callback/inactive保持、原Icefall冰面滑行/撞墙/恢复输入全部通过，十PNG contact sheet已查看。源码final SHA保持、protected ROM/ss1/m36和readonly checkpoint保持，git diff --check通过；receipt assets/recreation-object-animation-control-acceptance.json passed。当前启动验证进程已terminal，无提交/部署。

独立动画控制组件已完成本范围验收，但其他特殊动作/完整PlayerAvatar collision分类、全对象坐标/字段历史、原scheduler和Sprite/OAMcorner历史仍待。自然QuestLog录制/Continue回顾、全新游戏主支线活动连续和全平台尚未完成；完整复刻目标保持active。


### 2026-10-10 原对象坐标历史与Continue实际位置（修正后验证进行中）

- 前一目标轮核对了仍live的完整回归，属于 verified wait；本轮推进验收与修正。原Shift/Set/Still/Camera Update共12352完整36byte记录；固定SHA256445edaea094d7b8a2c040b804b876a1c3964267628b7b64637b1372255c9e89d，独立算术与最终private-ROM复采通过。16槽signed16含offset7坐标owner、严格Save、retired/reuse/reset/Continue前恢复已实现。
- raw current/initial决定Continue后的真实位置/home，previous驱动ground callback；renderer spawn grass不提前消费高程采样。普通/script/free NPC/长跳/连接和setobjectxy接入；补冲浪、攀瀑、门前步进、旧fallback位置；SSAnne Sprite-only偏移不改对象坐标。Birth Island岩石在开始Shift目标、initial/home不随template写入变化，完成Still并触发Stop，中途Continue恢复原目标。
- data474/5.40s、坐标原4专项4/0.87s通过。首full2376pass/1fail是固定优先级fixture尚未执行Spawn，在设置既有cache前补实际Spawn，priority2专项通过。其后full2374pass/5fail/11ignore228.56s：发现FaceDirection遗漏raw ShiftStill，补玩家/NPC/camera写入与三owner无地面采样专项；三旧NPC测试手改pixels/home，补一致rawfixture；legacy模板fallback模拟需同时去掉新坐标字段；高程Continue测试改在实际Spawn回调后断言，符合原时序。原预期位置/优先级保持。
- corrected完整app session33345、Web89900、Linux90145运行中，不能标最终通过。此前Web2.19s与Linux11阶段通过且截图已查看仅为修正前证据。docs/regression-object-coordinates-rom记录CPU/运行范围；source-final哈希已更新。
- 完整原对象flags/scalars/调度、特殊动作全路径、Sprite/OAM历史、自然QuestLog录制/Continue回顾、全新游戏全主支线活动连续及全平台尚未完成。没有提交/部署，完整复刻保持进行中。


最终验收：corrected full app session33345 exit0，2380通过/0失败/11忽略256.47s；包含最终FaceDirection三owner ShiftStill、Continue/raw coordinate authority、Deoxys目标/home、五坐标专项以及旧剧情/战斗/对象/golden回归。data474/5.40s；corrected Web session89900 exit0 2.30s；corrected Linux session90145 exit0，11阶段/11PNG最终contact sheet已查看，真实步行、读档、dust/tallgrass台阶跳跃通过。原CPU12352二次与最终private-ROM复采一致，readonly source及protected ROM/state/m36哈希保持，7个最终源码哈希与验证期间一致，git diff --check通过。receipt assets/recreation-object-coordinates-acceptance.json passed；本轮启动验证均terminal，无提交/部署。

本范围坐标组件验收完成，完整复刻仍进行中。下一审计已确认原SetInvisible/Visible及砍树/碎岩闪烁写ObjectEvent.invisible，而Game还混写Sprite字段；TrackedByCamera也需要独立持久owner，不能从camera-follow目标推断。其余完整flags/scalars、特殊动作全路径/native scheduler与Sprite/OAM历史仍待；之后接自然QuestLog录制与Continue回顾，再执行全新游戏全部主支线活动连续和全平台验收。


### 2026-10-10 独立native invisible与Sprite回调输出（验证进行中）

- 前轮坐标完整验收完成，为progress。本轮原源码与CPUprobe确认砍树/碎岩trace的invisible列来自ObjectEvent flags bit13，旧Game却翻转Sprite mirror。新增16槽独立invisible bank与瞬态Sprite输出，retired/reuse/mapreset/Continue前恢复、严格bool存档且全false显式写入；SetVisible写三owner原flags，不直接写Sprite、不移除NPC坐标交互；实际callback派生invisible OR offscreen。
- 原Invisible movement type首次normal Step0需要没有freeze/held，Sprite重建重新初始化；独立瞬态guard不混用动画初始化。砍树/碎岩bank逐160原CPU记录对比，private-ROM immutable复采通过。四owner/Save/freeze-held专项4pass/0fail0.57s，data475/4.14s；首Web7.02s为中间版本。
- Linux首session20717 exit0：私有m36转移Cerulean，实际A/YES CUT，58阶段/31交替blink/四图片，raw与Sprite同步；保存/Continue原16flags及树retired保留、Sprite输入前false首callback更新；七PNG已查看。不是自然新游戏或原CPU全scheduler证明。
- 首full session14158 exit101，2380pass/3fail/11ignore233.71s：aux Player fixture仅手改旧hidden而未新bank，改实际setter并在legacy去掉新字段；journal fixture只调用MovementTask.tick没执行实际callback，改queued field sprite pass；Snorlax像素fixture用无native localId的synthetic inactive镜像，补明确active前提，图像及anchor预期保持。首次误用addobject/localId unwrap失败，改synthetic fixtureactive后picture专项3pass/0fail0.58s。新代码审查发现Sprite offscreen outer guard误裁Surf blob，恢复独立blob路径，并加field compositor专项1/0.30s。
- 最终full/Web/Linux重跑进行中，不能标通过。脚本初indent/cwd错误未修改目标，纠正后实施；没有提交/部署。docs/regression-object-invisible记录scope。完整legacy hide writers/raw metadata、visible camera绘图、特殊显示/native scheduler/Sprite history及自然QuestLog/全剧情/全平台仍待，完整复刻保持进行中。


最终验收：final full app session25358 exit0，2384通过/0失败/11忽略235.16s，包含最终四invisible专项、160原CPU raw flag对照、journal实际callback、active synthetic Snorlax图像及Surf field compositor保护；data475/4.14s，final Web session61719 exit0 1.79s。final Linux session54582 exit0，实际A/YES CUT58阶段/31交替blink、四图片、移除后SaveContinue16raw/retired保留、Sprite输入前false/首callback派生全部通过；七最终PNG contact sheet已查看。原160 CPU private-ROM复采一致；最终源码与验证期间保持，protected ROM/state/m36/readonly checkpoint哈希保持，git diff --check通过。receipt assets/recreation-object-invisible-acceptance.json passed；本轮验证进程均terminal，无提交/部署。

本范围独立invisible owner验收完成，不是完整native ObjectEvent/自然QuestLog完成。下一步已定位原field_effect.c2277 EscapeRope、2454/2473 Teleport weather gate隐藏/显露、3945 Deoxys rock ++timer>120隐藏，以及field_player_avatar.c1318-1323 Surf field-effect Sprite联动；这些特殊写入与旧logical hide/snapshot兼容仍需整合。visible camera绘图、tracked/scalar/完整scheduler/Sprite history、自然QuestLog/Continue回顾、全新游戏全主支线活动连续及全平台仍待；完整复刻保持进行中。


### 2026-10-10 Deoxys破碎原invisible与TELEPORT原阶段前置实现（验收进行中）

- 前轮独立invisible组件完整范围验收完成，为progress。本轮核查发现Rope/party TELEPORT/DIG当前直接切图，需完整任务而不是补一个flag。定位原ROM函数/数组，受控CPU四朝向×四subsprite×out/in采3048条；先独立Python source arithmetic审计，再固定fixture并新增teleport_phase模块逐全部16task halfword与七scalar匹配。SHA2566c8a670cfbefe3190d31dd27650bf424c9f1bdd897200217a1030802da4fb230，private-ROM两次复采保持一致。原arrival比较task14/subsprite与direction，未改成task15；mode0控制输入180次仍active，明确不是正常玩家必然表现。
- 模块尚未接Game，不冒称自然TELEPORT/Rope已完成。任务1/freeze/camera/真实动画/weather/music/fade/map load、完整Sprite y/y2和自然菜单流程仍待。docs/regression-teleport-phase-rom记录边界。
- 真实修复Deoxys burst frame122从旧n.hidden改独立native invisible writer，保留active坐标对象，实际Sprite callback再派生；新专项1pass/0fail0.44s覆盖121/122界线、active中途debug SaveContinue、207退役与retired Continue。源码依据field_effect.c3934-3953 ++timer>120；不是原整个burst CPU调度时间线证明。
- full app session16114 exit0，2385pass/0fail/11ignore211.62s；data476/4.25s、Web8.89s、Teleport新专项1/0.01s通过。初cargo命令cwd/log路径错误未运行，纠正manifest/cwd后通过。
- Linux首session83414 exit1，多次debug切图使rock布局重置，不能标通过。改成只准备私有入口、按原caps路线真实nav/A十一触摸，session3672 exit0，观察hidden/retired/battle及Continue；随后保留原HideDeoxys旗标重验session34466 exit0。复查private relocate发现源VAR_OBJ_GFX_ID_0=0，原BirthOnTransition应设DEOXYS_N=150，补该入口前提和初始Deoxys inactive检查，最终session76180进行中；此前PNG均不是最终视觉证据。没有改生产预期迎合QA，source m36始终只读。
- 原对象special visibility其余入口、tracked/scalars、full snapshot/scheduler/Sprite history、自然QuestLog/Continue回顾、全部新游戏主支线活动连续与全平台仍待。无提交/部署，完整复刻保持进行中。


最终验收：full app session16114 exit0，2385通过/0失败/11忽略211.62s；data476/4.25s、Web session92409 exit0 8.89s；最终source6文件与验证期间保持，protected ROM/state/m36/readonly checkpoint哈希保持，git diff --check通过。final Linux session76180 exit0，private入口保留HideDeoxys并设置原OnTransition图形变量150，确认开始Deoxys inactive；之后真实nav按caps依次十一touch、最终隐藏/退役/事件battle与Continue保留全部通过，15最终PNG已查看。retired时的debug Save不是自然菜单保存或完整中途脚本恢复证明。receipt recreation-deoxys-native-invisible-acceptance.json passed。

TELEPORT原CPU3048固定记录最终private-ROM复采及Rust全部task32字节/scalars匹配通过；receipt recreation-teleport-phase-acceptance.json kernel-passed/runtime_integrated=false。原mode0边界输入未结束按原data14比较保留；不宣称正常玩家卡住或自然task已接通。当前所有启动验证已terminal，没有提交/部署。

本轮完成真实Deoxys隐藏入口及传送原阶段逻辑前置。下一步把TELEPORT接到真实party确认/field task，补weather/audio/fade/mapload和Sprite y/y2，再实现EscapeRope/Dig另一套held-spin任务；Surf特殊隐藏、完整raw对象/调度与Sprite历史、自然QuestLog、全部新游戏主支线活动连续和全平台仍待。完整复刻继续进行中。


### 2026-10-10 TELEPORT到达初始化与独立天气门控

- 上一轮为状态核对，未改实现；本轮落实到达Task1。原ROM0x08085e0c调用0x0807aa70检查weather palProcessingState != 1；不能用gPaletteFade.active替代。Sprite y2=-(y-centerToCornerVecY+gSpriteCoordOffsetY)，signed8 corner与signed16输出保持，base y/对象网格不变；原门控通过才清除invisible、设置data0/1/2/14/15并播放SE_WARP_IN。
- 新arrival_waiting/step_arrival_initialization保持等待状态，发show_player/rise_sound信号，单次初始化后接既有下降阶段。模块仍未接Game，不冒称自然菜单/整段传送完成。原音频BGMusicStopped实际看map music state是否5/6/7，不等同于music_playing=false；这一证据约束后续runtime实现，目前未改音频。
- 新受控原CPU probe覆盖天气0..3×4朝向×4subsprite×8组signed几何，及其他252个天气字节，共764条，比较全部32task字节、y2、invisible和原天气predicate。signed overflow边界包含在内。先独立Python source arithmetic核对，再固定initialization.csv；SHA256 63babd93f2bfd21ed25ec52e219dc7e912b3081d902bf19b1a7a69c9ac00ce18。验证器private-ROM重采字节相等并执行独立算术审计；ROM/state保护哈希保持。
- 专项3通过/0失败0.01s，含原3048phase记录、764初始化记录、连续120次等待及一次性初始化。完整data478通过/0失败3.30s，Web check通过5.94s。本轮未改app运行代码，未运行新的Linux自然TELEPORT验收，也未把上一轮2385测试说成本轮重跑。首编辑脚本cwd错误未改文件，随后绝对路径patch完成并验证。
- 完整runtime仍欠锁控制/freeze/camera、真实Sprite动画与base y/y2生命周期、实际weather owner、map music transition/palette/mapload。DIG/Rope、自然QuestLog/Continue、全新游戏全部主支线活动连续、全平台仍待。所有本轮验证进程已terminal，无提交/部署，完整目标保持进行中。


### 2026-10-10 原MapMusic停止任务与脚本入口（最终回归进行中）

- 上轮arrival Task1/764原CPU门控及data478/Web已验收，为progress。本轮核查原BGMusicStopped=IsNotWaitingForBGMStop，状态5/6/7阻塞，与后端music_playing不同。落实FadeOutMapMusic state5到0路径及FadeOutBody独立声音时钟，普通播放但无transition时ready=true；重复停止请求不重启fade。
- 实际Game Script_FadeOutMapMusic入口从speed8+固定128帧改原Overworld_FadeOutMapMusic(speed4)+ScriptWait::MapMusic轮询。非活动TRACK第一次poll结束；活动TRACK16×4声音调用后停止，再下一MapMusicMain清state5。共享raw fade包含temporary，新增clock只在map-stop任务拥有时消费TRACK，避免改变胖丁等既有临时淡出；raw API仍不是完整原temporary/track interpreter实现。Mixer speed0 fade-out取消旧fade，不再强制speed1；fade-in0边界未在本范围声称实现。
- 原ROM FadeOutMapMusic0x08071ab4/MapMusicMain0x0807194c/StopPredicate0x08071ba0/FadeOutBody0x081dd97c，受控两种TRACK状态×speed0/1/2/4/8，共510逐调用样本；记录state/ready/interval/counter/volume/TRACK，先独立源码算术再冻结fixture。SHA2563b1dfd08982e5b7e6c3d525276f372a93865fe48a3eda5346ca9ddb64bcc3182；private-ROM复采字节/源ROM-state哈希及独立算术通过。trackCount0隔离算术，不证明原自然SoundMain/VBlank/field scheduler。
- 初专项3pass/0fail0.39s，初full2388pass/0fail/11ignore214.30s，初Web6.13s。代码复审将raw fade消费范围限制到map-stop owner，新增保留loaded tracks回归；最终full session92581/audio专项75202进行中，不能标最终验收。首Linux85142仅单次press完成转向、无实际一步触发中毒，明确SIGINT停止exit130，非通过；逐帧方向输入最终9839进行中。
- TELEPORT仍未接Game，不能把此实际脚本入口修复称为完整TELEPORT。完整music state1/6/7、temporary/fanfare/原track interpreter、实际weather/camera/Sprite lifecycle，以及DIG/Rope/完整raw对象/自然QuestLog/全新游戏全主支线活动连续/全平台仍待。无提交/部署，完整目标保持进行中。


视觉复查追加：raw-fade owner限定后full session92581为2389通过/0失败/11忽略238.08s；audio feature最终33279两项通过0.07s，含速度0取消fade保留当前track gain（FadeOutBody在fadeOI0不写volX），Web94239通过6.30s。首audio75202未启用feature而0 tests，非音频验证；74478启用feature先两项通过，随后gain复审修正后再33279通过。Linux9839走完整治疗但assert legacy字符串None失败，真实JSON为null；改正确Option序列化后12600过程及Continue通过，然而查看PNG发现recovered全黑，明确不能算视觉通过。追加64帧的70667仍全黑exit1，证实真正production缺陷，不是截图提前。

实际修复：白屏恢复消息结束后原Game直接start_whiteout_heal_scene，遗漏原field_screen_effect.c Task_RushInjuredPokemonToCenter states2/5 FadeInFromBlack与states3/6等待。新增whiteout_recovery_fade瞬态owner，真实start_screen_fade FROM_BLACK、保持锁定/报告whiteout_pending，完成再启动护士/MOM；删除原假16帧淡入替代hold。实际respawn室内clear weather走原FadeInScreenWithWeather default分支，原weather gate随palette结束；其他天气和forest preview不在此入口实现范围。现用既有screen fade时钟，不声称原全部palette/字符/Task逐帧scheduler已对齐。

调整旧fixture以检查消息/淡入/脚本三个实际边界：淡入期间不能移动、healer script尚未开始、fade0后才运行。最终whiteout专项68051十项通过0.90s；最终完整full42285、Linux可见截图44844、Web95415进行中，此前full不是这次fade修复的完整验收。Linux先前passed receipt已标superseded，最终需要可见恢复PNG才接受。本轮无提交/部署。

后续TELEPORT额外核对：原SetWarpDestinationToLastHealLocation复制native lastHealLocation；SetLastHealLocationWarp写heal_locations原城市室外map/x/y，Whiteout另映射室内respawn。现Game last_heal是室内center tuple，party TELEPORT直接用它也错误。例如原CeruleanCity(22,20)，当前用Center1F(7,4)。接runtime时必须同时纠正目标与旧测试，不保留旧错误目的地；不能把whiteout室内respawn当传送终点。完整目标仍进行中。


最终验收：包含实际复活淡入修复的full app session42285 exit0，2389通过/0失败/11忽略244.92s；whiteout最终专项10通过0.90s；native audio feature最终两项通过0.07s，Web95415 exit0 2.90s。Linux44844 exit0，私有m36入口实际一步触发中毒、原field poison脚本、music wait、blackout/respawn/治疗/可见恢复/恢复移动及治疗后API Save/Continue通过；最终四PNG已查看，recovered与continued均正常显示中心室内。不是原菜单保存、全新游戏或原全部scheduler/字符/palette逐帧等价。失败及superseded中间图不作为最终验收。

原510 CPU固定fixture最终private-ROM再复采/独立算术保持；六最终源码文件SHA与各相关最终验证期间一致，ROM/state/m36/readonly checkpoint保护哈希保持；git diff --check通过。Audio.rs最后gain修正由audio feature专项及最终Web验证；no-default full不包含native audio feature，未把它当全音频验收。receipt assets/recreation-map-music-stop/acceptance.json passed、teleport_runtime_integrated=false。本轮启动进程均terminal，无提交/部署。

本轮完成实际地图音乐停止等待及视觉验证发现的复活黑屏修复。下一步继续真实TELEPORT任务整合，并按原SetLastHealLocationWarp修正室外复归目标，而非现错误的室内whiteout tile。完整music/weather/native对象与scheduler/Sprite history、DIG/Rope、自然QuestLog/Continue回顾、全新游戏全主支线活动连续及全平台仍待，完整目标继续进行中。


### 2026-10-10 TELEPORT原室外治疗点目的地（验证进行中）

- 前轮实际music wait及复活真实fade完成范围验收，为progress。本轮原SetLastHealLocationWarp0x080554cc/SetWarpDestinationToLastHealLocation0x080554a4复制室外治疗点，白屏倒下0x080554bc另映射室内。受控原CPU20 id各恢复Pallet state、记录双方group/num/warpId/x/y；固定20条SHA2561496d2a3135fa6fff0763e19e7b44fe7300df4429058b2bafa36a58021e96d39，private-ROM重采一致，室外坐标另逐原heal_locations.json核对。
- 真实Game field_move_from_party TELEPORT改用last_heal_teleport_destination，以legacy center或outdoor身份投影原20行室外目的地，不修改whiteout字段；未知身份不拿室内误作终点。不是独立持久native lastHealLocation原8字节owner，不证明任意改写raw坐标保留。Pallet原(6,8)/室内(8,5)，Cerulean原(22,20)/室内(7,4)。
- 新Rust逐20原CPU室外/室内map数字身份及坐标对照，40种legacy身份实际field-move pending choice、保留原whiteout字段；Continue/缺失身份专项。原完整party菜单TELEPORT回归landing改为原city(22,20)，问句/YES/ShowMon原预期保留。专项7通过/0失败0.75s，含其他既有battle/pad TELEPORT回归；完整full53504、Web92048、Linux实际ABRA队伍菜单7491运行中，不能标最终通过。方法doc位置随后修正，不改行为；最终full基于修正后源码。
- 当前ShowMon末尾仍直接切图，整段自然TELEPORT task未接；phase3048及arrival/weather764 kernel仍未接Game。接下来继续旋转/升空/音频与fade/隐藏下降/控制、独立native lastHeal WarpData与完整weather/music/native对象/QuestLog/全剧情/全平台。无提交/部署，完整目标继续进行中。


验证补充：首full53504 exit0，2391通过/0失败/11忽略237.68s，Web92048通过9.62s。Linux7491固定160帧未等完问句，A仅快进打印、无YES确认，exit1；改轮询dchoice_live，54232 exit0，真实ABRA party/YES/ShowMon、室外22,20、恢复移动及API SaveContinue通过。补截图时间的60218已输出全部接受但工具返回exit143，不能作为干净exit0；93038重跑exit0。原初问句截图只显示截断首行，ABRA截图64帧能看到完整图形；这还暴露真正Question newline接入缺陷：party helper给实际LF，GameText把它当源空白，城市行不显示。

实际修正TELEPORT/DIG两个ask adapter，把实际LF转GameText原escaped newline marker后构造Dialogue，保留helper人类文本及其他ask原行为；20治疗点实际field-move测试新增两行断言，原完整party DIG场景也断言两行。编辑脚本最初count2断言发现实际全文件5个callsite后未改文件，随后只针对前两处TELEPORT/DIG，避免改变其余问句。修正专项17841七项通过/0失败0.75s；最终full71853、Linux文字/选项/ABRA/落点3979、Web12175运行中。此前full不是新newline源码最终验收。所有SourceFinal已记录，C共用probe helper也加入hash。无提交/部署，整段TELEPORT任务仍未接通，完整目标继续进行中。


最终验收：包含最终问句native newline接入的full app71853 exit0，2391通过/0失败/11忽略209.88s；最终专项7通过0.75s；Web12175 exit0 2.33s。Linux3979 exit0，原private m36 legacy center身份、生成合法ABRA20、真实START/POKéMON/TELEPORT/等待可选YES/ShowMon、城市室外(22,20)、恢复移动及完成后API Save/Continue全部通过；最终四PNG已查看，完整城市第二行与YES/NO、ABRA图形、室外落点/Continue均正常。不是全新游戏连续、原菜单保存或完整传送动画CPU scheduler等价。

原20 CPU固定fixture最终private-ROM复采一致，20室外坐标独立原heal_locations.json核对；Game20点两类legacy身份共40种pending choice/destination与两行问句、原whiteout室内值、Continue/未知身份，以及原完整party DIG两行问句/其他field move剧情全部包含在full。五最终源码（含C共用call helper）与验证期间保持，ROM/state/m36/readonly checkpoint保护哈希保持，git diff --check通过。receipt assets/recreation-teleport-destination/acceptance.json destination-and-question-passed；destination_runtime_integrated=true、teleport_task_runtime_integrated=false、native_last_heal_warp_owner=false。当前启动进程均terminal，无提交/部署。

本轮修正真实TELEPORT目的地和两问句显示。旋转/升空/音乐淡出/切图/隐藏下降/恢复控制整段task仍需接Game；legacy投影不等于持久原8字节lastHealLocation owner。DIG/Rope、完整weather/music/native对象与scheduler/Sprite history、自然QuestLog/Continue回顾、全新游戏所有主支线活动连续及全平台仍待，完整目标继续进行中。


### 2026-10-10 TELEPORT独立native lastHealLocation（最终验证进行中）

- 前轮只核对进度，属于no progress；本轮已接入原8字节LastHealWarp owner（含alignment byte3及signed16 x/y），Save/Continue明确持久、严格8个u8，legacy仅缺字段时按已知身份迁移一次。新游戏/教程Pallet初始化；setrespawn写原室外row且不清padding，单纯HealPlayerParty不改native owner。TELEPORT以raw为权威，不再每次重算canonical table；whiteout有效row按raw map选室内，其OnTransition再写canonical row。原非法map OOB及TrainerTower例外尚未在此范围对齐。
- 原SetLastHealLocationWarp/SetWarpDestinationToLastHealLocation控制CPU1088记录（256编号×4 sentinel＋64完整copy），独立逐20点及字节审计通过，固定SHA25667b93808fb6dde9b84e618e3a14b8a1fe2f1fd80cfb961d499e3087bded2ed78、private-ROM重采一致。无效id保留原字节，复制包含padding。data480/0fail3.29s，native新两专项通过；首次测试调用String.to_json().unwrap编译失败，改正确API后通过。
- 原SetPlayerCoordsFromWarp源码补查确认valid warp优先、invalid warp退raw、负raw落map中点；修正getter及专项，raw字节仍保留。首次full89989/Web88645/Linux41017基于此前版本，不能作这次fallback修改最终验收；最终专项87485两项通过0.51s，最终Web11583/Linux40457进行中，完整回归待最终重跑。
- Linux41017 exit0已验证旧Pallet身份与raw Cerulean(23,20)冲突时真实ABRA菜单/YES/ShowMon按raw落点、恢复移动与API SaveContinue八字节保持；四图已查看，非完整传送动画或全新游戏/原菜单保存。最终源码/protected四哈希已记录且不变。无提交/部署。
- 整段TELEPORT旋转/升空/fade/music/map load/隐藏下降/解锁尚未接Game；native目标handoff/location、weather/music、完整对象与scheduler/Sprite history、DIG/Rope、自然QuestLog/全新游戏所有主支线活动连续及全平台仍待，完整复刻保持active。


最终验收：包含原SetPlayerCoordsFromWarp边界处理的full app2134 exit0，2393通过/0失败/11忽略252.65s；data480/0fail3.29s、最终两native专项0.51s、最终Web11583 exit0 3.11s、最终Linux40457 exit0。Linux真实ABRA菜单/YES/ShowMon/非canonical raw(23,20)室外落点/恢复移动/API SaveContinue八字节保持通过，最终四PNG contact-final已查看。初full89989也exit0，2393pass/0fail/11ignore267.93s，但其源版本早于fallback修正，不替代最终验收。原1088CPU最终80736 exit0 private-ROM复采/独立审计一致；七最终源码hash保持，ROM/state/m36/readonly存档保护hash保持，git diff --check通过。receipt assets/recreation-last-heal-warp/acceptance.json last-heal-owner-passed、native_last_heal_warp_owner=true、teleport_task_runtime_integrated=false；本轮验证进程均terminal，无提交/部署。

额外下一步审计：原20个室外heal map全为WEATHER_SUNNY(2)，TOWN/ROUTE；原FadeInScreenWithWeather SUNNY走default，在palette.active结束后置palProcessingState IDLE，IsWeatherNotFadingIn读取该状态，不是fadeInActive。审计文件arrival-map-weather-audit.json已记录；这是下一实际arrival gate依据，不是已接入Game。完整目标继续active，接下来仍需旋转/升空/fade/music/map-load/隐藏下降/解锁整段TELEPORT及其余全复刻工作。


### 2026-10-10 TELEPORT实际运行任务接入（最终验收进行中）

- 前轮独立native lastHeal WarpData完整范围验收，为progress。本轮ShowMon结束改创建TELEPORT task，不再直接切图；实际Task1锁定/非player freeze/camera delta抑制、ObjectEventTurn face start/seek、57旋转＋33升空、Sprite base y独立偏移168且不改raw坐标/步数、原airborne priority1/subsprite2、palette与mapMusicStopped双门控后复制native lastHeal并map load、隐藏新玩家/SUNNY天气等待、真实y2下降/near-ground Begin/原task14比较收尾/解锁unfreeze/camera均已接Game。USE_TELEPORT effect也启动该任务；DIG/Rope仍待自己的原序列。
- 修正TELEPORT/DIG选择宝可梦参数：原ask提前return导致沿用旧field effect slot，现取实际所选成员，Linux第二成员ABRA验证；TELEPORT重置原cycling/cruise/safari/strength/flash/QL flags及相关vars并转on-foot。不是全部原PlayerAvatar flags/transition历史完成。
- Game每次实际departure callback逐360原CPU记录（4朝向×90）对比全部32task字节及dir/y/priority/subsprite；3原专项0.59s、含CPU新4专项0.61s、原完整party菜单专项1.36s；加20治疗点完整task专项5通过3.02s。原phase3048与initialization764最终private-ROM复采均通过；scope仍是controlled calls，不是自然原scheduler逐帧证明。
- 首check10298因误用不存在的strength_active字段exit101，删除冗余字段写入（原FLAG已清）；编辑脚本一次因comments位置assert失败而未写文件，其后cargo filter0不是验收，改精确位置后正常新专项通过。地图样式未改，无提交/部署。
- Linux15822 exit0，224帧任务/10图片，真实第二成员ABRA菜单/YES/ShowMon/spin/ascent/map-load/hidden/descent/landing/input/API SaveContinue通过，十图已查看。补black screenshot和完整黑屏像素断言，29339通过。额外源码审计发现cold boot sWarpDestination={}，普通Continue不改cache；不能初始化为当前地图。已改BSS八zero、Continue保留volatile cache、实际warp entry保留padding，task1初始data全zero并在首回调采facing/y。新boot/cache六专项4.96s及最终Init版本六专项2.97s通过；Linux21540 exit0，225任务帧/实际black/其余截图通过。
- 原OverworldBasic为RunTasks（weather prio80在TELEPORT prio0之后）→Sprite→UpdatePaletteFade。纠正SUNNY状态轮询到palette更新之前；增加palette已结束/weather仍1、weather0但玩家仍隐藏的真实边界断言。最终weather专项88108、full81689、Web18645、Linux89991进行中；首full52086为2398pass/0fail/11ignore216.24s，旧full24159/旧Web33846均不是此次最终天气顺序源码验收。九最终源码hash已刷新，最终四protected hash待关闭验收。
- 本轮只建立20正常治疗点/普通on-foot玩家的实际任务，既有palette clock、完整原CameraObject/Avatar/direction/Sprite/OAM history、所有warp producers/location、通用weather/music/native scheduler、中途API Save及自然QuestLog/全新游戏主支线活动连续/全平台仍待。完整目标保持active，不能标整体复刻完成。


最终验收：包含cold-boot cache、零初始化Task1及最终SUNNY更新顺序/边界断言的full app81689 exit0，2399通过/0失败/11忽略230.35s；最终teleport task六专项88108 exit0 4.75s（全部20点、360实际native departure callbacks、coords/steps/camera、双gate/独立weather边界、selected mon、boot/Continue/cache和恢复输入/完成后Continue）；最终Web18645 exit0 22.46s。最终Linux89991 exit0，226任务帧、五stage、十PNG final contact已查看，第二成员合法ABRA实际菜单/YES/ShowMon/原旋转升空/full black/map-load/hidden SUNNY wait/下降/landing spin/恢复移动/API SaveContinue及无step新增、raw八字节保持通过。不是fresh-game连续剧情、原菜单保存或完整原ROM自然scheduler等价。

原3048 phase和764 init final private-ROM复采一致，Game逐360 departure callbacks逐全部task字节和scalar匹配；九最终源码hash保持，ROM/state/m36/readonly save四保护hash保持，git diff --check通过。旧full52086为2398pass/216.24s；旧cold-boot但修weather前full24159为2399pass/212.17s，均已terminal且不代替最终源码full。README已更新当前Game接入状态并链接docs/regression-teleport-task，历史receipt保留原范围。receipt assets/recreation-teleport-task/acceptance.json teleport-runtime-integrated，teleport_task_runtime_integrated=true、native_scheduler_equivalent=false。本轮启动进程均terminal，无提交/部署。

本轮将TELEPORT从ShowMon后直接切图推进到真实任务流程。仍有既有palette时钟/完整调度、通用天气音乐、全raw Avatar/ObjectEvent/Camera/direction与Sprite/OAM/history、所有warp producers/location、DIG/Rope、自然QuestLog与Continue回顾、全新游戏所有主支线活动连续及全平台验收；完整复刻目标继续active。


### 2026-10-10 DIG / Escape Rope 共用升降 helper

上一轮状态核对为 no progress；本轮增加 rope_motion 数据层实现及原 ROM 受控 CPU 证据，为实际进展。原 WarpOutObjectEventUpwards 0x080857f0 / WarpInObjectEventDownwards 0x080858a4 共 7680 条调用，覆盖 state0–4、4 priority、4 subspriteMode、两 fixedPriority、八组 signed geometry、连续三调用及 subpriority 0/127/255；独立 Python 算术审计通过，Rust 逐全部32存储字节与 y2/priority/subpriority/mode/fixed/return 对照通过。固定 trace SHA256 beef6b4a5469957901688482b5672cd3dbfd0e0b92733a1d05545245dffc4563，最终 private-ROM 复采一致。

normal path 原升空11次、下降22次；下降保留初始 y2，-16恢复绘制属性但不清 fixedPriority，camera/sound 分支信号另有 source-based test，未宣称已独立采集原音频或 camera 副作用。data全量482通过/0失败3.28s，Web check通过8.98s，git diff --check通过；ROM/state/m36/readonly存档四保护hash不变。本轮进程均已terminal，无提交/部署。证据 assets/recreation-rope-motion-rom/acceptance.json，文档 docs/regression-rope-motion-rom/README.md。

当前仅完成共用垂直 helper，尚未接 Game；DIG/Rope 仍有直接切图实现，held face SpinObjectEvent、任务时序、逃离许可、物品文本、raw escape WarpData、完整切图/weather/music/隐藏到达/解锁待接入。没有宣称实际 DIG/Rope Linux验收或自然 scheduler 等价；完整复刻目标继续 active，其余完整对象/镜头/调度、自然 QuestLog 与 Continue、全新游戏主支线活动连续及全平台验收仍待。


### 2026-10-10 DIG / Escape Rope 旋转决策与地图许可

上一轮共用升降 helper 为 progress；本轮新增 rope_spin::Spin，逐原 SpinObjectEvent 0x0808576c 的 delay/numTurns、held 检查与清除、返回下一朝向及 setter 接受/拒绝决策。原 CPU 2880 记录覆盖 facing0–4、single/held/finished 八组合、六 delay 与十二 signed turns，独立 Python 原源码/Thumb ASR 算术审计、Rust 全样本及 private-ROM 复采一致，trace SHA256 860119461fc5b3185f54cbbf00bed8014e55eb0374205b70866c1e61b959be54。真实朝向在函数内不变，转向请求等待 Sprite held face callback；no-held status16 与 single movement 共存时原 counters 推进但 setter 可拒绝，已保留。不是完整 held Sprite 回调或 Quest Log playback owner。

实际修正 DIG/ESCAPE_ROPE 许可：原本仅凭 legacy escape tuple 导致住宅也可逃离，现两入口先读取 GameMap::allow_escaping。425 张索引地图与原 map.json 逐字段审计（98允许），转换器同步导出；禁止地图仍保留旧 destination、位置与绳子，新增真实 party 菜单/rope 路径覆盖住宅、Route1与Pokemon Center，修正旧住宅测试的错误期待。仍额外依赖 legacy tuple 存在，尚非完整原 raw WarpData/admission owner；这轮未把 DIG/Rope 的直接切图替换为实际任务。

首次 spin C 共用 include 因 main 宏重复编译失败，加入 ROPE_MOTION_NO_MAIN guard 后构建通过；原 vertical 7680 固定 trace 复采不变。最终 data483通过/0失败3.18s；app escape_ 专项7通过0.64s；full app2400通过/0失败/11忽略212.17s；Web check通过6.26s；converter Python compile、git diff --check通过。原ROM/state/m36/readonly save四保护hash保持；本轮进程均terminal，无提交/部署。证据 assets/recreation-rope-spin-rom/acceptance.json 与 docs/regression-rope-spin-rom/README.md。

下一步：escapeWarp 原8字节（SaveBlock1+0x24）、padding保留、signed8 setter坐标扩展、script warp ID、UpdateEscapeWarp facing delta/Forest例外及复制目的地；随后共用原 held face spin＋升降＋palette/music/map load/weather/隐藏/解锁任务、绳子原物品文本，实际 Linux 游戏流验收。完整 raw Avatar/ObjectEvent/Camera/Sprite/OAM/native scheduler、自然 QuestLog/Continue、全新游戏全部主支线活动连续及全平台仍待，完整复刻目标继续 active。


### 2026-10-10 native escapeWarp 原8字节 owner 与目标解析

上一轮旋转决策/地图许可为 progress；本轮新增 EscapeWarp([u8;8])，对应 SaveBlock1+0x24；保留 padding3，SetEscapeWarp 的 s8 坐标扩展写 signed16，完整目的地 copy。SaveState escape_warp_data 严格8u8、缺字段才一次 legacy tuple 迁移（保留旧 observed signed16，不伪造丢失的warpID/padding/history）；缺 legacy 为原 cleared SaveBlock1 八zero。Game独立 raw owner为权威，旧tuple仅mirror/report，正常 Save/Continue 保留所有bytes。

实际接入 setescapewarp 全四 formatwarp 形状及 WARP_ID_NONE；原 map types/facing delta/常磐森林排除与正常event entry writer；DIG/rope目标valid warp ID优先、raw坐标/负坐标midpoint fallback，ShowMon完结取当前raw而非问句旧tuple，copy进volatile WarpDestination全8bytes。原2112 setter/copy CPU记录、400 real-header UpdateEscapeWarp CPU记录独立Python审计、Rust对照及private-ROM复采一致；固定sha256分别85c09bd70e6299718cb37baa258ad69147c73665bd6abf7d0494ba9c35013981、f9c44eecc38ff2c0e1acba03ccd814917447b656dbfc9063c6e0728f9094e3c9。

初app escape_专项8pass/1fail揭示door entry使用actor tile会多加一格；补查原 SetupWarp(position)来自warp-event MapPosition，改用warp.x/y后Route4实际门外(19,6)断言正确，final专项9pass/0fail0.63s。最终data487pass/0fail3.28s，Web check exit0 15.12s，full app2402pass/0fail/11ignore209.22s；git diff --check通过。Linux最终private checkpoint真实START/BAG/rope USE/消耗/冲突legacy忽略/Route4(19,6)/API SaveContinue全bytes保留通过，三图contact已查看。初QA Route3人为坐标位于岩壁且bag未关闭；最终QA改真实门外canonical点并关bag，当前原物品文本/完整动画仍未实现，截图与receipt不宣称完成这两项。ROM/state/m36/readonly四保护hash保持，source九hash记录；本轮进程均terminal，无提交/部署。

证据 assets/recreation-escape-warp/acceptance.json、docs/regression-escape-warp-rom/README.md。控制CPU证明setter/copy/entry函数而非自然native scheduler；本轮没有接整段DIG/Rope Task，仍保留ShowMon/use后直接切图。下一步接原held face spin、11升空/22下降、palette/music/map load/weather/隐现/解锁，以及rope原player use-item消息。完整raw Avatar/ObjectEvent/Camera/Sprite/OAM/scheduler、自然QuestLog与Continue、全新游戏所有主支线活动连续及全平台仍待；完整复刻目标继续active。


### 2026-10-10 DIG / Escape Rope 实际共用任务与 Linux 验收

上一轮状态汇报为 no progress；本轮继续核对真实工作树并完成 runtime 接入/修正与新证据，为 progress。DIG不再ShowMon后直接切图，ESCAPE_ROPE不再use后直接切图；绳子先消耗、显示PLAYER两行原使用文本并等待确认，再进入共用task。Spin通过既有held face/Sprite callback执行，departure保持地图/网格/步数，60旋转回调（20时SE_WARP_IN）后11回调y2升至-88；双palette/music gate后解析当前raw escapeWarp、切图和full8copy。到达重建Sprite y2=0，隐藏等待SUNNY weather fade-in完成，随后22下降回调，-16恢复绘制属性但fixedPriority留至原朝向+held finished完成；完整解锁/NPC解冻/恢复输入，完成帧仍保留task ownership。

原ResetInitialPlayerAvatarState改变未来Avatar而非当前；拆出escape state reset，绳子保留当前bike直到地图加载再onFoot，DIG/TELEPORT显式onFoot保持各入口行为。初专项发现旧y2带到新Sprite造成-172，重建y2归零修正；最终held callback原被同帧普通field清掉，保留完成帧task ownership修正。Linux截图曾揭示item window box_age=0导致无文字框，按DisplayItemMessageOnField即时copy窗口并接正确draw路径修正；最新31张截图已复查，PLAYER两行文本可见、第二成员DIGLETT ShowMon正确。

核对原ApplyCurrentWarp确实保留sWarpDestination；TryFadeOutOldMapMusic先读旧cache再copy escapeWarp。BGMusicStopped实际委托IsNotWaitingForBGMStop，普通播放loop也ready，只有states5/6/7等待；当前state5 owner已正确，所以不引入错误强制fade。补强真实Route4 door entry测试，等待180帧且保持MtMoon普通music后rope仍完成。Linux第三场景自然从Route4(19,6)进入MtMoon再settle/use，原entry writer存raw[3,22,255,173,19,0,6,0]、返回门外/input/API SaveContinue全部通过。三场景任务观察188/190/187帧，10/10/11截图；prepared checkpoints仍不是全新游戏连续剧情或原菜单save。

最终full app handle50942 exit0：2406pass/0fail/11ignore245.17s；初补强test因id_of返回Option编译E0308，修正expect后才重跑此final full。6专项0fail0.60s为补强前source，final full覆盖全部；Web30690 exit0 11.17s（之后仅cfg(test)补强），Linux三场景10130 exit0；首次最终两场景38328也exit0。之前2405全量不代替final source结果。data helpers本轮未变，487全量及7680 vertical/2880 spin/2112 setter-copy/400 entry原CPU复采证据沿用前轮，四固定fixture hash本轮复核未变，没有宣称这轮新采完整native task。

最终source hashes/四保护输入hash/验收receipt在assets/recreation-rope-task/acceptance.json，ROM/state/M36/readonly save保持；git diff --check通过，本轮所有启动进程terminal，无提交/部署。docs/regression-rope-task/README.md及三个helper/owner README已更新接入现状，历史receipts保留原范围。native_scheduler_equivalent=false。

下一步仍需原task priority8/80及完整scheduler、full raw Avatar/ObjectEvent/Camera/Sprite/OAM与direction NONE/history、完整MapMusic1/6/7/fanfare和通用weather、bag-return fade/自然QuestLog与Continue回顾，以及全新游戏全部主线支线活动连续验收/全平台。完整复刻目标继续active，本轮不是最终交付。


### 2026-10-10 MapMusic 控制状态、真实换曲与离港渲染回归

上一轮DIG/Rope实际任务批次为progress；本轮新增map_music原控制存储、实际state1/6/7换曲和新原ROM证据，为progress。原fadenewbgm是fade32后立即bgm，旧曲淡出被覆盖；现fadenewbgm/fadedefaultbgm走speed8 state6，等待原TRACK停止及Task_Fanfare inactive后播放next。state7支持淡出后新曲从零gain淡入；替换进行中过渡只改目标，不重启fade。PlayNew/Stop为state1，SpecialMusic比较current避免重启；playbgm接state1并支持save flag。原Main状态0/2/3/4/未知不变，state5只等TRACK，state6/7额外等fanfare，stale fadeInSpeed保留规则已实现。

原ROM2520受控CPU记录：七操作（Main/Reset/PlayNew/Stop/FadeOut/FadeTo/FadeToIn）、十states0–8/255、active/inactive TRACK、真实存在/不存在Task_Fanfare、songs0/293/65535、speeds0/4/255。逐current/next/state/fadeIn/ready和setter fade interval独立Python原源码审计；Rust逐2520记录/动作核对；private-ROM最终复采一致，trace SHA256 a33dff0e3033653556cb8b63b79d0c460f17d39ea690f34520580460e326a561。不是完整原scheduler/PCM等价；此前510 stop/fade fixture在final full继续通过。

首次接入全量2403pass/5fail249.12s揭示旧即时事件期待及真正漏StopMapMusic：原进化每row StopMapMusic+Overworld_PlaySpecialMapMusic，现保留stop使每row重排同曲；原src/main.c在callbacks/RunTasks后MapMusicMain，Game拆begin/finish音乐阶段到帧末，保证callback发出的state1在同帧music poll播放。普通fanfare计数器零时destroy callback后再允许换曲。地图直接enter/dismount外部测试补一个实际frame，已经相同saved曲不重启的旧测试改正确期待。后一次2407pass/1fail240.53s为S.S.Anne测试game_on没有初始BGM；补正常SpecialMusic初始化后target1pass0.44s，再final全量2408pass/0fail/11ignore274.62s（54286 exit0）。初u8/u16 fixture编译错误已修；不拿任何旧失败run替代final结果。

Linux实际S.S.Anne OnFrame fadenewbgm/50hold/departure验证：先settle SSAnne music，再原scene var触发；旧曲frame1、SURF仅frame137出现，五PNG复查。初QA误用vars dict（真实为tuple list）、错误水上坐标导致初曲SURF、断言字段写ss_anne而原script标签SSAnne_Exterior，均修正为私有checkpoint真实dock(32,13)、vars tuple/实际script标签。实际渲染曾触发WAKE_TILES读index512越界，原FRAME(8)是8*32=256byte而非512；改0x100 stride，专项覆盖两个wake及全部四smoke画面，最终实际scene不再崩溃。

截图同时发现船体只显示小部分，不能宣称船体画面通过。原gfx151与当前dimensions同为128x64，size4096，gObjectEventSpriteOamTables_128x64为四64x32子精灵tiles0/32/64/96及priority1/2；完整子精灵layout/位置/priority应用仍待，是下一优先具体缺陷。音乐正确和无崩溃不替代完整离港场景验收。最终Linux rope/dig/natural cave-entry三场景再次通过188/190/187观察帧，31PNG复查；全体36截图仅限本范围。原菜单save/全新游戏离港或所有剧情连续没有证明。

最终data488pass/0fail4.37s；Web final83290 exit0 7.49s（后仅test初始化修改）；audio features=audio 两zero_speed tests pass0.13s，修正speed0 fade-in不强制speed1，保持loaded loop零gain。初未启audio运行0test不作为证据；final portable/full原控制测试已通过。final ship实际82363 exit0、escape57626 exit0；原ROM/state/M36/readonly四保护hash保持，九source hashes复核，git diff --check通过。本轮进程均terminal（最后原replay58262 handle missing、verification.json完整固定结果）；无提交/部署。

receipt assets/recreation-map-music-transition-rom/acceptance.json与docs/regression-map-music-transition-rom/README.md；旧stop及rope任务README链接当前控制实现，历史receipts保留。下一步修圣安奴船体native subsprite绘制；其后仍有direct PlayBGM/PlayNewMapMusic全producer、完整fanfare/script wait/临时fade/track interpreter、全对象/Avatar/Camera/Sprite/OAM/native scheduler/weather、自然QuestLog/Continue、全新游戏全部主线支线活动连续及全平台。native_scheduler_equivalent=false，完整复刻目标继续active。


### 2026-10-10 原版 NPC 子精灵与圣安奴号完整离港验收

前一状态汇报核对了仍在运行的全量测试，为 verified wait；本轮完成最终证据、视觉检查和台账收尾，为 progress。船体缺块的根因是把原 pic-table 的64×128 tile-stream当成整体矩形；原gfxInfo为128×64，原表四块64×32分别取tiles0/32/64/96。新增独立extractor与ObjectSubsprites数据，接入NPC分块位置、翻转、像素和priority，裁剪使用实际子精灵并集。没有重生成picture bank。所有152图形绑定、9表、54cases、318独立piece由原GetObjectEventGraphicsInfo CPU采样1479行核对，固定trace SHA256 bb91d9838367f2131191a48441cbd7080dcb64aa95242160a3c40f532264f7ee；最终private ROM复采一致。原128×64 PNG参考验证四种翻转，app验证多个偏移下bounded/unbounded全像素和priority一致。

离港位移改原整数Sprite.x2=-(slide/5)，保留boat ObjectEvent逻辑坐标；offscreen读上一帧x2，wake在hold结束后显示，烟独立保持生成位置。新增测试证明位移不改px或raw current/previous coordinates/步数。最终Linux私有SSAnne checkpoint跑完1340观察帧：汽笛frame60/1155，SURF frame137，返回VermilionCity (23,34)、scene var2和API save正确。额外等待90帧后检查实际城市画面，START打开/B关闭通过；8张最终截图已查看，船体完整、淡入结束后画面与菜单可见。不是全新游戏船上剧情或原菜单save验收。

最终app 2410pass/0fail/11ignore 244.64s，data490pass/0fail5.49s，Web wasm32 check通过38.94s。早先2408结果在新测试/最新位移修正前，不作为最终source结果；首次参考PNG尺寸assert失败后的0-test运行也不作证据。ship_专项6pass包括3项无关friendship测试，不宣称6项专用离港测试。最终Linux补验handle94838 exit0，app PID4150914/4152765均terminal且完整success footer；data/Web均terminal，原ROM/state/M36/readonly四hash复核保持，git diff --check通过；无提交或部署。

证据assets/recreation-object-subsprites/acceptance.json、docs/regression-object-subsprites/README.md。历史MapMusic receipt保留原缺船体范围，README链接本轮修复。native_scheduler_equivalent=false：原CPU证明绑定与stored layout，未执行完整AddSubspritesToOamBuffer或自然scheduler。runtime当前普通NPC取elevation cases0/1/2；原longgrass3/4/5需要回调写入的缓存状态，fixedPriority历史、OFF/IGNORE_PRIORITY、全局OAM排序/容量、player/camera/VRAM/scheduler仍待。全新游戏全部主线、支线、活动连续通关及全平台仍待，完整复刻目标继续active。


### 2026-10-11 子精灵表缓存与原版 primary OAM 回退

上一轮完整船体与验收记录完成，为progress；本轮新增回调缓存、primary绘制修正及原ROM证据，为progress。NPC此前每次绘制按previousElevation重新选table，现使用Sprite生命周期的独立缓存；新建/重建/释放回到0，实际Spawn/Begin/Finish ground pass才更新，FixedPriority保留旧值，clear动作及无trigger回调不重写。player/NPC/camera ground-cache lifecycle、新Sprite固定flag、NPC Save/Continue重建及实际子精灵priority都有专项验证。get_object_ground暴露ground-owned cache，不宣称覆盖Rope/Teleport已有单独phase字段或完整共享Sprite状态。

原ROM受控调用UpdateObjectEventElevationAndPriority (0x080681ec)65536行：四坐标pair、fixed两态、16历史previousElevation、全部256packed table/mode byte、两个OAM byte。实际pair提供grid0/3，未独立采grid15；grid0保留history所以验证全16 lookup。512行额外调用IsLongGrass (0x08059f4c)和SetObjectEventSpriteOamTableForLongGrass (0x08068154)，覆盖256behavior及disableCover两态，原predicate恒FALSE且helper不改Sprite。66048trace hash 2fbb9f9878f8c4529527a586b5220ecc22b98d556367eaf78ebe05dac771acb2。此前把long-grass3/4/5普通选择列为待实现过宽，原火红回调不会选这些表，不能引入Emerald行为；历史receipt范围保留，README已纠正链接。

缓存table0暴露原primary回退缺陷：TownMap raw16×32与primary32×16不同，Seagallop raw32×128与primary64×64不同；现用原OAM宽度按tile stream采样、gfxInfo corner确定位置/裁剪。原GetGraphicsInfo核对全152 primary dimensions（primary.csv hash fcae64bb7d672212da60a9e601e6715413603b184f9650448da916c34cf67f99），原ROM pic-table读取TownMap/Seagallop首图2304 bytes（hash760663c17be1551efedde9f8e62c2dcdff65878c345464bc8c281c7a1b49c349），独立PNG/gbagfx packing审计一致。初PNG参考测试失败先揭示透明RGB不canonical，再揭示TownMap16×16打包不等于32×16硬件primary布局；改为原ROM tile streams与native所选source palette重建参考，未把生产代码改成错误PNG布局。data逐像素/四翻转通过，app逐240×160全画面像素及原anchor bounds通过。不是硬件palette buffer或完整自然OAM CPU证明。原picture bank未重生成，extractor --check仍一致；新增独立base-OAM asset。

最终app2413pass/0fail/11ignore257.51s（42438 exit0），data493pass/0fail5.00s（27135 exit0），Web check6.78s（97574 exit0）。primary修正前2412app/491data和Linux只作历史诊断，不替代final。最终Linux76121 exit0：真实SSAnne OnFrame完整1340观察帧、cached table1/boat rawcoords保持、两horn frame60/1155、SURF frame137、VermilionCity(23,34)/scenevar2/API save正确；90framesettle及START/B输入恢复通过，8张最终PNG已查看。prepared checkpoint仍不是全新游戏船上剧情或原菜单save。

验收assets/recreation-subsprite-state/acceptance.json及docs/regression-subsprite-state/README.md；原ROM/state/M36/readonly四保护hash保持，final source hashes逐项复核，git diff --check通过。启动进程全部terminal，无提交/部署；native_scheduler_equivalent=false。下一步仍需Rope/Teleport与ground共享Sprite table读写、完整player/surf/camera/virtual/affine/OFF/IGNORE_PRIORITY、全局OAM历史/容量和scheduler；自然QuestLog/Continue以及全新游戏全部主线、支线、活动连续通关与全平台仍待。完整复刻目标继续active。


### 2026-10-11 子精灵模式、Rope/Teleport 传递与原 OAM 输出

上一轮ground table cache/primary OAM修正为progress；本轮新增独立mode bank与真实phase读写、绘制修正及CPU证据，为progress。明确此前下一步措辞有误：Rope/Teleport的subsprite字段实际是subspriteMode，不是subspriteTableNum。table继续只由ground callback写；mode独立初始化(has tables→ON)、release/rebuild，并在Rope/Teleport实际step前读取live值、step后写回。到达weather wait后读取当前模式而非硬编码1，原phase恢复保存mode；没有把mode0当table0覆盖地面历史。get_object_ground同时暴露两个字段。NPC OFF走primary OAM，IGNORE_PRIORITY保留parent，其余enabled mode用childpriority；普通非surf/非ShowMon玩家OBJ/BG priority也按相同规则，surf独立blob及所有producer仍待。

原BPRE AddSpriteToOamBuffer (0x08008a64→AddSubspritesToOamBuffer0x08008ad0)真实受控CPU输出：152 gfx×4 mode×3 table(0/1/2)×4 parentpriority×4 flips=29184 cases、29616 OAM rows，逐attr0/1/2核对shape/size/position/flip/tile/palette/priority。固定x50/y60、tile123、palette7、OAM limit128，不证明capacity截断或全局排序。独立Python按原C corner/表布局审计每行，再Rust用runtime数据验证全部；private-ROM最终复采逐bytes一致。trace hash b8e619a9adf88a1ce79d2a8176a0ba199e087ec73f011a9026fd84cf86fd126b。原Rope/Teleport phase fixtures在final data继续通过，本轮未新采完整自然field tasks。

mode专项最终6pass/0fail0.90s，含旧cache/ship及新mode/rope/teleport三测试，不宣称6项全新。初Teleport测试错误期待departure保存arrival slot14，纠正原源码只arrival保存；之后错误期待synthetic mode0 arrival完成。原BPRE在结束阶段以slot14保存mode比较cardinal1..4，mode0停在落地后的旋转状态，不能改成slot15使其虚假完成；测试保留原行为、其他modes恢复并结束，普通新Sprite ON到达完成。测试arrival也先rebuild清掉departed Sprite base displacement以匹配真实mapload。上述初failed targeted不作final通过证据。

最终app2416pass/0fail/11ignore235.47s（19966 exit0），data494pass/0fail4.48s（9839 exit0），Web8.29s（57629 exit0）。Linux escape三场景38497 exit0：rope/DIG/natural cave-entry观察188/190/187帧，逐live mode bank与phase mode比较，完整文本/ShowMon/升降/warp/隐藏等待/落地/输入/API SaveContinue通过，31PNG复查。自然Abra第二成员party菜单TELEPORT40205 exit0：226观察帧、11PNG、输入/正确Cerulean raw lastheal目的地/API SaveContinue通过；42最终截图已查看。Teleport最初contact.png不存在，生成实际11图contact-final后复查，未把失败查看计为完成。

证据assets/recreation-subsprite-mode/acceptance.json、docs/regression-subsprite-mode/README.md；前README链接分清table/mode，历史receipt范围保留。四保护ROM/state/M36/readonly hash保持，source hashes记录，git diff --check通过；启动进程全部terminal，无提交/部署。native_scheduler_equivalent=false。下一步仍需graphics change/affine/buried/virtual等所有mode producer、完整player/surf/effect/camera共享Sprite属性和VRAM、全局OAM历史/容量/自然scheduler、QuestLog与全新游戏全部主支线活动连续验收/原save菜单及全平台。完整复刻目标继续active。


### 2026-10-11 新游戏开场连续验收与双子岛水流提前停止修正

上一轮为进度汇报，未新增实现或证据，分类no progress；本轮复核当前工作树并发现/修正真实剧情缺陷，为progress。旧新游戏m01–m05五节点虽通过，但开局已经带seafoam_b3f_current_stopped/seafoam_b4f_current_stopped。根因refresh_seafoam_currents在所有地图加载和落石结束时检查两个楼层，在首次Route20初始化隐藏落石前就把未隐藏的drain pair当作完成，永久跳过原推石谜题。原B3F/B4F脚本只在对应OnTransition判定，Route20只在原STOPPED flag未设置时重置链。

删除全局helper及两个调用，交由已有原编译楼层脚本判定/切layout。Route20缓存清理读同一原flag；has_flag兼容旧mirror，原set_flag/clear_flag同步mirror，不再提前生成。没有静默重写旧存档，无法仅靠stop marker区分真实解谜和旧缺陷。旧opening/checkpoints保留为缺陷证据，新连续起点使用checkpoints-fixed。新增测试覆盖开局/无关地图/首次Route20/未完成楼层/另一楼层不误判/对应楼层完成/完成链保留/clear原flag清mirror。已有准备fixture的未解谜状态显式清原bit；不是删断言掩盖问题。

专项6pass/0fail0.44s；full app53892 exit0：2417pass/0fail/11ignore221.21s；Web92869 exit0 15.85s。此后仅移动helper与解释文档到has_flag说明前，未改执行逻辑，Linux Continue QA重新构建当前source通过。data本轮无修改，494全量沿用前批，不宣称本轮新跑。原规则依据decomp B3F/B4F/Route20脚本，本轮没有新增原CPU采样或自然原ROM全剧情证明。

Linux48416 exit0：全新private save实际开场/命名/Charmander球/研究所对手战/Route1/常磐Mart包裹/返程Oak图鉴五节点全部通过304.7s，4battles/1whiteout，重试按自然流程，未加宝可梦/等级/物品/flag/warp。command census newgame1/press683/step_frames1802/press_sequence736/wait_until16/save5。newgame由debug命令启动intro，save为API，不证明原标题/存档菜单。全部五archive无提前stop marker；从各副本Continue等待90帧/截图QA30054 exit0，五PNG contact已查看、阶段原件hash保持。初截图脚本把Game.cmd返回data误作完整response导致KeyError，修正后重跑成功，不把首次失败计通过；一次glob m*.json扫到manifest KeyError后改m0*.json范围。

receipt assets/recreation-fresh-main-20261011/acceptance.json、docs/regression-fresh-main-seafoam/README.md。四ROM/state/M36/readonly保护hash保持，source/evidence hashes记录，git diff --check通过。所有本轮process均terminal，无提交/部署。旧m24路线明确依赖错误calm layout，完整fresh验收到双子岛时必须推石解谜，不能把旧prepared通路宣称原版正确。下一步从新m05实际存档继续森林/小刚，完整主支线活动、原save菜单/QuestLog、完整Sprite/OAM/scheduler与全平台仍待；完整复刻目标继续active。


### 2026-10-11 双子岛真实楼梯/落洞/冲流接入与森林驱动中毒修正

上一轮双子岛stop判定与m01–m05验收为progress；本轮新增runtime修正、真实洞口证据及驱动修正，为progress。B3F→B4F来源地图无条件scene=1误伤两处普通楼梯；原EnterByFalling脚本才是writer。删除强制写入，新增楼梯回归先在旧code复现1!=0，再修正。真正原冲流脚本测试揭示B4F_OnFrame/OnWarp因两个special不runnable，新增ForcePlayerToStartSurfing与SeafoamIslandsB4F_CurrentDumpsPlayerOnLand；后者共用原有北向StopSurf任务，清saved music。隔离extractor输出只有map_scripts两roots的runnable改变，其余objects/triggers/references/specials四文件bytes不变，正式只安装map_scripts；最终--check通过。

实际hole测试进一步揭示Fall结束漏VAR_TEMP_1原writer，以及OnWarp surf请求被晚执行的地图初始化覆盖、普通水步误用Seafoam初始on-foot规则。接FallWarpEffect_7的Seafoam+surfable条件至现有fall完成点；初始化提前到OnWarp前，已有surf在普通water steps保留，land才退出。原完整七phase落洞下降/晃屏仍未接，本轮不宣称native animation/scheduler等价。QuestLog playback skip亦未在当前field runtime实现，正常play producer已接，完整QuestLog仍待。

专项最终9pass/0fail0.61s（59059，saved-music补强前）；direction独立1pass0.61s，final full覆盖全部。最初helper插入重复IsPlayerSurfingNorth注释导致放进struct，93级联编译错后移动到impl；首次stair-only专项6pass1fail揭示未启用OnFrame，actual-hole专项8pass1fail揭示surf被取消，均修正，不计为最终通过。早full85184 exit101：2418pass1fail旧field-current test用scene1抑制guard但当时OnFrame不运行；按原起点27,21/三script steps改断言。中间full48777 exit0：2420/0/11ignore278.20s，在savedmusic最后补强前；final full40693 exit0：2420/0/11ignore290.77s。data78906 exit0：494/0/4.63s（最终data assets相同），Web17040 exit0 4.01s（最终source）。不再拿中间通过替代final。

Linux final hole82244 exit0：私有m05副本、Route20真实reset、debug准备B2F(23,8)后实际按键落洞，800frames/20状态变化，原B3F current→B4F(27,21)→三步(27,18)、surf与scene0/API save/START/B解锁；final stair30986 exit0：实际楼梯进入B4F(15,9)on-foot/scene0，不再假冲流。prepared setup非全新游戏自然到Seafoam；本轮原规则是decomp source，无新ROM CPUtrace。7final PNG contact已查看（含poison回家），所有stage原件hash不改。初probe get_vars命令不支持，改private API save/read，不把失败计通过。

主线从fresh m05首次stage89097实际grind到L10并进入森林，FieldPoison pending+dlg已完全打印，但Game.settle_whiteout只step8不A，陷入等待。保留forest-poison-stall.json/旧完整protocol，确认代码与live数据缺陷后SIGINT known PID213849，handle89097 exit130；不是timeout当终止。frlg.py pending+dlg改正常tap A，其余pending等待。prepared1HP Poison副本回归47867 exit0：正常步行触发、中毒晕倒文本确认、妈妈正常治疗后HP22/field解锁，未debugheal。新真实stage85383已从原m05 hash重新启动，forest-brock-fixed-driver，源码/二进制hash记录launch.json；该stage仍live、未完成森林或小刚，下一turn持续poll同handle，不重新启动。

证据assets/recreation-fresh-main-20261011/acceptance-seafoam-current.json、docs/regression-seafoam-current/README.md；旧开局receipt范围保留并链接新owner。四保护ROM/state/M36/readonly hashes保持，m05原件619d56f7…不改，gitdiffcheck/pycompile/extractorcheck通过；本轮仅85383继续live，其余已terminal。无提交/部署。后续仍要全新全部主支线活动、真实Seafoam Strength谜题（旧m24路线依赖错误calm）、原save菜单/自然QuestLog、完整rawSprite/OAM/scheduler/落洞任务及全平台。目标继续active。


### 2026-10-11 原版落洞下降/晃屏 CPU 证据与真实森林恢复续跑

上一轮双子岛producer/poison-driver修正为progress；本轮受控原ROM四phase采样、独立审计及复采固定证据，为progress，主线同时verified wait。首poll85383明确stilllive，启动source/binary hashes未变，不重启。其后实际森林FieldPoison晕倒/治疗流程完成，log记录attempt1后在ViridianCenter(7,4)正常replan，修复已在非prepared主线中生效。后续latest ViridianForest(5,18)、CHARMANDER L11、HP16、no pending，仍未宣称m06或Brock通过。

原七callback table 0x083cc034按ROM pointer与Thumb对照绑定；本轮仅FallWarpEffect_3/4/5/6原CPU 0x08084580/0x080845f4/0x080846ac/0x080846c8。8305 rows分576/7680/4/45，每次重新加载原state再改privateRAM；y/角点/coordOffsetY/全部模式/表0或63/速度1,2,4,8及synthetic-1/accumulator/restore guard/saved mode/有符号shake边界。独立Python逐return、y2、rawObject flags、packedmode/table、prioritybyte、16signed taskwords和raw pan存储核对，整数wrap/负振幅算术减半来自原Thumb，不凭视觉估计。

初phase6 audit失败8260行揭示探针PAN_X地址读错0x03000e80；读原SetCameraPanning literal为0x03000e98，修正后重采88411 exit0，8305 rows全审计通过。初错trace保留诊断，不作fixture。finalprivate-ROM replay18476 exit0，与fixture逐bytes相等，固定sha2563bc8a8f4c26fabc162da437dab7f6e2165784422be8e1a4dd0d617f0af59a35e。ROM/state/M36/readonly四hash保持。没有调用phase1/2/7或自然native scheduler；没有runtime integration，不能把受控phase证据宣称完整落洞动画通过。

证据assets/recreation-fall-phase-rom/acceptance.json、docs/regression-fall-phase-rom/README.md/trace.csv及verify_fall_phase_rom.py；C通过编译，Python审计/复采通过，gitdiffcheck/pycompile通过。runtime与正在运行main source/binary均未变，不重复无关2420app/494data/Web检查。采样/复采进程均terminal，主线85383仍live，下一turn继续该handle确认m06/m07和阶段存档。无提交/部署；完整主支线活动、全fall arrival phase及rawSprite/OAM/scheduler/自然QuestLog/原save菜单和全平台仍待，目标继续active。

本轮稍后同一85383实际完成m06：log `[ok] m06 at PewterCity (15,18) t=820.6s`，actual archive29977bytes，SHA256f7abbc344c6b3ecde0664fac7fc3ee6eb665ef39bd33b824ba05b7cd9bea8554，CHARMANDER L11/HP16，原Pewter map flag及gym guide场景通过驱动断言。固定m06-progress.json保留live progress的这个时点，避免后续m07更新造成证据hash陈旧。m06 API archive副本Continue QA2694 exit0，90framesettle/START/B，2PNG已查看，原件hash保持/无Seafoam提前stop。accepted-m06 receipt只接受该节点；stage整体仍live且m07未通过，当前Route2北草地自然grind L12，不注入等级/物品/flags。live protocol前缀census只有press/step_frames/press_sequence/wait_until/save。source/binary仍与launch一致，下一turn继续85383，不重启。


### 2026-10-11 落洞四阶段 Rust scalar 实现

上一轮状态核对实际poll85383仍live，分类verified wait。本轮新增firered-data::fall_phase，实现原FallWarpEffect_3/4/5/6的signed16下降、速度累积、ObjectEvent rawflags、独立mode/table恢复、落地与camera shake状态及TRUE同帧dispatcher信号，为progress。原priority byte和无关taskwords保留，camera输出是requested偏移，原rawY基线32由owner处理；ground triggers只写不在scalar消耗。两个sound ID按原callback source绑定，CPUtrace不采音频，未宣称音频ROM实测。

生产Rust对8305原CPU固定fixture逐完整taskdata/y2/rawflags/packedmode/table/prioritybyte/return/pan与callback输出一致，覆盖576/7680/4/45。初测试parser错误读取column19，修成out_data18/callback17；首次fail保留session65278，不作通过。final data49985 exit0：495pass/0fail3.29s；Web2805 exit0 7.25s。rustfmt仅新文件、gitdiffcheck通过，四保护ROM/state/M36/readonly hashes保持。acceptance为assets/recreation-fall-phase-rom/rust-scalar-acceptance.json。app运行逻辑未改，2420app结果沿用上批，不宣称新跑。

尚未把scalar接入advance_warp_fall；当前游戏仍只有近似到达fade，phase1/2/7的天气/heldmovement/camera ownership、groundcallback调度和完整自然落洞证明待完成。85383本轮连续poll仍live，同一log只有m06通过，小刚未验收，无重启、无提交/部署。完整复刻目标继续active。


### 2026-10-11 落洞到达任务接入、warphole修正与第一徽章连续验收

上一轮Rust scalar与8305原CPU fixture对照为progress，本轮接入真正游戏到达任务/修正冰瀑warphole/完成m07证据，为progress。保留洞口出发20/60帧，地图建立后启动fade/music/weather、锁控制与对象、camera reset2/held face/liveMODE保存/priority1/mode2隐藏；weather开放仍yield，下一帧原下降，-16处恢复mode/清fixed并原groundBegin/草效果，落地请求stop/landing回调并SE_M_STRENGTH；phase5同帧开始shake，12次4/-4/4/-4/2/-2/2/-2/1/-1/1/-1，完成后下一帧恢复camera/NPC/controls，随后才执行Seafoam surf/temp1。draw与对象visibility使用同一个pan。独立MODE不会覆盖TABLE缓存。

初旧test16fade即结束断言失败11241，补真实arrival逐帧assert后7828 targeted pass。首次Linux9977错误期待B3 current->B4也有fall，protocol证明B4为原脚本普通warp，修QA，非runtime缺陷；44169中间通过。早full59879及69443各2419pass1fail11ignore：冰瀑原warphole直接stage2而无arrival初始化。提取start_fall_arrival共用入口、真实薄冰test要求全部到达phase；32606 targeted1pass0.39s。补ground effect共享helper后最终source不再变。finalfull37056 exit0：2420pass0fail11ignore218.80s；Web89066 exit0 7.53s。data source未变，本轮沿用上一批495，不宣称新跑。

最终Linux98508 exit0：prepared m05私有副本、Route20reset/B2F23,8准备后实际洞口按键，700单帧观察B3F23,9全部phase/12pan/隐藏prioritymode/锁，完成后原current script到B4F27,18surf，API save/START/B恢复。36121 exit0：另一私有副本party=[]仅防偶遇，debug准备Icefall1F8,4后实际上/下/上踩薄冰，300单帧观察warphole到B1F8,3on-foot全部phase/12pan、菜单输入/API save；不宣称自然剧情到达或真实party链。19最终PNG含menu两contact已查看。receipt assets/recreation-fall-phase-rom/runtime-acceptance.json，docs/regression-fall-task/README.md。原8305phase3–6 fixture仍是受控CPU；phase1/2/7本轮依据decomp，没有自然ROMscheduler/全camera/OAM/VRAM/QuestLog证明，native_scheduler_equivalent=false。

主线同一85383终于exit0：m05->m06->m07，2157.2s/84battles/2whiteouts，通过原Forest/Pewterguide与Brock，正常练级进化L16后打赢，最终CHARMELEON L17 HP15/47；实际FLAG_BADGE01_GET/FLAG_DEFEATED_BROCK/FLAG_GOT_TM39_FROM_BROCK/LEADER_BROCK/TM39全部存在。m07archive30992bytes sha256b1fbcf415b6cb2b34a28abec3e9e3d02a4fcb05f4203ba9e1e5e9ddad74bafdc，m07a自然grind33680bytes sha2561a8674905663479f186a6e6a6c97f8175a41b71f379b7b0b488e70e74aafa460。完整protocol census press4011/step10466/wait116/sequence6015/save3/get_flags3，无注入；初census允许列表漏只读get_flags，补正，不是作弊flag写入。2422 Continue私有副本用当前binary，90frame/START/B、badge/TM39保持、两PNG已查看、原件hash不变。receipt acceptance-m07.json。记录playthrough使用原launch的旧binary，不能称该story覆盖新fall实现；本批Linux单独验证fall。

全部四保护ROM/state/M36/readonly hash保持，gitdiffcheck/pycompile通过，无提交/部署。m07证据封存后已从原m07存档启动83360推进m08_route3/m09_cerulean，route3-mtmoon-launch.json记录final源码/driver/binary/startsave hash；新stage仍live，下一turn持续poll83360，别重启或宣称m08/m09已通过。完整主支线活动、Seafoam真实Strength谜题、原save菜单/自然QuestLog、共享Sprite/OAM/scheduler与全平台仍待，完整复刻目标active。


### 2026-10-11 落洞入口/天气/结束原CPU补证、重复冲浪修复与定身法驱动修复

上一轮fall到达接入/warphole修复/自然m07验收为progress；本轮新增原回调CPU证据、实际warm-surf修正和Disable驱动修复，为progress。首次poll83360stilllive，不因时间重启。原FallWarpEffect_1 0x080844bc/_2 0x08084564受控CPU9264行：入口8192（4dir×4mode×table0/63×全部256 OAMbyte）+48single/held override guards；天气1024（256pal state×4phase int16 index含synthetic边界）。逐taskwords/rawflags/mode/table/OAM不相关bits/held action/Sprite.data2/preventStep/camera state独立Python审计，初采40857 exit0，私有ROM复采5533 exit0，fixturehash eea969a4de619b4f69950f7c5b1916ae4fa174af8d6c85d2f533013158e6da87。实际天气其他状态全部+phase但returnFALSE，不能同帧落下；mode capture不是table，已有held override保留，不采QL playback。

原_7 0x08084708另32受控分支：原Pallet grid native land7,7行为0/water14,24行为21，只改SaveBlock1 group/map为Pallet/B3F/B4F/B2F与coords、foot/surf flag、var0/9。原cameraReset1/panX0/Y32/callback0x0805ae75、控制锁/preventStep清0、task15删除、var/surf/help条件逐审计。cold blob按input Sprite.inUse bitmap选择最高free slot60；warm synthetic effect-id0x55不变，不能当真实blob自然scheduler。最终加bitmap支持独立slot计算，前finish-before-bitmap保留历史。finish fixturehash45108040bf5b2a32b38158d0f9c710b82c7dea3cf6a8fbb2954fa93f036af3b1；两个fixture完整私有复采51301 exit0逐bytes一致。日志保留受控CPU下DMA诊断，不证明硬件视频/VRAM一致。结合旧8305phase3–6只是全七callback局部状态，native_scheduler_equivalent仍false。

CPU finish/source QL_GfxTransition_StartSurf揭示force_surf_avatar每次请求重建blob/重启动画，原已surf则保留。新增surfing guard；真实special测试旧body82751 fail counter37->3。先误期待四帧stub后仍37，65395 full2420pass1fail11ignore335.51s实际41；按原harness四frames修正，并额外立即helper检查37/animation保持，然后真实special确认41。最终71324 exit0：2421pass0fail11ignore340.59s；Web11242 exit0 16.10s，data源未变沿用495不宣称新跑。Linux27626 exit0：private m05副本实际B2F洞口到B3/B4原current700单帧、12pan/全部phase/输入/API save正确，10PNG final contact已查看。原protected ROM/state/M36/readonly四hash不改。

同一自然83360确认实际停滞：Route3(39,12) LASS ROBIN JIGGLYPUFF用Disable封SCRATCH，phase moves/cursor0/HP与foeHP稳定，driver反复A且无turn消费，不是观察timeout。route3-disable-stall.json记录recent重复拒绝/native state，第二只读debug连接2s未获响应（串行服务）；原play档只m07，暂无新checkpoint，不能保存本次mid-battle进度。初receipt只看最后state恰在msg清空间隙assert失败，改扫recent>=2拒绝确认。保留旧完整protocol后SIGINT knowndriverPID327726，83360exit130、Gamefinally关闭app，然后才从原m07启动42795新目录。没有因时长重启或删除旧输出。

frlg.py：moves页面检测原disabled拒绝先A关闭，标记该slot，选有PP且可伤害的其他slot；若无可伤害slot但有合法status可用，正常status turn让Disable计时推进。steer也读native move_count/当前PP，slot列表按active battler signature更新；native"disabled no more"文本清标记（此小补丁在42795启动后，live保留launch版本，不因此重启）。battle_move_to也确认disabled拒绝页，避免方向被吞。Prepared actualRoute3 Robin验证78921 exit0观察SCRATCH拒绝->slot2 EMBER获胜，但截图仍battle回场fade暗，补90frames+START/B后22170final exit0；private m07仅HP=max/debug起点，未注入敌move/timer/trainerflag。final原生拒绝状态9samples、move slots0/2、LASS_ROBIN defeated、2PNG清楚已查看；不叫完整自然主线通过，也没声称测试到了Disable过期页。

receipt assets/recreation-fall-entry-rom/acceptance.json、docs/regression-fall-entry-rom/README.md。C编译/Python独立审计复采/pycompile/gitdiffcheck通过，无提交/部署。42795新自然路段仍live：当前已L18至Route3，自然补抓/训练家/月见山待完成；launch记录final Game/binary、原m07 hash及driver launch源（只新增expiry块后重建hash，明确说明）。下一turnpoll同42795，不重启或声称m08/m09已过。完整主支线活动、Seafoam自然Strength、原save菜单/QL、共享Sprite/OAM/VRAM/camera和自然scheduler、全平台仍待，目标active。


### 2026-10-11 原保存任务时序修正与月见山连续验收

上一轮状态汇报poll42795确认stilllive并发现m08新checkpoint，分类verified wait。本轮按当前source与原decomp start_menu.c重新检查：旧save_write立即写盘、Saving固定60帧、结果音效早于打印、成功自动关闭未等SE、失败脱离stats且普通A可直接关闭。改为Saving printer完成后DoSave（增加GAME_STAT_SAVED_GAME），下一callback打印结果，结果printer完成才SE_SAVE/SE_BOO；成功等待IsSEPlaying关闭后才消耗60帧，held A提前结束并SE_SELECT；错误不等SE但满60帧后必须held A，不自动关闭/B关闭。任务占有末尾文本，普通dialogue输入不再抢先移除。Field_AskSaveTheGame的VAR_RESULT也从预写TRUE改为任务返回时成功1/失败0，取消仍0。沿用现有Dialogue打印器，非新增原CPU采样；完整glyph timing、不同游戏覆盖/损坏档、原QuestLog SaveQuestLogData及全平台存档一致性仍待。

初target39674 exit101：24pass1fail，旧script-save test仍按200frames预算。更新等待覆盖打印/音效/结果delay并强化返回值前后断言；79209 final exit0：25pass0fail6.71s。新增success-printer/SE gate/held A与error60frames/B无效/失败VAR_RESULT测试，menu路径额外验证未打印完不增保存次数。Web35273 exit0。full34833最后poll确认stilllive，日志/tmp/firered-save-full.log；尚未宣称full通过。最后源码改动仅SaveDialog注释，测试执行逻辑不变。data源未改，495沿用前批非本轮重跑。

Linux16242初exit1：QA把stats list当dict，actual menu已成功，解析错保留linux-initial-stats-parser目录/log。改dict解析后47602 final exit0：独立private cwd和save.json原m07副本，实际START/SAVE NO拒绝不写、YES/overwrite、Saving打印前bytes不变、成功保存统计、恢复START/B及--load独立重启位置保持。5PNG contact已查看，不操作项目固定slot、不宣称原标题Continue选择或Web实机。acceptance assets/recreation-save-menu-timing/acceptance.json（full pending）。

同一自然主线42795本轮正常terminal exit0，m08 MtMoon_1F18,37与m09 CeruleanCity0,20通过，806.1s/27battles/1whiteout；自然PIDGEY L6与CHARMELEON L21，DOME_FOSSIL1。完整protocol census press1327/step4383/sequence2850/wait46/API save2，无状态注入。m08 archive36872bytes、m09 archive33416bytes，完整hash见acceptance-m09.json。43549当前binary私有m09副本--load重启，90frame settle/START/B/两PNG查看通过、原archive hash不变；不是原标题Continue选择。story仍使用原launch binary，不称覆盖本轮保存菜单，保存由独立Linux验证。

已从原m09 archive启动74877自然华蓝对手路段 --until m11_rival；launch记录Game/driver/playthrough/binary/start-save hash，输出assets/recreation-fresh-main-20261011/cerulean-rival.log，最后poll live，未宣称m11通过。下一turn继续同34833完整测试及74877主线，不因时间重启。无提交/部署；完整主支线活动、真实Seafoam Strength、原保存剩余差异/自然QuestLog、完整Sprite/OAM/VRAM/camera/scheduler和全平台仍待，目标active。

本轮随后同一34833完整测试terminal exit0：app2422pass/0fail/11ignore230.99s；acceptance更新final pass并封存full-tests.log，不再pending。原ROM/state/M36/readonly四保护hash逐项复核保持。主线74877仍待继续验收。


### 2026-10-11 新游戏覆盖身份与实际保存失败验收

上一轮保存任务时序/m09自然验收为progress。本轮poll74877 confirmed live，不重启；重新检查原start_menu.c、新游戏初始化与QuestLog保存逻辑，发现普通覆盖提示缺少gDifferentSaveFile身份，以及QuestLog序列化仅排序clone、RAM场景游标不更新。新增transient different_save_file：constructor/Continue false，实际intro结束NewGameInitData true，DoSave尝试结束后即使失败也false；拒绝不改，不用trainer ID推断、不写入存档。两个menu/field caller共用原overwrite predicate：有效/不可读slot或!different才问；new+empty/invalid直接Saving，new+valid完整四页原WARNING并默认NO，同游戏默认YES。可读JSON按Continue同一SaveState parser区分有效/损坏；存储不可读不当作空槽。

SaveQuestLogData准备点在SAVING打印前排序真实bank并更新next cursor；原serialize仍只排序副本。当前field runtime没有live recording owner，因此没有伪造CutRecording/SceneEnd，完整QL producer、recap/Restore等仍未实现。runtime scene save/restore test补强wrapped next3->real sorted next0且native scenes3/4/5/6完整保留。source依据原decomp，非本轮原CPU trace。覆盖专项8组合（new/same×slot有效与否×menu/field）验证default cursor/完整warning pages/refusal identity，actual intro/load生命周期assert加强。

93207 target exit0：26pass0fail7.88s；85005 full exit0：2423pass0fail11ignore214.13s；38069 Web exit0。data源未变，495沿用前批，不宣称新跑。Linux13631初exit1：错误加载旧冒险后再跑要求fresh naming的intro，named0；保留linux-initial-loaded-intro。改为旧m07只占菜单槽、进程无--load的新游戏；81073第二次exit1：QA用全部dtext而非当前dpage，误把错误第一页当已到最后页；保留linux-initial-error-page-audit，非runtime问题。修QA按当前页码，本轮36117 final exit0。

最终Linux独立cwd/private save slot，实际debug-newgame开场/两次命名、START/SAVE四页warning defaultNO/拒绝bytes不变，再确认YES且save.json.tmp用目录故意使原atomic write失败，旧存档bytes保持；错误最后页等1000frames不自动关、B无效、A正常关；失败后重试普通overwrite defaultYES并保存成功。另一空白进程newgame+坏JSON slot直接Saving并写有效卧室档；--load重启该档后移除slot，同冒险仍普通overwrite defaultYES，NO取消。五最终PNG contact已查看；两初失败不计通过，不宣称原标题NEW GAME/Continue选择、Web localStorage实机、全部存储错误或原flash bytes一致。源码与证据hash见assets/recreation-save-overwrite/acceptance.json、docs/regression-save-overwrite/README.md。ROM/state/M36/readonly四保护hash重新核对保持。gitdiffcheck/Python compile通过，无提交/部署。

自然主线74877仍live，当前Route4实际练级，CHARMELEON L23、EMBER用尽后实际改METAL_CLAW，野生战继续消费回合；m11_rival尚未通过。保留cerulean-rival-launch.json原source/binary，不能宣称该story覆盖本轮新保存逻辑，保存由单独Linux验收。下一turn继续同74877检查自然对手节点，并推进完整QL录制/播放、全主支线活动/Seafoam真实Strength、Sprite/OAM/VRAM/camera/native scheduler与所有平台。完整复刻目标继续active。


### 2026-10-11 Quest Log实际物理对象快照基础与自然L26节点

上一轮新游戏覆盖身份/失败验收为progress。本轮首poll74877 live，同一华蓝路段不重启。检查Quest Log scene owner与field组件，发现active NPC列表不足以构造原QL_RecordObjects所读全部16物理槽，特别是退场槽身份及Native selected flags。新增quest_log_object_component按槽读live player/NPC/camera身份与方向/高程，coords来自native signed16 object_coordinates而非sprite pixels；ground stop/cover/jump/cache、anim enable/disable、offscreen/invisible、pause backup、jump-disabled、copyable来自已有物理bank。对象释放前缓存identity及其余persistent selected fields，移除只清Active，复用重建；camera采用原SpawnCameraObject gfx18/movement8/local127，camera helper跟随该sprite不会把ObjectEvent.trackedByCamera从player转移过去。

新增optional SaveState.quest_log_object_components（16个Option<ObjectState>）保留selected records，非完整16×0x24 raw native ObjectEvents/padding。未知legacy/unsupported active metadata为None，load后未支持的retired identity不补零；snapshot仅全16可用才成功，capture_live_scene先检查再改VAR_QLBAK。ordinary ResetObjectEvents恢复known empty pool。新增read-only get_quest_log_objects，complete只表示selected entries可用，不是原scheduler/游戏完成。当前还没有启动事件录制或scene/action owner，完整native producer timing、CutRecording、recap与final Restore仍待；没有把snapshot基础宣称自然QL通过。

新增runtime测试验证fractional sprite与native currentCoords区别、退场仅Active改变、Copyable/ground/cache/pause标志、API save parse/Continue、复用清新record、legacy未知阻止捕获且不改backup vars、mapreset重建、实际camera生成/退场。初70456 exit101仅新test误调用不存在load_map，改enter_map；51195 corrected target exit0：10pass0fail3.35s（camera最后断言随后补，全量覆盖）；旧70832 9pass只原tests不替代final。84337 final full exit0：2424pass0fail11ignore216.11s；1014 data exit0：495pass0fail4.88s；50425 Web exit0 30.59s。

Linux51435 exit0：m09原件private副本legacy load→unknown selected slot，debug准备PalletTown8,9 ordinary mapreset→16 known selected entries；实际nav12,1/camera culling retirement，再API save/private --load重启，退场slot identities/coords/copyable保持，START/B正常；4PNG contact已查看。prepared setup不是fresh自然到Pallet/完整原ROM回顾；mapping来自当前runtime与原decomp，没有本轮新CPU比对或全ObjectEvent原byte证明。assets/recreation-quest-log-live-objects/acceptance.json、docs/regression-quest-log-live-objects/README.md记录source/reference/evidence hash和scope。ROM/state/M36/readonly四保护hash复核保持，gitdiffcheck/Python compile通过，无提交/部署。

同一自然74877完成m11a_grind：CHARMELEON L26，76battles后原checkpoint37142bytes SHA25687144dd1939d前缀（完整值在acceptance-m11a.json）。prefix至首次API Save command census无注入，主segment仍live，不把m11a当m11_rival通过。66914 current binary私有m11a --load/90settle/START/B，两PNG已查看、原archive保持；不宣称原标题Continue选择或story覆盖新QL快照（story仍旧launch binary）。下一turn继续同74877推进第二成员/实际华蓝rival，并在16-slot基础上接入真实QL事件admission/action callback/Save Cut；全主支线活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler与全平台仍待。完整复刻目标active。


### 2026-10-11 Quest Log首次进城、真实步行与保存结束记录

前轮状态答复本身为no-progress；本轮重新核对当前worktree及74877 live，完成实际修改和验证。接入live RecordingScene/EventPolicy owner：setworldmapflag按原17首次到城镇标记置pending，field sprite pass后写Arrived事件42；map section采用原region_map_sections.json完整197项排序和exact map元数据，Viridian=89，非Dex area/display prefix。普通foot walk/run在实际tile-step入口写native movement；不从通用动画速度推测动作。callback、map cut policy、脚本CutRecording、save_write先cut再sort真实bank、newgame/load清owner已接入。readonly对象诊断扩展owner及raw scenes。完整native callback2/task对应仍待。

最新初测试失败并非漏写walk：旧坐标Viridian7,9向下不通行，人物留原地。保留initial-blocked-tile-test.log，改北侧road21,1并明确assert人物实际移动；target1pass0fail0.30s。全量78502 terminal exit0：2425pass0fail11ignore223.76s；新增exact native map/未知map不猜/17flag范围数据测试，78148 final data496pass0fail3.82s；87349 Web wasm编译exit0。数据最后追加仅cfg(test)测试，不改变已验runtime。Linux54567 terminal exit0：m01 private copy、isolated cwd准备Route1，后实际按键跨connection进Viridian，event42/89及foot up0x11；START/SAVE真实菜单确认后Wait1/End，独立--load保留scene history且owner0、START/B可用。四PNGcontact已查看。准备位置使用debug warp，非自然全程、原标题Continue选择、Web localStorage或新ROM CPU证明。

证据assets/recreation-quest-log-arrival/acceptance.json及docs/regression-quest-log-arrival/README.md。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。仍待NPC steps、fieldinput triggers、face/bump/jump/bike/surf/current/graphics动作，所有叙事/deferred events、完整scheduler、recap及Restore。不能把arrival局部验收算完整QL通过。

自然74877仍live，日志与protocol确认小拉达自然L14（已学HYPER_FANG）和CHARMELEON L26，m11a存档保持，m11_rival尚未验收。旧story launch binary不覆盖这批runtime，保留独立证据界限。继续全主支线/活动剧情、Seafoam真实Strength路线、全部Sprite/OAM/VRAM/camera/native scheduler、Web/Linux及其他dotzuki平台验收；完成复刻目标active。


### 2026-10-11 Quest Log普通NPC动作入口与完整场地锁

上一轮arrival/save-cut批次为progress，本轮重新poll74877 live。原ObjectEventSetSingleMovement在QL记录状态调用QuestLogRecordNPCStep；held剧情动作不是同一入口。runtime接入普通NPC AI实际issue：wander/lookaround/face-and/rotate的face/dock、normal/slower walk、back-and-forth/route碰撞normal walk-in-place。使用本对象local ID/mapNum/mapGroup及native action code，不从sprite插值或anim推断、不在完成时重录；NPC重复face保留。fieldlock采用已有field_controls_locked，包含script、boulder、VS Seeker和resetpending；recording callback delay gate也补同锁。

两新增测试显式准备scene后驱动真实AI：同目标collision reservation产生第一对象walk-right0x13与第二对象in-place-left0x27，native identity正确，4插值ticks不重录；script_lock=false但VS Seeker resetpending仍阻止记录。另一test重复rotate face不去重，slower walk写0x08+direction。初95422编译exit101仅测试freeze tuple及Self作用域错误，保留log后修正；12903 corrected target2pass0fail0.59s；65176 final QL target13pass0fail1.49s。

94771旧full在field-lock补强前启动，已因source版本更新对确认PID454830发SIGINT，terminal101（signal2），不作为最终验证，不是超时重启。34501 final full terminal exit0：2427pass0fail11ignore232.29s；68078 data496pass0fail4.90s；9479 final Web wasm compile exit0 45.70s。93100 final Linux exit0：m01 private copy/isolated cwd，debug准备Viridian18,23，原NPC7无NPC/party/flag/RNG注入，玩家不移动、idle500frames产生face与walk/native local7 map1/group3；START/SAVE真实菜单结束记录，独立--load完整history保持、START/B响应。四PNG contact已查看。初script-lock-only Linux结果保留单独目录，不替代final。

assets/recreation-quest-log-npc/acceptance.json、docs/regression-quest-log-npc/README.md记证据/source/reference hash。四保护输入hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU trace、原标题Continue选择、Web actual runtime或完整原scheduler对应证明。NPC初次静止生成及所有movement type仍待；fieldinput/player/graphics、全叙事/deferred events、recap与final Restore仍待，不能宣称完整QL完成。

同一自然74877仍live，protocol确认RATTATA自然L17/HYPER_FANG、CHARMELEON L26，正在Route4真实战斗练级，m11_rival尚未验收。主线仍原launch binary，不拿本轮prepared QA替代自然story。继续全主支线/活动剧情、Seafoam真实Strength路线、全部Sprite/OAM/VRAM/camera/native scheduler及Web/Linux/其他dotzuki平台验收；完成复刻目标active。


### 2026-10-11 Quest Log玩家实际turn/face/bump/jump及骑车冲浪编号

上轮NPC批次为progress；本轮确认同74877 live，对照原PlayerSetAnimId/QuestLogRecordPlayerStep及BikeTransition入口。新增record_quest_log_player_action复用完整field-controls lock；普通idle face按原0..3去重，短转向fast in-place0x29..2c、foot bump slow0x21..24、bike bump normal0x25..28、ledge jump2 0x14..17在实际issue处记录，不放通用动画helper或script held入口。ordinary tile starts补supported flat bike/current0x31、downhill/faster0x35、uphill/normal0x10、surf/fast0x1d，对foot run/walk保留原code。当前forced/spin/shore及全部特殊stair动作仍待，未宣称全player coverage。

新增tests：one-frame turn不走tile、idle face只一条；raw InputState连续hold40foot/24bike各两次32/16-frame bump且不每帧重录；Route1实际ledgejump只一条、airbornepad无伪turn/walk；实际flat bike/downhill/surf第一tile开始用各nativecode。初68274 target exit101 12pass1fail：旧arrival test比较全scene bytes，stmt stub推进frames允许正常idle face flush，不是重复arrival；改比较decoded event42集合而保留普通actions，42701 target16pass0fail0.92s。最后补ledge test后48726 final full exit0：2431pass0fail11ignore215.49s；3147 Web compile exit0 15.10s。data runtime未改，496沿用NPC前批，非新跑。

Linux83450 initial exit1：给press_sequence40个Down却仅step40，TCP每press插release只消费20个，START排在剩余方向后，初误归因于未结束bump。保留linux-initial-input-queue-pending；93125中间extra-settle版本exit0保留，不能替代最终精确输入。读debug_frame_input原实现纠正：20个Down按键×press/release=40frames，83733 final exit0。m01 private copy/isolated cwd，debug准备Viridian7,9；真实short Right/Down turn写fastturn和idleface，不走tile；20方向taps/40frames写两slowDown bumps且无walk，玩家pos不变，queue空后START/SAVE真菜单，独立--load history完整且START/B响应。raw unit tests证明连续held；Linux证明重复taps，不混淆。最终四PNGcontact已查看。

assets/recreation-quest-log-player/acceptance.json、docs/regression-quest-log-player/README.md保留source/reference/evidence hash。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU、原标题Continue选择、Web actual runtime或完整scheduler证明。新研究field_control_avatar源确认gFieldInputRecord按实际成功trigger只置对应cause位，不能从全部pad或modal前后猜；下一批接该真实owner。graphics、remaining forced/ride/spin/shore/stair、NPC初始/full types、全叙事/deferred events、recap及final Restore继续待。

自然74877仍live，近期protocol确认RATTATA自然L19/HYPER_FANG、CHARMELEON L26，Route4真实战斗继续，m11_rival尚未验收；story原launch binary与本轮prepared新runtime证据分开。继续全主支线/活动剧情、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki交付平台；完整复刻目标active。


### 2026-10-11 Quest Log真实field trigger与自然华蓝劲敌完成

上轮玩家动作批次为progress。本轮对照ProcessPlayerFieldInput/gFieldInputRecord/QL_RecordFieldInput，新增成功trigger owner helper，非每帧pad或modal变化猜测：START实际opening、nonnull NPC script selection、generic BG script/PC/recognized flavor A、resolved Door direction2。原mask00FF00F3清START/SELECT位但仍有inputcommand；A仅cause bit0，Door bit5，native dpad1..4。NPC记录在port立即执行script前，CutRecording保留起始input。原ShowStartMenu/DoDoorWarp在QL_RecordFieldInput前Lock，caller显式传locks_field保nextDelay1；NPC script setup尚未native执行lock，保持其原顺序，不从opened UI猜。

新增3test：empty A不record；START只有maskedInput1条及delay1，菜单Down/B不追加field；NPC A+Up仅[1,0,2,0]；Pallet真实Door[20hex,0,2,0]及delay1。56424 initial编译exit101仅错误enum import，修crate module及door standing6,8；89182第二target exit101 2pass1fail，test在press后begin_frame清掉A edge，改先begin再press；42568 final3pass0fail0.53s。61189 full exit0：2434pass0fail11ignore235.56s；20867 Web exit0 3.71s。data未变，496沿用前批非新跑。

57016 Linux exit0两独立cwd/private m01副本：Viridian20,13实际START/B、转向/A与现有woman交谈、paged dialog、START/SAVE真菜单；第二先准备同记录scene再Pallet6,8实际turn/方向入家门，START/SAVE；各独立--load exact scene history保持且START/B可用。解析到End停止，不把unused zero script capacity当input；核对maskedSTART、A和Door方向payload。7PNGcontact已查看。source/protected/evidence hash在assets/recreation-quest-log-input/acceptance.json，docs/regression-quest-log-input/README.md说明scope。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU、原标题Continue选择、Web localStorage或完整native phase/priority证明。OnFrame/sight、step/wild、walking sign distinctions、arrow/stairs/其他warp、registered item、hidden/water/special BG handlers仍待；graphics/其他actions、全narrative/deferred event、recap/Restore/fullscheduler仍待。

同一自然74877已terminal exit0，不再poll为live：m09->m11共4109.7s、206battles、0whiteouts；RATTATA自然83battles练至RATICATE L22，m11b_trainee38571bytes SHA256c963dc043a75前缀；劲敌首attempt胜、money168->456，m11_rival36440bytes SHA256b763495015b8前缀。核对RIVAL_CERULEAN_SQUIRTLE defeated、VAR_MAP_SCENE_CERULEAN_CITY_RIVAL=1及FLAG_HIDE_CERULEAN_RIVAL。完整protocol census press6164/step22324/wait344/sequence15133/save3，无直接状态注入。31054 current runtime private --load/90settle/START/B通过，两PNG已查看；不是原标题Continue或原ROM全程对照，也不把旧story launch binary当本轮QL input自然证明。完整checkpoint/protocol/source launch hashes见assets/recreation-fresh-main-20261011/acceptance-m11.json。

确认旧74877 terminal后启动自然新66738：从保护m11_rival继续m10_cascade小霞道馆及m12_bill_ticket，独立cascade-bill output，current source/driver/binary/start档hash见cascade-bill-launch.json；新节点尚未接受。本轮保存原m11a/m11b/m11档，不用prepared QA替代story。全主支线/活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及全dotzuki平台仍待；完整复刻目标active。


### 2026-10-11 Quest Log原版护士治疗事件

前轮状态答复为verified wait：确认66738自然主线及11915完整测试live，本轮继续同handle，没有因等待重启。接入此前noop的SetUsedPkmnCenterQuestLogEvent special，原护士YES链在HealPlayerParty之后写无payload事件11；不挂通用治疗，母亲/whiteout不误记。保持原admission：Center事件不能启动新scene；同id/同action index重复通知抑制，后续实际再次拜访推进index应追加。初68529/25099两次test失败分别是错误期待启动scene/抑制后次拜访，改测试符合原源码，不修改writer/admission策略，日志保留。

新增2项测试真实护士脚本：两次恢复HP/PP、GAME_STAT_USED_POKECENTER递增，事件index3/5；同index重复通知bank不变；NO、普通HealPlayerParty和无active scene special不创建Center记录，保存/load保持。64086 target exit0：2pass0fail0.62s；11915 full terminal exit0：2436pass0fail11ignore213.01s；95942 Web terminal exit0编译2.32s。data未修改，496沿用前批非本轮重跑。

45566 Linux terminal exit0：自然m11_rival原件各private副本，active分支准备VermilionCity15,7首到scene后真实步行进中心，idle分支直接准备中心；实际护士问答NO保持伤员且不写事件，YES恢复全部HP，active写一次11/index25、idle不启动记录。两分支START/SAVE真菜单、独立--load exact场景bank与START/B通过，8PNG已查看。assets/recreation-quest-log-center/acceptance.json和docs/regression-quest-log-center/README.md保留source/reference/protocol/evidence hashes与scope。ROM/state/M36/原只读及入口m11存档hash均保持。prepared不是自然到Vermilion、原标题Continue或新ROM CPU；Web仅编译；完整回放/final Restore/native scheduler不宣称完成。无提交/部署。

自然66738仍同process live，m10a_kit及m10b_caught已写，真实捕获ODDISH L12，目前Route24自然练级；m10_cascade/Misty和m12_bill_ticket尚未验收。保持原cascade-bill launch binary/source与本轮Linux新binary证据分开。继续全主支线活动、Seafoam真实Strength路线、剩余field input/actions与叙事/deferred events、完整Quest Log回放、Sprite/OAM/VRAM/camera/native scheduler以及所有dotzuki平台。完整复刻目标active。


### 2026-10-11 Quest Log实际离开地点事件35

前轮Center批次为progress。本轮同66738自然主线确认live后，接入原LoadMapInStepsLocal phase4的CheckDepartingIndoorsMap/TryRecordDepartedLocation：51对原inside/outside表由新extract_quest_log_departures.py从只读decomp/constants/map metadata生成，id连续0..50，首匹配与中间楼层保留pending；VAR_QL_ENTRANCE/FLAG_SYS_QL_DEPARTED源规则，森林/联盟双方向，RockTunnel/Seafoam按native player currentCoords（包含+7 border）判断。基地→GameCorner保留基地pending、事件后转Cornerpending，Corner保持played_slots门控；event request真实locationId，拒绝也按源清pending。RecordingScene成功Safari事件立即finish；禁用地图cut移至内部实际warp owner，修此前仅public enter_map生效遗漏。没有用通用室内外猜测或放宽gate。

20328初target exit101只有新test错误idle/save_write API，保留initial-test-helper-errors.log；改现有idle_frames及保存切断+JSON roundtrip。50987 corrected3pass0fail0.44s；80080 data target2pass0fail。36718 final app terminal exit0：2439pass0fail11ignore247.39s；22623 data terminal exit0：498pass0fail5.50s；3008 Web terminal exit0编译22.80s。重新extract比对51pair完全相等。

Linux25391/89460两个初run terminal exit1，均Home/Forest完成但Corner出口driver选普通地板10,13；第一次仅到该格，第二次多按Down碰墙，保留initial-runtime/second-runtime及driver/protocol。door-diagnostic get_map确认实际South arrow9,13，final5175 terminal exit0三个独立private m11副本：实际Home step退出、Forest北口、Hideout staircase回Corner再从9,13实际出门。记录startType2/原location0、6、35，Corner没游玩不追加事件；START/SAVE真菜单、各独立--load exact scenes与START/B通过；10最终PNGcontact已查看。测试直接played_slots只证明policy，不宣称实际slot producer接通。

assets/recreation-quest-log-departure/acceptance.json、docs/regression-quest-log-departure/README.md保留完整source/reference/evidence/hash和scope。保护ROM/state/M36/原只读四hash与自然m11入口保持，Pythoncompile/gitdiffcheck通过，无提交/部署。没有新ROM CPU、原标题Continue、Web actual/localStorage或完整callback2/task scheduler证明。新发现source参考GameCorner warp x10/11/12而runtime9/10/11（arrow9），本轮不修改地图metadata；当前prepared QA不能证明其原ROM地图坐标一致，需后续专项核对。完整QL events/recap/final Restore/native scheduler仍待。

自然66738同process仍live，仅m10a_kit/m10b_caught存在：Route24 battle，ODDISH仍L12、CHARMELEON现L28。不能把强成员升级当目标草系练级成功，下一轮核对实际训练/参与经验流程；Misty/m10_cascade及Bill/m12_bill_ticket均尚未验收。保留原launch binary与本轮新Linux版本范围，继续全主支线活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki平台。完整复刻目标active。


### 2026-10-11 当前出战招式/PP驱动修正与自然走路草L13

前轮离开记录批次为progress。本轮先确认自然66738 live，完整协议证明ODDISH真实出场/获得过经验，fainted后无经验；不修改游戏经验规则。进一步实际观察换入CHARMELEON后SCARY_FACE/GROWL与多次no-PP拒绝：frlg.steer_to_landing_move误读冻结的场外party[0]，不是当前battle moves。新增只读battle.player_species/moves/pp取自Battle.player；驱动用实时招式/PP，支持变更招式集，旧binary按battle-party实际身份唯一匹配，拒绝猜测重复身份。4项Python回归通过。grind_lead新增可选finisher_species，仅m10两段使用：ODDISH先出场，真POKEMON菜单换CHARMELEON，原存活参与者分享XP，无HP/PP/EXP/等级/结果注入。

Linux37397初probe exit1仅API save并不支持传path（实际写private.json）；99446第二probe exit1是private ROOT覆写后未缓存pokedex书，修保存读取与先prime原书，失败记录均保留。84430及final56104 exit0：m10b原件private副本，实际field菜单换ODDISH领队，步行遭遇WEEDLE L7，actual partner switch并EMBER获胜，ODDISH973->999和CHARMELEON17056->17082，各+26EXP且存活，攻击PP实际减少。私有API observation档--load90frames/START/B通过，全新final after档SHA与已验证reload输入完全相等；5PNG已查看，won在fade中，清晰after_reload单独标注，不能冒充即时战斗回场。45426 Web terminal exit0编译2.43s，debug build通过7.19s；本轮Rust只有readonly debugJSON，未重跑full2439，前批数字不是本轮full结果。Pythoncompile/gitdiffcheck、ROM/state/M36/原只读四保护hash与原m10b保持。assets/recreation-cascade-switch-training/acceptance.json及docs/regression-cascade-switch-training/README.md记录完整scope、census/source/evidence；没有新ROMCPU、原标题Continue、菜单SAVE、Web实机或完整scheduler证明，无提交/部署。

已验证原PID497976仍是66738对应main driver，并保存实际no-PP/stale moves观察后SIGINT，随后工具确认terminal exit254；不是因等待过久重启，旧全部protocol保留。新cascade-bill-switch初shell日志放输出目录导致CLI在game启动前exit1；移外后17459真实续跑两场，随后野ABRA在switch当回合合法Teleport，helper误要求已结束battle还存在menu而terminal exit1，保留protocol/log及精确source快照。修仅driver：逃跑无XP，计入真实battle后继续；player_species核对实际出战，替代仅maxHP猜测。确认17459 terminal后启动18175 cascade-bill-switch-v2，同m10b自然archive继续，launch/source snapshots经SHA精确匹配当前driver。

18175自然完成m10c_grind：14实际wild encounters（包括真实Teleport逃跑），ODDISH L13/HP36/EXP1281、CHARMELEON L28/HP46/EXP17364，两者相比m10b均累计+308EXP。m10c52284bytes SHA256bd51250ac66b前缀（完整见acceptance-m10c.json），manifest row bytes/SHA核对；prefix至首真实API save command census press_sequence1081/step_frames1342/press250/wait_until14/save1，无直接状态注入。24943私有current binary --load90frames、START/B、私有API Save后整个party与checkpoint完全相等，原档hash保持，2PNG已查看。m10c是自然培养阶段节点，不是Misty/Bill或标题Continue/menuSAVE证明。18175仍live继续m10d L16和m10_cascade/m12_bill_ticket，继续同handle观察。

完整目标继续active：全部主支线活动、Seafoam真实Strength、原ROM GameCorner出口坐标专项、剩余field输入/actions/叙事deferred事件、QL回放及final Restore、完整Sprite/OAM/VRAM/camera/native scheduler、所有dotzuki平台仍待；不将局部修正与单测当完整复刻。

### 2026-10-11 ROM游戏厅地图核对、原版默认到达任务与自然L16节点

前轮状态答复为verified wait：18175工具确认live。本轮继续同handle，使用firered-map-review技能核对CeladonCity_GameCorner。extract_rom.py在用户BPRE rev0 ROM中唯一匹配540-byte block数据，经MapLayout/Header/Events和实际group table读出warp：南口9/10/11,13，基地15,2。runtime一致；只读decomp参考10/11/12不适用于该ROM，未改地图metadata。native_probe.lua在独立ROM副本中复制Pallet RAM事件头/warp，仅准备入口目标；之后原游戏厅出口和玉虹市原门实际按键出入。SaveBlock1每次warp重定位，前两次stale指针断言保留initial-native/second-native，最终exit0。原版游戏厅到达9,13，玉虹市出门34,22并可返回；初Linux停34,21，保留initial-linux，为真实生产缺口。

新增Door/Fade默认到达任务，按目标行为选择：建筑门隐藏/冻结，25callback后开门，完成后共享held normal down，走路阶段第14callback关门，等待standing/door/fade/weather/wipe再清held、解冻/解锁；洞口沿朝向走，普通箭头不自动走。到达淡入使用现有PaletteFade bank调度与active finishing tail，软件窗口模拟向外barn-door wipe；opened sceneDoor结束后保持最后图。fall/stairs/escalator专用callback保留。修locked scripted held movement经过箭头时错误启动普通field warp：一岛送别原脚本步行本应留在中心，到SetSail才切scene；此前误warp到OneIsland与ferry overlay抢owner。增加held-locked regression，原一岛送别test恢复通过。ON_FRAME caller也显式等待warp owner（原helper本就拒绝warp active），不夸大该冗余guard作用。

初full19893 terminal101：2433pass/9fail/11ignore231.65s，保留日志；3个旧门/cave落点及Safari两落点按原exit动作更新，2个debug固定淡入计时按真实owner更新。原golden只缺前批readonly battle moves/pp/player_species；schema核对全部旧state字段完全相等，保留旧fb hashes，不接受regenerated的111个sight fb差异，证据golden-schema-verification/golden-framebuffer-preservation。编译错误debug缺新kind、测试指针/位置/完成后普通field清held、诊断用错pc字段均保留日志。

31318 final full terminal0：2443pass0fail11ignore216.03s；11680 final Web terminal0编译2.89s；data runtime未改，498沿用离开记录批非本轮重跑。27023 final Linux terminal0：m10c私有副本准备9,12，实际出口/玉虹市门返回/室内步行/START-B，落点34,22正确。正常画面及最近邻2倍对照已查看，三组原版/当前场景布局与人物定位一致，NPC非同步动作不作pixel-equality声明。没有完整GPU/register或native priority/weather证明；场地final framebuffer仍统一淡入系数，BG/OBJ独立画色、默认directional stair、所有script/special producers、sliding-door sounds/map previews/QL header仍待。assets/recreation-game-corner-rom/acceptance.json与docs/regression-game-corner-rom/README.md存证。四保护hash及m10c/m10d源保持，gitdiffcheck/Python compile通过，无提交/部署。

18175自然写m10d_ready49336bytes SHA256668e89f5a20783e6af0f52d362ce6d7ce2234fa9e793a9e7b8b59717fa7c5d14：ODDISH L16 HP43 EXP2550，CHARMELEON L28，RATICATE L22，PIDGEY L6，第二段35实际wild encounters；manifest row与第二真实API Save之前census无注入，27085私有current --load90frames/START-B/API save全party精确相等，2PNG已查看；acceptance-m10d.json。Misty首attemptwhiteout，第二attempt协议实际发现ODDISH学SLEEP_POWDER覆盖唯一攻击ABSORB，随后无PP反复选0；确认PID563175对应18175后保存stop证据SIGINT，工具terminal130，非时间到重启。

新增driver真实learn summary处理：按party_cursor选择成员，优先替换known status，保留唯一攻击和HM，通过普通Down/A/B操作；fight与road_battle/battle_loop接入。fight命名招式也改读实际battle moves/PP，缺失时用live landing attack而非冻结fieldlead索引；9Python回归pass（包括原4live-move、4learning及gym换入后ABSORB不存在的实际攻击选择）。当前仅unit证明学习策略，真实学习自然节点仍待。确认18175 terminal后19940从保护m10d继续Misty/Bill，cascade-bill-learning-v3独立输出及launch/source hashes归档，尚无新milestone验收。

完整复刻目标active：全部主支线活动、Seafoam真实Strength、完整QuestLog回放/final Restore、完整Sprite/OAM/VRAM/camera/native scheduler和所有dotzuki平台继续待，不将本批地图/通行/driver验收当完整游戏完成。


### 2026-10-11 原版普通/滑动门音效、自然学习确认与小霞策略续跑

前轮状态核对未改变实现；本轮完成门音效验收及主线驱动修正。用户原ROM唯一32项DoorGraphics表0x35b5d8：19 normal/13 sliding，逐项metatile/sound/size和ROM图像/调色板指针匹配导入表。实际MapHeader/Layout/block链验证玉虹市游戏厅门34,21为0x294/sliding、真新镇玩家家6,7为0x2A3/normal。新增door_sound_effect，三条开门路径（脚本、交互进入、默认到达）按原分类选SE；closedoor按源只动画无开门声，unknown lookup按源else选SLIDING。未按外观猜测。

初生命周期/静态参数编译失败与测试首sliding门定位/4frame stub音效断言错误全部留档。最终新目标2pass；24881工具terminal exit0：全应用2445pass0fail11ignore278.97s；数据498pass0fail3.27s；Web wasm32编译23.96s。Linux26885 exit0两份私有m10d准备位置后真实往返：GameCorner9,12→City34,22→Corner9,13及Home4,7→Pallet6,8→Home4,8，分别两次正确SE start，无另一门声，START/B通过，4最终PNG已查看。不是听音/PCM比较、自然地图入口、原ROMCPU callback或Web实机证明。四保护输入及m10d hash保持，assets/recreation-door-sounds/acceptance.json及docs/regression-door-sounds/README.md存证，无提交/部署。

19940 v3已工具terminal exit143且进程不存在，协议/CLI证明4次真实whiteout，无Misty/Bill节点，不猜测143原因。learning-review已确认真实summary Down0→1/A，ODDISH保留ABSORB并SLEEP替换SWEET，前缀命令无状态注入；该自然学习证据仅v3 source。修driver命名招式缺失/dry时从当前battle物种/招式/PP评分，不再仅选首attack；攻击全dry则可用剩余合法status PP。m10馆内战后ODDISH HP<80%或ABSORB PP<10，真实出门/护士/返回，未改游戏战斗规则。11Python回归pass；首fake状态快照重复菜单导致多次确认断言失败，改确认后实际模式转换。Pythoncompile和gitdiffcheck通过。

确认旧main terminal且无其他main后39485启动cascade-bill-strategy-v4，从保护m10d到m12，独立output、外置log、launch/source/binary SHA归档，已poll同handle live；尚无新节点验收。完整目标active，继续全主支线活动、Seafoam实际Strength、完整QL回放/final Restore、Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki平台，不能以局部测试代替完整复刻。


### 2026-10-11 小霞补给出口参数修正与楼梯原版差异审查

前轮门声/driver批次为progress。本轮39485工具确认terminal exit1：v4两场馆内战后到Gym8,17准备补给，enter_warp新调用错误传8,18为两个参数，TypeError multiple expect_map，whiteouts0、无Misty/Bill节点。保留完整旧protocol/log及failure-review.json；修为原helper tuple (8,18)，新增AST检查每个静态warp调用绑定实际helper签名，12Python回归pass，gitdiffcheck通过。四保护输入及m10d原件hash保持。未改游戏状态/战斗数值，旧失败不作为补给路线成功。

确认v4 terminal后44371启动独立cascade-bill-strategy-v5，m10d→m12，外置日志及source/binary SHA归档，当前同handle live，尚未补给/小霞/比尔验收；继续观察同进程，不能因观察超时重启。Rust runtime未修改，不重跑前批2445/498，仅说明沿用门声运行版；新Python12项为本轮结果。

核对native field_fadetransition.c/overworld.c/region_map.c，明确4项现有stairs缺口，assets/recreation-default-stairs-audit/findings.json保存source hashes：Task_StairWarp目的地应走FieldCB_DefaultWarpExit，而当前直接统一淡入；default selector缺Task_ExitStairs；缺gExitStairsMovementDisabled一次性producer/gate；出发浮点actor.nudge替代原sprite x2/y2固定点并遗漏timer>6 upward delay。后续需固定点偏移、反向fast walk-in-place、16步归零/天气淡入/camera restore，以及Continue/QL/region-map producer，不将本轮源码审查当实现或ROMCPU时序验收。

完整目标active，所有主支线活动、真实Seafoam推石路线、完整QL回放/Restore、Sprite/OAM/VRAM/camera/native scheduler和所有dotzuki平台继续待；无提交/部署。


44371同handle再poll live。v5自然补给新增协议验收：Gym战后ODDISH L17 HP0，实际退出City31,22→Center7,8，护士恢复全队（ODDISH45/45、CHARMELEON71/71）→实际返Gym8,18；全段whiteouts0，前缀仅get_state/get_map/press/press_sequence/step_frames/wait_until，无状态注入。nurse-route-v5-review/acceptance.json含四实际state、prefix/slice/launch SHA及命令census；历史协议证明，无当时截图，不宣称SAVE/Continue或Web验收。当前已进入Misty STARYU L18，满血ODDISH出战，尚无胜利节点，保持44371继续观察。


### 2026-10-11 自然小霞与比尔节点、倒下成员PP持久化实际缺口

前轮补给batch为progress。本轮44371同handle确认terminal exit0：v5首次击败Misty，m10_cascade及m12_bill_ticket两故事节点通过，9实际战斗、whiteouts0、487.6s。m10存档97382bytes SHA902b065fb953f5fa9b4ebe1cc836921bade6915ae03c88ea84b0df5f95eb5713；m12 91679bytes SHA5a59106986be8c9ab99165966fe93ffd56c225d540ae55157f4d26e93c6930e7；manifest bytes/SHA各完全一致。两徽章/TM03、Bill分离/SS_TICKET源标记与背包通过，完整protocol命令无状态注入。m10-review-v5（51674 exit0）旧运行版及m12-review-v5（53200 exit0）新修正版各私有--load90/START-B/API save，全party/bag精确相等，4PNG已查看。不宣称标题Continue/menuSAVE或Web实机。

进一步m10实际PP审查发现ODDISH倒下前ABSORB13，战后原件恢复20；AutoSwitchBackup未同步live copy，丢PP/携带物/状态，普通switch及finish有同步。新增该路径同步，TRANSFORM永久moves保护沿用sync_battle_pp。新增两个持久化回归：PP13/已消费Sitrus保持且finish原party位置正确，变身Ditto只保留永久TRANSFORM9。63026目标4pass0fail0.60s工具terminal0；全应用63530 live，Web3590已terminal0编译2.27s。data未改，498沿用门声批非本轮重跑。

assets/recreation-faint-persistence保留before source、真实natural-before、target/full/Web日志与新80325自然m10重跑；新独立checkpoints/output、source/binary/launch SHA已归档，仅按键，不覆盖legacy v5。m10/m12 acceptance明确preceding PP defect，仅故事流程节点，不是完整原版战斗验收；80325固定PP自然验证尚待。四保护输入及m10d hash保持，gitdiffcheck/脚本compile通过，docs/regression-faint-persistence/README.md记载scope。无提交/部署。

目标active，继续所有主支线活动、Seafoam真实Strength、完整QL回放/Restore、固定点楼梯过场、Sprite/OAM/VRAM/camera/native scheduler与所有dotzuki平台；完整复刻没有完成。


80325工具terminal exit0：修复版独立自然Misty首attempt成功，whiteouts0、257.3s；m10_cascade 97384bytes SHAf9f3421e6dbe769a6d52c35b2fbd7408ad6aae455e6291090c19e5c15cc13c5e，manifest相等，实际最后ODDISH HP0/ABSORB13，战后保存保持13（旧版20缺口已消除）。21167私有--load90/START-B/API save整party/bag完全相等、binary SHA与fixed launch一致，2PNG已查看，natural-acceptance.json记录source/protocol/census/launch/reload/保护hash。仅选定持久化/自然故事节点，不是所有原生时序或完整战斗一致性。

63530工具terminal143、无test summary，系统ps无该cargo/test child，日志保留app-full.log；不猜原因。另启durable supervisor PID696314，app-full-final.log及最终result.json记录实际cargo退出，已ps确认live；全量验收仍pending，不能引用2445为本批结果。Web3590 terminal0已确认。

56502从已readback的m12_bill_ticket续跑到m15_rock_tunnel，新captain-thunder-tunnel-pp-v6独立output/外置log与source/binary/launch SHA归档。该入口来自legacy v5，但Bill前真实护士恢复party，preceding Misty旧PP缺口单独留档；当前新native PP修正版输入续跑。56502同handle live，暂无新m13/m14/m15节点。原ROM/state/M36/只读及m10d五hash保持，无提交/部署，完整目标active。


### 2026-10-11 倒下持久化全量回归最终通过

前轮为progress。本轮继续poll56502确认主线同handle live；未启动替代主线。durable full supervisor696314已写实际结果exit0，app-full-final日志汇总2447pass0fail11ignore216.85s，wall217.02s；与本批battle.rs/source一致，natural-acceptance.json更新final log/result SHA和通过状态。初63530 terminal143缺汇总仍独立保留，非pass。既有4target/Web2.27s及实际PP13→save13→reload13证据一起构成本批范围；data源码未改498仍沿用前批，不宣称重新运行。

同时开始双子岛实际推石路线独立prepared QA83999：只复制旧m27d_warden已实际取得Strength/Surf的档，私有副本移除旧错误calm标记、debug初始Route20位置，随后真实洞口进入和Strength按键推石；不编辑party/stat/bag，不改原档。此准备不是自然主线或完整解谜验收。原完整goal继续active，全部主支线活动及所有dotzuki平台尚待，无提交/部署。


### 2026-10-11：TM28 单一脚本归属、CUT 选择修正与新主线重跑

- 原版华蓝火箭队脚本拥有 TM28 发放与离场；战斗结算的后备发放仅在没有活动脚本时执行，避免发两份。测试等待原脚本完成并检查原版旗标和 NPC 离场。Linux 私有比尔节点实走坐标事件、战斗、发放和离场，API 保存背包 TM28 恰好一份，START/B 控制正常；两张画面已检查。
- 当前完整 app 单测 2447 通过、0 失败、11 忽略（215.51 秒）；Web wasm32 cargo check 通过。证据 `assets/recreation-tm28-owner/acceptance.json`。这不是浏览器运行、标题 Continue 或菜单 SAVE 的证明。五份保护输入哈希未变。
- CUT 诊断画面确实进入含第五行 CUT 的遗忘招式页面。驱动的八次 UP 假设不适用循环光标，并可能遇到详情刷新锁。改用实际 summary_cursor 定位并等待刷新后确认；私有旧 m13 实际从 GROWL 学到 CUT（PP30）并返回场景，未改宝可梦或剧情。该旧源保留已知 TM28x2，仅用于菜单诊断，不作为正确主线。证据 `assets/recreation-cut-learning-fixed/acceptance.json`。
- 旧 v6 自行终止于 CUT 学习失败，未发送停止信号；旧 m13 保留为带错误库存的证据。新 v7 从原 m12 比尔船票节点重跑 m13–m15，在独立 checkpoints-v7 写出，原 checkpoints-fixed 不覆盖。启动源/驱动/二进制哈希归档；目前未宣称新节点通过。
- 双子岛第一层两块石头实际落洞通过，水流旗标仍未提前置位。下层 QA 已终止：B1 第一块落洞后，步行到第二块平台无路径；须修正实际楼层路线后继续，不能注入水流旗标。`assets/recreation-seafoam-strength-route/lower-floors.log` 与 failed 现场保留。

CUT 保存补验：`assets/recreation-cut-learning-persistence/persistence.json` 通过；实际学习后 API 保存，独立 --load 进程再次保存，整个 raw party/bag 严格一致，CUT 保留。START/B 和三张场景画面已检查。仍不宣称标题 Continue、菜单 SAVE 或正确连续主线通过。


### 2026-10-11：园长原版交互与双子岛三层推石

- 园长的对象交互此前无条件抢走原版脚本，按背包是否有金牙立即发 HM04 并仅写 got_hm04。现先 start_object_script，脚本缺失才用后备逻辑；原版对白/性别分支/奖励/FLAG_GOT_HM04/移除金牙由脚本执行。旧 got_hm04 在 load_save 内存迁移到原版旗标，避免再次领取，不改原存档文件。
- 两项针对性测试通过：实际对象交互完成奖励、重访不重复、学习怪力及房内推石；旧完成存档迁移保持整份 party/bag 并只解释 STRENGTH。最初几轮测试错把上一段问答续接当作新金牙交换，现将两条分支分为独立初始场景，失败日志保留。完整 app、Web 检查及 Linux 私有金牙源实际交换/独立读档正在验证，未宣称通过。原 giveitem_msg 仍有接收奖励标准脚本/音效细节待对照，本条不证明其完整保真。
- 双子岛 lower-v2 实际走通 B1/B2 两侧平台：先西侧两层推石，楼梯返回 1F，再东侧两层推石；最后从东侧洞落到 B3(24,9)，FLAG_STOPPED_SEAFOAM_B3F_CURRENT 由原版 OnTransition 置位，B4 仍未解。没有注入水流旗标。
- lower-v2 已终止于穿越驱动只接受西侧落点的 Replan。seafoam_cross 改为接受 B3 实际位置，但必须具有原版已停止水流旗标；lower-v3 在独立目录重跑并验证划水和出口，尚未验收。早期取得 HM04 与 m24 全链整合仍待完成。

园长 Linux 补验通过：私有 m27c_teeth 原源不变，实际对象 A 交互完成原脚本，HM04 一份、金牙移除、FLAG_GOT_HM04，重访不重复；API 保存后独立 --load 与再次保存保留整个 party/bag 和原旗标。两张画面及 START/B 已检查；Web cargo check 3.48 秒通过。完整 app 仍等待 supervisor 773588。证据 `assets/recreation-warden-script-owner/partial-acceptance.json`。奖励消息宏省略原 Std_ReceivedItem 后半段的差异记录于 received-item-gap.json，须继续修复。

新连续主线 v7 已写出 m13_captain_hm01（92210 字节，SHA256 0ec7d62ebc133c518284fcfbd4c011df2a0241d22aa62c80d9d90b5391bab91f），原 HM01 旗标和背包 HM01x1/TM28x1；尚未完成本轮 m14/m15，完整存档私有读回验收也未做。

新 m13 私有读回补验通过：当前园长修复二进制独立 --load，HM01/TM28 各一份，原 HM01 旗标保留，START/B 与两张画面已检查；API 保存整个 raw party/bag 与原节点完全相同。源 SHA256 未变。证据 `assets/recreation-fresh-main-20261011/m13-review-v7/result.json`；截至审核时 v7 记录的变更命令只有真实 press/press_sequence/step_frames/wait_until/save，无剧情、队伍、位置注入。m14/m15 仍运行。

园长批次完整 app 回归最终通过：2448 passed / 0 failed / 11 ignored，215.64 秒，监督进程正常 exit0；`assets/recreation-warden-script-owner/acceptance.json` 已收齐针对性测试、Linux 实际交互/读档和 Web 构建证据。奖励消息宏保真缺口仍未闭合。


### 2026-10-11：原版奖励标准脚本、完整双子岛推石与主线第三徽章

- giveitem_msg/msgreceiveditem 已接回 Std_ReceivedItem：ScriptRun 保存每个脚本上下文的消息指针，编译器拉入标准脚本闭包；MUS/SE 常量能参与变量比较，实际执行音效分支、等待及 MUS_LEVEL_UP 的 50 帧延迟。textcolor 写入原版当前/前一颜色变量，copyvar 恢复也更新实际渲染颜色；交互重置为默认 255。
- 实際画面进一步发现旧 putitemaway 把 TM_CASE 错拼为 STDSTRING_TM_CASE_POCKET，显示 BAG。已将 putitemaway 本身接回 Std_PutItemAway，并拉入原版口袋分支；针对性测试确认 HM04 显示 TM CASE、VAR_RESULT=4、消息两段、50 帧等待、颜色恢复。另一测试确认指定关键道具音效且 msgreceiveditem 不改库存。
- 第一轮全量 2447 通过、3 失败、11 忽略；失败用例只留 20/40/60 次输入预算，未等待恢复后的标准脚本完结。预算扩大但奖励/原旗标/后续说明断言不变，鱼竿、馆主说明及图鉴助手三项针对性测试均通过。失败日志与当时源/资产留在 before-original-put-away。最终全量及新资产 data/Web 检查仍在运行，不能以旧全量当当前通过证明。
- Linux 实际金牙交换显示收到 HM04 和放入 TM CASE 两个 ready 消息，分发原奖励音效，重访不重复；API 保存、独立 --load 完整 party/bag 和原 HM04 旗标保留。当前完整回归待收据，图片待本批最终复查。
- 双子岛 lower-v3 已完整通过：实际双石逐层落洞、B3 原 OnTransition 停水、从东侧落点划水，经实际楼梯出 Route20(72,15)。B4 仍未解，源文件哈希不变，两张 B3/出口画面已检查。证据 lower-v3/acceptance.json；这是私有后期源专项，不是新主线或 Articuno 验收。
- 新驱动把早期金牙/HM04/真实学习怪力接入 m24 出海准备；m27 改读原 HM04 旗标、金牙领取可重访，不提前推园长房的独立糖果石头。seafoam_cross 接入已实走的三层双石路线，禁止直接置停水旗标。早期准备 QA 运行中；驱动新封装完整路线尚待实测。
- 连续 v7 自行 exit1：已 m13/m14，第三徽章首次挑战胜利，9 场战斗、0 次全队倒下、1620.8 秒；m15a_cerulean 已写出。9 号道路停在 (1,8)，原入口砍树 (2,8) 被 route9_cross 漏掉，已补 cut_if_blocking 的实际菜单操作，私有自然 m15a 验证正在运行。检查时 PID 已不存在，没有发送 SIGINT；保留 stop.json 和完整终止报告。旧 m14/m15a 未覆盖。

奖励标准脚本批次最终回归通过：2450 passed / 0 failed / 11 ignored，257.36 秒；data 498 passed（5.41 秒），Web wasm32 check 4.22 秒，生成资产 --check 与 diff --check 通过。收到 HM04/放入 TM CASE 两张最终 ready 画面已复查，实际音效分发及独立读档 party/bag 保持通过；五个保护输入哈希未变。最终证据 `assets/recreation-received-item-flow/acceptance.json`，不宣称原 CPU 调度、可听 PCM 相等或浏览器运行保真。旧园长奖励宏差异记录已关联本批修复。

9 号道路补验通过：私有自然 m15a 起点实际走华蓝出口，现场 NPC 树 (2,8) 阻断第一台阶；真实队伍 CUT 移除后地面连通，并实际跳至 (11,12)。两张入口/台阶画面已检查，源节点哈希未变，没有 gameplay 注入。`assets/recreation-route9-tree/acceptance.json`。新 v8 从 m15a 启动到 m15_rock_tunnel，源/二进制/驱动归档，写独立 checkpoints-v8，仍待完整岩山隧道通过。

新双子岛驱动封装 driver-chain 正在独立私有源重跑完整 1F 至出口，早期金牙/怪力的 early-strength 同时运行；这两条尚未验收，不能把 lower-v3 的手动调用顺序通过扩大为新主线完整通过。


### 2026-10-11：双子岛驱动整合通过、TM/HM库存补验与入口砍树修正

- driver-chain 同 handle 37497 实际 terminal exit0：新 seafoam_cross 驱动完成 1F/B1/B2 两侧双石落洞、B3 原 OnTransition 停水、冲浪和实际楼梯出 Route20(72,15)。B4 停水旗标仍未置位。源 m27d_warden SHA 不变，出口 PNG 已查看；协议仅一次入口前 Route20 准备 warp，随后真实输入，无旗标/剧情/队伍/数值/位置注入。证据 assets/recreation-seafoam-strength-route/driver-chain/acceptance.json。历史准备源专项，不是新游戏连续 m24、B4 或急冻鸟验收。
- frlg.teach_machine 旧说明误称机器永不消耗；运行实现已正确区分 TM 消耗/HM 保留。修说明并在成功后校验准确库存差。私有自然 m13 源实际 HM01 教 CUT 后一份保留、TM28 教 DIG 后零份；API 保存、独立 --load 保存整份 raw party/bag 相同。两张场景 PNG 已查看，源 SHA 不变；assets/recreation-machine-inventory/acceptance.json/input-audit.json。不是标题 Continue、菜单 SAVE 或浏览器证明。
- v8 主线与 early-strength 初版仍 live 时，协议证明分别反复绕 Route10(10,21)/(11,24) 和 FuchsiaCity row12。准备地图审查发现 grid 绕开树的 detour 与实际通行不一致；不得当作已修复导航快照。两处私有准备位置实际 CUT 验证通过：Route10(10,20) 后真实进入 RockTunnel_1F；FuchsiaCity(30,10) 后真实进入 SafariZone_Entrance；两张入口 PNG 已查看。route10_north_to_tunnel/safari_enter 接入实际 CUT，不置旗标或 teleport。grid/实际通行差异仍待根因修正。
- 对旧 v8 PID830537/early-strength PID815430 主动 SIGINT，分别同 handles 22004/82791 证实 exit130；原因与信号记录于 driver-replacement-stop.json，保留完整旧日志。不是观察超时或自行失败。新 v9 从自然 m15a 启动至 m15，独立 checkpoints-v9/source archive/launch/log；early-strength-v2 独立目录及 driver snapshots。两者尚待完整验收，不覆盖旧节点。
- Python 编译、driver 12 项回归与 git diff --check 通过。Rust runtime 未改，不重跑既有2450/498；Web 编译沿用前批结果，不宣称本轮重跑。五份保护输入 SHA 均保持。本轮无提交/部署，完整复刻目标继续。

新 v9 初次 CLI 启动 exit1：launch.json 放在 output 内触发“use an empty output directory”，未开始游戏、未生成节点。已将启动清单移至外部并归档失败日志与原因，确认 terminal 后再次启动相同未修改入口；不能把第一次启动写成 live gameplay。early-strength-v2 同 handle 86418 已确认 live，正在实际浅红市前往入口。


### 2026-10-11：导航原版方向限制补齐与主线进入岩山隧道

- debug_map_snapshot 新增每格 edges 十六进制位掩码（south1/north2/west4/east8），调用运行时 Collide.directionally_blocked，同时检查出发和目标地砖原版行为；frlg.bfs 无论是否启用高度规划，都拒绝对应边。旧快照没有 edges 时仍可读取，不修改游戏移动规则。
- 扩展双子岛岸线原测试：碰撞零的 MB_IMPASSABLE_NORTH 岸仍是普通 grid 字符，但 edges 明确封闭 south crossing，真实 (25,14) 出口不封闭。Rust 针对测试1pass0fail；Python新增四方向绕行、Surf不可越封闭边、形状校验，共15pass。Web wasm32 check exit0，4.76秒。Linux私有实际已停B3源仅初始warp(28,13)，旧plan直进(28,14)，新plan拒绝直边；实际down仍留(28,13)，图片已查看。assets/recreation-navigation-edges/partial-acceptance.json。
- 初始“方向缺失就是两处入口绕路根因”的判断证据不足：准备Route10旧绕路未跨方向封闭边，audit exit1断言与源留档；隔离Fuchsia原绕路实际走通，独立六徽章源从(25,19) nav_to(30,11)亦通过。因此方向补齐是已证实的岸线缺口修复，不扩大为这两条live绕路问题已定位/修复。首双地图probe在Route10进入trainer_intro后warp到Fuchsia仍带battle状态，第二case无效，隔离重测已取代，旧诊断文件保留。
- 应用全量第一轮 handle67930 terminal143，无summary/监督result；ps确认该cargo/test child及supervisor均不存在，不能记为pass，不猜信号原因。初日志归档app-full-initial.log，另启独立session supervisor PID881022，当前实际live，最终全量仍pending。数据未改，498沿用前批，不宣称本轮重跑。
- 连续主线 v9 同handle91967 live，已实际进 RockTunnel_1F，仍未m15完整节点。early-strength-v2 同handle86418仍实际Fuchsia绕路，用其启动时旧二进制/驱动；不擅自把磁盘新构建当作进程运行版本。新early-strength-edges为独立私有六徽章专项，用当前edges二进制，并只增加readonly每次nav输入/地图/NPC快照以定位完整护士出口之后的路线差异；尚待结果。各源/private分离，未改原剧情/party/stat；五保护hash保持。
- 新生产game.rs修改后不得沿用2450当本批全量；当前partial仅上述范围。gitdiffcheck/Pythoncompile通过，无提交/部署，完整复刻仍未完成。

方向快照批次最终全量回归通过：durable supervisor881022正常写result exit0，2450pass0fail11ignore，284.45秒；game.rs SHA与source-manifest/本轮运行版一致。assets/recreation-navigation-edges/acceptance.json收齐原岸线测试、15Python、Web4.76秒、Linux封闭岸输入及保护输入证据；初143无汇总日志保留。只验收原方向快照缺口，不将Route10/Fuchsia的未定位loop解释为已修复。新现场navigation-calls记录护士真实出口Fuchsia(25,32)、NPC列表为空；隔离树旁位置能读取树，提示对象加载范围会影响远处npc_at存在判断。south-approach专项正验证靠近后查询/实际砍树，不预先宣称此假设为根因。连续m15及两条早期怪力QA仍待，完整目标继续。


### 2026-10-11：浅红市树的接近顺序修正

- south-approach 同handle70900 terminal exit0：六徽章私有源初始准备在实际护士出口Fuchsia(25,32)，get_npcs为空；真实走到(21,14)后(21,13)原 EventScript_CutTree/FLAG_TEMP_13 加载可见，实际CUT与步行进入SafariZone_Entrance通过，PNG已查看。原decomp还列30,10/FLAG_TEMP_12、32,16/FLAG_TEMP_14、24,22/FLAG_TEMP_15，不能把空远处对象查询当树已移除。assets/recreation-navigation-edges/south-approach-acceptance.json。
- safari_enter 从城市南侧先walk(21,14)，再查询并砍(21,13)树；删除初始即查询远处(30,10)的错误接近顺序及尚未证实的“东绕路不能走”说明。route10_north_to_tunnel亦先走(10,21)加载树再查询；已在西侧洞口地面者直接进洞。仅driver路线修正，游戏对象加载规则不改。
- early-strength-v2 PID856806与edges PID890656确认仍live后，按上述已实测接近修正主动SIGINT；同handles86418/86269各terminal130，保留全部协议/旧driver版本与approach-replacement-stop原因。不以观察超时推断结束。early-strength-v3独立源、二进制/frlg/driver快照、launch及readonly导航快照启动，handle93785 live；完整金牙/HM04/学习与持久化仍待，不扩大准备位置补验范围。
- Python15回归/Pythoncompile/gitdiffcheck通过；本轮只改driver，不重跑已验收2450/498。连续主线v9仍同handle91967在RockTunnel_B1F推进，未m15验收。当前工作树Web debug构建启动（先前相对日志路径导致构建前redirection失败，已留档并修正）；8080属于另一worktree地图编辑器，另用8090隔离网页运行验证，尚未网页实机结果，无部署。


### 2026-10-11：自然岩山隧道节点通过与网页当前构建

- v9 同handle91967 terminal exit0，首次穿过岩山隧道到紫苑镇，14battle0whiteout958.6秒。m15_rock_tunnel 94607bytes，SHA256 d72c79458cb6d877f0afae0f26211e43ee82a565c490ff28f5f35ddea7728168，与manifest bytes/SHA完全相等。CHARIZARD实际进化L36，队伍CUT保留；协议变更命令仅press/press_sequence/step_frames/wait_until/save，无位置/旗标/队伍/数值注入。assets/recreation-fresh-main-20261011/rock-tunnel-cut-approach-v9/acceptance.json。
- m15-review-v9 同handle96137 terminal0：私有源独立--load当前edges二进制，START后实际menu存在，B后实际menu消失/overworld；API保存整party/bag严格相同，原节点hash保持，loaded.png已查看。原title Continue/menuSAVE/native时序/Web运行仍不扩范围。五保护输入hash保持。
- Web当前工作树debug实际构建64906 terminal0；独立8090本地server74205服务index/JS/WASM三资源HTTP200，wasm MIME application/wasm，163126349bytes（debug），launch存全部文件hash。首urllib走环境proxy获503，直连本机检查通过，无server重启或网络安全修改。cua iab入口Unavailable，getState apps/browsers均空，无法网页标题/FPS/键盘/console实机验证；assets/recreation-web-current-runtime/partial-result.json仅构建/HTTP证据，不记UI验收通过。正式网页未部署。
- 原main v9源/二进制保留；新v10自然m15→m17（玉虹第四徽章、茶与金黄门）独立checkpoints-v10/source/binary/launch/output/log启动，不覆盖v9。当前新批尚无节点验收。early-strength-v3实际完成Safari购票进东区，原护士出口/南侧砍树段已越过，金牙/HM04/学习整体仍在运行，不记complete。


### 2026-10-11：玉虹第四徽章、原版狩猎区柜台与持久化补验

- 自然主线 v10 正常 terminal exit1，CeladonCity(40,34) 500 replans 无法绕过(40,35)砍树，不曾发送中断；source/checkpoints/log保留。根因是远处树对象尚未加载，不能把 npc_at=None 当作树已移除。cut_if_blocking 在已知阻挡树格且目标不可达时，先真实走到可达邻格，再查询树、实际CUT。准备位置 CeladonCity(47,16) 专项通过到道馆(11,31)，PNG已查看；不宣称全部地图导航完成。
- 自然 v11 从未改动的 m15 私有副本继续，同handle32824已实际击败莉佳，m16_rainbow_badge 103260bytes生成，首次挑战通过、CHARIZARD L39；m17金黄市仍同进程推进，未据此宣称新节点通过。运行中二进制是Safari-entry版本，后续out-of-balls修改不混入本次运行证据。
- early-strength-v3同handle93785 terminal0：历史六徽章私有源，从实际道馆出口、护士、南侧砍树、Safari购票、金牙、原Warden兑换到真实HM04学习与返城全段通过，无位置/旗标/队伍注入。原源SHA55681eec6986e0da2b97c21bbe61b00e6b700ed390ea641dfa2e8624b7eadc26保持。独立reload-review27469 terminal0，整raw party/bag完全相同，HM04x1/GoldTeeth0/FLAG_GOT_HM04/STRENGTH及START/B菜单验证通过，PNG已查看。原路线旧二进制含手写Safari柜台和多余退出提示，不能把该路线当新版柜台画面验收；独立新柜台验收另列。assets/recreation-seafoam-strength-route/early-strength-v3/acceptance.json。
- 菜单SAVE82816 terminal0：隔离cwd canonical save.json，实际START→SAVE→YES/覆盖→原保存音效→返回；协议无API save，完整raw party/bag不变。原生CLI标题不带--load，从该菜单写入文件显示完整CONTINUE/AAAAAAA/4:00/DEX7/3BADGES并实际A返回紫苑镇，图已查看。标题CLI没有导出载入后的raw队伍，严格全队比较范围是菜单写入文件。assets/recreation-menu-save-continue/acceptance.json。
- Safari柜台回归原compiled EntryTrigger脚本，special EnterSafariMode只管理native flag/stat/30balls/600steps，原脚本拥有扣款/receipt/fanfare/移动/warp；ExitSafariMode清flag/balls/steps且不增加手写Thanks提示。IsThereRoomInAnyBoxForMorePokemon检查所有PC盒，六人满队/全盒满拒绝收费，末盒空一位接受。该快照gameSHA364baf34099ae0957892426b2e6a73757cf5d5eb5c24c82b96c1a87985059b73全app2451pass0fail11ignore，252.09秒；Safari24pass1ignore，Webcheck通过，Linux新binary实际柜台与早退through original scene通过，500只扣一次。原audit错误读取dlg.t导致receipt_observed为空；独立receipt-review实际dtext+dready完整30球receipt图已查看，entered/outside-clean亦已查看。两次缺FRLG_PROFILE的launch失败未启动游戏，修正后46247 terminal0。assets/recreation-safari-entry-native/acceptance.json。
- 继续修原剩余末球捕获分支：原OutOfBalls脚本未列入engine导出根，补齐extractor两处列表，只有objects.json生成变化。游戏启动原PA blocking box→SE_DING_DONG→ExitSafariMode→warp，不再先清mode/warp并叠手写notice。首次目标失败暴露缺导出根；第二次暴露lockall的原异步冻结，测试等待冻结完成后检查广播。第三次Safari24pass0fail1ignore；extractor --check/gitdiffcheck通过。最新全app、data/Web验证已启动尚待汇总，不借用柜台快照2451宣称此修改全量通过。MidBattle immediate script/setwarp callback仍待原版接线，网页UI/stairs/nativePCM及完整连续通关/通关后/活动剧情未完成。


末球捕获原脚本批次最终通过：同handle75023 terminal0，全app2451pass0fail11ignore/264.71秒，源码SHA412a872c59ea7f5758b542c9e8da24a2345bd017945b7ddd009059cc11a66def与归档/当前一致；data498pass0fail/4.49秒，wasmcheck14.16秒，Linuxdebugbuild通过，extractor检查与五保护输入SHA均保持。assets/recreation-safari-out-of-balls-native/acceptance.json收齐，原生PA实际画面/PCM时序不扩大为已验收。

m16独立review64411 terminal0，当前新binary读档/实际START-B/raw整party-bag严格一致，第四徽章PNG已查看。m16源103260bytes/SHA9b8044b03ef6前缀（完整SHA在m16-review-v11/acceptance.json），自然m15→首save输入census press594/step_frames1585/wait_until27/press_sequence817/save1，无注入。主线32824仍live，但出馆停在(7,9)向下重复受拒，不记m17通过。隔离同m16源出馆复现23255亦live，readonly snapshot显示中央(6,8)树已移除、训练家移动至(7,10)，BFS静态snapshot存在中央通道；实际协议经(6,5)/(6,6)/(6,7)/(6,8)/(6,9)再绕至(7,9)。需继续查动态占格/learned-block重置，尚未确定根因，没有中断或因观察超时重启任一流程。


### 2026-10-11：自然金黄市节点通过与已败训练家视线导航修正

- 自然v11同handle32824 terminal0：m16/m17两节点通过，4battle0whiteout784.0秒，真实获得茶、原守卫收茶、进入SaffronCity(46,14)、世界地图旗标且火箭队仍守道馆。m17 95195bytes/完整SHA见m17-review-v11 acceptance；manifest status pass。独立当前binary读档91505 terminal0、START/B和整raw party/bag保持、FLAG_GOT_TEA/TEA0/第四徽章通过，PNG已查看。完整协议只press/press_sequence/step_frames/wait_until/save，无注入。该过程二进制是上一Safari-entry快照，后续修改与证据来源分开。
- 出馆长重试根因已定位：sight_tiles没有读已击败训练家的状态，全部玉虹训练家已败仍被当危险视线，避让走到Bridget身体前；900次失败后walk放宽avoid就出馆，不是已证实的原生碰撞死锁。原decomp trainer_see.c CheckTrainer先GetTrainerFlagFromScriptPointer→FALSE，游戏check_sight_trainer已有同语义（含VS SEEKER仅谈话复战），故只给debug NPC加defeated状态，driver跳过其视线、身体仍在NPC列表。
- 新exit-review97012 terminal0：私有自然m16源、无注入，8已败训练家状态正确/视线集合为空/实际出馆，outside PNG已查看。Python16pass、app sight20pass、Webcheck2.49秒/build/compile/diffcheck通过；assets/recreation-defeated-trainer-navigation/acceptance.json。旧重复exit-probe PID976421确认live后有意SIGINT，23255 terminal130；保留旧trace/原因，不是timeout重启。
- 自然v12从m17继续m20a_saffron，checkpoints-v12/source/binary/launch独立保存，15591 live。启动ensure_binary重新构建7.78秒，最终binary SHA与预存archive相同。已实际打开海报开关并取得LIFT KEY；首尝试GameCorner未开楼梯被route失败捕获，第二次原剧情开关通过，尚未完整m18 SILPH_SCOPE或m19 POKE_FLUTE验收。中间m18a首次保存只证明到GameCorner，不能把缺开关的旧中间捕获当完成剧情。
- 接着补原Safari mid-battle immediate出口：原engine根未导出且setwarp未实现，已导出原根/实现setwarp只写native destination（signed-byte坐标/id/padding）并复用immediate独立上下文执行。替代手写var/ExitSafariMode/固定地图坐标；WarpIntoMap读取原script destination。首次编译u16负值类型错误，第二次修复脚本cwd错误未修改代码，保留日志；第三次修复/上下文与map未加载/warp padding测试正在验证，不记完成。该修改不进入已运行v12 binary。完整callback加载时序/PCM/Web实机与全目标仍待。


Safari mid-battle脚本批次全量通过：1009 terminal0，2452pass0fail11ignore/215.71秒，gameSHA2e9a7a8ccc263f81486a566264c9686ba7a30cdac40ee68b2866fc4355bc66d1与归档/当前相同；Safari25pass1ignore，新测试证明即时context不替换暂停普通stack、setwarp不切图且nativeID/坐标/padding保持；data498pass4.96秒/Web13.60秒/build/提取check/diffcheck通过，仅objects生成变化且现有runnable无翻转。原FieldCB_SafariZoneRanOutOfBalls锁控制/特殊音乐/淡入及Task等待weather结束的逐帧加载回调仍待，不把脚本state接线当完整回调时序完成。

Linux last-ball准备首试96041 terminal1：从实际入园API保存再改owned球数为1后独立加载，Continue按原Overworld_ResetStateOnContinue清FLAG_SYS_SAFARI_MODE/scenevar0，因此不是有效active场景，且沿铺地走没有遭遇；保留失败record，不认定游戏脚本失败。新visit-review81315 live，历史m23私有源只初始Entrance位置准备，真实柜台30球，实际草地遭遇与A投球消耗，未修改背包/旗标/状态，最终出口/PNG仍待。

自然v12已原路线击败GIOVANNI但仍未观察镜节点通过：旧STORY_TRAINERS把原无视线的B4F Giovanni改为向下range2，driver b4f_giovanni也明确靠此触发。原compiled EventScript_Giovanni已runnable，真实talk脚本才拥有战后台词/淡出/移除Giovanni/生成Scope/旗标/Fame/淡入；视线通用战斗路径不等于原场景，目前(19,5)上/右反复移动拒绝。assets/recreation-giovanni-original-scene-audit/findings.json记录确切缺口与下一步接线，不宣称观察镜或原场景完成。保持v12/visit运行版本与证据独立，不重启live进程。


Linux visit-review81315 terminal1，已实际消耗全部30球，protocol原battle.message含ANNOUNCER且末帧Entrance(4,1)/Safari0/steps0/flag清除/只扣500，无注入；失败是audit提前将入口第一帧overworld/scriptNone当最终结束，原OnFrame告别/走两步尚未等到，不能记完整实机exit通过。partial-result.json保留messages/census/final boundary。原战斗msg字段空时message仍承载台词，检测改用message+whitespace normalize；新visit-review-v3要求真实(4,3)且入口到达后推进帧而非继续导航到园内草地，ANNOUNCER暂停90帧再截图，并在launch固定loaded game/binary SHA防后续源码修改误归因。新补验已启动，仍待最终ready画面。

已有CodeGraph索引执行sync terminal0以更新当前driver/辅助代码，非创建新索引；仍未收录超大game.rs中的safari_out_of_balls_scene，查询空时仍须明确fallback，不能把图覆盖当全仓源码覆盖。


### 2026-10-11：坂木原版谈话/退场/观察镜接线与自然m18通过

- 删除B4F STORY_TRAINERS的人工BOSS_GIOVANNI向下range2绑定，原对象保持TRAINER_TYPE_NONE/sight0；删除战斗结算手写clearFLAG_HIDE_LIFT_KEY/SILPH_SCOPE及addobject两物品。原boss不会生成LiftKey，钥匙仅属于Grunt1。compiled EventScript_Giovanni本已runnable，现实际talk拥有intro/MUS_ENCOUNTER_ROCKET/no-intro battle/postbattle msg/fadeblack/removeGiovanni/addScope/旗标/Fame/fadein/release。
- driver b4f_giovanni改为从(19,5)faceUp/A触发谈话，等待完整场景并要求FLAG_HIDE_HIDEOUT_GIOVANNI后返回，不以Scope旗标提前翻转当战后结束。重写原集成test：面前60帧不触发视线、原talk上下文、Win时Scope仍隐藏/Key仍隐藏、真实战后退场/旗标/唯一Scope、不多出Key、reload后Gio不在及从真实可达(20,4)领取。首次编译用了不存在sight_encounter字段，改正确sight_anim后target1pass/0fail0.71秒；Python16/diffcheck/compile通过。
- 新gameSHA d80b1a303ea2fbded99919e419cd7079a23167b9b6fdf1d171b8feaf9bd42047，full9260 terminal0/2452pass0fail11ignore268.37秒，当前/归档一致；Web49501 terminal0/2.88秒，nativebuild29717 terminal0/4.42秒。未改数据生成，不重复借用498声称本批重跑。assets/recreation-hideout-giovanni-native/acceptance.json。
- 旧v12同15591正常terminal1，7battle0whiteout1257.1秒，actor19,5两轮900replans无法绕仍存在的Giovanni；没有发signal，m18/m19未通过。保留终态/全部source/trace/中间checkpoint。新v13从其原clean m18c_lift继续，确认源尚未击败BOSS且LIFT_KEYx1，独立copy/archive/launch，40510 live；启动再次构建13.28秒，运行source与archive隔离保存。实际原场景和观察镜首次通过，m18 101171bytes/SHA2e5ca847a667前缀（完整SHA见acceptance）、176.9秒。独立9642 terminal0，原flags/Scope1/Key1/Gio已移除、实际START-B和raw整party/bag相同，PNG已查看。首save前命令只有真实输入/帧/wait/save，无注入。后续实际出基地/回紫苑镇/塔内劲敌与Elixir，m19c_tower已保存，m19 POKE_FLUTE未验收。
- Safari v3实际原mid-battle出口走至(4,4)，原ExitWalkIn有ApproachCounter向下1+Exit2向下2；捕获/时间尽的ExitWarpIn才是(4,3)。此前把两者终点混用导致控制程序继续idle。其ANNOUNCER图已查看，仅首行部分文本，不记ready完整文字。试pdb附加PyRuntime缺失未附加/无Game变更；试SIGTERM控制程序释放单客户端socket用于读/capture/save，同74813 terminal143时运行器也reaped native child，未留最终field图/raw scenevar，转交未成功，记录observer-handoff，不记完整实机验收。
- 已从保护m23源另起visit-review-v4，按实际ExitWalkIn/ExitWarpIn各自终点等待并API-save检查sceneVAR0；初始唯一Entrance位置准备，此后真实柜台30球/草地/A投球，无bag/flag/state注入，game/binary hash在launch时固定。当前26106 live，剩余球尚未耗尽，最终图/变量仍待。原FieldCB_SafariZoneRanOutOfBalls逐帧fade/control/weather callback仍待，完整目标未完成。


### 2026-10-11：塔顶对象接近顺序修正与狩猎区30球实机出口通过

- 自然v13正常exit1，23battle/0whiteout/671.7秒，m18已通过；m19到6F原嘎啦嘎啦平息、7F仍有Grunt3(9,6)未败，宝可梦之笛未通过。未发中断，保留完整log/source/checkpoints。tower_seven先npc_at再接近会把尚未加载的远处队员误判为退场；改为真实走到talk stand、处理途中战斗/退场脚本后再查询，Fuji亦先接近再查询，不忽略残留队员断言。
- v14从未修改的自然m19c_tower源继续至m20a_saffron，104105bytes/SHA256 aef36a4887364ca7bf4090d03aec97048347c96598948a8b48964595623d2286。独立checkpoints-v14/tower-v14-source/launch/log，真实输入，无剧情/队伍/位置注入；当前handle86313正在运行，尚未m19验收。只改driver，不重复全app2452；Pythoncompile/diffcheck通过。
- Safari visit-review-v4同handle26106实际terminal0，result pass：真实柜台30球、草地/A投球耗尽、ANNOUNCER、中途耗球原ExitWalkIn最终Entrance(4,4)，scenevar0、Safari状态清除且只扣一次500。entrance-final.png已查看，玩家位于柜台南侧自由场景，无对话框；acceptance更新。此前失败与v3终止证据保留。源为保护历史m23私有副本且仅初始入口位置准备，不是自然新游戏主线；完整战斗文字、FieldCB逐帧fade/control/weather及PCM仍未验收。
- 本轮无提交/部署；完整主线、通关后、活动剧情及所有平台目标继续。

塔顶补充修正：接近第一个目标途中可能先击败别的队员，旧“trainers总数增加则break”也不能证明该目标已败，删除此提前退出，只在接近并处理脚本后确认对象已退场。v14确认live PID1084955后有意SIGINT，同handle86313实际terminal130，stop.json记录原因，不是超时重启；保留全部trace。v15从相同未修改自然m19c源独立copy/archive启动，handle45623 live。新增远处目标不加载且路上先打另一队员的driver回归，连同现有共17pass0fail；实际m19最终仍待。六份保护输入hash保持，runtime game.rs未改。


### 2026-10-11：自然宝可梦之笛节点通过与独立读档验收

- v15实际m19通过，165.6秒；原6F嘎啦嘎啦L30平息、7F三名火箭队战斗及退场、Fuji原escort回Volunteer House、领取POKE_FLUTEx1并回LavenderTown(6,6)。节点97945bytes/SHA256 15e916ab92ee4b0e8cad236adfdc3bfb324e6ff7c73f47ec0021375fc7029c33。到首save完整协议只press140/step_frames1008/wait_until22/press_sequence777/save1，无剧情/队伍/位置注入。v15同45623仍继续m20a_saffron，不把中间节点当整段terminal通过。
- m19-review-v15同31553 terminal0：当前原生binary独立--load私有副本、FLAG_GOT_POKE_FLUTE/FLAG_RESCUED_MR_FUJI/一份笛子正确、真实START-B/API save整raw party-bag严格相同，原节点hash保持。loaded.png已查看，玩家在紫苑镇中心门外自由场景。acceptance.json收齐源/二进制hash/census/图证。首试漏FRLG_PROFILE=dev指向不存在release binary，游戏未启动，初失败log保留；加dev后通过。不是title Continue/menuSAVE/Web完整证明。
- Safari v4 announcement图仍只部分文字“You are out o”，不宣称完整ready战斗文字；最终field图/状态与scenevar0已验收。完整主线、通关后/活动、原生callback/PCM、Web UI及全平台目标继续，无提交/部署。

v15后续同handle45623仍live，已实际抵达SaffronCity并开始m20a补给路线；m19独立验收已完成，m20a及整段terminal尚待。不得把街道远处NPC查询False当原对象已隐藏；当前仅打印诊断，没有此旗标验收结论。保持当前进程，不因等待重启。


### 2026-10-11：玉虹百货出门落点修正与投球玩家姓名修复

- v15同45623正常terminal1，11battle/0whiteout/421.0秒，m19通过但m20a未通过；卖物/购药/玉虹X_ATTACK18与GUARD_SPEC2实际完成，出门站CeladonCity(11,15)，driver仍严格要求(11,14)而失败。原map exterior warp1为(11,14)门，原门退出动画自动向下后控制就绪在(11,15)；DEPT_STORE_DOWN末落点改11,15，保留严格验收及失败log/source/terminal，不修改游戏移动/存档。将从未修改自然m19再继续。Python17/compile/diffcheck通过。
- 原battle_message.c:462 sText_PlayerUsedItem用B_PLAYER_NAME而非出战mon，start_ball_anim此前使用self.player.display_name导致CHARIZARD used SAFARI BALL；改self.player_name，普通球/狩猎球共用。新增一项分别LEAF/RED文本测试1pass0fail0.03秒，source完整battle/game/driver/frlg hash保存在assets/recreation-ball-player-name。原game.rs未改，battle.rs修改后的最新全app/wasm/nativebuild正在验证，不能沿用旧2452声称本批通过。
- 原ANNOUNCER fallback string已有You're字样，但v4实机图为You are，尚待确认实际原battle script消息通道；不宣称本轮修完整公告文本/时序或PCM。无提交/部署，完整目标继续。

投球实机首轮43347实际terminal0：历史保护m23私有副本、唯一初始入口warp、原柜台收费500/30球、真实草地/A投球后29，message为AAAAAAA used\nSAFARI BALL且源hash保持；图已查看，玩家姓名正确但单message元素中的换行被渲染连写，不能称原两行布局通过。start_ball_anim改为message两个行元素，测试同步严格两行；旧图/源码/全app第一轮记录保留，最终两行版target/全app/新图待。
主线v16正确边界m19_poke_flute已启动74643 live，初参数m19非法exit2未进游戏且log保留。ensure_binary启动自动重建10.41秒，proc1108903/exe验证实际loaded SHA070e7272ae52c7de5d55a473e4dfc498f7b948ff929a2cadd510e399f0b27dea，并保存firered-app.loaded；prelaunch5f085二进制保留，不混淆。其运行版为姓名修复但两行修复之前，补给/门落点剧情验证不依赖新两行版。

投球姓名首版全app33854实际terminal0，2453pass0fail11ignore/217.51秒，source-manifest为两行修复前版本。最终两行版target51813 terminal0/1pass0fail0.03秒；wasm42039 terminal0、nativebuild16776 terminal0/6.86秒；最终full62408与native图补验仍pending，不能把首版全量当最终版。主线74643保持live，运行loaded二进制070e版本不随磁盘新构建改变。

最终投球图首试25557 terminal1：普通cargo build未启用debug-server，CLI --debug-port拒绝，frlg内部3次启动重试均未进游戏，不记画面失败为文本逻辑失败；保留failure/log。补建debug-server22320，独立native-review-final-v2补验待。另核对v4 protocol，原公告message准确为“ANNOUNCER: You're out of SAFARI BALLS! Game over!”；此前部分图肉眼描述“You are”不能证明措辞差异，撤回该差异判断，完整ready画面/逐帧callback仍未证明。

最终两行投球实机73553 terminal0，native-review-final-v2/result：当前debug binary SHA830093416ba491f754982a8b675fc8e01e9e3d0d7b4a41a7b7a4ae07988bcb7a，battle SHA48123374ca27db679e4181e6adac79f45d210b04a7cd83decbd10eaf055df71a与final-manifest相等。throw.png已查看，第一行AAAAAAA used、第二行SAFARI BALL!正确，实际原柜台30→真实投球29，源保护m23/另外五份保护hash保持。只一次初始入口位置准备，非自然新游戏主线；完整capture率/逐帧ball timing/PCM不扩大。最终全app62408仍live，partial-acceptance据实更新。

最终投球姓名/两行版全app62408实际terminal0，2453pass/0fail/11ignore/196.51秒；final-result source-manifest与当前所有列出的game/battle/driver/frlg SHA逐项相同。assets/recreation-ball-player-name/acceptance.json正式pass收齐target/Web/带debug构建/实机图与保护输入，仅投球姓名/两行范围。
金黄市v16同74643实际terminal143，无summary/无m20 checkpoint，控制1108167与native1108903均不存在；本agent未发信号，原因未知，不记gameplay逻辑失败或m20a通过。保存terminal/log/source/protocol。v17从原未修改自然m19重新接续至m20b，独立checkpoint/source/launch，改用detached持久supervisor1122967与独立driver session，写process和terminal文件以保留终态；不是观察超时重启。当前须继续核对实际进程及最终节点，完整目标未完成，无提交/部署。


### 2026-10-11：通用战斗文字原换行修正

- 原公告protocol准确包含You're/CHAR_NEWLINE，但Step::ShowText将包含换行的text作为单message元素，draw只按message行布局且跳过newline glyph，导致连写/截断。改为按原newline拆message行；原单行消息仍保留空第二行，避免改变无newline的既有行为。原OutOfSafariBalls/逃球两行专项target11679 terminal0，1pass0fail0.02秒。不是完整scroll/page/所有文本时序实现。
- 当前battle/game/driver/frlg source不可变归档assets/recreation-battle-newline，latest全app54470 live；wasm94714 terminal0、native debug18273 terminal0。此生产修改不得沿用前批2453称最新全量通过。
- 新native-visit私有历史m23，唯一初始Entrance位置准备、真实柜台30球/草地/A投球；按当前beat len/t等待文字打印完成后截图，再检查原ExitWalkIn4,4及scenevar0。当前正在运行，完整公告图/出口仍待，不能用旧90帧部分图替代。主线v17 supervisor1122967/driver1122969/native1122995实际均live，运行旧830093版不受磁盘新newline构建影响。无提交/部署，完整目标继续。


### 2026-10-11：自然西尔佛补给/卡钥匙两节点通过

- v17持久supervisor terminal实际exit0/366.36秒，driver pass/1battle0whiteout364.4秒，m20a金黄补给与m20b原CardKey取得通过；不是完整m20。m20a 96473bytes/SHA cf01b8503fe5d44f6fa7ebeeb3067e3aeab90c35f0b023e0e3dba2cac2f75259，m20b 97872bytes/SHA ad08d24b200d316bb6913b09e69a38270487d9d070679e4fc30f92193b0952a5。百货出门原动画结束11,15后正常回金黄。
- 独立m20a79191与m20b84233各terminal0，当前newline binary私有--load、真实START/B、API保存整raw party/bag严格相同、原源SHA保持；两图已查看。真实药品HYPER18/REVIVE2/X_ATTACK18/GUARD_SPEC2与money6832保持；CARD_KEY1/FLAG_HIDE_SILPH_CO_5F_CARD_KEY正确。acceptance收齐main不可变source/实际loaded hash/当前独立binary/到save完整输入census，无注入。
- 最新通用战斗newline全app54470 terminal0，2454pass0fail11ignore/197.25秒，source-manifest与当前各源码相等；assets/recreation-battle-newline/acceptance engine pass。native30球专项仍运行，已消耗至8球，完整公告图/出口未验收。
- 对照原Silph11F脚本确认新缺口：generic BOSS_GIOVANNI_2 win hook在原postbattle msg/fade/remove3/fade/scenevar/native街旗标/release之前，已手写vars/flags/notice/respawn。原compiled场景已runnable，此hook应退休；原集成测试尚以synthetic story alias验收而非原时序。assets/recreation-silph-giovanni-original-scene-audit/findings.json记录；不得据旧测试称坂木原场景完整。
- v18从未修改自然m20b独立copy/source/launch继续，仅到m20c_rival，停在Giovanni前。持久supervisor1136797及driver/native确认live，实际loaded hash独立记录；不碰已结束v17/旧143。完整m20及全游戏/活动/平台仍待，无提交/部署。

最终通用战斗newline实机37274 terminal0，真实30球耗尽、当前beat len/t等字打完后截图：原完整“ANNOUNCER: You're out of”/“SAFARI BALLS! Game over!”两行均已查看，入口最终4,4图亦查看，scenevar0/flags清除/只扣500/六保护hash保持。assets/recreation-battle-newline/acceptance正式pass；runtime旧gameSHA d80、battle953a、binary1af均启动固定，不混用之后GIO2修复源码。只该场景/换行，未证明原fade/weather callback/PCM/全部滚动文本。
西尔佛v18正常terminal1/103.67秒，driver3battle0whiteout101.5秒，到9F14,16原Door2已开，却在靠近2,16治疗者之前查询为空而失败；无信号/不记m20c通过，完整terminal/log/source留存。silph_nap先真实走到治疗stand后查询；增加healed门槛，即使满HP也实际治疗一次以恢复状态/PP，不再HP满则跳过；President亦改先接近再查询。新状态满HP/伤HP且远处未加载回归与既有共18pass/0fail，compile/diffcheck通过。
删除GIO2 generic胜利旗标/scenevar/notice/整房respawn钩子，原compiled11F scene独占postbattle/fade/remove3/fade/旗标/release；改既有集成test证明Win时原flags+scenevar未变/Gio仍在/noNotice，原postscene才退场/flags/var1且reload保持。target58594 terminal0，1pass0fail0.81秒；原synthetic story alias验收改native flags。最新全app43307、wasm8624、nativebuild59147启动，当前最终全量待，不借用前newline2454宣称此game修改通过。新自然重跑须用独立v19从m20b继续m20c；GIO2自然完整主线仍待。完整目标继续，无提交/部署。

GIO2 batch nativebuild59147 terminal0/13.64秒、wasm8624 terminal0/3.26秒；最新全app43307仍live。自然v19独立未修改m20b源继续到m20d_giovanni，supervisor1142525，driver/native当前确认live且实际loaded hash单独记录。包含先靠近9F治疗者、满HP仍真实治疗、原Giovanni场景旗标顺序修复；没有注入源剧情/队伍/位置。不把target或前批2454算本批全量/自然Boss通过，partial-acceptance明确范围。


### 2026-10-11：坂木原版场景批次全量通过与自然九楼治疗验证

- 同43307实际terminal0，2454pass0fail11ignore/215.61秒；full-result/source-manifest及当时当前game/battle/driver/frlg逐项SHA一致。assets/recreation-silph-giovanni-native/acceptance更新engine regression pass，target1/Web3.26秒/native13.64秒/Python18收齐，自然m20d仍待，不扩大为完整m20验收。
- v19 supervisor1142525/driver1142526/native1142590仍实际live，成功靠近9F(2,17)、原治疗脚本完成；protocol真实全队HP满、PP各招满、status None，边界只step_frames13且原script/locked均清，证据silph-v19-heal-boundary.json。CHARIZARD45实际已学习SLASH，其余CUT/EMBER/METAL_CLAW保留。九楼治疗原先远查询失败已被自然路线验证越过，七楼劲敌及坂木仍待。
- 修silph_nap旧说明：当前debug party已携status/PP，删“无condition字段”错误说法；这是纯doc修正，运行逻辑与已启动v19不变，Pythoncompile通过，不重复全Rust。全app源归档仍保留当时准确driver SHA。
- 同54263 CodeGraph既有index sync terminal0，更新近期driver/test等节点；query silphco_giovanni_master_ball仍none，巨型game.rs未索引，不宣称已覆盖全仓。无新建index，无提交/部署，完整主线/通关后/活动/平台目标继续。


### 2026-10-11：网页运行修复与西尔佛自然流程续验

- Chromium 实际运行暴露旧 debug WASM 标题首帧越界、白屏、FPS 空值；不是构建失败。WASM 专用链接配置将栈从默认 1 MiB 调整为 8 MiB，重新 debug 构建成功。私人 headless Chromium 新上下文实际显示标题，采样 54–60 FPS，Start 后进入新游戏 CONTROLS，截图已目视检查，pageerror 为零。证据：`assets/recreation-web-stack-runtime-fixed/acceptance.json`；旧错误保存在 `assets/recreation-web-runtime-memory-audit/`。仅证明当前本地 debug 启动，不证明 release、音效或全游戏。未部署；favicon404 与音频 API 弃用警告仍在。
- 西尔佛 v19 卡在 HYPNO 对战：SLASH 被 Disable 后，主线 road_battle 重复确认原生拒绝页，实际没有完成回合。修复操作脚本：先关闭拒绝页、排除被拒招式、使用当前出战者招式和 PP，原生解除 Disable 后清除记录；引擎战斗规则未改。19 项 Python 回归通过，新增测试覆盖实际 SLASH 拒绝文本及冻结场外 WING_ATTACK 的差异。
- v19 因已确认的无进展循环主动 SIGINT 终止，监督器终态 -2，原因及现场保存在 `silph-v19-superseded.json`；不是观察超时重启。v20 从原封不动的自然 m20b_cardkey 私人副本续跑至 m20d_giovanni，待自然结果，不宣称 m20 已完成。
- 当前 STORY_TRAINERS 常量无活动绑定（审计 `assets/recreation-story-trainer-binding-audit/findings.json`）；仍不能推出所有训练师或 STORY_WARPS 均忠实原作。

- 补充：v20 启动后又加入“仅剩状态招式也能消耗合法回合”的 fallback 回归，19 项继续通过；当前脚本与 v20 启动快照因此不同，v20 结果按其归档版本解释，不冒充当前脚本全覆盖。`disabled-move-regression.json` 记录当前版本哈希。release 网页本地构建另行进行，未发布。

- release 本地构建已结束，私人 Chromium 实际标题与 Start 后 CONTROLS 画面均目视通过，FPS 三次均 60，无 pageerror；WASM global 初值确认 8388608。证据 `assets/recreation-web-stack-runtime-release/acceptance.json`。首次 6 秒截图恰在说明入场背景阶段，延至 10 秒复验显示完整标题和正文；不以暂态截图误判文本缺失。仍只验启动与按键入口，不代表完整网页通关。

- v20 自然复验已通过原 HYPNO 定身法卡点：归档到实际 SLASH 拒绝页，随后采用合法招式，原本停在 28 HP 的 HYPNO 被击败，进入下一只 RATICATE。证据 `assets/recreation-fresh-main-20261011/silph-v20-disable-boundary.json`。运行仍继续，未宣称 m20c/m20d 完成。


### 2026-10-11：自然西尔佛 7F 劲敌与原生奖励验收

- v20 自然击败 7F 劲敌，捕获 m20c_rival（106496 bytes，SHA256 c1717d8b1700660265dc76fa7ecd366e561c06354c2744395a0349338bda5819）。独立私人加载验证原生 VAR_MAP_SCENE_SILPH_CO_7F=1、RIVAL_SILPH_SQUIRTLE 已击败、原位置劲敌缺席、CARD KEY/POKE FLUTE 各 1、START/B 正常、API save 完整 party/bag/defeated_trainers/story_flags 相等；截图已目视检查。证据 `assets/recreation-fresh-main-20261011/m20-review-v20/m20c_rival/acceptance.json`。不代表 title Continue/menu SAVE 或完整 m20。
- 当前主线操作脚本 President 与 m20 完成断言只认可 FLAG_GOT_MASTER_BALL_FROM_SILPH，删除历史 master_ball 替代路径与过时手写奖励说明；原编译剧情负责奖励及一次性标记。19 项操作脚本回归仍通过；这项收紧发生于 v20 启动后，自然 m20d 将另行独立审查原生标记与重复交谈。

- v20 已实际踏入原作 SilphCo_11F_EventScript_GiovanniTriggerLeft，原脚本锁场进入 BOSS GIOVANNI 战斗；入战时尚未设置火箭队退场或大师球领取标记。证据 `silph-v20-giovanni-entry.json`。m20c 命令前缀 census 仅 press/press_sequence/step_frames/wait_until/save，原 m20b 输入未改；CodeGraph 本轮同步完成，六份受保护输入再次核验未变。坂木胜利及退场仍待完成，主运行继续。


### 2026-10-11：西尔佛 v20 驱动通过，但总统奖励独立验收拒绝

- v20 正常 terminal 0，driver 597.8 秒，8 battle/0 whiteout，m20d 捕获 105893 bytes。原坂木触发脚本、战后变量与火箭队旗帜完成，但总统仍走 game.rs 的 is_president 手写分支，只给物品及 master_ball 别名。独立加载审查在原生 FLAG_GOT_MASTER_BALL_FROM_SILPH 缺失时拒绝；不可将驱动 pass 或大师球数量当完整剧情通过。拒绝证据 `m20-review-v20/m20d_giovanni/acceptance.json`，源存档保留未改。
- 此前 silphco_giovanni_master_ball 测试对总统部分仍认可 master_ball，覆盖不足。现移除即时手写发奖，直接运行已编译 runnable 的 SilphCo_11F_EventScript_President；原作男女感谢、背包空间、物品/音效/原型介绍、原生一次性标记由脚本负责。更新测试要求 A 先启动原剧本且尚未发奖，剧情结束才有一颗球及原生标记，重复交谈/重载不重复发奖且没有旧别名。目标测试正在运行，不能先宣称修复通过。
- m20c 独立复验仍有效；后续必须从未领取大师球的原自然 m20c 副本重新经过坂木及总统，不从已含旧奖励的 v20 m20d 续验，也不手改背包/标记。

- 总统修复当前目标组 7 passed/0 failed（含男女背包满→腾出空间重领），Linux debug-server 构建与 wasm cargo check 均 exit0。完整 app 回归另行运行；v21 以原 m20c SHA c1717d8b… 的私人副本重走坂木/总统，原拒绝 m20d 保留且不作为起点，实际加载二进制已归档。均尚待完整结果。
- 同类只读审计定位下一处缺口：Lapras 员工仍即时发奖及 lapras_given 别名，满队伍直接拒绝，绕过已 runnable 的原脚本（原作包含 PC 转存、昵称及 FLAG_GOT_LAPRAS_FROM_SILPH）。`assets/recreation-lapras-original-scene-audit/findings.json` 保留待修复项；当前测试期间未改变这部分 Rust 源码。

- 总统原脚本修复完整 app 回归已正常结束：2455 passed/0 failed/11 ignored，204.68 秒；源码哈希冻结在 `recreation-president-original-scene/full-app-result.json`。target/build/full 均通过，原自然 v21 的总统实际发奖及独立加载仍待结果，不扩大为完整游戏通过。

- 总统缺口自然复验闭环：v21 driver pass 249.1 秒，2 battle/0 whiteout，监督器 terminal0；m20d 105951 bytes，SHA256 6979f8c29b256eef2d0b33aa4d52f7f440fa99a05ee4808d0cf8ca20402ee80c。独立私人加载验证原生场景变量、BOSS_GIOVANNI_2 已击败、原生大师球领取标记和火箭队/市民旗帜；无 master_ball 别名；START/B、原生 flags/party/bag/defeated_trainers/story_flags 保存一致，重复总统交谈不再发第二颗球，源哈希未变，截图已目视检查。`recreation-president-original-scene/acceptance.json` 记录 target/full/build/natural/reload 全部通过；只关闭这一剧情缺口，不代表完整 m20 街道出口或全游戏通过。

- 拉普拉斯原脚本接管已实现，目标组 9 passed/0 failed（0.90s），Linux debug-server 与 wasm check 均 exit0。新增真实原脚本队伍/PC/全存储满→释放空位后重领、队伍和 PC 昵称写回、原生 FLAG_GOT_LAPRAS_FROM_SILPH、重复交谈及保存重载验证。完整 app 回归仍在运行，源码已冻结。
- 私人未改自然 m20c 实际步行到员工、领取 Lv25 LAPRAS、原昵称问答选 NO、原介绍与原生领取旗帜、二次交谈不重复发奖均通过；初始 4 人队伍/背包不被发奖改写，gift moves 为 MIST30/BODY_SLAM15/CONFUSE_RAY10/PERISH_SONG5，OT 名/ID 正确。`recreation-lapras-original-scene/native-natural/acceptance.json`。但完整 gift 数据的 met_place 空，原始地图 region_map_section 为 MAPSEC_SILPH_CO；stamp_mon_origin 使用的 section_of_map 未返回室内匹配，仍是待修正来源信息缺口，不能宣称完整赠送元数据忠实。

- 拉普拉斯完整回归首次工具任务意外 exit143，无测试 summary/结果文件；进程表确认 full-app.py 与对应 Rust 测试进程均消失，未向它发送信号，终止来源未知。部分日志保存在 full-app-interrupted.log，不计 pass；同一冻结源码改为独立 session 的 durable supervisor 重跑，进程记录 full-app-durable-process.json。不是因观察超时重启。
- 主线 v22 从已独立验收的原生总统 m20d SHA6979f8c2… 私人副本续走西尔佛出口及娜姿道馆，至 m21_marsh_badge，运行与实际二进制哈希已归档；尚待结果。

- 主线 v22 已正常 terminal1（driver55.4秒），西尔佛出门后真实落点 SaffronCity33,31，操作脚本误期待门格33,30。原始室内 warp 到室外33,30，DoorWarpExit 的完成步行下移一格；只修正 SILPH_EXIT 的完成落点，不改入口门格或引擎。19 项 Python 回归通过。v23 从同一已验收原 m20d6979… 私人副本重走出口至娜姿，前次失败日志保留，不从失败状态改旗帜或瞬移续跑。
- 拉普拉斯原昵称问答与领取后实机截图已目视检查；完整 gif 数据 met_place 空仍待修正。当前 Rust 全回归基于冻结源码运行，门出口修改仅 Python 驱动，未改其 Rust 编译来源。

- 拉普拉斯 durable 全回归正常结束：2457 passed/0 failed/11 ignored，272.80 秒，冻结源码见 full-app-durable-result.json；首轮143中断仍不计通过。当前仅 Python 出口验收驱动变化，Rust 源码与本次全回归相同，met_place 缺口尚未修改。
- v23 出口落点修正已实际通过，但 terminal1 卡在已退休的 saffron_rockets_gone 别名要求；真实 FLAG_HIDE_SAFFRON_ROCKETS 已设置。移除这项别名要求，仅原作旗帜作准；同样修正出口-only resume 不会新增战斗的计数验收，并实际走近三个火箭队旧位置及返回市民后再查 native 对象槽，避免远距离查询假阴性。19 项 Python 回归通过，v24 从同一未改原生 m20d6979… 副本续验至娜姿。不是引擎旗帜缺失，也未补写别名。


### 2026-10-11：自然西尔佛完整出口与原生遇见地点修正

- v24 已自然完成 m20_silph_co 与 m21a_kit；两份未改源存档分别独立私人加载，验证原生坂木场景变量/已击败训练师、原生大师球与火箭队旗帜、市民返回、四枚徽章、CARD KEY/MASTER BALL 各 1、START/B 和 API save 完整 party/bag/trainers 保持。m20 在37,33实际查到返回市民，m21a 全队 HP 满；截图均目视检查，源哈希未变。`recreation-mon-native-origin/story-review/` 记录各自字节/哈希与实际加载二进制，不代表娜姿徽章已完成。
- 赠送 met_place 空的根因是把仅45个城镇/飞行节点的近似 section_of_map 当原作地图头区域。新增 extractor 从原始 region_map_sections.json 提取109个逐字区域名称，验证覆盖现有全部425张原作地图；native_section_name 使用现有 exact dex_area::map_section 查区域标识。stamp_mon_origin、孵化遇见地点、同区域亲密度加成与原生地点提示改用此精确查询，保留飞行节点函数的用途。
- 原始 CreateBoxMon 和孵化 SetMonData 都使用 GetCurrentRegionMapSectionId（地图头）；SILPH CO. 等室内区域不应为空或用邻近城市猜测。数据映射测试1项、室内遇见/孵化/亲密度回归1项、Silph组9项已通过；Linux/Web 构建与原自然拉普拉斯重新领取仍待结果。来源信息修复尚不算完整验收。


### 2026-10-11 金黄道馆与相遇地点验收续记
- v24 主线段自然执行结束：m20 西尔佛公司收尾和 m21 娜姿通过，8 场战斗、0 次全队战败回中心，569.3 秒；新 m21 存档为五枚徽章（包含原作 FLAG_BADGE06_GET），LEADER_SABRINA、FLAG_DEFEATED_SABRINA、FLAG_GOT_TM04_FROM_SABRINA 和 TM04x1 均已独立读档核验。实际 START/B 和 API 保存后队伍、背包、训练家战绩一致，截图已复查；不等同标题 Continue/菜单 SAVE 验收。证据：assets/recreation-mon-native-origin/story-review/m21_marsh_badge/acceptance.json。
- 最新地点修复自然领取拉普拉斯已通过：met_place=SILPH CO.、met_level=25；原作起名询问、拒绝起名后的剧情和原作领取标记正确，重复交谈无第二只，原始存档未改，两张截图已复查。证据：assets/recreation-mon-native-origin/native-natural/acceptance.json。
- 新增明确缺口：givemon 仍使用默认 Mon::new，因此自然拉普拉斯 PID=0、六项 IV=0。原作 CreateBoxMon 为随机 PID 和两次随机 IV 抽样；地点/剧情验收不能覆盖赠送属性忠实度，下一步修正此创建路径。证据：assets/recreation-mon-native-origin/gift-rng-findings.json。
- 地点修复 native 构建与 Web wasm 检查均退出 0；完整 app/data 回归已由独立 supervisor 启动，尚未据此宣称通过。正式网页未部署。

- 地点修复完整回归最终结果：app 2458 通过、0 失败、11 忽略（205.79 秒）；data 499 通过、0 失败（3.38 秒），两个 supervisor 结果均退出 0，源码哈希保持一致。assets/recreation-mon-native-origin/acceptance.json 已归档。m21b/m21c 独立读档、截图也已验收；m21c 首次审计器错误假设位于城市，被实际室内地图纠正，保留审计器失败记录。
- 脚本 givemon 随机数据修复已实现：原作低半字优先 Random32，再两次 Random 位拆分六项 IV；依据 PID 更新性质/能力/性别/异色并按随机 IV 计算满血属性。固定原作 LCG 金值测试覆盖队伍/电脑/存储全满、失败仍消耗四次抽样、异色和读档；1 项通过。正在执行剧情回归、构建及完整回归，尚未宣称自然场景新属性通过。手写赠送 fallback 的其他差异保留为待审计。
- surf-v25 从已验收原始 m21 存档私有复制继续主线，已实走 12 号道路；进程与实际加载二进制身份已记录，没有修改原始存档或接入第二调试客户端。

- 新 givemon 自然场景验收：员工原作脚本领取 LAPRAS Lv25，PID=3905698865、IV=[29,25,9,17,0,19]、nature=15、SHELL_ARMOR、female=true、非异色、HP107/107、相遇地 SILPH CO.；原作领取标记和重复交谈均正确，原始输入不变，起名问询与结束截图已复查。assets/recreation-script-gift-rng/native-natural/acceptance.json。9 项 silph/1 项 givemon 回归和 Linux 构建退出 0；最新完整 app 回归正在运行。

- givemon 修复完整 app 回归最终退出 0：2459 通过、0 失败、11 忽略（222.85 秒）；Web wasm 检查退出 0，源码哈希保持冻结。assets/recreation-script-gift-rng/acceptance.json 为该修复独立验收，不替代全游戏或所有手写赠送 fallback 的验收。
- surf-v25 未通过：Route12(9,39) 连续数百状态不前进，反复按下，无战斗、脚本或锁定。基于实际重复拒绝移动证据主动终止 driver 进程组，supervisor 记录 -15，进程已消失；这不是观测超时，也未自动重跑。完整 protocol 和失败记录保留于 surf-v25-loop-rejection.json，原始 m21 存档哈希一致。原作紧邻 (9,40) 为 Chip 渔夫 NPC；下一步核对其实际 runtime 位置/碰撞及导航重规划，不能跳过这段或用调试传送算主线完成。


### 2026-10-11 12 号道路导航拒绝定位与修复
- 前轮为实质进展：赠送属性修复已有完整回归及自然领取验收；本轮从已终止 surf-v25 的失败证据复现，未把原循环当作活跃成功。
- 新诊断自然从原 m21 私有存档走至 Route12(9,39)，采集真实 NPC/地图/截图并保存现场后主动结束；现场 Chip 位于(9,40)，视线格为(8,40)，无锁定/剧情/移动。独立方向试验：向左确实进入(8,39)，向下被身体阻挡。原作地图一致，未改碰撞或传送越过障碍。
- 确认 BFS 同时排除身体与视线时无路，但只排除视线时首步恰好穿过 Chip 身体；旧 nav_to 的丢弃 NPC 回退制造不可走路径。修复为存在调用方额外排除且无路时直接交还失败，让 road walk 正常取消避视线策略，再保留身体碰撞绕行并处理真实训练家战斗。
- 将实际现场网格/NPC精简为测试 fixture，两项新增回归验证不虚构穿身体路径及取消视线排除后的可走路径；共21项脚本测试通过，改动文件 diff --check 通过。assets/recreation-route12-navigation/cause.json。
- 新 native-fixed 独立现场重放与 surf-v26 原 m21 全段重跑已启动，各自单一控制连接/独立端口；新完整段二进制真实加载哈希归档。结果仍待实际结束和截图验收，不预先宣称卡比兽/冲浪主线通过。

- 12 号道路 native-fixed 现场重放已验收：训练家战绩100→103，3场正常战斗后抵达原作卡比兽对话站位(14,69)，未传送/修改状态/删除碰撞，截图已复查。assets/recreation-route12-navigation/native-fixed/acceptance.json。
- surf-v26 从原 m21 出发也自然生成 m22a_route12（100586字节，SHA前缀d6766fab0afe）；随后旧二进制卡比兽手写交互留下 HIDE 标记但缺原作 FLAG_WOKE_UP_ROUTE_12_SNORLAX，因此该战后状态拒收并主动停止，保留 -15 terminal 和失败记录。m22a 为干净战前输入，未采用旧战后状态重跑。
- 修复两只卡比兽实际交互优先执行原作对象脚本，保留缺语料 fallback；原作负责吹笛/曲目结束、醒来消息、cry/delay40、HIDE/SPECIAL_WILD 标记、地图 OnResume 删除和战后结果消息。仅12号道路有 native WOKE_UP 标记，16号道路原作没有对应标记。
- 新测试覆盖两道路NO/YES、延迟标记、原作脚本拥有交互、12号原作胜利消息和释放/清除特殊战斗标记，1项通过；6项静态叫声脚本回归通过，Linux构建和Web编译检查退出0。保留首次测试编译字段拼写错误及Route16唤醒标记错误假设的失败日志，未算通过。完整app回归及原m22a私有自然交互审计正在运行。assets/recreation-snorlax-original-scene/。

- 卡比兽原作交互 v1 完整回归2459通过/0失败/11忽略，但独立自然战斗拒收：正确原作旗标与战后消息已执行，卡比兽仍在当前地图。此前测试只检查重新入图后消失，不能证明实际战后清除。v1全部源码哈希、构建/回归结果、失败自然审计和日志已移入 assets/recreation-snorlax-original-scene/v1，acceptance明确拒收，未用绿色回归代替实机结论。
- 根因确认：ownerless地图即时OnResume调用 removeobject VAR_LAST_TALKED 时，script_handle只用owner/last_talked_object，忽略原作VarGet数值。现在优先解析VAR_LAST_TALKED原生编号，保留未初始化的旧fixture fallback；对象脚本明确设置的编号也优先于过期owner。
- 新回归在Route12、Route16、Mewtwo三个原作地图即时回调验证没有owner也删除正确静态对象；卡比兽胜利测试新增“换图前立即消失”。2项snorlax+1项ownerless回归通过。v2构建/完整回归运行中。surf-v27因已确认共享缺陷主动终止，保留其干净m22a，尚未从旧战后状态宣称道路开放或冲浪取得。

- 卡比兽/原生编号 v2 自然原作场景及独立私有读档现已通过：从原m22a真实输入，NO保持睡眠；YES不提前隐藏，经过原作吹笛/醒来/cry后设置HIDE/WOKE_UP/SPECIAL_WILD；正常野战及原作战后消息，当前地图立即移除，清除临时特殊战斗标记。二次读档保留原作持久标记与实体缺席，START/B及API保存队伍/背包/训练家战绩一致；原输入哈希未改，四张阶段截图已复查。assets/recreation-snorlax-original-scene/native-natural/acceptance.json。
- surf-v28使用修复后的实际二进制、从未改的v26战前m22a复制继续m22→Surf，未使用v26/v27已拒收战后状态；源码及实际/proc/exe哈希已独立归档。最后一轮完整app回归仍待结束，未提交或远端发布。

- v2完整app回归最终退出0：2460通过、0失败、11忽略，216.21秒；冻结源码哈希与manifest一致，专项2+1、native/Web构建、自然原作场景及独立读档均通过，assets/recreation-snorlax-original-scene/acceptance.json已验收。明确不替代尚在运行的m22 Surf主线或全游戏/所有平台验收。
- 六份受保护ROM/原作状态/存档输入全量哈希重新核对一致，assets/recreation-fresh-main-20261011/protected-inputs-v28.json；未提交、未部署正式网页。


### 2026-10-11 徽章计数与主线双打卡点
- m22b_snorlax 私人独立加载、原作持久旗标、五枚徽章、START/B、API save完整队伍/背包/战绩及截图已验收；源 SHA256 bc852058a3e9aab69b87d162658faaf3cc4c5a773cc500d9df9ee209fcd7d438 保持不变。assets/recreation-surf-checkpoints/m22b_snorlax/acceptance.json。
- surf-v28 已真实 terminal1（831.8秒），5场战斗/0次全队战败，尚未完成m22 Surf。Route14(13,52)实际为TWINS KIRI & JAN双打，4000次双打状态最终停choose0；喷火龙SLASH PP=0，其余三招有PP。road_flee只读battle块，误判双打为野生单打并反复A。原始失败协议/终态保留；assets/recreation-route14-double-navigation/findings.json，待精确菜单操作修复，未改PP或跳过训练家。
- 实际浏览器标题CONTINUE显示五枚徽章，SAVE面板却显示六枚：badge_count用训练家名字后缀误把BOSS_GIOVANNI算地面徽章。原作overworld.c CountBadges只查FLAG_BADGE01_GET..08_GET，已改用原生标记。新增回归覆盖火箭队两场坂木不授徽章、五/六徽章扣款3200/4000（Lv50）、原生旗标独立于战绩和钱包上限；专项1项及whiteout组11项通过，native构建/Web check退出0。完整回归与新版Web release仍运行中，尚未宣称完整验收。
- 浏览器SAVE前次停在覆盖YES/NO，未真正确认，归为审计器输入时序不足；v2证据已冻结，新版将等打印完成后再确认并实际刷新CONTINUE。正式网页未更新。

- Web release 新版构建退出0，实际服务WASM SHA256 6b60d2b35d2016777906be651f9afb6c7bac2d5949f3cb4571ff1994d49a80c8，与构建结果一致。v3首次标题仍在动画中导致按键错位进入Controls，保留并拒收审计器结果；v4等标题完成，实际CONTINUE→START/SAVE→覆盖YES→写入localStorage→浏览器刷新→真实CONTINUE回同一现场闭环通过，存档完整原生flags/party/bag/trainers/map/x/y一致，五枚徽章正确。保存变化限play_frames/game_stats/object movement/quest log snapshots；原始m22b源哈希未变。运行时异常0，3次采样60 FPS，关键截图已目视复查。assets/recreation-web-save-continue/v4-title-ready/acceptance.json；仅此私有Chromium流程验收，不扩大到音频/其他浏览器/全平台，未部署远端。

- 原生徽章计数完整app回归正常退出0：2461通过/0失败/11忽略，212.65秒；源码哈希保持冻结。专项1项、whiteout11项、native构建/Web check及实际Web SAVE/刷新CONTINUE均通过，assets/recreation-native-badge-count/acceptance.json 已验收此缺口；完整游戏目标仍未完成，14号道路双打操作修复继续待做。


### 2026-10-11 14号道路双打操作修复
- 实际双打调试观察新增当前菜单cursor/action_list、两名实际出战宝可梦完整moves/pp、当前敌方种类/HP、按原生CheckMoveLimitations得到的可用招式索引与拒绝文字页。只读观察不修改战斗状态。回归验证SLASH耗尽/CUT被Disable时只剩EMBER，以及当前伙伴被替换后不能读取场外旧ODDISH数据；1项通过。
- road_flee现在识别dbattle训练家并正常交给road_battle；后者双打逐次读取实时FIGHT/招式/目标菜单，通过方向键选择合法且有PP招式，全部不可用时返回原生FIGHT→STRUGGLE路径。新增3项Python回归，共24项通过。
- native/Web构建及完整回归已由持久supervisor启动；构建通过后同一流程自动从已验收原m22b未改私有副本续走m22→Surf。源SHA bc852058a3e9aab69b87d162658faaf3cc4c5a773cc500d9df9ee209fcd7d438，surf-v29源码副本和实际加载二进制将独立记录；没有跳过双胞胎、补PP或调试传送。自然战斗与完整Surf仍待实际完成，不提前算通过。

- native构建与Web check均退出0，实时双打数据回归1项/双打持久数据回归1项通过。v29监督器遗漏FRLG_PROFILE=dev，试图启动不存在的release文件，0.35秒terminal1且尚未创建游戏/读档；失败证据保留。仅修正启动环境后v30已真实加载原m22b，supervisor1386024/driver1386025/native1386028，实际/proc/exe SHA 5debd91fb11ea4096248cb5d739e9f81b6e829efbd5d7b2b012d137c94c03cd5；仍待道路双打和Surf实际完成。

- 新双打修复完整app回归正常退出0：2462通过/0失败/11忽略，196.37秒；所有冻结源码哈希一致。surf-v30自然TWINS KIRI & JAN双方敌HP归0、训练家战绩104→105、返回正常场景并进入Route15，全部观察全队战败回中心计数0。assets/recreation-route14-double-navigation/natural-double-result.json与verification-result.json；未把绿色回归替代完整Surf验收，后续浅红/狩猎地带仍实际运行。

- m22c_fuchsia 已自然捕获并独立私人加载验收：98377字节，SHA2563961da63999d7930869c2c4ece83fa2c1c37f3c059d2d25b5de5aa848c65149f；五枚原生徽章、卡比兽HIDE/WOKE_UP标记、钥匙/大师球/笛各1、完整队伍/背包/战绩及START/B/API save保持，全队HP满，PC门外(25,32)截图已复查，源哈希未变。assets/recreation-surf-checkpoints/v30/m22c_fuchsia/acceptance.json。双打操作与道路至浅红段验收见recreation-route14-double-navigation/acceptance.json；本次自然双打SLASH从2PP到胜利后0PP，不能声称本次自然战斗单独覆盖了0PP选招边界（该边界由专项目标测试覆盖）。surf-v30仍实际运行，Safari/Surf尚未完成。


### 2026-10-11 Safari/Surf原生标记验收续记
- 同一surf-v30进程仍实际运行，入场费28408→27908（500），球30，初始步数600且实际行走消耗，与原作safari_zone.c一致。未因观察超时重启。
- 提前只读检查发现m22最终断言仍要求woke_up_route12_snorlax旧别名，当前自然存档只有正确FLAG_WOKE_UP_ROUTE_12_SNORLAX。已将Python验收改为原作标记，24项脚本回归通过。正在运行的v30保留其已加载旧Python源码，等实际结果再决定续验，不补写别名或篡改旗帜。assets/recreation-surf-native-checkpoint-validation/findings.json。

- surf-v30最终真实terminal1：497.8秒，10场战斗/0次全队战败；已自然抵达秘密小屋并发HM03，但检查发生于领奖曲后的脚本间隙（mode=overworld、script=Attendant、locked=true），未读完ExplainSurf/setflag/release，实际先失败于FLAG_GOT_HM03，不是旧别名。干净m22d未领取存档已独立API读档/保存/截图验收，源99687字节/SHA568f243c7aab…；拒收失败终态，不从其后写旗标续跑。
- safari_hm03修复为道具到手后仍等原生领取旗标及script结束/释放；26项Python回归通过，首个新mock因漏bag字段失败已纠正，非引擎失败。Rust未改，沿用已通过2462项的native二进制。
- v31从m22d复验已读完原作领奖、设置FLAG_GOT_HM03并释放，但API Continue按原作CB2_ContinueSavedGame清Safari mode/counter，活跃游览已结束，不能以此源证明连续付费Safari流程；7.3秒真实terminal1（活跃游览断言），拒收该完整段，未篡改计数。v32改从已验收m22c付款前原存档续跑，重新自然付费/完整游览/领奖，实际进程和源码已归档。原生Continue行为不修改为保留活跃游览。

- 原作start_menu.c SetUpStartMenu_SafariZone没有SAVE，只有RETIRE/POKEDEX/POKEMON/BAG/PLAYER/OPTION/EXIT；确认活跃游览不应按普通菜单存档来续验。只读发现本 port 的StartMenu仍固定普通7行（含SAVE、无RETIRE），属于下一项界面/退场流程缺口，assets/recreation-safari-menu-audit/findings.json已记录，尚未修复或验收。

- v32真实terminal0，194.5秒自然流程（监督195.76秒），从原m22c付款前存档出发，不补旗帜/步数；500入场费、30球、600步游览，走四区域抵秘密小屋，原作祝贺/发奖/ExplainSurf全部消息执行并设置FLAG_GOT_HM03后释放，HM03x1、活跃309步、五徽章、6次Safari遭遇/0次全队战败。新m22_surf_hm 100747字节，SHA25674d9fa9713361ba2ac680d3784a2c54bbc93463643e86f183834b7b6ce930f35。
- 该新源私人独立读档、START/B、API save完整队伍/背包/战绩及原生持久剧情标记通过；再次交谈只读原ExplainSurf、不再给第二份HM03，完整HM03 is SURF.画面和小屋落点(6,6)截图均目视检查。源哈希保持不变，六份受保护输入全量哈希一致。assets/recreation-surf-native-checkpoint-validation/acceptance.json与recreation-surf-checkpoints/v32-full-text/m22_surf_hm/acceptance.json。
- 仅Python验收/领奖等待修复，26项脚本回归通过；Rust代码未改，沿用已验收2462通过/0失败/11忽略的native版本。原作Continue清Safari mode为正常行为；本流程不证明原版没有的Safari菜单SAVE。已确认的RETIRE/no-SAVE界面/退场缺口仍待修，Koga与完整游戏目标尚未完成。未提交、未远端部署。


### 2026-10-11 Safari菜单RETIRE接入
- StartMenu新增Safari档位：RETIRE/POKéDEX/POKéMON/BAG/PLAYER/OPTION/EXIT，不提供SAVE；按原生行身份映射页面及帮助文字，正常场景仍使用原有SAVE行。START依据实际Safari模式选择档位，debug只读输出当前root_items。
- extractor新增C调用入口SafariZone_EventScript_RetirePrompt，提取原作YES/NO→ExitSafariMode→warp→入口告别/移动/释放脚本闭包，无手写确认/退场替代。原地图脚本表哈希保持2bbe7310…不变。
- 专项原作NO/YES、球数/步数/场景标记清理、入口告别释放及退出后SAVE恢复1项通过；正常start_menu组6项通过，native构建与Web check退出0。首轮新测试Vars.get返回u16写成Option导致编译失败已保留compile-error-v1.log，纠正后通过。完整回归与未改原m22c自然付费/菜单取消/确认/截图审计正在运行，尚未据此宣布实机或完整菜单视觉验收。assets/recreation-safari-menu-audit/。

- 自然付费实机RETIRE复验通过：未改原m22c SHA3961da63…私人副本，500费用，Center(26,29)实际START显示Safari7行身份/无SAVE；NO保持600步/30球/地点且释放控制，YES经原作问题与告别回入口(4,3)，Safari mode/steps/balls清零、费用不再变化、无全队战败；正常START恢复SAVE。实际/proc/exe SHA059d8334199c58073cf2b41f39a85ae73cb0fe763bc21fcc4725b7cd5ca6cdb6，五张截图已复查，源哈希一致。assets/recreation-safari-menu-audit/natural/acceptance.json；仅功能/场景与基本渲染通过，不替代完整菜单几何、Safari统计窗及原ROM像素比对。完整app回归仍在运行。

- 第一次完整app回归实际2462通过/1失败/11忽略，226.81秒：唯一失败golden_traces_hold因新增st.menu.root_items只读字段，未据此算全通过。v1完整结果/源码哈希/原始smoke与sight备份保留。仅向smoke46条菜单记录插入normal root_items，逐条断言移除插入后所有原字节与值完全一致，sight0条/哈希不变，不重置帧/状态/画面基准。修正后golden专项1项通过，完整回归v2仍运行。
- soul-v33从原m22c付款前检查点续走至m23阿桔，在同一进程连走Safari→HM03→退出→Fuchsia Gym，避免API Continue清Safari造成不连续游览。源码和实际加载二进制会独立记录；当前native版本已自然RETIRE功能通过，v2完整检查只涉及只读基准扩充。未在Safari菜单保存，未补旗标/传送/跳战斗；尚待真实主线结果。

- v2完整app回归真实退出0：2463通过/0失败/11忽略，192.78秒；golden专项1项通过，原有状态/帧/画面基准字节保留，扩展只读菜单信息。专项1项、普通start_menu组6项、native/Web检查及自然RETIRE取消/确认/退场均通过，assets/recreation-safari-menu-audit/acceptance.json验收功能与原作脚本操作。全部冻结源哈希匹配，六份受保护输入哈希一致。完整菜单几何/统计窗/原ROM像素比对与Web实际退休操作仍不在此验收范围，未扩大为全游戏完成。soul-v33同一主线进程仍在从原m22c经Safari至阿桔续验；未提交、未远端部署。


### 2026-10-11 Safari菜单布局与主线现场复核
- 原作CreateStartMenuWindow按完整行数设置高度，PrintStartMenuItems无需五行滚动；本轮改为七行完整显示，窗口随行数变化。Safari START增加左上统计窗（600/600、BALLS 30），取消非原作的常驻STEPS字段；确认问题/离场画面不残留统计HUD。原作参考new_menu_helpers.c、start_menu.c、strings.c。
- 专项1项与start_menu组6项通过，native构建/Web编译退出0；完整app2463通过/0失败/11忽略，196.11秒。未改m22c私人副本自然付费、实际START/RETIRE NO与YES、原作告别和正常SAVE恢复均通过，五张截图已目视检查，冻结源码哈希匹配。assets/recreation-safari-menu-layout/acceptance.json。范围限于七行/统计窗/自然退场，尚未做原ROM逐像素比对、早期普通菜单图鉴/队伍解锁门控或Web退休实测。
- soul-v33真实terminal1，444.19秒：同进程自然取得HM03（与已验收m22 SHA74d9fa97…一致）并正常离场、球数清零，保存m23a_out；随后nav_to(25,32)在FuchsiaCity(23,21)40次重规划失败，11场遭遇/0次全队战败。阿桔尚未验收，失败源保留；已从私人m23a副本独立复现同路往返，正在调查动态地图/碰撞与寻路规则。未提交或部署。

- 浅红市导航根因已由每次BFS快照定位：可砍树(24,22)离开镜头后从原生已加载物体列表消失，nav_to忘记障碍，从树两侧来回选路。仅Python寻路改为本次行走内记住见过的cut_tree；新nav_to重新读取，砍树交互不会保留旧记忆。不改引擎碰撞、不去除树、不传送。实际地图fixture旧函数40次重规划失败、新函数到达，27项Python回归通过；现场与失败对照保留assets/recreation-fuchsia-navigation/。
- soul-v34从真实m23a_out私人副本续跑至阿桔，冻结Python/Rust/脚本数据和/proc原生二进制记录，未继承失败终态，尚待实际道馆结果。

- soul-v34实机已走过原卡点并自然到达FuchsiaCity_PokemonCenter_1F、离开中心继续城市补给；协议中原生中心观察记录与完整队伍保留，实际二进制SHA6a252536…（已通过菜单布局全量回归）。assets/recreation-fuchsia-navigation/acceptance.json验收只限导航/自然中心抵达，阿桔仍续跑中；六份受保护输入全量哈希一致。


### 2026-10-11 阿桔自然流程与早期菜单门控
- soul-v34真实terminal0：从原m23a_out私人副本自然城市治疗/补给、隐形墙迷宫、阿桔战斗/领奖，300.2秒，4场新增战斗/0次全队战败；trainers108→115（包含胜后原作set_gym_trainers），六徽章，FLAG_BADGE05_GET/FLAG_DEFEATED_KOGA/FLAG_GOT_TM06_FROM_KOGA齐全、TM06x1，Charizard53级/11HP，Safari已结束。原生运行二进制6a252536…与源码归档保持分离；最终m23_soul_badge104506字节/SHA71d040f008a6a064a1e98d34e3fe157ace6089cd37eb1f75e02dcd72d06716d4，未覆盖受保护原m23。
- m23b_kit、m23c_maze、m23_soul_badge私人独立API读档/实际START/B/API save通过，完整party/bag/defeated_trainers相等、原持久旗标保留；六张场景/菜单截图复查。阿桔再交谈只读三段原作TOXIC说明、不再战斗/发第二份TM06、金钱战绩不变且正常释放，首段完整文字截图复查。assets/recreation-koga-checkpoints/acceptance.json；API验证不冒充原版菜单SAVE/title CONTINUE，当前独立审计二进制1d5847c5含尚在全量回归的菜单门控。
- 本轮另按start_menu.c SetUpStartMenu_NormalField修早期普通菜单：FLAG_SYS_POKEDEX_GET/FLAG_SYS_POKEMON_GET控制5/6/7行，各行映射回原作动作身份、窗口高度/显示行数/绘制锁随行数变化，PLAYER/OPTION返回按当前列表定位。Safari原作固定七行保留。新专项四种旗标组合/实际PLAYER/EXIT操作与渲染通过，start_menu组7项通过，native构建/Web check退出0；完整回归运行中，旧菜单smoke基准与若干仅设置legacy got_pokedex的测试夹具已显示不符，尚未据此宣布全通过。

- 菜单门控首轮完整回归真实2443通过/21失败/11忽略，194.29秒，拒收全绿；v1源/原始基准/失败日志归档。失败为未解锁图鉴的legacy夹具、按固定七行数Down的SAVE/Party测试、旧“未解锁仍显示并拒绝图鉴”断言、PLAYER固定索引及旧smoke根列表。夹具仅在已获图鉴意图处改为native FLAG_SYS_POKEDEX_GET，不把所有game_on变成post-dex；post-starter game_on仅补其真实FLAG_SYS_POKEMON_GET。菜单实际图鉴动作也改读native旗标。
- 原始smoke79条实际重放只差46条root_items、frame43(age9)单条locked以及43条渲染哈希；仅更新前47个菜单状态值，逐条断言所有其他状态/帧/输入/事件一致，排除的历史fb基准保留，sight未改。v2编译曾因误在summary借用期间读整个self失败，错误归档并恢复无关summary调用，只在field menu借用前读取旗标；v3 golden1项、dex35项/1忽略、SAVE输入1项、party reorder1项、trainer card1项、start_menu7项通过，native/Web编译退出0，全量复验运行中。
- sea-v35从已验收真实m23_soul_badge私人副本续跑至m24_secret_key（钓竿/冲浪→Route19/20→双子岛→红莲岛宅邸）；当前源码、黄金基准与实际加载二进制独立归档。未补状态/传送/跳战斗，尚待主线结果。未提交或远端部署。

- v3原生实机另用未修改的自然m01_boot/m02_starter/m05_dex检查点私人副本，实际START/B分别显示5/6/7行，root_items与原生FLAG_SYS_POKEMON_GET/FLAG_SYS_POKEDEX_GET逐项对应，三个源SHA未变，三张完整菜单画面已复查。运行二进制d49b2a8f…，assets/recreation-start-menu-unlocks/natural/acceptance.json；此为API Continue后实际菜单，并非原ROM逐像素或Web运行验收。v3全量回归仍运行中。

- v3完整app真实退出0：2464通过/0失败/11忽略，192.62秒；所有9组结果冻结源哈希匹配，早期自然5/6/7行实机与三张截图通过。assets/recreation-start-menu-unlocks/acceptance.json验收普通菜单native解锁/行身份/变长窗口和绘制时序；Web实际运行、原ROM像素精确对照仍待验，不扩大为完整界面或全游戏完成。
- 阿桔三个检查点另在最终已通过全量回归二进制d49b2a8f…重做全部私人API load/save与START/B及重复Koga交谈断言，七张截图重新复查；原先1d5847c5审计与二进制保留v1-first-unlock-audit，最终验收不再依赖待验版本。六份受保护输入哈希一致。sea-v35同一进程仍推进冲浪/红莲岛秘密钥匙，未提交、未远端部署。


### 2026-10-11 Web菜单运行与冲浪主线续验
- 最终native解锁门控源码release Web构建成功，产物仅更新本地pkg/，未发布远端。私人Chromium上下文分别装入未修改m01_boot/m02_starter/m05_dex源，真实title CONTINUE→START显示5/6/7行→按实际SAVE行位置操作确认/覆盖→恢复场景；完整party/bag/defeated_trainers/地点坐标与源一致，两项native解锁旗标一致，GAME_STAT_SAVED_GAME各由0→1，页面错误0，各3次采样60 FPS。九张菜单/存档问题/完成场景截图已检查，served WASM与冻结构建哈希一致。
- Web三个菜单窗口对应native区域逐像素6020/7140/8260像素全部相等，总21420像素/0差异；仅证明当前native/Web菜单区域一致，不证明原ROM全部画面。assets/recreation-web-native-menus/acceptance.json。此审计未测这些新网页存档reload；狩猎区Web付费/RETIRE正在另一个私人上下文实测，未以编译通过替代运行验收。
- sea-v35仍同一主线进程：自然再次付费Safari取GOLD_TEETH并离场，Warden换HM04、取得GOOD_ROD、实际菜单教Charizard STRENGTH、商店出售TM04/TM06与购买补给；11次自然钓竿施用（含MAGIKARP Lv8、HORSEA Lv5），捕获HORSEA并实际教SURF，m24a_kit109235字节/SHAa0cea3b29c7d…；原生SURF从Route19(15,13)入水(15,14)→Route20(119,8)，m24b_sea109947字节/SHA99606772f841…，现已入SeafoamIslands_1F。
- 两个新检查点私人API load/save与实际START/B通过，HM03/HM04/GOOD_ROD原生旗标和道具、六徽章、完整party/bag/trainers保留；HORSEA确有SURF、Charizard确有STRENGTH，海上Continue保持surfing、水面头像截图正确，四张场景/菜单截图复查。assets/recreation-sea-checkpoints/m24a_kit/acceptance.json、m24b_sea/acceptance.json。未扩大为秘密钥匙/完整Seafoam或原版菜单SAVE/title CONTINUE；主线尚在运行。


### 2026-10-11 双子岛出口与20号水路入水卡点
- sea-v35实际terminal1，1330.50秒监督/1328.1秒流程，16场战斗/0次全队战败；已自然走过双子岛1F/B1F/B2F/B3F并从另一洞口抵Route20(72,15)，m24c_cave107055字节/SHA256db55c3283a09c09ae6d9af36a02cafd96d87f5c061f8d1319c6ef82ca0e4cfde。独立私人API load/save、HM/钓竿原生标记、六徽章、完整队伍/背包/战绩与实际START/B通过，两张画面已复查，assets/recreation-sea-checkpoints/m24c_cave/acceptance.json。秘密钥匙未完成。
- 主线失败于Route20(32,12)：无脚本/锁/对话，interact反复A却从未见到冲浪问题。未改m24c私人副本独立自然复现同一失败和截图。现场34高度1水→33高度3水（原作下骑乘）→32高度3陆地→31高度3水；原作冲浪需要碰撞高度不匹配，32→31可正常步行，无冲浪问题。Python寻路原先仅按水格分类提前等待对话，现改为先尝试原生步行、受阻水入口再执行原YES/NO。引擎地图/碰撞/剧情旗标不改。
- 新夹具首轮漏map字段导致KeyError，保留日志后纠正；纠正夹具对冻结旧nav明确在错误位置触发问题而失败，新版全部28项Python测试通过。assets/recreation-sea-reentry/findings.json。sea-v36从未改m24c副本自然继续至秘密钥匙，源码与实际二进制独立归档，仍待实机结果；不从失败终态补旗标或传送。
- Web狩猎区实际付费、NO保留597步/30球、YES原作告别回入口、普通SAVE恢复与实际菜单写盘已检查；完整party/bag/trainers相等、钱包27908→27408、Safari关闭/步数0/球清理。首次刷新存档原文保留，但输入失焦仍停标题，拒收CONTINUE；保留原证据，另以该真实网页SAVE私人副本重做聚焦后的SAVE/刷新/标题CONTINUE。此项仍待验收，未部署远端。

- sea-v36实际自然越过原卡点：34水面下骑乘→33/32/31高度3步行→31原EventScript_UseSurf对话→30骑乘动作完成→29海上继续；未修改运行时碰撞/地图/旗标，实际二进制仍为已全量2464通过的d49b2a8f…，冻结源码与Python28项测试一致，原m24c SHA不变。assets/recreation-sea-reentry/natural-shore-result.json验收此导航缺口；主线仍在向红莲岛续跑，不等于秘密钥匙完成。
- Web狩猎退出专项现已验收：原自然m23a私人CONTINUE、实际付款500、七行RETIRE/no-SAVE、NO保持597步/30球、YES原作告别至入口(4,3)、SAVE恢复与实际写盘；完整队伍/背包/战绩保留，球清理、Safari关闭/步数0，页面错误0。第一次未聚焦刷新拒收并保留；以该真实SAVE私人副本另做实际UI SAVE（统计1→2）→刷新后聚焦画布→真实标题CONTINUE→同入口现场→普通START，存档原文与完整队伍/背包/战绩/持久旗标一致，关键画面已复查。assets/recreation-web-safari-retire/acceptance.json与reload-focused/acceptance.json。
- Safari菜单native/Web8256绘制像素一致，四个窗口透明角按实际素材规则排除；NO前后4324统计窗像素一致。范围为私人Chromium操作和当前端间一致性，不冒充原ROM逐像素、音频或全平台验收；部分入场文字截图尚未打印完，未算完整文字页验收。未提交、未部署正式网页。

- sea-v36已自然抵CinnabarIsland，治疗/补给后m24d_cinnabar103394字节/SHA256796119b57aa7…，原生世界地图旗标设置、六徽章、Charizard54级及全队满HP，过程中0次全队战败。私人独立API load/save、实际START/B、完整队伍/背包/训练家战绩与HM/钓竿原生旗标保留通过，两张截图已复查；assets/recreation-sea-checkpoints/v36/m24d_cinnabar/acceptance.json。主线现已进入PokemonMansion_1F，秘密钥匙仍待真实完成。
- 两个狩猎Web审计进程均真实退出0；六份受保护输入再次全量哈希一致，assets/recreation-sea-reentry/protected-input-check.json。未提交、未部署远端；完整复刻目标继续。


### 2026-10-11 红莲岛秘密钥匙与菜单操作对照
- sea-v36从未改m24c私人副本自然续走实际terminal0：流程487.6秒/监督489.0秒，17场战斗/0次全队战败；红莲岛治疗/补给、宅邸楼层与三次雕像原生机关切换、地下室SECRET_KEYx1及FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY/机关/世界地图原生标记通过。最终m24_secret_key108242字节/SHA25608987afc4a10…；此为分段续验，不冒充从m23到钥匙单进程不中断流程。
- m24d_cinnabar、m24e_mansion、m24_secret_key私人独立API load/save、实际START/B、完整队伍/背包/战绩和HM/钓竿/六徽章原生标记保留，全部六张截图复查。assets/recreation-sea-reentry/m24-segment-acceptance.json及recreation-sea-checkpoints/v36/对应验收；实际运行二进制仍d49b2a8f…，不依赖本轮尚待验的菜单改动。
- 按原作Menu_MoveCursor与CB2_ReturnToFieldWithOpenMenu修正ROOT首尾循环、DEX/BAG/POKEMON退出后回各自动态原作行身份，BAG的A CANCEL采用与B相同关闭淡出。新测试覆盖5/6/7行及Safari、两方向循环、Bag的B/CANCEL和队伍/图鉴返回。旧代码新测试在UP应至EXIT处失败；首轮修后4/8失败为测试menu_cursor_to依赖旧饱和UP，已改实际读取cursor后按键；v2曾测试读取private fade_closing编译失败，保留后改用可观察fade_y/页面状态。v3 start_menu全部8项通过，全量/native/Web检查仍待结束。关闭后再打开START的原作跨菜单记忆及Fame Checker返回Bag等其他菜单缺口尚未在此修正。未提交、未部署远端。

- 菜单v3完整回归真实2465通过/0失败/11忽略，193.59秒，但实机截图从BAG/POKEMON返回ROOT后全黑，拒收该版本的视觉验收，绿测不替代画面。此前“fade_y残留只是观察器过严”的判断被截图否定；全部v3源码/结果/黑屏截图保留v3-green-but-black-return。原作FieldCB2_DrawStartMenu在黑屏下重画菜单，然后FadeTransition_FadeInOnReturnToStartMenu等待场景淡入再安装输入任务；本轮补关闭→重画→淡入→解锁顺序，PLAYER/DEX/OPTION/Bag/Party统一返回，新增直接渲染/全阶段方向键吞键回归。v4新增枚举遗漏debug和测试match编译失败、v5辅助pump_menu仅等12帧导致1失败均归档；v6增至按实际root_locked等待64帧预算，9项菜单专项通过。新的完整回归/native/Web检查仍待结束。
- Safari实机审计另在关闭菜单后600→599，但球仍30、Safari仍开、位置未变：入场后最后步动画未结束即开START，关菜单才结算那一步。新版审计先自然等待完成再取起始计数；不改引擎步数。原图及协议保留，不把此归为无球/提前退场。
- volcano-v37实际terminal1，342.5秒流程/345.27秒监督，1场训练家战斗/0次全队战败；六道题原作门旗标与门动画通过并生成m25b_quiz104648字节/SHAa8474c6fafe8…，补给重返道馆后在入口(25,22)检查镜头外BLAINE而失败。blaine_battle原本先要求camera-local npc_at再walk到领袖，现仅调换先walk后检查，不跳过行走/实体验证/战斗。旧代码新2测试失败，新版30项Python通过，真正走近后无实体仍拒绝交互。assets/recreation-blaine-approach/findings.json；自然新续跑仍待启动。未提交、未部署。

- 菜单v6完整回归真实2465通过/1失败/11忽略，208.97秒：party icon clock回归在退出Party后仅等20帧即按B关ROOT，原作返回重画/淡入尚锁定，B被正确吞掉。旧图标启动/逐帧年龄断言保持，退出前按实际root_locked等待；不是放松运行时锁。实机5/6/7及Safari所有页面返回已恢复可见，但空包“No items here”残留ROOT，另补finish_return_to_root清页面消息，新断言要求ROOT消息为空。v6原图/失败/冻结源保留v6-failure-and-message-leak，最终v7仍待全面验收。
- volcano-v38实际从未改m25b私人副本→补给/重返入口→实际走近夏伯→X_ATTACK两次/正常战斗/原领奖脚本，流程176.0秒、1场战斗/0次全队战败，通过七徽章、FLAG_DEFEATED_BLAINE/FLAG_BADGE07_GET/FLAG_GOT_TM38_FROM_BLAINE与TM38x1。最终m25_volcano_badge105008字节/SHAc2512a0970ff…；native二进制18f7ffe5…是v6，不与后续v7混同。assets/recreation-blaine-approach/natural-result.json；最终稳定构建的独立检查点及重复交谈仍待复验。未提交、未部署。

- 菜单v7全量实际2466通过/0失败/11忽略，236.35秒，黄金专项及native/Web编译均退出0。自然m01/m02/m05/Safari四档真实首尾循环、Bag的B与A CANCEL、Party/Dex返回及全部17张截图复查通过：场景恢复可见、动作行正确、无页面文字残留；Safari599步/30球在页面往返保留，原作退休流程通过。assets/recreation-start-menu-navigation/natural/acceptance.json。范围不包含重新打开START的光标记忆、Fame Checker回Bag或原ROM逐像素认证。
- 夏伯三个未改自然检查点在最终v7二进制6dacbdec…独立API load/save、START/B、六题旗标、七徽章/TM38及再次交谈通过，七张截图复查；完整party/bag/trainers保留且无重复TM38，assets/recreation-blaine-checkpoints/acceptance.json。六份受保护输入哈希一致。最新release Web实际操作审计已启动，尚未以构建代替运行验收。
- earth-v39从未改m25_volcano_badge私人副本续跑m26_earth_badge，冻结源码与实际运行二进制独立记录。沿用主线选择先回答比尔NO、前往常青道馆；一之岛首次会面稍后独立推进，并非删去岛屿剧情。未提交、未部署。

- 最新v7 release Web进程实际退出0，served WASM SHA6b1b7842…匹配冻结产物；私人m01/m02/m05标题CONTINUE→START循环EXIT→Bag/Party/Dex真实返回，源与localStorage原文不变、页面错误0、17张原始画面复查通过，FPS采样59–60。assets/recreation-start-menu-navigation/web/acceptance.json；此轮不包含SAVE/reload、Safari、Bag A CANCEL或原ROM像素认证。native与Web当前菜单操作范围合并验收，其他菜单缺口仍保留。
- earth-v39真实terminal1（87.67秒监督/86.0秒流程），0战斗/0全队战败；比尔原生11段交谈并选NO完成，随后Cinnabar(5,4)准备SURF时Python pick_field_move误进dex。旧脚本用8次UP饱和重置+固定第1行，现改读取root_items的POKéMON行并复用实际cursor/锁等待，运行时保持原作循环。新增6/7行及Safari全部20个光标/锁场景，冻结旧代码17子例失败，新版31项Python测试通过。assets/recreation-field-move-menu/findings.json。earth-v40从未改原m25副本重新自然续跑，尚未据此宣布第八徽章完成。未提交、未部署。

- earth-v40真实terminal1，86.29秒监督/84.8秒流程，0战斗/0全队战败：正确选POKéMON后，ROOT淡出/加载尚未切state，下一轮再次调用menu_cursor_to而在切至party淡入时拒绝页面变化。原协议明确fade-out→load→party/fade-in；Python pick_field_move循环新增entry/locked等待，运行时不变。新延迟切页夹具在冻结v40旧函数20子例失败，修后6/7行与Safari全部40个初始光标/锁/立即或延迟切页场景通过、31项Python回归通过。其他party_lead/钓竿/VS Seeker的旧固定ROOT选择也已定位，仍待按同一原作身份/锁规则处理，未宣称全部脚本已修。earth-v41从未改原m25副本自然续验，尚待实际冲浪/第八徽章结果。未提交、未部署。

- 选择字段技能的修正已独立原生自然实测：未改m24d_cinnabar私人副本SHA796119b5…，实际步行到Cinnabar(5,4)→START→POKéMON→第5只HORSEA→SURF→原骑乘动作落在水面(4,4)，最终surfing=true、无锁/脚本/菜单，完整party/bag/trainers保留且源哈希未变。运行二进制6dacbdec…、真实进程退出0，岸边/水上两张截图复查通过，assets/recreation-field-move-menu/natural-surf/acceptance.json；不以单点入水证明整个m26。earth-v41主线仍从原夏伯存档续跑，冻结源哈希匹配。

- earth-v41同一主线进程现已实际越过前两轮菜单失败点：Cinnabar(5,4)正确进入第5只HORSEA的SURF并落水(4,4)，随后走入Route21_South；现场(4,36)、surfing=true、无锁/脚本、训练家127。进程仍活跃，未据此算完整道路或第八徽章验收；冻结12份源码与六份受保护输入哈希均匹配，diff --check通过。

- earth-v41道路检查点m26a_viridian真实生成：103897字节/SHA256abbcff7cb9c70cd14892c1275805669e35748f3408abaf8b9eb4e9fe83a1c00e，七徽章、钱包41620、全队满HP、原生比尔Cinnabar scene=2。独立私人API load/save与实际START/B、完整party/bag/trainers、原生标记/源哈希通过，两张截图复查；assets/recreation-earth-checkpoints/m26a_viridian/acceptance.json。主线同进程已进入常青道馆遇到原生训练家，尚未算第八徽章。
- 后续Python菜单调用统一按root_items动作名选择，修party_lead、field_use_item、teach_machine、cast_rod、seeker_use的固定行/重复DOWN与入口锁等待。新增耐久test_frlg_root_actions：旧脚本120子例中95误选，新版120全部通过，合计32项Python回归通过；只验初次确认动作，不替代完整道具/垂钓/重赛实机。earth-v41仍运行启动时冻结Python副本与独立6dacbdec二进制，后续编辑不归给该次主线。
- 新版party_lead独立自然实机暴露引擎缺口：从原m24d第5只HORSEA设队首成功，但现有PartyMove用remove/insert移动全队，第二次第5只实际为PIDGEY，未恢复原队序；拒收natural-party并保留原图/协议/失败数据。原作SwitchPartyMon只交换完整两只Mon、FinishTwoMonAction保留Party页并返回源槽，旧party_reorder_moves_member测试反而断言插入/关闭。新增原作交换/中间槽不变/完整Mon数据/页面保留测试正在对旧实现复现。原作换位滑动动画与QuestLog事件也需覆盖，不能把只改队序当完整复刻。未提交、未部署。

- Party SWITCH原作行为新测试对旧实现真实失败（未选中中间槽应RATTATA却为CHARMANDER），修后1项通过：MenuAction::PartyMove改为页内request、完整两只Mon交换、不移动其他槽，保留Party页并将cursor返回源槽。旧闭页pending兼容分支也改交换，移除插入语义。全量/native/Web与新二进制自然换位正在准备/验证；未据单元通过验收整个换位。原作滑动任务时序/动画及QL_EVENT_SWITCHED_PARTY_ORDER仍待实现，assets/recreation-party-switch/findings.json。earth-v41当前仍以冻结旧稳定二进制6dacbdec运行，后续修正不归给该次主线。未提交、未部署。

- Party SWITCH修改完整app真实2466通过/0失败/11忽略，193.58秒；菜单专项/native构建/Web check全部退出0，冻结源匹配。新二进制93db4497…从未改原m24d自然两次SWITCH：HORSEA到队首、CHARIZARD换回，全部完整party/bag/trainers与原源一致，两张Party页面复查，真实进程退出0。assets/recreation-party-switch/acceptance.json仅验完整两槽交换/中间槽不变/页内源cursor和原生操作；不包含滑动动画、QL事件或Web换位实机。
- earth-v41真实terminal1：693.0秒流程、7场战斗/0全队战败，m26a道路检查点已验收；常青道馆nav_to(9,2)60次重规划后仍在(6,18)，未取得第八徽章。协议保留，旧稳定6dacbdec与启动时Python冻结源不与后续编辑混同。
- 原作TryUpdatePlayerSpinDirection保留lastSpinTile穿过普通地板，遇下一箭头改向、STOP_SPINNING才停；当前引擎普通地板就清current_push，旧测试反而断言plain floor结束。新原作右侧向上Pad测试在旧实现停(19,13)、应到原生STOP(19,3)而失败。本轮保留spin_push时的上次方向跨普通地板，原作stop/新箭头优先，专项正复验。assets/recreation-spin-carry/findings.json；实际道馆箭头导航与新版本全量仍待验，不把测试修正当主线完成。未提交、未部署。

- 箭头carry专项真实9项通过/0失败（含原作跨普通地板至STOP），native构建退出0，新增get_map只读原生behaviors层，碰撞glyph不能区分箭头/停止砖。完整app/Web检查与未改m26a私人副本自然两段箭头骑乘已启动，尚未视觉或全量验收。计划从实际native地板数据复核9,2导航卡点，不用手写普通地板假设替代原作滑行。未提交、未部署。

- 箭头carry独立自然native探针真实退出0：未改m26a私人副本→原Gym门→步行(19,15)，一次UP进入向上Pad后不再输入，跨普通地板抵原生STOP(19,3)；再一次UP进入左Pad后不再输入，跨整排地板抵STOP(11,2)。实际二进制6b626c6f…、原源SHAabbcff7c…未变、完整party/bag/trainers保持，三张截图复查；assets/recreation-spin-carry/natural/review.json。全量app仍运行，故尚未合并最终验收。原生get_map behaviors确认9,2为普通0x0，卡点不能简单归为“目标本身是箭头”；需复核旧导航绕路与移动训练家位置持久化。未宣称第八徽章完成。未提交、未部署。

- 箭头carry完整app真实2466通过/0失败/11忽略，214.49秒；native构建/Web check退出0，冻结源匹配。独立未改m26a自然两段无继续输入骑乘、完整party/bag/trainers/源哈希和三张截图通过，assets/recreation-spin-carry/acceptance.json验收保持方向/新箭头改向/STOP结束及只读behavior层，不扩为完整spin sprite/转向/帧/音频或Web实机。
- earth-v42从未改原m26a副本续验道馆→第八徽章，实际native为6b626c6f…，冻结13个生产/测试文件及driver本身；nav额外只读记录BLACK_BELT_TAKASHI实际位置，不改变按键、地图、旗标或战斗。前一轮9,2目标本身为普通地板，重新实跑确认是否为旧滑行/绕路或训练家回位问题。当前仍在运行，未宣布第八徽章通过。未提交、未部署。

- 2026-10-11：earth-v42确认旧导航在原生旋转结束后继续发送旧直线段按键，越过STOP进入另一箭头并绕圈；四项可观察回归在冻结旧frlg上全部失败，修正后36项Python测试通过。get_map新增只读forced_movement，在moving短暂为false时仍保留原生强制移动控制权；箭头目标返回实际STOP落点。viridian_pads移除“只旋转一步后步行等效”的错误假设，改等待真实原生两段旋转。
- earth-v42因上述已复现的旧脚本循环主动SIGINT结束，supervisor真实terminal：1173.289秒、driver exit1；流程1172秒、2场战斗/0全队战败。JSONDecodeError发生于取消时socket响应，不归为自然引擎错误或新卡点。2026-10-11重新检查旧native PID1612168已不存在。未获第八徽章，不采用取消后的私人状态；下一轮从未改m26a原检查点继续。
- SWITCH Quest Log原作event3先写目标species再写源species。初期“无active scene”的测试失败来自错误夹具：通关前party事件不得创建新场景，不能用它证明producer缺失。修正为已有原生arrival scene后，移除producer的基线真实失败（事件为空），恢复producer后针对性测试通过。新增原作species常量提取表388项，保留旧Unown编号空隙及EGG412，不使用转换dex的数组索引。新增蛋/DEOXYS及通关前后场景启动门控测试正在运行；本轮完整app/native/Web及自然导航尚未验收。未提交、未部署。

- 本轮native species编号锚点测试通过；party专项3项通过（含真实START/Party SWITCH写event3及蛋/DEOXYS、通关前后场景启动门控）。6074项源码/资源输入冻结后Python36项通过、native编号测试及Linux构建退出0。新native9288ce92…从未改m26a私人副本进入真实道馆，经nav_to(19,3)在STOP19,3释放控制，再nav_to箭头19,2在原生STOP11,2释放控制，未继续发送旧段按键；完整party/bag/trainers和原源SHA保持，真实进程退出0、两张停止画面已复查。assets/recreation-navigation-quest-log/natural/acceptance.json仅验导航交接/两段原生STOP，不扩为全部spin帧像素音频或第八徽章。完整app/Web仍在运行，准备earth-v43从未改m26a继续；未提交、未部署。

- 本轮导航/Quest Log冻结6074项完整验收：app真实2467通过/0失败/11忽略，194.73秒；Python36项、native编号锚点测试、Linux构建/Web check均退出0，冻结输入逐项未漂移。assets/recreation-navigation-quest-log/acceptance.json验原生强制滑行输入交接/STOP重规划、真实Party SWITCH event3生产、原作388个species编号及EGG/DEOXYS/通关前后场景门控；不扩为第八徽章、全spin动画音频帧或Web实机换位/旋转。
- earth-v43准备从未改原m26a副本续跑第八道馆，native9288ce92…，冻结6074项生产/资源输入及driver；只读nav入/出记录，不改旗标、传送或存档。原m26a SHAabbcff7c…及六份受保护输入未改。未提交、未部署。

- earth-v43自然终态失败（无取消）：295.514秒supervisor、293.9秒流程、2场战斗/0全队战败；nav_to(9,2)60次重规划后在17,3。两段新导航实际通过至STOP19,3及11,2，Takashi战后最初10,4，却在camera cull/respawn后回到模板旧座10,2，导致row2堵塞。运行native为已验9288ce92…，该运行的6074项生产输入及driver已有冻结副本，之后新增Rust测试/修正不归于此轮。driver复制时checkpoints参数仍指v42文件夹，原m26a与v41/v43准备副本哈希一致且未改；路径审计earth-v43-checkpoint-path-audit.json已记录，未产生m26b/第八徽章，不归给取消的v42。
- 原作TrainerSeeFunc_PrepareToEngage先SetTrainerMovementType，再OverrideMovementTypeForObjectEvent、OverrideTemplateCoordsForObjectEvent；当前advance_sight只朝向玩家后开战，缺模板写入。新增真实native地图加载/视线接近、当前模板坐标/方向、initialCoords不变、camera cull及respawn空出row2回归，旧实现真实失败：template10,2应10,4。现补原作开战前live固定方向/方向序列及copyable reset、同map模板坐标和movement写入，保留旧live initialCoords；target正在复验，尚未全量或自然修后验收。未提交、未部署。

- sight模板target复验：模板坐标/方向与旧live initialCoords检查已过；首个after失败来自debug teleport明确保留fixture实例（cull=false），非模板修正失败。测试补显式原生respawn_objects_for_camera(true)后真实1项通过：镜头移出释放trainer，返回用新模板10,4创建，旧座10,2空。6074项输入重新冻结准备全量/native/Web；本轮修正尚未自然重跑，不宣称第八徽章。未提交、未部署。

- TrainerSight模板修正冻结6074项完整app真实2468通过/0失败/11忽略，217.06秒；专项、Python36项、native编号、Linux构建/Web check均退出0，输入未漂移。assets/recreation-trainer-approach-template/verification.json只证明当前单元/编译验收，未冒充自然第八徽章。earth-v44从未改m26a原检查点副本/checkpoints-v44续跑，native25749119c60e…及driver冻结，观察真实camera respawn坐标和row2通路；不采用v43卡住终态。未提交、未部署。

- earth-v44已自然pass：390.1秒流程/391.690秒supervisor、driver exit0，报告3场战斗/1次全队战败；首次坂木战败后实际回宝可梦中心、恢复/重新入道馆、第二次自然胜利，不补旗标或传送。完整取得8徽章/TM26/原生胜利旗标，最终m26_earth_badge SHA4582d3c0…109080字节。首次路径抵坂木面前m26b SHA bb0a6683…108576字节，Takashi camera respawn确保持10,4、旧座10,2空。
- m26b独立APIload/save/START-B验收真实退出0、两图复查，完整party/bag/trainers保持，Takashi10,4、空座10,2以及整块template bank核对通过。audit v1使用错误trainer名COOLTRAINER_M_WARREN失败，v2误要求Continue的全部template bytes不变失败；原作LoadSaveblockObjEventScripts会刷新所有64个script word，151个差异严格仅offset16..19。v3按原始header scripts计算完整1536字节预期，任何其他模板字节改动仍失败，实际通过；不将错误夹具失败归成产品缺陷或丢弃其日志。
- --write-set在白败恢复时自然重写checkpoints-v44/m26a为61dccc79…（新等级57/金钱38236），这是恢复路段输出，不是不可变初始输入。初始实际输入仍为v41原m26a abbcff7c…103897字节，另保存earth-v44-initial-source/m26a_viridian.json及路径/哈希说明，原v41及受保护存档未改。最终第八徽章独立重载/重复奖励审计正在运行；未提交、未部署。
- 当前代码实际wasm32 release构建退出0并冻结产物；Web独立browser v3正确等待标题/过渡并跨帧按键，6图复查确认title→CONTINUE→常青field→LEFT移动→7行START→B回field，60FPS/page errors0/源及localStorage保持，assets/recreation-trainer-approach-template/web-smoke/acceptance.json。前两次过早/过短按键只得到标题/过渡黑图，均拒绝验收并保留；只有favicon404及ScriptProcessorNode弃用提示，无游戏加载异常。未扩为Web完整道馆/SAVE重载/旋转/换位或ROM逐帧像素音频认证。

- m26最终第八徽章独立审计真实退出0、三图复查通过：8徽章、Giovanni defeat/TM26/火箭队hide旗标、Route22场景3、TM26恰1，完整party/bag/trainers和原作Continue script刷新以外整块模板保持。真实再次A对話原作告别文本→Giovanni离场，没有新战斗、重复TM或金钱，源SHA4582d3c0…未改。assets/recreation-earth-checkpoints/m26_earth_badge-v44/acceptance.json；native25749119…与全部冻结6074项匹配，六份受保护输入仍原哈希。本轮训练家模板camera修正合并单元/全量/native自然路段与Web基础运行验收，仍不包含原作完整训练家准备帧/强制移动取消或sprite callback逐帧等价。第八徽章完成不代表完整复刻；继续联盟/通关后/活动剧情。未提交、未部署。

- 下一段strength-v45从已独立验收m26_earth_badge SHA4582d3c0…私人副本开始，沿原作陆路常青→尼比→月见山→华蓝→金黄→紫苑/12-15号道路→浅红，止于m27a_road自然子边界；不把这一子段算为完整m27 milestone。初始输入另冻结到strength-v45-source/initial-input.json，独立checkpoints-strength-v45；native仍为已验25749119…，生产6074项及driver冻结。不传送/补旗标或混用失败状态，后续继续Safari/warden/VS Seeker原生流程和联盟。未提交、未部署。

- strength-v45已进入月见山（实际native仍冻结25749119…）；从第八徽章自然陆路推进，后续编辑不归于该次运行。
- 原作TrainerSeeFunc_PrepareToEngage还调用CancelPlayerForcedMovement→ForcedMovement_None：仅forced flag置位时解facing lock、enableAnim、将movementDirection重置为facing，并清forced flag；不清lastSpinTile。新回归首两次误用step helper（其会drain encounter到battle）导致sight_anim前置断言失败，属于无效夹具，不当作native缺陷证明。改逐帧真实UP到视线发现后，forced/nonforced实验状态夹具在旧实现真实失败：battle已开始但forced flag仍true。现补prepare调用及end helper原作方向同步，target复验中；不是自然旋转遭遇或原作完整准备帧等价认证。未提交、未部署。

- 强制移动解除修正完整验收：app真实2469通过/0失败/11忽略，191.85秒；forced专项9项/Python36项/旧Sight camera专项/native编号/Linux构建/Web check全部退出0，6074项输入未漂移。native90ee8584…从未改m26a私人副本通过两段nav原生STOP19,3/11,2、完整party/bag/trainers/源保持、两图复查、进程退出0。assets/recreation-sight-forced-control/acceptance.json验prepare解除forced gate及结束时movementDirection同步、非forced不改锁/动画/方向，不扩为完整ROM准备帧、player heldMovement门控或自然spin sight场景。
- strength-v45自然terminal1：流程537.0秒，21场战斗/0全队战败，进入Route4后nav起点(32,4)为障碍；未抵m27a子边界，不宣称m27完成。运行native仍25749119…、后续90ee强制解除修正不归于此轮。原作MtMoon_B1F warp7→Route4 warp1坐标32,5，GetAdjustedInitialDirection遇CAVE_DOOR应南向，Task_ExitNonAnimDoor向当前朝向走一格；协议显示本轮出洞朝北，实际向北走到墙32,4。因此不是起始warp坐标错误或需要导航容许墙，而是map loader无条件保留旧朝向，缺原生到达方向调整。准备以真实两图地图/warp整流程测试复现，再补原作方向规则，不挪坐标、补旗标或跳图。未提交、未部署。

- 月见山出口地图加载修正已补原作GetAdjustedInitialDirection规则（洞口/门/箭头/楼梯/梯子/明确指定及水下转换），白败按CB2_WhiteOut明确北向。真实MtMoon_B1F warp7→Route4 warp1完整传送测试旧失败32,4/应32,6，方向修后通过；不挪warp坐标或放松导航墙碰撞。追加原InitPlayerAvatar→ObjectEventTurn精灵动画检查后，方向修正版本仍两项失败：Route4动画2/应0，白败动画2/应1。现将非connection初始动画重置移至actor.place新朝向之后，保留connection动画连续性；sprite-before.log保留真实失败。6074项输入已冻结，专项/完整app/Linux/Web检查运行中，尚未自然续跑或完整验收。未提交、未部署。

- 初始动画修后map_loader两项、月见山东出口、default_warp_exit专项/Python36/Sight模板/forced/native species/Linux构建均真实退出0；完整app与Web check仍待结束。新native5898b197481f…已冻结，strength-v46从不可变第八徽章SHA4582d3c0…副本自然续跑，初始输入独立保存strength-v46-source/initial-input.json，6074项生产输入及driver冻结。实际/proc/1727119/exe哈希与构建一致，监督1726951/driver1727014/native1727119均确认在运行，最新协议位于Route2(12,61)，尚未抵旧月见山卡点或m27a。六份受保护输入哈希一致、diff --check通过；不使用v45失败终态，不宣称完整复刻。未提交、未部署。

- warp初版全量实际2471通过/1失败/11忽略，192.09秒；失败为waterfall_continue存档夹具假定从干地enter_map后仍朝北，image1/实际0。原作GetAdjustedInitialDirection普通加载默认南向，Continue应另保留存档朝向；夹具现先断言普通加载南向，再实际转北后保存，重载仍断言北向、男/女surfer图像1及dry-map清骑乘均保持。仅测试夹具改动，v1源码/日志/binary完整保留，v2全量重新冻结运行；不改生产方向规则来迎合旧断言。strength-v46继续使用冻结v1生产构建，后续测试源码不归于该运行，尚未算自然月见山验收。未提交、未部署。

- 对照原field_fadetransition.c:SetUpWarpExitTask/Task_ExitStairs另确认目的地定向楼梯回调缺口：当前start_default_warp_exit仅门/洞/普通phase10，未派发原16帧定点偏移回收、fast原地步行与camera reset/gExitStairsMovementDisabled门控。旧stair_warp_cutscene_timeline测源侧slide，不证明目的地楼梯动画。stair-arrival-audit.json保存当前源码/原始task证据，仍待独立运行时回归及修正，不扩大本轮月见山修正验收范围。

- warp-v2完整app真实2472通过/0失败/11忽略，195.63秒；waterfall/loader/月见山/default_warp_exit/Sight/forced/Python36/native编号/Linux构建/Web check均退出0，6074项冻结输入逐项匹配。v2/verification.json记录单元与编译验收；生产代码与主线v46冻结v1一致，唯一后续差异为已保存的waterfall测试夹具。当前真实主线仍在MtMoon_B1F，不提前认定出口、m27a或完整复刻。Web本轮仅编译，不借用旧版本浏览器验收；定向楼梯到达动画缺口仍保留。未提交、未部署。

- strength-v46自然已越过月见山东出口旧卡点：protocol第3906行原wait_until(control_ready,600)返回Route4(32,6)/down/overworld，随后实际继续到32,7、32,8及东向道路，不再墙内32,4。v2/natural-moon-exit.json记录原八徽章输入/实际native哈希与协议证据；主线仍运行，尚未生成m27a，不扩为整个道路或截图认证。
- 当前v2 WASM release构建及独立Chromium运行通过：实际title→CONTINUE七徽章→常青field→LEFT→七行START→B，60FPS/page errors0/failed requests0/localStorage和源未改，六张图全部复查可见，v2/web-smoke/acceptance.json。首轮QA目录错误（index同级缺firered_web.js）导致加载404/超时，归档web-smoke-v1-missing-flat-assets，按release平铺产物后重验通过；不修改产品源或掩盖原失败。临时8092server PID1739561核对命令行后停止，旧8090保持。六份受保护输入再次全匹配；未提交、未部署，不扩为Web完整主线/SAVE重载/楼梯动画/原ROM帧像素音频认证。

- 定向楼梯到达新增真实原生砖回归，旧代码在PalletTown_PlayersHouse_1F初始偏移0,0/应8,-5真实失败。现DefaultExit分派Task_ExitStairs初始化/16帧带符号1/32像素偏移回收/fast原地步行/天气淡入门控及camera恢复；到达仅锁玩家，按原task不freeze对象。源侧advance_warp_stairs地图切换后交给目标DefaultWarpExit，不再硬编码16帧通用淡入。
- 首轮after已过第一方向，后败为夹具误认玩家家2F为0x6E（实际0x6F），日志保留；改从原生warp数据找到四种真实砖，分别玉虹公寓1F(4,2)6C、2F(4,2)6E、2F(2,2)6D、3F(2,2)6F，逐帧固定native速度(16,-10)/(17,3)/(-17,-10)/(-17,3)与对象坐标不动均通过。旧timeline硬编码目标通用16f fade而50f内要求结束，修后失败归档；改原生公寓1F→2F，保留源12/16拍断言，增加真实DefaultExit偏移8,1/fast west anim10/输入锁/终点与camera释放验证。stair-target-v3六项真实通过。完整app/native/Web检查现冻结6074项启动，尚未整体验收或独立native截图；Continue/RegionMap的禁用楼梯到达producer及源侧完整动画/camera时序仍需另核，不扩为所有楼梯流程等价。
- 主线strength-v46同一实例仍用旧已验5898b197…自然推进，最新Route13(29,9)，后续楼梯改动不归于此运行。原始生产源码与二进制已保存，不改主线旗标或传送。未提交、未部署。

- strength-v46主线真实terminal0：1234.0秒流程/1237.238秒supervisor、28场战斗/0次全队战败，最终FuchsiaCity(25,32)、Charizard58级满166HP/全队满HP、钱包43652。m27a_road104044字节/SHA1606ac6d8a4f465fb720a598ccaecd2d814ba10c8943331f71dfe74693a6a2a5；旧native1727119确认已不存在。独立accepted v2 native9b14…私人API load/save/START-B实际退出0、两图复查，八徽章/TM26/TM38/SECRET_KEY、Safari关闭、完整party/bag/trainers与64模板native script刷新以外字节保持，assets/recreation-road-checkpoints/m27a_road-v46/acceptance.json。这是自然陆路子边界，不算完整m27、联盟或通关后完成。
- 楼梯修正6074项冻结完整app真实2473通过/0失败/11忽略，193.42秒；所有专项/Python36/Linux构建/Web check退出0，输入匹配，assets/recreation-stair-arrival/verification.json。仍待独立native楼梯截图与当前Web实机、Continue/RegionMap禁用producer及完整源侧Task时序，不借旧浏览器验收扩大范围。
- 下一段strength-v47从已独立验收的m27a原私人副本→Safari原生付费/走至西区→GOLD TEETH→退出→园长交换/实际Strength推石，止于m27d_warden；初始输入另保存strength-v47-source/initial-input.json，checkpoints-strength-v47独立，6074生产项及driver冻结。准备启动新已全量通过楼梯构建，不采用失败状态、补旗标或传送；未提交、未部署。

- 楼梯独立native逐帧探针已复查21/26/34/40帧：到达偏移随淡入回收、最终公寓2F(4,2)/left、overworld/无warp。重跑记录实际/proc执行二进制SHA933fe4aee576…、exit0，native-frame-probe/acceptance.json仅验目的地渲染/控制释放。首轮--spawn仅支持screenshot，script模式仍默认6,9，属无效夹具，完整保留native-frame-probe-v1-spawn-ignored；正确实验只在独立实验地图teleport3,2准备起点，再实际RIGHT字段输入，不改主线存档。
- 探针进一步确认源侧缺口：真实RIGHT入口在f2仍kind=fade/f17切图/f40解锁，而原TryArrowWarp方向楼梯应DoStairWarp；当前try_warp_facing仍调用start_fade_warp，旧合成WarpKind::Stairs测试没有覆盖这条路径。源task原锁/等待held及bike12delay、normal原地步行、priority1/CameraObjectReset2、12帧滑动（上行y前7拍不加）、固定偏移/音乐淡出门控及SE_EXIT时机仍需补齐，不能以到达图正确声称完整stairs一致。已保存原始trace与remaining-gap证据。主线v47付费43652→43152，Safari600步/30球原生访问开始，仍运行；未提交、未部署。

- strength-v47真实terminal0：487.2秒流程/488.744秒supervisor、11场战斗/0全队战败，Safari票43652→43152/600步30球，重访西区、实际退出和回中心、园长屋实际Strength推石11,6→10,6/RARE_CANDYx1，最终m27d_warden112972字节/SHAeb37463284298ac5432f59a035922c7583d6de0a3d1ba6561261c51a6738bf22。native1754287确认已不存在。
- 重要范围更正：本轮m27a输入已含FLAG_GOT_HM04和FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH，协议首状态HM04x1/GOLD_TEETH0；safari_teeth/warden_hm04会跳过已完成剧情。因此此前“本轮取得金牙/园长交换”说明过度，不能当首次拾取/交换证明，只验重访Safari与实际Strength推石/糖果。首次剧情应检查更早证据或从更早未完成输入补验，不能删旗标重演后冒充自然主线。保存result-v1-overstated-exchange.json并更正审计scope，原数值检查未放松。
- 独立m27d私人API load/save/START-B实际退出0、完整party/bag/trainers及native模板script刷新以外整块保持，已有HM04/teeth旗标保持/GOLD_TEETH0/HM04x1/RARE_CANDYx1/Strength旗标/石头10,6通过；两张图仍待复查，暂未acceptance。source-dispatch-before.log新的真实原生RIGHT入口回归明确失败DoWarp普通fade/应DoStairWarp，此时仅新增失败回归、尚未生产修正；主线冻结旧构建不混同。未提交、未部署。

- m27d独立两图复查：实际园长屋玩家11,6/石头10,6、正常七行START，现acceptance仅验重复访问与Strength推石/糖果，不误称本轮首次金牙交换。
- 回查真实sea-v35原协议确认首次剧情已在更早自然海路准备中完成：初始无teeth/HM04旗标与道具→SafariZone_West出现GOLD_TEETHx1→FuchsiaCity_WardensHouse出现FLAG_GOT_HM04/HM04x1并消费金牙，协议无teleport/set_flag/give_item/load。earlier-first-teeth-exchange-provenance.json保存行号、状态和完整协议哈希，关联此前已验m24a_kit SHAa0cea3b2…与native d49b…。因此当前重访继承已有剧情属于正常，不能重复计首次；历史路径证明不等于最新构建首次交换/原ROM逐帧认证。未提交、未部署。

- strength-v48准备从已独立验收m27d原私人副本开始VS Seeker第一切（rounds1-7，止m27e_seeker），不是全部58轮或完整m27完成；初始输入独立保存，checkpoints-strength-v48/driver/6074输入冻结。仍使用已验生产二进制933fe4aee576…，源码相比该已验构建仅多一条已知失败的source-dispatch回归（后来test-only差异单独保存），不将这条未修回归算绿测。下一步须补全实际源侧DoStairWarp任务，不绕开失败或缩减完整复刻目标。未提交、未部署。

- 定向楼梯源侧复查更正：原ProcessPlayerFieldInput读取当前砖与帧开始朝向，方向一致才TryArrowWarp；楼梯不在IsWarpMetatileBehavior自动到达warp集合。此前相邻砖立即传送的负例沿用错误前提，保留invalid-adjacent-dispatch-test.rs；修正后的valid-trigger-before.log真实复现释放按键后踩上楼梯仍错误传送。现在楼梯从standing集合移除，专用入口移至player_step转身/迈步之前，首次转向不触发。玩家家/火箭入口旧自动传送夹具改为实际站上砖后方向输入，不改变原地图坐标。
- Task_StairWarp源侧新增原锁/冻结/camera、等待玩家held（含既有turn beat）、bike下车12帧延迟、normal原地步行/priority1/SE_EXIT、12次定点slide、上行前7拍y不加、原生PaletteFade与旧BGM停止双门控，再交给已验目的地Task_ExitStairs。after-v2七项及after-v3八项实际退出0；新四种原生公寓砖验证第7/8/12拍偏移、对象坐标不动、held等待不消费bike延迟。6074输入已冻结，完整app/Linux/Web检查正在运行，尚未整体验收或当前native画面认证。雨声停止条件/跨区域preview fade特例/Continue和RegionMap禁用producer仍待，未宣称所有楼梯帧音频等价。

- 新源侧楼梯构建独立Linux探针exit0，实际/proc二进制SHAea99904ab1cc…匹配冻结产物；私人公寓1F当前砖4,2准备后实际RIGHT18帧/释放，f2源stairs phase1等待转身、f9 slide、f21 fade、f44目的地2F、f67释放控制，终点4,2/left。15/30/50/80帧四图全部目视复查，native-frame-probe/acceptance.json只验当前砖任务与Linux渲染/控制，不扩为ROM逐帧像素音频或bike/rain/preview条件。首次CLI错误给--party传值exit2完整保留v1-invalid-cli；重跑使用正确bool参数。完整app/Web仍待结果，未提交、未部署。

- strength-v48真实terminal1：1152.8秒流程/1154.436秒supervisor，6战斗/0全队战败；native1784870确认不存在。取得VS_SEEKER检查点m27ea_item后首轮奖金47988→50076，仅2088而脚本期待3528。原vs_seeker.c Sheila原六槽为base/SKIP/SKIP/SKIP/L49，slot4要求FLAG_SYS_GAME_CLEAR，当前八徽章未通关应回落baseL29；引擎native_rematch_opponent保留该原生门控。故旧练级脚本通关前假定L49是错误，不以解锁通关后队伍或虚称奖金正确修复。finding保存原源位置/失败范围；须重做联盟前自然练级预算策略，从未改已验输入续验，不采用失败终态。
- 楼梯当前第一次全量真实2467通过/8失败/11忽略，193.54秒；8失败逐条涉及旧剧情夹具踩上方向楼梯即自动传送的预期，完整日志保留，Web job尚未执行。现仅修fixture明确在当前楼梯砖补实际方向输入，公共step仍保留释放不warp语义；新helper断言原生6C-6F，不暗中改引擎或跳图。专项与后续整体验证待结束，不宣称全绿。

- 逐条修正方向楼梯剧情夹具后，fixture-targets-v4八项实际全部exit0（百货/中心/塔/火箭/西尔佛/圣安奴/训练家塔/地下通路）。同时从原field_player_avatar.c:485-499、555-564补MOVING玩家当前楼梯碰撞PlayerFaceDirection，首次只面向楼梯留原砖，下一field frame再启动warp；入口回归已覆盖该分支。塔最后一条失败由真实随机幽灵战斗占输入，诊断明确battle=true，warp图夹具改使用真实Repel+高等级队首规避随机战斗，不清战斗或放开battle锁；所有诊断/失败日志保留。v2重新冻结6074输入并启动完整验证，先前ea999截图仅归于v1生产版本，最新collision版本仍待Linux画面复验和全量/Web结果。未提交、未部署。

- 楼梯v2完整app真实2475通过/0失败/11忽略，所有专项/Python36/native编号/Linux构建/Web check实际退出0，6074冻结输入在Python后续修改之前逐项匹配，v2/verification.json。当前Linux实际binary bd78234e03bf…独立当前砖探针exit0，15/30/50/80四图目视通过，v2/native-frame-probe/acceptance.json仅验源stairs→目的地恢复/控制释放，不扩为ROM帧像素音频及rain/preview/Continue条件。
- 重赛脚本现按原native game-clear门槛验证Sheila CLEFAIRY29/2088或CLEFAIRY49/3528，同时检查对手等级与奖金，不只降低奖金阈值。最后一切及购置前按实际队首等级>=70、背包缺口原商店价格和5000路费余量续跑合法重赛，旧58轮不再冒充准备充分；不补通关旗标。候选六项（含旧实现真实拒绝合法29/2088）及生产Python41项全部通过，assets/recreation-seeker-native-gate/production-tests.log。这仅是脚本回归，完整自然重赛/最终等级/预算/联盟仍待。
- v48在失败前自然生成的m27ea_item SHA140b19d50743ad658d21f6fa29c9c6ad4ee385a40cb3830bd7ba2c6c7e02db0e、107721字节已独立当前bd782私人API load/save和START/B实际exit0，两图复查；VS_SEEKERx1+FLAG_GOT_VS_SEEKER、八徽章、未gameclear、Safari关闭、完整party/bag/trainers/仅原64模板script刷新保持。m27ea-item-v48/acceptance.json只验物品中间边界，不认可失败后终态或重赛成功。
- strength-v49从该已验物品检查点不可变副本自然开始首7轮，实际native1824576 /proc SHA bd78234e…核对live，6076输入（含新Python回归和driver）及初始文件独立冻结，运行session85245。原六份受保护输入全匹配。当前Rust/资源仍与楼梯v2冻结完全相同，后续差异只有playthrough Python及新增测试，native-source-difference.json记录。不以启动或低等级单轮宣称全部58轮/完整m27/联盟；当前Web release构建exit0，浏览器尚待复验，未提交、未部署。

- 当前v2 Web release实际构建exit0，独立Chromium exit0；served WASM冻结哈希匹配、真实标题→CONTINUE显示8徽章→Route13→LEFT可见移动→七行START→B返回，60FPS、pageerror0/failed-request0、localStorage原文与源SHA140b19d5…保持，六图全部目视复查，v2/web-smoke/acceptance.json。范围仅本版本基本网页运行/按键，不扩为网页楼梯专项、SAVE/reload、完整主线或ROM像素音频认证。临时8092 PID1826090核对cmdline后停止；旧8090不动。未提交、未部署。

- Web临时预览服务器另有favicon.ico HTTP404（浏览器附带图标请求，console/server日志保留）；游戏JS/WASM均200，未将HTTP404混称网络requestfailed或pageerror。acceptance单独记录该图标缺失，基本运行验收范围不扩大。

- 定向楼梯/普通传送/门的WarpFadeOutScreen条件补齐原跨section洞窟预览例外：当前原元数据表28条在原BPRE ROM找到唯一0x0843e9e8/16字节记录连续表，全部mapsec/type/flag头匹配C、原graphics pointers逐条读取，20洞窟/8森林，SHA d388ad749…；新extract_map_previews.py生成并--check复验，assets/map_previews.json及data map_preview模块提供精确原区域/类型判断，访问旗标不影响该原始MapHasPreviewScreen。仅表与颜色分支，不声称预览画面/任务已完整渲染。
- before.log有效受控Task_StairWarp回归旧实现进MtMoon白色/应黑色真实失败。初after随后失败来自夹具把UndergroundPath/RocketHideout误认UNDERGROUND；原map.json明确INDOOR，保留invalid-indoor-white-fixture.rs及日志，改黑色并增加原UNDERGROUND且无preview的NavelRock白色正例，不改生产规则迎合错误夹具。当前data-preview专项1项/stair9项/source-fade1项均exit0；门/普通fade在源淡出首拍重置正确颜色，避免继承上次white出口。颜色受控目的地测试不冒充原物理楼梯连接或自然ROM像素。6078源码资源输入冻结启动完整app/Linux/Web/Python43检查，尚未整体或新native/Web画面验收。
- strength-v49自然terminal1：854.1秒流程/855.750秒supervisor、0战斗/0白败。Route13原对象4为Sheila42,7；末20状态slot4均0、仅Valerie slot6=1，旧脚本未检查目标响应，反复postbattle talk直到900次耗尽，原日志/decline-loop-finding完整保存。原driver PID在准备取消前已不存在，未发送任何信号；报告更正为自然失败，不宣称人工取消或重赛完成。之后的preview/Rust修改不归于该BD冻结运行，原完整生产源码在strength-v49-source。
- 重赛脚本现在每轮读取目标native localId4字节，拒绝响应时正常充能/使用重试，接近后再次检查响应是否已过期，然后才talk；不以aggregate rematches=51或其他NPCready代替目标、不写response/旗标/RNG。加入其他NPCready不能talk及自然decline→charge/use→accept回归，生产Python43全部通过。下一轮须从不可变已验m27ea副本自然重验，当前无活动主线实例，不采用失败终态。未提交、未部署。

- 本轮preview fade完整app真实2477通过/0失败/11忽略，194.30秒；所有13个专项/Python43/Linux构建/Web check退出0，6078输入逐项匹配，verification.json；六份受保护输入也全匹配。新native实际242c934c7af6…独立两原地图入口探针exit0：Route4(19,6)真实UP/释放→MtMoon_1F源黑色，KindleRoad(15,59)真实UP/释放→EmberSpa源白色，两组56/62/100帧六图全部复查。两个acceptance仅验本版本原warp入口颜色及目的地恢复，不声称原ROM任务/帧像素音频相等；trace仍kind door且源三阶段固定16f，洞口任务分类/原完整地图预览画面与时序需继续核对。当前Web仅编译检查，不借此前bd782浏览器结果给242构建背书。
- strength-v50从已验m27ea不可变原副本启动首7轮，当前actual/proc native1844199 SHA242c934c7af6…确认live，与冻结构建一致；6079源输入含driver独立复制，脚本新原生slot4检查/拒绝后正常充能重试自然验证仍待。它启动时全量尚在运行，现全量通过；不以启动/正单元声称首轮或全部准备完成。未提交、未部署。

- 洞口源任务分派新回归：已经朝北时原实现可正常步行进入并DoWarp（before.log为pass），错误仅在首次向北转身时，late try_interactive_warp把front MB_CAVE_DOOR0x60也当MB_WARP_DOOR0x69开门，turn-before.log对初始Down真实失败。原metatile_behavior.c:110/194及field_control_avatar.c:987-1006明确只有0x69 TryDoorWarp，0x60由完成步行的TryStartWarpEventScript→DoWarp；现front分支只保留0x69，Up/Down两种真实Route4入口回归均通过。原碰撞/坐标没改，不声称普通动画门turn-first时序或整个DoWarp已逐帧等价。
- 28条原地图预览背景已完整从同一BPRE表graphics pointers解LZ77图块/32x20图块图，48原BGR555色、palette banks13-15、原横纵翻转，导出112件（28份4bpp/tilemap/gbapal/240x160 PNG）；--check逐文件重解与原字节/PNG相等，preview-graphics-recheck.json。最初错误假定BG tilemap2048，ROM声明实际1280已更正；未把错误数据渲染进游戏。28张contact sheet及4张原尺寸样张全部目视复查可见。背景资产就绪，不声称地图名窗口/森林alpha/洞窟preview及flash-transition任务已接入运行时。
- strength-v50自然terminal1：486.3秒流程/489.265秒supervisor，0战斗/0白败；目标拒绝检查已自然读到Sheila decline并正常再充能，100步时原vs_seeker_reset_pending清理task暴露mode vs_seeker/phase4/effect3，locked字段false而导航原require mode overworld立即报错，停Route13(53,12)，slot4/全部ready已清0。原native1844199确认终态不存在，失败终态不采用；之后洞口改动不归于其冻结242构建。
- Python nav现针对原expiry phase4/effect3仅推进帧等其清理结束，再取原坐标重规划，目标已到达也必须等控制回归，不按locked=false提前发送方向。不改变清理任务/随机数/模板/旗标。新增2项在原函数真实失败，expiry-before.log；修后生产Python45全部通过（含未排队方向/已到目标）。真实清理时钟及续重赛仍待重新自然验证，不能只凭fake时钟单元认定引擎task必结束。
- 当前6190源码资源输入重新冻结，洞口专项/完整app/Linux/Web/Python45检查启动。下一轮需从已验不可变m27ea输入重跑，不采用v50终态。未提交、未部署。

- 洞口本轮全量初次真实2477通过/1失败/11忽略，唯一DottedHole夹具原来只按一帧UP并假定front cave瞬间开门。现仅改测试为持续实际方向输入走上原0x60入口24,24，并断言Fade/DoWarp；CUT动画、蓝宝石盗取和仓库剧情检查保留，专项exit0。v2冻结6190输入，较v1只变game.rs测试，完整验证运行中。
- 最新a805构建独立Route4及KindleRoad原入口探针exit0，f24在真实入口格启动Fade，30/37/80帧六图全部目视复查，两个acceptance仅验私人准备的原warp事件/源黑白淡出/目的地恢复，完整preview场景和ROM逐帧像素音频未验。VS Seeker私人自然100步充能/expiry探针exit0，protocol仅press/press_sequence/step_frames/capture_frame，最终overworld/vss100/ready全清/任务结束；ready-again图复查、acceptance记录，不扩大为主线首7轮。新v51从原已验m27ea副本准备，尚未启动。不提交、不部署。

- 洞口v2完整app真实2478通过/0失败/11忽略，205.98秒；14项专项/Python45/Linux构建/Web check全部exit0，6190冻结输入与六份受保护输入均匹配，v2/verification.json。v1→v2只有DottedHole测试修改；新native SHA47032e9e0c3e…与a805先前探针为不同构建，画面证明仍限定原a805，不冒充当前Web浏览器验收或ROM时序像素音频认证。
- strength-v51从原不可变已验m27ea_item副本启动首7轮，6191输入（含driver）及全部源文件独立冻结；native1898259实际/proc SHA47032e9e0c3e…匹配完整验证产物并确认live，supervisor session90335。自然补PP/充能/decline重试/expiry等待与后续战斗仍在运行，不采用v50失败终态，不以启动宣称练级完成。未提交、未部署。

- 原预览raw背景现接入Rust MapPreviewGraphics/pixel_rgb555，28份原4bpp/32x20tilemap/48色gbapal静态嵌入、原13-15bank/翻转/5bit颜色零保留；独立example输出28张RGBA，逐像素比对ROM解码PNG共1075200像素完全一致，recreation-preview-rust-graphics/verification.json。data专项/Web check通过；仍未接入名称窗口/preview任务与flash转场，不扩为运行时屏幕完成。与v51冻结源仅新data接口差异单独记录，不归于仍跑旧47032实例。
- v51自然续跑经过Saffron护士后仍STRENGTH PP0，protocol证明初始队伍全HP满，原nurse_heal按HP满提前结束首循环，再在YES/NO把cursor0改1选NO。这是脚本治疗认证错误，未改原HealPlayerParty。新增3项护士回归，旧实现2失败/1通过；改为必须实际接受YES再跑完整护士脚本/释放控制，并在末尾检查HP和respawn，Python48通过。当前v51仍按冻结旧脚本运行，其结果不归于该修正，不中途篡改运行输入或把旧结果当新验证。独立真实护士PP续验待做。未提交、未部署。

- 新护士最终逻辑补显式script/locked释放断言，Python48再验通过；独立47032 Linux护士探针exit0：未改原m27ea副本，唯一warp API仅准备Saffron护士柜台，实际YES/剧情输入将满HP队首PP[0,8,10,34]恢复[15,30,10,35]，脚本/锁均清、overworld；前后两图目视复查，recreation-nurse-full-hp/native/acceptance.json仅认证私人柜台治疗，不冒充自然道路pitstop。原输入SHA不变。
- 当前v51冻结旧护士脚本的首场自然Sheila重赛已支付2088，47988→50076，leadL59/fullHP；它已跨自然拒绝后再充能，首7轮仍运行中。后续新护士/data源改动只归之后构建和独立探针，不能回溯给v51；原v51不作为新护士主线验收。未提交、未部署。

- 原preview地图名窗口现以FONT_NORMAL/13x2 tiles/(0,0)/palette14原索引1,4,3填充及中心x/y2组成RGB555图像；28张原背景+名称contact sheet全部目视复查，真实名称包括MT. MOON/各Chamber等，不使用HUD内部地图名。原palette14的RED索引4实际黑色，保持原色。洞窟flash graphics在BPRE唯一地址tiles138369604/tilemap138369124/gradient138369092逐字节匹配原32x64 indexedPNG、2048 tilemap、16灰阶；原white/black调色板同步导出，extract_cave_transition.py --check复验通过。
- cave-preview首版接入Door/Fade/Stairs跨原section洞窟候选、预进入地图前读取visited旗标120/40、held B仅停留阶段跳过、原flash palette count0..14及alpha16..0，最后交给默认目标入场。数据同步载入，原DMA/VBlank/音频/其他入口/森林task/QL播放仍待专项；不宣称全转场完成。native579ac2ac…三原入口/held-B探针exit0，预览/白出/原灰阶矩形/黑收/目的地及Spa九图全部目视验收，仅本构建scope。首版12项任务通过，全量session6841终态143且无final summary/result，compiler/test进程确认不存在，不算全量通过，Web job未跑。
- 继续核对fldeff_flash.c:194发现CB2_ChangeMapMain在RunTasks后还UpdatePaletteFade，首版case3/5仅一次调用，漏外层。新clock-before回归真实left16/right14失败；已补外层逐帧更新并冻结v2共6199输入，重新开始完整验证。v1画面仅归其旧时钟，不用它给v2背书；原资料名/hold/B测试通过也不扩大为ROM帧像素音频认证。当前v51旧47032主线已自然完成四场2088重赛、purse56340，首7轮仍运行，新preview/护士代码不归于它。未提交、未部署。

- preview v2 cave专项12通过/1失败，失败只在新clock夹具误以负delay=-1仍delta2而写14；原palette.c:162明确delta2+abs(-1)=3，当前正确双更新后的BG为13。保留clock-before旧16/误14日志及v2误14失败，不能把该错误预期当原作golden；现只改测试为原3步期望13，生产双更新不改，v3重新冻结6199输入启动验证session待记录。v51目前已自然六场2088，purse60516，仍冻结旧代码续跑。未提交、未部署。

- preview v3修正原delta3测试后洞窟13项全过，其余数据/楼梯/loader/warp/Python48/sight/forced/native-ID/Linux构建均exit0；全量运行session24298，最新native三探针启动（结果待核对），此前579ac单更新图不能替代新构建。v51当前native1898259实际47032保持live，后续改动逐文件difference单独记录，首7轮仍未认证。未提交、未部署。

- cave preview v3完整app真实2482通过/0失败/11忽略，14项任务全部exit0（Python48/Linux/Web check），6199冻结输入与六份受保护输入均匹配，v3/verification.json。新native实际d26dfeff38c6…三探针exit0，九图全部目视复查；MtMoon first preview f40初始化、f52停留、f173白出、f181灰阶flash、f207默认入场/f231释放，held-B f111释放，Spa不preview/f64释放。当前验收仅原map入口/数据/源码任务分支与此版本实际Linux画面，不是原ROM帧像素音频等价、硬件DMA/VBlank、完整森林/其他loader及当前浏览器认证。未提交、未部署。

- v51首七轮自然流程报告pass，1875.3秒，7战斗/0全队战败，最后Sheila paid2088后leadL60/HP172，purse62604，已自然捕获m27e_seeker 108707 bytes/SHA3e3ff2363ad35a3302ecf515715005d6fd1ddf797991608d15560c63313db0ad。协议仅press/press_sequence/step_frames/wait_until/save，无warp/flag/item/RNG/load写入。外层session90335最终143，supervisor terminal JSON缺失；native/driver/supervisor均确认不存在，因此不声称supervisor exit0，flow报告和自然落盘仍按实际记录。
- m27e checkpoint在最新冻结d26 preview v3独立API加载/START-B/保存实际exit0，全party/bag/defeated_trainers逐字段一致、原64槽template脚本刷新符合、8徽章/VS_SEEKER1/无GAME_CLEAR/资金62604/L60、原输入SHA不变；loaded/menu两图目视复查，recreation-road-checkpoints/m27e-seeker-v51/acceptance.json仅首七轮检查点。原路线护士代码仍是v51旧版，不冒充新护士自然pitstop或最终联盟准备。当前无活动主线实例，下一段必须采用已验不可变检查点副本。未提交、未部署。

- Task_RunMapPreviewScreenForest已接入跨原section/原type1的普通门/DoWarp/楼梯目的地入场，与DefaultExit并行；按入场前旗标首次120/重访40，等待weatherReady并调用原map music阶段，alpha按background++/preview--/休一帧三循环，RGB555系数和饱和截断，47帧抵达0/16后清BG/卸载，DefaultExit ready增加ForestTask已销毁条件，森林窗口代替普通map popup。B不传入该任务，不偷用洞窟跳过。forest专项6项及cave等/Python48/native构建已通过；6199源冻结，全量/Web等待session40248。
- 最新native实际a4acd244806f…ViridianForest原南入口UP/释放、全程held B版本及无preview Spa三探针exit0，九图全部目视复查；两森林task逐帧phase/timer/alpha完全相同，f40开始/f63停留/f184alpha/f231清理/f233释放，held B不能跳过。仅本版本原地图事件准备的私人实验/源码分支/画面；不同门/楼梯并行时序、硬件DMA/VBlank、原ROM逐帧/像素/音频和网页实机仍未认证。下一v52第8-14轮已从独立验收m27e的不可变副本准备6200输入，尚未启动，等完整验证。未提交、未部署。

- forest preview完整app真实2485通过/0失败/11忽略（196.01秒），全部15项任务exit0、Python48、Linux构建/Web check；6199冻结源与六份受保护输入均匹配，recreation-forest-preview-runtime/verification.json。新v52从已验m27e不可变副本启动8-14轮，6200输入/全部源及driver独立冻结；native1974326实际/proc SHAa4acd244806f…匹配验收构建并确认live。为独立观察长任务，supervisor1974319/driver1974320通过nohup/setsid运行，启动命令已正常exit0，不依赖旧session90335；尚未完成新段/新护士自然路线验证，不采用任何失败终态。未提交、未部署。

- v52第8–14轮自然续跑终态exit0，1942.67秒、7战斗/0全队战败，m27e_seeker2 SHA ae936ba15a4c772c9ffdedd372c3c024bbacd250317272dccc0d1364a8a1c5d9，Route13资金77220/喷火龙L60。独立a4acd244…实例API加载/START-B/保存通过，队伍/背包/训练师完整一致、64槽模板仅原Continue脚本刷新，loaded/menu两图目视验收；recreation-road-checkpoints/m27e-seeker2-v52/acceptance.json。自然Saffron护士观察满HP172的STRENGTH PP7→15，新治疗逻辑已在道路实跑恢复PP。第15–21轮v53从不可变已验副本启动，6200输入独立冻结，不能把正在运行段计作完成。
- Web debug构建通过，但make serve因8080已有用户地图编辑器而绑定失败；独立临时8082的debug探针43 FPS，alpha命名截图实际仍全预览，不认证渐隐截图。随后release build exit0，重新服务release JS/WASM并验SHA；release实跑60 FPS，无pageerror/requestfailed、私人localStorage输入未改，八图全部目视验收，alpha图确实同时含森林预览与目的地图。recreation-forest-preview-runtime/web-forest-release/acceptance.json仅认证私人原入口CONTINUE/UP/held-B/菜单浏览器流程，不扩成原ROM帧像素音频或Web SAVE/reload。favicon404/ScriptProcessorNode弃用警告单列；仅停止自己临时8082，用户8080及旧8090保留。未提交、未部署。

- 原TryDoMapTransition在洞窟预览优先条件之后，外部8类mapType→UNDERGROUND必须调用FlashTransition_Enter；此前Spa直接DefaultExit缺失该动画。现新增独立FlashEnterTask，保留Enter_0一帧任务切换、Enter_1原图块/调色板、Enter_2 count0,2..14 palette切片、Enter_3 alpha16..0及零帧才恢复FieldCB；无B/120或40预览停留。Door/Fade/Stairs目标统一选择，洞窟preview仍优先；共享原RGB555灰阶绘制，不替换成自造图片。source模块与game差异仅归新构建，v53仍运行冻结a4acd244…，later-source-difference.json列明2份源变化。
- generic flash v1专项3通过，全量2488通过/0失败/11忽略、7任务exit0；复核CB2_DoChangeMap的PLTT+2清空和WarpFadeOutScreen白出后，补Enter_0/初始化前保留白backdrop。新像素测试v2误断言黑bank0立即有黑像素、v3误断言首palette0写立即改变可见像素；均保留失败log。实际原图块使用bank14，index0不代表可见改变，已修正测试预期而不改原palette序列；最终v4专项4/cave/forest/warp/Linux构建通过。完整v4外层session18071终态143、无final summary，verify/cargo/test均确认不存在，不能算全量通过；只补跑full-app/Web check，nohup/setsid监督记录actual child PID和终态，尚待结果。
- v4 actual/proc binary SHA425c6e1d3055098687e2b0b1650e4d0846af162263c5d7273ea63afee3582ecb，原KindleRoad入口实际UP/release、持续B、MtMoon预览优先三个私人探针均exit0，九图全部目视验收；Spa f40初始flash/f51 alpha/f68DefaultExit/f92释放，同绝对帧normal/held-B任务与warp在149共同帧一致。recreation-generic-flash-enter/v4各acceptance.json仅原入口/源码分支/当前Linux画面，不扩为自然主线、原ROM逐帧像素音频、硬件DMA/VBlank、FlashExit/其他loader或新Web实机。六份受保护输入未改。目视还确认普通地图条仍显示内部名（Spa长串、MT MOON 1F），需按原map_name_popup.c GetMapName(regionMapSectionId)修复，不把当前地图条算完整还原。未提交、未部署。

- 补跑监督脚本首次因QA脚本单行with展开缩进错误未启动（retry-launch-syntax-failure.log保留）；修正并compile验证后以Popen(start_new_session=True)真正分离启动。supervisor2044211/cargo2044224实际/proc存在，full-app-retry.log正在输出测试；不是依据启动意图认定运行。尚无终态，不认证全量。

- generic flash v4分离监督补跑正常终态exit0：full app实际2489通过/0失败/11忽略（224.21秒），Web check exit0，连同已过专项/cave/forest/warp/Linux共7任务、6199源hash匹配；recreation-generic-flash-enter/v4/verification.json。此前中断143与监督脚本首次缩进失败日志保留，不用旧v1或缺汇总结果代替新全量。
- 地图名称条改为原GetMapName(regionMapSectionId,0)+signed floorNum：EmberSpa为EMBER SPA、MtMoon各层均MT. MOON（原floorNum0），Silph明确1–11F、RocketHideout B1–B4F，Celadon百货屋顶为CELADON CITY ROOFTOP；窗口按原floor0/普通floor/127屋顶分别112/152/176px，正常字体原宽度居中。不由内部文件名推断楼层。ROM唯一gMapGroups 0x083526A8沿43组遍历425个完整28-byte地图头，所有layout指针及12-byte尾部与原数据一致、其中21个非零signed楼层；verify_map_popup_headers_rom.py同时核对index与meta，ROM SHA1不变。
- converter convert_map/write_index现在导出floor_number；425份meta补原楼层及旧缺失allow_escaping字段，全部来自已ROM匹配原地图头。metadata-differences.json证明除此两字段未动；runtime index旧字段值逐项不变，仅加floor_number。实际converter write_index重导出425行语义/最终字节一致，converter-check/verification.json。现有GameMap缓存附加signed floor字节，不改变地图音乐/权限等既有接口。
- 最新6201源冻结、全hash及六份受保护输入匹配；三项banner专项（含425名称适配原宽度）/ROM头校验/Linux build/full app/Web check全部exit0，完整app实际2491通过/0失败/11忽略（196.70秒），recreation-map-name-popup/verification.json。实际/proc native SHA56a3a0279dcbbee345080dfa5384b9cb5374bdb6049c95e97df94fa461c50521，原Spa/MtMoon/西尔佛楼梯/百货屋顶楼梯/火箭基地地下楼梯五私人入口通过真实held方向，八图全部目视验收：正确名字、楼层及扩宽窗口。仅当前原头数据/源码条件/私人原入口画面，不扩为425张逐图渲染、原ROM逐帧像素音频、完整Popup DMA/reshow/QL时序、新Web浏览器认证或自然道路存档。
- v53仍实际supervisor2021361/driver2021362/native2021365 live，冻结a4acd244构建；已自然第15–18场支付2088四次，资金85572、队首L60；第19场一次自然拒绝后充能重试，15–21段尚未结束。后续popup源差异429个已另存strength-v53-popup-source-difference.json，不回溯归属当前旧实例。联盟、通关后/活动、FlashExit等未完成；未提交、未部署。

- 原Task_FlashTransition_Exit_0..4现接入Door/Fade/Stairs统一目的地选择：洞窟preview优先后，UNDERGROUND→原8外部type走Exit任务；Enter任务保持，U→U无泛用flash。Exit初始保留TO_BLACK backdrop、原tile/14bank、palette[8..15]8色、EVA逐写0..17（硬件实际clamp16，但不省略17帧）、8次递减长度palette片段、bank0变白、8-count hold至下一零检查帧才返FieldCB。共享RGB555渲染补目标backdrop16系数及31饱和；black目标时原Cave/Enter像素算法不变。森林候选预入场保存，但只在DefaultExit开始推进，防CB2_ChangeMap期间提前启动Field case12；该延迟夹具是源码条件组合，不冒充原作真实U→forest事件。
- 首次专项编译仅新增测试把legacy fade_color tuple误写FadeColor enum而失败，target-tests.log保留；修正测试为(1,1,1)，生产时序不改。四项Exit专项（原Spa出口/B输入锁、17帧系数/片段/白hold、8种反向type表、pending forest门控）通过。最终6201输入全部冻结/hash及六份受保护输入匹配，八任务flash/cave/forest/defaultWarp/MtMoon/Linux/full app/Web check均exit0，完整app实际2495通过/0失败/11忽略（197.58秒），recreation-generic-flash-exit/verification.json。
- actual/proc native SHA f5a62ce27b38b5e7acc191ecd11052f3092235d4c3e91bdd5c00b4b163db3df0：原Spa出口DOWN/持续B、MtMoon东口UP、MtMoon U→U及Spa入口五私人原事件探针exit0，13图全部目视复查。Spa原起步更早，flash f32初始化/f52palette/f61白hold/f70Default/f110释放；东口f40/f60/f69/f78/f118释放，不能硬套同一绝对帧。normal/heldB在159共同绝对帧flash+warp状态完全相同；U→U全程无flash。scope仅此源码分支及当前原入口实验，不是原ROM逐帧/像素/音频或hardware DMA/VBlank，也未覆盖Fall/Escalator/Continue/QL等所有loader或新Web runtime。
- v53自然15–21轮完整终态exit0（1978.72秒）、7战斗/0全队战败，m27e_seeker3 108696bytes/SHA52503c14f4c4a65a1ef59dc703a3f3e59045fab55a6134ccc409cb7097e8e6d4，Route13(41,7)、资金91836、喷火龙L61/HP171/174。自然协议step_frames6632/press4478/press_sequence723/wait_until112/save1，无warp/flag/item/RNG/load调试写入；strength-v53-protocol-audit.json。独立已验popup56a3构建API加载/START-B/保存正常exit0，队伍/背包/训练师完全保留、64槽template仅原脚本刷新、八徽章/noGAME_CLEAR等通过；loaded/menu两图目视验收，recreation-road-checkpoints/m27e-seeker3-v53/acceptance.json，不扩为联盟准备完成或原title SAVE/CONTINUE。
- v54从已验m27e_seeker3不可变副本启动22–28轮，6202源/driver完整独立冻结，supervisor2078687/driver2078689/native2078699 actual/proc f5a62ce…确认live，strength-v54-live-start.json。当前段尚未结束；联盟、冠军、通关后与活动全验证及上述loader/原帧像素音频仍待。未提交、未部署。

- 森林原Task_RunMapPreviewScreenForest case1会独立调用FadeInFromBlack，原实现只继承DefaultExit fade；现在优先级0森林phase1在Exit任务推进前重置Black/delay0，并设置天气palette state1。实际红测试before.log证明继承White/delay3夹具失败，修复后森林9项专项通过；这是源码条件夹具，不冒充原真实White→forest入口。6201源输入hash匹配、六份受保护输入不变，forest/flash/cave/defaultWarp/Linux/full-app/Web check七任务均exit0，实际2497通过/0失败/11忽略（197.26秒）。recreation-forest-fade-restart/verification.json；actual/proc native 0a2908e5fdb7211328140de82ed17948b05700ba2955acd146b49a2bf33083ab。
- 当前Linux原SouthEntrance UP/release、持续B及Spa非预览三个私人探针exit0，九张关键图实际目视复查，森林名称/完整图/混合/最终恢复正常；normal与heldB在319共同绝对帧任务+warp一致。当前森林phase0 f40/phase1 f41/phase2 f42/phase3 f64/phase4 f185/phase5 f232/卸载f233/释放f234。此验收不等于原ROM逐帧或新Web浏览器验收。
- 新增独立mGBA原ROM森林实验：原ROM/state复制到rom-lab，在Pallet实际门运动期间只写私有pending warp destination以准备Route2_SouthEntrance(7,2)，随后实际UP/release进入森林；不写flag/item/RNG/task数据，不修改原输入、不归属自然主线。原任务地址0x03005108/callback0x080F83D1被只读捕获；step102 phase0、104 phase1、105 phase2、121 phase3、242 phase4、289 phase5、290销毁。38,400像素完整预览（含名称）RGB555全部与当前native一致；原step103–122的20张淡入图按原signed BlendPalette公式逐像素匹配，系数16→0每帧一步。持续B step30–280的第二次原ROM捕获400帧task/map/position/BLDALPHA全相同。rom-lab/acceptance.json、fade-pixel-oracle.json、held-b-comparison.json及evidence-manifest.json保留实际证据。
- 原ROM对照同时证明当前保真仍不完整：WEATHER_SHADE phase2等待原16帧、当前22帧；原FadeInScreen_RainShowShade按天气counter逐帧16步，不等待普通PaletteFade finishing tail，下一步须移植正确天气淡入路径而非缩短全局fade常量。原DMA phase0占2帧、同步资源桥1帧；原phase5 data[1]为2而当前debug timer0（另存cycle）。121帧严格停留与47帧全部alpha对逐项一致；原loader起步绝对帧不同，不能认定整体逐帧通过。联盟、冠军、通关后/活动、其他loader/Popup/weather gamma完整路径、音频/Web/所有平台仍待；未提交、未部署。

- 原ROM森林天气差异已修正：DefaultWarpExit及森林phase1现在按原地图头weather选择独立WeatherFadeIn计数。rain/snow/shade/drought原fadeScreenCounter16步，不等待普通PaletteFade尾帧且忽略door delay；horizontal fog保留额外一零检查调用，普通天气仍走原调色板路径。这里只接入本阶段DefaultExit/森林回调，其他FadeScreen/script/loader及天气渲染不扩为完成。新增真实Route2入口回归红测试before.log第1帧0.875 vs原0.9375失败；修复后phase2严格16帧、系数16..0，森林10项专项全部通过。Forest data[1]直接承担3-step alpha cycle，phase5 timer现在原值2，去掉旧隐藏cycle导致的诊断差异。
- maps/index425行新增weather，GameMap缓存读取原weather字串，converter write_index导出同字段；实际执行converter函数重导出，所有旧字段逐项不变。原完整28-byte map header验证器额外直接读+0x16 weather，425个ROM/meta/index天气字节完全匹配。6201构建输入hash及六份受保护输入全部匹配，weather头/天气clock/forest/flash/cave/defaultWarp/Linux/full-app/Web check九任务均exit0，完整2499通过/0失败/11忽略（201.25秒）；recreation-forest-weather-fade/verification.json。actual/proc native SHA95258398738222d6a26c7c475f8a3422ca8271915ea82dcf868f833441e8daf2，五私人原入口（常磐森林/持续B/Spa/树果森林/标记树林）exit0，15张关键画面实际目视验收。
- 新原ROM树果森林与标记树林实验分别准备BondBridge(12,7)/GreenPath(63,11)，只私有pending destination写入，原入口真实UP进入；最初UP18帧到达arrow但未触发原warp的实验完整保留，后续独立arrow-held实验UP40进入成功，不冒充最初捕获成功，也不把port UP18可触发行为当原输入时序一致。常磐/树果WEATHER_SHADE phase2原与当前都16帧，标记树林WEATHER_NONE均22帧。按phase2起点对齐，17+17+23共57张fade截图、每张38400像素RGB555逐像素全一致；三处严格121帧hold/47帧混合及141组alpha+timer逐项一致，phase5 timer2及下一帧销毁均匹配；normal/heldB在319共同绝对帧任务+warp一致。audit.py实际重读截图/trace/源hash执行通过，不能用相对对齐结果冒充绝对warp/loader帧一致。
- 当前保真剩余证据：原DMA phase0两帧、同步桥一帧；原arrow warp输入继续按UP的处理尚与port不同；最终场景原ROM shade比port暗，field-comparison-contact.png实际目视对照且field-pixel-differences.json记录三场完整画面差异。下一步须按原BG/OBJ bank gamma类型补天气色彩变换，保留预览/UI GAMMA_NONE，不用统一画面压暗代替原规则；普通场景仍有tile/sprite动画与未对齐NPC RNG等差异，不认证混合阶段逐像素一致。当前Web只编译验证，无新浏览器实机；联盟/冠军/通关后/活动与全平台交付仍待。v54旧f5a62ce实例实际live，已6次自然支付、资金104364/L61，最后一场自然拒绝后充能重试；本段尚无新checkpoint/终态。七份新源差异独立记录live-main-source-differences.json，不回溯归属旧实例。未提交、未部署。

- 天气正gamma按原BG/OBJ palette bank类型接入实际地图tile、门动画和对象绘制；新增field_weather模块及六份原ROM调色板夹具。保留UI/preview与原ALT前三级，天气slot12与preserved palette区别处理；当前只以地图头weather为目标，脚本动态天气、negative drought、fog及全部反射/天气对象路径尚未完成。真实森林tile红测试先证明颜色[115,205,164]与原[90,165,132]不符；首次新增测试编译类型错误保留before-compile-error.log，修正后专项通过。6209生产输入冻结/hash与六份受保护输入匹配，10检查任务全部exit0，完整app 2502通过/0失败/11忽略，recreation-field-weather-gamma/verification.json，Linux binary SHA50f20839b9d7035cb25c12b811e0c98e3a6e3d946316d41965a6142ac288249b。
- 原ROM只读unfaded/faded/hardware palette对照1536个RGB555颜色全部匹配。五私人原入口native探针exit0，15图实际目视检查；常磐/树果森林各38400像素完整最终场景0差异，标记树林仍4295差异，不扩为全地图完成。57预览fade图、141组timer/alpha继续匹配。混合阶段94帧独立模型校验分别证明port匹配5bit模型、mGBA 0.10.3 RGB888构建匹配8bit模型；保留官方源码与commit，不将两个模型分别通过冒充双方直接像素一致或物理硬件认证。原DMA phase0两帧 vs同步资源桥一帧、arrow入口继续UP、绝对loader/音频时序仍待。
- 当前冻结gamma源独立Web release build及wasm-bindgen均exit0；原入口私人存档浏览器实机验证Title/CONTINUE/UP进入森林/持续B/真实混合/最终场景/START-B，八图实际目视验收，60FPS、无page errors/failed requests、localStorage未变。recreation-field-weather-gamma/web-forest-release/acceptance.json；不扩为Web SAVE/reload、自然主线、所有地图或原ROM像素音频时序。仅自有8082服务器已停止，未触碰8080/8090；正式网页未部署。
- v54自然再战22–28轮终态exit0，7战/0全队战败，m27e_seeker4 SHA4a7db5230f52d22658def075d86342d0bf145369861ec14f1494d9960a73100d，喷火龙L61、资金106452；独立存档加载/菜单/保存及数据保留通过，两图目视验收。v55自然29–35轮终态exit0，7战/0全队战败，m27e_seeker5 SHA2d714c8b065d16426e5217f22ef3432263545534040f9e61c8f20bc30b7f9cd7，Route13(41,7)、喷火龙L62、资金121068。协议仅自然/read/save，无flag/item/RNG/warp/load调试写入；最新gamma独立加载/START-B/私人保存检查队伍背包训练师完整保留、64模板仅脚本地址刷新，loaded/menu两图实际复查，recreation-road-checkpoints/m27e-seeker5-v55/acceptance.json。此主线仍由旧weather-fade构建产生，不归属后来的gamma实现。
- v56从该已验存档不可变副本启动自然36–42轮，6210输入（6209生产源+driver）完整独立冻结；supervisor2179486/driver2179487/native2179494以/proc确认当前gamma SHA50f20839…live，strength-v56-live-start.json。本段尚无终态；L62/资金121068不足既定联盟准备门槛，联盟/冠军/七岛通关后/活动、完整天气/动画/音频和全部平台仍待。未提交、未部署。

- 标记树林最终画面4295差异已定位并修复：GameMap::from_files将初始border_w/h写死2x2，而原layout是3x2，导致东侧边框树冠/树干错拼。现在初次加载使用现有原layout表中的border_width/height，保持默认layout_id一致；适用于常磐森林、树果森林、标记树林及狩猎地带四区共七个3x2地图头，其他418个2x2地图头尺寸不变。新增真实标记树林边缘坐标回归before.log先失败(2,2) vs(3,2)，修复后通过；现有all-default-layouts测试追加425图负坐标完整一周期边框核对。原ROM gMapLayouts 0x0834EB8C按每个原layout指针读取完整尺寸和border bytes，425地图全部与table/meta/map border一致，rom-border-oracle.json。
- recreation-map-border-dimensions/verification.json：6209输入完整冻结/hash及六份受保护输入匹配；data-tests/Linux build/full-app/Web check四任务exit0，数据层502通过/0失败，完整应用2502通过/0失败/11忽略（207.41秒）。实际native SHA20d2533c41d1b3bfa67a1598360a280071982b64d9c03dcc772b7fab69e24115，独立GreenPath原入口实际UP/release进入标记树林探针exit0；预览/实际alpha/最终画面及原ROM对照四图已目视验收，最终38400像素RGB555全部匹配（旧4295差异→0）。此验收仅初次边框加载、425数据及这一私人原入口完整最终画面；不是425图逐图渲染、全部原loader绝对帧/音频、当前新Web浏览器或自然v56验收。未改图像素材或原ROM。
- v56自然36–42轮仍实际native2179494 /proc确认live，使用此前已验gamma SHA50f20839…；仅只读主协议观察已到Route12、L62/资金121068，本段尚无新终态或checkpoint。后续边框两份生产源差异另存strength-v56-border-source-differences.json，不回溯归属在途旧实例。联盟/冠军/通关后七岛/活动、天气脚本/fog/drought、剩余动画/转场/音频及其他平台仍待；未提交、未部署。


### Scripted field weather acceptance (2026-10-11)
Saved weather now follows setweather/resetweather/doweather, persists through save/Continue, and drives positive gamma and incoming fades. Legacy saves fall back to map headers. Frozen 6212 inputs: data 502 passed; app 2507 passed / 11 ignored; eight checks exited 0; native SHA256 a381363ba1768dfc96989c7f3db0fb6302297eb6006d8753ec7d0be0df43b956. Liptoo original-ROM palette: 512 colors matched; native frame 300 and original step 300 matched all 38400 RGB555 pixels. Private native Continue preserved party/bag/trainers; opening START only added FLAG_OPENED_START_MENU. Isolated current Web Continue and reload: six reviewed images, 60 FPS, no browser/loading errors. Web SAVE UI and full weather particles/finish/connection timing are not certified. Failed compilation/fixture/CLI-save attempts retained in assets/recreation-scripted-field-weather; audit.log passed. Natural v56 used its frozen older 50f208 binary, independently of this stage.


### 2026-10-11：用户回报的电脑、开场与移动问题

卧室/玩家 PC 恢复原作 13x6 瓦片小窗：ITEM STORAGE、MAILBOX、TURN OFF；道具子菜单恢复 14x6 瓦片窗、WITHDRAW ITEM、DEPOSIT ITEM、CANCEL，以及下方原作对话框。移除占位 Pokémon storage/heal 根选项。原版 ROM 的两个窗口正文与当前 Linux 截图 RGB 像素差均为 0；满邮箱和其它存储页仍需后续完整验收。

女性训练家卡片崩溃来自女性单银行调色板起点错读为 256；改为五套 48 色之后的起点 240，覆盖男女与 0–5 星绘制。开场性别传入命名页，女性小人为 LEAF；补回玩家姓名确认后的孙子/劲敌介绍与劲敌立绘。原版 BOY/GIRL 选项出现时没有立绘，确认后才显示主角。YES/NO 姓名确认、预设姓名选择、立绘过渡时序及命名小人动画尚不宣称完整原作一致。

已有 main 的脚下楼梯输入、出门 held walk、图鉴解锁条件在新构建实测通过：实际上楼后立即向对应楼梯方向返回、出门停在 PalletTown (6,8)、完整女性开场后 START 无图鉴/宝可梦未解锁项。未用坐标补丁、更改玩家存档或修改正式网页。

证据：assets/recreation-user-pc-door-card；冻结 6213 输入，Linux binary SHA256 9050c1e96c18adb5a185ca06709110221358c6a5d4b1864c149d6d22e981d273；12 张最终原生截图已目视审查；Linux 构建及 Web 编译检查退出 0。当前套件 2510 通过 / 0 失败 / 11 忽略 / 1 过滤，退出 0、194.03 秒；过滤的既有慢测在前一轮完整套件已通过，其后只更正卧室 PC 测试驱动（last-fixture.diff）；更正后的卧室测试独立通过。失败与中断日志保留：最初楼梯测试误用右方向（楼上应左）、性别图片取样误取透明像素，以及电脑测试无对话时连续 A 自动进入子菜单。第二次完整测试 exec 会话以 143 结束且无结果，已保留并由监督进程重跑，不计通过。

自然主线 v56 独立使用旧冻结 50f208… 程序完成第 36–42 轮：terminal 0、7 胜、0 全队失去战斗能力回城；m27e_seeker6 在 Route13 (41,7)，CHARIZARD 62、135684 钱，SHA256 3e6bb22ac65aa07c2f19a6f1d10517977abf7929a19c264600356fbf50dc3a6d。尚待独立读档验收后进入 v57；这些用户 UI 实验不归入自然主线。完整复刻目标保持进行中。

### 2026-10-11：开场姓名确认和劲敌预设姓名

对照原作 oak_speech.c/menu.c 与 new_game_intro.inc：玩家和劲敌姓名确认增加 YES/NO、不循环游标、B=NO、打印完等待后才允许回答；玩家 NO 返回对应性别命名页，劲敌 NO 返回原作重复提问和预设菜单。劲敌菜单为 NEW NAME/GREEN/GARY/KAZ/TORU，五行循环、B 无操作；支持预设和键盘输入，空劲敌名回退 GREEN。孙子介绍末段打印完成后立绘/平台以每回调 2 像素向右移动 60 像素，再显示菜单。原作 Right… 文本已修正；记起劲敌姓名与玩家冒险收尾拆为独立立绘页面。

证据 assets/recreation-intro-name-confirmation：最终开场相关测试 22 通过，确认/重试/预设分支测试 1 通过，Linux debug-server 构建与 wasm32 Web 编译检查退出 0。私有 fresh newgame 实际输入走完女性命名、YES、介绍、GARY 预设、B 重选、GREEN 确认、劲敌记名、玩家收尾、卧室菜单和女性卡片；六张新分支截图已目视检查。初次原生驱动因构建未启用 debug-server 失败，日志记录；启用该 feature 后重跑终端退出 0。

当前阶段未声称逐帧或全开场等价：确认菜单创建回调边界、默认主角名字的原作 RNG、立绘淡入淡出/缩小离场、命名小人动画与 Web 实机仍待验收。自然主线 v57 使用独立冻结程序继续，第 43–50 轮驱动和 native PID 3123062/3123930 本轮实际 ps 验证存活；不把私有开场探测计入自然主线。v56 检查点已独立当前程序读档通过，证据 assets/recreation-road-checkpoints/m27e-seeker6-v56/acceptance.json；队伍、背包、训练师和徽章保留，原检查点未变。完整复刻目标继续进行。

### 2026-10-11：命名界面行走图标

原作 NamingScreen_CreatePlayerIcon 启动 ANIM_STD_GO_SOUTH（3/0/4/0，每帧图片持续 8 回调）；劲敌使用 naming_screen/rival.png 的专用图像和调色板（0/24/0/32 tile offsets，对应 0/3/0/4，每张持续 10 回调）。当前图标改为按这些图片编号和时长循环，淡出透明掩码也读取当前图片。新增专用 rival.bin，并在 converter 的提取和 Rust 生成步骤中保留可再生成入口。

证据 assets/recreation-naming-avatar-animation：原 ROM 私有命名状态采集 40 帧，新 Linux 程序男女及劲敌分别采集动画循环、接触表已目视检查；RED 角色矩形 (48,21)-(64,53) 的 40 帧按循环相位对齐、GBA 5-bit 色精度比较差为 0。首轮把原生图片编号当作 SpriteSheet 内部帧号，造成部分帧透明；首轮截图与非零对照保留于 first-*，修正为 ObjectPictures 按图片编号读取后重新构建与采集。全循环可见性测试覆盖男女及劲敌，命名相关测试 16 通过、0 失败；Linux debug-server 构建和 wasm32 Web check 退出 0。

该证据仅证明指定 RED 图标区域的原作逐帧匹配，以及男女/劲敌的原生动画实际运行。女性和劲敌尚未完成原 ROM 同帧对照，默认主角姓名 RNG、开场立绘过渡/缩小退出、Web 实际运行继续待做。自然主线 v57 的冻结程序保持运行，本轮实际验证 PID 3123062/3123930 存活；未修改自然存档或正式网页。完整复刻目标保持进行中。

### 2026-10-11：开场默认姓名规则

IntroScene 接入游戏的 EncounterRng。进入玩家命名页前，从原作 FireRed 男/女各 19 项候选表单次 Random()%19 选择并写入目标姓名；键盘仍为空。确认空字符串或全空格时保留已选目标姓名，实际输入继续沿用原作保留前后空格的规则；NO/B 返回玩家命名页重新抽一次。劲敌 NEW NAME 进入键盘前写入 GREEN，空输入保留该名字；预设选择不消耗随机数。原作女性候选表也包括 RED/FIRE，不能以女性随机抽到 RED 判断性别图片错误。

证据 assets/recreation-intro-default-names：从原始 oak_speech.c 和 new_game_intro.inc 独立解析候选表作为测试输入，1024 个男女 seed 案例验证单次 LCG 状态、候选索引、每性别 19 项覆盖、空格保留和重试恰好再消耗一次 draw。最终开场相关测试 23 通过、0 失败；Linux debug-server build 与 wasm32 Web check 退出 0。私有 Linux fresh newgame 实际空名确认 RED、B 返回女性命名、重试空名确认 SEDA，随后完整劲敌流程和卧室菜单/女性卡片均走通；四张分支截图及接触表已目视检查。首次编译暴露旧测试调用未补 RNG 参数，已适配，失败日志保留，不计通过。

仅接受候选表与命名 draw/保留/重试规则。尚未证明原 ROM 同帧初始 seed 或全局 VBlank Random 调用时序；立绘淡入淡出、最终缩小退出、女性/劲敌命名动画原 ROM 同帧对照、Web 实际运行仍待完成。自然主线 v57 本轮 ps 验证 driver/native 3123062/3123930 存活，冻结程序及自然存档未改。完整复刻目标继续。

### 2026-10-11：女性/劲敌图标原 ROM 对照，姓名确认位置与行距

从原版 intro_gender 状态的私有副本实际选择 GIRL，经玩家命名确认、孙子介绍和 NEW NAME 进入劲敌键盘。命名角色矩形 (48,21)-(64,53) 在 GBA 5-bit 色精度下对齐循环相位：女性 40 帧、周期 32，劲敌 48 帧、周期 40，整段像素差均为 0；原版采集接触表已目视检查。证据 assets/recreation-naming-avatar-animation/female-rival-rom-acceptance.json。最初驱动少按一次玩家姓名提问的 A，仍留在介绍页，随后补齐真实输入重采；错误序列不计通过。源 gender 状态与私有副本哈希相同，未改源状态或 ROM。

原版 CB2_ReturnFromNamingScreen case 6 让玩家/劲敌 BG2 x=-60、平台 OBJ x offset=+60。玩家命名返回的确认立绘/平台此前居中，现在也恢复到右侧 60px。原作 YES/NO 由单段文本加 newline 绘制，FONT_NORMAL maxLetterHeight=14；预设姓名的显式行距则为 16。修正 YES/NO 的 NO 文字和游标偏低 2px。

证据 assets/recreation-intro-offset：玩家确认 YES、NO 选中、劲敌预设的上方矩形 (0,0)-(240,112) 与原版静态画面在 GBA 5-bit 精度下像素差均为 0；对照接触表与 NO 原生截图已目视检查。首次静态对照的 70 个非零像素保留 first-static-comparison.json，集中于 NO 字符行距，修正后重采结果为 0。最终开场相关测试 23 通过、0 失败，Linux build 与 wasm32 Web check 退出 0，私有完整女性开场/重命名/劲敌/卧室流程通过。

本次证据不覆盖完整开场过渡的逐帧时序、初始 RNG/全局 VBlank Random 时序、收尾缩小离场或 Web 实机。自然主线 v57 driver/native PID 3123062/3123930 实际存活，日志进入 round 48/50、money 148212、CHARIZARD L62；观测协议仍有实际 right/step_frames 请求与回应，不接第二客户端或更改自然存档。完整复刻目标保持进行中。

### 2026-10-11：姓名确认菜单时序；v57 终端验收并继续 v58

对原 ROM 和当前 Linux 私有新开局逐帧采集姓名确认。默认 MID、不按键等待时，以文字窗口与最终内容首次一致作为最后可见字符帧、以确认窗口首次一致作为菜单出现帧：原 ROM 170→200（30 帧），旧程序 91→116（25 帧）。补齐 CHAR_EOS 的文字延迟、25 个任务计时回调和独立菜单创建回调；输入处理从下一个回调才开始，防止创建菜单的 A 同时确认。修正后当前程序 91→121，间隔也为 30 帧；原版及新程序的边界接触表已目视检查。证据 assets/recreation-intro-confirm-clock，首轮旧程序帧与读数保留 first-native/first-measurement.json。开场相关测试 24 通过、0 失败，Linux debug-server build 和 wasm32 Web check 退出 0。测试另覆盖慢/中/快的 EOS/计时/创建/接受按键边界；本次实机差分只覆盖默认 MID 无按键间隔，不宣称整段淡入返回、全局 RNG 或持键加速结束码已对齐。

v57 自然第 43–50 轮 driver terminal 0（2040.50 秒），8 场胜利、0 whiteouts；m27e_seeker7 为 Route13 (41,7)、CHARIZARD L63、钱 152388，108720 字节，SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120。协议审计 12556 次请求（press4626/step_frames7003/wait_until113/press_sequence813/save1），无禁止的调试写入。当前新程序独立私有读档、START/B 与保存复验通过，完整队伍/背包/已击败训练师保留，八枚徽章、关键道具和原生模板脚本刷新符合预期，原检查点未改；loaded/menu 两图已目视检查。证据 assets/recreation-road-checkpoints/m27e-seeker7-v57/acceptance.json。

v58 第 51–58 轮从私有复制的 m27e_seeker7 启动到 m27e_seeker8。延续 v57 已验收的冻结 native 9050c1… 与 6214 输入源快照；驱动启动验证整份冻结快照哈希，并核对当前 Python/数据输入仍一致，明确记录当前仅 game.rs/naming_gen.rs/convert.py 三个开场源差异不会加载到该冻结程序。新 wrapper 另记 SHA。实际验证 supervisor3713170/driver3713171/native3714529 存活，/proc/native/exe 哈希与冻结程序一致。未修改自然玩家存档、未部署正式网页，完整复刻保持进行中。

### 2026-10-11：姓名确认 A/B 持键逐字加速

姓名确认页之前沿用一次 A/B 跳完整段文字的简化行为。按原作 RenderText 的 canABSpeedUpPrint/hasPrintBeenSpedUp 规则改为：新按键在字间等待时仅清空等待并启动加速；随后持续 A/B 每回调打印一字，放开按键按常规速度继续；EOS 也使用该持键加速，菜单创建与后续输入仍分离。玩家和劲敌命名返回/预设姓名开始新消息时重置加速标志，持续 A/B 不会自动回答新菜单。其它 Oak speech 页的既有瞬间跳段行为本次未改，仍须对齐原作。

证据 assets/recreation-intro-confirm-held：原版 MID 玩家姓名确认采集 400 帧，持续 A 在等待帧按下后最后字符 135、菜单 162，间隔 27；新 Linux 的持续输入 CLI 脚本采集 240 帧，最后字符 53、菜单 80，间隔同为 27；边界接触表已目视审查。不同姓名/返回淡入导致起点不同，本次接受的是末字→菜单间隔及持键行为，不是全流程绝对帧对齐。原版第一次在无需等待的字符帧按键，不启动加速（仍 30）；first-capture.lua 保留。JSON 回归服务按键队列会插入释放帧，不能表示持续 held：初次 JSON 采集作为 one-pulse-control（89→119，30）保留；改用 --script press/wait/shot 持续输入采集确认，终端退出 0，不用点按结果充当持键证据。

测试覆盖 A/B 逐字、EOS 等待和持续按键不自动答菜单，开场相关套件 25 通过、0 失败；Linux debug-server build 和 wasm32 Web check 退出 0。原 ROM 实测目前覆盖 MID 持续 A，B 的原 ROM 同帧比较仍待补齐。自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 实际存活，原生日志显示 Route13 补给及 VS Seeker recharge；冻结程序与自然存档未动。完整复刻仍在进行。

### 2026-10-11：Oak 全段 A/B 逐字加速与女性开场复验

将此前仅姓名确认页实现的持键打印规则扩展到 Oak speech 各段：新 A/B 在字间等待中清空等待并启动加速，持续按键逐字打印；段落末尾须再次按键才能继续，不再瞬间跳完整段。新消息重置加速，原消息的段落切换保留加速。测试覆盖 welcome、自我介绍、孙子介绍的 A/B、持续持键和新段落输入；完整流程测试改为足够的真实文字播放帧预算。首次旧预算不足导致 25 通过/1 失败的日志保留，修正预算后 26 通过/0 失败。

证据 assets/recreation-oak-accelerated-text/acceptance.json。Linux debug-server build 与 wasm32 Web check 退出 0；私有全新女性开场走通选性别、女性立绘/命名、空名确认与重试、孙子介绍、劲敌预设/重试、卧室和女性卡片。当前 binary SHA256 c5a2142551457b43bd84633506080c451409cdb05c43937b4086a9ebe3ebad07；六张流程截图接触表及孙子截图已目视检查。CLI 持续 A 的 welcome 180 帧采集显示逐字增加、末尾保持 page6/sub0，不自动跳段；接触表已目视检查。早期在文本窗口出现前按键的采集保留为控制组。

本轮原 ROM 探索状态已在 welcome 最后一段，与新程序首段入口不同，不计同帧差分通过。尚未接受完整 Oak 逐帧等价，welcome→下一介绍的自动衔接、立绘淡入淡出、收尾缩小、全局 RNG 时钟及 Web 实际运行仍待推进。未部署，未修改自然主线的冻结程序或玩家存档，完整复刻目标继续。

### 2026-10-11：欢迎词自动接续 This world，与原 ROM 边界对齐

去掉欢迎词最后一段翻页后额外要求 A 的旧简化行为。原作 Task_OakSpeech_ThisWorld 在打印机停止后自动建下一条消息；端口现在在末尾 \p$ 的 EOS 读回调结束后，由下一回调自动打印 This world。空尾段只清 RAM、不复制到 VRAM，故保留上一段可见窗口到下一消息，避免一帧空白。新测试覆盖慢/中/快三种速度、末段等待、新按键释放尾段、EOS/下个任务回调及无额外输入继续精灵出场。

证据 assets/recreation-oak-welcome-handoff/acceptance.json。原 ROM 私有 intro_oak 状态和新 Linux CLI 都在 frame15 按 A、frame16 释放，此后不再输入；两者 first changed window 均为 frame22，frame22–64 的文字区域 (8,136)-(216,152) 在 GBA 5-bit 色精度下每帧像素差为 0。边界接触表已目视检查，旧段保持到 frame21、frame22 第一字 T、随后逐字节拍一致。首轮 CLI 每次 press/release 已推进一帧又追加 wait，导致输入采集多走两帧，修正脚本并补齐 EOS→任务的一帧后重采；first-cli-native/first-cli-trace 作为初次结果保留，不计最终通过。等待箭头相位不在本次像素接受区域。CLI trace 仅在部分命令输出状态，最后记录仍是前序欢迎词，不能充当最终状态；最终 frame159 已目视确认精灵出场和 inhabited 消息，独立 JSON 单次 A/不再输入的探针确认 page8。

最终开场相关测试 27 通过/0 失败，Linux debug-server build 和 wasm32 Web check 终端 0。当前 binary SHA256 fb91092005c234e4ee433baddc7d0c1405fed3452f1b69731d897b73f1de1db4；独立私有 fresh 女性开场完整走通，性别/女性立绘/女性命名/孙子介绍/劲敌预设/女性卡片六图接触表已目视检查。原 ROM 与源状态均由私有副本采集，哈希核对相同，未修改源文件、自然主线存档或冻结程序，未部署。自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 仍实际存活。

本轮接受默认 MID 的这一衔接与文字区域逐帧比较，不代表全开场逐帧等价；立绘过渡、最终缩小/淡出、全局 RNG 时钟及 Web 实际运行仍待完成，完整复刻继续。

### 2026-10-11：Oak 自动收尾、五级缩小与并行淡出

当前最后一句此前需 A 才直接进入卧室，缺原作离场动画。按 oak_speech.c 的 FadeOutBGM/SetUpExitAnimation/ShrinkPlayerPic/DestroyPlatformSprites/FadePlayerPicWhite/FadePlayerPicToBlack/WaitForFade 接入自动结束码与 30 回调音乐计时、FadeOutBGM(4)，并行的背景/OBJ 黑色淡出、稍后的窗口黑色淡出、人物逐级变白与仿射缩小。缩小每 20 帧一步，原作 oldScale-8/newScale-16 的 Q8.8 逆矩阵、中心 (120,84)，第 40 帧 SE_WARP_IN；第 100 帧达到 scale96，等待36回调再人物淡黑，结束后进卧室。A/B 可加速最后 EOS，但不能跳过动画。

证据 assets/recreation-oak-finale/acceptance.json。原 ROM 的私有 gender 状态实际选择 GIRL，经玩家命名/孙子介绍/劲敌新名确认走到送行，捕获最后一段及自动收尾 600 连续帧。新 Linux 私有全新女性开场在最后一段输入后不再按键，exit-result.json 确认进入 PalletTown_PlayersHouse_2F overworld。原版/新程序末字均251、首个背景淡出均292，间隔41；frame280/300/320/340/360/400/440 在 GBA 5-bit 色精度下整屏像素差均0。原作入口/全过程接触表及最终对照接触表已目视检查，显示全尺寸→缩小→白色轮廓→人物淡黑→卧室。7张同帧接受不外推为全600帧逐帧一致。

首编译误用 framebuffer.pixel，修为 get_pixel，失败日志保留 first-compile.log。首次图像验证暴露沿用 Nidoran 的白色目标，已修正收尾为黑色，first-native/first-review 保留；随后黑色目标下首淡出293，较原版292晚一帧，EOS等待由per改per-1并补持键行为后重采对齐，black-target-native 保留。最终相关测试28通过/0失败，Linux debug-server build、wasm32 Web check终端0。当前binary SHA256 51a89ecaabeb4793115922c526bd53528406203b672d818dddc8bf4d84df10f0。ROM/状态私有复制哈希与源一致，原件和用户/自然主线存档未改，未部署。自然v58本轮ps supervisor/driver/native3713170/3713171/3714529仍实际存活，日志推进round56/58。

本次原 ROM 实测女性/MID，男性只有集成单元覆盖；音频波形、其余连续帧、卧室进入时镜头/淡入、其它开场立绘切换/全局RNG时钟与Web实际运行仍待复核。卧室frame599明显相机/房间构图差异已如实保留，未当作像素相同通过。完整复刻目标继续。

### 2026-10-11：新开局卧室黑屏/双调色板淡入；纠正镜头差异判断

使用 firered-map-review 对照原 ROM 和 Linux 实机。卧室 map.bin 与 decomp 完全同哈希，旧 finale ROM/native 稳定 frame599 本就为整屏 GBA5 像素差0：上一轮“镜头/房间构图不同”的目视判断无依据，现明确纠正，未改相机或布局。实际差异是新程序 frame463 直接亮出卧室，原作先加载于黑屏，再 frame476 起按 BG/OBJ 两个调色板分帧淡入，frame490 背景回本色。

接入新开局专用 NewGameArrival：测得加载黑屏回调等待，使用原 PaletteFade(0,16,0,BLACK) 的交替 BG/OBJ 与 finishing 尾部；画面背景与同一 OAM 渲染器的透明 OBJ 分别按各自系数混色。到淡入完成前锁定玩家输入，脚本及 PLAYER 朝向姿势仍更新。首轮淡入后人物仍在 frame476–497 显示旧朝下图像，15/106 个差异像素集中于人物；保持 ScriptContext1 运行仍未消除，进一步确认是锁定 PLAYER 回调未选择朝向姿势，补 face_player_animation 后消除。pending-warp/stale-pose 的失败采集和对照保留，不计通过。最初测试调用误传 Duration 已按公开 update(input) 适配，first-compile.log 保留。

证据 assets/recreation-bedroom-entry/acceptance.json、comparison.json、review.png。原版私有 GIRL 开场一路正常输入到收尾，新 Linux 私有 fresh 女性开场完成确认/重命名/孙子/劲敌，在最后段输入后无额外按键；frame440–599 连续160帧在 GBA5精度下整屏像素差全部0，涵盖人物淡黑、加载黑屏、BG先于OBJ显现、淡入及稳定卧室。最终对照接触表、正常视图和4倍最近邻卧室细节已实际目视检查。地图/源ROM/私有状态哈希核对一致，读取write-only GPU寄存器产生的open-bus值没有用作相机证据。

相关套件29通过/0失败；Linux debug-server build、wasm32 Web check终端0。回归覆盖加载等待、BG/OBJ分帧系数、锁定时朝北图像、输入不能移动、淡入后转向与行走恢复；当前binary SHA256 e9103fc35454fd182e76ad8ec50021936e79f3642b73abeeb0bcde20932495fb。全新女性流程回卧室和菜单/女性卡片通过。自然v58冻结程序与存档未改，未部署。

本轮ROM比较仅女性/MID、上述160帧；原作精确按键解锁帧、男性对应片段、音频时序/波形、Web实际运行及更早开场的连续帧/立绘过渡/RNG时钟仍待验收。完整复刻继续。


### 2026-10-11：Web release 实际女性开场与卡片验收

证据 assets/recreation-intro-web-runtime/acceptance.json。cargo build -p firered-web --target wasm32-unknown-unknown --release 终端0（31.39秒）；wasm-bindgen 输出独立 pkg，未覆盖现有网页开发服务的 web/pkg。CUA 无可用浏览器，改用已安装 Playwright/Chromium headless shell 156.0.8078.4 的隔离新 context、本机独立端口。首先未聚焦 canvas 的尝试保留 first-*，不计验收；重新创建空 localStorage context，点击 canvas 后通过真实键盘操作进入新游戏，全程无 debug/state 注入。

实际目视检查 BOY/GIRL 选择、选 GIRL 后女性立绘、女性命名 OW、取消玩家确认并重新命名、孙子介绍、劲敌预设、GARY 确认取消并改选 GREEN、记起劲敌名字、送行、自动收尾进卧室、方向键移动、初始菜单和女性卡片。空名第一次抽到 RED、重试抽到 SEDA，属于原版女性默认候选表；头像始终女性。初始菜单为 BAG/SEDA/SAVE/OPTION/EXIT，没有未获赠的 Pokédex/队伍菜单。最后一段输入后等待14秒、无额外按键，实际进入卧室；女性卡片打开正常，无 palette 越界 panic。Web canvas 680x454，中心480x320游戏画面最近邻归一至240x160；卧室静止图对已接受 Linux frame599 整屏 GBA5像素差0。

浏览器各阶段59–60 FPS，最终60 FPS；pageerror/requestfailed为空，localStorage始终空。控制台保留 ScriptProcessorNode 弃用与软件 WebGL ReadPixels stall 警告，不称零警告。音频以 no-user-gesture-required 参数运行，未验收正常自动播放策略或音频波形；本次不是全开场连续帧等价，也未补齐男性实机、早期立绘过渡和全局 RNG/VBlank 种子时钟。源码/构建产物哈希已记录，浏览器关闭，仅清理本次隔离服务；用户原服务、自然主线冻结程序和存档未改，未部署远端。

自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 仍存活（约1小时23分），不能将先前51–58轮日志视为整个准备驱动终端完成。完整主线、通关后/活动剧情及所有平台复刻仍在进行。


### 2026-10-11：TellMe → 大木渐隐 → 性别问题自动衔接

上一轮为实际 Web 女性开场验证，属于已取得运行证据的进展。本轮先用 ps 核对自然 v58 supervisor/driver/native 3713170/3713171/3714529 实际存活；日志资金由181620继续到183708、CHARIZARD L64，仍在准备 batch2，不能将单批 rematch 结束当作 driver 终端。冻结程序和自然存档未动。

原作 Task_OakSpeech_FadeOutOak 在 TellMe 的尾部 \p$ 打印机停止后清框并 CreateFadeInTask(2)，BG2 对 BG1/OBJ 的 BLDALPHA 逐步混合，半程切平台可见性，完成后父任务再等48回调才打印性别问题。当前程序此前需额外 A 且缺过渡。已自动接续这条链，期间锁定输入；平台的半透明和 BG2 立绘分别取原始第二目标颜色，避免重叠鞋子被混合两次。BOY/GIRL 也改为问题文字/EOS结束后才建立窗口，创建回调不同时接收选项输入。

证据 assets/recreation-oak-gender-transition/acceptance.json、comparison.json、review.png。私有原 ROM 从此前 welcome 状态正常按键推进至 TellMe；Linux CLI 也从全新开局实际推进，无调试状态注入。两边 frame15 按 A、frame16 释放，此后无输入；文本框消失均frame22，性别问题首字均119，菜单稳定显示均303。frame22–399 连续378帧整屏 GBA5精度像素差全部0，涵盖立绘/平台渐隐、平台隐藏、空背景等待、问题打字和菜单。最终接触表实际目视检查；不外推为此前全部开场连续帧一致。

first-native JSON press 会插入释放/推进帧，不充当同键钟证据；改为 persistent CLI。first-cli-native 的差异仅在鞋子/平台重叠区，混合顺序修正后消除，旧截图/比较/接触表保留。首次额外 oak_ 测试11通过/1失败：旧测试手动关闭 NEW NAME 键盘后仍断言 TORU，但该入口已经按原版重置默认目的姓名GREEN；补充GREEN/空键盘断言并更新后续记忆对白预期，最终12通过/0失败。intro_ 过滤29通过/0失败，两组有重叠，不相加。Linux debug-server build和wasm32 Web check终端0。最终运行代码未再改，随后只有 cfg(test) 断言修正；哈希记录此边界。

全新私有女性全流程再次终端0，性别问题/女性立绘/女性OW命名/孙子介绍/劲敌预设/女性卡片六图接触表已实际目视检查。源ROM/状态及私有复制SHA相同，未改原件、用户存档、自然主线冻结程序或既有Web服务，未部署远端。本轮新过渡仅Web编译检查，没有把上一轮旧release网页实测外推为新过渡Web已验收；男性ROM全流程、音频波形、其它立绘切换与RNG/VBlank种子钟仍待补齐，完整剧情/通关后/活动及所有平台目标保持进行中。


### 2026-10-11：选择性别后玩家立绘渐入与姓名问题；等待箭头时钟

上一轮已有源修复与378帧原作比较，属于进展。本轮 ps 实际核对自然 v58 supervisor/driver/native 3713170/3713171/3714529 存活，准备日志资金继续到189972、CHARIZARD L64；未重新启动、未用第二个调试客户端介入。完整主线验证仍在准备中，不能仅据日志批次结束宣称完成。

原作 HandleGenderInput → ClearGenderWindows → LoadPlayerPic → CreateFadeOutTask(2) → YourNameWhatIsIt 有清菜单/文本框、玩家BG2透明混合、半程平台显现与父任务32回调等待。当前此前选择性别后立即显示人物和姓名问题；现接入独立 player_intro_transition，期间A/B不能跳过，BOY/GIRL分别选RED/LEAF立绘，结束后自动打印姓名问题。抽取与此前大木渐隐共用的原始第二目标 alpha 绘制，保持鞋子/平台重叠只混合一次。

证据 assets/recreation-player-intro-fade/acceptance.json、comparison.json、review.png。私有原 ROM gender 状态分别选择BOY/GIRL；新Linux CLI从全新开局真实推进到菜单，不注入intro状态。GIRL down3/release4，两者A15/release16，之后无按键；清框均frame18、首人物alpha20、平台显现30、人物全alpha41、姓名问题首字76。两种性别分别frame18–299连续282帧、合计564帧整屏GBA5精度像素差全部0，涵盖渐入、平台、等待、姓名问题逐字与末尾箭头。原版男女渐入接触表和最终四列同帧接触表已实际目视检查。

首次整体晚一帧，first-*保留；提前一帧后动画/文字对齐，但末段等待箭头仍有差异，clock-*保留。对照text.c发现CHAR_PROMPT_CLEAR读取还欠最后一字的延迟，随后CLEAR回调才首次画箭头；且每次重画设置CURSOR_DELAY=8，八个递减回调后第九回调才重画，旧共用draw_down_arrow把周期写成8。现补Oak打印机的首次箭头等待，并将共用原始箭头周期修为9，边界测试覆盖0/8、9/17、18、27、36。原ROM两种性别564帧同时接受该时钟；共用field箭头的周期来自同一原作函数，本轮未外推完整field打印机相位等价。

最终intro_过滤31通过/0失败、oak_过滤12通过/0失败、cursor过滤26通过/0失败，组间重叠，不相加。Linux debug-server build、wasm32 Web check终端0。抽取共用绘制后再跑此前大木渐隐，在新binary上frame22–399连续378帧整屏GBA5差全部0。男女各自私有完整开场复验终端0，均走过命名取消/重试、孙子、劲敌预设取消/重选、自动收尾、卧室菜单和相应训练家卡片，两个六图接触表已实际目视检查；男性命名OW/卡片RED、女性LEAF。当前native及game.rs接受快照、源/私有ROM和状态哈希保留并核对一致。

本轮ROM逐帧只覆盖MID与这段，男女完整开场复验不等于全流程ROM逐帧验收。命名进入/返回的黑屏淡出、其它人物过渡、RNG/VBlank种子时钟、音频波形及新改动的Web实际运行仍待推进；Web本轮仅编译检查，没有将此前旧release网页实测外推到新改动。自然主线冻结程序/玩家存档、用户现有服务和原始ROM/状态未改，未部署。完整League、通关后/活动及全部平台复刻保持进行中。


### 2026-10-12：玩家/劲敌命名入口的黑屏过渡与输入锁定

延续男女立绘、女性命名OW和孙子介绍修正，本轮将首次玩家命名、玩家姓名确认NO/B重试、劲敌NEW NAME统一接入淡出→黑屏加载→键盘渐入；保留淡出中的已完成对白和劲敌选项，加载结束前锁定输入，目的默认名字只在进入命名加载时生成一次。修正键盘半透明光标的RGB显示混合、下划线首显示回调时钟，劲敌标题补为原作RIVAL’s NAME?。原版BOY/GIRL菜单本身无人物，选定后才渐入RED/LEAF，未添加非原版预览。

证据 assets/recreation-naming-entry/acceptance.json、comparison.json、branches-comparison.json及接触表。私有原ROM与从全新开局真实推进的Linux persistent CLI使用相同A/B15、release16，其后无输入，不注入intro状态。首次命名frame22–299连续278帧、NO/B重试frame18–299连续282帧、劲敌NEW NAME frame18–299连续282帧，整屏GBA5精度像素差均0，合计842帧，仅覆盖指定入口和MID。最终程序SHA256 8793a73132a66cb09f3b2af9b3d448e3131f41055536fe7c6c73bf2e75f2f6fc，源快照game.rs.accepted；三条入口均已在该最终程序捕获。首次光标/下划线差异和首轮两分支时序/标题差异保留，调整劲敌淡出与加载回调分别对齐后消除。

最终intro_32通过/0失败、oak_12通过/0失败；naming_17通过/0失败来自最终分支时序/标题调整前，键盘混合/下划线运行代码未再变。过滤组有重叠，不相加。Linux debug-server build与wasm32 Web check终端0。最终程序男女私有完整开场均终端0，覆盖玩家命名取消重试、孙子介绍、劲敌NEW NAME键盘/取消/预设重选、自动收尾、卧室初始菜单和相应训练家卡片；两张七图接触表及同帧原作对照已实际目视检查。

本轮新改动Web仅编译检查，未部署，也未外推旧release的网页运行证据。命名返回确认仍立即切换，玩家YES→孙子及后续人物过渡、全局RNG/VBlank种子钟、音频波形仍待推进；此入口验收不代表整段开场或完整剧情逐帧复刻完成。自然主线v58 supervisor/driver/native仍存活，最新日志CHARIZARD L64、资金202500；未介入冻结程序、自然存档或用户服务。League/通关后/活动/全部平台目标继续保持进行中。


### 2026-10-12：确认玩家姓名后的玩家渐隐、等待与劲敌渐入

上一轮命名入口842帧比较和完整男女开场验收属于实际进展。本轮先用ps核对自然v58 supervisor/driver/native 3713170/3713171/3714529仍存活，日志资金推进到204588，随后SHEILA declined use1/2且正在recharge；未重启、未用第二个客户端介入，自然主线仍不能宣称终端或通关。

原作HandleConfirmNameInput的YES清框、CreateFadeInTask(2)，玩家立绘及平台保留命名返回后的+60偏移，渐隐后等待tTimer=40，再居中LoadTrainerPic(RIVAL)并CreateFadeOutTask(2)，完成后打印孙子介绍。当前此前YES立即切换人物/对白；本轮新增player_rival_transition，锁定整段输入。共享BG2/原始第二目标OBJ混合绘制增加偏移参数，保持鞋子/平台重叠只混合一次；孙子文字在过渡完成回调才开始。

证据assets/recreation-player-rival-transition/acceptance.json、comparison.json、review.png。私有原ROM分别真实选择男女并到姓名确认；Linux persistent CLI从全新开局推进，无intro状态注入。两边A15、release16，此后不输入；男女各frame17–399连续383帧、合计766帧整屏GBA5精度像素差全部0。清框均17，玩家首alpha18，平台隐藏40，玩家完全消失63，劲敌首alpha108/full129，孙子首字132。原作初始接触表、最终四列原作/实现接触表实际目视检查。本范围仅MID和该段，不外推整段开场。

first-native整段提前一回调，保留截图/差异；调整开始和末端一回调后消除。首轮intro_32通过/1失败是旧测试仍要求YES立即跳页，更新为YES开始人物过渡，并加男女持有A期间不能跳过及首次孙子文字的覆盖；最终intro_33通过/0失败、oak_12通过/0失败，两组重叠，不相加。Linux debug-server build和wasm32 Web check终端0。最终native SHA256 e90e0f7aaa459b7cb24845be89e405a9f4154620442b1cdac3001d4f7127a3a7及game.rs接受快照保留；编译之后仅cfg(test)断言/测试改变，运行代码边界清楚。

最终程序男女私有完整开场均终端0，覆盖玩家NO重试、孙子介绍、劲敌NEW NAME/取消/预设重选、自动收尾、卧室菜单和对应训练家卡片；男女七图接触表已实际目视检查。源/私有ROM及女性确认状态SHA核对一致，未改原件、自然存档或用户服务，未部署。本轮Web仅编译检查；命名返回确认、劲敌回到玩家的立绘过渡、全局RNG/VBlank种子钟和音频波形仍待推进，完整League/通关后/活动/全部平台目标保持进行中。


### 2026-10-12：记起劲敌姓名后自动渐隐、等待并恢复玩家立绘

上一轮玩家→劲敌人物过渡的766帧比较属于实际进展。本轮先ps确认自然v58 supervisor/driver/native 3713170/3713171/3714529仍活，资金继续206676→208764→210852、CHARIZARD L64；SHEILA偶尔拒绝后仍在recharge/重战，未将准备批次当driver终端，未介入自然存档或冻结程序。

原作FadeOutRivalPic在RememberRivalsName尾部\p$打印机停止后清框/渐隐，再由ReshowPlayersPic等待tTimer40并居中LoadTrainerPic玩家、渐入，完成才打印LetsGo。此前实现尾部空段需额外按键、人物立即切换；本轮动态尾部提示也按EOS自动接续，新增rival_player_transition，保留+60劲敌/平台偏移直到消隐，并锁定输入，随后按性别恢复RED/LEAF，恢复偏移0和出发对白。男女/all3文字速度测试覆盖一枚新鲜A后保持A也能自动接续且不能跳过过渡或首段。

证据 assets/recreation-rival-player-transition/acceptance.json、comparison.json、review.png。原ROM私有状态均正常按键推进，Linux persistent CLI均从全新开局推进，无状态注入；A15/release16，其后无按键。女frame22–399连续378帧全屏GBA5像素差0。男最初默认ROCK、实现默认RED：在过渡/首字上对齐，后续名字文字出现真实差异，clock-native/clock-rom和boy-text-review保留，没有当作通过或修改随机种子去强凑。最终男在两边真实命名键盘输入RED，输入序列保留，再frame22–399连续378帧全屏GBA5像素差0。最终两性合计756帧，仅验证控制姓名后的该过渡，不证明默认姓名RNG等价。清框22、劲敌首alpha23、平台隐藏45、劲敌消失68、玩家首alpha112/full133、出发首字136均一致，涵盖后续RED!与等待箭头；原作接触表及最终四列接触表实际目视检查。

首次清框/渐隐提前一回调，first-native保留；延后清框及整段时钟一回调后人物/文字一致，继而暴露默认男性名字差异而采用正常键盘控制变量。最终intro_34通过/0失败、oak_12通过/0失败，过滤有重叠，不相加；Linux debug-server build、wasm32 Web check终端0。最终程序SHA256 0dee8bba309ea752155c7d6c1ba7f9d604fca61ba490e154b66ca968ec336177，game.rs接受快照及输入哈希保留。最终程序男女完整开场均终端0，玩家NO重试、孙子、劲敌NEW NAME与预设取消重选、Remember→LetsGo、自动收尾、卧室菜单及相应卡片均经过；男女八图接触表实际目视检查。

原始ROM和上轮原始确认状态未改，当前私有男显式命名状态另存，ROM复制SHA一致。未修改自然程序/存档或用户服务，未部署。本轮Web仅编译检查，命名返回确认仍立即切换；已观察到的男性默认名字差异、全局RNG/VBlank种子钟、音频波形和新改动网页运行仍待推进。完整League/通关后/活动/全部平台目标继续保持进行中。


### 2026-10-12：用户授权以存档加速重复验证

后续局部回归优先从问题前最近的自然推进检查点加载，使用独立验证输出目录与存档副本；反复练级、补给和已验证剧情不再每次重跑。阶段记录同时保留检查点来源、SHA256、程序版本、起止节点及结果。涉及上游剧情旗标、资源结算、存档格式或读取行为变更时，重建受影响检查点；完整自然推进仍保留用于验证跨节点衔接。开场动画逐帧比较使用原作即时存档和复刻正常开场输入，普通游戏存档不声称能恢复命名等中间动画状态。

本次只整理既有检查点索引 assets/recreation-save-validation/inventory.json 并核验与各自 manifest 的哈希，不将索引核验当作剧情验收。自然 v58 supervisor/driver/native 仍运行，未替换其程序、修改其存档或连接第二个调试客户端；League、通关后与活动剧情仍待验证。


### 2026-10-12：命名 OK 返回确认的渐隐、黑屏加载与人物渐入

命名确认现在保留键盘与人物小图直到黑屏，锁定输入，经过返回加载回调，再渐入对应玩家/劲敌立绘和平台；淡入完成才打印姓名确认对白，并保留 YES/NO 延迟。覆盖玩家及劲敌，男女完整正常开场均通过，NO 重试、劲敌预设取消重选、恢复玩家、卧室菜单和训练家卡片接触表实际目视检查。

证据 assets/recreation-naming-return/acceptance.json、comparison.json、review.png、rival-review.png。控制玩家名 RED、劲敌空输入保留 GREEN；男女与劲敌三例 frame20–399 各380帧，合计1140帧，整屏GBA5精度像素差0。关键淡出 BG20/OBJ21、黑屏35、立绘返回 BG51/OBJ52、确认首字72均一致。范围不外推整个开场或全局时钟，frame16 OK闪烁准备相位仍有78像素差，未把它计为通过。

本轮发现debug_proto press/release均推进1帧，旧采集把press放在shot前且随后多wait，导致标签对应错误。已改为shot之后press/release替代wait；ReturnPending从3校正为2，ReturnLoad保留8。准备tap也统一1帧按住与N帧松开；键盘输入前31/31/40帧相位等待明确留在脚本，不能证明全局开机钟相同。此前尝试first-native、clock-native、bob-native、clock-corrected-native保留；最后只剩下划线的4帧差异，经纠正准备tap多推进2帧后消除。前几轮人物过渡的旧采集时序需要后续审核，不将那些证据直接外推为采用本轮正确协议。

原作boy/girl/rival-ready即时存档直接加载重放后，1200张PNG与原先正常推进采集逐字节一致，ready-state-replay.json与capture-ready.lua保留；今后该段原作验证可跳过前置对白与键盘输入。最终intro_35通过、oak_12通过、naming_17通过，过滤重叠不相加；Linux debug-server build和wasm32 check终端0。最终程序SHA256 6e177e51ce93030596e1c4532a680b2e534986c479553fe38cac3e3b5079eddf；game.rs接受快照SHA256 5fed69655b44459e04104608e2c6a163883d7d73c698b3cba71881d65c05432d。未改用户存档、自然推进冻结程序或远端部署。本轮网页仅编译；玩家命名返回SeedRngAndSetTrainerId、全局RNG/VBlank、音频和实际网页运行仍待推进。自然v58进程仍活、CHARIZARD L65，资金到223380，仍准备阶段，不算League/通关后/活动验收；完整复刻目标保持进行中。


### 2026-10-12：最近开场修正的实际网页运行与Release存档复测

使用 game-studio:game-playtest 技能。assets/recreation-intro-web-current/acceptance.json及浏览器协议、截图、debug/release包和哈希保存。当前源game.rs SHA256 5fed69655b44459e04104608e2c6a163883d7d73c698b3cba71881d65c05432d，与命名返回接受快照一致。debug及release Web构建终端0。隔离本地端口和全新Chromium上下文，男女均从标题正常键盘推进，无存档/场景注入：性别立绘/命名小人、玩家确认及B重试、孙子介绍、劲敌NEW NAME/返回确认及B取消预设重选、到卧室、无初始Pokédex的菜单及对应性别卡片实际目视检查。首次玩家名A是正常重复按键输入，重试默认名字男女SEDA/HIRO，不是RNG等价证据。

截图标签不作状态断言：sendoff-player仍是Remember文字；女性初次收尾脚本少推进对白，后来误触NES对话，first-finish与完整协议保留；补齐按键后真正的菜单/卡片另存final并目视检查。早期卡片截图黑屏是尚未加载完成，settled截图正确且无panic。两个debug开场约59–60FPS，卡片约29–32FPS，单实例卡片30FPS、退出40FPS；因此没有把debug性能当通过。

Release单实例利用既有自然m01_boot存档加速，副本/provenance保留，SHA256 7603edeba27135b9dc7c426570faab1cd472462e0bca92e446fb0b4d56b7ef6f；仅注入隔离本地浏览器firered.save，实际Continue读取后到卧室/菜单/卡片/退出，五个运行截图节点均60FPS、无运行异常或加载失败，接触表实际目视检查。此存档复测不当作Release全新开场或整段逐帧证明。两份debug和release浏览器结果错误列表均空；控制台有ScriptProcessorNode弃用/SwiftShader ReadPixels性能警告，未忽略为错误，也未声称无警告。

Release第一次预览请求ERR_EMPTY_RESPONSE：build脚本删除重建pkg后，既有自建server cwd实测deleted；终止仅此自建进程，重新启动当前目录预览后通过，失败browser.log保留。验证结束关闭本轮浏览器与自建预览服务，保留用户原8080服务、自然v58冻结程序/存档。未部署或提交其他在途工作。网页运行缺口本范围已补；全部平台/浏览器、音频波形、全局RNG/TID时钟、旧人物过渡输入时序审计、League/通关后/活动及完整复刻继续待推进。


### 2026-10-12：纠正旧人物过渡采集时钟，并修正实际晚一帧的过渡

上一轮网页运行检查属于实际进展；本轮审计旧玩家→劲敌、劲敌→玩家逐帧结论。debug_proto press/release均推进1回调，旧脚本press-before-shot及额外wait使截图标签错位，因而之前记录的766/756帧零差不能证明相同物理帧输入。保留旧记录和原acceptance.before-clock-audit.json；两个旧acceptance.json标为superseded，指向assets/recreation-intro-clock-audit/acceptance.json。本轮没有把旧证据静默当作仍有效的时序验收。

新采集采用shot i后推进这一帧：i15 press到16，i16 release到17，其余wait1。先保持旧实现审计，玩家→劲敌男女各64帧、劲敌→玩家男女各59帧出现真实差异：淡出/平台隐藏/淡入/首字均晚1回调，劲敌→玩家清框也晚1。first-native、comparison与game.rs.before保留。修正两方向alpha/平台/结束界限，玩家→劲敌结束116，劲敌→玩家结束114并从callback0绘制清框。完整修正后，玩家→劲敌男女各frame17–399连续383帧，共766；劲敌→玩家男女各frame22–399连续378帧，共756。合计1522帧全屏GBA5像素差0。玩家方向清框17、首alpha18、平台隐藏40、消失63、劲敌首alpha108/full129、孙子首字132；返回方向清框22、首alpha23、平台隐藏45、消失68、玩家首alpha112/full133、出发首字136均一致，接触表实际目视检查。

原作直接加载先前确认/Remember即时存档重放，1600张PNG与历史ROM采集逐字节一致，rom-replay.json和capture.lua保留，可复用存档减少前置步骤。男性返回仍通过正常键盘控制姓名RED，不声称默认ROCK/RED差异或全局RNG已解决。男女最终native完整开场、NO重试、劲敌取消/重选、自动收尾、卧室菜单及性别卡片均通过并目视检查。首轮intro_34通过/1失败为旧测试要求第117回调才恢复孙子，依据原作更新等待界限后intro_35通过、oak_12通过，过滤重叠不相加。Linux debug-server build和wasm32 check终端0；程序SHA256 b31c8d2949faeeaba98cf8b6e1a9c078221b1e0d9b5c37789600319a36ce33cb，接受源码SHA256 e77acb301ccad33e50701c62f8cf792e125b9985d1e998fd650b0546885940e1。编译后仅cfg(test)等待断言改动，运行源边界明确。

本轮未重跑网页实际运行：上一轮网页男女功能/Release60FPS证据早于本次1帧修正，当前仅Web编译。未部署、提交或改自然v58存档/冻结程序；ps实测v58 supervisor/driver/native仍活，L65资金到229644，仍补给准备，不算League验收。命名入口/性别过渡等其他旧采集时序、全局VBlank/RNG/TID、音频、全剧情与活动/全部平台仍待推进，完整复刻目标保持进行中。


### 2026-10-12：性别人物渐入与命名入口的正确采集时钟复验

沿用上轮已接受程序和源，SHA256分别b31c8d2949faeeaba98cf8b6e1a9c078221b1e0d9b5c37789600319a36ce33cb、e77acb301ccad33e50701c62f8cf792e125b9985d1e998fd650b0546885940e1，核验与assets/recreation-intro-clock-audit/acceptance.json一致。本轮不修改引擎，不为纯证据更新重复编译/测试。使用shot后update的正确时钟，A15到16、release16到17，女性DOWN3/release4也替代idle而不额外推进。从原作五个既有节点即时存档重放，1500张PNG与历史采集逐字节一致，rom-replay.json保留。

assets/recreation-entry-clock-audit/acceptance.json、comparison.json、gender-review.png、naming-review.png记录：男女人物从选择菜单渐入，各frame18–299连续282帧共564；女玩家首次命名frame22–299连续278帧；玩家NO/B重命名与劲敌NEW NAME各frame18–299连续282帧共564。合计1406帧全屏GBA5像素差0，人物、平台、文字、键盘、下划线/小人与按钮的接触表实际目视检查。无需修改实现。

本轮核对旧脚本后确认：早期press-before-shot使15/16标签各偏一帧，但release后的shot16与shot17之间没有wait，17之后物理时钟已恢复一致。因此先前18或22起始的验收范围原本有效，不属于上一轮两个人物切换存在实际晚1帧的情况；不能一概撤销或一概外推旧结论。两个历史acceptance附加本轮corrected_clock_revalidation，原资料保留。

本轮只复验指定范围，不证明选择前帧、男女整段命名入口、整段开场VBlank/默认名字/TID、音频或全平台。最近源码的intro35/oak12测试及Web编译来自上一轮，没有伪报本轮重新执行；最近网页运行也早于上一轮人物过渡1帧修正，未部署或更改自然主线存档/冻结程序。完整剧情、League/通关后/活动和全部平台仍待完成，目标保持进行中。


### 2026-10-12：开场随机数/训练家ID原生算术基准与接入准备

开始定位此前默认姓名和训练家ID差异，未把部分图片对齐当作RNG完成。原作main.c每VBlank调用Random；title_screen启动Timer1；玩家naming_screen退出调用SeedRngAndSetTrainerId，读取TM1CNT_L并停止计时器，保存生成ID低半；NewGameInitData再用一次共享Random高半拼成完整ID。当前实际游戏尚无这条时钟接入链，仍用独立四字节随机流初始化身份，先前源码注释错误现已改为明确legacy/待接入，未掩饰其未完成。

assets/recreation-startup-rng/acceptance.json、oracle.json、probe.log保存私有ROM CPU执行证据。新工具firered/tools/compare/verify_startup_rng_rom.py通过Unicorn执行BPRE原函数08000564、08054928、08131754，ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc。完整65536个虚拟计时器取值逐一验证原生设种子、生成低半、停止timer控制和最终ID算术；38个实际GetDefaultName调用验证两性全部19选择、一次Random及字符串拷贝。IO计时器值显式给定，初始化紧随设种子，无中间VBlank；这是算术/控制流基准，绝非实时时钟或整段开场证明。

数据层新增EncounterRng::from_native_state/seed_native，避免测试构造器seed mixing，重置种子仍保留调用计数。startup::default_player_name已经接入真实intro，表与取值行为保持；startup::init_player_trainer_id提供正确的一次共享随机高半+计时低半算术，尚未接入实际NewGameInitData，禁止将该helper的绿测试当作实际ID已修正。ROM派生fixtures和生成说明保留在firered-data/tests/fixtures。startup_2通过/0失败，穷举65536种身份及38个命名分支；intro_35通过/0失败；Linux debug-server build及wasm32 Web check终端0。本轮未做新浏览器/截图运行。

纠正此前视觉记录中的名字：ROM唯一ROAK字符串01c57cb及男性指针表0846308c、反编译字符串均为ROAK，不是ROCK。此前实际默认男名差异应为原作ROAK与实现RED；名字表无错误，不因误读而修改内容。源码快照/哈希、程序SHA256 2aa4336f46e4276b391cb5b861d60021e31e476e46d9f628109706078c3dd027保留。全局Timer1细粒度时间、启动/停止与VBlank共享RNG、Boot/Title/Game交接、真实命名退出设种子及最终ID赋值、存读档流仍须完成。自然v58/用户存档未改，未部署，完整剧情/通关后/活动和全部平台目标继续进行。


### 2026-10-12：原作命名退出的实时RNG/Timer1存档重放基准

本轮继续核对BootScreens、TitleScreen、FireRedGame与WebGame的更新入口。FireRedGame固有update包含update_frame及精灵回调收尾；TitleScreen.started分支调用game.update，BootScreens自身推进阶段，WebGame只派发Title/Boot。调试脚本直接调用游戏update，故不能只在平台最外层推进RNG，也不能在标题及其内层游戏重复推进。未修改游戏运行时，时钟接入仍待完成。

使用既有boy/girl/rival OK-ready原作即时存档，工具firered/tools/compare/trace_naming_rng_rom.lua记录截图前同一边界的RNG、Timer1低值/控制、生成ID低半及保存区ID，各400帧共1200样本。A15、release16替代空闲输入；assets/recreation-rng-live-trace/rom.csv、replay.csv逐字节一致，SHA256 8e7eb00ba3e25c7fa428f26d65313c08c5805b6893b848da1ea764c50afefd99，capture/replay终端0，完整运行日志和acceptance.json保留。首次探针生成ID低半地址误写02020400，按ROM字面量纠正为02020000后重新采集及重放，接受数据均使用正确地址。

1197次相邻采样中1195次为恰好一次原生LCG，另两次分别是男女玩家退出39→40重新设种子：男性36275、女性43082，等于生成ID低半；此时控制由128变0，40–399保持停止。劲敌全399次恰好一次LCG且没有设种子。退出后的frame40原始RNG等于种子而非下一LCG值，这个采样边界不允许在命名退出后简单额外推进一次；仍需精确映射模拟器与引擎帧相位，不能凭C主循环尾部WaitForVBlank推定截图边界已一致。

Timer1活动期间相邻观测差为男性18743–18760、女性18746–18758，围绕280896 mod65536=18752，存在CPU观测边界浮动。停止后寄存器数值为男性36329、女性43136，各比种子读取值多54周期，仅此两条路径的实测，不据此构造通用固定补偿。三组样本保存区完整ID保持原值；未到NewGameInitData，不证明最终ID已修正。该基准落实了用户允许存档加速验证的方式，原存档只读且未改自然主线存档/冻结程序。

自然v58 supervisor/driver/native三个PID实测仍活，日志已到L65、资金240084并进入补给pit stop；没有终端/League通过证据，不算通关。本轮为原作运行证据与调用路径审核，无游戏代码修改，不重复宣称编译/浏览器测试。默认姓名、实时Timer1/VBlank共享RNG、最终ID的实际接入，完整剧情/通关后/活动和全部Dotzuki平台仍需推进，完整复刻目标保持进行中。


### 2026-10-12：共享RNG每帧推进与陆地/水面遭遇生成时序接入

本轮接入main.c VBlankIntr的共享Random调用：构造器从random.c原生初始状态0开始，不再混合固定种子；BootScreens、TitleScreen未交棒分支、FireRedGame.update各自推进所拥有的一帧。标题交棒后由game.update负责，避免两层重复；调试脚本直接game.update也不会遗漏。采用既有命名退出采样边界的回调前推进，Timer1周期模型和玩家退出设种子尚未接入，不声称全启动帧相位/RNG/最终ID已复刻。

title新增两项测试通过：完整Boot→Title启动/空闲→Game→重启Boot的交接连续计数和状态，每帧仅一次；私有BPRE退出命名采样之后的男/女40–399与劲敌0–399三段，向真实FireRedGame.update提供对应起始原生状态后逐帧匹配。CSV含1200原作记录及README溯源，来自上轮两次相同存档重放，非Timer1或实际命名退出设种子测试。debug_proto测试20通过/0失败（具体输出以test-debug-proto.log为准），零帧state观测补齐，每帧调用数至少包含VBlank。两份golden回放79/138记录经字段审计，只更新st.rng和st.rng_calls，所有其他状态及旧fb哈希保留。

新增VBlank后原有未知图腾精确回放暴露真实生成时序错误：野生PID/IV原在转场结束才创建，而原作wild_encounter.c GenerateWildMon在遭遇触发即创建。已把普通陆地/水面及SweetScent生成移至选择通过时，脚本和普通遭遇共用prepared_enemy_mon交棒。转场期间继续推进RNG但不再重新生成怪物。原有未知图腾27号形态PID9c4dbeef、IV[19,6,10,0,25,21]和336调用/终态5720d8a3在触发时即核对，转场后保持，非改成宽松范围。普通选择的独立Python原作LCG算术回放保存field-creation-oracle.json：raw1，槽/等级2调用后目标性格23，PID68499fe3，IV[0,31,13,12,3,8]，全部85调用/终态a06cd914；测试检查这些精确值。钓鱼及碎岩的生成时序尚须接入，不把本轮范围概括成所有野生来源。

多项等待/强制移动/VS Seeker测试原来把没有业务随机调用写成总RNG不变，已用真实帧钟扣除VBlank检查业务调用，同时保持真实流状态演进。暂停动画VS Seeker的189 VBlank加一次应答调用，用原生LCG逆算fixture1983c8aa使概率读数恰为30；六种性别/骑车/冲浪组合通过，未在等待时暂停RNG以保留旧结果。

assets/recreation-vblank-rng/verification.json、日志、接受源码快照和哈希保存验证。首轮完整应用2541项：2514通过/16失败/11忽略；控制程序只移除本轮RNG初值和推进，确认四项命名/捕获失败原已存在。修正其余断言及生成时序后，中间完整重跑收到SIGTERM/143且无测试终端摘要，确认对应进程消失，不算通过。后续独立supervisor完整执行结束，终端101，2526通过/4失败/11忽略，剩余恰为name_entry_page_and_del、the_symbols_page_types_its_glyphs、the_gender_question_answers_with_the_window、the_catch_asks_for_a_nickname_in_the_battle，与四项控制失败集合一致；明确整套仍非绿，旧问题未忽略或删测试。终端及源码哈希匹配已核对。四项旧问题仍列后续修正范围。

男女native新游戏完整开场及重命名、劲敌介绍、返回玩家、卧室初始菜单/卡片流程通过，native-review.png接触表实际查看；该截图程序有本轮VBlank但早于仅野生生成重构，开场实现未被该重构更改。最终Linux debug-server build与Web wasm32 check终端0；其后仅cfg(test)断言/fixture说明修改，未新增浏览器运行或宣称Web视觉验收。

用户允许存档加速：复制既有m01_boot存档至独立私有路径，最终native程序加载后120空闲帧状态/调用数与独立LCG严格一致，地图/flags保持，再打开初始菜单并实际查看；save-replay.json/截图/协议记录保留，原checkpoint SHA7603edeba27135b9dc7c426570faab1cd472462e0bca92e446fb0b4d56b7ef6f复核未改。仅证明此存档及场景，不外推79存档的当前引擎兼容性。自然v58冻结程序及存档未改，三个PID实测仍活，日志到L66资金248436，仍未有League终端验收；未提交或部署。

原生Timer1细粒度启动/读取/停止、实际玩家命名退出设种子、最终训练家ID共享流拼接、NPC/战斗的独立旧随机流、钓鱼/碎岩生成时序、四项已存在测试失败、全剧情/通关后/活动以及全部Dotzuki平台仍待完成。完整复刻目标保持进行中。


### 2026-10-12：四项旧命名/捕获测试修正，完整应用回归恢复全绿

复核上轮四项控制程序也失败的测试，确认其预期未跟上已接受的原作流程，未把测试失败直接当作新引擎问题。性别测试原假定A选择后立即翻页，现核对同页player_intro_transition=0，随后59回调保持性别页/女性，再第60回调进入姓名提示，与已接受原作人物过渡一致。两项键盘测试原只驱动400次A，开场新增打印/人物演出后尚未到命名便unwrap；现有界限2000的真实开场驱动，明确等待玩家NameEntry存在且naming_transition结束，再保留空输入、PAGE/DEL/符号等原断言，没有跳过开场或直接塞入键盘状态。

捕获命名淡入测试原把BLDALPHA(12,8)的预期算为5位混合后扩展，实际渲染及原作mGBA显示在调色板RGB5扩展后混合RGB8。重新对照既有原作/已接受实现的命名入口frame22–299，光标区域(30,80)–(46,96)共278帧RGB8逐像素完全相等，RGB5也0差；assets/recreation-naming-tests/existing-cursor-rgb8.json、cursor-source-manifest.json保留逐帧结果和原图哈希。按此证据修正测试的精确RGB8预期，仍检查完整捕获、命名加载/淡入、返回、入队/入箱等流程，不将像素断言改成容差或忽略。此证据范围为玩家命名入口共享光标混色，不宣称新的整段捕获命名原作图像验收。

四项单独重跑均终端0。随后独立supervisor完整执行2541项应用lib测试，test-terminal.json终端0：2530通过、0失败、11既有忽略，无新skip/ignore。accepted源码SHA256 5f9af0e84688726a270ba5257af812a8063b39ee8068baca3779f8e486f03457与job执行版本一致，assets/recreation-naming-tests/acceptance.json、game.accepted.rs、日志保存。以此前接受源码比对cfg(test)模块之外的全部字节，完全相同，production-unchanged.json记录；本轮仅测试维护，运行时/渲染未改，不为此重复编译native/Web或声称新的浏览器运行。上轮台账四项未解决测试状态由本轮结果解决，历史失败日志保留。

此全绿仅证明已注册且执行的应用回归项，不证明完整复刻；11既有忽略项、Timer1/命名退出设种子及最终ID、NPC/战斗独立旧随机流、钓鱼/碎岩生成时序、全部剧情/通关后/活动及Dotzuki全部平台仍须推进。自然v58冻结程序/存档未改，未提交或部署，完整复刻目标继续进行。


### 2026-10-12：钓鱼/碎岩野生属性生成时序，存档副本实机验证

按原作 wild_encounter.c，FishingWildEncounter 的槽位/等级选定后立即 GenerateWildMon，再增加钓鱼统计并开始转场；RockSmashWildEncounter 的概率、槽位/等级、驱虫判定通过后同样立即生成。对应两条原作入口及旧碎岩回退入口已接入 prepared_enemy_mon，转场仅交棒，不在后续 VBlank 消耗后重新抽 PID/IV。清除旧 pending_encounter_slot，防止沿用之前的槽位。旧碎岩回退入口的概率流忠实度未在此轮修改。

新增两个精确测试及强化原有完整钓鱼任务测试通过：三种钓竿按真实表选出 MAGIKARP5/HORSEA15/HORSEA25；raw1 的原作算术回放均为85业务调用、终态a06cd914、PID68499fe3、IV[0,31,13,12,3,8]，触发时生成，转场后保持属性且无新增业务随机调用。碎岩实际 special 路径生成 GEODUDE50；驱虫拒绝仅选槽/等级两调用，不生成属性或开启转场；无钓鱼表不消费统计和生成调用。oracle.json 是原作 C 算术的独立 Python 回放，非原作 ROM CPU 逐帧采样。

完整应用 lib 回归2532通过、0失败、11既有忽略，独立 supervisor 终端0；Linux debug-server build 与 Web wasm32 check 均终端0。assets/recreation-fishing-rock-creation 保存日志、接受源码、哈希及 acceptance.json。未新增忽略测试。

按用户授权复制 v57 的 m27e_seeker7.json 到私有验证路径，原档 SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 前后不变。当前 native 程序成功加载，debug warp 到 Route19(15,13)后朝下，再经真实 START→BAG→GOOD_ROD→USE 输入，首次抛竿即进入 HORSEA L7 野生战斗，钓竿仍1个，无崩溃。协议、脚本、状态、截图保留，battle.png 已实际查看。此为独立 headless native 输入/渲染验证，地图定位使用 debug warp；不宣称完整自然路线、运行时统计字段或全部存档兼容性验收，也没有新增当前 Web 浏览器验证。自然 v58 程序及存档未修改，未提交或部署。

钓鱼/碎岩生成时序待办由本轮完成；Timer1/玩家命名退出设种子及最终训练家ID、NPC/战斗独立旧随机流、旧碎岩回退概率流、全部剧情/通关后/活动和全部 Dotzuki 平台仍须推进，完整复刻目标继续进行。


### 2026-10-12：碎岩入口共用原作概率流、驱虫及生成判定

上轮仍保留的旧碎岩回退入口直接 roll_rock_smash 从全局流抽概率，并遗漏驱虫门槛。本轮新增 prepare_rock_smash_encounter，由原作 special 与缺脚本回退共同调用：无表不抽随机；独立 ISO 概率流（含原有倍率/缓存）→全局选槽/等级→驱虫→生成属性→转场。普通剧情脚本入口顺序保持，回退新增 FLAG_BADGE06_GET 门槛；有可执行脚本时交给脚本并返回，启动未成功也不转入瞬间打碎回退。回退本身仍缺原作确认、文字和碎岩动画，正常现有素材由完整脚本驱动，不能把异常回退等同于完整原作演出。

新增测试把指定岩石脚本换为缺失 fixture，再经真实单帧 A/update 检查无徽章、无招式、概率失败、驱虫拒绝、成功五种情况。概率 seed0 首次读数0、seed1读数838，按800门槛判定，不额外消费全局概率调用；拒绝驱虫只两业务调用，成功85调用，并精确检查 GEODUDE50/PID68499fe3/IV[0,31,13,12,3,8]，转场后不变且零业务抽取。无表零概率及全局调用。首两轮新测试误用 press() 自动泵完整转场，在生成已交棒后断言 pending，失败后改为真实单帧输入检查转场前状态，不放宽精确值。专项4通过/0失败；独立 supervisor 完整2533通过、0失败、11既有忽略，终端0。Linux build、Web wasm32 check终端0。assets/recreation-rock-smash-shared 的 change.diff、接受源码/哈希和 acceptance.json 保留本轮范围；未新跑浏览器或声明全路线验收。

等待完整回归期间复核下一步启动调用链，startup-callsite-audit.json 保存本地原作来源哈希与摘录：title 初始化 StartTimer1，标题离场 SeedRngAndSetTrainerId；每次 DoNamingScreen(PLAYER) 同样 StartTimer1，PLAYER退出重新设种子并停止，RIVAL不做这些操作；随后 NewGameInitData 用共享 Random 高半与保存低半初始化 ID。不能把计时入口理解为仅标题启动或玩家重试不重启。

独立原作 mGBA 探针直接写 Timer1 IO，两次同存档重放 CSV 完全相同：已启用状态再写128，观测计数不重置；停止后三帧44392保持；重新启用即时观测65534，后续18748/37508/56253，与停止数继续累加不同。该直接 Lua IO实验不是自然命名回调、硬件周期模型或native时钟证明，即时65534不能作为硬件reload值或通用补偿。探针及 timer-control-acceptance.json 保留，原即时存档仅加载。初次选错 ready-rom 截图目录，loadState失败；纠正为 rom/boy-ready.ss1 后两次终端0。外部参考 mGBA 官方源码 https://raw.githubusercontent.com/mgba-emu/mgba/master/src/gba/timer.c 的 GBATimerWriteTMCNT_HI：enable状态变化时重新加载，而保持enable不重置；该在线 master 参考不替代本地运行证据。

自然 v58 的 supervisor/driver/native此前实测仍活，未介入其调试连接或修改冻结程序/存档；无League通关终端验收。未提交或部署。Timer1实际接入、最终训练家ID、NPC/战斗随机流、完整剧情/通关后/活动及全部Dotzuki平台继续待办，完整复刻目标保持进行中。


### 2026-10-12：命名退出至新游戏最终训练家ID的原作连续基准，纠正未对齐读取

本轮继续上一阶段随机流进展，核对原作标题/命名/NewGameInitData交接并新增 trace_startup_id_rom.lua：从私有 boy/girl/rival OK-ready 即时存档分别重放2500帧，以每24帧 START0/release1、A2/release6输入通过命名、确认、劲敌和离场，采样仍为runFrame前同一边界。最终三个截图均已实际查看到卧室及说明对话，两次7500样本CSV和三个PNG逐字节相同。工具、状态哈希、截图及 acceptance/oracle 保存 assets/recreation-startup-id-live；check_startup_id_trace.py检查种子事件、全局LCG调用及实际ID字节。非全开机或名字拒绝重试的验收。

新长采样暴露旧探针的完整ID读法错误：SaveBlock2.playerTrainerId是+0xA处四字节数组，mGBA emu:read32对未对齐地址按GBA总线规则旋转，混入+8性别字段，原先女性/劲敌65536其实不是存储ID。trace_naming_rng_rom.lua和新工具现以read8分别读取+10..13并小端拼接。Unicorn算术工具使用mem_read原始字节，不受此问题影响，其65536种ID fixture无需改动。新工具首轮未对齐CSV保留 first-unaligned.csv，未将其作为接受ID证据。

重跑旧400帧三组基准两次，1200样本一致，正确trainer_id全部0；只有800个trainer_id值由65536改为0，其余case/frame/RNG/Timer/control/generated_lower完全保持。已更新checked-in naming_rng_live.csv和README，正确SHA256 4a289cfd575d4c4d54fdf632bcd49652c3c8eff344a0245ac9126fe0c04e9e33；旧SHA8e7eb00ba3e25c7fa428f26d65313c08c5805b6893b848da1ea764c50afefd99及历史原件保留，naming-correction.json记录精确差异。此前原作RNG/Timer1及退出设种子证据仍有效，但历史完整ID字段数值解释由此纠正。原先“尚未NewGameInitData，ID未发生初始化”结论仍成立。

接受长采样：男性frame27命名退出种子/低半63232；frame1749最终ID2120808192。女性frame25种子/低半24879；frame1749最终ID1578328367。劲敌ready源已持低半43082、无本段重新设种子，frame1053最终ID4009404490。每个ID变动相邻快照恰有两次共享LCG，第一VBlank、第二的高16位恰为ID高半，低16位恰为保存generated_lower；不是命名退出直接拿第一次Random拼ID，期间数百/上千VBlank仍推进。ID产生后三/四帧另有2/3次全局调用，完整原作trace保留，不能把后续全部帧概括成仅VBlank。

原作ResetMenuAndMonGlobals（new_game.c94–105）在标题退出调用时即SeedWildEncounterRng(Random())，当前native却在开场结束处才抽这个值；native还缺实际InitPlayerTrainerId。这是后续实际集成需一起修正的调用位置问题，不得仅在错误位置添加一抽便声称共享流对齐。当前Timer1实时事件/CPU相位、标题退出种子、每次PLAYER命名启停、最终ID及独立概率流初始化的运行时接入仍未完成。

本轮仅修改采样/审计工具、原作fixture和说明，运行时game.rs与上轮接受源码SHA7a9f9816ce095028217dc71159a71400c76c308dfb3084b241ed5a5154ca1b5b相同。对应真实game.update的post-seed原作RNG回归1通过/0失败（2543过滤），其断言使用RNG列而非ID列；不为工具修正宣称新的整套测试、native/Web build或浏览器运行。自然v58三个PID本轮已实测仍活，资金日志到263052、lead66，无League通关终端，未修改其存档/冻结程序或接入第二客户端；用户存档及原作即时档仅加载。未提交或部署，完整复刻继续推进。


### 2026-10-12：遭遇概率流设种子移至标题离场，开场结束不再重设

按已确认的原作 ResetMenuAndMonGlobals 调用位置，将独立遭遇 ISO 流初始化移至 CryScene case2 淡出结束、首次 LoadGameSave 之前；存档读取 hold 不重复执行，再次标题离场则重新执行一次。从 FireRedGame 开场结束/卧室初始化处移除原来的全局 Random→重新设种子，不能把这次错误位置调用保留为最终ID替代。标题 Timer1 SeedRngAndSetTrainerId 的运行时接入仍待完成，本轮方法消耗当时实际共享流而非伪造计时器值；不宣称当前概率种子数值和原作全启动已一致。直接绕过标题的 debug start_intro 不合成标题事件，开场测试显式模拟正确前置事件。

数据层 WildEncounterState::seed_native 按 SeedWildEncounterRng 原作行为仅替换状态、清 buff/steps，保持队首效果缓存及审计 draw count，不构造全新的默认状态。原作概率流结构位于020386d0，由BPRE SeedWildEncounterRng 08083214 的 literal08083228确认；ResetMenuAndMonGlobals 08054a28 在08054a48调用Random08044ec8，随后08054a50调用SeedWild。独立Unicorn执行5种输入0/1/1234/fffe/ffff，检查原结构12字节只改变rng及buff/steps，地形/ability/held item保留，seed-rom.json及脚本保留。这是原函数控制流，不是Timer1模拟。

沿上轮真正ID字节读取与相同START/A输入，新增原作rate_rng列采样男/女/劲敌各2500帧，两次7500 CSV完全相同；独立状态全部12012，从玩家/劲敌命名到NewGameInitData、卧室均保持。原先IDtrace所有旧列逐样本不变，rom-rate-acceptance.json保留地址溯源、SHA和范围。只证明已有ready-state以后时间线，不扩大为标题前半/姓名拒绝重试。

新增实际TitleScreen.update测试覆盖淡出未结束仅VBlank、结束那帧一次共享概率种子调用、flash hold只VBlank，以及两次独立离场都恰好一调用。强化真实完整开场测试：前置概率种子为raw1下一Random高半41c6，真实命名/Oak流程到卧室后保持，未在终点再抽取。标题15通过、rate3通过、完整intro1通过。随后独立supervisor完整2545注册项，2534通过、0失败、11既有忽略，终端0，source_hashes核对game/title/rate三份实际执行源码；Linux debug-server build及Web wasm32 check终端0。assets/recreation-title-rate-seed保留接受源码、程序/源码哈希、日志和acceptance.json。未新跑浏览器或宣称视觉/所有平台验收。

本轮使真实标题→开场→卧室的概率流事件位置更接近原作；Timer1启动/停止和精确相位、实际命名退出设种子、最终训练家ID赋值、入场后的其他共享调用、NPC/战斗旧独立随机流、完整剧情/通关后/活动和全部Dotzuki平台仍待完成。自然v58程序及存档未修改，无新的League终端验收；未提交或部署，完整复刻目标保持进行中。


### 2026-10-12：启动计时器/命名设种子/最终训练家ID运行时接通，帧内周期相位仍待校准

本轮将先前只有算术helper的身份链接入真实流程。StartupTimer维护启用位、16位计数和生成低半，启用中再次start保持计数，停止后start重新载入0；caller可逐周期推进，读取设种子与stop分离，能表达观测到的读取/停止间隔。实际帧adapter在Boot/Title/Game共用advance_vblank_rng中供给280896周期，再做一次VBlank Random。标题Startup case0启动，Cry case2在概率流初始化与读档之前seed/stop；IntroScene在DoNamingScreen玩家入口发Start事件，在玩家ReturnOut fade结束发End事件，FireRedGame同回调处理、共享流seed_native并保存低半，劲敌不发这两个事件。玩家拒绝姓名后再次入口重新启动，不能只做首次。Oak离场/实际NewGameInitData时调用init_player_trainer_id，消耗一个共享Random高半拼接保存低半。普通新游戏不再保留独立四字节流身份，直接跳到地图的legacy fixture构造器身份暂保留并标明用途，存读档沿实际保存ID。

这是一轮实际功能接通，而不是Timer1完成验收。当前运行时仍把事件放在逻辑回调边界，每帧仅供给整帧周期；尚无原作CPU帧内callback偏移、timer启动延迟、读取/停止指令间隔及端点抖动。seed/read和stop目前同逻辑边界，未套用原作两例54周期为通用补偿。原作低位种子/全部开场RNG仍不能保证数值一致；不能把原作400/7500样本或本轮绿测试当成精确相位已完成。API保留显式周期推进供后续校准，临时帧级粗糙状态继续列待办。

新StartupTimer测试覆盖未启用不计数、16位wrap、重复enable、seed后caller推进54再stop、停止3帧保持和重新启动；54为显式测试输入，不是运行时固定校正。data startup3通过，包含先前原ROM65536个种子ID算术及38个命名选择基准。新增实际Game.update测试覆盖男女各两次玩家命名入口/退出与劲敌入口/退出，向timer显式供给原作36275/43082读取相位，检查当前帧VBlank后seed、计数history保持、退出后只VBlank、不重复seed、劲敌不启用/不设种子；该原作数值由fixture供给，非自动计时的原作逐帧匹配。强化完整开场测试在真实离场单帧核对第二次共享draw（首为VBlank）高半、实际保存低半及恰好一个业务ID调用，保持标题独立概率seed未被改写。timer事件1、完整intro1、title15通过。

完整应用supervisor终端0：2535通过、0失败、11既有忽略，共2546项；game/title/rate/startup四份source_hashes与执行版本核对。Linux debug-server build和Web wasm32 check终端0。assets/recreation-startup-timer-integration保留接受源码、日志、diff、程序/源码SHA及acceptance.json。

当前native程序另跑男女各一份独立fresh流程，实际玩家重命名拒绝/重试、劲敌拒绝/重试及预设选择、Oak送别、卧室初始菜单和对应训练家卡片均通过。新ID1359654080（卡片低半54080），两份按相同命名后输入节奏运行，因此帧级模型结果相同，不将其当成男女原作CPU周期相位相同的证据。私有debug save分别写出再由新进程load，ID与保存JSON完全一致；identity.json记录哈希。已实际查看女性卡片和男性重载卧室PNG。此烟测通过debug newgame直接进开场，绕过标题，原作新鲜开机匹配及当前Web浏览器未做；不声称完整平台/原作逐像素验收。

Timer1帧内校准、完整boot/title/naming RNG基准、入场后共享调用、NPC/战斗旧随机流、全部剧情/通关后/活动及全部Dotzuki平台继续推进。自然v58冻结程序、存档及连接未修改，无新League终端验收；用户原存档未改，未提交或部署，完整复刻目标保持进行中。


### 2026-10-12：Timer1原作单指令周期探针，确认帧内位置差异

沿前轮已实际接通的Timer/ID，继续验证粗帧计时尚缺的CPU相位。在线mGBA文档和官方源码请求连接失败，使用当前真实runner同一 libmgba.so.0.10及配套本地官方头文件；不是因此停工或假定API。新增 firered/tools/compare/trace_timer_instructions_rom.c，经mCore单指令step、mTimingGlobalTime及ARM寄存器记录BPRE实际0800055c启动写、08000568读取、08000574停止写和08000578保存生成低半，ROM/即时档只读加载，校验BPRE rev0头。编译命令、库/工具/二进制哈希及源码保留 assets/recreation-timer-instruction-phase。

初次可执行文件因libzip.so.5未找到而退出127，补齐已有解包库路径后运行；初版把外部step边界PC当成执行中PC，Thumb减4的结果晚了一指令。已纠正为外部Thumb PC减2/ARM减4，并增加before_r4/before_control/before_lower，验证LDRH确实把R4从原值改为timer、STRH使128→0和低半真正变化；first-boy-pc-offset.csv保留早期偏移样本，不作为接受周期。

boy/girl/rival各400帧A15/release16：两次指令CSV、逐帧CSV和最终PNG逐字节相同。boy退出发生第39帧，读取前全局周期1679846067、读值36275，停止指令结束1679846121、停止寄存器36329；girl对应1688553271/43082→1688553325/43136。两条读指令开始到停止指令结束恰为54周期，最终保存低半等于读值、共享RNG已经seed到该值；劲敌无任何这些事件。这里的54是这两个实际调用路径，仍不改成全游戏通用延迟。

单指令结束和runFrame返回边界不同：与旧Lua1200记录相比，只有78个活动Timer端点多2–8周期，所有RNG/control/generated_lower/实际ID字段完全相同；停止以后counter相同。增加同一C runner的runFrame-only控制（boy400帧），逐字段与原Lua完全一致，确认采样端点差异而非把两个采样方法混成同一边界。oracle.json记录比较，不宣称新的step逐帧CSV与旧Lua全字节相等。

再从同一性别选择ready档，经相同周期START/A（女性额外首帧DOWN）推进男女各2500帧，两次指令/逐帧/PNG均完全重放；最终图片实际查看到对应男女卧室角色，metadata gender分别0/1。男性Timer启动指令结束1357372913，女性1357373006，相差93周期；读取指令开始同为1377608039。真实enable完成至read开始的elapsed分别20235126和20235033，mod65536严格等于种子50038和49945；停止均再54周期。两条启动到读取都跨72视频帧，但比72×280896多10614/10521周期，说明整数帧计时漏掉的是事件在帧内的位置。该93/10614/10521只属于这对状态和输入，不能按性别写死补偿或外推所有默认姓名、重试、音频/DMA时机。

本轮是更精确的原作运行证据与可复用工具，未修改game/title/rate/startup运行时，四份源码SHA与前轮2535全绿接受版本一致；不重复宣称新native/Web build、整套测试或浏览器验证。读取前/停止后不同事件点及采样器端点必须分别处理，后续校准不能只给整帧计时加一个固定常数。当前运行时仍是帧级周期供给，完整精确RNG/Timer验收未完成；NPC/战斗共享流、完整剧情/通关后/活动及全部Dotzuki平台仍继续待办。自然v58本轮实测三进程仍活、lead66/资金271404进入第8批准备，没有League终端验收；未介入其连接或修改冻结程序/存档，未提交或部署，完整复刻目标保持进行中。


### 原作 NPC 首次行动与共享 RNG 前置对照（2026-10-12）

本轮使用原作 Pallet outdoor 存档直接恢复每个受控 case，加速验证且保护原档。新增 tools/compare/npc_first_dock_cpu.c、verify_npc_first_dock_rom.py 与 docs/regression-npc-first-dock-rom 固定 CPU trace。实际执行 ROM sMovementTypeCallbacks(0x0839fbc8) 的 LOOK、三种 wander、两种 FACE、RotateCounterclockwise 和固定FACE_DOWN，共8类型×4种子×3模式=96 cases，每例帧0+160回调，总15456行。原Random入口08044ec8逐调用计数，每行共享RNG按计数独立LCG复算；不是另造端口模型生成fixture。

冻结8回调与已完成但未clear的held FACE_DOWN两种模式，前8回调均保留普通movement step0/delay0、零Random；第9回调解除后，对应rng/draws/step/delay/facing严格等于普通case平移8回调。初次可行动回调中LOOK/两轴FACE抽Medium、斜向FACE抽Short，存满额delay；wander抽Medium并同回调扣1；Rotate设置48不抽，固定方向不抽。seed0真实LOOK第1回调draw到24691、delay32，第33回调才第一次转身；wander第1回调delay31，第32回调才第一次pick。因此当前Game在创建对象时预抽的first_dock既消费过早，也使首轮倒计时提前一回调；必须先引入首次可行动回调的pending状态，再把private npc_rng接入共享rng，不能全局文字替换后维持原计时。

最终verifier重新编译probe并完整跑两次，重复CSV逐字节一致且与固定fixture逐字节一致，SHA256 b71307d5fe1700a2c9ac952c65a5aaefc0287a741e35f91d0b0123e0f8c5814c。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、原状态SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b 前后不变。首次采样错误使用Sprite+0x36(第4数据项)读delay，纠正为原SetMovementDelay实际data[3]即+0x34；旧trace.csv保留在ignored artifacts，固定fixture只收corrected。Python wrapper pin初版误把Clockwise地址当Counterclockwise，ROM表断言及时拒绝，修到080616f5后完成全矩阵验收。最终生产Game/title/rate/startup四份SHA仍与前轮2535接受版本完全相同；没有更改运行时，也不新增宣称Linux/Web构建或浏览器验收。

边界：这是关闭中断/QL、非sight trainer的受控原CPU调用，不是自然VBlank、sprite槽顺序、地图首次加载或实际成功行走的全流程；该存档几何下wander尝试被拒绝，不能用此证明成功行走。原代码未patch，后续验收使用临时ROM副本隔离sidecar；未改用户存档、未提交/部署。artifacts为assets/recreation-npc-first-dock-rom/accepted与acceptance.json。自然v58三进程3713170/3713171/3714529本轮实测仍活(约7h14m)，没有重启或连接介入。完整复刻目标保持进行中；NPC共享流/延迟初始化、Timer帧内相位及完整剧情/活动/多平台仍待完成。


### NPC 首次回调延迟初始化与 ReturnToField（2026-10-12）

依据前轮96组原CPU oracle，本轮修改Game：Npc新增first_dock_pending，创建/模板spawn/addobject/camera新对象不再预抽first_dock，删除seed_first_docks及所有地图创建直接draw点。tick_npcs在active/frozen/held guards之后执行首次正常回调，LOOK/Face/Rotate保留完整delay并停止本回调，wander保留Medium-1的同回调首次减法；固定/走动循环不额外停一帧。初次face_animation与原ObjectEventSetSingleMovement对应的QL face记录在实际回调发生，冻结和已完成但未clear的held动作不消费pending。独立npc_rng尚保留，下一阶段再合并共享rng，不能宣称本轮共享流已经完成。

原SpawnObjectEventOnReturnToField创建零Sprite数据、ResetObjectEventFldEffData清除single/held；Game recreate_field_object_sprites据此清除held、正常半步/慢速相位/旧delay，NPC从ObjectCoordinates::port(current)重新定位并等待首次正常回调。Continue已有saved-object/legacy两分支也不draw，保留原记录坐标/方向/序列再重建Sprite。本轮没有加入存档Sprite delay字段：原作ReturnToField也不保存这个fresh callback delay。

新增Game回归：对原CPU固定trace的全部96cases逐字段检查第0–10回调1056行（rng状态/draw次数/delay/pending与初始朝向）；不能把这称为全部15456行Game后续行动对照。另有真实addobject、selected held-face完成保留8回调、clear后draw、sprite重建中途坐标/旧held清理、freeze8回调再unfreeze的测试。旧trainer/wander tests判别pending初始化与转身/pick，首次turn=drawn delay+1，wander首次pick=drawn Medium；跑步sight在初始化后下一回调才wake，walkloops首回调仍开始step。inanimate动画测试先实际运行初始callback，再测试pause恢复；QL Rotate记录初始face+两次重复转向，nurse后次visit包含大厅两个初始NPC face而推进action_index 3→7。

中间完整测试2532通过/4失败/11忽略，四项分别为goldenNPC首轮计时、inanimate测试的隐含已初始化前提、nurse QL新增初次NPC动作索引、Rotate测试把初次face当已转向；均核查原因后修正，未放宽或跳过。新增ReturnToField代码首次编译i16坐标类型不匹配，同时发现native坐标须先转port；修正后专门断言(4,10)重新定位，避免+7地图边框偏移。新增测试local_id为Option需显式unwrap；原oracle RNG测试先误用带fixture seed mixing的new，改用from_native_state使全部4原始种子原值输入。

最终专项npc_ 32通过/0失败；完整监督2284533 terminal exit0，2537通过/0失败/11忽略，208.90s(监督214.00s)。生产Game SHA d94cb0fd986b851cd0369216326b82135d4ec7ce61ff172ffc9d8f6391479e93，与监督job记录一致；Title/rate/startup未变。最终Linux build exit0 13.56s，Web wasm check exit0 17.07s。Golden对照审计：smoke79全部状态不变；sight138中仅15记录NPC字段因首次行动+1回调改变，其他所有状态字段相同。regenerate产生的新fb候选在artifacts归档，因不具备独立画面验收，不覆盖现有fb；仅接受sight的15个NPC状态更新，smoke与所有旧fb保留。golden测试仍是既定with_fb=false，不能据此声称视觉原作对齐。

实际Linux QA用v57 m27e_seeker7.json副本，debug warp至Viridian PC大厅(11,2)，START menu180回调NPC完全冻结，关闭后160回调正常行动，debug save与新进程load保持map/tid/money。原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变；运行binary SHA256 6cabeb24abdc408a933ced375855405ccaa7caa85720a32bc5a34c8aff2d0abb，副本save SHA fb96684c5d64cb8e989d64e5111c41c69cc93d2c899763fada0ac450300523da。大厅/menu/恢复/加载4PNG已实际查看，证明当前过程可运行，不声称自然地图到达、原地图完整渲染保真、浏览器视觉或完整scheduler RNG parity。证据assets/recreation-npc-deferred-init/acceptance.json与logs/QA。

自然v58继续使用冻结旧binary与原活动档，实测三进程仍活，最新lead68/资金327780/rematches51，未介入其debug连接或存档。未提交或部署。下一步仍需把NPC draw并入共享Random并验证VBlank/对象槽执行顺序，Timer事件的帧内相位、完整故事/活动/通关后与全部Dotzuki平台尚未完成；完整复刻目标保持进行中。


### NPC 接入共享 Random 与 Sprite 回调顺序（2026-10-12）

本轮移除Game独立npc_rng字段/fixture seed，首次/后续停留、Look/Face方向、三种wander方向及拒绝移动后redock全都使用Game.rng，与VBlank、场景脚本、野生创建共享。首次pending/frozen/completed-held guards保留。tick_npcs普通AI以实际allocated Sprite ID升序执行，依据原sprite.c AnimateSprites 304–318逐槽callback，再AnimateSprite；不以Npc模板vector顺序消费Random，无allocated sprite的对象不执行普通AI。

新增真实Pallet两个对象deactivate后逆序addobject回归：模板vector A<B仍保留，spriteIDs变为B<A，一次update严格为1VBlank+2NPC首次dock，分别核对第二/第三LCG的Medium值及全局raw/calls。真实statement stub驱动4update，其第一个为VBlank→script Random，后三个VBlank；raw/calls与VAR_RESULT均逐步核对，再冻结两NPC下次只有一VBlank。原CPU96cases的第0–10回调1056行仍全部精确比较，但现在直接针对共享rng。旧方向/停留单体表测试明确冻结其他NPC普通callback，保留身份和碰撞体；多对象顺序、跨script与完整Gameupdate使用独立整合覆盖，未把共享流改回兼容私有流。

初轮full 2534通过/4失败/11忽略211.02s：golden共享rng变化、grass测试以tile取整误判action start、Rock repel返回后额外NPC首dock、新增script测试漏计statement helper的4VBlank。NPC描草测试改以walking_to捕获真正首像素/action发行，保留全部遮挡/像素/前后层断言，固定raw0且实际Gameupdate推进。新增script测试按实际helper的4帧+1业务调用核对，而非把其当直接函数调用。第二轮full2537通过/1失败/11忽略236.46s仍是repel额外5draw；先freeze NPC仍不够，因为helper的ReleaseEnd会真实release。诊断记录证明accepted case调用89/frame4、NPC仍frozen+pending；repel case调用11/frame4，五个active LOOK_AROUND全部从pending/frozen变为正常首dock。最终repel同时断言这5对象完成首次初始化、2selection+5NPC共7业务draw以及含4VBlank的11步LCG终态；没有造敌，没有放宽计数。原accepted85-draw GEODUDE50/PID68499fe3/IV[0,31,13,12,3,8]和transition不再业务draw均保留。临时诊断代码已移除；首诊断编译误写sfx.frame字段而不是frame()方法，已纠正并保留日志。

最终共享stream/full监督2674667 exit0，2538通过/0失败/11忽略192.90s(监督193.13s)。Game SHA 226a7afa714fc717b37d620f31d85cd03cafe0e9a71f79d714bba6bd84c039ed 与监督source_hashes一致；Title/rate/startup均未改。最终Linux build exit0 9.35s，Web wasm check exit0 13.71s。Native最终binary SHA cf47f461c5de92e85c501909af91a067a636cc667daccd97bc060ea57e5e470a；v57副本PC大厅160idle=168共享draw(160VBlank+8NPC)，菜单180callback=180共享draw且NPC完全冻结，关闭恢复行动、debug save/新进程load均通过。原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变；private save SHAb85e13275bdd2e56025da81cb5d43e14fc6d1149f87b360b7d7f50f8eedb5287。4最终PNG逐字节等于已查看的中间运行大厅/menu/恢复/加载图片，不是浏览器或完整原作地图视觉接受。

Golden审核：smoke79记录仅78 rng/rng_calls变；sight138仅137 rng/rng_calls及14NPC状态变；其他全部状态字段原值严格相同。只接受这三类已解释状态，所有旧fb保持，regenerate新fb候选另存artifacts。不是盲目更新整套快照或视觉hash；既定golden对比仍with_fb=false。证据为assets/recreation-npc-shared-rng/acceptance.json、golden-diff、两轮intermediate-full、最终terminal/源码diff和private-native QA。

另获得下一行动的明确原作证据：scrcmd.c455–461 ScrCmd_random读取单个u16 VarGet参数，Random()%max；当前Game27050附近却把它作为lower/upper区间，导入Stmt保留原宏参数。objects/triggers/map_scripts实际共有4处random：3处上界3、1处上界4，涉及Cerulean Lass、Slowbro和Celio/Bill事实对话。pending-script-random.json保留逐路径/参数，运行时修正尚待下一阶段；本轮script测试只证明共享流，不证明旧bounds dispatch正确。BattleScene仍有自己的rng，完整battle共享、Timer帧内事件相位、effect callback时间顺序及全原作scheduler parity也未完成，不能从NPC这一步称完整RNG保真。

自然v58继续只读，三进程最后实测仍活约7h43m、最近lead68/资金338220/rematches51；没有重启、修改其冻结binary或活动档、连接介入。未提交/部署，完整复刻目标保持进行中；下一步先修上述4处剧情random参数语义，再继续Battle共享及完整剧情/活动/全部Dotzuki平台验收。


### 原剧情 random 单上界与四组对话恢复（2026-10-12）

本轮根据scrcmd.c455–461修正Game random：原作单个u16 VarGet上界，结果Random()%max，不是lower/upper区间。通过Vars原生表读取命名/数值变量别名，或解析立即数/十六进制常数；依旧只消费一次共享Random。原US rev0实际余数helper对divisor0返回0但Random仍执行一次，运行时以bound.max(1)保持该二进制行为，不宣称C语言%0的可移植语义。共享NPC/script整合测试改为random VAR_0x8004，设置最大值65535；65535不能当原作直接立即数编码，因为>=0x4000会被VarGet作为变量ID解释。

新增verify_script_random_rom.py直接执行未patch ROM ScrCmd_random0806a5dc、半字节码读取器080698f8、VarGet0806e568、Random08044ec8和原unsigned remainder081e4684，结果020370d0、共享RNG03005000。Unicorn只供应受控ScriptContext/保存和special变量RAM，不供应VBlank/地图scheduler。22raw seeds(含反推Random结果0..15、65534/65535)×20常量/saved/special/VAR_RESULT-self输入=440原CPU记录，每条核对结果/原LCG/Random入口一次/scriptPtr前移2字节/return0。两次完整运行逐字节相同，固定trace SHA c161fb6eb6ba6158bc97709202bb795931b2570ae7423a55e8e9f2c7984c1d77；随后再运行两次逐字节匹配固定fixture，verifier没有覆盖fixture路径。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc前后不变。初探索把65535作为立即编码导致Unicorn无效指针读取，确认该编码是variable ID后改为有效变量value65535，不把非法literal样本收进fixture。

Game回归440条全部经真实statement dispatcher逐字段匹配：显式把首次VBlank推进到原CPU输入seed，oneRandom后再算helper剩余3VBlank，终态为5calls。名称/hex/decimal alias、VarResult作为读取上界再写结果、max0/max1/extreme都覆盖。另运行原已导入4root的13随机分支：Cerulean Lass Sonicboom/Punch/Withdraw，Slowbro snooze/loafing/turned away/ignored，SSAnne厨师salmon/eels/beef，Celio Bill Abra/Goldenrod/milk。每分支核对完整Dialogue原文本label、VAR_RESULT/copyvar，Celio还核对Fame Bill=13、fact3/4/5。

13分支是原场景中的post-greeting ScriptContext checkpoint，不伪装成完整自然剧情。在测试调试中先误以为start_script_at只初始化context，实际上它会立即执行到greeting/lock等待；仅改frames PC不能清除Box wait。已改为直接恢复原checkpoint的frames/wait/已关闭greeting，再让真实Game.update执行实际原语句，没有替代stmt。Celio设置原源码要求的scene7，避免scene0 OnFrame启动初见Celio；这也是原Celio主入口进入BillFact的真正条件。前7基本分支正确、CelioBox阻塞的中间日志保留，未修改生产Box等待逻辑去迁就测试。

最终专项2测试通过(含440rows+13branches)1.93s；全app监督3060500 exit0，2540通过/0失败/11忽略208.47s(监督208.70s)，Game SHA e9c6f44c507d04265f9597ad55417f68314b554ceeb0e142271eddd14ac60c3d与job源码一致，Title/rate/startup未改。Linux build exit0 16.21s，Web wasm check exit0 5.32s；不更新goldens，因为无需接受新回放差异，现有golden检查自然通过。

实际Linux QA用v57私有复制，debug warp至真实NPC相邻格，经正常A交互/前置greeting/随机对话/全部Script释放，4root都通过：Lass选择Withdraw、Slowbro turned away、Chef salmon、Celio Bill first-mon Abra。Celio通过已授权私有fixture set_var(scene7)模拟post-quest，并非声称自然完成Ruby/Sapphire。Native binary SHA21b45a95b0859ffc70659402779b10f93fe738a711e9365e81569d7f95fd332e；原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变；副本save SHA f3438177e559a79148d68ee658424b875ebfee9a9c5cb548a198ab811ca9ae8e。初QA误把text/lines.json当平字典导致KeyError，改读其lines字段；中间Celio截图尚未打完字，最终截图等待dready，4幅最终first-page-ready PNG实际查看，包含命令文本、mon反应、料理与Bill问题首屏。Native只观察每root一个实际随机结果；13完整选择由前述checkpoint测试覆盖，不把两者混成native全组合或完整原作渲染验收。

受控原CPU/fixture/README在docs/regression-script-random-rom；全部日志/中间print截图/最终原档校验/源码diff在assets/recreation-script-random/acceptance.json等。无用户原档改写、无提交/部署。自然v58三进程最后实测仍活约8h28m，lead68/资金350748/rematches51、返回pitstop；未介入连接或活动档。此修正恢复原对话随机分支，完整Battle共享RNG、Timer帧内事件时机/其他effect callbacks与完整剧情/活动/各Dotzuki平台仍需继续验收；完整复刻目标保持进行中。


### Battle 与场景共享 Random 所有权桥接（2026-10-12）

本轮检查Game所有6个live battle安装点(TrainerTower单/双、普通Trainer单/双、wild/Safari、roamer)与single/double update出口，发现额外用Game.next生成private battle seed，之后Battle/Double独立mix seed且战斗业务draw不回写场景。现在single安装时采用完整Game rng(state+audit)，active single update/exit visuals先接当前VBlank后的Game rng、结束立即提交；double update_ui同样先接后提交，且提交先于finish_double取走session。Trainer/Tower/roamer去掉额外seed draw，单打只传当前state作为无draw constructor占位、安装后采用完整共享audit；wild原PID作为enemy数据保留，不再成为独立live combat随机种子。

Double constructor会运行entry_abilities，Trace可在此draw；不能new(seed)后再覆盖rng，否则丢失draw。新增new_trainer_rng内部构造与new_trainer_shared，Game把rng在构造前交入，入口draw立即回写Game；旧seeded公共constructor只用于独立component fixtures，继续复用相同body而保持其既有逻辑测试确定性。两battle的rng字段仅pub(crate)供Game边界交换，不发布外部存档格式。Game caught naming/move-learning回调检查为文本/状态操作，无额外rng调用；暂停期间Game继续VBlank，下一active battle update获取当前owner，而不是从暂停前detached值恢复。

新增整合：实际Game.create_field_wild_mon→wild handoff不额外seed；普通A实战3000回调预算内胜利→field return，逐frame核对VBlank至少一次、按draw delta推进原LCG、active battle rng与Game完全相同且实际战斗存在业务draw，返回后场景沿同一stream继续。Double Porygon Trace对Sturdy/KeenEye两敌构造严格1draw，Game/db同时提交原rand_step(1)，再一次真实Game.update共2calls，构造调用不会被晚覆盖丢掉。focused shared_ 16通过/0失败4.33s。初full2541通过/1失败/11忽略206.70s，仅golden trainer交接extra seed移除后差异；全部业务/剧情/旧battle component tests自然通过。

Golden审计smoke79所有state不变；sight138仅最后3记录rng/rng_calls变，每条计数恰少1，raw是原trace前一LCG状态。其他全部state严格相同、所有旧fb保留；只接受这6个已解释值，新regenerate fb候选单存。最终full监督3652051 exit0，2542通过/0失败/11忽略201.83s(监督208.13s)。source6份SHA均与final job一致：Game49e92873074b458ff83c75b396bdfab12e6b4cf3e30e4be770b23c0e10d8dcfc，Battle b3cfc152152c46deb75117517203b76e6bc4cded3fc2b95b702c86e8e47a1a59，Double be40af3f8df4bf1398eab19c727eea8a014b15787be27e522f4bff62b0a21f79；Title/rate/startup未变。Linux build exit0 17.19s，Web wasm check exit0 24.48s。

真实Linux save-copy QA经实际bag GOOD_ROD USE第一竿钓到HORSEA，进入战斗idle30仅30Game VBlank，共享场景audit观察到实际A攻击的额外业务draw；普通输入完成战斗回Route19。初capture在mode已经overworld但fade尚黑时拍下，补等90回调后最终field PNG正常明亮，battle/settled-return两PNG实际查看；没有改生产fade逻辑去迁就观测。最终binary SHA615e10674021d6d4c2f2fc274fbcb952ba82c202929df43d207b27de1c91786b，源v57 checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变。QA使用独立复制文件和独立debug端口，源档/自然v58不受影响；同阶段初结果打印误用battle.enemy键产生KeyError，不影响已完成QA，最终报告使用实际snapshot结构。

范围：这是live Random所有权桥，不是原作所有battle随机调用或帧时序已经验收。原battle_main.c1577/1589/1607/1621创建Trainer mons以OT_ID_RANDOM_NO_SHINY调用CreateMon；pokemon.c1783–1790实际Random32并对shiny OT重试，这些原创建draw及其时机仍需接入，不能拿删fake seed替代它们。Double入场ability仍在原端口constructor phase发生，准确native phase待后续；动画/效果可能独立随机、Timer帧内事件以及完整scheduler需继续核对。没有新原ROM完整battle录像/CPU时间对齐，因此也不声称全battle parity。文档docs/regression-battle-shared-rng.md与artifacts assets/recreation-battle-shared-rng/acceptance.json、源码diff/中间full/golden/native-protocol保留全部边界。

自然v58三进程最后实测仍活约9h02m，lead69/资金365364/rematches51，未重启或介入其活动档/连接/冻结旧binary。无提交/部署，完整复刻目标保持进行中；下一步应原样补Trainer/roamer创建相关Random业务和入场phase，随后继续动画RNG/Timer/完整剧情与各Dotzuki平台验收。


### Trainer OT 原初始化与双打出场特性阶段（2026-10-12）

普通Trainer队伍的原CreateNPCTrainerParty在CB2_InitBattle、场地过渡结束后创建；固定PID/IV之外还调用OT_ID_RANDOM_NO_SHINY。现新增assign_nonshiny_ot，以原Random32低半优先两次draw生成OT，闪光候选按原xor门槛重试。Game普通单/双Trainer保存pending，过渡期间不draw OT，在第一个active battle callback按队伍顺序通过共享Game RNG赋值。Tower另有原初始化分支，本轮不套用普通Trainer OT；roamer原CreateMonWithIVsPersonality用固定IV/PID、player OT，核对确认重建零draw。

Live double entry abilities从constructor移到全部send-out intro完成后，Trace经过active共享update桥回写；独立seeded constructor保留现有component fixture setup。新增Game测试检查完整Trainer单/双过渡每回调仅VBlank、首battle callback逐队伍OT、roamer零draw、Trace等sendout后再draw。原ROM受控Unicorn执行完整CreateMon 0x0803da54，41rows(25非闪光OT+16player OT控制)，故意闪光候选覆盖一次/两次拒绝；重复两次字节相同，trace SHA fd30bd054e7f3389f132fb1cb5649011ab29a4ed22a9ad0eb2bb77f8c7c8a853。Rust helper逐项对照25rows通过。

初full2543通过/1失败/11忽略206.64s，仅旧rematch cleanup fixture绕过初始化却把新增两OT draw算作cleanup。修正fixture先完成CB2_InitBattle再重置audit，保留原cleanup3/后续4calls断言；没有删除业务draw来迁就测试。最终full监督35041 exit0，2544通过/0失败/11忽略206.68s(监督219.57s)，7份源码hash与job全匹配。Linux build exit0 19.25s、Web wasm check exit0 30.68s；无golden更新。

经授权使用v57私有副本、独立进程/端口warp至Lorelei真实房间入口，原入场walk与正常A交互触发战斗。native观察到最后13transition callbacks每帧仅VBlank，首active battle callback1VBlank+10OTdraw，五只mons预测OT与全stream一致。科拿intro PNG实际查看；原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。初QA误用encounter识别Trainer过渡，改为实际trainer_intro模式；中间失败日志保留。这不是自然完成League；完整过渡范围由Game测试覆盖，不把13native帧说成全部过渡。

完整证据assets/recreation-trainer-ot-init/acceptance.json、源码diff/初final full日志/native protocol与docs/regression-trainer-ot-rom。精确CPU/video phase、entry特性速度排序、PokeballsTrail原Random选边、动画effect RNG及完整剧情/活动/平台验收仍待推进；本轮不声称全部battle或完整复刻已达成。原长期v58未重启/未介入活动存档，最新日志lead69、资金379980、rematches51。无提交/部署，完整复刻目标继续进行。


### PokeballsTrail 原随机选边与共享流阶段（2026-10-12）

上一轮Trainer OT/出场phase已验收，本轮继续审查发现Game.start_trainer_battle仍用play_frames&1代替原PokeballsTrail_Main Random&1；旧M729为保持battery战斗结果规避原draw，这是历史兼容替代，不能保留为最终复刻。现创建trail不draw，live step_shared在body_frame=1之后的Main(第2body callback)通过共享Game RNG消耗一次Random，之后所有crossing/end无选边draw。Init/两次灰闪/交接保持原端口phase，单独component step仍可固定side用于既有运动素材测试。

原BPRE delay table定位Main0x080d144c；受控Unicorn执行原Main/memcpy/Random0x08044ec8不改指令，FieldEffectStart0x08083444拦截记录五次原gFieldEffectArguments，不执行效果renderer。260seeds共1300spawn rows每case恰1Random，交替侧/起点/Y/延迟全匹配，重复两次字节一致，fixture SHA403a1c6ac47d18cbbce83d063578cce7e74059f22f6c6bf656665c3d0138cc1f。Rust对应1300rows并核对Init/end零draw，专项1通过0失败；Game五seed完整Trainer过渡检查Main1VBlank+1side draw、其他回调1VBlank、OT仍pending直至handover，专项1通过0失败0.95s。上一轮Trainer OT测试明确计入Main选边，继续验证OT不提前。

完整app监督140685 exit0，2545通过/0失败/11忽略203.89s(监督211.98s)，8份source hashes与job匹配。Linux build exit0 7.98s、Web wasm check exit0 14.38s；没有更新golden以隐藏原draw差异，现有golden自然通过。使用已授权v57私有fixture仅删除Rick defeated marker，warp至原ViridianForest Rick相邻格后正常A交互。90个native观测transition callbacks中Main在frame35恰多1draw，其五起点[-16,256,-16,256,-16]与共享state606640944预期一致，其余callbacks只有VBlank。midtrail PNG实际查看，源checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，native binary SHA f3b8fd8414140f75053c674daba2af1c5647cf7f83d75426041eeeb18d55cbba；副本独立进程已关闭，未介入活动v58。

证据docs/regression-trail-random-rom与assets/recreation-trail-shared-rng/acceptance.json、原CPU矩阵/源码diff/native protocol/完整测试日志；M729 notes补注历史替代已废除。范围是原选边Random与ported task phase，不宣称FieldEffect完整renderer、精确原CPU/VBlank排序或自然全剧情通关已验收。entry特性速度排序、动画effect RNG、Timer帧内时机及完整剧情/活动与各Dotzuki平台仍需继续。无提交/部署，完整复刻目标保持进行中。


### 双打入场特性顺序与候选随机消耗（2026-10-12）

本轮依据原battle_main.c2856–2891 TryDoEventsBeforeFirstTurn核对：native ids[0,1,2,3]按GetWhoStrikesFirst(...,TRUE)两重pairwise排序，同速每比较一对新Random&1；ON_SWITCHIN天气按速度排序，随后Intimidate/Trace按native id扫描(battle_util.c2217–2290)。DoubleBattle此前固定Player0/Player1/Enemy0/Enemy1交错weather/Trace/Intimidate。现初始entry独立三个pass，天气速度排序、威吓native id、复制native id。live仍等sendout结束，standalone仍可constructor immediate setup但使用相同正确顺序；没有为保持旧component RNG而保留错误顺序。

Trace此前不管候选总是draw，现恰两名活着且ability非NONE候选才draw；单候选直接取、零候选保持Trace。原TraceActivates script3932–3936仅打印/end3，不再对复制得到Intimidate立即降攻击；换人entry同样先weather/原Intimidate再Trace，移除调用者第二遍威吓。Double eff_speed补原weather×raw→stage→Thunder Badge110%→MachoBrace/2→paralysis/4整数顺序，Game普通/Tower双打安装传FLAG_BADGE03_GET到独立speed_badge，原攻防BadgeBoosts不滥用。Quick Claw保留现有random_turn_number比较；其初始跨battle值仍未核对，不能声称此分支全原对齐。

新增3tests覆盖不同速度天气覆盖及weather→Intimidate→Trace消息顺序、初始/换人复制威吓不再激活、全同速6次fresh pair draws、Trace0/1/2候选及fainted排除、weather/stage/badge/brace/paralysis整数值。初full2546通过/2失败/11忽略213.50s：新文本断言错找ATTACK fell改查实际INTIMIDATE；旧Game共享Trace fixture真实有一对同速，补原pairwise tie draw预期，保留此同速场景并逐步LCG验证VBlank→tie→Trace，未改速度规避。最后full监督320816 exit0，2548通过/0失败/11忽略208.19s(监督227.15s)，8份源码hash与final job一致。最终Linux build exit0 3.16s、Web wasm check exit0 3.58s，goldens未改。

Linux native受控v57私有copy只移除Twins defeated marker，并设置玩家慢Drought/快Drizzle ability+speed fixture，在Route14原NPC正常A交互经真实sendout，intro天气0，完成entry永久sun2，验证快Drizzle先于慢Drought覆盖；最终binary SHA3acb9a464cbcaf90f20f5be68338dbe3b741176832544ed885cc21dee856c195，final Twins PNG实际查看。初落点在训练师视线内，face(up)失败后改侧面相邻格(11,51)正常交互；没有改生产输入/视线去迁就测试。原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，副本独立native已退出，不触碰长期活动v58。这不是自然获得合法天气队伍或自然全流程验收。

证据docs/regression-double-entry-order.md、assets/recreation-double-entry-order/acceptance.json/source diff/初final full日志/native protocol；前一OT README更新后续排序状态。本轮为原源码支持的语义与随机消耗修正，没有新增original CPU oracle。特性目前在sendout结束时一次应用，原逐条battle script等待/动画回调、Forecast/复杂同时换人的全局armed flags、QuickClaw初始状态、精确CPUphase与完整renderer仍需继续；完整剧情/活动/各Dotzuki平台验收仍未完成。无提交/部署，完整复刻目标保持进行中。


### 双打入场提示、等待与动画阶段（2026-10-12）

上轮正确的entry排序仍一次性应用所有effects后立即Choose，入场messages滞留首turn。本轮增加DPhase::Entry，在两侧sendout materialization完成后排序并分开weather/逐目标Intimidate/Trace事件，事件到达时才变更状态；各提示耗尽后才开放Choose/bounce。按现有battle control-code printer显示，A/B只加速glyph不跳过固定wait；Entry不接受menu动作。Trace接short pause32+waitmessage64；天气打印/controller后接General_Rain/Sun/Sandstorm；威吓General_StatsChange先于text、原attack-minus-one参数22与实际目标species，再waitmessage64。四battler动画绘制复用Focus Punch路径，转发动画SFX。新MoveAnim.set_table_arguments仅pub(crate)，不改存档。

3新tests验证天气逐页覆盖/动画/菜单阻塞、威吓两目标分别变更、held A不能跳过Trace pause/wait。初live_ focused31通过2失败45.22s仅old settle_intro在Intro退出就当已ready。首full2539通过12失败11忽略220s；全部是旧UI/Game/Tower fixture四次A后立即选招、旧helper结束却要求血条clock0、或要求已显示的entry消息留在首回合。统一真正等待Entry/血条落定；两专项血条slide tests显式单独归零clock，保留原位置和21/43frame断言。原message断言检查生成后再检查Choose queue空，不把新队列消费迁就成泄漏。第二full2551通过0失败11忽略194.29s，仅证明当时source，随后原文本修正另跑final。

Native初截图揭示sun caption超长单行裁切，按原battle_message.c263/279/284/285改原显式newline/天气措辞/Trace对手名称与prefix/能力名spaces，威吓使用原cuts措辞。最终native save-copy回归仍Route14原Twins交互，受控副本仅去掉Twins defeated marker并设置快Drizzle/慢Drought能力速度；观察weather0→1→2和完整两入场pages，最终What will行动prompt无残留；原v57 SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变。final rain/sun/menu三PNG实际查看，均显示完整两行。final native按5callbacks采样，275/380callback观察计数是该fixture记录，不当作原ROM精确时长；binary SHA02e123094d85995dd67b91d3ae9d7baf870280bb218d37669e17cea682acb870。副本进程已退出，未介入长期v58或用户活动档。

最终full监督634020 exit0，2551通过/0失败/11忽略215.47s(监督226.16s)，9份source hashes与job一致。final Linux build exit0 2.81s、Web wasm check exit0 11.81s；golden未改。原脚本来源battle_scripts_1.s3918–3924/3932–3936/3979–4019、setgraphicalstatchangevalues/STAT_ANIM_MINUS1=22；本轮没有original CPU oracle。证据docs/regression-double-entry-pages.md、assets/recreation-double-entry-pages/acceptance.json、初/二/final logs、source diffs/native protocol与三最终截图。

范围：已修复入场提示被跳过/滞留与天气文本裁切，逐页语义和现有动画路径验证；精确printer registration/pause先后、威吓mutation相对pause、空/guarded扫描、original控制器/逐指令返回仍待原trace；Forecast/form callbacks、动画private RNG共享流、复杂armed statuses未验收。Standalone seeded component constructor仍immediate，旧prequeued fixture消息没有live typed animation计划；生产Game全部双打走shared path。本轮不声称完整renderer/自然合法天气队伍/自然全剧情通关或完整复刻。无提交/部署，完整复刻目标继续。


### 战斗 MoveAnim 共享 Random 所有权（2026-10-12）

本轮核对MoveAnim两个已实现Random入口：script sprite creation的MoveAnim::random与运行中sprite callback的AnimCtx::random。此前二者虽互相共享u32，但来自按label/turn混合的固定private seed，动画消耗不回写Battle/Game。增加累计rng_calls审计和tick_shared：每回调采用Battle当前完整state，执行同一tick body，再按本回调实际draw delta推进owner审计，debug断言最终raw state相等；无额外seed draw。单打move_anim、双打Entry weather/stat动画与Focus Punch setup全部接共享battle owner，已有Game bridge继续包含VBlank/回写；paused animations下一回调采用中间field/business消耗。standalone tick保留确定性fixture seed，未改既有动画算法/素材捕获。全仓MoveAnim调用检查其他用途是preview/fixture或SFX引用，生产Game当前相关路径为这三处。

新增3tests：4seed随机splat variant→x→y三draw原顺序和实际affine/jitter；WishStar第3回调生成starlet、ctx恰2draw；动画暂停跨7个外部draw和随后VBlank，第二splat使用最新owner，不恢复旧private流。focused3通过0失败0.01s。完整app监督798547 exit0，2554通过/0失败/11忽略206.84s(监督219.83s)，9source hashes与job匹配；Linux build exit0 6.96s、Web wasm check exit0 16.00s，golden未改，全部component captures自然通过。

真实native save-copy QA保留源v57，受控副本仅将lead首move设为FLAIL，经真实GOOD_ROD USE第一竿钓到HORSEA Lv13，正常输入战斗并返回Route19。92个FLAIL observed animation callbacks核对每draw delta的原LCG；仅frame30有1VBlank+2随机splat draw，before3621553934→after3596680571严格三步；其他观察回调仅VBlank。native FLAIL随机splat与settled field-return两PNG实际查看。source checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA9cbc9bcae4b58c69b19cc8dc95f01fbb6d278c75223ebfbde8f7212194ee6cb1，私有native进程已关闭。注：FLAIL为受控Charizard招式fixture，非声称自然获得合法Charizard招式。此前commentary中文招式称呼不准确，以FLAIL原标识和协议为准。

证据docs/regression-animation-shared-rng.md、assets/recreation-animation-shared-rng/acceptance.json/source diff/focused/full/native protocol；上一阶段Entry docs更新桥接状态。原算法参考AnimHitSplatRandom(battle_anim_normal.c944–957)、AnimWishStar/MiniTwinklingStar(battle_anim_effects_3.c2077–2160)、random.c，但本轮无original full CPU/scheduler动画oracle。这是所有已实现MoveAnim Random入口的所有权/计数桥，不是原所有sprite/task算法或exact callback phase已验收。专用ball/evolution/field动画另需审查；普通双打攻击的完整动画路径仍缺失，应继续实现，完整剧情/活动与各Dotzuki平台也仍未验收。无用户原档改写、无提交/部署、未介入长期v58；完整复刻目标继续。


### 双打普通行动控制器与消息续执行（2026-10-12）

为接普通攻击动画，先核查发现live Double在第二名玩家选择后通常同步算完4名actions，只有Focus/EXP/learning会挂pending_turn；后续PP/Random/HP/残余都在前面消息结束前结算。新增live_action_callbacks(仅Game shared constructor启用)，将原pause_turn_for_learning扩大为pause_turn_for_controllers，保留包括Ask在内的reward条件；普通action/item/switch产生消息后保存原actions/order/next，消息消费完成再继续下一行动，末尾残余只一次。Standalone seeded component继续原同步API，不把它当真实UI时序。另发现selected player switch只entry_intimidate，漏weather/Trace，改用同对手相同entry_abilities。

2新tests覆盖第一人PP已花/另3人未花、20无inputUI回调无later RNG/残余、page后4人各花1PP且turn/residual恰一次，以及玩家换人Drizzle已起但partner PP未花；加既有live learning focused共3通过0失败0.33s。完整监督974455 exit0，2556通过0失败11忽略195.15s(监督202.12s)，9源码hash与job一致。Linux build exit0 6.82s、Web wasm check exit0 10.30s；没有改golden。

Native受控v57私有copy移除Twins defeated、lead首move设GROWL与两玩家独立速度，原Route14 NPC交互/两次选择进入第1action。45idlecallbacks严格45VBlank、raw LCG45step，partner PP及双方HP不变；正常A翻完本action后partner才花1PP。源档SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHAb2ba117e8d001bab5ad93af76509f302613d6640dd453eaa367a72ce60f07629，私有进程已退出。证据docs/regression-double-action-callbacks.md、assets/recreation-double-action-callbacks/acceptance.json/source diff/full/native protocol。未声称本stage完成普通双打动画：单招内target/hit/secondary/HP计算仍同步，需要真正动画/伤害阶段和原脚本callback边界；完整剧情/活动/平台目标继续。无提交/部署。

中途用户询问其他PR跟进，已只读检查当前repo无open且PR1已merged，再发现dotzuki82与open-pokered143/144/147等open。144有PC数量输入回归失败，147原日志IWRAM预算链接失败，143检查绿但仍open，82构建绿/一个docs review失败且workflow未完拿不到log。已向用户索取具体PR，尚未改其他repo/评论/merge或把检查状态当作代理停工原因。完成本地stage记录后仍保留完整复刻goal。


### 双打动画flank坐标与自我目标素材属性（2026-10-12）

继续审查普通攻击动画前置发现MoveAnim defaults仍single centres(72,80)/(176,40)，Double渲染人物已在four positions但Focus准备/Entry粒子、坐标任务仍读single。新增pub(crate) bind_double_pair在新动画首回调前按玩家/对手实际flank绑定；原battle_anim_mons.c31–48 sBattlerCoords literal双打为(32,80)/(200,40)/(90,88)/(152,32)。Focus按named slot，Entry Intimidate按真正target slot接入。另pic_offset_y_side/mon_pic_size_side的ANIM_TARGET此前永远读attacker另一side species，即self-target读错素材，改按真正battler_slot_of选species/front-back attrs。新增double debug anim当前label/frame/actor/anchors，方便CPU/native场景对齐，无产品UI变化。

3新tests包含8个对手侧actor/flank组合literal坐标、两side自我目标素材、Focus四构造与威吓第二target caller binding。pair专项1通过0失败0.00s、wiring1通过0失败0.21s，第三self属性由full覆盖。完整监督1222206 exit0，2559通过0失败11忽略191.43s(监督215.20s)，9源码hash与job一致。Linux build exit0 5.91s、Web wasm check exit0 27.83s；golden未改。

受控v57私有copy只去Twins defeated/设置GROWL与右玩家FOCUS_PUNCH和速度，原Route14交互/选择触发Focus准备；实际actor player1、attacker/target self[90,88]、pair右[90,88]/[152,32]。最终按每callback观测frames0–11，从General_FocusPunchSetUp0–3进入EndureEffect4–11，全程同actor/anchor，无普通action PP支付。初用固定frame12/18拍摄仅看到晚期28、没PNG；改短按键后0–3仍无可见粒子，原因采样把child label当作动画结束，现按actor继续跟踪原call链、入选择前另等60callbacks血条落定。没有改生产动画去迁就采样。最终frame6/9 native PNG实际查看，右Oddish旁出现Endure/Focus准备粒子，四血条正常落定；这是当前native渲染定位检查，不是原ROM framebuffer差分。源checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，binary SHAbea1b29f6b8b2873e8cb19eb99c6b64f9abf1041655779f09373ac644993dd47；副本进程已退出。Oddish FocusPunch为受控fixture，非自然合法招式主张。

证据docs/regression-double-animation-anchors.md及assets/recreation-double-animation-anchors/acceptance.json/source diff/所有中间native协议/PNG/final full日志。范围仅当前两side selected pair/单actor general animations；普通双打攻击完整动画仍未接，同side独立伙伴/ANIM_*_PARTNER身份需扩展解释器两anchor模型，原CPUphase与全4人palette/renderer未验收。完整剧情/活动/平台目标继续。无提交/部署、原档未改、长期v58未介入；PR询问尚待用户具体链接，不擅自改其他repo或merge。


### 双打动画四个角色身份与独立运动/调色板（2026-10-12）

将当前两 anchor 模型扩为原生 ids0玩家左/1敌左/2玩家右/3敌右，通过 bind_double_participants 配置实际 attacker/target 与四个物种。脚本和 AnimCtx 回调按伙伴 XOR2 寻址，目标可为自己/同侧角色；图片尺寸及偏移按真实 species 与前/背图。ShakeMon/Mon2、SlideOffScreen 可写伙伴，全体横向震动在双打写四位置；位移/旋转/隐藏独立保存。ScriptFade 改按真实 attacker/target，并支持双打两伙伴 palette bits；双打入场/Focus 构造绑定四个物种，四张人物图各自读取位移、隐藏、旋转、染色。调试保留 actor flank pair 并增加四个 anchors。

4 新 tests：16 个 attacker/target 组合覆盖四角色/物种尺寸/仅伙伴震动、防守伙伴 Slide 回调、同侧目标渐变、伙伴 palette selectors。伙伴专项2通过0失败0.02s。第一轮全量2560通过1失败11忽略，为旧 Focus assertions仍只读两位置，已改实际id；最终监督1660085 exit0，2563通过0失败11忽略210.32s（监督214.04s），9源码hash一致。Linux最终build exit0 3.56s、Web wasm check exit0 3.57s；golden未改。

最终native v57私有副本经原Route14双子交互和菜单进入右侧Focus准备，12观察callbacks保持self[90,88]与原四位置，lead40/partner20 PP尚未支付；最终frame9 PNG实际目视，粒子在右Oddish，四血条落位。原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，最终binary SHA256 45a82e10225ea75fd6435f73edf86037fa00f0a299c4221d35a70590583d8a23；私有QA进程已退出。Oddish FOCUS_PUNCH为受控非法招式fixture，不声称自然合法获得。

证据 docs/regression-double-four-roles.md 与 assets/recreation-double-four-roles/acceptance.json/source diff/final全量日志/native协议/PNG。范围为现有双打general动画四角色绑定；普通攻击动画生命周期、单招内部控制器、缺席/倒下伙伴可见性、完整monbg及原CPU/帧缓冲对照仍需继续。完整剧情/活动/平台复刻目标保留，无提交/部署、原存档未改。


### 双打单目标攻击真实暂停、血条与粒子层级（2026-10-12）

依据原BattleScript_EffectHit把 strike_once拆成命中检查/伤害计算/应用保存结果。Game shared Double单目标非multi命中现在保存 typed payload并运行Text→Animation→AnimationController→Healthbar→DataHp→AfterHit；crit/spread/Band等计算等文字结束，动画使用Game共享RNG，HP/secondary/contact和后续行动不在动画前算完。血条使用原CalcNewBarValue(...6,1)整数/Q24.8与原始currValue像素floor；显示先走、真实HP到DataHp才更新。AfterHit之后继续本action的结果及pending_turn，无行动回放/预先算4actions。Standalone同步组合三段保留。补普通move SFX/四角色cry、strike debug；另修createsprite取实际角色30/40/20/50优先级，双打移除所有粒子统一按actor校正，覆盖同侧/右侧目标。

5新增tests覆盖文字和动画RNG边界、STATIC等接触延后、HP/partner PP保持、同侧目标、4actions串行与residual一次、native HP步长/Q8与16组合priority。首轮2563通过4失败11忽略，为旧Game fixture同步KO/page-only假设；改为驱动真实控制器，保留EXP/PP写回/win/Tower原checks并增加选定后尚未KO断言，4专项通过。后续监督2096562的运行显式终止已确认活跃测试2096589，以修复新发现priority问题；exit101与原因保留，不算通过。最终监督2139586 exit0，2568通过0失败11忽略206.45s（监督209.56s），9源码hash一致；Linux accepted build exit0 3.00s、Web wasm check exit0 4.33s，golden未改。

真实Route14 Twins native v57私有copy，受控lead FLAIL/满HP与partner GROWL/速度，经正常交互/菜单到首击：227callbacks，敌方真实HP61直到DataHp前不变，血条45callbacks到17，再提交HP17；partner PP40未支付。观测动画frame29仅一次额外Random为1VB+2draw，raw 714587862→241061347严格LCG3步；Healthbar每callback仅VB。最终frame40/halfway healthbar PNG实际查看，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，binary SHA256 a11b332882063a3bb15ca76316b9857f723a15c2927398aa69f8997cd24a5d00，私有进程退出。Fixture招式不声称自然合法获得。

证据docs/regression-double-strike-controller.md与assets/recreation-double-strike-controller/acceptance.json/source diff/accepted全量日志/native协议/PNG。尚缺多目标、多段/Explosion真实暂停、状态强化动画；DataHp后secondary/contact仍集中应用，待拆crit/result原waitmessage和moveend、hitanimation/effectivenesssound、Substitute/monbg与特殊脚本时序，完整原CPU/帧缓冲oracle未验收。完整剧情/活动/全部平台goal继续，无提交/部署、用户原存档未改。


### 双打要害/结果提示的原64回调等待（2026-10-12）

对照BattleScript_EffectHit和Cmd_critmessage/resultmessage/waitmessage，将apply_prepared_strike拆成HP提交与finish_strike_effects。保存CommittedDoubleStrike及替身命中上下文，live新增CriticalRegister/Wait、ResultRegister/Wait、Effects；真实HP先提交，rider/contact/items/faint_pass等结果提示完成后再执行；无MSG_DISPLAY对应提示不制造64等待，按键不能pop active controller，后续action PP/RNG继续挂pending_turn。Standalone同步组合两段，原消息顺序保留。Game BattleLearnPage增加只读script_wait_finished；招式waitmessage在64th计数Ready当回调推进，不误等完整页面自己的return callback。

3新tests包含原seed7 THUNDER_PUNCH→Water/STATIC的真实crit+super effect各65typed callbacks(1controller+64wait)、持续A不能缩短、RNG/status/partner PP全程不提前；seed1中性非crit跳过两个wait；破裂Substitute保留本次命中doll guard不误触发rider/STATIC。旧FLAIL→STATIC测试加强DataHp先提交、contact等结果wait后。初focused8通过1失败，为66callback边界；修正Ready使用后focused9通过0失败0.37s。完整监督2438506 exit0，2571通过0失败11忽略212.60s(监督220.86s)，9源码hash一致；Linux8.14s/Web wasm9.45s exit0，golden未改。

Native v57私有copy受控WATER_GUN/满HP与partner GROWL、速度，从Route14原Twins交互/菜单，441callbacks观察真实HP61在DataHp提交0后打印效果拔群；完整文字后恰65callback，结果register/wait阶段每次仅VB且raw LCG逐步一致，partner PP40未支付，到Effects才进入后效。此次无crit，要害由seed7组件覆盖；result-full-text.png实际目视，空敌血条/未消失人物/完整提示。源checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 e7ddb39da3fe9e7fdadce7e9787a5956055d364069215892968bf0b567b5ae9a，私有进程关闭；招式为受控fixture，非合法自然获得声明。

证据docs/regression-double-hit-result-waits.md与assets/recreation-double-hit-result-waits/acceptance.json/源码diff/full/focused/native协议与PNG。仅已接入live单目标命中，Effects内rider/faint/contact/items还集中执行，待拆状态提示与各后效脚本等待；多目标/多段/Explosion、状态动画、Substitute fade、hit/effectivenesssound、完整monbg和特殊脚本时序及原CPU/帧缓冲phase未验收。完整剧情/活动/所有平台goal保留，无提交/部署/用户原档修改。


### 双打后效提示、延后同步与接触/道具阶段（2026-10-12）

对照原Cmd_moveend目标SYNCHRONIZE→ON_DAMAGE→攻击者SYNCHRONIZE及状态/特性waitmessage64，把finish_strike_effects分为rider/user HP/faint announcement/contact/attacker item/tail helpers，Standalone同步组合保留旧API顺序。Live单目标每个阶段发出的提示保存后逐条打印/等待64再续执行，不把接触roll、同步反射、Shell Bell等道具与下一action一起提前算完。Live在rider/contact调用中仅暂存SynchronizeRequest，等对应目标/攻击者阶段再处理，捕获槽调用后清空；保留Bell record和各阶段payload，无命中回放。debug增加post_resume/cursor/sync queue/statuses。

3新tests证明Poison Fang+Serene Grace→目标Sync反射在目标提示65typed callbacks之后、反射提示再等待；seed0 Scratch→Flame Body烧伤后，actor Sync及Bell依次等65callback返回，持续A不跳过且RNG/HP/partner PP保持；Rough Skin提示期间Bell不heal。旧FLAIL及crit waittests加强明确区分rider与contact阶段。focused12通过0失败0.36s；完整监督2832264 exit0，2574通过0失败11忽略204.17s(监督219.01s)，9源码hash一致；Linux7.24s/Web wasm3.07s exit0，golden未改。

Native v57私有copy经原Route12情侣训练师交互/菜单，受控Scratch/Growl/速度和受伤lead持Bell，真实NPC Nidoran POISON_POINT首个idle offset0触发，无RNG设置/NPC能力改写。580callbacks，Contact恰1VB+1Random模3，raw 1598598119→2346971945 LCG2步；完整提示65typed callback期间actor HP150/partner PP40保持，wait只VB，到AttackerItem才HP157。contact-full-text/after-shell-bell PNG实际查看；源档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 088e1dfd81a0fbb44fda6fe7a2fb9d1327f387608f19d8900dc8496d2a0fa1ad，私有native退出。Fixture非自然获得声明。

证据docs/regression-double-post-hit-stages.md及assets/recreation-double-post-hit-stages/acceptance.json/源码diff/full/focused/native协议与PNG。还缺每种效果内部status animation/icon、recoil/heal HP控制器、faint动画/经验脚本（目前登记仍在tail之后）、免疫扫描、secondary/stat/trap旧tail原顺序，多目标/多段/Explosion/状态动画和完整monbg与原CPU/framebuffer oracle未验收。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打后效状态动画及延后图标发布（2026-10-12）

依据原statusanimation→print/wait64→updatestatusicon/waitstate及LaunchStatusAnimation attacker==target宿主，记录真实变化对应的Typed StatusVisual与消息位置，live捕获后先MoveAnim状态表（五major+confusion/infatuation）、自身四位置binding/shared RNG/SFX，再状态提示65typed callback，major在StatusIcon发布旧badge到新badge后等待控制器；volatile保留原主要badge，Substitute/半无敌跳过movie但不跳过必要caption/icon。无从文本猜状态，免疫提示无视觉事件，battle逻辑状态与健康框显示状态分离。debug增加status_visual/visible_statuses。

4新tests包含五major×四位置20组合、old icon贯穿动画/等待、partner PP保持、Sub/semi gates、confusion/cute保留Burn badge、Zap Cannon100%→Limber prevention无movie。初focused14通过2失败，新fixture先设Burn再捕获及错把Poison Fang+天恩当100%；修fixture后focused16通过0失败0.94s。上一阶段docs/生成脚本“必定”更正为本表30%×2=60%、seed1实际命中；生产概率逻辑未改。完整监督3402768 exit0，2578通过0失败11忽略191.35s(监督201.58s)，9源码hash一致；Linux10.13s/Web wasm4.30s exit0，golden未改。

Native Route12原情侣与Nidoran Poison Point，v57私有控制Scratch/Growl/装备/速度，首次offset0，681callbacks、98movie/controller observations。主角Status_Poison在[32,80]变色/抖动；movie及caption65typed回调无PSN，StatusIconController后才PSN，Bell随后HP150→157，partner PP40保持，Poison movie/caption每frame仅VB且raw LCG正确。frame16/完整caption/published icon三PNG目视。初native误把旧Some(None)当有badge，修验证器接受两无badge表示后通过，失败协议保留；源档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 bf1e49266dc77c6a509b53fcb68982e480adcbf9535756d5549c129a2e33a25d，独立进程退出。Fixture非自然获得声明。

证据docs/regression-double-status-animation.md及assets/recreation-double-status-animation/acceptance.json/源码diff/full/focused/native协议与PNG。范围仅live单目标后效，主状态技能/残余/不能行动状态控制器、NoAnimations开关、完整status sprite/task/monbg及原CPU/framebuffer phase未验收；反伤/回复HP、faint/EXP、旧tail顺序和多目标/多段/Explosion/强化技能动画仍需继续。完整剧情/活动/全部平台goal保留，无提交/部署/原档修改。


### 双打反伤/吸血/污泥浆/粗糙皮肤及贝壳之铃HP控制器（2026-10-12）

按原DoRecoil/AbsorbUpdateHp/RoughSkin healthbar→datahp→caption，ItemHealHP_Ret HeldItemAnimation→caption/wait64→healthbar→datahp，新增typed PostHpPlan在真正修改前挂请求；显示bar用原整数/Q8，真实HP及Bide/伤害桶/faint标记只在PostHpData提交。Bell self四位置General_HeldItemEffect、原两行回复提示、65typed等待后bar，提交后record清零、不消耗item/重复提示。无游戏状态回滚/命中回放，Standalone原即时API保留，shared RNG动画先于后续行动。

3新tests验证TakeDown/DoubleEdge/Absorb/Ooze/DreamEater五路bar期间HP和记录/partner PP保持、提交只一次，Recoil passive不影响Counter但Ooze更新特殊桶；Bell movie/caption/bar/datahp完整链；RoughSkin过量完整Bide不改class buckets、Bell不能复活。旧2controller checks实际驱动bar。focused19通过0失败0.95s，完整监督3890303 exit0，2581通过0失败11忽略203.26s(监督217.60s)，9source hashes匹配。Linux7.01s/Web wasm7.03s exit0，golden未改。

Native v57私有copy正常Route12情侣交互/菜单、真实Nidoran POISON_POINT，受控Scratch/Growl/速度及受伤持Bell。1187callbacks、239item movie observations、65typed heal caption、8heal bar callbacks；真HP150直到DataHp才157，partner PP40保持，raw LCG逐步验证，caption/bar只VB，movie共享真实Random。frame60 item/caption-before-heal/after-data三PNG实际目视。原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 db878f3a8d840c895e66c30c70c2dc2f0a0c333ba3b250d92f343ddb18a9e894，独立native关闭；fixture非自然获得声明。

证据docs/regression-double-post-hp.md及assets/recreation-double-post-hp/acceptance.json/diff/full/focused/native协议PNG。未完成faint/EXP tryfaintmon原控制器、主技能/药品/residual HP、免疫/旧tail顺序、多目标/多段/Explosion、NoAnimations/monbg/原CPU-framebuffer差分，完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死动画及招式收尾后的经验边界（2026-10-12）

Typed faint event对应实际倒下位置；原playfaintcry/pause64、玩家5px下沉与敌方隔两回调8px图块行裁剪、销毁图片并隐藏健康框、清除主要异常/Bide、倒下/空提示后返回后效。换入恢复该位置显示。3新tests覆盖原sprite回调、濒死期间后续PP保持、反冲倒下清状态、接触前不发经验而moveend后才登记。旧RoughSkin保留damagehp完整Bide断言并纠正faint cleanup后应清零。

初版错误把EXP放在tryfaintmon中，进一步对照原battle_util HandleFaintedMonActions及HandleAction_TryFinish后纠正：倒下movie在接触前，经验在moveend后；先前docs将faint/EXP笼统称作tryfaintmon控制器不准确，以本记录为准。初版focused/native通过仍不验收；已确认存活的完整子进程110426显式终止exit-15，所有初版证据保留invalidated-v1。

最终focused21通过0失败0.98s；完整监督163666 exit0，2584通过0失败11忽略193.01s（监督 193.17s），9源码hash一致；Linux15.61s/Web wasm3.82s exit0。Native Route14 Twins私有v57受控WaterGun/Growl/速度614回调，pause64、图片与框隐藏、接触/道具/tail后才经验提示、partner PP40保持，LCG逐步核对。slide/hidden/experience三PNG实际查看；binary e17b2820ea039cd699acda3f0a0f5830e76ca4c33d17ac95055df885a8522138，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native关闭。受控非法招式fixture不代表自然通关。

证据docs/regression-double-faint-exp.md、assets/recreation-double-faint-exp/acceptance.json/diff/full/focused/native。SubstituteToMon前置、特殊形态坐标、完整FaintClearSetData易失状态/friendship、主技能/药品/residual HP、免疫/旧tail顺序、多目标/多段/Explosion、NoAnimations/monbg/原CPU帧缓冲仍待完成；完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死易失状态清理与Transform持久化边界（2026-10-12）

对照Cmd_cleareffectsonfaint/FaintClearSetData，新增clear_fainted_battler复用于live FaintClear与尚未登记的atomic faint：清主要状态/等级、已表示的status2/3与Disable/Protect flags、firstTurn2、最近招式/Choice/resource标记、恢复当前species属性；保留physical/special damage及来源、战斗mon身份/招式/能力。只解除倒下者拥有的trap/wrap/attract，其他角色LeechSeed位置/无关标记不动。Transform清status2flag但保留pre_transform/party_moves元数据，persistent/restore_party_moves避免临时同名PP写回。

3新tests覆盖四位置清理/伤害记录保留、跨位置关系按owner解除、Transform倒下仍写原招式PP。初compile失败为测试BadPoison不存在；随后fixture错误导致1通过2失败（阶段默认0而非原字节6、手工SCRATCH不是party真实招式），修fixture后3通过0失败0.18s。第一轮full2586通过1失败为旧Perish期待residual后保留计时器；加强为ent_perish跳过保留1、faint cleanup后清0、仍无PERISH重复提示。测试误传dex造成一次compile失败后修正签名，两失败日志保留。

完整监督340957 exit0：2587通过/0失败/11忽略，201.88s（监督208.03s），9源码hash一致；Linux build10.85s/Web wasm check4.12s exit0。Native私有v57经Route14 Twins交互/菜单，受控WaterGun/Growl/速度，614回调、pause64、敌方下沉与图片/健康框隐藏、moveend后经验提示、partner PP40保持、逐回调LCG核对；slide/hidden/experience三PNG实际查看。binary SHA256 f07185aeff6b2d22c22639661141598da6643d236bad826910890aa0a4b27588，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控Charizard招式fixture不代表自然通关。

证据docs/regression-double-faint-clear.md及assets/recreation-double-faint-clear/acceptance.json/source.diff/full/focused/native协议PNG。尚缺独立lastTakenMove/From镜面记录与游标、friendship、SubstituteToMon过渡、特殊形态坐标、主技能/药品/残余HP、多目标/多段/Explosion、NoAnimations/monbg及原CPU-framebuffer差分。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死替身转本体与原替身精灵（2026-10-12）

实现原AnimTask_SwapMonSpriteToFromSubstitute两个方向：每callback x2±5，u32(x+x2+32)>304的玩家负边界回绕，屏外reloadgfx再回x2=0，原script/task计数与OAM一帧延迟；图片选择与逻辑sub HP分离，无默认lifetime/Random。live FaintStart/Swap/SwapController在pause64后运行Special_SubstituteToMon，完成才SE_FAINT/Slide，converted标记保持本体直到FaintClear清sub HP。无替身按原首/次控制器调用。默认/四角色动画draw原front/back替身64x64画布，固定baseY+17/+16、不吃闪光tint，asset provenance记录原PNG和RGBA仅index0透明转换hash。

2新tests四位置×两个方向task逐回调与四位置反冲HP0/sub HP仍20：换图/回程完成才下沉，清理才sub0，其他offset与partner PP保持。substitute_31通过0失败30.00s；接入前live_double_21通过0失败1.00s。

完整监督495484 exit0：2589通过/0失败/11忽略231.91s（监督242.33s），9源码hash一致；Linux build29.48s/Web wasm check36.39s exit0。

Native私有v57正常Route14 Twins交互/菜单，受控Substitute/TakeDown/Growl/速度及HP46，首回合使用替身后HP1，下回合反冲HP0时替身HP仍34。558回调，29swap observations，玩家x2移出左边界、屏外换图再返回，回程显示本体，之后下沉15px、图片及血条隐藏，FaintClear才sub HP0；搭档PP保持、每callback LCG核对，swap/slide仅VBlank。五PNG实际查看。binary bde44c4cbfe8bcb02c2417875b9eeb30d6b3e9c639cfbfd6d5dbcd0eb8417b13，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控非法Charizard招式fixture不是自然获取/通关证据。

证据docs/regression-double-faint-substitute.md及assets/recreation-double-faint-substitute/acceptance.json/两source diffs/full/focused/native协议PNG。普通攻击临时转本体/返回替身、替身破裂fade/建立动画未完整接入；特殊形态/friendship/镜面表、多目标/多段/Explosion、NoAnimations/monbg/原CPU framebuffer差分仍缺。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。


### 双打普通攻击前后替身切换（2026-10-12）

对照Player/OpponentDoMoveAnimation四阶段，既有live单目标非多段strike在Text/calculate_strike之后先Special_SubstituteToMon/self四位置binding；主招式图片actor本体而逻辑sub仍在；动画结束Special_MonToSubstitute，回程完成才AnimationController/Healthbar/DataHp。伤害Random仍在切换前，不回放命中/改HP/回滚；结束主anim丢弃以免旧本体override覆盖已恢复替身。debug及renderer指向当前swap或main图片选择。

1新test遍历四位置，out/movie/back→bar/datahp、target/actor HP与partner PP保持，原反冲替身濒死test仍过；live_double_23通过0失败1.01s。

完整监督605733的子测试终态exit0：2590通过/0失败/11忽略191.52s（监督191.68s），9源码hash一致；外层tool session返回143，但监督terminal.json及完整测试最终结果均证明子测试已exit0，无重跑/猜测终态。Linux build12.83s/Web wasm check16.56s exit0。

Native私有v57经原Route14 Twins交互/菜单，受控Substitute/TakeDown/Growl/速度/HP46。首回合建立替身HP1；第二回合618观测回调，攻击前转本体29、真实TakeDown动画94、攻击后转替身29，三段期间目标HP及actor HP1保持，恢复替身后才目标bar/datahp；随后反冲HP0仍有sub34，濒死再转本体29，清理sub0。partner PP保持、各callback LCG核对、swap仅VBlank。九张PNG实际查看。binary cd6fe86f8639b0d9262c5f8c37c48f2dff5c988830ce63d4a7e8b9d3c0b989c9，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控Charizard招式fixture不是自然获取/通关证明。

证据docs/regression-double-attack-substitute.md、assets/recreation-double-attack-substitute/acceptance.json/source.diff/full/focused/native协议PNG。仅现有live单目标非多段；多段flag_x8/最后段返回、多目标、替身破裂fade、本体出现/替身建立动画及主状态技能控制器仍缺；特殊形态/friendship/镜面表、NoAnimations/monbg/原CPU-framebuffer差分未验收。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。


### 双打替身受伤确认、破裂渐隐及本体出现（2026-10-12）

对照healthbarupdate替身PrintString→datahpupdate sub0推SubstituteFade→animation/PrintString→return→crit/result，live新增SubDamageCaption/FadeAnimation/Controller/Caption；sub实际扣除一次且body不伤，fade以真实defender self四位置绑定，逻辑sub0时保留图片直到渐隐清像素/换回本体。原两行字符串均\p，需要玩家确认，不加额外64等待；确认前不DataHp/crit。无按文本猜事件，atomic API原caption保留，live消费已展示messages免重复。

实现AnimTask_SubstituteFadeToInvisible原50回调：state0设16，state1每三回调降低1至0，state2清像素；OAM一帧显示延迟，Swap屏外reload恢复opacity16。blit_affine_mon_alpha用GBA5bit分量mix当前图层背景，原API16保持。2新tests四位置task与四target×破裂/未破裂，bodyHP/PP/contact保持、300无输入两提示均等待；最终focused24通过0失败1.07s，先前task相关34通过0失败24.31s。

初live22通过1失败为旧重复caption断言，修为already printed但保留contact guard。新test一度counter类型compile失败已修。初full/native通过但截图发现单行溢出，按原两行修正；追踪原\p普通battle autoScroll=FALSE后补确认，已确认live子进程845276显式终止-15并归档，不用旧结果验收。首native sp_atk1000非法fixture导致既有badge u16乘法溢出/通道断开，修fixture为sub5/sp_atk200，失败日志留存，未为非法stats改生产。

最终完整监督884090 exit0：2592通过/0失败/11忽略215.93s（监督221.61s），9源码hash一致；Linux build10.04s/Web wasm check12.40s exit0；最终focused24通过0失败1.07s。

Native私有v57经原Route14 Twins交互/菜单，受控lead Substitute/maxHP20/HP6/速度、partner WaterGun/sp_atk200，并经原目标环手选player ally。582观测callback，damage两行\p等待前sub5、确认后DataHp sub0，87fade callbacks从原替身渐隐→清像素→屏外reload本体→回程，faded两行\p后确认才CriticalRegister；body HP1、双方PP保持、逐步LCG核对，无确认callback的sub流程仅VBlank。五张PNG实际查看，断行/红确认箭头正确，确认后原清窗流程使fade期间message为空。binary 619414016695e5a5fa15e0728188c7874ba31e5bd3e53fba3d80d95b8945a204，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native关闭。受控非法招式/属性fixture非自然获得或通关证明。

证据docs/regression-double-substitute-fade.md、assets/recreation-double-substitute-fade/acceptance.json/三source diffs/full/focused/native与PNG。多段/多目标fade、普通Substitute建立、主状态技能控制器、此前濒死caption的\p与其他控制符仍需回查，特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍缺。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死原两行提示与段落确认（2026-10-12）

原Attacker/TargetFainted均NAME_WITH_PREFIX\nfainted!\p，普通battle autoScroll=FALSE；EMPTYSTRING3/return不wait64。live FaintClear后从真实victim side/slot原party身份healthbox_mon生成两行/\p（Transform已清标记仍pre_transform名），Enemy前缀保留；复用script paragraph确认/箭头，fresh A/B后才Empty/Return及moveend/EXP，不猜文本事件。Atomic原messages API暂保持。

2新tests四位置按住A300callbacks不可跳过\p/credit EXP/推进partner PP，释放新B确认24callbacks内返回而非wait64，及四位置Transform仍原DITTO名。focused live25通过0失败1.06s。初完整2592通过2失败11忽略220.48s为Game层两旧无确认fixture；加强为真实waiting/idle120无credit后fresh A，再验证EXP写回与win，相关6tests通过0失败0.61s，失败日志留first-full-old-no-confirm-fixtures，不退回生产行为。

最终完整监督1088396 exit0：2594通过/0失败/11忽略235.76s（监督235.93s），9source hashes匹配。Linux build7.87s/Web wasm check12.25s exit0；focused live25通过0失败1.06s，Game层6通过0失败0.61s；native后Game仅修两测试fixture，没有生产代码变化。

Native私有v57原Route14 Twins交互/菜单，受控WaterGun/Growl/速度。629单callback观测，另在两行Foe CHARMANDER/fainted!确认箭头下实际idle120callbacks：仍FaintCaption/waiting、EXP未登记/增加、partner PP40保持，raw RNG恰120次VBlank；新B后7次faint/empty/return观测，无额外wait64，完成moveend后才201EXP提示。pause64仍正确。waiting/idle120/EXP三张PNG实际目视。binary 9107dd546c639b62ee2d63b8be5adef9244204497c27e085a0dfac21062b94e3，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控WaterGun fixture不是自然招式获取/通关证据。

文本附审：crit/recoil/major status/ShellBell原串无\p，固定wait64无需新增manual；能力ParalyzedBy原第三行\l而当前普通newline，滚动/其他原控制符需继续修。证据docs/regression-double-faint-paragraph.md及assets/recreation-double-faint-paragraph/acceptance.json/两source diffs/full/focused/native协议PNG。仅既有live单目标后效；残余/多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍未完成；完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打能力麻痹第三行原滚动与状态发布顺序（2026-10-12）

原ParalyzedBy source/ability\nparalyzed target!\lIt may be unable to move!；改formatter为原\l，prefixed names读原party healthbox_mon保留Transform身份。BattleLearnPage普通manual/EOS script共同识别scroll prompt/new A-B/SE_SELECT，erase→逐像素1/2/4→settle→第三行/EOS→wait64；BattleWindow NORMAL font14+spacing2为16px，Dialogue参数化tick_scroll_height，场景15px不改。renderer按top/revealed/scroll取真正可见行，部分scroll裁剪不画出120..151窗口；debug visible_caption/text_scroll。

5新tests三speed/300无输入wait、16pxscroll及glyph/fixedwait、边框裁剪、普通页末尾确认、live Static oldbadge/Sync/partner PP/RNG保持直到第三行+65typed等待、Transform两party名。focused scroll11通过0失败0.32s（含既有field tests）。初debug json裸blockcompile失败已包expr/reborrow修正；初live23通过2失败为新\l需要fresh确认的旧idle helper，按真正waiting确认并保留64检查，能力表期望改原\l，旧泛用pagination fixture不改。

完整监督1417903 exit0：2599通过/0失败/11忽略203.12s（监督203.29s），9源码hash一致；Linux build14.25s/Web wasm check19.52s exit0，focused scroll11通过0失败0.32s。

Native私有v57经原Route14 Twins交互/菜单，受控Scratch/attack20/速度与partner Pikachu/STATIC/types，原目标环选择己方Pikachu、NPC能力未改。idle offset0/1真实roll未触发，offset2自然触发；未设置RNG。521单callback观测，另scroll prompt下idle120callbacks，旧status badge/HP/partner PP40保持，raw LCG恰120次VB。MID 2px scroll记录0/2/4/6/8/10/12/14再top1，完整16px；第三行It may be unable to move!可见后65typed callbacks（controller+wait64）才PAR发布，滚动/caption每step只VB。prompt/mid/third-before-icon/published-PAR四PNG实际查看。binary 0d23a9ff5743c7f6ed7460dd20856967cb2003399eb4b0469df83986ee8fdbc5，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控team/stat fixture非自然获取或全CPU/framebuffer证明。

证据docs/regression-double-ability-scroll.md、assets/recreation-double-ability-scroll/acceptance.json/两diffs/full/focused/native协议PNG。其他原字符串断行、不能行动/预防/残余、多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/CPU framebuffer仍待完善；完整剧情/活动/全部Dotzuki平台goal继续，无提交/部署/原档修改。


### 双打反冲/吸血/污泥浆/粗糙皮肤/迷恋原措辞及断行（2026-10-12）

对照原消息表/DoRecoil/AbsorbUpdateHp/RoughSkinActivates/CuteCharmActivates：actor is hit\nwith recoil!；defender had its\nenergy drained!（更正旧吸取者为subject）；无名字It sucked up the\nLIQUID OOZE!；defender ROUGH SKIN\nhurt actor!；defender CUTE CHARM\ninfatuated actor!。全部原串无\p，不改原wait64。名称用真实side/slot与原party identity，不信过期prepared names。Leech Seed Ooze同表4也共用原串，仅文本修正、残余controller仍缺。

2新tests四role×五路径TakeDown/DoubleEdge/Absorb/Ooze/DreamEater原文本/HP75/74/90/70/90/RNG不变/Transform身份，及Rough/cute角色名/两行/生效状态。focusedcanonical1通过0失败0.94s，contact1通过0失败0.10s，live26通过0失败0.98s；旧字符串顺序marker改原措辞保留HP/Grudge/DestinyBond/Bell逻辑，移除新增未用receiver_name。

完整监督1704040 exit0：2601通过/0失败/11忽略200.45s（监督200.61s），9源码hash一致；Linux build7.47s/Web wasm check11.34s exit0。

Native两个独立v57副本经原Route14 Twins交互/原目标环选择己方partner，受控Scratch/attack20/速度/性别、burned lead及Clefairy CUTE_CHARM/Carvanha ROUGH_SKIN；NPC能力/RNG未改。Cute首次自然roll在idle offset3（0/1/2未触发），484callbacks/100movie observations，原两行完整、65typed等待、HP177与旧BRN/partner PP40保持。Rough offset0，373callbacks，native HPbar/datahp先177→166，然后原两行65typed等待，旧BRN/partner PP40保持。两场caption无\p/scroll，不需确认且只VB，raw LCG逐step核对。六PNG实际目视。binary 786cba8f790e4d59545a7b86c13a89e19086dc2d731f972cbbe74592ccf20510，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，两native退出。受控team/stat/gender fixture非自然取得或CPU/framebuffer证明。

首rough验证器仅匹配SynchronizeAttacker，但其提交后caption resume实际PostHpReturn，漏观测而未验收。改验证器匹配真实phase后重跑通过，生产未改；first-rough-verifier-resume保留失败协议/PNG。

证据docs/regression-double-post-captions.md、assets/recreation-double-post-captions/acceptance.json/source.diff/full/focused/两native协议PNG。其他原文本/控制符、不能行动/预防/残余、多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍缺。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打能力变更后免疫治愈控制器（2026-10-12）

2026-10-12，证据 `assets/recreation-double-immunity/`。完整2607通过/0失败/11忽略199.93s；监督2552433/子2552434 exit0（200.10s），九源码hash当前一致。Linux build20.34s/Web wasm check28.81s完成。

原MOVEEND_ON_DAMAGE_ABILITIES→MOVEEND_IMMUNITY_ABILITIES→MOVEEND_SYNCHRONIZE_ATTACKER。ABILITYEFFECT_IMMUNITY从id0..3找首个状态不兼容者，清逻辑状态/EmitSetMonData/执行AbilityCuredStatus后返回，再从0重查，直到无effect才继续。8能力/7种问题：IMMUNITY poison/toxic counter；OWN_TEMPO confusion；LIMBER paralysis；INSOMNIA/VITAL_SPIRIT sleep（同时清nightmare）；WATER_VEIL burn；MAGMA_ARMOR ice；OBLIVIOUS love。无HP/alive/absent额外gate，无Random。原治愈脚本只有print、wait64、updatestatusicon、return，不播放status或held-item动画。

新增typed ImmunityCure/ImmunityScan/DataController/CaptionRegister/Wait/Icon/Controller，在Contact及其HP/faint/status脚本完全返回后接入。先清battle逻辑；SetMonData仅写mon/party status不写HP/PP/ability；旧健康框badge保持到原两行ability cured its reason problem!完成65typed回调后发布，volatile cure保留major badge；随后从0重查。之后才attack Sync/item/下一角色行动。

为覆盖自然“获得免疫能力”场景，同一LiveDoubleStrike增加SkillSwap/RolePlay utility action：原attack文本/NO_ACC_LOCK_ON检查/trychange→原MoveAnim脚本与4角色binding→成功caption/wait64→ImmunityScan；失败pause32/caption64。能力在attack文本完成后、动画前改变，原party名、两行used/success文本；自身Substitute out/movie/back共用原task，后续PP/HP暂停。原RolePlay仅拒NONE/WONDER_GUARD，TRACE允许；Some("NONE")按ability0处理。原非live immediate API仍保持immediate风格，Transform及其他主状态招式controller未覆盖。Choice/last-move bookkeeping仍沿用既有框架，完整moveend items/tail未本轮重写。

6新tests：8abilities×4roles（32组合）及toxic-only/dead/Sleep0边界；四id serial0/1/0再2/3证明重查0且每cure65typed，sleep/nightmare/volatile保留major；SkillSwap获得WaterVeil后status-only party写回且旧BRN/PP/HP保持到图标发布；RolePlay TRACE成功/NONE/WG失败/held A不可缩短pause32且无accuracy RNG；四位置Substitute utility wrappers；NO_ACC sure-hit在airborne检查之前。focused immunity21通过0失败23.56s（含已有tests），最终live31通过0失败1.05s。旧caption helper只穿过无cure扫描，不自动跳过实际治愈。

SkillSwap/RolePlay动画调用原script，但现有AnimTask_SkillSwap、RolePlaySilhouette及BlendMonInAndOut的具体粒子/调色仍有默认或计时占位，完整图形/绝对callback parity未验收；本轮不把它们当作完整动画已复刻。残余/多目标/多段/Explosion、其他主状态技能（包括Transform后的免疫）、完整items/tail、特殊形态/friendship/镜面表/NoAnimations/monbg/原CPU framebuffer仍待完成。完整剧情/活动/全部平台goal不变，无提交/部署/原档修改。

Native两份独立v57副本经Route14 Twins正常菜单选择己方Seaking；受控burned Alakazam/SYNCHRONIZE分别SkillSwap/RolePlay取得WATER_VEIL。交换789/模仿690单callback观测，movie192/129；两条success和cure各65typed回调。HP177/47保持、actor PP10→9、partner PP40未提前使用；status-only party写回后旧BRN保留至治愈caption等待完成再清除。六张success/cure/icon PNG实际查看。binary 4d053c751964ce8c32d7f5ad640fd4ba023e9fd05a86f71501472d41b8712e8c，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。受控种类/能力/状态/速度不是自然取得；角色背面图种类已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）；技能粒子/轮廓/调色任务未完整复刻。


### 宝可梦原调色任务与callback间隔（2026-10-12）

2026-10-12，证据 assets/recreation-mon-blend/。本轮修复 AnimTask_BlendMonInAndOut，Skill Swap 原脚本对目标和使用者分别 RGB_WHITE/12/3/1。

原 battle_anim_mons.c:1603–1660：初始化不写调色，不执行step；++counter >= delay时系数递增，达到target后递减，降到0减重复次数并销毁；delay0和1均每callback一步，delay3每3次一步。BlendPalette从unfaded原颜色计算，OBJ调色盘第1..15项，透明项0不改，系数0恢复原色；无Random。旧port只Fixed时长且误用delay+1、额外+1，12/3/1计97callbacks，原step为72。

新增BlendMon状态机、每角色palette写入和下一frame传输快照；角色绘制应用RGB555混色，单打与双打共用，健康框和其他角色不染色。单打不存在的partner在init直接结束。两个新tests覆盖4attacker×4scriptroles×5delays（80组合），2cycles每种48×max(delay,1)实际callbacks；从0到12到0、重复、延迟前不写palette、旧值下一frame显示、未选角色无写入、无RNG、不存在partner即退。首次focused失败因为新测试将delay尚未达到时预期为Some(0)，原init未写palette应为None，修正此期望后2通过0失败0.01s；生产逻辑未为此更改。

尚未验收完整动画：SkillSwap orb、RolePlaySilhouette仍缺；活跃全局fade同时覆盖同一OBJ palette的写入先后与fade最终保留色尚未做ROM oracle；任务优先级冲突、多任务同盘覆盖、精确CPU/framebuffer对照仍待检查。实际QA只验证独立SkillSwap调色显示/恢复及其后原status controller，受控队伍种类的背面图已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）。完整剧情/活动/平台目标不变，无提交/发布/原档修改。

完整监督2811863/子2811902 exit0：2609通过/0失败/11忽略204.92s，九源码hash一致。Linux build15.53s/Web wasm check20.51s完成。

Native私有v57 Route14 Twins SkillSwap正常菜单目标己方partner，764callback观测/167movie（旧192，减少25与97→72差一致）；success/cure均65typed等待通过。8个movie PNG及最终图标PNG目视看到双方错时染白并恢复，framebuffer局部比较确认双方图片有颜色变化、敌方区域零变化，最后与初始图像区域完全一致；两块己方取样区域边界可能包含邻接图片，不是独立sprite像素oracle。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 5fdf58bf209d5f2ed5595d6e290bf4828beca9f1a6e36ad7bb3498db0abe7493，实机独立进程已结束。受控party/stat fixture非自然获取或完整原作CPU/framebuffer证据。


### Skill Swap 双向原光球任务与素材（2026-10-12）

2026-10-12，证据 assets/recreation-skill-swap-orbs/。原 battle_anim_psychic.c:304–354/801–888 为task创建的私有sSkillSwapOrbSpriteTemplate，原素材提取只遍历script createsprite，故此前缺模板和BLUEGREEN_ORB素材。

新增extract_skill_swap_orbs.py从原16×16 indexed PNG/内嵌原palette、private template和4组affine表提取，已有元数据记录/二进制前缀逐项不变，仅追加256 indexed像素。原PNG SHA256 4d1e305bfafb6e8ddd0a67ec1d300b7951cfed90d6331cdc2cecab6ccf3c1111；--check确认全部4affine、调色盘/256像素与原源一致。首次提取尝试相邻.pal路径，但该资源原调色盘来自PNG，没有.pal，改用原PNG palette后成功；首次异常在写资产前，未留下半写入。完整重生成通用动画素材后须再运行此脚本以保留task私有模板。

AnimTask_SkillSwap初始化counter6，首step发球，之后每7callback发球，12次在1/8/15/22/29/36/43/50/57/64/71/78；最后再18callback等待，到96销毁任务。ANIM_TARGET左上→使用者左上振幅−10；使用者右下→目标右下振幅+10；原种类front/back尺寸和picture offset/elevation/cap104计算边界，不用固定64px假边缘。InitAnimArcTranslation速度16，不在task创建时调用精灵callback；下一精灵callback推进16次，第17次直接DestroySprite。原CreateSprite子精灵不加visual count，task自己等待；subpriority0/OAM priority2。四affine依次循环，缩放从256或240/208/176开始，逐帧增减8。新增SkillSwap/SkillSwapOrb状态机，使用原linear/arc算术而不提前chained step，单打/双打共用真实模板和affine。无Random。debug动画输出实时age/位置/affine以供实机计数。

新test32个attacker/target/role组合，包括同侧/自身目标，选择Porygon/Charizard/Oddish/Snorlax不同边界；核对12次生成、96任务回调、age0无提前位移、16步u16方向/累加/正负正弦、17次销毁、四affine逐帧scale、priority和非counted、原模板真实加载、不耗Random及无fallback。focused1通过0失败0.02s。

完整监督2995848/子2995849 exit0：2610通过/0失败/11忽略195.81s（监督含编译205.05s）；九Rust源码加两资产和提取脚本共12hash一致。Linux build20.57s/Web wasm check27.97s完成。

Native私有v57正常Route14 Twins菜单选择己方partner，受控burned Alakazam/SYNCHRONIZE向Seaking/WATER_VEIL用SkillSwap。788callbacks/191movie；真实动画记录112个有orb的frame，两方向各12个birth，target方向帧41/48/55…118，actor方向59/66/73…136，间隔均7，affine变体0/1/2/3循环，age≤16。两方向首生成差18是当前script解释器/执行调度的观测值，未声称已对齐ROM绝对frame。9个movie PNG及success/cure/icon3PNG实际查看，见光球路径/缩放/恢复；能力取得后两个caption各65typed等待、旧BRN到cure结束才清除、HP177/47/partnerPP40保持。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary8ce22034c2ae185552d49035426f38b451aac5ff855cd14bacae6124a71954ee，独立native进程退出。受控队伍/能力/速度并非自然获取或完整原作CPU/framebuffer证明。

另外核对先前两阶段截图中Alakazam/Seaking背面图，实际就是正确原种类图片；battle_backs记录的两种类可见像素/透明mask与原PNG完全一致。此前文档中“沿用旧图像元数据”没有证据，已更正并保留party-art-check.json实际验证。初逐字节比较失败来自透明项RGB无需可见颜色一致，按可见像素+alpha核对后零差异；不改变资产或生产代码。

仍待：RolePlaySilhouette、同盘全局fade覆盖优先级、task priority/精灵槽不足/逐帧OAM先后、完整原CPU/framebuffer比较及其他状态/多目标/残余/完整剧情活动/全平台。完整复刻goal继续，无提交、发布或原档修改。


### Role Play 原白色轮廓与矩阵清理任务（2026-10-12）

2026-10-12，证据 assets/recreation-role-play-silhouette/。原battle_anim_effects_3.c:3122–3220与battle_anim_mons.c:1945–1990。使用者在己方→目标背面图，x使用者−20；敌方→目标正面图，x使用者+20。目标种类跟随transformSpecies；附加图像y=使用者rawY+复制种类back/front y_offset，不加8、不扣elevation、不截104。原FillPalette WHITE，index0仍OBJ透明。额外sprite subpriority5，priority按使用者GetBattlerSpriteBGPriority（默认id0/3为2，id1/2为1），半透明OBJ，BLDALPHA初0/16。

原step1 counter后增old>1，每3callback alpha++，30callback升至10/6；step2直接ObjAffineSet矩阵每callback xScale−16/yScale+128，扩为double-size，9次后删除附加sprite，下一callback DestroyAnimVisualTaskAndDisableBlend。9次矩阵的最后一步与销毁同callback，不应该在下一OAM frame画出112/1408。任务共40callbacks，无Random。

新增RolePlay状态机和逻辑/传输后drawn轮廓：30淡入/9矩阵/cleanup；目标源mask填白、原直接Q8矩阵采样、64/128边界，己/敌方视角。单打在动画前景绘制，双打排序sub5|priority；复制sprite混色从绘制mons前BG快照读取，避免把当前OBJ像素当底色；共享原blend_pixel expansion。debug输出species/back/pos/alpha/matrix/double/priority供实机审查。

2新tests：16actor/target组合核对原图种类/rawYoffset、优先级、0..10alpha、逐frame矩阵、旧OAM视图、39删图/40关alpha/任务、无Random/fallback；6个front/back与矩阵case逐pixel核对白色mask/目的双倍边界和BG混色（预设底色RGB40/80/136，其他OBJ为红，必须输出174/190/211）。首次新render fixture蓝色预期误算208，实际扩展17→140后211，修正预期，无生产逻辑修改；focused-final2通过0失败0.03s。

尚未验收：当前BlendBattleAnimPal目标染白任务仍用既有Fixed时长，完整monbg/清理、共享blend与其他OBJ重叠时GPU状态、Unown/Spinda人格与原奇特跨party personality来源、Deoxys ignore-form以及精灵/矩阵资源不足行为未覆盖。本轮不将完整RolePlay动画或原CPU/framebuffer逐frame比较当作已完成。完整剧情/活动/平台goal仍继续，无提交、部署或原档修改。

完整监督1301710/子1301711 exit0：2612通过/0失败/11忽略203.88s（监督207.95s），九源码hash当前一致。Linux build23.87s/Web wasm check31.72s完成。

Native私有v57 Route14 Twins正常菜单RolePlay目标己方Seaking，受控burned Alakazam/SYNCHRONIZE→WATER_VEIL。705callbacks/144movie观测；39个连续轮廓frame53..91，speciesSEAKING/back=true/raw位置12,91/priority2；alpha0..9各保持3frames、alpha10保持9frames，原矩阵256/256保持31frames，240/384至128/1280八次可见每次1frame，最后112/1408未显示便删图。7张alpha/matrix与success/cure/icon3PNG实际查看；success与cure各65typed、HP177/47/partnerPP40保持且旧BRN到治愈文字结束后才消失。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binaryf4e68628aed658a37d569d030a0d4c0fe8595c7a6906124f5eb74b0a9fc843be，独立native已退出。受控队伍/速度/状态fixture不是自然获得或原作逐frame图像证明。完整RolePlay目标染白/monbg仍缺，限定本轮验收范围。


### Role Play 目标调色与 monbg 复制、恢复及优先级（2026-10-12）

2026-10-12，证据 assets/recreation-role-play-palettes/。原battle_anim_utility_funcs.c:53–63/171–215：BlendBattleAnimPal按selector选BG/OBJ及高位四实际battler，StartBlendAnimSpriteColor立即调用一次step；counter等于delay才写当前系数，再向target走一步，写到target时销毁。0→16/delay2与反向均50个后续回调；最终颜色在task结束后保留。旧port只Fixed等待，无颜色写入。

新增BattlePal typed callback、BG/各实际battler palette状态和下一frame视图，正常BlendBattleAnimPal的selector支持attacker/target/partner与绝对四battler，delay0 init即写（start==end时当场结束）；不使用PaletteFade单例替代，不耗Random。BlendBattleAnimPalExclude/BlendParticle仍沿用既有Fixed任务，未算完成。

原Cmd_monbg remap0→2/1→3：实际attacker或target及可见partner分别搬入BG（native id1/2→BG1/palette8，id0/3→BG2/palette9），隐藏OBJ、normal跟随位置并由Task_InitUpdateMonBg持续拷贝faded OBJ palette。clearmonbg先显示OBJ，清理任务稍后释放BG。新增两份MonBgCopy/current-drawn视图/OBJ隐藏，单打与双打绘制实际背景copy，copy palette先读取旧OBJ颜色再在下一frame显示，符合RolePlay同priority先创建的copy task先于调色task。静态版本无任务/不持续拷贝。保留既有ROM探针对齐的clear三回调gate，不将delay缩短。

双打以前没应用script field fade，本轮在monbg/OBJ之前对field palette实施原BG1..3黑色渐变，复制的mon在BG8/9不应一起变黑。RolePlay附加轮廓混色BG快照现在包括这些真实mon BG copies，避免初alpha0轮廓抹掉使用者图像。正常BG1/2同priority2以BG1在前；OBJ仍按既有rank排序。

4新tests：32actor/target/正反渐变case逐callback验证0..16写入、50回调、任务后最终色保留与旧palette transfer、delay0等于target即退；64actor/target/role的真实partner/bank/hidden与先恢复OBJ后释放BG；模拟RolePlay同侧partner复制faded OBJ多一callback的palette变化直到白色、不耗Random。focused native-monbg2通过0失败0.00s、battle-pal1通过0失败0.00s；已有monbg两项0失败。

尚未验收：完整VRAM/tilemap复制、资源/OAM缺位、精确monbg priority随其他命令变化、多个同盘task与PaletteFade/复制任务调度覆盖、背景图案bank8/9替换、静态copy/变身替换tile语义、所有特殊种类personality、Substitute/残余与完整原CPU/framebuffer。动画背景/角色高度等其他原作差异仍需逐项审查。本轮不把完整RolePlay动画或全部monbg语义当作完成。完整剧情/活动/全平台目标继续，无提交/部署/原档修改。

Native私有v57 Route14 Twins RolePlay正常菜单向己方Seaking取得WaterVeil，705callbacks/144movie，轮廓39frames53..91（alpha0..9各3、10共9）；轮廓期间actual ids0/2分别BG9/BG8，原OBJ隐藏。source背面图mask内1119个可见target像素均RGB255/255/255，最终field0..112与上一阶段完全一致；7轮廓与success/cure/icon3PNG已目视。两个caption各65typed，HP177/47/partnerPP40保持，旧BRN至治愈等待结束后消失。binary 0f7da5572bee81af4c9d85a302a4ef641a1072dfdcc941b7650b98d90279526b，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。独立native退出；受控队伍/能力/状态/速度非自然获取或完整ROM逐frame图像证明。

首full监督1516179/子1516180运行中outer exec exit143，随后两PID及占用精确test log的进程均不存在、没有terminal文件，未计验收；interrupted-run-1保留部分日志/元数据/观察。确认无旧进程后以独立session监督1561213/子1561214重跑，最终结果待terminal确认。Linux build29.58s/Web wasm check8.65s已完成。

重跑1561213/子1561214完整2615通过/0失败/11忽略193.89s，exit0（194.06s），保留completed-before-priority-fix。随后对照发现monbg重置BG1/2 priority2，RolePlay轮廓初始化也应读取该重置值；对4实际使用者/4目标组合补test验证，生产修正仅轮廓priority查询。focused-priority1通过0失败0.00s。最终完整监督1627467启动，新binary Linux build12.22s/Web wasm check13.85s完成，旧native存为native-before-priority-fix，新native重跑。最终结果见下。

最终监督1627467/子1627468 exit0：2616通过/0失败/11忽略210.30s（监督217.22s），九源码hash一致。Linux-final12.22s/Web-final13.85s完成。新native ally705callbacks、enemy464callbacks，均144movie/39轮廓frames和success65typed；ally另cure65typed清BRN，enemy复制原Charmander BLAZE但Burn/BRN保持、cure0，原NPC能力与HP不变。两份独立v57原checksum未变，driver/native均退出。最后binary a2ac71eb54fb364885410cd6cdaa8e525ed6cc42df2b79d95ff2f60d1874dbc0。ally所有PNG与已目视旧binary产物逐字节相同，final二进制图再核对1119白色mask像素与最终场景一致；enemy alpha0/10、matrix128/1280、成功caption/Burn retained5PNG实际查看，见原Charmander染白后恢复。enemy验证脚本继承的scope细文案有免疫流程措辞，报告按真实assert/cure0数据明确为不治愈，并修正后续运行文案；原result行为数据未改。

本轮基础palette/monbg及默认priority链已实现；全部命令变体/特殊形态/共享GPU覆盖/原CPU framebuffer与全游戏交付仍未证明，完整复刻目标保持。


### 动画任务优先级与共享 BG 调色写入顺序（2026-10-12）

2026-10-12，证据 assets/recreation-animation-task-order/。原task.c InsertTask把较小priority放前，同priority按创建顺序追加；销毁后重用低task id不改变新任务插在同优先级尾部。RunTasks沿prev/next链执行。原Task_InitUpdateMonBg priority10，可能位于priority2/5调色之后、priority20调色之前。之前port忽略createvisualtask priority并在所有任务前拷贝BG palette，低priority数字任务的颜色会多滞后一callback，也无法正确处理同盘后写覆盖。

LiveTask记录priority/创建serial，MonBgCopy follow任务记录同一serial域；tick_tasks把两类节点按(priority,serial)一同执行。Frame传输仍先快照上一回调数据。BGcopy回调把源OBJ palette写入共享BG palette array，普通BG blend写入同一bank，最后写入者胜；下一copy可覆盖已经结束的调色任务最终颜色，不能用.or(copy.palette)把旧色粘住。MoveBattlerSpriteToBG初始用unfaded palette；正常任务下一callback才同步faded OBJ，static无同步任务。绘制使用共享BG bank，未改变HP/PP/RNG控制器。

4新tests：四actor的不同优先级与相同priority顺序12case；Green priority2→copy10→Red20保证OBJ红而BG先绿、下一copy变红；同priority的copy-before/after按创建顺序；BG Blue20覆盖copyGreen后下一callback被copy还原；initial unblended与static无同步任务。既有normal monbg palette滞后/64roles mapping测试仍通过。focused-monbg5通过0失败0.01s（含2旧tests），priority1通过0失败0.00s。

进一步直接编译原task.c和原task.h（未改源）到host探针，仅global.h用标量类型/COMMON_DATA/memset stub。8case核对priority逆序、顺序、equal、copy_between、copy_after/before_equal、BG overwrite、task id复用后AEF创建顺序；全部通过。保存源hash、results.csv、probe/global.h/compile.log和acceptance。该oracle验证原C链表执行语义；未运行ARM CPU、未证明GBA ABI/显示帧/任务容量。

尚未验收：PaletteFade单例每bank更新与task/sprite写入的真正覆盖时刻、全部Exclude/Particle颜色任务、native任务槽不足及回调创建/销毁其他任务、静态/Transform特殊资源、monbg priority变体与完整GPU图像。完整剧情/活动/所有Dotzuki平台goal未收缩，无提交/发布/原档修改。

完整监督1833211/子1833212 exit0：2620通过/0失败/11忽略195.30s（监督195.58s），九源码hash一致；Linux build16.43s/Web wasm check20.90s完成。

Native两份独立v57经正常Route14 Twins菜单：RolePlay705callbacks/144movie、39轮廓frames，全部PNG与上一验收阶段已目视PNG逐字节一致；SkillSwap788callbacks/191movie，两方向各12原orb生成，3段orb画面及success/cure/icon共6PNG实际查看。两场success/cure各65typed，HP177/47/partnerPP40保持、Burn只在取得WaterVeil且文字等待完成后发布图标清除。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary d159217a0dc7c984ff4340fb73db50b44cd0a2edaf62c9bd254012c45457e99e，两driver/native均退出。受控队伍/能力/状态/速度非自然取得、非完整原CPU framebuffer证据。

原task.c/task.h bytes再次与reference逐字节核对，host oracle8cases已通过；4新增排序/写入测试及其原C语义证据已保存。原native task编号分配/资源不足/子callback动态task改变链表未覆盖；完整复刻目标仍继续。


### 全局渐变与共享调色盘写入、初始化上传和创建帧（2026-10-12）

2026-10-12，证据 assets/recreation-shared-palette-fade/。原BattleMainCB1执行battle controllers中的gAnimScriptCallback（battle_main.c:2203、battle_controller_player.c:2355）；CB2（:1447）顺序AnimateSprites/BuildOamBuffer/RunTextPrinters/UpdatePaletteFade/RunTasks。旧port全局fade在sprites前推进，renderer又把task颜色叠加fade颜色，原作两个BlendPalette调用都是从unfaded源色重写同一faded buffer，不能复合二次混色。

新增apply_fade_pass正常BG/OBJ bank独立写入共享BG/各battler palette数组；sprites后、priority tasks前更新Fade，delay/finishing/inactive不写；任务及monbg后写覆盖fade。mono、field、monbg复制图直接读取已传输共享buffer，移除额外fade叠加。保留ScriptFade walk/mask查询作为fade自身writer元数据，而不把它当作最后实际显示颜色。

BeginNormalPaletteFade先UpdatePaletteFade、再立即CpuCopy32全部faded buffer到PLTT，故pending_initial记录最初pass，只写选中bank后立即复制全部drawn palette，其他尚未普通VBlank传输的颜色也一起上传。CB1 command创建fade后，CB2本帧还有一次常规pass；本解释器stream在callbacks后归一执行，像既有shake创建帧补调用一样补上command birth pass（只写logical，不再次立即上传）；sprite/task callback内启动fade则按原所在位置flush初次upload。

4新tests：BG/OBJ初次只写其bank、upload其他pending颜色；fade后task写纯green不再叠白；fade从unfaded原颜色重写及后续正常BGcopy覆盖/静态copy不覆盖；sprite读active先于main fade清除。首新fixture用obj-first/start==target8，原init OBJ pass便结束、不会有BG pass，所以原预期BG8不成立；改为6→8以确实触发下一BG pass，未改生产。focused-final4通过0失败0.01s。

原palette.c的TransferPlttBuffer/UpdatePaletteFade/BeginNormalPaletteFade/UpdateNormalPaletteFade/IsSoftwarePaletteFadeFinishing与blend_palette.c BlendPalette逐字提取、原palette.h与原PlttData定义，host scalar/RAM/DMA stub编译执行。9cases证明初次BG/OBJ只写该bank，command init-upload与随后main pass（RAM仍红31、logical已白21106）、fade取unfaded基色、sprite→fade→task最后green992、inactive后任务色不被旧fade覆盖、fade→BGcopy后红31/不copy则白21106、sprite先读active导致清active当帧仍活而下一帧才死（source driver边界frame6/death7）。保存每函数摘录hash、源文件hash、编译/CSV/acceptance。未执行ARM CPU/真实DMA或完整ROM framebuffer。

首完整监督2216942（before-birth-frame-fix）2619通过/5失败/11忽略191.07s，exit101。差异是漏CB1 birth后的CB2 main pass后，原GrassWhistle220变221、DoomDesire224变226、SimpleFade SE16变17；220有既有ROM验证，不能直接放宽。核对CB1/CB2顺序补command birth main pass后，原220/224/SE16及全部声音/抖动不变，move_anim::tests 154通过/0失败/1忽略0.10s。M875 cadence测试改查真实drawn palette而非writer walk，原每4frame与landing9断言仍保留；旧三个动画时长/声音断言未改。

尚未验收：effect-background图案BG8/9按pixel bank映射（其plate renderer还沿用writer metadata）；port stream归一调度与同帧其他callback写入/新fade拒绝的全组合；跨动画全局fade phase/存活owner；particle/exclude palette及任务槽、原CPU/OAM/逐frame完整ROM比对。完整剧情/活动/所有平台goal继续，未以本轮palette验收代替完整游戏。无提交、发布或原档修改。

最终完整监督2497308/子2497309 exit0：2624通过/0失败/11忽略197.39s（监督197.64s），九源码hash一致；Linux-final10.63s/Web-final3.52s完成。

Native两份独立v57正常Route14 Twins目标环选择己方Seaking：RolePlay705callbacks/144movie，SkillSwap788callbacks/191movie；两场success/cure各65typed，旧BRN到治愈等待结束后才清除，HP177/47/partnerPP40保持。全PNG与上一已目视验收阶段逐字节一致，又实际查看role alpha0/10/icon及swap两段orb/icon6PNG确认颜色恢复。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary ee07098f77fcd076b32ceefb55f58b2387536afc99bba78bb2c9321482447dec，两driver/native结束。受控队伍/能力/状态/速度fixture非自然取得或全ROM逐frame证明。

原函数摘录再次hash逐字核对，9host案例通过，包含command创建帧初始RAM上传红31与随后main logical白21106分离。旧220/224/SE16等时长声音断言保留；新buffer显示cadence与原4帧/landing9断言通过。仍需推进effect背景每pixel调色盘映射及归一stream的所有同帧组合、跨动画全局owner、原CPU/framebuffer、完整剧情/活动/平台；完整复刻goal继续。


### 特效背景调色盘2、双打绘制与黑色下加载（2026-10-12）

2026-10-12，证据 assets/recreation-effect-bg-palette/。原LoadMoveBg（battle_anim.c:1102）解压到screen26/char2并加载调色盘BG2（调色盘编号2）；battle_bg.c sBattleBgTemplates显示这个图层是BG3。此前converter注释称BG2，renderer把effect背景当成BG8/9“plates”，实际8/9用于monbg副本，已纠正这个区分。

逐原27组PNG索引/tilemap高4位验证，240×112可见非透明区域共725760 pixels均bank2；bank0只在不可见/空padding图块。converter逐可见opaque像素assert bank2，并在move_anim_bgs.json写palette_bank2，MoveAnimBg公开该字段。重新独立提取27背景后RGBA payload逐字节完全不变（SHA2565a00bac628c9c1f1a8672066948fee8c9293829b27642e614c4247f240edd113），只更改元数据；未绘制或重采样原图。

单打effect背景从实际共享bank2读取最终色，移除错误F_PAL_ANIM1/2 walk叠加；双打以前只画普通terrain，本轮补实际effect背景、bank2颜色与现有hardware黑色dip，然后才monbg copies/OBJ/HUD。F_PAL_BG选择1/2/3可染effect背景，F_PAL_ANIM8/9不能染它。Some(BG_NONE=0)也是真正dark图，不能按None当默认terrain。

原Task_FadeToBg先out→state2→LoadMoveBg或LoadDefaultBg，再in；旧port command立刻替换图。本轮保存pending target、黑色out leg维持旧图，out_done之后才加载；changebg立即加载。LoadMoveBg重载bank2解除旧blend；default重载1..3。既有18/36近似hardware时序未宣称与ROM绝对callbacks对齐。源normal/background palette owner跨动画、硬件Fade与software互斥、精确GPU/DMA/tilemap scroll仍待验证。

3新tests：27背景bank2及8/9不能染它；保持旧图到黑色再切换/只重置bank2/不消耗RNG；restore过out后清field1..3、保留bank8。focused-new3通过0失败0.00s。已有bg_switch测试原即时Some3期望被原task加载顺序否定，改首帧None并保留pending3检查，加入原script使用的waitbgfadein来验证真正完成恢复；fromset测试同样先验证target选择，再等load后验证visible bg，不以短delay结束未完成后台任务。focused-bg18通过0失败0.94s。

完整effect背景依然有原task动画未移植，例如Psychic背景滚动/调色循环、其他Sky/DeepSea/Hyperspace等；本轮只验收原图片/bank读取和基础切换，不以静态图代替完整特效验收。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。

完整监督2921104/子2921105 exit0：2627通过/0失败/11忽略201.76s（监督含编译213.03s），13源码/素材/元数据hash当前一致；Linux build27.29s/Web wasm check36.26s完成。

Native独立v57正常Route14 Twins菜单：RolePlay705callbacks/144movie，SkillSwap788callbacks/191movie；success/cure各65typed、HP177/47/partnerPP40保持、旧BRN到cure结束才更新。SkillSwap movie18为旧terrain暗化、30为新Psychic图fade-in、42/78/102/150完整原图，6movie及success/cure/icon3PNG实际查看；无OBJ/HUD的112,0..240,12共1536pixels与原BG_PSYCHIC RGBA逐字节完全相同，见background-framebuffer-check。Role alpha10/icon两PNG查看，两个流程最终field0..112与上一阶段完全一致、没有残留特效/染色。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 6dc47899432c29f04756a3c1673b0ac08c1d0028569d08fcf7767dbe16320b84，两driver/native退出。受控队伍/能力/状态/速度非自然取得或整屏ROM framebuffer证明。

初次编辑脚本匹配到了convert.py另一处相同代码而assert退出，尚未写生产文件；改为只定位extract_move_anim_bgs函数后成功，先后独立提取都证明RGBA不变。source.diff/元数据/生成目录/源码bank audit/完整与focused日志/native协议PNG/acceptance全部保留；完整复刻goal继续。


### Psychic 原索引调色循环与栈占用修正（2026-10-12）


2026-10-12，证据 assets/recreation-psychic-palette-cycle/。原battle_anim_effects_3.c:1356–1409：SetPsychicBackground初始化仅设置func并gAnimVisualTaskCount--，task仍存在。step每4callback把faded palette2的1..11右移一格（11→1），0/12..15保持；unfaded不动。旋转后才检查(u16)args7==FFFF退出。FadeScreenToWhite同循环，但faded与unfaded都旋转。本轮不把Psychic当作滚动任务；StartSlidingBg为独立任务，尚待移植。

保留原indexed PNG/tilemap像素，27背景新增indexed_offset与RGB555 palette16及move_anim_bgs_indexed.bin，原RGBA payload不改。725760可见像素逐像素从索引/原RGB555 palette重组后与原RGBA的RGB555域完全一致；不通过RGB反推索引（重复颜色会合并错误）。asset索引roundtrip/hash记录已保存。

新增实际BG unfaded/faded/drawn RGB555 palette，载入palette2、palette任务和normal Fade从unfaded原色写到faded、immediate init整盘上传也传输实际颜色。PsychicPalette只改faded1..11，White变体也改base；single/double effect renderer按原indices读drawn palette，RGB按mGBA的(v<<3)|(v>>2)展开。其他未加载实际palette的bank仍保留既有coefficient路径，完整全512palette缓冲迁移尚未验收。

LiveTask.counted单独表达visual count，Psi/White task不阻塞wait/end但参与priority调度；创建frame补首个RunTasks callback（counter1），之后每4轮转，stop callback仍先旋转再退出。script args7每callback读当前值。不改变HP/PP/能力与RNG。

3新tests：原任务存活但visual0、4callback循环/faded-only/下一frame传输/结束退出；stop同callback先最后rotate与White base差异、0/12..15不动；normalfade从base覆盖循环色与相同RGB但不同index仍解码不同新色。focused-new3通过0失败0.00s；既有instant两项0失败0.00s。首compile闭包u16 mask推断i32，显式u32 shift/31u16修正；scope未改。

原四函数（SetPsychic/step/FadeScreenWhite/step）逐字提取、原task.h与host scalar/task/palette stubs编译执行6case：init visual0/alive1、3未转、4只faded转、8第二转、stop先rotate再alive0、White两bank同时转。源hash/函数hash/probe/CSV/acceptance保留；未运行ARM CPU、真正OAM或绝对frame oracle。

仍待：StartSlidingBg及全native tilemap/scroll尺寸、palette2之外完整512颜色/VRAM别名、跨动画非visual任务owner、其他palette操作、真正原CPU/GPU/framebuffer及完整剧情/活动/所有平台。本轮颜色循环与static indexed views不替代完整背景运动/全游戏验收。无提交、发布或原档修改。


完整验收（2026-10-12）：首次完整回归 exit101，启动到游戏交接测试发生栈溢出，原失败日志保存在 before-heap-palette-fix/。新增3份16-bank RGB555调色缓冲移到Box堆分配，避免增加MoveAnim/内嵌游戏状态的栈体积；未提高RUST_MIN_STACK或放宽断言。原失败交接用例正常默认栈通过1/0。完整监督3509947/子3509948 exit0，2630通过/0失败/11忽略203.31s（监督203.56s），14源码/素材hash当前一致。最终Linux build19.04s/Web wasm check3.89s通过。

最终binary d239d3033a27510a14efb47e03efe6015454109e7c7d09cfbf9dfd0a20a6ca91。独立v57正常Twins菜单，RolePlay705callbacks/144movie，SkillSwap788/191movie；success/cure各65typed，HP177/47与partnerPP40保持，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。二driver正常退出；heap修正前记录单独归档，不替代最终验证。

SkillSwap movie42/54/66/78/90/102/114/126/138/150的无OBJ/HUD区域(112,0,240,12)，每帧1536pixels，与原索引+RGB555 palette按1..11旋转后的mGBA e5颜色逐像素唯一匹配，依次rotate4/7/10/2/5/8/0/3/6/9；每12帧推进3次，符合4callback周期。两个流程最终field0..112与上一验收阶段逐字节完全一致；当前42/78及恢复截图实际查看，初版54/102也已查看。check-framebuffer.py可复算，palette-framebuffer-check.json保存全部11候选的mismatch数。这里只证明受控Linux动画的palette颜色/恢复，未证明ROM绝对CPU帧或整屏GPU。

source.diff、acceptance.json、原C六案例、索引roundtrip、日志/native协议PNG均保存。下一项StartSlidingBg原源审计保存：独立priority5非visual任务，signed16 Q8速度、敌侧条件反向、args7停止并复位BG3；屏幕尺寸从512×256切到256×256。27tilemap长度1280/2048/4096字节，当前240×112可见裁剪不能代替原滚动范围。仍需完整tilemap/VRAM内容语义、跨动画owner和其他任务、全剧情/活动/平台验收，完整复刻继续。无提交、合并、发布或原档修改。


### 原作背景滚动与完整首屏（2026-10-12）


2026-10-12，证据 assets/recreation-sliding-bg/。上轮Psychic调色循环验收之后，继续移植原battle_anim_utility_funcs.c:665–697的独立背景滑动任务。ToggleBg3Mode(false)切BG3 screen-size0（256×256）/overflow1，停止时恢复screen-size1（512×256）/overflow0。原初始化立即DestroyAnimVisualTask，同时CreateTask(UpdateSlidingBg,5)，因此后台子任务visual count0并固定priority5；原脚本初始化priority仅2/5，子callback位于同帧后续RunTasks。本移植补首callback，faded palette与scroll在各自drawn快照传输后绘制。

速度与累加器均signed16，累加使用wrapping_add，再以有符号>>8更新BG3 X/Y，保留accumulator低8位。敌方且args2非0时速度wrapping_neg并写回args0/1。每callback先累加再检查args7==args3，停止将X/Y清0、恢复大尺寸并移除子任务，不阻塞waitforvisualfinish/end、不消耗Random。跨MoveAnim结束的全局后台owner仍待实现，不以本脚本内运行证明全局所有权。

converter保留原240×112 RGBA与indexed payload，额外提取20张完整32×32首屏，共1310720pixels。屏幕字节高4位保留原palette bank，低4位保留原索引；保留native tile h/v flip。短1280字节tilemap不伪造尚未上传的VRAM尾，不生成完整首屏。4096字节Fissure只保存首块，用于screen-size0；第二块/大尺寸完整VRAM alias尚待实现。完整首屏支持原所有StartSlidingBg的10种背景变体（Drill/Highspeed/Thunder/Cosmic/Sky/Bug），垂直滚动背景全256行与水平背景可见112行均只有bank2不透明像素。bank0填充区保留索引但当前renderer未迁移其512色全盘内容，未宣称该区域全GPU实现。

MoveAnim保存logical/drawn scroll与screen-mode，single/double共用effect_background_pixel，以(x+BG3_X,y+BG3_Y)对256取模，从完整原索引读取drawn palette2。停止后的下一drawn帧恢复原静态可见索引。debug double anim新增background/bg_scroll用于实机验证，未改变用户交互。

原两个C函数逐字提取，原task.h与host scalar/task/BG stubs执行48组（4原battler IDs×2反向参数×6速度，包括-2304/768、0/128、-256/0、1536/0、32767/-32768、129/-129），每组301callbacks，第301以FFFF停止。14448行原C fixture与Rust逐行比较X/Y、累加器、task存活、尺寸、priority和visual count；包括正负小数与signed16溢出。另验证full-screen边缘/取模/颜色与停止后snapshot恢复、初始已stop/不阻塞end。3专项test通过0失败0.04s。初次test编译2次失败仅为测试中double_participants三元组字段/DB借用生命周期，已修正并保留失败日志，未调整生产行为或放宽assert。

verify-fullscreens.py独立按原PNG坐标与native tilemap h/v flip/bank逐像素复算，20屏1310720pixels无差异，screen-pixel-roundtrip.json记录源tilemap哈希。full-screen-audit.json证明原脚本滚动实际露出的像素bank2，RGBA hash5a00bac628c9c1f1a8672066948fee8c9293829b27642e614c4247f240edd113未变。首次提取对整个屏幕强制bank2被Highspeed下方真实bank0填充否定，生产改为保留原bank而非重染，converter只在全部compose成功后写asset，失败时未写生产asset。

完整测试及实机结果见下方最终验收。剩余完整GPU/512palette/第二screen与VRAM尾、其他背景任务/动画、自然剧情/活动、所有平台均未证明完成，完整复刻goal继续；无提交/合并/部署或原档修改。


最终验收：完整监督3722772/子3722773 exit0，2633通过/0失败/11忽略199.70s（监督199.92s），16源码/素材/fixture hashes当前一致。Linux build27.43s/Web wasm check9.71s通过；原RGBA与可见indexed payload与上一阶段hash一致。

Native独立原v57存档副本，Twins正常菜单，Thunder256 animation observations，Aeroblast213 observations，均见small-screen滚动、restorebg之后scroll归零/恢复普通背景，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变；所有driver已退出，最终binary/hash在acceptance/native result中记录。原1280短map/第二screen/跨动画全局owner尚未验证。

check-native-framebuffer.py：区域(112,0,240,12)每帧1536pixels，Aeroblast11个采样帧原screen(x+X,y+Y)与RGB555 palette完全吻合。Thunder原script还有F_PAL_BG→RGB_BLACK fade，首次假定未染原色的checker失败，已保留候选差异；按原RGB555 signed blend公式枚举17合法系数，4个非全黑样本分别match4/10/4/0并各自有不同scroll。另5全黑样本不作位置证明；6帧有Lightning OBJ覆盖，差异像素保留而未删区域。这里证明可见index/坐标和颜色，不证明源CPU绝对帧/所有任务（InvertScreenColor等仍待移植）。Thunder移动中与Aeroblast移动中/after PNG实际查看，恢复原terrain。

验证脚本失败均保留：Thunder/AerialAce目标选择原phase为target，初版脚本漏确认，仅修正driver；AerialAce原script根本不调用SetSkyBg，选错场景后保留证据并改用Aeroblast；Aeroblast首次只认Move_AEROBLAST label，call切到SetSkyBg导致driver提前认为动画结束，修正为跟随整个动画后正常通过，并非游戏提前结束。此前commentary的“子程序前提前结束”已被当前source/protocol证据纠正。

CosmicPower原正常双打流程：效果stage由旧即时状态分支提交，msg停在CHARIZARD used COSMIC POWER、live_strike/anim均None，无法进入本次滚动task；driver2500 observations后自然AssertionError终止。之后尝试主动SIGINT时PID已missing，未发送任何信号；validation-gap/log/protocol保留。双打StatStage/MultiBoost当前单元测试只证即时stage变化（double_battle.rs:5199/5205与effect_id_self_boosts_apply），不证招式movie，下一阶段必须补原控制器时序与CosmicPower半像素背景实机。此缺口没有被替换为“完成全动画”。

acceptance/source.diff/原C及fixture/独立screen复算/native协议PNG/失败档案全部保存，完整复刻继续；所有剧情/活动/全平台以及完整GPU/其它动画均未验收，无提交/合并/发布/原档修改。


### 双打多能力提升招式movie与逐项提交（2026-10-12）


2026-10-12，证据 assets/recreation-double-multi-boost/。上轮正常双打CosmicPower出现能力数值即时改变、没有MoveAnim的缺口。本轮按原battle_scripts_1.s的EffectCosmicPower/BulkUp/CalmMind/DragonDance接入共同流程：attackstring/PP之后检查两项上限；至少一项可提升时先完整招式movie，随后General_StatsChange控制器返回，再依原顺序逐项statbuffchange/printfromtable/waitmessage64。两项满时跳过所有movie、pause32、原“stats won't/go any higher!”提示等待64。原单能力提升EffectStatUp是先statbuffchange再attackanimation，与multi不同，尚未迁移，不在此混用。

新增StatBoostAction与BoostGraphical/Controller/Apply/CaptionRegister/Wait阶段，保留能力到达提交callback前的旧值，各项满时跳过该项提示。已有apply_stage执行实际delta，新controller采用原前缀与两行rose提示。Substitute按既有原任务先换回本体、播放招式、恢复替身，之后stats；HP/PP/队友行动冻结到此controller返回，能力immunity扫描后归还当前消息/行动流程。原非live接口仍保持既有即时效果，用于已有逻辑API；未以它代替用户运行时movie。

General_StatsChange现在作为独立动画控制器阶段启动，native arg选择保留于stat_boost.graphical_arg（两项可变55，单项STAT_ANIM_PLUS1-1+statid），四原battler IDs绑定actor与self-target。**AnimTask_StatsChange仍是既有fallback任务，原色带/BG窗口回调与animationData.animArg消费尚未移植**，本轮不会把空占位效果或其时长称为原作图形验收。下一阶段必须补battle_anim_status_effects.c:455与AnimTask_StatChange及实际素材/窗口/palette，同样不能以多能力流程收尾宣称所有状态招式或全moveend/item完成。

2专项tests通过0失败2.16s：四moves×四native roles×三cap状态（均未满、第一项满、两项满）共48组合，movie/General阶段不提交数值、逐项提交与65typed控制器（64wait加交接）、满能力32pause/单failure提示、原actorPP仅扣1与全部HP保持；另原替身out/back/controller期间保持旧stage与subHP。既有非liveeffect_id_self_boosts_apply通过1/0。源五段script逐字摘录及battle_script_commands/animationData/stat-string hashes保留，未运行原ARM script或GPU；证据不能推出GeneralStats图形完成。

完整回归/存档副本实机结果见下方最终验收。剩余单能力升降/其他状态movie、GeneralStats完整原callback、完整GPU/framebuffer、自然剧情/活动与所有平台均未证明；完整复刻goal继续。无提交/合并/部署/原档修改。


最终验收：完整监督4009082/子4009083 exit0，2635通过/0失败/11忽略193.87s（监督194.11s），16源码/素材/fixture hashes当前一致。Linux build18.72s/Web wasm check4.82s通过。原stat图形任务仍占位，这次完整回归通过不能消除该缺口。

独立原v57正常Twins菜单：CosmicPower招式movie252 observations、GeneralStats占位控制器27callbacks，stage顺序严格(0,0)→(1,0)→(1,1)，两个typed caption各65callbacks。动画及General控制器期间两stage仍0；HP177/47保持，actorPP10→9、partnerPP40保持。debug原生四锚点actor/self-target；native driver4021229正常退出，binary/hash见acceptance，原checkpoint精确hash见下段。

原checkpoint精确SHA256：9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120，当前原档未改动。半像素滑动187连续小屏观察X=0，Y增量严格0/1交替，每2callback1pixel。13个可见Cosmic背景采样帧、每1536pixels与原screen指数/原RGB555及源black blend公式完全吻合；完整17系数候选差异保留，黑到全0不作为位置证明。原恢复terrain、两行DEFENSE/SP.DEF rose captions与movie84/192及after5张PNG实际查看。此为受控native运行及局部framebuffer，不替代自然学习/队伍构建/ROM绝对CPU GPU验收。

native-rng-check独立重读protocol验证728个单帧步进：LCG状态按rng_calls精确演进，Text/UtilityMovie/controller/General占位/Apply/CaptionRegister/Wait每步只一次VBlank draw，数据提交/提示等待不额外消费Random。source.diff、acceptance、source excerpts/hash、focused/full/build日志、native协议PNG、pixels/half-pixel/RNG检查全部保留。

下一项：移植battle_anim_status_effects.c AnimTask_StatsChange→AnimTask_StatChange，传入原animationData.animArg并绘制正确色带/窗口/BG/OBJ，不把当前27callback占位当作原时长；单能力变化不同脚本顺序及其它状态招式也仍待迁移，完整moveend/items/global owners/自然剧情活动和所有平台继续验证。无提交/合并/部署/原档修改，完整复刻goal未完成。


### 原作能力变化色带、窗口与General调度（2026-10-12）


2026-10-12，证据 assets/recreation-stat-change-mask/。上一阶段General_StatsChange占位任务已替换为原AnimTask_StatsChange选择器与StatsChangeAnimation回调。原animationData.animArg由双打多能力控制器传入：+1=15..21、-1=22..28、+2=39..45、-2=46..52，多项55..58。映射原stat颜色顺序与剧烈/下降标志；无效参数按原default立即销毁，不显示默认颜色。原C函数逐字提取执行60参数案例，四角色×可见/不可见队友480组合均核对；无效参数初版对照失败促成修正，失败证据保留。

原stat.png、两张32×32 tilemap和8组pal提取成131072个原索引与RGB555色，保留h/v flip，不生成或重画素材。BG1调色盘8按原LoadCompressedPalette写入共享base/faded，后续按drawn palette读取。OBJ-window只显示原角色不透明像素内的色带；上升X0/Y每callback+3，下降X64/Y每callback-3；正常alpha0→10每两callback一次、hold20、10→0每两callback一次，剧烈0→13/hold30/13→0。归零先ResetBattleAnimBg，再下一callback清理窗口、混色与mask copy/队友priority并销毁。Step3原C四升降/剧烈组合288callbacks逐行比较scroll/alpha/phase/counter/hold/reset/death，无Random。

原CreateInvisibleSpriteCopy复制当前角色图像作OBJ-window。单打与双打绘制共用原mask；双打actor0或3且伙伴可见时BG1 priority1、伙伴OBJ priority由2降到1，色带不覆盖更前面的伙伴；清理后恢复。renderer专项验证透明像素、窗口之外field与更前队友区域保持。其他同时运行的GPU窗口/VRAM别名、跨动画singleton与本控制器之外的特殊mask任务仍未覆盖。

General原Task_ClearBitWhenBattleTableAnimDone priority10内创建Stats priority5，因此创建帧Init后新task在下一帧才Step1。cleanup时priority5的死亡在同次RunTasks中可被priority10脚本读取。原task.c/task.h未修改宿主机探针证明creation G、后续SG、death同帧G结束。初版错误沿用普通move的创建帧Step1和延后死亡，完整2638测试曾通过，但被source调度证据否定；before-general-task-order-fix保存初版源码/full/native，不作为最终验收。最终修正保留总时长normal64/sharp86且setup/声音移到正确后续帧；三个专项通过0失败0.04s。一次更新测试漏加Step1 tick造成对照失败，补正setup次数后通过，未放宽原轨迹断言。

最终完整监督183796/子183797 exit0：2638通过/0失败/11忽略192.87s（监督193.10s），22源码/素材/fixture/提取工具hash当前一致。Linux build8.57s/Web wasm check2.80s通过。原C选择器/Step3、原task调度、源码差异与完整/专项/build日志均保存。

独立v57存档副本正常Twins菜单，CosmicPower movie252观察，GeneralStats64callbacks/62个drawn mask观察，alpha峰值10，原232能力提升音效由Step2发出。两能力仍在原顺序(0,0)→(1,0)→(1,1)，两个typed提示各65callbacks（64wait加交接），HP177/47、actorPP9/partnerPP40保持。765个单帧protocol步进LCG/rng_calls精确一致，每步只一个VBlank draw。native driver198981正常结束，binary 17f3c5acd51ec4a907c994e979ecfbf6ca45b5bff87c2afcafd87ac4afd1c7bc；原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变。

check-mask-framebuffer.py从原Charizard/Oddish PNG透明索引、原back coordinates、stat PNG/tilemap/pal独立重组：10采样帧，每帧26880field pixels（其中2147个mask pixels），mask内外与伙伴遮挡全零差异。实际查看alpha4/10/5与恢复后的DEFENSE提示4张PNG。Cosmic背景13采样帧仍吻合，结束后恢复terrain。混色比较采用mGBA默认32位mColorMix5Bit的RGB555展开后混色语义，依据官方源码 https://github.com/mgba-emu/mgba/blob/master/include/mgba-util/image.h 。不能据此宣称原GBA硬件RGB555域精度、ARM绝对帧或完整原CPU/GPU一致。

下一步补单项能力提升/降低原控制器与其他状态招式，扩展General任务调度所有权，继续自然剧情/活动及全平台验证。当前色带不再占位，但完整复刻尚未完成。无提交、合并、发布或原始存档修改。


### 双打单项能力提升、上限与DefenseCurl特殊分支（2026-10-12）


2026-10-12，证据 assets/recreation-double-single-boost/。原BattleScript_EffectStatUp在attackstring/ppreduce之后statbuffchange，然后attackanimation/waitanimation、setgraphicalstatchangevalues、GeneralStats、两行能力提示wait64。与多项提升先movie再逐项提交不同，本轮通过StatBoostAction.precommit区分，只在Text控制器完成后提交一次，movie/General/提示期间保持新值，结束不再重复提交。

适用当前原target_user的正向单项效果解析（EFFECT_<STAT>[_2]_UP）与DefenseCurl。+1原arg15+statid-1，+2原arg39+statid-1，即便旧值5只剩一级空间也按原statChanger +2显示sharply及alpha13/hold30色带。cap6普通单项按原pause32→won't go higher提示64，跳过move和General。DefenseCurl原先setdefensecurlbit，不论cap都保留标志，cap时直接提示、没有普通StatUp的32pause；正常先变Defense再movie。源两段script逐字摘录/hash保留，没有用多项的cap消息/提交顺序替换它。

已有MultiBoost仍先move/General后逐项Apply/Caption，新增单项走GeneralController→Caption，最后ImmunityScan返回原队列。替身复用既有原任务出本体、招式movie、恢复替身、General窗口；HP和伙伴行动保持，PP只扣一次。非live逻辑API仍采用原有即时接口，不用于用户运行时验收。

专项1test通过0失败8.59s：Harden/Withdraw/Howl/Meditate/SwordsDance/Agility/Amnesia/Barrier/IronDefense/TailGlow/DoubleTeam/DefenseCurl，共12moves×4battler IDs×初始-6/0/5/6=192组合。验证Text前旧值、后续新值、sharp mask参数、cap跳过动画、typed wait65、普通pause32与Curl特殊0、Curl bit、PP/全部HP冻结。既有多项与替身2tests通过0失败2.16s，原多项提交顺序未改。

Minimize有独立setminimize标志/动画，目前仍在旧路径；单项降低还需要原命中、保护/替身/Mist/能力阻止、目标身份等控制器逻辑，不在此误套self boost。其他状态招式、完整moveend/items、跨General任务所有权、原ARM/GPU/硬件RGB555精度、自然剧情活动/所有平台均仍待验证。完整回归和存档副本实机结果见下方最终验收。无提交/合并/发布/原档修改，完整复刻goal未完成。


最终验收：完整监督1687063/子1687064 exit0，2639通过/0失败/11忽略232.53s（监督232.81s），22源码/素材/fixture/提取工具hash当前一致。Linux build20.63s/Web wasm check4.31s通过，无额外源码修改或扩大测试循环。

独立v57正常Twins菜单，SwordsDance movie66观察、GeneralSharp86callbacks/84个drawn mask观察，原arg39→Attack红色、alpha峰13、hold30，原actorAttack严格Text时0、movie开始前2，之后General和提示保持2，无二次Apply。typed caption65callbacks（wait64加交接）；HP177/47、actorPP9/partnerPP40保持。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变；native driver1699682正常结束，binary 87a2dc50799b24d38647c06206f243d4f0320b5fcd27ba337b1b8915fee237bc。

14个mask采样帧，每帧26880field pixels（2147mask pixels），从原Charizard/Oddish透明PNG、back coordinates、原stat_tilemap_1/stat.png/stat2.pal和既有mGBA32位展开后混色域独立复算，mask内外/伙伴遮挡均零差异。实际查看alpha13两图与两行ATTACK/sharply rose提示三图。461个单帧协议步进验证LCG/rng_calls，每阶段只一次VBlank draw，提示和数据操作不额外消费Random。没有证明原ARM绝对帧、GBA硬件RGB555域或所有图形路径。

acceptance/source.diff、原script摘录/hash、专项与完整/build日志、存档副本native协议PNG、pixel/RNG复算均保留。接下来推进单项降低与Minimize特殊路径、其它状态controller和完整moveend/items，继续全剧情/活动/平台验收；完整复刻goal仍未完成。无提交、合并、发布或原档修改。


### Minimize 标记、共享闪避映射与 Stomp 倍率（2026-10-13）


2026-10-13，证据 assets/recreation-minimize-volatile/。原BattleScript_EffectMinimize先attackcanceler/setminimize，再Evasion+1、attackstring/PP/StatUp；Cmd_setminimize仅在HITMARKER_OBEYS时设置STATUS3_MINIMIZED，即便能力已满也保留标记。原EffectStomp仅当目标有该标记才设置sDMG_MULTIPLIER2，Cmd_damagecalc在crit与该script multiplier阶段相乘，没有命中绕过或后世对BodySlam等的加成。

新增DoubleBattler.minimized，switch_in默认false，濒死命名清理显式清false；Haze只清能力不清标记，BatonPass原status3 mask不包含Minimized，不传给接收者。新动作重置服从上下文，RandomMove不服从保留false，内部called/rebound/obedience_checked路径继承它，使Cmd_setminimize条件适用于被调用招式。测试为受控服从上下文及已有正常动作规则，尚不证明全部原CPU不服从/调用链组合。

正常live Minimize接入单能力precommit控制器，Text结束时Evasion+1、后续招式/GeneralStats/64wait保持新值，cap6标记仍设置但跳过两个movie并pause32/上限提示。**AnimTask_Minimize实际缩小/三轮复制残影仍是既有fallback，没有在此验收为原动画**；下一阶段需要移植battle_anim_effects_2.c:2033–2170的matrix/clone/lifetime/priority/y-offset控制器。

专项发现共享move_effect把EFFECT_MINIMIZE与DEFENSE_CURL/SCREENS合并映射Defense+1，导致nonlive Minimize闪避未改变。共享data映射拆为Evasion+1，修正单打/双打的能力值映射；单打Minimized标记/Stomp特殊处理尚未移植，不能据此称两引擎该机制完成；DEFENSE_CURL/SCREENS原分支保持。初次专项被此错误否定，失败日志保留，修正后3test通过0失败24.16s。既有12单项moves×4roles×4旧值192组合通过0失败16.31s。

专项覆盖4roles×未满/满值的marker与live controller、called non-obey继承false仍提升Evasion/普通下一动作重置true、Haze保留、Baton/普通switch/faint不保留；Stomp/BodySlam×4roles×32seeds=256组伤害/RNG对照，marked Stomp原base100与unmarked base200经同一原后续流水线一致，BodySlam无倍率，RNG state/calls完全相同。未为Stomp加入必中，不绕开原match阶段accuracy/evasion、Protection/Substitute/type gates。

源Minimize/Stomp脚本与Cmd_setminimize逐字摘录/hash、Baton status3 mask与damagecalc源码审计保留。完整回归、存档副本实机和验证记录见下方最终验收。还需实际Minimize图形、原CPU全部命中/服从组合、其它状态controller、完整moveend/items、自然剧情活动及所有平台；完整复刻goal未完成。无提交/合并/发布/原档修改。


最终完整监督2050106/子2050112 exit0：2642通过/0失败/11忽略264.97s（监督265.48s），23源码/素材/fixture/提取工具hash当前一致。Linux build31.50s/Web wasm check44.27s通过。没有用回归通过覆盖Minimize图形占位的事实。

独立原v57存档正常Twins菜单：Minimized/obeyed在Text前已true，Evasion在Text后0→1；GeneralEvasion原arg21→stat4，正常alpha峰10、64callbacks/62drawn mask观察，typed EVASION/rose提示65callbacks（wait64加交接）。HP177/47、actorPP9/partnerPP40保持。move127观察仅是当前fallback+脚本声音/gates运行，未验收为原縮小/复制残影时长。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native driver2067239正常结束，binary 72128f17bd52e7dca55785628f9c38248e5cdb81b77fb79236f8ec1520891f22。

10色带采样帧每26880field pixels（2147mask pixels）从原Charizard/Oddish PNG、back coordinates、stat tilemap/gfx/stat6.pal独立复算，mask内外和更前伙伴区域全零差异；实际查看alpha10及恢复后的EVASION提示。456个单帧协议步进LCG/rng_calls一致，只一次VBlank draw，无额外状态数据Random。比较采用既有mGBA32位混色域，不宣称原GBA硬件RGB555/ARM绝对帧或整个GPU。

source.diff/acceptance、原脚本/标记源码摘录与hash、初次失败与修正专项日志、完整/build日志、native协议PNG和pixel/RNG检查保存。新共享data映射修正单打能力数值，单打marker/Stomp与实际Minimize动画尚未完成，下一阶段继续这些缺口及其它状态控制器/剧情活动平台验证。完整复刻goal仍活动，无提交/合并/部署/原档修改。


### Minimize 原缩小与残影动画（2026-10-13）

完成 `AnimTask_Minimize` 正常资源路径，取代上一阶段占位任务：三轮缩小、每轮三个冻结matrix/y2的残影、子回调16次寿命、脚底偏移、恢复及视觉门；原parent151回调，普通move152帧完成。共同单/双打绘制使用直接Q8 matrix、native subpriority和最前OBJ与BG混色。

四个原C函数host执行生成2416行，对照四roles×四Yoffset的逐回调状态与绘制快照；另有四roles的interpreter门及遮挡/混色专项。新增测试颜色预期首轮写错，完整2644通过/1失败证据保留；修正后完整2645通过/0失败/11忽略246.05s，监督2742840/子2742842 exit0，源码hash一致。Linux22.47s/Web31.99s通过。

原v57存档副本Twins正常菜单实机152帧动画、General Evasion64帧、提示65回调，HP177/47、PP9/40、Evasion0→1；12动画帧和10属性色带帧各26880field pixels独立复算全零差异，481次单帧推进均仅一次VBlank RNG。实际查看三残影、最小本体和恢复提示。原档SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。

证据 `assets/recreation-minimize-animation/acceptance.json` / `source.diff`，详细范围见 `firered/docs/regression-minimize-animation.md`。尚未证明资源耗尽、原task data15/sprite-ID别名、ARM/OAM绝对帧或GBA硬件RGB555域；单打实机截图及Minimized/Stomp机制仍待补。完整复刻目标仍活动，其它动画/剧情/活动/全部平台验收未完成。无提交、合并、部署或原档修改。


### 单打 Minimize 标记与 Stomp 倍率、自用能力目标（2026-10-13）

单打两侧新增 Minimized，服从动作设置（包括已满闪避）；真实不服从随机选招不设标记但仍加自身闪避，下一正常动作重置上下文，called/rebound继承。Haze保留、普通换人/接棒/濒死清除。Stomp目标有标记时damagecalc倍率2，BodySlam无加成，accuracy/Protect/Substitute门保留。

检查发现通用StatStage把自用提升作用对手并多抽accuracy Random；按target_user修正作用自己和跳过命中抽取。九个自用/降能力招式专项、实际不服从路径、marker生命周期、128组两侧伤害/RNG对照及命中/防护门覆盖。四专项通过；最终完整2649通过/0失败/11忽略218.13s，监督3122138/子3122140 exit0；Linux14.72s/Web17.42s通过。

新调试字段造成首轮golden唯一失败，独立验证仅sight3条新增默认状态、其余state完全相同；已更新对应schema，未替换旧fb fingerprints，生成器揭示先前图形漂移记录另存。完整重跑及源码hash一致。Route1真实野生遭遇/FIGHT/Minimize实机flags true/false、Evasion1/0、画面HP177/PP9（模型提前算出随后Tackle后的HP174），原存档哈希未变；12帧各26880field pixels独立源PNG/directQ8/priority/BG混色核对全零差异，151实际动画步进只一次VBlank Random。实际查看三残影与完整提示，验收为此正常单打图形及机制，不能等价全部单打controller。

证据 `assets/recreation-single-minimize/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-minimize.md`。后续首先需消除单打整回合预计算，将HP/能力/volatile改为原controller时机提交；还需单打原StatUp文字格式/GeneralStats/上限停顿控制流、所有原不服从/called/伤害边界，以及原GPU/全部动画/剧情/活动/平台。完整复刻目标仍活动，无提交、合并、部署或原档修改。


### 单打动作与回合结束延后到控制器位置（2026-10-13）

实机入口改为按动作命令推进，下一动作/turn-end等待前一动作的文字/动画/健康条步骤完成才运行原攻击规则，使用真实当前状态/共享RNG；没有预测后再回滚。4,967行原nested strike helpers搬移除enqueue门后hash完全一致，离线整回合规则测试仍调用同一函数。Pursuit→换人单独排队，KO取消自愿换人；普通换人、失败捕获/道具后的对手动作、roamer run和回合结束均接入live入口。

新三专项通过：Minimize实际HP/敌方PP/RNG不提前改，敌方Haze读取上一动作的闪避，中毒等到turn-end，Pursuit攻击旧mon且动画步骤后才换人。首轮完整2640通过/12旧时序断言失败证据保留；UI集成测试改为先断言尚未执行，再用真实update回调等到对应controller，原结果/RNG断言保持，捕获/蓄力/锁定/选招/换人/道具/笛子及Game专项均通过。最终完整2652通过/0失败/11忽略211.90s，监督3637579/子3637580 exit0，源码hash一致；Linux20.87s/Web27.70s通过。

原v57私有副本Route1野生遭遇和FIGHT菜单：Minimize动画及EVASION提示时logicalHP177、PP9，与画面一致，消除了上一阶段提前算出敌方Tackle后HP174的问题。12动画帧每26880field pixels独立复算全零差异，151实际动画单帧LCG/calls只一次VBlank；原checkpoint哈希未变。实际查看完整提示画面。

证据 `assets/recreation-single-live-actions/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-live-actions.md`。仍需拆细同一action内部HP/状态/连击/contact及turn-end内部残余等原script/controller提交时机，AI/item/switch和动态Encore/替换招式组合亦未全验收。单打属性控制器、全部动画/剧情/活动/平台及原GPU精度仍待完成。完整复刻目标活动，无提交、合并、部署或原档修改。

最终diff检查删除了搬移代码中的一行空行尾随空格（battle.rs:23288），源码token序列不变；完整测试源码副本/hash与当前hash及差异检查分别保留于tested-battle.rs / whitespace-cleanup.json / acceptance。此后未重复完整回归。


### 单打普通伤害 datahpupdate 与受击/健康条交接（2026-10-13）

live成功普通单次伤害改为boxed prepared payload，伤害及存活结果供健康条使用，真实HP不提前写；按move动画→受击反馈/waitstate→健康条→下一脚本callback提交。源BattleMainCB1先script后controller，closing frame不提前消费完成标记。559行原post-damage tail搬移hash相同，离线规则语义保留。FocusBand在动画前抽取并复用，包括doll，不在commit再抽；Endure/FalseSwipe预览对应实际终点，Pursuit KO取消选中换人随commit处理。

三专项2.01s通过，128组两侧×Sub有无×32seed FocusBand抽取/存活/道具/RNG一致；双方动画/受击/健康条时actualHP旧值、bar closing frame未commit、sub/Bide和存活门覆盖。首轮完整2654通过/1旧Game时序测试失败证据保留，改为真实Game callback检查模型HP尚旧及各控制器顺序，且修正受击/健康条原并行和closing frame误提前消费。最终2655通过/0失败/11忽略214.73s，监督38818/子38836 exit0，源码hash一致；Linux15.68s/Web20.19s通过。

原v57私有副本Route1自然Pidgey3/FIGHT/Tackle：actualHP15保持到move动画、Hit10→1和healthbar15→1完成；已zero-bar的controller-ready帧model仍15，下一脚本callback才0。原checkpoint哈希未变，实际查看中段与zero-bar交接图；148次单帧LCG/calls仅一次VBlank。证据 `assets/recreation-single-datahp/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-datahp.md`。

仍沿用旧HP滚动，未验收原CalcNewBarValue整数/Q8时长/healthbar glyph，下一步需移植；tail内状态/contact/Rage/recoil/drain/faint/EXP仍合并，部分riders在prepare，尚未按crit/result/secondary/moveend全拆。Substitute damage文字controller、连击/Explosion/self-hit/future/Oak特殊页、全部剧情/活动/平台及GBA/OAM/ARM精度未完成。完整复刻目标仍活动，无提交、合并、部署或原档改写。


### 共享原作健康条整数/Q8与像素颜色（2026-10-13）

替换单打maxHP/32近似，复用原DoubleHpBar生产数学为shared hp_bar模块（仅改名/可见性，body hash相同）。max<48按(max<<8)/48 Q8推进、扣血ceil/回血floor，max>=48每次1HP；达到endpoint后另一次terminal callback。不变HP的普通hit也保留controller终止。渲染直接使用current对应的filled pixels，避免取整shown反算；24/9像素边界决定green/yellow/red，零填充且endpoint>0有1px floor。

原CalcNewBarValue/CalcBarFilledPixels两C函数host执行113cases/7613rows与Rust逐callback相同，覆盖扣血/回血/不变及整数/Q8边界和u16小步边界。新增math/render专项及既有Double/HP图块颜色专项通过。首轮完整2657通过但原PNG/PAL检查发现222–240/384像素通道差1，保留失败记录，不将checker改为旧色域；修正共享HP图块RGB555展开，再重跑。最终2657通过/0失败/11忽略225.14s，监督809152/子809156 exit0，源码hash一致；Linux8.02s/Web9.63s通过。

原v57私有存档Route1 Pidgey3/FIGHT/Tackle：15→0 48个Q8推进callback+第49terminal，controller-ready仍modelHP15、下一script才0。8图各384pixel用原indexed PNG/PAL、tile offset3/47/56与C pixel/color选择独立复算，全部零差异；182个单帧LCG/calls仅一次VBlank。实际查看green25/yellow24边界，原checkpoint哈希未变。证据 `assets/recreation-native-hp-bar/acceptance.json` / `source.diff`，详见 `firered/docs/regression-native-hp-bar.md`。

只验收健康条数学、正常6图块颜色/像素与本次controller进度；原ARM/OAM绝对帧、flash及其它UI palette未全统一，crit/result/secondary/contact/faint/recoil/drain及特殊script仍需拆分，所有剧情/活动/平台最终验收未完成。完整复刻目标仍活动，无提交、合并、部署或原档修改。


## Dotzuki 0.9 接入：构建与原生检查通过，完整回归仍有3项失败

PR #1 已合入 feat/johto-mvp，当前 main 工作树没有该升级。本次按其目的更新共享依赖，Cargo.lock 实际解析 Dotzuki 0.9.1；取消 crates.io 的本地 engine override。原本地副本包含额外的 facing lock / movement direction 能力，保留文件和在途修改，但生产依赖不再使用它。FireRedActor 薄适配层只保留该行为，并设置原作 1/2 px 每帧步速，插值和碰撞仍使用发布版共享 actor。

Linux check/build、Web wasm32 check 均通过，朝向锁定 5 项通过（含原冠军结局）。独立 harness 将先前生产 actor 与新适配层比较 50,000 个确定性操作状态及到达结果，全匹配。覆盖锁定、独立方向、放置、碰撞、跑步、速度覆盖与 nudge，非穷尽/ARM 绝对帧证明。

原 v57 存档的私人副本跑 Route1 Pidgey3 / Tackle，15→0 的 Q8 HP 控制器及延后提交通过。8 张截图血条各384像素对原 PNG/PAL 与 C 数据零差异；182 次逐帧 RNG 检查通过。原存档 SHA256 保持 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120。查看了黄色血条实机截图。

完整回归：2654 通过 / 3 失败 / 11 忽略，232.72 秒，supervisor 1589638 / child 1589639，exit101；记录的全部源码 hash 终态一致。失败为 battle_exp_lands_at_the_faint、teachy_tv_granted_after_tutorial、viridian_triggers_road_and_gym。前者400帧内未显示经验页；后两者实际让玩家普通战斗并输了 WEEDLE，故教学剧情没有完成。现有 StartOldManTutorialBattle 实现自身明确标注 old-man controller / 投球规则缺口。不能将本轮称为全量验收通过，不能只加强玩家来掩盖原作捕捉教学缺失。下一步检查经验提示时序，并补原作老人的捕捉演示。

同时修复尚在制作中的 single-post-hit 元数据生成器的标签可达性错误（goto 终止、空 alias 跳转、条件分支 fallthrough、剔除注释引用）：Hit 不再错误标为含效果设置，Absorb 不再错误执行通用附加效果随机数。该阶段仍未完成，另存资产目录。

证据：assets/recreation-dotzuki-09-integration/acceptance.json、source.diff、test-job.json、test-terminal.json、actor-parity-result.json 及 native/*.png。没有提交、合并或部署；完整复刻目标继续活动。


## 老人捕捉教学原流程与经验提示回归修复

StartOldManTutorialBattle 原先仅设置标志并启动普通野战。现在独立 old-man 控制器自动播放：64帧后选择 BAG，再64帧开包；教学背包只含 POTION/POKé BALL，按原 Task_Bag_OldManTutorial 的102/204/306/408活跃回调检查点，ITEMS→KEY ITEMS→POKé BALLS→USE→关闭，并恢复玩家背包。投球前打印原 STRINGID_OLDMANUSEDITEM。必定三次摇动成功，不进行捕捉/AI/攻击随机判定；Gotcha打印后等待127回调，返回 B_OUTCOME_CAUGHT=7。不送出玩家宝可梦，不给玩家独角虫，不开图鉴/命名，不增加捕获统计，不写回玩家队伍。

教学特殊调用预先按原 CreateMaleMon 建立雄性 WEEDLE5，每次先Random32 OT、后Random32 PID，非雄性重试；之后两次packed IV draws。64种子对原C CreateMaleMon/GetGenderFromSpeciesAndPersonality及随机宏host执行吻合（CreateMon为记录参数并取IV的stub，不声称完整原Pokemon结构/ARM执行）。教学强制Slice过场，seen标记按原battle_main排除教学类型。

导出原old_man_back_pic.png的4帧，65536 RGBA字节全匹配原indexed PNG透明像素。原老人throw pose按24/9/24/9回调选择；菜单提示为原“What will the / old man do?”。捕捉成功后独角虫保持隐藏，落地精灵球保留在成功页，视觉状态与玩家捕获交付状态分开。原ARM绝对帧、pocket/window渐变回调、完整投球运动及音频同步仍待专项校准，不能以活跃任务计数替代绝对帧证明。

此前 battle_exp_lands_at_the_faint 的固定400帧窗口未覆盖新增crit/result/post-hit演出；改为等待真实EXP页（8000帧失败上限），保留“提示时经验未提交，bar落地才提交”断言。没有通过强化玩家或缩短演出来掩盖教学缺口。

新增3项测试（action/bag回调与干扰输入、无按键成功/非交付/队伍背包不变、64种子生成对照），原教学场景测试增加队伍/背包/图鉴不变及outcome7断言。最终全量 2660 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 245.14s，监督2187359/子2187360，exit0，源码hash一致；Linux/Web日志通过。前两轮2660/0/11结果及因继续修正成功页而取消的中间运行均保留，最终验收以当前test-job/terminal为准。

原v57私人存档，真实ViridianCity剧情入口，无按键的教学选包/投球完成并发放TEACHY TV；队伍及图鉴不变，背包只新增奖励，原checkpoint SHA256不变。最终binary 1f657e33b4036dc8c69d90750a31259d77864887a7da4c7a5b5b018c69b9724f；392组4帧battle-only检查仅有每帧VBlank RNG，无其它随机调用。实际查看菜单、选球USE及完整Gotcha成功页。前两次driver接口/消息格式错误保留日志，不当作游戏验收结果。

证据 assets/recreation-old-man-tutorial/acceptance.json、source.diff、native/result.json、native-rng-check.json、old-man-art-check.json、male-oracle-provenance.json。没有提交、合并、部署或原始存档修改。解决Dotzuki接入阶段的3项回归失败；single-post-hit仍需继续，全部剧情/活动/平台及整个复刻目标尚未完成。

验证日志补注：中间取消cargo后旧test子进程曾继续写入复用日志，产生一条非当前终态的264.20s结果。最终按监督2187359的exit0、最后245.14s结果和源码hash一致验收；live-test-executable.json保留当前测试进程证据。


## 单打secondary提示阻塞move-end：阶段验证

上阶段已把正常单打伤害拆到真实datahpupdate，但ApplySinglePostHit仍一次执行附加状态及接触/濒死/经验尾部。新增ApplySingleMoveEnd marker：post-hit只做seteffectwithchance及riders，提示页被真实script runner播放后，才进入move-end。准备 payload继续保留before HP/sub标量，替身已打破也不能让本次接触/附加状态穿透。confusion/flinch的准备结果在secondary节点提交并清空，避免尾部重复。活跃live路径的Defrost/Rage检查移至move-end；旧离线plan_turn使用同一旧尾部，未声称离线路径等同真实UI。

64实际Battle.update用例（两边攻击×有无替身×16种子）验证：Poison Fang准备及HP提交时目标未中毒，actor HP仍300；secondary只消费一次chance draw，出现状态页时actor仍300，整页期间RNG不变；move-end才变282。原Gen3 ROUGH SKIN=maxHP/16，故扣18；原src/battle_util.c:1982-1995核对。替身1HP被打破后body HP不变，无中毒及接触伤害，仍执行原chance draw。Pursuit测试的辅助驱动改为先通过真实更新完成pending post，再执行后续switch命令，避免绕过新marker。

原Cmd_seteffectwithchance逐字C host执行6400组合：percent0/10/30/100、Serene Grace、CERTAIN、NO_EFFECT、has-effect及roll0..99。Rust selector的dispatch/certain/RNG调用次数全部匹配，C还检查effect byte与multihit effect清零。SetMoveEffect为记录调用的stub；不涵盖内部免疫/status脚本。来源和编译脚本在chance-oracle-provenance.json/build-chance-oracle.py。修复的metadata generator已支持空alias、真正goto终止、条件fallthrough、排除注释引用；Hit tuple=(true,false,false)，Absorb无通用chance，Recoil为certain。仅静态可达性，不能证明每个动态脚本分支。

最终全量 2662 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 223.88s；监督2427350/子2427351，exit0，记录源码hash终态一致。Linux构建及Web wasm32检查通过。初次64用例错误按ROUGH SKIN的1/8期望扣37，核对原作1/16后修正期望，未修改生产粗糙皮肤代码。概率枚举为4×2^4×100=6400。

实机Route1 Pidgey3 / Poison Fang，原v57私人副本lead改level5/attack1来避免KO，非正常属性校准；HP15→13，提交前无中毒，提交后才触发一次chance RNG。299次前置单帧只消耗VBlank一次，secondary那帧多一次draw，roll7<=原move表30，触发poison页，actor HP177保持。实际查看datahp-before-secondary.png和secondary-printed.png（HP下降先于PSN出现）。binary 5cd3072f642c9da6c175fbbbfb2771e6713a2dec5dbd81ebc14f04cdf27c3779，原checkpoint哈希不变。

限制：move-end尾部仍将接触状态、faint、recoil/drain和EXP等改变合并，Defrost提示之后的其它move-end阻塞也仍待拆分；特殊脚本/Bounce/多段/Explosion及原ARM绝对帧未完成。本阶段只验收上述secondary屏障，不将单打post-hit或完整复刻标记完成。

证据assets/recreation-single-post-hit/acceptance.json、barrier-source.diff、source.diff、test-job.json、test-terminal.json、native/result.json，新增fixtures/secondary_chance_original.csv。没有提交、合并、部署或原始存档修改。


## 单打Rage / Defrost提示与状态图标时序修复

原Cmd_moveend（battle_script_commands.c:4086-4120）先检查Rage，触发时跳转BattleScript_RageIsBuilding，print/waitmessage64/return；之后检查Defrost，触发BattleScript_DefrostedViaFireMove，print/waitmessage64/updatestatusicon/return；随后才进入SYNCHRONIZE_TARGET和ON_DAMAGE_ABILITIES。原实现一次改变Rage、清Freeze并执行接触尾部，缺Rage提示，解冻提示还未完成时就扣接触伤害。

新增ApplySingleDefrost和ApplySingleDamageTail恢复节点。Rage成功后等待原文提示，才检查Defrost；攻击等级达到6或招式power0跳过Rage，替身/零body HP损失/KO不触发。Defrost成功后先清内部Freeze，按原文打印“[target prefix] was / defrosted!”；pending_defrost_icon将healthbox保留FRZ直到提示结束，之后更新图标并执行尾部。两个healthbox使用同一status显示读取，战斗规则仍读取真实player/enemy status。没有效果的阶段直接继续，同一callback不人为增加空提示或空帧。

8实际Battle.update场景：两边攻击×Rage未达上限/已达上限×body/substitute，使用接触且Gen3特殊FIRE的Flame Wheel。验证HP提交和secondary后仍Freeze、Rage仅5→6、Rage提示期间不能解冻、Defrost提示期间actor HP300不变；内部Freeze清除但healthbox仍FRZ，提示结束尾部才去FRZ并因ROUGH SKIN变282。替身破裂后两个效果及接触均不发生。两页全程无额外RNG。

实际Battle.draw绘制6张240×160帧（native-unit，受控战斗fixture，不是原生程序剧情入口）。每边24×8=192px的图标ROI，在Rage与Defrost提示间零差异，提示后分别96/101像素变化。查看了enemy-rage/enemy-defrost完整文本，以及enemy-contact的接触提示第一帧；后者文字尚在打印，主要用于状态图标消失及HP变化检查。图片来自生产draw，非拼图或截图模拟；未对原ARM截图做全屏像素对照。

最终全量 2663 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 211.38s，监督2697835/子2697836，exit0，全部记录源码hash终态一致。Linux构建16.64s、Web wasm32 check24.38s通过。新增render helper初次传PathBuf而save_png要求&Path导致编译失败，已修正；专项及完整均在最终源码上通过。

原v57私有副本Route1 Poison Fang兼容检查也通过：HP15→13，299个前置单帧仅VBlank，secondary额外一次draw、roll7触发中毒，actorHP177保持。此真实原生程序用例没有Rage/Defrost，不能拿它声称实机校准了这两个效果；仅验证新增空分支未破坏先前post-hit流程。binary 004298e361c047dc5b8d7d454f568a3e2fc863177e08cc92e508a0d39c4bbb9d，原checkpoint SHA256未变。

剩余：目标tryfaint/Grudge/Destiny Bond、接触、recoil/drain、EXP尾部仍合并；原updatestatusicon控制器耗时与其它controller的绝对帧待对照；特殊脚本、多段、Explosion及所有剧情/活动/平台最终验收尚未完成。继续拆分tail，而非以本阶段测试通过宣称完整复刻。

证据assets/recreation-single-move-end-prefix/acceptance.json、source.diff、render-check.json、original-source-provenance.json、test-job.json、test-terminal.json及native/result.json。没有提交、合并、部署或原始存档修改。


## 单打tryfaint顺序、沉降消失与完整经验文字

原普通Hit脚本seteffectwithchance之后先tryfaintmon，再moveendall。旧尾部在同一回调安排目标faint并实际执行接触，导致目标正在提示时攻击者HP已变。新增ApplySinglePreFaint/ApplySingleTryFaint：吸血/反伤提示先经过真实runner，之后处理目标grudge/faint；目标faint步骤完成才进入move-end。pre_faint_committed保留标量已提交状态，尾部不重复吸血、反伤和target_faint_before_contact，target_faint_announced避免重复faint。

首轮专项4 KO用例（两边攻击×grudge开关）验证：HP提交0但Grudge/PP尚未处理，tryfaint节点才将PP34→0；目标faint整个控制器结束前actorHP300不变，move-end才因死去目标ROUGH SKIN变282。经验未提前写回，无额外RNG，尾部无重复目标faint。另1 Absorb用例验证吸血200→201提示先结束，之后才清Grudge/PP0和目标faint，尾部不重复治疗。原eager grudge/destiny stack测试仍通过，但不将其当作live Destiny Bond时序证明。

截图发现原单打Step::Faint只有声音和文字，没有实际沉降，目标/血条也不持续隐藏。新增SingleFaint控制器：cry→64 callback pause→shared FaintVisual slide→controller acknowledge→caption print→empty/return。玩家侧按原+5 y2直到center+y2>160，敌方按原initial setup、1/2 callback delay、每次+8 y2并擦除8px底行到rows<0。原已测试双打FaintVisual搬到shared模块，仅增加crate可见性及Clone；逆向重建的整份double_battle.rs SHA与之前测试源字节匹配（shared-faint-extraction.json）。敌方绘制按剩余行裁剪原art，并持久隐藏目标精灵/阴影；控制器确认后隐藏该healthbox，switch_in_clear恢复新成员。Sprite销毁至healthbox确认的中间回调也隐藏精灵，避免一帧重新出现。Faint字幕不显示交互箭头，最后完整字幕保留一帧后再继续。这里未实现全部cleareffectsonfaint、behind-substitute转换及FaintNamed/特殊form控制器。

原生截图又暴露Tiny EXP bar会在文字仅打印“CHAR…”时完成并回场地。原Cmd_getexp case2打印gain text，case3等gBattleControllerExecFlags=0才EmitExpUpdate。现在active有增量pass等文字完整打印，再推进bar/SE_EXP，landing才commit经验；level_up空条重绘不被文字门拦截。新增慢/中/快三种速度实际update测试，打印期间curr/stepped/done/经验及音效不变，完整文字后SE_EXP一次并正常落地。既有13帧等待、逐像素及不可跳过测试改为从实际文字控制器完成计时，数值/曲线断言不弱化。没有声称bench无bar grant时序亦已完全修复。

中间回归暴露两种旧验证假设：Pursuit KO会完成真实faint并入场唯一替补，测试原先要求仍为CHARIZARD；迁移为分别验证取消自愿换人及forced replacement，且取消命令不会再次改HP/队伍origin。原battle fade测试以已隐藏敌方healthbox区域按OBJ减色，改为活着的玩家box可见114×40区；原BG/OBJ减色公式及37回调检查保留。另3经验曲线旧测试从文字开始计bar，迁移到文字打印结束；专项保持13 hold/每像素/多level pass校验。

最终全量 2666 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 214.69s；监督24194/子24195，exit0，记录源码hash终态一致。Linux14.21s、Web wasm32 check4.32s通过；各阶段失败/中间绿色但视觉未通过的记录均保存在before-*子目录，不把历史结果当当前验收。

最终原v57私有副本真实Route1/Pidgey3/Tackle：15→0实际HP提交在faint之前，普通Hit effect byte0仍执行一次chance draw（roll10），随后cry/pause/沉降/目标faint完整文字，再进入完整“CHARIZARD gained / 23 EXP. Points!”页。实际查看068/078沉降、082 sprite消失但box未确认、完整faint和EXP图。源checkpoint SHA不变，最终binary 97f37981e173d51dec54bb9d410c7f2195a2851c9d7a4b6912cbe7f43a2bea2b。实机Pidgey不带Rough Skin/Grudge；这些使用真实update受控fixtures，非原ARM/OAM绝对帧证明。

明确剩余：Destiny Bond的HP目前仍在提示之前改变；吸血/反伤/接触的独立bar/datahp与状态清理仍需逐脚本拆分；完整FaintClearSetData、substitute转换、named/form-specific faint仍待做。另核实普通战斗trainer back仍硬编码red，玩家女性未传入leaf（battle.rs trainer_back_pic_frame及game.rs stamp_battle_loss_context）；需修复。所有剧情/活动/平台最终验收未完成，完整复刻目标继续活动。

证据assets/recreation-single-tryfaint/acceptance.json、source.diff、shared-faint-extraction.json、test-job.json/test-terminal.json、native/result.json及PNG。没有提交、合并、部署或修改原存档。


## 存档性别对应战斗背面与背包（2026-10-13）

普通单打按存档性别选 red/leaf 背面；场地、单打、双打背包接通女性图及 bank0 背景覆盖，老人教学保持男版。首轮测试发现训练家单打单独初始化，已补齐性别传递。最终2668 passed / 0 failed / 11 ignored，源码哈希终态一致；Linux及网页wasm32通过。私有v57女性且名字RED的真实野生入场及背包截图已检查，原存档哈希不变。双打完整玩家背面入场及全投球帧ARM对照仍待做。证据 assets/recreation-player-gender/acceptance.json，详细说明 firered/docs/regression-player-gender.md。复刻目标继续活动；未提交/合并/部署。


## 单打濒死后状态清理（2026-10-13）

独立接通 cleareffectsonfaint / FaintClearSetData 对应的已建模状态，动画返回后、字幕前清主状态及临时效果并解除对手束缚/迷恋，保留天气、屏障、Wish、种子与伤害桶。变身标志清除后保留临时招式来源，避免复制PP覆盖永久队伍；换人恢复普通PP同步。原函数host C 16关系组合，实际update两项专项通过。最终2670 passed / 0 failed / 11 ignored，205.21s，源码哈希终态一致；Linux/Web通过。原v57私有副本实机中毒1HP喷火龙倒下、走路草入场、退出保存毒已清，原存档哈希未变。FaintNamed/Spikes替补链、Substitute转换、未建模原始数组和Destiny Bond独立HP时序仍待做。证据 assets/recreation-faint-clear/acceptance.json；详细说明 firered/docs/regression-faint-clear.md。完整复刻目标继续活动；未提交/合并/部署。


## 普通单打同命的提示、血条及HP写回（2026-10-13）

新增live DestinyBond控制器：双方名字提示/64等待→攻击者body血条→datahp→攻击者faint→目标faint→move-end。绕过替身，反射伤害桶不变、活动Bide累加；禁止按键跳过固定等待及血条，不显示按A箭头。专项64组合逐callback对照原C HP-bar fixture；最终2671 passed / 0 failed / 11 ignored，206.72s，监督终态exit0及源码哈希一致；Linux/Web通过。原v57私有副本真实同命：波波HP15在名字提示及血条阶段保持，第398观测回调才0，波波先faint再喷火龙，退出存档HP0无毒且原存档SHA未变。原生二进制与当前构建匹配。旧源码测试为箭头修复主动终止，保存before-arrow，不算最终验收。多段/Explosion/特殊即时尾部尚需迁移，不宣称全move-effect同命已完成；FaintNamed/Spikes替补链和Substitute转换仍待做。证据 assets/recreation-destiny-bond/acceptance.json，详细 firered/docs/regression-destiny-bond.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打替身绘制、破裂淡出及濒死转换（2026-10-13）

接通原替身front/back素材与图像控制状态，生成后持续玩偶，破裂General_SubstituteFade后真身回场才提示；濒死cry/pause后Special_SubstituteToMon，swap结束才SE_FAINT/沉降/清状态。MonToSubstitute从默认占位改为原9步矩阵变形、下落/弹跳与两次音效，单/双打矩阵通道接通。原C oracle共swap168/fade100/create136 callback行，专项50项通过。全量初轮新增诊断字段触发golden差异及内嵌动画对象造成stack overflow，补空替身schema且旧JSON/所有fb hashes保持一致，动画改Box；截图复核又修复phase>=2误隐藏swap4/5，并补可见性专项。失败/旧数学绿色但视觉未通过记录存于before-*。最终2674 passed / 0 failed / 11 ignored，202.48s，默认栈title测试通过，源码hash终态一致；Linux/Web通过。最终v57私有副本实机玩偶移出/真身返回/沉降/走路草替补已目视核验，原存档SHA不变，最终二进制与当前构建相同。普通攻击时替身/真身roundtrip、替身HP成本独立bar/datahp、FaintNamed/Spikes及毒残余debug文字仍待做。证据assets/recreation-single-substitute/acceptance.json，详见firered/docs/regression-single-substitute.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打出招前后替身/真身控制器（2026-10-13）

按原Player/OpponentDoMoveAnimation接通SubstituteToMon→主动画→MonToSubstitute→确认；完整控制器之前不释放hit/healthbar/datahp，也不显示按A箭头。MultiAttack携带原remaining counter，提前KO仍保留剩余次数，中间命中保留body/flag_x8，最后一击再恢复玩偶。修正已显示body但替身活动的faint边界，仍按原behind状态先swap再沉降。原函数host C 32组合与实际update四项专项通过；最终2678 passed / 0 failed / 11 ignored，214.12s，监督exit0、源码hash一致，Linux/Web通过。最终v57私有副本明确cursor1/Move_SPLASH，玩偶出→真身出招→玩偶回→菜单四图已目视核验，控制器0..3记录且HP132/SubHP42全程不动，退出保存正常、原存档SHA不变，最终原生二进制匹配当前构建。驱动连续A与DOWN选二招错误均停止归档并改等待自动结算/RIGHT及cursor/animation断言；旧single-substitute记录第二行动实际重复SUBSTITUTE而非SPLASH，已改文档/验收说明，原生成/毒濒死证据仍有效。替身成本独立bar/datahp、双打/general控制器、多段预计算damage及FaintNamed等仍待做。证据assets/recreation-substitute-move-controller/acceptance.json，详见firered/docs/regression-substitute-move-controller.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打替身成本的动画/bar/datahp与失败分支（2026-10-13）

统一双方严格HP>max(1,maxHP/4)判断，成功只先设置toy/解除Wrap，live动画完成后自身native bar→datahp/party HP→确认→原名字结果→move-end。更新physical/active Bide桶并保留special，成本绕过toy HP；ORAN按成本后HP判断且不提前消费。已有/不足不动画、不扣HP、Wrap保留，打印攻击字符串后32callback再原失败文案。新生成SUBSTITUTE不被旧多段body标记额外包裹。原Cmd_setsub/datahp host C 440组，9组cost bar375callback，实际update五项及原替身54专项通过。最终2683 passed / 0 failed / 11 ignored，200.14s，监督exit0及源码hash一致；Linux/Web通过。最终v57私有副本动画/自bar期实际177，bar中段可见153但实际仍177，终端后才写132，再完整名字结果；截图已核验、保存HP132、原存档SHA不变、最终原生二进制匹配当前构建。中间监督exit143无terminal记录不算最终证明，归档before-creation-boundary。双打成本、Snatch/调用全组合、其他HP/faint及全剧情活动平台验收仍待做。证据assets/recreation-substitute-cost/acceptance.json，详见firered/docs/regression-substitute-cost.md。完整复刻目标继续活动；未提交/合并/部署。


## 剧毒取整与中毒/灼伤文字（2026-10-13）

修复剧毒先乘后除造成多扣HP：按原作先maxHP/16取整、最低1，再乘上限15的回合倍率；maxHP47第二次由5改4。Residual改原作两行“{name} is hurt / by poison!”或“by its burn!”，删除调试damage后缀。提取battle_util.c三个case原文的host C oracle1584组，Rust双方3168对照，验证HP0/1/max、非16倍数、计数饱和、濒死标记、Sub/Bide/RNG不变，文字四组合通过。全量2685 passed / 0 failed / 11 ignored，217.42s，监督exit0/源码hash一致，Linux与Web检查通过。最终Linux私有v57存档SPLASH后中毒完整文字截图已目视核验，返回菜单并RUN/保存，原存档SHA未变，二进制匹配当前构建。仍未完成回合末实时控制器：finish_turn集中预计算扣血，需按打印/等待→状态动画→血条→datahp→faint→checkteamslost顺序恢复执行，并保证后续效果不提前结算。证据assets/recreation-status-residual-math/acceptance.json，详见firered/docs/regression-status-residual-math.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打回合末逐项调度与中毒/灼伤实时结算（2026-10-13）

FinishSingleTurn不再预执行整张endturn_tables；保持order/was_alive，以可恢复游标执行field与双方21槽。无可见效果槽按原while同次扫过，有展示/控制器才暂停。毒/剧毒/烧只先计算数值，打印→固定64等待→原Status动画（Sub/半无敌跳过）→确认→own native bar→datahp/party写回→确认→tryfaint；不扣toy、不喂Bide/phys/special。bar终端仍保留旧实际HP，写回同步低血量音效；终队KO后停止另一方残余，有替补则先完成当前faint再执行另一方LEFTOVERS。原C bar10组152callback，240实际update组合逐callback对照3648次，旧剧毒1584 C组保留；四个新增测试和迁移HAZE测试通过。初版每silent槽增加帧导致ETHER/退出回归，与旧HAZE即时扣血断言共3失败，已按原while修正并迁移旧断言；该失败与后续补低HP音效前绿色均保留before-*。最终2689 passed / 0 failed / 11 ignored，208.72s，监督exit0/源码hash一致，Linux/Web通过。最终私有v57原生七阶段记录，完整文字/毒动画/血条中段/终端/实际写回五图已目视核验，原存档SHA未变，二进制匹配当前构建。首次caption过早截到半行已归档并按phase1打印完成后重取。其他slot自己的heal/chip数据仍即时、侧计时器仍分组，Future Sight旧前置时序与双打/完整剧情活动平台验收仍待做。证据assets/recreation-live-status-residual/acceptance.json，详见firered/docs/regression-live-status-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 蜕皮治愈、剧毒残余与状态图标（2026-10-13）

修复SHED_SKIN只清主状态、遗留剧毒计数导致已治愈仍扣血的问题：按原case清完整主状态、toxic计数及NIGHTMARE，保留混乱，同步当前Mon与玩家party。残余只有Poison状态使用toxic倍率，非毒残留计数不产生剧毒伤害，Burn仍普通计算。live用原SHED SKIN两行文字及poison/burn/sleep/paralysis/ice状态词，逻辑状态先清而图标保持到打印+固定64等待结束，图标请求/确认后再进入后续槽，不显示按A箭头或多余动画。原能力case host C672组，双方1344原状态/计数表示转换对照；20实际update与150非毒残留计数组合及原单/双蜕皮随机检查通过。最终2692 passed / 0 failed / 11 ignored，206.96s，监督exit0、源码hash一致，Linux/Web通过。私有v57副本使用合法特性迷你龙63/LEER并按原IV/EV/nature重算stats，实机四阶段截图已目视核验，HP在治愈/等待/图标期间不变，状态None正确保存，原存档SHA未变且原生二进制匹配当前构建。编译阶段Option状态类型不匹配已纠正并保留日志，不计为成功。其他残余内部bar/data、分组侧计时器、Future Sight时序、双打状态控制器与完整剧情活动平台验收仍待做。证据assets/recreation-shed-skin/acceptance.json，详见firered/docs/regression-shed-skin.md。完整复刻目标继续活动；未提交/合并/部署。


## 扎根、雨盘、剩饭的实时回复（2026-10-13）

三种endturn heal不提前改HP。原扎根/剩饭General动画先行且保留前一提示页，到printstring才替换；雨盘无额外动画。Sub跳过General动画但本体仍回复。打印→固定64等待→own native bar→datahp/party与低HP音效更新→确认→下一槽，bar终端仍旧实际HP。不改toy/Bide/phys/special，LEFTOVERS保留，满血/濒死跳过、RainDish遵循天气抑制。原C bar10组90callback，240实际update组合对照2160callback，三新增测试覆盖封顶、Q8/整数、旧页/动画条件、64等待与HP屏障、100→111→122→133→毒的顺序，旧RAIN DISH文本定位改原文案。首轮监督以143结束且无child.wait终态，绿色日志未作为成功证明，已确认相关进程缺失、归档中断记录并以独立监督重跑。最终2695 passed / 0 failed / 11 ignored，216.18s，监督exit0/源码hash一致，Linux/Web通过。私有v57蔓藤怪63/原CHLOROPHYLL/合法INGRAIN/LEFTOVERS，按原IV/EV/nature重算stats，双回复八阶段与11截图已目视核验，第二次从第一已提交HP开始，首轮实机因扎根按原规则禁止RUN，驱动未完成退出，已保留before-ingrain-exit并改合法VINE_WHIP结束战斗后核验保存；动画截图改为原脚本效果较明显的帧。最终HP及道具正确保存，原存档SHA未变，二进制匹配当前构建。其他berry/Wish/chip内部控制器、分组侧计时器、Future Sight时序、双打及完整剧情活动平台验收仍待做。证据assets/recreation-endturn-heal/acceptance.json，详见firered/docs/regression-endturn-heal.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打祈愿的对象与兑现控制器（2026-10-13）

修复Wish到期复活0HP及满血不提示，记录原队伍祈愿者名字（TRANSFORM取原Mon），换人仍显示原祈愿者但按当前受益者maxHP/2最低1回复。原位置2→当轮1→下轮0；到期HP0消耗counter但不提示/复活。回复分支General_WishHeal/Sub跳过→原caster WISH两行→64等待→recipient native bar→datahp/party/audio→确认→recipient regained health两行→64等待；满血无动画/bar，原WISH页→64→32pause→HPfull页→64。删除施放阶段原作没有的made-a-wish文案，旧wish顺序定位改原came true。原C bar10组538callback，80实际update对照4304callback；双方满血max1/47/180、死亡counter、换人/原名字/maxHP、active Bide/Sub及两页等待测试通过。最终2698 passed / 0 failed / 11 ignored，201.48s，监督exit0/源码hash一致，Linux/Web通过。私有v57 JIRACHI63 STAR按原IV/EV/nature与Slow经验/genderless，WISH施放轮不兑现，下一轮换原ODDISH18 BUD，原caster页及受益者max47半数23血条/写回/结果七图已目视核验，HP13→36而非caster max207的半数；RUN后受益者HP正确保存、原存档SHA不变、原生二进制匹配当前构建。首轮绿色与实机换人结果保留before-recipient-name，复核原昵称宏后补双方TRANSFORM受益者名字并重跑最终证据。初轮测试昵称Option/String类型错误已纠正并保留日志，非成功证据。施放move-end整体、双打Wish、其他残余/分组计时/Future Sight与完整剧情活动平台仍待验收。证据assets/recreation-wish/acceptance.json，详见firered/docs/regression-wish.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打噩梦与诅咒的实时持续伤害（2026-10-13）

两个旧即时扣HP槽改为残余kind1/2，原两行提示→64等待→Status_Nightmare/Status_Curse（Sub/半无敌跳过）→确认→own native bar→datahp/party/低HP音效→确认→faint，bar终端仍旧实际HP。不扣toy/不喂Bide/phys/special。awake存活者清nightmare，防止重新睡眠后无重施放便继续受伤。原两个table case host C240组，双方480条件/伤害/清理/脚本/RNG对照；C bar10组276callback，240实际update对照6624callback；100→噩梦55→诅咒10及噩梦KO不继续诅咒通过。初轮测试混淆sleep前置取消FLY/BIDE与后续动画/伤害桶，按原清理后状态修正期待；莓果和HEAL_BELL/SOUNDPROOF旧整回合断言混合了item/move与后续awake槽，改直接handler保留原隔音/非睡眠治愈不清标记的断言，并独立验证后续清理。全量初轮2700/1/11旧铃声断言失败已保存before-bell-stage。最终2701 passed / 0 failed / 11 ignored，205.56s，监督exit0/源码hash一致，Linux/Web通过。私有v57 GASTLY63 SHADE/原LEVITATE/合法CURSE按原IV/EV/nature和MediumSlow重算；敌方HP15→12、damage3，原提示/status2动画/血条中段终端/数据写回/菜单六图已核验，RUN/保存正常、原存档SHA未变、二进制匹配当前构建。Nightmare由C和实际update覆盖，未宣称实机完整ARM动画对比。名字审查确认apply_transform已保留原默认昵称，未做冗余全局改写。Ghost CURSE自身成本、其他持续伤害/berry/分组侧计时/Future Sight、双打及完整剧情活动平台仍待做。证据assets/recreation-volatile-residual/acceptance.json，详见firered/docs/regression-volatile-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打束缚的持续伤害、解除与动画选择（2026-10-13）

WRAP槽先减计数，剩余非零General_TurnTrap（Sub跳过）→原hurt/by MOVE页→64等待→native bar→datahp/party/audio→确认→faint；动画期保留上一页，bar终端仍旧HP。不扣toy/不喂Bide。最后计数只原freed/from MOVE页与64等待，无动画/bar/damage，不清MeanLook/Ingrain。0HP不减计数。补以前缺失的AnimTask_GetTrappedMoveAnimId，83/250/128/328映射Fire/Whirlpool/Clamp/Sand，其余Bind/Wrap，args0立即写且task同次自销毁，消除错误默认task/分支。原C selector65536参数（原头文件值核对），WRAP case864组双方1728，bar10组90callback，240实际update对照2160callback及解除/其他限制/dead guard；四个初始新增测试与既有绑定/持续次数等18专项通过；取图发现ConstrictBinding默认生命周期使图形提前消失，移植原暂停/释放/重复压缩/销毁及Target基本坐标与仿射变体，新增三项回调/原C1440行/可见性检查，旧绿色但图形不足证据保留before-binding-port，原3..6初始化不改。编译阶段双重可变借用/测试私有helper调用已纠正保留日志，非成功证据。最终2708 passed / 0 failed / 11 ignored，211.53s，监督exit0/源码hash一致，Linux/Web通过。私有v57 DRATINI7 CURL/合法WRAP、零IV/EV Hardy原种族数值，实机绑定动画先于提示、敌方HP12→11 damage1六阶段已目视核验，RUN/保存正常、原存档SHA未变、二进制匹配当前构建。原C/VM/update覆盖其他束缚与解除，不宣称全部类型原生画面/ARM逐帧一致。其他施放/持续伤害/berry/分组计时/Future Sight、双打及完整剧情活动平台仍待做。证据assets/recreation-wrap-residual/acceptance.json，详见firered/docs/regression-wrap-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 延迟攻击移至持续伤害和濒死处理之后（2026-10-13）

原BattleTurnPassed先field/battler residuals与HandleFaintedMonActions，再HandleWishPerishSongOnTurnEnd（future先于perish）。将finish_turn提前结算的FUTURE_SIGHT/DOOM_DESIRE提取ent_future_attack，实时表49槽在濒死处理之后执行；eager计划也同步位置。回复控制器完成后才扣计数、做命中伤害计算和进入原landing提示；静默槽仍同次调用。实际update新增三项：双方×两招×八种子32扎根交互（1HP→11再命中余2..4或miss保持11），双方仅剩一只中毒1HP先结束而无future，future先于perish计数。第一次专项因误把所有种子当成命中失败，按实际miss页核验修正并保留日志。最终2711 passed/0 failed/11 ignored，205.32s；Linux/Web exit0、验证前后源码hash一致。未访问或修改存档；本轮没有原生截图，证明范围为原文顺序与实际update交互。原文另确认future应优先伤替身、SKIP_DMG_TRACK不喂Bide，当前内部代码仍不符，及固定等待/bar/datahp/moveend/双槽、perish完整流程仍待修复。证据assets/recreation-future-endturn-order/acceptance.json与firered/docs/regression-future-endturn-order.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击优先伤替身且不累计忍耐（2026-10-13）

原HandleWishPerishSongOnTurnEnd设置SKIP_DMG_TRACK，原Cmd_datahpupdate优先扣替身、过量不溢出本体、两分支不喂gTakenDmg。现独立apply_future_attack_damage修正这两差异，替身耗尽只原fade动画与原两行提示，只有本体归零才faint；玩家本体写回同步party/低HP音效。实时新增ApplySingleFutureDamage，攻击动画与替身承伤原提示结束才实际写回；eager接口继续立即得到最终模型。原完整C函数100组合×双方200对照；实时双方×两招×四替身16场景，动画期HP/替身尚旧、不溢出、fade有界与忍耐保持；100种子miss分支。专项括号/RNG类型编译错误已修正保留日志，最终三项通过。全量2714 passed/0 failed/11 ignored，214.54s，Linux/Web实际exit0且源码hash一致。未访问修改存档；本轮没有原生取图，动画像素仍待验收。固定等待/命中随机发生帧/震动/bar/datahp确认/Endure与FocusBand/其他伤害桶/moveend/双槽、完整剧情活动平台仍需继续。证据assets/recreation-future-damage/acceptance.json与firered/docs/regression-future-damage.md。完整复刻目标继续活动，未提交/合并/部署。


## 延迟攻击的实时等待、命中闪烁与血条写回（2026-10-13）

实时SingleFutureAttack接管到期攻击：原提示打印→固定64等待→命中/随机伤害抽取→两种原general攻击动画→原32计数每4切可见的blink（不可见目标直接确认）→本体native bar/独立-1终端→实际datahp与party/音效→确认→结果→faint屏障。替身使用原承伤/消失页的按键等待，写回后原fade，继续不溢出、不喂Bide。未命中按原MOVE_RESULT_FAILED暂停32→But it failed!→64，修复旧实时miss文字；本体Endure/Focus Band夹至1HP，保留概率抽取/不耗物品及原survival结果/64，Band先原general动画。双方blink原C各33回调一致；bar原C30场景312行，实时40场景与1320blink比较，RNG/固定等待/bar/终端写回/party/濒死屏障及miss、survival三新增专项通过，既有future16专项也通过。最终2717 passed/0 failed/11 ignored，207.85s，Linux/Web实际exit0/源码hash稳定。四张实际Battle::draw合成战斗渲染PNG已目视检查（180动画、177移动、172终端模型180、172写回），不冒充native/ROM或合法存档；没有访问/修改存档。原完整accuracycheck能力/道具/必中/半无敌、healthbox命中特效、其他伤害桶/moveend/双槽、eager旧呈现、原生存档及ARM调度取图、完整剧情活动平台仍待对齐。证据assets/recreation-future-controller/acceptance.json与firered/docs/regression-future-controller.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击的能力道具命中修正与回合护盾清除（2026-10-13）

新增future_accuracy_gate/hits共享于实时与eager：锁定先于半无敌且两种gate无RNG，识破忽略目标闪避，原等级比例后依序复眼130%、有效沙暴沙隐80%、物理活力80%、闪光粉90%/悠闲薰香95%，分别整数截断，数值分支原Random%100+1且保留超过100的抽取。原TurnValuesCleanUp(TRUE)在任何回合结束效果前清Protect/Endure，现finish_turn同步该边界，防止忍住错误挡future。原比例表/完整AccuracyCalcHelper/accuracy算术尾部C51840行，双方103680对照hit与draw；真实RNG包装/CloudNine/锁定与真实FinishSingleTurn护盾先清、1HP目标被击倒三新增专项通过。四处旧完整plan_turn后护盾true断言改为成功提示与false，原挡招/HP/PP/连续概率验证保留。最终2720 passed/0 failed/11 ignored，240.04s；Linux/Web exit0，源码hash一致。没有访问修改存档或本轮截图。C范围明确dynamicType0、正常教程/护盾退出、吸收桩与符号常量，非全Cmd/ABI/ARM证明。前阶段直接Arm控制器Endure测试只证明合成分支，不能当实际完整游戏忍住可挡future；回归文档已补说明。原残留dynamicType的跨动作生命周期、Enigma/教程/吸收失败副作用、healthbox/buckets/moveend/双槽及完整剧情活动平台仍需推进。证据assets/recreation-future-accuracy/acceptance.json与firered/docs/regression-future-accuracy.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击物理伤害记录与动态类型待办审计纠正（2026-10-13）

原HandleAction_ActionFinished每次动作结束清gCurrentMove=MOVE_NONE及dynamicMoveType=0，回合启动也清dynamic；future回合函数不重设两者。此前声称HIDDEN_POWER/WEATHER_BALL动态类型残留到延迟攻击、列作待实现，是漏读该动作结束函数的错误假设，现依据原文明确作废，相关回归文档追加纠正，历史acceptance不伪改。原accuracycheck显式stored move仍读其类型；datahp读MOVE_NONE原Normal类型，所以双方FUTURE_SIGHT/DOOM_DESIRE本体承伤更新物理桶实际HP损失，不覆盖特殊桶，SKIP_DMG_TRACK只跳过Bide累计。共享write_future_attack_hp现于datahp时同步物理桶，0伤害写0、过量夹剩余HP，替身不碰本体桶。原完整C函数120组合×双方240对照及双方×两招×两替身8实际update屏障两个专项通过。最终2722 passed/0 failed/11 ignored，211.84s；Linux/Web exit0，源码hash稳定。未访问修改存档，本轮无截图。healthbox命中特效、完整moveend/物品/记录/双槽、Enigma/教程特殊accuracy与原生ARM取图、完整剧情活动平台仍待推进；不存在上述跨动作动态类型新增组件的必要待办。证据assets/recreation-future-buckets/acceptance.json与firered/docs/regression-future-buckets.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击命中时血条面板的原21回调震动（2026-10-13）

原DoHitAnimHealthboxEffect/SpriteCB_HitAnimHealthoxEffect初始+1、每次翻转、21次归零并销毁，在32计数人物blink期间独立结束。现future_healthbox_y按实时命中CB2启动帧与blink并行更新，姓名/性别/等级/状态/HP字样/条/玩家数字同步上下1px，人物与另一面板不平移，受击人物不可见直接确认。原完整初始化+callback C21行，双方×有无替身4场景84偏移对照、人物偏移/旧HP/先归位/不可见2场景，面板内部/另一侧/独立人物区域逐像素检查三专项通过。首次像素检查区域包含原32高敌方框底边而失败，改独立人物区保留其他检查，失败日志保留。最终2725 passed/0 failed/11 ignored，210.22s，Linux/Web exit0、源码hash稳定。八张实际Battle::draw合成基准/±1/归位PNG已目视核验，不冒充native/ROM/合法存档；未访问修改存档。取图另确认旧敌方PSN/HP字样重叠，原UpdateStatusIconInHealthbox会替换HP两tile透明/左框，本轮位移正确不代表该既有UI已对齐，原文证据已记录下一步修复。普通命中/nativeOAM/moveend/物品/记录/双槽及完整剧情活动平台仍需推进。证据assets/recreation-future-healthbox-hit/acceptance.json与firered/docs/regression-future-healthbox-hit.md。完整复刻继续活动，未提交/合并/部署。


## 状态图标切换原HP标签图块（2026-10-13）

原UpdateStatusIconInHealthbox在主要异常状态下，单打敌方与双打双方HP精灵前两tile改为透明/原左框，无状态恢复HP两tile；单打我方保留HP。现共享draw_healthbar_label，单打敌方/双打四框同步可见status分支，沿原素材/fade/flash/偏移，不让HP遮PSN等状态图标；混乱不算主要状态。原完整C函数和gfxID宏28行tile拷贝选择逐像素对照，单打保留我方不透明HP标签、双打真实入场四框左边框、双方解除状态整张240×160恢复基准三专项通过。早期测试常量/入场/矩形及修订括号/API/颜色假设已修正，失败日志保留，原C与整图恢复检查未删。最终2728 passed/0 failed/11 ignored，209.25s，Linux/Web exit0，battle/double等源码hash稳定，原图块素材hash未改。七张实际引擎合成清除/中毒/混合/恢复PNG已目视核验；另当前Linux二进制私有v57原CHARIZARD63统计/合法TM TOXIC10PP、玩家Poison160HP，真实Route1双方中毒菜单HP133、敌14均存活，原生PNG确认敌PSN无HP重叠/我方HP保留，RUN/保存正常，原存档SHA未变/二进制匹配。合成图不冒充native/ROM，双打native及无条HP数字切换模式未验收；普通命中/moveend/道具/记录/双打future及完整剧情活动平台继续。证据assets/recreation-status-hp-label/acceptance.json与firered/docs/regression-status-hp-label.md。完整复刻继续活动，未提交/合并/部署。


## 双打行动菜单START切换我方HP数字显示（2026-10-13）

原HandleInputChooseAction的START在A/B/D-pad之后调用SwapHpBarsWithHpText，仅双打我方已归位的框逐个切换，敌方保留条，无选定行动/SE。现hp_numbers_no_bars双我方状态及对应输入、逐框slide ready、移动/目标/包/party不切，数字用原bold下半字形tile1..3/4/5..7与原corner116，首tile透明保持状态；渲染取现有nativebar.shown但实际滚动场景未单独验收。原gbagfx+完整LUT/decompress C-O0生成空格/数字/斜杠12 glyph768pixel，并与源PNG/原索引映射逐字节一致；corner116切片/色板通过现有HPtile1/2校验。原Swap完整C32条件行，当前滑入能表示的double ready none/left/all12行实际START对照；检查RNG/HP/行动不变、无SE、移动菜单忽略/A优先，两专项通过。早期frame字段及连续送出帧像素误差已修测试；初版全框就绪改逐框就绪，主动停止旧全量实际-15保留before-per-box-ready，不算成功证据。最终2730 passed/0 failed/11 ignored，217.94s，Linux/Web exit0、源码/新原素材hash稳定。三张实际DoubleBattle::draw合成条/数字/恢复PNG已目视核验，状态不变/敌框不变/固定显示帧全图恢复，不冒充原生/ROM；未访问修改存档。数字实战扣血回复/原生double/ARM-OAM调色、Safari/其他callback ready及切换行为、普通命中/moveend/道具/记录/双槽及完整剧情活动平台继续。证据assets/recreation-double-hp-text/acceptance.json与firered/docs/regression-double-hp-text.md。完整复刻继续活动，未提交/合并/部署。


## 双打数字模式实时扣血与贝壳之铃回复验收（2026-10-13）

原CompleteOnHealthbarDone每次MoveBattleBar非-1返回值更新HpText，终端才确认并允许datahp。实际shared双打入场/START/选择SEISMIC_TOSS+SPLASH走live_strike：对我方搭档扣30（max47 Q8/max180整数），攻击敌方后SHELL_BELL回复3（20→23/max47、100→103/max180）；原完整CalcNewBarValue/CalcBarFilledPixels C4组72回调全部在实际UI更新中核对current/shown/pixels与数字区像素，整个滚动/-1模型旧，DataHp/PostHpData才写新HP。数字区期望用原C shown临时作静态模型输入隔离live_strike后立即还原，仅作为binding像素验证，不冒充游戏提前写回。既有生产逻辑已正确，无需更改，新增两个回归锁定证据。六张实际引擎合成165/180、150终端/写回、101/180、103终端/写回PNG已目视核验，相同终端/写回PNG本身不证明model时序，断言提供该证据。最终2732 passed/0 failed/11 ignored，207.35s，Linux/Web exit0且源码/素材hash稳定。无存档访问修改；PORYGON控制器边界参数非合法存档通关，未声明native/ROM/ARM截图。数字原生double/0HP/faint/换人/其他回复与普通命中/moveend/道具/记录/双槽/完整剧情活动平台继续。证据assets/recreation-double-hp-text-live/acceptance.json与firered/docs/regression-double-hp-text-live.md。完整复刻继续活动，未提交/合并/部署。


## 双打数字 HP 的 Linux 原生私有存档验收（2026-10-13）

当前Linux游戏二进制真实Route12 GIA & JES双打，私有v57保留CHARIZARD63/ODDISH18原统计与合法GROWL/SWEET_SCENT、STRENGTH/ABSORB20PP。START数字模式实战敌攻177→174→171，滚动/-1终端旧模型直到DataHp；恢复条正常。另走路草当前40/47实际ABSORB伤4回复40→42，截图41中途/42终端/42写回，PostHpBar与PostHpData全部记录模型仍40，PostHpReturn42。两场胜利返回overworld并保存副本；源存档SHA未变、二进制匹配；回复运行实际exit0。PNG来自实际native进程framebuffer，已目视核验，不冒充ROM或宿主窗口/GPU。初版PP25证据弃用保留；两次回复失败是验收脚本漏独立target阶段误选SWEET_SCENT，现修正输入驱动，不能据此声称游戏目标自动切换缺陷。生产源码未改，逐项核对既有完整2732/0/11及Linux/Web成功源码hash复用。证据assets/recreation-double-hp-native/acceptance.json与firered/docs/regression-double-hp-native.md。0HP/濒死/换人/其他回复、完整剧情活动平台仍需继续，完整复刻未完成；未提交/合并/部署。


## 双打已倒下队友目标改选原作攻击者对面位置（2026-10-13）

原HandleAction_UseMove在所选同侧目标缺席时改选攻击者对面同flank敌人，再缺席则另一flank；旧pick_target同侧仅alive，队友倒下直接取消攻击。现保留存活队友目标，已倒下同侧目标按原顺序回退，且不在替换后再Follow Me/Lightning Rod重定向。原最后absent分支逐字提取host C、原position/side语义72组双方/两flank/所选存活与缺席mask与实际pick_target一致，无新RNG；缺席队友另设置lure/LR确认不重新重定向。shared实时SCRATCH双方四actor×正对敌人有/无8场，实际matched目标、准备/DataHp前旧HP、写回实际伤害及其他槽不误改验证通过。这是执行前设定队友倒下，未冒充前一招击倒队友的完整合法存档通关，原C分支非完整函数/ARM证明。早期测试字段target编译失败修为target_slot并保留日志。最终2734 passed/0 failed/11 ignored，224.53s，Linux/Web exit0，初末源码/fixturehash稳定再核对当前树。本轮无截图或存档访问。证据assets/recreation-double-absent-ally/acceptance.json和firered/docs/regression-double-absent-ally.md。完整剧情活动平台及其他战斗差异继续，完整复刻未完成；未提交/合并/部署。


## 双打完整回合中队友先倒下再改选目标（2026-10-13）

补足前阶段直接设倒下目标后执行攻击的证据范围：shared实际入场与A/D-pad菜单选SCRATCH至1HP存活队友、另一玩家SPLASH，合法native seed仅控制AI目标且保留turn-start抽取/AI选招/速度排序；更快敌方实际SEISMIC_TOSS先击倒队友，随后排队SCRATCH正确改选敌方。玩家左右actor×敌右有/无4场覆盖正对与另flank回退。验证选择时存活、先手敌方DataHp仍旧1HP、后续攻击队友HP0/fainted及prepared实际新目标、敌方DataHp前旧HP/后写伤害、其他存活槽不误伤、两招各扣1PP、回合推进1且pending_turn清空。新增1回归，无生产行为修改；原C72组证明见前阶段。最终2735 passed/0 failed/11 ignored，207.66s，Linux/Web实际exit0，初末源码fixturehash稳定再核对。本场PORYGON/HP速度/seed是合成控制器验证，不冒充合法存档/native/ROM；无存档访问或截图。证据assets/recreation-double-ally-turn/acceptance.json与firered/docs/regression-double-ally-turn.md。完整剧情活动平台及其他战斗差异继续，完整复刻未完成；未提交/合并/部署。


## Linux真实双打队友倒下改选与强制选人缺口（2026-10-13）

私有v57原CHARIZARD63/ODDISH18统计，当前HP1/180及40/47，合法STRENGTH15PP/ABSORB20PP，通过实际Route12 GIA & JES菜单选ABSORB至存活喷火龙。STRENGTH先击倒会BITE的NIDORAN_F，随后敌HORN_ATTACK真实击倒喷火龙；ABSORB按原攻击者对面已缺席→另一flank改至NIDORAN_M实伤4、回复40→42；DataHp前0数字/模型1、后HP0以及回复terminal42/模型40均有断言/实际native framebuffer截图，八张目视检查。第一轮敌打走路草且畏缩、第二轮喷火龙倒下但走路草畏缩，失败保留；第三轮改选通过但脚本误在战斗中debug保存断言失败，保留且不算正常游戏战后保存故障。最终重跑实际exit0并完成训练家战斗、返回overworld后私有保存CHARIZARD0/ODDISH28/RATICATE56；训练家胜利旗标写入，原存档SHA未变，二进制匹配；无生产改动、同一源码2735/0/11及Linux/Webhash复用核对。确认新缺口：replace_fainted自动选首个活bench并派RATICATE，未出现party阶段；原BattleScript_HandleFaintedMon训练家路径openpartyscreen BS_FAINTED要求玩家选人，双打仅跳过可选shift问答。下一步需强制选人/不可取消/拒绝活动槽蛋濒死/双槽顺序预留/撒菱再次濒死重选。本阶段不得据自动换入算完整原作换人验收。证据assets/recreation-double-ally-native/acceptance.json与firered/docs/regression-double-ally-native.md。截图为native进程framebuffer非ROM/宿主GPU；完整复刻继续活动，未提交/合并/部署。


## 双打濒死强制玩家选人及party实时状态同步（2026-10-13）

生产shared/live replace_fainted不再自动选首个bench，原battler ID顺序缺席标记在消息/经验完成后开强制party，B/CANCEL不可退、濒死/蛋/活动槽拒绝，玩家可选非首个有效备用，无新行动/回合/PP消耗。已选者占位，双槽依序选择；玩家撒菱换入又倒下不自动walk bench，存储0HP后重选同槽，恢复pending_turn前处理入场重选。两新增专项覆盖非首个选择、拒绝/不可取消、无RNG/行动消费、双槽次序与占位、1HP三层撒菱后重选；旧eager测试路径保留自动替换，不当作生产证明。原生发现走路草模型42而party40，修advance_required先store两live提交状态/HP/PP并加HP17专项断言。初版native拒绝断言误读dbattle.msg（未含bench_msg）exit1保留；发现旧HP后精确PID主动中断native exit130，初版2737/0/11/245.49s与Linux/Web成功归档before-party-live-sync，不作为最终证据。最终2737 passed/0 failed/11 ignored，206.20s，Linux/Web实际exit0，源码hash稳定复核。修后实际Route12 GIA & JES私有v57原统计/合法STRENGTH15/ABSORB20，选存活队友→敌击倒→ABSORB改选/回复42→强制party显示42/47，B不退出、Charizard无能量/Oddish已在场提示截图核验，按键明确选RATICATE后继续、胜利返回overworld保存Charizard0/Oddish27/Raticate52；源存档SHA不变/二进制匹配/native exit0，12张native framebuffer目视通过，非ROM/OSGPU截图。原SEND OUT/SUMMARY操作窗、Summary控制器、拒绝音效/打印确认、完整换入调度与敌方/legacy及完整剧情活动平台仍待对齐，不宣称完整party UI或复刻完成。证据assets/recreation-double-forced-party/acceptance.json与firered/docs/regression-double-forced-party.md。完整复刻继续活动，未提交/合并/部署。


## 双打强制选人原操作窗、只读SUMMARY与按键音效（2026-10-13）

按原HandleChooseMonSelection/GetPartyMenuActionsTypeInBattle，A选成员先开SEND OUT/SUMMARY/CANCEL（蛋只有SUMMARY/CANCEL），SEND OUT才判无能量/占位，拒绝A/B确认返强制party，操作窗B/CANCEL仅关窗；主party取消原SE_FAILURE，其余接受/移动/发送及SendMon拒绝原SE_SELECT。提取共用StartMenu draw_summary保留场外字段渲染；battle局部只读Summary可浏览成员/Info/Skills/Moves/详情、既有21帧flip、eggInfo/非Info跳egg，退出回最后查看成员操作窗，详情不能swap且原PICK不误SWITCH。原文再核音效：详情A即使不能swap仍SE_SELECT，B退出详情/summary不额外SE，新增事件断言。新增1专项与改按键的既有2专项保留不可取消/无效/双槽/占位/撒菱重选，不把旧直接A发送或egg直接拒绝当原作预期。早期Path借用/flip参数编译失败保留；native12帧旧脚本等待误读注释，修21后UI成功；修前2738/0/11/205.02s及native成功保留before-audio，最终均重验。最终2738 passed/0 failed/11 ignored，211.20s，Linux/Web exit0且源码初末/当前hash严格一致。最终Linux同一二进制真实Route12私有v57原统计合法moves，从队友倒下开强制party、refuse与popup、实际RATICATE Info/Skills64HP/MovesInfo TAIL_WHIP只PICK、B返回popup SEND OUT正常；训练家胜利/overworld保存Charizard0/Oddish27/Raticate64，源存档SHA不变/native exit0。17张native进程framebuffer和2张shared合成图目视核验，四张最终Summary与已阅pre-audio逐字节一致，不冒充ROM/OSGPU。原loader/fades/cry/成员切换callback、拒绝printer完成才确认、完整换入调度及剧情活动平台仍需推进，完整复刻未完成。证据assets/recreation-double-party-actions/acceptance.json和firered/docs/regression-double-party-actions.md。未提交/合并/部署。


## 双打SUMMARY开关页回调、独立调色板与首次鸣叫（2026-10-13）

原party关闭delay-2/0→16后，按CB2_SetUpPSS正常/egg BG/sprites/strings逐回调加载；step13 normal16→0开始，setup不UpdatePaletteFade，FinishSetup后RunTasks先读active再tick，inactive callback发首次Cry_ByMode(pan0)，蛋不发、之后才输入。B/InfoA请求退出，next callback normal0→16，link空等状态后active清除回party初始化while常驻资源路径，再delay-2/16→0返最后成员popup；party重建把图标clock归零。原四完整C函数resource/GPU/printing leaf noop、normal/egg/0..2 busy共213行step/substates/BeginFade/Done与实际SummarySetup一致，不冒充ARM/资源IO/OAM。实际CPU资源已常驻用busy=false。新增4回归：213C行、正常51/弱50/状态弱/egg无cry四流输入锁/33或36setup/cry在inactive后/不吃按钮/返回clock0；party BG4/OBJ0独立pixel；实际popup遮status及黑/白fade BGowner。最终mask显式按绘制顺序清每box后绘BG与最后窗口覆盖处OBJ，不按RGB判断；非fade绘制party8专项pass/1ignored。原非黑同RGB猜测夹具失败保留，不声称旧显示已有错色；parse/导入/egg无可用bench夹具修正保留，主动停自身test exit-15两次保留不当pass；初版2741/0/11/253.84s及native成功归档before-exact-foreground-mask。最终2742 passed/0 failed/11 ignored，247.93s，Linux/Web实际exit0，初末/当前源码hash一致。最终同一Linux二进制真实Route12私有原v57统计合法moves，Summary开关真实fade/黑屏、RATICATE首次normal cry id19 pan0 startedTrue frame1795，查看/返回popup/明确send/win/overworld保存Charizard0/Oddish27/Raticate64，源存档SHA未变/native exit0。五shared合成transition、五最终nativefade/load与returnpopup目视，20最终native PNG与修前已阅字节一致、return因clock改动已核验；非ROM/宿主OSGPU截图，事件派发不当扬声器听觉证明。ARM资源时序/global palette toggle、成员切换cry与portrait bounce、退出仍播放时StopCryAndClearCrySongs、refusal printer确认/完整换入及剧情活动平台仍待推进，完整复刻未完成。证据assets/recreation-double-summary-transition/acceptance.json与firered/docs/regression-double-summary-transition.md。未提交/合并/部署。


## SUMMARY退出的最新鸣叫立即停止与模板清空（2026-10-13）

原Task_DestroyResourcesOnExit fade inactive后IsCryPlayingOrClearCrySongs，primary playing才StopCryAndClearCrySongs；Stop只m4aMPlayStop(gMPlay_PokemonCry)，TrackStop立即清关联channel status/track，脱离track的release尾音不在链中；clear模板是独立操作。新增typed条件poll-stop-clear/无条件stop-clear，SfxBus按latest primary endpoint选StopCryAndClearSongs或ClearCrySongs，volume0控制日志started标primary活跃，不当新PlaySE；保留BGM/SE/duck任务，原destroy callback才发一次。共享CPAL/Web Mixer立即删latest linked voices、保留同player脱离尾音/另一player/BGM/SE，双templates仍next SoundMain清不冒充StopAll，duck由原任务恢复。cry14专项通过（conditional active/自然结束/idle、unconditionalidle、不误音乐/SE/duck、32000/44100/48000双player/脱离Roar1尾音/清时机、真实退出callback）；原sound.c两完整函数host C leaf桩4原调用次数作参考，未称全部ARM通道差分。最终2744 passed/0 failed/11 ignored，278.96s，Linux/Web exit0、初末/当前sourcehash稳定。最终Linux同一二进制真实Route12私有v57原统计合法moves，0HP喷火龙weak Summary立退→destroy frame1801 startedTrue；浏览RATICATE后退→frame1993 startedFalse只clear，均control volume0；return popup截图核验，训练家win/overworld保存Charizard0/Oddish28/Raticate64，源存档SHA未变/native exit0。PCM共享Mixer试验不冒充扬声器听觉或ROM/ARM证明。无条件接口供后续member-switch case0，完整成员切换/新cry/portrait bounce、ARM资源/refusal打印与完整剧情活动平台仍待推进，完整复刻未完成。证据assets/recreation-summary-cry-stop/acceptance.json与firered/docs/regression-summary-cry-stop.md。未提交/合并/部署。


## SUMMARY 成员切换回调与新鸣叫（2026-10-14）

双打强制换人 SUMMARY 上下浏览改为逐回调切换：接受输入同帧无条件 StopCryAndClearCrySongs，随后销毁画像、读取成员、清窗口、复制新文字，case11 重建画像并发 normal/weak cry（蛋静音），完成后恢复输入；不额外发 SE_SELECT。原任务完整 C 函数以叶函数桩运行，正常/蛋及0–2次link busy共84行与Rust步骤/事件比较；控制器专项覆盖输入锁、弱cry、egg静音及四阶段截图。全量2746 passed/0 failed/11 ignored，247.18s；Linux/Web实际exit0，初末与当前源码hash一致。最终同一Linux二进制用私有v57存档实际Route12双打，强制换人浏览RATICATE→PIDGEY→RATICATE，两个stop控制及两个normal/pan0新cry、无SE_SELECT；五张native成员切换图已目视，继续换人、训练家获胜、返回overworld并保存，源存档SHA不变/native exit0。证据assets/recreation-summary-member-switch/acceptance.json与firered/docs/regression-summary-member-switch.md。中间窗口背景/调色板为现有渲染组合，尚无独立原ROM VRAM对照；画像动作与ARM资源调度仍待完善，完整复刻未完成。本轮收尾至此，未提交/合并/部署。


## SUMMARY 成员切换的窗口上传时机修正（2026-10-14）

复查原 bg/text_printer 发现上一版 case3 清 WRAM 后直接显示空窗口不正确，产生洋红标题条；原正文使用 TEXT_SKIP_DRAW，case10 前仍旧窗口。现改为保留旧内容，case9 先显示新标题/controls及普通成员等级昵称（性别速度0上传整窗），case10 才更新正文。蛋 case9 不上传昵称；原函数参数str未用，最终该栏为空，删除错误No data字样。新增真实framebuffer断言覆盖提交前稳定、header先换/body仍旧、提交后新正文及egg空栏；原完整函数和hash留档。专项13 passed，全量2747 passed/0 failed/11 ignored，Linux/Web实际exit0，初末和当前源码hash一致。Linux同一二进制真实Route12私有v57双打，RATICATE→PIDGEY→RATICATE两次切换，旧文字与清WRAM后截图逐字节一致；六张native成员帧目视确认无空白洋红条、新昵称先于正文、随后画像重建及原鸣叫断言通过；继续换人、训练家win、返回overworld保存成功，源存档SHA未变/native exit0。首次新增断言坐标类型编译失败保留targeted.log，不计为通过。证据assets/recreation-summary-member-vram/acceptance.json与firered/docs/regression-summary-member-vram.md。正常及时DMA路径窗口边界已修，闪光BG palette提前变化、蛋页签、真实ARM/DMA积压与画像动作仍待完善，完整复刻未完成。未提交/合并/部署。


## SUMMARY 蛋专用背景、页签与完整孵化提示（2026-10-14）

此前蛋沿用普通Info背景/多页页签，缺少右窗名称，提示从x167开始裁切。现引入原PageEgg完整1280字节tilemap（与SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc原ROM 0x08E9BBCC解压逐字节相等），按原345+[17,48,2,2,2,2]/[33,64,2,2,2,2]重建单页页签，转换器补齐两个输出且临时运行完整extract_summary复现一致。蛋右窗显示NAME/STATE及(167,35)名称，提示移至原(127,61)/行距14，四档≤5/10/40/>40完整；英文RenderText实际只按glyph width前进，保留有效字距0。切换case9新控件/旧背景页签，case10随正文提交蛋背景页签；左上昵称最终空白。14项Summary专项通过，全量2748 passed/0 failed/11 ignored，data专项/Linux/Web/native实际exit0、源码初末当前hash与原生binary一致。四档最终preview、原生egg header/commit/ready/Right忽略画面已目视；私有Route12双打以第五bench HORSEA标为egg的QA夹具验证普通→蛋→普通、蛋静音/不能翻页、四次stop及三次normal cry、无SE_SELECT，返回换人/赢训练家/overworld保存成功，源存档SHA未变。该私有fixture只证明UI，不声称育种流程验证。最初页签断言比较被控件覆盖两列失败保留；曾按字体template误加1字距导致预览clip，原Latin渲染分支核对后纠正，自身中断的旧全量test终态-15/监督241留before-latin-spacing，不计pass。证据assets/recreation-summary-egg-page/acceptance.json及firered/docs/regression-summary-egg-page.md。特殊/交易/活动来源memo、坏蛋、画像动作、闪光BG palette及ARM/DMA仍待完善，完整复刻未完成。未提交/合并/部署。


## SUMMARY 蛋来源说明与领取元数据（2026-10-14）

蛋memo从固定DAY-CARE改按原版本/位置/fateful/owner判定选择五种原文本。owner仅ID低16+忽略ext控制码的名字，OT getter7字节；data原字节比较对原memo/owner/字符串完整函数host C的4368行逐项一致。界面将当前英文命名字符编码为7字节；外部raw-name导入/真实link未实现，不据host桩冒充ARM/解密。Mon新增默认met_game4/可选met_location/显式bad marker，旧特殊可读标签可兼容，缺失OT不臆补，JSON不推断GBA checksum。场外传实际玩家名/id，双打冻结玩家id并接入两入口。脚本赠蛋保存0xFD；DAYCARE交付补当前OT/原地点/版本且metlevel0，孵化原始地点随可读地点更新。现有Game领取/赠蛋/孵化回归增加字段与正确memo断言。最终data509 passed/0 failed/0 ignored，app2749 passed/0 failed/11 ignored，Linux/Web/Route12 native driver均实际exit0、初末当前源码hash与运行binary一致。五shared原文案图及双打private SPECIAL EGG同OT→traveling-man图已目视，切换/静音/换人/赢训练家/overworld保存新字段成功，源存档SHA未变。额外三个场外private HORSEA egg变体从START/POKEMON/party4/SUMMARY实际显示traveling-man、nice-place、trade，30空闲帧像素稳定，保存metadata不变；field driver exit0，各game进程验收后Game.close主动SIGTERM实际-15并reaped，未伪称app自然exit0。两次误用双打RIGHT布局的field导航失败与初次字段patch/data编译失败日志均保留。场外探针另确证egg进入Summary仍发底层HORSEA normal cry，已列下一项缺口，未将来源验收扩大为整体Summary完成。证据assets/recreation-summary-egg-origin/acceptance.json及firered/docs/regression-summary-egg-origin.md。外部名称编码/link/BadEgg完整行为/画像/ARM资源及完整复刻仍待推进。未提交/合并/部署。

## 场外 SUMMARY 蛋静音与原整数血条鸣叫规则（2026-10-14）

场外确认SUMMARY原先让egg发底层HORSEA cry；共享summary_mode现过滤egg及显式bad marker，接入场外、双打setup/member与进化选招。ShouldPlayNormalMonCry原以48像素整数血条fraction>24为普通，修正旧hp*2比较：51/100、52/100弱，53/100普通；92/180、93/180弱，94/180普通，FULL优先。主状态adapter排除Some(None)、Sleep(0)及挥发Confusion；放球同步使用。另原文确认野生滑入和孵化直接PlayCry_Normal，保持这些入口无条件Normal。原完整HP/cry函数host C14210行与fixture逐项一致；data511 passed/0 failed/0 ignored（3.65s），app2749 passed/0 failed/11 ignored（248.45s，监督282.52s），Linux/Web实际exit0，47个源码/素材/夹具初末当前hash一致。七个Linux同一二进制场外私有存档实测：egg/bad-egg均0cry，hp92与Poison各1weak，hp94/Some(None)/Confusion3各1normal CHARIZARD/pan0；七张INFO framebuffer已目视、30空闲帧图逐字节稳定，返回overworld/保存元数据保留、原存档SHA9561…aa120未变。实际driver exit0（61.62s），各game清理主动SIGTERM实际-15并reaped，不当自然exit0。声音证据为SFX派发，非扬声器听感/ROM ARM；INFO画面不单独证明HP状态。场外仍确认frame275发cry，原setup/fade/PLAYCRY输入门/成员切换/退出清理待做；bad fixture仍名EGG，未认证BadEgg名称画像/checksum全流程，typed status不承载任意原始位组合/toxic-counter-only。本小部分已收尾，完整复刻继续活动。证据assets/recreation-field-summary-cry/acceptance.json与firered/docs/regression-field-summary-cry.md。未提交/合并/部署。

## 场外 SUMMARY 完整进入、成员浏览与返回回调（2026-10-14）

场外SUMMARY由确认即切页/cry改为party -2 fade→独立Show→SummarySetup→Run/PLAYCRY，inactive发cry后整callbackreturn；次callback才输入。上下按真实party不循环，Info含蛋其余页跳蛋，同输入帧Stop/new priority0 member task，按header/body/画像提交顺序重建和cry、Done前锁输入。Info A有SE退出，B无SE，START忽略；MovesInfo B先drop拾取、再退Moves，保留独立select/forget/进化。退出fade/link空等/inactive条件stop-clear→独立Return/PartyLoad→首PartyUpdate无SE创建最后成员popup→inactive同callbackhandler，subcursor0与新iconage；Game外SELECT仅menuNone注册道具/OSD。原完整控制函数host C271行，直接比Case0及normal/egg/invalid return Case1–3共180callback，Case4link未移植；初参考noop BlendPalettes漏stage21/Setup12预黑已修原完整函数，错误参考/继承bank试验保留，不当最终pass。五专项通过，data511/0/0、Linux/Web实际exit0；50生产源/素材/夹具hash稳定。四Linux私有v57场外场景、八member切换、122native framebuffer通过，normal/weak选择→cry74callback、egg71且静音；active退出stop startedTrue、其余False只clear，returnslot0/3/3/4/sub0/newage15。driver实际exit0/217.21s，各app主动SIGTERM实际-15/reaped，私有party/bag保存、源SHA9561…aa120未变，binary107287b4…一致；Root/agent九联系图全目视，非ROM/ARM/OSGPU或扬声器证明。第一次全量监督工具143且未取得app终态，确认进程已消失后重验；再跑2753/1仅旧golden缺四debug字段，46root记录只加Info/null/null/null，去新键旧JSON严格相同，独立golden回归过。最终app2754 passed/0 failed/11 ignored（测试267.83s，监督268.14s），data511/0/0（3.38s），Linux/Web实际exit0；50生产路径及test-only golden独立初末/当前hash、运行binary均一致。验收assets/recreation-field-summary-flow/acceptance.json已收尾。证据assets/recreation-field-summary-flow/，详见firered/docs/regression-field-summary-flow.md。蛋动作popup仍多SURF/ITEM，原getter正常蛋（rawタマゴ/JPN也应EGG）与Bad EGG effective/name/LongTime、MovesInfo完整翻页上传、画像/ARM-DMA及完整剧情活动平台仍待做，完整复刻继续活动。未提交/合并/部署。


## 蛋 getter、队伍显示和 SUMMARY 的原作分支（2026-10-14）

本小块完成：原只读昵称getter正常蛋（保留rawタマゴ/Japanese）显示EGG、坏蛋Bad EGG；SUMMARY effective egg使用通用蛋画像/Info/单页，坏蛋固定LongTime+DayCare。raw egg队伍Main/WideNoHP只名字、不画LV/性别/HP；SPECIES_OR_EGG图标两帧及原palette0透明，held/ball/status仍原通用路径。通用HP0→FNT6优先、major状态隐藏LV、None/Sleep0/Confusion保留LV，并修status连续帧误按8列取图。raw egg动作固定SUMMARY/SWITCH/CANCEL，singleton蛋可SWITCH；普通singleton无SWITCH、按move槽顺序及重复fieldmoves/ITEM/MAIL。<=3行菜单clamp、>3循环、A>B>严格单方向；完整原Cancel1复查后B由task+callback两次SE_SELECT，A取消一次。非Info成员仅跳rawEgg，保留bad-only诊断的raw/effective区别，未认证异常Skills旧buffer画面。

完整原getter/view/memo/actions/seek host C五CSV1384行、menu/fullCancel1024行与party左右列34行/原indexedPNG独立参考，最终host编译/执行0；产品直接对照getter48/view144/actions224/seek48/input512样本。新增11app+2data回归，姓名评分师旧TOGEPI display预期改原EGG并验证raw昵称/物种拒绝后不变，仅测试改动。最终app2765 passed/0 failed/11 ignored（214.65s）、data513/0/0（3.41s），11专项及姓名评分师1专项、Linux/Web实际exit0；65所选源码/素材/夹具初末/当前hash一致。

最终Linux同一binary12e224c9…七私有存档原生场景通过：真实gentleman赠TOGEPI及实际产蛋/培育屋领取CHARMANDER保持rawタマゴ/lang1/原OT与来源，父母槽直接fixture但未手供egg；JP正常蛋/bad-only/coherentBad/INFO普通→蛋→坏蛋→普通切换和隐藏属性两pose整帧相等。全部原始party/bag保存不变、源v57 SHA9561…aa120不变；driver实际0/152.32s，各app主动SIGTERM实际-15/reaped。154 native framebuffer／15联系图全目视，最终与前已审快照全部逐字节同图、双方核对继承审查，非ROM/ARM/OSGPU/扬声器证明。

首测试glyph decoder溢出actual101、首次native采样8列错误actual1、补完整Cancel音时主动停full实际-15、旧姓名评分师全量2764/1均已保留历史并重新验收，未冒充通过。证据assets/recreation-egg-getter-view/acceptance.json，详见firered/docs/regression-egg-getter-view.md。当前小块已收尾；raw GBA checksum/import、PKRS数据、异常bad-only非Info/空物种画像、JOY_REPT/原sprite时序、MovesInfo完整上传及更广剧情活动平台仍待推进，完整复刻继续活动。未提交/合并/部署。


## SUMMARY 招式详情、换位与学习／遗忘任务（2026-10-14）

当前小块完成：普通INFO/SKILLS/MOVES按完整原generic任务15callback（含按键帧）翻页，第14帧释放输入，同向排队/方向优先级对原C；FromInfo/BackOut分别按完整case提交，B返回保留当前行、CANCEL重置0。非零move槽扫描、UP/DOWN/A/B优先级与原SE次数；四cursor callbacks共同驱动红框闪烁、蓝框保留换位源行，计数拿起/放下不重置；原move/PP/packed PP Up原子换位，拒绝无效半交换。列表/描述buffer与GFX/VBlank分离，不在按键帧提前显示新招式。

SELECT/FORGET移植完整0–7任务：incoming第五行与Cancel、七种FRLG HM保护/Deleter允许HM、下一callback警告、结果先latch再fade/Destroy/次主callback交还调用者。进化保持external owner自身entry/cry/exit/return，无双fade/早mutation；非首位学习target修正，活跃single/double learn带battle flag/PICK，场外PICK SWITCH，必换双打共用普通详情但禁止swap。恢复原BG3与红/蓝cursor素材、双type chips、power/accuracy `---`、招式名灰色/仅PP着色；页头取原palette，原工具完整Read/Write执行确认整数x*255/31。新的缓存用Box，完整测试揭示的title启动栈溢出已同一默认栈复现101→修后0，不靠增加线程栈。

完整原C控制/调度、额外selection状态与queue、窗口/素材/调色板独立参考实际编译执行0，新增对照包括40960 input、6144合法swap、640cursor phase、952 flow中entry/back spans、128 generic与1200 queue；受控leaf/coverage界限逐项在审计记录，不当ARM/真实VRAM认证。最终专项61 passed/0，app2784 passed/0 failed/11既有ignored（240.84s）、data514/0/0（3.21s）、Linux/Web实际exit0，111所选源/素材/夹具初末当前hash一致。Linux新binary5e133686…七私有v57场景实际通过：field swap/PP/PPUp/重入位置、必换double只读/返回/换人并赢训练家、TM38取消/替换、实际Fuchsia Deleter取消/HM确认删除、实际RareCandy METAPOD9→BUTTERFREE10含取消/Stop NO重入/CONFUSION提交。Battle UI随实际frame按原VBlank一次Random推进，验证无额外UI draw而非错误冻结stream；party/turn/active indices保持。

最终driver实际0/424.994s，7app验收清理主动SIGTERM实际-15/reaped；源save SHA9561…aa120未改，私有fixture显式补旧serde默认met_game4/is_bad_eggfalse/met_locationnull。697 native framebuffer/47联系图全部实际目视；field187与已审历史逐ordinal/label/SHA同图继承，double81/selection327/evo102完整复核，Root另看9原图。截图不冒充原ROM/桌面GPU或扬声器证明。旧等待假设、测试类型错误、header近似色、title栈abort、legacy-save键遗漏及RNG冻结假设均保留真实失败/中断收据并重验；两视觉疑问由原图/完整C排除且保留审查文字纠正。

验收assets/recreation-summary-move-details/acceptance.json，阶段diff与全部收据/审图同目录；详见firered/docs/regression-summary-move-details.md。本小块已收尾，完整复刻仍活动未完成。TM/Maniac前置问答/调用者fade及部分返回加载、SUMMARY状态/标记/Pokerus、BOX/remote/enemy入口、原硬件/声音波形与更广剧情活动平台待后续；不据本轮扩大为整个SUMMARY或游戏完成。未提交/合并/部署。


## 2026-10-14：SUMMARY 状态、标记与 Pokérus 小块完成

原始markings/pokerus u8默认0保存与回读；SUMMARY独立原素材/调色板，HP0→FNT、主状态→activePKRS，普通详情隐藏status/marks而直接SELECT/FORGET在45显示status；cured早退保留114,92。有效蛋仅隐藏status，marks/cured可见；generic缓存、member旧对象至state11、详情进出与OBJfade按源流程。单/双真实EV获hadPKRS×2、Macho再×2与原caps；FRLG感染/传播/过期空stub不加入RSE行为。hatch/evolve保留metadata，Shedinja marks归0/PKRS保留；既有storage信息图读真实marks，新mark编辑器另待补。

最终专项75/0、data521/0、app2798/0/11既有ignored，Linux/Web实际0。新binary94d59aae…9私有save场景driver0/562.65s，9app主动SIGTERM实际-15/reaped；源9561…aa120未改。780PNG/53contacts全部fresh目视，40稳定帧10920原RGBAopaque像素一致。原C33完整body/hash、34304status/9216visibility、真正零初态2289flow执行0；组合status不是当前Mon支持主张。

保留两次真实失败：旧host HANDLEINPUT2污染入口，旧2274flow冻结为diagnostic，新corrected-normal-init重跑；debug schema缺旧golden字段，核217追踪旧state相等，仅sight补685新值/历史fb不变，smoke字节相同。更新只属cfg(test)，final重建binary与native同SHA；旧guard夹具差异明列，最终production136/fulltest158初末当前稳定。验收assets/recreation-summary-indicators/acceptance.json，详见regression-summary-indicators.md。小块已收尾，完整复刻仍活动未完成；BOX/remote/enemy/link、PC新marks编辑器、原status u32/加密副作用、Enigma效果、portrait跳动/实际波形硬件及广剧情平台仍待后续。未提交/合并/部署。


## 2026-10-14：PC SHIFT 与 ChooseBox 小块完成

SHIFT按原正弦轨迹／整数除法与层级渲染，timer16先交换精灵、下一回调才提交完整Mon；Show／Hide最终光标提交修正手持优先级。ChooseBox七精灵独立时钟、B>A>LEFT>RIGHT、满箱确认／取消／成功清理、同会话成功箱号记忆接通；完整新进入PC归零，SUMMARY／命名重开gate保留。DEPOSIT操作owner先提交、左栏缓存到队伍压紧完成再刷新，展示快照不参与保存。JUMP／左右切箱接原滚动控制时钟，完整滑动绘制及持久BG2偏移另待做。

最终专项46／0、整层1／0（240回调RGBA）、data527／0、app2840／0／11既有ignored，Linux／Web check及实际Web bundle构建exit0；测试844／构建765所选guard初末当前一致。六个Linux私有v57场景严格保存与完整进程重启，通过结果由首轮前4＋重试2组成：原父驱动1及第五驱动假设失败保留，重试父驱动0／60.50s，未伪称一次全6驱动0。12个成功case app主动SIGTERM实际-15／reaped，源9561…aa120及上轮MARK证据未改。1202PNG／53contacts全部目视，17关键原图另查；57SHIFT捕获42257个原actor RGBA像素一致。

浏览器真实键盘DEPOSIT→STORE→BOX1→BOX2→取消，最终Node0／59.447s、11视觉门、15图全审、0页面／控制台错误，最终60 FPS；私有localStorage保存不变。两轮Web开场／动画ROI驱动错误与两轮独立render参考错误、早期选箱记忆范围错误均保留。仅关闭自建8082服务，未部署。

验收assets/recreation-storage-motion/acceptance.json，详见regression-storage-motion.md。本小块完成，完整复刻仍活动未完成；箱体壁纸／图标／标题／箭头滑动、持久BG2、WALLPAPER、群组MOVE／MOVE ITEMS、RELEASE和完整PC SUMMARY／命名加载待后续。受控C／实际软件framebuffer／SFX派发不扩大为ROM ARM／硬件／声音波形认证。未提交／合并／切换分支。


## 2026-10-14：PC 滚箱与 WALLPAPER 小块完成

逐列图标／标题／箭头及壁纸按完整原回调滚动，真实 incoming 计数完成后才提交箱号；持久 u16 BG2 与双地图／图块／调色板区接通，主路径读取实际保存壁纸。WALLPAPER 四组16选择、原 COPY_1 窗口／组合键／取消、先提交壁纸字节再任务独占 fade→load→fade 实现；PC CB2 不重复推进 PaletteFade。修正 fresh 手形首次动画早一帧与旧 BG3 近似颜色。

最终专项54／0、data527／0、app2848／0／11既有ignored，Linux／wasm32／本地Web bundle实际0；2995所选输入初末当前一致。完整原C滚动81函数620场景／37395callback，owner217转换／12540行，整层2175callback／83520000像素和原调色板2506752 RGB转换通过。独立整层范围为BG3／BG2／BG1遮挡和所有滚动OBJ，Display／window／wave／CloseFlash后绘制不扩大认证。

Linux四私有v57场景父驱动0／473.510s，2574PNG／109contacts全目视，完整party／bag／14物理箱保存及全进程重启严格相等，八app主动SIGTERM实际-15／reaped，源9561…aa120及旧阶段证据不变。网页第五父监督0／200.390s，177图／122视觉门／239keys，错误0、FPS31–60／最终60；真实SAVE／重载后BOX8显示保存SIMPLE，payload仅当前箱wallpaper15变化。八网页contacts全目视；静态门仅排除原index0对应动态BG3，非容差比较。

上述存档核对仅覆盖party／bag／14物理箱Mon、箱名和壁纸payload；当前选中箱号的保存恢复未认证。网页重载先进入BOX1，再实际JUMP至BOX8核对SIMPLE，不扩大为完整原作Storage存档一致。

原参考／依赖／数量假设／首次像素失败、被主动中断的初专项及旧近似颜色断言，和四次Web驱动传输／缓存／动态ROI／参考选择错误，均保留真实失败历史。首次中断子进程-15／Cargo101不当通过；最终当前专项／全量重验包含整层。受控DMA与RGB／软件framebuffer／SFX请求不冒充ARM／真实GPU／声音波形。详见regression-storage-scroll.md及assets/recreation-storage-scroll/acceptance.json。本小块已收尾，完整复刻仍未完成；群组MOVE／MOVE ITEMS／RELEASE／完整PC SUMMARY与命名重载及广剧情平台继续待做。既有场外重启logical up但人物sprite down再次实图确认，单列后续。未提交／合并／切换分支／发布；仅关闭自建8082。


## 2026-10-15：PC 群组 MOVE 主路径实现与两平台验收

接通SELECT黄手、持续A矩形框选、扩展/缩小、松A抓起、原点回退到原单只MOVE、边界与B失败、稀疏空格保留、反向重叠和整箱左右滚动/0–13环绕。行优先完整Mon持有者与CPU/复制BG0窗口独立，数据仅在原GRAB/PLACE state0转移；A放置输入先记录QL27两箱字节。原PLACE短路下沉/BG0/升起、延后创建目标图标与优先级实现。原作整帧对照抓到快速模式阴影被错误换色，已按Toggle只换cursor、shadow固定PALTAG_MISC_2修正，未改参考。

冻结155完整原C函数，11生命周期1206callback、138240输入行、900有向矩形。组件92160模式1/2输入/所有11生命周期/46310400BG0像素；实际Core九条八键873callback及BG0/作用域组合层各33523200像素，420格/全部活动持有者/full Mon/party/bag/14箱元数据严格比对。源case7完整u16 LR及case10受控DMA3均保留组件验证，不能替代当前平台肩键或真实DMA仲裁。组合层不扩大为Display/window/wave/CloseFlash后绘制、所有种类变体、硬件或声音波形认证。

当前实际终态raw-input2/0、PC62/0、data527/0、app2858/0/11既有ignored；Linux/wasm32/本地debug Web bundle0。3423所选输入初末及验收时一致。独立群组8/0之后只修调试cfg(test) RNG断言，当前完整app重新包含全部8群组测试；旧独立receipt不冒充当前全字节一致。新input_frame继承真实按键、支持持续/空集合松开、实际仅一次update，旧pending队列与非法输入原样拒绝。

Linux四条真实PC私有路线父驱动0/251.605s，1160callback/844PNG/37contacts全目视及15原尺寸样本；完整party/bag/14物理箱Mon/箱名/壁纸在真实退出PC后诊断序列化、全进程重启严格相等。八自建app均主动SIGTERM -15/reaped。此原生流程未执行START SAVE，该UI由网页另证。

网页第三父监督0/365.597s，四隔离上下文真实持续键/群组/0→13→0→1/START SAVE/YES覆盖/整页重载/重新PC/实际滚到保存BOX2，全payload严格相等。178PNG/8contacts全目视及19原680×454样本，错误0、各场景最终60FPS。118匹配门为110精确参考RGB+8标题颜色就绪，未把就绪门说成逐帧原作证明；实际HTTP JS/WASM字节哈希绑定当前bundle。own Node0/server -15已回收，8080未动、未发布。

原C首次compile1/run2、首次Rust编译/整帧阴影/RNG断言失败、两次Web驱动空状态/动态详情ROI失败均保存真实历史。后者实际保存后slot0已空，旧ROI却读取初始精灵性别/等级/标记；只将fresh-PC门换成原源码确认静态边框448px，整个保存箱体和Mon检查不变。163874既有文件实际hash无缺失，仅5预期源码变化；新增6源码/测试，11接受源码副本已保存。原9561…aa120存档、旧mark/motion/scroll阶段、branch/HEAD不变；本条/专项说明为验证后文档更新。

验收assets/recreation-storage-group-move/acceptance.json，详见regression-storage-group-move.md。当前八键群组主路径已验证，完整原作输入仍未完成：实际平台u8无L/R、Core禁LR，选项未持久化且标签把原LR1/LA2反置，ReadKeys缺L=A映射/原repeat行为，全局HELP也待做。MOVE ITEMS/RELEASE/完整PC SUMMARY与命名重载、选中箱号保存、广剧情/活动与其余dotzuki平台继续。场外读档logical up而sprite down仍未修，已追加实际证据和29原函数责任链审计，不把它排除后称整游戏正确。完整复刻目标保持活动。未提交、合并、切换分支或部署。


## 2026-10-15：十键输入与 BUTTON MODE 小部分完成

共享输入改为u16，原八键位值保留，真实R=0x100/L=0x200、E/Q→R/L接通Linux/Web及debug/CLI。落实原ReadKeys物理NEW、映射held/new、原repeat与40/5延迟/16/20改写，L=A保留L并增加A，repeated不映射；已held A时新L仍产生NEW_A。Boot/Title/Game每个外层回调只读一次，交接不重复推进。OPTION纠正HELP0/LR1/L=A2，仅本地预览，A/B退出任务3→4→5守卫完成才提交，下一次ReadKeys生效；旧serde默认与原始保存字节保留。PC实际LR切箱、老虎机R最大下注接通。

最终App2885/0/11既有ignored、Data528/0、CLI1/0、renderer输入10/0，运行时交接7项包含在最终App；原C28完整单元/12完整文件、11冻结夹具、28311552输入转移校验通过。Linux与Web debug bundle实际构建退出0，测试/构建/运行绑定同一144源，全部源码副本及相对阶段起点的23既有文件改动补丁保留。

Linux实际父驱动0、749回调/10原始PNG全部目视，三自建app主动SIGTERM -15/reaped；私有序列化/完整进程重启LR与L=A、完整party/bag/14物理箱负载严格相等。原生证明debug回调/软件framebuffer，未实测物理窗口Q/E或GPU。

网页第四父监督实际0/149.175s，149输入批次/150键盘事件，20视觉门与12选项行门、27捕获加12行图共39原始PNG全部逐张目视。真实E/Q执行BOX1→BOX2→BOX1，两次START SAVE/YES/覆盖确认与整页重载[1,2]通过，L=A后Q开PC、held A时新增Q推进文本；两份真实保存完整负载不变。三个页面启动共六次JS/Wasm HTTP200、字节/SHA匹配当前bundle，页面/控制台错误0。debug捕获19–60FPS、最终22FPS，不声明稳定60FPS；自建Node0/8084服务器-15均回收，8080未动。

原作C受控服务、软件framebuffer及现有native/Web静态ROI不扩大为ARM/硬件/完整原ROM OPTION图形或声音波形认证。legacy释放回调/固定回调探针修正、cwd/依赖/磁盘/断言/审计假设失败均保留；三轮网页入场/就绪/START说明面板ROI错误及脚本历史保留，最终仅修验证时序/边界，未降低标签、PC/BOX、模式与保存负载断言。v57源9561…aa120、旧群组acceptance和所有accepted副本/C/golden/截图不变；3423旧输入中3403不变、20声明活源码变化，branch/HEAD保持。

验收assets/recreation-input-platform/acceptance.json，详见firered/docs/regression-input-platform.md。本次十键/ReadKeys/按钮模式小部分完成；最初更大阶段包括的完整全局HELP内容/上下文/runtime/绘制仍未完成，不以按钮标签和保存代替。其余dotzuki平台、其他PC系统/选中箱号保存、广剧情与活动继续待做，既有读档logical up但sprite down缺陷仍单列。完整复刻目标保持活动；未提交、合并、切换分支或部署。本条为追加记录，不重写上一轮八键验收范围。


## 2026-10-15：原作全局 HELP 小部分完成

实现完整 HELP 内容、控制器、原字体/图块/调色板和软件绘制，接入当前非联机 Boot/Title/Game、菜单/保存/起名及实际 PC Summary 与箱名流程。378 条文本、177 对问答与素材绑定用户 BPRE0 ROM；冻结 124 原 C 单元、28 输出，七张原作/Rust 画面 268800 像素完全相同。当前专项 41/0；App 2943/0/11 既有 ignored、CLI1/0、Data528/0；Linux/Web 构建和实际验证退出0。默认测试线程栈下最后旧标题交接测试 SIGABRT、wrapper143 如实保留；16MiB测试线程栈单项及完整串行重验通过，未改游戏源码。

Linux 最终两条私有路径 783callback/29原始PNG逐张复查；帮助暂停场景任务但读取输入/RNG/运行中时钟/音乐继续，关闭恢复，PC Info/Skills/Moves 使用6/7/8，起名3备份恢复28。网页62输入/13原图/18画面门、实际START SAVE与整页重载通过，完整party/bag/14物理箱负载不变；4次JS/WASM加载均绑定当前构建，错误0，debug 33–60FPS/最终33。私有夹具经真实warp重建Center layout8。旧001布局错误及browser001 DevTools响应缓存校验失败均保留，最终002通过。自建进程已回收，8080未动。

144先前输入中135未变、9声明HELP修改，15新增生产输入，最终298所选输入与副本一致；旧567证据、C28夹具、canonical9561…aa120、branch/HEAD不变。详见regression-help-system.md、assets/recreation-help-system/acceptance.json。完整HELP目录不代表尚缺的TrainerCard背面、非空邮箱、TeachyTV、eReader/MysteryGift、QuestLog播放等父流程已完成；联机暂缓。软件framebuffer不冒充硬件GPU/ARM周期或声音波形；冷启动预读非周期一致。其他dotzuki平台及完整剧情/活动继续待做，既有读档逻辑朝向/精灵朝向差异仍单列。完整复刻目标保持活动。未提交、合并、切换分支或部署；本条只追加记录。


## 2026-10-15：原作 PC RELEASE 放生小部分完成

接通原作入口顺序、默认NO、新按键优先级和完整0–13任务、队伍/箱子/手持三种物理所有者。当前四招式SURF/DIVE替代扫描按队伍六格与每次五箱格执行，排除自身；HP0/PP0替代者仍计入，raw egg与display BadEgg分开。仅允许state3删除全Mon，不允许则完整返回；队伍压紧、刷新/mosaic及选中32px图标有符号8.8缩小/隐藏/返回按原回调，左64px肖像不缩放。携带邮件入口旧ITEM_TYPE_MAIL比较修为真实导入MAIL，375道具中12原作邮件逐项核对。返回不恢复PP，后续真正PLACE恢复；不新增放生QL事件、不清图鉴。

冻结112未改完整原C函数、13CSV共1552123行；包括427放生所有者/426替代物理位置、218624入口、258048任务输入、1708生命周期及连续扫描等受控域。122矩阵×2纹理×7中心共1708场景1748992像素、10边框×YES/NO共20窗口及25ROM素材绑定通过。受控外围服务/原始安全内存不冒充ARM/GPU或JSON与原80/100字节布局一致；源未定义NULL组合、原OBJ分配耗尽及声音波形不扩大认证。

当前专项25项及完整App2968项均有实际通过记录，11既有ignored、CLI1、Doc0；明确分批继承两个第004批已通过且17调用单元逐字未变的耗时域，第006批23通过、第009批其余2966通过。第004批24pass/1fail与各修正/中断真实收据保留，coverage-final按当前清单名称和次数核对，未伪称整批一次通过。测试栈16MiB；Data528与renderer输入10为前轮未变源码继承，未说本轮重跑。Linux/Web实际构建退出0。

Linux11私有v57路线父驱动0，3329callback/135原PNG全部目视，113放生图通过；22旧辅助ready图捕获过早明确作废保留。另三路线513callback/6真正ready原图实际补跑审查通过，网页仅替换两种ready参考。完整party/bag/14箱Mon/图鉴/QL保存与全进程重启严格核对；手持返回PP15与后来PLACE18分证。22主流程及3补充app主动SIGTERM实际-15/reaped。原生为debug回调/软件framebuffer，不当物理Linux键盘/GPU证明。

网页三个隔离上下文388输入批次/86画面门/38原PNG全目视，取消/允许删除/唯一SURF返回共六次真实START SAVE、三次整页重载及重入PC/再保存，完整受保护负载通过。12次JS/WASM HTTP200实际字节绑定当前bundle，错误0；HELP暂停缩小任务的两图完全一致。四张默认NO原图与两次YES2480不透明像素门通过，YES无单独PNG限制明列。捕获15–60FPS，三场景最终26/23/32，不称稳定60；Node0/自建8086服务-15已回收，8080未动。

四个既有源码变化game/lib/storage_core/storage_action_menu，新增两生产模块及一App流程测试；storage_core整文件rustfmt明确披露。333接受输入/副本和298起点副本冻结，旧HELP2070证据及其acceptance/integrity、canonical9561…aa120、用户savea670…da9b、ROM3d0…a8ac、branch/HEAD保持。PP/alpha/NULL观察、测试性能、空箱schema、早ready/覆盖脚本等失败与修正历史全部保留。详见regression-storage-release.md及assets/recreation-storage-release/acceptance.json。

本小块完成，完整复刻目标保持活动未完成；MOVE ITEMS、完整PC SUMMARY/命名重载、选中箱号保存、父流程TrainerCard背面/非空邮箱/TeachyTV/eReader/MysteryGift/QL播放、广剧情活动及其余dotzuki平台继续，联机暂缓。场外读档逻辑朝向与精灵朝向差异仍未修。未提交、合并、切换分支或发布远端；本条仅追加记录。


## 2026-10-15：原作 PC MOVE ITEMS 小部分完成

接通 TAKE／GIVE／SWITCH／BAG／INFO、快速模式、原八任务38状态、活动手持所有权、邮件／蛋／满背包限制、独立素材与仿射、RGB5 淡入后混合、25回调说明滑动、面板／滚箱等待、默认NO、Bag／TM CASE／BERRY POUCH PCBOX、重新加载及 HELP 恢复。physical_holes 旧存档兼容、正常186格954观察与JSON往返通过；共享默认NO、Summary起名背景停钟、背包格位与容器副作用明确披露。

网页006原始 console panic 确认 Main→TM 回调交接帧误用旧KEYITEMS列表，修正初始化期间绘制，并增加逐回调绘制回归覆盖TM／Berry／父背包。当前构建、完整App（含六个旧RELEASE）与Linux／网页路线重新执行，失败证据不改。专项47、App3015测试出现／11既有ignored、Data533、CLI1全部实际通过，清单按重复名称出现次数核对，无旧批次替代当前通过。

Linux2私有路线2133callback／18原图全审，2START SAVE／2整进程重启保护字段相等；补充KEYITEMS290callback／2原图通过。网页234输入／102画面门／14原图全审、2SAVE／1整页重载并再保存、4次JS/WASM绑定bundle，错误0／最终32 FPS。Node实际0，原外层因正常304误判实际1保留，第053独立验收实际0，限定同源同URL初次200及相同合格实体后接受304，无新响应体摘要声明。进程均回收，8080未动。首次CWD错误写根目录save.json，生成文件留存，前置字节未知；成功路线隔离。包内save／canonical／ROM／branchHEAD及旧RELEASE2663证据保持。

6既有源码修改＋6新生产模块，1827选定输入／副本冻结，原C12域34夹具303函数及受控边界记录。验收 assets/recreation-storage-items/acceptance.json，详见 regression-storage-items.md。本小块完成，完整复刻仍活动；完整PC Summary、旧模式箱名与箱号保存、广剧情活动和其他平台继续，联机暂缓。未提交、合并、切换分支或部署。


## 2026-10-15：PC Summary／命名／箱号持久化小部分完成

接通原作Summary／BOX命名的fade、独立回调、释放与重建；保留物理稀疏格位、手持、quick及面板。修正不镜像物种、捕获球／Transform永久身份、头像与蛋动画、异色背景、备忘文本、物种名称、OT低16位和Nidoran符号；BOX改原PC闪帧图标，确认后停止按钮闪烁。新增当前箱号持久化，捕获／礼物目标与浏览箱分开，确认CRT结束才提交退出目标。恢复男女foot／bike／surf与即时方向动画，修复坐标恢复覆盖movementDirection。

最终相关129测试及Linux／Web构建实际0；广泛3039／main1通过为最后图标小修前批次，最后由相关与实际双端补验，不称全当前一次跑。11既有ignored、两旧RELEASE巨穷举本轮未重跑，数据537及141选定输入未变核验。默认测试栈中止及后16MiB测试环境明列，编译、观察器与期待PP错误历史保留。

Linux 3337回调／26原图全审／2真实SAVE／1整进程重载，BOX2无需JUMP；命名4段232回调对原C。重装箱的两处PP恢复按原公式派生。场外6私有进程／48回调／18图核验男女三状态。网页192输入／32精确门／18原图全审，2SAVE／1整页重载、完整受保护负载一致，错误0／18 FPS；全部私有进程回收。

1862选定输入及副本冻结，旧items10958证据、规范检查点／包内save／ROM／分支HEAD保持；根save既有前阶段CWD例外不回溯抹去。详见regression-storage-roundtrip.md及assets/recreation-storage-roundtrip/acceptance.json。本小部分完成，完整复刻仍活动未完成；广剧情活动、其余父界面和dotzuki平台继续，联机暂缓。无提交、合并、切分支或远端发布。


## 2026-10-15：名人堂、结束页与通关后 Continue 小部分完成

接通原作名人堂治疗／首次时间／非蛋冠军缎带、原生20／120字节身份投影和50队记录银行，入堂总次数独立；兼容旧简略记录，缺失完整历史用空项。PrepareSave与实际强制写入分属回调；每次尝试增加入堂统计，不增加普通保存统计，真实失败显示原提示并最多重试三次，B无效、A后仪式继续。场外回调暂停，游戏时间仍运行。仪式使用原背景、窗口、彩纸、男女主／蛋画像、RGB555及火红Deoxys第二帧。

修复实际截图发现的旧结束页叠字／裁切，改用原4bpp图块、32×32 tilemap和调色板整屏重建。此英文BPRE rev0 ROM版权页确为全黑224帧，THE END240帧，随后新A或600归零后的下一回调超时；TERMINATE下一回调全重置，不等白淡化。2735行原C受控palette叶子差分与原ROM素材核对分证，未冒称ARM/GPU等价。片尾之前42页职员／地图／蒙太奇仍是既有近似实现，未作为完整片尾交付。

全重置走开机／标题，独立continue warp保留Pallet6,8与一次性RAM状态，不覆盖lastHeal或复用名人堂旧对象现场。首通回镇合法触发博士走路／问候／离场，40或80回调不能当作菜单ready；实际探针222回调见对话、461回调放控，场景3后才START。网页002未等事件结束导致普通保存观察失败，保留原证据；最终003以真实START／SAVE行像素门完成自然剧情和保存，无改锁或跳剧情。

最终相关App145／Data544通过、Linux011与Web012实际构建0；1924选定输入及副本冻结，Data142输入同源，非完整应用全集或完整依赖闭包声明。Linux五类9私有应用／34原图、四次真实存档新进程读档，正常Title CLI14800帧完成全reset回标题；保存失败后继续、女性异色+蛋和Deoxys都实际验收。网页成功488键盘事件／7门／12原图、强制写入1／普通SAVE1／同docreset1／整页重载1，再Continue打开START；独立错误上下文158事件／4门／3图、4次实际存储异常且旧slot字节同。两上下文加载资源绑定最终bundle，错误0，成功最终31FPS，所有私有进程／8087回收，8080未动。

旧候选破图、中断、编译／期待／观察器错误全部保留，005／006／007不冒称修复后最终版本。既有1623证据、ROM／规范检查点／包内save／根slot既有摘要、分支HEAD保持；根slot前阶段CWD例外不回溯抹去。详见regression-hof-ending.md及assets/recreation-story-coverage/acceptance.json。本小部分完成，完整复刻仍活动未完成；PC名人堂查看器、片尾主体、广剧情活动、其余父界面及dotzuki平台继续，版本差异和联机暂缓。无提交、合并、切分支或远端发布，本条仅追加。


## 2026-10-15：原作片尾字幕主体小部分完成

将上一条明确保留的42页／150帧／A跳页近似替换为原作66条credits命令：13段原地图全景、Charizard／Venusaur／Blastoise／Pikachu四段特写，完整职员文字和各自停留时间；保留空白条目、换行与CLEAR_TO。Red／Leaf按性别、劲敌和三种地面独立任务／动画；三段宝可梦窗口、8bpp白圈仿射、精灵球背景、WIN0、BG0／OBJ层次、32银行RGB555渐变与BLDY顺序均按原源。A／B不能跳过主体，最终WAITBUTTON与既有两页结束画面／全重置交接保持原作。

片尾独占CB2，旧field对象、剧情和Quest Log不再在背后推进；自己的全景相机／图块动画按原奇偶半速回调。四次鸣叫窄接PlayCry_NormalNoDucking，Normal参数／125音量且不改变BGM或既有duck任务，双端共用Mixer。实际原ROM逐指令79次DMA返回确认九普通换图首call都ready，四同步换图的busy都在同一CB内等待，未将跨视频帧误写成额外逻辑停留。

专项15和扩展相关205测试全部实际通过，前者包含于后者；0failed／0ignored，App其余2889未选择，不称完整全集。真C六条男女×idle／A／B完整83,598回调逐行对照；原ROM13全景499,200完整RGB555／palette-bank像素及926动画tile／59,264像素核验；纯渲染178组独立原素材投影通过。2358选定输入及副本冻结，Linux005／Web006实际构建0、产物hash绑定，同源同保护文件。

Linux5场景／9私有进程／86,920真实回调／144原图，覆盖旧记录、女性／闪光／蛋、真实固定槽写入失败和Deoxys，全部贯穿13地图／四特写／四鸣叫／THE END与reset，成功强制存档由四个新进程实际读取。正常Root CLI另20500帧实际Title→Continue→HOF保存→完整字幕自然超时→Boot／Title，进程0，最终标题字标和原图独立核验。网页398实际键盘事件／23原图／四特写全屏像素门，主体自然播放约407秒；同docreset、Continue、自然完成Pallet博士剧情Scene3、普通SAVE+1、整页重载、再次Continue／START均通过；强制写入1／普通写入1，4个HTTP实体200且匹配当前bundle，加载／脚本错误0，调试截图11–60FPS／最终菜单24FPS；浏览器比对限定每逻辑像素采样，底边少量展示子像素差异另记视觉审计，不称整张CSS展示逐子像素一致。私人浏览器／服务器和原生进程均回收，未动默认8080。

本段原生采用production GameLoop／FrameBuffer无窗口驱动，Web用Chromium真实键盘／Canvas；不冒称实体扬声器听测、其他平台、release性能或新游戏完整通关验收。最初观察器参数、新测试import及启动前参考hash错误已保留，修正后仅最终实际通过批次作为验收。ROM／canonical／包内save／根slot既有摘要、上段521封存证据和旧文档保持；根slot前阶段CWD例外继续记录，不猜测恢复。详见regression-credits-roll.md和assets/recreation-credits-roll/acceptance.json。本小部分完成，完整复刻仍活动未完成；PC名人堂查看器、广剧情活动、其余界面与dotzuki平台继续，版本差异／联机暂缓。无提交、合并、切分支或远端发布，本条仅追加。


## 2026-10-15：名人堂电脑查看器小部分完成

接通通关后的 PC HALL OF FAME 入口、原回调／CRT 开关屏、完整 BG／OBJ RGB555 淡出、最新队伍与六成员选择、A 上一届／最旧届退出、B 返回及损坏页仅 A 退出。记录身份、原字体／窗口、蛋、异色和 FireRed Deoxys 按原素材；查看器独占回调，返回按 dispatch 与 Local0..4 重建场地／电脑菜单，淡入完成前锁输入，下一次菜单答复再恢复 HELP。无图鉴但已通关时仍显示原五行，菜单宽度仍按是否有图鉴决定。

每次进入实际重读固定槽，不用当前队伍或未保存 RAM 历史冒充旧身份。普通 SAVE 保留磁盘名人堂两原始字段及缺失／坏类型值，覆盖另一冒险才擦除；入堂强制保存继续写新记录。名人堂字段类型坏不再连带阻止其他有效内容 Continue，查看器仍严格报错。旧简略历史只展示最新连续完整身份后缀、最多五十届，不猜造缺失 PID／OT／原名。整体 JSON 语法坏仍不能分离恢复，外部 rich／legacy 不一致档的后续入堂写入另属兼容范围。

最终专项18为相关App223的子集，加完整Data549，共772个不同测试实际通过，0failed／0ignored；App另2889未选择，不称完整应用全集。原C91安全场景／8657回调轨迹、32保存区边界、2048记录位字段、37源画面、411项原National Dex映射核对。真实发现通用Pokedex::national_no(DEOXYS)为385，本查看器改用原作全表得到386；其他通用调用点仍待评估，不宣称全局已修。最终2512选定输入及immutable副本一致，Linux006／Web007构建实际0，未将选定集合称作编译依赖闭包。

Linux七私有场景1591真实回调／58原PNG（18独立原图全审、40逐SHA相同）／21完整RGBA门通过，覆盖五十届、陈旧RAM重读不同磁盘银行、旧简略后缀、坏JSON／缺失槽／目录I/O错误与返回再开。另真实CLI --title 1200帧经Continue进入查看器、最终整屏源像素一致，未把debug入口称作标题流程；标题控制及START／SAVE行只读probe分列。运行中查看器写盘0，受控私有换槽单列。

网页两隔离场景168真实键盘事件／43原始Canvas图全审／53逻辑ROI门通过；各一次真实普通SAVE和整页重载后Continue／重开，坏类型记录亦冷启动成功并仍显示错误页。两个原始名人堂字段、入堂37不变，普通保存0→1；五只队伍全部旧值相同，只增加每只七项声明默认值。完整76字段并集48相等／28变化均逐项按源分类，保存字节重载后完全相同。8次JS／WASM HTTP200实体绑定最终bundle，错误0；截图25–60FPS、最终33／32，不称稳定60或release性能。所有自建进程与8087回收，8080未动。

专项001／002、native001过早操作淡入菜单、web001旧档默认字段观察错误及旧oracle透明色错误均保留原输出；最终003测试／native002／web002另有实际完成回执，原始待目视状态由独立最终审核绑定，不改原记录。ROM／canonical／包内save／根slot相位起点字节及branch／HEAD保持；根slot前阶段CWD例外继续保留，不猜测恢复。旧credits1075证据和旧story521证据逐项复核未变，旧文档保持，台账仅追加。

详见regression-hof-viewer.md和assets/recreation-hof-viewer/acceptance.json。本小部分完成，完整复刻仍活动未完成；广剧情活动、其余父界面、通用Deoxys编号调用点及其他dotzuki平台继续，版本差异／联机暂缓。没有新增完整主线通关、ARM／Flash／PPU周期、实体声音或release性能认证；无提交、合并、切分支或远端发布。


## Trainer Card（2026-10-15，当前小部分完成；完整复刻仍未完成）

本轮完成单机 FireRed START → PLAYER 训练家卡片的正反面、原字体和男女立绘、0–4 星、真实徽章标志、存储照片图标与贴纸、实时 TIME、统计、原作翻转及淡入淡出、HELP 暂停/恢复、场地与 START 菜单返回。卡片使用原作 native species → National Dex 映射；新增两个兼容旧档的小游戏纪录字段。照片抓取和贴纸特殊函数已接入，Four Island 贴纸脚本入口可运行。

实际原 ROM 抽查修正了 HBlank 下一行采样和上次 VBlank 传输数组的使用。Linux 首轮另检出卡片借通用 has_flag 从馆主战胜记录推断徽章的问题；改为读取徽章标志及同标志的旧档命名镜像。原有独立种子及像素门保持不变。验证脚本曾误认为重复 HELP 重置层级，以及把 PC 帮助 27 当成 START 帮助；原作 DoDrawStartMenu 不设置该上下文，宝可梦中心返回菜单沿用地图帮助 16，未为错误断言修改产品。

最终冻结源 005 共 2756 个选定输入；009 专项 24 passed，010 完整 Data 551 passed，011 相关 App 259 passed，专项为 App 子集，共 810 个不同测试；不是完整 App 或整款游戏测试。012 Linux、013 Web debug 构建均实际 exit 0。原 C 控制器对照为 60 场景 / 15564 回调，原 ROM 的 8 组画面独立检查扫描线几何相位，不据此宣告物理 PPU 颜色逐字节相同。

Linux native-004 六任务实际 exit 0：两组真实 Game 回调共 1701 次，另四组为实际 CLI Title 控制、Continue 菜单及男女 PLAYER 入口。八个应用进程已回收；362 张 PNG / 133 个不同 SHA 全部由原图或精确 SHA 组审核，328 个完整 38400 像素源画面门及两个排除实时 TIME 区域的 37854 像素门通过。未在原生导航中确认 SAVE，私有固定槽字节不变。

网页 web-001 两场景均实际通过：186 次真实键盘事件、64 张原图审核、130 个精确逻辑像素门、8 个 JS/WASM HTTP 200 实体匹配最终构建、页面错误 0。两组各一次普通 SAVE 和整页重载 / Continue / 重开卡片，各只有一次成功 setItem，保存统计各加 1。完整存档各比较 81 个并集字段，女性 21 项和男性 19 项差异按源码区分旧档默认值、零纪录省略、时钟及场地快照；队伍旧字段、背包、PC、名人堂与小游戏纪录保持。debug 截图 FPS 28–60，两场景最终均 32，不作为 release 性能结论。浏览器、Node、私有 8087 服务器均已回收，默认 8080 未动。

仍未完成 Photo Printer 父脚本的 FLDEFF_PHOTO_FLASH、小游戏完整玩法、通信及其他平台验收；通用 Pokedex::national_no(DEOXYS) 的旧编号缺口仍需独立处理。现有 JSON 也不独立表示原生 National Dex magic 字节。本轮没有据成绩种子声称自然取得全部成就或全剧情通关，没有发布正式网页。

证据入口：assets/recreation-trainer-card/acceptance.json、verify-final.py、final-integrity.json；实现及限制见 firered/docs/regression-trainer-card.md。早期失败与作者工具版本保留；四项受保护输入按本轮起点核验，根槽保留既有 CWD 写入例外，未猜测恢复。旧 HOF 936 项及 credits 1075 项封存证据保持。


## 2026-10-15：原作 Photo Printer 小部分完成

完成 Celadon Game Corner 原 BG 入口、初始 YES/NO、取消／余额不足、每次扣 50、NORMAL／BLACK／PINK／SEPIA 四种照片及 Trainer Card 卡背显示。接通原作 FLDEFF_PHOTO_FLASH，区分 BG／OBJ 的 CPU 混色与 VBlank 可见调色板；与 delay60 并行，60 次等待回调结束后下一回调才提交照片。保留 HELP 暂停、旧照片快照和短队伍空槽。钱框改为原作固定框／字体／金额对齐，四项列表按选定原框／光标／阴影绘制；修正出生回调漏输入、选择 A 和忽略 B 穿透说明框，以及选择任务与次回调字节码交接。

独立原 C 实际编译运行：1448 行闪光／调色板／等待、全部 RGB555 白混合表、12288 个 YES/NO 状态、32 个钱框、五张卡背、四个列表光标画面与 8192 个列表输入状态。另 49152 行非 Photo 延迟／palette 受控叶子不冒称完整 Rust 全域覆盖。原消息打印器仍沿用既有模型，不当 ARM／IRQ／LCD 逐周期认证。

最终源 008 冻结 2932 个选定输入及副本；015 相关 App 370 与 016 完整 Data 551 实际通过，共 921 个不同测试，专项 50 为 App 子集。017 Linux／018 Web debug 构建实际成功且产物哈希绑定同源。编译整数推断错误、旧 YES/NO helper／硬币柜台测试假设、两次新增输入回归失败和原生观察器布尔期待错误均保留真实历史；旧封存文件不改，旧候选不冒称最终版。不是完整 App 测试或 release 性能验收。

Linux native003 两条私有自然 BG 路线 8844 次实际 GameLoop 回调，另正常 CLI 标题／Continue 控制共 960 帧；155 原 PNG／102 独立画面全部审阅。107 钱框、11 列表（每个 4336 不透明像素）、9 完整卡背及 248 行原 C 闪光轨迹通过。两组各一次真实普通 SAVE、新进程冷启动读档；六个私有应用均回收。原生 debug 回调与软件 framebuffer 不冒充物理键盘／GPU。

网页 web001 两隔离上下文 334 真实按键事件、262 像素门、185 原 PNG／142 独立画面全审；四次闪光各 96 个 RAF 样本，RAF 不当原生回调。各一次真实普通 SAVE、整页重载／Continue、成功 setItem，八个 JS／WASM HTTP200 实体绑定最终 018 产物，错误 0／截图 18–60 FPS、两场景最终均 33 FPS。初期多图工具显示疑似黑底经原 PNG 解码撤回：四图世界／MONEY 区域逐字节相同且完整，证据保留而未改产品。Node 实际 0、私有 8087 服务 -15 均已等待回收，默认 8080 未动。

双端四份完整保存各比较 80 个并集字段：打印场景 58 相等／22 按源码分类变化，余额 49 场景 60 相等／20 分类变化。旧队伍字段、背包、PC、身份、名人堂、非 SAVE 统计保持；网页重载后存档全字节相同。场地动态 NPC 值仅按源结构约束，不泛称每回调一致。ROM、规范检查点、包内存档与根存档按本段起点字节保护；根槽既有前阶段 CWD 写入例外继续记录，不猜测恢复。先前 Trainer Card 2441、HOF 936、credits 1075 封存证据保持。

详见 firered/docs/regression-photo-printer.md 及 assets/recreation-photo-printer/acceptance.json、verify-final.py、final-integrity.json。本小部分完成，完整复刻目标仍活动未完成；小游戏、通用 National Dex 编号、广剧情活动与其余 dotzuki 平台继续待做，版本差异及联机暂缓。没有提交、合并、切换分支或发布正式网页；本条仅追加记录。


## 2026-10-15：原作老虎机及物种编号小部分完成

完成 Celadon Game Corner 单人老虎机的原素材界面、加载与淡入、单币／R三币下注、三个转盘停止、赔率表、七类奖励、缺币、YES／NO／B退出与未玩下注退款、HELP全局暂停恢复，以及保存回调／ReturnToFieldLocal／天气任务门控／场地脚本续跑。首次Init保留旧场地和问句，第二回调重置显示；HELP按键模式R优先开帮助不扣币，LR模式R才押三币。场地人物／图块任务在机器接管时暂停，外层RNG／计时／音频保留各自时钟。

共享原生SPECIES与National号码现分域，保留紧凑资源顺序，修正109个丰缘编号及脚本、赠送、叫声、培育屋、Selphy、图鉴号码／毕业条件、训练家卡／殿堂的直接调用。蛋和Bad Egg按原读取语义处理；Selphy只迁移其请求变量并有兼容旧档标记，不扫描改写其他变量或姓名存储。全国图鉴完整目录、解锁过滤和主题仍是独立待办。扩大回归检出旧问句挡住队伍菜单的真实交易死锁，现仅在已有黑屏菜单交接点释放；园长金牙旧测试等待原下一回调回答，不改原文／奖励条件。

原C最终controller-host010真实编译及双运行一致，11888回调的实际断言0差异；另有完整有限域payout／stop／bias表。额外CSV观测列不全是Rust逐列断言，palette pending按非零门控比较。原ROM通过私有副本真实入机，十张240×160完整RGBA逐像素0差异；所有原素材与所供ROM匹配。RGBA8局部BLDY以mGBA0.10.5软件输出为参考，正常palette仍原RGB555，不称物理LCD／ARM／PPU周期认证。原C宿主DMA／图形leaf和零初堆有明确边界；退出后已释放旧task不继续执行。

最终源004冻结3336个选定输入及副本，不是编译器全部传递闭包。013专项47、014相关App474和004完整Data557实际通过；专项为App子集，共1031个不同测试，非完整App／全游戏回归。015Linux、016Web debug实际成功，最终产物同源绑定；Web依赖声明补齐便携快照Serialize。旧编译错误、对照工具动画／窗口／DMA／受控输入leaf错误、旧测试失败及所有旧候选保留。

Linux native001五任务真实exit0，七应用进程全部回收；2012次Game回调和2800CLI帧，67PNG／28独立画面全审。九个源画面门含8个全38400像素和零币37936像素均通过。首局自然押3赢8到105币；持2币退出退款、HELP0不扣币、零币返回、两次普通SAVE与新进程冷读均通过。directGame调试回调与真正CLI Title／Continue分开记录，不冒充物理键盘／GPU。

网页最终web002三独立上下文真实通过：182键盘事件、70画面门／82完整矩形零差异、75原PNG全审核；五文档／十JS-WASM HTTP200实体摘要匹配016，错误0，debug截图23–60FPS、末26／31／30，不是release性能验收。main四局自然奖0／0／0／8→96币，与Native105独立核算；main及零币各一次普通SAVE、一次成功setItem及完整document重载，HELP0只读。Node0、私有8087服务器-15 intentional均实等回收，默认8080进程不动。Web001退出窗观察器误把透明外角下的动态转盘当固定背景；保留失败，用原index0遮罩和同次真实底图合成，原8448／3072完整像素区均0差异，未缩ROI或改产品。

四份完整SAVE并集字段已逐项分类，按独立原C表和实际9图标图重放奖额；队伍、背包、PC、殿堂及持久变量按合同保持，Web冷重载保存原字节相同。NPC元数据为源码结构约束，非每回调逐值ROM证明。四受保护文件按本段起点字节保持，根槽沿用已有历史例外，不猜测恢复。前Photo2301项完整封存文件集合及每项SHA／长度与原文档不变，旧台账只追加。

详见firered/docs/regression-slot-machine.md与assets/recreation-slot-machine/acceptance.json、verify-final.py、final-integrity.json。本小部分完成；完整复刻仍未完成，Teachy TV、Quest Log继续回放、邮件信箱、全国图鉴父界面、广剧情活动与其他dotzuki平台继续待做，版本差异／联机暂缓。未提交、合并、切换分支或发布正式网页。


## 2026-10-15：原生图鉴小部分完成

完成 START 独立图鉴回调、关都151／全国386目录、栖息地与四种排序、详情／足迹／原文／叫声、男女体型比较、分布地图与七岛／Altering Cave／游走状态过滤、HELP暂停恢复及重建START返回流程。全国图鉴现在独立保存0xB9字节，并同时要求变量0x6258和系统标志；只为缺字段且旧两条件完整的旧档恢复0xB9，显式0保留。计数去重并检查caught与seen一致。捕获首次登记在Gotcha后／DATA ADDED前；未解锁全国时非关都捕获只跑原一次性登记任务，不显示页，调色板提交接真实外层VBlank。原0行菜单越界采用明确安全处理。

独立原C与原ROM证据覆盖5266控制器回调、610304列表输入状态、原数据规则／区域表和404行捕获过场。38张原作整屏RGBA／1459200像素零差异，386个原名字与字符编码全表通过；实际截图检出的HO_OH／MR_MIME／FARFETCHD显示名问题已改为原版。静态图夹具从原RAM live ListMenu读取滚动游标，未修改产品来配合错误夹具。未将宿主DMA叶子、mGBA软件混色称为物理LCD／PPU周期证明。

最终源003冻结4390个选定输入及副本。013相关App533 passed／1既有ignored，002完整Data562 passed，共1095个不同测试；不是完整App或全游戏回归。014Linux／015Web实际构建0。最终测试夹具修正后产物与原生执行的011／012逐字节相同，有独立artifact identity证据；没有改写原运行记录冒充新执行。编译失败、旧fixture／问句输入前提、原C观察器错误、名字真bug、HELP多发B、canvas聚焦／矩形坐标／大WASM响应缓存等早期失败均保留。

Linux最终六场景6044输入回调、104PNG／51独立SHA，六次普通SAVE及新进程冷读通过，十二进程全部回收。原图全部审核；60同状态对照35直接整屏零差异，25用原有限调色板／箭头相位枚举整屏零差异，未缩ROI。网页男女最终两场景实际Node0：312键盘事件、51PNG、54逻辑像素门／85完整矩形零差异、八浏览器HTTP200实体匹配最终包、页面错误0；各一次成功localStorage写入、整页重载／TitleContinue／重开图鉴，保存字节相同。debug截图19–60FPS不作release性能结论。私有8087服务器已实际等待回收。

六Native及两Web完整SAVE并集字段独立审计，队伍原字段、背包、14空PC箱及箱设置、物品、flags／story／vars、Dex／PID保持；CHECKED_POKEDEX与SAVED_GAME各仅加1。serde默认值、自然时钟及地图对象快照差异逐项闭合，空箱不冒称非空箱Mon运行证明。四受保护文件按本段起点字节保持，根槽沿用已记历史例外；旧Photo2301／Slot2217封存文件与原文档保持，台账仅追加。

详见firered/docs/regression-pokedex-native.md及assets/recreation-pokedex-native/acceptance.json、verify-final.py、final-integrity.json。本小部分完成；完整复刻仍在进行，广剧情活动、Teachy TV、Quest Log继续回放、邮件信箱及其他dotzuki平台仍需推进，版本差异／联机暂缓。本轮没有提交、合并、切换分支或发布远端网页。


## 2026-10-15：Continue Quest Log 回放接入小部分完成

Continue 已接入原四槽历史回顾的独立控制器：无记录普通读档，有记录时按场景回放；A 跳当前一幕、B 结束剩余回顾，随后真实重读平台固定存档槽。临时场景的队伍／背包／PC／钱包及剧情状态不能替代用户保存的数据。38 类原事件文字、重复描述／冠军三段、九种角色状态、记录动作、窗口／分层调色、门楼梯、HELP／脚本／音乐及 VBlank 交接已接入。修正记录移动与落地双触发，以及回放计步提前抽样隐藏物、额外消耗 RNG 的接缝。

最终 source-final-003 冻结4492个选定输入，SHA35fe59c7dcd3d72ef9268b91f4b4fa1799b6221062d0700a093a26c71448bb0c。修正后稳定 App 专项92 passed、完整Data566 passed，共658项不同测试；最终Linux／Web构建实际0。原C对照包括392文字用例、892角色状态／63332行、18319控制器调用、27张完整窗口及全32768色调色检查；这些不等同整世界逐帧ARM／PPU证明。

Linux真实Title／Continue四路线（无记录、自然结束、B结束、A进入第二幕）通过；最终可执行文件另跑四次私有槽截图，三种独立整图原尺寸审核通过。Web最终三路线共120键盘事件、23画面门、37PNG；每条回放0写入，普通SAVE恰好1次，整页重载后保存字节一致且Continue仍0写入。12个浏览器JS／WASM HTTP200匹配最终包，页面／加载错误0。完整保存差异和原图审核另有独立记录；debug观察19–60FPS不作release性能结论。私有浏览器和8087服务均已回收。

广回归候选实际跑完3197 passed／21 failed／11 ignored，不能称全量通过；它运行尾部有两份源码窄修，source_stable=false，不代替最终稳定专项。已确认旧golden schema过期与三项旧测试输入时序问题，其余失败保留待查，未改写旧断言或基线来绿化。四受保护文件保持起点字节，旧Pokedex4796／Photo2301／Slot2217封存证据保持。按用户许可清除/tmp闲置可重建venv81637376字节，其他会话／ROM参考／证据保留。

详见firered/docs/regression-quest-log-playback.md及assets/recreation-quest-log-playback/acceptance.json、verify-final.py、final-integrity.json。本轮Continue回放接入完成，完整复刻仍未完成；普通场地隐藏物再生既有近似、广剧情活动、Teachy TV、邮件信箱、其余dotzuki平台与广回归失败仍在待办，版本差异／联机暂缓。未提交、合并、切分支或部署远端。


## 2026-10-16：原作 Teachy TV 小部分完成

完成教学电视六个原程序、POKé DUDE演示战斗、自动背包／队伍／TM、普通USE原背包返回及真实REGISTER→SELECT。独立临时演示数据不写入真实队伍／物品／奖励；注册字段支持普通SAVE和旧档默认。相机物理Sprite计数、地图连接、原输入表连续读取、Reshow／RNG／音乐及两行原字体滚动交接已接入。真实截图修正共享数量Q→×、全部58个TM/HM说明的实际gItems指针来源、两处下箭头透明色；教学状态改堆持有修复默认8MiB启动溢出。

最终source007冻结4737选定输入及副本，SHA8854ac1d434fb6dce26534b440bf10f1a4f57f5e379d00f94a797ff679343a03。稳定App030实际185、Data001完整566通过，共751不同测试；Linux031／Web032 release均实际构建0并保留溢出检查。原C控制器403820行、演示117场景48082行、相机640行，以及背景／背包／精灵／数量／TM说明／箭头专项独立通过。不是编译器全部依赖闭包、完整App或全游戏认证；历史3197／21／11且source_stable=false仍失败保留。

Linux最终native007实际0，默认8MiB、49288对生产update/draw，六自然课＋六种B取消＋普通注册／USE返回＋普通SAVE＋新进程SELECT；独立arrow001另3395对，在完整TV／TM对白自然空输入等待12..48帧。网页all008同context真实六课＋SAVE＋整页重载Continue／SELECT，实际0／804.97秒；六cancel004和register-save001亦各实际0，共8轮，浏览器／context关闭、错误空、4个HTTP200实体匹配最终bundle。

双端完整82-key SAVE并集逐值审计，BOX1物理29格Mon42字段完整保留；真实注册和SAVE+1、自然时钟、声明旧默认值、Continue模板刷新与菜单pause-backup差异逐项闭合，未把状态投影或空箱当完整存档证明。原始pending-visual状态保持，由最终独立审计绑定。截图资格错误已纠正：当前owner先于VBlank可见缓冲，旧完整页过强结论撤回，后续原图全窗零差异证明末标点完整。最终117帧包括46合格全文候选，仍明确91组文字无合格全文保留图；不称逐页／逐帧穷尽。普通宿主Bag注册标记／数量视觉仍是独立父界面待办，未用native演示Bag的SEL画面冒充宿主Bag。

详见firered/docs/regression-teachy-tv.md及assets/recreation-teachy-tv/acceptance.json、verify-final.py、final-integrity.json。自建8087已真实SIGTERM后wait143回收，8080未动。四受保护文件与旧Quest705／Pokedex4796／Photo2301／Slot2217证据及旧文档保持，台账仅追加；根槽既有历史例外不回溯抹除。完整复刻继续，邮件信箱／广剧情活动／普通父界面／广回归失败／其他dotzuki平台仍待推进，版本差异和联机暂缓。无提交、合并、切分支或远端发布。


## 2026-10-16：Mail 原生写信及 A–Z 核心接入（进行中）

Game实际给予邮件已连接六格原生分配、九词ID提交与存档Continue；1024个独立原C分配用例经真实Game入口逐完整16×34字节核对。取消写信恢复原先held item、退还信纸并只清原记录item；禁止直接替换已有MAIL，缺失bank但任一已保存Mon容器有明确引用时不新造bank绑定旧引用。旧字符串以可选native_word_hints保留已知身份，未解析文字／空位／溢出不丢失。原A–Z表／候选簇／键盘／模式与help图形／输入优先／翻页及mode22真实busy门闩已接入。

完整Data alpha001实际583通过；App native-give006实际wait0，54通过／0失败／3278筛出，10639选定输入前后稳定、四受保护文件不变。包含新增信箱模块两套各19877原任务行、9216原输入、Normal字体7232字形／窗口行、270957个原A–Z与group／word输入、80模式busy／80任务抑键／30光标几何及此前reader／Copy1／RenderText。005实际编译101（模块路径与RGB整数类型）无测试，失败保留；006真正before新增绑定48个Mailbox资产和动态读入的原A–Z oracle，仍不是全部compiler依赖闭包。单元线程16MiB，不代替Linux默认栈／桌面或Web实际操作验证。

PC控制器和渲染模块已注册／编译／专项通过，Game PC菜单入口仍待替换；队伍TAKE送PC／丢弃问答、完整swap yes/no、父菜单／writer其余命令与加载淡出淡入、loose Bag预览、Web/Linux整条流程仍待完成。TAKE七原C task另有UBSan实际双跑0／4608行相同的准备证据，独立draft不冒充宿主接入。详见firered/docs/regression-mailbox.md及assets/recreation-mailbox/progress-002.json。完整复刻仍在进行，广剧情活动／其他界面／完整App失败／其他dotzuki平台继续；联机和版本差异暂缓。此前Teachy封存证据保持，无提交、合并、切分支或远端发布。


## 2026-10-16：电脑信箱接入真实 Game 与原生消息回调（进行中）

PC顶部／十格信箱已连接真实银行、背包、native读信saved callback、队伍给予及道具存储返回。GIVE使用原Single布局输入，拒绝蛋，保留组合键／LR／CANCEL规则；真正数据当场变更，携带图标在消息helper结束后的owner回调才更新，文字期间选中图标继续动画。结果框使用所选用户frame，共用new_start_menu修正遗漏frame_type导致回写默认值。缺失原生银行的旧档打开空信箱仍保持未知，不凭空迁移寄信人。

App native-pc-host012实际wait0：94通过／0失败／3260筛出，10667选定输入前后稳定、四受保护文件不变，32.807秒；单元线程16MiB，不代表全App／桌面／Web验收。含9项真实Game回调／键盘测试、4440原C消息用例／174941帧、499968原GIVE输入及此前专项。YES／NO原行距14已根据1024原C几何修正，像素expected组合既有独立原C glyph；新Cgraphics只记录几何。007／008实际编译101；009为74通过／两旧测试等待边界错误，010为76通过／用户frame回写问题；原失败与sealed C输出均保留，011实际93通过，未倒填记录。

队伍TAKE纯core已注册并6项专项通过（含4608原C行），Game送PC／丢弃问答仍未接入；完整writer及交换／父加载器、连续message替换跨VBlank保持旧visible的新边界、广PC及Web/Linux保存重开验证仍待完成。新的host draft不算生产交付。详见firered/docs/regression-mailbox.md及assets/recreation-mailbox/progress-003.json。完整复刻继续，Mail阶段不封存；此前Teachy三封存凭证及ROM／存档校验不变，无提交、合并、切分支或发布。


## 2026-10-16：队伍原生取信接入 Game 与连续消息 VBlank 边界（进行中）

START→POKéMON→MAIL→TAKE已连接真实原生银行、背包、送PC和丢弃问答；九项物理Game键盘／回调测试覆盖自然EOS、下一回调问答、组合键优先、原34字节／544字节保存恢复、满PC／满包／取消保留和未知旧引用拒绝。数据即时提交；helper结束、owner更新CPU图标、下一VBlank发布各自分离，首层TAKE菜单也到下一真实VBlank才移除。缺失native银行的旧信保留原内容，完整兼容取信仍待完成。

共享同窗连续消息补864原C用例／230959帧，两次ASan／UBSan实际运行0且结果相同；CPU／queued／visible及BG map服务逐帧重放。它使用受控图形leaf，不是外部父提示框整窗像素或ARM／PPU周期证明。GIVE持有图标也修为下一VBlank显示。

App native-party-take014真实session22169／wait0，105通过／0失败／0忽略／3260筛出，39.559秒，10674选定输入前后稳定、四受保护文件不变。013实际编译通过后103通过／1失败：满包夹具重复NONE实际仅40格，在进入TAKE前失败；改为42种真实道具并确认Bag拒绝后014通过，历史失败保留。单元线程16MiB，不代替完整App、Linux默认栈／GPU／音频或Web实机验收。

只读复核另发现GIVE首回调会提前清掉旧Give提示、短暂露出普通Choose，已记后续待修，014后源码未改。完整writer／交换／父加载器、广PC错误与滚动、旧档／loose Bag、Web/Linux保存重开仍待推进。详见firered/docs/regression-mailbox.md及assets/recreation-mailbox/progress-004.json。完整复刻和Mail阶段均未完成；此前Teachy三凭证保持，无提交、合并、切分支或远端发布。


## 2026-10-16：原生写信／持物交换与双端保存回归进展（进行中）

完整Easy Chat owner及九词／四词原ID、全局长按repeat、Init／Run／命令／DMA／VBlank／退出fade已接入。确认同回调写真实银行，取消不复制编辑内容；普通GIVE交换YES／NO／B及TAKE走原生任务、FC09结果、Quest Log及图标下一VBlank。共享FB／FA新增1080原C用例／367093帧。GIVE保留旧提示，READ按原C返回宝可梦操作菜单光标0，一次B回Party。

App observation019实际wait0，134通过／0失败／0忽略／3249筛出，10753选定输入稳定；完整Data profile002为586通过，Data源码此后不变。overflow-check release双端构建0。native003默认8MiB、1088对真实更新绘制、普通SAVE及新进程READ通过，83字段／544字节另复核；仅证明无窗口原生主循环，不是GPU／设备音频或桌面验收。

网页003 writer／swap与005 PC／held各自实际SAVE＋整页重载通过，96canvas捕获；joined003独立实际复核0，36HTTP全200且四实体匹配，新原C编译／双跑0逐544字节验证PC整理／复制／全记录清空。原浏览器CLI仍实际1（启动ACK、返回fade按键、最终URL审计脚本问题），失败全部保持；不把合并课程证据称集成CLI0。实际发现Bag数量原x198而现x150，长名称重叠；375项importance已独立逐ROM核对为下阶段草稿。

完整Party→Bag／Berry父回调与加载器、Bag／Pouch原选人、writer合成像素及广PC／旧档／平台／剧情验收仍待完成，未来006在下一数量修正版完整重跑。详见firered/docs/regression-mailbox.md及assets/recreation-mailbox/progress-005.json。完整复刻与Mail均未完成；受保护四文件、Teachy三封存凭证不变。无提交、合并、切分支或远端发布。


## 2026-10-16：背包数量原作修正及双端实际回归（进行中）

背包数量改为原x198、SmallFont、×和RIGHT_ALIGN三列；关键口袋及importance非零不画数量，375项importance逐ROM／原源码导入并同步生成器。独立原C双跑0覆盖65536数量／5565回调，Rust对照通过，旧元数据不变，独立源审计通过。

App quantity020实际session53180／wait0，138通过／0失败／3249筛出；完整Data importance003实际session15971／wait0，589通过／0失败。10766选定输入稳定，overflow-check双端release构建0。native004实际85082／wait0，默认8MiB、1088更新绘制、保存新进程读信及83字段／544字节复核通过；40PNG仅3张Bag画面改变，实际截图确认ORANGE MAIL与数量分开。原生证明限无窗口CPU主循环。

Web冻结006四课程writer／swap／PC／held实际70764／wait0，runner/browser均CLI0，155.637秒；各SAVE＋整页重载Continue通过，96PNG、32HTTP全200／四实体hash、10766选定源与四保护文件稳定，21张实际阅图。独立verify实际0，PC完整544B同既有原C双跑输出／封存输入；本次未重跑C。旧001..005失败均保留，不改历史结果。

完整Party／Bag／Berry父回调与加载器、原选人、SELECT／容器蓝字／真实TM布局、writer合成像素、广PC／旧档／平台与全剧情仍待完成。详见firered/docs/regression-mailbox.md及assets/recreation-mailbox/progress-006.json。完整复刻与Mail均未完成；四受保护文件及Teachy三封存凭证不变，无提交、合并、切分支或发布远端。


## 2026-10-16 Mail / GIVE 父回调推进（progress-007，未完成复刻）

接入 Party→selecting Bag→同一宝可梦、普通 Bag/Pouch 选人、FromPartyGive Pouch及 TM CASE GiveParty；保留原取消／写信返回、CANCEL槽7与位置。修复 NONE127 提示整窗、Pouch here、重复 Party 动画和返回后误留 BagGive picker。App026 实际 session28236／wait0：166 passed、0 failed、1既有截图测试 ignored；10779选定输入稳定、四受保护文件不变。原 C 54案例的受控父流程比较、21296位置向量和11新实际按键测试通过；不称硬件时长或整幅像素通过。021—025实际失败保留。网页／Linux当前新产物及画面操作验收待做，旧quantity平台证据不替代本轮。完整游戏和Mail slice仍未完成。详见 regression-mailbox.md 与 assets/recreation-mailbox/progress-007.json。


## 2026-10-16 Mail / GIVE 双端业务及冷SAVE验收（progress-008，视觉缺陷开放）

相同10779选定输入构建native006／Web005，真实wait0。Native006两PID、1372输入/绘制完成三容器取消、同slot1交换/HM拒绝/SAVE；Native007新冷PID普通SAVE再导出，全544B/完整Mon/物理Bag保持。Web007三课实际runner/browser0、43PNG/24HTTP200；独立cold-resave再SAVE3PNG/4HTTP200，TM课程全544B冷RAM往返通过。两端SAVE union及截图均另独立审，受保护文件不变。业务通过保留实证视觉缺陷：初切KEY后icon空/旧、箭头隐藏，缺原Task_AnimateSwitchPockets完成尾步；完整原pocket-switch修复与新产物验证为下一项。Native005脚本失败保留，未称全画面/全游戏通过。完整复刻仍活动，Cape终极导师、HoOh及renewable实际缺口已定点确认。详见progress-008.json及regression-mailbox.md。


## 2026-10-16 原生背包切换双端复测（progress-009，完整复刻仍未完成）

补齐原12行切换、下一callback提交、fresh链切和独立BG／WIN0发布；原C18案例／199callback，真实Resources比较17／185（link宿主未支持案例明示排除）。App028实际68916／wait0，170通过、0失败、1既有忽略。新native007／Web006构建及当前10781项选定输入相同，四受保护文件与Teachy凭证不变。Native008／009实际wait0，1444＋228输入／绘制、46PNG；Web009／cold010实际wait0，71PNG／28HTTP200／260实际DOM事件。首次KEY图标／双箭头、idle及链切在当前双端范围关闭；两端普通SAVE→新进程／文档Continue→再次SAVE的544B、完整Mon／Bag严格保持。App027、Web008、cold009失败原样保留；WebRAF缺帧不称完整12callback或硬件周期。完整App029实际72388／wait101，3363通过、31失败、11忽略，正在按原作和实际assert逐项迁移旧测试及修正真实缺口，未称全绿。Cape完整教学仍待做，原资格规则1531案例／1657调用双sanitize0已准备；HoOh、renewable、赠送命名及全剧情／平台待办不收缩。详见assets/recreation-mailbox/progress-009.json与firered/docs/regression-mailbox.md。无提交、合并、切分支或远端发布。


## 2026-10-16：岬顶导师接入原生流程与完整回归（进行中）

Cape Brink 已接回原始脚本和原生教学 owner：首个非 Egg 自动目标、friendship==255、三族一次性标记、两次课前问答、指定槽遗忘／停止学习与重试、Poof EOS 后写入 MOVE／PP、learned 正文／fanfare／fresh A/B 后返回地图和原脚本。移除旧的立即覆盖 move0 分支；原始文本及标签逐 ROM 字节核对。护士两个 value special 补到 specialvar 实际分派，治疗后继续完成原对话。

10846 项选定输入的完整 App034 已真实 session30771／wait0：3407 passed／0 failed／11 ignored，825.837 秒；Data589 全过，与 App033／双端构建的选源精确相同，四个受保护 ROM／存档不变。旧 App029 的31个失败实例在当前034均通过，旧029～032失败记录保留。Native003真实 session51575／wait0，三新PID、2772组输入／绘制／绘后读，完成空槽学习、Summary第二槽替换、取消／拒绝／重试三课程与普通SAVE；独立重算全部82-key union、完整Mon／544B Mail／physicalBag／sparsePC、原256词viewport与1536B模板，全部符合预期。范围为专用夹具，未扩称真实OS窗口／设备音频或冷RAM第二SAVE。

Web004真实 session93590／wait1：空槽和替换均已普通SAVE／document reload，五个实际document四实体正文采集成功；第三课程在Continue交棒处被作者重复fresh A合法提前触发NPC，保护断言失败。003缺正文缓存和问答过早确认问题均保留历史，不能把004整个CLI改绿。005已准备唯一一次Continue确认及真实菜单就绪验证，必须新构建后重跑。

034之后正在补真实回场sprite／ground／camera／tile尾及只读任务观测：共享动画叶、活动layout基础图形恢复、真正tile字节先排队后下一FieldVB发布。035实际wait101仅为graphics_map的Option<String>编译类型错误，未运行测试；修正后尚待新门禁。此在途delta不受034或旧双端构建证明。完整field任务退休／重建、OAM／BG完整queued-published流程和原C持态任务逐callback对照仍未关闭；HoOh活动、renewable隐藏物品、NPC命名loader、广界面／剧情／平台待办继续。阶段证据见 assets/recreation-cape-brink/progress-001.json；完整复刻继续，无提交、合并、切分支或远端发布。


### 2026-10-16 Cape Brink：同回调变量修复与 Web/Linux 验证

证据检查点：`assets/recreation-cape-brink/progress-002.json`。10912 选源的实际完整 App039 已终结：3419 通过、0 失败、11 忽略，选源及受保护文件稳定。Summary 接受 A/B 时即更新真实 8005；原始 C 持续回放及 App038 覆盖该时点。Linux actual004 三课、2772 次 update/draw/read、三份普通 SAVE 已独审；Web actual008 三课普通 SAVE 与冷重载通过，6 个文档、24 次原请求实体正文核对，关键画面已直接查看。浏览器 RAF 采样不作逐回调等价或原作全画面等价宣称。

本检查点之后开始 Navel Rock 凤王事件的新修改，以上绿色结果不覆盖这批在途代码。完整 field OAM/BG 发布、共享任务、其他剧情/活动及 dotzuki 全平台交付仍未完成。


### 2026-10-16 凤王事件与真实 Continue 验证

凤王候选005已通过 App 定向回归405项（0失败、4忽略）、Data589项，以及开启溢出检查的 Linux/Web 构建；这些结果绑定同一10949项选源快照。原Task50/脚本Native恢复和转场首灰等时序仍未全部对齐。

Linux实际按键课程001失败：UP已走到(9,12)，但504次更新内未触发凤王剧情，因此没有捕获或SAVE验收成功。已定位旧格式Continue缺少人物高度缓存、地面更新不补初始化；正在修通用载入路径，保留有效存档缓存，不向测试存档写入高度绕过。ROM和用户存档在全部已结束门禁中均未改变。证据见 `assets/recreation-navel-rock/progress-002.json` 与 `assets/recreation-navel-rock/audits/native001-root-failure-001.json`。未部署网页。


### 2026-10-16 旧存档高度修复与凤王 Linux 实际验证

候选007修复通用旧格式Continue高度初始化及普通/QuestLog坐标事件高度检查；有效缓存保留、事件只读previousElevation、事件0通配。定向App044实际476通过/0失败/4忽略。Native005真实按键课程已exit0：1609次更新/PNG/postread、4828RPC，触发凤王、MasterBall捕获、完整Mon及背包物理slot0孔检查、普通SAVE两次YES后164次无新按键自动退回地图。完整83键载荷保留，8个新field bank仍未对照原状态完整分类；不是整个存档RAM或整段Navel进度验收。ROM/用户存档均未改变。

Web001真实跑到昵称问题，但自动脚本Resolving的A跨RAF误选YES，CLI1；未通过SAVE/冷载入。已准备未注册Web004，等待当前FullApp045实际结束再绑定。Full045 Root session75866仍活跃、3450/3451已结束，已发现5项失败（地图OnFrame、roamer结果、Seafoam海流、museum转身、registration节拍），不得以定向绿色替代全量结果。后续还需修原战斗Go!/动画后额外按键与Gotcha/DataAdded段落按键门，以及Task50/NativeVM/转场原时序。当前证据及精确句柄见 `assets/recreation-navel-rock/progress-003.json`。未部署。


### 2026-10-16 — 全量回归 045 的五项失败后续

Root 已真实等待 Full045 退出101：3435通过、5失败、11忽略；11019项选定输入稳定，ROM、原检查点和两个用户存档均未变。046定向回归实际退出101：87通过、1失败、3忽略；11020项输入稳定，四项保护文件未变。

产品修复：普通野战与游走战共用有效Caught快照，补齐SUICUNE捕获登记；场景锁定期间不派发新的水流/自行车/跳跃动作，已发出的held movement继续执行，保留待执行水流。新增回归验证锁前暂停、解锁派发、重新锁定后仅完成已有一步。046中游走捕获、新旧高度、Strength、水流与图鉴相关检查均通过。

测试修正：博物馆从动作创建回调开始采四帧，仍要求7,7,2,2；图鉴页先等真实palette readiness，保留像素、缩放、输入与返回断言。046剩余OnFrame失败的实际末态为Center、Harbor=3、Bill对话Box；测试已超过码头剧情又按A交互。因此仅将测试停止条件改为原Harbor run退休、地图为Center、变量为3，并允许Center自己的OnFrame剧情，未修改生产剧情。

Full047现已启动，等待实际终态；本次生产修复后的Linux/Web完整流程尚未重新验证。此前Native005通过及Web001失败仍只属于当时的007源版本，不能替代当前版本验收。共享战斗文字段落门与自动Go/送出流程仍在未注册候选中，未计作完成。


### 2026-10-16 — Full047结案，游走结果位与共享文字窗口修复

Root真实wait：Full047退出0，3443通过、0失败、11忽略（11020选源稳定）；retail-roamer048退出0，77通过、0失败、3忽略（11021稳定）。当前ROM BPRE revision0按原WON位停用结果1/3/5/7的游走神兽，保HP/状态/迁移与whiteout先后；新增七结果Game回调回归，不称自然Roar平台实测。

共享MailMessage改为pending live-window源，VBlank消费请求；同window替换保旧visible和未完成请求。049真实compile101：旧三Rust oracle模块共7处访问人工queued snapshot，不曾执行测试。已保留旧fixture/失败证据，四套原C外平台绑定改为真正RequestDma3Copy/ProcessDma3Requests活源，6384课程/772993帧保留所有input/task/control/CPU/mapCPU/copycount比较；只修pending/visible呈现域及无效独立queued种子。050真实退出0：145通过、0失败、0忽略，11276选源稳定。所有四项保护文件始终未变。

当前源尚未作Linux/Web新build或完整实际流程；Full047早于后两生产改动，不能冒作当前全量通过。捕获raw printer与真实audio/visible窗口移交候选尚未接入；automatic opening继续要求原球/闪光/血条/primary cry控制器，不能以旧160帧校准时钟充作原完成。隐藏道具15行420byte整表、计数与原mapload/QL owner候选已封存但尚未执行Rust测试。详见 assets/recreation-navel-rock/progress-005.json。


### 2026-10-16 — 隐藏道具原表与实际地图载入 owner

已接入原15行×3tier×8slot的420byte隐藏道具表，受保护ROM唯一偏移0x08479D34逐字节比对；NewGame先标记全部点位已取。原saved u16步数计数上限1500、脚步不抽签；真实warp/camera载入在OnTransition后清计数、按原序置全部flags，再全15行各抽一次tier；Continue不刷新。QuestLog仅WARP走默认header/临时数据准备与OnTransition/刷新，发生在记录template/object覆盖前；NORMAL恢复记录layout且不刷新。更大地图载入ambientcry/flash/实际callback时序仍未补齐。

Root实际wait：Data051退出0，590通过、0失败；App052退出0，113通过、0失败、1忽略。两门11329选定输入稳定，27个外部原源码引用前后核对，ROM/原检查点/两用户存档四项均未变。原C38例、全flags/RNG/写入顺序比较及真实Game脚步/warp/camera/Continue/QuestLog所有新测试通过；未以受控prefix冒充完整原maploader执行。

capture原始文字/同回调SE/窗口移交候选尚未接入，另有POKEDUDE early-return修正002必须配套。真实ball/shiny/healthbox/primarycry送出仍未注册；Native004/Web005作者在准备。当前源没有新Linux/Web build或实际完整流程；Native005通过与Web001昵称按键失败仍属于旧007。Full047早于后续产品修复，不计作最新版全量绿色。证据见 assets/recreation-navel-rock/progress-006.json。


### 2026-10-16 — 捕获原文字、PC传送与End owner

已接入B_WIN_MSG原字节printer/controller、Gotcha267与DataAdded271真实freshAB、WAIT_SE/PLAY_BGM、nickname269独立输入门，以及POKEDUDE实际early-return268。Game在当前callback的ball/sprite音效派发后查询真实SE1/2，再跑文字控制码。NO/Give/End保已发布窗口；Naming case2真正free。PC原4模板整串匹配ROM，保持FB/EOS与controller完成后waitmessage64，终止重置0。新像素回归发现End后release仍越scriptlen重开actionMenu，已在common director处真实退休，保视觉/controller/printer/exit。

053实际101：246通过/7失败/4忽略（旧测试仍用自动文字/过早nickname）；054迁移5测试实际0。055实际101：253通过/4失败/4忽略（新窗口回归抓到真实End菜单覆盖，另初始健康Option缺失fixture）；全部失败保留。修生产End与仅初始native status0 fixture后，056实际0：257通过/0失败/4忽略，11523选源稳定。新4回归保全224x32像素、全Mon/Party/PC槽及原64次callback。057实际list0，保留Full047所有3454 descriptor及multiplicity，现3473（含原5重复项）；不冒作当前全量执行成功。ROM/检查点/两用户存档始终未变。

Native006 checked release实际build0但未启动平台验收。新原完整C证据揭示先前传奇Seen结论错误：LEGENDARY与GHOST_UNVEILED同0x2000，HoOh0x42000先命中该branch并SetSeen，不能只看后else排除表。旧端口及Native004/Web006的falseSeen期望保留历史；当前正修rawflags规则并准备Native005/Web007，新build/真实课程待后续。开场精确Seen callback、全局Task/Sprite、sendout、NativeVM/Task50与Ghost主线仍在实际Host实现中，不能称完整复刻。详见 assets/recreation-navel-rock/progress-007.json。


### 2026-10-16 — Seen原规则纠正与当前双端捕获/SAVE/冷重载

修正原LEGENDARY/GHOST_UNVEILED同0x2000的branch优先；HoOh0x42000在初遇战斗登记Seen，仍明确当前constructor hook不是精确原opening时点。Data058实际591通过；App059实际294通过/4忽略。Full060实际wait101：3458通过/4失败/11忽略，11577选源稳定。3捕获旧驱动仅迁真实267/271 freshB、269ready及完整PC原串，Root逐字inverse确认其余代码未变；App061实际3通过，YES36/9/22/return与全部页面53assert保留。剩Perish实际规则/倒数/HP和faint顺序缺口，不能称当前全量绿色。

Native007/Web003开启溢出检查实际build0，和App061同11634选定输入。Native006实际Root45339/wait0：1592输入/PNG/postread、4777RPC，初Battle449 Seen且未Caught、267 ACK1131后1134才Caught、269ready1265鲜B，224x32窗口答案CB像素不变、下一release仅统一调色不改字形；普通SAVE最终YES后164idle自动回地图。独立audit003重算全83-key载荷、完整44字段Mon/544Mail/PC/Bag孔，8新field bank全内容仍明确未独证。旧audit001 external集合误配和002遗漏真实renewable0→1已保留失败，003按真实before来源/原counter服务收口。

Web002实际Root94096/wait0：2新文档、8原HTTP200响应正文绑定4实体、40PNG、108+24真实DOM事件；捕获/retained269零新键/普通SAVE→reload Continue→第二普通SAVE，cold RAM完整Mon/544Mail/PC/Bag孔严格保持。5关键PNG直接查看，独审web002-independent-002通过，无console error；原警告与RAF采样限制保留。直接画面另发现HO_OH显示为HO?OH，原名HO-OH等标点映射正做独立修正，不夸整段原画等价。

Perish next001在独立续审发现fatal后无完整EXP/替补/终局，禁止应用，保原C5937/AI128/team32实际证据并做next002。真实NativeVM/Task50候选冻结未运行，14未接服务不隐去；真实sendout与Ghost仍在候选。当前ROM、检查点、两用户存档不变，无提交/合并/切分支/远端部署。完整目标保持active。阶段证据：assets/recreation-navel-rock/progress-008.json。


### 2026-10-16 — Perish002 与原作默认名（progress009，仍在回归）

- 已集成 Perish002 的独立施加、3→2→1→0、归零 HP/ACK/倒下后经验与替补续行；8 项新测试（含32条实际 Battle.update 课程）通过。C6097例仅相应原叶/调度域，不宣称全链等价。
- 默认名补齐 FARFETCH'D / MR. MIME / HO-OH；原412行名称表与ROM逐字节相同。Data062 实际594通过。保留昵称、存档和内部标识。
- App063 实际1160通过/3失败/3忽略，11738输入稳定、保护文件不变。旧失败经064回溯精确定位 MEMENTO stat-floor 分支仍错误自杀，早先仅归因为Perish不完整。新增两名字课程在原图鉴登记页后的269等待超时；正在补真实页面输入，不放宽断言。HoOh完整新课及三条旧捕获迁移均通过。
- 当前11738快照尚未重新构建和验证Linux/Web；旧Native006/Web002保留为11634历史验证。没有部署。详情见 `assets/recreation-navel-rock/progress-009.json`；完整复刻目标仍active。


### 2026-10-16 — progress010：名字与临别礼物回归闭环

- NameGame002 用真实关都登记页就绪状态按一次A并等待实际关闭；HUD/九段原raw文本/存档内部标识等原断言保留，App065三条实际Game课全通过。
- 临别礼物原stat-floor失败现在不再让使用者倒下；004补真实PP1/2、回放不重复扣、PP0不写永久party、正PP按active新值赋回。保001断言，并验证216分支与72不同步/临时招式课程。原Cmd_trymemento2704+Cmd_ppreduce1280叶已独立编译对照；完整Protected专用脚本/MoveEnd/原临时mask仍待完成。
- App066发现PP缺口的真实失败保留；App067实际29通过。App068全量实际3479通过/0失败/11忽略，耗时796.172秒，11816选源稳定、ROM和用户存档保护文件不变。旧Full060四失败在当前全量均通过。
- 原生出场003只读审查全部988引用与完整patch-check通过，仍未集成/编译。Return002、Field80、Ghost/原战斗入口和新平台作者还在独立候选阶段。当前11816快照尚未重做Linux/Web发布构建及平台验收。完整目标保持active，无部署。
- `assets/recreation-navel-rock/progress-010.json` 记录终态；running版保留历史。另有Wish/Ingrain/PerishSong的六条PP诊断草案，尚未运行，不能把目前测试全绿当全招式PP已还原。


### 2026-10-16 — progress011：原生出场接入与首次实际回归

已接入 NativeSendout003 的普通/FRLG传奇单打问候后出场路径与唯一共享任务池。069实际编译101，10个接口/测试可见性错误保留；Root修四个parent方法可见性、Growth只读共享数据接口和新测试副本的三处等价phase观测，原冻结测试不改。070实际退出0：6通过，涵盖原1700行sprite课程、两条field任务和真实Game十二球/闪光/绘制只读/下一callback任务交接及传奇flags；071完整Data594通过。两门12030选源稳定，ROM和用户存档保护文件不变。

上一版Full068的3479通过属于11816旧快照；当前出场改动尚未全量App或新Linux/Web验收。Go文本原模板/FD05昵称10byte边界和真实exec-bit文字controller仍有已确认缺口，正做未注册候选。Field80/YESNO、NativeVM/回场、Ghost003与真实战斗入口均未计作产品完成；无部署。证据见 assets/recreation-navel-rock/progress-011.json。


### 2026-10-16 — progress012：原作 Go/出场与双端实际闭环

已接原STRINGID1的8B sText_GoPkmn、FD05实际当前宝可梦昵称10 nativebyte边界及同一exec位文字控制器。原源与完整ROM唯一偏移4183134核对；三新测试含普通/传奇×三档文字6课通过。073实际17通过；074全量真实退出0：3486通过/0失败/11忽略，795.334秒。Native008与Web004开启溢出检查build0，均与073/074同12110选源，保护文件不变。072在接Go前274通过，保为较早快照。

Native actual007真实Root33266退出0：1858更新/PNG/postread、5576RPC；Go实际EOS465→controller清位466→throw任务467，owner452→资源完成610，无新增等待期按键。两新PID、默认OS8MiB、捕获/普通SAVE/冷进程Continue后第二SAVE通过。Web actual003真实Root83271退出0：2文档/8原HTTP200正文/43PNG、46+24真实DOM事件；实际WaitGo/WaitSendout/Done无新增等待按键，捕获/普通SAVE/真实reload/第二SAVE通过。Root两端原始记录独审和5关键PNG各直接查看；HO-OH标点、球/人物/菜单可见。

保存复核区分首次fixture→SAVE的83-key并集与两次实际SAVE的81-key并集；冷SAVE仅SavedGame+1/play_frames变化，完整44字段捕获Mon/544B Mail/物理背包/PC等保持。Native独审001误用83常量、002误把stats有序pair与dict直接比较的失败脚本/实际exit1保留；003核正确值和精确pair顺序通过。没有改产品或原验证脚本；八个首次规范化field bank内容语义仍未独证。

当前只证明普通/传奇单打问候后的此批出场；初始Draw/Seen/其他模式/完整场景仍open。PP002和Field80/NativeVM003/YESNO001冻结但未编译/接产品；Field001会全局切不完整VM，禁止作为可玩替换直接应用。正在做002显式互斥owner/真实生产服务闭包入口及后续Stop/UI原owner迁移；不能label硬编码或错误后fallback。Entry/Ghost/回场仍在未注册工作。无部署/提交，完整复刻目标active。详情 assets/recreation-navel-rock/progress-012.json。


### 2026-10-16 — 祈愿/扎根/灭亡之歌 PP 原值与真实回合修复

075真实退出101：六条新原诊断全部在PP断言失败，eager/live均显示Wish10未变、Ingrain20未变、Perish5未变。保原失败证据后，Root独立复核77引用/两整段原C/Pressure count源循环/9次原C实际0及六同trace，接PP002 full patch一次；不叠001。三个状态早返接原PP值叶，Memento只委托同叶；自用Wish/Ingrain不收敌Pressure，Perish另执行独立effect Pressure扣费，含失败分支。临时moves不覆永久槽、正PP赋active新值，已有Memento语义保留。

076实际94通过/0失败；077全部battle::+game::实际2607通过/0失败/8忽略、895过滤，246.359秒。六条原诊断文件/断言字节未变，注册迁至002字面子模块无重复计数；12672原C值行Rust对照通过。两门12182选源稳定，4保护文件未变。相对progress012产品只变Battle.rs与新battle_pp.rs/battle_status_pp.rs，Game/Data/出场捕获等源码未变。

原PP wire-controller时钟、全局slot/marker/mimickedMoves/LastUsedAbility producer仍未完整迁移。SleepTalk实际晚分派会跳过三早返效果，还涉及PP/Pressure/过滤/ChoiceBand move-end，正做独立未注册上下文/dispatcher候选；不能拿本批PP值叶或受控rebound课称其已完成。Field002正在补真实生产Sign/YESNO的完整服务+原文依赖闭包接入，其他NativeVM/UI/Entry/Return/Ghost工作继续。当前批没有新全量App或Linux/Web构建验收；前074全3486与双端Go捕获/冷SAVE属于旧12110快照。无部署/提交。详见 assets/recreation-battle-pp/progress-001.json；完整目标active。


### 2026-10-16 — 原生场地对话／招式上下文接入与当前回归状态

Field002已接入真实Sign/NPC/YESNO的完整服务及文字依赖闭包，显式Native/Legacy互斥，不在执行错误后回退；其他未覆盖场景仍待迁移。Task50、原生held action及typed Delay分解已接生产；SleepTalk002共用招式上下文与效果分派，保所选招式、被调用招式、PP槽、目标和调用者动画的顺序。原作24,704组调用上下文数值比较及六条原梦话缺效诊断在086通过；其控制叶范围不作完整原战斗脚本证明。

087真实退出101：2630通过、13失败、8忽略，12532选源稳定。已定位真实Bide释放目标producer遗漏，另发现Mimic/Sketch/Transform的原ChosenMove=UNAVAILABLE写入缺口，正在按原命令时点修。旧测试中下一动作边界、较快睡眠敌先清LastMove和setup自身写LastMove的假设也需精确迁移，保原数值与因果断言，未把十项统称为测试问题。

已修一项实际地图回归：连接地图只平移旧movement Vec的插值，漏平移当前原生held executor，下一Sprite回调把保留镜头写回旧Y；现在所有有效epoch/generation的实际executor端点随同事件平移，保timer、elapsed和原坐标断言。Data088实际594通过/0失败；App089连接与镜头定向回归24通过/0失败，两门12538项同一选源稳定。四项保护输入在所有终结门禁中均未变。

两项Game失败仍是实际phase缺口：late player_step在本回调Sprite刚完成后清Finished；原作应由下一CB1在ProcessPlayerFieldInput未抢占时消费。保失败断言，待完整CB1优先链与avatar owner修正，不能仅把clear挪入口或用状态快照掩盖。对话期间Start/Select输入锁修复、普通Entry/Return/Ghost与原场地资源发布还在未登记草稿。当前没有新完整App或Linux/Web构建及实际验收；旧Full074和双端Go/捕获/SAVE结果不覆盖本批。未提交、未部署；完整复刻目标保持active。证据：assets/recreation-navel-rock/progress-013.json。


### 2026-10-16 — 输入锁、Bide与原人物动作接入，Full095终态

已修Native对话期间Start/Select误开菜单／使用注册道具，以及Script/Task晚解锁后复用本CB按键。原始A/B仍交真实文字和YESNO；090五条物理课程与四条typed桥通过。Battle Followup001补Bide释放目标与Mimic/Sketch/Transform实际命令的mutable ChosenMove，保输入槽、被调槽及动画身份；091所有战斗回归零失败，含原十项与五条新增课程。其余MoveEnd／PP controller完整迁移仍未完成。

场景驱动保全部原结果断言，改为等待真实release及下一OnFrame剧情；不是Dialogue消失即完成。CUT、碎岩、Fame Checker、Name Rater、净化区均通过；Safari三条退出在093真实通过原var0、球数、步数与坐标。色彩课程092／093失败证据保留，已确认Pallet结束后下一A被实验室OnFrame合法抢占；现在物理跑完两段原剧情、朝空走廊，验证A前仍MALE、freshA后NEUTRAL，Full095通过原蓝色像素断言。

原慢跑不再别名为8帧普通跑：保原running动画，以11CB交替1／2px；水流保原raw31..34和Fast2。Root独审47引用、一个外源、15整函数及原vectors、9次真实C命令与六份76行同trace。Data094实际595通过；Full095两条实际Game测试逐76回调比较像素／finished并拒绝无raw／平行legacy运动owner，均通过。完整Avatar／CB1尚未因此完成。

Root已实际wait FullApp095退出101：3545通过、2失败、11忽略，无过滤，719.996秒；与Data094同12713选源，全部稳定，四项受保护输入不变。仅badge gate与release两条仍因late player_step同CB提前消费Finished而失败，原断言未放宽；必须由完整输入优先链和player_step原owner解决。当前完整App回归仍未通过。

不服从random／self-hit return2的OBEYS、真实随机槽与jump0候选尚未接入；原生Start任务、完整CB1、Entry／Return／Ghost及真实场地资源发布继续施工。没有新Linux／Web构建或实际平台验收，未部署／提交；旧双端验收不覆盖当前源。完整复刻目标保持active。证据：assets/recreation-navel-rock/progress-014.json。


### 2026-10-16 — 不服从003、Quest Log真实重置与当前双端验收

Root接不服从003独立整包一次，保原选择槽与实际随机槽、return2 OBEYS和原jump0晚写入；不叠001/002。096实际2661通过/2已知Game时序失败/8忽略，新增8条含15172行原C矩阵全部通过，未新增Battle失败。原C三组最终27次实际命令0及各六同trace、355原元数据经独审；受控叶不作完整MoveEnd/战斗VM证明。

Linux009实际构建失败，揭出Quest Log仍写退役cfg(test)移动镜像；原三条新诊断097也实际全失败：canonical Task50、Waiting脚本和原生打印器残留。现按原Setup ScriptContext_Init、state0 InitOverworldBgs、state2 ResumeMap分别重置实际owner，保独立EWRAM指针；真实对象恢复退休held epoch。098的96通过/1失败仅为Root新测试误断言完成加载后应无锁，原两FieldCB确会为新淡入锁输入；保失败并据原源改为验证实际fade持锁。099全部Quest Log97通过，原status/task/printer/pointer断言不变。

Linux010与Web005开启溢出检查正式构建实际0，均与099同12937选源稳定。当前Native实际1858更新/PNG/postread、5576RPC、两个新PID，实际Go EOS465→清exec466→throw467；凤王捕获、普通SAVE、新进程读取后第二SAVE通过。Web实际2文档/8原HTTP200正文/41PNG、46+24真实DOM事件，同样捕获/普通SAVE/reload/第二SAVE通过，无console error，6条原警告保留。Root重算原日志/整个81-key冷SAVE并集，并直接看两端各5原PNG；仅SavedGame+1/play_frames改变。用户两存档、原checkpoint和ROM均未变，所有写入仅私有QA槽。

上述只是问候后的传奇单打课程；初始Draw/Seen/完整场景、八个首次规范化field bank语义、完整原硬件/音频均未据此证明。另Root核原6595..6599确认raw0x44的RunRightSlow_Step0实际调用DIR_SOUTH；旧76行只验给定方向的内部leaf，不能称已验完整raw入口，此方向缺口在CB1003候选中继续补。完整CB1/Start/同池StopSurf255与真实SurfBlob、MoveEnd、Entry/Return/Ghost/场地发布仍施工。Full095属于改动前快照；当前全量App100待启动，完整回归不宣称绿。无部署/提交，完整复刻目标active。证据 assets/recreation-navel-rock/progress-015.json。


### 2026-10-16 — progress016：全量终态、物理牌子输入与原raw慢跑入口修正

Full100真实wait退出101：3556通过、2失败、11忽略，12937选源稳定；仍是badge gate/release两条原Finished时序断言，未新增失败、未放宽断言。此全量在raw44前，不能冒称当前完整回归全绿。

Native010私有Pallet启动后物理行走读TownSign：003真实307更新/PNG/postread、922RPC退出0；对话锁拦Start/Select、B+快捷键关闭不复用同CB输入、freshStart打开Root、实际输入就绪后freshB关闭。Root重算逐307PNG/响应/输入并直接看5关键原PNG，独审退出0。001打印尚未完成、002菜单仍locked的错误观察时点原失败保留；只修驱动等真实PC/就绪，不改产品。该课程绑定010旧快照，不证明新Task80菜单或完整硬件。

已接raw44小包一次：原RunRightSlow_Step0确用DIR_SOUTH，保0x44与Right原身份，canonical执行依原向下。Root独审78引用、19整函数/2表及9次原C真实0/六同trace；48行是4初态+44实际调用。Data101真实596通过；Game102真实1461通过/2原时序失败/5忽略，新raw+typed四方向96行及迁移76行旧课通过，旧断言保留。

Raw后Linux011/Web006溢出检查构建均真实0，与Data101/Game102同13014选源稳定，四保护文件不变。当前新产物未重跑实际平台课；旧010/005捕获/SAVE/冷启动验证只属旧快照。完整正常CB1、Start/Rain、同池StopSurf/SurfBlob、注册道具Task8、完整MoveEnd、Entry/Return/Ghost和场地发布仍在未注册草稿/实现中；StopSurf001仅引用完整性初审，不可独立应用或称已验收。QL playback按原独立callback保现owner，其同池全链迁移仍待完成。无提交/部署，完整目标active。证据 assets/recreation-navel-rock/progress-016.json。


### 2026-10-16 — progress017：注册道具真实入口及完整原道具表对照

Root写未注册Task8候选：完整375原道具元数据、11种可注册fieldFunc主分派、公共消息续行和原回场Task10结构。实际先完成入口证明：14原整函数纳入C（RunTasks/Destroy/TaskDummy本课仅编译未调用），9次真实C构建/执行与2次Rust构建/执行均0，7份105384行trace逐字相同。覆盖所有65536原ID getter输入、22可注册ID加无效/不可注册边界、1836入口/全部0..16任务占用组合，29376实际槽记录与26个满池slot0别名写入均核对；不能据此宣称道具回调或Game已完成。Root独立重算原源、完整表与trace实际0，入口证据单独冻结。

实际001准备阶段在array52/itemId0断言失败，未执行C/Rust。原items.json.txt是顺序数组，未用槽有独立index但struct.itemId为NONE；已修元数据同时保两者，002对照全过，原失败保留。另38个原完整回调函数仅提取成源清单，未执行。真实Game Host、Itemfinder/VS/Fishing、5个菜单资源与savedCB2、共享Local/ResumeMap/天气Task10及物理整机回归仍required；没有用旧use_bag_item_on/OptionNone/即时完成替代。

当前13014选源逐项重算与Web006快照相同，四保护文件不变；没有新产品改动，因此未重复Cargo/平台验收，旧Game102的两项真实时序失败仍在。Rain001、明确legacyUIClose001与MoveEnd004 replay新原证据已由作者冻结，尚待Root语义审查/实际集成，不计作已完成。完整复刻目标active，无提交/部署。证据 assets/recreation-navel-rock/progress-017.json。


### 2026-10-16 — progress018：回场精灵重建清原生动作，三项真实红绿回归

审Return003共享Local发现当前recreate_field_object_sprites仅清旧object_held，canonical native_held_actions仍残留，且CreateSprite失败也提前清标记。原成功Spawn→ResetObjectEventFldEffData→ObjectEventClearHeldMovement明确同时清动作、active/finished和Sprite.data1/2。Root只修共享方法：实际Sprite分配成功后调用clear_object_held_slot，不重置Object epoch/ScriptMovement EWRAM，不开启或解锁脚本。新三课103真实全失败，原测试字节不变；修后104三课全过。涵盖Player/NPC/Camera的Running/Finished、失败分配不调用Clear、真实更新后旧executor不复活及脚本等待/程序指针保持；满64槽课只证明Clear分支，未证明完整dummy-Sprite/RAM语义。

105全部Game真实1464通过/2原时序失败/5忽略，无新增失败；Native012/Web007溢出检查build均真实0，与104/105同13015选源稳定，四保护输入不变。当前完整App未重跑，新二端未做实际runtime课；旧010/005的物理牌子/捕获/存读验证只属旧快照。两原badge/release时序失败保留，不能把本修复称为完整CB1完成。

另写共享Local CPU三步骤并对Return003/Start001生成精确拷贝diff，三parser命令0，尚无typecheck/Game执行/应用；原各FieldCB/天气/预留Local1保留。首parser因拷贝目录解析Game相对test路径失败的记录保留，第二仅skip_children语法检查，不假称已验模块。完整BG/DMA/OAM、QL最后scene调色板、真实天气仍待迁。Task8全部子任务/五screen/回场、Core003、完整MoveEnd、全部剧情活动仍required，无提交/部署，目标active。证据 assets/recreation-navel-rock/progress-018.json。


### 2026-10-16 — progress019：CreateSprite失败保留旧编号与真实行走状态

沿原SpawnObjectEventOnReturnToField成功块补完整窄guard：失败分配不能写旧object_sprite_ids，也不能重置NPC像素/动画/动作或重建Player/箭头。018仅修ClearHeld分支，001满池课中的None编号是旧实现观察，现保持001历史字节，迁002以原成功块要求替换；实际原生SlowWalk NPC先走至49px，满64槽时旧实现把位置重置64px、动画归零且所有旧编号None，106真实2通过/1失败。仅改Game成功guard后107同字节三课通过；实际ScriptMovement指针、epoch/generation、脚本Waiting与控制锁保持。原三完整C函数重新核文件及body哈希，只做静态绑定，无新增原C执行；独立只读窄审无新增阻塞，完整Sprite ABI/allocator reap/全Spawn字段仍未证明。

108全部Game实际1464通过/2原badge与release时序失败/5忽略，无新增失败；107/108同13015选源稳定，四保护输入不变。reverse patch check实际0；来源body首准备校验含末尾换行导致断言失败，改为001同边界后全部核对通过，失败记录保留。两原时序失败未放宽，当前完整App未重跑。此前Native012/Web007构建属于018旧快照，本窄修未重建平台或运行新整机课程，不冒称当前双端已验。

用户询问最近修改方向，已说明主要为移动/地图交互、菜单/注册道具及回场、战斗结算的一致性，这几轮新增可玩剧情较少；多个候选仍未接入。Core003即时Avatar切换原C对照、StopSurf00265槽dummy64小依赖为作者新证据，Game集成课未跑；注册道具真实Game Host与提示window0、全部children/screens/sharedReturn、完整MoveEnd和全部剧情活动继续required。无提交/部署，完整复刻目标active。证据 assets/recreation-navel-rock/progress-019.json。


### 2026-10-16 — progress020：实际道具提示window0资源与全App等待

Root接实际field_message_game窗口后端：标准DLG/QL图块选择、固定Dialogue几何、requested字体与中性色fg2、同CPU/旧visible队列承接、最终FULL copy、真实Run后检查active和纯Clear。Clear不借Hide，不清field type/Task80/VM锁/Held；QL清窗转现QuestLogGraphics的CommitBottomBar并等VBlank，已有Hide也复用此资源操作。invalid text_speed按原GetTextSpeedSetting写回MID。109真实5项Game组件测试全过，13016选源稳定、四保护不变；静态绑定11原完整函数，无新增C执行。全32printer registry、LoadUserWindowGfx/完整field发布、完整Task8 SELECT/子任务/回场均未据此完成。未注册parent仅将连续Draw+Print聚合service；原入口冻结包未动。

完整App110已实际启动，同109选源；checkpoint时Root session10718及testPID2070530/cargo2070519实际仍活跃，尚无result终态，耗时集中在218624/258048两大Storage原矩阵。必须继续poll同handle，不因观察时间长重启或当失败。当前Gate运行期间没有selected代码改动；另准备未注册002第六条wholeGame draw/export课，待110终态再迁literal/跑111。旧Game108两项Finished时序失败保留，当前完整App/平台不宣称绿。

并行来源审查明确撤回StopSurf001/002相关原常量域证明：BOB1/2颠倒、QL_RUNNING2应1、dummyFLDEFF9应8；均未入selected。作者新00371常量/11数组与新trace、Core00372常量资格层为新证据待Root核/集成，旧证据不改。完整目标active，无提交/部署。证据 assets/recreation-navel-rock/progress-020.json。


### 2026-10-16 — progress021：完整App终态、真实Game画面与地形属性导入

继续实poll原110进程，不重启；完整App最终3565通过/2原Finished时序失败/11忽略，实际wait101，665.892秒，两组大Storage矩阵也完成通过。Native013溢出检查build0，与110同13016选源；随后只迁field测试literal001→002，原5课字节保留，新第六课确认BoxTypeHidden且无Task80时真实Game::draw仍显示同window0。111六课实际全过，导出原240x160RGBA/PNG逐字roundtrip，Root直接看图：Pallet背景上正常固定对话框与中性READY，无signpost几何/性别色误用。此为直接资源helper后的真实Game绘制，不是SELECT/Task8/真实键盘或平台窗口证明。Web008溢出检查build0，与111同13016选源；两个新平台尚无runtime课，不能借旧010/005回归冒当前整机。

为真实CanFish补数据前置：地图原u32属性此前读后仅存behavior/encounter/layer，丢TERRAIN；现Metatile.attributes保整个原word，公开terrain_at按原0x3e00>>9读实际grid/border。新增425地图355942解析记录逐原bytes保全课；Pallet原General属性bin完全相同，256水与295瀑布均encounter2但terrain分别2/3，验证不以遇敌代地形。112全Data598通过；113 App fishing_10通过，13017选源稳定，四保护不变。原旧can_fish未改，真正Avatar/虚拟grid/previousElevation判定在Core003候选继续接；缺转换record的FF安全域不作原越界RAM证明。reverse patch check实际0，无新增C执行。

当前Data新增在平台13/8及完整110之后，未重复整套重测或宣称同一全绿快照；前述精确绑定分组保留。Root实际Task8 GameHost/全部child/五screen/共享回场、完整CB1与MoveEnd、全剧情活动仍required。当前无Root活进程，无提交/部署，目标active。证据 assets/recreation-navel-rock/progress-021.json。


### 2026-10-16 — progress022：真实注册道具Game适配与组合编译诊断

Root写实际registered_item_game适配，接现有共享TaskPool、背包/VAR_ITEM_ID、人物控制/Avatar、window0、统计及QuestLog；未提供的BG/调色板/天气/子任务/五screen/返回仍显式报错，目前SELECT会停在未接ResetBg0Y，不能计为完整可玩Task8。未注册parent谓词改Result以保留错误，历史冻结入口trace未改，也不作为新API或Game适配证明。

首次将Core/Start/Rain/StopSurf/RootHost组合到真实隔离工作区运行cargo check --offline lib，Root48441实际wait101：28项编译错误。按实际诊断分别修Host数值/FlagSet/SE返回、Avatar两bool分支与原SE_LEDGE、Start六跨模块方法的可见性、StopSurf原常量模块声明和位置读取借用；旧包和第一次失败记录保留。第二次Root51856实际wait101：仅剩native_pending_entry_admitted与native_consume_pending_wild_entry两真实战斗入场API未完成，不用false/no-op/旧void重造Mon补绿。26项组合编译问题已消失，但整包仍不可接入；没有实际Game测试或平台运行。

两次493项候选源码及56组合输出稳定，13017产品选源与App113逐项相同，ROM/检查点/两用户存档均不变。Full110的3565通过/两原Finished时序失败/11忽略及Data112、App113保持原绑定，不重复声称当前全量绿。另已确认跨地图Avatar初始状态需真正Store/GetAdjusted/Reset边界，作者独立补中。用户问最近修改，已说明以道具窗、地图属性、人物/脚本时序、SELECT及界面返回的一致性为重，近期新增可玩剧情较少。无提交/部署，完整目标active。证据 assets/recreation-navel-rock/progress-022.json。


### 2026-10-16 — progress023：原生调色板数据落地与共享显存／GPU组件原源验证

已接生产Data原始RGB555 tileset reader：按原C palette指针绑定68 tileset/67完整16bank表，1072个原PAL用原gbagfx实际转换全0，每一整表在指定零售ROM逐字节匹配，共34304B；不从丢color0的RGBA反推。保C的Silph/Condominiums别名与全部425地图身份，626个原非零color0条目保留。Data114真实wait0：600通过；新两课核全部C绑定ROM words、别名和425实际GameMap keys。App115库真实cargo check0。两门同13023选源稳定、四保护件不变；reverse完整binary patch check0。当前Game/地图渲染/战斗源码未改，非整条场地流程替换。

Root新normal palette真实512 unfaded/faded/PLTT owner按原6bit delay/5bit系数/15bit颜色/4bit delta、BG/OBJ toggle、pending门、即时Begin copy与finishing操作；14原整函数/struct、433课14914行的每行3份512色+16scalar，9原C命令及两种Rust溢出检查构建/运行全0，8trace逐字节同，独立只读审无组件阻塞。原001 harness PLTT宏与原局部pltt重名导致实际signal11的失败保留；002仅改host宏，不改原函数。仅normal/inbounds/合法blend系数，不冒fast/hardware或全Game。

共享VRAM新组件保物理0x18000字节，同Ring DMA与BG0字节写真实别名；2原GetBg0 helper全部65536输入、16课程48份完整RAM，9C/4Rust命令全0，8trace同。Rust另跑nibble/scroll/透明及screen16覆盖BG0 charbase2的像素课，不冒原PPU差分。Root审Bag GPU001发现Bits错误借GetGpuReg读hardware，作者新002仅修buffer base并加保hardware的init_manager。Root实际7原manager函数4695行完整buffer/hardware/waiting对照，9C及Cargo溢出检查build/driver全0，7trace同；仅受控硬件RAM，尚非BG metadata/ChangeBgXY、只读硬件bit、IRQ或整Game证明。

Root Game glue/新Host ResetBg0Y和palette predicate仍未联合typecheck，weather只给原state setter，不作完整FadeScreen/Weather80/回场完成。Core正接indexed875帧与真实OBJ分配/tint，Bag继续同Ring/GPU/VRAM真实publisher/Entry；Root下一优先完整shared weather与AfterLoad return。五screen/三道具child/原两Finished断言与全MoveEnd/全部剧情活动继续required。本轮无全App或新Native/Web runtime，不借历史全绿；无提交/部署，目标active。证据 assets/recreation-navel-rock/progress-023.json。


### 2026-10-16 — progress024：原始人物索引数据落地与完整天气调色板原源对照

Root重算OBJ候选273引用，并把875完整帧和20完整Object/FX调色板再次逐字节核到指定ROM；接Data indexed picture API、原tag allocator/固定slot/reflection及全RGB555灰度/棕褐色转换。875帧、155别名表、152 graphics绑定保留，原RGBA接口保持。三新测试只迁依赖literal，保2161原C全tags/两512 RAM/copy-count断言和全部索引像素断言。Data116实际603通过/0失败，App117库实际compile0，同13032选源稳定，四保护件不变；完整binary patch正向/反向check均0。Game/Maps/FieldMessage/战斗回调未改，mode3实际QuestLog备份和真实spawn/OAM调用者仍未接，不能据此称整场地完成。

Root已实现完整signed weather palette/FadeScreen/FadeSelectedPals/FadeInFromBlack、原preserve类型、雾6槽列表和sprite palette加载，以及共用normal512 RAM/PLTT与GPU003的blend写入。53原整函数/struct、421课程34709逐操作，每行包括3份512色、1216gamma字节、天气状态与完整GPU buffer/hardware/queue；9C命令和debug/release溢出检查Cargo build/driver四命令全0，8trace逐字节同。Root另解压重算全部166950290字节，原源哈希均未变。负Drought gamma保FRLG空分支，横向雾保第17次callback才idle，BeginGammaFade保先变state导致idle-helper不执行，白色fadeDest保bit15；没有另建渐变钟。

GPU003实际补原27函数的MODE0 BG配置验证：194课1752行，debug/release四实际Rust命令0，除原受控services调用日志外全部坐标/config/GPU状态严格同原C六trace，保visible未初始化FF仍可ChangeXY的源边界。上述只证明原palette/BG资源域，非粒子/Task80调度、原PPU/IRQ、Game或平台整机。Game weather glue和Host新增weather predicate/黑色双向fade仅parser0，待真实Presentation/Weather80联合typecheck；完整资源freeze001保65引用。

下一步组合唯一Presentation/GPU/VRAM/Palettes/OBJ/Weather80和typed AfterLoad::{Battle,UseItemFromField,StartMenu}共享Local返回。旧组合两项真实Entry API缺口、Full110两项Finished时序失败断言、Task8所有child/五screen、全MoveEnd及全部主线/活动仍required。当前无Root活Cargo进程；本轮无新完整App/Native/Web runtime，无提交/部署，目标active。证据 assets/recreation-navel-rock/progress-024.json。

同轮随后接收真实Presentation资源checkpoint（完整Ring/OAM/image/GPU003/RootVram/Camera，非空壳），与Root weather/512 palette/OBJ/tint/Host合成69输出，在隔离真实Game执行typecheck003：实际101，仅两旧Entry缺口及一新PlaybackField.tint私有字段错误。保失败后在QuestLog同owner加只读getter，资源caller先读mode再借同两512 RAM；typecheck004实际101，仅余native_pending_entry_admitted/native_consume_pending_wild_entry两原缺口。两次508候选源码稳定，当前13032产品与保护件不变，没有填false/no-op或执行Game。准备001基准引用资格和002patch上下文失败、003多拷只读map资源版本全部保留，004改保原map link；后修基底为field-weather-native-next-001/postcompile-resources-001/source，证据integration-checkpoint-001.json。Root将own唯一三variant Local loader，Battle004委托该owner，仍未计作完整回场。


### 2026-10-16 — progress025：原始帧字节接口、真实回场备份与精灵资源执行

Root接入原ObjectPictures不可变raw4bpp accessor，保持875帧/155别名表/152 graphics及全部资产；80个frame冻结引用重新核对，875完整帧再次逐字节匹配指定ROM。仅一Data源文件变更，Data118真实603通过，App119库真实compile0，两门同13032选源逐项稳定，ROM/检查点/两用户存档不变。此接口供同一sprite-frame queue读取原始源，不以RGBA反推；实际Game/渲染callback未激活。

Root新单份QL512备份：实际Init state3分配、mode3先备份再原Data灰度、四组天气范围压暗但保留备份、原两段tint恢复、最终仅unfaded全拷后释放。12完整原函数/1struct与真实Palettes/Data Rust在537课21076行的三RAM+备份严格相同，13实际C/Cargo/driver命令全0；解压重算87086032B全trace相同。001默认UBSan因原CopyPaletteInvertedTint unsigned灰度差后signed RGB移位溢出真实失败，原body未改；002明确-fwrapv的signed32 host回绕域，不冒portable-C无UB。Task_End只验最终分支，其他task/window/heap硬件叶受控，非完整QL加载/调度/Game完成。

共享Local kernel的7原整函数/1448课5548行已验证callback优先/替换、全部状态字节和saved wrapper两次clear；gFieldCallback公共槽独立于Option<Local>，菜单打开期间写入可保持。新8-unit Game contract002把真实QL init/tint服务接到同512RAM，8parser0，尚未联合Game编译；其余InitBgs/ResumeMap/view等真实callee、Start私有Local/weather退休仍required。Root另实际执行原冻结tile与frame两个组件各debug/opt两测试全0：94课1093快照和19课190快照逐字节比较全VRAM/全部请求槽，另65536原tileNum赋值全同；tile第三Game课未跑。新包freeze170引用+三二进制输入/trace附录，20原whole bindings又复核。

整合确认仍缺显式MainCB2/scene选择和唯一128 rawOAM/32 affine owner；合法满16任务池时不能因WeatherTask缺席回退旧GammaClock。Core独占补全Sprite/affine/offset的原Reset边界，保留ObjectEvent状态；Bag原turn因max_output_tokens终止后已从磁盘恢复，优先冻Entry003/ordinarySaved写callback新delta，继续真实五screen；Loader接完整EXP/升级/学招/Summary。Full110两原Finished时序失败未撤回，当前无新fullApp/平台runtime；未提交/合并/部署，完整主线/活动/全平台目标active。证据 assets/recreation-navel-rock/progress-025.json。


### 2026-10-17 — progress026：火红升级表及导出器修正，Main／回场共享状态组合

Root独立编译整份原C升级表与指针表，412整表及其ROM指针／完整payload全部相同，确认现数据仅三地鼠混入叶绿条目、代欧奇希斯误取叶绿防御形态表。先接两条回归测试，120实际两条全失败；精确数据补丁后121全Data605通过，122 App库check0，其他410表、进化和经验增长不变。随后实际调用生产extract_growth隔离再导出，旧转换器确实重现相同两错；新增只解析明确C版本条件的过滤器后，整个growth.json逐字节等于已核ROM的修正版。未知条件显式失败，原ASM条件工具不改，不运行全地图导出。当前13034项已声明门禁输入与121/122逐项相同；转换器在该选择外，另有真实执行／源码哈希绑定，不能称完整编译依赖闭包。ROM、检查点、两用户存档不变。

真实Entry／Return组合typecheck005实际101：旧两个战斗入场API错误已消失，暴露六个尚缺的实际回场资源方法。Root再迁唯一Main callback1/callback2/saved/state，Return仅保AfterLoad上下文并借同一Main.state；新88输出typecheck006实际101，仍仅相同六项缺口，没有新增Main存储／可见性／借用错误。三原Main整函数698课3342行与真实Rust debug／opt完整trace相同，七原Return整函数1448课5548行在共享Main字节后仍全同，实际C／Rust命令均0。Root冻结132引用；组件Help／SaveFailed和资源leaf受控，尚未激活完整Game／Title主回调或证明实际地图恢复。

当前六项缺口为InitOverworldBgs、ResumeMap、ReloadObjects、TrackPlayer、InitView及DefaultWarpExit。Bag继续共享资源Town Map真实Open／Task／Close及余下注册道具screen；Core补全15天气与同份Sprite／rawOAM／affine资源组合；Loader继续经验、升级、学招及Summary返回。Full110两原Finished时序失败保留，本轮无新fullApp或Native／Web运行验收。近期主要补原作机制、菜单／战斗返回地图和资源一致性，新可玩剧情推进较少。无提交／合并／部署，完整复刻目标active。证据 assets/recreation-navel-rock/progress-026.json。


### 2026-10-17 — progress027：天气／精灵／扫描线真实组合及共享特效列表

Root将Main／Return88输出与Tile／Frame／Reset、camera delta和Weather27精确组合为117输出，真实typecheck007退出101，仍仅原六个实际回场callee缺失，没有新增天气／OAM资源接口错误。保留Entry和Weather各自的Sprite类型以及Main／回场和Weather各自状态；三处实际合并冲突明确保两边，准备001／002／003失败均保留，004使用真实冻结beforeimage。Root独立重核Weather234引用／7依赖／12整ROM资源的只读verifier实际0。

Root实际执行rawOAM组件：debug／opt各两测试全过，16原整函数19课128快照，CPU／hardware128项、32matrix及allocator／queue状态均对照；实际Game reset课未执行。新增唯一32字节场地特效列表，静态零RAM与显式Clear的FF区别、重复、满池、首项remove和FF编号均保留；四原整函数8课6736完整快照，9C及4Rust实际命令全0，八完整350272B trace相同，完整FieldEffectStart／Stop producer仍未接。

Core新Scanline checkpoint经Root重核30引用／6原文件／10整body／六6971652B原trace，原两测试断言不改，debug／release溢出检查各两课全过，覆盖9课874份完整双960buffer、GPU和DMA状态。Root再组合该唯一owner和实际ResetScreenForMapLoad资源操作为121输出；typecheck008实际101，仍仅同六缺口。清屏只清硬件PLTT1..511、保色0和两palette工作buffer，清同一物理VRAM，原raw ResetOamRange128后LoadOam保disabled，并调用真实同池Scanline Stop。该方法尚无Game执行；原IRQ／PPU、发布器、完整Game／Title主回调和天气caller未激活，不能以组件全过称完整回场。

当前13034项已声明产品选源在所有实际门禁前后不变，ROM／检查点／两用户存档保持；无新fullApp／Native／Web运行，Full110两原Finished时序失败保留。用户追问是否完成，已明确未完成、候选接入与可玩验收偏慢；后续优先实际回场／Town完整操作流程。Core继续对象／镜头／InitView，Root继续完整heap／window／ResumeMap任务及DefaultWarpExit，Loader继续经验／学招／Summary返回。无提交／合并／部署，完整主线／活动／全平台目标active。证据 assets/recreation-navel-rock/progress-027.json。


### 2026-10-17 — progress028：地图任务／ResumeMap与Town候选联合编译

新增真实ResumeMap资源调用、共用16半字任务数据的步进／时间事件及环境叫声音量接口。Town冻结292引用重核后，24单元精确delta与较新资源组合为137输出；保留所有双方追加声明，未替换其他Game修改。实际typecheck009退出101／6错；Town首次010退出101／15错。新派生修正9条Town类型／CPU OAM／VBlank所有权错误，012退出101，余6条实际资源方法仍缺；011误启动于准备失败的半成品，已留记录且不计作修正完成。

这些仍是未接入产品的候选，尚无Game操作流程或Web／Linux新验收，不能称可玩交付。当前13034项产品选源及ROM、检查点、两存档均不变；Full110两原时序失败保留。下一步接Core对象／镜头与Bag InitBgs，补默认出门、实际Main调度，再跑Town打开到返回可移动的完整课程。用户关于“还没完成”的追问已明确回答：未完成，且实际可玩推进偏慢；不以底层测试数量代替完整复刻。无提交／部署，目标active。证据 assets/recreation-navel-rock/progress-028.json。


### 2026-10-17 — progress029：Summary实际接入产品，Town联调定位真实文字缺口

战斗学招后的Summary替换／取消→原Reshow→硬件渐变退场已接入24个产品输出。隔离course002实际7通过，接入后库check123与当前产品专项test125实际0／7通过；13054项声明输入稳定，ROM、检查点与两存档不变。124观察被goal续行中止，handle缺失且进程清单无存活者、无结果，保留记录并以125实际重跑，不计假通过。保留原数值pending255的测试适配修正，未削弱原断言；仍非完整MoveEnd／剧情验收。

未入产品的地图资源联合typecheck018实际0，原六缺方法已闭合。真实Town三课006均停缺公共StopLeague清理；007接实际清理后compiler0，三课均进一步停在原CHAR_KEYPAD_ICON未实现。正在补真实图标绘制，并组合Flash保存、唯一Main战斗返回及raw Sprite发布；后续必须实际跑通菜单打开到恢复地图控制。Full110两项Finished时序失败及全App／Web／Linux和完整主线活动验收仍未闭合。无提交／部署，完整复刻目标active。证据 assets/recreation-navel-rock/progress-029.json。


### 2026-10-17 — progress030：按键图标修复落地，正常对象创建进入实际联调

CHAR_KEYPAD_ICON真实raw索引绘制修复从地图候选中精确拆到当前产品打印器，未带入未完成的场地API。course009仅该文件派生实际2通过，接入后产品库check126实际0；13062项声明输入稳定，ROM、检查点、两存档不变。地图联合type020及TM修正后type023实际0；中间缺文件与三处真实API错误均保留并在新派生修正。

Town实际course008编译0但四课均停在Object0/Sprite0缺真实CPU生产；已补普通Init/Spawn上游创建链，和真实Gym／Badge脚本课程组成Root011候选197源。course010在编译warning后进程143终止，无build-finished／测试结果，保留观察不算通过；随后改用原idleFace Finished而非不可能heldNone的回场观察契约再重跑。旧两测试原断言未改、实际失败保留；新原脚本／物理按键课程用于验证原作契约，不为旧即时notice或未lock裸队列造生产旁路。

按用户既有授权只清理20个已终止Root临时源目录，源码／证据及C参考／浏览器保留。完整TM成功／替换PSA、Surf多实例真实发布、整条Main／UI／地图加载、完整主线活动与全平台验收继续required。无新全App或Web／Linux运行验收，无提交／部署，完整复刻目标active。证据 assets/recreation-navel-rock/progress-030.json。


### 2026-10-17 — progress031：地图四流程与真实门卫通过，TM／影子缺口继续实跑

Root016 course014 实际编译0、地图打开／B关闭1通过；同一二进制又实际通过地点预览、
关闭后走路读原告示再移动、区域切换三课，共四条完整流程。普通 Game.draw 两张240×160
画面已目视，地图和返回Pallet场景无可见缺块／菜单残留；这不是Web或Linux窗口验收。
正常对象4课、合法NULL子精灵parent输出1课、Seek原即时图像请求2课、原坐标脚本3课、
TM拒绝／已知／选蛋取消3课及Route22徽章门卫完整原剧情1课实际通过。原VRAM零值问题由
真正Seek上传请求闭合，未放宽原两回调断言。常青道馆文字已进原native打印器，原跳跃
继续明确失败于Sprite60 Shadow缺真实CPU／tile producer，保留原动作和失败。

course013只有Root截图helper缺mut编译失败，三处测试引用修正后014通过；一次区域切换
filter拼错选0课明确不计，通过004精确名称实际重跑1通过。TM成功／PSA26-unit与较新
Root016精确组合204输出，015实际compiler2、016实际compiler1，均保留无测试执行；
新Root019复用现有nested frame-assets唯一owner，course017实际Cargo／六成功课运行中，
本快照不预报结果。精确B取消Zoom读Free后未覆盖RAM的原可达边界仍需真实rawHeap闭合，
不保活typedWork或强行Destroy子任务。Graphics setter／Surf及Shadow独立候选继续组合。

本轮未改产品选源13062项，既有Summary／Reshow和keypad保持；完成的门禁保护ROM、
检查点、两用户存档不变。新结果为候选实际流程证据，非完整主线／活动／全平台完成。
无新全App／Web／Linux验收，无提交／部署，完整目标active。证据
`assets/recreation-navel-rock/progress-031.json`。


### 2026-10-17 — progress032：TM六完整成功流程实际通过，场景专项失败保留

Root019 course017 实际编译0／六条TM学习、替换及取消流程全通过，测试389.13秒，
含编译513.87秒。覆盖濒死队员无HP限制、普通学习、B跳动画后真实学会提示／fanfare、
HM数量保留、替换时B返回、Summary取消后停止保原payload、选择一招替换并只清该招PP
提升及只扣对应TM。真实saved callback、8005／RESULT和原TM滚动位置均保留断言。

同二进制复查TM拒绝三课全过；Scene两专项仅一过一败，原“global DMA lane consumed
live request queue”断言失败保留，正对照原队列与实际VRAM判断，未用强clear掩盖。
Root020精确合graphics setter／多实例Surf及原B取消RAM诊断，021再合Shadow三源，
022再合真实scoped byteheap七源，均精确三方0冲突。最新208输出／合并11Rust解析全0，
尚未实际编译／Game执行；下一轮必须先跑旧取消边界真实失败，再跑真实heap修复与Party
复用地址的完整物理课。Dust原落地链与两旧badge／release夹具契约复核继续进行。

产品声明输入仍13062，本轮产品未改；所有已完成门禁的ROM／检查点／两存档保持。
无运行中的Root构建／游戏进程，无新全App或Web／Linux验收，无提交／部署。
完整主线／活动／全平台目标active。证据 `assets/recreation-navel-rock/progress-032.json`。


### 2026-10-17 — progress033：取消真实故障修复、道馆跳跃落地通过，全App实跑中

Root021 course018实际编译0，原B取消时机真实复现“Zoom子任务读取已释放Scene Work”
失败；同binary graphics4／StopSurf1／Surf4／Shadow2共11通过。原Gym剧情随后真实走到
(36,13)落地，进一步停缺Dust，保留该失败。Root025精确合真实heap、道具Icon两个短时
分配、原DMA观察时点、旧契约夹具及Dust三源；course019实际编译0／原取消课1通过。
同binary追加9过1败：完整SELECT→取消→原RAM读→Party地址复用与352B覆写、Item leaf、
Scene完整动画与真实VRAM、B后liveCPU、Dust两课、原门卫／Gym两课及原名release均通过。

原名badge课仍失败在已解锁后实际进门，真实OnTransition门变量1已验证；生产只创建旧
WarpAnim，nativeMain缺原Task_DoorWarp／CB2_LoadMap推进。Core补真实active warp及
独立LoadMapInStepsLocal，不能拿ReturnToFieldLocal替代OnTransition／OnWarp。
Root接ordinaryUI独立002，TM补完整Surf caller／ShowMon，Town补SaveFailed实际screen。
Main UI／SaveFlash及FontColor尚缺的上游仍列required，未宣称完整资源／剧情闭合。

现同compiled binary正在无filter全App，32MiB stack，三个默认save位置均先断开symlink
改成临时副本。此快照已有1319项通过和8项debug时序失败，非最终统计；
具体live session83689／PID及输入范围见progress033，结束前不预报全量通过。
产品声明输入13062未改，已完成门禁的ROM／检查点／两用户存档保持；无提交／部署，
完整主线／活动／全平台目标active。证据 `assets/recreation-navel-rock/progress-033.json`。
