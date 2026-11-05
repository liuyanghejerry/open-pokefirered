use super::*;

impl FireRedGame {
    /// One frame of a `special`'s overlay (M576). Returns true while the
    /// overlay owns the frame; the party page's arm returns false so the menu
    /// branch goes on to feed it input (it clears the overlay itself when the
    /// pick lands).
    pub(super) fn tick_script_overlay(&mut self, input: &InputState) -> bool {
        let Some(overlay) = self.script_overlay.take() else {
            return false;
        };
        match overlay {
            ScriptOverlay::PartyPick => {
                // The party page owns the frames through `self.menu`; the
                // pick's handler clears this overlay.
                self.script_overlay = Some(ScriptOverlay::PartyPick);
                false
            }
            ScriptOverlay::ListMenu { cursor, top } => {
                // The original common list controller owns input precedence,
                // repeated D-pad, centered scrolling and non-wrapping bounds.
                use firered_data::list_menu as lm;
                let id = self.vars.get("VAR_0x8004");
                let (rows, shown) = lm::rows(id).expect("admitted script list");
                // Task0 samples the prior scroll before the Task8 list input.
                if let Some(arrows) = &mut self.script_list_arrows {
                    arrows.callback(top as u16, (rows.len()-shown) as u16);
                }
                let mut position = crate::storage_item_bag::BagPosition {
                    scroll: top as u16,
                    row: (cursor - top) as u16,
                };
                let (answer, changed) = position.process(input.pressed_mask(), repeated_keys(),
                    rows.len() as u16, shown as u16, false);
                let top = usize::from(position.scroll);
                let cursor = top + usize::from(position.row);
                if changed { self.sfx.play(firered_data::sfx::SE_SELECT); }
                if answer != -1 {
                    self.script_list_arrows = None;
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    // data[6]==1 suspends BADGES; powder (data[6]==0), B,
                    // and the last EXIT row destroy their list instead.
                    self.list_menu_saved = if id == lm::LISTMENU_BADGES
                        && answer >= 0 && answer as usize != rows.len()-1 {
                        Some((cursor, top))
                    } else { None };
                    self.vars.set("VAR_RESULT", if answer == -2 {
                        lm::ANSWER_CANCEL
                    } else { answer as u16 });
                } else {
                    self.script_overlay = Some(ScriptOverlay::ListMenu { cursor, top });
                }
                true
            }
            ScriptOverlay::StudioFerry { mut cursor, mut top } => {
                let rows=self.studio_ferry_destinations();
                let last=rows.len();cursor=cursor.min(last);let mut answer=None;
                if input.is_just_pressed(GbButton::B)||input.is_just_pressed(GbButton::Start){answer=Some(127)}
                else if input.is_just_pressed(GbButton::A){answer=Some(rows.get(cursor).map(|r|r.0).unwrap_or(127))}
                else if input.is_just_pressed(GbButton::Down){cursor=if cursor>=last{0}else{cursor+1}}
                else if input.is_just_pressed(GbButton::Up){cursor=if cursor==0{last}else{cursor-1}}
                if cursor<top{top=cursor}if cursor>=top+8{top=cursor+1-8}
                if let Some(value)=answer{self.vars.set("VAR_RESULT",value);self.script_overlay=None;}
                else{self.script_overlay=Some(ScriptOverlay::StudioFerry{cursor,top});}true
            }
            ScriptOverlay::Seagallop { page, mut cursor } => {
                let rows = self.seagallop_rows(page);
                let last = rows.len().saturating_sub(1);
                // The same handler the `multichoice` windows use
                // (`CreateMCMenuInputHandlerTask`): up/down, wrapping (5-6
                // rows > 3), A answers with the row, B with the cancel
                // (`Task_MultichoiceMenu_HandleInput`, src/script_menu.c:808).
                let mut answer = None;
                if input.is_just_pressed(GbButton::B) {
                    answer = Some(firered_data::multichoice::SCR_MENU_CANCEL);
                } else if input.is_just_pressed(GbButton::A) {
                    answer = Some(cursor as u16);
                } else if input.is_just_pressed(GbButton::Down) {
                    cursor = if cursor >= last { 0 } else { cursor + 1 };
                } else if input.is_just_pressed(GbButton::Up) {
                    cursor = if cursor == 0 { last } else { cursor - 1 };
                }
                if let Some(v) = answer {
                    self.vars.set("VAR_RESULT", v);
                    self.script_overlay = None;
                } else {
                    self.script_overlay = Some(ScriptOverlay::Seagallop { page, cursor });
                }
                true
            }
            ScriptOverlay::Ferry { mut frame } => {
                frame += 1;
                // Script overlays return before the field's fade clock; advance this scene here.
                self.field_fade_in = None;
                self.fade_color = (0.0, 0.0, 0.0);
                self.fade_level = if frame < 16 {1.0-frame as f32/16.0}
                    else if frame > 140 {((frame-140) as f32/20.0).min(1.0)} else {0.0};
                // `Task_Seagallop_1` (:281-295): 140 frames of scrolling
                // sea, then the music fades and the screen goes black.
                if frame == 140 {
                    self.sfx.bgm(firered_data::sfx::MUS_NONE);
                }
                if frame >= 160 {
                    // `Task_Seagallop_3` (:298-320): `sSeag`'s warp.
                    let id = self.vars.get("VAR_0x8006");
                    if let Some((map, x, y)) = firered_data::seagallop::dock(id) {
                        self.enter_map(map, x, y);
                    }
                    self.screen_fade=None;self.fade_color=(0.0,0.0,0.0);self.fade_level=1.0;self.field_fade_in=Some(0);
                    self.enable_help_for_current_playback();
                    self.script_overlay = None;
                } else {
                    self.script_overlay = Some(ScriptOverlay::Ferry { frame });
                }
                true
            }
            ScriptOverlay::CaughtNaming => {
                self.script_overlay = Some(ScriptOverlay::CaughtNaming);
                true
            }
            ScriptOverlay::FieldNaming => {
                // Admission can install CB2 in this same field callback.
                // Only the next callback runs the naming owner.
                self.script_overlay = Some(ScriptOverlay::FieldNaming);
                true
            }
            ScriptOverlay::Trade { id, slot, mut frame } => {
                frame += 1;
                // `CB2_InGameTrade`'s own length is the trade animation; the
                // port's scene is the same span at the ROM's cadence (see the
                // notes for what is simplified).
                if frame >= TRADE_SCENE_FRAMES {
                    self.finish_in_game_trade(id, slot);
                    self.enable_help_for_current_playback();
                    self.script_overlay = None;
                } else {
                    self.script_overlay = Some(ScriptOverlay::Trade { id, slot, frame });
                }
                true
            }
            // `playslotmachine` (M580): the minigame owns the field until
            // the player leaves the machine (`CB2_RunSlotMachine`'s own end);
            // the script's `waitstate` then resumes.
            ScriptOverlay::Slots => {
                // The machine is the thing that reads input (its own arm in
                // `update`), so this arm only watches it end — and it does not
                // claim the frame.
                if self.slot_machine_script_suspended() {
                    self.script_overlay = Some(ScriptOverlay::Slots);
                } else {
                    self.script_overlay = None;
                }
                false
            }
            ScriptOverlay::ShowMon => {
                // The beat's own task (`Task_ShowMon_Outdoors`): it advances a
                // frame at a time and clears the overlay on its last step
                // (`FieldEffectActiveListRemove` + `ScriptContext_Enable`).
                if self.tick_show_mon() {
                    self.script_overlay = Some(ScriptOverlay::ShowMon);
                }
                true
            }
            ScriptOverlay::SweetScent => {
                let Some(mut effect)=self.sweet_scent.take() else { return true; };
                match effect.tick() {
                    crate::sweet_scent::Action::Wait => {
                        self.script_overlay=Some(ScriptOverlay::SweetScent);
                        self.sweet_scent=Some(effect);
                    }
                    crate::sweet_scent::Action::Encounter => {
                        if self.sweet_scent_encounter() {
                            effect.waiting_battle=true;
                            self.sweet_scent=Some(effect);
                        } else {
                            effect.fail();
                            self.sweet_scent=Some(effect);
                            self.script_overlay=Some(ScriptOverlay::SweetScent);
                        }
                    }
                    crate::sweet_scent::Action::Failed => {
                        // The native callback restores palettes before the
                        // sign-message script runs; no invented HUD notice.
                        // ScriptContext_SetupScript replaces any old context.
                        self.script_run=None;
                        assert!(self.start_script("EventScript_FailSweetScent",None));
                    }
                }
                true
            }
            ScriptOverlay::Surf => {
                // `Task_FldEffUseSurf` (src/field_effect.c:2992-3068): its own
                // steps, with the show-mon beat running *inside* them (the
                // overlay stays this one across the beat, so the chain can go
                // on to the jump and the blob).
                if self.surf_blob.is_some() {
                    self.tick_surf_blob();
                }
                if self.show_mon.is_some() {
                    self.tick_show_mon();
                }
                let running = self.tick_surf_effect();
                if running || self.show_mon.is_some() {
                    self.script_overlay = Some(ScriptOverlay::Surf);
                    return true;
                }
                false
            }
            ScriptOverlay::Waterfall => {
                // `Task_UseWaterfall` (src/field_effect.c:1613-1665): the beat
                // runs inside it too, then the crawl's own steps.
                if self.surf_blob.is_some() {self.tick_surf_blob();}
                if self.show_mon.is_some() {
                    self.tick_show_mon();
                }
                let running = self.tick_waterfall();
                if running || self.show_mon.is_some() {
                    self.script_overlay = Some(ScriptOverlay::Waterfall);
                    return true;
                }
                true // completion callback still belongs to the task
            }
            // The actual lobby sign owns both its screen callback and the
            // field-return callback; waitstate remains frozen through both.
            ScriptOverlay::TowerRecords(mut screen) => {
                use crate::trainer_tower_records::Event;
                match screen.tick(input) {
                    Event::Select => { self.sfx.play(firered_data::sfx::SE_SELECT); }
                    Event::ReloadField => {
                        let map = self.map.name().to_string();
                        self.run_map_script_now(&map, "on_resume");
                        self.run_map_script_now(&map, "on_return_to_field");
                    }
                    Event::BeginFieldFade => self.play_special_map_music(),
                    Event::Finished => {
                        self.fade_level = 0.0;
                        // Keep this callback's input from re-opening the sign.
                        return true;
                    }
                    Event::None => {}
                }
                self.fade_level = if screen.draws_field() {
                    screen.field_coefficient() as f32 / 16.0
                } else { 0.0 };
                self.script_overlay = Some(ScriptOverlay::TowerRecords(screen));
                true
            }
            // ShowResultsBoard is a separate, unused field window with no
            // input of its own; CloseResultsBoard removes that window.
            ScriptOverlay::TowerBoard => {
                if !self.tower_board || self.script_run.is_none() {
                    self.tower_board = false;
                    self.script_overlay = None;
                } else {
                    self.script_overlay = Some(ScriptOverlay::TowerBoard);
                }
                true
            }
            // Observation of the installed callback, never a menu-absence
            // heuristic for enabling ScriptContext.
            ScriptOverlay::DeleterSummary => {
                self.script_overlay = Some(ScriptOverlay::DeleterSummary);
                false
            }
        }
    }

