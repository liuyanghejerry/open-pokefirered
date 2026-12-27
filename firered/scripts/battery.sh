#!/bin/bash
# M860 — the routine battery: every gate this repo has, one command.
#
#   bash scripts/battery.sh                        # the whole sweep, ~28 min
#   bash scripts/battery.sh --quick                # the fast loop, ~3 min
#   bash scripts/battery.sh --only oracle,content  # a few stages
#   bash scripts/battery.sh --only playthrough_full  # the linear authoritative gate, ~29 min
#   bash scripts/battery.sh --out /tmp/mine --rom-sav /tmp/m851b/rom.sav
#
# Why one command: M859 ran `visual_oracle.py` whole for the first time since
# M683 and four scenes came back red — two of them (`field_party`,
# `field_party_menu`) had been red since M848, and the three others were stale
# drivers nobody had re-run (docs/regression-m859/notes.md).  The routine
# battery only ever ran a subset, so nothing caught them.  This is the whole
# set, with an exit code that means something.
#
# Three rules it keeps:
#
#   * stages run SERIAL.  The mGBA side shares one `tools/mgba/visual_script.txt`
#     (the headless driver reads the script from that fixed path), so two
#     emulator stages at once would overwrite each other's script.
#   * every stage gets its own freshly emptied subdirectory of --out: the
#     oracle, content and playthrough drivers refuse a non-empty one (they
#     never overwrite evidence).
#   * a stage's PASS/FAIL is the stage's OWN exit code.  Never
#     `python3 … | tail`: that reports tail's status, which is how M859's
#     battery log came back reading "oracle exit: 0" on a run that had died
#     (docs/regression-m859/notes.md §4).
#
# Stage ids for --only: architecture app_tests data_tests mobile_tests web_check web_runtime bdd pokecenter pokemart item_use \
#   move_effects ability_effects pc_storage game_corner safari_zone field_moves daycare evolution_learn \
#   trades_obedience double_battle trainer_tower fishing_capture_whiteout frlg_systems ui_cards_options boot_intro female_player \
#   mystery_ereader_berry dungeon_puzzles_poison sevii_islands battle_economy_sight \
#   help_system npc_records_stickers quest_log_previews mail_easychat_markings gifts_statics_shiny battle_tutorials_ai_flows \
#   pokedex_deep bag_containers hof_credits_diploma_save field_cutscenes_weather_bgm cable_club_link_gates link_wireless_multiplayer \
#   genetics_natures_friendship_memo hidden_items_badges_rivals cross_version_link_union battle_extreme_timing_ko gba_sav_interop \
#   scenarios content oracle playthrough playthrough_full boot title menu field_move level_up dex
#   evolution coverage coverage_calibrate story_text pokemon_data
#   trainers_data field_moves_table move_anim blocking
#
# `playthrough` (M1024/M1025) is the *segmented parallel* run: the milestones are
# cut at their checkpoint saves (`scripts/playthrough-checkpoints/`, captured by
# an earlier linear run) and played side by side by
# `scripts/playthrough_parallel.py`.  M1025 added the *sub-boundaries* — cut
# points inside the three long legs (m07's grind, m11's two grinds, m10's
# kit/catch/two grinds, m15's kit) — and `--plan auto` now cuts wherever the
# capture's own leg times say a segment would pass `--budget 240`: the M1024
# wall clock was the longest *milestone* (m10: 799 s of an 800 s run), the
# budgeted plan's is the budget plus queueing (~4-5 min at `--jobs 8`).
# M1050 pins the cuts in `scripts/playthrough-plan.json`: the auto shape plus
# one more cut at `m20a_saffron`, because Silph's climb (rival + GIOVANNI) is a
# dice ladder — from `m17_saffron_city` a segment burns every retry it is given,
# from the kit's own boundary it passes on its first (M1050 §6).
# `playthrough_full` is the old linear walk
# of the whole table — the authoritative gate, ~27-29 min, kept for the runs
# that want one process's dice and one process's story (the checkpoint set's own
# re-capture is exactly this command with `--checkpoints`).  It is a valid
# `--only` stage but NOT in the routine sweep (see DEFAULT_SKIP below): the
# segmented run covers the same 17 milestones in minutes (m17, M1033, is the
# tea + Saffron's gate), and the linear one is
# the opt-in gate for the commits that want it.
#
# `evolution` (M865) is `scripts/evolution_compare.py`: the evolution
# cutscene's own frame-by-frame comparison.  It needs the ROM probe's PNGs
# (`--rom`, default /tmp/m863-rom — the M863/M864 run); a missing directory
# fails the stage rather than skipping it (`$EVO_ROM` overrides the path).

set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
export SDL_AUDIODRIVER=${SDL_AUDIODRIVER:-dummy}
export RUST_MIN_STACK=${RUST_MIN_STACK:-33554432}

