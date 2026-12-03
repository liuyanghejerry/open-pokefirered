//! Animation regression tests.

use super::*;

#[test]
fn single_general_animation_substitute_gate_uses_controller_and_native_exceptions() {
    let d = dex();
    let exceptions = ["General_SubstituteFade", "General_Rain", "General_Sun", "General_Sandstorm", "General_Hail", "General_SnatchMove"];
    let ordinary = ["General_StatsChange", "General_SubstituteAppear", "General_HeldItemEffect", "General_FocusBand",
        "General_FocusPunchSetUp", "General_FutureSightHit", "General_DoomDesireHit", "General_IngrainHeal", "General_WishHeal"];
    for player in [true, false] { for own_sub in [false, true] { for target_sub in [false, true] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, 5);
        if player { b.player_sub = u16::from(own_sub); b.enemy_sub = u16::from(target_sub); }
        else { b.enemy_sub = u16::from(own_sub); b.player_sub = u16::from(target_sub); }
        let rng = (b.rng.state(), b.rng.calls()); let hp = [b.player.hp, b.enemy.hp];
        b.take_sfx_requests();
        for label in exceptions.into_iter().chain(ordinary) {
            b.move_anim = None;
            let started = b.start_label_anim(label, player, !player, None);
            assert_eq!(started, !own_sub || exceptions.contains(&label), "{label}, controller {player}, own {own_sub}, target {target_sub}");
            assert_eq!(b.move_anim.is_some(), started);
            if started { assert_eq!(b.move_anim.as_ref().unwrap().script_label(), label); }
            assert_eq!((b.rng.state(), b.rng.calls()), rng); assert_eq!([b.player.hp, b.enemy.hp], hp);
            assert!(b.take_sfx_requests().is_empty(), "no interpreter callback before registration returns");
        }
    } } }
}

#[test]
fn single_general_animation_deferred_printing_keeps_substitute_snapshot() {
    let d = dex(); let c = chart();
    for player in [true, false] { for behind in [false, true] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])], "SNORLAX", 30, 5);
        settle_intro(&mut b, &d, &c); b.take_sfx_requests();
        // Use the delayed-hit general label: it waits for the preceding
        // caption's printer before attempting its controller animation.
        b.script = vec![Step::PlayLabelAnim { label: "General_FutureSightHit", attacker_is_player: player,
            target_is_player: !player, controller_behind_substitute: behind }, Step::ShowText("continued".into())];
        b.script_pos = 0; b.phase = BattlePhase::Resolving { t: 0 };
        b.message = vec!["the preceding caption is still printing".into()]; b.typing = true; b.typed_frames = 0;
        b.apply_step_text(); assert!(b.pending_anim.is_some()); assert!(b.move_anim.is_none());
        // Current logical state deliberately contradicts the saved state.
        if player { b.player_sub = u16::from(!behind); } else { b.enemy_sub = u16::from(!behind); }
        b.typed_frames = b.typed_cost();
        for _ in 0..10 {
            b.update(&d, &c, &InputState::new());
            if b.pending_anim.is_none() { break; }
        }
        assert!(b.pending_anim.is_none()); assert_eq!(b.move_anim.is_none(), behind);
        if !behind { assert_eq!(b.move_anim.as_ref().unwrap().script_label(), "General_FutureSightHit"); }
    } }
}

/// M353: the rebound channel bypasses the volatile gates — a bounced
/// move lands even when the coat holder has that very move DISABLEd,
/// and the replay's MoveEnd records GROWL on the current coat holder.
/// (TAUNT can't feature: it would block the MAGIC_COAT arming itself,
/// which is also a status move.)
#[test]
fn bounce_ignores_volatile_gates() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MAGIC_COAT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("GROWL".into(), 40)];
    b.player_disabled = Some(("GROWL".into(), 2));
    b.player_tormented = true;
    b.player_last_move = Some("TACKLE".into());
    let steps = b.plan_turn(&d, &c, "MAGIC_COAT");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.contains("was bounced back by MAGIC COAT!"))), "bounced");
    assert_eq!(b.enemy_stages.attack, -1, "the bounce lands despite the holder's disable+torment");
    // Original Cmd_moveend:4235-4258 (pret 037335f4): Magic Coat
    // changes the attacker without the Snatch swap marker.
    assert_eq!(b.player_last_move.as_deref(), Some("GROWL"), "the current coater owns the reflected move's MoveEnd");
    assert_eq!(b.enemy.moves[0].1, 39, "MagicCoatBounce pays the original user's PP before redirecting");
}

