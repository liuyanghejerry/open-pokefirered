# 复刻回归待办

更新：2026-11-06；当前剩余 **45 项已知失败**。关闭的条目删除，不追加每轮运行日志。
推进顺序见 [当前审计](FIDELITY_AUDIT.md)：全部剧情 → OW 动效 → 战斗招式与效果。

## 当前验证边界

2026-11-05 全量基线从待提交索引导出的独立目录编译，app 测试启用 `studio-preview,debug-server`，
使用 32 MiB 测试线程栈；剩余用例分到三个隔离存档的单线程进程。
完整清单包含 5,072 条注册记录、5,068 个唯一测试名。修正并复测明确过时的
8 项驱动／快照后，最终为 **4,985 通过、71 失败、12 个既有忽略项**。
另外三个自启动子进程用例曾受运行中重建测试程序影响，使用最终程序独立复测均通过，
不列为存档或游戏缺陷。

2026-11-06 隔离复现原有 39 项剧情失败，按原生打印、输入确认、剧情交接及原作
预期逐项核查，两批定向复测累计关闭 26 项。后一批覆盖当时剩余的 21 项及 6 项
关联回归：修正后 14 项通过、13 项仍失败（含 HM01／HM04 的末轮定向复测）。
其余领域未重跑，已知失败清单由 71 项降为 45 项；这是定向复测后的待办数量，
不是一次新的全量测试结果。Python `test_frlg_*.py` 的 80 项及架构检查通过。

本批补齐博物馆门票／带路／琥珀、华蓝市 TM28、火箭队基地、常青市教学、金珠桥、
精灵笛与 HM01／HM04 的回归。秘传机从 START、背包与学习器盒进入，经过选择队员、
必要的换招确认，再返回场地；HM04 还验证推石及取走后方糖果，未用直接写招式代替。

这些失败已保留原断言，但尚未全部区分过时测试驱动与真实玩法缺陷。
下面按入口初分优先级，不能仅凭测试名断言对应剧情未实现。
主线依赖的菜单、道具及队伍流程同步处理；Studio 的独立预览问题不计入火红完成度。

独立复现一项（在 `firered/` 中，将 `完整测试名` 换成下列名称）：

```sh
RUST_MIN_STACK=33554432 cargo test --locked -p firered-app --lib \
  --features studio-preview,debug-server 完整测试名 -- --exact --test-threads=1
```

联盟回归现使用声明的 100 级超梦队伍夹具，以按键打完四天王和冠军的原作完整队伍，
验证房间开门、名人堂、一次强制存档与通关旗标；未直接改写对手能力或战斗结果。
这验证剧情交接，不代表普通存档全流程通关。
普通检查点续跑已修正强制换人拒绝提示的确认，以及强化道具阶段交接换人界面。
`m28_indigo → m29_game_clear` 再跑未出现原来的强化循环卡死，但旧自动策略耗尽
补给，以 24 次全队战败结束，未完成通关。还需复核队伍／战斗状态观测和正常输入
策略，并验证结局后的继续游戏与冷读档；不据此判定游戏剧情缺失或登记本段通过。
下列 special 白名单测试仍在旧入口报告 `EggHatch` 未识别；需沿实际入口核查，
不能据此撤销已有原生孵化实现的结论。

## 剧情与脚本（13）

- `game::tests::a_harbor_sailor_sails_to_the_port_you_pick`
- `game::tests::diploma_shows_on_complete_kanto_dex`
- `game::tests::every_whitelisted_special_has_an_implementation`
- `game::tests::ruby_path_gate_and_pickup`
- `game::tests::the_coin_commands_guard_and_change_the_purse`
- `game::tests::the_dex_count_and_goto_if_lt_route_the_aides_gift`
- `game::tests::the_game_corner_opens_with_the_fathers_plea`
- `game::tests::the_minigame_attendant_answers_without_a_wireless_adapter`
- `game::tests::the_profile_woman_writes_the_profile_through`
- `game::tests::the_sevii_ferries_reach_six_and_seven_island`
- `game::tests::the_warp_command_moves_the_player_to_the_named_map`
- `game::tests::three_island_bikers_gang`
- `game::tests::warehouse_sapphire_and_move_tutor`

## 剧情依赖的菜单、道具与队伍（15）

- `game::tests::an_in_game_trade_swaps_the_mons_the_table_asks_for`
- `game::tests::bag_context_menu_tosses_and_registers`
- `game::tests::bag_list_and_pocket_fire_their_own_se`
- `game::tests::bag_menu_rows_follow_the_items_own_table`
- `game::tests::bag_menu_uses_items`
- `game::tests::bag_tabs_filter_and_remap`
- `game::tests::mail_read_screen_opens_from_the_bag_and_closes`
- `game::tests::mail_write_screen_writes_the_message`
- `game::tests::native_black_white_flute_bag_use_switches_encounter_flags`
- `game::tests::option_menu_adjusts_speed_and_anim`
- `game::tests::start_menu_return_lifts_black_and_blocks_input_through_redraw_and_fade`
- `game::tests::start_menu_wraps_and_returns_to_the_native_action_row`
- `game::tests::the_bag_page_fades_in_over_its_own_load`
- `game::tests::the_bedroom_pc_flickers_on_and_opens_the_storage`
- `game::tests::the_money_and_coin_boxes_ride_the_script`

## OW 动效与交接（8）

- `game::tests::cave_darkness_draws_mask`
- `game::tests::fadescreen_blends_the_whole_screen_and_holds_the_script`
- `game::tests::native_facing_lock_credits_scene_keeps_player_right_during_left_push`
- `game::tests::native_sweet_scent_failure_restores_palette_before_original_script`
- `game::tests::native_sweet_scent_field_effect_uses_the_selected_mon_callback`
- `game::tests::rock_smash_breaks_and_persists`
- `game::tests::surf_water_route_to_seafoam`
- `game::tests::the_signs_l_scroll_paints_the_scrolled_box`

## 战斗交接（2）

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