OUT=${OUT:-/tmp/battery}
QUICK=0
ONLY=""
ROM_SAV=""
EVO_ROM=${EVO_ROM:-/tmp/m863-rom}

usage() {
    sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
    case "$1" in
        --quick) QUICK=1 ;;
        --only) ONLY=${2:-}; shift ;;
        --only=*) ONLY=${1#*=} ;;
        --out) OUT=${2:-}; shift ;;
        --out=*) OUT=${1#*=} ;;
        --rom-sav) ROM_SAV=${2:-}; shift ;;
        --rom-sav=*) ROM_SAV=${1#*=} ;;
        -h|--help) usage; exit 0 ;;
        *) echo "battery: unknown argument '$1' (try --help)" >&2; exit 2 ;;
    esac
    shift
done

# The full order.  The emulator stages are the slow ones and are kept apart;
# the corpus verifications are all read-only and quick.
STAGES="architecture app_tests data_tests mobile_tests web_check web_runtime bdd pokecenter pokemart item_use \
move_effects ability_effects pc_storage game_corner safari_zone field_moves \
daycare evolution_learn trades_obedience double_battle trainer_tower fishing_capture_whiteout frlg_systems ui_cards_options boot_intro female_player \
mystery_ereader_berry dungeon_puzzles_poison sevii_islands battle_economy_sight \
help_system npc_records_stickers quest_log_previews mail_easychat_markings gifts_statics_shiny battle_tutorials_ai_flows \
pokedex_deep bag_containers hof_credits_diploma_save field_cutscenes_weather_bgm cable_club_link_gates link_wireless_multiplayer \
genetics_natures_friendship_memo hidden_items_badges_rivals cross_version_link_union battle_extreme_timing_ko gba_sav_interop \
scenarios content oracle playthrough \
playthrough_full boot title \
menu field_move level_up dex evolution coverage coverage_calibrate story_text \
pokemon_data trainers_data field_moves_table move_anim bgm_audit blocking"

# --quick drops the long ones (oracle ~7 min, playthrough ~5 min,
# field_move ~2 min, evolution, web_runtime) — the loop for working on something, not the
# gate.
QUICK_SKIP="oracle playthrough playthrough_full field_move evolution web_runtime"

# Kept out of the routine sweep but still a valid `--only` id: the authoritative
# linear playthrough, which the segmented `playthrough` stage already covers in
# a third of the clock.  Run `bash scripts/battery.sh --only playthrough_full`
# before a commit that wants the one-process gate (or after touching a
# milestone leg: it is also the checkpoint set's re-capture, with --checkpoints).
DEFAULT_SKIP="playthrough_full"

