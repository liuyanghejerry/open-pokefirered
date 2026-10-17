//! Independent complete original-C source fixtures. Device leaves do not
//! establish native/GPU/VRAM/interrupt or palette duration parity.
use crate::battle::summary_ailment;
use firered_data::{Mon, Pokedex, StatusCondition as Status};

const STATUS_CSV: &str =
    include_str!("../../../../assets/recreation-summary-indicators/oracle/status-original.csv");
const VISIBILITY_CSV: &str =
    include_str!("../../../../assets/recreation-summary-indicators/oracle/visibility-original.csv");
const FLOW_CSV: &str =
    include_str!("../../../../assets/recreation-summary-indicators/oracle/flow-original.csv");
const CORRECTED_FLOW_CSV: &str = include_str!(
    "../../../../assets/recreation-summary-indicators/oracle/corrected-normal-init/flow-original.csv"
);

fn csv(source: &str) -> (Vec<&str>, Vec<Vec<&str>>) {
    let mut lines = source.lines();
    let header = lines.next().unwrap().split(',').collect();
    // The source event column uses quoted colon/pipe-delimited records and
    // contains no commas; all preceding columns are numeric or plain labels.
    (
        header,
        lines.map(|line| line.split(',').collect()).collect(),
    )
}
fn field<'a>(header: &[&str], row: &[&'a str], name: &str) -> &'a str {
    row[header.iter().position(|&h| h == name).unwrap()]
}
fn number(header: &[&str], row: &[&str], name: &str) -> u32 {
    field(header, row, name).parse().unwrap()
}
fn mon() -> Mon {
    Mon::new(Pokedex::shared(), "CHARMANDER", 5, &["POUND"])
}

#[test]
fn summary_ailment_matches_original_rows_representable_as_one_primary_mon_status() {
    let (header, rows) = csv(STATUS_CSV);
    assert_eq!(rows.len(), 34304);
    let mut value = mon();
    let mut compared = 0;
    for row in rows {
        // The current model stores one primary condition, not arbitrary GBA
        // raw status bit combinations or poison-counter/unknown bits. Those
        // source rows remain oracle diagnostics rather than port coverage.
        let primary = match number(&header, &row, "status") {
            0 => None,
            n @ 1..=7 => Some(Status::Sleep(n as u8)),
            8 | 128 => Some(Status::Poison),
            16 => Some(Status::Burn),
            32 => Some(Status::Freeze),
            64 => Some(Status::Paralysis),
            _ => continue,
        };
        value.hp = number(&header, &row, "hp") as u16;
        value.status = primary;
        value.pokerus = number(&header, &row, "pokerus") as u8;
        let original = number(&header, &row, "ailment") as u8;
        assert_eq!(summary_ailment(&value), original, "source row {row:?}");
        compared += 1;
        if primary.is_none() {
            // These model-only forms also encode no primary GBA status bit.
            for empty_primary in [
                Status::None,
                Status::Sleep(0),
                Status::Confusion(0),
                Status::Confusion(7),
            ] {
                value.status = Some(empty_primary);
                assert_eq!(summary_ailment(&value), original, "source none row {row:?}");
            }
        }
    }
    assert_eq!(compared, 104);
}

#[test]
fn summary_pokerus_predicates_match_all_256_original_raw_byte_values() {
    let (header, rows) = csv(STATUS_CSV);
    let mut value = mon();
    let mut compared = 0;
    for row in rows {
        // This source group deliberately supplies only an unknown high
        // status bit, exercising all raw Pokérus bytes with no main ailment.
        // We compare its byte predicates, not raw-status import equivalence.
        if number(&header, &row, "hp") != 10 || number(&header, &row, "status") != 0x8000_0000 {
            continue;
        }
        value.pokerus = number(&header, &row, "pokerus") as u8;
        assert_eq!(
            value.pokerus_active(),
            number(&header, &row, "active_pokerus") != 0
        );
        assert_eq!(
            value.had_pokerus(),
            number(&header, &row, "had_pokerus") != 0
        );
        compared += 1;
    }
    assert_eq!(compared, 256);
}

use crate::summary::{IndicatorSnapshot, IndicatorSpriteSnapshot, IndicatorView, Page, PageText};
use crate::summary_move_details::Mode;