#[test]
fn bounce_paralysis_native_threshold_and_status_guards() {
    let d = dex();
    for player in [true, false] { for grace in [false, true] {
        for roll in [0, 30, 31, 60, 61, 99] {
            let seed = (0..10000).find(|seed| EncounterRng::new(*seed).next(100) == roll).unwrap();
            for guard in 0..7 {
                let party = vec![Mon::new(&d, "RATTATA", 30, &["BOUNCE"])];
                let mut b = Battle::new(&d, party, "MEOWTH", 30, 7);
                b.rng = EncounterRng::new(seed);
                let actor = if player { &mut b.player } else { &mut b.enemy };
                actor.ability = if grace { Some("SERENE_GRACE".into()) } else { None };
                let target = if player { &mut b.enemy } else { &mut b.player };
                target.ability = match guard { 1 => Some("SHIELD_DUST".into()), 2 => Some("LIMBER".into()), _ => None };
                if guard == 5 { target.hp = 0; }
                if guard == 3 { if player { b.enemy_safeguard = 5; } else { b.player_safeguard = 5; } }
                if guard == 6 { if player { b.enemy_status = StatusCondition::Burn; } else { b.player_status = StatusCondition::Burn; } }
                b.native_single_action_actor(usize::from(!player));
                b.native_single_move_target(usize::from(player));
                let mut steps = Vec::new(); let calls = b.rng.calls();
                bounce_paralysis(&mut b, &d, player, guard == 4, 30, &mut steps);
                assert_eq!(b.rng.calls(), calls + 1);
                let par = if player { b.enemy_status } else { b.player_status };
                assert_eq!(par == StatusCondition::Paralysis, guard == 0 && roll <= if grace { 60 } else { 30 });
            }
        }
    }}
}

#[test]
fn bounce_release_uses_native_status_child_and_permanent_status_for_both_sides() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for player in [true,false] {
        let mut found=false;
        for seed in 0..32 {
            let mut b=Battle::new_trainer(dex,
                vec![Mon::new(dex,"SNORLAX",30,&["BOUNCE"])],
                vec![Mon::new(dex,"PORYGON",30,&["SPLASH"])],"TRAINER".into(),seed);
            for mon in [&mut b.player,&mut b.enemy] {mon.ability=None;mon.hp=500;mon.max_hp=500;}
            b.player.speed=500;b.enemy.speed=10;
            if !player {std::mem::swap(&mut b.player,&mut b.enemy);}
            b.party[0]=b.player.clone();b.obedience.exempt=true;b.anim_on=true;b.text_speed=2;b.phase=BattlePhase::Menu;
            let pp=if player {b.player.moves[0].1} else {b.enemy.moves[0].1};
            let mut movie=false;let mut caption=false;
            for turn in 0..2 {
                let name=b.player.moves[0].0.clone();
                b.script=b.begin_live_turn(dex,&chart,&name,true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
                for frame in 0..20000 {
                    b.dex_registration_vblank();
                    movie |= b.move_anim.as_ref().is_some_and(|a|a.script_label()=="Status_Paralysis");
                    caption |= b.native_text_debug().is_some_and(|t|t["string_id"]==55);
                    if matches!(b.phase,BattlePhase::Menu) {break;}
                    let mut input=InputState::new();if frame%2==0 {input.press(GbButton::A);}
                    b.update(dex,&chart,&input);
                }
                assert!(matches!(b.phase,BattlePhase::Menu));
                if turn==0 {assert!(b.player_status.is_none() && b.enemy_status.is_none());assert!(!movie && !caption);}
            }
            if (if player {b.enemy_status} else {b.player_status})!=StatusCondition::Paralysis {continue;}
            assert!(movie && caption);
            assert_eq!(b.healthbox_status(!player),StatusCondition::Paralysis);
            if !player {assert_eq!(b.party[0].status,Some(StatusCondition::Paralysis));}
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},pp-1);
            found=true;break;
        }
        assert!(found);
    }
}

