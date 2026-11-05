//! Healthbox for single battles and field menus.

use super::*;

/// The enemy healthbox's art top-left in a single battle: centre (44, 30) minus
/// the sprite's centre-to-corner vector (-32, -16)
/// (InitBattlerHealthboxCoords, battle_interface.c:733).
pub(super) const OPPONENT_BOX: (i32, i32) = (12, 14);

/// The player's box art lands one pixel lower than the sprite maths suggests:
/// sliding the art over the ROM's battle frame picks (126, 73) as the best
/// match (70.8% of its opaque pixels, the rest covered by the nickname, level
/// and HP bar).
pub(super) const PLAYER_BOX: (i32, i32) = (126, 73);

/// The player's-side bounce (battle_main.c DoBounceEffect, driven from
/// HandleInputChooseAction while the action menu is up): both the healthbox
/// and the mon sprite ride a sine with `sDelta = 7` and amplitude 1, the mon's
/// index starting at 192 (`-1`, so its first frame is the base position) and
/// the box's at 128 (`0`, so it starts one pixel down). `y2 = Sin(index, 1) + 1`
/// — a 1-px bob with a 256/7-frame period. A double battle's action menu runs
/// the same bounce for whichever battler is being commanded.
pub(crate) fn bounce_index(t: u32, is_mon: bool) -> i32 {
    let start = if is_mon { 192 } else { 128 };
    (start + 7 * t as i32).rem_euclid(256)
}

/// How far a healthbox is pushed off-screen before its send-out. The ROM
/// creates the boxes invisible and only shows them with the send-out
/// (`SetHealthboxSpriteVisible`); this port has no per-sprite visibility, so it
/// parks them just past their own edge of the screen instead — the pixels are
/// the same as invisible.
pub(super) fn box_off_dx(is_opponent: bool) -> i32 {
    if is_opponent {
        -(OPPONENT_BOX.0 + firered_data::battle_bg::HEALTHBOX_W as i32)
    } else {
        SCREEN_W - PLAYER_BOX.0
    }
}

/// The ROM's HP bar: a 48-pixel, six-tile strip drawn from the healthbox
/// element art, where tile `k` of an element is one bar tile filled `k`
/// pixels from the left (src/battle_interface.c MoveBattleBarGraphically).
/// The fill level picks the element (green > 50%, yellow > 20%, red else).
pub(crate) fn draw_hp_bar(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    w: i32,
    hp: u16,
    max: u16,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    draw_hp_bar_with_pixels(fb,x,y,w,hp,max,None,flash,mix);
}

pub(crate) fn draw_hp_bar_with_pixels(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    w: i32,
    hp: u16,
    max: u16,
    filled_override:Option<u16>,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let filled=filled_override.map(i32::from).unwrap_or_else(|| {
        if max==0 {0} else {let n=(w as u32*hp as u32/max as u32) as i32;if n==0 && hp>0 {1}else{n}}
    });
    let element_name = if filled > w*50/100 {
        "hp_bar_green"
    } else if filled > w*20/100 {
        "hp_bar_yellow"
    } else {
        "hp_bar_red"
    };
    let Some(element) = firered_data::battle_bg::element(element_name) else {
        // Asset missing: keep a plain bar so the screen still reads.
        let color = if filled > w*50/100 {
            Rgba::rgb(0x30, 0xD8, 0x30)
        } else if filled > w*20/100 {
            Rgba::rgb(0xF8, 0xC0, 0x30)
        } else {
            Rgba::rgb(0xF8, 0x30, 0x30)
        };
        for px in x..x + w {
            for py in y..y + 8 {
                fb.set_pixel(px as u32, py as u32, mix(if px - x < filled {
                    color
                } else {
                    Rgba::rgb(0x80, 0x80, 0x80)
                }));
            }
        }
        return;
    };
    // Tiles are 8x8; the bar is a whole number of them. `CalcBarFilledPixels`
    // counts `currValue * totalPixels / maxValue` in integers, with its floor
    // for a bar that is not empty but has no whole pixel yet.
    let tiles = (w / 8).max(1);
    for t in 0..tiles {
        let tile_fill = (filled - t * 8).clamp(0, 8) as usize;
        let tile = element.tile(tile_fill);
        for py in 0..8i32 {
            for px in 0..8i32 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    (x + t * 8 + px) as u32,
                    (y + py) as u32,
                    mix(expand5(flash_px(&tile[i..i + 4], flash))),
                );
            }
        }
    }
}

pub(super) fn draw_cursor_runs(fb: &mut FrameBuffer, x: i32, y: i32, arrow: Rgba, shadow: Rgba, runs: &[i32]) {
    for (dx, dy, c) in [(1, 1, shadow), (0, 0, arrow)] {
        for (row, run) in runs.iter().enumerate() {
            for dxx in 0..*run {
                let (px, py) = (x + dxx + dx, y + row as i32 + dy);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, c);
                }
            }
        }
    }
}