desc_for() {
    case "$1" in
        architecture) echo "模块依赖、默认输入与兼容入口大小" ;;
        app_tests)  echo "firered-app 单测（0 failed 是硬要求）" ;;
        data_tests) echo "firered-data 单测（含本地原版 ROM 图块调色板逐字校验门禁）" ;;
        mobile_tests) echo "firered-mobile C ABI 端到端集成测试（默认关闭与开启 click-navigation 双配置）" ;;
        web_check)  echo "firered-web 编译检查" ;;
        web_runtime) echo "firered-web 浏览器音频检查与 WASM 端到端回归（w01–w09）" ;;
        bdd)        echo "BDD Gherkin 行为规范验收（scripts/bdd.py：含中英文 .feature、中心回复、商店购买与二周目门禁）" ;;
        pokecenter) echo "宝可梦中心多情形回复专项回归（scripts/pokecenter_regression.py：pc01–pc10）" ;;
        pokemart)   echo "友好商店多情形购买专项回归（scripts/pokemart_regression.py：pm01–pm10）" ;;
        item_use)   echo "全类别道具使用效果专项回归（scripts/item_use_regression.py：iu01–iu12）" ;;
        move_effects) echo "全部354招式战斗结算效果专项回归（scripts/move_effects_regression.py：me01–me12）" ;;
        ability_effects) echo "全部77特性触发机制专项回归（scripts/ability_effects_regression.py：ab01–ab12）" ;;
        pc_storage) echo "PC宝可梦寄放与道具仓库专项回归（scripts/pc_storage_regression.py：ps01–ps10）" ;;
        game_corner) echo "玉虹游戏城老虎机与景品兑换专项回归（scripts/game_corner_regression.py：gc01–gc10）" ;;
        safari_zone) echo "野生狩猎地带投石投饵捕获专项回归（scripts/safari_zone_regression.py：sz01–sz10）" ;;
        field_moves) echo "场外12种地图技能多情形与徽章门禁专项回归（scripts/field_moves_regression.py：fm01–fm12）" ;;
        daycare)     echo "培育屋寄放、生蛋遗传与孵化专项回归（scripts/daycare_regression.py：dc01–dc10）" ;;
        evolution_learn) echo "进化分支、升级学招与定点教学回忆遗忘专项回归（scripts/evolution_learn_regression.py：el01–el10）" ;;
        trades_obedience) echo "NPC通信交换、外来宝可梦服从度与姓名评定专项回归（scripts/trades_obedience_regression.py：to01–to10）" ;;
        double_battle) echo "双打战斗专属规则与连携机制专项回归（scripts/double_battle_regression.py：db01–db10）" ;;
        trainer_tower) echo "七之岛训练家之塔四赛制与屋顶奖品专项回归（scripts/trainer_tower_regression.py：tt01–tt10）" ;;
        fishing_capture_whiteout) echo "三竿钓鱼、特殊球种捕捉溢出与全灭扣款专项回归（scripts/fishing_capture_whiteout_regression.py：fc01–fc10）" ;;
        frlg_systems) echo "火红专属大地图工具系统专项回归（scripts/frlg_systems_regression.py：fs01–fs10）" ;;
        ui_cards_options) echo "图鉴、宝可梦摘要、训练家卡、设置与友好商店问卷专项回归（scripts/ui_cards_options_regression.py：uc01–uc10）" ;;
        boot_intro)  echo "冷开机开篇至主角卧室全分支专项回归（scripts/boot_intro_regression.py：bi01–bi10）" ;;
        female_player) echo "女性主角（GIRL / 叶子）全链路特异逻辑专项回归（scripts/female_player_regression.py：fp01–fp10）" ;;
        mystery_ereader_berry) echo "神秘礼物、读卡器访客、变化洞窟与谜芝果树果粉专项回归（scripts/mystery_ereader_berry_regression.py：mg01–mg10）" ;;
        dungeon_puzzles_poison) echo "关都迷宫机关、特殊地形与大地图五步中毒专项回归（scripts/dungeon_puzzles_poison_regression.py：dp01–dp10）" ;;
        sevii_islands) echo "七之岛专属航线、迷宫暗号、收集与循环玩法专项回归（scripts/sevii_islands_regression.py：sv01–sv10）" ;;
        battle_economy_sight) echo "战斗经济、宝可梦病毒、游走三圣兽、训练家视线与挣扎专项回归（scripts/battle_economy_sight_regression.py：be01–be10）" ;;
        help_system) echo "火红专属 L/R 帮助系统上下文路由与引导专项回归（scripts/help_system_regression.py：hs01–hs10）" ;;
        npc_records_stickers) echo "劲敌姐姐理毛亲密度、尺寸纪录、四之岛贴纸、游戏城写真与金黄粉丝俱乐部专项回归（scripts/npc_records_stickers_regression.py：nr01–nr10）" ;;
        quest_log_previews) echo "冒险回顾录制回放、洞窟森林地图预览与地名弹窗专项回归（scripts/quest_log_previews_regression.py：ql01–ql10）" ;;
        mail_easychat_markings) echo "十二种信纸、简易会话条件词库、信箱与宝可梦盒子标记专项回归（scripts/mail_easychat_markings_regression.py：mm01–mm10）" ;;
        gifts_statics_shiny) echo "赠礼宝可梦、化石复活、定点与传说遭遇、野生携带物及三代异色专项回归（scripts/gifts_statics_shiny_regression.py：gs01–gs10）" ;;
        battle_tutorials_ai_flows) echo "战斗教学隔离、早期战败分流、单双打训练家AI与捕获升级演进专项回归（scripts/battle_tutorials_ai_flows_regression.py：bt01–bt10）" ;;
        pokedex_deep) echo "图鉴九大栖息地分类、排序模式、分布标记与未知图腾晃晃斑性格锁定专项回归（scripts/pokedex_deep_regression.py：pd01–pd10）" ;;
        bag_containers) echo "背包三口袋、树果袋、招式盒与玩家电脑存物门禁专项回归（scripts/bag_containers_regression.py：bc01–bc10）" ;;
        hof_credits_diploma_save) echo "名人堂五十届滚动、职员表、关都全国双奖状与标题清档专项回归（scripts/hof_credits_diploma_save_regression.py：hd01–hd10）" ;;
        field_cutscenes_weather_bgm) echo "圣安奴号起航、四座动态电梯扶梯、场地天气入战与背景音乐过渡专项回归（scripts/field_cutscenes_weather_bgm_regression.py：cw01–cw10）" ;;
        cable_club_link_gates) echo "宝可梦中心二楼通信柜台与二之岛游戏角单机门禁专项回归（scripts/cable_club_link_gates_regression.py：cc01–cc10）" ;;
        link_wireless_multiplayer) echo "多实例有线交换进化、圆形竞技场对战、无线跳绳接果与树果碾碎联合房间专项回归（scripts/link_wireless_multiplayer_regression.py：lw01–lw10）" ;;
        genetics_natures_friendship_memo) echo "三代遗传学、二十五性格、觉醒力量、亲密度曲线与训练家备忘录专项回归（scripts/genetics_natures_friendship_memo_regression.py：gn01–gn10）" ;;
        hidden_items_badges_rivals) echo "可再生隐藏道具、寻宝机器、割草、徽章加成与劲敌馆主四天王全阵容专项回归（scripts/hidden_items_badges_rivals_regression.py：hb01–hb10）" ;;
        cross_version_link_union) echo "跨版本通信门禁、命运邂逅校验、叶绿独占补齐图鉴与联合房间专项回归（scripts/cross_version_link_union_regression.py：cv01–cv10）" ;;
        battle_extreme_timing_ko) echo "单双打极端结算时序、同归于尽胜负矩阵、锁招挣扎与接棒挥发态专项回归（scripts/battle_extreme_timing_ko_regression.py：xt01–xt10）" ;;
        gba_sav_interop) echo "原生 128 KiB GBA Flash SRAM (.sav) 双向互通与 mGBA 实机互读专项回归（scripts/gba_sav_interop_regression.py：gsav01–gsav10）" ;;
        scenarios)  echo "子系统、支线剧情、二周目与联机场景套件（scripts/scenarios.py：s01–s60；--quick 跑 s01–s11）" ;;
        content)    echo "内容回归（51/51）" ;;
        oracle)     echo "视觉 oracle：全 79 场景，严格模式（含 battle_move_anim_pound 的单帧钉与 field_grass / field_bump / field_npc_rank / battle_throw / battle_turn / battle_oak_page / battle_transition / battle_transition_trainer 八张逐帧窗口；battle_transition_slice 目前 parked，可 --scenes 单跑，见 docs/regression-m1012）" ;;
        playthrough) echo "主线里程碑通关（分段并行：--plan scripts/playthrough-plan.json 的固定切点，每段 ≤240 s 估计，各段从 scripts/playthrough-checkpoints/ 的档起跑；M1024/M1025/M1050）" ;;
        playthrough_full) echo "主线里程碑通关（线性跑，权威门，~27–29 分钟；RNG 相位与分段跑不同）" ;;
        boot)       echo "开机画面逐帧对照" ;;
        title)      echo "标题屏对照（settled/settled_single_frame 是报表，不门控）" ;;
        menu)       echo "主菜单对照（no_save 报表层不门控）" ;;
        field_move) echo "野外招式对照" ;;
        level_up)   echo "升级画面对照" ;;
        dex)        echo "图鉴登记对照" ;;
        evolution)  echo "进化过场逐帧对照（M864 全场景）" ;;
        coverage)   echo "语料覆盖核对（verify_script_coverage.py）" ;;
        coverage_calibrate) echo "语料覆盖核对 --calibrate（注入缺口必须被检出）" ;;
        story_text) echo "剧情文本核对" ;;
        pokemon_data) echo "宝可梦数据核对" ;;
        trainers_data) echo "训练家数据核对" ;;
        field_moves_table) echo "野外招式表核对" ;;
        move_anim)  echo "招式动画差分自检（四层：跨实现帧数 / decomp 一致性 / SFX / visualtask 覆盖基线）" ;;
        bgm_audit)  echo "BGM 编码审计（scripts/bgm_audit.py：91 首逐首 rate/位深/循环点/前奏 + 总量 ≤64 MiB）" ;;
        blocking)   echo "阻塞依赖报表（只产出，不当闸门）" ;;
        *) echo "?" ;;
    esac
}

