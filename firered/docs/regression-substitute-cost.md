# 单打替身的动画后成本结算与失败分支

原 BattleScript_EffectSubstitute：attackstring/waitstate → 已有替身判断 → setsubstitute → 成功则attackanimation/waitanimation → 自己healthbarupdate/datahpupdate → 原结果字符串 → move-end。setsubstitute只准备maxHP/4（最小1），HP必须严格大于cost，成功设置替身/解除Wrap/IGNORE_SUBSTITUTE，不改实际HP。datahp才扣自己的body HP，替身HP不受这次扣血消耗；没有PASSIVE_DAMAGE，故物理与TakenDamage记录更新。原实现在逻辑出招时直接扣HP，而且敌方maxHP<4时的判断用未取最小1的除法，可能以1HP生成替身并归零。

新增 set_single_substitute 统一双方判定；保留FOCUS_ENERGY/MEAN_LOOK等其他状态，只解除Wrap。成功live流程ArmSubstituteCost→原Move_SUBSTITUTE→自身native HP bar→datahp→controller ack→“{name} made / a SUBSTITUTE!”；动画和整个bar期间HP保持start，终端显示值保留直到写回。HP与player party row在datahp同步，active Bide累计cost，physical bucket更新cost且special bucket保持原值，IGNORE_SUBSTITUTE不碰toy HP。bar复用原CalcNewBarValue/CalcBarFilledPixels并保留单独-1 terminal callback，不被按键跳过；合法游戏范围cost小于healthbarupdate的10000 cap。

FinishSubstituteMove在结果页结束之后执行原尾部及OwnTempo hooks，避免按扣血前HP做move-end/道具判断。ORAN用例从HP65/max100到40，成本完成之前不消费，后续道具处理只补到50且仅一次。纯plan_turn逻辑API仍立即给最终状态，但实际UI走独立成本控制器。

失败live流程使用原攻击字符串，等打印完成后固定32callback，再显示“{name} already / has a SUBSTITUTE!”或“It was too weak to make / a SUBSTITUTE!”；没有动画、血条、HP扣减或解除Wrap，PP仍按已有出招路径消耗。结果页等自己的printer/64wait后才进入move-end。已有替身判定优先，所有字符串对齐原battle_message.c，不再使用“put in”/“failed to make”的旧概括。

新生成替身的动画入口不走已有替身的出招前后转换：SUBSTITUTE脚本能进入attackanimation必然还没有behindSubstitute bit；旧多段body标记可能保留，不能仅凭刚设置的logical toy HP推定原behind状态。新增双方此边界检查，直接Move_SUBSTITUTE且不启动额外SingleMoveController。

原函数host C：Cmd_setsubstitute + Cmd_datahpupdate原文/最小结构及controller stubs，双方×maxHP1..1020×HP阈值/Wrap/已有替身共440组，验证set阶段HP不动、Wrap与toy状态、data阶段bodyHP/Taken/physical/special桶与IGNORE_SUBSTITUTE。maxHP上界由原u8 substituteHP支持范围限定，不宣称所有非法debug stats。9个本次实际cost-bar范围375 callback由两个原C bar函数生成；实际update逐行比较current/shown/pixels/terminal，非同一Rust实现自比。原文hash/范围见oracle-source.json和original-c/provenance.json，fixture为substitute_cost_original.csv/substitute_cost_bar_original.csv。

专项五项：440组命令数据；双方×max2/3/7/47/48/180/714×慢/快文字（28组）真实animation→bar→datahp→名字结果，期间HP/Bide/physical不提前写且无额外RNG；双方×已有/不足（4组）失败32等待、无动画/成本且Wrap保留；ORAN道具延后；生成阶段不被旧body标记包裹。既有替身相关54测试通过。

最终全量2683 passed / 0 failed / 11 ignored，200.14s；监督exit0、记录源码hash终态一致。Linux构建3.45s、Web wasm32检查4.89s通过。最终原v57私有副本真实Route1，SUBSTITUTE动画时HP177、cost45/toy45已准备；自己的bar中段显示153时实际HP仍177，bar结束尚未data时仍177，下一数据节点HP132，再显示完整“CHARIZARD made / a SUBSTITUTE!”并回到菜单。cost phase0/1/2/3均实机记录；已查看动画/中段bar/完整结果三图。退出后私有存档HP132，原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 未变；最终二进制af6d61696fea06e01bf65c1920a40a7638f30eb3b81deeb8bfa8b1858aa31aa2 与当前构建逐字节匹配。

证据 assets/recreation-substitute-cost/acceptance.json、source.diff、oracle-source.json、original-c/provenance.json、focused-boundary.log、test-job.json/test-terminal.json、native/result.json及PNG。创建边界修复前的中间验证存在before-creation-boundary；旧监督会话观察到exit143且未写terminal JSON，虽旧测试log绿色，也不作为当前源码的最终exit0证明。

剩余：SNATCH/调用招式的全组合仍需原生剧情检验；双打替身成本流程单独审查；毒/吸血/反伤等其他HP路径与特殊faint/Spikes还需继续拆分；未声称完整ARM/OAM绝对帧等价。剧情、活动与所有平台最终验收继续活动。本轮未提交/合并/部署，未修改原存档。
