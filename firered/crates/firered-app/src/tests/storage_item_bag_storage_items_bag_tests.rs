//! Frozen original C PCBOX caller and ListMenu domains. These tests compare
//! source callback state/selection/sound, not ARM/OAM devices or text timing
//! hidden behind the oracle's explicitly controlled async printer service.
use super::*;
use std::io::{BufRead, BufReader};

fn rows(name: &str) -> impl Iterator<Item = Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures")
        .join(name);
    let mut lines = BufReader::new(std::fs::File::open(path).unwrap()).lines();
    let header = lines.next().unwrap().unwrap();
    assert!(header.starts_with("case,"));
    lines.map(|l| l.unwrap().split(',').map(str::to_owned).collect())
}
fn n(r: &[String], i: usize) -> u16 {
    r[i].parse().unwrap()
}
fn screen(kind: u16) -> BagScreen {
    match kind {
        0 => BagScreen::Main,
        1 => BagScreen::TmCase,
        2 => BagScreen::BerryPouch,
        _ => panic!("kind"),
    }
}
fn task_id(b: &PcItemBag) -> u16 {
    match b.task {
        Task::Main => match b.screen {
            BagScreen::Main => 0,
            BagScreen::TmCase => 6,
            BagScreen::BerryPouch => 10,
        },
        Task::Context => match b.screen {
            BagScreen::Main => 1,
            BagScreen::TmCase => 7,
            BagScreen::BerryPouch => 11,
        },
        Task::WaitA | Task::Printing => 2,
        Task::StartFade => match b.screen {
            BagScreen::Main => 3,
            BagScreen::TmCase => 8,
            BagScreen::BerryPouch => 12,
        },
        Task::WaitFade => match b.screen {
            BagScreen::Main => 4,
            BagScreen::TmCase => 9,
            BagScreen::BerryPouch => 13,
        },
        Task::PocketSwitch => 5,
        Task::Done | Task::Initialize => 255,
    }
}
fn se_delta(sfx: &SfxBus, before: u32) -> Vec<u16> {
    let count = (sfx.total() - before) as usize;
    sfx.recent()
        .iter()
        .rev()
        .take(count)
        .map(|e| e.id)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}
fn oracle_se(events: &str) -> Vec<u16> {
    events
        .split('|')
        .filter_map(|e| e.strip_prefix("se:").map(|id| id.parse().unwrap()))
        .collect()
}
fn base(kind: u16, pocket: u16, row: u16) -> PcItemBag {
    let mut b = PcItemBag::new(false);
    b.screen = screen(kind);
    b.task = Task::Main;
    b.memory.pocket = pocket as u8;
    b.visual_pocket = pocket as u8;
    b.position = BagPosition { scroll: 0, row };
    b.max_showed = 3;
    b.selected_item = 499;
    b.rows = (0..2)
        .map(|i| BagRow {
            item_id: match kind {
                0 => match pocket {
                    0 => 13,
                    1 => 360,
                    2 => 1,
                    _ => unreachable!(),
                },
                1 => 289 + i,
                2 => 133 + i,
                _ => unreachable!(),
            },
            quantity: 7 + i,
        })
        .collect();
    if kind == 0 {
        b.main_rows[pocket as usize] = b.rows.clone();
    }
    b
}