est_for() {
    case "$1" in
        architecture) echo 1 ;;
        app_tests)  echo 60 ;;
        data_tests) echo 5 ;;
        mobile_tests) echo 80 ;;
        web_check)  echo 20 ;;
        web_runtime) echo 90 ;;
        bdd)        echo 30 ;;
        pokecenter) echo 35 ;;
        pokemart)   echo 35 ;;
        item_use)   echo 75 ;;
        move_effects) echo 65 ;;
        ability_effects) echo 65 ;;
        pc_storage) echo 50 ;;
        game_corner) echo 55 ;;
        safari_zone) echo 55 ;;
        field_moves) echo 55 ;;
        daycare)     echo 95 ;;
        evolution_learn) echo 75 ;;
        trades_obedience) echo 140 ;;
        double_battle) echo 85 ;;
        trainer_tower) echo 210 ;;
        fishing_capture_whiteout) echo 65 ;;
        frlg_systems) echo 65 ;;
        ui_cards_options) echo 50 ;;
        boot_intro)  echo 45 ;;
        female_player) echo 65 ;;
        mystery_ereader_berry) echo 60 ;;
        dungeon_puzzles_poison) echo 85 ;;
        sevii_islands) echo 65 ;;
        battle_economy_sight) echo 130 ;;
        help_system) echo 40 ;;
        npc_records_stickers) echo 110 ;;
        quest_log_previews) echo 85 ;;
        mail_easychat_markings) echo 75 ;;
        gifts_statics_shiny) echo 115 ;;
        battle_tutorials_ai_flows) echo 90 ;;
        pokedex_deep) echo 25 ;;
        bag_containers) echo 45 ;;
        hof_credits_diploma_save) echo 140 ;;
        field_cutscenes_weather_bgm) echo 55 ;;
        cable_club_link_gates) echo 75 ;;
        link_wireless_multiplayer) echo 160 ;;
        genetics_natures_friendship_memo) echo 105 ;;
        hidden_items_badges_rivals) echo 50 ;;
        cross_version_link_union) echo 80 ;;
        battle_extreme_timing_ko) echo 140 ;;
        gba_sav_interop) echo 10 ;;
        scenarios)  if [ "$QUICK" = 1 ]; then echo 20; else echo 2980; fi ;;
        content)    echo 60 ;;
        oracle)     echo 420 ;;
        # The measured wall clock is ~330 s (M1041: 10 segments, 332.2 s;
        # M1043: 11 segments, 287.8 s — where the plan cuts moved, so the run
        # is whatever its slowest segment costs); the estimate is the plan's own
        # worst atomic step (m10b_caught -> m10c_grind, 478 s in the M1050
        # recapture), not the run.  M1067's VS SEEKER cut (`m27ea_item`, then
        # the farm) became the new longest step; M1068 grew the farm to 58
        # rounds and cut it into eight seven/eight-round pieces, so the longest
        # step is again that first piece (~5-6 minutes) and the *total* work
        # grew by ~45 minutes of farming — at `--jobs 8` that is ~15-25 minutes
        # of stage wall clock (see docs/regression-m1068/notes.md §4).
        # M1081 adds m33's catch tour: the plan is 43 segments now (37 + 6),
        # and the tour's own measured legs are the six new steps — the whole
        # 11-sub-boundary walk that landed (m33a_kit … m33k_sea, the linear
        # capture's own account) was 954.5 s over 84 battles / 61 catches, and
        # the *slowest step* of the parallel run is its tail
        # `seg43_m33k_sea` at 780.1 s (the run's own slowest segment, the
        # m27e_seeker8 farm, is still the 755-780 s neighbourhood).  The
        # estimate below is the stage's own budget (the plan's shape) — the
        # whole set is captured now, so the number only has to cover that
        # slowest segment plus the stage's own start-up slack.  See
        # docs/regression-m1081/notes.md §6/§7.
        # M1088 adds m34_ruby (the Mt. Ember trip): the plan is 48 segments
        # now (43 + 5), and its own tail — the cave's climb back out with the
        # leg's whiteout ladder — is the run's new slowest step at **1097.5 s**
        # (the parallel gate's own number; the m33 tail's 780 s and the m27e
        # farm's 755-790 s are behind it).  The estimate below has to cover
        # that one segment plus the stage's own start-up slack.
        playthrough) echo 2400 ;;
        # M1050's recapture (m22 in the table): 22/22, 2284.5 s.
        playthrough_full) echo 2300 ;;
        boot)       echo 30 ;;
        title)      echo 40 ;;
        menu)       echo 60 ;;
        field_move) echo 290 ;;
        level_up)   echo 30 ;;
        dex)        echo 30 ;;
        evolution)  echo 60 ;;
        coverage | coverage_calibrate | story_text | pokemon_data \
            | trainers_data | field_moves_table) echo 15 ;;
        move_anim)  echo 20 ;;
        bgm_audit)  echo 5 ;;
        blocking)   echo 10 ;;
        *) echo 0 ;;
    esac
}

