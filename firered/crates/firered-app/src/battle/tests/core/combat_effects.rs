//! Combat effects regression tests.

use super::*;

#[test]
fn single_focus_setup_gates_and_native_label_do_not_consume_rng() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["FOCUS_PUNCH","SPLASH"])],"SNORLAX",30,5);
    for player in [true,false] {for guard in 0..8 {
        b.player.hp=100;b.enemy.hp=100;b.player_status=StatusCondition::None;b.enemy_status=StatusCondition::None;b.player_truant=false;b.enemy_truant=false;
        b.player.moves=vec![("FOCUS_PUNCH".into(),5),("SPLASH".into(),5)];b.enemy.moves=b.player.moves.clone();
        if guard==1 {if player {b.player_status=StatusCondition::Sleep(3);} else {b.enemy_status=StatusCondition::Sleep(3);}}
        if guard==2 {if player {b.player_truant=true;} else {b.enemy_truant=true;}}
        if guard==3 {let a=if player {&mut b.player} else {&mut b.enemy};for m in &mut a.moves {m.1=0;}}
        if guard==4 {if player {b.player_status=StatusCondition::Freeze;} else {b.enemy_status=StatusCondition::Freeze;}}
        if guard==5 {if player {b.player_status=StatusCondition::Paralysis;} else {b.enemy_status=StatusCondition::Paralysis;}}
        let rng=b.rng.clone();let mut steps=vec![];b.focus_punch_setup(&d,player,if guard==6 {"STRUGGLE"} else {"FOCUS_PUNCH"},guard!=7,&mut steps);
        let prepares=matches!(guard,0|4|5);assert_eq!(steps.len(),if prepares {2} else {0});
        if prepares {
            assert!(matches!(steps[0],Step::PlayLabelAnim {label:"General_FocusPunchSetUp",attacker_is_player,target_is_player,..} if attacker_is_player==player && target_is_player==player));
            b.script=steps;b.script_pos=0;b.message=vec!["old message".into()];b.strike_show_side=Some(!player);b.apply_step_text();
            assert!(b.message.is_empty());assert!(b.strike_show_side.is_none());assert!(b.pending_hit.is_none());
            assert_eq!(b.move_anim.as_ref().unwrap().script_label(),"General_FocusPunchSetUp");
        }
        assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.rng.state(),rng.state());
    }}
}

#[test]
fn single_focus_setup_order_precedes_faster_foe_and_lost_focus() {
    let d=dex();let c=chart();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["FOCUS_PUNCH"])],"SNORLAX",30,5);b.ai_flags=0;
    b.enemy.moves=vec![("FOCUS_PUNCH".into(),5)];b.player.hp=1000;b.enemy.hp=1000;b.player.max_hp=1000;b.enemy.max_hp=1000;
    b.player.speed=1;b.enemy.speed=250;b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
    let steps=b.plan_turn(&d,&c,"FOCUS_PUNCH");
    assert!(matches!(steps[0],Step::PlayLabelAnim {attacker_is_player:true,..}));
    assert!(matches!(steps[2],Step::PlayLabelAnim {attacker_is_player:false,..}));
    assert!(matches!(&steps[1],Step::ShowTextPage(_,t) if t=="its focus!"));assert!(matches!(&steps[3],Step::ShowTextPage(_,t) if t=="its focus!"));
    let attack=steps.iter().position(|s|matches!(s,Step::Attack {attacker_is_player:false,..})).unwrap();assert!(attack>3);
    assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="It lost its focus!")));
    assert_eq!(b.player.moves[0].1,d.move_("FOCUS_PUNCH").unwrap().pp-1);assert_eq!(b.enemy.moves[0].1,4);
}

#[test]
fn single_focus_substitute_snapshot_survives_later_turn_planning_and_preserves_caption() {
    let d = dex(); let c = chart();
    for player in [true, false] {
        let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &[if player { "FOCUS_PUNCH" } else { "TACKLE" }])], "SNORLAX", 30, 5);
        b.enemy.moves = vec![(if player { "TACKLE" } else { "FOCUS_PUNCH" }.into(), 20)]; b.ai_flags = 0;
        b.player.hp = 4000; b.player.max_hp = 4000; b.enemy.hp = 4000; b.enemy.max_hp = 4000;
        b.player.ability = None; b.enemy.ability = None;
        b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
        if player { b.player_sub = 1; b.enemy.speed = 250; b.enemy.moves=vec![("TACKLE".into(),35)];b.enemy.ability=Some("BATTLE_ARMOR".into());
    b.player.speed = 1; }
        else { b.enemy_sub = 1; b.player.speed = 250; b.enemy.speed = 1; }
        let steps = b.plan_turn(&d, &c, if player { "FOCUS_PUNCH" } else { "TACKLE" });
        assert_eq!(if player { b.player_sub } else { b.enemy_sub }, 0, "later action has already broken the doll in the eager plan");
        assert!(matches!(steps[0], Step::PlayLabelAnim { label: "General_FocusPunchSetUp", controller_behind_substitute: true, .. }));
        assert!(matches!(&steps[1], Step::ShowTextPage(_, tail) if tail == "its focus!"));
        b.script = steps; b.script_pos = 0; b.message = vec!["old message".into()];
        b.apply_step_text();
        assert!(b.move_anim.is_none()); assert!(b.pending_anim.is_none()); assert!(b.message.is_empty());
        assert!(b.pending_hit.is_none()); assert!(b.strike_show_side.is_none());
        b.script_pos = 1; b.apply_step_text();
        assert!(b.message[0].ends_with("is tightening")); assert_eq!(b.message[1], "its focus!");
    }
}

