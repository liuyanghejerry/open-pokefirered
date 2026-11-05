use super::*;

#[test]
fn ai_magnet_pull_checks_steel_and_both_field_bearers() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for species in ["MAGNETON", "MEOWTH"] {
        for bearer in 0..2 {
            let mut b = Battle::new_trainer(
                &d, vec![Mon::new(&d, "RATTATA", 30, &["TACKLE", "SPLASH"])],
                vec![Mon::new(&d, species, 30, &["TACKLE", "SPLASH"]), Mon::new(&d, "PIDGEY", 30, &["TACKLE", "SPLASH"])],
                "TESTER".into(), 558,
            );
            b.player.ability = None;
            b.enemy.ability = None;
            if bearer == 0 { b.player.ability = Some("MAGNET_PULL".into()); }
            else { b.enemy.ability = Some("MAGNET_PULL".into()); }
            b.enemy_perish = 1;
            let steps = b.plan_turn(&d, &c, "SPLASH");
            let switched = steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("switch out")));
            assert_eq!(switched, species != "MAGNETON", "{species}/{bearer}");
        }
    }
}
