//! Messages regression tests.

use super::*;

#[test]
fn fly_first_turn_hides_the_picture_at_takeoff_and_release_chooses_the_attack() {
    let mut b = strike_battle("FLY");
    b.phase = BattlePhase::Resolving { t: 0 };
    b.anim_on = true;
    b.invuln_lock = Some("FLY".into());
    b.invuln_phase = 0;
    b.script = vec![Step::Attack {
        attacker_is_player: true, move_name: "FLY".into(), damage: 0,
        eff_x10: 10, missed: false, dyn_power: None,
    }];
    b.script_pos = 0;
    b.apply_step_text();
    assert!(b.message.is_empty());
    assert!(semi_target_move(&b, false).is_some());
    for _ in 0..7 {
        b.move_anim.as_mut().unwrap().tick();
        assert!(!b.semi_picture_hidden(true));
        assert!(!b.move_anim.as_ref().unwrap().mon_hidden().1);
    }
    b.move_anim.as_mut().unwrap().tick();
    assert!(b.move_anim.as_ref().unwrap().mon_hidden().1);
    b.move_anim = None;
    assert!(b.semi_picture_hidden(true));
    b.invuln_lock = None;
    b.invuln_phase = 2;
    assert!(b.start_move_anim("FLY", true, None));
    let anim = b.move_anim.as_mut().unwrap();
    for _ in 0..7 { anim.tick(); }
    assert_eq!(anim.script_label(), "FlyUnleash");
}

#[test]
fn draft_bag_draws_owned_names_description_and_template_icon() {
    let mut d=Pokedex::load();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();
    item.name="STUDIO_DRAW_TONIC".into();item.display="DRAFT TONIC".into();item.description="A draft medicine.".into();item.icon_source=Some("SUPER_POTION".into());
    d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",10,&["SCRATCH"])],"PIDGEY",5,7);
    b.bag=firered_data::Bag::default();b.bag.add_with_items(d.items(),"STUDIO_DRAW_TONIC",2);b.phase=BattlePhase::BagMenu;
    let cfg=dotzuki_engine::render_config::RenderConfig::new(240,160);
    let mut actual=FrameBuffer::new(cfg.clone(),Rgba::BLACK);b.draw(&mut actual);
    let mut expected=FrameBuffer::new(cfg.clone(),Rgba::BLACK);draw_battle_bag_with_catalog(&mut expected,&b.bag,&b.bag_state,false,d.items());assert_eq!(actual.data,expected.data);
    let snapshot=b.studio_items.take();let mut native=FrameBuffer::new(cfg.clone(),Rgba::BLACK);b.draw(&mut native);assert_ne!(actual.data,native.data);b.studio_items=snapshot;
    let icon=d.items().icon("STUDIO_DRAW_TONIC").unwrap();let template=firered_data::ItemDb::shared().icon("SUPER_POTION").unwrap();assert_eq!(icon.tiles,template.tiles);assert_eq!(icon.palette,template.palette);
    let mut custom_db=d.items().clone();let mut pixels=vec![1;576];pixels[0]=0;
    let art=serde_json::json!({"authoritative_items":["STUDIO_DRAW_TONIC"],"tilesets":[{"palette":vec!["#13a75b";16],"sprites":[{"width":24,"height":24,"frames":[pixels],"resource":{"kind":"item_icon","target":"STUDIO_DRAW_TONIC"}}]}]});
    custom_db.set_preview_graphics(std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&art.to_string()).unwrap())).unwrap();d.set_preview_items(custom_db);
    let mut custom=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",10,&["SCRATCH"])],"PIDGEY",5,7);custom.bag=b.bag.clone();custom.phase=BattlePhase::BagMenu;
    let mut custom_frame=FrameBuffer::new(cfg.clone(),Rgba::BLACK);custom.draw(&mut custom_frame);
    assert_eq!(custom_frame.data.chunks_exact(4).filter(|p|*p==[19,167,91,255]).count(),575);assert_ne!(custom_frame.data,actual.data);
    d.set_preview_items(firered_data::ItemDb::load());let mut after=FrameBuffer::new(cfg.clone(),Rgba::BLACK);b.draw(&mut after);assert_eq!(actual.data,after.data);
    let mut still_custom=FrameBuffer::new(cfg,Rgba::BLACK);custom.draw(&mut still_custom);assert_eq!(custom_frame.data,still_custom.data);
}

/// M898：对战消息框打印机的节拍，逐帧钉住（真机是 `RenderText` 的计数器：
/// 字与字 `sTextSpeedFrameDelays` 帧、两行之间多花 `per - 1` 帧）。门控是
/// oracle 的 `battle_typing` 场景（真机与端口同一帧号栅格、逐帧 0 px），
/// 这里把 **MID 那一档**逐帧写成断言 —— 真机开场问候那条两行消息
/// （"RIVAL AAAAAAA" / "would like to battle!"）：第一行最后一个字在
/// 21297、第二行第一个字在 21304（差 7 = `2 * per - 1`），端口原来 4。
#[test]
fn a_battle_message_prints_at_the_roms_beat() {
    let mut b = test_battle(7);
    b.message = vec!["RIVAL AAAAAAA".into(), "would like to battle!".into()];
    b.typing = true;
    b.typed_frames = 0;
    assert_eq!(b.per_char(), 4, "MID is the default (sTextSpeedFrameDelays)");
    let first = b.message[0].chars().count() as u32;
    let second = b.message[1].chars().count() as u32;
    assert_eq!((first, second), (13, 21));
    // 第一行 13 字 × 4 帧 = 52；换行 3 帧；第二行每字 4 帧。
    assert_eq!(b.typed_cost(), first * 4 + 3 + second * 4);
    // 逐帧走一遍，把四个拐点钉住。
    let frame = |b: &mut Battle, f: u32| {
        b.typed_frames = f;
        b.typed_revealed()
    };
    assert_eq!(frame(&mut b, 3), 0, "nothing yet on the printer's third frame");
    assert_eq!(frame(&mut b, 4), 1, "the first glyph is the printer's first run");
    assert_eq!(frame(&mut b, 52), first as usize, "the first row is out at `13 * per`");
    for f in 53..56 {
        assert_eq!(frame(&mut b, f), first as usize, "the break's frames print nothing");
    }
    assert_eq!(
        frame(&mut b, 52 + 4),
        first as usize,
        "and neither does the fourth — the break's `per - 1` frames are extra"
    );
    assert_eq!(
        frame(&mut b, 59),
        first as usize + 1,
        "the second row's first glyph lands `2 * per - 1` after the first row's last"
    );
    let cost = b.typed_cost();
    assert_eq!(
        frame(&mut b, cost),
        (first + second) as usize,
        "the whole message is out at `typed_cost()`"
    );
}

