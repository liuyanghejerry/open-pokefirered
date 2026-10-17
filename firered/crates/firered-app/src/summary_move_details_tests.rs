//! Complete original C fixtures; requests/state are not a pixel/GPU oracle.
use crate::battle::StartMenu;
use crate::summary::Page;
use crate::summary_move_details::*;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::{Mon, Pokedex};

fn input(keys: usize) -> InputState {
    let mut i = InputState::new();
    for b in GbButton::ALL {
        if keys & b.bit_mask() as usize != 0 {
            i.press(b);
        }
    }
    i
}
fn data(csv: &'static str) -> (Vec<&'static str>, Vec<Vec<&'static str>>) {
    let mut lines = csv.lines();
    let h = lines.next().unwrap().split(',').collect();
    (h, lines.map(|s| s.split(',').collect()).collect())
}
fn text<'a>(h: &[&str], r: &[&'a str], key: &str) -> &'a str {
    r[h.iter().position(|&k| k == key).unwrap()]
}
fn n(h: &[&str], r: &[&str], key: &str) -> usize {
    text(h, r, key).parse().unwrap()
}
fn page(p: usize) -> Page {
    match p {
        0 => Page::Info,
        1 => Page::Skills,
        2 => Page::Moves,
        3 => Page::MovesInfo,
        _ => panic!("source page {p}"),
    }
}
fn slots(mask: usize) -> [bool; 5] {
    [
        mask & 1 != 0,
        mask & 2 != 0,
        mask & 4 != 0,
        mask & 8 != 0,
        false,
    ]
}
fn party() -> Vec<Mon> {
    vec![Mon::new(
        Pokedex::shared(),
        "CHARMANDER",
        5,
        &["POUND", "KARATE_CHOP", "DOUBLE_SLAP", "COMET_PUNCH"],
    )]
}

#[test]
fn normal_input_matches_all_40960_original_edge_context_and_slot_rows() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_input_original.csv"
    ));
    assert_eq!(rows.len(), 40960);
    for r in rows {
        let from = n(&h, &r, "pick_before");
        let mut s = NormalSelection {
            cursor: n(&h, &r, "cursor_before"),
            picked: from,
            swapping: n(&h, &r, "swapping_before") != 0,
        };
        let result = s.input(
            slots(n(&h, &r, "mask")),
            &input(n(&h, &r, "new_keys")),
            n(&h, &r, "context") == 0,
            false,
        );
        assert_eq!(s.cursor, n(&h, &r, "cursor_after"), "{r:?}");
        assert_eq!(s.picked, n(&h, &r, "pick_after"), "{r:?}");
        assert_eq!(s.swapping, n(&h, &r, "swapping_after") != 0, "{r:?}");
        assert_eq!(
            result.select_sounds as usize,
            n(&h, &r, "se_select"),
            "{r:?}"
        );
        let action = if n(&h, &r, "select_state_after") == 1 {
            MoveAction::Return
        } else if n(&h, &r, "set_data_count") != 0 {
            MoveAction::Swap { from, to: s.cursor }
        } else if n(&h, &r, "select_state_after") == 2 {
            MoveAction::Refresh
        } else {
            MoveAction::None
        };
        assert_eq!(result.action, action, "{r:?}");
    }
}

