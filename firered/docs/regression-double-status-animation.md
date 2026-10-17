# 双打状态动画与图标控制器回归

2026-10-12，证据目录 `assets/recreation-double-status-animation/`。

## 原作依据

原 `battle_scripts_1.s:3830–3897` 的睡眠/中毒/灼伤/冰冻/麻痹/剧毒路径先statusanimation，printfromtable/printstring，waitmessage LONG，再updatestatusicon/waitstate/return。混乱、着迷使用状态2动画，不替换主要状态图标。`battle_script_commands.c:5494–5554` 的statusanimation、status2animation、chosenstatus2animation在Substitute/半无敌/HITMARKER_NO_ANIMATIONS时跳过。`battle_anim_status_effects.c:516–534 LaunchStatusAnimation` 把attacker与target均设为实际宿主，并运行status表与自己的Task_DoStatusAnimation控制器。

## 实现

在实际状态变化和其对应消息处记录Typed StatusVisual（宿主、label、major、旧图标）；live post helper捕获这些事件，按消息位置绑定。没有从文本猜状态，免疫/失败提示没有动画事件。支持Status_Poison/Burn/Paralysis/Freeze/Sleep和Confusion/Infatuation。

真实battle数据仍在SetMoveEffect处更新；健康框显示值独立保存旧badge。先运行对应MoveAnim状态表，绑定四个原生位置中实际宿主作为attacker==target，SFX进入bus并共享EncounterRng；动画控制器返回后才注册状态提示、等待64。主要状态在StatusIcon阶段发布新badge，再经StatusIconController续执行；状态2不会替换原主要badge。替身/半无敌跳过movie，仍正确处理文字及图标。新增status_visual和visible_statuses调试信息。

## 验证

4新增tests：5主要状态×4个位置(20组合)的宿主坐标、先动画/文本等待65再图标、伙伴PP不提前；Substitute/半无敌门禁跳过动画但最终显示badge；混乱/着迷保留已有Burn图标；100% ZAP_CANNON被LIMBER防止时有提示但无动画事件。扩展既有post-caption测试helper以实际驱动movie和图标控制器。初focused14通过/2失败，均为新fixture问题：先设Burn才捕获旧图标，以及误把POISON_FANG+天恩当成100%防止提示场景。改为先捕获后变状态、用ZAP_CANNON100%检查防止提示，focused16通过0失败0.94s。

同时更正上一阶段文档/生成脚本：POISON_FANG本表secondary=30，天恩后60%；seed1实际命中，不能描述为必定。旧tests本身使用固定seed有效，生产算法未改。

完整监督3402768 exit0：2578通过/0失败/11忽略，191.35s（监督201.58s），9源码hash一致。Linux build exit0 10.13s；Web wasm check exit0 4.30s；未改golden。

Native受控v57副本从原Route12情侣交互/菜单，经NPC Nidoran真实Poison Point，首offset0命中。681观察callbacks，包括98状态动画/控制器观测：Status_Poison在主角[32,80]自己位置变色/抖动，PSN旧badge隐藏；随后完整毒刺提示65typed callback仍无PSN；StatusIconController后PSN出现，之后Bell才HP150→157。Poison动画和caption每callback仅VB，逐步LCG核对，partner PP40保持。frame16动画、完整caption、published icon三PNG实际目视。binary SHA256 bf1e49266dc77c6a509b53fcb68982e480adcbf9535756d5549c129a2e33a25d；原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，私有进程退出。

首native检查在首movie回调因旧存档无状态表示Some(None)而失败，日志/协议保留first-schema目录；检查程序改为接受None与Some(None)两种无badge值，渲染器status_badge本来也不画None。复跑成功，未改变生产代码以适配该表示。招式/装备/速度为受控fixture，不声明自然获得。

## 尚未完成

本轮仅已接入live单目标后效的状态动画、caption与badge边界。主状态技能/回合残余/不能行动的状态控制器仍未接；NoAnimations选项门禁、各sprite/task的完整原作帧缓冲/CPUphase、完整monbg也未验收。反伤/回复HP控制器、濒死/经验脚本和部分旧secondary/stat/trap tail顺序、多目标/多段/Explosion/强化技能动画仍需继续。完整剧情/活动和全部Dotzuki平台goal保留。未提交、未部署、未改原存档。