/// M898：打字中按一下 A —— **端口现在的语义**是"本段剩下的字一次打完"
/// （`Battle::update` 的 Intro 那一支：`typed_frames = typed_cost()`），这条
/// 测试把它钉住，免得以后有人顺手改动而没人知道。
///
/// 真机那条路**不是**这个：`BattlePutTextOnWindow` 置
/// `gTextFlags.canABSpeedUpPrint = TRUE`，`RenderText` 里一次**新**按只是把
/// `delayCounter` 清零（下一帧多打一个字），而按住 A/B 时每帧一个字
/// （`hasPrintBeenSpedUp`，src/text.c:639-649）。那套语义这一片**没做也没量**
/// （M893 栽在这里，本片的规矩是"只改门控证明的那一处"，门控窗口里一次按键
/// 都没有）；这条只是把现状记下来，见 docs/regression-m898 §6.2。
#[test]
fn a_press_while_a_battle_message_types_prints_the_rest_of_it() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(7);
    b.message = vec!["RIVAL AAAAAAA".into(), "would like to battle!".into()];
    b.typing = true;
    b.typed_frames = 4;
    b.intro_frame = INTRO_LEAD_FRAMES;
    assert!(matches!(b.phase, BattlePhase::Intro));
    assert_eq!(b.typed_revealed(), 1, "one glyph is up");
    let mut a = InputState::new();
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(b.message_typed(), "the press prints the rest of the message");
    assert_eq!(b.typed_revealed(), b.typed_total(), "…all of it");
}

/// M1045 (M1044 §4-1): a `DREAM EATER` whose target is awake walks the
    /// ROM's `BattleScript_DreamEaterNoEffect` → `BattleScript_WasntAffected`
    /// path (data/battle_scripts_1.s:431-435 / 309-313): the attack string,
    /// `ppreduce`, then "…wasn't affected!" — and **no** `attackanimation`.
    ///
    /// The port used to push a `Step::Attack` here, which opens the strike
    /// chain; the frame this test plays is the one M1044 stalled on (the foe's
    /// HAUNTER picks DREAM_EATER into a NORMAL backup whose only move is an
    /// exhausted STRUGGLE — both sides out of effective moves, and the AI
    /// scores DREAM_EATER above any 0-damage slot). The turn has to come back
    /// to the menu in bounded frames, with the two lines and no animation held
    /// open for a gate nobody can release.
    #[test]
    fn a_failed_dream_eater_prints_and_ends_its_beat() {
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "RATICATE", 23, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "HAUNTER", 34, 7);
        b.enemy.moves = vec![("DREAM_EATER".into(), 15)];
        b.player.moves = vec![("TACKLE".into(), 0)];
        settle_intro(&mut b, &d, &c);
        b.script = b.plan_turn(&d, &c, "STRUGGLE");
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        assert!(
            b.player_status == StatusCondition::None,
            "the target is awake — this is the failing path"
        );
        // The attack string is a printed line, not a strike.
        let lines: Vec<Vec<String>> = b
            .script
            .iter()
            .filter_map(|s| match s {
                Step::ShowTextPage(a, b) => Some(vec![a.clone(), b.clone()]),
                Step::ShowText(t) => Some(vec![t.clone()]),
                _ => None,
            })
            .collect();
        assert!(
            lines.iter().any(|l| l[0] == "Wild HAUNTER used" && l[1] == "DREAM EATER!"),
            "the ROM's own attack string is up: {lines:?}"
        );
        assert!(
            lines.iter().any(|l| l[0] == "It wasn't affected!"),
            "and its failure line: {lines:?}"
        );
        assert!(
            !b.script
                .iter()
                .any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "DREAM_EATER")),
            "no `Step::Attack`: the ROM runs no `attackanimation` here, and the \
             strike chain it opens is what the port hung on"
        );
        // The beat ends and the turn advances: "X used DREAM EATER!" types out,
        // "It wasn't affected!" types out, then the player's own STRUGGLE.
        assert!(b.move_anim.is_none(), "nothing to animate");
        let frames = frames_to_menu(&mut b, &d, &c, 1200);
        assert!(
            frames.is_some(),
            "the turn came back to the menu (phase {:?}, beat {:?})",
            b.debug_phase(),
            b.debug_beat()
        );
        // The plan carries on in order: the two lines, then the player's own
        // exhausted STRUGGLE.
        assert!(
            b.script.iter().skip(2).any(
                |s| matches!(s, Step::Attack { move_name, .. } if move_name == "STRUGGLE")
            ),
            "the player's own action still follows"
        );
    }

/// ① `BattleScript_EffectSnore` (data/battle_scripts_1.s:1253-1259): awake
/// → `attackstring`, `ppreduce`, `goto BattleScript_ButItFailed` — the
/// animation is on the asleep path (`BattleScript_DoSnore` → `EffectHit`).
#[test]
fn a_failed_snore_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SNORE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    plan_player_move(&mut b, &d, &c, "SNORE");
    assert!(
        b.player_status == StatusCondition::None,
        "the user is awake — this is the failing path"
    );
    assert_fails_without_a_strike(&mut b, &d, &c, "SNORE", true, "But it failed!");
}

/// ② `BattleScript_EffectAssist` (:2362-2367): the attack string is
/// already up, and an empty pool takes
/// `assistattackselect BattleScript_ButItFailedPpReduce` — no animation.
#[test]
fn an_empty_assist_pool_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // The acting mon is the whole party, so every candidate is skipped.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ASSIST"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    plan_player_move(&mut b, &d, &c, "ASSIST");
    assert_fails_without_a_strike(&mut b, &d, &c, "ASSIST", true, "But it failed!");
}

/// ③ `BattleScript_MoveUsedIsTaunted` (:3528-3532, reached from
/// `atkCanceller_UnableToUseMove`, src/battle_util.c:1386-1391): a single
/// `printstring` — **no** attack string and no `attackanimation`.
#[test]
fn a_taunted_move_prints_without_a_strike() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TAUNT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200; // the taunt lands before GROWL
    b.enemy.moves = vec![("GROWL".into(), 30)];
    plan_player_move(&mut b, &d, &c, "TAUNT");
    // GROWL was chosen before TAUNT landed, so this turn reaches the
    // atkCanceller. On the following turn selection would choose STRUGGLE.
    assert!(b.enemy_taunted > 0, "the foe is still taunted");
    assert_fails_without_a_strike(
        &mut b,
        &d,
        &c,
        "GROWL",
        false,
        "It can't use status moves while taunted!",
    );
}