#[test]
fn single_bounce_preparation_has_no_status_and_release_can_paralyze() {
    let d=dex();let c=chart();
    for player in [true,false] {
        let mut paralyzed=0;let mut clear=0;
        for seed in 0..32u32 {
            let party=vec![Mon::new(&d,"RATTATA",30,&[if player {"BOUNCE"} else {"SPLASH"}])];
            let mut b=Battle::new(&d,party,"MEOWTH",30,seed.wrapping_mul(0x9e3779b9));
            b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
            b.player.ability=None;b.enemy.ability=None;
            b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
            b.enemy.moves=vec![(if player {"SPLASH"} else {"BOUNCE"}.into(),1)];
            b.player.moves[0].1=1;
            let pick=if player {"BOUNCE"} else {"SPLASH"};
            b.plan_turn(&d,&c,pick);
            assert_eq!(if player {b.enemy_status} else {b.player_status},StatusCondition::None);
            let steps=b.plan_turn(&d,&c,pick);
            assert!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,damage,..}
                if *attacker_is_player==player && move_name=="BOUNCE" && *damage>0)));
            if (if player {b.enemy_status} else {b.player_status})==StatusCondition::Paralysis {paralyzed+=1;} else {clear+=1;}
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},0);
        }
        assert!(paralyzed>0 && clear>0);
    }
}

/// M1014：回合里的每一行**打字机**都从控件落上来的那一帧起算，而且动画
/// 等这行打完（`attackstring` 的 printer 占着这一侧的控制器，
/// `OpponentHandlePrintString` 结尾挂 `CompleteOnInactiveTextPrinter`）。
/// 量到的真机节奏（研究所对手战，docs/regression-m1014 §1.2）：第一个字与
/// 窗框同帧，之后每字 `per_char` 帧、换行多 `per_char - 1` 帧。
#[test]
fn the_attack_line_types_before_the_animation() {
    let d = dex();
    let c = chart();
    let mut b = strike_battle("SCRATCH");
    b.script = vec![
        Step::Attack {
            attacker_is_player: true,
            move_name: "SCRATCH".into(),
            damage: 12,
            eff_x10: 10,
            missed: false,
            dyn_power: None,
        },
        Step::ShowText("after".into()),
    ];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    // The line is up from the step's own frame, and its first character
    // with it ("CHARMANDER used" — CHARMELEON here, so the count is the
    // box's own).
    let line1 = b.message[0].chars().count();
    assert_eq!(b.typed_revealed(), 1, "the first character lands with the line");
    assert!(b.move_anim.is_none(), "the animation waits for the printer");
    // One character a beat, the line break costing `per - 1` extra.
    let per = b.per_char();
    let full = b.typed_cost();
    let mut input = InputState::new();
    for i in 1..=(full as usize) {
        input.begin_frame();
        b.update(&d, &c, &input);
        let want = crate::game::glyphs_revealed(&b.message, per + i as u32, per);
        assert_eq!(b.typed_revealed(), want, "frame {i} of the printer");
    }
    assert_eq!(b.typed_revealed(), b.typed_total(), "the whole line is up");
    assert_eq!(
        b.typed_cost(),
        per * (line1 + b.message[1].chars().count()) as u32 + (per - 1),
        "the break costs `per - 1` (the ROM's CHAR_NEWLINE)"
    );
    // The animation starts the frame the line is through — not before.
    assert!(
        b.move_anim.is_some(),
        "attackanimation runs once the printer is done"
    );
}

