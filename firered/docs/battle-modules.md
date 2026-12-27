# 战斗代码模块

全局职责与依赖规则见 [游戏模块设计](ARCHITECTURE.md)。本文只维护当前战斗
代码导航与边界，不记录每轮回归流水账。

`crates/firered-app/src/battle.rs` 和 `double_battle.rs` 是兼容入口：保留原有类型、函数导出和既有原生脚本模块的路径。实现位于对应的 `battle/`、`double_battle/` 目录。调用方继续使用 `crate::battle::Battle`、`crate::battle::StartMenu`、`crate::double_battle::DoubleBattle` 等原有路径。

本文记录当前职责与原作行为边界；结构迁移须保留控制器、随机数、输入、存档和绘制时序，行为修正另按原作验证。

## 单打与共用界面

以下文件均相对于 `crates/firered-app/src/battle/`。

| 职责 | 文件 |
| --- | --- |
| 战斗状态、事件、构造 | `state.rs`、`setup.rs` |
| 跨单打／双打／教学演示保留的行动与顺序数组 | `turn_actions.rs`；场地入场与返回桥移交所有权 |
| 每帧更新、回合编排、文本步骤 | `update.rs`、`turn.rs`、`script_steps.rs`、`messages.rs` |
| 招式选择、行动限制、伤害与效果 | `move_selection.rs`、`mobility.rs`、`combat_math.rs`、`strike.rs`、`move_effects.rs`、`hit_effects.rs` |
| HP、濒死、替身等控制器推进 | `hit_controller.rs` |
| 单打连续攻击的逐击返回、命中次数、围攻队伍和最终收尾 | `multi_hit.rs`、`multi_hit/beat_up.rs` |
| 单打主异常状态指令、三重攻击选取与状态演出交接 | `status_effect.rs`、`replacement/status.rs` |
| 单打哈欠到期的睡眠准入和状态脚本 | `yawn.rs`；准入规则在 data 的 `battle/yawn.rs` |
| 单打受击特性准入、接触反伤与状态／迷人／变色子调用 | `move_end/contact.rs`、`replacement/contact.rs`；准入规则在 data 的 `abilities/contact.rs` |
| 单打直接异常招式的前置脚本、文字和招式动画 | `present/direct_status.rs`、`present/move_animation.rs`，复用 `present.rs` 的控制器宿主 |
| 单打吼叫／吹飞的前置脚本、目标替补和行动取消 | `present/roar.rs`、`forced_switch.rs`，选择规则在 data 的 `battle/forced_switch.rs` |
| 单打招式历史、跨行动寄存器、状态免疫、道具恢复与转移规则 | `move_end.rs`、`move_end/{registers,immunity,synchronize,items,attacker_item,item_transfer}.rs` |
| 鹦鹉学舌的原生文字、等待与调用 | `present/mirror.rs`，复用 `present.rs` 的控制器宿主 |
| AI 评分、可行性、行动选择、训练家道具 | `ai_moves.rs`、`ai_viability.rs`、`ai_actions.rs`、`trainer_items.rs` |
| 特性、天气、回合末、延迟攻击 | `entry_abilities.rs`、`weather.rs`、`weather/{forms,flow,pictures}.rs`、`end_turn.rs`、`future_attack.rs` |
| 换人、经验、胜负 | `switching.rs`、`experience.rs`、`outcome.rs` |
| 单打与双打的出手速度 | data 的 `battle::strike_order_speed` 依次计算天气特性、速度等级、枯叶道馆徽章、强制锻炼器、麻痹。对战入口决定徽章是否适用，回合控制器处理招式优先度、先制之爪与同速抽签 |
| 聚宝功与捡拾 | data 的 `battle::rewards::BattleMoney` 管基础奖金与聚宝功。普通训练家胜利时，战斗脚本先记基础奖金并打印完整金额，再结算聚宝功，最后按原队伍槽位执行捡拾。单双打的场地战斗桥在对应脚本运行的当帧更新钱包，余额封顶 999999 |
| 单打收球、资料回复、出球、撒菱入场及尾部控制器 | `replacement.rs`、`replacement/{host,scene,text,entry,continuation,decision,move_end,immunity,status,items,item_transfer}.rs` |
| 逃跑准入、选定行动、拒绝提示与结尾 | `run.rs`、`turn.rs`、`replacement/escape.rs`；教学战制止提示在 `replacement/escape/oak.rs`，判定在 data 的 `battle/escape.rs` |
| 战斗队伍菜单、接棒的行动交接 | `party.rs`、`party/input.rs`、`baton_pass.rs` |
| 道具使用、捕获、教学战斗 | `items.rs`、`capture.rs`、`tutorial.rs` |
| 非联机单打开场：普通／训练家之塔训练家与普通／传奇／Safari／游走／未识别幽灵野战 | `opening.rs`；复用 `battle_sendout` 的资源、人物／野生宝可梦滑入、球栏、收出球与文字控制器 |
| 野生携带道具初始化 | `opening.rs`；data 的 `battle/wild_held_item.rs` 负责战斗类型门禁、抽样和槽位选择，物种数据由 `SpeciesData.wild_held_items` 提供 |
| 入场、招式动画、整场绘制、血条、绘图工具、音效 | `sendout.rs`、`battle_bridge.rs`、`reshow_bridge.rs`、`animation.rs`、`animation_render.rs`、`render.rs`、`gba_battle_view.rs`、`healthbox.rs`、`drawing.rs`、`audio.rs` |
| 原生行动选择、PP 与状态 PP 结算 | `native_action.rs`、`native_pp.rs`、`status_pp.rs`、`single_flow.rs` |
| 开始菜单、设置、摘要、训练家卡与图鉴页面 | 已迁入 `../ui/{field_menu,field_menu_input,field_menu_render,options,summary,trainer_card,pokedex_list,pokedex_pages}.rs`；`battle` 保留兼容重导出 |
| 战斗背包、窗口和图鉴捕获登记 | `bag.rs`、`windows.rs`、`pokedex_registration.rs` |
| 调试观察接口 | `debug.rs` |

原有 `native_action`、`native_pp`、`status_pp`、`single_flow`、`move_end`、`action_finished`、`opponent_switch`、捕获及 Present 等模块保留原有职责。新增代码应进入负责该阶段的模块，避免继续向入口文件堆积实现。

`tutorial` 的大木提示由每场战斗独立的 `first_battle_tutorial` 控制。场地入口
仅在对应的 `trainerbattle_earlyrival` 及原作 flags 条件满足时配置；开场、伤害
和能力下降提示，以及开场暗场／提示框共用此条件。`loss_multistring` 仅负责战败结算，不能用于推断
教学资格。老人捕捉演示和教学电视仍使用各自的控制器。
研究所教学战沿用独立开场，但在场地转场交棒后的 `CB2_InitBattleInternal`
边界重置共享任务池；不能把劲敌的场地移动任务带入后续战斗资源等待。

捕获命名的外层回调归 `game/caught_naming`，键盘与转存提示归 `naming_screen`。
战斗 CB1 安装命名回调时，同帧进入载入状态0，不再执行旧战斗 CB2 尾部；
命名退出即释放所有者；战斗保存待提交昵称，在下一 CB1 写入个体并继续同帧
CB2，交付留给下一条捕获命令。载入状态2／3重置旧战斗调色板控制、CPU精灵
与资源标签，状态4重置任务；返回后不再运行旧战斗精灵。

`capture/ending` 拥有成功捕获尾部的逐条命令和返回前的行动收尾。NO 的输入、
分支、`givecaughtmon`、电脑提示后的 `goto` 和 CAUGHT 写入分属各自 CB1；
Game 在交付请求出现时落入队伍／电脑，不在交付时推算战斗结果。
CAUGHT 写入后仍未结束战斗：`action_finished` 按实际攻击者逐个清理两个
选定行动，跳过对手行动、TryFinish、经验与回合末；普通捕获和 Safari 共用。
随后结束回调检查已保留的下一行动值，需要时执行 `finishturn`，再交给
`game/battle_frame` 的退出淡出。
外层 Outcome 覆盖不等待控制器；脚本命令仍读取前一回调的完成状态。
`turn_actions::Memory` 拥有原作四槽 action／battler-order 数组。场地在入场时
移交给单打、双打或教学演示，退出时接回；这段 EWRAM 不进存档。选定行动只
覆盖当前参战槽，换人、追击和 cancelallactions 在各自指令边界改写。
单打第二次 ActionFinished 读取槽2：遗留 TRY_FINISH（11）或 FINISHED（12）
直接开始退出，其他值仍执行 finishturn；OLDMAN_THROW（9）不是终止值。
这不代表其它全局寄存器、原生回合调度及硬件相位均已复刻。

`game/battle_frame` 的退出淡出继续运行精灵、打印器、调色板和共享任务，
保持 CB2 的顺序；CB1 读取上一次调色板更新的 active。淡出结束后，
`outcome::free_exit_resources` 重置 CPU 精灵并释放图像与文字窗口缓冲，
保留已发布的 OAM／VRAM／调色板，任务池不在此重置。这一回调仍运行 CB2，
下一回调才进入进化或场地返回；结算资料保留到其消费者接走。
这是现有宿主资源的生命周期，尚不等于原版全部战斗堆内存与硬件相位的复刻。

