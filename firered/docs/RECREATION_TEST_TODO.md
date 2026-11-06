# 复刻回归待办

更新：2026-11-07；当前剩余 **19 项已知失败**。关闭的条目删除，不追加每轮运行日志。
推进顺序见 [当前审计](FIDELITY_AUDIT.md)：全部剧情 → OW 动效 → 战斗招式与效果。

## 当前验证边界

最近一次 app 全量基线为 2026-11-05：从待提交索引导出的独立目录编译，启用
`studio-preview,debug-server`，使用 32 MiB 测试线程栈。5,068 个唯一测试名中
4,985 通过、71 失败、12 个既有忽略项；另有 4 条重复注册名称。
2026-11-06 逐项关闭原有 39 项剧情失败和 13 项菜单依赖失败后，剩余 19 项。
相关 95 项回归中 93 项通过，背包入场黑场时序和关闭战斗动画仍失败并保留断言。
这不是新的 app 全量结果；尚未将所有剩余失败区分为旧驱动还是实际游戏缺陷。

从实际标题新开档的复跑另发现并修复早期劲敌获胜漏发奖金：研究所 80、22 号
道路 144。8 项 Rust 专项、162 项 Python 驱动、架构、Linux bins、Web wasm
及静音 release 构建通过；两场普通胜利的入账、SAVE／实际标题 CONTINUE／
再次 SAVE 已通过，22 号道路重过触发格不重播或重复发钱。该修复不改变上述
19 项既有失败，普通分支及继续位置见当前审计。

