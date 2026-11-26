//! Trainer card for single battles and field menus.

use super::*;

/// One keypad icon (`DrawKeypadIcon`), the way the text printer blits it: the
/// glyph tile's own pixels, palette index 0 left alone and every other index
/// taken through the window's palette the way the hardware would — the sheet
/// uses more than the two text colours (the D-pad's centre pixel is slot 4 of
/// the band palette, a red).
pub(crate) fn draw_keypad_icon(fb: &mut FrameBuffer, id: usize, x: i32, y: i32, pal: &[[u8; 3]]) {
    let (_, w, h) = firered_data::font::KEYPAD_ICON_SIZES[id];
    for gy in 0..h as usize {
        for gx in 0..w as usize {
            let Some(v) = firered_data::font::keypad_icon_pixel(id, gx, gy) else {
                continue;
            };
            if v == 0 {
                continue;
            }
            let p = pal[v as usize & 0xF];
            fb.set_pixel(
                (x + gx as i32) as u32,
                (y + gy as i32) as u32,
                Rgba::rgb(p[0], p[1], p[2]),
            );
        }
    }
}

/// The TRAINER CARD's front (src/trainer_card.c). The card is three BG
/// layers under one window: BG2 carries the screen background and BG0 the
/// card body — both drawn from `gKantoTrainerCard_Gfx` with the star-count
/// palette in banks 0..2 (`sKantoTrainerCardPals`, `:1490`) — and BG1's
/// window 1 (tile (1,1), 27x18, palette 15) carries the text, printed at the
/// source's own coordinates (`sTrainerCardFrontNameXPositions[FRLG]` = 20/29,
/// the id at 142/10, MONEY at 20/56, POKéDEX at 20/72 and TIME at 20/88, all
/// window-relative). The badge window on BG3 is left clear while no badge is
/// won, exactly as `SetTrainerCardBgsAndPals` leaves it.
/// Back-page assets use the original tilemap and sticker tile/palette indices.
pub(crate) fn draw_trainer_card_photo(fb:&mut FrameBuffer,photo:&[(String,u32,bool)],tint:u16,icons:&firered_data::IconDb) {
    for (slot,(species,personality,egg)) in photo.iter().take(6).enumerate() {
        let pixels=if *egg {firered_data::IconDb::egg_icon()}else{icons.icon_frame_for(species,*personality,0,false)};
        let Some(pixels)=pixels else {continue;};
        for (i,pixel) in pixels.chunks_exact(4).take(1024).enumerate() {
            if pixel[3]==0 {continue;}
            let mut rgb=[pixel[0],pixel[1],pixel[2]];
            if (1..=3).contains(&tint) {
                let gray=((rgb[0] as u32>>3)*76+(rgb[1] as u32>>3)*151+(rgb[2] as u32>>3)*29)>>8;
                let tones=match tint {1=>[0,0,0],2=>[500,330,310],_=>[307,256,240]};
                for channel in 0..3 {let value=((tones[channel]*gray)>>8).min(31) as u8;rgb[channel]=(value<<3)|(value>>2);}
            }
            fb.set_pixel((24+slot*32+i%32) as u32,(120+i/32) as u32,Rgba::rgb(rgb[0],rgb[1],rgb[2]));
        }
    }
}

pub(crate) fn trainer_card_tile_images<'a>(assets:Option<&'a firered_data::studio_graphics::PreviewSprites>,female:bool,stars:usize)->[Option<&'a [u8]>;3] {
    std::array::from_fn(|bank| {
        let target=if female&&bank==1 {"FEMALE_1".into()} else {format!("{}_{}",["BLUE","GREEN","BRONZE","SILVER","GOLD"][stars.min(4)],bank)};
        match assets {Some(draft)=>draft.image("trainer_card_tiles",&target,0),None=>firered_data::studio_graphics::image("trainer_card_tiles",&target,0)}
    })
}

pub(crate) fn draw_trainer_card_back(
    fb: &mut FrameBuffer, name: &str, female: bool,
    stickers: [u16; 3], stats: &firered_data::game_stats::GameStats,
) {
    draw_trainer_card_back_with_assets(fb,name,female,stickers,stats,None);
}

