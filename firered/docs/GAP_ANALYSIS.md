# GAP_ANALYSIS — 对照原作反编译的全面差距审计

> **现状提示（2026-09-29 加）**：本文是 **M292 时代的审计**（比下面那篇 `FIDELITY_AUDIT.md`
> 还早），里面的缺口清单大部分**已经收掉**（AI 旗标、双打空操作、两座道馆封死、
> elevation 层、跳台阶…见 `FIDELITY_AUDIT.md` §0 的"✅ 已修复/已补"）；**现状以
> `PROGRESS.md` 首页与 `docs/regression-mNNN/notes.md` 里的门控数字为准**。

> 审计基准：`/Users/liuyanghe02/develop/pokefirered`（pret/pokefirered，FireRed 英版反编译，src 289 个源文件）。
> 被审对象：本仓库 `firered/`（Rust 重制版，M291 后）。
> 审计方法：按战斗 / 野外 / 养成 / UI 元系统 / 联机与杂项五个域，逐一对照原作源文件与常量表；所有"缺陷/缺失"结论均经代码级证据复核（原作 file:line × 重制版 file:line），两个域代理结论冲突处（训练师经验倍率）由人工读源码裁决。
> 日期：2026-09-02（对应 PROGRESS 第二百九十二轮，纯审计无代码改动）。
>
> **另有独立复核：[`FIDELITY_AUDIT.md`](FIDELITY_AUDIT.md)（2026-09-13）**——外部独立审计（全表 diff + 手工验算），记录了本文未发现/记错的项（AI 旗标数据丢失、双打空操作、两座道馆封死导致无法通关等），两文冲突处以该文为准。

## 0. 结论速览

> **更新（M363）**：移植 open-pokered PR #79 机制——道具使用分类穷举
> （decomp Item.type/fieldUseFunc 数据驱动，375 行全表审计）、结构化
> ItemApplyOutcome（失败永不消耗）、Rare Candy/PP Up/PP Max/Sacred Ash/
> FULL_HEAL/饮料/浆果治疗补齐、TM/HM 兼容性（sTMHMLearnsets 位图）+
> TM 消耗 + 遗忘选择流程、进化演出（B 取消/石头强制）、战斗内
> 先判后耗/挣脱四选一原文/训练家挡球/GUARD_SPEC=Mist/POKE_DOLL 即逃、
> 球投掷 choreo 动画（decomp 帧时序+SFX 事件帧戳）+ HP 条滚动 +
> item_animation_differential.py 自校验差分（467/467 PASS）。
> ROM 侧像素差分（mGBA 战斗 savestate 配方）预留 --reference 入口待补。

**数据层基本对齐（好消息）**：道具 375 vs 434 defines（口径一致，完全对齐）、招式 355 vs 356、物种 386(+NONE) vs 440 defines（28 个 Unown 字母别名不建模已挂账）、训练家 742 vs 742、地图 426 vs 426、warp 1294=1294、bg 事件 702=702、object 1648 vs 1639（差 9 个 clone 对象）。**数据转换已到位，缺口几乎全在行为层与个体数值层。**

**体量估计**：原作机制文件中重制版已覆盖 59 个、部分覆盖 24 个、未覆盖 39 个；其余为表现层（80）/基础设施（35）/联机底层（14）/硬件外设（6）/残留（2），可豁免。

**最重要的新发现（此前 docs 均未挂账）**：
1. **4 个真实 bug**：IV 公式把 IV 项加倍；ERRATIC/FLUCTUATING 经验曲线退化为 n³；daycare.steps 从不累加（寄养宝可梦永不成长）；MASTER_BALL 无必捕路径且无 ball_bonus（当普通球用）。
2. **183 条 bg 隐藏道具数据躺在 events.json 里零消费**——A 键交互完全不认识 `hidden_item` 事件；Itemfinder 与可再生隐藏道具（7 张图）同样为零。
3. ~~经验经济面缺口~~（M295 已补齐：训练师战 ×1.5、参与经验平分、交换宠 ×1.5、幸运蛋 ×1.5 全落地；EXP SHARE 修正为持物加算语义）。
4. **白光无回城链**：战败原地满血复活 lead，无 heal_location 26 点表、无按徽章扣钱。
5. **野外毒步伤为零**、**Safari 步数 30 vs 原作 600**（PROGRESS 记录的 30 就是错的）。

---

## 1. 战斗域