run_stage() {
    local id=$1
    case "$id" in
        architecture) python3 tools/check_architecture.py ;;
        app_tests)   RUST_MIN_STACK=${RUST_MIN_STACK:-16777216} cargo test -p firered-app --lib ;;
        data_tests)
            RUST_MIN_STACK=${RUST_MIN_STACK:-16777216} cargo test -p firered-data --lib || return $?
            local rom_path="${FIRERED_TEST_ROM:-../assets/Pokemon - Fire Red.GBA}"
            if [ -f "$rom_path" ]; then
                FIRERED_TEST_ROM="$rom_path" cargo test -p firered-data --lib -- --ignored --exact field_tileset_palettes::tests::all_native_tileset_palette_words_match_original_c_bound_rom_tables
            fi ;;
        mobile_tests)
            SDL_AUDIODRIVER=dummy cargo test --release -p firered-mobile -- --test-threads=1 &&
            SDL_AUDIODRIVER=dummy cargo test --release -p firered-mobile --features click-navigation -- --test-threads=1 ;;
        web_check)   cargo check -p firered-web --target wasm32-unknown-unknown && cargo check -p firered-web --target wasm32-unknown-unknown --features click-navigation ;;
        web_runtime)
            make -C crates/firered-web audio-check &&
            python3 -B scripts/web_runtime_regression.py --skip-build ;;
        bdd)         SDL_AUDIODRIVER=dummy python3 -B scripts/bdd.py ;;
        pokecenter)  SDL_AUDIODRIVER=dummy python3 -B scripts/pokecenter_regression.py --artifacts "$OUT/pokecenter" ;;
        pokemart)    SDL_AUDIODRIVER=dummy python3 -B scripts/pokemart_regression.py --artifacts "$OUT/pokemart" ;;
        item_use)    SDL_AUDIODRIVER=dummy python3 -B scripts/item_use_regression.py --artifacts "$OUT/item_use" ;;
        move_effects) SDL_AUDIODRIVER=dummy python3 -B scripts/move_effects_regression.py --artifacts "$OUT/move_effects" ;;
        ability_effects) SDL_AUDIODRIVER=dummy python3 -B scripts/ability_effects_regression.py --artifacts "$OUT/ability_effects" ;;
        pc_storage)  SDL_AUDIODRIVER=dummy python3 -B scripts/pc_storage_regression.py --artifacts "$OUT/pc_storage" ;;
        game_corner) SDL_AUDIODRIVER=dummy python3 -B scripts/game_corner_regression.py --artifacts "$OUT/game_corner" ;;
        safari_zone) SDL_AUDIODRIVER=dummy python3 -B scripts/safari_zone_regression.py --artifacts "$OUT/safari_zone" ;;
        field_moves) SDL_AUDIODRIVER=dummy python3 -B scripts/field_moves_regression.py --artifacts "$OUT/field_moves" ;;
        daycare)     SDL_AUDIODRIVER=dummy python3 -B scripts/daycare_regression.py --artifacts "$OUT/daycare" ;;
        evolution_learn) SDL_AUDIODRIVER=dummy python3 -B scripts/evolution_learn_regression.py --artifacts "$OUT/evolution_learn" ;;
        trades_obedience) SDL_AUDIODRIVER=dummy python3 -B scripts/trades_obedience_regression.py --artifacts "$OUT/trades_obedience" ;;
        double_battle) SDL_AUDIODRIVER=dummy python3 -B scripts/double_battle_regression.py --artifacts "$OUT/double_battle" ;;
        trainer_tower) SDL_AUDIODRIVER=dummy python3 -B scripts/trainer_tower_regression.py --artifacts "$OUT/trainer_tower" ;;
        fishing_capture_whiteout) SDL_AUDIODRIVER=dummy python3 -B scripts/fishing_capture_whiteout_regression.py --artifacts "$OUT/fishing_capture_whiteout" ;;
        frlg_systems) SDL_AUDIODRIVER=dummy python3 -B scripts/frlg_systems_regression.py --artifacts "$OUT/frlg_systems" ;;
        ui_cards_options) SDL_AUDIODRIVER=dummy python3 -B scripts/ui_cards_options_regression.py --artifacts "$OUT/ui_cards_options" ;;
        boot_intro)  SDL_AUDIODRIVER=dummy python3 -B scripts/boot_intro_regression.py --artifacts "$OUT/boot_intro" ;;
        female_player) SDL_AUDIODRIVER=dummy python3 -B scripts/female_player_regression.py --artifacts "$OUT/female_player" ;;
        mystery_ereader_berry) SDL_AUDIODRIVER=dummy python3 -B scripts/mystery_ereader_berry_regression.py --artifacts "$OUT/mystery_ereader_berry" ;;
        dungeon_puzzles_poison) SDL_AUDIODRIVER=dummy python3 -B scripts/dungeon_puzzles_poison_regression.py --artifacts "$OUT/dungeon_puzzles_poison" ;;
        sevii_islands) SDL_AUDIODRIVER=dummy python3 -B scripts/sevii_islands_regression.py --artifacts "$OUT/sevii_islands" ;;
        battle_economy_sight) SDL_AUDIODRIVER=dummy python3 -B scripts/battle_economy_sight_regression.py --artifacts "$OUT/battle_economy_sight" ;;
        help_system) SDL_AUDIODRIVER=dummy python3 -B scripts/help_system_regression.py --artifacts "$OUT/help_system" ;;
        npc_records_stickers) SDL_AUDIODRIVER=dummy python3 -B scripts/npc_records_stickers_regression.py --artifacts "$OUT/npc_records_stickers" ;;
        quest_log_previews) SDL_AUDIODRIVER=dummy python3 -B scripts/quest_log_previews_regression.py --artifacts "$OUT/quest_log_previews" ;;
        mail_easychat_markings) SDL_AUDIODRIVER=dummy python3 -B scripts/mail_easychat_markings_regression.py --artifacts "$OUT/mail_easychat_markings" ;;
        gifts_statics_shiny) SDL_AUDIODRIVER=dummy python3 -B scripts/gifts_statics_shiny_regression.py --artifacts "$OUT/gifts_statics_shiny" ;;
        battle_tutorials_ai_flows) SDL_AUDIODRIVER=dummy python3 -B scripts/battle_tutorials_ai_flows_regression.py --artifacts "$OUT/battle_tutorials_ai_flows" ;;
        pokedex_deep) SDL_AUDIODRIVER=dummy python3 -B scripts/pokedex_deep_regression.py --artifacts "$OUT/pokedex_deep" ;;
        bag_containers) SDL_AUDIODRIVER=dummy python3 -B scripts/bag_containers_regression.py --artifacts "$OUT/bag_containers" ;;
        hof_credits_diploma_save) SDL_AUDIODRIVER=dummy python3 -B scripts/hof_credits_diploma_save_regression.py --artifacts "$OUT/hof_credits_diploma_save" ;;
        field_cutscenes_weather_bgm) SDL_AUDIODRIVER=dummy python3 -B scripts/field_cutscenes_weather_bgm_regression.py --artifacts "$OUT/field_cutscenes_weather_bgm" ;;
        cable_club_link_gates) SDL_AUDIODRIVER=dummy python3 -B scripts/cable_club_link_gates_regression.py --artifacts "$OUT/cable_club_link_gates" ;;
        link_wireless_multiplayer) SDL_AUDIODRIVER=dummy python3 -B scripts/link_wireless_multiplayer_regression.py --artifacts "$OUT/link_wireless_multiplayer" ;;
        genetics_natures_friendship_memo) SDL_AUDIODRIVER=dummy python3 -B scripts/genetics_natures_friendship_memo_regression.py --artifacts "$OUT/genetics_natures_friendship_memo" ;;
        hidden_items_badges_rivals) SDL_AUDIODRIVER=dummy python3 -B scripts/hidden_items_badges_rivals_regression.py --artifacts "$OUT/hidden_items_badges_rivals" ;;
        cross_version_link_union) SDL_AUDIODRIVER=dummy python3 -B scripts/cross_version_link_union_regression.py --artifacts "$OUT/cross_version_link_union" ;;
        battle_extreme_timing_ko) SDL_AUDIODRIVER=dummy python3 -B scripts/battle_extreme_timing_ko_regression.py --artifacts "$OUT/battle_extreme_timing_ko" ;;
        gba_sav_interop) SDL_AUDIODRIVER=dummy python3 -B scripts/gba_sav_interop_regression.py --artifacts "$OUT/gba_sav_interop" ;;
        scenarios)
            if [ "$QUICK" = 1 ]; then
                SDL_AUDIODRIVER=dummy python3 -B scripts/scenarios.py \
                    --only s01,s02,s03,s04,s05,s06,s07,s08,s09,s10,s11 \
                    --artifacts "$OUT/scenarios"
            else
                SDL_AUDIODRIVER=dummy python3 -B scripts/scenarios.py \
                    --artifacts "$OUT/scenarios"
            fi ;;
        content)     python3 scripts/content_regression.py --output "$OUT/content" ;;
        oracle)      python3 scripts/visual_oracle.py --output "$OUT/oracle" ;;
        playthrough)
            # Segmented parallel (M1024/M1025): one child per segment, each
            # booting its own checkpoint from the set the repo carries and
            # playing only its own milestones.  `--plan auto` (the default) cuts
            # the walk at the sub-boundaries the capture measured, so no
            # segment's estimate passes --budget; --jobs 8 keeps the queueing
            # under the budget too (12-core box, one game per core).  The set is
            # read-only for the children, so two stages can never write the same
            # archive.  Never beside the mGBA stages: this runner does not drive
            # the emulator, but the oracle side owns the one shared
            # `tools/mgba/visual_script.txt` and the stages stay serial.
            python3 scripts/playthrough_parallel.py --jobs 8 --budget 700 \
                --plan scripts/playthrough-plan.json \
                --output "$OUT/playthrough" ;;
        playthrough_full) python3 scripts/playthrough_frlg.py --output "$OUT/playthrough_full" ;;
        boot)        python3 scripts/boot_compare.py --output "$OUT/boot" ;;
        title)       python3 scripts/title_compare.py --output "$OUT/title" ;;
        menu)
            if [ -n "$ROM_SAV" ]; then
                python3 scripts/main_menu_compare.py --output "$OUT/menu" --rom-sav "$ROM_SAV"
            else
                python3 scripts/main_menu_compare.py --output "$OUT/menu"
            fi ;;
        field_move)  python3 scripts/field_move_compare.py --output "$OUT/field_move" ;;
        level_up)    python3 scripts/level_up_compare.py --output "$OUT/level_up" ;;
        dex)         python3 scripts/dex_registration_compare.py --output "$OUT/dex" ;;
        evolution)
            # Its own empty subdirectory (the driver refuses a non-empty one)
            # and the ROM frames the M863/M864 probe wrote.  M871: `--capture`
            # makes a machine whose /tmp has never held those frames run the
            # probe itself (~30 s with the probe's own shot window; every later
            # run reads the cache at $EVO_ROM).
            python3 scripts/evolution_compare.py --rom "$EVO_ROM" --capture \
                --out "$OUT/evolution" ;;
        coverage)    python3 scripts/verify_script_coverage.py ;;
        coverage_calibrate) python3 scripts/verify_script_coverage.py --calibrate ;;
        story_text)  python3 scripts/verify_story_text.py ;;
        pokemon_data) python3 scripts/verify_pokemon_data.py ;;
        trainers_data) python3 scripts/verify_trainers_data.py ;;
        field_moves_table) python3 scripts/verify_field_moves_table.py ;;
        move_anim)   python3 scripts/move_animation_differential.py --selftest ;;
        bgm_audit)   python3 scripts/bgm_audit.py ;;
        # A report, not a gate: it lists what still blocks what, and its own
        # exit code says nothing about the tree.
        blocking)    python3 scripts/blocking_dependencies.py --out "$OUT/blocking_dependencies.md" ;;
        *) echo "battery: no such stage '$id'" >&2; return 2 ;;
    esac
}