`battle/reshow_bridge` 将单打队伍与学习招式摘要的返回接入共用的 `battle_reshow::Reshow`。
普通野战与训练家战共用分步重建和硬件淡入；缺少原生开场资源时，在摘要已经
淡出到黑屏后建立当前战况的资源所有者，不重放开场。实时 HP 决定存活与血条，
血条身份来自原队伍；图像另保留变身、替身、漂浮泡泡形态及幽灵显示状态。
选择结果等画面重建和已发布的硬件淡入完成后才提交。Safari、老人和教学电视
仍使用各自入口。

`live_battle_learn` 拥有单打／双打的学招询问、取消确认、HM 拒绝提示，以及
四招已满时的替换／放弃结果脚本。
`battle_text/learning` 从提取的原作字节展开昵称与招式名；原生打印器保留分页
A/B 确认和 PAUSE 32，不再借用场地 Dialogue。脚本在 CB1 读取上一轮控制器
完成状态，选择创建、输入、拒绝分支分别推进；窗口像素与光标在 VBlank 发布。
`game/battle_learning` 负责待学队列、摘要交接、招式提交及结果完成后的恢复。
摘要返回提交招式和 PP 后仍暂停战斗脚本；Poof、忘记、And、学会／放弃依次
使用原作模板和分页确认。学会文字读取实际 SE 播放状态，控制器完成后再等
64 次脚本回调，随后按经验接收者的实时招式清理专爱锁定，才继续原经验流程。
学会音乐和文字分别推进，不等待整段音乐播放完；变身／临时复制的招式仍由
战斗资料所有者保护，不以永久队伍资料覆盖。

`game/battle_reshow_game` 接学招期间的 BattleMainCB2：单打沿用菜单返回的尾部，
双打复用 `game/double_battle_frame` 的精灵、打印器、调色板和任务更新，两者
均同步共享 RNG。确认替换后使用当前战斗的普通调色板淡出，询问窗口与场景
分别读取已发布的 BG／OBJ 系数；实际淡出完成后才释放窗口并进入摘要，
HM 拒绝重选不重复启动淡出。摘要及载入回调接管后暂停旧战斗更新；单打与
双打答案均等共用 Reshow 的资源重建和硬件淡入完成才提交。
空位直接学会、同步战斗接口的结果文字，以及非实时／进化学招的 HM 提示
仍使用旧表现路径，不能视为全部学招指令已逐帧复刻。

`battle/native_party` 将单打的出战者优先排列与对手替补队列映射回物理队伍槽，
供出球和 Reshow 控制器读取。换人同步控制器槽号，已濒死对手保留自己的资料行，
但不再属于可选替补。读取覆盖当前出战者的实时资料，不重排或写回场地队伍。

单打 `party::Menu` 拥有每次 ChoosePokemon 的用途、受困快照、只读队伍视图、
光标、操作／拒绝窗口、摘要访问与返回响应。普通换人提供 SHIFT／SUMMARY／
CANCEL；只有一名成员或选中蛋时只提供 SUMMARY／CANCEL；接棒和濒死补位
使用不可取消的 SEND OUT。实时 HP、状态、携带物和永久 PP 覆盖到菜单副本，
摘要不改写场地队伍或招式顺序。`party_menu/battle_summary` 管摘要的加载、
翻页、招式详情、成员切换及资源交接；双打摘要暂由原 `required_party` 管理。
进入队伍保留战斗画面直到淡出结束，关闭后等 Reshow 和硬件淡入完成才响应；
普通选择进入既有换人行动，濒死补位与接棒返回各自的脚本位置。
训练家 SHIFT 的可选队伍同样使用 SHIFT／SUMMARY／CANCEL，但接受或取消都
返回现有濒死脚本，不创建换人行动。对手的下一成员在提问前选定，玩家先收出球，
完成入场效果后才发送对手。SET、联机、双打、Battle Tower、玩家濒死及原作
无法换人的条件跳过此询问；Trainer Tower 与 Battle Tower 使用不同标记。
`decision` 用原生分页文字和共用 YES/NO，`continuation` 管门禁与原脚本返回。
撒菱击倒可选换入者时放弃该返回段，进入必选补位，不重复旧的换人提问。
`PLAYER_FAINTED` 由真实濒死设置，仅在指定补位时点且双方存活时清除，不被
招式快照覆盖。经验参与者逐个对手重置；护符金币在入场道具阶段独立记住奖金
加倍，后续换人、参与者重置和丢失道具都不撤销该效果。
`baton_pass` 从实际招式执行进入：行动取消、文字与 PP、替补资格、招式动画、
必选队伍、换入及原行动尾部。不创建新的回合，也不触发普通换人的追击插入。

`present/roar` 按原顺序处理文字／PP、吸盘、扎根、无需随机数的命中检查、
普通命中及强制换人选择。`present/accuracy` 仅共享哈欠和吼叫的 NO_ACC_CALC
指令，不合并两者的失败脚本。`forced_switch` 将目标方的队伍映射回物理槽；
data 先检查有效成员数，再按等级判定，并从原始六槽拒绝重抽；双打的既有
Roar 和直接换人适配器也共用该选择／抽样规则，保留各自的队伍与控制器。选择发生在动画
之前，资料安装仍等收球及 GetMonData 应答。替身不阻止换人，动画关闭保留 pause32。
`replacement` 的 ForcedSwitch 不显示离场／普通入场文字、队伍球栏或换人选择；
出球后打印原生340号文字，再进入撒菱与入场特性。完成入场后取消目标在本回合
尚未执行的旧选择，下回合恢复；撒菱致死交给既有濒死返回所有者。
ForcedExit 执行目标离场特性和收球后写入野战 outcome5，以 FinishAction 结束，
不执行 MoveEnd。兼容同步规划共用选择、安装与撒菱规则，仍即时提交，不能视为
实时脚本的帧验证。当前不覆盖联机／multi；累计菜单排列仍属既有待办。

