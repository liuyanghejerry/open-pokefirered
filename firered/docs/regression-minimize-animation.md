# Minimize 缩小、残影与恢复动画

2026-10-13，阶段证据 `assets/recreation-minimize-animation/`。本阶段将 `AnimTask_Minimize` 从占位任务替换为原作的状态机，并接入单打、双打的本体与残影绘制。上一阶段的 Minimized 标记和 Stomp 倍率另见 `regression-minimize-volatile.md`。

原 `battle_anim_effects_2.c` 的初始化、父任务、残影创建及残影回调四个函数逐字提取为可执行 C oracle，源码及函数 hash、编译日志保留。四个 native actor × 四种 back/front Y offset × 151 parent callbacks 共 2,416 行，Rust 比较逻辑状态、绘制快照、matrix、脚底偏移、clone matrix/offset/subpriority/remaining/serial、销毁时间。此为原 C 函数在 host sprite/matrix 桩上的执行，不能称原 ARM/OAM 截图。

三轮缩小每轮 32 回调、matrix 每次 +40；counter 0/3/6 在父 matrix 更新前创建残影。残影冻结旧 matrix 与 y2，子回调寿命 16；子回调在绘制快照前推进，新生残影从下一帧可见，销毁帧不再绘制。第二、三轮前恢复 matrix256/y2=0，第三轮后停留33回调、16次每次−80恢复、最后一次销毁。普通 move interpreter 创建时执行首回调，parent总151回调，waitforvisualfinish/blendoff/end在第152帧完成，无额外动画 RNG。

本体及 normal64×64残影使用 ObjAffineSet 的直接 Q8 matrix；从原 back/front 坐标计算 `height=64−2*y_offset`，缩小时补偿 y2 保持脚底。双打按 native subpriority30/40/20/50；残影 ordinal 每次降低 subpriority，原本体与首残影同级时本体先占 OAM。半透明 OBJ 只将最前的一个 OBJ 与 OBJ 以下的 BG 混色，不能将残影依次混入其它残影或本体。当前比较沿用 mGBA 默认32位展开颜色混色域，不宣称 GBA 硬件 RGB555 域精度。双打遮挡使用实际替身/普通/闪光图片，隐藏和半无敌对象不参与通常遮挡。

新增三个专项：四个 actor/四种Yoffset的C逐回调对照、四个 actor 的 interpreter 创建/快照/视觉计数门、四个 actor 的直接 matrix/透明边缘/OAM先后/BG混色。原有三项 Minimize 标记/清理/Stomp 伤害与 RNG 对照仍保留。新增混色测试最初写错量化后的预期颜色，首次完整回归2644通过/1失败/11忽略，失败证据保留于 `before-test-color-fix/`；修正预期后单项通过，完整重跑结果见 acceptance。

Linux debug-server build 22.47s、Web wasm check31.99s通过。使用原 v57 checkpoint 的私有副本、正常 Route14 Twins 菜单，Minimize观察152帧，之后General Evasion64帧/62mask观察，提示等待65回调，Evasion0→1；HP177/47、PP9/40保持。原checkpoint SHA256 `9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120` 未变。native binary `6ed4d5af719652211838af547ec88703ef835fd0140bfcbc9ce6fa149a374c78`，driver2680719正常结束。

从原Charizard/Oddish PNG和原back coordinates独立复算12个动画采样帧的本体/残影/伙伴遮挡，与当前terrain及既有颜色域组合，每帧26880field pixels，全部零差异；10个后续闪避色带采样帧每帧26880field pixels/2147mask pixels也全零差异。481次单帧协议推进验证LCG/rng_calls，各阶段只一次VBlank Random。实际查看三残影、第三轮停留的最小本体、恢复及EVASION提示截图。像素checker初次误把back origin减1，其失败结果另存，改回原坐标后通过；未以改动渲染器迎合checker。

尚未验收：AllocOamMatrix/CloneBattlerSprite资源耗尽分支；原未赋值task data15导致的sprite-ID别名写入；原ARM绝对帧/GPU寄存器与硬件混色；单打实际截图（已接入共同绘制但仅双打做存档实机像素核对），单打Minimized/Stomp机制、全部服从/调用组合及其它动画、剧情/活动/平台。完整复刻目标仍未完成。没有提交、合并、部署或修改原存档。


最终完整监督2742840/子2742842 exit0：2645通过/0失败/11忽略，测试246.05s（监督246.25s），监督记录的全部源码/素材hash与当前一致。acceptance/source.diff、C oracle和fixture、首轮失败及修正后的完整日志、Linux/Web日志、存档副本协议PNG及三项像素/RNG检查均保留。
