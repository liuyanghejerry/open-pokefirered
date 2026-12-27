//! Complete original C customization special differential; no file writes or App runs.
//! Included beneath game::trainer_card_game so its private generated projection is visible.
use super::*;
const ORIGINAL: &str = include_str!(
    "../../../../../../assets/recreation-trainer-card/oracle/customization-host-001/trace.csv"
);
fn game() -> FireRedGame {
    FireRedGame::new("PalletTown").unwrap()
}
fn values(line: &str) -> Vec<u32> {
    line.split(',')
        .skip(1)
        .map(|v| v.parse().unwrap())
        .collect()
}
fn icon_vars(g: &FireRedGame) -> [u16; 6] {
    std::array::from_fn(|i| g.vars.get(&format!("VAR_TRAINER_CARD_MON_ICON_{}", i + 1)))
}
fn run_statement(g: &mut FireRedGame, root: &str, entry: &str, position: usize) {
    let mut run = ScriptRun {
        ram: Default::default(),
        engine: ScriptEngine::Legacy,
        label: root.into(),
        owner: None,
        frames: vec![(entry.into(), position)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    };
    assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
}
#[test]
fn trainer_card_customization_brag_matches_all_2744_original_u32_and_scratch_boundary_rows() {
    let mut g = game();
    let mut count = 0;
    for line in ORIGINAL.lines().filter(|s| s.starts_with("S,")) {
        let row = values(line);
        for (name, &v) in [
            "GAME_STAT_ENTERED_HOF",
            "GAME_STAT_HATCHED_EGGS",
            "GAME_STAT_LINK_BATTLE_WINS",
        ]
        .iter()
        .zip(&row[..3])
        {
            g.game_stats.set(name, v);
        }
        let stats = g.game_stats.saved_pairs();
        g.vars.set("VAR_0x8004", 111);
        g.vars.set("VAR_0x8005", 222);
        g.vars.set("VAR_0x8006", 333);
        g.vars.set("VAR_0x8008", 0xbeef);
        g.vars.set("VAR_RESULT", 0x7a7a);
        assert_eq!(
            g.sticker_man_brag_flags(),
            row[6] as u16,
            "u32 inputs {:?}",
            &row[..3]
        );
        for i in 0..3 {
            assert_eq!(
                g.vars.get(&format!("VAR_0x800{}", i + 4)),
                row[i + 3] as u16,
                "scratch{i} / {:?}",
                &row[..3]
            );
        }
        assert_eq!(g.vars.get("VAR_0x8008"), 0xbeef);
        assert_eq!(g.vars.get("VAR_RESULT"), 0x7a7a);
        assert_eq!(
            g.game_stats.saved_pairs(),
            stats,
            "special is read-only to persistent counters"
        );
        count += 1;
    }
    assert_eq!(count, 2744);
}
#[test]
fn trainer_card_customization_defined_six_mon_photo_matches_all_unown_pid_bits_and_four_tints() {
    let mut g = game();
    let mon = firered_data::Mon::new(&g.pokedex, "UNOWN", 5, &["TACKLE"]);
    g.party = vec![mon; 6];
    let mut count = 0;
    for line in ORIGINAL.lines().filter(|s| s.starts_with("P,")) {
        let row = values(line);
        assert_eq!(row.len(), 22);
        for i in 0..6 {
            assert_eq!(row[3 + i * 2], 201);
            g.party[i].personality = row[4 + i * 2];
        }
        let party = g.party.clone();
        g.vars.set("VAR_0x8004", row[2] as u16);
        g.vars.set("VAR_RESULT", 0xbeef);
        g.update_trainer_card_photo_icons();
        assert_eq!(
            icon_vars(&g),
            std::array::from_fn(|i| row[15 + i] as u16),
            "photo row{count}"
        );
        assert_eq!(
            g.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),
            row[21] as u16
        );
        assert_eq!(g.vars.get("VAR_RESULT"), 0xbeef);
        assert_eq!(g.party, party);
        count += 1;
    }
    assert_eq!(count, 3072);
}
#[test]
fn trainer_card_customization_photo_captures_species_or_egg_and_vars_survive_party_changes() {
    let mut g = game();
    let names = [
        "CHARIZARD",
        "UNOWN",
        "DEOXYS",
        "RATTATA",
        "NIDORAN_F",
        "TREECKO",
    ];
    for line in ORIGINAL.lines().filter(|s| s.starts_with("M,")) {
        let row = values(line);
        assert_eq!(row.len(), 20);
        g.party = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut m = firered_data::Mon::new(&g.pokedex, name, 5, &["TACKLE"]);
                m.personality = row[2 + i * 2];
                if i == 2 {
                    m.is_bad_egg = true;
                }
                if i == 3 {
                    m.is_egg = true;
                }
                m
            })
            .collect();
        g.vars.set("VAR_0x8004", row[0] as u16);
        g.update_trainer_card_photo_icons();
        assert_eq!(icon_vars(&g), std::array::from_fn(|i| row[13 + i] as u16));
        assert_eq!(
            g.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),
            row[19] as u16
        );
        let raw = icon_vars(&g);
        let before = g.generated_trainer_card();
        g.party = vec![firered_data::Mon::new(
            &g.pokedex,
            "PIKACHU",
            5,
            &["TACKLE"],
        )];
        let after = g.generated_trainer_card();
        assert_eq!(
            after.mon_species, before.mon_species,
            "source is captured VAR snapshot, not current party"
        );
        assert_eq!(after.mon_icon_tint, before.mon_icon_tint);
        assert_eq!(icon_vars(&g), raw);
    }
}
#[test]
fn trainer_card_customization_short_or_empty_party_clears_slots_with_explicit_original_C_UB_boundary(
) {
    // Original C personalities for absent slots are uninitialized. These are
    // deterministic host safety checks, deliberately excluded from C oracle.
    let mut g = game();
    let m = firered_data::Mon::new(&g.pokedex, "CHARIZARD", 5, &["TACKLE"]);
    g.party = vec![m; 6];
    g.update_trainer_card_photo_icons();
    assert_eq!(icon_vars(&g), [6; 6]);
    g.party.truncate(1);
    g.update_trainer_card_photo_icons();
    assert_eq!(icon_vars(&g), [6, 0, 0, 0, 0, 0]);
    g.party.clear();
    g.update_trainer_card_photo_icons();
    assert_eq!(icon_vars(&g), [0; 6]);
}
#[test]
fn trainer_card_customization_original_compiled_specialvar_target_and_tint_tokens_execute_real_bridge(
) {
    const STICKER: &str = "FourIsland_House2_EventScript_StickerMan";
    const PHOTO: &str = "CeladonCity_GameCorner_EventScript_PhotoPrinter";
    let mut g = game();
    g.game_stats.set("GAME_STAT_ENTERED_HOF", 65536);
    g.game_stats.set("GAME_STAT_HATCHED_EGGS", 65536);
    g.game_stats.set("GAME_STAT_LINK_BATTLE_WINS", 65537);
    g.vars.set("VAR_0x8008", 0xbeef);
    g.vars.set("VAR_RESULT", 0x7a7a);
    let script = firered_data::object_scripts::get(STICKER).unwrap();
    let at = script.stmts[STICKER]
        .iter()
        .position(|s| s.cmd == "specialvar" && s.args.get(1) == Some(&"StickerManGetBragFlags"))
        .unwrap();
    assert_eq!(script.stmts[STICKER][at].args[0], "VAR_0x8008");
    run_statement(&mut g, STICKER, STICKER, at);
    assert_eq!(g.vars.get("VAR_0x8008"), 6);
    assert_eq!(g.vars.get("VAR_RESULT"), 0x7a7a);
    assert_eq!(
        [
            g.vars.get("VAR_0x8004"),
            g.vars.get("VAR_0x8005"),
            g.vars.get("VAR_0x8006")
        ],
        [0, 65535, 1]
    );
    for (i, (tag, token)) in [
        ("Normal", "MON_ICON_TINT_NORMAL"),
        ("Black", "MON_ICON_TINT_BLACK"),
        ("Pink", "MON_ICON_TINT_PINK"),
        ("Sepia", "MON_ICON_TINT_SEPIA"),
    ]
    .iter()
    .enumerate()
    {
        let entry = format!("CeladonCity_GameCorner_EventScript_PrintType{tag}");
        let script = firered_data::object_scripts::get_trigger(PHOTO).unwrap();
        assert_eq!(script.stmts[entry.as_str()][0].cmd, "setvar");
        assert_eq!(script.stmts[entry.as_str()][0].args[1], *token);
        run_statement(&mut g, PHOTO, &entry, 0);
        assert_eq!(g.vars.get("VAR_0x8004"), i as u16);
    }
    g.party = vec![firered_data::Mon::new(&g.pokedex, "DEOXYS", 5, &["TACKLE"]); 6];
    let entry = "CeladonCity_GameCorner_EventScript_PrintPhoto";
    let script = firered_data::object_scripts::get_trigger(PHOTO).unwrap();
    let at = script.stmts[entry]
        .iter()
        .position(|s| s.cmd == "special" && s.args.first() == Some(&"UpdateTrainerCardPhotoIcons"))
        .unwrap();
    run_statement(&mut g, PHOTO, entry, at);
    assert_eq!(icon_vars(&g), [410; 6]);
    assert_eq!(g.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"), 3);
    assert_eq!(g.vars.get("VAR_RESULT"), 0x7a7a);
}
#[test]
fn trainer_card_customization_sticker_and_complete_photo_script_entries_are_runnable() {
    const STICKER: &str = "FourIsland_House2_EventScript_StickerMan";
    const PHOTO: &str = "CeladonCity_GameCorner_EventScript_PhotoPrinter";
    assert!(firered_data::object_scripts::is_runnable(STICKER));
    assert!(
        firered_data::object_scripts::is_trigger_runnable(PHOTO),
        "the complete PhotoPrinter closure is source-supported including FLDEFF_PHOTO_FLASH"
    );
    let photo = firered_data::object_scripts::get_trigger(PHOTO).unwrap();
    assert!(photo
        .stmts
        .values()
        .flatten()
        .any(|s| s.cmd == "dofieldeffect" && s.args.first() == Some(&"FLDEFF_PHOTO_FLASH")));
    let mut g = FireRedGame::new("FourIsland_House2").unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.player_name = "RED".into();
    g.game_stats.set("GAME_STAT_ENTERED_HOF", 1);
    g.game_stats.set("GAME_STAT_HATCHED_EGGS", 200);
    g.game_stats.set("GAME_STAT_LINK_BATTLE_WINS", 0);
    let owner = g
        .npcs
        .iter()
        .position(|npc| npc.script == STICKER)
        .expect("native Sticker Man object");
    g.select_object_event(owner);
    assert!(g.start_script(STICKER, Some(owner)));
    // lock waits for the actual object-freeze callback before the following
    // specialvar may run. Starting a script does not bypass that native wait.
    for _ in 0..120 {
        if g.vars.get("VAR_0x8008") == 3 && crate::game::tests::field082_text_now(&g).is_some() {
            break;
        }
        g.update_processed(&InputState::new());
    }
    assert_eq!(g.vars.get("VAR_0x8008"), 3);
    assert!(g.has_flag("FLAG_MET_STICKER_MAN"));
    let text =
        crate::game::tests::field082_text_now(&g).expect("Sticker Man's published field window");
    assert!(text.starts_with("Giggle"), "{text}");
    assert!(text.contains("I collected a ton of STICKERS."), "{text}");
    assert_eq!(
        g.native_field_message.debug()["source"],
        "FourIsland_House2_Text_WishICouldShowOffStickers"
    );
    assert!(g.script_run.is_some());
}
