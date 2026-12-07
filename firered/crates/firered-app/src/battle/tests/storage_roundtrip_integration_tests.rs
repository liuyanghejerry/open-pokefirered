use super::*;
use crate::summary::sprites::PortraitClock;

fn mon(species: &str) -> Mon {
    Mon::new(Pokedex::shared(), species, 20, &["TACKLE", "GROWL"])
}

fn press(button: GbButton) -> InputState {
    let mut input = InputState::new();
    input.press(button);
    input
}

#[test]
fn roundtrip_capture_commits_each_ball_before_animation_and_preserves_transform_owner() {
    let balls = ["MASTER_BALL", "ULTRA_BALL", "GREAT_BALL", "POKE_BALL",
        "SAFARI_BALL", "NET_BALL", "DIVE_BALL", "NEST_BALL", "REPEAT_BALL",
        "TIMER_BALL", "LUXURY_BALL", "PREMIER_BALL"];
    for (index, ball) in balls.into_iter().enumerate() {
        for transformed in [false, true] {
            let mut battle = Battle::new(Pokedex::shared(), vec![mon("CHARMANDER")], "PIDGEY", 5, 7);
            if transformed {
                battle.enemy_transform_original = Some(Box::new(Mon::new(Pokedex::shared(), "DITTO", 5, &["TRANSFORM"])));
                battle.enemy = mon("CHARIZARD");
                battle.enemy_transformed = true;
                battle.enemy.hp = 7;
                battle.enemy_status = StatusCondition::Poison;
                battle.enemy.held_item = Some("ORAN_BERRY".to_owned());
            }
            battle.start_ball_anim(ball.to_owned(), firered_data::CatchOutcome::Caught, index == 4, false);
            assert!(battle.ball_anim.is_some(), "capture metadata exists before animation completes");
            assert_eq!(battle.enemy.pokeball, index as u8 + 1);
            assert_eq!(battle.enemy_party_mon().pokeball, index as u8 + 1);
            let expected_caught = battle.enemy_party_mon();
            if transformed {
                assert_eq!(expected_caught.species, "DITTO");
                assert_eq!(expected_caught.moves.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["TRANSFORM"]);
                assert_eq!(expected_caught.hp, 7);
                assert_eq!(expected_caught.status, Some(StatusCondition::Poison));
                assert_eq!(expected_caught.held_item.as_deref(), Some("ORAN_BERRY"));
            }
            battle.finish_ball_throw(Pokedex::shared());
            assert_eq!(battle.caught.as_ref().unwrap(), &expected_caught);
        }
        let mut battle = Battle::new(Pokedex::shared(), vec![mon("CHARMANDER")], "PIDGEY", 5, 7);
        battle.enemy.pokeball = 12;
        battle.start_ball_anim(ball.to_owned(), firered_data::CatchOutcome::BrokeOut(1), false, false);
        assert_eq!(battle.enemy.pokeball, 12, "failed throws do not change provenance");
    }
}

#[test]
fn roundtrip_summary_normal_generic_and_details_each_animate_portrait_once() {
    let current = mon("CHARMANDER");
    let refs = [&current];
    let mut menu = StartMenu::new(1, true);
    menu.state = MenuState::Summary;
    let mut sfx = crate::sfx::SfxBus::new();
    let mut expected = PortraitClock::for_mon(&current);
    // The first bounce is still active while Generic owns the callback.
    for (button, callbacks) in [(None, 3), (Some(GbButton::Right), 1), (None, 40)] {
        for tick in 0..callbacks {
            let input = if tick == 0 { button.map(press).unwrap_or_default() } else { InputState::new() };
            menu.update_normal_summary(&input, &refs, &mut sfx);
            expected.tick();
            assert_eq!(menu.summary_portrait_clock, Some(expected), "button {button:?}, tick {tick}");
        }
    }
    // Start a fresh portrait so a double tick during the details transition
    // cannot be hidden by an already completed two-bounce callback.
    menu = StartMenu::new(1, true);
    menu.state = MenuState::Summary;
    menu.summary_page = crate::summary::Page::Moves;
    expected = PortraitClock::for_mon(&current);
    for (button, callbacks) in [(Some(GbButton::A), 1), (None, 12),
        (Some(GbButton::B), 1), (None, 28)] {
        for tick in 0..callbacks {
            let input = if tick == 0 { button.map(press).unwrap_or_default() } else { InputState::new() };
            menu.update_normal_summary(&input, &refs, &mut sfx);
            expected.tick();
            assert_eq!(menu.summary_portrait_clock, Some(expected), "details button {button:?}, tick {tick}");
        }
    }
}