    /// The rows `DrawSeagallopDestinationMenu` prints (`src/script_menu.c:
    /// 1255-1286`): the islands in order, skipping the one the ship is at,
    /// then "OTHER" (page 1 → page 2) and "EXIT". Page 1 covers Four..Seven,
    /// page 0 Vermilion..Four (the origin decides which).
    pub(super) fn seagallop_rows(&self, page: u8) -> Vec<String> {
        use firered_data::seagallop::{destination_name, exit_label, other_label, dest};
        let origin = self.vars.get("VAR_0x8004");
        let (mut id, count) = if page == 1 {
            (if origin < dest::FIVE_ISLAND { dest::FIVE_ISLAND } else { dest::FOUR_ISLAND }, 3usize)
        } else {
            (dest::VERMILION_CITY, 4usize)
        };
        let mut rows = Vec::new();
        while rows.len() < count {
            if id != origin {
                if let Some(name) = destination_name(id) {
                    rows.push(name.to_string());
                }
            }
            id += 1;
            if id == dest::SEVEN_ISLAND + 1 {
                id = dest::VERMILION_CITY;
            }
        }
        rows.push(other_label().to_string());
        rows.push(exit_label().to_string());
        rows
    }

    /// `CreateInGameTradePokemon` built the partner's mon; the scene's end
    /// swaps it for the one the player offered (`CB2_InGameTrade`'s trade
    /// itself does the party edit in the ROM: the offered mon leaves, the
    /// partner's joins, met at `METLOC_IN_GAME_TRADE`).
    pub(super) fn finish_in_game_trade(&mut self, id: u16, slot: usize) {
        let Some(trade) = firered_data::ingame_trades::TradeDb::load().get(id).cloned() else {
            return;
        };
        let Some(received) = self.trade_mon.take() else {
            return;
        };
        if slot >= self.party.len() {
            return;
        }
        let offered = self.party[slot].display_name().to_string();
        self.party[slot] = received;
        let name = self.party[slot].display_name().to_string();
        let ot = trade.ot_name.clone();
        let species = trade.species.clone();
        self.dex_catch_with_personality(&species,self.party[slot].personality);
        self.notice = Some(format!("{ot} sent over {name}!"));
        let _ = offered;
    }

