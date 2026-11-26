use super::*;
const TRACE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/recreation-pokedex-native/oracle/controller-host-003/trace-a.csv"
));

#[test]
fn pokedex_native_original_main_tasks_complete_callback_routes() {
    let mut owner = None;
    let mut previous_case = usize::MAX;
    let mut rows = 0;
    let mut mismatches = Vec::new();
    let mut mismatch_counts = std::collections::BTreeMap::new();
    let mut coverage = std::collections::BTreeSet::new();
    let mut returns = 0;
    for line in TRACE.lines().skip(1) {
        let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(r.len(), 36);
        let case = r[0] as usize;
        if case != previous_case {
            let mut snapshot = Snapshot {
                national: case & 1 != 0,
                button_mode: if case & 2 != 0 { 1 } else { 2 },
                ..Snapshot::default()
            };
            snapshot.areas.unlocked_sevii = 127;
            for i in 0..386 {
                snapshot.flags.seen[i] = case % 3 != 2 || (i + 1) % 3 != 0;
                snapshot.flags.caught[i] =
                    snapshot.flags.seen[i] && (case % 3 != 2 || (i + 1) % 5 != 0);
            }
            owner = Some(PokedexScreen::new(snapshot));
            previous_case = case;
        }
        let o = owner.as_mut().unwrap();
        o.vblank();
        o.tick_channels(
            &InputState::from_explicit_channels(r[3] as u16, 0, r[2] as u16),
            r[4] as u16,
        );
        let effects = o.take_effects();
        let cry = effects
            .iter()
            .find_map(|e| {
                if let Effect::Cry(name) = e {
                    firered_data::pokedex::species_numbers::native_species_id(name)
                } else {
                    None
                }
            })
            .unwrap_or(0) as u32;
        let se5 = effects
            .iter()
            .filter(|e| matches!(e, Effect::PlaySe(5)))
            .count() as u32;
        let se107 = effects
            .iter()
            .filter(|e| matches!(e, Effect::PlaySe(107)))
            .count() as u32;
        let cb = match o.callback {
            Callback::Open => 0,
            Callback::Main => 1,
            Callback::Close(_) => 2,
            Callback::Done => 3,
        };
        let main = match o.main_task {
            MainTask::Top => 0,
            MainTask::Numerical => 1,
            MainTask::Characteristic => 2,
            MainTask::Category => 3,
            MainTask::Mon => 4,
        };
        let s = &o.screen;
        let (top, row) = o.order_cursor();
        let values = [
            cb,
            main,
            u32::from(s.state),
            s.data[0].into(),
            s.data[1].into(),
            o.palettes.active.into(),
            o.palettes.y.into(),
            o.palettes.obj.into(),
            o.palettes.pending,
            o.palettes.disabled.into(),
            o.graphics.dma_busy().into(),
            s.mode_select_cursor_pos.into(),
            s.mode_select_items_above.into(),
            s.dex_order_id.into(),
            top.into(),
            row.into(),
            s.ordered_dex_count.into(),
            s.characteristic_menu_input,
            s.category.into(),
            s.page_num.into(),
            s.category_cursor_pos_in_page.into(),
            s.num_mons_on_page.into(),
            s.parent_of_category_menu.into(),
            s.dex_species.into(),
            s.category_page_selection_cursor_timer.into(),
            cry,
            se5,
            se107,
        ];
        let names = [
            "cb",
            "main",
            "state",
            "d0",
            "d1",
            "fade",
            "y",
            "obj",
            "pending",
            "disabled",
            "dma",
            "top",
            "row",
            "order",
            "otop",
            "orow",
            "count",
            "selection",
            "category",
            "page",
            "slot",
            "num",
            "parent",
            "species",
            "timer",
            "cry",
            "se5",
            "se107",
        ];
        for (i, actual) in values.into_iter().enumerate() {
            if actual != r[i + 5] {
                *mismatch_counts.entry((case, names[i])).or_insert(0usize) += 1;
                if mismatches.len() < 80 {
                    mismatches.push(format!(
                        "case{case} cb{} {}:Rust{actual} C{}",
                        r[1],
                        names[i],
                        r[i + 5]
                    ));
                }
            }
        }
        coverage.insert((main, s.state));
        if cb == 3 {
            returns += 1;
        }
        rows += 1;
    }
    assert!(
        mismatches.is_empty(),
        "{}\ncomplete-case/field-counts: {:?}",
        mismatches.join("\n"),
        mismatch_counts
    );
    assert_eq!(rows, 5266);
    assert_eq!(returns, 12);
    for state in [
        8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    ] {
        assert!(coverage.contains(&(3, state)), "category state {state}");
    }
}

#[test]
fn pokedex_native_palette_rgb555_and_pending_load_writes() {
    let mut p = Palettes::default();
    p.disabled = false;
    p.unfaded.fill(0x7fff);
    p.faded = p.unfaded;
    p.begin(u32::MAX, 0, 16, 0);
    assert!(p.obj);
    assert_eq!(p.shown[0], 0x7fff);
    p.vblank();
    p.update();
    assert_eq!(p.y, 2);
    assert_eq!(p.faded[256], 0x7fff);
    let old = p.faded;
    p.update();
    assert_eq!(p.faded, old, "pending selected mask blocks another pass");
    p.vblank();
    p.update();
    assert_eq!(p.faded[0], 0x6f7b);
    assert_eq!(p.faded[256], 0x7fff);
    p.unfaded[0] = 0x1f;
    p.faded[0] = 0x1f;
    p.vblank();
    assert_eq!(p.shown[0], 0x1f, "LoadPalette is not a second fade tint");
}

const LISTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/recreation-pokedex-native/oracle/controller-host-001/list-inputs.csv"
));
#[test]
fn pokedex_native_list_all_key_masks_original_header_scroll_and_priority() {
    let mut cases = 0;
    let mut records = 0;
    for line in LISTS.lines().skip(1) {
        let r: Vec<u64> = line.split(',').map(|n| n.parse().unwrap()).collect();
        assert_eq!(r.len(), 6);
        let items: Vec<i32> = if r[0] < 2 {
            data::toc(r[0] == 1).iter().map(|v| v.id).collect()
        } else {
            (0..r[1] as i32).map(|v| 65537 + v).collect()
        };
        let mut hash = 14695981039346656037u64;
        for mask in 0..1024 {
            let (mut top, mut row) = (r[2] as u16, r[3] as u16);
            let (result, changed) = list_input(&items, &mut top, &mut row, r[0] >= 2, mask, mask);
            for n in [
                u32::from(top),
                u32::from(row),
                result as u32,
                u32::from(changed),
            ] {
                for byte in n.to_le_bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
                }
            }
            cases += 1;
        }
        assert_eq!(
            hash, r[4],
            "kind{} count{} scroll{} row{}",
            r[0], r[1], r[2], r[3]
        );
        records += 1;
    }
    assert_eq!(records, 596);
    assert_eq!(cases, 610304);
}

#[test]
fn pokedex_native_empty_order_safe_input_does_not_create_seen_species() {
    // Native ListMenu maxShowed=0 can read old list allocation or underflow.
    // Host zero-item safety leaves the list blank and still permits B exit.
    for mask in 0..1024 {
        let (mut top, mut row) = (0, 0);
        let (result, moved) = list_input(&[], &mut top, &mut row, true, mask, mask);
        assert!(!moved);
        assert_eq!((top, row), (0, 0));
        if mask & 1 != 0 {
            assert_eq!(result, 0);
        } else if mask & 2 != 0 {
            assert_eq!(result, -2);
        } else {
            assert_eq!(result, -1);
        }
    }
}

#[test]
fn pokedex_native_only_hoenn_seen_empty_kanto_uses_real_owner_callbacks() {
    let mut snapshot = Snapshot {
        national: true,
        ..Snapshot::default()
    };
    snapshot.flags.seen[251] = true; // National252 TREECKO; no Kanto seen/caught.
    let mut owner = PokedexScreen::new(snapshot);
    fn callback(owner: &mut PokedexScreen, key: u16) {
        owner.vblank();
        owner.tick_channels(&InputState::from_explicit_channels(key, 0, key), key);
    }
    fn wait(owner: &mut PokedexScreen, main: MainTask) {
        for _ in 0..160 {
            if owner.main_task == main && owner.input_ready() {
                return;
            }
            callback(owner, 0);
        }
        panic!("callback-ready gate {:?}", owner.debug_state());
    }
    wait(&mut owner, MainTask::Top);
    assert_eq!(owner.screen.num_seen_kanto, 0);
    assert_eq!(owner.screen.num_seen_national, 1);
    callback(&mut owner, 1);
    wait(&mut owner, MainTask::Numerical);
    assert_eq!(owner.screen.ordered_dex_count, 0);
    for mask in [1, 64, 128, 16, 32, 1 | 2, 1 | 64 | 128] {
        callback(&mut owner, mask);
        assert_eq!(owner.main_task, MainTask::Numerical);
        assert_eq!(owner.screen.state, 6);
        assert_ne!(owner.screen.dex_species, 65535);
        assert_eq!(owner.order_cursor(), (0, 0));
    }
    callback(&mut owner, 2);
    wait(&mut owner, MainTask::Top);
    // The same seen-only snapshot has zero TYPE records as well.
    for _ in 0..24 {
        let i =
            usize::from(owner.screen.mode_select_cursor_pos + owner.screen.mode_select_items_above);
        if data::toc(true)[i].id == 11 {
            break;
        }
        callback(&mut owner, 128);
    }
    let i = usize::from(owner.screen.mode_select_cursor_pos + owner.screen.mode_select_items_above);
    assert_eq!(data::toc(true)[i].id, 11);
    callback(&mut owner, 1);
    wait(&mut owner, MainTask::Characteristic);
    assert_eq!(owner.screen.ordered_dex_count, 0);
    for mask in [1, 64, 128, 16, 32, 1 | 2] {
        callback(&mut owner, mask);
        assert_eq!(owner.main_task, MainTask::Characteristic);
        assert_eq!(owner.screen.state, 6);
        assert_ne!(owner.screen.dex_species, 65535);
    }
    callback(&mut owner, 2);
    wait(&mut owner, MainTask::Top);
    callback(&mut owner, 2);
    for _ in 0..100 {
        callback(&mut owner, 0);
        if owner.callback == Callback::Done {
            break;
        }
    }
    assert_eq!(owner.callback, Callback::Done);
    assert!(owner.take_effects().contains(&Effect::ReturnToField));
}