/// `waitanimation` (data/battle_scripts_1.s:258): the script sits on the
/// strike's own step until the move's anim script ends — a press does not
/// cut it short — and `resultmessage` only prints after that and the bar
/// have landed.  The next step's text must not appear while the animation
/// is up: that is what used to cut Water Gun's droplets off at frame 62.
#[test]
fn the_result_line_waits_for_the_animation() {
    let d = dex();
    let c = chart();
    let mut b = strike_battle("EMBER");
    b.script = vec![
        Step::Attack {
            attacker_is_player: true,
            move_name: "EMBER".into(),
            damage: 12,
            eff_x10: 5,
            missed: false,
            dyn_power: None,
        },
        Step::ShowText("after".into()),
    ];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    // M1014: `attackstring` goes up first and its printer owns the
    // battler's controller, so `attackanimation` has not been reached —
    // the animation is not created until the line is up.
    assert!(b.move_anim.is_none(), "the line is still printing");
    assert_eq!(b.message[1], "EMBER!", "the attack string is up");
    // Five frames with A held: the press is `canABSpeedUpPrint`, which
    // finishes the line and starts the animation on the spot — the
    // chain's own beats still do not take presses.
    let mut input = InputState::new();
    for _ in 0..5 {
        input.begin_frame();
        input.press(GbButton::A);
        b.update(&d, &c, &input);
        input.release(GbButton::A);
    }
    assert_eq!(
        b.move_anim.as_ref().map(|a| a.script_label().to_string()),
        Some("Move_EMBER".to_string()),
        "the move's own anim script is running"
    );
    assert_eq!(b.script_pos, 0, "the script is parked on the strike");
    assert_eq!(b.message[1], "EMBER!", "and the result line is not up yet");
    // Run it out: the animation, then the bar, then `resultmessage`.
    for _ in 0..400 {
        if b.message.iter().any(|l| l.contains("not very effective")) {
            break;
        }
        input.begin_frame();
        b.update(&d, &c, &input);
    }
    assert_eq!(
        b.message,
        vec!["It's not very effective…".to_string()],
        "the effectiveness line is its own message"
    );
    assert_eq!(b.script_pos, 0, "and it is still the same step");
    // `waitmessage B_WAIT_TIME_LONG` after it: the script carries on once
    // that count is out — a press is `canABSpeedUpPrint`, which has
    // nothing left to speed up here (src/text.c:645-655; M1014).
    for _ in 0..2 * (B_WAIT_TIME_LONG + 100) {
        input.begin_frame();
        b.update(&d, &c, &input);
        if b.script_pos == 1 {
            break;
        }
    }
    assert_eq!(b.script_pos, 1, "the next step is up");
    assert_eq!(b.message, vec!["after".to_string(), String::new()]);
}

/// The other half of the same rule: a second strike does not replace the
/// first one's animation.  The script only reaches the second step once
/// the first chain has landed (its animation, the bar and its own line),
/// so the second move's anim never appears while the first step is up.
#[test]
fn a_second_strike_waits_for_the_first_animation() {
    let d = dex();
    let c = chart();
    let mut b = strike_battle("EMBER");
    let attack = |player: bool, mv: &str| Step::Attack {
        attacker_is_player: player,
        move_name: mv.into(),
        damage: 8,
        eff_x10: 10,
        missed: false,
        dyn_power: None,
    };
    b.script = vec![attack(true, "EMBER"), attack(false, "TACKLE")];
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    // Mash A through the first strike: the only animation up while the
    // script still sits on step 0 is the player's own, and the foe's
    // TACKLE only starts after the step has moved on.
    let mut input = InputState::new();
    let mut early_tackle = 0;
    let mut late_ember = 0;
    let mut moved = false;
    for _ in 0..400 {
        input.begin_frame();
        input.press(GbButton::A);
        b.update(&d, &c, &input);
        input.release(GbButton::A);
        // The step the script is on *now* (the advance and its
        // `apply_step_text` happen inside the same update).
        let on_step = b.script_pos;
        let label = b.move_anim.as_ref().map(|a| a.script_label().to_string());
        if label.as_deref() == Some("Move_TACKLE") && on_step == 0 {
            early_tackle += 1;
        }
        if label.as_deref() == Some("Move_EMBER") && on_step >= 1 {
            late_ember += 1;
        }
        if on_step >= 1 {
            moved = true;
        }
        if moved && b.move_anim.is_none() {
            break;
        }
    }
    assert_eq!(early_tackle, 0, "the first strike's animation was never cut");
    assert_eq!(late_ember, 0, "and it does not outlive its own step");
    assert!(moved, "the script did move on to the second strike");
}