/// ⑤/⑥ `BattleScript_EffectMirrorMove` (:466-477): `attackstring`,
/// `pause`, `trymirrormove` — no `attackanimation` anywhere in the script,
/// so both exits ("nothing recorded yet", "recorded but not
/// FLAG_MIRROR_MOVE_AFFECTED") print and end.
#[test]
fn a_mirror_move_with_nothing_to_copy_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // Turn one: the foe has not moved yet.
    let party = vec![Mon::new(&d, "PIDGEOT", 30, &["MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    assert!(b.enemy_last_move.is_none());
    plan_player_move(&mut b, &d, &c, "MIRROR_MOVE");
    assert_fails_without_a_strike(&mut b, &d, &c, "MIRROR_MOVE", true, "The MIRROR MOVE failed!");

    // Recorded, but PROTECT carries no FLAG_MIRROR_MOVE_AFFECTED.
    let party = vec![Mon::new(&d, "PIDGEOT", 30, &["MIRROR_MOVE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_last_move = Some("PROTECT".into());
    assert!(!d.move_("PROTECT").unwrap().mirror_move, "PROTECT is immune to MIRROR MOVE");
    plan_player_move(&mut b, &d, &c, "MIRROR_MOVE");
    assert_fails_without_a_strike(&mut b, &d, &c, "MIRROR_MOVE", true, "The MIRROR MOVE failed!");
}

/// ⑧/⑨ `BattleScript_EffectSleepTalk` (:1307-1322): awake →
/// `attackstring`, `ppreduce`, `ButItFailed`; asleep with no usable slot →
/// `trychoosesleeptalkmove` falls through to the same `ButItFailed`.
#[test]
fn a_failed_sleep_talk_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // Awake.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SLEEP_TALK", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    plan_player_move(&mut b, &d, &c, "SLEEP_TALK");
    assert!(
        b.player_status == StatusCondition::None,
        "awake — the first failing path"
    );
    assert_fails_without_a_strike(&mut b, &d, &c, "SLEEP_TALK", true, "But it failed!");

    // Asleep, but every remaining slot is unusable: SLEEP_TALK itself is
    // invalid for the call, FOCUS_PUNCH is excluded by name.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SLEEP_TALK", "FOCUS_PUNCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_status = StatusCondition::Sleep(2);
    plan_player_move(&mut b, &d, &c, "SLEEP_TALK");
    assert_fails_without_a_strike(&mut b, &d, &c, "SLEEP_TALK", true, "But it failed!");
}

#[test]
fn single_move_selection_held_speedup_prints_glyphs_and_keeps_return_callbacks() {
    let d = dex(); let c = chart();
    for speed in [0, 1] { for button in [GbButton::A, GbButton::B] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH", "TACKLE"])], "MAGIKARP", 30, 5);
        settle_intro(&mut b, &d, &c); b.set_text_speed(speed);
        b.player_disabled = Some(("SPLASH".into(), 4));
        let mut select = InputState::new(); select.press(GbButton::A);
        b.update(&d, &c, &select); b.update(&d, &c, &select); b.take_sfx_requests();
        let mut pad = InputState::new(); pad.press(button);
        b.update(&d, &c, &pad);
        assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(), 1);
        pad.begin_frame();
        b.update(&d, &c, &pad);
        assert_eq!(b.move_selection_page.as_ref().unwrap().printer.revealed(), 2);
        for _ in 0..200 {
            if b.message_waits_for_a() { break; }
            b.update(&d, &c, &pad);
        }
        assert!(b.message_waits_for_a()); assert!(b.take_sfx_requests().is_empty());
        // A held key cannot confirm; a new edge can, and only EOS is sped up.
        b.update(&d, &c, &pad); assert!(b.message_waits_for_a());
        pad.release(button); pad.begin_frame(); pad.press(button);
        b.update(&d, &c, &pad);
        let sounds = b.take_sfx_requests();
        assert_eq!(sounds.len(), 1); assert_eq!(sounds[0].id, firered_data::sfx::SE_SELECT);
        pad.begin_frame();
        for callback in 1..=4 {
            b.update(&d, &c, &pad);
            assert_eq!(b.move_selection_page.is_none(), callback == 4);
        }
        assert!(matches!(b.phase, BattlePhase::MoveSelect));
        assert!(b.take_sfx_requests().is_empty());
    } }
}

#[test]
fn a_failed_fake_out_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FAKE_OUT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.battle_turn = 2; // not the first turn
    b.player_first_turn = 0;
    plan_player_move(&mut b, &d, &c, "FAKE_OUT");
    assert_fails_without_a_strike(&mut b, &d, &c, "FAKE_OUT", true, "But it failed!");
}

/// ⑪ `BattleScript_EffectTeleport` (:1921-1933): the trainer exit is
/// `jumpifbattletype BATTLE_TYPE_TRAINER, BattleScript_ButItFailed`, which
/// sits ahead of the `attackanimation` (that one is on the flee path).
#[test]
fn a_failed_trainer_teleport_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "ABRA", 30, &["TELEPORT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.is_trainer = true;
    b.enemy_status = StatusCondition::Sleep(3);
    plan_player_move(&mut b, &d, &c, "TELEPORT");
    assert_fails_without_a_strike(&mut b, &d, &c, "TELEPORT", true, "But it failed!");
}

/// ⑫ `BattleScript_EffectSwallow` (:2115-2126):
/// `stockpiletohpheal BattleScript_SwallowFail` — both exits jump past the
/// `goto BattleScript_PresentHealTarget` that carries the animation, and
/// `gSwallowFailStringIds` (src/battle_message.c:996-1001) gives them
/// different lines ("But it failed!" vs "…'s HP is full!").
#[test]
fn a_failed_swallow_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // Nothing banked.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SWALLOW"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    assert_eq!(b.player_stockpile, 0, "no STOCKPILE banked");
    plan_player_move(&mut b, &d, &c, "SWALLOW");
    assert_fails_without_a_strike(&mut b, &d, &c, "SWALLOW", true, "But it failed!");

    // Stocked, but already at full HP.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SWALLOW"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_stockpile = 1;
    b.player.hp = b.player.max_hp;
    let name = b.player.display_name().to_string();
    plan_player_move(&mut b, &d, &c, "SWALLOW");
    assert_eq!(b.player_stockpile, 0, "the counter is spent either way");
    assert_fails_without_a_strike(
        &mut b,
        &d,
        &c,
        "SWALLOW",
        true,
        &format!("{name}'s HP is full!"),
    );
}

/// ⑫ (same family) RECOVER and SOFTBOILED (`BattleScript_EffectSoftboiled`,
/// :2023-2030), REST (`BattleScript_EffectRest`, :735-745) and the weather
/// heals (`BattleScript_EffectMorningSun`/`Moonlight`/`Synthesis`,
/// :1726-1733) all leave at full HP through
/// `tryhealhalfhealth`/`trysetrest`/`recoverbasedonsunlight`'s
/// `BattleScript_AlreadyAtFullHp` (:2035-2039): the ROM prints "…'s HP is
/// full!" and stops before `BattleScript_PresentHealTarget`'s
/// `attackanimation`.
#[test]
fn a_full_hp_heal_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    for (species, mv) in [
        ("SLOWBRO", "RECOVER"),
        ("CHANSEY", "SOFT_BOILED"),
        ("SNORLAX", "REST"),
        ("ESPEON", "MORNING_SUN"),
    ] {
        let party = vec![Mon::new(&d, species, 30, &[mv])];
        let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.hp = b.player.max_hp;
        let name = b.player.display_name().to_string();
        plan_player_move(&mut b, &d, &c, mv);
        assert_eq!(b.player.hp, b.player.max_hp, "{mv}: nothing to heal");
        assert!(
            b.player_status == StatusCondition::None,
            "{mv}: no self-sleep at full HP"
        );
        assert_fails_without_a_strike(&mut b, &d, &c, mv, true, &format!("{name}'s HP is full!"));
    }
}

