# 双打濒死控制器与经验结算边界

2026-10-12，证据目录 `assets/recreation-double-faint-exp/`，本轮验证结果如下。

原作 `BattleScript_FaintAttacker/FaintTarget`：playfaintcry → pause64 → dofaintanimation → cleareffectsonfaint → faint caption → empty caption → return。倒下提示没有额外的 waitmessage64。敌方 SpriteCB_AnimFaintOpponent 首回调初始化，每隔两次回调下移8px并清除一行8px图块；玩家每回调下移5px，sprite.y+y2>160后销毁。控制器随后隐藏该位置健康框。新 live 单目标后效用 typed faint event 指定真正倒下者，不从消息推断。

本轮初版错误地把 GiveExp 嵌在倒下脚本里。对原调用链的进一步审查确认：tryfaintmon 返回 moveend，接触特性和持有物先收尾，GiveExp 由后续 HandleFaintedMonActions 调用（battle_util.c:1144、battle_main.c:4435）。因此撤销提前经验结算，濒死视觉/状态清理在原 tryfaintmon 位置完成，经验仍由招式收尾后的既有经验/学招控制器处理。初版通过的定向/native 测试不能证明正确顺序；其日志保留在 invalidated-v1，已确认存活的完整测试进程被显式终止并保留 exit -15，不计入验收。

3新增 tests：原敌方图块行/玩家5px回调；敌方濒死64等待不能被A跳过、隐藏图片/血条后接触阶段仍未发经验、收尾才登记奖励且后续角色PP保持；玩家反冲倒下后隐藏图片/健康框、清除主要异常并同步私有party行、换入后恢复显示。旧 RoughSkin 过量测试保留 damagehp 时完整Bide记录断言，同时修正濒死 cleanup 后Bide已清零的断言。修正后的 live_double_ 定向21通过0失败。

范围限制：仅已接入 live 单目标后效的倒下事件。SubstituteToMon 前置过渡、Unown/Castform等特殊形态坐标、完整 FaintClearSetData volatile/disable/protect 清理与friendship、主技能/药品/残余HP、免疫/旧tail顺序、多目标/多段/Explosion、NoAnimations、完整monbg及原CPU/framebuffer差分尚未验收。不能将本轮当作完整战斗或完整复刻已完成。

完整监督163666 exit0：2584通过/0失败/11忽略，193.01s（监督 193.17s），9源码hash一致；Linux build15.61s / Web wasm check3.82s exit0。定向21通过0失败0.98s。

Native v57私有存档经 Route14 Twins 原交互/菜单，受控 Water Gun/Growl/速度，614回调，濒死pause64；敌方图块行裁剪/下沉后隐藏其图片和健康框，Contact及FaintRegistration前经验仍未登记，AfterHit才出现既有经验提示，partner PP40保持，逐回调LCG检查，濒死控制器每步仅VBlank。三张PNG已实际目视。binary SHA256 e17b2820ea039cd699acda3f0a0f5830e76ca4c33d17ac95055df885a8522138；原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。Charizard Water Gun是非法受控fixture，不是自然通关证据。

证据 acceptance.json/source.diff/full/focused/native协议与PNG；未提交、部署或修改原档。完整剧情/活动/全部Dotzuki平台仍待完成。
