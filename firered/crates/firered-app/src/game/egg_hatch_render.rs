use super::*;

/// A pixel onto the cutscene's screen, clipped to it.
pub(super) fn hatch_put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::rgb(c[0], c[1], c[2]));
    }
}

/// The native 64x64 affine OBJ: ConvertScaleParam first truncates 65536/scale
/// to its Q8.8 matrix, then hardware samples with an arithmetic right shift.
/// Dividing each signed pixel coordinate by scale instead rounds differently.
pub(super) fn blit_hatch_mon(fb: &mut FrameBuffer, art: &[u8], cx: i32, cy: i32, scale: i32) {
    if scale <= 0 || art.len() < 64 * 64 * 4 {
        return;
    }
    let matrix = (0x10000 / scale) as i16 as i32;
    for dy in -32..32 {
        let sy = ((dy * matrix) >> 8) + 32;
        if !(0..64).contains(&sy) {
            continue;
        }
        for dx in -32..32 {
            let sx = ((dx * matrix) >> 8) + 32;
            if !(0..64).contains(&sx) {
                continue;
            }
            let i = ((sy * 64 + sx) * 4) as usize;
            if art[i + 3] == 0 {
                continue;
            }
            hatch_put(fb, cx + dx, cy + dy, [art[i], art[i + 1], art[i + 2]]);
        }
    }
}

/// The 4bpp counterpart of [`blit_hatch_mon`]: a 64x64 tile blob through its
/// own 16-colour palette ("index 0 is the key colour" — the ROM's own
/// convention for these picture-box sprites), drawn at `(cx, cy)` under the
/// hatch map. `OpenMuseumFossilPic`'s two fossils are the callers (M692).
pub(super) fn blit_hatch_4bpp(
    fb: &mut FrameBuffer,
    tiles: &[u8],
    pal: &[[u8; 3]; 16],
    cx: i32,
    cy: i32,
    scale: i32,
) {
    if scale <= 0 || tiles.len() < 64 * 64 / 2 {
        return;
    }
    let half = (32 * scale + 255) / 256;
    for dy in -half..half {
        let sy = dy * 256 / scale + 32;
        if !(0..64).contains(&sy) {
            continue;
        }
        for dx in -half..half {
            let sx = dx * 256 / scale + 32;
            if !(0..64).contains(&sx) {
                continue;
            }
            let byte = tiles[(sy * 64 + sx) as usize / 2];
            let idx = if sx % 2 == 0 { byte >> 4 } else { byte & 15 } as usize;
            if idx == 0 {
                continue;
            }
            hatch_put(fb, cx + dx, cy + dy, pal[idx]);
        }
    }
}

/// `CreateRandomEggShardSprite` (daycare.c:2098): the next velocity row at
/// (120, 60) with `Random() % 4` picking the shard's tile.
pub(super) fn spawn_egg_shard(sc: &mut EggHatchScene, rng: &mut EncounterRng) {
    let (vx, vy) = EGG_SHARD_VELOCITIES[sc.shard_vel];
    sc.shard_vel += 1;
    let anim = rng.next(4) as usize;
    // Slot 0 belongs to the mon and slot 1 to the shell. CreateSprite
    // reuses the first free slot, including shards from earlier cracks.
    let slot = (2..64)
        .find(|slot| sc.shards.iter().all(|shard| shard.slot != *slot))
        .expect("the hatch scene has at most 19 shards");
    sc.shards.push(EggShard {
        slot,
        vx,
        vy,
        gravity: 100,
        px: 0,
        py: 0,
        anim,
    });
}

/// Source PNG/palette RGB goes through GBA RGB555 even with coefficient 0.
fn palette_pixel(c: Rgba, color: crate::fade::FadeColor, coefficient: u8) -> Rgba {
    let target = color.target5();
    Rgba::new(
        crate::fade::blend5(c.r, target[0], coefficient),
        crate::fade::blend5(c.g, target[1], coefficient),
        crate::fade::blend5(c.b, target[2], coefficient),
        c.a,
    )
}

/// `SpriteCB_EggShard`: the Q8.8 velocities integrate, gravity pulls, and a
/// shard 20 pixels below its spawn line is destroyed.
pub(super) fn step_egg_shards(sc: &mut EggHatchScene) {
    for s in sc.shards.iter_mut() {
        s.px = (s.px as i16).wrapping_add(s.vx as i16) as i32;
        s.py = (s.py as i16).wrapping_add(s.vy as i16) as i32;
        s.vy = (s.vy as i16).wrapping_add(s.gravity as i16) as i32;
    }
    sc.shards.retain(|s| !(s.py / 256 > 20 && s.vy > 0));
}

/// Shared 512-pixel trade/hatch BG and the fixed battle textbox on BG0.
pub(super) fn draw_trade_backdrop(fb: &mut FrameBuffer, scroll: usize) {
    draw_trade_shadow_bg(fb, scroll);
    draw_trade_window(fb);
}

