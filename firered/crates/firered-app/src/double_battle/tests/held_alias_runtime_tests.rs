use super::*;

#[test]
fn owned_held_aliases_match_native_strikes_in_each_live_role() {
    let names = ["CHOICE_BAND", "MACHO_BRACE", "FOCUS_BAND", "BRIGHT_POWDER", "SCOPE_LENS", "SHELL_BELL", "KINGS_ROCK"];
    let mut dex = Pokedex::load();
    dex.set_preview_items(firered_data::ItemDb::with_overrides(names.iter().map(|name| {
        let mut row = firered_data::ItemDb::shared().get(name).unwrap().clone();
        row.name = format!("STUDIO_ALIAS_{name}"); row.behavior = Some((*name).into()); row
    })));
    let chart = TypeChart::load();
    for native in names {
        for position in 0..4 {
            let (side, slot) = battler_at(position);
            let run = |alias: bool| {
                let mon = Mon::new(&dex, "SNORLAX", 40, &["TACKLE"]);
                let mut b = DoubleBattle::new_trainer(&dex, &[mon.clone(), mon.clone()], "", "Preview", 0, vec![mon.clone(), mon], 7);
                let id = if alias { format!("STUDIO_ALIAS_{native}") } else { native.to_string() };
                for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                    actor.mon.hp = 500; actor.mon.max_hp = 1000; actor.mon.ability = None;
                    actor.mon.held_item = Some(id.clone());
                }
                let speed = b.eff_speed(side, slot);
                let action = Action { side, slot, move_name: "TACKLE".into(), target: slot, target_side: side.other(), is_switch: false, is_item: false, item: None };
                b.strike(&dex, &chart, &action, side.other(), slot, dex.move_("TACKLE").unwrap(), false);
                let hp: Vec<_> = b.player.iter().chain(b.enemy.iter()).map(|actor| actor.mon.hp).collect();
                (speed, hp, b.rng.state(), b.rng.calls())
            };
            assert_eq!(run(true), run(false), "held alias {native}, role {position}");
        }
    }
}
