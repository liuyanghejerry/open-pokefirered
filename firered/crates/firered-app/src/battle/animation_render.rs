//! Animation render for single battles and field menus.

use super::*;

/// BG1 has priority one, above the battler OBJs and below the healthboxes.
pub(crate) fn draw_surf_wave(fb: &mut FrameBuffer, anim: &crate::move_anim::MoveAnim) {
    let Some(wave) = anim.surf_wave() else { return };
    let alpha = u32::from(wave.alpha());
    if alpha == 0 { return; }
    let (dx, dy) = wave.scroll();
    for y in wave.rows() {
        for x in 0..SCREEN_W {
            if let Some(color) = firered_data::battle_bg::surf_wave_color(
                wave.opponent, wave.muddy, wave.age / 4, x + dx, y + dy,
            ) {
                let channel = |shift: u32| {
                    let c = ((color >> shift) & 31) as u8;
                    (c << 3) | (c >> 2)
                };
                blend_pixel(fb, x, y, Rgba::rgb(channel(0), channel(5), channel(10)), alpha, None);
            }
        }
    }
}

/// 12px four-point star burst for the hit-splat sprites (gBasicHitSplat*
/// family render as a white flash on the victim in the decomp).
/// Draw an AnimSprite's real sheet graphics (decomp anim variant 0, frame
/// picked by age, hFlip/vFlip per frame).  Returns false when the template
/// has no sheet so the caller can fall back to the mote.
pub fn draw_anim_sprite(
    fb: &mut FrameBuffer,
    gfx: &firered_data::move_anim_gfx::MoveAnimGfx,
    sp: &crate::move_anim::AnimSprite,
    x: i32,
    y: i32,
) -> bool {
    draw_anim_sprite_blended(fb, gfx, sp, x, y, None)
}

pub(crate) fn draw_studio_particle(fb:&mut FrameBuffer,sp:&crate::move_anim::AnimSprite,x:i32,y:i32,preview:Option<&firered_data::studio_graphics::PreviewSprites>)->bool {
    let Some(binding)=sp.template.strip_prefix("StudioSprite:") else{return false;};
        let fields:Vec<_>=binding.split(':').collect();
        if fields.len()!=3{return false;}
        let Some(ticks)=fields[2].parse::<usize>().ok().filter(|n|(1..=60).contains(n)) else{return false;};
        let frame=sp.age as usize/ticks;
        let art=match preview {Some(library)=>library.particle_frame(fields[0],fields[1],frame),None=>firered_data::studio_graphics::particle_frame(fields[0],fields[1],frame)};
        let Some((w,h,pixels))=art else{return false;};
        for sy in 0..h {for sx in 0..w {let i=(sy*w+sx)*4;
            let px=x-w as i32/2+sx as i32;let py=y-h as i32/2+sy as i32;
            if pixels[i+3]!=0 && (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32,py as u32,Rgba::new(pixels[i],pixels[i+1],pixels[i+2],pixels[i+3]));
            }
        }}
    true
}

/// The same blit with the animation layer's BLDALPHA in force (`setalpha`):
/// the blend registers put the whole animation layer over what is underneath,
/// so `eva` sixteenths of the sprite mix with the destination pixel
/// (src/battle_anim.c Cmd_setalpha).
pub(crate) fn draw_anim_sprite_blended(
    fb: &mut FrameBuffer,
    gfx: &firered_data::move_anim_gfx::MoveAnimGfx,
    sp: &crate::move_anim::AnimSprite,
    x: i32,
    y: i32,
    blend: Option<(u8, u8)>,
) -> bool {
    draw_anim_sprite_blended_with_mix_clipped(fb, gfx, sp, x, y, blend, None, SCREEN_H, |color| color)
}

