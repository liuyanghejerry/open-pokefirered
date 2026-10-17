# 双打命中结果消息等待回归

2026-10-12，证据目录 `assets/recreation-double-hit-result-waits/`。

## 原作依据

原作 `data/battle_scripts_1.s:239–272 BattleScript_EffectHit` 要求 datahpupdate → critmessage → waitmessage B_WAIT_TIME_LONG → resultmessage → waitmessage B_WAIT_TIME_LONG → seteffectwithchance → tryfaintmon → moveend。`battle_script_commands.c:1870–1881 Cmd_critmessage` 仅有要害且有效命中时设置 MSG_DISPLAY；`:1930–2016 Cmd_resultmessage` 无提示时清除此标记；`:2041–2060 Cmd_waitmessage` 只在控制器空闲时累加 pause，达到64即推进，无MSG_DISPLAY则跳过。

## 实现

将 apply_prepared_strike 拆为 commit_strike_hp 和 finish_strike_effects，中间保存 CommittedDoubleStrike：真实HP/替身HP、伤害记录先提交；要害标志、结果文本、替身命中上下文保留，状态附加、反伤/吸血、接触特性、道具与 faint pass 等到两种结果提示完成后再运行。Standalone仍同步组合两段并按原顺序排消息，避免改动其现有API。

Live驱动新增 CriticalRegister/CriticalWait、ResultRegister/ResultWait 和 Effects。每个实际结果独立注册打印器并等待64；没有对应提示时不制造等待。控制器期间按键不能直接 page()，后续行动仍挂 pending_turn。增加 caption/revealed/typed等调试信息，以便逐回调观察。

BattleLearnPage 新增只读 script_wait_finished 查询。完整消息页面的 Ready 还有自己的返回回调，但招式中途的 waitmessage 应在第64次计数时推进；live结果控制器因此在 Ready 当回调即可推进，不额外等待整段页面返回。既有页面使用方式保留。

## 验证

3个新增测试：固定原LCG seed7，THUNDER_PUNCH对Water/STATIC目标真实产生要害+效果拔群，两段完整文字后各65回调（控制器1+wait64），按住A不能跳过，期间RNG/双方状态/伙伴PP不变，最后才执行rider/STATIC；seed1普通SCRATCH无要害且中性，两个等待均跳过；替身破裂保存原命中替身标记，提示等待结束后仍阻挡目标附加状态和STATIC。既有FLAIL→STATIC测试改为明确验证DataHp已提交，但直到结果等待后才滚STATIC。

首轮 focused 8通过/1失败：typed回调计数66，而预期65；定位到误等完整页面Ready返回回调，修正命令完成边界后 focused9通过/0失败0.37s。最终全量监督2438506 exit0：2571通过/0失败/11忽略，212.60s（监督220.86s），9源码hash一致。Linux build exit0 8.14s；Web wasm check exit0 9.45s；未修改golden。

Native受控v57私有副本移除Twins defeated marker，将lead设WATER_GUN/满HP和partner GROWL、加速度，经正常Route14交互/菜单到首击。连续441回调中，HP61先在DataHp提交为0，然后显示效果拔群。完整结果文字后恰65回调，结果register/wait期间仅1VBlank RNG/回调，逐步raw LCG核对；partner PP40保持，之后到Effects再到AfterHit。此次无要害，CriticalWait实际提示计数0，要害路径由上述seed7 component覆盖。result-full-text.png实际目视：敌方血条空、人物仍在、效果拔群提示完整。binary SHA256 e7ddb39da3fe9e7fdadce7e9787a5956055d364069215892968bf0b567b5ae9a；源checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，私有native进程已关闭。WATER_GUN/Charizard等为受控fixture，不声称自然合法获得。

## 仍未完成

本轮是已接入的live单目标命中路径；副作用、faint/contact/items仍在结果等待后的一个Effects阶段集中运行，需继续拆附加状态提示、faint动画、接触/道具脚本的等待边界。多目标、连续命中、Explosion和状态强化动画仍缺控制器；Substitute fade、effectivenesssound/hitanimation、monbg/BG、特殊固定伤害独立脚本时序和原CPU/帧缓冲逐帧oracle也未验收。完整剧情/活动和所有Dotzuki平台的复刻goal继续，未提交/部署或改用户原档。