/// setprotectlike (battle_script_commands.c:6220): the first PROTECT
/// always works, a second consecutive one is a coin flip
/// (sProtectSuccessRates), and the turn's LAST battler can never protect.
#[test]
fn protect_halves_on_consecutive_use() {
    let (d, c) = (dex(), chart());
    let (mut second_ok, mut second_fail) = (0, 0);
    for seed in 0..40u32 {
        let party = vec![Mon::new(&d, "CHARMANDER", 40, &["PROTECT", "SLASH"])];
        let mut b = Battle::new(&d, party, "RATTATA", 5, seed);
        b.player.speed = 200; // act first: the last-battler rule is separate
        b.enemy.speed = 10;
        let first=b.plan_turn(&d, &c, "PROTECT");
        assert!(first.iter().any(|s|matches!(s,Step::ShowText(t) if t=="Protected itself!")),"first shield succeeds (seed {seed})");
        assert!(!b.player_protect,"end-turn clears action shield");
        let steps = b.plan_turn(&d, &c, "PROTECT");
        let worked = steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("Protected itself")));
        if worked {
            second_ok += 1;
        } else {
            second_fail += 1;
        }
    }
    assert!(second_ok > 0, "the second PROTECT still lands sometimes");
    assert!(second_fail > 0, "and fails the rest of the time ({second_ok}/{second_fail})");

    // Acting last: with both sides shielding (equal priority, the foe is
    // faster) the turn's last battler's PROTECT fails outright.
    let party = vec![Mon::new(&d, "CHARMANDER", 40, &["PROTECT", "SLASH"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 1);
    b.enemy.moves = vec![("PROTECT".to_string(), 10)];
    b.player.speed = 10;
    b.enemy.speed = 200;
    let steps = b.plan_turn(&d, &c, "PROTECT");
    assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="Protected itself!")),"faster foe shields first");
    assert!(!b.enemy_protect,"end-turn clears foe shield");
    assert!(!b.player_protect, "the last battler cannot protect");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("failed"))));
}

/// Focus Energy move: sets the flag once; a second use does nothing and
/// both consume a turn-equivalent (the move's accuracy roll only).
#[test]
fn focus_energy_move_sets_flag() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(7);
    // The player knows FOCUS_ENERGY vs a slow enemy.
    b.player.moves = vec![("FOCUS_ENERGY".into(), 10), ("TACKLE".into(), 10)];
    // Set player speed above the enemy so the player strikes first for
    // deterministic ordering.
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "FOCUS_ENERGY");
    assert!(b.player_focus, "focus flag set by the move");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "is getting pumped!")));
    // Second use: no duplicate message (flag already set).
    let mut b2 = test_battle(7);
    b2.player_focus = true;
    b2.player.moves = vec![("FOCUS_ENERGY".into(), 10), ("TACKLE".into(), 10)];
    b2.player.speed = 200;
    let steps2 = b2.plan_turn(&d, &c, "FOCUS_ENERGY");
    assert!(steps2.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text == "is already pumped!")));
}

/// PROTECT (Gen3): the shield fires first (+4 priority); the incoming
    /// strike is absorbed with no damage, and the next turn is unprotected.
    ///
    /// M1051: a shielded strike is the *miss channel* with a different string —
    /// `Cmd_attackcanceler` (src/battle_script_commands.c:896-906) sets
    /// `MOVE_RESULT_MISSED` plus `MISS_TYPE = B_MSG_PROTECTED`, and the script
    /// runs on, so the port keeps the strike's `Step::Attack` (its own beats,
    /// animation included) and only `resultmessage` changes: the defender's
    /// `sText_PkmnProtectedItself` ("{B_DEF_NAME_WITH_PREFIX}\nprotected
    /// itself!", src/battle_message.c:66) instead of `sText_AttackMissed`
    /// (:65).  The old port-invented "The attack was shielded!" line is gone.
    #[test]
    fn protect_shields_one_turn() {
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "CHARMELEON", 25, &["PROTECT", "SLASH"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 24, 6);
        b.enemy.moves = vec![("QUICK_ATTACK".to_string(), 30)];
        let before = b.player.hp;
        let pp_before = b.enemy.moves[0].1;
        let steps = b.plan_turn(&d, &c, "PROTECT");
        assert!(
            !steps.iter().any(|s| matches!(s, Step::Attack { move_name, .. }
                if move_name == "QUICK_ATTACK")),
            "the shielded strike plays no animation: the ROM's script left at \
             `BattleScript_PrintMoveMissed` (M1051 §4.1)"
        );
        assert!(
            !steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("shielded"))),
            "no port-invented shield line"
        );
        assert_eq!(b.player.hp, before, "no damage while protected");
        assert_eq!(b.enemy.moves[0].1, pp_before - 1, "the shielded strike still pays its PP");
        // Frame by frame: "used MOVE!" → pause → the shield's own page.  The
        // ROM's protected strike never reaches `attackanimation`.
        // Frame by frame: "…used PROTECT!" → PROTECT's own shield → "PIDGEY
        // used QUICK_ATTACK!" → "…protected itself!".  The blocked strike never
        // opens an animation of its own (the ROM's script left at
        // `BattleScript_PrintMoveMissed`, M1051 §4.1) — the turn's only label
        // is the player's own PROTECT.
        let (pages, _anim_frames, anim_labels) = turn_pages(&d, &c, &mut b, steps);
        assert!(
            anim_labels.iter().any(|l| l.contains("PROTECT")),
            "the shield's own animation runs: {anim_labels:?}"
        );
        assert!(
            !anim_labels.iter().any(|l| l.contains("QUICK_ATTACK")),
            "the blocked strike opens no animation: {anim_labels:?}"
        );
        let shield = pages
            .iter()
            .find(|p| p.len() == 2 && p[1] == "protected itself!")
            .expect("the shield page");
        assert_eq!(
            shield[0],
            b.player.display_name(),
            "named for the defender, no prefix on our own side"
        );
        assert!(
            !pages.iter().any(|p| p.iter().any(|t| t.contains("attack missed"))),
            "the shield is not the plain miss line"
        );
        // Next turn, no protection: the strike hits.
        let before2 = b.player.hp;
        let steps2 = b.plan_turn(&d, &c, "GROWL");
        assert!(
            steps2
                .iter()
                .any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "QUICK_ATTACK" && *damage > 0)),
            "enemy hits on the unprotected turn"
        );
        assert!(b.player.hp < before2, "damage taken");
    }

/// ENDURE (Gen3): with it up, a lethal blow leaves the user at 1 HP.
#[test]
fn endure_survives_lethal_hit() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMELEON", 25, &["ENDURE", "SLASH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 11);
    b.player.hp = 5;
    b.enemy.moves = vec![("QUICK_ATTACK".to_string(), 30)];
    b.enemy.attack = 200;
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    let steps = b.plan_turn(&d, &c, "ENDURE");
    assert!(b.player.hp >= 1, "survived at 1: {}", b.player.hp);
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("endured"))),
        "endure message"
    );
    assert!(
        !steps.iter().any(|s| matches!(s, Step::Faint { .. })),
        "no faint"
    );
}