    /// Original script-list content rectangle, encoded rows and centered arrows.
    pub(super) fn draw_list_menu(&self, fb: &mut FrameBuffer, cursor: usize, top: usize) {
        let id = self.vars.get("VAR_0x8004");
        let Some(spec) = firered_data::list_menu::spec(id) else { return };
        let rows = spec.rows;
        if rows.is_empty() { return; }
        // Task_CreateScriptListMenu overwrites the template width using
        // GetStringWidth(FONT_NORMAL), including CLEAR_TO and FONT_SMALL.
        // Its initial x=16/w=17 is not the final window geometry.
        let widest = rows.iter().map(|label| {
            let raw = firered_data::field_text_native::source(label)
                .expect("original script list label");
            crate::help_render::string_width(2, &raw)
        }).max().unwrap_or(0);
        let tiles_w = (widest + 9) / 8 + 1;
        let tile_x = spec.x.min(29 - tiles_w);
        let (wx, wy) = (tile_x * 8, spec.y * 8);
        let (ww, wh) = (tiles_w * 8, spec.h * 8);
        let visible: Vec<&[u8]> = rows.iter().skip(top).take(spec.shown).map(|label| {
            firered_data::field_text_native::source(label).expect("original script-list row")
        }).collect();
        crate::script_menu_render::draw_script_list(fb, wx, wy, ww, wh, &visible, cursor-top);
        // Native sprite coordinates are centers; the drawing helper uses
        // the top-left of its 16x16 art. Both arrows sit at the window center.
        if let Some(arrows) = &self.script_list_arrows {
            arrows.draw(fb, wx + ww / 2, 8, wh + 10);
        }
    }

