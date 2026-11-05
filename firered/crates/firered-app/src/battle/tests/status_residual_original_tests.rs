use super::*;
#[test]
fn status_residual_matches_original_c_integer_order_and_counter_cap() {
    let d=Pokedex::load();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",5,7);
    for row in include_str!("../../../tests/fixtures/status_residual_original.csv").lines().skip(1) {
        let v:Vec<u16>=row.split(',').map(|s|s.parse().unwrap()).collect();
        let status=if v[0]==2 {StatusCondition::Burn}else {StatusCondition::Poison};
        // Rust stores the next multiplier, ROM the completed turn count.
        let next=if v[0]==1 {(v[3]+1).min(15) as u8}else {0};
        for player in [true,false] {
            b.player.hp=v[2];b.player.max_hp=v[1];b.enemy.hp=v[2];b.enemy.max_hp=v[1];
            b.player_status=status;b.enemy_status=status;
            b.player_toxic_turns=next;b.enemy_toxic_turns=next;
            b.player_sub=31;b.enemy_sub=29;b.bide_stored=23;b.enemy_bide_stored=19;
            let rng=(b.rng.state(),b.rng.calls());
            let mut steps=Vec::new();b.ent_poison_burn(player,&mut steps);
            let actual=steps.iter().find_map(|s|if let Step::Residual {damage,..}=s {Some(*damage)}else {None}).unwrap_or(0);
            assert_eq!(actual,v[4],"{player}/{row}");
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},v[2].saturating_sub(v[4]),"{player}/{row}");
            let counter=if v[0]==1 {(v[5]+1).min(15) as u8}else {0};
            assert_eq!(if player {b.player_toxic_turns}else {b.enemy_toxic_turns},counter,"{player}/{row}");
            assert_eq!(steps.iter().any(|s|matches!(s,Step::Faint {..})),v[2]>0 && v[4]>=v[2]);
            assert_eq!((b.player_sub,b.enemy_sub,b.bide_stored,b.enemy_bide_stored),(31,29,23,19));
            assert_eq!((b.rng.state(),b.rng.calls()),rng);
        }
    }
}
#[test]
fn status_residual_caption_matches_original_strings_without_debug_damage() {
    let d=Pokedex::load();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",5,7);
    for player in [true,false] {for status in [StatusCondition::Poison,StatusCondition::Burn] {
        let name=if player {b.player.display_name().to_string()}else {b.foe_name()};
        b.script=vec![Step::Residual {is_player:player,damage:22,status}];b.script_pos=0;
        b.apply_step_text();
        assert_eq!(b.message,vec![format!("{name} is hurt"),if status==StatusCondition::Poison {"by poison!".into()}else {"by its burn!".into()}]);
    }}
}