| # | 机制 | 状态 | 备注/证据 |
|---|------|------|-----------|
| 1 | 伤害链：相克/STAB/暴击/灼烧 | ✅ | data battle.rs:771-849；暴击阶段表与原作逐项一致 |
| 1a | **伤害随机数 85-100%** | ❌ 缺失 | 全仓无抖动项，伤害确定性；原作 CalculateBaseDamage 末段随机。核心手感差异 |
| 2 | 能力等级 ±6/命中回避表 | ✅ | data:21-24、883-910；仅速度平局判定与原作随机微偏 |
| 3 | 状态异常/混乱/束缚/蓄力/替身等 | ✅ 基本全 | 两处小偏差：束缚回合 2-5（原作 FRLG 3-6，battle_script_commands.c:2490）；UPROAR 不防催眠 |
| 4 | 天气（晴雨沙雹/5回合/WEATHER_BALL） | ✅ | 缺 FORECAST（飘浮球变形）、CLOUD_NINE/AIR_LOCK 无效化 |
| 5 | 特性系统 | ✅（M298 补面 →42/76） | 本轮新增 11 个高影响特性：WONDER_GUARD（非克属全挡）、SPEED_BOOST（回合末+1速）、TRUANT（隔回合行动）、INNER_FOCUS（防畏缩）、PRESSURE（PP 消耗×2）、ROUGH_SKIN（接触 1/8 反伤）、POISON_POINT（接触 30% 毒）、EFFECT_SPORE（30% 三选一状态）、WATER/VOLT_ABSORB（1/4 治疗形态，接 M286 免疫）、LIGHTNING_ROD（单体吸电 +1 特攻）、ARENA_TRAP/SHADOW_TAG/MAGNET_PULL（逃跑三封锁，CanEscapeWildMon）+ LEFTOVERS 1/16 回合末回复 |
| 6 | 持有道具战斗效果 | ⚠️ 部分 | ❌ LEFTOVERS（剩饭）数据在、战斗内零接线；BRIGHT_POWDER/CHOICE_BAND/WHITE_HERB/SMOKE_BALL 全缺。⚠️ 果实触发阈值 ≤1/4 HP，原作 Gen3 是 ≤1/2（battle_util.c:2555 附近） |
| 7 | 捕获 | ✅（M318 复核） | MASTER_BALL 必捕分支在（battle.rs:5315，battle_script_commands.c:9607 语义；master_ball_always_catches 以 MEWTWO 满血钉住）；NET30/NEST/REPEAT30/TIMER 条件球在 conditional_ball_bonus 且有测试（DIVE 在 FRLG 无水下图，正确性退化为 ×1）；四基础球 bonus 正确。原 ⚠️ 为过时审计记录 |
| 8 | AI | ⚠️（M309-310 对齐） | 三旗机制对齐（643 普通 CHECK_BAD_MOVE、99 强训家加 TRY_TO_FAINT/CHECK_VIABILITY）；嗑药（<1/4 血/FULL_HEAL 解状态，占回合）+ 被抵抗换人（CHECK_VIABILITY counter）；分数制抖动与完整 ShouldSwitch 换人策略仍简化 |
| 9 | 双打对战 | ⚠️ 可玩+深化（M320） | double_battle.rs：双方各两只、优先级→速度→掷币回合序、目标选择+濒死重定向、**TARGET_* 数据驱动面**（battle_moves.h .target 位段全量入 pokedex.json：BOTH 22 招/F&ALLY 5 招/USER 67 招等）——SURF 扫双敌不伤友、EARTHQUAKE 类盟友半伤+逐目标免疫、HELPING_HAND ×15/10、**会心**（crit_stage/crit_rolls ×2 + 消息）、**状态类型免疫**（电击波 vs 地面/粉末 vs 草/毒系招式 vs 钢毒）、**手动替换**（FIGHT/SWITCH 动作表+替补列表，占槽位回合位次）、毒/烧残伤、板凳自动换入、胜负/经验/奖金全链；**M325 持物/特性**——LEFTOVERS 回合末 1/16 回复、危机果实（ORAN 10/SITRUS 30 于半血触发消耗）、LEVITATE 全免地面招、INTIMIDATE 上场双敌攻击-1（开战/换入/板凳入场触发）；**KNOCKOUT 连战**——KnockoutTrainer 槽位以整队连续迎战（板凳接力无中场休整）；**M327 效果表**——非伤害招式按 effect 分派：EFFECT_<STAT>[_2]_UP/DOWN 通用阶段族（GROWL/LEER/SCARY_FACE/SWORDS_DANCE 等，BOTH 目标扫全场）、EFFECT_RESTORE_HP 半血回复、毒/烧残伤；**排行板**——塔完赛按模式记录最佳用时（settle 入 tower_records，塔主对话展示 BEST）；**M329 剩余复杂效果**——strike 全面 effect 驱动（复用数据层 MoveEffect 解析）：ALWAYS_HIT 必中（SWIFT 族跳过精度掷骰）、ABSORB 吸血半伤回复（含 DREAM_EATER 睡眠门）、RECOIL 1/4 反冲、OHKO 命中即倒、RECHARGE 强制蓄力回合、TrapHit 绑定判定、StatusHit/StatDownHit/StatUpHit/AllStatUpHit 副作用（secondary_triggers 概率）、CHARGE 充能（下一电招 ×2 消耗）、FLINCH_HIT 畏缩跳过、SelfSpAtkDown2/SelfAtkDefDown 自降；**M330 补完蓄力/锁招/反伤**——ChargeUp 两段锁招（SKULL_BASH/RAZOR_WIND/SKY_ATTACK：首用蓄力不结伤，次用释放）、Rampage 锁 2..3 回合后自乱（THRASH/OUTRAGE/PETAL_DANCE）、Counter/MirrorCoat 反射（took_phys/took_spec 逐回合记录 ×2 反打）、Swagger（目标攻+2+混乱）、Attract（异性别 50% 不能行动）；**M331 连击计数族**——ROLLOUT 连续使用伤害 ×2^count（cap ×4，miss 重置）、FURY_CUTTER 连击计数威力翻倍（cap ×32/255）、FLAIL 剩余 HP 48 段缩放表（200/150/100/80/40/20）；**M333 BIDE**——两回合蓄力吸收所受伤害（bide_phase/bide_stored 逐槽位）后 ×2 释放；
释放回合对首个存活对手 ×2 结算（mirror 单打 battle.rs Bide 链）；**M343 易态连锁四件套**——ENCORE 强制重复上招（有 PP 才替换）、TAUNT 状态招禁用（FRLG tauntTimer=2、同回合末递减）、TORMENT 禁止连续同招（until switch，不递减）、DISABLE 锁上招、逐槽位 last_move 记录（gLastMoves 语义）、三重门禁在 PP 扣减前拦截（FRLG 原文消息）；**M344 门禁类三件套**——IMPRISON（对手招表含 imprisoner 已知招即禁，GetImprisonedMovesCount 语义，until switch）、SNATCH（FLAG_SNATCH_AFFECTED 招被夺取拦截，REST yes/GROWL no）、MAGIC_COAT（FLAG_MAGIC_COAT_AFFECTED 招弹回，GROWL/THUNDER_WAVE yes），后两者每回合初清除（mirror 单打 Protect phase）、逐槽位武装；**M345 夺取/弹回复现**——SNATCH 由夺取者承受招式效果（REST 被夺=夺取者回满血+睡 2，双打补齐 EFFECT_REST 镜像单打）、MAGIC_COAT 弹回打到原使用者身上（stages 落在原施放者），武装标志夺取/弹回即清（防乒乓）、夺取者 last_move 不被污染；
**M352 rebound 通道**——execute_action 拆 rebound 参数：弹回/夺取重执行
跳过 atkCanceller 六门禁、不扣 PP、不推 used 行、不碰 last_move（对齐
decomp BattleScript_MagicCoatBounce/BattleScript_SnatchedMove 直达招式
效果），武装者带 DISABLE/TORMENT 时弹回仍生效、夺取不占夺取者 PP；
**M353 单打镜像**——battle.rs strike 闭包改 strike_inner(..., rebound)：
门禁前言（行动不能掷+atkCanceller）整体包 if !rebound、PP/last_move 同守
卫；SNATCH/MAGIC_COAT 门禁改实际效果复现（夺取者/弹回执行者以翻转
attacker 重执行，摘掉复现自身 attackstring=HITMARKER_ATTACKSTRING_
PRINTED 语义），效果落在夺取者/原使用者；无余项 |
| 10 | 逃跑/捕捉护栏 | ✅ | 逃跑公式一致；缺 RUN_AWAY/SMOKE_BALL/幽灵战免逃 |
| 11 | Safari 战斗 | ✅ | catch/flee factor、岩/饵公式与原作一致（仅无随机计数 +2..6） |
| 12 | 经验结算 | ✅（M295 全量） | grant_exp_from_foes 复刻 Cmd_getexp：base expYield×L/7 → 存活参与平分（sent_in 逐换人追踪）→ EXP SHARE 存在时参与份减半 + 持有者 (base/2)/n 加算（不上场也拿）→ LUCKY_EGG ×1.5 → 训练师 ×1.5 → 交换宠 ×1.5（逐级截断，原作顺序）；trainer 战逐敌 exp 日志（此前只结算最后一只）；捕获无经验（Gen3 球脚本无 GiveExp）；濒死/100 级不参与 |
| 13 | 招式效果 | ✅ 198/198（M355 闭环） | **M355 落地**——NATURE_POWER（sNaturePowerMoves 地形表：草→STUN_SPORE/水→SURF/洞→SHADOW_BALL 等，PP 与门禁留在本体）、SECRET_POWER（Cmd_getsecretpowereffect 地形表 effect 字符串重写借通用机制，30% effectChance 随行）、CAMOUFLAGE（Cmd_settypetoterrain+sTerrainToType：草→GRASS/洞→ROCK/建筑→NORMAL，已有该类型则失败）、CONVERSION_2（Cmd_settypetorandomresistance：变为抵抗上一次所受类型的随机类型，gLastHitByType 逐侧追踪，从未被击或无候选则失败）；battle terrain 字段入单双打 Battle（默认 TERRAIN_GRASS）；**M354**——TRANSFORM（拷贝种族/五维/属性/特性/阶段/招式 PP≤5，单双打同步）、GUST/TWISTER 打 FLY ×2、EARTHQUAKE/MAGNITUDE 打 DIG ×2、SKY_UPPERCUT 打 FLY、TRI_ATTACK 20% 麻痹、TWINEEDLE 双击逐击 20% 毒、POISON_FANG 30% 毒、VITAL_THROW 后攻 |
| 14 | 招式动画 | ⚠️ 机制落地（M364） | **M364 落地**——移植 open-pokered PR #78 机制（Gen I 帧精确动画驱动）的 FRLG 版：scripts/gen_move_anims.py 解析 decomp data/battle_anim_scripts.s 的 gBattleAnims_Moves 全表（356 招/664 标签/9362 命令，操作数对 decomp 头文件求值）→ assets/move_anims.json；move_anim.rs 帧精确解释器（零时长命令同帧 do-while、loadspritegfx/delay 挂帧经 WaitAnimFrameCount 切换回调——delay N 于 T+N+2 恢复、waitforvisualfinish/end 一帧轮询、loopsewithpan 首声同帧后每 wait+1 帧一声、waitplaysewithpan 于 T+wait+1、BattleAnimAdjustPanning 单打 pan 规则、AnimTask_ShakeMon 状态机忠实移植）；battle.rs 出招即播（有脚本招式抑制通用 dash）、渲染 hit splat 星芒/粒子/受击抖动（args[2] 重锚定惯例）；审计 --move-anim-audit（356 招全跑）+ 捕获 --move-anim + scripts/move_animation_differential.py 三层验证全 PASS（356 招 Rust↔Python 帧数+SFX 逐帧一致、30 招 decomp 原文抽检一致、SFX id 全有效）。**GAP（M365 诚实复核）**：当前差分三层是「Rust↔Python 双实现自洽 + JSON↔decomp 源文一致 + SFX id 有效性」，**不是与真机的对比**——两边共享同一套 sprite/task 生命期模型与运动近似，自洽≠保真。327 个 sprite 模板与 ~100 个 visual task 的逐回调运动/生命期仍是模型值（HIT_SPLAT=8/MON_MOVE=12/DEFAULT=32/BLEND=16/BG_FADE=32）；粒子图形为程序化近似；monbg/setalpha/BG 淡入淡出仅记 fx 不渲染；SE 时长等待（end 的 ≤90 帧）未接。**M365 量化**：docs/audits/2026-09-12/move-animation-capture/model_sensitivity.json 静态审计——356 招中 **227 招（64%）的动画时长 >50% 由模型常量决定**（下界=命令流 delay/上传帧数学，模型无关；上界=解释器输出），这些即"待真机校准修复清单"的量化范围；另 129 招时长以 decomp 精确命令数学为主。**真机对比基建（M365 起步）**：mGBA headless（tools/mgba/headless.c + visual.lua）验证了 boot 确定性（attract 标题 ~f2400 稳定；f1200 的"战斗"是开场演示非真战斗）、EWRAM read8/write8 可用（真机侧改招式/状态注入的通道）、标题→手册→NEW GAME 全按键路径（走过教授独白/性别/两个命名界面）；卡点=打字机对白吸收按键次数不固定，开环按键序列会漂移，需内存状态感知轮询（对白窗口标志地址待定位）+ gBattleMons 地址/BattleMon.moves 偏移（decomp checkout 曾可读后权限受限，可改为 EWRAM 扫描 FIGHT 菜单 4 招式 u16 四元组自定位，move_reference.lua 已带扫描骨架）。走图已验证至觉醒在家并存入 savestate（/tmp/refprobe/awake.ss1，mGBA 0.10 格式；2F 楼梯格=(10,2)、1F 出门=(5,8)/(4,8)、Pallet Oak 触发格=(12,1)/(13,1)，全部来自 assets/maps events.json；GBA 走一格=16 帧、hold 首帧采样偏移需 +2 帧补偿、非整格动作自动取消——map_probe 工具打印碰撞矩阵可核任何地图）。**M365 续进展**：1F 出门已打通（1F 段逐格步进：下楼点起 DOWN×7 + LEFT×8、每格 hold 18 帧，走出玩家家到 Pallet 户外并已存锚点 savestate /tmp/refprobe/pallet2.ss1）；EWRAM 差分扫描定位到主角位置相关地址（0202169B：RIGHT -1/DOWN +1，轴极性与屏幕轴相反；0200140C：RIGHT +1/DOWN 不变，东向轴候选——语义待一轮已知事件格标定后即可闭环导航，扫描器已固化为 tools/mgba/coord_scan.lua）。Pallet 走位的剩余卡点：出门锚点的真实网格坐标未标定，RIGHT 走位误入 rival 家（其门 (15,7)）；待坐标标定后以"走到目标值"闭环替代开环帧数。**M365 终**：出门锁死根因确认——跳过开局 Mom 对话直接出门后主角被剧情锁钉在门口格（任意方向输入无效、无对白框显示），与地形无关；正确流程须在 1F 与 Mom 对话完毕（"Prof. Oak was looking for you" 段）再出门，Mom 对白 A 推进节奏待对齐（打字机页尾吸收按键）。**M365 补测**：步速实测修正——位置计数器差分显示 34 帧走 1 格（非 16），此前全部开环走位因步速错算少走一半；1F 逐格步进（DOWN×7+LEFT×8、每格 18 帧）已把主角推到门口格上方一格面朝下，但继续 DOWN 未触发 warp——疑门格 elevation（events 记 elevation=3）与主角站立层不匹配，下轮以 savestate 冻结该位置读 gPlayerAvatar elevation 或小步穷举（DOWN 34/面朝下 A）。**M365 终测**：开局 Mom 无强制对白（面对 A×16 无对白框）——出门锁根因再修正：pallet2 锚点（玩家家门口 (6,8)）向 Mom 走位触发过的 "All boys leave home" 台词是一次性自动事件；锁的真正性质待查（候选：出门 flag/某 step trigger）。坐标计数器映射假说（Pallet 数据吻合）：0200140C ≈ grid_x+14、0202169B ≈ 9-grid_y——标定一次即可teleport 闭环。**M365 终测复核**：0200140C/0202169B 假说被终测否证——主角在门口格 RIGHT 全程计数恒 21、DOWN 时另一计数 0/1 振荡，二者是**行走相位类计数**而非网格坐标。Pallet 闭环导航需要真正的网格坐标源：下轮用**四向差分扫描**（主角分别向 4 个方向各走 2 格，取"该方向 +2、其余方向 0"的字节）锁定网格 x/y 两个 u8，即可 teleport/闭环。出门后的地形事实也已确认：门口台阶左右是花坛，唯一出路是 DOWN 跳下台阶。**最新达成（lab_starter5，M365 收官）**：**出门成功、Oak "Hey! Wait!" 事件触发、进入研究所、推进到三球介绍页**（主角立于球桌前）——对白节奏定式：**hold A 14 帧 + frames 60**（tap 2 帧会漏页、长按 40+等 300 会卡页）。剩余一步：球前 A→YES 确认选球→rival 剧情→rival 战（lab_starter5.lua 的 ls01b 状态续 30 次 hold-A 即达）。**收尾判定（历史）**：pallet2.ss1 的剧情状态已损坏（开局 Mom 对白在错误时机被 dense-A 消耗，门口格永久锁死，34 帧/格开环亦无效）。旧正路：**重跑一次完整 NEW GAME**（full_v2.lua 框架，Mom 对白段用"shot 确认对白框出现→A→再 shot"的逐页交互而非 dense-A），得干净存档后（a）在**下楼瞬间立即存 savestate**（此存档未损坏）；（b）正常玩到出门，此后自由。四向差分扫描锁定网格坐标的方法不变。**M365 扫描**：四向差分扫描（tools/mgba/scan4.lua，1F 内四向各 2 格、捕捉 +2/-2/0 字节模式）产出 26 个 grid-x 候选（含 0200144C 等），grid-y 模式未命中待修（UP 段疑似被挡+第二轮候选过滤）。**M365 IRAM 扫描**：同款四向差分扫 IWRAM(0x03000000,32KB) 得唯一 grid-x 候选 0300600D（位于 sprite 结构区，邻 ROM 指针 0x08774D38，读值 34 疑为 tile/像素派生量非网格值）；grid-y 放宽扫描已命中 IRAM 候选：**03005FFC dy=-32**（恰为 UP 2 格像素差，最强候选，位于 0300600D sprite 结构区附近）；次候选 030070AC(-24)/030070AD(-33)/03006005(-23)。终测否证：03005FFC 读值在北上时 0→64→0 振荡（非单调坐标），pallet2 锚点的门口锁是**脚本级**（主角踩地垫即被弹回，逐格北上亦被反复重置）。**flood_walk 蛇形覆盖实测（最新补充）**：逐行 RIGHT/DOWN 蛇形扫 1F 被室内障碍（桌 y=4 行 x6-7）打乱覆盖对齐，仍困 2F——固定帧数走位在有障碍地图上不可靠。**正路 A（首选）**：GHIDRA/RE 定位 gSaveBlock1.playerPosition 后 Lua write8 直接 teleport 出门格，全链解锁；**正路 B（备选）**：逐格 shot+player_locator 精化（红帽簇需排除 Mom/地垫同色干扰）。**旧"终态"结论的修正**："选御三家成功"存疑——final_push 后主角回 1F+Mom SAVE 提示，实为回家剧情（Lab 内 rival 首战或已错过，可由 1 号道路草丛野外战斗替代作为抓帧场景）。出门锁的真因也修正为：**选球剧情未完成**（final_push 选球后主角已在研究所自由，START 菜单可开）。**重跑 NEW GAME 的进一步发现（talk_matrix 实验）**：下楼后主角向四方向各走 1 格+A×4 均无法触发 Mom 对话（Mom 此阶段不可交互）， Mom 对白节奏假设亦作废；下楼点实测 1F (11,3)（楼梯口东侧）。**v5/v6 结果**：主角已能走到 Mom 正对面（面朝右转向后 A×10 仍无对白）——Mom 确认非交互对象（她只是在看电视的装饰 NPC；r01 的 "All boys leave home someday" 是走到她附近触发的自动台词，一段性的）。出门走位在 1F 内自由移动的前提下仍未触发 warp，最后疑似卡点=门格 (5,8)/(4,8) 的精确踩入（红牌=迎宾垫横跨多格，主角站位与门格的对应还差一格）。下轮（新 session 首务）：**以 step1f 的逐格 shot 数据 + 主角定位器做 1F 门格的像素级精确定位**（红牌 x 范围已知 ~96-160px），从地垫上方格执行 DOWN 34 单步触发；若仍无效则读 gPlayerAvatar elevation。**M365 突破（final_route.lua + lab_starter 系列）**：**出门成功、Oak 事件触发、进入研究所**三里程碑达成——出屋序列（下楼→DOWN×7 贴南墙→LEFT×8+DOWN 每格 18 帧穿门）+ Pallet 路线（跳台阶→RIGHT 204→UP 238+34）全部验证；Oak "Hey! Wait! Don't go out!" 触发 ✓、研究所内 "OAK: Now, AAAA..." 段 ✓。**剩余卡点仅一个**：该对白页后的推进节奏（红箭头已闪但 tap/hold A 均未翻页，疑等待一个动画事件），对白推完即是选御三家 → rival 剧情 → rival 战。**ball_take.lua 选球段实测更新**：站位修正（球下格 (9,5) 面朝上）+ 44 hold-A 后**选球已完成**（主角持球、桌上剩 2 球），剧情卡在 **"OAK: Now, AAAA..." 页**（红箭头闪、hold A×50/长按/等待均不翻页——疑等待 rival 进场动画事件；battle_anchor.ss1 现存的是该页）。**pick_final 补测**：Mom 对白（"The SAVE option is on the MENU"）确认是**开局下楼后 Mom 教存档段**——推完此段主角即获得 1F 自由。**解锁矩阵实测（unlock.lua，全部无效）**：纯等待 600 帧、单次 A、B、长按 B 30、START、SELECT、DOWN、二次 A/B——对白框全部维持不动，按键空间已穷尽。**EWRAM 差分首测结果**：lab_end vs battle_anchor 相隔整段剧情（出门/Pallet/Oak/回 Lab/选球），diff 达 1887 字节散布全 EWRAM——不可直接定位。修正方法：**相邻页快照对**——在"OAK: Now, AAAA"卡点先找到推进单键（候选：长按 A 40-60 帧，或用项目已有的 GHIDRA_WORKFLOW.md 流程分析 FRLG 事件系统找 gMain/对白状态字节），推进一页后与卡点快照 diff，差异即锁位。**last_try/calib_walk 补测**：长按 A 60 回到介绍页——主角未拿球时 Oak 介绍循环重播（"卡死"实为循环）；START 菜单可开=Lab 内自由；红帽像素校准受 Mom/红球/地垫同色干扰不可靠。**ball_v3/v4 补测**：方向切换间加 frames(20) 缓冲（连续 hold 切向被行走动画吞掉）后主角移动恢复，但"Which one" 提问后的球格交互仍未触发——主角实际站位与球格 (9,4) 的对应还差一格（下楼落点实测 (8,4)：先 DOWN 34→(8,5)、RIGHT 34→(9,5) 面朝上 A 仍未触发，说明球格/朝向/或需先推完 "Which one" 页尾）。**下轮二选一正路**：(a) GHIDRA_WORKFLOW 流程 RE FRLG 事件系统找对白状态字节，用 Lua write8 解锁；(b) 球桌南 (9,5) 站位/朝向精化后重试选球交互（球格 (9,4) 面朝上 A）。之后：rival 战（FIGHT→第一招）→battle 锚点重存→四向差分定位 BattleMon.moves（26 候选+IRAM 扫描器已备）→逐招补丁+抓帧→真机对比→修复 227 招→**M365 走图终态**：Oak "Hey! Don't go away yet!" 为模态对白（40 轮 hold A 不足），出门走位全被吞——需加大推进轮次后再走位。复测收敛 |