#[test]
fn roundtrip_summary_setup_member_destroy_recreate_and_exit_respect_sprite_lifetime() {
    let a = mon("CHARMANDER");
    let b = mon("POLIWAG");
    let refs = [&a, &b];
    let mut menu = StartMenu::new(1, true);
    menu.state = MenuState::Summary;
    menu.field_summary_flow = Some(FieldSummaryFlow::Setup(crate::summary_transition::SummarySetup::new(false)));
    let mut sfx = crate::sfx::SfxBus::new();
    for _ in 0..100 {
        if matches!(menu.field_summary_flow, Some(FieldSummaryFlow::EnterStart)) { break; }
        assert!(menu.update_field_summary_flow(&refs, &mut sfx));
        if let Some(clock) = menu.summary_portrait_clock { assert_eq!(clock, PortraitClock::for_mon(&a)); }
    }
    assert!(matches!(menu.field_summary_flow, Some(FieldSummaryFlow::EnterStart)));
    let mut expected = PortraitClock::for_mon(&a);
    for _ in 0..100 {
        if menu.field_summary_flow.is_none() { break; }
        menu.update_field_summary_flow(&refs, &mut sfx);
        expected.tick();
        assert_eq!(menu.summary_portrait_clock, Some(expected));
    }
    assert!(menu.field_summary_flow.is_none());
    menu.update_normal_summary(&press(GbButton::Down), &refs, &mut sfx);
    expected.tick();
    assert_eq!(menu.summary_portrait_clock, Some(expected), "inserted member task animates only once");
    for _ in 1..=10 {
        menu.update_field_summary_flow(&refs, &mut sfx);
        assert!(menu.summary_portrait_clock.is_none(), "destroyed sprite has no callback");
    }
    let mut second = PortraitClock::for_mon(&b);
    menu.update_field_summary_flow(&refs, &mut sfx); second.tick();
    assert_eq!(menu.summary_portrait_clock, Some(second), "recreated sprite animates in same callback");
    menu.update_field_summary_flow(&refs, &mut sfx); second.tick();
    assert_eq!(menu.summary_portrait_clock, Some(second));
    assert!(menu.field_summary_flow.is_none());
    menu.update_normal_summary(&press(GbButton::B), &refs, &mut sfx);
    for _ in 0..100 {
        menu.update_field_summary_flow(&refs, &mut sfx);
        if matches!(menu.field_summary_flow, Some(FieldSummaryFlow::PartyReturn)) { break; }
    }
    assert!(matches!(menu.field_summary_flow, Some(FieldSummaryFlow::PartyReturn)));
    assert!(menu.summary_portrait_clock.is_none());
}

#[test]
fn roundtrip_summary_projects_species_name_low_ot_id_and_nidoran_gender() {
    let mut current = mon("NIDORAN_F");
    current.ot_id = 0xabcdef12;
    current.nickname = "NIDORAN♀".to_owned();
    let menu = StartMenu::new(1, true);
    let text = menu.summary_text(Some(&current), "RED", current.ot_id);
    assert_eq!(text.ot_id, 0xef12);
    assert_eq!(text.species_name, "NIDORAN♀");
    assert_eq!(text.female, None);
    current.nickname = "FLOWER".to_owned();
    let text = menu.summary_text(Some(&current), "RED", current.ot_id);
    assert_eq!(text.name, "FLOWER");
    assert_eq!(text.species_name, "NIDORAN♀");
    assert_eq!(text.female, Some(true));
}