/// ⑦ M1045 表第 7 行那处（表里写"ASSIST 类"，行号落到的是**这一支**）：
/// `BattleScript_EffectSpikes` (:1540-1549) 是
/// `attackcanceler` / `trysetspikes BattleScript_ButItFailedAtkStringPpReduce`
/// — 三层已满的出口印完 attack string 就失败，`attackanimation` 在它**之后**
/// （只有真的撒下了那一层才走）。
#[test]
fn a_failed_spikes_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SANDSLASH", 30, &["SPIKES"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_spikes = 3; // this side already carries three layers
    b.enemy.ability = Some("PRESSURE".into());
    plan_player_move(&mut b, &d, &c, "SPIKES");
    assert_eq!(b.player_spikes, 3, "the fourth layer is refused");
    assert_eq!(b.player.moves[0].1, 18, "the failure path includes the field-target Pressure bill");
    assert_fails_without_a_strike(&mut b, &d, &c, "SPIKES", true, "But it failed!");
}

// ── M1047: the rest of the "fails before the animation" family ─────────
//
// A 20-line rescan of `strike_inner` turned up 35 more exits with the
// shape M1046 fixed: a `Step::Attack` on a branch the ROM reaches
// **before** its script's `attackanimation`. Every one below was checked
// against data/battle_scripts_1.s first (the line numbers are in each
// test's doc); nothing here opens the strike chain (`StrikeBeat::Anim`).
// The ones the rescan also found but the ROM **does** animate (STOCKPILE,
// MIST, SAFEGUARD, REFLECT/LIGHT_SCREEN, TRANSFORM pick their failure
// string from a table after the animation; RAGE and DESTINY_BOND have no
// failure exit at all) keep their `Step::Attack`.

