use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 200;
    m.hp = 200;
    m
}

/// A board whose four mons all fly home quickly: slot 0's SCRATCH only
/// ever needs a target and the two foes are as slow as they come.
fn session(seed: u32) -> DoubleBattle {
    let d = dex();
    DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH", "SURF"], 200),
            strong("SQUIRTLE", &["TACKLE"], 90),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        seed,
    )
}

fn frame(b: &DoubleBattle) -> FrameBuffer {
    let mut fb = FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK);
    b.draw(&mut fb);
    fb
}

fn px(fb: &FrameBuffer, x: i32, y: i32) -> Rgba {
    fb.get_pixel(x as u32, y as u32).unwrap()
}

/// How many pixels inside `rect` carry one of `colors`.
fn count_colors(fb: &FrameBuffer, colors: &[Rgba], rect: (i32, i32, i32, i32)) -> usize {
    let mut n = 0;
    for y in rect.1..rect.3 {
        for x in rect.0..rect.2 {
            if colors.contains(&px(fb, x, y)) {
                n += 1;
            }
        }
    }
    n
}

/// How many pixels inside `rect` carry a colour from `art`'s tile `tile`.
fn art_pixels(fb: &FrameBuffer, art: &[u8], rect: (i32, i32, i32, i32)) -> usize {
    let mut colors = Vec::new();
    for i in (0..art.len()).step_by(4) {
        let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
        if art[i + 3] != 0 && !colors.contains(&c) {
            colors.push(c);
        }
    }
    count_colors(fb, &colors, rect)
}

/// The same count for one tile of an element strip.
fn tile_pixels(
    fb: &FrameBuffer,
    element: &str,
    tile: usize,
    rect: (i32, i32, i32, i32),
) -> usize {
    let e = firered_data::battle_bg::element(element).expect(element);
    art_pixels(fb, e.tile(tile), rect)
}

/// The HP bar's own fill colours: the green element's bright greens, which
/// neither the "HP" label's art nor the boxes' panels carry, so a hit can
/// only be the strip itself (the bar's white and dark outline slots are
/// shared with the label's glyphs and the panel's border).
fn bar_green_colors() -> Vec<Rgba> {
    let e = firered_data::battle_bg::element("hp_bar_green").expect("bar art");
    let mut colors: Vec<Rgba> = Vec::new();
    for t in 1..e.tiles() {
        let tile = e.tile(t);
        for i in (0..tile.len()).step_by(4) {
            let c = crate::battle::expand5(Rgba::new(tile[i], tile[i + 1], tile[i + 2], 255));
            if tile[i + 3] != 0
                && c.g as i32 > c.r as i32 + 40
                && c.g > 150
                && !colors.contains(&c)
            {
                colors.push(c);
            }
        }
    }
    colors
}

/// Page the send-out through and let the boxes land, so the frame is the
/// ROM's settled doubles board (the burst and the tray's fade are over).
fn at_menu(b: &mut DoubleBattle) {
    let (d,c)=(dex(),chart());settle_intro(b,&d,&c);
}

/// The four boxes stand where `InitBattlerHealthboxCoords`
/// (src/battle_interface.c:726-757) puts them: player left (159,75),
/// opponent left (44,19), player right (171,100), opponent right (32,44)
/// — sprite centres, so the 128x32 art's top-left corner is the centre
/// less (32,16) and the whole box is the ROM's two 64x32 OAM sprites side
/// by side (CreateBattlerHealthboxSprites, :572-596; SpriteCB_HealthBoxOther
/// at box.x + 64, :659-668).
#[test]
fn the_four_boxes_stand_at_the_doubles_centres() {
    let b = session(7);
    for (i, center) in firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES
        .iter()
        .enumerate()
    {
        let name = ["player left", "opponent left", "player right", "opponent right"][i];
        assert_eq!(*center, [(159, 75), (44, 19), (171, 100), (32, 44)][i], "{name}");
        assert_eq!(
            firered_data::battle_bg::healthbox_origin(*center),
            (center.0 - 32, center.1 - 16),
            "{name}: 64x32 centre-to-corner"
        );
    }
    // Both sheets are the ROM's 128x32 two-sprite layout.
    for art in [
        firered_data::battle_bg::healthbox_doubles_player(),
        firered_data::battle_bg::healthbox_doubles_opponent(),
    ] {
        assert_eq!(art.len(), 128 * 32 * 4, "the doubles box art is 128x32");
    }
    // The boxes' four slots, in that same order, carry their own mons'
    // names: the left ones keep the ROM's slot order (player, opponent,
    // player, opponent) and the board's live HP bars are drawn on them.
    assert_eq!(b.player[0].mon.species, "CHARMANDER");
    assert_eq!(b.enemy[0].mon.species, "MEOWTH");
    assert_eq!(b.player[1].mon.species, "SQUIRTLE");
    assert_eq!(b.enemy[1].mon.species, "RATTATA");
}

