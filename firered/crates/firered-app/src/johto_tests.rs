//! Exercise the real overworld input/warp/interaction paths of the map trial.
use super::*;

fn idle(game: &mut FireRedGame, frames: usize) {
    for _ in 0..frames {
        game.update(&InputState::new());
    }
}

fn wait_for(game: &mut FireRedGame, label: &str, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2000 {
        if ready(game) {
            return;
        }
        idle(game, 1);
    }
    panic!("{label}: {}", game.script_trace_snapshot());
}

fn hold(game: &mut FireRedGame, button: GbButton, frames: usize) {
    let mut input = InputState::new();
    input.press(button);
    for _ in 0..frames {
        game.update(&input);
        input.begin_frame();
    }
}

fn act(game: &mut FireRedGame) {
    hold(game, GbButton::A, 1);
    idle(game, 1);
}

fn enter(game: &mut FireRedGame, map: &str, x: i32, y: i32) {
    game.enter_map(map, x, y);
    idle(game, 80); // Wait for the real map loader's fade-in before input.
}

fn walk_through_door(game: &mut FireRedGame, button: GbButton, destination: &str) {
    let mut input = InputState::new();
    input.press(button);
    for _ in 0..240 {
        game.update(&input);
        input.begin_frame();
        if game.map.name() == destination {
            break;
        }
    }
    idle(game, 80);
    assert_eq!(game.map.name(), destination);
}

fn assert_player_visible(game: &mut FireRedGame, head_only: bool) {
    let config = dotzuki_engine::render_config::RenderConfig::new(240, 160);
    let cam_x = game.camera.position.x.round() as i32;
    let cam_y = game.camera.position.y.round() as i32;
    let mut portrait = FrameBuffer::new(config, Rgba::TRANSPARENT);
    game.draw_player(&mut portrait, cam_x, cam_y);
    let mut scene = FrameBuffer::new(config, Rgba::BLACK);
    game.draw(&mut scene);
    let head_bottom = game.actor.tile().1 * 16 - cam_y;
    for (i, (expected, actual)) in portrait
        .data
        .chunks_exact(4)
        .zip(scene.data.chunks_exact(4))
        .enumerate()
    {
        if expected[3] != 0 && (!head_only || (i / 240) < head_bottom as usize) {
            assert_eq!(
                actual,
                expected,
                "{}: player {:?} facing {:?} was overpainted at {},{}",
                game.map.name(),
                game.actor.tile(),
                game.actor.facing(),
                i % 240,
                i / 240
            );
        }
    }
}

#[test]
fn johto_building_fronts_do_not_erase_the_player_sprite() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    for (map, x, y, width, height) in [
        ("Johto_NewBarkTown", 3, 0, 6, 4),
        ("Johto_NewBarkTown", 11, 2, 4, 4),
        ("Johto_NewBarkTown", 2, 9, 4, 3),
        ("Johto_NewBarkTown", 10, 11, 4, 3),
        ("Johto_CherrygroveCity", 12, 2, 5, 4),
        ("Johto_CherrygroveCity", 21, 2, 4, 4),
        ("Johto_CherrygroveCity", 11, 9, 4, 3),
        ("Johto_CherrygroveCity", 20, 9, 4, 3),
        ("Johto_CherrygroveCity", 29, 9, 4, 3),
        ("Johto_Route30", 6, 37, 4, 3),
        ("Johto_Route30", 14, 3, 4, 3),
        ("Johto_VioletCity", 8, 14, 4, 4),
        ("Johto_VioletCity", 16, 14, 6, 4),
        ("Johto_VioletCity", 29, 14, 5, 4),
        ("Johto_VioletCity", 2, 13, 4, 3),
        ("Johto_VioletCity", 29, 22, 5, 4),
        ("Johto_VioletCity", 20, 27, 4, 3),
        ("Johto_VioletCity", 20, 0, 7, 11),
        ("Johto_AzaleaTown", 13, 6, 5, 4),
        ("Johto_AzaleaTown", 20, 11, 4, 3),
        ("Johto_AzaleaTown", 20, 2, 4, 4),
        ("Johto_AzaleaTown", 7, 2, 4, 4),
        ("Johto_AzaleaTown", 8, 12, 6, 4),
        ("Johto_AzaleaTown", 2, 8, 4, 3),
        ("Johto_AzaleaTown", 30, 6, 3, 3),
    ] {
        for px in x..x + width {
            enter(&mut game, map, px, y + height);
            if game.map.is_blocked(px, y + height) {
                continue;
            }
            for facing in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                game.actor.place(px, y + height, facing);
                assert_player_visible(&mut game, false);
            }
        }
    }
}