    /// `DrawPlayerPowderAmount` (`src/berry_powder.c:101-106`): the vendor's
    /// 8x3-tile window at tile (1, 1) — `gOtherText_Powder` printed at the
    /// window's top-left and the amount right-aligned at (39, 12) in the small
    /// font.
    pub(super) fn draw_powder_window(&self, fb: &mut FrameBuffer) {
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        let (wx, wy) = (8, 8);
        crate::battle::draw_panel(fb, wx, wy, 8 * 8, 3 * 8, panel, border);
        let label = firered_data::text_lines::line("gOtherText_Powder").unwrap_or("POWDER");
        crate::battle::draw_text_shadow_ls(fb, wx + 2, wy + 2, label, ink, ink, 0);
        let amount = self.berry_powder.to_string();
        let w: i32 = firered_data::LatinFont::expand_codes(&amount)
            .iter()
            .map(|c| firered_data::LatinFont::width(*c) as i32)
            .sum();
        crate::battle::draw_text_shadow_ls(fb, wx + 39 + 24 - w, wy + 12, &amount, ink, ink, 0);
    }

    pub(super) fn ferry_route_available(&self,origin:u16,destination:u16)->bool {
        firered_data::seagallop::route_available(origin,destination,|f|self.has_flag(f),|v|self.vars.get(v),|i|self.bag.count(i))
    }
    pub(super) fn studio_ferry_destinations(&self)->Vec<(u16,&'static str)> {
        let origin=self.vars.get("VAR_0x8004");
        firered_data::seagallop::authored_destinations(origin).into_iter().filter(|(id,_)|self.ferry_route_available(origin,*id)).collect()
    }
    pub(super) fn draw_studio_ferry_menu(&self,fb:&mut FrameBuffer,cursor:usize,top:usize){
        let mut rows:Vec<_>=self.studio_ferry_destinations().into_iter().map(|(_,name)|name).collect();
        rows.push(firered_data::seagallop::exit_label());
        let count=rows.len().saturating_sub(top).min(8);
        let ink=Rgba::rgb(0x58,0x58,0x58);
        crate::battle::draw_panel(fb,112,4,120,count as i32*16+8,Rgba::rgb(0xF8,0xF8,0xF8),Rgba::rgb(0x40,0x40,0x40));
        for (i,row) in rows.iter().enumerate().skip(top).take(8){let y=8+(i-top) as i32*16;crate::battle::draw_text_shadow_ls(fb,124,y,row,ink,ink,0);if i==cursor{crate::battle::draw_cursor(fb,114,y);}}
        if top>0{crate::battle::draw_text_shadow_ls(fb,222,6,"^",ink,ink,0);}
        if top+count<rows.len(){crate::battle::draw_text_shadow_ls(fb,222,8+(count-1) as i32*16,"v",ink,ink,0);}
    }