/// The player's own two boxes inset their content by 8 px against the
/// foes': the ROM pastes the nickname at the main sprite's tile 2
/// (`UpdateNickInHealthbox`, battle_interface.c:1536) and hangs the
/// healthbar off box.x + 16 (`SpriteCB_HealthBar`'s HEALTHBAR_TYPE_PLAYER_DOUBLE,
/// :645-648); a foe's box uses tile 1 (:1546) and box.x + 8 (:650-653).
/// With the box's 128 own pixels on screen, the player-left box's HP strip
/// therefore starts at 127 + 48 = 175 and its "HP" label at 159, while a
/// foe's strip starts at 12 + 40 = 52 (the single battle's own numbers).
#[test]
fn the_players_boxes_inset_their_slots_by_eight_pixels() {
    let mut b = session(11);
    // Every mon is healthy, so the bar's green element is the one drawn
    // (MoveBattleBarGraphically's >50% branch).
    at_menu(&mut b);
    let fb = frame(&b);
    let green = bar_green_colors();
    assert!(!green.is_empty(), "the green element has its own fill colours");
    // Player left box: art corner (127, 59). Its strip runs y 75..82,
    // x 175..222; the 8 px the foe's box would start it at (167..174) is
    // the strip's own last tile under a reverted layout, and holds the
    // "HP" label run instead.
    let strip = (175, 75, 223, 83);
    let before = (167, 75, 175, 83);
    assert!(
        count_colors(&fb, &green, strip) > 120,
        "the player-left box's bar is a filled strip at its +48 slot"
    );
    assert_eq!(
        count_colors(&fb, &green, before),
        0,
        "and the 8 px the foe's slot would use carry no bar fill"
    );
    // A foe's box keeps the single battle's +40: opponent left's corner is
    // (12, 3), so its strip is x 52..99 and the 8 px before it (44..51,
    // where a player-style box would put the bar) stays clear.
    let foe_strip = (52, 19, 100, 27);
    let foe_before = (44, 19, 52, 27);
    assert!(
        count_colors(&fb, &green, foe_strip) > 120,
        "the opponent-left box's bar is filled at +40"
    );
    assert_eq!(
        count_colors(&fb, &green, foe_before),
        0,
        "the foe's box does not use the player's +48 slot"
    );
}

