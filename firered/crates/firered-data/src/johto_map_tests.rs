use super::*;
use crate::events::{ConnectDir, MapEvents};
use std::collections::{HashSet, VecDeque};

fn terrain_pixel(map: &GameMap, x: i32, y: i32, px: usize, py: usize) -> Rgba {
    metatile_pixel(map, GameMap::block_metatile_id(map.block_at(x, y)), px, py)
}

fn metatile_pixel(map: &GameMap, id: u16, px: usize, py: usize) -> Rgba {
    let mt = map.metatile(id).unwrap();
    let quadrant = (py / 8) * 2 + px / 8;
    for layer in [4, 0] {
        let entry = TileEntry::decode(mt.entries[layer + quadrant]);
        let tx = if entry.hflip { 7 - px % 8 } else { px % 8 };
        let ty = if entry.vflip { 7 - py % 8 } else { py % 8 };
        let index = map.tile(entry.tile).unwrap()[ty * 8 + tx];
        if index != 0 {
            return map.palette(entry.pal)[index as usize];
        }
    }
    panic!("empty terrain pixel in metatile {id}:{px},{py}");
}

#[test]
fn johto_ledge_faces_join_continuously_and_keep_the_jump_behavior() {
    let map = GameMap::load("Johto_Route29").unwrap();
    for (x, width) in [(8, 12), (31, 18)] {
        for tx in x..x + width {
            let mt = map
                .metatile(GameMap::block_metatile_id(map.block_at(tx, 10)))
                .unwrap();
            assert_eq!(mt.behavior, 0x3B);
            assert!(map.is_blocked(tx, 10));
        }
        for tx in x + 1..x + width - 2 {
            for (mx, px) in [(tx, 15), (tx + 1, 0)] {
                let face = terrain_pixel(&map, mx, 10, px, 9);
                assert!(
                    face.r > face.g && face.g > face.b,
                    "gap in earth face at {mx}:{px}"
                );
            }
        }
    }
}

#[test]
fn johto_wooden_doors_turn_inward_on_a_fixed_right_hinge() {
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
            let id = GameMap::block_metatile_id(map.block_at(warp.x, warp.y));
            let sheet = map.door_anim(id).unwrap();
            assert!(!sheet.sliding, "a wooden hinged door cannot slide");
            let pixel = |frame: usize, x: usize, y: usize| sheet.pixels[(frame * 32 + y) * 16 + x];
            // The handle is on the left of the closed door. Its right hinge
            // stays in the jamb while the free edge retreats into the room.
            for frame in 0..3 {
                for y in 11..29 {
                    assert_ne!(
                        pixel(frame, 14, y),
                        15,
                        "hinge detached at {id}:{frame}:{y}"
                    );
                }
            }
            // The free corner lifts into depth; the bottom edge is diagonal,
            // rather than a full-height rectangle moving / shrinking sideways.
            assert_eq!(pixel(0, 5, 28), 15, "free corner has no inward perspective");
            assert_ne!(pixel(0, 13, 28), 15, "door bottom lost its hinge corner");
            for x in 3..14 {
                assert_eq!(
                    pixel(2, x, 20),
                    15,
                    "fully open leaf still blocks the opening"
                );
            }
        }
    }
}

#[test]
fn johto_doors_resolve_their_own_complete_animation_sheets() {
    let mut ids = HashSet::new();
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
            let id = GameMap::block_metatile_id(map.block_at(warp.x, warp.y));
            assert_eq!(map.behavior_at(warp.x, warp.y), 0x69);
            let sheet = map
                .door_anim(id)
                .expect("generated doorway has no animation");
            assert!(sheet.double);
            assert_eq!(sheet.frame_h, 32);
            assert_eq!(sheet.pixels.len(), 16 * 32 * 3);
            assert!(sheet.pixels.iter().all(|index| *index < 16));
            assert!(sheet.palettes.iter().all(|bank| *bank < 13));
            assert!(sheet
                .pixels
                .chunks_exact(512)
                .collect::<Vec<_>>()
                .windows(2)
                .all(|pair| pair[0] != pair[1]));
            ids.insert(id);
        }
    }
    assert_eq!(
        ids.len(),
        24,
        "each complete two-tile doorway has an identity"
    );
    let pallet = GameMap::load("PalletTown").unwrap();
    assert!(std::ptr::eq(
        pallet.door_anim(0x2A3).unwrap(),
        door_anim(0x2A3).unwrap()
    ));
}