单打 `replacement` 暂停当前脚本，普通换人、接棒及濒死补位共用实际收球／出球
控制器。离场文字在追击之前，离场特性在追击返回之后；接棒保留原招式行动，
濒死补位不执行收球或自然回复。`host` 管命令应答，选定物理槽的资料由控制器
复制，下一次脚本推进才安装；菜单返回或发送命令本身都不提前更换成员。
`scene` 接用当前 Reshow／战斗资源，刷新实际图像、血条、替身与可见性；
不重置仍有回调的任务，不重放开场。`text` 按原作对方 HP 阈值选择离场／入场
文字，通过原生打印器等待完成。关闭招式动画仍执行普通收球与出球。
Game 与独立调用共用 CB1／控制器／CB2 顺序，绘制只读；出球回调与任务完成后
返回原脚本。`entry` 拥有撒菱的血条、HP 数据、文字及濒死子调用：实际血条
控制器完成后才写入 HP，原生文字打印结束再计满 waitmessage64；继承替身
不挡撒菱，濒死时先还原真实图像，再等待下滑／擦除、状态清除与确认文字。
撒菱击倒对手的经验在入场脚本内发放，早于原行动尾部且不会由 TryFinish 重复
发放。`continuation` 在撒菱濒死后放弃原换人／接棒尾部，完成 MoveEnd 后接管
必选补位；连续濒死复用同一返回所有者，不提前 End2，也不丢弃后续选定行动。
强制补位存活并完成入场效果后，cancelallactions 取消本回合剩余选择，再返回
TryFinish；若原本已在 TryFinish 内，则保留原终止记录。该取消标记只在新回合
准入时重置。双方补位与队伍败北检查复用 `single_flow` 的同一规则。
野战玩家濒死且仍有可用成员时，`decision` 先通过原生打印器询问是否继续。
YES/NO 使用共用 `windows::draw_battle_yes_no_choice`，打印及创建帧不消费选择；
Up/Down 各自处理，B 优先于 A。继续时才打开必选队伍；拒绝时直接调用
`TryRunFromBattle`，不经过普通 RUN 的陷阱准入。失败文字的原生翻页确认结束后
才选人；成功则跳过剩余选定行动与回合末，结束当前票据并交还场地。
连续撒菱濒死重复同一提问。data 的 `escape` 拥有烟雾球／逃跑特性／未揭示幽灵
优先级及速度公式，保留 u8 阈值与 runTries 溢出；普通 RUN 在自己的准入后也
调用它。速度较快仍增加尝试计数但不取 RNG，其余保证逃跑的分支两者都跳过。
普通换人的尾部接入原作免疫扫描与 Mirror15。`move_end/immunity` 按战斗位扫描
八种状态免疫特性，无 HP／缺席过滤；`replacement/immunity` 逐次交付状态数据、
原生文字、waitmessage64 和状态图标。每个子调用返回后从战斗位 0 重扫，不改
攻击者／目标。图标只写状态区域，等待音效及下一帧控制器回调后再返回。
接棒和撒菱濒死也在原行动返回前复用此扫描；对手撒菱经验先于扫描。
普通招式在 `FinishChosenAction` 接入同一个 case 4 子调用，等待完成后才提交
Choice 和道具检查；同一 Pass 只进入一次，end2-only 脚本跳过，无效果时不
额外开启控制器或延迟一帧。同步规划复用同一套免疫规则，不另保留仅清混乱的分支。
普通换人的 `SingleSwitchTail` 在入场返回后排入尾部，`EndSingleSwitch` 执行到
实际末尾才发出 End2，不能在排入子调用时提前结束选定行动。
`move_end/items` 管 ITEMEFFECT_MOVE_END 的恢复类果实与香草规则，没有 HP／缺席
过滤，也不改变攻击者／目标；`replacement/items` 管状态数据应答、共用招式
动画控制器、原生打印与 waitmessage64、状态图标及道具移除。动画关闭时保留
原作 pause32，每个道具子调用返回后从位 0 重扫。状态图标及物理队伍道具行
各自在相应命令完成时更新。普通招式收尾、成功接棒与撒菱濒死调用这轮检查；普通存活换人
只执行免疫与 Mirror15，不误用道具扫描或回合末的 HP／PP 果实规则。
`move_end/attacker_item` 读取实际攻击者、目标和行动伤害记录，处理普通单次命中及
换入后 Current=NONE 的王者之证／贝壳之铃检查；`replacement/items` 的回复分支依次
执行共用动画、文字／wait64、血条、DataHP，不消耗贝壳之铃。血条完成前
战斗 HP 和物理队伍 HP 不提前改变。王者之证先取随机数再检查招式标志。
拦截换人的追击跳过原作 MoveEnd 3..6 区间之外的愤怒、解冻及攻击者道具检查；
区间内的免疫扫描在回到收球流程前完成，保留追击的实际攻击者／目标。
`status_effect` 拥有 SetMoveEffect 的六种主异常及三重攻击分支，成功命令写入
`move_end/registers` 的保存效果及 bit13/14。附加异常先取概率，再检查鳞粉等门禁；
三重攻击拒绝已有状态后才选烧伤／冰冻／麻痹，神秘守护在递归施加时检查。
晴天且天气有效时不冰冻；喧闹阻止非隔音目标睡眠；睡眠／冰冻取消蓄力等连续行动。
毒牙记录剧毒，打雷／火焰踢／毒尾保留各自附加状态；秘密之力的长草睡眠仍执行
概率指令，不能把内部效果别名缺少静态脚本元数据视为必定生效。
`move_end/synchronize` 只负责 case2／case5 准入与反弹类型转换，再调用同一状态
指令，不能从当前异常反推保存效果。普通命中在接触效果前执行目标侧检查，免疫之后执行
攻击者侧检查；纯状态招式、追击区间与 Current=NONE 尾部保留各自入口。
剧毒反弹为普通中毒，反弹成功重新置位，后续检查及 ActionFinished 按原作清除。
替身只阻止攻击者侧向目标反弹，神秘守护／鳞粉不阻止能力来源的主效果；HP、
已有状态、属性和免疫特性仍按 SetMoveEffect 的顺序判定。
`present/direct_status` 拥有催眠、普通毒、剧毒、烧伤、麻痹及哈欠的前置脚本，各自保留
特性／替身／已有状态／属性在命中之前的检查顺序。麻痹的 typecalc 保留识破和
免疫，不给威力为零的招式添加效果倍率或神奇守护阻止；伤害寄存器按有符号数
逐项截断。命中返回处先处理引火，再检查神秘守护。
神秘守护走 end2，其他失败仍运行 MoveEnd；文字使用原生编号与 pause32/64。
哈欠用独立的脚本类型，不冒充 SetMoveEffect 的睡眠效果。它按原序检查干劲／
不眠、替身、神秘守护、无需命中随机数的锁定／半无敌／守住、喧闹和已有状态／
哈欠；替身检查保留目标 HP 门禁。成功先设置两轮倒计时，再播放招式动画、
原生施放者／目标文字和 wait64。锁定可越过守住的后续检查，但不清除取消器
已写入的 MISSED；此时仍困倦，招式动画按 NO_EFFECT 暂停。神秘守护 end2
与普通失败 MoveEnd 保留不同返回，魔法反射沿用原攻击者的 PP 账单。
`present/move_animation` 共用 Conversion2、直接异常和吼叫／吹飞的音效等待、替身切换、
主动画和回调尾部。招式动画返回后，直接异常才调用同一 SetMoveEffect，再交给
状态子调用；毒／麻痹的空 resultmessage 不额外等待 64 帧。规划接口共用这些规则。
`replacement/status` 共用交付直接异常、命中附加异常、反弹和哈欠到期的状态数据、
实际 Status_* 动画、原生文字／0xFA 滚动、wait64 与图标应答。打印命令由实际
攻击者的控制器接收，状态数据和图标仍交给效果目标。图标保持旧状态直到图标命令；
动画禁用、替身和半无敌跳过动画，播放时等待音效门禁。免疫拒绝使用 pause32
与原生拒绝文字。Bounce 的释放阶段也共用主异常指令和这条状态子调用，概率
只取一次，准备阶段不施加麻痹。自定义直接冰冻和旧同步规划仍有兼容表现路径。
`yawn` 在回合末倒计时到零时重新检查已有状态、不眠／干劲和喧闹／隔音，成功
后先取消连续行动，再取一次 2～5 回合的睡眠随机数。已生效的哈欠不被后来的
替身或神秘守护阻止。状态子调用在图标应答后执行 makevisible，再返回原回合末
表；随后才进入恢复树果等后续槽位。最初施放由 `present/direct_status` 拥有，
倒计时到期由 `yawn` 拥有；两者不重复执行状态准入或播放同一动画。
`move_end/contact` 在目标同步之后按原生伤害记录、结果位和实际攻击者检查
ON_DAMAGE，每击只准入一次。变色写入两个属性槽；静电、毒刺、火焰之躯、
孢子先设置特性来源，再进入共享 SetMoveEffect 与状态控制器，因此保留免疫、
神秘守护例外、同步和树果的原顺序。`replacement/contact` 持有变色的文字等待、
粗糙皮肤的血条→DataHP→文字→濒死，以及迷人之躯的动画→文字返回。
攻击者自己的替身不挡这些效果，状态动画仍遵守替身／动画关闭门禁。
旧同步规划的接触提示与双打入口尚未迁入这些实时子调用。
`multi_hit` 持有单打二至五次攻击、固定二次、双针和三连踢的一次选定行动。
每击复用现有伤害准备、招式动画、命中、血条和 DataHP，再等待 MoveEnd 的
免疫、同步、道具及历史完成，之后才计算下一击；不会预先扣完全部 HP。
命中循环保留特殊伤害记录和气势头带激活位，命中检查通过后清理逐击标记。
忍耐停止循环，接触致眠阻止下一击，但所选招式为梦话时保留原作例外。
最后才显示次数、调用一次附加效果并处理目标濒死，随后按普通连续攻击或
三连踢各自的 MoveEnd 范围返回。双针复用主异常状态子调用；贝壳之铃的动画、
文字和 HP 控制器在下一击前完成。次数概率复用 data 的 `MultiHitSpec`。
单打围攻在 `multi_hit/beat_up` 中读取出手方队伍的原槽号、原物种与当前异常状态，每击完成血条和招式收尾后才选下一位。伤害公式与双打共用 `firered_data::battle::beat_up_damage`。
`replacement/move_end` 在免疫扫描前按保留的特殊伤害／动态类型处理解冻，等待
真实状态数据、文字／wait64 和图标应答；道具之后执行攻击者／目标可见性命令。
可见性控制器只操作仍在场的精灵，不重新创建濒死精灵或改写已复用的 OBJ。
Choice 和历史共用 `move_end` 的规则，读取换入后的实际寄存器及 Current=NONE，
不恢复旧 Pass 的攻击者／目标。成功接棒在这些子调用返回后标记 Pass 已结算，
避免正常返回重复写历史。SpecialStatus 保留原作的精灵恢复标记。
`firered_data::battle::DamageModifiers` 供单双打和替补伤害估算共用。攻击、防御、特攻和特防按原作顺序应用徽章、携带道具和特性，每一步单独取整，再计算能力等级与基础伤害。正电和负电读取当前战斗槽中的互补特性。