is_gate() { [ "$1" != "blocking" ]; }

# ── selection ───────────────────────────────────────────────────────────
SELECTED=""
if [ -n "$ONLY" ]; then
    for want in $(echo "$ONLY" | tr ',' ' '); do
        found=0
        for id in $STAGES; do
            [ "$id" = "$want" ] && found=1
        done
        if [ "$found" = 0 ]; then
            echo "battery: unknown stage '$want' in --only" >&2
            echo "battery: known ids: $STAGES" >&2
            exit 2
        fi
        SELECTED="$SELECTED $want"
    done
else
    for id in $STAGES; do
        skip=0
        if [ "$QUICK" = 1 ]; then
            for q in $QUICK_SKIP; do
                [ "$id" = "$q" ] && skip=1
            done
        else
            for q in $DEFAULT_SKIP; do
                [ "$id" = "$q" ] && skip=1
            done
        fi
        [ "$skip" = 1 ] && continue
        SELECTED="$SELECTED $id"
    done
fi

TOTAL_EST=0
for id in $SELECTED; do
    TOTAL_EST=$((TOTAL_EST + $(est_for "$id")))
done

mkdir -p "$OUT"
echo "== M860 常规电池 =="
echo "输出目录: $OUT"
echo "阶段: $(echo $SELECTED | wc -w | tr -d ' ') 个，预计 $((TOTAL_EST / 60)) 分 $((TOTAL_EST % 60)) 秒"
[ "$QUICK" = 1 ] && echo "（--quick：跳过 ${QUICK_SKIP}）"
[ -n "$ROM_SAV" ] && echo "（main_menu_compare --rom-sav ${ROM_SAV}）"
echo

