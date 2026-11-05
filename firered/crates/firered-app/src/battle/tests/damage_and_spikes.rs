use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

/// The perish pass skips a mon that is already down (the ROM's
/// `HandleWishPerishSongOnTurnEnd` checks `gAbsentBattlerFlags`,
/// src/battle_util.c:1087-1092): without the guard the port emits a *second*
/// faint — and a second switch-in — for a mon the poison tick already took
/// out (review feedback, 2026-09-16).
#[test]
fn a_mon_that_is_already_down_does_not_faint_again() {
    let d = dex();
    let party = vec![
        Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
        Mon::new(&d, "RATTATA", 5, &["TACKLE"]),
    ];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 7);
    b.player.hp = 0; // the chain's poison tick already took it down
    b.player_perish = 1;
    let mut steps = Vec::new();
    b.endturn_tables(&d, &mut steps);
    let faints = steps
        .iter()
        .filter(|s| matches!(s, Step::Faint { .. }))
        .count();
    assert_eq!(faints, 0, "a second faint came out");
}

/// HIDDEN_POWER is the IV-derived move it is in the ROM — the damage it
/// deals follows the attacker's IVs, and the type does too (a mixed spread
/// that lands on FIRE hits a Grass foe for ×2 where the old fixed-NORMAL
/// version would have been neutral).
#[test]
fn hidden_power_uses_the_attackers_ivs() {
    let d = dex();
    let c = chart();
    let probe = |ivs: [u8; 6]| -> (u32, Pokedex) {
        let db = Pokedex::load();
        let mut party = vec![Mon::new(&db, "CHARMANDER", 40, &["HIDDEN_POWER"])];
        party[0].ivs = ivs;
        // Give the attacker room to swing: a plain foe, no stages.
        let mut b = Battle::new(&db, party, "RATTATA", 40, 7);
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        let steps = b.plan_turn(&db, &c, "HIDDEN_POWER");
        let dmg = steps
            .iter()
            .filter_map(|s| match s {
                Step::Attack { damage, .. } => Some(*damage as u32),
                _ => None,
            })
            .sum::<u32>();
        (dmg, db)
    };
    // All 31s: power 70, type 17 (DARK).
    let (dmg_high, _db) = probe([31; 6]);
    assert_eq!(firered_data::battle::hidden_power(&[31; 6]), (70, 17));
    assert!(dmg_high > 0, "the max-power roll lands");
    // All 0s: power 30, type 1 (FIGHTING) — the weakest roll.
    let (dmg_low, _) = probe([0; 6]);
    assert_eq!(firered_data::battle::hidden_power(&[0; 6]), (30, 1));
    assert!(
        dmg_high > dmg_low,
        "more IVs, more damage ({dmg_high} vs {dmg_low})"
    );
}

/// SPIKES skip anything that floats (Cmd_switchineffects,
/// battle_script_commands.c:4971-4975): a Flying-type and a LEVITATE
/// holder walk over them, a grounded mon is pricked.
#[test]
fn spikes_skip_flying_and_levitate() {
    let d = dex();
    let c = chart();
    let prick = |species: &str, ability: Option<&str>| -> u16 {
        let db = Pokedex::load();
        let mut party = vec![Mon::new(&db, "CHARMANDER", 30, &["TACKLE"])];
        party.push(Mon::new(&db, species, 30, &["TACKLE"]));
        party.push(Mon::new(&db, species, 30, &["TACKLE"]));
        if let Some(a) = ability {
            party[1].ability = Some(a.to_string());
            party[2].ability = Some(a.to_string());
        }
        let mut b = Battle::new(&db, party, "RATTATA", 30, 5);
        b.enemy_spikes = 1; // one layer, the switch-in takes 1/8
        b.player.hp = 1;
        let _steps = b.plan_turn(&db, &c, "TACKLE");
        // The backup (party slot 1) came in: how much did it lose?
        b.party[1].max_hp.saturating_sub(b.party[1].hp)
    };
    // PIDGEY is Flying: untouched. RATTATA is Normal: pricked.
    assert_eq!(prick("PIDGEY", None), 0, "a Flying-type floats over");
    assert!(prick("RATTATA", None) > 0, "a grounded mon is pricked");
    // A LEVITATE holder is untouched even without the Flying type.
    assert_eq!(
        prick("GEODUDE", Some("LEVITATE")),
        0,
        "LEVITATE floats over too"
    );
}

/// WONDER_GUARD only stops *damaging* moves (the ROM's `&& power`): a
/// status move walks past it, a non-super-effective damaging one doesn't.
#[test]
fn wonder_guard_lets_status_moves_through() {
    let d = dex();
    let c = chart();
    let mut shed = dex_mon("SHEDINJA", 50);
    shed.ability = Some("WONDER_GUARD".into());
    let tackle = d.move_("TACKLE").unwrap().clone();
    assert!(
        firered_data::battle::wonder_guard_blocks(&d, &c, &tackle, &shed),
        "TACKLE is stopped"
    );
    let growl = d.move_("GROWL").unwrap().clone();
    assert_eq!(growl.power, 0, "GROWL is a status move");
    assert!(
        !firered_data::battle::wonder_guard_blocks(&d, &c, &growl, &shed),
        "the status move goes through"
    );
    // The engine path honours it too: GROWL's Attack drop lands.
    let mut party = vec![Mon::new(&dex(), "CHARMANDER", 40, &["GROWL"])];
    party[0].ivs = [0; 6];
    let mut b = Battle::new(&dex(), party, "RATTATA", 40, 3);
    b.enemy.ability = Some("WONDER_GUARD".into());
    b.enemy.species = "SHEDINJA".into();
    b.enemy.type_ids = shed.type_ids.clone();
    let steps = b.plan_turn(&dex(), &c, "GROWL");
    assert!(
        steps.iter().any(|s| matches!(s, Step::StatChange { .. })),
        "the drop is not blocked ({} steps)", steps.len()
    );
}