#[test]
fn all_6144_legal_original_move_pp_and_packed_bonus_swaps_are_atomic() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_swap_original.csv"
    ));
    assert_eq!(rows.len(), 8192);
    let mut count = 0;
    for r in rows {
        let from = n(&h, &r, "pick");
        let to = n(&h, &r, "cursor");
        if from == to {
            continue;
        }
        let mut moves = [(1u16, 11u8), (2, 14), (3, 17), (4, 20)];
        let b = n(&h, &r, "bonus_before");
        let mut ups = std::array::from_fn::<_, 4, _>(|i| ((b >> (2 * i)) & 3) as u8);
        assert!(swap_move_slots(&mut moves, &mut ups, from, to));
        for i in 0..4 {
            assert_eq!(moves[i].0 as usize, n(&h, &r, &format!("m{i}")), "{r:?}");
            assert_eq!(moves[i].1 as usize, n(&h, &r, &format!("p{i}")), "{r:?}");
        }
        assert_eq!(
            ups.iter()
                .enumerate()
                .map(|(i, &v)| (v as usize) << (2 * i))
                .sum::<usize>(),
            n(&h, &r, "bonus_after"),
            "{r:?}"
        );
        count += 1;
    }
    assert_eq!(
        count, 6144,
        "same-slot direct original helper rows are outside the input caller precondition"
    );
    let mut moves = [(1u16, 11u8), (2, 14)];
    let mut ups = [0, 1, 2, 3];
    let before = (moves, ups);
    assert!(!swap_move_slots(&mut moves, &mut ups, 0, 3));
    assert_eq!(
        (moves, ups),
        before,
        "never mutate only PP-Ups on a missing move slot"
    );
    assert!(!swap_move_slots(&mut moves, &mut ups, 0, 0));
    assert_eq!((moves, ups), before);
}

#[test]
fn all_640_original_cursor_phase_rows_match_four_callbacks_and_retained_counters() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_cursor_original.csv"
    ));
    assert_eq!(rows.len(), 640);
    let mut selection = NormalSelection::default();
    let mut cursors = MoveCursors::default();
    cursors.show(true);
    let mut frames = 0;
    for r in rows {
        if text(&h, &r, "phase") != "callback_end" {
            continue;
        }
        if n(&h, &r, "select_before") == 0 {
            selection.input(slots(15), &input(n(&h, &r, "new_keys")), true, false);
        }
        cursors.animate(true, selection);
        assert_eq!(selection.cursor, n(&h, &r, "cursor_after"), "{r:?}");
        assert_eq!(selection.picked, n(&h, &r, "pick_after"), "{r:?}");
        assert_eq!(
            selection.swapping,
            n(&h, &r, "swapping_after") != 0,
            "{r:?}"
        );
        assert_eq!(
            cursors.red_counter as usize,
            n(&h, &r, "red0_counter"),
            "{r:?}"
        );
        assert_eq!(cursors.red_visible, n(&h, &r, "red0_hidden") == 0, "{r:?}");
        assert_eq!(
            cursors.blue_visible,
            n(&h, &r, "blue2_hidden") == 0,
            "{r:?}"
        );
        assert_eq!(cursors.red_row * 28 + 34, n(&h, &r, "red0_y"), "{r:?}");
        assert_eq!(cursors.blue_row * 28 + 34, n(&h, &r, "blue2_y"), "{r:?}");
        assert_eq!(n(&h, &r, "cursor_callbacks"), 4);
        frames += 1;
    }
    assert_eq!(frames, 320);
}

#[test]
fn details_transition_tasks_match_original_952_rows_including_busy_stalls() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_flow_original.csv"
    ));
    assert_eq!(rows.len(), 952);
    let mut current = "";
    let mut transition = None;
    let mut prior_hofs = 0u16;
    let mut calls = 0;
    let mut frames = 0;
    for pair in rows.chunks_exact(2) {
        let r = &pair[0];
        let v = &pair[1];
        assert_eq!(text(&h, r, "phase"), "callback_end");
        let case = text(&h, r, "case");
        if current != case {
            current = case;
            transition = None;
            prior_hofs = 0;
        }
        let before = text(&h, r, "task_before");
        let after = text(&h, r, "task_after");
        if (before == "Info" && after == "EnterDetails")
            || (before == "SelectMove" && after == "BackDetails")
        {
            let mut t = DetailsTransition::new(after == "EnterDetails", n(&h, r, "layer") as u8);
            t.hofs = prior_hofs;
            transition = Some(t);
        }
        if let Some(mut t) = transition.take() {
            let event = t.tick(n(&h, r, "busy_dma") != 0);
            assert_eq!(t.locked, n(&h, r, "lock") != 0, "{r:?}");
            assert_eq!(t.inhibited, n(&h, r, "inhibit") != 0, "{r:?}");
            assert_eq!(t.flipping, n(&h, r, "flipping") != 0, "{r:?}");
            assert_eq!(t.hofs as usize, n(&h, r, "hofs"), "{r:?}");
            assert_eq!(t.layer as usize, n(&h, r, "layer"), "{r:?}");
            if event != TransitionEvent::Done {
                assert_eq!(t.step as usize, n(&h, r, "slide_after"), "{r:?}");
            }
            t.vblank();
            assert_eq!(t.hofs as usize, n(&h, v, "hofs"), "{v:?}");
            if event != TransitionEvent::Done {
                transition = Some(t);
            }
            calls += 1;
        }
        if n(&h, v, "screen_live") != 0 {
            prior_hofs = n(&h, v, "hofs") as u16;
        }
        frames += 1;
    }
    assert_eq!(frames, 476);
    assert!(calls>0,"only the original entry/back task spans are component assertions; other owners remain in the fixture");
}