#[test]
fn storage_items_bag_all_8524800_original_list_inputs_keep_selection_scroll_and_sound_callback_counts(
) {
    let mut count = 0;
    let mut cases = 0u64;
    for r in rows("list-hashes.csv") {
        assert_eq!(n(&r, 0) as usize, count);
        let kind = n(&r, 1);
        let total = n(&r, 2);
        let max = n(&r, 3);
        let seed = BagPosition {
            scroll: n(&r, 4),
            row: n(&r, 5),
        };
        let channel = n(&r, 6);
        let mut h = 14695981039346656037u64;
        for mask in 0..1024u16 {
            let mut p = seed;
            let new = if channel == 1 { 0 } else { mask };
            let repeated = if channel == 0 { 0 } else { mask };
            let (result, changed) = p.process(new, repeated, total, max, kind == 1);
            fn feed(h: &mut u64, bytes: &[u8]) {
                for &byte in bytes {
                    *h = (*h ^ u64::from(byte)).wrapping_mul(1099511628211);
                }
            }
            feed(&mut h, &result.to_le_bytes());
            feed(&mut h, &p.scroll.to_le_bytes());
            feed(&mut h, &p.row.to_le_bytes());
            feed(&mut h, &u16::from(changed).to_le_bytes());
            feed(&mut h, &u16::from(changed).to_le_bytes());
            cases += 1;
        }
        assert_eq!(h, r[7].parse::<u64>().unwrap(), "list row {count}: {r:?}");
        count += 1;
    }
    assert_eq!(count, 8325);
    assert_eq!(cases, 8_524_800);
}

#[test]
fn storage_items_bag_all_327680_raw_id_pocket_admissibility_callbacks() {
    let mut count = 0;
    for r in rows("bag-admissibility.csv") {
        assert_eq!(r[0].parse::<usize>().unwrap(), count);
        let actual = admissibility(n(&r, 1), n(&r, 2) as u8);
        let (task, callback, message, events) = match actual {
            Admissibility::Give => (3, 0, -1, "bag_close"),
            Admissibility::Mail => (2, 0, 1, "message:1"),
            Admissibility::Important => (2, 0, 2, "message:2"),
            Admissibility::Tm => (4, 3, -1, "fade_begin"),
            Admissibility::Berry => (4, 4, -1, "fade_begin"),
        };
        assert_eq!(
            (task, callback, message, events),
            (
                n(&r, 3),
                n(&r, 4),
                r[5].parse::<i32>().unwrap(),
                r[6].as_str()
            ),
            "admissibility row {count}"
        );
        count += 1;
    }
    assert_eq!(count, 327680);
}

#[test]
fn storage_items_bag_all_65536_original_tm_pc_raw_ids_reject_eight_hms_only() {
    let mut count = 0;
    for r in rows("bag-tm-give.csv") {
        assert_eq!(n(&r, 0) as usize, count);
        let hm = !tm_can_be_held(n(&r, 1));
        let actual = if hm {
            (2, 0, 2, "message:2")
        } else {
            (9, 1, -1, "fade_begin")
        };
        assert_eq!(
            actual,
            (
                n(&r, 2),
                n(&r, 3),
                r[4].parse::<i32>().unwrap(),
                r[5].as_str()
            ),
            "TM row {count}"
        );
        count += 1;
    }
    assert_eq!(count, 65536);
}

#[test]
fn storage_items_bag_all_55296_original_pocket_input_priorities_and_modes() {
    let mut count = 0;
    for r in rows("bag-pocket-input.csv") {
        assert_eq!(n(&r, 0) as usize, count);
        let dir = pocket_direction(n(&r, 1) as u8, n(&r, 2) as u8, n(&r, 3) as u8, n(&r, 4));
        assert_eq!(
            match dir {
                -1 => 1,
                1 => 2,
                _ => 0,
            },
            n(&r, 6),
            "pocket row {count}"
        );
        assert_eq!(
            if dir == 0 { "" } else { "se:246" },
            r[7],
            "pocket sound row {count}"
        );
        count += 1;
    }
    assert_eq!(count, 55296);
}