START=$(date +%s)
FAILED=""
ROWS=""
for id in $SELECTED; do
    rm -rf "$OUT/$id"
    log="$OUT/$id.log"
    t0=$(date +%s)
    run_stage "$id" > "$log" 2>&1
    rc=$?
    t1=$(date +%s)
    secs=$((t1 - t0))

    verdict=PASS
    if is_gate "$id"; then
        [ "$rc" != 0 ] && { verdict=FAIL; FAILED="$FAILED $id"; }
    else
        verdict=REPORT
    fi
    printf '%-18s %-6s %5ss  %s\n' "$id" "$verdict" "$secs" "$(desc_for "$id")"
    if [ "$verdict" = FAIL ]; then
        echo "---- $id failed (exit $rc), last lines of $log:"
        tail -15 "$log" | sed 's/^/     /'
    fi
    ROWS="$ROWS$(printf '%-18s %-6s %5ss  %s' "$id" "$verdict" "$secs" "$(desc_for "$id")")
"
done
END=$(date +%s)
TOTAL=$((END - START))

echo
echo "== 汇总 =="
echo "阶段              结果      耗时  说明"
printf '%s' "$ROWS"
echo
printf '总时长 %d 分 %d 秒\n' $((TOTAL / 60)) $((TOTAL % 60))

if [ -n "$FAILED" ]; then
    echo "FAIL:$(echo $FAILED)"
    exit 1
fi
echo "PASS: 全部阶段通过（证据在 $OUT/）"
exit 0