fn dex_mon(species: &str, level: u8) -> Mon {
    Mon::new(&dex(), species, level, &[])
}

/// M846：登记页的节拍表（`Task_DexScreen_RegisterMonToPokedex` 的钟）。
/// 帧号来自真 ROM 自己跑一遍的逐帧抓取（docs/regression-m846/notes.md）：
/// 闪白 16 步 → 白里 21 帧（图鉴屏装载）→ 淡入 14 帧 → 光标 17 帧（原作
/// 那 30 帧的头 13 帧压在淡入里）→ 条目页那一帧（只有底栏的 `{A}NEXT`
/// 露出来）→ 空转一帧 → 面板六帧长出来 → 清框那一帧放叫声、此后才认 A/B。
#[test]
fn dex_registration_runs_the_roms_beats() {
    let reg = |t| DexRegistration {
        category: 1,
        page: 0,
        slot: 0,
        species: "PIDGEY".to_string(),
        t,
    };
    // The ROM's own constants and the frame each one lands on.
    assert_eq!(
        (
            DexRegistration::WHITE_OUT,
            DexRegistration::WHITE_HOLD,
            DexRegistration::FADE_IN,
            DexRegistration::CURSOR_VISIBLE,
            DexRegistration::ZOOM
        ),
        (16, 21, 14, 17, 6)
    );
    assert_eq!(DexRegistration::PAGE_AT, 38, "the page comes back in");
    assert_eq!(DexRegistration::FADE_IN_END, 52, "its own colours arrive");
    assert_eq!(DexRegistration::CURSOR_END, 69, "the outline leaves");
    assert_eq!(DexRegistration::MON_PAGE_AT, 82, "`case 8`'s draw");
    assert_eq!(DexRegistration::ZOOM_AT, 84, "`case 10`'s first scale");
    assert_eq!(DexRegistration::CRY_AT, 90, "the box clears, the cry plays");

    // The white: the fade is *started* on frame 0, sixteen steps land (the
    // last already white), it holds while the dex screen loads and comes
    // back over the page.
    let curve: Vec<u8> = (0..70).map(|t| reg(t).white()).collect();
    assert_eq!(curve[0], 0, "frame 0 still shows the screen it started on");
    assert_eq!(curve[1..=16], (1..=16).collect::<Vec<u8>>()[..]);
    assert!(curve[17..=37].iter().all(|y| *y == 16), "held white");
    assert_eq!(
        curve[38..52],
        (1..=14).rev().collect::<Vec<u8>>()[..],
        "back in"
    );
    assert!(curve[52..].iter().all(|y| *y == 0), "the page itself");

    // The cursor: `case 5`'s object, visible on the page's own frames.
    assert!((0..52).all(|t| !reg(t).cursor_up()));
    assert!((52..69).all(|t| reg(t).cursor_up()));
    assert!((69..=120).all(|t| !reg(t).cursor_up()));
    // Its palette pair: the ROM's timer is at 15 when the page's colours
    // arrive (pair 3) and walks 0, 1, 2, 3 four frames at a time — the
    // ROM's own palette changes land on t 53, 57, 61 and 65 — then stops
    // with `case 6`, leaving the plate on pair 3.
    assert_eq!(
        (52..70).map(|t| reg(t).cursor_pal()).collect::<Vec<_>>(),
        vec![3, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3]
    );

    // The zoom: six scales, one a frame, and only then input.
    assert!((0..84).all(|t| reg(t).zoom().is_none()));
    assert_eq!(
        (84..90).map(|t| reg(t).zoom().unwrap()).collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4, 5]
    );
    assert!((90..=120).all(|t| reg(t).zoom().is_none()));
    assert!((0..=90).all(|t| !reg(t).ready()), "everything swallowed");
    assert!(reg(91).ready(), "`case 11` takes A or B the frame after");
    // The mon page is drawn on `case 8`'s frame — two before the zoom.
    assert!(!reg(81).mon_page() && reg(82).mon_page());
    assert!(!reg(89).mon_page_shown() && reg(90).mon_page_shown());
}

/// M846：面板从名牌里长出来（`DexScreen_DexPageZoomEffectFrame`）的落点。
/// 一格页的普通情形：名牌在 (11,11)，于是左 11 − 2s、上 11 − s，宽 6 + 4s、
/// 高 3 + 2s，尽头按屏幕夹住 —— 六帧里框的左缘每帧走 16 px。
#[test]
fn the_registration_zoom_grows_out_of_the_name_plate() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    // The field colour the box is drawn over (`sKantoDexTiles`' slot 3).
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let field = pal[2 * 16 + 3];
    let field = Rgba::rgb(field[0], field[1], field[2]);
    for y in 0..SCREEN_H as u32 {
        for x in 0..SCREEN_W as u32 {
            fb.set_pixel(x, y, field);
        }
    }
    let mut edges = Vec::new();
    for scale in 0..6u8 {
        draw_dex_page_zoom(&mut fb, scale, 11, 11);
        // The box's own left edge on its top row: the first pixel that is
        // no longer the field.
        let top = (11 - scale as i32).max(2) as u32;
        let row = top * 8 + 4;
        let left = (0..SCREEN_W as u32)
            .find(|x| fb.get_pixel(*x, row).map(|c| c != field).unwrap_or(false))
            .expect("the box's top edge is somewhere");
        edges.push(left / 8);
    }
    assert_eq!(edges, vec![11, 9, 7, 5, 3, 1], "two tiles a scale");
}
