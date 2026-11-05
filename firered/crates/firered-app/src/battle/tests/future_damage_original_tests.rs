use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;b.grants_exp=false;
    b.player.max_hp=180;b.enemy.max_hp=180;b.player.hp=180;b.enemy.hp=180;
    b.bide_phase=1;b.enemy_bide_phase=1;b.bide_stored=23;b.enemy_bide_stored=23;b
}
#[test]
fn original_future_datahp_clamps_substitute_and_skips_bide_for_both_sides() {
    let d=Pokedex::load();let rows:Vec<Vec<u16>>=include_str!("../../../tests/fixtures/future_damage_original.csv").lines().skip(1).map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();assert_eq!(rows.len(),100);
    for player in [false,true] {for v in &rows {
        let mut b=board(&d);
        if player {b.player.hp=v[0];b.party[0].hp=v[0];b.player_sub=v[1];}else {b.enemy.hp=v[0];b.enemy_sub=v[1];}
        let mut steps=Vec::new();b.apply_future_attack_damage(&d,player,v[2],&mut steps);
        assert_eq!(if player {b.player.hp}else {b.enemy.hp},v[3],"body: {v:?}");
        assert_eq!(if player {b.player_sub}else {b.enemy_sub},v[4],"doll: {v:?}");
        assert_eq!(if player {b.bide_stored}else {b.enemy_bide_stored},u32::from(v[5]),"SKIP_DMG_TRACK: {v:?}");
        assert_eq!(steps.iter().filter(|s|matches!(s,Step::PlayLabelAnim {label:"General_SubstituteFade",..})).count(),usize::from(v[8]));
        let faint=steps.iter().any(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==!player));
        assert_eq!(faint,v[3]==0,"only body exhaustion faints: {v:?}");
        if player {assert_eq!(b.party[0].hp,v[3]);}
        if v[8]!=0 {assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,t) if t=="SUBSTITUTE faded!")));}
    }}
}
#[test]
fn live_future_damage_waits_for_landing_movie_and_never_spills_doll_damage() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {for sub in [0,1,7,20] {
        let mut b=board(&d);
        if player {b.player_sub=sub;b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;}
        else {b.enemy_sub=sub;b.player_stages.accuracy=6;b.enemy_stages.evasion=-6;}
        b.future_shot=Some(FutureShot {attacker_is_player:!player,turns:1,damage:9,move_name:name.into()});
        b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        let mut movie_seen=false;let mut doll_page_seen=false;let mut fade_seen=false;
        for _ in 0..2400 {
            let mut input=InputState::new();input.press(GbButton::A);b.update(&d,&c,&input);
            if b.move_anim.as_ref().is_some_and(|a|a.script_label()==if name=="FUTURE_SIGHT" {"General_FutureSightHit"}else {"General_DoomDesireHit"}) {
                movie_seen=true;
                assert_eq!(if player {b.player.hp}else {b.enemy.hp},180,"old model HP during landing animation");
                assert_eq!(if player {b.player_sub}else {b.enemy_sub},sub,"doll write belongs after movie");
            }
            doll_page_seen |= b.message.first().is_some_and(|s|s=="The SUBSTITUTE took damage");
            fade_seen |= b.move_anim.as_ref().is_some_and(|a|a.script_label()=="General_SubstituteFade");
            assert_eq!((b.bide_stored,b.enemy_bide_stored),(23,23));
            if matches!(b.phase,BattlePhase::Menu) {break;}
        }
        assert!(movie_seen);assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!(doll_page_seen,sub>0);
        let hp=if player {b.player.hp}else {b.enemy.hp};let left=if player {b.player_sub}else {b.enemy_sub};
        if sub>0 {assert_eq!(hp,180);assert!(left<=sub.saturating_sub(7) && left>=sub.saturating_sub(9));assert_eq!(fade_seen,left==0);}
        else {assert!((171..=173).contains(&hp));assert!(!fade_seen);}
        assert!(!b.script.iter().any(|s|matches!(s,Step::Faint {..})));assert!(b.future_shot.is_none());
    }}}
}
#[test]
fn missed_future_attack_does_not_change_body_doll_or_bide() {
    let d=Pokedex::load();
    let mut misses=0;
    for seed in 1..=100 {
        let mut b=board(&d);b.rng=EncounterRng::new(seed);b.enemy_sub=7;b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;
        b.future_shot=Some(FutureShot {attacker_is_player:true,turns:1,damage:9,move_name:"DOOM_DESIRE".into()});
        let mut steps=Vec::new();b.ent_future_attack(&d,&mut steps);
        if steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,t) if t=="attack missed!")) {
            misses+=1;assert_eq!((b.enemy.hp,b.enemy_sub,b.enemy_bide_stored),(180,7,23));
            assert!(!steps.iter().any(|s|matches!(s,Step::PlayLabelAnim {..}|Step::ApplySingleFutureDamage {..})));
        }
    }
    assert!(misses>0);
}