#[test]
fn johto_pond_has_an_east_bank_and_two_closed_corners() {
    let map = GameMap::load("Johto_NewBarkTown").unwrap();
    // This pond ends at the map boundary: water must meet a visible bank
    // before the renderer starts repeating the forest outside the map.
    for y in 7..=11 {
        let land = terrain_pixel(&map, 19, y, 15, 8);
        assert!(land.g > land.b, "missing east bank at 19,{y}");
        assert!(map.is_blocked(19, y));
    }
    for (y, px, py) in [(7, 1, 14), (8, 1, 8), (9, 1, 8), (10, 1, 8), (11, 1, 1)] {
        let water = terrain_pixel(&map, 19, y, px, py);
        assert!(water.b > water.g, "east bank covers the pond at 19,{y}");
    }
}

#[test]
fn johto_roads_blend_into_the_pond_bank_without_a_sign_grass_square() {
    let map = GameMap::load("Johto_NewBarkTown").unwrap();
    let mint = map.palette(0)[13];
    for y in 7..=11 {
        let edge = terrain_pixel(&map, 16, y, 15, 8);
        assert_eq!(
            (edge.r, edge.g, edge.b),
            (mint.r, mint.g, mint.b),
            "road has no pond-bank fringe at 16,{y}"
        );
    }
    let sign = map
        .metatile(GameMap::block_metatile_id(map.block_at(16, 8)))
        .unwrap();
    assert!(
        sign.entries[..4]
            .iter()
            .all(|entry| TileEntry::decode(*entry).pal == 11),
        "a sign on the road must have a road floor"
    );
    let floor = terrain_pixel(&map, 16, 8, 0, 8);
    assert!(
        floor.r > 140 && i16::from(floor.g) - i16::from(floor.r) < 40,
        "the sign's west side leaves a grass square on the road"
    );
    assert!(map.is_blocked(16, 8));
}

#[test]
fn johto_roads_blend_into_flower_beds_and_forest_ground() {
    for files in JOHTO_MAP_ASSETS.iter().filter(|f| f.show_map_name) {
        let map = GameMap::from_files(files);
        let mint = map.palette(0)[13];
        for y in 0..files.height as i32 {
            for x in 0..files.width as i32 {
                if GameMap::block_metatile_id(map.block_at(x, y)) != 4 {
                    continue;
                }
                for (dx, dy, px, py) in [(0, -1, 8, 15), (1, 0, 0, 8), (0, 1, 8, 0), (-1, 0, 15, 8)]
                {
                    let neighbor = map
                        .metatile(GameMap::block_metatile_id(map.block_at(x + dx, y + dy)))
                        .unwrap();
                    if TileEntry::decode(neighbor.entries[4]).pal == 11 {
                        let edge = terrain_pixel(&map, x + dx, y + dy, px, py);
                        assert_eq!(
                            (edge.r, edge.g, edge.b),
                            (mint.r, mint.g, mint.b),
                            "{}: road has no flower-bed fringe at {},{}",
                            files.name,
                            x + dx,
                            y + dy
                        );
                    }
                }
            }
        }
    }
    let map = GameMap::load("Johto_NewBarkTown").unwrap();
    for (x, y, px, py) in [(8, 14, 8, 15), (4, 12, 0, 15)] {
        let edge = terrain_pixel(&map, x, y, px, py);
        let mint = map.palette(0)[13];
        assert_eq!(
            (edge.r, edge.g, edge.b),
            (mint.r, mint.g, mint.b),
            "missing forest / diagonal flower-bed fringe at {x},{y}"
        );
    }
}

fn forest_piece(map: &GameMap, x: i32, y: i32) -> Option<u16> {
    let actual = map
        .metatile(GameMap::block_metatile_id(map.block_at(x, y)))
        .unwrap();
    [14, 15, 20, 21, 22, 23, 28, 29, 30, 31, 36, 37, 38, 39]
        .into_iter()
        .find(|id| map.metatile(*id).unwrap().entries == actual.entries)
}

