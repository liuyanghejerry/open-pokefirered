"""Trusted engine probes for the AI healing-status sample; no model code executes."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
from pathlib import Path

SINGLE = r'''
    #[test]
    fn studio_proposal_healing_single() {
        let d=dex();let c=chart();
        assert!(firered_data::studio_abilities::get("STUDIO_POISON_RENEWAL").is_some());
        for held in [false,true] {for status in [None,Some(StatusCondition::Poison),Some(StatusCondition::Burn)] {
            let run=|enabled:bool| {
                let mut mon=Mon::new(&d,"CHARMANDER",30,&["GROWL"]);mon.max_hp=1000;mon.hp=400;mon.ability=None;mon.status=status;
                if enabled {if held {mon.held_item=Some("STUDIO_BURN_BERRY".into());}else{mon.ability=Some("STUDIO_POISON_RENEWAL".into());}}
                let mut enemy=Mon::new(&d,"RATTATA",10,&["TACKLE"]);enemy.ability=None;
                let mut b=Battle::new_trainer(&d,vec![mon],vec![enemy],"TESTER".into(),5);
                b.plan_turn(&d,&c,"GROWL");(b.player.hp,b.player.held_item.is_some())
            };
            let expected=if held {status==Some(StatusCondition::Burn)}else{status==Some(StatusCondition::Poison)};
            let base=run(false);let actual=run(true);assert_eq!(actual.0,base.0+if expected{250}else{0},"held={held} status={status:?}");
            if held {assert_eq!(actual.1,!expected);}
        }}
    }
'''
DOUBLE = r'''
    #[test]
    fn studio_proposal_healing_double() {
        let d=dex();let c=chart();
        for held in [false,true] {for status in [None,Some(StatusCondition::Poison),Some(StatusCondition::Burn)] {
            let run=|enabled:bool| {
                let mut b=ability_setup(&d,&c,42);
                for v in b.player.iter_mut().chain(b.enemy.iter_mut()) {v.mon.ability=None;v.mon.held_item=None;v.mon.max_hp=1000;v.mon.hp=400;v.mon.status=None;}
                b.player[0].mon.speed=999;b.enemy[0].mon.status=status;
                if enabled {for v in &mut b.enemy {if held{v.mon.held_item=Some("STUDIO_BURN_BERRY".into());}else{v.mon.ability=Some("STUDIO_POISON_RENEWAL".into());}}}
                b.choose_action(&d,&c,0,"SCRATCH",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
                assert_eq!(b.enemy[1].mon.hp,400);if held&&enabled{assert!(b.enemy[1].mon.held_item.is_some());}
                (b.enemy[0].mon.hp,b.enemy[0].mon.held_item.is_some())
            };
            let expected=if held {status==Some(StatusCondition::Burn)}else{status==Some(StatusCondition::Poison)};
            let base=run(false);let actual=run(true);assert_eq!(actual.0,base.0+if expected{250}else{0},"held={held} status={status:?}");
            if held {assert_eq!(actual.1,!expected);}
        }}
    }
'''
MEDICINE = r'''
    #[test]
    fn studio_proposal_healing_medicine() {
        let mut m=mon("BULBASAUR",50);m.hp=m.max_hp-30;m.status=Some(StatusCondition::Burn);
        let before=m.hp;let growth=Growth::load();let dex=Pokedex::load();
        match apply_item_to_pokemon("STUDIO_BURN_BERRY",&mut m,&growth,&dex) {
            ItemApplyOutcome::Used{consume,..}=>assert!(consume),other=>panic!("expected medicine, got {other:?}"),
        }
        assert_eq!(m.hp,before+20);assert_eq!(m.status,Some(StatusCondition::Burn));
        m.hp=m.max_hp;assert_eq!(apply_item_to_pokemon("STUDIO_BURN_BERRY",&mut m,&growth,&dex),no_effect());
    }
'''


def install(root: Path):
    names=[]
    for module,suffix,probe in [('battle','single',SINGLE),('double_battle','double',DOUBLE),('bag_use','medicine',MEDICINE)]:
        if module in ('battle', 'double_battle'):
            path=root/'crates/firered-app/src'/module/'tests/core.rs'
            path.write_text(path.read_text()+'\n'+probe)
        else:
            path=root/'crates/firered-app/src'/f'{module}.rs'
            source=path.read_text()
            if source.count('mod tests {')!=1:raise ValueError(f'Cannot locate test module: {module}')
            path.write_text(source.replace('mod tests {','mod tests {\n'+probe,1))
        names.append(f'{module}::tests::studio_proposal_healing_{suffix}')
    return names
