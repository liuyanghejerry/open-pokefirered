//! Held items regression tests.

use super::*;

#[test]
fn double_multi_shell_bell_carries_first_substitute_loss_then_clears_on_heal() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for full in [true,false] {
        let run=|bell:bool| {
            let mut b=fixture();let target=(side.other(),slot^1);
            let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX","TRIPLE_KICK",50));actor.mon.hp=if full {160} else {100};actor.mon.max_hp=160;actor.mon.attack=200;actor.mon.ability=None;actor.mon.held_item=bell.then(||"SHELL_BELL".into());actor.stages.accuracy=6;
            let t=b.battler_mut(target.0,target.1);*t=DoubleBattler::new(mon(&d,"SNORLAX","SPLASH",50));t.mon.hp=20000;t.mon.max_hp=20000;t.mon.defense=50;t.mon.ability=Some("ROUGH_SKIN".into());t.sub_hp=8;
            b.rng=EncounterRng::new(23);b.messages.clear();let mut a=assist_action(side);a.slot=slot;a.move_name="TRIPLE_KICK".into();a.target=target.1;b.execute_action(&d,&c,&a);b
        };
        let b=run(true);let control=run(false);let target=(side.other(),slot^1);
        // Triple Kick's last body hit remains in Counter's bucket. The
        // middle hit must heal from the first doll's 8 HP when full.
        let last=b.battler(target.0,target.1).took_phys;
        let total=20000-b.battler(target.0,target.1).mon.hp;let middle=total-last;
        let mut hp=if full {160u16} else {101};
        hp=(hp-10).saturating_add(if full {1} else {(middle/8).max(1)}).min(160);
        hp=(hp-10).saturating_add((last/8).max(1)).min(160);
        assert_eq!(b.battler(side,slot).mon.hp,hp,"{side:?}/{slot}/{full}/{middle}/{last}");
        assert!(b.messages.iter().any(|t|t=="Hit 3 time(s)!"));
        assert_eq!(b.messages.iter().filter(|t|t.contains("SHELL BELL")).count(),if full {2} else {3});
        assert_eq!(b.rng.calls(),control.rng.calls());assert_eq!(b.rng.state(),control.rng.state());
    }}}
}