#[test]
fn johto_forest_pieces_are_complete_across_every_edge_and_corner() {
    for files in JOHTO_MAP_ASSETS.iter().filter(|f| f.show_map_name) {
        let map = GameMap::from_files(files);
        let check = |x, y, expected: &[u16]| {
            let actual = forest_piece(&map, x, y);
            assert!(
                actual.is_some_and(|id| expected.contains(&id)),
                "{}: missing forest continuation at {x},{y}: {actual:?}, expected {expected:?}",
                files.name
            );
        };
        // Scan the whole map and the entire visible surround, not selected
        // repeating cells. A root/crown tile without the next canopy is the
        // clipped row of triangles reported at New Bark's northern edge.
        for y in -8..files.height as i32 + 8 {
            for x in -8..files.width as i32 + 8 {
                let block = map.block_at(x, y);
                let mt = map.metatile(GameMap::block_metatile_id(block)).unwrap();
                for entry in mt.entries {
                    let e = TileEntry::decode(entry);
                    assert!(map.tile(e.tile).is_some());
                    assert!((e.pal as usize) < NUM_PALETTES);
                }
                if x < 0 || y < 0 || x >= files.width as i32 || y >= files.height as i32 {
                    assert!(map.is_blocked(x, y));
                }
                match forest_piece(&map, x, y) {
                    Some(14) => {
                        check(x + 1, y, &[15]);
                        check(x, y + 1, &[28, 30]);
                    }
                    Some(15) => {
                        check(x - 1, y, &[14]);
                        check(x, y + 1, &[29, 31]);
                    }
                    Some(20 | 22) => {
                        check(x + 1, y, &[21, 23]);
                        check(x, y - 1, &[28, 30]);
                        check(x, y + 1, &[28, 30]);
                    }
                    Some(21 | 23) => {
                        check(x - 1, y, &[20, 22]);
                        check(x, y - 1, &[29, 31]);
                        check(x, y + 1, &[29, 31]);
                    }
                    Some(28 | 30) => {
                        check(x + 1, y, &[29, 31]);
                        check(x, y - 1, &[14, 20, 22]);
                        check(x, y + 1, &[20, 22, 36, 38]);
                    }
                    Some(29 | 31) => {
                        check(x - 1, y, &[28, 30]);
                        check(x, y - 1, &[15, 21, 23]);
                        check(x, y + 1, &[21, 23, 37, 39]);
                    }
                    Some(36 | 38) => {
                        check(x + 1, y, &[37, 39]);
                        check(x, y - 1, &[28, 30]);
                    }
                    Some(37 | 39) => {
                        check(x - 1, y, &[36, 38]);
                        check(x, y - 1, &[29, 31]);
                    }
                    _ => {}
                }
            }
        }
    }
    let town = GameMap::load("Johto_NewBarkTown").unwrap();
    for x in 10..16 {
        assert!(
            matches!(forest_piece(&town, x, -1), Some(36 | 37 | 38 | 39)),
            "north forest must end with roots above the clearing"
        );
    }
}

#[test]
fn johto_connected_surroundings_match_on_both_sides_of_each_seam() {
    for files in JOHTO_MAP_ASSETS.iter().filter(|f| f.show_map_name) {
        let map = GameMap::from_files(files);
        for connection in MapEvents::parse(map.events_json()).unwrap().connections {
            let neighbor = GameMap::load(connection.map_name.as_deref().unwrap()).unwrap();
            let horizontal = matches!(connection.direction, ConnectDir::Left | ConnectDir::Right);
            let (length, other_length) = if horizontal {
                (files.height as i32, neighbor.map_height() as i32)
            } else {
                (files.width as i32, neighbor.map_width() as i32)
            };
            for along in (-8).max(connection.offset - 8)
                ..(length + 8).min(connection.offset + other_length + 8)
            {
                for depth in 0..8 {
                    let (x, y, nx, ny) = match connection.direction {
                        ConnectDir::Left => (
                            -1 - depth,
                            along,
                            neighbor.map_width() as i32 - 1 - depth,
                            along - connection.offset,
                        ),
                        ConnectDir::Right => (
                            files.width as i32 + depth,
                            along,
                            depth,
                            along - connection.offset,
                        ),
                        ConnectDir::Up => (
                            along,
                            -1 - depth,
                            along - connection.offset,
                            neighbor.map_height() as i32 - 1 - depth,
                        ),
                        ConnectDir::Down => (
                            along,
                            files.height as i32 + depth,
                            along - connection.offset,
                            depth,
                        ),
                    };
                    assert_eq!(
                        GameMap::block_metatile_id(map.block_at(x, y)),
                        GameMap::block_metatile_id(neighbor.block_at(nx, ny)),
                        "{} -> {}: inconsistent edge art at {x},{y}",
                        files.name,
                        neighbor.name(),
                    );
                }
            }
        }
    }
}

