//! Healing regression tests.

use super::*;

/// SHIELD_DUST swallows every secondary rider of an incoming move
/// (battle_script_commands.c:2132): MUD_SLAP's 100% accuracy drop never
/// lands on the shielded foe.
#[test]
fn shield_dust_swallows_secondaries() {
    let d = dex();
    let c = chart();
    let drop = |ability: Option<&str>| -> i8 {
        let (b, _) = ability_run(&d, &c, "CHARMANDER", &["MUD_SLAP"], "RATTATA", "MUD_SLAP", 7, &|b| {
            b.enemy.ability = ability.map(String::from);
            b.enemy.max_hp = 400;
            b.enemy.hp = 400;
            b.player.speed = 999;
        });
        b.enemy_stages.accuracy
    };
    assert!(drop(None) < 0, "control: MUD_SLAP drops the foe's ACCURACY");
    assert_eq!(drop(Some("SHIELD_DUST")), 0, "SHIELD_DUST refuses it");
}

/// Recoil (TAKE_DOWN): 1/4 damage back; Absorb (GIGA_DRAIN): heals the
/// attacker for 1/2 the dealt damage.
#[test]
fn recoil_and_absorb() {
    let d = dex();
    let c = chart();
    // Unknown — but the enemy is PIKACHU (electricouble) → ground would
    // be risky; use clear targets. TAKE_DOWN recoil:
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["TAKE_DOWN"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 4);
    b.enemy_status = StatusCondition::Sleep(3); // no enemy counterattack
    let before = b.player.hp;
    let steps = b.plan_turn(&d, &c, "TAKE_DOWN");
    let dmg = steps
        .iter()
        .find_map(|s| match s {
            Step::Attack { move_name, damage, .. } if move_name == "TAKE_DOWN" => Some(*damage as u32),
            _ => None,
        })
        .unwrap_or(0);
    assert!(dmg > 0, "hit lands");
    assert_eq!(
        before - b.player.hp,
        (dmg / 4).max(1) as u16,
        "recoil is 1/4 of damage"
    );
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("recoil"))),
        "recoil message"
    );
    // GIGA_DRAIN heals: hurt the player first, then drain PIKACHU.
    let party2 = vec![Mon::new(&d, "IVYSAUR", 24, &["GIGA_DRAIN"])];
    let mut b2 = Battle::new(&d, party2, "PIKACHU", 20, 8);
    // Neutralise OVERGROW so the heal assertion stays the focus (ability
    // modifiers are covered by ability_damage_mods).
    b2.player.ability = None;
    b2.player.hp = (b2.player.max_hp / 4).max(1);
    b2.enemy_status = StatusCondition::Sleep(3); // no counterattack
    let before2 = b2.player.hp;
    let steps2 = b2.plan_turn(&d, &c, "GIGA_DRAIN");
    let dmg2 = steps2
        .iter()
        .find_map(|s| match s {
            Step::Attack { move_name, damage, .. } if move_name == "GIGA_DRAIN" => Some(*damage as u32),
            _ => None,
        })
        .unwrap_or(0);
    assert!(dmg2 > 0, "drain hits");
    assert!(
        b2.player.hp > before2 && (b2.player.hp - before2) as u32 >= (dmg2 / 2).max(1),
        "absorb heals half ({} -> {})",
        before2,
        b2.player.hp
    );
    assert!(
        steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("drained"))),
        "drain message"
    );
}

/// EFFECT_RESTORE_HP (RECOVER class): heals the user by half its max
/// HP, capped at full.
#[test]
fn recover_heals_half_max() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SLOWBRO", 30, &["RECOVER"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 24, 5);
    b.enemy_status = StatusCondition::Sleep(3); // no counterattack
    b.player.hp = 10;
    let steps = b.plan_turn(&d, &c, "RECOVER");
    let expected = (b.player.max_hp / 2).max(1);
    assert_eq!(b.player.hp, (10 + expected).min(b.player.max_hp), "half max healed");
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::ShowText(t) if t.contains("Regained"))),
        "heal message"
    );
}