    pub(super) fn draw_seagallop_menu(&self, fb: &mut FrameBuffer, page: u8, cursor: usize) {
        let rows = self.seagallop_rows(page);
        let top = if page == 1 { 2 } else { 0 };
        let (wx, wy) = (17 * 8, top * 8);
        let (ww, wh) = (11 * 8, rows.len() as i32 * 16);
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        crate::battle::draw_panel(fb, wx, wy, ww, wh, panel, border);
        for (i, row) in rows.iter().enumerate() {
            let y = wy + 2 + i as i32 * 16;
            crate::battle::draw_text_shadow_ls(fb, wx + 8, y, row, ink, ink, 0);
            if i == cursor {
                crate::battle::draw_cursor(fb, wx, y);
            }
        }
    }

    /// The crossing (`src/seagallop.c:174-247` + the two sprite callbacks
    /// :403-441): BG3's water scrolling 6 px a frame, the 64x64 ferry riding
    /// across at y 92 three pixels a frame, and a wake puff spawned every
    /// five frames behind it.
    pub(super) fn draw_seagallop_scene(&self, fb: &mut FrameBuffer, frame: u16) {
        let origin = self.vars.get("VAR_0x8004");
        let destination = self.vars.get("VAR_0x8006");
        let westbound = !firered_data::seagallop::eastbound(origin, destination);
        let scroll = frame as i32 * 6;
        let tiles=firered_data::seagallop::water_tiles();let map=firered_data::seagallop::water_map(westbound);
        let palette:Vec<_>=(0..16).map(firered_data::seagallop::water_colour).collect();
        for y in 0..SCREEN_H as usize {for x in 0..SCREEN_W as usize {
            let sx=(x+scroll as usize)%256;let k=(y/8*32+sx/8)*2;let entry=u16::from_le_bytes([map[k],map[k+1]]);
            let fx=if entry&1024!=0{7-sx%8}else{sx%8};let fy=if entry&2048!=0{7-y%8}else{y%8};
            let Some(&ink)=tiles.get((entry as usize&1023)*64+fy*8+fx)else{continue};
            hatch_put(fb,x as i32,y as i32,palette[ink as usize]);
        }}
        // The wake: one puff every five frames, each living the ROM's
        // 20/20/15-frame animation (`sSpriteAnims_Wake_WB`).
        let alive = |s: i32| s >= 0 && s <= 100; // `SpriteCB_Ferry`'s own end
        let mut spawn = (frame as i32 / 5) * 5;
        while spawn > frame as i32 - 55 && spawn >= 0 {
            let age = frame as i32 - spawn;
            if alive(spawn) {
                let stage = if age < 20 { 0 } else if age < 40 { 1 } else { 2 };
                let x = if westbound { 240 - spawn * 3 } else { spawn * 3 };
                self.blit_wake(fb, x, stage, westbound);
            }
            spawn -= 5;
        }
        if alive(frame as i32) {
            let x = if westbound { 240 - frame as i32 * 3 } else { frame as i32 * 3 };
            self.blit_ferry(fb, x, westbound);
        }
    }

