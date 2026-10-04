# FIDELITY_AUDIT — 相对原作反编译的独立忠实度审计

> **现状提示（2026-09-29 加）**：本文是 **M367 / M570 时代的审计**，下面的百分比按**那时**
> 的口径与断面；此后又走了 400 多个里程碑，**现状以上面的 `PROGRESS.md` 首页与
> `docs/regression-mNNN/notes.md` 里的门控数字为准**（M1012 时点：app 1470 / data 319
> 全绿、oracle **77 场景逐张 0 px**（唯一非零 `battle_transition_trainer` 2 px）+
> 7 张逐帧窗口、内容回归 37/37、playthrough 13/13、对象脚本 1233/1250、地图脚本
> 183/209、触发器 476/491 runnable）。§0 里那些"M51x/M5xx 已修"的记载照旧有效，
> 只是**没有**覆盖后来的画面/战斗/移动工程收尾。

> 审计基准：`/Users/liuyanghe02/develop/pokefirered`（pret/pokefirered，FireRed 英版反编译，`src/` 283 文件 / 约 32 万行）
> 被审对象：本仓库 `firered/`（Rust 重制版，M367 工作树）
> 日期：2026-09-13
> 方法：**独立复核**——全表数据逐项 diff、关键断路手工验算（碰撞 BFS / 数据解码 / 代码级对照），**不采信项目自述文档**；与 `GAP_ANALYSIS.md`（M292 自审）结论冲突处见 §6。
> 已复核项：`cargo test` 619 全绿（M528 时点 1004）；PalletTown/两座道馆碰撞数据逐格解码；trainers.json 全表；原作 `trainers.h` / `battle_script_commands.c` 对照。

## 0. 结论速览

**数据层满分（审计守门 0 diffs），世界结构 100%，单打玩法约九成；剧情脚本层约三成半（M530–M534 + M559：枯叶市粉丝俱乐部、屋顶售货机、黄金市训练家粉丝俱乐部与粉末罐、个体体型与两处记录牌、背包容量模型、剧情长尾一批，分支台词表 192 行；联机三件套已明确记为不做；M560 补上 applymovement 走位执行器，三场带路/欢迎过场开始按原作走位播放；M561 补上 NPC 踏步帧与 emote 气泡（emoticons 资产 + 4/4/52 动画）并把 `waitmovement` 精确到对象，解锁三场过场；M562 补上 jump/slide/player_run/disable_anim 指令族，再解锁三场过场（道馆门口两格跳、蓝宝石房间小偷滑落、教招老人原地跳），并补掉博物馆转向与视力仪式 60 帧真气泡；M563 把 0x38-0x3B 的 1042 格台阶从硬墙做成原作的两格跳下（32 帧 + 弧线 + SE_LEDGE + 计数）；M564 把终局链补成原作的样子——冠军战之后先 warp 到联盟门口跑完对手/大木离场的过场（门动画 + 镜头锁 + `player_run_down` ×6）再滚字幕，并把皮特市跑鞋助手做成真过场，M565 开出**批量文本通道**（`assets/text/lines.json`：4401 → **4445** 条可打印台词逐字节）与**线性对象脚本执行器**（1250 个带脚本对象里 754 → **1049** 条 runnable 由脚本自己驱动），M566 先把"静默半执行"的口子堵上（表外目标在抽取阶段就判不可跑、运行时整体中止）再收 rematch 族（+234）、`famechecker` 与 `switch`/`case`、`checkplayergender`、`copyobjectxytoperm`、`setwildbattle`+`dowildbattle`（+55），M567 补上**通用对象显隐系统**（`assets/flags.json` 1469 个旗标名 + TEMP 语义 + 南缘障碍特例 + `addobject`/`removeobject`，`spawn_npcs` 的手写特例 21 → 6 条），音频从零起（M510–M529 音效与管道、M554 铺开覆盖面：8 个音效 + 29 首 BGM 循环 + 386 个叫声已渲染并可播，招式/双打叫声与叫声压 BGM 已接，默认关的 `audio` feature）；八徽章链条已解锁（M368/M369），终局链 M564 起端到端跑通（冠军战 → 联盟门口过场 → 滚字幕，回归场景 `credits-cutscene`）。**

| 层 | 还原度 | 一句话依据 |
|---|---|---|
| 数据表（道具/招式/物种/训练家/地图） | **~100%** | 5 处提取缺陷已全部修复（M367/M374），现有两个数据审计脚本逐字段守门（0 diffs） |
| 地图/世界结构 | **100%** | 425 图全嵌入，warp/object/bg/coord 事件数量与内容全对 |
| 文本 | **对白逐字节忠实；语料 4445 条可打印台词**（口径：`assets/text/lines.json`——`data/**/*.inc` 的全部文本标签，`scripts/verify_story_text.py` 逐字节校验 192 行分支台词 0 diff、注错 3/3） | 已存在的 922/922 NPC 对白与原作完全相同；对象脚本能引到的 **1430** 条（`scripts/verify_script_coverage.py` 实跑）；**招式说明 354 条与道具说明 375 条仍不在语料里**（住在 `src/strings.c` 的 C 源码，M574 只补了 `STDSTRING_*` 那 29 条）——这是文本层的真实缺口 |
| 单打战斗 | **~80% → ~85%**（M569 起） | 200/203 在用效果有处理；**回合末顺序已按原作两张表驱动（`battle_util.c:451-463` 场地段 + `:722-741` 逐只段 + `:1063` 灭亡歌），三条勘误已修（HIDDEN_POWER 按个体值算威力与属性 / Spikes 跳过飞行系与 LEVITATE / 奇迹守护补回 `&& power`）**；公式抽样 3 准 3 偏；AI 见下 |
| 双打 | **~45% → ~55% → ~65% → ~70% → ~75% → ~80% → ~85% → ~87%**（M515 第一刀 + M516 状态招 + M517/M518 特性两刀 + M526/M527 受击钩子与状态招收尾；**画面 M535**；**AI 换人与道具 M557/M558**） | 目标选择 / 扩散伤害 / FOLLOW_ME / LIGHTNING_ROD / RANDOM 招 / AI 目标已对齐原作；状态招空转从 68/138 降到 **0/138**（训练家状态招槽 **0/580**；最后一族 MIMIC / METRONOME / SKETCH / SLEEP_TALK / ASSIST + 单打 ASSIST 见 M570）；特性从 3 个（显式接线，含共用核心 17）补到 **27 个显式 / 45 个可达**、单打 42 → **59 → 70**（M517 第一刀 + M518 天气族/挡招反伤族/每目标 PP，见 `regression-m517/notes.md`、`regression-m518/notes.md`）；**受击钩子**（COLOR_CHANGE / ROUGH_SKIN / 接触异常族 / CUTE_CHARM）已接（M526），另一半（SYNCHRONIZE / TRUANT / SHED_SKIN + KING’S ROCK / SHELL BELL）与 FORESIGHT 类型半场、TOXIC 剧毒计数见 `regression-m527/notes.md`；**画面**（M535，`regression-m535/notes.md`）：四个血条框按 `InitBattlerHealthboxCoords` 的双打档落位、玩家侧槽位内缩 8px 的勘误、两侧队伍球条、四个立绘锚点；仍未接 START 的血条↔数字切换。**目标四格循环已接（M544）**：控制器吐回给引擎的本来就是**四只里的一只**（`gMultiUsePlayerCursor`，`battle_controller_player.c:339-346`），不是"对手 0/1"——端口给 `Action` 加 `target_side`（`Action.target` 仍是槽位，但归哪一侧由它定）、`pick_target` 改返回 `(Side, usize)`、30 处效果/伤害分支改用交回的那一侧（伤害 `strike` 的目标侧、状态与能力变化、PSYCH_UP/TRICK/PAIN_SPLIT/ENCORE/TAUNT/BIND… 逐条行号见 `regression-m544/notes.md`）；光标改成 `sTargetIdentities`（`:171`）的四格环（LEFT/UP 往前、RIGHT/DOWN 往后，跳过被指挥的那只（`MOVE_TARGET_USER_OR_SELECTED` 例外）与缺席/倒下的，`:381`），选中者眨眼（`SpriteCB_ShowAsMoveTarget`，`battle_main.c:2020`）外，其血条框接上 `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`（`:326`）的 ±1px 摆动、其余框停摆（`:331-337`）。**BAG 槽已接（M545）**：行动菜单按 BAG → `PlayerHandleChooseItem` 交背包（`battle_controller_player.c:2456-2461`），端口复用单打那条列表（抽成 `battle.rs:draw_bag_list`，两边同一块面板）；道具目标按 `battleUseFunc` 分三档——球（训练家战 `BattleScript_TrainerBallBlock`，`battle_scripts_2.s:116-122`）、`BattleUseFunc_StatBooster` 的 X 系/DIRE HIT/GUARD SPEC **落在正在被指挥的那只**（`item_use.c:757` 读 `gBattlerPartyIndexes[gBattlerInMenuId]`，不开队伍界面）、`ITEM_TYPE_PARTY_MENU` 的药系开**双打队伍界面**（`GetPartyLayoutFromBattleType`，`party_menu.c:5823-5830`；提示 `PARTY_MSG_USE_ON_WHICH_MON`）——搭档与后备都能选，原作对搭档无额外限制；药效整条走单打的 `crate::bag_use::apply_item_to_pokemon`，消息用原作自己的行。**回合归属**：用道具不立刻交棒，关背包时才把这一只的动作落成 `B_ACTION_USE_ITEM`（`battle_main.c:3295-3306`），轮到它时什么都不做只吃回合（`BattleScript_PlayerUseItem` = `moveendcase 15; end`，`battle_scripts_2.s:130-132`）。顺带修掉"live battler 与队伍行不同步"的旧账（换人/倒下时 `store_battler` 回写、`finish_double` 写回整份队伍）。九条单测（`tests545`），见 `regression-m545/notes.md`。**战斗背包已换原作画面（M546）**：背包与野外是同一个菜单（`InitBagWindows` 只在 ITEMPC 位置换窗口组，`bag.c:199-203`），端口把野外那张页抽成共用的 `draw_bag_page`，战斗侧只改 A 菜单的行（USE/CANCEL，`item_menu.c:1344-1358`）与结果行的落点（消息窗 5）；PP 类道具的"选哪一招"（队伍界面 → `ShowMoveSelectWindow`）同轮接上，PP UP/PP MAX 因 `battleUsage=0` 照原作禁掉——见 `regression-m546/notes.md`。**PP 与携带道具的写回已接（M547）**：收尾时按招式名把战斗里花的 PP 写回队伍行（夹在队伍行自己的 PP UP 上限内），`held_item` 一并写回；MIMIC/TRANSFORM 这类临时改动按名匹配 + `transformed` 显式跳过，不落回队伍——见 `regression-m547/notes.md`。**换人球条已接（M543）**：`CreatePartyStatusSummarySprites`（`battle_interface.c:1078-1135`）按 battler 建，双打换人时对手那条的 y = 16（开场 40，`:1103-1113`）、没换人的一侧根本不建——端口的 `PartyTray` 加 `foe_bar_y` + 双打 `show_switch_tray(side)`（玩家换人 40 / 对手换人 16），两条单测，见 `regression-m543/notes.md`。**双打已进 oracle（M536）并收到 343px（M537）**：第 19 个场景 `double_battle` 把 Route 12 的 Young Couple Gia & Jes（本作唯一一场二对二）驱动到行动菜单帧逐像素比对——ROM 侧不搬玩家、改写飞行中的 `sWarpDestination`（EWRAM `0x02031DBC`）让实验室出口垫子的门把目的地换成 Route 12，引擎自己装载地图；M537 再逐块收：框摆动 `DoBounceEffect`（`y2 = Sin(index,1)+1`，框 128 起/立绘 192 起、每帧 +7，只在被指挥的那一格）、框内文字改回 healthbox.pal 的 `color[]={2,1,3}`（并修 `HP` 标签玩家侧错 8px）、行动菜单补成 ROM 四格 FIGHT/BAG/POKéMON/RUN（光标走 2×2，RUN 按原作拒绝）、Nidoran 名字带 `♂/♀` 字形；**3179px = 8.28% → 343px = 0.89%（M537）→ 253px = 0.66%（M538）**（十七个场景 0px、`summary_flip` 26px 不变，校准 3/3），每块配单测（`tests537` 六条 + data 一条）。M538 修掉双打玩家框左缘 4px 的框线（`convert.py` 把玩家的昵称/等级窗口按对手的 tile 号清字，吃掉了 tile 1 的框线——改成 `((2,6),(32,4))` 重新生成素材）。M540 **归零（0px = 0.0%，过门限）**：根因是伙伴位少了 ROM 的 `y2 = 0` 抬升——原作 `DoBounceEffect` 的 `y2 = Sin(index,1)+1`，没有 bounce 跑时钉在 0（比美术标定位 `y2 = 1` 高一像素）；单打的 `bounce_off` 早就有这条，双打只把它给了被指挥的那一格，伙伴那格写死 0 ⇒ 恒低 1px（被指挥的那只被该帧 bounce −1 抵消，所以一直 0px）。一行修 + `tests540` 撤销即红单测；血条框不吃这条抬升。十九个 oracle 场景现全部 0px（除 `summary_flip` 的带排除 26px；M541 拆帧确认拿掉排除带后最差帧是 f11 的 380px = 0.99% —— EXP 条滑入比原作早约一帧，端口 `summary.rs:1180-1190` 是逐帧近似而非原作的逐片 60px 滑入；M542 把原作的初始 x 读了出来（`PokeSum_SetHpExpBarCoordsFullRight` `pokemon_summary_screen.c:1534/1539`：EXP `396+8i`、HP `412+8i`，到位 `156+8i`/`172+8i` ⇒ 两串同距 240px），但按它实现的三版实测都比现状差（f10 由 1px 变 195–681px）⇒ 回退，说明条子的帧计数与页面 task 的 case 不同源（见 `regression-m541/notes.md`、`regression-m542/notes.md`））——见 `regression-m540/notes.md`（M539 的 OAM/仿射 dump 与逐条排除在 `regression-m539/notes.md`）。**M536 修掉**：双打血条框缺的性别符号与端口落点选水格导致战斗地形调色板整屏错（17516px → 3179px）。**敌方 AI 会用道具（M557）与会换人（M558）**：`AI_TrySwitchOrUseItem` 的两半场都进了双打——判定与单打共享（`should_use_item` / `best_switch_in` / `mon_has_se_move` / `stats_raised`），换人按 `ShouldSwitch` 的双打读法（整侧 SHADOW_TAG·ARENA_TRAP 门、搭档已挑行互斥、`GetMostSuitableMonToSwitchInto` 的 `Random() & BIT_FLANK` 随机对手），换人 / 用道具各吃该 battler 的整个回合（`B_ACTION_SWITCH` / `B_ACTION_USE_ITEM`，换人优先），消息走原作 `STRINGID_RETURNMON`/`STRINGID_SWITCHINMON` 的对手侧两行；**回合末顺序与单打共用 M569 的两张表**，状态招空转 M570 收口到 **0/138**——见 `regression-m557/notes.md`、`regression-m558/notes.md`、`regression-m569/notes.md` |
| AI | **~95% → ~97%**（估算，依据见 §3.3） | 分数模型 = 原作"100 基线 + 脚本 nudge + 同分随机"；CHECK_BAD_MOVE 51 判据、**CV 89/89 入口**（非伤害招槽覆盖 88.3%，其余 68 槽原作无入口）、换人 `ShouldSwitch` 五条链**（单打 + 双打）**、道具 `ShouldUseItem` 全规则（单打 + 双打）；余项是 `AI_CBM_*` 的 -12 分支因相性表折进吸收特性而不可达、`MAGNET_PULL` 钢判定（端口无该场效果）、CLEAR_BODY 族与 IMPRISON 的引擎侧旧账 |
| 剧情脚本 | **对象脚本 runnable 1217/1250（97.4%）**（M565 起的线性执行器；口径一 = 对象脚本：每条命令都被执行器认账才接管，`scripts/verify_script_coverage.py` 报 **134 个命令 / 56 个 special 名字 / 0 problems / 注错校准 3/3**；口径二 = 台词：runnable 脚本能引到 语料 4445 条里的 **1454** 条；手写回退 33 条 = 脚本跑不动时端口自己的那句；**另加第二张表** = coord/bg 触发器脚本 **463/491 runnable（94.3%）**，M579 起塔的大厅入口与楼层战斗行走它，M580 起垃圾桶/盲文/老虎机这一批牌子也走它；**第三张表** = 每张图的 `<Map>_MapScripts::`（M586 建表、M587 清障：163 张图 / 209 标签 / **174 可跑**，五个"立刻跑"的 tag 各按原作时刻跑、`ON_FRAME_TABLE` 每帧查）） | 主线关键场景 85%+：八徽章链条与终局链端到端跑通（§1）；M576 起护士族/交换/渡船、M577 命令长尾与 special 第二批、M578 金钱/代币框与 `warp`/门动画、M579 训练家塔整块（21 项函数表 + 楼层脚本 + 结果板）、M580 触发器四族（隐藏道具/图鉴/震屏、垃圾桶/盲文、老虎机、earlyrival）都由脚本自己驱动；**历史口径**（M519：手写标签 97 vs 资产 1741、可达图 70.9%、坐标触发器 155/161）见 `docs/regression-m519/notes.md`；仍未支持清单见 §3.5 |
| 图形 | 地图/精灵/图鉴图/战斗背景/训练家立绘/战斗界面元素 = 真资产；UI 与 HP 框美术 = 程序化绘制 | 缺闪光调色板/道具图标/HP 框贴图/菜单贴图/入场动画 |
| 音频 | **起步（M510–M512/M528/M529/M554–M556/M573）** | 347 个 id 的名表 + 事件总线（`SfxBus`）+ **255 个 SE（整库）**、**91 首 BGM 循环（整表）**、**388 个叫声（整表）** 离线渲染；招式/双打放出叫声、叫声压 BGM、野外中毒、PC 开机、蛋孵化、球条、残血提示音（唯一会循环的 SE，单打与双打都有）都已接，结局曲 `MUS_CREDITS` 也进库并接在通关过场上；`audio` feature（默认关）用 cpal 出声；见 §4.3 |

**三条最重要结论**

1. **通关链路已解锁**（§1）：枯叶垃圾桶（M368）与红莲答题门（M369）都已按原作复刻 → 八枚徽章全部可达，常磐道馆门（`game.rs:3782`）与联盟门（`game.rs:3789`）的 8 徽章条件现在可满足。**（✅ 终局链已验证：M564 的 `credits-cutscene` 场景从冠军战一路跑到滚字幕再 `skip_credits` 回地面；app 侧另有 `the_champion_warps_to_the_league_door_and_the_scene_rolls`）**
2. **训练家 AI 数据是坏的**（§2.1）：原作 657 人 `CHECK_BAD_MOVE`、85 人三旗组合；本仓库 **643/742 行没有 `ai_flags` 键**（默认 0）。所有道馆主、四天王、对手的 AI 旗标都是 0。**（✅ 已修复：M367，见 §2.2#1）**
3. **没有 elevation 层，可以步行渡海**（§3.4）：`is_blocked` 只看碰撞位。玩家家门口水面格 `(7..10, 17..19)` 实测可直接走上，全国约 2.7 万格水面同理。**（✅ 已修复：M370，见 §3.4）**
4. **台阶 `MB_JUMP_*` 是硬墙**（§3.4）：1042 格跳台阶无法跳下。**（✅ 已补：M563，见 §3.4）**

---

## 1. P0 — 无法通关（已手工验算）

### 1.1 枯叶道馆（LT. SURGE）封死 — **✅ 已修复（M368）**

