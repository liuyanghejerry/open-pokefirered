#[test]
fn conditional_healing_status_in_actual_turns() {
    for held in [false,true] { for poisoned in [false,true] { for stale in [false,true] {
        let run=|enabled:bool| {
            let mut d=Pokedex::load();
            d.set_preview_abilities(r#"{"STUDIO_STATUS_RENEWAL":{"name":"RENEWAL","description":"Conditional healing.","rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
            d.set_preview_held_items(r#"{"STUDIO_STATUS_BERRY":{"display":"STATUS BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25,"self_status":"poison"}]}}"#).unwrap();
            let seed=|species:&str,active:bool| {let mut m=Mon::new(&d,species,30,&["GROWL"]);m.max_hp=200;m.hp=80;m.ability=None;if active&&(poisoned!=stale){m.status=Some(StatusCondition::Poison);}if enabled{if held{m.held_item=Some("STUDIO_STATUS_BERRY".into());}else{m.ability=Some("STUDIO_STATUS_RENEWAL".into());}}m};
            let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER",true),seed("SQUIRTLE",false)],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA",false),seed("PIDGEY",false)],7);
            b.trainer_items=crate::battle::TrainerItems::default();settle_intro(&mut b,&d,&chart());
            b.player[0].status=if poisoned{StatusCondition::Poison}else{StatusCondition::None};
            b.choose_action(&d,&chart(),0,"GROWL",0);b.choose_action(&d,&chart(),1,"GROWL",0);
            for other in [&b.player[1],&b.enemy[0],&b.enemy[1]] {assert_eq!(other.mon.hp,80);if held&&enabled{assert!(other.mon.held_item.is_some());}}
            (b.player[0].mon.hp,b.player[0].mon.held_item.is_some())
        };
        let baseline=run(false);let actual=run(true);
        assert_eq!(actual.0,baseline.0+if poisoned{50}else{0},"held={held}, poisoned={poisoned}");
        if held {assert_eq!(actual.1,!poisoned);}
    }}}
}
#[test]
fn owned_held_healing_runs_on_each_double_battler_once() {
    let mut d=dex();d.set_preview_held_items(r#"{"STUDIO_TURN_BERRY":{"display":"DRAFT BERRY","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":50,"percent":25}]}}"#).unwrap();
    let seed=|species:&str|{let mut m=Mon::new(&d,species,30,&["GROWL"]);m.max_hp=200;m.hp=40;m.held_item=Some("STUDIO_TURN_BERRY".into());m};
    let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER"),seed("SQUIRTLE")],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA"),seed("PIDGEY")],7);
    b.trainer_items=crate::battle::TrainerItems::default();
    settle_intro(&mut b,&d,&chart());
    for battler in b.player.iter().chain(b.enemy.iter()){assert_eq!(battler.mon.hp,40);}
    b.choose_action(&d,&chart(),0,"GROWL",0);b.choose_action(&d,&chart(),1,"GROWL",0);
    for battler in b.player.iter().chain(b.enemy.iter()){assert_eq!(battler.mon.hp,90);assert!(battler.mon.held_item.is_none());}
}
#[test]
fn owned_double_item_heals_partner_and_drives_trainer_decision() {
    let mut d=dex();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();item.name="STUDIO_DOUBLE_TONIC".into();item.display="DOUBLE TONIC".into();
    d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
    d.set_preview_item_effects(r#"{"STUDIO_DOUBLE_TONIC":{"kind":"heal","amount":77,"full":false,"cure_all":false}}"#).unwrap();
    let mut b=board(&["STUDIO_DOUBLE_TONIC"],1,StatusCondition::None);
    b.player[1].mon.hp=1;b.player_party[1].hp=1;b.bag.add_with_items(d.items(),"STUDIO_DOUBLE_TONIC",2);
    b.use_battle_item(&d,0,"STUDIO_DOUBLE_TONIC");assert_eq!(b.item_picking.as_deref(),Some("STUDIO_DOUBLE_TONIC"));
    b.give_item_to_party(&d,"STUDIO_DOUBLE_TONIC",1);
    assert_eq!(b.player[1].mon.hp,78);assert_eq!(b.player_party[1].hp,78);assert_eq!(b.bag.count("STUDIO_DOUBLE_TONIC"),1);assert_eq!(b.player[0].mon.hp,200);
    let (_,kind,flags)=b.pick_enemy_item_with_catalog(&d,0).unwrap();assert_eq!(kind,crate::battle::AiItemType::HealHp);
    b.apply_enemy_item_with_catalog(&d,0,"STUDIO_DOUBLE_TONIC",kind,flags);assert_eq!(b.enemy[0].mon.hp,78);
    assert!(b.messages.iter().any(|m|m.contains("DOUBLE TONIC")));
    let mut round=board(&["STUDIO_DOUBLE_TONIC"],1,StatusCondition::None);
    round.choose_action(&d,&chart(),0,"GROWL",0);
    round.choose_action(&d,&chart(),1,"TAIL_WHIP",0);
    assert_eq!(round.enemy[0].mon.hp,78);assert_eq!(round.trainer_items.len(),0);
    assert!(round.messages.iter().any(|m|m.contains("DOUBLE TONIC")));
    assert!(firered_data::ItemDb::shared().get("STUDIO_DOUBLE_TONIC").is_none());
}
use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// A doubles board whose foe side carries the tray under test.
fn board(items: &[&str], foe_hp: u16, foe_status: StatusCondition) -> DoubleBattle {
    let d = dex();
    let c = chart();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 20, &["SCRATCH", "GROWL"]),
            mon("SQUIRTLE", 20, &["TACKLE", "TAIL_WHIP"]),
        ],
        "COOLTRAINER_GEORGE",
        "COOLTRAINER GEORGE",
        20,
        vec![
            mon("SANDSLASH", 20, &["SCRATCH"]),
            mon("CLOYSTER", 20, &["TACKLE"]),
        ],
        7,
    );
    settle_intro(&mut b, &d, &c);
    b.trainer_items = crate::battle::TrainerItems::from_names(items);
    b.enemy[0].mon.hp = foe_hp;
    b.enemy[0].status = foe_status;
    b.enemy[0].mon.status = match b.enemy[0].status {
        StatusCondition::None => None,
        ref s => Some(s.clone()),
    };
    b
}