单打的 `move_end/item_transfer` 和双打的 `held_items/transfer` 管理戏法／小偷／渴望的 changedItems，以及拍落的物理
队伍槽记录。转移时先更新双方队伍记录，小偷取得的道具暂存到招式收尾。
MoveEnd 的 Choice 检查完成后才安装 changedItems，再扫描恢复道具及攻击者道具，
这些子调用返回后才提交历史和 ActionFinished。新得到的讲究头带不锁定本次招式，
新得到的树果与贝壳之铃可以在同一次招式的后续阶段发动。
`replacement/item_transfer` 共用实际控制器、动画与打印器；戏法双向交换的结果
保留原生 FB 分页和 wait64。拍落不写道具数据，换回同一物理槽仍禁止携带效果，
战后保留原队伍道具；转移和消耗的真实数据包则覆盖该队伍记录。
队伍窗口和经验分配读取这份永久道具记录；拍落不取消幸运蛋的经验加成。
单打胜利后的捡拾同样读取永久道具和原本的特性。换人后的出战顺序、战斗中交换的
特性各有自己的记录。双打结算沿用原队伍索引，将收获写回对应队员。
普通招式与连续攻击共用可返回调用方的 MoveEnd 子调用分发；连续攻击不会在
每击之间执行 ActionFinished。部分入场特性的控制器仍待补齐。
单打 HandleFaintedMon 的训练家 SHIFT 提问及 Battle Style 的场地／存档交接已接入。
`replacement/escape` 按实际攻击者的 fleeType 选择普通／烟雾球／逃跑特性结尾。
普通 RUN 设置玩家为攻击者；濒死提问 NO 只写玩家的逃跑方式，保留原攻击者。
三条原文字保留 SE_FLEE、FB 确认、waitmessage64 和 end2，之后沿用场地桥的
fast palette fade／音乐淡出。 普通 RUN 的操作菜单保留到 PrintString 切换
BG0_Y，再显示逃跑文字；动画期间不出现额外的翻页箭头。动画关闭仍走原 pause32／return，半无敌与替身
继续由脚本／控制器门禁处理。逃跑特性不播放烟雾球动画，烟雾球不消耗道具。
`battle_sendout/smoke_escape` 执行导入的 General_SmokeballEscape：原烟雾图块、
四套仿射表、十个独立精灵，以及 AttackerFadeToInvisible 的实际任务／BLDALPHA。
`battle_sendout/safari_monbg` 共用 BG1／BG2 的真实图片、调色板和延迟清理；
BG2 DMA 保留动画图块缓冲区的源偏移。General 动画的攻击者／目标由
`State::animation_battlers` 保存，与逐帧轮询改写的 active 控制器游标分开。
`run` 拥有菜单准入和 HandleAction_Run。通过准入后，`turn` 的共享规划先确定
对手行动，再排入玩家 RUN、冻结的对手选择和回合末；不按逃跑结果重新选招。
RUN 跳过速度排序与双方 Focus Punch 准备，按选定招式清 Rage。RUN marker 由
选择阶段写入，跨 MoveEnd 与 ActionFinished 保留，直至整场战斗清理。
成功截断剩余选择和残余；失败清 Fury Cutter／Destiny Bond／Grudge，并通过
`replacement/escape` 打印原 274 号文字、FB 确认、wait64、end2，等 TryFinish
和 ActionFinished 返回后才进入现有敌方招式准入、濒死补位及回合末所有者。
陷阱与训练家拒绝使用原生 226／33／225 号分页文字，确认后直接返回选择菜单，
不创建选定行动、不尝试逃跑、不消耗回合。研究所首战的 227 号空串交给
`escape/oak`：共用实际调色板、FONT_MALE 打印器和 B_WIN_OAK_OLD_MAN 的
BG 图块／DMA，暗场后等待 A/B，再恢复场景；重复 RUN 会重复提示，不占用
伤害／能力下降教学的已显示标记。绘制仅读取发布后的窗口和调色板。
敌方 RUN 在执行时重查束缚／逃脱禁止，失败的 357 号文字与成功的 224 号
文字均为普通 EOS，随后 wait64，无额外 A/B 确认。失败返回 TryFinish；成功
取消剩余行动和回合末，保留物理队伍昵称，经共用淡出返回场地。
`firered-data::enigma_berry` 持有 52 字节 GBA Enigma Berry 布局、校验和及 66 种携带效果映射；存档与场地 special 绑定玩家侧自定义果名、携带效果与参数，敌方持有的 `ENIGMA_BERRY` 不继承玩家存档配置，戏法／小偷／渴望保留转移限制，拍落按常规携带物失效并战后保留。
不得将上述必选补位及尾部控制器视为整段原作流程已逐帧等价。

单打 `move_end/registers` 保留 Chosen、Target、Result、Fainted、Damage、动态类型
及 SpecialStatus 的首次／物理／特殊伤害与来源；它们独立于一次
MoveEnd pass 和选定行动票据。普通换人的 Mirror15 读取实际攻击者和这些寄存器；
ActionFinished 清理原作整组 hit marker，不能让 OBEYS 泄漏到后续换人。
实际攻击在 DataHP 边界记录伤害，区分过量伤害、保留 1 HP 和替身实际损失；
撒菱、反作用力等被动伤害不覆盖 SpecialStatus。伤害记录保留到 ActionFinished，
NothingIsFainted 不清除；伤害型招式、接棒和换人复用这些字段。其他专用 HP
脚本仍需逐个核对生产者，不能据这些接线视为已建立完整寄存器协议。
常规招式的 MoveEnd 按结果／服从／濒死／缺席标记写入来招历史，记录的是 Chosen，
不把复制招式的 Current 当成来招。换人和濒死清理全部 last 单元及离场位的
来源行／列。单双打复用 data 的 `battle/mirror_move::History<2/4>`，保留来源顺序、
重复招式和单一候选时仍消耗 RNG 的规则。
`present/mirror` 在原生打印完成并暂停 64 帧后才选招；成功返回原行动的调用链，
由被调用招式扣当前物理格的 PP，失败仅扣一次且不受 Pressure 影响。常规对手
自我强化和失败攻击不会覆盖此前的有效来招。独立规则入口也使用同一历史库。

单打 `weather/forms` 拥有显示形态、原队伍属性及天气脚本返回状态；规则复用
data 的 `CastformDataTypeChange`。`weather/flow` 接入现有动画、原生文字控制器
与固定等待，依次处理开场、换入、天气招式、行动结束与回合末的形态变化。
开场天气按首次速度排序；换入特性在撒菱后准入，濒死成员不发动。
无变化的回合末直接继续，不为轮询增加空帧。`weather/pictures` 提供对应形态的
前后图、普通／闪光颜色和显示坐标；类型先写入，图像等动画回调提交。
`battle_sendout/stats_change` 在共享 `NativeSendout` 资源池运行 `General_StatsChange`（含 BG1 能力纹去重滚动、`BLDCNT = 0x3f42` 混合、`ST_OAM_OBJ_WINDOW` 副本生命周期及增减音效），服务单打入场威吓及能力变化控制器；天气动画仍复用独立 `MoveAnim`。

单双打各自的 `transform` 拥有复制数据、重置选择、替身收回／恢复、动画及
结果文字的返回点。`battle_picture` 缓存变身前后的图像身份：使用目标外形与
性格值、自己的闪光状态，并按原作 RGB5 白色混色 6/16。数据复制不直接换图；
`move_anim/form_change` 在马赛克中点通知换图，再发布显示快照。关闭动画选项
仍执行变身，失败分支暂停32帧；后续 Forecast 继续使用变身后的混色图像。
离场清除图像状态，队伍与存档保留原物种。双打同步规则路径的动画快照也在
同一回调换图，不重复执行规则。`move_anim/picture_anchors` 读取漂浮泡泡当前形态的
尺寸、高度和飘浮偏移；常规招式及天气等动画创建时绑定当前四槽形态。

招式演出使用同一个解释器。`move_anim/trick_bag` 负责戏法的两个道具袋落地、绕行和闪烁，
`move_anim/battler_affine` 负责双方精灵的拉伸，`move_anim/battle_palette` 按任务优先级更新颜色和背景上的精灵副本。

## 双打

以下文件均相对于 `crates/firered-app/src/double_battle/`。

| 职责 | 文件 |
| --- | --- |
| 状态、单个出战成员、构造和入场 | `state.rs`、`battler.rs`、`setup.rs` |
| Game 非联机训练家双打开场、文字与控制器交接 | `opening.rs`；共用 `battle_sendout/{initialization,intro_background,trainer_intro,party_summary,controllers}` 与 `battle_text/double_intro` |
| 行动选择、目标选择、回合和招式执行 | `selection.rs`、`targeting.rs`、`turn.rs`、`execution.rs` |
| 跨脚本的攻击标志、结果、伤害记录及清理边界 | `script_state.rs`；`use_move` 与 `action_finished` 在原命令边界写入 |
| 行动限制、命中、效果、伤害与后续效果 | `mobility.rs`、`accuracy.rs`、`effects.rs`、`strike.rs`、`hit_effects.rs` |
| HP 和招式结算控制器、气合拳预备 | `hit_controller.rs`（含受击愤怒先于同步／接触反伤的实时阶段）、`focus_punch.rs` |
| AI、训练家道具、玩家道具、特性 | `ai.rs`、`trainer_items.rs`、`items.rs`、`entry_abilities.rs`、`entry_effects.rs` |
| 入场携带物、道具规则、招式结束扫描及实时提示 | `held_items.rs`、`held_items/{flow,move_end,normal}.rs` |
| 天气、阴晴不定扫描、形态动画与图片 | `weather.rs`、`weather/{flow,pictures}.rs` |
| 换人、强制替补界面、经验、回合末、胜负 | `switching.rs`、`forced_switch.rs`、`replacement.rs`、`replacement/{host,scene,party,reshow,entry,ordinary,baton_pass,move_animation,finish}.rs`、`required_party.rs`、`experience.rs`、`end_turn.rs`、`end_turn/flow.rs`、`outcome.rs` |
| 双打群攻目标与伤害、连续技、队伍／全场招式 | `present/group.rs`、`present/group/{damage,series,status,field}.rs`，通过 `hit_controller.rs` 返回 |
| 普通换人中的追打拦截、伤害命令与动画 | `replacement/pursuit.rs`、`replacement/pursuit/{damage,animation}.rs` |
| 命中濒死中的怨恨／同命子调用、PP 及 HP 提交顺序 | `faint.rs`、`faint/tests.rs`；复用 `hit_controller` 的血条与濒死表现 |
| 鹦鹉学舌的来招历史、选择及脚本等待 | `mirror_move.rs`、`mirror_move/tests.rs`；`use_move` 在 MOVEEND 写入，`switching` 清理 |
| 每帧 UI、消息、入场、动画、渲染、音效 | `update.rs`、`messages.rs`、`sendout.rs`、`animation_control.rs`、`render.rs`、`audio.rs` |
| 调试观察接口 | `debug.rs` |