    /// One ferry sprite (64x40 of art in a 64x64 cell, top-left at `x`, 92).
    pub(super) fn blit_ferry(&self, fb: &mut FrameBuffer, x: i32, flip: bool) {
        for ty in 0..5usize {
            for tx in 0..8usize {
                let Some(tile) = firered_data::seagallop::ferry_tile(ty * 8 + tx) else {
                    continue;
                };
                for y in 0..8usize {
                    for px in 0..8usize {
                        let nibble = tile[y * 8 + px] as usize;
                        if nibble == 0 {
                            continue;
                        }
                        hatch_put(
                            fb,
                            x + (if flip {63-tx*8-px}else{tx*8+px}) as i32,
                            92 + (ty * 8 + y) as i32,
                            firered_data::seagallop::ferry_colour(nibble),
                        );
                    }
                }
            }
        }
    }

    /// One wake puff (`CreateWakeSprite`: 32x32, at the ferry's x, y 92).
    pub(super) fn blit_wake(&self, fb: &mut FrameBuffer, x: i32, stage: usize, flip: bool) {
        for ty in 0..4usize {
            for tx in 0..4usize {
                let Some(tile) = firered_data::seagallop::wake_tile(stage * 16 + ty * 4 + tx)
                else {
                    continue;
                };
                for y in 0..8usize {
                    for px in 0..8usize {
                        let nibble = tile[y * 8 + px] as usize;
                        if nibble == 0 {
                            continue;
                        }
                        hatch_put(
                            fb,
                            x + (if flip {31-tx*8-px}else{tx*8+px}) as i32,
                            92 + (ty * 8 + y) as i32,
                            firered_data::seagallop::wake_colour(nibble),
                        );
                    }
                }
            }
        }
    }