pub(crate) fn draw_trainer_card_back_with_assets(
    fb: &mut FrameBuffer,name:&str,female:bool,stickers:[u16;3],
    stats:&firered_data::game_stats::GameStats,assets:Option<&firered_data::studio_graphics::PreviewSprites>,
) {
    draw_trainer_card_back_with_layout(fb,name,female,stickers,stats,assets,None);
}

pub(crate) fn draw_trainer_card_back_with_layout(
    fb: &mut FrameBuffer,name:&str,female:bool,stickers:[u16;3],
    stats:&firered_data::game_stats::GameStats,assets:Option<&firered_data::studio_graphics::PreviewSprites>,
    layout:Option<&crate::studio_ui::CardLayout>,
) {
    use firered_data::trainer_card_gen as card;
    let tile_images=trainer_card_tile_images(assets,female,0);
    let background=crate::studio_ui::card_tilemap("background",card::CARD_BG,layout);
    let back=crate::studio_ui::card_tilemap("back",card::CARD_BACK,layout);
    for map in [background.as_ref(),back.as_ref()] {
        for (cell, raw) in map.chunks_exact(2).enumerate() {
            let entry=u16::from_le_bytes([raw[0],raw[1]]);
            let tile=(entry&1023) as usize;let bank=(entry>>12) as usize;
            let Some(bytes)=card::CARD_TILES.get(tile*32..tile*32+32) else {continue;};
            for y in 0..8usize {for x in 0..8usize {
                let sx=if entry&1024!=0 {7-x}else{x};let sy=if entry&2048!=0 {7-y}else{y};
                if let Some(image)=tile_images.get(bank).copied().flatten() {
                    let i=((tile/16*8+sy)*128+tile%16*8+sx)*4;
                    let pixel=&image[i..i+4];
                    if pixel[3]!=0 {fb.set_pixel((cell%30*8+x) as u32,(cell/30*8+y) as u32,Rgba::rgb(pixel[0],pixel[1],pixel[2]));}
                    continue;
                }
                let byte=bytes[sy*4+sx/2];let color=if sx%2==0 {byte>>4}else{byte&15};
                if color==0 {continue;}
                let palette=if female&&bank==1 {5*48}else{bank*16};
                if let Some(c)=card::CARD_PALETTES.get(palette+color as usize) {
                    fb.set_pixel((cell%30*8+x) as u32,(cell/30*8+y) as u32,Rgba::rgb(c[0],c[1],c[2]));
                }
            }}
        }
    }
    // PrintStickersOnCard: each motif occupies four consecutive tiles;
    // types sit at tile x=2,5,8 and y=2. Zero means no earned sticker.
    for (kind,tier) in stickers.into_iter().enumerate() {
        let Some(pal)=tier.checked_sub(1).and_then(|i|card::CARD_STICKER_PALETTES.get(i as usize)) else {continue;};
        let target=format!("{}_{}",["HOF","EGG","LINK_WIN"][kind],tier);
        let replacement=match assets {Some(draft)=>draft.image("trainer_card_sticker",&target,0),None=>firered_data::studio_graphics::image("trainer_card_sticker",&target,0)};
        if let Some(pixels)=replacement {
            for (i,pixel) in pixels.chunks_exact(4).enumerate(){if pixel[3]!=0{fb.set_pixel((16+kind*24+i%16) as u32,(16+i/16) as u32,Rgba::rgb(pixel[0],pixel[1],pixel[2]));}}
            continue;
        }
        for y in 0..16usize {for x in 0..16usize {
            let tile=kind*4+(y/8)*2+x/8;
            let byte=card::CARD_STICKERS[tile*32+(y%8)*4+(x%8)/2];
            let color=if x%2==0 {byte>>4}else{byte&15};
            if color==0 {continue;}let o=color as usize*3;
            fb.set_pixel((16+kind*24+x) as u32,(16+y) as u32,Rgba::rgb(pal[o],pal[o+1],pal[o+2]));
        }}
    }
    let pal=&firered_data::pokedex_gen::DEX_PALETTE[15*16..16*16];
    let ink=Rgba::rgb(pal[2][0],pal[2][1],pal[2][2]);let shadow=Rgba::rgb(pal[3][0],pal[3][1],pal[3][2]);
    let name=if name.is_empty() {"RED"} else {name};
    let (name_x,name_y)=crate::studio_ui::card_position("back_name",146,19,layout);
    draw_text_shadow_ls(fb,name_x,name_y,name,ink,shadow,0);
    let red=Rgba::rgb(pal[4][0],pal[4][1],pal[4][2]);let pale=Rgba::rgb(pal[5][0],pal[5][1],pal[5][2]);
    let mut line=|key:&str,label:&str,value:String,y:i32,x:i32| {
        let (left,top)=crate::studio_ui::card_position(key,18,y+8,layout);
        draw_text_shadow_ls(fb,left,top,label,ink,shadow,0);
        draw_text_shadow_ls(fb,x+8+left-18,top,&value,red,pale,0);
    };
    let debut=stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME");
    if debut!=0 {
        let (hours,minutes,seconds)=if debut>>16>999 {(999,59,59)}else{(debut>>16,(debut>>8)&255,debut&255)};
        line("back_hof","HALL OF FAME DEBUT",format!("{hours:3}:{minutes:02}:{seconds:02}"),35,164);
    }
    for (key,stat,label,y) in [("back_trades","GAME_STAT_POKEMON_TRADES","POKéMON TRADES",67),("back_union","GAME_STAT_NUM_UNION_ROOM_BATTLES","UNION TRADES & BATTLES",83),("back_berry","GAME_STAT_BERRY_CRUSH_POINTS","BERRY CRUSH",99)] {
        let count=stats.get(stat).min(65535);if count>0 {line(key,label,format!("{count:5}"),y,186);}
    }
    let wins=stats.get("GAME_STAT_LINK_BATTLE_WINS").min(9999);let losses=stats.get("GAME_STAT_LINK_BATTLE_LOSSES").min(9999);
    if wins+losses>0 {
        let (left,top)=crate::studio_ui::card_position("back_links",18,59,layout);
        draw_text_shadow_ls(fb,18+left-18,top,"LINK BATTLES",ink,shadow,0);
        draw_text_shadow_ls(fb,138+left-18,top,"W:",ink,shadow,0);draw_text_shadow_ls(fb,186+left-18,top,"L:",ink,shadow,0);
        draw_text_shadow_ls(fb,152+left-18,top,&format!("{wins:4}"),red,pale,0);draw_text_shadow_ls(fb,200+left-18,top,&format!("{losses:4}"),red,pale,0);
    }
}