pub(super) fn draw_trade_shadow_bg(fb: &mut FrameBuffer, scroll: usize) {
    for ty in 0..20usize {
        for tx in scroll / 8..(scroll + SCREEN_W as usize).div_ceil(8) {
            let entry = firered_data::hatch::trade_map_entry(tx % firered_data::hatch::TRADE_MAP_W, ty);
            let Some(tile) = firered_data::hatch::trade_tile((entry & 0x3ff) as usize) else {
                continue;
            };
            for y in 0..8usize {
                for x in 0..8usize {
                    let sx = if entry & 0x400 != 0 { 7 - x } else { x };
                    let sy = if entry & 0x800 != 0 { 7 - y } else { y };
                    let c = firered_data::hatch::backdrop_colour(
                        usize::from(entry >> 12),
                        tile[sy * 8 + sx] as usize,
                    );
                    hatch_put(fb, (tx * 8 + x) as i32 - scroll as i32, (ty * 8 + y) as i32, c);
                }
            }
        }
    }
}

pub(super) fn draw_trade_window(fb: &mut FrameBuffer) {
    #[cfg(target_os = "none")]
    {
        let frame = firered_data::battle_bg::textbox_frame_packed();
        for y in 112..160usize {
            for x in 0..240usize {
                let c_px = frame.rgba_at(y * 240 + x);
                hatch_put(fb, x as i32, y as i32, [c_px[0], c_px[1], c_px[2]]);
            }
        }
    }
    #[cfg(not(target_os = "none"))]
    {
        let frame = firered_data::battle_bg::textbox_frame();
        for y in 112..160usize {
            for x in 0..240usize {
                let i = (y * 240 + x) * 4;
                hatch_put(
                    fb,
                    x as i32,
                    y as i32,
                    [frame[i], frame[i + 1], frame[i + 2]],
                );
            }
        }
    }
}

impl FireRedGame {
    /// The loader's BGs, native window and VBlank-published OAM/PLTT. BG and
    /// OBJ retain their own palette passes during every black/white fade.
    pub(super) fn draw_egg_hatch(&self, fb: &mut FrameBuffer, sc: &EggHatchScene) {
        let video = &sc.video;
        if !video.ready {
            fb.clear(Rgba::BLACK);
            return;
        }
        draw_trade_backdrop(fb, 0);
        if let Some(window) = sc.message.as_ref().and_then(|m| m.visible()) {
            for y in 0..32usize {
                for x in 0..208usize {
                    let index = window.at(x, y);
                    if index != 0 {
                        hatch_put(
                            fb,
                            16 + x as i32,
                            120 + y as i32,
                            firered_data::battle_bg::textbox_color(index as usize),
                        );
                    }
                }
            }
        }
        if let Some(cursor) = video.choice {
            draw_yes_no_window(fb, &["YES", "NO"], cursor);
        }
        let (bg, obj, color) = video.palette;
        for y in 0..160 {
            for x in 0..240 {
                let c = fb.get_pixel(x, y).unwrap();
                fb.set_pixel(x, y, palette_pixel(c, color, bg));
            }
        }
        let mut sprites = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::new(0, 0, 0, 0),
        );
        // Subpriority 6 mon, 5 shell, 4 shards: frontmost objects draw last.
        if let Some((y, scale)) = video.mon {
            if let Some(mon) = self.party.get(sc.idx) {
                if let Some(art) = self
                    .pokedex
                    .preview_icons_ref()
                    .unwrap_or(&self.icons)
                    .front_for(&sc.species, mon.personality)
                {
                    let shiny = mon
                        .shiny
                        .then(|| firered_data::battle_bg::tint_shiny(&sc.species, &art))
                        .flatten();
                    blit_hatch_mon(
                        &mut sprites,
                        shiny.as_deref().unwrap_or(&art),
                        120,
                        y,
                        scale,
                    );
                }
            }
        }
        if let Some(egg) = &video.egg {
            let art = firered_data::hatch::egg_frame(egg.anim as usize);
            for y in 0..32usize {
                for x in 0..32usize {
                    let index = art[((y / 8) * 4 + x / 8) * 64 + (y % 8) * 8 + x % 8] as usize;
                    if index != 0 {
                        hatch_put(
                            &mut sprites,
                            104 + egg.x2 + x as i32,
                            59 + y as i32,
                            firered_data::hatch::egg_colour(index),
                        );
                    }
                }
            }
        }
        // Lower OAM entries win overlapping OBJ pixels; draw them last.
        for shard in video.shards.iter().rev() {
            let tile = firered_data::hatch::shard_tile(shard.anim);
            for y in 0..8usize {
                for x in 0..8usize {
                    let index = tile[y * 8 + x] as usize;
                    if index != 0 {
                        hatch_put(
                            &mut sprites,
                            116 + shard.px / 256 + x as i32,
                            56 + shard.py / 256 + y as i32,
                            firered_data::hatch::shard_colour(index),
                        );
                    }
                }
            }
        }
        for y in 0..160 {
            for x in 0..240 {
                if let Some(c) = sprites.get_pixel(x, y).filter(|c| c.a != 0) {
                    fb.set_pixel(x, y, palette_pixel(c, color, obj));
                }
            }
        }
    }
}
