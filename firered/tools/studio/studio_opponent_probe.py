"""Trusted, opt-in probes for the checked-in AI opponent-status example.

No proposal-supplied Rust is executed. Assertions target the documented example
identities and semantics; this is not a generic full-game acceptance suite.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from pathlib import Path

SINGLE = r'''
    #[test]
    fn studio_proposal_opponent_single() {
        let d=dex();let c=chart();
        assert!(firered_data::studio_abilities::get("STUDIO_VENOM_FOCUS").is_some());
        let run=|held:bool,enabled:bool,self_ok:bool,opponent_ok:bool| {
            let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
                b.player.ability=None;b.enemy.ability=None;b.player.speed=999;b.enemy.hp=900;b.enemy.max_hp=900;
                if held {
                    if self_ok {b.enemy.status=Some(StatusCondition::Burn);}
                    if opponent_ok {b.player.status=Some(StatusCondition::Poison);}
                    if enabled {b.enemy.held_item=Some("STUDIO_TOXIC_GUARD".into());}
                }else{
                    if !self_ok {b.player.status=Some(StatusCondition::Burn);}
                    if opponent_ok {b.enemy.status=Some(StatusCondition::Poison);}
                    if enabled {b.player.ability=Some("STUDIO_VENOM_FOCUS".into());}
                }
            });
            steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
        };
        for held in [false,true] {for own in [false,true] {for opponent in [false,true] {
            let plain=run(held,false,own,opponent);let modified=run(held,true,own,opponent);assert!(plain>0);
            if own&&opponent {if held {assert!(modified<plain);}else{assert!(modified>plain);}}else{assert_eq!(modified,plain);}
        }}}
    }
'''
DOUBLE = r'''
    #[test]
    fn studio_proposal_opponent_double() {
        let d=dex();let c=chart();
        let run=|held:bool,enabled:bool,self_ok:bool,opponent_ok:bool,neighbor:bool| {
            let mut b=ability_setup(&d,&c,42);
            for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
            b.enemy[0].mon.max_hp=900;b.enemy[0].mon.hp=900;
            if held {
                if self_ok {b.enemy[0].mon.status=Some(StatusCondition::Burn);}
                if opponent_ok {b.player[0].mon.status=Some(StatusCondition::Poison);}
                if enabled {b.enemy[0].mon.held_item=Some("STUDIO_TOXIC_GUARD".into());}
            }else{
                if !self_ok {b.player[0].mon.status=Some(StatusCondition::Burn);}
                if opponent_ok {b.enemy[0].mon.status=Some(StatusCondition::Poison);}
                if enabled {b.player[0].mon.ability=Some("STUDIO_VENOM_FOCUS".into());}
            }
            if neighbor {b.player[1].mon.status=Some(StatusCondition::Poison);b.enemy[1].mon.status=Some(StatusCondition::Poison);}
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            if held&&enabled {assert_eq!(b.enemy[0].mon.held_item.as_deref(),Some("STUDIO_TOXIC_GUARD"));}
            900-b.enemy[0].mon.hp
        };
        for held in [false,true] {for own in [false,true] {for opponent in [false,true] {
            let plain=run(held,false,own,opponent,false);let modified=run(held,true,own,opponent,false);assert!(plain>0);
            if own&&opponent {if held {assert!(modified<plain);}else{assert!(modified>plain);}}else{assert_eq!(modified,plain);}
        }}assert_eq!(run(held,true,true,false,true),run(held,false,true,false,true));}
    }
'''
MEDICINE = r'''
    #[test]
    fn studio_proposal_opponent_medicine() {
        let mut m=mon("BULBASAUR",50);m.hp=m.max_hp-30;m.status=Some(StatusCondition::Burn);
        let before=m.hp;let growth=Growth::load();let dex=Pokedex::load();
        match apply_item_to_pokemon("STUDIO_TOXIC_GUARD",&mut m,&growth,&dex) {
            ItemApplyOutcome::Used{consume,..}=>assert!(consume),other=>panic!("expected medicine use, got {other:?}"),
        }
        assert_eq!(m.hp,before+20);assert_eq!(m.status,Some(StatusCondition::Burn));
        m.hp=m.max_hp;assert_eq!(apply_item_to_pokemon("STUDIO_TOXIC_GUARD",&mut m,&growth,&dex),no_effect());
    }
'''

def install(root: Path):
    probes={'battle':('single',SINGLE),'double_battle':('double',DOUBLE),'bag_use':('medicine',MEDICINE)}
    names=[]
    for module,(suffix,probe) in probes.items():
        if module in ('battle', 'double_battle'):
            path=root/'crates/firered-app/src'/module/'tests/core.rs'
            path.write_text(path.read_text()+'\n'+probe)
        else:
            path=root/'crates/firered-app/src'/f'{module}.rs'
            source=path.read_text()
            if source.count('mod tests {')!=1:raise ValueError(f'Cannot locate test module: {module}')
            path.write_text(source.replace('mod tests {','mod tests {\n'+probe,1))
        names.append(f'{module}::tests::studio_proposal_opponent_{suffix}')
    return names
