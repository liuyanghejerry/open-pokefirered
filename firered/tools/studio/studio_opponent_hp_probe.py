"""Trusted compiled-resource checks for the unchanged ai-opponent-hp proposal.

This module never accepts proposal-supplied executable code.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from pathlib import Path

SINGLE = r'''
    #[test]
    fn studio_proposal_hp_single() {
        let d=dex();let c=chart();
        assert!(firered_data::studio_abilities::get("STUDIO_FINISHER_RANGE").is_some());
        let run=|held:bool,defensive:bool,enabled:bool,hp:u16| {
            let (_,steps)=ability_run(&d,&c,"SQUIRTLE",&["TACKLE"],"RATTATA","TACKLE",11,&|b|{
                b.player.ability=None;b.enemy.ability=None;
                b.player.speed=999;b.player.hp=1000;b.player.max_hp=1000;b.enemy.hp=1000;b.enemy.max_hp=1000;
                if defensive {b.player.hp=hp;}else{b.enemy.hp=hp;}
                if enabled {let owner=if defensive {&mut b.enemy}else{&mut b.player};if held {owner.held_item=Some("STUDIO_FULL_GUARD".into());}else{owner.ability=Some("STUDIO_FINISHER_RANGE".into());}}
            });
            steps.iter().find_map(|s|match s {Step::Attack{attacker_is_player:true,damage,..}=>Some(*damage),_=>None}).unwrap()
        };
        for held in [false,true] {let defensive=held; {
            for hp in [249,250,500,501,1000] {
                let plain=run(held,defensive,false,hp);let changed=run(held,defensive,true,hp);assert!(plain>0);
                if (held && hp==1000) || (!held && (250..=500).contains(&hp)) {if defensive {assert!(changed<plain);}else{assert!(changed>plain);}}
                else {assert_eq!(changed,plain,"held={held} defensive={defensive} hp={hp}");}
            }
        }}
    }
'''

DOUBLE = r'''
    #[test]
    fn studio_proposal_hp_double() {
        let d=dex();let c=chart();
        assert!(firered_data::studio_abilities::get("STUDIO_FINISHER_RANGE").is_some());
        let run=|held:bool,defensive:bool,enabled:bool,hp:u16,neighbor:bool| {
            let mut b=ability_setup(&d,&c,42);
            for v in &mut b.player {v.mon.ability=None;}for v in &mut b.enemy {v.mon.ability=None;}
            b.player[0].mon.speed=999;
            for v in b.player.iter_mut().chain(b.enemy.iter_mut()) {v.mon.max_hp=1000;v.mon.hp=1000;}
            let target=if defensive {&mut b.player[0].mon}else{&mut b.enemy[0].mon};target.hp=hp;
            if neighbor {b.player[1].mon.hp=250;b.enemy[1].mon.hp=250;}
            let before=b.enemy[0].mon.hp;
            if enabled {let owner=if defensive {&mut b.enemy[0].mon}else{&mut b.player[0].mon};if held {owner.held_item=Some("STUDIO_FULL_GUARD".into());}else{owner.ability=Some("STUDIO_FINISHER_RANGE".into());}}
            b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            if held&&enabled {assert_eq!(b.enemy[0].mon.held_item.as_deref(),Some("STUDIO_FULL_GUARD"));}
            before-b.enemy[0].mon.hp
        };
        for held in [false,true] {let defensive=held; {for neighbor in [false,true] {
            for hp in [249,250,500,501,1000] {
                let control=run(held,defensive,false,hp,neighbor);let changed=run(held,defensive,true,hp,neighbor);assert!(control>0);
                if (held && hp==1000) || (!held && (250..=500).contains(&hp)) {if defensive {assert!(changed<control);}else{assert!(changed>control);}}
                else {assert_eq!(changed,control,"held={held} defensive={defensive} hp={hp} neighbor={neighbor}");}
            }
        }}}
    }
'''

MEDICINE = r'''
    #[test]
    fn studio_proposal_hp_medicine() {
        let mut m=mon("BULBASAUR",50);m.hp=m.max_hp-30;m.status=Some(StatusCondition::Burn);
        let before=m.hp;let growth=Growth::load();let dex=Pokedex::load();
        match apply_item_to_pokemon("STUDIO_FULL_GUARD",&mut m,&growth,&dex) {
            ItemApplyOutcome::Used{consume,..}=>assert!(consume),other=>panic!("expected medicine use, got {other:?}"),
        }
        assert_eq!(m.hp,before+20);assert_eq!(m.status,Some(StatusCondition::Burn));
        m.hp=m.max_hp;assert_eq!(apply_item_to_pokemon("STUDIO_FULL_GUARD",&mut m,&growth,&dex),no_effect());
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
        names.append(f'{module}::tests::studio_proposal_hp_{suffix}')
    return names