    /// The in-game trade's scene (`CB2_InitInGameTrade` + `DoTradeAnim`):
    /// the shared trade backdrop the hatch scene also uses, the two mons on
    /// the ROM's own sprite coordinates (the player's at x 60, the partner's
    /// at x 180, y 92), and the four lines the ROM prints in turn
    /// (`gText_XWillBeSentToY` → `gText_ByeByeVar1` → `gText_XSentOverY` →
    /// `gText_TakeGoodCareOfX`). The affine "mons cross the link" tween is
    /// not modelled — see the notes.
    pub(super) fn draw_trade_scene(&self, fb: &mut FrameBuffer, id: u16, slot: usize, frame: u16) {
        // BG1: the trade backdrop (gTradeGba_Gfx over gTradeOrHatchMonShadow
        // Tilemap), the same draw the hatch scene does.
        for ty in 0..20usize {
            for tx in 0..30usize {
                let entry = firered_data::hatch::trade_map_entry(tx, ty);
                let index = (entry & 0x3FF) as usize;
                let bank = ((entry >> 12) & 0xF) as usize;
                let Some(tile) = firered_data::hatch::trade_tile(index) else {
                    continue;
                };
                for y in 0..8usize {
                    for x in 0..8usize {
                        let sx=if entry&0x400!=0{7-x}else{x};
                        let sy=if entry&0x800!=0{7-y}else{y};
                        let nibble = tile[sy * 8 + sx] as usize;
                        let c = firered_data::hatch::backdrop_colour(bank,nibble);
                        hatch_put(fb, (tx * 8 + x) as i32, (ty * 8 + y) as i32, c);
                    }
                }
            }
        }
        // The player's own mon, sliding in from the left over the first 60
        // frames (`x2 = -180` → 0 in 3-px steps) and staying put afterwards.
        if let Some(m) = self.party.get(slot) {
            let pid = m.personality;
            let species = m.species.clone();
            let shift = if frame < 60 { -(60 - frame as i32) * 3 } else { 0 };
            if let Some(art) = self.pokedex.preview_icons_ref().unwrap_or(&self.icons).front_for(&species, pid) {
                blit_hatch_mon(fb, &art, 60 + shift, 92, 256);
            }
        }
        // The partner's mon arrives at x 180 once the "sent over" line is
        // due.
        if frame >= TRADE_PARTNER_AT {
            if let Some(trade) = firered_data::ingame_trades::TradeDb::load().get(id).cloned() {
                if let Some(art) = self.pokedex.preview_icons_ref().unwrap_or(&self.icons)
                    .front_for(&trade.species, trade.personality)
                {
                    let rise = (frame - TRADE_PARTNER_AT).min(12) as i32 * 2;
                    blit_hatch_mon(fb, &art, 180, 92 + 12 - rise, 256);
                }
            }
        }
        // The caption window: the battle textbox art at the screen's bottom
        // (the ROM draws its own window 0 with the same palette).
        let text_frame = firered_data::battle_bg::textbox_frame();
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if text_frame[i + 3] == 0 {
                    continue;
                }
                hatch_put(fb, x as i32, y as i32, [text_frame[i], text_frame[i + 1], text_frame[i + 2]]);
            }
        }
        let ink = firered_data::battle_bg::textbox_color(5);
        let name = self
            .script_strings
            .get(1)
            .cloned()
            .unwrap_or_default();
        let ot = self.script_strings.first().cloned().unwrap_or_default();
        let partner = self.script_strings.get(2).cloned().unwrap_or_default();
        let line = if frame < TRADE_PARTNER_AT {
            format!("{name} will be\nsent to {ot}.")
        } else if frame < TRADE_PARTNER_AT + 80 {
            format!("{ot} sent over {partner}!")
        } else {
            format!("Take good care of {partner}!")
        };
        // The ROM prints through `AddTextPrinterParameterized4(windowId,
        // FONT_NORMAL, 0, 2, …)` on the box's own window (17, 12 in tiles,
        // 26x4), so the rows sit at (8, 121) and (8, 135) on screen.
        let mut row = 0;
        for part in line.split('\n') {
            crate::battle::draw_text_shadow_ls(
                fb,
                8,
                121 + row * 14,
                part,
                Rgba::rgb(ink[0], ink[1], ink[2]),
                Rgba::rgb(ink[0], ink[1], ink[2]),
                0,
            );
            row += 1;
        }
    }


}

