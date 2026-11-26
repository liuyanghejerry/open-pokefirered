use super::*;

#[test]
fn complete_catalogue_preserves_original_encoding_controls_and_all_contexts() {
    assert_eq!(all_texts().len(), 378);
    let mut symbols = std::collections::BTreeSet::new();
    for text in all_texts() {
        assert!(symbols.insert(text.symbol));
        assert_eq!(text.encoded.last(), Some(&0xff), "{}", text.symbol);
    }
    assert_eq!(common_text("gString_HelpSystem_ClearTo8").unwrap().encoded, [0xfc, 0x13, 8, 0xff]);
    assert_eq!(&common_text("gText_HelpSystemControls_A_Next").unwrap().encoded[..2], [0xf8, 0]);
    assert!(common_text("Help_Text_Greetings").unwrap().encoded.contains(&0xfa));
    assert!(common_text("Help_Text_HowToReadPokedex").unwrap().source_text.contains("AREA"));
    assert!(!common_text("Help_Text_HowToReadPokedex").unwrap().source_text.contains("NEXT DATA"));
    assert_eq!(Context::from_raw(36), None);
    assert_eq!(Topic::from_raw(6), None);
    let mut counts = [0; 5];
    for topic in 0..5 {
        while item(Topic::from_raw(topic).unwrap(), counts[topic as usize] + 1).is_some() {
            counts[topic as usize] += 1;
        }
    }
    assert_eq!(counts, [44, 48, 43, 7, 35]);
    for raw in 0..36 {
        let context = Context::from_raw(raw).unwrap();
        for topic in 0..5 {
            let topic = Topic::from_raw(topic).unwrap();
            if let Some(ids) = raw_submenu_ids(context, topic) {
                assert_eq!(ids.last(), Some(&0xff));
                assert!(ids[..ids.len()-1].iter().all(|&id| item(topic, id).is_some()));
            }
        }
    }
}

#[test]
fn source_main_topic_order_and_exit_index_are_preserved() {
    let items = main_items(Context::PokeCenter);
    assert_eq!(items.iter().map(|item| item.index).collect::<Vec<_>>(), [3, 0, 1, 2, -2]);
    assert_eq!(items.last().unwrap().text.symbol, "Help_Text_Exit");
    assert_eq!(main_items(Context::None), [MenuItem { index: -2, text: topic_label(Topic::Exit) }]);
    // UNUSED is outside the original main builder's defined domain. Its raw
    // all-zero flags are retained; the safe data API does not invent EXIT.
    assert_eq!(raw_topic_flags(Context::Unused), &[false; 6]);
    assert!(main_items(Context::Unused).is_empty());
}

#[test]
fn brock_basic_terms_are_deduplicated_then_unconditionally_appended() {
    let facts = ProgressFacts::from_flags(|name| name == "FLAG_DEFEATED_BROCK", false, 0);
    let items = submenu_items(Context::PartyMenu, Topic::Terms, &facts);
    let mut expected: Vec<i32> = BASIC_TERMS[..BASIC_TERMS.len()-1].iter().copied().map(i32::from).collect();
    expected.push(-2);
    assert_eq!(items.iter().map(|item| item.index).collect::<Vec<_>>(), expected);
    assert_eq!(items.len(), 32);
    assert!(items.iter().any(|item| item.index == 36)); // HM despite no HM progress flag.
    assert_eq!(items.last().unwrap().text.symbol, "Help_Text_Cancel");
    assert!(!ProgressFacts::from_flags(|name| name == "FLAG_BADGE01_GET", false, 0).basic_terms_unlocked());
}

#[test]
fn progress_filters_town_map_caught_count_and_each_original_hm_flag() {
    let facts = ProgressFacts::default();
    assert!(!facts.allows(item_gate(Topic::HowToDo, 14, false))); // Town Map
    let map = ProgressFacts { has_town_map: true, ..facts };
    assert!(map.allows(item_gate(Topic::HowToDo, 14, false)));
    for id in [4, 34] { // SWITCH / SHIFT: GetKantoPokedexCount(1) > 1
        assert!(!ProgressFacts { kanto_caught_count: 1, ..facts }.allows(item_gate(Topic::HowToDo, id, false)));
        assert!(ProgressFacts { kanto_caught_count: 2, ..facts }.allows(item_gate(Topic::HowToDo, id, false)));
    }
    for flag in HM_FLAGS {
        let hm = ProgressFacts::from_flags(|name| name == flag, false, 0);
        assert!(hm.allows(item_gate(Topic::HowToDo, 16, false)));
        assert!(hm.allows(item_gate(Topic::Terms, 36, false)));
    }
    assert_eq!(item_gate(Topic::WhatToDo, 0, false), Gate::Never);
    assert_eq!(item_gate(Topic::Terms, 0, false), Gate::Always); // Original default.
}

