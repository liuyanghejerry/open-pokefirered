# 火红回归测试

在 `firered/` 运行下列命令。输出目录使用仓库根目录下的 `tmp/`。实玩和原版比对使用存档副本，静音运行。内容与实玩驱动需要新的输出目录。[调试协议](DEBUG_PROTOCOL.md) · [关都与七岛用例](playthrough-cases/README.md)

```bash
mkdir -p ../tmp
export SDL_AUDIODRIVER=dummy
export TMPDIR="$(cd ../tmp && pwd)"
work=$(mktemp -d "$TMPDIR/firered-regression.XXXXXXXX")
cargo build --locked --release -p firered-app --features debug-server
python3 -B tools/check_architecture.py
python3 -B scripts/bdd.py
python3 -B scripts/pokecenter_regression.py --list
python3 -B scripts/pokecenter_regression.py --artifacts "$work/pokecenter"
python3 -B scripts/pokemart_regression.py --list
python3 -B scripts/pokemart_regression.py --artifacts "$work/pokemart"
python3 -B scripts/item_use_regression.py --list
python3 -B scripts/item_use_regression.py --artifacts "$work/item_use"
python3 -B scripts/move_effects_regression.py --list
python3 -B scripts/move_effects_regression.py --artifacts "$work/move_effects"
python3 -B scripts/ability_effects_regression.py --list
python3 -B scripts/ability_effects_regression.py --artifacts "$work/ability_effects"
python3 -B scripts/pc_storage_regression.py --list
python3 -B scripts/pc_storage_regression.py --artifacts "$work/pc_storage"
python3 -B scripts/game_corner_regression.py --list
python3 -B scripts/game_corner_regression.py --artifacts "$work/game_corner"
python3 -B scripts/safari_zone_regression.py --list
python3 -B scripts/safari_zone_regression.py --artifacts "$work/safari_zone"
python3 -B scripts/field_moves_regression.py --list
python3 -B scripts/field_moves_regression.py --artifacts "$work/field_moves"
python3 -B scripts/daycare_regression.py --list
python3 -B scripts/daycare_regression.py --artifacts "$work/daycare"
python3 -B scripts/evolution_learn_regression.py --list
python3 -B scripts/evolution_learn_regression.py --artifacts "$work/evolution_learn"
python3 -B scripts/trades_obedience_regression.py --list
python3 -B scripts/trades_obedience_regression.py --artifacts "$work/trades_obedience"
python3 -B scripts/double_battle_regression.py --list
python3 -B scripts/double_battle_regression.py --artifacts "$work/double_battle"
python3 -B scripts/trainer_tower_regression.py --list
python3 -B scripts/trainer_tower_regression.py --artifacts "$work/trainer_tower"
python3 -B scripts/fishing_capture_whiteout_regression.py --list
python3 -B scripts/fishing_capture_whiteout_regression.py --artifacts "$work/fishing_capture_whiteout"
python3 -B scripts/frlg_systems_regression.py --list
python3 -B scripts/frlg_systems_regression.py --artifacts "$work/frlg_systems"
python3 -B scripts/ui_cards_options_regression.py --list
python3 -B scripts/ui_cards_options_regression.py --artifacts "$work/ui_cards_options"
python3 -B scripts/boot_intro_regression.py --list
python3 -B scripts/boot_intro_regression.py --artifacts "$work/boot_intro"
python3 -B scripts/female_player_regression.py --list
python3 -B scripts/female_player_regression.py --artifacts "$work/female_player"
python3 -B scripts/mystery_ereader_berry_regression.py --list
python3 -B scripts/mystery_ereader_berry_regression.py --artifacts "$work/mystery_ereader_berry"
python3 -B scripts/dungeon_puzzles_poison_regression.py --list
python3 -B scripts/dungeon_puzzles_poison_regression.py --artifacts "$work/dungeon_puzzles_poison"
python3 -B scripts/sevii_islands_regression.py --list
python3 -B scripts/sevii_islands_regression.py --artifacts "$work/sevii_islands"
python3 -B scripts/battle_economy_sight_regression.py --list
python3 -B scripts/battle_economy_sight_regression.py --artifacts "$work/battle_economy_sight"
python3 -B scripts/help_system_regression.py --list
python3 -B scripts/help_system_regression.py --artifacts "$work/help_system"
python3 -B scripts/npc_records_stickers_regression.py --list
python3 -B scripts/npc_records_stickers_regression.py --artifacts "$work/npc_records_stickers"
python3 -B scripts/quest_log_previews_regression.py --list
python3 -B scripts/quest_log_previews_regression.py --artifacts "$work/quest_log_previews"
python3 -B scripts/mail_easychat_markings_regression.py --list
python3 -B scripts/mail_easychat_markings_regression.py --artifacts "$work/mail_easychat_markings"
python3 -B scripts/gifts_statics_shiny_regression.py --list
python3 -B scripts/gifts_statics_shiny_regression.py --artifacts "$work/gifts_statics_shiny"
python3 -B scripts/battle_tutorials_ai_flows_regression.py --list
python3 -B scripts/battle_tutorials_ai_flows_regression.py --artifacts "$work/battle_tutorials_ai_flows"
python3 -B scripts/pokedex_deep_regression.py --list
python3 -B scripts/pokedex_deep_regression.py --artifacts "$work/pokedex_deep"
python3 -B scripts/bag_containers_regression.py --list
python3 -B scripts/bag_containers_regression.py --artifacts "$work/bag_containers"
python3 -B scripts/hof_credits_diploma_save_regression.py --list
python3 -B scripts/hof_credits_diploma_save_regression.py --artifacts "$work/hof_credits_diploma_save"
python3 -B scripts/field_cutscenes_weather_bgm_regression.py --list
python3 -B scripts/field_cutscenes_weather_bgm_regression.py --artifacts "$work/field_cutscenes_weather_bgm"
python3 -B scripts/cable_club_link_gates_regression.py --list
python3 -B scripts/cable_club_link_gates_regression.py --artifacts "$work/cable_club_link_gates"
python3 -B scripts/link_wireless_multiplayer_regression.py --list
python3 -B scripts/link_wireless_multiplayer_regression.py --artifacts "$work/link_wireless_multiplayer"
python3 -B scripts/genetics_natures_friendship_memo_regression.py --list
python3 -B scripts/genetics_natures_friendship_memo_regression.py --artifacts "$work/genetics_natures_friendship_memo"
python3 -B scripts/hidden_items_badges_rivals_regression.py --list
python3 -B scripts/hidden_items_badges_rivals_regression.py --artifacts "$work/hidden_items_badges_rivals"
python3 -B scripts/cross_version_link_union_regression.py --list
python3 -B scripts/cross_version_link_union_regression.py --artifacts "$work/cross_version_link_union"
python3 -B scripts/battle_extreme_timing_ko_regression.py --list
python3 -B scripts/battle_extreme_timing_ko_regression.py --artifacts "$work/battle_extreme_timing_ko"
python3 -B scripts/gba_sav_interop_regression.py --list
python3 -B scripts/gba_sav_interop_regression.py --artifacts "$work/gba_sav_interop"
cargo test --locked --release -p firered-mobile -- --test-threads=1
cargo test --locked --release -p firered-mobile --features click-navigation -- --test-threads=1
python3 -B scripts/web_runtime_regression.py
python3 -B scripts/scenarios.py --list
python3 -B scripts/scenarios.py --artifacts "$work/scenarios"
python3 -B scripts/content_regression.py --list
python3 -B scripts/content_regression.py --output "$work/content"
python3 -B scripts/playthrough_parallel.py --jobs 8 --plan scripts/playthrough-plan.json --output "$work/playthrough"
```

