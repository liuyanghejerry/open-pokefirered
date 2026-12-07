//! PC menu windows, lists and overlays.
use super::*;

/// `CreatePCMenu`'s selector (M890) over the field: the window
/// `CreateWindowFromRect(0, 0, width, numItems * 2)` puts at tilemap (1, 1) —
/// px (8, 8), `width * 8` by `numItems * 16` — drawn in the player's own frame
/// (`SetStdWindowBorderStyle`), its rows at pen (16, 10 + 16i) and the ▶ on
/// `Menu_InitCursor`'s first row.  The message box under it is the field's own
/// (`ScriptMenu_DisplayPCStartupPrompt` is `LoadMessageBoxAndFrameGfx(0)` +
/// `AddTextPrinterParameterized2(0, FONT_NORMAL, Text_AccessWhichPC, …)`, whose
/// pen is (0, 1) of window 0): "Which PC should be accessed?" from (16, 121).
pub(super) fn draw_pc_selector(fb: &mut FrameBuffer, rows: &[String], cursor: usize, width: i32) {
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    crate::battle::draw_user_window(fb, 8, 8, width * 8, rows.len() as i32 * 16);
    for (i, row) in rows.iter().enumerate() {
        crate::battle::draw_text_shadow_ls(fb, 16, 10 + 16 * i as i32, row, ink, shadow, 0);
    }
    crate::battle::draw_list_cursor(fb, 9, 12 + 16 * cursor.min(rows.len().saturating_sub(1)) as i32);
    draw_pc_field_box(fb, PC_SELECT_PROMPT);
}