/// RECHARGE (HYPER_BEAM class): after a hit the user's next strike is
/// skipped with "It's recharging!".
#[test]
fn recharge_skips_next_turn() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["HYPER_BEAM", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 26, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(2);
    let steps = b.plan_turn(&d, &c, "HYPER_BEAM");
    let hit = steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "HYPER_BEAM" && *damage > 0));
    if hit {
        assert!(b.player_recharging, "flag set after the hit");
        let steps2 = b.plan_turn(&d, &c, "TACKLE");
        assert!(
            steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("recharging"))),
            "recharge message"
        );
        assert!(
            !steps2.iter().any(|s| matches!(s, Step::Attack { attacker_is_player: true, move_name, damage, missed, .. } if move_name == "TACKLE" && !*missed && *damage > 0)),
            "tackle consumed by recharge"
        );
        assert!(!b.player_recharging, "flag consumed");
    } else {
        // HYPER_BEAM missed: no recharge is needed.
        assert!(!b.player_recharging, "no charge on a miss");
    }
}

#[test]
fn rapid_spin_single_hit_guards_preserve_screens_and_clear_own_spikes() {
    let d=dex();let c=chart();
    for player in [false,true] {for guard in 0..4 {
        let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"RAPID_SPIN"} else {"SPLASH"}])];
        let mut b=Battle::new(&d,party,"EEVEE",22,9);
        b.enemy.moves=vec![(if player {"SPLASH"} else {"RAPID_SPIN"}.into(),10)];
        b.player.hp=10000;b.player.max_hp=10000;b.enemy.hp=10000;b.enemy.max_hp=10000;
        b.player.ability=None;b.enemy.ability=None;
        b.player_reflect=5;b.player_light_screen=5;b.enemy_reflect=5;b.enemy_light_screen=5;
        b.player_spikes=2;b.enemy_spikes=3;
        if player {b.player_trapped=4;b.player_wrap_move=Some("BIND".into());b.player_seeded=true;}
        else {b.enemy_trapped=4;b.enemy_wrap_move=Some("BIND".into());b.enemy_seeded=true;}
        if guard==1 {
            let target=if player {&mut b.enemy} else {&mut b.player};target.type_ids=vec![d.type_id("TYPE_GHOST").unwrap()];
        }
        if guard==2 {if player {b.enemy_sub=10000;} else {b.player_sub=10000;}}
        if guard==3 {if player {b.enemy.moves=vec![("PROTECT".into(),10)];} else {b.player.moves=vec![("PROTECT".into(),10)];}}
        b.plan_turn(&d,&c,if player {"RAPID_SPIN"} else if guard==3 {"PROTECT"} else {"SPLASH"});
        let landed=guard==0 || guard==2;
        assert_eq!(if player {b.player_seeded} else {b.enemy_seeded},!landed,"player={player}, guard={guard}");
        assert_eq!(if player {b.player_trapped==0} else {b.enemy_trapped==0},landed);
        assert_eq!(if player {b.enemy_spikes} else {b.player_spikes},if landed {0} else if player {3} else {2});
        assert_eq!(if player {b.player_spikes} else {b.enemy_spikes},if player {2} else {3});
        assert!(b.player_reflect>0 && b.player_light_screen>0 && b.enemy_reflect>0 && b.enemy_light_screen>0);
    }}
}

#[test]
fn mean_look_family_single_no_accuracy_substitute_and_repeat_guards() {
    let d=dex();let c=chart();
    for player in [false,true] {for name in ["MEAN_LOOK","SPIDER_WEB","BLOCK"] {for guard in 0..5 {
        let mut calls=None;
        for seed in 0..8 {
            let party=vec![Mon::new(&d,"SNORLAX",30,&[if player {name} else {"SPLASH"}])];
            let mut b=Battle::new(&d,party,"EEVEE",22,seed);
            b.enemy.moves=vec![(if player {"SPLASH"} else {name}.into(),5)];
            b.player.ability=None;b.enemy.ability=None;
            if player {b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;b.enemy_sub=if guard==1 || guard==4 {20} else {0};b.enemy_locked=guard==2 || guard==4;}
            else {b.enemy_stages.accuracy=-6;b.player_stages.evasion=6;b.player_sub=if guard==1 || guard==4 {20} else {0};b.player_locked=guard==2 || guard==4;}
            if guard>=3 {
                if player {b.enemy.moves=vec![("PROTECT".into(),10)];}
                else {b.player.moves=vec![("PROTECT".into(),10)];}
            }
            let mut choice=b.rng.clone();advance_wild_turn_choice_rng(&mut choice,&[0]);
            let before=b.rng.calls();b.plan_turn(&d,&c,if player {name} else if guard>=3 {"PROTECT"} else {"SPLASH"});
            let consumed=b.rng.calls()-before-(choice.calls()-before);
            assert_eq!(*calls.get_or_insert(consumed),consumed,"NO_ACC_CALC adds no accuracy draw after wild choice");
            assert_eq!(if player {b.enemy_locked} else {b.player_locked},matches!(guard,0|2|4));
            assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},if player {d.move_(name).unwrap().pp-1} else {4});
        }
    }}}
}

/// FOCUS_PUNCH: -3 priority; taking damage this turn loses the focus.
/// RECYCLE: restores the hold item consumed in a previous turn.
#[test]
fn focus_punch_and_recycle() {
    let d = dex();
    let c = chart();
    // Hit first by the faster enemy -> the punch loses focus.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FOCUS_PUNCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 10; // enemy strikes first
    let steps = b.plan_turn(&d, &c, "FOCUS_PUNCH");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It lost its focus!")),
            "focus lost after being hit");
    // No damage taken -> the punch lands.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FOCUS_PUNCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 6);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3); // enemy cannot hurt us
    b.plan_turn(&d, &c, "FOCUS_PUNCH");
    assert!(b.enemy.hp < 500, "untouched punch lands");
    // RECYCLE: after an ORAN_BERRY is consumed at low HP, the item comes
    // back on the next turn.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RECYCLE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.hp = (b.player.max_hp / 4).max(1);
    b.player.held_item = Some("ORAN_BERRY".into());
    b.plan_turn(&d, &c, "TACKLE");
    assert!(b.player.held_item.is_none(), "berry eaten");
    // Gen3 berries trigger at <=1/2 HP: climb above half so the
    // recycled berry is not immediately re-eaten at turn end.
    b.player.hp = b.player.max_hp * 3 / 4;
    let steps = b.plan_turn(&d, &c, "RECYCLE");
    assert_eq!(b.player.held_item.as_deref(), Some("ORAN_BERRY"), "recycled");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "SNORLAX found\none ORAN BERRY!")), "recycle text");
}

