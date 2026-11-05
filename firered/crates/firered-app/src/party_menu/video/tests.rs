use super::*;
use dotzuki_engine::render::Rgba;

pub(super) fn fixture(selected: Option<usize>) -> Video {
    let dex = firered_data::Pokedex::load();
    let party: Vec<_> = (0..6)
        .map(|slot| {
            let mut mon = Mon::new(&dex, "SQUIRTLE", 50, &["TACKLE"]);
            mon.hp = if slot == 5 { 0 } else { 1 };
            mon.max_hp = 999;
            mon.personality = 3;
            mon
        })
        .collect();
    Video::send_out(
        pm::Layout::Double,
        &party.iter().collect::<Vec<_>>(),
        selected,
        IconDb::shared(),
        ItemDb::shared(),
    )
}

#[test]
fn party_palette_and_cancel_map_wait_for_vblank_with_the_objects() {
    let mut video = fixture(Some(0));
    video.animate_and_build(Some(0));
    video.vblank();
    let first = video.debug();
    assert_eq!(first["palette"]["cpu"], first["palette"]["published"]);
    // SEND_OUT has no picked-for-action color on the other active member.
    assert_eq!(
        first["palette"]["published"][4 * 16 + 5],
        video.source_palette[53]
    );
    video.animate_and_build(Some(5));
    let changed = video.debug();
    assert_eq!(
        changed["palette"]["published"],
        first["palette"]["published"]
    );
    assert_ne!(changed["palette"]["cpu"], first["palette"]["cpu"]);
    assert_eq!(
        changed["palette"]["cpu"][8 * 16 + 5],
        video.source_palette[149]
    );
    video.vblank();
    assert_eq!(
        video.debug()["palette"]["published"],
        changed["palette"]["cpu"]
    );
    video.animate_and_build(None);
    let cancel = video.debug();
    assert_ne!(cancel["cancel"][0], cancel["cancel"][1]);
    video.vblank();
    let cancel = video.debug();
    assert_eq!(cancel["cancel"][0], cancel["cancel"][1]);
    assert_eq!(cancel["cancel"][1].as_u64().unwrap() >> 12, 2);
}

