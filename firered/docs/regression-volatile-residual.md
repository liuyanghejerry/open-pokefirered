# 单打噩梦与诅咒的回合末残余

将两项旧即时扣HP改为现有SingleResidual控制器的kind1/2：原两行提示→固定64等待→Status_Nightmare或Status_Curse→状态控制器确认→自身native bar→datahp/party/低HP音效→确认→tryfaint。替身/半无敌按原Cmd_status2animation跳过动画，仍伤本体，不损耗toy、不写Bide/phys/special。血条-1终端仍保持实际旧HP，下一callback才写回。夜梦只作用于仍在睡眠的存活者；醒来的存活者清NIGHTMARE标记，防止重新入睡后无重新施放便再次受伤。死亡者保持表槽无动作，实际faint clear再清状态。

原battle_util.c两个case原文host C240组：kind×max1/2/3/7/15/16/47/48/180/714×HP0/1/max×睡眠×flag。双方480对照伤害、flag、脚本发起、HP和RNG/替身/active Bide。原C bar10组276callback；240实际update组合（双方×nightmare/curse×普通/Sub/半无敌×两档速度×10血量）对照6624callback，验证提示、动画条件、64等待、模型HP、party与faint屏障。睡眠在前置清理取消FLY/DIG/BIDE等，因此相应guard的动画期待及Bide比较改按清理后的原状态；不是跳过动画或伤害桶检查。独立测试100→噩梦55→诅咒10的逐项顺序及噩梦濒死后不继续诅咒。

旧睡眠莓果测试以前通过整回合观察Poison+LUM残留nightmare，误把后续NIGHTMARE槽的清理也归入莓果行为。现直接测item handler仍保留“非睡眠治愈不自行清nightmare”断言，另有原C/实时表测试验证后续槽清理。HEAL_BELL/SOUNDPROOF同类混合阶段断言亦拆分：直接move handler保留隔音不清标记，再验证后续awake清理；其他全队/bench/AROMATHERAPY断言保留。旧提示文本断言按原两行移植。首次过度宽泛名字审查经源码确认apply_transform已保留原昵称，未做冗余全局改写。

最终全量与Linux/Web终态、私有v57 GASTLY63/合法CURSE对野生敌方残余六图、保存与hash见assets/recreation-volatile-residual/acceptance.json。实机图验证Curse，Nightmare由C与实际update覆盖；未宣称完整ARM动画/音效逐帧一致。Ghost CURSE施放自身成本、其他持续伤害/berry、分组侧计时器、Future Sight、双打及完整剧情活动平台仍待验收。原存档不改动，无提交、合并或部署。