/// Blit an 8x8-tile element strip at (x, y), tiles left to right.
/// One element-tile pixel with the level-up flash applied: the ROM blends the
/// healthbox palette in place, so every strip drawn from it — the HP bar's
/// frame, the exp bar's, the badge's — moves with it.
pub(super) fn flash_px(px: &[u8], flash: Option<u8>) -> Rgba {
    let mut c = [px[0], px[1], px[2]];
    if let Some(coeff) = flash {
        if c == LEVEL_FLASH_BASE {
            for k in 0..3 {
                c[k] = blend5(c[k], LevelFlash::TARGET[k], coeff);
            }
        }
    }
    Rgba::new(c[0], c[1], c[2], 255)
}

pub(crate) fn blit_element(fb: &mut FrameBuffer, name: &str, x: i32, y: i32, flash: Option<u8>) {
    blit_element_faded(fb, name, x, y, flash, |c| c)
}

/// `blit_element` with a palette fade's own coefficient (M862): the HUD's
/// labels and bars are objects in the ROM, so they carry the OBJ half.
pub(crate) fn healthbox_has_major_status(status:&StatusCondition)->bool {
    matches!(status,StatusCondition::Sleep(_)|StatusCondition::Poison|StatusCondition::Burn|StatusCondition::Freeze|StatusCondition::Paralysis)
}

/// UpdateStatusIconInHealthbox replaces the label's first tile with
/// transparent pixels and its second with the original left border when
/// statused in opponent singles or either side's doubles.
pub(crate) fn draw_healthbar_label(fb:&mut FrameBuffer,x:i32,y:i32,replace_hp:bool,flash:Option<u8>,mix:impl Fn(Rgba)->Rgba) {
    if replace_hp {blit_element_faded(fb,"hp_bar_left_border",x+8,y,flash,mix);}
    else {blit_element_faded(fb,"hp_bar_hp_text",x,y,flash,mix);}
}

pub(crate) fn blit_element_faded(
    fb: &mut FrameBuffer,
    name: &str,
    x: i32,
    y: i32,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let Some(element) = firered_data::battle_bg::element(name) else { return };
    for t in 0..element.tiles() {
        let tile = element.tile(t);
        for py in 0..8i32 {
            for px in 0..8i32 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] == 0 {
                    continue;
                }
                let dx = x + t as i32 * 8 + px;
                let dy = y + py;
                if (0..SCREEN_W).contains(&dx) && (0..SCREEN_H).contains(&dy) {
                    fb.set_pixel(dx as u32, dy as u32, mix(flash_px(&tile[i..i + 4], flash)));
                }
            }
        }
    }
}

/// The player's EXP bar (singles only — `UpdateHealthboxAttribute` skips
/// HEALTHBOX_EXP_BAR whenever `IsDoubleBattle()`, and both doubles healthboxes
/// are drawn without a strip): 64 px = 8 tiles of the `exp_bar` element, each
/// tile the segment filled k pixels from the left (B_EXPBAR_NUM_TILES,
/// UpdateHealthboxAttribute's HEALTHBOX_EXP_BAR). `filled_px` is what
/// `CalcBarFilledPixels` worked out — the record's own fill at rest
/// (`exp_bar_rest_pixels`) or the running bar's (`ExpBar::filled_pixels`).
pub(crate) fn draw_exp_bar(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    w: i32,
    filled_px: i32,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let Some(element) = firered_data::battle_bg::element("exp_bar") else { return };
    let tiles = (w / 8).max(1);
    for t in 0..tiles {
        let fill = (filled_px - t * 8).clamp(0, 8) as usize;
        let tile = element.tile(fill.min(element.tiles() - 1));
        for py in 0..8i32 {
            for px in 0..8i32 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] == 0 {
                    continue;
                }
                let dx = x + t * 8 + px;
                let dy = y + py;
                if (0..SCREEN_W).contains(&dx) && (0..SCREEN_H).contains(&dy) {
                    fb.set_pixel(dx as u32, dy as u32, mix(flash_px(&tile[i..i + 4], flash)));
                }
            }
        }
    }
}

/// Blit a healthbox element strip (status badge, 24x8) at (x, y).
pub(crate) fn draw_status_badge(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    status: &firered_data::StatusCondition,
) {
    draw_status_badge_faded(fb, x, y, status, |c| c)
}

/// `draw_status_badge` under a palette fade (M862): the badge is drawn into
/// the healthbox sprite in the ROM, so it carries the OBJ half. (The unit test
/// that caught this one has a *sleeping* foe — the registration capture's own
/// battle has no status, so the dex comparison could not see it.)
pub(crate) fn draw_status_badge_faded(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    status: &firered_data::StatusCondition,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let Some(badge) = firered_data::battle_bg::status_badge(status) else { return };
    let tiles = badge.tiles();
    for t in 0..tiles {
        let tile = badge.tile(t);
        for py in 0..8i32 {
            for px in 0..8i32 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] == 0 {
                    continue;
                }
                let dx = x + t as i32 * 8 + px;
                let dy = y + py;
                if (0..SCREEN_W).contains(&dx) && (0..SCREEN_H).contains(&dy) {
                    fb.set_pixel(
                        dx as u32,
                        dy as u32,
                        mix(Rgba::new(tile[i], tile[i + 1], tile[i + 2], 255)),
                    );
                }
            }
        }
    }
}
