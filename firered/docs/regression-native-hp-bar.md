# 共享原作健康条整数/Q8 推进与图块绘制

2026-10-13，证据 `assets/recreation-native-hp-bar/`。上一阶段已按controller结束提交HP，但单打仍每帧maxHP/32推进，本阶段替换这个近似，补齐健康条图块的像素级推进及颜色。

从原battle_interface.c逐字提取CalcNewBarValue、CalcBarFilledPixels，原C整数类型/Q宏在host编译执行。113种合法端点组合、7613行逐callback返回值/current/shown/filled pixels，与Rust逐行相同；覆盖max1/2/3/7/15/24/47/48/49/100/180/714/1000，另有65535边界小步组合、扣血/回血/不变和terminal -1。不是ARM task或OAM执行oracle。

既有DoubleHpBar原整数/Q8内核搬到共享hp_bar模块，生产body仅改名与可见性，规范化hash一致。双方沿用同一算法：max<48用Q8 increment=(max<<8)/48，扣血显示ceil、回血显示floor；max>=48每次1HP，达到endpoint的那次仍是普通返回，下一次才terminal。单打保留hp_anim的API元组，另保存native累加器，旧self-hit/AI heal/普通hit等滚动入口统一接入。零差值的普通成功hit仍保留实际healthbar controller终止callback；Substitute文字controller另待移植。

原filled pixels来自native current值，不从已经取整的shownHP反算。比如15HP首回调shown仍15、fill47；第24回调shown8但fill24，必须按pixel50%边界切yellow。共享renderer按filled>24 green、>9 yellow，否则red；固定HP条也使用整数filled边界。6个8×8图块按原tile0..8加载。HP条RGB由gbagfx素材RGB回到RGB555再按(v<<3)|(v>>2)展开，修正原不透明HP图块部分通道差1的问题，单/双打共享绘制路径一起修正。

新增C原函数逐行对照和5个关键render采样专项，既有Double healthbar数值专项通过；RGB555修正后新增/既有healthbar颜色共3项专项通过。render关注shown不变时pixel变化和24/9边界，不以rounded HP代替pixel。原C源码及函数hash、C probe/compile/results/fixture、PNG/PAL hash保存。

首次完整2657通过/0失败/11忽略269.98s，但独立源PNG/PAL截图核对否定了旧颜色域：8个采样每帧384pixel有222–240处通道差1。没有将checker降级到旧输出；修正共享HP图块RGB555展开，更新源图块测试对应的颜色展开预期，checker仍使用原PNG/PAL及原C边界。首轮完整/native/失败像素检查保存在before-native-palette-expansion，再重跑完整与实机。最终完整结果见acceptance。最终Linux build8.02s/Web wasm check9.63s通过。

原v57checkpoint的私有副本、真实Route1 Pidgey3遭遇/FIGHT/Tackle：maxHP15，Q8进度48次、terminal49次，旧实机15次整数HP跳动已替换；模型仍在健康条全部完成及controller终止交接时保持15，下一个script callback才提交0。初始/47/25/24/10/9/1/0 pixel八个采样，逐callback current/shown/pixels全部与原C相同；8帧各384pixel按原healthbox_elements.png、healthbar.pal、tile offsets3/47/56及RGB555展开独立复算，全部零差异。

182次实际单帧协议推进（bar49、hit10、animation/script123）LCG/rng_calls均一次VBlank，没有额外HP算法Random。实际查看green25/yellow24边界和red9截图、controller-ready/commit截图。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，最终binary/driver记录见acceptance。

验收为共享健康条原整数/Q8数学、单打实际callback进度、正常6图块像素及颜色；未新增原ARM绝对frame或所有OAM/调色板/flash路径证明，HP标签、其它healthbox/UI素材的颜色域尚未全部统一。状态riders、crit/result/secondary/contact/faint/recoil/drain仍有合并或提前提交，连击/Explosion/Substitute文字/特殊controller亦待继续；全部动画/主线/二周目/活动/交付平台最终验收未完成。完整复刻目标活动，无提交、合并、部署或原档修改。


最终完整监督809152/子809156 exit0：2657通过/0失败/11忽略225.14s（监督225.44s），监督记录包含共享hp_bar/lib/fixture/oracle及原源码/素材，当前hash全部一致。最终native binary ca12b80978122e1a3a382e00d5e61b6623d866dbdd6ed5bd286cbca787c14761，driver886552正常结束。acceptance/source.diff、源码/PNG/PAL provenance、113case C oracle/fixture、共享内核搬移hash、专项/两轮完整与build日志、独立pixel/RNG检查、原档副本协议PNG均保留。
