# 复刻回归待办

这里保留火红复刻尚需继续收敛的逐帧画面与长尾演出细节。关都与七岛的 **全部 299 条情境用例**（含 `E01-06`、`E01-07`、`E01-08`、`E02-01` 四条多实例有线／无线联机通信用例）及 3,992 个地图点位已在[用例总表](playthrough-cases/cases.csv)和[点位表](playthrough-cases/audit-points.csv)全部验证通过。

## OW 场地动效

- 地名牌九条路线的 1,310 帧任务状态与窗口画面（0 差异帧）、五个 Continue 入口的 61 帧等待、宝可梦中心 1F／2F 自动扶梯上下楼切图动画、原生 BG0／OBJ 脚本图片框、剧情选人／技能教学／招式回忆／场地改名返回场地的 BG／OBJ 分槽淡变，以及电脑存储、图鉴、能力摘要、同行宝可梦（含换位滑框）与背包／树果袋／招式学习器盒五类全屏 UI 回归和 `m4a` 实时音频总线（叫声自然时长压低、轮询短曲挂起、单声道声像能量及 WebAudio 同步）均已对齐。继续扩展深层嵌套子菜单与极端中断组合下的逐帧对比。[UI 差异工具](../scripts/ui_screens_differential.py) · [音频总线回归](../scripts/audio_bus_regression.py)
- 五家商店的买卖切页（1,900 帧）、常青市伤药八组确认键时序，以及金黄市长货单滚动成交（第 837 帧扣款、`SE_SHOP` 与三个 UI 区域 0 像素差）均已通过。其余特殊货单与批量卖出的边缘提示仍可继续扩展抽样。[商店对照范围](OW_MENU_AUDIT.md)
- 全部九处 NPC 交换从场地淡出、滑入至淡出的 16,098 帧、423 次音效与短曲启动，以及九处房间（含全部五处动态巡逻 NPC 房间）返回原场地后的连续 140 帧整屏画面（共 1,260 帧，0 像素差）均已通过。更长时段的交易后房间自由漫步仍可按需抽样。[交换阶段记录](OW_MENU_AUDIT.md#npc-交换)

已验收的场景和原版比对方法见[场地与菜单核对](OW_MENU_AUDIT.md)。

## 战斗招式与效果

- 升级学招的 324 组招式槽／PP 结果、升级面板两页像素（0 差异）、进化学招自动推进与进化整段硬件帧（入场 16 帧淡入、祝贺 137 帧及收尾 0 差异），以及选招摘要页物种图标翻转标志均已对齐。继续扩展非实时／进化学招下 HM 拒绝分支的逐帧核对。[招式槽对照工具](../tools/compare/verify_level_move_slots.py)
- 玩家侧动态谜芝果（52 字节布局、66 种携带效果与参数）、单打能力变化（`General_StatsChange`）、携带物发动／偷取／拍落（`General_HeldItemEffect`／`ItemSteal`／`ItemKnockoff`）、扎根／祈愿回血（`General_IngrainHeal`／`WishHeal`）及四种天气演出（`General_Rain`／`Sun`／`Sandstorm`／`Hail`）接入共享 `NativeSendout` 资源池与 `OBJWIN` 遮罩、双打受击愤怒实时顺序，以及预知未来／破灭之愿在回合末的补位穿插、命中修正、替身退场与忍耐／气势头带存活判定均已接入。继续将剩余长尾通用演出（如 `General_FocusBand`、`General_FocusPunchSetUp`、`General_TurnTrap` 等）迁入共享原生资源池。
- 354 招在相同动画输入下全部通过整屏、时长、任务数和随机数对照；选招到动画启动之间的 VBlankCB_Battle 随机数、行动菜单 AI 预选、震级变化威力抽取、蘑菇孢子睡眠时长及 22 招随机特效前导序列已与 BPRE v1.0 对齐（选招菜单同起点 0 像素差通过）。后续继续评估硬件 CPU 解压导致的 VBlank 相位抖动（如多等 7 帧选晨光、蘑菇孢子后恶梦 `restorebg` 跨双 VBlank）及开场前独立随机数收敛。[两套逐招结果及条件](FIDELITY_AUDIT.md) · [全量回归](../scripts/move_anim_suite.py) · [脚本检查](../scripts/move_animation_differential.py)

实现与测试入口见[战斗模块](battle-modules.md)。Linux 与 Web 的普通输入及持续游玩按受影响场景复测，交付时再逐端核对其余平台。
