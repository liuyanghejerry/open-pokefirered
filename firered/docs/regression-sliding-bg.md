# 原作 StartSlidingBg 与首屏 tilemap

2026-10-12，证据 assets/recreation-sliding-bg/。上轮Psychic调色循环验收之后，继续移植原battle_anim_utility_funcs.c:665–697的独立背景滑动任务。ToggleBg3Mode(false)切BG3 screen-size0（256×256）/overflow1，停止时恢复screen-size1（512×256）/overflow0。原初始化立即DestroyAnimVisualTask，同时CreateTask(UpdateSlidingBg,5)，因此后台子任务visual count0并固定priority5；原脚本初始化priority仅2/5，子callback位于同帧后续RunTasks。本移植补首callback，faded palette与scroll在各自drawn快照传输后绘制。

速度与累加器均signed16，累加使用wrapping_add，再以有符号>>8更新BG3 X/Y，保留accumulator低8位。敌方且args2非0时速度wrapping_neg并写回args0/1。每callback先累加再检查args7==args3，停止将X/Y清0、恢复大尺寸并移除子任务，不阻塞waitforvisualfinish/end、不消耗Random。跨MoveAnim结束的全局后台owner仍待实现，不以本脚本内运行证明全局所有权。

converter保留原240×112 RGBA与indexed payload，额外提取20张完整32×32首屏，共1310720pixels。屏幕字节高4位保留原palette bank，低4位保留原索引；保留native tile h/v flip。短1280字节tilemap不伪造尚未上传的VRAM尾，不生成完整首屏。4096字节Fissure只保存首块，用于screen-size0；第二块/大尺寸完整VRAM alias尚待实现。完整首屏支持原所有StartSlidingBg的10种背景变体（Drill/Highspeed/Thunder/Cosmic/Sky/Bug），垂直滚动背景全256行与水平背景可见112行均只有bank2不透明像素。bank0填充区保留索引但当前renderer未迁移其512色全盘内容，未宣称该区域全GPU实现。

MoveAnim保存logical/drawn scroll与screen-mode，single/double共用effect_background_pixel，以(x+BG3_X,y+BG3_Y)对256取模，从完整原索引读取drawn palette2。停止后的下一drawn帧恢复原静态可见索引。debug double anim新增background/bg_scroll用于实机验证，未改变用户交互。

原两个C函数逐字提取，原task.h与host scalar/task/BG stubs执行48组（4原battler IDs×2反向参数×6速度，包括-2304/768、0/128、-256/0、1536/0、32767/-32768、129/-129），每组301callbacks，第301以FFFF停止。14448行原C fixture与Rust逐行比较X/Y、累加器、task存活、尺寸、priority和visual count；包括正负小数与signed16溢出。另验证full-screen边缘/取模/颜色与停止后snapshot恢复、初始已stop/不阻塞end。3专项test通过0失败0.04s。初次test编译2次失败仅为测试中double_participants三元组字段/DB借用生命周期，已修正并保留失败日志，未调整生产行为或放宽assert。

verify-fullscreens.py独立按原PNG坐标与native tilemap h/v flip/bank逐像素复算，20屏1310720pixels无差异，screen-pixel-roundtrip.json记录源tilemap哈希。full-screen-audit.json证明原脚本滚动实际露出的像素bank2，RGBA hash5a00bac628c9c1f1a8672066948fee8c9293829b27642e614c4247f240edd113未变。首次提取对整个屏幕强制bank2被Highspeed下方真实bank0填充否定，生产改为保留原bank而非重染，converter只在全部compose成功后写asset，失败时未写生产asset。

完整测试及实机结果见下方最终验收。剩余完整GPU/512palette/第二screen与VRAM尾、其他背景任务/动画、自然剧情/活动、所有平台均未证明完成，完整复刻goal继续；无提交/合并/部署或原档修改。


最终验收：完整监督3722772/子3722773 exit0，2633通过/0失败/11忽略199.70s（监督199.92s），16源码/素材/fixture hashes当前一致。Linux build27.43s/Web wasm check9.71s通过；原RGBA与可见indexed payload与上一阶段hash一致。

Native独立原v57存档副本，Twins正常菜单，Thunder256 animation observations，Aeroblast213 observations，均见small-screen滚动、restorebg之后scroll归零/恢复普通背景，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变；所有driver已退出，最终binary/hash在acceptance/native result中记录。原1280短map/第二screen/跨动画全局owner尚未验证。

check-native-framebuffer.py：区域(112,0,240,12)每帧1536pixels，Aeroblast11个采样帧原screen(x+X,y+Y)与RGB555 palette完全吻合。Thunder原script还有F_PAL_BG→RGB_BLACK fade，首次假定未染原色的checker失败，已保留候选差异；按原RGB555 signed blend公式枚举17合法系数，4个非全黑样本分别match4/10/4/0并各自有不同scroll。另5全黑样本不作位置证明；6帧有Lightning OBJ覆盖，差异像素保留而未删区域。这里证明可见index/坐标和颜色，不证明源CPU绝对帧/所有任务（InvertScreenColor等仍待移植）。Thunder移动中与Aeroblast移动中/after PNG实际查看，恢复原terrain。

验证脚本失败均保留：Thunder/AerialAce目标选择原phase为target，初版脚本漏确认，仅修正driver；AerialAce原script根本不调用SetSkyBg，选错场景后保留证据并改用Aeroblast；Aeroblast首次只认Move_AEROBLAST label，call切到SetSkyBg导致driver提前认为动画结束，修正为跟随整个动画后正常通过，并非游戏提前结束。此前commentary的“子程序前提前结束”已被当前source/protocol证据纠正。

CosmicPower原正常双打流程：效果stage由旧即时状态分支提交，msg停在CHARIZARD used COSMIC POWER、live_strike/anim均None，无法进入本次滚动task；driver2500 observations后自然AssertionError终止。之后尝试主动SIGINT时PID已missing，未发送任何信号；validation-gap/log/protocol保留。双打StatStage/MultiBoost当前单元测试只证即时stage变化（double_battle.rs:5199/5205与effect_id_self_boosts_apply），不证招式movie，下一阶段必须补原控制器时序与CosmicPower半像素背景实机。此缺口没有被替换为“完成全动画”。

acceptance/source.diff/原C及fixture/独立screen复算/native协议PNG/失败档案全部保存，完整复刻继续；所有剧情/活动/全平台以及完整GPU/其它动画均未验收，无提交/合并/发布/原档修改。