#[test]
fn johto_cherrygrove_sea_and_shores_continue_beyond_the_map() {
    let map = GameMap::load("Johto_CherrygroveCity").unwrap();
    let id = |x, y| GameMap::block_metatile_id(map.block_at(x, y));
    for y in 3..26 {
        for x in -8..0 {
            assert_eq!(id(x, y), 299, "forest interrupts the western sea");
        }
    }
    for y in 18..26 {
        for x in 0..29 {
            assert_eq!(id(x, y), 299, "forest interrupts the southern sea");
        }
        assert_eq!(
            id(29, y),
            id(28, 16),
            "southern shoreline ends at the map rectangle"
        );
    }
    for x in -8..0 {
        assert_eq!(id(x, 2), id(1, 3), "western shoreline is missing");
    }
    for y in 14..18 {
        assert_eq!(id(8, y), 299, "shore strip splits open water");
    }
    // The narrow land strips visibly end at coast turns before the map limit.
    assert!(map.is_blocked(0, 2));
    assert!(map.is_blocked(29, 17));
}

#[test]
fn johto_bridge_steps_join_across_the_width_and_rails_keep_water_beneath() {
    let map = GameMap::load("Johto_VioletCity").unwrap();
    for y in 14..16 {
        assert!(!map.is_blocked(23, y) && !map.is_blocked(24, y));
        assert!(map.is_blocked(22, y) && map.is_blocked(25, y));
        for py in 0..16 {
            assert_eq!(
                terrain_pixel(&map, 23, y, 15, py),
                terrain_pixel(&map, 24, y, 0, py),
                "split stair tread at {y}:{py}"
            );
        }
    }
    for (x, y) in [(22, 11), (25, 11), (22, 13), (25, 13)] {
        let rail = map
            .metatile(GameMap::block_metatile_id(map.block_at(x, y)))
            .unwrap();
        assert_eq!(
            &rail.entries[..4],
            &map.metatile(299).unwrap().entries[..4],
            "shore and rail lost their animated water base at {x},{y}"
        );
        for py in 0..16 {
            for px in 0..16 {
                terrain_pixel(&map, x, y, px, py);
            }
        }
    }
}

#[test]
fn johto_repacked_tiles_preserve_native_terrain_pixels_and_animation_targets() {
    let original = GameMap::load("PalletTown").unwrap();
    let johto = GameMap::load("Johto_NewBarkTown").unwrap();
    for id in [
        0, 1, 4, 5, 10, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31, 36, 37, 38, 39, 299,
    ] {
        let a = original.metatile(id).unwrap();
        let b = johto.metatile(id).unwrap();
        for (a, b) in a.entries.iter().zip(b.entries) {
            let a = TileEntry::decode(*a);
            let b = TileEntry::decode(b);
            assert_eq!((a.pal, a.hflip, a.vflip), (b.pal, b.hflip, b.vflip));
            assert_eq!(
                original.tile(a.tile),
                johto.tile(b.tile),
                "native metatile {id} changed"
            );
        }
    }
    for range in [416..482, 508..512] {
        for id in range {
            assert_eq!(
                original.tile(id),
                johto.tile(id),
                "animated tile moved: {id}"
            );
        }
    }
}

