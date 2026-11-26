//! Frozen unchanged C conformance for the HELP controller and software buffer.
//! Hardware registers/VRAM/palette/callback entities remain controlled services:
//! this compares emitted service contracts, not a physical GBA or OS/GPU run.
use super::*;
use crate::help_content::{self as content, ProgressFacts};
use crate::input_keys::SourceKeys;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-help-system/oracle/fixtures")
        .join(name)
}

struct Table {
    text: String,
}
impl Table {
    fn read(name: &str) -> Self {
        Self {
            text: std::fs::read_to_string(fixture(name)).expect("frozen C CSV"),
        }
    }
    fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        let mut lines = self.text.lines();
        let header: Vec<_> = lines.next().expect("CSV header").split(',').collect();
        lines.map(move |line| {
            let values: Vec<_> = line.split(',').collect();
            assert_eq!(values.len(), header.len(), "C CSV column count: {line}");
            Row {
                header: header.clone(),
                values,
            }
        })
    }
}
struct Row<'a> {
    header: Vec<&'a str>,
    values: Vec<&'a str>,
}
impl Row<'_> {
    fn s(&self, name: &str) -> &str {
        self.values[self
            .header
            .iter()
            .position(|column| *column == name)
            .expect(name)]
    }
    fn n(&self, name: &str) -> u64 {
        self.s(name).parse().expect(name)
    }
    fn u(&self, name: &str) -> u8 {
        self.n(name).try_into().expect(name)
    }
    fn w(&self, name: &str) -> u16 {
        self.n(name).try_into().expect(name)
    }
    fn yes(&self, name: &str) -> bool {
        self.n(name) != 0
    }
    fn hex(&self, name: &str) -> u64 {
        u64::from_str_radix(self.s(name), 16).expect(name)
    }
}
fn fnv(data: &[u8]) -> u64 {
    data.iter().fold(14695981039346656037, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(1099511628211)
    })
}
fn bytes_match(actual: &[u8], expected: &[u8], scope: &str) {
    assert_eq!(actual.len(), expected.len(), "{scope}: buffer width");
    if let Some(at) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        panic!("{scope}: first differing byte at {at:#06x}: actual={:#04x} C={:#04x}, actual FNV={:016x} C FNV={:016x}",
            actual[at], expected[at], fnv(actual), fnv(expected));
    }
}
fn cold() -> HelpSystem {
    let mut h = HelpSystem::default();
    h.enabled = 1;
    h.renderer.generate_font_half_row_lookup_table(2, 1, 3);
    set_vars(&mut h, false);
    h
}
fn set_vars(h: &mut HelpSystem, bill: bool) {
    h.renderer.set_vars(
        &[0xc4, 0xbf, 0xcc, 0xcc, 0xd3, 0xff],
        bill,
        common("gString_Bill"),
        common("gString_Someone"),
    );
}
fn facts(progress: &ProgressFacts) -> Facts<'_> {
    Facts {
        button_mode: 0,
        remote_link_players: 0,
        suppress_volume_reduction: 0,
        save_status: 1,
        saved_seen_intro: false,
        progress,
    }
}
fn progress(case: u8) -> ProgressFacts {
    let names = Table::read("progress-flags.csv");
    let flags: Vec<_> = names
        .rows()
        .map(|r| {
            (
                r.s("name").to_owned(),
                case == 24 || (1..=20).contains(&case) && r.u("bit") == case - 1,
            )
        })
        .collect();
    ProgressFacts::from_flags(
        |name| {
            flags
                .iter()
                .find(|(original, _)| original == name)
                .is_some_and(|(_, value)| *value)
        },
        case == 21 || case == 24,
        match case {
            22 => 1,
            23 => 2,
            24 => 151,
            _ => 0,
        },
    )
}
fn sound_state(effects: &[Effect]) -> (u64, u64) {
    let ids: Vec<_> = effects
        .iter()
        .filter_map(|e| {
            if let Effect::PlaySe(id) = e {
                Some(u64::from(*id))
            } else {
                None
            }
        })
        .collect();
    (ids.len() as u64, ids.last().copied().unwrap_or(0))
}