/// The nickname/level/badge slots follow the same 8-px split: the player's
/// name starts 16 px into the art (`UpdateNickInHealthbox`: 0x40 >> 5 = 2
/// tiles) against the foe's 8 (:1536 / :1546), the level field is the
/// right-hand OAM sprite's second tile for a player (0x420 >> 5 = 33,
/// `UpdateLvlInHealthbox` :773-785) and its first for a foe (0x400 >> 5 =
/// 32), and the status badge is at tile 0x12 = 18 against 0x11 = 17
/// (`UpdateStatusIconInHealthbox` :1605-1617).
#[test]
fn the_player_and_foe_nickname_level_and_badge_slots_differ() {
    let mut b = session(3);
    // One name on both sides: SPARKY's first glyph then marks each slot.
    b.player[0].mon.nickname = "SPARKY".to_string();
    b.enemy[0].mon.nickname = "SPARKY".to_string();
    // The foe's came with it into the battle (the party record), the
    // player's is the engine's live condition.
    b.player[0].mon.status = Some(StatusCondition::Burn);
    b.enemy[0].status = StatusCondition::Paralysis;
    at_menu(&mut b);
    let fb = frame(&b);
    // The boxes print in healthbox.pal's own ink
    // (AddTextPrinterAndCreateWindowOnHealthbox's color[] = {2, 1, 3});
    // M537 moved the doubles path off the action menu's MENU_INK.
    let hb = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
    let ink = Rgba::new(hb[0], hb[1], hb[2], 255);
    let first_ink_x = |x0: i32, x1: i32, y0: i32, y1: i32| {
        (x0..x1).find(|&x| (y0..y1).any(|y| px(&fb, x, y) == ink))
    };
    // Nicknames. Player-left box art corner (127, 59), its nickname band
    // y 64..74 (art rows 5..15); the foe-left box is the same band at
    // (12, 3) + (0, 5).
    assert_eq!(
        first_ink_x(12, 60, 8, 18),
        Some(20),
        "the foe's name starts at art x 8 (= screen 20)"
    );
    assert_eq!(
        first_ink_x(127, 175, 64, 74),
        Some(143),
        "the player's name starts at art x 16 (= screen 143)"
    );
    // Levels: "{LV_2}" is one 5-px ligature glyph then the digits, the run
    // right-aligned in a 24-px field by x = 5*(3-digits) — "40" gives 5.
    assert_eq!(
        first_ink_x(76, 108, 8, 18),
        Some(81),
        "the foe's level field starts at art 64 (= screen 76)"
    );
    assert_eq!(
        first_ink_x(191, 223, 64, 74),
        Some(204),
        "the player's level field starts at art 72 (= screen 199)"
    );
    // Badges: the 24x8 status strip starts at art x 16 for a player and
    // x 8 for a foe, art row 16 (screen y 75 / 19). The strip's own colour
    // marks it: its badge hue (SLP/PSN/BRN/FRZ/PAR), not the panel fill
    // and shadow it shares with the box (RGB spread over 100).
    let badge_colors = |status: &firered_data::StatusCondition| {
        let art = firered_data::battle_bg::status_badge(status).expect("badge art");
        let mut colors = Vec::new();
        for i in (0..art.pixels.len()).step_by(4) {
            let c = Rgba::new(art.pixels[i], art.pixels[i + 1], art.pixels[i + 2], 255);
            let spread = c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b);
            if art.pixels[i + 3] != 0 && spread > 100 && !colors.contains(&c) {
                colors.push(c);
            }
        }
        assert!(!colors.is_empty(), "the badge has its own hue");
        colors
    };
    let par = badge_colors(&StatusCondition::Paralysis);
    let burn = badge_colors(&StatusCondition::Burn);
    let first_badge_x = |colors: &Vec<Rgba>, x0: i32, x1: i32, y0: i32| {
        (x0..x1).find(|&x| (y0..y0 + 8).any(|y| colors.contains(&px(&fb, x, y))))
    };
    assert_eq!(
        first_badge_x(&par, 12, 60, 19),
        Some(20),
        "the foe's badge sits at art x 8 (= screen 20)"
    );
    assert_eq!(
        first_badge_x(&burn, 127, 175, 75),
        Some(143),
        "the player's badge sits at art x 16 (= screen 143)"
    );
}