#[test]
fn johto_northern_pond_shores_face_water_and_close_around_the_tower() {
    let registry = MapRegistry::load_all();
    for (name, x, y, width, height) in [
        ("Johto_Route30", 12, 35, 6, 12),
        ("Johto_Route30", 1, 43, 5, 7),
        ("Johto_Route31", 12, 2, 9, 4),
        ("Johto_VioletCity", 15, 2, 16, 12),
    ] {
        let map = registry.get(name);
        for (tx, ty, wet_x, wet_y, dry_x, dry_y) in [
            (x, y + 1, 15, 8, 0, 8),
            (x + width - 1, y + 1, 0, 8, 15, 8),
            (x + 1, y, 8, 15, 8, 0),
            (x + 1, y + height - 1, 8, 0, 8, 15),
            (x, y, 15, 15, 0, 0),
            (x + width - 1, y, 0, 15, 15, 0),
            (x, y + height - 1, 15, 0, 0, 15),
            (x + width - 1, y + height - 1, 0, 0, 15, 15),
        ] {
            assert_eq!(
                terrain_pixel(map, tx, ty, wet_x, wet_y),
                metatile_pixel(map, 299, wet_x, wet_y),
                "{name}: inland-facing shore at {tx},{ty}"
            );
            assert_ne!(
                terrain_pixel(map, tx, ty, dry_x, dry_y),
                metatile_pixel(map, 299, dry_x, dry_y),
                "{name}: water spills out at {tx},{ty}"
            );
        }
    }
    let map = registry.get("Johto_VioletCity");
    for (x, wet_x, dry_x) in [(18, 0, 15), (28, 15, 0)] {
        assert_eq!(
            terrain_pixel(map, x, 4, wet_x, 8),
            metatile_pixel(map, 299, wet_x, 8)
        );
        assert_ne!(
            terrain_pixel(map, x, 4, dry_x, 8),
            metatile_pixel(map, 299, dry_x, 8)
        );
    }
    for x in [20, 21, 26] {
        assert_eq!(
            terrain_pixel(map, x, 11, 8, 15),
            metatile_pixel(map, 299, 8, 15)
        );
        assert_ne!(
            terrain_pixel(map, x, 11, 8, 0),
            metatile_pixel(map, 299, 8, 0)
        );
    }
}

#[test]
fn johto_public_rooms_have_walkable_stairs_and_npc_approaches() {
    let registry = MapRegistry::load_all();
    for files in JOHTO_MAP_ASSETS.iter().filter(|f| {
        !f.show_map_name
            && (f.secondary_tileset.starts_with("gTileset_Johto")
                || f.name == "Johto_Azalea_SlowpokeWell_B1F")
            && !f.name.starts_with("Johto_SproutTower")
    }) {
        let map = registry.get(files.name);
        let events = MapEvents::parse(map.events_json()).unwrap();
        let entry = &events.warps[0];
        let start = (entry.x, entry.y);
        assert!(!map.is_blocked(start.0, start.1));
        let mut queue = VecDeque::from([start]);
        let mut seen = HashSet::from([start]);
        while let Some((x, y)) = queue.pop_front() {
            for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if nx >= 0
                    && ny >= 0
                    && nx < files.width as i32
                    && ny < files.height as i32
                    && !map.is_blocked(nx, ny)
                    && !events.objects.iter().any(|npc| npc.x == nx && npc.y == ny)
                    && seen.insert((nx, ny))
                {
                    queue.push_back((nx, ny));
                }
            }
        }
        for warp in &events.warps {
            assert!(
                seen.contains(&(warp.x, warp.y)),
                "{}: inaccessible stairs",
                files.name
            );
        }
        for npc in &events.objects {
            assert!(
                [
                    (npc.x, npc.y + 1),
                    (npc.x - 1, npc.y),
                    (npc.x + 1, npc.y),
                    (npc.x, npc.y - 1)
                ]
                .iter()
                .any(|p| seen.contains(p)),
                "{}: inaccessible NPC",
                files.name
            );
        }
        for statue in events
            .bg_events
            .iter()
            .filter(|e| e.script == "Johto_Statue")
        {
            assert!(
                seen.contains(&(statue.x, statue.y + 1)),
                "{}: inaccessible statue",
                files.name
            );
        }
    }
}

