use super::*;

#[test]
fn trainer_card_pending_palette_transfer_is_not_a_second_frame_advance() {
    let mut card = TrainerCard::new(CardData::default());
    card.begin_fade(16, 0);
    assert_eq!(card.fade.as_ref().unwrap().bg_coeff(), 16);
    assert!(!card.palette_transfer_pending);
    card.update_fade();
    assert!(card.palette_transfer_pending);
    let before = card.fade.as_ref().unwrap().bg_coeff();
    card.update_fade();
    assert_eq!(card.fade.as_ref().unwrap().bg_coeff(), before);
    card.vblank_enabled = true;
    card.vblank();
    assert!(!card.palette_transfer_pending);
    card.update_fade();
    assert_eq!(card.fade.as_ref().unwrap().bg_coeff(), 14);
}

fn input(keys: u16) -> InputState {
    let mut input = InputState::new();
    input.begin_frame();
    input.set_from_bitmask(keys);
    input
}

/// Replays every granted callback and its explicit VBlank from the original
/// full task.c linked scheduler, trainer_card.c owner and palette.c software
/// functions. The source graphics/text bytes are the independent render
/// oracle's responsibility, rather than a second Rust implementation here.
#[test]
fn trainer_card_original_c_all_15564_callbacks_and_320_scanline_values() {
    let trace = include_str!("../../../../../assets/recreation-trainer-card/oracle/controller-host-002/trace-1.csv");
    let mut owner = TrainerCard::new(CardData::default());
    let (mut current_case, mut help, mut last_sound, mut sounds, mut returned) =
        (-1, 0u16, 0u16, 0usize, 0usize);
    let mut rows = 0;
    for line in trace.lines().skip(1) {
        let v: Vec<i64> = line.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(v.len(), 372);
        if current_case != v[0] {
            current_case = v[0];
            let mut data = CardData::default();
            data.female = current_case >= 30;
            data.stars = 4;
            owner = TrainerCard::new(data);
            owner.controlled_dma_busy = if (current_case / 5) % 2 != 0 { 2 } else { 0 };
            help = 0;
            last_sound = 0;
            sounds = 0;
            returned = 0;
        }
        owner.tick(&input(v[2] as u16), v[3] as u64);
        for effect in owner.take_effects() {
            match effect {
                Effect::HelpContext(n) => help = n,
                Effect::PlaySe(n) => {
                    last_sound = n;
                    sounds += 1;
                }
                Effect::ReturnToField => returned += 1,
            }
        }
        owner.vblank();
        let check = |column: usize, actual: i64| {
            assert_eq!(
                actual, v[column],
                "C case{} frame{} column{}",
                v[0], v[1], column
            );
        };
        check(
            4,
            match owner.callback {
                Callback::Init(_) => 0,
                Callback::Main => 1,
                Callback::Done => 2,
            },
        );
        if let Callback::Init(n) = owner.callback {
            check(5, n.into());
        }
        check(6, owner.main_state.into());
        check(7, owner.print_state.into());
        check(8, owner.gfx_load_state.into());
        check(9, owner.bg_pal_load_state.into());
        check(10, owner.flip_draw_state.into());
        check(11, owner.on_back.into());
        check(12, owner.flip.map_or(-1, |f| i64::from(f.state)));
        check(13, owner.flip.map_or(-1, |f| i64::from(f.top)));
        check(14, owner.card_top.into());
        check(15, owner.flip_blend_y.into());
        if owner.gpu_enabled {
            check(16, owner.win0_v[0].into());
            check(17, owner.win0_v[1].into());
        }
        check(18, owner.allow_dma_copy.into());
        check(
            19,
            owner
                .bg_visible
                .iter()
                .enumerate()
                .fold(0, |mask, (n, &on)| mask | if on { 1 << n } else { 0 }),
        );
        check(20, owner.vblank_enabled.into());
        check(21, owner.hblank_enabled.into());
        check(22, owner.colon_timer.into());
        check(23, owner.colon_invisible.into());
        check(24, owner.colon_need_draw.into());
        check(25, owner.vblanks as i64);
        check(26, owner.palette_calls as i64);
        check(
            27,
            owner.fade.as_ref().is_some_and(PaletteFade::active).into(),
        );
        check(28, owner.fade.as_ref().map_or(0, PaletteFade::y).into());
        check(29, owner.next_obj.into());
        check(30, owner.palette_selected.into());
        check(31, owner.palette_transfer_pending.into());
        check(
            32,
            owner.fade.as_ref().map_or(0, PaletteFade::bg_coeff).into(),
        );
        check(
            33,
            owner.fade.as_ref().map_or(0, PaletteFade::obj_coeff).into(),
        );
        check(34, owner.visible_palette.into());
        check(
            35,
            owner
                .body
                .map_or(0, |s| if s == Side::Front { 1 } else { 2 }),
        );
        check(36, owner.background.into());
        check(
            37,
            match owner.bg3 {
                Bg3Content::Empty => 0,
                Bg3Content::Front {
                    stars_badges: false,
                    ..
                } => 1,
                Bg3Content::Back => 2,
                Bg3Content::Front {
                    stars_badges: true, ..
                } => 3,
            },
        );
        check(
            38,
            owner
                .text
                .map_or(0, |t| if t.side == Side::Front { 1 } else { 2 }),
        );
        if let Some(t) = owner.text.filter(|t| t.side == Side::Front) {
            check(39, t.hours.into());
            check(40, t.minutes.into());
            check(41, t.colon_visible.into());
        }
        check(42, help.into());
        check(43, last_sound.into());
        check(44, sounds as i64);
        assert_eq!(
            returned,
            usize::from(v[4] == 2),
            "one dispatch effect at C close case{} frame{}",
            v[0],
            v[1]
        );
        check(46, owner.dma_queries as i64);
        check(
            47,
            owner
                .fade
                .as_ref()
                .is_some_and(|f| f.active() && f.finishing())
                .into(),
        );
        if let Some(f) = &owner.fade {
            check(49, f.target().into());
        }
        for i in 0..160 {
            check(52 + i, owner.scanlines_cpu[i].into());
            check(212 + i, owner.scanlines_displayed[i].into());
        }
        rows += 1;
    }
    assert_eq!(rows, 15_564);
    assert_eq!(current_case, 59);
    assert_eq!(owner.callback, Callback::Done);
}