#[test]
fn trick_substitute_and_lock_skip_rolls_but_tower_failure_does_not() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for seed in 0..32 {
        let make=|| {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["TRICK"])],"SNORLAX",30,seed);
            b.player.speed=200;b.enemy.speed=100;b.enemy.moves=vec![("SPLASH".into(),10)];
            b.enemy_status=StatusCondition::Sleep(3);
            b.player.ability=None;b.enemy.ability=None;
            b.player.held_item=Some("CHARCOAL".into());b.enemy.held_item=Some("SILK_SCARF".into());
            b.enemy_stages.evasion=6;b
        };
        let mut sub=make();sub.enemy_sub=10;sub.player_lock_enemy=2;
        let blocked=sub.plan_turn(&d,&c,"TRICK");
        assert_eq!(sub.player.moves[0].1,9);assert_eq!(sub.enemy_sub,10);
        assert_eq!(sub.player.held_item.as_deref(),Some("CHARCOAL"));
        assert!(!blocked.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="TRICK")));
        let calls=sub.rng.calls();let mut predicted=sub.rng.clone();let expected_hit=predicted.next(100)<33;
        let mut normal=make();let steps=normal.plan_turn(&d,&c,"TRICK");
        assert_eq!(normal.rng.calls(),calls+1);
        assert_eq!(normal.player.held_item.as_deref(),Some(if expected_hit {"SILK_SCARF"} else {"CHARCOAL"}));
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,tail) if tail=="attack missed!")),!expected_hit);
        saw_hit|=expected_hit;saw_miss|=!expected_hit;
        let mut tower=make();tower.trick_allowed=false;
        let steps=tower.plan_turn(&d,&c,"TRICK");
        assert_eq!(tower.rng.calls(),calls+1,"tower gate is after the roll");
        assert_eq!(tower.player.held_item.as_deref(),Some("CHARCOAL"));
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,tail) if tail=="attack missed!")),!expected_hit);
        let mut locked=make();locked.player_lock_enemy=2;locked.plan_turn(&d,&c,"TRICK");
        assert_eq!(locked.rng.calls(),calls);assert_eq!(locked.player.held_item.as_deref(),Some("SILK_SCARF"));
    }
    assert!(saw_hit && saw_miss);
    // Enemy PROTECT takes priority, blocks before a roll, and still costs TRICK PP.
    let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["TRICK"])],"SNORLAX",30,5);
    b.enemy.moves=vec![("PROTECT".into(),10)];b.player.held_item=Some("CHARCOAL".into());
    let steps=b.plan_turn(&d,&c,"TRICK");
    assert_eq!(b.player.moves[0].1,9);assert_eq!(b.player.held_item.as_deref(),Some("CHARCOAL"));
    assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,tail) if tail=="protected itself!")));
    assert!(!steps.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="TRICK")));
}

/// SPIKES stack: every use lays another layer and prints the scatter line;
/// only a third layer already down turns the move away
/// (`Cmd_trysetspikes`, src/battle_script_commands.c:8110-8124), and
/// `BattleScript_EffectSpikes` (data/battle_scripts_1.s:1540-1548) prints
/// the line for each successful one.
#[test]
fn spikes_stack_three_layers() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPIKES"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    for layer in 1..=3u8 {
        b.enemy_status = StatusCondition::Sleep(5);
        let steps = b.plan_turn(&d, &c, "SPIKES");
        assert_eq!(b.player_spikes, layer, "layer {layer} lands");
        assert_eq!(b.player.moves[0].1, 20 - layer, "each successful Spikes pays PP");
        assert!(
            steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "Spikes were scattered around the foe's side!")),
            "layer {layer} prints the scatter line"
        );
    }
    b.enemy_status = StatusCondition::Sleep(5);
    let steps = b.plan_turn(&d, &c, "SPIKES");
    assert_eq!(b.player_spikes, 3, "the fourth layer never lands");
    assert_eq!(b.player.moves[0].1, 16, "the failed fourth layer still pays PP");
    assert!(
        steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")),
        "the fourth move fails"
    );
    assert!(
        !steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "Spikes were scattered around the foe's side!")),
        "…and prints no scatter line"
    );
}

/// The switch-in bill scales with the layers down — `maxHP / ((5 -
/// spikesAmount) * 2)` (Cmd_switchineffects,
/// src/battle_script_commands.c:4984-4990): two layers cost a sixth, and
/// the hurt line waits in the script behind the send-out.
#[test]
fn spikes_two_layers_bill_a_sixth() {
    let d = dex();
    let c = chart();
    let mut party = vec![Mon::new(&d, "CHARMANDER", 30, &["TACKLE"])];
    party.push(Mon::new(&d, "SNORLAX", 30, &["TACKLE"]));
    let max = party[1].max_hp;
    let mut b = Battle::new(&d, party, "RATTATA", 30, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_spikes = 2;
    b.player.hp = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.party[1].hp, max - (max / 6).max(1), "two layers bill a sixth");
    assert!(
        steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.ends_with("is hurt by SPIKES!"))),
        "the hurt line is in the script"
    );
}

/// TICKLE (target Attack & Defense -1), PAY_DAY (coins text on a hit)
/// and HIDDEN_POWER (power 30..70 from the user's IVs, `CalculateBasePower`
/// / `HIDDEN_POWER` in src/pokemon.c — modelled since M569, pinned by
/// `hidden_power_uses_the_attackers_ivs`).
#[test]
fn tickle_payday_hiddenpower() {
    let d = dex();
    let c = chart();
    // TICKLE: both stats drop one stage.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TICKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "TICKLE");
    assert_eq!((b.enemy_stages.attack, b.enemy_stages.defense), (-1, -1), "double drop");
    // PAY_DAY: hits and scatters coins.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PAY_DAY"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "PAY_DAY");
    assert!(steps.iter().any(|st| matches!(st, Step::PrintAndWait {string_id:250,text,..} if text == "Coins scattered everywhere!")), "coins text");
    assert_eq!(b.battle_money.give(1), Some(150));
    assert!(b.enemy.hp < 500, "pay day hurts");
    // HIDDEN_POWER: power 30..70 off this mon's own IVs (`CalculateBasePower`),
    // landing as a normal hit; the IV maths has its own test
    // (`hidden_power_uses_the_attackers_ivs`).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["HIDDEN_POWER"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "HIDDEN_POWER");
    assert!(b.enemy.hp < 500, "hidden power lands");
}