pub(super) fn draw_anim_sprite_blended_with_mix(
    fb: &mut FrameBuffer,
    gfx: &firered_data::move_anim_gfx::MoveAnimGfx,
    sp: &crate::move_anim::AnimSprite,
    x: i32,
    y: i32,
    blend: Option<(u8, u8)>,
    background: Option<&FrameBuffer>,
    mix: impl Fn(Rgba) -> Rgba,
) -> bool {
    draw_anim_sprite_blended_with_mix_clipped(fb, gfx, sp, x, y, blend, background, SCREEN_H, mix)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_anim_sprite_blended_with_mix_clipped(
    fb:&mut FrameBuffer,gfx:&firered_data::move_anim_gfx::MoveAnimGfx,
    sp:&crate::move_anim::AnimSprite,x:i32,y:i32,blend:Option<(u8,u8)>,
    background:Option<&FrameBuffer>,
    y_limit: i32,
    mix:impl Fn(Rgba)->Rgba,
)->bool {
    if sp.template.starts_with("StudioSprite:"){return draw_studio_particle(fb,sp,x,y,None);}
    let Some(tg) = gfx.template(&sp.template) else {
        return false;
    };
    // The anim table's own variant (`StartSpriteAnim` picks another one for
    // the roar's noise line and a few others).
    let Some(frames) = tg.variants.get(sp.variant).or_else(|| tg.variants.first()) else {
        return false;
    };
    if frames.is_empty() {
        return false;
    }
    // Walk the frame list by age; looped tables wrap, others clamp on the
    // last frame (the sprite is destroyed by its own callback anyway).
    // These sprites run AnimateSprite both at creation and in the same
    // frame's AnimateSprites pass before their first OAM upload.
    let mut t = crate::move_anim::MoveAnim::sprite_image_age(sp) as i32;
    let total: i32 = frames.iter().map(|f| f.dur.max(0)).sum();
    if tg.loops && total > 0 {
        t %= total;
    }
    let mut acc = 0i32;
    let mut frame = &frames[frames.len() - 1];
    if let Some(command) = crate::move_anim::MoveAnim::sprite_image_frame(sp) {
        let Some(native_frame) = frames.get(command) else { return false; };
        frame = native_frame;
    } else {
        for f in frames.iter() {
            if t < acc + f.dur.max(0) {
                frame = f;
                break;
            }
            acc += f.dur.max(0);
        }
    }
    let Some((tag_gfx, gfx_bin)) = gfx.tag_sheet(tg.tag) else {
        return false;
    };
    let pal = tag_gfx.pal;
    let is_gust = tg.tag == "ANIM_TAG_GUST";
    let gust_rot = usize::from(sp.gust_palette_rotation);
    let mut mixed_pal = [Rgba::TRANSPARENT; 16];
    let mut expanded_pal = [Rgba::TRANSPARENT; 16];
    let mut mixed_u32 = [0u32; 16];
    let pal_len = pal.len().min(16);
    for i in 1..pal_len {
        let c = pal[i];
        let mc = mix(Rgba::rgb(c[0], c[1], c[2]));
        mixed_pal[i] = mc;
        expanded_pal[i] = expand5(mc);
        mixed_u32[i] = u32::from_le_bytes([mc.r, mc.g, mc.b, mc.a]);
    }
    let (w, h, tile_offset) = crate::move_anim::MoveAnim::sprite_tile_layout(sp)
        .unwrap_or((tg.w as i32, tg.h as i32, 0));
    let tw = w / 8;
    // Changing an OAM shape in a callback keeps the template's centerToCornerVec.
    let (x, y) = (x + (w - tg.w as i32) / 2, y + (h - tg.h as i32) / 2);
    // Only the semi-transparent OAM templates take the animation layer's
    // BLDALPHA coefficients: an `ST_OAM_OBJ_NORMAL` sprite draws its palette
    // outright, whether or not a `setalpha` is in force (M857: the ROM's own
    // needle frame carries the raw palette values while SCRATCH's slash, an
    // ObjBlend sheet, is visibly mixed).
    let blend = if tg.blend { blend } else { None };
    let matrix = crate::move_anim::MoveAnim::sprite_matrix(sp);
    // A double-size affine OBJ samples the same source on a wider canvas.
    let (draw_w, draw_h) = if tg.double_size && matrix.is_some() {
        (w * 2, h * 2)
    } else { (w, h) };
    let (left, top) = (x - draw_w / 2, y - draw_h / 2);
    let y_lim = y_limit.min(SCREEN_H).min(fb.height as i32);
    let ry_min = 0.max(-top);
    let ry_max = draw_h.min(y_lim - top);
    let rx_min = 0.max(-left);
    let rx_max = draw_w.min(SCREEN_W.min(fb.width as i32) - left);
    if ry_min >= ry_max || rx_min >= rx_max {
        return true;
    }
    let hf = frame.hf ^ sp.flip.0;
    let vf = frame.vf ^ sp.flip.1;
    let base_tile_off = frame.off + tile_offset;
    let fb_w = fb.width as usize;
    let aligned_fb = (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= (top + ry_max) as usize * fb_w * 4;

    if let Some((a, b, c, d)) = matrix {
        if b == 0 && c == 0 {
            let dx0 = rx_min - draw_w / 2;
            for ry in ry_min..ry_max {
                let dy = ry - draw_h / 2;
                let by = ((d * dy) >> 8) + h / 2;
                if by < 0 || by >= h {
                    continue;
                }
                let py = top + ry;
                let sy = if vf { h - 1 - by } else { by };
                let row_tile_base = base_tile_off + (sy >> 3) * tw;
                let in_tile_y = ((sy & 7) << 3) as usize;
                let mut sx_acc = a * dx0;
                for rx in rx_min..rx_max {
                    let bx = (sx_acc >> 8) + w / 2;
                    sx_acc += a;
                    if bx < 0 || bx >= w {
                        continue;
                    }
                    let sx = if hf { w - 1 - bx } else { bx };
                    let tile = (row_tile_base + (sx >> 3)) as usize;
                    if tile >= tag_gfx.tiles {
                        continue;
                    }
                    let idx = gfx_bin[tag_gfx.off + (tile << 6) + in_tile_y + (sx & 7) as usize] as usize;
                    if idx == 0 {
                        continue;
                    }
                    let color_index = if is_gust && (1..=8).contains(&idx) {
                        1 + (idx + 7 - (gust_rot & 7)) % 8
                    } else {
                        idx
                    };
                    if color_index >= pal_len {
                        continue;
                    }
                    let px = left + rx;
                    match blend {
                        None if aligned_fb => unsafe {
                            *(fb.data.as_mut_ptr() as *mut u32)
                                .add(py as usize * fb_w + px as usize) = mixed_u32[color_index];
                        },
                        None => {
                            let _ = fb.set_pixel(px as u32, py as u32, mixed_pal[color_index]);
                        }
                        Some((eva, evb)) => {
                            let (ea, eb) = (eva.min(16) as u32, evb.min(16) as u32);
                            let src = expanded_pal[color_index];
                            let c_out = match background.unwrap_or(fb).get_pixel(px as u32, py as u32) {
                                Some(dst) => {
                                    let dst = expand5(dst);
                                    Rgba::new(
                                        blend_alpha(src.r, dst.r, ea, eb),
                                        blend_alpha(src.g, dst.g, ea, eb),
                                        blend_alpha(src.b, dst.b, ea, eb),
                                        255,
                                    )
                                }
                                None => src,
                            };
                            let _ = fb.set_pixel(px as u32, py as u32, c_out);
                        }
                    }
                }
            }
            return true;
        }
    }

    let dx0 = rx_min - draw_w / 2;
    for ry in ry_min..ry_max {
        let py = top + ry;
        let dy = ry - draw_h / 2;
        let mut sx_acc = matrix.map_or(0, |(a, b, _, _)| a * dx0 + b * dy);
        let mut sy_acc = matrix.map_or(0, |(_, _, c, d)| c * dx0 + d * dy);
        for rx in rx_min..rx_max {
            let (bx, by) = match matrix {
                Some((a, _, c, _)) => {
                    let bx = (sx_acc >> 8) + w / 2;
                    let by = (sy_acc >> 8) + h / 2;
                    sx_acc += a;
                    sy_acc += c;
                    if bx < 0 || bx >= w || by < 0 || by >= h {
                        continue;
                    }
                    (bx, by)
                }
                None => (rx, ry),
            };
            let sx = if hf { w - 1 - bx } else { bx };
            let sy = if vf { h - 1 - by } else { by };
            let tile = (base_tile_off + (sy >> 3) * tw + (sx >> 3)) as usize;
            if tile >= tag_gfx.tiles {
                continue;
            }
            let idx = gfx_bin[tag_gfx.off + (tile << 6) + (((sy & 7) << 3) | (sx & 7)) as usize] as usize;
            if idx == 0 {
                continue;
            }
            let color_index = if is_gust && (1..=8).contains(&idx) {
                1 + (idx + 7 - (gust_rot & 7)) % 8
            } else {
                idx
            };
            if color_index >= pal_len {
                continue;
            }
            let px = left + rx;
            match blend {
                None if aligned_fb => unsafe {
                    *(fb.data.as_mut_ptr() as *mut u32)
                        .add(py as usize * fb_w + px as usize) = mixed_u32[color_index];
                },
                None => {
                    let _ = fb.set_pixel(px as u32, py as u32, mixed_pal[color_index]);
                }
                Some((eva, evb)) => {
                    let (ea, eb) = (eva.min(16) as u32, evb.min(16) as u32);
                    let src = expanded_pal[color_index];
                    let c_out = match background.unwrap_or(fb).get_pixel(px as u32, py as u32) {
                        Some(dst) => {
                            let dst = expand5(dst);
                            Rgba::new(
                                blend_alpha(src.r, dst.r, ea, eb),
                                blend_alpha(src.g, dst.g, ea, eb),
                                blend_alpha(src.b, dst.b, ea, eb),
                                255,
                            )
                        }
                        None => src,
                    };
                    let _ = fb.set_pixel(px as u32, py as u32, c_out);
                }
            }
        }
    }
    true
}

/// One channel of the OAM alpha blend: `EVA` sixteenths of the source plus
/// `EVB` sixteenths of what is already on screen, truncated.  The hardware does
/// the sum in 5-bit space (and so clamps at 31, which in this 8-bit model is
/// the 255 floor no sum of two 8-bit operands can pass anyway).
pub(super) fn blend_alpha(src: u8, dst: u8, eva: u32, evb: u32) -> u8 {
    ((src as u32 * eva + dst as u32 * evb) / 16).min(255) as u8
}

/// A colour whose channels are read back as the 5-bit values a GBA palette
/// holds and expanded again the way mGBA does it, `(v << 3) | (v >> 2)` — the
/// convention the oracle's ROM screenshots carry through a blend, where the
/// port's own art carries gbagfx's `v * 255 / 31` (M866).
#[inline(always)]
pub(crate) fn expand5(c: Rgba) -> Rgba {
    #[inline(always)]
    fn e(v: u8) -> u8 {
        // Exact division by 255 without software `__aeabi_uidiv`:
        // `((v * 31 + 127) * 0x8081) >> 23 == (v * 31 + 127) / 255` for all `v in 0..=255`.
        let v5 = (((v as u32 * 31 + 127) * 0x8081) >> 23) & 0x1F;
        ((v5 << 3) | (v5 >> 2)) as u8
    }
    Rgba::new(e(c.r), e(c.g), e(c.b), c.a)
}

/// The OAM affine matrix `ObjAffineSet` leaves for a sprite's rotation (BIOS
/// SWI 0Fh): `(cos, -sin, sin, cos) * scale / 0x100`, the ROM's own sine table
/// (`trig.c`'s gSineTable) indexed by the rotation's *high* byte — the
/// hardware only ever reads `rot >> 8`, so 256 quarter-percent-free buckets of
/// 1.41° are the whole resolution.  `scale` is 8.8 (`0x100` = 1:1).
pub(super) fn obj_affine_matrix(rot: u16) -> (i32, i32, i32, i32) {
    let table = firered_data::trig::sine_table();
    let index = (rot >> 8) as usize & 0xFF;
    let sin = table[index] as i32;
    let cos = table[(index + 64) & 0xFF] as i32;
    let scale = 0x100;
    (
        (cos * scale) >> 8,
        (-sin * scale) >> 8,
        (sin * scale) >> 8,
        (cos * scale) >> 8,
    )
}

/// `SetSpriteRotScale(sprite, scale, scale, rot)`'s matrix: the rotation above
/// composed with `ConvertScaleParam`'s `0x10000 / scale`.  A uniform scale
/// commutes with the rotation, so this is the BIOS's own product whatever the
/// order it does the two in — and at `rot >> 8 == 0` it is exactly the `pa` the
/// scale-only blit used (`(256 * pa) >> 8 == pa`), which is what keeps the
/// frozen frames frozen (M1029).
pub(super) fn mon_affine_matrix(scale: i32, rot: u16) -> (i32, i32, i32, i32) {
    let (a, b, c, d) = obj_affine_matrix(rot);
    let pa = 65_536 / scale.max(1);
    ((a * pa) >> 8, (b * pa) >> 8, (c * pa) >> 8, (d * pa) >> 8)
}

/// Particle colour keyed by the loadspritegfx tag.  Exact per-tag palettes
/// are a documented gap; well-known tag ranges get thematic colours and the
/// tail falls back to a soft white.
pub(super) fn move_anim_tag_color(tag: i32) -> Rgba {
    let t = tag - 10000;
    if t == 135 {
        return Rgba::rgb(0xF8, 0xE0, 0xA0); // ANIM_TAG_IMPACT
    }
    match t {
        12..=33 => Rgba::rgb(0xF8, 0x58, 0x38),   // fire family
        34..=57 => Rgba::rgb(0x70, 0xC0, 0xF8),   // water/ice family
        58..=77 => Rgba::rgb(0x88, 0xD8, 0x60),   // grass family
        78..=97 => Rgba::rgb(0xF8, 0xD8, 0x58),   // electric family
        _ => Rgba::rgb(0xE8, 0xE8, 0xC0),
    }
}

/// Role Play's extra white OBJ samples its full 64x64 mask through ObjAffineSet's
/// direct Q8 matrix. Double-size limits the destination canvas to 128x128.
/// Semi-transparent OBJ reads the BG below the entire OBJ layer.
pub(crate) struct MinimizeOccluder<'a> {pub rank:i32,pub origin:(i32,i32),pub matrix:i32,pub art:&'a[u8]}

/// The clone's OBJ reads its actor's tile and palette. The PPU blends
/// against the highest visible BG, including a picture transferred by monbg.
pub(crate) fn draw_mon_trace(
    fb: &mut FrameBuffer, anim: &crate::move_anim::MoveAnim<'_>,
    trace: crate::move_anim::TracePicture, origin: (i32, i32), art: &[u8], bg: &FrameBuffer,
) {
    draw_mon_trace_src(fb, anim, trace, origin, MonArt::Rgba(art), bg);
}

pub(crate) fn draw_mon_trace_src(
    fb: &mut FrameBuffer,
    anim: &crate::move_anim::MoveAnim<'_>,
    trace: crate::move_anim::TracePicture,
    origin: (i32, i32),
    art: MonArt<'_>,
    bg: &FrameBuffer,
) {
    let (cx, cy) = (origin.0 + 32 + trace.offset[0], origin.1 + 32 + trace.offset[1]);
    let matrix = anim.drawn_picture_matrix(trace.actor).unwrap_or_else(|| {
        let scale = anim.drawn_battler_matrix(trace.actor);
        anim.drawn_battler_rotation(trace.actor).map_or((scale, 0, 0, scale),
            |rot| mon_affine_matrix(256, rot as u16))
    });
    let alpha = anim.alpha_blend();
    for dy in -32..32 {
        let y = cy + dy;
        if !(0..112).contains(&y) { continue; }
        for dx in -32..32 {
            let x = cx + dx;
            if !(0..240).contains(&x) { continue; }
            let u = 32 + ((matrix.0 * dx + matrix.1 * dy) >> 8);
            let v = 32 + ((matrix.2 * dx + matrix.3 * dy) >> 8);
            if !(0..64).contains(&u) || !(0..64).contains(&v) { continue; }
            let pixel = art.pixel_at(u as usize, v as usize);
            if pixel[3] == 0 { continue; }
            let mut color = anim.mon_palette_pixel(Rgba::rgb(pixel[0], pixel[1], pixel[2]), trace.actor);
            if let Some((eva, evb)) = alpha {
                let under = expand5(bg.get_pixel(x as u32, y as u32).unwrap());
                let source = expand5(color);
                let channel = |s, d| blend_alpha(s, d, u32::from(eva.min(16)), u32::from(evb.min(16)));
                color = Rgba::rgb(channel(source.r, under.r), channel(source.g, under.g), channel(source.b, under.b));
            }
            fb.set_pixel(x as u32, y as u32, color);
        }
    }
}

/// Only the top OBJ contributes: blend its clone against BG, not another OBJ.
pub(crate) fn draw_minimize_clones(fb:&mut FrameBuffer,anim:&crate::move_anim::MoveAnim<'_>,origin:(i32,i32),art:&[u8],background:&[u8],blockers:&[MinimizeOccluder<'_>]) {
    let Some(view)=anim.drawn_minimize() else {return;};
    let (eva,evb)=anim.alpha_blend().unwrap_or((10,8));
    let mut clones:Vec<_>=view.clones.iter().collect();clones.sort_by_key(|c|std::cmp::Reverse((c.subpriority,c.serial)));
    for c in clones {
        let cx=origin.0+32+c.offset[0];let cy=origin.1+32+c.offset[1];let rank=512+c.subpriority;
        for dy in -32..32 {for dx in -32..32 {
            let sx=32+((dx*c.matrix)>>8);let sy=32+((dy*c.matrix)>>8);
            if !(0..64).contains(&sx)||!(0..64).contains(&sy)||art[((sy*64+sx)*4+3) as usize]==0 {continue;}
            let x=cx+dx;let y=cy+dy;if !(0..240).contains(&x)||!(0..112).contains(&y) {continue;}
            if blockers.iter().any(|b| {
                if b.rank>rank {return false;}
                let sx=32+(((x-b.origin.0-32)*b.matrix)>>8);let sy=32+(((y-b.origin.1-32)*b.matrix)>>8);
                (0..64).contains(&sx)&&(0..64).contains(&sy)&&b.art[((sy*64+sx)*4+3) as usize]!=0
            }) {continue;}
            let i=((sy*64+sx)*4) as usize;let c=expand5(anim.mon_palette_pixel(Rgba::rgb(art[i],art[i+1],art[i+2]),view.actor));
            let o=((y*240+x)*4) as usize;let dst=expand5(Rgba::rgb(background[o],background[o+1],background[o+2]));
            fb.set_pixel(x as u32,y as u32,Rgba::rgb(blend_alpha(c.r,dst.r,eva as u32,evb as u32),blend_alpha(c.g,dst.g,eva as u32,evb as u32),blend_alpha(c.b,dst.b,eva as u32,evb as u32)));
        }}
    }
}

