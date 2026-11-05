use super::*;
#[test]
fn wrap_counter_damage_release_and_move_id_match_original_table() {
    let d=Pokedex::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"DRATINI",7,&["WRAP"])],"PIDGEY",3,7);
    for line in include_str!("../../../tests/fixtures/wrap_table_original.csv").lines().skip(1) {
        let v:Vec<u16>=line.split(',').map(|s|s.parse().unwrap()).collect();let name=d.move_by_id(u32::from(v[3])).unwrap().name.clone();
        for player in [true,false] {
            b.player.hp=v[1];b.player.max_hp=v[0];b.enemy.hp=v[1];b.enemy.max_hp=v[0];b.player_trapped=v[2] as u8;b.enemy_trapped=v[2] as u8;b.player_wrap_move=Some(name.clone());b.enemy_wrap_move=Some(name.clone());b.player_sub=31;b.enemy_sub=29;b.bide_phase=1;b.enemy_bide_phase=1;b.bide_stored=23;b.enemy_bide_stored=19;
            let rng=(b.rng.state(),b.rng.calls());let mut steps=Vec::new();b.ent_wrap(player,&mut steps);
            assert_eq!(if player {b.player_trapped}else {b.enemy_trapped},v[5] as u8);
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},v[1].saturating_sub(v[4]));
            let dispatch=if steps.iter().any(|s|matches!(s,Step::Chip {..})) {1}else if steps.iter().any(|s|matches!(s,Step::ShowText(_))) {2}else {0};assert_eq!(dispatch,v[6]);
            if v[6]==1 {assert_eq!(v[7],v[3]);}if v[6]==2 {assert_eq!(if player {b.player_wrap_move.as_ref()}else {b.enemy_wrap_move.as_ref()},None);}
            assert_eq!((b.player_sub,b.enemy_sub,b.bide_stored,b.enemy_bide_stored),(31,29,23,19));assert_eq!((b.rng.state(),b.rng.calls()),rng);
        }
    }
}