#[test]
fn storage_items_bag_all_184320_live_caller_states_use_original_new_repeat_and_guards() {
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    let mut sfx = SfxBus::new();
    let mut count = 0;
    for r in rows("bag-caller.csv") {
        assert_eq!(r[0].parse::<usize>().unwrap(), count);
        let kind = n(&r, 1);
        let mut b = base(kind, n(&r, 2), n(&r, 3));
        let guard = n(&r, 6);
        if guard == 1 {
            b.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
        }
        if guard == 2 {
            b.win_animation = Some((64, 16));
        }
        b.link_busy = guard == 3;
        let before = sfx.total();
        assert_eq!(b.tick(n(&r, 4), n(&r, 5), &mut bag, items, &mut sfx), None);
        assert_eq!(task_id(&b), n(&r, 7), "caller task row {count}");
        assert_eq!(b.selected_item, n(&r, 8), "caller selected row {count}");
        assert_eq!(
            (b.position.scroll, b.position.row),
            (n(&r, 9), n(&r, 10)),
            "caller cursor row {count}"
        );
        assert_eq!(
            se_delta(&sfx, before),
            oracle_se(&r[14]),
            "caller sounds row {count}"
        );
        assert!(b.message.is_none());
        assert_eq!(r[11], "-1");
        assert_eq!(r[12], "0");
        assert_eq!(r[13], "0");
        assert!(bag.slots.is_empty());
        count += 1;
    }
    assert_eq!(count, 184320);
}

#[test]
fn storage_items_bag_all_3072_original_wait_a_masks_do_not_accept_b_or_repeat() {
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    let mut sfx = SfxBus::new();
    let mut count = 0;
    for r in rows("bag-wait-ack.csv") {
        assert_eq!(n(&r, 0) as usize, count);
        let mut b = PcItemBag::new(false);
        b.task = Task::WaitA;
        b.message = Some(BagMessage::MailCantWrite);
        let before = sfx.total();
        b.tick(n(&r, 1), n(&r, 2), &mut bag, items, &mut sfx);
        assert_eq!(task_id(&b), n(&r, 3));
        assert_eq!(se_delta(&sfx, before), oracle_se(&r[4]));
        assert_eq!(b.message.is_none(), n(&r, 1) & A != 0);
        count += 1;
    }
    assert_eq!(count, 3072);
}

#[test]
fn storage_items_bag_original_108_pocket_clock_callbacks_keep_twelve_rows_and_mid_reversal() {
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    let mut sfx = SfxBus::new();
    let mut count = 0;
    let mut b = PcItemBag::new(false);
    for r in rows("bag-pocket-clocks.csv") {
        let case = n(&r, 0);
        let cb = n(&r, 1);
        if cb == 0 {
            b = base(0, 1, 0);
            b.switch_pocket(if case < 3 { -1 } else { 1 });
        }
        let before = sfx.total();
        b.tick(n(&r, 2), 0, &mut bag, items, &mut sfx);
        assert_eq!(b.memory.pocket, n(&r, 3) as u8, "clock {case}/{cb}");
        assert_eq!(task_id(&b), n(&r, 4), "clock task {case}/{cb}");
        assert_eq!(b.switch_direction, r[5].parse::<i8>().unwrap());
        assert_eq!(b.switch_counter, r[6].parse::<i16>().unwrap());
        assert_eq!(b.switch_state, n(&r, 7) as u8);
        assert_eq!(se_delta(&sfx, before), oracle_se(&r[8]));
        count += 1;
    }
    assert_eq!(count, 108);
}

#[test]
fn storage_items_bag_source_fade_waits_main_window_but_not_tm_or_berry_window() {
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    let mut sfx = SfxBus::new();
    let mut count = 0;
    for r in rows("bag-fade.csv") {
        let kind = n(&r, 1);
        let mut b = base(kind, 0, 0);
        b.task = Task::WaitFade;
        b.destination = if kind == 0 {
            if n(&r, 4) == 0 {
                Destination::Storage
            } else {
                Destination::Tm
            }
        } else if n(&r, 4) == 0 {
            Destination::Parent
        } else {
            Destination::Storage
        };
        if n(&r, 2) != 0 {
            b.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
        }
        if n(&r, 3) != 0 {
            b.win_animation = Some((64, 16));
        }
        let result = b.tick(0, 0, &mut bag, items, &mut sfx);
        let task = task_id(&b);
        assert_eq!(task, n(&r, 5), "fade {r:?}");
        let callback = if task != 255 {
            0
        } else {
            match b.destination {
                Destination::Storage => 1,
                Destination::Parent => 2,
                Destination::Tm => 3,
                Destination::Berry => 4,
            }
        };
        assert_eq!(callback, n(&r, 6), "fade callback {r:?}");
        assert_eq!(result.is_some(), task == 255 && callback == 1);
        count += 1;
    }
    assert_eq!(count, 24);
}

