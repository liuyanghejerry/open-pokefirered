# 复刻回归待办

更新：2026-11-06；当前剩余 **19 项已知失败**。关闭的条目删除，不追加每轮运行日志。
推进顺序见 [当前审计](FIDELITY_AUDIT.md)：全部剧情 → OW 动效 → 战斗招式与效果。

## 当前验证边界

2026-11-05 全量基线从待提交索引导出的独立目录编译，app 测试启用 `studio-preview,debug-server`，
使用 32 MiB 测试线程栈；剩余用例分到三个隔离存档的单线程进程。
完整清单包含 5,072 条注册记录、5,068 个唯一测试名。修正并复测明确过时的
8 项驱动／快照后，最终为 **4,985 通过、71 失败、12 个既有忽略项**。
另外三个自启动子进程用例曾受运行中重建测试程序影响，使用最终程序独立复测均通过，
不列为存档或游戏缺陷。

2026-11-06 定向复测已关闭原有 39 项剧情失败和 13 项剧情依赖的菜单／道具／队伍
失败；清单由 71 项降为 19 项。这是逐项复核后的待办数量，不是新的 app 全量结果。
最新关联回归覆盖 95 项，93 项通过，2 项仍失败：背包进场黑场时序和关闭战斗动画，
分别列入 OW、战斗阶段；没有删除或放宽它们的断言。Linux app bins／Web wasm32
`cargo check --locked` 和架构检查通过，全部验证无音频输出。Python
`test_frlg_*.py` 现为 135 项通过，覆盖战间治疗、实际队伍身份／状态、用药／换人
交接、名人堂／片尾／冷加载、七岛原生提示、全国图鉴续跑、逐球补血及双子岛
有效水流状态与两块排水岩石的联合检查，以及红宝石行程按实际库存补给、保留药品
与现金、资金不足时在商店操作前停止、双打必选换人的原生菜单输入、岸边喷雾
失效提示与冲浪确认的交接，以及蓝宝石战斗准备阶段倒下后的换人交接。
另有 `test_sapphire_scene.py` 的 7 项 Python 测试通过。
另有 19 项场地交互用例通过；七岛原作专项 8 项 Rust 测试通过，包含救援／
满包补领与大木博士升级门槛。本轮双子岛专项 11 项 Rust 测试通过，包含原生／
旧档水流状态、排水岩石与只读观测不改存档或 RNG。Linux release 构建、Linux
app bins／Web wasm32 检查及架构检查通过；未重跑 app 全量。
最新化石原作专项 6 项 Rust 测试通过，覆盖原作列表／确认、离室等待、队伍／
电脑交付、防重复、满仓待领和旧档收据；化石驱动改动仅涉及 Python 和文档。
红宝石入口／拾取专项 `ruby_path_gate_and_pickup` 复测通过；该项使用声明夹具，
不代替普通存档的整条宝石剧情验收。
双打菜单观察／输入 2 项专项通过（`party_input` 筛选共 5 项 Rust 测试通过）；
只读快照沿用原生队伍顺序和候选资格，不推进状态、存档或 RNG。
最新 Linux release 构建与 Web wasm32 检查通过。
静态宝可梦原作专项 7 项 Rust 测试通过，覆盖六种遭遇的前导、捕获、击败、
逃跑／瞬间移动、战败和旧档迁移；使用声明夹具。最新超梦行程仅改 Python
续跑条件、计划和文档，复用已验证程序，未重新构建平台。

已修复的真实问题包括：红宝石事件漏失 `LOCALID_RUBY`，使领取后对象不能正常移除；
黑／白笛切换遇敌旗标后，旧任务被原生背包回调挡住；原生背包返回 START 时使用默认
解锁状态，导致图鉴／宝可梦选项提前出现或狩猎区菜单丢失。对应验证覆盖宝石重返与
防重复领取、笛子 8 帧延时／两段原作提示／道具不消耗／存档后遇敌效果、各解锁组合
及狩猎区的返回行和输入锁。

其余校正使用实际 NPC、按键和当前原生菜单／文字状态，保留分支、奖励、道具消耗
与返回控制检查。交换、邮件、电脑、代币柜台、背包三个口袋及技能机／树果容器均已
复测；七岛宝石、渡船、COUNTER 教学、飞车党和奖励等专项也已通过。七岛战斗使用
声明的 80 级超梦夹具，保留对手原队伍，不能代替正常存档剧情验收。

下列剩余失败尚未全部区分过时测试驱动与真实玩法缺陷。
按入口初分优先级，不能仅凭测试名断言对应剧情未实现。
主线依赖的菜单、道具及队伍流程同步处理；Studio 的独立预览问题不计入火红完成度。

独立复现一项（在 `firered/` 中，将 `完整测试名` 换成下列名称）：

```sh
RUST_MIN_STACK=33554432 cargo test --locked -p firered-app --lib \
  --features studio-preview,debug-server 完整测试名 -- --exact --test-threads=1
```