impl PcMenu {
    pub(super) fn draw(
        &self,
        fb: &mut FrameBuffer,
        party: &[firered_data::Mon],
        bag: &firered_data::Bag,
        pc_boxes: &[firered_data::save::PcBox],
        pc_box_cursor: usize,
        pc_items: &firered_data::Bag,
        icons: &firered_data::IconDb,
        selector: &PcSelector,
    ) {
        if let Some(entry) = &self.renaming {
            entry.draw(fb);
            return;
        }
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        // The field terminal's own screens are the ROM's, over the field
        // (M889's storage root menu, M890's selector before it): its windows
        // and nothing of the port's panel.  Every other page — and the
        // bedroom's menu, which the selector's second row reuses for the
        // player PC — draws over the ROM's black (the panel below), so only
        // these draw themselves and return.
        if self.page == 0 && self.kind == PcKind::Field {
            if let Some(line) = self.msgs.first() {
                // A `msgbox` page of the chain (M891): the field's own box
                // with that one line, nothing else on screen.
                draw_pc_field_box(fb, line);
            } else if self.selecting {
                draw_pc_selector(fb, &selector.rows, self.cursor, selector.width);
            } else {
                draw_pc_main_menu(fb, self.cursor);
            }
            return;
        }
        if self.page == 0 || self.page == 2 {
            if let Some(line) = self.msgs.first() {
                draw_pc_field_box(fb, line);
                return;
            }
            let (width, rows, description): (i32, &[&str], &str) = if self.page == 0 {
                (13, &["ITEM STORAGE", "MAILBOX", "TURN OFF"], "What would you like to do?")
            } else {
                let desc = ["Take out items from the PC.", "Store items in the PC.", "Go back to the previous menu."];
                (14, &["WITHDRAW ITEM", "DEPOSIT ITEM", "CANCEL"], desc[self.cursor.min(2)])
            };
            crate::battle::draw_user_window(fb, 8, 8, width * 8, 6 * 8);
            for (i, label) in rows.iter().enumerate() {
                crate::battle::draw_text_shadow_ls(fb, 16, 10 + 16 * i as i32,
                    label, text_window_ink(), text_window_shadow(), 0);
            }
            crate::battle::draw_list_cursor(fb, 9, 12 + 16 * self.cursor.min(2) as i32);
            draw_pc_field_box(fb, description);
            return;
        }
        crate::battle::draw_panel(fb, 4, 8, 208, 144, panel, border);
        match self.page {
            1 => {
                let b = &pc_boxes[pc_box_cursor];
                if let Some(storage) = self.storage.as_deref() {
                    if storage.draw_item_bag(fb, bag) { return; }
                    if storage.draw_summary(fb) { return; }
                    use firered_data::mon_markings as pc_art;
                    use crate::mon_markings::{blit, blit_mosaic};
                    let boxes=pc_boxes;let boxidx=pc_box_cursor;
                    // BG3 keeps drifting while the storage task owns input,
                    // including action and marking popups.
                    if let Some(graphics) = storage.graphics() {
                        graphics.draw_bg3(fb, self.storage_frame);
                        graphics.draw_bg2(fb);
                    }
                    draw_pc_storage_objects_with_interface(fb,storage,party,boxes,boxidx,icons,true);
                    let display=storage.display_mon(party,boxes,boxidx);
                    if cfg!(not(target_os = "none")) && storage.source_palette_active() {
                        let (bg,obj) = storage.item_palette_coefficients();
                        let palette = crate::storage_item_palette::StorageItemPalette { bg,obj };
                        thread_local! {
                            static PC_PAL_SCRATCH: std::cell::RefCell<Option<(FrameBuffer, FrameBuffer, FrameBuffer)>> =
                                const { std::cell::RefCell::new(None) };
                        }
                        let (mut background, mut sprites, mut lower_bg) = PC_PAL_SCRATCH
                            .with(|c| c.borrow_mut().take())
                            .unwrap_or_else(|| {
                                let cfg = dotzuki_engine::render_config::RenderConfig::new(240, 160);
                                (
                                    FrameBuffer::new(cfg, Rgba::new(0, 0, 0, 0)),
                                    FrameBuffer::new(cfg, Rgba::new(0, 0, 0, 0)),
                                    FrameBuffer::new(cfg, Rgba::new(0, 0, 0, 0)),
                                )
                            });
                        background.data.fill(0);
                        let fill=pc_art::display_color(1);
                        background.fill_rect(0, 88, 72, 56, Rgba::rgb(fill[0], fill[1], fill[2]));
                        if let Some(mon)=display {
                            blit(&mut background,firered_data::battle_bg::pokemon_storage_display_panel(),64,16,8,0);
                            if storage.is_item_mode() {
                                crate::storage_action_menu::draw_storage_item_display_text(&mut background,mon);
                            } else {
                                crate::storage_action_menu::draw_storage_display_text(&mut background,mon);
                            }
                        }
                        palette.paint_bg_layer(fb,&background);
                        sprites.data.fill(0);
                        if let Some(mon)=display {
                            if mon.is_egg || mon.is_bad_egg {
                                blit_mosaic(&mut sprites,pc_art::egg_front(),64,64,8,16,storage.display_mosaic());
                            } else if let Some(front)=icons.front_for(&mon.species,mon.personality) {
                                let shiny=if mon.shiny {firered_data::battle_bg::tint_shiny(&mon.species,&front)} else {None};
                                blit_mosaic(&mut sprites,shiny.as_deref().unwrap_or(&front),64,64,8,16,storage.display_mosaic());
                            }
                            blit(&mut sprites,pc_art::combo(mon.markings),32,8,24,146);
                        }
                        let wave=(self.storage_frame/8%3) as usize;
                        for (art,x) in if display.is_some() {
                            [(pc_art::waveform([1,2,3][wave]),0),(pc_art::waveform([5,2,6][wave]),63)]
                        } else { [(pc_art::waveform(0),0),(pc_art::waveform(4),63)] } {
                            blit(&mut sprites,art,16,8,x,5);
                        }
                        if lower_bg.width == fb.width && lower_bg.height == fb.height {
                            lower_bg.data.copy_from_slice(&fb.data);
                        } else {
                            lower_bg = fb.clone();
                        }
                        palette.blit_obj(fb,&sprites.data,240,160,0,0,false,false,&lower_bg);
                        background.data.fill(0);
                        storage.draw_overlays(&mut background,crate::battle::user_frame_type(),boxes,boxidx);
                        palette.paint_bg_layer(fb,&background);
                        PC_PAL_SCRATCH.with(|c| *c.borrow_mut() = Some((background, sprites, lower_bg)));
                        return;
                    }
                    // PrintDisplayMonInfo fills window0 even when no mon is
                    // selected. Its source palette1 is separate from the
                    // old static backdrop's approximate expanded colour.
                    let fill=pc_art::display_color(1);
                    fb.fill_rect(0, 88, 72, 56, Rgba::rgb(fill[0], fill[1], fill[2]));
                    if let Some(mon)=display {
                        blit(fb,firered_data::battle_bg::pokemon_storage_display_panel(),64,16,8,0);
                        if storage.is_item_mode() {
                            crate::storage_action_menu::draw_storage_item_display_text(fb,mon);
                        } else {
                            crate::storage_action_menu::draw_storage_display_text(fb,mon);
                        }
                        if mon.is_egg || mon.is_bad_egg {
                            blit_mosaic(fb,pc_art::egg_front(),64,64,8,16,storage.display_mosaic());
                        } else if let Some(front)=icons.front_for(&mon.species,mon.personality) {
                            let shiny=if mon.shiny{firered_data::battle_bg::tint_shiny(&mon.species,&front)}else{None};
                            blit_mosaic(fb,shiny.as_deref().unwrap_or(&front),64,64,8,16,storage.display_mosaic());
                        }
                        blit(fb,pc_art::combo(mon.markings),32,8,24,146);
                    }
                    let wave=(self.storage_frame/8%3) as usize;
                    for (art,x) in if display.is_some() {
                        [(pc_art::waveform([1,2,3][wave]),0),(pc_art::waveform([5,2,6][wave]),63)]
                    } else {[(pc_art::waveform(0),0),(pc_art::waveform(4),63)]} {
                        blit(fb,art,16,8,x,5);
                    }
                    storage.draw_overlays(fb,crate::battle::user_frame_type(),boxes,boxidx);
                    storage.draw_transition(fb);
                    return;
                }
                // START summary overlay (decomp INFO): the picked mon's
                // vitals over a clean panel; SELECT here releases it.
                if self.summary {
                    crate::battle::draw_panel(fb, 4, 8, 208, 144, panel, border);
                    let target = if self.cursor < party.len() {
                        party.get(self.cursor)
                    } else {
                        b.mons.get(self.cursor - party.len())
                    };
                    if let Some(m) = target {
                        crate::battle::draw_text(fb, 16, 16, m.display_name(), ink);
                        crate::battle::draw_text(fb, 16, 30, &format!("Lv{}", m.level), ink);
                        crate::battle::draw_hp_bar(fb, 60, 34, 90, m.hp, m.max_hp, None, |c| c);
                        crate::battle::draw_text(
                            fb,
                            16,
                            46,
                            &format!("HP {}/{}", m.hp, m.max_hp),
                            ink,
                        );
                        crate::battle::draw_text(
                            fb,
                            16,
                            62,
                            &format!("ATK {} DEF {}", m.attack, m.defense),
                            ink,
                        );
                        crate::battle::draw_text(
                            fb,
                            16,
                            76,
                            &format!("SPD {} SPE {}", m.speed, m.sp_def),
                            ink,
                        );
                        for (i, (mv, pp)) in m.moves.iter().enumerate().take(4) {
                            crate::battle::draw_text(
                                fb,
                                16,
                                94 + i as i32 * 12,
                                &format!("{} PP{}", mv, pp),
                                ink,
                            );
                        }
                    } else {
                        crate::battle::draw_text(fb, 16, 16, "No POKéMON.", ink);
                    }
                    crate::battle::draw_text(
                        fb,
                        16,
                        140,
                        "B:back SELECT:release",
                        Rgba::rgb(0x80, 0x80, 0x80),
                    );
                    return;
                }
                // The drifting plane first (M886): the ROM's BG3 is not baked
                // into the backdrop — `CB2_PokeStorage` scrolls it half a pixel
                // a frame (+x, -y), so the tile is retiled here at that offset
                // (`ScrollBackground`, pokemon_storage_system_tasks.c:2118-2122,
                // run every frame from :405).  The accumulators are the 1/256-px
                // pair `ChangeBgX(3, 128, 1)` / `ChangeBgY(3, 128, 2)` (src/bg.c:
                // the register is `>> 8`), and the *sign* makes the two halves
                // asymmetric: on an even frame the shift is `(k, -k)`, on an odd
                // one `(k, -(k+1))` — the ROM's own frame is on either.
                let pattern = firered_data::battle_bg::pokemon_storage_scroll_pattern();
                let frame=if crate::studio_ui::pc_storage().is_some_and(|s|!s.scroll_background){0}else{self.storage_frame};
                let k = (frame / 2) as i32;
                let back = if frame % 2 == 0 { k } else { k + 1 };
                let (pox, poy) = (k.rem_euclid(32), (-back).rem_euclid(32));
                for yy in 0..SCREEN_H as i32 {
                    for xx in 0..SCREEN_W as i32 {
                        let i = (((yy + poy).rem_euclid(32) * 32 + (xx + pox).rem_euclid(32))
                            * 4) as usize;
                        fb.set_pixel(
                            xx as u32,
                            yy as u32,
                            crate::studio_ui::pc_colour([pattern[i], pattern[i + 1], pattern[i + 2]]),
                        );
                    }
                }
                // The still backdrop over it: this box's selected wallpaper,
                // the `menu.png` interface with its PARTY POKéMON / CLOSE BOX
                // panels, the empty data panel and the box scroll arrows.
                // Waveforms are separate sprites so erasing their pixels also
                // reveals the background. The converter composes the backdrop
                // from the decomp's art; the pixels it left with alpha 0 are the
                // drifting plane's (docs/regression-m886/notes.md).
                let screen = firered_data::wallpapers::background(b.wallpaper);
                for yy in 0..SCREEN_H as usize {
                    for xx in 0..SCREEN_W as usize {
                        let i = (yy * SCREEN_W as usize + xx) * 4;
                        if screen[i + 3] != 0 {
                            fb.set_pixel(
                                xx as u32,
                                yy as u32,
                                crate::studio_ui::pc_colour([screen[i], screen[i + 1], screen[i + 2]]),
                            );
                        }
                    }
                }
                // Which mon the display panel is showing (M888) — the cursor's
                // own box slot, exactly what `TrySetDisplayMonData` hands
                // `SetDisplayMonData` for `CURSOR_AREA_IN_BOX`:
                // `GetBoxedMonPtr(StorageGetCurrentBox(), sCursorPosition)`
                // (pokemon_storage_system_data.c:983-1008).  An empty slot
                // reads back `SPECIES_NONE`, which is the 「no display mon」
                // half the backdrop already carries — so everything below only
                // paints when the slot is not empty.
                let box_slot = self.cursor >= party.len();
                let display = if box_slot {
                    b.mons.get(self.cursor - party.len())
                } else {
                    None
                };
                if display.is_none() {
                    // The idle waveforms are sprites too: erased pixels in
                    // custom frames must reveal the clean base or scrolling plane.
                    for (frame, x) in [(0usize, 0usize), (4usize, 63usize)] {
                        let art = firered_data::battle_bg::pokemon_storage_waveform(frame);
                        for y in 0..8usize { for xx in 0..16usize {
                            let i = (y * 16 + xx) * 4;
                            if art[i+3] != 0 { fb.set_pixel((x+xx) as u32, (5+y) as u32, Rgba::new(art[i],art[i+1],art[i+2],255)); }
                        }}
                    }
                }
                if let Some(m) = display {
                    // The panel's other half: the same 8x2 text tiles with
                    // palette bank 0 (`SetRect(…, 0, 0, 8, 2)`).
                    let panel = firered_data::battle_bg::pokemon_storage_display_panel();
                    for y in 0..16usize {
                        for x in 0..64usize {
                            let i = (y * 64 + x) * 4;
                            if panel[i + 3] != 0 {
                                fb.set_pixel(
                                    (8 + x) as u32,
                                    y as u32,
                                    crate::studio_ui::pc_colour([panel[i], panel[i + 1], panel[i + 2]]),
                                );
                            }
                        }
                    }
                    // `PrintDisplayMonInfo`'s window text (window 0 is BG1 at
                    // tile (0,11) → screen (0, 88)): three FONT_NORMAL lines at
                    // the printer's own (6, 0/14/28) — the level line indented
                    // to x 10 — plus a FONT_SMALL item line at (6, 44).  The
                    // window's palette is bank 3 (the scrolling bg's), whose
                    // entries 1/2/3 are the blue-grey fill and the white/black
                    // text pair, and whose TEXT_COLOR_RED/LIGHT_RED (4/5) are
                    // the blue the male symbol prints in.
                    let white = Rgba::rgb(255, 255, 255);
                    let black = Rgba::rgb(0, 0, 0);
                    let codes = |s: &str| -> Vec<u16> {
                        s.chars()
                            .map(|c| firered_data::LatinFont::code_char(c).unwrap_or(0))
                            .collect()
                    };
                    // (`Mon::display_name` — the nickname the mon carries, or
                    // its species name when it was never renamed, which is what
                    // the ROM's own nickname buffer holds.)
                    crate::battle::draw_glyph_run(
                        fb,
                        6,
                        88,
                        &codes(m.display_name()),
                        white,
                        black,
                        0,
                        None,
                    );
                    crate::battle::draw_glyph_run(
                        fb,
                        6,
                        102,
                        &codes(&format!("/{}", m.species)),
                        white,
                        black,
                        0,
                        None,
                    );
                    // The gender symbol carries its own colour pair
                    // (`TEXT_COLOR_RED`/`LIGHT_RED` for male,
                    // `GREEN`/`LIGHT_GREEN` for female; a genderless mon gets
                    // `DARK_GRAY` on a space, i.e. nothing).
                    let mut pen = 10;
                    match m.female {
                        Some(false) => {
                            crate::battle::draw_glyph_run(
                                fb,
                                pen,
                                116,
                                &[crate::battle::CHAR_MALE],
                                Rgba::rgb(123, 189, 255),
                                Rgba::rgb(0, 123, 255),
                                0,
                                None,
                            );
                            pen += firered_data::LatinFont::width(crate::battle::CHAR_MALE) as i32;
                        }
                        Some(true) => {
                            crate::battle::draw_glyph_run(
                                fb,
                                pen,
                                116,
                                &[crate::battle::CHAR_FEMALE],
                                Rgba::rgb(255, 131, 131),
                                Rgba::rgb(172, 24, 24),
                                0,
                                None,
                            );
                            pen += firered_data::LatinFont::width(crate::battle::CHAR_FEMALE) as i32;
                        }
                        None => {}
                    }
                    let mut level = vec![firered_data::LatinFont::code(b' ').unwrap_or(0)];
                    level.push(firered_data::LV_GLYPH);
                    level.extend(codes(&m.level.to_string()));
                    crate::battle::draw_glyph_run(fb, pen, 116, &level, white, black, 0, None);
                    // The 4th line: the held item's name in FONT_SMALL (spaces
                    // — nothing — for a mon that holds none, which is every mon
                    // this screen has carried so far).
                    if let Some(item) = &m.held_item {
                        crate::battle::draw_text_small(
                            fb,
                            6,
                            134,
                            item,
                            white,
                            black,
                        );
                    }
                    // The two waveform sprites swap to their 「on」 anims while
                    // a mon is displayed: `StartSpriteAnimIfDifferent(sprite,
                    // i * 2 + 1)`, whose three frames run eight frames each and
                    // loop.  `ANIMCMD_FRAME`'s argument is a *tile* number and a
                    // frame is two tiles wide, so `FRAME(2/4/6)` is the sheet's
                    // frames 1/2/3 (left) and `FRAME(10/4/12)` its 5/2/6
                    // (right); the ROM's own frame at the scene's capture is
                    // the first step of both.
                    // The mon's own front picture: `CreateDisplayMonSprite`
                    // builds a 64x64 sprite at (40, 48) — sprite coordinates
                    // are centers, so its top-left is (8, 16) — filled by
                    // `LoadDisplayMonGfx` from the species' front sheet and
                    // palette (`HandleLoadSpecialPokePic` +
                    // `GetMonSpritePalFromSpeciesAndPersonality`).  An egg
                    // would print the egg's front here; the port's front sheets
                    // have no EGG entry, so an egg draws none — no fixture
                    // reaches that (the M887 box fixture is a CHARMANDER).
                    if !m.is_egg {
                        if let Some(front) = icons.front_for(&m.species, m.personality) {
                            let (ox,oy)=crate::studio_ui::pc_storage().map(|s|(s.portrait.x as usize,s.portrait.y as usize)).unwrap_or((8,16));
                            for y in 0..64usize {
                                for x in 0..64usize {
                                    let i = (y * 64 + x) * 4;
                                    if front[i + 3] != 0 {
                                        fb.set_pixel(
                                            (ox + x) as u32,
                                            (oy + y) as u32,
                                            Rgba::new(front[i], front[i + 1], front[i + 2], 255),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    // The marking combo's own image for the mon's marks
                    // (`UpdateMonMarkingTiles`), centered at (40, 150) — so its
                    // 32x8 top-left is (24, 146). The editor's four shapes
                    // select the low four bits; the mon retains its raw byte.
                    let marks = firered_data::battle_bg::mon_markings(m.markings & 0x0f);
                    for y in 0..8usize {
                        for x in 0..32usize {
                            let i = (y * 32 + x) * 4;
                            if marks[i + 3] != 0 {
                                fb.set_pixel(
                                    (24 + x) as u32,
                                    (146 + y) as u32,
                                    Rgba::new(marks[i], marks[i + 1], marks[i + 2], 255),
                                );
                            }
                        }
                    }
                    let step = (self.storage_frame / 8 % 3) as usize;
                    for (frame, x) in [([1usize, 2, 3][step], 0usize), ([5usize, 2, 6][step], 63)] {
                        let art = firered_data::battle_bg::pokemon_storage_waveform(frame);
                        for y in 0..8usize {
                            for xx in 0..16usize {
                                let i = (y * 16 + xx) * 4;
                                if art[i + 3] != 0 {
                                    fb.set_pixel(
                                        (x + xx) as u32,
                                        (5 + y) as u32,
                                        Rgba::new(art[i], art[i + 1], art[i + 2], 255),
                                    );
                                }
                            }
                        }
                    }
                }
                // The box's own title, centred on the bar the wallpaper carries
                // (`InitBoxTitle`, pokemon_storage_system_graphics.c:1264-1303):
                // the base x is `DISPLAY_WIDTH - 64 - GetStringWidth/2`, the
                // 32x16 sprite pair's own left edge is one half-width back, and
                // the text's window origin is (0, 2) inside it — white over
                // TEXT_DYNAMIC_COLOR_5's dark shadow.
                let tw: i32 = b
                    .name
                    .chars()
                    .map(|ch| {
                        firered_data::LatinFont::code_char(ch)
                            .map(|code| firered_data::LatinFont::width(code) as i32)
                            .unwrap_or(6)
                    })
                    .sum();
                crate::battle::draw_text_shadow_ls(
                    fb,
                    SCREEN_W as i32 - 80 - tw / 2,
                    22,
                    &b.name,
                    Rgba::rgb(255, 255, 255),
                    Rgba::rgb(57, 57, 57),
                    0,
                );
                // The hand cursor and its shadow (`CreateCursorSprites` +
                // `SpriteCB_CursorShadow`, pokemon_storage_system_data.c):
                // sprite coordinates are centers, so the 32x32 frame's top-left
                // is the slot's center minus (16, 16) and the shadow's is
                // (8, 8) of `(x, y + 20)`.  The hand bounces while it sits
                // still — `sAnim_Cursor_Bouncing` holds tile 0 for 30 frames
                // then tile 16 — so the pose rides `storage_frame`.
                let (cx, cy) = if box_slot {
                    {let (x,y)=crate::studio_ui::pc_slot(self.cursor-party.len());(x+16,y+4)}
                } else {
                    let (gx, gy) = Self::party_slot_pos(self.cursor);
                    (gx + 8, gy + 8)
                };
                let cursor = firered_data::battle_bg::pokemon_storage_cursor(
                    ((self.storage_frame / 30) % 2) as usize,
                );
                let shadow = firered_data::battle_bg::pokemon_storage_cursor_shadow();
                for y in 0..16i32 {
                    for x in 0..16i32 {
                        let i = ((y as usize) * 16 + x as usize) * 4;
                        if shadow[i + 3] != 0 {
                            fb.set_pixel(
                                (cx - 8 + x) as u32,
                                (cy + 12 + y) as u32,
                                Rgba::new(shadow[i], shadow[i + 1], shadow[i + 2], 255),
                            );
                        }
                    }
                }
                // Half-sampled 16x16 mon icons (Unown picks its letter
                // form, mirroring the party page).
                let draw_icon = |fb: &mut FrameBuffer, m: &firered_data::Mon, gx: i32, gy: i32| {
                    let icon = icons.icon_for(&m.species, m.personality);
                    if let Some(icon) = icon {
                        for y in 0..16i32 {
                            for x in 0..16i32 {
                                let i = ((y as usize) * 2 * 32 + (x as usize) * 2) * 4;
                                let px = &icon[i..i + 4];
                                if px[3] != 0 {
                                    fb.set_pixel(
                                        (gx + x) as u32,
                                        (gy + y) as u32,
                                        Rgba::new(px[0], px[1], px[2], 255),
                                    );
                                }
                            }
                        }
                    }
                };
                for (i, m) in party.iter().enumerate() {
                    let (gx, gy) = Self::party_slot_pos(i);
                    draw_icon(fb, m, gx, gy);
                }
                // The box's own mons the way the ROM draws them (M887):
                // `InitBoxMonSprites` / `CreateBoxMonIconAtPos`
                // (pokemon_storage_system_graphics.c:327-359) puts a **32x32**
                // icon at the cell's center — `8 * (3 * column) + 100`,
                // `8 * (3 * row) + 44`, so `(84 + 24c, 28 + 24r)` once the
                // sprite's own half is off.  An egg prints the egg icon
                // (`MON_DATA_SPECIES_OR_EGG` + `gMonIconTable[SPECIES_EGG]`),
                // everything else its species' icon; the colours come out of
                // the species' own `icon.png`, whose palette is the shared
                // `gMonIconPalettes` bank `gMonIconPaletteIndices[species]`
                // selection picks (so the asset is already right and no
                // runtime palette switch is needed).
                for (i, m) in b.mons.iter().enumerate() {
                    let art = if m.is_egg {
                        firered_data::icons::IconDb::egg_icon()
                    } else {
                        icons.icon_for(&m.species, m.personality)
                    };
                    let Some(icon) = art else { continue };
                    let (gx, gy) = crate::studio_ui::pc_slot(i);
                    for y in 0..32i32 {
                        for x in 0..32i32 {
                            let i = ((y as usize) * 32 + x as usize) * 4;
                            let px = &icon[i..i + 4];
                            if px[3] != 0 {
                                fb.set_pixel(
                                    (gx + x) as u32,
                                    (gy + y) as u32,
                                    Rgba::new(px[0], px[1], px[2], 255),
                                );
                            }
                        }
                    }
                }
                // The ROM's own selection mark *is* the hand cursor drawn
                // above; the port's yellow frame (M346) is gone with it.  The
                // hand itself rides the icons (its OAM priority is 1 against
                // their 2 — `GetMonIconPriorityByCursorArea`,
                // pokemon_storage_system_graphics.c:300-303), the shadow
                // behind them (subpriority 21 against 19 - column).
                for y in 0..32i32 {
                    for x in 0..32i32 {
                        let i = ((y as usize) * 32 + x as usize) * 4;
                        if cursor[i + 3] != 0 {
                            fb.set_pixel(
                                (cx - 16 + x) as u32,
                                (cy - 16 + y) as u32,
                                Rgba::new(cursor[i], cursor[i + 1], cursor[i + 2], 255),
                            );
                        }
                    }
                }
                // The port's own notes ("Deposited PIDGEY!", the box-full
                // lines) ride the bottom message window (BG0 window 1 at
                // (11,17), 18x2) — the ROM's screen itself is quiet.
                if !self.message.is_empty() && self.message != WELCOME_PC_LINE {
                    crate::battle::draw_text(
                        fb,
                        90,
                        138,
                        &self.message,
                        Rgba::rgb(0x28, 0x28, 0x30),
                    );
                }
            }
            3 | 4 | 5 if self.page == 5 => {
                // GIVE's party page (`Task_ItemPcGive` → the party menu).
                crate::battle::draw_panel(fb, 8, 24, 224, 96, panel, border);
                crate::battle::draw_text(
                    fb,
                    16,
                    32,
                    &format!(
                        "Give {} to which POKéMON?",
                        self.give_item
                            .as_deref()
                            .map(|n| firered_data::ItemDb::shared().display_name(n))
                            .unwrap_or_default()
                    ),
                    ink,
                );
                for (i, m) in party.iter().enumerate() {
                    let y = 48 + i as i32 * 16;
                    if self.cursor == i {
                        crate::battle::draw_cursor(fb, 14, y);
                    }
                    crate::battle::draw_text(fb, 26, y, m.display_name(), ink);
                    if let Some(item) = &m.held_item {
                        let shown = firered_data::ItemDb::shared().display_name(item);
                        crate::battle::draw_text_small(fb, 140, y, &shown, ink, ink);
                    }
                }
            }
            3 | 4 => {
                // The item screens (`src/item_pc.c`): the list is window 0
                // (19x12 tiles at (7,1) = (56,8) 152x96) whose rows ride
                // `item_X = 9` / `cursor_X = 1` / `upText_Y = 2` at 16-px
                // steps, the quantities print in the small font at the
                // window's x 110 (`gText_TimesStrVar1`) and the description
                // window 1 (25x6 at (5,14) = (40,112)) prints at its (0,3) on
                // 15-px lines — with a TM/HM's *move name* in place of its
                // description (`ItemPc_MoveCursorFunc`). The item's icon rides
                // `CreateItemMenuIcon`'s own slot at (8, 124) — `item_pc.c`
                // uses the plain icon helper, not the Berry Pouch's.
                //
                // The whole backdrop — the orange WITHDRAW/DEPOSIT plaque, the
                // list window's frame and its lined paper, the scroll track and
                // the description band — is BG1 (`gItemPcTiles`/`gItemPcTilemap`
                // via `extract_item_pc_screen`, M883): `ItemPc_InitWindows`
                // fills every window with index 0 (`FillWindowPixelBuffer(i,
                // 0x00)`), so those windows are transparent and this image *is*
                // what the ROM shows under them.
                let db = firered_data::ItemDb::shared();
                #[cfg(target_os = "none")]
                {
                    let bg = firered_data::battle_bg::item_pc_bg_packed();
                    for py in 0..SCREEN_H as usize {
                        for px in 0..SCREEN_W as usize {
                            let c_px = bg.rgba_at(py * SCREEN_W as usize + px);
                            fb.set_pixel(
                                px as u32,
                                py as u32,
                                Rgba::new(c_px[0], c_px[1], c_px[2], 255),
                            );
                        }
                    }
                }
                #[cfg(not(target_os = "none"))]
                {
                    let bg = firered_data::battle_bg::item_pc_bg();
                    for py in 0..SCREEN_H as usize {
                        for px in 0..SCREEN_W as usize {
                            let i = (py * SCREEN_W as usize + px) * 4;
                            fb.set_pixel(
                                px as u32,
                                py as u32,
                                Rgba::new(bg[i], bg[i + 1], bg[i + 2], 255),
                            );
                        }
                    }
                }
                // This PC backdrop has a 5x4-tile title window at (1,1).
                // Both labels fit its 40-pixel width on two lines; the bag's
                // separate one-line deposit heading does not fit this plaque.
                let plaque_ink = Rgba::rgb(255, 255, 255);
                let plaque_shadow = Rgba::rgb(99, 99, 99);
                let plaque_lines = if self.page == 3 { ["WITHDRAW", "ITEM"] } else { ["DEPOSIT", "ITEM"] };
                for (i, line) in plaque_lines.iter().enumerate() {
                    crate::battle::draw_text_small(fb, 8, 9 + i as i32 * 14, line, plaque_ink, plaque_shadow);
                }
                // Page 3 lists the PC's items (withdraw), page 4 the bag's
                // (deposit) — the ROM's two screens.
                let rows: Vec<(String, u16, bool)> = if self.page == 3 {
                    pc_items
                        .slots
                        .iter()
                        .map(|(n, c)| (n.clone(), *c, false))
                        .collect()
                } else {
                    bag.slots
                        .iter()
                        .map(|(n, c)| (n.clone(), *c, true))
                        .collect()
                };
                const VISIBLE: usize = 6;
                let start = self.cursor.saturating_sub(VISIBLE - 1);
                for (j, (name, count, from_bag)) in
                    rows.iter().enumerate().skip(start).take(VISIBLE)
                {
                    let y = 10 + (j - start) as i32 * 16;
                    // …the cursor row shows the red arrow instead once an item
                    // is held (`cursorKind` 1 prints no ▶).
                    if j == self.cursor && self.move_mode.is_none() {
                        // The ListMenu's ▶ sits at the window's cursor_X 1 and
                        // its own y (`ItemPc_MoveCursorFunc`): screen (58, y+2).
                        crate::battle::draw_list_cursor(fb, 58, y + 2);
                    }
                    let label = if *from_bag {
                        format!("B {}", db.display_name(name))
                    } else {
                        db.display_name(name)
                    };
                    // The rows are the ListMenu's own text: the dark grey fg
                    // with the light grey shadow (`sTextColors[1]`, one pixel
                    // down — `cursorShadowPal` 3 is the cursor's).
                    let row_ink = Rgba::rgb(99, 99, 99);
                    let row_shadow = Rgba::rgb(214, 214, 206);
                    crate::battle::draw_text_shadow_ls(fb, 65, y, &label, row_ink, row_shadow, 0);
                    // `gText_TimesStrVar1` ("×{STR_VAR_1}") with the amount
                    // right-aligned in three (`ConvertIntToDecimalStringN(…,
                    // STR_CONV_MODE_RIGHT_ALIGN, 3)`, `ItemPc_ItemPrintFunc`).
                    crate::battle::draw_text_small(
                        fb,
                        166,
                        y,
                        &format!("×{:>3}", count),
                        row_ink,
                        row_shadow,
                    );
                }
                // The trailing CANCEL row the ROM's build appends
                // (`sListMenuItems[nItems]`, index -2) — no quantity.
                let cancel_y = 10 + (rows.len().saturating_sub(start)) as i32 * 16;
                if rows.len() >= start && rows.len() < start + VISIBLE {
                    if self.cursor == rows.len() {
                        crate::battle::draw_list_cursor(fb, 58, cancel_y + 2);
                    }
                    crate::battle::draw_text_shadow_ls(
                        fb,
                        65,
                        cancel_y,
                        "CANCEL",
                        Rgba::rgb(99, 99, 99),
                        Rgba::rgb(214, 214, 206),
                        0,
                    );
                }
                // The list's own scroll arrows
                // (`ItemPc_PlaceTopMenuScrollIndicatorArrows`: a 16x16 pair
                // centred x 128 at y 8 / 104, i.e. the art at (120, 0) and
                // (120, 96), its threshold `nItems - maxShowed + 1`).
                let items_showed = (rows.len() + 1).min(VISIBLE);
                let fully_down = (rows.len() as i32 - items_showed as i32 + 1).max(0) as usize;
                if start > 0 {
                    crate::battle::draw_scroll_arrow(fb, 120, 0, 2, self.frame, 1);
                }
                if start < fully_down {
                    crate::battle::draw_scroll_arrow(fb, 120, 96, 3, self.frame, -1);
                }
                // The swap line (`CreateSwapLine` / `UpdateSwapLinePos`): nine
                // 16x16 cells at x 56, each 16 px apart, the ends the cap
                // (h-flipped for the right end) and the rest the plain middle
                // segment, on the cursor row's own line (`y + 7` with the
                // 16x16 cell's (-8,-8) corner vector — one pixel above the
                // row's text).
                if let Some(_) = self.move_mode {
                    let row_y = 10 + (self.cursor.saturating_sub(start)) as i32 * 16;
                    for i in 0..9i32 {
                        let cell = if i == 0 || i == 8 { 0 } else { 1 };
                        blit_swap_line(fb, cell, i == 8, 56 + i * 16, row_y - 1);
                    }
                }
                // The move mode's own cursors (`ItemPc_MoveItemModeRun` with
                // `LISTFIELD_CURSORKIND` 1): the red arrow sprite sits on the
                // cursor's row (`ListMenuAddRedArrowCursorObject`, its 16x16
                // cell at the window's x 1 / the row's y) and the row the item
                // came from keeps a light-gray ▶ (`ItemPc_ItemPrintFunc`'s
                // `ItemPc_PrintOrRemoveCursorAt(y, 2)`).
                if let Some(from) = self.move_mode {
                    let row_y = 10 + (self.cursor.saturating_sub(start)) as i32 * 16;
                    blit_red_arrow(fb, 57, row_y);
                    if from >= start && from < start + VISIBLE {
                        let origin_y = 10 + (from - start) as i32 * 16;
                        crate::battle::draw_cursor_colored(
                            fb,
                            57,
                            origin_y,
                            Rgba::rgb(0xA8, 0xA8, 0xA8),
                        );
                    }
                }
                // The description window: the cursor row's own text, a TM/HM
                // showing the move it teaches — or, while an item is held, the
                // ROM's own "Where should the {ITEM} be placed?" (`ItemPc_
                // MoveItemModeInit` prints it once and the cursor function
                // leaves it alone while `moveModeOrigPos` is set). All of it is
                // `sTextColors[3]` — white over the dark grey shadow — printed
                // at window 1's (0,3) with letter spacing 2 (`ItemPc_
                // MoveCursorFunc`'s own call).
                const DESC_INK: Rgba = Rgba::rgb(255, 255, 255);
                const DESC_SHADOW: Rgba = Rgba::rgb(99, 99, 99);
                let mut icon_name = None;
                if let Some(from) = self.move_mode {
                    let name = rows
                        .get(from)
                        .map(|(n, _, _)| db.display_name(n))
                        .unwrap_or_default();
                    let held = format!("Where should the {name}\nbe placed?");
                    for (i, line) in held.split('\n').take(2).enumerate() {
                        crate::battle::draw_text_shadow_ls(
                            fb,
                            40,
                            115 + i as i32 * 14,
                            line,
                            Rgba::rgb(255, 255, 255),
                            Rgba::rgb(99, 99, 99),
                            0,
                        );
                    }
                    return;
                }
                let desc = match rows.get(self.cursor) {
                    // The CANCEL row's own line (`gText_ReturnToPC`).
                    None => "Return to the PC.".to_string(),
                    Some((name, _, _)) => {
                        icon_name = Some(name.clone());
                        let teaches = db
                            .get(name)
                            .filter(|i| i.pocket.as_deref() == Some("TM_CASE"))
                            .and_then(|i| i.teach.clone());
                        match teaches {
                            // The line names the move the machine teaches:
                            // the ROM's own spelling (`gMoveNames`).
                            Some(mv) => crate::battle::move_label(&mv).to_string(),
                            None => db.description(name).unwrap_or("").to_string(),
                        }
                    }
                };
                // The engine's own notes take the window while they are up
                // (the ROM's message box is the same piece of screen).
                if self.message.is_empty() {
                    for (i, line) in desc.split('\n').take(3).enumerate() {
                        crate::battle::draw_text_shadow_ls(
                            fb,
                            40,
                            115 + i as i32 * 14,
                            line,
                            DESC_INK,
                            DESC_SHADOW,
                            0,
                        );
                    }
                } else {
                    crate::battle::draw_text_shadow_ls(
                        fb,
                        40,
                        115,
                        &self.message,
                        DESC_INK,
                        DESC_SHADOW,
                        0,
                    );
                }
                // The quantity prompt (`ItemPc_WithdrawMultipleInitWindow`):
                // the subwindow at (6,15) 16x4 = (48,120) 128x32 with
                // "Withdraw how many {ITEM}(s)?" at its (0,2) and the amount —
                // `x` plus three leading-zero digits — in the small font at
                // window 3's (8,10) = (200,130).
                if let Some((name, _, qty)) = &self.quantity {
                    crate::battle::draw_panel(fb, 48, 120, 128, 32, panel, border);
                    // `gText_WithdrawHowMany` / `gText_DepositHowManyStrVars1`:
                    // "<verb> how many\n{ITEM}(s)?".
                    let verb = if self.page == 3 { "Withdraw" } else { "Deposit" };
                    let shown = firered_data::ItemDb::shared().display_name(name);
                    crate::battle::draw_text(fb, 48, 122, &format!("{verb} how many"), ink);
                    crate::battle::draw_text(fb, 48, 132, &format!("{shown}(s)?"), ink);
                    crate::battle::draw_panel(fb, 192, 120, 40, 32, panel, border);
                    crate::battle::draw_text_small(
                        fb,
                        200,
                        130,
                        &format!("x{:03}", qty),
                        ink,
                        ink,
                    );
                    // …and its own arrow pair
                    // (`ItemPc_PlaceWithdrawQuantityScrollIndicatorArrows`:
                    // centred x 212 at y 120 / 152, i.e. the art at (204, 112)
                    // and (204, 144), both always up).
                    crate::battle::draw_scroll_arrow(fb, 204, 112, 2, self.frame, 1);
                    crate::battle::draw_scroll_arrow(fb, 204, 144, 3, self.frame, -1);
                    return;
                }
                // The WITHDRAW / GIVE / CANCEL submenu rides at the ROM's
                // subwindow spot, over the window's own row.
                if let Some(sel) = self.submenu {
                    crate::battle::draw_panel(fb, 48, 120, 96, 32, panel, border);
                    for (i, label) in ["WITHDRAW", "GIVE", "CANCEL"].iter().enumerate() {
                        let y = 122 + i as i32 * 10;
                        if sel as usize == i {
                            crate::battle::draw_cursor(fb, 52, y);
                        }
                        crate::battle::draw_text_small(fb, 62, y, label, ink, ink);
                    }
                }
                // The CANCEL row shows the return arrow
                // (`CreateItemMenuIcon(ITEMS_COUNT, …)`).
                let icon = icon_name
                    .as_deref()
                    .and_then(|n| db.icon(n))
                    .or_else(|| db.cancel_icon());
                if let Some(icon) = icon {
                    crate::battle::draw_item_icon(
                        fb,
                        &icon,
                        crate::battle::ITEM_MENU_ICON.0,
                        crate::battle::ITEM_MENU_ICON.1,
                    );
                }
            }
            _ => {}
        }
    }
}
