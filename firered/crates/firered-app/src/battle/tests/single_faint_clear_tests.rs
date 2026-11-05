use super::*;

fn finish_animation(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    let input = InputState::new();
    for _ in 0..200 {
        if b.single_faint.as_ref().unwrap().phase == 2 { return; }
        b.update(d, c, &input);
    }
    panic!("faint animation did not return");
}

#[test]
fn single_faint_clear_controller_matches_original_relations_and_preserves_field() {
    let d = Pokedex::load(); let c = TypeChart::load(); let input = InputState::new();
    let rows = include_str!("../../../tests/fixtures/faint_clear_original.csv");
    for line in rows.lines().skip(1) {
        let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let player = r[0] == 0; let mask = r[1];
        let mut b = Battle::new(&d, vec![Mon::new(&d,"CHARMANDER",40,&["SCRATCH"])],"PIDGEY",40,3);
        b.player_status=StatusCondition::Poison; b.enemy_status=StatusCondition::Poison;
        b.player.status=Some(StatusCondition::Poison); b.enemy.status=Some(StatusCondition::Poison);
        b.party[0].status=Some(StatusCondition::Poison);
        b.player_stages.attack=6; b.enemy_stages.attack=6;
        b.player_encore=Some(("SCRATCH".into(),3)); b.enemy_encore=Some(("TACKLE".into(),3));
        b.player_disabled=Some(("SCRATCH".into(),3)); b.enemy_disabled=Some(("TACKLE".into(),3));
        b.player_nightmare=true; b.enemy_nightmare=true; b.player_focus=true; b.enemy_focus=true;
        b.player_sub=20; b.enemy_sub=20; b.player_flash_fire=true; b.enemy_flash_fire=true;
        b.player_truant=true; b.enemy_truant=true; b.player_protect_uses=3; b.enemy_protect_uses=3;
        b.player_first_turn=0; b.enemy_first_turn=0;
        b.player_choiced=Some("SCRATCH".into()); b.enemy_choiced=Some("TACKLE".into());
        b.player_last_move=Some("SCRATCH".into()); b.enemy_last_move=Some("TACKLE".into());
        b.player_last_printed_move=Some("SCRATCH".into()); b.enemy_last_printed_move=Some("TACKLE".into());
        b.player_last_hit_type=Some(9); b.enemy_last_hit_type=Some(9);
        b.player_lock_enemy=2; b.enemy_lock_player=2;
        b.player_seeded=true; b.enemy_seeded=true;
        b.player_reflect=4; b.enemy_light_screen=3; b.player_mist=2; b.enemy_safeguard=2;
        b.player_wish=2; b.enemy_wish=2; b.player_spikes=3; b.enemy_spikes=2;
        b.weather=1; b.weather_turns=4; b.player_took_phys=123; b.player_took_special=456;
        b.enemy_took_phys=123; b.enemy_took_special=456; b.bide_stored=77; b.enemy_bide_stored=88;
        b.cursor=3; b.move_cursor=2;
        if player {
            b.player.hp=0; b.player.type_ids=vec![9];
            b.enemy_locked=mask&1!=0; b.enemy_love=u8::from(mask&2!=0); b.enemy_trapped=if mask&4!=0 {3} else {0}; b.enemy_wrap_move=(mask&4!=0).then(||"WRAP".into());
        } else {
            b.enemy.hp=0; b.enemy.type_ids=vec![9];
            b.player_locked=mask&1!=0; b.player_love=u8::from(mask&2!=0); b.player_trapped=if mask&4!=0 {3} else {0}; b.player_wrap_move=(mask&4!=0).then(||"WRAP".into());
        }
        let rng=(b.rng.state(),b.rng.calls());
        b.script=vec![Step::Faint {enemy_fainted:!player},Step::ShowText("after faint".into())]; b.script_pos=0; b.phase=BattlePhase::Resolving {t:0}; b.apply_step_text();
        finish_animation(&mut b,&d,&c);
        assert_eq!(if player {b.player_status}else{b.enemy_status},StatusCondition::Poison,"status remains until animation controller returns");
        assert_eq!(if player {b.player_stages.attack}else{b.enemy_stages.attack},6);
        assert!(b.message.iter().all(|s|!s.contains("fainted!")));
        b.update(&d,&c,&input);
        assert!(b.message.iter().any(|s|s=="fainted!"));
        let (status,mon,stages,encore,disabled,nightmare,focus,sub,flash,truant,protect,first,choice,last,printed,hit,relations,types)=if player {
            (b.player_status,&b.player,b.player_stages,&b.player_encore,&b.player_disabled,b.player_nightmare,b.player_focus,b.player_sub,b.player_flash_fire,b.player_truant,b.player_protect_uses,b.player_first_turn,&b.player_choiced,&b.player_last_move,&b.player_last_printed_move,b.player_last_hit_type,u32::from(b.enemy_locked)|(u32::from(b.enemy_love!=0)<<1)|(u32::from(b.enemy_trapped!=0)<<2),vec![10,10])
        } else {
            (b.enemy_status,&b.enemy,b.enemy_stages,&b.enemy_encore,&b.enemy_disabled,b.enemy_nightmare,b.enemy_focus,b.enemy_sub,b.enemy_flash_fire,b.enemy_truant,b.enemy_protect_uses,b.enemy_first_turn,&b.enemy_choiced,&b.enemy_last_move,&b.enemy_last_printed_move,b.enemy_last_hit_type,u32::from(b.player_locked)|(u32::from(b.player_love!=0)<<1)|(u32::from(b.player_trapped!=0)<<2),vec![0,2])
        };
        assert_eq!(u32::from(!status.is_none()),r[2]); assert!(mon.status.is_none());
        assert_eq!(relations,r[5]); assert_eq!(u32::from(first),r[6]); assert_eq!(stages,StatStages::default()); assert_eq!(r[7],1);
        assert!(encore.is_none() && disabled.is_none() && !nightmare && !focus && sub==0 && !flash && !truant && protect==0);
        assert!(choice.is_none() && last.is_none() && printed.is_none() && hit.is_none()); assert_eq!(r[8],1);
        assert_eq!(mon.type_ids,types);
        assert_eq!((b.player_took_phys,b.player_took_special),(r[12] as u16,r[13] as u16));
        assert_eq!((b.enemy_took_phys,b.enemy_took_special),(123,456)); assert_eq!((b.bide_stored,b.enemy_bide_stored),(77,88));
        assert_eq!((b.weather,b.weather_turns,b.player_reflect,b.enemy_light_screen,b.player_mist,b.enemy_safeguard),(1,4,4,3,2,2));
        assert_eq!((b.player_wish,b.enemy_wish,b.player_spikes,b.enemy_spikes),(2,2,3,2));
        assert!(if player {b.enemy_seeded}else{b.player_seeded},"seed on the opponent survives caster faint");
        assert_eq!((b.player_lock_enemy,b.enemy_lock_player),if player {(2,0)}else{(0,2)},"clear only the fainted target's always-hits flag");
        if player {assert_eq!((b.cursor,b.move_cursor),(0,0));assert!(b.party[0].status.is_none());}
        else {assert_eq!((b.cursor,b.move_cursor),(3,2));assert_eq!(b.party[0].status,Some(StatusCondition::Poison));}
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
}

#[test]
fn single_faint_clear_transform_preserves_permanent_moves_and_revive_status() {
    let d=Pokedex::load(); let c=TypeChart::load(); let input=InputState::new();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"DITTO",40,&["TRANSFORM","TACKLE"]),Mon::new(&d,"ODDISH",40,&["ABSORB"])],"PIDGEY",40,3);
    b.party[0].moves[1].1=29; let original_moves=b.party[0].moves.clone();
    apply_transform(&d,&mut b.player,&mut b.player_stages,&b.enemy,&b.enemy_stages);
    b.player_transformed=true; b.player_picture_personality=Some(b.enemy.personality);
    b.player.moves=vec![("TACKLE".into(),1)]; b.player.hp=0; b.player_status=StatusCondition::Poison;
    b.script=vec![Step::Faint {enemy_fainted:false},Step::ShowText("after faint".into())]; b.script_pos=0; b.phase=BattlePhase::Resolving {t:0}; b.apply_step_text();
    finish_animation(&mut b,&d,&c); b.update(&d,&c,&input);
    assert!(!b.player_transformed); assert!(b.player_fainted_transform); assert_eq!(b.player.species,"PIDGEY","native faint does not revert battle species");
    let mut party=Vec::from([Mon::new(&d,"DITTO",40,&["TRANSFORM","TACKLE"]),Mon::new(&d,"ODDISH",40,&["ABSORB"])]);
    let mut bag=firered_data::Bag::default(); b.finish(&mut party,&mut bag);
    assert_eq!(party[0].species,"DITTO"); assert_eq!(party[0].moves,original_moves); assert!(primary_status(party[0].status).is_none()); assert_eq!(party[0].hp,0);
    let outcome=crate::bag_use::apply_item_to_pokemon("REVIVE",&mut party[0],&firered_data::Growth::load(),&d);
    assert!(matches!(outcome,crate::bag_use::ItemApplyOutcome::Used {..})); assert!(party[0].hp>0 && primary_status(party[0].status).is_none());
    b.try_switch_with(1,false).unwrap(); assert!(!b.player_moves_are_transformed());
    b.player.moves[0].1=1; b.finish(&mut party,&mut bag); assert_eq!(party[1].moves[0].1,1,"new battler's PP still syncs after faint replacement");
}