#[test]
fn storage_items_bag_cancel_returns_parent_and_sort_persists_without_giving_or_teaching() {
    let items = ItemDb::shared();
    let mut bag = Bag::starter();
    bag.slots.extend([
        ("TM01".into(), 2),
        ("HM01".into(), 1),
        ("TM50".into(), 3),
        ("PERSIM_BERRY".into(), 4),
        ("CHERI_BERRY".into(), 5),
    ]);
    let before = bag.clone();
    let mut b = PcItemBag::new(false);
    let mut sfx = SfxBus::new();
    b.screen = BagScreen::TmCase;
    b.initialize(&mut bag, items);
    assert_eq!(
        b.rows.iter().map(|r| r.item_id).collect::<Vec<_>>(),
        vec![339, 289, 338]
    );
    b.fade = None;
    b.task = Task::Main;
    assert_eq!(b.tick(B, 0, &mut bag, items, &mut sfx), None);
    for _ in 0..64 {
        assert_eq!(b.tick(0, 0, &mut bag, items, &mut sfx), None);
        if b.screen == BagScreen::Main && b.task == Task::Main {
            break;
        }
    }
    assert_eq!(b.screen, BagScreen::Main);
    assert_eq!(b.task, Task::Main);
    for (name, q) in &before.slots {
        assert_eq!(bag.count(name), *q);
    }
    b.screen = BagScreen::BerryPouch;
    b.task = Task::Initialize;
    b.tick(0, 0, &mut bag, items, &mut sfx);
    assert_eq!(
        b.rows.iter().map(|r| r.item_id).collect::<Vec<_>>(),
        vec![133, 140]
    );
    assert_eq!(b.help_context(), 9);
}

#[test]
fn storage_items_bag_all_43_original_physical_sort_compact_and_hm_rotation_profiles() {
    fn parse(s: &str) -> Vec<BagRow> {
        s.split('|')
            .map(|pair| {
                let (id, q) = pair.split_once(':').unwrap();
                BagRow {
                    item_id: id.parse().unwrap(),
                    quantity: q.parse().unwrap(),
                }
            })
            .collect()
    }
    let mut count = 0;
    for r in rows("bag-sort.csv") {
        assert_eq!(n(&r, 0) as usize, count);
        let mut actual = parse(&r[5]);
        assert!(
            sort_physical(&mut actual, n(&r, 2) as u8),
            "defined source sort {count}"
        );
        assert_eq!(
            actual,
            parse(&r[6]),
            "all physical rows source sort {count}"
        );
        // Oracle count helper runs on a copy after the primary sort, exactly
        // as each caller does, then restores the primary physical result.
        let mut count_copy = actual;
        sort_physical(&mut count_copy, if n(&r, 1) == 4 { 1 } else { 0 });
        let total = count_copy.iter().take_while(|s| s.item_id != 0).count() as u16;
        assert_eq!(total, n(&r, 3));
        assert_eq!(
            (total + 1).min(if n(&r, 1) < 3 {
                6
            } else if n(&r, 1) == 3 {
                5
            } else {
                7
            }),
            n(&r, 4)
        );
        count += 1;
    }
    assert_eq!(count, 43);
}