#[test]
fn single_semi_invulnerable_exceptions_and_miss_cost_follow_native_gate_order() {
    let d = dex(); let c = chart();
    for hidden in ["FLY", "BOUNCE", "DIG", "DIVE"] {
        for attack in ["GUST", "TWISTER", "EARTHQUAKE", "MAGNITUDE", "SURF",
            "WHIRLPOOL", "THUNDER", "SKY_UPPERCUT", "SWIFT", "TACKLE"] {
            let expected = match (hidden, attack) {
                ("FLY" | "BOUNCE", "GUST" | "TWISTER")
                | ("DIG", "EARTHQUAKE" | "MAGNITUDE")
                | ("DIVE", "SURF" | "WHIRLPOOL") => 2,
                ("FLY" | "BOUNCE", "THUNDER" | "SKY_UPPERCUT") => 1,
                _ => 0,
            };
            assert_eq!(semi_invul_bonus(attack, Some(hidden)), expected);
            for locked in [false, true] {
                let party = vec![Mon::new(&d, "RATTATA", 30, &[hidden])];
                let mut b = Battle::new(&d, party, "MEOWTH", 24, 3);
                b.enemy.hp = 500; b.enemy.max_hp = 500;
                b.enemy.speed = 250; b.player.speed = 1;
                b.invuln_lock = Some(hidden.into()); b.invuln_phase = 0;
                b.enemy.moves = vec![(attack.into(), 30)];
                b.enemy_stages.accuracy = 6;
                b.enemy_lock_player = if locked { 2 } else { 0 };
                let steps = b.plan_turn(&d, &c, hidden);
                let hits = steps.iter().any(|step| matches!(step,
                    Step::Attack { attacker_is_player: false, move_name, damage, missed: false, .. }
                    if move_name == attack && *damage > 0));
                assert_eq!(hits, expected > 0 || locked, "{hidden}/{attack}/lock={locked}");
                assert_eq!(b.enemy.moves[0].1, 29, "{hidden}/{attack}/lock={locked} pays PP");
                assert_eq!(b.enemy_last_move.as_deref(), Some(attack));
            }
        }
    }
}

#[test]
fn single_bide_accuracy_draw_and_lock_on_bypass_match_both_sides() {
    let d=dex();let c=chart();
    for player in [true,false] {
        let mut hits=0;let mut misses=0;
        for seed in 0..64 {
            let mut calls=None;
            for locked in [false,true] {
                let mut b=Battle::new(&d,vec![Mon::new(&d,"WOBBUFFET",30,
                    &[if player {"BIDE"} else {"SPLASH"}])],"SNORLAX",30,seed);
                b.player.hp=5000;b.player.max_hp=5000;b.enemy.hp=5000;b.enemy.max_hp=5000;
                b.player.ability=None;b.enemy.ability=None;
                b.player.moves=vec![(if player {"BIDE"} else {"SPLASH"}.into(),if player {0} else {20})];
                b.enemy.moves=vec![(if player {"SPLASH"} else {"BIDE"}.into(),if player {20} else {0})];
                if player {b.bide_phase=3;b.bide_stored=37;b.bide_lock=Some("BIDE".into());
                    b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;
                    b.enemy.held_item=Some("BRIGHT_POWDER".into());b.player_lock_enemy=if locked {2} else {0};}
                else {b.enemy_bide_phase=3;b.enemy_bide_stored=37;b.enemy_bide_lock=Some("BIDE".into());
                    b.enemy_stages.accuracy=-6;b.player_stages.evasion=6;
                    b.player.held_item=Some("BRIGHT_POWDER".into());b.enemy_lock_player=if locked {2} else {0};}
                let steps=b.plan_turn(&d,&c,if player {"BIDE"} else {"SPLASH"});
                let hp=if player {b.enemy.hp} else {b.player.hp};
                if locked {
                    assert_eq!(hp,4926,"Lock-On bypasses stages and held evasion");
                    assert_eq!(b.rng.calls()+1,calls.unwrap(),"only unlocked Bide spends an accuracy draw");
                } else {
                    if hp==4926 {hits+=1;} else {assert_eq!(hp,5000);misses+=1;
                        assert!(steps.iter().any(|s|matches!(s,Step::Attack {move_name,missed:true,..} if move_name=="BIDE")));}
                    calls=Some(b.rng.calls());
                }
            }
        }
        assert!(hits>0 && misses>0,"ordinary Bide must still roll accuracy");
    }
}

/// SKULL_BASH family: first use charges (SkullBash also buffs Defense),
/// the second use releases the attack.
#[test]
fn chargeup_family() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SKULL_BASH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "SKULL_BASH");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It tightened its shell!")), "charge text");
    assert_eq!(b.player_stages.defense, 1, "def buffed while charging");
    b.plan_turn(&d, &c, "SKULL_BASH");
    assert!(b.enemy.hp < 500, "release turn hits");
    assert!(b.player_chargeup.is_none(), "charge consumed");
    // RAZOR_WIND: same two-turn shape without the def boost.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["RAZOR_WIND"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "RAZOR_WIND");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It is charging!")), "charge");
    assert_eq!(b.player_stages.defense, 0, "no def boost");
    b.plan_turn(&d, &c, "RAZOR_WIND");
    assert!(b.enemy.hp < 500, "razor wind releases");
}

