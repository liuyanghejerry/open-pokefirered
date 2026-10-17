# 蓝宝石流程的连续验收：冰瀑洞前置

本轮继续完整复刻目标，不把已有单测或历史通关记录视为全剧情验收。
原来的 `playthrough-plan.json` 仍止于 `m34_ruby`；尚未登记或宣称整个
`m35_sapphire`、活动剧情通过。版本差异和联机仍按用户要求暂缓。

## 已落地的验收驱动

`scripts/icefall_playthrough.py` 从真实红宝石交付存档继续，使用按键完成：

1. 一岛治疗、Rainbow Pass 水手菜单、航行到四岛。
2. 在岸边通过队伍菜单使用 SURF，进入冰瀑洞及 1F。
3. `(8,3)` 薄冰踩裂、离开、再次踩踏，同坐标下落到 B1F。
4. 经上层梯子回 1F，从 `(16,9)` 第二次下落；逐个核对滑冰落点。
5. 从球拾取 HM07，正常教给此前捕获的 HORSEA。KRABBY 在原版不能学。
6. 跳西向台阶出 HM 房间、通过向下箭头出口回入口洞。
7. 从岸边使用 SURF、队伍菜单 WATERFALL，等完整攀爬到 `(17,13)`。
8. 上层梯子至 `1F (2,8)`，进入 Back；此时研究员隐藏标记必须未设置。
9. 正常触发科拿事件，打赢 `TEAM_ROCKET_GRUNT_45`，完成火箭队离场。
   最后才检查研究员隐藏标记及 `VAR_MAP_SCENE_ICEFALL_CAVE_BACK = 1`。

入口存档只读；每次运行复制到新的输出目录。协议、阶段存档、截图及
`report.json` 都保留。没有用 warp、give/set 指令注入任务条件、招式或奖励。

```bash
FRLG_PROFILE=dev python3 scripts/icefall_playthrough.py \
  --checkpoint scripts/playthrough-checkpoints/m34_ruby.json \
  --output /absolute/path/to/empty/evidence-directory
```

该旧检查点 SHA256：
`5348bcad753b1038a03d89ba939d1e4986b9a3d13de332683019b8760c0ceba5`。
它的 Mt. Ember 状态还是 1，所以本次 Icefall 验收只证明这段自己的
可达性，不能证明上游偷听事件或下一段仓库门控。Icefall 本身的门控是
Rainbow Pass 和 CELIO 状态 5，不依赖偷听状态。

初次整段实际退出 0：194.42 秒、1 场战斗、0 次团灭，源存档哈希不变；
证据在工作树根 `assets/recreation-icefall-full-leg/`。这是修正治疗呈现之前
的执行版本；最终代码的整段及截图复核另行记录，不能混用版本证据。

## 同时发现并修正的驱动问题

- 偷听事件的按键只等 6 帧就判断“未接通”。改为完成整步再分页，必须
  验证 Mt. Ember 状态 2；红宝石交付末尾也断言 2。原版靠该变量记录
  第一条口令，并非新增一个臆造的 learned flag。
- 背包/队伍进入淡入期间仍按键，导致选错页面。添加只读菜单光标及
  状态观测，等待进入完成后按实际光标选行；药品无效果和不兼容秘传技
  在拒绝后正常退回场地，不反复试 200/240 次。
- 导航从上一段只检查镜头内石头，跳过 B3F 的远处整排石头。推石列表
  改为先走到每个操作位置，再检查石头。没有放宽游戏碰撞或改地图。
- 只读队伍 condition 用于避开对健康成员反复试解毒药，仍以实际消耗
  及场地返回判断成功，不改任何宝可梦状态。

菜单实驱验证 `assets/recreation-menu-driver-verified/run.log` 实际退出 0：
健康成员拒绝 FULL_HEAL 后正常退出且药品不变；伤员正常使用一颗 POTION
恢复 20 HP；KRABBY 拒绝 HM07 后返回场地；HORSEA 学会 WATERFALL，HM07 保留。

B3F 排查另有隔离调试 warp 探针 `assets/recreation-b3f-push-probe/`：它仅
定位推石/镜头问题，不属于连续通关证据。整段红宝石复跑若未退出成功，
不得拿这一探针替代。

## 治疗呈现修正

首轮 HM07 截图发现洞窟画面上残留 `Your POKéMON are fully healed!` 顶栏。
原版 `src/script_pokemon_util.c::HealPlayerParty` 只恢复 HP、PP 和状态；
`EventScript_OutOfCenterPartyHeal` 在调用它之前已经播放并等待 MUS_HEAL。
移除端口该函数额外产生的 notice 和 fanfare，文字/音乐交由调用者负责。
既有 PP bonus 回归补充“notice 和 fanfare 不被函数改写”检查。

## 2026-10-10 的复核与推石排查

治疗呈现修正后的实驱再次退出 0：185.93 秒、1 场战斗、0 次团灭，
源存档哈希不变。证据为根目录 `assets/recreation-icefall-render-final/`。
人工查看 HM07 和科拿结束两张截图，残留治疗顶栏已消失。这次执行早于
后续活动对象碰撞修正，不能替代后续版本的全链验收。

新增调试字段使旧 golden 比较失败（完整 app 2232 passed / 1 failed /
11 ignored）。按现有 regeneration 流程更新两份记录，再逐行去除仅新增的
菜单六字段及队伍 status 字段，79 条 smoke 与 138 条 sight 的原有状态完全
相同。重新执行 `golden_traces_hold` 退出 0；不是忽略原有行为差异。
对应日志 `recreation-sapphire-golden-regenerate.log`、
`recreation-sapphire-golden-verified.log`。

第一次红宝石连续复跑 `recreation-ruby-camera-final-chain.log` 实际失败：
密码状态已是 2，但 B3F `(16,13)` 的向西推石仍六次失败，459.8 秒、2 场
战斗、0 次团灭。先走到石头的修正没有单独解决这处停滞。

进一步核对原版 `GetObjectEventIdByXY` 及碰撞逻辑，发现端口
`try_push_boulder` 的邻接查找和目的地占用检查未过滤 `active`，会读取
已移除或镜头回收后保留的模板坐标。新增回归同时保留活动但不可见的
对象碰撞，复现非活动目的地模板错误阻挡；修正前失败、修正后通过：
`recreation-strength-active-before.log` / `recreation-strength-active-after.log`。
修正使用 `active`，没有以可见性代替活动状态，也没有放宽地形碰撞。
它是否解决 B3F 的真实连续停滞仍须实驱结果证明；孤立测试不足以证明。

## 下一段仍需完成

四岛离洞和回港 → 六岛 Ruin Valley → 原版 braille/CUT → Dotted Hole
Sapphire 被抢 → 五岛完整仓库迷宫及 Gideon → CELIO 接通网络机器；
随后登记可重放边界、生成真实检查点并补进并行计划。活动剧情还需独立
连续验收。全局调度、相机 grid、存档、视觉/音频及所有平台仍不能据此
宣称完成。

活动对象修正后的完整 app 实际退出 0：2234 passed / 0 failed / 11 ignored，
216.94 秒（`assets/recreation-strength-app-final.log`）。Web/Linux 两项检查也
退出 0（`recreation-strength-web-final.log`、`recreation-strength-linux-final.log`）。
红宝石实驱已经通过 B3F 的原卡点并领取 RUBY；最终交付结果仍须另记。

## 科拿结束至六岛

新增 `icefall_to_six_island`，CLI用 `--continue-to-six-island` 可在冰瀑洞后
继续离洞及航行。该后续段独立实驱从真实科拿结束存档开始，76.66秒、
0战斗、0团灭、exit0，源SHA256不变。阶段保存四岛港口和六岛，截图已查看；
证据 `assets/recreation-six-island-leg-verified/`。这仍不证明 Dotted Hole。

原版 Seagallop 目的地菜单按页显示并排除当前岛。四岛的第一页为
VERMILION/ONE/TWO/THREE/MORE/EXIT，第二页为 FIVE/SIX/SEVEN/MORE/EXIT。
首次探针错误选到EXIT而未航行，保留失败日志；翻页后实际到达六岛，
随后上面的完整离洞航行连续段才正式通过。

红宝石复跑取得RUBY后，B2F楼梯第一候选入口被碎岩石占据，驱动原地
500 replans后还继续试。诊断跑次主动中断exit130，不算整段通过。
`leave_map_by_warp` 改为优先未占据且近处的候选入口，仍保留有NPC入口
作回退，未修改游戏碰撞。修正后的完整交付实驱另用
`recreation-ruby-stair-final-chain` 保存结果；最终状态必须读报告确定。


## 红宝石交付最终结果

`recreation-ruby-stair-final-chain/first-clear-report.json` 实际 pass，472.4 秒、
3场战斗、0次团灭；从真实 `m34c_ember`（洞窟1F，偷听状态2，CELIO状态4）
连续拾取红宝石、上行推石、出洞、沿Kindle Road回一岛、交付。
原驱动成功时会删除 protocol，本跑次仅保留日志、进度报告及真实阶段存档，
不宣称保留了该跑次全部输入轨迹；先前失败诊断轨迹仍保留。

新私有检查点 `assets/recreation-sapphire-checkpoints/m34_ruby.json` SHA256：
`24103b2ea62582e3c9f82183f8ccd0c083e8bac0fc80ec4cd0d124f08070ad99`。
实际 `OneIsland_PokemonCenter_1F (15,7)`；Mt. Ember变量2、CELIO变量5；
RAINBOW_PASS为1，RUBY已交出，roamer=None。原checkpoint集未覆盖。
用新检查点继续“冰瀑洞全段及六岛”的实驱已经启动，独立保留所有输入、
阶段截图/存档与报告；不把运行中当作通过。

## 状态正确的新检查点衔接结果

`assets/recreation-sapphire-fresh-ruby-to-six/report.json` 已实际 pass/exit0，
262.74 秒、1场战斗、0次团灭。入口是上文新生成的 m34_ruby，不再使用
Mt.Ember状态1的旧存档。完整输入轨迹与六个阶段存档/截图均保留，
源SHA256不变。最终 SixIsland `(11,23)`，Mt.Ember变量2、CELIO变量5、
Icefall Back变量1、HM07为1。实际查看本跑次 HM07 和 SixIsland 截图，
治疗提示残留没有重现。这证明新的红宝石交付状态可以继续完整冰瀑洞
前置并抵达六岛，尚不证明点之穴、仓库或最终网络修复。

同一推石回归进一步将非活动前方对象和非活动目的地对象分开测试，
避免目的地占用遮蔽前方查找错误。增强后的回归实际退出0，0.19秒，
`recreation-strength-active-independent.log`；Rust生产逻辑未再修改。

## 六岛点之穴连续验收与原版窃贼脚本（2026-10-10）

`assets/recreation-sapphire-theft-native-full/report.json` 实际 pass，221.62秒、
2场战斗、0次团灭；入口为前段真实六岛存档，源SHA256不变。正常治疗、
Water Path/Ruin Valley连接、原版盲文门/CUT、五次洞穴落坑、四条方向盲文、
蓝宝石拾取及科学家抢走/离场，完整protocol、八个阶段存档和截图保留。
读到了CUT/UP/LEFT/RIGHT/DOWN及原版第二密码对话；不代表仓库或网络完成。

实际路线暴露旧Sapphire A覆盖分支提前写密码并跳过原版窃贼台词的问题；
删除手工场景，使用已导入且runnable的原版对象脚本。第二密码仅在原脚本
结束时写入；仓库行走门控依据FLAG_UNLOCKED_ROCKET_WAREHOUSE，必须先A
运行原版门脚本。真实房间存档独立场景实驱也pass，8.84秒、0战/0团灭。
此前失败的门护士坐标、窃贼台词缺失、调试构建错误均保留日志，不计通过。

InitRoamer改读原版VAR_STARTER_MON：0妙蛙种子→炎帝，1杰尼龟→雷公，
2小火龙→水君；无效索引按原版钳制0。旧starter_前缀匹配会误中starter_chosen，
真实小火龙存档错误生成雷公。新增五种索引回归，修正旧测试和文档预期。
原版脚本/游走修正及仅server状态增加live braille观测后，完整app测试实际
2235 passed / 0 failed / 11 ignored，213.56秒；Web/Linux检查完成，日志
recreation-sapphire-native-{app,web,linux}-final.log。这不是跨平台GUI运行验收。

已查看本次CUT、LEFT和窃贼结束截图：原版盲文窗口可见，但旧手写锁门提示
持续出现在顶部。后续修正保留两处锁门条件、取消步行撞门的自定义HUD，
原版A交互脚本继续拥有对话；该新修正的最终验证另记，不能借用上面的全量结果。
仓库后半段驱动从真实sapphire_stolen存档开始，正在正常离洞/返程/航行；
首次路线探针曾被STANLY击倒，本次通过实际背包X_DEFEND/X_ATTACK应战，
最终结果仍以独立报告为准。原checkpoint集和ROM未覆盖，未提交/未部署。

## 仓库返程第一跑的真实边界

`recreation-sapphire-recovery-first/report.json` 实际fail，221.06秒、3战/0团灭，
源存档SHA256不变。正常离洞、南向跳台、返程通过STANLY后到达六岛港口；
实际消耗X_DEFEND两件与X_ATTACK一件。失败原因是驱动把第一页当成过滤后
所有岛：从六岛多计一个目的地，选中EXIT，未航行。原版script_menu.c明确
page1固定四个目的地+MORE/EXIT，page2固定三个+MORE/EXIT；已按原版修正。
从这次真实到港的play.json继续的独立跑次另存recovery-harbor-fixed，
不得把这个后续分段报告宣称为从蓝宝石房间一次跑完整仓库。

静默锁门增强回归实际3 passed/0failed，0.69秒，silent-gates-final.log。
全量silent-gates-app进程exit143且没有test result，不计通过；已从终止状态
重新启动app-retry。新六岛路线视觉复跑仍运行中，结果另记。

## 静默锁门最终验收

`recreation-sapphire-silent-gates-route/report.json` 实际pass/exit0：228.27秒、
2战/0团灭，源SHA256不变。完整六岛→点之穴→原版窃贼剧情复跑，CUT/UP/
LEFT/RIGHT/DOWN均再次观察到。已查看新CUT和窃贼结束截图，旧顶部HUD
提示消失，原版盲文窗口和房间保留。完整app补跑实际exit0，2235 passed/
0failed/11ignored，202.27秒，silent-gates-app-retry.log。初次全量exit143
仍保留，不当作通过。Python编译/diff检查通过；原checkpoint集git状态干净。

## 五岛空地通行诊断

harbor-fixed实际正常航行到五岛并治疗，打赢GRUNT49后停在Meadow(13,5)。
相邻训练家站在(14,5)，海岸唯一狭道(19,12)有CUT树；全地图目的地寻路
因树封路回退忽略NPC，反复向训练家走。本跑诊断后主动SIGINT，进程实际
exit1，428.61秒/1战/0团灭，源未变，不计通过。SIGINT打断协议读取后，
错误处理再次取position也失败，原report仍写running；保留原证据，以进程
退出及日志为准，并修正后续驱动先写fail、再尽力观察/保存，避免状态误报。

observe-second从真实five_island阶段存档正常入空地，到训练家接触位置，
确认NPC和高低差；实际绕到(14,6)成功并用FULL_HEAL治状态。截图/地图/NPC/
完整输入保留。该诊断存档没有warp/give/set指令，作为后续分段起点。
新warehouse-cut-fixed实际从队伍菜单CUT清除(19,12)树并保存meadow_tree_cut，
仓库段仍运行中，最终结果待读报告；整段房间→Gideon尚需最终重新连续实跑。

海岸CUT后实驱cut-fixed实际fail，42.28秒，位置Meadow(19,16)，源未变；
在GRUNT战斗选零PP招式后，原版拒绝页仍占输入但phase仍为moves，驱动
尝试移动光标，最终槽3/cursor2错误。核对battle.rs的move_selection_page，
必须A关闭拒绝页，结束时message.clear()再允许方向键；已修正frlg.py
battle_move_to的零PP提示处理，未改游戏战斗伤害/PP规则。
从真实meadow_tree_cut存档另启warehouse-pp-fixed，结果仍需独立验收。
诊断observe-second与cut-fixed协议均没有warp/set/give指令。
主仓库中断跑的raw report running保留，另写termination-audit.json记录
实际进程exit1及不计完成，避免后续误用。

零PP驱动修正的后续实驱实际观察到拒绝提示→A关闭→move_cursor3，之后
该GLOOM战斗正常结束，继续行走至Meadow南侧并进入下一场GRUNT战斗。
这是具体输入问题修正证据，不等于仓库整段pass；warehouse-pp-fixed
仍保持独立完整protocol和最终报告。后续交付驱动已编写，但尚未验收。

warehouse-pp-fixed已实际通过空地两场GRUNT战斗、正常A密码门脚本、进入
FiveIsland_RocketWarehouse(24,25)并生成warehouse_entry存档/截图。存档
FLAG_UNLOCKED_ROCKET_WAREHOUSE与FLAG_LEARNED_YES_NAH_CHANSEY均true，
VAR_STARTER_MON=2，入口截图已查看。旋转迷宫/Gideon后续仍运行，不能把
此中间阶段当作完整恢复或网络接通的pass。

## 仓库夺回蓝宝石分段结果（2026-10-10）

warehouse-pp-fixed/report.json实际pass/exit0，442.14秒、6战/0团灭，源SHA256
ac3932f0fb3074d7862cc760d3136c1cc00d71cb401a52e8f044ef944671e080未变。
真实meadow_tree_cut起点→空地剩余训练家→原版两密码A门脚本→60步旋转
迷宫逐落点检查→GIDEON原版战斗与giveitem，四阶段存档/截图/完整protocol
保留，SAPPHIRE一颗/FLAG_RECOVERED_SAPPHIRE，已查看夺回截图。
实际新增胜利：GRUNT50、GRUNT51、GRUNT47、GRUNT48、ADMIN、GIDEON。
该路线绕过ADMIN_2，FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE及HIDE_FIVE_ISLAND_
ROCKETS仍false，不能借这个pass宣称完整火箭队撤离剧情验收。

network-first实际fail/exit1，15.12秒/0战/0团灭，源未变。错误是将已被ADMIN
翻成向上的(26/27,20)箭头当作向下，实际返回(27,19)。只读真实仓库地图
另存warehouse-exit-observe。返程改从仍向下的西侧(23,20)箭头，经出口。
额外增加原版ADMIN_2战斗/撤离旗标断言：连续迷宫在(24,11)时完成其剧情，
旧真实夺回存档的交付驱动先补此战斗再返程。当前admin-exit-fixed已经实际
进入此干部战斗，并通过正常REVIVE复活主力；未把运行中当作pass。

原版ProcessPlayerFieldInput在方向/坐标脚本前检查训练家。原迷宫经过转向
坐标事件后仍绕过ADMIN_2；此处自动视线与脚本释放帧顺序需要进一步ROM
专项核对，当前显式A交互仍是正常玩法，不宣称已证明该自动触发时序一致。
从实际sapphire_stolen起点的recovery-network-chain已开启，但使用修正前
退出箭头/干部路线，最终以其真实报告为准；新的--continue-to-network可
做同一Game的完整后半段/六岛起点连跑，尚未对最新路线作最终连续验收。

## 补干部及交付诊断的后续真实结果

admin-exit-fixed实际fail/exit1，111.94秒、1团灭、源未变，ADMIN_2未赢。
补战使用正常药品/REVIVE但磨损主力（69HP，STRENGTH/METAL_CLAW均0PP）
在Golbat毒伤与Sludge Bomb下再次倒下，余下低级队员失败，不改HP/等级。
此失败不能被“蓝宝石已恢复”遮蔽。改为正常离仓、五岛中心恢复HP/PP、
船到六岛商店买FULL_RESTORE（原版该店无HYPER_POTION），再返仓。
road_item现在也按袋中实际资源优先FULL_RESTORE/MAX_POTION。

recovery-network-chain实际fail/exit1，690.87秒、10战/0团灭，源未变。
连续从真实Sapphire被抢存档返程、船到五岛、治疗/CUT、原迷宫、Gideon
giveitem已完成，但旧代码东侧箭头返回(27,19)导致交付失败；不得认定
整条网络修复pass。resupply首跑实际fail14.63秒/0战/0团灭，西侧箭头
确实下行，但原断言错写y>=22，实际刹车点(23,21)。按实际原版刹车点
加强为精确落点断言后，restock-exit-fixed已正常出仓到Meadow(12,21)，
正在步行去中心/购买补给，结果仍待最终报告。

新连续路线在Admin1已开快捷通道后做中心/药品补给，再打ADMIN_2/原版
撤离、Gideon/锦辉。针对ADMIN_2另增加真实X_DEFEND×2/X_ATTACK×2、
准备阶段按实际HP使用袋中药品、较早治疗；这些均耗时/耗道具/给敌方回合，
不改变伤害、属性、旗标或存档。当前restock-exit-fixed启动早于这项驱动
预备策略更新，其报告仅证明它实际加载的路线/策略，不能借用新增预备逻辑。

## 第二干部撤离与锦辉网络最终分段验收

network-fresh-boss/report.json实际pass/exit0，scope=warehouse_reentry_to_network_
operational，148.17秒、2战/0团灭，源SHA256
bcbc460303c0dc36c0cc2f72f9f95cb83365d9a0d588419221e3acb5129d860e未变。
真实恢复/补给后返仓存档→正常X_DEFEND×2/X_ATTACK×2及药品→ADMIN_2战斗/
原版撤离→西侧箭头刹车(23,21)→实际离仓/CUT海岸树/回镇→船至一岛→锦辉
原版交付、LANETTE联络、Network Machine fully operational全部结束。
四阶段存档/截图/完整protocol保留；已查看撤离及网络完成截图。

最终检查：FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE、FLAG_HIDE_FIVE_ISLAND_ROCKETS、
FLAG_SYS_CAN_LINK_WITH_RS、FLAG_HIDE_CERULEAN_CAVE_GUARD、FLAG_HIDE_LORELEI_
IN_HER_HOUSE均true；锦辉变量6；SAPPHIRE袋中0；roamer=SUICUNE，Lv50，
active=true，Route3，正常随机personality/IV/161HP。真实初始VAR_STARTER_MON=2
正确生成水君，未再误用starter_chosen前缀对应雷公。这不是联机功能验收。

补给前置town-seam-fixed本身报告fail/exit1（返仓快捷入口少一步普通地砖），
但已真实完成五岛护士恢复221HP及35/30/15/35PP、六岛商店购买6瓶全复药，
奖金22366→4366，源未变；其six_island_supplies阶段保存证据。实际通镇连接
是Meadow(0,12)，不是相邻地图墙后的(0,11)，首次过界失败已记录，按早前
真实前向连接落点修正。返仓从(26,21)向上踏入(26,20)箭头，不能从(26,22)
只按一次就断言已越过整条通道。

当前最新驱动支持--continue-to-network，补战在Gideon前完成、正常中心/
商店补给、正确箭头和海岸返程、原版剧情旗标/游走种类断言；同名阶段
按-02等后缀保存并记录文件SHA，防止补给/最终离仓覆盖证据。最新六岛
到网络全段single-Game实驱已启动：six-to-network-final-chain，源为最早
真实six_island检查点，不以多个分段通过替代这条最新连续报告。最终结果
仍待读报告。Python编译/diff检查通过；本轮未改Rust生产逻辑，因此不虚称
新跑全量app，仍引用此前实际2235/0/11；未提交/部署/覆盖原checkpoint集。

* 2026-10-10 游走神兽原版差异修正：CreateBoxMon先Random32（低16位、
  高16位）再两次Random各拆三项IV；InitRoamer含初始位置共5次抽取，
  不再先六次独立IV再倒序性格字。固定LCG向量seed12345678验证得到
  personality80a16e37、IV[6,3,22,0,30,0]、Route7、末state633e15dc。
  原版pokemon.c SetBoxMonData(MON_DATA_IVS)非BUGFIX分支仅读*data：
  遇敌重建为[HP,Attack&7,0,0,0,0]；保存的Roamer全30位IV保持完整，
  不在初始化或保存时截断。携带HP/状态/性格/逃跑测试保留。
  定向13项pass/0fail（recreation-roamer-native-ivs-tests.log）；新增
  celio_approach实存档续跑入口只复用原生交付，不置剧情旗标。
  新全量app、Web编译及真实交付场景正在运行，最终证据待追加。
  先前网络分段的种类/剧情证明有效，但其旧IV/RNG不作为本修正证明；
  原six-to-network-final-chain进程保持运行旧二进制，不混淆新旧版本。

* 新代码真实celio_approach交付场景pass/exit0，8.26秒/0战/0团灭，
  源SHA7020e711f97c06725b45e4d6cf086a804107db076a5a9f1cc687b2f2070166e9
  未变，源roamer=None。原版所有交付文本及最终旗标通过，新存档水君
  Lv50active、IV[29,25,9,17,0,19]、personality3905698865、174HP、Route23。
  截图已查看；此为新初始化实际场景证据，不是遭遇截断的现场验证。
  现场遇敌截断由携带状态回归覆盖。证据recreation-roamer-native-celio-scene。
  新Web wasm编译exit0；同场景构建Linux/audio/debug-server成功并运行。
  全量app仍运行，连续六岛链仍运行旧二进制；未虚称这两项通过。

* 2026-10-10 游走IV/RNG修正后的全量app实际exit0：2236pass/0fail/11ignored，
  242.64秒，recreation-roamer-native-full-app.log。后续新增视线优先级
  回归尚未计入这个结果。原版ProcessPlayerFieldInput先检测训练家，
  再ON_FRAME、步进事件、A/START/SELECT；当前检测在玩家移动之后。
  同帧START回归已复现错误抢开菜单；仓库坐标触发回归正在细化真实
  前置（第一干部已败），不将前置错误当作生产缺陷证明。

* 2026-10-10 仓库第二干部自动触发缺口已定位并修复：地图与triggers.json
  均有Admin2Trigger且runnable，但run_coord_script没有仓库分支，导致
  正常经过(22..24,11)不运行转身/变量1，旧驱动A补战掩盖了缺口。
  新回归真实路径从(24,12)持续上行，第一干部已败；修前变量仍0并
  走到(24,9)，修后单独接入坐标脚本已自动转身/视线挑战并停(24,11)。
  所以未声称脚本接入后仍存在同一逃走缺陷。另独立Route3同帧START
  抢开菜单已fail证明检测优先级问题；将视线检测移至菜单/SELECT/
  交互/移动之前、已开启UI/消息保留callback，视线相关22pass/0fail。
  原版field_control_avatar.c:209先视线再后续field输入；ON_FRAME与
  其他回调的全帧顺序仍待ROM专项验证，不以此单测宣称全部一致。
  驱动补给前移到(24,12)，(24,11)必须自动胜利/撤离，不再按A补漏。
  正从旧连续跑真实warehouse_resupplied存档用新二进制验自动触发；
  新全量app/Web也已开始，结果待读。旧six-to-network进程保留原代码。

* 新版自动干部真实分段native-auto-admin-zero-default实际pass/exit0，
  88.31秒/1战/0团灭，源SHA31335e0df7181b2e6ed80fa62722c2ca87608b3b56d7a2eca5848a0a6a53880a
  未变。从真返仓(26,19)步行(24,12)后只按上，不A接战，原版坐标转身、
  视线/战斗、离场对白及两个撤离旗标全部通过，末(24,11)，截图已查看。
  初次驱动fail因省略未置变量的saved_var=None，与原版VarGet默认0
  不同；已按默认0读取，不写变量，原失败报告保留。
  新全量app当前仅发现golden_traces_hold失败：第9帧旧尾部检测先于
  新帧首检测1帧，后续视线/步进/开战随之移1帧。保存改前两基准，
  逐条差异manifest记录138条不变、smoke逐字节不变；原版输入前检测
  与新增同帧START/仓库回归支持此有意顺序修正。更新sight基准后
  golden单项exit0；未降低diff字段或忽略失败。首全量最终结果待读。
  原版全帧ROM测量仍待完成，不用自生成基准冒充ROM一致性证明。

* 旧版本连续six-to-network-final-chain实际pass/exit0，1331.74秒、
  12战、0团灭、源未变。单Game贯通Six→点之穴盲文/盗宝→五岛门/迷宫
  →真实中心/六岛商店补给→第二干部/Gideon→返一岛/锦辉交付，
  全协议/阶段文件及SHA保留，最终图已查看。该版本第二干部仍A补战，
  游走RNG仍旧，不把此完整路线当作新原版触发/IV证明。最新
  recreation-sapphire-native-auto-final-chain已从同一真实Six源启动，
  含自动触发、触发前补给、修正游走初始化，最终报告仍待完成。

* 自动干部修复首全量实际exit101：2237pass/1fail/11ignored，189.67秒；
  唯一失败已定位旧sight golden，更新后单项通过。首报告保留，当前
  recreation-warehouse-native-full-app-final重新跑全量以检验完整结果，
  不将失败全量称为通过。Web新编译exit0；自动干部实驱Linux/audio/
  debug-server已新构建运行。未提交、部署或改共享存档/checkpoint。

* 最新原生自动干部连续链首次启动实际exit143，进程表确认驱动/server
  均已终止，日志仅构建完成，无阶段/最终report；不是观察超时，不计
  通过。SIGTERM来源未确定，保留termination-audit.json。确认终止后
  以独立native-auto-final-chain-retry输出目录重跑同一只读Six源。
  全量final复查进程仍活跃；均需后续读取实际终态。

* 2026-10-10 自动干部/视线优先级最终全量实际pass/exit0：2238pass/0fail/
  11ignored，200.08秒，recreation-warehouse-native-full-app-final.log。
  前一轮仅旧golden失败的报告继续保留，不能替换或混称通过。

* 主输入验收接入m35_sapphire（原表末m34_ruby）：调用已实驱的冰瀑洞、
  正常出口/船到Six、点之穴失窃、仓库夺回、返一岛/交付；新增五个
  sub-boundaries m35a_icefall/b_six/c_stolen/d_recovered/e_celio。54段plan
  连续性、边界顺序、注册函数及Python编译/diff检查通过。
  Sapphire驱动拆return_to_celio与celio_handover以让主流程真正恢复
  最后边界，不复制剧情/置旗标。回调闭包绑定当前主实例的边界hooks，
  避免__main__与被导入playthrough模块的全局hooks分裂。
  从只读真实Celio存档直接调用主m35(resume=m35e_celio)实际pass/exit0，
  7.67秒/0战/0团灭，源未变，最终m35_sapphire登记；保留协议及截图，
  recreation-main-m35-celio-resume。此只证明主函数最后节点恢复，
  不是CLI/完整Ruby→m35端到端验收。其它节点/CLI仍需实际跑通。
  最新native-auto-final-chain-retry继续真实Six→Network，不修改在跑进程。

* 主CLI m35e_celio→m35_sapphire实际pass/exit0，7.8秒/0战/0团灭，
  reproduction recreation-main-m35-celio-cli。当前主函数在__main__下
  导入helpers也正确完成原版交付并登记m35；真实源复制到独立私有set，
  provenance记录原SHA，CLI后逐文件核实源未改。新增--keep-protocol
  只保留成功协议，默认仍保持旧清理行为；本CLI协议实际保留。
  _checkpoint_argv也记录此开关以支持后续manifest复现。
  主CLI m34_ruby→m35b_six真实前半段已启动，--write-set仅私有assets
  set写新a/b档，不写用户/旧共享set，最终报告待读。主CLI整Ruby→m35
  尚未完成；不以注册/最后一段替代完整主流程证据。

* 主CLI Ruby→Six首轮实际fail/exit1，184.8秒/1战/0团灭；真实Icefall/HM07/
  科拿撤离已完成，失败在m35a捕获：icefall_leg事先g.save后重复保存
  字节相同，sub-boundary捕获错误当作no-op。旧报告/协议保留。
  修正capture_checkpoint：与前一个归档内容不同即可接受已有保存，
  milestone的内容必须变化检查保留；新增存档map/x/y与实时场景一致
  检查，避免旧坐标存档混入。孤立捕获guard三项pass：已保存新内容
  接受、错误实时位置拒绝、与先前归档不变且未写拒绝；这是捕获器
  单独探针，不是游戏剧情证明。真实主CLI重跑capture-fixed正在运行。

* 新network_operational→cerulean_return阶段只从真实新初始化交付档
  开始：原版护士/离岛/船驶Vermilion；真实vermilion_return落点
  VermilionCity(23,32)，与native src/seagallop.c sSeag完全匹配。
  sail修正关都目的地直接城市，不假设不存在的VermilionCity_Harbor。
  当前正常地下通道/Route5返华蓝还在走，洞口实进入尚未验收。
  证据recreation-network-to-cerulean，未直接warp或改旗标。

* 继续原版创建随机数审计发现另一未修缺口（不计完成）：
  start_wild_battle先取额外seed再六项独立IV、最后nature/PID，Random32
  高/低顺序也反；native GenerateWildMon先nature目标/PID拒绝采样，
  CreateBoxMon随后两次Random拆IV。scripted_event_mon虽已创建却又被
  该尾部nature/PID覆盖，原版CreateScriptedWildMon实例应保持其性格。
  已定位game.rs start_wild_battle/prepare_scripted_event_mon，原版
  pokemon.c CreateMonWithNature/CreateBoxMon、wild_encounter.c GenerateWildMon。
  UNOWN原版letter依已选slot，当前chamber helper另抽letter；需一并
  审计真实slot传递，不声称当前野生创建随机数已完整复刻。

* 原生网络交付后正常回关都/华蓝实际pass/exit0：147.65秒、0战、0团灭、
  源未变，network_operational_to_cerulean_return；One护士、原生Vermilion
  船、Route6/地下通道/Route5/CUT、华蓝中心均正常输入，末City(22,19)。
  从该真实cerulean_return继续Nugget Bridge/河道SURF/洞口真实通行
  实驱已开始：recreation-cerulean-cave-native-entry，待读最终结果。
  只以旗标或城市返程不证明洞内进入；不直接warp/改旗标。
  Ruby→Six capture-fixed已真实产生m35a_icefall档，SHA前缀aa729f1ff8eb，
  科拿真实位置(13,15)；最终Six节点及退出报告仍待完成。

* 主CLI Ruby→Six capture-fixed实际pass/exit0：262.3秒/1战/0团灭，
  正常科拿剧情/洞穴出口/原生船，m35a/b归档成功，末Six(11,23)。
  private初始m34/m35e源SHA仍相同；新b档SHA9fc83522fbc1与早前
  standalone真实Six源逐字节一致。manifest含--keep-protocol。证据
  recreation-main-m35-ruby-to-six-capture-fixed，原失败不覆盖。
  主CLI从该真b档→m35全后半段已启动，另私有chain-checkpoints set，
  不覆盖此前用于交付前CLI验证的m35e导入源；末报告待完成。

* 实际华蓝河道入洞首跑fail/exit1，57.79秒/源未变：正常走Route24/
  SURF南渡到City(16,0)，导航(1,13)无路。只读真实两档地图观察发现
  City(9..11,2)等角落水面变墙；原版CeruleanCity/map.bin实际0x1123
  水面、碰撞0。定位：tile_source复用仅限合法步行接缝的
  resolve_connection，排除了原版FillSouthConnection虚拟padding角落。
  SaveMapView→MoveMapViewToBackup随后将缺失/边框字覆盖入新地图，
  真实水面断开，不能用驱动绕行/warp掩盖。
  增加resolve_connection_view按原版Fill*Connection矩形（offset7，
  width+15/height+14，南/北/西7、东8）取图，后连接覆盖前连接；
  仅tile_source/视窗采用此span，walk接缝resolve_connection保持。
  新河道相机跨界回归先fail（0x471≠0x1123）后pass，包含负坐标
  view角落正确/合法步行仍拒绝/虚拟范围外拒绝的数据回归。
  app连接10pass、data连接5pass；新全量app/data/Web与同真City源
  corner-fixed实冲浪入洞正在运行，待读结果。旧两条Six长跑仍保留
  启动时旧二进制，不以其通过声称本地图衔接修正被验过。

* 2026-10-10 新自动干部蓝宝石连续链实际pass：1367.03秒、12战、0团灭，
  Six真实源SHA9fc83522fbc1未变；原生自动Admin2、Gideon、Celio及修正
  游走初始化均随正常输入完成。证据recreation-sapphire-native-auto-final-chain-retry。
  此进程早于地图角落修正，不能证明该修正。
* 华蓝角落修正后从同一真实City档正常SURF/洞口warp实际pass：59.19秒、
  0战、0团灭、源未变，终点CeruleanCave_1F(33,21)，截图已查看。
  证据recreation-cerulean-cave-corner-fixed；仅证明入洞，未证明超梦捕获。
  新全量data417pass/0fail、Web编译exit0；app日志最终2239pass/0fail/
  11ignored、228.39秒。wrapper handle7091返回143，保留该终态与成功
  测试日志，不混称wrapper exit0。
* 主CLI Six→m35长跑handle17531实际SIGTERM/exit143，无最终report；
  系统进程表确认驱动/server已终止，途中记录c失窃及warehouse maze40。
  原因未知，保留原日志/协议/私有checkpoint，不计通过。

* 2026-10-10 野生创建随机数新修正：普通GenerateWildMon先Random()%25目标
  nature，随后Random32低16/高16拒绝采样PID，最后两个Random拆六项IV；
  不再额外抽seed和六次独立IV。Battle本地随机流仍独立，改用已生成PID
  初始化以避免虚增field创建draw；统一field/battle流仍未验收，不能称
  整体RNG逐帧与ROM一致。Tanoby UNOWN槽位传递仍待修，暂保留旧分支。
* CreateEnemyEventMon入战保持完整预创建mon，不再覆盖PID/OT/招式或抽
  nature。setwildbattle对照scrcmd.c/script_pokemon_util.c改为命令当场
  CreateMon（非targeted PID、player OT、2个packed IV word、可选held item），
  dowildbattle只使用该实例；CreateEventMon另设置fateful标记。
  新测试先实际2fail（PID对不上及事件PID被覆盖），修正后3pass：
  普通固定向量PID1644bec8/IV[26,3,15,29,20,16]/107draw/statec29d1e4a，
  已创建event零draw保持所有数据，实际PowerPlant脚本setwildbattle
  4draw/PID80a16e37/IV[6,3,22,0,30,0]且入战不再创建。
  证据recreation-wild-creation-before/after/scripted.log；新全量app/Web
  仍在运行。此前失败路径编辑命令因cwd错误未写文件，后绝对路径编辑
  及新编译回归已确认真实生效，不能使用误跑旧代码结果。
* 中断主CLI确认terminal后，仅复制真m35b到独立wild-fixed私有set重跑
  Six→m35；原始档及旧失败协议不覆盖。证据recreation-main-m35-wild-fixed-cli，
  新进程仍活跃，最终report待收。没有部署/提交。

* 野生创建修正首全量实际exit101：2240pass/2fail/11ignored，189.63秒；
  golden通过，两个失败为玩家招式音效观测测试，日志只见先手敌方动画。
  原低等级音效fixture未保证玩家先手且仅idle400帧，新生成stats/PID
  改变回合顺序。改为自然创建L50 CHARMANDER，并显式断言玩家speed
  大于新生成敌方；未改生产回合/动画/随机数规则，所有音效断言保留。
  两项定向实际pass/exit0，recreation-wild-creation-audio-fixtures.log。
  新最终全量recreation-wild-creation-full-app-final在跑，首失败报告保留。
  Web本轮编译已实际exit0、4.65秒，recreation-wild-creation-web.log。

* 2026-10-10 普通野生创建修正最终全量实际exit0：2242pass/0fail/11ignored，
  190.14秒，recreation-wild-creation-full-app-final.log；原音效fixture
  失败日志保留。本结果早于UNOWN/固定等级draw新修正。
* UNOWN原版GenerateWildMon读取已选择land槽位的sUnownLetterSlots，
  原复刻另均匀抽槽位，导致Monean?与Viapois!从原1%偏成1/12；新增
  roll_with_slot保留槽位，经pending_encounter_slot贯穿intro，正常land
  与Sweet Scent携带（Sweet Scent自身rate规则仍未在此修正）。
  Unown拒绝采样保留原版high word先、low word后，与普通Random32区别；
  PID生成后再两个packed IV word，无额外seed/六个IV/第二个slot draw。
  ChooseWildMonLevel按原版始终Random，包括min==max；陆地/水面/钓鱼/
  碎岩共用roll_level并处理反向min/max。
* 新稀有slot回归在真实导入地图的on_arrive+intro中先实际fail（形态A
  不等于?）；修正后app Unown五项pass、data全量418pass/0fail3.11秒，
  Web编译exit0/10秒。独立LCG向量seed2372：rate10/slotroll99/slot11，
  PID18951ecb、IV[31,18,3,28,16,26]、137draw、state6a1cc99c。此为
  runtime单测及原版算法独立重放，不替代ROM逐帧或连续七岛实驱证明。
  首测试编译因方法/Direction命名错误失败，保留before.log；真正修正前
  失败证据为before-compiled.log。新全量app recreation-unown-slot-full-app
  待收。debug/test手工注入无槽位UNOWN默认slot0，实际land携带原槽位。
* 新增真实cave entry→Mewtwo捕获端点：原存档已获得Silph MASTER_BALL1，
  未添球/添mon/warp或改剧情flag；迷宫与原版静态脚本均正常输入。
  recreation-cerulean-cave-mewtwo-native在跑，未计通过。原Seven长跑
  recreation-main-m35-wild-fixed-cli仍活跃，启动时旧二进制，不用其结果
  证明新Unown/等级draw规则。未提交/部署/改原始存档。

* Unown/固定等级draw新全量实际pass/exit0：2243pass/0fail/11ignored，
  199.39秒，recreation-unown-slot-full-app.log；Web10秒/data418pass均已
  接收终态。没有放宽golden检查，真实field slot11单测已通过。
* Mewtwo洞窟首实驱实际fail/exit1：40.87秒/1战/0团灭/源未变，已正常
  SURF并到2F(33,4)，失败为驱动指定楼梯南邻(5,7)实际墙；不能称游戏
  通行错误。原报告及2F图已查看/保留。新增ladder从实时网格/BFS/
  elevation与NPC占位选原生楼梯可达邻格，用真实SURF/方向输入进warp；
  同一只读entry源重跑ladder-fixed在跑，终态待收，不改原存档。

* Mewtwo ladder-fixed第二实驱实际fail/exit1：21.6秒/0战/0团灭/源未变；
  原2F东入口warp0是独立分区，指定西warp5没有BFS通路。保留失败。
  首路由观察误用g.grid(map_name)：helper忽略该参数，三个文件实际均1F，
  不作2F/B1F证据。另从真实2F checkpoint只读观察，assert map==2F，
  实际2F仅warp4(23,10)↔warp5(5,6)可通、68步；1F入口区域可达warp6
  (24,11)，其原版dest_warp4。改走1F24,11→2F23,10→5,6→1F2,4→
  B1F，route-fixed重跑在跑。此修正是驱动路线，不改游戏地图。

* route-fixed当前真实抵达2F(23,10)、1F西侧(2,4)、B1F(5,7)，并正常走
  地下层遇敌/战斗；末只读协议观察B1F(29,6)与MAGNETON55战斗，尚未
  超梦接近/捕获终态。两源SHA再次核实未变。主CLI仍活跃，已正常
  六岛购买补给后返回仓库捷径(26,19)，完整末report待收。
* 后续已确认另一未修差异：native wild_encounters.json water_mons/
  rock_smash_mons encounter_rates均[60,30,5,4,1]，ChooseWildMonIndex_WaterRock
  Random()%100按累计阈值；当前roll_water/roll_rock_smash均匀next(len)
  选槽（5槽各20%）。固定等级draw已修，不代表水面/碎岩槽概率已修。
  场景/战斗独立RNG流、Sweet Scent rate等仍待完整对照。

* 2026-10-10 主CLI m35b_six→m35_sapphire actualpass/exit0：1292.7秒、
  11战、0团灭，recreation-main-m35-wild-fixed-cli/first-clear-report.json。
  同一个Game正常走失窃、原生自动干部/仓库/补给/夺回/返一岛/Celio；
  c/d/e及最终m35均真实capture完成，协议成功保留。源与私有b导入SHA
  均不变。检查最终FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE/HIDE_FIVE_ISLAND_ROCKETS/
  HIDE_CERULEAN_CAVE_GUARD/SYS_CAN_LINK_WITH_RS全部true、SAPPHIRE0、Celio6，
  真实defeated_trainers含TEAM_ROCKET_ADMIN、TEAM_ROCKET_ADMIN_2、SCIENTIST_GIDEON。
  SUICUNE50active、PID1515527907、IV[17,29,17,27,29,8]、Route11，最终
  SHAa2bf51ca7ce97c189fb52449a5f70e27d3ba86a3d2e5c43322e9a5d22e574b1f。
  这与之前主CLI Ruby→Six通过组成两段边界恢复证据，仍不是同一Game
  全Ruby→交付或全游戏首通。进程早于Unown/固定等级/水面概率新修，
  不用其结果声称后续生成修正验收。
* 水面/碎岩槽概率新修：converter从原版wild_encounters.json导入两组
  [60,30,5,4,1]元数据；运行时各自读权重、Random()%100累计选槽，陆地
  复用同一weighted_slot但既有land权重不变。真正调用extract_wild_encounters
  输出到隔离目录，逐值比较124个maps及所有旧top-level keys完全相同，
  主资产仅增加两个元数据字段；证据recreation-water-rock-slot-extraction。
  新两向量先actual2fail（Golduck44/Graveler44而非Psyduck34/Geodude34），
  改后data全量421pass/0fail3.18秒，含100roll精确计数和阈值边界。
  seed205原算法rate23/slotroll31/slot0/level34，3draw/state2427e0eb。
  Web新编译exit0/12.20秒。新app全量recreation-water-rock-slots-full-app
  在跑；超梦route-fixed仍使用启动时旧二进制、不重启、不作新水面规则证明。

* 水面/碎岩权重新app全量actualpass/exit0：2243pass/0fail/11ignored，
  190.12秒，recreation-water-rock-slots-full-app.log。Data421pass及Web
  编译通过均已收终态，golden未放宽。新二进制从真实m35最终档只读
  开场观察/capture Celio交付后画面，截图已查看，源SHA保持不变；
  recreation-main-m35-final-observe只证明保存后的场景恢复/画面，不
  冒充新二进制重跑整七岛剧情。超梦实驱仍活跃，最新B1F(33,20)
  遇Kadabra58，尚未捕获终态。

* 2026-10-10 超梦route-fixed实际fail/exit1：835.98秒/19战/1团灭、源未变，
  已正常走到B1F，但无Repel的物理招式队伍在地下层连续野生战后团灭，
  未触发超梦。原报告/协议及阶段存档保留，不计捕获通过。
  新驱动以同一entry源先正常出洞/护士恢复PP/商店购买Repel再入洞。
  resupplied第一回返城fail/exit1，2.61秒/0战/0团灭：洞口河岸不能在
  City单地图内走至中心。改反向SURF到City16,0→原生北连接Route24→
  8,15上岸→桥南连接City→护士/商店，river-fixed新跑正在运行。
* SweetScentWildEncounter对照原版wild_encounter.c:464-505：有效header/
  land-water属性先TryStartRoamerEncounter，再TryGenerateWildMon flags0，
  无步行rate/entering/Repel测试，也无has_surf party门槛。新增generate_land/
  generate_water只消费槽位、等级；步行roll继续自己做原有rate后调用。
  先actualfail（Route1 seed0遭遇失败），修正后native_sweet_scent3pass：
  草地/水面必遇且无驱虫挡、无表0draw；游走优先成功只1draw且pending
  species/level为真实RAIKOU50；Tanoby稀有slot11经该入口保持为?形态。
  seed0两draw/stateac2115d3：Route1Rattata3、水面Psyduck40；roamer seed2
  一draw/stateeaf82b9a。首/后/roamer/slot四份日志保留。全量app/data/Web
  已启动，末报告待收。这里只修遭遇逻辑，Sweet Scent原版场景动画/
  fade/delay仍未在此项验收；全局field/battle随机流仍待完整对照。

* 新Sweet Scent Data全量actualexit0：421pass/0fail3.31秒；Webactualexit0
  11.01秒。App首次全量及Mewtwo resupply-river-fixed同时收到SIGTERM/
  exit143，进程表确认均终止、没有最终report/完整test结果；来源未知，
  不是观察超时，不计通过，分别保存termination-audit。
  原驱动最后只读协议实际City(23,9)，已逆向北连接Route24再上岸过桥
  回City，末日志提Route2412,18避视线重规划后fallback正常继续；未到
  护士/商店checkpoint。确认terminal后另retry输出重跑同一只读entry；
  App完整重跑另log。没有源存档/原checkpoint修改或失败覆盖。

* 2026-10-10 Sweet Scent app全量重跑实际exit0：2246pass/0fail/11ignored，212.08秒，
  assets/recreation-sweet-scent-full-app-retry.log；与Data421pass、Web编译exit0
  合并接受。首次SIGTERM记录仍保留，不覆盖、不计通过。
  超梦resupply-river-retry实际护士/商店checkpoint：Charizard80 HP221/221、
  PP35/30/15/35；money6126→1926、REPEL12，正常购买12×350，
  既有MASTER_BALL仍保留。已正常重新入洞并经2F/西侧1F到B1F；
  handle41254当前poll确认live，捕获终态待收，尚不计超梦通过。

* 超梦resupply-river-retry实际pass/exit0：521.11秒/3战/0团灭，
  report.source_unchanged=true。原生正常出洞返城、护士补PP、实际买12Repel，
  再进洞1F24,11→2F23,10→2F5,6→1F2,4→1F1,7→B1F5,7，
  B1F7,13对话触发原静态MEWTWO70，既有Silph MASTER_BALL消耗后进入PC；
  FOUGHT_MEWTWO=true、末REPEL8，源SHA2f351114…未变。最终档
  mewtwo_caught SHA92184aea27dc40e4357df432d08aacd7aab4b2efacbce4f88a31e0275f62bae0，
  PID3792669267、IV[9,29,21,27,2,24]、HP234，招式SWIFT/RECOVER/SAFEGUARD/PSYCHIC。
  approach/caught截图均查看，caught仍有原作没有的Mewtwo disintegrated HUD
  notice，列为实测发现待修，不宣称画面完全一致。此前fail/团灭/SIGTERM记录
  保留。此证据是洞口真实存档段落，不是从新游戏或从Celio一条完整连续证明。
* 主驱动新增m36_mewtwo及m36a_cerulean/m36b_cave两个边界：正常船/道路回城、
  原生Surf洞口、三层阶梯及大师球捕获；注册/order/segment/resume导入验证通过。
  首次检查误用partial_leg单参把from当until导致检查assert失败，改为实际
  二参调用并验证resume_boundary后通过；游戏段落实跑尚待启动，不以注册代替验收。

* 超梦实测截图发现并修正原作没有的HUD提示：原版CeruleanCave_B1F捕获分支
  setflag FOUGHT_MEWTWO/release/end，无disintegrated文本。新增真实开战/背包
  MASTER_BALL/捕获/回野外测试，修前实际fail（notice为invented文本），
  修后mewtwo两测试pass0.87秒；球消耗、70级个体入队、旗标及对象撤除均验。
  notice-before/after日志保留；完整app/Web检查已启动。
  m36主CLI已用真实m35最终档SHAa2bf51ca…复制到私有checkpoint集启动
  m35_sapphire→m36_mewtwo单Game正常输入验收，保留协议、边界及最终档；
  不修改原m35源档或scripts/playthrough-checkpoints，终态待收。
* 原版StandardWildEncounter审计定位另一个待修差异：步行land/water均
  rate成功后先TryStartRoamerEncounter，成功则以roamer level检查Repel，
  不生成普通槽位/等级。现on_arrive先生成普通Mon并以普通level检查Repel
  再试roamer，抽数与Repel选择均偏离；此次仅记录，尚未修正或验收。

* m36主CLI首跑实际exit1：Game构造三次native启动均已exit1，
  相对assets/.../play.json在native ROOT cwd下不存在，未开始剧情、无final
  report。startup-failure-audit.json保留，原m35与私有复制档字节一致。
  主CLI现将checkpoint和output在启动Game前resolve，避免save/trace路径跨cwd
  错配；path-fixed-cli仍用相对CLI参数实际已正常加载，handle47546 poll确认
  live。此修正为驱动路径，不是游戏剧情故障；最终连续段报告仍待收。
  Mewtwo notice修后Web check实际exit0/2.74秒；app全量handle80922仍live。

* Mewtwo notice修后app完整实际pass/exit0：2247pass/0fail/11ignored，
  188.66秒，assets/recreation-mewtwo-notice-full-app.log；Webcheck实际exit0
  已收，git diff --check通过。m36 path-fixed主CLI handle47546再次poll确认
  live，道路寻路遇Route24NPC视线约束后正常fallback继续；没有终态，不计
  Celio→超梦连续段通过。超梦洞口捕获另capture-acceptance.json以实际源SHA、
  PC个体70、大师球消耗及FOUGHT旗标核验接受，保留旧画面notice局限说明。

* 2026-10-10 普通步行游走神兽/驱虫/水面global-gate修正：原版
  StandardWildEncounter rate→TryStartRoamerEncounter→roamer level Repel；
  失败才生成普通slot/level。新test_step_rate分离gate/rate，on_arrive走
  roll_step_encounter保持该顺序；成功roamer pending写真实species/level且
  不抽普通槽。Repel共用原版first HP>0 && !egg，RockSmash同用。
  水面behavior不同也先global%100<60。新三runtime on_arrive测试修前
  before-gate-vector实际3fail（首版water seed1同样1draw失败不足区分，
  换独立有效seed236向量后复现），修后3pass/0.57秒。
  land seed1 rate95→roamer5144%4=0，仅2draw/state1418796c；water seed236
  rate22→roamer33840%4=0，仅2draw/state8430e6df。lead40可遇50，lead60
  阻挡并无普通fallback；水面entering seed236先global22后rate240失败。
  faint80/egg80后首有效2允许Pidgey3，3draw/state58f2fb6f。
  encounter rate modifiers/failure buff仍未实现，本次不宣称完整native随机
  时序。完整app/data/Web检查已启动；m36主CLI仍启动前二进制、不重启，
  其正常回城/洞口两边界已实际capture，不作为本项新规则证明。

* 新步行修正Data全量实际exit0：421pass/0fail3.21秒，Webcheck实际exit0
  11.61秒。App handle93237仍live，m36主CLI handle47546仍live。
  进一步原版wild_encounter.c审计明确本项向量的界限：DoWildEncounterRateDiceRoll
  使用独立WildEncounterRandom（ISO_RANDOMIZE2），不是全局Random；new_game.c
  以Random()一次seed。TryStandardWildEncounter还含HandleWildEncounterCooldown
  （初始步数/5%突破）、骑车80%、白/黑笛、Cleanse Tag、Stench/Illuminate及
  无Repel失败buff。现table base-rate仍用EncounterRng，未完整对齐这些。
  前条seed/state是当前port随机流下隔离的原版顺序回归证据，不是原版整个
  TryStandardWildEncounter或ROM帧级随机流证明。后续需完整实现/实测此差异，
  不以本次三项绿色覆盖更宽范围。

* 后续遇敌率实现的原版入口已明确：include/random.h ISO_RANDOMIZE2=
  RAND_MULT*state+12345（与全局Random加0x6073不同），SeedWildEncounterRng
  在ResetMenuAndMonGlobals由Random()播16bit种；RestartWildEncounterImmunitySteps
  调用ResetEncounterRateModifiers清buff/steps。这些尚未实装，此记录为下一
  项依据。m36主CLI正常返城实际购买Repel后再入洞，已在2F；重访m36b
  checkpoint保留第一次合法边界，不覆盖。同一进程继续，没有重启。

* 新步行规则app全量实际pass/exit0：2250pass/0fail/11ignored，202.23秒，
  assets/recreation-step-roamer-full-app.log。Data421pass、Webcheck exit0均
  已收终态，git diff --check通过，没有放宽golden。m36主CLI handle47546
  再次poll确认live，最新B1F27,17补Repel，尚未连续捕获终态；不计主段通过。

* 2026-10-10 主CLI m35_sapphire→m36_mewtwo同一Game实际pass/exit0：
  723.0秒/4战/0团灭。正常Celio终档→船/道路→City→Surf入洞→普通
  出洞护士/商店补给→再入洞三层→原静态MEWTWO70→既有大师球捕获。
  m36最终SHA89960a0d3737843035fd9a47a41cb72217271a25ba884442b71f82a2eb919e90；
  实际PC保留70级超梦、MASTER_BALL无、FOUGHT_MEWTWO真；原m35终档及
  私有起跑档均SHAa2bf51ca…不变。完整报告/协议与m36a/b/final保存。
  已用后续二进制只读恢复最终场景并查看caught.png，超梦对象撤除、无
  invented notice，source unchanged。恢复画面只证明恢复，不冒充新二进制
  全剧情重跑。m36实驱启动前版本，不证明后续roamer顺序/独立rate新改动；
  仍不是从新游戏全first-clear，也没有完成全部活动剧情。
* 新encounters/rate.rs实现WildEncounterState：独立ISO_RANDOMIZE2(+12345)、
  fixed-point冷却/突破率、骑车80%→buff→白黑笛→CleanseTag→特性→1600cap，
  失败无Repel wrapping u16累积/有Repel清零，reset仅buff/steps不reseed，
  缓存leading item/ability与原版相同。Data三个原版向量实际3pass：seed1
  首state41c67ea6/roll838失败、次967eb0e7/126成功；black/tag/Stench
  min32/break0、white/tag/Illuminate min2/break10；混合rate174、
  ignoreAbility348、buff wrap65530+21=15与cap。
  已接步行冷却/global gate/独立rate/roamer与普通Repel失败buff，碎岩
  independent rate(ignoreAbility)/普通slot，map/battle reset，新游戏入场
  播种一次，字段运行时不写save。旧native_step向量在新算法下fail记录
  保留；更新为分别核对两随机流的原版向量，新增冷却/失败/换图runtime
  测试，after app目标运行中；完整回归尚待启动，不宣称该机制已完全验收。

* 完整rate接入后的Data全量actualpass/exit0：424pass/0fail3.21秒；
  Webcheck actualexit0/34.48秒。App native_step四runtime目标actual4pass/
  0.57秒：冷却global/独立rate不串流、失败buff21、换图重置不reseeding、
  roamer以独立rate后仅global1draw、驱虫跳过faint/egg、水面global失败
  不消耗rate流。native_unown field向量改为独立rate0/global seed50
  首slot99/固定level/高word优先PID，独立Python重放得到PID9c4dbeef、
  IV[19,6,10,0,25,21]、336globaldraw/state5720d8a3；完整app将再验该项。
  App全量handle63534仍live，尚无终态；不得借旧2250pass认定新rate全量通过。
  m36主段capture-acceptance.json亦已归档真实起跑SHA/PC70/球消耗/旗标，
  proof范围含旧版本说明，goal保持active。

* rate新全量App首跑实际fail/exit101：2248pass/3fail/11ignored198.27秒，
  full-app.log保留；currents与waterfall实际被中途野生战打断，rock_smash
  fixture仅改变global流无法再得到quiet。原版FieldGetPlayerInput(:99,143-149)
  用MetatileBehavior_IsForcedMovementTile禁止tookStep/checkStandard，
  metatile_behavior.c:266-276列0x40..48/50..53/13/23/54..57。
  现on_arrive在这些tile仍更新滑动方向/地块传送，但不执行普通遇敌及
  field步数/Repel/毒/蛋等计数，calm endpoint恢复正常；是运行时修正，
  不以屏蔽野生战的fixture绕过。原水流路径目标修后初次actualpass；
  加强其全局draw/独立rate/步骤不变断言后currents/waterfall/rock目标复查
  正在运行。rock fixture now seeded independent ISO stream，原有两种
  encounter/quiet及真实脚本/战斗断言保留。完整再回归待目标终态。

* rate后的forced-tile修正目标actualexit0：currents1pass0.59秒（含
  forced期间field步骤/global RNG/独立rate均无消耗加强断言），waterfall
  1pass0.29秒，rock_smash2pass0.60秒。原完整失败及前/后日志均保留。
  新完整app retry、Web forced-fixed已启动，终态待收；没有重复已通过且
  行为未变的Data424检查，未提交/部署，也未改原存档。

* forced-fixed Web check actualexit0/5.89秒，app全量retry handle44420
  与新rate真实m36b洞口→m36捕获实驱handle35576均poll确认live；不重启。
  新实驱取已通过连续主段的真实m36b原档，私有copy并write-set保存后续
  证据，原m36 checkpoint集不改。首次准备误读map_name（实际save为map）
  导致Python KeyError、随后CLI缺起跑档preflight失败/exit1、未启动游戏；
  两份失败输出保留，修key后另空输出source-fixed-cli实际启动新binary。
  这些不是剧情通过/游戏故障；真正新rate捕获终态仍待收。

* 独立rate+forced-field修正后完整app retry actualpass/exit0：2251pass/
  0fail/11ignored201.02秒，assets/recreation-encounter-rate-full-app-retry.log；
  新native Unown稀有slot field vector亦实际pass，全量forced/current/waterfall/
  rock保留原断言。Data424pass、Webforced-fixed exit0均收终态。新rate实际
  m36b实驱handle35576仍live/正常出洞SURF返城，源原档保护，capture终态
  待收。此处只接受上述覆盖，原版全部global RNG统一、NPC/trainer时序、
  所有活动剧情及新游戏完整first-clear仍未被这些检查证明完成。

* 新独立rate/forced-field版真实m36b→m36主CLI实际pass/exit0：513.8秒/
  4战/0团灭；原m36b source-audit外部源SHA核验未变（write-set私有边界
  会随再次入洞另capture更新，并非外部源）。MEWTWO70实际保留PC、
  MASTER_BALL消耗、FOUGHT真，最终SHAcce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  全部输入协议/报告保留；不是从新游戏first-clear或全部剧情证明。
* 黑白笛真实Bag USE修前actualfail：WHITE_FLUTE active=false，日志
  recreation-encounter-flute-before.log。原item_use.c:582-613即时切换
  white/black mutually exclusive flags，不消费；Task ++data8>7才SE_GLASS_FLUTE
  并DisplayItemMessageInBag。Bag窗口原bag.c template5 (2,15)26x4。
  正在接该metadata fieldUseFunc路径（含无party也能使用），8frame task与
  既有Dialogue逐字/分页/结束PAUSE，正确Bag消息窗口；首次target待收。
  这里未实现item-use QuestLog记录（原FieldUseFunc首行会记录），仍列未验
  项，不宣称黑白笛的所有原作关联机制已完整完成。

* 黑白笛修正证据补记：首轮before/after的raw USE未重置ReadKeys，不能单独
  证明真实新按键进入使用处理。fresh-input与after-routing均实际fail/exit101，
  WHITE旗标仍false；根因既有classify_bag_use和StartMenu::item_needs_target
  两个入口都优先PARTY_MENU，而原metadata虽然为PARTY_MENU，其callback
  FieldUseFunc_BlackWhiteFlute直接运行Bag task，不打开party chooser。
  两个入口修正后actual目标pass/exit0/0.58秒，包含Black无party、互斥旗标、
  无消费、8frames音效、打印/分页/确认以及保存恢复rate504/168断言。
  环境可选截图首次因缺RenderConfig import编译失败（日志保留），补import
  后目标pass/0.68秒并生成4张真实FrameBuffer图。视检发现第一段实际换行
  被GameText当空白合并，改为原\n控制码，并加精确两行断言；该最新修正
  尚待capture及完整回归终态，不借先前green认定最新代码通过。
  新rate m36b→m36的capture-acceptance.json已补归档并再次直接核验报告pass、
  外部原档SHA、PC MEWTWO70、MASTER_BALL消耗和FOUGHT旗标。
  测试fixture物品/旗标仅证明笛子机制，不算剧情实驱；QuestLog used-item
  关联仍未实现，目标保持active，未提交/发布。

* 黑白笛换行修正后目标actualexit0：1pass/0fail/1.45秒，日志
  recreation-encounter-flute-line-fixed-frames.log。4张可选实际FrameBuffer图
  已生成，White/Black used首段复视确认两行与箭头，effect页确认lured/
  repelled；acceptance.json记录SHA与窄范围，不宣称ROM逐帧/逐像素匹配。
  最新Web actualexit0/2.86秒（line-fixed-web.log）；新完整App
  line-fixed-full-app.log handle66080已确认live，终态待收。
  先前full-app handle82941为换行修正前binary，单独保留，不等同最新验证。

* 黑白笛最新换行修正版本完整App终态actualpass/exit0：2252pass/0fail/
  11ignored226.12秒，assets/recreation-encounter-flute-line-fixed-full-app.log；
  Web最新2.86秒exit0，目标1pass及4张消息图均已收。修正前full亦2252pass/
  254.33秒，日志独立保留。acceptance.json记录最新完整测试和Web终态。
  接受本次Bag路由/互斥旗标/无消费/8frame音效/逐字分页/正确换行/保存后
  遇敌倍率修复；仍不接受QL_EVENT_USED_ITEM记录、ROM逐帧画面一致性或
  完整剧情验收。本次无需重复未修改Data层424项，未提交/部署；goal active。

* QuestLog缺口复核：当前game.rs没有SceneBank/ActionRecorder运行时所有者，
  相关special仍为空实现，SaveState亦无QuestLog场景保存字段；现有data/app
  组件及ROM格式测试不等于游戏已接入。黑白笛的USED_ITEM必须随完整
  场景记录/存档/回放接入推进，不能以单独追加摘要代替原版回忆功能。
* Sweet Scent运行时补齐中：原fldeff_sweetscent.c展示所选mon，再SE、
  排除玩家OAM palette的RGB(31,0,0) fade(delay4,0→8)，淡入结束后
  data0计数64，下一task call才roll；失败8→0再原EventScript_FailSweetScent。
  新Effect运行该时序，party→ShowMonAfter回调→SweetScent overlay；原失败
  script已按extract_object_scripts engine roots编译，只追加对应engine条目，
  无HUD替代消息。消息本来就在text/lines.json。
  原ObjectEventGraphicsInfo的152个paletteSlot已提取独立asset，可再生工具
  extract_object_palette_slots.py --check actualexit0。BG逐像素按fade BGbank，
  OBJ分层按OBJbank混色并保留原sprite/顶层遮挡，palette0排除，Surf blob
  单独仍染色。未用整屏滤镜后重画玩家的遮挡近似。
  native_sweet_scent目标actual5pass/exit0/0.44秒：原slot/roamer/rate绕过向量
  仍成立；新真实party输入证明展示/淡入/64计数前无RNG或field步骤消耗、
  输入锁定、玩家palette保色、进入战斗清除field视觉；失败还原后原script
  与原文。party其他fieldmove回归1pass/exit0/1.33秒。
  三张实际FrameBuffer normal/sweet-scent/failure已视检，源对齐而非ROM
  逐帧像素证据；全量App/Data/Web正运行，终态待收，不借前轮green。

* Sweet Scent代码复查补齐第二入口：run_field_effect原FLDEFF_SWEET_SCENT
  只start_show_mon(None)，没有遇敌任务回调；现party和field-effect入口共用
  该函数并指定ShowMonAfter::SweetScent。原失败ScriptContext_SetupScript
  替换旧context，现同样清旧run再执行原失败root。新增第2只ODDISH实际
  field-effect args1显示/回调/失败script测试；共享版本native目标6pass/
  exit0/0.97秒，源脚本与原文本真实存在，不用硬编码HUD句子替代。
  OBJ混色layer优化为一次draw复用透明buffer，不为每个sprite重分配，
  保持原composite次序。该最新版本完整App handle88547/共享Web95041
  正在跑；先前完整App56155为共享入口修正前binary，不能替代最新终态。
  Data424pass/0fail/6.94秒、前Web9.83秒均实际exit0；Data后未改变。
  证据acceptance.json区分源级/绘制验证与仍待ROM逐帧/天气palette验证。

* Sweet Scent共享入口/复用OBJ layer的最终完整App actualpass/exit0：
  2255pass/0fail/11ignored215.52秒，recreation-sweet-scent-shared-full-app.log。
  native6目标、party其他fieldmove回归、Data424pass/6.94秒和共享Web
  exit0/16.25秒均有终态。完整新binary的3张图SHA与已视检图逐一相同，
  acceptance.json收录最终检查结果；原失败engine root与临时native提取
  输出再次语义比对一致，palette slots工具 --check亦再验证152条。
  接受所选mon展示、声效、BG/OBJ独立淡入/回退、玩家palette排除与遮挡、
  64计数后遇敌、原室内失败脚本及两入口修复。未以此认定天气palette
  备份或ROM逐帧一致已完成，QuestLog运行时、新游戏连续完整first-clear、
  所有活动剧情验收仍待补。未提交/部署，目标保持active。

* QuestLog原生保存基础推进：USED_ITEM三u16 payload（black42/white43、NULL
  species/paramffff）及ScriptWriter RecordEventHeader合并逻辑；同id/actionIdx
  共享header，最多5payload，第6次移除最早，移位前仍按原版额外payload大小
  检查room，不能把满256字节时的第6次移位当作免费成功。失败pointer sticky。
  SavedScenes保存排序后的4×0x668原生字节，serde严格校验长度，不把事件
  改存摘要；Game持有SceneBank，to_save/load_save接该字段，空历史省略字段
  兼容旧JSON；普通Continue不恢复历史场景到当前游戏，新游戏在原
  ResetMenuAndMonGlobals初始化点清历史。
  Data QuestLog目标23pass/exit0；首App目标编译fail为原测试完整SaveState
  literal少新字段，补None后真实1pass/exit0/0.31秒；新游戏原流程加强
  历史清除断言1pass/exit0/0.45秒，失败日志保留。
  原ROM pallet_scene fixture注入是单元验证，7段保留最新4段、历史flags/
  objects/raw字节与used-item command可往返；不是实际Bag使用已产生
  QuestLog事件。运行时scene捕获/动作记录/事件发射/active录制Save cut/
  用户可见回放仍待接，不能据此认定黑白笛回忆关联或整个QuestLog完成。
  full Data36192/Web11978/App13249已实际启动，终态待收；goal active。

* QuestLog保存基础：full Data actual427pass/0fail/exit0/3.17秒，Web actual
  exit0/15.41秒。Linux实驱handle30516 actualexit0：原m36 final档保护SHA
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5未变；
  私有copy导入既有retail Pallet回忆fixture并通过原core Save命令实际落盘，
  完整6560个history字节保留，当前CeruleanCave_B1F与live flags/PC boxes
  均未被历史Pallet(3,0)覆盖。日志/trace/acceptance归档，Game finally close。
  这是导入历史的实际保存接口验证，不是自然游玩生成scene、实际黑白笛
  事件发射或用户可见原版回放证明。App完整13249仍live，终态待收。

* QuestLog保存基础最终完整App actualpass/exit0：2256pass/0fail/
  11ignored192.52秒，recreation-quest-log-persistence-full-app.log。
  Data427pass、Webexit0、Linux实际保存及目标检查均已收终态，综合
  acceptance.json归档。接受事件编码/原重复与溢出行为、原生history
  数据结构/排序/存档往返/旧档兼容/新游戏清除基础；未接受scene运行时
  捕获、自然事件发射、活跃录制Save cut、完整回放/所有剧情完成。
  当前字段不自动伪造新回忆事件，QuestLog余下接口继续推进；未提交/部署。

* QuestLog实时采集前置的模板所有者接入：BPRE rev0 SHA1校验后，从ROM
  gMapGroups/header/events提取425张地图1648条完整24字节原始ObjectEventTemplate，
  对照decomp逐条核验正常/clone记录全部非script字段，并核验script空值/ROM范围；
  另保存Continue原LoadSaveblockObjEventScripts读取的64个script words（含count后）。
  可再生extract_object_template_headers.py --check actualexit0，assets新增
  object_template_headers.json/object_movement_types.json；未重索引CodeGraph。
  Game现在持有64槽原生ObjectTemplates；普通入口仅覆盖header count前缀、保留
  原版尾槽，clone按目标raw模板复制并覆写身份/坐标/union重叠字段；真实脚本
  坐标/移动类型写入bank，SaveState完整1536字节兼容旧档，Continue只刷新script
  words，NPC重建读bank坐标和movement（不只依赖符号化override），压缩QuestLog
  templates直接读取实际bank。未知/合成地图不伪造header。
  初次定向Data失败为测试误认clone目标localId=1，ROM/decomp实际是7，按原数据
  修正断言后5pass；初次App命令因测试尚未写入而0匹配，未当验收。实际新目标
  首fail为测试误认重入Pallet后SignLady保留header(3,10)，真实OnTransition写
  (5,15)/FACE_UP，修正期望后actual1pass/0.45秒。失败/0匹配日志独立保留。
  初版完整App2257pass/0fail/11ignore194.11秒，Data428pass，Web19.34秒exit0；
  Linux真实m36档私有copy连续两次core Save/Continue验证1536字节非script字段
  保留/64script刷新、liveflags/PC不变、外部原档SHA不变，accepted scope单独归档。
  原版再战backup按当前map localId而非全局训练家表，先前推测native table排序
  是误解；运行时映射尚待后续scene owner接入。
* 模板脚本继续对齐：原ScrCmd_setobjectmovementtype只有SetObjEventTemplateMovementType，
  删除当前移植版立即改变liveNPC movement/facing的行为；编号0或超出当前map
  header count的写入也扫描完整64槽（含保留尾槽），VarGet u16到u8 truncation。
  新actual ScriptRun目标首fail揭示token_value把负数-10当0；现按native halfword
  解析signed literal后转换u16，再由坐标命令转s16。修正后actual1pass/0.31秒；
  原NewGameInitData ClearSav1清bank再载入无对象卧室，原intro完整测试加强尾槽
  清除断言。最终全量App22744/Data78894/Web4789及最新Linux70489已确认live，
  终态待收；此前测试不替代最新binary验收。
  当前仅模板bank/坐标与movement消费已接入；自然QuestLog场景捕获、全16对象
  live bitfields/高程/previous behavior、自然事件/动作/SaveCut/用户可见回放仍待接。
  clone完整运行时graphics/flag等字段消费、null-header script源读取的硬件行为
  仍未验收。未提交/部署，完整复刻目标active。

* 原生模板所有者/脚本修正最终完整App actualexit0：2258pass/0fail/11ignored
  198.81秒，recreation-native-templates-final-full-app.log。加强的intro/newgame、
  真实script write与raw bank/Save/Continue/respawn检查全部通过。最终Data
  428pass/0fail/6.33秒；Webexit0/15.76秒；最新Linux70489已actualexit0，最新
  binary在私有copy实际Continue/core Save保留1536字节及liveflags/PC，source
  SHA不变；初版2循环亦保留且验证64script words刷新。综合acceptance更新终态。
  接受本轮原生模板bank保存/切图/union/真实坐标movement写入与消费、0/尾槽
  查找、signed halfword解析及newgame清除修正。自然QuestLog场景及16对象完整
  live flags/高程等采集、事件/动作/SaveCut/回放仍未接入；clone graphics/flag
  完整消费与null-source硬件读仍未验收。未提交/部署，完整复刻goal active。

* QuestLog现场对象前置继续推进：对照原InitObjectEventStateFromTemplate确认clone
  在加载存档模板时先混合union，生成live对象时又从目标原始header读取normal
  字段/脚本/身份；不能把保存clone的targetLocalId当高程、target map当trainer。
  ObjectTemplates::for_spawn按这个二次解引用返回原target模板，只有坐标取当前
  保存的clone包装模板；wrapper movement override在live生成时被原版丢弃。
  Data原ROM headers驱动目标1pass/0.01秒，覆盖9个clone全部能解引用、原身份/
  script/nonmixed union/坐标以及clone movement override语义。
  Game spawn使用registry的目标事件绑定脚本/台词/item/flag符号，用native字段
  消费图形/坐标/移动类型/range/trainer属性/flag，live object_map/localId属于
  目标而非wrapper；TemplateIsObstacleAndWithinView克隆cut/smash抑制条件接入。
  原gRangedMovementTypes81项/42TRUE提取为object_ranged_movement.json，工具
  --check actualexit0。原版fresh live对象对ranged的零range补1，模板自身不改；
  真实资产仅OakLab local2及Viridian local6有一轴零range，新Game目标验证后者
  raw0x20/live(1,2)，随后改变rawgfx/range/flag也真实作用于spawn。actual1pass/
  0.18秒。clone实际Game目标初1pass/0.45秒；新增Route4守卫真实A输入执行
  CeruleanCity原台词、hideflag作用于clone，最终native_clone2pass/0.48秒。
  Route21→Pallet实际连接检查目标localId2只有一个active对象，不重复生成。
  全量Data76527 actual429pass/0fail/6.53秒，Web29912 actualexit0/19.14秒。
  Linux51492 actualexit0：私有m36 copy明确构造Route21边界fixture（不是正常
  旅行或fresh-game first-clear），真实Continue/core Save的field_objects中
  clone为PalletTown local2/slot1/initial(13,-3)/range(6,2)/fat_man/wander，
  flags/PC保持，真正m36外部源SHA不变；acceptance与trace归档。
  完整App44079已确认live，终态待收。源级及真实引擎证据不等于ROM CPU帧/
  像素对照。自然QuestLog recording/actions/events/SaveCut/playback及16槽
  完整live bitfields/高程/previous behavior仍待接。另新确认动态gfx初始化
  SetObjectEventDynamicGraphicsId与后续GetGraphicsInfo是两个独立resolve阶段，
  当前移植vars-chain仍缺前阶段；已明确下一修正点，不宣称所有动态图形一致。
  未提交/部署，完整复刻goal active。

* clone全量App44079终态actualexit101：2260pass/1fail/11ignore192.21秒；唯一失败
  the_cut_tree_in_front_is_the_one_that_falls旧测试把Route2(6,85)的ViridianCity
  localId8克隆树当作普通树，teleport到旁边后要求仍active，违背原
  TemplateIsObstacleAndWithinView。实现不回退；测试保留3棵未砍普通树的
  实际respawn检查，另核对该clone身份/home/近处inactive且flag未set，修订
  目标actual1pass/0.29秒。失败日志保留；最新完整App正在运行。此次之后仅
  cfg(test)验收改变，运行时/Data/Web/Linux binary不变，已有终态证据仍有效。

* clone/runtime template字段消费最终完整App97461 actualexit0：2261pass/0fail/
  11ignored188.40秒，recreation-clone-spawn-final-full-app.log。Data429pass/
  6.53秒、Webexit0/19.14秒、Linux边界fixture实际Continue/Save及目标均已
  收终态，综合acceptance.json更新。接受9个clone原target解引用、map/localId
  身份/脚本/台词/flag/range/图形、真实A守卫对话、连接不重复生成、近处障碍
  clone抑制、普通模板字段消费及fresh ranged零范围补1的修正。此前唯一失败
  的旧砍树测试已按原函数修订，原fail记录保留。未据此认定ROM CPU逐帧/
  像素、所有动态图形或完整QuestLog/剧情first-clear完成。下一明确源码缺口
  为动态graphics两阶段resolve和全16对象live状态采集；goal active，未提交/部署。

* 动态graphics live身份所有者接入：原InitObjectEventStateFromTemplate调用
  SetObjectEventDynamicGraphicsId把VarGet结果截断u8存入ObjectEvent.graphicsId；
  创建sprite独立GetObjectEventGraphicsInfo再单次resolve并对非法>=152 fallback16。
  Npc新增graphics_id:Option<u8>，fresh对象两阶段执行，FieldObjectSnapshot保存
  live ID与当前sprite_name分离；Continue恢复ID后只执行sprite阶段，旧快照缺ID
  保留旧sheet并保留None，不从名字伪造历史nativeID。shadow graphics info使用
  liveID（legacy仍按sheet fallback）。pre-init edge obstacle判定检查raw模板
  gfx95/96，不能提前resolve VAR指向cut再触发原本不存在的边缘障碍flag。
  actual目标首次1pass/0.33秒；扩展stage2截断及raw obstacle判定后最终1pass/
  0.32秒：TPL240→VAR0(497)→live241→VAR1(23)→woman；改VAR0=55与VAR1=283
  后Continue保持241/drawfatman，真正fresh再读VAR0→55/scientist；链到VAR2
  不递归，legacy保持旧woman并None。Data原save对象兼容测试增强raw241往返/
  字段缺失保留旧sheet，未改为新dummy test。
  full Data58633 actual429pass/0fail/5.96秒；Web99917 actualexit0/15.09秒。
  Linux31217 actualexit0：私有m36 copy明确构造Pallet动态图形fixture，并实际
  Continue/FrameBuffer/core Save三阶段验证241woman/241fatman/55scientist。
  三张240×160 PNG均已视检，左侧NPC发生对应外观变化、scene保持，trace/
  保存文件/acceptance含SHA；liveflags/PC保留、外部真m36档SHA未变。这不是
  自然剧情或ROM CPU逐帧/像素证明。完整App77007已确认live，终态待收。
  此次仅补live graphics ID，现场对象完整flag/elevation/previous behavior等
  与自然QuestLog recording/actions/events/SaveCut/playback仍待接。未提交/部署，
  完整复刻goal active。

* 原生高程状态基础补齐：对照event_object_movement.c:8346-8441/8721-8774。
  当前/前格15阻止缓存写入，0保留previousElevation，fixedPriority只由
  ground callback包装处理，地图目标15与对象15的碰撞语义明确分开。
  3项新增测试覆盖65536状态组合/全字节保留、256碰撞组合、全部优先级表
  和0/15/fixedPriority序列。目标10pass；完整Data实际exit0：432pass/0fail/
  3.11秒，assets/recreation-object-elevation-data.log。仅状态层，Game现场
  高程owner、spawn/begin/finish调用、保存/Continue、遮挡及QuestLog仍待接。
  无ROM逐帧或全剧情完成声明；未提交/部署，完整复刻goal active。

* live graphics首轮完整App77007 actualexit101：2261pass/1fail/11ignored208.92秒。
  唯一失败field_shadow_small_object旧fixture只把receptionist的sprite_name改为
  item_ball，但对象live graphics ID仍为receptionist；此前借sheet名字代替
  NativeGetGraphicsInfo掩盖了状态不一致。对照ObjectEventSetGraphicsId原函数，
  fixture同时设置原ITEM_BALL ID，保持原16px height/+4影偏移/隐藏不结束而
  removal结束sprite-slot释放验收。修正目标actual1pass/0.30秒；失败完整log
  保留。之后只有cfg(test)fixture改动，Data/Web/实际Linux生产binary及已视检
  PNG代码不变；最终完整App已实际启动，终态待收。

* 动态graphics live ID最终完整App17387 actualexit0：2262pass/0fail/11ignored
  223.52秒，recreation-live-graphics-final-full-app.log。Data429pass/5.96秒、
  Webexit0/15.09秒、真实Linux三阶段FrameBuffer/Continue/core Save及目标均已
  收终态；三张已视检PNG、source原档SHA保护与raw241身份证据由综合acceptance
  收录。原阴影旧fixture不一致失败保留，更新fixture后原完整阴影验收通过。
  接受两阶段单次resolve/截断/非递归、liveID与sprite分离及保存、Continue
  不重初始化、legacy未知ID明确None、shadow按liveID、pre-init raw obstacle
  判定修正。没有据此认定完整liveObjectEvent或自然QuestLog/全剧情完成。
  flag/elevation/previous behavior等live状态与录制/回放仍待接；未提交/部署，
  完整复刻goal active。

* NPC现场高程接入实际移动/保存（仍非完整ObjectEvents owner）：Npc拥有可选
  FieldElevationSnapshot(current/previous/previous_coords/fixed_priority)。新对象
  从template高程初始化4bit字段；legacy缺字段保留None，非法nibble回退未知。
  普通AI拒绝与live currentElevation不匹配的目标格；普通步/脚本步/接近步与
  jump begin/halfway更新缓存。finish按原作UpdateMovementNormal/UpdateJumpAnim
  先ShiftStillObjectEventCoords，再执行ground elevation更新。Continue保留
  saved previousCoords，故步开始时15造成的缓存抑制和正常完成步后的更新
  区分开。快照优先读取object_movement_coords，修复far jump途中误存最终
  插值端点（应第一格，halfway才第二格）。fixedPriority缓存与保存保留，但
  movement set_fixed_priority动作及OAM/subsprite渲染接入仍待完成。
  最初目标exit101是fixture局部移动task未登记，快照读不到in-flight目的坐标；
  改用queue_script_movement/tick_movement_sprite_pass。后续核对原作发现
  finish前ShiftStill必须同步前一坐标，修正代码与测试预期，不以初版全绿
  代替source fidelity。原full10687虽2263pass/11ignored/238.41秒，但不作为
  最新代码验收。最终目标52859实际2pass/0fail/0.67秒，覆盖3→0→4→15→3的
  begin/finish区别、两次in-flight Save/Continue、live缓存AI碰撞、legacy未知；
  far jump begin/halfway/finish、第一格保存及Continue也验证。
  最终完整App87451实际exit0：2264pass/0fail/11ignored/195.84秒，
  assets/recreation-npc-elevation-full-app-current.log；Data47698实际exit0：
  432pass/0fail/8.18秒；Web13095实际exit0/34.06秒；Linux25988编译exit0/
  23.78秒（首次误写不存在的firered-cli包失败，已改用workspace firered-app）。
  Linux62385重新build debug-server(13.52秒)后实际Continue/core Save/FrameBuffer
  exit0：仅私有Pallet固定优先级高程fixture，saved current3,10，cache4/4、
  previous2,10/fixed true保留。PNG240x160已视检，原m36 SHA
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5未变；
  trace/private-save/acceptance在assets/recreation-npc-elevation-cli/。
  这不是自然旅程、ROM CPU逐帧或像素等价证明。玩家/摄像机缓存、方向/位置
  重置的完整callback接入、渲染高程优先级、全16槽原生flag/state以及自然
  QuestLog录制/事件/SaveCut/回放仍待完成。未提交/部署，完整复刻goal active。

* 摄像机高程现场接入：对照field_specials.c:318-323及
  SpawnSpecialObjectEventParameterized，camera出生template elevation=3（玩家
  InitPlayerAvatar使用0，二者不能混用）。CameraEventState与CameraObjectSnapshot
  增加可选高程cache/previousCoords/fixedPriority；legacy保持None，非法nibble
  回退未知。ground_spawn_pending是重建sprite的瞬态，出生和Continue均重新
  触发，不序列化。不可见camera也执行spawn地面高程回调；实际world更新条件
  纳入待出生camera，修正只在有movement/dust时运行sprite pass而漏掉静止
  camera的情况。普通camera walk begin/finish、Face的ShiftStill、jump begin/
  halfway/finish按native坐标更新缓存；共用halfway helper接入时去掉原camera
  分支重复递增，保证far jump第二格只前进一次。Continue保留高程和前格，
  active各map-local camera独立保存，仍不恢复旧held task/跟随状态。
  初compile filter multiple_camera实际0 tests，仅作为编译，不算回归；新目标
  使用实际queue/sprite task路径，出生检查改为idle_frames推进真实Game帧。
  最终目标69703实际exit0：1pass/0fail/0.78秒；覆盖出生3→map0/cache0,3、
  walk4、far jump中途15/保存第一格、Continue、半程仅shift一次、完成步3、
  legacy未知。初完整52498虽2265pass/11ignored/255.75秒，属于world出生调度
  修正前，不作为最新代码验收。最终App49356实际exit0：2265pass/0fail/
  11ignored/223.41秒，assets/recreation-camera-elevation-full-app-current.log。
  Data96370实际exit0：432pass/0fail/7.55秒；最新Web71171实际exit0/4.86秒。
  Linux22185重新build当前debug-server(34.32秒)后，实际Continue/core Save/
  capture exit0：私有Pallet fixedPriority camera fixture，slot3/current3,10、
  cache4/4/previous2,10/fixed true仍保存。240x160 PNG已视检，trace/save/
  acceptance在assets/recreation-camera-elevation-cli/，原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  仅source及显式fixture验证，没有自然剧情、ROM CPU逐帧或像素等价声明。
  玩家cached elevation、地图连接/方向位置重置的完整原生callback、OAM/
  subsprite高程渲染、全16槽flag/state以及自然QuestLog录制/事件/SaveCut/
  playback仍待完成；camera出生坐标来源也需与gSaveBlock1.pos继续审计。
  未提交/部署，完整复刻goal active。

* 玩家高程cache与连接前格接入：依据InitPlayerAvatar template elevation=0、
  ObjectEventUpdateElevation/IsElevationMismatchAt及UpdateObjectEventCoordsForCameraUpdate。
  Game与AuxiliaryObjectSnapshot保存可选player_elevation；新对象从0初始化、
  地面pass更新，Continue保留cache/previousCoords/fixedPriority，legacy缺字段
  保持None并明确沿用旧map-based碰撞fallback。实际player Collide使用live
  cached currentElevation；普通步begin/finish、脚本步、jump begin/halfway/
  finish保存更新。saved_player_position优先native movement_coords，修复
  far jump途中把最终lerp落点当currentCoord。连接同时平移玩家/NPC/camera
  的previousCoords，cache值不重初始化。FaceDirection专门ShiftStill而不
  立即更新高程，WalkInPlace/SetObjectEventDirection保留原语义；新测试证明
  Face后保存→Continue的地面spawn更新区别。
  摄像机出生来源审计：field_specials.c用gSaveBlock1.pos，而fieldmap.c
  CameraMove会随跟随镜头更新pos，不能把它直接改成固定player坐标。
  object_view_center已有逻辑来源依据，切换followed sprite后保留像素/格偏移
  的完整相机pos仍未证明，不能据此认定原生camera完整。
  初编辑计数断言及Collide逗号编译错误已修正并保留log；首次player目标在
  另一held movement尚登记时排第二个jump被正确拒绝，改为独立Game fixture。
  初完整20545 actualexit101：2266pass/1fail/11ignored/239.44秒；Face加入后
  18669 actualexit101：2266pass/1fail/11ignored/210.01秒。相同失败为旧多camera
  connection整体AuxiliaryObjectSnapshot往返，player cache0→Continue3。
  根因旧map范围外直接读边框值，漏掉原生虚拟grid的connected map padding。
  修正field_elevation_at复用SaveMapView的backup cell/tile_source/UNDEFINED
  规则，而非删改原往返断言；原失败目标84866 actual1pass/0.47秒，当前玩家
  目标actual1pass/0.61秒。连接三个owner前格平移目标actual1pass/0.17秒。
  最终完整App58198 actualexit0：2267pass/0fail/11ignored/189.66秒，
  assets/recreation-player-elevation-full-app-final.log；Data65132 actualexit0：
  432pass/0fail/3.21秒；最终Web9436 actualexit0/4.78秒。
  Linux62091重新build当前debug-server(21.57秒)后实际Continue/core Save/
  capture exit0：私有Pallet fixedPriority player fixture，pos8,10/cache4/4/
  previous7,10/fixed true保留，240x160 PNG已视检；trace/save/acceptance在
  assets/recreation-player-elevation-cli/。原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  不据此宣称自然通关或ROM CPU逐帧/像素等价。NPC/camera范围外高程还需统一
  virtual-grid读取；setobjectxy等reposition/完整callback时序、对象间兼容高程
  碰撞与previous占位、OAM/subsprite渲染、全16槽flag/state、自然QuestLog
  录制/actions/events/SaveCut/playback及全剧情连续验收仍待完成。
  未提交/部署，完整复刻goal active。

* 所有现场owner统一虚拟grid高程：virtual_grid_elevation复用SaveMapView读取规则，
  本图/已保存padding优先，再resolve_connection_view读取相邻地图，未定义格
  保持MAPGRID_UNDEFINED。Npc/CameraEventState全部ground更新调用，包括spawn/
  Continue、walk begin/finish、approach、jump begin/halfway/finish及普通NPC的
  elevation拒绝，都接同一map/events/registry读取路径；玩家也复用同一函数。
  对照fieldmap.c:347-356确认MAPGRID_UNDEFINED=0x03ff返回0，不是15；修正
  上轮helper注释，原mask结果本就为0，无需改变此运行语义。真正elevation15
  仍抑制两项cache写入。目标94978 actualexit0：2pass/0fail/0.47秒，验证
  Pallet北侧neighbor Route1 elevation3、saved15/undefined覆盖neighbor优先、
  undefined0、NPC/camera实际queued walk越出本图begin/finish/Save/Continue。
  首完整75791实际exit143（终止信号），没有完成报告/没有已报告assert失败；
  pgrep确认已无该测试进程后重新运行，保留中断log，原因未证实。最终完整
  App25493 actualexit0：2269pass/0fail/11ignored/185.83秒，
  assets/recreation-shared-grid-elevation-full-app-final.log。Web65946 actual
  exit0/4.33秒。此轮仅改Game，Data源码未变，沿用上一轮432pass/0fail/3.21秒
  证据，不把未重跑的Data称为此轮新验证。
  Linux41472重建当前debug-server(21.19秒)后actual exit0：私有boundary fixture
  NPC(local1)/camera(slot3)均在Pallet(12,-1)，输入cache0/3、previous12,0；
  Continue实际从Route1读取3/3，core Save保留越界坐标/previous/fixed false。
  此case不依赖fixedPriority掩盖读取，旧NPC/camera local-border路径会保留0而
  不满足断言。240x160 PNG已视检，trace/save/acceptance位于
  assets/recreation-shared-grid-elevation-cli/。原m36 SHA仍为
  cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
  这是显式边界fixture和source规则验证，不是自然完整旅程或ROM CPU像素证明。
  尚待对象间兼容高程/previous占位碰撞、reposition/全部callback与flags、
  相机保留偏移/OAM/subsprite渲染及自然QuestLog录制/事件/SaveCut/回放、
  全剧情连续通关验收。未提交/部署，完整复刻goal active。


### 2026-10-10 原作对象碰撞：逻辑双格占位与高程兼容

- 依据原作 `event_object_movement.c:4898` 的 `DoesObjectCollideWithObjectAt` 和 `AreElevationsCompatible`：检查所有活动对象，排除自身；当前格和前一格都占位，隐形对象/相机对象也参与；仅高程 0 通配，15 不通配。
- 当前四处玩家运行时碰撞入口读取 16 个物理槽的对象快照；普通 NPC AI 共用规则，并在每个对象起步/结束后更新本帧占位，防止后处理对象进入已预约的目标格。脚本/跳跃使用已有逻辑坐标，普通 NPC 行走也维护该坐标；跨地图同步平移当前/前一格坐标。旧存档缺少高程历史仍保守保留占位；静态路径规划视图保留既有桥接，不作为运行时原作规则验收。
- 三项专项测试通过（`assets/recreation-object-collision-target-v3.log`）：实际玩家移动的同高程/不同高程/0/15/隐形/非活动 NPC 与相机；真实队列脚本行走双格占位至完成；同一帧两个普通 NPC 争用同一目标格。已有跨地图三类对象测试扩展检查逻辑坐标银行平移。
- Web wasm 检查通过（6.74s）。当前源码构建 Linux debug-server，通过私有固定对象存档 Continue→方向输入→核心 Save→capture，分别验证高程3阻挡、高程4可进入、高程0隐形 NPC 阻挡，三张 240×160 PNG 已查看；原 m36 存档 SHA256 仍为 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。证据 `assets/recreation-object-collision-cli/acceptance.json`。仅专项私有状态，不宣称自然剧情或 ROM 像素一致。
- 首次专项编译两次暴露夹具错误（冻结字段名及元组类型），已修正，原失败日志保留。首轮 Linux 驱动只输入一次方向、仅完成转身，不能证明通行；保留原 trace/log，第二次明确再输入后全部通过，地图 grid 证实目标可行走，未为驱动问题改运行时规则。
- 完整 app 首轮收到终止信号 exit143，没有汇总，原因未知，不算通过；确认进程已终止后以 8 测试线程重跑（不跳测试），结果待补。数据层源码本轮未改，先前432项证据复用，不宣称本轮重新运行。
- 尚未完成物理槽调度/RNG全局顺序、OAM/subsprite渲染优先级、完整原始对象状态及重定位回调、自然 Quest Log 录制/回放、从新游戏覆盖全部剧情的连续验收。无提交或正式网页部署。


补充验收：降低并发后的完整 app 测试已终止并 exit0：`test result: ok. 2272 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 203.56s`（`assets/recreation-object-collision-full-app-final.log`），包含本轮新增三项及扩展跨地图测试；不再有运行中的测试任务。首轮 exit143 仍保留且原因未证明。


### 2026-10-10 高程渲染：OBJ 优先级与现场效果排序

- 按原作 `event_object_movement.c:8364-8429` 接入 previousElevation→priority(0/1/2) 与 subpriority 基数(0/83/115)，不再把所有对象按 priority2 排序；当前高程0或15时仍使用缓存的前一高程。最终排序使用 `sprite.c` 的 priority/subpriority、OAM y（8位回绕，>=160减256）及真实精灵槽号；NPC inactive 不参与绘制。历史同键稳定排序仍未补。
- 草叶记录出生时的 previousElevation，priority固定2；尘土记录出生时主人高程/priority（Strength按原作 boulder 的字段，跳草 priority2）；影子在既有物理槽回调前后采样中复制主人 priority。草叶 handoff 按活动物理对象顺序检查，包含隐形对象/相机，并按实际 graphics height 算中心与边界。
- 三项最新专项测试通过（`assets/recreation-elevation-render-target-current.log`）：不同 current/previous 的真正共享像素前后绘制检查；草叶出生高程保留与影子 callback priority1→0；尘土分配失败不修改同格已有效果。此前三项 field_sprite 生命周期测试也通过。首次新增测试编译失败为夹具 RenderConfig 未限定命名空间；第一次影子夹具在草地被原作抑制机制移除，改为独立普通地面夹具，未修改抑制规则，失败日志均保留。
- 最终源码 Web wasm 检查 exit0，2.25s。当前 Linux debug-server 已重新构建，私有存档给出合法保存视图高程0与缓存前一高程3/4/13（fixedPriority=false），实际 Continue/核心Save/capture 保留这些值，三张240×160图已查看：3为玩家在前，4/13为NPC在前。证据 `assets/recreation-elevation-render-cli/acceptance.json`，没有自然剧情或ROM逐帧像素声明。m36原始存档SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 尘土创建参数在分配前传入，避免分配失败时以 last_mut 修改另一只旧效果。该最后修正前完整 app 为2274通过/0失败/11忽略（211.29s），保留日志 `assets/recreation-elevation-render-full-app.log`；最终源码完整回归另起于 `assets/recreation-elevation-render-full-app-final.log`，结果待补。本轮数据层源码未改，复用既有432项证据，不宣称重新运行。
- 未完成背景/subsprite分层、fixedPriority独立精灵priority及冻结subpriority保存、历史同键排序、完整物理槽调度/RNG；完整剧情/自然Quest Log仍未验收。无提交或部署。


最终源码补充验收：完整 app 已 exit0，`test result: ok. 2275 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 203.02s`（`assets/recreation-elevation-render-full-app-final.log`），含尘土分配失败防护及本轮三项新增测试。Web最终检查和当前Linux重建运行验证也均exit0；所有本轮运行任务已结束，未提交/部署。


### 2026-10-10 固定优先级：独立瞬态精灵值与脚本命令

- 原作 `SetObjectSubpriority` (`event_object_movement.c:2089`) 设置 ObjectEvent.fixedPriority 并只写 sprite.subpriority；`ResetObjectSubpriority`(:2104) 只清标记、置地面移动触发，命令执行时不写精灵排序值。`ScrCmd_setobjectsubpriority` (`scrcmd.c:1122`) 的输入 byte+83 再截断u8，宏参数为localId/map/subpriority。Continue 按对象保存的固定标记重建精灵，OAM回到模板priority2、subpriority按缓存previousElevation及创建时坐标重算，不保存旧sprite值。
- 增加按16个物理槽持有的瞬态固定精灵priority/subpriority：移动及相机平移不再重新计算固定值；释放、重新分配、Return-to-field/Continue清理并初始化。尘土/影子/角色排序均读取这份固定值。接入 setobjectsubpriority/resetobjectsubpriority 的真实脚本dispatch、map/localId定位及byte溢出；Reset保留已有精灵值到下次sprite回调，排入stationary ground trigger再恢复高度排序。
- 两项专项通过：真实脚本设置250→sub77且保留priority1，队列真实走格/相机变化保持77，Save→Continue固定标记保留但priority2/customsub不保留；Reset通过真实dispatch检查命令时仍sub93/priority1、随后callback重采样Pallet height3并恢复priority2/自动sub，异地图对象不误改。首次Reset测试用run_stmt_stub已推进四帧，因此pending已执行，改为仅dispatch一条命令检查命令与回调间状态，未削弱运行时规则。原失败 `assets/recreation-fixed-priority-reset-target.log` 保留。
- Web wasm exit0，5.01s。当前源码 Linux debug-server 已重建；显式私有fixedPriority保存视图0/previous4状态，普通NPC横向行走从(9,10)逻辑到(10,10)，核心Save→Continue仍(current0,previous4,fixed=true)，两张240×160图已查看。证据 `assets/recreation-fixed-priority-cli/acceptance.json`；该CLI不直接暴露瞬态sprite字段，瞬态值证据由真实dispatch/移动/Save/Continue专项测试提供，不宣称自然剧情或ROM逐帧像素一致。m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 首轮CLI向下走8帧未启动，保留原log/trace，不断言已移动；改用可行走横向列并有界检查实际像素位置开始变化后验证，未为夹具修改AI。Continue初始延迟和完整物理回调调度仍待原作核对。完整app正在8线程回归，结果待补；数据层本轮未修改，复用此前432项，不宣称重跑。
- fixedPriority数据层缺失的旧存档在首次显式新优先级动作时才由当前grid建立live cache，无法恢复缺失的历史。完整原始ObjectEvent flags保存/触发时点仍未连接，因此Reset pending的逐时点存档原作一致性不作完成声明。
- 尚缺 movement set_fixed_priority/clear_fixed_priority提取及动作、Buried priority3/特殊精灵操作、创建camera偏移精确对齐、历史同键排序、背景/subsprite分层、完整物理调度/RNG、自然Quest Log与完整新游戏剧情验收。未提交/部署。


最终验收补充：完整app已exit0：`test result: ok. 2277 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 224.50s`（`assets/recreation-fixed-priority-full-app.log`）。本轮所有任务均已结束，最终源码Web检查及Linux重建/真实行走/Save/Continue/capture也已exit0。无提交或部署。


### 2026-10-10 固定优先级 movement 宏：提取→解析→held action

- 按原作 `asm/macros/movement.inc:113-114` 和 `MovementAction_Set/ClearFixedPriority_Step0` (`event_object_movement.c:7191-7203`) 接入两个动作：只写 fixedPriority 标记，Step0→Finish 同回调完成，不自带等待或地面触发。提取器从unsupported移出两宏，Instruction解析为FixedPriority(bool)，held executor在player/NPC/camera分支共用执行。
- Clear动作与ScrCmd_resetobjectsubpriority不同：清标记后，该回调的ObjectEventUpdateSubpriority恢复自动subpriority，但保留已有sprite OAM priority直到实际OnSpawn/Begin/Finish地面触发。固定sprite缓存现在允许这一非固定过渡状态；补齐玩家、NPC普通AI/脚本完成/Trainer approach、相机OnSpawn/步进、跳跃开始/中点、Return-to-field等地面更新后释放旧OAM值。Reset仍保留命令时旧sub至pending callback，不变成movement Clear的语义。
- 两项真实队列专项通过（`assets/recreation-priority-movement-target.log`）：三类对象Clear→Delay→Walk均不产生Reset地面触发，previous4保持且既有OAM3不被强制改写、sub自动更新；真实步进地面高度3后priority2。另一个Set→Walk→Clear→Delay验证移动中冻结sub及previous4、Clear不主动重采样；OAM3为显式瞬态夹具值，不宣称实现原作Buried回调。
- 原作故事文件没有引用这两个宏，只有宏定义。因此没有新增自然剧情序列或更改movements.json；提取完整校验仍匹配152 common/614 map labels，资源SHA256 ea9d6de675c5502fcc54a86c7d1d794e64aa6791d236528fc0aa4f07e48c8b4b。file-local macro fixture验证freeze/walk/clear/step_end全部保留，证据 `assets/recreation-priority-movement-extraction/acceptance.json`，未丢掉半条序列。
- 本轮数据层重新运行432项通过（5.01s），Web wasm检查exit0（14.98s）。Linux当前源码重新构建后复跑普通fixed NPC真实走格→核心Save→Continue→capture，两张240×160图已查看，证据复制到独立 `assets/recreation-priority-movement-cli/`，日志 `assets/recreation-priority-movement-linux.log`。新动作本身由真实held队列专项验证，CLI不冒称自然剧情调用；原m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 完整app正在8线程回归，结果待补。仍欠Buried实际回调/priority3及subsprite ignore、BG/subsprite分层、完整raw ObjectEvent flags触发保存/物理调度/RNG、创建camera offset和历史同键排序、自然Quest Log及从新游戏覆盖全部剧情连续验收。未提交或部署。


最终验收补充：完整app已exit0：`test result: ok. 2279 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 207.31s`（`assets/recreation-priority-movement-full-app.log`）。本轮全部任务已结束，数据432/Web/Linux均通过，无提交/部署。


### 2026-10-10 原作 BG 三层合成与 OBJ 同优先级胜出

- 核对 `field_camera.c:242` DrawMetatile 与 `overworld.c:1299-1349`：原作 buffer2 绑定 BG1(priority1)，buffer1 绑定 BG2(priority2)，buffer3 绑定 BG3(priority3)。NORMAL 分别 upper/lower/0x3014，COVERED 为 tile0/upper/lower，SPLIT 为 upper/tile0/lower。数据层新增 bg_entries，保留原始 tile entry 与 palette/flip，而不是把空层直接假设为 RGBA 空白。
- 普通现场绘制现在分别生成三个背景平面，先按现有 OAM 顺序决定前方 OBJ 像素，再与最近的非透明 BG 比较 priority；同优先级 OBJ 胜出。门动画接入 BG2。Slice HBlank 分支与 debug overlay_top=false 继续走已有路径，本轮不宣称修复 Slice 寄存器。已有配色、Sweet Scent、UI/暗场/淡入淡出沿用。
- 实际 Pallet 树冠共享像素专项验证：previous3 的 OBJ2 被 BG1 遮挡，previous4 的 OBJ1 胜出；找到真实位置(0,1)，不是仅检查排序数字。数据完整433项通过(3.42s)，首版完整app2280通过/0失败/11忽略(218.88s)，日志 assets/recreation-native-bg-full-data.log 与 recreation-native-bg-full-app.log。
- 减少合成无效扫描：普通 NPC 使用实际 sheet 尺寸/lift、浮点坐标 round 与 jump_z，Deoxys 三角使用原特殊32x32范围，草叶16x16、尘土16x8、影子使用实际 mask；清理上一精灵写入区域，仅扫描当前区域。玩家包含独立冲浪 blob 和招式动画，仍保留整屏范围防止漏绘。新增全屏扫描参考对照，分别比较最终 RGBA 与胜出 OBJ priority，覆盖两地图、NPC跳跃/特殊三角、草叶/两种尘土/影子、部分越界/全越界相机和 Sweet Scent。首轮两个专项通过(0.94s)；随后将 Sweet Scent 夹具推进至实际红色淡入，最终完整app回归正在运行，结果待补。
- 最终 Web wasm exit0(12.88s)。当前 Linux debug-server 重新构建(18.97s)，私有保存视图 current0/previous3或4 的 Continue→核心Save→capture exit0，两PNG与优化前 SHA256 完全相同，且均已查看优化前画面；证据 assets/recreation-native-bg-bounded-cli/acceptance.json。m36存档 SHA256 仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。capture耗时包含PNG/通信，不作为FPS验收。
- 此轮仅对齐普通地面 uniform subsprite1/2；long-grass/special分段 subsprite priority、Buried priority3/ignore mode、额外效果如Deoxys碎片的BG比较仍待补。原作地图没有引用MOVEMENT_TYPE_BURIED，不能把宏存在当作恢复自然剧情。完整对象flags/调度/RNG、Quest Log自然录制/回放与全部新游戏剧情连续验收仍未完成。未提交/部署，完整复刻goal保持active。


审计更正：继续沿用长草函数名前先核对火红行为实现，`metatile_behavior.c:440` 的 MetatileBehavior_IsLongGrass 始终返回 FALSE；因此原作火红不会自然进入上面所述 long-grass subsprite4/5 分支。这不是当前火红剧情复刻的已证明缺口，不以补通用长草机制作为下一优先任务。未支持的通用分段表仍保留技术边界，但需逐项证明原作可达再决定补齐；Buried地图无引用同理。


最终验收补充：完整app最终源码已exit0，2281 passed / 0 failed / 11 ignored，213.03s（assets/recreation-native-bg-full-app-final.log），包含推进至实际红色淡入后的全屏扫描参考对照测试。最终Web与Linux也均exit0，433项数据测试通过；本轮运行任务全部结束。未提交或部署，完整复刻仍未达到全剧情连续验收。


### 2026-10-10 Quest Log 录制场景生命周期与事件溢出指针

- 上一goal turn为实际进展：普通BG合成与扫描优化已改源码，完整2281 app/433 data/Web/Linux证据通过。本轮推进自然Quest Log所需录制owner，不将单元组件当作自然录制已经完成。
- 核对原作 quest_log.c:301,407,414,1280,1294,1331 与 quest_log_events.c:463,747,830,852,964,1248。事件RecordEvent返回NULL时旧recording pointer仍保留，随后Finish仍尝试补SceneEnd；动作序列写失败才会把指针设NULL。原writer把事件满空间也永久failed，现事件容量拒绝保留指针，允许剩余2字节写SceneEnd；动作失败仍保留NULL语义。
- 恢复中心事件编号11新增命名常量，并按原作RecordEvent_UsedPkmnCenter先去重再检查空间，同一动作索引不写repeat-count header。首次实现错用36(实际是field move)，专项立即失败，已查constants/quest_log.h修正；失败日志保留，没有扩大接受payload来掩盖错误。
- 新 RecordingScene 连接已有ActionRecorder与SceneBank：只接受调用方提供的完整原生snapshot、初始face合法值；清空旧script并写两条初始动作。事件按当前action索引先写，callback再flush本帧动作；callback溢出/Finish/Cut按原作分别处理SceneEnd、Wait1和cursor，重复结束无二次advance。Save先Cut再sort四场景，snapshot的对象/flags/vars/templates不被重建或伪造。Finish/Cut在flush返回false时仍尝试其后native写入，区别于此前短路&&。
- 三项owner专项覆盖真实retail Pallet scene snapshot逐字节保留、事件和pending input交错/center去重、250字节event溢出仍补SceneEnd并新场景重试、32动作callback溢出一次advance与四场景环形保存顺序。第二次失败为测试把256B尾部零填充解析为Input命令，改为对writer实际cursor范围断言，运行时decoder未变。最终quest_log过滤16项通过(0.33s)，日志 assets/recreation-quest-log-owner-target-v3.log。数据完整434项通过(3.12s)，日志 recreation-quest-log-owner-full-data-final.log，原失败日志均保留。
- 完整app/Web检查已启动，结果待补。本轮无图像绘制变化，不另起PNG验收。下一步仍须原生现场快照采集、Game自然事件资格/延期触发与每帧输入/动作钩子，再实现Continue实际回放；RecordingScene尚未作为Game自然录制入口使用，不能据此声称游戏现已产生回忆或回放。所有剧情连续验收仍未完成。未提交/部署。


验收补充：完整app已exit0，2284通过/0失败/11忽略，204.97s（assets/recreation-quest-log-owner-full-app.log）。该完整运行启动后又补了record_event对Stopped状态的入口保护及扩展同一测试的Stopped→Cut分支，因此完整日志覆盖保护前源码；最新源码另有16项Quest Log专项全部通过(0.55s，recreation-quest-log-owner-target-current.log)与Web编译exit0(1.84s，recreation-quest-log-owner-web-final.log)。数据434项通过对应当前未再修改的数据源码。所有本轮任务均已结束；没有把较早完整运行标作最后保护后的完整重跑。自然Game录制/播放入口仍未接入。


### 2026-10-10 浅红市呆呆兽：慢速普通 AI 与游走落地回调

- 上一goal turn完成Quest Log录制owner/溢出/保存组件，属于实际进展，Game自然录制与回放仍缺。继续核对现场动作数据时发现显式未对齐：NpcMovement::parse把WANDER_AROUND_SLOWER作为普通16回调行走。原作仅FuchsiaCity呆呆兽(local2, graphics128,36,15,range4/1)自然使用此类型；不是只存在于宏定义的功能。
- 核对event_object_movement.c:2696-2772,5350-5382,8952-8973：普通wander决定/随机等待相同，Step5Slower启动WalkSlower，每隔一回调移动1像素，第一回调就移动，16像素在第31回调到达。AI新增捕获本次步进的slow tDelay，复用已与retail CPU CSV逐行验证的Speed::Slower.pixels；冻结保持phase，正常脚本held对象仍走原分支。普通NPC其余16回调步进保持原cadence，慢步结束保留起始腿。
- 游走完成回调原有实现提前抽dock：原作Step6设置Step1并返回FALSE，所以落地回调不抽RNG、不递减新等待，下一callback才Face→Step2抽一次medium delay→Step3首次递减。当前wander around/vertical/horizontal共用pending dock并在下一回调执行；拒绝行走时仍按原作在同一回调重新抽等待。原旧wander测试关于落地同帧抽等待的解释不符合这段source，改为检查下一callback，并保留16帧到达断言。全局NPC/战斗共用RNG与全物理sprite调度仍未对齐，不把本修正当作全时序完成。
- WalkSlower的sAnim_Go*是四个8-frame命令（legA/still/legB/still）；普通16callback步只走半动画，慢步31callback跨两条腿，不能只把旧first-half pose拉长。源码接入elapsed分段，Slowpoke实际pic table把walk帧别名到三张朝向图，实际rendered sheet仍只有3帧，测试同时确认抽象命令和真实图片alias，不宣称呆呆兽产生原作不存在的迈腿外观。
- 实际原图NPC专项自然AI选可走目标，逐回调对照regression-field-step-speed-rom/slower.csv的位移与完成标记，检查pause时双格占位、真实freeze/unfreeze API保持phase、落地无RNG直到下一callback。wander过滤4项通过(0.58s，assets/recreation-slower-npc-target-final.log)。后续增加Slowpoke真实sheet alias断言，最终完整app正在运行；首版完整app2285通过/0失败/11忽略(210.92s，recreation-slower-npc-full-app.log)，该轮早于最终动画修正，不作最终源码完整回归声明。
- 最终Web wasm exit0(2.89s)。当前Linux debug-server已重建(18.37s)，由m36私有副本转到真实Fuchsia，未覆写NPC移动类型或剧情标记；原Slowpoke自然AI开始向上，从576,240到576,224，31次实际step/get_state严格符合move/pause位移，核心Save保留current36,14、initial36,15、height3、原类型和range4/1。callback1/17/31的240x160 PNG已查看，证据assets/recreation-slower-npc-cli/acceptance.json。这是私有checkpoint定位和自然普通NPC行为，不是从新游戏走到浅红市或ROM逐帧像素等价。
- 首轮Linuxfixture误设field_objects=[]，Continue正确恢复为没有活动NPC，因而查询失败；保留原日志与trace/private-save.first-attempt。第二次用None表示没有导入旧现场，让真实地图创建对象并验证，通过后未为夹具更改运行时加载语义。protected m36 SHA256仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 本轮未修改数据层源码，复用此前434项data证据不冒称重跑。slow tDelay/pending dock是瞬态sprite callback状态，没有声称在Continue恢复完整原始ObjectEvent。完整现场flags/behavior快照、自然Quest Log Game入口/回放、完整剧情连续验收仍需推进。未提交/部署。


最终验收补充：最终源码完整app已exit0，2285通过/0失败/11忽略，203.96s（assets/recreation-slower-npc-full-app-final.log），包含真实Slowpoke sheet alias断言以及慢步/冻结/原生CPU轨迹/下一callback抽等待。最终Web检查及当前Linux重建运行也exit0。本轮所有任务结束，原m36保护未变，无提交或部署。


### 2026-10-10 现场地面行为缓存：玩家/NPC/相机与保存

- 上一goal turn慢速呆呆兽/游走redock修正为实际进展，最终2285 app/Web/Linux均通过。本轮推进Quest Log现场快照所需的current/previousMetatileBehavior，尚不宣称接入自然录制或回放。
- 原作event_object_movement.c:8023-8066在OnSpawn/BeginStep/FinishStep的GetAllGroundEffectFlags中分别查询currentCoords与previousCoords；fixedPriority只抑制高程/排序更新，不抑制该行为更新。FieldElevationSnapshot新增可选FieldBehaviorSnapshot(current/previous byte)，每个已有三类对象ground入口更新，旧存档缺省None而不伪造历史，9位metatile行为赋值按原作u8截断。Save/Continue沿已有对象高程桥接携带；这仍不是完整16×36原始ObjectEvent保存。
- 虚拟地图块读取提取为共享helper，高程继续保留UNDEFINED→0；行为按fieldmap.c:370-393/432读取虚拟块ID并使用当前地图tileset属性（包含连接地图拷来的ID），UNDEFINED用当前border属性。草叶出生/跳草/普通NPC或Trainer approach起步检测与草叶callback的地面判断也改为共享virtual grid及u8行为，与缓存更新使用相同来源。未更改地图材质或资源。
- 两项Game专项通过(0.84s，assets/recreation-ground-behavior-target-v2.log)：三类对象真实队列Walk，在fixedPriority保持高程3时BeginStep仍行为2/0；修改两格地图后非ground回调不改缓存，核心Save仍保存2/0；Continue OnSpawn依据保存view与previous坐标重采样为0/2；Finish先ShiftStill使行为0/0。另项验证连接/当前tileset、saved padding优先、UNDEFINED边界以及F3FF有效grid字与raw03FF的区别。
- 首次专项失败是把Route1(12,13)误当作草地，此点实际行为0；改为由真实Pallet tileset选择已确认行为2的metatile用于显式两格fixture。native NUM_METATILES_TOTAL=1024，掩码后的ID1023有效，未把F3FF误称为越界ID；不可读转换属性的FF防御不作为原作非法grid场景完成证据。原失败日志recreation-ground-behavior-target.log保留。
- 数据层完整435项通过(3.14s，assets/recreation-ground-behavior-full-data.log)，含fixedPriority与行为独立、原生byte截断、缺省legacy字段与序列化往返。Web wasm exit0(15.40s，recreation-ground-behavior-web.log)。完整app当前运行中，结果待补。
- Linux最终运行时源码重建(18.91s)并actual exit0：私有m36副本定位到真实Route1(18,12)，新保存字段仍从缺省behaviors开始，OnSpawn实际读0/0；一帧真实Down开始进入草地(18,13)，核心Save保存2/0、previous18,12；15回调到达后Save为2/2、previous18,13；重新Continue步进中存档，OnSpawn保持2/0及previous18,12。begin/finish的240×160 PNG已查看，第三张continue也生成，证据assets/recreation-ground-behavior-cli/acceptance.json。不是从新游戏到Route1的剧情验收或ROM逐帧像素等价。原m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 当前缓存依附已表示的高程对象；旧逻辑存档连高程状态都缺失时仍不杜撰完整历史，完整原生对象flags/调度/保存时点待接入。现场完整compressed object捕获、自然Quest Log事件及输入动作入口/实际Continue回放、全部剧情连续验收仍未完成。未提交/部署。


最新状态核对：现场地面行为缓存完整 app 回归已经结束，exit101，2284通过/3失败/11忽略，231.39s（assets/recreation-ground-behavior-full-app.log）。失败项为 continue_field_objects_preserve_live_state_but_rebuild_held_movement、continue_field_objects_restore_connected_map_identity_and_return_without_respawn、tanoby_key_seven_switches；尚未修正或完成最终重跑，不能将本轮标记为全部通过。数据435项、Web构建及Linux专项通过的证据仍有效。


### 2026-10-10 Continue 回归断言与地面缓存刷新

- 上一状态核对轮未推进实现；本轮复查完整失败日志，三项失败的对象列表在剔除新增behaviors字段后逐字一致，不是对象位置、槽位、顺序或七岛剧情状态变化。
- 原作SpawnObjectEventOnReturnToField调用ResetObjectEventFldEffData（event_object_movement.c:1870-1945），设置triggerGroundEffectsOnMove；随后DoGroundEffects_OnSpawn:8721调用GetAllGroundEffectFlags_OnSpawn:8023，重采样current/previousMetatileBehavior。因此Continue不保证地面缓存字节原封不动。
- 三项旧测试改用共享断言：恢复后每个有高程状态的对象必须有地面缓存，比较所有其余FieldObjectSnapshot字段及列表顺序。没有修改运行时或取消对象状态比较。具体缓存值仍由已有native_ground_behavior两项独立专项验证，包括地面变更后保存旧2/0、Continue重采样0/2、Finish为0/0及连接地图/保存padding来源。
- continue_field_objects过滤4项通过(0.46s，assets/recreation-ground-behavior-continue-final.log)，tanoby_key_seven_switches通过（assets/recreation-ground-behavior-tanoby_key_seven_switches-final.log），native_ground_behavior两项通过(0.84s，assets/recreation-ground-behavior-native_ground_behavior-final.log)。完整app最终重跑已启动，结果待补。运行时未改变，前轮数据435/Web/Linux证据仍对应当前运行时。未提交/部署。


最终验收补充：最终源码完整app已exit0，2287通过/0失败/11忽略，208.91s（assets/recreation-ground-behavior-full-app-final.log）。三项旧Continue比较失败均已修正，并保留地面缓存具体值的两项专项与所有其余对象字段/顺序比较。此轮只修改测试，当前运行时仍对应此前435项data、Web wasm和Linux实际步进/Save/Continue证据，没有冒称重新运行。protected m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。所有本轮运行已结束。完整原生对象状态、自然Quest Log Game录制/回放入口及全剧情连续验收仍未完成；目标保持进行中，无提交/部署。


### 2026-10-10 Quest Log 事件资格与禁录地图切断

- 上一goal turn为实际进展：修正Continue缓存重采样断言，最终完整2287 app全部通过。本轮继续补原作SetQuestLogEvent的事件资格，未把组件当作自然Game录制已完成。
- 核对quest_log_events.c:463-725/753-768/1834-1850/2003-2035与constants/quest_log.h，复用数据层已有party_action_blocks_scene_start，新增EventPolicy/EventContext/EventRequest。按原顺序处理首个disabled-until-depart离开事件、启用steps副作用、playback/合法ID/禁录位置、link延期优先于active-link拒绝、trainer延期、特殊野战种族、游戏厅slot状态、Stopped场景资格/离开去重、正在录制时忽略story-item。
- Trainer延期结果区分DeferTrainer与DiscardDeferredTrainer：普通通关前且Stopped战斗仍必须清空旧延期槽，即便不保存新战斗。延期数据所有权/复制/战后Wait1与Finish仍由未来Game事件owner接入，当前policy只返回精确决策。特定野战列表用原生种族ID：Snorlax143、三鸟144/145/146、Mewtwo150、Lugia249、Ho-Oh250、Deoxys410；不把全国图鉴386错用作原生Deoxys，也不误排除游走Raikou。
- RecordingScene新增begin_admitted：只有Start且snapshot原生startType匹配才创建场景，拒绝不改bank；Departed使用warp2，普通story-item使用normal1。cut_on_map_change用原作禁录名单实际Cut录制脚本；七岛TrainerTower室外不禁录，Lobby及楼层/屋顶/电梯禁录，FanClub/七岛房屋/其他电梯名单核对现有资源真实map名称。
- 六项新测试覆盖前后通关与RS资格、录制中对比、普通/剧情Trainer延期决策、两种wild species字段、地点/link判断优先顺序、slots消费与departure历史、steps在拒绝之前启用、实际录制owner保持原snapshot字节/正确startType/场景Cut与重复Cut不二次advance。Quest Log过滤共22项通过(0.33s，assets/recreation-quest-log-admission-target-final.log)，Web wasm exit0(5.36s，assets/recreation-quest-log-admission-web.log)。完整app正在运行，结果待补。证据assets/recreation-quest-log-admission/acceptance.json。
- 未改数据层，435项前轮证据保留，不冒称重跑。此次无Game自然入口/渲染变化，未重复Linux画面验收。仍缺完整现场对象flags与snapshot、实际延期payload/战后处理、写事件后的steps模式/全部原生事件编码、Game自然事件及每帧动作输入入口、Continue真实回放和全剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2293通过/0失败/11忽略，207.27s（assets/recreation-quest-log-admission-full-app.log），包含六项新增事件资格/录制owner测试。Web wasm与22项Quest Log专项均通过；所有本轮运行结束，证据acceptance.json已补齐最终结果。protected m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。自然Game事件录制与回放尚未接入，全剧情连续验收仍缺，目标保持进行中。未提交/部署。


### 2026-10-10 Quest Log 延后训练家战、冠军事件与战后结束顺序

- 上一goal turn为实际进展：原作事件资格policy/录制owner入口/禁录位置Cut，最终2293 app/22专项/Web通过。本轮推进DeferredTrainerEvent实际拥有战斗payload、按资格复制/替换/清空，并接入现有RecordingScene；Game真实battle-end入口与全现场snapshot仍未接入。
- 对照include/quest_log.h:120-128与quest_log_events.c:1728-1745/1851-1881/1915-1919，新增TrainerBattle输入，普通Gym/E4/Trainer事件编码为opponent species、player species、trainer ID、mapSec、HP fraction（与输入struct trainer-first顺序不同）。冠军header固定0x2021，只有一份6B payload，对应三段叙述，不伪造三份payload；最后word高字节保留原写入位置padding。data新增字节级测试，数据完整436项通过(3.07s，assets/recreation-quest-log-deferred-full-data.log)。
- DeferredTrainerEvent.defer真正复制拥有输入，与EventPolicy相连：DeferTrainer替换旧槽、DiscardDeferredTrainer清槽；早于TryDeferTrainer的playback/location/link拒绝保持旧槽。该组件只处理trainer portion，未来link owner须在替换共享槽时清它，不宣称完成联机事件。
- end_battle按quest_log_events.c:728-750：仅action recording stopped时取战后新snapshot并reset lastDeparture，正常startType1；已有录制继续原snapshot。Missing/wrong snapshot保留pending、bank不变，避免伪造现场。实际writer先event→Wait1，Wait直接增加CurActionIdx；ResetActions初始化的未用槽为durationFFFF/typeSCENE_END/data0，而TryRecordActionSequence默认分支将其写为Input，所以保留这一原生sentinel。随后clear deferred→Finish pending actions→SceneEnd→一次bank advance。
- deferred路径是直接赋值RecordEvent结果，事件满空间时将pointer=NULL，区别于普通SetQuestLogEvent保留旧指针。新增clear_recording_pointer用于准确表达此控制流；无法追加Wait/SceneEnd仍消费pending并advance scene。32动作边界证明容量在读取额外cursor槽之前失败，实际script256B，没有虚假SceneEnd，也没有读出范围动作。
- 六项deferred测试覆盖数据Copy/替换/普通前通关清槽/禁录早期保留、四种event从新scene开始的完整手写byte序列、已有scene未flush input晚于Wait写入、事件overflow NULL与仅一次advance、32动作容量、旧scene结束后采用战后新vars/face到下一槽。当前Quest Log过滤28项通过(0.34s，assets/recreation-quest-log-deferred-target-current.log)。先前target-final同28项通过后又将clear pending精确移到Finish之前，因此最终证据使用current日志，不混淆版本。
- 完整app与Web正在运行，结果待补。证据assets/recreation-quest-log-deferred/acceptance.json。本轮依据retail对应原作source和现有scene fixture做序列断言，未冒称运行ROM CPU战后trace或自然游戏通关。未修改画面，无新Linux截图验收。仍欠Game完整现场对象flags/snapshot与事件生成/输入动作钩子、其他事件编码与自然Quest Log、真实Continue回放/UI、全剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2299通过/0失败/11忽略，235.66s（assets/recreation-quest-log-deferred-full-app.log）。最终28项Quest Log专项、436项完整data、Web wasm exit0(9.52s)也通过，receipt已补齐。所有本轮运行结束。保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前进展为实际延后trainer数据owner和原生序列writer，仍未接入Game真实battle-end事件/完整snapshot，也没有自然录制/回放或全部剧情连续验收证据；目标保持进行中，无提交/部署。


### 2026-10-10 Quest Log 战后原版 CPU 探针与刷新起点修正

- 上一goal turn为实际进展：延后trainer payload与战后writer，最终2299 app/436 data/Web通过。本轮把源码推导提升为原版CPU证据，未将组件验证冒称Game自然回忆或全剧情验收。
- 在用户ROM的隔离副本上以mGBA执行原版Thumb QL_StartRecordingAction(08110AEC)、TryDeferTrainerBattleEvent(08113954)、QuestLogEvents_HandleEndTrainerBattle(081139BC)。ROM opcode不改；输入ss1只读，每case重载，直接函数调用期间屏蔽IRQ，控制RAM输入/容量，明确不是自然训练家战。新增C探针与只比对、不更新仓库fixtures的verify_quest_log_deferred_rom.py。
- 九case真实执行：Gym/E4/Champion/Trainer、已有未flush input、Stopped重取战后vars、250B event overflow、32 pending actions、Champion非零padding。每case导出完整256B script和7个phase，逐阶段记录pointer/action index/scene cursor/quest state/deferred ID/flush start。复现脚本自动编译/临时复制ROM/执行CPU/比较仓库goldens及独立手写原生byte序列，最终exit0；原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入state SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b前后相同。证据assets/recreation-quest-log-deferred-rom-verified/verification.json；repo fixtures/docs/regression-quest-log-deferred-rom说明全部范围和依赖。
- CPU确认event→Wait1→未flush动作→FFFF Input sentinel→SceneEnd；Champion header2021仅一payload且保留paddingAB；event overflow在event后pointer=NULL，Wait只增index，不写Wait/SceneEnd，deferred清零、cursor只advance一次。32动作写满256B时在额外slot前失败，无SceneEnd。
- 实际发现并修正runtime差异：ActionRecorder.flush原逐条更新flushed，而原版TryRecordActionSequence只有完整成功后才更新sRecordSequenceStartIdx；32动作失败场景原版保持2。现在local遍历，完整成功才commit刷新起点，失败/Stopped保持旧起点。更新旧容量断言不是扩大接受范围，而是由retail phase CSV提供独立值2。
- App新增一项矩阵测试，八份原版256B脚本与最终action index/flush start/slot/state逐一对照；data新增Champion AB padding的第九完整script对照。最终Quest Log过滤29项通过(0.33s)，数据完整437项通过(3.10s)，日志recreation-quest-log-deferred-cpu-target.log/full-data.log。完整app/Web当前运行中，结果待补。
- 工具失败亦保留：系统无pip时复用既有capstone依赖；首次probe launcher缺libzip exit127，补正确LD_LIBRARY_PATH；随后probe执行完清理时误free mCore（mGBA deinit已处理）导致SIGSEGV，GDB定位并移除多余free，probe-final-nine与最终复现器均exit0。复现器首次链接缺transitive libzip，保留build-first-attempt.log，添加rpath-link/构建env后通过。未把失败运行当作验收。
- 无渲染变化，不新增Linux截图；原作CPU语义与Linux Rust专项确已执行。仍欠完整Game现场对象flags/snapshot、真实battle/events/input/action钩子、自然录制和Continue回放/UI，以及从新游戏覆盖全部剧情连续验收。未提交/部署。


最终验收补充：当前源码完整app已exit0，2300通过/0失败/11忽略，235.38s（assets/recreation-quest-log-deferred-cpu-full-app.log），包括原版脚本矩阵与刷新起点修正。29项Quest Log专项、437项完整data、Web wasm exit0(12.91s)、九组retail CPU复现器均通过；receipt已补齐。所有本轮运行结束，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。CPU验证范围为隔离RAM下执行原版函数，Game自然录制/回放入口和全剧情连续验收仍未完成。未提交/部署，目标保持进行中。


### 2026-10-10 原作朝向锁定：冠军让路、三类对象与 Continue

- 上一状态说明轮属于 verified wait：具体 app session38290仍存活；本轮最终收齐其结果2303通过/0失败/11忽略209.26s。此较早完整运行发生于最终招牌朝向修正之前，不作为最终源码完整回归。
- 原 movement extractor 已保留 lock_facing_direction/unlock_facing_direction，但 Instruction::parse 丢弃，导致原作 IndigoPlateau_Exterior_Movement_PushPlayerOutOfWay 的 FaceRight→Lock→WalkLeft→Unlock 失效。新增 FacingLocked(bool)，保持完整五条动作；未修改地图资源或重新抽取。Native event_object_movement.c SetObjectEventDirection 在锁定时仍更新 movementDirection，但不更新 facingDirection；锁/解锁本身只更新 bit。
- Player actor 拆分视觉 facing 与 movement_direction，NPC/Camera guard 转向写入；实际 MovementTask/过场/普通 AI 使用锁定。玩家 pad turn/bump interrupt/bike turn 对照 field_player_avatar.c 使用 movementDirection，招牌输入对照 field_control_avatar.c:201/249 使用 GetPlayerFacingDirection；本轮复查并撤销一处误把招牌 facing_at_start 改成 movementDirection 的修改。lock/unlock 不立即转向。
- Player/NPC/Camera 保存桥携带锁定 bit，player 另存 movement direction；旧字段缺省保持 false/None。Continue 恢复独立方向，fresh warp 清锁，地图连接保留现场。当前是逻辑 snapshot 扩展，尚非完整原生 36B ObjectEvent flags/sprite callback 历史。
- 最终5专项通过0.88s（assets/recreation-facing-lock-target-current.log）：真实原作五条 push 16callback朝右走左；冠军战结束进入真实 start_credits_scene owner 的让路/落地解锁；三类对象核心 Save/Continue/Face guard/解锁；普通 Left pad 无无限转向；视觉北/移动南锁定时按南不误读北方木牌。冠军测试使用既有 weakened enemy 夹具，不当作从新游戏自然通关。
- 完整 data 438项通过3.18s（recreation-facing-lock-full-data.log），最终 Web wasm exit0 1.70s（recreation-facing-lock-web-final.log）。最终完整 app 正在 session7512 运行，日志 recreation-facing-lock-full-app-final.log，结束后补结果。
- Linux 当前 debug-server 重建通过，实际 Continue 受控私有 m36 副本：定位 PalletTown(8,10)，预设 player lock=true/视觉Right/移动Left，40帧实际 Left pad 走到(5,10)，核心 Save 保持 lock/Right/Left。start.png 与 walk-left-facing-right.png 两张240×160已查看；证据 assets/recreation-facing-lock-pad-cli/acceptance.json。此证据范围是 Continue 与普通输入，不是自然结局触发或 ROM逐帧像素等价。protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。
- 失败保留：最初 vars 当 dict 导致未进入游戏；改为 pair list 后尝试在 Continue 用 scene var1 触发联盟 OnFrame，399帧未启动，当前结局由冠军 completion 直接启动，不能把此失败称为自然脚本通过（recreation-facing-lock-linux.log/credits.jsonl）。替代 Linux pad 夹具首轮使用不存在 release 命令协议失败，改用既有 press_sequence(['left']*40)；recreation-facing-lock-linux-final.log保留错误，current日志才是通过证据。首次加专项使用错误相对 cwd，FileNotFound 未写入；随后绝对路径成功，target-current才包含5项。
- 尚缺 Game 完整现场 flags/snapshot、自然 Quest Log 事件/输入钩子及 Continue 回放/UI、从新游戏覆盖全剧情的连续验收。另已识别 AnimPaused/disable_anim 当前 executor 未实现，native 实为 inanimate/graphics-info restore，后续需推进，不将朝向锁定等同完整动作集。未提交/部署，目标保持进行中。


最终验收补充：当前源码完整 app 已 exit0，2305通过/0失败/11忽略，222.31s（assets/recreation-facing-lock-full-app-final.log），含最终招牌视觉朝向修正与五项朝向锁定专项。438项完整 data、最终 Web wasm 与 Linux controlled Continue/Left pad 也通过；两张截图已查看，receipt 已补齐。所有本轮任务结束。尚未完成完整原生现场快照、自然 Quest Log 录制/回放或全剧情连续验收。下轮明确缺口为 SapphireRoom ThiefFallIn 原序列 face_down→disable_anim→slide_down×9→restore_anim；event_object_movement.c:7040-7052 设置/恢复 inanimate，4751/4770 决定移动动画初始化，1590/1992 从graphicsInfo初始化。未提交/部署，目标保持进行中。


### 2026-10-10 disable_anim / restore_anim 的原生 inanimate 状态

- 上一 goal turn 为实际进展：朝向锁定最终2305 app/438 data/Web/Linux通过。本轮沿用真实 SapphireRoom ThiefFallIn 使用的 disable_anim/restore_anim，处理对象状态与默认图形元数据；不将本轮宣称为完整 sprite animation 已对齐。
- 原作 event_object_movement.c:7040-7052 设置 ObjectEvent.inanimate=TRUE，恢复时读 GetObjectEventGraphicsInfo(graphicsId)->inanimate，完全不写 sprite.animPaused；这个位与 ObjectEvent.disableAnim/enableAnim、facingDirectionLocked 独立。SetStepAnim/SetStepAnimHandleAlternation:4751/4770 在该位为真时跳过动画选择，但显式 FaceDirection/StartSpriteAnim 仍可运行。原 movement::AnimPaused 命名和文档错误，已改 Inanimate(bool)，实际动作执行器写 Player/NPC/Camera 的真实逻辑位。
- 新 extract_object_inanimate.py 从原图形 info/pointer 两表按152个ID提取默认位，严格检查重复/缺失/TRUE|FALSE；生成 assets/object_inanimate.json（16个true），--check 对原 decomp通过。ObjectGraphics::inanimate 使用既有单次VarGet/invalid→LittleBoy fallback。数据专项验证 Scientist false/CutTree true、动态指向Tree true、动态链与无效ID false及所有14玩家图形false。
- NPC spawn 初始化图形默认位，restore_anim 每次读取当前live graphics ID。逻辑 Save snapshots新增可选 inanimate 字段，legacy absent保持未知；Aux 同样保存 Player/Camera。当 Continue 创建精灵时，native line1590覆写 ObjectEvent.inanimate=graphicsInfo.inanimate，所以 NPC按恢复后的图形ID重新初始化、玩家/Youngster相机false，而非错误保留disable override；不保存 sprite动画phase，仍沿用原sprite重建。地图连接保持已有NPC位，fresh warp玩家清回默认。
- 两项 Game 专项通过0.31s（assets/recreation-inanimate-target-current.log）：真实原作13条ThiefFallIn序列注册到sprite owner，bit为真期间核心snapshot保存true、九格下落后恢复Scientist false；三类对象保存override、Continue默认重建，改变NPC图形为CutTree后restore仍true，FaceUp不受此bit影响。完整data439通过3.09s（recreation-inanimate-full-data.log），Web wasm exit0 17.33s（recreation-inanimate-web.log）。完整 app session39702当前运行，日志 recreation-inanimate-full-app.log，结果待补。
- Linux debug-server重建并真实A按钮拾取原Sapphire脚本：私有m36副本定位7,8/向北，显式重置gem/password/recovered相关flags，没有直接调用下落动作。原脚本setobjectxyperm5,0/addobject/applymovement后在第173个idle采样读inanimate=true/current5,0，19次1callback采样后第192读false/current5,9。两张240×160 disabled/restored PNG已查看；证据 assets/recreation-inanimate-cli/acceptance.json。原protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。这是受控剧情阶段与状态采样，未跑整个被盗后的password/离场链或新游戏全剧情，也非ROM逐帧像素等价。
- 失败保留：初次Vec读取误用serde不支持的152长度固定数组，compile exit101，改为Vec；首次Game专项引用不存在add_scene_object，target.log编译失败，改用实际add_object/live_scene_object后通过。Linux首轮每次press A + step1触发debug_step末尾release flush，实际每轮2callbacks，仅10次采样，>=18断言失败（linux.log/observed.log）；核对 debug_srv.rs:197-209 后只用一次初始A、随后idle step1，采样19次并通过。没有为夹具修改协议/游戏时序或降低断言。
- 已明确剩余实质差异：现有renderer按位移/script_step/当前facing推断图片，没有完整独立 native sprite animNum/animCmdIndex/delay/paused；inanimate 现在已执行/保存/恢复，但 renderer 尚未用它跳过 SetStepAnim 并继续已有动画。Slide当前常用still，Sapphire场景外观可巧合一致，不能将两截图当作该动画机制完成证明。后续须对齐独立动画选择与推进，显式Face仍可重启，恢复不强制动画变化。完整Game现场flags/snapshot、自然Quest Log钩子和回放、全剧情连续验收仍缺。未提交/部署，目标保持进行中。


最终验收补充：当前源码完整 app 已 exit0，2307通过/0失败/11忽略，207.79s（assets/recreation-inanimate-full-app.log）。两项Game状态专项、439完整data、Web wasm与Linux原脚本inanimate/9格落地采样均通过，receipt补齐；所有本轮任务结束。实现范围是inanimate元数据和对象状态执行/保存/Continue默认初始化，独立sprite动画选择/phase仍未完成，不能标作完整动画禁用复刻。未提交/部署，目标保持进行中。


### 2026-10-10 场景对象动画命令解释器与原版 CPU 轨迹

- 上一 goal turn 为实际进展：inanimate状态/图形默认值/Continue语义，最终2307 app/439 data/Web/Linux通过；明确renderer尚未按该位控制独立动画选择。本轮建立实际动画程序和独立sprite状态，不把此组件等同Game画面完成。
- 新 extract_object_animations.py 提取原 object_event_anims.h 的全部124段非affine AnimCmd 程序、16张指针表（含unused）、全部152图形到表绑定、8个SetStepAnim animPos。FRAME保留image与duration6/hFlip/vFlip编码，JUMP/LOOP/END保留原四字节union word；不存在的指针槽保持null。按原常量求值，严格检查图形缺失/重复和引用/命令，--check与decomp一致。新 assets/object_animations.json；未修改地图材质或人物像素图。
- 新 data::object_animation 提供 ObjectAnimations 与独立 ObjectAnimation：number/command/delay/loop/beginning/ended/paused/image/OAM flips与sprite base flips，原 Start/StartIfDifferent、Begin/Continue、Seek、End/Jump/Loop控制流。Start保留旧cursor/delay/loop/image直到下一Begin；Begin即使paused也读取首帧，入口END保持beginning且不设ended；paused Continue保留delay但仍应用flip；Seek暂时取消paused执行Continue再非零delay加1，恢复paused，counter按6位；End回退一command保持图片，后续不是强制停止callback。畸形无限control cycle显式返回error，未对合法原表伪造fallback。
- SetStepAnim两分支精确按native sStepAnimTables（standard1/3/0/2、unknown3/7/0/4）选择Seek；inanimate只早退动画选择，不暂停已选择programme、不禁止显式Start。无stepTable时plain只改animNum，alternation仍Seek，保持原作两函数的区别。
- 实际核对 sprite.c:1236 发现输出OAM flip是command flip XOR sprite自身hFlip/vFlip，不是直接赋command位；模型增加独立base fields。在affine mode跳过OAM flip写入；image既可数组pic index也可sheet tile offset，图片表alias映射仍需Game侧处理。
- 新原版C CPU探针在输入ss1只读副本上重载每case，隔离RAM fake usingSheet Sprite/AnimCmd/指针表，IRQmasked期间调用原Thumb AnimateSprite08007824（包含Begin/Continue）、StartSpriteAnim0800838C、SeekSpriteAnim080083C0；地址通过当前ROM Thumb disassembly及native字段读写核对。普通动画与affine-mode flip suppression在普通sprite函数里执行，gAffineAnimsDisabled仅RAM设1以不跑独立affine interpreter；没有补丁ROMopcode。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入ss1 SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b前后保持不变。
- 11组264phase：standard go循环、paused Begin、有限Loop/End、入口End、Seek duration63/1/0与Seek到Loop、paused时base flip变化、affine不写flip、活跃paused动画Start保留再Begin、多个Loop段。cases.json输入与trace.csv真实CPU输出存 docs/regression-object-animation-rom；README完整说明范围及复现。verify_object_animation_rom.py临时编译/复制/调用，只比较existingfixture不自动更新。最终exit0，traceSHA256 a5d50a0fe9fb87a61e6f816fc895d9abf1bbc7e14d405569a36b151d991f8fdc，assets/recreation-object-animation-rom-verified/verification.json。
- Rust新增4项有意义专项：全部原节目2048tick控制路径、Step选择/inanimate/显式face、End/Jump/Loop/零时长/affine边界、11case所有10输出字段逐phase完全匹配retail CSV，全部通过0.02s（recreation-object-animation-cpu-target-current.log）。最终完整data443通过3.36s（recreation-object-animation-full-data-final.log），当前app lib/no-default-features cargo check exit0 11.75s（recreation-object-animation-app-check.log），Web wasm exit0 25.95s（recreation-object-animation-web.log）。此次未修改Game runtime，未重复2307 app完整回归或Linux画面，不冒称为本轮重跑。
- 失败/修正记录：初次写模块使用firered cwd下重复firered相对路径，shell找不到目录而lib声明已更新，初次target编译失败；改绝对路径后3专项通过。首次--check同相对cwd错误，后续绝对路径检查通过。探针初次CPU执行成功但fixture尚未创建，verifier在读取fixture失败；检查11组phase后一次性存golden，重新执行strict verifier成功。首次cp fixture重复相对路径失败，CPU矩阵编译因include_str缺文件失败；绝对cp后最终4专项及完整data通过。所有失败日志保留，未将缺fixture运行当作最终验收。
- 尚欠真实Game Player/NPC/Camera object callbacks接入此clock、SetStep选择及冻结/Continue sprite初始化、原picTable到RGBA frame alias映射、实际sprite回调后Animate顺序。现有NPC converter直接保存原PNG顺序（extract_npc_sprites:320-364），不是通用pic alias展开；Game仍使用旧位移/script_step/facing推断，尚未替换。无新的游戏视觉行为或完整animation修复声明。完整现场flags/snapshot、自然Quest Log与回放、全部剧情连续/平台验收仍缺。protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。无提交/部署，目标保持进行中。


### 2026-10-10 原生对象图片表、图块打包与 NPC 绘制接入

- 上一轮为状态说明，没有实现进展；本轮核对真实工作树后继续此前图片表实现，未重新定义完整复刻目标。新增 extract_object_pictures.py、ObjectPictures 与独立 object_pictures.json/bin，保留原旧 NPC 资源。解析全部 SpriteFrameImage 表、152 graphicsInfo 指针绑定，保留重复图片别名和跨 PNG 来源，原 RedNormal 跑步图片来自 RedSurfRun；护士 bow 原图片编号9对应源PNG第3帧。
- 图块按原 spritesheet_rules.mk 的 mwidth/mheight 转为 metatile→8x8 tile 流，再依据原图片表宽高/索引重建；TownMap PNG横排32x16而原图片16x32，不能直接裁切。所有源图片的索引图块字节与临时编译的原 gbagfx 4bpp 输出逐一相同，最终 --check --verify-gbagfx 通过（assets/recreation-object-pictures-check-final.log）。这是提取/打包证据，不冒称 Game 与 ROM 逐帧像素等价。
- Linux截图后追加全图形调色板审计：5个graphicsInfo的PNG authoring palette与原paletteTag不同（RSMay/WorkerM/OldMan2/TeachyTVHost/UnusedWoman）。提取器按原 sObjectEventSpritePalettes 和 JASC-PAL 为不同颜色创建别名表，4张变体表、14张不同图片；最终875 unique pictures、155 tables、152 graphics、1,845,248 RGBA bytes。WorkerM texel6,11使用NPC_WHITE的57/57/24，而非PNG的82/82/32，新增专项。仍不把静态tag色等同现场palette槽重用、反射、fade全部机制。
- draw_npc 对有graphicsId的对象实际使用原图片表，并按原16px anchor中心计算横向左边界；32x32 Snorlax不再被旧SpriteSheet::npc的16px帧宽截掉右半部。护士bow编号9、Slowpoke/地面道具alias与default-inanimate boulder图片0使用新选择桥；尚沿用旧位移/动作计时选择，Player/NPC/Camera独立动画clock并未接入，不宣称完整动画机制对齐。
- 发现 graphics ID0是Red，不是无图。原 MOVEMENT_TYPE_INVISIBLE 在sprite创建时与其Step0设置invisible，但 Journal仍存在、占位、可交互；端口旧透明sheet偶然隐藏它，新绘制路径会画Red。新增视觉 sprite_invisible 与逻辑hidden分离，模板初始化、显式set_visible/set_invisible和逻辑Save/Continue持久化；legacy absent按movementType默认补值。现有port hidden仍承担旧交互状态，不把此新增字段宣称为完整native36B对象状态或全部隐形对象交互修复。
- 三项Game专项通过0.60s（recreation-object-pictures-app-target-current.log）：完整Snorlax32x32像素及anchor56/64；护士bow/默认inanimate boulder；Journal不绘制但逻辑仍可交互，Continue保持隐形、显式显示后绘制并再保存恢复可见。既有实际A按钮Journal正文测试保留，第一轮完整app2310通过/0失败/11忽略212.00s（recreation-object-pictures-full-app.log）。此完整运行在追加调色板修正前编译，不能当最终版本；最终完整app另启动，日志recreation-object-pictures-full-app-final.log，待补终态。
- 最终完整data446通过/0失败4.20s（recreation-object-pictures-full-data-final.log）；Web wasm exit0 3.18s（recreation-object-pictures-web-final.log）。Linux最终debug-server重建，私有m36副本定位Route12 14,72并清Snorlax hide flag，Continue后对象14,70/graphics109/visible，实际240x160截图已查看，右半部完整。证据recreation-object-pictures-cli/acceptance.json，linux-final.log。这是受控地图检查，不是自然新游戏流程或原ROM同场景像素比较，网页仅编译，未浏览器视觉验收。
- 失败及纠正：初次图片提取直接裁切TownMap失败，改按native规则；原gbagfx make因系统png.h/pkg-config缺失失败，复用已有host libpng头并链接系统libpng/z后原工具编译成功，失败和最终日志均保留。两次辅助读取因firered cwd下重复firered相对路径找不到文件，未写文件，最终使用绝对路径。调色板审计首次猜测object_event_palettes.h文件不存在，实际表在event_object_movement.c，已按真实源解析。
- 未提交/部署。仍缺Game原生动画clock/动作选择与冻结恢复、完整现场flags/snapshot、自然Quest Log事件与输入钩子及Continue回放/UI、全部主支线/活动剧情连续新游戏验收与各平台验收；目标保持进行中。


最终验收补充：调色板修正后的最终源码完整app已exit0，2310通过/0失败/11忽略，205.92s（assets/recreation-object-pictures-full-app-final.log）；包含三项native_picture_bank专项和实际A按钮Journal正文交互测试。最终446项完整data、Web wasm、原gbagfx逐源图块核对及Linux重建截图均通过；receipt见assets/recreation-object-pictures-acceptance.json。所有本轮运行已终止，protected m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前完成的是原图片表/尺寸/静态tag调色板与NPC实际绘制桥，尚无完整独立Game动画clock、自然Quest Log或全部剧情连续验收，目标保持进行中。未提交/部署。


### 2026-10-10 NPC 独立动画 clock 接入与原版 Oak 回调逐帧比对

- 上一 goal turn 为实际进展：原图片表/图块打包/静态paletteTag与NPC绘制，最终2310 app/446 data/Web/Linux通过。本轮继续实际NPC动画状态、动作选择和每帧推进，未将组件对齐等同完成全部动画/剧情。
- Npc新增独立 ObjectAnimation、每帧推进标记、冻结前paused及错误诊断。spawn/Continue从graphicsInfo默认inanimate与当前facing创建sprite状态，Continue不恢复动画cursor/delay/图片phase。Game update外层重置标记；真实held动作在升序physical sprite pass中先callback再advance，已推进的对象不在外层重复推进；其他活动NPC在其现有AI/input流程结束后advance，即使停留在field dialogue。battle/double-battle不补空闲NPC推进。普通AI/Player/effect全部物理回调顺序仍未统一，未宣称完整AnimateSprites调度完成。
- 普通walk/slower/slow/slowest选Go4方向组；Fast/Fast2选8、Faster12、Fastest16，Slide同Fastest仍选择SetStep（除非inanimate）。walk/jump/in-place的动作开始用SetStepAnimHandleAlternation、unpause；落地/原地步结束在本次AnimateSprite之前pause。普通Face/FacePlayer/FaceAway/FaceOriginal用plain SetStepAnim再pause，方向锁定后的visual facing决定方向组。slower AI保持独立clock，不按每隔一回调位移停顿动画；slow in-place按原回调每隔一帧加animDelayCounter。跳跃开始Go4，成对原地跳中途plain SetStep换朝向。
- 更正此前inanimate台账里的事实错误：普通显式Face不是StartSpriteAnim；event_object_movement.c:5276-5282调用受inanimate限制的SetStepAnim。inanimate不禁止直接StartSpriteAnim API，但普通Face动作图片选择仍受限制；NurseBow直接Start20，ObstacleBreak启动1。这次实际Game Face图片行为已按原作分开，旧inanimate专项只测logical facing，不能当作Face动画不受bit限制的证明。
- NurseBow不再仅按48帧FRAME时长结束：原MovementAction_WaitSpriteAnim在callback观察animEnded，frame49的AnimateSprite执行END，frame50下一callback观察结束再PauseSpriteAnim。新专项验证图片0×8/9×32/0×10、49仍held Running未pause、50held Finished/paused。Obstacle图片解释器已运行，但blink/完成仍是旧callback计时桥，需后续对齐END观察与blink起点，未把它记作完整removal时序修复。
- freeze_npc保存原paused并置true，解冻或新held动作发出前还原paused；frozen_frame仅保留旧AI冻结标记/兼容helper，不再作为native图片输出。draw_npc实际读取animation.image与OAM hFlip/vFlip，再走原picTable；增加纵翻绘制。已知native ID如果图片越界不再伪装成旧PNG水平帧。旧npc_picture_number位移选择器删除，前轮护士图片专项改为真正NurseBow动作推进到9帧并逐像素检查bow绘制，boulder默认inanimate真实选择/advance检查0。
- 新 npc_animation_timeline_probe.lua在Pallet state设置原map-scene var2，原脚本/priority50任务/held callbacks/AnimateSprite正常执行，未注入动作或改ROMopcode。248帧3..250导出原9项动画字段，与旧12字段held/coords fixture逐字一致。verify_npc_animation_timeline_rom.py临时复制ROM、核对输入前后hash、严格比较两份fixture，不更新。最终verify exit0；traceSHA25612173d321f2ed49cfc2ccf9b892516f995e2f20d4b719a17db8bb7df991c98a1，docs/regression-npc-animation-rom/oak-animation.csv/README.md与assets/recreation-npc-clock-rom-verified/verification.json。Game新增矩阵逐帧比较全部9字段，248帧完全一致，包括落地paused前保留delay1、换腿和最后frozen。
- 4项native_npc_clock专项通过0.33s（recreation-npc-clock-target-current.log）：原版Oak逐帧矩阵；inanimate时Slide方向/坐标变而动画仍保留Right programme并推进另一腿、Continuephase重建；Face受bit限制/freeze还原paused；Nurse真实END观察。最终native_picture_bank3项通过0.79s（recreation-npc-clock-picture-target-current.log）。后续只调整空闲AI首次face初始化与像素验收helper，最终完整app另跑，待补。
- 第一轮完整app2313通过/1失败/11忽略213.01s（recreation-npc-clock-full-app.log）。失败是player_vs_npc_pixels仍比较旧npc_sheet_frame的logical facing图片，Game实际初始native image为0，Mom首个callback前尚未切Left，旧oracle在两处实际透明像素误判player穿透。两个NPC像素compositor检查helper改用实际native picTable/clock flip/宽度中心anchor；所有原assert（玩家在上方不得赢opaque overlap、NPC必须有赢的像素，反向遮挡/旁边排序）保持。17项the_player过滤通过0.43s（recreation-npc-clock-occlusion-target.log），原失败日志保留，未放宽遮挡标准。
- 最终Web wasm exit0 3.49s（recreation-npc-clock-web-current.log）；Linux debug-server重建，用新私有m36副本实际A拾取原Sapphire script，active采样19callbacks，frame173 inanimate true5,0/num4 cmd1 delay8 paused/image0，frame191仍true/num4 cmd2 delay7 paused/image4，frame192恢复false5,9。19次无动画error，图片集合0/4，三张disabled/continued-leg/restored 240x160PNG已查看。证据recreation-npc-clock-cli/acceptance.json、linux-current.log。这是受控剧情阶段与实际Game动画采样，不是自然新游戏全链或ROM同场景像素等价。
- 编译/工具失败保留：首次纵翻替换命中另一个更早sheet.pixel函数，vflip/fh不存在而check exit101，改为限定draw_actor_flips函数后编译成功；首次fixture cp/mkdir相对cwd重复firered导致include_str缺文件/target编译失败，改绝对路径并清理仅本轮创建的空目录后通过。两次辅助tail/head重复相对cwd找不到文件，未修改源码。首轮ROM采样直接读原ROM，严格verifier后续执行隔离副本且输入hash保持；没有改原ROM/ss1。
- 本轮未修改data，沿用前轮446项数据与原独立CPU解释器证据，不冒称重跑。保护m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。仍缺Player/Camera独立动画clock、完整free-AI/effect物理回调调度、Obstacle原生blink/完成时序、部分特殊动作、完整现场flags/snapshot、自然Quest Log事件与输入钩子及Continue回放/UI、全部主支线/活动剧情连续新游戏与平台验收。未提交/部署，目标保持进行中。


最终验收补充：最终源码完整app exit0，2314通过/0失败/11忽略，210.16s（assets/recreation-npc-clock-full-app-final.log）。包含4项native_npc_clock、更新后3项native_picture_bank与原失败遮挡测试；前轮失败log保留。最终Web wasm、Linux 19callback实际Sapphire动画采样和248帧原版Oak严格fixture核对均通过，三张最终PNG已查看。receipt：assets/recreation-npc-clock-acceptance.json。本轮数据源码未改，446项为此前证据，不冒称新重跑。所有本轮运行结束，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。当前完成NPC独立clock和主要动作接入；Player/Camera及完整free-AI物理排序、Obstacle回调时序、自然Quest Log和全剧情连续验收仍未完成。未提交/部署，目标保持进行中。


### 2026-10-10 砍树、碎岩的原生 END 等待、闪烁与完成边界

- 此前实现轮已修改障碍物回调并启动验证，上一状态说明轮仅报告进度、没有新增实现。本轮核对当前源码与终态日志，完整 app session33568 读取到 exit0，补齐验收证据与台账，不把状态说明视作功能进展。
- ObstacleBreak 不再用图片总时长加32帧提前结束。NPC 持有独立 phase/delay：动作开始按原 SetAndStartSpriteAnim 选择1并 Seek(0)、解除 paused；先等待 AnimateSprite 执行 END，下一 callback 观察 END 并设置 delay32，再下一 callback 才首次翻转 sprite_invisible。最后一次翻转强制隐藏，另等一个 callback 才设置 held Finished。MovementAction_Finish 不置 paused；后续脚本 StepEnd/冻结独立处理。移除旧 elapsed 绘制闪烁桥，render 使用实际 sprite_invisible。
- 原版 event_object_movement.c:7134-7192、9171 对应行为通过原 ROM CPU 实测。新增 obstacle_animation_cpu.c / verify_obstacle_animation_rom.py 与 docs/regression-obstacle-animation-rom/trace.csv、README.md。两种动作各80帧，共160帧，每帧14项动画/可见性/held完成/phase/delay输出严格一致；Game 矩阵逐项比较。树 END25、等待26、首次隐藏27、最后闪烁58、完成59；岩石分别33/34/35/66/67。trace SHA256 a30cd17ba3f832d24d172c433adb6a3529f1551a814a1c9465d5a1226c6c6911。
- CPU 探针使用只读 Pallet state 的隔离 ROM 副本，控制活对象的 RAM held action、sprite data 与动画指针；程序数据来自原 ROM，opcode 未改，直接调用期间屏蔽 IRQ。usingSheet 仅用于图片索引诊断，不是图片拷贝或同屏像素证明。8帧程序在 ROM 有三个字节相同副本，选择第一份不证明符号绑定。严格复现器通过并保持 ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、输入state SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b。
- 最终专项4项通过/0失败(0.46s)，完整 app 2315通过/0失败/11忽略(210.44s)，Web wasm 编译通过(5.68s)。日志 recreation-obstacle-clock-target-final.log、full-app.log、web.log。数据源码本轮未变，446项为前轮结果，没有冒称本轮重跑。Web 仅编译，尚未浏览器画面验收。
- Linux 重建后私有 m36 副本定位华蓝市树前，仅重置 FLAG_TEMP_13，保留已有喷火龙 CUT/徽章；实际 A/YES 走原 Cut field-effect/script，而非直接调用移除动作。58次动画采样、31次 delay<32 的 phase2 采样严格交替隐藏/显示，最终真正移除并保存 FLAG_TEMP_13。first/last/blink_off/blink_on/removed 五张240×160截图已检查。此为受控 Continue 剧情点，不是新游戏自然抵达，也不等同原 ROM 同屏像素；未声称 Linux 自然碎岩场景已验收。证据 recreation-obstacle-clock-cli/acceptance.json。
- 失败保留：首轮8帧程序唯一性假设失败，改为允许字节相同的 ROM 副本；首次探针因该失败缺输入退出2，成功复现器独立重跑。两次 Game 矩阵在59帧仅 held Finished 错，因为测试创建未绑定 object_slot 的 task；诊断后按真实 owner slot/generation/epoch 绑定，未改 runtime 时序或放宽断言。失败日志 target.log、target-current.log 与 ROM initial 目录保留，最终以 target-final 与 rom-verified 计。mGBA 启动 DMA warning 不用作通过证据，逐项输出和 verifier 终态才是依据。
- 汇总 receipt：assets/recreation-obstacle-clock-acceptance.json。protected m36 SHA256 仍 cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。本轮没有提交或部署。剩余 Player/Camera 独立动画 clock、完整 free-AI/effect 回调调度、完整现场快照、自然 Quest Log 事件与输入录制及 Continue 回放/UI、从新游戏覆盖全部主支线/活动剧情和各平台验收；完整复刻目标继续进行中。


### 2026-10-10 隐藏剧情相机的独立动画与原地踏步（验证进行中）

- 上一 goal turn 补齐了障碍物修正的终态验证/台账，为验收进展。本轮实际修改 CameraEventState 与其 held callback：原 SpawnCameraObject 使用 Youngster graphics、movementType FaceDown(8)，只是 invisible=true，并非无动画或 Invisible AI。新增原生 ObjectAnimation 与初始化/推进/冻结备份/错误字段；spawn/Continue 按原 facing Start，Continue 重建 sprite phase 而非恢复旧 cursor/delay。
- 相机 Walk/Slide/PlayerRun/Jump 实际选择方向/速度程序并 unpause，落地在本次 Animate 前 pause；原来被忽略的 WalkInPlace 已执行，Slow 在奇数倒计时增加 animDelay，原地步结束 pause。原地跳中途转向用 plain SetStep。inanimate 跳过 SetStep 但仍运行已有程序；FacingLocked 后用视觉方向选程序。普通首次 callback 执行 face 动画。相机每个实际物理精灵回调后推进一次，wrapper 只补未推进的活动相机；battle 不补推进。其余 Player/free-NPC/effect 调度仍未统一。
- ScriptMovement StepEnd 现在冻结相机并备份 paused；lock/lockall 对已有相机执行原 FreezeObjectEvent 规则，held active 不冻结，发出新相机 held action 先解冻还原，release 对所有相机还原 paused。debug_server_state 新增 camera_objects 诊断，输出真实 phase/image/paused/error/坐标/frozen，未修改用户画面流程。
- 新增3专项，camera 过滤最终21项通过/0失败(3.46s)，包含连接地图多相机/slot复用/碰撞/高程等旧测试。新测试用原 Oak 248帧9字段轨迹验证共用 held 动画；显式确认 Oak/Youngster table 相同。该证据证明通用动作路径，不声称 CPU 采样的是原版相机场景。另覆盖原生 inanimate 后连续滑行和 Continue phase 重建、空闲 face/冻结恢复/32回调 slow WalkInPlace。首次专项2通过1失败是测试假设第一腿图片5，实际 paused cmd1 经 animPos{1,3,0,2}换腿到cmd2、原 GoNorth FRAME6；按原程序与位置表改为6，没有修改运行时或缩小断言。失败 target.log 保留，target-current.log 为最终21项。
- 当前 Web wasm 已通过(5.74s)，app 初步 check 通过(3.69s)。最终完整 app 仍在 session96734，Linux debug-server 实际 Bill PC 流程仍在 session11057；终态待补，不把启动或截图片段当完整验收。Linux 使用私有 m36 relocated SeaCottage4,6、TEMP_2 已进入机器的受控剧情点，实际 A 运行原 CellSeparator 脚本，无直接动作调用。待收齐往返平移、冻结等待、真正移除与剧情完成旗标。
- 本轮 data 未改，446项为此前证据；未提交或部署。Player独立动画/完整free-AI与effect物理顺序、部分特殊动作、完整现场对象快照、自然Quest Log录制/Continue回放、全部主支线/活动连续新游戏与平台验收仍欠，完整复刻目标保持进行中。


最终验收补充：最终源码完整 app session96734 已 exit0，2318通过/0失败/11忽略，245.08s（assets/recreation-camera-clock-full-app.log）；camera专项21项与Web wasm编译(5.74s)通过。Linux session11057 首次真实输入剧情运行 exit0，887次相机采样/8坐标/120未暂停/726冻结，无动画错误，原脚本完成相机移除、写 HELPED_BILL 并清 TEMP_2。截图复查发现首次waiting采集条件只按paused取了出生后的静止画面，并非机器前等待；保留首次成功状态证据及三图于cli/initial-capture，修正采集条件为位置6,4且frozen、pan为移动到6,4，再运行session93146至exit0，同样887次/8坐标通过。最终pan/waiting/completed三张240×160PNG均已查看，确实展示平移、机器前等待与结束。仅修改本轮验证采集脚本，没有改变Game或重复完整回归。最终Linux日志recreation-camera-clock-linux-current.log。

汇总receipt：assets/recreation-camera-clock-acceptance.json；范围说明：docs/regression-camera-animation/README.md。保护m36 SHA256复核仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5；本轮所有验证进程已结束。原版证据仍是通用Oak held动画，未采集原版比尔相机场景CPU/同屏像素。数据446项为此前结果，本轮未重跑；Web仅编译。Player动画及完整调度、自然Quest Log、所有剧情从新游戏连续及各平台验收仍欠，完整复刻目标保持进行中。未提交/部署。


### 2026-10-10 玩家独立动画状态与原版图片表（最终验证进行中）

- 上一轮完成隐藏相机动画并收齐2318 app/Web/Linux验收，为实际进展。本轮实际新增 Game.player_animation/graphics/每帧推进/冻结备份/错误状态，普通输入与脚本 Walk/Slide/PlayerRun/WalkInPlace/Jump/Face 共用原解释器。转身、墙撞、推石原地步和普通走路在动作入口选择程序，结束在Animate前 pause；原地跳中途转向 plain SetStep，ledge启动Go/落地pause。inanimate跳过图片选择但继续既有程序，facing lock按visual direction选方向。StepEnd备份paused、发出新动作/普通avatar动作/释放还原。teleport/fresh warp/Continue重建phase，连接地图保留phase。
- 常规 draw_player 读取原图片表/动画image/h/v flips及原宽高/中心anchor，使用 Red/Green normal/bike graphics，替换普通位移推算。跑步真正选20方向组，原 RunSouth程序9×5、10×3，首次8callback逐图片验证。Surf、Fishing、show-mon toss仍有既有专用绘制桥，DoorWarp入门stage1仍暂留旧task选图；Spin/其他特殊Avatar/完整实际sprite调度与palette槽行为未在本轮宣称完成。普通free player目前在其现有阶段选/执行后由wrapper推进，held player在physical sprite pass后推进一次，尚不是完整所有对象/effects调度。
- 三项初步 native_player_clock通过(0.53s，target-final.log)：原Oak 248帧9项共用held动画矩阵（显式验证玩家/原Oak前20个program相同，此为通用动作证据，不声称CPU采样是原玩家剧情）；原run 5/3图片并逐不透明像素核对当前实际render；禁用动画后滑行与Continue新phase。另将旧 consecutive_walk_in_place 从无owner的engine多指令夹具改为真实queue_script_movement和held Finished边界，保留完整64帧图片断言。
- 首轮完整app2319通过/2失败/11忽略(208.37s，full-app.log)。连续slow夹具只有script_lock_all而没有真实script_lock，普通input dispatcher清了Finished；补真实锁后专项通过0.17s。博物馆真实脚本失败暴露了运行时错误：此前错误沿用NPC首次callback face初始化，玩家MOVEMENT_TYPE_PLAYER实际调用field_player_avatar.c:126-135的NoMovement2，锁定中不应凭空Face。删除隐式玩家Face初始化，保留输入dispatcher/held动作显式选择，保持Start cursor0，未修改博物馆的7/7、2/2逐帧断言。修正后完整app session48239仍在运行（full-app-final.log），此运行早于下述墙撞delay修正，不能冒称最新源码全量结果。
- 复查发现普通slow墙撞最后callback必须先加delay再Pause，同原MovementAction_WalkInPlaceSlow_Step1；修正此前else-if跳过最后加delay的问题。新增32callback矩阵，普通墙撞与真实scripted Slow action每个完整ObjectAnimation状态对照，且最终paused/delay应为true/2。最终4专项当前session58884（target-current-final.log），最终Web当前session34376（web-final.log）；结果待补。最终源码完整app需待专项通过后运行并收齐终态。
- Linux普通pad首次失败不是按键无效：每次step1在debug输入后额外release callback，16次实际推进32callback走两格。保留initial-input/run.py/trace/三图与失败log，改一次Right按键后14次idle：初始press+release为2callback，总16callback、15次采样，私有m36 Pallet8,10向右一格到9,10，图片8/2、无error，保护m36不变。cli/acceptance.json/current.log通过，两张walking/landed已检查（standing待最终补），不声称原ROM同屏像素、Linux跑步/冲浪/钓鱼验收。这份Linux发生在最终删除隐式锁中face和墙撞delay修正前，最终需重建再采样。
- 两次编辑脚本exact anchor失败且均未写源码；初次walk-target编译错误是误用非导出Locomotion路径，改用实际actor.is_running。新专项初次编译引用其他test内的局部layer、usize/u32相加错误，改真实FrameBuffer与显式转换；首张run像素夹具camera偏移也修正使图片在可见区域。首次矩阵215帧被无script_lock的普通Face改成Go5，补与原锁定场景一致的fixture后通过。所有失败日志保留，没有放宽native字段或图片断言。
- 本轮data未变，446项为既有证据；Web初步编译通过16.24s（web.log），不当作最终Web。保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。完整对象快照、特殊avatar动画、完整调度、自然QuestLog与Continue回放、全剧情连续新游戏及全部平台验收仍欠。未提交/部署，目标保持进行中。


验证纠正补充：修正隐式玩家Face之后的较早完整app session48239已exit0，2321通过/0失败/11忽略，221.00s（full-app-final.log），原博物馆7/7、2/2断言保留并通过；此编译早于最终墙撞delay顺序修正，仍不作为最终源码全量验收。最终墙撞32callback完整状态矩阵逐帧已一致，但新增手算delay2断言错误：已由原CPU核对过的ContinueAnim加载FRAME使用duration-1，最后slow延迟增量后正确值为1，而非2。runtime修正保留，最终断言改true/1，4专项通过0.32s（target-accepted.log）。失败target-current-final.log保留；没有把该失败当验收，也不把此手算纠正说成独立原ROM墙撞CPU证据。

最终Web代码编译已通过20.91s（web-final.log），终态exit0。最终完整app session76856正在运行（full-app-current.log），最终Linux debug-server重建/普通pad session96057正在运行（linux-final.log），待补终态。新增docs/regression-player-animation/README.md说明精确覆盖及限制。目标保持进行中。


Linux最终补充：session96057已exit0，最终debug-server重建后实际一次Right输入+idle，15次采样覆盖16callback，(8,10)→(9,10)，首采样GoRight7/cmd2/delay6/image8/unpaused，末GoRight7/cmd3/delay1/image2/paused；无animation error。最终standing/walking/landed三张240×160截图均已查看，证据cli/acceptance.json与linux-final.log。保护m36 hash保持。四专项和最终Web均已通过；最终完整app session76856仍运行，receipt暂标running、不当作完成。先前delay2手算说明由后续true/1解释替代，全部历史失败保留。


最终验收补充：最终源码完整 app session76856已exit0，2322通过/0失败/11忽略，213.58s（assets/recreation-player-clock-full-app-current.log），包含最终墙撞delay顺序与32callback全状态矩阵、原博物馆断言、真实ScriptMovement两段slow64帧、玩家原248帧共用held轨迹、原run5/3图片/渲染及inanimate/Continue。最终四专项(0.32s)、Web wasm(20.91s)、Linux重建后15采样/16callback真实Right步行与三张最终PNG均通过；receipt已从running更新passed，Game源码SHA256与启动最终验收时一致。所有本轮验证进程已终止，保护m36 SHA256仍cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。

范围仍为玩家普通/主要held动画与normal/bike原图片绘制；原ROM证据为共用Oak held字段，不是原版玩家场景或跑步同屏CPU/像素。Surf/Fishing/show-mon/其他special avatar与DoorWarp选图桥、完整free-player/NPC/effect回调调度、完整现场对象快照、自然QuestLog/Continue回放、全部剧情从新游戏连续与所有平台验收仍未完成。本轮data未改，446项为旧证据，没有新重跑。未提交/部署，完整复刻目标继续进行中。证据assets/recreation-player-clock-acceptance.json、docs/regression-player-animation/README.md；首轮/手算/夹具/采集失败均保留。


### 2026-10-10 冲浪原生动画与速度修正（验证进行中）

- 上一轮仅报告进度，没有新增实现。本轮继续此前未验收的 Surf 改动；核对原版 field_player_avatar.c:510 的 PlayerWalkFast，水上一步改为8回调，B鞋不设置冲浪dash；旧16回调瀑布夹具初步6通过/1失败，改初始步进8后原水流6回调/半格断言保持并通过。
- 骑乘 graphics 选择Red/Green Surf原图片bank，实际图片/翻转来自player_animation。上下水直接Start20..23（不受inanimate SetStep限制），发出动作当帧执行首jump回调；第32回调pause保留delay1，下水保留骑乘图片/blob直到下一任务回调切normal并清理，上水下一回调face。逻辑actor坐标仍在落地提交，不等同原InitJump开始shift；完整调度和自然原版Surf任务采样仍待。
- 新 surf_jump_animation_cpu.c 与 verify_surf_animation_rom.py：8原版held action ×40回调/320行，每帧15字段包含图片/动画、held完成/step、sprite位移和高弧。严格verifier通过，trace SHA256 4ae7f965871c4ef3012aae37d3e910cdae578d51a895bf7ac425c894b77863d9；ROM/state输入前后hash保持。只控制现有Pallet对象RAM/action/动画table，用原ROM程序与callback/AnimateSprite，无opcode补丁；usingSheet用于图片索引，不证明自然Surf任务或同屏像素。证据docs/regression-surf-animation-rom与assets/recreation-surf-clock-rom-verified。
- 初探针将原sprite.h的0x20/0x22/0x24/0x26坐标偏移误写20/22/24/26，最初xyz全0无效；发现后改32/34/36/38重新采样，只将corrected trace入fixture，原输出保留。Game矩阵对前32回调15字段逐项一致，清理断言初次因mount四方向落点有陆地失败；移到海中后dismount在海中触发update_surfing再骑乘而失败。改受控mount海中、dismount陆地四方向且保留真实Route19岸边input流程，不修改runtime绕过on_arrive，也不放宽字段。失败target-current/target-final保留，最终target-accepted在运行。
- 本轮完整app/Web/Linux尚待最终验证，不冒称2322前轮结果覆盖当前Surf改动；data446仍此前证据。没有提交/部署；目标继续进行中。


验证补充：target-accepted仍7通过/1失败，因为Route19预设“陆地”坐标并不适合四方向清理；最终controlled dismount用Pallet8,10四向陆地，mount用Route19海中，矩阵32回调15字段和33清理断言8case通过。surf过滤最终8通过/0失败1.51s（target-land.log），真实Route19海岸input测试未改为受控调用。Web wasm exit0 3.77s。完整app session42919仍运行，不当作通过。

Linux session70751岸边A未触发任何dialog/script，保留initial-a记录并Ctrl-C结束（finally关闭Game），待修复原GetInteractedWaterScript的EventScript_UseSurf入口。改用真实队伍菜单KRABBY第4槽SURF；首次session50809因未等待party entry fade-out而断言失败，保留initial-menu-fade.log，采集脚本等待40回调后通过。最终session22668 exit0：218采样，无动画error，mount20/pic9、dismount21/pic10、原8callback水上一步、回岸后normal；shore/mount/surfing/dismount/landed五PNG均已查看。private m36副本，仅重定位，不改已有party moves/徽章；protected SHA256保持。不是新游戏或原版同屏比较。receipt暂标full-app-running：assets/recreation-surf-clock-acceptance.json。没有提交/部署，目标继续进行中。


首轮完整app session42919 exit101：2320通过/3失败/11忽略214.55s（full-app.log）。三个失败route3_route4_connection_roundtrip、fuchsia_city_koga、celadon_fuchsia_west_loop皆偏一格；核对原overworld.c:878-895表明GetAdjustedInitialTransitionFlags在surfable入口自动Surf。连接夹具含水格，旧固定16推进在8速下多走一格，不是运行时连接坐标错误。仅这三组fixture按当前g.surfing选择8或STEP16，每个原map/tile断言保持；native速度不回退。route3_route4专项1通过0.32s，fuchsia过滤4通过0.71s（connection.log、fuchsia.log）。最终完整app session26314仍运行（full-app-final.log）；receipt更新full-app-final-running。Web/Linux成功对应相同runtime，最后只改tests。本轮目标进行中；岸边A Surf询问入口缺失、waterfall原脚本问询桥、特殊avatar与逻辑jump起始coords、完整调度及全剧情/平台验收仍欠。


最终验收补充：完整app session26314 exit0，2323通过/0失败/11忽略，246.98s（assets/recreation-surf-clock-full-app-final.log），包含全部原落点连接断言、8case原Surf15字段与第33回调清理、真实海岸/party/瀑布测试。8专项、原ROM320callback严格verifier、Web wasm3.77s、Linux218采样真实队伍菜单及8callback水上步/下水均通过；五PNG已查看，protected m36 hash保持。receipt源码hash核对后更新passed，所有本轮会话已终止。Web仅编译，data446旧证据没有重跑。本轮完成Surf图片clock/速度与上下水动画边界，仍缺岸边A询问入口、自然原版任务/像素、逻辑起跳坐标及完整调度、其他特殊Avatar、QuestLog、全部剧情连续新游戏与各平台验收。未提交/部署，完整复刻目标继续进行中。


### 2026-10-10 岸边A按钮Surf原脚本入口（验证进行中）

- 上轮完成Surf动画/速度，2323 app通过，为实际进展。本轮核对原field_control_avatar.c:599-613与data/scripts/surf.inc，新增原EventScript_UseSurf/CurrentTooFast engine roots，经现有extract_object_scripts.py提取完整closure。实际A dispatch放在NPC/bg/furniture之后；FAST_WATER且PartyHasMonSurf先拒绝，不要求徽章；普通Surf要求BADGE05、party/not-surfing、既有shore/elevation predicate。原文本/YESNO/checkpartymove/昵称buffer/fieldarg/release/end均走现有executor，不另建简化询问。
- run_field_effect实现FLDEFF_USE_SURF，start音乐+已有task，direct入口hold0/fade16，去除party返回黑屏/淡入；party入口仍走既有fade。UseSurfEffect1真正freeze非player NPC/Camera sprite animation（held active不冻结），结束解冻并face。
- 3项surf_interaction真实A测试通过0.58s：B取消并release不骑乘；YES+正确KRABBY槽1/原used文本/完整效果；无badge、无move、已骑乘、面对陆地不触发；Seafoam fast-current无需徽章优先拒绝。补taskfreeze/restoration后surf过滤11项通过0失败1.57s（target-final.log），包含原8case15字段fixture与海岸party/瀑布旧测试。完整data446通过3.15s，本轮真正重跑（data.log）。
- 提取器重跑另改变triggers/map_references中的旧Cinnabar拼写别名、HoOh记录，属在途已有数据，已从本轮before快照精确恢复；objects仅engine根改变，全部9既有engine entries逐JSON核对不变。before快照、extract.log保留，不声称全仓库--check一致。旧测试对FLDEFF_USE_SURF“不支持”断言改实际支持且direct hold0/fade16，FLASH不支持断言保留。
- 完整app session80166、Web session20466、Linux session77137已启动，待终态。Linux私有m36 Route19岸边现有KRABBY SURF/徽章，不改原存档，计划真实A询问/B取消/YES/used文本/水上8callback/返回下水。receipt暂verifying，docs/regression-surf-interaction/README.md注明证据范围。未采原ROM自然A/YES任务或同屏像素；既有shore predicate仍不等同完整GetCollisionAtCoords，QuestLog、起跳logical coords、toss/完整scheduler、所有剧情连续新游戏及平台验收仍欠。未提交/部署，完整复刻目标进行中。


验证补充：Web wasm session20466 exit0 4.14s，data session39954 exit0 446项3.15s。Linux初次session77137 exit1不是取消逻辑失败：截图文字只到“Would you like to SURF”未画YESNO，trace shown52/53，固定200callback不够当前文字速度，B用于跳过文字而不是取消。保留initial-printer/run/trace/prompt/linux.log，只改采集等待400callback，不改游戏。最终session66967 exit0：178动画采样无error，实际A→原深蓝水询问+YESNO→B取消→再次A/YES→KRABBYAAAA昵称usedSURF→无菜单淡入的mount→8callback水上步→返回/Up下水，最终Route19(15,13)normal，所有script/dialog结束。prompt/cancelled/used-surf/mount/surfing/dismount/landed七PNG均查看。protected m36 SHA256保持cce63e66e30329a10794310c56bfbd088a2d43c5b2f12f73bed6e3f5baefc0b5。full-app session80166仍在运行，receipt暂full-app-running，不把启动或阶段通过当全量验收。


最终验收补充：完整app session80166 exit0，2326通过/0失败/11忽略，230.03s（assets/recreation-surf-interaction-full-app.log），包含原Surf 8case15字段、三项新interaction、所有原连接/party/剧情回归与修改后的实际field-effect支持。源码SHA与启动验证时一致，receipt更新passed：assets/recreation-surf-interaction-acceptance.json。最终11项Surf专项、完整data446、Web wasm4.14s、Linux178采样A询问/B取消/YES完整上下水与七张PNG均通过，所有本轮session终止。未采原ROM自然A/YES场景CPU或同屏像素；仍缺完整collision谓词、特殊toss/其他Avatar动画、起跳logical coords与全部调度、自然QuestLog/Continue回放、全部主支线/活动连续新游戏及各平台验收。本轮未提交/部署，完整复刻目标继续进行中。


### 2026-10-10 原版攀瀑询问与WalkSlower任务边界（验证进行中）

- 上轮完成岸边Surf原脚本，为实际进展。本轮去掉A-waterfall早于NPC/bg的notice/direct-effect桥，GetInteractedWaterScript在Surf/current分支之后、NPC/bg/furniture之后，用BADGE07与SurfingNorth分派EventScript_Waterfall或CantUseWaterfall；无WATERFALL由原checkpartymove跳CrashingDown。新增两engine roots来自原field_moves.inc，existing engine/非engine JSON逐项不变；触发/引用数据从before快照恢复，保留在途旧Cinnabar/HoOh数据。run_field_effect接FLDEFF_USE_WATERFALL，原询问/B取消/YES/昵称used文本/release走executor。
- 原UpdateWalkSlowerAnim与此前原ROM slower.csv证实16th pixel在31回调完成，不是旧WATERFALL_STEP_FRAMES32。攀瀑发出WalkSlower方向程序并同帧先移动1pixel，后续隔帧移动，31落地pause，下一task回调观察完成再续下一格或结束；最后任务解锁回调仍占field，不吞pad。8格抵达原坐标13..20，每格间隙31断言替代旧31..33容忍。逻辑coords仍落地提交，未冒称完整native ObjectEvent/Task调度。
- 初waterfall2专项0.29s通过；加取消/非North拒绝与31callback逐像素native slower fixture+Sprite animation/pause测试后4专项通过0.32s。最终31状态：Surf program5/pic1，frame31 paused/delay30，下次task先move第17pixel；顶部31pause、下一callback结束。此为共用原移动CPU fixture与图片程序证据，不是原瀑布自然场景CPU。data446通过3.15s，Web较早源码4.42s通过。
- Linux初session56595断言gfx2失败；最初推测起点17,21非水，随后逐map.bin/attributes解析证明16..18列y21确为MB_POND_WATER0x10/elevation1。真正缺陷是Continue/enter_map已derive surfing却未同步player_riding/blob/bank。修正update_surfing相等分支也同步骑乘与blob，地图加载之后调用并在gfx改变时reset clock；到陆地清骑乘与blob。新增男女Continue水池/原Surf gfx2/9及离水正常bank测试。初avatar失败log/trace保留initial-avatar，未改map素材或原m36。
- 修正avatar后4专项0.49s通过（target-avatar.log），新增Continue测试target-accepted session41938仍运行；较早完整app session6199仍运行，不代表最新avatar源码；Linux重建后session32095在执行真实A/B取消/YES/攀瀑私有m36。最终完整app与Web需再验。未提交/部署，完整复刻目标进行中。


验证补充：新增Continue男女测试后5项专项通过1.12s（target-accepted.log）。首完整app session6199 exit0 2328通过/0失败/11忽略236.11s，为avatar同步之前源码，不冒称最终。avatar同步后的Web session84863 exit0 3.29s，第二完整app session46793在full-app-final.log运行。Linux session32095 exit0：真实base水池Continue立即Surf gfx2/Up image1、A询问/B取消/YES、HORSEA昵称used、334采样攀8格至17,13，输入m36 hash保持。

五PNG检查发现实际渲染问题：climbing时人物在瀑布中而blob仍固定底部，pre-blob保存此状态/trace/acceptance/log。原field_effect_helpers.c:1046-1073 CreateBobbingEffect在BOB_PLAYER_AND_MON每Sprite回调同步blob x/y到player；get-on/off BOB_MON_ONLY才固定水面。draw_surf_blob现按player px/py逐像素跟随骑乘，仅surf_effect/stop_surf时使用blob水格；Waterfall overlay推进blob clock，之前被overlay门槛停住。新增全opaque图像位置与下水固定位置对照，6项最终waterfall专项通过1.16s（target-blob.log）。Linux重建后session50882重新采集，最终完整app/Web仍需重跑最新blob源码，receipt暂verifying-after-blob-fix。没有把初截图问题当验收通过，所有失败/旧成功范围保留。docs/regression-waterfall-interaction/README.md。


最终源码验证补充：第二完整app session46793已terminal exit143，没有test result，不记为通过，原因未证实（frlg.close仅terminate其自身proc）。先前描述“在运行”由此终态替代；日志保留full-app-final.log。最新blob源码Linux session50882 exit0，334采样完整A/B/YES攀至17,13，climbing/completed两PNG重查确认blob与player同行，之前三prompt/cancel/used仍已查看且未变，protected hash保持。最新完整app session31275运行full-app-accepted.log，最新Web session54955运行web-accepted.log。receipt标final-full-running；启动重验依据为已改blob源码和旧handle明确143终态，不因观察超时重启。没有提交/部署，目标进行中。


最终验收补充：最新源码完整app session31275 exit0，2330通过/0失败/11忽略，233.42s（assets/recreation-waterfall-full-app-accepted.log），包含新三项waterfall取消/31callback/Continue、blob全opaque像素测试及全部原Surf/party/剧情回归。最新Web session54955 exit0 1.96s（web-accepted.log），6项waterfall专项1.16s、完整data446项3.15s均通过。Linux最新blob版session50882已exit0，334采样真实A/B取消/YES/HORSEA used攀8格到17,13；五最终prompt/cancelled/used/climbing/completed PNG已查看（后三种旧/新climbing前后证据保留），blob确实跟随。protected m36 hash保持，receipt源码hash与启动时一致，更新passed：assets/recreation-waterfall-acceptance.json。所有本轮session已终态；第二full143没有结果，不作为通过。

当前实现范围为原攀瀑交互脚本/31回调动作与任务完成边界、map-entry/Continue骑乘图形及blob恢复、骑乘逐像素blob跟随与clock；仍缺原自然瀑布场景CPU/同屏像素、原起跳/步进logical coordinate时点和全部对象任务调度、其他special avatar、完整水边collision（仍有直接步行入水兼容）、自然QuestLog及Continue回放、全部主支线/活动从新游戏连续与平台验收。没有提交/部署，完整复刻目标继续进行中。


### 2026-10-10 水边碰撞原版顺序与实际Surf导航（验证进行中）

- 上一轮仅核对并报告进度，按goal审计为no-progress；本轮恢复在途水边碰撞修正。Collide移除party knows Surf绕过碰撞，统一FieldCollision先raw collision/undefined/连接/单向阻挡，再cached elevation，再对象；方向behavior使用virtual grid。岸边Surf询问要求cached3及ElevationMismatch，StopSurf仅转换ElevationMismatch且目标3、当前位置无active兼容高程对象（包括invisible）。未声称完整native range/camera任务限制。
- 新3项water_collision测试通过0.33s：会Surf也不能步行入水，实际A/YES后8callback水步；hard collision先于高程，高程先于对象，缓存高程/0/15；hard wall/invisible shore object/Seafoam单向阻挡不可下船。最初surf过滤12通过1失败（旧AlreadySurf夹具直接走水），改为合法水上map entry，最终13通过0失败1.29s。旧elevation测试改实际A Surf且保留raw碰撞断言，1通过0.26s；Seafoam outlet原raw可走断言改ElevationMismatch+Surf转换，其负向bank断言保持，5通过0.43s。
- frlg.nav_to(water=True)不再假设party Surf允许步行入水：真实face/A原询问script后等待上下水动作，水路小步闭环防8callback超走；debug_server_state添加surfing/water_action观测，不添加调试状态注入。BFS水路规划仍仅候选，实际HM拒绝视为失败，不能warp绕过。
- 完整app session28328、Linux私有m36 Route19闭环session22580已启动；Web session8543 exit0。最终app/Linux仍待验证，所有启动/局部通过不视为最终验收。无data变更/重跑、没有提交/部署，完整复刻目标仍进行中。

验证补充：Linux session22580 exit0，实际pad步行入水拒绝→water=True导航实际A确认Surf→准确15,16→回岸15,13完整清理，三个PNG均已查看；没有修改existing party/moves/badges。Web5.79s通过。full-app session28328仍live，无结果；运行后仅修改源码注释，不改变行为。receipt暂full-app-running并钉住runtime/driver SHA；docs/regression-water-collision/README.md记录native范围/fixture迁移/实际运行限制。没有提交/部署。

最终验收补充：完整app session28328 exit0，2333通过/0失败/11忽略，226.30s（assets/recreation-water-collision-full-app.log），覆盖3项新增collision及既有Surf/连接/party/剧情回归。最终Surf13、elevation1、Seafoam5专项，Web wasm5.79s与Linux真实pad/A Surf/精准水格/完整回岸通过，三个PNG已查看。源码只有验证启动后注释调整，runtime/driver SHA核对一致；receipt更新passed。protected m36 hash保持。所有本轮会话terminal，没有提交/部署。

当前完成碰撞优先级、移除party Surf步行绕过、缓存高程询问及invisible对象上岸限制、导航实际HM转换。仍缺native movement range/camera全部限制、原自然水边场景CPU/同屏、完整对象/任务/特殊Avatar、QuestLog自然录制与Continue回放、全剧情从新游戏连续及全部平台验收；完整复刻目标继续进行中。


### 2026-10-10 Quest Log原ROM动作录制CPU矩阵

- 上轮水边碰撞完整2333通过并完成Linux/Web验收，为progress。本轮从实际Game审计确认quest_log仅保存SceneBank，未持有RecordingScene或自然field-input捕获，Continue无回放owner；CutRecording、StartRecordingInputsAfterDeferredEvent、SetUsedPkmnCenterQuestLogEvent仍空操作。现有module通过不能证明实际回顾可用。
- 新quest_log_actions_cpu.c执行原BPRE Thumb函数，15阶段采完整256-byte action buffer及index/delay/state：初始face/input、tick3、face去重/新face、lock阻止tick/player/NPC、lock期间masked input与nextdelay1、显式duration绕lock、graphics绕lock、unlocktick、NPC、重复walk、32满缓冲tick停止。源码与retail反汇编核对routine地址；lock实际0x03000f9c，最初编辑时占位0x03000e3c已在第一次运行之前纠正，没把错误地址采样当证据。
- 临时审计checkout无ELF/map且系统无ARM objdump；system Python无capstone，记录初尝失败，使用隔离/tmp/firered-quest-log-disasm venv装capstone仅作本地反汇编。初受控probe直接加载existing ROM/state，无ROM地址写入；后strict verifier必须隔离ROM/state副本，前后校验输入hash。ROM/state及protected m36均hash保持。
- verify_quest_log_actions_rom.py重采15阶段、逐CSV及256-byte bin严格匹配，另断言原mask0x00ff00f3和duration原bytes，通过。新Rust测试每阶段逐active action数据/时长/type及index/delay/state与CPUfixture一致，quest_log过滤29通过/0失败0.00s（assets/recreation-quest-log-actions-target.log）。证据docs/regression-quest-log-actions-rom，最终原采样assets/recreation-quest-log-actions-rom-verified。
- 本轮增加原ROM证据与回归测试，未改runtime，未重跑全量app/Web/Linux，不冒称新完整验收。仍需把精确live对象snapshot/事件policy/自然输入与movement/gfx录入Game，再接Continue状态回放/UI及恢复最终save；其他special avatar/全部任务调度、全剧情新游戏连续及平台验收仍待。无提交/部署，完整复刻目标继续进行中。


### 2026-10-10 Game侧Quest Log场景状态备份接口

- 上轮新增15阶段原ROM动作录制CPU证据与29项回归，为progress。本轮核对actual Game存储：完整ObjectTemplates/FlagSet/VarStore已有，尚无全部native object flags/playerCopyableMovement、实际warpId及100-byte rematch owner；不能把其缺失状态默认为0冒称准确现场。
- 新capture_quest_log_scene_state连接Game实际map_numeric/保存logical coords、64slot模板、288flags/256vars与party/14-box occupied count；先prepare原MON_COUNTS/4 rematch words/layout vars再capture。调用者必须提供native warpId、16 exact ObjectState及100 rematch bytes，避免sprite插值、目标坐标guess warpId或trainer-name readiness list替代原array。参数无效在所有save vars写入之前拒绝；此方法不做event admission、不创建scene、不改history。
- 新Game测试：2party含HP0和egg、3PC含egg、dex为空，count2/3；rematch0/15/16/63打包且64/99不入备份；signed template(-5,9)、temp VAR与special VAR_RESULT、全部flags/vars/templates与supplied objects保留，start type1/2与warpId5/-1；invalid type前后native vars完全不变，history空。exact objects来自先前Pallet原bin，仅证明传入记录不丢失，不是当前test Game的自然对象快照或完整原scene字节比较。
- 单项target1通过0.30s；全部quest_log过滤31通过0失败0.33s（assets/recreation-quest-log-scene-owner-all.log），Web wasm exit0 2.16s。本轮没有重复完整app、Linux自然recap或data测试；2333前轮完整结果未冒称新增入口验收。docs/regression-quest-log-scene-owner/README.md。
- 场景状态备份接口已完成，但自然Gameplay尚不调用；必须继续实现精确对象/warp/rematch owners与事件录制lifecycle、动作/输入hooks、Continue回放UI和最终save恢复。没有提交/部署，完整复刻目标继续进行中。


### 2026-10-10 原生warpId与电梯目的地保存（验证进行中）

- 上轮完成Game scene状态备份接口/31QuestLog tests与Web，为progress。本轮将location.warpId接入真实Game事件、coordinate entry和SaveState。动画发起保存target id，到map switch之前一直保留source id，进入目标map前更新以供map scripts/QuestLog capture读；门/fade/stairs/fall/escalator/direct event共享路径，普通coordinate/connection/heal/fieldmove/ferry为-1。Continue保留ID和当前pos，legacy absent不猜入口。
- script formatwarp支持map-only、ID-only、XY、ID+XY；validID优先，其后validXY，再center，native signed-byte转换。dynamic origin取真实source event index，目标warp dynamic return时记录，不依赖Elevator字符串。新保存originID/selected dest/id，Continue不丢已选楼层；原SetWarpDestinationToDynamicWarp仅copy，旧consume行为改保留，下一次dynamic entry覆盖selection，newgame清旧数据。Game仍是两字段origin/selection表示，不声称原WarpData整体字节一致。
- 初命令误在repo root跑cargo exit101/no Cargo.toml，保留target.log，切firered正确cwd后原warp24通过2.31s。新tests首次25通过1失败：误把Route1 north预期Pallet，实际events up Viridian offset-12/down Pallet0；修正预期且metadata=-1断言保留，26通过2.35s。旧dynamic consumed断言依据原overworld.c复制不清除改为Some，地图/落点断言保留。最后统一dynamic origin validID坐标优先、强化新return位置断言后启动最新全量，不能把早target当最终源码验收。
- data新增optional metadata/legacy/signed范围测试，447通过0失败3.12s；Web最新20.45s通过。Linux session5357 exit0：私有m36只重定位Pallet6,8，真实Up进门4,8/ID1，80callback map-switch身份检查，walk4,7/save/Continue仍4,7/ID1，实际出门Pallet6,7/ID0，五PNG已查看、无animation error，protected m36 hash保持。不是fresh-game或原CPU同屏。
- 最新full app session2833仍live，在assets/recreation-warp-identity-full-app.log；未冒称完整通过。所有其他session已terminal。docs/regression-warp-identity，scene-owner当前文档更新warpId来源。无提交/部署，完整复刻仍进行中；精确objects/rematch owner、自然QuestLog录制/Continue回顾和完整剧情/平台仍欠。

最终验收补充：完整app session2833 exit0，2337通过/0失败/11忽略，207.18s，包含最新dynamic origin ID优先落点、全部formatwarp与door/Continue metadata、scene-owner capture以及既有全剧情/战斗回归。原26target是final consolidation之前的范围，最新完整suite覆盖最终source；data447与Web20.45s/LINUX实际5stage80callback/5PNG通过。source/save SHA核对一致，receipt更新passed，所有本轮会话terminal，没有提交/部署。

本轮完成实际地图入口warp身份、可保存的动态origin/选层目标及ID、原macro形参形式/索引优先级、QuestLog从Game取warpId；Game仍没有完整原WarpData字节owner与自然QuestLog录制/ContinueUI，exact live object/rematch以及全任务调度/特殊Avatar/全剧情新游戏连续/全平台仍待，完整复刻目标继续进行中。


### 2026-10-10 原版再战六槽数据与实际队伍选择（验证进行中）

- 上轮只是进度核对，为no-progress；本轮恢复再战修正。新extract_native_rematches.py保留221行全部六trainer槽、SKIP和终止0，原版ROM唯一地址0x0845318c整表3536byte一致，包含map group/num；table SHA256 5ed90d881a855d70c7873f89c7ec1ae497a2121baf9d9add233eb6d48ec48692。前序首次probe错读trainers.h无法找BEN常量，改opponents.h后通过，本轮再次--check/--rom通过。不是原自然VS SEEKER任务时序证据。
- NativeRematches按个体trainer击败flags与原selected-tier单次剧情gate选队，保留SKIP；Game脚本再战及A交互fallback均改用原规则，ShouldTryRematchBattle从rematch_wins改读base defeated flag。旧win计数保留统计，不决定这两条开战路径。BEN slot2 SKIP/slot3 Fuchsia；CHAZ slots1..4 SKIP/slot5 RS-link gate，原旧注释错误已修。
- TrainerRematches新严格100-byte/local-ID类型，完整serde及错误长度拒绝，尚未接入Game/Save owner；不能冒称待再战状态可Continue。data449通过0失败3.13s；初app rematch五通过0.60s后新增实际CHAZ script gate/zero-wins选CHAZ_2测试，最新full app session17021仍live，Web session待终态。docs/regression-native-rematches。没有提交/部署。
- 剩余native100slots自然owner/随机响应/可见7x5/无eligible保留charge/地图reset及100step过期/response与idle tasks；目前vector ready和开战前consume尚在，QuestLog自然录制/Continue回顾、全部对象/任务/全剧情连续/全平台仍待。完整复刻目标继续进行中。


最终验收补充：full app session17021 exit0，2338通过/0失败/11忽略241.88s，覆盖CHAZ实际script slot5 gate/zero-wins选CHAZ_2及BEN完整各剧情gate/击败flags/误导wins99；data449通过3.13s、Web session39430 exit0 8.42s，原221row/3536byte verifier通过。source SHA与测试期间一致，protected m36/ROM hash保持；git diff --check通过，receipt assets/recreation-native-rematches-acceptance.json标passed（范围仅六槽数据与实际队伍选择，不包含native readiness owner/task时序）。所有本轮session terminal，没有提交/部署或新Linux视觉运行。下一步100 local-ID自然owner及Save/Continue/过期/切图/随机响应，完整复刻仍进行中。


### 2026-10-10 VS SEEKER native local-ID状态owner与保存（验证进行中）

- 上轮六槽原数据/实际开战队伍已完整2338通过，为progress。本轮Game移除ready-name Vec，使用100-byte TrainerRematches/local ID；SaveState保存全部raw100及high-byte expiry，legacy absent默认0，Continue独立map路径保留；正常warp/connection clear全部raw、CHARGING/high但保留low charge，新游戏清旧数据。QuestLog capture从Game owner读raw100，不再caller传入（exact16 objects仍需要caller，未自然录制）。
- VS用原7x5 logical范围/active当前map+live slot，未打过不抽RNG，fought/candidate每instance抽Random()%100，29 NO/30 YES，duplicates先抽再沿用首visible答复，接受后标记当前map同trainer offscreen实例。无eligible保留charge/RNG/raw，拒绝不清旧raw；回应YES设CHARGING/high0，use后low0。实际on_arrive步进high到100即清所有状态，与bag是否持有独立。Script owner/local-ID及VAR_LAST_TALKED check，开战不consume，victory清匹配实例及LastTalked。
- 初compile ObjectEvent index误传owner API E0308，第一次修正误cwd未编辑，第二compile仍101；corrected编译运行后4pass/2fail：second NPC没live slot，Continue面对Down单Right是turn且未等step。修fixture实际spawn/reset slots、Right facing+20callbacks，保留所有旧范围/coords/state断言；最终6pass0fail0.80s。data449通过3.11s，Web session64148 exit0 7.51s；full app session60266、Linux session41245 live，不能提前视验收。Linux actual CALVIN base战/VS真实bag use/SaveContinue目前ready/continued已采，100实际步仍运行。docs/regression-rematch-owner。没有提交/部署。
- 仍缺原use field-effect任务与15/16/11 beeps/48responsewait/NPC responses/raised-hand idle及随机face-reset draw；目前state规则不声称这些native task RNG/timing一致。propagate/clear使用current NPC instances，未完整未spawn template owner。QuestLog exact objects/自然动作/events/Continue回顾、全部task/avatar/全剧情连续/全平台仍待；完整复刻目标继续进行中。


验证补充：首full session60266 exit101，2340通过/1失败/11忽略213.37s；唯一golden diff明确st.trainer_rematches/st.vs_seeker_ready_steps缺失，新baseline仅补zero100/high0，逐record去除两新key验证全部旧值完全相等，原断言保留。golden专项session52887 exit0，1通过5.87s。最终full session94177在运行full-app-accepted.log，尚无结果。
Linux初session41245 exit1，actual CALVIN base fight/真实bag use已接受raw local3/6且SaveContinue保持，之后误选30,11 raw#墙导致BFS拒绝；保存日志/trace并finally关闭Game。新resume session41814 exit0，从已保存ready状态继续，不重跑初战，grid选择29,11↔28,11相邻可走lane；exact总steps增100、charge100/high0/raw100全0，无animation error，ready/continued/expired三PNG已查看。原m36只有私有副本重定位，原party/moves/badges/defeated flags未注入。receipt仍final-full-app-running；no commit/deploy，完整目标进行中。


最终验收补充：最新full app session94177 exit0，2341通过/0失败/11忽略232.83s，包含100slots/high SaveContinue/real-step expiry、RNG范围及duplicates、CHAZ/CALVIN实际script/胜利清状态、QuestLog Game-owned rematch capture和修正metadata golden。data449/3.11s、Web7.51s、golden target1/5.87s与Linux session41814实际100step/SaveContinue均通过；ready/continued/expired三PNG已查看，raw3/6从ready到Continue保持、期满raw100全零，protected m36/ROM保持。source SHA与测试启动相同，receipt passed，所有本轮session已terminal。

剩余原VS任务/idle/reset movement与其随机draw、全部template owner、自然QuestLog/Continue回顾、全部task/avatar/全剧情连续/全平台仍待。后续也应审计非runnable A fallback的LastTalked赋值、普通胜利与native rematch callback清理边界，当前主要通过compiled owner/script及现有instance匹配；本轮测试不作为所有trainer callback全覆盖。没有提交/部署，完整复刻继续进行中。


### 2026-10-10 Trainer finish原template清理与rematch callback边界（验证进行中）

- 上轮100槽owner完整2341通过并完成Linux100真实步，为progress。本轮核对原battle_main.c HandleEndTurn_FinishBattle在所有trainer outcome、BeginFastFade之前调用ClearRematchStateByTrainerId；CB2_EndRematchBattle才非defeat额外清LastTalked。移除旧胜利后live-NPC扫描/无条件LastTalked clear，改读取当前mutable templates的normal/buried type与实际script指针/native table行，未spawn也clearlocal槽；每match保留原被丢弃Random()%4 draw，active对象/模板写cardinal movement type。
- 新extract_trainer_script_ids.py从原ROM script+2/+3读取raw flag。初raw-clone null pointer assert失败且未写asset，原native header load会resolveclone，修读target header script后434template/434pointer、2clone-union无symbol rawIDs库存通过--check；asset SHA256 4f6f4b15254124e2e60b6076c351cf9328ec7f5cb521465d6a316f85c853ab3c。不是原自然battle callback CPU采样。
- 新rematch callback bool独立party ID，脚本和A fallback均识别single/double；普通callback不误清stale LastTalked，非defeat rematchcallback清该槽；A交互即记录numeric local-ID，不依赖runnable script。其他battle entry/Continue清transient marker。Doubles使用现有finish边界，原double fade仍欠。
- 初5target0.80s通过、expanded7/0.81s通过，最终8/0.81s通过（含unspawned mutable BEN->CALVIN pointer两个槽+2draw一次、won/lost/drew beforefade、normal/rematch单/双callback、实际A fallback stale99保留）。data450/3.08s通过。full app79214/Web57249/Linux9580 live，未当作通过；Linux复制上轮真实ready只读checkpoint、实际Calvin rematch/另local3保留/SaveContinue。docs/regression-rematch-callback。没有提交/部署，完整目标进行中。
- 仍欠原use/beeps/48frame/NPC response/raised-hand tasks、FaceDown下一callback dock及inactive fallback/全部movement native flags、inventory外动态脚本指针、double fade、自然QuestLog与全剧情连续/全平台。未以部分callback修正冒称完整原任务复刻。


最终验收补充：full app session79214 exit0，2344通过/0失败/11忽略210.22s，覆盖最终fallback/单双callback区别/全部template清理时点及discarded RNG、原battle/剧情/QuestLog/golden回归。data450/3.08s、最终target8/0.81s、ROM pointer inventory --check、Web session57249 exit0 8.19s通过。Linux session9580 exit0，从上一轮actual-ready checkpoint只读复制，用原队伍/moves/badges实际CALVIN rematch，raw local6从1清0而local3保持1，SaveContinue仍6=0/3=1；ready/won/continued三PNG已查看，无animation error。源ready checkpoint、protected m36及ROM hash保持，runtime/source SHA与测试启动一致；receipt passed，所有本轮会话terminal，没有提交/部署。

本轮修正template+script身份、未spawn状态/所有trainer结果beforefade清理、原每match discarded face draw、LastTalked只有rematch callback清理与A fallback编号。仍缺原VS use/beeps/response等待/举手idle任务、next-callback FaceDown dock/完整native movement flags与inactive object fallback、动态inventory外script、double fade、自然QuestLog录放和全剧情新游戏连续/全平台验收。完整复刻目标继续进行中。


### 2026-10-10 VS SEEKER 动画原 CPU 证据与当前模板身份修正（验证进行中）

- 上一目标轮为状态核对，无新增实现。本轮新 verify_vs_seeker_animation_rom.py 用原 BPRE CPU 执行隔离 sprite；男女 foot/bike 两套原 AnimCmd 字节在0x083a2fa8/0x083a2fd8一致，8组960快照，foot85次AnimateSprite结束/bike89次，17次pause延后17次调用。固定原CPU轨迹＋Rust全字段比较，不把QuestLog89当作固定field-effect寿命；首次采样在固定fixture尚不存在时FileNotFound退出，审查结果后保存fixture，再重验exit0。非自然avatar选择/held/task调度证据。
- Game VS可见训练家按当前mutable templates顺序和normal/buried type、actual script pointer读取身份；同trainer传播也读全部当前模板，不依赖cached NPC trainer_id或live实例。保持active/live-slot/原7x5 logical visibility边界。新test保留cached BEN但script指CALVIN，验证模板顺序/两draw/未spawn匹配槽/非trainer模板拒绝；旧duplicate fixture同步实际script＋type，保留原RNG和范围断言。第一次compile local u16/u8比较失败，显式转换修正，初失败日志保留。自然响应/举手传播仍即时，原等待任务尚未接入，不能冒称完成task复刻。
- 原CPU重验通过；data新动画专项1pass。完整data/target app、Web/full app等待终态，后续补最终验收。docs/regression-vs-seeker-animation-rom。没有提交/部署。自然VS任务/QuestLog录放/完整连续剧情与全平台仍待，完整复刻目标继续。

验证补充：data451通过/0失败3.10s。target第一次compile u16/u8错误修正后6通过/1失败0.80s：新fixture把BEN硬编码为local8，而实际NPC为local9；修为按真实local查template，原顺序/identity/RNG断言保留，再跑target accepted日志。未改原运行数据以迎合测试，失败日志保留。

最终验收：full app session21375 exit0，2345通过/0失败/11忽略230.21s；VS target session40169 exit0，7通过0失败0.80s；data session69682 exit0，451通过0失败3.10s；Web session89665 exit0 3.95s。原CPU二次运行与固定960快照完全一致，ROM/ss1/m36哈希保持，git diff --check通过。receipt assets/recreation-vs-seeker-template-acceptance.json passed，所有本轮进程terminal，没有新Linux视觉运行、提交或部署。

本轮完成当前模板script/type/order身份和未spawn匹配状态传播、男女步行/骑车/暂停原CPU动画时钟证据。原 use/beeps/held恢复/48frame响应等待/举手idle仍未接入（响应传播仍即时）；dynamic库存外script、其他native movement细节、double fade、自然QuestLog录放、全剧情新游戏连续和全平台仍待。完整复刻目标保持进行中。


### 2026-10-10 VS SEEKER 自然使用动画、蜂鸣与响应等待任务（验证进行中）

- 上轮模板身份+原CPU动画证据为progress。Game从即时use改成独立VS使用task及player field-effect阶段：use初始化15callback，随后16/11间隔两次SE_CONTEST_MONS_TURN；item task先读取effect-active，低优先级effect等待前held完成，再用原VS foot/bike gfx5/6/12/13及anim0，实际动画END后恢复normal/bike/surf gfx并执行Face held，恢复完成才remove effect。响应只在effect移除后抽取、消耗charge，YES发SE_PIN及charging；未战/拒绝/接受分别queue原exclamation/X/walk_in_place_faster_down+double-icon脚本，player三段delay16+StepEnd完成才传播snapshot同trainer readiness并解锁。失败charge/noeligible仍保持原状态，无RNG。
- 新StartAnimInDirection Instruction重启当前anim，MovementTask WaitSpriteAnim读取ended而非固定timer；复用原held/脚本registration/sprite pass。原CPU960snapshot证据仍成立。VS snapshot记录原模板trainer身份，包括offscreen/未spawn匹配槽；新增多图标按原local-ID/map identity绑定、共享已有图标clock，避免多个响应互相覆盖和跨地图误贴旧NPC。surf draw保持blob且用VS footpictures，结束恢复surf；Continue/newgame清transient task/override/icons。debug仅活动时含vs_seeker_task detail，不改变inactivegolden。
- playthrough seeker_use识别task，按状态等待响应，不再要求即时responding message；noresponse原TRAINERS not ready对话由task接管，A/B读到关闭才解锁。成功/未战无新增message。背包返回field沿用当前instant handoff，未称原bag fade完成。VS item最后finish帧保留field input ownership，避免同帧又开始NPC sight。
- 初compile字符串\p转义错误已修；旧专项适配真实Game updates后6pass/1fail，mutable BEN fixture在解锁帧开始普通sight进而增加RNG；修原input-release边界后7pass。新男女foot/bike/surf、100callback暂停不提前抽RNG、31/42beeps、actualheld恢复、47callback不提前offscreen传播专项8pass。首次多图标patch因hunk顺序失败原子未改，修后8pass/1.13s；再补local/map identity绑定8pass/1.29s。data451pass/3.37s，旧Web20.04s通过；最终Web/full session运行，旧full因后续icon identity source变动仅作中间结果不能验收。Linux实际100step/真实bag/动画/response/SaveContinue session80517仍live。没有提交/部署。
- 剩余原raise-hand Jump/Swim/Stop idle loop及其template/native对象覆盖、use自然原CPU全任务时序/背包fade/运动中注册项guard/field-sprite pool分配细节、FaceDown docking/inactive fallback/dynamic库存外script/double fade、自然QuestLog录放、全部剧情新游戏连续和全平台验收。完整复刻目标继续进行中，未冒称VS完整复刻。

阶段验收补充：最终target session82796 exit0，8通过0失败1.29s；data session18699 exit0，451通过0失败3.37s；最终Web session38488 exit0 4.01s。Linux session80517 exit0，私有实际ready存档走100真实步后从bag use，一次自然响应接受local3/6；125活动task快照显示phase0/1保持charge100/VSgfx5，phase2 effect3才charge0/恢复gfx0，SaveContinue仍raw3/6=1且无transienttask。avatar/response/ready/continued四PNG已查看，无animation error。原CPU960快照再次重验通过。
旧full session28004 exit0 2346通过/0失败/11忽略299.55s，但对应icon identity补丁之前代码，仅中间结果。最终full session97973仍live，不提前标passed；source摘要存assets/recreation-vs-seeker-task-source.json用于最终确认。没有提交/部署，完整复刻目标继续。

最终验收：final full app session97973 exit0，2346通过/0失败/11忽略275.65s；target8/1.29s、data451/3.37s、final Web4.01s、原CPU960snapshot再验证、Linux真实100步/真实bag use/响应/SaveContinue及四PNG查看均通过。source SHA与运行期间保持一致，protected ROM/m36/ss1及原actual-ready只读来源保持，receipt assets/recreation-vs-seeker-task-acceptance.json passed。所有本轮会话terminal，没有提交/部署。

本轮完成异步use field-effect/avatar/held恢复、15/16/11 beeps、响应动作、player三delay16等待、结束帧input ownership、多图标身份和snapshot延迟传播。原raised-hand Jump/Swim/Stop idle/nativetemplate movement override、完整原自然Task CPU时间轴、bagfade/移动中注册项/nativeflags/field-sprite pool等仍欠；QuestLog自然录放/全新游戏连续全部剧情/所有平台仍欠。完整复刻目标继续进行中。


### 2026-10-10 VS SEEKER 举手待机原 CPU 与恢复（验证进行中）

- 上轮状态核对没有新增实现，为no-progress。本轮继续实际动作修正，新增原 RaiseHand Stop/Jump/Swim 回调 CPU 固定903快照，逐 movement/action stage、动作ID/四数据槽、偏移/flags及精灵动画共21列比较；verifier重采与immutable fixture一致，原ROM/ss1保护哈希保持。Jump最高-5px、Swim整数位移-2..1，不以通用Jump替代。docs/regression-trainer-idle-rom。
- 新data trainer_idle模块和Game callback接入，使用任务结束将原raw graphics选定type写live对象/当前模板，最后接受duplicate类型获胜；逻辑tile不移动，x2/y2进入绘制/图标锚点。Continue保留模板type但重启sprite-local动作。菜单和冻结保留阶段；原ObjectEventClearHeldMovement明确清sprite.data1/data2，新增共享held-clear恢复入口，脚本Face结束重启举手动作。
- 第100步先清readiness/charging，等待玩家站定及singleMovementActive对象落地，按physical slot冻结，逐所有raised normal/buried模板（含未spawn）消费方向RNG、恢复并解锁。切图live raised对象随机朝向并zero偏移，战后cardinal face在下一正常回调dock。完整inactive flags/retired objects仍欠，不声称全16原ObjectEvent字节一致。
- 首integration脚本Python字符串语法错误未修改Game；首新增test错误save_state方法compile失败，修为to_save。中间VS10项与Game903快照1项通过；最终held-clear专项11通过/0失败1.07s。data453通过/0失败5.40s，Web通过16.57s；完整app session5110与Linux session46534仍运行，不能提前当完成验收。
- expiry与中毒/孵蛋/Safari step handler优先级仍待审计，本轮未修正整个dispatcher；bagfade/registered movement guard/nativeflags/fieldspritepool/dynamic script/doublefade、自然QuestLog录放、全部剧情从新游戏连续及全平台仍欠。没有提交/部署，完整复刻目标继续。


最终验收：full app session5110 exit0，2350通过/0失败/11忽略273.18s，包含最终held-clear恢复、Game三类903逐字段CPU快照、duplicate末项type/SaveContinue/menu冻结、100步真实arrival等待落地与未spawn模板RNG；专项session91538 exit0，11通过1.07s。data453/5.40s、Web16.57s、原CPU最终903快照重验均通过。
Linux session46534 exit0：只读复制上一轮actual-ready checkpoint，真实走100步充电、实际背包VS使用后local3/6均原Jump类型；峰值y2=-5/image9，第一次落地phase1/image0、第二次停顿phase2/image0，Save/Continue仍ready且重建动作，继续走100真实步（86221→86321）raw100全0/high0/charge100、raised对象动作清除。六PNG已查看，无animation error。不是新游戏全剧情或原自然完整任务CPU证明。
最终source SHA与运行期间一致，protected m36/ROM/ss1及只读ready源哈希保持，git diff --check通过。receipt assets/recreation-trainer-idle-acceptance.json passed；所有本轮进程terminal，没有提交/部署。下一步核对VS expiry与其他step事件优先级及native对象边界，再继续自然QuestLog录放和全剧情/平台验收；完整复刻目标继续进行中。


### 2026-10-10 场地步进事件优先级及 Repel 提示（验证进行中）

- 上轮RaiseHand原CPU/完整2350回归/Linux实际过期验收已完成，为progress。本轮按原field_control_avatar.c TryStartStepCountScript控制流修正VS到期→poison faint→egg hatch→Safari顺序，首个接管事件即return，阻止后续计数/野生遭遇；普通毒伤未faint继续。daycare_step_tick返回孵化bool；forced endpoint只保留global/happiness/Safari，script lock移动不计普通输入步数。
- 原ProcessPlayerFieldInput的global/renewable/massage/Selphy/Birth计数在coord/warp之前；传送接管仍计global但不推进VS/poison/egg/Repel。野生遭遇移至step事件和Repel之后。最后Repel步启用原EventScript_RepelWoreOff MSGBOX_SIGN并结束当前step输入，不额外抽遭遇。
- 提取器新增Repel engine入口。误运行旧--help被当普通生成且默认source不存在，暂时生成空表；立即用/tmp/open-pokefirered-audit-reference重建完整数据，再补argparse/有效源码目录guard，帮助/无效路径exit0/2且五资源哈希不变。较新decomp Quiz1拼写与已打包地图Quz1不同，定义/引用统一旧ID，已验证第一题左右map events均有runnable脚本。原作source未改，不删除历史dirty工作。
- 初target命令cwd在root没有Cargo.toml exit101，corrected后新test读private RNG field/Dialogue method compile失败，改用state()/text()。前三项通过0.81s；新增warp专项初3pass/1fail，驱动已settle切图导致high byte清0，修预期并保留low31“不充电”和HP/egg/Repel/global断言，最终专项4pass/0fail1.27s。首full session53247仍旧warp断言，2353pass/1fail/11ignored247.34s，不能作为最终验收；最终full session71085运行中。data首次453/4.34s、Web5.71s通过，最终canonical脚本后的data453/4.40s与Web10.40s通过。
- Linux首session37411 exit1：VS第100步保留HP1/毒counter4/Repel1、SaveContinue及下一步毒faint已过；Repel drive只press一次导致转向而未走，assertsteps未+1而退出。finally关闭Game；修为turn tap后实际第二press迈步，session42603重跑，未提前标通过。原日志/first script保留。
- docs/regression-field-step-priority。原C控制流+Game条件矩阵，不是原自然CPU整个dispatch；现有walking friendship精确算法/完整counter owner、UnionRoom/QL playback gates、全部native avatar flags、跨连接落点、trainer sight/OnFrame/tookStep调度及自然QuestLog/全剧情连续/全平台仍待。没有提交/部署，完整复刻目标继续。


最终验收：final full app session71085 exit0，2354通过/0失败/11忽略239.74s，覆盖最终warp断言、canonical Quiz脚本、五分支竞争矩阵/实际第100步/forced与script lock/global计数及旧战斗/剧情/QuestLog/golden回归。专项4/1.27s、最终data453/4.40s、Web10.40s、提取器--check/最终help和invalid-source无写入哈希检查、第一题已打包map event与runnable script ID检查通过。
Linux session42603 exit0：私有边界fixture首步86121→86122先VS到期，HP1/Repel1不变，SaveContinue仍相同；下一步86123才HP0并由EventScript_FieldPoison接管。另fixture实际最后Repel步86122/repel0启动原EventScript_RepelWoreOff并可关闭。补session42666 exit0，等150帧完整打印“REPEL’s effect wore off…”已截图查看，关闭/save/Continue仍repel0且无重复对话。八PNG已查看，无animation error。fixture明确设置poisonHP1/counter4/VS99/Repel1，属于真实步进边界QA，不是自然全剧情或原CPU全调度证明。
最终源码及脚本资源SHA保持，protected m36/ROM/ss1和只读actual-ready来源保持，git diff --check通过；receipt assets/recreation-step-priority-acceptance.json passed，所有本轮进程terminal，无提交/部署。当前完成步进事件及Repel/wild先后、coord/warp前global计数、脚本/forced gate、原Repel提示入口和安全提取；完整friendship算法/计数owner、native flags/UnionRoom/QL playback与全部field调度仍欠。接下来继续自然QuestLog录放及新游戏全剧情/全平台验收，完整复刻目标保持进行中。


### 2026-10-10 Quest Log 可复制动作 owner 与原对象记录桥接（最终验收）

- 上一目标轮只是进度说明，为 no-progress；本轮核对实际日志与 PNG，完成前序可复制动作里程碑记录，再新增原 ObjectEvent 到 Quest Log 的精确转换。完整复刻仍进行中。
- Game 独立保存全部16 physical-slot playerCopyableMovement 字节，不混用精灵动画号/图像/held action。普通转向1、步行/跑步/撞墙/水流2、ledge8、forced spin3；script/held clear/freeze保持，trainer movement override清0，新分配清本槽、切图清全部、connection保留issued walk。Save/Continue保留包括retired槽位的16字节，legacy absent归零，坏宽度/u8越界拒绝；只读 get_copyable_movements RPC不改变普通golden输出。
- 原 BPRE PlayerSetAnimId 0x0805c024/getter0x0805bfe0、17 wrappers×4directions×5override共340原CPU样本，blocked single/held/finished保留seed90，frozen可接受，direct held/clear保留90。fixture SHA256 526f22af33a1d1d0004ea485f01cf86af721184aae905953252a4e3b1ea79c63；二次verifier一致。这是隔离原CPU调用，不声称Game全部override矩阵/完整自然scheduler一致。docs/regression-player-copyable-rom。
- 最终 full app 2357通过/0失败/11忽略209.76s；data454/3.17s、Web12.99s、Game专项3/0.89s。前序json宏import/Camera local_id compile错误已修；restore重建误清component在最终测试前纠正。Linux实际输入standing/turn/walkstart/mid/Continue before input/idle/wall bump七阶段通过、七PNG本轮已查看；midwalk保存使用debug save API，不作为native菜单保存或完整剧情证据。只读actual-ready来源和protected ROM/ss1/m36哈希保持。receipt recreation-copyable-acceptance.json passed。
- 新 ObjectState::from_native 与 SceneSnapshot::capture_native_objects 显式映射原flags到压缩flags，全部16槽包含inactive；currentCoords不由精灵/模板推断，copyable独立读取，Fresh capture清spare/alignment。原QL_RecordObjects0x0815a008 CPU输出35×16=560 records：原存档数组、32个单bit、全位/交替组合，输入576byte+输出320byte每组；scene头/尾CC保护不变。独立source mapping审计后固定fixture，再二次CPU重验完全一致，SHA256 631faf36042cbffe190a368566404c2f39e79e1f11690de10a8f296851ae9800。Rust逐全部11200压缩bytes对比、dirty destination覆盖/inactive/raw source不变/flagsvars边界通过。docs/regression-quest-log-objects-rom。
- 本轮首edit cwd误用firered前缀FileNotFound未修改，corrected绝对路径后新增test；新test误调用不存在NativeScene::default导致data compile101，改from_bytes零scene后最终data455通过/0失败3.10s；app QuestLog34通过/0失败0.90s，Web8.56s。前序2357完整app结果对应动作owner实现，不冒称是新增data桥接后的full app重跑；新增桥接目前无自然runtime调用。receipt recreation-quest-log-objects-acceptance.json passed。所有启动session已terminal，git diff --check通过，无提交/部署。
- 仍欠Game完整原对象live/retired owner和ground/animation flags、自然Quest Log admission/actions/recording、Continue recap及最终restore、native field scheduling/avatar/friendship、完整新游戏主支线活动连续验收和全平台交付。未用补零快照提前接通自然录制，完整目标保持active。


### 2026-10-10 Quest Log 对象冻结与动画暂停备份（验证进行中）

- 上轮原对象记录桥接560 CPU records/455 data验收完成，为progress。本轮审计 Game真实freeze状态，发现原UnfreezeObjectEvent保留两备份bit，而原Option take只保留冻结期间的普通动画暂停，缺独立affine pause与持久备份。新增 ObjectEvent::freeze_animation/unfreeze_animation 精确guard与flags操作，AnimationPause pair；Game16槽pause backup bank +独立live affine paused，统一player/NPC/camera脚本/held/VS/UI解冻。selected face接受held时立即unfreeze，不再只清NPC frozen_frame等下一callback。
- 原BPRE FreezeObjectEvent0x080688e4/Unfreeze0x080689f4，8状态×4livepause×4backup=128 inputs，freeze/repeat/unfreeze/repeat共512records；原flags与Sprite2C其他bits保持。source独立审计后固定fixture，二次CPUverifier一致；SHA256 b3535796d5f2e01a1040edee73d89560e459c9d0c03366d80873e314400e4e8f。非原自然scheduler/完整affine程序证据。docs/regression-object-freeze-rom。
- SaveState保留16槽两bool backup，legacy absentfalse、坏宽度/非bool拒绝；retired保留、reuse本槽清、正常map reset全清；Continue重建live Sprite状态与保留backup分开。只读 get_object_animation_pauses 不修改ordinary golden schema。不是完整native对象保存，也没有接入补零自然QuestLog快照。
- 首既有freeze专项12通过4.48s；新三专项3通过0.58s后补selected immediate测试与修正，最终四专项4通过/0失败0.59s。data457通过/0失败3.16s；Web25.06s通过。full app session79767和Linux session57261仍live，尚不标最终passed。新save测试sample函数名在执行前改为实际sample_state，无compile失败；生产full验收期间源码SHA已记录。
- Game完整native live/retired owner、ground flags与Frozen/held完整Continue、affine movement/transform程序和native field scheduler、自然QuestLog录制/Continue recap、完整新游戏主支线活动连续/全平台仍待。本轮独立pause component不能冒称以上完成，无提交/部署，完整复刻保持active。


验证补充：首full app session79767 exit0，2361通过/0失败/11忽略240.01s；Linux session57261 exit0，实际100步/真实bag VS冻结时三NPC sprite anim/affine均true、backup anim=true/affine=false；释放后两bit分别恢复、backup仍保留；API Save/Continue保存全16backup且live Sprite独立重建。frozen/released/continued_before_input/continued_standing四PNG已查看。
随后源码审计发现组件在Continue地图回调之后恢复，可能覆盖OnLoad/OnResume/OnReturn字段改动。将copyable与pause backup移到已恢复物理对象之后、OnLoad之前；legacy template fallback在分配池后、OnResume前恢复。原2361完整结果仅中间结果，不用于最终代码验收。final full app session35630仍live，final Web session87204 exit0 16.48s；final Linux session4447运行中。最终源码SHA另存source-final.json；没有提交/部署，完整目标保持active。


最终验收：final full app session35630 exit0，2361通过/0失败/11忽略256.44s，包含最终Continue回调前恢复、四个pause owner专项、旧对象/VS/script/剧情/战斗/golden回归。data457/3.16s、final Web16.48s、原CPU512固定record二次重采全部一致。final Linux session4447 exit0，实际100步后真实bag VS自然拒绝响应，冻结/释放/SaveContinue pause component四阶段通过；四PNG已查看，不能冒称接受再战或新游戏全剧情验收。final source SHA与测试期间一致、protected ROM/ss1/m36及只读actual-ready来源保持，git diff --check通过。receipt assets/recreation-object-freeze-acceptance.json passed；所有启动session已terminal，无提交/部署。

本轮完成两份pause backup的真实16-slot owner/解冻保留/held接受时恢复、live affine paused独立状态，以及Continue在地图回调前恢复component。仍欠完整native live/retired字段、ground-effect flags/Frozen/held完整保存、affine动作/变换程序、自然QuestLog录制/Continue回顾、全新游戏主线支线活动连续及全平台验收。下轮继续Game完整对象快照；完整复刻目标保持active。


### 2026-10-10 普通跳跃落地效果与原对象禁止标志（验证进行中）

- 上一目标轮为状态说明，属于no-progress；本轮重验最新日志后继续实际实现。补普通/script Jump与ledge落地的Dust/SmallSplash/BigSplash选择，保留TallGrass普通草去重与既有birth/order；Surf special与VS RaiseHand仍用原独立路径。依据原current behavior u8选择，使用cached previousElevation及owner OAM priority；Tall/Long原固定priority2。16×8 centre(8,12)与corner(-8,-4)的实际draw origin为(0,8)，修正既有Strength Dust错把centre当top-left；16×16为(0,0)，排序使用实际corner高度。
- 原BPRE GetGroundEffectFlags_JumpLanding0x08067f2c全256行为×landing×disable共1024 records，已有flags0x804及object其他bits保持；五原template AnimateSprite0x08007824共405 records。独立decomp规则/原program审计与immutable hash二次CPU重采通过。selection SHA256 4a2f65e53e5260e10501440b3d687f8356eca68fb315a2b35044910a88f1b085，animations fda11f7246205fee6882b4c33efb5d2c2cddc265aaae1f08e82fd4b0f3e96571。verifier逐原ROMpic pointers/sizes/runtime bytes、palette tags、callback及program commands通过。docs/regression-jump-landing-rom。
- 原LongGrass predicate在FireRed始终FALSE，不添加自然长草路径。原LongGrass图像表0/1/2/3/4/6越过六帧source array，实际last08399788读相邻unused_grass首帧。首verifier因converter空第六帧失败；从原source adjacent PNG恢复768byte并二次ROM验证通过，不能以预期第5帧“修正”原版行为。
- movement enable/disable command接入真实16-slot persistent bank、脚本提取器不再拒绝命令；retired保留/reuse本槽清/map reset清/sprite rebuild保留。Save/Continue在map callbacks前恢复，legacy absentfalse，坏width/type拒绝。新read-only get_jump_landing_state，不改变ordinary golden输出。不是完整native objects/自然QuestLog快照。
- 首专项shell cwd误导致redirect失败无运行；新测试player_elevation误当non-Option导致compile101，改as_ref后最终jump专项5通过/0失败1.06s，包含原既有grass lifecycle、实际script surface selection/slot命令/Continue与全部picture精确draw。data461通过/0失败3.20s，Web15.42s，extractor原资源--check通过。full app session23973仍live，尚不标最终passed。
- Linux session32418 exit0：只读actual-ready来源复制私有save，debug warp放到Route1台阶上方，然后真实down按键。bare(2,4)→(2,6)Dust与grass(10,4)→(10,6)TallGrass实际生成原slot tail effect且55frames后回收；四PNG已查看、无animation error。是placement fixture +真实jump输入，不是全新游戏连续剧情或原完整scheduler一致证明。
- 剩余完整native live/retired字段、ground flags/Frozen/held完整保存与affine程序、自然QuestLog admission/录制/Continue回顾、完整主支线活动连续与全平台验收。无提交/部署，完整目标继续active。


最终验收：full app session23973 exit0，2365通过/0失败/11忽略239.12s；最终data461/3.20s、Web15.42s、jump专项5/1.06s、extractor--check及命令序列保留检查通过。第三次原CPU immutable1024+405 records复采、五组ROM图像/animationprogram/实际OAM尺寸检查通过。Linux session32418 exit0，实际Route1裸地/草地ledge生成与回收、四PNG查看完成。测试期间app/data源码SHA保持，protected ROM/ss1/m36及只读actual-ready来源保持，git diff --check通过；receipt assets/recreation-jump-landing-acceptance.json passed。所有启动session已terminal，无提交/部署。完整原对象状态/自然QuestLog录制及Continue回顾、主支线活动连续与全平台仍待，完整复刻目标继续active。


### 2026-10-10 原对象 offScreen 与精灵独立显示状态（验证进行中）

- 上轮jump落地完成验收，为progress。本轮继续自然QuestLog所需实时对象状态，发现Game没有独立native offScreen component，不能从hidden或图片尺寸推断。新增152原graphicsInfo dimensions安全提取器与CPU对照，含SS ANNE128×64、Seagallop64×64、TownMap32×16；动态ID保持原一次resolve/fallback。
- 原UpdateObjectEventVisibility080679f8/CalcWhetherObjectIsOffscreen08067a10/UpdateObjEventSpriteVisibility08067b0c，GetObjectEventGraphicsInfo0805f2c8。六geometry×26x×20y×coordoffset×currentSSAnnexmap×invisible=24960 CPU calls，alternating old offscreen及其他object/sprite bits marker保留。16bit signed origin/right/bottom回绕，边界x>=256/y>=176/right<-16/bottom<-16，仅currentmap0401且local1左边界-32；非graphicsID或home-map gate。独立source算术审计全部一致，immutable fixture二次CPU重采通过。dimensions152 SHA2564aa35e920237fad7d06d7ed7a19a74afa9a3861a63c7cd4fecd48773914a0c00；visibility bc7895ad228ef36b31fbc24a2e20ee5684cea4d0e1a0283249ac0866c7417484。docs/regression-object-visibility-rom。
- Game16-slot object_offscreen与新Sprite clipping独立，retired保留/reuse清本槽/map reset全清；held/script在实际sprite callback采样、其他free对象沿用existing field phase，frozen仍更新。Camera保留独立jump y2，不驱动player或camera-follow coords。Save/Continue恢复ObjectEvent bit，重建Sprite clipping默认false，下一callback实际计算；原SpawnObjectEventOnReturnToField不重算此bit。新增read-only get_object_visibility。不是完整native live/retired owner或自然QuestLog快照。
- 首compile错误reset_animation anchor命中Npc缺sprite_y2，corrected精确Camera impl后app check4.13s通过；首Game专项2pass/1fail是误把InPlace原high jump首beat当Normal(-2)，改用已验证InPlace arc首beat(-4)后3pass/0fail0.32s。data463/3.40s，补Save严格16boolshape后最终data464/3.73s。Web25.27s、extractor--check、原CPU复采通过。
- Linux首session13731 exit0，readonly actual-ready来源复制私有save，实际(29,11)→(28,11)→(29,11)；Continue仅私有16bit seededtrue fixture，输入前原bit全保留而Sprite clipping全false；首callback player恢复false、inactive保持true。五PNG已查看、无animationerror。不是自然产生16offscreen、native完整scheduler或连续全剧情证据。
- 审查发现新player裁剪会同时隐藏独立Surf blob，修正为只裁剪body，新专项包含normal/VS rider两个分支，最终四专项4pass/0fail0.56s。首full app session84371仍live但对应修正前代码，首Web/Linux仅中间结果；最终需重验修正后完整app/Web/Linux，不能冒称早期结果证明最终代码。source-final SHA已更新，无提交/部署。
- 仍欠完整native object owner其余flags/坐标/metadata、Frozen/held完整Continue、affine程序/native调度、自然QuestLog录制与Continue回顾、全部主支线活动连续与全平台验收。完整目标继续active。


最终验收：首full app session84371 exit0，2368通过/0失败/11忽略271.06s仅对应Surf独立Sprite修正前版本，不作为final证据。最终full app session76697 exit0，2369通过/0失败/11忽略263.35s，包含最终四visibility专项及已有剧情/战斗/对象/VS/脚本/golden回归；data464/3.73s，final Web session41218 exit0 2.53s。final Linux session28693 exit0，实际两步/Continue object bank与新Sprite分离/首callback刷新及inactive保留，最终五PNG已查看。原24960visibility+152dimensions二次CPU重采与extractor--check保持通过。final source SHA保持、protected ROM/ss1/m36与readonly actual-ready来源保持，git diff --check通过；receipt assets/recreation-object-visibility-acceptance.json passed。所有启动进程已terminal，无提交/部署。

本轮完成独立offScreen component、graphicsInfo尺寸与signed boundary原规则、真实callback/state/save生命周期、camera jump y2和surf blob独立精灵保护。Game使用当前重建的sprite layout作输入，完整native Sprite/OAM corner历史（动态graphics变量变化）、free/native调度及raw对象完整字段仍未完成。下一步ground-pass触发/covering/landing flags与native metatile缓存、disable/enable animation flags，再做完整live/inactive快照与自然QuestLog录制/Continue回顾；具体flag缺口另记录assets/recreation-native-object-coverage.json。完整主支线活动连续及全平台仍待，完整复刻目标保持active。


### 2026-10-10 地面流程门控、覆盖状态与16槽缓存（验证进行中）

- 上轮状态说明属于 no-progress；本轮核对当前日志后继续实现。原 ROM Spawn/Begin/Finish 共3072、Cover/Puddle过滤512、覆盖谓词20480 CPU样本通过独立算术审计与 immutable 二次复采。只比较八个 owned flags 与缓存；reflection、tracks、ripple、seaweed、水面覆盖效果渲染和完整 native scheduler 不在此证据范围。
- GroundState固定16槽保存move/stop/disableCover/landingJump、四种cover状态与current/previous u8；inactive保留、reuse清本槽、map reset全清、sprite rebuild只做原reset。Save严格16记录/字节/bool；Continue在地图回调前恢复，第一次Sprite callback才采样。
- 首Continue专项发现renderer seed_grass_on_spawn提前消费Spawn，移除该hook后五专项通过。随后审查发现旧elevation.behaviors重复缓存，移除独立网格更新，改为新bank触发后兼容镜像；旧存档缺bank从已知镜像迁移。修正旧Continue测试为回调前保留缓存、实际Spawn回调再刷新。不是改预期掩盖故障，时序依据原CPU gate/reset证据。
- 普通玩家、held/script三类对象移动、长跳两次shift与落地、free NPC和trainer sight普通地面开始接入；jump impact使用ground-pass缓存。完整Surf/Waterfall special路径仍需核查。read-only get_object_ground不会推进状态。
- 统一缓存后五专项5通过/0失败0.88s，data469/3.21s，Web14.63s，第三次原CPU复采通过。full app session86376与Linux session1489当前运行中，尚不标最终验收。
- 剩余完整原对象字段/坐标历史、Frozen/held完整Continue、affine程序及native调度、自然QuestLog录制/Continue回顾、全新游戏主支线活动连续及全平台验收。无提交/部署，完整复刻目标保持active。


最终验收：full app session86376 exit0，2372通过/0失败/11忽略239.76s；data469/3.21s、Web14.63s、统一缓存专项5/0.88s、第三次immutable原CPU3072+512+20480样本复采通过。Linux session1489 exit0，真实两步和Route1两次台阶跳跃、私有16槽Continue/reset/首次callback/inactive保持通过；九PNG contact sheet已查看。原地形缓存时序分别59/0→0/59→0/0和59/0→2/59→2/2，独立timeline audit通过。最终源码hash与测试期间一致、ROM/ss1/m36/readonly checkpoint保持、git diff --check通过；receipt assets/recreation-object-ground-acceptance.json passed。当前启动验证进程均terminal，无提交/部署。

本轮完成ground组件与重复缓存纠偏，不宣称完整ground视觉效果/native调度或自然QuestLog快照。下一步核查special ground路径，独立拥有disableAnim/enableAnim及原callback消费，补完整对象坐标/字段后接自然QuestLog录制与Continue回顾。后续仍需全新游戏主支线活动连续及全平台验收；完整复刻目标继续active。


### 2026-10-10 独立disableAnim/enableAnim与实际Sprite暂停（验证进行中）

- 上轮ground组件完成验收，为progress。本轮原CPU直接调用Pause080679ac/Enable080679c8，4顺序×4flags×256Spritebyte共4096记录；全其余bits保留。原算术独立审计及private-ROM immutable复采通过，fixed SHA2567f28129af01092a1d63fb0e2b454623f0e0a363eee1d37a5ed8de66fb72b3a36。
- 新16槽animation_control保存独立disable/enable，inactive保留、reuse本槽清、map reset全清；重建Sprite不清对象flags，Continue地图回调前恢复，first actualcallback消费enable。它与inanimate/Freeze pause backup/live animPaused/affine pause分离，movement DisableAnimation仍只控制inanimate。
- TryEnable在movement前运行，解除pause并清两个flags；finish callback在ground后、图片推进前仅根据disable置pause，不主动解除原pause。RaiseHand实际动画重启清disable。原冰面强制滑行置disable，退出/撞墙ForcedMovement_None置enable；普通玩家分派清disable。Avatar完整collision分类及其他special/slide路径仍未覆盖。
- 初实现compile发现ObjectEvent private bytes/public has_flag与测试debug_warp_to/sample_state命名，已修正。首次三owner专项2pass1fail发现finish control依赖animation_advanced，改到每次实际callback结束独立执行；地面pending stop同时在advance前处理。最终专项3pass/0fail0.45s，涵盖三owner运动继续但动画暂停、16slot SaveContinue/retired/reuse/mapreset、自然ice slide停止/恢复。最终补瞬态guard和forced状态在重建/地图继续重置，完整full session18946运行中。
- data/Web session61229和Linux session82248验证进行中，未标最终验收。原CPU evidence不是完整PlayerStep/native scheduler/QuestLog自然录制证明。完整raw字段/坐标历史、自然QuestLog/Continue回顾、全新游戏主支线活动连续及全平台仍待。无提交/部署，完整目标继续active。


最终验收：full app session18946 exit0，2375通过/0失败/11忽略213.81s，含最终Sprite重建guard和Continue/map reset强制标志清理；最终data471/5.04s、Web9.84s，三专项3/0.45s包含在full中。第三次private-ROM immutable4096 records复采通过。首Linux session82248 exit1：单次press只完成转向，100frames停在15,2；依据debug press的一帧队列语义改逐帧实际输入，不改生产代码/预期。最终Linux session9896 exit0，实际两步、私有16槽Continue/首callback/inactive保持、原Icefall冰面滑行/撞墙/恢复输入全部通过，十PNG contact sheet已查看。源码final SHA保持、protected ROM/ss1/m36和readonly checkpoint保持，git diff --check通过；receipt assets/recreation-object-animation-control-acceptance.json passed。当前启动验证进程已terminal，无提交/部署。

独立动画控制组件已完成本范围验收，但其他特殊动作/完整PlayerAvatar collision分类、全对象坐标/字段历史、原scheduler和Sprite/OAMcorner历史仍待。自然QuestLog录制/Continue回顾、全新游戏主支线活动连续和全平台尚未完成；完整复刻目标保持active。


### 2026-10-10 原对象坐标历史与Continue实际位置（修正后验证进行中）

- 前一目标轮核对了仍live的完整回归，属于 verified wait；本轮推进验收与修正。原Shift/Set/Still/Camera Update共12352完整36byte记录；固定SHA256445edaea094d7b8a2c040b804b876a1c3964267628b7b64637b1372255c9e89d，独立算术与最终private-ROM复采通过。16槽signed16含offset7坐标owner、严格Save、retired/reuse/reset/Continue前恢复已实现。
- raw current/initial决定Continue后的真实位置/home，previous驱动ground callback；renderer spawn grass不提前消费高程采样。普通/script/free NPC/长跳/连接和setobjectxy接入；补冲浪、攀瀑、门前步进、旧fallback位置；SSAnne Sprite-only偏移不改对象坐标。Birth Island岩石在开始Shift目标、initial/home不随template写入变化，完成Still并触发Stop，中途Continue恢复原目标。
- data474/5.40s、坐标原4专项4/0.87s通过。首full2376pass/1fail是固定优先级fixture尚未执行Spawn，在设置既有cache前补实际Spawn，priority2专项通过。其后full2374pass/5fail/11ignore228.56s：发现FaceDirection遗漏raw ShiftStill，补玩家/NPC/camera写入与三owner无地面采样专项；三旧NPC测试手改pixels/home，补一致rawfixture；legacy模板fallback模拟需同时去掉新坐标字段；高程Continue测试改在实际Spawn回调后断言，符合原时序。原预期位置/优先级保持。
- corrected完整app session33345、Web89900、Linux90145运行中，不能标最终通过。此前Web2.19s与Linux11阶段通过且截图已查看仅为修正前证据。docs/regression-object-coordinates-rom记录CPU/运行范围；source-final哈希已更新。
- 完整原对象flags/scalars/调度、特殊动作全路径、Sprite/OAM历史、自然QuestLog录制/Continue回顾、全新游戏全主支线活动连续及全平台尚未完成。没有提交/部署，完整复刻保持进行中。


最终验收：corrected full app session33345 exit0，2380通过/0失败/11忽略256.47s；包含最终FaceDirection三owner ShiftStill、Continue/raw coordinate authority、Deoxys目标/home、五坐标专项以及旧剧情/战斗/对象/golden回归。data474/5.40s；corrected Web session89900 exit0 2.30s；corrected Linux session90145 exit0，11阶段/11PNG最终contact sheet已查看，真实步行、读档、dust/tallgrass台阶跳跃通过。原CPU12352二次与最终private-ROM复采一致，readonly source及protected ROM/state/m36哈希保持，7个最终源码哈希与验证期间一致，git diff --check通过。receipt assets/recreation-object-coordinates-acceptance.json passed；本轮启动验证均terminal，无提交/部署。

本范围坐标组件验收完成，完整复刻仍进行中。下一审计已确认原SetInvisible/Visible及砍树/碎岩闪烁写ObjectEvent.invisible，而Game还混写Sprite字段；TrackedByCamera也需要独立持久owner，不能从camera-follow目标推断。其余完整flags/scalars、特殊动作全路径/native scheduler与Sprite/OAM历史仍待；之后接自然QuestLog录制与Continue回顾，再执行全新游戏全部主支线活动连续和全平台验收。


### 2026-10-10 独立native invisible与Sprite回调输出（验证进行中）

- 前轮坐标完整验收完成，为progress。本轮原源码与CPUprobe确认砍树/碎岩trace的invisible列来自ObjectEvent flags bit13，旧Game却翻转Sprite mirror。新增16槽独立invisible bank与瞬态Sprite输出，retired/reuse/mapreset/Continue前恢复、严格bool存档且全false显式写入；SetVisible写三owner原flags，不直接写Sprite、不移除NPC坐标交互；实际callback派生invisible OR offscreen。
- 原Invisible movement type首次normal Step0需要没有freeze/held，Sprite重建重新初始化；独立瞬态guard不混用动画初始化。砍树/碎岩bank逐160原CPU记录对比，private-ROM immutable复采通过。四owner/Save/freeze-held专项4pass/0fail0.57s，data475/4.14s；首Web7.02s为中间版本。
- Linux首session20717 exit0：私有m36转移Cerulean，实际A/YES CUT，58阶段/31交替blink/四图片，raw与Sprite同步；保存/Continue原16flags及树retired保留、Sprite输入前false首callback更新；七PNG已查看。不是自然新游戏或原CPU全scheduler证明。
- 首full session14158 exit101，2380pass/3fail/11ignore233.71s：aux Player fixture仅手改旧hidden而未新bank，改实际setter并在legacy去掉新字段；journal fixture只调用MovementTask.tick没执行实际callback，改queued field sprite pass；Snorlax像素fixture用无native localId的synthetic inactive镜像，补明确active前提，图像及anchor预期保持。首次误用addobject/localId unwrap失败，改synthetic fixtureactive后picture专项3pass/0fail0.58s。新代码审查发现Sprite offscreen outer guard误裁Surf blob，恢复独立blob路径，并加field compositor专项1/0.30s。
- 最终full/Web/Linux重跑进行中，不能标通过。脚本初indent/cwd错误未修改目标，纠正后实施；没有提交/部署。docs/regression-object-invisible记录scope。完整legacy hide writers/raw metadata、visible camera绘图、特殊显示/native scheduler/Sprite history及自然QuestLog/全剧情/全平台仍待，完整复刻保持进行中。


最终验收：final full app session25358 exit0，2384通过/0失败/11忽略235.16s，包含最终四invisible专项、160原CPU raw flag对照、journal实际callback、active synthetic Snorlax图像及Surf field compositor保护；data475/4.14s，final Web session61719 exit0 1.79s。final Linux session54582 exit0，实际A/YES CUT58阶段/31交替blink、四图片、移除后SaveContinue16raw/retired保留、Sprite输入前false/首callback派生全部通过；七最终PNG contact sheet已查看。原160 CPU private-ROM复采一致；最终源码与验证期间保持，protected ROM/state/m36/readonly checkpoint哈希保持，git diff --check通过。receipt assets/recreation-object-invisible-acceptance.json passed；本轮验证进程均terminal，无提交/部署。

本范围独立invisible owner验收完成，不是完整native ObjectEvent/自然QuestLog完成。下一步已定位原field_effect.c2277 EscapeRope、2454/2473 Teleport weather gate隐藏/显露、3945 Deoxys rock ++timer>120隐藏，以及field_player_avatar.c1318-1323 Surf field-effect Sprite联动；这些特殊写入与旧logical hide/snapshot兼容仍需整合。visible camera绘图、tracked/scalar/完整scheduler/Sprite history、自然QuestLog/Continue回顾、全新游戏全主支线活动连续及全平台仍待；完整复刻保持进行中。


### 2026-10-10 Deoxys破碎原invisible与TELEPORT原阶段前置实现（验收进行中）

- 前轮独立invisible组件完整范围验收完成，为progress。本轮核查发现Rope/party TELEPORT/DIG当前直接切图，需完整任务而不是补一个flag。定位原ROM函数/数组，受控CPU四朝向×四subsprite×out/in采3048条；先独立Python source arithmetic审计，再固定fixture并新增teleport_phase模块逐全部16task halfword与七scalar匹配。SHA2566c8a670cfbefe3190d31dd27650bf424c9f1bdd897200217a1030802da4fb230，private-ROM两次复采保持一致。原arrival比较task14/subsprite与direction，未改成task15；mode0控制输入180次仍active，明确不是正常玩家必然表现。
- 模块尚未接Game，不冒称自然TELEPORT/Rope已完成。任务1/freeze/camera/真实动画/weather/music/fade/map load、完整Sprite y/y2和自然菜单流程仍待。docs/regression-teleport-phase-rom记录边界。
- 真实修复Deoxys burst frame122从旧n.hidden改独立native invisible writer，保留active坐标对象，实际Sprite callback再派生；新专项1pass/0fail0.44s覆盖121/122界线、active中途debug SaveContinue、207退役与retired Continue。源码依据field_effect.c3934-3953 ++timer>120；不是原整个burst CPU调度时间线证明。
- full app session16114 exit0，2385pass/0fail/11ignore211.62s；data476/4.25s、Web8.89s、Teleport新专项1/0.01s通过。初cargo命令cwd/log路径错误未运行，纠正manifest/cwd后通过。
- Linux首session83414 exit1，多次debug切图使rock布局重置，不能标通过。改成只准备私有入口、按原caps路线真实nav/A十一触摸，session3672 exit0，观察hidden/retired/battle及Continue；随后保留原HideDeoxys旗标重验session34466 exit0。复查private relocate发现源VAR_OBJ_GFX_ID_0=0，原BirthOnTransition应设DEOXYS_N=150，补该入口前提和初始Deoxys inactive检查，最终session76180进行中；此前PNG均不是最终视觉证据。没有改生产预期迎合QA，source m36始终只读。
- 原对象special visibility其余入口、tracked/scalars、full snapshot/scheduler/Sprite history、自然QuestLog/Continue回顾、全部新游戏主支线活动连续与全平台仍待。无提交/部署，完整复刻保持进行中。


最终验收：full app session16114 exit0，2385通过/0失败/11忽略211.62s；data476/4.25s、Web session92409 exit0 8.89s；最终source6文件与验证期间保持，protected ROM/state/m36/readonly checkpoint哈希保持，git diff --check通过。final Linux session76180 exit0，private入口保留HideDeoxys并设置原OnTransition图形变量150，确认开始Deoxys inactive；之后真实nav按caps依次十一touch、最终隐藏/退役/事件battle与Continue保留全部通过，15最终PNG已查看。retired时的debug Save不是自然菜单保存或完整中途脚本恢复证明。receipt recreation-deoxys-native-invisible-acceptance.json passed。

TELEPORT原CPU3048固定记录最终private-ROM复采及Rust全部task32字节/scalars匹配通过；receipt recreation-teleport-phase-acceptance.json kernel-passed/runtime_integrated=false。原mode0边界输入未结束按原data14比较保留；不宣称正常玩家卡住或自然task已接通。当前所有启动验证已terminal，没有提交/部署。

本轮完成真实Deoxys隐藏入口及传送原阶段逻辑前置。下一步把TELEPORT接到真实party确认/field task，补weather/audio/fade/mapload和Sprite y/y2，再实现EscapeRope/Dig另一套held-spin任务；Surf特殊隐藏、完整raw对象/调度与Sprite历史、自然QuestLog、全部新游戏主支线活动连续和全平台仍待。完整复刻继续进行中。


### 2026-10-10 TELEPORT到达初始化与独立天气门控

- 上一轮为状态核对，未改实现；本轮落实到达Task1。原ROM0x08085e0c调用0x0807aa70检查weather palProcessingState != 1；不能用gPaletteFade.active替代。Sprite y2=-(y-centerToCornerVecY+gSpriteCoordOffsetY)，signed8 corner与signed16输出保持，base y/对象网格不变；原门控通过才清除invisible、设置data0/1/2/14/15并播放SE_WARP_IN。
- 新arrival_waiting/step_arrival_initialization保持等待状态，发show_player/rise_sound信号，单次初始化后接既有下降阶段。模块仍未接Game，不冒称自然菜单/整段传送完成。原音频BGMusicStopped实际看map music state是否5/6/7，不等同于music_playing=false；这一证据约束后续runtime实现，目前未改音频。
- 新受控原CPU probe覆盖天气0..3×4朝向×4subsprite×8组signed几何，及其他252个天气字节，共764条，比较全部32task字节、y2、invisible和原天气predicate。signed overflow边界包含在内。先独立Python source arithmetic核对，再固定initialization.csv；SHA256 63babd93f2bfd21ed25ec52e219dc7e912b3081d902bf19b1a7a69c9ac00ce18。验证器private-ROM重采字节相等并执行独立算术审计；ROM/state保护哈希保持。
- 专项3通过/0失败0.01s，含原3048phase记录、764初始化记录、连续120次等待及一次性初始化。完整data478通过/0失败3.30s，Web check通过5.94s。本轮未改app运行代码，未运行新的Linux自然TELEPORT验收，也未把上一轮2385测试说成本轮重跑。首编辑脚本cwd错误未改文件，随后绝对路径patch完成并验证。
- 完整runtime仍欠锁控制/freeze/camera、真实Sprite动画与base y/y2生命周期、实际weather owner、map music transition/palette/mapload。DIG/Rope、自然QuestLog/Continue、全新游戏全部主支线活动连续、全平台仍待。所有本轮验证进程已terminal，无提交/部署，完整目标保持进行中。


### 2026-10-10 原MapMusic停止任务与脚本入口（最终回归进行中）

- 上轮arrival Task1/764原CPU门控及data478/Web已验收，为progress。本轮核查原BGMusicStopped=IsNotWaitingForBGMStop，状态5/6/7阻塞，与后端music_playing不同。落实FadeOutMapMusic state5到0路径及FadeOutBody独立声音时钟，普通播放但无transition时ready=true；重复停止请求不重启fade。
- 实际Game Script_FadeOutMapMusic入口从speed8+固定128帧改原Overworld_FadeOutMapMusic(speed4)+ScriptWait::MapMusic轮询。非活动TRACK第一次poll结束；活动TRACK16×4声音调用后停止，再下一MapMusicMain清state5。共享raw fade包含temporary，新增clock只在map-stop任务拥有时消费TRACK，避免改变胖丁等既有临时淡出；raw API仍不是完整原temporary/track interpreter实现。Mixer speed0 fade-out取消旧fade，不再强制speed1；fade-in0边界未在本范围声称实现。
- 原ROM FadeOutMapMusic0x08071ab4/MapMusicMain0x0807194c/StopPredicate0x08071ba0/FadeOutBody0x081dd97c，受控两种TRACK状态×speed0/1/2/4/8，共510逐调用样本；记录state/ready/interval/counter/volume/TRACK，先独立源码算术再冻结fixture。SHA2563b1dfd08982e5b7e6c3d525276f372a93865fe48a3eda5346ca9ddb64bcc3182；private-ROM复采字节/源ROM-state哈希及独立算术通过。trackCount0隔离算术，不证明原自然SoundMain/VBlank/field scheduler。
- 初专项3pass/0fail0.39s，初full2388pass/0fail/11ignore214.30s，初Web6.13s。代码复审将raw fade消费范围限制到map-stop owner，新增保留loaded tracks回归；最终full session92581/audio专项75202进行中，不能标最终验收。首Linux85142仅单次press完成转向、无实际一步触发中毒，明确SIGINT停止exit130，非通过；逐帧方向输入最终9839进行中。
- TELEPORT仍未接Game，不能把此实际脚本入口修复称为完整TELEPORT。完整music state1/6/7、temporary/fanfare/原track interpreter、实际weather/camera/Sprite lifecycle，以及DIG/Rope/完整raw对象/自然QuestLog/全新游戏全主支线活动连续/全平台仍待。无提交/部署，完整目标保持进行中。


视觉复查追加：raw-fade owner限定后full session92581为2389通过/0失败/11忽略238.08s；audio feature最终33279两项通过0.07s，含速度0取消fade保留当前track gain（FadeOutBody在fadeOI0不写volX），Web94239通过6.30s。首audio75202未启用feature而0 tests，非音频验证；74478启用feature先两项通过，随后gain复审修正后再33279通过。Linux9839走完整治疗但assert legacy字符串None失败，真实JSON为null；改正确Option序列化后12600过程及Continue通过，然而查看PNG发现recovered全黑，明确不能算视觉通过。追加64帧的70667仍全黑exit1，证实真正production缺陷，不是截图提前。

实际修复：白屏恢复消息结束后原Game直接start_whiteout_heal_scene，遗漏原field_screen_effect.c Task_RushInjuredPokemonToCenter states2/5 FadeInFromBlack与states3/6等待。新增whiteout_recovery_fade瞬态owner，真实start_screen_fade FROM_BLACK、保持锁定/报告whiteout_pending，完成再启动护士/MOM；删除原假16帧淡入替代hold。实际respawn室内clear weather走原FadeInScreenWithWeather default分支，原weather gate随palette结束；其他天气和forest preview不在此入口实现范围。现用既有screen fade时钟，不声称原全部palette/字符/Task逐帧scheduler已对齐。

调整旧fixture以检查消息/淡入/脚本三个实际边界：淡入期间不能移动、healer script尚未开始、fade0后才运行。最终whiteout专项68051十项通过0.90s；最终完整full42285、Linux可见截图44844、Web95415进行中，此前full不是这次fade修复的完整验收。Linux先前passed receipt已标superseded，最终需要可见恢复PNG才接受。本轮无提交/部署。

后续TELEPORT额外核对：原SetWarpDestinationToLastHealLocation复制native lastHealLocation；SetLastHealLocationWarp写heal_locations原城市室外map/x/y，Whiteout另映射室内respawn。现Game last_heal是室内center tuple，party TELEPORT直接用它也错误。例如原CeruleanCity(22,20)，当前用Center1F(7,4)。接runtime时必须同时纠正目标与旧测试，不保留旧错误目的地；不能把whiteout室内respawn当传送终点。完整目标仍进行中。


最终验收：包含实际复活淡入修复的full app session42285 exit0，2389通过/0失败/11忽略244.92s；whiteout最终专项10通过0.90s；native audio feature最终两项通过0.07s，Web95415 exit0 2.90s。Linux44844 exit0，私有m36入口实际一步触发中毒、原field poison脚本、music wait、blackout/respawn/治疗/可见恢复/恢复移动及治疗后API Save/Continue通过；最终四PNG已查看，recovered与continued均正常显示中心室内。不是原菜单保存、全新游戏或原全部scheduler/字符/palette逐帧等价。失败及superseded中间图不作为最终验收。

原510 CPU固定fixture最终private-ROM再复采/独立算术保持；六最终源码文件SHA与各相关最终验证期间一致，ROM/state/m36/readonly checkpoint保护哈希保持；git diff --check通过。Audio.rs最后gain修正由audio feature专项及最终Web验证；no-default full不包含native audio feature，未把它当全音频验收。receipt assets/recreation-map-music-stop/acceptance.json passed、teleport_runtime_integrated=false。本轮启动进程均terminal，无提交/部署。

本轮完成实际地图音乐停止等待及视觉验证发现的复活黑屏修复。下一步继续真实TELEPORT任务整合，并按原SetLastHealLocationWarp修正室外复归目标，而非现错误的室内whiteout tile。完整music/weather/native对象与scheduler/Sprite history、DIG/Rope、自然QuestLog/Continue回顾、全新游戏全主支线活动连续及全平台仍待，完整目标继续进行中。


### 2026-10-10 TELEPORT原室外治疗点目的地（验证进行中）

- 前轮实际music wait及复活真实fade完成范围验收，为progress。本轮原SetLastHealLocationWarp0x080554cc/SetWarpDestinationToLastHealLocation0x080554a4复制室外治疗点，白屏倒下0x080554bc另映射室内。受控原CPU20 id各恢复Pallet state、记录双方group/num/warpId/x/y；固定20条SHA2561496d2a3135fa6fff0763e19e7b44fe7300df4429058b2bafa36a58021e96d39，private-ROM重采一致，室外坐标另逐原heal_locations.json核对。
- 真实Game field_move_from_party TELEPORT改用last_heal_teleport_destination，以legacy center或outdoor身份投影原20行室外目的地，不修改whiteout字段；未知身份不拿室内误作终点。不是独立持久native lastHealLocation原8字节owner，不证明任意改写raw坐标保留。Pallet原(6,8)/室内(8,5)，Cerulean原(22,20)/室内(7,4)。
- 新Rust逐20原CPU室外/室内map数字身份及坐标对照，40种legacy身份实际field-move pending choice、保留原whiteout字段；Continue/缺失身份专项。原完整party菜单TELEPORT回归landing改为原city(22,20)，问句/YES/ShowMon原预期保留。专项7通过/0失败0.75s，含其他既有battle/pad TELEPORT回归；完整full53504、Web92048、Linux实际ABRA队伍菜单7491运行中，不能标最终通过。方法doc位置随后修正，不改行为；最终full基于修正后源码。
- 当前ShowMon末尾仍直接切图，整段自然TELEPORT task未接；phase3048及arrival/weather764 kernel仍未接Game。接下来继续旋转/升空/音频与fade/隐藏下降/控制、独立native lastHeal WarpData与完整weather/music/native对象/QuestLog/全剧情/全平台。无提交/部署，完整目标继续进行中。


验证补充：首full53504 exit0，2391通过/0失败/11忽略237.68s，Web92048通过9.62s。Linux7491固定160帧未等完问句，A仅快进打印、无YES确认，exit1；改轮询dchoice_live，54232 exit0，真实ABRA party/YES/ShowMon、室外22,20、恢复移动及API SaveContinue通过。补截图时间的60218已输出全部接受但工具返回exit143，不能作为干净exit0；93038重跑exit0。原初问句截图只显示截断首行，ABRA截图64帧能看到完整图形；这还暴露真正Question newline接入缺陷：party helper给实际LF，GameText把它当源空白，城市行不显示。

实际修正TELEPORT/DIG两个ask adapter，把实际LF转GameText原escaped newline marker后构造Dialogue，保留helper人类文本及其他ask原行为；20治疗点实际field-move测试新增两行断言，原完整party DIG场景也断言两行。编辑脚本最初count2断言发现实际全文件5个callsite后未改文件，随后只针对前两处TELEPORT/DIG，避免改变其余问句。修正专项17841七项通过/0失败0.75s；最终full71853、Linux文字/选项/ABRA/落点3979、Web12175运行中。此前full不是新newline源码最终验收。所有SourceFinal已记录，C共用probe helper也加入hash。无提交/部署，整段TELEPORT任务仍未接通，完整目标继续进行中。


最终验收：包含最终问句native newline接入的full app71853 exit0，2391通过/0失败/11忽略209.88s；最终专项7通过0.75s；Web12175 exit0 2.33s。Linux3979 exit0，原private m36 legacy center身份、生成合法ABRA20、真实START/POKéMON/TELEPORT/等待可选YES/ShowMon、城市室外(22,20)、恢复移动及完成后API Save/Continue全部通过；最终四PNG已查看，完整城市第二行与YES/NO、ABRA图形、室外落点/Continue均正常。不是全新游戏连续、原菜单保存或完整传送动画CPU scheduler等价。

原20 CPU固定fixture最终private-ROM复采一致，20室外坐标独立原heal_locations.json核对；Game20点两类legacy身份共40种pending choice/destination与两行问句、原whiteout室内值、Continue/未知身份，以及原完整party DIG两行问句/其他field move剧情全部包含在full。五最终源码（含C共用call helper）与验证期间保持，ROM/state/m36/readonly checkpoint保护哈希保持，git diff --check通过。receipt assets/recreation-teleport-destination/acceptance.json destination-and-question-passed；destination_runtime_integrated=true、teleport_task_runtime_integrated=false、native_last_heal_warp_owner=false。当前启动进程均terminal，无提交/部署。

本轮修正真实TELEPORT目的地和两问句显示。旋转/升空/音乐淡出/切图/隐藏下降/恢复控制整段task仍需接Game；legacy投影不等于持久原8字节lastHealLocation owner。DIG/Rope、完整weather/music/native对象与scheduler/Sprite history、自然QuestLog/Continue回顾、全新游戏所有主支线活动连续及全平台仍待，完整目标继续进行中。


### 2026-10-10 TELEPORT独立native lastHealLocation（最终验证进行中）

- 前轮只核对进度，属于no progress；本轮已接入原8字节LastHealWarp owner（含alignment byte3及signed16 x/y），Save/Continue明确持久、严格8个u8，legacy仅缺字段时按已知身份迁移一次。新游戏/教程Pallet初始化；setrespawn写原室外row且不清padding，单纯HealPlayerParty不改native owner。TELEPORT以raw为权威，不再每次重算canonical table；whiteout有效row按raw map选室内，其OnTransition再写canonical row。原非法map OOB及TrainerTower例外尚未在此范围对齐。
- 原SetLastHealLocationWarp/SetWarpDestinationToLastHealLocation控制CPU1088记录（256编号×4 sentinel＋64完整copy），独立逐20点及字节审计通过，固定SHA25667b93808fb6dde9b84e618e3a14b8a1fe2f1fd80cfb961d499e3087bded2ed78、private-ROM重采一致。无效id保留原字节，复制包含padding。data480/0fail3.29s，native新两专项通过；首次测试调用String.to_json().unwrap编译失败，改正确API后通过。
- 原SetPlayerCoordsFromWarp源码补查确认valid warp优先、invalid warp退raw、负raw落map中点；修正getter及专项，raw字节仍保留。首次full89989/Web88645/Linux41017基于此前版本，不能作这次fallback修改最终验收；最终专项87485两项通过0.51s，最终Web11583/Linux40457进行中，完整回归待最终重跑。
- Linux41017 exit0已验证旧Pallet身份与raw Cerulean(23,20)冲突时真实ABRA菜单/YES/ShowMon按raw落点、恢复移动与API SaveContinue八字节保持；四图已查看，非完整传送动画或全新游戏/原菜单保存。最终源码/protected四哈希已记录且不变。无提交/部署。
- 整段TELEPORT旋转/升空/fade/music/map load/隐藏下降/解锁尚未接Game；native目标handoff/location、weather/music、完整对象与scheduler/Sprite history、DIG/Rope、自然QuestLog/全新游戏所有主支线活动连续及全平台仍待，完整复刻保持active。


最终验收：包含原SetPlayerCoordsFromWarp边界处理的full app2134 exit0，2393通过/0失败/11忽略252.65s；data480/0fail3.29s、最终两native专项0.51s、最终Web11583 exit0 3.11s、最终Linux40457 exit0。Linux真实ABRA菜单/YES/ShowMon/非canonical raw(23,20)室外落点/恢复移动/API SaveContinue八字节保持通过，最终四PNG contact-final已查看。初full89989也exit0，2393pass/0fail/11ignore267.93s，但其源版本早于fallback修正，不替代最终验收。原1088CPU最终80736 exit0 private-ROM复采/独立审计一致；七最终源码hash保持，ROM/state/m36/readonly存档保护hash保持，git diff --check通过。receipt assets/recreation-last-heal-warp/acceptance.json last-heal-owner-passed、native_last_heal_warp_owner=true、teleport_task_runtime_integrated=false；本轮验证进程均terminal，无提交/部署。

额外下一步审计：原20个室外heal map全为WEATHER_SUNNY(2)，TOWN/ROUTE；原FadeInScreenWithWeather SUNNY走default，在palette.active结束后置palProcessingState IDLE，IsWeatherNotFadingIn读取该状态，不是fadeInActive。审计文件arrival-map-weather-audit.json已记录；这是下一实际arrival gate依据，不是已接入Game。完整目标继续active，接下来仍需旋转/升空/fade/music/map-load/隐藏下降/解锁整段TELEPORT及其余全复刻工作。


### 2026-10-10 TELEPORT实际运行任务接入（最终验收进行中）

- 前轮独立native lastHeal WarpData完整范围验收，为progress。本轮ShowMon结束改创建TELEPORT task，不再直接切图；实际Task1锁定/非player freeze/camera delta抑制、ObjectEventTurn face start/seek、57旋转＋33升空、Sprite base y独立偏移168且不改raw坐标/步数、原airborne priority1/subsprite2、palette与mapMusicStopped双门控后复制native lastHeal并map load、隐藏新玩家/SUNNY天气等待、真实y2下降/near-ground Begin/原task14比较收尾/解锁unfreeze/camera均已接Game。USE_TELEPORT effect也启动该任务；DIG/Rope仍待自己的原序列。
- 修正TELEPORT/DIG选择宝可梦参数：原ask提前return导致沿用旧field effect slot，现取实际所选成员，Linux第二成员ABRA验证；TELEPORT重置原cycling/cruise/safari/strength/flash/QL flags及相关vars并转on-foot。不是全部原PlayerAvatar flags/transition历史完成。
- Game每次实际departure callback逐360原CPU记录（4朝向×90）对比全部32task字节及dir/y/priority/subsprite；3原专项0.59s、含CPU新4专项0.61s、原完整party菜单专项1.36s；加20治疗点完整task专项5通过3.02s。原phase3048与initialization764最终private-ROM复采均通过；scope仍是controlled calls，不是自然原scheduler逐帧证明。
- 首check10298因误用不存在的strength_active字段exit101，删除冗余字段写入（原FLAG已清）；编辑脚本一次因comments位置assert失败而未写文件，其后cargo filter0不是验收，改精确位置后正常新专项通过。地图样式未改，无提交/部署。
- Linux15822 exit0，224帧任务/10图片，真实第二成员ABRA菜单/YES/ShowMon/spin/ascent/map-load/hidden/descent/landing/input/API SaveContinue通过，十图已查看。补black screenshot和完整黑屏像素断言，29339通过。额外源码审计发现cold boot sWarpDestination={}，普通Continue不改cache；不能初始化为当前地图。已改BSS八zero、Continue保留volatile cache、实际warp entry保留padding，task1初始data全zero并在首回调采facing/y。新boot/cache六专项4.96s及最终Init版本六专项2.97s通过；Linux21540 exit0，225任务帧/实际black/其余截图通过。
- 原OverworldBasic为RunTasks（weather prio80在TELEPORT prio0之后）→Sprite→UpdatePaletteFade。纠正SUNNY状态轮询到palette更新之前；增加palette已结束/weather仍1、weather0但玩家仍隐藏的真实边界断言。最终weather专项88108、full81689、Web18645、Linux89991进行中；首full52086为2398pass/0fail/11ignore216.24s，旧full24159/旧Web33846均不是此次最终天气顺序源码验收。九最终源码hash已刷新，最终四protected hash待关闭验收。
- 本轮只建立20正常治疗点/普通on-foot玩家的实际任务，既有palette clock、完整原CameraObject/Avatar/direction/Sprite/OAM history、所有warp producers/location、通用weather/music/native scheduler、中途API Save及自然QuestLog/全新游戏主支线活动连续/全平台仍待。完整目标保持active，不能标整体复刻完成。


最终验收：包含cold-boot cache、零初始化Task1及最终SUNNY更新顺序/边界断言的full app81689 exit0，2399通过/0失败/11忽略230.35s；最终teleport task六专项88108 exit0 4.75s（全部20点、360实际native departure callbacks、coords/steps/camera、双gate/独立weather边界、selected mon、boot/Continue/cache和恢复输入/完成后Continue）；最终Web18645 exit0 22.46s。最终Linux89991 exit0，226任务帧、五stage、十PNG final contact已查看，第二成员合法ABRA实际菜单/YES/ShowMon/原旋转升空/full black/map-load/hidden SUNNY wait/下降/landing spin/恢复移动/API SaveContinue及无step新增、raw八字节保持通过。不是fresh-game连续剧情、原菜单保存或完整原ROM自然scheduler等价。

原3048 phase和764 init final private-ROM复采一致，Game逐360 departure callbacks逐全部task字节和scalar匹配；九最终源码hash保持，ROM/state/m36/readonly save四保护hash保持，git diff --check通过。旧full52086为2398pass/216.24s；旧cold-boot但修weather前full24159为2399pass/212.17s，均已terminal且不代替最终源码full。README已更新当前Game接入状态并链接docs/regression-teleport-task，历史receipt保留原范围。receipt assets/recreation-teleport-task/acceptance.json teleport-runtime-integrated，teleport_task_runtime_integrated=true、native_scheduler_equivalent=false。本轮启动进程均terminal，无提交/部署。

本轮将TELEPORT从ShowMon后直接切图推进到真实任务流程。仍有既有palette时钟/完整调度、通用天气音乐、全raw Avatar/ObjectEvent/Camera/direction与Sprite/OAM/history、所有warp producers/location、DIG/Rope、自然QuestLog与Continue回顾、全新游戏所有主支线活动连续及全平台验收；完整复刻目标继续active。


### 2026-10-10 DIG / Escape Rope 共用升降 helper

上一轮状态核对为 no progress；本轮增加 rope_motion 数据层实现及原 ROM 受控 CPU 证据，为实际进展。原 WarpOutObjectEventUpwards 0x080857f0 / WarpInObjectEventDownwards 0x080858a4 共 7680 条调用，覆盖 state0–4、4 priority、4 subspriteMode、两 fixedPriority、八组 signed geometry、连续三调用及 subpriority 0/127/255；独立 Python 算术审计通过，Rust 逐全部32存储字节与 y2/priority/subpriority/mode/fixed/return 对照通过。固定 trace SHA256 beef6b4a5469957901688482b5672cd3dbfd0e0b92733a1d05545245dffc4563，最终 private-ROM 复采一致。

normal path 原升空11次、下降22次；下降保留初始 y2，-16恢复绘制属性但不清 fixedPriority，camera/sound 分支信号另有 source-based test，未宣称已独立采集原音频或 camera 副作用。data全量482通过/0失败3.28s，Web check通过8.98s，git diff --check通过；ROM/state/m36/readonly存档四保护hash不变。本轮进程均已terminal，无提交/部署。证据 assets/recreation-rope-motion-rom/acceptance.json，文档 docs/regression-rope-motion-rom/README.md。

当前仅完成共用垂直 helper，尚未接 Game；DIG/Rope 仍有直接切图实现，held face SpinObjectEvent、任务时序、逃离许可、物品文本、raw escape WarpData、完整切图/weather/music/隐藏到达/解锁待接入。没有宣称实际 DIG/Rope Linux验收或自然 scheduler 等价；完整复刻目标继续 active，其余完整对象/镜头/调度、自然 QuestLog 与 Continue、全新游戏主支线活动连续及全平台验收仍待。


### 2026-10-10 DIG / Escape Rope 旋转决策与地图许可

上一轮共用升降 helper 为 progress；本轮新增 rope_spin::Spin，逐原 SpinObjectEvent 0x0808576c 的 delay/numTurns、held 检查与清除、返回下一朝向及 setter 接受/拒绝决策。原 CPU 2880 记录覆盖 facing0–4、single/held/finished 八组合、六 delay 与十二 signed turns，独立 Python 原源码/Thumb ASR 算术审计、Rust 全样本及 private-ROM 复采一致，trace SHA256 860119461fc5b3185f54cbbf00bed8014e55eb0374205b70866c1e61b959be54。真实朝向在函数内不变，转向请求等待 Sprite held face callback；no-held status16 与 single movement 共存时原 counters 推进但 setter 可拒绝，已保留。不是完整 held Sprite 回调或 Quest Log playback owner。

实际修正 DIG/ESCAPE_ROPE 许可：原本仅凭 legacy escape tuple 导致住宅也可逃离，现两入口先读取 GameMap::allow_escaping。425 张索引地图与原 map.json 逐字段审计（98允许），转换器同步导出；禁止地图仍保留旧 destination、位置与绳子，新增真实 party 菜单/rope 路径覆盖住宅、Route1与Pokemon Center，修正旧住宅测试的错误期待。仍额外依赖 legacy tuple 存在，尚非完整原 raw WarpData/admission owner；这轮未把 DIG/Rope 的直接切图替换为实际任务。

首次 spin C 共用 include 因 main 宏重复编译失败，加入 ROPE_MOTION_NO_MAIN guard 后构建通过；原 vertical 7680 固定 trace 复采不变。最终 data483通过/0失败3.18s；app escape_ 专项7通过0.64s；full app2400通过/0失败/11忽略212.17s；Web check通过6.26s；converter Python compile、git diff --check通过。原ROM/state/m36/readonly save四保护hash保持；本轮进程均terminal，无提交/部署。证据 assets/recreation-rope-spin-rom/acceptance.json 与 docs/regression-rope-spin-rom/README.md。

下一步：escapeWarp 原8字节（SaveBlock1+0x24）、padding保留、signed8 setter坐标扩展、script warp ID、UpdateEscapeWarp facing delta/Forest例外及复制目的地；随后共用原 held face spin＋升降＋palette/music/map load/weather/隐藏/解锁任务、绳子原物品文本，实际 Linux 游戏流验收。完整 raw Avatar/ObjectEvent/Camera/Sprite/OAM/native scheduler、自然 QuestLog/Continue、全新游戏全部主支线活动连续及全平台仍待，完整复刻目标继续 active。


### 2026-10-10 native escapeWarp 原8字节 owner 与目标解析

上一轮旋转决策/地图许可为 progress；本轮新增 EscapeWarp([u8;8])，对应 SaveBlock1+0x24；保留 padding3，SetEscapeWarp 的 s8 坐标扩展写 signed16，完整目的地 copy。SaveState escape_warp_data 严格8u8、缺字段才一次 legacy tuple 迁移（保留旧 observed signed16，不伪造丢失的warpID/padding/history）；缺 legacy 为原 cleared SaveBlock1 八zero。Game独立 raw owner为权威，旧tuple仅mirror/report，正常 Save/Continue 保留所有bytes。

实际接入 setescapewarp 全四 formatwarp 形状及 WARP_ID_NONE；原 map types/facing delta/常磐森林排除与正常event entry writer；DIG/rope目标valid warp ID优先、raw坐标/负坐标midpoint fallback，ShowMon完结取当前raw而非问句旧tuple，copy进volatile WarpDestination全8bytes。原2112 setter/copy CPU记录、400 real-header UpdateEscapeWarp CPU记录独立Python审计、Rust对照及private-ROM复采一致；固定sha256分别85c09bd70e6299718cb37baa258ad69147c73665bd6abf7d0494ba9c35013981、f9c44eecc38ff2c0e1acba03ccd814917447b656dbfc9063c6e0728f9094e3c9。

初app escape_专项8pass/1fail揭示door entry使用actor tile会多加一格；补查原 SetupWarp(position)来自warp-event MapPosition，改用warp.x/y后Route4实际门外(19,6)断言正确，final专项9pass/0fail0.63s。最终data487pass/0fail3.28s，Web check exit0 15.12s，full app2402pass/0fail/11ignore209.22s；git diff --check通过。Linux最终private checkpoint真实START/BAG/rope USE/消耗/冲突legacy忽略/Route4(19,6)/API SaveContinue全bytes保留通过，三图contact已查看。初QA Route3人为坐标位于岩壁且bag未关闭；最终QA改真实门外canonical点并关bag，当前原物品文本/完整动画仍未实现，截图与receipt不宣称完成这两项。ROM/state/m36/readonly四保护hash保持，source九hash记录；本轮进程均terminal，无提交/部署。

证据 assets/recreation-escape-warp/acceptance.json、docs/regression-escape-warp-rom/README.md。控制CPU证明setter/copy/entry函数而非自然native scheduler；本轮没有接整段DIG/Rope Task，仍保留ShowMon/use后直接切图。下一步接原held face spin、11升空/22下降、palette/music/map load/weather/隐现/解锁，以及rope原player use-item消息。完整raw Avatar/ObjectEvent/Camera/Sprite/OAM/scheduler、自然QuestLog与Continue、全新游戏所有主支线活动连续及全平台仍待；完整复刻目标继续active。


### 2026-10-10 DIG / Escape Rope 实际共用任务与 Linux 验收

上一轮状态汇报为 no progress；本轮继续核对真实工作树并完成 runtime 接入/修正与新证据，为 progress。DIG不再ShowMon后直接切图，ESCAPE_ROPE不再use后直接切图；绳子先消耗、显示PLAYER两行原使用文本并等待确认，再进入共用task。Spin通过既有held face/Sprite callback执行，departure保持地图/网格/步数，60旋转回调（20时SE_WARP_IN）后11回调y2升至-88；双palette/music gate后解析当前raw escapeWarp、切图和full8copy。到达重建Sprite y2=0，隐藏等待SUNNY weather fade-in完成，随后22下降回调，-16恢复绘制属性但fixedPriority留至原朝向+held finished完成；完整解锁/NPC解冻/恢复输入，完成帧仍保留task ownership。

原ResetInitialPlayerAvatarState改变未来Avatar而非当前；拆出escape state reset，绳子保留当前bike直到地图加载再onFoot，DIG/TELEPORT显式onFoot保持各入口行为。初专项发现旧y2带到新Sprite造成-172，重建y2归零修正；最终held callback原被同帧普通field清掉，保留完成帧task ownership修正。Linux截图曾揭示item window box_age=0导致无文字框，按DisplayItemMessageOnField即时copy窗口并接正确draw路径修正；最新31张截图已复查，PLAYER两行文本可见、第二成员DIGLETT ShowMon正确。

核对原ApplyCurrentWarp确实保留sWarpDestination；TryFadeOutOldMapMusic先读旧cache再copy escapeWarp。BGMusicStopped实际委托IsNotWaitingForBGMStop，普通播放loop也ready，只有states5/6/7等待；当前state5 owner已正确，所以不引入错误强制fade。补强真实Route4 door entry测试，等待180帧且保持MtMoon普通music后rope仍完成。Linux第三场景自然从Route4(19,6)进入MtMoon再settle/use，原entry writer存raw[3,22,255,173,19,0,6,0]、返回门外/input/API SaveContinue全部通过。三场景任务观察188/190/187帧，10/10/11截图；prepared checkpoints仍不是全新游戏连续剧情或原菜单save。

最终full app handle50942 exit0：2406pass/0fail/11ignore245.17s；初补强test因id_of返回Option编译E0308，修正expect后才重跑此final full。6专项0fail0.60s为补强前source，final full覆盖全部；Web30690 exit0 11.17s（之后仅cfg(test)补强），Linux三场景10130 exit0；首次最终两场景38328也exit0。之前2405全量不代替final source结果。data helpers本轮未变，487全量及7680 vertical/2880 spin/2112 setter-copy/400 entry原CPU复采证据沿用前轮，四固定fixture hash本轮复核未变，没有宣称这轮新采完整native task。

最终source hashes/四保护输入hash/验收receipt在assets/recreation-rope-task/acceptance.json，ROM/state/M36/readonly save保持；git diff --check通过，本轮所有启动进程terminal，无提交/部署。docs/regression-rope-task/README.md及三个helper/owner README已更新接入现状，历史receipts保留原范围。native_scheduler_equivalent=false。

下一步仍需原task priority8/80及完整scheduler、full raw Avatar/ObjectEvent/Camera/Sprite/OAM与direction NONE/history、完整MapMusic1/6/7/fanfare和通用weather、bag-return fade/自然QuestLog与Continue回顾，以及全新游戏全部主线支线活动连续验收/全平台。完整复刻目标继续active，本轮不是最终交付。


### 2026-10-10 MapMusic 控制状态、真实换曲与离港渲染回归

上一轮DIG/Rope实际任务批次为progress；本轮新增map_music原控制存储、实际state1/6/7换曲和新原ROM证据，为progress。原fadenewbgm是fade32后立即bgm，旧曲淡出被覆盖；现fadenewbgm/fadedefaultbgm走speed8 state6，等待原TRACK停止及Task_Fanfare inactive后播放next。state7支持淡出后新曲从零gain淡入；替换进行中过渡只改目标，不重启fade。PlayNew/Stop为state1，SpecialMusic比较current避免重启；playbgm接state1并支持save flag。原Main状态0/2/3/4/未知不变，state5只等TRACK，state6/7额外等fanfare，stale fadeInSpeed保留规则已实现。

原ROM2520受控CPU记录：七操作（Main/Reset/PlayNew/Stop/FadeOut/FadeTo/FadeToIn）、十states0–8/255、active/inactive TRACK、真实存在/不存在Task_Fanfare、songs0/293/65535、speeds0/4/255。逐current/next/state/fadeIn/ready和setter fade interval独立Python原源码审计；Rust逐2520记录/动作核对；private-ROM最终复采一致，trace SHA256 a33dff0e3033653556cb8b63b79d0c460f17d39ea690f34520580460e326a561。不是完整原scheduler/PCM等价；此前510 stop/fade fixture在final full继续通过。

首次接入全量2403pass/5fail249.12s揭示旧即时事件期待及真正漏StopMapMusic：原进化每row StopMapMusic+Overworld_PlaySpecialMapMusic，现保留stop使每row重排同曲；原src/main.c在callbacks/RunTasks后MapMusicMain，Game拆begin/finish音乐阶段到帧末，保证callback发出的state1在同帧music poll播放。普通fanfare计数器零时destroy callback后再允许换曲。地图直接enter/dismount外部测试补一个实际frame，已经相同saved曲不重启的旧测试改正确期待。后一次2407pass/1fail240.53s为S.S.Anne测试game_on没有初始BGM；补正常SpecialMusic初始化后target1pass0.44s，再final全量2408pass/0fail/11ignore274.62s（54286 exit0）。初u8/u16 fixture编译错误已修；不拿任何旧失败run替代final结果。

Linux实际S.S.Anne OnFrame fadenewbgm/50hold/departure验证：先settle SSAnne music，再原scene var触发；旧曲frame1、SURF仅frame137出现，五PNG复查。初QA误用vars dict（真实为tuple list）、错误水上坐标导致初曲SURF、断言字段写ss_anne而原script标签SSAnne_Exterior，均修正为私有checkpoint真实dock(32,13)、vars tuple/实际script标签。实际渲染曾触发WAKE_TILES读index512越界，原FRAME(8)是8*32=256byte而非512；改0x100 stride，专项覆盖两个wake及全部四smoke画面，最终实际scene不再崩溃。

截图同时发现船体只显示小部分，不能宣称船体画面通过。原gfx151与当前dimensions同为128x64，size4096，gObjectEventSpriteOamTables_128x64为四64x32子精灵tiles0/32/64/96及priority1/2；完整子精灵layout/位置/priority应用仍待，是下一优先具体缺陷。音乐正确和无崩溃不替代完整离港场景验收。最终Linux rope/dig/natural cave-entry三场景再次通过188/190/187观察帧，31PNG复查；全体36截图仅限本范围。原菜单save/全新游戏离港或所有剧情连续没有证明。

最终data488pass/0fail4.37s；Web final83290 exit0 7.49s（后仅test初始化修改）；audio features=audio 两zero_speed tests pass0.13s，修正speed0 fade-in不强制speed1，保持loaded loop零gain。初未启audio运行0test不作为证据；final portable/full原控制测试已通过。final ship实际82363 exit0、escape57626 exit0；原ROM/state/M36/readonly四保护hash保持，九source hashes复核，git diff --check通过。本轮进程均terminal（最后原replay58262 handle missing、verification.json完整固定结果）；无提交/部署。

receipt assets/recreation-map-music-transition-rom/acceptance.json与docs/regression-map-music-transition-rom/README.md；旧stop及rope任务README链接当前控制实现，历史receipts保留。下一步修圣安奴船体native subsprite绘制；其后仍有direct PlayBGM/PlayNewMapMusic全producer、完整fanfare/script wait/临时fade/track interpreter、全对象/Avatar/Camera/Sprite/OAM/native scheduler/weather、自然QuestLog/Continue、全新游戏全部主线支线活动连续及全平台。native_scheduler_equivalent=false，完整复刻目标继续active。


### 2026-10-10 原版 NPC 子精灵与圣安奴号完整离港验收

前一状态汇报核对了仍在运行的全量测试，为 verified wait；本轮完成最终证据、视觉检查和台账收尾，为 progress。船体缺块的根因是把原 pic-table 的64×128 tile-stream当成整体矩形；原gfxInfo为128×64，原表四块64×32分别取tiles0/32/64/96。新增独立extractor与ObjectSubsprites数据，接入NPC分块位置、翻转、像素和priority，裁剪使用实际子精灵并集。没有重生成picture bank。所有152图形绑定、9表、54cases、318独立piece由原GetObjectEventGraphicsInfo CPU采样1479行核对，固定trace SHA256 bb91d9838367f2131191a48441cbd7080dcb64aa95242160a3c40f532264f7ee；最终private ROM复采一致。原128×64 PNG参考验证四种翻转，app验证多个偏移下bounded/unbounded全像素和priority一致。

离港位移改原整数Sprite.x2=-(slide/5)，保留boat ObjectEvent逻辑坐标；offscreen读上一帧x2，wake在hold结束后显示，烟独立保持生成位置。新增测试证明位移不改px或raw current/previous coordinates/步数。最终Linux私有SSAnne checkpoint跑完1340观察帧：汽笛frame60/1155，SURF frame137，返回VermilionCity (23,34)、scene var2和API save正确。额外等待90帧后检查实际城市画面，START打开/B关闭通过；8张最终截图已查看，船体完整、淡入结束后画面与菜单可见。不是全新游戏船上剧情或原菜单save验收。

最终app 2410pass/0fail/11ignore 244.64s，data490pass/0fail5.49s，Web wasm32 check通过38.94s。早先2408结果在新测试/最新位移修正前，不作为最终source结果；首次参考PNG尺寸assert失败后的0-test运行也不作证据。ship_专项6pass包括3项无关friendship测试，不宣称6项专用离港测试。最终Linux补验handle94838 exit0，app PID4150914/4152765均terminal且完整success footer；data/Web均terminal，原ROM/state/M36/readonly四hash复核保持，git diff --check通过；无提交或部署。

证据assets/recreation-object-subsprites/acceptance.json、docs/regression-object-subsprites/README.md。历史MapMusic receipt保留原缺船体范围，README链接本轮修复。native_scheduler_equivalent=false：原CPU证明绑定与stored layout，未执行完整AddSubspritesToOamBuffer或自然scheduler。runtime当前普通NPC取elevation cases0/1/2；原longgrass3/4/5需要回调写入的缓存状态，fixedPriority历史、OFF/IGNORE_PRIORITY、全局OAM排序/容量、player/camera/VRAM/scheduler仍待。全新游戏全部主线、支线、活动连续通关及全平台仍待，完整复刻目标继续active。


### 2026-10-11 子精灵表缓存与原版 primary OAM 回退

上一轮完整船体与验收记录完成，为progress；本轮新增回调缓存、primary绘制修正及原ROM证据，为progress。NPC此前每次绘制按previousElevation重新选table，现使用Sprite生命周期的独立缓存；新建/重建/释放回到0，实际Spawn/Begin/Finish ground pass才更新，FixedPriority保留旧值，clear动作及无trigger回调不重写。player/NPC/camera ground-cache lifecycle、新Sprite固定flag、NPC Save/Continue重建及实际子精灵priority都有专项验证。get_object_ground暴露ground-owned cache，不宣称覆盖Rope/Teleport已有单独phase字段或完整共享Sprite状态。

原ROM受控调用UpdateObjectEventElevationAndPriority (0x080681ec)65536行：四坐标pair、fixed两态、16历史previousElevation、全部256packed table/mode byte、两个OAM byte。实际pair提供grid0/3，未独立采grid15；grid0保留history所以验证全16 lookup。512行额外调用IsLongGrass (0x08059f4c)和SetObjectEventSpriteOamTableForLongGrass (0x08068154)，覆盖256behavior及disableCover两态，原predicate恒FALSE且helper不改Sprite。66048trace hash 2fbb9f9878f8c4529527a586b5220ecc22b98d556367eaf78ebe05dac771acb2。此前把long-grass3/4/5普通选择列为待实现过宽，原火红回调不会选这些表，不能引入Emerald行为；历史receipt范围保留，README已纠正链接。

缓存table0暴露原primary回退缺陷：TownMap raw16×32与primary32×16不同，Seagallop raw32×128与primary64×64不同；现用原OAM宽度按tile stream采样、gfxInfo corner确定位置/裁剪。原GetGraphicsInfo核对全152 primary dimensions（primary.csv hash fcae64bb7d672212da60a9e601e6715413603b184f9650448da916c34cf67f99），原ROM pic-table读取TownMap/Seagallop首图2304 bytes（hash760663c17be1551efedde9f8e62c2dcdff65878c345464bc8c281c7a1b49c349），独立PNG/gbagfx packing审计一致。初PNG参考测试失败先揭示透明RGB不canonical，再揭示TownMap16×16打包不等于32×16硬件primary布局；改为原ROM tile streams与native所选source palette重建参考，未把生产代码改成错误PNG布局。data逐像素/四翻转通过，app逐240×160全画面像素及原anchor bounds通过。不是硬件palette buffer或完整自然OAM CPU证明。原picture bank未重生成，extractor --check仍一致；新增独立base-OAM asset。

最终app2413pass/0fail/11ignore257.51s（42438 exit0），data493pass/0fail5.00s（27135 exit0），Web check6.78s（97574 exit0）。primary修正前2412app/491data和Linux只作历史诊断，不替代final。最终Linux76121 exit0：真实SSAnne OnFrame完整1340观察帧、cached table1/boat rawcoords保持、两horn frame60/1155、SURF frame137、VermilionCity(23,34)/scenevar2/API save正确；90framesettle及START/B输入恢复通过，8张最终PNG已查看。prepared checkpoint仍不是全新游戏船上剧情或原菜单save。

验收assets/recreation-subsprite-state/acceptance.json及docs/regression-subsprite-state/README.md；原ROM/state/M36/readonly四保护hash保持，final source hashes逐项复核，git diff --check通过。启动进程全部terminal，无提交/部署；native_scheduler_equivalent=false。下一步仍需Rope/Teleport与ground共享Sprite table读写、完整player/surf/camera/virtual/affine/OFF/IGNORE_PRIORITY、全局OAM历史/容量和scheduler；自然QuestLog/Continue以及全新游戏全部主线、支线、活动连续通关与全平台仍待。完整复刻目标继续active。


### 2026-10-11 子精灵模式、Rope/Teleport 传递与原 OAM 输出

上一轮ground table cache/primary OAM修正为progress；本轮新增独立mode bank与真实phase读写、绘制修正及CPU证据，为progress。明确此前下一步措辞有误：Rope/Teleport的subsprite字段实际是subspriteMode，不是subspriteTableNum。table继续只由ground callback写；mode独立初始化(has tables→ON)、release/rebuild，并在Rope/Teleport实际step前读取live值、step后写回。到达weather wait后读取当前模式而非硬编码1，原phase恢复保存mode；没有把mode0当table0覆盖地面历史。get_object_ground同时暴露两个字段。NPC OFF走primary OAM，IGNORE_PRIORITY保留parent，其余enabled mode用childpriority；普通非surf/非ShowMon玩家OBJ/BG priority也按相同规则，surf独立blob及所有producer仍待。

原BPRE AddSpriteToOamBuffer (0x08008a64→AddSubspritesToOamBuffer0x08008ad0)真实受控CPU输出：152 gfx×4 mode×3 table(0/1/2)×4 parentpriority×4 flips=29184 cases、29616 OAM rows，逐attr0/1/2核对shape/size/position/flip/tile/palette/priority。固定x50/y60、tile123、palette7、OAM limit128，不证明capacity截断或全局排序。独立Python按原C corner/表布局审计每行，再Rust用runtime数据验证全部；private-ROM最终复采逐bytes一致。trace hash b8e619a9adf88a1ce79d2a8176a0ba199e087ec73f011a9026fd84cf86fd126b。原Rope/Teleport phase fixtures在final data继续通过，本轮未新采完整自然field tasks。

mode专项最终6pass/0fail0.90s，含旧cache/ship及新mode/rope/teleport三测试，不宣称6项全新。初Teleport测试错误期待departure保存arrival slot14，纠正原源码只arrival保存；之后错误期待synthetic mode0 arrival完成。原BPRE在结束阶段以slot14保存mode比较cardinal1..4，mode0停在落地后的旋转状态，不能改成slot15使其虚假完成；测试保留原行为、其他modes恢复并结束，普通新Sprite ON到达完成。测试arrival也先rebuild清掉departed Sprite base displacement以匹配真实mapload。上述初failed targeted不作final通过证据。

最终app2416pass/0fail/11ignore235.47s（19966 exit0），data494pass/0fail4.48s（9839 exit0），Web8.29s（57629 exit0）。Linux escape三场景38497 exit0：rope/DIG/natural cave-entry观察188/190/187帧，逐live mode bank与phase mode比较，完整文本/ShowMon/升降/warp/隐藏等待/落地/输入/API SaveContinue通过，31PNG复查。自然Abra第二成员party菜单TELEPORT40205 exit0：226观察帧、11PNG、输入/正确Cerulean raw lastheal目的地/API SaveContinue通过；42最终截图已查看。Teleport最初contact.png不存在，生成实际11图contact-final后复查，未把失败查看计为完成。

证据assets/recreation-subsprite-mode/acceptance.json、docs/regression-subsprite-mode/README.md；前README链接分清table/mode，历史receipt范围保留。四保护ROM/state/M36/readonly hash保持，source hashes记录，git diff --check通过；启动进程全部terminal，无提交/部署。native_scheduler_equivalent=false。下一步仍需graphics change/affine/buried/virtual等所有mode producer、完整player/surf/effect/camera共享Sprite属性和VRAM、全局OAM历史/容量/自然scheduler、QuestLog与全新游戏全部主支线活动连续验收/原save菜单及全平台。完整复刻目标继续active。


### 2026-10-11 新游戏开场连续验收与双子岛水流提前停止修正

上一轮为进度汇报，未新增实现或证据，分类no progress；本轮复核当前工作树并发现/修正真实剧情缺陷，为progress。旧新游戏m01–m05五节点虽通过，但开局已经带seafoam_b3f_current_stopped/seafoam_b4f_current_stopped。根因refresh_seafoam_currents在所有地图加载和落石结束时检查两个楼层，在首次Route20初始化隐藏落石前就把未隐藏的drain pair当作完成，永久跳过原推石谜题。原B3F/B4F脚本只在对应OnTransition判定，Route20只在原STOPPED flag未设置时重置链。

删除全局helper及两个调用，交由已有原编译楼层脚本判定/切layout。Route20缓存清理读同一原flag；has_flag兼容旧mirror，原set_flag/clear_flag同步mirror，不再提前生成。没有静默重写旧存档，无法仅靠stop marker区分真实解谜和旧缺陷。旧opening/checkpoints保留为缺陷证据，新连续起点使用checkpoints-fixed。新增测试覆盖开局/无关地图/首次Route20/未完成楼层/另一楼层不误判/对应楼层完成/完成链保留/clear原flag清mirror。已有准备fixture的未解谜状态显式清原bit；不是删断言掩盖问题。

专项6pass/0fail0.44s；full app53892 exit0：2417pass/0fail/11ignore221.21s；Web92869 exit0 15.85s。此后仅移动helper与解释文档到has_flag说明前，未改执行逻辑，Linux Continue QA重新构建当前source通过。data本轮无修改，494全量沿用前批，不宣称本轮新跑。原规则依据decomp B3F/B4F/Route20脚本，本轮没有新增原CPU采样或自然原ROM全剧情证明。

Linux48416 exit0：全新private save实际开场/命名/Charmander球/研究所对手战/Route1/常磐Mart包裹/返程Oak图鉴五节点全部通过304.7s，4battles/1whiteout，重试按自然流程，未加宝可梦/等级/物品/flag/warp。command census newgame1/press683/step_frames1802/press_sequence736/wait_until16/save5。newgame由debug命令启动intro，save为API，不证明原标题/存档菜单。全部五archive无提前stop marker；从各副本Continue等待90帧/截图QA30054 exit0，五PNG contact已查看、阶段原件hash保持。初截图脚本把Game.cmd返回data误作完整response导致KeyError，修正后重跑成功，不把首次失败计通过；一次glob m*.json扫到manifest KeyError后改m0*.json范围。

receipt assets/recreation-fresh-main-20261011/acceptance.json、docs/regression-fresh-main-seafoam/README.md。四ROM/state/M36/readonly保护hash保持，source/evidence hashes记录，git diff --check通过。所有本轮process均terminal，无提交/部署。旧m24路线明确依赖错误calm layout，完整fresh验收到双子岛时必须推石解谜，不能把旧prepared通路宣称原版正确。下一步从新m05实际存档继续森林/小刚，完整主支线活动、原save菜单/QuestLog、完整Sprite/OAM/scheduler与全平台仍待；完整复刻目标继续active。


### 2026-10-11 双子岛真实楼梯/落洞/冲流接入与森林驱动中毒修正

上一轮双子岛stop判定与m01–m05验收为progress；本轮新增runtime修正、真实洞口证据及驱动修正，为progress。B3F→B4F来源地图无条件scene=1误伤两处普通楼梯；原EnterByFalling脚本才是writer。删除强制写入，新增楼梯回归先在旧code复现1!=0，再修正。真正原冲流脚本测试揭示B4F_OnFrame/OnWarp因两个special不runnable，新增ForcePlayerToStartSurfing与SeafoamIslandsB4F_CurrentDumpsPlayerOnLand；后者共用原有北向StopSurf任务，清saved music。隔离extractor输出只有map_scripts两roots的runnable改变，其余objects/triggers/references/specials四文件bytes不变，正式只安装map_scripts；最终--check通过。

实际hole测试进一步揭示Fall结束漏VAR_TEMP_1原writer，以及OnWarp surf请求被晚执行的地图初始化覆盖、普通水步误用Seafoam初始on-foot规则。接FallWarpEffect_7的Seafoam+surfable条件至现有fall完成点；初始化提前到OnWarp前，已有surf在普通water steps保留，land才退出。原完整七phase落洞下降/晃屏仍未接，本轮不宣称native animation/scheduler等价。QuestLog playback skip亦未在当前field runtime实现，正常play producer已接，完整QuestLog仍待。

专项最终9pass/0fail0.61s（59059，saved-music补强前）；direction独立1pass0.61s，final full覆盖全部。最初helper插入重复IsPlayerSurfingNorth注释导致放进struct，93级联编译错后移动到impl；首次stair-only专项6pass1fail揭示未启用OnFrame，actual-hole专项8pass1fail揭示surf被取消，均修正，不计为最终通过。早full85184 exit101：2418pass1fail旧field-current test用scene1抑制guard但当时OnFrame不运行；按原起点27,21/三script steps改断言。中间full48777 exit0：2420/0/11ignore278.20s，在savedmusic最后补强前；final full40693 exit0：2420/0/11ignore290.77s。data78906 exit0：494/0/4.63s（最终data assets相同），Web17040 exit0 4.01s（最终source）。不再拿中间通过替代final。

Linux final hole82244 exit0：私有m05副本、Route20真实reset、debug准备B2F(23,8)后实际按键落洞，800frames/20状态变化，原B3F current→B4F(27,21)→三步(27,18)、surf与scene0/API save/START/B解锁；final stair30986 exit0：实际楼梯进入B4F(15,9)on-foot/scene0，不再假冲流。prepared setup非全新游戏自然到Seafoam；本轮原规则是decomp source，无新ROM CPUtrace。7final PNG contact已查看（含poison回家），所有stage原件hash不改。初probe get_vars命令不支持，改private API save/read，不把失败计通过。

主线从fresh m05首次stage89097实际grind到L10并进入森林，FieldPoison pending+dlg已完全打印，但Game.settle_whiteout只step8不A，陷入等待。保留forest-poison-stall.json/旧完整protocol，确认代码与live数据缺陷后SIGINT known PID213849，handle89097 exit130；不是timeout当终止。frlg.py pending+dlg改正常tap A，其余pending等待。prepared1HP Poison副本回归47867 exit0：正常步行触发、中毒晕倒文本确认、妈妈正常治疗后HP22/field解锁，未debugheal。新真实stage85383已从原m05 hash重新启动，forest-brock-fixed-driver，源码/二进制hash记录launch.json；该stage仍live、未完成森林或小刚，下一turn持续poll同handle，不重新启动。

证据assets/recreation-fresh-main-20261011/acceptance-seafoam-current.json、docs/regression-seafoam-current/README.md；旧开局receipt范围保留并链接新owner。四保护ROM/state/M36/readonly hashes保持，m05原件619d56f7…不改，gitdiffcheck/pycompile/extractorcheck通过；本轮仅85383继续live，其余已terminal。无提交/部署。后续仍要全新全部主支线活动、真实Seafoam Strength谜题（旧m24路线依赖错误calm）、原save菜单/自然QuestLog、完整rawSprite/OAM/scheduler/落洞任务及全平台。目标继续active。


### 2026-10-11 原版落洞下降/晃屏 CPU 证据与真实森林恢复续跑

上一轮双子岛producer/poison-driver修正为progress；本轮受控原ROM四phase采样、独立审计及复采固定证据，为progress，主线同时verified wait。首poll85383明确stilllive，启动source/binary hashes未变，不重启。其后实际森林FieldPoison晕倒/治疗流程完成，log记录attempt1后在ViridianCenter(7,4)正常replan，修复已在非prepared主线中生效。后续latest ViridianForest(5,18)、CHARMANDER L11、HP16、no pending，仍未宣称m06或Brock通过。

原七callback table 0x083cc034按ROM pointer与Thumb对照绑定；本轮仅FallWarpEffect_3/4/5/6原CPU 0x08084580/0x080845f4/0x080846ac/0x080846c8。8305 rows分576/7680/4/45，每次重新加载原state再改privateRAM；y/角点/coordOffsetY/全部模式/表0或63/速度1,2,4,8及synthetic-1/accumulator/restore guard/saved mode/有符号shake边界。独立Python逐return、y2、rawObject flags、packedmode/table、prioritybyte、16signed taskwords和raw pan存储核对，整数wrap/负振幅算术减半来自原Thumb，不凭视觉估计。

初phase6 audit失败8260行揭示探针PAN_X地址读错0x03000e80；读原SetCameraPanning literal为0x03000e98，修正后重采88411 exit0，8305 rows全审计通过。初错trace保留诊断，不作fixture。finalprivate-ROM replay18476 exit0，与fixture逐bytes相等，固定sha2563bc8a8f4c26fabc162da437dab7f6e2165784422be8e1a4dd0d617f0af59a35e。ROM/state/M36/readonly四hash保持。没有调用phase1/2/7或自然native scheduler；没有runtime integration，不能把受控phase证据宣称完整落洞动画通过。

证据assets/recreation-fall-phase-rom/acceptance.json、docs/regression-fall-phase-rom/README.md/trace.csv及verify_fall_phase_rom.py；C通过编译，Python审计/复采通过，gitdiffcheck/pycompile通过。runtime与正在运行main source/binary均未变，不重复无关2420app/494data/Web检查。采样/复采进程均terminal，主线85383仍live，下一turn继续该handle确认m06/m07和阶段存档。无提交/部署；完整主支线活动、全fall arrival phase及rawSprite/OAM/scheduler/自然QuestLog/原save菜单和全平台仍待，目标继续active。

本轮稍后同一85383实际完成m06：log `[ok] m06 at PewterCity (15,18) t=820.6s`，actual archive29977bytes，SHA256f7abbc344c6b3ecde0664fac7fc3ee6eb665ef39bd33b824ba05b7cd9bea8554，CHARMANDER L11/HP16，原Pewter map flag及gym guide场景通过驱动断言。固定m06-progress.json保留live progress的这个时点，避免后续m07更新造成证据hash陈旧。m06 API archive副本Continue QA2694 exit0，90framesettle/START/B，2PNG已查看，原件hash保持/无Seafoam提前stop。accepted-m06 receipt只接受该节点；stage整体仍live且m07未通过，当前Route2北草地自然grind L12，不注入等级/物品/flags。live protocol前缀census只有press/step_frames/press_sequence/wait_until/save。source/binary仍与launch一致，下一turn继续85383，不重启。


### 2026-10-11 落洞四阶段 Rust scalar 实现

上一轮状态核对实际poll85383仍live，分类verified wait。本轮新增firered-data::fall_phase，实现原FallWarpEffect_3/4/5/6的signed16下降、速度累积、ObjectEvent rawflags、独立mode/table恢复、落地与camera shake状态及TRUE同帧dispatcher信号，为progress。原priority byte和无关taskwords保留，camera输出是requested偏移，原rawY基线32由owner处理；ground triggers只写不在scalar消耗。两个sound ID按原callback source绑定，CPUtrace不采音频，未宣称音频ROM实测。

生产Rust对8305原CPU固定fixture逐完整taskdata/y2/rawflags/packedmode/table/prioritybyte/return/pan与callback输出一致，覆盖576/7680/4/45。初测试parser错误读取column19，修成out_data18/callback17；首次fail保留session65278，不作通过。final data49985 exit0：495pass/0fail3.29s；Web2805 exit0 7.25s。rustfmt仅新文件、gitdiffcheck通过，四保护ROM/state/M36/readonly hashes保持。acceptance为assets/recreation-fall-phase-rom/rust-scalar-acceptance.json。app运行逻辑未改，2420app结果沿用上批，不宣称新跑。

尚未把scalar接入advance_warp_fall；当前游戏仍只有近似到达fade，phase1/2/7的天气/heldmovement/camera ownership、groundcallback调度和完整自然落洞证明待完成。85383本轮连续poll仍live，同一log只有m06通过，小刚未验收，无重启、无提交/部署。完整复刻目标继续active。


### 2026-10-11 落洞到达任务接入、warphole修正与第一徽章连续验收

上一轮Rust scalar与8305原CPU fixture对照为progress，本轮接入真正游戏到达任务/修正冰瀑warphole/完成m07证据，为progress。保留洞口出发20/60帧，地图建立后启动fade/music/weather、锁控制与对象、camera reset2/held face/liveMODE保存/priority1/mode2隐藏；weather开放仍yield，下一帧原下降，-16处恢复mode/清fixed并原groundBegin/草效果，落地请求stop/landing回调并SE_M_STRENGTH；phase5同帧开始shake，12次4/-4/4/-4/2/-2/2/-2/1/-1/1/-1，完成后下一帧恢复camera/NPC/controls，随后才执行Seafoam surf/temp1。draw与对象visibility使用同一个pan。独立MODE不会覆盖TABLE缓存。

初旧test16fade即结束断言失败11241，补真实arrival逐帧assert后7828 targeted pass。首次Linux9977错误期待B3 current->B4也有fall，protocol证明B4为原脚本普通warp，修QA，非runtime缺陷；44169中间通过。早full59879及69443各2419pass1fail11ignore：冰瀑原warphole直接stage2而无arrival初始化。提取start_fall_arrival共用入口、真实薄冰test要求全部到达phase；32606 targeted1pass0.39s。补ground effect共享helper后最终source不再变。finalfull37056 exit0：2420pass0fail11ignore218.80s；Web89066 exit0 7.53s。data source未变，本轮沿用上一批495，不宣称新跑。

最终Linux98508 exit0：prepared m05私有副本、Route20reset/B2F23,8准备后实际洞口按键，700单帧观察B3F23,9全部phase/12pan/隐藏prioritymode/锁，完成后原current script到B4F27,18surf，API save/START/B恢复。36121 exit0：另一私有副本party=[]仅防偶遇，debug准备Icefall1F8,4后实际上/下/上踩薄冰，300单帧观察warphole到B1F8,3on-foot全部phase/12pan、菜单输入/API save；不宣称自然剧情到达或真实party链。19最终PNG含menu两contact已查看。receipt assets/recreation-fall-phase-rom/runtime-acceptance.json，docs/regression-fall-task/README.md。原8305phase3–6 fixture仍是受控CPU；phase1/2/7本轮依据decomp，没有自然ROMscheduler/全camera/OAM/VRAM/QuestLog证明，native_scheduler_equivalent=false。

主线同一85383终于exit0：m05->m06->m07，2157.2s/84battles/2whiteouts，通过原Forest/Pewterguide与Brock，正常练级进化L16后打赢，最终CHARMELEON L17 HP15/47；实际FLAG_BADGE01_GET/FLAG_DEFEATED_BROCK/FLAG_GOT_TM39_FROM_BROCK/LEADER_BROCK/TM39全部存在。m07archive30992bytes sha256b1fbcf415b6cb2b34a28abec3e9e3d02a4fcb05f4203ba9e1e5e9ddad74bafdc，m07a自然grind33680bytes sha2561a8674905663479f186a6e6a6c97f8175a41b71f379b7b0b488e70e74aafa460。完整protocol census press4011/step10466/wait116/sequence6015/save3/get_flags3，无注入；初census允许列表漏只读get_flags，补正，不是作弊flag写入。2422 Continue私有副本用当前binary，90frame/START/B、badge/TM39保持、两PNG已查看、原件hash不变。receipt acceptance-m07.json。记录playthrough使用原launch的旧binary，不能称该story覆盖新fall实现；本批Linux单独验证fall。

全部四保护ROM/state/M36/readonly hash保持，gitdiffcheck/pycompile通过，无提交/部署。m07证据封存后已从原m07存档启动83360推进m08_route3/m09_cerulean，route3-mtmoon-launch.json记录final源码/driver/binary/startsave hash；新stage仍live，下一turn持续poll83360，别重启或宣称m08/m09已通过。完整主支线活动、Seafoam真实Strength谜题、原save菜单/自然QuestLog、共享Sprite/OAM/scheduler与全平台仍待，完整复刻目标active。


### 2026-10-11 落洞入口/天气/结束原CPU补证、重复冲浪修复与定身法驱动修复

上一轮fall到达接入/warphole修复/自然m07验收为progress；本轮新增原回调CPU证据、实际warm-surf修正和Disable驱动修复，为progress。首次poll83360stilllive，不因时间重启。原FallWarpEffect_1 0x080844bc/_2 0x08084564受控CPU9264行：入口8192（4dir×4mode×table0/63×全部256 OAMbyte）+48single/held override guards；天气1024（256pal state×4phase int16 index含synthetic边界）。逐taskwords/rawflags/mode/table/OAM不相关bits/held action/Sprite.data2/preventStep/camera state独立Python审计，初采40857 exit0，私有ROM复采5533 exit0，fixturehash eea969a4de619b4f69950f7c5b1916ae4fa174af8d6c85d2f533013158e6da87。实际天气其他状态全部+phase但returnFALSE，不能同帧落下；mode capture不是table，已有held override保留，不采QL playback。

原_7 0x08084708另32受控分支：原Pallet grid native land7,7行为0/water14,24行为21，只改SaveBlock1 group/map为Pallet/B3F/B4F/B2F与coords、foot/surf flag、var0/9。原cameraReset1/panX0/Y32/callback0x0805ae75、控制锁/preventStep清0、task15删除、var/surf/help条件逐审计。cold blob按input Sprite.inUse bitmap选择最高free slot60；warm synthetic effect-id0x55不变，不能当真实blob自然scheduler。最终加bitmap支持独立slot计算，前finish-before-bitmap保留历史。finish fixturehash45108040bf5b2a32b38158d0f9c710b82c7dea3cf6a8fbb2954fa93f036af3b1；两个fixture完整私有复采51301 exit0逐bytes一致。日志保留受控CPU下DMA诊断，不证明硬件视频/VRAM一致。结合旧8305phase3–6只是全七callback局部状态，native_scheduler_equivalent仍false。

CPU finish/source QL_GfxTransition_StartSurf揭示force_surf_avatar每次请求重建blob/重启动画，原已surf则保留。新增surfing guard；真实special测试旧body82751 fail counter37->3。先误期待四帧stub后仍37，65395 full2420pass1fail11ignore335.51s实际41；按原harness四frames修正，并额外立即helper检查37/animation保持，然后真实special确认41。最终71324 exit0：2421pass0fail11ignore340.59s；Web11242 exit0 16.10s，data源未变沿用495不宣称新跑。Linux27626 exit0：private m05副本实际B2F洞口到B3/B4原current700单帧、12pan/全部phase/输入/API save正确，10PNG final contact已查看。原protected ROM/state/M36/readonly四hash不改。

同一自然83360确认实际停滞：Route3(39,12) LASS ROBIN JIGGLYPUFF用Disable封SCRATCH，phase moves/cursor0/HP与foeHP稳定，driver反复A且无turn消费，不是观察timeout。route3-disable-stall.json记录recent重复拒绝/native state，第二只读debug连接2s未获响应（串行服务）；原play档只m07，暂无新checkpoint，不能保存本次mid-battle进度。初receipt只看最后state恰在msg清空间隙assert失败，改扫recent>=2拒绝确认。保留旧完整protocol后SIGINT knowndriverPID327726，83360exit130、Gamefinally关闭app，然后才从原m07启动42795新目录。没有因时长重启或删除旧输出。

frlg.py：moves页面检测原disabled拒绝先A关闭，标记该slot，选有PP且可伤害的其他slot；若无可伤害slot但有合法status可用，正常status turn让Disable计时推进。steer也读native move_count/当前PP，slot列表按active battler signature更新；native"disabled no more"文本清标记（此小补丁在42795启动后，live保留launch版本，不因此重启）。battle_move_to也确认disabled拒绝页，避免方向被吞。Prepared actualRoute3 Robin验证78921 exit0观察SCRATCH拒绝->slot2 EMBER获胜，但截图仍battle回场fade暗，补90frames+START/B后22170final exit0；private m07仅HP=max/debug起点，未注入敌move/timer/trainerflag。final原生拒绝状态9samples、move slots0/2、LASS_ROBIN defeated、2PNG清楚已查看；不叫完整自然主线通过，也没声称测试到了Disable过期页。

receipt assets/recreation-fall-entry-rom/acceptance.json、docs/regression-fall-entry-rom/README.md。C编译/Python独立审计复采/pycompile/gitdiffcheck通过，无提交/部署。42795新自然路段仍live：当前已L18至Route3，自然补抓/训练家/月见山待完成；launch记录final Game/binary、原m07 hash及driver launch源（只新增expiry块后重建hash，明确说明）。下一turnpoll同42795，不重启或声称m08/m09已过。完整主支线活动、Seafoam自然Strength、原save菜单/QL、共享Sprite/OAM/VRAM/camera和自然scheduler、全平台仍待，目标active。


### 2026-10-11 原保存任务时序修正与月见山连续验收

上一轮状态汇报poll42795确认stilllive并发现m08新checkpoint，分类verified wait。本轮按当前source与原decomp start_menu.c重新检查：旧save_write立即写盘、Saving固定60帧、结果音效早于打印、成功自动关闭未等SE、失败脱离stats且普通A可直接关闭。改为Saving printer完成后DoSave（增加GAME_STAT_SAVED_GAME），下一callback打印结果，结果printer完成才SE_SAVE/SE_BOO；成功等待IsSEPlaying关闭后才消耗60帧，held A提前结束并SE_SELECT；错误不等SE但满60帧后必须held A，不自动关闭/B关闭。任务占有末尾文本，普通dialogue输入不再抢先移除。Field_AskSaveTheGame的VAR_RESULT也从预写TRUE改为任务返回时成功1/失败0，取消仍0。沿用现有Dialogue打印器，非新增原CPU采样；完整glyph timing、不同游戏覆盖/损坏档、原QuestLog SaveQuestLogData及全平台存档一致性仍待。

初target39674 exit101：24pass1fail，旧script-save test仍按200frames预算。更新等待覆盖打印/音效/结果delay并强化返回值前后断言；79209 final exit0：25pass0fail6.71s。新增success-printer/SE gate/held A与error60frames/B无效/失败VAR_RESULT测试，menu路径额外验证未打印完不增保存次数。Web35273 exit0。full34833最后poll确认stilllive，日志/tmp/firered-save-full.log；尚未宣称full通过。最后源码改动仅SaveDialog注释，测试执行逻辑不变。data源未改，495沿用前批非本轮重跑。

Linux16242初exit1：QA把stats list当dict，actual menu已成功，解析错保留linux-initial-stats-parser目录/log。改dict解析后47602 final exit0：独立private cwd和save.json原m07副本，实际START/SAVE NO拒绝不写、YES/overwrite、Saving打印前bytes不变、成功保存统计、恢复START/B及--load独立重启位置保持。5PNG contact已查看，不操作项目固定slot、不宣称原标题Continue选择或Web实机。acceptance assets/recreation-save-menu-timing/acceptance.json（full pending）。

同一自然主线42795本轮正常terminal exit0，m08 MtMoon_1F18,37与m09 CeruleanCity0,20通过，806.1s/27battles/1whiteout；自然PIDGEY L6与CHARMELEON L21，DOME_FOSSIL1。完整protocol census press1327/step4383/sequence2850/wait46/API save2，无状态注入。m08 archive36872bytes、m09 archive33416bytes，完整hash见acceptance-m09.json。43549当前binary私有m09副本--load重启，90frame settle/START/B/两PNG查看通过、原archive hash不变；不是原标题Continue选择。story仍使用原launch binary，不称覆盖本轮保存菜单，保存由独立Linux验证。

已从原m09 archive启动74877自然华蓝对手路段 --until m11_rival；launch记录Game/driver/playthrough/binary/start-save hash，输出assets/recreation-fresh-main-20261011/cerulean-rival.log，最后poll live，未宣称m11通过。下一turn继续同34833完整测试及74877主线，不因时间重启。无提交/部署；完整主支线活动、真实Seafoam Strength、原保存剩余差异/自然QuestLog、完整Sprite/OAM/VRAM/camera/scheduler和全平台仍待，目标active。

本轮随后同一34833完整测试terminal exit0：app2422pass/0fail/11ignore230.99s；acceptance更新final pass并封存full-tests.log，不再pending。原ROM/state/M36/readonly四保护hash逐项复核保持。主线74877仍待继续验收。


### 2026-10-11 新游戏覆盖身份与实际保存失败验收

上一轮保存任务时序/m09自然验收为progress。本轮poll74877 confirmed live，不重启；重新检查原start_menu.c、新游戏初始化与QuestLog保存逻辑，发现普通覆盖提示缺少gDifferentSaveFile身份，以及QuestLog序列化仅排序clone、RAM场景游标不更新。新增transient different_save_file：constructor/Continue false，实际intro结束NewGameInitData true，DoSave尝试结束后即使失败也false；拒绝不改，不用trainer ID推断、不写入存档。两个menu/field caller共用原overwrite predicate：有效/不可读slot或!different才问；new+empty/invalid直接Saving，new+valid完整四页原WARNING并默认NO，同游戏默认YES。可读JSON按Continue同一SaveState parser区分有效/损坏；存储不可读不当作空槽。

SaveQuestLogData准备点在SAVING打印前排序真实bank并更新next cursor；原serialize仍只排序副本。当前field runtime没有live recording owner，因此没有伪造CutRecording/SceneEnd，完整QL producer、recap/Restore等仍未实现。runtime scene save/restore test补强wrapped next3->real sorted next0且native scenes3/4/5/6完整保留。source依据原decomp，非本轮原CPU trace。覆盖专项8组合（new/same×slot有效与否×menu/field）验证default cursor/完整warning pages/refusal identity，actual intro/load生命周期assert加强。

93207 target exit0：26pass0fail7.88s；85005 full exit0：2423pass0fail11ignore214.13s；38069 Web exit0。data源未变，495沿用前批，不宣称新跑。Linux13631初exit1：错误加载旧冒险后再跑要求fresh naming的intro，named0；保留linux-initial-loaded-intro。改为旧m07只占菜单槽、进程无--load的新游戏；81073第二次exit1：QA用全部dtext而非当前dpage，误把错误第一页当已到最后页；保留linux-initial-error-page-audit，非runtime问题。修QA按当前页码，本轮36117 final exit0。

最终Linux独立cwd/private save slot，实际debug-newgame开场/两次命名、START/SAVE四页warning defaultNO/拒绝bytes不变，再确认YES且save.json.tmp用目录故意使原atomic write失败，旧存档bytes保持；错误最后页等1000frames不自动关、B无效、A正常关；失败后重试普通overwrite defaultYES并保存成功。另一空白进程newgame+坏JSON slot直接Saving并写有效卧室档；--load重启该档后移除slot，同冒险仍普通overwrite defaultYES，NO取消。五最终PNG contact已查看；两初失败不计通过，不宣称原标题NEW GAME/Continue选择、Web localStorage实机、全部存储错误或原flash bytes一致。源码与证据hash见assets/recreation-save-overwrite/acceptance.json、docs/regression-save-overwrite/README.md。ROM/state/M36/readonly四保护hash重新核对保持。gitdiffcheck/Python compile通过，无提交/部署。

自然主线74877仍live，当前Route4实际练级，CHARMELEON L23、EMBER用尽后实际改METAL_CLAW，野生战继续消费回合；m11_rival尚未通过。保留cerulean-rival-launch.json原source/binary，不能宣称该story覆盖本轮新保存逻辑，保存由单独Linux验收。下一turn继续同74877检查自然对手节点，并推进完整QL录制/播放、全主支线活动/Seafoam真实Strength、Sprite/OAM/VRAM/camera/native scheduler与所有平台。完整复刻目标继续active。


### 2026-10-11 Quest Log实际物理对象快照基础与自然L26节点

上一轮新游戏覆盖身份/失败验收为progress。本轮首poll74877 live，同一华蓝路段不重启。检查Quest Log scene owner与field组件，发现active NPC列表不足以构造原QL_RecordObjects所读全部16物理槽，特别是退场槽身份及Native selected flags。新增quest_log_object_component按槽读live player/NPC/camera身份与方向/高程，coords来自native signed16 object_coordinates而非sprite pixels；ground stop/cover/jump/cache、anim enable/disable、offscreen/invisible、pause backup、jump-disabled、copyable来自已有物理bank。对象释放前缓存identity及其余persistent selected fields，移除只清Active，复用重建；camera采用原SpawnCameraObject gfx18/movement8/local127，camera helper跟随该sprite不会把ObjectEvent.trackedByCamera从player转移过去。

新增optional SaveState.quest_log_object_components（16个Option<ObjectState>）保留selected records，非完整16×0x24 raw native ObjectEvents/padding。未知legacy/unsupported active metadata为None，load后未支持的retired identity不补零；snapshot仅全16可用才成功，capture_live_scene先检查再改VAR_QLBAK。ordinary ResetObjectEvents恢复known empty pool。新增read-only get_quest_log_objects，complete只表示selected entries可用，不是原scheduler/游戏完成。当前还没有启动事件录制或scene/action owner，完整native producer timing、CutRecording、recap与final Restore仍待；没有把snapshot基础宣称自然QL通过。

新增runtime测试验证fractional sprite与native currentCoords区别、退场仅Active改变、Copyable/ground/cache/pause标志、API save parse/Continue、复用清新record、legacy未知阻止捕获且不改backup vars、mapreset重建、实际camera生成/退场。初70456 exit101仅新test误调用不存在load_map，改enter_map；51195 corrected target exit0：10pass0fail3.35s（camera最后断言随后补，全量覆盖）；旧70832 9pass只原tests不替代final。84337 final full exit0：2424pass0fail11ignore216.11s；1014 data exit0：495pass0fail4.88s；50425 Web exit0 30.59s。

Linux51435 exit0：m09原件private副本legacy load→unknown selected slot，debug准备PalletTown8,9 ordinary mapreset→16 known selected entries；实际nav12,1/camera culling retirement，再API save/private --load重启，退场slot identities/coords/copyable保持，START/B正常；4PNG contact已查看。prepared setup不是fresh自然到Pallet/完整原ROM回顾；mapping来自当前runtime与原decomp，没有本轮新CPU比对或全ObjectEvent原byte证明。assets/recreation-quest-log-live-objects/acceptance.json、docs/regression-quest-log-live-objects/README.md记录source/reference/evidence hash和scope。ROM/state/M36/readonly四保护hash复核保持，gitdiffcheck/Python compile通过，无提交/部署。

同一自然74877完成m11a_grind：CHARMELEON L26，76battles后原checkpoint37142bytes SHA25687144dd1939d前缀（完整值在acceptance-m11a.json）。prefix至首次API Save command census无注入，主segment仍live，不把m11a当m11_rival通过。66914 current binary私有m11a --load/90settle/START/B，两PNG已查看、原archive保持；不宣称原标题Continue选择或story覆盖新QL快照（story仍旧launch binary）。下一turn继续同74877推进第二成员/实际华蓝rival，并在16-slot基础上接入真实QL事件admission/action callback/Save Cut；全主支线活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler与全平台仍待。完整复刻目标active。


### 2026-10-11 Quest Log首次进城、真实步行与保存结束记录

前轮状态答复本身为no-progress；本轮重新核对当前worktree及74877 live，完成实际修改和验证。接入live RecordingScene/EventPolicy owner：setworldmapflag按原17首次到城镇标记置pending，field sprite pass后写Arrived事件42；map section采用原region_map_sections.json完整197项排序和exact map元数据，Viridian=89，非Dex area/display prefix。普通foot walk/run在实际tile-step入口写native movement；不从通用动画速度推测动作。callback、map cut policy、脚本CutRecording、save_write先cut再sort真实bank、newgame/load清owner已接入。readonly对象诊断扩展owner及raw scenes。完整native callback2/task对应仍待。

最新初测试失败并非漏写walk：旧坐标Viridian7,9向下不通行，人物留原地。保留initial-blocked-tile-test.log，改北侧road21,1并明确assert人物实际移动；target1pass0fail0.30s。全量78502 terminal exit0：2425pass0fail11ignore223.76s；新增exact native map/未知map不猜/17flag范围数据测试，78148 final data496pass0fail3.82s；87349 Web wasm编译exit0。数据最后追加仅cfg(test)测试，不改变已验runtime。Linux54567 terminal exit0：m01 private copy、isolated cwd准备Route1，后实际按键跨connection进Viridian，event42/89及foot up0x11；START/SAVE真实菜单确认后Wait1/End，独立--load保留scene history且owner0、START/B可用。四PNGcontact已查看。准备位置使用debug warp，非自然全程、原标题Continue选择、Web localStorage或新ROM CPU证明。

证据assets/recreation-quest-log-arrival/acceptance.json及docs/regression-quest-log-arrival/README.md。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。仍待NPC steps、fieldinput triggers、face/bump/jump/bike/surf/current/graphics动作，所有叙事/deferred events、完整scheduler、recap及Restore。不能把arrival局部验收算完整QL通过。

自然74877仍live，日志与protocol确认小拉达自然L14（已学HYPER_FANG）和CHARMELEON L26，m11a存档保持，m11_rival尚未验收。旧story launch binary不覆盖这批runtime，保留独立证据界限。继续全主支线/活动剧情、Seafoam真实Strength路线、全部Sprite/OAM/VRAM/camera/native scheduler、Web/Linux及其他dotzuki平台验收；完成复刻目标active。


### 2026-10-11 Quest Log普通NPC动作入口与完整场地锁

上一轮arrival/save-cut批次为progress，本轮重新poll74877 live。原ObjectEventSetSingleMovement在QL记录状态调用QuestLogRecordNPCStep；held剧情动作不是同一入口。runtime接入普通NPC AI实际issue：wander/lookaround/face-and/rotate的face/dock、normal/slower walk、back-and-forth/route碰撞normal walk-in-place。使用本对象local ID/mapNum/mapGroup及native action code，不从sprite插值或anim推断、不在完成时重录；NPC重复face保留。fieldlock采用已有field_controls_locked，包含script、boulder、VS Seeker和resetpending；recording callback delay gate也补同锁。

两新增测试显式准备scene后驱动真实AI：同目标collision reservation产生第一对象walk-right0x13与第二对象in-place-left0x27，native identity正确，4插值ticks不重录；script_lock=false但VS Seeker resetpending仍阻止记录。另一test重复rotate face不去重，slower walk写0x08+direction。初95422编译exit101仅测试freeze tuple及Self作用域错误，保留log后修正；12903 corrected target2pass0fail0.59s；65176 final QL target13pass0fail1.49s。

94771旧full在field-lock补强前启动，已因source版本更新对确认PID454830发SIGINT，terminal101（signal2），不作为最终验证，不是超时重启。34501 final full terminal exit0：2427pass0fail11ignore232.29s；68078 data496pass0fail4.90s；9479 final Web wasm compile exit0 45.70s。93100 final Linux exit0：m01 private copy/isolated cwd，debug准备Viridian18,23，原NPC7无NPC/party/flag/RNG注入，玩家不移动、idle500frames产生face与walk/native local7 map1/group3；START/SAVE真实菜单结束记录，独立--load完整history保持、START/B响应。四PNG contact已查看。初script-lock-only Linux结果保留单独目录，不替代final。

assets/recreation-quest-log-npc/acceptance.json、docs/regression-quest-log-npc/README.md记证据/source/reference hash。四保护输入hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU trace、原标题Continue选择、Web actual runtime或完整原scheduler对应证明。NPC初次静止生成及所有movement type仍待；fieldinput/player/graphics、全叙事/deferred events、recap与final Restore仍待，不能宣称完整QL完成。

同一自然74877仍live，protocol确认RATTATA自然L17/HYPER_FANG、CHARMELEON L26，正在Route4真实战斗练级，m11_rival尚未验收。主线仍原launch binary，不拿本轮prepared QA替代自然story。继续全主支线/活动剧情、Seafoam真实Strength路线、全部Sprite/OAM/VRAM/camera/native scheduler及Web/Linux/其他dotzuki平台验收；完成复刻目标active。


### 2026-10-11 Quest Log玩家实际turn/face/bump/jump及骑车冲浪编号

上轮NPC批次为progress；本轮确认同74877 live，对照原PlayerSetAnimId/QuestLogRecordPlayerStep及BikeTransition入口。新增record_quest_log_player_action复用完整field-controls lock；普通idle face按原0..3去重，短转向fast in-place0x29..2c、foot bump slow0x21..24、bike bump normal0x25..28、ledge jump2 0x14..17在实际issue处记录，不放通用动画helper或script held入口。ordinary tile starts补supported flat bike/current0x31、downhill/faster0x35、uphill/normal0x10、surf/fast0x1d，对foot run/walk保留原code。当前forced/spin/shore及全部特殊stair动作仍待，未宣称全player coverage。

新增tests：one-frame turn不走tile、idle face只一条；raw InputState连续hold40foot/24bike各两次32/16-frame bump且不每帧重录；Route1实际ledgejump只一条、airbornepad无伪turn/walk；实际flat bike/downhill/surf第一tile开始用各nativecode。初68274 target exit101 12pass1fail：旧arrival test比较全scene bytes，stmt stub推进frames允许正常idle face flush，不是重复arrival；改比较decoded event42集合而保留普通actions，42701 target16pass0fail0.92s。最后补ledge test后48726 final full exit0：2431pass0fail11ignore215.49s；3147 Web compile exit0 15.10s。data runtime未改，496沿用NPC前批，非新跑。

Linux83450 initial exit1：给press_sequence40个Down却仅step40，TCP每press插release只消费20个，START排在剩余方向后，初误归因于未结束bump。保留linux-initial-input-queue-pending；93125中间extra-settle版本exit0保留，不能替代最终精确输入。读debug_frame_input原实现纠正：20个Down按键×press/release=40frames，83733 final exit0。m01 private copy/isolated cwd，debug准备Viridian7,9；真实short Right/Down turn写fastturn和idleface，不走tile；20方向taps/40frames写两slowDown bumps且无walk，玩家pos不变，queue空后START/SAVE真菜单，独立--load history完整且START/B响应。raw unit tests证明连续held；Linux证明重复taps，不混淆。最终四PNGcontact已查看。

assets/recreation-quest-log-player/acceptance.json、docs/regression-quest-log-player/README.md保留source/reference/evidence hash。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU、原标题Continue选择、Web actual runtime或完整scheduler证明。新研究field_control_avatar源确认gFieldInputRecord按实际成功trigger只置对应cause位，不能从全部pad或modal前后猜；下一批接该真实owner。graphics、remaining forced/ride/spin/shore/stair、NPC初始/full types、全叙事/deferred events、recap及final Restore继续待。

自然74877仍live，近期protocol确认RATTATA自然L19/HYPER_FANG、CHARMELEON L26，Route4真实战斗继续，m11_rival尚未验收；story原launch binary与本轮prepared新runtime证据分开。继续全主支线/活动剧情、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki交付平台；完整复刻目标active。


### 2026-10-11 Quest Log真实field trigger与自然华蓝劲敌完成

上轮玩家动作批次为progress。本轮对照ProcessPlayerFieldInput/gFieldInputRecord/QL_RecordFieldInput，新增成功trigger owner helper，非每帧pad或modal变化猜测：START实际opening、nonnull NPC script selection、generic BG script/PC/recognized flavor A、resolved Door direction2。原mask00FF00F3清START/SELECT位但仍有inputcommand；A仅cause bit0，Door bit5，native dpad1..4。NPC记录在port立即执行script前，CutRecording保留起始input。原ShowStartMenu/DoDoorWarp在QL_RecordFieldInput前Lock，caller显式传locks_field保nextDelay1；NPC script setup尚未native执行lock，保持其原顺序，不从opened UI猜。

新增3test：empty A不record；START只有maskedInput1条及delay1，菜单Down/B不追加field；NPC A+Up仅[1,0,2,0]；Pallet真实Door[20hex,0,2,0]及delay1。56424 initial编译exit101仅错误enum import，修crate module及door standing6,8；89182第二target exit101 2pass1fail，test在press后begin_frame清掉A edge，改先begin再press；42568 final3pass0fail0.53s。61189 full exit0：2434pass0fail11ignore235.56s；20867 Web exit0 3.71s。data未变，496沿用前批非新跑。

57016 Linux exit0两独立cwd/private m01副本：Viridian20,13实际START/B、转向/A与现有woman交谈、paged dialog、START/SAVE真菜单；第二先准备同记录scene再Pallet6,8实际turn/方向入家门，START/SAVE；各独立--load exact scene history保持且START/B可用。解析到End停止，不把unused zero script capacity当input；核对maskedSTART、A和Door方向payload。7PNGcontact已查看。source/protected/evidence hash在assets/recreation-quest-log-input/acceptance.json，docs/regression-quest-log-input/README.md说明scope。保护ROM/state/M36/readonly四hash保持，gitdiffcheck/Python compile通过，无提交/部署。没有新ROM CPU、原标题Continue选择、Web localStorage或完整native phase/priority证明。OnFrame/sight、step/wild、walking sign distinctions、arrow/stairs/其他warp、registered item、hidden/water/special BG handlers仍待；graphics/其他actions、全narrative/deferred event、recap/Restore/fullscheduler仍待。

同一自然74877已terminal exit0，不再poll为live：m09->m11共4109.7s、206battles、0whiteouts；RATTATA自然83battles练至RATICATE L22，m11b_trainee38571bytes SHA256c963dc043a75前缀；劲敌首attempt胜、money168->456，m11_rival36440bytes SHA256b763495015b8前缀。核对RIVAL_CERULEAN_SQUIRTLE defeated、VAR_MAP_SCENE_CERULEAN_CITY_RIVAL=1及FLAG_HIDE_CERULEAN_RIVAL。完整protocol census press6164/step22324/wait344/sequence15133/save3，无直接状态注入。31054 current runtime private --load/90settle/START/B通过，两PNG已查看；不是原标题Continue或原ROM全程对照，也不把旧story launch binary当本轮QL input自然证明。完整checkpoint/protocol/source launch hashes见assets/recreation-fresh-main-20261011/acceptance-m11.json。

确认旧74877 terminal后启动自然新66738：从保护m11_rival继续m10_cascade小霞道馆及m12_bill_ticket，独立cascade-bill output，current source/driver/binary/start档hash见cascade-bill-launch.json；新节点尚未接受。本轮保存原m11a/m11b/m11档，不用prepared QA替代story。全主支线/活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及全dotzuki平台仍待；完整复刻目标active。


### 2026-10-11 Quest Log原版护士治疗事件

前轮状态答复为verified wait：确认66738自然主线及11915完整测试live，本轮继续同handle，没有因等待重启。接入此前noop的SetUsedPkmnCenterQuestLogEvent special，原护士YES链在HealPlayerParty之后写无payload事件11；不挂通用治疗，母亲/whiteout不误记。保持原admission：Center事件不能启动新scene；同id/同action index重复通知抑制，后续实际再次拜访推进index应追加。初68529/25099两次test失败分别是错误期待启动scene/抑制后次拜访，改测试符合原源码，不修改writer/admission策略，日志保留。

新增2项测试真实护士脚本：两次恢复HP/PP、GAME_STAT_USED_POKECENTER递增，事件index3/5；同index重复通知bank不变；NO、普通HealPlayerParty和无active scene special不创建Center记录，保存/load保持。64086 target exit0：2pass0fail0.62s；11915 full terminal exit0：2436pass0fail11ignore213.01s；95942 Web terminal exit0编译2.32s。data未修改，496沿用前批非本轮重跑。

45566 Linux terminal exit0：自然m11_rival原件各private副本，active分支准备VermilionCity15,7首到scene后真实步行进中心，idle分支直接准备中心；实际护士问答NO保持伤员且不写事件，YES恢复全部HP，active写一次11/index25、idle不启动记录。两分支START/SAVE真菜单、独立--load exact场景bank与START/B通过，8PNG已查看。assets/recreation-quest-log-center/acceptance.json和docs/regression-quest-log-center/README.md保留source/reference/protocol/evidence hashes与scope。ROM/state/M36/原只读及入口m11存档hash均保持。prepared不是自然到Vermilion、原标题Continue或新ROM CPU；Web仅编译；完整回放/final Restore/native scheduler不宣称完成。无提交/部署。

自然66738仍同process live，m10a_kit及m10b_caught已写，真实捕获ODDISH L12，目前Route24自然练级；m10_cascade/Misty和m12_bill_ticket尚未验收。保持原cascade-bill launch binary/source与本轮Linux新binary证据分开。继续全主支线活动、Seafoam真实Strength路线、剩余field input/actions与叙事/deferred events、完整Quest Log回放、Sprite/OAM/VRAM/camera/native scheduler以及所有dotzuki平台。完整复刻目标active。


### 2026-10-11 Quest Log实际离开地点事件35

前轮Center批次为progress。本轮同66738自然主线确认live后，接入原LoadMapInStepsLocal phase4的CheckDepartingIndoorsMap/TryRecordDepartedLocation：51对原inside/outside表由新extract_quest_log_departures.py从只读decomp/constants/map metadata生成，id连续0..50，首匹配与中间楼层保留pending；VAR_QL_ENTRANCE/FLAG_SYS_QL_DEPARTED源规则，森林/联盟双方向，RockTunnel/Seafoam按native player currentCoords（包含+7 border）判断。基地→GameCorner保留基地pending、事件后转Cornerpending，Corner保持played_slots门控；event request真实locationId，拒绝也按源清pending。RecordingScene成功Safari事件立即finish；禁用地图cut移至内部实际warp owner，修此前仅public enter_map生效遗漏。没有用通用室内外猜测或放宽gate。

20328初target exit101只有新test错误idle/save_write API，保留initial-test-helper-errors.log；改现有idle_frames及保存切断+JSON roundtrip。50987 corrected3pass0fail0.44s；80080 data target2pass0fail。36718 final app terminal exit0：2439pass0fail11ignore247.39s；22623 data terminal exit0：498pass0fail5.50s；3008 Web terminal exit0编译22.80s。重新extract比对51pair完全相等。

Linux25391/89460两个初run terminal exit1，均Home/Forest完成但Corner出口driver选普通地板10,13；第一次仅到该格，第二次多按Down碰墙，保留initial-runtime/second-runtime及driver/protocol。door-diagnostic get_map确认实际South arrow9,13，final5175 terminal exit0三个独立private m11副本：实际Home step退出、Forest北口、Hideout staircase回Corner再从9,13实际出门。记录startType2/原location0、6、35，Corner没游玩不追加事件；START/SAVE真菜单、各独立--load exact scenes与START/B通过；10最终PNGcontact已查看。测试直接played_slots只证明policy，不宣称实际slot producer接通。

assets/recreation-quest-log-departure/acceptance.json、docs/regression-quest-log-departure/README.md保留完整source/reference/evidence/hash和scope。保护ROM/state/M36/原只读四hash与自然m11入口保持，Pythoncompile/gitdiffcheck通过，无提交/部署。没有新ROM CPU、原标题Continue、Web actual/localStorage或完整callback2/task scheduler证明。新发现source参考GameCorner warp x10/11/12而runtime9/10/11（arrow9），本轮不修改地图metadata；当前prepared QA不能证明其原ROM地图坐标一致，需后续专项核对。完整QL events/recap/final Restore/native scheduler仍待。

自然66738同process仍live，仅m10a_kit/m10b_caught存在：Route24 battle，ODDISH仍L12、CHARMELEON现L28。不能把强成员升级当目标草系练级成功，下一轮核对实际训练/参与经验流程；Misty/m10_cascade及Bill/m12_bill_ticket均尚未验收。保留原launch binary与本轮新Linux版本范围，继续全主支线活动、Seafoam真实Strength、全部Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki平台。完整复刻目标active。


### 2026-10-11 当前出战招式/PP驱动修正与自然走路草L13

前轮离开记录批次为progress。本轮先确认自然66738 live，完整协议证明ODDISH真实出场/获得过经验，fainted后无经验；不修改游戏经验规则。进一步实际观察换入CHARMELEON后SCARY_FACE/GROWL与多次no-PP拒绝：frlg.steer_to_landing_move误读冻结的场外party[0]，不是当前battle moves。新增只读battle.player_species/moves/pp取自Battle.player；驱动用实时招式/PP，支持变更招式集，旧binary按battle-party实际身份唯一匹配，拒绝猜测重复身份。4项Python回归通过。grind_lead新增可选finisher_species，仅m10两段使用：ODDISH先出场，真POKEMON菜单换CHARMELEON，原存活参与者分享XP，无HP/PP/EXP/等级/结果注入。

Linux37397初probe exit1仅API save并不支持传path（实际写private.json）；99446第二probe exit1是private ROOT覆写后未缓存pokedex书，修保存读取与先prime原书，失败记录均保留。84430及final56104 exit0：m10b原件private副本，实际field菜单换ODDISH领队，步行遭遇WEEDLE L7，actual partner switch并EMBER获胜，ODDISH973->999和CHARMELEON17056->17082，各+26EXP且存活，攻击PP实际减少。私有API observation档--load90frames/START/B通过，全新final after档SHA与已验证reload输入完全相等；5PNG已查看，won在fade中，清晰after_reload单独标注，不能冒充即时战斗回场。45426 Web terminal exit0编译2.43s，debug build通过7.19s；本轮Rust只有readonly debugJSON，未重跑full2439，前批数字不是本轮full结果。Pythoncompile/gitdiffcheck、ROM/state/M36/原只读四保护hash与原m10b保持。assets/recreation-cascade-switch-training/acceptance.json及docs/regression-cascade-switch-training/README.md记录完整scope、census/source/evidence；没有新ROMCPU、原标题Continue、菜单SAVE、Web实机或完整scheduler证明，无提交/部署。

已验证原PID497976仍是66738对应main driver，并保存实际no-PP/stale moves观察后SIGINT，随后工具确认terminal exit254；不是因等待过久重启，旧全部protocol保留。新cascade-bill-switch初shell日志放输出目录导致CLI在game启动前exit1；移外后17459真实续跑两场，随后野ABRA在switch当回合合法Teleport，helper误要求已结束battle还存在menu而terminal exit1，保留protocol/log及精确source快照。修仅driver：逃跑无XP，计入真实battle后继续；player_species核对实际出战，替代仅maxHP猜测。确认17459 terminal后启动18175 cascade-bill-switch-v2，同m10b自然archive继续，launch/source snapshots经SHA精确匹配当前driver。

18175自然完成m10c_grind：14实际wild encounters（包括真实Teleport逃跑），ODDISH L13/HP36/EXP1281、CHARMELEON L28/HP46/EXP17364，两者相比m10b均累计+308EXP。m10c52284bytes SHA256bd51250ac66b前缀（完整见acceptance-m10c.json），manifest row bytes/SHA核对；prefix至首真实API save command census press_sequence1081/step_frames1342/press250/wait_until14/save1，无直接状态注入。24943私有current binary --load90frames、START/B、私有API Save后整个party与checkpoint完全相等，原档hash保持，2PNG已查看。m10c是自然培养阶段节点，不是Misty/Bill或标题Continue/menuSAVE证明。18175仍live继续m10d L16和m10_cascade/m12_bill_ticket，继续同handle观察。

完整目标继续active：全部主支线活动、Seafoam真实Strength、原ROM GameCorner出口坐标专项、剩余field输入/actions/叙事deferred事件、QL回放及final Restore、完整Sprite/OAM/VRAM/camera/native scheduler、所有dotzuki平台仍待；不将局部修正与单测当完整复刻。

### 2026-10-11 游戏厅ROM与默认warp到达 / m10d

原BPRE rev0直接MapLayout/Header/Events/group-table读出游戏厅南口x9/10/11，runtime正确，decomp参考x10/11/12不作为这份ROM的坐标依据；无mapmetadata改动。独立ROM/Pallet RAM入口准备后，原游戏厅和玉虹市门实际按键出入结束34,22。Linux初停34,21，修默认Door/Fade到达owner：原门隐藏/25callback/open/held down/14callback close/等待fade-weather-wipe/解冻；cave facing步行，arrow不走。PaletteFade finishing tail、opened scene door保持、locked script-held经过箭头不误warp（修一岛SetSail争用）已接，专用fall/stairs/escalator保留。最终2443app pass0fail11ignore216.03s，Web2.89s，data未改沿用498；Linux双向通行/菜单及原版-当前正常/2x画面已查看。初full9fail及所有探针/编译/测试错误保留；golden仅增上批3readonly battle fields，旧state精确等、旧fb hash保持。原scheduler/GPU/BG-OBJ独立画色/所有到达producer未宣称等价。

m10d49336bytes SHA256668e89f5a20783e6af0f52d362ce6d7ce2234fa9e793a9e7b8b59717fa7c5d14，自然ODDISH16/43/EXP2550，原manifest/second-save prefix无注入，私有current --load/START-B/API Save全party exact，PNG已看，acceptance-m10d.json。Misty第一轮whiteout、第二轮实际learn覆盖ABSORB为SLEEP_POWDER/noPP循环，证据保存并验证PID563175 SIGINT，18175terminal130。driver新增真实summary status替换/保护唯一攻击/HM，fight actual live moves/PP，9Pytest pass；19940独立cascade-bill-learning-v3由m10d继续，小霞/Bill及真实新学习流程尚未验收。四保护hash保持，无提交部署。完整story/event/Seafoam/QL/原scheduler/全平台目标active。


### 2026-10-11 原版普通/滑动门音效、自然学习确认与小霞策略续跑

前轮状态核对未改变实现；本轮完成门音效验收及主线驱动修正。用户原ROM唯一32项DoorGraphics表0x35b5d8：19 normal/13 sliding，逐项metatile/sound/size和ROM图像/调色板指针匹配导入表。实际MapHeader/Layout/block链验证玉虹市游戏厅门34,21为0x294/sliding、真新镇玩家家6,7为0x2A3/normal。新增door_sound_effect，三条开门路径（脚本、交互进入、默认到达）按原分类选SE；closedoor按源只动画无开门声，unknown lookup按源else选SLIDING。未按外观猜测。

初生命周期/静态参数编译失败与测试首sliding门定位/4frame stub音效断言错误全部留档。最终新目标2pass；24881工具terminal exit0：全应用2445pass0fail11ignore278.97s；数据498pass0fail3.27s；Web wasm32编译23.96s。Linux26885 exit0两份私有m10d准备位置后真实往返：GameCorner9,12→City34,22→Corner9,13及Home4,7→Pallet6,8→Home4,8，分别两次正确SE start，无另一门声，START/B通过，4最终PNG已查看。不是听音/PCM比较、自然地图入口、原ROMCPU callback或Web实机证明。四保护输入及m10d hash保持，assets/recreation-door-sounds/acceptance.json及docs/regression-door-sounds/README.md存证，无提交/部署。

19940 v3已工具terminal exit143且进程不存在，协议/CLI证明4次真实whiteout，无Misty/Bill节点，不猜测143原因。learning-review已确认真实summary Down0→1/A，ODDISH保留ABSORB并SLEEP替换SWEET，前缀命令无状态注入；该自然学习证据仅v3 source。修driver命名招式缺失/dry时从当前battle物种/招式/PP评分，不再仅选首attack；攻击全dry则可用剩余合法status PP。m10馆内战后ODDISH HP<80%或ABSORB PP<10，真实出门/护士/返回，未改游戏战斗规则。11Python回归pass；首fake状态快照重复菜单导致多次确认断言失败，改确认后实际模式转换。Pythoncompile和gitdiffcheck通过。

确认旧main terminal且无其他main后39485启动cascade-bill-strategy-v4，从保护m10d到m12，独立output、外置log、launch/source/binary SHA归档，已poll同handle live；尚无新节点验收。完整目标active，继续全主支线活动、Seafoam实际Strength、完整QL回放/final Restore、Sprite/OAM/VRAM/camera/native scheduler及所有dotzuki平台，不能以局部测试代替完整复刻。


### 2026-10-11 小霞补给出口参数修正与楼梯原版差异审查

前轮门声/driver批次为progress。本轮39485工具确认terminal exit1：v4两场馆内战后到Gym8,17准备补给，enter_warp新调用错误传8,18为两个参数，TypeError multiple expect_map，whiteouts0、无Misty/Bill节点。保留完整旧protocol/log及failure-review.json；修为原helper tuple (8,18)，新增AST检查每个静态warp调用绑定实际helper签名，12Python回归pass，gitdiffcheck通过。四保护输入及m10d原件hash保持。未改游戏状态/战斗数值，旧失败不作为补给路线成功。

确认v4 terminal后44371启动独立cascade-bill-strategy-v5，m10d→m12，外置日志及source/binary SHA归档，当前同handle live，尚未补给/小霞/比尔验收；继续观察同进程，不能因观察超时重启。Rust runtime未修改，不重跑前批2445/498，仅说明沿用门声运行版；新Python12项为本轮结果。

核对native field_fadetransition.c/overworld.c/region_map.c，明确4项现有stairs缺口，assets/recreation-default-stairs-audit/findings.json保存source hashes：Task_StairWarp目的地应走FieldCB_DefaultWarpExit，而当前直接统一淡入；default selector缺Task_ExitStairs；缺gExitStairsMovementDisabled一次性producer/gate；出发浮点actor.nudge替代原sprite x2/y2固定点并遗漏timer>6 upward delay。后续需固定点偏移、反向fast walk-in-place、16步归零/天气淡入/camera restore，以及Continue/QL/region-map producer，不将本轮源码审查当实现或ROMCPU时序验收。

完整目标active，所有主支线活动、真实Seafoam推石路线、完整QL回放/Restore、Sprite/OAM/VRAM/camera/native scheduler和所有dotzuki平台继续待；无提交/部署。


44371同handle再poll live。v5自然补给新增协议验收：Gym战后ODDISH L17 HP0，实际退出City31,22→Center7,8，护士恢复全队（ODDISH45/45、CHARMELEON71/71）→实际返Gym8,18；全段whiteouts0，前缀仅get_state/get_map/press/press_sequence/step_frames/wait_until，无状态注入。nurse-route-v5-review/acceptance.json含四实际state、prefix/slice/launch SHA及命令census；历史协议证明，无当时截图，不宣称SAVE/Continue或Web验收。当前已进入Misty STARYU L18，满血ODDISH出战，尚无胜利节点，保持44371继续观察。


### 2026-10-11 自然小霞与比尔节点、倒下成员PP持久化实际缺口

前轮补给batch为progress。本轮44371同handle确认terminal exit0：v5首次击败Misty，m10_cascade及m12_bill_ticket两故事节点通过，9实际战斗、whiteouts0、487.6s。m10存档97382bytes SHA902b065fb953f5fa9b4ebe1cc836921bade6915ae03c88ea84b0df5f95eb5713；m12 91679bytes SHA5a59106986be8c9ab99165966fe93ffd56c225d540ae55157f4d26e93c6930e7；manifest bytes/SHA各完全一致。两徽章/TM03、Bill分离/SS_TICKET源标记与背包通过，完整protocol命令无状态注入。m10-review-v5（51674 exit0）旧运行版及m12-review-v5（53200 exit0）新修正版各私有--load90/START-B/API save，全party/bag精确相等，4PNG已查看。不宣称标题Continue/menuSAVE或Web实机。

进一步m10实际PP审查发现ODDISH倒下前ABSORB13，战后原件恢复20；AutoSwitchBackup未同步live copy，丢PP/携带物/状态，普通switch及finish有同步。新增该路径同步，TRANSFORM永久moves保护沿用sync_battle_pp。新增两个持久化回归：PP13/已消费Sitrus保持且finish原party位置正确，变身Ditto只保留永久TRANSFORM9。63026目标4pass0fail0.60s工具terminal0；全应用63530 live，Web3590已terminal0编译2.27s。data未改，498沿用门声批非本轮重跑。

assets/recreation-faint-persistence保留before source、真实natural-before、target/full/Web日志与新80325自然m10重跑；新独立checkpoints/output、source/binary/launch SHA已归档，仅按键，不覆盖legacy v5。m10/m12 acceptance明确preceding PP defect，仅故事流程节点，不是完整原版战斗验收；80325固定PP自然验证尚待。四保护输入及m10d hash保持，gitdiffcheck/脚本compile通过，docs/regression-faint-persistence/README.md记载scope。无提交/部署。

目标active，继续所有主支线活动、Seafoam真实Strength、完整QL回放/Restore、固定点楼梯过场、Sprite/OAM/VRAM/camera/native scheduler与所有dotzuki平台；完整复刻没有完成。


80325工具terminal exit0：修复版独立自然Misty首attempt成功，whiteouts0、257.3s；m10_cascade 97384bytes SHAf9f3421e6dbe769a6d52c35b2fbd7408ad6aae455e6291090c19e5c15cc13c5e，manifest相等，实际最后ODDISH HP0/ABSORB13，战后保存保持13（旧版20缺口已消除）。21167私有--load90/START-B/API save整party/bag完全相等、binary SHA与fixed launch一致，2PNG已查看，natural-acceptance.json记录source/protocol/census/launch/reload/保护hash。仅选定持久化/自然故事节点，不是所有原生时序或完整战斗一致性。

63530工具terminal143、无test summary，系统ps无该cargo/test child，日志保留app-full.log；不猜原因。另启durable supervisor PID696314，app-full-final.log及最终result.json记录实际cargo退出，已ps确认live；全量验收仍pending，不能引用2445为本批结果。Web3590 terminal0已确认。

56502从已readback的m12_bill_ticket续跑到m15_rock_tunnel，新captain-thunder-tunnel-pp-v6独立output/外置log与source/binary/launch SHA归档。该入口来自legacy v5，但Bill前真实护士恢复party，preceding Misty旧PP缺口单独留档；当前新native PP修正版输入续跑。56502同handle live，暂无新m13/m14/m15节点。原ROM/state/M36/只读及m10d五hash保持，无提交/部署，完整目标active。


### 2026-10-11 倒下持久化全量回归最终通过

前轮为progress。本轮继续poll56502确认主线同handle live；未启动替代主线。durable full supervisor696314已写实际结果exit0，app-full-final日志汇总2447pass0fail11ignore216.85s，wall217.02s；与本批battle.rs/source一致，natural-acceptance.json更新final log/result SHA和通过状态。初63530 terminal143缺汇总仍独立保留，非pass。既有4target/Web2.27s及实际PP13→save13→reload13证据一起构成本批范围；data源码未改498仍沿用前批，不宣称重新运行。

同时开始双子岛实际推石路线独立prepared QA83999：只复制旧m27d_warden已实际取得Strength/Surf的档，私有副本移除旧错误calm标记、debug初始Route20位置，随后真实洞口进入和Strength按键推石；不编辑party/stat/bag，不改原档。此准备不是自然主线或完整解谜验收。原完整goal继续active，全部主支线活动及所有dotzuki平台尚待，无提交/部署。


### 2026-10-11：TM28 单一脚本归属、CUT 选择修正与新主线重跑

- 原版华蓝火箭队脚本拥有 TM28 发放与离场；战斗结算的后备发放仅在没有活动脚本时执行，避免发两份。测试等待原脚本完成并检查原版旗标和 NPC 离场。Linux 私有比尔节点实走坐标事件、战斗、发放和离场，API 保存背包 TM28 恰好一份，START/B 控制正常；两张画面已检查。
- 当前完整 app 单测 2447 通过、0 失败、11 忽略（215.51 秒）；Web wasm32 cargo check 通过。证据 `assets/recreation-tm28-owner/acceptance.json`。这不是浏览器运行、标题 Continue 或菜单 SAVE 的证明。五份保护输入哈希未变。
- CUT 诊断画面确实进入含第五行 CUT 的遗忘招式页面。驱动的八次 UP 假设不适用循环光标，并可能遇到详情刷新锁。改用实际 summary_cursor 定位并等待刷新后确认；私有旧 m13 实际从 GROWL 学到 CUT（PP30）并返回场景，未改宝可梦或剧情。该旧源保留已知 TM28x2，仅用于菜单诊断，不作为正确主线。证据 `assets/recreation-cut-learning-fixed/acceptance.json`。
- 旧 v6 自行终止于 CUT 学习失败，未发送停止信号；旧 m13 保留为带错误库存的证据。新 v7 从原 m12 比尔船票节点重跑 m13–m15，在独立 checkpoints-v7 写出，原 checkpoints-fixed 不覆盖。启动源/驱动/二进制哈希归档；目前未宣称新节点通过。
- 双子岛第一层两块石头实际落洞通过，水流旗标仍未提前置位。下层 QA 已终止：B1 第一块落洞后，步行到第二块平台无路径；须修正实际楼层路线后继续，不能注入水流旗标。`assets/recreation-seafoam-strength-route/lower-floors.log` 与 failed 现场保留。

CUT 保存补验：`assets/recreation-cut-learning-persistence/persistence.json` 通过；实际学习后 API 保存，独立 --load 进程再次保存，整个 raw party/bag 严格一致，CUT 保留。START/B 和三张场景画面已检查。仍不宣称标题 Continue、菜单 SAVE 或正确连续主线通过。


### 2026-10-11：园长原版交互与双子岛三层推石

- 园长的对象交互此前无条件抢走原版脚本，按背包是否有金牙立即发 HM04 并仅写 got_hm04。现先 start_object_script，脚本缺失才用后备逻辑；原版对白/性别分支/奖励/FLAG_GOT_HM04/移除金牙由脚本执行。旧 got_hm04 在 load_save 内存迁移到原版旗标，避免再次领取，不改原存档文件。
- 两项针对性测试通过：实际对象交互完成奖励、重访不重复、学习怪力及房内推石；旧完成存档迁移保持整份 party/bag 并只解释 STRENGTH。最初几轮测试错把上一段问答续接当作新金牙交换，现将两条分支分为独立初始场景，失败日志保留。完整 app、Web 检查及 Linux 私有金牙源实际交换/独立读档正在验证，未宣称通过。原 giveitem_msg 仍有接收奖励标准脚本/音效细节待对照，本条不证明其完整保真。
- 双子岛 lower-v2 实际走通 B1/B2 两侧平台：先西侧两层推石，楼梯返回 1F，再东侧两层推石；最后从东侧洞落到 B3(24,9)，FLAG_STOPPED_SEAFOAM_B3F_CURRENT 由原版 OnTransition 置位，B4 仍未解。没有注入水流旗标。
- lower-v2 已终止于穿越驱动只接受西侧落点的 Replan。seafoam_cross 改为接受 B3 实际位置，但必须具有原版已停止水流旗标；lower-v3 在独立目录重跑并验证划水和出口，尚未验收。早期取得 HM04 与 m24 全链整合仍待完成。

园长 Linux 补验通过：私有 m27c_teeth 原源不变，实际对象 A 交互完成原脚本，HM04 一份、金牙移除、FLAG_GOT_HM04，重访不重复；API 保存后独立 --load 与再次保存保留整个 party/bag 和原旗标。两张画面及 START/B 已检查；Web cargo check 3.48 秒通过。完整 app 仍等待 supervisor 773588。证据 `assets/recreation-warden-script-owner/partial-acceptance.json`。奖励消息宏省略原 Std_ReceivedItem 后半段的差异记录于 received-item-gap.json，须继续修复。

新连续主线 v7 已写出 m13_captain_hm01（92210 字节，SHA256 0ec7d62ebc133c518284fcfbd4c011df2a0241d22aa62c80d9d90b5391bab91f），原 HM01 旗标和背包 HM01x1/TM28x1；尚未完成本轮 m14/m15，完整存档私有读回验收也未做。

新 m13 私有读回补验通过：当前园长修复二进制独立 --load，HM01/TM28 各一份，原 HM01 旗标保留，START/B 与两张画面已检查；API 保存整个 raw party/bag 与原节点完全相同。源 SHA256 未变。证据 `assets/recreation-fresh-main-20261011/m13-review-v7/result.json`；截至审核时 v7 记录的变更命令只有真实 press/press_sequence/step_frames/wait_until/save，无剧情、队伍、位置注入。m14/m15 仍运行。

园长批次完整 app 回归最终通过：2448 passed / 0 failed / 11 ignored，215.64 秒，监督进程正常 exit0；`assets/recreation-warden-script-owner/acceptance.json` 已收齐针对性测试、Linux 实际交互/读档和 Web 构建证据。奖励消息宏保真缺口仍未闭合。


### 2026-10-11：原版奖励标准脚本、完整双子岛推石与主线第三徽章

- giveitem_msg/msgreceiveditem 已接回 Std_ReceivedItem：ScriptRun 保存每个脚本上下文的消息指针，编译器拉入标准脚本闭包；MUS/SE 常量能参与变量比较，实际执行音效分支、等待及 MUS_LEVEL_UP 的 50 帧延迟。textcolor 写入原版当前/前一颜色变量，copyvar 恢复也更新实际渲染颜色；交互重置为默认 255。
- 实際画面进一步发现旧 putitemaway 把 TM_CASE 错拼为 STDSTRING_TM_CASE_POCKET，显示 BAG。已将 putitemaway 本身接回 Std_PutItemAway，并拉入原版口袋分支；针对性测试确认 HM04 显示 TM CASE、VAR_RESULT=4、消息两段、50 帧等待、颜色恢复。另一测试确认指定关键道具音效且 msgreceiveditem 不改库存。
- 第一轮全量 2447 通过、3 失败、11 忽略；失败用例只留 20/40/60 次输入预算，未等待恢复后的标准脚本完结。预算扩大但奖励/原旗标/后续说明断言不变，鱼竿、馆主说明及图鉴助手三项针对性测试均通过。失败日志与当时源/资产留在 before-original-put-away。最终全量及新资产 data/Web 检查仍在运行，不能以旧全量当当前通过证明。
- Linux 实际金牙交换显示收到 HM04 和放入 TM CASE 两个 ready 消息，分发原奖励音效，重访不重复；API 保存、独立 --load 完整 party/bag 和原 HM04 旗标保留。当前完整回归待收据，图片待本批最终复查。
- 双子岛 lower-v3 已完整通过：实际双石逐层落洞、B3 原 OnTransition 停水、从东侧落点划水，经实际楼梯出 Route20(72,15)。B4 仍未解，源文件哈希不变，两张 B3/出口画面已检查。证据 lower-v3/acceptance.json；这是私有后期源专项，不是新主线或 Articuno 验收。
- 新驱动把早期金牙/HM04/真实学习怪力接入 m24 出海准备；m27 改读原 HM04 旗标、金牙领取可重访，不提前推园长房的独立糖果石头。seafoam_cross 接入已实走的三层双石路线，禁止直接置停水旗标。早期准备 QA 运行中；驱动新封装完整路线尚待实测。
- 连续 v7 自行 exit1：已 m13/m14，第三徽章首次挑战胜利，9 场战斗、0 次全队倒下、1620.8 秒；m15a_cerulean 已写出。9 号道路停在 (1,8)，原入口砍树 (2,8) 被 route9_cross 漏掉，已补 cut_if_blocking 的实际菜单操作，私有自然 m15a 验证正在运行。检查时 PID 已不存在，没有发送 SIGINT；保留 stop.json 和完整终止报告。旧 m14/m15a 未覆盖。

奖励标准脚本批次最终回归通过：2450 passed / 0 failed / 11 ignored，257.36 秒；data 498 passed（5.41 秒），Web wasm32 check 4.22 秒，生成资产 --check 与 diff --check 通过。收到 HM04/放入 TM CASE 两张最终 ready 画面已复查，实际音效分发及独立读档 party/bag 保持通过；五个保护输入哈希未变。最终证据 `assets/recreation-received-item-flow/acceptance.json`，不宣称原 CPU 调度、可听 PCM 相等或浏览器运行保真。旧园长奖励宏差异记录已关联本批修复。

9 号道路补验通过：私有自然 m15a 起点实际走华蓝出口，现场 NPC 树 (2,8) 阻断第一台阶；真实队伍 CUT 移除后地面连通，并实际跳至 (11,12)。两张入口/台阶画面已检查，源节点哈希未变，没有 gameplay 注入。`assets/recreation-route9-tree/acceptance.json`。新 v8 从 m15a 启动到 m15_rock_tunnel，源/二进制/驱动归档，写独立 checkpoints-v8，仍待完整岩山隧道通过。

新双子岛驱动封装 driver-chain 正在独立私有源重跑完整 1F 至出口，早期金牙/怪力的 early-strength 同时运行；这两条尚未验收，不能把 lower-v3 的手动调用顺序通过扩大为新主线完整通过。


### 2026-10-11：双子岛驱动整合通过、TM/HM库存补验与入口砍树修正

- driver-chain 同 handle 37497 实际 terminal exit0：新 seafoam_cross 驱动完成 1F/B1/B2 两侧双石落洞、B3 原 OnTransition 停水、冲浪和实际楼梯出 Route20(72,15)。B4 停水旗标仍未置位。源 m27d_warden SHA 不变，出口 PNG 已查看；协议仅一次入口前 Route20 准备 warp，随后真实输入，无旗标/剧情/队伍/数值/位置注入。证据 assets/recreation-seafoam-strength-route/driver-chain/acceptance.json。历史准备源专项，不是新游戏连续 m24、B4 或急冻鸟验收。
- frlg.teach_machine 旧说明误称机器永不消耗；运行实现已正确区分 TM 消耗/HM 保留。修说明并在成功后校验准确库存差。私有自然 m13 源实际 HM01 教 CUT 后一份保留、TM28 教 DIG 后零份；API 保存、独立 --load 保存整份 raw party/bag 相同。两张场景 PNG 已查看，源 SHA 不变；assets/recreation-machine-inventory/acceptance.json/input-audit.json。不是标题 Continue、菜单 SAVE 或浏览器证明。
- v8 主线与 early-strength 初版仍 live 时，协议证明分别反复绕 Route10(10,21)/(11,24) 和 FuchsiaCity row12。准备地图审查发现 grid 绕开树的 detour 与实际通行不一致；不得当作已修复导航快照。两处私有准备位置实际 CUT 验证通过：Route10(10,20) 后真实进入 RockTunnel_1F；FuchsiaCity(30,10) 后真实进入 SafariZone_Entrance；两张入口 PNG 已查看。route10_north_to_tunnel/safari_enter 接入实际 CUT，不置旗标或 teleport。grid/实际通行差异仍待根因修正。
- 对旧 v8 PID830537/early-strength PID815430 主动 SIGINT，分别同 handles 22004/82791 证实 exit130；原因与信号记录于 driver-replacement-stop.json，保留完整旧日志。不是观察超时或自行失败。新 v9 从自然 m15a 启动至 m15，独立 checkpoints-v9/source archive/launch/log；early-strength-v2 独立目录及 driver snapshots。两者尚待完整验收，不覆盖旧节点。
- Python 编译、driver 12 项回归与 git diff --check 通过。Rust runtime 未改，不重跑既有2450/498；Web 编译沿用前批结果，不宣称本轮重跑。五份保护输入 SHA 均保持。本轮无提交/部署，完整复刻目标继续。

新 v9 初次 CLI 启动 exit1：launch.json 放在 output 内触发“use an empty output directory”，未开始游戏、未生成节点。已将启动清单移至外部并归档失败日志与原因，确认 terminal 后再次启动相同未修改入口；不能把第一次启动写成 live gameplay。early-strength-v2 同 handle 86418 已确认 live，正在实际浅红市前往入口。


### 2026-10-11：导航原版方向限制补齐与主线进入岩山隧道

- debug_map_snapshot 新增每格 edges 十六进制位掩码（south1/north2/west4/east8），调用运行时 Collide.directionally_blocked，同时检查出发和目标地砖原版行为；frlg.bfs 无论是否启用高度规划，都拒绝对应边。旧快照没有 edges 时仍可读取，不修改游戏移动规则。
- 扩展双子岛岸线原测试：碰撞零的 MB_IMPASSABLE_NORTH 岸仍是普通 grid 字符，但 edges 明确封闭 south crossing，真实 (25,14) 出口不封闭。Rust 针对测试1pass0fail；Python新增四方向绕行、Surf不可越封闭边、形状校验，共15pass。Web wasm32 check exit0，4.76秒。Linux私有实际已停B3源仅初始warp(28,13)，旧plan直进(28,14)，新plan拒绝直边；实际down仍留(28,13)，图片已查看。assets/recreation-navigation-edges/partial-acceptance.json。
- 初始“方向缺失就是两处入口绕路根因”的判断证据不足：准备Route10旧绕路未跨方向封闭边，audit exit1断言与源留档；隔离Fuchsia原绕路实际走通，独立六徽章源从(25,19) nav_to(30,11)亦通过。因此方向补齐是已证实的岸线缺口修复，不扩大为这两条live绕路问题已定位/修复。首双地图probe在Route10进入trainer_intro后warp到Fuchsia仍带battle状态，第二case无效，隔离重测已取代，旧诊断文件保留。
- 应用全量第一轮 handle67930 terminal143，无summary/监督result；ps确认该cargo/test child及supervisor均不存在，不能记为pass，不猜信号原因。初日志归档app-full-initial.log，另启独立session supervisor PID881022，当前实际live，最终全量仍pending。数据未改，498沿用前批，不宣称本轮重跑。
- 连续主线 v9 同handle91967 live，已实际进 RockTunnel_1F，仍未m15完整节点。early-strength-v2 同handle86418仍实际Fuchsia绕路，用其启动时旧二进制/驱动；不擅自把磁盘新构建当作进程运行版本。新early-strength-edges为独立私有六徽章专项，用当前edges二进制，并只增加readonly每次nav输入/地图/NPC快照以定位完整护士出口之后的路线差异；尚待结果。各源/private分离，未改原剧情/party/stat；五保护hash保持。
- 新生产game.rs修改后不得沿用2450当本批全量；当前partial仅上述范围。gitdiffcheck/Pythoncompile通过，无提交/部署，完整复刻仍未完成。

方向快照批次最终全量回归通过：durable supervisor881022正常写result exit0，2450pass0fail11ignore，284.45秒；game.rs SHA与source-manifest/本轮运行版一致。assets/recreation-navigation-edges/acceptance.json收齐原岸线测试、15Python、Web4.76秒、Linux封闭岸输入及保护输入证据；初143无汇总日志保留。只验收原方向快照缺口，不将Route10/Fuchsia的未定位loop解释为已修复。新现场navigation-calls记录护士真实出口Fuchsia(25,32)、NPC列表为空；隔离树旁位置能读取树，提示对象加载范围会影响远处npc_at存在判断。south-approach专项正验证靠近后查询/实际砍树，不预先宣称此假设为根因。连续m15及两条早期怪力QA仍待，完整目标继续。


### 2026-10-11：浅红市树的接近顺序修正

- south-approach 同handle70900 terminal exit0：六徽章私有源初始准备在实际护士出口Fuchsia(25,32)，get_npcs为空；真实走到(21,14)后(21,13)原 EventScript_CutTree/FLAG_TEMP_13 加载可见，实际CUT与步行进入SafariZone_Entrance通过，PNG已查看。原decomp还列30,10/FLAG_TEMP_12、32,16/FLAG_TEMP_14、24,22/FLAG_TEMP_15，不能把空远处对象查询当树已移除。assets/recreation-navigation-edges/south-approach-acceptance.json。
- safari_enter 从城市南侧先walk(21,14)，再查询并砍(21,13)树；删除初始即查询远处(30,10)的错误接近顺序及尚未证实的“东绕路不能走”说明。route10_north_to_tunnel亦先走(10,21)加载树再查询；已在西侧洞口地面者直接进洞。仅driver路线修正，游戏对象加载规则不改。
- early-strength-v2 PID856806与edges PID890656确认仍live后，按上述已实测接近修正主动SIGINT；同handles86418/86269各terminal130，保留全部协议/旧driver版本与approach-replacement-stop原因。不以观察超时推断结束。early-strength-v3独立源、二进制/frlg/driver快照、launch及readonly导航快照启动，handle93785 live；完整金牙/HM04/学习与持久化仍待，不扩大准备位置补验范围。
- Python15回归/Pythoncompile/gitdiffcheck通过；本轮只改driver，不重跑已验收2450/498。连续主线v9仍同handle91967在RockTunnel_B1F推进，未m15验收。当前工作树Web debug构建启动（先前相对日志路径导致构建前redirection失败，已留档并修正）；8080属于另一worktree地图编辑器，另用8090隔离网页运行验证，尚未网页实机结果，无部署。


### 2026-10-11：自然岩山隧道节点通过与网页当前构建

- v9 同handle91967 terminal exit0，首次穿过岩山隧道到紫苑镇，14battle0whiteout958.6秒。m15_rock_tunnel 94607bytes，SHA256 d72c79458cb6d877f0afae0f26211e43ee82a565c490ff28f5f35ddea7728168，与manifest bytes/SHA完全相等。CHARIZARD实际进化L36，队伍CUT保留；协议变更命令仅press/press_sequence/step_frames/wait_until/save，无位置/旗标/队伍/数值注入。assets/recreation-fresh-main-20261011/rock-tunnel-cut-approach-v9/acceptance.json。
- m15-review-v9 同handle96137 terminal0：私有源独立--load当前edges二进制，START后实际menu存在，B后实际menu消失/overworld；API保存整party/bag严格相同，原节点hash保持，loaded.png已查看。原title Continue/menuSAVE/native时序/Web运行仍不扩范围。五保护输入hash保持。
- Web当前工作树debug实际构建64906 terminal0；独立8090本地server74205服务index/JS/WASM三资源HTTP200，wasm MIME application/wasm，163126349bytes（debug），launch存全部文件hash。首urllib走环境proxy获503，直连本机检查通过，无server重启或网络安全修改。cua iab入口Unavailable，getState apps/browsers均空，无法网页标题/FPS/键盘/console实机验证；assets/recreation-web-current-runtime/partial-result.json仅构建/HTTP证据，不记UI验收通过。正式网页未部署。
- 原main v9源/二进制保留；新v10自然m15→m17（玉虹第四徽章、茶与金黄门）独立checkpoints-v10/source/binary/launch/output/log启动，不覆盖v9。当前新批尚无节点验收。early-strength-v3实际完成Safari购票进东区，原护士出口/南侧砍树段已越过，金牙/HM04/学习整体仍在运行，不记complete。


### 2026-10-11：玉虹第四徽章、原版狩猎区柜台与持久化补验

- 自然主线 v10 正常 terminal exit1，CeladonCity(40,34) 500 replans 无法绕过(40,35)砍树，不曾发送中断；source/checkpoints/log保留。根因是远处树对象尚未加载，不能把 npc_at=None 当作树已移除。cut_if_blocking 在已知阻挡树格且目标不可达时，先真实走到可达邻格，再查询树、实际CUT。准备位置 CeladonCity(47,16) 专项通过到道馆(11,31)，PNG已查看；不宣称全部地图导航完成。
- 自然 v11 从未改动的 m15 私有副本继续，同handle32824已实际击败莉佳，m16_rainbow_badge 103260bytes生成，首次挑战通过、CHARIZARD L39；m17金黄市仍同进程推进，未据此宣称新节点通过。运行中二进制是Safari-entry版本，后续out-of-balls修改不混入本次运行证据。
- early-strength-v3同handle93785 terminal0：历史六徽章私有源，从实际道馆出口、护士、南侧砍树、Safari购票、金牙、原Warden兑换到真实HM04学习与返城全段通过，无位置/旗标/队伍注入。原源SHA55681eec6986e0da2b97c21bbe61b00e6b700ed390ea641dfa2e8624b7eadc26保持。独立reload-review27469 terminal0，整raw party/bag完全相同，HM04x1/GoldTeeth0/FLAG_GOT_HM04/STRENGTH及START/B菜单验证通过，PNG已查看。原路线旧二进制含手写Safari柜台和多余退出提示，不能把该路线当新版柜台画面验收；独立新柜台验收另列。assets/recreation-seafoam-strength-route/early-strength-v3/acceptance.json。
- 菜单SAVE82816 terminal0：隔离cwd canonical save.json，实际START→SAVE→YES/覆盖→原保存音效→返回；协议无API save，完整raw party/bag不变。原生CLI标题不带--load，从该菜单写入文件显示完整CONTINUE/AAAAAAA/4:00/DEX7/3BADGES并实际A返回紫苑镇，图已查看。标题CLI没有导出载入后的raw队伍，严格全队比较范围是菜单写入文件。assets/recreation-menu-save-continue/acceptance.json。
- Safari柜台回归原compiled EntryTrigger脚本，special EnterSafariMode只管理native flag/stat/30balls/600steps，原脚本拥有扣款/receipt/fanfare/移动/warp；ExitSafariMode清flag/balls/steps且不增加手写Thanks提示。IsThereRoomInAnyBoxForMorePokemon检查所有PC盒，六人满队/全盒满拒绝收费，末盒空一位接受。该快照gameSHA364baf34099ae0957892426b2e6a73757cf5d5eb5c24c82b96c1a87985059b73全app2451pass0fail11ignore，252.09秒；Safari24pass1ignore，Webcheck通过，Linux新binary实际柜台与早退through original scene通过，500只扣一次。原audit错误读取dlg.t导致receipt_observed为空；独立receipt-review实际dtext+dready完整30球receipt图已查看，entered/outside-clean亦已查看。两次缺FRLG_PROFILE的launch失败未启动游戏，修正后46247 terminal0。assets/recreation-safari-entry-native/acceptance.json。
- 继续修原剩余末球捕获分支：原OutOfBalls脚本未列入engine导出根，补齐extractor两处列表，只有objects.json生成变化。游戏启动原PA blocking box→SE_DING_DONG→ExitSafariMode→warp，不再先清mode/warp并叠手写notice。首次目标失败暴露缺导出根；第二次暴露lockall的原异步冻结，测试等待冻结完成后检查广播。第三次Safari24pass0fail1ignore；extractor --check/gitdiffcheck通过。最新全app、data/Web验证已启动尚待汇总，不借用柜台快照2451宣称此修改全量通过。MidBattle immediate script/setwarp callback仍待原版接线，网页UI/stairs/nativePCM及完整连续通关/通关后/活动剧情未完成。


末球捕获原脚本批次最终通过：同handle75023 terminal0，全app2451pass0fail11ignore/264.71秒，源码SHA412a872c59ea7f5758b542c9e8da24a2345bd017945b7ddd009059cc11a66def与归档/当前一致；data498pass0fail/4.49秒，wasmcheck14.16秒，Linuxdebugbuild通过，extractor检查与五保护输入SHA均保持。assets/recreation-safari-out-of-balls-native/acceptance.json收齐，原生PA实际画面/PCM时序不扩大为已验收。

m16独立review64411 terminal0，当前新binary读档/实际START-B/raw整party-bag严格一致，第四徽章PNG已查看。m16源103260bytes/SHA9b8044b03ef6前缀（完整SHA在m16-review-v11/acceptance.json），自然m15→首save输入census press594/step_frames1585/wait_until27/press_sequence817/save1，无注入。主线32824仍live，但出馆停在(7,9)向下重复受拒，不记m17通过。隔离同m16源出馆复现23255亦live，readonly snapshot显示中央(6,8)树已移除、训练家移动至(7,10)，BFS静态snapshot存在中央通道；实际协议经(6,5)/(6,6)/(6,7)/(6,8)/(6,9)再绕至(7,9)。需继续查动态占格/learned-block重置，尚未确定根因，没有中断或因观察超时重启任一流程。


### 2026-10-11：自然金黄市节点通过与已败训练家视线导航修正

- 自然v11同handle32824 terminal0：m16/m17两节点通过，4battle0whiteout784.0秒，真实获得茶、原守卫收茶、进入SaffronCity(46,14)、世界地图旗标且火箭队仍守道馆。m17 95195bytes/完整SHA见m17-review-v11 acceptance；manifest status pass。独立当前binary读档91505 terminal0、START/B和整raw party/bag保持、FLAG_GOT_TEA/TEA0/第四徽章通过，PNG已查看。完整协议只press/press_sequence/step_frames/wait_until/save，无注入。该过程二进制是上一Safari-entry快照，后续修改与证据来源分开。
- 出馆长重试根因已定位：sight_tiles没有读已击败训练家的状态，全部玉虹训练家已败仍被当危险视线，避让走到Bridget身体前；900次失败后walk放宽avoid就出馆，不是已证实的原生碰撞死锁。原decomp trainer_see.c CheckTrainer先GetTrainerFlagFromScriptPointer→FALSE，游戏check_sight_trainer已有同语义（含VS SEEKER仅谈话复战），故只给debug NPC加defeated状态，driver跳过其视线、身体仍在NPC列表。
- 新exit-review97012 terminal0：私有自然m16源、无注入，8已败训练家状态正确/视线集合为空/实际出馆，outside PNG已查看。Python16pass、app sight20pass、Webcheck2.49秒/build/compile/diffcheck通过；assets/recreation-defeated-trainer-navigation/acceptance.json。旧重复exit-probe PID976421确认live后有意SIGINT，23255 terminal130；保留旧trace/原因，不是timeout重启。
- 自然v12从m17继续m20a_saffron，checkpoints-v12/source/binary/launch独立保存，15591 live。启动ensure_binary重新构建7.78秒，最终binary SHA与预存archive相同。已实际打开海报开关并取得LIFT KEY；首尝试GameCorner未开楼梯被route失败捕获，第二次原剧情开关通过，尚未完整m18 SILPH_SCOPE或m19 POKE_FLUTE验收。中间m18a首次保存只证明到GameCorner，不能把缺开关的旧中间捕获当完成剧情。
- 接着补原Safari mid-battle immediate出口：原engine根未导出且setwarp未实现，已导出原根/实现setwarp只写native destination（signed-byte坐标/id/padding）并复用immediate独立上下文执行。替代手写var/ExitSafariMode/固定地图坐标；WarpIntoMap读取原script destination。首次编译u16负值类型错误，第二次修复脚本cwd错误未修改代码，保留日志；第三次修复/上下文与map未加载/warp padding测试正在验证，不记完成。该修改不进入已运行v12 binary。完整callback加载时序/PCM/Web实机与全目标仍待。


Safari mid-battle脚本批次全量通过：1009 terminal0，2452pass0fail11ignore/215.71秒，gameSHA2e9a7a8ccc263f81486a566264c9686ba7a30cdac40ee68b2866fc4355bc66d1与归档/当前相同；Safari25pass1ignore，新测试证明即时context不替换暂停普通stack、setwarp不切图且nativeID/坐标/padding保持；data498pass4.96秒/Web13.60秒/build/提取check/diffcheck通过，仅objects生成变化且现有runnable无翻转。原FieldCB_SafariZoneRanOutOfBalls锁控制/特殊音乐/淡入及Task等待weather结束的逐帧加载回调仍待，不把脚本state接线当完整回调时序完成。

Linux last-ball准备首试96041 terminal1：从实际入园API保存再改owned球数为1后独立加载，Continue按原Overworld_ResetStateOnContinue清FLAG_SYS_SAFARI_MODE/scenevar0，因此不是有效active场景，且沿铺地走没有遭遇；保留失败record，不认定游戏脚本失败。新visit-review81315 live，历史m23私有源只初始Entrance位置准备，真实柜台30球，实际草地遭遇与A投球消耗，未修改背包/旗标/状态，最终出口/PNG仍待。

自然v12已原路线击败GIOVANNI但仍未观察镜节点通过：旧STORY_TRAINERS把原无视线的B4F Giovanni改为向下range2，driver b4f_giovanni也明确靠此触发。原compiled EventScript_Giovanni已runnable，真实talk脚本才拥有战后台词/淡出/移除Giovanni/生成Scope/旗标/Fame/淡入；视线通用战斗路径不等于原场景，目前(19,5)上/右反复移动拒绝。assets/recreation-giovanni-original-scene-audit/findings.json记录确切缺口与下一步接线，不宣称观察镜或原场景完成。保持v12/visit运行版本与证据独立，不重启live进程。


Linux visit-review81315 terminal1，已实际消耗全部30球，protocol原battle.message含ANNOUNCER且末帧Entrance(4,1)/Safari0/steps0/flag清除/只扣500，无注入；失败是audit提前将入口第一帧overworld/scriptNone当最终结束，原OnFrame告别/走两步尚未等到，不能记完整实机exit通过。partial-result.json保留messages/census/final boundary。原战斗msg字段空时message仍承载台词，检测改用message+whitespace normalize；新visit-review-v3要求真实(4,3)且入口到达后推进帧而非继续导航到园内草地，ANNOUNCER暂停90帧再截图，并在launch固定loaded game/binary SHA防后续源码修改误归因。新补验已启动，仍待最终ready画面。

已有CodeGraph索引执行sync terminal0以更新当前driver/辅助代码，非创建新索引；仍未收录超大game.rs中的safari_out_of_balls_scene，查询空时仍须明确fallback，不能把图覆盖当全仓源码覆盖。


### 2026-10-11：坂木原版谈话/退场/观察镜接线与自然m18通过

- 删除B4F STORY_TRAINERS的人工BOSS_GIOVANNI向下range2绑定，原对象保持TRAINER_TYPE_NONE/sight0；删除战斗结算手写clearFLAG_HIDE_LIFT_KEY/SILPH_SCOPE及addobject两物品。原boss不会生成LiftKey，钥匙仅属于Grunt1。compiled EventScript_Giovanni本已runnable，现实际talk拥有intro/MUS_ENCOUNTER_ROCKET/no-intro battle/postbattle msg/fadeblack/removeGiovanni/addScope/旗标/Fame/fadein/release。
- driver b4f_giovanni改为从(19,5)faceUp/A触发谈话，等待完整场景并要求FLAG_HIDE_HIDEOUT_GIOVANNI后返回，不以Scope旗标提前翻转当战后结束。重写原集成test：面前60帧不触发视线、原talk上下文、Win时Scope仍隐藏/Key仍隐藏、真实战后退场/旗标/唯一Scope、不多出Key、reload后Gio不在及从真实可达(20,4)领取。首次编译用了不存在sight_encounter字段，改正确sight_anim后target1pass/0fail0.71秒；Python16/diffcheck/compile通过。
- 新gameSHA d80b1a303ea2fbded99919e419cd7079a23167b9b6fdf1d171b8feaf9bd42047，full9260 terminal0/2452pass0fail11ignore268.37秒，当前/归档一致；Web49501 terminal0/2.88秒，nativebuild29717 terminal0/4.42秒。未改数据生成，不重复借用498声称本批重跑。assets/recreation-hideout-giovanni-native/acceptance.json。
- 旧v12同15591正常terminal1，7battle0whiteout1257.1秒，actor19,5两轮900replans无法绕仍存在的Giovanni；没有发signal，m18/m19未通过。保留终态/全部source/trace/中间checkpoint。新v13从其原clean m18c_lift继续，确认源尚未击败BOSS且LIFT_KEYx1，独立copy/archive/launch，40510 live；启动再次构建13.28秒，运行source与archive隔离保存。实际原场景和观察镜首次通过，m18 101171bytes/SHA2e5ca847a667前缀（完整SHA见acceptance）、176.9秒。独立9642 terminal0，原flags/Scope1/Key1/Gio已移除、实际START-B和raw整party/bag相同，PNG已查看。首save前命令只有真实输入/帧/wait/save，无注入。后续实际出基地/回紫苑镇/塔内劲敌与Elixir，m19c_tower已保存，m19 POKE_FLUTE未验收。
- Safari v3实际原mid-battle出口走至(4,4)，原ExitWalkIn有ApproachCounter向下1+Exit2向下2；捕获/时间尽的ExitWarpIn才是(4,3)。此前把两者终点混用导致控制程序继续idle。其ANNOUNCER图已查看，仅首行部分文本，不记ready完整文字。试pdb附加PyRuntime缺失未附加/无Game变更；试SIGTERM控制程序释放单客户端socket用于读/capture/save，同74813 terminal143时运行器也reaped native child，未留最终field图/raw scenevar，转交未成功，记录observer-handoff，不记完整实机验收。
- 已从保护m23源另起visit-review-v4，按实际ExitWalkIn/ExitWarpIn各自终点等待并API-save检查sceneVAR0；初始唯一Entrance位置准备，此后真实柜台30球/草地/A投球，无bag/flag/state注入，game/binary hash在launch时固定。当前26106 live，剩余球尚未耗尽，最终图/变量仍待。原FieldCB_SafariZoneRanOutOfBalls逐帧fade/control/weather callback仍待，完整目标未完成。


### 2026-10-11：塔顶对象接近顺序修正与狩猎区30球实机出口通过

- 自然v13正常exit1，23battle/0whiteout/671.7秒，m18已通过；m19到6F原嘎啦嘎啦平息、7F仍有Grunt3(9,6)未败，宝可梦之笛未通过。未发中断，保留完整log/source/checkpoints。tower_seven先npc_at再接近会把尚未加载的远处队员误判为退场；改为真实走到talk stand、处理途中战斗/退场脚本后再查询，Fuji亦先接近再查询，不忽略残留队员断言。
- v14从未修改的自然m19c_tower源继续至m20a_saffron，104105bytes/SHA256 aef36a4887364ca7bf4090d03aec97048347c96598948a8b48964595623d2286。独立checkpoints-v14/tower-v14-source/launch/log，真实输入，无剧情/队伍/位置注入；当前handle86313正在运行，尚未m19验收。只改driver，不重复全app2452；Pythoncompile/diffcheck通过。
- Safari visit-review-v4同handle26106实际terminal0，result pass：真实柜台30球、草地/A投球耗尽、ANNOUNCER、中途耗球原ExitWalkIn最终Entrance(4,4)，scenevar0、Safari状态清除且只扣一次500。entrance-final.png已查看，玩家位于柜台南侧自由场景，无对话框；acceptance更新。此前失败与v3终止证据保留。源为保护历史m23私有副本且仅初始入口位置准备，不是自然新游戏主线；完整战斗文字、FieldCB逐帧fade/control/weather及PCM仍未验收。
- 本轮无提交/部署；完整主线、通关后、活动剧情及所有平台目标继续。

塔顶补充修正：接近第一个目标途中可能先击败别的队员，旧“trainers总数增加则break”也不能证明该目标已败，删除此提前退出，只在接近并处理脚本后确认对象已退场。v14确认live PID1084955后有意SIGINT，同handle86313实际terminal130，stop.json记录原因，不是超时重启；保留全部trace。v15从相同未修改自然m19c源独立copy/archive启动，handle45623 live。新增远处目标不加载且路上先打另一队员的driver回归，连同现有共17pass0fail；实际m19最终仍待。六份保护输入hash保持，runtime game.rs未改。


### 2026-10-11：自然宝可梦之笛节点通过与独立读档验收

- v15实际m19通过，165.6秒；原6F嘎啦嘎啦L30平息、7F三名火箭队战斗及退场、Fuji原escort回Volunteer House、领取POKE_FLUTEx1并回LavenderTown(6,6)。节点97945bytes/SHA256 15e916ab92ee4b0e8cad236adfdc3bfb324e6ff7c73f47ec0021375fc7029c33。到首save完整协议只press140/step_frames1008/wait_until22/press_sequence777/save1，无剧情/队伍/位置注入。v15同45623仍继续m20a_saffron，不把中间节点当整段terminal通过。
- m19-review-v15同31553 terminal0：当前原生binary独立--load私有副本、FLAG_GOT_POKE_FLUTE/FLAG_RESCUED_MR_FUJI/一份笛子正确、真实START-B/API save整raw party-bag严格相同，原节点hash保持。loaded.png已查看，玩家在紫苑镇中心门外自由场景。acceptance.json收齐源/二进制hash/census/图证。首试漏FRLG_PROFILE=dev指向不存在release binary，游戏未启动，初失败log保留；加dev后通过。不是title Continue/menuSAVE/Web完整证明。
- Safari v4 announcement图仍只部分文字“You are out o”，不宣称完整ready战斗文字；最终field图/状态与scenevar0已验收。完整主线、通关后/活动、原生callback/PCM、Web UI及全平台目标继续，无提交/部署。

v15后续同handle45623仍live，已实际抵达SaffronCity并开始m20a补给路线；m19独立验收已完成，m20a及整段terminal尚待。不得把街道远处NPC查询False当原对象已隐藏；当前仅打印诊断，没有此旗标验收结论。保持当前进程，不因等待重启。


### 2026-10-11：玉虹百货出门落点修正与投球玩家姓名修复

- v15同45623正常terminal1，11battle/0whiteout/421.0秒，m19通过但m20a未通过；卖物/购药/玉虹X_ATTACK18与GUARD_SPEC2实际完成，出门站CeladonCity(11,15)，driver仍严格要求(11,14)而失败。原map exterior warp1为(11,14)门，原门退出动画自动向下后控制就绪在(11,15)；DEPT_STORE_DOWN末落点改11,15，保留严格验收及失败log/source/terminal，不修改游戏移动/存档。将从未修改自然m19再继续。Python17/compile/diffcheck通过。
- 原battle_message.c:462 sText_PlayerUsedItem用B_PLAYER_NAME而非出战mon，start_ball_anim此前使用self.player.display_name导致CHARIZARD used SAFARI BALL；改self.player_name，普通球/狩猎球共用。新增一项分别LEAF/RED文本测试1pass0fail0.03秒，source完整battle/game/driver/frlg hash保存在assets/recreation-ball-player-name。原game.rs未改，battle.rs修改后的最新全app/wasm/nativebuild正在验证，不能沿用旧2452声称本批通过。
- 原ANNOUNCER fallback string已有You're字样，但v4实机图为You are，尚待确认实际原battle script消息通道；不宣称本轮修完整公告文本/时序或PCM。无提交/部署，完整目标继续。

投球实机首轮43347实际terminal0：历史保护m23私有副本、唯一初始入口warp、原柜台收费500/30球、真实草地/A投球后29，message为AAAAAAA used\nSAFARI BALL且源hash保持；图已查看，玩家姓名正确但单message元素中的换行被渲染连写，不能称原两行布局通过。start_ball_anim改为message两个行元素，测试同步严格两行；旧图/源码/全app第一轮记录保留，最终两行版target/全app/新图待。
主线v16正确边界m19_poke_flute已启动74643 live，初参数m19非法exit2未进游戏且log保留。ensure_binary启动自动重建10.41秒，proc1108903/exe验证实际loaded SHA070e7272ae52c7de5d55a473e4dfc498f7b948ff929a2cadd510e399f0b27dea，并保存firered-app.loaded；prelaunch5f085二进制保留，不混淆。其运行版为姓名修复但两行修复之前，补给/门落点剧情验证不依赖新两行版。

投球姓名首版全app33854实际terminal0，2453pass0fail11ignore/217.51秒，source-manifest为两行修复前版本。最终两行版target51813 terminal0/1pass0fail0.03秒；wasm42039 terminal0、nativebuild16776 terminal0/6.86秒；最终full62408与native图补验仍pending，不能把首版全量当最终版。主线74643保持live，运行loaded二进制070e版本不随磁盘新构建改变。

最终投球图首试25557 terminal1：普通cargo build未启用debug-server，CLI --debug-port拒绝，frlg内部3次启动重试均未进游戏，不记画面失败为文本逻辑失败；保留failure/log。补建debug-server22320，独立native-review-final-v2补验待。另核对v4 protocol，原公告message准确为“ANNOUNCER: You're out of SAFARI BALLS! Game over!”；此前部分图肉眼描述“You are”不能证明措辞差异，撤回该差异判断，完整ready画面/逐帧callback仍未证明。

最终两行投球实机73553 terminal0，native-review-final-v2/result：当前debug binary SHA830093416ba491f754982a8b675fc8e01e9e3d0d7b4a41a7b7a4ae07988bcb7a，battle SHA48123374ca27db679e4181e6adac79f45d210b04a7cd83decbd10eaf055df71a与final-manifest相等。throw.png已查看，第一行AAAAAAA used、第二行SAFARI BALL!正确，实际原柜台30→真实投球29，源保护m23/另外五份保护hash保持。只一次初始入口位置准备，非自然新游戏主线；完整capture率/逐帧ball timing/PCM不扩大。最终全app62408仍live，partial-acceptance据实更新。

最终投球姓名/两行版全app62408实际terminal0，2453pass/0fail/11ignore/196.51秒；final-result source-manifest与当前所有列出的game/battle/driver/frlg SHA逐项相同。assets/recreation-ball-player-name/acceptance.json正式pass收齐target/Web/带debug构建/实机图与保护输入，仅投球姓名/两行范围。
金黄市v16同74643实际terminal143，无summary/无m20 checkpoint，控制1108167与native1108903均不存在；本agent未发信号，原因未知，不记gameplay逻辑失败或m20a通过。保存terminal/log/source/protocol。v17从原未修改自然m19重新接续至m20b，独立checkpoint/source/launch，改用detached持久supervisor1122967与独立driver session，写process和terminal文件以保留终态；不是观察超时重启。当前须继续核对实际进程及最终节点，完整目标未完成，无提交/部署。


### 2026-10-11：通用战斗文字原换行修正

- 原公告protocol准确包含You're/CHAR_NEWLINE，但Step::ShowText将包含换行的text作为单message元素，draw只按message行布局且跳过newline glyph，导致连写/截断。改为按原newline拆message行；原单行消息仍保留空第二行，避免改变无newline的既有行为。原OutOfSafariBalls/逃球两行专项target11679 terminal0，1pass0fail0.02秒。不是完整scroll/page/所有文本时序实现。
- 当前battle/game/driver/frlg source不可变归档assets/recreation-battle-newline，latest全app54470 live；wasm94714 terminal0、native debug18273 terminal0。此生产修改不得沿用前批2453称最新全量通过。
- 新native-visit私有历史m23，唯一初始Entrance位置准备、真实柜台30球/草地/A投球；按当前beat len/t等待文字打印完成后截图，再检查原ExitWalkIn4,4及scenevar0。当前正在运行，完整公告图/出口仍待，不能用旧90帧部分图替代。主线v17 supervisor1122967/driver1122969/native1122995实际均live，运行旧830093版不受磁盘新newline构建影响。无提交/部署，完整目标继续。


### 2026-10-11：自然西尔佛补给/卡钥匙两节点通过

- v17持久supervisor terminal实际exit0/366.36秒，driver pass/1battle0whiteout364.4秒，m20a金黄补给与m20b原CardKey取得通过；不是完整m20。m20a 96473bytes/SHA cf01b8503fe5d44f6fa7ebeeb3067e3aeab90c35f0b023e0e3dba2cac2f75259，m20b 97872bytes/SHA ad08d24b200d316bb6913b09e69a38270487d9d070679e4fc30f92193b0952a5。百货出门原动画结束11,15后正常回金黄。
- 独立m20a79191与m20b84233各terminal0，当前newline binary私有--load、真实START/B、API保存整raw party/bag严格相同、原源SHA保持；两图已查看。真实药品HYPER18/REVIVE2/X_ATTACK18/GUARD_SPEC2与money6832保持；CARD_KEY1/FLAG_HIDE_SILPH_CO_5F_CARD_KEY正确。acceptance收齐main不可变source/实际loaded hash/当前独立binary/到save完整输入census，无注入。
- 最新通用战斗newline全app54470 terminal0，2454pass0fail11ignore/197.25秒，source-manifest与当前各源码相等；assets/recreation-battle-newline/acceptance engine pass。native30球专项仍运行，已消耗至8球，完整公告图/出口未验收。
- 对照原Silph11F脚本确认新缺口：generic BOSS_GIOVANNI_2 win hook在原postbattle msg/fade/remove3/fade/scenevar/native街旗标/release之前，已手写vars/flags/notice/respawn。原compiled场景已runnable，此hook应退休；原集成测试尚以synthetic story alias验收而非原时序。assets/recreation-silph-giovanni-original-scene-audit/findings.json记录；不得据旧测试称坂木原场景完整。
- v18从未修改自然m20b独立copy/source/launch继续，仅到m20c_rival，停在Giovanni前。持久supervisor1136797及driver/native确认live，实际loaded hash独立记录；不碰已结束v17/旧143。完整m20及全游戏/活动/平台仍待，无提交/部署。

最终通用战斗newline实机37274 terminal0，真实30球耗尽、当前beat len/t等字打完后截图：原完整“ANNOUNCER: You're out of”/“SAFARI BALLS! Game over!”两行均已查看，入口最终4,4图亦查看，scenevar0/flags清除/只扣500/六保护hash保持。assets/recreation-battle-newline/acceptance正式pass；runtime旧gameSHA d80、battle953a、binary1af均启动固定，不混用之后GIO2修复源码。只该场景/换行，未证明原fade/weather callback/PCM/全部滚动文本。
西尔佛v18正常terminal1/103.67秒，driver3battle0whiteout101.5秒，到9F14,16原Door2已开，却在靠近2,16治疗者之前查询为空而失败；无信号/不记m20c通过，完整terminal/log/source留存。silph_nap先真实走到治疗stand后查询；增加healed门槛，即使满HP也实际治疗一次以恢复状态/PP，不再HP满则跳过；President亦改先接近再查询。新状态满HP/伤HP且远处未加载回归与既有共18pass/0fail，compile/diffcheck通过。
删除GIO2 generic胜利旗标/scenevar/notice/整房respawn钩子，原compiled11F scene独占postbattle/fade/remove3/fade/旗标/release；改既有集成test证明Win时原flags+scenevar未变/Gio仍在/noNotice，原postscene才退场/flags/var1且reload保持。target58594 terminal0，1pass0fail0.81秒；原synthetic story alias验收改native flags。最新全app43307、wasm8624、nativebuild59147启动，当前最终全量待，不借用前newline2454宣称此game修改通过。新自然重跑须用独立v19从m20b继续m20c；GIO2自然完整主线仍待。完整目标继续，无提交/部署。

GIO2 batch nativebuild59147 terminal0/13.64秒、wasm8624 terminal0/3.26秒；最新全app43307仍live。自然v19独立未修改m20b源继续到m20d_giovanni，supervisor1142525，driver/native当前确认live且实际loaded hash单独记录。包含先靠近9F治疗者、满HP仍真实治疗、原Giovanni场景旗标顺序修复；没有注入源剧情/队伍/位置。不把target或前批2454算本批全量/自然Boss通过，partial-acceptance明确范围。


### 2026-10-11：坂木原版场景批次全量通过与自然九楼治疗验证

- 同43307实际terminal0，2454pass0fail11ignore/215.61秒；full-result/source-manifest及当时当前game/battle/driver/frlg逐项SHA一致。assets/recreation-silph-giovanni-native/acceptance更新engine regression pass，target1/Web3.26秒/native13.64秒/Python18收齐，自然m20d仍待，不扩大为完整m20验收。
- v19 supervisor1142525/driver1142526/native1142590仍实际live，成功靠近9F(2,17)、原治疗脚本完成；protocol真实全队HP满、PP各招满、status None，边界只step_frames13且原script/locked均清，证据silph-v19-heal-boundary.json。CHARIZARD45实际已学习SLASH，其余CUT/EMBER/METAL_CLAW保留。九楼治疗原先远查询失败已被自然路线验证越过，七楼劲敌及坂木仍待。
- 修silph_nap旧说明：当前debug party已携status/PP，删“无condition字段”错误说法；这是纯doc修正，运行逻辑与已启动v19不变，Pythoncompile通过，不重复全Rust。全app源归档仍保留当时准确driver SHA。
- 同54263 CodeGraph既有index sync terminal0，更新近期driver/test等节点；query silphco_giovanni_master_ball仍none，巨型game.rs未索引，不宣称已覆盖全仓。无新建index，无提交/部署，完整主线/通关后/活动/平台目标继续。


### 2026-10-11：网页运行修复与西尔佛自然流程续验

- Chromium 实际运行暴露旧 debug WASM 标题首帧越界、白屏、FPS 空值；不是构建失败。WASM 专用链接配置将栈从默认 1 MiB 调整为 8 MiB，重新 debug 构建成功。私人 headless Chromium 新上下文实际显示标题，采样 54–60 FPS，Start 后进入新游戏 CONTROLS，截图已目视检查，pageerror 为零。证据：`assets/recreation-web-stack-runtime-fixed/acceptance.json`；旧错误保存在 `assets/recreation-web-runtime-memory-audit/`。仅证明当前本地 debug 启动，不证明 release、音效或全游戏。未部署；favicon404 与音频 API 弃用警告仍在。
- 西尔佛 v19 卡在 HYPNO 对战：SLASH 被 Disable 后，主线 road_battle 重复确认原生拒绝页，实际没有完成回合。修复操作脚本：先关闭拒绝页、排除被拒招式、使用当前出战者招式和 PP，原生解除 Disable 后清除记录；引擎战斗规则未改。19 项 Python 回归通过，新增测试覆盖实际 SLASH 拒绝文本及冻结场外 WING_ATTACK 的差异。
- v19 因已确认的无进展循环主动 SIGINT 终止，监督器终态 -2，原因及现场保存在 `silph-v19-superseded.json`；不是观察超时重启。v20 从原封不动的自然 m20b_cardkey 私人副本续跑至 m20d_giovanni，待自然结果，不宣称 m20 已完成。
- 当前 STORY_TRAINERS 常量无活动绑定（审计 `assets/recreation-story-trainer-binding-audit/findings.json`）；仍不能推出所有训练师或 STORY_WARPS 均忠实原作。

- 补充：v20 启动后又加入“仅剩状态招式也能消耗合法回合”的 fallback 回归，19 项继续通过；当前脚本与 v20 启动快照因此不同，v20 结果按其归档版本解释，不冒充当前脚本全覆盖。`disabled-move-regression.json` 记录当前版本哈希。release 网页本地构建另行进行，未发布。

- release 本地构建已结束，私人 Chromium 实际标题与 Start 后 CONTROLS 画面均目视通过，FPS 三次均 60，无 pageerror；WASM global 初值确认 8388608。证据 `assets/recreation-web-stack-runtime-release/acceptance.json`。首次 6 秒截图恰在说明入场背景阶段，延至 10 秒复验显示完整标题和正文；不以暂态截图误判文本缺失。仍只验启动与按键入口，不代表完整网页通关。

- v20 自然复验已通过原 HYPNO 定身法卡点：归档到实际 SLASH 拒绝页，随后采用合法招式，原本停在 28 HP 的 HYPNO 被击败，进入下一只 RATICATE。证据 `assets/recreation-fresh-main-20261011/silph-v20-disable-boundary.json`。运行仍继续，未宣称 m20c/m20d 完成。


### 2026-10-11：自然西尔佛 7F 劲敌与原生奖励验收

- v20 自然击败 7F 劲敌，捕获 m20c_rival（106496 bytes，SHA256 c1717d8b1700660265dc76fa7ecd366e561c06354c2744395a0349338bda5819）。独立私人加载验证原生 VAR_MAP_SCENE_SILPH_CO_7F=1、RIVAL_SILPH_SQUIRTLE 已击败、原位置劲敌缺席、CARD KEY/POKE FLUTE 各 1、START/B 正常、API save 完整 party/bag/defeated_trainers/story_flags 相等；截图已目视检查。证据 `assets/recreation-fresh-main-20261011/m20-review-v20/m20c_rival/acceptance.json`。不代表 title Continue/menu SAVE 或完整 m20。
- 当前主线操作脚本 President 与 m20 完成断言只认可 FLAG_GOT_MASTER_BALL_FROM_SILPH，删除历史 master_ball 替代路径与过时手写奖励说明；原编译剧情负责奖励及一次性标记。19 项操作脚本回归仍通过；这项收紧发生于 v20 启动后，自然 m20d 将另行独立审查原生标记与重复交谈。

- v20 已实际踏入原作 SilphCo_11F_EventScript_GiovanniTriggerLeft，原脚本锁场进入 BOSS GIOVANNI 战斗；入战时尚未设置火箭队退场或大师球领取标记。证据 `silph-v20-giovanni-entry.json`。m20c 命令前缀 census 仅 press/press_sequence/step_frames/wait_until/save，原 m20b 输入未改；CodeGraph 本轮同步完成，六份受保护输入再次核验未变。坂木胜利及退场仍待完成，主运行继续。


### 2026-10-11：西尔佛 v20 驱动通过，但总统奖励独立验收拒绝

- v20 正常 terminal 0，driver 597.8 秒，8 battle/0 whiteout，m20d 捕获 105893 bytes。原坂木触发脚本、战后变量与火箭队旗帜完成，但总统仍走 game.rs 的 is_president 手写分支，只给物品及 master_ball 别名。独立加载审查在原生 FLAG_GOT_MASTER_BALL_FROM_SILPH 缺失时拒绝；不可将驱动 pass 或大师球数量当完整剧情通过。拒绝证据 `m20-review-v20/m20d_giovanni/acceptance.json`，源存档保留未改。
- 此前 silphco_giovanni_master_ball 测试对总统部分仍认可 master_ball，覆盖不足。现移除即时手写发奖，直接运行已编译 runnable 的 SilphCo_11F_EventScript_President；原作男女感谢、背包空间、物品/音效/原型介绍、原生一次性标记由脚本负责。更新测试要求 A 先启动原剧本且尚未发奖，剧情结束才有一颗球及原生标记，重复交谈/重载不重复发奖且没有旧别名。目标测试正在运行，不能先宣称修复通过。
- m20c 独立复验仍有效；后续必须从未领取大师球的原自然 m20c 副本重新经过坂木及总统，不从已含旧奖励的 v20 m20d 续验，也不手改背包/标记。

- 总统修复当前目标组 7 passed/0 failed（含男女背包满→腾出空间重领），Linux debug-server 构建与 wasm cargo check 均 exit0。完整 app 回归另行运行；v21 以原 m20c SHA c1717d8b… 的私人副本重走坂木/总统，原拒绝 m20d 保留且不作为起点，实际加载二进制已归档。均尚待完整结果。
- 同类只读审计定位下一处缺口：Lapras 员工仍即时发奖及 lapras_given 别名，满队伍直接拒绝，绕过已 runnable 的原脚本（原作包含 PC 转存、昵称及 FLAG_GOT_LAPRAS_FROM_SILPH）。`assets/recreation-lapras-original-scene-audit/findings.json` 保留待修复项；当前测试期间未改变这部分 Rust 源码。

- 总统原脚本修复完整 app 回归已正常结束：2455 passed/0 failed/11 ignored，204.68 秒；源码哈希冻结在 `recreation-president-original-scene/full-app-result.json`。target/build/full 均通过，原自然 v21 的总统实际发奖及独立加载仍待结果，不扩大为完整游戏通过。

- 总统缺口自然复验闭环：v21 driver pass 249.1 秒，2 battle/0 whiteout，监督器 terminal0；m20d 105951 bytes，SHA256 6979f8c29b256eef2d0b33aa4d52f7f440fa99a05ee4808d0cf8ca20402ee80c。独立私人加载验证原生场景变量、BOSS_GIOVANNI_2 已击败、原生大师球领取标记和火箭队/市民旗帜；无 master_ball 别名；START/B、原生 flags/party/bag/defeated_trainers/story_flags 保存一致，重复总统交谈不再发第二颗球，源哈希未变，截图已目视检查。`recreation-president-original-scene/acceptance.json` 记录 target/full/build/natural/reload 全部通过；只关闭这一剧情缺口，不代表完整 m20 街道出口或全游戏通过。

- 拉普拉斯原脚本接管已实现，目标组 9 passed/0 failed（0.90s），Linux debug-server 与 wasm check 均 exit0。新增真实原脚本队伍/PC/全存储满→释放空位后重领、队伍和 PC 昵称写回、原生 FLAG_GOT_LAPRAS_FROM_SILPH、重复交谈及保存重载验证。完整 app 回归仍在运行，源码已冻结。
- 私人未改自然 m20c 实际步行到员工、领取 Lv25 LAPRAS、原昵称问答选 NO、原介绍与原生领取旗帜、二次交谈不重复发奖均通过；初始 4 人队伍/背包不被发奖改写，gift moves 为 MIST30/BODY_SLAM15/CONFUSE_RAY10/PERISH_SONG5，OT 名/ID 正确。`recreation-lapras-original-scene/native-natural/acceptance.json`。但完整 gift 数据的 met_place 空，原始地图 region_map_section 为 MAPSEC_SILPH_CO；stamp_mon_origin 使用的 section_of_map 未返回室内匹配，仍是待修正来源信息缺口，不能宣称完整赠送元数据忠实。

- 拉普拉斯完整回归首次工具任务意外 exit143，无测试 summary/结果文件；进程表确认 full-app.py 与对应 Rust 测试进程均消失，未向它发送信号，终止来源未知。部分日志保存在 full-app-interrupted.log，不计 pass；同一冻结源码改为独立 session 的 durable supervisor 重跑，进程记录 full-app-durable-process.json。不是因观察超时重启。
- 主线 v22 从已独立验收的原生总统 m20d SHA6979f8c2… 私人副本续走西尔佛出口及娜姿道馆，至 m21_marsh_badge，运行与实际二进制哈希已归档；尚待结果。

- 主线 v22 已正常 terminal1（driver55.4秒），西尔佛出门后真实落点 SaffronCity33,31，操作脚本误期待门格33,30。原始室内 warp 到室外33,30，DoorWarpExit 的完成步行下移一格；只修正 SILPH_EXIT 的完成落点，不改入口门格或引擎。19 项 Python 回归通过。v23 从同一已验收原 m20d6979… 私人副本重走出口至娜姿，前次失败日志保留，不从失败状态改旗帜或瞬移续跑。
- 拉普拉斯原昵称问答与领取后实机截图已目视检查；完整 gif 数据 met_place 空仍待修正。当前 Rust 全回归基于冻结源码运行，门出口修改仅 Python 驱动，未改其 Rust 编译来源。

- 拉普拉斯 durable 全回归正常结束：2457 passed/0 failed/11 ignored，272.80 秒，冻结源码见 full-app-durable-result.json；首轮143中断仍不计通过。当前仅 Python 出口验收驱动变化，Rust 源码与本次全回归相同，met_place 缺口尚未修改。
- v23 出口落点修正已实际通过，但 terminal1 卡在已退休的 saffron_rockets_gone 别名要求；真实 FLAG_HIDE_SAFFRON_ROCKETS 已设置。移除这项别名要求，仅原作旗帜作准；同样修正出口-only resume 不会新增战斗的计数验收，并实际走近三个火箭队旧位置及返回市民后再查 native 对象槽，避免远距离查询假阴性。19 项 Python 回归通过，v24 从同一未改原生 m20d6979… 副本续验至娜姿。不是引擎旗帜缺失，也未补写别名。


### 2026-10-11：自然西尔佛完整出口与原生遇见地点修正

- v24 已自然完成 m20_silph_co 与 m21a_kit；两份未改源存档分别独立私人加载，验证原生坂木场景变量/已击败训练师、原生大师球与火箭队旗帜、市民返回、四枚徽章、CARD KEY/MASTER BALL 各 1、START/B 和 API save 完整 party/bag/trainers 保持。m20 在37,33实际查到返回市民，m21a 全队 HP 满；截图均目视检查，源哈希未变。`recreation-mon-native-origin/story-review/` 记录各自字节/哈希与实际加载二进制，不代表娜姿徽章已完成。
- 赠送 met_place 空的根因是把仅45个城镇/飞行节点的近似 section_of_map 当原作地图头区域。新增 extractor 从原始 region_map_sections.json 提取109个逐字区域名称，验证覆盖现有全部425张原作地图；native_section_name 使用现有 exact dex_area::map_section 查区域标识。stamp_mon_origin、孵化遇见地点、同区域亲密度加成与原生地点提示改用此精确查询，保留飞行节点函数的用途。
- 原始 CreateBoxMon 和孵化 SetMonData 都使用 GetCurrentRegionMapSectionId（地图头）；SILPH CO. 等室内区域不应为空或用邻近城市猜测。数据映射测试1项、室内遇见/孵化/亲密度回归1项、Silph组9项已通过；Linux/Web 构建与原自然拉普拉斯重新领取仍待结果。来源信息修复尚不算完整验收。


### 2026-10-11 金黄道馆与相遇地点验收续记
- v24 主线段自然执行结束：m20 西尔佛公司收尾和 m21 娜姿通过，8 场战斗、0 次全队战败回中心，569.3 秒；新 m21 存档为五枚徽章（包含原作 FLAG_BADGE06_GET），LEADER_SABRINA、FLAG_DEFEATED_SABRINA、FLAG_GOT_TM04_FROM_SABRINA 和 TM04x1 均已独立读档核验。实际 START/B 和 API 保存后队伍、背包、训练家战绩一致，截图已复查；不等同标题 Continue/菜单 SAVE 验收。证据：assets/recreation-mon-native-origin/story-review/m21_marsh_badge/acceptance.json。
- 最新地点修复自然领取拉普拉斯已通过：met_place=SILPH CO.、met_level=25；原作起名询问、拒绝起名后的剧情和原作领取标记正确，重复交谈无第二只，原始存档未改，两张截图已复查。证据：assets/recreation-mon-native-origin/native-natural/acceptance.json。
- 新增明确缺口：givemon 仍使用默认 Mon::new，因此自然拉普拉斯 PID=0、六项 IV=0。原作 CreateBoxMon 为随机 PID 和两次随机 IV 抽样；地点/剧情验收不能覆盖赠送属性忠实度，下一步修正此创建路径。证据：assets/recreation-mon-native-origin/gift-rng-findings.json。
- 地点修复 native 构建与 Web wasm 检查均退出 0；完整 app/data 回归已由独立 supervisor 启动，尚未据此宣称通过。正式网页未部署。

- 地点修复完整回归最终结果：app 2458 通过、0 失败、11 忽略（205.79 秒）；data 499 通过、0 失败（3.38 秒），两个 supervisor 结果均退出 0，源码哈希保持一致。assets/recreation-mon-native-origin/acceptance.json 已归档。m21b/m21c 独立读档、截图也已验收；m21c 首次审计器错误假设位于城市，被实际室内地图纠正，保留审计器失败记录。
- 脚本 givemon 随机数据修复已实现：原作低半字优先 Random32，再两次 Random 位拆分六项 IV；依据 PID 更新性质/能力/性别/异色并按随机 IV 计算满血属性。固定原作 LCG 金值测试覆盖队伍/电脑/存储全满、失败仍消耗四次抽样、异色和读档；1 项通过。正在执行剧情回归、构建及完整回归，尚未宣称自然场景新属性通过。手写赠送 fallback 的其他差异保留为待审计。
- surf-v25 从已验收原始 m21 存档私有复制继续主线，已实走 12 号道路；进程与实际加载二进制身份已记录，没有修改原始存档或接入第二调试客户端。

- 新 givemon 自然场景验收：员工原作脚本领取 LAPRAS Lv25，PID=3905698865、IV=[29,25,9,17,0,19]、nature=15、SHELL_ARMOR、female=true、非异色、HP107/107、相遇地 SILPH CO.；原作领取标记和重复交谈均正确，原始输入不变，起名问询与结束截图已复查。assets/recreation-script-gift-rng/native-natural/acceptance.json。9 项 silph/1 项 givemon 回归和 Linux 构建退出 0；最新完整 app 回归正在运行。

- givemon 修复完整 app 回归最终退出 0：2459 通过、0 失败、11 忽略（222.85 秒）；Web wasm 检查退出 0，源码哈希保持冻结。assets/recreation-script-gift-rng/acceptance.json 为该修复独立验收，不替代全游戏或所有手写赠送 fallback 的验收。
- surf-v25 未通过：Route12(9,39) 连续数百状态不前进，反复按下，无战斗、脚本或锁定。基于实际重复拒绝移动证据主动终止 driver 进程组，supervisor 记录 -15，进程已消失；这不是观测超时，也未自动重跑。完整 protocol 和失败记录保留于 surf-v25-loop-rejection.json，原始 m21 存档哈希一致。原作紧邻 (9,40) 为 Chip 渔夫 NPC；下一步核对其实际 runtime 位置/碰撞及导航重规划，不能跳过这段或用调试传送算主线完成。


### 2026-10-11 12 号道路导航拒绝定位与修复
- 前轮为实质进展：赠送属性修复已有完整回归及自然领取验收；本轮从已终止 surf-v25 的失败证据复现，未把原循环当作活跃成功。
- 新诊断自然从原 m21 私有存档走至 Route12(9,39)，采集真实 NPC/地图/截图并保存现场后主动结束；现场 Chip 位于(9,40)，视线格为(8,40)，无锁定/剧情/移动。独立方向试验：向左确实进入(8,39)，向下被身体阻挡。原作地图一致，未改碰撞或传送越过障碍。
- 确认 BFS 同时排除身体与视线时无路，但只排除视线时首步恰好穿过 Chip 身体；旧 nav_to 的丢弃 NPC 回退制造不可走路径。修复为存在调用方额外排除且无路时直接交还失败，让 road walk 正常取消避视线策略，再保留身体碰撞绕行并处理真实训练家战斗。
- 将实际现场网格/NPC精简为测试 fixture，两项新增回归验证不虚构穿身体路径及取消视线排除后的可走路径；共21项脚本测试通过，改动文件 diff --check 通过。assets/recreation-route12-navigation/cause.json。
- 新 native-fixed 独立现场重放与 surf-v26 原 m21 全段重跑已启动，各自单一控制连接/独立端口；新完整段二进制真实加载哈希归档。结果仍待实际结束和截图验收，不预先宣称卡比兽/冲浪主线通过。

- 12 号道路 native-fixed 现场重放已验收：训练家战绩100→103，3场正常战斗后抵达原作卡比兽对话站位(14,69)，未传送/修改状态/删除碰撞，截图已复查。assets/recreation-route12-navigation/native-fixed/acceptance.json。
- surf-v26 从原 m21 出发也自然生成 m22a_route12（100586字节，SHA前缀d6766fab0afe）；随后旧二进制卡比兽手写交互留下 HIDE 标记但缺原作 FLAG_WOKE_UP_ROUTE_12_SNORLAX，因此该战后状态拒收并主动停止，保留 -15 terminal 和失败记录。m22a 为干净战前输入，未采用旧战后状态重跑。
- 修复两只卡比兽实际交互优先执行原作对象脚本，保留缺语料 fallback；原作负责吹笛/曲目结束、醒来消息、cry/delay40、HIDE/SPECIAL_WILD 标记、地图 OnResume 删除和战后结果消息。仅12号道路有 native WOKE_UP 标记，16号道路原作没有对应标记。
- 新测试覆盖两道路NO/YES、延迟标记、原作脚本拥有交互、12号原作胜利消息和释放/清除特殊战斗标记，1项通过；6项静态叫声脚本回归通过，Linux构建和Web编译检查退出0。保留首次测试编译字段拼写错误及Route16唤醒标记错误假设的失败日志，未算通过。完整app回归及原m22a私有自然交互审计正在运行。assets/recreation-snorlax-original-scene/。

- 卡比兽原作交互 v1 完整回归2459通过/0失败/11忽略，但独立自然战斗拒收：正确原作旗标与战后消息已执行，卡比兽仍在当前地图。此前测试只检查重新入图后消失，不能证明实际战后清除。v1全部源码哈希、构建/回归结果、失败自然审计和日志已移入 assets/recreation-snorlax-original-scene/v1，acceptance明确拒收，未用绿色回归代替实机结论。
- 根因确认：ownerless地图即时OnResume调用 removeobject VAR_LAST_TALKED 时，script_handle只用owner/last_talked_object，忽略原作VarGet数值。现在优先解析VAR_LAST_TALKED原生编号，保留未初始化的旧fixture fallback；对象脚本明确设置的编号也优先于过期owner。
- 新回归在Route12、Route16、Mewtwo三个原作地图即时回调验证没有owner也删除正确静态对象；卡比兽胜利测试新增“换图前立即消失”。2项snorlax+1项ownerless回归通过。v2构建/完整回归运行中。surf-v27因已确认共享缺陷主动终止，保留其干净m22a，尚未从旧战后状态宣称道路开放或冲浪取得。

- 卡比兽/原生编号 v2 自然原作场景及独立私有读档现已通过：从原m22a真实输入，NO保持睡眠；YES不提前隐藏，经过原作吹笛/醒来/cry后设置HIDE/WOKE_UP/SPECIAL_WILD；正常野战及原作战后消息，当前地图立即移除，清除临时特殊战斗标记。二次读档保留原作持久标记与实体缺席，START/B及API保存队伍/背包/训练家战绩一致；原输入哈希未改，四张阶段截图已复查。assets/recreation-snorlax-original-scene/native-natural/acceptance.json。
- surf-v28使用修复后的实际二进制、从未改的v26战前m22a复制继续m22→Surf，未使用v26/v27已拒收战后状态；源码及实际/proc/exe哈希已独立归档。最后一轮完整app回归仍待结束，未提交或远端发布。

- v2完整app回归最终退出0：2460通过、0失败、11忽略，216.21秒；冻结源码哈希与manifest一致，专项2+1、native/Web构建、自然原作场景及独立读档均通过，assets/recreation-snorlax-original-scene/acceptance.json已验收。明确不替代尚在运行的m22 Surf主线或全游戏/所有平台验收。
- 六份受保护ROM/原作状态/存档输入全量哈希重新核对一致，assets/recreation-fresh-main-20261011/protected-inputs-v28.json；未提交、未部署正式网页。


### 2026-10-11 徽章计数与主线双打卡点
- m22b_snorlax 私人独立加载、原作持久旗标、五枚徽章、START/B、API save完整队伍/背包/战绩及截图已验收；源 SHA256 bc852058a3e9aab69b87d162658faaf3cc4c5a773cc500d9df9ee209fcd7d438 保持不变。assets/recreation-surf-checkpoints/m22b_snorlax/acceptance.json。
- surf-v28 已真实 terminal1（831.8秒），5场战斗/0次全队战败，尚未完成m22 Surf。Route14(13,52)实际为TWINS KIRI & JAN双打，4000次双打状态最终停choose0；喷火龙SLASH PP=0，其余三招有PP。road_flee只读battle块，误判双打为野生单打并反复A。原始失败协议/终态保留；assets/recreation-route14-double-navigation/findings.json，待精确菜单操作修复，未改PP或跳过训练家。
- 实际浏览器标题CONTINUE显示五枚徽章，SAVE面板却显示六枚：badge_count用训练家名字后缀误把BOSS_GIOVANNI算地面徽章。原作overworld.c CountBadges只查FLAG_BADGE01_GET..08_GET，已改用原生标记。新增回归覆盖火箭队两场坂木不授徽章、五/六徽章扣款3200/4000（Lv50）、原生旗标独立于战绩和钱包上限；专项1项及whiteout组11项通过，native构建/Web check退出0。完整回归与新版Web release仍运行中，尚未宣称完整验收。
- 浏览器SAVE前次停在覆盖YES/NO，未真正确认，归为审计器输入时序不足；v2证据已冻结，新版将等打印完成后再确认并实际刷新CONTINUE。正式网页未更新。

- Web release 新版构建退出0，实际服务WASM SHA256 6b60d2b35d2016777906be651f9afb6c7bac2d5949f3cb4571ff1994d49a80c8，与构建结果一致。v3首次标题仍在动画中导致按键错位进入Controls，保留并拒收审计器结果；v4等标题完成，实际CONTINUE→START/SAVE→覆盖YES→写入localStorage→浏览器刷新→真实CONTINUE回同一现场闭环通过，存档完整原生flags/party/bag/trainers/map/x/y一致，五枚徽章正确。保存变化限play_frames/game_stats/object movement/quest log snapshots；原始m22b源哈希未变。运行时异常0，3次采样60 FPS，关键截图已目视复查。assets/recreation-web-save-continue/v4-title-ready/acceptance.json；仅此私有Chromium流程验收，不扩大到音频/其他浏览器/全平台，未部署远端。

- 原生徽章计数完整app回归正常退出0：2461通过/0失败/11忽略，212.65秒；源码哈希保持冻结。专项1项、whiteout11项、native构建/Web check及实际Web SAVE/刷新CONTINUE均通过，assets/recreation-native-badge-count/acceptance.json 已验收此缺口；完整游戏目标仍未完成，14号道路双打操作修复继续待做。


### 2026-10-11 14号道路双打操作修复
- 实际双打调试观察新增当前菜单cursor/action_list、两名实际出战宝可梦完整moves/pp、当前敌方种类/HP、按原生CheckMoveLimitations得到的可用招式索引与拒绝文字页。只读观察不修改战斗状态。回归验证SLASH耗尽/CUT被Disable时只剩EMBER，以及当前伙伴被替换后不能读取场外旧ODDISH数据；1项通过。
- road_flee现在识别dbattle训练家并正常交给road_battle；后者双打逐次读取实时FIGHT/招式/目标菜单，通过方向键选择合法且有PP招式，全部不可用时返回原生FIGHT→STRUGGLE路径。新增3项Python回归，共24项通过。
- native/Web构建及完整回归已由持久supervisor启动；构建通过后同一流程自动从已验收原m22b未改私有副本续走m22→Surf。源SHA bc852058a3e9aab69b87d162658faaf3cc4c5a773cc500d9df9ee209fcd7d438，surf-v29源码副本和实际加载二进制将独立记录；没有跳过双胞胎、补PP或调试传送。自然战斗与完整Surf仍待实际完成，不提前算通过。

- native构建与Web check均退出0，实时双打数据回归1项/双打持久数据回归1项通过。v29监督器遗漏FRLG_PROFILE=dev，试图启动不存在的release文件，0.35秒terminal1且尚未创建游戏/读档；失败证据保留。仅修正启动环境后v30已真实加载原m22b，supervisor1386024/driver1386025/native1386028，实际/proc/exe SHA 5debd91fb11ea4096248cb5d739e9f81b6e829efbd5d7b2b012d137c94c03cd5；仍待道路双打和Surf实际完成。

- 新双打修复完整app回归正常退出0：2462通过/0失败/11忽略，196.37秒；所有冻结源码哈希一致。surf-v30自然TWINS KIRI & JAN双方敌HP归0、训练家战绩104→105、返回正常场景并进入Route15，全部观察全队战败回中心计数0。assets/recreation-route14-double-navigation/natural-double-result.json与verification-result.json；未把绿色回归替代完整Surf验收，后续浅红/狩猎地带仍实际运行。

- m22c_fuchsia 已自然捕获并独立私人加载验收：98377字节，SHA2563961da63999d7930869c2c4ece83fa2c1c37f3c059d2d25b5de5aa848c65149f；五枚原生徽章、卡比兽HIDE/WOKE_UP标记、钥匙/大师球/笛各1、完整队伍/背包/战绩及START/B/API save保持，全队HP满，PC门外(25,32)截图已复查，源哈希未变。assets/recreation-surf-checkpoints/v30/m22c_fuchsia/acceptance.json。双打操作与道路至浅红段验收见recreation-route14-double-navigation/acceptance.json；本次自然双打SLASH从2PP到胜利后0PP，不能声称本次自然战斗单独覆盖了0PP选招边界（该边界由专项目标测试覆盖）。surf-v30仍实际运行，Safari/Surf尚未完成。


### 2026-10-11 Safari/Surf原生标记验收续记
- 同一surf-v30进程仍实际运行，入场费28408→27908（500），球30，初始步数600且实际行走消耗，与原作safari_zone.c一致。未因观察超时重启。
- 提前只读检查发现m22最终断言仍要求woke_up_route12_snorlax旧别名，当前自然存档只有正确FLAG_WOKE_UP_ROUTE_12_SNORLAX。已将Python验收改为原作标记，24项脚本回归通过。正在运行的v30保留其已加载旧Python源码，等实际结果再决定续验，不补写别名或篡改旗帜。assets/recreation-surf-native-checkpoint-validation/findings.json。

- surf-v30最终真实terminal1：497.8秒，10场战斗/0次全队战败；已自然抵达秘密小屋并发HM03，但检查发生于领奖曲后的脚本间隙（mode=overworld、script=Attendant、locked=true），未读完ExplainSurf/setflag/release，实际先失败于FLAG_GOT_HM03，不是旧别名。干净m22d未领取存档已独立API读档/保存/截图验收，源99687字节/SHA568f243c7aab…；拒收失败终态，不从其后写旗标续跑。
- safari_hm03修复为道具到手后仍等原生领取旗标及script结束/释放；26项Python回归通过，首个新mock因漏bag字段失败已纠正，非引擎失败。Rust未改，沿用已通过2462项的native二进制。
- v31从m22d复验已读完原作领奖、设置FLAG_GOT_HM03并释放，但API Continue按原作CB2_ContinueSavedGame清Safari mode/counter，活跃游览已结束，不能以此源证明连续付费Safari流程；7.3秒真实terminal1（活跃游览断言），拒收该完整段，未篡改计数。v32改从已验收m22c付款前原存档续跑，重新自然付费/完整游览/领奖，实际进程和源码已归档。原生Continue行为不修改为保留活跃游览。

- 原作start_menu.c SetUpStartMenu_SafariZone没有SAVE，只有RETIRE/POKEDEX/POKEMON/BAG/PLAYER/OPTION/EXIT；确认活跃游览不应按普通菜单存档来续验。只读发现本 port 的StartMenu仍固定普通7行（含SAVE、无RETIRE），属于下一项界面/退场流程缺口，assets/recreation-safari-menu-audit/findings.json已记录，尚未修复或验收。

- v32真实terminal0，194.5秒自然流程（监督195.76秒），从原m22c付款前存档出发，不补旗帜/步数；500入场费、30球、600步游览，走四区域抵秘密小屋，原作祝贺/发奖/ExplainSurf全部消息执行并设置FLAG_GOT_HM03后释放，HM03x1、活跃309步、五徽章、6次Safari遭遇/0次全队战败。新m22_surf_hm 100747字节，SHA25674d9fa9713361ba2ac680d3784a2c54bbc93463643e86f183834b7b6ce930f35。
- 该新源私人独立读档、START/B、API save完整队伍/背包/战绩及原生持久剧情标记通过；再次交谈只读原ExplainSurf、不再给第二份HM03，完整HM03 is SURF.画面和小屋落点(6,6)截图均目视检查。源哈希保持不变，六份受保护输入全量哈希一致。assets/recreation-surf-native-checkpoint-validation/acceptance.json与recreation-surf-checkpoints/v32-full-text/m22_surf_hm/acceptance.json。
- 仅Python验收/领奖等待修复，26项脚本回归通过；Rust代码未改，沿用已验收2462通过/0失败/11忽略的native版本。原作Continue清Safari mode为正常行为；本流程不证明原版没有的Safari菜单SAVE。已确认的RETIRE/no-SAVE界面/退场缺口仍待修，Koga与完整游戏目标尚未完成。未提交、未远端部署。


### 2026-10-11 Safari菜单RETIRE接入
- StartMenu新增Safari档位：RETIRE/POKéDEX/POKéMON/BAG/PLAYER/OPTION/EXIT，不提供SAVE；按原生行身份映射页面及帮助文字，正常场景仍使用原有SAVE行。START依据实际Safari模式选择档位，debug只读输出当前root_items。
- extractor新增C调用入口SafariZone_EventScript_RetirePrompt，提取原作YES/NO→ExitSafariMode→warp→入口告别/移动/释放脚本闭包，无手写确认/退场替代。原地图脚本表哈希保持2bbe7310…不变。
- 专项原作NO/YES、球数/步数/场景标记清理、入口告别释放及退出后SAVE恢复1项通过；正常start_menu组6项通过，native构建与Web check退出0。首轮新测试Vars.get返回u16写成Option导致编译失败已保留compile-error-v1.log，纠正后通过。完整回归与未改原m22c自然付费/菜单取消/确认/截图审计正在运行，尚未据此宣布实机或完整菜单视觉验收。assets/recreation-safari-menu-audit/。

- 自然付费实机RETIRE复验通过：未改原m22c SHA3961da63…私人副本，500费用，Center(26,29)实际START显示Safari7行身份/无SAVE；NO保持600步/30球/地点且释放控制，YES经原作问题与告别回入口(4,3)，Safari mode/steps/balls清零、费用不再变化、无全队战败；正常START恢复SAVE。实际/proc/exe SHA059d8334199c58073cf2b41f39a85ae73cb0fe763bc21fcc4725b7cd5ca6cdb6，五张截图已复查，源哈希一致。assets/recreation-safari-menu-audit/natural/acceptance.json；仅功能/场景与基本渲染通过，不替代完整菜单几何、Safari统计窗及原ROM像素比对。完整app回归仍在运行。

- 第一次完整app回归实际2462通过/1失败/11忽略，226.81秒：唯一失败golden_traces_hold因新增st.menu.root_items只读字段，未据此算全通过。v1完整结果/源码哈希/原始smoke与sight备份保留。仅向smoke46条菜单记录插入normal root_items，逐条断言移除插入后所有原字节与值完全一致，sight0条/哈希不变，不重置帧/状态/画面基准。修正后golden专项1项通过，完整回归v2仍运行。
- soul-v33从原m22c付款前检查点续走至m23阿桔，在同一进程连走Safari→HM03→退出→Fuchsia Gym，避免API Continue清Safari造成不连续游览。源码和实际加载二进制会独立记录；当前native版本已自然RETIRE功能通过，v2完整检查只涉及只读基准扩充。未在Safari菜单保存，未补旗标/传送/跳战斗；尚待真实主线结果。

- v2完整app回归真实退出0：2463通过/0失败/11忽略，192.78秒；golden专项1项通过，原有状态/帧/画面基准字节保留，扩展只读菜单信息。专项1项、普通start_menu组6项、native/Web检查及自然RETIRE取消/确认/退场均通过，assets/recreation-safari-menu-audit/acceptance.json验收功能与原作脚本操作。全部冻结源哈希匹配，六份受保护输入哈希一致。完整菜单几何/统计窗/原ROM像素比对与Web实际退休操作仍不在此验收范围，未扩大为全游戏完成。soul-v33同一主线进程仍在从原m22c经Safari至阿桔续验；未提交、未远端部署。


### 2026-10-11 Safari菜单布局与主线现场复核
- 原作CreateStartMenuWindow按完整行数设置高度，PrintStartMenuItems无需五行滚动；本轮改为七行完整显示，窗口随行数变化。Safari START增加左上统计窗（600/600、BALLS 30），取消非原作的常驻STEPS字段；确认问题/离场画面不残留统计HUD。原作参考new_menu_helpers.c、start_menu.c、strings.c。
- 专项1项与start_menu组6项通过，native构建/Web编译退出0；完整app2463通过/0失败/11忽略，196.11秒。未改m22c私人副本自然付费、实际START/RETIRE NO与YES、原作告别和正常SAVE恢复均通过，五张截图已目视检查，冻结源码哈希匹配。assets/recreation-safari-menu-layout/acceptance.json。范围限于七行/统计窗/自然退场，尚未做原ROM逐像素比对、早期普通菜单图鉴/队伍解锁门控或Web退休实测。
- soul-v33真实terminal1，444.19秒：同进程自然取得HM03（与已验收m22 SHA74d9fa97…一致）并正常离场、球数清零，保存m23a_out；随后nav_to(25,32)在FuchsiaCity(23,21)40次重规划失败，11场遭遇/0次全队战败。阿桔尚未验收，失败源保留；已从私人m23a副本独立复现同路往返，正在调查动态地图/碰撞与寻路规则。未提交或部署。

- 浅红市导航根因已由每次BFS快照定位：可砍树(24,22)离开镜头后从原生已加载物体列表消失，nav_to忘记障碍，从树两侧来回选路。仅Python寻路改为本次行走内记住见过的cut_tree；新nav_to重新读取，砍树交互不会保留旧记忆。不改引擎碰撞、不去除树、不传送。实际地图fixture旧函数40次重规划失败、新函数到达，27项Python回归通过；现场与失败对照保留assets/recreation-fuchsia-navigation/。
- soul-v34从真实m23a_out私人副本续跑至阿桔，冻结Python/Rust/脚本数据和/proc原生二进制记录，未继承失败终态，尚待实际道馆结果。

- soul-v34实机已走过原卡点并自然到达FuchsiaCity_PokemonCenter_1F、离开中心继续城市补给；协议中原生中心观察记录与完整队伍保留，实际二进制SHA6a252536…（已通过菜单布局全量回归）。assets/recreation-fuchsia-navigation/acceptance.json验收只限导航/自然中心抵达，阿桔仍续跑中；六份受保护输入全量哈希一致。


### 2026-10-11 阿桔自然流程与早期菜单门控
- soul-v34真实terminal0：从原m23a_out私人副本自然城市治疗/补给、隐形墙迷宫、阿桔战斗/领奖，300.2秒，4场新增战斗/0次全队战败；trainers108→115（包含胜后原作set_gym_trainers），六徽章，FLAG_BADGE05_GET/FLAG_DEFEATED_KOGA/FLAG_GOT_TM06_FROM_KOGA齐全、TM06x1，Charizard53级/11HP，Safari已结束。原生运行二进制6a252536…与源码归档保持分离；最终m23_soul_badge104506字节/SHA71d040f008a6a064a1e98d34e3fe157ace6089cd37eb1f75e02dcd72d06716d4，未覆盖受保护原m23。
- m23b_kit、m23c_maze、m23_soul_badge私人独立API读档/实际START/B/API save通过，完整party/bag/defeated_trainers相等、原持久旗标保留；六张场景/菜单截图复查。阿桔再交谈只读三段原作TOXIC说明、不再战斗/发第二份TM06、金钱战绩不变且正常释放，首段完整文字截图复查。assets/recreation-koga-checkpoints/acceptance.json；API验证不冒充原版菜单SAVE/title CONTINUE，当前独立审计二进制1d5847c5含尚在全量回归的菜单门控。
- 本轮另按start_menu.c SetUpStartMenu_NormalField修早期普通菜单：FLAG_SYS_POKEDEX_GET/FLAG_SYS_POKEMON_GET控制5/6/7行，各行映射回原作动作身份、窗口高度/显示行数/绘制锁随行数变化，PLAYER/OPTION返回按当前列表定位。Safari原作固定七行保留。新专项四种旗标组合/实际PLAYER/EXIT操作与渲染通过，start_menu组7项通过，native构建/Web check退出0；完整回归运行中，旧菜单smoke基准与若干仅设置legacy got_pokedex的测试夹具已显示不符，尚未据此宣布全通过。

- 菜单门控首轮完整回归真实2443通过/21失败/11忽略，194.29秒，拒收全绿；v1源/原始基准/失败日志归档。失败为未解锁图鉴的legacy夹具、按固定七行数Down的SAVE/Party测试、旧“未解锁仍显示并拒绝图鉴”断言、PLAYER固定索引及旧smoke根列表。夹具仅在已获图鉴意图处改为native FLAG_SYS_POKEDEX_GET，不把所有game_on变成post-dex；post-starter game_on仅补其真实FLAG_SYS_POKEMON_GET。菜单实际图鉴动作也改读native旗标。
- 原始smoke79条实际重放只差46条root_items、frame43(age9)单条locked以及43条渲染哈希；仅更新前47个菜单状态值，逐条断言所有其他状态/帧/输入/事件一致，排除的历史fb基准保留，sight未改。v2编译曾因误在summary借用期间读整个self失败，错误归档并恢复无关summary调用，只在field menu借用前读取旗标；v3 golden1项、dex35项/1忽略、SAVE输入1项、party reorder1项、trainer card1项、start_menu7项通过，native/Web编译退出0，全量复验运行中。
- sea-v35从已验收真实m23_soul_badge私人副本续跑至m24_secret_key（钓竿/冲浪→Route19/20→双子岛→红莲岛宅邸）；当前源码、黄金基准与实际加载二进制独立归档。未补状态/传送/跳战斗，尚待主线结果。未提交或远端部署。

- v3原生实机另用未修改的自然m01_boot/m02_starter/m05_dex检查点私人副本，实际START/B分别显示5/6/7行，root_items与原生FLAG_SYS_POKEMON_GET/FLAG_SYS_POKEDEX_GET逐项对应，三个源SHA未变，三张完整菜单画面已复查。运行二进制d49b2a8f…，assets/recreation-start-menu-unlocks/natural/acceptance.json；此为API Continue后实际菜单，并非原ROM逐像素或Web运行验收。v3全量回归仍运行中。

- v3完整app真实退出0：2464通过/0失败/11忽略，192.62秒；所有9组结果冻结源哈希匹配，早期自然5/6/7行实机与三张截图通过。assets/recreation-start-menu-unlocks/acceptance.json验收普通菜单native解锁/行身份/变长窗口和绘制时序；Web实际运行、原ROM像素精确对照仍待验，不扩大为完整界面或全游戏完成。
- 阿桔三个检查点另在最终已通过全量回归二进制d49b2a8f…重做全部私人API load/save与START/B及重复Koga交谈断言，七张截图重新复查；原先1d5847c5审计与二进制保留v1-first-unlock-audit，最终验收不再依赖待验版本。六份受保护输入哈希一致。sea-v35同一进程仍推进冲浪/红莲岛秘密钥匙，未提交、未远端部署。


### 2026-10-11 Web菜单运行与冲浪主线续验
- 最终native解锁门控源码release Web构建成功，产物仅更新本地pkg/，未发布远端。私人Chromium上下文分别装入未修改m01_boot/m02_starter/m05_dex源，真实title CONTINUE→START显示5/6/7行→按实际SAVE行位置操作确认/覆盖→恢复场景；完整party/bag/defeated_trainers/地点坐标与源一致，两项native解锁旗标一致，GAME_STAT_SAVED_GAME各由0→1，页面错误0，各3次采样60 FPS。九张菜单/存档问题/完成场景截图已检查，served WASM与冻结构建哈希一致。
- Web三个菜单窗口对应native区域逐像素6020/7140/8260像素全部相等，总21420像素/0差异；仅证明当前native/Web菜单区域一致，不证明原ROM全部画面。assets/recreation-web-native-menus/acceptance.json。此审计未测这些新网页存档reload；狩猎区Web付费/RETIRE正在另一个私人上下文实测，未以编译通过替代运行验收。
- sea-v35仍同一主线进程：自然再次付费Safari取GOLD_TEETH并离场，Warden换HM04、取得GOOD_ROD、实际菜单教Charizard STRENGTH、商店出售TM04/TM06与购买补给；11次自然钓竿施用（含MAGIKARP Lv8、HORSEA Lv5），捕获HORSEA并实际教SURF，m24a_kit109235字节/SHAa0cea3b29c7d…；原生SURF从Route19(15,13)入水(15,14)→Route20(119,8)，m24b_sea109947字节/SHA99606772f841…，现已入SeafoamIslands_1F。
- 两个新检查点私人API load/save与实际START/B通过，HM03/HM04/GOOD_ROD原生旗标和道具、六徽章、完整party/bag/trainers保留；HORSEA确有SURF、Charizard确有STRENGTH，海上Continue保持surfing、水面头像截图正确，四张场景/菜单截图复查。assets/recreation-sea-checkpoints/m24a_kit/acceptance.json、m24b_sea/acceptance.json。未扩大为秘密钥匙/完整Seafoam或原版菜单SAVE/title CONTINUE；主线尚在运行。


### 2026-10-11 双子岛出口与20号水路入水卡点
- sea-v35实际terminal1，1330.50秒监督/1328.1秒流程，16场战斗/0次全队战败；已自然走过双子岛1F/B1F/B2F/B3F并从另一洞口抵Route20(72,15)，m24c_cave107055字节/SHA256db55c3283a09c09ae6d9af36a02cafd96d87f5c061f8d1319c6ef82ca0e4cfde。独立私人API load/save、HM/钓竿原生标记、六徽章、完整队伍/背包/战绩与实际START/B通过，两张画面已复查，assets/recreation-sea-checkpoints/m24c_cave/acceptance.json。秘密钥匙未完成。
- 主线失败于Route20(32,12)：无脚本/锁/对话，interact反复A却从未见到冲浪问题。未改m24c私人副本独立自然复现同一失败和截图。现场34高度1水→33高度3水（原作下骑乘）→32高度3陆地→31高度3水；原作冲浪需要碰撞高度不匹配，32→31可正常步行，无冲浪问题。Python寻路原先仅按水格分类提前等待对话，现改为先尝试原生步行、受阻水入口再执行原YES/NO。引擎地图/碰撞/剧情旗标不改。
- 新夹具首轮漏map字段导致KeyError，保留日志后纠正；纠正夹具对冻结旧nav明确在错误位置触发问题而失败，新版全部28项Python测试通过。assets/recreation-sea-reentry/findings.json。sea-v36从未改m24c副本自然继续至秘密钥匙，源码与实际二进制独立归档，仍待实机结果；不从失败终态补旗标或传送。
- Web狩猎区实际付费、NO保留597步/30球、YES原作告别回入口、普通SAVE恢复与实际菜单写盘已检查；完整party/bag/trainers相等、钱包27908→27408、Safari关闭/步数0/球清理。首次刷新存档原文保留，但输入失焦仍停标题，拒收CONTINUE；保留原证据，另以该真实网页SAVE私人副本重做聚焦后的SAVE/刷新/标题CONTINUE。此项仍待验收，未部署远端。

- sea-v36实际自然越过原卡点：34水面下骑乘→33/32/31高度3步行→31原EventScript_UseSurf对话→30骑乘动作完成→29海上继续；未修改运行时碰撞/地图/旗标，实际二进制仍为已全量2464通过的d49b2a8f…，冻结源码与Python28项测试一致，原m24c SHA不变。assets/recreation-sea-reentry/natural-shore-result.json验收此导航缺口；主线仍在向红莲岛续跑，不等于秘密钥匙完成。
- Web狩猎退出专项现已验收：原自然m23a私人CONTINUE、实际付款500、七行RETIRE/no-SAVE、NO保持597步/30球、YES原作告别至入口(4,3)、SAVE恢复与实际写盘；完整队伍/背包/战绩保留，球清理、Safari关闭/步数0，页面错误0。第一次未聚焦刷新拒收并保留；以该真实SAVE私人副本另做实际UI SAVE（统计1→2）→刷新后聚焦画布→真实标题CONTINUE→同入口现场→普通START，存档原文与完整队伍/背包/战绩/持久旗标一致，关键画面已复查。assets/recreation-web-safari-retire/acceptance.json与reload-focused/acceptance.json。
- Safari菜单native/Web8256绘制像素一致，四个窗口透明角按实际素材规则排除；NO前后4324统计窗像素一致。范围为私人Chromium操作和当前端间一致性，不冒充原ROM逐像素、音频或全平台验收；部分入场文字截图尚未打印完，未算完整文字页验收。未提交、未部署正式网页。

- sea-v36已自然抵CinnabarIsland，治疗/补给后m24d_cinnabar103394字节/SHA256796119b57aa7…，原生世界地图旗标设置、六徽章、Charizard54级及全队满HP，过程中0次全队战败。私人独立API load/save、实际START/B、完整队伍/背包/训练家战绩与HM/钓竿原生旗标保留通过，两张截图已复查；assets/recreation-sea-checkpoints/v36/m24d_cinnabar/acceptance.json。主线现已进入PokemonMansion_1F，秘密钥匙仍待真实完成。
- 两个狩猎Web审计进程均真实退出0；六份受保护输入再次全量哈希一致，assets/recreation-sea-reentry/protected-input-check.json。未提交、未部署远端；完整复刻目标继续。


### 2026-10-11 红莲岛秘密钥匙与菜单操作对照
- sea-v36从未改m24c私人副本自然续走实际terminal0：流程487.6秒/监督489.0秒，17场战斗/0次全队战败；红莲岛治疗/补给、宅邸楼层与三次雕像原生机关切换、地下室SECRET_KEYx1及FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY/机关/世界地图原生标记通过。最终m24_secret_key108242字节/SHA25608987afc4a10…；此为分段续验，不冒充从m23到钥匙单进程不中断流程。
- m24d_cinnabar、m24e_mansion、m24_secret_key私人独立API load/save、实际START/B、完整队伍/背包/战绩和HM/钓竿/六徽章原生标记保留，全部六张截图复查。assets/recreation-sea-reentry/m24-segment-acceptance.json及recreation-sea-checkpoints/v36/对应验收；实际运行二进制仍d49b2a8f…，不依赖本轮尚待验的菜单改动。
- 按原作Menu_MoveCursor与CB2_ReturnToFieldWithOpenMenu修正ROOT首尾循环、DEX/BAG/POKEMON退出后回各自动态原作行身份，BAG的A CANCEL采用与B相同关闭淡出。新测试覆盖5/6/7行及Safari、两方向循环、Bag的B/CANCEL和队伍/图鉴返回。旧代码新测试在UP应至EXIT处失败；首轮修后4/8失败为测试menu_cursor_to依赖旧饱和UP，已改实际读取cursor后按键；v2曾测试读取private fade_closing编译失败，保留后改用可观察fade_y/页面状态。v3 start_menu全部8项通过，全量/native/Web检查仍待结束。关闭后再打开START的原作跨菜单记忆及Fame Checker返回Bag等其他菜单缺口尚未在此修正。未提交、未部署远端。

- 菜单v3完整回归真实2465通过/0失败/11忽略，193.59秒，但实机截图从BAG/POKEMON返回ROOT后全黑，拒收该版本的视觉验收，绿测不替代画面。此前“fade_y残留只是观察器过严”的判断被截图否定；全部v3源码/结果/黑屏截图保留v3-green-but-black-return。原作FieldCB2_DrawStartMenu在黑屏下重画菜单，然后FadeTransition_FadeInOnReturnToStartMenu等待场景淡入再安装输入任务；本轮补关闭→重画→淡入→解锁顺序，PLAYER/DEX/OPTION/Bag/Party统一返回，新增直接渲染/全阶段方向键吞键回归。v4新增枚举遗漏debug和测试match编译失败、v5辅助pump_menu仅等12帧导致1失败均归档；v6增至按实际root_locked等待64帧预算，9项菜单专项通过。新的完整回归/native/Web检查仍待结束。
- Safari实机审计另在关闭菜单后600→599，但球仍30、Safari仍开、位置未变：入场后最后步动画未结束即开START，关菜单才结算那一步。新版审计先自然等待完成再取起始计数；不改引擎步数。原图及协议保留，不把此归为无球/提前退场。
- volcano-v37实际terminal1，342.5秒流程/345.27秒监督，1场训练家战斗/0次全队战败；六道题原作门旗标与门动画通过并生成m25b_quiz104648字节/SHAa8474c6fafe8…，补给重返道馆后在入口(25,22)检查镜头外BLAINE而失败。blaine_battle原本先要求camera-local npc_at再walk到领袖，现仅调换先walk后检查，不跳过行走/实体验证/战斗。旧代码新2测试失败，新版30项Python通过，真正走近后无实体仍拒绝交互。assets/recreation-blaine-approach/findings.json；自然新续跑仍待启动。未提交、未部署。

- 菜单v6完整回归真实2465通过/1失败/11忽略，208.97秒：party icon clock回归在退出Party后仅等20帧即按B关ROOT，原作返回重画/淡入尚锁定，B被正确吞掉。旧图标启动/逐帧年龄断言保持，退出前按实际root_locked等待；不是放松运行时锁。实机5/6/7及Safari所有页面返回已恢复可见，但空包“No items here”残留ROOT，另补finish_return_to_root清页面消息，新断言要求ROOT消息为空。v6原图/失败/冻结源保留v6-failure-and-message-leak，最终v7仍待全面验收。
- volcano-v38实际从未改m25b私人副本→补给/重返入口→实际走近夏伯→X_ATTACK两次/正常战斗/原领奖脚本，流程176.0秒、1场战斗/0次全队战败，通过七徽章、FLAG_DEFEATED_BLAINE/FLAG_BADGE07_GET/FLAG_GOT_TM38_FROM_BLAINE与TM38x1。最终m25_volcano_badge105008字节/SHAc2512a0970ff…；native二进制18f7ffe5…是v6，不与后续v7混同。assets/recreation-blaine-approach/natural-result.json；最终稳定构建的独立检查点及重复交谈仍待复验。未提交、未部署。

- 菜单v7全量实际2466通过/0失败/11忽略，236.35秒，黄金专项及native/Web编译均退出0。自然m01/m02/m05/Safari四档真实首尾循环、Bag的B与A CANCEL、Party/Dex返回及全部17张截图复查通过：场景恢复可见、动作行正确、无页面文字残留；Safari599步/30球在页面往返保留，原作退休流程通过。assets/recreation-start-menu-navigation/natural/acceptance.json。范围不包含重新打开START的光标记忆、Fame Checker回Bag或原ROM逐像素认证。
- 夏伯三个未改自然检查点在最终v7二进制6dacbdec…独立API load/save、START/B、六题旗标、七徽章/TM38及再次交谈通过，七张截图复查；完整party/bag/trainers保留且无重复TM38，assets/recreation-blaine-checkpoints/acceptance.json。六份受保护输入哈希一致。最新release Web实际操作审计已启动，尚未以构建代替运行验收。
- earth-v39从未改m25_volcano_badge私人副本续跑m26_earth_badge，冻结源码与实际运行二进制独立记录。沿用主线选择先回答比尔NO、前往常青道馆；一之岛首次会面稍后独立推进，并非删去岛屿剧情。未提交、未部署。

- 最新v7 release Web进程实际退出0，served WASM SHA6b1b7842…匹配冻结产物；私人m01/m02/m05标题CONTINUE→START循环EXIT→Bag/Party/Dex真实返回，源与localStorage原文不变、页面错误0、17张原始画面复查通过，FPS采样59–60。assets/recreation-start-menu-navigation/web/acceptance.json；此轮不包含SAVE/reload、Safari、Bag A CANCEL或原ROM像素认证。native与Web当前菜单操作范围合并验收，其他菜单缺口仍保留。
- earth-v39真实terminal1（87.67秒监督/86.0秒流程），0战斗/0全队战败；比尔原生11段交谈并选NO完成，随后Cinnabar(5,4)准备SURF时Python pick_field_move误进dex。旧脚本用8次UP饱和重置+固定第1行，现改读取root_items的POKéMON行并复用实际cursor/锁等待，运行时保持原作循环。新增6/7行及Safari全部20个光标/锁场景，冻结旧代码17子例失败，新版31项Python测试通过。assets/recreation-field-move-menu/findings.json。earth-v40从未改原m25副本重新自然续跑，尚未据此宣布第八徽章完成。未提交、未部署。

- earth-v40真实terminal1，86.29秒监督/84.8秒流程，0战斗/0全队战败：正确选POKéMON后，ROOT淡出/加载尚未切state，下一轮再次调用menu_cursor_to而在切至party淡入时拒绝页面变化。原协议明确fade-out→load→party/fade-in；Python pick_field_move循环新增entry/locked等待，运行时不变。新延迟切页夹具在冻结v40旧函数20子例失败，修后6/7行与Safari全部40个初始光标/锁/立即或延迟切页场景通过、31项Python回归通过。其他party_lead/钓竿/VS Seeker的旧固定ROOT选择也已定位，仍待按同一原作身份/锁规则处理，未宣称全部脚本已修。earth-v41从未改原m25副本自然续验，尚待实际冲浪/第八徽章结果。未提交、未部署。

- 选择字段技能的修正已独立原生自然实测：未改m24d_cinnabar私人副本SHA796119b5…，实际步行到Cinnabar(5,4)→START→POKéMON→第5只HORSEA→SURF→原骑乘动作落在水面(4,4)，最终surfing=true、无锁/脚本/菜单，完整party/bag/trainers保留且源哈希未变。运行二进制6dacbdec…、真实进程退出0，岸边/水上两张截图复查通过，assets/recreation-field-move-menu/natural-surf/acceptance.json；不以单点入水证明整个m26。earth-v41主线仍从原夏伯存档续跑，冻结源哈希匹配。

- earth-v41同一主线进程现已实际越过前两轮菜单失败点：Cinnabar(5,4)正确进入第5只HORSEA的SURF并落水(4,4)，随后走入Route21_South；现场(4,36)、surfing=true、无锁/脚本、训练家127。进程仍活跃，未据此算完整道路或第八徽章验收；冻结12份源码与六份受保护输入哈希均匹配，diff --check通过。

- earth-v41道路检查点m26a_viridian真实生成：103897字节/SHA256abbcff7cb9c70cd14892c1275805669e35748f3408abaf8b9eb4e9fe83a1c00e，七徽章、钱包41620、全队满HP、原生比尔Cinnabar scene=2。独立私人API load/save与实际START/B、完整party/bag/trainers、原生标记/源哈希通过，两张截图复查；assets/recreation-earth-checkpoints/m26a_viridian/acceptance.json。主线同进程已进入常青道馆遇到原生训练家，尚未算第八徽章。
- 后续Python菜单调用统一按root_items动作名选择，修party_lead、field_use_item、teach_machine、cast_rod、seeker_use的固定行/重复DOWN与入口锁等待。新增耐久test_frlg_root_actions：旧脚本120子例中95误选，新版120全部通过，合计32项Python回归通过；只验初次确认动作，不替代完整道具/垂钓/重赛实机。earth-v41仍运行启动时冻结Python副本与独立6dacbdec二进制，后续编辑不归给该次主线。
- 新版party_lead独立自然实机暴露引擎缺口：从原m24d第5只HORSEA设队首成功，但现有PartyMove用remove/insert移动全队，第二次第5只实际为PIDGEY，未恢复原队序；拒收natural-party并保留原图/协议/失败数据。原作SwitchPartyMon只交换完整两只Mon、FinishTwoMonAction保留Party页并返回源槽，旧party_reorder_moves_member测试反而断言插入/关闭。新增原作交换/中间槽不变/完整Mon数据/页面保留测试正在对旧实现复现。原作换位滑动动画与QuestLog事件也需覆盖，不能把只改队序当完整复刻。未提交、未部署。

- Party SWITCH原作行为新测试对旧实现真实失败（未选中中间槽应RATTATA却为CHARMANDER），修后1项通过：MenuAction::PartyMove改为页内request、完整两只Mon交换、不移动其他槽，保留Party页并将cursor返回源槽。旧闭页pending兼容分支也改交换，移除插入语义。全量/native/Web与新二进制自然换位正在准备/验证；未据单元通过验收整个换位。原作滑动任务时序/动画及QL_EVENT_SWITCHED_PARTY_ORDER仍待实现，assets/recreation-party-switch/findings.json。earth-v41当前仍以冻结旧稳定二进制6dacbdec运行，后续修正不归给该次主线。未提交、未部署。

- Party SWITCH修改完整app真实2466通过/0失败/11忽略，193.58秒；菜单专项/native构建/Web check全部退出0，冻结源匹配。新二进制93db4497…从未改原m24d自然两次SWITCH：HORSEA到队首、CHARIZARD换回，全部完整party/bag/trainers与原源一致，两张Party页面复查，真实进程退出0。assets/recreation-party-switch/acceptance.json仅验完整两槽交换/中间槽不变/页内源cursor和原生操作；不包含滑动动画、QL事件或Web换位实机。
- earth-v41真实terminal1：693.0秒流程、7场战斗/0全队战败，m26a道路检查点已验收；常青道馆nav_to(9,2)60次重规划后仍在(6,18)，未取得第八徽章。协议保留，旧稳定6dacbdec与启动时Python冻结源不与后续编辑混同。
- 原作TryUpdatePlayerSpinDirection保留lastSpinTile穿过普通地板，遇下一箭头改向、STOP_SPINNING才停；当前引擎普通地板就清current_push，旧测试反而断言plain floor结束。新原作右侧向上Pad测试在旧实现停(19,13)、应到原生STOP(19,3)而失败。本轮保留spin_push时的上次方向跨普通地板，原作stop/新箭头优先，专项正复验。assets/recreation-spin-carry/findings.json；实际道馆箭头导航与新版本全量仍待验，不把测试修正当主线完成。未提交、未部署。

- 箭头carry专项真实9项通过/0失败（含原作跨普通地板至STOP），native构建退出0，新增get_map只读原生behaviors层，碰撞glyph不能区分箭头/停止砖。完整app/Web检查与未改m26a私人副本自然两段箭头骑乘已启动，尚未视觉或全量验收。计划从实际native地板数据复核9,2导航卡点，不用手写普通地板假设替代原作滑行。未提交、未部署。

- 箭头carry独立自然native探针真实退出0：未改m26a私人副本→原Gym门→步行(19,15)，一次UP进入向上Pad后不再输入，跨普通地板抵原生STOP(19,3)；再一次UP进入左Pad后不再输入，跨整排地板抵STOP(11,2)。实际二进制6b626c6f…、原源SHAabbcff7c…未变、完整party/bag/trainers保持，三张截图复查；assets/recreation-spin-carry/natural/review.json。全量app仍运行，故尚未合并最终验收。原生get_map behaviors确认9,2为普通0x0，卡点不能简单归为“目标本身是箭头”；需复核旧导航绕路与移动训练家位置持久化。未宣称第八徽章完成。未提交、未部署。

- 箭头carry完整app真实2466通过/0失败/11忽略，214.49秒；native构建/Web check退出0，冻结源匹配。独立未改m26a自然两段无继续输入骑乘、完整party/bag/trainers/源哈希和三张截图通过，assets/recreation-spin-carry/acceptance.json验收保持方向/新箭头改向/STOP结束及只读behavior层，不扩为完整spin sprite/转向/帧/音频或Web实机。
- earth-v42从未改原m26a副本续验道馆→第八徽章，实际native为6b626c6f…，冻结13个生产/测试文件及driver本身；nav额外只读记录BLACK_BELT_TAKASHI实际位置，不改变按键、地图、旗标或战斗。前一轮9,2目标本身为普通地板，重新实跑确认是否为旧滑行/绕路或训练家回位问题。当前仍在运行，未宣布第八徽章通过。未提交、未部署。

- 2026-10-11：earth-v42确认旧导航在原生旋转结束后继续发送旧直线段按键，越过STOP进入另一箭头并绕圈；四项可观察回归在冻结旧frlg上全部失败，修正后36项Python测试通过。get_map新增只读forced_movement，在moving短暂为false时仍保留原生强制移动控制权；箭头目标返回实际STOP落点。viridian_pads移除“只旋转一步后步行等效”的错误假设，改等待真实原生两段旋转。
- earth-v42因上述已复现的旧脚本循环主动SIGINT结束，supervisor真实terminal：1173.289秒、driver exit1；流程1172秒、2场战斗/0全队战败。JSONDecodeError发生于取消时socket响应，不归为自然引擎错误或新卡点。2026-10-11重新检查旧native PID1612168已不存在。未获第八徽章，不采用取消后的私人状态；下一轮从未改m26a原检查点继续。
- SWITCH Quest Log原作event3先写目标species再写源species。初期“无active scene”的测试失败来自错误夹具：通关前party事件不得创建新场景，不能用它证明producer缺失。修正为已有原生arrival scene后，移除producer的基线真实失败（事件为空），恢复producer后针对性测试通过。新增原作species常量提取表388项，保留旧Unown编号空隙及EGG412，不使用转换dex的数组索引。新增蛋/DEOXYS及通关前后场景启动门控测试正在运行；本轮完整app/native/Web及自然导航尚未验收。未提交、未部署。

- 本轮native species编号锚点测试通过；party专项3项通过（含真实START/Party SWITCH写event3及蛋/DEOXYS、通关前后场景启动门控）。6074项源码/资源输入冻结后Python36项通过、native编号测试及Linux构建退出0。新native9288ce92…从未改m26a私人副本进入真实道馆，经nav_to(19,3)在STOP19,3释放控制，再nav_to箭头19,2在原生STOP11,2释放控制，未继续发送旧段按键；完整party/bag/trainers和原源SHA保持，真实进程退出0、两张停止画面已复查。assets/recreation-navigation-quest-log/natural/acceptance.json仅验导航交接/两段原生STOP，不扩为全部spin帧像素音频或第八徽章。完整app/Web仍在运行，准备earth-v43从未改m26a继续；未提交、未部署。

- 本轮导航/Quest Log冻结6074项完整验收：app真实2467通过/0失败/11忽略，194.73秒；Python36项、native编号锚点测试、Linux构建/Web check均退出0，冻结输入逐项未漂移。assets/recreation-navigation-quest-log/acceptance.json验原生强制滑行输入交接/STOP重规划、真实Party SWITCH event3生产、原作388个species编号及EGG/DEOXYS/通关前后场景门控；不扩为第八徽章、全spin动画音频帧或Web实机换位/旋转。
- earth-v43准备从未改原m26a副本续跑第八道馆，native9288ce92…，冻结6074项生产/资源输入及driver；只读nav入/出记录，不改旗标、传送或存档。原m26a SHAabbcff7c…及六份受保护输入未改。未提交、未部署。

- earth-v43自然终态失败（无取消）：295.514秒supervisor、293.9秒流程、2场战斗/0全队战败；nav_to(9,2)60次重规划后在17,3。两段新导航实际通过至STOP19,3及11,2，Takashi战后最初10,4，却在camera cull/respawn后回到模板旧座10,2，导致row2堵塞。运行native为已验9288ce92…，该运行的6074项生产输入及driver已有冻结副本，之后新增Rust测试/修正不归于此轮。driver复制时checkpoints参数仍指v42文件夹，原m26a与v41/v43准备副本哈希一致且未改；路径审计earth-v43-checkpoint-path-audit.json已记录，未产生m26b/第八徽章，不归给取消的v42。
- 原作TrainerSeeFunc_PrepareToEngage先SetTrainerMovementType，再OverrideMovementTypeForObjectEvent、OverrideTemplateCoordsForObjectEvent；当前advance_sight只朝向玩家后开战，缺模板写入。新增真实native地图加载/视线接近、当前模板坐标/方向、initialCoords不变、camera cull及respawn空出row2回归，旧实现真实失败：template10,2应10,4。现补原作开战前live固定方向/方向序列及copyable reset、同map模板坐标和movement写入，保留旧live initialCoords；target正在复验，尚未全量或自然修后验收。未提交、未部署。

- sight模板target复验：模板坐标/方向与旧live initialCoords检查已过；首个after失败来自debug teleport明确保留fixture实例（cull=false），非模板修正失败。测试补显式原生respawn_objects_for_camera(true)后真实1项通过：镜头移出释放trainer，返回用新模板10,4创建，旧座10,2空。6074项输入重新冻结准备全量/native/Web；本轮修正尚未自然重跑，不宣称第八徽章。未提交、未部署。

- TrainerSight模板修正冻结6074项完整app真实2468通过/0失败/11忽略，217.06秒；专项、Python36项、native编号、Linux构建/Web check均退出0，输入未漂移。assets/recreation-trainer-approach-template/verification.json只证明当前单元/编译验收，未冒充自然第八徽章。earth-v44从未改m26a原检查点副本/checkpoints-v44续跑，native25749119c60e…及driver冻结，观察真实camera respawn坐标和row2通路；不采用v43卡住终态。未提交、未部署。

- earth-v44已自然pass：390.1秒流程/391.690秒supervisor、driver exit0，报告3场战斗/1次全队战败；首次坂木战败后实际回宝可梦中心、恢复/重新入道馆、第二次自然胜利，不补旗标或传送。完整取得8徽章/TM26/原生胜利旗标，最终m26_earth_badge SHA4582d3c0…109080字节。首次路径抵坂木面前m26b SHA bb0a6683…108576字节，Takashi camera respawn确保持10,4、旧座10,2空。
- m26b独立APIload/save/START-B验收真实退出0、两图复查，完整party/bag/trainers保持，Takashi10,4、空座10,2以及整块template bank核对通过。audit v1使用错误trainer名COOLTRAINER_M_WARREN失败，v2误要求Continue的全部template bytes不变失败；原作LoadSaveblockObjEventScripts会刷新所有64个script word，151个差异严格仅offset16..19。v3按原始header scripts计算完整1536字节预期，任何其他模板字节改动仍失败，实际通过；不将错误夹具失败归成产品缺陷或丢弃其日志。
- --write-set在白败恢复时自然重写checkpoints-v44/m26a为61dccc79…（新等级57/金钱38236），这是恢复路段输出，不是不可变初始输入。初始实际输入仍为v41原m26a abbcff7c…103897字节，另保存earth-v44-initial-source/m26a_viridian.json及路径/哈希说明，原v41及受保护存档未改。最终第八徽章独立重载/重复奖励审计正在运行；未提交、未部署。
- 当前代码实际wasm32 release构建退出0并冻结产物；Web独立browser v3正确等待标题/过渡并跨帧按键，6图复查确认title→CONTINUE→常青field→LEFT移动→7行START→B回field，60FPS/page errors0/源及localStorage保持，assets/recreation-trainer-approach-template/web-smoke/acceptance.json。前两次过早/过短按键只得到标题/过渡黑图，均拒绝验收并保留；只有favicon404及ScriptProcessorNode弃用提示，无游戏加载异常。未扩为Web完整道馆/SAVE重载/旋转/换位或ROM逐帧像素音频认证。

- m26最终第八徽章独立审计真实退出0、三图复查通过：8徽章、Giovanni defeat/TM26/火箭队hide旗标、Route22场景3、TM26恰1，完整party/bag/trainers和原作Continue script刷新以外整块模板保持。真实再次A对話原作告别文本→Giovanni离场，没有新战斗、重复TM或金钱，源SHA4582d3c0…未改。assets/recreation-earth-checkpoints/m26_earth_badge-v44/acceptance.json；native25749119…与全部冻结6074项匹配，六份受保护输入仍原哈希。本轮训练家模板camera修正合并单元/全量/native自然路段与Web基础运行验收，仍不包含原作完整训练家准备帧/强制移动取消或sprite callback逐帧等价。第八徽章完成不代表完整复刻；继续联盟/通关后/活动剧情。未提交、未部署。

- 下一段strength-v45从已独立验收m26_earth_badge SHA4582d3c0…私人副本开始，沿原作陆路常青→尼比→月见山→华蓝→金黄→紫苑/12-15号道路→浅红，止于m27a_road自然子边界；不把这一子段算为完整m27 milestone。初始输入另冻结到strength-v45-source/initial-input.json，独立checkpoints-strength-v45；native仍为已验25749119…，生产6074项及driver冻结。不传送/补旗标或混用失败状态，后续继续Safari/warden/VS Seeker原生流程和联盟。未提交、未部署。

- strength-v45已进入月见山（实际native仍冻结25749119…）；从第八徽章自然陆路推进，后续编辑不归于该次运行。
- 原作TrainerSeeFunc_PrepareToEngage还调用CancelPlayerForcedMovement→ForcedMovement_None：仅forced flag置位时解facing lock、enableAnim、将movementDirection重置为facing，并清forced flag；不清lastSpinTile。新回归首两次误用step helper（其会drain encounter到battle）导致sight_anim前置断言失败，属于无效夹具，不当作native缺陷证明。改逐帧真实UP到视线发现后，forced/nonforced实验状态夹具在旧实现真实失败：battle已开始但forced flag仍true。现补prepare调用及end helper原作方向同步，target复验中；不是自然旋转遭遇或原作完整准备帧等价认证。未提交、未部署。

- 强制移动解除修正完整验收：app真实2469通过/0失败/11忽略，191.85秒；forced专项9项/Python36项/旧Sight camera专项/native编号/Linux构建/Web check全部退出0，6074项输入未漂移。native90ee8584…从未改m26a私人副本通过两段nav原生STOP19,3/11,2、完整party/bag/trainers/源保持、两图复查、进程退出0。assets/recreation-sight-forced-control/acceptance.json验prepare解除forced gate及结束时movementDirection同步、非forced不改锁/动画/方向，不扩为完整ROM准备帧、player heldMovement门控或自然spin sight场景。
- strength-v45自然terminal1：流程537.0秒，21场战斗/0全队战败，进入Route4后nav起点(32,4)为障碍；未抵m27a子边界，不宣称m27完成。运行native仍25749119…、后续90ee强制解除修正不归于此轮。原作MtMoon_B1F warp7→Route4 warp1坐标32,5，GetAdjustedInitialDirection遇CAVE_DOOR应南向，Task_ExitNonAnimDoor向当前朝向走一格；协议显示本轮出洞朝北，实际向北走到墙32,4。因此不是起始warp坐标错误或需要导航容许墙，而是map loader无条件保留旧朝向，缺原生到达方向调整。准备以真实两图地图/warp整流程测试复现，再补原作方向规则，不挪坐标、补旗标或跳图。未提交、未部署。

- 月见山出口地图加载修正已补原作GetAdjustedInitialDirection规则（洞口/门/箭头/楼梯/梯子/明确指定及水下转换），白败按CB2_WhiteOut明确北向。真实MtMoon_B1F warp7→Route4 warp1完整传送测试旧失败32,4/应32,6，方向修后通过；不挪warp坐标或放松导航墙碰撞。追加原InitPlayerAvatar→ObjectEventTurn精灵动画检查后，方向修正版本仍两项失败：Route4动画2/应0，白败动画2/应1。现将非connection初始动画重置移至actor.place新朝向之后，保留connection动画连续性；sprite-before.log保留真实失败。6074项输入已冻结，专项/完整app/Linux/Web检查运行中，尚未自然续跑或完整验收。未提交、未部署。

- 初始动画修后map_loader两项、月见山东出口、default_warp_exit专项/Python36/Sight模板/forced/native species/Linux构建均真实退出0；完整app与Web check仍待结束。新native5898b197481f…已冻结，strength-v46从不可变第八徽章SHA4582d3c0…副本自然续跑，初始输入独立保存strength-v46-source/initial-input.json，6074项生产输入及driver冻结。实际/proc/1727119/exe哈希与构建一致，监督1726951/driver1727014/native1727119均确认在运行，最新协议位于Route2(12,61)，尚未抵旧月见山卡点或m27a。六份受保护输入哈希一致、diff --check通过；不使用v45失败终态，不宣称完整复刻。未提交、未部署。

- warp初版全量实际2471通过/1失败/11忽略，192.09秒；失败为waterfall_continue存档夹具假定从干地enter_map后仍朝北，image1/实际0。原作GetAdjustedInitialDirection普通加载默认南向，Continue应另保留存档朝向；夹具现先断言普通加载南向，再实际转北后保存，重载仍断言北向、男/女surfer图像1及dry-map清骑乘均保持。仅测试夹具改动，v1源码/日志/binary完整保留，v2全量重新冻结运行；不改生产方向规则来迎合旧断言。strength-v46继续使用冻结v1生产构建，后续测试源码不归于该运行，尚未算自然月见山验收。未提交、未部署。

- 对照原field_fadetransition.c:SetUpWarpExitTask/Task_ExitStairs另确认目的地定向楼梯回调缺口：当前start_default_warp_exit仅门/洞/普通phase10，未派发原16帧定点偏移回收、fast原地步行与camera reset/gExitStairsMovementDisabled门控。旧stair_warp_cutscene_timeline测源侧slide，不证明目的地楼梯动画。stair-arrival-audit.json保存当前源码/原始task证据，仍待独立运行时回归及修正，不扩大本轮月见山修正验收范围。

- warp-v2完整app真实2472通过/0失败/11忽略，195.63秒；waterfall/loader/月见山/default_warp_exit/Sight/forced/Python36/native编号/Linux构建/Web check均退出0，6074项冻结输入逐项匹配。v2/verification.json记录单元与编译验收；生产代码与主线v46冻结v1一致，唯一后续差异为已保存的waterfall测试夹具。当前真实主线仍在MtMoon_B1F，不提前认定出口、m27a或完整复刻。Web本轮仅编译，不借用旧版本浏览器验收；定向楼梯到达动画缺口仍保留。未提交、未部署。

- strength-v46自然已越过月见山东出口旧卡点：protocol第3906行原wait_until(control_ready,600)返回Route4(32,6)/down/overworld，随后实际继续到32,7、32,8及东向道路，不再墙内32,4。v2/natural-moon-exit.json记录原八徽章输入/实际native哈希与协议证据；主线仍运行，尚未生成m27a，不扩为整个道路或截图认证。
- 当前v2 WASM release构建及独立Chromium运行通过：实际title→CONTINUE七徽章→常青field→LEFT→七行START→B，60FPS/page errors0/failed requests0/localStorage和源未改，六张图全部复查可见，v2/web-smoke/acceptance.json。首轮QA目录错误（index同级缺firered_web.js）导致加载404/超时，归档web-smoke-v1-missing-flat-assets，按release平铺产物后重验通过；不修改产品源或掩盖原失败。临时8092server PID1739561核对命令行后停止，旧8090保持。六份受保护输入再次全匹配；未提交、未部署，不扩为Web完整主线/SAVE重载/楼梯动画/原ROM帧像素音频认证。

- 定向楼梯到达新增真实原生砖回归，旧代码在PalletTown_PlayersHouse_1F初始偏移0,0/应8,-5真实失败。现DefaultExit分派Task_ExitStairs初始化/16帧带符号1/32像素偏移回收/fast原地步行/天气淡入门控及camera恢复；到达仅锁玩家，按原task不freeze对象。源侧advance_warp_stairs地图切换后交给目标DefaultWarpExit，不再硬编码16帧通用淡入。
- 首轮after已过第一方向，后败为夹具误认玩家家2F为0x6E（实际0x6F），日志保留；改从原生warp数据找到四种真实砖，分别玉虹公寓1F(4,2)6C、2F(4,2)6E、2F(2,2)6D、3F(2,2)6F，逐帧固定native速度(16,-10)/(17,3)/(-17,-10)/(-17,3)与对象坐标不动均通过。旧timeline硬编码目标通用16f fade而50f内要求结束，修后失败归档；改原生公寓1F→2F，保留源12/16拍断言，增加真实DefaultExit偏移8,1/fast west anim10/输入锁/终点与camera释放验证。stair-target-v3六项真实通过。完整app/native/Web检查现冻结6074项启动，尚未整体验收或独立native截图；Continue/RegionMap的禁用楼梯到达producer及源侧完整动画/camera时序仍需另核，不扩为所有楼梯流程等价。
- 主线strength-v46同一实例仍用旧已验5898b197…自然推进，最新Route13(29,9)，后续楼梯改动不归于此运行。原始生产源码与二进制已保存，不改主线旗标或传送。未提交、未部署。

- strength-v46主线真实terminal0：1234.0秒流程/1237.238秒supervisor、28场战斗/0次全队战败，最终FuchsiaCity(25,32)、Charizard58级满166HP/全队满HP、钱包43652。m27a_road104044字节/SHA1606ac6d8a4f465fb720a598ccaecd2d814ba10c8943331f71dfe74693a6a2a5；旧native1727119确认已不存在。独立accepted v2 native9b14…私人API load/save/START-B实际退出0、两图复查，八徽章/TM26/TM38/SECRET_KEY、Safari关闭、完整party/bag/trainers与64模板native script刷新以外字节保持，assets/recreation-road-checkpoints/m27a_road-v46/acceptance.json。这是自然陆路子边界，不算完整m27、联盟或通关后完成。
- 楼梯修正6074项冻结完整app真实2473通过/0失败/11忽略，193.42秒；所有专项/Python36/Linux构建/Web check退出0，输入匹配，assets/recreation-stair-arrival/verification.json。仍待独立native楼梯截图与当前Web实机、Continue/RegionMap禁用producer及完整源侧Task时序，不借旧浏览器验收扩大范围。
- 下一段strength-v47从已独立验收的m27a原私人副本→Safari原生付费/走至西区→GOLD TEETH→退出→园长交换/实际Strength推石，止于m27d_warden；初始输入另保存strength-v47-source/initial-input.json，checkpoints-strength-v47独立，6074生产项及driver冻结。准备启动新已全量通过楼梯构建，不采用失败状态、补旗标或传送；未提交、未部署。

- 楼梯独立native逐帧探针已复查21/26/34/40帧：到达偏移随淡入回收、最终公寓2F(4,2)/left、overworld/无warp。重跑记录实际/proc执行二进制SHA933fe4aee576…、exit0，native-frame-probe/acceptance.json仅验目的地渲染/控制释放。首轮--spawn仅支持screenshot，script模式仍默认6,9，属无效夹具，完整保留native-frame-probe-v1-spawn-ignored；正确实验只在独立实验地图teleport3,2准备起点，再实际RIGHT字段输入，不改主线存档。
- 探针进一步确认源侧缺口：真实RIGHT入口在f2仍kind=fade/f17切图/f40解锁，而原TryArrowWarp方向楼梯应DoStairWarp；当前try_warp_facing仍调用start_fade_warp，旧合成WarpKind::Stairs测试没有覆盖这条路径。源task原锁/等待held及bike12delay、normal原地步行、priority1/CameraObjectReset2、12帧滑动（上行y前7拍不加）、固定偏移/音乐淡出门控及SE_EXIT时机仍需补齐，不能以到达图正确声称完整stairs一致。已保存原始trace与remaining-gap证据。主线v47付费43652→43152，Safari600步/30球原生访问开始，仍运行；未提交、未部署。

- strength-v47真实terminal0：487.2秒流程/488.744秒supervisor、11场战斗/0全队战败，Safari票43652→43152/600步30球，重访西区、实际退出和回中心、园长屋实际Strength推石11,6→10,6/RARE_CANDYx1，最终m27d_warden112972字节/SHAeb37463284298ac5432f59a035922c7583d6de0a3d1ba6561261c51a6738bf22。native1754287确认已不存在。
- 重要范围更正：本轮m27a输入已含FLAG_GOT_HM04和FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH，协议首状态HM04x1/GOLD_TEETH0；safari_teeth/warden_hm04会跳过已完成剧情。因此此前“本轮取得金牙/园长交换”说明过度，不能当首次拾取/交换证明，只验重访Safari与实际Strength推石/糖果。首次剧情应检查更早证据或从更早未完成输入补验，不能删旗标重演后冒充自然主线。保存result-v1-overstated-exchange.json并更正审计scope，原数值检查未放松。
- 独立m27d私人API load/save/START-B实际退出0、完整party/bag/trainers及native模板script刷新以外整块保持，已有HM04/teeth旗标保持/GOLD_TEETH0/HM04x1/RARE_CANDYx1/Strength旗标/石头10,6通过；两张图仍待复查，暂未acceptance。source-dispatch-before.log新的真实原生RIGHT入口回归明确失败DoWarp普通fade/应DoStairWarp，此时仅新增失败回归、尚未生产修正；主线冻结旧构建不混同。未提交、未部署。

- m27d独立两图复查：实际园长屋玩家11,6/石头10,6、正常七行START，现acceptance仅验重复访问与Strength推石/糖果，不误称本轮首次金牙交换。
- 回查真实sea-v35原协议确认首次剧情已在更早自然海路准备中完成：初始无teeth/HM04旗标与道具→SafariZone_West出现GOLD_TEETHx1→FuchsiaCity_WardensHouse出现FLAG_GOT_HM04/HM04x1并消费金牙，协议无teleport/set_flag/give_item/load。earlier-first-teeth-exchange-provenance.json保存行号、状态和完整协议哈希，关联此前已验m24a_kit SHAa0cea3b2…与native d49b…。因此当前重访继承已有剧情属于正常，不能重复计首次；历史路径证明不等于最新构建首次交换/原ROM逐帧认证。未提交、未部署。

- strength-v48准备从已独立验收m27d原私人副本开始VS Seeker第一切（rounds1-7，止m27e_seeker），不是全部58轮或完整m27完成；初始输入独立保存，checkpoints-strength-v48/driver/6074输入冻结。仍使用已验生产二进制933fe4aee576…，源码相比该已验构建仅多一条已知失败的source-dispatch回归（后来test-only差异单独保存），不将这条未修回归算绿测。下一步须补全实际源侧DoStairWarp任务，不绕开失败或缩减完整复刻目标。未提交、未部署。

- 定向楼梯源侧复查更正：原ProcessPlayerFieldInput读取当前砖与帧开始朝向，方向一致才TryArrowWarp；楼梯不在IsWarpMetatileBehavior自动到达warp集合。此前相邻砖立即传送的负例沿用错误前提，保留invalid-adjacent-dispatch-test.rs；修正后的valid-trigger-before.log真实复现释放按键后踩上楼梯仍错误传送。现在楼梯从standing集合移除，专用入口移至player_step转身/迈步之前，首次转向不触发。玩家家/火箭入口旧自动传送夹具改为实际站上砖后方向输入，不改变原地图坐标。
- Task_StairWarp源侧新增原锁/冻结/camera、等待玩家held（含既有turn beat）、bike下车12帧延迟、normal原地步行/priority1/SE_EXIT、12次定点slide、上行前7拍y不加、原生PaletteFade与旧BGM停止双门控，再交给已验目的地Task_ExitStairs。after-v2七项及after-v3八项实际退出0；新四种原生公寓砖验证第7/8/12拍偏移、对象坐标不动、held等待不消费bike延迟。6074输入已冻结，完整app/Linux/Web检查正在运行，尚未整体验收或当前native画面认证。雨声停止条件/跨区域preview fade特例/Continue和RegionMap禁用producer仍待，未宣称所有楼梯帧音频等价。

- 新源侧楼梯构建独立Linux探针exit0，实际/proc二进制SHAea99904ab1cc…匹配冻结产物；私人公寓1F当前砖4,2准备后实际RIGHT18帧/释放，f2源stairs phase1等待转身、f9 slide、f21 fade、f44目的地2F、f67释放控制，终点4,2/left。15/30/50/80帧四图全部目视复查，native-frame-probe/acceptance.json只验当前砖任务与Linux渲染/控制，不扩为ROM逐帧像素音频或bike/rain/preview条件。首次CLI错误给--party传值exit2完整保留v1-invalid-cli；重跑使用正确bool参数。完整app/Web仍待结果，未提交、未部署。

- strength-v48真实terminal1：1152.8秒流程/1154.436秒supervisor，6战斗/0全队战败；native1784870确认不存在。取得VS_SEEKER检查点m27ea_item后首轮奖金47988→50076，仅2088而脚本期待3528。原vs_seeker.c Sheila原六槽为base/SKIP/SKIP/SKIP/L49，slot4要求FLAG_SYS_GAME_CLEAR，当前八徽章未通关应回落baseL29；引擎native_rematch_opponent保留该原生门控。故旧练级脚本通关前假定L49是错误，不以解锁通关后队伍或虚称奖金正确修复。finding保存原源位置/失败范围；须重做联盟前自然练级预算策略，从未改已验输入续验，不采用失败终态。
- 楼梯当前第一次全量真实2467通过/8失败/11忽略，193.54秒；8失败逐条涉及旧剧情夹具踩上方向楼梯即自动传送的预期，完整日志保留，Web job尚未执行。现仅修fixture明确在当前楼梯砖补实际方向输入，公共step仍保留释放不warp语义；新helper断言原生6C-6F，不暗中改引擎或跳图。专项与后续整体验证待结束，不宣称全绿。

- 逐条修正方向楼梯剧情夹具后，fixture-targets-v4八项实际全部exit0（百货/中心/塔/火箭/西尔佛/圣安奴/训练家塔/地下通路）。同时从原field_player_avatar.c:485-499、555-564补MOVING玩家当前楼梯碰撞PlayerFaceDirection，首次只面向楼梯留原砖，下一field frame再启动warp；入口回归已覆盖该分支。塔最后一条失败由真实随机幽灵战斗占输入，诊断明确battle=true，warp图夹具改使用真实Repel+高等级队首规避随机战斗，不清战斗或放开battle锁；所有诊断/失败日志保留。v2重新冻结6074输入并启动完整验证，先前ea999截图仅归于v1生产版本，最新collision版本仍待Linux画面复验和全量/Web结果。未提交、未部署。

- 楼梯v2完整app真实2475通过/0失败/11忽略，所有专项/Python36/native编号/Linux构建/Web check实际退出0，6074冻结输入在Python后续修改之前逐项匹配，v2/verification.json。当前Linux实际binary bd78234e03bf…独立当前砖探针exit0，15/30/50/80四图目视通过，v2/native-frame-probe/acceptance.json仅验源stairs→目的地恢复/控制释放，不扩为ROM帧像素音频及rain/preview/Continue条件。
- 重赛脚本现按原native game-clear门槛验证Sheila CLEFAIRY29/2088或CLEFAIRY49/3528，同时检查对手等级与奖金，不只降低奖金阈值。最后一切及购置前按实际队首等级>=70、背包缺口原商店价格和5000路费余量续跑合法重赛，旧58轮不再冒充准备充分；不补通关旗标。候选六项（含旧实现真实拒绝合法29/2088）及生产Python41项全部通过，assets/recreation-seeker-native-gate/production-tests.log。这仅是脚本回归，完整自然重赛/最终等级/预算/联盟仍待。
- v48在失败前自然生成的m27ea_item SHA140b19d50743ad658d21f6fa29c9c6ad4ee385a40cb3830bd7ba2c6c7e02db0e、107721字节已独立当前bd782私人API load/save和START/B实际exit0，两图复查；VS_SEEKERx1+FLAG_GOT_VS_SEEKER、八徽章、未gameclear、Safari关闭、完整party/bag/trainers/仅原64模板script刷新保持。m27ea-item-v48/acceptance.json只验物品中间边界，不认可失败后终态或重赛成功。
- strength-v49从该已验物品检查点不可变副本自然开始首7轮，实际native1824576 /proc SHA bd78234e…核对live，6076输入（含新Python回归和driver）及初始文件独立冻结，运行session85245。原六份受保护输入全匹配。当前Rust/资源仍与楼梯v2冻结完全相同，后续差异只有playthrough Python及新增测试，native-source-difference.json记录。不以启动或低等级单轮宣称全部58轮/完整m27/联盟；当前Web release构建exit0，浏览器尚待复验，未提交、未部署。

- 当前v2 Web release实际构建exit0，独立Chromium exit0；served WASM冻结哈希匹配、真实标题→CONTINUE显示8徽章→Route13→LEFT可见移动→七行START→B返回，60FPS、pageerror0/failed-request0、localStorage原文与源SHA140b19d5…保持，六图全部目视复查，v2/web-smoke/acceptance.json。范围仅本版本基本网页运行/按键，不扩为网页楼梯专项、SAVE/reload、完整主线或ROM像素音频认证。临时8092 PID1826090核对cmdline后停止；旧8090不动。未提交、未部署。

- Web临时预览服务器另有favicon.ico HTTP404（浏览器附带图标请求，console/server日志保留）；游戏JS/WASM均200，未将HTTP404混称网络requestfailed或pageerror。acceptance单独记录该图标缺失，基本运行验收范围不扩大。

- 定向楼梯/普通传送/门的WarpFadeOutScreen条件补齐原跨section洞窟预览例外：当前原元数据表28条在原BPRE ROM找到唯一0x0843e9e8/16字节记录连续表，全部mapsec/type/flag头匹配C、原graphics pointers逐条读取，20洞窟/8森林，SHA d388ad749…；新extract_map_previews.py生成并--check复验，assets/map_previews.json及data map_preview模块提供精确原区域/类型判断，访问旗标不影响该原始MapHasPreviewScreen。仅表与颜色分支，不声称预览画面/任务已完整渲染。
- before.log有效受控Task_StairWarp回归旧实现进MtMoon白色/应黑色真实失败。初after随后失败来自夹具把UndergroundPath/RocketHideout误认UNDERGROUND；原map.json明确INDOOR，保留invalid-indoor-white-fixture.rs及日志，改黑色并增加原UNDERGROUND且无preview的NavelRock白色正例，不改生产规则迎合错误夹具。当前data-preview专项1项/stair9项/source-fade1项均exit0；门/普通fade在源淡出首拍重置正确颜色，避免继承上次white出口。颜色受控目的地测试不冒充原物理楼梯连接或自然ROM像素。6078源码资源输入冻结启动完整app/Linux/Web/Python43检查，尚未整体或新native/Web画面验收。
- strength-v49自然terminal1：854.1秒流程/855.750秒supervisor、0战斗/0白败。Route13原对象4为Sheila42,7；末20状态slot4均0、仅Valerie slot6=1，旧脚本未检查目标响应，反复postbattle talk直到900次耗尽，原日志/decline-loop-finding完整保存。原driver PID在准备取消前已不存在，未发送任何信号；报告更正为自然失败，不宣称人工取消或重赛完成。之后的preview/Rust修改不归于该BD冻结运行，原完整生产源码在strength-v49-source。
- 重赛脚本现在每轮读取目标native localId4字节，拒绝响应时正常充能/使用重试，接近后再次检查响应是否已过期，然后才talk；不以aggregate rematches=51或其他NPCready代替目标、不写response/旗标/RNG。加入其他NPCready不能talk及自然decline→charge/use→accept回归，生产Python43全部通过。下一轮须从不可变已验m27ea副本自然重验，当前无活动主线实例，不采用失败终态。未提交、未部署。

- 本轮preview fade完整app真实2477通过/0失败/11忽略，194.30秒；所有13个专项/Python43/Linux构建/Web check退出0，6078输入逐项匹配，verification.json；六份受保护输入也全匹配。新native实际242c934c7af6…独立两原地图入口探针exit0：Route4(19,6)真实UP/释放→MtMoon_1F源黑色，KindleRoad(15,59)真实UP/释放→EmberSpa源白色，两组56/62/100帧六图全部复查。两个acceptance仅验本版本原warp入口颜色及目的地恢复，不声称原ROM任务/帧像素音频相等；trace仍kind door且源三阶段固定16f，洞口任务分类/原完整地图预览画面与时序需继续核对。当前Web仅编译检查，不借此前bd782浏览器结果给242构建背书。
- strength-v50从已验m27ea不可变原副本启动首7轮，当前actual/proc native1844199 SHA242c934c7af6…确认live，与冻结构建一致；6079源输入含driver独立复制，脚本新原生slot4检查/拒绝后正常充能重试自然验证仍待。它启动时全量尚在运行，现全量通过；不以启动/正单元声称首轮或全部准备完成。未提交、未部署。

- 洞口源任务分派新回归：已经朝北时原实现可正常步行进入并DoWarp（before.log为pass），错误仅在首次向北转身时，late try_interactive_warp把front MB_CAVE_DOOR0x60也当MB_WARP_DOOR0x69开门，turn-before.log对初始Down真实失败。原metatile_behavior.c:110/194及field_control_avatar.c:987-1006明确只有0x69 TryDoorWarp，0x60由完成步行的TryStartWarpEventScript→DoWarp；现front分支只保留0x69，Up/Down两种真实Route4入口回归均通过。原碰撞/坐标没改，不声称普通动画门turn-first时序或整个DoWarp已逐帧等价。
- 28条原地图预览背景已完整从同一BPRE表graphics pointers解LZ77图块/32x20图块图，48原BGR555色、palette banks13-15、原横纵翻转，导出112件（28份4bpp/tilemap/gbapal/240x160 PNG）；--check逐文件重解与原字节/PNG相等，preview-graphics-recheck.json。最初错误假定BG tilemap2048，ROM声明实际1280已更正；未把错误数据渲染进游戏。28张contact sheet及4张原尺寸样张全部目视复查可见。背景资产就绪，不声称地图名窗口/森林alpha/洞窟preview及flash-transition任务已接入运行时。
- strength-v50自然terminal1：486.3秒流程/489.265秒supervisor，0战斗/0白败；目标拒绝检查已自然读到Sheila decline并正常再充能，100步时原vs_seeker_reset_pending清理task暴露mode vs_seeker/phase4/effect3，locked字段false而导航原require mode overworld立即报错，停Route13(53,12)，slot4/全部ready已清0。原native1844199确认终态不存在，失败终态不采用；之后洞口改动不归于其冻结242构建。
- Python nav现针对原expiry phase4/effect3仅推进帧等其清理结束，再取原坐标重规划，目标已到达也必须等控制回归，不按locked=false提前发送方向。不改变清理任务/随机数/模板/旗标。新增2项在原函数真实失败，expiry-before.log；修后生产Python45全部通过（含未排队方向/已到目标）。真实清理时钟及续重赛仍待重新自然验证，不能只凭fake时钟单元认定引擎task必结束。
- 当前6190源码资源输入重新冻结，洞口专项/完整app/Linux/Web/Python45检查启动。下一轮需从已验不可变m27ea输入重跑，不采用v50终态。未提交、未部署。

- 洞口本轮全量初次真实2477通过/1失败/11忽略，唯一DottedHole夹具原来只按一帧UP并假定front cave瞬间开门。现仅改测试为持续实际方向输入走上原0x60入口24,24，并断言Fade/DoWarp；CUT动画、蓝宝石盗取和仓库剧情检查保留，专项exit0。v2冻结6190输入，较v1只变game.rs测试，完整验证运行中。
- 最新a805构建独立Route4及KindleRoad原入口探针exit0，f24在真实入口格启动Fade，30/37/80帧六图全部目视复查，两个acceptance仅验私人准备的原warp事件/源黑白淡出/目的地恢复，完整preview场景和ROM逐帧像素音频未验。VS Seeker私人自然100步充能/expiry探针exit0，protocol仅press/press_sequence/step_frames/capture_frame，最终overworld/vss100/ready全清/任务结束；ready-again图复查、acceptance记录，不扩大为主线首7轮。新v51从原已验m27ea副本准备，尚未启动。不提交、不部署。

- 洞口v2完整app真实2478通过/0失败/11忽略，205.98秒；14项专项/Python45/Linux构建/Web check全部exit0，6190冻结输入与六份受保护输入均匹配，v2/verification.json。v1→v2只有DottedHole测试修改；新native SHA47032e9e0c3e…与a805先前探针为不同构建，画面证明仍限定原a805，不冒充当前Web浏览器验收或ROM时序像素音频认证。
- strength-v51从原不可变已验m27ea_item副本启动首7轮，6191输入（含driver）及全部源文件独立冻结；native1898259实际/proc SHA47032e9e0c3e…匹配完整验证产物并确认live，supervisor session90335。自然补PP/充能/decline重试/expiry等待与后续战斗仍在运行，不采用v50失败终态，不以启动宣称练级完成。未提交、未部署。

- 原预览raw背景现接入Rust MapPreviewGraphics/pixel_rgb555，28份原4bpp/32x20tilemap/48色gbapal静态嵌入、原13-15bank/翻转/5bit颜色零保留；独立example输出28张RGBA，逐像素比对ROM解码PNG共1075200像素完全一致，recreation-preview-rust-graphics/verification.json。data专项/Web check通过；仍未接入名称窗口/preview任务与flash转场，不扩为运行时屏幕完成。与v51冻结源仅新data接口差异单独记录，不归于仍跑旧47032实例。
- v51自然续跑经过Saffron护士后仍STRENGTH PP0，protocol证明初始队伍全HP满，原nurse_heal按HP满提前结束首循环，再在YES/NO把cursor0改1选NO。这是脚本治疗认证错误，未改原HealPlayerParty。新增3项护士回归，旧实现2失败/1通过；改为必须实际接受YES再跑完整护士脚本/释放控制，并在末尾检查HP和respawn，Python48通过。当前v51仍按冻结旧脚本运行，其结果不归于该修正，不中途篡改运行输入或把旧结果当新验证。独立真实护士PP续验待做。未提交、未部署。

- 新护士最终逻辑补显式script/locked释放断言，Python48再验通过；独立47032 Linux护士探针exit0：未改原m27ea副本，唯一warp API仅准备Saffron护士柜台，实际YES/剧情输入将满HP队首PP[0,8,10,34]恢复[15,30,10,35]，脚本/锁均清、overworld；前后两图目视复查，recreation-nurse-full-hp/native/acceptance.json仅认证私人柜台治疗，不冒充自然道路pitstop。原输入SHA不变。
- 当前v51冻结旧护士脚本的首场自然Sheila重赛已支付2088，47988→50076，leadL59/fullHP；它已跨自然拒绝后再充能，首7轮仍运行中。后续新护士/data源改动只归之后构建和独立探针，不能回溯给v51；原v51不作为新护士主线验收。未提交、未部署。

- 原preview地图名窗口现以FONT_NORMAL/13x2 tiles/(0,0)/palette14原索引1,4,3填充及中心x/y2组成RGB555图像；28张原背景+名称contact sheet全部目视复查，真实名称包括MT. MOON/各Chamber等，不使用HUD内部地图名。原palette14的RED索引4实际黑色，保持原色。洞窟flash graphics在BPRE唯一地址tiles138369604/tilemap138369124/gradient138369092逐字节匹配原32x64 indexedPNG、2048 tilemap、16灰阶；原white/black调色板同步导出，extract_cave_transition.py --check复验通过。
- cave-preview首版接入Door/Fade/Stairs跨原section洞窟候选、预进入地图前读取visited旗标120/40、held B仅停留阶段跳过、原flash palette count0..14及alpha16..0，最后交给默认目标入场。数据同步载入，原DMA/VBlank/音频/其他入口/森林task/QL播放仍待专项；不宣称全转场完成。native579ac2ac…三原入口/held-B探针exit0，预览/白出/原灰阶矩形/黑收/目的地及Spa九图全部目视验收，仅本构建scope。首版12项任务通过，全量session6841终态143且无final summary/result，compiler/test进程确认不存在，不算全量通过，Web job未跑。
- 继续核对fldeff_flash.c:194发现CB2_ChangeMapMain在RunTasks后还UpdatePaletteFade，首版case3/5仅一次调用，漏外层。新clock-before回归真实left16/right14失败；已补外层逐帧更新并冻结v2共6199输入，重新开始完整验证。v1画面仅归其旧时钟，不用它给v2背书；原资料名/hold/B测试通过也不扩大为ROM帧像素音频认证。当前v51旧47032主线已自然完成四场2088重赛、purse56340，首7轮仍运行，新preview/护士代码不归于它。未提交、未部署。

- preview v2 cave专项12通过/1失败，失败只在新clock夹具误以负delay=-1仍delta2而写14；原palette.c:162明确delta2+abs(-1)=3，当前正确双更新后的BG为13。保留clock-before旧16/误14日志及v2误14失败，不能把该错误预期当原作golden；现只改测试为原3步期望13，生产双更新不改，v3重新冻结6199输入启动验证session待记录。v51目前已自然六场2088，purse60516，仍冻结旧代码续跑。未提交、未部署。

- preview v3修正原delta3测试后洞窟13项全过，其余数据/楼梯/loader/warp/Python48/sight/forced/native-ID/Linux构建均exit0；全量运行session24298，最新native三探针启动（结果待核对），此前579ac单更新图不能替代新构建。v51当前native1898259实际47032保持live，后续改动逐文件difference单独记录，首7轮仍未认证。未提交、未部署。

- cave preview v3完整app真实2482通过/0失败/11忽略，14项任务全部exit0（Python48/Linux/Web check），6199冻结输入与六份受保护输入均匹配，v3/verification.json。新native实际d26dfeff38c6…三探针exit0，九图全部目视复查；MtMoon first preview f40初始化、f52停留、f173白出、f181灰阶flash、f207默认入场/f231释放，held-B f111释放，Spa不preview/f64释放。当前验收仅原map入口/数据/源码任务分支与此版本实际Linux画面，不是原ROM帧像素音频等价、硬件DMA/VBlank、完整森林/其他loader及当前浏览器认证。未提交、未部署。

- v51首七轮自然流程报告pass，1875.3秒，7战斗/0全队战败，最后Sheila paid2088后leadL60/HP172，purse62604，已自然捕获m27e_seeker 108707 bytes/SHA3e3ff2363ad35a3302ecf515715005d6fd1ddf797991608d15560c63313db0ad。协议仅press/press_sequence/step_frames/wait_until/save，无warp/flag/item/RNG/load写入。外层session90335最终143，supervisor terminal JSON缺失；native/driver/supervisor均确认不存在，因此不声称supervisor exit0，flow报告和自然落盘仍按实际记录。
- m27e checkpoint在最新冻结d26 preview v3独立API加载/START-B/保存实际exit0，全party/bag/defeated_trainers逐字段一致、原64槽template脚本刷新符合、8徽章/VS_SEEKER1/无GAME_CLEAR/资金62604/L60、原输入SHA不变；loaded/menu两图目视复查，recreation-road-checkpoints/m27e-seeker-v51/acceptance.json仅首七轮检查点。原路线护士代码仍是v51旧版，不冒充新护士自然pitstop或最终联盟准备。当前无活动主线实例，下一段必须采用已验不可变检查点副本。未提交、未部署。

- Task_RunMapPreviewScreenForest已接入跨原section/原type1的普通门/DoWarp/楼梯目的地入场，与DefaultExit并行；按入场前旗标首次120/重访40，等待weatherReady并调用原map music阶段，alpha按background++/preview--/休一帧三循环，RGB555系数和饱和截断，47帧抵达0/16后清BG/卸载，DefaultExit ready增加ForestTask已销毁条件，森林窗口代替普通map popup。B不传入该任务，不偷用洞窟跳过。forest专项6项及cave等/Python48/native构建已通过；6199源冻结，全量/Web等待session40248。
- 最新native实际a4acd244806f…ViridianForest原南入口UP/释放、全程held B版本及无preview Spa三探针exit0，九图全部目视复查；两森林task逐帧phase/timer/alpha完全相同，f40开始/f63停留/f184alpha/f231清理/f233释放，held B不能跳过。仅本版本原地图事件准备的私人实验/源码分支/画面；不同门/楼梯并行时序、硬件DMA/VBlank、原ROM逐帧/像素/音频和网页实机仍未认证。下一v52第8-14轮已从独立验收m27e的不可变副本准备6200输入，尚未启动，等完整验证。未提交、未部署。

- forest preview完整app真实2485通过/0失败/11忽略（196.01秒），全部15项任务exit0、Python48、Linux构建/Web check；6199冻结源与六份受保护输入均匹配，recreation-forest-preview-runtime/verification.json。新v52从已验m27e不可变副本启动8-14轮，6200输入/全部源及driver独立冻结；native1974326实际/proc SHAa4acd244806f…匹配验收构建并确认live。为独立观察长任务，supervisor1974319/driver1974320通过nohup/setsid运行，启动命令已正常exit0，不依赖旧session90335；尚未完成新段/新护士自然路线验证，不采用任何失败终态。未提交、未部署。

- v52第8–14轮自然续跑终态exit0，1942.67秒、7战斗/0全队战败，m27e_seeker2 SHA ae936ba15a4c772c9ffdedd372c3c024bbacd250317272dccc0d1364a8a1c5d9，Route13资金77220/喷火龙L60。独立a4acd244…实例API加载/START-B/保存通过，队伍/背包/训练师完整一致、64槽模板仅原Continue脚本刷新，loaded/menu两图目视验收；recreation-road-checkpoints/m27e-seeker2-v52/acceptance.json。自然Saffron护士观察满HP172的STRENGTH PP7→15，新治疗逻辑已在道路实跑恢复PP。第15–21轮v53从不可变已验副本启动，6200输入独立冻结，不能把正在运行段计作完成。
- Web debug构建通过，但make serve因8080已有用户地图编辑器而绑定失败；独立临时8082的debug探针43 FPS，alpha命名截图实际仍全预览，不认证渐隐截图。随后release build exit0，重新服务release JS/WASM并验SHA；release实跑60 FPS，无pageerror/requestfailed、私人localStorage输入未改，八图全部目视验收，alpha图确实同时含森林预览与目的地图。recreation-forest-preview-runtime/web-forest-release/acceptance.json仅认证私人原入口CONTINUE/UP/held-B/菜单浏览器流程，不扩成原ROM帧像素音频或Web SAVE/reload。favicon404/ScriptProcessorNode弃用警告单列；仅停止自己临时8082，用户8080及旧8090保留。未提交、未部署。

- 原TryDoMapTransition在洞窟预览优先条件之后，外部8类mapType→UNDERGROUND必须调用FlashTransition_Enter；此前Spa直接DefaultExit缺失该动画。现新增独立FlashEnterTask，保留Enter_0一帧任务切换、Enter_1原图块/调色板、Enter_2 count0,2..14 palette切片、Enter_3 alpha16..0及零帧才恢复FieldCB；无B/120或40预览停留。Door/Fade/Stairs目标统一选择，洞窟preview仍优先；共享原RGB555灰阶绘制，不替换成自造图片。source模块与game差异仅归新构建，v53仍运行冻结a4acd244…，later-source-difference.json列明2份源变化。
- generic flash v1专项3通过，全量2488通过/0失败/11忽略、7任务exit0；复核CB2_DoChangeMap的PLTT+2清空和WarpFadeOutScreen白出后，补Enter_0/初始化前保留白backdrop。新像素测试v2误断言黑bank0立即有黑像素、v3误断言首palette0写立即改变可见像素；均保留失败log。实际原图块使用bank14，index0不代表可见改变，已修正测试预期而不改原palette序列；最终v4专项4/cave/forest/warp/Linux构建通过。完整v4外层session18071终态143、无final summary，verify/cargo/test均确认不存在，不能算全量通过；只补跑full-app/Web check，nohup/setsid监督记录actual child PID和终态，尚待结果。
- v4 actual/proc binary SHA425c6e1d3055098687e2b0b1650e4d0846af162263c5d7273ea63afee3582ecb，原KindleRoad入口实际UP/release、持续B、MtMoon预览优先三个私人探针均exit0，九图全部目视验收；Spa f40初始flash/f51 alpha/f68DefaultExit/f92释放，同绝对帧normal/held-B任务与warp在149共同帧一致。recreation-generic-flash-enter/v4各acceptance.json仅原入口/源码分支/当前Linux画面，不扩为自然主线、原ROM逐帧像素音频、硬件DMA/VBlank、FlashExit/其他loader或新Web实机。六份受保护输入未改。目视还确认普通地图条仍显示内部名（Spa长串、MT MOON 1F），需按原map_name_popup.c GetMapName(regionMapSectionId)修复，不把当前地图条算完整还原。未提交、未部署。

- 补跑监督脚本首次因QA脚本单行with展开缩进错误未启动（retry-launch-syntax-failure.log保留）；修正并compile验证后以Popen(start_new_session=True)真正分离启动。supervisor2044211/cargo2044224实际/proc存在，full-app-retry.log正在输出测试；不是依据启动意图认定运行。尚无终态，不认证全量。

- generic flash v4分离监督补跑正常终态exit0：full app实际2489通过/0失败/11忽略（224.21秒），Web check exit0，连同已过专项/cave/forest/warp/Linux共7任务、6199源hash匹配；recreation-generic-flash-enter/v4/verification.json。此前中断143与监督脚本首次缩进失败日志保留，不用旧v1或缺汇总结果代替新全量。
- 地图名称条改为原GetMapName(regionMapSectionId,0)+signed floorNum：EmberSpa为EMBER SPA、MtMoon各层均MT. MOON（原floorNum0），Silph明确1–11F、RocketHideout B1–B4F，Celadon百货屋顶为CELADON CITY ROOFTOP；窗口按原floor0/普通floor/127屋顶分别112/152/176px，正常字体原宽度居中。不由内部文件名推断楼层。ROM唯一gMapGroups 0x083526A8沿43组遍历425个完整28-byte地图头，所有layout指针及12-byte尾部与原数据一致、其中21个非零signed楼层；verify_map_popup_headers_rom.py同时核对index与meta，ROM SHA1不变。
- converter convert_map/write_index现在导出floor_number；425份meta补原楼层及旧缺失allow_escaping字段，全部来自已ROM匹配原地图头。metadata-differences.json证明除此两字段未动；runtime index旧字段值逐项不变，仅加floor_number。实际converter write_index重导出425行语义/最终字节一致，converter-check/verification.json。现有GameMap缓存附加signed floor字节，不改变地图音乐/权限等既有接口。
- 最新6201源冻结、全hash及六份受保护输入匹配；三项banner专项（含425名称适配原宽度）/ROM头校验/Linux build/full app/Web check全部exit0，完整app实际2491通过/0失败/11忽略（196.70秒），recreation-map-name-popup/verification.json。实际/proc native SHA56a3a0279dcbbee345080dfa5384b9cb5374bdb6049c95e97df94fa461c50521，原Spa/MtMoon/西尔佛楼梯/百货屋顶楼梯/火箭基地地下楼梯五私人入口通过真实held方向，八图全部目视验收：正确名字、楼层及扩宽窗口。仅当前原头数据/源码条件/私人原入口画面，不扩为425张逐图渲染、原ROM逐帧像素音频、完整Popup DMA/reshow/QL时序、新Web浏览器认证或自然道路存档。
- v53仍实际supervisor2021361/driver2021362/native2021365 live，冻结a4acd244构建；已自然第15–18场支付2088四次，资金85572、队首L60；第19场一次自然拒绝后充能重试，15–21段尚未结束。后续popup源差异429个已另存strength-v53-popup-source-difference.json，不回溯归属当前旧实例。联盟、通关后/活动、FlashExit等未完成；未提交、未部署。

- 原Task_FlashTransition_Exit_0..4现接入Door/Fade/Stairs统一目的地选择：洞窟preview优先后，UNDERGROUND→原8外部type走Exit任务；Enter任务保持，U→U无泛用flash。Exit初始保留TO_BLACK backdrop、原tile/14bank、palette[8..15]8色、EVA逐写0..17（硬件实际clamp16，但不省略17帧）、8次递减长度palette片段、bank0变白、8-count hold至下一零检查帧才返FieldCB。共享RGB555渲染补目标backdrop16系数及31饱和；black目标时原Cave/Enter像素算法不变。森林候选预入场保存，但只在DefaultExit开始推进，防CB2_ChangeMap期间提前启动Field case12；该延迟夹具是源码条件组合，不冒充原作真实U→forest事件。
- 首次专项编译仅新增测试把legacy fade_color tuple误写FadeColor enum而失败，target-tests.log保留；修正测试为(1,1,1)，生产时序不改。四项Exit专项（原Spa出口/B输入锁、17帧系数/片段/白hold、8种反向type表、pending forest门控）通过。最终6201输入全部冻结/hash及六份受保护输入匹配，八任务flash/cave/forest/defaultWarp/MtMoon/Linux/full app/Web check均exit0，完整app实际2495通过/0失败/11忽略（197.58秒），recreation-generic-flash-exit/verification.json。
- actual/proc native SHA f5a62ce27b38b5e7acc191ecd11052f3092235d4c3e91bdd5c00b4b163db3df0：原Spa出口DOWN/持续B、MtMoon东口UP、MtMoon U→U及Spa入口五私人原事件探针exit0，13图全部目视复查。Spa原起步更早，flash f32初始化/f52palette/f61白hold/f70Default/f110释放；东口f40/f60/f69/f78/f118释放，不能硬套同一绝对帧。normal/heldB在159共同绝对帧flash+warp状态完全相同；U→U全程无flash。scope仅此源码分支及当前原入口实验，不是原ROM逐帧/像素/音频或hardware DMA/VBlank，也未覆盖Fall/Escalator/Continue/QL等所有loader或新Web runtime。
- v53自然15–21轮完整终态exit0（1978.72秒）、7战斗/0全队战败，m27e_seeker3 108696bytes/SHA52503c14f4c4a65a1ef59dc703a3f3e59045fab55a6134ccc409cb7097e8e6d4，Route13(41,7)、资金91836、喷火龙L61/HP171/174。自然协议step_frames6632/press4478/press_sequence723/wait_until112/save1，无warp/flag/item/RNG/load调试写入；strength-v53-protocol-audit.json。独立已验popup56a3构建API加载/START-B/保存正常exit0，队伍/背包/训练师完全保留、64槽template仅原脚本刷新、八徽章/noGAME_CLEAR等通过；loaded/menu两图目视验收，recreation-road-checkpoints/m27e-seeker3-v53/acceptance.json，不扩为联盟准备完成或原title SAVE/CONTINUE。
- v54从已验m27e_seeker3不可变副本启动22–28轮，6202源/driver完整独立冻结，supervisor2078687/driver2078689/native2078699 actual/proc f5a62ce…确认live，strength-v54-live-start.json。当前段尚未结束；联盟、冠军、通关后与活动全验证及上述loader/原帧像素音频仍待。未提交、未部署。

- 森林原Task_RunMapPreviewScreenForest case1会独立调用FadeInFromBlack，原实现只继承DefaultExit fade；现在优先级0森林phase1在Exit任务推进前重置Black/delay0，并设置天气palette state1。实际红测试before.log证明继承White/delay3夹具失败，修复后森林9项专项通过；这是源码条件夹具，不冒充原真实White→forest入口。6201源输入hash匹配、六份受保护输入不变，forest/flash/cave/defaultWarp/Linux/full-app/Web check七任务均exit0，实际2497通过/0失败/11忽略（197.26秒）。recreation-forest-fade-restart/verification.json；actual/proc native 0a2908e5fdb7211328140de82ed17948b05700ba2955acd146b49a2bf33083ab。
- 当前Linux原SouthEntrance UP/release、持续B及Spa非预览三个私人探针exit0，九张关键图实际目视复查，森林名称/完整图/混合/最终恢复正常；normal与heldB在319共同绝对帧任务+warp一致。当前森林phase0 f40/phase1 f41/phase2 f42/phase3 f64/phase4 f185/phase5 f232/卸载f233/释放f234。此验收不等于原ROM逐帧或新Web浏览器验收。
- 新增独立mGBA原ROM森林实验：原ROM/state复制到rom-lab，在Pallet实际门运动期间只写私有pending warp destination以准备Route2_SouthEntrance(7,2)，随后实际UP/release进入森林；不写flag/item/RNG/task数据，不修改原输入、不归属自然主线。原任务地址0x03005108/callback0x080F83D1被只读捕获；step102 phase0、104 phase1、105 phase2、121 phase3、242 phase4、289 phase5、290销毁。38,400像素完整预览（含名称）RGB555全部与当前native一致；原step103–122的20张淡入图按原signed BlendPalette公式逐像素匹配，系数16→0每帧一步。持续B step30–280的第二次原ROM捕获400帧task/map/position/BLDALPHA全相同。rom-lab/acceptance.json、fade-pixel-oracle.json、held-b-comparison.json及evidence-manifest.json保留实际证据。
- 原ROM对照同时证明当前保真仍不完整：WEATHER_SHADE phase2等待原16帧、当前22帧；原FadeInScreen_RainShowShade按天气counter逐帧16步，不等待普通PaletteFade finishing tail，下一步须移植正确天气淡入路径而非缩短全局fade常量。原DMA phase0占2帧、同步资源桥1帧；原phase5 data[1]为2而当前debug timer0（另存cycle）。121帧严格停留与47帧全部alpha对逐项一致；原loader起步绝对帧不同，不能认定整体逐帧通过。联盟、冠军、通关后/活动、其他loader/Popup/weather gamma完整路径、音频/Web/所有平台仍待；未提交、未部署。

- 原ROM森林天气差异已修正：DefaultWarpExit及森林phase1现在按原地图头weather选择独立WeatherFadeIn计数。rain/snow/shade/drought原fadeScreenCounter16步，不等待普通PaletteFade尾帧且忽略door delay；horizontal fog保留额外一零检查调用，普通天气仍走原调色板路径。这里只接入本阶段DefaultExit/森林回调，其他FadeScreen/script/loader及天气渲染不扩为完成。新增真实Route2入口回归红测试before.log第1帧0.875 vs原0.9375失败；修复后phase2严格16帧、系数16..0，森林10项专项全部通过。Forest data[1]直接承担3-step alpha cycle，phase5 timer现在原值2，去掉旧隐藏cycle导致的诊断差异。
- maps/index425行新增weather，GameMap缓存读取原weather字串，converter write_index导出同字段；实际执行converter函数重导出，所有旧字段逐项不变。原完整28-byte map header验证器额外直接读+0x16 weather，425个ROM/meta/index天气字节完全匹配。6201构建输入hash及六份受保护输入全部匹配，weather头/天气clock/forest/flash/cave/defaultWarp/Linux/full-app/Web check九任务均exit0，完整2499通过/0失败/11忽略（201.25秒）；recreation-forest-weather-fade/verification.json。actual/proc native SHA95258398738222d6a26c7c475f8a3422ca8271915ea82dcf868f833441e8daf2，五私人原入口（常磐森林/持续B/Spa/树果森林/标记树林）exit0，15张关键画面实际目视验收。
- 新原ROM树果森林与标记树林实验分别准备BondBridge(12,7)/GreenPath(63,11)，只私有pending destination写入，原入口真实UP进入；最初UP18帧到达arrow但未触发原warp的实验完整保留，后续独立arrow-held实验UP40进入成功，不冒充最初捕获成功，也不把port UP18可触发行为当原输入时序一致。常磐/树果WEATHER_SHADE phase2原与当前都16帧，标记树林WEATHER_NONE均22帧。按phase2起点对齐，17+17+23共57张fade截图、每张38400像素RGB555逐像素全一致；三处严格121帧hold/47帧混合及141组alpha+timer逐项一致，phase5 timer2及下一帧销毁均匹配；normal/heldB在319共同绝对帧任务+warp一致。audit.py实际重读截图/trace/源hash执行通过，不能用相对对齐结果冒充绝对warp/loader帧一致。
- 当前保真剩余证据：原DMA phase0两帧、同步桥一帧；原arrow warp输入继续按UP的处理尚与port不同；最终场景原ROM shade比port暗，field-comparison-contact.png实际目视对照且field-pixel-differences.json记录三场完整画面差异。下一步须按原BG/OBJ bank gamma类型补天气色彩变换，保留预览/UI GAMMA_NONE，不用统一画面压暗代替原规则；普通场景仍有tile/sprite动画与未对齐NPC RNG等差异，不认证混合阶段逐像素一致。当前Web只编译验证，无新浏览器实机；联盟/冠军/通关后/活动与全平台交付仍待。v54旧f5a62ce实例实际live，已6次自然支付、资金104364/L61，最后一场自然拒绝后充能重试；本段尚无新checkpoint/终态。七份新源差异独立记录live-main-source-differences.json，不回溯归属旧实例。未提交、未部署。

- 天气正gamma按原BG/OBJ palette bank类型接入实际地图tile、门动画和对象绘制；新增field_weather模块及六份原ROM调色板夹具。保留UI/preview与原ALT前三级，天气slot12与preserved palette区别处理；当前只以地图头weather为目标，脚本动态天气、negative drought、fog及全部反射/天气对象路径尚未完成。真实森林tile红测试先证明颜色[115,205,164]与原[90,165,132]不符；首次新增测试编译类型错误保留before-compile-error.log，修正后专项通过。6209生产输入冻结/hash与六份受保护输入匹配，10检查任务全部exit0，完整app 2502通过/0失败/11忽略，recreation-field-weather-gamma/verification.json，Linux binary SHA50f20839b9d7035cb25c12b811e0c98e3a6e3d946316d41965a6142ac288249b。
- 原ROM只读unfaded/faded/hardware palette对照1536个RGB555颜色全部匹配。五私人原入口native探针exit0，15图实际目视检查；常磐/树果森林各38400像素完整最终场景0差异，标记树林仍4295差异，不扩为全地图完成。57预览fade图、141组timer/alpha继续匹配。混合阶段94帧独立模型校验分别证明port匹配5bit模型、mGBA 0.10.3 RGB888构建匹配8bit模型；保留官方源码与commit，不将两个模型分别通过冒充双方直接像素一致或物理硬件认证。原DMA phase0两帧 vs同步资源桥一帧、arrow入口继续UP、绝对loader/音频时序仍待。
- 当前冻结gamma源独立Web release build及wasm-bindgen均exit0；原入口私人存档浏览器实机验证Title/CONTINUE/UP进入森林/持续B/真实混合/最终场景/START-B，八图实际目视验收，60FPS、无page errors/failed requests、localStorage未变。recreation-field-weather-gamma/web-forest-release/acceptance.json；不扩为Web SAVE/reload、自然主线、所有地图或原ROM像素音频时序。仅自有8082服务器已停止，未触碰8080/8090；正式网页未部署。
- v54自然再战22–28轮终态exit0，7战/0全队战败，m27e_seeker4 SHA4a7db5230f52d22658def075d86342d0bf145369861ec14f1494d9960a73100d，喷火龙L61、资金106452；独立存档加载/菜单/保存及数据保留通过，两图目视验收。v55自然29–35轮终态exit0，7战/0全队战败，m27e_seeker5 SHA2d714c8b065d16426e5217f22ef3432263545534040f9e61c8f20bc30b7f9cd7，Route13(41,7)、喷火龙L62、资金121068。协议仅自然/read/save，无flag/item/RNG/warp/load调试写入；最新gamma独立加载/START-B/私人保存检查队伍背包训练师完整保留、64模板仅脚本地址刷新，loaded/menu两图实际复查，recreation-road-checkpoints/m27e-seeker5-v55/acceptance.json。此主线仍由旧weather-fade构建产生，不归属后来的gamma实现。
- v56从该已验存档不可变副本启动自然36–42轮，6210输入（6209生产源+driver）完整独立冻结；supervisor2179486/driver2179487/native2179494以/proc确认当前gamma SHA50f20839…live，strength-v56-live-start.json。本段尚无终态；L62/资金121068不足既定联盟准备门槛，联盟/冠军/七岛通关后/活动、完整天气/动画/音频和全部平台仍待。未提交、未部署。

- 标记树林最终画面4295差异已定位并修复：GameMap::from_files将初始border_w/h写死2x2，而原layout是3x2，导致东侧边框树冠/树干错拼。现在初次加载使用现有原layout表中的border_width/height，保持默认layout_id一致；适用于常磐森林、树果森林、标记树林及狩猎地带四区共七个3x2地图头，其他418个2x2地图头尺寸不变。新增真实标记树林边缘坐标回归before.log先失败(2,2) vs(3,2)，修复后通过；现有all-default-layouts测试追加425图负坐标完整一周期边框核对。原ROM gMapLayouts 0x0834EB8C按每个原layout指针读取完整尺寸和border bytes，425地图全部与table/meta/map border一致，rom-border-oracle.json。
- recreation-map-border-dimensions/verification.json：6209输入完整冻结/hash及六份受保护输入匹配；data-tests/Linux build/full-app/Web check四任务exit0，数据层502通过/0失败，完整应用2502通过/0失败/11忽略（207.41秒）。实际native SHA20d2533c41d1b3bfa67a1598360a280071982b64d9c03dcc772b7fab69e24115，独立GreenPath原入口实际UP/release进入标记树林探针exit0；预览/实际alpha/最终画面及原ROM对照四图已目视验收，最终38400像素RGB555全部匹配（旧4295差异→0）。此验收仅初次边框加载、425数据及这一私人原入口完整最终画面；不是425图逐图渲染、全部原loader绝对帧/音频、当前新Web浏览器或自然v56验收。未改图像素材或原ROM。
- v56自然36–42轮仍实际native2179494 /proc确认live，使用此前已验gamma SHA50f20839…；仅只读主协议观察已到Route12、L62/资金121068，本段尚无新终态或checkpoint。后续边框两份生产源差异另存strength-v56-border-source-differences.json，不回溯归属在途旧实例。联盟/冠军/通关后七岛/活动、天气脚本/fog/drought、剩余动画/转场/音频及其他平台仍待；未提交、未部署。


### Scripted field weather acceptance (2026-10-11)
Saved weather now follows setweather/resetweather/doweather, persists through save/Continue, and drives positive gamma and incoming fades. Legacy saves fall back to map headers. Frozen 6212 inputs: data 502 passed; app 2507 passed / 11 ignored; eight checks exited 0; native SHA256 a381363ba1768dfc96989c7f3db0fb6302297eb6006d8753ec7d0be0df43b956. Liptoo original-ROM palette: 512 colors matched; native frame 300 and original step 300 matched all 38400 RGB555 pixels. Private native Continue preserved party/bag/trainers; opening START only added FLAG_OPENED_START_MENU. Isolated current Web Continue and reload: six reviewed images, 60 FPS, no browser/loading errors. Web SAVE UI and full weather particles/finish/connection timing are not certified. Failed compilation/fixture/CLI-save attempts retained in assets/recreation-scripted-field-weather; audit.log passed. Natural v56 used its frozen older 50f208 binary, independently of this stage.


### 2026-10-11：用户回报的电脑、开场与移动问题

卧室/玩家 PC 恢复原作 13x6 瓦片小窗：ITEM STORAGE、MAILBOX、TURN OFF；道具子菜单恢复 14x6 瓦片窗、WITHDRAW ITEM、DEPOSIT ITEM、CANCEL，以及下方原作对话框。移除占位 Pokémon storage/heal 根选项。原版 ROM 的两个窗口正文与当前 Linux 截图 RGB 像素差均为 0；满邮箱和其它存储页仍需后续完整验收。

女性训练家卡片崩溃来自女性单银行调色板起点错读为 256；改为五套 48 色之后的起点 240，覆盖男女与 0–5 星绘制。开场性别传入命名页，女性小人为 LEAF；补回玩家姓名确认后的孙子/劲敌介绍与劲敌立绘。原版 BOY/GIRL 选项出现时没有立绘，确认后才显示主角。YES/NO 姓名确认、预设姓名选择、立绘过渡时序及命名小人动画尚不宣称完整原作一致。

已有 main 的脚下楼梯输入、出门 held walk、图鉴解锁条件在新构建实测通过：实际上楼后立即向对应楼梯方向返回、出门停在 PalletTown (6,8)、完整女性开场后 START 无图鉴/宝可梦未解锁项。未用坐标补丁、更改玩家存档或修改正式网页。

证据：assets/recreation-user-pc-door-card；冻结 6213 输入，Linux binary SHA256 9050c1e96c18adb5a185ca06709110221358c6a5d4b1864c149d6d22e981d273；12 张最终原生截图已目视审查；Linux 构建及 Web 编译检查退出 0。当前套件 2510 通过 / 0 失败 / 11 忽略 / 1 过滤，退出 0、194.03 秒；过滤的既有慢测在前一轮完整套件已通过，其后只更正卧室 PC 测试驱动（last-fixture.diff）；更正后的卧室测试独立通过。失败与中断日志保留：最初楼梯测试误用右方向（楼上应左）、性别图片取样误取透明像素，以及电脑测试无对话时连续 A 自动进入子菜单。第二次完整测试 exec 会话以 143 结束且无结果，已保留并由监督进程重跑，不计通过。

自然主线 v56 独立使用旧冻结 50f208… 程序完成第 36–42 轮：terminal 0、7 胜、0 全队失去战斗能力回城；m27e_seeker6 在 Route13 (41,7)，CHARIZARD 62、135684 钱，SHA256 3e6bb22ac65aa07c2f19a6f1d10517977abf7929a19c264600356fbf50dc3a6d。尚待独立读档验收后进入 v57；这些用户 UI 实验不归入自然主线。完整复刻目标保持进行中。

### 2026-10-11：开场姓名确认和劲敌预设姓名

对照原作 oak_speech.c/menu.c 与 new_game_intro.inc：玩家和劲敌姓名确认增加 YES/NO、不循环游标、B=NO、打印完等待后才允许回答；玩家 NO 返回对应性别命名页，劲敌 NO 返回原作重复提问和预设菜单。劲敌菜单为 NEW NAME/GREEN/GARY/KAZ/TORU，五行循环、B 无操作；支持预设和键盘输入，空劲敌名回退 GREEN。孙子介绍末段打印完成后立绘/平台以每回调 2 像素向右移动 60 像素，再显示菜单。原作 Right… 文本已修正；记起劲敌姓名与玩家冒险收尾拆为独立立绘页面。

证据 assets/recreation-intro-name-confirmation：最终开场相关测试 22 通过，确认/重试/预设分支测试 1 通过，Linux debug-server 构建与 wasm32 Web 编译检查退出 0。私有 fresh newgame 实际输入走完女性命名、YES、介绍、GARY 预设、B 重选、GREEN 确认、劲敌记名、玩家收尾、卧室菜单和女性卡片；六张新分支截图已目视检查。初次原生驱动因构建未启用 debug-server 失败，日志记录；启用该 feature 后重跑终端退出 0。

当前阶段未声称逐帧或全开场等价：确认菜单创建回调边界、默认主角名字的原作 RNG、立绘淡入淡出/缩小离场、命名小人动画与 Web 实机仍待验收。自然主线 v57 使用独立冻结程序继续，第 43–50 轮驱动和 native PID 3123062/3123930 本轮实际 ps 验证存活；不把私有开场探测计入自然主线。v56 检查点已独立当前程序读档通过，证据 assets/recreation-road-checkpoints/m27e-seeker6-v56/acceptance.json；队伍、背包、训练师和徽章保留，原检查点未变。完整复刻目标继续进行。

### 2026-10-11：命名界面行走图标

原作 NamingScreen_CreatePlayerIcon 启动 ANIM_STD_GO_SOUTH（3/0/4/0，每帧图片持续 8 回调）；劲敌使用 naming_screen/rival.png 的专用图像和调色板（0/24/0/32 tile offsets，对应 0/3/0/4，每张持续 10 回调）。当前图标改为按这些图片编号和时长循环，淡出透明掩码也读取当前图片。新增专用 rival.bin，并在 converter 的提取和 Rust 生成步骤中保留可再生成入口。

证据 assets/recreation-naming-avatar-animation：原 ROM 私有命名状态采集 40 帧，新 Linux 程序男女及劲敌分别采集动画循环、接触表已目视检查；RED 角色矩形 (48,21)-(64,53) 的 40 帧按循环相位对齐、GBA 5-bit 色精度比较差为 0。首轮把原生图片编号当作 SpriteSheet 内部帧号，造成部分帧透明；首轮截图与非零对照保留于 first-*，修正为 ObjectPictures 按图片编号读取后重新构建与采集。全循环可见性测试覆盖男女及劲敌，命名相关测试 16 通过、0 失败；Linux debug-server 构建和 wasm32 Web check 退出 0。

该证据仅证明指定 RED 图标区域的原作逐帧匹配，以及男女/劲敌的原生动画实际运行。女性和劲敌尚未完成原 ROM 同帧对照，默认主角姓名 RNG、开场立绘过渡/缩小退出、Web 实际运行继续待做。自然主线 v57 的冻结程序保持运行，本轮实际验证 PID 3123062/3123930 存活；未修改自然存档或正式网页。完整复刻目标保持进行中。

### 2026-10-11：开场默认姓名规则

IntroScene 接入游戏的 EncounterRng。进入玩家命名页前，从原作 FireRed 男/女各 19 项候选表单次 Random()%19 选择并写入目标姓名；键盘仍为空。确认空字符串或全空格时保留已选目标姓名，实际输入继续沿用原作保留前后空格的规则；NO/B 返回玩家命名页重新抽一次。劲敌 NEW NAME 进入键盘前写入 GREEN，空输入保留该名字；预设选择不消耗随机数。原作女性候选表也包括 RED/FIRE，不能以女性随机抽到 RED 判断性别图片错误。

证据 assets/recreation-intro-default-names：从原始 oak_speech.c 和 new_game_intro.inc 独立解析候选表作为测试输入，1024 个男女 seed 案例验证单次 LCG 状态、候选索引、每性别 19 项覆盖、空格保留和重试恰好再消耗一次 draw。最终开场相关测试 23 通过、0 失败；Linux debug-server build 与 wasm32 Web check 退出 0。私有 Linux fresh newgame 实际空名确认 RED、B 返回女性命名、重试空名确认 SEDA，随后完整劲敌流程和卧室菜单/女性卡片均走通；四张分支截图及接触表已目视检查。首次编译暴露旧测试调用未补 RNG 参数，已适配，失败日志保留，不计通过。

仅接受候选表与命名 draw/保留/重试规则。尚未证明原 ROM 同帧初始 seed 或全局 VBlank Random 调用时序；立绘淡入淡出、最终缩小退出、女性/劲敌命名动画原 ROM 同帧对照、Web 实际运行仍待完成。自然主线 v57 本轮 ps 验证 driver/native 3123062/3123930 存活，冻结程序及自然存档未改。完整复刻目标继续。

### 2026-10-11：女性/劲敌图标原 ROM 对照，姓名确认位置与行距

从原版 intro_gender 状态的私有副本实际选择 GIRL，经玩家命名确认、孙子介绍和 NEW NAME 进入劲敌键盘。命名角色矩形 (48,21)-(64,53) 在 GBA 5-bit 色精度下对齐循环相位：女性 40 帧、周期 32，劲敌 48 帧、周期 40，整段像素差均为 0；原版采集接触表已目视检查。证据 assets/recreation-naming-avatar-animation/female-rival-rom-acceptance.json。最初驱动少按一次玩家姓名提问的 A，仍留在介绍页，随后补齐真实输入重采；错误序列不计通过。源 gender 状态与私有副本哈希相同，未改源状态或 ROM。

原版 CB2_ReturnFromNamingScreen case 6 让玩家/劲敌 BG2 x=-60、平台 OBJ x offset=+60。玩家命名返回的确认立绘/平台此前居中，现在也恢复到右侧 60px。原作 YES/NO 由单段文本加 newline 绘制，FONT_NORMAL maxLetterHeight=14；预设姓名的显式行距则为 16。修正 YES/NO 的 NO 文字和游标偏低 2px。

证据 assets/recreation-intro-offset：玩家确认 YES、NO 选中、劲敌预设的上方矩形 (0,0)-(240,112) 与原版静态画面在 GBA 5-bit 精度下像素差均为 0；对照接触表与 NO 原生截图已目视检查。首次静态对照的 70 个非零像素保留 first-static-comparison.json，集中于 NO 字符行距，修正后重采结果为 0。最终开场相关测试 23 通过、0 失败，Linux build 与 wasm32 Web check 退出 0，私有完整女性开场/重命名/劲敌/卧室流程通过。

本次证据不覆盖完整开场过渡的逐帧时序、初始 RNG/全局 VBlank Random 时序、收尾缩小离场或 Web 实机。自然主线 v57 driver/native PID 3123062/3123930 实际存活，日志进入 round 48/50、money 148212、CHARIZARD L62；观测协议仍有实际 right/step_frames 请求与回应，不接第二客户端或更改自然存档。完整复刻目标保持进行中。

### 2026-10-11：姓名确认菜单时序；v57 终端验收并继续 v58

对原 ROM 和当前 Linux 私有新开局逐帧采集姓名确认。默认 MID、不按键等待时，以文字窗口与最终内容首次一致作为最后可见字符帧、以确认窗口首次一致作为菜单出现帧：原 ROM 170→200（30 帧），旧程序 91→116（25 帧）。补齐 CHAR_EOS 的文字延迟、25 个任务计时回调和独立菜单创建回调；输入处理从下一个回调才开始，防止创建菜单的 A 同时确认。修正后当前程序 91→121，间隔也为 30 帧；原版及新程序的边界接触表已目视检查。证据 assets/recreation-intro-confirm-clock，首轮旧程序帧与读数保留 first-native/first-measurement.json。开场相关测试 24 通过、0 失败，Linux debug-server build 和 wasm32 Web check 退出 0。测试另覆盖慢/中/快的 EOS/计时/创建/接受按键边界；本次实机差分只覆盖默认 MID 无按键间隔，不宣称整段淡入返回、全局 RNG 或持键加速结束码已对齐。

v57 自然第 43–50 轮 driver terminal 0（2040.50 秒），8 场胜利、0 whiteouts；m27e_seeker7 为 Route13 (41,7)、CHARIZARD L63、钱 152388，108720 字节，SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120。协议审计 12556 次请求（press4626/step_frames7003/wait_until113/press_sequence813/save1），无禁止的调试写入。当前新程序独立私有读档、START/B 与保存复验通过，完整队伍/背包/已击败训练师保留，八枚徽章、关键道具和原生模板脚本刷新符合预期，原检查点未改；loaded/menu 两图已目视检查。证据 assets/recreation-road-checkpoints/m27e-seeker7-v57/acceptance.json。

v58 第 51–58 轮从私有复制的 m27e_seeker7 启动到 m27e_seeker8。延续 v57 已验收的冻结 native 9050c1… 与 6214 输入源快照；驱动启动验证整份冻结快照哈希，并核对当前 Python/数据输入仍一致，明确记录当前仅 game.rs/naming_gen.rs/convert.py 三个开场源差异不会加载到该冻结程序。新 wrapper 另记 SHA。实际验证 supervisor3713170/driver3713171/native3714529 存活，/proc/native/exe 哈希与冻结程序一致。未修改自然玩家存档、未部署正式网页，完整复刻保持进行中。

### 2026-10-11：姓名确认 A/B 持键逐字加速

姓名确认页之前沿用一次 A/B 跳完整段文字的简化行为。按原作 RenderText 的 canABSpeedUpPrint/hasPrintBeenSpedUp 规则改为：新按键在字间等待时仅清空等待并启动加速；随后持续 A/B 每回调打印一字，放开按键按常规速度继续；EOS 也使用该持键加速，菜单创建与后续输入仍分离。玩家和劲敌命名返回/预设姓名开始新消息时重置加速标志，持续 A/B 不会自动回答新菜单。其它 Oak speech 页的既有瞬间跳段行为本次未改，仍须对齐原作。

证据 assets/recreation-intro-confirm-held：原版 MID 玩家姓名确认采集 400 帧，持续 A 在等待帧按下后最后字符 135、菜单 162，间隔 27；新 Linux 的持续输入 CLI 脚本采集 240 帧，最后字符 53、菜单 80，间隔同为 27；边界接触表已目视审查。不同姓名/返回淡入导致起点不同，本次接受的是末字→菜单间隔及持键行为，不是全流程绝对帧对齐。原版第一次在无需等待的字符帧按键，不启动加速（仍 30）；first-capture.lua 保留。JSON 回归服务按键队列会插入释放帧，不能表示持续 held：初次 JSON 采集作为 one-pulse-control（89→119，30）保留；改用 --script press/wait/shot 持续输入采集确认，终端退出 0，不用点按结果充当持键证据。

测试覆盖 A/B 逐字、EOS 等待和持续按键不自动答菜单，开场相关套件 25 通过、0 失败；Linux debug-server build 和 wasm32 Web check 退出 0。原 ROM 实测目前覆盖 MID 持续 A，B 的原 ROM 同帧比较仍待补齐。自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 实际存活，原生日志显示 Route13 补给及 VS Seeker recharge；冻结程序与自然存档未动。完整复刻仍在进行。

### 2026-10-11：Oak 全段 A/B 逐字加速与女性开场复验

将此前仅姓名确认页实现的持键打印规则扩展到 Oak speech 各段：新 A/B 在字间等待中清空等待并启动加速，持续按键逐字打印；段落末尾须再次按键才能继续，不再瞬间跳完整段。新消息重置加速，原消息的段落切换保留加速。测试覆盖 welcome、自我介绍、孙子介绍的 A/B、持续持键和新段落输入；完整流程测试改为足够的真实文字播放帧预算。首次旧预算不足导致 25 通过/1 失败的日志保留，修正预算后 26 通过/0 失败。

证据 assets/recreation-oak-accelerated-text/acceptance.json。Linux debug-server build 与 wasm32 Web check 退出 0；私有全新女性开场走通选性别、女性立绘/命名、空名确认与重试、孙子介绍、劲敌预设/重试、卧室和女性卡片。当前 binary SHA256 c5a2142551457b43bd84633506080c451409cdb05c43937b4086a9ebe3ebad07；六张流程截图接触表及孙子截图已目视检查。CLI 持续 A 的 welcome 180 帧采集显示逐字增加、末尾保持 page6/sub0，不自动跳段；接触表已目视检查。早期在文本窗口出现前按键的采集保留为控制组。

本轮原 ROM 探索状态已在 welcome 最后一段，与新程序首段入口不同，不计同帧差分通过。尚未接受完整 Oak 逐帧等价，welcome→下一介绍的自动衔接、立绘淡入淡出、收尾缩小、全局 RNG 时钟及 Web 实际运行仍待推进。未部署，未修改自然主线的冻结程序或玩家存档，完整复刻目标继续。

### 2026-10-11：欢迎词自动接续 This world，与原 ROM 边界对齐

去掉欢迎词最后一段翻页后额外要求 A 的旧简化行为。原作 Task_OakSpeech_ThisWorld 在打印机停止后自动建下一条消息；端口现在在末尾 \p$ 的 EOS 读回调结束后，由下一回调自动打印 This world。空尾段只清 RAM、不复制到 VRAM，故保留上一段可见窗口到下一消息，避免一帧空白。新测试覆盖慢/中/快三种速度、末段等待、新按键释放尾段、EOS/下个任务回调及无额外输入继续精灵出场。

证据 assets/recreation-oak-welcome-handoff/acceptance.json。原 ROM 私有 intro_oak 状态和新 Linux CLI 都在 frame15 按 A、frame16 释放，此后不再输入；两者 first changed window 均为 frame22，frame22–64 的文字区域 (8,136)-(216,152) 在 GBA 5-bit 色精度下每帧像素差为 0。边界接触表已目视检查，旧段保持到 frame21、frame22 第一字 T、随后逐字节拍一致。首轮 CLI 每次 press/release 已推进一帧又追加 wait，导致输入采集多走两帧，修正脚本并补齐 EOS→任务的一帧后重采；first-cli-native/first-cli-trace 作为初次结果保留，不计最终通过。等待箭头相位不在本次像素接受区域。CLI trace 仅在部分命令输出状态，最后记录仍是前序欢迎词，不能充当最终状态；最终 frame159 已目视确认精灵出场和 inhabited 消息，独立 JSON 单次 A/不再输入的探针确认 page8。

最终开场相关测试 27 通过/0 失败，Linux debug-server build 和 wasm32 Web check 终端 0。当前 binary SHA256 fb91092005c234e4ee433baddc7d0c1405fed3452f1b69731d897b73f1de1db4；独立私有 fresh 女性开场完整走通，性别/女性立绘/女性命名/孙子介绍/劲敌预设/女性卡片六图接触表已目视检查。原 ROM 与源状态均由私有副本采集，哈希核对相同，未修改源文件、自然主线存档或冻结程序，未部署。自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 仍实际存活。

本轮接受默认 MID 的这一衔接与文字区域逐帧比较，不代表全开场逐帧等价；立绘过渡、最终缩小/淡出、全局 RNG 时钟及 Web 实际运行仍待完成，完整复刻继续。

### 2026-10-11：Oak 自动收尾、五级缩小与并行淡出

当前最后一句此前需 A 才直接进入卧室，缺原作离场动画。按 oak_speech.c 的 FadeOutBGM/SetUpExitAnimation/ShrinkPlayerPic/DestroyPlatformSprites/FadePlayerPicWhite/FadePlayerPicToBlack/WaitForFade 接入自动结束码与 30 回调音乐计时、FadeOutBGM(4)，并行的背景/OBJ 黑色淡出、稍后的窗口黑色淡出、人物逐级变白与仿射缩小。缩小每 20 帧一步，原作 oldScale-8/newScale-16 的 Q8.8 逆矩阵、中心 (120,84)，第 40 帧 SE_WARP_IN；第 100 帧达到 scale96，等待36回调再人物淡黑，结束后进卧室。A/B 可加速最后 EOS，但不能跳过动画。

证据 assets/recreation-oak-finale/acceptance.json。原 ROM 的私有 gender 状态实际选择 GIRL，经玩家命名/孙子介绍/劲敌新名确认走到送行，捕获最后一段及自动收尾 600 连续帧。新 Linux 私有全新女性开场在最后一段输入后不再按键，exit-result.json 确认进入 PalletTown_PlayersHouse_2F overworld。原版/新程序末字均251、首个背景淡出均292，间隔41；frame280/300/320/340/360/400/440 在 GBA 5-bit 色精度下整屏像素差均0。原作入口/全过程接触表及最终对照接触表已目视检查，显示全尺寸→缩小→白色轮廓→人物淡黑→卧室。7张同帧接受不外推为全600帧逐帧一致。

首编译误用 framebuffer.pixel，修为 get_pixel，失败日志保留 first-compile.log。首次图像验证暴露沿用 Nidoran 的白色目标，已修正收尾为黑色，first-native/first-review 保留；随后黑色目标下首淡出293，较原版292晚一帧，EOS等待由per改per-1并补持键行为后重采对齐，black-target-native 保留。最终相关测试28通过/0失败，Linux debug-server build、wasm32 Web check终端0。当前binary SHA256 51a89ecaabeb4793115922c526bd53528406203b672d818dddc8bf4d84df10f0。ROM/状态私有复制哈希与源一致，原件和用户/自然主线存档未改，未部署。自然v58本轮ps supervisor/driver/native3713170/3713171/3714529仍实际存活，日志推进round56/58。

本次原 ROM 实测女性/MID，男性只有集成单元覆盖；音频波形、其余连续帧、卧室进入时镜头/淡入、其它开场立绘切换/全局RNG时钟与Web实际运行仍待复核。卧室frame599明显相机/房间构图差异已如实保留，未当作像素相同通过。完整复刻目标继续。

### 2026-10-11：新开局卧室黑屏/双调色板淡入；纠正镜头差异判断

使用 firered-map-review 对照原 ROM 和 Linux 实机。卧室 map.bin 与 decomp 完全同哈希，旧 finale ROM/native 稳定 frame599 本就为整屏 GBA5 像素差0：上一轮“镜头/房间构图不同”的目视判断无依据，现明确纠正，未改相机或布局。实际差异是新程序 frame463 直接亮出卧室，原作先加载于黑屏，再 frame476 起按 BG/OBJ 两个调色板分帧淡入，frame490 背景回本色。

接入新开局专用 NewGameArrival：测得加载黑屏回调等待，使用原 PaletteFade(0,16,0,BLACK) 的交替 BG/OBJ 与 finishing 尾部；画面背景与同一 OAM 渲染器的透明 OBJ 分别按各自系数混色。到淡入完成前锁定玩家输入，脚本及 PLAYER 朝向姿势仍更新。首轮淡入后人物仍在 frame476–497 显示旧朝下图像，15/106 个差异像素集中于人物；保持 ScriptContext1 运行仍未消除，进一步确认是锁定 PLAYER 回调未选择朝向姿势，补 face_player_animation 后消除。pending-warp/stale-pose 的失败采集和对照保留，不计通过。最初测试调用误传 Duration 已按公开 update(input) 适配，first-compile.log 保留。

证据 assets/recreation-bedroom-entry/acceptance.json、comparison.json、review.png。原版私有 GIRL 开场一路正常输入到收尾，新 Linux 私有 fresh 女性开场完成确认/重命名/孙子/劲敌，在最后段输入后无额外按键；frame440–599 连续160帧在 GBA5精度下整屏像素差全部0，涵盖人物淡黑、加载黑屏、BG先于OBJ显现、淡入及稳定卧室。最终对照接触表、正常视图和4倍最近邻卧室细节已实际目视检查。地图/源ROM/私有状态哈希核对一致，读取write-only GPU寄存器产生的open-bus值没有用作相机证据。

相关套件29通过/0失败；Linux debug-server build、wasm32 Web check终端0。回归覆盖加载等待、BG/OBJ分帧系数、锁定时朝北图像、输入不能移动、淡入后转向与行走恢复；当前binary SHA256 e9103fc35454fd182e76ad8ec50021936e79f3642b73abeeb0bcde20932495fb。全新女性流程回卧室和菜单/女性卡片通过。自然v58冻结程序与存档未改，未部署。

本轮ROM比较仅女性/MID、上述160帧；原作精确按键解锁帧、男性对应片段、音频时序/波形、Web实际运行及更早开场的连续帧/立绘过渡/RNG时钟仍待验收。完整复刻继续。


### 2026-10-11：Web release 实际女性开场与卡片验收

证据 assets/recreation-intro-web-runtime/acceptance.json。cargo build -p firered-web --target wasm32-unknown-unknown --release 终端0（31.39秒）；wasm-bindgen 输出独立 pkg，未覆盖现有网页开发服务的 web/pkg。CUA 无可用浏览器，改用已安装 Playwright/Chromium headless shell 156.0.8078.4 的隔离新 context、本机独立端口。首先未聚焦 canvas 的尝试保留 first-*，不计验收；重新创建空 localStorage context，点击 canvas 后通过真实键盘操作进入新游戏，全程无 debug/state 注入。

实际目视检查 BOY/GIRL 选择、选 GIRL 后女性立绘、女性命名 OW、取消玩家确认并重新命名、孙子介绍、劲敌预设、GARY 确认取消并改选 GREEN、记起劲敌名字、送行、自动收尾进卧室、方向键移动、初始菜单和女性卡片。空名第一次抽到 RED、重试抽到 SEDA，属于原版女性默认候选表；头像始终女性。初始菜单为 BAG/SEDA/SAVE/OPTION/EXIT，没有未获赠的 Pokédex/队伍菜单。最后一段输入后等待14秒、无额外按键，实际进入卧室；女性卡片打开正常，无 palette 越界 panic。Web canvas 680x454，中心480x320游戏画面最近邻归一至240x160；卧室静止图对已接受 Linux frame599 整屏 GBA5像素差0。

浏览器各阶段59–60 FPS，最终60 FPS；pageerror/requestfailed为空，localStorage始终空。控制台保留 ScriptProcessorNode 弃用与软件 WebGL ReadPixels stall 警告，不称零警告。音频以 no-user-gesture-required 参数运行，未验收正常自动播放策略或音频波形；本次不是全开场连续帧等价，也未补齐男性实机、早期立绘过渡和全局 RNG/VBlank 种子时钟。源码/构建产物哈希已记录，浏览器关闭，仅清理本次隔离服务；用户原服务、自然主线冻结程序和存档未改，未部署远端。

自然 v58 supervisor/driver/native 3713170/3713171/3714529 本轮 ps 仍存活（约1小时23分），不能将先前51–58轮日志视为整个准备驱动终端完成。完整主线、通关后/活动剧情及所有平台复刻仍在进行。


### 2026-10-11：TellMe → 大木渐隐 → 性别问题自动衔接

上一轮为实际 Web 女性开场验证，属于已取得运行证据的进展。本轮先用 ps 核对自然 v58 supervisor/driver/native 3713170/3713171/3714529 实际存活；日志资金由181620继续到183708、CHARIZARD L64，仍在准备 batch2，不能将单批 rematch 结束当作 driver 终端。冻结程序和自然存档未动。

原作 Task_OakSpeech_FadeOutOak 在 TellMe 的尾部 \p$ 打印机停止后清框并 CreateFadeInTask(2)，BG2 对 BG1/OBJ 的 BLDALPHA 逐步混合，半程切平台可见性，完成后父任务再等48回调才打印性别问题。当前程序此前需额外 A 且缺过渡。已自动接续这条链，期间锁定输入；平台的半透明和 BG2 立绘分别取原始第二目标颜色，避免重叠鞋子被混合两次。BOY/GIRL 也改为问题文字/EOS结束后才建立窗口，创建回调不同时接收选项输入。

证据 assets/recreation-oak-gender-transition/acceptance.json、comparison.json、review.png。私有原 ROM 从此前 welcome 状态正常按键推进至 TellMe；Linux CLI 也从全新开局实际推进，无调试状态注入。两边 frame15 按 A、frame16 释放，此后无输入；文本框消失均frame22，性别问题首字均119，菜单稳定显示均303。frame22–399 连续378帧整屏 GBA5精度像素差全部0，涵盖立绘/平台渐隐、平台隐藏、空背景等待、问题打字和菜单。最终接触表实际目视检查；不外推为此前全部开场连续帧一致。

first-native JSON press 会插入释放/推进帧，不充当同键钟证据；改为 persistent CLI。first-cli-native 的差异仅在鞋子/平台重叠区，混合顺序修正后消除，旧截图/比较/接触表保留。首次额外 oak_ 测试11通过/1失败：旧测试手动关闭 NEW NAME 键盘后仍断言 TORU，但该入口已经按原版重置默认目的姓名GREEN；补充GREEN/空键盘断言并更新后续记忆对白预期，最终12通过/0失败。intro_ 过滤29通过/0失败，两组有重叠，不相加。Linux debug-server build和wasm32 Web check终端0。最终运行代码未再改，随后只有 cfg(test) 断言修正；哈希记录此边界。

全新私有女性全流程再次终端0，性别问题/女性立绘/女性OW命名/孙子介绍/劲敌预设/女性卡片六图接触表已实际目视检查。源ROM/状态及私有复制SHA相同，未改原件、用户存档、自然主线冻结程序或既有Web服务，未部署远端。本轮新过渡仅Web编译检查，没有把上一轮旧release网页实测外推为新过渡Web已验收；男性ROM全流程、音频波形、其它立绘切换与RNG/VBlank种子钟仍待补齐，完整剧情/通关后/活动及所有平台目标保持进行中。


### 2026-10-11：选择性别后玩家立绘渐入与姓名问题；等待箭头时钟

上一轮已有源修复与378帧原作比较，属于进展。本轮 ps 实际核对自然 v58 supervisor/driver/native 3713170/3713171/3714529 存活，准备日志资金继续到189972、CHARIZARD L64；未重新启动、未用第二个调试客户端介入。完整主线验证仍在准备中，不能仅据日志批次结束宣称完成。

原作 HandleGenderInput → ClearGenderWindows → LoadPlayerPic → CreateFadeOutTask(2) → YourNameWhatIsIt 有清菜单/文本框、玩家BG2透明混合、半程平台显现与父任务32回调等待。当前此前选择性别后立即显示人物和姓名问题；现接入独立 player_intro_transition，期间A/B不能跳过，BOY/GIRL分别选RED/LEAF立绘，结束后自动打印姓名问题。抽取与此前大木渐隐共用的原始第二目标 alpha 绘制，保持鞋子/平台重叠只混合一次。

证据 assets/recreation-player-intro-fade/acceptance.json、comparison.json、review.png。私有原 ROM gender 状态分别选择BOY/GIRL；新Linux CLI从全新开局真实推进到菜单，不注入intro状态。GIRL down3/release4，两者A15/release16，之后无按键；清框均frame18、首人物alpha20、平台显现30、人物全alpha41、姓名问题首字76。两种性别分别frame18–299连续282帧、合计564帧整屏GBA5精度像素差全部0，涵盖渐入、平台、等待、姓名问题逐字与末尾箭头。原版男女渐入接触表和最终四列同帧接触表已实际目视检查。

首次整体晚一帧，first-*保留；提前一帧后动画/文字对齐，但末段等待箭头仍有差异，clock-*保留。对照text.c发现CHAR_PROMPT_CLEAR读取还欠最后一字的延迟，随后CLEAR回调才首次画箭头；且每次重画设置CURSOR_DELAY=8，八个递减回调后第九回调才重画，旧共用draw_down_arrow把周期写成8。现补Oak打印机的首次箭头等待，并将共用原始箭头周期修为9，边界测试覆盖0/8、9/17、18、27、36。原ROM两种性别564帧同时接受该时钟；共用field箭头的周期来自同一原作函数，本轮未外推完整field打印机相位等价。

最终intro_过滤31通过/0失败、oak_过滤12通过/0失败、cursor过滤26通过/0失败，组间重叠，不相加。Linux debug-server build、wasm32 Web check终端0。抽取共用绘制后再跑此前大木渐隐，在新binary上frame22–399连续378帧整屏GBA5差全部0。男女各自私有完整开场复验终端0，均走过命名取消/重试、孙子、劲敌预设取消/重选、自动收尾、卧室菜单和相应训练家卡片，两个六图接触表已实际目视检查；男性命名OW/卡片RED、女性LEAF。当前native及game.rs接受快照、源/私有ROM和状态哈希保留并核对一致。

本轮ROM逐帧只覆盖MID与这段，男女完整开场复验不等于全流程ROM逐帧验收。命名进入/返回的黑屏淡出、其它人物过渡、RNG/VBlank种子时钟、音频波形及新改动的Web实际运行仍待推进；Web本轮仅编译检查，没有将此前旧release网页实测外推到新改动。自然主线冻结程序/玩家存档、用户现有服务和原始ROM/状态未改，未部署。完整League、通关后/活动及全部平台复刻保持进行中。


### 2026-10-12：玩家/劲敌命名入口的黑屏过渡与输入锁定

延续男女立绘、女性命名OW和孙子介绍修正，本轮将首次玩家命名、玩家姓名确认NO/B重试、劲敌NEW NAME统一接入淡出→黑屏加载→键盘渐入；保留淡出中的已完成对白和劲敌选项，加载结束前锁定输入，目的默认名字只在进入命名加载时生成一次。修正键盘半透明光标的RGB显示混合、下划线首显示回调时钟，劲敌标题补为原作RIVAL’s NAME?。原版BOY/GIRL菜单本身无人物，选定后才渐入RED/LEAF，未添加非原版预览。

证据 assets/recreation-naming-entry/acceptance.json、comparison.json、branches-comparison.json及接触表。私有原ROM与从全新开局真实推进的Linux persistent CLI使用相同A/B15、release16，其后无输入，不注入intro状态。首次命名frame22–299连续278帧、NO/B重试frame18–299连续282帧、劲敌NEW NAME frame18–299连续282帧，整屏GBA5精度像素差均0，合计842帧，仅覆盖指定入口和MID。最终程序SHA256 8793a73132a66cb09f3b2af9b3d448e3131f41055536fe7c6c73bf2e75f2f6fc，源快照game.rs.accepted；三条入口均已在该最终程序捕获。首次光标/下划线差异和首轮两分支时序/标题差异保留，调整劲敌淡出与加载回调分别对齐后消除。

最终intro_32通过/0失败、oak_12通过/0失败；naming_17通过/0失败来自最终分支时序/标题调整前，键盘混合/下划线运行代码未再变。过滤组有重叠，不相加。Linux debug-server build与wasm32 Web check终端0。最终程序男女私有完整开场均终端0，覆盖玩家命名取消重试、孙子介绍、劲敌NEW NAME键盘/取消/预设重选、自动收尾、卧室初始菜单和相应训练家卡片；两张七图接触表及同帧原作对照已实际目视检查。

本轮新改动Web仅编译检查，未部署，也未外推旧release的网页运行证据。命名返回确认仍立即切换，玩家YES→孙子及后续人物过渡、全局RNG/VBlank种子钟、音频波形仍待推进；此入口验收不代表整段开场或完整剧情逐帧复刻完成。自然主线v58 supervisor/driver/native仍存活，最新日志CHARIZARD L64、资金202500；未介入冻结程序、自然存档或用户服务。League/通关后/活动/全部平台目标继续保持进行中。


### 2026-10-12：确认玩家姓名后的玩家渐隐、等待与劲敌渐入

上一轮命名入口842帧比较和完整男女开场验收属于实际进展。本轮先用ps核对自然v58 supervisor/driver/native 3713170/3713171/3714529仍存活，日志资金推进到204588，随后SHEILA declined use1/2且正在recharge；未重启、未用第二个客户端介入，自然主线仍不能宣称终端或通关。

原作HandleConfirmNameInput的YES清框、CreateFadeInTask(2)，玩家立绘及平台保留命名返回后的+60偏移，渐隐后等待tTimer=40，再居中LoadTrainerPic(RIVAL)并CreateFadeOutTask(2)，完成后打印孙子介绍。当前此前YES立即切换人物/对白；本轮新增player_rival_transition，锁定整段输入。共享BG2/原始第二目标OBJ混合绘制增加偏移参数，保持鞋子/平台重叠只混合一次；孙子文字在过渡完成回调才开始。

证据assets/recreation-player-rival-transition/acceptance.json、comparison.json、review.png。私有原ROM分别真实选择男女并到姓名确认；Linux persistent CLI从全新开局推进，无intro状态注入。两边A15、release16，此后不输入；男女各frame17–399连续383帧、合计766帧整屏GBA5精度像素差全部0。清框均17，玩家首alpha18，平台隐藏40，玩家完全消失63，劲敌首alpha108/full129，孙子首字132。原作初始接触表、最终四列原作/实现接触表实际目视检查。本范围仅MID和该段，不外推整段开场。

first-native整段提前一回调，保留截图/差异；调整开始和末端一回调后消除。首轮intro_32通过/1失败是旧测试仍要求YES立即跳页，更新为YES开始人物过渡，并加男女持有A期间不能跳过及首次孙子文字的覆盖；最终intro_33通过/0失败、oak_12通过/0失败，两组重叠，不相加。Linux debug-server build和wasm32 Web check终端0。最终native SHA256 e90e0f7aaa459b7cb24845be89e405a9f4154620442b1cdac3001d4f7127a3a7及game.rs接受快照保留；编译之后仅cfg(test)断言/测试改变，运行代码边界清楚。

最终程序男女私有完整开场均终端0，覆盖玩家NO重试、孙子介绍、劲敌NEW NAME/取消/预设重选、自动收尾、卧室菜单和对应训练家卡片；男女七图接触表已实际目视检查。源/私有ROM及女性确认状态SHA核对一致，未改原件、自然存档或用户服务，未部署。本轮Web仅编译检查；命名返回确认、劲敌回到玩家的立绘过渡、全局RNG/VBlank种子钟和音频波形仍待推进，完整League/通关后/活动/全部平台目标保持进行中。


### 2026-10-12：记起劲敌姓名后自动渐隐、等待并恢复玩家立绘

上一轮玩家→劲敌人物过渡的766帧比较属于实际进展。本轮先ps确认自然v58 supervisor/driver/native 3713170/3713171/3714529仍活，资金继续206676→208764→210852、CHARIZARD L64；SHEILA偶尔拒绝后仍在recharge/重战，未将准备批次当driver终端，未介入自然存档或冻结程序。

原作FadeOutRivalPic在RememberRivalsName尾部\p$打印机停止后清框/渐隐，再由ReshowPlayersPic等待tTimer40并居中LoadTrainerPic玩家、渐入，完成才打印LetsGo。此前实现尾部空段需额外按键、人物立即切换；本轮动态尾部提示也按EOS自动接续，新增rival_player_transition，保留+60劲敌/平台偏移直到消隐，并锁定输入，随后按性别恢复RED/LEAF，恢复偏移0和出发对白。男女/all3文字速度测试覆盖一枚新鲜A后保持A也能自动接续且不能跳过过渡或首段。

证据 assets/recreation-rival-player-transition/acceptance.json、comparison.json、review.png。原ROM私有状态均正常按键推进，Linux persistent CLI均从全新开局推进，无状态注入；A15/release16，其后无按键。女frame22–399连续378帧全屏GBA5像素差0。男最初默认ROCK、实现默认RED：在过渡/首字上对齐，后续名字文字出现真实差异，clock-native/clock-rom和boy-text-review保留，没有当作通过或修改随机种子去强凑。最终男在两边真实命名键盘输入RED，输入序列保留，再frame22–399连续378帧全屏GBA5像素差0。最终两性合计756帧，仅验证控制姓名后的该过渡，不证明默认姓名RNG等价。清框22、劲敌首alpha23、平台隐藏45、劲敌消失68、玩家首alpha112/full133、出发首字136均一致，涵盖后续RED!与等待箭头；原作接触表及最终四列接触表实际目视检查。

首次清框/渐隐提前一回调，first-native保留；延后清框及整段时钟一回调后人物/文字一致，继而暴露默认男性名字差异而采用正常键盘控制变量。最终intro_34通过/0失败、oak_12通过/0失败，过滤有重叠，不相加；Linux debug-server build、wasm32 Web check终端0。最终程序SHA256 0dee8bba309ea752155c7d6c1ba7f9d604fca61ba490e154b66ca968ec336177，game.rs接受快照及输入哈希保留。最终程序男女完整开场均终端0，玩家NO重试、孙子、劲敌NEW NAME与预设取消重选、Remember→LetsGo、自动收尾、卧室菜单及相应卡片均经过；男女八图接触表实际目视检查。

原始ROM和上轮原始确认状态未改，当前私有男显式命名状态另存，ROM复制SHA一致。未修改自然程序/存档或用户服务，未部署。本轮Web仅编译检查，命名返回确认仍立即切换；已观察到的男性默认名字差异、全局RNG/VBlank种子钟、音频波形和新改动网页运行仍待推进。完整League/通关后/活动/全部平台目标继续保持进行中。


### 2026-10-12：用户授权以存档加速重复验证

后续局部回归优先从问题前最近的自然推进检查点加载，使用独立验证输出目录与存档副本；反复练级、补给和已验证剧情不再每次重跑。阶段记录同时保留检查点来源、SHA256、程序版本、起止节点及结果。涉及上游剧情旗标、资源结算、存档格式或读取行为变更时，重建受影响检查点；完整自然推进仍保留用于验证跨节点衔接。开场动画逐帧比较使用原作即时存档和复刻正常开场输入，普通游戏存档不声称能恢复命名等中间动画状态。

本次只整理既有检查点索引 assets/recreation-save-validation/inventory.json 并核验与各自 manifest 的哈希，不将索引核验当作剧情验收。自然 v58 supervisor/driver/native 仍运行，未替换其程序、修改其存档或连接第二个调试客户端；League、通关后与活动剧情仍待验证。


### 2026-10-12：命名 OK 返回确认的渐隐、黑屏加载与人物渐入

命名确认现在保留键盘与人物小图直到黑屏，锁定输入，经过返回加载回调，再渐入对应玩家/劲敌立绘和平台；淡入完成才打印姓名确认对白，并保留 YES/NO 延迟。覆盖玩家及劲敌，男女完整正常开场均通过，NO 重试、劲敌预设取消重选、恢复玩家、卧室菜单和训练家卡片接触表实际目视检查。

证据 assets/recreation-naming-return/acceptance.json、comparison.json、review.png、rival-review.png。控制玩家名 RED、劲敌空输入保留 GREEN；男女与劲敌三例 frame20–399 各380帧，合计1140帧，整屏GBA5精度像素差0。关键淡出 BG20/OBJ21、黑屏35、立绘返回 BG51/OBJ52、确认首字72均一致。范围不外推整个开场或全局时钟，frame16 OK闪烁准备相位仍有78像素差，未把它计为通过。

本轮发现debug_proto press/release均推进1帧，旧采集把press放在shot前且随后多wait，导致标签对应错误。已改为shot之后press/release替代wait；ReturnPending从3校正为2，ReturnLoad保留8。准备tap也统一1帧按住与N帧松开；键盘输入前31/31/40帧相位等待明确留在脚本，不能证明全局开机钟相同。此前尝试first-native、clock-native、bob-native、clock-corrected-native保留；最后只剩下划线的4帧差异，经纠正准备tap多推进2帧后消除。前几轮人物过渡的旧采集时序需要后续审核，不将那些证据直接外推为采用本轮正确协议。

原作boy/girl/rival-ready即时存档直接加载重放后，1200张PNG与原先正常推进采集逐字节一致，ready-state-replay.json与capture-ready.lua保留；今后该段原作验证可跳过前置对白与键盘输入。最终intro_35通过、oak_12通过、naming_17通过，过滤重叠不相加；Linux debug-server build和wasm32 check终端0。最终程序SHA256 6e177e51ce93030596e1c4532a680b2e534986c479553fe38cac3e3b5079eddf；game.rs接受快照SHA256 5fed69655b44459e04104608e2c6a163883d7d73c698b3cba71881d65c05432d。未改用户存档、自然推进冻结程序或远端部署。本轮网页仅编译；玩家命名返回SeedRngAndSetTrainerId、全局RNG/VBlank、音频和实际网页运行仍待推进。自然v58进程仍活、CHARIZARD L65，资金到223380，仍准备阶段，不算League/通关后/活动验收；完整复刻目标保持进行中。


### 2026-10-12：最近开场修正的实际网页运行与Release存档复测

使用 game-studio:game-playtest 技能。assets/recreation-intro-web-current/acceptance.json及浏览器协议、截图、debug/release包和哈希保存。当前源game.rs SHA256 5fed69655b44459e04104608e2c6a163883d7d73c698b3cba71881d65c05432d，与命名返回接受快照一致。debug及release Web构建终端0。隔离本地端口和全新Chromium上下文，男女均从标题正常键盘推进，无存档/场景注入：性别立绘/命名小人、玩家确认及B重试、孙子介绍、劲敌NEW NAME/返回确认及B取消预设重选、到卧室、无初始Pokédex的菜单及对应性别卡片实际目视检查。首次玩家名A是正常重复按键输入，重试默认名字男女SEDA/HIRO，不是RNG等价证据。

截图标签不作状态断言：sendoff-player仍是Remember文字；女性初次收尾脚本少推进对白，后来误触NES对话，first-finish与完整协议保留；补齐按键后真正的菜单/卡片另存final并目视检查。早期卡片截图黑屏是尚未加载完成，settled截图正确且无panic。两个debug开场约59–60FPS，卡片约29–32FPS，单实例卡片30FPS、退出40FPS；因此没有把debug性能当通过。

Release单实例利用既有自然m01_boot存档加速，副本/provenance保留，SHA256 7603edeba27135b9dc7c426570faab1cd472462e0bca92e446fb0b4d56b7ef6f；仅注入隔离本地浏览器firered.save，实际Continue读取后到卧室/菜单/卡片/退出，五个运行截图节点均60FPS、无运行异常或加载失败，接触表实际目视检查。此存档复测不当作Release全新开场或整段逐帧证明。两份debug和release浏览器结果错误列表均空；控制台有ScriptProcessorNode弃用/SwiftShader ReadPixels性能警告，未忽略为错误，也未声称无警告。

Release第一次预览请求ERR_EMPTY_RESPONSE：build脚本删除重建pkg后，既有自建server cwd实测deleted；终止仅此自建进程，重新启动当前目录预览后通过，失败browser.log保留。验证结束关闭本轮浏览器与自建预览服务，保留用户原8080服务、自然v58冻结程序/存档。未部署或提交其他在途工作。网页运行缺口本范围已补；全部平台/浏览器、音频波形、全局RNG/TID时钟、旧人物过渡输入时序审计、League/通关后/活动及完整复刻继续待推进。


### 2026-10-12：纠正旧人物过渡采集时钟，并修正实际晚一帧的过渡

上一轮网页运行检查属于实际进展；本轮审计旧玩家→劲敌、劲敌→玩家逐帧结论。debug_proto press/release均推进1回调，旧脚本press-before-shot及额外wait使截图标签错位，因而之前记录的766/756帧零差不能证明相同物理帧输入。保留旧记录和原acceptance.before-clock-audit.json；两个旧acceptance.json标为superseded，指向assets/recreation-intro-clock-audit/acceptance.json。本轮没有把旧证据静默当作仍有效的时序验收。

新采集采用shot i后推进这一帧：i15 press到16，i16 release到17，其余wait1。先保持旧实现审计，玩家→劲敌男女各64帧、劲敌→玩家男女各59帧出现真实差异：淡出/平台隐藏/淡入/首字均晚1回调，劲敌→玩家清框也晚1。first-native、comparison与game.rs.before保留。修正两方向alpha/平台/结束界限，玩家→劲敌结束116，劲敌→玩家结束114并从callback0绘制清框。完整修正后，玩家→劲敌男女各frame17–399连续383帧，共766；劲敌→玩家男女各frame22–399连续378帧，共756。合计1522帧全屏GBA5像素差0。玩家方向清框17、首alpha18、平台隐藏40、消失63、劲敌首alpha108/full129、孙子首字132；返回方向清框22、首alpha23、平台隐藏45、消失68、玩家首alpha112/full133、出发首字136均一致，接触表实际目视检查。

原作直接加载先前确认/Remember即时存档重放，1600张PNG与历史ROM采集逐字节一致，rom-replay.json和capture.lua保留，可复用存档减少前置步骤。男性返回仍通过正常键盘控制姓名RED，不声称默认ROCK/RED差异或全局RNG已解决。男女最终native完整开场、NO重试、劲敌取消/重选、自动收尾、卧室菜单及性别卡片均通过并目视检查。首轮intro_34通过/1失败为旧测试要求第117回调才恢复孙子，依据原作更新等待界限后intro_35通过、oak_12通过，过滤重叠不相加。Linux debug-server build和wasm32 check终端0；程序SHA256 b31c8d2949faeeaba98cf8b6e1a9c078221b1e0d9b5c37789600319a36ce33cb，接受源码SHA256 e77acb301ccad33e50701c62f8cf792e125b9985d1e998fd650b0546885940e1。编译后仅cfg(test)等待断言改动，运行源边界明确。

本轮未重跑网页实际运行：上一轮网页男女功能/Release60FPS证据早于本次1帧修正，当前仅Web编译。未部署、提交或改自然v58存档/冻结程序；ps实测v58 supervisor/driver/native仍活，L65资金到229644，仍补给准备，不算League验收。命名入口/性别过渡等其他旧采集时序、全局VBlank/RNG/TID、音频、全剧情与活动/全部平台仍待推进，完整复刻目标保持进行中。


### 2026-10-12：性别人物渐入与命名入口的正确采集时钟复验

沿用上轮已接受程序和源，SHA256分别b31c8d2949faeeaba98cf8b6e1a9c078221b1e0d9b5c37789600319a36ce33cb、e77acb301ccad33e50701c62f8cf792e125b9985d1e998fd650b0546885940e1，核验与assets/recreation-intro-clock-audit/acceptance.json一致。本轮不修改引擎，不为纯证据更新重复编译/测试。使用shot后update的正确时钟，A15到16、release16到17，女性DOWN3/release4也替代idle而不额外推进。从原作五个既有节点即时存档重放，1500张PNG与历史采集逐字节一致，rom-replay.json保留。

assets/recreation-entry-clock-audit/acceptance.json、comparison.json、gender-review.png、naming-review.png记录：男女人物从选择菜单渐入，各frame18–299连续282帧共564；女玩家首次命名frame22–299连续278帧；玩家NO/B重命名与劲敌NEW NAME各frame18–299连续282帧共564。合计1406帧全屏GBA5像素差0，人物、平台、文字、键盘、下划线/小人与按钮的接触表实际目视检查。无需修改实现。

本轮核对旧脚本后确认：早期press-before-shot使15/16标签各偏一帧，但release后的shot16与shot17之间没有wait，17之后物理时钟已恢复一致。因此先前18或22起始的验收范围原本有效，不属于上一轮两个人物切换存在实际晚1帧的情况；不能一概撤销或一概外推旧结论。两个历史acceptance附加本轮corrected_clock_revalidation，原资料保留。

本轮只复验指定范围，不证明选择前帧、男女整段命名入口、整段开场VBlank/默认名字/TID、音频或全平台。最近源码的intro35/oak12测试及Web编译来自上一轮，没有伪报本轮重新执行；最近网页运行也早于上一轮人物过渡1帧修正，未部署或更改自然主线存档/冻结程序。完整剧情、League/通关后/活动和全部平台仍待完成，目标保持进行中。


### 2026-10-12：开场随机数/训练家ID原生算术基准与接入准备

开始定位此前默认姓名和训练家ID差异，未把部分图片对齐当作RNG完成。原作main.c每VBlank调用Random；title_screen启动Timer1；玩家naming_screen退出调用SeedRngAndSetTrainerId，读取TM1CNT_L并停止计时器，保存生成ID低半；NewGameInitData再用一次共享Random高半拼成完整ID。当前实际游戏尚无这条时钟接入链，仍用独立四字节随机流初始化身份，先前源码注释错误现已改为明确legacy/待接入，未掩饰其未完成。

assets/recreation-startup-rng/acceptance.json、oracle.json、probe.log保存私有ROM CPU执行证据。新工具firered/tools/compare/verify_startup_rng_rom.py通过Unicorn执行BPRE原函数08000564、08054928、08131754，ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc。完整65536个虚拟计时器取值逐一验证原生设种子、生成低半、停止timer控制和最终ID算术；38个实际GetDefaultName调用验证两性全部19选择、一次Random及字符串拷贝。IO计时器值显式给定，初始化紧随设种子，无中间VBlank；这是算术/控制流基准，绝非实时时钟或整段开场证明。

数据层新增EncounterRng::from_native_state/seed_native，避免测试构造器seed mixing，重置种子仍保留调用计数。startup::default_player_name已经接入真实intro，表与取值行为保持；startup::init_player_trainer_id提供正确的一次共享随机高半+计时低半算术，尚未接入实际NewGameInitData，禁止将该helper的绿测试当作实际ID已修正。ROM派生fixtures和生成说明保留在firered-data/tests/fixtures。startup_2通过/0失败，穷举65536种身份及38个命名分支；intro_35通过/0失败；Linux debug-server build及wasm32 Web check终端0。本轮未做新浏览器/截图运行。

纠正此前视觉记录中的名字：ROM唯一ROAK字符串01c57cb及男性指针表0846308c、反编译字符串均为ROAK，不是ROCK。此前实际默认男名差异应为原作ROAK与实现RED；名字表无错误，不因误读而修改内容。源码快照/哈希、程序SHA256 2aa4336f46e4276b391cb5b861d60021e31e476e46d9f628109706078c3dd027保留。全局Timer1细粒度时间、启动/停止与VBlank共享RNG、Boot/Title/Game交接、真实命名退出设种子及最终ID赋值、存读档流仍须完成。自然v58/用户存档未改，未部署，完整剧情/通关后/活动和全部平台目标继续进行。


### 2026-10-12：原作命名退出的实时RNG/Timer1存档重放基准

本轮继续核对BootScreens、TitleScreen、FireRedGame与WebGame的更新入口。FireRedGame固有update包含update_frame及精灵回调收尾；TitleScreen.started分支调用game.update，BootScreens自身推进阶段，WebGame只派发Title/Boot。调试脚本直接调用游戏update，故不能只在平台最外层推进RNG，也不能在标题及其内层游戏重复推进。未修改游戏运行时，时钟接入仍待完成。

使用既有boy/girl/rival OK-ready原作即时存档，工具firered/tools/compare/trace_naming_rng_rom.lua记录截图前同一边界的RNG、Timer1低值/控制、生成ID低半及保存区ID，各400帧共1200样本。A15、release16替代空闲输入；assets/recreation-rng-live-trace/rom.csv、replay.csv逐字节一致，SHA256 8e7eb00ba3e25c7fa428f26d65313c08c5805b6893b848da1ea764c50afefd99，capture/replay终端0，完整运行日志和acceptance.json保留。首次探针生成ID低半地址误写02020400，按ROM字面量纠正为02020000后重新采集及重放，接受数据均使用正确地址。

1197次相邻采样中1195次为恰好一次原生LCG，另两次分别是男女玩家退出39→40重新设种子：男性36275、女性43082，等于生成ID低半；此时控制由128变0，40–399保持停止。劲敌全399次恰好一次LCG且没有设种子。退出后的frame40原始RNG等于种子而非下一LCG值，这个采样边界不允许在命名退出后简单额外推进一次；仍需精确映射模拟器与引擎帧相位，不能凭C主循环尾部WaitForVBlank推定截图边界已一致。

Timer1活动期间相邻观测差为男性18743–18760、女性18746–18758，围绕280896 mod65536=18752，存在CPU观测边界浮动。停止后寄存器数值为男性36329、女性43136，各比种子读取值多54周期，仅此两条路径的实测，不据此构造通用固定补偿。三组样本保存区完整ID保持原值；未到NewGameInitData，不证明最终ID已修正。该基准落实了用户允许存档加速验证的方式，原存档只读且未改自然主线存档/冻结程序。

自然v58 supervisor/driver/native三个PID实测仍活，日志已到L65、资金240084并进入补给pit stop；没有终端/League通过证据，不算通关。本轮为原作运行证据与调用路径审核，无游戏代码修改，不重复宣称编译/浏览器测试。默认姓名、实时Timer1/VBlank共享RNG、最终ID的实际接入，完整剧情/通关后/活动和全部Dotzuki平台仍需推进，完整复刻目标保持进行中。


### 2026-10-12：共享RNG每帧推进与陆地/水面遭遇生成时序接入

本轮接入main.c VBlankIntr的共享Random调用：构造器从random.c原生初始状态0开始，不再混合固定种子；BootScreens、TitleScreen未交棒分支、FireRedGame.update各自推进所拥有的一帧。标题交棒后由game.update负责，避免两层重复；调试脚本直接game.update也不会遗漏。采用既有命名退出采样边界的回调前推进，Timer1周期模型和玩家退出设种子尚未接入，不声称全启动帧相位/RNG/最终ID已复刻。

title新增两项测试通过：完整Boot→Title启动/空闲→Game→重启Boot的交接连续计数和状态，每帧仅一次；私有BPRE退出命名采样之后的男/女40–399与劲敌0–399三段，向真实FireRedGame.update提供对应起始原生状态后逐帧匹配。CSV含1200原作记录及README溯源，来自上轮两次相同存档重放，非Timer1或实际命名退出设种子测试。debug_proto测试20通过/0失败（具体输出以test-debug-proto.log为准），零帧state观测补齐，每帧调用数至少包含VBlank。两份golden回放79/138记录经字段审计，只更新st.rng和st.rng_calls，所有其他状态及旧fb哈希保留。

新增VBlank后原有未知图腾精确回放暴露真实生成时序错误：野生PID/IV原在转场结束才创建，而原作wild_encounter.c GenerateWildMon在遭遇触发即创建。已把普通陆地/水面及SweetScent生成移至选择通过时，脚本和普通遭遇共用prepared_enemy_mon交棒。转场期间继续推进RNG但不再重新生成怪物。原有未知图腾27号形态PID9c4dbeef、IV[19,6,10,0,25,21]和336调用/终态5720d8a3在触发时即核对，转场后保持，非改成宽松范围。普通选择的独立Python原作LCG算术回放保存field-creation-oracle.json：raw1，槽/等级2调用后目标性格23，PID68499fe3，IV[0,31,13,12,3,8]，全部85调用/终态a06cd914；测试检查这些精确值。钓鱼及碎岩的生成时序尚须接入，不把本轮范围概括成所有野生来源。

多项等待/强制移动/VS Seeker测试原来把没有业务随机调用写成总RNG不变，已用真实帧钟扣除VBlank检查业务调用，同时保持真实流状态演进。暂停动画VS Seeker的189 VBlank加一次应答调用，用原生LCG逆算fixture1983c8aa使概率读数恰为30；六种性别/骑车/冲浪组合通过，未在等待时暂停RNG以保留旧结果。

assets/recreation-vblank-rng/verification.json、日志、接受源码快照和哈希保存验证。首轮完整应用2541项：2514通过/16失败/11忽略；控制程序只移除本轮RNG初值和推进，确认四项命名/捕获失败原已存在。修正其余断言及生成时序后，中间完整重跑收到SIGTERM/143且无测试终端摘要，确认对应进程消失，不算通过。后续独立supervisor完整执行结束，终端101，2526通过/4失败/11忽略，剩余恰为name_entry_page_and_del、the_symbols_page_types_its_glyphs、the_gender_question_answers_with_the_window、the_catch_asks_for_a_nickname_in_the_battle，与四项控制失败集合一致；明确整套仍非绿，旧问题未忽略或删测试。终端及源码哈希匹配已核对。四项旧问题仍列后续修正范围。

男女native新游戏完整开场及重命名、劲敌介绍、返回玩家、卧室初始菜单/卡片流程通过，native-review.png接触表实际查看；该截图程序有本轮VBlank但早于仅野生生成重构，开场实现未被该重构更改。最终Linux debug-server build与Web wasm32 check终端0；其后仅cfg(test)断言/fixture说明修改，未新增浏览器运行或宣称Web视觉验收。

用户允许存档加速：复制既有m01_boot存档至独立私有路径，最终native程序加载后120空闲帧状态/调用数与独立LCG严格一致，地图/flags保持，再打开初始菜单并实际查看；save-replay.json/截图/协议记录保留，原checkpoint SHA7603edeba27135b9dc7c426570faab1cd472462e0bca92e446fb0b4d56b7ef6f复核未改。仅证明此存档及场景，不外推79存档的当前引擎兼容性。自然v58冻结程序及存档未改，三个PID实测仍活，日志到L66资金248436，仍未有League终端验收；未提交或部署。

原生Timer1细粒度启动/读取/停止、实际玩家命名退出设种子、最终训练家ID共享流拼接、NPC/战斗的独立旧随机流、钓鱼/碎岩生成时序、四项已存在测试失败、全剧情/通关后/活动以及全部Dotzuki平台仍待完成。完整复刻目标保持进行中。


### 2026-10-12：四项旧命名/捕获测试修正，完整应用回归恢复全绿

复核上轮四项控制程序也失败的测试，确认其预期未跟上已接受的原作流程，未把测试失败直接当作新引擎问题。性别测试原假定A选择后立即翻页，现核对同页player_intro_transition=0，随后59回调保持性别页/女性，再第60回调进入姓名提示，与已接受原作人物过渡一致。两项键盘测试原只驱动400次A，开场新增打印/人物演出后尚未到命名便unwrap；现有界限2000的真实开场驱动，明确等待玩家NameEntry存在且naming_transition结束，再保留空输入、PAGE/DEL/符号等原断言，没有跳过开场或直接塞入键盘状态。

捕获命名淡入测试原把BLDALPHA(12,8)的预期算为5位混合后扩展，实际渲染及原作mGBA显示在调色板RGB5扩展后混合RGB8。重新对照既有原作/已接受实现的命名入口frame22–299，光标区域(30,80)–(46,96)共278帧RGB8逐像素完全相等，RGB5也0差；assets/recreation-naming-tests/existing-cursor-rgb8.json、cursor-source-manifest.json保留逐帧结果和原图哈希。按此证据修正测试的精确RGB8预期，仍检查完整捕获、命名加载/淡入、返回、入队/入箱等流程，不将像素断言改成容差或忽略。此证据范围为玩家命名入口共享光标混色，不宣称新的整段捕获命名原作图像验收。

四项单独重跑均终端0。随后独立supervisor完整执行2541项应用lib测试，test-terminal.json终端0：2530通过、0失败、11既有忽略，无新skip/ignore。accepted源码SHA256 5f9af0e84688726a270ba5257af812a8063b39ee8068baca3779f8e486f03457与job执行版本一致，assets/recreation-naming-tests/acceptance.json、game.accepted.rs、日志保存。以此前接受源码比对cfg(test)模块之外的全部字节，完全相同，production-unchanged.json记录；本轮仅测试维护，运行时/渲染未改，不为此重复编译native/Web或声称新的浏览器运行。上轮台账四项未解决测试状态由本轮结果解决，历史失败日志保留。

此全绿仅证明已注册且执行的应用回归项，不证明完整复刻；11既有忽略项、Timer1/命名退出设种子及最终ID、NPC/战斗独立旧随机流、钓鱼/碎岩生成时序、全部剧情/通关后/活动及Dotzuki全部平台仍须推进。自然v58冻结程序/存档未改，未提交或部署，完整复刻目标继续进行。


### 2026-10-12：钓鱼/碎岩野生属性生成时序，存档副本实机验证

按原作 wild_encounter.c，FishingWildEncounter 的槽位/等级选定后立即 GenerateWildMon，再增加钓鱼统计并开始转场；RockSmashWildEncounter 的概率、槽位/等级、驱虫判定通过后同样立即生成。对应两条原作入口及旧碎岩回退入口已接入 prepared_enemy_mon，转场仅交棒，不在后续 VBlank 消耗后重新抽 PID/IV。清除旧 pending_encounter_slot，防止沿用之前的槽位。旧碎岩回退入口的概率流忠实度未在此轮修改。

新增两个精确测试及强化原有完整钓鱼任务测试通过：三种钓竿按真实表选出 MAGIKARP5/HORSEA15/HORSEA25；raw1 的原作算术回放均为85业务调用、终态a06cd914、PID68499fe3、IV[0,31,13,12,3,8]，触发时生成，转场后保持属性且无新增业务随机调用。碎岩实际 special 路径生成 GEODUDE50；驱虫拒绝仅选槽/等级两调用，不生成属性或开启转场；无钓鱼表不消费统计和生成调用。oracle.json 是原作 C 算术的独立 Python 回放，非原作 ROM CPU 逐帧采样。

完整应用 lib 回归2532通过、0失败、11既有忽略，独立 supervisor 终端0；Linux debug-server build 与 Web wasm32 check 均终端0。assets/recreation-fishing-rock-creation 保存日志、接受源码、哈希及 acceptance.json。未新增忽略测试。

按用户授权复制 v57 的 m27e_seeker7.json 到私有验证路径，原档 SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120 前后不变。当前 native 程序成功加载，debug warp 到 Route19(15,13)后朝下，再经真实 START→BAG→GOOD_ROD→USE 输入，首次抛竿即进入 HORSEA L7 野生战斗，钓竿仍1个，无崩溃。协议、脚本、状态、截图保留，battle.png 已实际查看。此为独立 headless native 输入/渲染验证，地图定位使用 debug warp；不宣称完整自然路线、运行时统计字段或全部存档兼容性验收，也没有新增当前 Web 浏览器验证。自然 v58 程序及存档未修改，未提交或部署。

钓鱼/碎岩生成时序待办由本轮完成；Timer1/玩家命名退出设种子及最终训练家ID、NPC/战斗独立旧随机流、旧碎岩回退概率流、全部剧情/通关后/活动和全部 Dotzuki 平台仍须推进，完整复刻目标继续进行。


### 2026-10-12：碎岩入口共用原作概率流、驱虫及生成判定

上轮仍保留的旧碎岩回退入口直接 roll_rock_smash 从全局流抽概率，并遗漏驱虫门槛。本轮新增 prepare_rock_smash_encounter，由原作 special 与缺脚本回退共同调用：无表不抽随机；独立 ISO 概率流（含原有倍率/缓存）→全局选槽/等级→驱虫→生成属性→转场。普通剧情脚本入口顺序保持，回退新增 FLAG_BADGE06_GET 门槛；有可执行脚本时交给脚本并返回，启动未成功也不转入瞬间打碎回退。回退本身仍缺原作确认、文字和碎岩动画，正常现有素材由完整脚本驱动，不能把异常回退等同于完整原作演出。

新增测试把指定岩石脚本换为缺失 fixture，再经真实单帧 A/update 检查无徽章、无招式、概率失败、驱虫拒绝、成功五种情况。概率 seed0 首次读数0、seed1读数838，按800门槛判定，不额外消费全局概率调用；拒绝驱虫只两业务调用，成功85调用，并精确检查 GEODUDE50/PID68499fe3/IV[0,31,13,12,3,8]，转场后不变且零业务抽取。无表零概率及全局调用。首两轮新测试误用 press() 自动泵完整转场，在生成已交棒后断言 pending，失败后改为真实单帧输入检查转场前状态，不放宽精确值。专项4通过/0失败；独立 supervisor 完整2533通过、0失败、11既有忽略，终端0。Linux build、Web wasm32 check终端0。assets/recreation-rock-smash-shared 的 change.diff、接受源码/哈希和 acceptance.json 保留本轮范围；未新跑浏览器或声明全路线验收。

等待完整回归期间复核下一步启动调用链，startup-callsite-audit.json 保存本地原作来源哈希与摘录：title 初始化 StartTimer1，标题离场 SeedRngAndSetTrainerId；每次 DoNamingScreen(PLAYER) 同样 StartTimer1，PLAYER退出重新设种子并停止，RIVAL不做这些操作；随后 NewGameInitData 用共享 Random 高半与保存低半初始化 ID。不能把计时入口理解为仅标题启动或玩家重试不重启。

独立原作 mGBA 探针直接写 Timer1 IO，两次同存档重放 CSV 完全相同：已启用状态再写128，观测计数不重置；停止后三帧44392保持；重新启用即时观测65534，后续18748/37508/56253，与停止数继续累加不同。该直接 Lua IO实验不是自然命名回调、硬件周期模型或native时钟证明，即时65534不能作为硬件reload值或通用补偿。探针及 timer-control-acceptance.json 保留，原即时存档仅加载。初次选错 ready-rom 截图目录，loadState失败；纠正为 rom/boy-ready.ss1 后两次终端0。外部参考 mGBA 官方源码 https://raw.githubusercontent.com/mgba-emu/mgba/master/src/gba/timer.c 的 GBATimerWriteTMCNT_HI：enable状态变化时重新加载，而保持enable不重置；该在线 master 参考不替代本地运行证据。

自然 v58 的 supervisor/driver/native此前实测仍活，未介入其调试连接或修改冻结程序/存档；无League通关终端验收。未提交或部署。Timer1实际接入、最终训练家ID、NPC/战斗随机流、完整剧情/通关后/活动及全部Dotzuki平台继续待办，完整复刻目标保持进行中。


### 2026-10-12：命名退出至新游戏最终训练家ID的原作连续基准，纠正未对齐读取

本轮继续上一阶段随机流进展，核对原作标题/命名/NewGameInitData交接并新增 trace_startup_id_rom.lua：从私有 boy/girl/rival OK-ready 即时存档分别重放2500帧，以每24帧 START0/release1、A2/release6输入通过命名、确认、劲敌和离场，采样仍为runFrame前同一边界。最终三个截图均已实际查看到卧室及说明对话，两次7500样本CSV和三个PNG逐字节相同。工具、状态哈希、截图及 acceptance/oracle 保存 assets/recreation-startup-id-live；check_startup_id_trace.py检查种子事件、全局LCG调用及实际ID字节。非全开机或名字拒绝重试的验收。

新长采样暴露旧探针的完整ID读法错误：SaveBlock2.playerTrainerId是+0xA处四字节数组，mGBA emu:read32对未对齐地址按GBA总线规则旋转，混入+8性别字段，原先女性/劲敌65536其实不是存储ID。trace_naming_rng_rom.lua和新工具现以read8分别读取+10..13并小端拼接。Unicorn算术工具使用mem_read原始字节，不受此问题影响，其65536种ID fixture无需改动。新工具首轮未对齐CSV保留 first-unaligned.csv，未将其作为接受ID证据。

重跑旧400帧三组基准两次，1200样本一致，正确trainer_id全部0；只有800个trainer_id值由65536改为0，其余case/frame/RNG/Timer/control/generated_lower完全保持。已更新checked-in naming_rng_live.csv和README，正确SHA256 4a289cfd575d4c4d54fdf632bcd49652c3c8eff344a0245ac9126fe0c04e9e33；旧SHA8e7eb00ba3e25c7fa428f26d65313c08c5805b6893b848da1ea764c50afefd99及历史原件保留，naming-correction.json记录精确差异。此前原作RNG/Timer1及退出设种子证据仍有效，但历史完整ID字段数值解释由此纠正。原先“尚未NewGameInitData，ID未发生初始化”结论仍成立。

接受长采样：男性frame27命名退出种子/低半63232；frame1749最终ID2120808192。女性frame25种子/低半24879；frame1749最终ID1578328367。劲敌ready源已持低半43082、无本段重新设种子，frame1053最终ID4009404490。每个ID变动相邻快照恰有两次共享LCG，第一VBlank、第二的高16位恰为ID高半，低16位恰为保存generated_lower；不是命名退出直接拿第一次Random拼ID，期间数百/上千VBlank仍推进。ID产生后三/四帧另有2/3次全局调用，完整原作trace保留，不能把后续全部帧概括成仅VBlank。

原作ResetMenuAndMonGlobals（new_game.c94–105）在标题退出调用时即SeedWildEncounterRng(Random())，当前native却在开场结束处才抽这个值；native还缺实际InitPlayerTrainerId。这是后续实际集成需一起修正的调用位置问题，不得仅在错误位置添加一抽便声称共享流对齐。当前Timer1实时事件/CPU相位、标题退出种子、每次PLAYER命名启停、最终ID及独立概率流初始化的运行时接入仍未完成。

本轮仅修改采样/审计工具、原作fixture和说明，运行时game.rs与上轮接受源码SHA7a9f9816ce095028217dc71159a71400c76c308dfb3084b241ed5a5154ca1b5b相同。对应真实game.update的post-seed原作RNG回归1通过/0失败（2543过滤），其断言使用RNG列而非ID列；不为工具修正宣称新的整套测试、native/Web build或浏览器运行。自然v58三个PID本轮已实测仍活，资金日志到263052、lead66，无League通关终端，未修改其存档/冻结程序或接入第二客户端；用户存档及原作即时档仅加载。未提交或部署，完整复刻继续推进。


### 2026-10-12：遭遇概率流设种子移至标题离场，开场结束不再重设

按已确认的原作 ResetMenuAndMonGlobals 调用位置，将独立遭遇 ISO 流初始化移至 CryScene case2 淡出结束、首次 LoadGameSave 之前；存档读取 hold 不重复执行，再次标题离场则重新执行一次。从 FireRedGame 开场结束/卧室初始化处移除原来的全局 Random→重新设种子，不能把这次错误位置调用保留为最终ID替代。标题 Timer1 SeedRngAndSetTrainerId 的运行时接入仍待完成，本轮方法消耗当时实际共享流而非伪造计时器值；不宣称当前概率种子数值和原作全启动已一致。直接绕过标题的 debug start_intro 不合成标题事件，开场测试显式模拟正确前置事件。

数据层 WildEncounterState::seed_native 按 SeedWildEncounterRng 原作行为仅替换状态、清 buff/steps，保持队首效果缓存及审计 draw count，不构造全新的默认状态。原作概率流结构位于020386d0，由BPRE SeedWildEncounterRng 08083214 的 literal08083228确认；ResetMenuAndMonGlobals 08054a28 在08054a48调用Random08044ec8，随后08054a50调用SeedWild。独立Unicorn执行5种输入0/1/1234/fffe/ffff，检查原结构12字节只改变rng及buff/steps，地形/ability/held item保留，seed-rom.json及脚本保留。这是原函数控制流，不是Timer1模拟。

沿上轮真正ID字节读取与相同START/A输入，新增原作rate_rng列采样男/女/劲敌各2500帧，两次7500 CSV完全相同；独立状态全部12012，从玩家/劲敌命名到NewGameInitData、卧室均保持。原先IDtrace所有旧列逐样本不变，rom-rate-acceptance.json保留地址溯源、SHA和范围。只证明已有ready-state以后时间线，不扩大为标题前半/姓名拒绝重试。

新增实际TitleScreen.update测试覆盖淡出未结束仅VBlank、结束那帧一次共享概率种子调用、flash hold只VBlank，以及两次独立离场都恰好一调用。强化真实完整开场测试：前置概率种子为raw1下一Random高半41c6，真实命名/Oak流程到卧室后保持，未在终点再抽取。标题15通过、rate3通过、完整intro1通过。随后独立supervisor完整2545注册项，2534通过、0失败、11既有忽略，终端0，source_hashes核对game/title/rate三份实际执行源码；Linux debug-server build及Web wasm32 check终端0。assets/recreation-title-rate-seed保留接受源码、程序/源码哈希、日志和acceptance.json。未新跑浏览器或宣称视觉/所有平台验收。

本轮使真实标题→开场→卧室的概率流事件位置更接近原作；Timer1启动/停止和精确相位、实际命名退出设种子、最终训练家ID赋值、入场后的其他共享调用、NPC/战斗旧独立随机流、完整剧情/通关后/活动和全部Dotzuki平台仍待完成。自然v58程序及存档未修改，无新的League终端验收；未提交或部署，完整复刻目标保持进行中。


### 2026-10-12：启动计时器/命名设种子/最终训练家ID运行时接通，帧内周期相位仍待校准

本轮将先前只有算术helper的身份链接入真实流程。StartupTimer维护启用位、16位计数和生成低半，启用中再次start保持计数，停止后start重新载入0；caller可逐周期推进，读取设种子与stop分离，能表达观测到的读取/停止间隔。实际帧adapter在Boot/Title/Game共用advance_vblank_rng中供给280896周期，再做一次VBlank Random。标题Startup case0启动，Cry case2在概率流初始化与读档之前seed/stop；IntroScene在DoNamingScreen玩家入口发Start事件，在玩家ReturnOut fade结束发End事件，FireRedGame同回调处理、共享流seed_native并保存低半，劲敌不发这两个事件。玩家拒绝姓名后再次入口重新启动，不能只做首次。Oak离场/实际NewGameInitData时调用init_player_trainer_id，消耗一个共享Random高半拼接保存低半。普通新游戏不再保留独立四字节流身份，直接跳到地图的legacy fixture构造器身份暂保留并标明用途，存读档沿实际保存ID。

这是一轮实际功能接通，而不是Timer1完成验收。当前运行时仍把事件放在逻辑回调边界，每帧仅供给整帧周期；尚无原作CPU帧内callback偏移、timer启动延迟、读取/停止指令间隔及端点抖动。seed/read和stop目前同逻辑边界，未套用原作两例54周期为通用补偿。原作低位种子/全部开场RNG仍不能保证数值一致；不能把原作400/7500样本或本轮绿测试当成精确相位已完成。API保留显式周期推进供后续校准，临时帧级粗糙状态继续列待办。

新StartupTimer测试覆盖未启用不计数、16位wrap、重复enable、seed后caller推进54再stop、停止3帧保持和重新启动；54为显式测试输入，不是运行时固定校正。data startup3通过，包含先前原ROM65536个种子ID算术及38个命名选择基准。新增实际Game.update测试覆盖男女各两次玩家命名入口/退出与劲敌入口/退出，向timer显式供给原作36275/43082读取相位，检查当前帧VBlank后seed、计数history保持、退出后只VBlank、不重复seed、劲敌不启用/不设种子；该原作数值由fixture供给，非自动计时的原作逐帧匹配。强化完整开场测试在真实离场单帧核对第二次共享draw（首为VBlank）高半、实际保存低半及恰好一个业务ID调用，保持标题独立概率seed未被改写。timer事件1、完整intro1、title15通过。

完整应用supervisor终端0：2535通过、0失败、11既有忽略，共2546项；game/title/rate/startup四份source_hashes与执行版本核对。Linux debug-server build和Web wasm32 check终端0。assets/recreation-startup-timer-integration保留接受源码、日志、diff、程序/源码SHA及acceptance.json。

当前native程序另跑男女各一份独立fresh流程，实际玩家重命名拒绝/重试、劲敌拒绝/重试及预设选择、Oak送别、卧室初始菜单和对应训练家卡片均通过。新ID1359654080（卡片低半54080），两份按相同命名后输入节奏运行，因此帧级模型结果相同，不将其当成男女原作CPU周期相位相同的证据。私有debug save分别写出再由新进程load，ID与保存JSON完全一致；identity.json记录哈希。已实际查看女性卡片和男性重载卧室PNG。此烟测通过debug newgame直接进开场，绕过标题，原作新鲜开机匹配及当前Web浏览器未做；不声称完整平台/原作逐像素验收。

Timer1帧内校准、完整boot/title/naming RNG基准、入场后共享调用、NPC/战斗旧随机流、全部剧情/通关后/活动及全部Dotzuki平台继续推进。自然v58冻结程序、存档及连接未修改，无新League终端验收；用户原存档未改，未提交或部署，完整复刻目标保持进行中。


### 2026-10-12：Timer1原作单指令周期探针，确认帧内位置差异

沿前轮已实际接通的Timer/ID，继续验证粗帧计时尚缺的CPU相位。在线mGBA文档和官方源码请求连接失败，使用当前真实runner同一 libmgba.so.0.10及配套本地官方头文件；不是因此停工或假定API。新增 firered/tools/compare/trace_timer_instructions_rom.c，经mCore单指令step、mTimingGlobalTime及ARM寄存器记录BPRE实际0800055c启动写、08000568读取、08000574停止写和08000578保存生成低半，ROM/即时档只读加载，校验BPRE rev0头。编译命令、库/工具/二进制哈希及源码保留 assets/recreation-timer-instruction-phase。

初次可执行文件因libzip.so.5未找到而退出127，补齐已有解包库路径后运行；初版把外部step边界PC当成执行中PC，Thumb减4的结果晚了一指令。已纠正为外部Thumb PC减2/ARM减4，并增加before_r4/before_control/before_lower，验证LDRH确实把R4从原值改为timer、STRH使128→0和低半真正变化；first-boy-pc-offset.csv保留早期偏移样本，不作为接受周期。

boy/girl/rival各400帧A15/release16：两次指令CSV、逐帧CSV和最终PNG逐字节相同。boy退出发生第39帧，读取前全局周期1679846067、读值36275，停止指令结束1679846121、停止寄存器36329；girl对应1688553271/43082→1688553325/43136。两条读指令开始到停止指令结束恰为54周期，最终保存低半等于读值、共享RNG已经seed到该值；劲敌无任何这些事件。这里的54是这两个实际调用路径，仍不改成全游戏通用延迟。

单指令结束和runFrame返回边界不同：与旧Lua1200记录相比，只有78个活动Timer端点多2–8周期，所有RNG/control/generated_lower/实际ID字段完全相同；停止以后counter相同。增加同一C runner的runFrame-only控制（boy400帧），逐字段与原Lua完全一致，确认采样端点差异而非把两个采样方法混成同一边界。oracle.json记录比较，不宣称新的step逐帧CSV与旧Lua全字节相等。

再从同一性别选择ready档，经相同周期START/A（女性额外首帧DOWN）推进男女各2500帧，两次指令/逐帧/PNG均完全重放；最终图片实际查看到对应男女卧室角色，metadata gender分别0/1。男性Timer启动指令结束1357372913，女性1357373006，相差93周期；读取指令开始同为1377608039。真实enable完成至read开始的elapsed分别20235126和20235033，mod65536严格等于种子50038和49945；停止均再54周期。两条启动到读取都跨72视频帧，但比72×280896多10614/10521周期，说明整数帧计时漏掉的是事件在帧内的位置。该93/10614/10521只属于这对状态和输入，不能按性别写死补偿或外推所有默认姓名、重试、音频/DMA时机。

本轮是更精确的原作运行证据与可复用工具，未修改game/title/rate/startup运行时，四份源码SHA与前轮2535全绿接受版本一致；不重复宣称新native/Web build、整套测试或浏览器验证。读取前/停止后不同事件点及采样器端点必须分别处理，后续校准不能只给整帧计时加一个固定常数。当前运行时仍是帧级周期供给，完整精确RNG/Timer验收未完成；NPC/战斗共享流、完整剧情/通关后/活动及全部Dotzuki平台仍继续待办。自然v58本轮实测三进程仍活、lead66/资金271404进入第8批准备，没有League终端验收；未介入其连接或修改冻结程序/存档，未提交或部署，完整复刻目标保持进行中。


### 原作 NPC 首次行动与共享 RNG 前置对照（2026-10-12）

本轮使用原作 Pallet outdoor 存档直接恢复每个受控 case，加速验证且保护原档。新增 tools/compare/npc_first_dock_cpu.c、verify_npc_first_dock_rom.py 与 docs/regression-npc-first-dock-rom 固定 CPU trace。实际执行 ROM sMovementTypeCallbacks(0x0839fbc8) 的 LOOK、三种 wander、两种 FACE、RotateCounterclockwise 和固定FACE_DOWN，共8类型×4种子×3模式=96 cases，每例帧0+160回调，总15456行。原Random入口08044ec8逐调用计数，每行共享RNG按计数独立LCG复算；不是另造端口模型生成fixture。

冻结8回调与已完成但未clear的held FACE_DOWN两种模式，前8回调均保留普通movement step0/delay0、零Random；第9回调解除后，对应rng/draws/step/delay/facing严格等于普通case平移8回调。初次可行动回调中LOOK/两轴FACE抽Medium、斜向FACE抽Short，存满额delay；wander抽Medium并同回调扣1；Rotate设置48不抽，固定方向不抽。seed0真实LOOK第1回调draw到24691、delay32，第33回调才第一次转身；wander第1回调delay31，第32回调才第一次pick。因此当前Game在创建对象时预抽的first_dock既消费过早，也使首轮倒计时提前一回调；必须先引入首次可行动回调的pending状态，再把private npc_rng接入共享rng，不能全局文字替换后维持原计时。

最终verifier重新编译probe并完整跑两次，重复CSV逐字节一致且与固定fixture逐字节一致，SHA256 b71307d5fe1700a2c9ac952c65a5aaefc0287a741e35f91d0b0123e0f8c5814c。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc、原状态SHA256 c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b 前后不变。首次采样错误使用Sprite+0x36(第4数据项)读delay，纠正为原SetMovementDelay实际data[3]即+0x34；旧trace.csv保留在ignored artifacts，固定fixture只收corrected。Python wrapper pin初版误把Clockwise地址当Counterclockwise，ROM表断言及时拒绝，修到080616f5后完成全矩阵验收。最终生产Game/title/rate/startup四份SHA仍与前轮2535接受版本完全相同；没有更改运行时，也不新增宣称Linux/Web构建或浏览器验收。

边界：这是关闭中断/QL、非sight trainer的受控原CPU调用，不是自然VBlank、sprite槽顺序、地图首次加载或实际成功行走的全流程；该存档几何下wander尝试被拒绝，不能用此证明成功行走。原代码未patch，后续验收使用临时ROM副本隔离sidecar；未改用户存档、未提交/部署。artifacts为assets/recreation-npc-first-dock-rom/accepted与acceptance.json。自然v58三进程3713170/3713171/3714529本轮实测仍活(约7h14m)，没有重启或连接介入。完整复刻目标保持进行中；NPC共享流/延迟初始化、Timer帧内相位及完整剧情/活动/多平台仍待完成。


### NPC 首次回调延迟初始化与 ReturnToField（2026-10-12）

依据前轮96组原CPU oracle，本轮修改Game：Npc新增first_dock_pending，创建/模板spawn/addobject/camera新对象不再预抽first_dock，删除seed_first_docks及所有地图创建直接draw点。tick_npcs在active/frozen/held guards之后执行首次正常回调，LOOK/Face/Rotate保留完整delay并停止本回调，wander保留Medium-1的同回调首次减法；固定/走动循环不额外停一帧。初次face_animation与原ObjectEventSetSingleMovement对应的QL face记录在实际回调发生，冻结和已完成但未clear的held动作不消费pending。独立npc_rng尚保留，下一阶段再合并共享rng，不能宣称本轮共享流已经完成。

原SpawnObjectEventOnReturnToField创建零Sprite数据、ResetObjectEventFldEffData清除single/held；Game recreate_field_object_sprites据此清除held、正常半步/慢速相位/旧delay，NPC从ObjectCoordinates::port(current)重新定位并等待首次正常回调。Continue已有saved-object/legacy两分支也不draw，保留原记录坐标/方向/序列再重建Sprite。本轮没有加入存档Sprite delay字段：原作ReturnToField也不保存这个fresh callback delay。

新增Game回归：对原CPU固定trace的全部96cases逐字段检查第0–10回调1056行（rng状态/draw次数/delay/pending与初始朝向）；不能把这称为全部15456行Game后续行动对照。另有真实addobject、selected held-face完成保留8回调、clear后draw、sprite重建中途坐标/旧held清理、freeze8回调再unfreeze的测试。旧trainer/wander tests判别pending初始化与转身/pick，首次turn=drawn delay+1，wander首次pick=drawn Medium；跑步sight在初始化后下一回调才wake，walkloops首回调仍开始step。inanimate动画测试先实际运行初始callback，再测试pause恢复；QL Rotate记录初始face+两次重复转向，nurse后次visit包含大厅两个初始NPC face而推进action_index 3→7。

中间完整测试2532通过/4失败/11忽略，四项分别为goldenNPC首轮计时、inanimate测试的隐含已初始化前提、nurse QL新增初次NPC动作索引、Rotate测试把初次face当已转向；均核查原因后修正，未放宽或跳过。新增ReturnToField代码首次编译i16坐标类型不匹配，同时发现native坐标须先转port；修正后专门断言(4,10)重新定位，避免+7地图边框偏移。新增测试local_id为Option需显式unwrap；原oracle RNG测试先误用带fixture seed mixing的new，改用from_native_state使全部4原始种子原值输入。

最终专项npc_ 32通过/0失败；完整监督2284533 terminal exit0，2537通过/0失败/11忽略，208.90s(监督214.00s)。生产Game SHA d94cb0fd986b851cd0369216326b82135d4ec7ce61ff172ffc9d8f6391479e93，与监督job记录一致；Title/rate/startup未变。最终Linux build exit0 13.56s，Web wasm check exit0 17.07s。Golden对照审计：smoke79全部状态不变；sight138中仅15记录NPC字段因首次行动+1回调改变，其他所有状态字段相同。regenerate产生的新fb候选在artifacts归档，因不具备独立画面验收，不覆盖现有fb；仅接受sight的15个NPC状态更新，smoke与所有旧fb保留。golden测试仍是既定with_fb=false，不能据此声称视觉原作对齐。

实际Linux QA用v57 m27e_seeker7.json副本，debug warp至Viridian PC大厅(11,2)，START menu180回调NPC完全冻结，关闭后160回调正常行动，debug save与新进程load保持map/tid/money。原checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变；运行binary SHA256 6cabeb24abdc408a933ced375855405ccaa7caa85720a32bc5a34c8aff2d0abb，副本save SHA fb96684c5d64cb8e989d64e5111c41c69cc93d2c899763fada0ac450300523da。大厅/menu/恢复/加载4PNG已实际查看，证明当前过程可运行，不声称自然地图到达、原地图完整渲染保真、浏览器视觉或完整scheduler RNG parity。证据assets/recreation-npc-deferred-init/acceptance.json与logs/QA。

自然v58继续使用冻结旧binary与原活动档，实测三进程仍活，最新lead68/资金327780/rematches51，未介入其debug连接或存档。未提交或部署。下一步仍需把NPC draw并入共享Random并验证VBlank/对象槽执行顺序，Timer事件的帧内相位、完整故事/活动/通关后与全部Dotzuki平台尚未完成；完整复刻目标保持进行中。


### NPC 接入共享 Random 与 Sprite 回调顺序（2026-10-12）

本轮移除Game独立npc_rng字段/fixture seed，首次/后续停留、Look/Face方向、三种wander方向及拒绝移动后redock全都使用Game.rng，与VBlank、场景脚本、野生创建共享。首次pending/frozen/completed-held guards保留。tick_npcs普通AI以实际allocated Sprite ID升序执行，依据原sprite.c AnimateSprites 304–318逐槽callback，再AnimateSprite；不以Npc模板vector顺序消费Random，无allocated sprite的对象不执行普通AI。

新增真实Pallet两个对象deactivate后逆序addobject回归：模板vector A<B仍保留，spriteIDs变为B<A，一次update严格为1VBlank+2NPC首次dock，分别核对第二/第三LCG的Medium值及全局raw/calls。真实statement stub驱动4update，其第一个为VBlank→script Random，后三个VBlank；raw/calls与VAR_RESULT均逐步核对，再冻结两NPC下次只有一VBlank。原CPU96cases的第0–10回调1056行仍全部精确比较，但现在直接针对共享rng。旧方向/停留单体表测试明确冻结其他NPC普通callback，保留身份和碰撞体；多对象顺序、跨script与完整Gameupdate使用独立整合覆盖，未把共享流改回兼容私有流。

初轮full 2534通过/4失败/11忽略211.02s：golden共享rng变化、grass测试以tile取整误判action start、Rock repel返回后额外NPC首dock、新增script测试漏计statement helper的4VBlank。NPC描草测试改以walking_to捕获真正首像素/action发行，保留全部遮挡/像素/前后层断言，固定raw0且实际Gameupdate推进。新增script测试按实际helper的4帧+1业务调用核对，而非把其当直接函数调用。第二轮full2537通过/1失败/11忽略236.46s仍是repel额外5draw；先freeze NPC仍不够，因为helper的ReleaseEnd会真实release。诊断记录证明accepted case调用89/frame4、NPC仍frozen+pending；repel case调用11/frame4，五个active LOOK_AROUND全部从pending/frozen变为正常首dock。最终repel同时断言这5对象完成首次初始化、2selection+5NPC共7业务draw以及含4VBlank的11步LCG终态；没有造敌，没有放宽计数。原accepted85-draw GEODUDE50/PID68499fe3/IV[0,31,13,12,3,8]和transition不再业务draw均保留。临时诊断代码已移除；首诊断编译误写sfx.frame字段而不是frame()方法，已纠正并保留日志。

最终共享stream/full监督2674667 exit0，2538通过/0失败/11忽略192.90s(监督193.13s)。Game SHA 226a7afa714fc717b37d620f31d85cd03cafe0e9a71f79d714bba6bd84c039ed 与监督source_hashes一致；Title/rate/startup均未改。最终Linux build exit0 9.35s，Web wasm check exit0 13.71s。Native最终binary SHA cf47f461c5de92e85c501909af91a067a636cc667daccd97bc060ea57e5e470a；v57副本PC大厅160idle=168共享draw(160VBlank+8NPC)，菜单180callback=180共享draw且NPC完全冻结，关闭恢复行动、debug save/新进程load均通过。原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变；private save SHAb85e13275bdd2e56025da81cb5d43e14fc6d1149f87b360b7d7f50f8eedb5287。4最终PNG逐字节等于已查看的中间运行大厅/menu/恢复/加载图片，不是浏览器或完整原作地图视觉接受。

Golden审核：smoke79记录仅78 rng/rng_calls变；sight138仅137 rng/rng_calls及14NPC状态变；其他全部状态字段原值严格相同。只接受这三类已解释状态，所有旧fb保持，regenerate新fb候选另存artifacts。不是盲目更新整套快照或视觉hash；既定golden对比仍with_fb=false。证据为assets/recreation-npc-shared-rng/acceptance.json、golden-diff、两轮intermediate-full、最终terminal/源码diff和private-native QA。

另获得下一行动的明确原作证据：scrcmd.c455–461 ScrCmd_random读取单个u16 VarGet参数，Random()%max；当前Game27050附近却把它作为lower/upper区间，导入Stmt保留原宏参数。objects/triggers/map_scripts实际共有4处random：3处上界3、1处上界4，涉及Cerulean Lass、Slowbro和Celio/Bill事实对话。pending-script-random.json保留逐路径/参数，运行时修正尚待下一阶段；本轮script测试只证明共享流，不证明旧bounds dispatch正确。BattleScene仍有自己的rng，完整battle共享、Timer帧内事件相位、effect callback时间顺序及全原作scheduler parity也未完成，不能从NPC这一步称完整RNG保真。

自然v58继续只读，三进程最后实测仍活约7h43m、最近lead68/资金338220/rematches51；没有重启、修改其冻结binary或活动档、连接介入。未提交/部署，完整复刻目标保持进行中；下一步先修上述4处剧情random参数语义，再继续Battle共享及完整剧情/活动/全部Dotzuki平台验收。


### 原剧情 random 单上界与四组对话恢复（2026-10-12）

本轮根据scrcmd.c455–461修正Game random：原作单个u16 VarGet上界，结果Random()%max，不是lower/upper区间。通过Vars原生表读取命名/数值变量别名，或解析立即数/十六进制常数；依旧只消费一次共享Random。原US rev0实际余数helper对divisor0返回0但Random仍执行一次，运行时以bound.max(1)保持该二进制行为，不宣称C语言%0的可移植语义。共享NPC/script整合测试改为random VAR_0x8004，设置最大值65535；65535不能当原作直接立即数编码，因为>=0x4000会被VarGet作为变量ID解释。

新增verify_script_random_rom.py直接执行未patch ROM ScrCmd_random0806a5dc、半字节码读取器080698f8、VarGet0806e568、Random08044ec8和原unsigned remainder081e4684，结果020370d0、共享RNG03005000。Unicorn只供应受控ScriptContext/保存和special变量RAM，不供应VBlank/地图scheduler。22raw seeds(含反推Random结果0..15、65534/65535)×20常量/saved/special/VAR_RESULT-self输入=440原CPU记录，每条核对结果/原LCG/Random入口一次/scriptPtr前移2字节/return0。两次完整运行逐字节相同，固定trace SHA c161fb6eb6ba6158bc97709202bb795931b2570ae7423a55e8e9f2c7984c1d77；随后再运行两次逐字节匹配固定fixture，verifier没有覆盖fixture路径。原ROM SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc前后不变。初探索把65535作为立即编码导致Unicorn无效指针读取，确认该编码是variable ID后改为有效变量value65535，不把非法literal样本收进fixture。

Game回归440条全部经真实statement dispatcher逐字段匹配：显式把首次VBlank推进到原CPU输入seed，oneRandom后再算helper剩余3VBlank，终态为5calls。名称/hex/decimal alias、VarResult作为读取上界再写结果、max0/max1/extreme都覆盖。另运行原已导入4root的13随机分支：Cerulean Lass Sonicboom/Punch/Withdraw，Slowbro snooze/loafing/turned away/ignored，SSAnne厨师salmon/eels/beef，Celio Bill Abra/Goldenrod/milk。每分支核对完整Dialogue原文本label、VAR_RESULT/copyvar，Celio还核对Fame Bill=13、fact3/4/5。

13分支是原场景中的post-greeting ScriptContext checkpoint，不伪装成完整自然剧情。在测试调试中先误以为start_script_at只初始化context，实际上它会立即执行到greeting/lock等待；仅改frames PC不能清除Box wait。已改为直接恢复原checkpoint的frames/wait/已关闭greeting，再让真实Game.update执行实际原语句，没有替代stmt。Celio设置原源码要求的scene7，避免scene0 OnFrame启动初见Celio；这也是原Celio主入口进入BillFact的真正条件。前7基本分支正确、CelioBox阻塞的中间日志保留，未修改生产Box等待逻辑去迁就测试。

最终专项2测试通过(含440rows+13branches)1.93s；全app监督3060500 exit0，2540通过/0失败/11忽略208.47s(监督208.70s)，Game SHA e9c6f44c507d04265f9597ad55417f68314b554ceeb0e142271eddd14ac60c3d与job源码一致，Title/rate/startup未改。Linux build exit0 16.21s，Web wasm check exit0 5.32s；不更新goldens，因为无需接受新回放差异，现有golden检查自然通过。

实际Linux QA用v57私有复制，debug warp至真实NPC相邻格，经正常A交互/前置greeting/随机对话/全部Script释放，4root都通过：Lass选择Withdraw、Slowbro turned away、Chef salmon、Celio Bill first-mon Abra。Celio通过已授权私有fixture set_var(scene7)模拟post-quest，并非声称自然完成Ruby/Sapphire。Native binary SHA21b45a95b0859ffc70659402779b10f93fe738a711e9365e81569d7f95fd332e；原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变；副本save SHA f3438177e559a79148d68ee658424b875ebfee9a9c5cb548a198ab811ca9ae8e。初QA误把text/lines.json当平字典导致KeyError，改读其lines字段；中间Celio截图尚未打完字，最终截图等待dready，4幅最终first-page-ready PNG实际查看，包含命令文本、mon反应、料理与Bill问题首屏。Native只观察每root一个实际随机结果；13完整选择由前述checkpoint测试覆盖，不把两者混成native全组合或完整原作渲染验收。

受控原CPU/fixture/README在docs/regression-script-random-rom；全部日志/中间print截图/最终原档校验/源码diff在assets/recreation-script-random/acceptance.json等。无用户原档改写、无提交/部署。自然v58三进程最后实测仍活约8h28m，lead68/资金350748/rematches51、返回pitstop；未介入连接或活动档。此修正恢复原对话随机分支，完整Battle共享RNG、Timer帧内事件时机/其他effect callbacks与完整剧情/活动/各Dotzuki平台仍需继续验收；完整复刻目标保持进行中。


### Battle 与场景共享 Random 所有权桥接（2026-10-12）

本轮检查Game所有6个live battle安装点(TrainerTower单/双、普通Trainer单/双、wild/Safari、roamer)与single/double update出口，发现额外用Game.next生成private battle seed，之后Battle/Double独立mix seed且战斗业务draw不回写场景。现在single安装时采用完整Game rng(state+audit)，active single update/exit visuals先接当前VBlank后的Game rng、结束立即提交；double update_ui同样先接后提交，且提交先于finish_double取走session。Trainer/Tower/roamer去掉额外seed draw，单打只传当前state作为无draw constructor占位、安装后采用完整共享audit；wild原PID作为enemy数据保留，不再成为独立live combat随机种子。

Double constructor会运行entry_abilities，Trace可在此draw；不能new(seed)后再覆盖rng，否则丢失draw。新增new_trainer_rng内部构造与new_trainer_shared，Game把rng在构造前交入，入口draw立即回写Game；旧seeded公共constructor只用于独立component fixtures，继续复用相同body而保持其既有逻辑测试确定性。两battle的rng字段仅pub(crate)供Game边界交换，不发布外部存档格式。Game caught naming/move-learning回调检查为文本/状态操作，无额外rng调用；暂停期间Game继续VBlank，下一active battle update获取当前owner，而不是从暂停前detached值恢复。

新增整合：实际Game.create_field_wild_mon→wild handoff不额外seed；普通A实战3000回调预算内胜利→field return，逐frame核对VBlank至少一次、按draw delta推进原LCG、active battle rng与Game完全相同且实际战斗存在业务draw，返回后场景沿同一stream继续。Double Porygon Trace对Sturdy/KeenEye两敌构造严格1draw，Game/db同时提交原rand_step(1)，再一次真实Game.update共2calls，构造调用不会被晚覆盖丢掉。focused shared_ 16通过/0失败4.33s。初full2541通过/1失败/11忽略206.70s，仅golden trainer交接extra seed移除后差异；全部业务/剧情/旧battle component tests自然通过。

Golden审计smoke79所有state不变；sight138仅最后3记录rng/rng_calls变，每条计数恰少1，raw是原trace前一LCG状态。其他全部state严格相同、所有旧fb保留；只接受这6个已解释值，新regenerate fb候选单存。最终full监督3652051 exit0，2542通过/0失败/11忽略201.83s(监督208.13s)。source6份SHA均与final job一致：Game49e92873074b458ff83c75b396bdfab12e6b4cf3e30e4be770b23c0e10d8dcfc，Battle b3cfc152152c46deb75117517203b76e6bc4cded3fc2b95b702c86e8e47a1a59，Double be40af3f8df4bf1398eab19c727eea8a014b15787be27e522f4bff62b0a21f79；Title/rate/startup未变。Linux build exit0 17.19s，Web wasm check exit0 24.48s。

真实Linux save-copy QA经实际bag GOOD_ROD USE第一竿钓到HORSEA，进入战斗idle30仅30Game VBlank，共享场景audit观察到实际A攻击的额外业务draw；普通输入完成战斗回Route19。初capture在mode已经overworld但fade尚黑时拍下，补等90回调后最终field PNG正常明亮，battle/settled-return两PNG实际查看；没有改生产fade逻辑去迁就观测。最终binary SHA615e10674021d6d4c2f2fc274fbcb952ba82c202929df43d207b27de1c91786b，源v57 checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120前后不变。QA使用独立复制文件和独立debug端口，源档/自然v58不受影响；同阶段初结果打印误用battle.enemy键产生KeyError，不影响已完成QA，最终报告使用实际snapshot结构。

范围：这是live Random所有权桥，不是原作所有battle随机调用或帧时序已经验收。原battle_main.c1577/1589/1607/1621创建Trainer mons以OT_ID_RANDOM_NO_SHINY调用CreateMon；pokemon.c1783–1790实际Random32并对shiny OT重试，这些原创建draw及其时机仍需接入，不能拿删fake seed替代它们。Double入场ability仍在原端口constructor phase发生，准确native phase待后续；动画/效果可能独立随机、Timer帧内事件以及完整scheduler需继续核对。没有新原ROM完整battle录像/CPU时间对齐，因此也不声称全battle parity。文档docs/regression-battle-shared-rng.md与artifacts assets/recreation-battle-shared-rng/acceptance.json、源码diff/中间full/golden/native-protocol保留全部边界。

自然v58三进程最后实测仍活约9h02m，lead69/资金365364/rematches51，未重启或介入其活动档/连接/冻结旧binary。无提交/部署，完整复刻目标保持进行中；下一步应原样补Trainer/roamer创建相关Random业务和入场phase，随后继续动画RNG/Timer/完整剧情与各Dotzuki平台验收。


### Trainer OT 原初始化与双打出场特性阶段（2026-10-12）

普通Trainer队伍的原CreateNPCTrainerParty在CB2_InitBattle、场地过渡结束后创建；固定PID/IV之外还调用OT_ID_RANDOM_NO_SHINY。现新增assign_nonshiny_ot，以原Random32低半优先两次draw生成OT，闪光候选按原xor门槛重试。Game普通单/双Trainer保存pending，过渡期间不draw OT，在第一个active battle callback按队伍顺序通过共享Game RNG赋值。Tower另有原初始化分支，本轮不套用普通Trainer OT；roamer原CreateMonWithIVsPersonality用固定IV/PID、player OT，核对确认重建零draw。

Live double entry abilities从constructor移到全部send-out intro完成后，Trace经过active共享update桥回写；独立seeded constructor保留现有component fixture setup。新增Game测试检查完整Trainer单/双过渡每回调仅VBlank、首battle callback逐队伍OT、roamer零draw、Trace等sendout后再draw。原ROM受控Unicorn执行完整CreateMon 0x0803da54，41rows(25非闪光OT+16player OT控制)，故意闪光候选覆盖一次/两次拒绝；重复两次字节相同，trace SHA fd30bd054e7f3389f132fb1cb5649011ab29a4ed22a9ad0eb2bb77f8c7c8a853。Rust helper逐项对照25rows通过。

初full2543通过/1失败/11忽略206.64s，仅旧rematch cleanup fixture绕过初始化却把新增两OT draw算作cleanup。修正fixture先完成CB2_InitBattle再重置audit，保留原cleanup3/后续4calls断言；没有删除业务draw来迁就测试。最终full监督35041 exit0，2544通过/0失败/11忽略206.68s(监督219.57s)，7份源码hash与job全匹配。Linux build exit0 19.25s、Web wasm check exit0 30.68s；无golden更新。

经授权使用v57私有副本、独立进程/端口warp至Lorelei真实房间入口，原入场walk与正常A交互触发战斗。native观察到最后13transition callbacks每帧仅VBlank，首active battle callback1VBlank+10OTdraw，五只mons预测OT与全stream一致。科拿intro PNG实际查看；原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。初QA误用encounter识别Trainer过渡，改为实际trainer_intro模式；中间失败日志保留。这不是自然完成League；完整过渡范围由Game测试覆盖，不把13native帧说成全部过渡。

完整证据assets/recreation-trainer-ot-init/acceptance.json、源码diff/初final full日志/native protocol与docs/regression-trainer-ot-rom。精确CPU/video phase、entry特性速度排序、PokeballsTrail原Random选边、动画effect RNG及完整剧情/活动/平台验收仍待推进；本轮不声称全部battle或完整复刻已达成。原长期v58未重启/未介入活动存档，最新日志lead69、资金379980、rematches51。无提交/部署，完整复刻目标继续进行。


### PokeballsTrail 原随机选边与共享流阶段（2026-10-12）

上一轮Trainer OT/出场phase已验收，本轮继续审查发现Game.start_trainer_battle仍用play_frames&1代替原PokeballsTrail_Main Random&1；旧M729为保持battery战斗结果规避原draw，这是历史兼容替代，不能保留为最终复刻。现创建trail不draw，live step_shared在body_frame=1之后的Main(第2body callback)通过共享Game RNG消耗一次Random，之后所有crossing/end无选边draw。Init/两次灰闪/交接保持原端口phase，单独component step仍可固定side用于既有运动素材测试。

原BPRE delay table定位Main0x080d144c；受控Unicorn执行原Main/memcpy/Random0x08044ec8不改指令，FieldEffectStart0x08083444拦截记录五次原gFieldEffectArguments，不执行效果renderer。260seeds共1300spawn rows每case恰1Random，交替侧/起点/Y/延迟全匹配，重复两次字节一致，fixture SHA403a1c6ac47d18cbbce83d063578cce7e74059f22f6c6bf656665c3d0138cc1f。Rust对应1300rows并核对Init/end零draw，专项1通过0失败；Game五seed完整Trainer过渡检查Main1VBlank+1side draw、其他回调1VBlank、OT仍pending直至handover，专项1通过0失败0.95s。上一轮Trainer OT测试明确计入Main选边，继续验证OT不提前。

完整app监督140685 exit0，2545通过/0失败/11忽略203.89s(监督211.98s)，8份source hashes与job匹配。Linux build exit0 7.98s、Web wasm check exit0 14.38s；没有更新golden以隐藏原draw差异，现有golden自然通过。使用已授权v57私有fixture仅删除Rick defeated marker，warp至原ViridianForest Rick相邻格后正常A交互。90个native观测transition callbacks中Main在frame35恰多1draw，其五起点[-16,256,-16,256,-16]与共享state606640944预期一致，其余callbacks只有VBlank。midtrail PNG实际查看，源checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，native binary SHA f3b8fd8414140f75053c674daba2af1c5647cf7f83d75426041eeeb18d55cbba；副本独立进程已关闭，未介入活动v58。

证据docs/regression-trail-random-rom与assets/recreation-trail-shared-rng/acceptance.json、原CPU矩阵/源码diff/native protocol/完整测试日志；M729 notes补注历史替代已废除。范围是原选边Random与ported task phase，不宣称FieldEffect完整renderer、精确原CPU/VBlank排序或自然全剧情通关已验收。entry特性速度排序、动画effect RNG、Timer帧内时机及完整剧情/活动与各Dotzuki平台仍需继续。无提交/部署，完整复刻目标保持进行中。


### 双打入场特性顺序与候选随机消耗（2026-10-12）

本轮依据原battle_main.c2856–2891 TryDoEventsBeforeFirstTurn核对：native ids[0,1,2,3]按GetWhoStrikesFirst(...,TRUE)两重pairwise排序，同速每比较一对新Random&1；ON_SWITCHIN天气按速度排序，随后Intimidate/Trace按native id扫描(battle_util.c2217–2290)。DoubleBattle此前固定Player0/Player1/Enemy0/Enemy1交错weather/Trace/Intimidate。现初始entry独立三个pass，天气速度排序、威吓native id、复制native id。live仍等sendout结束，standalone仍可constructor immediate setup但使用相同正确顺序；没有为保持旧component RNG而保留错误顺序。

Trace此前不管候选总是draw，现恰两名活着且ability非NONE候选才draw；单候选直接取、零候选保持Trace。原TraceActivates script3932–3936仅打印/end3，不再对复制得到Intimidate立即降攻击；换人entry同样先weather/原Intimidate再Trace，移除调用者第二遍威吓。Double eff_speed补原weather×raw→stage→Thunder Badge110%→MachoBrace/2→paralysis/4整数顺序，Game普通/Tower双打安装传FLAG_BADGE03_GET到独立speed_badge，原攻防BadgeBoosts不滥用。Quick Claw保留现有random_turn_number比较；其初始跨battle值仍未核对，不能声称此分支全原对齐。

新增3tests覆盖不同速度天气覆盖及weather→Intimidate→Trace消息顺序、初始/换人复制威吓不再激活、全同速6次fresh pair draws、Trace0/1/2候选及fainted排除、weather/stage/badge/brace/paralysis整数值。初full2546通过/2失败/11忽略213.50s：新文本断言错找ATTACK fell改查实际INTIMIDATE；旧Game共享Trace fixture真实有一对同速，补原pairwise tie draw预期，保留此同速场景并逐步LCG验证VBlank→tie→Trace，未改速度规避。最后full监督320816 exit0，2548通过/0失败/11忽略208.19s(监督227.15s)，8份源码hash与final job一致。最终Linux build exit0 3.16s、Web wasm check exit0 3.58s，goldens未改。

Linux native受控v57私有copy只移除Twins defeated marker，并设置玩家慢Drought/快Drizzle ability+speed fixture，在Route14原NPC正常A交互经真实sendout，intro天气0，完成entry永久sun2，验证快Drizzle先于慢Drought覆盖；最终binary SHA3acb9a464cbcaf90f20f5be68338dbe3b741176832544ed885cc21dee856c195，final Twins PNG实际查看。初落点在训练师视线内，face(up)失败后改侧面相邻格(11,51)正常交互；没有改生产输入/视线去迁就测试。原checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，副本独立native已退出，不触碰长期活动v58。这不是自然获得合法天气队伍或自然全流程验收。

证据docs/regression-double-entry-order.md、assets/recreation-double-entry-order/acceptance.json/source diff/初final full日志/native protocol；前一OT README更新后续排序状态。本轮为原源码支持的语义与随机消耗修正，没有新增original CPU oracle。特性目前在sendout结束时一次应用，原逐条battle script等待/动画回调、Forecast/复杂同时换人的全局armed flags、QuickClaw初始状态、精确CPUphase与完整renderer仍需继续；完整剧情/活动/各Dotzuki平台验收仍未完成。无提交/部署，完整复刻目标保持进行中。


### 双打入场提示、等待与动画阶段（2026-10-12）

上轮正确的entry排序仍一次性应用所有effects后立即Choose，入场messages滞留首turn。本轮增加DPhase::Entry，在两侧sendout materialization完成后排序并分开weather/逐目标Intimidate/Trace事件，事件到达时才变更状态；各提示耗尽后才开放Choose/bounce。按现有battle control-code printer显示，A/B只加速glyph不跳过固定wait；Entry不接受menu动作。Trace接short pause32+waitmessage64；天气打印/controller后接General_Rain/Sun/Sandstorm；威吓General_StatsChange先于text、原attack-minus-one参数22与实际目标species，再waitmessage64。四battler动画绘制复用Focus Punch路径，转发动画SFX。新MoveAnim.set_table_arguments仅pub(crate)，不改存档。

3新tests验证天气逐页覆盖/动画/菜单阻塞、威吓两目标分别变更、held A不能跳过Trace pause/wait。初live_ focused31通过2失败45.22s仅old settle_intro在Intro退出就当已ready。首full2539通过12失败11忽略220s；全部是旧UI/Game/Tower fixture四次A后立即选招、旧helper结束却要求血条clock0、或要求已显示的entry消息留在首回合。统一真正等待Entry/血条落定；两专项血条slide tests显式单独归零clock，保留原位置和21/43frame断言。原message断言检查生成后再检查Choose queue空，不把新队列消费迁就成泄漏。第二full2551通过0失败11忽略194.29s，仅证明当时source，随后原文本修正另跑final。

Native初截图揭示sun caption超长单行裁切，按原battle_message.c263/279/284/285改原显式newline/天气措辞/Trace对手名称与prefix/能力名spaces，威吓使用原cuts措辞。最终native save-copy回归仍Route14原Twins交互，受控副本仅去掉Twins defeated marker并设置快Drizzle/慢Drought能力速度；观察weather0→1→2和完整两入场pages，最终What will行动prompt无残留；原v57 SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变。final rain/sun/menu三PNG实际查看，均显示完整两行。final native按5callbacks采样，275/380callback观察计数是该fixture记录，不当作原ROM精确时长；binary SHA02e123094d85995dd67b91d3ae9d7baf870280bb218d37669e17cea682acb870。副本进程已退出，未介入长期v58或用户活动档。

最终full监督634020 exit0，2551通过/0失败/11忽略215.47s(监督226.16s)，9份source hashes与job一致。final Linux build exit0 2.81s、Web wasm check exit0 11.81s；golden未改。原脚本来源battle_scripts_1.s3918–3924/3932–3936/3979–4019、setgraphicalstatchangevalues/STAT_ANIM_MINUS1=22；本轮没有original CPU oracle。证据docs/regression-double-entry-pages.md、assets/recreation-double-entry-pages/acceptance.json、初/二/final logs、source diffs/native protocol与三最终截图。

范围：已修复入场提示被跳过/滞留与天气文本裁切，逐页语义和现有动画路径验证；精确printer registration/pause先后、威吓mutation相对pause、空/guarded扫描、original控制器/逐指令返回仍待原trace；Forecast/form callbacks、动画private RNG共享流、复杂armed statuses未验收。Standalone seeded component constructor仍immediate，旧prequeued fixture消息没有live typed animation计划；生产Game全部双打走shared path。本轮不声称完整renderer/自然合法天气队伍/自然全剧情通关或完整复刻。无提交/部署，完整复刻目标继续。


### 战斗 MoveAnim 共享 Random 所有权（2026-10-12）

本轮核对MoveAnim两个已实现Random入口：script sprite creation的MoveAnim::random与运行中sprite callback的AnimCtx::random。此前二者虽互相共享u32，但来自按label/turn混合的固定private seed，动画消耗不回写Battle/Game。增加累计rng_calls审计和tick_shared：每回调采用Battle当前完整state，执行同一tick body，再按本回调实际draw delta推进owner审计，debug断言最终raw state相等；无额外seed draw。单打move_anim、双打Entry weather/stat动画与Focus Punch setup全部接共享battle owner，已有Game bridge继续包含VBlank/回写；paused animations下一回调采用中间field/business消耗。standalone tick保留确定性fixture seed，未改既有动画算法/素材捕获。全仓MoveAnim调用检查其他用途是preview/fixture或SFX引用，生产Game当前相关路径为这三处。

新增3tests：4seed随机splat variant→x→y三draw原顺序和实际affine/jitter；WishStar第3回调生成starlet、ctx恰2draw；动画暂停跨7个外部draw和随后VBlank，第二splat使用最新owner，不恢复旧private流。focused3通过0失败0.01s。完整app监督798547 exit0，2554通过/0失败/11忽略206.84s(监督219.83s)，9source hashes与job匹配；Linux build exit0 6.96s、Web wasm check exit0 16.00s，golden未改，全部component captures自然通过。

真实native save-copy QA保留源v57，受控副本仅将lead首move设为FLAIL，经真实GOOD_ROD USE第一竿钓到HORSEA Lv13，正常输入战斗并返回Route19。92个FLAIL observed animation callbacks核对每draw delta的原LCG；仅frame30有1VBlank+2随机splat draw，before3621553934→after3596680571严格三步；其他观察回调仅VBlank。native FLAIL随机splat与settled field-return两PNG实际查看。source checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA9cbc9bcae4b58c69b19cc8dc95f01fbb6d278c75223ebfbde8f7212194ee6cb1，私有native进程已关闭。注：FLAIL为受控Charizard招式fixture，非声称自然获得合法Charizard招式。此前commentary中文招式称呼不准确，以FLAIL原标识和协议为准。

证据docs/regression-animation-shared-rng.md、assets/recreation-animation-shared-rng/acceptance.json/source diff/focused/full/native protocol；上一阶段Entry docs更新桥接状态。原算法参考AnimHitSplatRandom(battle_anim_normal.c944–957)、AnimWishStar/MiniTwinklingStar(battle_anim_effects_3.c2077–2160)、random.c，但本轮无original full CPU/scheduler动画oracle。这是所有已实现MoveAnim Random入口的所有权/计数桥，不是原所有sprite/task算法或exact callback phase已验收。专用ball/evolution/field动画另需审查；普通双打攻击的完整动画路径仍缺失，应继续实现，完整剧情/活动与各Dotzuki平台也仍未验收。无用户原档改写、无提交/部署、未介入长期v58；完整复刻目标继续。


### 双打普通行动控制器与消息续执行（2026-10-12）

为接普通攻击动画，先核查发现live Double在第二名玩家选择后通常同步算完4名actions，只有Focus/EXP/learning会挂pending_turn；后续PP/Random/HP/残余都在前面消息结束前结算。新增live_action_callbacks(仅Game shared constructor启用)，将原pause_turn_for_learning扩大为pause_turn_for_controllers，保留包括Ask在内的reward条件；普通action/item/switch产生消息后保存原actions/order/next，消息消费完成再继续下一行动，末尾残余只一次。Standalone seeded component继续原同步API，不把它当真实UI时序。另发现selected player switch只entry_intimidate，漏weather/Trace，改用同对手相同entry_abilities。

2新tests覆盖第一人PP已花/另3人未花、20无inputUI回调无later RNG/残余、page后4人各花1PP且turn/residual恰一次，以及玩家换人Drizzle已起但partner PP未花；加既有live learning focused共3通过0失败0.33s。完整监督974455 exit0，2556通过0失败11忽略195.15s(监督202.12s)，9源码hash与job一致。Linux build exit0 6.82s、Web wasm check exit0 10.30s；没有改golden。

Native受控v57私有copy移除Twins defeated、lead首move设GROWL与两玩家独立速度，原Route14 NPC交互/两次选择进入第1action。45idlecallbacks严格45VBlank、raw LCG45step，partner PP及双方HP不变；正常A翻完本action后partner才花1PP。源档SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHAb2ba117e8d001bab5ad93af76509f302613d6640dd453eaa367a72ce60f07629，私有进程已退出。证据docs/regression-double-action-callbacks.md、assets/recreation-double-action-callbacks/acceptance.json/source diff/full/native protocol。未声称本stage完成普通双打动画：单招内target/hit/secondary/HP计算仍同步，需要真正动画/伤害阶段和原脚本callback边界；完整剧情/活动/平台目标继续。无提交/部署。

中途用户询问其他PR跟进，已只读检查当前repo无open且PR1已merged，再发现dotzuki82与open-pokered143/144/147等open。144有PC数量输入回归失败，147原日志IWRAM预算链接失败，143检查绿但仍open，82构建绿/一个docs review失败且workflow未完拿不到log。已向用户索取具体PR，尚未改其他repo/评论/merge或把检查状态当作代理停工原因。完成本地stage记录后仍保留完整复刻goal。


### 双打动画flank坐标与自我目标素材属性（2026-10-12）

继续审查普通攻击动画前置发现MoveAnim defaults仍single centres(72,80)/(176,40)，Double渲染人物已在four positions但Focus准备/Entry粒子、坐标任务仍读single。新增pub(crate) bind_double_pair在新动画首回调前按玩家/对手实际flank绑定；原battle_anim_mons.c31–48 sBattlerCoords literal双打为(32,80)/(200,40)/(90,88)/(152,32)。Focus按named slot，Entry Intimidate按真正target slot接入。另pic_offset_y_side/mon_pic_size_side的ANIM_TARGET此前永远读attacker另一side species，即self-target读错素材，改按真正battler_slot_of选species/front-back attrs。新增double debug anim当前label/frame/actor/anchors，方便CPU/native场景对齐，无产品UI变化。

3新tests包含8个对手侧actor/flank组合literal坐标、两side自我目标素材、Focus四构造与威吓第二target caller binding。pair专项1通过0失败0.00s、wiring1通过0失败0.21s，第三self属性由full覆盖。完整监督1222206 exit0，2559通过0失败11忽略191.43s(监督215.20s)，9源码hash与job一致。Linux build exit0 5.91s、Web wasm check exit0 27.83s；golden未改。

受控v57私有copy只去Twins defeated/设置GROWL与右玩家FOCUS_PUNCH和速度，原Route14交互/选择触发Focus准备；实际actor player1、attacker/target self[90,88]、pair右[90,88]/[152,32]。最终按每callback观测frames0–11，从General_FocusPunchSetUp0–3进入EndureEffect4–11，全程同actor/anchor，无普通action PP支付。初用固定frame12/18拍摄仅看到晚期28、没PNG；改短按键后0–3仍无可见粒子，原因采样把child label当作动画结束，现按actor继续跟踪原call链、入选择前另等60callbacks血条落定。没有改生产动画去迁就采样。最终frame6/9 native PNG实际查看，右Oddish旁出现Endure/Focus准备粒子，四血条正常落定；这是当前native渲染定位检查，不是原ROM framebuffer差分。源checkpoint SHA9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，binary SHAbea1b29f6b8b2873e8cb19eb99c6b64f9abf1041655779f09373ac644993dd47；副本进程已退出。Oddish FocusPunch为受控fixture，非自然合法招式主张。

证据docs/regression-double-animation-anchors.md及assets/recreation-double-animation-anchors/acceptance.json/source diff/所有中间native协议/PNG/final full日志。范围仅当前两side selected pair/单actor general animations；普通双打攻击完整动画仍未接，同side独立伙伴/ANIM_*_PARTNER身份需扩展解释器两anchor模型，原CPUphase与全4人palette/renderer未验收。完整剧情/活动/平台目标继续。无提交/部署、原档未改、长期v58未介入；PR询问尚待用户具体链接，不擅自改其他repo或merge。


### 双打动画四个角色身份与独立运动/调色板（2026-10-12）

将当前两 anchor 模型扩为原生 ids0玩家左/1敌左/2玩家右/3敌右，通过 bind_double_participants 配置实际 attacker/target 与四个物种。脚本和 AnimCtx 回调按伙伴 XOR2 寻址，目标可为自己/同侧角色；图片尺寸及偏移按真实 species 与前/背图。ShakeMon/Mon2、SlideOffScreen 可写伙伴，全体横向震动在双打写四位置；位移/旋转/隐藏独立保存。ScriptFade 改按真实 attacker/target，并支持双打两伙伴 palette bits；双打入场/Focus 构造绑定四个物种，四张人物图各自读取位移、隐藏、旋转、染色。调试保留 actor flank pair 并增加四个 anchors。

4 新 tests：16 个 attacker/target 组合覆盖四角色/物种尺寸/仅伙伴震动、防守伙伴 Slide 回调、同侧目标渐变、伙伴 palette selectors。伙伴专项2通过0失败0.02s。第一轮全量2560通过1失败11忽略，为旧 Focus assertions仍只读两位置，已改实际id；最终监督1660085 exit0，2563通过0失败11忽略210.32s（监督214.04s），9源码hash一致。Linux最终build exit0 3.56s、Web wasm check exit0 3.57s；golden未改。

最终native v57私有副本经原Route14双子交互和菜单进入右侧Focus准备，12观察callbacks保持self[90,88]与原四位置，lead40/partner20 PP尚未支付；最终frame9 PNG实际目视，粒子在右Oddish，四血条落位。原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，最终binary SHA256 45a82e10225ea75fd6435f73edf86037fa00f0a299c4221d35a70590583d8a23；私有QA进程已退出。Oddish FOCUS_PUNCH为受控非法招式fixture，不声称自然合法获得。

证据 docs/regression-double-four-roles.md 与 assets/recreation-double-four-roles/acceptance.json/source diff/final全量日志/native协议/PNG。范围为现有双打general动画四角色绑定；普通攻击动画生命周期、单招内部控制器、缺席/倒下伙伴可见性、完整monbg及原CPU/帧缓冲对照仍需继续。完整剧情/活动/平台复刻目标保留，无提交/部署、原存档未改。


### 双打单目标攻击真实暂停、血条与粒子层级（2026-10-12）

依据原BattleScript_EffectHit把 strike_once拆成命中检查/伤害计算/应用保存结果。Game shared Double单目标非multi命中现在保存 typed payload并运行Text→Animation→AnimationController→Healthbar→DataHp→AfterHit；crit/spread/Band等计算等文字结束，动画使用Game共享RNG，HP/secondary/contact和后续行动不在动画前算完。血条使用原CalcNewBarValue(...6,1)整数/Q24.8与原始currValue像素floor；显示先走、真实HP到DataHp才更新。AfterHit之后继续本action的结果及pending_turn，无行动回放/预先算4actions。Standalone同步组合三段保留。补普通move SFX/四角色cry、strike debug；另修createsprite取实际角色30/40/20/50优先级，双打移除所有粒子统一按actor校正，覆盖同侧/右侧目标。

5新增tests覆盖文字和动画RNG边界、STATIC等接触延后、HP/partner PP保持、同侧目标、4actions串行与residual一次、native HP步长/Q8与16组合priority。首轮2563通过4失败11忽略，为旧Game fixture同步KO/page-only假设；改为驱动真实控制器，保留EXP/PP写回/win/Tower原checks并增加选定后尚未KO断言，4专项通过。后续监督2096562的运行显式终止已确认活跃测试2096589，以修复新发现priority问题；exit101与原因保留，不算通过。最终监督2139586 exit0，2568通过0失败11忽略206.45s（监督209.56s），9源码hash一致；Linux accepted build exit0 3.00s、Web wasm check exit0 4.33s，golden未改。

真实Route14 Twins native v57私有copy，受控lead FLAIL/满HP与partner GROWL/速度，经正常交互/菜单到首击：227callbacks，敌方真实HP61直到DataHp前不变，血条45callbacks到17，再提交HP17；partner PP40未支付。观测动画frame29仅一次额外Random为1VB+2draw，raw 714587862→241061347严格LCG3步；Healthbar每callback仅VB。最终frame40/halfway healthbar PNG实际查看，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变，binary SHA256 a11b332882063a3bb15ca76316b9857f723a15c2927398aa69f8997cd24a5d00，私有进程退出。Fixture招式不声称自然合法获得。

证据docs/regression-double-strike-controller.md与assets/recreation-double-strike-controller/acceptance.json/source diff/accepted全量日志/native协议/PNG。尚缺多目标、多段/Explosion真实暂停、状态强化动画；DataHp后secondary/contact仍集中应用，待拆crit/result原waitmessage和moveend、hitanimation/effectivenesssound、Substitute/monbg与特殊脚本时序，完整原CPU/帧缓冲oracle未验收。完整剧情/活动/全部平台goal继续，无提交/部署、用户原存档未改。


### 双打要害/结果提示的原64回调等待（2026-10-12）

对照BattleScript_EffectHit和Cmd_critmessage/resultmessage/waitmessage，将apply_prepared_strike拆成HP提交与finish_strike_effects。保存CommittedDoubleStrike及替身命中上下文，live新增CriticalRegister/Wait、ResultRegister/Wait、Effects；真实HP先提交，rider/contact/items/faint_pass等结果提示完成后再执行；无MSG_DISPLAY对应提示不制造64等待，按键不能pop active controller，后续action PP/RNG继续挂pending_turn。Standalone同步组合两段，原消息顺序保留。Game BattleLearnPage增加只读script_wait_finished；招式waitmessage在64th计数Ready当回调推进，不误等完整页面自己的return callback。

3新tests包含原seed7 THUNDER_PUNCH→Water/STATIC的真实crit+super effect各65typed callbacks(1controller+64wait)、持续A不能缩短、RNG/status/partner PP全程不提前；seed1中性非crit跳过两个wait；破裂Substitute保留本次命中doll guard不误触发rider/STATIC。旧FLAIL→STATIC测试加强DataHp先提交、contact等结果wait后。初focused8通过1失败，为66callback边界；修正Ready使用后focused9通过0失败0.37s。完整监督2438506 exit0，2571通过0失败11忽略212.60s(监督220.86s)，9源码hash一致；Linux8.14s/Web wasm9.45s exit0，golden未改。

Native v57私有copy受控WATER_GUN/满HP与partner GROWL、速度，从Route14原Twins交互/菜单，441callbacks观察真实HP61在DataHp提交0后打印效果拔群；完整文字后恰65callback，结果register/wait阶段每次仅VB且raw LCG逐步一致，partner PP40未支付，到Effects才进入后效。此次无crit，要害由seed7组件覆盖；result-full-text.png实际目视，空敌血条/未消失人物/完整提示。源checkpoint SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 e7ddb39da3fe9e7fdadce7e9787a5956055d364069215892968bf0b567b5ae9a，私有进程关闭；招式为受控fixture，非合法自然获得声明。

证据docs/regression-double-hit-result-waits.md与assets/recreation-double-hit-result-waits/acceptance.json/源码diff/full/focused/native协议与PNG。仅已接入live单目标命中，Effects内rider/faint/contact/items还集中执行，待拆状态提示与各后效脚本等待；多目标/多段/Explosion、状态动画、Substitute fade、hit/effectivenesssound、完整monbg和特殊脚本时序及原CPU/帧缓冲phase未验收。完整剧情/活动/所有平台goal保留，无提交/部署/用户原档修改。


### 双打后效提示、延后同步与接触/道具阶段（2026-10-12）

对照原Cmd_moveend目标SYNCHRONIZE→ON_DAMAGE→攻击者SYNCHRONIZE及状态/特性waitmessage64，把finish_strike_effects分为rider/user HP/faint announcement/contact/attacker item/tail helpers，Standalone同步组合保留旧API顺序。Live单目标每个阶段发出的提示保存后逐条打印/等待64再续执行，不把接触roll、同步反射、Shell Bell等道具与下一action一起提前算完。Live在rider/contact调用中仅暂存SynchronizeRequest，等对应目标/攻击者阶段再处理，捕获槽调用后清空；保留Bell record和各阶段payload，无命中回放。debug增加post_resume/cursor/sync queue/statuses。

3新tests证明Poison Fang+Serene Grace→目标Sync反射在目标提示65typed callbacks之后、反射提示再等待；seed0 Scratch→Flame Body烧伤后，actor Sync及Bell依次等65callback返回，持续A不跳过且RNG/HP/partner PP保持；Rough Skin提示期间Bell不heal。旧FLAIL及crit waittests加强明确区分rider与contact阶段。focused12通过0失败0.36s；完整监督2832264 exit0，2574通过0失败11忽略204.17s(监督219.01s)，9源码hash一致；Linux7.24s/Web wasm3.07s exit0，golden未改。

Native v57私有copy经原Route12情侣训练师交互/菜单，受控Scratch/Growl/速度和受伤lead持Bell，真实NPC Nidoran POISON_POINT首个idle offset0触发，无RNG设置/NPC能力改写。580callbacks，Contact恰1VB+1Random模3，raw 1598598119→2346971945 LCG2步；完整提示65typed callback期间actor HP150/partner PP40保持，wait只VB，到AttackerItem才HP157。contact-full-text/after-shell-bell PNG实际查看；源档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 088e1dfd81a0fbb44fda6fe7a2fb9d1327f387608f19d8900dc8496d2a0fa1ad，私有native退出。Fixture非自然获得声明。

证据docs/regression-double-post-hit-stages.md及assets/recreation-double-post-hit-stages/acceptance.json/源码diff/full/focused/native协议与PNG。还缺每种效果内部status animation/icon、recoil/heal HP控制器、faint动画/经验脚本（目前登记仍在tail之后）、免疫扫描、secondary/stat/trap旧tail原顺序，多目标/多段/Explosion/状态动画和完整monbg与原CPU/framebuffer oracle未验收。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打后效状态动画及延后图标发布（2026-10-12）

依据原statusanimation→print/wait64→updatestatusicon/waitstate及LaunchStatusAnimation attacker==target宿主，记录真实变化对应的Typed StatusVisual与消息位置，live捕获后先MoveAnim状态表（五major+confusion/infatuation）、自身四位置binding/shared RNG/SFX，再状态提示65typed callback，major在StatusIcon发布旧badge到新badge后等待控制器；volatile保留原主要badge，Substitute/半无敌跳过movie但不跳过必要caption/icon。无从文本猜状态，免疫提示无视觉事件，battle逻辑状态与健康框显示状态分离。debug增加status_visual/visible_statuses。

4新tests包含五major×四位置20组合、old icon贯穿动画/等待、partner PP保持、Sub/semi gates、confusion/cute保留Burn badge、Zap Cannon100%→Limber prevention无movie。初focused14通过2失败，新fixture先设Burn再捕获及错把Poison Fang+天恩当100%；修fixture后focused16通过0失败0.94s。上一阶段docs/生成脚本“必定”更正为本表30%×2=60%、seed1实际命中；生产概率逻辑未改。完整监督3402768 exit0，2578通过0失败11忽略191.35s(监督201.58s)，9源码hash一致；Linux10.13s/Web wasm4.30s exit0，golden未改。

Native Route12原情侣与Nidoran Poison Point，v57私有控制Scratch/Growl/装备/速度，首次offset0，681callbacks、98movie/controller observations。主角Status_Poison在[32,80]变色/抖动；movie及caption65typed回调无PSN，StatusIconController后才PSN，Bell随后HP150→157，partner PP40保持，Poison movie/caption每frame仅VB且raw LCG正确。frame16/完整caption/published icon三PNG目视。初native误把旧Some(None)当有badge，修验证器接受两无badge表示后通过，失败协议保留；源档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 bf1e49266dc77c6a509b53fcb68982e480adcbf9535756d5549c129a2e33a25d，独立进程退出。Fixture非自然获得声明。

证据docs/regression-double-status-animation.md及assets/recreation-double-status-animation/acceptance.json/源码diff/full/focused/native协议与PNG。范围仅live单目标后效，主状态技能/残余/不能行动状态控制器、NoAnimations开关、完整status sprite/task/monbg及原CPU/framebuffer phase未验收；反伤/回复HP、faint/EXP、旧tail顺序和多目标/多段/Explosion/强化技能动画仍需继续。完整剧情/活动/全部平台goal保留，无提交/部署/原档修改。


### 双打反伤/吸血/污泥浆/粗糙皮肤及贝壳之铃HP控制器（2026-10-12）

按原DoRecoil/AbsorbUpdateHp/RoughSkin healthbar→datahp→caption，ItemHealHP_Ret HeldItemAnimation→caption/wait64→healthbar→datahp，新增typed PostHpPlan在真正修改前挂请求；显示bar用原整数/Q8，真实HP及Bide/伤害桶/faint标记只在PostHpData提交。Bell self四位置General_HeldItemEffect、原两行回复提示、65typed等待后bar，提交后record清零、不消耗item/重复提示。无游戏状态回滚/命中回放，Standalone原即时API保留，shared RNG动画先于后续行动。

3新tests验证TakeDown/DoubleEdge/Absorb/Ooze/DreamEater五路bar期间HP和记录/partner PP保持、提交只一次，Recoil passive不影响Counter但Ooze更新特殊桶；Bell movie/caption/bar/datahp完整链；RoughSkin过量完整Bide不改class buckets、Bell不能复活。旧2controller checks实际驱动bar。focused19通过0失败0.95s，完整监督3890303 exit0，2581通过0失败11忽略203.26s(监督217.60s)，9source hashes匹配。Linux7.01s/Web wasm7.03s exit0，golden未改。

Native v57私有copy正常Route12情侣交互/菜单、真实Nidoran POISON_POINT，受控Scratch/Growl/速度及受伤持Bell。1187callbacks、239item movie observations、65typed heal caption、8heal bar callbacks；真HP150直到DataHp才157，partner PP40保持，raw LCG逐步验证，caption/bar只VB，movie共享真实Random。frame60 item/caption-before-heal/after-data三PNG实际目视。原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary SHA256 db878f3a8d840c895e66c30c70c2dc2f0a0c333ba3b250d92f343ddb18a9e894，独立native关闭；fixture非自然获得声明。

证据docs/regression-double-post-hp.md及assets/recreation-double-post-hp/acceptance.json/diff/full/focused/native协议PNG。未完成faint/EXP tryfaintmon原控制器、主技能/药品/residual HP、免疫/旧tail顺序、多目标/多段/Explosion、NoAnimations/monbg/原CPU-framebuffer差分，完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死动画及招式收尾后的经验边界（2026-10-12）

Typed faint event对应实际倒下位置；原playfaintcry/pause64、玩家5px下沉与敌方隔两回调8px图块行裁剪、销毁图片并隐藏健康框、清除主要异常/Bide、倒下/空提示后返回后效。换入恢复该位置显示。3新tests覆盖原sprite回调、濒死期间后续PP保持、反冲倒下清状态、接触前不发经验而moveend后才登记。旧RoughSkin保留damagehp完整Bide断言并纠正faint cleanup后应清零。

初版错误把EXP放在tryfaintmon中，进一步对照原battle_util HandleFaintedMonActions及HandleAction_TryFinish后纠正：倒下movie在接触前，经验在moveend后；先前docs将faint/EXP笼统称作tryfaintmon控制器不准确，以本记录为准。初版focused/native通过仍不验收；已确认存活的完整子进程110426显式终止exit-15，所有初版证据保留invalidated-v1。

最终focused21通过0失败0.98s；完整监督163666 exit0，2584通过0失败11忽略193.01s（监督 193.17s），9源码hash一致；Linux15.61s/Web wasm3.82s exit0。Native Route14 Twins私有v57受控WaterGun/Growl/速度614回调，pause64、图片与框隐藏、接触/道具/tail后才经验提示、partner PP40保持，LCG逐步核对。slide/hidden/experience三PNG实际查看；binary e17b2820ea039cd699acda3f0a0f5830e76ca4c33d17ac95055df885a8522138，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native关闭。受控非法招式fixture不代表自然通关。

证据docs/regression-double-faint-exp.md、assets/recreation-double-faint-exp/acceptance.json/diff/full/focused/native。SubstituteToMon前置、特殊形态坐标、完整FaintClearSetData易失状态/friendship、主技能/药品/residual HP、免疫/旧tail顺序、多目标/多段/Explosion、NoAnimations/monbg/原CPU帧缓冲仍待完成；完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死易失状态清理与Transform持久化边界（2026-10-12）

对照Cmd_cleareffectsonfaint/FaintClearSetData，新增clear_fainted_battler复用于live FaintClear与尚未登记的atomic faint：清主要状态/等级、已表示的status2/3与Disable/Protect flags、firstTurn2、最近招式/Choice/resource标记、恢复当前species属性；保留physical/special damage及来源、战斗mon身份/招式/能力。只解除倒下者拥有的trap/wrap/attract，其他角色LeechSeed位置/无关标记不动。Transform清status2flag但保留pre_transform/party_moves元数据，persistent/restore_party_moves避免临时同名PP写回。

3新tests覆盖四位置清理/伤害记录保留、跨位置关系按owner解除、Transform倒下仍写原招式PP。初compile失败为测试BadPoison不存在；随后fixture错误导致1通过2失败（阶段默认0而非原字节6、手工SCRATCH不是party真实招式），修fixture后3通过0失败0.18s。第一轮full2586通过1失败为旧Perish期待residual后保留计时器；加强为ent_perish跳过保留1、faint cleanup后清0、仍无PERISH重复提示。测试误传dex造成一次compile失败后修正签名，两失败日志保留。

完整监督340957 exit0：2587通过/0失败/11忽略，201.88s（监督208.03s），9源码hash一致；Linux build10.85s/Web wasm check4.12s exit0。Native私有v57经Route14 Twins交互/菜单，受控WaterGun/Growl/速度，614回调、pause64、敌方下沉与图片/健康框隐藏、moveend后经验提示、partner PP40保持、逐回调LCG核对；slide/hidden/experience三PNG实际查看。binary SHA256 f07185aeff6b2d22c22639661141598da6643d236bad826910890aa0a4b27588，原档SHA256 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控Charizard招式fixture不代表自然通关。

证据docs/regression-double-faint-clear.md及assets/recreation-double-faint-clear/acceptance.json/source.diff/full/focused/native协议PNG。尚缺独立lastTakenMove/From镜面记录与游标、friendship、SubstituteToMon过渡、特殊形态坐标、主技能/药品/残余HP、多目标/多段/Explosion、NoAnimations/monbg及原CPU-framebuffer差分。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死替身转本体与原替身精灵（2026-10-12）

实现原AnimTask_SwapMonSpriteToFromSubstitute两个方向：每callback x2±5，u32(x+x2+32)>304的玩家负边界回绕，屏外reloadgfx再回x2=0，原script/task计数与OAM一帧延迟；图片选择与逻辑sub HP分离，无默认lifetime/Random。live FaintStart/Swap/SwapController在pause64后运行Special_SubstituteToMon，完成才SE_FAINT/Slide，converted标记保持本体直到FaintClear清sub HP。无替身按原首/次控制器调用。默认/四角色动画draw原front/back替身64x64画布，固定baseY+17/+16、不吃闪光tint，asset provenance记录原PNG和RGBA仅index0透明转换hash。

2新tests四位置×两个方向task逐回调与四位置反冲HP0/sub HP仍20：换图/回程完成才下沉，清理才sub0，其他offset与partner PP保持。substitute_31通过0失败30.00s；接入前live_double_21通过0失败1.00s。

完整监督495484 exit0：2589通过/0失败/11忽略231.91s（监督242.33s），9源码hash一致；Linux build29.48s/Web wasm check36.39s exit0。

Native私有v57正常Route14 Twins交互/菜单，受控Substitute/TakeDown/Growl/速度及HP46，首回合使用替身后HP1，下回合反冲HP0时替身HP仍34。558回调，29swap observations，玩家x2移出左边界、屏外换图再返回，回程显示本体，之后下沉15px、图片及血条隐藏，FaintClear才sub HP0；搭档PP保持、每callback LCG核对，swap/slide仅VBlank。五PNG实际查看。binary bde44c4cbfe8bcb02c2417875b9eeb30d6b3e9c639cfbfd6d5dbcd0eb8417b13，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控非法Charizard招式fixture不是自然获取/通关证据。

证据docs/regression-double-faint-substitute.md及assets/recreation-double-faint-substitute/acceptance.json/两source diffs/full/focused/native协议PNG。普通攻击临时转本体/返回替身、替身破裂fade/建立动画未完整接入；特殊形态/friendship/镜面表、多目标/多段/Explosion、NoAnimations/monbg/原CPU framebuffer差分仍缺。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。


### 双打普通攻击前后替身切换（2026-10-12）

对照Player/OpponentDoMoveAnimation四阶段，既有live单目标非多段strike在Text/calculate_strike之后先Special_SubstituteToMon/self四位置binding；主招式图片actor本体而逻辑sub仍在；动画结束Special_MonToSubstitute，回程完成才AnimationController/Healthbar/DataHp。伤害Random仍在切换前，不回放命中/改HP/回滚；结束主anim丢弃以免旧本体override覆盖已恢复替身。debug及renderer指向当前swap或main图片选择。

1新test遍历四位置，out/movie/back→bar/datahp、target/actor HP与partner PP保持，原反冲替身濒死test仍过；live_double_23通过0失败1.01s。

完整监督605733的子测试终态exit0：2590通过/0失败/11忽略191.52s（监督191.68s），9源码hash一致；外层tool session返回143，但监督terminal.json及完整测试最终结果均证明子测试已exit0，无重跑/猜测终态。Linux build12.83s/Web wasm check16.56s exit0。

Native私有v57经原Route14 Twins交互/菜单，受控Substitute/TakeDown/Growl/速度/HP46。首回合建立替身HP1；第二回合618观测回调，攻击前转本体29、真实TakeDown动画94、攻击后转替身29，三段期间目标HP及actor HP1保持，恢复替身后才目标bar/datahp；随后反冲HP0仍有sub34，濒死再转本体29，清理sub0。partner PP保持、各callback LCG核对、swap仅VBlank。九张PNG实际查看。binary cd6fe86f8639b0d9262c5f8c37c48f2dff5c988830ce63d4a7e8b9d3c0b989c9，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控Charizard招式fixture不是自然获取/通关证明。

证据docs/regression-double-attack-substitute.md、assets/recreation-double-attack-substitute/acceptance.json/source.diff/full/focused/native协议PNG。仅现有live单目标非多段；多段flag_x8/最后段返回、多目标、替身破裂fade、本体出现/替身建立动画及主状态技能控制器仍缺；特殊形态/friendship/镜面表、NoAnimations/monbg/原CPU-framebuffer差分未验收。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。


### 双打替身受伤确认、破裂渐隐及本体出现（2026-10-12）

对照healthbarupdate替身PrintString→datahpupdate sub0推SubstituteFade→animation/PrintString→return→crit/result，live新增SubDamageCaption/FadeAnimation/Controller/Caption；sub实际扣除一次且body不伤，fade以真实defender self四位置绑定，逻辑sub0时保留图片直到渐隐清像素/换回本体。原两行字符串均\p，需要玩家确认，不加额外64等待；确认前不DataHp/crit。无按文本猜事件，atomic API原caption保留，live消费已展示messages免重复。

实现AnimTask_SubstituteFadeToInvisible原50回调：state0设16，state1每三回调降低1至0，state2清像素；OAM一帧显示延迟，Swap屏外reload恢复opacity16。blit_affine_mon_alpha用GBA5bit分量mix当前图层背景，原API16保持。2新tests四位置task与四target×破裂/未破裂，bodyHP/PP/contact保持、300无输入两提示均等待；最终focused24通过0失败1.07s，先前task相关34通过0失败24.31s。

初live22通过1失败为旧重复caption断言，修为already printed但保留contact guard。新test一度counter类型compile失败已修。初full/native通过但截图发现单行溢出，按原两行修正；追踪原\p普通battle autoScroll=FALSE后补确认，已确认live子进程845276显式终止-15并归档，不用旧结果验收。首native sp_atk1000非法fixture导致既有badge u16乘法溢出/通道断开，修fixture为sub5/sp_atk200，失败日志留存，未为非法stats改生产。

最终完整监督884090 exit0：2592通过/0失败/11忽略215.93s（监督221.61s），9源码hash一致；Linux build10.04s/Web wasm check12.40s exit0；最终focused24通过0失败1.07s。

Native私有v57经原Route14 Twins交互/菜单，受控lead Substitute/maxHP20/HP6/速度、partner WaterGun/sp_atk200，并经原目标环手选player ally。582观测callback，damage两行\p等待前sub5、确认后DataHp sub0，87fade callbacks从原替身渐隐→清像素→屏外reload本体→回程，faded两行\p后确认才CriticalRegister；body HP1、双方PP保持、逐步LCG核对，无确认callback的sub流程仅VBlank。五张PNG实际查看，断行/红确认箭头正确，确认后原清窗流程使fade期间message为空。binary 619414016695e5a5fa15e0728188c7874ba31e5bd3e53fba3d80d95b8945a204，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native关闭。受控非法招式/属性fixture非自然获得或通关证明。

证据docs/regression-double-substitute-fade.md、assets/recreation-double-substitute-fade/acceptance.json/三source diffs/full/focused/native与PNG。多段/多目标fade、普通Substitute建立、主状态技能控制器、此前濒死caption的\p与其他控制符仍需回查，特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍缺。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打濒死原两行提示与段落确认（2026-10-12）

原Attacker/TargetFainted均NAME_WITH_PREFIX\nfainted!\p，普通battle autoScroll=FALSE；EMPTYSTRING3/return不wait64。live FaintClear后从真实victim side/slot原party身份healthbox_mon生成两行/\p（Transform已清标记仍pre_transform名），Enemy前缀保留；复用script paragraph确认/箭头，fresh A/B后才Empty/Return及moveend/EXP，不猜文本事件。Atomic原messages API暂保持。

2新tests四位置按住A300callbacks不可跳过\p/credit EXP/推进partner PP，释放新B确认24callbacks内返回而非wait64，及四位置Transform仍原DITTO名。focused live25通过0失败1.06s。初完整2592通过2失败11忽略220.48s为Game层两旧无确认fixture；加强为真实waiting/idle120无credit后fresh A，再验证EXP写回与win，相关6tests通过0失败0.61s，失败日志留first-full-old-no-confirm-fixtures，不退回生产行为。

最终完整监督1088396 exit0：2594通过/0失败/11忽略235.76s（监督235.93s），9source hashes匹配。Linux build7.87s/Web wasm check12.25s exit0；focused live25通过0失败1.06s，Game层6通过0失败0.61s；native后Game仅修两测试fixture，没有生产代码变化。

Native私有v57原Route14 Twins交互/菜单，受控WaterGun/Growl/速度。629单callback观测，另在两行Foe CHARMANDER/fainted!确认箭头下实际idle120callbacks：仍FaintCaption/waiting、EXP未登记/增加、partner PP40保持，raw RNG恰120次VBlank；新B后7次faint/empty/return观测，无额外wait64，完成moveend后才201EXP提示。pause64仍正确。waiting/idle120/EXP三张PNG实际目视。binary 9107dd546c639b62ee2d63b8be5adef9244204497c27e085a0dfac21062b94e3，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。非法受控WaterGun fixture不是自然招式获取/通关证据。

文本附审：crit/recoil/major status/ShellBell原串无\p，固定wait64无需新增manual；能力ParalyzedBy原第三行\l而当前普通newline，滚动/其他原控制符需继续修。证据docs/regression-double-faint-paragraph.md及assets/recreation-double-faint-paragraph/acceptance.json/两source diffs/full/focused/native协议PNG。仅既有live单目标后效；残余/多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍未完成；完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打能力麻痹第三行原滚动与状态发布顺序（2026-10-12）

原ParalyzedBy source/ability\nparalyzed target!\lIt may be unable to move!；改formatter为原\l，prefixed names读原party healthbox_mon保留Transform身份。BattleLearnPage普通manual/EOS script共同识别scroll prompt/new A-B/SE_SELECT，erase→逐像素1/2/4→settle→第三行/EOS→wait64；BattleWindow NORMAL font14+spacing2为16px，Dialogue参数化tick_scroll_height，场景15px不改。renderer按top/revealed/scroll取真正可见行，部分scroll裁剪不画出120..151窗口；debug visible_caption/text_scroll。

5新tests三speed/300无输入wait、16pxscroll及glyph/fixedwait、边框裁剪、普通页末尾确认、live Static oldbadge/Sync/partner PP/RNG保持直到第三行+65typed等待、Transform两party名。focused scroll11通过0失败0.32s（含既有field tests）。初debug json裸blockcompile失败已包expr/reborrow修正；初live23通过2失败为新\l需要fresh确认的旧idle helper，按真正waiting确认并保留64检查，能力表期望改原\l，旧泛用pagination fixture不改。

完整监督1417903 exit0：2599通过/0失败/11忽略203.12s（监督203.29s），9源码hash一致；Linux build14.25s/Web wasm check19.52s exit0，focused scroll11通过0失败0.32s。

Native私有v57经原Route14 Twins交互/菜单，受控Scratch/attack20/速度与partner Pikachu/STATIC/types，原目标环选择己方Pikachu、NPC能力未改。idle offset0/1真实roll未触发，offset2自然触发；未设置RNG。521单callback观测，另scroll prompt下idle120callbacks，旧status badge/HP/partner PP40保持，raw LCG恰120次VB。MID 2px scroll记录0/2/4/6/8/10/12/14再top1，完整16px；第三行It may be unable to move!可见后65typed callbacks（controller+wait64）才PAR发布，滚动/caption每step只VB。prompt/mid/third-before-icon/published-PAR四PNG实际查看。binary 0d23a9ff5743c7f6ed7460dd20856967cb2003399eb4b0469df83986ee8fdbc5，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，独立native退出。受控team/stat fixture非自然获取或全CPU/framebuffer证明。

证据docs/regression-double-ability-scroll.md、assets/recreation-double-ability-scroll/acceptance.json/两diffs/full/focused/native协议PNG。其他原字符串断行、不能行动/预防/残余、多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/CPU framebuffer仍待完善；完整剧情/活动/全部Dotzuki平台goal继续，无提交/部署/原档修改。


### 双打反冲/吸血/污泥浆/粗糙皮肤/迷恋原措辞及断行（2026-10-12）

对照原消息表/DoRecoil/AbsorbUpdateHp/RoughSkinActivates/CuteCharmActivates：actor is hit\nwith recoil!；defender had its\nenergy drained!（更正旧吸取者为subject）；无名字It sucked up the\nLIQUID OOZE!；defender ROUGH SKIN\nhurt actor!；defender CUTE CHARM\ninfatuated actor!。全部原串无\p，不改原wait64。名称用真实side/slot与原party identity，不信过期prepared names。Leech Seed Ooze同表4也共用原串，仅文本修正、残余controller仍缺。

2新tests四role×五路径TakeDown/DoubleEdge/Absorb/Ooze/DreamEater原文本/HP75/74/90/70/90/RNG不变/Transform身份，及Rough/cute角色名/两行/生效状态。focusedcanonical1通过0失败0.94s，contact1通过0失败0.10s，live26通过0失败0.98s；旧字符串顺序marker改原措辞保留HP/Grudge/DestinyBond/Bell逻辑，移除新增未用receiver_name。

完整监督1704040 exit0：2601通过/0失败/11忽略200.45s（监督200.61s），9源码hash一致；Linux build7.47s/Web wasm check11.34s exit0。

Native两个独立v57副本经原Route14 Twins交互/原目标环选择己方partner，受控Scratch/attack20/速度/性别、burned lead及Clefairy CUTE_CHARM/Carvanha ROUGH_SKIN；NPC能力/RNG未改。Cute首次自然roll在idle offset3（0/1/2未触发），484callbacks/100movie observations，原两行完整、65typed等待、HP177与旧BRN/partner PP40保持。Rough offset0，373callbacks，native HPbar/datahp先177→166，然后原两行65typed等待，旧BRN/partner PP40保持。两场caption无\p/scroll，不需确认且只VB，raw LCG逐step核对。六PNG实际目视。binary 786cba8f790e4d59545a7b86c13a89e19086dc2d731f972cbbe74592ccf20510，原checkpoint 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，两native退出。受控team/stat/gender fixture非自然取得或CPU/framebuffer证明。

首rough验证器仅匹配SynchronizeAttacker，但其提交后caption resume实际PostHpReturn，漏观测而未验收。改验证器匹配真实phase后重跑通过，生产未改；first-rough-verifier-resume保留失败协议/PNG。

证据docs/regression-double-post-captions.md、assets/recreation-double-post-captions/acceptance.json/source.diff/full/focused/两native协议PNG。其他原文本/控制符、不能行动/预防/残余、多目标/多段/Explosion、Substitute建立、特殊形态/friendship/镜面表/NoAnimations/完整monbg/原CPU framebuffer仍缺。完整剧情/活动/全部平台goal继续，无提交/部署/原档修改。


### 双打能力变更后免疫治愈控制器（2026-10-12）

2026-10-12，证据 `assets/recreation-double-immunity/`。完整2607通过/0失败/11忽略199.93s；监督2552433/子2552434 exit0（200.10s），九源码hash当前一致。Linux build20.34s/Web wasm check28.81s完成。

原MOVEEND_ON_DAMAGE_ABILITIES→MOVEEND_IMMUNITY_ABILITIES→MOVEEND_SYNCHRONIZE_ATTACKER。ABILITYEFFECT_IMMUNITY从id0..3找首个状态不兼容者，清逻辑状态/EmitSetMonData/执行AbilityCuredStatus后返回，再从0重查，直到无effect才继续。8能力/7种问题：IMMUNITY poison/toxic counter；OWN_TEMPO confusion；LIMBER paralysis；INSOMNIA/VITAL_SPIRIT sleep（同时清nightmare）；WATER_VEIL burn；MAGMA_ARMOR ice；OBLIVIOUS love。无HP/alive/absent额外gate，无Random。原治愈脚本只有print、wait64、updatestatusicon、return，不播放status或held-item动画。

新增typed ImmunityCure/ImmunityScan/DataController/CaptionRegister/Wait/Icon/Controller，在Contact及其HP/faint/status脚本完全返回后接入。先清battle逻辑；SetMonData仅写mon/party status不写HP/PP/ability；旧健康框badge保持到原两行ability cured its reason problem!完成65typed回调后发布，volatile cure保留major badge；随后从0重查。之后才attack Sync/item/下一角色行动。

为覆盖自然“获得免疫能力”场景，同一LiveDoubleStrike增加SkillSwap/RolePlay utility action：原attack文本/NO_ACC_LOCK_ON检查/trychange→原MoveAnim脚本与4角色binding→成功caption/wait64→ImmunityScan；失败pause32/caption64。能力在attack文本完成后、动画前改变，原party名、两行used/success文本；自身Substitute out/movie/back共用原task，后续PP/HP暂停。原RolePlay仅拒NONE/WONDER_GUARD，TRACE允许；Some("NONE")按ability0处理。原非live immediate API仍保持immediate风格，Transform及其他主状态招式controller未覆盖。Choice/last-move bookkeeping仍沿用既有框架，完整moveend items/tail未本轮重写。

6新tests：8abilities×4roles（32组合）及toxic-only/dead/Sleep0边界；四id serial0/1/0再2/3证明重查0且每cure65typed，sleep/nightmare/volatile保留major；SkillSwap获得WaterVeil后status-only party写回且旧BRN/PP/HP保持到图标发布；RolePlay TRACE成功/NONE/WG失败/held A不可缩短pause32且无accuracy RNG；四位置Substitute utility wrappers；NO_ACC sure-hit在airborne检查之前。focused immunity21通过0失败23.56s（含已有tests），最终live31通过0失败1.05s。旧caption helper只穿过无cure扫描，不自动跳过实际治愈。

SkillSwap/RolePlay动画调用原script，但现有AnimTask_SkillSwap、RolePlaySilhouette及BlendMonInAndOut的具体粒子/调色仍有默认或计时占位，完整图形/绝对callback parity未验收；本轮不把它们当作完整动画已复刻。残余/多目标/多段/Explosion、其他主状态技能（包括Transform后的免疫）、完整items/tail、特殊形态/friendship/镜面表/NoAnimations/monbg/原CPU framebuffer仍待完成。完整剧情/活动/全部平台goal不变，无提交/部署/原档修改。

Native两份独立v57副本经Route14 Twins正常菜单选择己方Seaking；受控burned Alakazam/SYNCHRONIZE分别SkillSwap/RolePlay取得WATER_VEIL。交换789/模仿690单callback观测，movie192/129；两条success和cure各65typed回调。HP177/47保持、actor PP10→9、partner PP40未提前使用；status-only party写回后旧BRN保留至治愈caption等待完成再清除。六张success/cure/icon PNG实际查看。binary 4d053c751964ce8c32d7f5ad640fd4ba023e9fd05a86f71501472d41b8712e8c，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。受控种类/能力/状态/速度不是自然取得；角色背面图种类已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）；技能粒子/轮廓/调色任务未完整复刻。


### 宝可梦原调色任务与callback间隔（2026-10-12）

2026-10-12，证据 assets/recreation-mon-blend/。本轮修复 AnimTask_BlendMonInAndOut，Skill Swap 原脚本对目标和使用者分别 RGB_WHITE/12/3/1。

原 battle_anim_mons.c:1603–1660：初始化不写调色，不执行step；++counter >= delay时系数递增，达到target后递减，降到0减重复次数并销毁；delay0和1均每callback一步，delay3每3次一步。BlendPalette从unfaded原颜色计算，OBJ调色盘第1..15项，透明项0不改，系数0恢复原色；无Random。旧port只Fixed时长且误用delay+1、额外+1，12/3/1计97callbacks，原step为72。

新增BlendMon状态机、每角色palette写入和下一frame传输快照；角色绘制应用RGB555混色，单打与双打共用，健康框和其他角色不染色。单打不存在的partner在init直接结束。两个新tests覆盖4attacker×4scriptroles×5delays（80组合），2cycles每种48×max(delay,1)实际callbacks；从0到12到0、重复、延迟前不写palette、旧值下一frame显示、未选角色无写入、无RNG、不存在partner即退。首次focused失败因为新测试将delay尚未达到时预期为Some(0)，原init未写palette应为None，修正此期望后2通过0失败0.01s；生产逻辑未为此更改。

尚未验收完整动画：SkillSwap orb、RolePlaySilhouette仍缺；活跃全局fade同时覆盖同一OBJ palette的写入先后与fade最终保留色尚未做ROM oracle；任务优先级冲突、多任务同盘覆盖、精确CPU/framebuffer对照仍待检查。实际QA只验证独立SkillSwap调色显示/恢复及其后原status controller，受控队伍种类的背面图已于后续SkillSwap阶段对照原PNG核实（party-art-check.json）。完整剧情/活动/平台目标不变，无提交/发布/原档修改。

完整监督2811863/子2811902 exit0：2609通过/0失败/11忽略204.92s，九源码hash一致。Linux build15.53s/Web wasm check20.51s完成。

Native私有v57 Route14 Twins SkillSwap正常菜单目标己方partner，764callback观测/167movie（旧192，减少25与97→72差一致）；success/cure均65typed等待通过。8个movie PNG及最终图标PNG目视看到双方错时染白并恢复，framebuffer局部比较确认双方图片有颜色变化、敌方区域零变化，最后与初始图像区域完全一致；两块己方取样区域边界可能包含邻接图片，不是独立sprite像素oracle。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 5fdf58bf209d5f2ed5595d6e290bf4828beca9f1a6e36ad7bb3498db0abe7493，实机独立进程已结束。受控party/stat fixture非自然获取或完整原作CPU/framebuffer证据。


### Skill Swap 双向原光球任务与素材（2026-10-12）

2026-10-12，证据 assets/recreation-skill-swap-orbs/。原 battle_anim_psychic.c:304–354/801–888 为task创建的私有sSkillSwapOrbSpriteTemplate，原素材提取只遍历script createsprite，故此前缺模板和BLUEGREEN_ORB素材。

新增extract_skill_swap_orbs.py从原16×16 indexed PNG/内嵌原palette、private template和4组affine表提取，已有元数据记录/二进制前缀逐项不变，仅追加256 indexed像素。原PNG SHA256 4d1e305bfafb6e8ddd0a67ec1d300b7951cfed90d6331cdc2cecab6ccf3c1111；--check确认全部4affine、调色盘/256像素与原源一致。首次提取尝试相邻.pal路径，但该资源原调色盘来自PNG，没有.pal，改用原PNG palette后成功；首次异常在写资产前，未留下半写入。完整重生成通用动画素材后须再运行此脚本以保留task私有模板。

AnimTask_SkillSwap初始化counter6，首step发球，之后每7callback发球，12次在1/8/15/22/29/36/43/50/57/64/71/78；最后再18callback等待，到96销毁任务。ANIM_TARGET左上→使用者左上振幅−10；使用者右下→目标右下振幅+10；原种类front/back尺寸和picture offset/elevation/cap104计算边界，不用固定64px假边缘。InitAnimArcTranslation速度16，不在task创建时调用精灵callback；下一精灵callback推进16次，第17次直接DestroySprite。原CreateSprite子精灵不加visual count，task自己等待；subpriority0/OAM priority2。四affine依次循环，缩放从256或240/208/176开始，逐帧增减8。新增SkillSwap/SkillSwapOrb状态机，使用原linear/arc算术而不提前chained step，单打/双打共用真实模板和affine。无Random。debug动画输出实时age/位置/affine以供实机计数。

新test32个attacker/target/role组合，包括同侧/自身目标，选择Porygon/Charizard/Oddish/Snorlax不同边界；核对12次生成、96任务回调、age0无提前位移、16步u16方向/累加/正负正弦、17次销毁、四affine逐帧scale、priority和非counted、原模板真实加载、不耗Random及无fallback。focused1通过0失败0.02s。

完整监督2995848/子2995849 exit0：2610通过/0失败/11忽略195.81s（监督含编译205.05s）；九Rust源码加两资产和提取脚本共12hash一致。Linux build20.57s/Web wasm check27.97s完成。

Native私有v57正常Route14 Twins菜单选择己方partner，受控burned Alakazam/SYNCHRONIZE向Seaking/WATER_VEIL用SkillSwap。788callbacks/191movie；真实动画记录112个有orb的frame，两方向各12个birth，target方向帧41/48/55…118，actor方向59/66/73…136，间隔均7，affine变体0/1/2/3循环，age≤16。两方向首生成差18是当前script解释器/执行调度的观测值，未声称已对齐ROM绝对frame。9个movie PNG及success/cure/icon3PNG实际查看，见光球路径/缩放/恢复；能力取得后两个caption各65typed等待、旧BRN到cure结束才清除、HP177/47/partnerPP40保持。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary8ce22034c2ae185552d49035426f38b451aac5ff855cd14bacae6124a71954ee，独立native进程退出。受控队伍/能力/速度并非自然获取或完整原作CPU/framebuffer证明。

另外核对先前两阶段截图中Alakazam/Seaking背面图，实际就是正确原种类图片；battle_backs记录的两种类可见像素/透明mask与原PNG完全一致。此前文档中“沿用旧图像元数据”没有证据，已更正并保留party-art-check.json实际验证。初逐字节比较失败来自透明项RGB无需可见颜色一致，按可见像素+alpha核对后零差异；不改变资产或生产代码。

仍待：RolePlaySilhouette、同盘全局fade覆盖优先级、task priority/精灵槽不足/逐帧OAM先后、完整原CPU/framebuffer比较及其他状态/多目标/残余/完整剧情活动/全平台。完整复刻goal继续，无提交、发布或原档修改。


### Role Play 原白色轮廓与矩阵清理任务（2026-10-12）

2026-10-12，证据 assets/recreation-role-play-silhouette/。原battle_anim_effects_3.c:3122–3220与battle_anim_mons.c:1945–1990。使用者在己方→目标背面图，x使用者−20；敌方→目标正面图，x使用者+20。目标种类跟随transformSpecies；附加图像y=使用者rawY+复制种类back/front y_offset，不加8、不扣elevation、不截104。原FillPalette WHITE，index0仍OBJ透明。额外sprite subpriority5，priority按使用者GetBattlerSpriteBGPriority（默认id0/3为2，id1/2为1），半透明OBJ，BLDALPHA初0/16。

原step1 counter后增old>1，每3callback alpha++，30callback升至10/6；step2直接ObjAffineSet矩阵每callback xScale−16/yScale+128，扩为double-size，9次后删除附加sprite，下一callback DestroyAnimVisualTaskAndDisableBlend。9次矩阵的最后一步与销毁同callback，不应该在下一OAM frame画出112/1408。任务共40callbacks，无Random。

新增RolePlay状态机和逻辑/传输后drawn轮廓：30淡入/9矩阵/cleanup；目标源mask填白、原直接Q8矩阵采样、64/128边界，己/敌方视角。单打在动画前景绘制，双打排序sub5|priority；复制sprite混色从绘制mons前BG快照读取，避免把当前OBJ像素当底色；共享原blend_pixel expansion。debug输出species/back/pos/alpha/matrix/double/priority供实机审查。

2新tests：16actor/target组合核对原图种类/rawYoffset、优先级、0..10alpha、逐frame矩阵、旧OAM视图、39删图/40关alpha/任务、无Random/fallback；6个front/back与矩阵case逐pixel核对白色mask/目的双倍边界和BG混色（预设底色RGB40/80/136，其他OBJ为红，必须输出174/190/211）。首次新render fixture蓝色预期误算208，实际扩展17→140后211，修正预期，无生产逻辑修改；focused-final2通过0失败0.03s。

尚未验收：当前BlendBattleAnimPal目标染白任务仍用既有Fixed时长，完整monbg/清理、共享blend与其他OBJ重叠时GPU状态、Unown/Spinda人格与原奇特跨party personality来源、Deoxys ignore-form以及精灵/矩阵资源不足行为未覆盖。本轮不将完整RolePlay动画或原CPU/framebuffer逐frame比较当作已完成。完整剧情/活动/平台goal仍继续，无提交、部署或原档修改。

完整监督1301710/子1301711 exit0：2612通过/0失败/11忽略203.88s（监督207.95s），九源码hash当前一致。Linux build23.87s/Web wasm check31.72s完成。

Native私有v57 Route14 Twins正常菜单RolePlay目标己方Seaking，受控burned Alakazam/SYNCHRONIZE→WATER_VEIL。705callbacks/144movie观测；39个连续轮廓frame53..91，speciesSEAKING/back=true/raw位置12,91/priority2；alpha0..9各保持3frames、alpha10保持9frames，原矩阵256/256保持31frames，240/384至128/1280八次可见每次1frame，最后112/1408未显示便删图。7张alpha/matrix与success/cure/icon3PNG实际查看；success与cure各65typed、HP177/47/partnerPP40保持且旧BRN到治愈文字结束后才消失。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binaryf4e68628aed658a37d569d030a0d4c0fe8595c7a6906124f5eb74b0a9fc843be，独立native已退出。受控队伍/速度/状态fixture不是自然获得或原作逐frame图像证明。完整RolePlay目标染白/monbg仍缺，限定本轮验收范围。


### Role Play 目标调色与 monbg 复制、恢复及优先级（2026-10-12）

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


### 动画任务优先级与共享 BG 调色写入顺序（2026-10-12）

2026-10-12，证据 assets/recreation-animation-task-order/。原task.c InsertTask把较小priority放前，同priority按创建顺序追加；销毁后重用低task id不改变新任务插在同优先级尾部。RunTasks沿prev/next链执行。原Task_InitUpdateMonBg priority10，可能位于priority2/5调色之后、priority20调色之前。之前port忽略createvisualtask priority并在所有任务前拷贝BG palette，低priority数字任务的颜色会多滞后一callback，也无法正确处理同盘后写覆盖。

LiveTask记录priority/创建serial，MonBgCopy follow任务记录同一serial域；tick_tasks把两类节点按(priority,serial)一同执行。Frame传输仍先快照上一回调数据。BGcopy回调把源OBJ palette写入共享BG palette array，普通BG blend写入同一bank，最后写入者胜；下一copy可覆盖已经结束的调色任务最终颜色，不能用.or(copy.palette)把旧色粘住。MoveBattlerSpriteToBG初始用unfaded palette；正常任务下一callback才同步faded OBJ，static无同步任务。绘制使用共享BG bank，未改变HP/PP/RNG控制器。

4新tests：四actor的不同优先级与相同priority顺序12case；Green priority2→copy10→Red20保证OBJ红而BG先绿、下一copy变红；同priority的copy-before/after按创建顺序；BG Blue20覆盖copyGreen后下一callback被copy还原；initial unblended与static无同步任务。既有normal monbg palette滞后/64roles mapping测试仍通过。focused-monbg5通过0失败0.01s（含2旧tests），priority1通过0失败0.00s。

进一步直接编译原task.c和原task.h（未改源）到host探针，仅global.h用标量类型/COMMON_DATA/memset stub。8case核对priority逆序、顺序、equal、copy_between、copy_after/before_equal、BG overwrite、task id复用后AEF创建顺序；全部通过。保存源hash、results.csv、probe/global.h/compile.log和acceptance。该oracle验证原C链表执行语义；未运行ARM CPU、未证明GBA ABI/显示帧/任务容量。

尚未验收：PaletteFade单例每bank更新与task/sprite写入的真正覆盖时刻、全部Exclude/Particle颜色任务、native任务槽不足及回调创建/销毁其他任务、静态/Transform特殊资源、monbg priority变体与完整GPU图像。完整剧情/活动/所有Dotzuki平台goal未收缩，无提交/发布/原档修改。

完整监督1833211/子1833212 exit0：2620通过/0失败/11忽略195.30s（监督195.58s），九源码hash一致；Linux build16.43s/Web wasm check20.90s完成。

Native两份独立v57经正常Route14 Twins菜单：RolePlay705callbacks/144movie、39轮廓frames，全部PNG与上一验收阶段已目视PNG逐字节一致；SkillSwap788callbacks/191movie，两方向各12原orb生成，3段orb画面及success/cure/icon共6PNG实际查看。两场success/cure各65typed，HP177/47/partnerPP40保持、Burn只在取得WaterVeil且文字等待完成后发布图标清除。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary d159217a0dc7c984ff4340fb73db50b44cd0a2edaf62c9bd254012c45457e99e，两driver/native均退出。受控队伍/能力/状态/速度非自然取得、非完整原CPU framebuffer证据。

原task.c/task.h bytes再次与reference逐字节核对，host oracle8cases已通过；4新增排序/写入测试及其原C语义证据已保存。原native task编号分配/资源不足/子callback动态task改变链表未覆盖；完整复刻目标仍继续。


### 全局渐变与共享调色盘写入、初始化上传和创建帧（2026-10-12）

2026-10-12，证据 assets/recreation-shared-palette-fade/。原BattleMainCB1执行battle controllers中的gAnimScriptCallback（battle_main.c:2203、battle_controller_player.c:2355）；CB2（:1447）顺序AnimateSprites/BuildOamBuffer/RunTextPrinters/UpdatePaletteFade/RunTasks。旧port全局fade在sprites前推进，renderer又把task颜色叠加fade颜色，原作两个BlendPalette调用都是从unfaded源色重写同一faded buffer，不能复合二次混色。

新增apply_fade_pass正常BG/OBJ bank独立写入共享BG/各battler palette数组；sprites后、priority tasks前更新Fade，delay/finishing/inactive不写；任务及monbg后写覆盖fade。mono、field、monbg复制图直接读取已传输共享buffer，移除额外fade叠加。保留ScriptFade walk/mask查询作为fade自身writer元数据，而不把它当作最后实际显示颜色。

BeginNormalPaletteFade先UpdatePaletteFade、再立即CpuCopy32全部faded buffer到PLTT，故pending_initial记录最初pass，只写选中bank后立即复制全部drawn palette，其他尚未普通VBlank传输的颜色也一起上传。CB1 command创建fade后，CB2本帧还有一次常规pass；本解释器stream在callbacks后归一执行，像既有shake创建帧补调用一样补上command birth pass（只写logical，不再次立即上传）；sprite/task callback内启动fade则按原所在位置flush初次upload。

4新tests：BG/OBJ初次只写其bank、upload其他pending颜色；fade后task写纯green不再叠白；fade从unfaded原颜色重写及后续正常BGcopy覆盖/静态copy不覆盖；sprite读active先于main fade清除。首新fixture用obj-first/start==target8，原init OBJ pass便结束、不会有BG pass，所以原预期BG8不成立；改为6→8以确实触发下一BG pass，未改生产。focused-final4通过0失败0.01s。

原palette.c的TransferPlttBuffer/UpdatePaletteFade/BeginNormalPaletteFade/UpdateNormalPaletteFade/IsSoftwarePaletteFadeFinishing与blend_palette.c BlendPalette逐字提取、原palette.h与原PlttData定义，host scalar/RAM/DMA stub编译执行。9cases证明初次BG/OBJ只写该bank，command init-upload与随后main pass（RAM仍红31、logical已白21106）、fade取unfaded基色、sprite→fade→task最后green992、inactive后任务色不被旧fade覆盖、fade→BGcopy后红31/不copy则白21106、sprite先读active导致清active当帧仍活而下一帧才死（source driver边界frame6/death7）。保存每函数摘录hash、源文件hash、编译/CSV/acceptance。未执行ARM CPU/真实DMA或完整ROM framebuffer。

首完整监督2216942（before-birth-frame-fix）2619通过/5失败/11忽略191.07s，exit101。差异是漏CB1 birth后的CB2 main pass后，原GrassWhistle220变221、DoomDesire224变226、SimpleFade SE16变17；220有既有ROM验证，不能直接放宽。核对CB1/CB2顺序补command birth main pass后，原220/224/SE16及全部声音/抖动不变，move_anim::tests 154通过/0失败/1忽略0.10s。M875 cadence测试改查真实drawn palette而非writer walk，原每4frame与landing9断言仍保留；旧三个动画时长/声音断言未改。

尚未验收：effect-background图案BG8/9按pixel bank映射（其plate renderer还沿用writer metadata）；port stream归一调度与同帧其他callback写入/新fade拒绝的全组合；跨动画全局fade phase/存活owner；particle/exclude palette及任务槽、原CPU/OAM/逐frame完整ROM比对。完整剧情/活动/所有平台goal继续，未以本轮palette验收代替完整游戏。无提交、发布或原档修改。

最终完整监督2497308/子2497309 exit0：2624通过/0失败/11忽略197.39s（监督197.64s），九源码hash一致；Linux-final10.63s/Web-final3.52s完成。

Native两份独立v57正常Route14 Twins目标环选择己方Seaking：RolePlay705callbacks/144movie，SkillSwap788callbacks/191movie；两场success/cure各65typed，旧BRN到治愈等待结束后才清除，HP177/47/partnerPP40保持。全PNG与上一已目视验收阶段逐字节一致，又实际查看role alpha0/10/icon及swap两段orb/icon6PNG确认颜色恢复。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary ee07098f77fcd076b32ceefb55f58b2387536afc99bba78bb2c9321482447dec，两driver/native结束。受控队伍/能力/状态/速度fixture非自然取得或全ROM逐frame证明。

原函数摘录再次hash逐字核对，9host案例通过，包含command创建帧初始RAM上传红31与随后main logical白21106分离。旧220/224/SE16等时长声音断言保留；新buffer显示cadence与原4帧/landing9断言通过。仍需推进effect背景每pixel调色盘映射及归一stream的所有同帧组合、跨动画全局owner、原CPU/framebuffer、完整剧情/活动/平台；完整复刻goal继续。


### 特效背景调色盘2、双打绘制与黑色下加载（2026-10-12）

2026-10-12，证据 assets/recreation-effect-bg-palette/。原LoadMoveBg（battle_anim.c:1102）解压到screen26/char2并加载调色盘BG2（调色盘编号2）；battle_bg.c sBattleBgTemplates显示这个图层是BG3。此前converter注释称BG2，renderer把effect背景当成BG8/9“plates”，实际8/9用于monbg副本，已纠正这个区分。

逐原27组PNG索引/tilemap高4位验证，240×112可见非透明区域共725760 pixels均bank2；bank0只在不可见/空padding图块。converter逐可见opaque像素assert bank2，并在move_anim_bgs.json写palette_bank2，MoveAnimBg公开该字段。重新独立提取27背景后RGBA payload逐字节完全不变（SHA2565a00bac628c9c1f1a8672066948fee8c9293829b27642e614c4247f240edd113），只更改元数据；未绘制或重采样原图。

单打effect背景从实际共享bank2读取最终色，移除错误F_PAL_ANIM1/2 walk叠加；双打以前只画普通terrain，本轮补实际effect背景、bank2颜色与现有hardware黑色dip，然后才monbg copies/OBJ/HUD。F_PAL_BG选择1/2/3可染effect背景，F_PAL_ANIM8/9不能染它。Some(BG_NONE=0)也是真正dark图，不能按None当默认terrain。

原Task_FadeToBg先out→state2→LoadMoveBg或LoadDefaultBg，再in；旧port command立刻替换图。本轮保存pending target、黑色out leg维持旧图，out_done之后才加载；changebg立即加载。LoadMoveBg重载bank2解除旧blend；default重载1..3。既有18/36近似hardware时序未宣称与ROM绝对callbacks对齐。源normal/background palette owner跨动画、硬件Fade与software互斥、精确GPU/DMA/tilemap scroll仍待验证。

3新tests：27背景bank2及8/9不能染它；保持旧图到黑色再切换/只重置bank2/不消耗RNG；restore过out后清field1..3、保留bank8。focused-new3通过0失败0.00s。已有bg_switch测试原即时Some3期望被原task加载顺序否定，改首帧None并保留pending3检查，加入原script使用的waitbgfadein来验证真正完成恢复；fromset测试同样先验证target选择，再等load后验证visible bg，不以短delay结束未完成后台任务。focused-bg18通过0失败0.94s。

完整effect背景依然有原task动画未移植，例如Psychic背景滚动/调色循环、其他Sky/DeepSea/Hyperspace等；本轮只验收原图片/bank读取和基础切换，不以静态图代替完整特效验收。完整剧情/活动/所有平台goal继续，无提交/部署/原档修改。

完整监督2921104/子2921105 exit0：2627通过/0失败/11忽略201.76s（监督含编译213.03s），13源码/素材/元数据hash当前一致；Linux build27.29s/Web wasm check36.26s完成。

Native独立v57正常Route14 Twins菜单：RolePlay705callbacks/144movie，SkillSwap788callbacks/191movie；success/cure各65typed、HP177/47/partnerPP40保持、旧BRN到cure结束才更新。SkillSwap movie18为旧terrain暗化、30为新Psychic图fade-in、42/78/102/150完整原图，6movie及success/cure/icon3PNG实际查看；无OBJ/HUD的112,0..240,12共1536pixels与原BG_PSYCHIC RGBA逐字节完全相同，见background-framebuffer-check。Role alpha10/icon两PNG查看，两个流程最终field0..112与上一阶段完全一致、没有残留特效/染色。原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，binary 6dc47899432c29f04756a3c1673b0ac08c1d0028569d08fcf7767dbe16320b84，两driver/native退出。受控队伍/能力/状态/速度非自然取得或整屏ROM framebuffer证明。

初次编辑脚本匹配到了convert.py另一处相同代码而assert退出，尚未写生产文件；改为只定位extract_move_anim_bgs函数后成功，先后独立提取都证明RGBA不变。source.diff/元数据/生成目录/源码bank audit/完整与focused日志/native协议PNG/acceptance全部保留；完整复刻goal继续。


### Psychic 原索引调色循环与栈占用修正（2026-10-12）


2026-10-12，证据 assets/recreation-psychic-palette-cycle/。原battle_anim_effects_3.c:1356–1409：SetPsychicBackground初始化仅设置func并gAnimVisualTaskCount--，task仍存在。step每4callback把faded palette2的1..11右移一格（11→1），0/12..15保持；unfaded不动。旋转后才检查(u16)args7==FFFF退出。FadeScreenToWhite同循环，但faded与unfaded都旋转。本轮不把Psychic当作滚动任务；StartSlidingBg为独立任务，尚待移植。

保留原indexed PNG/tilemap像素，27背景新增indexed_offset与RGB555 palette16及move_anim_bgs_indexed.bin，原RGBA payload不改。725760可见像素逐像素从索引/原RGB555 palette重组后与原RGBA的RGB555域完全一致；不通过RGB反推索引（重复颜色会合并错误）。asset索引roundtrip/hash记录已保存。

新增实际BG unfaded/faded/drawn RGB555 palette，载入palette2、palette任务和normal Fade从unfaded原色写到faded、immediate init整盘上传也传输实际颜色。PsychicPalette只改faded1..11，White变体也改base；single/double effect renderer按原indices读drawn palette，RGB按mGBA的(v<<3)|(v>>2)展开。其他未加载实际palette的bank仍保留既有coefficient路径，完整全512palette缓冲迁移尚未验收。

LiveTask.counted单独表达visual count，Psi/White task不阻塞wait/end但参与priority调度；创建frame补首个RunTasks callback（counter1），之后每4轮转，stop callback仍先旋转再退出。script args7每callback读当前值。不改变HP/PP/能力与RNG。

3新tests：原任务存活但visual0、4callback循环/faded-only/下一frame传输/结束退出；stop同callback先最后rotate与White base差异、0/12..15不动；normalfade从base覆盖循环色与相同RGB但不同index仍解码不同新色。focused-new3通过0失败0.00s；既有instant两项0失败0.00s。首compile闭包u16 mask推断i32，显式u32 shift/31u16修正；scope未改。

原四函数（SetPsychic/step/FadeScreenWhite/step）逐字提取、原task.h与host scalar/task/palette stubs编译执行6case：init visual0/alive1、3未转、4只faded转、8第二转、stop先rotate再alive0、White两bank同时转。源hash/函数hash/probe/CSV/acceptance保留；未运行ARM CPU、真正OAM或绝对frame oracle。

仍待：StartSlidingBg及全native tilemap/scroll尺寸、palette2之外完整512颜色/VRAM别名、跨动画非visual任务owner、其他palette操作、真正原CPU/GPU/framebuffer及完整剧情/活动/所有平台。本轮颜色循环与static indexed views不替代完整背景运动/全游戏验收。无提交、发布或原档修改。


完整验收（2026-10-12）：首次完整回归 exit101，启动到游戏交接测试发生栈溢出，原失败日志保存在 before-heap-palette-fix/。新增3份16-bank RGB555调色缓冲移到Box堆分配，避免增加MoveAnim/内嵌游戏状态的栈体积；未提高RUST_MIN_STACK或放宽断言。原失败交接用例正常默认栈通过1/0。完整监督3509947/子3509948 exit0，2630通过/0失败/11忽略203.31s（监督203.56s），14源码/素材hash当前一致。最终Linux build19.04s/Web wasm check3.89s通过。

最终binary d239d3033a27510a14efb47e03efe6015454109e7c7d09cfbf9dfd0a20a6ca91。独立v57正常Twins菜单，RolePlay705callbacks/144movie，SkillSwap788/191movie；success/cure各65typed，HP177/47与partnerPP40保持，原checkpoint hash9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。二driver正常退出；heap修正前记录单独归档，不替代最终验证。

SkillSwap movie42/54/66/78/90/102/114/126/138/150的无OBJ/HUD区域(112,0,240,12)，每帧1536pixels，与原索引+RGB555 palette按1..11旋转后的mGBA e5颜色逐像素唯一匹配，依次rotate4/7/10/2/5/8/0/3/6/9；每12帧推进3次，符合4callback周期。两个流程最终field0..112与上一验收阶段逐字节完全一致；当前42/78及恢复截图实际查看，初版54/102也已查看。check-framebuffer.py可复算，palette-framebuffer-check.json保存全部11候选的mismatch数。这里只证明受控Linux动画的palette颜色/恢复，未证明ROM绝对CPU帧或整屏GPU。

source.diff、acceptance.json、原C六案例、索引roundtrip、日志/native协议PNG均保存。下一项StartSlidingBg原源审计保存：独立priority5非visual任务，signed16 Q8速度、敌侧条件反向、args7停止并复位BG3；屏幕尺寸从512×256切到256×256。27tilemap长度1280/2048/4096字节，当前240×112可见裁剪不能代替原滚动范围。仍需完整tilemap/VRAM内容语义、跨动画owner和其他任务、全剧情/活动/平台验收，完整复刻继续。无提交、合并、发布或原档修改。


### 原作背景滚动与完整首屏（2026-10-12）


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


### 双打多能力提升招式movie与逐项提交（2026-10-12）


2026-10-12，证据 assets/recreation-double-multi-boost/。上轮正常双打CosmicPower出现能力数值即时改变、没有MoveAnim的缺口。本轮按原battle_scripts_1.s的EffectCosmicPower/BulkUp/CalmMind/DragonDance接入共同流程：attackstring/PP之后检查两项上限；至少一项可提升时先完整招式movie，随后General_StatsChange控制器返回，再依原顺序逐项statbuffchange/printfromtable/waitmessage64。两项满时跳过所有movie、pause32、原“stats won't/go any higher!”提示等待64。原单能力提升EffectStatUp是先statbuffchange再attackanimation，与multi不同，尚未迁移，不在此混用。

新增StatBoostAction与BoostGraphical/Controller/Apply/CaptionRegister/Wait阶段，保留能力到达提交callback前的旧值，各项满时跳过该项提示。已有apply_stage执行实际delta，新controller采用原前缀与两行rose提示。Substitute按既有原任务先换回本体、播放招式、恢复替身，之后stats；HP/PP/队友行动冻结到此controller返回，能力immunity扫描后归还当前消息/行动流程。原非live接口仍保持既有即时效果，用于已有逻辑API；未以它代替用户运行时movie。

General_StatsChange现在作为独立动画控制器阶段启动，native arg选择保留于stat_boost.graphical_arg（两项可变55，单项STAT_ANIM_PLUS1-1+statid），四原battler IDs绑定actor与self-target。**AnimTask_StatsChange仍是既有fallback任务，原色带/BG窗口回调与animationData.animArg消费尚未移植**，本轮不会把空占位效果或其时长称为原作图形验收。下一阶段必须补battle_anim_status_effects.c:455与AnimTask_StatChange及实际素材/窗口/palette，同样不能以多能力流程收尾宣称所有状态招式或全moveend/item完成。

2专项tests通过0失败2.16s：四moves×四native roles×三cap状态（均未满、第一项满、两项满）共48组合，movie/General阶段不提交数值、逐项提交与65typed控制器（64wait加交接）、满能力32pause/单failure提示、原actorPP仅扣1与全部HP保持；另原替身out/back/controller期间保持旧stage与subHP。既有非liveeffect_id_self_boosts_apply通过1/0。源五段script逐字摘录及battle_script_commands/animationData/stat-string hashes保留，未运行原ARM script或GPU；证据不能推出GeneralStats图形完成。

完整回归/存档副本实机结果见下方最终验收。剩余单能力升降/其他状态movie、GeneralStats完整原callback、完整GPU/framebuffer、自然剧情/活动与所有平台均未证明；完整复刻goal继续。无提交/合并/部署/原档修改。


最终验收：完整监督4009082/子4009083 exit0，2635通过/0失败/11忽略193.87s（监督194.11s），16源码/素材/fixture hashes当前一致。Linux build18.72s/Web wasm check4.82s通过。原stat图形任务仍占位，这次完整回归通过不能消除该缺口。

独立原v57正常Twins菜单：CosmicPower招式movie252 observations、GeneralStats占位控制器27callbacks，stage顺序严格(0,0)→(1,0)→(1,1)，两个typed caption各65callbacks。动画及General控制器期间两stage仍0；HP177/47保持，actorPP10→9、partnerPP40保持。debug原生四锚点actor/self-target；native driver4021229正常退出，binary/hash见acceptance，原checkpoint精确hash见下段。

原checkpoint精确SHA256：9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120，当前原档未改动。半像素滑动187连续小屏观察X=0，Y增量严格0/1交替，每2callback1pixel。13个可见Cosmic背景采样帧、每1536pixels与原screen指数/原RGB555及源black blend公式完全吻合；完整17系数候选差异保留，黑到全0不作为位置证明。原恢复terrain、两行DEFENSE/SP.DEF rose captions与movie84/192及after5张PNG实际查看。此为受控native运行及局部framebuffer，不替代自然学习/队伍构建/ROM绝对CPU GPU验收。

native-rng-check独立重读protocol验证728个单帧步进：LCG状态按rng_calls精确演进，Text/UtilityMovie/controller/General占位/Apply/CaptionRegister/Wait每步只一次VBlank draw，数据提交/提示等待不额外消费Random。source.diff、acceptance、source excerpts/hash、focused/full/build日志、native协议PNG、pixels/half-pixel/RNG检查全部保留。

下一项：移植battle_anim_status_effects.c AnimTask_StatsChange→AnimTask_StatChange，传入原animationData.animArg并绘制正确色带/窗口/BG/OBJ，不把当前27callback占位当作原时长；单能力变化不同脚本顺序及其它状态招式也仍待迁移，完整moveend/items/global owners/自然剧情活动和所有平台继续验证。无提交/合并/部署/原档修改，完整复刻goal未完成。


### 原作能力变化色带、窗口与General调度（2026-10-12）


2026-10-12，证据 assets/recreation-stat-change-mask/。上一阶段General_StatsChange占位任务已替换为原AnimTask_StatsChange选择器与StatsChangeAnimation回调。原animationData.animArg由双打多能力控制器传入：+1=15..21、-1=22..28、+2=39..45、-2=46..52，多项55..58。映射原stat颜色顺序与剧烈/下降标志；无效参数按原default立即销毁，不显示默认颜色。原C函数逐字提取执行60参数案例，四角色×可见/不可见队友480组合均核对；无效参数初版对照失败促成修正，失败证据保留。

原stat.png、两张32×32 tilemap和8组pal提取成131072个原索引与RGB555色，保留h/v flip，不生成或重画素材。BG1调色盘8按原LoadCompressedPalette写入共享base/faded，后续按drawn palette读取。OBJ-window只显示原角色不透明像素内的色带；上升X0/Y每callback+3，下降X64/Y每callback-3；正常alpha0→10每两callback一次、hold20、10→0每两callback一次，剧烈0→13/hold30/13→0。归零先ResetBattleAnimBg，再下一callback清理窗口、混色与mask copy/队友priority并销毁。Step3原C四升降/剧烈组合288callbacks逐行比较scroll/alpha/phase/counter/hold/reset/death，无Random。

原CreateInvisibleSpriteCopy复制当前角色图像作OBJ-window。单打与双打绘制共用原mask；双打actor0或3且伙伴可见时BG1 priority1、伙伴OBJ priority由2降到1，色带不覆盖更前面的伙伴；清理后恢复。renderer专项验证透明像素、窗口之外field与更前队友区域保持。其他同时运行的GPU窗口/VRAM别名、跨动画singleton与本控制器之外的特殊mask任务仍未覆盖。

General原Task_ClearBitWhenBattleTableAnimDone priority10内创建Stats priority5，因此创建帧Init后新task在下一帧才Step1。cleanup时priority5的死亡在同次RunTasks中可被priority10脚本读取。原task.c/task.h未修改宿主机探针证明creation G、后续SG、death同帧G结束。初版错误沿用普通move的创建帧Step1和延后死亡，完整2638测试曾通过，但被source调度证据否定；before-general-task-order-fix保存初版源码/full/native，不作为最终验收。最终修正保留总时长normal64/sharp86且setup/声音移到正确后续帧；三个专项通过0失败0.04s。一次更新测试漏加Step1 tick造成对照失败，补正setup次数后通过，未放宽原轨迹断言。

最终完整监督183796/子183797 exit0：2638通过/0失败/11忽略192.87s（监督193.10s），22源码/素材/fixture/提取工具hash当前一致。Linux build8.57s/Web wasm check2.80s通过。原C选择器/Step3、原task调度、源码差异与完整/专项/build日志均保存。

独立v57存档副本正常Twins菜单，CosmicPower movie252观察，GeneralStats64callbacks/62个drawn mask观察，alpha峰值10，原232能力提升音效由Step2发出。两能力仍在原顺序(0,0)→(1,0)→(1,1)，两个typed提示各65callbacks（64wait加交接），HP177/47、actorPP9/partnerPP40保持。765个单帧protocol步进LCG/rng_calls精确一致，每步只一个VBlank draw。native driver198981正常结束，binary 17f3c5acd51ec4a907c994e979ecfbf6ca45b5bff87c2afcafd87ac4afd1c7bc；原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120不变。

check-mask-framebuffer.py从原Charizard/Oddish PNG透明索引、原back coordinates、stat PNG/tilemap/pal独立重组：10采样帧，每帧26880field pixels（其中2147个mask pixels），mask内外与伙伴遮挡全零差异。实际查看alpha4/10/5与恢复后的DEFENSE提示4张PNG。Cosmic背景13采样帧仍吻合，结束后恢复terrain。混色比较采用mGBA默认32位mColorMix5Bit的RGB555展开后混色语义，依据官方源码 https://github.com/mgba-emu/mgba/blob/master/include/mgba-util/image.h 。不能据此宣称原GBA硬件RGB555域精度、ARM绝对帧或完整原CPU/GPU一致。

下一步补单项能力提升/降低原控制器与其他状态招式，扩展General任务调度所有权，继续自然剧情/活动及全平台验证。当前色带不再占位，但完整复刻尚未完成。无提交、合并、发布或原始存档修改。


### 双打单项能力提升、上限与DefenseCurl特殊分支（2026-10-12）


2026-10-12，证据 assets/recreation-double-single-boost/。原BattleScript_EffectStatUp在attackstring/ppreduce之后statbuffchange，然后attackanimation/waitanimation、setgraphicalstatchangevalues、GeneralStats、两行能力提示wait64。与多项提升先movie再逐项提交不同，本轮通过StatBoostAction.precommit区分，只在Text控制器完成后提交一次，movie/General/提示期间保持新值，结束不再重复提交。

适用当前原target_user的正向单项效果解析（EFFECT_<STAT>[_2]_UP）与DefenseCurl。+1原arg15+statid-1，+2原arg39+statid-1，即便旧值5只剩一级空间也按原statChanger +2显示sharply及alpha13/hold30色带。cap6普通单项按原pause32→won't go higher提示64，跳过move和General。DefenseCurl原先setdefensecurlbit，不论cap都保留标志，cap时直接提示、没有普通StatUp的32pause；正常先变Defense再movie。源两段script逐字摘录/hash保留，没有用多项的cap消息/提交顺序替换它。

已有MultiBoost仍先move/General后逐项Apply/Caption，新增单项走GeneralController→Caption，最后ImmunityScan返回原队列。替身复用既有原任务出本体、招式movie、恢复替身、General窗口；HP和伙伴行动保持，PP只扣一次。非live逻辑API仍采用原有即时接口，不用于用户运行时验收。

专项1test通过0失败8.59s：Harden/Withdraw/Howl/Meditate/SwordsDance/Agility/Amnesia/Barrier/IronDefense/TailGlow/DoubleTeam/DefenseCurl，共12moves×4battler IDs×初始-6/0/5/6=192组合。验证Text前旧值、后续新值、sharp mask参数、cap跳过动画、typed wait65、普通pause32与Curl特殊0、Curl bit、PP/全部HP冻结。既有多项与替身2tests通过0失败2.16s，原多项提交顺序未改。

Minimize有独立setminimize标志/动画，目前仍在旧路径；单项降低还需要原命中、保护/替身/Mist/能力阻止、目标身份等控制器逻辑，不在此误套self boost。其他状态招式、完整moveend/items、跨General任务所有权、原ARM/GPU/硬件RGB555精度、自然剧情活动/所有平台均仍待验证。完整回归和存档副本实机结果见下方最终验收。无提交/合并/发布/原档修改，完整复刻goal未完成。


最终验收：完整监督1687063/子1687064 exit0，2639通过/0失败/11忽略232.53s（监督232.81s），22源码/素材/fixture/提取工具hash当前一致。Linux build20.63s/Web wasm check4.31s通过，无额外源码修改或扩大测试循环。

独立v57正常Twins菜单，SwordsDance movie66观察、GeneralSharp86callbacks/84个drawn mask观察，原arg39→Attack红色、alpha峰13、hold30，原actorAttack严格Text时0、movie开始前2，之后General和提示保持2，无二次Apply。typed caption65callbacks（wait64加交接）；HP177/47、actorPP9/partnerPP40保持。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变；native driver1699682正常结束，binary 87a2dc50799b24d38647c06206f243d4f0320b5fcd27ba337b1b8915fee237bc。

14个mask采样帧，每帧26880field pixels（2147mask pixels），从原Charizard/Oddish透明PNG、back coordinates、原stat_tilemap_1/stat.png/stat2.pal和既有mGBA32位展开后混色域独立复算，mask内外/伙伴遮挡均零差异。实际查看alpha13两图与两行ATTACK/sharply rose提示三图。461个单帧协议步进验证LCG/rng_calls，每阶段只一次VBlank draw，提示和数据操作不额外消费Random。没有证明原ARM绝对帧、GBA硬件RGB555域或所有图形路径。

acceptance/source.diff、原script摘录/hash、专项与完整/build日志、存档副本native协议PNG、pixel/RNG复算均保留。接下来推进单项降低与Minimize特殊路径、其它状态controller和完整moveend/items，继续全剧情/活动/平台验收；完整复刻goal仍未完成。无提交、合并、发布或原档修改。


### Minimize 标记、共享闪避映射与 Stomp 倍率（2026-10-13）


2026-10-13，证据 assets/recreation-minimize-volatile/。原BattleScript_EffectMinimize先attackcanceler/setminimize，再Evasion+1、attackstring/PP/StatUp；Cmd_setminimize仅在HITMARKER_OBEYS时设置STATUS3_MINIMIZED，即便能力已满也保留标记。原EffectStomp仅当目标有该标记才设置sDMG_MULTIPLIER2，Cmd_damagecalc在crit与该script multiplier阶段相乘，没有命中绕过或后世对BodySlam等的加成。

新增DoubleBattler.minimized，switch_in默认false，濒死命名清理显式清false；Haze只清能力不清标记，BatonPass原status3 mask不包含Minimized，不传给接收者。新动作重置服从上下文，RandomMove不服从保留false，内部called/rebound/obedience_checked路径继承它，使Cmd_setminimize条件适用于被调用招式。测试为受控服从上下文及已有正常动作规则，尚不证明全部原CPU不服从/调用链组合。

正常live Minimize接入单能力precommit控制器，Text结束时Evasion+1、后续招式/GeneralStats/64wait保持新值，cap6标记仍设置但跳过两个movie并pause32/上限提示。**AnimTask_Minimize实际缩小/三轮复制残影仍是既有fallback，没有在此验收为原动画**；下一阶段需要移植battle_anim_effects_2.c:2033–2170的matrix/clone/lifetime/priority/y-offset控制器。

专项发现共享move_effect把EFFECT_MINIMIZE与DEFENSE_CURL/SCREENS合并映射Defense+1，导致nonlive Minimize闪避未改变。共享data映射拆为Evasion+1，修正单打/双打的能力值映射；单打Minimized标记/Stomp特殊处理尚未移植，不能据此称两引擎该机制完成；DEFENSE_CURL/SCREENS原分支保持。初次专项被此错误否定，失败日志保留，修正后3test通过0失败24.16s。既有12单项moves×4roles×4旧值192组合通过0失败16.31s。

专项覆盖4roles×未满/满值的marker与live controller、called non-obey继承false仍提升Evasion/普通下一动作重置true、Haze保留、Baton/普通switch/faint不保留；Stomp/BodySlam×4roles×32seeds=256组伤害/RNG对照，marked Stomp原base100与unmarked base200经同一原后续流水线一致，BodySlam无倍率，RNG state/calls完全相同。未为Stomp加入必中，不绕开原match阶段accuracy/evasion、Protection/Substitute/type gates。

源Minimize/Stomp脚本与Cmd_setminimize逐字摘录/hash、Baton status3 mask与damagecalc源码审计保留。完整回归、存档副本实机和验证记录见下方最终验收。还需实际Minimize图形、原CPU全部命中/服从组合、其它状态controller、完整moveend/items、自然剧情活动及所有平台；完整复刻goal未完成。无提交/合并/发布/原档修改。


最终完整监督2050106/子2050112 exit0：2642通过/0失败/11忽略264.97s（监督265.48s），23源码/素材/fixture/提取工具hash当前一致。Linux build31.50s/Web wasm check44.27s通过。没有用回归通过覆盖Minimize图形占位的事实。

独立原v57存档正常Twins菜单：Minimized/obeyed在Text前已true，Evasion在Text后0→1；GeneralEvasion原arg21→stat4，正常alpha峰10、64callbacks/62drawn mask观察，typed EVASION/rose提示65callbacks（wait64加交接）。HP177/47、actorPP9/partnerPP40保持。move127观察仅是当前fallback+脚本声音/gates运行，未验收为原縮小/复制残影时长。原checkpoint SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变，native driver2067239正常结束，binary 72128f17bd52e7dca55785628f9c38248e5cdb81b77fb79236f8ec1520891f22。

10色带采样帧每26880field pixels（2147mask pixels）从原Charizard/Oddish PNG、back coordinates、stat tilemap/gfx/stat6.pal独立复算，mask内外和更前伙伴区域全零差异；实际查看alpha10及恢复后的EVASION提示。456个单帧协议步进LCG/rng_calls一致，只一次VBlank draw，无额外状态数据Random。比较采用既有mGBA32位混色域，不宣称原GBA硬件RGB555/ARM绝对帧或整个GPU。

source.diff/acceptance、原脚本/标记源码摘录与hash、初次失败与修正专项日志、完整/build日志、native协议PNG和pixel/RNG检查保存。新共享data映射修正单打能力数值，单打marker/Stomp与实际Minimize动画尚未完成，下一阶段继续这些缺口及其它状态控制器/剧情活动平台验证。完整复刻goal仍活动，无提交/合并/部署/原档修改。


### Minimize 原缩小与残影动画（2026-10-13）

完成 `AnimTask_Minimize` 正常资源路径，取代上一阶段占位任务：三轮缩小、每轮三个冻结matrix/y2的残影、子回调16次寿命、脚底偏移、恢复及视觉门；原parent151回调，普通move152帧完成。共同单/双打绘制使用直接Q8 matrix、native subpriority和最前OBJ与BG混色。

四个原C函数host执行生成2416行，对照四roles×四Yoffset的逐回调状态与绘制快照；另有四roles的interpreter门及遮挡/混色专项。新增测试颜色预期首轮写错，完整2644通过/1失败证据保留；修正后完整2645通过/0失败/11忽略246.05s，监督2742840/子2742842 exit0，源码hash一致。Linux22.47s/Web31.99s通过。

原v57存档副本Twins正常菜单实机152帧动画、General Evasion64帧、提示65回调，HP177/47、PP9/40、Evasion0→1；12动画帧和10属性色带帧各26880field pixels独立复算全零差异，481次单帧推进均仅一次VBlank RNG。实际查看三残影、最小本体和恢复提示。原档SHA2569561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120未变。

证据 `assets/recreation-minimize-animation/acceptance.json` / `source.diff`，详细范围见 `firered/docs/regression-minimize-animation.md`。尚未证明资源耗尽、原task data15/sprite-ID别名、ARM/OAM绝对帧或GBA硬件RGB555域；单打实机截图及Minimized/Stomp机制仍待补。完整复刻目标仍活动，其它动画/剧情/活动/全部平台验收未完成。无提交、合并、部署或原档修改。


### 单打 Minimize 标记与 Stomp 倍率、自用能力目标（2026-10-13）

单打两侧新增 Minimized，服从动作设置（包括已满闪避）；真实不服从随机选招不设标记但仍加自身闪避，下一正常动作重置上下文，called/rebound继承。Haze保留、普通换人/接棒/濒死清除。Stomp目标有标记时damagecalc倍率2，BodySlam无加成，accuracy/Protect/Substitute门保留。

检查发现通用StatStage把自用提升作用对手并多抽accuracy Random；按target_user修正作用自己和跳过命中抽取。九个自用/降能力招式专项、实际不服从路径、marker生命周期、128组两侧伤害/RNG对照及命中/防护门覆盖。四专项通过；最终完整2649通过/0失败/11忽略218.13s，监督3122138/子3122140 exit0；Linux14.72s/Web17.42s通过。

新调试字段造成首轮golden唯一失败，独立验证仅sight3条新增默认状态、其余state完全相同；已更新对应schema，未替换旧fb fingerprints，生成器揭示先前图形漂移记录另存。完整重跑及源码hash一致。Route1真实野生遭遇/FIGHT/Minimize实机flags true/false、Evasion1/0、画面HP177/PP9（模型提前算出随后Tackle后的HP174），原存档哈希未变；12帧各26880field pixels独立源PNG/directQ8/priority/BG混色核对全零差异，151实际动画步进只一次VBlank Random。实际查看三残影与完整提示，验收为此正常单打图形及机制，不能等价全部单打controller。

证据 `assets/recreation-single-minimize/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-minimize.md`。后续首先需消除单打整回合预计算，将HP/能力/volatile改为原controller时机提交；还需单打原StatUp文字格式/GeneralStats/上限停顿控制流、所有原不服从/called/伤害边界，以及原GPU/全部动画/剧情/活动/平台。完整复刻目标仍活动，无提交、合并、部署或原档修改。


### 单打动作与回合结束延后到控制器位置（2026-10-13）

实机入口改为按动作命令推进，下一动作/turn-end等待前一动作的文字/动画/健康条步骤完成才运行原攻击规则，使用真实当前状态/共享RNG；没有预测后再回滚。4,967行原nested strike helpers搬移除enqueue门后hash完全一致，离线整回合规则测试仍调用同一函数。Pursuit→换人单独排队，KO取消自愿换人；普通换人、失败捕获/道具后的对手动作、roamer run和回合结束均接入live入口。

新三专项通过：Minimize实际HP/敌方PP/RNG不提前改，敌方Haze读取上一动作的闪避，中毒等到turn-end，Pursuit攻击旧mon且动画步骤后才换人。首轮完整2640通过/12旧时序断言失败证据保留；UI集成测试改为先断言尚未执行，再用真实update回调等到对应controller，原结果/RNG断言保持，捕获/蓄力/锁定/选招/换人/道具/笛子及Game专项均通过。最终完整2652通过/0失败/11忽略211.90s，监督3637579/子3637580 exit0，源码hash一致；Linux20.87s/Web27.70s通过。

原v57私有副本Route1野生遭遇和FIGHT菜单：Minimize动画及EVASION提示时logicalHP177、PP9，与画面一致，消除了上一阶段提前算出敌方Tackle后HP174的问题。12动画帧每26880field pixels独立复算全零差异，151实际动画单帧LCG/calls只一次VBlank；原checkpoint哈希未变。实际查看完整提示画面。

证据 `assets/recreation-single-live-actions/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-live-actions.md`。仍需拆细同一action内部HP/状态/连击/contact及turn-end内部残余等原script/controller提交时机，AI/item/switch和动态Encore/替换招式组合亦未全验收。单打属性控制器、全部动画/剧情/活动/平台及原GPU精度仍待完成。完整复刻目标活动，无提交、合并、部署或原档修改。

最终diff检查删除了搬移代码中的一行空行尾随空格（battle.rs:23288），源码token序列不变；完整测试源码副本/hash与当前hash及差异检查分别保留于tested-battle.rs / whitespace-cleanup.json / acceptance。此后未重复完整回归。


### 单打普通伤害 datahpupdate 与受击/健康条交接（2026-10-13）

live成功普通单次伤害改为boxed prepared payload，伤害及存活结果供健康条使用，真实HP不提前写；按move动画→受击反馈/waitstate→健康条→下一脚本callback提交。源BattleMainCB1先script后controller，closing frame不提前消费完成标记。559行原post-damage tail搬移hash相同，离线规则语义保留。FocusBand在动画前抽取并复用，包括doll，不在commit再抽；Endure/FalseSwipe预览对应实际终点，Pursuit KO取消选中换人随commit处理。

三专项2.01s通过，128组两侧×Sub有无×32seed FocusBand抽取/存活/道具/RNG一致；双方动画/受击/健康条时actualHP旧值、bar closing frame未commit、sub/Bide和存活门覆盖。首轮完整2654通过/1旧Game时序测试失败证据保留，改为真实Game callback检查模型HP尚旧及各控制器顺序，且修正受击/健康条原并行和closing frame误提前消费。最终2655通过/0失败/11忽略214.73s，监督38818/子38836 exit0，源码hash一致；Linux15.68s/Web20.19s通过。

原v57私有副本Route1自然Pidgey3/FIGHT/Tackle：actualHP15保持到move动画、Hit10→1和healthbar15→1完成；已zero-bar的controller-ready帧model仍15，下一脚本callback才0。原checkpoint哈希未变，实际查看中段与zero-bar交接图；148次单帧LCG/calls仅一次VBlank。证据 `assets/recreation-single-datahp/acceptance.json` / `source.diff`，详见 `firered/docs/regression-single-datahp.md`。

仍沿用旧HP滚动，未验收原CalcNewBarValue整数/Q8时长/healthbar glyph，下一步需移植；tail内状态/contact/Rage/recoil/drain/faint/EXP仍合并，部分riders在prepare，尚未按crit/result/secondary/moveend全拆。Substitute damage文字controller、连击/Explosion/self-hit/future/Oak特殊页、全部剧情/活动/平台及GBA/OAM/ARM精度未完成。完整复刻目标仍活动，无提交、合并、部署或原档改写。


### 共享原作健康条整数/Q8与像素颜色（2026-10-13）

替换单打maxHP/32近似，复用原DoubleHpBar生产数学为shared hp_bar模块（仅改名/可见性，body hash相同）。max<48按(max<<8)/48 Q8推进、扣血ceil/回血floor，max>=48每次1HP；达到endpoint后另一次terminal callback。不变HP的普通hit也保留controller终止。渲染直接使用current对应的filled pixels，避免取整shown反算；24/9像素边界决定green/yellow/red，零填充且endpoint>0有1px floor。

原CalcNewBarValue/CalcBarFilledPixels两C函数host执行113cases/7613rows与Rust逐callback相同，覆盖扣血/回血/不变及整数/Q8边界和u16小步边界。新增math/render专项及既有Double/HP图块颜色专项通过。首轮完整2657通过但原PNG/PAL检查发现222–240/384像素通道差1，保留失败记录，不将checker改为旧色域；修正共享HP图块RGB555展开，再重跑。最终2657通过/0失败/11忽略225.14s，监督809152/子809156 exit0，源码hash一致；Linux8.02s/Web9.63s通过。

原v57私有存档Route1 Pidgey3/FIGHT/Tackle：15→0 48个Q8推进callback+第49terminal，controller-ready仍modelHP15、下一script才0。8图各384pixel用原indexed PNG/PAL、tile offset3/47/56与C pixel/color选择独立复算，全部零差异；182个单帧LCG/calls仅一次VBlank。实际查看green25/yellow24边界，原checkpoint哈希未变。证据 `assets/recreation-native-hp-bar/acceptance.json` / `source.diff`，详见 `firered/docs/regression-native-hp-bar.md`。

只验收健康条数学、正常6图块颜色/像素与本次controller进度；原ARM/OAM绝对帧、flash及其它UI palette未全统一，crit/result/secondary/contact/faint/recoil/drain及特殊script仍需拆分，所有剧情/活动/平台最终验收未完成。完整复刻目标仍活动，无提交、合并、部署或原档修改。


## Dotzuki 0.9 接入：构建与原生检查通过，完整回归仍有3项失败

PR #1 已合入 feat/johto-mvp，当前 main 工作树没有该升级。本次按其目的更新共享依赖，Cargo.lock 实际解析 Dotzuki 0.9.1；取消 crates.io 的本地 engine override。原本地副本包含额外的 facing lock / movement direction 能力，保留文件和在途修改，但生产依赖不再使用它。FireRedActor 薄适配层只保留该行为，并设置原作 1/2 px 每帧步速，插值和碰撞仍使用发布版共享 actor。

Linux check/build、Web wasm32 check 均通过，朝向锁定 5 项通过（含原冠军结局）。独立 harness 将先前生产 actor 与新适配层比较 50,000 个确定性操作状态及到达结果，全匹配。覆盖锁定、独立方向、放置、碰撞、跑步、速度覆盖与 nudge，非穷尽/ARM 绝对帧证明。

原 v57 存档的私人副本跑 Route1 Pidgey3 / Tackle，15→0 的 Q8 HP 控制器及延后提交通过。8 张截图血条各384像素对原 PNG/PAL 与 C 数据零差异；182 次逐帧 RNG 检查通过。原存档 SHA256 保持 9561a58ad406daa469795c39b7ed226a94b4b22184bce7fc0470a86ac87aa120。查看了黄色血条实机截图。

完整回归：2654 通过 / 3 失败 / 11 忽略，232.72 秒，supervisor 1589638 / child 1589639，exit101；记录的全部源码 hash 终态一致。失败为 battle_exp_lands_at_the_faint、teachy_tv_granted_after_tutorial、viridian_triggers_road_and_gym。前者400帧内未显示经验页；后两者实际让玩家普通战斗并输了 WEEDLE，故教学剧情没有完成。现有 StartOldManTutorialBattle 实现自身明确标注 old-man controller / 投球规则缺口。不能将本轮称为全量验收通过，不能只加强玩家来掩盖原作捕捉教学缺失。下一步检查经验提示时序，并补原作老人的捕捉演示。

同时修复尚在制作中的 single-post-hit 元数据生成器的标签可达性错误（goto 终止、空 alias 跳转、条件分支 fallthrough、剔除注释引用）：Hit 不再错误标为含效果设置，Absorb 不再错误执行通用附加效果随机数。该阶段仍未完成，另存资产目录。

证据：assets/recreation-dotzuki-09-integration/acceptance.json、source.diff、test-job.json、test-terminal.json、actor-parity-result.json 及 native/*.png。没有提交、合并或部署；完整复刻目标继续活动。


## 老人捕捉教学原流程与经验提示回归修复

StartOldManTutorialBattle 原先仅设置标志并启动普通野战。现在独立 old-man 控制器自动播放：64帧后选择 BAG，再64帧开包；教学背包只含 POTION/POKé BALL，按原 Task_Bag_OldManTutorial 的102/204/306/408活跃回调检查点，ITEMS→KEY ITEMS→POKé BALLS→USE→关闭，并恢复玩家背包。投球前打印原 STRINGID_OLDMANUSEDITEM。必定三次摇动成功，不进行捕捉/AI/攻击随机判定；Gotcha打印后等待127回调，返回 B_OUTCOME_CAUGHT=7。不送出玩家宝可梦，不给玩家独角虫，不开图鉴/命名，不增加捕获统计，不写回玩家队伍。

教学特殊调用预先按原 CreateMaleMon 建立雄性 WEEDLE5，每次先Random32 OT、后Random32 PID，非雄性重试；之后两次packed IV draws。64种子对原C CreateMaleMon/GetGenderFromSpeciesAndPersonality及随机宏host执行吻合（CreateMon为记录参数并取IV的stub，不声称完整原Pokemon结构/ARM执行）。教学强制Slice过场，seen标记按原battle_main排除教学类型。

导出原old_man_back_pic.png的4帧，65536 RGBA字节全匹配原indexed PNG透明像素。原老人throw pose按24/9/24/9回调选择；菜单提示为原“What will the / old man do?”。捕捉成功后独角虫保持隐藏，落地精灵球保留在成功页，视觉状态与玩家捕获交付状态分开。原ARM绝对帧、pocket/window渐变回调、完整投球运动及音频同步仍待专项校准，不能以活跃任务计数替代绝对帧证明。

此前 battle_exp_lands_at_the_faint 的固定400帧窗口未覆盖新增crit/result/post-hit演出；改为等待真实EXP页（8000帧失败上限），保留“提示时经验未提交，bar落地才提交”断言。没有通过强化玩家或缩短演出来掩盖教学缺口。

新增3项测试（action/bag回调与干扰输入、无按键成功/非交付/队伍背包不变、64种子生成对照），原教学场景测试增加队伍/背包/图鉴不变及outcome7断言。最终全量 2660 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 245.14s，监督2187359/子2187360，exit0，源码hash一致；Linux/Web日志通过。前两轮2660/0/11结果及因继续修正成功页而取消的中间运行均保留，最终验收以当前test-job/terminal为准。

原v57私人存档，真实ViridianCity剧情入口，无按键的教学选包/投球完成并发放TEACHY TV；队伍及图鉴不变，背包只新增奖励，原checkpoint SHA256不变。最终binary 1f657e33b4036dc8c69d90750a31259d77864887a7da4c7a5b5b018c69b9724f；392组4帧battle-only检查仅有每帧VBlank RNG，无其它随机调用。实际查看菜单、选球USE及完整Gotcha成功页。前两次driver接口/消息格式错误保留日志，不当作游戏验收结果。

证据 assets/recreation-old-man-tutorial/acceptance.json、source.diff、native/result.json、native-rng-check.json、old-man-art-check.json、male-oracle-provenance.json。没有提交、合并、部署或原始存档修改。解决Dotzuki接入阶段的3项回归失败；single-post-hit仍需继续，全部剧情/活动/平台及整个复刻目标尚未完成。

验证日志补注：中间取消cargo后旧test子进程曾继续写入复用日志，产生一条非当前终态的264.20s结果。最终按监督2187359的exit0、最后245.14s结果和源码hash一致验收；live-test-executable.json保留当前测试进程证据。


## 单打secondary提示阻塞move-end：阶段验证

上阶段已把正常单打伤害拆到真实datahpupdate，但ApplySinglePostHit仍一次执行附加状态及接触/濒死/经验尾部。新增ApplySingleMoveEnd marker：post-hit只做seteffectwithchance及riders，提示页被真实script runner播放后，才进入move-end。准备 payload继续保留before HP/sub标量，替身已打破也不能让本次接触/附加状态穿透。confusion/flinch的准备结果在secondary节点提交并清空，避免尾部重复。活跃live路径的Defrost/Rage检查移至move-end；旧离线plan_turn使用同一旧尾部，未声称离线路径等同真实UI。

64实际Battle.update用例（两边攻击×有无替身×16种子）验证：Poison Fang准备及HP提交时目标未中毒，actor HP仍300；secondary只消费一次chance draw，出现状态页时actor仍300，整页期间RNG不变；move-end才变282。原Gen3 ROUGH SKIN=maxHP/16，故扣18；原src/battle_util.c:1982-1995核对。替身1HP被打破后body HP不变，无中毒及接触伤害，仍执行原chance draw。Pursuit测试的辅助驱动改为先通过真实更新完成pending post，再执行后续switch命令，避免绕过新marker。

原Cmd_seteffectwithchance逐字C host执行6400组合：percent0/10/30/100、Serene Grace、CERTAIN、NO_EFFECT、has-effect及roll0..99。Rust selector的dispatch/certain/RNG调用次数全部匹配，C还检查effect byte与multihit effect清零。SetMoveEffect为记录调用的stub；不涵盖内部免疫/status脚本。来源和编译脚本在chance-oracle-provenance.json/build-chance-oracle.py。修复的metadata generator已支持空alias、真正goto终止、条件fallthrough、排除注释引用；Hit tuple=(true,false,false)，Absorb无通用chance，Recoil为certain。仅静态可达性，不能证明每个动态脚本分支。

最终全量 2662 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 223.88s；监督2427350/子2427351，exit0，记录源码hash终态一致。Linux构建及Web wasm32检查通过。初次64用例错误按ROUGH SKIN的1/8期望扣37，核对原作1/16后修正期望，未修改生产粗糙皮肤代码。概率枚举为4×2^4×100=6400。

实机Route1 Pidgey3 / Poison Fang，原v57私人副本lead改level5/attack1来避免KO，非正常属性校准；HP15→13，提交前无中毒，提交后才触发一次chance RNG。299次前置单帧只消耗VBlank一次，secondary那帧多一次draw，roll7<=原move表30，触发poison页，actor HP177保持。实际查看datahp-before-secondary.png和secondary-printed.png（HP下降先于PSN出现）。binary 5cd3072f642c9da6c175fbbbfb2771e6713a2dec5dbd81ebc14f04cdf27c3779，原checkpoint哈希不变。

限制：move-end尾部仍将接触状态、faint、recoil/drain和EXP等改变合并，Defrost提示之后的其它move-end阻塞也仍待拆分；特殊脚本/Bounce/多段/Explosion及原ARM绝对帧未完成。本阶段只验收上述secondary屏障，不将单打post-hit或完整复刻标记完成。

证据assets/recreation-single-post-hit/acceptance.json、barrier-source.diff、source.diff、test-job.json、test-terminal.json、native/result.json，新增fixtures/secondary_chance_original.csv。没有提交、合并、部署或原始存档修改。


## 单打Rage / Defrost提示与状态图标时序修复

原Cmd_moveend（battle_script_commands.c:4086-4120）先检查Rage，触发时跳转BattleScript_RageIsBuilding，print/waitmessage64/return；之后检查Defrost，触发BattleScript_DefrostedViaFireMove，print/waitmessage64/updatestatusicon/return；随后才进入SYNCHRONIZE_TARGET和ON_DAMAGE_ABILITIES。原实现一次改变Rage、清Freeze并执行接触尾部，缺Rage提示，解冻提示还未完成时就扣接触伤害。

新增ApplySingleDefrost和ApplySingleDamageTail恢复节点。Rage成功后等待原文提示，才检查Defrost；攻击等级达到6或招式power0跳过Rage，替身/零body HP损失/KO不触发。Defrost成功后先清内部Freeze，按原文打印“[target prefix] was / defrosted!”；pending_defrost_icon将healthbox保留FRZ直到提示结束，之后更新图标并执行尾部。两个healthbox使用同一status显示读取，战斗规则仍读取真实player/enemy status。没有效果的阶段直接继续，同一callback不人为增加空提示或空帧。

8实际Battle.update场景：两边攻击×Rage未达上限/已达上限×body/substitute，使用接触且Gen3特殊FIRE的Flame Wheel。验证HP提交和secondary后仍Freeze、Rage仅5→6、Rage提示期间不能解冻、Defrost提示期间actor HP300不变；内部Freeze清除但healthbox仍FRZ，提示结束尾部才去FRZ并因ROUGH SKIN变282。替身破裂后两个效果及接触均不发生。两页全程无额外RNG。

实际Battle.draw绘制6张240×160帧（native-unit，受控战斗fixture，不是原生程序剧情入口）。每边24×8=192px的图标ROI，在Rage与Defrost提示间零差异，提示后分别96/101像素变化。查看了enemy-rage/enemy-defrost完整文本，以及enemy-contact的接触提示第一帧；后者文字尚在打印，主要用于状态图标消失及HP变化检查。图片来自生产draw，非拼图或截图模拟；未对原ARM截图做全屏像素对照。

最终全量 2663 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 211.38s，监督2697835/子2697836，exit0，全部记录源码hash终态一致。Linux构建16.64s、Web wasm32 check24.38s通过。新增render helper初次传PathBuf而save_png要求&Path导致编译失败，已修正；专项及完整均在最终源码上通过。

原v57私有副本Route1 Poison Fang兼容检查也通过：HP15→13，299个前置单帧仅VBlank，secondary额外一次draw、roll7触发中毒，actorHP177保持。此真实原生程序用例没有Rage/Defrost，不能拿它声称实机校准了这两个效果；仅验证新增空分支未破坏先前post-hit流程。binary 004298e361c047dc5b8d7d454f568a3e2fc863177e08cc92e508a0d39c4bbb9d，原checkpoint SHA256未变。

剩余：目标tryfaint/Grudge/Destiny Bond、接触、recoil/drain、EXP尾部仍合并；原updatestatusicon控制器耗时与其它controller的绝对帧待对照；特殊脚本、多段、Explosion及所有剧情/活动/平台最终验收尚未完成。继续拆分tail，而非以本阶段测试通过宣称完整复刻。

证据assets/recreation-single-move-end-prefix/acceptance.json、source.diff、render-check.json、original-source-provenance.json、test-job.json、test-terminal.json及native/result.json。没有提交、合并、部署或原始存档修改。


## 单打tryfaint顺序、沉降消失与完整经验文字

原普通Hit脚本seteffectwithchance之后先tryfaintmon，再moveendall。旧尾部在同一回调安排目标faint并实际执行接触，导致目标正在提示时攻击者HP已变。新增ApplySinglePreFaint/ApplySingleTryFaint：吸血/反伤提示先经过真实runner，之后处理目标grudge/faint；目标faint步骤完成才进入move-end。pre_faint_committed保留标量已提交状态，尾部不重复吸血、反伤和target_faint_before_contact，target_faint_announced避免重复faint。

首轮专项4 KO用例（两边攻击×grudge开关）验证：HP提交0但Grudge/PP尚未处理，tryfaint节点才将PP34→0；目标faint整个控制器结束前actorHP300不变，move-end才因死去目标ROUGH SKIN变282。经验未提前写回，无额外RNG，尾部无重复目标faint。另1 Absorb用例验证吸血200→201提示先结束，之后才清Grudge/PP0和目标faint，尾部不重复治疗。原eager grudge/destiny stack测试仍通过，但不将其当作live Destiny Bond时序证明。

截图发现原单打Step::Faint只有声音和文字，没有实际沉降，目标/血条也不持续隐藏。新增SingleFaint控制器：cry→64 callback pause→shared FaintVisual slide→controller acknowledge→caption print→empty/return。玩家侧按原+5 y2直到center+y2>160，敌方按原initial setup、1/2 callback delay、每次+8 y2并擦除8px底行到rows<0。原已测试双打FaintVisual搬到shared模块，仅增加crate可见性及Clone；逆向重建的整份double_battle.rs SHA与之前测试源字节匹配（shared-faint-extraction.json）。敌方绘制按剩余行裁剪原art，并持久隐藏目标精灵/阴影；控制器确认后隐藏该healthbox，switch_in_clear恢复新成员。Sprite销毁至healthbox确认的中间回调也隐藏精灵，避免一帧重新出现。Faint字幕不显示交互箭头，最后完整字幕保留一帧后再继续。这里未实现全部cleareffectsonfaint、behind-substitute转换及FaintNamed/特殊form控制器。

原生截图又暴露Tiny EXP bar会在文字仅打印“CHAR…”时完成并回场地。原Cmd_getexp case2打印gain text，case3等gBattleControllerExecFlags=0才EmitExpUpdate。现在active有增量pass等文字完整打印，再推进bar/SE_EXP，landing才commit经验；level_up空条重绘不被文字门拦截。新增慢/中/快三种速度实际update测试，打印期间curr/stepped/done/经验及音效不变，完整文字后SE_EXP一次并正常落地。既有13帧等待、逐像素及不可跳过测试改为从实际文字控制器完成计时，数值/曲线断言不弱化。没有声称bench无bar grant时序亦已完全修复。

中间回归暴露两种旧验证假设：Pursuit KO会完成真实faint并入场唯一替补，测试原先要求仍为CHARIZARD；迁移为分别验证取消自愿换人及forced replacement，且取消命令不会再次改HP/队伍origin。原battle fade测试以已隐藏敌方healthbox区域按OBJ减色，改为活着的玩家box可见114×40区；原BG/OBJ减色公式及37回调检查保留。另3经验曲线旧测试从文字开始计bar，迁移到文字打印结束；专项保持13 hold/每像素/多level pass校验。

最终全量 2666 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 214.69s；监督24194/子24195，exit0，记录源码hash终态一致。Linux14.21s、Web wasm32 check4.32s通过；各阶段失败/中间绿色但视觉未通过的记录均保存在before-*子目录，不把历史结果当当前验收。

最终原v57私有副本真实Route1/Pidgey3/Tackle：15→0实际HP提交在faint之前，普通Hit effect byte0仍执行一次chance draw（roll10），随后cry/pause/沉降/目标faint完整文字，再进入完整“CHARIZARD gained / 23 EXP. Points!”页。实际查看068/078沉降、082 sprite消失但box未确认、完整faint和EXP图。源checkpoint SHA不变，最终binary 97f37981e173d51dec54bb9d410c7f2195a2851c9d7a4b6912cbe7f43a2bea2b。实机Pidgey不带Rough Skin/Grudge；这些使用真实update受控fixtures，非原ARM/OAM绝对帧证明。

明确剩余：Destiny Bond的HP目前仍在提示之前改变；吸血/反伤/接触的独立bar/datahp与状态清理仍需逐脚本拆分；完整FaintClearSetData、substitute转换、named/form-specific faint仍待做。另核实普通战斗trainer back仍硬编码red，玩家女性未传入leaf（battle.rs trainer_back_pic_frame及game.rs stamp_battle_loss_context）；需修复。所有剧情/活动/平台最终验收未完成，完整复刻目标继续活动。

证据assets/recreation-single-tryfaint/acceptance.json、source.diff、shared-faint-extraction.json、test-job.json/test-terminal.json、native/result.json及PNG。没有提交、合并、部署或修改原存档。


## 存档性别对应战斗背面与背包（2026-10-13）

普通单打按存档性别选 red/leaf 背面；场地、单打、双打背包接通女性图及 bank0 背景覆盖，老人教学保持男版。首轮测试发现训练家单打单独初始化，已补齐性别传递。最终2668 passed / 0 failed / 11 ignored，源码哈希终态一致；Linux及网页wasm32通过。私有v57女性且名字RED的真实野生入场及背包截图已检查，原存档哈希不变。双打完整玩家背面入场及全投球帧ARM对照仍待做。证据 assets/recreation-player-gender/acceptance.json，详细说明 firered/docs/regression-player-gender.md。复刻目标继续活动；未提交/合并/部署。


## 单打濒死后状态清理（2026-10-13）

独立接通 cleareffectsonfaint / FaintClearSetData 对应的已建模状态，动画返回后、字幕前清主状态及临时效果并解除对手束缚/迷恋，保留天气、屏障、Wish、种子与伤害桶。变身标志清除后保留临时招式来源，避免复制PP覆盖永久队伍；换人恢复普通PP同步。原函数host C 16关系组合，实际update两项专项通过。最终2670 passed / 0 failed / 11 ignored，205.21s，源码哈希终态一致；Linux/Web通过。原v57私有副本实机中毒1HP喷火龙倒下、走路草入场、退出保存毒已清，原存档哈希未变。FaintNamed/Spikes替补链、Substitute转换、未建模原始数组和Destiny Bond独立HP时序仍待做。证据 assets/recreation-faint-clear/acceptance.json；详细说明 firered/docs/regression-faint-clear.md。完整复刻目标继续活动；未提交/合并/部署。


## 普通单打同命的提示、血条及HP写回（2026-10-13）

新增live DestinyBond控制器：双方名字提示/64等待→攻击者body血条→datahp→攻击者faint→目标faint→move-end。绕过替身，反射伤害桶不变、活动Bide累加；禁止按键跳过固定等待及血条，不显示按A箭头。专项64组合逐callback对照原C HP-bar fixture；最终2671 passed / 0 failed / 11 ignored，206.72s，监督终态exit0及源码哈希一致；Linux/Web通过。原v57私有副本真实同命：波波HP15在名字提示及血条阶段保持，第398观测回调才0，波波先faint再喷火龙，退出存档HP0无毒且原存档SHA未变。原生二进制与当前构建匹配。旧源码测试为箭头修复主动终止，保存before-arrow，不算最终验收。多段/Explosion/特殊即时尾部尚需迁移，不宣称全move-effect同命已完成；FaintNamed/Spikes替补链和Substitute转换仍待做。证据 assets/recreation-destiny-bond/acceptance.json，详细 firered/docs/regression-destiny-bond.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打替身绘制、破裂淡出及濒死转换（2026-10-13）

接通原替身front/back素材与图像控制状态，生成后持续玩偶，破裂General_SubstituteFade后真身回场才提示；濒死cry/pause后Special_SubstituteToMon，swap结束才SE_FAINT/沉降/清状态。MonToSubstitute从默认占位改为原9步矩阵变形、下落/弹跳与两次音效，单/双打矩阵通道接通。原C oracle共swap168/fade100/create136 callback行，专项50项通过。全量初轮新增诊断字段触发golden差异及内嵌动画对象造成stack overflow，补空替身schema且旧JSON/所有fb hashes保持一致，动画改Box；截图复核又修复phase>=2误隐藏swap4/5，并补可见性专项。失败/旧数学绿色但视觉未通过记录存于before-*。最终2674 passed / 0 failed / 11 ignored，202.48s，默认栈title测试通过，源码hash终态一致；Linux/Web通过。最终v57私有副本实机玩偶移出/真身返回/沉降/走路草替补已目视核验，原存档SHA不变，最终二进制与当前构建相同。普通攻击时替身/真身roundtrip、替身HP成本独立bar/datahp、FaintNamed/Spikes及毒残余debug文字仍待做。证据assets/recreation-single-substitute/acceptance.json，详见firered/docs/regression-single-substitute.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打出招前后替身/真身控制器（2026-10-13）

按原Player/OpponentDoMoveAnimation接通SubstituteToMon→主动画→MonToSubstitute→确认；完整控制器之前不释放hit/healthbar/datahp，也不显示按A箭头。MultiAttack携带原remaining counter，提前KO仍保留剩余次数，中间命中保留body/flag_x8，最后一击再恢复玩偶。修正已显示body但替身活动的faint边界，仍按原behind状态先swap再沉降。原函数host C 32组合与实际update四项专项通过；最终2678 passed / 0 failed / 11 ignored，214.12s，监督exit0、源码hash一致，Linux/Web通过。最终v57私有副本明确cursor1/Move_SPLASH，玩偶出→真身出招→玩偶回→菜单四图已目视核验，控制器0..3记录且HP132/SubHP42全程不动，退出保存正常、原存档SHA不变，最终原生二进制匹配当前构建。驱动连续A与DOWN选二招错误均停止归档并改等待自动结算/RIGHT及cursor/animation断言；旧single-substitute记录第二行动实际重复SUBSTITUTE而非SPLASH，已改文档/验收说明，原生成/毒濒死证据仍有效。替身成本独立bar/datahp、双打/general控制器、多段预计算damage及FaintNamed等仍待做。证据assets/recreation-substitute-move-controller/acceptance.json，详见firered/docs/regression-substitute-move-controller.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打替身成本的动画/bar/datahp与失败分支（2026-10-13）

统一双方严格HP>max(1,maxHP/4)判断，成功只先设置toy/解除Wrap，live动画完成后自身native bar→datahp/party HP→确认→原名字结果→move-end。更新physical/active Bide桶并保留special，成本绕过toy HP；ORAN按成本后HP判断且不提前消费。已有/不足不动画、不扣HP、Wrap保留，打印攻击字符串后32callback再原失败文案。新生成SUBSTITUTE不被旧多段body标记额外包裹。原Cmd_setsub/datahp host C 440组，9组cost bar375callback，实际update五项及原替身54专项通过。最终2683 passed / 0 failed / 11 ignored，200.14s，监督exit0及源码hash一致；Linux/Web通过。最终v57私有副本动画/自bar期实际177，bar中段可见153但实际仍177，终端后才写132，再完整名字结果；截图已核验、保存HP132、原存档SHA不变、最终原生二进制匹配当前构建。中间监督exit143无terminal记录不算最终证明，归档before-creation-boundary。双打成本、Snatch/调用全组合、其他HP/faint及全剧情活动平台验收仍待做。证据assets/recreation-substitute-cost/acceptance.json，详见firered/docs/regression-substitute-cost.md。完整复刻目标继续活动；未提交/合并/部署。


## 剧毒取整与中毒/灼伤文字（2026-10-13）

修复剧毒先乘后除造成多扣HP：按原作先maxHP/16取整、最低1，再乘上限15的回合倍率；maxHP47第二次由5改4。Residual改原作两行“{name} is hurt / by poison!”或“by its burn!”，删除调试damage后缀。提取battle_util.c三个case原文的host C oracle1584组，Rust双方3168对照，验证HP0/1/max、非16倍数、计数饱和、濒死标记、Sub/Bide/RNG不变，文字四组合通过。全量2685 passed / 0 failed / 11 ignored，217.42s，监督exit0/源码hash一致，Linux与Web检查通过。最终Linux私有v57存档SPLASH后中毒完整文字截图已目视核验，返回菜单并RUN/保存，原存档SHA未变，二进制匹配当前构建。仍未完成回合末实时控制器：finish_turn集中预计算扣血，需按打印/等待→状态动画→血条→datahp→faint→checkteamslost顺序恢复执行，并保证后续效果不提前结算。证据assets/recreation-status-residual-math/acceptance.json，详见firered/docs/regression-status-residual-math.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打回合末逐项调度与中毒/灼伤实时结算（2026-10-13）

FinishSingleTurn不再预执行整张endturn_tables；保持order/was_alive，以可恢复游标执行field与双方21槽。无可见效果槽按原while同次扫过，有展示/控制器才暂停。毒/剧毒/烧只先计算数值，打印→固定64等待→原Status动画（Sub/半无敌跳过）→确认→own native bar→datahp/party写回→确认→tryfaint；不扣toy、不喂Bide/phys/special。bar终端仍保留旧实际HP，写回同步低血量音效；终队KO后停止另一方残余，有替补则先完成当前faint再执行另一方LEFTOVERS。原C bar10组152callback，240实际update组合逐callback对照3648次，旧剧毒1584 C组保留；四个新增测试和迁移HAZE测试通过。初版每silent槽增加帧导致ETHER/退出回归，与旧HAZE即时扣血断言共3失败，已按原while修正并迁移旧断言；该失败与后续补低HP音效前绿色均保留before-*。最终2689 passed / 0 failed / 11 ignored，208.72s，监督exit0/源码hash一致，Linux/Web通过。最终私有v57原生七阶段记录，完整文字/毒动画/血条中段/终端/实际写回五图已目视核验，原存档SHA未变，二进制匹配当前构建。首次caption过早截到半行已归档并按phase1打印完成后重取。其他slot自己的heal/chip数据仍即时、侧计时器仍分组，Future Sight旧前置时序与双打/完整剧情活动平台验收仍待做。证据assets/recreation-live-status-residual/acceptance.json，详见firered/docs/regression-live-status-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 蜕皮治愈、剧毒残余与状态图标（2026-10-13）

修复SHED_SKIN只清主状态、遗留剧毒计数导致已治愈仍扣血的问题：按原case清完整主状态、toxic计数及NIGHTMARE，保留混乱，同步当前Mon与玩家party。残余只有Poison状态使用toxic倍率，非毒残留计数不产生剧毒伤害，Burn仍普通计算。live用原SHED SKIN两行文字及poison/burn/sleep/paralysis/ice状态词，逻辑状态先清而图标保持到打印+固定64等待结束，图标请求/确认后再进入后续槽，不显示按A箭头或多余动画。原能力case host C672组，双方1344原状态/计数表示转换对照；20实际update与150非毒残留计数组合及原单/双蜕皮随机检查通过。最终2692 passed / 0 failed / 11 ignored，206.96s，监督exit0、源码hash一致，Linux/Web通过。私有v57副本使用合法特性迷你龙63/LEER并按原IV/EV/nature重算stats，实机四阶段截图已目视核验，HP在治愈/等待/图标期间不变，状态None正确保存，原存档SHA未变且原生二进制匹配当前构建。编译阶段Option状态类型不匹配已纠正并保留日志，不计为成功。其他残余内部bar/data、分组侧计时器、Future Sight时序、双打状态控制器与完整剧情活动平台验收仍待做。证据assets/recreation-shed-skin/acceptance.json，详见firered/docs/regression-shed-skin.md。完整复刻目标继续活动；未提交/合并/部署。


## 扎根、雨盘、剩饭的实时回复（2026-10-13）

三种endturn heal不提前改HP。原扎根/剩饭General动画先行且保留前一提示页，到printstring才替换；雨盘无额外动画。Sub跳过General动画但本体仍回复。打印→固定64等待→own native bar→datahp/party与低HP音效更新→确认→下一槽，bar终端仍旧实际HP。不改toy/Bide/phys/special，LEFTOVERS保留，满血/濒死跳过、RainDish遵循天气抑制。原C bar10组90callback，240实际update组合对照2160callback，三新增测试覆盖封顶、Q8/整数、旧页/动画条件、64等待与HP屏障、100→111→122→133→毒的顺序，旧RAIN DISH文本定位改原文案。首轮监督以143结束且无child.wait终态，绿色日志未作为成功证明，已确认相关进程缺失、归档中断记录并以独立监督重跑。最终2695 passed / 0 failed / 11 ignored，216.18s，监督exit0/源码hash一致，Linux/Web通过。私有v57蔓藤怪63/原CHLOROPHYLL/合法INGRAIN/LEFTOVERS，按原IV/EV/nature重算stats，双回复八阶段与11截图已目视核验，第二次从第一已提交HP开始，首轮实机因扎根按原规则禁止RUN，驱动未完成退出，已保留before-ingrain-exit并改合法VINE_WHIP结束战斗后核验保存；动画截图改为原脚本效果较明显的帧。最终HP及道具正确保存，原存档SHA未变，二进制匹配当前构建。其他berry/Wish/chip内部控制器、分组侧计时器、Future Sight时序、双打及完整剧情活动平台验收仍待做。证据assets/recreation-endturn-heal/acceptance.json，详见firered/docs/regression-endturn-heal.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打祈愿的对象与兑现控制器（2026-10-13）

修复Wish到期复活0HP及满血不提示，记录原队伍祈愿者名字（TRANSFORM取原Mon），换人仍显示原祈愿者但按当前受益者maxHP/2最低1回复。原位置2→当轮1→下轮0；到期HP0消耗counter但不提示/复活。回复分支General_WishHeal/Sub跳过→原caster WISH两行→64等待→recipient native bar→datahp/party/audio→确认→recipient regained health两行→64等待；满血无动画/bar，原WISH页→64→32pause→HPfull页→64。删除施放阶段原作没有的made-a-wish文案，旧wish顺序定位改原came true。原C bar10组538callback，80实际update对照4304callback；双方满血max1/47/180、死亡counter、换人/原名字/maxHP、active Bide/Sub及两页等待测试通过。最终2698 passed / 0 failed / 11 ignored，201.48s，监督exit0/源码hash一致，Linux/Web通过。私有v57 JIRACHI63 STAR按原IV/EV/nature与Slow经验/genderless，WISH施放轮不兑现，下一轮换原ODDISH18 BUD，原caster页及受益者max47半数23血条/写回/结果七图已目视核验，HP13→36而非caster max207的半数；RUN后受益者HP正确保存、原存档SHA不变、原生二进制匹配当前构建。首轮绿色与实机换人结果保留before-recipient-name，复核原昵称宏后补双方TRANSFORM受益者名字并重跑最终证据。初轮测试昵称Option/String类型错误已纠正并保留日志，非成功证据。施放move-end整体、双打Wish、其他残余/分组计时/Future Sight与完整剧情活动平台仍待验收。证据assets/recreation-wish/acceptance.json，详见firered/docs/regression-wish.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打噩梦与诅咒的实时持续伤害（2026-10-13）

两个旧即时扣HP槽改为残余kind1/2，原两行提示→64等待→Status_Nightmare/Status_Curse（Sub/半无敌跳过）→确认→own native bar→datahp/party/低HP音效→确认→faint，bar终端仍旧实际HP。不扣toy/不喂Bide/phys/special。awake存活者清nightmare，防止重新睡眠后无重施放便继续受伤。原两个table case host C240组，双方480条件/伤害/清理/脚本/RNG对照；C bar10组276callback，240实际update对照6624callback；100→噩梦55→诅咒10及噩梦KO不继续诅咒通过。初轮测试混淆sleep前置取消FLY/BIDE与后续动画/伤害桶，按原清理后状态修正期待；莓果和HEAL_BELL/SOUNDPROOF旧整回合断言混合了item/move与后续awake槽，改直接handler保留原隔音/非睡眠治愈不清标记的断言，并独立验证后续清理。全量初轮2700/1/11旧铃声断言失败已保存before-bell-stage。最终2701 passed / 0 failed / 11 ignored，205.56s，监督exit0/源码hash一致，Linux/Web通过。私有v57 GASTLY63 SHADE/原LEVITATE/合法CURSE按原IV/EV/nature和MediumSlow重算；敌方HP15→12、damage3，原提示/status2动画/血条中段终端/数据写回/菜单六图已核验，RUN/保存正常、原存档SHA未变、二进制匹配当前构建。Nightmare由C和实际update覆盖，未宣称实机完整ARM动画对比。名字审查确认apply_transform已保留原默认昵称，未做冗余全局改写。Ghost CURSE自身成本、其他持续伤害/berry/分组侧计时/Future Sight、双打及完整剧情活动平台仍待做。证据assets/recreation-volatile-residual/acceptance.json，详见firered/docs/regression-volatile-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 单打束缚的持续伤害、解除与动画选择（2026-10-13）

WRAP槽先减计数，剩余非零General_TurnTrap（Sub跳过）→原hurt/by MOVE页→64等待→native bar→datahp/party/audio→确认→faint；动画期保留上一页，bar终端仍旧HP。不扣toy/不喂Bide。最后计数只原freed/from MOVE页与64等待，无动画/bar/damage，不清MeanLook/Ingrain。0HP不减计数。补以前缺失的AnimTask_GetTrappedMoveAnimId，83/250/128/328映射Fire/Whirlpool/Clamp/Sand，其余Bind/Wrap，args0立即写且task同次自销毁，消除错误默认task/分支。原C selector65536参数（原头文件值核对），WRAP case864组双方1728，bar10组90callback，240实际update对照2160callback及解除/其他限制/dead guard；四个初始新增测试与既有绑定/持续次数等18专项通过；取图发现ConstrictBinding默认生命周期使图形提前消失，移植原暂停/释放/重复压缩/销毁及Target基本坐标与仿射变体，新增三项回调/原C1440行/可见性检查，旧绿色但图形不足证据保留before-binding-port，原3..6初始化不改。编译阶段双重可变借用/测试私有helper调用已纠正保留日志，非成功证据。最终2708 passed / 0 failed / 11 ignored，211.53s，监督exit0/源码hash一致，Linux/Web通过。私有v57 DRATINI7 CURL/合法WRAP、零IV/EV Hardy原种族数值，实机绑定动画先于提示、敌方HP12→11 damage1六阶段已目视核验，RUN/保存正常、原存档SHA未变、二进制匹配当前构建。原C/VM/update覆盖其他束缚与解除，不宣称全部类型原生画面/ARM逐帧一致。其他施放/持续伤害/berry/分组计时/Future Sight、双打及完整剧情活动平台仍待做。证据assets/recreation-wrap-residual/acceptance.json，详见firered/docs/regression-wrap-residual.md。完整复刻目标继续活动；未提交/合并/部署。


## 延迟攻击移至持续伤害和濒死处理之后（2026-10-13）

原BattleTurnPassed先field/battler residuals与HandleFaintedMonActions，再HandleWishPerishSongOnTurnEnd（future先于perish）。将finish_turn提前结算的FUTURE_SIGHT/DOOM_DESIRE提取ent_future_attack，实时表49槽在濒死处理之后执行；eager计划也同步位置。回复控制器完成后才扣计数、做命中伤害计算和进入原landing提示；静默槽仍同次调用。实际update新增三项：双方×两招×八种子32扎根交互（1HP→11再命中余2..4或miss保持11），双方仅剩一只中毒1HP先结束而无future，future先于perish计数。第一次专项因误把所有种子当成命中失败，按实际miss页核验修正并保留日志。最终2711 passed/0 failed/11 ignored，205.32s；Linux/Web exit0、验证前后源码hash一致。未访问或修改存档；本轮没有原生截图，证明范围为原文顺序与实际update交互。原文另确认future应优先伤替身、SKIP_DMG_TRACK不喂Bide，当前内部代码仍不符，及固定等待/bar/datahp/moveend/双槽、perish完整流程仍待修复。证据assets/recreation-future-endturn-order/acceptance.json与firered/docs/regression-future-endturn-order.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击优先伤替身且不累计忍耐（2026-10-13）

原HandleWishPerishSongOnTurnEnd设置SKIP_DMG_TRACK，原Cmd_datahpupdate优先扣替身、过量不溢出本体、两分支不喂gTakenDmg。现独立apply_future_attack_damage修正这两差异，替身耗尽只原fade动画与原两行提示，只有本体归零才faint；玩家本体写回同步party/低HP音效。实时新增ApplySingleFutureDamage，攻击动画与替身承伤原提示结束才实际写回；eager接口继续立即得到最终模型。原完整C函数100组合×双方200对照；实时双方×两招×四替身16场景，动画期HP/替身尚旧、不溢出、fade有界与忍耐保持；100种子miss分支。专项括号/RNG类型编译错误已修正保留日志，最终三项通过。全量2714 passed/0 failed/11 ignored，214.54s，Linux/Web实际exit0且源码hash一致。未访问修改存档；本轮没有原生取图，动画像素仍待验收。固定等待/命中随机发生帧/震动/bar/datahp确认/Endure与FocusBand/其他伤害桶/moveend/双槽、完整剧情活动平台仍需继续。证据assets/recreation-future-damage/acceptance.json与firered/docs/regression-future-damage.md。完整复刻目标继续活动，未提交/合并/部署。


## 延迟攻击的实时等待、命中闪烁与血条写回（2026-10-13）

实时SingleFutureAttack接管到期攻击：原提示打印→固定64等待→命中/随机伤害抽取→两种原general攻击动画→原32计数每4切可见的blink（不可见目标直接确认）→本体native bar/独立-1终端→实际datahp与party/音效→确认→结果→faint屏障。替身使用原承伤/消失页的按键等待，写回后原fade，继续不溢出、不喂Bide。未命中按原MOVE_RESULT_FAILED暂停32→But it failed!→64，修复旧实时miss文字；本体Endure/Focus Band夹至1HP，保留概率抽取/不耗物品及原survival结果/64，Band先原general动画。双方blink原C各33回调一致；bar原C30场景312行，实时40场景与1320blink比较，RNG/固定等待/bar/终端写回/party/濒死屏障及miss、survival三新增专项通过，既有future16专项也通过。最终2717 passed/0 failed/11 ignored，207.85s，Linux/Web实际exit0/源码hash稳定。四张实际Battle::draw合成战斗渲染PNG已目视检查（180动画、177移动、172终端模型180、172写回），不冒充native/ROM或合法存档；没有访问/修改存档。原完整accuracycheck能力/道具/必中/半无敌、healthbox命中特效、其他伤害桶/moveend/双槽、eager旧呈现、原生存档及ARM调度取图、完整剧情活动平台仍待对齐。证据assets/recreation-future-controller/acceptance.json与firered/docs/regression-future-controller.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击的能力道具命中修正与回合护盾清除（2026-10-13）

新增future_accuracy_gate/hits共享于实时与eager：锁定先于半无敌且两种gate无RNG，识破忽略目标闪避，原等级比例后依序复眼130%、有效沙暴沙隐80%、物理活力80%、闪光粉90%/悠闲薰香95%，分别整数截断，数值分支原Random%100+1且保留超过100的抽取。原TurnValuesCleanUp(TRUE)在任何回合结束效果前清Protect/Endure，现finish_turn同步该边界，防止忍住错误挡future。原比例表/完整AccuracyCalcHelper/accuracy算术尾部C51840行，双方103680对照hit与draw；真实RNG包装/CloudNine/锁定与真实FinishSingleTurn护盾先清、1HP目标被击倒三新增专项通过。四处旧完整plan_turn后护盾true断言改为成功提示与false，原挡招/HP/PP/连续概率验证保留。最终2720 passed/0 failed/11 ignored，240.04s；Linux/Web exit0，源码hash一致。没有访问修改存档或本轮截图。C范围明确dynamicType0、正常教程/护盾退出、吸收桩与符号常量，非全Cmd/ABI/ARM证明。前阶段直接Arm控制器Endure测试只证明合成分支，不能当实际完整游戏忍住可挡future；回归文档已补说明。原残留dynamicType的跨动作生命周期、Enigma/教程/吸收失败副作用、healthbox/buckets/moveend/双槽及完整剧情活动平台仍需推进。证据assets/recreation-future-accuracy/acceptance.json与firered/docs/regression-future-accuracy.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击物理伤害记录与动态类型待办审计纠正（2026-10-13）

原HandleAction_ActionFinished每次动作结束清gCurrentMove=MOVE_NONE及dynamicMoveType=0，回合启动也清dynamic；future回合函数不重设两者。此前声称HIDDEN_POWER/WEATHER_BALL动态类型残留到延迟攻击、列作待实现，是漏读该动作结束函数的错误假设，现依据原文明确作废，相关回归文档追加纠正，历史acceptance不伪改。原accuracycheck显式stored move仍读其类型；datahp读MOVE_NONE原Normal类型，所以双方FUTURE_SIGHT/DOOM_DESIRE本体承伤更新物理桶实际HP损失，不覆盖特殊桶，SKIP_DMG_TRACK只跳过Bide累计。共享write_future_attack_hp现于datahp时同步物理桶，0伤害写0、过量夹剩余HP，替身不碰本体桶。原完整C函数120组合×双方240对照及双方×两招×两替身8实际update屏障两个专项通过。最终2722 passed/0 failed/11 ignored，211.84s；Linux/Web exit0，源码hash稳定。未访问修改存档，本轮无截图。healthbox命中特效、完整moveend/物品/记录/双槽、Enigma/教程特殊accuracy与原生ARM取图、完整剧情活动平台仍待推进；不存在上述跨动作动态类型新增组件的必要待办。证据assets/recreation-future-buckets/acceptance.json与firered/docs/regression-future-buckets.md。完整复刻继续活动，未提交/合并/部署。


## 延迟攻击命中时血条面板的原21回调震动（2026-10-13）

原DoHitAnimHealthboxEffect/SpriteCB_HitAnimHealthoxEffect初始+1、每次翻转、21次归零并销毁，在32计数人物blink期间独立结束。现future_healthbox_y按实时命中CB2启动帧与blink并行更新，姓名/性别/等级/状态/HP字样/条/玩家数字同步上下1px，人物与另一面板不平移，受击人物不可见直接确认。原完整初始化+callback C21行，双方×有无替身4场景84偏移对照、人物偏移/旧HP/先归位/不可见2场景，面板内部/另一侧/独立人物区域逐像素检查三专项通过。首次像素检查区域包含原32高敌方框底边而失败，改独立人物区保留其他检查，失败日志保留。最终2725 passed/0 failed/11 ignored，210.22s，Linux/Web exit0、源码hash稳定。八张实际Battle::draw合成基准/±1/归位PNG已目视核验，不冒充native/ROM/合法存档；未访问修改存档。取图另确认旧敌方PSN/HP字样重叠，原UpdateStatusIconInHealthbox会替换HP两tile透明/左框，本轮位移正确不代表该既有UI已对齐，原文证据已记录下一步修复。普通命中/nativeOAM/moveend/物品/记录/双槽及完整剧情活动平台仍需推进。证据assets/recreation-future-healthbox-hit/acceptance.json与firered/docs/regression-future-healthbox-hit.md。完整复刻继续活动，未提交/合并/部署。


## 状态图标切换原HP标签图块（2026-10-13）

原UpdateStatusIconInHealthbox在主要异常状态下，单打敌方与双打双方HP精灵前两tile改为透明/原左框，无状态恢复HP两tile；单打我方保留HP。现共享draw_healthbar_label，单打敌方/双打四框同步可见status分支，沿原素材/fade/flash/偏移，不让HP遮PSN等状态图标；混乱不算主要状态。原完整C函数和gfxID宏28行tile拷贝选择逐像素对照，单打保留我方不透明HP标签、双打真实入场四框左边框、双方解除状态整张240×160恢复基准三专项通过。早期测试常量/入场/矩形及修订括号/API/颜色假设已修正，失败日志保留，原C与整图恢复检查未删。最终2728 passed/0 failed/11 ignored，209.25s，Linux/Web exit0，battle/double等源码hash稳定，原图块素材hash未改。七张实际引擎合成清除/中毒/混合/恢复PNG已目视核验；另当前Linux二进制私有v57原CHARIZARD63统计/合法TM TOXIC10PP、玩家Poison160HP，真实Route1双方中毒菜单HP133、敌14均存活，原生PNG确认敌PSN无HP重叠/我方HP保留，RUN/保存正常，原存档SHA未变/二进制匹配。合成图不冒充native/ROM，双打native及无条HP数字切换模式未验收；普通命中/moveend/道具/记录/双打future及完整剧情活动平台继续。证据assets/recreation-status-hp-label/acceptance.json与firered/docs/regression-status-hp-label.md。完整复刻继续活动，未提交/合并/部署。


## 双打行动菜单START切换我方HP数字显示（2026-10-13）

原HandleInputChooseAction的START在A/B/D-pad之后调用SwapHpBarsWithHpText，仅双打我方已归位的框逐个切换，敌方保留条，无选定行动/SE。现hp_numbers_no_bars双我方状态及对应输入、逐框slide ready、移动/目标/包/party不切，数字用原bold下半字形tile1..3/4/5..7与原corner116，首tile透明保持状态；渲染取现有nativebar.shown但实际滚动场景未单独验收。原gbagfx+完整LUT/decompress C-O0生成空格/数字/斜杠12 glyph768pixel，并与源PNG/原索引映射逐字节一致；corner116切片/色板通过现有HPtile1/2校验。原Swap完整C32条件行，当前滑入能表示的double ready none/left/all12行实际START对照；检查RNG/HP/行动不变、无SE、移动菜单忽略/A优先，两专项通过。早期frame字段及连续送出帧像素误差已修测试；初版全框就绪改逐框就绪，主动停止旧全量实际-15保留before-per-box-ready，不算成功证据。最终2730 passed/0 failed/11 ignored，217.94s，Linux/Web exit0、源码/新原素材hash稳定。三张实际DoubleBattle::draw合成条/数字/恢复PNG已目视核验，状态不变/敌框不变/固定显示帧全图恢复，不冒充原生/ROM；未访问修改存档。数字实战扣血回复/原生double/ARM-OAM调色、Safari/其他callback ready及切换行为、普通命中/moveend/道具/记录/双槽及完整剧情活动平台继续。证据assets/recreation-double-hp-text/acceptance.json与firered/docs/regression-double-hp-text.md。完整复刻继续活动，未提交/合并/部署。


## 双打数字模式实时扣血与贝壳之铃回复验收（2026-10-13）

原CompleteOnHealthbarDone每次MoveBattleBar非-1返回值更新HpText，终端才确认并允许datahp。实际shared双打入场/START/选择SEISMIC_TOSS+SPLASH走live_strike：对我方搭档扣30（max47 Q8/max180整数），攻击敌方后SHELL_BELL回复3（20→23/max47、100→103/max180）；原完整CalcNewBarValue/CalcBarFilledPixels C4组72回调全部在实际UI更新中核对current/shown/pixels与数字区像素，整个滚动/-1模型旧，DataHp/PostHpData才写新HP。数字区期望用原C shown临时作静态模型输入隔离live_strike后立即还原，仅作为binding像素验证，不冒充游戏提前写回。既有生产逻辑已正确，无需更改，新增两个回归锁定证据。六张实际引擎合成165/180、150终端/写回、101/180、103终端/写回PNG已目视核验，相同终端/写回PNG本身不证明model时序，断言提供该证据。最终2732 passed/0 failed/11 ignored，207.35s，Linux/Web exit0且源码/素材hash稳定。无存档访问修改；PORYGON控制器边界参数非合法存档通关，未声明native/ROM/ARM截图。数字原生double/0HP/faint/换人/其他回复与普通命中/moveend/道具/记录/双槽/完整剧情活动平台继续。证据assets/recreation-double-hp-text-live/acceptance.json与firered/docs/regression-double-hp-text-live.md。完整复刻继续活动，未提交/合并/部署。


## 双打数字 HP 的 Linux 原生私有存档验收（2026-10-13）

当前Linux游戏二进制真实Route12 GIA & JES双打，私有v57保留CHARIZARD63/ODDISH18原统计与合法GROWL/SWEET_SCENT、STRENGTH/ABSORB20PP。START数字模式实战敌攻177→174→171，滚动/-1终端旧模型直到DataHp；恢复条正常。另走路草当前40/47实际ABSORB伤4回复40→42，截图41中途/42终端/42写回，PostHpBar与PostHpData全部记录模型仍40，PostHpReturn42。两场胜利返回overworld并保存副本；源存档SHA未变、二进制匹配；回复运行实际exit0。PNG来自实际native进程framebuffer，已目视核验，不冒充ROM或宿主窗口/GPU。初版PP25证据弃用保留；两次回复失败是验收脚本漏独立target阶段误选SWEET_SCENT，现修正输入驱动，不能据此声称游戏目标自动切换缺陷。生产源码未改，逐项核对既有完整2732/0/11及Linux/Web成功源码hash复用。证据assets/recreation-double-hp-native/acceptance.json与firered/docs/regression-double-hp-native.md。0HP/濒死/换人/其他回复、完整剧情活动平台仍需继续，完整复刻未完成；未提交/合并/部署。


## 双打已倒下队友目标改选原作攻击者对面位置（2026-10-13）

原HandleAction_UseMove在所选同侧目标缺席时改选攻击者对面同flank敌人，再缺席则另一flank；旧pick_target同侧仅alive，队友倒下直接取消攻击。现保留存活队友目标，已倒下同侧目标按原顺序回退，且不在替换后再Follow Me/Lightning Rod重定向。原最后absent分支逐字提取host C、原position/side语义72组双方/两flank/所选存活与缺席mask与实际pick_target一致，无新RNG；缺席队友另设置lure/LR确认不重新重定向。shared实时SCRATCH双方四actor×正对敌人有/无8场，实际matched目标、准备/DataHp前旧HP、写回实际伤害及其他槽不误改验证通过。这是执行前设定队友倒下，未冒充前一招击倒队友的完整合法存档通关，原C分支非完整函数/ARM证明。早期测试字段target编译失败修为target_slot并保留日志。最终2734 passed/0 failed/11 ignored，224.53s，Linux/Web exit0，初末源码/fixturehash稳定再核对当前树。本轮无截图或存档访问。证据assets/recreation-double-absent-ally/acceptance.json和firered/docs/regression-double-absent-ally.md。完整剧情活动平台及其他战斗差异继续，完整复刻未完成；未提交/合并/部署。


## 双打完整回合中队友先倒下再改选目标（2026-10-13）

补足前阶段直接设倒下目标后执行攻击的证据范围：shared实际入场与A/D-pad菜单选SCRATCH至1HP存活队友、另一玩家SPLASH，合法native seed仅控制AI目标且保留turn-start抽取/AI选招/速度排序；更快敌方实际SEISMIC_TOSS先击倒队友，随后排队SCRATCH正确改选敌方。玩家左右actor×敌右有/无4场覆盖正对与另flank回退。验证选择时存活、先手敌方DataHp仍旧1HP、后续攻击队友HP0/fainted及prepared实际新目标、敌方DataHp前旧HP/后写伤害、其他存活槽不误伤、两招各扣1PP、回合推进1且pending_turn清空。新增1回归，无生产行为修改；原C72组证明见前阶段。最终2735 passed/0 failed/11 ignored，207.66s，Linux/Web实际exit0，初末源码fixturehash稳定再核对。本场PORYGON/HP速度/seed是合成控制器验证，不冒充合法存档/native/ROM；无存档访问或截图。证据assets/recreation-double-ally-turn/acceptance.json与firered/docs/regression-double-ally-turn.md。完整剧情活动平台及其他战斗差异继续，完整复刻未完成；未提交/合并/部署。


## Linux真实双打队友倒下改选与强制选人缺口（2026-10-13）

私有v57原CHARIZARD63/ODDISH18统计，当前HP1/180及40/47，合法STRENGTH15PP/ABSORB20PP，通过实际Route12 GIA & JES菜单选ABSORB至存活喷火龙。STRENGTH先击倒会BITE的NIDORAN_F，随后敌HORN_ATTACK真实击倒喷火龙；ABSORB按原攻击者对面已缺席→另一flank改至NIDORAN_M实伤4、回复40→42；DataHp前0数字/模型1、后HP0以及回复terminal42/模型40均有断言/实际native framebuffer截图，八张目视检查。第一轮敌打走路草且畏缩、第二轮喷火龙倒下但走路草畏缩，失败保留；第三轮改选通过但脚本误在战斗中debug保存断言失败，保留且不算正常游戏战后保存故障。最终重跑实际exit0并完成训练家战斗、返回overworld后私有保存CHARIZARD0/ODDISH28/RATICATE56；训练家胜利旗标写入，原存档SHA未变，二进制匹配；无生产改动、同一源码2735/0/11及Linux/Webhash复用核对。确认新缺口：replace_fainted自动选首个活bench并派RATICATE，未出现party阶段；原BattleScript_HandleFaintedMon训练家路径openpartyscreen BS_FAINTED要求玩家选人，双打仅跳过可选shift问答。下一步需强制选人/不可取消/拒绝活动槽蛋濒死/双槽顺序预留/撒菱再次濒死重选。本阶段不得据自动换入算完整原作换人验收。证据assets/recreation-double-ally-native/acceptance.json与firered/docs/regression-double-ally-native.md。截图为native进程framebuffer非ROM/宿主GPU；完整复刻继续活动，未提交/合并/部署。


## 双打濒死强制玩家选人及party实时状态同步（2026-10-13）

生产shared/live replace_fainted不再自动选首个bench，原battler ID顺序缺席标记在消息/经验完成后开强制party，B/CANCEL不可退、濒死/蛋/活动槽拒绝，玩家可选非首个有效备用，无新行动/回合/PP消耗。已选者占位，双槽依序选择；玩家撒菱换入又倒下不自动walk bench，存储0HP后重选同槽，恢复pending_turn前处理入场重选。两新增专项覆盖非首个选择、拒绝/不可取消、无RNG/行动消费、双槽次序与占位、1HP三层撒菱后重选；旧eager测试路径保留自动替换，不当作生产证明。原生发现走路草模型42而party40，修advance_required先store两live提交状态/HP/PP并加HP17专项断言。初版native拒绝断言误读dbattle.msg（未含bench_msg）exit1保留；发现旧HP后精确PID主动中断native exit130，初版2737/0/11/245.49s与Linux/Web成功归档before-party-live-sync，不作为最终证据。最终2737 passed/0 failed/11 ignored，206.20s，Linux/Web实际exit0，源码hash稳定复核。修后实际Route12 GIA & JES私有v57原统计/合法STRENGTH15/ABSORB20，选存活队友→敌击倒→ABSORB改选/回复42→强制party显示42/47，B不退出、Charizard无能量/Oddish已在场提示截图核验，按键明确选RATICATE后继续、胜利返回overworld保存Charizard0/Oddish27/Raticate52；源存档SHA不变/二进制匹配/native exit0，12张native framebuffer目视通过，非ROM/OSGPU截图。原SEND OUT/SUMMARY操作窗、Summary控制器、拒绝音效/打印确认、完整换入调度与敌方/legacy及完整剧情活动平台仍待对齐，不宣称完整party UI或复刻完成。证据assets/recreation-double-forced-party/acceptance.json与firered/docs/regression-double-forced-party.md。完整复刻继续活动，未提交/合并/部署。


## 双打强制选人原操作窗、只读SUMMARY与按键音效（2026-10-13）

按原HandleChooseMonSelection/GetPartyMenuActionsTypeInBattle，A选成员先开SEND OUT/SUMMARY/CANCEL（蛋只有SUMMARY/CANCEL），SEND OUT才判无能量/占位，拒绝A/B确认返强制party，操作窗B/CANCEL仅关窗；主party取消原SE_FAILURE，其余接受/移动/发送及SendMon拒绝原SE_SELECT。提取共用StartMenu draw_summary保留场外字段渲染；battle局部只读Summary可浏览成员/Info/Skills/Moves/详情、既有21帧flip、eggInfo/非Info跳egg，退出回最后查看成员操作窗，详情不能swap且原PICK不误SWITCH。原文再核音效：详情A即使不能swap仍SE_SELECT，B退出详情/summary不额外SE，新增事件断言。新增1专项与改按键的既有2专项保留不可取消/无效/双槽/占位/撒菱重选，不把旧直接A发送或egg直接拒绝当原作预期。早期Path借用/flip参数编译失败保留；native12帧旧脚本等待误读注释，修21后UI成功；修前2738/0/11/205.02s及native成功保留before-audio，最终均重验。最终2738 passed/0 failed/11 ignored，211.20s，Linux/Web exit0且源码初末/当前hash严格一致。最终Linux同一二进制真实Route12私有v57原统计合法moves，从队友倒下开强制party、refuse与popup、实际RATICATE Info/Skills64HP/MovesInfo TAIL_WHIP只PICK、B返回popup SEND OUT正常；训练家胜利/overworld保存Charizard0/Oddish27/Raticate64，源存档SHA不变/native exit0。17张native进程framebuffer和2张shared合成图目视核验，四张最终Summary与已阅pre-audio逐字节一致，不冒充ROM/OSGPU。原loader/fades/cry/成员切换callback、拒绝printer完成才确认、完整换入调度及剧情活动平台仍需推进，完整复刻未完成。证据assets/recreation-double-party-actions/acceptance.json和firered/docs/regression-double-party-actions.md。未提交/合并/部署。


## 双打SUMMARY开关页回调、独立调色板与首次鸣叫（2026-10-13）

原party关闭delay-2/0→16后，按CB2_SetUpPSS正常/egg BG/sprites/strings逐回调加载；step13 normal16→0开始，setup不UpdatePaletteFade，FinishSetup后RunTasks先读active再tick，inactive callback发首次Cry_ByMode(pan0)，蛋不发、之后才输入。B/InfoA请求退出，next callback normal0→16，link空等状态后active清除回party初始化while常驻资源路径，再delay-2/16→0返最后成员popup；party重建把图标clock归零。原四完整C函数resource/GPU/printing leaf noop、normal/egg/0..2 busy共213行step/substates/BeginFade/Done与实际SummarySetup一致，不冒充ARM/资源IO/OAM。实际CPU资源已常驻用busy=false。新增4回归：213C行、正常51/弱50/状态弱/egg无cry四流输入锁/33或36setup/cry在inactive后/不吃按钮/返回clock0；party BG4/OBJ0独立pixel；实际popup遮status及黑/白fade BGowner。最终mask显式按绘制顺序清每box后绘BG与最后窗口覆盖处OBJ，不按RGB判断；非fade绘制party8专项pass/1ignored。原非黑同RGB猜测夹具失败保留，不声称旧显示已有错色；parse/导入/egg无可用bench夹具修正保留，主动停自身test exit-15两次保留不当pass；初版2741/0/11/253.84s及native成功归档before-exact-foreground-mask。最终2742 passed/0 failed/11 ignored，247.93s，Linux/Web实际exit0，初末/当前源码hash一致。最终同一Linux二进制真实Route12私有原v57统计合法moves，Summary开关真实fade/黑屏、RATICATE首次normal cry id19 pan0 startedTrue frame1795，查看/返回popup/明确send/win/overworld保存Charizard0/Oddish27/Raticate64，源存档SHA未变/native exit0。五shared合成transition、五最终nativefade/load与returnpopup目视，20最终native PNG与修前已阅字节一致、return因clock改动已核验；非ROM/宿主OSGPU截图，事件派发不当扬声器听觉证明。ARM资源时序/global palette toggle、成员切换cry与portrait bounce、退出仍播放时StopCryAndClearCrySongs、refusal printer确认/完整换入及剧情活动平台仍待推进，完整复刻未完成。证据assets/recreation-double-summary-transition/acceptance.json与firered/docs/regression-double-summary-transition.md。未提交/合并/部署。


## SUMMARY退出的最新鸣叫立即停止与模板清空（2026-10-13）

原Task_DestroyResourcesOnExit fade inactive后IsCryPlayingOrClearCrySongs，primary playing才StopCryAndClearCrySongs；Stop只m4aMPlayStop(gMPlay_PokemonCry)，TrackStop立即清关联channel status/track，脱离track的release尾音不在链中；clear模板是独立操作。新增typed条件poll-stop-clear/无条件stop-clear，SfxBus按latest primary endpoint选StopCryAndClearSongs或ClearCrySongs，volume0控制日志started标primary活跃，不当新PlaySE；保留BGM/SE/duck任务，原destroy callback才发一次。共享CPAL/Web Mixer立即删latest linked voices、保留同player脱离尾音/另一player/BGM/SE，双templates仍next SoundMain清不冒充StopAll，duck由原任务恢复。cry14专项通过（conditional active/自然结束/idle、unconditionalidle、不误音乐/SE/duck、32000/44100/48000双player/脱离Roar1尾音/清时机、真实退出callback）；原sound.c两完整函数host C leaf桩4原调用次数作参考，未称全部ARM通道差分。最终2744 passed/0 failed/11 ignored，278.96s，Linux/Web exit0、初末/当前sourcehash稳定。最终Linux同一二进制真实Route12私有v57原统计合法moves，0HP喷火龙weak Summary立退→destroy frame1801 startedTrue；浏览RATICATE后退→frame1993 startedFalse只clear，均control volume0；return popup截图核验，训练家win/overworld保存Charizard0/Oddish28/Raticate64，源存档SHA未变/native exit0。PCM共享Mixer试验不冒充扬声器听觉或ROM/ARM证明。无条件接口供后续member-switch case0，完整成员切换/新cry/portrait bounce、ARM资源/refusal打印与完整剧情活动平台仍待推进，完整复刻未完成。证据assets/recreation-summary-cry-stop/acceptance.json与firered/docs/regression-summary-cry-stop.md。未提交/合并/部署。


## SUMMARY 成员切换回调与新鸣叫（2026-10-14）

双打强制换人 SUMMARY 上下浏览改为逐回调切换：接受输入同帧无条件 StopCryAndClearCrySongs，随后销毁画像、读取成员、清窗口、复制新文字，case11 重建画像并发 normal/weak cry（蛋静音），完成后恢复输入；不额外发 SE_SELECT。原任务完整 C 函数以叶函数桩运行，正常/蛋及0–2次link busy共84行与Rust步骤/事件比较；控制器专项覆盖输入锁、弱cry、egg静音及四阶段截图。全量2746 passed/0 failed/11 ignored，247.18s；Linux/Web实际exit0，初末与当前源码hash一致。最终同一Linux二进制用私有v57存档实际Route12双打，强制换人浏览RATICATE→PIDGEY→RATICATE，两个stop控制及两个normal/pan0新cry、无SE_SELECT；五张native成员切换图已目视，继续换人、训练家获胜、返回overworld并保存，源存档SHA不变/native exit0。证据assets/recreation-summary-member-switch/acceptance.json与firered/docs/regression-summary-member-switch.md。中间窗口背景/调色板为现有渲染组合，尚无独立原ROM VRAM对照；画像动作与ARM资源调度仍待完善，完整复刻未完成。本轮收尾至此，未提交/合并/部署。


## SUMMARY 成员切换的窗口上传时机修正（2026-10-14）

复查原 bg/text_printer 发现上一版 case3 清 WRAM 后直接显示空窗口不正确，产生洋红标题条；原正文使用 TEXT_SKIP_DRAW，case10 前仍旧窗口。现改为保留旧内容，case9 先显示新标题/controls及普通成员等级昵称（性别速度0上传整窗），case10 才更新正文。蛋 case9 不上传昵称；原函数参数str未用，最终该栏为空，删除错误No data字样。新增真实framebuffer断言覆盖提交前稳定、header先换/body仍旧、提交后新正文及egg空栏；原完整函数和hash留档。专项13 passed，全量2747 passed/0 failed/11 ignored，Linux/Web实际exit0，初末和当前源码hash一致。Linux同一二进制真实Route12私有v57双打，RATICATE→PIDGEY→RATICATE两次切换，旧文字与清WRAM后截图逐字节一致；六张native成员帧目视确认无空白洋红条、新昵称先于正文、随后画像重建及原鸣叫断言通过；继续换人、训练家win、返回overworld保存成功，源存档SHA未变/native exit0。首次新增断言坐标类型编译失败保留targeted.log，不计为通过。证据assets/recreation-summary-member-vram/acceptance.json与firered/docs/regression-summary-member-vram.md。正常及时DMA路径窗口边界已修，闪光BG palette提前变化、蛋页签、真实ARM/DMA积压与画像动作仍待完善，完整复刻未完成。未提交/合并/部署。


## SUMMARY 蛋专用背景、页签与完整孵化提示（2026-10-14）

此前蛋沿用普通Info背景/多页页签，缺少右窗名称，提示从x167开始裁切。现引入原PageEgg完整1280字节tilemap（与SHA1 41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc原ROM 0x08E9BBCC解压逐字节相等），按原345+[17,48,2,2,2,2]/[33,64,2,2,2,2]重建单页页签，转换器补齐两个输出且临时运行完整extract_summary复现一致。蛋右窗显示NAME/STATE及(167,35)名称，提示移至原(127,61)/行距14，四档≤5/10/40/>40完整；英文RenderText实际只按glyph width前进，保留有效字距0。切换case9新控件/旧背景页签，case10随正文提交蛋背景页签；左上昵称最终空白。14项Summary专项通过，全量2748 passed/0 failed/11 ignored，data专项/Linux/Web/native实际exit0、源码初末当前hash与原生binary一致。四档最终preview、原生egg header/commit/ready/Right忽略画面已目视；私有Route12双打以第五bench HORSEA标为egg的QA夹具验证普通→蛋→普通、蛋静音/不能翻页、四次stop及三次normal cry、无SE_SELECT，返回换人/赢训练家/overworld保存成功，源存档SHA未变。该私有fixture只证明UI，不声称育种流程验证。最初页签断言比较被控件覆盖两列失败保留；曾按字体template误加1字距导致预览clip，原Latin渲染分支核对后纠正，自身中断的旧全量test终态-15/监督241留before-latin-spacing，不计pass。证据assets/recreation-summary-egg-page/acceptance.json及firered/docs/regression-summary-egg-page.md。特殊/交易/活动来源memo、坏蛋、画像动作、闪光BG palette及ARM/DMA仍待完善，完整复刻未完成。未提交/合并/部署。


## SUMMARY 蛋来源说明与领取元数据（2026-10-14）

蛋memo从固定DAY-CARE改按原版本/位置/fateful/owner判定选择五种原文本。owner仅ID低16+忽略ext控制码的名字，OT getter7字节；data原字节比较对原memo/owner/字符串完整函数host C的4368行逐项一致。界面将当前英文命名字符编码为7字节；外部raw-name导入/真实link未实现，不据host桩冒充ARM/解密。Mon新增默认met_game4/可选met_location/显式bad marker，旧特殊可读标签可兼容，缺失OT不臆补，JSON不推断GBA checksum。场外传实际玩家名/id，双打冻结玩家id并接入两入口。脚本赠蛋保存0xFD；DAYCARE交付补当前OT/原地点/版本且metlevel0，孵化原始地点随可读地点更新。现有Game领取/赠蛋/孵化回归增加字段与正确memo断言。最终data509 passed/0 failed/0 ignored，app2749 passed/0 failed/11 ignored，Linux/Web/Route12 native driver均实际exit0、初末当前源码hash与运行binary一致。五shared原文案图及双打private SPECIAL EGG同OT→traveling-man图已目视，切换/静音/换人/赢训练家/overworld保存新字段成功，源存档SHA未变。额外三个场外private HORSEA egg变体从START/POKEMON/party4/SUMMARY实际显示traveling-man、nice-place、trade，30空闲帧像素稳定，保存metadata不变；field driver exit0，各game进程验收后Game.close主动SIGTERM实际-15并reaped，未伪称app自然exit0。两次误用双打RIGHT布局的field导航失败与初次字段patch/data编译失败日志均保留。场外探针另确证egg进入Summary仍发底层HORSEA normal cry，已列下一项缺口，未将来源验收扩大为整体Summary完成。证据assets/recreation-summary-egg-origin/acceptance.json及firered/docs/regression-summary-egg-origin.md。外部名称编码/link/BadEgg完整行为/画像/ARM资源及完整复刻仍待推进。未提交/合并/部署。

## 场外 SUMMARY 蛋静音与原整数血条鸣叫规则（2026-10-14）

场外确认SUMMARY原先让egg发底层HORSEA cry；共享summary_mode现过滤egg及显式bad marker，接入场外、双打setup/member与进化选招。ShouldPlayNormalMonCry原以48像素整数血条fraction>24为普通，修正旧hp*2比较：51/100、52/100弱，53/100普通；92/180、93/180弱，94/180普通，FULL优先。主状态adapter排除Some(None)、Sleep(0)及挥发Confusion；放球同步使用。另原文确认野生滑入和孵化直接PlayCry_Normal，保持这些入口无条件Normal。原完整HP/cry函数host C14210行与fixture逐项一致；data511 passed/0 failed/0 ignored（3.65s），app2749 passed/0 failed/11 ignored（248.45s，监督282.52s），Linux/Web实际exit0，47个源码/素材/夹具初末当前hash一致。七个Linux同一二进制场外私有存档实测：egg/bad-egg均0cry，hp92与Poison各1weak，hp94/Some(None)/Confusion3各1normal CHARIZARD/pan0；七张INFO framebuffer已目视、30空闲帧图逐字节稳定，返回overworld/保存元数据保留、原存档SHA9561…aa120未变。实际driver exit0（61.62s），各game清理主动SIGTERM实际-15并reaped，不当自然exit0。声音证据为SFX派发，非扬声器听感/ROM ARM；INFO画面不单独证明HP状态。场外仍确认frame275发cry，原setup/fade/PLAYCRY输入门/成员切换/退出清理待做；bad fixture仍名EGG，未认证BadEgg名称画像/checksum全流程，typed status不承载任意原始位组合/toxic-counter-only。本小部分已收尾，完整复刻继续活动。证据assets/recreation-field-summary-cry/acceptance.json与firered/docs/regression-field-summary-cry.md。未提交/合并/部署。

## 场外 SUMMARY 完整进入、成员浏览与返回回调（2026-10-14）

场外SUMMARY由确认即切页/cry改为party -2 fade→独立Show→SummarySetup→Run/PLAYCRY，inactive发cry后整callbackreturn；次callback才输入。上下按真实party不循环，Info含蛋其余页跳蛋，同输入帧Stop/new priority0 member task，按header/body/画像提交顺序重建和cry、Done前锁输入。Info A有SE退出，B无SE，START忽略；MovesInfo B先drop拾取、再退Moves，保留独立select/forget/进化。退出fade/link空等/inactive条件stop-clear→独立Return/PartyLoad→首PartyUpdate无SE创建最后成员popup→inactive同callbackhandler，subcursor0与新iconage；Game外SELECT仅menuNone注册道具/OSD。原完整控制函数host C271行，直接比Case0及normal/egg/invalid return Case1–3共180callback，Case4link未移植；初参考noop BlendPalettes漏stage21/Setup12预黑已修原完整函数，错误参考/继承bank试验保留，不当最终pass。五专项通过，data511/0/0、Linux/Web实际exit0；50生产源/素材/夹具hash稳定。四Linux私有v57场外场景、八member切换、122native framebuffer通过，normal/weak选择→cry74callback、egg71且静音；active退出stop startedTrue、其余False只clear，returnslot0/3/3/4/sub0/newage15。driver实际exit0/217.21s，各app主动SIGTERM实际-15/reaped，私有party/bag保存、源SHA9561…aa120未变，binary107287b4…一致；Root/agent九联系图全目视，非ROM/ARM/OSGPU或扬声器证明。第一次全量监督工具143且未取得app终态，确认进程已消失后重验；再跑2753/1仅旧golden缺四debug字段，46root记录只加Info/null/null/null，去新键旧JSON严格相同，独立golden回归过。最终app2754 passed/0 failed/11 ignored（测试267.83s，监督268.14s），data511/0/0（3.38s），Linux/Web实际exit0；50生产路径及test-only golden独立初末/当前hash、运行binary均一致。验收assets/recreation-field-summary-flow/acceptance.json已收尾。证据assets/recreation-field-summary-flow/，详见firered/docs/regression-field-summary-flow.md。蛋动作popup仍多SURF/ITEM，原getter正常蛋（rawタマゴ/JPN也应EGG）与Bad EGG effective/name/LongTime、MovesInfo完整翻页上传、画像/ARM-DMA及完整剧情活动平台仍待做，完整复刻继续活动。未提交/合并/部署。


## 蛋 getter、队伍显示和 SUMMARY 的原作分支（2026-10-14）

本小块完成：原只读昵称getter正常蛋（保留rawタマゴ/Japanese）显示EGG、坏蛋Bad EGG；SUMMARY effective egg使用通用蛋画像/Info/单页，坏蛋固定LongTime+DayCare。raw egg队伍Main/WideNoHP只名字、不画LV/性别/HP；SPECIES_OR_EGG图标两帧及原palette0透明，held/ball/status仍原通用路径。通用HP0→FNT6优先、major状态隐藏LV、None/Sleep0/Confusion保留LV，并修status连续帧误按8列取图。raw egg动作固定SUMMARY/SWITCH/CANCEL，singleton蛋可SWITCH；普通singleton无SWITCH、按move槽顺序及重复fieldmoves/ITEM/MAIL。<=3行菜单clamp、>3循环、A>B>严格单方向；完整原Cancel1复查后B由task+callback两次SE_SELECT，A取消一次。非Info成员仅跳rawEgg，保留bad-only诊断的raw/effective区别，未认证异常Skills旧buffer画面。

完整原getter/view/memo/actions/seek host C五CSV1384行、menu/fullCancel1024行与party左右列34行/原indexedPNG独立参考，最终host编译/执行0；产品直接对照getter48/view144/actions224/seek48/input512样本。新增11app+2data回归，姓名评分师旧TOGEPI display预期改原EGG并验证raw昵称/物种拒绝后不变，仅测试改动。最终app2765 passed/0 failed/11 ignored（214.65s）、data513/0/0（3.41s），11专项及姓名评分师1专项、Linux/Web实际exit0；65所选源码/素材/夹具初末/当前hash一致。

最终Linux同一binary12e224c9…七私有存档原生场景通过：真实gentleman赠TOGEPI及实际产蛋/培育屋领取CHARMANDER保持rawタマゴ/lang1/原OT与来源，父母槽直接fixture但未手供egg；JP正常蛋/bad-only/coherentBad/INFO普通→蛋→坏蛋→普通切换和隐藏属性两pose整帧相等。全部原始party/bag保存不变、源v57 SHA9561…aa120不变；driver实际0/152.32s，各app主动SIGTERM实际-15/reaped。154 native framebuffer／15联系图全目视，最终与前已审快照全部逐字节同图、双方核对继承审查，非ROM/ARM/OSGPU/扬声器证明。

首测试glyph decoder溢出actual101、首次native采样8列错误actual1、补完整Cancel音时主动停full实际-15、旧姓名评分师全量2764/1均已保留历史并重新验收，未冒充通过。证据assets/recreation-egg-getter-view/acceptance.json，详见firered/docs/regression-egg-getter-view.md。当前小块已收尾；raw GBA checksum/import、PKRS数据、异常bad-only非Info/空物种画像、JOY_REPT/原sprite时序、MovesInfo完整上传及更广剧情活动平台仍待推进，完整复刻继续活动。未提交/合并/部署。


## SUMMARY 招式详情、换位与学习／遗忘任务（2026-10-14）

当前小块完成：普通INFO/SKILLS/MOVES按完整原generic任务15callback（含按键帧）翻页，第14帧释放输入，同向排队/方向优先级对原C；FromInfo/BackOut分别按完整case提交，B返回保留当前行、CANCEL重置0。非零move槽扫描、UP/DOWN/A/B优先级与原SE次数；四cursor callbacks共同驱动红框闪烁、蓝框保留换位源行，计数拿起/放下不重置；原move/PP/packed PP Up原子换位，拒绝无效半交换。列表/描述buffer与GFX/VBlank分离，不在按键帧提前显示新招式。

SELECT/FORGET移植完整0–7任务：incoming第五行与Cancel、七种FRLG HM保护/Deleter允许HM、下一callback警告、结果先latch再fade/Destroy/次主callback交还调用者。进化保持external owner自身entry/cry/exit/return，无双fade/早mutation；非首位学习target修正，活跃single/double learn带battle flag/PICK，场外PICK SWITCH，必换双打共用普通详情但禁止swap。恢复原BG3与红/蓝cursor素材、双type chips、power/accuracy `---`、招式名灰色/仅PP着色；页头取原palette，原工具完整Read/Write执行确认整数x*255/31。新的缓存用Box，完整测试揭示的title启动栈溢出已同一默认栈复现101→修后0，不靠增加线程栈。

完整原C控制/调度、额外selection状态与queue、窗口/素材/调色板独立参考实际编译执行0，新增对照包括40960 input、6144合法swap、640cursor phase、952 flow中entry/back spans、128 generic与1200 queue；受控leaf/coverage界限逐项在审计记录，不当ARM/真实VRAM认证。最终专项61 passed/0，app2784 passed/0 failed/11既有ignored（240.84s）、data514/0/0（3.21s）、Linux/Web实际exit0，111所选源/素材/夹具初末当前hash一致。Linux新binary5e133686…七私有v57场景实际通过：field swap/PP/PPUp/重入位置、必换double只读/返回/换人并赢训练家、TM38取消/替换、实际Fuchsia Deleter取消/HM确认删除、实际RareCandy METAPOD9→BUTTERFREE10含取消/Stop NO重入/CONFUSION提交。Battle UI随实际frame按原VBlank一次Random推进，验证无额外UI draw而非错误冻结stream；party/turn/active indices保持。

最终driver实际0/424.994s，7app验收清理主动SIGTERM实际-15/reaped；源save SHA9561…aa120未改，私有fixture显式补旧serde默认met_game4/is_bad_eggfalse/met_locationnull。697 native framebuffer/47联系图全部实际目视；field187与已审历史逐ordinal/label/SHA同图继承，double81/selection327/evo102完整复核，Root另看9原图。截图不冒充原ROM/桌面GPU或扬声器证明。旧等待假设、测试类型错误、header近似色、title栈abort、legacy-save键遗漏及RNG冻结假设均保留真实失败/中断收据并重验；两视觉疑问由原图/完整C排除且保留审查文字纠正。

验收assets/recreation-summary-move-details/acceptance.json，阶段diff与全部收据/审图同目录；详见firered/docs/regression-summary-move-details.md。本小块已收尾，完整复刻仍活动未完成。TM/Maniac前置问答/调用者fade及部分返回加载、SUMMARY状态/标记/Pokerus、BOX/remote/enemy入口、原硬件/声音波形与更广剧情活动平台待后续；不据本轮扩大为整个SUMMARY或游戏完成。未提交/合并/部署。


## 2026-10-14：SUMMARY 状态、标记与 Pokérus 小块完成

原始markings/pokerus u8默认0保存与回读；SUMMARY独立原素材/调色板，HP0→FNT、主状态→activePKRS，普通详情隐藏status/marks而直接SELECT/FORGET在45显示status；cured早退保留114,92。有效蛋仅隐藏status，marks/cured可见；generic缓存、member旧对象至state11、详情进出与OBJfade按源流程。单/双真实EV获hadPKRS×2、Macho再×2与原caps；FRLG感染/传播/过期空stub不加入RSE行为。hatch/evolve保留metadata，Shedinja marks归0/PKRS保留；既有storage信息图读真实marks，新mark编辑器另待补。

最终专项75/0、data521/0、app2798/0/11既有ignored，Linux/Web实际0。新binary94d59aae…9私有save场景driver0/562.65s，9app主动SIGTERM实际-15/reaped；源9561…aa120未改。780PNG/53contacts全部fresh目视，40稳定帧10920原RGBAopaque像素一致。原C33完整body/hash、34304status/9216visibility、真正零初态2289flow执行0；组合status不是当前Mon支持主张。

保留两次真实失败：旧host HANDLEINPUT2污染入口，旧2274flow冻结为diagnostic，新corrected-normal-init重跑；debug schema缺旧golden字段，核217追踪旧state相等，仅sight补685新值/历史fb不变，smoke字节相同。更新只属cfg(test)，final重建binary与native同SHA；旧guard夹具差异明列，最终production136/fulltest158初末当前稳定。验收assets/recreation-summary-indicators/acceptance.json，详见regression-summary-indicators.md。小块已收尾，完整复刻仍活动未完成；BOX/remote/enemy/link、PC新marks编辑器、原status u32/加密副作用、Enigma效果、portrait跳动/实际波形硬件及广剧情平台仍待后续。未提交/合并/部署。


## 2026-10-14：PC MARK 编辑小块完成

普通 WITHDRAW／DEPOSIT／MOVE 从真实动作菜单进入 MARK；原作四图形及 OK／CANCEL、首回调不读键、方向／A／B 优先级、组合音效请求、取消保留完整原始字节、确认低四位和同帧左栏刷新通过原 C 对照。物理箱位固定 30 格，抓取／交换／放置保持唯一 party／box／held owner；旧存档迁移及非法映射拒读接入。原作窗口与独立素材、手部姿态、6／12 回调光标、队伍压紧及普通存取路由接通；不据此认证整套 PC。

专项38／0、data527／0、app2831／0／11既有ignored，Linux／Web wasm32实际0，567检查路径初末当前一致。同一binary851ca011…九私有v57场景覆盖取消、提交、组合键、稀疏箱位、手持、交换、取出和存入，保存后完整进程重启，完整party／bag／14箱payload与physical map严格相等。driver实际0／273.15s，18app主动SIGTERM实际-15／reaped，源SHA9561…aa120未改。1461PNG／65contacts全部实际目视，九原尺寸MARK另查；118Mark(1)捕获813336原参考opaque RGBA像素一致。截图、受控C与请求音效不冒充原ROM／ARM／OSGPU／扬声器证明。

第一次专项旧测试和错误窗口／字体参考、两次native坐标快照／根菜单fade等待驱动失败均保留，最终同一冻结生产构建重验。原始runtime的pending-visible记录不改写，由独立审图及assets/recreation-storage-markings/acceptance.json收口；详见regression-storage-markings.md。本小块完成，完整复刻仍活动未完成；群组MOVE／MOVE ITEMS、wallpaper／box-scroll、SHIFT轨迹、release仿射／逐批SURF-DIVE、ChooseBox入口时钟、PC Summary／命名重载及原硬件待后续。首张field reload朝向动画与保存方向不同单列后续加载审计。未提交／合并／部署。


## 2026-10-14：PC SHIFT 与 ChooseBox 小块完成

SHIFT按原正弦轨迹／整数除法与层级渲染，timer16先交换精灵、下一回调才提交完整Mon；Show／Hide最终光标提交修正手持优先级。ChooseBox七精灵独立时钟、B>A>LEFT>RIGHT、满箱确认／取消／成功清理、同会话成功箱号记忆接通；完整新进入PC归零，SUMMARY／命名重开gate保留。DEPOSIT操作owner先提交、左栏缓存到队伍压紧完成再刷新，展示快照不参与保存。JUMP／左右切箱接原滚动控制时钟，完整滑动绘制及持久BG2偏移另待做。

最终专项46／0、整层1／0（240回调RGBA）、data527／0、app2840／0／11既有ignored，Linux／Web check及实际Web bundle构建exit0；测试844／构建765所选guard初末当前一致。六个Linux私有v57场景严格保存与完整进程重启，通过结果由首轮前4＋重试2组成：原父驱动1及第五驱动假设失败保留，重试父驱动0／60.50s，未伪称一次全6驱动0。12个成功case app主动SIGTERM实际-15／reaped，源9561…aa120及上轮MARK证据未改。1202PNG／53contacts全部目视，17关键原图另查；57SHIFT捕获42257个原actor RGBA像素一致。

浏览器真实键盘DEPOSIT→STORE→BOX1→BOX2→取消，最终Node0／59.447s、11视觉门、15图全审、0页面／控制台错误，最终60 FPS；私有localStorage保存不变。两轮Web开场／动画ROI驱动错误与两轮独立render参考错误、早期选箱记忆范围错误均保留。仅关闭自建8082服务，未部署。

验收assets/recreation-storage-motion/acceptance.json，详见regression-storage-motion.md。本小块完成，完整复刻仍活动未完成；箱体壁纸／图标／标题／箭头滑动、持久BG2、WALLPAPER、群组MOVE／MOVE ITEMS、RELEASE和完整PC SUMMARY／命名加载待后续。受控C／实际软件framebuffer／SFX派发不扩大为ROM ARM／硬件／声音波形认证。未提交／合并／切换分支。


## 2026-10-14：PC 滚箱与 WALLPAPER 小块完成

逐列图标／标题／箭头及壁纸按完整原回调滚动，真实 incoming 计数完成后才提交箱号；持久 u16 BG2 与双地图／图块／调色板区接通，主路径读取实际保存壁纸。WALLPAPER 四组16选择、原 COPY_1 窗口／组合键／取消、先提交壁纸字节再任务独占 fade→load→fade 实现；PC CB2 不重复推进 PaletteFade。修正 fresh 手形首次动画早一帧与旧 BG3 近似颜色。

最终专项54／0、data527／0、app2848／0／11既有ignored，Linux／wasm32／本地Web bundle实际0；2995所选输入初末当前一致。完整原C滚动81函数620场景／37395callback，owner217转换／12540行，整层2175callback／83520000像素和原调色板2506752 RGB转换通过。独立整层范围为BG3／BG2／BG1遮挡和所有滚动OBJ，Display／window／wave／CloseFlash后绘制不扩大认证。

Linux四私有v57场景父驱动0／473.510s，2574PNG／109contacts全目视，完整party／bag／14物理箱保存及全进程重启严格相等，八app主动SIGTERM实际-15／reaped，源9561…aa120及旧阶段证据不变。网页第五父监督0／200.390s，177图／122视觉门／239keys，错误0、FPS31–60／最终60；真实SAVE／重载后BOX8显示保存SIMPLE，payload仅当前箱wallpaper15变化。八网页contacts全目视；静态门仅排除原index0对应动态BG3，非容差比较。

上述存档核对仅覆盖party／bag／14物理箱Mon、箱名和壁纸payload；当前选中箱号的保存恢复未认证。网页重载先进入BOX1，再实际JUMP至BOX8核对SIMPLE，不扩大为完整原作Storage存档一致。

原参考／依赖／数量假设／首次像素失败、被主动中断的初专项及旧近似颜色断言，和四次Web驱动传输／缓存／动态ROI／参考选择错误，均保留真实失败历史。首次中断子进程-15／Cargo101不当通过；最终当前专项／全量重验包含整层。受控DMA与RGB／软件framebuffer／SFX请求不冒充ARM／真实GPU／声音波形。详见regression-storage-scroll.md及assets/recreation-storage-scroll/acceptance.json。本小块已收尾，完整复刻仍未完成；群组MOVE／MOVE ITEMS／RELEASE／完整PC SUMMARY与命名重载及广剧情平台继续待做。既有场外重启logical up但人物sprite down再次实图确认，单列后续。未提交／合并／切换分支／发布；仅关闭自建8082。