fn page(value: u32) -> Page {
    match value {
        0 => Page::Info,
        1 => Page::Skills,
        2 => Page::Moves,
        3 => Page::MovesInfo,
        _ => panic!("original page {value}"),
    }
}
fn page_text(header: &[&str], row: &[&str]) -> PageText<'static> {
    let mode = if header.contains(&"mode") {
        match number(header, row, "mode") {
            2 => Mode::SelectMove,
            3 => Mode::ForgetMove,
            _ => Mode::Normal,
        }
    } else {
        Mode::Normal
    };
    PageText {
        in_battle: false,
        mode,
        name: "CHARMANDER",
        species_name: "CHARMANDER".into(),
        level: 5,
        female: None,
        shiny: false,
        pokeball: 4,
        capture_ball: crate::ball_anim::BallKind::Poke,
        portrait_pose: crate::summary::sprites::PortraitPose::default(),
        trainer_memo: None,
        status_ailment: number(header, row, "ailment") as u8,
        markings: number(header, row, "markings") as u8,
        pokerus: number(header, row, "pokerus") as u8,
        dex_no: "004".into(),
        types: "FIRE".into(),
        type_ids: vec![10],
        ot_name: "RED".into(),
        ot_female: None,
        nature: "HARDY".into(),
        met_place: "PALLET TOWN".into(),
        met_level: 5,
        ot_id: 1,
        item: "NONE".into(),
        hp: number(header, row, "hp") as u16,
        max_hp: 20,
        stats: [10; 5],
        exp: 125,
        exp_to_next: 91,
        exp_in_level: 0,
        exp_band: 91,
        ability: "BLAZE".into(),
        ability_desc: "Ups FIRE moves in a pinch.".into(),
        is_egg: number(header, row, "effective_egg") != 0,
        egg_cycles_left: 5,
        egg_origin: firered_data::summary_egg::EggOrigin::DayCare,
        moves: Vec::new(),
        extra_move: None,
        move_cursor_row: 0,
        move_swap_row: None,
        hm_warning: false,
        move_detail_row: None,
        move_cursor_visible: false,
    }
}
fn has_call(header: &[&str], row: &[&str], symbol: &str) -> bool {
    field(header, row, "events")
        .trim_matches('"')
        .split('|')
        .any(|event| event.strip_prefix("Call:") == Some(symbol))
}
fn assert_sprite(header: &[&str], row: &[&str], prefix: &str, actual: IndicatorSpriteSnapshot) {
    let exists_column = format!("{prefix}_exists");
    let exists =
        !header.contains(&exists_column.as_str()) || number(header, row, &exists_column) != 0;
    assert_eq!(actual.exists, exists, "{prefix} exists, source {row:?}");
    if !exists {
        // Original pointers are freed. Inactive port structs retain old
        // fields; ghost coordinates/visibility are not live OBJ state.
        return;
    }
    assert_eq!(
        actual.invisible,
        number(header, row, &format!("{prefix}_hidden")) != 0,
        "{prefix}, source {row:?}"
    );
    assert_eq!(
        actual.x,
        number(header, row, &format!("{prefix}_x")) as i32,
        "{prefix}, source {row:?}"
    );
    assert_eq!(
        actual.y,
        number(header, row, &format!("{prefix}_y")) as i32,
        "{prefix}, source {row:?}"
    );
    assert_eq!(
        actual.animation,
        number(header, row, &format!("{prefix}_anim")) as u8,
        "{prefix}, source {row:?}"
    );
    if prefix == "status" {
        assert_eq!(
            u32::from(actual.animation) * 4,
            number(header, row, "status_tile_frame"),
            "source status tile frame {row:?}"
        );
    }
}
fn assert_snapshot(header: &[&str], row: &[&str], actual: IndicatorSnapshot) {
    assert_sprite(header, row, "status", actual.status);
    assert_sprite(header, row, "cured", actual.cured);
    assert_sprite(header, row, "marks", actual.markings);
}

#[test]
fn summary_indicator_visibility_matches_all_9216_original_helper_rows() {
    let (header, rows) = csv(VISIBILITY_CSV);
    assert_eq!(rows.len(), 9216);
    for row in rows {
        let text = page_text(&header, &row);
        let page = page(number(&header, &row, "page"));
        let hidden = number(&header, &row, "requested_hidden") != 0;
        let mut view = IndicatorView::empty();
        // Complete original Create helpers, then original Update helpers,
        // then the independent source driver's explicit show/hide request.
        view.create_cured(page, &text);
        view.create_markings(&text);
        view.create_status(page, &text);
        view.update_status(page, &text);
        view.update_markings(&text);
        view.update_cured(page, &text);
        view.show_or_hide_status(hidden, page);
        view.show_or_hide_markings(hidden);
        view.show_or_hide_cured(hidden, page);
        assert_snapshot(&header, &row, view.snapshot());
    }
}