- 原作 `VermilionCity_Gym/scripts.inc:21-40` 是垃圾桶开关谜题：踩对开关后 `setmetatile` 打开 (5,6)/(5,7) 的电流栅。
- 本仓库**没有任何垃圾桶/开关逻辑**（`grep -i "trash\|quiz\|beam" game.rs` 零命中），`assets/maps/VermilionCity_Gym/events.json` 的对象只有 4 名训练家 + 道馆向导，没有开关对象。
- **复算**：以本仓库碰撞规则（`is_blocked = collision != 0`）对道馆做 BFS，从入口格 (4,19) 只能到达 **115/149 走行格**，Surge 所在 (5,2) 与身后 34 格全部不可达。
- **修复**：按 `field_specials.c:552 SetVermilionTrashCans` + `EventScript_TrashCan` 四分支复刻（15 筒 5×3 网格、SWITCH2 取 SWITCH1 格邻、错筒重置重掷、电栅三态 metatile 落地）；`game.rs` 测试用同一 BFS 钉住"解谜前不可达 / 半开不可达 / 解开可达"，内容回归场景 `vermilion-gym-trash-can-puzzle` 以真实按键 12 次解开。红莲（§1.2）仍待修。

### 1.2 红莲道馆（BLAINE）封死 — **✅ 已修复（M369）**

- 原作 `CinnabarIsland_Gym/scripts.inc:5-13` 是答题门（答对 `setmetatile` 开门）。
- 本仓库同样零实现。
- **复算**：从入口 (24,23) 只能到达 **86/438 走行格**，Blaine 所在 (5,4) 与 352 格房间不可达。
- **修复**：按 `EventScript_Quiz1-6` + `OpenDoor1-6` 复刻——六道门各自提问（YES/NO 选项窗按原作 `sYesNo_WindowTemplate` 的 6×4 tile 落在 (168,72)，文本逐字取自 text.inc），答对开门（`FLAG_CINNABAR_GYM_QUIZ_N` 入档，OnLoad 重开），答错转该房训练家战、战胜同样开门；`game.rs` 测试钉住"门封死 Blaine / 答对开门 / 答错不开 / 战胜开门 / 重进保持"，内容回归场景 `cinnabar-gym-quiz-door` 以真实走位+按键完成第一道门（截图 `docs/regression-m369/quiz-prompt.png`）。

### 1.3 连带锁死终局 — **✅ 已端到端跑通（M376）**

```
八位馆主全部可打（枯叶 M368、红莲 M369 解锁）
→ 常磐道馆门（其余七位馆主）→ GIOVANNI → 8 枚徽章
→ Route22 闸口放行 → 联盟桥 → 四天王（LORELEI/BRUNO/AGATHA/LANCE）
→ 冠军 → 名人堂：**真实输入端到端验证通过**（内容回归场景
   league-endgame-ladder，10/10；证据 docs/regression-m376/）
```
跑这条链顺手抓到并修掉一个保真 bug（PROTECT 可无限 100% 连开，
原作 `sProtectSuccessRates` 递减 + 最后行动者必失败）与一处断路
（全招式 PP 耗尽时应转 STRUGGLE），见 §3.1。

### 1.4 为什么测试没发现

相关测试直接 `teleport()` 越过谜题再开战：`game.rs:8694`（Surge）、`game.rs:9286`（Blaine）。**单元测试全绿与「能否通关」是两件事**——通关基线 `playthrough_frlg.py` 覆盖 **m01–m09**（新游戏 → 常磐 → 2 号路/常磐森林 → 尼比市 → **尼比道馆（灰色徽章）** → 3 号路 → **月见山（B2F 化石）** → 4 号路 → **华蓝市**；M588 立到 m08，M590 把 m09 接上并跑通，见 `docs/regression-m590/notes.md`），M592 把 **m11（华蓝市对手伏击）与 m10（华蓝道馆）接上并跑通**——基线现在是 **m01–m09 + m11 + m10 = 11/11**（wall 502.7s、553 场战斗、10 次白屏，见 `docs/regression-m592/notes.md`），**第二枚徽章（Cascade Badge）到手**，但**仍然不触终局**：第三枚徽章起的徽章链都不在这条基线里，用户拍板徽章链就停在第二枚（每多一枚的 harness 成本在涨，单次全流程已 500+ 秒）。M591 记的"华蓝地图挡死"已作废（真实障碍是玩家自己的驱虫喷雾）。

### 1.5 修复路径

两处都是原作有明确源码可抄的小工程（垃圾桶 4 选 1 + 重置、答题门正确/错误分支），加 `set_block` 调用即可；`set_block` 机制已存在（`game.rs:3556` Silph 门、`:4197` 冠军之路开关）。

---

## 2. 数据层

### 2.1 对齐面（逐字段 diff，零分歧）

| 域 | 原作 | 本仓库 | 判定 |
|---|---|---|---|
| 道具 | 375（`src/data/items.json`） | 375 | 价格/battleUsage/type/fieldUseFunc/口袋全对 |
| 招式 | 355（`battle_moves.h`） | 355 | power/type/accuracy/pp/effect/priority/target/6 flags 零分歧 |
| 物种基础值 | 386（`species_info.h`） | 386 | 种族值/属性/特性/蛋组/性别比/EV/经验/捕获/逃率/好感/孵化步数全对 |
| 升级学招 | 411 表 / 4040 对 | 412 / 4051 | 386 物种逐字节相同 |
| TM/HM 学招 | 412 位图 | 411 | 372 有机器招物种零分歧，原始 u64 位图零分歧 |
| 训练家 | 743 行 / 742 队伍 | 742 | class/双打/道具/等级/物种/IV/招式全对（旗标除外，见 2.2） |
| 地图/布局 | 425 `map.json` | 425 | **`map.bin`/`border.bin` sha1 与原作相同** |
| warp/object/bg/coord | 1294 / 1648 / 702 / 228 | 1294 / 1648 / 702 / 228 | 零字段分歧，1294 个 warp 目的地全部可解析 |
| 野生遭遇 | 124 图 ×{FR,LG} | 124 | 各图与 FireRed 表全对 |
| 招式动画脚本 | 356 招 / 664 标签 | 356 / 664 | 命令流与操作数对头文件求值 |

### 2.2 提取缺陷（均已复现）

1. **`ai_flags` 大面积丢失（最严重）** — **✅ 已修复（M367）**
   - 原作 `src/data/trainers.h`：**657 行 = `CHECK_BAD_MOVE`，85 行 = 三旗组合**，1 行缺失。
   - `assets/trainers.json` 实测分布：**643 行无该键**、94 行 = 1、5 行 = 7（且这 5 行是 RS 残留）。
   - `crates/firered-data/src/trainers.rs:32-34` 用 `#[serde(default)]` → 缺键即 0。该处注释写的「643 rows use plain CHECK_BAD_MOVE」与数据事实相反——注释描述了意图，提取器没落实。
   - 影响：**每一场训练家战斗**。Brock/Misty/Surge/Erika/Koga/Sabrina/Blaine/Giovanni、四天王、对手的旗标全为 0。
   - **修复**：`extract_trainers` 补齐 `.aiFlags`（位值取自 `battle_ai.h` 的 `1 << n`）、`.items`、`.doubleBattle` 三个字段并重生成；分布恢复 **657/85**，其余字段与旧数据零差异；新增 `scripts/verify_trainers_data.py` 独立审计（0 diffs）与 `ai_flags_match_decomp` 测试。
2. ✅ **BULBASAUR 经验曲线已修（M374）**：根因是 `[SPECIES_BULBASAUR] =` 开括号在下行、被前一行的非贪婪匹配吞掉（数据里留下 `NONE` 键）；提取器改为按行形分别匹配后 386 物种全对，`NONE` 消失。
3. ✅ **RS 占位队伍已修（M374）**：`DUMMY_TRAINER_MON(_IV)` / `DUMMY_TRAINER_STARMIE` 宏展开后 742/742 行有队伍（108 行占位，审计器同步学会展开）。
4. ✅ **碎岩遭遇表已补（M374）**：`rock_smash_mons` 进 assets（14 图），Rust 侧有 `roll_rock_smash` 并接到碎岩交互（砸石可能跳出野生宝可梦）。
5. ✅ **掉字已修（M374）**：`OKéMON` → `POKéMON`（原作 `ViridianCity/text.inc:80`）。

### 2.3 文本覆盖（忠实但稀疏）

| 类 | 覆盖 |
|---|---|
| 地图内联 NPC 对白 | **922/922 逐字节等于原作**（含 `\n`/`\l`/`\p` 与 U+2026）→ 证明是抽取而非重打 |
| 地图对白总量 | 1199/3107 = **38.6%** |
| `data/text/*.inc` 菜单/系统 | 125/1314 = 9.5%（Help 4.2%、Fame Checker 26%、训练家台词 0/238） |
| 引擎字符串 `src/**/*.c` | 284/2637 = 10.8%（`battle_message.c` 4.2%） |
| 招式说明 | **0/354** |
| 道具说明 | **0/375** |
| 图鉴说明 | 只保留第一行，15336/39211 字符 = 39%（380/384 是逐字前缀） |

Rust 源码内的 134 条自撰对白中：11 条逐字、48 条 ≥50% 由原作多条消息拼接（`…`→`...`、`\l`→`\n`、`{PLAYER}`→`{P}`），75 条为战斗/UI 新写。

**M565 起的批量通道**：`assets/text/lines.json`（`scripts/extract_texts.py`）把
`data/maps/*/text.inc` + `data/text/*.inc` + `data/scripts/*.inc` 里 **5801** 个
`Label::`（可打印 **4401**、盲文 39）逐字节存下，`firered-data::text_lines` 供
`get(label)`/`line(label)`；脚本执行器就从这里取词。手写的 192 行分支表照旧是
"哪一句"的权威，并由 `verify_story_text.py` 的第二相位钉住与语料逐字节一致（0 diff）。

---

## 3. 行为层

### 3.1 单打（~80%）

准的：伤害主链 `((2L/5+2)·P·A/D)/50+2`、能力阶级表、命中/会心表数值逐项相同；异常状态生命周期、换人、道具、捕获、逃跑、经验结算（含 ×1.5 训练家/交换/幸运蛋与 EXP SHARE 加算）语义对齐；`atkCanceller` 类门禁（睡眠/冰冻/麻痹/畏缩/混乱/充能/定身/挑拨/Magic Coat）顺序一致。

偏差：

- **无属性状态免疫** — **✅ 已修（M371）**：原作 `battle_script_commands.c` SetMoveEffect 的毒/钢不中毒、火不灼伤、冰不冰冻已逐条移植（`status_immune` 现在吃特性 + `type_ids`）；顺带勘误 MAGMA_ARMOR 属冰冻守卫、WATER_VEIL 属灼伤守卫。测试含 TOXIC 打钢系（对照组普通系中毒）。
- **同速玩家必胜** — **✅ 已修（M371）**：`battle_main.c:3509` 的 `Random() & 1` 掷币已落地（同速同优先度时两侧都可能领先，24 种子实测两侧均有）。
- **无徽章能力加成** — **✅ 已修（M371）**：`ShouldGetStatBadgeBoost`（`pokemon.c:2381/2440-2446`）落地——BADGE01 攻 / BADGE05 防 / BADGE07 双特攻防 ×110/100，且只作用于玩家一侧；单打伤害分支与 AI 估算共用。
- **伤害随机数仅单打** — **✅ 已修（M372）**：双打路径现在同样调用 `damage_spread`（命中后、会心前，逐击一次 RNG）。
- **回合末顺序** — **✅ 已对齐（M569）**：两套引擎都改成原作那两张表驱动——场地段 `battle_util.c:451-463`（ENDTURN_ORDER 行动顺序 → REFLECT → LIGHT_SCREEN → MIST → SAFEGUARD → WISH → RAIN → SANDSTORM → SUN → HAIL），逐只段 `:722-741`（**按行动顺序逐只跑完整条链** INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON → BAD_POISON → BURN → NIGHTMARES → CURSE → WRAP → UPROAR → THRASH → DISABLE → ENCORE → LOCK_ON → CHARGE → TAUNT → YAWN → ITEMS2），最后 `HandleWishPerishSongOnTurnEnd`（`:1063`，按 battler 序号）。证据 `regression-m569/notes.md`（8 个顺序敏感测试）。
- **回合末链已无空段 — ✅ 已补完（M581）**：M569 留下的五处占位全部落地，单打与双打同一套口径。**UPROAR / THRASH**：锁长 `2 + Random()%4`（`Cmd_setuproar`，`battle_script_commands.c:2440-2454`）、锁定期照打伤害、失去回合（`couldnt_move`，对应 `HITMARKER_UNABLE_TO_USE_MOVE`）直接断锁、THRASH 归零转疲劳混乱（`battle_util.c:904-1000`），两端都改成每侧独立记账。**WRAP**：双打补上每回合 1/16 与 `{X} is hurt by {MOVE}!`，单打改成 ROM 的"先递减、还有剩余才咬"，清空那一 tick 播 `{X} was freed from {MOVE}!`（`:869-900`）。**LOCK_ON / CHARGE**：从一次性旗标改成**两回合的钟**（`STATUS3_ALWAYS_HITS_TURN(2)`，`Cmd_setalwayshitflag` `:7758-7765`；`chargeTimer = 2` + `STATUS3_CHARGED_UP`，`Cmd_setcharge` `:8709-8714`），只在 `ENDTURN_LOCK_ON` / `ENDTURN_CHARGE`（`:1017-1026`）递减，**用招不消耗**；CHARGE 的脚本无失败分支（`data/battle_scripts_1.s:2292-2301`），重复使用即重新武装，文案对齐 `{X} began charging power!`。**DISABLE / ENCORE 到期播报**：`{X} is disabled no more!` / `{X}'s ENCORE ended!`（`battle_message.c:188/190`），另补 ROM 的两个静默出口（招已不在招式表 / 该招 PP=0）；**TAUNT 到期 ROM 里没有文案**（`:1027-1031` 只递减），端口保持静默。**ITEMS1 / ITEMS2**：按 `ItemBattleEffects(ITEMEFFECT_NORMAL, battler, moveTurn)` 拆成两趟（`:780-788`）——HP/PP/口味/能力树果都带 `&& !moveTurn` 门（宏 `:2455-2483` 与各分支），状态治疗树果无门，因此 ITEMS2 是它们的第二次机会（被 YAWN 睡着的当回合末立刻吃 CHESTO）；双打此前没有状态树果，按单打口径补齐。**ENDTURN_ORDER**：不再复用出招顺序，按 `GetWhoStrikesFirst(a, b, FALSE)`（`battle_main.c:3400-3522`：优先度 → QUICK_CLAW 的每回合单次掷骰 → 现读有效速度 → 同速 `Random()&1`）重排，同速**新掷币**（单打记 `turn_player_move`/`turn_enemy_move` + 每回合 QUICK_CLAW 掷骰，双打记 `turn_priority[4]`）。**仍未做**：`ITEMEFFECT_NORMAL` 里与状态树果同门的 WHITE_HERB / MENTAL_HERB（端口没有这两件道具的战斗语义，`ITEMEFFECT_MOVE_END` 那一侧同样没做）；UPROAR 只做计时与文案，叫声/动画等表现层不动。证据 `regression-m581/notes.md`（12 条新测试，app 1050 全绿）。
- **三个小勘误 — ✅ 已修（M569）**：**HIDDEN_POWER** 现在按个体值算威力（30..70）与属性（`Cmd_hiddenpowercalc`，`battle_script_commands.c:8503-8535`，含跳过 NORMAL/MYSTERY 的那一步），两套引擎共用 `battle::hidden_power`；**Spikes** 在入场结算处跳过飞行系与 LEVITATE（`Cmd_switchineffects`，`:4971-4975`），单打 11 处 + 双打 1 处都走共用的 `battle::spikes_catch`（M940 补：单打也从"单层、一律 1/8"改成原作的**三层上限**与 `maxHP / ((5 - 层数) * 2)`（`:4980-4984`，1/8 → 1/6 → 1/4），并补上 `{X} is hurt by SPIKES!`；双打删掉游戏里并不存在的 "unaffected by SPIKES" 那句 —— 免疫时原作一声不吭；**M941–M957 继续把换人脚本那段尾巴补齐**：主动换人结账、入场特性按 `Cmd_switchineffects` 的 `if/else` 分两支（踩菱就不触发）、`tryfaintmon_spikes` 的级联在单打玩家侧/对手侧与双打三处都建模（被账单走死者逐只结账、记 `fainted_enemies` 与经验、但不报名字——端口的 `Step::Faint` 报的是当前在场那只）、队列走空时最后一只也有它那句踩菱、并删掉两处对手侧站点里"换人回满血"这个原作没有的假规则 `switchindataupdate`（`data/battle_scripts_1.s:2874-2884`）。逐片证据见 `regression-m940`…`regression-m957` 各片笔记）；**`wonder_guard_blocks`** 补回 `&& power` 门槛（`:1554-1556`），0 威力变化招不再被奇迹守护挡下。
- ✅ **PROTECT/ENDURE 连开衰减已修（M376）**：`sProtectSuccessRates`（100/50/25/12.5%）+ 非保护招重置计数 + 回合最后行动者必失败；**全招式 PP 耗尽转 STRUGGLE**（`AreAllMovesUnusable`）也已补（原先卡在 "No PP left"）。

### 3.2 双打（~45% → **~55%**（M515）→ **~65%**（M516 状态招）→ **~80%**（M517/M518 特性 + M526 钩子与第三批）→ **~85%**（M527 收尾））

- **状态类招式空转：68/138 → 48/138（M516）→ 26/138（M526）→ 5/138（M527）→ 0/138（M570）**。口径：`power == 0` 的 138 个状态招，逐招判定双打引擎是否认它（招式名/效果名、`EFFECT_<STAT>_UP|DOWN` 家族、或 `move_effect()` 映射出的 `MoveEffect` 变体被 match）；训练家显式招式槽里的状态招从 161/580 空转降到 **0/580**（M527 清的尾），最后 5 招（MIMIC / METRONOME / SKETCH / SLEEP_TALK / ASSIST，742 个训练家的 moveset 里一次都没出现）也已在 **M570** 补齐——禁表 `sMovesForbiddenToCopy` 照抄进 `firered-data`（含两个哨兵的分段），四招共用。
- ✅ **受击钩子 + 状态招第三批已接（M526）**（逐条 decomp 行号与 17 个测试见 `regression-m526/notes.md`）：`strike` 在伤害落地后调用 `move_end_other_hook`（`ABILITYEFFECT_MOVE_END_OTHER`，`battle_util.c:1967-2083`），**COLOR_CHANGE / ROUGH_SKIN / STATIC / POISON_POINT / FLAME_BODY / EFFECT_SPORE / CUTE_CHARM** 有了落点（勘误：ROUGH_SKIN 原作是 `maxHP/16`，单打此前按 1/8）；**MUD/WATER SPORT**（flag 挂使用者、读全场、减**威力**）、**SPIKES**（对面一侧、三层、入场 1/8-1/6-1/4）、**ROAR/WHIRLWIND**（双打要三只、不取搭档 party index、SUCTION_CUPS/ROOTED 挡下）、**INGRAIN**（回合末 1/16 + 锁换人）、**LEECH_SEED**（1/8 掉给播种者那一只）、**WISH**、**YAWN**、**MOONLIGHT/MORNING_SUN/SYNTHESIS**（三档天气）、PSYCH_UP / FLATTER / MEMENTO / FORESIGHT / ROLE_PLAY / SPITE / TELEPORT。