/// The other half of M1072: a landing that misses is
/// `BattleScript_FutureAttackMiss` (`data/battle_scripts_1.s:3481-3488`) —
/// the miss line and nothing else, **no** `playanimation`, so no
/// `Step::PlayLabelAnim` and no animation on the beat that carries the
/// landing.  FUTURE_SIGHT's landing is a 90-accuracy `accuracycheck`, so
/// the seeds are walked until one rolls low.
#[test]
fn a_missed_future_sight_blast_plays_no_animation() {
    let d = dex();
    let c = chart();
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    fn landing_line(b: &Battle) -> Option<usize> {
        b.script
            .iter()
            .position(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("took the")))
    }
    let mut found = false;
    for seed in 1..120u32 {
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "GROWL"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(9);
        settle_intro(&mut b, &d, &c);
        plan(&mut b, &d, &c, "FUTURE_SIGHT");
        frames_to_menu(&mut b, &d, &c, 3000);
        plan(&mut b, &d, &c, "GROWL");
        frames_to_menu(&mut b, &d, &c, 3000);
        plan(&mut b, &d, &c, "GROWL");
        let Some(line) = landing_line(&b) else { continue };
        if b.script.iter().any(|s| matches!(s, Step::PlayLabelAnim { .. })) {
            continue; // a landing that hit: the animated branch
        }
        assert!(
            b.script[line + 1..].iter().any(
                |s| matches!(s, Step::ShowTextPage(_, t) if t == "attack missed!")
            ),
            "seed {seed}: the miss branch is the landing's page plus the miss line"
        );
        let mut a = InputState::new();
        for f in 0..3000u32 {
            a.begin_frame();
            a.press(GbButton::A);
            b.update(&d, &c, &a);
            a.release(GbButton::A);
            if b.script_pos >= line && b.move_anim.is_some() {
                panic!("seed {seed}: the miss branch started an animation (frame {f})");
            }
            if matches!(b.phase, BattlePhase::Menu) {
                found = true;
                break;
            }
        }
        break;
    }
    assert!(found, "a missing landing was driven to the menu");
}

/// DOOM_DESIRE's landing miss is the pair's shared
/// `BattleScript_FutureAttackMiss` (`data/battle_scripts_1.s:3492-3499`):
/// the miss line and nothing else. The landing draw is pinned after
/// native wild selection, independently of preceding setup turns.
#[test]
fn a_missed_doom_desire_blast_plays_no_animation() {
    let d = dex();
    let c = chart();
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["DOOM_DESIRE", "GROWL"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 4);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(9);
    b.enemy.moves=vec![("SPLASH".into(),40)];
    settle_intro(&mut b, &d, &c);
    plan(&mut b, &d, &c, "DOOM_DESIRE");
    frames_to_menu(&mut b, &d, &c, 3000);
    plan(&mut b, &d, &c, "GROWL");
    frames_to_menu(&mut b, &d, &c, 3000);
    let seed=(0..10000).find(|seed| {
        let mut rng=EncounterRng::new(*seed);
        advance_wild_turn_choice_rng(&mut rng,&[0]);
        rng.next(100)>=85
    }).unwrap();
    b.rng=EncounterRng::new(seed);
    plan(&mut b, &d, &c, "SPLASH");
    let line = b
        .script
        .iter()
        .position(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("took the")))
        .expect("the landing's page is in the plan");
    assert!(
        !b.script.iter().any(|s| matches!(s, Step::PlayLabelAnim { .. })),
        "the miss branch carries no playanimation"
    );
    assert!(
        b.script[line + 1..]
            .iter()
            .any(|s| matches!(s, Step::ShowTextPage(_, t) if t == "attack missed!")),
        "the miss branch is the landing's page plus the miss line"
    );
    let mut a = InputState::new();
    let mut reached = false;
    for f in 0..3000u32 {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if b.script_pos >= line && b.move_anim.is_some() {
            panic!("the miss branch started an animation (frame {f})");
        }
        if matches!(b.phase, BattlePhase::Menu) {
            reached = true;
            break;
        }
    }
    assert!(reached, "the missing landing was driven to the menu");
}