fn resolve(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    b.choose_action(dex, chart, 0, "SCRATCH", 0);
    b.choose_action(dex, chart, 1, "TACKLE", 0);
}

/// M557: the foe's doubles battler drinks from the same tray the
/// single-battle AI uses (`ShouldUseItem`, battle_ai_switch_items.c:
/// 562-674) — `AI_TrySwitchOrUseItem` runs for every active battler
/// (:358-400), and the item is its action for the turn
/// (`B_ACTION_USE_ITEM`).
#[test]
fn a_hurt_foe_drinks_in_doubles() {
    let d = dex();
    let c = chart();
    // 200 max HP, 40 left: the AI_ITEM_HEAL_HP trigger (`hp < maxHP/4`).
    let mut b = board(&["HYPER_POTION"], 40, StatusCondition::None);
    b.enemy[1].mon.moves = vec![("SPLASH".into(),40)];
    let pp = b.enemy[0].mon.moves[0].1;
    assert_eq!(b.trainer_items.len(), 1);
    resolve(&mut b, &d, &c);
    assert!(
        b.messages.iter().any(|m| m.contains("used HYPER POTION!")),
        "the trainer page ({:?})",
        b.messages
    );
    assert!(
        b.messages.iter().any(|m| m.contains("restored health!")),
        "the effect page ({:?})",
        b.messages
    );
    assert_eq!(b.trainer_items.len(), 0, "the slot is spent");
    assert_eq!(b.enemy[0].mon.moves[0].1, pp, "item action spends no move PP");
    let heal = b.messages.iter().position(|m|m.contains("restored health!")).unwrap();
    let strike = b.messages.iter().position(|m|m.contains("CHARMANDER used SCRATCH!")).unwrap();
    assert!(heal < strike, "healing executes before the player's move");
    // 40 + 200 capped at 200, minus whatever the player's own strike took
    // afterwards in the same turn.
    assert!(
        b.enemy[0].mon.hp > 150,
        "…and it topped up (40 → {} of 200)",
        b.enemy[0].mon.hp
    );
    // The item is that battler's action: it never struck the player.
    assert_eq!(b.player[0].mon.hp, b.player[0].mon.max_hp, "the foe spent its turn");
}

/// The triggers are the single-battle ones: nothing happens while the
/// battler is healthy, and a statused one drinks the cure instead.
#[test]
fn healthy_foes_keep_their_items() {
    let d = dex();
    let c = chart();
    let mut b = board(&["HYPER_POTION"], 200, StatusCondition::None);
    resolve(&mut b, &d, &c);
    assert!(
        !b.messages.iter().any(|m| m.contains("HYPER POTION")),
        "no potion on a healthy battler ({:?})",
        b.messages
    );
    assert_eq!(b.trainer_items.len(), 1, "kept");
    // A poisoned battler drinks the FULL_HEAL (AI_ITEM_CURE_CONDITION).
    let mut b = board(&["FULL_HEAL"], 200, StatusCondition::Poison);
    resolve(&mut b, &d, &c);
    assert!(
        b.messages.iter().any(|m| m.contains("cured poison!")),
        "the cure page ({:?})",
        b.messages
    );
    assert_eq!(b.enemy[0].status, StatusCondition::None, "cured");
    assert_eq!(b.trainer_items.len(), 0);
}

/// The budget rule (`battle_ai_switch_items.c:578`) counts the living
/// party, and a spent slot never comes back.
#[test]
fn the_budget_rule_and_the_spent_slot_hold_in_doubles() {
    let d = dex();
    let c = chart();
    // Two items, two living foe battlers: `validMons(2) > (2-1)+1` is
    // false, so the second slot is reachable…
    let mut b = board(&["ANTIDOTE", "HYPER_POTION"], 40, StatusCondition::None);
    resolve(&mut b, &d, &c);
    assert!(
        b.messages.iter().any(|m| m.contains("HYPER POTION")),
        "slot 1 fires with a two-mon side ({:?})",
        b.messages
    );
    // …and once both are spent nothing more happens (the tray is empty).
    let mut b = board(&["POTION"], 40, StatusCondition::None);
    resolve(&mut b, &d, &c);
    assert_eq!(b.trainer_items.len(), 0);
    b.enemy[0].mon.hp = 10;
    b.messages.clear();
    resolve(&mut b, &d, &c);
    assert!(
        !b.messages.iter().any(|m| m.contains("POTION")),
        "an empty tray stays empty ({:?})",
        b.messages
    );
}

/// Each battler decides for itself: the hurt one drinks while its partner
/// keeps attacking.
#[test]
fn the_other_battler_still_acts() {
    let d = dex();
    let c = chart();
    let mut b = board(&["HYPER_POTION"], 40, StatusCondition::None);
    resolve(&mut b, &d, &c);
    // Slot 1 (the healthy partner) used its TACKLE — the doubles AI aims
    // at either living player battler, so either side may have taken it.
    let (h0, h1) = (b.player[0].mon.hp, b.player[1].mon.hp);
    assert!(
        h0 < b.player[0].mon.max_hp || h1 < b.player[1].mon.max_hp,
        "the partner's own action still landed ({h0}/{h1})"
    );
}
