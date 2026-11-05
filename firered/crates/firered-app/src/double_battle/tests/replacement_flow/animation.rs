//! Animation regression tests.

use super::*;

#[test]
fn double_focus_animation_uses_each_slot_and_waits_before_any_action() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for id in 0..4 { for speed in 0..3 {
        let mut b = fixture(); b.admit_test_enemy_bench(Vec::new()); b.messages.clear(); b.text_speed = speed;
        b.box_entry_t = BOX_ENTRY_FRAMES; b.party_tray = None;
        for actor_id in 0..4 {
            let (side, slot) = battler_at(actor_id);
            let species = ["SNORLAX", "PIDGEY", "SQUIRTLE", "CHARMANDER"][actor_id];
            let actor = b.battler_mut(side, slot);
            *actor = DoubleBattler::new(mon(&d, species, if actor_id == id { "FOCUS_PUNCH" } else { "SPLASH" }, 100));
            actor.mon.hp = 4000; actor.mon.max_hp = 4000; actor.mon.ability = None;
        }
        for slot in 0..2 {
            let mut action = assist_action(Side::Player); action.slot = slot;
            action.move_name = if slot * 2 == id { "FOCUS_PUNCH" } else { "SPLASH" }.into();
            b.pending[slot] = Some(action);
        }
        b.resolve_turn(&d, &c); b.phase = DPhase::Resolve;
        assert_eq!(b.messages.len(), 1); assert!(b.pending_turn.is_some());
        let mut queued = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        b.draw(&mut queued);
        let mut blank = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        crate::battle::blit_rgba(&mut blank, firered_data::battle_bg::textbox_frame(), 240, 160, 0, 0);
        assert_eq!(&queued.data[112*240*4..], &blank.data[112*240*4..], "queued setup must not flash its full caption");
        let hp: Vec<_> = (0..4).map(|i| { let (s, p) = battler_at(i); b.battler(s, p).mon.hp }).collect();
        let pp: Vec<_> = (0..4).map(|i| { let (s, p) = battler_at(i); b.battler(s, p).mon.moves.clone() }).collect();
        let rng = (b.rng.state(), b.rng.calls());
        b.take_sfx_requests();
        let mut press = InputState::new(); press.press(GbButton::A);
        b.update_ui(&d, &c, &press);
        assert!(b.focus_page.as_ref().unwrap().phase == FocusSetupPhase::Clear);
        assert!(!b.page(), "manual page cannot bypass the live setup");
        let mut saw_energy = false; let mut saw_shake = false; let mut saw_red = false;
        let mut sounds = Vec::new(); let mut checked_spawns = false; let mut text_eos = false;
        let mut wait_callbacks = 0;
        let mut captured = false;
        for _ in 0..2000 {
            if b.focus_events.is_empty() { break; }
            assert_eq!((b.rng.state(), b.rng.calls()), rng);
            for i in 0..4 {
                let (side, slot) = battler_at(i); let actor = b.battler(side, slot);
                assert_eq!(actor.mon.hp, hp[i]); assert_eq!(actor.mon.moves, pp[i]);
            }
            if let Some(page) = &b.focus_page {
                assert_eq!((page.side, page.slot), battler_at(id));
                if page.phase == FocusSetupPhase::Animation {
                    let centers = [(32, 80), (200, 40), (90, 88), (152, 32)];
                    let anchor = page.anim.anchor(crate::move_anim::ANIM_ATTACKER);
                    assert_eq!((anchor.coord_x(), anchor.coord_y()), centers[id]);
                    saw_energy |= !page.anim.sprites().is_empty();
                    saw_shake |= page.anim.drawn_battler_offset(id) != (0, 0);
                    if let Some(fade) = page.anim.script_fade() {
                        saw_red |= fade.target5() == [31, 0, 0] && fade.battler_coeff(id) > 0;
                    }
                }
                if page.phase == FocusSetupPhase::AnimationController {
                    let energy: Vec<_> = page.anim.spawn_log.iter().filter(|record| record.name == "gEndureEnergySpriteTemplate").collect();
                    assert_eq!(energy.len(), 15, "three native EndureEffect calls");
                    assert!(page.anim.spawn_log.iter().all(|record| !record.default_lifetime));
                    checked_spawns = true;
                }
                if page.phase == FocusSetupPhase::Text && page.printer.typed() {
                    if text_eos { wait_callbacks += 1; } else { text_eos = true; }
                }
                if page.phase == FocusSetupPhase::CallbackPop {
                    assert_eq!(wait_callbacks, 65, "controller + waitmessage 64 before end2; NEW cannot shorten them");
                }
            }
            if b.focus_anim().is_some_and(|(_, anim)| !anim.sprites().is_empty()) {
                let mut frame = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
                b.draw(&mut frame);
                if speed == 2 && !captured && b.focus_anim().is_some_and(|(page, anim)| {
                    anim.script_fade().is_some_and(|fade| fade.battler_coeff(battler_index(page.side,page.slot)) >= 6)
                }) {
                    if let Some(directory) = std::env::var_os("FIRERED_FOCUS_CAPTURE_DIR") {
                        let directory = std::path::PathBuf::from(directory);
                        std::fs::create_dir_all(&directory).unwrap();
                        frame.save_png(&directory.join(format!("slot-{id}.png"))).unwrap();
                    }
                    captured = true;
                }
                let mut plain = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
                let page = b.focus_page.take().unwrap(); b.draw(&mut plain); b.focus_page = Some(page);
                assert_ne!(&frame.data[..112*240*4], &plain.data[..112*240*4]);
            }
            b.update_ui(&d, &c, &press);
            sounds.extend(b.take_sfx_requests());
        }
        assert!(b.focus_events.is_empty()); assert!(b.focus_page.is_none());
        assert!(saw_energy && saw_shake && saw_red && checked_spawns && text_eos);
        let dragon = firered_data::sfx::id_of("SE_M_DRAGON_RAGE").unwrap();
        let setup: Vec<_> = sounds.iter().filter(|sound| sound.id == dragon).collect();
        assert_eq!(setup.len(), 1); assert_eq!(setup[0].pan, Some(if id % 2 == 0 { -64 } else { 63 }));
        assert!(!sounds.iter().any(|sound| sound.id == firered_data::sfx::SE_SELECT));
        assert!(b.messages.iter().any(|text| text.contains("used FOCUS PUNCH")));
    } }
}