/// BG1 is visible only inside the nontransparent OBJ-window sprite copy.
pub(crate) fn draw_picture_window(fb:&mut FrameBuffer,anim:&crate::move_anim::MoveAnim<'_>,mask:crate::move_anim::PictureWindow,origin:(i32,i32),art:&[u8],occluder:Option<(i32,i32,&[u8])>) {
    draw_picture_window_src(fb, anim, mask, origin, MonArt::Rgba(art), occluder);
}

pub(crate) fn draw_picture_window_src(
    fb: &mut FrameBuffer,
    anim: &crate::move_anim::MoveAnim<'_>,
    mask: crate::move_anim::PictureWindow,
    origin: (i32, i32),
    art: MonArt<'_>,
    occluder: Option<(i32, i32, &[u8])>,
) {
    use crate::move_anim::PictureWindow;
    for py in 0..64usize {for px in 0..64usize {
        if art.pixel_at(px, py)[3]==0 {continue;}
        let x=origin.0+px as i32;let y=origin.1+py as i32;
        if !(0..240).contains(&x) || !(0..112).contains(&y) {continue;}
        if let Some((ox,oy,other))=occluder {
            let sx=x-ox;let sy=y-oy;
            if (0..64).contains(&sx) && (0..64).contains(&sy) && other[((sy*64+sx)*4+3) as usize]!=0 {continue;}
        }
        let (color, eva, evb) = match mask {
            PictureWindow::Stats(stat) => {
                if let Some(color) = anim.stat_mask_color(&stat, x, y) {
                    blend_pixel(fb, x, y, color, u32::from(stat.alpha), None);
                }
                continue;
            }
            PictureWindow::Metal(metal) => (metal.color(x, y), 8, 12),
            PictureWindow::Cure(cure) => {
                let alpha = u32::from(cure.alpha());
                (cure.color(x, y), alpha, 16 - alpha)
            }
        };
        if let Some(src) = color {
            let dst = expand5(fb.get_pixel(x as u32, y as u32).unwrap());
            fb.set_pixel(x as u32, y as u32, Rgba::rgb(
                blend_alpha(src.r, dst.r, eva, evb),
                blend_alpha(src.g, dst.g, eva, evb),
                blend_alpha(src.b, dst.b, eva, evb)));
        }
    }}
}