- ✅ **状态招第一批已接（M516）**（逐条 decomp 行号与测试映射见 `regression-m516/notes.md`）：
  - **PROTECT / DETECT / ENDURE**（`Cmd_setprotectlike`，`battle_script_commands.c:6220-6253`）：连开递减 100/50/25/12.5%（`:701`）、本回合末位行动者必失败（`:6228`）、回合末清；**护盾只护自己**——SURF/EARTHQUAKE 横扫照样打到没开盾的那只（`Cmd_attackcanceler`，`:896-905`）。
  - **REFLECT / LIGHT_SCREEN**（`Cmd_setreflect` `:6415-6433`、`Cmd_setlightscreen` `:7084-7101`）：整侧 5 回合、重复失败、双打播报团队版；伤害档是 **双打 `2 * (damage / 3)`**（`pokemon.c:2543-2548`/`2594-2599`，条件同样是守方还有两只），**会心不吃**。
  - **SAFEGUARD / MIST**（`:8266-8283`、`:7367-7383`）：整侧 5 回合，前者挡全部异常（`jumpifsideaffecting … SIDE_STATUS_SAFEGUARD`），后者挡能力下降（`Cmd_statbuffchange` 的 mistTimer 门，`:6680-6690`）——双打里盟友一起受益。
  - **HEAL_BELL / AROMATHERAPY**（`Cmd_healpartystatus`，`:7995-8100`）：双打比单打多治一个在场者 + 全体后备。
  - **SUBSTITUTE**（`Cmd_setsubstitute` `:7442-7467` + `Cmd_datahpupdate` `:1715-1785`）：1/4 HP 买娃娃，**整击都记在它身上**（不会溢出到本体），异常与能力下降也被它挡下。
  - **异常族改为按效果分派**（之前是按招式名的白名单）：SING / LOVELY_KISS / GRASS_WHISTLE / GLARE / WILL_O_WISP / POISON_GAS / SPORE / CONFUSE_RAY / SUPERSONIC / SWEET_KISS / TEETER_DANCE 全部接上，并补上**状态招自己的命中判定**（逐目标重掷，SING 55%、鬼火 75%）、按目标类别决定打击范围（`FOES_AND_ALLY` 走全场横扫）、以及 `status_immune` + 粉末/电系属性行的免疫表。
  - 搭车：**效果 id 自强化**（DEFENSE_CURL / COSMIC_POWER / FOCUS_ENERGY）、**HAZE**（全场能力等级清零）、**SOFT_BOILED / MILK_DRINK**（HealHalf）。
- ✅ **命名不匹配已修（M372）**：`parse_stat_effect` → `parse_stat_effects`，除短名外接受 decomp 的 `SPECIAL_ATTACK` / `SPECIAL_DEFENSE`，并补上 `EFFECT_BULK_UP` / `EFFECT_CALM_MIND` / `EFFECT_DRAGON_DANCE` 多段效果——AMNESIA/FAKE_TEARS/GROWTH/METAL_SOUND/TAIL_GLOW + BULK_UP/CALM_MIND/龙舞 全部复活（用例在案）。
- ✅ **伤害随机数与徽章加成已接（M372）**：`damage_spread`（85..=100%）位置与单打一致（命中后、会心前），逐击消耗一次 RNG；`DoubleBattle.badges` + 伤害点/AI 估算共用 `badge_boosted`。
- ✅ **目标 / 伤害 / 仇恨规则已按原作对齐（M515）**，差距清单与逐条 decomp 行号见 `regression-m515/notes.md`：
  - `MOVE_TARGET_BOTH` 在守方两只都活着时 **`/2`**（`pokemon.c:2552-2554`/`2603-2605`，位置在 `CalculateBaseDamage` 内、天气之前），且**逐目标现读**——第一只被打死后第二只吃全额（原作对第二个目标重跑整段命中脚本）。此前本仓库给全额，22 招（SURF/BLIZZARD/ROCK_SLIDE/HEAT_WAVE/ERUPTION…）在双打多打一倍。
  - `MOVE_TARGET_FOES_AND_ALLY`（EARTHQUAKE/SELF_DESTRUCT/EXPLOSION/MAGNITUDE）**友军吃全额**（原作的 `/2` 只写 `MOVE_TARGET_BOTH`），横扫按 **battler id** 升序跳过攻击者（`battle_script_commands.c:8532-8542`、`6307-6330`）——玩家左位是"敌左 → 友军 → 敌右"，此前是"先两敌、友军减半"。
  - **FOLLOW_ME** 落地（`battle_script_commands.c:8702-8706` + `battle_main.c:4027-4033`）：对面这一回合的 SELECTED/RANDOM 攻击全部改打诱饵，回合末清除；**LIGHTNING_ROD** 落地（`battle_main.c:4035-4085`）：电系招改打持有者并播报 "{X}'s LIGHTNING ROD took the attack!"，三代**只重定向不免疫**，伤害照落。
  - **`MOVE_TARGET_RANDOM`**（THRASH/PETAL_DANCE/OUTRAGE/UPROAR）不再沿用菜单选择，改为原作的 `Random() & 1` 二选一；**TEETER_DANCE** 遍历全场连友军一起混乱。
  - **双打 AI 目标**改为原作的掷币（`battle_ai_script_commands.c:316-323` 的 `gBattlerTarget = Random() & BIT_FLANK`，缺席翻边），并把评分用的那一只发出去（`battle_controller_opponent.c:1377-1382`）——此前评分算了目标却丢掉、一律打 foe slot 0。
- ✅ **特性第一刀已接（M517）**：显式接线从 LEVITATE / INTIMIDATE / LIGHTNING_ROD **3 个 → 18 个**（含共用核心可达 32 个），单打有效点 42 → **59**。本刀 10 组覆盖 7 种时机：属性下降免疫族（CLEAR_BODY/WHITE_SMOKE/HYPER_CUTTER/KEEN_EYE，`battle_script_commands.c:6705-6751`）、暴击免疫（SHELL_ARMOR/BATTLE_ARMOR，`:1196`）、反作用力免疫（ROCK_HEAD，`data/battle_scripts_1.s:3901`）、一击必杀免疫（STURDY，`battle_script_commands.c:7127`）、天气速度（SWIFT_SWIM/CHLOROPHYLL，`battle_main.c:3409-3421`）、自爆封锁（DAMP，`battle_script_commands.c:6261-6289`）、睡眠减半（EARLY_BIRD，`battle_util.c:1277-1288`）、命中率（SAND_VEIL/COMPOUND_EYES，`battle_script_commands.c:1069-1073`）、附加效果（SHIELD_DUST/SERENE_GRACE，`:2132`/`:2778`）、必逃（RUN_AWAY，`battle_main.c:3011-3013`）；判据抽到 `firered-data/src/abilities.rs`，两套引擎共用。差距清单、逐条行号、16 条证伪测试见 `regression-m517/notes.md`。
- ✅ **特性第二刀已接（M518）**：显式接线 18 → **27 个**（含共用核心可达 45 个），单打有效点 59 → **70**。本刀按 M517 清单的优先级做 8 组：**入场天气 DRIZZLE / SAND_STREAM / DROUGHT**（`battle_util.c:1748-1774`，带 `B_WEATHER_*_PERMANENT` 永不计时，双打四只逐只结算）、**CLOUD_NINE / AIR_LOCK 压制**（`include/battle_util.h:49` 的 `WEATHER_HAS_EFFECT`，两套引擎统一读 `eff_weather()`）、**RAIN_DISH**（`battle_util.c:1822-1834`）、**LIQUID_OOZE**（吸血/寄生反伤，`data/battle_scripts_1.s:347`/`:3229`）、**SUCTION_CUPS**（挡 ROAR，`:599`）、**OBLIVIOUS**（挡 ATTRACT + CUTE_CHARM 接触掷骰，`battle_script_commands.c:7297`/`:2073`）、**FLASH_FIRE 的 ×1.5 增幅**（`pokemon.c:2644`，此前只有免疫）、**PRESSURE 的每目标 PP**（`Cmd_ppreduce`，`:1123-1144`，双打按目标类别计费）；搭车 **TRACE**（`battle_util.c:2231-2288`，双打二选一）、**COLOR_CHANGE**（`battle_script_commands.c:1967-1980`）、**双打补齐 `ability_dmg_mult`**（HUGE_POWER/PURE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE 此前只接单打）。**勘误**：`SNOW_WARNING`/`ICE_BODY`/`HYDRATION`/`SOLAR_POWER` 是四代特性，本花名册 0 物种，不做；**修正 M517 记的"被挡的招不扣 PP"**——原作 `ppreduce` 在每张招式脚本头部（`BattleScript_EffectExplosion:379`、`BattleScript_SoundproofProtected:4121-4123`），现已照扣。差距清单、逐条行号、19 条证伪测试见 `regression-m518/notes.md`。
- ✅ **受击钩子另一半 + 两处半场 + 状态招收尾（M527）**（见 `regression-m527/notes.md`）：**SYNCHRONIZE**（中毒/麻痹/灼伤反弹给施加者，TOXIC 在出口降级、睡眠不反弹，`battle_util.c:2185-2210`）、**TRUANT**（上场那回合偷懒、之后隔一回合，`battle_script_commands.c:5002` + `battle_util.c:1868/1338`）、**SHED_SKIN**（回合末 1/3 治异常，`:1835-1856`）、**KING'S ROCK / SHELL BELL**（`ITEMEFFECT_KINGSROCK_SHELLBELL`，`:2994-3030`）；**FORESIGHT 的类型半场**（属性表 `TYPE_FORESIGHT` 哨兵行截断 NORMAL→GHOST / FIGHTING→GHOST，`battle_main.c:422` + `battle_script_commands.c:1305-1313`）；**TOXIC 的剧毒计数**（`maxHP/16 × 阶段`，每回合 +1 封顶 15，换人归零，`battle_util.c:817-828`）；状态招再清 21 条（NIGHTMARE / CURSE / GRUDGE / DESTINY_BOND / LOCK_ON / MEAN_LOOK / CONVERSION / MIRROR_MOVE / TRICK / BELLY_DRUM / PAIN_SPLIT / STOCKPILE 家族 / BATON_PASS / PERISH_SONG / REFRESH / TICKLE / SKILL_SWAP / RECYCLE）。
- - ✅ **「调用另一招」那一族已接（M570）**（逐条 decomp 行号与 11 个测试见 `regression-m570/notes.md`）：禁表 `sMovesForbiddenToCopy`（`battle_script_commands.c:707-729`，**含 `MIMIC_FORBIDDEN_END` / `METRONOME_FORBIDDEN_END` 两个哨兵的分段**）与 `IsInvalidForSleepTalkOrAssist`（`:7834-7844`）照抄进 `firered-data::battle`，METRONOME / MIMIC / SKETCH / SLEEP_TALK / ASSIST 五招共用。**METRONOME** 走原作的 `(Random() & 0x1FF) + 1` 重掷循环（`Cmd_metronome` `:7519-7548`，不再"合法集均匀抽"）；**MIMIC / SKETCH** 复制**目标上一招**（`Cmd_mimicattackcopy` `:7478-7516`）且 PP = `min(招式 PP, 5)`，SKETCH 是唯一写回队伍的那种（`copymovepermanently`，单打 `finish` / 双打 `game.rs` 收尾各一条写回路径）；**SLEEP_TALK** 用原作的不可用槽集（含 FOCUS_PUNCH / UPROAR / 蓄力招，**PP 不查**——掩码是 `~MOVE_LIMITATION_PP`）与 `Random() & 3` 重掷；**ASSIST** 遍历队伍（跳过自己那一只、蛋与空位）并按原作的**移位缩放** `validMoves[((Random() & 0xFF) * n) >> 8]` 抽取，不是取模。顺带补上双打的 **SNORE / SLEEP_TALK 睡眠豁免**（`battle_util.c:1290-1296`、`:3181-3185`）。
- **仍未接**：**受击钩子仍不完整**（道具侧其余命中触发、`SYNCHRONIZE` 的自伤分支、`TRACE` 之外的换场特性）；**BATON_PASS 的接棒对象**由骨架取"第一个还能打的"（原作弹队伍界面）；COUNTER/MIRROR_COAT 的双打目标（`:7567-7585`）；PLUS/MINUS、FORECAST（需形态系统）未做；战斗**画面**见下条与 §4。
- ✅ **画面第一刀：四个血条框的槽位 + 双方队伍球条（M535）**（布局表与逐条行号见 `regression-m535/notes.md`）：四框中心 = `InitBattlerHealthboxCoords` 的双打档 (159,75)/(44,19)/(171,100)/(32,44)（`battle_interface.c:737-753`），128×32 美术 = 原作两个 64×32 精灵（`:572-596`、`:659-668`）。**勘误（修 bug）**：玩家侧两片框的内容整体内缩 8px——昵称美术 x16 对对手 x8（`:1536`/`:1546`）、等级域 x72..95 对 x64..87（`:773-785`）、`HP` 标签 x32 对 x24、48px 血条 x48 对 x40（`SpriteCB_HealthBar :641-654`）、异常徽章 (16,16) 对 (8,16)（`:1605-1617`）；此前两片 doubles 美术共用单打对手框的槽位，玩家侧五个字段全错 8px。**新接**：两侧各一条六颗球的队伍球条（`CreatePartyStatusSummarySprites` `:1080-1249` 的 (232,96)/(8,40) 与球 (160+10i,92)/(30+10(5−s),36)、`10+7i` 帧计时、±120px 起步，随各自抛出按 `Task_HidePartyStatusSummary` 的 32 帧淡出）。框内异常徽章改读**在战**状态（原作读队伍记录 `:1607`），战后由 `finish_double` 写回。六条渲染级测试（含撤销即红的对照）。**画面剩余**：`hpNumbersNoBars`（START 切血条↔数字，`:992-1080`）。**已进 oracle（M536/M537）**：第 19 个场景 `double_battle` 把这套画面钉在 Route 12 的 Young Couple 双打上，M537 把差值从 3179px = 8.28% 收到 **343px = 0.89%**（框摆动、四格行动菜单、healthbox 墨水、Nidoran 字形各自落表并带单测）；剩下的是立绘两帧动画与玩家框左框的美术提取差，见 `regression-m537/notes.md`。
- ✅ **目标第二刀：己方目标 + 四格循环（M544）**（逐条行号、规则与截图见 `regression-m544/notes.md`）：控制器交回的是**四只里的一只**（`gMultiUsePlayerCursor`，`battle_controller_player.c:339-346`），`gBattlerTarget` 之后被整条效果链读——端口因此给 `Action` 加 `target_side`、`pick_target` 返回 `(Side, usize)`、**30 处**效果/伤害分支改用交回的那一侧（伤害落点 `strike(…, tgt_side, …)`、状态与能力变化族、PSYCH_UP / TRICK / PAIN_SPLIT / ENCORE / TAUNT / TORMENT / DISABLE / BIND / ATTRACT / TRANSFORM / SWAGGER / FLATTER / MEMENTO / ROLE_PLAY / NIGHTMARE / CURSE / SKILL_SWAP / TICKLE / FORESIGHT / LOCK_ON / MEAN_LOOK / MIRROR_MOVE / ROAR），PP 计费的 `PressureScope::Target` 同样读那一格；FOLLOW_ME / LIGHTNING_ROD / RANDOM 只对"打对面"生效，所以己方目标**直取**。光标改成 `sTargetIdentities`（`:171`）的四格环（LEFT/UP 往前、RIGHT/DOWN 往后，`:319`/`:360`），每步跳过被指挥的那只（`MOVE_TARGET_USER_OR_SELECTED` 例外，`:378-390`）与缺席/倒下的（`:381`），开在对面 LEFT（`:493-497`）；选中者眨眼（`SpriteCB_ShowAsMoveTarget`，`battle_main.c:2020`）外，其血条框接上 `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`（`:326-338`）的 ±1px 摆动。五条单测（`tests544`，含"指向搭档的招真打到搭档"两条，撤销即红）。**剩余**：`MOVE_TARGET_USER_OR_SELECTED` 那条跳过规则在火红**没有招式带这个位**（`grep -c` = 0），只有代码路径没有用例；敌方 AI 的目标仍恒为玩家侧（原作里"给搭档 HELPING_HAND"的敌方配合未建模）。
- ✅ **BAG 槽：道具相位 + 目标规则 + 回合归属（M545）**（逐条行号与截图见 `regression-m545/notes.md`）：`B_ACTION_USE_ITEM` → `PlayerHandleChooseItem` → `CB2_BagMenuFromBattle`（`battle_controller_player.c:2456-2461`、`item_menu.c:350-353`），端口把单打的背包列表抽成 `battle.rs:draw_bag_list` 两边共用，并新增 `item_picking` 子相位复用双打队伍界面。**目标规则照原作分三档**：球（训练家战 `BattleScript_TrainerBallBlock`，`battle_scripts_2.s:116-122`；本端口没有野生双打，故只有这一档可跑）；`BattleUseFunc_StatBooster` 的 X 系 / DIRE HIT / GUARD SPEC **落在正在被指挥的那只**（`item_use.c:755-764` 读 `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]`，不开队伍界面，消息是 `BufferStatRoseMessage`/`gBattleText_GetPumped`/`gBattleText_MistShroud`）；`ITEM_TYPE_PARTY_MENU` 的药系开**双打队伍界面**（`GetPartyLayoutFromBattleType` → `PARTY_LAYOUT_DOUBLE`，`party_menu.c:5823-5830`；`PARTY_MSG_USE_ON_WHICH_MON` = "Use on which POKéMON?"），四只在场 + 后备都能选，**搭档是合法目标、原作无额外限制**。药效整条复用单打的 `crate::bag_use::apply_item_to_pokemon`。**回合归属**：用道具不立刻交棒（背包留着），关背包时才落 `B_ACTION_USE_ITEM`（`battle_main.c:3295-3306`），轮到它什么都不做只吃回合（`BattleScript_PlayerUseItem` = `moveendcase 15; end`，`battle_scripts_2.s:130-132`）。同时修掉 live battler 与 `player_party` 行不同步的旧账（换人/倒下时 `store_battler` 回写、每帧镜像在场两只、`finish_double` 写回整份队伍）。九条单测（`tests545`），两条撤销即红已验证。
- ✅ **战斗背包的原作画面 + PP 类道具的"选哪一招"（M546）**（逐条行号与截图见 `regression-m546/notes.md`）：战斗背包与野外是**同一个菜单**（`InitBagWindows` 只在 ITEMMENULOCATION_ITEMPC 换窗口组，`bag.c:199-203`；战斗位置只改 A 菜单的行，`item_menu.c:1344-1358`），端口把野外那张背包页抽成 `battle.rs:draw_bag_page` 三处共用（野外 `bag_open` 仍 0px），新增 `BattleBag`/`draw_battle_bag` 与消息窗 5（`DisplayItemMessageInBag`，`:1018-1025`），单打与双打都整屏换；M545 的占位列表删除。**PP 类道具**照 `ItemUseCB_TryRestorePP`（`party_menu.c:4591-4616`）先队伍界面再 `ShowMoveSelectWindow`（`:4548-4571`，`sMoveSelectWindowTemplate` (144,88)-(232,152)，一行一招，"Restore which move?"），ELIXIR 族跳过窗口，**PP UP / PP MAX 的 `battleUsage=0` 照原作禁掉**；单打（`item_party`/`item_move`）与双打（`pp_move`）共用 `party_menu::MoveWindow`，结算走 `bag_use::finish_move_choice`。五条单测（`tests546`），两条撤销即红已验证。**剩余**：单打药系/球的目标选择（原作也开队伍界面，单打引擎还没有那张屏）；敌方 AI 不用道具。
- ✅ **PP 与携带道具写回队伍（M547）**（逐条行号与度量表见 `regression-m547/notes.md`）：原作里战斗读写的**就是**队伍记录——`Cmd_ppreduce`（`battle_script_commands.c:1147-1162`）扣完立刻 `BtlController_EmitSetMonData`，控制器落 `SetMonData(&gPlayerParty[monId], MON_DATA_PP1 + slot, …)`（`battle_controller_player.c:1933-1937`）；端口分"战斗副本 + 队伍行"两份，收尾时显式同步：新增共用 `battle::sync_battle_pp`（按招式名写回、夹在队伍行自己的 `max_pp_with_bonus` 上限内），单打 `try_switch_with`（`battle.rs:2722`）与 `finish`（`:9039`）、双打 `store_battler`（`double_battle.rs:4800`）与 `game::finish_double`（`game.rs:9808`）都写回 `moves`（PP）与 `held_item`（TRICK 交换、吃掉的树果）。**临时改动不写回**：MIMIC 改的是槽位名字、TRANSFORM 改的是整套招式/种族/特性——按名匹配天然漏不进去，`transformed` 的 battler 另外显式跳过（原作收场时丢弃战斗副本）。五条单测，三处撤销即红已验证。**MIMIC 的 PP 已按原作收口（M570）**：复制来的槽是 `min(招式自身 PP, 5)`，不再固定 5/10。

