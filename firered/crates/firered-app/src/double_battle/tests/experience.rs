use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
    let mut m = Mon::new(&dex(), species, level, moves);
    m.speed = 50;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// Slot 0's action menu with a bag holding the PP items.
fn at_menu() -> DoubleBattle {
    let d = dex();
    let c = TypeChart::load();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            mon("NIDORAN_M", 24, &["TACKLE"]),
            mon("NIDORAN_F", 24, &["TACKLE"]),
        ],
        7,
    );
    settle_intro(&mut b, &d, &c);
    for _ in 0..400 {
        b.update_ui(&d, &c, &InputState::new());
    }
    b.bag = firered_data::Bag::default();
    b.bag.add("ETHER", 2);
    b.bag.add("ELIXIR", 1);
    b.bag.add("PP_UP", 1);
    b
}

fn tap(b: &mut DoubleBattle, btn: GbButton) {
    let d = dex();
    let c = chart();
    let mut i = InputState::new();
    i.begin_frame();
    i.press(btn);
    b.update_ui(&d, &c, &i);
}

/// Open the bag, walk to an item's row and pick USE.
fn pick_item(b: &mut DoubleBattle, name: &str) {
    tap(b, GbButton::Right);
    tap(b, GbButton::A);
    let items = firered_data::ItemDb::shared();
    let row = b
        .bag_state
        .as_ref()
        .expect("the bag is up")
        .rows(&b.bag, items)
        .iter()
        .position(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("{name} is in the bag"));
    for _ in 0..row {
        tap(b, GbButton::Down);
    }
    tap(b, GbButton::A); // the row's A menu
    tap(b, GbButton::A); // USE
}

/// M546: ETHER asks *which* move on the party screen it opened —
/// `ItemUseCB_TryRestorePP`'s `ShowMoveSelectWindow` (party_menu.c:
/// 4591-4616, 4548-4571) — and only that move comes back.
#[test]
fn the_pp_chooser_restores_the_picked_move() {
    let mut b = at_menu();
    let full = b.player[1].mon.moves[1].1;
    b.player[1].mon.moves[1].1 -= 4; // TAIL_WHIP is short
    b.player_party[1].moves[1].1 -= 4;
    pick_item(&mut b, "ETHER");
    assert_eq!(
        b.item_picking.as_deref(),
        Some("ETHER"),
        "the party screen opens first"
    );
    tap(&mut b, GbButton::Down); // the partner's row
    tap(&mut b, GbButton::A);
    assert_eq!(
        b.pp_move.as_ref().map(|(_, idx, cursor)| (*idx, *cursor)),
        Some((1, 0)),
        "the move window rides on the party screen, cursor on slot 0"
    );
    // The window's own line is the ROM's `PARTY_MSG_RESTORE_WHICH_MOVE`
    // (its prompt is drawn by the party screen, so it is read off the
    // state's own source of truth).
    assert_eq!(
        firered_data::party_menu::RESTORE_WHICH_MOVE,
        "Restore which move?"
    );
    tap(&mut b, GbButton::Down); // onto TAIL_WHIP
    assert_eq!(b.pp_move.as_ref().map(|(_, _, m)| *m), Some(1));
    tap(&mut b, GbButton::A);
    assert!(b.pp_move.is_none(), "the window closed on the pick");
    assert_eq!(b.bag.count("ETHER"), 1, "one ether spent");
    assert_eq!(b.player[1].mon.moves[1].1, full, "TAIL_WHIP restored");
    assert_eq!(
        b.player[1].mon.moves[0].1,
        b.player_party[1].moves[0].1,
        "the other move is untouched"
    );
    assert!(b.bag_state.is_some(), "the bag is back up");
    assert!(
        b.bag_state
            .as_ref()
            .unwrap()
            .msg
            .as_deref()
            .unwrap()
            .contains("PP was restored"),
        "{:?}",
        b.bag_state.as_ref().unwrap().msg
    );
}

/// B in the move window steps back to the party screen's own prompt
/// (`ReturnToUseOnWhichMon`, party_menu.c:4628-4634) without spending
/// anything.
#[test]
fn the_pp_chooser_backs_out_to_the_party_screen() {
    let mut b = at_menu();
    pick_item(&mut b, "ETHER");
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::A);
    assert!(b.pp_move.is_some());
    tap(&mut b, GbButton::B);
    assert!(b.pp_move.is_none(), "back to the party screen");
    assert_eq!(b.item_picking.as_deref(), Some("ETHER"), "item still aimed");
    assert_eq!(b.bag.count("ETHER"), 2, "nothing spent");
    // B again leaves the party screen for the bag, item kept.
    tap(&mut b, GbButton::B);
    assert!(b.item_picking.is_none());
    assert!(b.bag_state.is_some(), "the bag page is back");
}

