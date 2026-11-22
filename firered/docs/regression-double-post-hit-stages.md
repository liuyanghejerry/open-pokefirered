# 双打命中后状态、同步、接触与道具分阶段回归

2026-10-12，证据目录 `assets/recreation-double-post-hit-stages/`。

## 原作依据

`battle_script_commands.c:4121–4143 Cmd_moveend` 的目标SYNCHRONIZE → ON_DAMAGE接触特性 → 免疫扫描 → 攻击者SYNCHRONIZE顺序；`data/battle_scripts_1.s` 的状态/特性脚本经 statusanimation / printstring / waitmessage LONG返回，CuteCharm等也有64等待。同步脚本在 waitstate 后才seteffectprimary，不能在产生状态的一瞬间就反射。

## 实现

把 finish_strike_effects 拆成独立rider、user HP、target faint announcement、contact、attacker item和tail helpers。Standalone同步组合，保留旧API及解析顺序。Live单目标新增对应阶段，并在本段产生提示时保存消息、逐条注册打印器，按原 waitmessage64等待之后再续执行下一阶段。仅文本完成不是继续条件，控制器返回和64计数必须完成；无提示不制造等待。

Live rider/contact临时捕获 SynchronizeRequest，在目标/攻击者各自moveend阶段执行。期间不反射状态，也不重放原命中；捕获槽在调用返回后清空。提示等待期间后续接触roll、同步反射、道具与后续行动不提前执行。Shell Bell的record保存在live payload里。调试增加post_resume、cursor、两个sync队列和四人的状态。

## 验证

3新增tests：原seed1的POISON_FANG+SERENE_GRACE实际使目标中毒（30%×2=60%，非必定），目标SYNCHRONIZE等完整状态提示65typed回调(1controller+64wait)后才反射，反射提示也等65后才进入contact；原LCG seed0 SCRATCH→FLAME_BODY实际烧伤攻击者，攻击者SYNCHRONIZE及Shell Bell依次等前面的提示返回，持A不能缩短且等待期RNG/HP/伙伴PP保持；ROUGH_SKIN的hurt提示等待期间Shell Bell不回血。既有FLAIL/crit结果测试加强为明确区分rider阶段和contact阶段。Focused12通过/0失败0.36s。

最终完整监督2832264 exit0：2574通过/0失败/11忽略，204.17s（监督219.01s），9源码hash匹配。Linux build exit0 7.24s；Web wasm check exit0 3.07s；未改golden。抽取helpers后清理新增未用绑定，构建未引入这些变量警告。

Native独立v57副本移除情侣训练师击败marker，设置SCRATCH/GROWL、速度、lead受伤持Shell Bell，经原Route12(19,65)对Gia交互与菜单选择进入双打。NPC原Nidoran的POISON_POINT真实触发，首次idle offset0即通过，没有设置RNG或改NPC能力。580观察回调：Contact阶段恰1VB+1原Random模3，1598598119→2346971945严格LCG2步；完整毒刺提示65typed回调期间只VB、actor HP150和partner PP40不变；到AttackerItem才heal至157。contact-full-text和after-shell-bell两PNG实际目视。binary SHA256 088e1dfd81a0fbb44fda6fe7a2fb9d1327f387608f19d8900dc8496d2a0fa1ad；原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native进程已退出。招式/装备/速度为受控fixture，不声明自然获得。

后续接入的控制器及其回归见[战斗模块](battle-modules.md)。当前仍需验收的交互见[回归待办](RECREATION_TEST_TODO.md)。