### 3.3 AI（~25% → **~95%**，M513/M514 出招与换人 + M548 道具 + M557 CV 全部与双打道具）

原作是 1970 行脚本解释器 + 3259 行 AI 脚本、9 个旗标；本仓库是
`battle.rs:2513-4130`（评分 / 惩罚 / CV / 换人四组函数）的打分器。
**M513 前的实偏差**（均已复核）：选招用严格 `>` 比较，同分永远取下标最小者（原作
`Random()%numOfBestMoves`）；AI 完全不消耗 RNG（原作每招抽 `simulatedRNG = 100 - Random()%16`）；
`TRY_TO_FAINT` 是提前 `return`，绕过移动限制与 CHECK_BAD_MOVE；CHECK_BAD_MOVE 只有 4 条判断；
被定身/折磨/挑拨的招照挑（引擎随后判失败）；换人只在"当前最好相性 ≤0.5"时触发。

**M513 已修**（`firered/docs/regression-m513/notes.md` 有逐条 decomp 行号与测试映射）：

- **旗标可达性实测**：`src/data/trainers.h` 742 行只有两种旗标值——657 行
  `CHECK_BAD_MOVE`、85 行 `CHECK_BAD_MOVE|TRY_TO_FAINT|CHECK_VIABILITY`；
  bit3..bit9（SETUP_FIRST_TURN / RISKY / PREFER_STRONGEST_MOVE / PREFER_BATON_PASS /
  DOUBLE_BATTLE / HP_AWARE / UNKNOWN）**在火红永不触发**，实现即死代码。
- **移动限制门**（`battle_util.c:361-400` ← `battle_ai_script_commands.c:302-311`）：
  无 PP / 定身 / 折磨 / 挑拨 / 封印 / 鼓掌锁的招不再进入评分（原先 AI 会白送回合）。
- **CHECK_BAD_MOVE 高频子集**（`data/battle_ai_scripts.s:52-602`）：能力等级触底/顶格、
  异常与状态的重复、天气/屏幕/寄生/替身/集气/扎根/蓄力/佯攻/自爆交易/一击必杀/特性阻挡
  （WONDER_GUARD、SOUNDPROOF）等约 45 个效果族。**覆盖率实测：非伤害招槽 504/580 = 86.9%**
  （原先只看 4 条）。判决形式是"丢弃"而非原作的 -8/-10（本端口的分数量纲不同，见 notes §4.2）。
- **TRY_TO_FAINT 改加分制**（`ai_scripts.s:2767-2789`）：KO 给该招 +500（先制 +600），
  自爆类豁免加分；KO 估算带 85..100% 抖动。被前两条否掉的招不会再靠"能 KO"翻盘。
- **CHECK_VIABILITY 的 3 条 HP 规则**（`AI_CV_Heal`/`Rest`/`SelfKO`，`ai_scripts.s:1395-1426,
  1476-1510, 802-831`）：满血治疗丢弃、>70% 治疗 ×0.4、自爆按血量调权。
- **同分随机 + simulatedRNG**（`battle_ai_script_commands.c:305-311, 389-408`）。

**M514 已修**（`firered/docs/regression-m514/notes.md` 有逐条 decomp 行号与测试映射）：

- **分数模型换成原作的"100 基线 + 脚本 nudge"**（`battle_ai_script_commands.c:298-300`
  起手 100、`:525-533` 每步压 0、`:389-408` 最高分里随机抽一个、`:305-311` 每槽
  `simulatedRNG = 100 - Random()%16`）。657 个只跑 CHECK_BAD_MOVE 的训练家如今和原作一样
  在"没被判坏的招"里**同分抽签**——M513 之前是固定挑伤害最高的招。
- **CHECK_BAD_MOVE 逐条惩罚分**：51 个 `AI_CBM_*` 判据按脚本自己的 -5/-8/-10/-12 计分
  （不再是"有替代就丢弃"）；`AI_TryToFaint` 的 +4/+6、自爆豁免、非最强招 -1 照抄
  （`data/battle_ai_scripts.s:2767-2789`）。
- **CV 从 3 条补到 38 个入口**（`:653-776` 的分派表）：能力升降/命中闪避的全套 HP 与等级
  分档、睡眠/麻痹/中毒/剧毒/混乱、治愈与休息、光墙反射盾、剧毒/寄生、佯攻/替身/自我暗示…
  **实测：原作有 CV 入口的 580 个非伤害招槽里覆盖 512 中的 448（87.5%）**。
- **换人 AI 走原作流程**（`battle_ai_switch_items.c`）：`ShouldSwitch`(:302-356) 的门 +
  五条链（灭亡歌/奇妙守护/吸收特性/自然回复/被抵抗的上一招）+ `GetMostSuitableMonToSwitchInto`
  (:428-544) 的类型排序与"必须有超效招，否则作废重挑"；旗标门去掉（原作对所有训练家生效）。
- **道具 AI 走 `ShouldUseItem` 全规则（M548）**：`BattleAI_HandleItemUseBeforeAISetup`
  (:262-286) 的 4 槽托盘 + `itemsNo`、`:580` 的"队伍还大就不动靠后的槽"预算规则、
  `GetAI_ItemType`(:546-560) 的五类分类（含 `AI_ITEM_NOT_RECOGNIZABLE` 中止扫描的 quirk）、
  逐类的使用判据（1/4 血线 / 伤口大于药量 / ITEM3 位比对 / isFirstTurn）与
  `AI_itemFlags`；效果经 `Cmd_useitemonopponent`(:6050-6056) 对应的**玩家侧同一张表**
  （`bag_use::apply_item_to_pokemon`），消息照原作三条一页
  （`data/battle_scripts_2.s:134-169`）。实测：742 行训练家只有 60 行带道具
  （FULL_RESTORE/HYPER_POTION/FULL_HEAL/SUPER_POTION 四种），X 道具与护身符无人携带。

**M557 已修**（`firered/docs/regression-m557/notes.md`）：`AI_CheckViability` 的
**89 个入口全部落地**（`data/battle_ai_scripts.s:653-776` 的分派表，逐条标行号；
非伤害招槽里原作有入口的 512 个全覆盖，88.3%），保留了 Facade/SemiInvulnerable/
Pursuit 等原作 quirk；**双打敌方会用道具**——`AI_TrySwitchOrUseItem` 的道具半场
接进 `double_battle.rs`（每个在场 battler 各判一次），判定用与单打共享的
`should_use_item`、效果走同一张 `bag_use` 表、页面共用 `ai_item_effect_page`，
并按 `HandleAction_UseItem` 在出手顺位上落地。

**M558 已修**（`firered/docs/regression-m558/notes.md`）：**双打敌方的换人**——
`ShouldSwitch`(:302-356) 的双打读法整条接进 `double_battle.rs`
（`enemy_should_switch`：整侧 SHADOW_TAG·ARENA_TRAP 门、`availableToSwitch`
排除搭档已挑的行 :337-338、四条链里 WonderGuard 双打直接跳过、否决覆盖两只对手、
`FindMonWithFlagsAndSuperEffective` 的反击对象取 `gLastHitBy`）、
`GetMostSuitableMonToSwitchInto`(:437-448) 的 `Random() & BIT_FLANK` 随机对手与
共享的 `best_switch_in`、`AI_TrySwitchOrUseItem`(:358-400) 的"换人优先于道具"
顺序与 `B_ACTION_SWITCH` 落地（交换 bench 行 + 原作两条消息 + SPIKES/天气·TRACE/
威吓/球条，当回合不出招）。新增 `DoubleBattler::last_hit_move` / `last_hit_by`
（`gLastLandedMoves` / `gLastHitBy`）；`best_switch_in` / `mon_has_se_move` /
`stats_raised` 抽成单打双打共享（单打改为委托，行为不变）。

**仍未接**：`MAGNET_PULL` 的钢判定（端口无该场效果，单打同样跳过）；
`last_hit_move` 只在伤害路径写（原作状态招也算"落地"）；换人者在本回合动作落地前
被打倒时那条待执行换人不丢弃（玩家侧同一处理）；玩家侧手动换人缺
`entry_abilities`（天气族/TRACE，敌方这条已走）；`AI_CBM_*` 的 -12 分支因 `TypeChart` 把吸收特性折进相性 0
而不可达；CLEAR_BODY/WHITE_SMOKE/KEEN_EYE/HYPER_CUTTER 的阻挡（AI 与引擎都缺，需同步）；
引擎的 IMPRISON 门过宽；`if_has_move_with_effect AI_TARGET` 的"招式槽 × 历史槽"配对 quirk
未复刻；双打 AI 的**目标**已按原作掷币（M515，`battle_ai_script_commands.c:316-323`），
但 `AI_CBM_*` 的双打分派仍未逐条核对（原作 `AI_DoubleBattle` 在火红是空脚本，故双打沿用本逻辑）。
**量化方式**：可达旗标脚本 3/3 落地、分数模型一致、CV 入口 89/89（非伤害招槽覆盖
88.3%）、换人闭环（单打 + 双打：门/四条链/否决/挑人/落地/消息）、道具闭环
（单打 + 双打：规则+效果+消息）→ 取 ~97%（估算；余项见 m558 §5）。

### 3.4 移动/碰撞（结构性缺口）

- **elevation 层 — ✅ 已补（M370）**：原先 `is_blocked` 只看碰撞位（bit10-11），忽略 elevation（bit12-15）。
  - 实测 PalletTown 有 12 格 `collision=0, elevation=1`（水面）可走；全国约 2.7 万格水面同理 → 不用冲浪可横渡海洋。
  - **修复**：`GameMap::elevation_at`（bits 12-15）+ `IsElevationMismatchAt` 逐条移植（`event_object_movement.c:8346`：0/15 无约束、非零须与行动者所在格的 elevation 一致）；行动者的 elevation 即其所在格读数（`ObjectEventUpdateElevation`）。SURF 保留原语义：水面（0x10-0x1B 水族）与陆地的 elevation 落差由 `FLDEFF_USE_SURF` 越过——本仓库无该 field effect，改为"会冲浪者跨越含水的落差"。
  - 测试钉住：PalletTown 岸边→水面在无 SURF 时不可走（真实按键 + 碰撞视图两种断言）、有 SURF 可入水与上岸、elevation 0 的中继格可跨高度（宝可梦中心楼梯）、审计同款 elevation 感知 BFS 证明"步行渡海"路线消失。
- **单向障碍 — ✅ 已补（M370）**：`IsMetatileDirectionallyImpassable`（`event_object_movement.c:4889`）+ 四张 `MetatileBehavior_Is*Blocked` 谓词逐条移植（0x30-0x37，读"离开的格"与"进入的格"两条边）；样例：VermilionCity_PokemonFanClub 柜台 (3,5)/(4,5) 之间的穿越两个方向都被拒、而从西侧进入该格照常。
  - 调试网格把 `0x30-0x33` 标成 `l` 的错标保留（驱动侧当作避让格处理），真正的跳台是 `0x38-0x3B`。
- **台阶（MB_JUMP_*）— ✅ 已补（M563）**：1042 格 `MB_JUMP_*`（37 图）原先在端口是硬墙，玩家只能撞。
  - 实测（M563 复测，`ledge_tiles_worldwide_match_the_audit`）：东 `0x38` **39 格 / 9 图**、西 `0x39` **41 / 8**、北 `0x3A` **0（原作地图里一格都没有）**、南 `0x3B` **962 / 36**，合计 **1042** 格；Route1 的 61 格 `0x3B` 仍在（`:5` 一行）。
  - **实现**：`ledge_jump_direction`（`GetLedgeJumpDirection` 的谓词表，`event_object_movement.c:8303-8327`；四个谓词是单值相等，`metatile_behavior.c:32-62`）+ `ledge_hop_landing`（近格对方向、远格可走）；玩家侧 `LedgeHop` 状态按 `PlayerJumpLedge`（`field_player_avatar.c:905-909`）播 `jump_2_*`——**32 帧两格 + `sJumpY_High` 弧线**，起步 `SE_LEDGE`、计数 `GAME_STAT_JUMPED_DOWN_LEDGES`（`game_stat.h:47`）、只在落格调一次 `on_arrive`（中途那格是台阶本身，不许触发坐标触发器/warp）。`is_blocked` 保持"墙"语义不变（NPC/寻路/BFS 照旧）。
  - **仍未做**：骑行/越野车版跳台阶（`src/bike.c:170-210`、`PlayerLedgeHoppingWheelie` `field_player_avatar.c:970-974`，本仓库无越野车）；NPC 自己不跳（原作对象事件也走碰撞，只有玩家这条路径）。

### 3.5 脚本解释器（M565 起有线性执行器）

- **M565：线性对象脚本执行器**（不是完整 VM，但不再是"零解释器"）：
  `scripts/extract_object_scripts.py` 把 decomp 的 `scripts.inc` 编译成语句表
  （`assets/scripts/objects.json`：**1250** 个带脚本的对象 → 编译 **1250**（M566
  全部进表）、**1043 runnable**（M566），支持 **67** 个命令；**M587 后：1217 runnable
  / 134 个命令 / 56 个 special 名字**；coord/bg 触发器是 **第二张表**
  `assets/scripts/triggers.json`，**463/491 runnable**），
  `firered-data::object_scripts` 加载，
  `game.rs` 的 `ScriptRun` 在运行时按栈执行（`call`/`return`/`goto`/
  `goto_if_*`/`msgbox`(含 YES/NO)/`applymovement`/`trainerbattle_*`/`setvar`/
  `setflag`/`playse` 族/`special` 那 56 个名字…）。**只有闭包里每条命令都支持才接管**，
  其余整条回退到手写那句（不半执行）；`goto_if_questlog` 恒不跳（火红没有
  Quest Log）。覆盖数字与自检见 `scripts/verify_script_coverage.py`（0 problems、
  注错校准 3/3）、`docs/regression-m565/notes.md` 与 `docs/regression-m566/notes.md`。
- **M566 的三刀**：①**表外目标**不再被静默跳过——`call`/`goto`/`goto_if_*` 指向
  表外标签的对象脚本在抽取阶段就判 `runnable=false`（清单进资产
  `out_of_table_calls`，现 **0** 条），运行时碰到表外目标**整体中止**；②**rematch
  族**（`trainerbattle_rematch`/`_double` + `specialvar ShouldTryRematchBattle`）
  754 → **988**；③**famechecker 与小族**（`famechecker` 展开成宏自己的
  `setvar`×2 + `special SetFlavorTextFlagFromSpecialVars`、`switch`/`case` 跳表、
  `checkplayergender`、`copyobjectxytoperm`、`setwildbattle`+`dowildbattle`）
  988 → **1043**。③ 顺带修掉三处**解析级**半执行：`data/scripts/*.inc` 的单冒号
  标签 `Foo:`、地图 `.macro` 体被当成上一段的语句、**落穿**（一段末尾继续执行下
  一个标签，尾巴现在抄进表里）。
- **M567 的显隐刀**：对象在场改由模板的 `flag` 决定（`assets/flags.json` 1469 个
  名字 + 区间、TEMP 语义、南缘障碍特例、`addobject`/`removeobject` 进执行器），
  1043 → **1049** runnable、69 个命令；`spawn_npcs` 的手写在场特例 21 → 6 条。
  见 `docs/regression-m567/notes.md`。
- **M574 的五族**（把挡路榜第一批扫掉）：字符串缓冲族（七个 `buffer*` +
  `{STR_VAR_n}` 打印替换，含 `src/strings.c` 里那 29 条 `STDSTRING_*`）、
  `waitbuttonpress`、`pokemart`（开 `events.marts` 的表）、
  `incrementgamestat`/`getgamestat`（`game_stat.h` 的 52 个计数建通用表 + 进存档）、
  秘传技字段效果族的 `checkpartymove`/`setfieldeffectargument` 与三种障碍
  `dofieldeffect`（其余字段效果整体停下）。**runnable 1049 → 1080**、命令 69 → **85**。
  见 `docs/regression-m574/notes.md`。
- **M575 的 `multichoice`**（挡路榜第一名，含整个 Pokémon Center 护士族）：
  ✅ **已支持**。列表资产（`scripts/extract_multichoice.py` → `assets/multichoice.json`：
  `sMultichoiceLists` 的 **65 张表 / 217 行**，`src/script_menu.c:505-570`）、数据层
  （`firered-data::multichoice` + `SCR_MENU_CANCEL`/`SCR_MENU_UNSET`）、运行时窗口
  **复用端口既有的 `MultichoiceMenu`**（几何照 `DrawVerticalMultichoiceMenu`，
  `src/script_menu.c:713-751`：宽度 `(最宽行 + 9) / 8 + 1`、超 28 格往左拉、
  `GetMCWindowHeight` 高度表、行距 14px、光标在窗口 x 0），脚本侧只加
  `ScriptMultichoice`（`ignoreBPress` 低 bit、`count > 3` 环绕、B → `SCR_MENU_CANCEL`、
  A → 行下标 → `VAR_RESULT`）与 `ScriptWait::Multichoice`（`ScriptContext_Stop` /
  `ScriptContext_Enable`）。护士链的四个 `special`（`HealPlayerParty` 治队伍 + 重设
  白屏点、`IsPlayerNotInTrainerTowerLobby`、`BufferUnionRoomPlayerName`、
  `SetUsedPkmnCenterQuestLogEvent`）与 `dofieldeffect FLDEFF_POKECENTER_HEAL` 一并接上，
  **护士交互以脚本为权威**（跑不动才回退手写治疗）。**runnable 1080 → 1104**、
  命令 85 → **86**；44 条带 `multichoice` 的脚本里 21 条转由执行器接管
  （20 条护士脚本全在内），剩 23 条卡在别的族。见 `docs/regression-m575/notes.md`。
- **M576 的 `special` 白名单第一批**：执行器认的 special 名字 9 → **24**。
  ✅ 真做：`ChoosePartyMon` / `ChooseMonForMoveTutor`（端口既有队伍页 +
  `TryTutorSelectedMon` 的三档：学不会/已会停在菜单、有空位直接教、四招走"换哪一招"
  页；教招表 `sTutorMoves` + `sTutorLearnsets` 387 物种位图）、`GetBattleOutcome`
  （新增 `gBattleOutcome`，捕获 7 / 胜 1 / 负 2 / 逃 4）、交换四连
  （`sInGameTrades` 9 条 + `GetInGameTradeSpeciesInfo` / `GetTradeSpecies` /
  `CreateInGameTradePokemon` / `DoInGameTradeScene` 四个 special + 交易场景 + 换队）、
  渡船五连（目的地列表、行→`SEAGALLOP_*`、HI-SPEED 号、`x < 24`、
  `sSeag` 的坞口 warp 与海面/渡轮/尾迹动画）、`UpdatePickStateFromSpecialVar8005`
  （**只记录条目**——端口没有 Fame Checker 屏幕，状态进 `fame_pick_state` 可读回）。
  ⚪ no-op（有依据）：`DisableMsgBoxWalkaway`（`src/script.c:245-248` 只是立标志，
  端口的对话框不会把玩家带走）。
  **runnable 1104 → 1150**、可引台词 1056 → **1190**；非 runnable 146 → **100**，
  只差 special 名字的脚本 76 → **30**。两处按原作勘误：`specialvar VAR, X` 真的写
  `VAR`（原先写死 `VAR_RESULT`）；`gSpecialVars`（0x8000+）不再随换图清零
  （`GetVarPointer` 给的是独立 EWRAM 数组）。见 `docs/regression-m576/notes.md`。