#[test]
fn johto_sign_fronts_do_not_erase_heads_or_allow_walking_through_the_board() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    let mut checked = 0;
    for name in [
        "Johto_NewBarkTown",
        "Johto_Route29",
        "Johto_CherrygroveCity",
        "Johto_Route30",
        "Johto_Route31",
        "Johto_VioletCity",
        "Johto_AzaleaTown",
    ] {
        let map = GameMap::load(name).unwrap();
        for sign in MapEvents::parse(map.events_json()).unwrap().bg_events {
            if sign.script != "Johto_Sign" {
                continue;
            }
            enter(&mut game, name, sign.x, sign.y + 1);
            for facing in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                game.actor.place(sign.x, sign.y + 1, facing);
                assert_player_visible(&mut game, false);
            }
            game.actor.set_facing(Direction::Up);
            hold(&mut game, GbButton::Up, 16);
            idle(&mut game, 24);
            assert_eq!(game.actor.tile(), (sign.x, sign.y + 1));
            assert!(game.map.is_blocked(sign.x, sign.y));
            act(&mut game);
            assert!(
                game.dialogue.is_some(),
                "{name}: sign interaction stopped working"
            );
            game.dialogue = None;
            checked += 1;
        }
    }
    assert_eq!(checked, 26);
}

#[test]
fn johto_southeast_crown_path_ends_at_the_aligned_boundary_forest() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    enter(&mut game, "Johto_NewBarkTown", 18, 13);
    game.actor.set_facing(Direction::Right);
    hold(&mut game, GbButton::Right, 16);
    idle(&mut game, 24);
    assert_eq!(
        game.actor.tile(),
        (19, 13),
        "town crown margin must stay walkable"
    );
    hold(&mut game, GbButton::Right, 32);
    idle(&mut game, 24);
    assert_eq!(
        game.actor.tile(),
        (19, 13),
        "walked out of the town into the boundary forest"
    );
    assert!(game.map.is_blocked(19, 14));
    assert!(game.map.is_blocked(20, 13));
    assert_ne!(
        GameMap::block_metatile_id(game.map.block_at(20, 13)),
        14,
        "closed forest must not reuse the walkable crown's lawn gap"
    );
    // The dense forest's front can meet a head extending above the map.
    // Keep that head in front of its trunks, just like the original tree.
    for (name, x) in [
        ("Johto_NewBarkTown", 10),
        ("Johto_Route29", 30),
        ("Johto_CherrygroveCity", 30),
    ] {
        enter(&mut game, name, x, 0);
        for facing in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            game.actor.place(x, 0, facing);
            assert_player_visible(&mut game, true);
        }
    }
    // Pallet-style forest roots meet the lawn just below the north belt.
    enter(&mut game, "Johto_Route29", 30, 2);
    for facing in [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ] {
        game.actor.place(30, 2, facing);
        assert_player_visible(&mut game, false);
    }
}

#[test]
fn johto_tall_grass_keeps_heads_visible_inside_and_below_the_patch() {
    let mut game = FireRedGame::new("Johto_Route29").unwrap();
    for (x, y) in [
        (10, 6),
        (10, 7),
        (35, 6),
        (35, 7),
        (10, 13),
        (10, 14),
        (40, 13),
        (40, 14),
    ] {
        enter(&mut game, "Johto_Route29", x, y);
        for facing in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            game.actor.place(x, y, facing);
            assert_player_visible(&mut game, true);
        }
    }
    let grass = game.map.metatile(10).unwrap();
    assert_eq!((grass.behavior, grass.encounter), (2, 1));
    assert!(!game.map.is_blocked(10, 6));
}

#[test]
fn johto_flower_beds_can_be_walked_on() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    for (map, x, y) in [
        ("Johto_NewBarkTown", 3, 13),
        ("Johto_NewBarkTown", 2, 13),
        ("Johto_CherrygroveCity", 10, 6),
        ("Johto_CherrygroveCity", 17, 11),
        ("Johto_CherrygroveCity", 25, 7),
        ("Johto_CherrygroveCity", 33, 11),
    ] {
        enter(&mut game, map, x + 1, y);
        game.actor.set_facing(Direction::Left);
        hold(&mut game, GbButton::Left, 16);
        idle(&mut game, 24);
        assert_eq!(
            game.actor.tile(),
            (x, y),
            "{map}: flower at {x},{y} blocks walking"
        );
    }
}