pub(crate) fn draw_role_play_silhouette(fb: &mut FrameBuffer, alpha_blend: Option<(u8, u8)>, picture: &crate::move_anim::RolePlaySilhouette, background: &[u8]) {
    let icons=firered_data::IconDb::shared();
    let decoded;
    let packed = if cfg!(target_os = "none") {
        if picture.back {
            icons.back_packed(&picture.species, 0)
        } else {
            icons.front_packed(&picture.species, 0)
        }
    } else {
        None
    };
    let art: MonArt<'_> = if let Some(packed) = packed {
        MonArt::Packed(packed)
    } else {
        decoded = if picture.back {
            icons.back_for(&picture.species, 0).map(std::borrow::Cow::Borrowed)
        } else {
            icons.front_for(&picture.species, 0)
        };
        let Some(ref slice) = decoded else { return; };
        MonArt::Rgba(slice)
    };
    let half=if picture.double_size {64} else {32};
    let (eva, evb) = if picture.white_only {
        (u32::from(picture.alpha), 16u32.saturating_sub(u32::from(picture.alpha)))
    } else {
        alpha_blend.map(|(a, b)| (u32::from(a), u32::from(b))).unwrap_or((u32::from(picture.alpha), 16u32.saturating_sub(u32::from(picture.alpha))))
    };
    for dy in -half..half {for dx in -half..half {
        let sx=32+((dx*picture.x_scale)>>8);let sy=32+((dy*picture.y_scale)>>8);
        if !(0..64).contains(&sx) || !(0..64).contains(&sy) {continue;}
        let p = art.pixel_at(sx as usize, sy as usize);
        if p[3]==0 {continue;}
        let (x, y) = (picture.x + dx, picture.y + dy);
        if !(0..240).contains(&x) || !(0..112).contains(&y) {continue;}
        let src = if picture.white_only { Rgba::WHITE } else { Rgba::rgb(p[0], p[1], p[2]) };
        let bi = ((y as usize) * 240 + (x as usize)) * 4;
        let dst = expand5(Rgba::rgb(background[bi], background[bi + 1], background[bi + 2]));
        let src5 = expand5(src);
        fb.set_pixel(x as u32, y as u32, Rgba::rgb(
            blend_alpha(src5.r, dst.r, eva, evb),
            blend_alpha(src5.g, dst.g, eva, evb),
            blend_alpha(src5.b, dst.b, eva, evb),
        ));
    }}
}

