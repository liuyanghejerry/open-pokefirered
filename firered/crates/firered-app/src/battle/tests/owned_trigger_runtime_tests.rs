use super::*;

    #[test]
    fn both_owned_ability_schemas_dispatch_once_through_a_real_single_turn() {
        let mut dex=Pokedex::load();
        dex.set_preview_abilities(r#"{
            "STUDIO_TRIGGER":{"display":"TRIGGER","description":"Owned triggers.","on_entry":[{"stat":"attack","stages":2}],"on_turn_end":[{"stat":"speed","stages":1}],"on_damage_dealt":[{"stat":"defense","stages":1}],"turn_end_heal_percent":20},
            "STUDIO_RULE":{"name":"RULE","description":"Owned rules.","rules":[{"kind":"entry_stat","stat":"defense","stages":2,"hp_at_most":100},{"kind":"turn_end_stat","stat":"sp_def","stages":1,"hp_at_most":100}]}
        }"#).unwrap();
        let mut b=Battle::new(&dex,vec![Mon::new(&dex,"SNORLAX",40,&["TACKLE"])],"SNORLAX",40,7);
        b.player.ability=Some("STUDIO_TRIGGER".into());b.enemy.ability=Some("STUDIO_RULE".into());
        for mon in [&mut b.player,&mut b.enemy] {mon.hp=5000;mon.max_hp=10000;}
        b.player.speed=999;b.enemy.speed=1;b.enemy_status=StatusCondition::Sleep(3);
        b.switchin_ability_texts(true);b.switchin_ability_texts(false);
        assert_eq!(b.player_stages.attack,2);assert_eq!(b.enemy_stages.defense,2);
        let before_rng=b.rng.calls();
        let _=b.plan_turn(&dex,&TypeChart::load(),"TACKLE");
        assert!(b.rng.calls()>before_rng,"the real action owns its native draws");
        assert_eq!(b.player_stages.defense,1,"DamageDealt runs once");
        assert_eq!(b.player_stages.speed,1,"trigger TurnEnd runs once");
        assert_eq!(b.enemy_stages.sp_def,1,"rule TurnEnd runs once");
        assert_eq!(b.player.hp,7000,"owned turn-end recovery reaches the native turn");
        assert_eq!(b.player.moves[0].1,dex.move_("TACKLE").unwrap().pp-1);
        assert!(firered_data::authored_abilities::get_for(&b.enemy).is_none());
        assert!(firered_data::studio_abilities::get_for(&b.player).is_none());
        assert!(firered_data::authored_abilities::get("STUDIO_TRIGGER").is_none());
    }