/// CURSE, both halves. Ghost users: `BattleScript_GhostCurse`
/// (:1507-1526), `cursetarget BattleScript_ButItFailed` (:1516) ahead of
/// :1523's `attackanimation`. Everyone else: `BattleScript_EffectCurse`
/// (:1478-1489), the `jumpifstat … BattleScript_ButItFailed` at :1485
/// ahead of `BattleScript_CurseTrySpeed` (:1486-1489).
#[test]
fn a_failed_curse_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // Ghost user, target already cursed.
    let party = vec![Mon::new(&d, "GASTLY", 30, &["CURSE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_cursed = true;
    plan_player_move(&mut b, &d, &c, "CURSE");
    assert_fails_without_a_strike(&mut b, &d, &c, "CURSE", true, "But it failed!");

    // Non-ghost user: every stage it would move is already at its bound.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CURSE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.player_stages.attack = 6;
    b.player_stages.defense = 6;
    b.player_stages.speed = -6;
    plan_player_move(&mut b, &d, &c, "CURSE");
    assert_fails_without_a_strike(&mut b, &d, &c, "CURSE", true, "But it failed!");
}

/// The "already armed" exits. The ROM's gate command jumps to
/// `BattleScript_ButItFailed` with the flag up, ahead of the script's
/// `attackanimation`: IMPRISON (:2508 < :2509), INGRAIN (:2376 < :2377),
/// GRUDGE (:2531 < :2532), TORMENT (:2140 < :2141), TAUNT
/// (:2308 < :2309) and the MUD/WATER SPORT raise (:2625 < :2626).
///
/// SNATCH (:2540 < :2543) and MAGIC_COAT (:2389 < :2392) carry the same
/// fix but cannot be reached from a test: their arm is a per-turn flag
/// `clear_turn_flags` wipes at the top of every turn, so a single battle
/// never finds it already up (M1047 §4).
#[test]
fn an_already_armed_move_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["IMPRISON"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_imprison = true;
    plan_player_move(&mut b, &d, &c, "IMPRISON");
    assert_fails_without_a_strike(&mut b, &d, &c, "IMPRISON", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["INGRAIN"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_ingrain = true;
    plan_player_move(&mut b, &d, &c, "INGRAIN");
    assert_fails_without_a_strike(&mut b, &d, &c, "INGRAIN", true, "But it failed!");

    // Normal `attackcanceler` (`CANCELLER_FLAGS`, battle_util.c:1261-1263) clears
    // `STATUS3_GRUDGE` on a fresh turn; a post-canceller replay (`rebound = true`)
    // hits `Cmd_trysetgrudge`'s pre-animation failure jump (:2531 < :2532).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["GRUDGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 7);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_grudge = true;
    settle_intro(&mut b, &d, &c);
    b.script = vec![
        Step::ExecuteSingleAction {
            player: true,
            move_name: "GRUDGE".into(),
            rebound: true,
            selection: None,
        },
        Step::FinishSingleTurn,
    ];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    assert!(b.execute_deferred_single_step(&d, &c));
    b.apply_step_text();
    assert_fails_without_a_strike(&mut b, &d, &c, "GRUDGE", false, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TORMENT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 8);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_tormented = true;
    plan_player_move(&mut b, &d, &c, "TORMENT");
    assert_fails_without_a_strike(&mut b, &d, &c, "TORMENT", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TAUNT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 9);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_taunted = 2;
    plan_player_move(&mut b, &d, &c, "TAUNT");
    assert_fails_without_a_strike(&mut b, &d, &c, "TAUNT", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MUD_SPORT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 10);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_mud_sport = 5;
    plan_player_move(&mut b, &d, &c, "MUD_SPORT");
    assert_fails_without_a_strike(&mut b, &d, &c, "MUD_SPORT", true, "But it failed!");
}

/// The exits whose gate finds nothing to work on. Each ROM gate command
/// jumps to `BattleScript_ButItFailed` before the script's
/// `attackanimation`: WISH (:2357 < :2358), PERISH_SONG (:1567 < :1568),
/// SKILL_SWAP (:2497 < :2498), ROLE_PLAY (:2346 < :2347), CONVERSION2
/// (:1275 < :1276), MIMIC (:1134-1136 < :1137), SPITE (:1350 < :1351),
/// DISABLE (:1184 < :1185), ENCORE (:1228 < :1229), RECYCLE
/// (:2402 < :2403), IMPRISON (:2508 < :2509), NIGHTMARE (:1459-1462,
/// ahead of `BattleScript_NightmareWorked`'s :1464), YAWN (:2452-2456
/// < :2457), PAIN_SPLIT (:1240 < :1241), BELLY_DRUM (:1776 < :1778),
/// TRICK (:2330-2332 < :2333), CAMOUFLAGE (:2794 < :2795), MEMENTO
/// (:2204 < :2206) and SUBSTITUTE's failed rider (the failure value falls
/// past `jumpifbyte …, BattleScript_SubstituteAnim` at :1089, so :1092's
/// `attackanimation` never runs).
#[test]
fn a_move_with_nothing_to_work_on_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    // The foe is asleep in every case but NIGHTMARE's and YAWN's own:
    // most of these gates read a flag the foe's *own* action would move
    // first (CONVERSION2 wants no last-hit type, MIMIC no recorded move),
    // and a sleeping foe is what M1046's tests use for a still target.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["WISH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_wish = 2;
    plan_player_move(&mut b, &d, &c, "WISH");
    assert_fails_without_a_strike(&mut b, &d, &c, "WISH", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PERISH_SONG"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_perish = 2; b.enemy_perish = 2; // both already active native timer1
    plan_player_move(&mut b, &d, &c, "PERISH_SONG");
    assert_fails_without_a_strike(&mut b, &d, &c, "PERISH_SONG", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SKILL_SWAP"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 7);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.ability = None;
    b.enemy.ability = None;
    plan_player_move(&mut b, &d, &c, "SKILL_SWAP");
    assert_fails_without_a_strike(&mut b, &d, &c, "SKILL_SWAP", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROLE_PLAY"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 8);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.ability = None;
    plan_player_move(&mut b, &d, &c, "ROLE_PLAY");
    assert_fails_without_a_strike(&mut b, &d, &c, "ROLE_PLAY", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CONVERSION_2"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 9);
    b.enemy_status = StatusCondition::Sleep(3);
    assert!(b.player_last_hit_type.is_none(), "never hit — nothing to resist");
    plan_player_move(&mut b, &d, &c, "CONVERSION_2");
    assert_fails_without_a_strike(&mut b, &d, &c, "CONVERSION_2", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIMIC"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 10);
    b.enemy_status = StatusCondition::Sleep(3);
    assert!(b.enemy_last_move.is_none(), "the foe has not moved yet");
    plan_player_move(&mut b, &d, &c, "MIMIC");
    assert_fails_without_a_strike(&mut b, &d, &c, "MIMIC", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPITE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 11);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy.moves = vec![("TACKLE".into(), 0)]; // nothing left to cut
    plan_player_move(&mut b, &d, &c, "SPITE");
    assert_fails_without_a_strike(&mut b, &d, &c, "SPITE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["DISABLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 12);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_disabled = Some(("TACKLE".into(), 3));
    plan_player_move(&mut b, &d, &c, "DISABLE");
    assert_fails_without_a_strike(&mut b, &d, &c, "DISABLE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ENCORE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 13);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_encore = Some(("TACKLE".into(), 3));
    plan_player_move(&mut b, &d, &c, "ENCORE");
    assert_fails_without_a_strike(&mut b, &d, &c, "ENCORE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RECYCLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 14);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.held_item = Some("POTION".into());
    plan_player_move(&mut b, &d, &c, "RECYCLE");
    assert_fails_without_a_strike(&mut b, &d, &c, "RECYCLE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["IMPRISON"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 15);
    b.enemy_status = StatusCondition::Sleep(3);
    assert!(!b.player.shares_move_with(&b.enemy));
    plan_player_move(&mut b, &d, &c, "IMPRISON");
    assert_fails_without_a_strike(&mut b, &d, &c, "IMPRISON", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["NIGHTMARE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 16);
    assert!(
        b.enemy_status == StatusCondition::None,
        "the target is awake — this is the failing path"
    );
    plan_player_move(&mut b, &d, &c, "NIGHTMARE");
    assert_fails_without_a_strike(&mut b, &d, &c, "NIGHTMARE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["YAWN"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 17);
    b.enemy_status = StatusCondition::Burn; // already statused — YAWN is refused
    plan_player_move(&mut b, &d, &c, "YAWN");
    assert_fails_without_a_strike(&mut b, &d, &c, "YAWN", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PAIN_SPLIT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 18);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_sub = 10; // target behind a SUBSTITUTE refuses PAIN_SPLIT
    plan_player_move(&mut b, &d, &c, "PAIN_SPLIT");
    assert_fails_without_a_strike(&mut b, &d, &c, "PAIN_SPLIT", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["BELLY_DRUM"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 19);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = 1; // too little left to halve
    plan_player_move(&mut b, &d, &c, "BELLY_DRUM");
    assert_fails_without_a_strike(&mut b, &d, &c, "BELLY_DRUM", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TRICK"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 20);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.held_item = None;
    b.enemy.held_item = None;
    plan_player_move(&mut b, &d, &c, "TRICK");
    assert_fails_without_a_strike(&mut b, &d, &c, "TRICK", true, "But it failed!");

    // CAMOUFLAGE: the default arena is grass, so a GRASS user is unchanged.
    let party = vec![Mon::new(&d, "ODDISH", 30, &["CAMOUFLAGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 21);
    b.enemy_status = StatusCondition::Sleep(3);
    assert_eq!(b.terrain, firered_data::battle::TERRAIN_GRASS, "the arena's own terrain");
    b.player.type_ids = vec![d.type_id("TYPE_GRASS").unwrap()];
    plan_player_move(&mut b, &d, &c, "CAMOUFLAGE");
    assert_fails_without_a_strike(&mut b, &d, &c, "CAMOUFLAGE", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MEMENTO"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 22);
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_stages.attack = -6; // the ROM's `Cmd_trymemento` fails on a
    b.enemy_stages.sp_atk = -6; // target already at both floors
    plan_player_move(&mut b, &d, &c, "MEMENTO");
    assert_fails_without_a_strike(&mut b, &d, &c, "MEMENTO", true, "But it failed!");

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SUBSTITUTE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 23);
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = 1; // less than the quarter the doll costs
    plan_player_move(&mut b, &d, &c, "SUBSTITUTE");
    assert_fails_without_a_strike(
        &mut b,
        &d,
        &c,
        "SUBSTITUTE",
        true,
        "It was too weak to make\na SUBSTITUTE!",
    );
}

/// CONVERSION's own gate, on its own because it needs the *target* to have
/// no types at all (`BattleScript_EffectConversion`, :662
/// `tryconversiontypechange BattleScript_ButItFailed` < :663).
#[test]
fn a_failed_conversion_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CONVERSION"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy.type_ids.clear();
    plan_player_move(&mut b, &d, &c, "CONVERSION");
    assert_fails_without_a_strike(&mut b, &d, &c, "CONVERSION", true, "But it failed!");
}

/// The ability guards, which the ROM answers with a bare `printstring`
/// instead of the move's animation: SOUNDPROOF
/// (`BattleScript_SoundproofProtected`, :4121-4127), DAMP
/// (`BattleScript_DampStopsExplosion`, :4035-4039), STURDY
/// (`BattleScript_SturdyPreventsOHKO`, :4029-4033) and ROAR against
/// SUCTION_CUPS (`BattleScript_AbilityPreventsPhasingOut`, :4073-4077) —
/// plus ROAR's own `forcerandomswitch BattleScript_ButItFailed` (:603),
/// which has no animation anywhere in `BattleScript_EffectRoar`
/// (:596-603).
#[test]
fn an_ability_guard_prints_and_ends_its_beat() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["HYPER_VOICE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy.ability = Some("SOUNDPROOF".into());
    plan_player_move(&mut b, &d, &c, "HYPER_VOICE");
    assert_fails_without_a_strike(
        &mut b,
        &d,
        &c,
        "HYPER_VOICE",
        true,
        "Wild PIDGEY's SOUNDPROOF\nblocks HYPER VOICE!",
    );

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SELF_DESTRUCT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy.ability = Some("DAMP".into());
    let damp_line = format!(
        "{}'s DAMP prevents {} from using SELF_DESTRUCT!",
        b.enemy.display_name(),
        b.player.display_name()
    );
    plan_player_move(&mut b, &d, &c, "SELF_DESTRUCT");
    assert_fails_without_a_strike(&mut b, &d, &c, "SELF_DESTRUCT", true, &damp_line);

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FISSURE"])];
    let mut b = Battle::new(&d, party, "RATTATA", 24, 7);
    b.enemy.ability = Some("STURDY".into());
    let sturdy_line = format!("{} was protected by STURDY!", b.enemy.display_name());
    plan_player_move(&mut b, &d, &c, "FISSURE");
    assert_fails_without_a_strike(&mut b, &d, &c, "FISSURE", true, &sturdy_line);

    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 8);
    b.enemy.ability = Some("SUCTION_CUPS".into());
    let anchor_line =
        format!("{} anchors\nitself with SUCTION CUPS!", b.foe_name());
    plan_player_move(&mut b, &d, &c, "ROAR");
    assert_fails_without_a_strike(&mut b, &d, &c, "ROAR", true, &anchor_line);

    // A trainer whose queue is empty: nothing to drag in.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 9);
    b.is_trainer = true;
    assert!(b.enemy_queue.is_empty(), "no backup on the bench");
    plan_player_move(&mut b, &d, &c, "ROAR");
    assert_fails_without_a_strike(&mut b, &d, &c, "ROAR", true, "But it failed!");
}

/// M709：对手名字的前缀 —— 野生战 "Wild "（`sText_WildPkmnPrefix`），
/// 训练家战 "Foe "（`sText_FoePkmnPrefix`，src/battle_message.c:413-414 的
/// `HANDLE_NICKNAME_STRING_CASE` :1807-1813）。攻击/倒下/无法行动这些带
/// `{…_NAME_WITH_PREFIX}` 的台词都走这一条。
#[test]
fn the_foes_name_wears_the_rom_prefix() {
    let d = dex();
    let party = || vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut wild = Battle::new(&d, party(), "RATTATA", 5, 3);
    assert_eq!(wild.foe_name(), "Wild RATTATA");
    let mut trainer = Battle::new_trainer(
        &d,
        party(),
        vec![Mon::new(&d, "GEODUDE", 12, &["TACKLE"])],
        "LEADER BROCK".into(),
        7,
    );
    assert_eq!(trainer.foe_name(), "Foe GEODUDE", "a trainer's mon, not a wild one");

    // The attack line the box prints uses it.
    wild.script = vec![Step::Attack {
        attacker_is_player: false,
        move_name: "TACKLE".into(),
        damage: 3,
        eff_x10: 10,
        missed: false,
        dyn_power: None,
    }];
    wild.script_pos = 0;
    wild.apply_step_text();
    assert_eq!(wild.message[0], "Wild RATTATA used");
    trainer.script = vec![Step::Attack {
        attacker_is_player: false,
        move_name: "TACKLE".into(),
        damage: 3,
        eff_x10: 10,
        missed: false,
        dyn_power: None,
    }];
    trainer.script_pos = 0;
    trainer.apply_step_text();
    assert_eq!(trainer.message[0], "Foe GEODUDE used");
}

/// M694：战斗收尾的台词不再自造 —— 原作的收尾是：野生胜利**什么都不印**
/// （faint 路径跑经验脚本就 `end2`），训练家胜利印 `victory_steps` 的三页，
/// 逃跑是 `sText_GotAwaySafely`（battle_message.c:320）。败北的两条分支
/// 自 M703 起各自印自己的页（见下一条测试）。
#[test]
fn the_battle_end_prints_the_roms_own_last_box() {
    let d = dex();
    let party = || vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH"])];
    // A wild win: no box at all.
    let mut b = Battle::new(&d, party(), "RATTATA", 5, 3);
    b.script = vec![Step::End(BattleOutcome::Won)];
    b.script_pos = 0;
    b.apply_step_text();
    assert!(b.message.is_empty(), "a wild win prints nothing: {:?}", b.message);
    // Running away: the ROM's own line.
    let mut r = Battle::new(&d, party(), "RATTATA", 5, 3);
    r.script = vec![Step::End(BattleOutcome::Ran)];
    r.script_pos = 0;
    r.phase = BattlePhase::Resolving { t: 0 };
    r.apply_step_text();
    // End hands off to the native escape script before its caption prints.
    for _ in 0..1000 {
        r.update(&d, &chart(), &InputState::new());
        if r.native_text_debug().is_some() {
            break;
        }
    }
    assert_eq!(r.native_text_debug().unwrap()["string_id"], 223);
    assert_eq!(r.message[0], "Got away safely!");
}

/// M703：败北的白屏台词（`BattleScript_LocalBattleLost`，
/// data/battle_scripts_1.s:2925-2947）。野生失败：`sText_PlayerWhiteout`
/// →`sText_PlayerPanicked`；训练家失败走 `BattleScript_LocalBattleLostEnd`：
/// `sText_PlayerWhiteoutAgainstTrainer`→`sText_PlayerPaidAsPrizeMoney`。
/// 两条都是"先印页、`end2` 再交还地面"，钱按 `ComputeWhiteOutMoneyLoss`
/// 算（12 级 × 4 × 2 = 96，徽章 0）。
#[test]
fn a_loss_prints_the_roms_whiteout_pages() {
    let d = dex();
    let party = || vec![Mon::new(&d, "CHARMELEON", 12, &["SCRATCH"])];
    let page = |s: &Step| match s {
        Step::ShowTextPage(a, b) => (a.clone(), b.clone()),
        _ => panic!("expected a message page"),
    };
    // Wild loss: four pages, ending on "… whited out!".
    let mut l = Battle::new(&d, party(), "RATTATA", 5, 3);
    l.player_name = "RED".into();
    l.player_money = 3000;
    assert_eq!(l.loss_amount(), 96, "12 × 4 × 2 (no badges)");
    let pages: Vec<(String, String)> = l.loss_steps().iter().map(page).collect();
    assert_eq!(
        pages,
        vec![
            ("RED is out of".into(), "usable POKéMON!".into()),
            ("RED panicked and lost ¥96…".into(), String::new()),
            ("… … … …".into(), String::new()),
            ("RED whited out!".into(), String::new()),
        ]
    );
    // The pages splice in front of the End step and that step runs once.
    l.script = vec![Step::End(BattleOutcome::Lost)];
    l.script_pos = 0;
    l.apply_step_text();
    assert_eq!(l.script.len(), 5, "four pages + the End that runs again");
    assert!(l.printed_loss_pages(), "and it only splices them once");
    assert_eq!(page(&l.script[l.script_pos]), ("RED is out of".into(), "usable POKéMON!".into()));
    assert_eq!(l.message, vec!["RED is out of".to_string(), "usable POKéMON!".to_string()]);
    // A penniless loss drops the money page (getmoneyreward's zero jump,
    // src/battle_script_commands.c:5415) but keeps "whited out!".
    let mut broke = Battle::new(&d, party(), "RATTATA", 5, 3);
    broke.player_name = "RED".into();
    broke.player_money = 0;
    assert_eq!(broke.loss_amount(), 0);
    let text: Vec<String> = broke.loss_steps().iter().map(|s| page(s).0).collect();
    assert_eq!(
        text,
        vec!["RED is out of", "RED whited out!"],
        "no money, no money page"
    );
    // Trainer loss: "…lost against LEADER BROCK!" then the prize pages.
    let mut t = Battle::new_trainer(
        &d,
        party(),
        vec![Mon::new(&d, "GEODUDE", 12, &["TACKLE"])],
        "LEADER BROCK".into(),
        7,
    );
    t.player_name = "RED".into();
    t.player_money = 3000;
    t.script = vec![Step::End(BattleOutcome::Lost)];
    t.script_pos = 0;
    t.apply_step_text();
    assert_eq!(
        t.message,
        vec!["RED is out of".to_string(), "usable POKéMON!".to_string()]
    );
    let pages: Vec<(String, String)> = t.loss_steps().iter().map(page).collect();
    assert_eq!(
        pages,
        vec![
            ("RED is out of".into(), "usable POKéMON!".into()),
            ("Player lost against".into(), "LEADER BROCK!".into()),
            ("RED paid ¥96 as the prize".into(), "money…".into()),
            ("… … … …".into(), String::new()),
            ("RED whited out!".into(), String::new()),
        ]
    );
    // An early rival fight (`BattleScript_RivalBattleLost`, data/
    // battle_scripts_1.s:2949-2962): the winner recalls its mon, the
    // trainer slides in and says its victory speech — the tutorial case
    // ends there (CHOOSER 1), the Route 22 case falls through to the
    // whiteout pages (CHOOSER 2).
    let mut rival = Battle::new_trainer(
        &d,
        party(),
        vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
        "RIVAL BLUE".into(),
        7,
    );
    rival.player_name = "RED".into();
    rival.player_money = 3000;
    rival.trainer_name_only = "BLUE".into();
    rival.trainer_win_text = Some("BLUE: Yeah!\\nAm I great or what?".into());
    rival.loss_multistring = 1;
    let pages: Vec<(String, String)> = rival.loss_steps().iter().map(page).collect();
    assert_eq!(
        pages,
        vec![
            ("BLUE: SQUIRTLE, come back!".into(), String::new()),
            ("BLUE: Yeah!".into(), "Am I great or what?".into()),
        ],
        "the tutorial recalls and boasts, but never whites out"
    );
    // A rival whose last mon fainted too skips the recall
    // (`jumpifhasnohp BS_ATTACKER`).
    rival.enemy.hp = 0;
    let pages: Vec<String> = rival.loss_steps().iter().map(|s| page(s).0).collect();
    assert_eq!(pages, vec!["BLUE: Yeah!"], "no recall when nothing is left to recall");
    rival.enemy.hp = 1;
    // CHOOSER 2 (Route 22, flags 0): the whiteout pages follow the speech.
    rival.loss_multistring = 2;
    assert_eq!(
        rival.loss_steps().len(),
        2 + 5,
        "the route 22 rival's loss still whites the player out"
    );
}

/// The shielded *foe*: `sText_PkmnProtectedItself`'s
/// `{B_DEF_NAME_WITH_PREFIX}` is the defender, so a wild foe's page carries
/// the "Wild " prefix (src/battle_message.c:66; `foe_name` above).
#[test]
fn the_shielded_foe_names_itself_with_its_prefix() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SLASH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
    b.enemy.moves = vec![("PROTECT".to_string(), 10)];
    let hp_before = b.enemy.hp;
    let pp_before = b.player.moves[0].1;
    let steps = b.plan_turn(&d, &c, "SLASH");
    assert!(!b.enemy_protect,"end-turn clears foe shield after it blocked the strike");
    assert!(
        !steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. }
            if move_name == "SLASH")),
        "the blocked strike carries no animation (M1051 §4.1)"
    );
    assert_eq!(b.enemy.hp, hp_before, "the shielded foe is untouched");
    assert_eq!(b.player.moves[0].1, pp_before - 1, "our own PP is still spent");
    let (pages, _anim_frames, anim_labels) = turn_pages(&d, &c, &mut b, steps);
    assert!(
        !anim_labels.iter().any(|l| l.contains("SLASH")),
        "the shielded strike plays no animation: {anim_labels:?}"
    );
    let shield = pages
        .iter()
        .find(|p| p.len() == 2 && p[1] == "protected itself!")
        .expect("the foe's shield page");
    assert_eq!(shield[0], "Wild PIDGEY", "the defender's name carries its prefix");
    assert!(
        !pages.iter().any(|p| p.iter().any(|t| t.contains("attack missed"))),
        "no miss line on the shielded strike"
    );
}

#[test]
fn single_multihit_enemy_faint_names_the_outgoing_mon() {
    let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.accuracy=100;d.apply_move_overrides([mv]);
    let mut b=Battle::new(&d,vec![Mon::new(&d,"HITMONTOP",30,&["DOUBLE_KICK"])],"SNORLAX",40,37);
    settle_intro(&mut b,&d,&c);b.player.speed=1000;b.player.ability=None;b.enemy.ability=None;b.enemy.hp=1;b.enemy.moves=vec![("SPLASH".into(),30)];
    b.is_trainer=true;b.admit_test_enemy(Mon::new(&d,"PIDGEY",20,&["SPLASH"]));
    let replacement_hp=b.enemy_queue[0].hp;b.script=b.begin_live_turn(&d,&c,"DOUBLE_KICK",true);
    assert_eq!(b.enemy.species,"SNORLAX", "the outgoing mon remains live until faint callbacks finish");
    b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();let mut input=InputState::new();let mut faint=false;let mut sent=false;
    for _ in 0..6000 {
        if matches!(b.phase,BattlePhase::Menu){break;}
        if matches!(b.script.get(b.script_pos),Some(Step::Faint{enemy_fainted:true})) {
            faint=true;assert_eq!(b.single_faint.as_ref().unwrap().caption[0],"Foe SNORLAX");
            assert_eq!(b.studio_hp_observation()["shown"][1],0);
        }
        if b.message.join(" ").contains("sent out PIDGEY") {
            sent=true;assert_eq!(b.studio_hp_observation()["shown"][1],replacement_hp,
                "send-out must show its own HP: {:?}, live={}, displayed={}, shown={:?}", b.studio_hp_observation(), b.enemy.hp, b.displayed_enemy().hp, b.hp_show);
        }
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert!(faint&&sent);assert!(matches!(b.phase,BattlePhase::Menu));
}

/// M892 / MAGNITUDE：`magnitudedamagecalculation` 抽出来的
/// `gDynamicBasePower` 既进伤害（`CalculateBaseDamage` 的 `powerOverride`
/// → `gBattleMovePower`，src/pokemon.c:2396-2401）也进**动画**
/// （`Cmd_attackanimation` 的 `BtlController_EmitMoveAnimation`，
/// battle_script_commands.c:1688）；台词 `STRINGID_MAGNITUDESTRENGTH`
/// （"MAGNITUDE {n}!"）在攻击动画**之前**打（`pause 32` → 打印 →
/// `waitmessage 64` → 才进 hit chain），所以动画跑的那几十帧里消息框一直是
/// 那一句（M882 实测的真机那一帧就是 "MAGNITUDE 8!" + 振幅 12）。
#[test]
fn magnitude_carries_its_power_and_prints_the_strength_line() {
    // 表：0..99 → 威力 10/30/50/70/90/110/150、magnitude 4..10。
    for (roll, power, mag) in [
        (0u32, 10u16, 4u8), (4, 10, 4), (5, 30, 5), (14, 30, 5),
        (15, 50, 6), (34, 50, 6), (35, 70, 7), (64, 70, 7),
        (65, 90, 8), (84, 90, 8), (85, 110, 9), (94, 110, 9),
        (95, 150, 10), (99, 150, 10),
    ] {
        assert_eq!(magnitude_power(roll), (power, mag), "roll {roll}");
        assert_eq!(magnitude_number(power), mag, "power {power}");
    }
    // 抽签钉死（M892 的固定装置）：与真机那一帧同桶 = magnitude 8。
    // 对手不能用飞行系（MAGNITUDE 是地面招）。
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "MAROWAK", 30, &["MAGNITUDE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.forced_move_power = Some(90);
    let steps = b.plan_turn(&dex(), &chart(), "MAGNITUDE");
    let Some((damage, dynp)) = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, dyn_power, .. } if move_name == "MAGNITUDE" => {
            Some((*damage, *dyn_power))
        }
        _ => None,
    }) else {
        panic!("no MAGNITUDE step");
    };
    assert_eq!(dynp, Some(DynPower { power: 90, magnitude: Some(8) }));
    assert!(damage > 0, "the pinned bucket dealt damage");
    // 施放那一拍：先攻击词；动画要等那两句拍完才出现，出现时 move_power
    // 已经是 90（摇晃振幅 = 90/10 + 3 = 12，M882 量的真机值）。
    let party = vec![Mon::new(&d, "MAROWAK", 30, &["MAGNITUDE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.script = vec![Step::Attack {
        attacker_is_player: true,
        move_name: "MAGNITUDE".into(),
        damage,
        eff_x10: 10,
        missed: false,
        dyn_power: dynp,
    }];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let used = b.player.display_name().to_string();
    assert_eq!(b.message, vec![format!("{used} used"), "MAGNITUDE!".to_string()]);
    assert!(b.move_anim.is_none(), "the animation waits for the beats");
    let mut input = InputState::new();
    let mut saw_line = false;
    for _ in 0..400 {
        input.begin_frame();
        b.update(&d, &c, &input);
        if b.message == vec!["MAGNITUDE 8!".to_string()] {
            saw_line = true;
        }
        if b.move_anim.is_some() {
            break;
        }
    }
    assert!(saw_line, "the strength line came up");
    let anim = b.move_anim.as_ref().expect("the animation started");
    assert_eq!(
        anim.move_power, 90,
        "`gAnimMovePower` = `gBattleMovePower` = `gDynamicBasePower`"
    );
    assert_eq!(
        b.message,
        vec!["MAGNITUDE 8!".to_string()],
        "the line stays up for the whole animation"
    );
}

/// The strike's own line is `sText_AttackerUsedX` — "{attacker} used" and
/// the move's name, nothing else (src/battle_message.c:421).  The
/// effectiveness words are `resultmessage`'s own line, which lands after
/// the animation (`Cmd_resultmessage`, battle_script_commands.c:1930-2017;
/// the tests below).
#[test]
fn the_attack_line_names_only_the_move() {
    let mut b = strike_battle("EMBER");
    b.script = vec![Step::Attack {
        attacker_is_player: true,
        move_name: "EMBER".into(),
        damage: 12,
        eff_x10: 5,
        missed: false,
        dyn_power: None,
    }];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let name = b.player.display_name().to_string();
    assert_eq!(b.message, vec![format!("{name} used"), "EMBER!".to_string()]);
    assert_eq!(
        b.strike_result.as_ref().map(|v| v.join(" ")),
        Some("It's not very effective…".to_string()),
        "the result line is parked for after the animation"
    );
}

/// Both throwing scripts use B_PLAYER_NAME, not the active battler's name
/// (battle_message.c sText_PlayerUsedItem). Safari has a trainer back
/// sprite in place of the battler, but keeps the same player-name token.
#[test]
fn ball_throw_message_names_the_player_in_normal_and_safari_battles() {
    let d = dex();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut normal = Battle::new(&d, party.clone(), "RATTATA", 10, 3);
    normal.player_name = "LEAF".into();
    normal.start_ball_anim("POKE_BALL".into(), firered_data::CatchOutcome::BrokeOut(0), false, false);
    assert_eq!(normal.message, vec!["LEAF used", "POKé BALL!"]);
    let mut safari = Battle::new_safari(&d, party, "CHANSEY", 20, 3, [0; 6]);
    safari.player_name = "RED".into();
    safari.start_ball_anim("SAFARI_BALL".into(), firered_data::CatchOutcome::BrokeOut(0), true, false);
    assert_eq!(safari.message, vec!["RED used", "SAFARI BALL!"]);
}
#[test]
fn single_attack_scene_off_waits_then_releases_sound_and_hit_with_no_animation_rng() {
    let d = dex();
    let c = chart();
    for (name, scene_on, missed, effectiveness, pause) in [
        ("SCRATCH",false,false,10,true), ("SCRATCH",true,true,10,true),
        ("SCRATCH",true,false,0,true), ("SUBSTITUTE",false,false,10,false),
        ("TRANSFORM",false,false,10,false),
    ] {
        let mut b = strike_battle(name);
        b.anim_on = scene_on;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.script = vec![Step::AttackStringComplete,Step::Attack {
            attacker_is_player:true,move_name:name.into(),damage:5,
            eff_x10:effectiveness,missed,dyn_power:None,
        }];
        b.script_pos = 0;
        b.pending_sfx.clear();
        b.apply_step_text();
        if !pause { assert!(b.move_anim.is_some(),"{name}"); continue; }
        let rng = b.rng.calls();
        for remaining in (0..=32).rev() {
            assert!(matches!(b.strike,Some(StrikeBeat::AnimationPause {remaining:r,..}) if r==remaining));
            assert!(b.move_anim.is_none() && b.hit_anim.is_none() && b.dash_anim.is_none());
            assert!(!b.pending_sfx.iter().any(|s|s.id==firered_data::sfx::SE_EFFECTIVE));
            let mut input = InputState::new(); input.press(GbButton::A);
            b.update(&d,&c,&input);
        }
        let hit = !missed && effectiveness!=0;
        assert_eq!(b.pending_sfx.iter().any(|s|s.id==firered_data::sfx::SE_EFFECTIVE),hit);
        b.update(&d,&c,&InputState::new());
        assert_eq!(b.hit_anim.is_some(),hit);
        assert_eq!(b.rng.calls(),rng);
    }
}
