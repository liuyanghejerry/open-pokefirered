# 双打濒死提示的断行与段落确认

2026-10-12，证据 `assets/recreation-double-faint-paragraph/`。最终结果如下。

原sText_AttackerFainted/TargetFainted都是 `{NAME_WITH_PREFIX}\nfainted!\p`。普通非link战斗 autoScroll=FALSE，\p须新的A/B确认并清窗；原FaintAttacker/FaintTarget后续print EMPTYSTRING3再return，没有waitmessage64。之前用单行fainted caption加自动1等待，与原段落确认不同，本轮纠正。

live FaintClear清状态后使用真实倒下者side/slot生成原两行及\p，复用BattleLearnPage已存在的script paragraph reader、确认箭头与fresh-key门控，只有确认并printer/controller结束后才FaintEmpty/FaintReturn，再moveend和后续EXP。不按任意字符串包含fainted推断事件。名称读healthbox_mon的原party身份，Transform状态虽已清除仍读pre_transform，而非临时battle-mon物种；Enemy Foe前缀保留。Atomic消息API暂保留原格式。

2新tests：四位置反冲倒下后，在起始打印阶段按住A并持续300callbacks，不可跳过\p，倒下图片/健康框隐藏、EXP未登记/变更、partner PP保持；释放后新B确认，24callbacks内走EMPTYSTRING3/return，不错误添加wait64。四位置Transform清标记后仍DITTO原party名并保留Enemy前缀。旧controller测试helper仅在SubDamage/SubFade/Faint caption真正等待确认时提供A。live_double_25通过0失败1.06s；原party identity test由full覆盖。

另对照原sText_CriticalHit/PkmnHitWithRecoil/PkmnWasPoisoned/Burned/Paralyzed/PkmnsItemRestoredHPALittle，它们没有\p，原固定wait64无需新增玩家确认；不全局替换成manual。ParalyzedBy包含第三行\l，相关完整自动滚动、能力前缀与多行原字符串仍需后续回查，不能把这次审查当作所有battle文本控制符对齐。

范围仍是既有live单目标后效濒死事件；residual/多目标/多段/Explosion尚未逐个走这条完整controller。完整剧情/活动/所有平台目标继续，未提交/部署/改原档。

第一轮full2592通过2失败11忽略220.48s：Game层EXP/win旧fixture在不确认下等fainted_foes登记，与新原\p等待不符。加强为等真实FaintCaption/waiting，120无输入仍不得登记，fresh A确认后才继续并验证EXP写回与win；相关6tests通过0失败0.61s。失败日志保留first-full-old-no-confirm-fixtures；生产段落行为未为旧fixture退回。Game修改仅测试代码，此前native及Linux/Web构建对应同一生产代码。

最终完整监督1088396 exit0：2594通过/0失败/11忽略235.76s（监督235.93s），9source hashes匹配。Linux build7.87s/Web wasm check12.25s exit0；focused live25通过0失败1.06s，Game层6通过0失败0.61s；native后Game仅修两测试fixture，没有生产代码变化。

Native私有v57原Route14 Twins交互/菜单，受控WaterGun/Growl/速度。629单callback观测，另在两行Foe CHARMANDER/fainted!确认箭头下实际idle120callbacks：仍FaintCaption/waiting、EXP未登记/增加、partner PP40保持，raw RNG恰120次VBlank；新B后7次faint/empty/return观测，无额外wait64，完成moveend后才201EXP提示。pause64仍正确。waiting/idle120/EXP三张PNG实际目视。binary 9107dd546c639b62ee2d63b8be5adef9244204497c27e085a0dfac21062b94e3，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控WaterGun fixture不是自然招式获取/通关证据。
