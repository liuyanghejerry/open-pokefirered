//! Faints regression tests.

use super::*;

#[test]
fn single_recoil_precedes_faint_specials_and_contact_in_real_turn() {
    let d=dex();let c=chart();
    for player in [true,false] {for sub in [true,false] {for hp in [1,100] {for move_name in ["TAKE_DOWN","DOUBLE_EDGE","STRUGGLE"] {
        let mut party=vec![Mon::new(&d,"SNORLAX",30,&[if player {move_name} else {"SPLASH"}]),Mon::new(&d,"SNORLAX",30,&["SPLASH"])];
        let foes=vec![Mon::new(&d,"PIDGEY",30,&[if player {"SPLASH"} else {move_name}]),Mon::new(&d,"PIDGEY",30,&["SPLASH"])];
        party[0].ability=None;
        let mut b=Battle::new_trainer(&d,party,foes,"TESTER".into(),5);b.ai_flags=0;
        b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
        let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=hp;actor.max_hp=160;
        let target=if player {&mut b.enemy} else {&mut b.player};target.hp=1;target.ability=Some("ROUGH_SKIN".into());
        if player {b.enemy_sub=u16::from(sub);b.enemy_grudge=true;b.enemy_destiny=true;} else {b.player_sub=u16::from(sub);b.player_grudge=true;b.player_destiny=true;}
        let steps=b.plan_turn(&d,&c,if player {move_name} else {"SPLASH"});
        let recoil=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("hit by recoil"))).unwrap();
        let actor_faint=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted!=player));
        assert_eq!(actor_faint.is_some(),hp==1 || !sub);
        if let Some(f)=actor_faint {assert!(recoil<f);}
        assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("rough skin"))));
        let target_faint=steps.iter().position(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player));
        assert_eq!(target_faint.is_some(),!sub);
        if let Some(f)=target_faint {assert!(actor_faint.unwrap()<f);}
        assert_eq!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("GRUDGE"))),!sub && hp>1 && move_name!="STRUGGLE");
        if sub && hp>1 {assert_eq!(if player {b.player.hp} else {b.enemy.hp},hp-1);}
        assert!(!steps.iter().any(|s|matches!(s,Step::End(_))));
    }}}}
}

#[test]
fn single_tryfaint_grudge_destiny_stack_guards_and_order() {
    let d=dex();let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",30,&["SCRATCH"])],"PIDGEY",30,5);
    for player in [true,false] {for grudge in [true,false] {for destiny in [true,false] {for alive in [true,false] {for struggle in [true,false] {for target_alive in [true,false] {
        b.player.hp=100;b.enemy.hp=100;b.player.moves=vec![("SCRATCH".into(),30)];b.enemy.moves=b.player.moves.clone();
        b.move_end_faints=[false;2];b.move_end_turn_stopped=false;
        b.enemy_grudge=player && grudge;b.player_grudge=!player && grudge;
        b.enemy_destiny=player && destiny;b.player_destiny=!player && destiny;
        if !alive {if player {b.player.hp=0;} else {b.enemy.hp=0;}}
        if !target_alive {if player {b.enemy.hp=0;} else {b.player.hp=0;}}
        let expected=b.rng.clone();let mut steps=vec![];
        assert_eq!(target_faint_before_contact(&mut b,player,if struggle {"STRUGGLE"} else {"SCRATCH"},false,&mut steps),!target_alive);
        let drain=!target_alive && alive && grudge && !struggle;let bond=!target_alive && alive && destiny;
        assert_eq!(if player {b.player.moves[0].1} else {b.enemy.moves[0].1},if drain {0} else {30});
        let mut tags=vec![];if drain {tags.push("grudge");}if bond {tags.extend(["bond","actor"]);}if !target_alive {tags.push("target");}
        let got:Vec<_>=steps.iter().map(|s|match s {
            Step::ShowText(t) if t.contains("GRUDGE")=>"grudge",Step::ShowText(_)=>"bond",
            Step::Faint {enemy_fainted} if *enemy_fainted==player=>"target",Step::Faint {..}=>"actor",_=>"unexpected"}).collect();
        assert_eq!(got,tags);assert_eq!(b.move_end_faints[usize::from(!player)],bond);
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}}}}
}

#[test]
fn single_move_end_faints_check_both_teams_and_available_backups() {
    let d=dex();let c=chart();
    for player in [true,false] {for actor_dies in [true,false] {for target_dies in [true,false] {
        for player_backup in [true,false] {for enemy_backup in [true,false] {
            let mut party=vec![Mon::new(&d,"SNORLAX",30,&[if player {"SCRATCH"} else {"SPLASH"}])];
            if player_backup {party.push(Mon::new(&d,"SNORLAX",30,&["SPLASH"]));}
            let mut foes=vec![Mon::new(&d,"PIDGEY",30,&[if player {"SPLASH"} else {"SCRATCH"}])];
            if enemy_backup {foes.push(Mon::new(&d,"PIDGEY",30,&["SPLASH"]));}
            let mut b=Battle::new_trainer(&d,party,foes,"TESTER".into(),5);b.ai_flags=0;
            b.player.ability=None;b.enemy.ability=None;b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
            b.player.speed=if player {250} else {1};b.enemy.speed=if player {1} else {250};
            let actor=if player {&mut b.player} else {&mut b.enemy};actor.hp=if actor_dies {1} else {100};actor.max_hp=160;
            let target=if player {&mut b.enemy} else {&mut b.player};target.hp=if target_dies {1} else {5000};target.max_hp=5000;target.ability=Some("ROUGH_SKIN".into());
            let steps=b.plan_turn(&d,&c,if player {"SCRATCH"} else {"SPLASH"});
            let p_down=if player {actor_dies} else {target_dies};let e_down=if player {target_dies} else {actor_dies};
            let p_alive=!p_down || player_backup;let e_alive=!e_down || enemy_backup;
            let result=if !p_alive {Some(if e_alive {BattleOutcome::Lost} else {BattleOutcome::Drew})} else if !e_alive {Some(BattleOutcome::Won)} else {None};
            let ends:Vec<_>=steps.iter().filter_map(|s|if let Step::End(o)=s {Some(*o)} else {None}).collect();
            assert_eq!(ends,result.into_iter().collect::<Vec<_>>(),"{player}/{actor_dies}/{target_dies}/{player_backup}/{enemy_backup}");
            assert_eq!(steps.iter().filter(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==!player)).count(),usize::from(actor_dies));
            if p_down && player_backup && e_alive {assert!(steps.iter().any(|s|matches!(s,Step::AutoSwitchBackup {..})));}
            if e_down && enemy_backup && p_alive {assert!(b.enemy.hp>0);}
            assert_eq!(b.move_end_faints,[false;2]);
            if actor_dies || target_dies {assert!(!steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,..} if *attacker_is_player!=player)));}
        }}
    }}}
}