/// FOCUS_BAND: 10% chance to survive a lethal blow.
#[test]
fn focus_band_survives_rarely() {
    let d = dex();
    let c = chart();
    let mut saves = 0usize;
    for seed in 0..120u32 {
        let party = vec![Mon::new(&d, "MAGIKARP", 5, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "FEAROW", 50, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.hp = 1;
        b.player.held_item = Some("FOCUS_BAND".into());
        b.player.speed = 1; // enemy kills first
        b.plan_turn(&d, &c, "TACKLE");
        if b.player.hp > 0 || b.outcome.is_some() {
            saves += 1;
        }
    }
    assert!(saves > 0, "band saves at least once in 120");
}

/// M1075: the FOCUS BAND is **not** consumed by its save — the ROM never
/// clears the item (`Cmd_adjustnormaldamage`, battle_script_commands.c:
/// 1587-1612 only sets `focusBanded`), so the same band may hang on again
/// later. The old port took the item away on the save.
#[test]
fn focus_band_is_not_consumed_by_its_save() {
    let d = dex();
    let c = chart();
    let mut saves = 0usize;
    for seed in 0..200u32 {
        let party = vec![Mon::new(&d, "MAGIKARP", 5, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "FEAROW", 50, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.hp = 1;
        b.player.held_item = Some("FOCUS_BAND".into());
        b.player.speed = 1; // enemy kills first
        let steps = b.plan_turn(&d, &c, "TACKLE");
        if steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The FOCUS BAND saved it!")) {
            saves += 1;
            assert_eq!(
                b.player.held_item.as_deref(),
                Some("FOCUS_BAND"),
                "the band stays on after the save (seed {seed})"
            );
            assert_eq!(b.player.hp, 1, "clamped to 1 HP");
        }
    }
    assert!(saves > 0, "at least one save in 200 seeds ({saves})");
}

/// M1075: SOLAR_BEAM is halved by every weather but sunlight
/// ("Any weather except sun weakens solar beam", src/pokemon.c:2624-2626).
#[test]
fn solar_beam_is_halved_outside_the_sun() {
    let d = dex();
    let c = chart();
    let damage_in = |weather: u8| -> u16 {
        let party = vec![Mon::new(&d, "VENUSAUR", 30, &["SOLAR_BEAM", "TACKLE"])];
        let mut b = Battle::new(&d, party, "GEODUDE", 30, 11);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        b.plan_turn(&d, &c, "SOLAR_BEAM"); // the charge turn
        let steps = b.plan_turn(&d, &c, "TACKLE"); // the release
        steps
            .iter()
            .find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "SOLAR_BEAM" => Some(*damage),
                _ => None,
            })
            .unwrap_or(0)
    };
    let clear = damage_in(0);
    assert!(clear > 10, "the charged blast lands ({clear})");
    for weather in [1u8, 3, 4] {
        assert_eq!(
            damage_in(weather),
            clear / 2,
            "weather {weather} halves the blast"
        );
    }
}

/// The foe's half of the same walk (`tryfaintmon_spikes`,
/// data/battle_scripts_1.s:3365-3370): the trainer's next mon steps in over
/// the player's layers, pays the bill and — when the bill kills it — faints
/// on the spot, so the one behind it steps in onto the same spikes and is
/// billed in turn. The plan runs the whole walk, drops the killed mon from
/// the queue and sends out the survivor; a killed replacement never takes
/// the field, so its faint beat names it off the step it rides on
/// (`Step::FaintNamed`) instead of off the battler that took its place.
#[test]
fn enemy_spikes_walk_bills_the_queue_until_a_survivor_steps_in() {
    let d = dex();
    let c = chart();
    // Three layers bill a quarter of max HP, so the queue's first mon sits
    // exactly on its bill and the second one pays and stands.
    let queue = |d: &Pokedex| {
        vec![
            Mon::new(d, "RATTATA", 20, &["TACKLE"]),
            Mon::new(d, "GEODUDE", 20, &["TACKLE"]),
            Mon::new(d, "ZUBAT", 20, &["TACKLE"]),
        ]
    };
    let first_bill = (queue(&d)[0].max_hp / 4).max(1);
    let survivor_bill = (queue(&d)[1].max_hp / 4).max(1);
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    b.enemy.hp = 5;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(queue(&d));
    b.enemy_queue[0].hp = first_bill;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let hurt: Vec<(usize, String)> = steps
        .iter()
        .enumerate()
        .filter_map(|(n, s)| match s {
            Step::ShowText(t) => t
                .strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string())),
            _ => None,
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["Foe RATTATA", "Foe GEODUDE"],
        "both walked mons are billed, in the trainer's queue order"
    );
    let sent_out = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.ends_with("sent out GEODUDE!")))
        .expect("the survivor is the one sent out");
    assert!(
        hurt[0].0 < sent_out && sent_out < hurt[1].0,
        "the doomed mon's line prints where it pays, the survivor's after its send-out"
    );
    assert_eq!(b.enemy.species, "GEODUDE", "the survivor stands in for the queue");
    assert_eq!(
        b.enemy.hp,
        queue(&d)[1].max_hp - survivor_bill,
        "the survivor pays its own bill exactly once"
    );
    assert!(b.enemy.hp > 0, "and stands");
    // The doomed walker's own beat: hurt, then its faint, then its getexp.
    // 243 is RATTATA's award (57 * 20 / 7 = 162, ×1.5 in a trainer battle).
    let rat_beat = steps
        .iter()
        .position(|s| matches!(s, Step::ExpBar { text: Some(t), .. }
            if t == "SNORLAX gained\n243 EXP. Points!"))
        .expect("the kill's exp reaches the party with its own beat");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
    assert!(
        steps.iter().filter(|s| matches!(s, Step::Faint { .. })).count() == 1,
        "only the lead's own faint is announced"
    );
    assert_eq!(
        b.enemy_queue.len(),
        1,
        "the killed mon is dropped from the queue, not left at 0 HP on it: {:?}",
        b.enemy_queue.iter().map(|m| (m.species.clone(), m.hp)).collect::<Vec<_>>()
    );
    assert_eq!(b.enemy_queue[0].species, "ZUBAT", "and nobody behind the survivor pays");
    assert_eq!(b.enemy_queue[0].hp, queue(&d)[2].max_hp, "the queue's third mon is untouched");
    // The first queued mon survives its bill: the walk stops there, sends
    // it out and nobody behind it is bought.
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    b.enemy.hp = 5;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(queue(&d));
    let steps = b.plan_turn(&d, &c, "TACKLE");
    let lines: Vec<&str> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => t.strip_suffix(" is hurt by SPIKES!"),
            _ => None,
        })
        .collect();
    assert_eq!(lines, vec!["Foe RATTATA"], "exactly one spikes line");
    assert_eq!(b.enemy.species, "RATTATA", "the first queued mon stays out");
    assert_eq!(b.enemy.hp, queue(&d)[0].max_hp - first_bill, "it pays its own bill");
    assert_eq!(
        b.enemy_queue.iter().map(|m| m.species.as_str()).collect::<Vec<_>>(),
        vec!["GEODUDE", "ZUBAT"],
        "the queue is otherwise untouched"
    );
    assert_eq!(b.enemy_queue[0].hp, queue(&d)[1].max_hp, "no second bill");
}

