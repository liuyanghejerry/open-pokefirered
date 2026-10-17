# 单打替身绘制、破裂淡出与濒死前换回真身

原单打虽然记录替身HP，却始终绘制宝可梦真身；Move_SUBSTITUTE 的 AnimTask_MonToSubstitute 还落入通用占位任务。现在复用原 front/back 替身RGBA，把图像控制状态与逻辑HP分开：setsubstitute 后保持真身，生成动画加载玩偶后持续显示；破裂的数据HP分支插入 General_SubstituteFade，玩偶淡出及真身回场结束后才显示 vanished 提示；濒死先cry/64 pause，执行 Special_SubstituteToMon，特殊动画结束才SE_FAINT/沉降，再清状态/打印字幕。

Substitute默认中心为玩家(72,80+17)、敌方(176,40+16)，不沿用宿主物种图像偏移/悬浮高度，也不被宿主闪光配色重染。玩家玩偶取消旧body-origin的+1/-1抵消习惯，避免默认位置上移1px。动画临时picture/offset/alpha读实际drawn通道，保持AnimateSprites/RunTasks后的OAM一帧延迟；完成后保存图像选择，换人重置显示覆盖值，濒死转换不提前清替身HP。

新增真实 MonToSubstitute task：准备矩阵，9次xscale+=0x60/yscale-=0xD，隐藏并重载玩偶；玩偶(-200y,+200x)下落，velocity+=112，进入视野才x2=0，到地面后velocity-=0x800弹起，再落地。两次SE_M_BUBBLE2。矩阵与图像透明度都是逐battler数据并保存drawn版本，单/双打渲染接入；不是固定时长替代任务。破裂的monbg copy也使用玩偶图/默认Y，按原BG淡出权重合成，避免淡出时出现宿主真身的幽灵背景副本。

原函数host C oracle：battle_anim_special.c 的 SwapMonSpriteToFromSubstitute 和 SubstituteFadeToInvisible；battle_anim_effects_3.c 的 MonToSubstitute 与 MonToSubstituteDoll。原文提取/SHA在oracle-source.json，最小sprite/GPU/gfx stubs保留状态写入。swap双方×load开关4组，single玩家43、敌方41个任务callback；fade双方各50；create双方核对全部callback的x2/y2、picture、invisible、矩阵、声音次数。fixture为 tests/fixtures/single_substitute_{swap,fade,create}_original.csv。不是完整ARM/OAM或原作截图的逐帧证明。

新增测试覆盖男女侧/闪光开关的真实faint update，暂停及swap全程保留替身HP/毒，SE_FAINT只在swap controller完成后发出，body再沉降，最后清替身/毒；绘制每个可见玩偶不透明像素与原RGBA相同。实际live创建/破裂验证setsubstitute不提前换图、动画后持续玩偶、bodyHP不被替身破裂消耗、淡出按原alpha每callback变化、回场后才提示，且动画无额外RNG。creation task另逐回调对照原C矩阵/弹跳与两次音效；默认生命周期标记为false。替身相关50测试通过，中间编译/断言结果保存在focused*.log，不作为终态全量证明。

记录中第一轮发现玩家玩偶被旧bounce None=-1上移，按原GetSubstituteSpriteDefault_Y补正；另任务销毁和特殊动画controller完成并不同回调，faint断言迁移到实际controller完成，保留逐task callback与不得提前slide/SE/清状态检查。

集成回归第一轮暴露两处：新增substitute_state诊断字段使sight固定轨迹缺3条字段；仅补入空替身状态，删除新字段后的旧JSON及所有fb hashes逐项完全相同（golden-schema-check.json），完整比较断言保留且专项通过。SingleFaint内嵌MoveAnim增加游戏对象栈占用导致title回归线程stack overflow，改为Box动画状态，没有提升线程栈上限。失败终态/旧二进制实机记录保存在before-box-and-golden；以修正后完整回归为准。

截图复核发现旧faint隐藏判断使用phase>=2，误把新swap阶段4/5当作已销毁精灵，使转换动画画面为空。改为只隐藏phase2/3，并将实际swap期间保持可见纳入专项；旧数学绿色/旧实机state绿色记录保存在before-swap-visibility，不充当视觉验收。最终必须查看玩偶移出和真身返回截图。

最终全量2674 passed / 0 failed / 11 ignored，202.48s；监督exit0、记录源码哈希终态一致，默认线程栈下title/vblank测试通过。Linux构建3.52s、Web wasm32检查4.98s通过。最终原v57私有副本真实Route1：中毒喷火龙使用SUBSTITUTE、随后SPLASH，玩偶持续显示；中毒HP0后玩偶移出、真身从边缘返回、完整真身沉降前帧、消失后box确认及走路草替补均记录，已目视核验最终swap-out/return/body截图，转换期间没有空白。退出后保存HP0无毒，原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 不变。最终二进制a81147482fe85a3ed048f9939a29926ec3e31211d7eb30e6d5d69898f8ff03ec 与当前构建逐字节匹配。

证据 assets/recreation-single-substitute/acceptance.json、source.diff、asset-check.json、oracle-source.json、test-job.json/test-terminal.json、native/result.json及render/native截图。原RGBA素材只复用未修改。

剩余：原生残余毒文字仍附带[22 dmg]旧调试展示，也需对齐原字符串。普通攻击的battle-controller在替身后暂时换回真身、招式结束换回玩偶还需统一；替身HP成本目前仍在逻辑招式执行时写回，未迁移到动画后的单独healthbar/datahp；FaintNamed/Spikes预计算替补链及特殊form仍待补齐。完整剧情、活动和全部平台验收继续活动。本轮未提交/合并/部署，未修改原存档。


选招勘误：后续普通出招转换验证核实，两招菜单slot1需RIGHT，旧原生脚本DOWN被拒绝，第二行动仍是SUBSTITUTE（已存在而失败），不是SPLASH。原记录的替身生成、毒导致HP0、玩偶/真身转换、沉降及替补截图仍有效；不将该旧跑法当作SPLASH出招证明。详见assets/recreation-substitute-move-controller/prior-native-selection-erratum.json。新的出招验证明确断言cursor1和Move_SPLASH。
