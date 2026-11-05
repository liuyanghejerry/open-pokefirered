use super::*;

#[test]
fn owned_trigger_effects_follow_each_double_role_without_extra_chance_draws() {
    let mut dex=Pokedex::load();
    dex.set_preview_abilities(r#"{"STUDIO_TRIGGER":{"display":"TRIGGER","description":"Owned triggers.","on_entry":[{"stat":"attack","stages":2}],"on_damage_taken":[{"stat":"defense","stages":1}],"on_damage_dealt":[{"stat":"sp_atk","stages":1}],"on_turn_end":[{"stat":"speed","stages":1}],"turn_end_heal_percent":20}}"#).unwrap();
    for position in 0..4 {
        let mon=Mon::new(&dex,"SNORLAX",40,&["TACKLE"]);
        let mut b=DoubleBattle::new_trainer(&dex,&[mon.clone(),mon.clone()],"","Preview",0,vec![mon.clone(),mon],7);
        for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            actor.mon.ability=Some("STUDIO_TRIGGER".into());actor.mon.hp=5000;actor.mon.max_hp=10000;
        }
        let (side,slot)=battler_at(position);b.entry_trace(side,slot);
        assert_eq!(b.battler(side,slot).stages.attack,2);
        let action=Action {side,slot,move_name:"TACKLE".into(),target:slot,target_side:side.other(),is_switch:false,is_item:false,item:None};
        b.strike(&dex,&TypeChart::load(),&action,side.other(),slot,dex.move_("TACKLE").unwrap(),false);
        assert_eq!(b.battler(side,slot).stages.sp_atk,1,"DamageDealt role {position}");
        assert_eq!(b.battler(side.other(),slot).stages.defense,1,"DamageTaken role {position}");
        let rng=(b.rng.state(),b.rng.calls());b.ent_battler_chain(side,slot);
        assert_eq!(b.battler(side,slot).stages.speed,1);assert_eq!(b.battler(side,slot).mon.hp,7000);
        assert_eq!((b.rng.state(),b.rng.calls()),rng,"guaranteed authored effects add no draws");
    }
}