fn replay_indicator_calls(view: &mut IndicatorView, header: &[&str], row: &[&str]) {
    let text = page_text(header, row);
    let page = page(number(header, row, "page"));
    view.set_mon_data(&text);
    // The C compiler records nested helper entries without altering source
    // bodies. Port Create/Update methods also execute their nested calls;
    // process those complete roots once rather than replaying nested twice.
    if has_call(header, row, "CreatePokerusIconObj") {
        view.create_cured(page, &text);
    } else if has_call(header, row, "PokeSum_CreateMonMarkingsSprite") {
        view.create_markings(&text);
    } else if has_call(header, row, "CreateMonStatusIconObj") {
        view.create_status(page, &text);
    } else if has_call(header, row, "PokeSum_CreateSprites") {
        view.update_markings(&text);
        view.update_status(page, &text);
        view.update_cured(page, &text);
    } else {
        let hidden = has_call(header, row, "PokeSum_HideSpritesBeforePageFlip");
        if has_call(header, row, "ShowOrHideStatusIcon") {
            view.show_or_hide_status(hidden, page);
        }
        if has_call(header, row, "PokeSum_ShowOrHideMonMarkingsSprite") {
            view.show_or_hide_markings(hidden);
        }
        if has_call(header, row, "HideShowPokerusIcon") {
            view.show_or_hide_cured(hidden, page);
        }
    }
    if has_call(header, row, "DestroyMonStatusIconObj") {
        view.destroy_status();
    }
    if has_call(header, row, "PokeSum_DestroyMonMarkingsSprite") {
        view.destroy_markings();
    }
    if has_call(header, row, "DestroyPokerusIconObj") {
        view.destroy_cured();
    }
}

#[test]
fn summary_indicator_objects_match_controlled_and_zero_initialized_original_lifecycles() {
    for (source, expected_rows) in [(FLOW_CSV, 2274), (CORRECTED_FLOW_CSV, 2289)] {
        let (header, rows) = csv(source);
        assert_eq!(rows.len(), expected_rows);
        let mut current = "";
        let mut view = IndicatorView::empty();
        let mut cases = 0;
        let mut member_pages = [false; 3];
        for row in rows {
            let name = field(&header, &row, "case");
            if current != name {
                current = name;
                view = IndicatorView::empty();
                cases += 1;
            }
            replay_indicator_calls(&mut view, &header, &row);
            assert_snapshot(&header, &row, view.snapshot());
            if has_call(&header, &row, "PokeSum_CreateSprites") {
                member_pages[number(&header, &row, "page") as usize] = true;
            }
        }
        assert_eq!(cases, 15);
        assert_eq!(member_pages, [true; 3]);
    }
}

fn assert_rendered_snapshot(header: &[&str], row: &[&str], actual: IndicatorSnapshot) {
    for (prefix, sprite) in [
        ("status", actual.status),
        ("marks", actual.markings),
        ("cured", actual.cured),
    ] {
        assert!(
            sprite.exists,
            "renderer retained resource {prefix}, source {row:?}"
        );
        let hidden = number(header, row, &format!("{prefix}_hidden")) != 0;
        assert_eq!(
            sprite.invisible, hidden,
            "renderer {prefix}, source {row:?}"
        );
        assert_eq!(
            sprite.x,
            number(header, row, &format!("{prefix}_x")) as i32,
            "renderer {prefix}, source {row:?}"
        );
        assert_eq!(
            sprite.y,
            number(header, row, &format!("{prefix}_y")) as i32,
            "renderer {prefix}, source {row:?}"
        );
        if !hidden {
            assert_eq!(
                sprite.animation,
                number(header, row, &format!("{prefix}_anim")) as u8,
                "renderer {prefix}, source {row:?}"
            );
        }
        // A newly constructed render view may discard an invisible resource's
        // stale animation cache. Visible frames/positions and every hidden bit
        // are product assertions here; the full persistent original helper
        // fields are independently compared by the 2274-row lifecycle test.
    }
}

