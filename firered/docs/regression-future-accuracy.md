# 延迟攻击命中修正与行动护盾的回合边界

延迟攻击曾只用基础命中率和命中/闪避等级。原 `Cmd_accuracycheck` 还要求：锁定先于半无敌判断；识破忽略目标闪避等级；复眼、沙隐、活力和闪避道具依次整数截断。原 `BattleTurnPassed` 在任何 field/battler/future/perish 效果之前执行 `TurnValuesCleanUp(TRUE)`，清除双方 PROTECT/ENDURE。此前代码仅在下一回合开始才清除，导致忍住错误地保护目标免于延迟攻击致死。

本次新增延迟攻击专用命中 gate 与随机抽取包装，供实际控制器和非实时计划接口共用：

- 锁定有效时不抽取命中 RNG，并优先越过 FLY/BOUNCE/DIG/DIVE 半无敌状态；不消耗锁定计数。半无敌且没有锁定时直接失败，也不抽取命中 RNG。
- 识破忽略目标闪避；保留原等级比例计算。
- 顺序为复眼 ×130/100、有效沙暴中的沙隐 ×80/100、物理类型招式的活力 ×80/100、闪避道具 ×(100-param)/100，各步分别截断。闪光粉参数 10、悠闲薰香参数 5。未来预知为特殊类型，破灭之愿在第三世代为物理类型。
- 数值分支按原 `Random()%100+1 <= calc` 抽取一次命中 RNG，命中率超过 100 也保留该抽取；天气抑制能力沿用现有 `eff_weather`。
- 在 `finish_turn` 中提前清除双方行动护盾，时机与原回合边界一致。普通行动内的成功提示、挡招、PP 和连续成功率仍保留。

原 C 对照提取原等级比例表、完整 `AccuracyCalcHelper` 和 `Cmd_accuracycheck` 的算术/随机尾部，编译后产生 51,840 行，双方共 103,680 次检查。输入包括两招、命中与闪避三个极值等级、识破、三种攻击方能力、沙隐、晴朗/沙暴、三种道具、锁定、五种半无敌状态和四个随机样本，同时比较是否抽取 RNG。另用实际 RNG 包装核验抽取次数、锁定不消耗、真实 CLOUD_NINE 抑制沙隐；真实 `FinishSingleTurn` 路径确认护盾先清、1HP 目标正常被延迟攻击击倒。

四处旧测试在完整 `plan_turn` 之后把已结束行动的护盾标志仍为 true 当成成功证据。本次改为检查成功提示和回合结束的 false，保留既有 PP、连续成功率、挡招无动画及 HP 验证。没有删除这些测试，也没有削弱对应行动行为。

C 对照仅证明所列状态：动态招式类型为零，教程和 Protect 检查已经退出，吸收能力调用为桩。常量为同名符号分支标记，不声称验证 native ABI 值或整个 `Cmd_accuracycheck`。原 `GET_MOVE_TYPE` 会读取本回合残留的动态类型；目前还未对齐该状态的跨动作生命周期，涉及 HIDDEN_POWER/WEATHER_BALL 与延迟攻击的交互。Enigma Berry 自定义参数、教程特殊跳过、其他吸收/失败副作用、healthbox 命中特效、damage buckets/moveend 和双打仍需继续实现。

专项三个测试通过；全量回归与 Linux/Web 结果以 `assets/recreation-future-accuracy/acceptance.json` 和实际终端记录为准。本轮没有修改存档或做截图。完整剧情、活动与各平台复刻目标继续推进。

后续审计纠正（2026-10-13）：原 HandleAction_ActionFinished（battle_main.c:4453–4477）在每次动作结束清除 gCurrentMove 与 dynamicMoveType，且回合启动也清动态类型。因此此前把动态类型残留到回合结束延迟攻击列为待实现，是漏读动作结束函数造成的错误判断；当前按每招局部生成类型的实现无需为此增加跨动作状态。历史 acceptance 中该 remaining 项已被本审计否定，原测试结果不受影响。原 MOVE_NONE 类型为 NORMAL，延迟攻击 Cmd_datahpupdate 因此更新物理伤害桶，相关修复和对照见 regression-future-buckets.md。
