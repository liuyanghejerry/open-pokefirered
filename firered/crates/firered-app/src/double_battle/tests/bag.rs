#[test]
fn draft_double_bag_uses_owned_item_catalog() {
    let mut d=dex();let mut item=firered_data::ItemDb::shared().get("POTION").unwrap().clone();item.name="STUDIO_DRAW_TONIC".into();item.display="DRAFT TONIC".into();item.description="Draft medicine.".into();item.icon_source=Some("SUPER_POTION".into());
    d.set_preview_items(firered_data::ItemDb::with_overrides([item]));
    let seed=|species:&str|Mon::new(&d,species,20,&["GROWL"]);
    let mut b=DoubleBattle::new_trainer(&d,&[seed("CHARMANDER"),seed("SQUIRTLE")],"COOLTRAINER_GEORGE","TESTER",20,vec![seed("RATTATA"),seed("PIDGEY")],7);
    settle_intro(&mut b,&d,&chart());b.bag=firered_data::Bag::default();b.bag.add_with_items(d.items(),"STUDIO_DRAW_TONIC",2);b.bag_state=Some(crate::battle::BattleBag::new());
    let cfg=RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);let mut actual=FrameBuffer::new(cfg.clone(),Rgba::BLACK);b.draw(&mut actual);
    let mut expected=FrameBuffer::new(cfg.clone(),Rgba::BLACK);crate::battle::draw_battle_bag_with_catalog(&mut expected,&b.bag,b.bag_state.as_ref().unwrap(),b.player_female,d.items());assert_eq!(actual.data,expected.data);
    b.studio_items=None;let mut stale=FrameBuffer::new(cfg,Rgba::BLACK);b.draw(&mut stale);assert_ne!(actual.data,stale.data);
}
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