原有 `use_move`、`action_finished`、`opponent_switch`、`present` 模块继续承担原生脚本阶段的适配。单打 `dispatch_effect` 与双打 `execute_action_target` 分别位于 `move_effects.rs`、`effects.rs`；本次保留其分发顺序和函数体，以便单独审查后续的内部拆分。

`firered-data::battle::party` 拥有非联机双打的初始选槽、场地准入返回值与
过场等级合计规则。`setup` 按原作跳过蛋、坏蛋和濒死成员，出战、替补、参战
经验及战后回写都保留原始队伍槽号；不压缩队伍，也不制造补位成员。
场地脚本、训练家入口和训练家之塔复用同一准入规则；可战斗成员不足时拒绝
双打，不降为单打。塔的等级缩放由 data 的 `trainer_tower::party_max_level`
负责，排除蛋但计入濒死成员，与过场只累计可战斗成员的规则分开。

`opening` 接管 Game 的非联机训练家双打开场：视频准备、资源／资料加载、
背景过渡、训练家滑入、双方队伍球栏、
挑战文字、对手成对放出、玩家成对放出，再交给 `setup` 的首次入场能力／道具。
`battle_sendout/initialization` 的加载 CB2 先运行任务，再推进精灵／OAM，
之后按原作状态等待 BG DMA、启用背景、加载血条素材，逐只创建、定位和填充
血条，最后创建影子。此期间不运行战斗文字／调色板尾部，也不接受行动输入。
完成后才进入 BeginBattleIntro 和四个位置的 GetMonData 请求；控制器从当前
物理队伍槽读取并保留类型化响应，在 DrawTrainers 阶段交给实际战斗成员。
战斗空白规则状态仍由现有构造器建立，不把显示回调另造为第二套规则初始化。
`healthbox` 持有共用的分步素材加载，开场与 Reshow 使用同一实现；已完成资源
的换人交接也按原作先加载四块血条框、再加载四块 HP 条的顺序分配图块。
它借用 Game 的 FieldTasks，进入主循环后 CB1 先运行导演再按战斗位运行控制器，CB2 依次推进
精灵／OAM、原生文字、调色板和任务活链；VBlank 发布后绘制只读资源。
文字模板由 converter 提取，保留原作翻页和 PAUSE，文字控制器读取上一帧
打印器结束状态。放出完成取决于实际精灵球、闪光、血条和叫声控制器，不写入
旧 sendout 计时器的伪完成值。图鉴在原作两个开场记录点只处理出战对手。
画像标识、坐标和训练家之塔的设施职业／画像映射由原作表提取。
`battle_sendout/intro_background` 在同一任务池运行三类原作滑入任务，持有
BG3 扫描线双缓冲和窗口坐标，按任务标志放行训练家精灵，不阻塞已应答的
IntroSlide 控制器。场地入口分别提供位置地形和入场素材类型，保留训练家之塔、
馆主／冠军及特殊地图的素材覆盖；任务选型仍读取位置地形。
`backgrounds` 在 VBlank 发布滚动／扫描线，并在全局尾部发布 GPU 配置快照；
`obj_composite` 只读已发布状态，按 WIN0／WIN1 遮罩和优先级选择相邻可见层，
执行原作 RGB5 透明混合及明暗效果。文字框与过渡共用实际 BG VRAM。
原作加载与导演时序已接入共享资源；字段使用当前 Mon／战斗成员模型与玩家侧绑定的 `EnigmaBerry` 数据，尚未
实现完整 BattlePokemon 字节控制器协议。
独立 `DoubleBattle::update_ui` 规则调用保留既有开场，Game 不再使用该计时路径。

`forced_switch` 持有吼叫／吹飞的实时文字和招式动画等待。关闭战斗动画时
保留原作 32 帧暂停，不运行招式或替身切换。Game 的实时路径随后进入
`replacement`，按离场特性、收回、读取资料、安装出战成员、入场控制器及文字
推进；`switching` 持有共同的队伍写入和入场效果规则。独立规则调用仍采用同步
路径。`replacement/entry` 按血条控制器、HP 数据写入、撒菱文字、濒死叫声、
64 帧暂停、精灵回调和状态清理推进。经验与玩家选人返回后，连续替补复用同一
资源所有者；入场 HP 为零的成员不会触发入场特性。普通招式及回合末造成的
濒死也在经验和选人结束后进入这条桥：读取／安装资料、入场文字、出球控制器、
撒菱和入场特性，跳过离场特性与收回。

