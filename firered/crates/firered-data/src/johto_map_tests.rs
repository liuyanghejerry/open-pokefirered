use super::*;
use crate::events::MapEvents;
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
    for town in ["Johto_NewBarkTown", "Johto_CherrygroveCity"] {
        let map = GameMap::load(town).unwrap();
        for warp in MapEvents::parse(map.events_json()).unwrap().warps {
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
    for town in ["Johto_NewBarkTown", "Johto_CherrygroveCity"] {
        let map = GameMap::load(town).unwrap();
        for warp in MapEvents::parse(map.events_json()).unwrap().warps {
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
        9,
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

#[test]
fn johto_border_forest_packs_intact_crowns_and_repeats_on_every_edge() {
    for files in JOHTO_MAP_ASSETS.iter().filter(|f| f.show_map_name) {
        let map = GameMap::from_files(files);
        assert_eq!((map.border_w, map.border_h), (2, 4));
        // Include negative coordinates and multiple repetitions beyond all
        // four edges, where the camera reads the border instead of map.bin.
        for (x, y) in [
            (-4, -8),
            (4, -8),
            (-4, 8),
            (files.width as i32 + 2, 8),
            (4, files.height as i32 + 2),
        ] {
            for dy in 0..5 {
                for dx in 0..2 {
                    let id = GameMap::block_metatile_id(map.block_at(x + dx, y + dy));
                    assert_eq!(
                        id,
                        GameMap::block_metatile_id(map.border[(dy % 4 * 2 + dx) as usize]),
                        "{}: broken border tree at {},{}",
                        files.name,
                        x + dx,
                        y + dy,
                    );
                    assert!(map.is_blocked(x + dx, y + dy));
                }
            }
        }
        let rgb = |c: Rgba| (c.r, c.g, c.b);
        let lawn: Vec<_> = [8, 12, 13, 14, 15]
            .iter()
            .map(|i| rgb(map.palette(0)[*i]))
            .collect();
        let border_pixel = |x: usize, y: usize| {
            metatile_pixel(
                &map,
                GameMap::block_metatile_id(map.border[(y % 64 / 16) * 2 + x % 32 / 16]),
                x % 16,
                y % 16,
            )
        };
        // Alternating rows overlap roots, but each tree retains its complete
        // crown and body. The second row starts one tile to the right.
        for (ox, oy) in [(0, 0), (16, 32)] {
            for (dx, dy, source_id) in [(0, 0, 14), (1, 0, 15), (0, 1, 28), (1, 1, 29)] {
                for py in 0..16 {
                    for px in 0..16 {
                        let reference = metatile_pixel(&map, source_id, px, py);
                        if !lawn.contains(&rgb(reference)) {
                            assert_eq!(
                                rgb(border_pixel(ox + dx * 16 + px, oy + dy * 16 + py)),
                                rgb(reference),
                                "{}: boundary lost its tree crown / body at {},{}:{px},{py}",
                                files.name,
                                ox + dx * 16,
                                oy + dy * 16,
                            );
                        }
                    }
                }
            }
        }
        // No grass gap, including one across the repeated seam, is as wide
        // as a walkable tile. Keep visible wooden trunks between the crowns.
        let mut trunk_pixels = 0;
        for y in 0..64 {
            for x in 0..32 {
                let color = rgb(border_pixel(x, y));
                trunk_pixels +=
                    usize::from([5, 6].iter().any(|i| rgb(map.palette(0)[*i]) == color));
                assert!(
                    (0..16).any(|dx| !lawn.contains(&rgb(border_pixel(x + dx, y)))),
                    "{}: boundary has a walkable-looking lawn gap at {x},{y}",
                    files.name,
                );
            }
        }
        assert!(
            trunk_pixels >= 16,
            "{}: boundary has no visible trunks",
            files.name
        );
    }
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
                    for (dx, dy, id) in [(1, 0, 15), (0, 1, 28), (1, 1, 29), (0, 2, 36), (1, 2, 37)]
                    {
                        assert_eq!(
                            GameMap::block_metatile_id(map.block_at(x + dx, y + dy)),
                            id,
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
        let start = if files.name == "Johto_NewBarkTown" {
            (8, 10)
        } else if files.name == "Johto_Route29" {
            (54, 9)
        } else {
            (34, 9)
        };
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
            let other = MapEvents::parse(registry.get(connected).events_json()).unwrap();
            assert!(other
                .connections
                .iter()
                .any(|c| c.map_name.as_deref() == Some(files.name)));
        }
    }
}