- **M577 的命令长尾与 special 第二批**：✅ 命令 +15（`goto_if_lt`/`goto_if_gt`、
  `givemon`（队伍→PC 箱两级 + 图鉴登记）、`getpartysize`、`additem`/`removeitem`
  （单堆要够）、`setmonmove`、`setmetatile`（elevation 保留 + 碰撞位）、
  `checkcoins`/`addcoins`/`removecoins`（**反向答复**）、`showmonpic`/`hidemonpic`、
  `getplayerxy`、`fadedefaultbgm`），special +13（昵称两名、粉丝俱乐部三连、
  `ShouldShowBoxWasFullMessage`、`GetPCBoxToSendMon`、`StartLegendaryBattle`、
  `IsNationalPokedexEnabled`、`GetPokedexCount`、`CountPartyNonEggMons`、
  `DoesPlayerPartyContainSpecies`、`CalculatePlayerPartyCount`）。
  ⚪ no-op（有依据）：`DrawWholeMapView`（`src/field_camera.c:93-97` 是相机重画 BG
  缓冲，端口每帧从地图网格画整屏）。**runnable 1150 → 1190**、命令 86 → **101**、
  special 名字 24 → **37**、可引台词 1190 → **1341**；非 runnable 100 → **60**，
  只差 special 的脚本 30 → **21**。抽取器三处口径：`.equ`/`.set` 解析、算术折叠、
  `METATILE_*` 常量池。见 `docs/regression-m577/notes.md`。
- **M578 的第三批**：✅ 命令 +21（`checkitem`/`msgreceiveditem`/`putitemaway`、
  金钱六连（`addmoney`/`removemoney`/`checkmoney`/`showmoneybox`/`hidemoneybox`/
  `updatemoneybox`）、代币箱三连、`warp`/`warpsilent`、门动画三连
  （`opendoor`/`closedoor`/`waitdooranim`）、`goto_if_defeated`/`_not_defeated`、
  `setobjectxyperm`），special +3（`CloseLink`/`HelpSystem_Enable`/`HelpSystem_Disable`
  ——**都是有依据的 no-op**：端口没有联机与帮助系统，`src/link.c:419` 与
  `src/help_system.c:1905-1917` 要动的状态在端口不存在）。**runnable 1190 → 1207**、
  命令 101 → **122**、special 名字 37 → **40**、可引台词 1341 → **1430**；
  非 runnable 60 → **43**。那一批的 top10 挡路清单（下一刀）见
  `docs/regression-m578/notes.md`。同轮还把 §5 的十处过时 ❌/⚠️ 逐行复核改成 ✅
  （每处带测试/回归场景证据）并把 §0 的四行数字重算（口径写明）。
- **M579 的第四刀（训练家塔整块）**：`asm/macros/trainer_tower.inc` 的 21 条 `ttower_*`
  宏在抽取阶段展开成 `setvar VAR_0x8004, N` + `special CallTrainerTowerFunc`（`getspeech`
  连 `VAR_0x8005`/`VAR_0x8006`、`dobattle` 的 `VAR_0x8005`、`getchallengetype` 的 FALSE
  一起），`CallTrainerTowerFunc` 按 `sTrainerTowerFunctions`（src/trainer_tower.c:328-349）
  分派 21 项——**1213 runnable**、special 名字 40 → **42**、非 runnable 43 → **37**、
  可引台词 1430 → **1439**。塔的 12 条对象脚本 **12/12** 可跑，触发器 6/8（电梯选层仍差
  `multichoicedefault`/`setdynamicwarp`，记录板 `ShowBattleRecords` 未接）。
- **M580 的第五刀（触发器通道四族 + 电梯）**：`SetHiddenItemFlag`/`SetSeenMon`/
  `ShakeScreen`、`SetVermilionTrashCans`/`braillemessage`（+`braillemessage_wait` 宏与
  `BrailleCursorToggle` 的 no-op）、`playslotmachine`/`GetRandomSlotMachineId`、
  `trainerbattle_earlyrival`、`setdynamicwarp` + 电梯四件套 + `AnimateElevator` 全部落地
  ——**触发器表 367 → 458/491（93.3%）**、对象脚本 1213 → **1215**、命令 122 → **127**、
  special 名字 42 → **53**、可引台词 1439 → **1443**。sign（bg event）的通用分支同时查
  两张表，所以这批标签真跑（内容回归 `mt-ember-braille-slab` 是证据之一）。
- **仍未支持**（M580 后实测的挡路 top10，按脚本条数；`scripts/verify_script_coverage.py`
  同口径）。**触发器侧剩 33 条**：`EnterColosseumPlayerSpot` 6、`ChooseHalfPartyForBattle` 4、
  `EnterSafariMode` 3、`IsThereRoomInAnyBoxForMorePokemon` 3、`multichoicedefault` 3、
  `SpawnCameraObject`/`RemoveCameraObject` 各 2、`OpenMuseumFossilPic`/
  `CloseMuseumFossilPic` 各 2、`ListMenu` 2（**联机族、Safari 族、相机对象与博物馆画框
  明确不做**）。**对象侧剩 35 条**：`hideobjectat` 3、`seteventmon` 2、
  `messageautoscroll` 2、`Field_AskSaveTheGame` 4（只差它 1）、
  `IsWirelessAdapterConnected` 3、`ListMenu` 2（**只差它 2**）、`IsBadEggInParty` 2、
  `SetCableClubWarp` 2、`SavePlayerParty` 2、`DoesPartyHaveEnigmaBerry` 2、
  `trywondercardscript`/`savebgm`/`setwarp`/`warpspinenter`/`giveegg` 各 1；
  `special`/`specialvar` 还缺 **97 个名字**（**只差 special 的脚本 28 条**）。
- 原作靠 `src/script.c` 字节码解释器驱动 24850 行 `data/maps/*/scripts.inc`；
  本仓库**没有完整 VM**（`scr_cmd`/ScriptContext 零命中），上面这条是它的线性替代。
- **M585 的两处执行器语义按原作改对**（审阅者逐条核对发现的偏差）：
  ① **帧语义**——原作 `ScriptContext_RunScript`（src/script.c:82）一帧内连续
  `RunScriptCommand`，直到某条指令要求等待；端口此前每帧最多 4 条（起始帧 32），
  等于给所有过场偷偷加了节拍。现在一帧跑到该等的地方才停，只留 `SCRIPT_SANITY_CMDS`
  = 256 条/帧的**端口自保**（防畸形语句表把一帧卡死，原作没有这个上限）。场景节奏
  从此一律由 `delay`/`waitmovement`/`msgbox`/`waitse` 这类显式等待决定。
  ② **声音等待**——`waitse`/`waitfanfare`/`waitmoncry` 等的是声音**本身的长度**
  （`IsSEPlaying` src/sound.c:612-619 / `IsFanfareTaskInactive` src/scrcmd.c:909-918 /
  `IsCryFinished` :2097-2101），端口此前一律按固定 24 帧。现在按资产自带的时长
  （SE 与 fanfare 走 m4a 序列帧数、叫声走渲染秒数 × 60），不依赖 `audio` feature。
- **M586 的第三张表（地图脚本）**：每张图自己的 `<Map>_MapScripts::` 表接进同一层
  ——`assets/scripts/map_scripts.json`（**163 张图 / 209 标签 / 79 可跑**），五个
  "立刻跑"的 tag（ON_LOAD / ON_TRANSITION / ON_RESUME / ON_RETURN_TO_FIELD /
  ON_WARP_INTO_MAP）在对应时刻跑（`RunScriptImmediately`，不等按键），
  `ON_FRAME_TABLE` **每帧**查变量比较表（`VarGet(var1) == VarGet(var2)`，命中就由
  脚本接管、跑完才回野外）。**79 个 map/tag 对**由数据驱动（M587 清障后 **174 个标签 /
  236 个 map/tag 对**，见下一条）；端口手接的两块已删
  （Silph Co 的门 10 张图、胜利之路的路障 3 张图），另有 37 个可跑的对仍走手写场面
  （M587 清障后是 **59** 个对，那张清单里的图家族不变）
  （`MAP_SCRIPTS_HAND_WRITTEN` 逐条写理由：维里迪安商店的包裹戏、四岛对手戏、冰瀑链、
  粉丝俱乐部首批场面、四间联盟房、训练家塔自己的状态机）。
- **M587 的依赖表清障**：`scripts/blocking_dependencies.py` 从资产现算"每条被拒脚本
  卡在谁手上、谁只差一条就通"，按它的顶部补命令与 `special`。**地图脚本 79 → 174 可跑**
  （被拒 130 → **35**）、对象 1215 → **1217**（被拒 35 → 33）、触发器 458 → **463**
  （被拒 33 → 28），命令 127 → **134**、`special` 53 → **56**。补的七条命令是
  `setworldmapflag`（区域地图 = 旗标层）、`setrespawn`（新资产 `assets/heal_locations.json`
  20 条 + `SetWhiteoutRespawnWarpAndHealerNpc` 的五个专属落点）、
  `setobjectmovementtype`/`setobjectxyperm`（**模板写**：进图时清、出生时读，照
  `LoadObjEventTemplatesFromHeader` + `RunOnTransitionMapScript` 的寿命）、`turnobject`
  （含 `LOCALID_PLAYER`）、`setweather`/`doweather`（**只做状态**，粒子/调色板未画）、
  `savebgm`（连 `fadedefaultbgm` 一起摆对：地图自己的曲子 vs 存档里那条，
  后者由回野外时的 `Overworld_PlaySpecialMapMusic` 消费）；三个 `special` 是
  `StartOldManTutorialBattle`（WEEDLE L5 教学战 + 类型旗标状态，老头代投球/切片转场未做）、
  `DoPokemonLeagueLightingEffect`（**任务机对齐、调色板未画**）、
  `EnterColosseumPlayerSpot`（**no-op**：端口没有联机传输，依据写在实现处）。
  基线表 `docs/regression-m586/dependencies.md` 保留，刷新后的在
  `docs/regression-m587/dependencies.md`，细节与近似清单见
  `docs/regression-m587/notes.md`。
- **以下是 M565 之前记的根因，保留作背景；过时的数字已就地更新**：
  - `coord_events` 原先是裸 `serde_json::Value`、**零消费**（M519 起已是有类型的
    `CoordEvent` + 按 `var_value` 武装的触发器派发，`firered-data/src/events.rs`）。
  - 资产转换器只保留每对象的 4 件事（首条 `msgbox`、`trainerbattle_single` id、
    `finditem`/`giveitem`、`pokemart` 标签，`tools/firered-asset-converter/convert.py:484-632`）
    ——**M565 起另有 `assets/scripts/objects.json` 的完整语句表**，执行器读它。
  - 剧情原先全靠 `game.rs` 的 2315 行手写 `if` 链、**67 个脚本标签** vs 资产里 1611 个
    ——**M566 起 1043 条对象脚本由执行器接管**，手写链退为回退路径。
  - 旗标现为 **97 个手写 `FLAG_*` 名字 + 1469 个名字的旗标层**（原作 `flags.h`
    就是 1469 个）；`set_block` **14 处**（原作 `setmetatile` 533 处，两个数字都
    随每轮生长）。
  - **无对象显隐系统 → ✅ 已补（M567）**：曾记"476 个对象（29%）无任何交互"。
    现在对象在场由它模板自带的 `flag` 决定（原作 `TrySpawnObjectEvents`，
    src/event_object_movement.c:1792-1813），`assets/flags.json` 带 1469 个名字
    与区间、TEMP 语义照 `ClearTempFieldEventData`（换图清零 → HM 障碍重新长出来）、
    南缘障碍特例照 `TemplateIsObstacleAndVisibleFromConnectingMap` + `SetHideObstacleFlag`
    （:1428-1471），脚本侧有 `addobject`（不看旗标放人）/`removeobject`（拿走 + 立
    旗标）。`spawn_npcs` 的手写在场特例 **21 → 6 条**（删 17、留 4、新增 2 条一般
    规则），细节与保留理由见 `docs/regression-m567/notes.md`。
    **M568 把它收尾**：新游戏的 **49 条 `FLAG_HIDE_*` 全开**（覆盖 76 个对象，揭示点
    实现 42 条，缺 5 条——Deoxys 与四本隐形书架杂志，见 `docs/regression-m568/notes.md`）、
    **190 个道具球**（174 个带旗标）改成"拾取 = 置该对象自己的旗标"（`Std_FindItem`），
    183 个隐藏道具一并进旗标层，`picked_items` 退役（只读、旧存档兼容）；**打过的训练家
    留在场上**（删 `defeated.contains(tid) → continue`，450 个训练家对象照旗标规则）。
    剩下的缺口：`FLAG_DEFEATED_*`（trainer 段）没接进数值层（端口另有一份
    `defeated_trainers`）、Cinnabar/双岛那 8 条揭示了是"进图即揭"的近似、`addobject`
    只放人不新建对象。

### 3.6 其它可玩性断路（已逐个确认）

| 项 | 状态 | 证据 |
|---|---|---|
| HM04 怪力 | ✅ **已接通（M373）** | 园长对话按其脚本复刻：金牙（Safari Zone West 道具球，资产里已有）交还 → HM04 入包 + `got_hm04`；包内教会 STRENGTH 后推石可用——用例一路验到"推走园长家挡门岩石、取到 Rare Candy" |
| 船票 SS_TICKET | ✅ **已接通（M373）** | 海边小屋 BILL 场景复刻（求援 YES/NO → 进传送机 → PC 跑 Cell Separation System → 船票入包 + `FLAG_HIDE_NUGGET_BRIDGE_ROCKET` → 人形 BILL 替换宝可梦形态）；`SS_TICKET` 闸口不再是死代码 |
| 两只卡比兽 | ✅ **已接通（M375）** | 笛子唤醒 → Lv30 野生战 → `FLAG_HIDE_ROUTE_12/16_SNORLAX` 离场 + 战后「回到山里」文本；Fuji 赠笛对白补全（对象显隐规则同时通用化） |
| 游戏中心老虎机 | ✅ **已接通（M525）** | 规则照 `src/slot_machine.c` 全抄：转盘表（`:318-386`）、赔付表（`:388-396`，0/2/6/8/15/100/300）、五条线与最小赌注（`:253-259`）、中奖判定（`:1748-1757`）、带偏停盘 `StopReel1/2/3`（`:1345-1493`）、偏置与冷却（`:1680-1705`）；流程照 `MainTask_*` 六相位（3 帧一格 / 输 60 帧 / 赢 113 帧跳舞 + 每 8 帧滴一枚 / 按住 A 变 2 帧 / START 一次取完 / 退出退还赌注），代币走既有 `game.coins`；入场照 sign 脚本 `…_EventScript_SlotMachineN`（查 COIN CASE → YES/NO → `GetRandomSlotMachineId` → `playslotmachine`）。31 条测试 + 4 张截图，逐条行号见 `docs/regression-m525/notes.md`。缺：原作美术（用字体+色块近似）、`FLDEFF_SMILEY_FACE_ICON` 与 16 帧淡入淡出、`R_BUTTON`（端口用 SELECT 代）、`GAME_STAT_SLOT_JACKPOTS` 不入档 |
| 剩余断路 | — | 训练家粉丝俱乐部 / 百货楼顶自动售货机链等：地图可达、无内容 |

---

## 4. 表现层

### 4.1 图形资产

真资产（从 ROM/decomp 抽取）：425 图的图块+metatile+调色板、386 正面图 / 384 背面图 / 387 图标（+Unown 28 形态各一套）、117 张 NPC 图、178 个招式动画 tag（312/321 模板）、门动画 32 套、墙壁纸 16 张、图鉴脚印、标题板、通关滚屏素材、字体 `latin_normal`（真原作字体 + 宽度表）、**20 张战斗背景 + 148 张训练家立绘（M379）**。

缺失：

| 类 | 原作 | 本仓库 |
|---|---|---|
| 闪光调色板 | 391 | **0**（战斗里用金色 "S" 文字标记，`battle.rs:6426`） |
| 训练家立绘 | 148（`gTrainerFrontPicTable` 全表，146 个源文件） | **148（M379）**（训练家战 Intro 画在敌方位） |
| 道具图标 | 215 | **215**：`assets/item_icons.bin`（215 个 24×24 图标 + 调色板，`scripts/gen_item_icons.py` 从 ROM 抽取，`item_icons.json` 把 376 个道具名映射到图标）——野外背包页自 M396–M399 起就按 `CreateItemMenuIcon` 的 (8,124) 画光标项、CANCEL 行用返回箭头；**战斗背包自 M546 起是同一张页**（共用 `battle.rs:draw_bag_page`），所以战斗里也画图标。商店/PC 箱仍是文字列表 |
| 战斗背景 | 20 张屏幕（11 套图 + 12 种调色板） | **20（M379）**（`BattleSetup_GetTerrainId` 全规则） |
| 战斗界面 | 45 | **2 张 HP 框美术 + 15 条元素 + 队伍球条托盘 + 文本框框体 + 阴影（M380/M381/M407）**（真 HP 框按原作 128 宽布局与文本槽位、HP 条三色九档、五种状态徽章、BG0 框体、脚下阴影、开局双方队伍球条；safari 血条框未接） |
| UI 框体 | 60+ | **0**（文本框/菜单/名牌/训练家卡/区域图全程序化） |
| 天气 | 9 | **0** |
| 开场/大木演讲 | 33 | **0**（纯色舞台） |
| 字体 | 15 | 1 |
| NPC 图 | 157 | 117（缺玩家骑车/冲浪/钓鱼 16 张等） |

量化：战斗画面打开菜单时背景已是真图，但 HP 框/菜单/文本框仍是**程序化面板**（约 40% 像素）；双打（M428/M429 场地 + M535 四框与球条）与单打同一套资产，M536 起有了 ROM 帧可对照（oracle 第 19 个场景 `double_battle`：M536 3179px = 8.28% → M537 343px → M538 253px → M540 **0px**）；开场的操作说明/皮卡丘/命名界面都在纯色底上画。

M379/M380 之后战斗视觉的已知缺口：

1. 开战前的**入场动画**（BG1 的 terrain anim 层 + 背景滑入，`DrawBattleEntryBackground`/`HandleIntroSlide`）未做，背景是静态的；
2. ✅ **HP 框美术已接（M381）**：`healthbox_singles_{opponent,player}.png` 按原作位置贴（敌 (12,14) / 我 (126,72)，两个 OAM 精灵中心 (44,30)/(158,88) 减矢量 (-32,-16)），昵称/等级/HP 数字/状态徽章/血条全部按 `battle_interface.c` 的窗口槽位摆放。✅ EXP 条也已接（M381 附录：8 格元素条，按 `exp − expForLevel(level)` 比例填充）。✅ **字段机制已按原作重做（M388）**：等级 = 小字体合体字形 `{LV_2}`（0x105）+ `5*(3-位数)` 右对齐；性别 = 昵称 run 尾部的小字体 0xB5/0xB6（非 FONT_MALE/FEMALE）；HP 数字 = **两个独立的三位右对齐字段**（当前 HP 窗口 x=4 带 `/`，最大 HP x=0）。✅ **美术草稿格已按 `TextIntoHealthboxObject` 抹平**：原作运行时把渲染文字贴进 OAM VRAM 的固定 tile（昵称/HP/等级各一处），表里那些格子永远不可见，我们的合成器此前把它们当美术画了出来（屏上假 "Lv" 27px）。✅ **开局队伍球条已接（M407）**：`B_INTERFACE_GFX_BALL_PARTY_SUMMARY`（tile 66..69：普通/空位/异常/濒死）+ `party_summary_bar.png` 提取进 assets，训练家战斗开场双方各 6 颗球按 `CreatePartyStatusSummarySprites` 的 5px/帧托盘 + `10+7i` 帧延迟的加速滑入，开场消息结束按 `Task_HidePartyStatusSummary` 的 32 帧混合淡出（几何/时序从 mGBA 逐帧反解，docs/regression-m407/）。✅ **safari 专用血条框已接（M411）**：`healthbox_safari.png` 按 `CreateSafariPlayerHealthboxSprites` 的两张 64x64 精灵合成为 128x64、贴在玩家单打中心 (158,88) ⇒ 美术左上 (126,56)，两条运行时文字（`UpdateSafariBallsTextOnHealthbox` 的 "SAFARI BALLS"、`UpdateLeftNoOfBallsTextOnHealthbox` 的 "Left: N"）按贴块 tile 位置自己绘；verify 脚本 0 diffs。⏳ 剩余：`TryAddPokeballIconToHealthbox` 的"已捕获球"角标（美术已提取成 `ball_caught`，位置未知）、HP 数字的加粗字体（`gInterfaceGfx_HPNumbers`）。✅ **双打的四条球条记法（M535）**：同一套球/托盘美术在双打里就是两侧各一条（六颗），不在战的那两只也照 `CreatePartyStatusSummarySprites` 排在同一行（见 `regression-m535/notes.md`）。

