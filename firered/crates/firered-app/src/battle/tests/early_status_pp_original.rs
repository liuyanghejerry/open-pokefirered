// Retain the Root six immutable diagnostics exactly, adding new source cases.
use super::*;
#[path = "early_status_pp_original/tests.rs"]
mod immutable_root_six;
fn pp_board(name:&str)->Battle {
    let d=Pokedex::shared();let mut b=Battle::new(d,vec![Mon::new(d,"SMEARGLE",50,&[name])],"SMEARGLE",50,23);
    b.player.ability=None;b.enemy.ability=None;b.enemy.moves=Mon::new(d,"SMEARGLE",50,&[name]).moves;b
}
fn execute(b:&mut Battle,player:bool,name:&str,rebound:bool)->Vec<Step> {
    let mut steps=Vec::new();strike_inner(b,Pokedex::shared(),&TypeChart::load(),&mut steps,player,name.into(),rebound);steps
}
#[test]
fn early_status_self_targets_do_not_bill_foe_pressure_and_perish_has_its_separate_bill() {
    for name in ["WISH","INGRAIN","PERISH_SONG"] {for player in [true,false] {
        for own_pressure in [false,true] {for other_pressure in [false,true] {
            let mut b=pp_board(name);
            b.player.ability=if if player{own_pressure}else{other_pressure}{Some("PRESSURE".into())}else{None};
            b.enemy.ability=if if player{other_pressure}else{own_pressure}{Some("PRESSURE".into())}else{None};
            let before=if player{b.player.moves[0].1}else{b.enemy.moves[0].1};
            let _=execute(&mut b,player,name,false);
            let cost=1+u8::from(name=="PERISH_SONG"&&other_pressure);
            assert_eq!(if player{b.player.moves[0].1}else{b.enemy.moves[0].1},before-cost,"source self target + Perish independent Pressure: {name}/{player}/{own_pressure}/{other_pressure}");
            if player{assert_eq!(b.party[0].moves[0].1,before-cost,"permanent PP controller writes the actual result byte");}
        }}
    }}
}
#[test]
fn early_status_failed_effect_still_pays_and_perish_pressure_ignores_the_failure() {
    for name in ["WISH","INGRAIN","PERISH_SONG"] {for player in [true,false] {
        let mut b=pp_board(name);if player{b.enemy.ability=Some("PRESSURE".into());}else{b.player.ability=Some("PRESSURE".into());}
        match name {"WISH"=>{if player{b.player_wish=2;}else{b.enemy_wish=2;}},
            "INGRAIN"=>{if player{b.player_ingrain=true;}else{b.enemy_ingrain=true;}},
            _=>{b.player_perish=4;b.enemy_perish=4;}}
        let before=if player{b.player.moves[0].1}else{b.enemy.moves[0].1};
        let steps=execute(&mut b,player,name,false);
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(text)if text=="But it failed!")));
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack{..}|Step::MultiAttack{..})),"native failure is before attackanimation");
        assert_eq!(if player{b.player.moves[0].1}else{b.enemy.moves[0].1},before-if name=="PERISH_SONG"{2}else{1});
    }}
}
#[test]
fn early_status_no_pp_and_mobility_cancel_leave_pp_and_effect_untouched() {
    for name in ["WISH","INGRAIN","PERISH_SONG"] {for player in [true,false] {for asleep in [false,true] {
        let mut b=pp_board(name);
        if player{b.player.moves[0].1=if asleep{5}else{0};b.party[0].moves=b.player.moves.clone();if asleep{b.player_status=StatusCondition::Sleep(5);}}
        else{b.enemy.moves[0].1=if asleep{5}else{0};if asleep{b.enemy_status=StatusCondition::Sleep(5);}}
        let before=if player{b.player.moves.clone()}else{b.enemy.moves.clone()};
        let _=execute(&mut b,player,name,false);
        assert_eq!(if player{&b.player.moves}else{&b.enemy.moves},&before);
        assert_eq!((b.player_wish,b.enemy_wish,b.player_ingrain,b.enemy_ingrain,b.player_perish,b.enemy_perish),(0,0,false,false,0,0));
    }}}
}
#[test]
fn early_status_transform_and_mimic_temporary_pp_never_overwrite_saved_owner() {
    for name in ["WISH","INGRAIN","PERISH_SONG"] {for transformed in [false,true] {
        let mut b=pp_board(name);
        if transformed{b.player_transformed=true;}
        else{b.party[0].moves=vec![("MIMIC".into(),8)];}
        let saved=b.party[0].clone();let before=b.player.moves[0].1;
        let _=execute(&mut b,true,name,false);
        assert_eq!(b.player.moves[0].1,before-1);assert_eq!(b.party[0],saved,"temporary native PP must not replace original party metadata");
    }}
}
#[test]
fn early_status_actual_snatch_replay_pays_original_ingrain_once_and_not_thief() {
    let mut b=pp_board("INGRAIN");b.enemy_snatch=true;b.enemy.ability=Some("PRESSURE".into());
    let original=b.player.moves[0].1;let thief=b.enemy.moves[0].1;
    let _=execute(&mut b,true,"INGRAIN",false);
    assert_eq!(b.player.moves[0].1,original-1,"self-target Ingrain is not a selected foe Pressure bill");
    assert_eq!(b.enemy.moves[0].1,thief,"actual Snatch replay carries NO_PPDEDUCT");
    assert!(!b.player_ingrain&&b.enemy_ingrain);
}
#[test]
fn early_status_perish_effect_pressure_is_independent_of_suppressed_base_command() {
    // Controlled source effect entry with NO_PPDEDUCT represented by the
    // existing replay channel. This is NOT proof of SleepTalk dispatch, whose
    // late move selection remains an explicit separate product gap.
    let mut b=pp_board("PERISH_SONG");b.enemy.ability=Some("PRESSURE".into());
    let before=b.player.moves[0].1;let _=execute(&mut b,true,"PERISH_SONG",true);
    assert_eq!(b.player.moves[0].1,before-1,"original PressurePPLoseOnUsingPerishSong ignores base NO_PP");
    assert_eq!((b.player_perish,b.enemy_perish),(4,4));
}