/// The four battlers stand on `sBattlerCoords[IS_DOUBLE_BATTLE]`
/// (battle_anim_mons.c:39-44): player left (32,80), opponent left (200,40),
/// player right (90,88), opponent right (152,32) — each a 64x64 canvas
/// centred there, the ROM's `GetBattlerSpriteFinal_X/Y` shifting it by the
/// species' `MonCoords` (`battle_bg::*_pic_origin_doubles`).
#[test]
fn the_four_battlers_stand_on_the_doubles_anchors() {
    let d = dex();
    let c = chart();
    let mut b = session(13);
    at_menu(&mut b);
    // The pictures only wear their own colours once their emergence and
    // the materialise blend are through: the player's *right* mon is the
    // last one there (its release waits RELEASE2_DELAY = 25 frames).
    // …and the materialise blend itself runs `SEND_OUT_MATERIALIZE_LEN`
    // frames from there, so the threshold rides the shared constants (a
    // clock shift must not silently move it — M917).
    let settled = crate::battle::SEND_OUT_MATERIALIZE
        + crate::battle::SEND_OUT_MATERIALIZE_LEN
        + RELEASE2_DELAY;
    let done = |t: Option<u32>| t.is_none_or(|t| t >= settled);
    let mut guard = 0;
    while !(done(b.sendout[0]) && done(b.sendout[1])) && guard < 400 {
        b.update_ui(&d, &c, &InputState::new());
        guard += 1;
    }
    assert!(done(b.sendout[0]) && done(b.sendout[1]), "the send-out finished");
    let fb = frame(&b);
    let icons = b.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
    // (foe?, right slot?, the side's own index, the healthbox slot)
    let cases = [
        (false, false, 0usize, 0usize),
        (true, false, 0usize, 1usize),
        (false, true, 1usize, 2usize),
        (true, true, 1usize, 3usize),
    ];
    for (is_foe, right, idx, box_slot) in cases {
        let battler = if is_foe { &b.enemy[idx] } else { &b.player[idx] };
        let species = battler.mon.species.as_str();
        let (ox, oy) = if is_foe {
            firered_data::battle_bg::enemy_pic_origin_doubles(species, right)
        } else {
            firered_data::battle_bg::player_pic_origin_doubles(species, right)
        };
        let anchor = if is_foe {
            if right {
                firered_data::battle_bg::OPPONENT_RIGHT_CENTER_DOUBLES
            } else {
                firered_data::battle_bg::OPPONENT_LEFT_CENTER_DOUBLES
            }
        } else if right {
            firered_data::battle_bg::PLAYER_RIGHT_CENTER_DOUBLES
        } else {
            firered_data::battle_bg::PLAYER_LEFT_CENTER_DOUBLES
        };
        assert_eq!(
            anchor,
            [(32, 80), (200, 40), (90, 88), (152, 32)][box_slot],
            "{species}: sBattlerCoords' doubles slot {box_slot}"
        );
        let art = if is_foe {
            icons.front_for(species, battler.mon.personality)
        } else {
            icons.back_for(species, battler.mon.personality).map(std::borrow::Cow::Borrowed)
        }
        .unwrap_or_else(|| panic!("{species} art"));
        // How many of the art's own opaque pixels the frame reproduces at
        // the anchor — and at a 24 px off one, where the canvas' art
        // cannot be.
        let hits = |dx: i32, dy: i32| {
            let mut n = 0;
            for y in 0..64i32 {
                for x in 0..64i32 {
                    let i = ((y * 64 + x) as usize) * 4;
                    if art[i + 3] == 0 {
                        continue;
                    }
                    let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
                    if px(&fb, ox + dx + x, oy + dy + y) == c {
                        n += 1;
                    }
                }
            }
            n
        };
        assert!(
            ox >= 0 && oy >= 0 && ox + 63 < SCREEN_W && oy + 63 < SCREEN_H,
            "{species}: the anchor ({ox}, {oy}) keeps the 64x64 canvas on screen"
        );
        // The control: the same probe 24 px off, aimed inwards so the
        // 64x64 canvas stays on the screen.
        let off = if ox + 24 + 63 < SCREEN_W { 24 } else { -24 };
        // The player's own sprites carry the ROM's `y2 = 0` lift when no
        // menu bounces them (see `tests540`), so the probe accepts the
        // anchor and the pixel above it and takes the better count.
        let here = hits(0, 0).max(hits(0, -1));
        let shifted = hits(off, 8);
        assert!(
            here > 500,
            "{species}'s picture is at its doubles anchor ({here} px; sendout={:?})",
            b.sendout
        );
        assert!(
            here > shifted * 4,
            "{species} is anchored, not drifting ({here} against {shifted} at +24/+8)"
        );
        let _ = &d;
        let _ = &c;
    }
}

