use super::*;
use firered_data::Pokedex;

#[test]
fn icon_callbacks_cursor_changes_and_vblank_match_original_c() {
    let dex = Pokedex::shared();
    let party: Vec<_> = [100, 80, 50, 20, 1, 0]
        .into_iter()
        .map(|hp| {
            let mut mon = Mon::new(dex, "PIKACHU", 30, &["TACKLE"]);
            mon.max_hp = 100;
            mon.hp = hp;
            mon
        })
        .collect();
    let mut icons = PartySprites::new(Layout::Double, &party.iter().collect::<Vec<_>>(), Some(0));
    let mut last_frame = -1;
    for line in include_str!("../../../tests/fixtures/party_icons/expected.csv").lines() {
        let (kind, values) = line.split_once(',').unwrap();
        let r: Vec<i16> = values.split(',').map(|s| s.parse().unwrap()).collect();
        if kind == "H" {
            let mut mon = party[0].clone();
            mon.hp = r[0] as u16;
            mon.max_hp = r[1] as u16;
            assert_eq!(Icon::new(16, &mon, true).animation as i16, r[2], "{line}");
            continue;
        }
        let slot = r[1] as usize;
        if r[0] != last_frame {
            icons.vblank();
            let published = icons.snapshot().clone();
            icons.animate_and_build((r[2] >= 0).then_some(r[2] as usize));
            assert_eq!(
                *icons.snapshot(),
                published,
                "CPU callbacks must not publish OAM or images"
            );
            last_frame = r[0];
        }
        let i = icons.icons[slot].as_ref().unwrap();
        assert_eq!(
            [
                i.animation as i16,
                i.command as i16,
                i.delay as i16,
                i.view.frame as i16,
                i.view.x2,
                i.view.y2
            ],
            r[3..9],
            "CPU {line}"
        );
        let visible = icons.snapshot()[slot]
            .as_ref()
            .map_or([-1, 0, 0], |v| [v.frame as i16, v.x2, v.y2]);
        assert_eq!(visible, r[9..12], "published {line}");
    }
    assert_eq!(last_frame, 179);
}

#[test]
fn absent_slots_never_build_icons_and_summary_reload_starts_a_new_animation() {
    let mon = Mon::new(Pokedex::shared(), "UNOWN", 20, &["HIDDEN_POWER"]);
    let mut icons = PartySprites::new(Layout::Single, &[&mon], None);
    for _ in 0..12 {
        icons.animate_and_build(None);
        icons.vblank();
    }
    assert_eq!(icons.snapshot()[0].as_ref().unwrap().x2, 0);
    assert_eq!(icons.snapshot()[0].as_ref().unwrap().y2, -4);
    assert!(icons.snapshot()[1..].iter().all(Option::is_none));
    let mut returned = PartySprites::new(Layout::Single, &[&mon], Some(0));
    assert!(returned.snapshot().iter().all(Option::is_none));
    returned.animate_and_build(Some(0));
    returned.vblank();
    let view = returned.snapshot()[0].as_ref().unwrap();
    assert_eq!((view.frame, view.x2, view.y2), (0, 0, -3));
    let mut empty = mon.clone();
    empty.species.clear();
    let mut none = empty.clone();
    none.species = "NONE".into();
    none.is_egg = true;
    let mut holes = PartySprites::new(Layout::Double, &[&mon, &empty, &none, &mon], Some(3));
    holes.animate_and_build(Some(3));
    holes.vblank();
    assert!(holes.snapshot()[1].is_none() && holes.snapshot()[2].is_none());
    let view = holes.snapshot()[3].as_ref().unwrap();
    assert_eq!((view.frame, view.x2, view.y2), (0, 0, -3));
}

#[test]
fn created_icon_retains_its_picture_until_the_next_menu_load() {
    let mut mon = Mon::new(Pokedex::shared(), "UNOWN", 20, &["HIDDEN_POWER"]);
    mon.personality = 3;
    let mut icons = PartySprites::new(Layout::Single, &[&mon], Some(0));
    mon.is_egg = true;
    mon.personality = 2;
    icons.animate_and_build(Some(0));
    icons.vblank();
    let view = icons.snapshot()[0].as_ref().unwrap();
    assert_eq!((&*view.species, view.personality), ("UNOWN", 3));
    let mut reloaded = PartySprites::new(Layout::Single, &[&mon], Some(0));
    reloaded.animate_and_build(Some(0));
    reloaded.vblank();
    let view = reloaded.snapshot()[0].as_ref().unwrap();
    assert_eq!((&*view.species, view.personality), ("EGG", 2));
}

