# 单打动作和回合结束按控制器推进

2026-10-13，证据 `assets/recreation-single-live-actions/`。上一阶段实机证明“变小”画面HP177时模型已算出下一次敌方Tackle后的HP174；本阶段修正跨动作提前执行。完整复刻目标仍未完成。

原 `battle_main.c:RunTurnActionsFunctions` 根据 `gCurrentTurnActionNumber` 执行当前动作，只有所有动作结束才进入 end-turn，`HandleAction_UseMove` 使用对应 turn-order battler。摘录/hash保留；这不是原ARM逐帧oracle。

实机选招、锁定招式、换人及道具/失败捕获后的免费敌方动作改用 live turn 入口。选择和速度顺序确定后，仅排入动作命令；到达命令时才执行原有攻击取消器、能力/伤害/PP/Random流水线，生成该动作的文字/动画/HP等控制器步骤。后一个动作等待前一个步骤完成，turn-end单独排在最后。用真实当前状态和当时共享RNG执行后一个动作，不先计算结果然后用画面掩盖或回滚。规则测试的 eager plan_turn 仍直接运行同一规则函数，用于离线整回合结果检验；UI入口统一使用live。

为使动作能独立进入，将原plan_turn里的HitSeries、strike_inner/strike_once/finish_explosion移到module scope。4,967行代码剔除新增enqueue门后，与原文本去缩进的SHA256均为9250a7a218386ac9b98e14c90b9886511449d7710979a1f31208ec3e243b94a0；此检查避免函数搬移时偷偷改变已验收的伤害规则。live函数不复制Battle快照来预测后续动作。

换人专门排入Pursuit→玩家换人→turn-end，普通换人为换人→对手动作→turn-end。Pursuit执行时保留pending_switch供原倍功率规则读取，击倒时取消原选中的自愿换人，之后由原faint/replacement控制器处理。逃跑同样等待实际动作位置，不重新选择已缓存的roamer动作。接触濒死引发的完整team重查留给原move-end/turn-end规则，避免提前播放target-only结局。

新增三项专项：live Minimize未执行前PP/标记不变，动画期间实际HP/敌方PP/RNG不提前改变；敌方Haze在动作位置读取上一动作的Evasion+1，中毒仅到FinishTurn才扣；Pursuit打出去的旧mon、普通switch等攻击步骤之后换人，KO取消自愿换人。0.07s通过；首次专项夹具把原Minimize初始PP20写成10而失败，日志保留。

第一完整回归2640通过/12失败/11忽略220.13s。逐项确认失败为12个UI集成测试要求“按钮确认/球落地/笛子脚本结束时就已经执行后续动作”的旧断言；修正为先断言没有提前改动，再用实际Battle/Game update回调等待对应执行位置，保留原PP/状态/伤害/缓存选择/RNG断言。不跳过控制器、不禁用测试：capturing四项、蓄力/锁定、菜单换人、roamer、选招限制、item pipeline12项、flutes5项及Game换人专项全部通过。完整最终结果及hash见acceptance。

Linux debug-server build20.87s、Web wasm check27.70s通过。原v57checkpoint私有副本、Route1真实野生Pidgey3遭遇/FIGHT/Minimize：动画期间logicalHP177及PP9保持，恢复和EVASION提示时logicalHP也177；上一阶段同一提示模型HP174的问题已消除。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。native binary7b3fa76316b72b5168ea2bcd5b4b9d55d3f0064b9649c6d23c0b6ae1e0e4d06a，driver3536339正常结束。

12个动画采样帧从原PNG/directQ8/脚底补偿/残影matrix、OBJ优先级和BG混色独立复算，每帧26880field pixels零差异；151次动画单帧推进LCG/calls仍为每帧一次VBlank且没有额外动画Random，证据另存。这证明本次正常单打画面和跨动作提交，不能证明原ARM绝对帧或完整GPU精度。

剩余重要范围：当前一个action handler内部仍会提前计算该动作后续HP/状态/连击，原crit/damage/type/HP/secondary/contact等script与controller节点需继续拆成可阻塞步骤；turn-end内部亦需按原多个残余callback细化。道具/AI换人效果自身的提交、同回合Encore/招式替换的动态选择、所有Pursuit/faint/contact/复制招式组合仍需原CPU核验。单打StatUp文字/GeneralStats/上限等待，全部动画/主线/二周目/活动/各平台仍未完成。阶段不得等同完整single-native脚本移植或整个游戏完成。无提交、合并、部署或原档改写。


最终完整监督3637579/子3637580 exit0：2652通过/0失败/11忽略211.90s（监督212.06s），监督记录的全部源码/素材hash与当前一致。acceptance/source.diff、搬移一致性hash、原动作源码摘录/hash、首轮失败及控制器测试迁移后的专项/完整日志、Linux/Web日志、存档副本协议PNG及像素/RNG核对全部保留。

最终diff检查删除了搬移代码中的一行空行尾随空格（battle.rs:23288），源码token序列不变；完整测试源码副本/hash与当前hash及差异检查分别保留于tested-battle.rs / whitespace-cleanup.json / acceptance。此后未重复完整回归。