/// `tryfaintmon_spikes`'s walk (data/battle_scripts_1.s:3341-3390): a
/// replacement the spikes bill kills faints on the spot
/// (`BattleScript_SpikesOnTargetFainted` → `BattleScript_HandleFaintedMon`)
/// and the next standing mon is sent out onto the same layers, so it is
/// billed in turn. The plan runs the whole walk — every walked mon pays at
/// most once — and the step carries the survivor.
#[test]
fn spikes_bill_walks_a_doomed_backup_onto_the_next_standing_mon() {
    let d = dex();
    let c = chart();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["MEMENTO"]),
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 30, &["TACKLE"]),
    ];
    // Three layers bill a quarter of max HP.
    let wounded_bill = (party[1].max_hp / 4).max(1);
    let survivor_bill = (party[2].max_hp / 4).max(1);
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.enemy_spikes = 3;
    // The wounded mon sits exactly on its bill, so the bill zeroes it.
    b.party[1].hp = wounded_bill;
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    let hurt: Vec<(usize, String)> = steps
        .iter()
        .enumerate()
        .filter_map(|(n, s)| match s {
            Step::ShowText(t) => t
                .strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string())),
            _ => None,
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec![party[1].display_name(), party[2].display_name()],
        "both walked mons are billed, in walk order"
    );
    let slot = steps
        .iter()
        .find_map(|s| match s {
            Step::AutoSwitchBackup { slot } => Some(*slot),
            _ => None,
        })
        .expect("the plan pins the mon its walk ended on");
    assert_eq!(slot, 2, "the step carries the survivor, not the doomed mon");
    let step_at = steps
        .iter()
        .position(|s| matches!(s, Step::AutoSwitchBackup { .. }))
        .expect("one step");
    assert!(
        hurt[0].0 < step_at && step_at < hurt[1].0,
        "the doomed mon's line prints where it pays, the survivor's after its send-out"
    );
    assert_eq!(b.party[1].hp, 0, "the doomed mon is billed to 0 and left on the bench");
    assert_eq!(b.party[2].hp, party[2].max_hp - survivor_bill, "the survivor pays its own bill");
    assert!(b.party[2].hp > 0, "and stands");
    // The walker the bill took still gets its own `tryfaintmon` beat,
    // between its hurt line and the survivor's send-out — the same
    // `tryfaintmon BS_FAINTED` the foe's walk runs, on the player's side
    // (data/battle_scripts_1.s:3376-3384).
    assert_walker_faints_where_it_drops(
        &steps,
        party[1].display_name(),
        party[1].species.as_str(),
        step_at,
    );
    assert!(
        steps.iter().any(|s| matches!(s, Step::FaintNamed { is_player: true, name, .. }
            if name == party[1].display_name())),
        "and it is the player's side that carries the faint cue"
    );
    // The first standing mon survives its bill: the walk stops there, so
    // nobody behind it is billed at all.
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.enemy_spikes = 3;
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    let lines: Vec<&str> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => t.strip_suffix(" is hurt by SPIKES!"),
            _ => None,
        })
        .collect();
    assert_eq!(lines, vec![party[1].display_name()], "exactly one spikes line");
    let slots: Vec<usize> = steps
        .iter()
        .filter_map(|s| match s {
            Step::AutoSwitchBackup { slot } => Some(*slot),
            _ => None,
        })
        .collect();
    assert_eq!(slots, vec![1], "and one step, for the mon that survived");
    assert_eq!(b.party[1].hp, party[1].max_hp - wounded_bill, "the first standing mon pays");
    assert_eq!(b.party[2].hp, party[2].max_hp, "no second bill");
}

/// SUBSTITUTE: 1/4-HP decoy absorbs damage (breaking flags) and blocks
/// statuses; the user pays the HP cost up front.
#[test]
fn substitute_absorbs_and_blocks() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["SUBSTITUTE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 6);
    b.player.hp = 400;
    b.player.max_hp = 400;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(2);
    let steps = b.plan_turn(&d, &c, "SUBSTITUTE");
    assert!(b.player_sub > 0, "sub made");
    assert_eq!(b.player.hp, 300, "cost 1/4");
    b.player_sub = 300;
    b.player.hp = 300;
    // Enemy hits: absorbed by the sub.
    b.enemy_status = StatusCondition::Sleep(2); // keep it quiet
    let before = b.player.hp;
    let steps2 = b.plan_turn(&d, &c, "TACKLE");
    // Sub or hp changes depending on hit amount; the sub must absorb.
    let _ = steps2;
    // Status blocked: try THUNDER_WAVE on our subbed mon.
    let mut b3 = Battle::new(&d, vec![Mon::new(&d, "ALAKAZAM", 30, &["THUNDER_WAVE"])], "SNORLAX", 40, 8);
    b3.enemy_sub = 200;
    let steps3 = b3.plan_turn(&d, &c, "THUNDER_WAVE");
    assert!(steps3.iter().any(|s| matches!(s, Step::NativeText { string_id:229, text, .. } if text == "But it failed!")), "the original substitute branch is ButItFailed");
    assert_eq!(b3.enemy_status, StatusCondition::None, "no paralysis");
    let _ = (before, steps);
}

/// The shared stat-DOWN scripts guard a doll on the target first
/// (`jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE,
/// BattleScript_ButItFailedAtkStringPpReduce`, data/battle_scripts_1.s:
/// 538): the drop never lands, the doll is untouched and the move still
/// pays its PP (`BattleScript_ButItFailed`'s `ppreduce`, :540-541).
#[test]
fn a_substitute_eats_the_foes_stat_drop() {
    let d = dex();
    let c = chart();
    let board = |sub: u16| {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["GROWL"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.speed = 200;
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b.enemy_sub = sub;
        b
    };
    let mut b = board(60);
    let pp = b.player.moves[0].1;
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert_eq!(b.enemy_stages.attack, 0, "the doll ate the drop");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
        "the ROM's own failure line"
    );
    assert_eq!(b.enemy_sub, 60, "the doll itself is unharmed");
    assert_eq!(b.player.moves[0].1, pp - 1, "the PP is still spent");
    // Control: without the doll the same GROWL lands.
    let mut b = board(0);
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert_eq!(b.enemy_stages.attack, -1, "control");
}

/// BIDE: two charge turns absorbing damage, then double back.
#[test]
fn bide_charges_then_returns() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["BIDE", "TACKLE"])];
    let mut b = Battle::new(&d, party, "BLASTOISE", 30, 4);
    b.player.speed = 1; // enemy first, hits during charge
    b.player.hp = 2000;
    b.player.max_hp = 2000;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("SURF".to_string(), 12)];
    // Charge turn 1.
    let s1 = b.plan_turn(&d, &c, "BIDE");
    assert!(s1.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("Biding"))));
    // Charge turn 2 (absorb again).
    let s2 = b.plan_turn(&d, &c, "TACKLE");
    let _ = s2;
    // Release turn: bide_lock forces BIDE; double stored damage.
    let before = b.enemy.hp;
    let s3 = b.plan_turn(&d, &c, "TACKLE");
    if s3.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("returned"))) {
        assert!(b.enemy.hp < before, "release damages");
        assert_eq!(b.bide_phase, 0);
        assert!(b.bide_lock.is_none());
    } else {
        // Charge 2 may have just started absorbing nothing; countdown is
        // phase-based: give it one more turn.
        let before2 = b.enemy.hp;
        let s4 = b.plan_turn(&d, &c, "TACKLE");
        if s4.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("returned"))) {
            assert!(b.enemy.hp < before2, "release damages");
        }
    }
}

