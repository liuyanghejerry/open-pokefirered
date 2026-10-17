# 单打普通伤害的 datahpupdate 提交门

2026-10-13，证据 `assets/recreation-single-datahp/`。上一阶段已按动作延后执行；本阶段继续消除普通单次伤害在攻击动画前改变真实HP的问题。完整复刻目标仍未完成。

原 BattleScript_HitFromAtkAnimation 顺序为 attackanimation/waitanimation → effectivenesssound → hitanimation/waitstate → healthbarupdate → datahpupdate → critmessage/resultmessage → seteffectwithchance/tryfaintmon/moveend。Cmd_datahpupdate 在 gBattleControllerExecFlags 非零时直接return。BattleMainCB1先执行gBattleMainFunc，随后运行各battler controller，因此控制器刚结束的那个callback仍不能提前提交。原源码及hash摘录保留，非原ARM执行oracle。

live普通成功伤害（当前不包含series和Explosion特殊脚本）生成boxed SinglePreparedDamage，计算保存伤害/存活判定和预览HP，排入ArmSingleDamage，再播放原Attack步骤。不克隆Battle预测/回滚HP，真实HP和Substitute HP尚不改。受击反馈独立Hit阶段结束后才启动健康条；健康条完成后留一帧脚本交接，再从原尾部逻辑实际提交HP、伤害记录、Bide等。预览HP供健康条渲染/滚动使用，和模型HP分开。原559行post-damage tail搬到typed payload consumer，文本hash前后均9e40e75764a1cfc3e13c841db718dd2ceb570a2fb6f9c382e91701b94cbe004d，避免改动原离线伤害规则。

FocusBand存在时的Random抽取在动画前进行，包括Substitute遮挡；复用抽到的同一布尔值，不在真实HP提交后再抽。原Cmd_adjustnormaldamage确实在substitute门之前抽FocusBand，目标doll只阻止存活HP clamp。Endure/FalseSwipe等在预览中计算正确终点，真实HP在datahp节点才写入；Pursuit的KO取消原自愿换人标记随实际HP提交更新。

三新增专项：双方actualHP在动画/受击/健康条全程不变，动画与受击/健康条不同时进行，健康条closing frame仍保留旧HP，最终只一次提交/无额外RNG；两侧Substitute/Bide/Endure/FalseSwipe/FocusBand预览不提前改HP；2roles×doll有无×32seeds=128组FocusBand准备/提交对照，accuracy/spread/Band三个抽取与共享LCG完全一致、成功/失败均覆盖且不消费道具。3项2.01s通过。最初提取遗漏两个局部变量编译失败、Endure夹具在turn-start前设置被正常清除的失败日志均保留；修正后既有三项live action/Pursuit测试通过。

首轮完整2654通过/1失败/11忽略213.98s，唯一失败为旧Game测试要求“模型已经扣血但画面仍旧”。按新原作HP时机改为实际HP仍旧、随后按动画→受击→健康条→提交的真实Game update回调验证；没有把测试跳过/放宽为任意结果。此轮同时源码审计发现原有受击和健康条并行、controller closing frame能直接提交的错误，修正顺序及CB1/控制器交接后重跑。前一轮native和完整失败证据另存在before-native-controller-handoff。

Linux debug-server final build15.68s、Web wasm final check20.19s通过。最终私有v57checkpoint，Route1真实Pidgey3遭遇/FIGHT/Tackle：actual foeHP15在move/Hit反馈和健康条15→1的所有callback均保持15，healthbar已经0的controller-ready画面仍为旧模型HP15，下一脚本callback才提交0。Hit观察10→1，与healthbar不重叠；实机同时保存攻击、健康条中段、controller-ready和提交后PNG/协议。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native binary f7d782de22be516fe93a7967edae4d9f89b2a4e7e0a75e4478378740c6821d9d，driver64775结束。

148次实际单帧协议推进在准备后的动画/Hit/健康条/提交阶段均只一次VBlank Random，LCG/calls一致，没有额外伤害控制器抽取。128组FocusBand属于受控规则/提交测试，不等价全部原CPU服从/变换/Secondary/contact组合。实际查看健康条中段和zero-bar仍未commit的截图；本阶段不宣称新的像素级ARM截图对照。

仍有重要边界：沿用既有单打HP滚动算法，本阶段证明提交门与控制器先后，未证明原CalcNewBarValue精确滚动时长/healthbar glyph；后续需移植原整数/Q8算法。post-damage tail内含状态、接触、Rage、recoil/drain、faint/EXP等合并处理，部分riders还在prepare阶段，原crit/result/secondary/moveend节点仍需继续拆分，不能称所有效果按原script时机完成。Substitute damage文字controller、连击及Explosion/self-hit/future等特殊脚本，Oak特殊page controller、动态招式/状态组合与全部主线/二周目/活动/平台仍未完成。GBA/OAM/ARM绝对帧和硬件混色精度限制不变。无提交、合并、部署或原存档修改。


最终监督38818/子38836 exit0：2655通过/0失败/11忽略214.73s（监督214.99s），监督记录的全部源码/素材hash与当前一致。acceptance/source.diff、源码摘录/hash、559行tail搬移一致性、编译/夹具/旧时序失败及最终专项与完整日志、Linux/Web日志、原档副本native协议PNG、148步LCG检查保存。没有以完整回归覆盖HP滚动算法/其它script节点尚未移植的事实。