/// A field overlay a `special` opened for the running script (M576). The ROM's
/// specials end by handing the field to a task or a new main callback and
/// calling `ScriptContext_Stop` (the script's own `waitstate` does that on its
/// side); the callback that returns to the field calls `ScriptContext_Enable`.
/// The port models the pair with this enum: `waitstate` holds the script while
/// one is up, and the overlay clears it when its own scene ends.
pub(crate) enum ScriptOverlay {
    /// `ChoosePartyMon` / `ChooseMonForMoveTutor` (`src/party_menu_specials.c`
    /// + `src/party_menu.c:5793`), Day-Care, and ChooseHalfPartyForBattle:
    /// the Party owner writes its result and restores the field before release.
    /// Day-Care cancels with SLOT_CANCEL (7); legacy pickers use PARTY_SIZE (6).
    PartyPick,
    /// `special ListMenu` / `ReturnToListMenu` (`src/field_specials.c:1164-
    /// 1255`, `:1469-1478`): the scrollable script list over the field.
    /// `cursor` is the row and `top` the first visible one; the answer lands
    /// in `VAR_RESULT` (the row, or `0x7F` on B) — M724.
    ListMenu { cursor: usize, top: usize },
    /// `DrawSeagallopDestinationMenu` (`src/script_menu.c:1234-1288`): the
    /// destination list, its answer in `gSpecialVar_Result` (the row).
    Seagallop { page: u8, cursor: usize },
    StudioFerry { cursor: usize, top: usize },
    /// `DoSeagallopFerryScene` (`src/seagallop.c:174-247`): the crossing.
    /// 140 frames of scrolling sea, then the fade and the warp to the
    /// destination's dock (`sSeag`, :62-73).
    Ferry { frame: u16 },
    /// `DoInGameTradeScene` (`src/trade_scene.c:2774-2790`): the trade
    /// animation, then the party swap the scene ends with.
    Trade { id: u16, slot: usize, frame: u16 },
    /// Wait marker only; field_naming owns CB2, publication and script return.
    FieldNaming,
    /// Wait marker; caught_naming owns the battle's naming callback.
    CaughtNaming,
    /// `ShowResultsBoard` (`src/trainer_tower.c:896-922`, M579): the TIME
    /// BOARD window, up until `CloseResultsBoard`.
    TowerBoard,
    /// The lobby sign's full-screen ShowBattleRecords (tower mode).
    TowerRecords(crate::trainer_tower_records::Screen),
    /// `playslotmachine` (M580): `CB2_RunSlotMachine` owns the screen until
    /// the player stands up, which is what resumes the script.
    Slots,
    /// `dofieldeffect FLDEFF_USE_*` (M814): the field move's "show mon" beat
    /// owns the frames until its own task ends (`ScriptContext_Enable` from the
    /// effect's cleanup), which is what the script's `waitstate` waits for.
    ShowMon,
    SweetScent,
    /// `FLDEFF_USE_SURF` (M849): the party page's SURF row hands the field this
    /// task (`FldEff_UseSurf`, src/field_effect.c:2982-3068) — the toss, the
    /// show-mon beat (which ticks *inside* it), the jump onto the water and
    /// the blob. The field is locked for the whole chain
    /// (`LockPlayerFieldControls` + `FreezeObjectEvents` in `UseSurfEffect_1`).
    Surf,
    /// `FLDEFF_USE_WATERFALL` (M850): `Task_UseWaterfall` (src/field_effect.c:
    /// 1605-1665) — the show-mon beat, then one slow walk north a tile for as
    /// long as the player stands on `MB_WATERFALL`.
    Waterfall,
    /// `SelectMoveDeleterMove` (src/party_menu_specials.c:44-49, M771): the
    /// summary's own move page in `PSS_MODE_FORGET_MOVE` — the port draws it
    /// through `self.menu`, so this arm only watches it close and clears
    /// itself, which is what wakes the script's `waitstate`.
    DeleterSummary,
}

/// Whose nickname the naming screen is editing (M577).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameTarget {
    /// `ChangePokemonNickname`: `gPlayerParty[VAR_0x8004]`.
    Party(usize),
    /// `ChangeBoxPokemonNickname`: the boxed mon at
    /// `(VAR_MON_BOX_ID, VAR_MON_BOX_POS)`.
    Boxed(usize, usize),
}