#[test]
fn window_dma_reads_live_pixels_and_stays_within_bg0_vram() {
    let mut video = fixture(Some(0));
    let window = &mut video.backgrounds.windows[0];
    let base = usize::from(window.template[6]) * 32;
    window.set_pixel(79, 55, 14);
    let before = video.backgrounds.vram[base..base + 70 * 32].to_vec();
    assert!(before.iter().all(|&p| p == 0));
    video.vblank();
    assert_eq!(video.backgrounds.vram[base + 70 * 32 - 1] >> 4, 14);
    assert_eq!(video.backgrounds.pixel(0, 87, 63), Some((1, 3 * 16 + 14)));
    assert_eq!(video.backgrounds.planes[1].gpu.priority, 2);
    assert!(!video.backgrounds.dma_busy());
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(14695981039346656037, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}

#[test]
fn drawing_uses_published_windows_and_palette_even_after_cpu_selection_changes() {
    let mut video = fixture(Some(0));
    video.animate_and_build(Some(0));
    video.vblank();
    let mut first = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    video.draw(&mut first, None);
    // Find a visible box-interior pixel outside text and native OBJ bounds.
    let (x, y) = (64..80)
        .flat_map(|x| (8..16).map(move |y| (x, y)))
        .find(|&(x, y)| video.backgrounds.pixel(0, x, y) == Some((1, 3 * 16 + 5)))
        .unwrap();
    let at = (y * 240 + x) * 4;
    video.animate_and_build(Some(1));
    let mut after = first.clone();
    let state = video.debug();
    video.draw(&mut after, None);
    assert_eq!(
        first.data, after.data,
        "draw cannot read CPU cursor/palette/OBJ"
    );
    assert_eq!(state, video.debug());
    video.vblank();
    video.draw(&mut after, None);
    assert_ne!(
        first.data[at..at + 3],
        after.data[at..at + 3],
        "VBlank releases the old selected palette"
    );
}

#[test]
fn gender_uses_personality_and_nidoran_suppresses_only_its_unnicknamed_symbol() {
    let mut video = fixture(Some(0));
    let mut mon = Mon::new(firered_data::Pokedex::shared(), "SQUIRTLE", 20, &["TACKLE"]);
    for (pid, stale_gender, source) in [(0, false, 75), (255, true, 59)] {
        mon.personality = pid;
        mon.female = Some(stale_gender);
        video.render_box(pm::Layout::Double, 0, Some(&mon));
        assert_eq!(
            video.sprites.palettes().faded[59],
            video.source_palette[source]
        );
    }
    mon = Mon::new(
        firered_data::Pokedex::shared(),
        "NIDORAN_F",
        20,
        &["TACKLE"],
    );
    video
        .sprites
        .palettes()
        .load(48, &video.source_palette[48..64]);
    video.render_box(pm::Layout::Double, 0, Some(&mon));
    assert_eq!(video.sprites.palettes().faded[59], video.source_palette[59]);
    mon.nickname = "NIDO".into();
    video.render_box(pm::Layout::Double, 0, Some(&mon));
    assert_eq!(video.sprites.palettes().faded[59], video.source_palette[75]);
}

#[test]
fn box_blits_hp_pixels_and_palette_writes_match_original_c() {
    let mut video = fixture(Some(0));
    let mut mon = Mon::new(firered_data::Pokedex::shared(), "SQUIRTLE", 50, &["TACKLE"]);
    mon.personality = 3;
    for line in include_str!("../../../tests/fixtures/party_windows/expected.csv").lines() {
        let (kind, values) = line.split_once(',').unwrap();
        let r: Vec<u64> = values.split(',').map(|s| s.parse().unwrap()).collect();
        if kind == "M" {
            let mut bg = Backgrounds::default();
            bg.planes[2].cpu_map.fill(0x1234);
            bg.windows.push(Window::new([
                2,
                r[1] as u16,
                r[2] as u16,
                r[3] as u16,
                r[4] as u16,
                r[5] as u16,
                r[6] as u16,
            ]));
            bg.draw_window_frame(0, r[7] as u16, r[8] as u16);
            if r[0] != 0 {
                bg.clear_window_frame(0);
            }
            let map: Vec<_> = bg.planes[2]
                .cpu_map
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect();
            assert_eq!(hash(&map), r[9], "{line}");
            assert_eq!(hash(&bg.windows[0].pixels), r[10], "{line}");
            continue;
        }
        if kind == "P" {
            let (slot, flags) = (r[0] as usize, r[1]);
            video.sprites.palettes().load(0, &video.source_palette);
            for bank in 4..=8 {
                video
                    .sprites
                    .palettes()
                    .load(bank * 16, &video.source_palette[48..64]);
            }
            video.fainted[slot] = Some(flags & 2 != 0);
            video.select(Some(slot), flags & 1 != 0);
            assert_eq!(
                video.sprites.palettes().faded[(slot + 3) * 16..(slot + 4) * 16]
                    .iter()
                    .map(|&v| u64::from(v))
                    .collect::<Vec<_>>(),
                r[2..],
                "{line}"
            );
            continue;
        }
        let left = r[0] == 1;
        let slot = if left { 0 } else { 2 };
        let mut window = Window::new(video.backgrounds.windows[slot].template);
        if kind == "B" {
            let kind = match (left, r[1]) {
                (_, 2) => pm::SlotTilemap::WideEmpty,
                (true, 0) => pm::SlotTilemap::Main,
                (true, _) => pm::SlotTilemap::MainNoHp,
                (false, 0) => pm::SlotTilemap::Wide,
                (false, _) => pm::SlotTilemap::WideNoHp,
            };
            boxes::blit_box(&mut window, kind);
            assert_eq!(hash(&window.pixels), r[2], "{line}");
        } else {
            assert_eq!(kind, "H");
            mon.hp = r[1] as u16;
            mon.max_hp = r[2] as u16;
            boxes::hp_bar(
                &mut window,
                pm::Layout::Double.info_rects(slot)[5],
                mon.hp,
                mon.max_hp,
            );
            assert_eq!(hash(&window.pixels), r[3], "{line}");
            video.render_box(pm::Layout::Double, slot, Some(&mon));
            assert_eq!(
                u64::from(video.sprites.palettes().faded[(slot + 3) * 16 + 9]),
                r[4],
                "{line}"
            );
            assert_eq!(
                u64::from(video.sprites.palettes().faded[(slot + 3) * 16 + 10]),
                r[5],
                "{line}"
            );
        }
    }
}
