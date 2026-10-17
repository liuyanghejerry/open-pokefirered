# 双打多能力提升控制器

2026-10-12，证据 assets/recreation-double-multi-boost/。上轮正常双打CosmicPower出现能力数值即时改变、没有MoveAnim的缺口。本轮按原battle_scripts_1.s的EffectCosmicPower/BulkUp/CalmMind/DragonDance接入共同流程：attackstring/PP之后检查两项上限；至少一项可提升时先完整招式movie，随后General_StatsChange控制器返回，再依原顺序逐项statbuffchange/printfromtable/waitmessage64。两项满时跳过所有movie、pause32、原“stats won't/go any higher!”提示等待64。原单能力提升EffectStatUp是先statbuffchange再attackanimation，与multi不同，尚未迁移，不在此混用。

新增StatBoostAction与BoostGraphical/Controller/Apply/CaptionRegister/Wait阶段，保留能力到达提交callback前的旧值，各项满时跳过该项提示。已有apply_stage执行实际delta，新controller采用原前缀与两行rose提示。Substitute按既有原任务先换回本体、播放招式、恢复替身，之后stats；HP/PP/队友行动冻结到此controller返回，能力immunity扫描后归还当前消息/行动流程。原非live接口仍保持既有即时效果，用于已有逻辑API；未以它代替用户运行时movie。

General_StatsChange现在作为独立动画控制器阶段启动，native arg选择保留于stat_boost.graphical_arg（两项可变55，单项STAT_ANIM_PLUS1-1+statid），四原battler IDs绑定actor与self-target。**AnimTask_StatsChange仍是既有fallback任务，原色带/BG窗口回调与animationData.animArg消费尚未移植**，本轮不会把空占位效果或其时长称为原作图形验收。下一阶段必须补battle_anim_status_effects.c:455与AnimTask_StatChange及实际素材/窗口/palette，同样不能以多能力流程收尾宣称所有状态招式或全moveend/item完成。

2专项tests通过0失败2.16s：四moves×四native roles×三cap状态（均未满、第一项满、两项满）共48组合，movie/General阶段不提交数值、逐项提交与65typed控制器（64wait加交接）、满能力32pause/单failure提示、原actorPP仅扣1与全部HP保持；另原替身out/back/controller期间保持旧stage与subHP。既有非liveeffect_id_self_boosts_apply通过1/0。源五段script逐字摘录及battle_script_commands/animationData/stat-string hashes保留，未运行原ARM script或GPU；证据不能推出GeneralStats图形完成。

完整回归/存档副本实机结果见下方最终验收。剩余单能力升降/其他状态movie、GeneralStats完整原callback、完整GPU/framebuffer、自然剧情/活动与所有平台均未证明；完整复刻goal继续。无提交/合并/部署/原档修改。


最终验收：完整监督4009082/子4009083 exit0，2635通过/0失败/11忽略193.87s（监督194.11s），16源码/素材/fixture hashes当前一致。Linux build18.72s/Web wasm check4.82s通过。原stat图形任务仍占位，这次完整回归通过不能消除该缺口。

独立原v57正常Twins菜单：CosmicPower招式movie252 observations、GeneralStats占位控制器27callbacks，stage顺序严格(0,0)→(1,0)→(1,1)，两个typed caption各65callbacks。动画及General控制器期间两stage仍0；HP177/47保持，actorPP10→9、partnerPP40保持。debug原生四锚点actor/self-target；native driver4021229正常退出，binary/hash见acceptance，原checkpoint精确hash见下段。

原checkpoint精确SHA256：9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120，当前原档未改动。半像素滑动187连续小屏观察X=0，Y增量严格0/1交替，每2callback1pixel。13个可见Cosmic背景采样帧、每1536pixels与原screen指数/原RGB555及源black blend公式完全吻合；完整17系数候选差异保留，黑到全0不作为位置证明。原恢复terrain、两行DEFENSE/SP.DEF rose captions与movie84/192及after5张PNG实际查看。此为受控native运行及局部framebuffer，不替代自然学习/队伍构建/ROM绝对CPU GPU验收。

native-rng-check独立重读protocol验证728个单帧步进：LCG状态按rng_calls精确演进，Text/UtilityMovie/controller/General占位/Apply/CaptionRegister/Wait每步只一次VBlank draw，数据提交/提示等待不额外消费Random。source.diff、acceptance、source excerpts/hash、focused/full/build日志、native协议PNG、pixels/half-pixel/RNG检查全部保留。

下一项：移植battle_anim_status_effects.c AnimTask_StatsChange→AnimTask_StatChange，传入原animationData.animArg并绘制正确色带/窗口/BG/OBJ，不把当前27callback占位当作原时长；单能力变化不同脚本顺序及其它状态招式也仍待迁移，完整moveend/items/global owners/自然剧情活动和所有平台继续验证。无提交/合并/部署/原档修改，完整复刻goal未完成。