#[test]
fn every_original_entry_guard_and_intro_enable_case_matches() {
    let p = ProgressFacts::default();
    let table = Table::read("guards.csv");
    let mut count = 0;
    for row in table.rows() {
        let mut h = cold();
        h.enabled = row.u("enabled");
        h.r_toggle_disabled = row.u("r_disabled");
        let mut f = facts(&p);
        f.button_mode = row.u("mode");
        // Keep the original raw byte: value2 differs from TRUE=1.
        f.remote_link_players = row.u("remote");
        f.suppress_volume_reduction = row.u("no_reduce");
        let effects = h.callback(row.w("new_keys"), 0, &f);
        assert_eq!(h.video_state, row.u("video_state"));
        assert_eq!(h.in_help, row.u("in_help"));
        let mut expected = Vec::new();
        if row.n("stop1") != 0 {
            expected.push(Effect::StopSePlayer(1));
        }
        if row.n("stop2") != 0 {
            expected.push(Effect::StopSePlayer(2));
        }
        if row.n("sounds") != 0 {
            expected.push(Effect::PlaySe(row.w("last_sound")));
        }
        if row.n("volume") != 256 {
            expected.push(Effect::BgmVolume(row.w("volume")));
        }
        if row.yes("in_help") {
            expected.push(Effect::SaveCallbacks);
        }
        assert_eq!(
            effects,
            expected,
            "guard NEW={:#x} mode={} enabled={} remote={} R-disabled={}",
            row.w("new_keys"),
            f.button_mode,
            h.enabled,
            row.n("remote"),
            h.r_toggle_disabled
        );
        assert_eq!(row.yes("vblank"), h.in_help == 0);
        assert_eq!(row.yes("hblank"), h.in_help == 0);
        assert_eq!(row.n("cb1"), u64::from(h.video_state == 0));
        assert_eq!(row.n("cb2"), u64::from(h.video_state == 0));
        count += 1;
    }
    assert_eq!(count, 1536);
    let mut intro = 0;
    let mut enable = 0;
    for row in Table::read("enable-intro.csv").rows() {
        let mut h = cold();
        if row.s("kind") == "intro" {
            h.seen_intro = row.u("session_seen");
            h.video_state = 3;
            let mut f = facts(&p);
            f.save_status = row.u("save_status");
            f.saved_seen_intro = row.yes("flag");
            let effects = h.callback(0, 0, &f);
            assert_eq!(
                effects.contains(&Effect::SetSeenIntroFlag),
                row.yes("result")
            );
            assert_eq!(h.menu_state == 9, row.yes("result"));
            assert_eq!(h.seen_intro, row.u("session_after"));
            assert_eq!(
                f.saved_seen_intro || effects.contains(&Effect::SetSeenIntroFlag),
                row.yes("flag_after")
            );
            intro += 1;
        } else {
            h.enabled = row.u("enabled_before");
            h.r_toggle_disabled = row.u("r_disabled_before");
            h.enable(matches!(row.u("quest_state"), 2 | 3));
            assert_eq!(h.enabled, row.u("enabled_after"));
            assert_eq!(h.r_toggle_disabled, row.u("r_disabled_after"));
            enable += 1;
        }
    }
    assert_eq!((intro, enable), (20, 20));
}

#[test]
fn every_original_context_guard_and_saved_owner_matches() {
    let mut count = 0;
    for row in Table::read("contexts.csv").rows() {
        let mut h = cold();
        h.set_context_dont_check_battle(row.w("before"));
        h.backup_context();
        h.set_context(row.u("requested"));
        assert_eq!(h.context, row.w("after"));
        assert_eq!(h.context_backup, row.w("backup"));
        h.restore_context();
        assert_eq!(h.context, row.w("restored"));
        h.set_context_dont_check_battle(row.w("requested"));
        assert_eq!(h.context, row.w("unchecked"));
        // Script_SetHelpContext is the same direct assignment service;
        // no root Game/script runtime is claimed by this model test.
        h.set_context_dont_check_battle(row.w("requested"));
        assert_eq!(h.context, row.w("scripted"));
        count += 1;
    }
    assert_eq!(count, 1296);
}