**战斗文本字体缺口（下一刀，已做完侦察）**：真机战斗文本用 **FONT_SMALL**
（`graphics/fonts/latin_small.png`，`maxLetterWidth 8 / maxLetterHeight 13`），
本项目所有文本都用拉丁正体（`latin_normal`）——视觉 oracle 战斗帧 13.55% 的差额
主要来自它（菜单 38.7% / 我框 32.6% / 消息框 17.3% 三块文字区）。侦察结论：
- `.latfont` 容器同形（16 宽 × 16 高 cell，4 个 8×8 2bpp 子块按 TL,TR,BL,BR
  写入，每行两字节互换），但**小字体的每码字节数与游戏读取步长一致为 32 B**
  （`text.c:1380` `sFontSmallLatinGlyphs + 0x10 * glyphId`，512 码 × 32 B = 16384 B），
  而正体是 64 B/码（4 子块）。即小字体的一"码"= 2 个连续 8×8 2bpp 子块，
  由 `DecompressGlyph_Small`（`text.c:1367`）竖排拼成 8×16（墨迹 13 行）。
- 解码时**子块顺序/字节序仍需一次对照实验**（本项目 latin_normal 的字节序与
  gbagfx 输出互为字节对调，渲染端约定一致即可）。
- 现成参照物：decomp 仓库自带 `tools/gbagfx/gbagfx`（Mach-O 可直接跑），
  `./tools/gbagfx/gbagfx graphics/fonts/latin_small.png /tmp/x.latfont` 可产出
  ROM 构建用的字节流，作为提取器的黄金参照。
- ✅ **性别符号不是 FONT_MALE/FONT_FEMALE**（M388 修正）：血条框的 ♂/♀ 是
  **小字体自己的字形码 0xB5/0xB6**（`UpdateNickInHealthbox` 把 `CHAR_MALE`/
  `CHAR_FEMALE` 直接接在昵称之后，同一条 run：`{DYNAMIC 0x00}昵称` +
  `TEXT_DYNAMIC_COLOR_{2,1}` + 符号）。`FONT_MALE/FONT_FEMALE`（`FC 06 04/05`
  切 `graphics/fonts/latin_{male,female}.png`，各 226 个非空格）是**另一套机制**，
  用于 Oak 开场台词 / 商店等整段文本（`oak_speech.c`、`shop.c`），尚未实现。

- ✅ **缺标点字形的老问题已修（M549）**：撇号 `'` 在屏上是空白格，几个里程碑的
  notes 都记过它。根因**不在字形、也不在宽度表**，而在抽取器的 charmap 解析：
  `charmap.txt` 把 ASCII 撇号写成转义形式 `'\'' = B4`（同一个码就是弯引号 `’`），
  `convert.py` 剥完引号后键长 2，被"单字符键"判定丢掉；同一段代码里的
  `'=' = 35` 因为键本身就是分隔符（`split("=", 1)` 在引号内部切开）一起丢掉。
  读取器改成"先把引号键整个取下（含转义）再读码"后，`charmap.json` /
  `font_gen.rs` 多出 `'`→**0xB4**、`=`→**0x35**：字形一直在原位等着，0xB4 在
  `latin_normal` 宽 3、`latin_small` 宽 5，两套字模都有真笔画（宽度取自原作
  `sFontNormalLatinGlyphWidths` / `sFontSmallLatinGlyphWidths`）。**顺带修掉
  对话盒把 `char` 截成 `u8` 的四处字形查找**（`clip_to_window_line` / `line_px` /
  `draw_dialogue` / `draw_latin_text`）：非 ASCII 字形全被切坏——`é`（U+00E9 →
  0xE9）空白 517 处（`POKéMON` 显示成 `POK MON`，360 个文本受影响）、`…`
  （U+2026 → 0x26 = `&`）**画成和号** 335 处、`“”` 空白 18 处；四处都改回
  `code_char`（其余所有路径本来就用它）。ASCII 里真正无字形的只剩原作 charmap
  本来就没有的 14 个（`" # * @ [ \ ] ^ _ \` { | } ~`——原作双引号写弯引号 `“”`，
  下划线/花括号只出现在 `{STR_VAR_1}` 这类占位符里），已钉成集合不让它们悄悄
  回归。证据帧与 790 处撇号的对话语料网见 `regression-m549/notes.md`。

- ✅ **`\l` 的窗口上滚 + 命名键盘的符号页（M550）**：`\l` 是 `CHAR_PROMPT_SCROLL`
  （`0xFA`，`include/characters.h:177` 的原注释 "waits for button press and
  scrolls dialog"），此前被当字面量打印（`\` 无字形画 8px 空档 + 一个 `l`）。
  现在照 `src/text.c` 的状态机接上：停靠 ↓ 等 A/B 的**新按下**（`RENDER_STATE_
  SCROLL_START`:872-880，`scrollDistance = maxLetterHeight + lineSpacing`、
  `currentX` 回左边、`currentY` 不动）→ 每帧 `ScrollWindow` 上移
  `sWindowVerticalScrollSpeeds[textSpeed]` = 1/2/4 px（:36-40）直到走满一行。
  被顶出窗口的那行是**裁剪**而不是画到框外（`window.c:400-430` 只搬窗口自己的
  像素，框线不在窗口里）。数据层 `GameText::pages()` 改返回 `Vec<Page>`
  （`lines` + `scrolls`，字符计数），UI 层 `Dialogue` 加
  `scrolls_done`/`scroll_px`/`scroll_running` 与 `tick_scroll`（每帧跑、不看
  输入，原作这一状态不读手柄）；语料只有两种形状（74 页一个 `\l` 落第 1 行后、
  2 页两个），都被通用式覆盖。同轮把命名键盘的 SYMBOLS 页按 `sKeyboardChars`
  补齐成原作那 24 个键（`!?♂♀/-` 与 `…“”‘'`，列数按 `sPageColumnCounts`
  6 列），取键从字节索引改成字符索引。见 `regression-m550/notes.md`。

- ✅ **控制码全表 + 发言者颜色 + 键盘键位（M551）**：`EXT_CTRL_CODE_*`
  （`include/characters.h:225-250`）24 个全部按 `src/text.c:638-800` 的字节流
  解出来并存进 `text_codes::CODE_TABLE`（参数、ROM 行号、端口状态三档：
  端到端生效 7 / 解析携带 15 / 端口无意义 2，notes 里有全表）。端到端的是
  颜色一族（`COLOR`/`SHADOW`/`COLOR_HIGHLIGHT_SHADOW`，**逐字**换色，取自对话
  窗自己的调色板 `graphics/text_window/stdpal_0.pal`）、`PAUSE`（卡帧）、
  `FILL_WINDOW`（抹窗）、`PLAY_BGM`/`PLAY_SE`（同一帧进声音总线，徽章台词
  `{PLAY_BGM}{MUS_OBTAIN_BADGE}` 已端到端验证）。**`FONT_MALE`/`FONT_FEMALE`
  的真身是颜色**：三张字模 PNG 逐字节同 SHA、宽度表全等、fg/bg/shadow 都是
  2/1/3，英文版靠 `AddTextPrinterDiffStyle`（`new_menu_helpers.c:422-437`）
  按发言者精灵给色——男 NPC 蓝、女 NPC 红、宝可梦/中性深灰（`sTextColorTable`
  已抽成 `assets/npc_text_colors.json`，152 条）。命名键盘的键位接上
  `sPageColumnXPos`（字母页三三 + 五、符号页六键 22px）。见
  `regression-m551/notes.md`。

- ✅ **窗口像素缓冲（M552）**：原作打印机画的是**窗口自己的像素缓冲**再拷 VRAM
  （`CopyGlyphToWindow`，src/text_printer.c:186-200；`FillWindowPixelRect`,
  window.c:349-367；`CopyWindowToVram`），端口此前直接往帧缓冲画。现在
  `TextWindow`（调色板索引缓冲）承接整页打印，再按对话窗调色板
  （`graphics/text_window/stdpal_0.pal`）blit——于是 `HIGHLIGHT`（字形格 0/3
  shade 就是背景色，`sFontHalfRowLookupTable` :156-173）、`CLEAR`/`CLEAR_TO`/
  `SHIFT_RIGHT`/`SHIFT_DOWN`/`SKIP`/`MIN_LETTER_SPACING` 全部真生效，
  顺手接 `PAUSE_UNTIL_PRESS`/`ESCAPE`/`WAIT_SE`：控制码**端到端生效 7 → 17 条**
  （三档 17/5/2 由单测钉死，剩余 5 条各缺什么写在 `regression-m552/notes.md`）。
  副产品：对话盒内部颜色改成窗口调色板的 `TEXT_COLOR_WHITE`/`DARK_GRAY`，
  与真机同源。

- ✅ **控制码清零（M553）**：M552 表里剩下的 5 条 Partial 全部清掉——
  `{FONT id}`/`{RESET_FONT}` 让对话盒真能切到 `SmallFont`（8×16 格、宽度表、
  letterSpacing 0，src/text.c:702-707 + `gFonts[FONT_SMALL]`）、
  `{PAUSE_MUSIC}`/`{RESUME_MUSIC}` 在声音总线上补 `m4aMPlayStop`/
  `m4aMPlayContinue`（:751-756，`SfxBus::pause_bgm`/`resume_bgm`）、
  `{PALETTE}` 归位为"原作自己丢参数"（:699-701）。四档计数
  **Done 21 / Partial 0 / Noop 1 / Na 2**（JPN/ENG 无意义），由单测钉死。

3. ✅ **战斗精灵锚点已按原作修（M381 24dc7cf）**：原作按精灵中心定位（单打敌左 `(176,40)`、我左 `(72,80)`，`battle_anim_mons.c sBattlerCoords`）并按物种 `MonCoords.y_offset` 微调；M381 visual oracle 实测本场景**敌正面图与我方背面图均 0 diffs**（§4.4），即锚点已无像素级偏差。✅ **战斗场景整帧收敛（M392）**：`battle_oaks_lab_rival` **0.0%（0px）**——240×160 与 ROM 逐像素相同（背景 / 双方精灵 / 血条框全部字段 / 消息框 / 行动菜单窗框与光标）。⏳ 训练家立绘的入场定格仍与真机差 31.2%（`docs/regression-m381/visual_oracle/intro_frame/`：入场动画时间线未做 + 本项目 intro 相位已提前画出精灵/HP 框）；
4. `gym` 与 `leader` 两张背景的**可见屏幕完全相同**——它们的调色板差异只落在入场动画用的 bank 上（`verify_battle_art` 与 `battle_bg::tests` 都按此断言）；
5. ✅ **双打战斗界面已接（M428/M429 场地与框美术 + M535 布局与球条）**：四个 battler 的坐标取 `battle_anim_mons.c sBattlerCoords[IS_DOUBLE_BATTLE]`（玩家左 (32,80)、对手左 (200,40)、玩家右 (90,88)、对手右 (152,32)）；血条框用 doubles 专用美术（`healthbox_doubles_{player,opponent}.png`，各 128×32 = 原作的
   两个 64×32 精灵）与 `InitBattlerHealthboxCoords` 的四槽位中心
   (159,75)/(44,19)/(171,100)/(32,44)；框内六个字段的槽位（玩家侧比对手侧内缩 8px）、
   两侧六颗球的队伍球条、四个立绘锚点与逐条 decomp 行号见
   `docs/regression-m535/notes.md`。✅ **已进 oracle（M536–M540）**：第 19 个场景
   `double_battle` 把 Route 12 的 Young Couple 双打钉到 **0px**。✅ 之后逐块补齐：
   换人时的球条（M543，对手托盘 y=16，`battle_interface.c:1103-1113`）、目标选择的
   四格循环与血条框摆动（M544，`sTargetIdentities` + `DoBounceEffect(…, 15, 1)`）、
   行动菜单 BAG 的道具相位/目标规则/回合归属（M545，§3.2 末条）。
   ⏳ 剩余：`hpNumbersNoBars` 的 START 切换、双击 HP 的粗体数字字体
   （`gInterfaceGfx_HPNumbers`）、PP 类道具的选招式菜单。

### 4.2 招式动画

- ✅ **`fx_log` 已接线（M424–M426）**：`setalpha`（44% 招式）按 BLDALPHA 做整层混合、
  `invisible`/`visible` 隐藏/恢复 battler 精灵、`fadetobg`/`changebg`/`restorebg` 换
  `gBattleAnimBackgroundTable` 的 27 张特效背景（含 `Task_FadeToBg` 的 16 级暗度），
  `fadetobgfromset` 按目标方取 bg2/bg1。9 个"没有自己图形"的工具模板（调色板混合与
  宝可梦位移）不再画回退色点——审计记的 77 招 5px 杂点消失。
- `monbg`/`clearmonbg` 的图层语义未做：本端口的绘制顺序（背景 → 宝可梦 → 特效精灵）
  与"monbg 把 battler 放到 BG 层、特效 OBJ 在其上"一致，剩余的差别只在
  battler 与 BG 层的滚动耦合（跟背景一起晃的招式）。
- 时长（**M582 重述**）：**17/356 招（4.8%）的动画时长 >50% 由兜底的默认生命期决定**。
  口径 = `firered-app --move-anim-lifetime-audit`（M571 新增）：`model_share =
  (frames − 把全部兜底生命期置 0 后的帧数) / frames`；仍走兜底路径的名字 **380 个**
  （其中**真的占帧数**的 **152 个**）、合计覆盖 **2652 帧**，全体招式的默认帧占比 **7.40%**，
  198/356 招已完全由确定模型决定。
  三轮的收口：M571 按"覆盖帧数"排序移植头部 22 个模板（4930 → 3645、`model_share
  > 0.5` 34 → 20、走兜底路径 442 → 404）；**M572 补上三个框架级缺口**——锚点坐标模型
  （`sBattlerCoords` + 回调上下文）、squash 挤压框架、任务中途创建精灵的子弹通道
  （含存活计数）——收掉 11 个头部名字（3645 → 3088、20 → 19、真占帧数 175 → 164）；
  **M582 补最后两块硬骨头**——硬件淡变单例（`BeginHardwarePaletteFade` 一族）与
  `gFlyingSandCrescent` 的斜飞沙带——再批量啃掉 6 个精灵模板 + 5 个视觉任务
  （3088 → 2652、19 → 17、真占帧数 164 → 152）。
  动画时长本身也吃到了：**GRASS_WHISTLE 从计划 114 修到 163（ROM 220，delta
  +106 → +57）**、SING 99 → 148、ROAR 113 → 137、HARDEN delta +70 → +3、
  ENCORE +34 / FLATTER +34（硬件淡变）、SANDSTORM/HEAT_WAVE +9（沙带）；
  14 招精测三轮都零退步、top50 中位差 +16 → +13 → +13 → +13
  （M582 有一处如实变差：TICKLE 的 delta +53 → +57，因为水泡的真实寿命 21 帧
  比 25 帧兜底短，见 `regression-m582/notes.md` §5）。
  排序方法、覆盖曲线、移植清单与残留清单见 `docs/regression-m571/notes.md`、
  `docs/regression-m572/notes.md`、`docs/regression-m582/notes.md` 与各自的
  `template_ranking.txt`、`lifetime_audit.json`、`model_sensitivity.json`。
  ⚠️ 旧记的 **227/356（64%）** 出自 `docs/audits/2026-09-12/.../model_sensitivity.json`
  的 M366 前旧口径（生成脚本已不在仓库、该文件自身行数与 meta 也不自洽），
  **与现在的数字不可直接比较**。

### 4.3 音频：数据齐了（M510–M512 音效 + M528 BGM + M529 叫声 + M554–M556/M573 收口）——**默认构建仍然不发声**

- **数据**：`include/constants/songs.h` 的 347 个 id（256 SE + 91 音乐）已抽成
  `assets/sfx/songs.json`（含常量名、`gSongTable` 标签、RS 期旧名、player 槽、
  `midi.cfg` 的 `-P/-V/-R/-G`、每首序列长度、`gMPlayTable` 与 `sFanfares`），
  由 `firered_data::sfx` 暴露。
- **事件总线**：`firered-app/src/sfx.rs` 的 `SfxBus` 记下每一处 `PlaySE`/`PlayBGM`/
  `PlayFanfare` 请求（`SfxEvent{frame,id,name,pan,volume,source,started}`，进
  `debug_server_state()` 的 `sfx`），并建模 `MPlayStart` 的优先级门/忙窗口/
  `MUS_NONE`/`gDisableMusic`。
- **渲染**：`tools/firered-asset-converter/convert.py` 的 `extract_sfx_wavs` /
  `extract_bgm_wavs` 从 decomp 自己的 MIDI + voicegroup + 采样离线渲出
  **255 个音效**（`assets/sfx/`，16-bit 单声道 13379 Hz，4.23 MB）与 **91 首 BGM 循环**
  （`assets/bgm/`，立体声；全部 multi-track + CC7/CC10 + keysplit +
  programmable wave + 噪声鼓组 + `[`/`]` 循环点，尾巴回绕成无缝循环）。
  BGM 按玩家实际遇到的顺序选曲，每首渲染的是**前奏 + 一个循环**（M1071；文件从
  序列的 tick 0 起，`loop_start_frame` 指向 `[` 在文件内的位置，混音器在那里回绕）：
  先用 `midi_parse` 算长度，再**先要带宽、后要深度**（M1056）：BFP 阶梯
  （13379→4000 Hz，1.625 B/帧）优先，它的顶档正是 ROM 自己的混音率 13379 Hz、
  而且比 8 kHz/16-bit 还小（21.7 KB/s 对 32.0 KB/s），16-bit 阶梯
  （8000→2000 Hz，4 B/帧）只作兜底——91 首都落在 **13379 Hz / 6-bit BFP**，
  整集 **65.9 MB**（62.8 MiB，占 64 MB 闸门 98.2%；91 首共用 88 个文件，
  逐字节相同的 3 对只存一份），单曲默认上限 3 MB，结局曲仍用 M573 给的 8 MB
  （249 s 全曲 5.2 MB，比它 8 kHz/16-bit 的 7.6 MiB 还小 2.4 MB）。
  56 首的前奏（282 s）在文件里，账见 `docs/regression-m1071/notes.md`；
  循环-only 时代的体积账见 `docs/regression-m1056/notes.md` §3。逐首的
  rate/深度/字节/循环点/前奏见 `assets/bgm/index.json`（每行带 `file`，
  label → 文件的映射），整集自检是 `scripts/bgm_audit.py`；
  阶梯的历代取舍见 `docs/regression-m554/notes.md`、`m747/notes.md`、
  `m797/notes.md`、`m947/notes.md`。
  SE 的集合是三条并集：app 的每个 `SE_*` 调用点、ROM 的 C 代码 `PlaySE` 到的
  每个 id、ROM 的脚本 `playse` 到的每个 id（另加招式脚本的全部 70 个音）；
  索引在 `assets/sfx/index.json`、表由 `write_sfx_gen` 生成。唯一会循环的
  `se_low_health` 会把 WAV 补零到它自己的循环长度（0.6 s）。
- **出声**：`audio` feature（**默认关**）用 cpal 打开默认输出设备，把 SE/循环
  混音播出（音量/声像/循环/淡出）。默认构建的依赖树里**没有**音频 crate
  （`Cargo.lock` 只在开 feature 时用到 cpal），回归脚本与截图路径也从不打开设备。
