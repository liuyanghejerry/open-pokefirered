use super::*;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-trainer-card/oracle/data-host-002")
            .join(name),
    )
    .unwrap()
}

#[test]
fn trainer_card_data_original1452_snapshots_all_fr_star_paths_caps_dex_exclusions_and_badges() {
    let csv = fixture("cards.csv");
    let mut lines = csv.lines();
    let header: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut count = 0;
    for line in lines {
        let row: Vec<_> = line.split(',').collect();
        assert_eq!(row.len(), header.len());
        let raw = |name: &str| row[header.iter().position(|&h| h == name).unwrap()];
        let n = |name: &str| raw(name).parse::<u32>().unwrap();
        let mask = n("mask");
        let missing = n("missing");
        let mut input = CardInput {
            player_name: "FIRERED".into(),
            female: n("female") != 0,
            trainer_id: n("tid"),
            money: n("money"),
            play_time: PlayTime {
                hours: n("hours") as u16,
                minutes: n("minutes") as u16,
            },
            national_dex_enabled: n("national") != 0,
            has_pokedex: n("has_dex") != 0,
            stats: CardStats {
                entered_hof: n("entered"),
                first_hof_play_time: n("first"),
                link_battle_wins: n("wins"),
                link_battle_losses: n("losses"),
                pokemon_trades: n("trades"),
                berry_crush_points: n("crush"),
                union_room_battles: n("union"),
            },
            berries_picked: n("berries") as u16,
            jumps_in_row: n("jumps") as u16,
            easy_chat_profile: std::array::from_fn(|i| format!("WORD_{}", 0x1000 + i)),
            stickers: std::array::from_fn(|i| n(&format!("sticker{i}")) as u16),
            mon_icon_tint: n("tint") as u16,
            mon_species: std::array::from_fn(|i| n(&format!("icon{i}")) as u16),
            badges: std::array::from_fn(|i| n("badges") & (1 << i) != 0),
            ..CardInput::default()
        };
        for (i, caught) in input.caught_national.iter_mut().enumerate() {
            let no = i as u32 + 1;
            *caught = (mask == 1
                || (mask == 2 && no != 151 && !(249..=251).contains(&no) && no < 385)
                || (mask == 3 && no <= 150))
                && missing != no;
        }
        let card = CardData::generate(input);
        let expected = CardData {
            player_name: raw("name").into(),
            female: n("out_female") != 0,
            stars: n("stars") as u8,
            trainer_id: n("out_tid") as u16,
            money: n("out_money"),
            has_pokedex: n("has_pokedex") != 0,
            caught_mons: n("caught") as u16,
            play_time: PlayTime {
                hours: n("out_hours") as u16,
                minutes: n("out_minutes") as u16,
            },
            hof_debut: HofDebut {
                hours: n("hof_hours") as u16,
                minutes: n("hof_minutes") as u16,
                seconds: n("hof_seconds") as u16,
            },
            badges: std::array::from_fn(|i| n(&format!("badge{i}")) != 0),
            link_battle_wins: n("out_wins") as u16,
            link_battle_losses: n("out_losses") as u16,
            pokemon_trades: n("out_trades") as u16,
            berry_crush_points: n("out_crush"),
            union_room_num: n("out_union"),
            berries_picked: n("out_berries"),
            jumps_in_row: n("out_jumps"),
            caught_all_kanto: n("kanto_complete") != 0,
            has_all_mons: n("national_complete") != 0,
            should_draw_stickers: n("draw_stickers") != 0,
            stickers: std::array::from_fn(|i| n(&format!("out_sticker{i}")) as u8),
            mon_icon_tint: n("out_tint") as u8,
            facility_class: n("facility_class") as u8,
            mon_species: std::array::from_fn(|i| n(&format!("out_icon{i}")) as u16),
            easy_chat_profile: std::array::from_fn(|i| {
                format!("WORD_{}", n(&format!("profile{i}")))
            }),
            stamps: Vec::new(),
            max_stamps: 0,
        };
        assert_eq!(card, expected, "original C row {}", n("id"));
        assert_eq!(
            card.has_hof_result(),
            n("has_hof") != 0,
            "HOF row {}",
            n("id")
        );
        assert_eq!(
            card.has_link_results(),
            n("has_link") != 0,
            "link row {}",
            n("id")
        );
        assert_eq!(
            card.has_trades(),
            n("has_trades") != 0,
            "trades row {}",
            n("id")
        );
        count += 1;
    }
    assert_eq!(count, 1452);
}

#[test]
fn trainer_card_data_original65535_defined_mail_icon_values_and_safe_legacy_unown_a() {
    let csv = fixture("icons.csv");
    let mut count = 0;
    for line in csv.lines().skip(1) {
        let (raw, expected) = line.split_once(',').unwrap();
        let raw: u16 = raw.parse().unwrap();
        let expected: u16 = expected.parse().unwrap();
        assert_eq!(
            mail_species_to_icon_species(raw),
            expected,
            "mail species {raw}"
        );
        count += 1;
    }
    assert_eq!(count, 65535);
    // Original raw 201 reads an uninitialized local. This is explicitly a
    // safe host compatibility value, not a purported original C assertion.
    assert_eq!(mail_species_to_icon_species(201), 201);
}

#[test]
fn trainer_card_data_original_national_table_and_live_clock_cap() {
    // The ROM extraction is compared independently to the source C table
    // by data-native-map-001; this checks its complete production use.
    const ORIGINAL: &str = include_str!("../../../../../assets/recreation-trainer-card/oracle/data-native-map-001/national.csv");
    let mut count = 0;
    for line in ORIGINAL.lines().skip(1) {
        let (native, national) = line.split_once(',').unwrap();
        let native: u16 = native.parse().unwrap();
        let national: u16 = national.parse().unwrap();
        let expected = (1..=386).contains(&national).then_some(national);
        assert_eq!(
            native_to_national(native),
            expected,
            "native species {native}"
        );
        count += 1;
    }
    assert_eq!(count, 412);
    assert_eq!(native_to_national(412), None);
    assert_eq!(native_to_national(65_535), None);
    assert_eq!(native_to_national(411), Some(358));
    assert_eq!(native_to_national(410), Some(386));
    // Visible hour/minute boundaries of the original 60-VBlank clock.
    // Saturating the host u64 representation preserves the native maximum.
    for (frames, hours, minutes) in [
        (0, 0, 0),
        (1, 0, 0),
        (59, 0, 0),
        (60, 0, 0),
        (3_599, 0, 0),
        (3_600, 0, 1),
        (215_999, 0, 59),
        (216_000, 1, 0),
        (215_999_999, 999, 59),
        (216_000_000, 999, 59),
        (u64::MAX, 999, 59),
    ] {
        assert_eq!(PlayTime::from_frames(frames), PlayTime { hours, minutes });
    }
}