fn door_cycle(game: &mut FireRedGame, button: GbButton, exit: bool) {
    let mut input = InputState::new();
    input.press(button);
    let mut started = false;
    let mut open = Vec::new();
    let mut close = Vec::new();
    let mut images = Vec::new();
    for _ in 0..240 {
        game.update(&input);
        input.begin_frame();
        let Some(w) = &game.warp_anim else {
            if started {
                break;
            }
            continue;
        };
        if exit && !matches!(w.kind, WarpKind::DoorExit) {
            continue;
        }
        assert!(matches!(
            (&w.kind, exit),
            (WarpKind::Door, false) | (WarpKind::DoorExit, true)
        ));
        started = true;
        let img = door_anim_frame(Some(w)).map(|(_, _, i)| i);
        let stage = w.stage;
        let door = w.door;
        let open_stage = if exit { 1 } else { 0 };
        let close_stage = if exit { 3 } else { 2 };
        if stage == open_stage {
            open.push(img);
            if img.is_some() && images.len() == img.unwrap() {
                // Compare the real rendered upper half of the door, clear
                // of the player's head, rather than just the frame index.
                let mut fb = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::BLACK,
                );
                game.draw(&mut fb);
                let dx = door.0 * 16 - game.camera.position.x.round() as i32;
                let dy = (door.1 - 1) * 16 - game.camera.position.y.round() as i32;
                let mut pixels = Vec::new();
                for y in dy..dy + 16 {
                    for x in dx..dx + 16 {
                        let i = (y as usize * 240 + x as usize) * 4;
                        pixels.extend_from_slice(&fb.data[i..i + 4]);
                    }
                }
                images.push(pixels);
            }
        } else if stage == close_stage {
            close.push(img);
        }
    }
    assert!(started, "no door animation started");
    assert!(game.warp_anim.is_none(), "door animation did not finish");
    assert_eq!(
        open,
        [
            vec![None; 4],
            vec![Some(0); 4],
            vec![Some(1); 4],
            vec![Some(2); 4]
        ]
        .concat()
    );
    assert_eq!(
        close,
        [
            vec![Some(2); 4],
            vec![Some(1); 4],
            vec![Some(0); 4],
            vec![None; 4]
        ]
        .concat()
    );
    assert_eq!(images.len(), 3);
    assert!(
        images.windows(2).all(|pair| pair[0] != pair[1]),
        "rendered door stays static"
    );
    idle(game, 16);
}

#[test]
fn johto_every_door_renders_open_walk_and_close_on_entry_and_exit() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    for town in [
        "Johto_NewBarkTown",
        "Johto_CherrygroveCity",
        "Johto_Route30",
        "Johto_VioletCity",
        "Johto_AzaleaTown",
    ] {
        let map = GameMap::load(town).unwrap();
        for warp in MapEvents::parse(map.events_json()).unwrap().warps {
            if map.behavior_at(warp.x, warp.y) != 0x69 {
                continue;
            }
            enter(&mut game, town, warp.x, warp.y + 1);
            game.actor.set_facing(Direction::Up);
            door_cycle(&mut game, GbButton::Up, false);
            assert_eq!(game.map.name(), warp.dest_map_name.as_ref().unwrap());
            door_cycle(&mut game, GbButton::Down, true);
            assert_eq!(game.map.name(), town);
            assert_eq!(game.actor.tile(), (warp.x, warp.y + 1));
            assert_player_visible(&mut game, false);
        }
    }
}