- **覆盖**：SE **255/255**（整库渲满：端口自己点名的 43 条 + 招式脚本 70 个音 +
  ROM 代码/脚本会播的 + 原作自己也不播的 21 个死条目）、**BGM 91/91**（整个表，
  含结局曲；七座城、1/3 号道路系、森林、
  月见山、道馆、馆主战、训练家战、四天王/冠军、Game Corner、宝可梦中心、
  进化/升级/回复、标题/开场、各城与道路、五个 encounter、名人堂、老虎机、
  七岛六首、连线房间、教学电视、训练家塔、**结局曲**等）、**叫声 388/388**（整张
  `gCryTable`，`cry_id` 是它的下标，Hoenn 段走 `sHoennSpeciesIdToCryId`；
  8-bit 10512 Hz 原样拷贝 +
  `PlayCryInternal` 的 13 种模式参数在播放时施加，见
  `docs/regression-m529/notes.md`、`regression-m554/notes.md` §2、
  `regression-m556/notes.md` 与 `regression-m573/notes.md`）；余下两个
  "叫声"是 `gCryTable` 第 265/268 项 `Cry_Unused265/268`，没有物种够得到
  （OLD_UNOWN 段整段指向未知图腾的 200 号），已渲并标 `unreachable`。
- **调用点（M554–M556 补的七处）**：PC 终端开机的 `SE_PC_ON`
  （`EventScript_PC`，data/scripts/pc.inc:7-9）、蛋孵化敲壳的 `SE_EGG_HATCH`
  （`SpriteCB_Egg_4`，src/daycare.c:2088-2091）、对战开场球条的
  `SE_BALL_TRAY_ENTER`/`EXIT`（src/battle_interface.c:1247/:1428-1432，EXIT 是
  "每侧一次"的近似）、**残血提示 `SE_LOW_HEALTH`**（唯一会循环的 SE，
  `HandleLowHpMusicChange`，src/battle_gfx_sfx_util.c:811-832，进出红带起停）、
  野外中毒的 `SE_FIELD_POISON`（`FldEffPoison_Start`，src/fldeff_poison.c:33-37
  → `game.rs` 的每步中毒循环）、**结局曲**（`IndigoPlateau_Exterior` 的
  ON_TRANSITION → `enter_map` 的音乐段）、招式动画自己的叫声（`SoundTask_PlayCryHighPitch` /
  `PlayDoubleCry` / `PlayCryWithEcho` / `WaitForCry` 四个任务 → `move_anim.rs` 的
  `cry_log` → `battle.rs` 解析成物种与 ±64/63 声像）、双打放出时的
  `PlayCry_ReleaseDouble`（`double_battle.rs`：`doubles`/`weak-doubles` 两声、
  等第一声完了再来一声 `normal`/`weak`）、叫声期间压低 BGM
  （`audio.rs`：85/256，`Task_DuckBGMForPokemonCry` 在叫声结束后恢复）。
- **听感未验证**：设备能开、流能起（本机实测 `cpal default device @ 48000 Hz`），
  但没有耳朵验收——降采样后的森林曲、叫声的第二声间隔都是估值；
  渲染器对 m4a 的逐通道混音/8 位输出级/混响/调制轮也是近似
  （详见 `docs/regression-m512/notes.md`、`docs/regression-m528/notes.md` 与
  `docs/regression-m554/notes.md` §7）。

### 4.4 视觉 oracle 的真实覆盖

- 工具是真的：`scripts/visual_oracle.py` + `tools/mgba/headless.c` + `visual.lua`，用 libmgba 无头跑**真 ROM** 取帧，5bit 量化精确比对 + ±8px 平移搜索，零内存读取，含自校准（ROM 自比 0 / Rust 自比 0 / 注入 8×8 精确检出 64px）。
- **记账口径（M585 起，响应审阅）**：① 新增 `--strict`——**任一场景 verdict 不是 `pass` 就非零退出**（默认只查校准，所以 `needs_review` 也会退 0，这一点曾被审阅者点出）；② 每条比较同时记 **原始差异**（`diff_pixels_no_exclude`）、**去带后的门禁值**（`diff_pixels`）、**被排除带挡掉的量**（`excluded_diff_pixels`）与**相位帧**（`phase_frame`），谁也盖不住谁。全量严格跑一次：19 场景 pass、`battle_move_anim` 223px 与 `battle_move_anim_growl` 371px `needs_review`（两者都没有排除带，223/223 与 371/371 都是原始值）。
- 成绩是真的：`docs/regression-m358/report.json` —— bedroom **0.00%（0px）**、house_1f **0.00%（0px）**，偏移 [0,0]；标题静态带 0px（`docs/regression-m359/title-report.json`）。**`summary_flip` 的原始最差帧（2026-09-16 实测）是 frame 9 的 26px**、排除带当前一个像素都没挡（另有 f10/f11 各 1px、f29-f31 2/16/16px）——M541 时代记的 380px 已被后续修复消掉。
- **M377 扩展**：新增 **`pallet_outdoor`（室外场景）**——对照过程中修掉两个真 bug（Oak 在镇上的显隐、地图横幅相位）；覆盖现为 **2 室内 + 1 室外 + 1 标题帧**。
- **M378**：**图块动画（tileset anims）按 `src/tileset_anims.c` 复刻**（general 三组 + 其余 5 个 tileset 全量入库；字段/周期/相位/帧数逐项对表），oracle 增加**相位对齐**机制（Rust 侧连拍一个动画周期，比对挑相位）——`pallet_outdoor` 由"排除花坛带"变为 **门禁 0px（含花坛，选定相位 8）**，即花坛动画与真机逐帧一致。
- **M381 战斗屏（P2#13「1 场战斗」）**：新增场景 **`battle_oaks_lab_rival`**（大木研究所对手战，双方同停在行动菜单）——**31.888%（12245px）**，偏移 [0,0]，bbox [8,14,240,160]，ROM 同 state 复拍稳定 0。同一帧里**背景（室内战斗背景含脚下平台）与两只战斗精灵 0 diffs**（敌正面图 (144,20)-(208,60)、我背面图 (36,52)-(100,108) 逐像素一致），差额 100% 落在 UI chrome：行动菜单框 98%、我方 HP 框 69%、敌方 HP 框 42%、消息框 19%。证据 `docs/regression-m381/visual_oracle/`。
- **M583 招式动画帧**：新增第 **20** 个场景 **`battle_move_anim`** —— 真机与端口停在
  **同一招式动画的同一帧**上比像素（SCRATCH，动画第 12 帧）。ROM 侧的动画起点是
  dev 期用 `gAnimScriptActive` 量出来的（按下后 115 帧起、29 帧长），端口侧按
  脚本自己的帧号（battle 调试状态新增 `battle.anim = {label, frame}`）落帧。
  **首测 654px（1.70%）→ M583 收工 263px（0.68%）**，没加任何排除带。查因修了四类：
  ① 伤害落点（端口把回合伤害提前写进状态，血条一开演就是回合末值 —— 改成打击记
  下打击前数值、动画结束才归位并滚动血条）；② 命中反馈的节拍（受害者血条抖动与
  属性色偏同样等动画结束）；③ 抖动的归属（`ShakeMon`/Lunge 只动 battler 精灵，
  血条不跟着走）；④ 动画精灵的锚点（原先写死成取景工具的合成锚点，改用锚点模型
  的 `BATTLER_COORD_X_2`/`Y_PIC_OFFSET`）、`AnimSpriteOnMonPos` 的 args[2] 选边、
  以及 M572 记下的**图片偏移物种分量**（`GetBattlerYDelta`）。
  残余 263px 主要是**斩击精灵自己的帧/朝向**（同一条 32×32 美术取了另一帧）与
  消息框收尾箭头的相位，都记在 `docs/regression-m583/notes.md` §4，
  **没有**用排除带掩盖。
- **M584 第二招帧 + 263 → 223px**：新增第 **21** 个场景 **`battle_move_anim_growl`**
  （GROWL —— 状态招：无伤害，走叫声 + `RoarEffect` + `ShakeMon`，与 SCRATCH 的
  "斩击 + 伤害"是两条机制；真机动画起点用同一个
  dev 探针量出"按下后 107 帧"，两端都停在第 20 帧）。`battle_move_anim` 的
  263px 按 bbox 分块定位后收掉消息框那块：真机的 `X used MOVE!` 在动画期间
  **不显示等待光标**（与 M420 记的送球帧同一条规则），端口 `message_waits_for_a()`
  补上 `move_anim` 一条 → **223px（0.5807%）**，残余全部落进斩击精灵的
  32×32 矩形 `(161,39)-(191,64)` 内（分块表：敌方精灵区 223 / 消息框 0 /
  血条 0）。**单帧已无法再收**：同一帧上美术、调色板、BLDALPHA 混合逐像素核对
  一致，端口画第 2 帧（探针 `age=8` @ 锚点帧 12）而更差/更好都只在 ±1 帧之间，
  真机画的是哪一帧要把 sprite 表的 `animCmdIndex`/`animFrameCounter` 也 dev 期
  读出来才能定死。`battle_move_anim_growl` **371px（0.9661%）**，bbox 落在玩家
  精灵列：根因是端口把 `SoundTask_PlayDoubleCry` 按 45 帧的 CRY_HOLD 建模
  （端口 95 帧 vs 真机 64 帧），同一动画帧上脚本跑在前面 —— 叫声时长模型问题，
  不是渲染。证据 `docs/regression-m584/notes.md`。
- **边界**：**菜单、过场、场景切换仍未与真机比过像素**（战斗现在对照了"行动菜单
  定格 / 招式表 / 送球 / 招式动画中段"四类帧，招式动画覆盖了 SCRATCH 与
  GROWL **两招**且各有残差，**伤害结算后的帧**与招式动画的其余帧未对照）；
  水面/瀑布等其余动画已按同一套表实现但**尚未逐帧对照**（室外场景只覆盖了花坛）。
- `scripts/move_animation_differential.py` 是 Rust↔Python **自洽**验证（项目 M365 已诚实标注"自洽≠保真"）；`assets/reference/` 是**死数据**（无任何代码/脚本引用）。

---

## 5. 分域剧本覆盖（抽样核实）

| 区域 | 状态 | 说明（M578 逐行复核，证据列见括号） |
|---|---|---|
| 真新镇：开场→命名→大木拦截→选御三家→对手战→妈妈治疗→包裹→图鉴 | ✅ | 通关基线 m01–m05 实测通过（`playthrough_frlg.py`） |
| 常磐 / 常磐森林 / 2 号路 / 尼比（Brock） | ✅ **（M588 连续跑通）** | TM39 已修（M519）；**常磐→2 号路→常磐森林→尼比→道馆打 Brock 拿灰色徽章**现在是 `playthrough_frlg.py` 的 **m06/m07**（自然流程、白屏重试内，含道馆向导带路与 `set_gym_trainers`）；另有回归场景 `pewter-nidoran-call` 与 `game::tests::a_won_trainer_battle_resumes_at_the_macros_event_script` |
| 华蓝（Misty / 对手伏击 / 被抢民宅→TM28 / 自行车店） | ✅ **（M592 连续跑通，第二枚徽章到手）** | 单元测试在（`cerulean_gym_misty_battle`、`cerulean_grunt_returns_tm28`、`bike-shop-flag-branch`）；**M592 把这条腿接成 playthrough 的 m11（(22..24,6) 的对手伏击）+ m10（道馆：Diana 的视线战 → Misty）**——Misty 的答案是 Route 24 的 ODDISH（ABSORB 到 L16），练级用 Route 4 西侧口袋草（**练级时别挂 REPEL**，M591 的"零遭遇"就是它）；M591 记的"路线被地图挡死"已推翻，实测记录见 `docs/regression-m592/notes.md` |
| 月见山 | ✅（整条腿，m09） | 化石二选一已修（M519）；（`content_regression` 的月见山化石路径 + `game.rs` 化石二选一测试）。M588 的 **m08** 走到月见山 1F；M590 把"进洞→化石→出洞→跳台→华蓝"接成 **m09** 并跑通（门表 `docs/regression-m589/notes.md` 第一节、本轮配方与四个引擎修订见 `docs/regression-m590/notes.md`）|
| 24-25 号路 / 金钩桥 | ✅ | （`game::tests::route24_25_chain` / `route24_rocket_nugget_and_flute`；**M592 起这条路的南半段进了连续基线**：m10 在 Route 24 的草里抓 ODDISH、练到 L16，并扫掉桥上拦住去路的训练家——NUGGET 入包、钱 ¥288 → ¥2,000；金钩桥以北与火箭队那一段仍不在 `playthrough_frlg.py` 里，M590 §五 记的近似照旧） |
| **海边小屋 Bill** | ✅ **（M578 复核改判）** | 空房间是 M373 之前的事：`game::tests::bill_hands_over_the_ss_ticket` 走完"宝可梦形态的 BILL → 同意 → 开细胞分离装置 → 人类 BILL 出现 → 拿到 S.S. TICKET"；`Route25_SeaCottage` 的 script 也在 runnable 集里 |
| S.S. Anne / CUT | ✅ **（M578 复核改判）** | "船票闸口是死代码"不成立：`game::tests::vermilion_ticket_check` 证明无票被挡+推回、有票放行；`game::tests::ssanne_captain_teaches_cut` 走完上船→走廊→对手→船长→HM01→学 CUT |
| **枯叶道馆** | ✅ **（M578 复核改判）** | M368 已修；回归场景 `vermilion-gym-trash-can-puzzle`（12 次真按键解开） |
| 岩山隧道（闪光） | ✅ | （HM05 发放点 + FLASH 字段效果测试） |
| 紫苑 / 宝可梦塔（笛子 / Marowak / 富士老人） | ✅ | （`game.rs` 的 Marowak 战 + `PokemonTower_7F_EventScript_MrFuji` 的 `warp` 测试：M578 起它由脚本自己驱动，见 `the_warp_command_moves_the_player_to_the_named_map`） |
| 玉虹（Erika / 火箭基地 / 海报开关 / 兑换所 / 老虎机） | ✅ | 老虎机 M525 接通；兑换所/代币台 M577/M578 补上代币箱命令（回归场景 `game-corner-prize-counters`、`game-corner-coin-counter`） |
| 浅红（Koga / Safari 600 步 / HM03） | ✅ | （回归场景 `warden-hm04-gold-teeth-chain` 顺带覆盖 safari 西侧） |
| **园长家 HM04** | ✅ **（M578 复核改判）** | 怪力不再断链：回归场景 `warden-hm04-gold-teeth-chain`（金牙 → HM04）+ `game::tests::additem_and_removeitem_move_the_bag_and_report` |
| 金黄（Silph 卡钥匙门/传送垫/拉普拉斯/社长/对手、道场、Sabrina） | ✅ | （M2xx 的 Silph 全套测试） |
| **12-15 号路** | ✅ **（M578 复核改判）** | 两只卡比兽不是死 NPC：`game::tests::snorlax_wakes_to_the_flute`（笛子→唤醒→Lv30 特殊野生战→赢或逃后"回山里"），M577 起 `Route12/16_EventScript_Snorlax` 两条脚本也进 runnable 集 |
| 双子岛（水流/推石/急冻鸟） | ✅ | （M5xx 的推石/水流测试） |
| 红莲（宅邸钥匙 / 化石复活） | ✅ | （secret key + 化石复活测试） |
| **红莲道馆** | ✅ **（M578 复核改判）** | M369 已修；回归场景 `cinnabar-gym-quiz-door`（答题门真按键打开） |
| **常磐道馆 + Giovanni** | ✅ **（M578 复核改判）** | 门禁不再是问题：回归场景 `league-endgame-ladder` 用真按键走"七枚徽章 → 常磐道馆门开 → GIOVANNI → 八枚" |
| **冠军之路 / 联盟 / 四天王 / 名人堂 / 滚屏** | ✅ **（M578 复核改判）** | 不可达的说法已被取代：`league-endgame-ladder`（冠军 → 名人堂）+ `credits-cutscene`（滚字幕 → `skip_credits` 回地面）都是回归场景 |
| 七之岛 1-5（Celio / 红宝石 / Lostelle / 自行车帮 / 冰瀑洞） | ✅ | （`ruby_path_gate_and_pickup`、Lostelle 救援、自行车帮测试） |
| **五岛仓库→蓝宝石** | ✅ **（M578 复核改判）** | 口令链通了：`game::tests::dotted_hole_sapphire_and_warehouse_door`（六岛 Ruin Valley 的 CUT 门 → Dotted Hole → 小偷给口令 → 五岛仓库门开）+ `warehouse_sapphire_and_move_tutor`（Gideon 掉蓝宝石、Celio 的两步宝石任务） |
| **七之岛 6-7（DottedHole/RuinValley/三神岛）** | ✅ **（M578 复核改判）** | "渡轮网只到五岛"不成立：`game::tests::the_sevii_ferries_reach_six_and_seven_island` 从 Five Island 经 OTHER 页到 **Six Island**、再从 Six Island 到 **Seven Island**（`sSeag` 坞口）；三神岛（Navel Rock/Birth Island）走 Vermilion 的 MYSTIC/AURORA 票（`story_warp_refusal` 的两道闸） |
| 华蓝洞窟 / 三鸟 / 超梦 / 洛奇亚 / 凤王 / 代欧奇希斯 / 游走圣兽 | ✅ | （M5xx：三鸟/超梦/游走兽测试；M578 起 `StartLegendaryBattle` 也由脚本驱动，`game::tests::start_legendary_battle_really_starts_the_battle`） |
| **训练家塔** | ✅ **（M579 复核改判）** | 塔的整张 `sTrainerTowerFunctions` 表已接（21 项，`game.rs::call_trainer_tower_func`），`ttower_*` 宏在抽取阶段展开成 `setvar VAR_0x8004` + `special CallTrainerTowerFunc`；塔的 **12 条对象脚本 + 大厅入口触发/楼层战斗行**全在表里（触发器表 `assets/scripts/triggers.json` 是 M579 新增的第二张表）。**可达证据**：`game::tests::trainer_tower_eight_floor_loop`（大厅入口 → 挑战 → 八层 → 屋顶领奖）、`trainer_tower_single_floor_runs_from_the_trigger_row`（楼层的触发行开打、`ttower_clearedfloor` 计层）、`trainer_tower_double_and_knockout_arms`（双打走双打引擎、击倒三连战）、`trainer_tower_dispatcher_runs_each_function`（21 项各一条），以及内容回归场景 `trainer-tower-single-floor`（真按键端到端）。**近似点**：`ShowResultsBoard` 的 ROM 循环读 `gTrainerTowerChallengeTypeTexts[i-1]`（越界）且恒印当前挑战的时间，端口按四行都印（见 `docs/regression-m579/notes.md`）；电梯的选层脚本仍差 `multichoicedefault`/`setdynamicwarp` |

**量级（M579 重算，口径写明）**：对象脚本 **1213/1250 runnable（97.0%）**——口径是
`assets/scripts/objects.json` 的"带脚本对象"，每条命令都被执行器认账才接管，跑不动的
37 条仍走端口自己的手写句（`scripts/verify_script_coverage.py` 实跑：122 个命令、
42 个 special 名字、0 problems、注错 3/3）；**第二张表**（coord/bg 触发器脚本，
`assets/scripts/triggers.json`）**367/491 runnable**；脚本能引到的台词 **1439/4445**
（语料口径）；坐标触发器 **155/161**（M521 起，余 4 条推石压板 + 2 条联机）。M519 那版
"手写标签 97 vs 资产 1741、可达图 70.9%"是**旧口径**（按手写 `if` 链点数），保留在
`docs/regression-m519/notes.md` 里做历史对照。

**M519 复测（剧情脚本层）**：改用"可达图 × 资产脚本引用"的口径重测（255 张
warp/connection 可达图、1688 条 `objects`/`coord_events`/`bg_events` 脚本引用）：
覆盖从 **65.0% → 68.2%**、带逻辑的缺口引用 **542 → 487**、源码点名的脚本标签
**70 → 79**（资产 1741）、**坐标触发器 0/161 → 43/161**。本刀 8 条缺口全部带
decomp 行号与可证伪测试（撤销实现 8/8 FAILED），明细见
`docs/regression-m519/notes.md`；本轮同时修掉两处数据级偏差——**Brock 发的是 TM01
（原作 TM39，`PewterCity_Gym/scripts.inc:23-32`）** 与 **HM05 是死道具**
（`items.json` 里 `HM05.teach = FLASH`，但全库无发放点 → 岩山隧道等需闪光的洞穴
此前永远黑着；现由 Route 2 东楼的 Oak 助手按图鉴 10 种发放）。