`replacement/ordinary` 持有普通换人的父行动：离场文字、追打子调用、
自然回复及状态控制器、普通收回、队伍球栏、选择／读取／安装新成员、入场文字、
出球、撒菱与入场特性。对手 AI 的换人缓存在收回和球栏显示控制器结束后消费，保留原队伍槽编号；
替补不会继承离场成员的行动。该模块持有普通换人的 End2 返回权，撒菱濒死、
经验、再次选人及入场子页返回前，不允许下一行动扣 PP 或完成父行动。
data `battle/party::Order` 保存非联机每侧的六槽菜单排列，双打伙伴共用；
`switching::update_party_order_on_switch` 只在各换人脚本的交换阶段更新它。
普通换人先完成收回／球栏，接棒先完成离场特性，濒死补位在选人返回后交换，
吼叫在随机选中时交换；均早于安装新成员。队伍／摘要／取消读取已有排列，
不重新排序替补，也不改变场地队伍的物理槽号。
`replacement/baton_pass` 拥有接棒的攻击文字／准入、动画、必选队伍菜单和换人
交接。动画结束后才选替补，选择确认前不安装成员或发动自然回复；对手在此
控制器阶段选择。它复用 `required_party` 的方向键／A/B 及摘要返回，不能取消
整次接棒，忽略扎根等逃脱限制。接棒动画已完成离场，原作 `returntoball` 使用
TRUE 直接移除精灵，不重复播放普通收球。资料安装传递能力等级和规定的临时状态，
出球传入保留替身参数，真实宝可梦出球完成后再恢复替身。
`replacement/move_animation` 只共享接棒与吼叫的动画资源绑定和推进，准入、
选择及父返回仍由各自模块管理。`move_anim/baton_pass` 实现精灵球、缩放及隐身
回调，不再用默认动画时长。
`replacement/scene` 保存四槽图像、调色板、精灵及血条资源；必选队伍菜单打开时
可以先持有场景，选人完成后再交给换人命令。开场与换人结束后继续保留同一
资源所有者，HP 显示模式、替身及濒死释放在原有状态交接处同步；普通行动的
兼容绘制尚未全部迁入该资源池。`replacement/party` 管打开战斗淡出、
队伍淡入／关闭、返回回调和重新入场的等待。选中成员只产生待返回的选择，
到 BattleMainCB2 且硬件淡入结束后才交给接棒或濒死补位，期间暂停战斗控制器、
文字和精灵任务。摘要仍由 `required_party` 管理，返回保留队伍光标和操作菜单。
`replacement/party/choice` 区分强制补位与普通换人的请求／返回值。普通换人在
进入菜单前保存 ChoosePokemon 的受困／特性阻止及伙伴已选槽；成员确认先检查
濒死与已出战，再检查已选槽和换人限制。普通成员提供 SHIFT／SUMMARY／CANCEL，
蛋只有 SUMMARY／CANCEL；取消整页同样等待 Reshow 和硬件淡入，返回当前成员的
POKéMON 行动光标，不提交行动。SHIFT 只在返回门禁完成后提交待执行的换人，
成员安装仍发生在原有回合顺序中。共用输入继续使用 `required_party` 的兼容名称。
特性拒绝消息保留原作 PROMPT_CLEAR，其余拒绝消息使用 PAUSE_UNTIL_PRESS；
新按键确认和打印结束分别发生在原作任务阶段。
`party_menu/input::DoubleNavigation` 持有本次队伍访问的 `lastSelectedSlot`；
`selection` 将现有 CANCEL 索引转换为原作槽号，普通换人、道具目标和必选队伍
共用此输入规则。Game 输入读取当帧 `ReadKeys` 的重复按键与 L/R 设置，按原作
处理 START、完整按键组合、空槽和左右位置记忆；操作菜单另遵循 A 优先于 B。
摘要返回重新初始化位置记忆，同时保留当前光标。`SingleNavigation` 供普通单打
和单列邮件队伍共用；多选队伍只共用方向解码，布局及确认按钮仍归各自所有者。
`replacement/reshow` 给共用的 `battle_reshow::Reshow` 提供双打资源：依原作状态
重建四个图像槽、仍存活的精灵、血条与影子，并保留替身、形态和隐身状态；
队伍与学招摘要返回复用此接口，已倒下的成员不重新分配精灵对象。
绘制读取已发布资源，不推进淡入或选人响应。
队伍页的宝可梦图标、携带物、精灵球和状态标记由
`party_menu/sprites::PartySprites` 持有。它按原作
`UpdateMonIconFrame` 的独立命令／延迟字段推进全部图标，血量决定动画表，
光标切换只改变回调和偏移，不重置动画。队伍 CB2 在输入后推进图标并构建 OAM，
VBlank 才发布位置和图片；绘制使用已发布快照。进入摘要释放图标，摘要返回重新
加载，加载回调不递归执行第一次动画。此所有者目前接入 Game 双打的普通换人、
接棒／濒死必选队伍，以及单打的普通换人、接棒与濒死队伍；场地及道具目标
队伍仍使用原有绘制时钟。
`sprites/objects` 复用 `battle_sendout` 的 64 槽精灵池、OBJ 图块分配、图片复制队列、
OAM 排序与调色板；无携带物／无异常状态的对象仍占槽但隐藏。携带物和状态标记
排在图标之前，精灵球随后，CANCEL 使用自己的背景优先级。绘制读取实际发布的
OAM 和 OBJ VRAM，不从当前光标或 Mon 重建标记。
data `party_menu/objects` 保留原图索引及 RGB555 调色板；提取器直接读取原作的
图标表，包含未知图腾全部形态、两帧和火红代欧奇希斯攻击形态。Studio 图标优先
载入同一 OBJ 内存，使用独立调色板。其他界面的 `IconDb::icon_frame_for` 保留
RGBA 接口；训练家卡／神秘礼物卡明确传原作的 FALSE 保留普通代欧奇希斯。
`party_menu/video` 持有这些战斗队伍页的 BG 显存、成员／CANCEL／操作／提示窗口和
原始调色板；复用 `battle_sendout/backgrounds` 的窗口复制队列与 BG/OBJ 合成。
光标写入 CPU 调色板及 CANCEL 地图，随 OAM 在下一次 VBlank／全局 DMA 发布；
绘制不读取当前光标重建成员框。`video/boxes` 负责原作裁剪位图、名字／等级／
性别、血量和三行血条，配色采用 CHOOSE_MON／SEND_OUT 的原作条件。`video/menus` 管理 BG2
操作菜单、标准提示和拒绝文字；共享原生打印器保留 FONT_NORMAL、文本速度、
A/B 加速及 PAUSE_UNTIL_PRESS。主任务先运行，文字任务随后运行，下一帧才观察
打印结束并恢复选人；绘制只读显存，不重新构造字符串或菜单。
摘要淡出保留操作窗口，淡出完成才释放；返回加载只显示 DoWhat，首次后续 CB2
创建操作菜单。普通调色板更新在下一次 VBlank 发布，Begin 的立即传输单独保留。
data `text_window_native` 在编译期将已有整图边框转为 GBA 图块／低半字节顺序，
队伍窗口、战斗操作框和升级窗口共用，不重复存储另一套美术资源。
场地、道具目标队伍及任意像素位置的 Studio 布局仍沿用兼容绘制，不能将
此路径视为所有队伍界面已迁移。普通换人菜单返回后释放菜单重建的战斗资源，
由现有行动／MoveAnim 绘制继续接管；整场战斗尚未统一到同一个视频资源池。
`replacement/finish` 保留普通换人、强制换人、接棒或独立濒死补位的返回阶段。
普通换人正常入场子页结束后，复用
`hit_controller` 的免疫扫描、状态数据、字幕和图标阶段，再执行独立 case 15
和 End2；这条路径不触发完整 MOVEEND 的携带物扫描。
这些入口的撒菱濒死都先完成经验，再执行 Current=NONE 条件下的收尾，
包含免疫、Choice 清理、全场携带物、攻击者道具、实际可见性控制器和历史写入，随后才进入
HandleFaintedMon。连续撒菱濒死重复这一顺序；最终补位存活按双打出口直接 End2，
不返回已放弃的正常 case 4／15。请求 BS_FAINTED 不借用 TryFinish 的全场扫描，
因此不会提前改写 Target。命令保留实际角色和旧 Chosen／OBEYS／攻击文字标志，
不构造假命中；死亡精灵已释放时，可见性控制器不会重新创建它。
吼叫／吹飞／接棒换入存活执行完整 MOVEEND 后 End；撒菱致死则放弃这条正常返回，
改走 HandleFaintedMon 的 End2。独立补位结束交回已有的 TryFinish／回合末
调用方，不重新完成一次行动票据。资源保留至这些返回阶段结束。
`script_state` 的已建模标志和 SpecialStatus 伤害记录跨 End／End2、经验与补位
保留，由 ActionFinished 清理；不能在每次脚本返回或安装成员时重新初始化。
入场将 Current 和结果位清零，但保留动态类型、真实角色、Chosen 及旧伤害记录。
王者之证在检查 Current=NONE 的招式标记之前仍可能取随机数；贝壳之铃在子脚本
开始前清首次伤害记录，HP 提交仍由子脚本拥有。该窄尾部不能用于任意招式的
通用 MOVEEND：尚未建立完整原作脚本栈及全部寄存器模型。
独立同步调用复用追打准入、伤害和队伍安装规则，但即时提交
文字与结果；Game 路径等待实际控制器。

`replacement/pursuit` 是换人父行动内部的调用，不创建新的招式行动。它保留
选定的攻击目标和物理招式槽，先检查对面右槽、再左槽；成功后把追打者未来
行动标为 TRY_FINISH，不重复扣 PP，也不覆盖旧 Chosen／OBEYS 寄存器。
`damage` 使用现有原生四槽快照及 `firered-data/opponent_switch` 的伤害／属性
算术，伤害倍率 2 在基础公式之后应用，保持两次追打之间的结果标志和气势头带
状态。`animation` 管替身切换与追打第二段动画；主流程再等待命中闪烁、血条、
数据写入、文字与濒死控制器，只执行 ON_DAMAGE_ABILITIES..CHOICE_MOVE 的
收尾范围。目标经验返回后才继续换人；目标已倒下时跳过普通收回。
同步路径使用相同规则服务；不得把这些局部对照解释为整段 ROM 逐帧等价。

`faint` 持有普通命中及追打中 `tryfaintmon` 的嵌套调用：怨恨先清战斗招式的
物理 PP 槽，再由控制器提交永久队伍 PP，随后等待原作字幕。同命等待字幕
64 帧、血条与 HP 数据，再播放攻击者和目标的濒死过程，返回原命中所有者；
经验与替补仍由外层调度。误伤队友不触发这两个效果；怨恨使用选定物理槽的
招式名，永久 PP 写入不受变身／模仿的临时招式门禁限制。同命忽略替身、
忍耐与气势头带，并保留被动伤害的 Counter／Mirror Coat 记录规则。
群攻在目标的濒死子调用返回后处理下一位置。固定连击、随机连击及三连踢则在次数和附加效果后处理濒死。围攻在每位队员的攻击后检查目标。原作命令夹具和脚本对照位于
`tests/fixtures/hit_faint`，不覆盖完整 ROM、音频或整个濒死资源系统。

`mirror_move` 拥有四槽来招记录与来源矩阵。MOVEEND 在 UPDATE_LAST_MOVES
完成角色交换后，按原作结果、服从和缺席门禁记录 Chosen；不能读取目标的
`last_move` 代替来招。换人／濒死清空全部最近来招，只清矩阵的对应行列。
选择先用自身最近来招，否则按原生 ID 顺序随机抽取来源矩阵，保留重复候选，
不按来源的存活或在场状态过滤。实时前缀等待文字与 64 帧暂停，再调用现有
目标选择和招式流程；实际命中继续拥有原行动。失败只扣所选物理槽 1 PP，
成功由被调用招式按实际目标的压迫感扣费；变身／模仿保留永久 PP 的原门禁。
原作命令和脚本夹具在 `tests/fixtures/mirror_move`；目标选择另用现有流程验证，
夹具不模拟整个 ROM 调度器。普通换人的独立 case 15 已接入；道具脚本仍待补齐。

`entry_abilities` 在入场时进入天气流程并登记威吓／复制待触发位；位属于出战成员，
濒死和换人清除，行动结束只清除本次登记标记。`entry_effects` 在经验和所有
强制替补返回后，按原作位置编号先扫描威吓、再扫描复制。每段脚本返回后重新
扫描；复制没有合格对手时保留待触发位。实时页负责暂停、逐个目标的动画和
文字等待，复用现有 `MoveAnim` 解释器；动画不是换人共享 OBJ 池的回调。
`battler` 保存临时特性修改前的队伍特性，离场数据不得永久带走复制或交换结果。

`weather` 持有入场天气、天气招式和 case6 阴晴不定扫描的返回点。形态按原作
位置编号逐个处理，前一个动画与文字返回后才修改下一个成员的属性；无关天气／
气闸只由 HP 非零的持有者压制。接棒引出的天气页可继续进入携带物页，再归还
同一 moveend。天气招式关闭动画时暂停 32 帧，开启时保留替身出场／回场；
形态变化始终执行，替身下只更新形态记录。`firered-data/castform` 保存原作
属性规则、四形态前后图和调色板；`move_anim/form_change` 持有马赛克变化回调。
显示形态与战斗属性分开提交，绘制只读取显示快照；离场还原队伍属性。