#[test]
fn storage_items_bag_help_context_changes_only_in_fresh_blocking_loader_and_parent_retains_it() {
    let items = ItemDb::shared();
    let mut bag = Bag::starter();
    let mut sfx = SfxBus::new();
    let mut b = PcItemBag::new(false);
    assert_eq!(b.help_context(), 28);
    b.tick(0, 0, &mut bag, items, &mut sfx);
    assert_eq!(b.help_context(), 9);
    b.screen = BagScreen::TmCase;
    b.task = Task::Initialize;
    assert_eq!(b.help_context(), 9);
    b.tick(0, 0, &mut bag, items, &mut sfx);
    assert_eq!(b.help_context(), 9);
    b.screen = BagScreen::BerryPouch;
    b.task = Task::Initialize;
    assert_eq!(b.help_context(), 9);
    b.tick(0, 0, &mut bag, items, &mut sfx);
    assert_eq!(b.help_context(), 9);
}

#[test]
fn storage_items_bag_all_256_original_text_speed_settings_normalize_invalid_to_mid() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures/text-speed.csv");
    let mut lines = BufReader::new(std::fs::File::open(path).unwrap()).lines();
    assert_eq!(lines.next().unwrap().unwrap(), "raw,after,delay");
    let mut count = 0;
    for line in lines {
        let values: Vec<u8> = line
            .unwrap()
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect();
        assert_eq!(usize::from(values[0]), count);
        assert_eq!(text_speed_setting(values[0]), (values[1], values[2]));
        let mut b = PcItemBag::new(false);
        b.set_text_speed(values[0]);
        assert_eq!(b.text_speed, values[1]);
        let p = MessagePrinter::new(String::new(), values[0]);
        assert_eq!(p.speed, values[2] - 1);
        count += 1;
    }
    assert_eq!(count, 256);
}