#[test]
fn party_object_allocation_visibility_templates_and_frames_match_original_c() {
    use firered_data::StatusCondition as S;
    let base = Mon::new(Pokedex::shared(), "SQUIRTLE", 30, &["TACKLE"]);
    let mut cases = 0;
    for line in include_str!("../../../tests/fixtures/party_objects/expected.csv").lines() {
        let row: Vec<u64> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let layout = if row[0] == 0 {
            Layout::Single
        } else {
            Layout::Double
        };
        let selected = (row[2] < 6).then_some(row[2] as usize);
        let mut hash = 14695981039346656037u64;
        for variant in 0..8 {
            let party: Vec<_> = (0..6)
                .map(|slot| {
                    let mut mon = base.clone();
                    if row[1] & (1 << slot) == 0 {
                        mon.species = "NONE".into();
                    }
                    let ailment = (variant + slot) % 8;
                    mon.hp = if ailment == 7 { 0 } else { 100 };
                    mon.max_hp = 100;
                    mon.pokerus = u8::from(ailment == 6);
                    mon.status = match ailment {
                        1 | 7 => Some(S::Poison),
                        2 => Some(S::Paralysis),
                        3 => Some(S::Sleep(1)),
                        4 => Some(S::Freeze),
                        5 => Some(S::Burn),
                        _ => None,
                    };
                    mon.held_item = [None, Some("POTION"), Some("ORANGE_MAIL")]
                        [(variant + slot) % 3]
                        .map(str::to_owned);
                    mon
                })
                .collect();
            let mut sprites =
                PartySprites::new(layout, &party.iter().collect::<Vec<_>>(), selected);
            sprites.animate_and_build(selected);
            let live: Vec<_> = sprites
                .objects
                .pool
                .slots
                .iter()
                .take(64)
                .filter(|s| s.in_use)
                .collect();
            let words = std::iter::once(live.len() as u16).chain(live.into_iter().flat_map(|s| {
                [
                    s.x as u16,
                    s.y as u16,
                    u16::from(s.width),
                    u16::from(s.height),
                    s.tile_num,
                    u16::from(s.palette),
                    u16::from(s.priority),
                    u16::from(s.subpriority),
                    u16::from(s.invisible),
                ]
            }));
            for byte in words.flat_map(u16::to_le_bytes) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
        }
        assert_eq!(hash, row[3], "original layout/presence/cursor {line}");
        cases += 1;
    }
    assert_eq!(cases, 896);
}

fn object_pixels(sprites: &PartySprites) -> Vec<u8> {
    let mut fb = dotzuki_engine::render::FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        dotzuki_engine::render::Rgba::new(0, 0, 0, 0),
    );
    sprites.draw(&mut fb);
    fb.data
}

#[test]
fn objects_publish_together_keep_hidden_slots_and_overlay_icons_in_native_order() {
    let mut mon = Mon::new(Pokedex::shared(), "SQUIRTLE", 30, &["TACKLE"]);
    mon.held_item = Some("ORANGE_MAIL".into());
    mon.status = Some(firered_data::StatusCondition::Burn);
    let mut other = mon.clone();
    other.held_item = None;
    other.status = None;
    let mut sprites = PartySprites::new(Layout::Double, &[&mon, &other], Some(0));
    assert!(sprites.objects.pool.published_oam.is_empty());
    sprites.animate_and_build(Some(0));
    assert!(sprites.objects.pool.published_oam.is_empty());
    sprites.vblank();
    let pool = &sprites.objects.pool;
    assert_eq!(pool.slots.iter().filter(|s| s.in_use).count(), 9);
    assert!(
        pool.slot(5).invisible && pool.slot(7).invisible,
        "unused held/status still own native slots"
    );
    assert_eq!(
        (
            pool.slot(1).tile_num,
            pool.slot(2).tile_num,
            pool.slot(3).tile_num
        ),
        (1, 18, 74)
    );
    let order: Vec<_> = pool.published_oam.iter().map(|o| o.sprite).collect();
    let position = |id| order.iter().position(|&v| v == id).unwrap();
    assert!(position(1) < position(0) && position(0) < position(2));
    assert_eq!(pool.slot(8).priority, 2, "CANCEL belongs behind BG0");
    let before = object_pixels(&sprites);
    sprites.animate_and_build(Some(1));
    assert_eq!(
        before,
        object_pixels(&sprites),
        "CPU selection cannot draw early"
    );
    sprites.vblank();
    assert_ne!(before, object_pixels(&sprites));
    assert_eq!(
        sprites
            .objects
            .pool
            .published_oam
            .iter()
            .find(|o| o.sprite == 2)
            .unwrap()
            .tile,
        2
    );
    assert_eq!(
        sprites
            .objects
            .pool
            .published_oam
            .iter()
            .find(|o| o.sprite == 6)
            .unwrap()
            .tile,
        18
    );
    // Bad names containing MAIL do not turn an ordinary/unknown item into mail.
    mon.held_item = Some("CUSTOM_MAILBOX".into());
    let mut other = PartySprites::new(Layout::Single, &[&mon], Some(0));
    other.animate_and_build(Some(0));
    assert_eq!(other.objects.pool.slot(1).tile_num, 0);
}

#[test]
fn authored_icon_frames_use_owned_obj_memory_and_survive_catalog_release() {
    use std::{collections::BTreeMap, sync::Arc};
    let mut palette = vec!["#000000"; 16];
    palette[1] = "#112233";
    palette[2] = "#abcdef";
    let raw = serde_json::json!({"tilesets":[{"palette":palette,"sprites":[
        {"width":32,"height":32,"resource":{"kind":"species_icon","target":"SQUIRTLE"},"frames":[vec![1;1024],vec![2;1024]]}
    ]}]}).to_string();
    let preview = Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&raw).unwrap());
    let catalog = firered_data::IconDb::with_preview(Pokedex::shared(), BTreeMap::new(), preview);
    let mon = Mon::new(Pokedex::shared(), "SQUIRTLE", 30, &["TACKLE"]);
    let mut sprites = PartySprites::with_catalog(
        Layout::Single,
        &[&mon],
        Some(0),
        &catalog,
        firered_data::ItemDb::shared(),
    );
    drop(catalog);
    sprites.animate_and_build(Some(0));
    sprites.vblank();
    assert_eq!(sprites.objects.pool.slot(0).palette, 9);
    let first = object_pixels(&sprites);
    for _ in 0..7 {
        sprites.animate_and_build(Some(0));
        sprites.vblank();
    }
    let second = object_pixels(&sprites);
    assert_eq!(
        &first[(40 * 240 + 16) * 4..(40 * 240 + 16) * 4 + 4],
        &[16, 33, 49, 255]
    );
    assert_eq!(
        &second[(40 * 240 + 16) * 4..(40 * 240 + 16) * 4 + 4],
        &[173, 206, 239, 255]
    );
}