pub(crate) fn draw_mon_bg_copy(fb: &mut FrameBuffer,anim: &crate::move_anim::MoveAnim<'_>,copy:&crate::move_anim::MonBgCopy,art:&[u8]) {
    draw_mon_bg_copy_src_clipped(fb, anim, copy, MonArt::Rgba(art), SCREEN_H);
}

pub(crate) fn draw_mon_bg_copy_clipped(fb: &mut FrameBuffer,anim: &crate::move_anim::MoveAnim<'_>,copy:&crate::move_anim::MonBgCopy,art:&[u8], y_limit: i32) {
    draw_mon_bg_copy_src_clipped(fb, anim, copy, MonArt::Rgba(art), y_limit);
}

pub(crate) fn draw_mon_bg_copy_src(
    fb: &mut FrameBuffer,
    anim: &crate::move_anim::MoveAnim<'_>,
    copy: &crate::move_anim::MonBgCopy,
    art: MonArt<'_>,
) {
    draw_mon_bg_copy_src_clipped(fb, anim, copy, art, SCREEN_H);
}

pub(crate) fn draw_mon_bg_copy_src_clipped(
    fb: &mut FrameBuffer,
    anim: &crate::move_anim::MoveAnim<'_>,
    copy: &crate::move_anim::MonBgCopy,
    art: MonArt<'_>,
    y_limit: i32,
) {
    let y_lim = y_limit.min(SCREEN_H);
    let [dx,dy]=copy.offset;
    if let Some(view)=anim.drawn_castform().filter(|v|v.actor==copy.id && v.mosaic>0) {
        let size=i32::from(view.mosaic)+1;
        let (ox,oy)=(copy.x+dx-32,copy.y+dy-32);
        // BG mosaic samples on screen-space multiples, including transparent
        // pixels and blocks which extend past the original 64x64 picture.
        for y in 0..y_lim {for x in 0..240i32 {
            let sx=x-x.rem_euclid(size)-ox;let sy=y-y.rem_euclid(size)-oy;
            if !(0..64).contains(&sx) || !(0..64).contains(&sy) {continue;}
            let p=art.pixel_at(sx as usize, sy as usize);
            if p[3]!=0 {fb.set_pixel(x as u32,y as u32,anim.mon_bg_pixel(Rgba::new(p[0],p[1],p[2],p[3]),copy));}
        }}
        return;
    }
    if anim.has_extrasensory_scanline() {
        let (ox, oy) = (copy.x + dx - 32, copy.y + dy - 32);
        for y in 0..112i32.min(y_lim) {
            let sdx = anim.extrasensory_scanline_dx(y);
            let sy = y - oy;
            if !(0..64).contains(&sy) { continue; }
            for x in 0..240i32 {
                let sx = x + sdx - ox;
                if !(0..64).contains(&sx) { continue; }
                let p = art.pixel_at(sx as usize, sy as usize);
                if p[3] != 0 {
                    fb.set_pixel(x as u32, y as u32, anim.mon_bg_pixel(Rgba::new(p[0], p[1], p[2], p[3]), copy));
                }
            }
        }
        return;
    }
    let ox = copy.x + dx - 32;
    let oy = copy.y + dy - 32;
    for sy in 0..64usize {
        let py = oy + sy as i32;
        if !(0..y_lim).contains(&py) {
            continue;
        }
        for sx in 0..64usize {
            let px = ox + sx as i32;
            if !(0..SCREEN_W).contains(&px) {
                continue;
            }
            let p = art.pixel_at(sx, sy);
            if p[3] != 0 {
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    anim.mon_bg_pixel(Rgba::new(p[0], p[1], p[2], p[3]), copy),
                );
            }
        }
    }
}