#[test]
fn summary_actual_generic_and_details_render_views_follow_original_callback_indicators() {
    for (source, expected_generic_rows, expected_prelude_rows) in
        [(FLOW_CSV, 708, 12), (CORRECTED_FLOW_CSV, 720, 0)]
    {
        use crate::summary::{DetailsView, GenericPageView};
        let (header, rows) = csv(source);
        let mut current = "";
        let mut previous_page = Page::Info;
        let mut generic: Option<GenericPageView> = None;
        let mut details: Option<DetailsView> = None;
        let mut previous_detail_step = 0;
        let mut previous_generic_step = 0;
        let mut generic_rows = 0;
        let mut generic_prelude_rows = 0;
        let mut details_rows = 0;
        for row in rows {
            let case = field(&header, &row, "case");
            if current != case {
                current = case;
                previous_page = page(number(&header, &row, "page"));
                generic = None;
                details = None;
                previous_detail_step = 0;
                previous_generic_step = 0;
            }
            let phase = field(&header, &row, "phase");
            let next_page = page(number(&header, &row, "page"));
            let text = page_text(&header, &row);
            let observed_generic_change = next_page != previous_page
                && next_page != Page::MovesInfo
                && previous_page != Page::MovesInfo;
            if observed_generic_change {
                generic = Some(GenericPageView::new_generic(
                    previous_page,
                    next_page,
                    number(&header, &row, "new_keys") & 32 != 0,
                    &text,
                ));
                previous_generic_step = 0;
            }
            if phase.starts_with("generic")
                || observed_generic_change
                || number(&header, &row, "flip_active") != 0
            {
                let view = generic
                    .as_mut()
                    .expect("source generic accepted a real page change");
                let step = number(&header, &row, "flip_step") as u8;
                if step > previous_generic_step {
                    view.apply_generic_step(previous_generic_step, &text);
                }
                previous_generic_step = step;
                view.set_generic_slide(number(&header, &row, "bg_hofs") as u16, 0);
                view.commit_vblank();
                assert_rendered_snapshot(&header, &row, view.indicator_snapshot());
                if phase.starts_with("generic") {
                    generic_rows += 1;
                } else {
                    generic_prelude_rows += 1;
                }
            }
            if phase == "details_A_accepted" {
                details = Some(DetailsView::new(true, &text));
                previous_detail_step = 0;
            } else if phase == "details_B_accepted" {
                details = Some(DetailsView::new(false, &text));
                previous_detail_step = 0;
            }
            if phase.starts_with("details") {
                let view = details.as_mut().expect("source details started by A or B");
                let step = number(&header, &row, "details_step") as u8;
                let entering = phase != "details_B_accepted" && !phase.starts_with("details_back");
                if step > previous_detail_step {
                    view.apply_transition_step(entering, previous_detail_step, &text);
                }
                previous_detail_step = step;
                view.set_slide(
                    entering,
                    number(&header, &row, "bg_hofs") as u16,
                    number(&header, &row, "flipping") != 0,
                );
                view.commit_vblank();
                assert_rendered_snapshot(&header, &row, view.indicator_snapshot());
                details_rows += 1;
            }
            previous_page = next_page;
        }
        assert_eq!(generic_rows, expected_generic_rows);
        assert_eq!(generic_prelude_rows, expected_prelude_rows);
        assert_eq!(details_rows, 210);
    }
}

const ORIGINAL_STATUS_RGBA: &[u8] = include_bytes!(
    "../../../../assets/recreation-summary-indicators/render-oracle/status-icons-original-rgba.bin"
);
const ORIGINAL_MARKINGS_RGBA: &[u8] = include_bytes!(
    "../../../../assets/recreation-summary-indicators/render-oracle/marking-combos-original-rgba.bin"
);
const ORIGINAL_CURED_RGBA: &[u8] = include_bytes!(
    "../../../../assets/recreation-summary-indicators/render-oracle/pokerus-cured-original-rgba.bin"
);

