use super::*;

fn catalog(names: &[&str]) -> Pokedex {
    let mut dex = Pokedex::load();
    let items = names.iter().map(|name| {
        let mut row = firered_data::ItemDb::shared().get(name).unwrap().clone();
        row.name = format!("STUDIO_ALIAS_{name}");
        row.behavior = Some((*name).to_string());
        row
    });
    dex.set_preview_items(firered_data::ItemDb::with_overrides(items));
    dex
}

#[test]
fn owned_held_aliases_keep_native_damage_pp_locks_and_rng() {
    let names = ["CHOICE_BAND", "QUICK_CLAW", "FOCUS_BAND", "BRIGHT_POWDER", "SCOPE_LENS", "SHELL_BELL"];
    let dex = catalog(&names);
    let chart = TypeChart::load();
    for native in names {
        let run = |alias: bool| {
            let mut b = Battle::new(&dex, vec![Mon::new(&dex, "SNORLAX", 40, &["TACKLE", "GROWL"])], "SNORLAX", 40, 7);
            let id = if alias { format!("STUDIO_ALIAS_{native}") } else { native.to_string() };
            for mon in [&mut b.player, &mut b.enemy] {
                mon.max_hp = 1000; mon.hp = 500; mon.ability = None;
                mon.held_item = Some(id.clone());
            }
            b.player.speed = 999; b.enemy.speed = 1;
            b.enemy_status = StatusCondition::Sleep(3);
            let _ = b.plan_turn(&dex, &chart, "TACKLE");
            let first = (b.player.hp, b.enemy.hp, b.player.moves.clone(), b.player_choiced.clone(), b.rng.state(), b.rng.calls());
            let _ = b.plan_turn(&dex, &chart, "GROWL");
            (first, b.player.hp, b.enemy.hp, b.player.moves, b.player_choiced, b.rng.state(), b.rng.calls())
        };
        assert_eq!(run(true), run(false), "held alias {native}");
    }
    assert!(firered_data::ItemDb::shared().get("STUDIO_ALIAS_CHOICE_BAND").is_none());
}

#[test]
fn owned_berry_aliases_use_native_effects_but_consume_the_actual_id() {
    let names = ["ORAN_BERRY", "CHERI_BERRY", "LEPPA_BERRY", "FIGY_BERRY", "LIECHI_BERRY", "STARF_BERRY"];
    let dex = catalog(&names);
    for native in names {
        let run = |alias: bool| {
            let mut b = Battle::new(&dex, vec![Mon::new(&dex, "SNORLAX", 40, &["TACKLE"])], "RATTATA", 40, 7);
            let id = if alias { format!("STUDIO_ALIAS_{native}") } else { native.to_string() };
            b.player.held_item = Some(id.clone()); b.player.hp = 20; b.player.max_hp = 100;
            b.player.moves[0].1 = 0; b.player_status = StatusCondition::Paralysis;
            b.ent_items(true, false, &mut Vec::new());
            assert!(b.player.held_item.is_none(), "{native} triggers");
            assert_eq!(b.player_last_consumed.as_deref(), Some(id.as_str()));
            (b.player.hp, b.player_status, b.player_stages, b.player.moves, b.player_confusion, b.rng.state(), b.rng.calls())
        };
        assert_eq!(run(true), run(false), "berry alias {native}");
    }
}