/// Slot 0's action menu over a board with a bench mon, and a bag holding
/// the items the tests reach for.
fn at_menu() -> DoubleBattle {
    let d = dex();
    let c = TypeChart::load();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &[
            mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            mon("SQUIRTLE", 6, &["TACKLE", "TAIL_WHIP"]),
            mon("PIKACHU", 6, &["THUNDER_SHOCK"]),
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
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
    b.bag = firered_data::Bag::default();
    b.bag.add("POTION", 3);
    b.bag.add("X_ATTACK", 2);
    b.bag.add("POKE_BALL", 5);
    b.bag.add("REVIVE", 1);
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

/// Open the bag from the action menu, walk to an item's row and pick USE
/// — the battle bag's own two presses (`OpenContextMenu`'s USE row, then
/// `Task_ItemMenuAction_BattleUse`).
fn pick_item(b: &mut DoubleBattle, name: &str) {
    pick_item_in(b, name, 0)
}

/// The same walk on a given pocket tab (`gBagMenuState.pocket`): the bag
/// page shows one pocket at a time, so a ball lives under POKE_BALLS and
/// the TOWN MAP under KEY ITEMS.
fn pick_item_in(b: &mut DoubleBattle, name: &str, pocket: usize) {
    tap(b, GbButton::Right);
    tap(b, GbButton::A);
    assert!(b.bag_state.is_some(), "the bag is up");
    for _ in 0..pocket {
        tap(b, GbButton::Right); // L/R flip the pocket tab
    }
    assert_eq!(b.bag_state.as_ref().unwrap().pocket, pocket);
    let items = firered_data::ItemDb::shared();
    let row = b
        .bag_state
        .as_ref()
        .unwrap()
        .rows(&b.bag, items)
        .iter()
        .position(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("{name} is in the pocket {pocket}"));
    for _ in 0..row {
        tap(b, GbButton::Down);
    }
    tap(b, GbButton::A); // the row's A menu
    tap(b, GbButton::A); // USE
}

/// The bag's message window line, if one is up.
fn bag_msg(b: &DoubleBattle) -> Option<String> {
    b.bag_state.as_ref().and_then(|s| s.msg.clone())
}

/// The action menu's BAG slot: RIGHT steps onto it (`HandleInputChoose
/// Action`'s cursor walk, battle_controller_player.c:246-300) and A hands
/// over to the bag list, exactly as `PlayerHandleChooseItem` does
/// (battle_controller_player.c:2456-2461).
#[test]
fn the_bag_slot_opens_the_item_list() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    tap(&mut b, GbButton::Right);
    assert_eq!(b.cursor, 1, "the cursor sits on BAG");
    tap(&mut b, GbButton::A);
    let state = b.bag_state.as_ref().expect("the bag page took over");
    assert_eq!(state.pocket, 0, "the ITEMS tab");
    assert_eq!(state.cursor, 0, "on the first row");
    assert_eq!(
        b.bag.slots[0].0, "POTION",
        "the rows are the bag's own items"
    );
    // B leaves without using anything: the action menu is back and the
    // battler still has to choose.
    tap(&mut b, GbButton::B);
    assert!(b.bag_state.is_none());
    assert!(b.action_list, "back at FIGHT/BAG/POKéMON/RUN");
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
    assert!(b.pending[0].is_none(), "nothing was committed");
}

/// M545's core: a potion aimed at the *partner* heals the partner — the
/// item's party screen is the doubles layout, so either active is a
/// target (GetPartyLayoutFromBattleType → PARTY_LAYOUT_DOUBLE,
/// party_menu.c:5823-5830).
#[test]
fn a_potion_heals_the_partner_off_the_item_screen() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    b.player[1].mon.hp = 40;
    b.player_party[1].hp = 40;
    pick_item(&mut b, "POTION");
    assert_eq!(b.item_picking.as_deref(), Some("POTION"));
    // Down once: slot 0 is the first row (the actives lead the order),
    // the partner is the second.
    tap(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 1, "the partner's own row");
    tap(&mut b, GbButton::A);
    assert!(b.item_picking.is_none(), "the item screen closed");
    assert_eq!(b.player[1].mon.hp, 60, "SQUIRTLE took the potion");
    assert_eq!(b.player_party[1].hp, 60, "and its party row too");
    assert_eq!(b.player[0].mon.hp, 200, "the user is untouched");
    assert_eq!(b.bag.count("POTION"), 2, "one potion spent");
    assert!(
        bag_msg(&b).unwrap().contains("HP was restored"),
        "the ROM's own line in the bag's message window: {:?}",
        bag_msg(&b)
    );
    assert!(b.bag_state.is_some(), "and the bag page is back up");
}

/// The turn belongs to the item: leaving the bag commits
/// `B_ACTION_USE_ITEM` for this battler (battle_main.c:3295-3306), the
/// partner's menu opens, and the turn resolves with the item action
/// spending its slot without a second effect
/// (`BattleScript_PlayerUseItem` is `moveendcase 15; end`).
#[test]
fn an_item_spends_the_battlers_turn() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    b.player[1].mon.hp = 40;
    b.player_party[1].hp = 40;
    pick_item(&mut b, "POTION");
    tap(&mut b, GbButton::Down); // the party screen: the partner's row
    tap(&mut b, GbButton::A);
    tap(&mut b, GbButton::B); // close the bag
    assert!(b.bag_state.is_none());
    let queued = b.pending[0].as_ref().expect("slot 0's action");
    assert!(queued.is_item, "the action is the item");
    assert_eq!(queued.move_name, "POTION");
    assert!(matches!(b.phase, DPhase::Choose { slot: 1 }), "slot 1 is up");
    assert_eq!(b.player[1].mon.hp, 60, "one potion's worth");
    // Slot 1 attacks; the turn resolves — the item action spends its
    // slot silently, so no second dose lands and nothing prints for it.
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(matches!(b.phase, DPhase::Resolve));
    assert!(
        !b.messages
            .iter()
            .any(|m| m.contains("POTION") || m.contains("restored")),
        "the item prints nothing at its turn-order slot: {:?}",
        b.messages
    );
}