fn clear_indicator_metadata(text: &PageText<'static>) -> PageText<'static> {
    let mut zero = text.clone();
    zero.status_ailment = 0;
    zero.markings = 0;
    zero.pokerus = 0;
    zero
}
fn source_overlay(
    fb: &mut dotzuki_engine::render::framebuffer::FrameBuffer,
    header: &[&str],
    row: &[&str],
) {
    // Independent raw reference bytes extracted from original resource
    // symbols, with object fields supplied directly by original C callbacks.
    // No production status_icon/marking_combo renderer is the expected value.
    for (prefix, tiles, width, height, frame_bytes) in [
        ("status", ORIGINAL_STATUS_RGBA, 32usize, 8usize, 1024usize),
        ("marks", ORIGINAL_MARKINGS_RGBA, 32, 8, 1024),
        ("cured", ORIGINAL_CURED_RGBA, 8, 8, 256),
    ] {
        if number(header, row, &format!("{prefix}_exists")) == 0
            || number(header, row, &format!("{prefix}_hidden")) != 0
        {
            continue;
        }
        let animation = number(header, row, &format!("{prefix}_anim")) as usize;
        let art = &tiles[animation * frame_bytes..(animation + 1) * frame_bytes];
        let left = number(header, row, &format!("{prefix}_x")) as i32 - width as i32 / 2;
        let top = number(header, row, &format!("{prefix}_y")) as i32 - height as i32 / 2;
        for (offset, pixel) in art.chunks_exact(4).enumerate() {
            let x = left + (offset % width) as i32;
            let y = top + (offset / width) as i32;
            // Original Summary WIN1 includes OBJ for x[2,240),y[32,135).
            // All ordinary member callbacks in this source fixture use it.
            if pixel[3] == 0 || !(2..240).contains(&x) || !(32..135).contains(&y) {
                continue;
            }
            let index = ((y as usize * 240 + x as usize) * 4) as usize;
            fb.data[index..index + 4].copy_from_slice(pixel);
        }
    }
}

#[test]
fn summary_actual_member_renderer_matches_original_indicators_on_all_696_callbacks() {
    use dotzuki_engine::render::{color::Rgba, framebuffer::FrameBuffer};
    use dotzuki_engine::render_config::RenderConfig;
    let (header, rows) = csv(CORRECTED_FLOW_CSV);
    assert_eq!(ORIGINAL_STATUS_RGBA.len(), 8 * 1024);
    assert_eq!(ORIGINAL_MARKINGS_RGBA.len(), 16 * 1024);
    assert_eq!(ORIGINAL_CURED_RGBA.len(), 256);
    let mut current = "";
    let mut old: Option<PageText<'static>> = None;
    let mut new: Option<PageText<'static>> = None;
    let mut compared = 0;
    let mut all_pages = [false; 3];
    for (index, row) in rows.iter().enumerate() {
        let case = field(&header, row, "case");
        if current != case {
            current = case;
            old = None;
            new = None;
        }
        let phase = field(&header, row, "phase");
        if !phase.starts_with("member") {
            continue;
        }
        let step = number(&header, row, "member_step") as u8;
        let page_no = number(&header, row, "page");
        let page = page(page_no);
        all_pages[page_no as usize] = true;
        if phase == "member_key_accepted" && step == 1 {
            old = Some(page_text(&header, row));
            // Use the independent source's final getter/update result for the
            // target mon; mid-task buffered ailment changes earlier, whereas
            // physical indicator sprites still show the captured old mon.
            let updated = rows[index + 1..]
                .iter()
                .take_while(|next| field(&header, next, "case") == case)
                .find(|next| has_call(&header, next, "PokeSum_CreateSprites"))
                .expect("source member eventually recreates sprites");
            new = Some(page_text(&header, updated));
        }
        let mut actual = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        if step == 0 {
            // Member task's default callback has ended, or a boundary seek
            // made no child; the live caller uses the ordinary stable draw.
            let text = page_text(&header, row);
            let empty = clear_indicator_metadata(&text);
            crate::summary::draw(&mut actual, "CHARMANDER", 0, &text, page);
            crate::summary::draw(&mut expected, "CHARMANDER", 0, &empty, page);
        } else {
            let old = old.as_ref().unwrap();
            let new = new.as_ref().unwrap();
            let empty_old = clear_indicator_metadata(old);
            let empty_new = clear_indicator_metadata(new);
            crate::summary::draw_member_switch(
                &mut actual,
                "CHARMANDER",
                0,
                old,
                "CHARMANDER",
                0,
                new,
                page,
                step,
            );
            crate::summary::draw_member_switch(
                &mut expected,
                "CHARMANDER",
                0,
                &empty_old,
                "CHARMANDER",
                0,
                &empty_new,
                page,
                step,
            );
        }
        source_overlay(&mut expected, &header, row);
        assert_eq!(actual.data, expected.data, "member callback source {row:?}");
        compared += 1;
    }
    assert_eq!(compared, 696);
    assert_eq!(all_pages, [true; 3]);
}