#[test]
fn enigma_berry_dynamic_effects_params_transfer_gates_and_intimidate_stat_anim() {
    use firered_data::battle::{exp_awards, steal_item_check, trick_item_check, TrickItemCheck};
    use firered_data::enigma_berry::EnigmaBerry;

    let dex = Pokedex::load();
    let chart = TypeChart::load();

    // 1. Custom HOLD_EFFECT_RESTORE_HP (1) with param 45 heals 45 HP, prints custom name, and preserves ENIGMA_BERRY identity for Recycle.
    let heal_berry = EnigmaBerry::new_custom("NUTPEA", 1, 45);
    let mut b = Battle::new(&dex, vec![Mon::new(&dex, "SNORLAX", 40, &["TACKLE"])], "RATTATA", 40, 7);
    b.player.held_item = Some("ENIGMA_BERRY".into());
    b.party[0].held_item = Some("ENIGMA_BERRY".into());
    b.set_enigma_berry(Some(heal_berry));
    b.player.max_hp = 120;
    b.player.hp = 40;
    let mut steps = Vec::new();
    b.ent_items(true, false, &mut steps);
    assert_eq!(b.player.hp, 85, "custom holdEffectParam=45 restored 45 HP");
    assert!(b.player.held_item.is_none());
    assert_eq!(b.player_last_consumed.as_deref(), Some("ENIGMA_BERRY"));
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("NUTPEA BERRY"))));

    // 2. Custom HOLD_EFFECT_FOCUS_BAND (39) with param 100 survives lethal damage deterministically.
    let band_berry = EnigmaBerry::new_custom("GUARD", 39, 100);
    let mut b2 = Battle::new(&dex, vec![Mon::new(&dex, "RATTATA", 5, &["SPLASH"])], "SNORLAX", 50, 19);
    b2.player.held_item = Some("ENIGMA_BERRY".into());
    b2.party[0].held_item = Some("ENIGMA_BERRY".into());
    b2.set_enigma_berry(Some(band_berry));
    b2.enemy.moves = vec![("SWIFT".into(), 20)];
    let _ = b2.plan_turn(&dex, &chart, "SPLASH");
    assert_eq!(b2.player.hp, 1, "100% Focus Band Enigma Berry hung on at 1 HP");
    assert_eq!(b2.player.held_item.as_deref(), Some("ENIGMA_BERRY"));

    // 3. Trick / Thief / Covet still refuse ENIGMA_BERRY even when mapped to CHOICE_BAND, while Exp. Share works on bench.
    let choice_berry = EnigmaBerry::new_custom("BANDED", 29, 0);
    let mut holder = Mon::new(&dex, "SNORLAX", 30, &["TACKLE"]);
    holder.held_item = Some("ENIGMA_BERRY".into());
    holder.bind_enigma_berry(Some(std::sync::Arc::new(choice_berry)));
    assert_eq!(holder.held_behavior(), Some("CHOICE_BAND"));
    let thief = Mon::new(&dex, "MEOWTH", 30, &["THIEF"]);
    assert_eq!(trick_item_check(&holder, &thief), TrickItemCheck::Failed);
    assert_eq!(steal_item_check(&thief, &holder), TrickItemCheck::Failed);

    let share_berry = EnigmaBerry::new_custom("SHARER", 25, 0);
    let lead = Mon::new(&dex, "CHARMANDER", 10, &["SCRATCH"]);
    let mut bench = Mon::new(&dex, "SQUIRTLE", 10, &["TACKLE"]);
    bench.held_item = Some("ENIGMA_BERRY".into());
    bench.bind_enigma_berry(Some(std::sync::Arc::new(share_berry)));
    let awards = exp_awards(&[lead, bench], 100, &[0], false);
    assert_eq!(awards.len(), 2, "bench Enigma Berry with HOLD_EFFECT_EXP_SHARE receives EXP");

    // 4. Single-battle Intimidate emits PlayStatChangeAnim (arg 22) when dropping Attack, and skips behind Substitute.
    let mut bi = Battle::new(&dex, vec![Mon::new(&dex, "TAUROS", 30, &["TACKLE"])], "PIDGEY", 10, 3);
    let mut init_steps = Vec::new();
    bi.single_initial_effects(2, [true, false], &mut init_steps);
    assert!(init_steps.iter().any(|s| matches!(s, Step::PlayStatChangeAnim { target_is_player: false, arg: 22, .. })));
    let mut bi_sub = Battle::new(&dex, vec![Mon::new(&dex, "TAUROS", 30, &["TACKLE"])], "PIDGEY", 10, 3);
    bi_sub.enemy_sub = 10;
    let mut sub_steps = Vec::new();
    bi_sub.single_initial_effects(2, [true, false], &mut sub_steps);
    assert!(!sub_steps.iter().any(|s| matches!(s, Step::PlayStatChangeAnim { .. })));
}