fn ready_card() -> TrainerCard {
    let mut card = TrainerCard::new(CardData::default());
    for frame in 0..200 {
        card.tick(&input(0), frame);
        card.vblank();
        if card.input_ready() {
            return card;
        }
    }
    panic!("source local card did not finish loading");
}

#[test]
fn trainer_card_flip_owner_help_and_committed_layers_are_independent() {
    let mut card = ready_card();
    assert_eq!(
        card.take_effects(),
        vec![Effect::HelpContext(10), Effect::PlaySe(SE_CARD_OPEN)]
    );
    card.tick(&input(3), 100); // Front A wins simultaneous B.
    assert_eq!(
        card.take_effects(),
        vec![Effect::HelpContext(11), Effect::PlaySe(SE_CARD_FLIP)]
    );
    assert_eq!(
        card.flip.map(|f| (f.state, f.top)),
        Some((1, 7)),
        "immediate task0 and newly linked task1 execute on first A callback"
    );
    assert!(!card.on_back());
    assert_eq!(card.body, Some(Side::Front));
    card.vblank();
    let mut saw_back_before_toggle = false;
    for frame in 101..220 {
        card.tick(&input(0), frame);
        card.vblank();
        if card.body == Some(Side::Back) && !card.on_back() {
            saw_back_before_toggle = true;
        }
        if card.input_ready() {
            break;
        }
    }
    assert!(saw_back_before_toggle,"source DrawFlippedSide commits body one callback before SetCardFlipped commits text/onBack");
    assert!(card.on_back());
    assert_eq!(
        card.take_effects(),
        vec![
            Effect::PlaySe(SE_CARD_FLIPPING),
            Effect::PlaySe(SE_CARD_OPEN)
        ]
    );
    card.tick(&input(3), 220); // Back B wins simultaneous A.
    assert_eq!(card.main_state, 13);
    assert_eq!(
        card.take_effects(),
        vec![Effect::HelpContext(10), Effect::PlaySe(SE_CARD_FLIP)]
    );
}

#[test]
fn trainer_card_explicit_vblank_and_help_pause_do_not_advance_on_draw() {
    let mut card = ready_card();
    let before = card.debug_state();
    // HELP's installed VBlank replaces the card's VBlank; skipping both grant
    // calls preserves clocks. Rendering reads the last transferred scanlines.
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        dotzuki_engine::render::Rgba::BLACK,
    );
    card.draw(&mut fb);
    card.draw(&mut fb);
    assert_eq!(before, card.debug_state());
    card.colon_timer = 60;
    card.tick(&input(8), 3600); // START is ignored, and CB2 alone cannot blink.
    assert_eq!(card.colon_timer, 60);
    assert!(!card.colon_need_draw);
    card.vblank();
    assert_eq!(card.colon_timer, 0);
    assert!(card.colon_invisible);
    assert!(card.colon_need_draw);
    card.tick(&input(0), 3600);
    assert_eq!(card.text.unwrap().minutes, 1);
    assert!(!card.text.unwrap().colon_visible);
    assert!(!card.colon_need_draw);
}