## 2. 野外 / 地图 / 道具获取域

| # | 机制 | 状态 | 备注 |
|---|------|------|------|
| 1 | 移动：跑步鞋/冰面/推石/水流/连接地图 | ✅ | 自行车恒速近似（原作有加速状态机，已记录 M148）；上/下车照 `FieldUseFunc_Bike`+`GetOnOffBike` 落地（M767：背包 USE、`SE_BIKE_BELL`、`MUS_CYCLING` 进 savebgm、`ForcePlayerOntoBike`，见 docs/regression-m767） |
| 2 | **elevation 层（台阶/跨层）** | ✅ 落地（M370） | `GameMap::elevation_at`（bits 12-15）+ `IsElevationMismatchAt` 移植（0/15 无约束、非零须一致）→ 水面（elev 1）对陆地（elev 3）封死，SURF 语义保留；顺带 `IsMetatileDirectionallyImpassable`（0x30-0x37 单向障碍，334 格可行走者）与 debug 网格全水族标 `~`。**残**：台阶 `MB_JUMP_*`（1042 格）仍是硬墙，需 2 格跳移动机制 |
| 3 | HM 野外技 | ✅ 8/8（M305 收官/M312 补完） | ✅ CUT/SURF/STRENGTH/碎岩/FLY（M299）/WATERFALL（M303）/DIG+脱出绳+Teleport（M304）/**SWEET_SCENT**（M305：当格强制遇敌 roll，SweetScentWildEncounter）/**SOFTBOILED**（M305：目标回复 lead 半血）/亲密度步数加成（128/256/512 三档）|；**FLASH（M312）**：requires_flash 暗图（仅 RockTunnel 两张）绘制半径 24px 光圈遮罩（sFlashLevelToRadius level 4），HM05 点亮 FLAG_SYS_FLASH_ACTIVE 全程持续、出洞/Teleport/Dig/白灭清除（overworld.c 语义） |
| 4 | 遇敌表/遇敌率/repel | ✅ | 12 槽权重、rate*16、repel 全对齐 |
| 5 | 钓鱼 | ✅（M766 全链） | `Task_Fishing` 的 16 状态机（60 帧等待、20 帧一个点、`Random() % 10 + 4`、`Random() & 1` 的咬钩硬币）、三句原串与 12 像素点距、`FieldUseFunc_Rod`/`CanFish`、`GenerateFishingEncounter`（无率检验）、`GAME_STAT_FISHING_CAPTURES`；玩家钓鱼动画仍缺（docs/regression-m766） |
| 6 | **三圣兽游走 roamer** | ✅（M296 全规格） | firered-data/roamer.rs：sRoamerLocations 25 邻接集原表、按 starter 定物种（Raikou/Entei/Suicune）、Lv50 随机 IV；RoamerMove（1/16 跳集 + 集内步进 + 前2图回避）与 RoamerMoveToOtherLocationSet（warp 必跳）双模式；入网触发=一号岛 Network Machine 装宝石场景（原作 scripts.inc 同点）；遭遇=当图 rate 通过后 25%（TryStartRoamerEncounter）；HP/状态跨战携带（UpdateRoamerHPStatus），胜/捕即 SetRoamerInactive |
| 7 | **bg 隐藏道具** | ❌ **零消费（新发现）** | assets/maps 有 183 条 `"type":"hidden_item"`，game.rs 对该类型 0 处消费；A 键只认 NPC |
| 8 | **Itemfinder 探宝器** | ❌ | 道具在包、无使用逻辑 |
| 9 | **可再生隐藏道具** | ❌ | renewable_hidden_items.c：7 张图按 10%/30%/60% 重生树果；重制 picked_items 一经拾取永久消失 |
| 10 | 树果 | ⚠️ | FRLG 确无种植（fldeff_berrytree.c 注释"From R/S, removed"——不种植是**正确**决定）；缺可再生果堆补给源 |
| 11 | **恢复点/Whiteout 链** | ❌（新发现） | battle.rs:5035 自注"no Pokémon Center yet"；无 heal_location 表（原作 26 点）、无回城、无按徽章扣钱（原作 overworld.c:250-264） |
| 12 | **野外毒步伤** | ❌ | 原作 field_poison.c 每步 -1HP 可野倒；重制状态持久但无步伤 |
| 13 | 商店/硬币/奖品 | ✅ | mart 数据驱动、买卖闭环 |
| 14 | 训练家视线/NPC 走动 | ⚠️ | 视线+拦截已实现；缺原作转向扫描帧级细节与全量 MOVEMENT_TYPE |
| 15 | Safari Zone | ⚠️ | **步数 30 vs 原作 600（safari_zone.c:32，已亲证）**；PROGRESS:298 记录的 30 即错误值；缺步尽逐出语义 |
| 16 | 天气表现 | ❌ | meta.json 有 weather 字段零消费（雪/雾/雨区域） |
| 17 | coord_events 通用调度 | ⚠️ | 228 个 trigger 未类型化，靠硬编码+STORY 表覆盖；通用调度器缺位 |
| 18 | 地图对象数据抽查 | ✅ | 12 张代表图逐项一致；全库差异仅 9 个 clone 对象 |

## 3. 宝可梦养成域

| # | 机制 | 状态 | 备注 |
|---|------|------|------|
| 1 | **IV 公式** | ✅（M318 复核） | M297 重写后即正确：`(2B + IV + EV/4) * L / 100 + 5`（stat_other_full/stat_hp_full，growth.rs:424-435）；M318 补 IV>0 精确判别测试 stat_formulas_weight_iv_once（IV31 LV5=11，审计的加倍式会给 13）。原 🐛 为 M292 审计对旧代码行的过时记录 |
| 2 | IV 持久化 | ❌ | IV 只在生成时用一次，不入存档、不可查；Hidden Power 固定 60 |
| 3 | **EV 努力** | ✅（M297） | pokedex.json 新增 ev_yield 6 列（species_info.h evYield_* 提取，386 只全量）；Mon.evs 持久化；MonGainEVs 复刻（每受验者全额、MACHO_BRACE ×2、255/510 上限、Pokerus 无系统豁免）；公式 EV/4 项进 recalc_stats；六维他命 +10（物品上限 100，EV_ITEM_RAISE_LIMIT）并即时重算 |
| 4 | **性格 natures** | ✅ 机制（M297/M311） | Mon.nature 字段 + sNatureStatTable 25×5 原表 + ModifyStatByNature（×110/90）进 recalc_stats（HP 豁免）；M311 起野生/赠宠/漫游 Mon 的 personality 由 rng 掷真 32 位词（CreateMonWithNature 目标性格重摇），nature=personality%25 真随机；构建器路径保留 IV 派生确定性供测试；口味/招式联动未做 |
| 5 | **经验曲线** | ✅（M318 复核） | M297 重写后六曲线全部落地（exp_for_growth growth.rs:78-115），与 experience_tables.h 宏逐段一致（含 ERRATIC 四段/FLUCTUATING ≤36 边界、整数除法顺序）；erratic_fluctuating_curves_match_decomp 测试钉住分段边界值。原 🐛 为过时审计记录 |
| 6 | 升级学招 | ⚠️ | 表全、学习对；**4 招满时静默顶掉第 1 招，无替换选择 UI**（升级与 TM 同病） |
| 7 | 进化 | ✅（M295 补全） | evolve_normal_target 全模式激活：亲密度 ≥220、Tyrogue 攻防三分支、Wurmple 性格上 16 位 %10 分瓣、Nincada→Ninjask+Shedinja 空壳（ CreateShedinja 规则：队不满 6）、美丽度 ≥170；EVERSTONE 封锁 NORMAL/TRADE；**DAY/NIGHT 亲密度按 FRLG 无 RTC 事实为死路**（Eevee 不进化，原作 pokemon.c 注释级一致） |
| 8 | 饲养院/孵蛋 | ⚠️ 主链闭环（M321）；Route5 柜台回语料（M768） | **M321 育种主链落地**——daycare.rs：兼容度矩阵 0/20/50/70（GetDaycareCompatibilityScore：UNDISCOVERED/Ditto×Ditto 不可、Ditto 按亲代 OT 分 20/50、异性别+蛋组重叠后按物种×OT 定档）、产蛋判定（双槽满且 slot2 步数 &0xFF==0 时 score>rand%100）、make_egg（母方物种 Lv5 + 3 条 IV 随机槽位随机亲代继承 daycare.c:791-811 + is_egg/egg_steps=种族 eggCycles）、孵化循环（每 255 步 party 蛋 egg_steps-1，归零破壳）；Four Island 饲养院双槽交互（存/取/费用）+ Route5 保持单槽；仍缺：无机制缺口——**M322 补** egg_moves.h 166 种池 + BuildEggMoveset 三段式 + GetEggSpecies 逆链 + Incense 闸；**M326 补 (b) TM/HM 传递段**——tmhm_learnsets.h 全量位段入 pokedex.json（tmhm [lo,hi] + tmhm_moves 58 位序表），CanMonLearnTMHM 语义 Pokedex::can_learn_tmhm，父方 TM 招式按位判定遗传。**M768**：Route5 柜台改走语料脚本（`data/scripts/day_care.inc`），11 个 special（寄存/取回/费用/昵称缓冲/队伍挑选/计数）+ 费用修正为 `100 + 100 × 等级`；四岛仍走手写（docs/regression-m768） |
| 9 | 亲密度 | ⚠️ | 捕获/升级/濒死/Return/Frustration/终极招门槛 ✅；亲密度进化 ✅（M295）；缺**每 128 步全队 +1**、维他命/Soothe Bell/战败 -5 |
| 10 | PC 储藏盒 | ✅（M313） | **14 盒 × 30**（PokemonStorage TOTAL_BOXES_COUNT/IN_BOX_COUNT）；默认盒名 BOX1..BOX14 + 壁纸 boxId%4（InitPokemonStorage）；Left/Right 切盒、满盒拒收（TryStorePartyMonInBox 空位语义）、SELECT 释放（图鉴 caught 记录保留）；旧档扁平 30 格自动迁入 BOX0；壁纸图形已接线（M336：16 张 tiles.png 提取入 wallpapers.bin）；**M346 盒页图形化重绘**——壁纸铺满整块面板、30 格 6×5 槽位网格（每格 1px 凹框 + 半采样 16×16 mon icon，Unown 按字母形态选 icon）、party 2×3 块在左下（FRLG 布局）、黄框选中光标按 cursor 映射定位、头/尾深色带承载盒名与消息；**M347 盒交互补齐**——cursor 网格方向键（party 块列/行、盒格 ±1/±6，网格左右边缘按键切盒=decomp ChooseBoxMenu 边沿行为）、SELECT 改名循环（FRLG gPCText_* 壁纸名 FOREST..SIMPLE 16 名）、START summary 面板（种族/等级/HP 条/双防速/招式 PP，B 返回、SELECT 释放迁入面板=decomp release 流程）、A 键支持空格存入；**M349 自由文本改名**——SELECT 打开 NameEntry 键盘（decomp sKeyboardChars 三页 upper/lower/symbols + PAGE/DEL/END 动作行，预填当前盒名、8 字符上限=BOX_NAME_LENGTH，END 确认空名拒收），复用既有玩家/rival 命名组件（title/max 参数化）；PC 盒行无余项 |
| 11 | 游戏内 NPC 交换 | ✅ | 8 条全实现；M295 起接收宠标记 traded=true（IsTradedMon 语义，经验 ×1.5） |
| 12 | 交换进化 | ⚠️（M295 机制就绪） | `Growth::evolve_trade` 全实现（EVO_TRADE×4 Kanto 免门；EVO_TRADE_ITEM×8 需全国图鉴+消耗持物，与原作 IsNationalPokedexEnabled 门一致），单元测试覆盖；**无 gameplay 触发点**——原作走线缆联机，NPC 交换 8 条均非进化种，挂账待联机系统 |
| 13 | 邮件 | ✅（M310 子集） | 12 种信纸道具可读（站笺文案）可挂（mon 目标选择器挂为持物，MON_DATA_MAIL 语义）；取回返还站笺；换持物时旧邮件丢弃（原作规则）；玩家撰写信文/邮递员投递系统挂账 |
| 14 | **携带道具生命周期** | ✅（M295） | 队伍菜单 A→MonMenu（SWITCH/ITEM/CANCEL）：ITEM 给予（ITEMS 口袋选择器）/取回（持物交换回背包）；队伍列表显示持物；战斗持物效果自 M285 起接线，闭环 |
| 15 | 图鉴 | ⚠️ | see/caught/详情/足迹/National Dex ✅；缺栖息地 Area 地图（pokedex_area_markers）、搜索排序 |
| 16 | 闪光 | ✅（M311） | Mon.ot_id + 真随机 personality 字段落地：野生/漫游/赠宠按 GET_SHINY_VALUE(otId, personality) < 8 实时判定（OT_ID_PLAYER_ID，1/8192）；训练家按 OT_ID_RANDOM_NO_SHINY 永不闪光（battle_main.c:1577 事实）；shiny 布尔持久化、面板星标已有 |
| 17 | pokerus / 捕获球标记 / 昵称 | ❌ | Mon 无 ball/nickname 字段；原作 summary 显示捕获球 |
| 18 | 性别判定 | ✅（M311） | 野生/赠宠/漫游按 GetGenderFromSpeciesAndPersonality 逐体随机（genderRatio > personality&0xFF → ♀；0xFE 全♀/0xFF 无性别）；构建器路径保留 ≥128 确定性近似 |
| 19 | 能力公式 | ⚠️ | HP/其他基础式 + nature ±10% + EV/4（M297）与原作一致；IV 项见第 1 条 bug |
| 20 | Deoxys 攻击形态 / Unown 字母 | ✅（M316） | Deoxys ATTACK 形态 ✅；**Unown 字母系 ✅**——GET_UNOWN_LETTER 宏逐位复刻（28 形态 %28）、sUnownLetterSlots 7 房间×12 槽字母池全量、野生 UNOWN 按房 rejection 掷全 32 位词（GenerateUnownPersonalityByLetter）；字母→**显示映射+分形态图标/正面贴图已接线（M334/M335/M338）**——战斗面板 "UNOWN-A" 后缀（unown.rs display_suffix）；28 形态 icon.png 顶帧入 unown_icons.bin（party 菜单按个性词字母选形态）；28 形态 front.png 64×64 正面贴图入 unown_fronts.bin，图鉴详情右侧半缩放渲染（默认字母 A）；**M348 战斗画面贴图接入**——敌方 64×64 front 右上 + 玩家 32×32 icon 左下（FRLG 位；玩家背面图未提取），UNOWN 按 personality 字母分形态切换（decomp GetUnownLetter），IconDb 增 form-aware front_for/icon_for + shared() 全局实例，盒页 icon 分派统一走 icon_for；**M350 玩家背面贴图**——extract_backs.py 提取 384 种 back.png（64×64 顶帧，deoxys 多形态帧取 normal 帧；egg/ghost 无 back）+ unown 28 形态 back（decomp 字母序 a..z,!,?）入 battle_backs.bin/unown_backs.bin，IconDb back/back_for/unown_back，战斗画面玩家方左下 64×64 back（消息框遮下缘=真机位；icon 降为无 back fallback） ||

## 4. UI / 元系统 / 小游戏域

| # | 机制 | 状态 | 备注 |
|---|------|------|------|
| 1 | 开局流程 | ⚠️ | 演出/命名/御三家/对手变体 ✅；缺性别选择 |
| 2 | Start 菜单 | ⚠️ | 8 项+渐进开启动画 ✅；缺按旗标条件显隐、Safari RETIRE 变体 |
| 3 | **钥匙物品从背包使用** | ❌ | TOWN_MAP/FAME_CHECKER/钓竿/ESCAPE_ROPE/HM02 无"使用"路径 |
| 4 | 背包 | ✅ | 5 口袋与 FRLG 一致；无容量上限、BERRY_POUCH 无消费途径 |
| 5 | 存档 | ⚠️ | 语义覆盖广；trainer_id 已补（M311，新游戏 4 字节随机、独立流播种）；缺游玩时长/性别/完整 options 块；无确认对话仪式（单槽 save.json） |
| 6 | 选项菜单 | ⚠️ 2/6 | 缺 **BATTLE STYLE（SHIFT/SET，现在强制 shift 且不可配）**、SOUND、BUTTON MODE、FRAME |
| 7 | 训练家卡片 | ⚠️ | 徽章/金钱/图鉴 ✅；缺时长/PID/星星/介绍语 |
| 8 | HoF / Credits / Diploma | ✅（M314/M315） | HoF 记录可重放 ✅；Credits 通关滚屏 ✅（M314）——42 页 sCreditsTexts 职员表全量入 assets/credits.json（含 "Tsunekaz Ishihara" 原作拼写），夺冠写记录即开滚、按 hold/A 翻页、THE END WAITBUTTON 收束回主地图（场景画/精灵背景挂账）；**Diploma 全图鉴奖状 ✅（M315）**——Game Freak 开发室设计师 HasAllKantoMons 达成开全屏证书（diploma.c ShowDiploma 语义），NATIONAL 标题由 HasAllMons（pokedex.c:123 事件宠排除表）升级 |
| 9 | **FRLG 四件套** | ❌ | Fame Checker（已挂账，钩子齐）、**Teachy TV（未挂账）**、**R 键 Help 系统+Quest Log（未挂账）**、**VS Seeker 再战（未挂账，save.rs 明文"不再战"）**；另 trainer_fan_club 粉丝俱乐部（未挂账） |
| 10 | 小游戏 | ❌ | 老虎机本体、pokemon_jump（查证 FRLG 确有）、berry_crush、dodrio_berry_picking 全缺；游戏角只有经济壳 |
| 11 | 经济 | ✅ | 双货币+买卖+日托扣费 ✅；缺 berry_powder 第三货币（联机来源，可低优） |
| 12 | 命名屏 | ⚠️ | 玩家/对手 ✅；宝可梦昵称/盒命名缺（无 nickname 字段） |
| 13 | 区域地图/飞行 | ❌ | 无 region_map 屏、无城镇到达记录、无 fly 选点（与野外域 HM02 同根） |
| 14 | 游玩时长 | ❌ | play_time 帧计未建（FRLG 无 RTC，已双方核实——无时钟负担） |
| 15 | 盲文/列表菜单 | ⚠️ | DottedHole 剧情化已做（已挂账 braillemessage 引擎）；通用 YES/NO 列表组件缺（专用状态机替代） |
| 16 | Party 菜单 | ⚠️ | 换序（A→MonMenu→SWITCH）/详情/道具 ✅；MonMenu（SWITCH/ITEM/CANCEL）+ 持物给予/取回 + 药剂/树果/石头/TM 目标选择器 ✅（M295）；**缺逐只 summary（经验条/特性/性格）** |

## 5. 联机 / 杂项域

| # | 机制 | 状态 | 备注 |
|---|------|------|------|
| 1 | 无线适配器全家桶（union_room/mystery_gift 链接/cable_club/RFU 栈/battle_records） | 不适用-单机（已记录） | MISSING_STORY §6 边界归档 |
| 2 | **battle_tower.c 定性** | 残留（新发现） | FRLG 中 sBattleTowerTrainers 为**空表**，是 Emerald 残留底座——**不需要实现** |
| 3 | Trainer Tower | ✅ 循环可玩（M324） | trainer_tower_sets.c 8997 行全量解析入 assets/trainer_tower.json（32 套=4 模式×8 层）；**地图接线完成**——enter_map 时 apply_tower_floor_npcs 按当层套装挑战类型标记对应训练家 NPC（Singles/Doubles/KnockoutTrainer 槽位），对谈即以玩家最高等级构建套装队伍开战（VAR_* 动态贴图以 youngster 占位生成）；胜利走 settle_tower_victory：claim_floor 领层奖品入包+时钟提示，八层通关判定；Lobby 接待员开启/重启 SINGLE 跑（时钟每帧走）；塔主报告层数/用时；**M326 DOUBLE 接入**——DOUBLE 层开局走 DoubleBattle（M319 引擎），finish_double 识别 TOWER_ 前缀转塔结算；**M327 完赛排行板**——bestTime 语义（更低更优）按模式记录+塔主 BEST 展示（trainer_tower.c:825，原作无时间档位奖品分级）；**M340/M341 场景合成**——ground_city/dirt/grass 64×256 三张地面滚动底图 + 13 个场景精灵（charizard/venusaur/blastoise/pikachu ×2 帧/player×2/rival/pokeball/white_circle）全量提取入 credits_scenes.bin（scene_sprite 按 decomp 文件名查表）；CreditsScreen 职员页地面滚动背景 + 白圈光环+mon 精灵居中合成（每 4 页轮换 mon）；**M342 剩余场景页接线**——player_male/female、rival 行走帧页（page 16-27）与 pokeball 页（page 28-31）进轮换序列，共 8 组场景覆盖全部 32 个职员页组 ||
| 4 | e-Reader/multiboot/GB 打印机/Colosseum 联动 | 不适用 | isagbprn/image_processing 是 GB 打印机 SDK；mb_colosseum FRLG 无此文件 |
| 5 | mystery_event_script 事件解释器 | ❌（新发现价值点） | 原作完整 e-Reader 事件脚本解释器——可改造为"官方配信事件本地重放器"，是 Mystery Gift 简化发放的自然升级路线 |
| 6 | easy_chat | ❌（未挂账） | 塔台词/盒默认名/聊天消费方；做 Trainer Tower 前置 |
| 7 | 文本量 | ⚠️ | 原作约 1.4 万条文本串，重制约数千条（主线关键文本人工重写） |

## 6. 建议补齐路线（按性价比排序）

> **更新（M293）**：P0 六项已全部落地（IV 公式/经验曲线/daycare 经验点/
> MASTER_BALL+条件球/伤害随机/Safari 600 步+束缚 3-6+果实 1/2），见
> PROGRESS 第二百九十三轮。
> **更新（M294）**：P1 #7/#8/#10 落地——bg 隐藏道具 183 条消费 + Itemfinder +
> 可再生道具（61 旗标 1500 步采样）、Whiteout 回城链（heal_location 语义 +
> 徽章扣钱）、野外毒步伤。
> **更新（M295）**：P1 #9/#11/#12 落地——经验经济面全量（训练师 ×1.5/参与
> 平分/EXP SHARE 持物加算/幸运蛋 ×1.5/交换宠 ×1.5，含逐敌 exp 日志与捕获
> 无经验）、进化条件补全（亲密度 ≥220/交换/交换道具含全国图鉴门/Tyrogue
> 三分支/Wurmple 性格分瓣/Nincada-Shedinja 空壳/Everstone 封锁；DAY/NIGHT
> 亲密度按 FRLG 无 RTC 事实保持死路）、携带道具佩戴/取下 UI + 道具目标选
> 择器；顺带修复战斗内换人后 finish() 按位回写错位与捕获不入图鉴两个暗 bug。
> **更新（M296）**：P2 #13 三圣兽游走全规格落地（roamer.rs 独立模块 + 存档
> 字段 + Celio 场景触发 + 双模式移动 + 跨战 HP/状态携带 + 胜/捕解除）。
> **更新（M297）**：P2 #15 EV + 性格落地——ev_yield 全量提取、MonGainEVs、
> 六维他命、公式 EV/4 + 性格 ±10% 项、SHEDINJA max HP=1 随手补齐。
> **更新（M299）**：P2 #14 首半——region_map.rs（45 区格 + 20 FLY 落点）+
> TOWN_MAP 使用开区域图（玩家所在区块标记）+ FLY 选点传送。
> **更新（M300）**：P2 #19 首半——DIPLOMA 通关仪式（Game Freak 设计师
> NPC 分支：HasAllKantoMons 全关都图鉴（除梦幻）→ DIPLOMA 展示）。
> **更新（M301）**：P2 #18 首半——VS SEEKER 再战系统全链（rematches.json
> 221 链、100 步充电、READY 标记、视线/对话双入口、阶段推进）。
> **更新（M302）**：P2 #17 首期——AI 升级：ai_flags 全量入 trainers.json
> （742 训练家 643/99 两种配置），引擎实现 CHECK_BAD_MOVE /
> TRY_TO_FAINT / CHECK_VIABILITY 三旗行为。
> **勘误（M367）**：M302 的旗标数据只落到表头 99 行（且 643 行缺键 → 默认
> 0 → AI 全关）；已由提取器补齐并重生成，真实分布为 **657 行 = 1、
> 85 行 = 7**，见 FIDELITY_AUDIT §2.2#1 与 scripts/verify_trainers_data.py。
> **更新（M303）**：P2 #14 WATERFALL 接通——A 键面向瀑布柱攀爬
> （MB_WATERFALL 0x13 行为位 + checkpartymove MOVE_WATERFALL 语义）。
> **更新（M304）**：P2 #14 续——DIG/脱出绳（escape_warp 户外→室内
> 记录 + 消耗传送）、TELEPORT 回治疗点；野外技 7/8（缺 FLASH/甜甜
> 香气/Softboiled 挂账）。
> **更新（M305）**：P2 #14 收官——SWEET_SCENT 当格强制遇敌、SOFTBOILED
> 野外治疗、亲密度 128/256/512 步加成；野外技 8/8 闭环（FLASH 表现层
> 单独挂账）。
> **更新（M306）**：P2 #18 续——Fame Checker：fame_checker.json（16 人 ×
> 6 页）+ fame_grants.json（57 个脚本点）+ 道具屏（ MenuState::Fame）。
> **更新（M307）**：P2 #17 二期——AI 道具使用：60 名训练家 .items 入库
> （FULL_RESTORE/HYPER_POTION/FULL_HEAL 家族），ShouldUseItem 复刻
> （HP<1/4 喝药、状态吃 FULL_HEAL、占用敌方回合）。
> **更新（M308）**：P2 #17 三期收官——ShouldSwitch 简化版（CHECK_VIABILITY
> 训练家：当前最佳招 ≤2×抵抗 且替补有克属 → 换队列counter）。
> **更新（M309）**：P2 #18 Teachy TV——教程老人剧情奖励（剧情 lane + 对话
> 双入口，一次性）。
> **更新（M310）**：养成域 #13 邮件子集——12 种 MAIL 站笺读取 + 挂宠
> （_MAIL 路由目标选择器；MON_DATA_MAIL 语义；取回/换持物规则）。

**P0 — 真实 bug 修复（小改动、高确定性）**
1. IV 公式去加倍（growth.rs 两行）+ Mon 持久化 ivs 字段顺带
2. ERRATIC/FLUCTUATING 曲线公式（experience_tables.h 已有表可对）
3. daycare.steps 步数累加（走路钩子一行 + 孵化步数顺势可做）
4. MASTER_BALL 必捕分支 + NET/DIVE/NEST/REPEAT/TIMER 条件球修正表
5. 伤害 85-100% 随机（一处全局）
6. Safari 600 步 + 步尽逐出；束缚 3-6 回合；果实 ≤1/2 阈值

**P1 — 高性价比机制（数据已在手，只差接线）**
7. bg 隐藏道具 183 条消费 + Itemfinder + 可再生道具（7 图表）
8. Whiteout 回城链（heal_location 26 点表 + 按徽章扣钱）
9. ✅ 训练师战 ×1.5 + 参与经验平分 + 交换宠/幸运蛋倍率 + EXP SHARE 持物语义（M295）
10. 野外毒步伤（状态已在，缺步数钩子）
11. ✅ 携带道具佩戴/取下 UI + 道具目标选择器（M295；战斗持物效果已先期接线）
12. ✅ 进化条件补全（M295：亲密度/交换/交换道具/Everstone/Tyrogue/Wurmple/Shedinja/美丽度全部激活）

**P2 — 大系统（需要立项）**
13. ✅ 三圣兽游走 roamer（M296 全规格落地）
14. ⚠️ Fly + 区域地图屏（M299：region_map.rs 数据 + TOWN_MAP 使用开图 + FLY 选点传送；城镇"visited"位与 Flash/Dig 等其余野外技挂账）
15. ✅ EV + 性格系统（M297：effortYield 提取 + MonGainEVs + 维他命 + 性格表公式；M311 真随机 personality 落地——野生/赠宠/漫游掷真词，nature/能力槽/性别/闪光全由词派生）
16. ✅ 特性补面（M298：11 个高影响特性 + LEFTOVERS 接线）
17. ✅ AI 升级 三期收官（M302 三旗 + M307 ShouldUseItem 嗑药 + M308
    ShouldSwitch 简化版——CHECK_VIABILITY 下当前招被抵抗且替补有克属招
    即换人；换人/道具决策完成）
18. ⚠️ VS Seeker ✅（M301）+ Fame Checker ✅（M306）+ Teachy TV ✅（M309：
    教学老人剧情后一次性授予 got_teachy_tv/TEACHY_TV，lane 与 NPC 双入口）；
    Trainer Tower 挑战挂账
19. ✅ Diploma 全屏证书（M315：KANTO 标题 + HasAllMons NATIONAL 升级）；✅ Credits 滚屏（M314，42 页职员表）；双打引擎骨架/Transform 挂账

**P3 — 明确豁免（不适用/低优）**
联机硬件全家桶、e-Reader 外设、GB 打印机、battle_tower.c（Emerald 残留）、表现层（battle_anim_*/音频/graphics）、Mach Bike 加速手感、 天气表现（可先做机制位）、berry_powder（无单机来源）、Unown 字母→精灵图/图鉴形态位（机制 M316 已闭环，剩显示素材）。