联盟专项回归使用声明的 100 级超梦队伍夹具，以按键打完四天王和冠军的原作完整队伍，
验证房间开门、名人堂、一次强制存档与通关旗标；未直接改写对手能力或战斗结果。
这验证剧情交接，不代表普通存档全流程通关。
普通检查点的分段续跑另已从 `m28_indigo` 副本打通四天王和冠军，并完成名人堂
强制存档、完整片尾、软复位及新进程冷加载。已验证真新镇 `(6, 8)` 的继续落点、
主角家的复活点、八徽章／名人堂／通关记录保留和联盟重置；实际 Title 的 Continue
也已进入真新镇通关后大木博士对话。未改写队伍、补给、对手或战斗结果。
相关驱动修正包括治疗单位、倒下后的输入交接、读取战斗中的真实身份与状态、
指定复活目标、解毒和返回 FIGHT；默认单次尝试，失败先调查。
普通通关档现已继续通过七岛首访、四名飞车党、迷失森林救援、陨石交付与返回
红莲岛；核对了实际奖励增减、电脑恢复、冷读档和重返防重复。原生 YES/NO／
对话观测及途中战斗 SHIFT 取消已修正，强制换人逻辑复用于两种驱动。
救援回归保留原版 HYPNO；“重返森林”断言现会实际进入森林后检查。
月之石满包时的交付记录、读档后补领及再次重返不重复发奖也已通过专项验证。
`EggHatch` 已核对到实际分发器，修正旧测试的漏登记；白名单检查和原生孵化的
场地消息、载入、提交、返回脚本回归均通过。

## 剧情与脚本（既有失败已关闭；整体验收未完成）

联盟结局和七岛首访／救援／返回关都的普通检查点续跑已通过。全国图鉴捕获巡回
已从红莲岛经发电厂、岩山隧道和狩猎区至双子岛，再返回红莲岛，已捕获种类由 8 增至 60。
一次真实全队战败及扣款保留，已正常回城、补给并继续；双子岛洞口及两条落石链
完成后的 B3F 都有安全检查点；推石、B3F 水道通行至 20 号道路及冷读档已实跑通过。
四种洞穴目标已捕获；化石复活通过实际交付、离室等待、5 级 KABUTO 转存电脑
与再次对话防重复，登记第 60 种。大木博士完整升级已完成并保存，冷加载保留
原作旗标／变量／magic，重返研究所转为场景 9，未重播升级或重现劲敌。
B4F 解谜未在本轮验收，WEEZING 尚未捕获。
大木博士“60 种关都＋通关＋访问一之岛”的拒绝／成功／存读档／重返边界已通过
声明夹具专项；二次狩猎区购票仍待普通存档验证。
红宝石普通存档行程已完成补给、枯叶港渡船、Celio 委托、火箭队口令与两战、
洞窟推石、宝石拾取、返程和交付。三岛通行证与红宝石移除，彩虹通行证为 1，
中心场景 5、灯火山场景 2、七岛地图解锁，尚未初始化游走宝可梦；冷读档与重返
Celio 对话保留结果且不重复发奖。全程无全队战败，未改写物资、队伍或剧情状态。
双打换人驱动已在原连续路线实证：MIK & KIA 战中 ODDISH 倒下，正常换上
RATICATE、完成战斗并到达灯火山。返程岸边的喷雾失效提示现先完整关闭，
再重新规划移动与冲浪，不再误判冲浪被拒绝。两项都是驱动交接修正。
蓝宝石普通存档行程也已完成冰瀑洞窟薄冰／HM07／攀瀑、科拿与偷猎者剧情、
点之穴盲文路线与宝石被盗、仓库机关与战斗、夺回和交付蓝宝石。网络机器启动，
华蓝洞窟解锁，小火龙开局对应的 50 级水君初始化。保留实际倒下、复活、道具
消耗和补给，无全队战败；强化准备改用共享驱动，倒下时交还换人／复活流程。
冷读档保留主要存档内容及水君个体／HP／状态，游走位置按原作继续读档行为移动；
重返中心场景由 6 转为 7，Celio 普通对话不再交付或发奖。
超梦普通路线已从重返后的场景 7 经渡船、关都道路与河道进入华蓝洞窟，实际
回城补给后走完三层梯道，用原有大师球捕获 70 级超梦并送入电脑，图鉴增至
61 种；无全队战败。冷读档保留存档内容，实际离开 B1F 再重返原遭遇位置不
重复触发，同一个体与大师球消耗均保留。驱动接受已完成网络机器的场景 6／7，
分段计划现登记至 `m36_mewtwo`，57 段的连续性与里程碑覆盖检查通过。
下一步验收三圣鸟路线，再继续其余主线、七岛支线和活动剧情。
旧失败清单清空不代表剧情阶段完成。
菜单依赖的 13 项已关闭；
另外两项现已定位到 OW 入场时序和战斗动画，保留在相应阶段处理。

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
- `game::studio_scene_preview::tests::wild_draft_species_held_item_and_outcome_follow_real_battle`

## 测试清单维护

清单中还有四个重复名称；按名称运行均通过。后续整理注册，避免重复统计：

- `game::tests::a_tm_pickup_prints_the_move_name`
- `game::tests::elevator_floor_select_runs_the_roms_script`
- `game::tests::ledge_behaviors_name_their_direction`
- `game::tests::route4_grass_rolls_encounters`