#[test]
fn all_60704_controlled_source_cursor_states_match() {
    let cancel = content::common_text("Help_Text_Cancel").expect("original CANCEL");
    let mut count = 0;
    let mut totals = [false; 53];
    for row in Table::read("cursor.csv").rows() {
        let mut h = cold();
        h.context = 20;
        h.topic = 2;
        h.level = row.u("level");
        h.max_showed = row.u("max_showed");
        h.top = if h.level == 1 { 21 } else { 4 };
        h.items_above = row.u("above");
        h.cursor_pos = row.u("cursor");
        h.items = (0..row.u("total"))
            .map(|index| MenuItem {
                index: i32::from(index),
                text: cancel,
            })
            .collect();
        assert_eq!(
            !h.move_cursor(row.u("by"), row.yes("dir")),
            row.yes("changed")
        );
        assert_eq!(h.items_above, row.u("above_after"));
        assert_eq!(h.cursor_pos, row.u("cursor_after"));
        assert_eq!(h.input_delay, row.u("delay_after"));
        totals[row.n("total") as usize] = true;
        count += 1;
    }
    assert_eq!(count, 60704);
    assert!(totals[1..].iter().all(|covered| *covered));
}

fn prepared_main(context: u16) -> HelpSystem {
    let mut h = cold();
    h.context = context;
    h.seen_intro = 1;
    h.welcome_end();
    h
}
fn prepared_sub(context: u16, topic: u8, p: &ProgressFacts) -> HelpSystem {
    let mut h = prepared_main(context);
    h.topic = topic;
    h.menu_state = 1;
    assert!(h.menu_callback(0, 0, p, &mut Vec::new()));
    h
}
fn check_menu_fields(h: &HelpSystem, row: &Row<'_>) {
    for (name, actual) in [
        ("after_state", h.menu_state),
        ("level", h.level),
        ("topic_after", h.topic),
        ("scroll_main", h.scroll_main),
        ("scroll_sub", h.scroll_sub),
        ("max_showed", h.max_showed),
        ("above", h.items_above),
        ("cursor", h.cursor_pos),
        ("delay_after", h.input_delay),
    ] {
        assert_eq!(
            actual,
            row.u(name),
            "menu kind={} state={} field={name} NEW={} REPT={} delay={}",
            row.s("kind"),
            row.s("before_state"),
            row.s("new_keys"),
            row.s("repeated"),
            row.s("delay")
        );
    }
    assert_eq!(h.items.len() as u64, row.n("total"));
}

#[test]
fn every_original_menu_state_input_priority_and_delay_matches() {
    let all = progress(24);
    let baseline = ProgressFacts::default();
    let mut covered = [false; 11];
    let mut count = 0;
    for row in Table::read("menu-input.csv").rows() {
        let kind = row.u("kind");
        let mut h = if matches!(kind, 1..=3) {
            prepared_sub(20, 2, &all)
        } else {
            prepared_main(20)
        };
        match kind {
            2 => {
                h.menu_state = 4;
                h.scroll_sub = 1;
            }
            3 => {
                h.scroll_sub = 1;
                h.menu_state = 4;
                assert!(h.menu_callback(0, 0, &all, &mut Vec::new()));
            }
            4 => h.menu_state = 8,
            5 => h.menu_state = 9,
            6 => h.menu_state = 10,
            7 => {
                h.topic = 2;
                h.menu_state = 1;
            }
            8 => {
                h = prepared_sub(20, 2, &all);
                h.menu_state = 2;
            }
            9 => {
                h = prepared_sub(20, 2, &all);
                h.menu_state = 5;
            }
            10 => h.menu_state = 7,
            _ => {}
        }
        h.input_delay = row.u("delay");
        assert_eq!(h.menu_state, row.u("before_state"));
        let mut effects = Vec::new();
        // The frozen C driver prepares kind7 from prepare_main (flags0),
        // while kind1/2/3/8/9 explicitly use prepare_sub(..., progress24).
        // Preserve that service seed rather than changing source expecteds.
        let p = if kind == 7 { &baseline } else { &all };
        let keep = h.menu_callback(row.w("new_keys"), row.w("repeated"), p, &mut effects);
        assert_eq!(keep, row.yes("result"));
        check_menu_fields(&h, &row);
        assert_eq!(
            sound_state(&effects),
            (row.n("sounds"), row.n("last_sound"))
        );
        covered[row.n("before_state") as usize] = true;
        count += 1;
    }
    assert_eq!(count, 3267);
    assert!(covered.iter().all(|state| *state));
}