/// `Cmd_healpartystatus` (battle_script_commands.c:7995-8100): HEAL BELL
/// and AROMATHERAPY cure the user's *whole side* — the actives and every
/// bench member — and clear NIGHTMARE. HEAL BELL skips SOUNDPROOF
/// members (:8008-8026); AROMATHERAPY does not.
#[test]
fn heal_bell_cures_the_whole_side() {
    let d = dex();
    let c = chart();
    let board = |move_name: &str, soundproof: bool| {
        let mut party = vec![Mon::new(&d, "SNORLAX", 30, &[move_name])];
        party.push(Mon::new(&d, "PIDGEY", 20, &["TACKLE"]));
        party[1].status = Some(StatusCondition::Poison);
        let mut b = Battle::new(&d, party, "RATTATA", 22, 6);
        b.player.speed = 200;
        b.player_status = StatusCondition::Burn;
        b.player.status = Some(StatusCondition::Burn);
        b.player_nightmare = true;
        if soundproof {
            b.player.ability = Some("SOUNDPROOF".into());
        }
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    // HEAL BELL: the active and the bench both shed their status.
    let mut b = board("HEAL_BELL", false);
    b.plan_turn(&d, &c, "HEAL_BELL");
    assert!(matches!(b.player_status, StatusCondition::None), "the burn is gone");
    assert_eq!(b.party[0].status, None, "the active's row too");
    assert_eq!(b.party[1].status, None, "the bench is cured too");
    assert!(!b.player_nightmare, "NIGHTMARE goes with it");
    let mut b = board("HEAL_BELL", false);
    let steps = b.plan_turn(&d, &c, "HEAL_BELL");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "A bell chimed!")),
        "the bell's own line"
    );
    // A SOUNDPROOF user keeps its own status — the bell is blocked for
    // it — while the bench still heals.
    let mut b = board("HEAL_BELL", true);
    // Check the move handler before the independent end-turn cleanup.
    let mut steps=Vec::new();strike_inner(&mut b,&d,&c,&mut steps,true,"HEAL_BELL".into(),false);
    assert!(matches!(b.player_status, StatusCondition::Burn), "SOUNDPROOF keeps the burn");
    assert_eq!(b.party[1].status, None, "the bench is not SOUNDPROOF");
    assert!(b.player_nightmare, "the sound move cannot touch it at all");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "SNORLAX's SOUNDPROOF blocks HEAL BELL!")),
        "the ability line"
    );
    b.ent_nightmares(true,&mut Vec::new());
    assert!(!b.player_nightmare,"the later NIGHTMARE slot clears an awake holder independently of SOUNDPROOF");
    // AROMATHERAPY ignores SOUNDPROOF.
    let mut b = board("AROMATHERAPY", true);
    let steps = b.plan_turn(&d, &c, "AROMATHERAPY");
    assert!(matches!(b.player_status, StatusCondition::None), "the aroma cures it");
    assert!(!b.player_nightmare);
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "A soothing aroma wafted through the area!")),
        "the aroma line"
    );
}

/// The foe's own HEAL BELL reaches its bench (`Cmd_healpartystatus` walks
/// the whole party of the user's side) — the audit's scenario: a poisoned
/// reserve that switched in later still carried the status.
#[test]
fn the_foes_heal_bell_cures_its_bench() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new_trainer(
        &d,
        party,
        vec![
            Mon::new(&d, "CLEFAIRY", 22, &["HEAL_BELL"]),
            Mon::new(&d, "PIDGEY", 20, &["TACKLE"]),
        ],
        "TESTER".into(),
        5,
    );
    b.enemy_status = StatusCondition::Poison;
    b.enemy.status = Some(StatusCondition::Poison);
    b.enemy_queue[0].status = Some(StatusCondition::Burn);
    b.player.speed = 1; // the foe's HEAL BELL resolves first
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(matches!(b.enemy_status, StatusCondition::None), "the foe's poison is gone");
    assert_eq!(b.enemy_queue[0].status, None, "the foe's reserve is cured too");
}

