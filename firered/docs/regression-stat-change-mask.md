# 原作能力变化色带与精灵窗口

2026-10-12，证据 assets/recreation-stat-change-mask/。上一阶段General_StatsChange占位任务已替换为原AnimTask_StatsChange选择器与StatsChangeAnimation回调。原animationData.animArg由双打多能力控制器传入：+1=15..21、-1=22..28、+2=39..45、-2=46..52，多项55..58。映射原stat颜色顺序与剧烈/下降标志；无效参数按原default立即销毁，不显示默认颜色。原C函数逐字提取执行60参数案例，四角色×可见/不可见队友480组合均核对；无效参数初版对照失败促成修正，失败证据保留。

原stat.png、两张32×32 tilemap和8组pal提取成131072个原索引与RGB555色，保留h/v flip，不生成或重画素材。BG1调色盘8按原LoadCompressedPalette写入共享base/faded，后续按drawn palette读取。OBJ-window只显示原角色不透明像素内的色带；上升X0/Y每callback+3，下降X64/Y每callback-3；正常alpha0→10每两callback一次、hold20、10→0每两callback一次，剧烈0→13/hold30/13→0。归零先ResetBattleAnimBg，再下一callback清理窗口、混色与mask copy/队友priority并销毁。Step3原C四升降/剧烈组合288callbacks逐行比较scroll/alpha/phase/counter/hold/reset/death，无Random。

原CreateInvisibleSpriteCopy复制当前角色图像作OBJ-window。单打与双打绘制共用原mask；双打actor0或3且伙伴可见时BG1 priority1、伙伴OBJ priority由2降到1，色带不覆盖更前面的伙伴；清理后恢复。renderer专项验证透明像素、窗口之外field与更前队友区域保持。其他同时运行的GPU窗口/VRAM别名、跨动画singleton与本控制器之外的特殊mask任务仍未覆盖。

General原Task_ClearBitWhenBattleTableAnimDone priority10内创建Stats priority5，因此创建帧Init后新task在下一帧才Step1。cleanup时priority5的死亡在同次RunTasks中可被priority10脚本读取。原task.c/task.h未修改宿主机探针证明creation G、后续SG、death同帧G结束。初版错误沿用普通move的创建帧Step1和延后死亡，完整2638测试曾通过，但被source调度证据否定；before-general-task-order-fix保存初版源码/full/native，不作为最终验收。最终修正保留总时长normal64/sharp86且setup/声音移到正确后续帧；三个专项通过0失败0.04s。一次更新测试漏加Step1 tick造成对照失败，补正setup次数后通过，未放宽原轨迹断言。

最终完整监督183796/子183797 exit0：2638通过/0失败/11忽略192.87s（监督193.10s），22源码/素材/fixture/提取工具hash当前一致。Linux build8.57s/Web wasm check2.80s通过。原C选择器/Step3、原task调度、源码差异与完整/专项/build日志均保存。

独立v57存档副本正常Twins菜单，CosmicPower movie252观察，GeneralStats64callbacks/62个drawn mask观察，alpha峰值10，原232能力提升音效由Step2发出。两能力仍在原顺序(0,0)→(1,0)→(1,1)，两个typed提示各65callbacks（64wait加交接），HP177/47、actorPP9/partnerPP40保持。765个单帧protocol步进LCG/rng_calls精确一致，每步只一个VBlank draw。native driver198981正常结束，binary 17f3c5acd51ec4a907c994e979ecfbf6ca45b5bff87c2afcafd87ac4afd1c7bc；原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变。

check-mask-framebuffer.py从原Charizard/Oddish PNG透明索引、原back coordinates、stat PNG/tilemap/pal独立重组：10采样帧，每帧26880field pixels（其中2147个mask pixels），mask内外与伙伴遮挡全零差异。实际查看alpha4/10/5与恢复后的DEFENSE提示4张PNG。Cosmic背景13采样帧仍吻合，结束后恢复terrain。混色比较采用mGBA默认32位mColorMix5Bit的RGB555展开后混色语义，依据官方源码 https://github.com/mgba-emu/mgba/blob/master/include/mgba-util/image.h 。不能据此宣称原GBA硬件RGB555域精度、ARM绝对帧或完整原CPU/GPU一致。

下一步补单项能力提升/降低原控制器与其他状态招式，扩展General任务调度所有权，继续自然剧情/活动及全平台验证。当前色带不再占位，但完整复刻尚未完成。无提交、合并、发布或原始存档修改。