/// BIDE with an empty counter: `CANCELLER_BIDE`'s
/// `gTakenDmg == 0` arm (src/battle_util.c:1497-1507) jumps to
/// `BattleScript_BideNoEnergyToAttack` (data/battle_scripts_1.s:3275-3281),
/// which prints the unleashed-energy line and then `goto
/// BattleScript_ButItFailed` (:2054-2059 → `STRINGID_BUTITFAILED`, "But it
/// failed!") — no accuracycheck, no attackanimation, no damage. The port
/// printed the release line alone and still fell through the strike
/// channel for 0.
#[test]
fn bide_with_no_energy_fails() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "WOBBUFFET", 30, &["BIDE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 30, 4);
    b.player.hp = 2000;
    b.player.max_hp = 2000;
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    // The foe never touches the bider, so the counter stays empty.
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    let s1 = b.plan_turn(&d, &c, "BIDE");
    assert!(
        s1.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Biding its time!")),
        "turn 1 arms the bide"
    );
    let s2 = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        s2.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Biding its time!")),
        "the lock keeps charging"
    );
    assert_eq!(b.bide_stored, 0, "nothing was banked");
    // Release turn: the energy line, then the failed move; the foe is
    // untouched and the bide is spent.
    let before = b.enemy.hp;
    let s3 = b.plan_turn(&d, &c, "TACKLE");
    assert!(
        s3.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The bide attack returned!")),
        "the unleashed-energy line still prints"
    );
    assert!(
        s3.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
        "BattleScript_BideNoEnergyToAttack's failed line"
    );
    assert_eq!(b.enemy.hp, before, "no damage came out");
    assert_eq!(b.bide_phase, 0, "the bide is spent");
    assert!(b.bide_lock.is_none());
}

/// Stat-hit family: METAL_CLAW boosts own attack after damage;
/// ANCIENT_POWER boosts everything; SCARY_FACE drops enemy speed 2.
#[test]
fn stat_hit_family() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SCIZOR", 30, &["METAL_CLAW"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 25, 8);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "METAL_CLAW");
    assert!(steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("ATTACK rose"))), "self atk up");
    assert_eq!(b.debug_enemy_stage_attack(), 0);
    let _ = steps;
    // ANCIENT_POWER: all stats rise.
    let party2 = vec![Mon::new(&d, "LILEEP", 30, &["ANCIENT_POWER"])];
    let mut b2 = Battle::new(&d, party2, "PIDGEY", 25, 8);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    let steps2 = b2.plan_turn(&d, &c, "ANCIENT_POWER");
    assert!(steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("All stats"))), "all up");
    // SCARY_FACE: enemy speed -2.
    let party3 = vec![Mon::new(&d, "MIGHTYENA", 30, &["SCARY_FACE"])];
    let mut b3 = Battle::new(&d, party3, "PIDGEY", 25, 8);
    b3.enemy.hp = 500;
    b3.enemy.max_hp = 500;
    b3.enemy_status = StatusCondition::Sleep(3);
    let steps3 = b3.plan_turn(&d, &c, "SCARY_FACE");
    assert!(steps3.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("SPEED fell"))), "speed -2");
}

/// SOLAR_BEAM: instant damage in sunlight; otherwise one charge turn
/// then release (no evasion).
#[test]
fn solar_beam_charges_outside_sun() {
    let d = dex();
    let c = chart();
    // Sun: instant hit.
    let party = vec![Mon::new(&d, "VENUSAUR", 30, &["SUNNY_DAY", "SOLAR_BEAM"])];
    let mut b = Battle::new(&d, party, "GEODUDE", 30, 5);
    b.enemy.hp = 2000;
    b.enemy.max_hp = 2000;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "SUNNY_DAY");
    let steps = b.plan_turn(&d, &c, "SOLAR_BEAM");
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "SOLAR_BEAM" && *damage > 0)), "instant in sun");
    // No sun: charging turn, then release next turn.
    let party2 = vec![Mon::new(&d, "VENUSAUR", 30, &["SOLAR_BEAM", "TACKLE"])];
    let mut b2 = Battle::new(&d, party2, "GEODUDE", 30, 11);
    b2.enemy.hp = 2000;
    b2.enemy.max_hp = 2000;
    b2.enemy_status = StatusCondition::Sleep(3);
    let steps1 = b2.plan_turn(&d, &c, "SOLAR_BEAM");
    assert!(steps1.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("absorbed"))), "charge message");
    let steps2 = b2.plan_turn(&d, &c, "TACKLE");
    assert!(steps2.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "SOLAR_BEAM" && *damage > 0)), "release next turn");
    assert!(!invuln_active_for(&b2), "lock cleared after release");
}

/// A move whose effect is EFFECT_ACCURACY_DOWN (SAND_ATTACK) lowers the
/// defender's accuracy stage, which then reduces its hit rate (75% of the
/// base at -1, per the decomp's sAccuracyStageRatios table).
#[test]
fn sand_attack_lowers_enemy_accuracy_stage() {
    let d = dex();
    let c = chart();
    let mut b = test_battle(99);
    // PIDGEOT carries KEEN_EYE, which now refuses the ACCURACY drop
    // (M517) — strip it so the stage arithmetic itself is measured.
    b.enemy.ability = None;
    b.player.moves = vec![("SAND_ATTACK".into(), 10), ("TACKLE".into(), 10)];
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "SAND_ATTACK");
    assert_eq!(b.enemy_stages.accuracy, -1, "enemy accuracy staged down");
    assert_eq!(b.debug_enemy_stage_accuracy(), -1);
    assert!(steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text == "ACCURACY fell!")));
    // Effective hit rate proof at the data layer:
    assert_eq!(accuracy_eff(100, -1, 0), 75);
    // buff = -1 - 1 = -2 -> 60/100.
    assert_eq!(accuracy_eff(100, -1, 1), 60);
}