/// M426: the templates the renderer skips (blend utilities and mon movers)
/// really have no graphics sheet, and the scripts do use them — so the
/// skip is the fix for the 5px speck the audit measured in 77 moves, not a
/// silent loss of art.
#[test]
fn gfx_less_templates_are_utilities() {
    let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
    let db = firered_data::move_anims::MoveAnimsDb::shared();
    for name in [
        "gSimplePaletteBlendSpriteTemplate",
        "gComplexPaletteBlendSpriteTemplate",
        "gSlideMonToOriginalPosSpriteTemplate",
        "gSlideMonToOffsetSpriteTemplate",
        "gSlideMonToOffsetAndBackSpriteTemplate",
        "gHorizontalLungeSpriteTemplate",
        "gVerticalDipSpriteTemplate",
        "gBowMonSpriteTemplate",
        "gShakeMonOrTerrainSpriteTemplate",
    ] {
        assert!(gfx.template(name).is_none(), "{name} must have no sheet");
        let used = db.label_streams().any(|(_, cmds)| {
            cmds.iter().any(|c| {
                c.op() == "createsprite"
                    && c.args().first().and_then(|o| o.sym()) == Some(name)
            })
        });
        assert!(used, "{name} is not used by any script");
    }
}

/// M866: the OAM alpha blend's two operands are re-expanded from their
/// 5-bit channels mGBA's way before the sixteenths mix.  The droplet's own
/// pixels over Squirtle's body are the evidence — the ROM's frame reads
/// (238, 160, 203) where the port's reads (237, 159, 203), one 5-bit step
/// in the green, because gbagfx's `v * 255 / 31` (what the port's art
/// carries) and mGBA's `(v << 3) | (v >> 2)` differ by one 8-bit unit and
/// the truncating divide below can land on the far side of a bucket edge.
/// Every one of the eight pixels solves with these numbers
/// (docs/regression-m866/notes.md).
#[test]
fn anim_alpha_blend_expands_its_operands_mgbas_way() {
    // Palette entry 5 of ANIM_TAG_SMALL_BUBBLES over the belly's green
    // (49) at `setalpha 12, 8`: the re-expansion is the ROM's 160, the
    // raw palette value its own 159.
    assert_eq!(expand5(Rgba::rgb(180, 180, 255)), Rgba::rgb(181, 181, 255));
    assert_eq!(blend_alpha(181, 49, 12, 8), 160, "the ROM's own green");
    assert_eq!(blend_alpha(180, 49, 12, 8), 159, "what the raw value gives");
    // The destination is re-expanded too: one unit on it moves the mix.
    assert_eq!(blend_alpha(181, 48, 12, 8), 159);
    // EVA + EVB over 16 clamps at the top, it does not wrap.
    assert_eq!(blend_alpha(255, 255, 16, 16), 255);
}

/// M410: the player's side bounces while a menu is up — the ROM's
/// HandleInputChooseAction calls `DoBounceEffect(..., BOUNCE_HEALTHBOX/
/// BOUNCE_MON, 7, 1)` every frame, so the healthbox and the mon ride
/// `y2 = Sin(index, 1) + 1` (the mon's index starts at 192, the box's at
/// 128, +7 per frame). The oracle's action-menu frame is 67 frames in —
/// index 85 on the box and 149 on the mon, where the ROM's own frame
/// carries 88 and 152, i.e. the same two phases (M418; the art's rest
/// place is the `y2 = 1` frame, so the mon's origin sits one pixel below
/// where M403 put it).
#[test]
fn player_side_bounce_follows_do_bounce_effect() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    // Before the menu: the ROM pins y2 = 0 (EndBounceEffect).
    assert_eq!(b.bounce_off(true), -1);
    assert_eq!(b.bounce_off(false), -1);

    let mut idle = InputState::new();
    for _ in 0..INTRO_LEAD_FRAMES {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    let mut a = InputState::new();
    for _ in 0..6 {
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
    }
    assert!(matches!(b.phase, BattlePhase::Intro), "still in the intro");
    // The send-out owns its frames; a press only lands once it is done.
    skip_sendout(&mut b, &d, &c);
    a.begin_frame();
    a.press(GbButton::A);
    b.update(&d, &c, &a);
    assert!(matches!(b.phase, BattlePhase::Menu), "the action menu came up");
    assert_eq!(b.bounce_t, Some(0), "the action menu starts the bounce");
    // First frame: the mon's index 192 is -1 (y2 0), the box's 128 is 0 (y2 1).
    assert_eq!(b.bounce_off(true), -1);
    assert_eq!(b.bounce_off(false), 0);

    for _ in 0..60 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(b.bounce_off(true), 0, "the mon at the calibrated phase");
    assert_eq!(b.bounce_off(false), 0, "the box at the calibrated phase");
    // Half a sine cycle later both have swung to the low phase.
    for _ in 0..18 {
        idle.begin_frame();
        b.update(&d, &c, &idle);
    }
    assert_eq!(b.bounce_off(true), -1);
    assert_eq!(b.bounce_off(false), -1);

    // Committing an action ends the bounce (EndBounceEffect).
    b.phase = BattlePhase::Resolving { t: 0 };
    idle.begin_frame();
    b.update(&d, &c, &idle);
    assert_eq!(b.bounce_t, None);
    assert_eq!(b.bounce_off(true), -1);
}