本次复测 180 项 `test_frlg_*.py` 和 6 项正辉测试通过，共 186 项。其余最近通过的
Python 验证为 11 项蓝宝石场景、26 项捕获、7 项五之岛、8 项 Selphy、7 项孵化、
13 项 Tanoby、20 项训练家之塔及 4 项移动提取测试，加 10 项活动入口／岛屿与标题、
10 项招式服务和 2 项强化联盟队伍观测测试，属于此前分轮验证；架构和既有
86 段／50 里程碑计划检查通过，活动路线尚未登记新里程碑。
训练家之塔状态与移动资源修复后，17 项 Rust 塔专项、14 项 data 移动测试、
Linux release 构建和 Web wasm 检查通过；此前另通过 2 项只读招式／队伍观测和
2 项奖品测试。活动入口此前通过 5 项问卷与 44 项 Mystery Gift 专项，并通过
Linux debug-server／标题宿主 release 与 Web wasm 检查。石英高原飞翔的旧地图名崩溃
已修复：7 项区域地图测试核对全部 20 个原作落点，3 项飞翔回归通过；普通存档
实际飞抵原作位置并进入联盟。Linux bins／Web wasm 检查及静音 release 构建通过，
未重跑 app 全量。再次通关这一轮仅修改标题验证驱动与文档，复用该运行时，
未重新构建或重跑 Rust 全量。
野生携带道具修复另通过 1,430 组原作 C 对照、2 项 data 和 7 项游戏开场测试，
以及相关训练家／教学／脚本野战和取下道具回归；Linux bins、Web wasm 和
静音 release 构建通过。Studio 自定义物种的既有 Reshow 图片加载失败仍保留。
既有 Linux/Web 构建、Rust 专项、声明夹具与普通存档证据分别见
[当前审计第六节](FIDELITY_AUDIT.md#6-当前验证证据与边界)。验证默认无音频输出，
使用存档副本，个人存档和保留主线输入未改写。

独立复现一项（在 `firered/` 中，将 `完整测试名` 换成下列名称）：

```sh
RUST_MIN_STACK=33554432 cargo test --locked -p firered-app --lib \
  --features studio-preview,debug-server 完整测试名 -- --exact --test-threads=1
```

## 剧情与脚本（既有失败已关闭；整体验收未完成）

已从实际标题新开女性角色档，验证介绍／命名／劲敌介绍、初始菜单解锁及冷读档。
新的连续主线从修复后的研究所战后存档推进至华蓝市：包裹／图鉴、Daisy 地图
领取与重复访问、老人教学、森林／尼比引路、小刚／TM39、跑鞋及月见山甲壳
化石已通过。地图、小刚和华蓝市节点的普通 SAVE／实际标题 CONTINUE／再次
SAVE 保留状态；早期三次战败、训练、捕获和消耗保留。尼比补给已按现有钱包
购买，新增 3 项驱动回归和普通商店验证通过。华蓝劲敌战、名人搜寻器领取及
读档后重过触发格防重复已通过，金钱 1496→1784；金珠桥和走路草捕获／练级已
继续完成。小霞两次真实战败后，先完成正辉再正常训练臭臭花，取得第二枚徽章、
TM03 和 2100 元奖金；重复对话及标题冷读档防重复通过。正辉女性 NO 分支、分离、
船票、重返后的四种电脑收藏、图鉴已见和三个节点的 SAVE／标题 CONTINUE 已验证。
出售金珠后的独立完整正辉驱动也通过，未拼接到主线。驱动已修正原作旗标、逃跑
返场、换人／背包输入及金珠桥通关判定。华蓝失窃民居、后院火箭队战、TM28 和
544 元奖金已通过，重返后屋主对话改变且不重复领奖；普通 SAVE／实际标题
CONTINUE／再次 SAVE 保留状态。圣安奴号已完成验票、16 名普通训练家、船内
11 处道具、休息和卡比兽展示、劲敌战、HM01 及离港；重返和三处 SAVE／标题
CONTINUE 通过，保留真实消耗。船内存档续跑和被训练家挡住的箭头出口驱动已修正，
新增 8 项回归。当前从枯叶中心外继续城市支线、居合斩与马志士道馆，尚未完成。
螺旋化石的独立普通选择分支尚未重跑。22 号道路奖金验证仍为独立训练分支。

普通存档已分段续跑通过联盟结局、七岛首访／救援／返关都、全国图鉴升级、化石
复活、红蓝宝石链、超梦与三圣鸟，波克比孵化及未知图腾捕获后已捕获 66 种；双子岛 B4F 初始水流切换
已用未进入该地的独立普通存档验证。两处原作招式教学、一次性旗标、冷加载与
重复对话也已通过。实际流程、资源消耗、失败后补给和存读档边界以当前审计为准。
火焰鸟捕获驱动已覆盖限回合逃跑、束缚拒绝后的安全回合及实际重返；先前失败
调试分支与成功回放的边界见审计。其余本篇／七岛支线及活动剧情的完整矩阵尚未
完成。已补充二之岛商店扩张、纪念之柱献礼、波克比蛋的拒绝／补领、孵化后回访
及迷失洞窟 Selphy 救援。Selphy 委托已通过真实电脑往返、两种实际奖励、同次
访问防重复、249／250 步边界和冷加载；正常装满 42 格后展示皮皮，大珍珠奖励
按原作拒绝并结束委托，腾位及标题冷读档后仍不补发。其他奖励抽样仍待覆盖。
Tanoby Key 已覆盖部分进度冷加载、实际重返重置、七开关实推和原作最终提示；
七座遗迹已验证解锁前无遭遇、解锁后各捕获一只对应字形、再次进入遇敌及正常返城。
`m44` 至 `m46` 的连续回放与冷加载通过，原有电脑个体和槽位不变，七只捕获个体
及真实消耗保留；未使用状态注入完成路线。
训练家之塔四种模式已用普通队伍分段通过八层、领奖及领奖后菜单保存／冷启动；
单打、双打另覆盖途中菜单保存／冷启动。失败分支已验证实际全队倒下、恢复队伍、
返回大厅和重新报名。实跑修复
战后覆盖背包、当前挑战未持久化，以及共享移动后缀漏提取导致双打 NPC 挡路。
修复后从七层存档重打八层并直接走到屋顶。淘汰赛成功续跑超过计时上限，取得
金属膜但未写入新的最佳纪录。混合模式通过实际发电厂 TM25 拾取／教学与商店
补给后，连续完成八层，取得王者之证；纪录板四行和 A／B 关闭已验证。
单打已通过普通路线装满 42 格并完成八层：满包拒奖保留待领奖状态和实际成绩，
正常使用 MAX REPEL 腾位后仅补领一份 UP-GRADE；随后重新报名再通八层，
保留更快的旧纪录且不重复发奖。三个节点的普通 SAVE、标题 CONTINUE、重复
对话和再次保存均通过。首轮真实失败、后续补给及实际资源消耗保留，边界见当前
审计。双打也已完成满包拒奖、正常使用 REPEL 腾位补领，以及失败后实际拾取／
教学打雷再通八层；新成绩更快时更新双打纪录，保留单打纪录和两份既有奖品，
三个节点的 SAVE／标题 CONTINUE／重复对话均通过。淘汰赛、混合模式的重复
完整挑战和满口袋补领尚未逐一实跑。既有满奖励堆叠补领夹具通过，但不等同于
满口袋的普通路线。电梯驱动已修正步行亲密度变化的误判，实际乘坐仍检查完整队伍。
七岛民居无访客资料时的普通对话、封闭入口、箱子提示和标题冷读档已通过；
带有效来访训练家记录的选择／特殊战斗／返场仍待验收。
活动问卷的拒绝／取消／错误／正确口令、两张卡片的标题接收、信使领票、重复对话、
普通 SAVE 与实际标题 CONTINUE 已通过。实跑修复重复收卡／取消替换后保留旧
接收数据、无法重新选择载体的问题。诞生之岛已验证步数超限重置、途中冷读档、
离岛重置与 11 次真实交互；代欧奇希斯 30 级、凤王与洛奇亚各 70 级的原作遭遇、
逃跑与实际重返均通过。两处活动航线和普通返城／治疗／冷加载／再次 SAVE 已通过，
原物资、两票、卡片数据和塔纪录保留，正常行走亲密度与治疗变化保留。
三只活动宝可梦的普通击败、重返和标题冷读档已通过，正确区分飞走与捕获旗标。
凤王／洛奇亚另已完成独立普通捕获分支（分别消耗 23／14 个高级球）、满队入库、
重返、返城、标题 CONTINUE、电脑取出及再次存读档；相遇资料和旧电脑槽位保留。
未领取礼物换卡的两次确认、NO／B 取消及只发放替换后船票也已通过。
狩猎区两次普通购票、提前退出与中间／最后标题冷读档已通过，各扣 500 并发放
30 球／600 步，离场回收余球。
代欧奇希斯捕获已从洛奇亚取出后的普通存档续跑通过：正常取宝可梦塔大蘑菇、
二之岛回忆龙之怒后再访，实际削去 40 HP，用 14 个高级球捕获，捕获数 67→68。
满队入库、重返不再触发、返城、标题 CONTINUE、电脑取出及再次存读档均通过，
个体资料和原电脑槽位保留。此前两条失败分支的 74／92 球消耗仍单独保留。
招式回忆已覆盖对话／队伍／列表／选招取消、实际 Summary 替换、一个大蘑菇收费、
材料不足拒绝和普通 SAVE／CONTINUE。补齐原作野生携带道具后，第二次联盟通关
分支正常取得 TM46、教会小偷，经 38 次派拉斯遭遇收集 18 小／1 大蘑菇，再通过
普通交通前往二之岛，依次完成双材料选小、双材料选大、仅小蘑菇自动收费。
收费结果分别为 16 小／1 大、16 小／0 大、14 小／0 大；学会前取消不收费，
学会后的材料菜单 B 不取消。每次原作收据、普通 SAVE／实际标题 CONTINUE 和
最后的冷读档重复对话均通过，保留实际消耗；本段仍不是代欧奇希斯捕获分支。
满关键道具口袋拒绝／腾位补领的两张卡片声明夹具复跑通过；原作当前范围正常流程
无法装满该口袋，不再列为普通路线待办，种类上界及证据见当前审计。
16 号道路 HM02 领取／重复对话、飞翔取消／实际旅行，浅红市遗忘招式的取消／
确认删除 HM，以及拿过秘密钥匙后的洋馆 TM14／隐藏 Elixir 拾取已通过普通路线。
飞翔教学、遗忘怪力、暴风雪空槽教学后的菜单 SAVE／实际标题 CONTINUE 均通过。
强化联盟已从首轮冠军战败后的实际存档补给再战，通过四天王及冠军完整队伍、
第二次名人堂强制保存、完整片尾、软复位和实际标题 CONTINUE；之后在真新镇
普通 SAVE／标题 CONTINUE 也通过。首次记录／通关时间保留，新队伍记录、
缎带、队伍恢复与联盟重置正确，真实消耗及原电脑、活动卡片、塔记录保留。
本段从回忆龙之怒前的副本展开，不计入代欧奇希斯捕获后的连续进度。
七只未知图腾不代表全部 28 种字形
及抽样分布均已验收。计划登记至 `m50_trainer_tower_mixed` 不代表全部 86 段都已重跑。

剧情依赖的菜单、道具和队伍流程同步处理；旧失败清零不能作为剧情阶段完成
依据。Studio 独立预览问题不计入火红完成度，共享代码影响火红时仍需处理。

## OW 动效与交接（9）

- `game::tests::the_bag_page_fades_in_over_its_own_load`：原生回调下淡变阶梯及输入锁
  已恢复验证；当前全黑画面持续 18 帧，超出旧 ROM 记录对应的 14～17 帧预期。
  需在同场景对照装载、调色板发布和 WIN0 擦除，尚未验收。

- `game::tests::cave_darkness_draws_mask`
- `game::tests::fadescreen_blends_the_whole_screen_and_holds_the_script`
- `game::tests::native_facing_lock_credits_scene_keeps_player_right_during_left_push`
- `game::tests::native_sweet_scent_failure_restores_palette_before_original_script`
- `game::tests::native_sweet_scent_field_effect_uses_the_selected_mon_callback`
- `game::tests::rock_smash_breaks_and_persists`
- `game::tests::surf_water_route_to_seafoam`
- `game::tests::the_signs_l_scroll_paints_the_scrolled_box`

## 战斗交接与动画（3）

- `game::tests::option_menu_adjusts_speed_and_anim`：菜单修改、存读档、文字速度及
  战斗继承 OFF 标志均已通过；实际 SCRATCH 回合仍启动招式动画。现用真实回合
  复现该缺陷，保留失败断言，第三阶段处理。

- `game::tests::faint_auto_switch_and_revive`
- `game::tests::switch_replaces_active_mon`

## Studio 共享路径（单列）（7）

- `game::studio_scene_preview::tests::draft_animation_draws_custom_frames_in_real_battle_and_releases_assets`
- `game::studio_scene_preview::tests::draft_moves_use_owned_stats_animation_and_pp_through_battle_finish`
- `game::studio_scene_preview::tests::initialization_battle_uses_preview_party_and_resumes_after_field_callbacks`
- `game::studio_scene_preview::tests::owned_species_names_and_images_render_in_both_battles_and_party_menus`
- `game::studio_scene_preview::tests::pokemon_payload_creates_owned_party_and_runs_real_battle`
- `game::studio_scene_preview::tests::unsaved_trainer_roster_drives_party_portrait_prize_and_stays_local`
- `game::studio_scene_preview::tests::wild_draft_species_held_item_and_outcome_follow_real_battle`：
  原作 NONE/NONE 初始化清除脚本道具的断言已更新；仍因自定义物种缺少
  Reshow 图片而失败（`native Reshow picture species absent`）。

## 测试清单维护

清单中还有四个重复名称；按名称运行均通过。后续整理注册，避免重复统计：

- `game::tests::a_tm_pickup_prints_the_move_name`
- `game::tests::elevator_floor_select_runs_the_roms_script`
- `game::tests::ledge_behaviors_name_their_direction`
- `game::tests::route4_grass_rolls_encounters`