## 7. 审计附注

- M356 内容回归探针发现 Route1 职员赠药链缺失;**M357 已修复**——
  game.rs 按 `Route1_EventScript_MartClerk` 语义落地:FLAG_GOT_POTION_ON_ROUTE_1
  （remake 旗标 got_potion_on_route1）一次赠 POTION、首次对话播放推销词、
  重复给 Text_ComeSeeUsIfYouNeedPokeBalls、旗标入存档;decomp 的
  checkitemspace 满包分支在本重制版不可达（背包无容量,已记录偏差）,
  Text_ObtainedTheX/PutPotionAway 折叠为 notice 横幅。探针毕业为正式
  回归场景 `route1-clerk-sample-potion`;单元测试
  route1_clerk_gifts_sample_potion_once 钉住全链。同轮核实:PalletTown
  (10,8) 的 script 0x0 占位对象即 decomp LOCALID_PALLET_PROF_OAK
  （同位、FACE_UP）,忠实还原非缺陷。

- 两域代理对"FRLG 训练师战是否有经验 ×1.5"结论冲突，经人工读 `battle_script_commands.c` Cmd_getexp（case 2 末段 `if (gBattleTypeFlags & BATTLE_TYPE_TRAINER) gBattleMoveDamage = (gBattleMoveDamage * 150) / 100;`）裁决：**有**，且同段证实参与经验平分（viaSentIn）、EXP SHARE 加算、LUCKY_EGG ×1.5、交换宠 ×1.5。
- "FRLG 无种植/无 RTC/无索道/无 battle tower 内容/Gen3 遗传 3 条 IV"等易错点均经反编译源码直接核实，不再以印象为准。
- 本文档为纯审计产物；后续每补齐一项，建议在对应域表格打勾并在 PROGRESS 记轮次。

