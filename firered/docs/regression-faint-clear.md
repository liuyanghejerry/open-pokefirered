# 单打濒死后的状态清理

原作 BattleScript_FaintAttacker / FaintTarget 在 cry、64 callback pause、faint animation 之后执行 cleareffectsonfaint，再打印 fainted。Cmd_cleareffectsonfaint 清除主状态并把状态写回队伍；FaintClearSetData 重置能力等级、status2/status3、DisableStruct、ProtectStruct 的指定控制位、first turn=2、招式历史和 Choice 锁，解除此濒死者对其他精灵的逃跑限制、迷恋和 Wrap，并恢复当前 battle species 的原始属性。它不重置场地、天气、Wish、对方的 Leech Seed，也不清 ProtectStruct 的 physicalDmg/specialDmg。

新增 clear_effects_on_faint 独立实现已建模的对应状态，接在 SingleFaint 的动画控制器返回处、字幕打印前；不调用 switch_in_clear。按单打两名 battler 的唯一关系解除对手束缚、迷恋和 Mean Look。Lock-On 在本引擎存于施术方计数，本轮只清目标为濒死者的计数，保留对方身上的计数直到自身倒数。保留伤害桶和 Bide 的已累计伤害值，清掉 Bide 活动状态，天气、屏障、Wish、Spikes 不变。主状态同时清除 battle mon 和对应 party row。

原作清除 TRANSFORMED 标志，但不把 battle mon 的 species、stats 或临时 moves 恢复成原队伍。因此新增 player_fainted_transform 只记录临时招式来源；即使状态标记被清掉，结束/换人/PP道具/招式学习的同步仍跳过复制招式。下一次换人清除该来源标记，新成员 PP 正常同步。敌方原始身份副本保留，状态同步为无异常；本轮没有修改敌方原始物种恢复流程。

build-original-oracle.py 提取原 FaintClearSetData 函数原文，在 host C 中提供最小 touched-field 结构与全局变量，产生双方×8关系组合，共16行。它验证主/次/第三状态、关系解除、first turn、stat stages、历史、resource flag、类型以及两个伤害桶的保留。此 oracle 不是 ARM ABI、OAM 或完整战斗执行证明。fixture 为 firered/crates/firered-app/tests/fixtures/faint_clear_original.csv。Rust实际update测试对照关系/first turn/历史/伤害行，并检查代表性异常、临时效果、属性和场地保留；不是每个原生原始位与全部未建模字段的逐位证明。

两项专项实际 update 测试通过：动画结束前保留毒与+6等级，控制器确认后清除并开始濒死字幕；双方16组合解除关系而对方种子、屏障、Wish、天气及伤害桶不变且不增 RNG；变身为Pidgey的Ditto濒死后仍保留临时 battle species，永久Ditto物种与原 Tackle PP29 不被复制 PP1 改写，Revive 后无毒，换入新成员后其 PP 正常写回。

最终全量2670 passed / 0 failed / 11 ignored，205.21s；监督 exit0，记录源码哈希终态一致。Linux构建7.42s、网页wasm32检查13.04s通过。实机使用原v57私有副本，中毒1HP喷火龙在真实Route1野生战斗中濒死，走路草正常入场，逃跑退出再保存，喷火龙HP0且主状态为无异常；截图已检查。原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 保持不变。原生二进制 SHA256 91110cd2ec5323989ec189491cbd8cbe158a5bc200ea9e45167f0f721d9c6a5f。

证据在 assets/recreation-faint-clear/acceptance.json、source.diff、oracle-source.json、original-faint-clear.csv、focused-final2.log、test-job.json/test-terminal.json、native/result.json 及截图。

剩余：FaintNamed/Spikes 预计算替补链还未走完整濒死控制器；身后 Substitute 转换与特殊 form 图形流程、Destiny Bond 的独立 HP bar/datahp 时序仍待核对。当前单打以字段模拟状态，未建模的原作 lastTakenMoveFrom 等原始数组仍不能声称完整复刻。完整剧情、活动和全部平台验收继续活动。本轮未提交、合并或部署，未修改原存档。