**M524 复测（机关演出）**：M523 接上的三族机制补齐演出帧——**落穴**按
`data/scripts/hole.inc:23-32` 走"20 帧站立 → 精灵隐藏 + `SE_FALL` → 60 帧 → 换图 →
16 帧淡入"（新增 `WarpKind::Fall`、`sfx::SE_FALL`）；**扶梯**按
`src/field_effect.c:1323-1400`/`:1495-1525` 走出向 9 帧摆动（`Cos(0x84,n)/Sin(0x94,n)`，
幅度每两帧 +1 到 4）+ 淡出换层 + 入向 32 帧落位（幅度 16→0），并播 `SE_ESCALATOR`；
**旋转箭头**按 `InitSpin(..., MOVE_SPEED_FAST_1)`（`src/event_object_movement.c:
7746-7794`）把强制步提到奔跑速度（8 帧/格 vs 步行 16）。三处时序都做成纯相位函数
（`fall_phase` / `escalator_offset` / `escalator_arrival_offset`）便于单测。
仍未做：落体的镜头跟随与起身、`GetSpinDirectionAnimNum` 的原地打转动画、
扶梯期间的 NPC 全局冻结。详见 `docs/regression-m524/notes.md`。

**M523 复测（世界机关）**：把 425 张图的 metatile 行为全扫一遍，按"原作真有这些格吗"
重新排序，做掉三族此前完全没接的机制：**旋转箭头**（0x54-0x58，235+49 格：常磐道馆、
火箭基地 B2F/B3F、五岛仓库；`ForcedMovement_Spin*` 的链式强制移动 +
`SE_M_RAZOR_WIND2`）、**17 号道路下坡牵引**（0xD0/0xD1，2107 格；骑车自动南滑、
按上键可爬）、**自动扶梯与方向楼梯**（0x6A-0x6F，224 格；后者此前的"走上去"路径
被 elevation 落差挡住，中心上下楼是坏的，现按 `TryArrowWarp` 补了"面向传送"）。
两条**测量纠正**：玉虹道馆**没有**旋转地砖（该图只有地面/出口/告示牌/窗户四种行为，
M522 notes 的记法作废）；`MB_SLIDE_*`（0x44-0x47）在火红**全库 0 格**，属 Emerald
机制，不做。金黄道馆 30 格传送垫与 31 格落穴经验证**本就能用**，补测试钉住。
详见 `docs/regression-m523/notes.md`。

**M522 复测**：`story_text` 第二台词 44 → **80 行**（覆盖 74 个脚本标签：七位道馆主的
徽章讲解、HM/钓竿发放者的重复台词、四天王战后台词、希鲁夫职员、道馆大师、
小镇 NPC 等）；两处仍用旗标近似的状态改用变量层——**胜利之路四个地板开关**
（`VAR_MAP_SCENE_VICTORY_ROAD_* = 100`，`VictoryRoad_1F/scripts.inc:28`）与
**双子岛 B3F→B4F 的冲浪入口**（`VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F = 1`，
`SeafoamIslands_B3F/scripts.inc:41`）。口径订正一条：胜利之路那 4 条坐标事件
在原作里由 `HandleBoulderActivateVictoryRoadSwitch`（`field_control_avatar.c:1076`）
**直接**触发、不看变量门，玩家踩不到——所以"可达坐标触发器"这一项至此收口
（155 派发 + 4 推石 + 2 联机 = 161）。详见 `docs/regression-m522/notes.md`。

**M521 复测（同口径）**：覆盖 **68.2% → 70.9%**、带逻辑的缺口引用 **487 → 454**、
源码点名标签 **79 → 96**、**坐标触发器 43/161 → 155/161**（全部由 `coord_events`
的标签 + `src/events.rs` 的 `var`/`var_value` 门控驱动，写死坐标的分支已删）、
分支台词表 **24 → 44 行**。同一批工作把"按旗标改台词"的第二条接上：希鲁夫公司
11 名职员在火箭队撤离后改口、实验室招牌在图鉴交付后换文案、4 名 NPC 的 YES/NO
两答。明细与测试映射见 `docs/regression-m521/notes.md`。

---

## 6. 与项目自述文档的冲突（勘误）

| 自述 | 事实 |
|---|---|
| `GAP_ANALYSIS.md` M302：「ai_flags 全量入 trainers.json（742 训练家 643/99 两种配置）」 | **相反**：643 行根本没有该键（默认 0），94 行=1、5 行=7 且是 RS 残留 |
| `GAP_ANALYSIS.md` P0 #5「伤害 85-100% 随机」已修（M293） | **曾仅单打**；双打路径的该随机数已于 M372 补上（位置与单打一致） |
| `GAP_ANALYSIS.md` §2.6「持有道具 LEFTOVERS 战斗内零接线」 | 已过时：M298 已接线（该表其他行也有类似陈旧项） |
| `crates/firered-data/src/trainers.rs:32-34` 注释「643 rows use plain CHECK_BAD_MOVE」 | 注释描述意图，数据未落实（同上） |
| `PROGRESS.md:278`「`--screenshot` 与 `assets/reference/` 逐像素一致」 | `assets/reference/` 是**死数据**，无代码/脚本引用；真实像素对比是 M358 的 visual oracle |
| `GAP_ANALYSIS.md` §1 特性「✅（M298 补面 →42/76）」 | 单打 42 个有效无误；但 KEEN_EYE/STURDY **只是名字**（无效果点，只有 AI 判据），双打仅 2 个 —— **✅ 已修（M517/M518）**：KEEN_EYE/STURDY 补齐，单打 42 → **59 → 70**、双打显式 3 → **18 → 27**（`regression-m517/notes.md`、`regression-m518/notes.md`） |
| `GAP_ANALYSIS.md` §2「HM 野外技 8/8」 | 动作代码齐，但 **HM04 道具不存在** → 怪力实际不可得 |
| `GAP_ANALYSIS.md` §1 #14 招式动画「机制落地」 | 机制在，但 64% 招式时长由模型常量决定、`fx_log` 类效果零渲染（项目在 M365 已诚实记录） |

`GAP_ANALYSIS.md` 对**大部分**结构性问题（elevation、通用调度器、Whiteout、隐藏道具等）的记录是准确的，本文不重复；上表只列自审**记错或已过时**的项。

---

## 7. 建议修复顺序（按性价比）

**P0 — 影响"是否算通关 / 每场战斗"**

1. ✅ **已修（M367）· 修 `trainers.json` 的 `ai_flags`**：提取器按原作补全 657/85 两档（一处提取 bug，影响每一场训练家战）。证据：`scripts/verify_trainers_data.py` 0 diffs、`ai_flags_match_decomp` 全绿。
2. ✅ **两个道馆谜题已补（M368 枯叶 / M369 红莲）**：垃圾桶 15 筒 5×3 网格 + 电栅三态；答题门六道 × YES/NO 选项窗（原作 6×4 tile 几何）+ 答错转训练家战 + 战胜同样开门。回归场景 `vermilion-gym-trash-can-puzzle` / `cinnabar-gym-quiz-door` 均已通过，8 徽章链条解锁 → 四天王 → 通关（M564 起终局链端到端跑通，见 §0/§1）。
3. ✅ **elevation 层已补（M370）**：`GameMap::elevation_at`（bits 12-15）+ `IsElevationMismatchAt` 移植 → 水面（elev 1）对陆地（elev 3）封死，SURF 语义保留；顺带做掉单向障碍 `IsMetatileDirectionallyImpassable`（0x30-0x37）。**台阶 `MB_JUMP_*` 未建模（1042 格硬墙）——下一块的入口**（需 2 格跳的移动机制）。

**P1 — 手工感最重**

4. ✅ **已修（M372）· 双打追齐**：`parse_stat_effects` 认 `SPECIAL_ATTACK_*`/`SPECIAL_DEFENSE_*` 与 BULK_UP/CALM_MIND/龙舞（8 招复活）；双打接上伤害随机数（85..=100%）与徽章加成。✅ **双打天气已接（M406）**：`DoubleBattle` 有 weather/weather_turns，RAIN_DANCE/SUNNY_DAY/SANDSTORM/HAIL 落地，回合末倒数与清除、沙暴/冰雹对四个非免疫单位各扣 1/16、雨天/晴天的水火伤害修正与 THUNDER 命中，全部与单打同一张表（新增单测 `weather_applies_in_doubles`）。
5. ✅ **已修（M371）· 状态异常属性免疫（火/冰/毒/钢）**：`status_immune` 吃类型（`type_ids`）+ 特性；TOXIC 打钢系的对照测试在案。
6. ✅ **已修（M371）· 同速掷币 + 徽章 1.1× 能力加成**：`Random() & 1` 与 `ShouldGetStatBadgeBoost` 均已落地（只作用于玩家一侧）。
7. ✅ **断链道具全部接通（M373/M375）**：园长家 HM04、Bill 海边小屋船票、宝可梦笛子与两只卡比兽。P1 五项至此全部完成。
8. ✅ **数据勘误四项已修（M374）**：掉字 / BULBASAUR 曲线 / 108 个占位队伍 / 14 张碎岩表；新增审计脚本 `scripts/verify_pokemon_data.py`（生长曲线 + 碎岩表，0 diffs + 注入故障校准）。

**P2 — 表现层**

9. ✅ **音频起步（M510–M512 音效 / M528 BGM / M554–M556 补满 / M573 收口）**：
   名表 + 事件总线 + **255 个 SE（整库）与 91 首 BGM（整表）、388 个叫声（整表）**
   的离线渲染，招式动画/双打放出的叫声、
   叫声压 BGM、野外中毒、PC 开机、蛋孵化、开场球条与**会循环的残血提示音**
   （`m4aSongNumStop` 语义）都已接，`audio` feature（默认关）用 cpal 出声；
   结局曲 `MUS_CREDITS` 也已进库（8 kHz 立体声 7.6 MiB，单独 8 MB 上限）并接在
   通关过场上；列表只剩两条没有物种够得到的 `Cry_Unused*`，听感未验证（§4.3）。
10. ✅ **战斗背景 + 训练家立绘（M379）**：20 张背景按 `BattleSetup_GetTerrainId` + `GetBattleTerrainOverride` 全规则选择（顺带修好 NATURE_POWER/SECRET_POWER/CAMOUFLAGE 的 terrain 一直吃 GRASS），148 张立绘在训练家战 Intro 显示。✅ **战斗界面贴图（M380）**：消息框 BG0 框体、HP 条三色九档元素、五种状态徽章、脚下阴影、面板与文字色（`healthbox.pal` / `sBattleTextColors[B_WIN_MSG]`）。两个里程碑共用 `scripts/verify_battle_art.py`（独立重合成，**0 diffs**）。✅ **队伍球条（M407）**：开局双方 6 颗球的滑入/淡出与托盘几何按 `CreatePartyStatusSummarySprites` 实现，美术从 `healthbox_elements.png` tile 66..69 与 `party_summary_bar.png` 提取（mGBA 逐帧反解，docs/regression-m407/）。✅ **血条框入场滑入（M408）**：`StartHealthboxSlideIn` 的 115px / 5px 每帧（23 帧）落地，框在开场消息期间不在屏上——开场帧因此与 ROM 同构（球条 + 立绘 + 消息框，无血条框），球条也回到框后（原作 OAM 顺序），docs/regression-m408/。✅ **玩家背影图（M412）与敌方位立绘（M413）的入场已接**：`PlayerHandleDrawTrainerPic` / `OpponentHandleDrawTrainerPic` 各自的 battler 坐标（(48,48) / (144,8)）与 `SpriteCB_TrainerSlideIn` 的 240px@2px/帧滑入，逐像素对 ROM 开场帧校验（整帧 2103 → 1050px，余量是开场文案与抓帧年龄）。⏳ 剩余：HP 框真图（需按 128 宽重排面板）、开场的其余动画（BG 滑入 `DrawBattleEntryBackground`、宝可梦/精灵球的送出 `Task_DoPokeballSendOutAnim`、双打的两个框）。✅ **开场文案与打字机（M414）**：开场改用 `sText_Trainer1WantsToBattle` 原文（"{class} {name}\nwould like to battle!"）并逐字打印（实测 4 帧/字符 = OPTION 的 MID；第一次按 A 快进、第二次翻页）；同龄整帧比对 2103 → **465px**，余量是 harness 的对手名字（ROM 的驱动把 AAAAAAA 打进了对手命名界面）。✅ **开场序列（M415）**：原作先让两侧立绘滑入 120 帧、之后才出球条/血条框/消息，我们此前全从 frame 0 开始——已按此分两段（我方帧号 = ROM 的 tray age + 120），同龄整帧从 ~2000px 降到 **37~183px**（球条逐颗到位那一段是 ±1 帧）。
11. ✅ **`fx_log` 接线（M424–M426）**：`setalpha`/`invisible`/`visible`/`fadetobg`/
    `changebg`/`restorebg` 全部接进渲染器 + 27 张特效背景素材；9 个无图工具模板不再画杂点。
    余量：`monbg` 的 BG 滚动耦合（见 §4.2）。
12. ✅ **闪光调色板**：`assets/shiny_map.json` 覆盖 384 个物种、**全部来自 decomp 的
    `graphics/pokemon/*/shiny.pal`**（`extract_shiny_palettes`，条目 `"source": "pal"`），
    战斗内按物种调色板整组替换（M381 起）。
13. ⏳ **扩展 visual oracle 覆盖面**：✅ 室外图（M377/M378，pallet_outdoor 含花坛动画 **0px**）／✅ **2 场战斗**：`battle_oaks_lab_rival`（研究所对手战，双方停在行动菜单）31.888% → 血条框真美术接线（M381）13.5469% → FONT_SMALL（M382）12.6172% → **0.0%（0px，M388–M408）**；`battle_moves`（同一场战斗的 FIGHT 招式列表）三轮对齐后 **0.9193%（353px，M401–M405/M409）**；✅ **玩家一侧的浮动已按原作实现（M410/M418）**：`DoBounceEffect(BOUNCE_HEALTHBOX/BOUNCE_MON, 7, 1)` 的正弦（`gSineTable`，半周期 18 帧、幅度 1px，血条框与宝可梦同乘一条曲线），M403 的硬编码随之删除；M418 用 1 帧分辨率抓帧量出真实相位表（唯一解 `y2 = Sin(index,1)+1`，index 差 64）后发现**玩家精灵静止位缺 1px**（y2=1 的 78 行被画成 77，M403 的标定当天正好与相位错位互抵）——`player_pic_origin` +1、oracle 采样相位对齐后 **0.0104%（4px）**，余量只剩空槽 PP 条末端一列影色像素；✅ **1 个菜单（M391/M393/M394/M395）**：`menu_start`（卧室存档按 START）76.1927% → **0.0%（0px）**——蓝窗框（场地角块 + 边色带）、真实条目表（POKéDEX/POKéMON/BAG/<玩家名>/SAVE/OPTION/EXIT）、滚动状态（`Menu_InitCursor` 语义）、底部说明栏（`sStartMenuDescPointers`）与两种 ▶ 字形全部逐像素对齐。✅ **背包页（M396–M399）**：97.93% → **0.0%（0px）**——BG tilemap（`item_menu/bg.png`+`bg.bin`）、背包精灵（`bag_male.png` 第 2 帧 @ (8,36)）、口袋标签/列表/CLOSE BAG 三处文字、B 徽章与口袋箭头。✅ **开场帧（M416/M419）**：第 8 个场景 `battle_intro`（立绘到位、球条展开、问候打完字 + ▼ 光标）628px → M419 归零 **0.0%（0px）**——对手名按原作从存档取名（对手类走 PLACEHOLDER_ID_RIVAL）、类名字符串取 `gTrainerClassNames`、采样点对齐到 ROM 的 tray age 218，并补上消息框的 ▼ 光标（text.c `TextPrinterDrawDownArrow`：9×5 红三角 + 1px 描边 + 四相位 0/-1/0/+1 各 9 帧，不闪烁）。⏳ 队伍页 / PC / 商店。**tileset 动画已补（M378）**。

**P3 — 结构性（大工程）**

14. 通用脚本解释器（把 `scripts.inc` 编成字节码 + VM），替代手写 `if` 链。
    ✅ **已落地（M565 起，口径见 §3.5）**：不是字节码 VM，而是**线性语句表执行器**——
    `scripts/extract_object_scripts.py` 把 1250 个带脚本对象编成语句表（3281 条标签），
    `game.rs` 的 `ScriptRun` 按栈执行；**M580 口径：1215/1250 runnable（97.2%）**，
    手写 `if` 链退为 35 条脚本的回退路径（另有 coord/bg 触发器第二张表 458/491）。这条 P3 已从"结构性大工程"变成"逐族补命令"。
    M519 的触发器派发（`CoordEvent` + Route 23 徽章哨卡）仍是坐标事件那一半的入口。

---

## 8. 复现命令

```bash
cd firered

# 全量测试
cargo test                       # 500 passed + 1 ignored (app) / 133 passed (data)

# AI 旗标分布（M367 前为 {'MISSING': 643, 1: 94, 7: 5}；现与原作一致）
python3 - <<'PY'
import json,collections
d=json.load(open('assets/trainers.json'))
print(collections.Counter(t.get('ai_flags','MISSING') for t in d))
# -> {1: 657, 7: 85}      原作: {1: 657, 7: 85}
PY

# 水面 elevation 读数（M370 前：这些格在碰撞模型里可走——elevation 未被读取）
python3 - <<'PY'
import json,struct
meta=json.load(open('assets/maps/PalletTown/meta.json')); w,h=meta['map_width'],meta['map_height']
bl=[struct.unpack_from('<H',open('assets/maps/PalletTown/map.bin','rb').read(),i)[0] for i in range(0,w*h*2,2)]
print([(x,y) for y in range(h) for x in range(w)
       if ((bl[y*w+x]>>10)&3)==0 and ((bl[y*w+x]>>12)&0xF)!=3])
# -> [(7,17)..(10,19)]  elevation=1（陆地=3）
# M370 起引擎按 IsElevationMismatchAt 拒绝陆地→水面的步伐（无 SURF），
# 见 game.rs:Collide::is_blocked 与测试 elevation_mismatch_keeps_land_out_of_water
PY

# 道馆封死（对每座道馆跑 BFS，从入口格出发）
# 见本文件 §1；修复前：VermilionCity_Gym 115/149 可达、Surge 不可达
#                       CinnabarIsland_Gym  86/438 可达、Blaine 不可达
# 修复后同一 BFS 在解谜完成时可达两位馆主——见 game.rs 测试
#   vermilion_trash_puzzle_unlocks_surge / cinnabar_all_doors_reach_blaine
```

---

## 9. 审计边界（置信度声明）

- **已手工验算**（最高置信）：`cargo test` 结果、`ai_flags` 分布、PalletTown elevation 数据（水面 12 格可走）、两座道馆 BFS 与对象表（无开关对象）、徽章门源码、`parse_stat_effect` 命名不匹配、`status_immune` 无属性项、`fx_log` 无读取方、HM04/SS_TICKET 断链、Route1 跳台 collision（61 格 `0x3B`）、`MB_IMPASSABLE_*` 常量表、Brock TM39 对照、`OKéMON` 掉字。
- **由全表 diff / 结构化统计得出**（高置信，方法见 §2）：各数据域计数与字段吻合、文本覆盖率、图形资产计数、对象级交互覆盖率、双打空操作招数（按分派表启发式，约 104 招；项目自审记为 85 招，口径不同）。
- **未覆盖**：本审计**未**逐招复算 355 个招式效果的实际结算路径，也**未**对每个 UI 状态与每次画面输出做真机对比；§3.1 的公式偏差来自 6 项抽样，不排除还有同类整数顺序/边界差异。
- 本文只记录**事实与证据**，不替代 `GAP_ANALYSIS.md`（那是项目自审的分域缺口表）；两者冲突处以本文 §6 为准。