`held_items` 持有幸运金币的整场奖金标记及共用的异常／负能力恢复规则。
开场携带物在全部威吓／复制之后沿用首次速度排序；换人沿用 switchineffects
的位置。ActionFinished 的 case 6 只执行原作 NORMAL(0, TRUE)，不会扩成四槽
扫描，也不触发回血、回 PP 或低血量树果。`held_items/flow` 依次处理状态数据、
携带物动画、文字等待、状态图标与道具移除；动画关闭时保留 32 帧暂停。
接棒引出的道具页把完成权交还原招式；初始入场和行动完成使用各自的返回点。
`held_items/move_end` 在招式结束时按原作四个位置编号扫描，每段道具脚本返回后
从零重新扫描；此处不套用 NORMAL 的 HP 门禁。伤害页保留原命中控制器，其他
招式在此前文字完成后进入独立返回页。Choice 在扫描前登记，行动者和历史归属
不会被道具持有者替换；全部道具返回后才结算贝壳之铃／王者之证及招式历史。
`strike` 的附加效果在濒死／接触效果和携带物之前提交，因此蛮力、过热的能力
下降可在同一次 MOVE_END 被白色香草恢复，对方的替身不阻止自身能力变化。
双打群攻和连续攻击逐目标、逐击等待同一套道具控制器返回，再开始下一段。

`end_turn/flow` 保存本次回合末的排序和执行位置，等待当前文字或子控制器返回
后才继续下一阶段／成员，全部返回后递增回合。同步调用使用同一规则顺序。
`held_items/normal` 计划 ITEMS1 的 HP、PP、口味、能力及集气道具；哈欠后的
ITEMS2 仍只允许恢复类规则。HP 在道具动画、字幕和原作血条控制器之后写入；
剩饭不消耗。苹野果扫描永久队伍招式，受最大 PP／PP Up 限制，变身或模仿
的临时招式不被覆盖。口味树果回血后才显示口味文字并检查混乱／我行我素，
此时才取混乱时长随机数。能力树果在道具动画后变更能力，能力动画保留原作
无视 OFF、受替身控制器门禁限制的例外；星桃果按原作拒绝重抽选择能力。
`end_turn` 的未来攻击在进入 `Phase::Future` 前与 `Phase::Perish(3)` 后分别执行濒死补位检查，落地时按原作 `Cmd_accuracycheck` 修正检查命中与失败提示，不计入忍耐累积，支持替身退场及忍耐／气势头带存活判定。
天气与普通残余伤害仍沿用各阶段既有实现；玩家侧谜芝果动态效果与参数已接入；部分道具动画共享原生资源池仍待补齐。

共享 `battle_sendout/switch_in` 实现玩家／对手单槽换人的回调链，借用真实的
精灵、血条、闪光、调色板和音效所有者；不使用开场成对放出的控制器。
`replacement_scene` 接收当前两槽或四槽角色与血条的画面状态，统一进入 OBJ 合成，
保留替身、临时外观和数字 HP；已完成濒死或缺席的位置不分配精灵 OBJ，
区分已释放的精灵与暂时不可见的存活精灵。`replacement/host` 将这些回调接到 Game 的
CB1、精灵/OAM、文字、调色板、共享 FieldTasks 活链及 VBlank；桥不复制任务池。
漂浮泡泡资源保留原作四形态图像槽，使用当前形态的调色板、位置和高度；
替身图片也填充四槽，防止按非零形态取图越界。未知图腾使用原作 28 组前后图
坐标，变身后按被复制图片的性格值选择；兼容绘制仍待逐项迁移。Reshow 的
代欧奇希斯背图按原作复制火红形态帧，变身保留 DontHandleDeoxys 的例外。
`battle_sendout/healthbox` 的 HP 控制器复用 `hp_bar` 的原作 Q8 算法，写入真实
OBJ 血条或数字 HP，完成前不提交队伍 HP。`battle_sendout/faint` 负责玩家下滑、
对手逐行擦除图像和精灵/血条释放；继承的替身先换回真实宝可梦，再执行濒死。
脚本与经验规则不进入该组件。
`battle_sendout/party_summary` 拥有队伍球栏的显示／隐藏控制器、条形子精灵、
六个球、滑入／滑出任务和半透明淡出。命令从当前队伍原始槽位读取 HP／状态，
空位与蛋沿用原作处理，不压缩重排。单双打普通换人和濒死补位通过共享池接入：
玩家侧立即应答且不创建球栏；对手左槽 y=16、右槽 y=40，入场文字结束后隐藏，
与出球重叠淡出并释放实际资源。接棒与吼叫脚本没有球栏命令。
Game 双打开场也在此池创建球栏，使用原作 intro 标志和滑出淡出任务；
玩家与对手的球栏随各自放出命令退场，不再使用既有 PartyTray 绘制。
`battle_sendout/return_to_ball` 拥有 FALSE 普通收回控制器：先运行替身换回，
再执行导入的 `Special_SwitchOut*` 动画脚本、球粒子／调色板和缩小任务，等待
实际子任务和音效完成后释放精灵、矩阵、血条及影子并应答。缩小偏移按原作
基础物种坐标计算，与漂浮泡泡当前形态的精灵位置分开。TRUE 立即收回保持独立。
同一特殊动画任务也服务出球后的替身恢复。换人资源保留到父脚本返回；
天气／形态子页不会提前释放它，形态提交时同步原生图像槽及保留的真实外观。
独立 MoveAnim 子页拥有绘制时暂时让出显示，资源和返回权继续保留。
双打这条桥服务普通换人、吼叫／吹飞、接棒和普通濒死补位，含撒菱导致的连续替补；
单打收球／出球接线见上文 `battle/replacement`，其入场后脚本边界单独保留。
天气／阴晴不定、变身复制形态及白色混色已接入实时流程，动画仍复用独立
MoveAnim，尚未共用换人桥的原生资源池。
其余携带物脚本、强制选人
界面淡出重建与队伍球列表尚未全部迁入；单打能力变化动画已通过 `battle_sendout/stats_change` 接入共享原生池；
文字继续复用 `BattleLearnPage`，不能据此宣称整段脚本逐帧等价。
单打的 `battle_sendout_bridge` 持有共享资源与帧尾接线，保留独立 Battle 调用者的
开场后半段兼容入口；Game 的完整开场由 `battle/opening` 准入。
普通与 Trainer Tower 的单打训练家开场由 `battle/opening` 推进视频准备、资料回复、背景／训练家
滑入、球栏、挑战文字及双方出球。资源留在同一个 `NativeSendout` 中，继续交给
换人／队伍返回使用；初始化帧不重复执行普通 CB2 尾部。挑战文字等待新 A/B，
对手送出文字保留原生 PAUSE 60，动画依实际控制器应答推进。
图鉴在 DrawTrainers 和 RecordMonsToDex 只记录当前对手；替补按原作
SwitchInAnim 的控制器门禁与战斗类型登记。场地准入显式传入战斗类型，Tower
保留设施标记、职业头像和战斗动画设置，不从训练家名称推断类型，也不提前
登记整队。
普通、传奇、Safari、游走和幽灵野战共用同一初始化与资料读取。
`opening` 在 InitVideo 完成视频初始化后、资料控制器启动前，调用一次原作
`SetWildMonHeldItem` 规则；使用共享战斗 RNG，选中 NONE 会清除已有道具，
未选中槽位则保留脚本道具。相同槽位（含 NONE/NONE）仍消耗一次随机数。
老人教学的独立开场由 `update` 首帧调用同一入口；赠送、孵化和绘制不执行分配。
`battle_sendout/wild_intro`
拥有野生宝可梦的 LoadMon、背景门禁后每帧 2 像素滑入、灰色调色板、叫声、血条
和闪光应答；遭遇文字沿用原始字节与新 A/B 等待。野战不创建队伍球栏，Safari
跳过玩家 Go 与出球，保留人物和球数面板；结束开场后的兼容绘制不重播人物滑入。
DrawTrainers 提交 Seen 后，场地桥同步更新捕获使用的有效 Caught 快照，兼容旧存档
已捕获但缺 Seen 的情况。未知图腾、漂浮泡泡、代欧奇希斯与晃晃斑复用既有图片加载器。
未持有检视镜时使用幽灵图片、固定 Y=40、隐藏种族与性别、不创建闪光或浮空影子，
并保留原文的两次分页等待；不提交 Seen。开场后的兼容绘制保持相同位置与影子规则。
持有检视镜的嘎啦嘎啦事件由 `battle/ghost_intro` 推进原作揭示脚本，等待打印、
真实动画控制器和原生分页；揭示文字没有额外的按键等待，身份页需新的 A/B。
`battle_sendout/ghost_unveil` 将 General_SilphScoped 接入共享 General 脚本、BG／OBJ、
音效与任务池；马赛克复用 `move_anim/form_change` 的 Transform／Castform 回调。
Type255 在真实回调中更换图片、调色板、名称和血条，画面由 VBlank 发布；
即使关闭战斗动画也执行揭示。不再保留另一套固定帧数的揭示计时或绘制逻辑。
持镜时在 DrawTrainers 登记 Seen，仍等图片切换后才显示真实名称、性别和捕获标志。
回合内的未识别幽灵门禁属于 `move_effects` 的攻击取消流程，位于睡眠／冰冻、
混乱与麻痹之后，迷恋／忍耐／招式自解冻／PP 与服从检查之前。`strike` 不提前
截断这类战斗；道具和投球后的敌方行动也由 `turn` 进入相同流程及 MoveEnd／
回合末，不另造仅打印驱逐文字的捷径。`tests/ghost_turn` 对照原作取消函数，
Game 回归通过实际背包验证伤药、幽灵躲球、中毒与返回场地。
`replacement/ghost` 承接两条回合脚本，父行动保留 MoveEnd：原始文字经同一
打印器／控制器应答，“害怕”随后 wait64，Get out 直接执行动画；关闭动画走
pause32／return，半无敌与替身门禁分别保留在指令和控制器层。
`battle_sendout/general_animation` 共用双方的声音等待和 General 完成控制器；
`fear` 负责实际精灵抖动、仿射拉伸、调色板与汗滴，`ghost_get_out` 负责 BG 淡入、
静态 monbg、恐怖脸和波动。`scanline` 是开场与 General 共用的 HBlank 缓冲所有者，
只在 VBlank 发布。汗滴在真实 CB2 任务初始化时取用战斗 RNG，再同步给 Game；
绘制不取随机数。贴图和图块图由现有转换器提取为原生 4bpp／RGB555。
`ghost_animation` C 夹具检查原指令门禁、GetOut／波动／抖动／汗滴回调；实际
Game 回归检查动画开关、连续回合、资源释放、PP 与 HP、图鉴和逃跑返回。
OAK 首战、老人和教学电视仍有各自的开场控制器；后续入场效果仍归原所有者。
`game/{battle_opening_tests,wild_opening_tests,ghost_opening_tests}` 通过实际准入与输入
检查开场、图鉴、替补、特殊图片、Safari、幽灵输入／逃跑／揭示与绘制只读。
原作 C 夹具覆盖单／双打 director、滑入、LoadMon 的幽灵分支及揭示脚本／马赛克回调；
其中文字／出球由服务桩记录，真实游戏测试另行验证，不等于完整 ROM 的逐帧 CPU 验证。