/// The party screen's own walk reaches the bench: a potion can top up a
/// benched mon, and that heal is what the session writes back.
#[test]
fn a_potion_can_heal_a_bench_mon() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    b.player_party[2].hp = 30;
    pick_item(&mut b, "POTION");
    tap(&mut b, GbButton::Down);
    tap(&mut b, GbButton::Down);
    assert_eq!(b.cursor, 2, "the bench row");
    tap(&mut b, GbButton::A);
    assert_eq!(b.player_party[2].hp, 50, "PIKACHU took the potion");
    assert_eq!(b.bag.count("POTION"), 2);
    // The battle's own two actives are untouched.
    assert_eq!(b.player[0].mon.hp, 200);
    assert_eq!(b.player[1].mon.hp, 200);
    tap(&mut b, GbButton::B);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.player_party[2].hp, 50, "still healed after the turn");
}

/// REVIVE from the item screen brings a fainted mon back — the doubles
/// layout greys nothing out, and the effect table decides (party_menu.c:
/// 4470-4490's `gText_WontHaveEffect` for the rest).
#[test]
fn a_revive_wakes_a_fainted_mon() {
    let mut b = at_menu();
    b.player[1].mon.hp = 0;
    b.player[1].fainted = true;
    b.player_party[1].hp = 0;
    pick_item(&mut b, "REVIVE");
    assert_eq!(b.item_picking.as_deref(), Some("REVIVE"));
    tap(&mut b, GbButton::Down); // the fainted partner's row
    assert_eq!(b.cursor, 1);
    tap(&mut b, GbButton::A);
    assert_eq!(b.player[1].mon.hp, 100, "half of its 200 max");
    assert_eq!(b.player_party[1].hp, 100, "and the party row");
    assert_eq!(b.bag.count("REVIVE"), 0, "spent");
}

/// X items land on the *commanded* battler, not on a chosen one:
/// `BattleUseFunc_StatBooster` reads
/// `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]` (item_use.c:757),
/// i.e. whichever battler the menu belongs to.
#[test]
fn an_x_item_goes_to_the_acting_battler() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    pick_item(&mut b, "X_ATTACK");
    assert!(
        b.item_picking.is_none(),
        "no party screen: the stat booster has no target pick"
    );
    assert_eq!(b.player[0].stages.attack, 1, "CHARMANDER's ATTACK rose");
    assert_eq!(b.player[1].stages.attack, 0, "the partner's did not");
    assert_eq!(b.bag.count("X_ATTACK"), 1, "one spent");
    assert!(
        bag_msg(&b).unwrap().contains("ATTACK"),
        "{:?}",
        bag_msg(&b)
    );
    // The item still spends the turn once the bag closes.
    tap(&mut b, GbButton::B);
    assert!(b.pending[0].as_ref().unwrap().is_item);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(matches!(b.phase, DPhase::Resolve));
    assert_eq!(b.player[0].stages.attack, 1, "the boost holds");
}

/// A ball in a trainer battle: the throw is blocked
/// (`BattleScript_TrainerBallBlock`, battle_scripts_2.s:116-122), the
/// ball stays in the bag and no turn is spent — the same rule the single
/// engine already keeps.
#[test]
fn a_ball_is_blocked_in_a_trainer_battle() {
    let d = dex();
    let c = chart();
    let mut b = at_menu();
    // Balls live in the POKE BALLS pocket (`ItemId_GetPocket`): the bag
    // page shows one pocket at a time.
    pick_item_in(&mut b, "POKE_BALL", 1);
    assert!(
        bag_msg(&b).unwrap().contains("blocked"),
        "{:?}",
        bag_msg(&b)
    );
    assert_eq!(b.bag.count("POKE_BALL"), 5, "the ball stays");
    assert!(!b.pending.iter().any(|p| p.is_some()), "no action queued");
    tap(&mut b, GbButton::B);
    assert!(
        matches!(b.phase, DPhase::Choose { slot: 0 }),
        "still this battler's menu"
    );
    let _ = (d, c);
}