****M365 走图突破（walk_to_rival2.lua 最新）**：选球交互成功——wt02 出现 "I see! BULBASAUR is your choice" 确认对白（走位 UP 1+RIGHT 2 后 A 触发，claim 的是左侧妙蛙种子）。YES+昵称 NO 后 250 轮 tap 推进中画面维持 Lab（dark 839 恒定）——rival 剧情推进轮次仍不足或卡在 rival 战前的特定事件页，battle_anchor.ss1 已存当前状态。M365 像素步进差分补充**：RIGHT 68 帧 = x 像素 +32，140 个候选（含 020012B1-020016FB sprite 结构数组区——gSprites 就在此），下轮按 0x44 间隔找主角 sprite 条目读 x/y 像素即可 teleport/闭环出门。

**M365 sprite 标定补记**：gSprites[0] 假设地址 0x020206E0 否证（0x44 结构 diff 与主角移动不符），gSprites 真实地址需 GHIDRA RE。**M365 出门机制最终确认（exit_from_moved2.lua）**：移动恢复锚点（lab_moved.ss1，主角 (3,2)）已建立；走向 Lab 南门时触发 **Oak "Hey! Don't go away yet!" 追出对话**——这是 FRLG 剧本的强制剧情（Oak 拉住主角讲图鉴任务），推完它（80 轮 hold A 不够，需按对白页数逐页推）后出门才放行，出门后主角与 rival 同行到 1 号道路口触发 rival 战。**下一 session 精确步骤**：从 lab_moved.ss1 载入→走向南门触发 Oak 追出→逐 shot 推完其全部对白页（含图鉴任务说明+宝可梦数量登记）→出门→Pallet 北端→rival 拦截战→battle_anchor。