#[test]
fn johto_tower_statues_keep_railing_and_floor_beneath_transparency() {
    let map = GameMap::load("Johto_SproutTower_3F").unwrap();
    let railing = map
        .metatile(GameMap::block_metatile_id(map.block_at(7, 0)))
        .unwrap();
    for statue_x in [8, 11] {
        // These two clear floor cells eight rows below have the same phase
        // in the 128px pattern. Compare both background layers: rail + floor.
        // A third prop layer used to discard the floor under the railing.
        let statue = map
            .metatile(GameMap::block_metatile_id(map.block_at(statue_x, 0)))
            .unwrap();
        let mut exposed = 0;
        for py in 0..16 {
            for px in 0..16 {
                let entry = TileEntry::decode(statue.entries[4 + (py / 8) * 2 + px / 8]);
                let tx = if entry.hflip { 7 - px % 8 } else { px % 8 };
                let ty = if entry.vflip { 7 - py % 8 } else { py % 8 };
                if map.tile(entry.tile).unwrap()[ty * 8 + tx] == 0 {
                    let rail = TileEntry::decode(railing.entries[4 + (py / 8) * 2 + px / 8]);
                    let rx = if rail.hflip { 7 - px % 8 } else { px % 8 };
                    let ry = if rail.vflip { 7 - py % 8 } else { py % 8 };
                    let ink = map.tile(rail.tile).unwrap()[ry * 8 + rx];
                    let expected = if ink == 0 {
                        terrain_pixel(&map, statue_x, 8, px, py)
                    } else {
                        map.palette(rail.pal)[ink as usize]
                    };
                    assert_eq!(
                        terrain_pixel(&map, statue_x, 0, px, py),
                        expected,
                        "statue at {statue_x},0 lost its background at {px},{py}"
                    );
                    exposed += 1;
                }
            }
        }
        assert!(exposed > 0);
    }
}

#[test]
fn johto_crystal_tower_partitioned_floors_are_reachable_through_their_stairs() {
    let registry = MapRegistry::load_all();
    let names = [
        "Johto_SproutTower_1F",
        "Johto_SproutTower_2F",
        "Johto_SproutTower_3F",
    ];
    let maps = names.map(|name| registry.get(name));
    let events = maps
        .each_ref()
        .map(|map| MapEvents::parse(map.events_json()).unwrap());
    let mut queue = VecDeque::from([(0usize, 9, 14)]);
    let mut seen = HashSet::from([(0usize, 9, 14)]);
    while let Some((f, x, y)) = queue.pop_front() {
        for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if nx >= 0
                && ny >= 0
                && nx < 20
                && ny < 16
                && !maps[f].is_blocked(nx, ny)
                && !events[f].objects.iter().any(|n| (n.x, n.y) == (nx, ny))
                && seen.insert((f, nx, ny))
            {
                queue.push_back((f, nx, ny));
            }
        }
        for w in events[f].warps.iter().filter(|w| (w.x, w.y) == (x, y)) {
            if let Some(to) = names
                .iter()
                .position(|n| Some(*n) == w.dest_map_name.as_deref())
            {
                let (nx, ny) = events[to].warp_tile(w.dest_warp_id).unwrap();
                if seen.insert((to, nx, ny)) {
                    queue.push_back((to, nx, ny));
                }
            }
        }
    }
    for f in 0..3 {
        for warp in &events[f].warps {
            assert!(
                seen.contains(&(f, warp.x, warp.y)),
                "{}: unreachable stair",
                names[f]
            );
        }
        for npc in &events[f].objects {
            assert!(
                seen.contains(&(f, npc.x, npc.y + 1)),
                "{}: unreachable NPC",
                names[f]
            );
        }
        for statue in &events[f].bg_events {
            assert!(
                [
                    (statue.x - 1, statue.y),
                    (statue.x + 1, statue.y),
                    (statue.x, statue.y + 1)
                ]
                .iter()
                .any(|&(x, y)| seen.contains(&(f, x, y))),
                "{}: unreachable statue",
                names[f]
            );
        }
    }
    // Characteristic partitions must stay solid; these are not three open rooms.
    assert!(maps[0].is_blocked(4, 5));
    assert!(maps[1].is_blocked(9, 4));
    assert!(maps[2].is_blocked(5, 9));
    assert!(!maps[2].is_blocked(8, 9));
    assert!(!maps[2].is_blocked(11, 9));
}