/// M449/M971: the emergence the ROM's `SpriteCB_ReleaseMonFromBall` starts
/// (`BATTLER_AFFINE_EMERGE` + the 0x1000 y2 climb): the mon is 40/256 of
/// its size sixteen pixels below its place at the release, grows 18/256 a
/// frame for twelve frames and climbs 288/256 px a frame for fourteen.
/// M971 anchors this on the ROM's own release frame (`SEND_OUT_BALL_OPEN`,
/// the ball's open frame) rather than on the frame the mon shows on: the
/// climb's first value is written on the release's *next* frame — the 14 px
/// the ROM's own frames carry there — and the accumulator is a step further
/// on (see `SEND_OUT_EMERGE_LEAD`).
#[test]
fn emergence_grows_and_climbs_like_the_rom() {
    assert_eq!(sendout_emergence(SEND_OUT_BALL_OPEN - 1, SEND_OUT_BALL_OPEN), None);
    assert_eq!(
        sendout_emergence(SEND_OUT_BALL_OPEN, SEND_OUT_BALL_OPEN),
        Some((40.0 / 256.0, 16))
    );
    assert_eq!(
        sendout_emergence(SEND_OUT_RELEASE, SEND_OUT_BALL_OPEN),
        Some((58.0 / 256.0, 14)),
        "the mon's first visible frame: one climb step in, two affine steps"
    );
    assert_eq!(
        sendout_emerge_scale(SEND_OUT_RELEASE, SEND_OUT_BALL_OPEN),
        Some(0x3A),
        "…and the accumulator the release's own frame leaves it at"
    );
    assert_eq!(
        sendout_emerge_scale(SEND_OUT_RELEASE + SEND_OUT_EMERGE_LEAD, SEND_OUT_BALL_OPEN),
        Some(0x4C),
        "…one lead further on, which is what the ROM's frames read"
    );
    let (s, rise) = sendout_emergence(SEND_OUT_BALL_OPEN + 6, SEND_OUT_BALL_OPEN).unwrap();
    assert!((s - 148.0 / 256.0).abs() < 1e-6, "six frames in ({s})");
    assert!((rise - 9).abs() <= 1, "nine pixels up six frames in ({rise})");
    // Twelve frames of growth then full size; the climb lasts two longer.
    assert_eq!(sendout_emergence(SEND_OUT_RELEASE + 11, SEND_OUT_BALL_OPEN).unwrap().1, 2);
    assert_eq!(sendout_emergence(SEND_OUT_RELEASE + 13, SEND_OUT_BALL_OPEN), Some((1.0, 0)));
    assert_eq!(sendout_emergence(SEND_OUT_RELEASE + 40, SEND_OUT_BALL_OPEN), Some((1.0, 0)));
    assert_eq!(sendout_emerge_scale(SEND_OUT_RELEASE + 11, SEND_OUT_BALL_OPEN), Some(0x100));
}
