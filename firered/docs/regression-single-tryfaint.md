# 单打tryfaint、濒死控制器与经验文字等待

原普通Hit脚本seteffectwithchance之后先tryfaintmon，再moveendall。旧尾部在同一回调安排目标faint并实际执行接触，导致目标正在提示时攻击者HP已变。新增ApplySinglePreFaint/ApplySingleTryFaint：吸血/反伤提示先经过真实runner，之后处理目标grudge/faint；目标faint步骤完成才进入move-end。pre_faint_committed保留标量已提交状态，尾部不重复吸血、反伤和target_faint_before_contact，target_faint_announced避免重复faint。

首轮专项4 KO用例（两边攻击×grudge开关）验证：HP提交0但Grudge/PP尚未处理，tryfaint节点才将PP34→0；目标faint整个控制器结束前actorHP300不变，move-end才因死去目标ROUGH SKIN变282。经验未提前写回，无额外RNG，尾部无重复目标faint。另1 Absorb用例验证吸血200→201提示先结束，之后才清Grudge/PP0和目标faint，尾部不重复治疗。原eager grudge/destiny stack测试仍通过，但不将其当作live Destiny Bond时序证明。

截图发现原单打Step::Faint只有声音和文字，没有实际沉降，目标/血条也不持续隐藏。新增SingleFaint控制器：cry→64 callback pause→shared FaintVisual slide→controller acknowledge→caption print→empty/return。玩家侧按原+5 y2直到center+y2>160，敌方按原initial setup、1/2 callback delay、每次+8 y2并擦除8px底行到rows<0。原已测试双打FaintVisual搬到shared模块，仅增加crate可见性及Clone；逆向重建的整份double_battle.rs SHA与之前测试源字节匹配（shared-faint-extraction.json）。敌方绘制按剩余行裁剪原art，并持久隐藏目标精灵/阴影；控制器确认后隐藏该healthbox，switch_in_clear恢复新成员。Sprite销毁至healthbox确认的中间回调也隐藏精灵，避免一帧重新出现。Faint字幕不显示交互箭头，最后完整字幕保留一帧后再继续。这里未实现全部cleareffectsonfaint、behind-substitute转换及FaintNamed/特殊form控制器。

原生截图又暴露Tiny EXP bar会在文字仅打印“CHAR…”时完成并回场地。原Cmd_getexp case2打印gain text，case3等gBattleControllerExecFlags=0才EmitExpUpdate。现在active有增量pass等文字完整打印，再推进bar/SE_EXP，landing才commit经验；level_up空条重绘不被文字门拦截。新增慢/中/快三种速度实际update测试，打印期间curr/stepped/done/经验及音效不变，完整文字后SE_EXP一次并正常落地。既有13帧等待、逐像素及不可跳过测试改为从实际文字控制器完成计时，数值/曲线断言不弱化。没有声称bench无bar grant时序亦已完全修复。

中间回归暴露两种旧验证假设：Pursuit KO会完成真实faint并入场唯一替补，测试原先要求仍为CHARIZARD；迁移为分别验证取消自愿换人及forced replacement，且取消命令不会再次改HP/队伍origin。原battle fade测试以已隐藏敌方healthbox区域按OBJ减色，改为活着的玩家box可见114×40区；原BG/OBJ减色公式及37回调检查保留。另3经验曲线旧测试从文字开始计bar，迁移到文字打印结束；专项保持13 hold/每像素/多level pass校验。

最终全量 2666 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 214.69s；监督24194/子24195，exit0，记录源码hash终态一致。Linux14.21s、Web wasm32 check4.32s通过；各阶段失败/中间绿色但视觉未通过的记录均保存在before-*子目录，不把历史结果当当前验收。

最终原v57私有副本真实Route1/Pidgey3/Tackle：15→0实际HP提交在faint之前，普通Hit effect byte0仍执行一次chance draw（roll10），随后cry/pause/沉降/目标faint完整文字，再进入完整“CHARIZARD gained / 23 EXP. Points!”页。实际查看068/078沉降、082 sprite消失但box未确认、完整faint和EXP图。源checkpoint SHA不变，最终binary 97f37981e173d51dec54bb9d410c7f2195a2851c9d7a4b6912cbe7f43a2bea2b。实机Pidgey不带Rough Skin/Grudge；这些使用真实update受控fixtures，非原ARM/OAM绝对帧证明。

明确剩余：Destiny Bond的HP目前仍在提示之前改变；吸血/反伤/接触的独立bar/datahp与状态清理仍需逐脚本拆分；完整FaintClearSetData、substitute转换、named/form-specific faint仍待做。另核实普通战斗trainer back仍硬编码red，玩家女性未传入leaf（battle.rs trainer_back_pic_frame及game.rs stamp_battle_loss_context）；需修复。所有剧情/活动/平台最终验收未完成，完整复刻目标继续活动。

证据assets/recreation-single-tryfaint/acceptance.json、source.diff、shared-faint-extraction.json、test-job.json/test-terminal.json、native/result.json及PNG。没有提交、合并、部署或修改原存档。