fn reach_video(target: u8, p: &ProgressFacts) -> HelpSystem {
    let mut h = cold();
    h.context = 20;
    h.seen_intro = 1;
    let f = facts(p);
    let mut keys = SourceKeys::default();
    if target != 0 {
        let frame = keys.read_raw(0x200, 0);
        h.callback(frame.new_keys, frame.repeated, &f);
        while h.video_state < target {
            let raw = if h.video_state == 5 { 2 } else { 0 };
            let frame = keys.read_raw(raw, 0);
            h.callback(frame.new_keys, frame.repeated, &f);
        }
    }
    assert_eq!(h.video_state, target);
    h
}

#[test]
fn controlled_outer_dispatch_and_active_mode_changes_match_every_state() {
    let p = ProgressFacts::default();
    let mut count = 0;
    let mut states = [false; 9];
    for row in Table::read("global-dispatch.csv").rows() {
        let mut h = reach_video(row.u("state_before"), &p);
        let mut f = facts(&p);
        f.button_mode = row.u("mode");
        let effects = if row.yes("save_failed") {
            Vec::new()
        } else {
            h.callback(0, 0, &f)
        };
        assert_eq!(h.video_state, row.u("state_after"));
        assert_eq!(h.in_help, row.u("in_help"));
        let ordinary_callbacks_allowed = !row.yes("save_failed") && h.video_state == 0;
        assert_eq!(
            row.n("cb1"),
            u64::from(ordinary_callbacks_allowed && row.n("callback_mask") & 1 != 0)
        );
        assert_eq!(
            row.n("cb2"),
            u64::from(ordinary_callbacks_allowed && row.n("callback_mask") & 2 != 0)
        );
        assert_eq!(sound_state(&effects).0, row.n("sounds"));
        assert_eq!(
            effects
                .iter()
                .filter(|e| matches!(e, Effect::StopSePlayer(1)))
                .count() as u64,
            row.n("stop1")
        );
        assert_eq!(
            effects
                .iter()
                .filter(|e| matches!(e, Effect::StopSePlayer(2)))
                .count() as u64,
            row.n("stop2")
        );
        if row.u("state_before") == 8 && !row.yes("save_failed") {
            assert_eq!(effects, [Effect::RestoreCallbacks]);
        }
        states[row.n("state_before") as usize] = true;
        count += 1;
    }
    assert_eq!(count, 216);
    assert!(states.iter().all(|state| *state));
}

fn observed_events(effects: &[Effect]) -> Vec<String> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::StopSePlayer(id) => Some(format!("stop:{id}")),
            Effect::PlaySe(id) => Some(format!("sound:{id}")),
            Effect::BgmVolume(v) => Some(format!("volume:{v}")),
            Effect::SetSeenIntroFlag => Some("flagset".to_owned()),
            _ => None,
        })
        .collect()
}
fn source_observed_events(row: &Row<'_>) -> Vec<String> {
    row.s("events")
        .split(';')
        .filter(|event| !event.is_empty())
        .filter_map(|event| {
            if event.starts_with("flagset:") {
                Some("flagset".to_owned())
            } else if ["stop:", "sound:", "volume:"]
                .iter()
                .any(|prefix| event.starts_with(prefix))
            {
                Some(event.to_owned())
            } else {
                None
            }
        })
        .collect()
}