#[test]
fn johto_neighbor_house_has_a_walkable_margin_on_its_left() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    enter(&mut game, "Johto_NewBarkTown", 2, 12);
    hold(&mut game, GbButton::Left, 16);
    idle(&mut game, 24);
    assert_eq!(
        game.actor.tile(),
        (1, 12),
        "empty crown margin blocks a left step"
    );
    assert!(!game.map.is_blocked(1, 12));
    assert!(
        game.map.is_blocked(1, 14),
        "the tree body still blocks movement"
    );
    let crown = game
        .map
        .metatile(GameMap::block_metatile_id(game.map.block_at(1, 13)))
        .unwrap();
    assert_eq!(
        crown.layer,
        LayerType::Normal,
        "canopy must still draw over walkers behind it"
    );
    hold(&mut game, GbButton::Down, 16);
    idle(&mut game, 24);
    assert_eq!(
        game.actor.tile(),
        (1, 13),
        "player cannot walk behind the canopy"
    );
    hold(&mut game, GbButton::Down, 16);
    idle(&mut game, 24);
    assert_eq!(
        game.actor.tile(),
        (1, 13),
        "player walked into the tree body"
    );
}

#[test]
fn johto_connections_and_every_front_door_work_in_the_overworld() {
    let mut game = FireRedGame::new("Johto_NewBarkTown").unwrap();
    enter(&mut game, "Johto_NewBarkTown", 0, 9);
    hold(&mut game, GbButton::Left, 36);
    assert_eq!(game.map.name(), "Johto_Route29");
    enter(&mut game, "Johto_Route29", 0, 9);
    hold(&mut game, GbButton::Left, 36);
    assert_eq!(game.map.name(), "Johto_CherrygroveCity");
    enter(&mut game, "Johto_CherrygroveCity", 39, 9);
    hold(&mut game, GbButton::Right, 36);
    assert_eq!(game.map.name(), "Johto_Route29");
    for town in [
        "Johto_NewBarkTown",
        "Johto_CherrygroveCity",
        "Johto_Route30",
        "Johto_VioletCity",
        "Johto_AzaleaTown",
    ] {
        let map = GameMap::load(town).unwrap();
        let events = MapEvents::parse(map.events_json()).unwrap();
        for warp in events.warps {
            if map.behavior_at(warp.x, warp.y) != 0x69 {
                continue;
            }
            enter(&mut game, town, warp.x, warp.y + 1);
            let dest = warp.dest_map_name.unwrap();
            walk_through_door(&mut game, GbButton::Up, &dest);
            walk_through_door(&mut game, GbButton::Down, town);
        }
    }
}

#[test]
fn johto_center_shop_berry_and_ledge_use_real_interactions() {
    let mut game = crate::johto::JohtoDemo::new().unwrap().game;
    enter(&mut game, "Johto_Cherrygrove_PokemonCenter_1F", 7, 4);
    game.actor.place(7, 4, Direction::Up);
    assert!(game.party[0].hp < game.party[0].max_hp);
    act(&mut game);
    let mut healing_animation = false;
    for _ in 0..200 {
        healing_animation |= game.poke_heal.is_some();
        act(&mut game);
        idle(&mut game, 8);
        if game.party[0].hp == game.party[0].max_hp
            && game.script_run.is_none()
            && game.dialogue.is_none()
        {
            break;
        }
    }
    assert!(healing_animation, "nurse runs the shared healing scene");
    assert_eq!(game.party[0].hp, game.party[0].max_hp);
    enter(&mut game, "Johto_Cherrygrove_Mart", 3, 3);
    game.actor.place(3, 3, Direction::Left);
    act(&mut game);
    assert!(game.shop.is_some(), "clerk opens the real shop");
    let money = game.money;
    let balls = game.bag.count("POKE_BALL");
    act(&mut game); // BUY, followed by its actual loader and fade.
    wait_for(&mut game, "BUY list", |g| g.shop.as_ref().is_some_and(|s| s.buy_ready()));
    let shop = game.shop.as_ref().unwrap();
    assert_eq!(shop.debug_stock()[shop.debug_cursor()], "POKE_BALL");
    act(&mut game);
    wait_for(&mut game, "quantity message", |g| g.shop.as_ref().unwrap().buy_text.is_none());
    assert_eq!(game.shop.as_ref().unwrap().debug_prompt().unwrap().1, 1);
    act(&mut game);
    wait_for(&mut game, "purchase confirmation", |g| g.shop.as_ref().unwrap().buy_text.is_none());
    act(&mut game); // YES adds the item; the receipt callback charges later.
    assert_eq!(game.bag.count("POKE_BALL"), balls + 1);
    assert_eq!(game.money, money);
    wait_for(&mut game, "receipt and charge", |g| g.shop.as_ref().unwrap().await_ack);
    assert_eq!(game.money, money - 200);
    assert_eq!(game.bag.count("POKE_BALL"), balls + 1);
    act(&mut game);
    hold(&mut game, GbButton::B, 1);
    idle(&mut game, 1);
    wait_for(&mut game, "shop return inquiry", |g| {
        g.shop.as_ref().is_some_and(|s| s.phase == shop_menu::ShopPhase::Entry)
    });
    hold(&mut game, GbButton::B, 1);
    idle(&mut game, 1);
    wait_for(&mut game, "leave shop", |g| g.shop.is_none() && g.exploration_menu_available());
    enter(&mut game, "Johto_Route29", 25, 7);
    game.actor.place(25, 7, Direction::Up);
    act(&mut game);
    assert_eq!(game.bag.count("ORAN_BERRY"), 1);
    for _ in 0..300 {
        if !game.debug_dialogue_open() { break; }
        act(&mut game);
        idle(&mut game, 8);
    }
    assert!(!game.debug_dialogue_open());
    act(&mut game);
    assert_eq!(
        game.bag.count("ORAN_BERRY"),
        1,
        "tree cannot be farmed by repeated A"
    );
    for _ in 0..300 {
        if !game.debug_dialogue_open() { break; }
        act(&mut game);
        idle(&mut game, 8);
    }
    assert!(!game.debug_dialogue_open());
    enter(&mut game, "Johto_Route29", 10, 9);
    game.actor.place(10, 9, Direction::Down);
    hold(&mut game, GbButton::Down, 40);
    assert!(
        game.actor.tile().1 >= 11,
        "jump clears the blocked ledge row"
    );
    let before = crate::storage::read_save();
    game.save_write();
    assert_eq!(
        crate::storage::read_save(),
        before,
        "trial cannot write the FireRed slot"
    );
    assert!(game.save_dialog.is_none());
}