**M365 校准循环闭环（normalized_compare/audit_calibrated）**：一阶校准（0.78 中位比）已落地——move_anim.rs 常量 DEFAULT 32→25/MON_MOVE 12→9/BG_FADE 32→25/BLEND 16→13，Python 复算器同步，三层差分复测全 PASS，613 测全绿。**plan=1 真相**：MIRROR_MOVE/NATURE_POWER 的入口标签在 decomp battle_anim_scripts.s 中即为空命令流（两招复用运行时生成的动画，非脚本驱动）——plan=1 是正确行为非 bug。**剩余（下一轮相位级）**：24 招解释器过长/18 招过短的大 delta 招式需相位级对齐（ROM 对白打字机页数与音效等待未在解释器建模，top50_capture.json 稳定段数据已备）。

## 记档（M503 后核对）：袋精灵摇摆 affine 的语义

`src/berry_pouch.c` 的 `sSpriteAffineAnim_Wobble` =
`AFFINEANIMCMD_FRAME(0, 0, -2, 2)`、`(0, 0, +2, 4)`、`(0, 0, -2, 4)`、`(0, 0, +2, 2)`（12 帧）。
`sprite.c` 的语义已核对：**首帧是"设定"**（`StartSpriteAffineAnim` 里
`sAffineAnimStates[].rotation = frameCmd->rotation << 8`，sprite.c:1276），
**之后每换一条命令是"累加"**（`rotation += frameCmd->rotation << 8`，sprite.c:1298）。
所以 12 帧的角度是（1/256 转，≈ 1.4°/单位）：

| 帧 | 0 1 | 2 3 4 5 | 6 7 8 9 | 10 11 |
|---|---|---|---|---|
| rotation | -2 | 0 | -2 | 0 |

实现时：`wobble_angle(frame)` 返回上表的值，绘制时按 1/256 转做小角度旋转
（触发点是 `BerryPouchMoveCursorFunc` 的 `StartBerryPouchSpriteWobbleAnim`，
每次光标移动重开一次；12 帧后回到 0）。
