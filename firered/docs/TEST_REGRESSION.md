# 测试回归体系(M356)——对照 open-pokered 的测试手段

模块设计规则统一见 [游戏模块设计](ARCHITECTURE.md)。在 `firered/` 运行
`python3 tools/check_architecture.py` 可独立检查依赖方向、默认输入和兼容入口
大小，不构建游戏、不写回归产物；修改检查器时运行
`python3 -B tools/test_check_architecture.py` 验证故障检出。
同一检查已接入常规电池的 `architecture` 阶段，默认和 `--quick` 都会执行，
也可通过 `--only architecture` 单独运行。

回归日志、截图和重复构建属于临时产物，用完清理；保留维护中的测试/夹具、
必要存档和简短未完成事项。以下历史运行记录不构成长期保留每轮产物的要求。

> 参考 `~/develop/open-pokered` 的三条测试路线(TCP debug server 内容回归 /
> 原版视觉 oracle / 攻略驱动 playtest),把其中与本仓库架构匹配的部分落地到
> 火红重制版。本轮交付:**TCP debug server + 闭环 Python 驱动 + 内容回归
> 套件 + 主线里程碑通关基线**;视觉 oracle 未做(火红侧已有 mGBA 真机
> trace 等价比对,M351-M353,承担同职责)。

## 0. 运行

```bash
# 构建(一次)
cargo build --release --features debug-server -p firered-app

# 内容回归(11 场景,~25s,证据落盘,任一失败退出码 1)
python3 scripts/content_regression.py --list
python3 scripts/content_regression.py --output /tmp/frlg-content
python3 scripts/content_regression.py --only mart-buy-potion-and-insufficient-funds --repeat 3
python3 scripts/content_regression.py --calibrate      # 校准:错误预期必须失败,退出码 1
python3 scripts/content_regression.py --probes         # 已知缺口探针(预期失败)

# 主线里程碑通关:分段并行(按检查点切段,每段一个子进程;M1024/M1025)
# 切点钉在 scripts/playthrough-plan.json(M1050):把它传给 --plan
python3 scripts/playthrough_parallel.py --jobs 8 \
    --plan scripts/playthrough-plan.json --output /tmp/frlg-parallel
python3 scripts/playthrough_parallel.py --plan scripts/playthrough-plan.json --list   # 先看计划(切点+估计)
# 逐段手跑:段 = `--from` 之后的下一个里程碑起,到 `--until`(含)为止;
# `--from`/`--until` 都可以落在**子边界**上(长腿自己的中间点,M1025)
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
    --from m05_dex --until m07_boulder --output /tmp/frlg-segment
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
    --from m10c_grind --until m10_cascade --output /tmp/frlg-gym-only
# 线性跑:权威门(整表 ~36 分钟(M1053 实测 2148.4 s,23 个里程碑);`--until` 可以只跑到一半)
python3 scripts/playthrough_frlg.py --output /tmp/frlg-first-clear
# 重抓检查点集(一次带 --checkpoints 的线性跑,写 scripts/playthrough-checkpoints/:
# 29 个里程碑 + 57 个子边界 = 86 个档 + manifest.json;M1068 把 m27 的农场
# 由一刀切成八刀、m29(通关)进表,并把 m25 的两刀并成"整腿"一刀(34 段))
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
    --output /tmp/frlg-capture
```

## 0.5 常规电池(M860):一条命令跑完全部门控

```bash
bash scripts/battery.sh                                  # 全量,~28 分钟(分段并行 playthrough)
bash scripts/battery.sh --quick                          # 快环,~3 分钟
bash scripts/battery.sh --only oracle,content            # 只跑指定阶段
bash scripts/battery.sh --out /tmp/mine --rom-sav /tmp/m851b/rom.sav
```

`scripts/battery.sh` 是本仓库**唯一的常规电池**(M860 起;M590 时代的
`scripts/battery_m590.sh` 已删——它只覆盖了当时的一半门控,也没有退出码汇总)。
一个阶段一行 `PASS`/`FAIL` + 耗时,最后一张汇总表,**任一阶段失败 exit 1**。

### 0.6 算术越界扫一遍:`FRLG_PROFILE=checked`(M923)

所有 emulator 驱动都跑 `--release`,而 release 下**算术越界是静默的**(回绕)。M922 那条
用户撞到的 panic 就是这一类:debug/`cargo run` 下崩(`attempt to subtract with overflow`),
release 下绕成 255 的系数、每帧 688 px 的错色 —— 而电池当时两条都照不到。

现在 `Cargo.toml` 里有一个 release 形状、带 `overflow-checks` 的档位,驱动经 `FRLG_PROFILE`
切过去:

```bash
FRLG_PROFILE=checked bash scripts/battery.sh --out /tmp/checked    # 整场电池 = 一次算术扫描
FRLG_PROFILE=checked python3 scripts/visual_oracle.py --scenes bedroom --output /tmp/one
```

`scripts/frlg.py` 的 `PROFILE`(默认 `release`)决定 `cargo build --profile …` 与
`target/<profile>/firered-app` 的路径;`move_animation_differential.py` 的审计二进制也跟它。
一次实测(2026-09-24):**整场 21 阶段 40 分 20 秒全绿**,没有第二条越界 —— 也就是说
M922 是当前覆盖面里的孤例。

* **`--quick` 是快环**:跳过几个最慢的(`oracle` ~7 分钟、`playthrough`
  分段并行 ~5 分钟、`playthrough_full` 线性 ~26–29 分钟、`field_move` ~2 分钟、
  `evolution`),改一行代码时跑它。
* **`playthrough_full` 不在默认阶段表里**(`DEFAULT_SKIP`):分段并行的
  `playthrough` 已经把同 19 个里程碑跑一遍(~5.5 分钟 vs ~32 分钟),线性那条是
  想跑就跑的**权威门** —— `bash scripts/battery.sh --only playthrough_full`。
  (默认表 22 个阶段,预计 ~28 分钟。)
* **提交前跑全量**。这条规矩是从 M859 的账上来的:全量 oracle 从 M683 起
  没人整跑过,`field_party` / `field_party_menu` 两个场景红了八个里程碑
  (M848 之后)才被发现,另外三处红也是那一次才浮出来的
  (`docs/regression-m859/notes.md`)。平时的电池只跑子集,红就藏得住。
* 阶段全部**串行**:mGBA 那一侧共用一个 `tools/mgba/visual_script.txt`,两个
  模拟器阶段同时跑会互相覆盖脚本。
* 每个阶段用 `--out` 下**自己的空子目录**(oracle / content / playthrough
  三个驱动器都拒绝非空目录,它们不覆盖旧证据),每个阶段的完整输出落在
  `<out>/<阶段>.log`。
* PASS/FAIL 取的是**阶段自己的退出码**。别写 `python3 … | tail`,那拿到的是
  `tail` 的状态——M859 的电池日志就因此把一次已经死掉的 oracle 记成了
  `oracle exit: 0`。
* `title_compare.py` / `main_menu_compare.py` 里的"只报不门控"档
  (settled / no_save 报表)由脚本自己按各自退出码处理,不需要电池特殊对待。
* `blocking_dependencies.py` 只产报表(`<out>/blocking_dependencies.md`),
  永远算 `REPORT`,不参与 exit code。
* **ROM 侧输入从哪来(M871)**:跑真机的脚本一共要三样 `/tmp` 里的东西——mGBA
  驱动 `/tmp/mgba-headless`、几个 savestate(`/tmp/vo-states` 缓存,或各脚本
  `--state` 的默认路径)、进化阶段的 ROM 逐帧 PNG(`/tmp/m863-rom`)。三样**都能
  自供**:驱动照 `tools/mgba/headless.c` 头注释那条 clang 命令现编
  (`frlg.ensure_mgba()`,编不出来报出完整命令);savestate 由 oracle 那套 setup
  驱动现驱一遍(~30 秒,一次凑齐整套,之后走缓存;`visual_oracle.ensure_rom_state()`);
  进化阶段的探针帧由 `evolution_compare.py --capture` 现抓(电池里默认带这个开关,
  探针的截图窗口让它只写要读的那 ~1900 帧,实测 **27 秒**;不带的默认行为是
  exit 1 + 可照抄的完整命令)。也就是说,清了 `/tmp` 的机器上跑电池应当**全绿**,
  代价是那条一次性的 setup + 一次探针(合计 ~1 分钟)。

阶段清单(也是 `--only` 的合法 id):