#[test]
fn generic_start_menu_callbacks_match_original_128_rows_and_frame14_unlock() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_generic-flow_original.csv"
    ));
    assert_eq!(rows.len(), 128);
    let party = party();
    let refs: Vec<_> = party.iter().collect();
    let mut menu = StartMenu::new(1, true);
    menu.summary_page = Page::Info;
    let mut callbacks = 0;
    for r in rows {
        if text(&h, &r, "phase") != "callback_end" {
            continue;
        }
        let sounds = menu
            .update_summary_generic(&input(n(&h, &r, "new_keys")), &refs)
            .unwrap_or(0);
        assert_eq!(menu.summary_page, page(n(&h, &r, "page_after")), "{r:?}");
        assert_eq!(sounds as usize, n(&h, &r, "se_select"), "{r:?}");
        assert_eq!(
            menu.summary_flip.is_some_and(|f| f.frame > 0),
            n(&h, &r, "flip_active") != 0,
            "{r:?}"
        );
        if [14, 30, 46, 62].contains(&n(&h, &r, "frame")) {
            assert!(
                menu.summary_flip.is_none(),
                "source child destroys and unlocks at key+14: {r:?}"
            );
        }
        callbacks += 1;
    }
    assert_eq!(callbacks, 64);
}

#[test]
fn generic_queue_matches_original_f1_f2_f13_f14_direction_priority_and_boundaries() {
    let (h, rows) = data(include_str!(
        "../tests/fixtures/summary_details_queue_original.csv"
    ));
    assert_eq!(rows.len(), 1200);
    let party = party();
    let refs: Vec<_> = party.iter().collect();
    let mut current = "";
    let mut menu = StartMenu::new(1, true);
    let mut cases = 0;
    for r in rows {
        let case = text(&h, &r, "case");
        if current != case {
            current = case;
            cases += 1;
            menu = StartMenu::new(1, true);
            let kind = case.as_bytes()[4] - b'0';
            menu.summary_page = page(if kind == 2 || kind == 4 {
                2
            } else if kind == 3 {
                1
            } else {
                0
            });
        }
        let sounds = menu
            .update_summary_generic(&input(n(&h, &r, "new_keys")), &refs)
            .unwrap_or(0);
        assert_eq!(menu.summary_page, page(n(&h, &r, "page")), "{r:?}");
        assert_eq!(sounds as usize, n(&h, &r, "se_select"), "{r:?}");
        assert_eq!(
            menu.summary_flip.is_some_and(|f| f.frame > 0),
            n(&h, &r, "flip_active") != 0,
            "{r:?}"
        );
        let queue = match n(&h, &r, "queued_direction") {
            0 => Some(true),
            1 => Some(false),
            255 => None,
            n => panic!("queue {n}"),
        };
        assert_eq!(menu.summary_queued_flip, queue, "{r:?}");
    }
    assert_eq!(cases, 24);
}