## 边界与测试

- `game/battle_frame`、`game/double_battle_frame` 负责场地与战斗之间的 RNG、队伍、背包及结果交接；
  战斗内的回合/效果模块不接管地图、剧情或存储介质。保持现有同步时机。
- START 菜单、图鉴/摘要绘图位于 `battle/` 是历史布局，逻辑上属于公共 UI。
  新场地功能不得因此依赖战斗运行状态；后续迁移保留兼容重导出。
- 单双打共享已确认语义相同的规则和表现组件；目标、队伍槽位及替补流程保留
  各自所有者，不以强行共用控制器消除差异。大型效果分发仍需后续按效果族整理。
- 状态字段、原来在入口内私有的函数和固有方法使用 `pub(super)`，只供战斗模块及其子模块协作。入口显式重导出原有名称；对外可见性保持不变。
- 子模块使用 `use super::*` 共享入口的类型和兼容名称，不增加新的运行时抽象、分配或动态分发。
- 原有内联测试放入 `battle/tests/` 和 `double_battle/tests/`。历史测试模块名多数保留，物理文件采用功能名，例如双打 `tests537` 对应 `tests/sendout_rendering.rs`。
- 最大的原 `tests` 模块使用 `tests/core.rs` 保存共享夹具，并按功能分到 `tests/core/`；双打替补回归类似地放在 `tests/replacement_flow/`。因此这些测试的完整名称多出一个功能分组，函数名不变。
- 原先已经独立的测试和外部原作对照夹具仍使用原路径。资源 `include_bytes!` / `include_str!` 随文件位置调整，指向相同文件。
- `return_to_ball_tests` 对照固定原作 C 函数生成的控制器／任务写入数据；服务桩
  记录矩阵、图片、状态与释放请求，不等同于完整原作粒子、音频或调度器模拟。
  `game/double_battle_frame_tests/ordinary_switch` 通过实际输入验证四槽换人、
  替身／动画选项、自然回复、撒菱连续补位及父行动返回顺序。
- `game/double_battle_frame_tests/baton_pass` 验证四槽接棒、玩家指定非首个替补、
  B 键不能退出、无有效替补失败、入场特性和撒菱致死后的状态清理。
  `move_anim/baton_pass` 对照 `tests/fixtures/baton_pass` 的未改写原作 C 回调；
  `tools/compare/reproduce_baton_pass_original.py` 可独立复现，不代表整段 ROM 调度。
- `replacement/finish/tests` 使用 `tests/fixtures/switch_tail` 的原作 C 指令
  对照正常／撒菱尾部的历史门禁；该命令夹具的能力和道具调用为空桩。
  独立道具夹具保留原作 King's Rock／Shell Bell 分支与 Random，核验旧伤害、
  RNG 和子脚本准入，服务桩不执行子脚本动画。均不代表完整 ROM 运行。
  `ordinary_switch/finish`、`replacement_finish` 和原有 Game 换人测试通过实际
  输入验证免疫、经验、携带物、可见性控制器及连续补位，并检查父行动返回。
- `move_end/synchronize_tests` 对照 `tests/fixtures/synchronize` 的原作两个能力
  分支及 SetMoveEffect 主状态分支，检查角色、状态／属性／替身门禁、标记、
  数据请求与所选子脚本；服务桩不执行动画或整场游戏。原作提取与复现入口为
  `tools/compare/reproduce_synchronize_original.py`。实际输入回归验证反弹、道具
  顺序、动画、原生滚动、图标、重复触发门禁及绘制只读。
- `status_effect/tests` 对照 `tests/fixtures/status_effect` 的原作主异常分支及
  三重攻击递归，检查能力／属性／天气／喧闹门禁、概率之后的取随机数、标记、
  数据及连续行动取消请求。提取入口为 `tools/compare/reproduce_status_effect_original.py`；
  实际回合验证六种状态子调用、敌方施加后的队伍数据与同步顺序。服务桩不验证
  完整帧调度。`present/direct_status_tests` 独立验证直接异常前置检查、命中、
  引火／守住／神秘守护、双方状态子调用与同步顺序；这些前置脚本测试不是
  上述 C 指令夹具的覆盖范围。
- data 的 `battle/yawn/tests` 对照 `tests/fixtures/yawn` 的原作回合末分支与
  Uproar 检查，验证倒计时、睡眠门禁、随机数和数据／取消／子脚本请求。
  `tools/compare/reproduce_yawn_original.py` 可复现 1,408 行；服务桩不执行
  最初施放或控制器。app 的 `yawn/tests` 验证实际状态动画、文字、图标、
  可见性与树果顺序，以及飞翔准备被睡眠取消后精灵恢复。
- `present/yawn_original_tests` 对照 `tests/fixtures/yawn_prefix` 的 896 组前置
  指令结果，检查原脚本顺序、失败编号、倒计时、结果位、来招记录和能力记录。
  `tools/compare/reproduce_yawn_prefix_original.py` 从固定源提取 C 指令和脚本；
  对照从 attackcanceler／文字／PP 之后开始，不包含教学特例、控制器或完整
  ROM 帧调度。`present/yawn_tests` 通过实际行动验证 PP、动画、wait64、反射、
  后来出现的替身／神秘守护和两回合入睡；Game 回归从开场与真实输入进入。
- data 的 `battle/forced_switch/tests` 复用 `assets/forced_switch_native` 的未改写
  原作选择指令：单打／野战3,456行及既有双打1,152行，覆盖物理槽、蛋、空位、
  HP、等级和 RNG。`reproduce_forced_switch_original.py` 可独立复现，命令夹具
  不执行整段脚本、动画或联机。app 的 `forced_switch/tests` 验证双方实际行动、
  两次命中检查、PP／文字等待、真实收出球、自然回复、撒菱濒死和旧选择取消；
  Game 回归从开场与 A 键输入进入，绘制不推进玩法。
- data 的 `abilities/contact/tests` 对照七种 ON_DAMAGE 原作分支的 5,376 行，
  包含双方、结果／HP／接触／伤害记录／性别门禁及 RNG 顺序。复现入口为
  `tools/compare/reproduce_contact_abilities_original.py`；性别解码和脚本栈是服务桩。
  `move_end/contact_tests` 验证实际行动的动画、文字、血条／状态图标交接、
  替身、同步和树果；连续攻击测试另验证逐击返回、致眠及反伤濒死。
- `replacement/pursuit/tests` 使用固定原作 C 命令与计算函数验证准入、伤害、
  属性标志及有限收尾；`game/double_battle_frame_tests/pursuit` 使用普通按键
  验证拦截、替身、濒死、经验和原换人行动的交接。夹具通过
  `tools/compare/reproduce_pursuit_original.py` 重现，不启动音频设备。
- Studio 的边框预览从 `battle/windows.rs` 读取；需要共享战斗测试夹具的探针追加到相应 `tests/core.rs`，其他临时测试仍可通过兼容入口注册。

相关检查：

```sh
cd firered
# battle:: 过滤同时匹配单打和双打命名空间。
RUST_MIN_STACK=33554432 cargo test -p firered-app --lib battle:: -- --test-threads=4
cargo check -p firered-web --target wasm32-unknown-unknown
```

结构重构与玩法修正分开验证；原作对照和实际输入回归放在对应功能测试中。