/// Both sides put a tray up at battle start (`CreatePartyStatusSummarySprites`,
/// battle_interface.c:1080-1189): the player's bar sprite at (232,96) with
/// its six 8x8 balls at (160 + 10*i, 92), the foe's mirrored bar at (8,40)
/// with its balls at (30 + 10*(5 - i), 36). Each side's tray leaves with
/// its own throw (`hidepartystatussummary`).
#[test]
fn both_sides_draw_a_six_ball_party_tray() {
    let d = dex();
    let c = chart();
    let mut b = session(5);
    // A control board with the tray taken off: whatever the terrain, the
    // mons and the boxes put in those rects, the tray is the difference.
    let mut bare = session(5);
    bare.party_tray = None;
    let mut step = |b: &mut DoubleBattle, bare: &mut DoubleBattle, n: u32| {
        for _ in 0..n {
            b.update_ui(&d, &c, &InputState::new());
            bare.update_ui(&d, &c, &InputState::new());
            bare.party_tray = None;
        }
    };
    // The intro's first page holds INTRO_PAGE_FRAMES; the player's own row
    // is complete by then (its last ball starts at 45 and settles nine
    // frames later). The foe's runs the mirror-image stagger, so its
    // leftmost ball is still in flight here.
    step(&mut b, &mut bare, 58);
    assert!(b.party_tray.is_some(), "the tray is still up on page 0");
    let balls = (
        b.party_tray.as_ref().unwrap().player.clone(),
        b.party_tray.as_ref().unwrap().enemy.clone(),
    );
    let row = |fb: &FrameBuffer, tray: &[crate::battle::TrayBall], y: i32, foe: bool| {
        (0..6usize)
            .map(|slot| {
                let x = if foe { 30 + 10 * (5 - slot) as i32 } else { 160 + 10 * slot as i32 };
                tile_pixels(fb, "ball_party_summary", tray[slot].tile(), (x - 4, y - 4, x + 4, y + 4))
            })
            .collect::<Vec<_>>()
    };
    let fb = frame(&b);
    let fb_bare = frame(&bare);
    let drawn = row(&fb, &balls.0, 92, false);
    let control = row(&fb_bare, &balls.0, 92, false);
    for slot in 0..6usize {
        assert!(
            drawn[slot] >= 6 && drawn[slot] > control[slot],
            "the player's ball {slot} is on the tray: {} px against {} without it",
            drawn[slot],
            control[slot]
        );
    }
    // The player's throw (the intro's second page) starts the player's
    // fade; the foe's tray stays up and its own last ball lands at 61.
    step(&mut b, &mut bare, 12);
    assert!(b.sendout[0].is_some(), "the player's throw has started");
    assert!(b.party_tray.as_ref().unwrap().alpha(0) < 1.0, "its tray is fading");
    assert_eq!(b.party_tray.as_ref().unwrap().alpha(1), 1.0, "the foe's is still up");
    let fb = frame(&b);
    let fb_bare = frame(&bare);
    let drawn = row(&fb, &balls.1, 36, true);
    let control = row(&fb_bare, &balls.1, 36, true);
    for slot in 0..6usize {
        assert!(
            drawn[slot] >= 6 && drawn[slot] > control[slot],
            "the foe's ball {slot} is on its tray: {} px against {} without it",
            drawn[slot],
            control[slot]
        );
    }
    // Both sides' fades run out; the tray is dropped from the board.
    let mut guard = 0;
    while b.party_tray.is_some() && guard < 400 {
        step(&mut b, &mut bare, 1);
        guard += 1;
    }
    assert!(b.party_tray.is_none(), "the tray is gone after both fades");
    let fb = frame(&b);
    let fb_bare = frame(&bare);
    for (y, tray, foe) in [(92, &balls.0, false), (36, &balls.1, true)] {
        assert_eq!(
            row(&fb, tray, y, foe),
            row(&fb_bare, tray, y, foe),
            "the tray leaves nothing behind"
        );
    }
}

/// The trays keep physical party order, even when an inactive slot precedes
/// the second active. An empty
/// slot past the party's end is the ROM's HP_EMPTY_SLOT ball
/// (`CreatePartyStatusSummarySprites` reads all six HpAndStatus entries,
/// battle_interface.c:1093-1096/1180-1189).
#[test]
fn the_trays_keep_physical_order_when_a_fainted_member_is_skipped() {
    let d = dex();
    let mut hurt = strong("SQUIRTLE", &["TACKLE"], 90);
    hurt.hp = 0;
    let b = DoubleBattle::new_trainer(
        &d,
        &[
            strong("CHARMANDER", &["SCRATCH"], 200),
            hurt,
            strong("RATTATA", &["TACKLE"], 100),
        ],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
            strong("PIKACHU", &["THUNDER_SHOCK"], 30),
        ],
        9,
    );
    assert_eq!(b.slot_party_index, [0, 2]);
    let tray = b.party_tray.as_ref().expect("the tray is up");
    assert_eq!(tray.player.len(), 6);
    assert_eq!(tray.player[0], crate::battle::TrayBall::Plain);
    assert_eq!(tray.player[1], crate::battle::TrayBall::Fainted);
    assert_eq!(tray.player[2], crate::battle::TrayBall::Plain);
    assert!(tray.player[3..].iter().all(|ball| *ball == crate::battle::TrayBall::Empty),
        "the party ends at three");
    assert_eq!(tray.enemy[0], crate::battle::TrayBall::Plain);
    assert_eq!(tray.enemy[2], crate::battle::TrayBall::Plain, "the third foe is on the tray");
    assert_eq!(tray.enemy[3], crate::battle::TrayBall::Empty);
}