#[test]
fn johto_player_house_stairs_round_trip() {
    let mut game = FireRedGame::new("Johto_PlayersHouse_1F").unwrap();
    enter(&mut game, "Johto_PlayersHouse_1F", 9, 2);
    walk_through_door(&mut game, GbButton::Right, "Johto_PlayersHouse_2F");
    hold(&mut game, GbButton::Right, 20);
    idle(&mut game, 80);
    walk_through_door(&mut game, GbButton::Left, "Johto_PlayersHouse_1F");
}

#[test]
fn johto_northern_connections_work_in_both_directions_with_offsets() {
    let mut game = FireRedGame::new("Johto_CherrygroveCity").unwrap();
    for (from, x, y, direction, dest, axis, expected) in [
        (
            "Johto_CherrygroveCity",
            19,
            0,
            GbButton::Up,
            "Johto_Route30",
            0,
            9,
        ),
        (
            "Johto_Route30",
            9,
            53,
            GbButton::Down,
            "Johto_CherrygroveCity",
            0,
            19,
        ),
        ("Johto_Route30", 6, 0, GbButton::Up, "Johto_Route31", 0, 26),
        (
            "Johto_Route31",
            26,
            17,
            GbButton::Down,
            "Johto_Route30",
            0,
            6,
        ),
        (
            "Johto_Route31",
            0,
            7,
            GbButton::Left,
            "Johto_VioletCity",
            1,
            25,
        ),
        (
            "Johto_VioletCity",
            39,
            25,
            GbButton::Right,
            "Johto_Route31",
            1,
            7,
        ),
    ] {
        enter(&mut game, from, x, y);
        hold(&mut game, direction, 36);
        assert_eq!(game.map.name(), dest, "connection from {from}");
        let tile = game.actor.tile();
        assert_eq!(
            if axis == 0 { tile.0 } else { tile.1 },
            expected,
            "offset from {from}"
        );
        assert!(!game.map.is_blocked(tile.0, tile.1));
    }
}

