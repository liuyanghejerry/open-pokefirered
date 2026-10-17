# 单打move-end的Rage / Defrost提示屏障

原Cmd_moveend（battle_script_commands.c:4086-4120）先检查Rage，触发时跳转BattleScript_RageIsBuilding，print/waitmessage64/return；之后检查Defrost，触发BattleScript_DefrostedViaFireMove，print/waitmessage64/updatestatusicon/return；随后才进入SYNCHRONIZE_TARGET和ON_DAMAGE_ABILITIES。原实现一次改变Rage、清Freeze并执行接触尾部，缺Rage提示，解冻提示还未完成时就扣接触伤害。

新增ApplySingleDefrost和ApplySingleDamageTail恢复节点。Rage成功后等待原文提示，才检查Defrost；攻击等级达到6或招式power0跳过Rage，替身/零body HP损失/KO不触发。Defrost成功后先清内部Freeze，按原文打印“[target prefix] was / defrosted!”；pending_defrost_icon将healthbox保留FRZ直到提示结束，之后更新图标并执行尾部。两个healthbox使用同一status显示读取，战斗规则仍读取真实player/enemy status。没有效果的阶段直接继续，同一callback不人为增加空提示或空帧。

8实际Battle.update场景：两边攻击×Rage未达上限/已达上限×body/substitute，使用接触且Gen3特殊FIRE的Flame Wheel。验证HP提交和secondary后仍Freeze、Rage仅5→6、Rage提示期间不能解冻、Defrost提示期间actor HP300不变；内部Freeze清除但healthbox仍FRZ，提示结束尾部才去FRZ并因ROUGH SKIN变282。替身破裂后两个效果及接触均不发生。两页全程无额外RNG。

实际Battle.draw绘制6张240×160帧（native-unit，受控战斗fixture，不是原生程序剧情入口）。每边24×8=192px的图标ROI，在Rage与Defrost提示间零差异，提示后分别96/101像素变化。查看了enemy-rage/enemy-defrost完整文本，以及enemy-contact的接触提示第一帧；后者文字尚在打印，主要用于状态图标消失及HP变化检查。图片来自生产draw，非拼图或截图模拟；未对原ARM截图做全屏像素对照。

最终全量 2663 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 211.38s，监督2697835/子2697836，exit0，全部记录源码hash终态一致。Linux构建16.64s、Web wasm32 check24.38s通过。新增render helper初次传PathBuf而save_png要求&Path导致编译失败，已修正；专项及完整均在最终源码上通过。

原v57私有副本Route1 Poison Fang兼容检查也通过：HP15→13，299个前置单帧仅VBlank，secondary额外一次draw、roll7触发中毒，actorHP177保持。此真实原生程序用例没有Rage/Defrost，不能拿它声称实机校准了这两个效果；仅验证新增空分支未破坏先前post-hit流程。binary 004298e361c047dc5b8d7d454f568a3e2fc863177e08cc92e508a0d39c4bbb9d，原checkpoint SHA256未变。

剩余：目标tryfaint/Grudge/Destiny Bond、接触、recoil/drain、EXP尾部仍合并；原updatestatusicon控制器耗时与其它controller的绝对帧待对照；特殊脚本、多段、Explosion及所有剧情/活动/平台最终验收尚未完成。继续拆分tail，而非以本阶段测试通过宣称完整复刻。

证据assets/recreation-single-move-end-prefix/acceptance.json、source.diff、render-check.json、original-source-provenance.json、test-job.json、test-terminal.json及native/result.json。没有提交、合并、部署或原始存档修改。