| id | 门控 |
|---|---|
| `app_tests` / `data_tests` | `cargo test -p firered-app --lib`(**1655 passed**)/ `-p firered-data --lib`(**326 passed**)(**M1089 到 1655/326**（55.5 s / 2.1 s）：条数不变 —— 本片修的是 `resolve_connection` 的 span 规则（`firered-data/src/events.rs`，对着原作 `GetConnectionAtDirection`/`IsCoordInIncomingConnectingMap` 抄）与新的 `hidden_on_entry`（`game.rs`，与 `revealed_on_entry` 对称的那一半），两处都没有新测；既有 1655/326 全过（连接表那几条旧测、golden 两条自检都在里面）；/ `-p firered-data --lib`(**326 passed**)(**M1084 到 1655/326**（+1 是调试面的 PP 字段：`the_debug_state_carries_the_pp_of_each_move` —— 与 `moves` 同序、与 `assets/pokedex.json` 的书值一致、把第一格改成 3 再读回来；同时按既定路径重录 `assets/golden/sight.jsonl`，逐行只多 `st.party[].pp` 一列）；**M1082 到 1654/326**（55.5 s / 2.1 s，`/tmp/m1082/battery/`）：条数不变 —— Dunsparce 两态合一改的是既有 `dunsparce_prospector_nugget` 的**对照臂**（只有 `national_dex_ready` 时 prospector 仍在 (6,3)、(25,4) 仍堵；补上 var+flag 那对才 (23,2) + 通道打开），外加新 free fn `national_dex_enabled` 替掉两台写者里的端口标记读法）；**M1081 到 1654/326**（第 3 轮实测复跑：1654/326，见 `/tmp/m1081/gates3/app.log`），+1 是 Oak 那一幕的三件套：`the_national_dex_needs_the_flag_and_the_var_together`（`IsNationalPokedexEnabled` 读魔数 / `VAR_NATIONAL_DEX = 0x6258` / 旗标三样，单有旗标答 0，补上 var 才答 1 —— 修的是 `EnableNationalPokedex` 只写旗标、漏 var 那处缺陷），另**改写**既有 `mewtwo_celio_and_national_dex`（+3 行：场景跑完存档里的 var 也必须是 0x6258）；**M1080 到 1653/326**,+3 是 m32 收尾（回关都：`the_game_corners_punk_stays_off_the_door_between_visits`（月之石之后再见二岛游戏厅：痞子**不在** (5,8)，而那一格正是房间唯一的 warp、还走得出去 —— 修的是 `revealed_on_entry` 的"进门即清旗标"双击火，它把痞子的 `removeobject` 抹掉、把人堵在门里）、`the_island_harbours_menu_gains_vermilion_at_cinnabar_4`（水手菜单：`VAR_MAP_SCENE_CINNABAR_ISLAND = 3` → `['TWO ISLAND','THREE ISLAND','EXIT']` 且 B 能退；= 4 → `['VERMILION','TWO ISLAND','THREE ISLAND','EXIT']`，选第 0 行 → `VAR_0x8006 = SEAGALLOP_VERMILION_CITY`、落 `VermilionCity (23,32)`；同时钉住调试面新字段 `mchoice.items`）、`the_centers_send_off_hands_the_player_to_cinnabar`（一岛 PC 四格 → 整场送船 → 落红莲 (21,7)、`…PC… = 3`；接着街头的行把 var 推到 4、BILL 的 `removeobject` 举旗标、两个 LOSTELLE 旗标翻转、码头清空））；**M1079 到 1650/326**,+8 是 m31 开线（二岛游戏厅 → 三岛比克 → Berry Forest 救 Lostelle）：`the_game_corner_opens_with_the_fathers_plea`（OnFrame 行 0 整场：踱步、五段台词、痞子 `addobject`/`removeobject`、`clearflag FLAG_HIDE_THREE_ISLAND_LONE_BIKER`、两个 `setvar`）、`the_minigame_attendant_answers_without_a_wireless_adapter`（月之石之后 var 4 → `…_SetLostelleReturnedPos` 把他挪到 (6,2)、`specialvar … IsWirelessAdapterConnected` = FALSE → `Text_AdapterNotConnectedMinigame`）、`one_island_centers_exit_rows_are_the_scenes_own`（一岛 PC 的四格：var 0 不响、var 2 响）、`the_berry_forest_escape_warp_is_the_scenes_own`（`setescapewarp … BOND_BRIDGE, 12, 6`）、`setmaplayoutindex_swaps_the_layouts_the_port_carries`（平静水面 0x0720 落块 + 未知 token 的负例）、`the_link_clubs_own_commands_do_what_they_say`（`hideobjectat` 只下台不举旗（负例：`removeobject` 会举）、`erasebox` 空操作、`messageautoscroll` 不等按键、`BufferBigGuyOrBigGirlString` 两性拼法）、`field_ask_save_the_game_answers_the_script`（脚本版存档对话：NO → 0 且不写档、YES → 覆盖问句 → 写入 → 1、脚本停在框上直到对话收场）、`the_one_island_sailor_sails_to_two_island`（水手自己的 `multichoice` → 行 0 → `sSeag` 的 (8,5)）；另**按新数据路径改写 2 条旧测**：`lostelle_rescue_chain`（旧版走手写替身，现在从 `ThreeIsland_BerryForest_EventScript_Lostelle` 起：两段台词 → HYPNO L30 → 尾巴四个写 + IAPAPA BERRY + warp (6,6) + 重逢把 var 推到 3 + Daddy 交 MOON STONE）、`three_island_bikers_gang`（旧版打 STORY_TRAINERS 四行，现在**走 tile**：y=26 在 var 2 时不动 → y=27 开演（var 3）→ 回 y=26 → 四场按场景自己的顺序 → var 4、七人全撤、AntiBiker 的 FULL_RESTORE 只发一次），另有 2 条回退样例改钉 `seteventmon`（`hideobjectat` 已支持）、1 条商店档位改读 `FLAG_RESCUED_LOSTELLE`；**M1078 到 1642/326**,+4 是 Safari 机制审计与对齐（范围取自 m1060 §5 点名的"SAFARI 未查"）：`the_safari_flee_table_is_the_ais_own`（`Cmd_if_random_safari_flee` 的表：MAGIKARP factor 2 → 无计数 10 / 掷石 20 / 喂食 5；CHANSEY factor 9 → 45 / 90 / **10**（负例就是旧口径先乘后除的 11）；factor 15 时掷石支封顶 100）、`the_wild_mon_watches_or_flees_after_the_ball`（rock 2→1 印 "is angry!" 且 catchFactor 保持、rock 1→0 印 "watching carefully!" 且回 base、bait 2→1 印 "is eating!"、flee 支不动计数器且 `End(Ran)` —— 三支行动后都有野怪自己的行动位）、`the_last_ball_that_breaks_ends_the_visit`（ANNOUNCER 行 + `safari_no_balls` + `End(Ran)`、计数器不动；负例：袋里还有一颗时走的是看着那条路）、`safari_out_of_balls_ends_the_visit`（游戏级：战后被丢进入口屋 (4,1)、`safari_active=false`、步数 0、球 0、var 3 → 房子 OnFrame row 3 的戏跑完清 0；抓住最后一颗是 PA 句 + var 1 → row 1）；另**按原作口径改写 1 条旧测**：`safari_rock_and_bait_menu`（投掷与野怪反应现在是两个消息盒，与原作的两次 `printstring` 一致；断言没放宽，另**新增**了反应行的断言）;**M1077 到 1638/326**,+11 是单打动态类型统一 + 剩余道具第二批：单打 5 支 —— `weather_ball_takes_the_weather_boost_in_singles`（同盘面沙暴=ROCK/雨天=WATER，雨天比「同样 100 威力、1×、同盘面」的沙暴高 ≈1.5×，也就是作业单点名的那一档；MYSTIC_WATER 只加在雨天那一支）、`hidden_power_reads_its_iv_type_in_singles`（IV 表定出火 70：VULPIX 的 FLASH_FIRE 吸收 + CHARCOAL ×1.1；斗 30 那支两样都不发生）、`color_change_reads_the_dynamic_type_in_singles`（雨→[WATER]、沙→[ROCK]）、`any_fire_strike_thaws_in_singles`（EMBER 与晴天的 WEATHER_BALL 解冻；TACKLE 与火 HIDDEN_POWER 都不解冻 —— 后者是 `F_DYNAMIC_TYPE_1` 让记账走表上的 NORMAL/物理）、`immunity_and_sports_read_the_dynamic_type`（WONDER_GUARD 的 GEODUDE 只让雨天那支打穿；晴天那支被 WATER SPORT 减半、MUD SPORT 不动它）；道具侧单打 3 支 —— `berry_juice_heals_twenty_at_half_hp`（+20/封顶/消耗，过半不触发）、`sea_incense_and_metal_powder_hold_items`（表值 110/105、伤害 ≈×1.05 且 <MYSTIC_WATER；METAL_POWDER 的物攻 ≈ 半、特攻与非 DITTO 不变）、`amulet_coin_doubles_the_prize`（在场 ×2、替补没上过场 ×1、换上来之后 ×2）；双打 3 支 `double_battle::tests1077::*`（`berry_juice_heals_in_doubles`、`sea_incense_boosts_water_in_doubles` 12 种子累计、`amulet_coin_doubles_the_prize_in_doubles`）；**M1076 到 1627/326**,+12 是道具侧第二批——双打补齐六处 + 草药/树果族：双打 9 支 `double_battle::tests1076::*`（`focus_band_saves_in_doubles` 80 种子逐个断言「无道具命中必倒 / 有道具命中必剩 1 HP 且道具还在」+ 60 种子 LOCK_ON 下验 OHKO 也夹得住、`quick_claw_moves_first_in_doubles` 慢 90× 的怪带爪子至少抢到一次先手而不带一次都不抢、`choice_band_locks_the_doubles_move` 记录/替换/换人清、`leppa_restores_a_doubles_pp`、`sleep_berries_clear_the_doubles_nightmare`、`weather_ball_retypes_in_doubles` 雨天 WATER 拔群且 >2× 另两支、`flavor_berries_heal_and_may_confuse_in_doubles`、`pinch_berries_raise_their_stat_in_doubles`、`herbs_clean_up_in_doubles`）+ 单打 3 支（`battle::tests1076::herbs_clean_up_in_singles`、`flavor_berries_heal_and_may_confuse_in_singles` 五种口味各找一个讨厌它的性格、`pinch_berries_raise_their_stat_in_singles`，每支都带负例）；data +1 是 `battle::tests::held_item_tables_match_the_decomp`（口味-性格表逐点、果实分类、`restore_lowered`）;**M1075 到 1615/325**,+11 是战斗机制审计第三批（道具侧 + 天气）每条偏差一支单测:`solar_beam_is_halved_outside_the_sun`(同种子下「晴天基准/2」在雨/沙/雹三支精确相等,不抽骰)、`sand_veil_shrugs_off_the_sandstorm`(同盘面无特性掉 1/16、SAND_VEIL 掉 0)、`a_weather_move_fails_on_its_own_weather`(预置同种天气→失败且 `weather_turns` 只吃回合末的 tick、异种照覆盖)、`weather_ball_retypes_with_the_weather`(NORMAL eff 5 / 雨天 WATER 40 / 晴天 FIRE 5)、`the_sleep_berries_clear_the_nightmare`(CHESTO/LUM 清、LUM 治中毒不清)、`focus_band_is_not_consumed_by_its_save`(200 种子每个「救到了」都断道具还在 + HP==1)、`kings_rock_needs_the_move_flag`(300 种子 TACKLE 颤、EMBER 一个都不颤)、`choice_band_boosts_and_locks`(物理变大且 ≤1.5×、特殊逐位不变、点 GROWL 出 TACKLE、换人清记录)、`the_foes_choice_band_locks_its_ai_pick`、`evasion_items_shave_the_accuracy`(裸 10 → 熏香 → 亮粉三段严格递增) + 双打 1 支 `double_battle::tests354::weather_rules_in_doubles_hold_their_line`(天气招失败/覆盖、SAND_VEIL 免残伤、亮粉/熏香 120 种子);另**按原作口径改写 1 条旧测**:`weatherball_brick_magiccoat` 的天气段(晴天改火类型后 SNORLAX 走特攻,那条「2 倍」是简化口径下的巧合;改用 ALAKAZAM+RATTATA,把攻/特攻、防/特防各钉平,只让「沙暴=岩」这条杠杆动,仍是 2 倍断言,没有放宽);data 325 不动;见 `docs/regression-m1075/notes.md`。M1074 到 **1604/325**,M1073 到 1601/325,+9 是四件小尾巴各带单测:A 的 DOOM_DESIRE 映射 4 支(`the_doom_desire_hit_plays_from_its_label` 一般表标签 `General_DoomDesireHit` 逐帧 **224 帧**、`ShakeMonInPlace` 37 帧唯一取值 ±10、8 笔 SE 逐笔、首条 spawn 是开场的调色板混合 sprite、`AnimTask_SetAnimTargetToBattlerTarget` 不落 task、**只有** `AnimTask_DoomDesireLightBeam` 是 declared default(M1048 §5 旧账)、镜像朝向再跑一遍;`the_doom_desire_landing_plays_its_label_anim` 玩家侧落地那一拍:落地页下一步就是 `PlayLabelAnim { "General_DoomDesireHit", true, false }`、逐帧只有一段动画 224 帧、菜单在动画之后;`the_foes_doom_desire_landing_carries_the_mirrored_cast` 对手侧镜像 `(false, true)` 且抖动落在玩家腿上;`a_missed_doom_desire_blast_plays_no_animation` Miss 支路仍不加动画)+ B 的接触特性 2 支(`the_contact_status_abilities_roll_one_in_three`:三兄弟 40 种子的触发**集合**都是 `[3,4,7,8,11,12,16,25,29,30,34,38,39]`、只在新旧的独有种子各断言一遍;`effect_spore_rolls_one_in_ten_then_the_and_three_loop`:1/10 门 + `& 3` 重抽循环,8 个触发种子逐个钉结果)+ C 的 BIDE 累计 1 支(`bide_banks_recoil_and_residual_damage`:反伤进、回合末异常进、不挂 BIDE 的对照不进;替身那半由 M1070 的旧测承担)+ D 的 2 支(`run_tries_are_battle_scoped_and_only_the_roll_spends_one`:复位点=战斗开始(换人不清)、只有真抽速度公式的尝试 +1 且抽骰子, RUN_AWAY 与不比对手慢的免费逃不抽不记;`heal_bell_skips_soundproof_members_in_doubles`:双打 HEAL_BELL 跳过 SOUNDPROOF 的同伴(状态与噩梦保留、台词在)+ AROMATHERAPY 对照);另**按原作口径收尾 1 条旧测**(`snore_and_side_shields` 的 SAFEGUARD 段原来靠 30% 骰子恰好不触发 PIKACHU 的 STATIC —— 原作里特性造成的状态**穿过** SAFEGUARD(`Cmd_moveeffect` 只在 `HITMARKER_STATUS_ABILITY_EFFECT` 干净时才查 safeguard, battle_script_commands.c:2135-2137),该段改成把玩家特性摘掉再验 SAFEGUARD 自己的门,断言没放宽);data 325 不动;见 `docs/regression-m1073/notes.md`;**M1072 到 1592/325**,app +4 全部在战斗动画那条线上:`the_future_sight_hit_plays_from_its_label`(一般表标签 `General_FutureSightHit` 逐帧 155 帧、两段 `ShakeMon` 各 36 次 +4 落在受击方、SFX 逐笔、整条脚本 `spawn_log` 里没有任何 `default_lifetime`、再按镜像朝向(敌人用招)跑一遍证 target 由构造参数决定)、`the_target_redirect_leaves_no_task_in_the_doom_desire_label`(`AnimTask_SetAnimTargetToBattlerTarget` 在孪生标签里也不落成 task)、`the_future_sight_landing_plays_its_own_label_anim`(落地那一拍逐帧:只有一段动画、首帧标签是 `General_FutureSightHit`、155 帧、菜单在动画之后)、`a_missed_future_sight_blast_plays_no_animation`(走种子到落地未命中:计划里没有 `PlayLabelAnim`、整拍到菜单一次动画都没起);见 `docs/regression-m1072/notes.md`;M1071 到 1588/325:data +1 是 `sfx::tests::the_duplicate_labels_share_one_render`(三个 alias 与 owner 指向同一个 `file`、`music_wav` 是同一个静态切片(`ptr::eq`)、解码逐字节相同、91 首只编 88 个文件);app +1 是 `sfx::tests::an_intro_song_carries_its_own_opening`(`mus_oak` 的 13.50 s 前奏在文件里、是音频不是补零、也不是把循环段复制一遍),另按新现状改写 2 条(`every_rendered_loop_says_where_it_starts` 56/56 带前奏 + 合计 282 s、`the_rendered_music_is_one_real_loop_each` 总量按**文件**算一次);见 `docs/regression-m1071/notes.md`;M1070 到 1587/324:+4 是 M1069 §9 两条 BIDE 边角(+ CUTE_CHARM)各一支——`bide_with_no_energy_fails`(空能量：能量句 + "But it failed!"、0 伤害)、`bide_ignores_damage_eaten_by_a_substitute`(单打两侧、替身吃掉的不进累计)、`bide_with_no_energy_fails_in_doubles`(双打的同一脚本)、`cute_charm_rolls_one_in_three`(40 个种子的触发**集合**,旧 30% 规则必红);data +1 是 `daycare::tests::egg_base_moves_follow_give_box_mon_initial_moveset`(A 段把 `CreateEgg` 的基础四招也收进 `initial_moveset_at_level`,228 个宝宝形态逐个证同值、37 个差异项全是进化型);见 `docs/regression-m1070/notes.md`;M1069 到 1583/323,+12 是战斗规则第二批的七条各带正/负例(缠身挡跑与换人 + ARENA_TRAP 落地豁免两处、替身吃降能力与 MEMENTO 的 "But it had no effect!"、CUTE_CHARM 的性别三支、HEAL_BELL/AROMA 治整队两队、对手 BIDE 的蓄力/反打、双打 ENCORE/DISABLE/SPITE 的时长与门),另按原作改写 1 条旧测(双打 SPITE "固定 4" 的断言);data +1 是 `trapped_runners_cannot_flee`,并把 3 条 `try_run` 旧测改到 `RunState`/`run_check` 的口径(见 `docs/regression-m1069/notes.md`);M1068 的数是 1571/322;M1054 的数是 1540(M1054 的数是 1540、M1055 到 1547;M1057 到 **1550**,本片 +3:IMPRISON 只锁共享招的两支、大宅 B1F 的"出路=开关的另一态"、红莲馆员没有视线;M1059 到 1553;M1060 到 **1559**,+6 是四条战斗规则各一支(DISABLE/ENCORE/SPITE 改读「上次实际用出的招」、换人清 volatile 并把对手状态回写队伍行、INTIMIDATE 每次进场都降、FORESIGHT 单打补全)另加 4 条旧测按原作改写;**M1063 到 1562**,+3 是 m27 量到的三笔:园长家 (11,6) 的石头推一格开 RARE CANDY 壁龛、金牙那口球只挂在 WEST 区西北那一片(西口进)、Route 20 的 OnTransition 重置后海之洞穴只剩 1F 两块石头;**M1064 到 1567**,m28 量到的四笔:22 号道路晚场对手的栅栏行、23 号道路八道徽章的判据(门房 0 + 路上 1..7 七档)、胜利之路 2F 第二个开关的岩墙((14,19) 按钮开 (33,16)/(33,17))、推过的石头只活一次拜访(载图清该图 `boulder_moves`)另加 1F 死锁复现一条;并**按原作口径改写了六条**钉住旧持久/方向盲 warp 的旧测(载图回模板位、箭号 warp 只认自己的方向)——见 `docs/regression-m1064/notes.md` §7.5;M1054 那 +4 是出园戏的 var/分派/答 NO/TimesUp;`docs/regression-m1054/notes.md` §3、`docs/regression-m1060/notes.md` §1) |
| `web_check` | `cargo check -p firered-web` |
| `content` | `content_regression.py`(**47/47**（M1089 实测 101.0 s、0 fail，`/tmp/m1089/content/`）；**M1089 加 `m35-sapphire-and-machine` —— 后半条宝石链：braille 门的闸门（队里没 CUT 被拒且按墙不换图 → 补上 CUT 才立 `ruin_braille_cut`）、四个坑逐层落 SapphireRoom、拾取 + 盗贼那一幕（`sapphire_stolen` + `learned_warehouse_password` + "Yes, nah, CHANSEY"）、出洞的楼梯 + ledge + 箭头垫、五岛仓库的 **60 步旋转迷宫**（`MB_SPIN_*` 0x54-0x57 + `MB_STOP_SPINNING` 0x58，`nav_to` 不认，按格逐步走并逐格验证）→ GIDEON → `FLAG_RECOVERED_SAPPHIRE`、CELIO 那一幕（`FLAG_SYS_CAN_LINK_WITH_RS` + `FLAG_HIDE_CERULEAN_CAVE_GUARD` + `FLAG_HIDE_LORELEI_IN_HER_HOUSE` + 场景 var 6 + L50 RAIKOU）、最后 `nav_to(1,12)` 换图进 `CeruleanCave_1F`；setup 里高举的 `FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 是端口漏掉的那一行 `setflag`（`FourIsland_IcefallCave_Back/scripts.inc:84`），五条端口缺口（Water Path 连线 / 研究员旗标 / 口令旗标拼法 / 宝石发两颗 / 门那一幕手写）见 `docs/regression-m1089/notes.md` §3）；**M1087 实测 86.8 s、0 fail，`/tmp/m1087/content/`）；**M1087 加 `cerulean-cave-guard` —— 华蓝洞窟的闸门是守卫的**身体**：守卫站着时 `nav_to(1,12)` 到不了（地图仍是 CeruleanCity），把 `FLAG_HIDE_CERULEAN_CAVE_GUARD` 立起来（= 一岛 PC Network Machine 那场戏做的事）之后同一段走法换图进 `CeruleanCave_1F`；三条原作证据（map.bin 逐字节相同、格子只有 (1,13) 一个邻居、守卫脚本只有 msgbox+end）见 `docs/regression-m1087/notes.md`）；**M1084 实测 45/45**（exit 0，`/tmp/m1084/gates/content/`）；**M1082 实测 88 s、exit 0、0 fail，`/tmp/m1082/battery/content/`）；M1082 加 `dunsparce-tunnel-national-dex` —— 走**编译行**：先摆"端口标记在、原作对子不在"的对照（prospector 在 (6,3)、(25,4) 仍堵、但 `setworldmapflag FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL` 已在 —— 端口里只有脚本写它，这一条就是"整族真的跑了"的证人），再补上 `VAR_NATIONAL_DEX = 0x6258` + `FLAG_SYS_NATIONAL_DEX` → `setmaplayoutindex` 那一支生效（prospector (23,2)、通道打开），最后一臂把 var 清掉只留旗标 → **仍回到未挖开**（配对才算数）；**M1081 实测 44/44**（86.5 s、exit 0）;M1081 加 `national-dex-upgrade` —— OAK 实验室的升级那一幕：设置只有两个闸门旗标 + lab 的场景 var 6 + `set_dex` 60 种 + 干净的 `FLAG_SYS_NATIONAL_DEX` / `VAR_NATIONAL_DEX`，之后全是原作脚本在跑（`ProfOak` → `…_TryStartNationalDexScene` → 评分 → 两台图鉴 → `special EnableNationalPokedex`），断言落在旗标 + 存档里的 `VAR_NATIONAL_DEX = 0x6258` + 场景自己的 var 8，且`national_dex_ready`（端口自己的名人堂标记）**不由这一幕raise**；M1080 的 `sevii-return-to-kanto` 见下M1080 加 `sevii-return-to-kanto` —— 一岛 PC 的**四格**（var `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F = 2`，从 (9,9) 走到 (12,9)）→ 送船过场（"Oh, hey" / "head back to KANTO" / CELIO 的承诺 + var 3 + 落红莲 (21,7)）→ 红莲街头的 `ReturnFromSeviiIslands`（那句 "TRI-PASS … VERMILION PORT" + var 4 + 两个 LOSTELLE 旗标 + 码头与船都清空）→ 一岛港水手菜单读出 **`['VERMILION','TWO ISLAND','THREE ISLAND','EXIT']`**（这就是"菜单增 VERMILION 行"的证据）→ 选第 0 行 → 落枯叶码头 **(23,32)**；**M1079 加 `sevii-lostelle` —— 四站：游戏厅的 OnFrame 场景（台词 + var 1 + 三岛 var 2 + 痞子撤走）、三岛 y=27 那一行（var 2 → 3）、Berry Forest 的营救（HYPNO L30 + `FLAG_RESCUED_LOSTELLE` + 两个旗标 + IAPAPA BERRY + warp (6,6) → var 3）、陨石换月之石（METEORITE 0、MOON_STONE +1、`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2）；**M1079 实测 42/42、exit 0**（`/tmp/m1079/gates/content-full/report.json`）；M1074 加 `sevii-first-trip` —— 从 m29 档起跑：真新镇海岸 → Route 21 水路 → 红莲 PC 的 BILL → 渡轮 → 一岛港 → PC 的 `MeetCelioScene`，断 METEORITE / TRI PASS / var 1；**M1078 实测 41/41、81.5 s、exit 0**（`/tmp/m1078/battery/content/report.json`；本片没加 Safari 用例——进园/出园/提前退场那三场戏 M1054 已钉住，本片修的战斗内机制由 app 单测承担）、**M1077 实测 41/41、71.2 s、exit 0**（`/tmp/m1077/gates/content/report.json`）、M1076 实测 41/41、71.7 s;M1054 加 `safari-zone-exit-scene` —— 进园→提前出园→答 NO 回垫→答 YES 收球→安静走出计数器行;M1055 加 `pokemon-mansion-statue-switches` —— 3F 石像立旗标 → B1F (24,29) 落 → (27,5) 再立 → (5,6) 拿 SECRET KEY;M1063 加 `warden-house-boulder-push` —— 队伍页 STRENGTH（缺徽章那一相：页面留在原地、石头不动）→ 园长家的 (11,6) 石头推到 (10,6) → 壁龛 (11,5) 打开 → RARE CANDY 拿到) |
| `oracle` | `visual_oracle.py` **全 79 场景**、严格模式、**逐张 0 px**。八张逐帧（seq）窗口：`battle_oak_page` —— **M1014**：第一场战斗里原作插的那页大木教程 `gText_InflictingDamageIsKey`（"OAK: Inflicting damage on the foe / is the key to any battle."）的**前 40 帧** —— 场地窗换上来、第一个字一起落的那一帧起，每字 4 帧的打字机。原作那一页挂在**敌箱血条落位**那一拍上（`BATTLE_TYPE_FIRST_BATTLE` 把两侧控制器交给 `battle_controller_opponent.c`/`oak_old_man.c` 的那套钩子：src/battle_controller_opponent.c:298-311 → `PrintOakText_InflictingDamageIsKey`，src/battle_controller_oak_old_man.c:719），端口原来整段没有、M1014 按同一台状态机实现（4 步 6 帧的暗场 → 换窗 → 打字机 → 等按键 → 往回提亮）；两侧到达这一页的**绝对帧不同**（前面那一串拍 M1009 量过对不上），窗口锚在这一页**自己的第一张画**上（ROM = 选招那一拍 + 224 帧，端口 = `battle.oak_page.t == 35`，换窗那一帧），40 帧逐帧 **0 px**；`battle_transition` —— 野生遇敌的战斗切换整条 **83 帧**（`Task_Intro` 的 32 帧灰闪 + 链条的交接帧 + `B_TRANSITION_WHITE_BARS_FADE` 的 51 帧：六条白条扫过各自的 27 行、整片调色板变白、`WhiteBarsFade_End` 变黑到全黑），该场景逐帧 **0 px**（两条排除带 1154 px 盖住窗外那两块场地动画 —— 带内原始残差 0..217 px/帧，见 §5；M1006 顺带把灰闪的混合对象、body 的三个一帧时钟、亮度寄存器的行映射与算式一起收了，见 `docs/regression-m1006/notes.md`）；`battle_turn` —— 剧情第一场战斗（研究所对手战）的**一个回合**里唯一逐帧 1:1 的那一段（M1009；**M1023 窗口 20 → 23 帧**：`Cmd_end` 的 monbg 闸接上后 SCRATCH 端口 25 → 28 帧、真机 29，窗口改锚成端口 5..27 = 真机 115..137，新增三帧逐像素 0 px）：出手那一拍的**招式动画可见画面**（SCRATCH 的爪痕第一笔落在敌怪立绘上到动画最后一帧），两侧的锚都是各自"动画第一张画了东西的画面"（ROM = 选招那一拍 + 115 帧，端口 = `battle.anim.frame == 5`），**23 帧逐帧 0 px**；整条回合（M1009 当时端口 192 帧 / ROM 1139 帧）**对不上**，原因是端口不打字（回合消息整行上屏，ROM 每字 4 帧 + 换行 3 帧）、端口的拍长是常数 60 帧、第一场战斗的 Oak 教程页端口没有、且两侧随机流不同相 —— **前三条 M1014 已收**：回合的每一行都走端口自己的打印机（第一个字与窗框同帧、之后每字 `per_char` 帧、换行多 `per_char - 1` 帧，与真机逐字同拍）、每拍的余量改成脚本自己的 `waitmessage B_WAIT_TIME_LONG`（64 帧，`Cmd_waitmessage` 从打印机结束那一帧起数；按键是 `canABSpeedUpPrint`，只把打字结束掉、不推进脚本）、招式动画改成等这一行打完才建（`attackstring` 的 printer 占着这一侧控制器），教程页也补上了（下一条）（这一回合 ROM 打 5 点、端口打 4 点，ROM 的 SQUIRTLE 用 TAIL WHIP、端口用学招表给的 TACKLE —— M1009 当时是 STRUGGLE，M1010 修上了）—— 逐帧账与归类见 `docs/regression-m1009/notes.md`；M1009 顺带量实一个 data 侧 bug（**M1010 已修**，见 `docs/regression-m1010/notes.md`）：训练家表里 `.moves` 为空的栏（1754 只怪里的 1341 只，76.5 %）在端口里一条招都没有、只会放 STRUGGLE —— 这一回合 ROM 的 SQUIRTLE 用 TAIL WHIP、端口用 STRUGGLE 就是它；M1010 按 `CreateNPCTrainerParty` 的默认招式结构语义落地（空 `.moves` ⇒ `GiveMonInitialMoveset` 的学招表尾四条，与 `start_wild_battle` 对野生怪同一个尺），并把那次"一带上就红"的 playthrough 修在驱动侧（白屏/资源账，断言未放宽）—— 那条"尾四条"随后被 M1011 换成原作的**真规则**（`GiveBoxMonInitialMoveset`：表序逐条给、已经会了就跳过、四槽满了挤掉第一槽 ⇒ 末尾四条**去重**后的行；训练家 1341 条空栏里旧尺写错 83 条 6.2 %，真机值见 `docs/regression-m1011/notes.md` §1）；**`battle_transition_slice`（M1012，目前 parked、不在 `SCENES` 里）** —— 同一场 1 号道路野生遇敌的**另一支 row**：同一张图、同一个落点、同一条走路的存盘，只把队伍从空/濒死换成一只 **L10 的怪** （`route1_slice.ss1`，setup 里 `set_level 0 10 560` + `put_party_mon`），`GetWildBattleTransition` 的 `enemyLevel < GetSumOfPlayerPartyLevel(1)` 于是成立，ROM 自己挑出 `B_TRANSITION_SLICE`（探针读到 `Task_BattleTransition.data[1]` 从 9 变 **8**）—— 也就是**正常练度**下最常见的野生切换；窗口 **72 帧** = 32 帧灰闪 + 交接帧 + `Slice_Main` 的 37 帧 + End 的两帧（`Slice_Main` 写 `buffers[0]`、`VBlankCB_Slice` 的 `DmaCopy16` 下一帧才搬到 HBlank 回调与 `WIN0H` DMA 面前），行 1..159 在两条排除带外逐帧 **0 px**（第 0 行另有 44..147 px 的重画残余，见 notes §5.4）；行账（屏上第 y 行读缓冲第 y-1 行；第 0 行的 `WIN0H` = 上一帧的 row-159 窗口值 0 px 失配、`BGxHOFS` = 本帧的 `DISPLAY_WIDTH - tEffectX` 26 帧 err 0.0）与它的两笔遗留见 `docs/regression-m1012/notes.md`。它**还没进严格门控**：唯一超判决线的是第 69 帧 1280 px（ROM 最后两个 `Slice_Main` 各上屏两帧、端口一帧），其余 36 个 body 帧 21..147 px 在线下、32 帧灰闪 0 px；按"不为变绿放宽阈值"的规矩先用 `--scenes bedroom,battle_transition_slice` 单跑，残差与证据（行账：屏上第 y 行读缓冲第 y-1 行 0.121 % vs 35.1 %；第 0 行的窗口 0 px 失配、内容 26 帧 err 0.0）在 §1/§5 里；`battle_transition_trainer` —— **训练家**那半边（M1007）：研究所对手战（剧情第一场训练家战）的整条开场 **109 帧** = 32 帧灰闪 + 链条交接帧 + `B_TRANSITION_ANGLED_WIPES` 的 76 帧（七条斜扫把各自收完每条扫描线的窗口，最后一条 `TryEnd` 的 `FadeScreenBlack`），两侧都从**真正的剧情链**驱到同一步；带外 **87 帧逐像素 0 px、22 帧各 2 px**（那 2 px 是场地那一格图块自己的账，见 `docs/regression-m1007/notes.md` §2.3），因此留**判决级**（最差帧 0.0052 %，两条排除带只盖两位 RNG 驱动的助手）；M1007 顺带把训练家侧的**链条交接帧**补齐（M1006 §5.1 的遗留，量实：不加时 body 早一帧、整段 89 825 px）、把 `AngledWipesState::visible` 的行映射改成读 `y-1`（M1006 §2.3 那笔行账，改前每行的收边早 1 px 的 x、整段 39 898 px）；`battle_throw` —— 玩家送出场整条 **161 帧**（t=0 球在手／立绘走出去 → 抛出 → 落地释放 → 白爆发粒子 → 显形 → 两只血条框落位 → 暗场 → 换窗与旁白），M1005 登记并逐帧 **0 px**（此前是 parked 探针，M963–M967 收到 271 px；最后的 45 px 是托盘精灵的**混合对象**、226 px 是白爆发粒子的**时钟**，见 `docs/regression-m1005/notes.md`）；`field_grass` —— 走路→转向→走进高草的 40 帧（M996 建场景，M997 补上原作 `UpdateGrassFieldEffectSubpriority` 的重排遍历，M1001 补 NPC 侧两条遗留，M1002 收掉最后两处相位账后**逐帧 0 px** 并挂精确表，见 `docs/regression-m996/notes.md`、`m997/`、`m1001/`、`m1002/`）；`field_bump` —— 卧室里顶着墙连踏两个撞墙 beat 的 73 帧（M999，逐帧 **0 px**，把 M998 的"腿跨 beat 携带"钉在像素上）；`field_npc_rank` —— 玩家与 NPC 精灵框重叠时的绘制名次 136 帧（M1004，逐帧 **0 px**，把 `SortSprites` 的 `(oam.priority, subpriority)` 升序钉住，见 `docs/regression-m1004/notes.md`）。`summary_flip` 于 M1003 归零并进精确表（`docs/regression-m1003/notes.md`）；`battle_move_anim_pound` —— **M1017** 挂上的**单帧钉**（POUND 的"抖动族"：`AnimTask_ShakeMon` 的 **0/+amp 半波**，锚在动画自己的第 7 帧 —— 真机 `gSprites[].x2 = +3` 的那一段，端口同帧同值），整条可比窗口（端口帧 0..13）**0 px**；它跨过一帧就是 hit splat 自己的一帧相位，所以**不进**逐帧表（探针与逐帧表见 `docs/regression-m1017/notes.md`） |
| `playthrough` | **分段并行**(M1024/M1025/M1050):`playthrough_parallel.py --jobs 8 --budget 240 --plan scripts/playthrough-plan.json` 按 `scripts/playthrough-checkpoints/` 的检查点(里程碑 + 子边界)把 **28 个里程碑切成 26 段**(最近一次实测 **28/28**、648 战 / 25 白屏、最慢段 **285.4 s**、整趟 356.4 s),每段一个 `playthrough_frlg.py --from <档> --until <mid>` 子进程,各自 debug 端口 / 输出目录 / `play.json`,跑完把 `status`(全段 pass 才 pass)、`milestones`(按表拼回)、`battles`/`whiteouts`(求和)、`wall_seconds`(取最慢段)合成一份与线性跑同形的 `first-clear-report.json`(另有 `segments.json` 逐段表)。**门控只认 27/27 与逐段退出码**:RNG 不在存档里,分段跑的随机流与线性跑**不同相**,`battles`/`whiteouts` 不会等于线性抓档那趟的数(报出,不断言)。切点自 M1050 起钉在 `scripts/playthrough-plan.json`(= `--plan auto --budget 240` 的形状 + 在 `m20a_saffron` 多切一刀:西尔佛的爬楼是对手的骰子关,从配齐道具那一档起跑才稳,见 `docs/regression-m1050/notes.md` §6;M1063 在 m27 自己那条腿上又加了三行切点,既有 19 行没动) **M1064**：第一次抓档暴露 1F 死锁(按钮石停在 nook、岩墙按 var 重建 ⇒ 北上无路)，**裁决照原作收窄 `boulder_moves`**(载图重抄模板 ⇒ 推只活一次拜访，`drop_boulder_pushes_for`，`game.rs:28941`)并**把箭号 warp 修成有方向的**(`TryArrowWarp`：横穿是普通地面；`game.rs:31555` 一带，另把 `content_regression` 的 cycling-road 用例与六条 warp 旧测按垫子方向驱动)；改后 m28 单腿 `--from m27_strength --until m28_indigo` **PASS 93.5 s / 13 战 / 0 白屏**；**第二轮把线性抓档跑绿**：冠军之路的 1F 死锁之外，抓档的死因是**洞里推石 lane 的野生消耗**（24 场全打、0 训练家、170 HP + 9 瓶 POTION 被 350 HP 的账吃光）⇒ 洞内 walk/lane 全部 `flee=True` + `flee_trainer`（`road_flee` 的训练家接手从此可带 `item`/boss 房 opts，默认仍是旧口径），洞再没白屏过；切点 22 → **26 段**、里程碑 **28/28**（**648 战 / 25 白屏**、最慢段 **285.4 s**、墙钟 **356.4 s**；新增 `seg23_m28a_road` 33.9 s / `seg24_m28a_route23` 87.0 s / `seg25_m28b_victory` 108.4 s / `seg26_m28_indigo` 2.0 s），逐条账见 `docs/regression-m1064/notes.md` §7/§9。 |
| `playthrough`（M1090） | **绿（集合未变）**：**48 段 = 34/34 里程碑 PASS、`failed: []`、`orphans: []`**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`，`/tmp/m1090/parallel/`）。本片**没有登记新腿/里程碑**，也**没有写**检查点集：`m35_sapphire` 的第一步就卡在端口侧的**冰瀑洞薄冰下落链**（`setstepcallback` / `SetIcefallCaveCrackedIceMetatiles` / `warphole` 三个脚本在 `assets/scripts/map_scripts.json` 里是 not runnable），于是 `FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 举不起来、Ruin Valley 的 braille 门被研究员堵死——现场、全部可走段的实测侦察与腿的施工图见 `docs/regression-m1090/notes.md`。plan / checkpoints / 腿一个字没动，所以数字与 M1089 同（最慢段仍是 m34 那条腿的尾巴）。替代冒烟：`--from m34d_ruby --until m34_ruby` **PASS 8.6 s / 2 战 / 0 白屏**。 |
| `playthrough`（M1089） | **绿（集合未变）**：**48 段 = 34/34 里程碑 PASS、1008 战 / 23 白屏、最慢段 1078.9 s（`seg47_m34d_ruby`）、`failed: []`、`orphans: []`**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`，端到端 1684.6 s，`/tmp/m1089/parallel/first-clear-report.json`）。本片**没有登记新腿/里程碑**（六岛 → Ruin Valley 的两道端口缺口卡住步行，见 `docs/regression-m1089/notes.md` §3）：plan / checkpoints / 腿一个字没动，所以数字与 M1088 逐项相同（最慢段是 m34 那条腿的尾巴）。
| `playthrough`（M1088） | **绿**：**48 段 = 34/34 里程碑 PASS**（数字见下）；新腿 `m34_ruby` 单跑 **pass 1181.5 s / 20 战 / 0 白屏**（自 `m33_national_dex` 的档起跑：真新镇 → 枯叶港 → 一岛 → Kindle Road → Mt. Ember RubyPath B5F 的 RUBY → 回一岛 PC 交 CELIO → RAINBOW PASS + `FLAG_SYS_SEVII_MAP_4567`），6 个新档进集合、plan 43 → 48 段。见 `docs/regression-m1088/notes.md`。 |
| `playthrough`（M1086） | **绿**：**43 段 = 33/33 里程碑 PASS、988 战 / 23 白屏、最慢段 779.0 s、`failed: []`**（`/tmp/m1086/parallel2/`）。本片给 `battle_loop` 加了"挑一个打得动的格"（`move_lands` + `steer_to_landing_move`，只在当前格打不动时动手），三条腿里都真的触发（seg03/06/07 的 `[move]` 行）；同时改正 M1085"幽灵免疫"的结论（STEEL 中性、塔走 `best_move`）。见 `docs/regression-m1086/notes.md`。 |
| `playthrough`（M1085） | **绿**：**43 段 = 33/33 里程碑 PASS、991 战 / 24 白屏、最慢段 790.9 s、`failed: []`**（`/tmp/m1085/parallel2/`）。本片把塔那一站接过一次（单腿/抓档都通）又摘回：并行门连红三趟在 `seg42_m33k_sea` 上，真因是**主力四招对幽灵全免疫**（NORMAL/STEEL），塔只能打在 Struggle 反伤上 —— 见 `docs/regression-m1085/notes.md` §5。落地的两个资源修复：`fuchsia_purse_top_up`（钱）与 Fuchsia 的第二处 `center_restock`。 |
| `playthrough`（M1084） | **绿**：**43 段 = 33/33 里程碑 PASS、992 战 / 24 白屏、最慢段 779.3 s、`failed: []`**（`/tmp/m1084/gates/parallel/`）。本片给捕猎团加了 PP 视野（调试面 `pp`）与"该回就回"政策（`center_restock`），现场证据是段日志里的一行 `[restock] CHARIZARD at 74% PP / 53% HP -> 115 PP (85 before)`。见 `docs/regression-m1084/notes.md`。 |
| `playthrough`（M1083） | **绿**：**43 段 = 33/33 里程碑 PASS、986 战 / 24 白屏、最慢段 778.0 s、`failed: []`**（`/tmp/m1083/parallel3/`）。本片修的是走法部件（`bfs`/`nav_to` 的 warp 终点、`face` 的 warp 动画、`step_off_warp` 的连通侧、海之洞穴东口的方向、胜利之路两架楼梯的落点常量），塔那一站**没有接线**（捕猎团的 PP 账见 `docs/regression-m1083/notes.md` §5）。单腿复跑：m33j→m33k PASS 363.3 s、m28a_route23→m28_indigo PASS 50.2 s、m33f→m33g PASS 91.0 s。 |
| `playthrough`（M1082） | **绿（复跑）**：本片动的是生成对象时的 National-Dex 闸门（`spawn_npcs` / `apply_map_onload`），电池里那趟 **43 段 = 33/33 里程碑 PASS、976 战 / 23 白屏、最慢段 791.7 s、failed []、orphans []** —— 战数/白屏与 M1081 逐项相同（骰子面没动）。见 `docs/regression-m1082/notes.md` §5。 |
| `playthrough`（M1081） | **绿**：m33 的 11 个子边界 + `m33_national_dex` 全部产出（捕捉段 954.5 s / 84 战 / 0 白屏，dex 8 → **61**），plan 43 段 / 33 里程碑；对拍 `m01…m32` 的 89 档 SAME 89 / DIFF 0。见 `docs/regression-m1081/notes.md` §7.1。 |
| `playthrough`（M1080 实测） | **37 段、32/32 里程碑 PASS**：`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、端到端 **1043.0 s**、最慢段 **755.5 s**（`seg28_m27e_seeker8`）、**872 战 / 23 白屏**、`failed: []`、`orphans_killed: []`（`/tmp/m1080/gates/parallel/first-clear-report.json`，电池里那趟 `/tmp/m1080/battery/playthrough/` 同形）。**新腿 `seg37_m32_return_to_kanto` PASS 3.2 s / 0 战 / 0 白屏**（二岛游戏厅 → 一岛港（读菜单的前一侧）→ 一岛 PC 四格 → 送船 → 红莲街头 `ReturnFromSeviiIslands`）；`seg36_m31_lostelle` **41.4 s / 26 战 / 0 白屏**、`seg34_m29_game_clear` **45.1 s / 5 战 / 0 白屏**；两条旧腿单独跑：`--from m29_game_clear --until m30_sevii_first_trip` **PASS 9.2 s / 2 战 / 0 白屏**、`--from m25_volcano_badge --until m26_earth_badge` **PASS 49.8 s / 11 战 / 1 白屏**（后者正是红莲旗标那处改动的当事人：Blaine 战后 Bill 还站在街头）。本片顺带删掉 `revealed_on_entry` 的四处双击火（二岛游戏厅的痞子 + 红莲三个旗标），见 `docs/regression-m1080/notes.md` §2.1/§2.2。
| `playthrough`（M1079 实测） | **36 段、31/31 里程碑 PASS**:`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、端到端 **714.6 s**、最慢段 **714.6 s**（`seg28_m27e_seeker8`）、**872 战 / 23 白屏**、`failed: []`、`orphans_killed: []`（`/tmp/m1079/gates/parallel4/first-clear-report.json`）。**新腿 `seg36_m31_lostelle` PASS 43.0 s / 26 战 / 0 白屏**（二岛游戏厅 → 三岛比克四战 → Berry Forest 的 HYPNO → 月球石）；两条单腿：`--from m30_sevii_first_trip --until m31_lostelle` **PASS 37.7 s / 26 战 / 0 白屏**、`--from m29_game_clear --until m30_sevii_first_trip` **PASS 8.9 s / 2 战 / 0 白屏**。联盟那条腿（seg34）**PASS 45.8 s / 5 战 / 0 白屏**。本片顺带修了两处**驱动**缺陷（都是 m29 的梯子抓出来的）：换人页被拒后原地打转/死循环（`switch_in` 改成按 `switch_msg` 换一行，目标行改读战斗自己那份队伍）、以及 m31 腿自己的等待循环认不出「升级学招」的屏幕（见 `docs/regression-m1079/notes.md` §5.2/§5.5）。
| `playthrough`（M1078 实测） | **35 段、30/30 里程碑 PASS**:`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、端到端 **1035.0 s**（35 段累计 7975.4 s）、最慢段 **762.9 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []`（`/tmp/m1078/battery/playthrough/first-clear-report.json`）。战数/白屏与 M1075/M1076/M1077 **逐项相同**：本片动到的骰子面（Safari 的每回合逃跑掷只落在 Safari 战里，分段跑的步伐绕开草丛、Safari 段更是躲着遇敌）都没落在这趟的分段骰子上。单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS 9.4 s / 2 战 / 0 白屏 / `reached ["m30"]`**。见 `docs/regression-m1078/notes.md` §4。 |
| `playthrough`（M1077 实测） | **35 段、30/30 里程碑 PASS**:`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、端到端 **1037.1 s**（35 段累计 7989.7 s）、最慢段 **765.0 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []`（`/tmp/m1077/gates/playthrough/first-clear-report.json`）。战数/白屏与 M1075/M1076 **逐项相同**：本片动到骰子的地方（`dynamic_move_view` 不抽骰、BERRY_JUICE 只在持有且过半血时消耗、AMULET_COIN 只看持有者）都没落在这趟的分段骰子上。单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS 9.4 s / 2 战 / 0 白屏 / `reached ["m30"]`**。见 `docs/regression-m1077/notes.md` §4。 |
| `playthrough`（M1076 实测） | **35 段、30/30 里程碑 PASS**:`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、端到端 **1023.4 s**（35 段累计 7938.0 s）、最慢段 **776.2 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []`（`/tmp/m1076/gates/parallel/first-clear-report.json`）。战数/白屏与 M1075 **逐项相同**：本片动到的骰子面（双打 QUICK_CLAW/FOCUS_BAND 只在持有那两件道具时抽、双打 OHKO 少一次 spread 骰、树果族只在持有对应果实时抽）都没落在本趟的分段骰子上。单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS 9.3 s / 2 战 / 0 白屏 / `reached ["m30"]`**。见 `docs/regression-m1076/notes.md` §4。 |
| `playthrough`（M1075 实测） | **35 段、30/30 里程碑 PASS**:`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`、整趟 **781.6 s**、最慢段 **782.2 s**(`seg28_m27e_seeker8`)、**846 战 / 23 白屏**、`failed: []`(`/tmp/m1075/gates/parallel/first-clear-report.json`)。本片在单/双打两侧都动了骰子面(FOCUS_BAND 的抽样从「只致死」改成「每次命中」、亮粉/熏香的命中乘算、天气招失败支、CHOICE_BAND 的物理攻与锁招),轨迹没被掀翻;单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS 9.2 s / 2 战 / 0 白屏 / `reached ["m30"]`**。见 `docs/regression-m1075/notes.md` §4。 |
| `playthrough`（M1072 实测） | 34 段、**29/29 里程碑 PASS**：`--jobs 8 --budget 700`、最慢段 **741.5 s**、整趟 **1187.1 s**、**723 战 / 18 白屏**、`failed: []`（`/tmp/m1072/gates/parallel/first-clear-report.json`）。段数/里程碑数/战斗数与 M1071、M1070 逐项相同；本片加的是"延迟招式落地那一拍的动画"（新 `Step::PlayLabelAnim` 在既有 `StrikeBeat::Anim` 闸门内跑，战斗 rng 一次没抽 —— 单腿 m21 `--from m20_silph_co --until m21_marsh_badge` **PASS 48.9 s / 8 战 / 0 白屏**、m22 `--from m21_marsh_badge --until m22_surf_hm` **PASS 745.0 s / 19 战 / 2 白屏** 也全绿）。见 `docs/regression-m1072/notes.md` §4。 |
| `playthrough`（M1073 实测） | 34 段、**29/29 里程碑 PASS**：`--jobs 8 --budget 700`、最慢段 **691.0 s**（`seg28_m27e_seeker8`）、整趟 **1159.5 s**、**723 战 / 19 白屏**、`failed: []`（`/tmp/m1073/gates/parallel/first-clear-report.json`）。段数/里程碑数与 M1072 逐项相同、战数同为 723；**白屏 18 → 19** 是分段各自的骰子差（RNG 不在存档里，B 段把接触特性的触发集合换成了原作的 `% 3` / `% 10`，那一下落在别的段上）。单腿 `--from m28_indigo --until m29_game_clear` **PASS 89.1 s / 9 战 / 2 白屏**；本片改的抽样与累计都在单打战斗里，轨迹没被掀翻。见 `docs/regression-m1073/notes.md` §6。 |
| `playthrough`（M1071 实测） | 34 段、**29/29 里程碑 PASS**：`--jobs 8 --budget 700`、最慢段 **676.3 s**（`seg28_m27e_seeker8`）、整趟 **1070.4 s**、**723 战 / 18 白屏**、`failed: []`（`/tmp/m1071/gates/parallel/first-clear-report.json`）。与 M1070 的段/里程碑/战斗数逐项相同；单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS 32.4 s / 11 战 / 0 白屏**。本片的改动全在**离线音频资产与索引**里（`assets/bgm/` + 3 个读取点），音频默认关、游戏逻辑一行没动，所以轨迹不该被掀动 —— 实测与 M1070 一模一样。见 `docs/regression-m1071/notes.md` §4。 |
| `playthrough`（M1070 实测） | 34 段、**29/29 里程碑 PASS**：`--jobs 8 --budget 700`、最慢段 **729.9 s**、整趟 **1153.4 s**、**723 战 / 18 白屏**、`failed: []`（`/tmp/m1070/gates/parallel/first-clear-report.json`）。与 M1069 的段/里程碑/战斗数逐项相同（RNG 不在存档里，最慢段与整趟是骰子差）；单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS 37.7 s / 11 战 / 0 白屏**。本片改动（BIDE 的两条边角 + CUTE_CHARM 的模数）抽样次数不变，轨迹没有被掀动。见 `docs/regression-m1070/notes.md` §6。 |
| `playthrough`（M1069 实测） | 34 段、**29/29 里程碑 PASS**：`--jobs 8 --budget 700`、最慢段 **763.0 s**（`seg28_m27e_seeker8`）、整趟 **1227.3 s**、723 战 / 18 白屏、`failed: []`（`/tmp/m1069/gates/parallel/first-clear-report.json`）。段尾 `seg34_m29_game_clear`（m29 通关那一段）**91.7 s PASS**；农场八刀各 ~9.7 分钟、m25 并成整腿一刀；单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS 37.8 s / 11 战 / 0 白屏**。M1068 那一版：最慢段 654.1 s、整趟 1050 s（`/tmp/m1068/battery2/playthrough/`），段尾 77.4 s。见 `docs/regression-m1069/notes.md` §8、`docs/regression-m1068/notes.md` §5。 |
| `playthrough_full` | `playthrough_frlg.py` 线性跑全表(**28/28**,m01–m28),最近一次实测 **2806.2 s(46 分 46 秒)、640 战 / 24 白屏**(M1064 第二轮的抓档那一趟,它同时重写了检查点集),**权威门**(一个进程、一套随机流、一条叙事;分段跑能过的段它应当也能过,反之不保证)。偶发跑;检查点集的重抓就是这条命令加 `--checkpoints scripts/playthrough-checkpoints` |
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` | 六个 ROM 逐帧对照 |
| `evolution` | `evolution_compare.py`(M865):进化过场**全场景**逐帧对照(入口 16 帧 + "What? …is evolving!" 页 + 白闪保持段 + 收尾页 = 0 px 门控;旋转段精灵面的相位差只报)。用 M863/M864 探针的 ROM 帧(`--rom`,默认 `/tmp/m863-rom`,可用 `$EVO_ROM` 覆盖);电池带 `--capture`,缺帧就现抓一次(~27 秒,见上)|

| `coverage` / `coverage_calibrate` | `verify_script_coverage.py`(含 `--calibrate`) |
| `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` | 四份语料/数据核对 |
| `move_anim` | `move_animation_differential.py --selftest`(四层：跨实现帧数 / decomp 一致性 / SFX / **visualtask 覆盖 vs 冻结基线**，见 `docs/regression-m1019/notes.md`) |
| `bgm_audit` | `scripts/bgm_audit.py`（M1056 起进电池：91 首逐首 rate/位深/循环点/**前奏** + 总量 ≤64 MiB，秒级、不依赖 mGBA/ROM；M1071 起还查 **label → 文件** 的映射：每行的 `file` 要么是自己的、要么是另一个 label 的（且那行也指向它）、共享文件的行的音频字段逐项相同、总量按**文件**只计一次，`intros:` 行从「the files hold 0.0 s」变成「the files hold 282.1 s — every intro is rendered」，见 `docs/regression-m1071/notes.md`） |
| `blocking` | `blocking_dependencies.py --out <out>/blocking_dependencies.md`(报表) |

## 1. 架构:命令驱动的 TCP debug server

对齐 pokered 的 `debug-server` feature,底座同为 `dotzuki_app::debug_server`
(CoreDebugCommand + game 侧扩展,JSON-line)。关键差异:**无头模式是纯命令
驱动**——没有驱动命令就不推进任何帧,场景的 RNG 与动画时间线完全由命令序
列决定,空闲 TCP 时间不会漂移游戏状态(pokered 用实时循环 + 同步命令覆盖,
这里更保守)。

- 协议与命令处理:`crates/firered-app/src/debug_srv.rs`
- 核心命令:状态(全量 debug_state + 对话全文/商店货单等 server-only 扩展)、
  位置、背包、旗标、NPC(含 script 标签/item/trainer/视线)、地图(逐格
  walkability 字符网格 + warp 表,供 Python BFS)、warp、按键队列、同步
  `step_frames`、`save`、`set_flag`、`give_item`
- 游戏命令:`wait_until`(同步条件步进)、`skip_dialogue`(交替 A 沿,不碰
  YES/NO)、`give_pokemon`(learnset 末 4 招)、`heal_party`、`set_money`、
  `newgame`、`capture_frame`、`get_map`
- 输入语义:排队按键按 press/release 交替消耗,每个按键呈独立上升沿
  (连按不会被边沿触发菜单读成长按)

既有设施不变:`--script` 离线重放 + `--diff` trace 比对(M264)与 mGBA
真机等价验证(M351+)继续有效;debug server 是**闭环分支**能力(读状态→
决策→再输入),离线脚本给不了的。

## 2. 内容回归(oracle 固定源 + 真实输入)

对齐 pokered content_regression MVP 的方法论:

- **预期不从重制版输出反推**——每个场景挂 `scripts/oracle_fixtures/` 的
  pret/pokefirered 固定源文件(scripts.inc/text.inc),`oracle.json` 记
  SHA-256,运行时先验完整性,被篡改即拒绝运行。
- **真实输入交互**:对话翻页/商店按键全部走 A/B/down 键队列;debug 命令
  (warp/give_item/set_money)只做文档化的前置注入。
- **证据不可覆盖**:输出目录必须为空;每场景独立存 `protocol.jsonl`(全
  请求/响应)、`observations.json`(关键状态)、`play.json`(存档)、
  `report.json`(引擎 commit + oracle commit + 计时)。
- **校准**:`--calibrate` 用同一真实交互把 POTION 预期改成 2,必须以退出
  码 1 失败——测量"该类错误能否被检出",不宣称总体召回率。

| 场景 | 固定源依据 | 检查 |
|---|---|---|
| `pallet-npc-dialogue-parity` | PalletTown text.inc | FatMan 对话逐词匹配、纯对话不动背包 |
| `viridian-city-sign-parity` | ViridianCity text.inc | 城市告示牌文本、无副作用 |
| `viridian-itemball-potion-once-reload` | ViridianCity scripts.inc `finditem ITEM_POTION` | 道具球一次性:拾取→消失→图重进→存档重启均不复现 |
| `route2-itemball-ether-stack-merge-reload` | Route2 scripts.inc `finditem ITEM_ETHER` | 已有栈合并拾取(×2→×3 不开新格)、消失持久化 |
| `mart-buy-potion-and-insufficient-funds` | items.json 价格 300 | 买 POTION 扣钱入包;钱不够 "Not enough money!" 且零状态变化;B 退出 |
| `route1-clerk-sample-potion` | Route1 scripts.inc `additem ITEM_POTION` + FLAG_GOT_POTION_ON_ROUTE_1 | 样品 POTION 一次(推销词+notice)、重复给 ComeSeeUs 原文、存档重启不复得;游走 NPC 追位交互 |
| `vermilion-gym-trash-can-puzzle` | VermilionCity_Gym scripts.inc `SetVermilionTrashCans` + TrashCan1-15 + text.inc | 进馆时电栅封死 Surge(审计同款 BFS);真实走位+按键逐筒读,每次按键后复查可达性;第一把锁→半开仍不通,第二把→放行(实测 12 次按键解开) |
| `league-endgame-ladder` | Route22/常磐道馆门禁 + 四天王脚本 | 七徽章开门 → Giovanni 实战 → 闸口放行 → 四天王/冠军五连实战 → 名人堂；铺底用 `defeat_trainer`+`give_pokemon`（documented setup），其余全真实输入 |
| `warden-hm04-gold-teeth-chain` | FuchsiaCity_WardensHouse scripts.inc `EventScript_Warden` + text.inc | 园长的胡话问句(YES/NO 行 live)→ 交金牙 → HM04 入包、金牙移除、notice 到位(教会 STRENGTH→推石→Rare Candy 由 Rust 用例覆盖) |
| `cinnabar-gym-quiz-door` | CinnabarIsland_Gym scripts.inc `EventScript_Quiz1` + `OpenDoor1` + text.inc | 门在进馆时封死(可达性 BFS 拒绝);真实走位到门牌 → 规则页翻完 → 选项行 live(`dchoice=[YES,NO]`、光标在 YES)+ 截图;答对后门洞可走(17 步) |
| `route14-twins-double-battle` | Route14 对象脚本 `trainerbattle_double`(trainers.inc) | 双胞胎视线触发必须进 **dbattle**(双打引擎),打赢后同一 trainer_id 的两人一起退役,再走一次不再触发（M379 新增第 11 例） |

实测(2026-09-10,engine 5fda11b 后工作树):首日 5 场景 × 3 轮 15/15 通过
5.5s。**M357 起为 6 场景**:探针 `route1-clerk-sample-potion` 发现的赠药
缺口按 decomp 语义修复后毕业为正式场景,6 × 3 轮 **18/18 通过 8.9s**;
校准按预期失败(退出码 1)。报告归档 `docs/regression-m356/`（首轮）与
`docs/regression-m357/`（修复后）。**M368 起为 7 场景**:新增枯叶道馆
垃圾桶谜题(审计 P0#2 其一),7/7 通过(`docs/regression-m368/`)。**M369
起为 8 场景**:新增红莲答题门(其第二半),8/8 通过,证据
`docs/regression-m369/`(含选项窗截图 `quiz-prompt.png`)。**M373 起为 9 场景**:
新增园长 HM04 链,9/9 通过(`docs/regression-m373/`)。**M376 起为 10 场景**:
新增终局链 `league-endgame-ladder`,10/10 通过(`docs/regression-m376/`)。
**M379 起为 11 场景**:新增双胞胎双打 `route14-twins-double-battle`,11/11
通过(`docs/regression-m379/`);同一里程碑给 `league-endgame-ladder` 加了
6 处 `st.battle.terrain` 断言(12/15/16/17/18/19)。

> 驱动防呆:frlg.py `ensure_binary()` 双重自检——①哈希戳:scripts/
> .debug-binary-sha 记录最近一次已知良好 debug-server 构建的 sha256,被
> 无 feature 的 `cargo build --release` 覆盖即哈希失配自动重建(实测踩过:
> 覆盖后进程秒退、用例表现为 ConnectionRefused);②mtime:crate 源码新于
> 二进制自动重建,杜绝"旧二进制测新代码"。

## 3. 主线里程碑通关基线(fresh playthrough)

对齐 pokered 的 fresh m01-m10 基线角色:**独立可达性检查**——不用 warp 拼
局部场景,从标题后的新游戏一路真实输入推进:

```
m01_boot         开场演出(操作说明/皮卡丘/大木演说/RED·BLUE 命名)→卧室
m02_starter      北出口大木拦截(原文台词断言)→实验室→CHARMANDER→桌台对手战
m03_to_viridian  妈妈治疗→Route1 穿越野战带→常磐市到达
m04_parcel       常磐商店进门触发包裹场景→OAK'S PARCEL 入包
m05_dex          返程交付大木→POKéDEX + 五颗精灵球(逐项断言)
m06_forest       常磐北门→2 号路→常磐森林→尼比市
m07_boulder      尼比道馆:BROCK 击败,灰色徽章 + TM39
m08_route3       3 号路→月见山第一层(买药 + 抓伙伴)
m09_cerulean     月见山穿越: dome 化石,4 号路,华蓝市
m11_rival        华蓝对手伏击:FAME CHECKER,24 号路打开
m10_cascade      华蓝道馆:MISTY 击败,蓝色徽章 + TM03
m12_bill_ticket  金珠桥 + BILL 的海边小屋:S.S. TICKET
m13_captain_hm01 5 号路地下通道→枯叶市→圣安奴号:HM01(CUT)
m14_thunder_badge 枯叶道馆:砍树开路 + 垃圾桶机关 + LT. SURGE,橙色徽章 + TM34
m15_rock_tunnel 6 号路地下通道→华蓝→**9 号路的两个跳台**→岩山洞(梯子三连)→紫堇镇
m16_rainbow_badge 8 号路→地下通道东西道→7 号路→彩虹市道馆:树篱砍树 + ERIKA,彩虹徽章 + TM19
m17_saffron_city 彩虹市康居大楼 1F 拿**茶**→7 号路东门(守卫把茶喝掉)→**萨哈市**(道馆门口被火箭队锁着,见 §3.1)
m18_silph_scope 回彩虹市:游戏厅海报背后的开关→**火箭队地下室 B1F..B4F**(箭阵 spin tile)→**Lift Key**→电梯→B4F 的 **GIOVANNI**→**SILPH SCOPE**
m19_poke_flute  出地下室→7 号路→地下通道→8 号路→紫堇:**宝可梦塔 1F..7F**(2F 的对手战、**6F 的幽灵要 SILPH SCOPE 才打得动**)→7F 的三个火箭队员→富士→**POKé FLUTE**
m20_silph_co  紫堇→8 号路→城门房→萨哈市(中心 + 商店)→**彩虹百货 5F 的 X 物品**→**西尔佛公司 1F..11F**(Card Key、3F/9F/11F 的卡钥匙门、9F 的免费床、**7F 的对手战**、**11F 的 GIOVANNI**)→社长的 MASTER BALL→出楼(街上八个火箭队消失、市民回来)—— **M1043 已绿**:两次单腿 **PASS(71.7 / 71.6 s)**、抓档 **38 档**、并行 **20/20**,见 `docs/regression-m1043/notes.md` §8
m21_marsh_badge 萨哈市→**道馆大门(火箭队没了之后才开)**→**传送阵迷宫**(两趟:七个训练家一趟、SABRINA 一趟)→SABRINA 击败→**沼泽徽章 + TM04**—— **M1044 已绿**:单腿 **PASS ×2**、抓档 **21/21 / 42 档**、并行 **21/21**,见 `docs/regression-m1044/notes.md` §1/§3
m22_surf_hm 萨哈市→8 号路→紫堇镇(治疗 + 补药)→**12 号路的门房**→**卡比兽 (14,70):POKé FLUTE 唤醒 + L30 野生战**→回门房重载地图(端口打完不摘对象,见下)→12→13→14→15 号路(**15 号路穿门房**陆路)→紫堇市→**狩猎地带 ¥500 / 30 球 / 600 步**→CENTER→EAST→NORTH→WEST(进 WEST 走 NORTH 区**西口**——西区的两半只在高差悬崖上相接,东口那半到不了神秘小屋)→**神秘小屋的服务员给 HM03 Surf**(errand 在 `m22d_safari` 切点之后,腿的 tail)—— **M1050 已绿**:单腿 **PASS ×2(210.9 / 747.4 s,21 / 19 战、0 / 2 白屏)**、抓档 **22/22 / 47 档(2284.5 s、521 战 / 21 白屏)**、并行 **m22 两段全绿**(seg10 185.3 s / seg11 149.9 s);那 11 格的定性(驱动模型:选错门 + 规划器缺高差层)、逐格表与 Silph 那一段的并行红点见 `docs/regression-m1050/notes.md`。
m23_soul_badge 神秘小屋→**狩猎地带原路出园(West→North→East→Center,逆向 m22 的四口,全部 `elev_aware`)→入口屋(**M1054 起是原作自己的出园戏**:提前出园先问一句、答 NO 回垫、答 YES 收回 SAFARI BALLs 并走下计数器行)→FuchsiaCity**→**紫堇的中心 + 商店**(治疗 + 补药)→**紫堇道馆:隐形墙迷宫 53 步(metatile 642,collision=1、behavior 0,没有显形机制)→(7,14) 面北→KOGA**→**粉红徽章(Soul Badge)+ TM06**—— **M1053 已绿**:单腿 **PASS ×2(30.5 / 31.3 s,11 / 11 战、0 / 0 白屏)**、抓档 **23/23 / 51 档(2148.4 s、537 战 / 22 白屏)**、并行 **23/23**(新段 seg13 26.2 s);隐形墙的定性与入口屋那个端口缺口见 `docs/regression-m1053/notes.md`。**M1054 把那个缺口补上了**:出口戏/`TimesUp` 走原作数据(单腿 PASS 30.8 s、并行 23/23,见 `docs/regression-m1054/notes.md`)。
m24_secret_key 紫堇的 House2 拿 **GOOD ROD**(他先问一句)+ 商店(卖掉两枚这只队伍永远不会教的 TM 换钱)==> **19 号路沙滩钓鱼**(城里两口塘都是墙围死的、站不到水边;GOOD ROD 的槽位是 HORSEA 60% / MAGIKARP 20% / KRABBY 20%,MAGIKARP 学不会 HM03 就打完重钓)==> 鱼在队伍页学 **HM03 Surf**==> 沙滩朝南用 HM03 站上水面(**本片是第一次在户外用 Surf**,徽章门 `FLAG_BADGE05_GET` + 面前是水且脚下 elevation 3)==> **19 号水路南** ==> **20 号路东海**(两片海水被 ROM 自己的海岩隔开,不连通)==> 岛北岸上岸、徒步到海之洞穴**西口 (60,8)**==> **海之洞穴 1F->B1F->B2F->(24,8) 洞下 B3F->水道(静水布局)->(25,14)/(25,15) 出水口->(31,16)->B2F->B1F->1F->东口 (72,14)**(B3F 的 (28,14) 是 `MB_IMPASSABLE_NORTH`,从水面上不去;全程不需要 STRENGTH)==> Route 20 西海 ==> **红莲镇**(中心 + 商店)==> **宝可梦大宅**:1F->2F->3F 石像(flag 立)->3F 洞回 1F->(25,27) 下 B1F->(24,29) 石像(flag 落)->(27,5) 石像(flag 立)->(5,6) 面向下拿 **SECRET KEY**;红莲道馆留给 m25 —— **M1055 已绿**:单腿 **PASS ×2(55.9 / 46.3 s,11 / 11 战、0 / 0 白屏)**、抓档 **24/24 / 57 档(2162.6 s、554 战 / 22 白屏)**、并行 **24/24(590 战 / 13 白屏、最慢段 274.3 s、墙钟 275.1 s;新段 `seg14_m24_secret_key` 51.4 s / 11 战 / 0 白屏)**;Surf 的三个实测数字(水上一格 **16 帧**、上岸是 **32 帧**的 special 跳、三条水路的水面表全是 **TENTACOOL L5..40**)与 B3F 那格"网格看不见的方向性挡格"见 `docs/regression-m1055/notes.md`。
m25_volcano_badge 大宅的**雕像状态机再走一遍**出去:B1F (27,5) 雕像按下来(flag 落,(33..35,20..21) 整行变地板)→ 南半走到 (24,29) 雕像再按上去(flag 立,1F 的 OnLoad 重放它那组)→ **(33,29) 楼梯 → 1F (25,27) → 东门 (34,33) → 红莲镇 (8,3)**(1F 楼梯那一半与正门那一半本来就不通,东门是那个口袋唯一的出口)==> **红莲中心治疗 + 商店**(买 3 瓶 HYPER POTION)==> **红莲道馆:门要 SECRET KEY 才开**==> 六道**答题门**按房间顺序:门 1 故意答错(**QUINN** 的 GROWLITHE/VULPIX/NINETALES L36 一场)开门、其余五扇答对("You're absolutely correct!")==> 出馆回中心治疗(门的旗标 `FLAG_CINNABAR_GYM_QUIZ_*` 会让门再开着)、包里那枚 **X ATTACK** 花在战斗第一回合==> **BLAINE(WIN)**:GROWLITHE/PONYTA/RAPIDASH/ARCANINE L40..47 → **火山徽章(第 7 枚)+ TM38** —— **M1057 已绿**:单腿 **PASS 110.9 s / 2 战 / 3 白屏**、抓档 **25/25 / 60 档(2343.0 s、556 战 / 22 白屏)**、并行 **25/25(592 战 / 16 白屏、最慢段 266.9 s、墙钟 328.1 s;新段 `seg15_m25_volcano_badge` 108.7 s / 2 战 / 3 白屏)**;出大宅那条"两翻"走法(1F 的 121 → 225 格分量)、答题门的题面/答案表与**端口一处真 bug(IMPRISON 判错招表,已修)**见 `docs/regression-m1057/notes.md`。
m26_earth_badge 红莲的岛上戏(**BILL 的 One Island 那场**,答 NO:他进宝可梦中心、`VAR_MAP_SCENE_CINNABAR_ISLAND=2`)==> 红莲中心 + 商店(买 5 瓶 HYPER POTION)==> **红莲北面的水道骑上去**:Route 21 South 50 行 → North 50 行 → Pallet Town 的南湾 → 上岸(草地 (8,10))→ (12,2) → Route 1 → **常磐市 (23,39)**(中心治疗 + 商店补 3 瓶 POTION/1 瓶 ANTIDOTE)==> **常磐道馆**:门是 (36,10) 的 `MB_WARP_DOOR`,门前的 coord 行由 `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR` 武装,而那个 var 由地图 OnTransition 的 `TryUnlockGym` 按**徽章 2..7**(不查徽章 1)推到 1 —— 七枚齐,门是开的==> 馆内**旋转箭头房**:右侧内线上到 (15,7)(WARREN 的视线,一场)==> 中房 (13,10) → (15,10) → x=15/16 缝 → row 6/7 西行 → **x=10 竖井**(唯一去馆主那一半的路)上到 (10,5) 触发 **TAKASHI** 的视线(他走到 (10,4),**把 (10,2) 空出来**)==> 退回入口 → (19,14) 的 `MB_SPIN_UP` → (19,3) → (19,2) 的 `MB_SPIN_LEFT`(stop 格 (11,2))→ **row 2 往西穿过空掉的 (10,2)** → x=7 竖井下 → row 6 西 → (1,6) 上 → (2,3) 面北==> **GIOVANNI(WIN)**:RHYHORN 45 / DUGTRIO 42 / NIDOQUEEN 44 / NIDOKING 45 / RHYHORN 50(他带 2 瓶 HYPER POTION + 1 瓶 FULL HEAL)→ **大地徽章(第 8 枚)+ TM26**,胜利链还写 `FLAG_HIDE_MISC_KANTO_ROCKETS` 与 `VAR_MAP_SCENE_ROUTE22=3` —— **M1059 已绿**:单腿 **PASS 33.6 s / 11 战 / 0 白屏**、抓档 **26/26 / 63 档(2546.6 s、567 战 / 24 白屏;父代理在修掉"白屏后醒在中心"那条断言后重抓)**、并行 **26/26(603 战 / 16 白屏、最慢段 274.6 s、墙钟 340.7 s;**16 段,**新段 `seg16_m26_earth_badge` PASS**)**;馆门的判据(徽章 2..7,不查 1)、箭头逐格表、Giovanni 的队伍与**三处端口 vs 原作的偏差**(箭头滑行只推一格、馆员落脚点不进存档、门的两套判据)见 `docs/regression-m1059/notes.md`。
m27_strength 常磐出馆(17,21 朝下按 (17,22) 的 `MB_SOUTH_ARROW_WARP`)→常磐中心+商店→**2 号路/常磐森林**(m06 的 `cross_forest`,方向上就是 m06 那趟)→尼比(中心治疗)→**3 号路→月见山东穿**(1F→B1F 西半→B2F→B1F **东半**→4 号路;两半只经 B2F 相连)→4 号路的**单向跳台 (76,9)**→华蓝(中心+商店)→**被抢的那栋 House2 的后墙洞**(m13 那条路,不砍树)→城南条→**5 号路→南城门房→萨哈市北门**→萨哈中心→**8 号路→紫堇镇**(中心+商店)→**12 号路北门房的绕行→12/13/14/15 号路→紫堇市**(中心治疗)==> 狩猎地带 ¥500 / 30 球 / **600 步**:CENTER→EAST→NORTH→**西口 (10,34)/(11,34)**→WEST (31,5)→沿 x=31 的走道南下 **11 步**拿**金牙 (28,14)**(`finditem ITEM_GOLD_TEETH`)→原路出园(West→North→East→Center,**出门时还剩 69 步**,走的是"提前出园"那扇门)→**园长的家 (33,31)**:胡话问一句 + 金牙交出去 → **HM04**==> **实测推石**:HM04 教给主力(忘掉 EMBER)+ 队伍页用 STRENGTH(`FLAG_SYS_USE_STRENGTH`)→园长家 (11,6) 的石头**一按推到 (10,6)**(朝向 left、玩家落 (11,6)、落点进 `boulder_moves`)→壁龛 (11,5) 的 **RARE CANDY** —— **M1063 已绿**:单腿 **PASS 233.5 s / 43 战 / 0 白屏**、抓档 **27/27 / 68 档(2784.2 s、598 战 / 23 白屏)**、并行 **27/27(648 战 / 20 白屏、最慢段 287.0 s、墙钟 340.3 s;新增 `seg20_m27a_road` 191.7 s / `seg21_m27d_warden` 26.1 s / `seg22_m27_strength` 1.5 s)**;路线选择(飞空没 HM02、海路不做)、推石的原作规则逐条对照、金牙那口球的单口可达性、**海之洞穴 B1F/B2F 石头被 Route 20 的重置藏起来**(作业单点的那两块不在图上)与 600 步的逐跳账见 `docs/regression-m1063/notes.md`。
m28_indigo 紫堇的园长家出发→**海路回家**(19 号沙滩/19 号水路南→20 号路东海→**海之洞穴四层**→红莲镇上岛→**红莲中心 + 商店**:卖掉 TM26/TM38/RARE_CANDY 换钱、买 4 HYPER POTION + 1 REVIVE + 4 MAX REPEL)→**21 号路南北两段冲浪**→真新镇→1 号路→**常磐市**(中心治疗、商店 9 POTION)——这是 m28a_road==>**22 号道路东半西行到栅栏行 (33,5)**:八枚徽章在手的**晚场对手**(SQUIRTLE 线:PIDGEOT 47 / RHYHORN 45 / GROWLITHE 45 / EXEGGCUTE 45 / ALAKAZAM 47 / BLASTOISE 53,六只;2 发 X ATTACK 前置 + `revive/follow_lead/avoid_disable`)→回常磐补药→池塘北岸 (22,7) 冲浪过池塘→**西门房 (7,2) 的 Boulder Badge 检查**→**23 号道路**:湖上两道门要冲浪、七位警官各查一枚徽章(`VAR_MAP_SCENE_ROUTE23` 1..7)→走到**冠军之路洞口 (5,29)**——这是 m28a_route23==>**冠军之路**:1F 推石上 (20,16) 按钮开 (12,14)/(12,15)→(12,20) 口袋横穿箭号垫子→2F (6,17) 石头上 (2,19) 开关开 (13,10)→3F 岭上 (32,5) 石头 33 推上 (7,7) 开关开 (12,12)/(12,13)→南区 (33,18) 石头推进洞、玩家跟跳落 2F (34,19)→掉洞揭示的 (33,19) 石头向西 19 推上 (14,19) 开关开 (33,16)/(33,17)→2F (35,17)→3F 东口袋→(38,10) 落回 2F 东室→(47,12) 出门到 Route 23 (18,28)——这是 m28b_victory==>**Route 23 北段迷宫**→IndigoPlateau_Exterior→**联盟宝可梦中心 1F**(护士 (13,10)、站 (13,12) 朝上治疗)——**M1064 已绿**:单腿 **PASS(238.3 s、15 战、11 白屏;11 次白屏全在晚场对手那一场)**、线性抓档 **28/28 / 72 档(2806.2 s、640 战 / 24 白屏)**、并行 **28/28(648 战 / 25 白屏、最慢段 285.4 s、墙钟 356.4 s;新增 `seg23_m28a_road` 33.9 s / `seg24_m28a_route23` 87.0 s / `seg25_m28b_victory` 108.4 s / `seg26_m28_indigo` 2.0 s)**;两轮的账见 `docs/regression-m1064/notes.md`——第一轮:1F 死锁(按钮石停在 nook、岩墙按 var 重建 ⇒ 北上无路)⇒ **照原作收窄 `boulder_moves`**(每次载图重抄模板,推只活一次拜访,`game.rs:28941`)+ **箭号 warp 修成有方向的**(`TryArrowWarp`,`game.rs:31555`);第二轮(抓档):冠军之路的死因是**洞里推石 lane 的野生消耗**(24 场全打、0 训练家、170 HP + 9 瓶 POTION 的续航被 350 HP 的账吃光)⇒ 洞内 walk/lane 全部 **`flee=True` + `flee_trainer`**(野生逃、视线锥里的训练家带瓶子按 boss 房那套打),洞再没白屏过;晚场对手那道骰子关(实测第 8–12 次才过)留给后续。

**m29_game_clear 没做成（M1065 结的账）**：这一片的目标是四天王（LORELEI L52-54 / BRUNO L51-56 / AGATHA L53-58 / LANCE L54-60，全部 iv 250，每人两瓶 FULL RESTORE）+ 冠军（SQUIRTLE 线的 `TRAINER_CHAMPION_FIRST_CHARMANDER`，PIDGEOT 59 / ALAKAZAM 57 / RHYDON 59 / EXEGGUTOR 59 / GYARADOS 61 / CHARIZARD 63，iv 255）→ 殿堂 → credits → 回真新镇。**结构已经修通**（联盟四间房的 map script 改由数据接管、`DoWhiteOut` 补上 `EventScript_ResetEliteFourEnd`，见 `docs/regression-m1065/notes.md` §3），**但账结不了**：入口的 `m28_indigo` 存档只剩 **¥1,808**，而联盟中心自己的货架（`IndigoPlateau_PokemonCenter_1F_Items`：FULL_RESTORE ¥3000 / MAX_POTION ¥2500 / REVIVE ¥1500）是唯一买得到的柜台——**X 道具全卡洛斯只有满金市百货 5F 一家**，而从高原出门必须先南穿冠军之路，实测 2F 东室→(35,17) 被岩墙挡住、2F 两个开关在岩墙另一侧（进 23 号道路时 `Route23_OnTransition` 把四个 `VAR_MAP_SCENE_VICTORY_ROAD_*` 归零），**出门补货这条路是环**。量到的仗：`X_ATTACK x3` + FULL_RESTORE 时 **LORELEI 胜（喝 9 瓶）、BRUNO 胜（喝 4 瓶）**，不带 X 道具时 LORELEI 就白屏——X 道具是这条腿的胜负手，而它买不到。数字与探针见 `docs/regression-m1065/notes.md` §2。引擎改动之后的回归：单腿 `--from m27_strength --until m28_indigo` **PASS 222.9 s / 15 战 / 11 白屏**、并行门 **28/28（648 战 / 25 白屏、最慢段 281.0 s、整趟 348.3 s）**、内容回归 **40/40**。

**m29_game_clear 仍然没做成（M1066 的账）**：M1066 又补了两处**引擎缺口**（见
`docs/regression-m1066/notes.md` §2）：`X_DEFEND` 在战斗里是空条目（表里写成
`X_DEFENSE`，真 id 是 `X_DEFEND`，用了不消耗也不生效——已修 + 单测），以及**四间房
的房主对话根本不跑房主自己的脚本**（派发对 `trainerbattle_no_intro` 的
`object_event_script` 返回 None，于是按 A 只开一场战斗，`setflag FLAG_DEFEATED_*` 与
`OpenDoor` 一句都不跑，**北门永远是 `#`：走过门的天梯一步都走不了**——内容回归在
房间之间是 `warp`、单测是 `teleport`，所以一直没暴露）。修完之后**天梯真的能走了**
（探针实测：从联盟中心走进 LORELEI 房 → 入场戏 → 打倒 → `FLAG_DEFEATED_LORELEI`
落、(6,2) 从 `#` 变可走 → BRUNO 房 → AGATHA 房）。**但账还是结不了**：这一条腿是
没有补给的连战，一次干净通过实测要 **~20-25 瓶 HYPER POTION + ~12 发 X 道具**
（LORELEI 5 瓶 + 4 发、BRUNO 3 瓶 + 4 发、AGATHA 10 瓶；冠军房 6 只再 ~10 瓶），
而整条路（m26 的 ¥7,392 本金 + 卖 TM26/TM38/RARE_CANDY ¥6,650 + 冠军之路三颗球
¥5,400 + 晚场对手 ¥1,908 − 路上药钱）**上限只有 ~¥20,000-22,000**——**差 2-2.5 倍**；
白屏重试只会更贵（每次 attempt 都自己花 ~10 瓶，探针那一路烧了 ~50 瓶才走到 LANCE）。
m29 的腿（`league_*` + `m29_game_clear`，含 `m29a_lorelei`..`m29d_lance` 四个子边界）
已经写好并在探针里验证过结构，**但没有登记进 `MILESTONES`**（登记进去抓档与并行门
会直接红）；启用清单与"下一步最便宜的是 VS SEEKER 刷钱"（Route 8 的 GAMER RICH
¥2,160/轮、Route 13 的 BEAUTY SHEILA ¥3,528/轮，m27 顺路）见该 notes §3.4/§4。

**M1067：VS SEEKER 刷钱腿进主线；m29 又修掉三个引擎缺口，**仍然没登记（这次是量出来的
预算墙）**：m27 现在带两个新子边界——`m27ea_item`（枯叶市宝可梦中心 1F 的女人给
`VS_SEEKER`：`FLAG_GOT_VS_SEEKER` + `giveitem`，脚本在 runnable 集里、通用派发直接跑）
与 `m27e_seeker`（Route 13 的 **BEAUTY SHEILA**：基础战 ¥2,088 + 6 轮
`BEAUTY_SHEILA_2` × **¥3,528**，充能道是她南边那条 row-11 走廊——`(33,11)` ↔
`(62,11)`，用道具在 `(36,11)`：六格远、在八格标记以内又在两条视线以外；农场实测
**一轮 ~60 s**）。这一片的三个引擎缺口（都带单测）：①`special
Script_TryGainNewFanFromCounter` 没实现 ⇒ **LANCE 的房主脚本整条被挡在 runnable 之外**
（`setflag FLAG_DEFEATED_LANCE` + `OpenDoorLance` 就在它后面，天梯最后一格走不过去）；
②`special GetStarterSpecies` 没实现 ⇒ **冠军房的 `OnFrame` 入场戏整条被挡**（玩家从
LANCE 的房门进来站 collision=1 的入场台），而端口原来挂在 `STORY_TRAINERS` 上的手写替身
硬编码 `CHAMPION_FIRST_CHARMANDER`、打错了队（存档 `VAR_STARTER_MON=2`，脚本该选
水箭龟线）；③`check_sight_trainer` 让**被标记的已败训练家在视线里重新挑事**——原作
`CheckTrainer`（src/trainer_see.c:105-116）对已败训练家第一行就 `return FALSE`，这条
端口发明让 Route 13 的农场在两条视线之间无路可走。修完**天梯→冠军房→殿堂→credits
的真实路径全部走通**（殿堂那场戏按原作 `EventScript_ResetEliteFour` 清掉五个
`FLAG_DEFEATED_*`，收尾断言改读 `hof` / `FLAG_SYS_GAME_CLEAR` / credits）；`app 1570 ->
1571`（新增 `lance_rooms_script_sets_the_flag_and_opens_the_door`，改写 4 条冠军相关旧测）。
**m29 仍然没进 `MILESTONES`**：探针从 `m28_indigo` 起跑、直接塞钱塞道具，30 / 60 / 99 /
120 瓶 HYPER POTION 四档全部倒在 LANCE 或冠军房前（99 瓶那档到了冠军房、L70、剩 11 瓶；
120 瓶那档 8 次白屏、剩 44 瓶）——一次干净通过 ~35-50 瓶（¥45,000-60,000），每次白屏
`EventScript_ResetEliteFour` 又把天梯整条重置、重试要重付一遍四间房，补齐要 **~25-35 轮
刷钱（25-35 分钟墙钟）**。逐条账、四个探针的原始数字与下一片的三个候选见
`docs/regression-m1067/notes.md` §4。

**m31_lostelle（M1079 开线）**：后日谈第二段，从 m30 的档（一岛 PC，陨石 + Tri Pass 在包里）
起跑，六站一条线：**一岛港的水手菜单**（`EventScript_ChooseDestFromIsland` 的 `multichoice`，
行 0 = TWO ISLAND）→ `TwoIsland_Harbor (8,5)`；**二岛游戏厅**（一进门 `OnFrame` 行 0 就开演：
Daddy 踱步、五段台词、痞子 `addobject`/`removeobject`、`clearflag FLAG_HIDE_THREE_ISLAND_LONE_BIKER`、
`VAR_MAP_SCENE_THREE_ISLAND = 2`）；**再走一次菜单**（二岛的行 1 = THREE ISLAND）；
**三岛的两条 tile 行**（y=27 先开争执戏 → var 3，y=26 再开四场 `trainerbattle_no_intro`
（BIKER GOON / _2 / _3 / CUE BALL PAXTON）→ `fadescreen` 撤走七人 → var 4）；
**Bond Bridge 西去到 Berry Forest**（该图 OnTransition 的 `setescapewarp` 指回 Bond Bridge (12,6)，
路上十棵 CUT 树由 `cut_if_blocking` 就地砍），Lostelle 的两段台词 → 野生 **HYPNO L30**
（`setwildbattle SPECIES_HYPNO, 30` + `dowildbattle`）→ IAPAPA BERRY → `FLAG_RESCUED_LOSTELLE` +
两个 home 旗标 → `warp MAP_TWO_ISLAND_JOYFUL_GAME_CORNER, 6, 6`；
**重逢（OnFrame 行 2，var → 3）与 Daddy 交陨石** → MOON STONE 入手、
`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F = 2`。**没有子边界**（与 m30 同一理由：从踏上二岛
那一刻起每一步都是地图自己开演的过场）；plan 里它占 1 行（35 → **36** 段 / 30 → **31** 里程碑）。
**实测**：单腿 `--from m30_sevii_first_trip --until m31_lostelle` **PASS 45.0 s / 26 战 /
0 白屏 / `reached ["m31"]`**（`/tmp/m1079/gates/leg/`），旧腿 `--from m29_game_clear --until
m30_sevii_first_trip` **PASS 8.9 s / 2 战 / 0 白屏**（`/tmp/m1079/gates/oldleg/`）；内容用例
`sevii-lostelle` PASS（2.8 s）。**这六站现在全是数据自己的脚本**：命令面 +5、special 面 +9、
`run_coord_script` 接上 `ThreeIsland` 与 `OneIsland_PokemonCenter_1F`；三岛四行 STORY_TRAINERS、
五处手写戏（Lostelle×2 / Daddy / AntiBiker×2）与两条免票免菜单的替身航线（一岛港→二岛港、
二岛港→三岛港）**删除**，所以"坐船"只能走 Tri Pass 菜单。覆盖：对象 runnable 1235 → **1238**
（+3）、非可跑缺口 15 → **12**、地图脚本 runnable 185 → **192**（六条真从数据跑；Dunsparce 隧道
那条留在端口自己的装载路径上，`MAP_SCRIPTS_HAND_WRITTEN` 记了理由）。见
`docs/regression-m1079/notes.md`。

**m30_sevii_first_trip（M1074 开线）**：通关之后的第一趟七岛行——
**真新镇海岸 (8,16) 冲浪**→21 号路南北两段（m26 那条水路的反向）→**红莲镇北水道 (5,4)**
上岸→红莲宝可梦中心：**BILL 的「Ready to sail to ONE ISLAND?」答 YES**（他站 (11,5) 柜台后，
从 (10,5) 隔柜对话；三向 exit movement 由 `VAR_FACING` 挑，`setvar
VAR_MAP_SCENE_CINNABAR_ISLAND_2, 1` + `clearflag FLAG_HIDE_CINNABAR_BILL` + 两人一起 warp
出去到 (14,11)）→红莲街头的 `OnFrame` 行自演（`FLAG_TEMP_2` 已由 OnTransition 置上，
船就停在岸边）→**渡轮**（`EventScript_SetSail` → `fadescreen` + `special
DoSeagallopFerryScene`，端口 160 帧的船戏，`sSeag` 靠 `OneIsland_Harbor (8,5)`）→
**一岛港**（OnWarp 转身 + OnFrame 走三段、`VAR_MAP_SCENE_ONE_ISLAND_HARBOR` 1→2，
`warp MAP_ONE_ISLAND, 12, 18`）→**一岛户外**（OnFrame 2→3：BILL「Let's go see CELIO」、
两人走到中心门口、`opendoor 14,5`、进门 warp 到 (9,9)）→**一岛 PC 的 `MeetCelioScene`**
（OnTransition 把 BILL 停 (9,8)、CELIO 停 (15,6)；OnFrame 读数 0 开演：两段走位、五段台词、
冠军口径（`FLAG_SYS_GAME_CLEAR`）→ `msgreceiveditem` METEORITE + `additem` →
`giveitem_msg` TRI PASS → TOWN MAP 页 → `setflag FLAG_SYS_SEVII_MAP_123` →
`setflag FLAG_SYS_PC_STORAGE_DISABLED` → `setvar VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F, 1`）。
**没有子边界**：从渡轮靠岸到初会结束，每一步都是地图自己按 var 开演的过场
（港口 `OnFrame` → 户外 `OnFrame` → PC `OnFrame`），切点无论放哪都落在"下一场戏已经
开演"的瞬间 —— 抓档的 `settle_field` 会把它翻完再存（切点抓到的其实是初会之后的
状态），放在初会之后又会让续跑的段无事可做。m30 于是是**一段**，唯一存档是里程碑
自己那份；plan 里它占 1 行（34 → **35** 段 / 30 里程碑）。**M1074 已绿**：单腿
`--from m29_game_clear --until m30_sevii_first_trip` **PASS（8.4 s、2 战、0 白屏、
`reached ["m30"]`）**，内容用例 `sevii-first-trip` PASS（1.0 s）；登记四处
（`MILESTONES`/`MILESTONE_FNS` + `playthrough-plan.json`：34 → **35** 段 / 30 里程碑）。
**真档上的证据**（2026-10-05 13:02）：`--from m27e_seeker8 --until
m30_sevii_first_trip` **PASS 370.8 s / 16 战 / 0 白屏 / reached ["m27","m28","m29","m30"]**
—— 从农场最后一档起跑，把 m27 的柜台、m28 的 22/23 号路与冠军之路、m29 的整条联盟梯子
（首轮全过、`GAME CLEAR` + `hof 1` + continue warp 落 Pallet Town (4,8)）与 m30 的自跑链
（BILL→渡轮→一岛→CELIO 初会）在**一个进程**里一次走完（`/tmp/m1074/gates/tail1.log`）。
**整趟真档上的证据**（2026-10-05 19:00，take-17）：**单链抓档 exit=0 / PASS —— 30/30
里程碑 + 全部子边界、885 战 / 38 白屏 / 10330.0 s**，其中 m29 写档
`m29_game_clear` `7ce545705504`（Pallet Town (4,8)、`hof 1`、`FLAG_SYS_GAME_CLEAR`）、
**m30 `m30_sevii_first_trip` `88ab6043d899`**（METEORITE + TRI PASS +
`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 1`）；对拍（vs 抓前 86 档快照）全绿：
new 87 档、`UNEXPECTED` 0、`missing` []、`added ['m30_sevii_first_trip']`
（`/tmp/m1074/gates/capture17.log`、`/tmp/m1074/gates/chain17.status`）。
**片尾那一步也归位了**：roll 结束时玩家落在 **continue warp**（Pallet Town (4,8)）——
`CB2_Credits` 的最后一拍是软复位 + Continue（`src/credits.c:745-750` +
`src/overworld.c:1706-1712` + `post_battle_event_funcs.c:31-33`）；这不是风格问题，是
**本仓库 Route 23 从联盟往南走不通**（北迷宫唯一的南向出口是冠军之路的单向落洞，
BFS 实测从 (11,0) 可达 222 格、到不了 y=33 以下），m30 只能从"存档继续"的位置起步。
原作链、两处顺带对齐（`FLAG_GOT_RUBY` / `FLAG_RECOVERED_SAPPHIRE`）、票从 Celio 搬到
**名人堂**（`post_battle_event_funcs.c:53-63` 的 rev-0xA 块）与遗留见
`docs/regression-m1074/notes.md`。

**m22 的 12→15 路改成"逃野生"姿势（M1074）**：`road_to_fuchsia` 新增 `flee` 形参，
m22 的 `to_fuchsia` 传 `flee=True`（草丛的野生战逃跑、视线锥里的训练家照打），
m22 的梯子 3 → 5。起因是抓档 take-4 在这条路白屏三次（`docs/regression-m1074/notes.md`
§6.2：钱在 m20/m21 的梯子上烧光，然后 15 个训练家 + 四个路由的草丛把队伍耗死）；
修后 `--from m22a_route12 --until m22_surf_hm` **PASS 503.2 s / 14 战 / 1 白屏**。

**m22 的 12→15 路补第三处（M1074）**：`road_to_fuchsia(..., flee=True)` 的
视线锥训练家战改用 `ROAD_GAUNTLET_OPTS = {"revive": True, "follow_lead": True}`
（野生仍逃）—— 主将在长路上中途升级会让默认的瓶子规则停止喝药（M1062 的
`follow_lead` 账），这正是"袋里还有 6 瓶却打光"的形状；同档重跑
**PASS 209.0 s / 15 战 / 0 白屏**（修前 503.2 s / 1 白屏）。

**m25（BLAINE）的梯子加长（M1074）**：`attempts` 12 → 24。抓档 take-6 在这里用尽
12 次：前 ~5 次有答题门的奖金和瓶子，每次白屏都把整只钱包罚光，第 6 次起裸打，
12 次用完就抛白屏（11:50 那趟改动前同款配置赢过，是骰子）。红莲买不到 X 道具
（满金市 5F 是唯一货架），所以这条腿能动的只有梯子长度。修后
`--from m24_secret_key --until m25_volcano_badge` **PASS 35.3 s / 2 战 / 0 白屏**。
逐条见 `docs/regression-m1074/notes.md` §6.3。

**m25 的"抽签仪式"（M1074）：本端口的战斗骰子是 draws 的函数**。`rng` 用**常量种子**
（`EncounterRng::new(0x1F2E3D4C)`，`game.rs:14178`）+ GBA LCG 每 draw 前进一格，而战斗的
种子是开打时从它抽的（`self.rng.next(0xFFFF_FFFF)` → `Battle::new(..., seed)`，
`game.rs:28397/30943`）⇒ **一场仗的骰子只取决于"在它之前抽了多少次"**。于是抓档端到端
确定性（六趟抓档逐档 sha256 相同）、同一梯子的结构相同的尝试**重放同一串骰子**
（m25 连输 24 次），而**帧/idle 完全没用**（实测 `g.step(900)` 与 `g.step(0)` 同结果）。
只有 battle / fishing / 水上一格（`roll_water`）会抽；镇/馆里走路不抽
（`encounters.rs:275-277` 提前返回）。修法：m25 的梯子从第 2 次尝试起在红莲北岸
**钓 `2×attempt+1` 竿**（每尝试一个独立的 draws 状态）。实测（同档新进程探针）：
`casts=0/1/12` 赢、`2/4/6/8/10` 输 ⇒ **每换一次 draws 约 3/8 赢面**；第一版
`1+attempt%3` 只有 3 个状态循环，连输 11 次（正常）。逐条见
`docs/regression-m1074/notes.md` §6.5/§6.6。

**抓档自检的口径改了（M1074）**：`capture_checkpoint` 的"这道档动没动"原来比**字节数**
（"与上一档同尺寸就是没动"），2026-10-04 那趟抓档死在它的盲区上 —— `m20_silph_co` 与
`m20d_giovanni` 都是 **24167 字节**，可内容明明动了：`map` 从 `SilphCo_11F` 走到
`SaffronCity`（两个名字都 11 字符）、`(9,10)` → `(33,31)`、朝向 1 → 0、party 也不同。
现在改成 **内容指纹**：`checkpoint_fingerprint` = 存档 JSON 去掉每帧都在动的计数器
（`play_frames`/`total_steps`/`ledges_hopped`/`vs_seeker_steps`/`game_stats`/
`escape_warp`/`repel_steps`/`safari_steps`）后 `sort_keys` 取 sha256，里程碑要求它
与上一档**不同**（子边界照旧豁免；写入检查 `before != after` 保留）。不是"比上一档的
sha256" —— 存档每次 save 都带帧钟，那样写等于永远通过。验证：旧档全集 86 个档按抓取
顺序配出的 29 对里程碑**零碰撞**、m20 那对放行、`--until m03_to_viridian` 的真抓档冒烟
PASS。逐条见 `docs/regression-m1074/notes.md` §5.5。

**柜台的 99 上限：买法要分块（M1074，take-15 的教训）**：本端口商场的数量行走位上限是
**99**（`ShopMenu` 的数量行，`game.rs` 的 `(money / price).min(99)` 是同一个口径）。
`shop_buy(item, qty)` 是把数量**走到 qty** 再确认的，qty > 99 时走位永远锁不上、钱一分不动
（`bought 0xX_ATTACK, wanted 100 (money 74432 -> 74432)`，take-15 就死在 Celadon 5F 的
X 柜台）。规矩：**任何一次买超过 99 件的调用都要按 `MART_MAX_PER_BUY`（99）分块**；
`saffron_mart` 的 HYPER 从 M1068 起就这么做，`celadon_x_items` 的三行
（X_ATTACK/GUARD_SPEC/X_DEFEND）在 M1074 补上 —— n ≤ 99 时仍是**同一次**
`shop_buy`，所以 m20 的梯子与 m27 以前的买法一个字节都没动。逐条见
`docs/regression-m1074/notes.md` §6.9。

**写档自检里"字节没动"的那一处例外（M1074，take-16 的教训）**：`capture_checkpoint`
的"存档真的写了吗"原来只比字节（`before != after`）。take-16 的 walk 绿到 m29
（`GAME CLEAR`、`[ok] m29`）却死在这一条上 —— `m29_game_clear` **自己**在报里程碑之前
存过一次档（存档文件是联赛 `vars` 块唯一的读处，`playthrough_frlg.py:16052`），
抓档再存一次自然是同一批字节。现在：**里程碑**上这条让位给紧随其后的**内容指纹**
判据（"文件还是上一档的内容"才是它真正要抓的），**子边界**仍走字节判据（它们的内容
本就允许不动）。语义只在一处变松：同一个 state 被里程碑自己先写过一次。逐条见
notes §6.10。

**联赛梯子的重试路径：`Whiteout` 不能再被导航兜底吞掉（M1074，tail2/tail3 的教训）**：
`league_climb` 的 `except (Replan, AssertionError)` 原意是让"地图还在沉降时读到的假网格"
不致命，但 `Whiteout` 是 `AssertionError` 的子类（`scripts/frlg.py:141`），于是**白屏也被
吞掉**：梯子带着"已经团灭"的状态继续走，`m29_game_clear` 的尝试循环根本看不到它 ——
第一次尝试输掉之后，剩下的尝试变成连续白屏空转（tail2/tail3 实测 2 分钟 20 次、
一次 `[league] the prelude:` 都没有）。修法：`except Whiteout: raise` 放在兜底之前，
其余（导航打嗝）行为不变。**同一档起跑的段跑每次抽同一条骰子流**（存/读档不带 rng），
所以 m29 的并行段（`m28_indigo → m29_game_clear`）的输赢完全由这条流决定 ——
梯子此前实测是高方差（take-16 整趟、tail1 都首轮全过；tail2 那条流 24 次全败）。逐条见
notes §6.10 与 `/tmp/m1074/m29-contingency.md` §8。

**联赛 prelude 的 X ATTACK 6 → 4（M1074，seg34 的量测）**：修好上面的吞并之后，
seg34 的尝试循环有了诊断打印（队伍/钱/包/位置），证据显示**重试确实在打**、白屏照扣钱、
队伍每次满血复活 —— 但那条流上**冠军房过不去**。prelude 的每一次 X 道具使用都是给
对手的**免费打**，M1068 的六发 X ATTACK（九次免费打）把主将打得太低，
BLASTOISE 的 HYDRO PUMP（~130-160）就成了必杀。用
`/tmp/m1074/ladder_tune.py`（在进程内给 `league_champion` 的默认参数打补丁 +
`M29_ATTEMPTS=1`，一次 45 秒）在**同一条流**上量测：**6/5/3 发全败，4 发在 floor
0.8/0.85/0.9 下全胜** ⇒ `M29_BOOST` 改成 `(("GUARD_SPEC", 1), ("X_DEFEND", 2),
("X_ATTACK", 4))`（`playthrough_frlg.py:15456`），源码级 seg34 复检
**PASS 48.0 s / 5 战 / 0 白屏**，**电池 18 全量收绿：22/22 阶段、42 分 23 秒、
`playthrough` 35/35 段 + 30/30 里程碑（seg34 = 47.3 s）、内容 41/41、oracle 79 场景严格**
（`/tmp/m1074/gates/battery18.log`）。规矩：**梯子的 prelude 不是越长越好，
每一次使用都要用"主将还能挨几下"来记账**。逐条见 notes §6.11。

**M1079 的门控数字**（全部实测，报告在 `/tmp/m1079/gates/` 与 `/tmp/m1079/battery4/`；release 一次建成后，单腿两条与内容回归先跑，随后一条 nohup 链（PID 6937）串行跑抓档/并行/电池 —— 全程没有两道重活并发）：`app 1650 passed / 0 failed / 11 ignored`（+8）、`data 326 passed`（不动）、内容 **42/42**（97 s，电池的 `content` 阶段同一份报告）、单腿 `--from m30_sevii_first_trip --until m31_lostelle` **PASS（37.7 s、26 战、0 白屏、`reached ["m31"]`；终盘 MOON_STONE×2、METEORITE×0、`VAR_MAP_SCENE_THREE_ISLAND` 4、`VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER` 3、`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2）**、旧腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（8.9 s、2 战、0 白屏）**、**并行门 36 段 / 31/31 里程碑 PASS**（端到端 714.6 s、最慢段 714.6 s、872 战 / 23 白屏、`failed: []`、`orphans_killed: []`）、**抓档线性 28/31 ×3 趟**（take-1/2 死在驱动的换人缺陷、take-3 死在 m29 的骰子；档集由 `--write-set` 的尾段补齐到 **31/31 + 全部子边界**，对拍 vs 抓前 88 档快照：**SAME 81 / DIFF 7（m29+m29a..d+m30+manifest）/ ADDED 1（`m31_lostelle`）/ MISSING 0**，m01…m28 逐字节相同），理由与「下一片要线性通关时怎么换串」写在 `docs/regression-m1079/notes.md` §5.7、oracle **79/79 场景严格**（`strict_ok`/`calibration_ok`/`needs_review` 空，909 s；唯一非零仍是 `battle_transition_trainer` 的 **2 px** 老账，worst_frame 73、bbox [129,100,207,148]）、电池 **22 阶段全 PASS / 41 分 58 秒 / exit 0**（app 57 s（1650）、data 2 s（326）、web 1 s、content 97 s（**42/42**）、oracle 909 s、playthrough 955 s（36 段 / 31/31、872 战 / 23 白屏、端到端 674.0 s）、boot/title/menu 24/70/46 s、field_move 298 s、level_up 12 s、dex 14 s、evolution 22 s、coverage 2 s、calibrate 9 s、story/pokemon/trainers/field_moves 0 s、move_anim 0 s、bgm 0 s、blocking REPORT；见 `docs/regression-m1079/notes.md` §5.6）。

**M1078 的门控数字**（全部实测，报告在 `/tmp/m1078/gates/` 与 `/tmp/m1078/battery/`；release 一次建成后，单腿先跑（9.4 s），随后电池串行跑完 22 阶段 —— 由一条 nohup 链 `/tmp/m1078/gates/run_chain.sh`（PID 36769，02:01:18 单腿 → 电池，全程没有两道重活并发）：`app 1642 passed / 0 failed / 11 ignored`（+4）、`data 326 passed`（不动）、内容 **41/41**（81.5 s、exit 0）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（879.0 s；唯一非零仍是 `battle_transition_trainer` **2 px** 老账，worst frame 73、bbox [129,100,207,148]，与 M1069–M1077 同一笔）、单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（9.4 s、2 战、0 白屏、`reached ["m30"]`、money 38190）**、**并行门 35 段 / 30/30 里程碑 PASS**（端到端 1035.0 s、最慢段 762.9 s（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []`）、电池 **22 阶段全 PASS**（见 `docs/regression-m1078/notes.md` §4.1 与 `/tmp/m1078/battery-run.log`）。本片动的是 Safari 战内部的回合节拍（多一次野怪行动的掷骰、掷石/喂食后的反应行）与球用尽时的散场，分段跑的 846 战 / 23 白屏与 M1075/M1076/M1077 逐项相同。

**M1077 的门控数字**（全部实测，报告在 `/tmp/m1077/gates/` 与 `/tmp/m1077/battery/`；release 一次建成后（16 s），内容→oracle→单腿→并行门由一条 nohup 链串行跑完（链 PID 4057，00:22:38 → 00:56:37、全 exit 0），电池在链后单起、PID 15767）：`app 1638 passed / 0 failed / 11 ignored`（+11）、`data 326 passed`（不动）、内容 **41/41**（71.2 s、exit 0）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（893.6 s；唯一非零仍是 `battle_transition_trainer` **2 px** 老账，worst frame 73、bbox [129,100,207,148]）、单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（9.4 s、2 战、0 白屏、`reached ["m30"]`）**、**并行门 35 段 / 30/30 里程碑 PASS**（端到端 1037.1 s、最慢段 765.0 s（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`）、电池 **22 阶段全 PASS / 43 分 10 秒 / exit 0（app 57 s（1638 passed）、data 2 s（326 passed）、web 3 s、content 81 s、oracle 909 s、playthrough 1037 s（35 段 / 30/30、846 战 / 23 白屏、最慢段 764.5 s）、boot/title/menu 25/69/46 s、field_move 286 s、level_up 12 s、dex 13 s、evolution 23 s、coverage 2 s、calibrate 8 s、story 0 s、pokemon/trainers/field_moves 0/0/0 s、move_anim 17 s、bgm 0 s、blocking REPORT；见 `docs/regression-m1077/notes.md` §4.1 与 `/tmp/m1077/battery-run.log`）**（见 `docs/regression-m1077/notes.md` §4.1 与 `/tmp/m1077/battery-run.log`）。本片改的是**单打的伤害读处来源**（同一支 `mv_use` 视图，不新增抽骰）与四件道具的触发面（只在持有对应道具、且树果只在过半血时消耗），轨迹没有被掀动 —— 并行门的 846 战 / 23 白屏与 M1075/M1076 逐项相同。

**M1076 的门控数字**（全部实测，报告在 `/tmp/m1076/gates/` 与 `/tmp/m1076/battery/`；release 一次建成后（20 s），内容→oracle→单腿→并行门由一条 nohup 链串行跑完（链 PID 51587，22:39:27 → 23:13:13、全 exit 0），电池在链后单起、PID 70439）：`app 1627 passed / 0 failed / 11 ignored`（+12）、`data 326 passed`（+1）、内容 **41/41**（71.7 s、exit 0）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（901.1 s；唯一非零仍是 `battle_transition_trainer` **2 px** 老账，worst frame 73、bbox [129,100,207,148]）、单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（9.3 s、2 战、0 白屏、`reached ["m30"]`）**、**并行门 35 段 / 30/30 里程碑 PASS**（端到端 1023.4 s、最慢段 776.2 s、**846 战 / 23 白屏**、`failed: []`）、电池 **22 阶段全 PASS / 40 分 38 秒 / exit 0**（app 65 s、data 2 s、web 5 s、content 70 s、oracle 896 s、playthrough 893 s（35 段 / 30/30、最慢段 658.7 s）、boot/title/menu 25/70/46 s、field_move 290 s、level_up 13 s、dex 13 s、evolution 23 s、coverage 2 s、calibrate 8 s、story 0 s、pokemon/trainers/field_moves 0/0/0 s、move_anim 17 s、bgm 0 s、blocking REPORT；见 `docs/regression-m1076/notes.md` §4.1 与 `/tmp/m1076/battery-run.log`）。本片改动集中在**两款战斗引擎的道具触发面**（双打六处 + 两引擎的草药/树果族），抽样只在「持有对应道具/果实」时才多抽，轨迹没有被掀动 —— 并行门的 846 战 / 23 白屏与 M1075 逐项相同。

**M1075 的门控数字**（全部实测，报告在 `/tmp/m1075/gates/` 与 `/tmp/m1075/battery/`；release 一次建成后，内容→oracle→单腿→并行门由一条 nohup 链串行跑完，链 PID 20108，电池在链后单起、PID 31306）：`app 1615 passed / 0 failed / 11 ignored`（+11）、`data 325 passed`（不动）、内容 **41/41**（80.8 s、exit 0）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（877.0 s；唯一非零仍是 `battle_transition_trainer` **2 px** 老账，worst frame 73）、单腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（9.2 s、2 战、0 白屏、`reached ["m30"]`；终盘 METEORITE×1 / TRI PASS×1 / var 1 / money 38190）**、**并行门 35 段 / 30/30 里程碑 PASS**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`，整趟 781.6 s、最慢段 782.2 s（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`）、电池 **22 阶段全 PASS / 42 分 22 秒 / exit 0**（app 53 s、data 2 s、web 5 s、content 81 s、oracle 855 s、playthrough 1059 s、boot/title/menu 23/67/45 s、field_move 281 s、level_up 12 s、dex 12 s、evolution 22 s、coverage 2 s、calibrate 8 s、story 0 s、pokemon/trainers/field_moves 0/0/0 s、move_anim 15 s、bgm 0 s、blocking REPORT；见 `docs/regression-m1075/notes.md` §4.1 与 `/tmp/m1075/battery-run.log`）。

**M1073 的门控数字**（全部实测，报告在 `/tmp/m1073/gates/` 与 `/tmp/m1073/battery/`）：
`app 1601 passed / 0 failed / 11 ignored`（+9）、`data 325 passed`（不动）、四层招式动画自检
**四层全 PASS**（L1 356 招帧数+SFX 一致；L4 `576 impl / 155 missing / 109 names` 与 M1072 逐项相同）、
内容 **40/40**（70.1 s）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**
（976.5 s，唯一非零仍是 `battle_transition_trainer` 2 px 老账，worst frame 73）、
单腿 `--from m28_indigo --until m29_game_clear` **PASS（89.1 s、9 战、2 白屏、`reached ["m29"]`）**、
**并行门 34 段 / 29/29 里程碑 PASS**（`--jobs 8 --budget 700`，最慢段 691.0 s
（`seg28_m27e_seeker8`）、整趟 1159.5 s、**723 战 / 19 白屏**、`failed: []`；白屏 18 → 19 是
各段自己的骰子 —— B 段把接触特性的触发集合换成了原作的 `% 3` / `% 10`）、
**电池 22 阶段全过、46 分 3 秒、exit 0**（app 67 s / data 4 s / web_check 7 s / 内容 70 s /
oracle 989 s / playthrough 1060 s（34 段 / 29/29、最慢段 661.5 s）/ boot·title·menu 26·75·49 s /
field_move 337 s / level_up 13 s / dex 14 s / evolution 24 s / coverage 2 s / calibrate 8 s /
story_text 0 s / pokemon_data 1 s / trainers_data 0 s / field_moves_table 0 s / move_anim 17 s /
bgm_audit 0 s / blocking REPORT）。逐条账（原作行号、抽样次数实测、`datahpupdate` 站点对照表、
遗留）见 `docs/regression-m1073/notes.md`。

**M1071 的门控数字**（全部实测，报告在 `/tmp/m1071/gates/` 与 `/tmp/m1071/battery/`）：
`app 1588 passed / 0 failed / 11 ignored`（+1）、`data 325 passed`（+1）、**音频自检
`scripts/bgm_audit.py` exit 0**（62.82 MiB / 64 MiB = 98.2%、`files: 88 WAVs for 91 songs`、
`intros: 56 songs carry one … the files hold 282.1 s — every intro is rendered (M1071)`）、
内容 **40/40**（93.6 s）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` +
`needs_review` 空**（898.5 s，唯一非零仍是 `battle_transition_trainer` 2 px 老账，没有变差）、
单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS（32.4 s、11 战、0 白屏）**、
**并行门 34/34（29/29 里程碑）**（`--jobs 8 --budget 700`，最慢段 676.3 s、整趟
1070.4 s、723 战 / 18 白屏、`failed: []`）、**电池 22 阶段全过**
（`bash scripts/battery.sh --out /tmp/m1071/battery`，日志 `/tmp/m1071/battery-run.log`）。
本片改的全是离线音频资产与索引（音频默认关、游戏逻辑一行没动），所有门的数字与
M1070 逐项相同。逐条账（去重表 + 独立渲染的 sha256 对拍、逐首前奏秒数、wasm 大小、
遗留）见 `docs/regression-m1071/notes.md`。

**M1070 的门控数字**（全部实测，报告在 `/tmp/m1070/gates/` 与 `/tmp/m1070/battery/`）：
`app 1587 passed / 0 failed / 11 ignored`（+4）、`data 324 passed`（+1）、内容
**40/40**（92.4 s）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` +
`needs_review` 空**（937.0 s，唯一非零仍是 `battle_transition_trainer` 2 px 老账，没有变差）、
单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS（37.7 s、11 战、0 白屏）**、
**并行门 34/34（29/29 里程碑）**（`--jobs 8 --budget 700`，最慢段 729.9 s、整趟
1153.4 s、723 战 / 18 白屏、`failed: []`）、**电池 22 阶段全过、46 分 58 秒、exit 0**
（app 55 s、data 3 s、web_check 5 s、内容 77 s、oracle 933 s、playthrough 1194 s
（34 段 / 29/29、最慢段 733.4 s）、其余全绿）。逐条账（A 段先核后补 + B 段四条）
见 `docs/regression-m1070/notes.md` §6/§6.1。

**M1069 的门控数字**（全部实测，报告在 `/tmp/m1069/gates/` 与 `/tmp/m1069/battery/`）：
`app 1583 passed / 0 failed / 11 ignored`（+12）、`data 323 passed`（+1）、内容
**40/40**（100.8 s）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` +
`needs_review` 空**（959.9 s，唯一非零仍是 `battle_transition_trainer` 2 px 老账）、
单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS（37.8 s、11 战、0 白屏）**、
**并行门 34/34（29/29 里程碑）**（`--jobs 8 --budget 700`，最慢段 763.0 s、整趟
1227.3 s、723 战 / 18 白屏）、**电池 22 阶段全过、44 分 24 秒、exit 0**（app 55 s、
data 2 s、web_check 7 s、内容 79 s、oracle 912 s、playthrough 1050 s、其余全绿）。
逐条账见 `docs/regression-m1069/notes.md` §8/§8.1。

**M1067 的门控数字**（全部实测）：`app 1571 passed / 0 failed / 11 ignored`、
`data 322 passed`、内容 **40/40**（79.4 s；`league-endgame-ladder` 与
`credits-cutscene` 按新引擎行为改写——冠军房走房里自己的入场戏、战后翻完奥克戏与殿堂
的盒子等 credits，**不放宽**）、oracle **79/79 场景 + `strict_ok` + `calibration_ok` +
`needs_review` 空**（905.7 s）、**线性抓档 PASS 28/28 + 全部子边界、74 档、3729.6 s、
654 战 / 21 白屏**（对拍：64 档只有"允许的账目字段 + M1065 白屏修复写下的
`VAR_MAP_SCENE_POKEMON_LEAGUE=0`"的差异，m27d_warden 起 6 档是本片把 `warden_push`
移进边界、刷钱腿上线带来的 `bag/money/party/flags` 变化，逐档解释见 notes §5.3）、
**并行门 28/28**（`--jobs 8 --budget 700`，最慢段 297.8 s、整趟 449.8 s、663 战 /
17 白屏；新增 `seg22_m27ea_item` 212.9 s / `seg23_m27e_seeker` 273.8 s /
`seg24_m27_strength` 208.9 s）、**电池 22 阶段全过、33 分 7 秒、exit 0**。

```
(共 **29** 个(`MILESTONES` 的**表**:m01..m29),计划的切点是 **34 段**
(农场八刀 + m25 的整腿一刀)。**M1068 加上了 m29**——M1067 的三个
引擎缺口 + 本片的 PP 诊断（冠军房的墙是 PP：塔 4F 的 ELIXIR 进 m19、`league_restore`
在 LANCE 房里补 PP、收尾那条永不可能成立的 `defeated_trainers` 断言改成断言殿堂重置
本身），预算因此定在等级上（58 轮农场切八刀 → ~L70 + 130 瓶的包）。账在
`docs/regression-m1068/notes.md`。
**M1067 没加 m29**——三个引擎缺口
都修掉了（LANCE 的房主脚本、冠军房的入场戏、已败训练家不再对视开战，见上），钱路也
建起来了（`m27e_seeker`），但一次干净通过要 ~35-50 瓶 HYPER POTION、白屏又重置整条
天梯，补齐要 25-35 轮刷钱——量出来的账在 `docs/regression-m1067/notes.md` §4。
**M1065 没加 m29**——目标（四天王 + 冠军 →
殿堂 → credits → 回真新镇）的结构缺口已经修掉（见下），但入口只剩 ¥1,808、且联盟的
柜台是全卡洛斯唯一买不到 X 道具的地方，从高原出门又要先南穿冠军之路（岩墙在出门的那
一半、开关在里侧），补货路是环；账见 `docs/regression-m1065/notes.md`。
**M1064 把 m28 跑绿**(把连续游玩推到联盟大门前的
印第安高原:22/23 号道路的八道徽章关卡 → 冠军之路的四个按钮、掉洞与跟跳 → 联盟宝可梦中心):
单腿 **PASS(238.3 s、15 战、11 白屏)**、线性抓档 **28/28 / 72 档**(2806.2 s、640 战 / 24 白屏)、
并行 **28/28(648 战 / 25 白屏、最慢段 285.4 s、墙钟 356.4 s)**;计划表本片为 m28 自己那条腿加
四行切点(22 → 26 段,既有切点一行没动)。检查点集与抓前快照逐字节对拍:**70 档逐字节相同**、
新增 2 档(`m28b_victory`/`m28_indigo`),只有 manifest 的账目动了(status `fail`→`pass`、
battles 739→640、whiteouts 33→24、档数 70→72);与 git HEAD 的 68 档相比,那 44 档状态漂移
全部落在 m18..m27,且与上一轮 M1064 自己那次抓档留下的状态逐字段一致(= 上一轮引擎改动的
移动,不是本轮驱动改动)——见 `docs/regression-m1064/notes.md` §9.4。
上一版(27 个里程碑全绿)是:**M1063 把 m27 跑绿**(回紫堇:金牙 → HM04,
外加一次实测推石):单腿 **PASS(233.5 s、43 战、0 白屏)**、线性抓档 **27/27 / 68 档**
(2784.2 s、598 战 / 23 白屏)、并行 **27/27(648 战 / 20 白屏、最慢段 287.0 s、墙钟 340.3 s)**;
计划表本片为 m27 自己那条腿加三行切点(19 → 22 段,既有切点一行没动)。检查点集与旧 **63 档
逐字节相同**(新增 5 档:4 个子边界 + m27 本身;**连 `play_frames` 都没动**,只有 manifest 的
元数据变了 —— battles 558 → 598、captured_at、档数 63 → 68,见 `docs/regression-m1063/notes.md` §6)。
上一版(26 个里程碑全绿)是:**M1059 把 m26 跑绿**(常磐道馆的开门
条件 + 旋转箭头机关 → GIOVANNI → 第 8 枚徽章):单腿 **PASS(33.6 s、11 战、0 白屏)**、
线性抓档 **26/26 / 63 档**(2546.6 s、567 战 / 24 白屏)、并行 **26/26(603 战 / 16 白屏、
最慢段 274.6 s、墙钟 340.7 s)**;计划表本片加一行 `m25_volcano_badge → m26_earth_badge`
(15 → 16 段)。检查点集与旧 **60 档逐字节相同**(新增 3 档;只有 manifest 的元数据动了 ——
battles 556 → 594、captured_at、档数,见 `docs/regression-m1059/notes.md` §6)。
上一版(25 个里程碑全绿)是:**M1057 把 m25 跑绿**(红莲道馆的钥匙门 +
六道答题门 + BLAINE):单腿 **PASS(110.9 s、2 战、3 白屏)**、线性抓档 **25/25 / 60 档**
(2343.0 s、556 战 / 22 白屏)、并行 **25/25(592 战 / 16 白屏、最慢段 266.9 s、墙钟 328.1 s)**;
计划表本片加一行 `m24_secret_key → m25_volcano_badge`(14 → 15 段)。检查点集与旧
**57 档逐字节相同**(新增 3 档;只有 manifest 的元数据动了 —— battles 554 → 556、
captured_at、档数,见 `docs/regression-m1057/notes.md` §6)。
上一版(24 个里程碑全绿)是:**M1055 把 m24 跑绿**(海路 + 海之洞穴 + 大宅的
SECRET KEY):单腿 **PASS ×2(55.9 / 46.3 s、11 战、0 白屏)**、线性抓档 **24/24 / 57 档**
(2162.6 s、554 战 / 22 白屏)、并行 **24/24(590 战 / 13 白屏、最慢段 274.3 s、墙钟 275.1 s)**;计划表本片加一行
`m23_soul_badge → m24_secret_key`(13 → 14 段)。上一版(23 个里程碑全绿)是:**M1053 把 m23 跑绿**:单腿 **PASS ×2、
30.5 / 31.3 s、11 战、0 白屏**、线性抓档 **23/23 / 51 档**(2148.4 s、537 战 / 22 白屏,
抓档那趟 m23 自己 40.1 s:attempt 1 在 KOGA 处白屏、attempt 2 过)、检查点集重抓后与旧
47 档逐字段对拍:**47/47 只动 `play_frames`**(不允许动的字段一个都没动,40 个的 `play_frames`
动了,见 `docs/regression-m1053/notes.md` §4)。并行门收在
`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`:**23/23**(578 战 / 14 白屏、
最慢段 271.7 s = `seg08_m17_saffron_city`、墙钟 272.5 s;新增的 `seg13_m23_soul_badge`
26.2 s / 11 战 / 0 白屏)。计划表本片只加一行 `m22_surf_hm → m23_soul_badge`。
上一版(22 个里程碑全绿)是:**M1050 把 m22 跑绿**:单腿 **PASS ×2**、
线性抓档 **22/22 / 47 档**(2284.5 s、521 战 / 21 白屏)、检查点集按新引擎重抓并逐字段对拍
(旧 42 档:9 个逐字节相同、26 个只动 `play_frames`、7 个是 M1044–M1048 引擎改动带来的
战斗账,见 `docs/regression-m1050/notes.md` §4.2)。并行门那一版收在
`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`:**22/22**(567 战 / 14 白屏、
最慢段 308.1 s、墙钟 308.7 s)。切点在 M1050 从 `--plan auto` 换成那份计划表:
auto 的第一趟是 **21/22**,红的是 `seg09_m21a_kit`(m17→m21a_kit,覆盖 m18+m19+m20 三条腿)
在 Silph Co. 11F 的 GIOVANNI 上 —— 从配齐道具的 `m20a_saffron` 起跑,同一条腿
**63.8 s、1 次白屏**就过,所以计划在那一档多切一刀(m20 腿的重试梯级同时 3 → 6)。
那一段的账与自己跑过的两次实验见 `docs/regression-m1050/notes.md` §6。
上一版(21 个里程碑全绿)是:M1044 的 m21:单腿
**PASS ×2**、线性抓档 **21/21 / 42 档**、并行 **21/21**(第一趟 20/21 的红线在 §3.1 的 M1044
行里),数字见 §3.1 与 `docs/regression-m1044/notes.md` §3。
上一版(20 个里程碑)是:两次单腿 PASS(71.7 / 71.6 s)、抓档 **38 档** = 20 里程碑 + 18 子边界、
并行 **20/20** —— 见 §3.1 的 M1043 行与 `docs/regression-m1043/notes.md` §8。再上一版
(19 个里程碑)是:线性抓档那趟 19/19 / 484 战 / 17 白屏 / 1911.1 s,检查点集
**33 档** = 19 里程碑 + 14 子边界;分段并行 10 段全绿、**332.2 s** —— 见 §3.1 的 M1041 行与
`docs/regression-m1041/notes.md` §6。每段的配方与资源账在
`docs/regression-m1016/notes.md` §1/§3 与 `docs/regression-m1018/notes.md` §1/§3,
m17 在 `docs/regression-m1033/notes.md` §1、m18 在 `docs/regression-m1037/notes.md` §1、
m19 在 `docs/regression-m1041/notes.md` §1、m21 在 `docs/regression-m1044/notes.md` §1。
里程碑清单是 `playthrough_frlg.py` 的 `MILESTONES` 表,文档与它不一致时以表为准。)

- 导航:Python BFS(walkability 网格来自 `get_map`,单一真源是 Rust 碰撞
  逻辑),避草加权、NPC 占位避让、拒走格子学习、段后重定位;野战用真实 A
  连打 battle_loop;白灭消费一次重试(经验保留,越打越强),最多 4 次。
- 实测(2026-09-29,M1018,隔离树 HEAD+本片脚本):**16/16** 通过,两跑的
  战数/白屏/墙钟见 `docs/regression-m1018/notes.md` §4;
  上一版(M1016,14 个里程碑)是 **433 战 / 16 白屏**、约 1678/1722 s;
  更早的 m01–m05 断面是 3/3、每次 ~7.8s。进度/最终报告落盘
  `first-clear-progress.json` / `first-clear-report.json`。

### 3.1 分段并行(M1024/M1025):检查点集 + 每段独立跑

线性跑要 ~27–29 分钟,而电池里它是最长的一阶段。M1024 把同一条主线切成
**16 段**(每个里程碑一段),每段从**上一个里程碑留下的存档**起跑;
M1025 又把三条长腿在**段内**切开(见下面的"子边界"),于是段的切点不止
里程碑:

```
scripts/playthrough-checkpoints/     # 68 个档:27 个 <milestone>.json + 41 个子边界 + manifest.json
python3 scripts/playthrough_parallel.py --jobs 8 --output /tmp/frlg-parallel
   └─ 每段一个子进程: playthrough_frlg.py --checkpoints <库> --from <切点> --until <切点>
```

- **检查点怎么来**:一次带 `--checkpoints` 的线性跑(`playthrough_full` 的
  那条命令加参数)。每个里程碑的 `ev(mid, st)` 之后 `g.save()`,再把
  `play.json` 拷成 `<库>/<milestone>.json`,并**自检**:文件在、非空、这次
  save 确实改写了它(与 save 前的字节不同)、大小与上一个检查点不同、写档时
  `mode == "overworld"`(在对话/菜单/战斗里写的档会让下一段从错误的屏起跑)。
  `manifest.json` 记下抓取时的 commit、每个档的字节数 + sha256、每段墙钟,以及
  **什么时候必须重抓**。
- **子边界(M1025)**:长腿自己去声明"这条腿从哪里可以切开"(`playthrough_frlg.py`
  的 `SUB_BOUNDARIES`:m07 的练级后、m11 的两段练级、m10 的配装/抓怪/L14/L16、
  m15 的配装后)。抓档那趟在那些点上**也存一个档**(`<库>/<sub>.json`,同样的
  四条自检),段模式里 `--from <sub>` 表示"这条腿从这个点接着跑"、`--until <sub>`
  表示"跑到这个点停"。**停在子边界的段不认里程碑** —— 它停下的那条腿是
  **下一段**的 `--from`,由下一段把它跑完,所以每个里程碑的 `ev` 仍然只落一次,
  里程碑的判定与报告形状**没有变**(`milestones`/`battles`/`whiteouts`/
  `status` 读法照旧),变的只是计划的切点。
- **段怎么跑**:`--from MID` 把 `<库>/MID.json` 拷进本段自己的空输出目录当
  `play.json`,`frlg.py` 的"存档已存在就 `--load`"那条规则让游戏从该状态起跑
  (`game.rs` 的 `load_from_file`);段跑的是**表里 MID 之后**的那些里程碑,到
  `--until`(含)为止。检查点集对段是**只读**的(段不回写),所以所有段可以
  同时读同一份库。
- **计划怎么定**:`--plan auto`(默认)按**抓档那趟量到的逐档 leg 时间**走一遍
  切点表,谁要超过 `--budget`(默认 240 s)就在那个切点断开 —— 所以并行墙钟的
  下界从"最长的那条腿"变成"budget + 排队"。切不开的步子(某条腿自己就超过
  budget、段内没有别的子边界)会在 `--list`/开工时打 `[warn]` 报出来。
  `--plan every` 就是 M1024 的"每里程碑一段"(对照用),整数/JSON 两种老写法也还在。
- **合并报告**:`first-clear-report.json` 与线性跑同形 —— `status` 全段 pass 才
  pass;`milestones` 按 `MILESTONES` 顺序拼回;`battles`/`whiteouts` 求和;
  `wall_seconds` 取**最慢的那一段**(并行墙钟的下界),旁边另记本次 run 的
  `elapsed_seconds`。任一段红:该段的 `segments.json` 行、日志路径与退出码进报告,
  整体 exit 非 0。
- **RNG 不同相(必须记住)**:`SaveState` 里**没有**随机流(`EncounterRng` 是
  `state: u32` + `calls: u64`,不进存档),所以从检查点起的段自己掷骰子 ——
  `battles`/`whiteouts`(以及钱、等级、背包)与线性跑的 **452 / 17 不会相等**。
  门控**不许断言这两个数**:它断言的是"19 个里程碑都到达 + 每段退出码 0"。
  对拍时只比**稳定字段**(`map`/`x`/`y`/`dex`,即存档里那些由旗标与走位决定的),
  钱/队伍/背包按"不同相"解释。
- **谁来重抓**:早段推进逻辑(走位/资源账)变了、或引擎行为让某个里程碑的
  状态(钱/队伍/旗标)漂移时,整份检查点集就是过期数据;重抓 = 再跑一次带
  `--checkpoints` 的线性跑,然后 `diff manifest.json` 的 sha256。段跑会在开工前
  把库里的 `engine_commit` 与当前 HEAD 打出来(不一致只**提示**,不当闸门:
  HEAD 动了不等于状态漂了)。

**实测(M1024,2026-09-29)**:线性抓档那趟 **16/16、452 战 / 17 白屏、1790.9 s**;
`playthrough_parallel.py --jobs 4`(16 段)**16/16 全绿、800.0 s**(最慢段 =
m10 那一段 799.3 s)—— 16 段里 15 段都在它跑完前结束了,`--jobs` 再大也压不动,
这就是 M1025 要切长腿的原因。逐段账、两个被照出来的驱动 bug 与坑见
`docs/regression-m1024/notes.md`。

**实测(M1025,2026-09-29)**:`--plan auto` 按抓档量到的逐档时间把整条走线切成 **7 段**
(最长原子步 = m10 的 L14→L15 练级 426.7 s,计划里 `[warn]` 报出);`--jobs 8` 下
**16/16 全绿、墙钟 276.0 s(4.6 分,最慢段 275.4 s)**;线性抓档那趟 **16/16、452 战 /
17 白屏、1544.9 s**(M1024 是 1790.9 s)。逐段账、manifest 的 sha256 diff 与坑见
`docs/regression-m1025/notes.md`。

**实测(M1041,2026-09-30)**:m19(宝可梦塔 → 富士 → **POKé FLUTE**)之后,`--plan auto` 切成
**10 段**、`--jobs 8` 下 **19/19 全绿、墙钟 332.2 s(5.5 分,最慢段 331.6 s =
seg09_m18b_lift_key)**、`sum_segment_seconds` 1413.1 s、`battles 532 / whiteouts 11`(求和,
只报不断言);线性抓档那趟 **19/19、484 战 / 17 白屏、1911.1 s**,检查点集 **33 档**(19 里程碑
+ 14 子边界,引擎 `81c257ce`)。本段的 m19 在计划里是 `seg10_m18b_lift_key → m19_poke_flute`
(2 个里程碑,m18 的尾巴 + 整条塔),实测 **86.5 s 绿**。
**m18 的尾巴(M1041 照出、已修)**:该段第一次跑**红**在 m18 自己的白屏梯子上 ——
`--from m18b_lift_key` 的段只跑切点之后的件,`leg_parts` 跳过了"回大路"的两件,于是白屏醒在
彩虹中心后 `hideout_lane(HIDEOUT_BACK)` 的第一跳被走到**中心里**去了(`the right press at
(3,3) never landed on (4,3)`)。修法是梯子先在切点以内把大路走回来(`boundary_index(resume)`
的那一段),**只动重试路径**、33 个档不受影响;单段验证 PASS 90.2 s、之后并行 19/19。
根因、两版修法与原始输出见 `docs/regression-m1041/notes.md` §5.8。

**实测(M1043,2026-09-30)**:m20(西尔佛公司:Card Key → 7F 对手 → 11F GIOVANNI → 社长的
MASTER BALL → 出楼清火箭队)写进表之后,`--plan auto` 切成 **11 段**、`--jobs 8` 下
**20/20 全绿、exit 0**(整场墙钟 **287.8 s**,`sum_segment_seconds` 1492.4 s,最慢段 =
`seg08_m12_bill_ticket` 287.2 s,`battles 535 / whiteouts 13` 求和只报);线性抓档那趟
**20/20、493 战 / 19 白屏、2024.7 s**,检查点集 **38 档**(20 里程碑 + 18 子边界,引擎
`7efcae4c`;**33 个旧档逐字节不变**,只多出 m20 的 5 个)。m20 自己被切成
`seg10_m20c_rival`(m15→m20c_rival,4 个里程碑,实测 198.8 s)与
`seg11_m20_silph_co`(m20c_rival→m20_silph_co,实测 40.9 s,2 战 / 2 白屏)。
**这一段的配方与坑**(7F 对手的 FEATHERDANCE 减攻、GUARD_SPEC/X ATTACK 的叠层、
9F 的免费床要开自己的 Door2、1F 的出楼箭垫)——`docs/regression-m1043/notes.md` §1/§3/§8。
**两次并行之间红过一次**:第一趟 **19/20**(`seg11_m20_silph_co` 15.0 s 红),两处根因都在
驱动侧——白屏醒在 9F 时"回大路"那一件被队伍状态判据跳过(修:`or st["map"] == "SilphCo_9F"`),
以及战斗背包的口袋视图在**数量 1** 时读不到 X ATTACK(修:把 X 物品的采买量提到 13,
并让兜底路径"不带 prelude 照打")——见 `docs/regression-m1043/notes.md` §8.5。第二趟 20/20。

**实测(M1044,2026-10-01)**:m21(萨哈道馆:传送阵迷宫 → 七个训练家 → SABRINA → 沼泽徽章 +
TM04)写进表之后,线性抓档那趟 **21/21、501 战 / 20 白屏、1778.5 s**、检查点集 **42 档**
(21 里程碑 + 21 子边界,**38 个旧档逐字节不变**),m21 的 3 个子边界
(`m21a_kit` / `m21b_trainers` / `m21c_ring`)就是它自己的三段(买药 / 七场 / 领队);
可执行文件侧 m21 单腿 **PASS ×4(40.2 / 39.4 / 84.6 / 84.5 s,各 8 战)**;
负例(m17 的档冒充 m20 起点)**exit 1**(火箭队还堵着门口)。
`--plan auto` 切成 **8 段**、`--jobs 8` 下**第一趟 20/21**:`seg08_m21_marsh_badge`
(`m19a_out → m21`,180.8 s)红在 **SABRINA 战**上 —— 队长被她的 ALAKAZAM 打掉、白屏把钱
清零(4 徽章时罚金吃掉整包),重试两趟都没有药了。**六处改动之后第二趟 8 段全绿、21/21、
exit 0**(整场 276.8 s,`seg08` 156.2 s;交付树上第三趟再跑也是 **21/21**,317.6 s):那是**端口侧
一处读数**(战斗里的"我方 HP"在换人那一帧起被读成 0 ⇒ 驱动剩下的药一瓶都不喝,
M1044 §3.3-1/§4-0c)**加上**驱动侧五处
(叠 3 发 X ATTACK、只出物攻半、按需卖道具的采买、mart 早退要走出店、`shop_sell` 不走
CANCEL 行)。账见 `docs/regression-m1044/notes.md` §3.3/§4。
本片的配方、传送阵逐跳表、SABRINA 的战斗账与**三处端口/地图事实**见
`docs/regression-m1044/notes.md` §1/§4:其中第一条是**端口侧的挂死**(`DREAM EATER` 打
醒着的目标时 `move_anim` 不结束,喂 A 8000 次都不动),本片在驱动侧回避、根因留给端口。
`docs/regression-m1044/notes.md` §3 是抓档/并行的逐项数字。

**实测(M1057,2026-10-02)**:m25(红莲道馆的 SECRET KEY 门 + 六道答题门 → BLAINE →
第 7 枚徽章)写进表之后,单腿 **PASS(110.9 s、2 战、3 白屏)**;线性抓档那趟 **25/25、
556 战 / 22 白屏、2343.0 s(39 分 3 秒)**、检查点集 **60 档**(25 里程碑 + 35 子边界,
引擎 `c5ab8b3f`,manifest `status: pass`);并行门 **25/25**(592 战 / 16 白屏、最慢段
266.9 s、墙钟 328.1 s;新段 `seg15_m25_volcano_badge` **108.7 s / 2 战 / 3 白屏**)。
**检查点集与旧 57 档逐字节相同**(新增的 3 档之外只有 `manifest.json` 的元数据动了:
battles 554 → 556、captured_at、档数)—— 本片的两处引擎改动(IMPRISON 修法与新增单测)
没有让任何一段旧腿的落点漂一格。**出大宅的那条路**是雕像状态机走两遍:B1F (27,5)
按下来(flag 落)才有 (33..35,20..21) 那一行地下室地板通往 (33,29) 楼梯,而 1F 的楼梯
口袋要 flag **立着**才连得上东门 (34,33) —— 驱动自己的 BFS 量到的是 1F 同一个落点
**121 格(flag 落,出不去) vs 225 格(flag 立)**、B1F 的 **422 格 vs 577 格**;
1F 前门那一半与楼梯那一半本来就不通(作业单写的"出大宅 → 正门"在 ROM 里走不通)。
**本片动了一次引擎**:`battle.rs` 的 IMPRISON 把"我方出招"那一支判在**自己的招表**上
(恒真)⇒ 对面用过 IMPRISON 之后我方每一招都被印住 —— 红莲道馆 QUINN 的 NINETALES L36
(空 `.moves` 的初招里有 IMPRISON)因此把这一场变成不可能赢(两趟同一条腿的现场逐字节
相同:`beat {len:64,t:54}`、8000 次 A 不推进),按原作 `GetImprisonedMovesCount`
(src/battle_util.c:426-448)"只锁 imprisoner 自己也会的那几招"改掉,并加了回归单测。
答题门的题面/答案表、门 4 的 `imp 1` 栅栏、以及钥匙门的**三处小差**(端口读包里的
SECRET_KEY 而不是 `VAR_TEMP_1`;台词手写 "The door is locked..." 而原作是省略号;
推开是 `place` 一帧而不是 `applymovement`)都在 `docs/regression-m1057/notes.md`。

**实测(M1055,2026-10-01)**:m24(海路 + 海之洞穴 + 红莲镇 + 大宅的 SECRET KEY)写进表之后,
单腿 **PASS ×2(55.9 / 46.3 s,11 / 11 战、0 / 0 白屏)**;线性抓档那趟 **24/24、554 战 /
22 白屏、2162.6 s**、检查点集 **57 档**(24 里程碑 + 33 子边界,manifest `status: pass`)。**这一片第一次在户外用 Surf**:队伍里没人学得会 HM03(CHARIZARD/ODDISH/RATICATE/
PIDGEY 的 HM 表里都没有)、包里也没有钓竿,所以腿的第一段 errand 是玩家自己的——紫堇 House2 的
GOOD ROD、19 号路沙滩的钓点(HORSEA 60% / MAGIKARP 20% / KRABBY 20%)、鱼在队伍页学 HM03。
**Surf 的三个数字**(单测 `surf_outdoors_carries_the_player_onto_route19s_sea` 钉住):落点 = 面前
那一格(`UseSurfEffect_1`),水上一格 **16 帧**(`MOVE_SPEED_NORMAL`,与陆地同速),上岸是
**32 帧**的 special 跳(`CreateStopSurfingTask` + `JumpDistance::Normal::special_frames`);
三条水路(`Route19`/`Route20`/`CinnabarIsland`)的水面表全是 **TENTACOOL L5..40**(单测
`the_sea_routes_water_table_is_tentacool`)。**两处与原作不同的地方**记在
`docs/regression-m1055/notes.md` §3.4:一是**走法网格看不见方向性挡格**(海之洞穴 B3F 的
(28,14) 是 `MB_IMPASSABLE_NORTH` 但 collision 位是 0,快照读作可走的 `g`;驱动改用
(25,14)/(25,15) 那条出水口,单测 `seafoam_b3fs_bank_is_directionally_impassable` 钉住),
二是调试状态没有 `surfing`/`player_riding`(驱动只能拿落点是不是 `~` 当凭据)。
**Route 20 的两片海水不连通是原作的地图事实**(ROM 自己的海岩带碰撞位),作业单写的
"19 → 20 → 红莲镇"必须把海之洞穴的四层算进去;本片走的那条是
1F→B1F→B2F→(24,8) 洞下 B3F→水道(静水布局)→(25,15) 上岸→(31,16)→B2F→B1F→1F→东口,
**不需要 STRENGTH**。

**实测(M1053,2026-10-01)**:m23(狩猎地带原路出园 → 紫堇的中心/商店 → 道馆隐形墙迷宫 →
KOGA)写进表之后,单腿 **PASS ×2(30.5 / 31.3 s,11 / 11 战、0 / 0 白屏)**;线性抓档那趟
**23/23、537 战 / 22 白屏、2148.4 s**、检查点集 **51 档**(23 里程碑 + 28 子边界,引擎
`d2a8cece`,manifest `status: pass`)。与旧 47 档逐字段对拍:**47 个全部"除 `play_frames`
外逐字段相同"**(40 个的 `play_frames` 动了,状态字段一个都没动,§4)。
并行门 **23/23**(578 战 / 14 白屏、最慢段 271.7 s、墙钟 272.5 s;新的 `seg13_m23_soul_badge`
26.2 s)。**本片没有为隐形墙写任何代码**:墙就是 collision 位=1 的 metatile 642(behavior
`MB_NORMAL`、外观与地板差 8 个像素),原作也没有"显形"机制,端口读同一份 `map.bin` —— 迷宫
只是一次普通 `walk`(53 步,绕开六名馆员的站位;纯碰撞最短路 51 步会穿过 KAYDEN 的 (12,16)),
馆员的视线把每个绕行都封死,于是至少打一场。M1053 当时**一处端口缺口**是驱动侧绕过的:入口屋的
`ExitWarpIn`/`ExitEarly` 出园戏端口没有(出园只做记账 `exit_safari`),落点 (4,1) 上方那条
计数器行 (3..5,3) 立刻重新武装,出屋时会被再问一次买票。**M1054 把它补上了**:
`special ExitSafariMode` 接进执行器、`SafariZone_EventScript_TimesUp` 进引擎脚本表(抽取器
重跑:map scripts 183 → **184** runnable、engine 7 → 8),进园那一步给
`VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE` 置 2,出口垫进门的 OnFrame 于是按原作分派
(`ExitEarly` 问"Are you going to leave the SAFARI ZONE early?"、答 NO 回 (26,30)、答 YES
收回球并走下计数器行);步数归零走 `TimesUp`(SE_DING_DONG + PA 台词 + warp 回屋)。两条
ROM 的锁规则同时落地:`ProcessPlayerFieldInput` 在锁场地/锁门时不跑(coord 事件与 OnFrame
都因此不误触发),白屏也照 `Overworld_ResetStateAfterWhitingOut` 清这个 var。驱动侧原来的
绕法(`safari_house_out` 答 NO)退休,改成照原作回答自己的出口戏,断言只加不减。

**实测(M1050,2026-10-01)**:m22(卡比兽 → 陆路紫堇 → 狩猎地带的 HM03)写进表之后,
单腿 **PASS ×2(210.9 / 747.4 s,21 / 19 战、0 / 2 白屏)**;线性抓档那趟 **22/22、521 战 /
21 白屏、2284.5 s**、检查点集 **47 档**(22 里程碑 + 25 子边界,引擎 `f7a0b7f8`,manifest
`status: pass`)。与旧 42 档逐字段对拍:9 个逐字节相同、26 个只动 `play_frames`(统一
−4199 帧)、7 个(`m20_silph_co` / `m20c_rival` / `m20d_giovanni` / `m21*`)是 M1044–M1048
的引擎改动留下的战斗账(m22 的改动对 m19/m20/m21 的腿码一行没动,见
`docs/regression-m1050/notes.md` §4.2)。**这 11 格是驱动模型的账**:WEST 区被真实的高差
悬崖切成两半、神秘小屋那一半的唯一入口是 NORTH 区的**西口**;旧驱动在东口规划了一条穿
悬崖的 61 步线、被引擎按原作规则拒一步学一格墙,1200 次 replan 不收敛。修法:`get_map`
快照加 `elev` 层(唯一进 `crates/` 的一处,加一条单测)、`bfs`/`nav_to`/`walk`/`take_door`
加 `elev_aware`(默认关,旧腿不受影响)、`SAFARI_WEST_STAND` 改西口、safari 四段全开;
`m22d_safari` 挪到 HM03 之前(抓档的两条自检要它和里程碑不同档)。并行门本片收在
`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`:**22/22**(567 战 / 14 白屏、
最慢段 308.1 s、墙钟 308.7 s)。切点在这一片从 `--plan auto` 换成那份计划表:auto 的第一趟是
21/22,红的是 `seg09_m21a_kit`(`m17_saffron_city` 起跑、m18+m19+m20 三条腿一段)在
Silph Co. 11F 的 GIOVANNI —— 从配齐道具的 `m20a_saffron` 起跑,同一条腿 **63.8 s、1 次白屏**
就过,所以计划在那一档多切一刀(m20 腿的重试梯级同时 3 → 6;线性抓档那一趟自己也用了 2 次)。
逐格表、图、协议账与两次实验见 `docs/regression-m1050/notes.md` §1/§4/§6。

**实测(M1042,2026-09-30)**:修的是 M1041 §5 报出的**保真缺口**(塔顶富士的手写分支缺
`FLAG_HIDE_TOWER_FUJI` / `FLAG_RESCUED_MR_FUJI`),于是 **m19 的终点状态变了** ——
`m19_poke_flute` 档从"`FLAG_RESCUED_MR_FUJI=false`、富士还站在 7F (11,4)、萨哈守卫还堵在
门口 (33,31)"变成"三旗标齐、富士不在塔上、门口空的"(A/B 见
`docs/regression-m1042/notes.md` §7.2)。按 `RECAPTURE_WHEN` 的"引擎改了里程碑状态是什么"
**重抓检查点集**:线性那趟 **PASS、19/19、484 战 / 17 白屏、1940.9 s、33 档**(引擎
`ccfcb155+m1042`,`captured_at 2026-09-30T18:52:36+08:00`)。`m01..m18` 与 14 个子边界的档
sha256 **逐档不变**(引擎改动只在 m19 的 7F 之后才写状态),变的只有 `m19_poke_flute`
(`9b2081a6ac…` → `fb9e8ce934…`)。
并行 `--plan auto` **19/19 全绿、exit 0**(计划 10 段、`--jobs 8`、整场 288.7 s、最慢段
288.0 s = `seg08_m12_bill_ticket`、`battles 528 / whiteouts 11` 求和只报)。计划这一次切在
`m15_rock_tunnel`(M1041 切在 `m18b_lift_key`)—— 切点来自 manifest 的**墙钟**,
`leg_seconds` 会随抓档那趟的机器负载漂,于是 m18 的整条腿落进了 `seg10` 自己的骰子流,
照出 m18 车道的一处**驱动脆弱点**:B2F 的 `Grunt`(`MOVEMENT_TYPE_LOOK_AROUND`、家格 (20,6))
被视线叫到 (21,6) 之后**留在原地**(他那一行没有 `removeobject`),而车道是用"按一次走一格"
的 press 走的。`hideout_lane` 的"落点被占"分支(绕一格)是修法,单段验证 PASS 162.0 s、
之后并行 19/19;**只加分支、成功路径没动,33 个档的 sha256 逐档不变 ⇒ 不需要再重抓**。
根因、两版修法与原始输出见 `docs/regression-m1042/notes.md` §7.3。

**实测(M1037,2026-09-30)**:**18/18 全绿**、`--plan auto` 切成 **10 段**、`--jobs 8` 下
整场 **322.3 s(5.4 分,最慢段 321.7 s = seg08_m13_captain_hm01)**、`sum_segment_seconds`
1285.7 s、`battles 508 / whiteouts 7`(求和,RNG 不同相,只报不断言);检查点集 **29 档**
(18 里程碑 + 11 子边界,引擎 `b442a606`,线性抓档那趟 **18/18、459 战 / 18 白屏、1799.5 s**)。
**m18 的尾巴(M1037 续)**:`--from m18c_lift --until m18_silph_scope` 在段跑里曾经**确定性红**
——那份档的队长 CHARIZARD L40 是 **0 HP**(包里没有 REVIVE),段自己的骰子下 B4F 东的门卫 +
Giovanni 必输;改法是**只动 `m18c_lift` 之后**(`b4f_kit`:队伍不合格就"下电梯 → 游戏厅 →
彩虹中心治疗 → 原路回来",合格时零开销),**不需要重抓**,两次单跑 **PASS(37.6 s / 37.8 s)**、
并行 10 段里的 `seg10` **36.3 s 绿**。配方/根因/原始输出见
`docs/regression-m1037/notes.md` §8。

**原待办(M1037 首片,已由父代理完成)**:m18 的**检查点重抓**(`playthrough_frlg.py --checkpoints
scripts/playthrough-checkpoints --output …`,~30–35 分钟)与 `playthrough_parallel.py
--jobs 8 --budget 240` 的 **18/18** 尚**未跑**(会话时间不够,作业单允许留到下一片);
m18 的三个子边界(游戏厅后门 / Lift Key / 电梯到 B4F 东)没有档时 `--plan auto` 切不开,
所以下一片的第一件事就是重抓。m18 自己的配方、十趟调试的红点与四处驱动教训见
`docs/regression-m1037/notes.md`。

**实测(M1033,2026-09-30)**:m17(茶 → 7 号路城门 → **萨哈市**;道馆门口的火箭队是
**原作的封锁**,沼泽徽章要等清掉西尔佛公司——见 `docs/regression-m1033/notes.md` §1.4/§5)
之后,`--plan auto` 切成 **10 段**,`--jobs 8` 下 **17/17 全绿、墙钟 288.2 s(4.8 分,
最慢段 287.6 s)**;线性抓档那趟 **17/17、452 战 / 17 白屏、1825.7 s**(25 档)。
重抓后 23 个档的 sha256 变了(引擎 580c800f → 78cb2657,存档带帧钟)、只有 `m01_boot` 逐字节不动。
过程里照出两处驱动 bug(岩山洞出口的"学招"提示挡住转向:确定性红了两趟,
`take_door` 的退出循环 + `Game.face` 的退框),逐段账与现场见该 notes §4。

## 4. 本轮发现(交付失败证据,不改游戏行为)

1. **Route1 职员赠药缺失(已修复,M357)**:固定源
   `Route1_EventScript_MartClerk` 在 `FLAG_GOT_POTION_ON_ROUTE_1` 门禁下
   赠 POTION ×1;首轮探针只拿到失败证据
   (`docs/regression-m356/gap-probe-report.json`),随后按语义实现(见
   PROGRESS M357),探针毕业为正式场景。`--probes` 机制保留给未来的缺口
   探针(当前列表为空)。
2. **2 个 icons 测试在 rustc 1.95 失败(已修)**:`front_and_icon_form_dispatch`
   /`back_form_dispatch` 用 `std::ptr::eq` 断言 `include_bytes!` 切片;优化
   器复制静态常量后指针不同、内容相同。改为字节相等(`assert_eq!`),555
   测试恢复全绿——这正是"测试基线必须绿才有回归价值"的实例。

## 5. 视觉 oracle(M358)——原版 ROM 像素对照

对齐 pokered visual-oracle MVP,但**只用 mGBA 出帧,零内存读取**——没有
Lua 状态快照、没有 SaveBlock 偏移表、没有双转录校验,这正是 M351-M353
真机对比"成本过高"的根源;状态对齐改用 **mGBA savestate**(一次性把
新游戏开场驱动到位后存 state,日常即"载 state → 定帧截图")。

```bash
# 一次性:构建无头驱动(需 homebrew libmgba)
clang tools/mgba/headless.c -o /tmp/mgba-headless \
  -I$(brew --prefix)/include -L$(brew --prefix)/lib -lmgba
# 全流程:setup(首次 ~90s,含驱到研究所对手战的链条)+ 四场景对照 + 校准,~21s
python3 scripts/visual_oracle.py --output /tmp/vo-run
```

- **场景**(稳定、无游走 NPC):`bedroom`(开场演出结束、出生点下一格)、
  `house_1f`(1F 楼梯下方)、`pallet_outdoor`(自家门口 (6,8))、
  `battle_oaks_lab_rival`(研究所对手战,行动菜单定格,见 §5.3)。
  ROM 侧配方要点:新游戏 A 连打开场、台词清场
  (A 关闭后 B 防查看文本重开)、向下一步脱离 NES 朝向、下楼楼梯须从
  (11,2) **长按 LEFT** 进入(UP_LEFT_STAIR_WARP 的拖带机制,短按进格
  不触发)。
- **对照规则**:双方帧先量化到 GBA 5-bit/通道再精确比;±8px 平移搜索
  区分相机漂移与真实差异;diff bbox 定位;合成图(ROM | OURS | DIFF 热区)
  落盘。
- **校准**(不过则退出码 1):ROM 同 state 复拍 = 0;Rust 同状态重放
  = 0;注入 8×8 灰块精确检出 64px 且 bbox 正确。
- **判定**:verdict=pass(≤0.5% 且偏移 [0,0])/needs_review;退出码只代表
  实验有效,不代表画面一致(pokered 原则:视觉百分比本身不证明 bug)。

实测(2026-09-10,两轮独立复跑):**bedroom 0.00%(0px)、house_1f 0.00%
(0px)**,偏移 [0,0],校准 3/3 通过,全流程 8.2s。重制版渲染管线(图块、
调色板、玩家精灵、相机)在与真机可比的场景内**像素级一致**。报告与合成图
归档 `docs/regression-m358/`。

**M381 覆盖为 4 场景**:前三者仍 0px;新增战斗场景 **31.888%**
(needs_review,如实报告)——同帧里背景与两只战斗精灵 0 diffs,差额集中在
HP 框 / 行动菜单框 / 消息框,详见 §5.3 与 `docs/regression-m381/`。

### 5.1 配方过程中的坑(防止复踩)

- 输出目录/`head` 管道都会 SIGPIPE 杀掉无头进程,证据要用重定向落盘;
- 卧室出生朝上的 NES 查看文本:A 关闭后同朝向的下一个 A 会重开(奇偶
  陷阱),B 关闭 + 走一步断朝向才稳定;
- FRLG 开场标题有自动循环(标题→大木独白→标题),START 窗口约在
  帧 1900±;菜单光标默认 NEW GAME,CONTINUE 需先按 DOWN;
- 当前 .sav 挂载在无头驱动下未生效(START 直入新游戏;flash 日志显示
  bank switch 异常),CONTINUE 场景暂缓——与 M353 行为不一致,待归因。

### 5.2 片头(标题画面)对照与修正(M359)

标题此前未对照——Rust 侧 `TitleScreen` 只在窗口模式。M359 补齐:

- **静态层修正(pass 门禁,0px)**:旧实现从 256px 素材表裁 166px 居中,
  与真机近全宽的 wordmark 差一个量级。现改为**中位数静态板**:真机标题
  帧 ×9(间隔 24 帧错开余烬位置)逐像素取中位数,烤成完整
  `title_screen.bin`(wordmark/banner/Charizard/花田/PRESS START/版权条
  全部烤入,余烬无一冻结);同时删除自造的 PRESS START 16 帧闪烁(真机
  实测常显,仅 59px 级微光)与错位的版权行。
- **动态层移植(报告不门禁)**:花田动画 = `Task_FlameSpawner` 余烬粒子
  系统,已按反编译逐项移植——ISO_RANDOMIZE1 LCG(seed 30840)、每 18 帧
  一组 16 粒(首粒 50% 空焰抑制、15 个 sFlameXPositions 跟随粒、
  tOffsetX 0..3 循环)、速度公式(vx=rand%4-2、vy=rand%8-16)、固定点积分
  (sx-=vx; sy+=vy)、动画帧序 3+6×9=57 帧寿命、出场销毁阈值。粒子相位
  对 ROM 场景起点不可知,属混沌层:pokered 原则——报告密度,不门禁。
- `--screenshot --title --frames N`:标题帧先行推进,支持对齐捕获。
- 实测:`scripts/title_compare.py`——静态两带 **0px**,verdict pass;余烬
  带 2827px(密度相当,相位不同)。证据 `docs/regression-m359/`。

### 5.3 战斗屏对照(M381,审计 P2#13"1 场战斗")

第 4 个场景 **`battle_oaks_lab_rival`**:大木研究所首次对手战
(`TRAINER_RIVAL_OAKS_LAB_SQUIRTLE`,我方 CHARMANDER Lv5),两边都停在
**行动菜单**定格(`What will CHARMANDER do?` + `FIGHT/BAG/POKéMON/RUN`,
两体满血、不引入伤害随机数)。

- **为什么是这场**:FRLG 的 Route 1/Route 2 **没有训练家**
  (`data/maps/Route1/scripts.inc` 无 `trainerbattle`),全游戏第一场训练家
  战就是研究所对手战;它由实验室 8 行 (5/6/7,8) 的三个 coord 事件触发,
  双方物种/等级固定,是到达成本最低且全确定的一场。
- **ROM 侧配方**:一次性 setup 从新游戏一路驱到"大木拦截 → 研究所 →
  御三家场景 → CHARMANDER → 昵称选 NO",存 `battle_oaks_lab_rival.ss1`
  (实验室 (10,5) 自由态);场景脚本 `DOWN 32 → LEFT 64 → DOWN 16` 踩进
  (6,8) 触发格,再以 88 帧间隔点 A **39 次**(第 39 次正好关掉大木最后一句
  教程台词、菜单弹出;第 40 次就进 FIGHT 招式表)。
- **Rust 侧配方**:文档化前置注入 `warp PalletTown_ProfessorOaksLab 5 5`
  + `give_pokemon CHARMANDER 5` + `set_flag starter_chosen`(真实剧情链会置
  的同一位),其余真实输入;断言 `battle.terrain == 8` 与 `phase == menu`。
  **未新增任何 debug 命令**。
- **防呆**:菜单帧后再拍一张(+30 帧)要求 ROM 自比
  `rom_stability_diff_pixels == 0`——菜单不收输入不前进,驱动跑偏进动画
  会立刻非 0。
- **实测(engine 37b74bd + 工作树 battle.rs)**:`bedroom`/`house_1f`/
  `pallet_outdoor` 仍 **0.00%(0px)**;`battle_oaks_lab_rival`
  **31.888%(12245px)**,偏移 **[0,0]**,bbox **[8,14,240,160]**,verdict
  needs_review(如实报告,不做排除、不为通过调门禁);校准 3/3,全流程
  20.7s。差额分布:行动菜单框 98%、我方 HP 框 69%、敌方 HP 框 42%、
  消息框 19%、**背景与两只精灵 0px**。证据 `docs/regression-m381/`
  (`visual_oracle/summary.md` 有完整表与配方)。

## 6. 边界与后续

- 内容场景是**带状态前置的局部 playtest**:不证明从真白镇步行可达(那是
  playthrough 基线的职责);满包边界未做(重制版背包无容量上限,GAP 已
  挂账"无容量上限"本身即偏差)。
- 视觉 oracle(真 ROM 截图 vs 重制版截图、灰阶归一化、注入校准)见 §5
  (M358 起,现已 4 场景;战斗屏只是"行动菜单定格"一帧,菜单/过场/招式
  动画/场景切换仍未与真机比过像素)。
- 命名屏驱动配方(↓×4 →→ A 选 END,空输入确认默认 RED/BLUE)对
  intro 内嵌命名屏与 PC 盒命名通用,可复用到后续场景。

## 7. 数据审计脚本（M367 起，对齐 open-pokered 的 verify_*_data.py）

open-pokered 对"数据即事实"的表（招式动画表 / 招式音效表 / 叫声表）配
**逐字节审计脚本**：独立重解析 pret 反汇编，与被审表逐项 diff，要求
0 diffs——数据表一旦被手工补丁悄悄改坏，由门禁（而非肉眼）负责发现。
本仓库此前只有"生成器 + 手工补丁"，审计发现 `assets/trainers.json` 的
`ai_flags` 就是这类损坏（643 行缺键 → serde 默认 0 → AI 全关，见
FIDELITY_AUDIT §2.2#1）。M367 起引入同类脚本。

```bash
# 训练家表：assets/trainers.json vs pret/pokefirered 四份源文件
python3 scripts/verify_trainers_data.py            # diff 模式，0 diffs 才退出码 0
python3 scripts/verify_trainers_data.py --stats     # 只看分布（旗标/道具/双打/队伍）
python3 scripts/verify_trainers_data.py /path/to/pokefirered   # 指定 decomp 检出
```

- **独立性**：审计器不复用 `convert.py` 的正则（那是"被审对象"的一半），
  而是**逐行状态机**重解析 `trainers.h` / `trainer_parties.h` /
  `battle_main.c`（gTrainerMoneyTable）/ `battle_ai.h`（AI_SCRIPT_* 位值），
  与被审 JSON 逐字段比对（id/name/class/money_mult/party 四元组/items/
  ai_flags/double_battle），另有行数、缺行、多行三项结构检查。实测 0 diffs
  （742 训练家 / 1650 只宝可梦 / 60 道具行 / 33 双打行）。
- **校准**：注入三类故障——旗标篡改（1↔7）、队伍等级 +1、删除一行——
  审计器分别以 1 / 1 / 2 条 diff、退出码 1 检出；真实数据 0 diffs。
- **规矩**：改动 `assets/trainers.json` 或 `extract_trainers()` 之后必须
  重跑本脚本并保持 0 diffs；`cargo test -p firered-data` 的
  `ai_flags_match_decomp` 是它的常驻轻量代理（钉住 657/85 分布）。

第二个审计脚本（M374）：`scripts/verify_pokemon_data.py` —— 生长曲线
（`species_info.h` ↔ `assets/growth.json`，386 物种）与碎岩遭遇表
（`wild_encounters.json` ↔ `assets/encounters.json`，14 图）；同样要求
0 diffs，注入故障（曲线替换 / 槽位删除）已校准为退出码 1。改动这两份资产
或 `extract_growth()` / `extract_wild_encounters()` 之后必须重跑。

第三个审计脚本（M379）：`scripts/verify_battle_art.py` —— 战斗美术
（`assets/battle_terrain/*.bin` 与 `assets/trainer_pics/*`）。

```bash
python3 scripts/verify_battle_art.py                 # 0 diffs 才退出码 0
python3 scripts/verify_battle_art.py /path/to/pokefirered
```

- **独立性**：不复用 `convert.py` 的合成代码（它填的是扁平 RGBA 缓冲），
  而是**用 PIL 图像路径重新合成** 20 张 272×168 战斗背景（240×160 视图 +
  M881 的左右各 16 px 与 M1034 的上下各 4 px 余量，`index.json` 的
  `width`/`height` 一并核对；tilemap 32×32 + 8 图块宽 4bpp 片 + 48 色
  JASC-PAL + textbox 双 bank，纵向按地图的 32 tile 高回绕），逐字节比对；
  训练家立绘则从 `src/data/graphics/trainers.h` 的 INCBIN 路径、
  `front_pic_tables.h` 的 `TRAINER_SPRITE` 映射与 `trainers.h` 的
  `.trainerPic` 三处独立重解析，逐像素比对 RGBA（含 index 0 透明），并交叉
  检查 `assets/trainers.json` 的 `pic` 字段是否都落在立绘表里。
- **实测**：20 背景 / 148 立绘 **0 diffs**（148 项中 146 个源文件，2 项共用）。
- **M380 扩展**：同一脚本再验战斗界面——BG0 文本框框体（独立重合成 tilemap）、
  从 `battle_interface.c` 的 `#define B_INTERFACE_GFX_*` **现解析**每个元素条的
  首 tile 与长度再逐字节比对 10 条元素（HP 条三色九档、EXP 条、五种状态徽章、
  左端盖）、脚下阴影与两份调色板。合计 20 背景 + 148 立绘 + 10 元素 **0 diffs**。
- **规矩**：改动 `extract_battle_terrain` / `extract_trainer_pics` 或这两份
  资产之后必须重跑；`cargo test -p firered-data` 的 `battle_bg::tests`
  是常驻轻量代理（20 张屏幕互异、地形选择规则、立绘非空）。

## 8. 战斗表现层的断言（M379）

- **内容回归 `league-endgame-ladder`** 新增 6 处 `st.battle.terrain` 断言：
  Giovanni **12/LEADER**、Lorelei **15**、Bruno **16**、Agatha **17**、
  Lance **18**、Champion **19** —— 一次跑通即证明"训练家职业 > 地图场景 >
  脚下 tile"三层优先级在真实剧情流程里都对。协议里可直接数出
  `"terrain": 12/15/16/17/18/19` 计数（`docs/regression-m379/league_terrain_counts.txt`）。
- **内容回归 `route14-twins-double-battle`**（M379 新增第 11 例）：Route 14
  双胞胎的 `trainerbattle_double` 对象脚本——`extract_dialogues` 曾漏掉这种
  形式（M319 是手工补的 Route12 那一对），补上后原作 13 对情侣/双胞胎
  （26 个对象）全部拿到 `trainer_id`。本用例用真实输入走进视线：必须进入
  **dbattle**（而不是单打）、打赢后两人一起退役（同一 trainer_id）、
  再走一次不再触发。
- **战斗界面贴图的断言（M380）**：数据层 4 例（框体透明区/内区/金边、HP 条九档
  填充由空到满、徽章是 24×8 且有图、`healthbox.pal` 四个槽与阴影非空）+ 引擎层
  3 例（屏幕上真的出现文本框内区与金边、面板填充/描边等于 `healthbox.pal` 2/6、
  HP 条满血画绿元素 10% 画红元素、中毒徽章像素落在面板里）。
- **golden trace 隔离法**：debug 状态加字段会让 `golden_traces_hold` 失败，
  按文档重生成之外，M379 用"摘字段重生成 → 逐字段 diff → 恢复重生成"
  证明**只多这两个字段**（`docs/regression-m379/golden_trace_isolation.txt`）。
