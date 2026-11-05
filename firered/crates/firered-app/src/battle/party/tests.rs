//! Standalone callers drive the same menu callbacks through ordinary input.
use super::*;
use dotzuki_renderer::input::GbButton;

pub(in crate::battle) fn wait(
    b: &mut Battle,
    d: &Pokedex,
    c: &TypeChart,
    ready: impl Fn(&Battle) -> bool,
) {
    for _ in 0..1200 {
        if ready(b) {
            return;
        }
        b.update(d, c, &InputState::new());
    }
    panic!(
        "single party callback stalled: {:?}",
        b.single_party_debug()
    );
}
pub(in crate::battle) fn tap(b: &mut Battle, d: &Pokedex, c: &TypeChart, key: GbButton) {
    let mut input = InputState::new();
    input.press(key);
    b.update(d, c, &input);
    b.update(d, c, &InputState::new());
}
pub(in crate::battle) fn choose(b: &mut Battle, d: &Pokedex, c: &TypeChart, target: usize) {
    wait(b, d, c, |b| {
        b.single_party_debug()
            .is_some_and(|v| v["phase"] == "Picking")
    });
    for _ in 0..8 {
        let cursor = b.debug_switch_cursor();
        if cursor == target {
            break;
        }
        tap(
            b,
            d,
            c,
            if cursor < target {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    assert_eq!(b.debug_switch_cursor(), target);
    tap(b, d, c, GbButton::A);
    tap(b, d, c, GbButton::A);
    wait(b, d, c, |b| b.single_party_debug().is_none());
}

#[test]
fn single_party_binding_takes_precedence_and_baton_pass_has_no_cancel_or_trap_refusal() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for baton in [false, true] {
        let mut b = Battle::new(
            &d,
            vec![
                Mon::new(&d, "PIKACHU", 20, &["BATON_PASS"]),
                Mon::new(&d, "SQUIRTLE", 20, &["SPLASH"]),
            ],
            "WOBBUFFET",
            20,
            10,
        );
        b.player_locked = true;
        b.enemy.ability = Some("SHADOW_TAG".into());
        if baton {
            b.script = vec![Step::ChooseBatonPass { player: true }];
            b.script_pos = 0;
        }
        b.phase = BattlePhase::SwitchMenu;
        b.open_single_party();
        wait(&mut b, &d, &c, |b| {
            b.single_party_debug().unwrap()["phase"] == "Picking"
        });
        if baton {
            tap(&mut b, &d, &c, GbButton::B);
            assert_eq!(b.single_party_debug().unwrap()["phase"], "Picking");
        }
        tap(&mut b, &d, &c, GbButton::Down);
        tap(&mut b, &d, &c, GbButton::A);
        tap(&mut b, &d, &c, GbButton::A);
        if baton {
            assert_eq!(b.single_party_debug().unwrap()["response"], "Member(1)");
        } else {
            assert_eq!(
                b.debug_switch_msg(),
                Some("PIKACHU can't be switched\nout!")
            );
            assert_eq!(b.single_party_debug().unwrap()["refusal"], true);
        }
    }
}

#[test]
fn single_party_with_one_mon_has_summary_only_and_the_original_cancel_prompt() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = Battle::new(
        &d,
        vec![Mon::new(&d, "PIKACHU", 20, &["SPLASH"])],
        "PIDGEY",
        3,
        10,
    );
    b.phase = BattlePhase::SwitchMenu;
    b.open_single_party();
    wait(&mut b, &d, &c, |b| {
        b.single_party_debug().unwrap()["phase"] == "Picking"
    });
    tap(&mut b, &d, &c, GbButton::A);
    assert_eq!(
        b.single_party_debug().unwrap()["video"]["menus"]["action"],
        serde_json::json!([1, 0])
    );
    tap(&mut b, &d, &c, GbButton::A);
    wait(&mut b, &d, &c, |b| {
        b.single_party_debug().unwrap()["summary"]["ready"] == true
    });
    assert!(b.single_party_debug().unwrap()["response"].is_null());
}
