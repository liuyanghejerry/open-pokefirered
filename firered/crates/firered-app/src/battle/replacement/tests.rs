use super::*;
use crate::battle::party::tests::{choose, tap};
use dotzuki_renderer::input::GbButton;
use firered_data::TypeChart;

mod entry;
mod immunity;
mod items;
mod attacker_item;
mod damage;
mod tail;
mod faint_prompt;
mod shift;

fn battle(dex: &Pokedex) -> Battle {
    let make = |name| Mon::new(dex, name, 30, &["SPLASH"]);
    let mut b = Battle::new_trainer(
        dex,
        vec![make("EEVEE"), make("PIKACHU")],
        vec![make("MAGIKARP"), make("RATTATA")],
        "TRAINER".into(),
        15,
    );
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy.ability = Some("SWIFT_SWIM".into());
    b.anim_on = false;
    b.battle_style_set = true; // tests of mandatory switch mechanics select SET
    b.text_speed = 2;
    b.phase = BattlePhase::Menu;
    b.record_single_switch_hp();
    b
}

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, frame: usize) {
    let mut input = InputState::new();
    if frame % 2 == 0 {
        input.press(GbButton::A);
    }
    b.update(d, c, &input);
}

#[test]
fn single_switch_keeps_outgoing_until_data_ack_and_plays_real_recall_with_animations_off() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = battle(&d);
    b.player.ability = Some("NATURAL_CURE".into());
    b.player_status = StatusCondition::Poison;
    let incoming_hp = b.party[1].hp;
    tap(&mut b, &d, &c, GbButton::Down);
    tap(&mut b, &d, &c, GbButton::A);
    choose(&mut b, &d, &c, 1);
    let mut recalled = false;
    let mut packet = false;
    let mut ball = false;
    let mut installed = false;
    for frame in 0..4000 {
        if let Some(r) = &b.single_replacement.active {
            if r.reason == Reason::Switch {
                let native = &b.native_sendout.as_ref().unwrap().owner;
                if r.phase == Phase::WaitReturn {
                    assert_eq!(b.player.species, "EEVEE");
                    assert_eq!(b.player_status, StatusCondition::None);
                    recalled |= native.state.recall.is_some();
                }
                if r.phase == Phase::DataUpdate && !packet {
                    assert_eq!(b.player.species, "EEVEE");
                    assert_eq!(r.packet.as_ref().unwrap().hp, incoming_hp);
                    // A response is not reread at DataUpdate. This controlled
                    // controller test changes the source after its ack only.
                    b.party[1].hp = 1;
                    packet = true;
                }
                if r.phase == Phase::PrintIncoming {
                    assert_eq!(b.player.species, "PIKACHU");
                    assert_eq!(b.player.hp, incoming_hp);
                    installed = true;
                }
                ball |= native.state.health[0].ball_active;
            }
        }
        if installed && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, &d, &c, frame);
    }
    assert!(
        recalled && packet && ball && installed,
        "recall={recalled} packet={packet} ball={ball} installed={installed}"
    );
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.origin, [1, 0]);
    assert_eq!(b.party[1].status, None);
}

#[test]
fn fainted_single_replacement_never_recalls_or_natural_cures_the_outgoing_mon() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = battle(&d);
    b.player.hp = 0;
    b.player.ability = Some("NATURAL_CURE".into());
    b.player_status = StatusCondition::Poison;
    b.play_steps(vec![
        Step::ReplaceSingleFainted {
            player: true,
            slot: 1,
        },
        Step::SingleReplacementEntry { player: true },
    ]);
    let mut ball = false;
    for frame in 0..3000 {
        if let Some(native) = &b.native_sendout {
            assert!(native.owner.state.recall.is_none());
            ball |= native.owner.state.health[0].ball_active;
        }
        if b.player.species == "PIKACHU" && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, &d, &c, frame);
    }
    assert!(ball && matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.party[1].hp, 0);
    assert_eq!(b.party[1].status, Some(StatusCondition::Poison));
}

#[test]
fn opponent_single_switch_waits_for_summary_and_native_sendout() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = battle(&d);
    b.play_steps(vec![
        Step::PrintSingleSwitchOut { player: false },
        Step::ExecuteEnemySwitch { slot: 0 },
    ]);
    let mut recall = false;
    let mut summary = false;
    let mut ball = false;
    for frame in 0..4000 {
        if let Some(native) = &b.native_sendout {
            recall |= native.owner.state.recall.is_some();
            summary |= native.owner.state.health[1].party_summary_shown;
            ball |= native.owner.state.health[1].ball_active;
        }
        if b.enemy.species == "RATTATA" && matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, &d, &c, frame);
    }
    assert!(recall && summary && ball);
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.enemy_slot, 1);
    assert_eq!(b.enemy_queue[0].species, "MAGIKARP");
    assert!(b
        .take_single_replacement_seen()
        .iter()
        .any(|(name, _)| name == "RATTATA"));
}

#[test]
fn switch_captions_use_opposing_hp_and_original_u8_recall_threshold() {
    let d = Pokedex::load();
    let mut b = battle(&d);
    b.single_replacement.hp_on_switchout[1] = 100;
    for (hp, text) in [
        (100, "that's enough"),
        (85, "come back"),
        (50, "OK!"),
        (20, "good!"),
    ] {
        b.enemy.hp = hp;
        assert!(b.single_recall_caption(true).contains(text));
    }
    b.single_replacement.hp_on_switchout[1] = 256;
    assert!(b.single_recall_caption(true).contains("that's enough"));
    b.enemy.max_hp = 100;
    for (hp, text) in [
        (100, "Go!"),
        (65, "Do it!"),
        (30, "Go for it"),
        (9, "Your foe's weak"),
        (0, "Go!"),
    ] {
        b.enemy.hp = hp;
        assert!(b.single_incoming_caption(true).contains(text));
    }
}