#[test]
fn storage_items_bag_all_2827_original_printer_callbacks_and_retained_26x4_window_pixels() {
    use dotzuki_engine::render::{FrameBuffer, Rgba};
    use dotzuki_engine::render_config::RenderConfig;
    let tiles = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-items/oracle/fixtures/bag-printer-tiles.bin"),
    )
    .unwrap();
    let pal = include_bytes!("../../../../../assets/recreation-storage-items/effects/baggraphics/assets/menu_message_palette.gbapal");
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    let mut sfx = SfxBus::new();
    let mut b = PcItemBag::new(false);
    let mut p = MessagePrinter::new(String::new(), 1);
    let mut count = 0;
    let mut traces = 0;
    let mut returned_rows = 0;
    for r in rows("bag-printer.csv") {
        let case = n(&r, 0);
        let frame = n(&r, 5);
        let kind = n(&r, 1);
        let speed = n(&r, 3);
        let message = if kind == 0 {
            BagMessage::MailCantWrite
        } else {
            BagMessage::ItemCantBeHeld { item_id: n(&r, 2) }
        };
        if frame == 0 {
            assert_eq!(usize::from(case), traces);
            traces += 1;
            b = PcItemBag::new(false);
            b.initialize(&mut bag, items);
            b.fade = None;
            b.win_animation = None;
            b.win0_v = 0;
            b.print_error(message);
            b.printer.as_mut().unwrap().speed = speed as u8 - 1;
            p = b.printer.as_ref().unwrap().clone();
        } else {
            p.tick(n(&r, 6), n(&r, 7));
            b.set_held_keys(n(&r, 7));
            assert_eq!(b.tick(n(&r, 6), 0, &mut bag, items, &mut sfx), None);
        }
        assert_eq!(
            p.at,
            r[8].parse::<usize>().unwrap(),
            "byte offset {case}/{frame}"
        );
        assert_eq!(p.active, n(&r, 9) != 0, "active {case}/{frame}");
        assert_eq!(n(&r, 10), 0, "source no-control printer state");
        assert_eq!(p.speed, n(&r, 11) as u8);
        assert_eq!(p.delay, n(&r, 12) as u8, "delay {case}/{frame}");
        assert_eq!(p.sped, n(&r, 13) != 0, "sticky speedup {case}/{frame}");
        assert_eq!(
            p.visible,
            r[17].parse::<usize>().unwrap(),
            "glyph copies {case}/{frame}"
        );
        let returned = n(&r, 18) != 0;
        assert_eq!(
            b.message.is_none(),
            returned,
            "actual owner acknowledgement {case}/{frame}"
        );
        assert_eq!(b.task == Task::Main, returned);
        if returned {
            returned_rows += 1;
        }
        let offset = r[19].parse::<usize>().unwrap();
        assert_eq!(offset, count * 3328);
        let raw = &tiles[offset..offset + 3328];
        let fnv = raw.iter().fold(14695981039346656037u64, |h, &v| {
            (h ^ u64::from(v)).wrapping_mul(1099511628211)
        });
        assert_eq!(fnv, r[20].parse::<u64>().unwrap());
        // The original return-to-Bag service in this narrow C harness is a
        // counter, so it retains the last window buffer after acknowledgement.
        // Compare that retained source raster explicitly; the actual owner
        // above has already closed its real message on the same EOS/NEW_A.
        let mut view = b.view();
        view.message = Some(message);
        view.message_chars = Some(p.visible);
        view.fade_bg = 0;
        view.fade_obj = 0;
        view.win0_v = 0;
        let sprites = BagSprites::new(&view);
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 0));
        storage_item_bag_render::draw(&mut fb, &view, &sprites, items);
        for y in 0..32usize {
            for x in 0..208usize {
                let byte = raw[((y / 8) * 26 + x / 8) * 32 + (y % 8) * 4 + (x % 8) / 2];
                let slot = usize::from(if x % 2 == 0 { byte & 15 } else { byte >> 4 });
                let color = u16::from_le_bytes([pal[slot * 2], pal[slot * 2 + 1]]);
                let expand = |v: u16| ((v as u8) << 3) | ((v as u8) >> 2);
                let expected = Rgba::rgb(
                    expand(color & 31),
                    expand((color >> 5) & 31),
                    expand((color >> 10) & 31),
                );
                assert_eq!(
                    fb.get_pixel((16 + x) as u32, (120 + y) as u32),
                    Some(expected),
                    "source window {case}/{frame} pixel{x},{y}"
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 2827);
    assert_eq!(traces, 40);
    assert_eq!(returned_rows, 40);
    assert_eq!(tiles.len(), 2827 * 3328);
}

#[test]
fn storage_items_bag_main_loader_compacts_and_clamps_all_three_pockets_before_any_switch() {
    let items = ItemDb::shared();
    let mut bag = Bag::default();
    bag.slots = [
        "POTION",
        "ANTIDOTE",
        "BICYCLE",
        "TOWN_MAP",
        "POKE_BALL",
        "GREAT_BALL",
    ]
    .into_iter()
    .map(|n| (n.into(), 1))
    .collect();
    assert!(bag.take("POTION"));
    assert!(bag.take("BICYCLE"));
    assert!(bag.take("POKE_BALL"));
    let mut memory = BagMemory::default();
    memory.main = [BagPosition { scroll: 5, row: 4 }; 3];
    let mut b = PcItemBag::new_with_memory(false, memory);
    let mut sfx = SfxBus::new();
    b.tick(0, 0, &mut bag, items, &mut sfx);
    assert_eq!(b.memory.main, [BagPosition { scroll: 0, row: 1 }; 3]);
    for (p, name) in ["ANTIDOTE", "TOWN_MAP", "GREAT_BALL"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            b.main_rows[p],
            vec![BagRow {
                item_id: items.index_of(name).unwrap() as u16,
                quantity: 1
            }]
        );
    }
    assert!(
        serde_json::to_value(&bag)
            .unwrap()
            .get("physical_holes")
            .is_none(),
        "source loader compacts all main pockets"
    );
    assert_eq!(b.memory.pocket, 0);
    assert_eq!(b.position, BagPosition { scroll: 0, row: 1 });
    assert_eq!(b.selected(), 375);
}