// Walk the actual controls along a collision-aware route. Other stair tiles are
// excluded so the test cannot silently take a shortcut through another floor.
fn walk_map_path(game: &mut FireRedGame, goal: (i32, i32), destination: Option<&str>) {
    use std::collections::{HashMap, VecDeque};
    let events = MapEvents::parse(game.map.events_json()).unwrap();
    let start = game.actor.tile();
    let mut queue = VecDeque::from([start]);
    let mut prev = HashMap::from([(start, (start, GbButton::Up))]);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == goal {
            break;
        }
        for (nx, ny, key) in [
            (x - 1, y, GbButton::Left),
            (x + 1, y, GbButton::Right),
            (x, y - 1, GbButton::Up),
            (x, y + 1, GbButton::Down),
        ] {
            if nx < 0
                || ny < 0
                || nx >= game.map.map_width() as i32
                || ny >= game.map.map_height() as i32
                || game.map.is_blocked(nx, ny)
                || events.objects.iter().any(|n| (n.x, n.y) == (nx, ny))
                || ((nx, ny) != goal && events.warps.iter().any(|w| (w.x, w.y) == (nx, ny)))
                || prev.contains_key(&(nx, ny))
            {
                continue;
            }
            prev.insert((nx, ny), ((x, y), key));
            queue.push_back((nx, ny));
        }
    }
    assert!(
        prev.contains_key(&goal),
        "{}: no walking route from {start:?} to {goal:?}",
        game.map.name()
    );
    let mut steps = Vec::new();
    let mut tile = goal;
    while tile != start {
        let (from, key) = prev[&tile];
        steps.push((tile, key));
        tile = from;
    }
    steps.reverse();
    for (tile, key) in steps {
        if tile == goal && destination.is_some() {
            walk_through_door(game, key, destination.unwrap());
        } else {
            hold(game, key, 16);
            idle(game, 24);
            assert_eq!(
                game.actor.tile(),
                tile,
                "{}: walk step failed",
                game.map.name()
            );
        }
    }
}

#[test]
fn johto_sprout_tower_ladders_round_trip_and_elder_can_be_read() {
    let mut game = FireRedGame::new("Johto_VioletCity").unwrap();
    enter(&mut game, "Johto_VioletCity", 23, 11);
    walk_through_door(&mut game, GbButton::Up, "Johto_SproutTower_1F");
    // Crystal's climb returns through 1F's northern corridor before it reaches
    // 2F's southern landing. The old three interchangeable rooms lost this route.
    for (goal, dest) in [
        ((6, 4), "Johto_SproutTower_2F"),
        ((17, 3), "Johto_SproutTower_1F"),
        ((2, 6), "Johto_SproutTower_2F"),
        ((10, 14), "Johto_SproutTower_3F"),
    ] {
        walk_map_path(&mut game, goal, Some(dest));
        assert_eq!(
            game.actor.tile(),
            goal,
            "stair must arrive at its matching landing"
        );
    }
    walk_map_path(&mut game, (10, 3), None);
    game.actor.set_facing(Direction::Up);
    act(&mut game);
    assert!(
        game.dialogue.is_some(),
        "elder cannot be reached through the central aisle"
    );
    game.dialogue = None;
    for (goal, dest) in [
        ((10, 14), "Johto_SproutTower_2F"),
        ((2, 6), "Johto_SproutTower_1F"),
        ((17, 3), "Johto_SproutTower_2F"),
        ((6, 4), "Johto_SproutTower_1F"),
        ((9, 15), "Johto_VioletCity"),
    ] {
        walk_map_path(&mut game, goal, Some(dest));
    }
    assert_eq!(game.actor.tile(), (23, 11));
}

#[test]
fn johto_violet_gym_training_walkway_reaches_falkner_and_returns() {
    let mut game = FireRedGame::new("Johto_VioletCity").unwrap();
    enter(&mut game, "Johto_VioletCity", 18, 18);
    walk_through_door(&mut game, GbButton::Up, "Johto_VioletGym");
    walk_map_path(&mut game, (5, 2), None);
    game.actor.place(5, 2, Direction::Up);
    act(&mut game);
    assert!(
        game.dialogue.is_some(),
        "Falkner can be read from the platform"
    );
    game.dialogue = None;
    game.script_run = None;
    walk_map_path(&mut game, (4, 14), None);
    walk_through_door(&mut game, GbButton::Down, "Johto_VioletCity");
    assert_eq!(game.actor.tile(), (18, 18));
}

