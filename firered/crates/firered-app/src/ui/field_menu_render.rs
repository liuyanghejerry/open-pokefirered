//! Field menu render for single battles and field menus.

use super::*;

impl StartMenu {

    pub(crate) fn draw_give_party_faded(&self, fb: &mut FrameBuffer,
        party: &[Mon], fade: &crate::fade::PaletteFade, std_message_visible:bool) {
        let refs: Vec<_> = party.iter().collect();
        let rows = self.field_party_actions(&refs);
        let labels: Vec<_> = rows.iter().map(|(label, _)| label.as_str()).collect();
        let action_menu = match self.state {
            MenuState::MonMenu => Some(crate::party_menu::ActionMenu::rows(&labels, self.sub_cursor)),
            MenuState::MailMenu {row} | MenuState::ItemMenu {row} => {
                let item = matches!(self.state, MenuState::ItemMenu { .. });
                Some(crate::party_menu::ActionMenu {
                    items: if item { &ITEM_ROWS } else { &MAIL_ROWS }, cursor:row,
                    rect:Some(if item {ITEM_WINDOW} else {MAIL_WINDOW}),
                    message:Some(if item {"Do what with an item?"} else {MAIL_MSG}),
                })
            }
            _ => None,
        };
        crate::party_menu::draw_palette_faded_with_std_message(fb,
            firered_data::party_menu::Layout::Single,
            &crate::party_menu::PartyScreen {
                party:&refs, slot_id:(self.party_cursor < refs.len()).then_some(self.party_cursor),
                on_field:&[], age:self.party_age,
                message:if action_menu.is_some() {""} else {self.message.as_str()}, action_menu,
                move_window:None,
                field_move_desc:if self.state==MenuState::MonMenu {
                    labels.get(self.sub_cursor).and_then(|label|firered_data::party_menu::field_move_description(label))
                } else {None},
            }, fade, std_message_visible);
    }

    pub fn draw(
        &self,
        fb: &mut FrameBuffer,
        party: &[firered_data::Mon],
        money: u32,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        dex_caught: &[String],
    dex_personalities: firered_data::save::DexPersonalities,
        dex_entries: &firered_data::DexEntries,
        footprints: &firered_data::Footprints,
        // The habitat page's own markers (`firered_data::dex_area`: the wild
        // tables walked through the map sections, docs/regression-m669).
        dex_area_markers: &[firered_data::dex_area::AreaMarker],
        icons: &firered_data::IconDb,
        player_name: &str,
        trainer_id: u32,
        play_hours: u16,
        play_minutes: u16,
        player_female: bool,
        defeated: &[String],
        current_section: Option<&firered_data::region_map::MapSection>,
        fame_met_flags: &[String],
        // A live field message box on top of the menu (`self.dialogue`): the
        // screens that draw their own window 7 (the learn-move screen) print
        // this instead of their own line, exactly like the ROM's boxes.
        overlay: Option<&str>,
        overlay_choice: Option<&(Vec<String>, usize)>,
    ) {
        self.draw_with_catalog(Pokedex::shared(),fb,party,money,bag,items,dex_seen,dex_caught,dex_personalities,dex_entries,footprints,dex_area_markers,icons,player_name,trainer_id,play_hours,play_minutes,player_female,defeated,current_section,fame_met_flags,overlay,overlay_choice);
    }