#[test]
fn single_multihit_hp_timeline_waits_for_each_animation_and_recovery() {
    for (custom,healing,sub,fallback) in [(false,false,0,false),(false,true,0,false),(false,true,1,false),(true,true,0,false),(true,true,0,true)] {
        let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.accuracy=100;
        if custom {mv.name="STUDIO_HP_SERIES".into();}let name=mv.name.clone();d.apply_move_overrides([mv.clone()]);
        d.set_preview_held_items(r#"{"STUDIO_HP_CHARM":{"display":"HP CHARM","consume":false,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":5}]}}"#).unwrap();
        let mut b=Battle::new(&d,vec![Mon::new(&d,"HITMONTOP",30,&[&name])],"SNORLAX",40,29);settle_intro(&mut b,&d,&c);
        if custom {b.studio_moves.insert(name.clone(),(mv,if fallback {"NO_ANIMATION"}else{"DOUBLE_KICK"}.into()));}
        b.player.ability=None;b.player.speed=1000;b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.max_hp=1000;b.enemy.hp=500;b.enemy_sub=sub;
        if healing {b.enemy.held_item=Some("STUDIO_HP_CHARM".into());}
        let steps=b.plan_turn(&d,&c,&name);
        let snapshots:Vec<_>=steps.iter().enumerate().filter_map(|(i, s)|match s {Step::MultiAttack{attacker_is_player:true,..}=>Battle::multi_attack_display_endpoints(&steps, i).map(|(before,after)|(before[1],after[1])),_=>None}).collect();
        let damage:Vec<_>=steps.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:true,damage,move_name,..} if move_name==&name=>Some(*damage),_=>None}).collect();
        assert_eq!(snapshots.len(),2);assert_eq!(snapshots[0],(500,if sub>0{500}else{500-damage[0]}));
        let first_heal=if healing&&sub==0{50}else{0};assert_eq!(snapshots[1].0,snapshots[0].1+first_heal);assert_eq!(snapshots[1].1,snapshots[1].0-damage[1]);
        let final_hp=b.enemy.hp;assert_eq!(final_hp,snapshots[1].1+if healing{50}else{0});
        b.script=steps;b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
        let mut input=InputState::new();let mut landed=std::collections::BTreeSet::new();let mut animated=std::collections::BTreeSet::new();let mut recovering=0;
        for _ in 0..4000 {
            if matches!(b.phase,BattlePhase::Menu){break;}
            if matches!(b.script.get(b.script_pos),Some(Step::MultiAttack{attacker_is_player:true,move_name,..}) if move_name==&name) {
                let index=b.script[..b.script_pos].iter().filter(|s|matches!(s,Step::MultiAttack{..})).count();
                let (before,after)=snapshots[index];
                let shown=b.hp_anim.filter(|v|v.0).map(|v|v.1 as u16).or(b.hp_show[1]).unwrap_or(b.enemy.hp);
                if b.move_anim.is_some()||b.pending_anim.is_some()||matches!(b.strike,Some(StrikeBeat::Anim)){assert_eq!(shown,before,"must hold before strike {index}");animated.insert(index);}
                if matches!(b.strike,Some(StrikeBeat::Printed)){assert_eq!(shown,after,"must land only strike {index}");landed.insert(index);}
            }
            if let Some((true,shown,target))=b.hp_anim {if shown<(target as i32){recovering+=1;}}
            input.begin_frame();b.update(&d,&c,&input);
        }
        assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!(animated.len(),2);assert_eq!(landed.len(),2);assert_eq!(b.hp_show,[None,None]);assert!(b.strike_hp_target.iter().all(Option::is_none));assert_eq!(b.enemy.hp,final_hp);
        assert_eq!(recovering>0,healing);
    }
}

/// The singles' half of battle_util.c:789-793: a felled receiver does not
/// sap (the port used to keep draining and printing).
#[test]
fn a_felled_receiver_does_not_sap() {
    let mut b = test_battle(12);
    b.player_seeded = true;
    b.player.hp = 100;
    b.enemy.hp = 0;
    let mut steps = Vec::new();
    b.ent_leech_seed(true, &mut steps);
    assert!(steps.is_empty(), "no sap from a corpse");
    assert_eq!(b.player.hp, 100, "and no line either");
    b.enemy.hp = 50;
    b.ent_leech_seed(true, &mut steps);
    assert!(!steps.is_empty(), "the drain lands once the planter is up");
    assert!(b.player.hp < 100);
}