// Named phase services are the source calls projected through root's Effect
// API. Raw GBA entities are not fabricated inside HelpSystem for a test pass.
fn phase_services(before: u8, after: u8) -> Vec<Effect> {
    match (before, after) {
        (0, 1) => vec![Effect::SaveCallbacks],
        (1, 2) => vec![
            Effect::SaveMapTiles,
            Effect::SaveMapGpuRegs,
            Effect::SaveMapTextColors,
        ],
        (2, 3) => vec![Effect::LoadHelpGraphics],
        (4, 5) => vec![Effect::EnableHelpDisplay],
        (6, 7) => vec![
            Effect::RestoreMapTiles,
            Effect::FillPalettesWithHelpBackdrop,
        ],
        (7, 8) => vec![Effect::RestoreMapTextColors, Effect::RestoreGpuRegs],
        (8, 0) => vec![Effect::RestoreCallbacks],
        _ => Vec::new(),
    }
}
fn service_events(effects: &[Effect]) -> Vec<Effect> {
    effects
        .iter()
        .filter(|e| {
            !matches!(
                e,
                Effect::StopSePlayer(_)
                    | Effect::PlaySe(_)
                    | Effect::BgmVolume(_)
                    | Effect::SetSeenIntroFlag
            )
        })
        .copied()
        .collect()
}
fn source_service_copies(effects: &[Effect]) -> u64 {
    effects
        .iter()
        .map(|e| match e {
            Effect::SaveMapTiles | Effect::RestoreMapTiles => 1,
            Effect::LoadHelpGraphics => 2,
            _ => 0,
        })
        .sum()
}
fn frame_fields(h: &HelpSystem, row: &Row<'_>) {
    for (field, actual) in [
        ("video_after", h.video_state),
        ("menu_after", h.menu_state),
        ("delay_after", h.input_delay),
        ("level", h.level),
        ("topic", h.topic),
        ("scroll_main", h.scroll_main),
        ("scroll_sub", h.scroll_sub),
        ("max_showed", h.max_showed),
        ("above", h.items_above),
        ("cursor", h.cursor_pos),
    ] {
        assert_eq!(
            actual,
            row.u(field),
            "physical scenario={} tick={} field={field}",
            row.s("scenario"),
            row.s("tick")
        );
    }
    assert_eq!(h.context, row.w("context"));
    assert_eq!(h.in_help, row.u("in_help"));
    assert_eq!(h.items.len() as u64, row.n("total"));
    assert_eq!(h.renderer.glyph_height(), row.u("glyph_height"));
    assert_eq!(
        h.renderer.text_colors(),
        [row.u("fg"), row.u("bg"), row.u("shadow")],
        "source global text colors scenario={} tick={}",
        row.s("scenario"),
        row.s("tick")
    );
}
fn physical_trace(stem: &str, expected_rows: u64, navigation: bool) {
    let table = Table::read(&format!("{stem}.csv"));
    let buffers = std::fs::read(fixture(&format!("{stem}-buffer.bin"))).expect("C buffers");
    let vram = std::fs::read(fixture(&format!("{stem}-vram.bin"))).expect("C VRAM");
    let all = progress(24);
    let mut h = cold();
    let mut keys = SourceKeys::default();
    let mut scenario_before = None;
    let mut saved_flag = false;
    let mut volume = 256;
    let mut sound_count = 0;
    let mut last_sound = 0;
    let mut stop1 = 0;
    let mut stop2 = 0;
    let mut callbacks_enabled = true;
    let mut cb1 = 0;
    let mut cb2 = 0;
    let mut service_copies = 0;
    let mut count = 0;
    let mut states = [false; 9];
    let mut levels = [false; 3];
    let mut max_above = 0;
    for row in table.rows() {
        let scenario = row.u("scenario");
        if scenario_before != Some(scenario) {
            h = cold();
            keys = SourceKeys::default();
            h.context = if !navigation && scenario == 10 { 1 } else { 20 };
            h.seen_intro = u8::from(navigation || scenario & 1 != 0);
            h.r_toggle_disabled = u8::from(!navigation && scenario == 3);
            // The C navigation driver seeds session_seen=1 independently of
            // the persisted intro flag, which remains0 after progress(24).
            saved_flag = !navigation && h.seen_intro == 1;
            volume = 256;
            sound_count = 0;
            last_sound = 0;
            stop1 = 0;
            stop2 = 0;
            callbacks_enabled = true;
            cb1 = 0;
            cb2 = 0;
            service_copies = 0;
            scenario_before = Some(scenario);
            assert_eq!(row.n("tick"), 0);
        }
        if !navigation && scenario == 11 && row.n("tick") >= 5 {
            h.enabled = 0;
        }
        let mut f = facts(&all);
        f.button_mode = row.u("mode");
        f.save_status = if !navigation && scenario == 4 {
            0
        } else if !navigation && scenario == 5 {
            2
        } else {
            1
        };
        f.saved_seen_intro = saved_flag;
        f.suppress_volume_reduction = u8::from(!navigation && scenario == 2);
        let frame = keys.read_raw(row.w("raw"), f.button_mode);
        assert_eq!(
            (frame.new_raw, frame.new_keys, frame.repeated, keys.counter),
            (
                row.w("new_raw"),
                row.w("new_keys"),
                row.w("repeated"),
                row.w("counter")
            )
        );
        assert_eq!(
            (h.video_state, h.menu_state, h.input_delay),
            (
                row.u("video_before"),
                row.u("menu_before"),
                row.u("delay_before")
            )
        );
        let effects = h.callback(frame.new_keys, frame.repeated, &f);
        assert_eq!(
            observed_events(&effects),
            source_observed_events(&row),
            "physical source observable effect order scenario={scenario} tick={}",
            row.s("tick")
        );
        assert_eq!(
            service_events(&effects),
            phase_services(row.u("video_before"), row.u("video_after"))
        );
        for e in &effects {
            match e {
                Effect::SetSeenIntroFlag => saved_flag = true,
                Effect::BgmVolume(v) => volume = u64::from(*v),
                Effect::PlaySe(id) => {
                    sound_count += 1;
                    last_sound = u64::from(*id);
                }
                Effect::StopSePlayer(1) => stop1 += 1,
                Effect::StopSePlayer(2) => stop2 += 1,
                Effect::SaveCallbacks => callbacks_enabled = false,
                Effect::RestoreCallbacks => callbacks_enabled = true,
                _ => {}
            }
        }
        if h.video_state == 0 {
            cb1 += 1;
            cb2 += 1;
        }
        assert_eq!(
            (volume, sound_count, last_sound, stop1, stop2),
            (
                row.n("volume"),
                row.n("sounds"),
                row.n("last_sound"),
                row.n("stop1"),
                row.n("stop2")
            )
        );
        assert_eq!(saved_flag, row.yes("intro_flag"));
        assert_eq!(
            (callbacks_enabled, callbacks_enabled),
            (row.yes("vblank"), row.yes("hblank"))
        );
        assert_eq!((cb1, cb2), (row.n("cb1"), row.n("cb2")));
        service_copies += source_service_copies(&effects);
        assert_eq!(
            h.renderer.commit_count() + service_copies,
            row.n("copy_calls"),
            "every original explicit CommitTilemap scenario={scenario} tick={}",
            row.s("tick")
        );
        frame_fields(&h, &row);
        let offset = row.n("buffer_offset") as usize;
        let scope = format!("{stem} scenario={scenario} tick={}", row.s("tick"));
        bytes_match(
            h.renderer.buffer(),
            &buffers[offset..offset + 0x4000],
            &scope,
        );
        assert_eq!(fnv(h.renderer.buffer()), row.hex("buffer_fnv64"));
        // Source VRAM matches the committed HELP cache once HELP has committed.
        // Restoration/blank-display entities are emitted services, not invented
        // fields or a false claim that this software model contains GPU state.
        if matches!(h.video_state, 4..=6) {
            let offset = row.n("vram_offset") as usize;
            bytes_match(
                h.renderer.committed_buffer(),
                &vram[offset..offset + 0x4000],
                &format!("{scope} committed"),
            );
            assert_eq!(fnv(h.renderer.committed_buffer()), row.hex("vram_fnv64"));
        }
        states[h.video_state as usize] = true;
        levels[h.level as usize] = true;
        max_above = max_above.max(h.items_above);
        count += 1;
    }
    assert_eq!(count, expected_rows);
    assert!(states.iter().all(|state| *state));
    if navigation {
        assert!(levels.iter().all(|level| *level));
        assert_eq!(max_above, 29);
    }
}