#[test]
fn johto_azalea_well_gym_and_workshop_can_be_explored_and_left() {
    let mut game = FireRedGame::new("Johto_AzaleaTown").unwrap();
    enter(&mut game, "Johto_AzaleaTown", 19, 10);
    walk_map_path(&mut game, (31, 7), Some("Johto_Azalea_SlowpokeWell_B1F"));
    assert_eq!(game.actor.tile(), (17, 15));
    walk_map_path(&mut game, (7, 5), None);
    game.actor.set_facing(Direction::Up);
    act(&mut game);
    assert!(game.dialogue.is_some(), "well SLOWPOKE cannot be reached");
    game.dialogue = None;
    walk_map_path(&mut game, (17, 15), Some("Johto_AzaleaTown"));
    // Step off the well's landing, then walk across town to the GYM.
    walk_map_path(&mut game, (10, 16), None);
    walk_through_door(&mut game, GbButton::Up, "Johto_Azalea_Gym");
    walk_map_path(&mut game, (5, 8), None);
    game.actor.set_facing(Direction::Up);
    act(&mut game);
    assert!(
        game.dialogue.is_some(),
        "BUGSY cannot be reached through the tree ring"
    );
    game.dialogue = None;
    walk_map_path(&mut game, (4, 14), None);
    walk_through_door(&mut game, GbButton::Down, "Johto_AzaleaTown");
    walk_map_path(&mut game, (9, 6), None);
    walk_through_door(&mut game, GbButton::Up, "Johto_Azalea_KurtsHouse");
    walk_map_path(&mut game, (14, 4), None);
    game.actor.set_facing(Direction::Up);
    act(&mut game);
    assert!(game.dialogue.is_some(), "KURT's workshop is not accessible");
    game.dialogue = None;
    walk_map_path(&mut game, (3, 6), None);
    walk_through_door(&mut game, GbButton::Down, "Johto_AzaleaTown");
}

#[test]
fn johto_tower_statues_can_be_read_without_hiding_or_trapping_players() {
    let mut game = FireRedGame::new("Johto_SproutTower_1F").unwrap();
    let mut checked = 0;
    for floor in 1..=3 {
        let name = format!("Johto_SproutTower_{floor}F");
        let map = GameMap::load(&name).unwrap();
        let events = MapEvents::parse(map.events_json()).unwrap();
        for statue in events
            .bg_events
            .iter()
            .filter(|e| e.script == "Johto_Statue")
        {
            // Southern statues sit on the map's last row in Crystal; inspect
            // those from the side, while the northern pair is approached below.
            let (x, y, facing, key) = if statue.y == 15 {
                (statue.x - 1, statue.y, Direction::Right, GbButton::Right)
            } else {
                (statue.x, statue.y + 1, Direction::Up, GbButton::Up)
            };
            enter(&mut game, &name, x, y);
            for direction in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                game.actor.place(x, y, direction);
                assert_player_visible(&mut game, false);
            }
            game.actor.set_facing(facing);
            hold(&mut game, key, 16);
            idle(&mut game, 24);
            assert_eq!(game.actor.tile(), (x, y));
            act(&mut game);
            assert!(game.dialogue.is_some(), "{name}: cannot examine the statue");
            game.dialogue = None;
            checked += 1;
        }
    }
    assert_eq!(
        checked, 7,
        "Crystal's three floors have two, one, and four statues"
    );
}

#[test]
fn johto_landmark_walkways_and_column_fronts_keep_players_visible() {
    let mut game = FireRedGame::new("Johto_VioletCity").unwrap();
    for x in [23, 24] {
        enter(&mut game, "Johto_VioletCity", x, 16);
        walk_map_path(&mut game, (x, 11), None);
        assert_eq!(game.map.name(), "Johto_VioletCity");
        assert_eq!(game.actor.tile(), (x, 11));
        walk_map_path(&mut game, (x, 16), None);
        assert_eq!(game.actor.tile(), (x, 16));
    }
    enter(&mut game, "Johto_Route31", 34, 5);
    hold(&mut game, GbButton::Up, 40);
    assert_eq!(
        game.actor.tile(),
        (34, 5),
        "closed cave barrier is passable"
    );
    for floor in 1..=3 {
        let fronts: &[(i32, i32)] = match floor {
            1 => &[(10, 9), (5, 3), (2, 9)],
            2 => &[(9, 9), (10, 9), (5, 14)],
            _ => &[(9, 9), (10, 9), (5, 7)],
        };
        for &(x, y) in fronts {
            enter(&mut game, &format!("Johto_SproutTower_{floor}F"), x, y);
            assert!(!game.map.is_blocked(x, y));
            for direction in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                game.actor.place(x, y, direction);
                assert_player_visible(&mut game, false);
            }
        }
    }
}