pub(crate) fn draw_trainer_card(
    fb: &mut FrameBuffer, name: &str, trainer_id: u32, money: u32,
    play_hours: u16, play_minutes: u16, caught: usize, has_dex: bool,
    female: bool, stars: usize, defeated: &[String], age: u32,
) {
    draw_trainer_card_with_assets(fb,name,trainer_id,money,play_hours,play_minutes,caught,has_dex,female,stars,defeated,age,None);
}

pub(crate) fn draw_trainer_card_with_assets(
    fb: &mut FrameBuffer,
    name: &str,
    trainer_id: u32,
    money: u32,
    play_hours: u16,
    play_minutes: u16,
    caught: usize,
    has_dex: bool,
    female: bool,
    stars: usize,
    defeated: &[String],
    // The screen's own frame clock: `BlinkTimeColon` toggles the TIME
    // separator's visibility every 61 frames (`++timer > 60`,
    // src/trainer_card.c:1611).
    age: u32,
    assets: Option<&firered_data::studio_graphics::PreviewSprites>,
) {
    draw_trainer_card_with_layout(fb,name,trainer_id,money,play_hours,play_minutes,caught,has_dex,female,stars,defeated,age,assets,None);
}

pub(crate) fn draw_trainer_card_with_layout(
    fb: &mut FrameBuffer,
    name: &str,
    trainer_id: u32,
    money: u32,
    play_hours: u16,
    play_minutes: u16,
    caught: usize,
    has_dex: bool,
    female: bool,
    stars: usize,
    defeated: &[String],
    // The screen's own frame clock: `BlinkTimeColon` toggles the TIME
    // separator's visibility every 61 frames (`++timer > 60`,
    // src/trainer_card.c:1611).
    age: u32,
    assets: Option<&firered_data::studio_graphics::PreviewSprites>,
    layout:Option<&crate::studio_ui::CardLayout>,
) {
    use firered_data::trainer_card_gen as card;
    // The card's 48 colours (three banks) + the female background override of
    // bank 1.
    let pal_variant = stars.min(4);
    // Banks 0..2 are the card's own (`sKantoTrainerCardPals[stars]`, 48
    // colours); the card's art also references bank 3 (the badges' palette,
    // `BG_PLTT_ID(3)`) and bank 4 (the star's, `:1498/1507`), so the draw
    // table carries all five.
    let mut pal = [[0u8; 3]; 80];
    for (i, slot) in pal[0..48].iter_mut().enumerate() {
        *slot = card::CARD_PALETTES[pal_variant * 48 + i];
    }
    if female {
        for i in 0..16 {
            pal[16 + i] = card::CARD_PALETTES[5 * 48 + i];
        }
    }
    for i in 0..16 {
        let o = i * 3;
        pal[48 + i] = [card::CARD_BADGES_PAL[o], card::CARD_BADGES_PAL[o + 1], card::CARD_BADGES_PAL[o + 2]];
        pal[64 + i] = [card::CARD_STAR_PAL[o], card::CARD_STAR_PAL[o + 1], card::CARD_STAR_PAL[o + 2]];
    }
    let tile_images=trainer_card_tile_images(assets,female,stars);
    // One 8x8 cell of a 4bpp tile through the card's palette.
    let blit = |fb: &mut FrameBuffer, tilemap: &[u8], tx: usize, ty: usize| {
        let o = (ty * 30 + tx) * 2;
        if o + 1 >= tilemap.len() {
            return;
        }
        let e = u16::from_le_bytes([tilemap[o], tilemap[o + 1]]);
        let idx = (e & 0x3FF) as usize;
        let pal_num = ((e >> 12) & 0xF) as usize;
        // The entries carry the usual h/v flip bits (`0x400`/`0x800`) — the
        // badge boxes and the card's rounded frame are mirrored halves, so
        // dropping them fragments the art.
        let (hflip, vflip) = (e & 0x400 != 0, e & 0x800 != 0);
        let t = &card::CARD_TILES[idx * 32..(idx + 1) * 32];
        for row in 0..8usize {
            for col in 0..8usize {
                let (sc, sr) = (
                    if hflip { 7 - col } else { col },
                    if vflip { 7 - row } else { row },
                );
                if let Some(image)=tile_images.get(pal_num).copied().flatten() {
                    let i=((idx/16*8+sr)*128+idx%16*8+sc)*4;
                    let pixel=&image[i..i+4];
                    if pixel[3]!=0 {fb.set_pixel((tx*8+col) as u32,(ty*8+row) as u32,Rgba::rgb(pixel[0],pixel[1],pixel[2]));}
                    continue;
                }
                let b = t[sr * 4 + sc / 2];
                let v = if sc % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue; // index 0 is the layer's transparent slot
                }
                let c = pal[(pal_num * 16 + v as usize).min(pal.len() - 1)];
                let (px, py) = (
                    (tx * 8 + col) as u32,
                    (ty * 8 + row) as u32,
                );
                if px < SCREEN_W as u32 && py < SCREEN_H as u32 {
                    fb.set_pixel(px, py, Rgba::rgb(c[0], c[1], c[2]));
                }
            }
        }
    };
    let background=crate::studio_ui::card_tilemap("background",card::CARD_BG,layout);
    let front=crate::studio_ui::card_tilemap("front",card::CARD_FRONT,layout);
    for ty in 0..20usize {
        for tx in 0..30usize {
            blit(fb, &background, tx, ty);
        }
    }
    // The ROM's window 0 (`WIN0H = WIN_RANGE(0, 0xC0)`, `WIN0V` walked back
    // to the full height, src/trainer_card.c:958/973) does not clip the card
    // in the captured frame: its own `front.bin` column 29 alternates the
    // card's right edge with the transparent tile, which is what the frame
    // shows (docs/regression-m661).
    for ty in 0..20usize {
        for tx in 0..30usize {
            blit(fb, &front, tx, ty);
        }
    }

    // The text window (window 1 at tile (1,1) = screen (8,8)) with the
    // standard window palette: ink slot 2, shadow slot 3.
    // Window 1's palette is 15, which on this screen carries the same slots
    // the Pokédex screen's palette 15 does: `sTrainerCardTextColors`
    // (TEXT_COLOR_DARK_GRAY / LIGHT_GRAY) lands on (99,99,99) and
    // (214,214,206) — measured off the ROM frame.
    let p15 = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let ink = Rgba::rgb(p15[2][0], p15[2][1], p15[2][2]);
    let shadow = Rgba::rgb(p15[3][0], p15[3][1], p15[3][2]);
    let win = |x: i32, y: i32| (8 + x, 8 + y);
    let (nx, ny) = crate::studio_ui::card_position("front_name",28,37,layout);
    draw_text_shadow_ls(fb, nx, ny, &format!("NAME: {name}"), ink, shadow, 0);
    let (ix, iy) = crate::studio_ui::card_position("front_id",150,18,layout);
    draw_text_shadow_ls(fb, ix, iy, &format!("IDNo.{:05}", trainer_id % 100_000), ink, shadow, 0);
    // MONEY / POKéDEX / TIME: the label at x 20, the value right-aligned to
    // the window's 6-px grid (`-122 - 6 * len` in a u8, src/trainer_card.c:
    // 1247/1268), the null slot after the Pokédex count.
    let money = format!("¥{}", money);
    let (mx, my) = crate::studio_ui::card_position("front_money",28,64,layout);
    draw_text_shadow_ls(fb, mx, my, "MONEY", ink, shadow, 0);
    let (vx, _) = win((-122 - 6 * money.chars().count() as i32) & 0xFF, 56);
    draw_text_shadow_ls(fb, vx+mx-28, my, &money, ink, shadow, 0);
    if has_dex {
        let (px, py) = crate::studio_ui::card_position("front_dex",28,80,layout);
        draw_text_shadow_ls(fb, px, py, "POKéDEX", ink, shadow, 0);
        let count = format!("{}", caught);
        let (cx, _) = win((-120 - 6 * count.chars().count() as i32) & 0xFF, 72);
        draw_text_shadow_ls(fb, cx+px-28, py, &count, ink, shadow, 0);
        let (zx, _) = win(138, 72);
        draw_text_shadow_ls(fb, zx+px-28, py, "-----", ink, shadow, 0);
    }
    let (tx, ty) = crate::studio_ui::card_position("front_time",28,96,layout);
    draw_text_shadow_ls(fb, tx, ty, "TIME", ink, shadow, 0);
    let (hx, _) = win(101, 88);
    draw_text_shadow_ls(fb, hx+tx-28, ty, &format!("{:>3}", play_hours.min(999)), ink, shadow, 0);
    let (colon_x, _) = win(119, 88);
    if (age / 61) % 2 == 0 {
        draw_text_shadow_ls(fb, colon_x+tx-28, ty, ":", ink, shadow, 0);
    }
    let (min_x, _) = win(124, 88);
    draw_text_shadow_ls(fb, min_x+tx-28, ty, &format!("{:02}", play_minutes.min(59)), ink, shadow, 0);

    // BG3 carries the card's badge window (`sTrainerCardWindowTemplates[2]`:
    // tile (19,5), 9x10, palette 8, `baseTile 192`) — the window's own origin
    // is the badge band's frame of reference. The trainer picture is blitted
    // *into* that window at (13, 4) (`CreateTrainerCardTrainerPicSprite(...,
    // sTrainerPicOffsets[CARD_TYPE_FRLG][gender], 8, 2)`,
    // src/trainer_card.c:1930), i.e. screen (152 + 13, 40 + 4) = (165, 44).
    let (portrait_x,portrait_y)=crate::studio_ui::card_position("front_portrait",165,44,layout);
    let pic_name = if female { "TRAINER_PIC_LEAF" } else { "TRAINER_PIC_RED" };
    if let Some(pic) = firered_data::battle_bg::trainer_pic(pic_name) {
        for y in 0..pic.height {
            for x in 0..pic.width {
                let o = (y * pic.width + x) * 4;
                let px = pic.pixels[o + 3];
                if px == 0 {
                    continue;
                }
                let (sx, sy) = (portrait_x + x as i32, portrait_y + y as i32);
                if (0..SCREEN_W).contains(&sx) && (0..SCREEN_H).contains(&sy) {
                    // The pic's asset carries the source palette's 8-bit
                    // values; the GBA shows the 5-bit ones expanded
                    // (`v5 << 3 | v5 >> 2`) — the ROM frame is the expanded
                    // set, one step higher on the odd values.
                    let c = |v: u8| {
                        let v5 = v >> 3;
                        (v5 << 3) | (v5 >> 2)
                    };
                    fb.set_pixel(
                        sx as u32,
                        sy as u32,
                        Rgba::new(
                            c(pic.pixels[o]),
                            c(pic.pixels[o + 1]),
                            c(pic.pixels[o + 2]),
                            255,
                        ),
                    );
                }
            }
        }
    }
    // `DrawStarsAndBadgesOnCard` (src/trainer_card.c:1554): the stars are one
    // 1x4 cell run at (15, sStarYOffsets[FRLG] = 7) with tile 143 and palette
    // 4; each won badge is a 2x2 block at (4 + 3i, 16) whose tiles are
    // 2i / 2i+1 / 2i+16 / 2i+17 of `badges.bin` with palette 3.
    const BADGE_ORDER: [&str; 8] = [
        "BROCK",
        "MISTY",
        "LT_SURGE",
        "ERIKA",
        "KOGA",
        "SABRINA",
        "BLAINE",
        "GIOVANNI",
    ];
    let bg3 = |cell: (usize, usize)| {
        (
            (152 + cell.0 * 8) as i32,
            (40 + cell.1 * 8) as i32,
        )
    };
    for i in 0..stars.min(4) {
        let (x0, y0) = bg3((15 + i, 7));
        for row in 0..8usize {
            for col in 0..8usize {
                let b = card::CARD_BADGES[143 % 32 * 32 + row * 4 + col / 2];
                // tile 143 is `badges.bin`'s (143 - 128) when baseTile 192
                // maps the window's chars; the star art lives at 143 - 128 =
                // 15 in the sheet.
                let b = card::CARD_BADGES[15 * 32 + row * 4 + col / 2];
                let v = if col % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue;
                }
                let c = [card::CARD_STAR_PAL[v as usize * 3], card::CARD_STAR_PAL[v as usize * 3 + 1], card::CARD_STAR_PAL[v as usize * 3 + 2]];
                let (px, py) = ((x0 + col as i32) as u32, (y0 + row as i32) as u32);
                if px < SCREEN_W as u32 && py < SCREEN_H as u32 {
                    fb.set_pixel(px, py, Rgba::rgb(c[0], c[1], c[2]));
                }
            }
        }
    }
    for (i, _) in BADGE_ORDER.iter().enumerate() {
        let won = defeated.iter().any(|d| d == BADGE_ORDER[i]);
        if !won {
            continue;
        }
        let (bx, by) = bg3((4 + 3 * i, 16));
        for (q, tile) in [(0usize, 2 * i), (1, 2 * i + 1), (16, 2 * i + 16), (17, 2 * i + 17)] {
            let (cx, cy) = (q % 16, q / 16);
            for row in 0..8usize {
                for col in 0..8usize {
                    let b = card::CARD_BADGES[tile * 32 + row * 4 + col / 2];
                    let v = if col % 2 == 0 { b >> 4 } else { b & 0xF };
                    if v == 0 {
                        continue;
                    }
                    let o = v as usize * 3;
                    let c = [card::CARD_BADGES_PAL[o], card::CARD_BADGES_PAL[o + 1], card::CARD_BADGES_PAL[o + 2]];
                    let (px, py) = (
                        (bx + (cx as i32 + col as i32)) as u32,
                        (by + (cy as i32 + row as i32)) as u32,
                    );
                    if px < SCREEN_W as u32 && py < SCREEN_H as u32 {
                        fb.set_pixel(px, py, Rgba::rgb(c[0], c[1], c[2]));
                    }
                }
            }
        }
    }
}