/// The heal-all elixirs skip the chooser: the ROM only opens the move
/// window for `ITEM4_HEAL_PP_ONE` items (party_menu.c:4601-4608).
#[test]
fn the_heal_all_elixir_skips_the_chooser() {
    let mut b = at_menu();
    let full = (
        b.player[1].mon.moves[0].1,
        b.player[1].mon.moves[1].1,
    );
    b.player[1].mon.moves[0].1 -= 3;
    b.player[1].mon.moves[1].1 -= 3;
    b.player_party[1].moves[0].1 -= 3;
    b.player_party[1].moves[1].1 -= 3;
    pick_item(&mut b, "ELIXIR");
    tap(&mut b, GbButton::Down); // the partner
    assert!(b.pp_move.is_none(), "no move window for ELIXIR");
    tap(&mut b, GbButton::A);
    assert_eq!(b.bag.count("ELIXIR"), 0, "spent");
    assert_eq!(
        (b.player[1].mon.moves[0].1, b.player[1].mon.moves[1].1),
        full,
        "every move came back"
    );
}

/// PP UP / PP MAX are *not* battle items: the ROM's table leaves their
/// `battleUsage` at 0 (src/data/items.json), so the battle bag offers
/// CANCEL alone (`OpenContextMenu`'s else branch, item_menu.c:1352-1358)
/// — `ItemUseCB_PPUp`'s "Boost which move's PP?" (party_menu.c:4718-4724)
/// is the *field* party menu's flow. The item stays put here.
#[test]
fn pp_up_is_refused_in_battle() {
    let mut b = at_menu();
    assert_eq!(b.bag.count("PP_UP"), 1, "the bag's own PP Up");
    tap(&mut b, GbButton::Right);
    tap(&mut b, GbButton::A);
    let items = firered_data::ItemDb::shared();
    let row = b
        .bag_state
        .as_ref()
        .unwrap()
        .rows(&b.bag, items)
        .iter()
        .position(|(n, _)| n == "PP_UP")
        .expect("PP_UP is in the bag");
    for _ in 0..row {
        tap(&mut b, GbButton::Down);
    }
    tap(&mut b, GbButton::A);
    let (rows, _) = b
        .bag_state
        .as_ref()
        .unwrap()
        .menu
        .as_ref()
        .expect("the A menu");
    assert_eq!(rows.as_slice(), ["CANCEL"], "no USE row for a PP Up");
    assert_eq!(b.bag.count("PP_UP"), 1, "nothing was spent");
    assert!(b.item_picking.is_none(), "no party screen either");
}

/// The window itself draws: the party screen with the mon's moves in
/// `sMoveSelectWindowTemplate`'s box (144, 88)-(232, 152).
#[test]
fn the_move_window_draws_over_the_party_screen() {
    let frame = |b: &DoubleBattle| {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    };
    let mut b = at_menu();
    pick_item(&mut b, "ETHER");
    tap(&mut b, GbButton::Down);
    let party_only = frame(&b);
    tap(&mut b, GbButton::A);
    assert!(b.pp_move.is_some());
    let with_window = frame(&b);
    // `draw_user_window` puts the frame seven pixels outside the
    // template's own rect: (144,88)-(232,152) -> (137,81)-(238,158). The
    // message band (rows 130+) swaps its own line, so the count is taken
    // above it: the frame's top edge and the moves' rows.
    let changed = (137..239)
        .flat_map(|x| (81..130).map(move |y| (x, y)))
        .filter(|(x, y)| {
            party_only.get_pixel(*x as u32, *y as u32)
                != with_window.get_pixel(*x as u32, *y as u32)
        })
        .count();
    assert!(
        changed > 500,
        "the move window is drawn ({changed} px in its own box)"
    );
    // Nothing outside the window and the message band (which swaps
    // "Use on which POKéMON?" for "Restore which move?") moved.
    let outside = (0..SCREEN_W)
        .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
        .filter(|&(x, y)| !(137..239).contains(&x) && !(128..160).contains(&y))
        .filter(|(x, y)| {
            party_only.get_pixel(*x as u32, *y as u32)
                != with_window.get_pixel(*x as u32, *y as u32)
        })
        .count();
    assert_eq!(outside, 0, "{outside} px changed outside the window");
}
