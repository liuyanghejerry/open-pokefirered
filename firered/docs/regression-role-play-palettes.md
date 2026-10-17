# Role Play 目标调色与 monbg 复制

2026-10-12，证据 assets/recreation-role-play-palettes/。原battle_anim_utility_funcs.c:53–63/171–215：BlendBattleAnimPal按selector选BG/OBJ及高位四实际battler，StartBlendAnimSpriteColor立即调用一次step；counter等于delay才写当前系数，再向target走一步，写到target时销毁。0→16/delay2与反向均50个后续回调；最终颜色在task结束后保留。旧port只Fixed等待，无颜色写入。

新增BattlePal typed callback、BG/各实际battler palette状态和下一frame视图，正常BlendBattleAnimPal的selector支持attacker/target/partner与绝对四battler，delay0 init即写（start==end时当场结束）；不使用PaletteFade单例替代，不耗Random。BlendBattleAnimPalExclude/BlendParticle仍沿用既有Fixed任务，未算完成。

原Cmd_monbg remap0→2/1→3：实际attacker或target及可见partner分别搬入BG（native id1/2→BG1/palette8，id0/3→BG2/palette9），隐藏OBJ、normal跟随位置并由Task_InitUpdateMonBg持续拷贝faded OBJ palette。clearmonbg先显示OBJ，清理任务稍后释放BG。新增两份MonBgCopy/current-drawn视图/OBJ隐藏，单打与双打绘制实际背景copy，copy palette先读取旧OBJ颜色再在下一frame显示，符合RolePlay同priority先创建的copy task先于调色task。静态版本无任务/不持续拷贝。保留既有ROM探针对齐的clear三回调gate，不将delay缩短。

双打以前没应用script field fade，本轮在monbg/OBJ之前对field palette实施原BG1..3黑色渐变，复制的mon在BG8/9不应一起变黑。RolePlay附加轮廓混色BG快照现在包括这些真实mon BG copies，避免初alpha0轮廓抹掉使用者图像。正常BG1/2同priority2以BG1在前；OBJ仍按既有rank排序。

4新tests：32actor/target/正反渐变case逐callback验证0..16写入、50回调、任务后最终色保留与旧palette transfer、delay0等于target即退；64actor/target/role的真实partner/bank/hidden与先恢复OBJ后释放BG；模拟RolePlay同侧partner复制faded OBJ多一callback的palette变化直到白色、不耗Random。focused native-monbg2通过0失败0.00s、battle-pal1通过0失败0.00s；已有monbg两项0失败。

尚未验收：完整VRAM/tilemap复制、资源/OAM缺位、精确monbg priority随其他命令变化、多个同盘task与PaletteFade/复制任务调度覆盖、背景图案bank8/9替换、静态copy/变身替换tile语义、所有特殊种类personality、Substitute/残余与完整原CPU/framebuffer。动画背景/角色高度等其他原作差异仍需逐项审查。本轮不把完整RolePlay动画或全部monbg语义当作完成。完整剧情/活动/全平台目标继续，无提交/部署/原档修改。

Native私有v57 Route14 Twins RolePlay正常菜单向己方Seaking取得WaterVeil，705callbacks/144movie，轮廓39frames53..91（alpha0..9各3、10共9）；轮廓期间actual ids0/2分别BG9/BG8，原OBJ隐藏。source背面图mask内1119个可见target像素均RGB255/255/255，最终field0..112与上一阶段完全一致；7轮廓与success/cure/icon3PNG已目视。两个caption各65typed，HP177/47/partnerPP40保持，旧BRN至治愈等待结束后消失。binary 0f7da5572bee81af4c9d85a302a4ef641a1072dfdcc941b7650b98d90279526b，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。独立native退出；受控队伍/能力/状态/速度非自然获取或完整ROM逐frame图像证明。

首full监督1516179/子1516180运行中outer exec exit143，随后两PID及占用精确test log的进程均不存在、没有terminal文件，未计验收；interrupted-run-1保留部分日志/元数据/观察。确认无旧进程后以独立session监督1561213/子1561214重跑，最终结果待terminal确认。Linux build29.58s/Web wasm check8.65s已完成。

重跑1561213/子1561214完整2615通过/0失败/11忽略193.89s，exit0（194.06s），保留completed-before-priority-fix。随后对照发现monbg重置BG1/2 priority2，RolePlay轮廓初始化也应读取该重置值；对4实际使用者/4目标组合补test验证，生产修正仅轮廓priority查询。focused-priority1通过0失败0.00s。最终完整监督1627467启动，新binary Linux build12.22s/Web wasm check13.85s完成，旧native存为native-before-priority-fix，新native重跑。最终结果见下。

最终监督1627467/子1627468 exit0：2616通过/0失败/11忽略210.30s（监督217.22s），九源码hash一致。Linux-final12.22s/Web-final13.85s完成。新native ally705callbacks、enemy464callbacks，均144movie/39轮廓frames和success65typed；ally另cure65typed清BRN，enemy复制原Charmander BLAZE但Burn/BRN保持、cure0，原NPC能力与HP不变。两份独立v57原checksum未变，driver/native均退出。最后binary a2ac71eb54fb364885410cd6cdaa8e525ed6cc42df2b79d95ff2f60d1874dbc0。ally所有PNG与已目视旧binary产物逐字节相同，final二进制图再核对1119白色mask像素与最终场景一致；enemy alpha0/10、matrix128/1280、成功caption/Burn retained5PNG实际查看，见原Charmander染白后恢复。enemy验证脚本继承的scope细文案有免疫流程措辞，报告按真实assert/cure0数据明确为不治愈，并修正后续运行文案；原result行为数据未改。

本轮基础palette/monbg及默认priority链已实现；全部命令变体/特殊形态/共享GPU覆盖/原CPU framebuffer与全游戏交付仍未证明，完整复刻目标保持。