#[test]
fn unchanged_c_physical_lifecycle_has_identical_fields_effects_buffers_and_commits() {
    physical_trace("lifecycle", 420, false);
}
#[test]
fn unchanged_c_physical_navigation_long_holds_and_all_three_levels_match() {
    physical_trace("navigation", 624, true);
}

#[test]
fn every_reachable_source_menu_render_matches_214_complete_buffers() {
    let table = Table::read("menu-render.csv");
    let expected = std::fs::read(fixture("menu-render-buffer.bin")).expect("C menu buffers");
    let mut count = 0;
    for row in table.rows() {
        let p = progress(row.u("progress_case"));
        let h = if row.u("topic") == 5 {
            prepared_main(row.w("context"))
        } else {
            prepared_sub(row.w("context"), row.u("topic"), &p)
        };
        let actual_ids = h
            .items
            .iter()
            .map(|item| item.index.to_string())
            .collect::<Vec<_>>()
            .join(";");
        assert_eq!(actual_ids, row.s("ids"));
        assert_eq!(h.items.len() as u64, row.n("total"));
        assert_eq!(
            (
                h.max_showed,
                h.items_above,
                h.cursor_pos,
                h.input_delay,
                h.menu_state
            ),
            (
                row.u("max_showed"),
                row.u("above"),
                row.u("cursor"),
                row.u("delay"),
                row.u("menu_state")
            )
        );
        assert_eq!(h.renderer.commit_count(), row.n("copy_calls"));
        assert_eq!(h.renderer.glyph_height(), row.u("glyph_height"));
        assert_eq!(
            h.renderer.text_colors(),
            [row.u("fg"), row.u("bg"), row.u("shadow")]
        );
        let offset = row.n("buffer_offset") as usize;
        bytes_match(
            h.renderer.buffer(),
            &expected[offset..offset + 0x4000],
            &format!(
                "menu-render C case{} context{} topic{} progress{}",
                row.s("case"),
                row.s("context"),
                row.s("topic"),
                row.s("progress_case")
            ),
        );
        assert_eq!(fnv(h.renderer.buffer()), row.hex("buffer_fnv64"));
        count += 1;
    }
    assert_eq!(count, 214);
}