#[test]
fn storage_items_bag_draws_every_callback_through_tm_berry_and_parent_loader_handoffs() {
    use dotzuki_engine::render::{FrameBuffer, Rgba};
    use dotzuki_engine::render_config::RenderConfig;

    // item_menu.c Task_ItemMenu_WaitFadeAndSwitchToExitCallback frees the
    // outgoing windows/list and installs the next callback. InitTMCase /
    // InitBerryPouch install blocking loaders, which reset BG/DISPCNT,
    // initialize their own list and palettes, and only then install Idle.
    // Their cancellation callbacks likewise free their resources before
    // ReturnToBagMenuFromSubmenu_PCBox installs the parent loader. Drawing
    // between those callbacks must not reinterpret the outgoing rows.
    fn state(b: &PcItemBag) -> String {
        format!(
            "{:?}",
            (
                b.debug(),
                b.frame,
                &b.memory,
                b.position,
                &b.rows,
                &b.main_rows,
                &b.fade,
                &b.sprites,
                &b.printer,
                b.destination,
                b.win_animation,
            )
        )
    }
    fn pixels(fb: &FrameBuffer) -> Vec<Rgba> {
        (0..160)
            .flat_map(|y| (0..240).map(move |x| fb.get_pixel(x, y).unwrap()))
            .collect()
    }
    fn draw(b: &PcItemBag, bag: &Bag, items: &ItemDb) -> Vec<Rgba> {
        let before = state(b);
        let payload = serde_json::to_value(bag).unwrap();
        // This is the actual Core's cleared canvas, including alpha255.
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        b.draw(&mut fb, bag, items);
        assert_eq!(
            state(b),
            before,
            "draw must not advance task/sprite/fade clocks"
        );
        assert_eq!(serde_json::to_value(bag).unwrap(), payload);
        let result = pixels(&fb);
        assert_eq!(result.len(), 240 * 160);
        if b.task == Task::Initialize {
            assert!(
                result.iter().all(|&p| p == Rgba::BLACK),
                "incoming {:?} must remain black before its loader",
                b.screen
            );
        }
        result
    }
    fn callback(
        b: &mut PcItemBag,
        bag: &mut Bag,
        items: &ItemDb,
        sfx: &mut SfxBus,
        new: u16,
        repeated: u16,
    ) {
        let before = b.frame;
        assert_eq!(b.tick(new, repeated, bag, items, sfx), None);
        assert_eq!(b.frame, before.wrapping_add(1));
        let sound_count = sfx.total();
        draw(b, bag, items);
        assert_eq!(sfx.total(), sound_count, "draw must not dispatch sound");
    }
    fn ready(b: &PcItemBag) -> bool {
        b.task == Task::Main && !b.fade_busy() && b.win_animation.is_none()
    }
    fn wait_ready(b: &mut PcItemBag, bag: &mut Bag, items: &ItemDb, sfx: &mut SfxBus) {
        for _ in 0..256 {
            if ready(b) {
                return;
            }
            callback(b, bag, items, sfx, 0, 0);
        }
        panic!("bounded normal screen readiness: {}", b.debug());
    }
    fn handoff(
        b: &mut PcItemBag,
        bag: &mut Bag,
        items: &ItemDb,
        sfx: &mut SfxBus,
        target: BagScreen,
        expected_ids: &[u16],
    ) {
        let outgoing_screen = b.screen;
        let outgoing_rows = b.rows.clone();
        for _ in 0..256 {
            if b.task == Task::Initialize {
                break;
            }
            callback(b, bag, items, sfx, 0, 0);
        }
        assert_ne!(outgoing_screen, target);
        assert_eq!(b.screen, target);
        assert_eq!(b.task, Task::Initialize);
        assert_eq!(
            b.rows, outgoing_rows,
            "handoff must not run the next loader early"
        );
        assert_eq!(b.view().fade_bg, 16);
        assert_eq!(b.view().fade_obj, 16);
        draw(b, bag, items);

        // The next callback performs the blocking loader only: it installs
        // the incoming physical list and fresh sprite services at frame+1.
        callback(b, bag, items, sfx, 0, 0);
        assert_eq!(b.screen, target);
        assert_eq!(b.task, Task::Main);
        assert!(b.sprites.is_some());
        assert_eq!(
            b.rows.iter().map(|r| r.item_id).collect::<Vec<_>>(),
            expected_ids
        );
        assert_eq!(b.help_context(), 9);
        wait_ready(b, bag, items, sfx);
        let actual = draw(b, bag, items);
        assert!(actual.iter().any(|&p| p != Rgba::BLACK));
        // Every pixel of the settled screen must reach the real source-asset
        // renderer; the Initialize guard must not suppress its new resources.
        let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        storage_item_bag_render::draw(&mut expected, &b.view(), b.sprites.as_ref().unwrap(), items);
        assert_eq!(actual, pixels(&expected));
    }

    let items = ItemDb::shared();
    let mut bag = Bag::default();
    bag.slots = [
        "POTION",
        "TM_CASE",
        "BERRY_POUCH",
        "HM01",
        "TM02",
        "CHERI_BERRY",
    ]
    .into_iter()
    .map(|name| (name.into(), 2))
    .collect();
    let mut payload_before = bag.slots.clone();
    payload_before.sort();
    let mut b = PcItemBag::new(false);
    let mut sfx = SfxBus::new();
    draw(&b, &bag, items);
    callback(&mut b, &mut bag, items, &mut sfx, 0, 0);
    wait_ready(&mut b, &mut bag, items, &mut sfx);
    callback(&mut b, &mut bag, items, &mut sfx, RIGHT, RIGHT);
    wait_ready(&mut b, &mut bag, items, &mut sfx);
    assert_eq!(b.memory.pocket, 1);
    assert_eq!(b.selected(), 364);
    assert_eq!(
        b.rows.iter().map(|r| r.item_id).collect::<Vec<_>>(),
        [364, 365]
    );

    // The old KEY ITEMS 364/365 rows are deliberately retained in the exact
    // Main -> TM boundary that previously panicked in tm_info(row.item_id).
    callback(&mut b, &mut bag, items, &mut sfx, A, A);
    assert_eq!(b.task, Task::Context);
    handoff(
        &mut b,
        &mut bag,
        items,
        &mut sfx,
        BagScreen::TmCase,
        &[339, 290],
    );
    callback(&mut b, &mut bag, items, &mut sfx, B, B);
    handoff(
        &mut b,
        &mut bag,
        items,
        &mut sfx,
        BagScreen::Main,
        &[364, 365],
    );
    assert_eq!(b.selected_item, 0, "TM cancellation returns no item");

    callback(&mut b, &mut bag, items, &mut sfx, DOWN, DOWN);
    assert_eq!(b.selected(), 365);
    callback(&mut b, &mut bag, items, &mut sfx, A, A);
    assert_eq!(b.task, Task::Context);
    handoff(
        &mut b,
        &mut bag,
        items,
        &mut sfx,
        BagScreen::BerryPouch,
        &[133],
    );
    callback(&mut b, &mut bag, items, &mut sfx, B, B);
    handoff(
        &mut b,
        &mut bag,
        items,
        &mut sfx,
        BagScreen::Main,
        &[364, 365],
    );
    assert_eq!(b.selected_item, 0, "Berry cancellation returns no item");
    assert_eq!(b.memory.pocket, 1);
    assert_eq!(b.selected(), 365);
    let mut payload_after = bag.slots.clone();
    payload_after.sort();
    assert_eq!(
        payload_after, payload_before,
        "open/cancel only sorts, never gives an item"
    );
    assert!(bag.physical_holes.is_empty());
}