#[test]
fn exact_map_ranges_and_source_context_priority_are_preserved() {
    assert_eq!(MART_MAPS.len(), 19);
    assert_eq!(GYM_MAPS.len(), 8);
    assert_eq!(DUNGEON_RANGES.len(), 16);
    for (index, range) in DUNGEON_RANGES.iter().enumerate() {
        assert_eq!(range.maps.len(), usize::from(range.count));
        for (offset, &map) in range.maps.iter().enumerate() {
            assert_eq!(map_coordinates(map), Some((range.group, range.start + offset as u8)));
            assert_eq!(map_context(map, false, false, false, true), Context::Dungeon);
            assert_eq!(map_context(map, true, true, true, true), Context::Surfing);
            if index == 15 {
                assert_eq!(map_context(map, false, false, false, false), Context::Overworld);
            }
        }
    }
    assert_eq!(map_context("MtEmber_Exterior", false, false, false, true), Context::Overworld);
    assert_eq!(map_context(PLAYER_HOUSE_MAPS[0], false, true, true, false), Context::PlayersHouse);
    assert_eq!(map_context(OAK_LAB_MAPS[0], false, true, true, false), Context::OaksLab);
    assert_eq!(map_context(MART_MAPS[0], false, true, true, false), Context::PokeCenter);
    assert_eq!(map_context(MART_MAPS[0], false, true, false, false), Context::Mart);
    assert_eq!(map_context(GYM_MAPS[0], false, true, false, false), Context::Gym);
    assert_eq!(map_context("ViridianCity_PokemonCenter_1F", false, false, true, false), Context::Overworld);
}

fn fixture_progress(columns: &[&str], flags_column: usize) -> ProgressFacts {
    let order: Vec<_> = include_str!("../../../../../assets/recreation-help-system/oracle/fixtures/progress-flags.csv")
        .lines().skip(1).map(|line| line.split(',').nth(1).unwrap()).collect();
    assert_eq!(order.len(), 20);
    let bits: u32 = columns[flags_column].parse().unwrap();
    ProgressFacts::from_flags(
        |name| bits & (1 << order.iter().position(|candidate| *candidate == name).unwrap()) != 0,
        columns[flags_column+1] == "1",
        columns[flags_column+2].parse().unwrap(),
    )
}

#[test]
fn every_original_c_filter_fixture_matches_progress_and_basic_term_selection() {
    let mut count = 0;
    for line in include_str!("../../../../../assets/recreation-help-system/oracle/fixtures/filter.csv").lines().skip(1) {
        let columns: Vec<_> = line.split(',').collect();
        let topic = Topic::from_raw(columns[0].parse().unwrap()).unwrap();
        let id = columns[1].parse().unwrap();
        let progress = fixture_progress(&columns, 3);
        assert_eq!(progress.allows(item_gate(topic, id, progress.basic_terms_unlocked())), columns[6] == "1", "{line}");
        count += 1;
    }
    assert_eq!(count, 4550);
}

#[test]
fn every_defined_original_c_list_fixture_keeps_all_item_ids_labels_and_order() {
    let mut defined = 0;
    for line in include_str!("../../../../../assets/recreation-help-system/oracle/fixtures/lists.csv").lines().skip(1) {
        let columns: Vec<_> = line.split(',').collect();
        let context = Context::from_raw(columns[0].parse().unwrap()).unwrap();
        let topic: u8 = columns[1].parse().unwrap();
        if columns[12] == "0" {
            // The oracle deliberately does not invoke NULL/UNUSED builders.
            if topic == 5 { assert_eq!(raw_topic_flags(context), &[false; 6]); }
            else { assert!(raw_submenu_ids(context, Topic::from_raw(topic).unwrap()).is_none()); }
            continue;
        }
        let items = if topic == 5 { main_items(context) }
            else { submenu_items(context, Topic::from_raw(topic).unwrap(), &fixture_progress(&columns, 3)) };
        let ids: Vec<i32> = columns[10].split(';').map(|id| id.parse().unwrap()).collect();
        let labels: Vec<_> = columns[11].split(';').collect();
        assert_eq!(items.len(), columns[6].parse::<usize>().unwrap(), "{line}");
        assert_eq!(items.iter().map(|item| item.index).collect::<Vec<_>>(), ids, "{line}");
        assert_eq!(items.iter().map(|item| item.text.symbol).collect::<Vec<_>>(), labels, "{line}");
        defined += 1;
    }
    assert_eq!(defined, 1835);
}

#[test]
fn all_u16_map_ids_match_original_c_context_hashes_without_skipped_ids() {
    let mut rows = 0;
    for line in include_str!("../../../../../assets/recreation-help-system/oracle/fixtures/map-context-hashes.csv").lines().skip(1) {
        let columns: Vec<_> = line.split(',').collect();
        let facts = [columns[0] == "1", columns[1] == "1", columns[2] == "1", columns[3] == "1"];
        // Cache actual public API results for all 425 named maps and the
        // unknown-map fallback. This avoids repeating the same string lookup
        // for every u16 ID; it does not implement a second classifier.
        let unknown = map_context("", facts[0], facts[1], facts[2], facts[3]);
        let mut values = vec![unknown; 65536];
        for map in ORIGINAL_MAPS {
            let id = usize::from(map.group) * 256 + usize::from(map.number);
            values[id] = map_context(map.name, facts[0], facts[1], facts[2], facts[3]);
        }
        let mut hash = 14695981039346656037u64;
        for context in values {
            // Final byte is the C service's observed R-disabled=0 after its
            // map setter, not a claim this pure data API mutates Game toggles.
            for byte in [context as u8, 0, 0] {
                hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
        }
        assert_eq!(columns[4], "65536");
        assert_eq!(format!("{hash:016x}"), columns[5], "{line}");
        rows += 1;
    }
    assert_eq!(rows, 16);
}