/// An item with no battle use is refused with `gText_WontHaveEffect` and
/// nothing is consumed — the ROM only offers USE for rows whose
/// `ItemId_GetBattleUsage` is set (item_menu.c:1344-1358).
#[test]
fn an_unusable_item_is_refused() {
    let mut b = at_menu();
    b.bag.add("TOWN_MAP", 1);
    // TOWN_MAP has no battle use, so its A menu carries CANCEL alone
    // (`sContextMenuItems_Cancel`, item_menu.c:1344-1358): USE does not
    // exist and nothing can be spent.
    tap(&mut b, GbButton::Right);
    tap(&mut b, GbButton::A);
    // KEY ITEMS is the last tab; the map lives there.
    for _ in 0..4 {
        tap(&mut b, GbButton::Right);
    }
    tap(&mut b, GbButton::A);
    let (rows, _) = b.bag_state.as_ref().unwrap().menu.as_ref().expect("the A menu");
    assert_eq!(rows.as_slice(), ["CANCEL"], "no USE row for it");
    assert_eq!(b.bag.count("TOWN_MAP"), 1, "nothing was spent");
}

/// The screens themselves: the bag list draws over the battle screen,
/// and the item's target screen is the doubles party layout carrying
/// "Use on which POKéMON?" (PARTY_MSG_USE_ON_WHICH_MON).
#[test]
fn the_bag_and_item_screens_draw() {
    let d = dex();
    let c = chart();
    let frame = |b: &DoubleBattle| {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    };
    let mut b = at_menu();
    let battle = frame(&b);
    // BAG + A: the bag page swaps the battle screen out entirely (the ROM
    // runs the same bag menu as the field, `CB2_BagMenuFromBattle`).
    tap(&mut b, GbButton::Right);
    tap(&mut b, GbButton::A);
    let bag = frame(&b);
    let field_bag = {
        // The field bag's own screen, for comparison: the same drawing
        // call with the same state.
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        crate::battle::draw_bag_page(
            &mut fb,
            &b.bag,
            firered_data::ItemDb::shared(),
            0,
            0,
            false,
        );
        fb
    };
    let diff = (0..SCREEN_W)
        .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
        .filter(|(x, y)| {
            bag.get_pixel(*x as u32, *y as u32) != field_bag.get_pixel(*x as u32, *y as u32)
        })
        .count();
    assert_eq!(
        diff, 0,
        "the battle bag is the field bag's own screen ({diff} px differ)"
    );
    let same_as_battle = (0..SCREEN_W)
        .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
        .filter(|(x, y)| {
            battle.get_pixel(*x as u32, *y as u32) == bag.get_pixel(*x as u32, *y as u32)
        })
        .count();
    assert!(
        same_as_battle < (SCREEN_W * SCREEN_H) as usize / 8,
        "the bag replaced the battle screen ({same_as_battle} px match)"
    );
    // A on the row opens its A menu; A on USE opens the item's party
    // screen (another whole-screen swap).
    tap(&mut b, GbButton::A);
    let menu = frame(&b);
    assert!(
        bag.get_pixel(180, 140) != menu.get_pixel(180, 140)
            || bag.get_pixel(200, 125) != menu.get_pixel(200, 125),
        "the A menu draws over the bag"
    );
    tap(&mut b, GbButton::A);
    assert_eq!(b.item_picking.as_deref(), Some("POTION"));
    let screen = frame(&b);
    let same_as_menu = (0..SCREEN_W)
        .flat_map(|x| (0..SCREEN_H).map(move |y| (x, y)))
        .filter(|(x, y)| {
            menu.get_pixel(*x as u32, *y as u32) == screen.get_pixel(*x as u32, *y as u32)
        })
        .count();
    assert!(
        same_as_menu < (SCREEN_W * SCREEN_H) as usize / 2,
        "the party screen replaced the bag ({same_as_menu} px match)"
    );
    let _ = (d, c);
}