| 验证内容 | 入口与判定 |
| --- | --- |
| 游戏、数据、移动端与网页运行时 | `RUST_MIN_STACK=33554432 cargo test --locked --release -p firered-app --lib --features debug-server,studio-preview`、`cargo test --locked --release -p firered-data --lib --features studio-preview`（存在原版 ROM 时附加 `FIRERED_TEST_ROM="../assets/Pokemon - Fire Red.GBA" cargo test -p firered-data --lib -- --ignored --exact field_tileset_palettes::tests::all_native_tileset_palette_words_match_original_c_bound_rom_tables`）、`cargo test --locked --release -p firered-mobile`（默认与 `--features click-navigation` 双配置 C ABI 端到端回归）及 `python3 -B scripts/web_runtime_regression.py`（真实 `wasm32` 编译 + 无头静音 Chromium `w01`–`w06` 端到端回归）。 |
| 原生 GBA 存档互通 | `firered-app --import-sav <IN.sav>` / `--export-sav <OUT.sav>`（及 `--save *.sav/*.srm` 自动识别）支持 128 KiB BPRE v1.0 Flash SRAM 双槽轮换扇区与 JSON 存档双向无损转换；`scripts/gba_sav_interop_regression.py`（`gsav01`–`gsav10`）端到端验证双槽坏块回退、加密钱包背包、14 箱 PC 盒、殿堂扇区及与无头 mGBA 原版火红 ROM 的实机双向存档互读。 |
| 三层实玩回归（场景 / BDD / 里程碑） | 1. **场景套件**（`scripts/scenarios.py` + `scripts/sidequests.py` + `scripts/save_builder.py`）：`s01`–`s11` 覆盖背包、队伍、野生逃跑/击败/捕捉、全灭回点、START 存档冷重启、菜单与强制换人；`s12`–`s15` 覆盖关都与七岛可选支线；`s16`–`s20` 覆盖二周目（超梦与闪电鸟、三圣兽游走、阿斯卡纳之钥与未知图腾、诞生之岛与肚脐岩、四天王+冠军二周目重战及二次殿堂 CONTINUE）；`s21`–`s60` 串接四十大独立专题矩阵（含单机深潜、跨版联机与原生 GBA `.sav` 实机互读，共 408 条专题 E2E 用例）。<br>2. **四十大独立专题套件（共 408 条 E2E 用例）**：`scripts/pokecenter_regression.py`（`pc01`–`pc10`）、`scripts/pokemart_regression.py`（`pm01`–`pm10`）、`scripts/item_use_regression.py`（`iu01`–`iu12`）、`scripts/move_effects_regression.py`（`me01`–`me12`）、`scripts/ability_effects_regression.py`（`ab01`–`ab12`）、`scripts/pc_storage_regression.py`（`ps01`–`ps10`）、`scripts/game_corner_regression.py`（`gc01`–`gc10`）、`scripts/safari_zone_regression.py`（`sz01`–`sz10`）、`scripts/field_moves_regression.py`（`fm01`–`fm12`）、`scripts/daycare_regression.py`（`dc01`–`dc10`）、`scripts/evolution_learn_regression.py`（`el01`–`el10`）、`scripts/trades_obedience_regression.py`（`to01`–`to10`）、`scripts/double_battle_regression.py`（`db01`–`db10`）、`scripts/trainer_tower_regression.py`（`tt01`–`tt10`）、`scripts/fishing_capture_whiteout_regression.py`（`fc01`–`fc10`）、`scripts/frlg_systems_regression.py`（`fs01`–`fs10`）、`scripts/ui_cards_options_regression.py`（`uc01`–`uc10`）、`scripts/boot_intro_regression.py`（`bi01`–`bi10`）、`scripts/female_player_regression.py`（`fp01`–`fp10`）、`scripts/mystery_ereader_berry_regression.py`（`mg01`–`mg10`）、`scripts/dungeon_puzzles_poison_regression.py`（`dp01`–`dp10`）、`scripts/sevii_islands_regression.py`（`sv01`–`sv10`）、`scripts/battle_economy_sight_regression.py`（`be01`–`be10`）、`scripts/help_system_regression.py`（`hs01`–`hs10`）、`scripts/npc_records_stickers_regression.py`（`nr01`–`nr10`）、`scripts/quest_log_previews_regression.py`（`ql01`–`ql10`）、`scripts/mail_easychat_markings_regression.py`（`mm01`–`mm10`）、`scripts/gifts_statics_shiny_regression.py`（`gs01`–`gs10`）、`scripts/battle_tutorials_ai_flows_regression.py`（`bt01`–`bt10`）、`scripts/pokedex_deep_regression.py`（`pd01`–`pd10`）、`scripts/bag_containers_regression.py`（`bc01`–`bc10`）、`scripts/hof_credits_diploma_save_regression.py`（`hd01`–`hd10`）、`scripts/field_cutscenes_weather_bgm_regression.py`（`cw01`–`cw10`）、`scripts/cable_club_link_gates_regression.py`（`cc01`–`cc10`）、`scripts/link_wireless_multiplayer_regression.py`（`lw01`–`lw10`）、`scripts/genetics_natures_friendship_memo_regression.py`（`gn01`–`gn10`）、`scripts/hidden_items_badges_rivals_regression.py`（`hb01`–`hb10`）、`scripts/cross_version_link_union_regression.py`（`cv01`–`cv10`）、`scripts/battle_extreme_timing_ko_regression.py`（`xt01`–`xt10`）、`scripts/gba_sav_interop_regression.py`（`gsav01`–`gsav10`）。<br>3. **BDD 验收**（`scripts/bdd.py` + `scripts/features/*.feature`，46 份规范共 139 个场景）：支持中英文 Gherkin 规范（含全部四十大专题 `.zh.feature`），验证冷开机全链路、女主特异分支、存档构造与原生 `.sav` 互读、四十大单机与联机专题核心契约、菜单、战斗、全灭与二周目门禁。<br>4. **全主线+二周目里程碑**（`scripts/playthrough_frlg.py` / `scripts/playthrough_parallel.py`）：`m01_boot` 至 `m51_league_rematch`，支持 `--list`、`--from`/`--until` 与 `--write-set` 检查点续采。 |
| 内容与实玩 | 内容驱动经 TCP 提交手柄输入，核对画面和游戏状态。用 `--only` 可复跑一个场景，`--calibrate` 故意改变预期以检验断言。连续路线用 `playthrough_frlg.py`，分段重放从检查点清单选择起点。 |
| 场地与战斗画面 | `python3 -B scripts/visual_oracle.py --rom "../assets/Pokemon - Fire Red.GBA" --scenes bedroom,map_banner --output "$work/visual"` 用 mGBA 和原版 ROM 对照 240×160 画面。需要已安装的无头驱动及游戏引用的零售 ROM。对滑动、淡变或音效等待另记录逐帧输入、任务和 VBlank，稳定帧只检验当帧。 |
| 场地动效逐帧 | `scripts/map_name_popup_compare.py` 检查地名牌的位置、窗口和中断，`--raster` 记录原版任务请求时的扫描线、原版混音与读键的扫描线、寄存器实际写入及第 0 条可见扫描线的值。工具独立重放滚动请求，并比对每帧首条扫描线。`scripts/shop_transition_compare.py` 检查五家商店的买卖切页，`--quantity-boundary` 单独检查常青市伤药数量提示的按键时序。两个脚本都接受 `--rom`、`--states` 和 `--output`。 |
| NPC 交换 | `python3 -B scripts/npc_trade_compare.py --rom "../assets/Pokemon - Fire Red.GBA" --output "$work/trades"` 从九位交换员的对话和选宠菜单进入演出，默认对照滑入至淡出的全部画面、阶段、声音启动、确认与队伍写入，并核对返回场地主回调的帧号。`--rom-only` 保存原版录像，`--reference-run` 复用录像，`--confirm-wait 17` 延迟确认。缩短 `--frames` 仅采样开头，完整验收要求覆盖淡出。 |
| 战斗音效声像 | 用 `cargo test --locked --release -p firered-app --lib --features audio-mixer,debug-server panpot_repositions_both_se_players_without_restarting_voices` 检查混音器。已安装 Playwright 和 Chromium 时，运行 `node tools/tests/test_web_audio_browser.cjs` 检查网页的两路音效声像和播放连续性。 |
| WASM 游戏声音 | `make -C crates/firered-web audio-check` 构建并在静音 Chromium 中检查音频块连续性、实际输出、主线程停顿、静音恢复和 44.1 kHz 重采样。复用现有产物时运行 `python3 -B scripts/web_runtime_regression.py --audio-only --skip-build`。[依赖与判定标准](../crates/firered-web/README.md#游戏声音) |
| 战斗招式逐帧 | `python3 -B scripts/move_anim_sweep.py --rom "../assets/Pokemon - Fire Red.GBA" --moves CUT,FURY_CUTTER --align 0 --output "$work/cuts"` 从发动到结束比较整屏。加 `--compare-gates` 并换一个输出目录，可独立核对每帧视觉和声音任务数。`--moves all` 遍历 354 招。`--starting-hp`、`--second-move`、`--starting-status` 和 `--friendship` 可复现不同的生效条件。用 `--moves RETURN,FRUSTRATION --friendship 60` 可复测亲密度 60 的分支。亲密度在选招菜单再次校验。`--setup-move STOCKPILE --setup-wait 3 --starting-hp 15 --moves SPIT_UP,SWALLOW` 测试蓄力后一回合。用 `--held-item POTION --moves TRICK` 核对交换伤药，用 `--held-item ORAN_BERRY --starting-hp 9 --setup-move SPORE --setup-wait 3 --moves RECYCLE` 核对吃掉并找回树果。工具在选招菜单核对道具，再对照准备回合的 PP、HP、状态、蓄力次数及对手出招，并在动画首帧读取双方的持有物。[已测条件和招式](audits/2026-11-22/field-and-move-effects.json) |
| 后备成员、性别和反击 | 在上述逐帧工具使用 `--reserve-move TACKLE --moves BATON_PASS,ASSIST` 加入健康后备成员，用 `--female-starter --moves ATTRACT` 核对雌性小火龙与雄性杰尼龟。使用 `--setup-move TACKLE --setup-wait 11 --menu-wait 3 --moves COUNTER` 可在两端受到相同的 5 HP 撞击后发动反击。工具分别在选招时检查队伍条件，在反击发动时检查上一次来招和双方 HP。用 `--compare-gates` 可另录任务数。[条件与当前结果](audits/2026-11-22/conditional-moves-and-popup.json) |
| 数据与覆盖 | `scripts/verify_script_coverage.py`、`verify_trainers_data.py`、`verify_pokemon_data.py`、`verify_field_moves_table.py` 从数据和固定的原作源码交叉核对。 |
| 常规组合 | `bash scripts/battery.sh --quick --out "$work/battery"` 运行快速组合。去掉 `--quick` 运行常规组合，`--only` 选择阶段。原版画面阶段需要对应的 ROM、参考存档或已采样帧。 |

主线分段的依赖和地图操作见[游玩计划](../scripts/playthrough-plan.json)。逐用例结果见[执行报告](playthrough-cases/audit-2026-11-21.md)，尚需验证的行为见[复刻回归待办](RECREATION_TEST_TODO.md)。