    pub fn draw_with_catalog(
        &self,
        dex: &Pokedex,
        fb: &mut FrameBuffer,
        party: &[firered_data::Mon],
        money: u32,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        dex_caught: &[String],
        dex_personalities: firered_data::save::DexPersonalities,
        dex_entries: &firered_data::DexEntries,
        footprints: &firered_data::Footprints,
        // The habitat page's own markers (`firered_data::dex_area`: the wild
        // tables walked through the map sections, docs/regression-m669).
        dex_area_markers: &[firered_data::dex_area::AreaMarker],
        icons: &firered_data::IconDb,
        player_name: &str,
        trainer_id: u32,
        play_hours: u16,
        play_minutes: u16,
        player_female: bool,
        defeated: &[String],
        current_section: Option<&firered_data::region_map::MapSection>,
        fame_met_flags: &[String],
        // A live field message box on top of the menu (`self.dialogue`): the
        // screens that draw their own window 7 (the learn-move screen) print
        // this instead of their own line, exactly like the ROM's boxes.
        overlay: Option<&str>,
        overlay_choice: Option<&(Vec<String>, usize)>,
    ) {
        if self.draw_field_summary_flow_with_catalog(dex, icons, fb, party, player_name, trainer_id) { return; }
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        match self.state {
            MenuState::Root => {
                if let Some(style)=crate::studio_ui::start_menu() {
                    self.draw_authored_root(fb,style,player_name);
                    crate::game::apply_black_fade(fb,self.fade.y());
                    return;
                }
                // Progressive draw (DoDrawStartMenu): blank -> window -> items
                // 2 per frame -> cursor. `age` advances in update(); a freshly
                // created menu shows nothing on the first frames, exactly like
                // the hardware task.
                //
                // Labels start at x184 with ink rows15 apart; the cursor is
                // at x177. The window height follows the native item count.
                // CreateStartMenuWindow: (22,1), width7 tiles, height
                // item_count*2-1 tiles, with the standard frame's border.
                let (bx0, by0, bx1, by1) = (169, 1, 238, self.root_items().len() as i32 * 16 + 6);
                let first = self.root_first;
                if self.age >= 3 {
                    draw_field_window(fb, bx0, by0, bx1, by1);
                }
                // Native state3 draws the Safari stats window at tile(1,1),
                // size10x4. Counters use the ROM's right-aligned widths.
                if self.age >= 4 && self.safari_menu {
                    if let Some((steps, balls)) = self.safari_stats {
                        draw_field_window(fb, 1, 1, 94, 46);
                        draw_text_shadow_ls(fb, 12, 11, &format!("{:>3}/600", steps), ROOT_INK, MENU_INK_SHADOW, 0);
                        draw_text_shadow_ls(fb, 12, 27, &format!("BALLS  {:>2}", balls), ROOT_INK, MENU_INK_SHADOW, 0);
                    }
                }
                if self.age >= 4 {
                    let shown = ((self.age - 4) as usize * 2).min(self.root_items().len());
                    for (row, i) in (first..self.root_items().len())
                        .take(Self::ROOT_ROWS)
                        .enumerate()
                    {
                        if i >= shown {
                            break;
                        }
                        let item = self.root_items()[i];
                        // gText_MenuPlayer is `{PLAYER}`: the trainer-card row
                        // prints the player's name, not the word.
                        let label = if item == "PLAYER" && !player_name.is_empty() {
                            player_name
                        } else {
                            item
                        };
                        // Ink rows land on the ROM's (11 + 15i): the glyph
                        // cell sits four rows above its ink.
                        draw_text_shadow_ls(
                            fb,
                            bx0 + 15,
                            by0 + 7 + row as i32 * 15,
                            label,
                            ROOT_INK,
                            MENU_INK_SHADOW,
                            0,
                        );
                    }
                }
                // Help bar (help_message.c): the window at tilemapTop 15
                // (30x5 tiles) spans the bottom 40 px and shows the
                // highlighted row's description. Bands and the two text lines
                // are measured off the ROM frame (docs/regression-m393).
                if self.age >= 3 {
                    let dark = Rgba::new(0, 82, 115, 255);
                    let light = Rgba::new(16, 173, 222, 255);
                    let fill = Rgba::new(0, 123, 198, 255);
                    let shade = Rgba::new(0, 115, 140, 255);
                    let mut rows: Vec<(i32, Rgba)> = vec![(120, dark), (121, dark), (122, light)];
                    rows.extend((123..=156).map(|y| (y, fill)));
                    rows.push((157, shade));
                    rows.push((158, dark));
                    rows.push((159, dark));
                    for (y, c) in rows {
                        for x in 0..SCREEN_W {
                            fb.set_pixel(x as u32, y as u32, c);
                        }
                    }
                }
                if self.age >= self.root_draw_frames() {
                    let descs = firered_data::battle_bg::menu_descs();
                    let desc = if self.safari_menu && self.cursor == 0 {
                        Some("Retire from the SAFARI GAME and return to\nthe registration counter.")
                    } else { descs.get(self.root_action_index()).map(|s| s.as_str()) };
                    if let Some(desc) = desc {
                        for (i, line) in desc.split('\n').take(2).enumerate() {
                            draw_text_shadow_ls(
                                fb,
                                2,
                                125 + i as i32 * 15,
                                line,
                                Rgba::new(255, 255, 255, 255),
                                Rgba::new(99, 99, 99, 255),
                                0,
                            );
                        }
                    }
                    let row = (self.cursor as usize).saturating_sub(first);
                    draw_field_menu_cursor(
                        fb,
                        bx0 + 8,
                        by0 + 9 + row as i32 * 15,
                        ROOT_INK,
                        MENU_INK_SHADOW,
                    );
                    if !self.message.is_empty() {
                        draw_text_shadow_ls(
                            fb,
                            bx0 + 10,
                            by1 - 14,
                            &self.message,
                            ROOT_INK,
                            MENU_INK_SHADOW,
                            0,
                        );
                    }
                }
                // The menu's own software fade: the party page's entry dims
                // the list to black before its load (M650), and a page that
                // returned through CB2_ReturnToFieldWithOpenMenu redraws
                // under black before the field fades back in.
                crate::game::apply_black_fade(fb, self.fade.y());
            }
            // A live card is drawn by Game before the field/START overlay.
            // Keep this delegated tag black until its CB2 has initialized.
            MenuState::Player => fb.clear(Rgba::BLACK),
            MenuState::Option => {
                self.draw_option_screen(fb, self.fade.y());
            }
            MenuState::Dex if self.dex_list => {
                // The open ordered list (M667's NUMERICAL MODE, and M670's
                // four characteristic modes).
                let rows = self.dex_order.species_with_catalog(dex_seen, dex_caught, dex, dex_entries);
                draw_dex_list_with_catalog(
                    dex,
                    fb,
                    self.cursor,
                    &rows,
                    dex_seen,
                    dex_caught,
                    self.dex_order.header(),
                    self.frame,
                );
            }
            MenuState::Dex => {
                // The table of contents (`Pokedex_InitScreen`'s backgrounds
                // plus the list windows, src/pokedex_screen.c:290-340).
                draw_pokedex_toc_with_catalog(dex, fb, self.cursor, dex_seen, dex_caught, self.dex_age);
            }
            MenuState::DexDetail => {
                // The mon page (`DexScreen_DrawMonDexPage`, M668): the list's
                // own furniture under BG3's panel, the stats and flavor text
                // in the windows' positions and the front pic at full size.
                if let Some(sp) = &self.detail_species {
                    let caught = dex_caught.iter().any(|s| s == sp);
                    let front = icons.front_for(sp,dex_personalities.get(sp));
                    draw_dex_mon_page_with_catalog(
                        dex,
                        fb,
                        sp,
                        dex.national_no(sp).unwrap_or(0),
                        caught,
                        dex_entries.get(sp),
                        footprints.get(sp),
                        front.as_deref(),
                        "POKéMON LIST",
                        false,
                    );
                }
            }
            MenuState::DexCategory if self.dex_registration.is_some() => {
                // The registration screen (`Task_DexScreen_RegisterMonTo
                // Pokedex`): the habitat page that carries the new plate, its
                // cursor, the mon page and the box growing out of the plate
                // between them — each on its own frame of the task's clock.
                let reg = self.dex_registration.as_ref().expect("just matched");
                // The field-side page (the `open_dex_entry` path the scenes and
                // tests kept) has no `DexInfo` behind it: its own beat clock is
                // the blend, as it was before M862.
                draw_dex_registration_with_catalog(
                    dex,
                    fb,
                    reg,
                    crate::fade::FadeColor::White,
                    reg.white(),
                    dex_seen,
                    dex_caught,
                    dex_personalities,
                    dex_entries,
                    footprints,
                    icons,
                );
            }
            MenuState::DexCategory => {
                // The habitat pages (`DexScreen_CreateCategoryListGfx`, M671):
                // the cream field with up to four plates, the category's name
                // and the page counter.
                let slots =
                    dex.habitats().slots(self.dex_category, self.dex_page, dex_seen, dex_caught);
                let label = firered_data::dex_categories_gen::DEX_CATEGORIES
                    .get(self.dex_category)
                    .map(|(label, _)| *label)
                    .unwrap_or("");
                let seen = |sp: &str| dex_seen.iter().any(|s| s == sp);
                let page_count =
                    dex.habitats().renderable_page(self.dex_category, self.dex_page, &seen)
                        .max(1);
                let pages = dex.habitats().unlocked_pages(self.dex_category, &seen);
                let total = pages.len().max(1);
                let shown = pages
                    .iter()
                    .position(|p| *p == self.dex_page)
                    .map(|i| i + 1)
                    .unwrap_or(1);
                let _ = page_count;
                let page_spec = |page_no: usize,
                                 slots: &[(String, bool)],
                                 cursor: usize|
                 -> (usize, usize, usize, usize, Option<usize>, usize) {
                    (
                        page_no,
                        total,
                        cursor,
                        pages.first().copied().unwrap_or(0),
                        pages.last().copied(),
                        pages.last().copied().unwrap_or(0),
                    )
                };
                let _ = page_spec;
                match self.dex_flip {
                    None => {
                        draw_dex_category_with_catalog(
                dex,
                            fb,
                            &DexCategoryPage {
                                label,
                                page: shown - 1,
                                page_count: total,
                                slots: &slots,
                                cursor: self.dex_slot,
                                show_cursor: true,
                                outline: true,
                                tick: self.frame,
                                first_page: pages.first().copied(),
                                last_page: pages.last().copied().unwrap_or(0),
                                just_registered: false,
                            },
                            icons,
                            dex_personalities,
                        );
                    }
                    Some(f) => {
                        // The columns carry one page: the one being left,
                        // until a left flip's own reveal starts.
                        // The columns carry the page being left until the
                        // flip's own new page is drawn (`case 4` for a left
                        // flip, `case 8` for a right one).
                        let src_page = if (f.left && f.phase >= 1) || f.phase >= 2 {
                            self.dex_page
                        } else {
                            f.old
                        };
                        let src_no = pages.iter().position(|p| *p == src_page).unwrap_or(0);
                        let src_slots = dex.habitats().slots(
                            self.dex_category,
                            src_page,
                            dex_seen,
                            dex_caught,
                        );
                        let mut tmp = FrameBuffer::new(
                            dotzuki_engine::render_config::RenderConfig::new(
                                SCREEN_W as u32,
                                SCREEN_H as u32,
                            ),
                            Rgba::rgb(0, 0, 0),
                        );
                        draw_dex_category_with_catalog(
                dex,
                            &mut tmp,
                            &DexCategoryPage {
                                label,
                                page: src_no,
                                page_count: total,
                                slots: &src_slots,
                                cursor: 0,
                                show_cursor: false,
                                outline: false,
                                tick: self.frame,
                                first_page: pages.first().copied(),
                                last_page: pages.last().copied().unwrap_or(0),
                                just_registered: false,
                            },
                            icons,
                            dex_personalities,
                        );
                        // The sheet's blank column tile (`0x00C`, slot 7).
                        let tiles = firered_data::pokedex_gen::DEX_TILES;
                        let tan_slot = (tiles[12 * 32] >> 4) as usize;
                        let tp = firered_data::pokedex_gen::DEX_PALETTE[tan_slot];
                        let tan = Rgba::rgb(tp[0], tp[1], tp[2]);
                        let mask = f.mask.map(|row| {
                            &firered_data::pokedex_gen::PAGE_TURN_COLUMNS
                                [(row as usize).min(9)]
                        });
                        for y in 0..SCREEN_H as u32 {
                            for x in 0..SCREEN_W as u32 {
                                let col = (x / 8) as usize;
                                let src = mask.map(|m| m[col]).unwrap_or(col as u8);
                                let px = if src == 30 {
                                    tan
                                } else {
                                    tmp.get_pixel((src as u32 * 8 + x % 8) as u32, y)
                                        .unwrap_or(tan)
                                };
                                fb.set_pixel(x, y, px);
                            }
                        }
                        // The palette fade, with the bands (bank 15) left out
                        // of `0x7FFF`.
                        if f.fade > 0 {
                            let y = f.fade.min(16) as u32;
                            for band_y in 16..SCREEN_H as u32 - 16 {
                                for x in 0..SCREEN_W as u32 {
                                    if let Some(px) = fb.get_pixel(x, band_y) {
                                        let mix = |a: u8, b: u8| -> u8 {
                                            let a5 = (a as u32) >> 3;
                                            let b5 = (b as u32) >> 3;
                                            let n5 = (a5 * (16 - y) + b5 * y + 8) / 16;
                                            ((n5 << 3) | (n5 >> 2)) as u8
                                        };
                                        fb.set_pixel(
                                            x,
                                            band_y,
                                            Rgba::rgb(
                                                mix(px.r, tp[0]),
                                                mix(px.g, tp[1]),
                                                mix(px.b, tp[2]),
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            MenuState::DexArea => {
                // The habitat page (`DexScreen_DrawMonAreaPage`, M669): the
                // double panel, the SIZE box, the Kanto map with its markers
                // and the two silhouette sprites.
                if let Some(sp) = &self.detail_species {
                    let front = icons.front_for(sp, dex_personalities.get(sp));
                    let types: Vec<String> = dex
                        .species(sp)
                        .map(|sd| sd.types.clone())
                        .unwrap_or_default();
                    let trainer = firered_data::battle_bg::trainer_pic(if player_female {
                        "TRAINER_PIC_LEAF"
                    } else {
                        "TRAINER_PIC_RED"
                    });
                    draw_dex_area_with_catalog(
                        dex,
                        fb,
                        &DexAreaPage {
                            species: sp,
                            dex_no: dex
                                .national_no(sp)
                                .unwrap_or(0),
                            caught: dex_caught.iter().any(|s| s == sp),
                            types: &types,
                            entry: dex_entries.get(sp),
                            icon: icons.icon_for(sp,dex_personalities.get(sp)),
                            front: front.as_deref(),
                            trainer: trainer.map(|t| t.pixels),
                            markers: dex_area_markers,
                        },
                    );
                }
            }
            MenuState::Bag => {
                // The bag page is the shared screen (`draw_bag_page`): the
                // battle bag draws the very same one.
                draw_bag_page_at(fb, bag, items, self.bag_pocket, self.cursor, player_female, self.bag_first);
                let row_ink = Rgba::new(99, 99, 99, 255);
                let row_shadow = Rgba::new(214, 214, 206, 255);
                let list = Self::pocket_items(bag, items, self.bag_pocket);
                // The row cursor is the field menus' ▶ (measured off the ROM
                // frame at x 90, one row above its label).
                draw_field_menu_cursor(fb, 90, 12 + self.cursor.saturating_sub(self.bag_first) as i32 * 16, row_ink, row_shadow);
                // The A menu (`OpenContextMenu`): the option window at
                // `sWindowTemplates[10 + n - 1]` (the bag's own user frame) and
                // the "«item» is selected." line in window 6 (the std frame),
                // both over the bottom bar.
                if let Some(menu) = self.bag_menu.as_ref() {
                    // The toss chain hides the option window while it runs
                    // (`HideBagWindow(10)` in `Task_TossItem_SelectMultiple`).
                    if menu.toss.is_none() {
                        draw_bag_option_window(fb, menu.rows, menu.cursor);
                    }
                    // The toss chain's own screens: the amount strip (window 0
                    // at (24,15) 5x4) with its arrows, the YES/NO (window 3),
                    // and the "…is selected." line otherwise.
                    let name = list
                        .get(self.cursor)
                        .map(|(n, _)| items.display_name(n))
                        .unwrap_or_default();
                    let (x6, y6, w6, h6) = BAG_WINDOWS[4];
                    match menu.toss.as_ref() {
                        None => draw_bag_selected_line(fb, &name),
                        Some(_) => {
                            draw_std_window(fb, x6 - 6, y6 - 6, x6 + w6 + 5, y6 + h6 + 5);
                            let msg = menu.message(&name).unwrap_or_default();
                            for (i, l) in msg.split('\n').take(2).enumerate() {
                                draw_text_shadow_ls(
                                    fb,
                                    x6,
                                    y6 + 2 + i as i32 * 16,
                                    l,
                                    row_ink,
                                    row_shadow,
                                    1,
                                );
                            }
                            if let Some(qty) = menu.quantity() {
                                let (sx, sy) = (24 * 8, 15 * 8);
                                draw_user_window(fb, sx, sy, 40, 32);
                                draw_text_small(
                                    fb,
                                    sx + 4,
                                    sy + 10,
                                    &format!("×{:03}", qty),
                                    row_ink,
                                    row_shadow,
                                );
                                crate::battle::draw_scroll_arrow(fb, 204, 112, 2, self.frame, 1);
                                crate::battle::draw_scroll_arrow(fb, 204, 144, 3, self.frame, -1);
                            }
                            if let Some(yes) = menu.yes_no() {
                                let (yx, yy) = (23 * 8, 15 * 8);
                                draw_user_window(fb, yx, yy, 48, 32);
                                for (i, label) in ["YES", "NO"].iter().enumerate() {
                                    draw_text_shadow_ls(
                                        fb,
                                        yx + 12,
                                        yy + 2 + i as i32 * 16,
                                        label,
                                        row_ink,
                                        row_shadow,
                                        0,
                                    );
                                }
                                let row = yy + 2 + if yes { 0 } else { 16 };
                                draw_text_shadow_ls(fb, yx + 1, row, "▶", row_ink, row_shadow, 0);
                            }
                        }
                    }
                }
                // Its own palette fade (`BeginNormalPaletteFade`, PALETTES_ALL)
                // over everything the page drew.
                crate::game::apply_black_fade(fb, self.fade.y());
            }
            MenuState::Party => {
                // The field POKéMON page is the ROM's own party screen
                // (PARTY_LAYOUT_SINGLE; src/party_menu.c), the same one the
                // battles' switch pickers draw.
                let mut refs: Vec<&firered_data::pokedex::Mon> = party.iter().collect();
                if let Some(slide) = self.party_slide.as_ref().filter(|s| !s.onscreen) {
                    if slide.from < refs.len() && slide.to < refs.len() {
                        refs[slide.from] = &slide.pre_from;
                        refs[slide.to] = &slide.pre_to;
                    }
                }
                let mut switch_slots = [0usize; 2];
                let on_field: &[usize] = if let Some(slide) = self.party_slide.as_ref() {
                    switch_slots = [slide.from, slide.to];
                    &switch_slots
                } else if let Some(from) = self.party_grab {
                    switch_slots[0] = from;
                    &switch_slots[..1]
                } else {
                    &[]
                };
                // The window's own line is the ROM's "Choose a POKéMON."
                // unless switching ("Move to where?", PARTY_MSG_MOVE_TO_WHERE)
                // or an item/refusal message is active.
                let prompt = if self.target_bag_slot.is_some() {
                    "Use on which POKéMON?"
                } else if self.party_grab.is_some() || self.party_slide.is_some() {
                    "Move to where?"
                } else if !self.message.is_empty() {
                    self.message.as_str()
                } else {
                    let usable = refs.iter().filter(|m| m.hp > 0 || m.is_egg).count();
                    firered_data::party_menu::choose_mon_message(usable, false)
                };
                let slot_offsets = self.party_slide.as_ref().map(|s| s.slot_x_offsets()).unwrap_or([0; 6]);
                crate::party_menu::draw_with_icons_and_offsets(
                    icons,
                    fb,
                    firered_data::party_menu::Layout::Single,
                    &crate::party_menu::PartyScreen {
                        party: &refs,
                        slot_id: (self.party_cursor < refs.len()).then_some(self.party_cursor),
                        on_field,
                        age: self.party_age,
                        message: prompt,
                        action_menu: None,
                        move_window: None,
                        field_move_desc: None,
                    },
                    &slot_offsets,
                );
                // `ExitPartyMenu`'s own palette fade, over the page.
                crate::game::apply_black_fade(fb, self.fade.y());
            }
            MenuState::TownMap => {
                if let Some(map) = self.native_fly_map.as_ref() {
                    map.draw(fb);
                    return;
                }
                for py in 0..SCREEN_H {
                    for px in 0..SCREEN_W {
                        fb.set_pixel(px as u32, py as u32, panel);
                    }
                }
                const GRID: i32 = 8; // px per cell
                let ox = 4;
                let oy = 16;
                if let Some(world) = firered_data::region_map::world(&self.world_region) {
                    for (i, cell) in world.cells.iter().enumerate() {
                        let c = firered_data::region_map::WORLD_COLORS[(*cell as usize).min(4)];
                        for yy in 0..GRID { for xx in 0..GRID {
                            fb.set_pixel((ox + i as i32 % world.width as i32 * GRID + xx) as u32,
                                (oy + i as i32 / world.width as i32 * GRID + yy) as u32, Rgba::rgb(c[0],c[1],c[2]));
                        }}
                    }
                    for loc in &world.locations {
                        let color = if loc.kind == "city" { Rgba::rgb(212,102,78) }
                            else if loc.kind == "route" { Rgba::rgb(231,202,114) } else { border };
                        for dy in 0..loc.height { for dx in 0..loc.width {
                            for yy in 1..GRID-1 { for xx in 1..GRID-1 {
                                fb.set_pixel((ox+(loc.x+dx)*GRID+xx) as u32,(oy+(loc.y+dy)*GRID+yy) as u32,color);
                            }}
                        }}
                    }
                    draw_text(fb, 16, 4, &world.name, ink);
                }
                // Player marker: a bright block at the current section.
                if let Some(cur) = current_section {
                    let px = ox + cur.x * GRID;
                    let py = oy + cur.y * GRID;
                    for yy in 0..GRID - 1 {
                        for xx in 0..GRID - 1 {
                            fb.set_pixel((px + xx) as u32, (py + yy) as u32, ink);
                        }
                    }
                }
                if self.fly_map_from_party {
                    // FLY list (right pane): the cursor selects a destination.
                    let list = self.fly_destinations();
                    let fit_name = |name: &str, width: usize| -> String {
                        if name.chars().count() <= width { name.into() }
                        else { format!("{}...", name.chars().take(width - 3).collect::<String>()) }
                    };
                    let heading = if list.is_empty() { "FLY".into() }
                        else { format!("FLY {}/{}", self.fly_cursor + 1, list.len()) };
                    draw_text(fb, 168, 4, &heading, ink);
                    // Reserve the bottom two lines for the selected name and controls.
                    let first = self.fly_cursor.saturating_sub(11);
                    for (i, sec) in list.iter().enumerate().skip(first).take(12) {
                        let cy = 16 + (i-first) as i32 * 10;
                        if self.fly_cursor == i { draw_cursor(fb, 162, cy); }
                        draw_text(fb, 172, cy, &fit_name(sec.name, 10), ink);
                    }
                    if let Some(sec) = list.get(self.fly_cursor) {
                        draw_text(fb, 4, 138, &fit_name(sec.name, 38), ink);
                    }
                    draw_text(fb, 4, 150, "A:FLY B:back", ink);
                } else {
                    draw_text(fb, 4, 150, "B:back", ink);
                }
                // The map's fade-in from black.
                crate::game::apply_black_fade(fb, self.fade.y());
            }
            MenuState::Fame => {
                for py in 0..SCREEN_H {
                    for px in 0..SCREEN_W {
                        fb.set_pixel(px as u32, py as u32, panel);
                    }
                }
                draw_text(fb, 8, 4, "FAME CHECKER", ink);
                // Left: the 16 notables; met ones show their name, the rest
                // show "?????" (fame_checker.c question-mark sprite).
                let keys: Vec<&str> =
                    firered_data::fame_checker::PEOPLE.iter().map(|p| p.0).collect();
                let names: Vec<&str> =
                    firered_data::fame_checker::PEOPLE.iter().map(|p| p.1).collect();
                let fame_met: Vec<String> = fame_met_flags
                    .iter()
                    .filter_map(|f| f.strip_prefix("fame_").map(|s| s.to_string()))
                    .collect();
                for (i, name) in names.iter().enumerate() {
                    let cy = 18 + i as i32 * 8;
                    if self.fame_cursor == i {
                        draw_cursor(fb, 4, cy);
                    }
                    let met = fame_met.iter().any(|f| f.starts_with(keys[i]));
                    let label = if met { *name } else { "?????" };
                    draw_text(fb, 14, cy, label, if met { ink } else { Rgba::rgb(0xA8, 0xA8, 0xA8) });
                }
                // Right: the unlocked pages of the highlighted person.
                let key = keys[self.fame_cursor.min(15)];
                let mut any = false;
                let mut py = 18;
                for n in 0..6 {
                    let flag = format!("fame_{}_{}", key, n);
                    if !fame_met_flags.iter().any(|f| *f == flag) {
                        continue;
                    }
                    let _ = &fame_met;
                    any = true;
                    let fc = firered_data::fame_checker::FameChecker::load();
                    for (li, line) in fc.page(key, n).lines().enumerate().take(9) {
                        draw_text(fb, 84, py + li as i32 * 8, line, Rgba::rgb(0x80, 0x80, 0x80));
                    }
                    py += 8;
                }
                if !any {
                    draw_text(fb, 84, 18, "Nothing recorded yet...", Rgba::rgb(0x80, 0x80, 0x80));
                }
                draw_text(fb, 84, 150, "B:back", ink);
            }
            MenuState::MoveChoice => {
                // The MOVE MANIAC's own list draws the ROM's
                // `learn_move.c` screen (plate background, info chips,
                // description and the list) instead of the engine panel.
                if !self.move_choice_list.is_empty() {
                    set_user_frame_type(self.frame_type);
                    let mon = self.move_choice_mon.and_then(|i| party.get(i));
                    let move_name = self.move_choice_list.get(self.sub_cursor).cloned();
                    let mv = move_name.as_deref().and_then(|n| mon.map(|_| n)).and_then(|n| {
                        dex.move_(n)
                    });
                    crate::learn_move::draw(
                        fb,
                        &crate::learn_move::LearnMoveScreen {
                            rows: &self.move_choice_list,
                            cursor: self.sub_cursor,
                            scroll: usize::from(self.move_choice_position.scroll),
                            move_name: move_name.as_deref(),
                            type_id: mv.map(|m| m.type_id).unwrap_or(255),
                            power: mv.map(|m| m.power as u16).unwrap_or(0),
                            accuracy: mv.map(|m| m.accuracy as u16).unwrap_or(0),
                            pp: mv.map(|m| m.pp as u16).unwrap_or(0),
                            description: move_name
                                .as_deref()
                                .and_then(firered_data::summary::move_text)
                                .unwrap_or(""),
                            message: overlay.unwrap_or(&self.message),
                            phase: self.frame as u8,
                            choice: overlay_choice.cloned(),
                        },
                    );
                    return;
                }
                // Move chooser list (Ether/PP-Up slot pick or the TM/HM
                // forget flow): the four slots of the targeted member with
                // their PP.
                let rows = 4;
                let (x, y, w, h) = (SCREEN_W - 130, 16, 124, 18 + rows as i32 * 12);
                draw_panel(fb, x, y, w, h, panel, border);
                let title = match &self.move_ctx {
                    Some((item, _)) => format!("Use {} on...", item),
                    None => "Choose a move".to_string(),
                };
                draw_text(fb, x + 6, y + 5, &title, ink);
                let moves: &[(String, u8)] = match &self.move_ctx {
                    Some((_, mon)) => party.get(*mon).map(|m| &m.moves[..]).unwrap_or(&[]),
                    None => &[],
                };
                for i in 0..rows {
                    let cy = y + 18 + i as i32 * 12;
                    if self.sub_cursor == i {
                        draw_cursor(fb, x + 5, cy);
                    }
                    match moves.get(i) {
                        Some((name, pp)) => {
                            draw_text(fb, x + 16, cy, move_label(name), ink);
                            draw_text(fb, x + 96, cy, &format!("{pp}"), Rgba::rgb(0xA8, 0xA8, 0xA8));
                        }
                        None => {
                            draw_text(fb, x + 16, cy, "-", Rgba::rgb(0xA8, 0xA8, 0xA8));
                        }
                    }
                }
            }
            MenuState::MonMenu => {
                // The party page with its action window over it
                // (`DisplaySelectionWindow`; the ROM redraws the page's own
                // message as the window's "Do what with this POKéMON?").
                let refs: Vec<&firered_data::pokedex::Mon> = party.iter().collect();
                let rows = self.field_party_actions(&refs);
                let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
                crate::party_menu::draw_with_icons(icons,
                    fb,
                    firered_data::party_menu::Layout::Single,
                    &crate::party_menu::PartyScreen {
                        party: &refs,
                        slot_id: Some(self.party_cursor),
                        on_field: &[],
                        age: self.party_age,
                        message: "",
                        action_menu: Some(crate::party_menu::ActionMenu::rows(
                            &labels,
                            self.sub_cursor,
                        )),
                        move_window: None,
                        // The field-move band (`ToggleFieldMoveDescription
                        // Window`): the row's own line while the cursor is on
                        // a field move, nothing otherwise.
                        field_move_desc: labels
                            .get(self.sub_cursor)
                            .and_then(|l| firered_data::party_menu::field_move_description(l)),
                    },
                );
            }
            MenuState::MailMenu { row } | MenuState::ItemMenu { row } => {
                // The page with the mail's own window over it: the same
                // selection window as the action list, in
                // `sMailReadTakeWindowTemplate` (19, 13) 10x6 and with the
                // mail's own line (`PARTY_MSG_DO_WHAT_WITH_MAIL`).
                let refs: Vec<&firered_data::pokedex::Mon> = party.iter().collect();
                crate::party_menu::draw_with_icons(icons,
                    fb,
                    firered_data::party_menu::Layout::Single,
                    &crate::party_menu::PartyScreen {
                        party: &refs,
                        slot_id: Some(self.party_cursor),
                        on_field: &[],
                        age: self.party_age,
                        message: "",
                        action_menu: Some(crate::party_menu::ActionMenu {
                            items: if matches!(self.state,MenuState::ItemMenu { .. }) { &ITEM_ROWS } else { &MAIL_ROWS },
                            cursor: row,
                            rect: Some(if matches!(self.state,MenuState::ItemMenu { .. }) { ITEM_WINDOW } else { MAIL_WINDOW }),
                            message: Some(if matches!(self.state,MenuState::ItemMenu { .. }) { "Do what with an item?" } else { MAIL_MSG }),
                        }),
                        move_window: None,
                        field_move_desc: None,
                    },
                );
            }
            MenuState::Summary => self.draw_summary_with_catalog(dex, icons, fb,party,player_name,trainer_id),
            MenuState::PartyItem => {
                // Holdable items (ITEMS pocket) for the selected member.
                let (x, y, w, h) = (SCREEN_W - 132, 4, 128, 124);
                draw_panel(fb, x, y, w, h, panel, border);
                let list = Self::pocket_items(bag, items, 0);
                if list.is_empty() {
                    draw_text(fb, x + 16, y + 6, "No items!", ink);
                }
                for (i, (name, count)) in list.iter().enumerate() {
                    let cy = y + 6 + i as i32 * 14;
                    if self.sub_cursor == i {
                        draw_cursor(fb, x + 5, cy);
                    }
                    draw_text(fb, x + 16, cy, name, ink);
                    draw_text(fb, x + 92, cy, &format!("x{}", count), ink);
                }
                draw_text(fb, x + 16, y + 112, "Give to which POKéMON?", ink);
            }
        }
    }
}