#[test]
fn johto_maps_have_valid_assets_and_reachable_doorways() {
    let registry = MapRegistry::load_all();
    for files in JOHTO_MAP_ASSETS {
        let map = registry.get(files.name);
        let events = MapEvents::parse(map.events_json()).unwrap();
        assert_eq!(files.map.len(), files.width * files.height * 2);
        for y in 0..files.height as i32 {
            for x in 0..files.width as i32 {
                let mt = map
                    .metatile(GameMap::block_metatile_id(map.block_at(x, y)))
                    .unwrap();
                for entry in mt.entries {
                    let e = TileEntry::decode(entry);
                    assert!(
                        map.tile(e.tile).is_some(),
                        "{}: missing tile {}",
                        files.name,
                        e.tile
                    );
                    assert!((e.pal as usize) < NUM_PALETTES);
                }
            }
        }
        for warp in &events.warps {
            let name = warp.dest_map_name.as_ref().unwrap();
            assert!(name.starts_with("Johto_"), "trial warp leaves Johto");
            let dest = MapEvents::parse(registry.get(name).events_json()).unwrap();
            assert!(
                dest.warp_tile(warp.dest_warp_id).is_some(),
                "{}: invalid warp",
                files.name
            );
        }
        if !files.show_map_name {
            continue;
        }
        for y in 0..files.height as i32 {
            for x in 0..files.width as i32 {
                if GameMap::block_metatile_id(map.block_at(x, y)) == 14 {
                    // Both standalone trees and Pallet-style forest caps
                    // need their other half, canopy and root pieces.
                    for (dx, dy, ids) in [
                        (1, 0, &[15][..]),
                        (0, 1, &[28, 30][..]),
                        (1, 1, &[29, 31][..]),
                        (0, 2, &[20, 22, 36, 38][..]),
                        (1, 2, &[21, 23, 37, 39][..]),
                    ] {
                        let actual = map
                            .metatile(GameMap::block_metatile_id(map.block_at(x + dx, y + dy)))
                            .unwrap();
                        assert!(
                            ids.iter()
                                .any(|id| map.metatile(*id).unwrap().entries == actual.entries),
                            "{}: incomplete tree at {},{}",
                            files.name,
                            x,
                            y
                        );
                    }
                }
                if GameMap::block_metatile_id(map.block_at(x, y)) == 36 {
                    assert!(y >= 2, "tree trunk has no crown");
                    assert_eq!(
                        GameMap::block_metatile_id(map.block_at(x, y - 2)),
                        14,
                        "{}: orphan tree trunk at {},{}",
                        files.name,
                        x,
                        y
                    );
                }
            }
        }
        let start = match files.name {
            "Johto_NewBarkTown" => (8, 10),
            "Johto_Route29" => (54, 9),
            "Johto_CherrygroveCity" => (34, 9),
            "Johto_Route30" => (9, 50),
            "Johto_Route31" => (27, 12),
            "Johto_VioletCity" => (25, 20),
            "Johto_AzaleaTown" => (19, 10),
            _ => panic!("add a review spawn for {}", files.name),
        };
        assert!(
            !map.is_blocked(start.0, start.1),
            "blocked review spawn: {}",
            files.name
        );
        let mut queue = VecDeque::from([start]);
        let mut seen = HashSet::from([start]);
        while let Some((x, y)) = queue.pop_front() {
            for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if nx >= 0
                    && ny >= 0
                    && nx < files.width as i32
                    && ny < files.height as i32
                    && !map.is_blocked(nx, ny)
                    && seen.insert((nx, ny))
                {
                    queue.push_back((nx, ny));
                }
            }
        }
        for warp in &events.warps {
            assert!(
                seen.contains(&(warp.x, warp.y + 1)),
                "{}: inaccessible door {},{}",
                files.name,
                warp.x,
                warp.y
            );
        }
        for connection in &events.connections {
            let connected = connection.map_name.as_ref().unwrap();
            let neighbor = registry.get(connected);
            let other = MapEvents::parse(neighbor.events_json()).unwrap();
            assert!(other
                .connections
                .iter()
                .any(|c| c.map_name.as_deref() == Some(files.name)));
            assert!(
                seen.iter().any(|&(x, y)| {
                    let (at_edge, nx, ny) = match connection.direction {
                        ConnectDir::Left => (
                            x == 0,
                            neighbor.map_width() as i32 - 1,
                            y - connection.offset,
                        ),
                        ConnectDir::Right => {
                            (x == files.width as i32 - 1, 0, y - connection.offset)
                        }
                        ConnectDir::Up => (
                            y == 0,
                            x - connection.offset,
                            neighbor.map_height() as i32 - 1,
                        ),
                        ConnectDir::Down => {
                            (y == files.height as i32 - 1, x - connection.offset, 0)
                        }
                    };
                    at_edge
                        && nx >= 0
                        && ny >= 0
                        && nx < neighbor.map_width() as i32
                        && ny < neighbor.map_height() as i32
                        && !neighbor.is_blocked(nx, ny)
                }),
                "{}: cannot walk from the review spawn to {connected}",
                files.name
            );
        }
    }
}
