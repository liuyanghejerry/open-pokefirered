# 特效背景原调色盘与延迟加载

2026-10-12，证据 assets/recreation-effect-bg-palette/。原LoadMoveBg（battle_anim.c:1102）解压到screen26/char2并加载调色盘BG2（调色盘编号2）；battle_bg.c sBattleBgTemplates显示这个图层是BG3。此前converter注释称BG2，renderer把effect背景当成BG8/9“plates”，实际8/9用于monbg副本，已纠正这个区分。

逐原27组PNG索引/tilemap高4位验证，240×112可见非透明区域共725760 pixels均bank2；bank0只在不可见/空padding图块。converter逐可见opaque像素assert bank2，并在move_anim_bgs.json写palette_bank2，MoveAnimBg公开该字段。重新独立提取27背景后RGBA payload逐字节完全不变（SHA2565a00bac628c9c1f1a8672066948fee8c9293829b27642e614c4247f240edd113），只更改元数据；未绘制或重采样原图。

单打effect背景从实际共享bank2读取最终色，移除错误F_PAL_ANIM1/2 walk叠加；双打以前只画普通terrain，本轮补实际effect背景、bank2颜色与现有hardware黑色dip，然后才monbg copies/OBJ/HUD。F_PAL_BG选择1/2/3可染effect背景，F_PAL_ANIM8/9不能染它。Some(BG_NONE=0)也是真正dark图，不能按None当默认terrain。

原Task_FadeToBg先out→state2→LoadMoveBg或LoadDefaultBg，再in；旧port command立刻替换图。本轮保存pending target、黑色out leg维持旧图，out_done之后才加载；changebg立即加载。LoadMoveBg重载bank2解除旧blend；default重载1..3。既有18/36近似hardware时序未宣称与ROM绝对callbacks对齐。源normal/background palette owner跨动画、硬件Fade与software互斥、精确GPU/DMA/tilemap scroll仍待验证。

3新tests：27背景bank2及8/9不能染它；保持旧图到黑色再切换/只重置bank2/不消耗RNG；restore过out后清field1..3、保留bank8。focused-new3通过0失败0.00s。已有bg_switch测试原即时Some3期望被原task加载顺序否定，改首帧None并保留pending3检查，加入原script使用的waitbgfadein来验证真正完成恢复；fromset测试同样先验证target选择，再等load后验证visible bg，不以短delay结束未完成后台任务。focused-bg18通过0失败0.94s。

完整effect背景依然有原task动画未移植，例如Psychic背景滚动/调色循环、其他Sky/DeepSea/Hyperspace等；本轮只验收原图片/bank读取和基础切换，不以静态图代替完整特效验收。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。

完整监督2921104/子2921105 exit0：2627通过/0失败/11忽略201.76s（监督含编译213.03s），13源码/素材/元数据hash当前一致；Linux build27.29s/Web wasm check36.26s完成。

Native独立v57正常Route14 Twins菜单：RolePlay705callbacks/144movie，SkillSwap788callbacks/191movie；success/cure各65typed、HP177/47/partnerPP40保持、旧BRN到cure结束才更新。SkillSwap movie18为旧terrain暗化、30为新Psychic图fade-in、42/78/102/150完整原图，6movie及success/cure/icon3PNG实际查看；无OBJ/HUD的112,0..240,12共1536pixels与原BG_PSYCHIC RGBA逐字节完全相同，见background-framebuffer-check。Role alpha10/icon两PNG查看，两个流程最终field0..112与上一阶段完全一致、没有残留特效/染色。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 6dc47899432c29f04756a3c1673b0ac08c1d0028569d08fcf7767dbe16320b84，两driver/native退出。受控队伍/能力/状态/速度非自然取得或整屏ROM framebuffer证明。

初次编辑脚本匹配到了convert.py另一处相同代码而assert退出，尚未写生产文件；改为只定位extract_move_anim_bgs函数后成功，先后独立提取都证明RGBA不变。source.diff/元数据/生成目录/源码bank audit/完整与focused日志/native协议PNG/acceptance全部保留；完整复刻goal继续。