#[test]
fn double_focus_substitute_skips_general_animation_but_keeps_text_and_wait() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for id in 0..4 {
        let mut b = fixture(); b.messages.clear(); b.phase = DPhase::Resolve;
        let (side, slot) = battler_at(id);
        b.battler_mut(side, slot).sub_hp = 40;
        b.messages.push(format!("{} is tightening\nits focus!", b.prefixed_battler_name(side, slot)));
        b.focus_events.push((0, side, slot)); b.take_sfx_requests();
        b.update_ui(&d, &c, &InputState::new());
        for _ in 0..3 { b.update_ui(&d, &c, &InputState::new()); }
        assert!(b.focus_page.as_ref().unwrap().phase == FocusSetupPhase::RegisterText);
        b.update_ui(&d, &c, &InputState::new());
        assert!(b.focus_page.as_ref().unwrap().phase == FocusSetupPhase::Text);
        for _ in 0..1000 {
            if b.focus_events.is_empty() { break; }
            if let Some(page) = &b.focus_page {
                assert!(page.anim.spawn_log.is_empty()); assert_eq!(page.anim.frame, 0);
                assert!(!matches!(page.phase, FocusSetupPhase::Animation | FocusSetupPhase::AnimationController));
            }
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(b.focus_events.is_empty()); assert!(b.take_sfx_requests().is_empty());
        assert_eq!(b.battler(side, slot).sub_hp, 40);
    }
}
