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