#[test]
fn all_177_original_question_answer_pairs_match_both_bill_states_and_commits() {
    let table = Table::read("item-render.csv");
    let expected = std::fs::read(fixture("item-render-buffer.bin")).expect("C QA buffers");
    let p = ProgressFacts::default();
    let mut pairs = [0; 5];
    let mut count = 0;
    for row in table.rows() {
        let mut h = cold();
        let seed = std::array::from_fn(|i| (i as u8).wrapping_mul(13).wrapping_add(7));
        h.renderer.seed_buffer(&seed);
        set_vars(&mut h, row.yes("bill"));
        h.topic = row.u("topic");
        h.scroll_sub = row.u("item");
        h.menu_state = 4;
        let item = content::item(
            Topic::from_raw(h.topic).expect("source topic"),
            h.scroll_sub,
        )
        .expect("source pair");
        assert_eq!(
            (item.label.symbol, item.body.symbol),
            (row.s("question"), row.s("answer"))
        );
        let mut effects = Vec::new();
        assert!(h.menu_callback(0, 0, &p, &mut effects));
        assert!(effects.is_empty());
        assert_eq!(
            (h.menu_state, h.level),
            (row.u("menu_after"), row.u("level_after"))
        );
        assert_eq!(h.renderer.commit_count(), row.n("copy_calls"));
        assert_eq!(h.renderer.glyph_height(), row.u("glyph_height"));
        assert_eq!(
            h.renderer.text_colors(),
            [row.u("fg"), row.u("bg"), row.u("shadow")]
        );
        let offset = row.n("buffer_offset") as usize;
        bytes_match(
            h.renderer.buffer(),
            &expected[offset..offset + 0x4000],
            &format!(
                "source QA topic{} item{} bill{}",
                h.topic,
                h.scroll_sub,
                row.s("bill")
            ),
        );
        assert_eq!(fnv(h.renderer.buffer()), row.hex("buffer_fnv64"));
        pairs[h.topic as usize] += 1;
        count += 1;
    }
    assert_eq!(count, 354);
    assert_eq!(pairs, [88, 96, 86, 14, 70]);
}