/// GRUDGE (dying mon zeroes the killer's move PP) and DESTINY_BOND
/// (dying mon takes the attacker with it).
#[test]
fn grudge_and_destiny_bond() {
    let d = dex();
    let c = chart();
    // GRUDGE: enemy arms it, then the player's TACKLE kills it — the
    // player's TACKLE PP goes to 0.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE", "GRUDGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 10;
    b.enemy.max_hp = 500;
    b.enemy.speed = 200; // enemy arms GRUDGE before dying
    b.enemy.moves = vec![("GRUDGE".into(), 10)];
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The foe wants to bear a grudge!")), "grudge armed");
    assert_eq!(b.player.moves[0].1, 0, "killer move PP zeroed");
    // The line names the attacker whose PP drained and the move it lost
    // (`sText_PkmnLostPPGrudge`, src/battle_message.c:242).
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "SNORLAX's TACKLE lost all its PP due to the GRUDGE!")),
        "the attacker its own name"
    );
    // DESTINY_BOND: enemy arms it; the player's kill pulls the player
    // down too; a healthy backup wins against the exhausted wild side.
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.hp = 10;
    b.enemy.max_hp = 500;
    b.enemy.speed = 200; // enemy arms DESTINY_BOND before dying
    b.enemy.moves = vec![("DESTINY_BOND".into(), 5)];
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The foe is trying to take its attacker with it!")), "bond armed");
    assert_eq!(b.player.hp, 0, "attacker dragged down");
    assert!(!steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })),"no replacement after the wild side is exhausted");
    assert!(steps.iter().any(|s|matches!(s,Step::End(BattleOutcome::Won))));
    // The other direction: the dying *player* drains the foe's killing
    // move, and the line names that foe and its move.
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.player.hp = 1;
    b.player.speed = 1; // the foe's TACKLE lands the kill
    b.player_grudge = true;
    b.enemy.moves = vec![("TACKLE".into(), 35)];
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.enemy.moves[0].1, 0, "the foe's killer move drained");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "Wild PIDGEY's TACKLE lost all its PP due to the GRUDGE!")),
        "the foe is the one named"
    );
}

/// MEMENTO behind a doll: `trymemento` and `setatkhptozero` still run —
/// the user faints — but the two-stage drop is skipped
/// (`BattleScript_EffectMementoPrintNoEffect`, :2229-2232).
#[test]
fn memento_behind_a_doll_still_faints() {
    let d = dex();
    let c = chart();
    let board = |sub: u16| {
        let party = vec![
            Mon::new(&d, "SNORLAX", 30, &["MEMENTO"]),
            Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
        ];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player.speed = 200;
        b.player.hp = 400;
        b.player.max_hp = 400;
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b.enemy_sub = sub;
        b
    };
    let mut b = board(50);
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it had no effect!")),
        "the no-effect line"
    );
    assert_eq!(b.enemy_stages.attack, 0, "no drop through the doll");
    assert_eq!(b.enemy_stages.sp_atk, 0);
    assert_eq!(b.player.hp, 0, "the user still faints");
    assert!(
        steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })),
        "the backup takes over"
    );
    // Control: without the doll both stages fall two.
    let mut b = board(0);
    let steps = b.plan_turn(&d, &c, "MEMENTO");
    assert_eq!(b.enemy_stages.attack, -2, "control");
    assert_eq!(b.enemy_stages.sp_atk, -2);
    assert_eq!(b.player.hp, 0);
}

/// EXPLOSION: heavy damage and the user faints after the hit.
#[test]
fn explosion_faints_attacker() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "GRAVELER", 30, &["EXPLOSION"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    let steps = b.plan_turn(&d, &c, "EXPLOSION");
    let drop = steps.iter().position(|s| matches!(s, Step::ExplosionHpZero { is_player: true })).expect("user HP drop");
    let attack = steps.iter().position(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "EXPLOSION")).expect("attack step");
    assert!(drop < attack, "user HP drops before attack animation");
    assert!(steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted: false })), "attacker faints");
    assert_eq!(b.player.hp, 0, "attacker at 0");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "EXPLOSION" && *damage > 0)),
        "damage dealt"
    );
}
