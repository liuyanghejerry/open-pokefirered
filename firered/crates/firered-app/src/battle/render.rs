//! Render for single battles and field menus.

use super::*;

impl Battle {
    fn draw_trace_picture(
        &self, fb: &mut FrameBuffer, anim: &crate::move_anim::MoveAnim<'_>,
        trace: crate::move_anim::TracePicture, background: &FrameBuffer,
    ) {
        use std::borrow::Cow;
        let player = trace.actor == 0;
        let mon = if player { &self.player } else { &self.enemy };
        let icons = self.studio_icons.as_deref().unwrap_or_else(|| firered_data::IconDb::shared());
        let substitute = self.shown_substitute(player);
        let ghost = !player && self.ghost_art_visible();
        let transformed = self.single_transform_art(player);
        let form = self.single_castform_art(icons, player);
        let pid = if player {
            self.player_picture_personality.unwrap_or(mon.personality)
        } else {
            self.enemy_picture_personality.unwrap_or(mon.personality)
        };
        let (x, mut y) = if substitute { Self::substitute_origin(player) } else { self.single_picture_origin(icons, player) };
        if player { y += self.bounce_off(true) + i32::from(substitute && self.bounce_t.is_none()); }
        if cfg!(target_os = "none")
            && !mon.shiny
            && !ghost
            && !substitute
            && transformed.is_none()
            && form.is_none()
        {
            let packed = if player {
                icons.back_packed(&mon.species, pid)
            } else {
                icons.front_packed(&mon.species, pid)
            };
            if let Some(packed) = packed {
                draw_mon_trace_src(fb, anim, trace, (x, y), MonArt::Packed(packed), background);
                return;
            }
        }
        let art = if ghost {
            Some(Cow::Borrowed(include_bytes!("../../../../assets/battle_ghost.rgba").as_slice()))
        } else if substitute {
            Some(Cow::Borrowed(Self::substitute_art(player)))
        } else if let Some(picture) = transformed.as_deref().or(form) {
            Some(Cow::Borrowed(picture))
        } else if player {
            icons.back_for(&mon.species, pid).map(Cow::Borrowed)
        } else {
            icons.front_for(&mon.species, pid)
        };
        let Some(art) = art else { return; };
        let shiny = if mon.shiny && !ghost && !substitute && transformed.is_none() && form.is_none() {
            firered_data::battle_bg::tint_shiny(&mon.species, &art)
        } else { None };
        draw_mon_trace(fb, anim, trace, (x, y), shiny.as_deref().unwrap_or(&art), background);
    }

    pub(super) fn healthbox_mon(&self, is_player: bool) -> &Mon {
        if is_player {
            if self.player_transformed { self.party.first().unwrap_or(&self.player) } else { &self.player }
        } else {
            self.enemy_transform_original.as_deref().unwrap_or(&self.enemy)
        }
    }

    pub(super) fn foe_name(&self) -> String {
        if self.ghost_concealed { return "GHOST".into(); }
        let prefix = if self.is_trainer { "Foe " } else { "Wild " };
        format!("{prefix}{}", self.enemy.display_name())
    }

    /// Read-only scene diagnostics for the healthboxes currently on screen.
    pub(crate) fn studio_hp_observation(&self)->serde_json::Value {
        let shown=|enemy:bool|self.hp_anim.filter(|v|v.0==enemy).map(|v|v.1 as u16).or(self.hp_show[usize::from(enemy)]).unwrap_or(if enemy{self.displayed_enemy().hp}else{self.player.hp});
        let attack=match self.script.get(self.script_pos) {
            Some(Step::Attack{attacker_is_player,move_name,damage,..})=>Some(serde_json::json!({"player":attacker_is_player,"move":move_name,"damage":damage})),_=>None,
        };
        serde_json::json!({"shown":[shown(false),shown(true)],"enemy_species":self.displayed_enemy().species,"scroll":self.hp_anim,"pending_strike":self.strike_hp_target,"step":self.script_pos,"attack":attack,"animation":self.move_anim.is_some(),"animation_pending":self.pending_anim.is_some(),"message":self.message})
    }

    pub(super) fn displayed_enemy(&self) -> &Mon {
        self.enemy_display.as_ref().map(|(mon,_)|mon).unwrap_or(&self.enemy)
    }
    pub(super) fn shown_substitute(&self,player:bool)->bool {
        let id=usize::from(!player);
        if let Some(picture)=self.picture_animation().and_then(|a|a.drawn_substitute_picture(id)) {return picture;}
        if self.single_faint.as_ref().is_some_and(|f|f.enemy==!player && f.visual.converted) {return false;}
        self.substitute_picture[id].unwrap_or(if player {self.player_sub>0}else{self.enemy_sub>0})
    }
    pub(super) fn substitute_art(player:bool)->&'static [u8] {
        if player {include_bytes!("../../../../assets/battle_substitute/back.rgba")}else{include_bytes!("../../../../assets/battle_substitute/front.rgba")}
    }
    pub(super) fn substitute_origin(player:bool)->(i32,i32) {
        let (x,y)=if player {firered_data::battle_bg::PLAYER_LEFT_CENTER}else{firered_data::battle_bg::OPPONENT_LEFT_CENTER};
        (x-32,y+if player {17}else{16}-32)
    }

    pub(super) fn faint_picture_hidden(&self,enemy:bool)->bool {
        self.faint_hidden[usize::from(enemy)] || self.single_faint.as_ref().is_some_and(|f|f.enemy==enemy && matches!(f.phase,2|3))
    }

    pub(super) fn healthbox_status(&self,player:bool)->StatusCondition {
        if let Some(status) = self.single_status_icon(player) { return status; }
        if let Some(status) = self.single_held_icon(player) { return status; }
        if let Some(status) = self.single_move_heal.as_ref().and_then(|p| p.status_icon(player)) { return status; }
        if let Some(p)=self.single_shed_skin.filter(|p|p.player==player && p.phase<3) {return p.old_status;}
        if self.pending_defrost_icon==Some(player) {StatusCondition::Freeze}
        else if player {self.player_status}else {self.enemy_status}
    }

    pub(super) fn native_bar_pixels(&self,enemy:bool)->Option<u16> {
        self.hp_native.as_ref().filter(|(side,_)|*side==enemy).map(|(_,bar)|bar.pixels())
    }

    /// One frame of the exp bar's crawl (`MoveBattleBar`'s exp branch, called
    /// once per frame from `Task_GiveExpWithExpBar`,
    /// src/battle_controller_player.c:1105). The finished bar stays up — it is
    /// what the healthbox shows until the next beat replaces it or the strip
    /// goes back to the live record.
    /// The HP the healthbox prints: the running pass's own numbers while a
    /// bar is up (`ExpPass::hp`), else the live record's.
    pub(super) fn player_hp_shown(&self) -> u16 {
        self.exp_bar.as_ref().map(|b| b.hp().0).unwrap_or(self.player.hp)
    }

    /// The healthboxes' entry offset (StartHealthboxSlideIn): 115 px off the
    /// screen while the intro holds (the ROM keeps the sprite invisible until
    /// the send-out), then 5 px/frame of slide — 23 frames — to rest.
    pub fn box_slide_dx(&self, is_opponent: bool) -> i32 {
        let entry = if is_opponent { self.foe_box_entry } else { self.box_entry };
        let role=if is_opponent{"single_opponent"}else if self.safari{"safari"}else{"single_player"};
        if let Some(dx)=crate::studio_ui::hud_slide(role,entry,is_opponent){return dx;}
        if entry.is_none() && self.native_sendout_completed() { return 0; }
        let dx = match entry {
            None => return box_off_dx(is_opponent),
            Some(t) => (115 - 5 * t.min(23) as i32).max(0),
        };
        if is_opponent {
            -dx
        } else {
            dx
        }
    }

    /// Whether the intro's greeting is on screen (the lead-in has played).
    pub(super) fn message_up(&self) -> bool {
        !matches!(self.phase, BattlePhase::Intro) || self.intro_frame >= INTRO_LEAD_FRAMES
    }

    /// The player's-side bounce offset (DoBounceEffect: delta 7, amplitude 1).
    /// Both sprites ride `y2 = Sin(index, 1) + 1` — 0, 1 or 2 — and the art's
    /// calibrated position (docs/regression-m403) is the `y2 = 1` phase, so
    /// the offset to draw with is `y2 - 1`. With no bounce running (the menu
    /// closed, EndBounceEffect) the ROM pins `y2 = 0`, i.e. one pixel up.
    pub(super) fn bounce_off(&self, is_mon: bool) -> i32 {
        let y2 = match self.bounce_t {
            None => 0,
            Some(t) => sin_scaled(bounce_index(t, is_mon) as u8, 1) + 1,
        };
        y2 - 1
    }

    /// FRLG-style battle screen: enemy top-left / player bottom-right panels,
    /// HP bars, message box, action / move menus.
    pub fn draw(&mut self,fb:&mut FrameBuffer) {
        self.draw_with_fast_fade(fb,None);
    }

    pub(crate) fn draw_with_fast_fade(&mut self,fb:&mut FrameBuffer,exit_fade:Option<&crate::fade::FastBlackFade>) {
        if self.draw_single_party(fb) { return; }
        self.draw_battle_scene(fb, exit_fade, None);
    }

    pub(crate) fn draw_learning_fade(&mut self, fb: &mut FrameBuffer, fade: crate::fade::PaletteFade) {
        self.draw_battle_scene(fb, None, Some(fade));
    }

    fn draw_battle_scene(&mut self,fb:&mut FrameBuffer,exit_fade:Option<&crate::fade::FastBlackFade>,learning_fade:Option<crate::fade::PaletteFade>) {
        if self.draw_native_single_opening(fb) { return; }
        if self.caught_naming_return.returned() {
            // No ReshowBattleScreenAfterMenu on this callback: the naming
            // VRAM remains under fully black palettes, including givecaughtmon
            // and the battle's final fast fade. Do not flash the old battle.
            fb.clear(Rgba::BLACK);
            return;
        }
        let enemy_picture_personality = self.enemy_picture_personality.unwrap_or(self.enemy.personality);
        let player_picture_personality = self.player_picture_personality.unwrap_or(self.player.personality);
        let (enemy_level, enemy_hp, enemy_ball_kind) = {
            let e = self.displayed_enemy();
            (e.level, e.hp, crate::ball_anim::BallKind::from_mon(e))
        };
        let enemy_status = self.enemy_display.as_ref().map(|(_, status)| *status).unwrap_or(self.enemy_status);
        // The bag swaps the whole screen for the bag menu
        // (`CB2_BagMenuFromBattle` → `GoToBagMenu`, item_menu.c:350-353): the
        // battle comes back on the way out (`SetCB2ToReshowScreenAfterMenu2`).
        let pokedude_voice=self.pokedude.as_ref().and_then(|p|p.voice.as_ref());
        if matches!(self.phase, BattlePhase::BagMenu) && pokedude_voice.is_none() {
            // The PP items' party screen and move chooser ride on top of it
            // (the ROM's bag hands over to the party menu,
            // `EnterPartyFromItemMenuInBattle`, party_menu.c:5883-5900).
            if let Some((_, cursor, age)) = self.item_party.clone() {
                let party: Vec<&firered_data::pokedex::Mon> = self.party.iter().take(6).collect();
                let moves: Vec<&str> = self
                    .item_move
                    .as_ref()
                    .and_then(|(_, idx, _)| party.get(*idx))
                    .map(|m| m.moves.iter().map(|(n, _)| n.as_str()).collect())
                    .unwrap_or_default();
                let msg = if let Some((item, _, _)) = &self.item_move {
                    if crate::bag_use::pp_up_kind_with_effect(item,match self.studio_item_effects.get(item){Some(rule)=>rule.as_ref(),None=>firered_data::studio_items::effect(item)}).is_some() {
                        firered_data::party_menu::BOOST_PP_WHICH_MOVE.to_string()
                    } else {
                        firered_data::party_menu::RESTORE_WHICH_MOVE.to_string()
                    }
                } else if self.item_party_line.is_some() {
                    // The item's own result line goes in the *standard* window
                    // drawn after this screen (`draw_item_party_message`), not
                    // in this band — the band keeps the party menu's own
                    // "Use on which POKéMON?" under it (`DisplayPartyMenuMessage`
                    // prints into window 6, party_menu.c:1519-1528).
                    firered_data::party_menu::USE_ON_WHICH_MON.to_string()
                } else {
                    firered_data::party_menu::USE_ON_WHICH_MON.to_string()
                };
                crate::party_menu::draw_with_icons(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),
                    fb,
                    firered_data::party_menu::Layout::Single,
                    &crate::party_menu::PartyScreen {
                        party: &party,
                        age,
                        slot_id: if cursor == usize::from(crate::mailbox_party_input::CANCEL) { None } else { Some(cursor) },
                        on_field: &[0],
                        message: &msg,
                        action_menu: None,
                        move_window: self.item_move.as_ref().map(|(_, _, mv)| {
                            crate::party_menu::MoveWindow {
                                moves: &moves,
                                cursor: *mv,
                            }
                        }),

                    field_move_desc: None,
                },
                );
                // The item's own result line prints in the *standard* window
                // (`PartyMenuPrintText` draws window 6 with the standard frame,
                // party_menu.c:2570-2576 — `sSinglePartyMenuWindowTemplate`'s
                // 28x4 window at tile (1, 15)), not in the party screen's own
                // "Use on which POKéMON?" band: it covers that band and the
                // CANCEL button, which is what the ROM's own frame shows.
                if let Some(line) = &self.item_party_line {
                    draw_item_party_message(fb, line);
                }
                return;
            }
            draw_battle_bag_with_catalog(fb, &self.bag, &self.bag_state, self.player_female && !self.old_man, self.studio_items.as_deref().unwrap_or_else(|| firered_data::ItemDb::shared()));
            return;
        }
        // The switch picker is the battle's party screen (a single battle uses
        // PARTY_LAYOUT_SINGLE): it replaces the whole battle screen.
        if matches!(self.phase, BattlePhase::SwitchMenu) && pokedude_voice.is_none() && self.single_party.is_none() {
            let party: Vec<&firered_data::pokedex::Mon> = self.party.iter().take(6).collect();
            // `ShouldUseChooseMonText`: more than one usable mon asks for a
            // choice, otherwise the window says CANCEL is there too.
            let usable = party.iter().filter(|m| m.hp > 0).count();
            let msg = self.switch_msg.clone().unwrap_or_else(|| {
                firered_data::party_menu::choose_mon_message(usable, false).to_string()
            });
            crate::party_menu::draw_with_icons(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),
                fb,
                firered_data::party_menu::Layout::Single,
                &crate::party_menu::PartyScreen {
                    party: &party,
                    age: self.switch_t,
                    slot_id: if self.switch_cursor == 6 {
                        None
                    } else {
                        Some(self.switch_cursor)
                    },
                    // The lead is the mon in battle; the rest are the bench.
                    on_field: &[0],
                    message: &msg,
                    action_menu: None,
                    move_window: None,

                field_move_desc: None,
            },
            );
            return;
        }
        let bg = Rgba::rgb(0x28, 0x50, 0x88);
        // Panel colours come from the ROM's healthbox palette (cream fill,
        // dark-green border); the text ink stays the battle font's own ink.
        let fill = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_FILL);
        let panel = Rgba::new(fill[0], fill[1], fill[2], 255);
        // Healthbox text colours: AddTextPrinterAndCreateWindowOnHealthbox's
        // color[] = {2, 1, 3} against healthbox.pal (dark ink, tan shadow).
        let hb_ink = firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
        let hb_shadow =
            firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK_SHADOW);
        let ink = Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255);
        let ink_shadow = Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255);
        // Message-box text: sBattleTextColors[B_WIN_MSG] (ink 1, shadow 6).
        let msg_ink_c = firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
        let msg_shadow_c =
            firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK_SHADOW);
        let msg_ink = Rgba::new(msg_ink_c[0], msg_ink_c[1], msg_ink_c[2], 255);
        let msg_shadow = Rgba::new(msg_shadow_c[0], msg_shadow_c[1], msg_shadow_c[2], 255);

        // Battle background (BG3): the terrain screen composed from the ROM's
        // battle_terrain art. The flat blue stays as a fallback. A move
        // animation's `changebg`/`fadetobg` swaps BG2 to one of the effect
        // backgrounds for the duration (LoadMoveBg), and Task_FadeToBg dips
        // the field to black around the swap.
        fb.clear(bg);
        let (anim_bg, bg_fade) = self
            .move_anim
            .as_ref()
            .map(|ma| ma.bg_state())
            .unwrap_or((None, 0));
        let effect_bg = anim_bg.and_then(firered_data::battle_bg::move_anim_bg);
        let terrain = firered_data::BattleTerrain::from_id(self.terrain);
        // M862: the palette fade's two banks, when the registration screen's
        // `displaydexinfo` has one up. The backdrop, the windows and the
        // message box are the BG half; the sprites, the party tray and both
        // healthboxes are objects in the ROM (`gHealthboxSpriteIds`, the mon
        // pics) and carry the OBJ half — one step behind on the frames the BG
        // half has just taken (`PaletteFade::obj_coeff`).
        let (fade_color, fade_bg, fade_obj) = match (learning_fade.or_else(||self.single_party_out_fade()), self.dex_info.as_ref()) {
            (Some(fade), _) => (fade.color(), fade.bg_coeff(), fade.obj_coeff()),
            (_, Some(info)) => (info.fade_color(), info.bg_coeff(), info.obj_coeff()),
            _ => (crate::fade::FadeColor::White, 0, 0),
        };
        let fast_fade=exit_fade.or(self.caught_naming_enter_fade.as_ref());
        let bg_mix = |c: Rgba| fast_fade.map_or_else(
            || crate::fade::blend_rgb(c, fade_color, fade_bg), |f| f.bg_pixel(c));
        let obj_mix = |c: Rgba| fast_fade.map_or_else(
            || crate::fade::blend_rgb(c, fade_color, fade_obj), |f| f.obj_pixel(c));
        if fast_fade.is_some() {fb.clear(bg_mix(bg));}
        // M875: the running move animation's own palette fade — a script's
        // `gSimplePaletteBlendSpriteTemplate` over `gPaletteFade`. Unlike the
        // registration screen's whole-screen fade it names its palettes
        // (`UnpackSelectedBattlePalettes`), so only the layers whose own
        // palettes it selected move: the field is BG palettes 1-3
        // (`F_PAL_BG`'s 0xE), the effect background's plates are BG palettes
        // 8/9 (`F_PAL_ANIM_1/2`), and the two mon pictures are OBJ palettes 16
        // and 17. Everything else — the message box, both healthboxes, their
        // texts, the badges and every anim sprite — is outside the mask and
        // keeps its own colours, which is what the ROM's own String Shot
        // frame shows (docs/regression-m875 §4). The two fades never run at
        // once (a registration screen is not a move animation), so a script
        // fade simply takes the field's mix over.
        let script_fade = self.move_anim.as_ref().and_then(|ma| ma.script_fade());
        let field_mix = |c: Rgba| {
            let c=self.move_anim.as_ref().map_or(c,|a|a.field_palette_pixel(c));
            match script_fade {
                Some(_) => c,
                None => bg_mix(c),
            }
        };

        // A script fade leaves the objects it did not name alone (its OBJ
        // bits are the two *battler* palettes), so the boxes and their ink
        // read straight through it.
        let bg_mix = |c: Rgba| match script_fade {
            Some(_) => c,
            None => bg_mix(c),
        };
        let obj_mix = |c: Rgba| match script_fade {
            Some(_) => c,
            None => obj_mix(c),
        };
        let raw_obj_mix=obj_mix;
        let obj_mix=|c:Rgba|self.pokedude.as_ref().map_or_else(||raw_obj_mix(c),|p|p.mix(raw_obj_mix(c),true,false));
        let player_box_mix=|c:Rgba|self.pokedude.as_ref().map_or_else(||raw_obj_mix(c),|p|p.mix(raw_obj_mix(c),true,true));
        let raw_bg_mix=bg_mix;
        let bg_mix=|c:Rgba|self.pokedude.as_ref().map_or_else(||raw_bg_mix(c),|p|p.mix(raw_bg_mix(c),false,false));
        // POKé DUDE field palettes are mixed after the send-out burst has
        // selected its current unfaded white source, before any OBJ is drawn.
        let picture_anim=self.single_faint.as_ref().and_then(|f|f.swap.as_deref()).or(self.move_anim.as_deref());
        let mon_mix = |c: Rgba, battler: usize| {
            let c = picture_anim.map_or(c, |anim| anim.mon_palette_pixel(c, battler));
            obj_mix(c)
        };
        // The healthbox texts and their glyphs ride the boxes' own palette
        // (the ROM draws them into the box sprite), so they take the OBJ half
        // with the boxes.
        let ink = obj_mix(ink);
        let ink_shadow = obj_mix(ink_shadow);

        // The battle terrain is BG3, and `AnimTask_HorizontalShake` scrolls it
        // (`gBattle_BG3_X`, battle_anim_ground.c:604-613) — Earthquake, Fissure
        // and Magnitude's whole-screen shake (M877) — while
        // `AnimTask_ShakeBattleTerrain` walks *both* registers (ROCK_TOMB's
        // four `0,2,3,1` groups: M1027 measured the numbers, this is the half
        // that renders them). The terrain assets carry a margin on either side
        // of the 240-px view (index.json's width) and rows above and below it
        // (its height, M1034), so a shifted window is real map on both axes,
        // not a wrap; at scroll 0 the blit is the view itself, pixel for pixel.
        let terrain_scroll = self
            .move_anim
            .as_ref()
            .map(|ma| ma.terrain_x())
            .unwrap_or(0);
        let terrain_scroll_y = self
            .move_anim
            .as_ref()
            .map(|ma| ma.terrain_y())
            .unwrap_or(0);
        let blit_bg = |fb: &mut FrameBuffer,
                       pixels: &[u8],
                       width: usize,
                       height: usize,
                       margin: i32,
                       dx: i32,
                       dy: i32,
                       mix: &dyn Fn(Rgba) -> Rgba| {
            let last = width as i32 - 1;
            // The vertical margin, the mirror of the caller's horizontal one
            // (M1034): `(height - 160) / 2` rows of the map sit above and below
            // the view. An asset with none inside it (the effect backgrounds,
            // 240x112) keeps `dy`'s shift within its own rows.
            let vmargin = (height.saturating_sub(SCREEN_H as usize) / 2) as i32;
            let last_row = height as i32 - 1;
            for y in 0..height.min(SCREEN_H as usize) {
                let row = (vmargin + y as i32 + dy).clamp(0, last_row) as usize;
                for x in 0..SCREEN_W as usize {
                    let sx = (margin + x as i32 + dx).clamp(0, last) as usize;
                    let i = (row * width + sx) * 4;
                    if pixels[i + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        x as u32,
                        y as u32,
                        mix(Rgba::new(pixels[i], pixels[i + 1], pixels[i + 2], 255)),
                    );
                }
            }
        };
        if let Some(bgimg) = effect_bg.as_ref() {
            if let Some(anim)=self.move_anim.as_ref() {
                for y in 0..bgimg.height {for x in 0..bgimg.width {
                    if let Some(c)=anim.effect_background_pixel(bgimg,x,y) {fb.set_pixel(x as u32,y as u32,field_mix(c));}
                }}
            }
        } else {
            #[cfg(target_os = "none")]
            if let Some((_, width, height, packed)) = terrain.packed_image() {
                let margin = (width as i32 - SCREEN_W) / 2;
                let last = width as i32 - 1;
                let vmargin = (height.saturating_sub(SCREEN_H as usize) / 2) as i32;
                let last_row = height as i32 - 1;
                let h_lim = height.min(SCREEN_H as usize);
                if let Some((src4, pal64)) = packed.mode_4bpp_raw() {
                    let lut: [[u8; 4]; 16] = core::array::from_fn(|idx| {
                        let p = idx * 4;
                        if pal64[p + 3] == 0 {
                            [0, 0, 0, 0]
                        } else {
                            let m = field_mix(Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255));
                            [m.r, m.g, m.b, 255]
                        }
                    });
                    let fb_w = fb.width as usize;
                    for y in 0..h_lim {
                        let row = (vmargin + y as i32 + terrain_scroll_y).clamp(0, last_row) as usize;
                        let src_row_px = row * width;
                        let dst_row = y * fb_w * 4;
                        for x in 0..SCREEN_W as usize {
                            let sx = (margin + x as i32 + terrain_scroll).clamp(0, last) as usize;
                            let px_idx = src_row_px + sx;
                            let b = src4[px_idx >> 1];
                            let ci = if (px_idx & 1) == 0 { b >> 4 } else { b & 0xF } as usize;
                            let c = lut[ci];
                            if c[3] != 0 {
                                let d = dst_row + x * 4;
                                fb.data[d..d + 4].copy_from_slice(&c);
                            }
                        }
                    }
                } else if let Some((src8, pal8)) = packed.mode_8bpp_raw() {
                    let max_idx = src8.iter().copied().max().unwrap_or(0) as usize;
                    let mut lut8 = [[0u8; 4]; 256];
                    for idx in 0..=max_idx {
                        let p = idx * 4;
                        if p + 3 < pal8.len() && pal8[p + 3] != 0 {
                            let m = field_mix(Rgba::new(pal8[p], pal8[p + 1], pal8[p + 2], 255));
                            lut8[idx] = [m.r, m.g, m.b, 255];
                        }
                    }
                    let fb_w = fb.width as usize;
                    for y in 0..h_lim {
                        let row = (vmargin + y as i32 + terrain_scroll_y).clamp(0, last_row) as usize;
                        let src_row_px = row * width;
                        let dst_row = y * fb_w * 4;
                        for x in 0..SCREEN_W as usize {
                            let sx = (margin + x as i32 + terrain_scroll).clamp(0, last) as usize;
                            let c = lut8[src8[src_row_px + sx] as usize];
                            if c[3] != 0 {
                                let d = dst_row + x * 4;
                                fb.data[d..d + 4].copy_from_slice(&c);
                            }
                        }
                    }
                } else {
                    for y in 0..h_lim {
                        let row = (vmargin + y as i32 + terrain_scroll_y).clamp(0, last_row) as usize;
                        for x in 0..SCREEN_W as usize {
                            let sx = (margin + x as i32 + terrain_scroll).clamp(0, last) as usize;
                            let c_px = packed.rgba_at(row * width + sx);
                            if c_px[3] == 0 {
                                continue;
                            }
                            fb.set_pixel(
                                x as u32,
                                y as u32,
                                field_mix(Rgba::new(c_px[0], c_px[1], c_px[2], 255)),
                            );
                        }
                    }
                }
            }
            #[cfg(not(target_os = "none"))]
            if let Some(img) = terrain.image() {
                let margin = (img.width as i32 - SCREEN_W) / 2;
                blit_bg(
                    fb,
                    img.pixels,
                    img.width,
                    img.height,
                    margin,
                    terrain_scroll,
                    terrain_scroll_y,
                    &field_mix,
                );
            }
            #[cfg(target_os = "none")]
            let _ = &blit_bg;
        }
        // The send-out's burst: ten frames of white wash over the field, the
        // player's from t=81 and the foe's from t=33 of its own throw
        // (docs/regression-m449). It is a *background* fade — the ROM runs
        // BeginNormalPaletteFade over the anim's BG palettes — so it lands
        // here, under the sprites: the ROM's frames keep the mon, the ball,
        // the particles and the boxes in their own colours through it
        // (docs/regression-m450). The terrain's frame colour is left alone as
        // well (the green border reads (33,57,0) through the flash): it is the
        // palette the fade's mask leaves out.
        let burst = self.sendout_t.and_then(burst_fade).is_some()
            || self
                .foe_sendout_t
                .is_some_and(|t| (FOE_FLASH..FOE_FLASH + FOE_FLASH_LEN).contains(&t));
        if burst {
            // The player's half ramps (M928: the measured anchors above); the
            // foe's own throw keeps the plain paint it was read with — its wash
            // is over long before this clock's window opens.
            //
            // Every *background* pixel goes to white: M929 read the ROM's
            // plateau frame and found no field pixel left behind — the green the
            // M450 note took for the terrain's frame is the *healthbox's* own
            // border (an object), and the objects are exempt only because the
            // ROM's fade names the BG palettes and the sprites are drawn over it
            // here anyway. The old single-colour exemption keyed on the art's
            // (0,0) — the sky — and held ~4000 px of it out of the wash every
            // frame.
            let y = self.sendout_t.and_then(burst_fade).unwrap_or(16);
            for py in 0..112u32 {
                for px in 0..SCREEN_W as u32 {
                    if let Some(c) = fb.get_pixel(px, py) {
                        fb.set_pixel(
                            px,
                            py,
                            Rgba::new(
                                burst_pixel(c.r, y),
                                burst_pixel(c.g, y),
                                burst_pixel(c.b, y),
                                255,
                            ),
                        );
                    }
                }
            }
        }
        // This surface contains only BG planes at this point. Native exit
        // resets the fade source; an in-flight white burst cannot paint over
        // the subsequent ALL-palettes fade and bring a cancelled battle back.
        if let Some(owner)=&self.pokedude {
            for y in 0..160u32 {for x in 0..240u32 {
                if let Some(c)=fb.get_pixel(x,y) {fb.set_pixel(x,y,owner.mix(c,false,false));}
            }}
        }
        // Task_FadeToBg's hardware dip: the field darkens to black, the swap
        // happens underneath it, and the light comes back (16 levels).
        if bg_fade > 0 {
            for y in 0..112u32 {
                for x in 0..SCREEN_W as u32 {
                    if let Some(c) = fb.get_pixel(x, y) {
                        let f = |v: u8| {
                            let c5 = (v >> 3) as u32;
                            let out5 = c5 - ((c5 * bg_fade) >> 4);
                            ((out5 << 3) | (out5 >> 2)) as u8
                        };
                        fb.set_pixel(x, y, Rgba::new(f(c.r), f(c.g), f(c.b), 255));
                    }
                }
            }
        }

        // Attacker dash: the attacking panel lunges toward the other side
        // for the first half of the animation, then returns.
        let (enemy_dash_x, player_dash_x) = self.debug_dash_offsets();
        // Hit shake: the victim's *healthbox* jitters (2px alternating) —
        // the decomp's damage beat, which a scripted strike arms and its
        // animation's end starts (M583).
        let (enemy_hit_x, player_hit_x, enemy_hit_y, player_hit_y) =
            self.debug_hit_offsets();
        // Move-script ShakeMon tasks add their own amp (move_anim.rs);
        // Lunge/Dip sprites displace the attacking/anchor mon itself.  Both
        // move the *battler sprite* (decomp `gSprites[gBattlerSpriteIds[..]]
        // .x2/y2`) — the healthbox only rides the hit shake above.  The sums
        // come from one function so a probe reads exactly what is drawn here
        // (M1017's `battle.anim.off`).
        let (mut enemy_sprite_x, mut enemy_sprite_y, mut player_sprite_x, mut player_sprite_y) =
            self.debug_mon_sprite_offsets();
        if let Some(anim)=self.single_faint.as_ref().and_then(|f|f.swap.as_deref()) {
            let (x,y)=anim.drawn_battler_offset(0);player_sprite_x+=x;player_sprite_y+=y;
            let (x,y)=anim.drawn_battler_offset(1);enemy_sprite_x+=x;enemy_sprite_y+=y;
        }
        let enemy_substitute=self.shown_substitute(false);let player_substitute=self.shown_substitute(true);
        let enemy_picture_alpha=self.picture_animation().map_or(16,|a|a.drawn_picture_alpha(1));
        let player_picture_alpha=self.picture_animation().map_or(16,|a|a.drawn_picture_alpha(0));
        // The tilt `SetSpriteRotScale` leaves on a battler's picture (the move
        // script's `RotateMon*` tasks), on the same one-frame channel as the
        // offsets above and read by the very same debug function (M1029).
        let (enemy_sprite_rot, player_sprite_rot) = self.debug_mon_sprite_rotation();
        // The intro's dark stage, BG half: the backdrop (the terrain above, the
        // send-out's burst) is down and no sprite is up yet, so the wash lands
        // on the BG's pixels alone — which is also what tells the OBJ half
        // apart at the end of the draw (that copy of the rows is the BG's).
        // M927: once the ROM has erased its message window, the play area's
        // fade covers the box's own rows too — the window's palette (the one
        // step the fade leaves alone) is gone with it, so the faded field shows
        // through there. The box draw below swaps its graphic on the same frame.
        let tutorial_intro = matches!(self.phase, BattlePhase::Intro)
            && self.has_first_battle_tutorial();
        let box_cleared = intro_box_cleared(self.sendout_t, tutorial_intro);
        // …and the port's own box gives the frame up entirely — text and cursor
        // alike — when the window is someone else's (M1014's Oak page wears the
        // field's box while it is up).
        let box_hidden = box_cleared
            || self.oak_page.as_deref().is_some_and(OakPage::swapped)
            || pokedude_voice.is_some_and(|v|v.visible());
        // The first battle's Oak page runs the same dark stage (M1014):
        // `PrintOakTextWithMainBgDarkened` fades the main BG with the very
        // blend the send-out uses (`0xFFFFFF7E` — BG palettes 1..6 and 8..15
        // plus the OBJ half, so both the battle box's palette 0 and the Oak
        // window's palette 7 stay out of it) and its own frames carry the wash
        // over rows 0..112 only. The page owns the box's rows (its own window
        // is drawn there), so it never takes the `box_cleared` band.
        let oak_page_keep = self.oak_page.as_ref().map(|p| p.keep());
        let dark_rows = if box_cleared { SCREEN_H as u32 } else { SEND_OUT_DARK_ROWS };
        let dark_bg_keep = match oak_page_keep {
            Some(keep) => keep,
            None => dark_stage_keep(
                self.sendout_t,
                tutorial_intro,
                0,
            ),
        };
        let dark_obj_keep = match oak_page_keep {
            Some(keep) => keep,
            None => dark_stage_keep(
                self.sendout_t,
                tutorial_intro,
                1,
            ),
        };
        #[cfg_attr(target_os = "none", allow(unused_mut))]
        let mut backdrop_rows: Option<Vec<u8>> = None;
        if dark_bg_keep < 8 {
            darken_play_area(fb, dark_rows, dark_bg_keep);
            #[cfg(not(target_os = "none"))]
            {
                let end = dark_rows as usize * SCREEN_W as usize * 4;
                backdrop_rows = Some(fb.data[..end].to_vec());
            }
        }
        // The party tray's own blend reads the layer *below the sprite layer*:
        // the ROM puts its sprites in `ST_OAM_OBJ_BLEND` under a `BLDCNT` whose
        // 2nd target is `BLDCNT_TGT2_ALL` (`SetGpuReg(REG_OFFSET_BLDCNT,
        // BLDCNT_TGT2_ALL | BLDCNT_EFFECT_BLEND)`, src/battle_interface.c:1266),
        // and the 2nd target of a semi-transparent OBJ pixel is the topmost
        // **BG** below it — never the OBJ layer's own next sprite. M1005: the
        // send-out's own first frames put the player's six balls on their way
        // out across the walking trainer picture, and the port's framebuffer
        // already carried that picture by then — its mix read (72,64,72) where
        // the ROM's blend of the *same* art over the field reads (112,112,128).
        // The background is complete here (the terrain, the wash and both
        // fades are all in), so this is the layer to read; it is only taken
        // while a fade is actually in flight.
        if let Some(anim)=self.move_anim.as_ref() {
            let attract_alpha = anim.attract_bg_alpha();
            if attract_alpha > 0 {
                let a = u32::from(attract_alpha.min(16));
                let b = 16 - a;
                for y in 0..112i32 {
                    for x in 0..SCREEN_W {
                        if let Some(color) = firered_data::battle_bg::attract_bg_color(x, y) {
                            let ch = |shift: u32| {
                                let c = ((color >> shift) & 31) as u8;
                                (c << 3) | (c >> 2)
                            };
                            let src = Rgba::rgb(ch(0), ch(5), ch(10));
                            let dst = expand5(fb.get_pixel(x as u32, y as u32).unwrap());
                            fb.set_pixel(x as u32, y as u32, Rgba::rgb(
                                blend_alpha(src.r, dst.r, a, b),
                                blend_alpha(src.g, dst.g, a, b),
                                blend_alpha(src.b, dst.b, a, b),
                            ));
                        }
                    }
                }
            }
            let mut copies:Vec<_>=anim.drawn_mon_bg_copies().collect();copies.sort_by_key(|c|std::cmp::Reverse(c.bank));
            let icons=self.studio_icons.as_deref().unwrap_or_else(|| firered_data::IconDb::shared());
            for copy in copies {
                let mon=if copy.id==0 {&self.player}else{&self.enemy};
                let substitute=self.shown_substitute(copy.id==0);
                let transformed=self.single_transform_art(copy.id==0);
                let form_art=self.single_castform_art(icons,copy.id==0);
                if cfg!(target_os = "none")
                    && !mon.shiny
                    && !substitute
                    && transformed.is_none()
                    && form_art.is_none()
                {
                    let packed = if copy.id == 0 {
                        icons.back_packed(&mon.species, mon.personality)
                    } else {
                        icons.front_packed(&mon.species, mon.personality)
                    };
                    if let Some(packed) = packed {
                        draw_mon_bg_copy_src(fb, anim, &copy, MonArt::Packed(packed));
                        continue;
                    }
                }
                let art=if substitute {Some(std::borrow::Cow::Borrowed(Self::substitute_art(copy.id==0)))}else if let Some(art)=transformed.as_deref() {Some(std::borrow::Cow::Borrowed(art))}else if let Some(art)=form_art {Some(std::borrow::Cow::Borrowed(art))}else if copy.id==0 {icons.back_for(&mon.species,mon.personality).map(std::borrow::Cow::Borrowed)}else{icons.front_for(&mon.species,mon.personality)};
                if let Some(art)=art {
                    let shiny=if mon.shiny && !substitute && form_art.is_none() && transformed.is_none() {firered_data::battle_bg::tint_shiny(&mon.species,&art)}else{None};
                    let mut placed=copy.clone();
                    if substitute {placed.y=Self::substitute_origin(copy.id==0).1+32;}
                    else if form_art.is_some() || transformed.is_some() {placed.y=self.single_picture_origin(icons,copy.id==0).1+32;}
                    if substitute {
                        let [dx,dy]=placed.offset;
                        blit_affine_mon_alpha(fb,placed.x+dx,placed.y+dy,256,None,&art,anim.drawn_picture_alpha(placed.id),|r,g,b|anim.mon_bg_pixel(Rgba::rgb(r,g,b),&placed));
                    } else {draw_mon_bg_copy(fb,anim,&placed,shiny.as_deref().unwrap_or(&art));}
                }
            }
        }
        // BLDALPHA reads the nearest BG beneath the top OBJ, including any
        // battler that monbg transferred there. Other OBJs share one layer.
        #[cfg(not(target_os = "none"))]
        thread_local! {
            static BATTLE_ANIM_BG: std::cell::RefCell<Option<FrameBuffer>> =
                const { std::cell::RefCell::new(None) };
        }
        #[cfg(not(target_os = "none"))]
        let anim_background = if self
            .move_anim
            .as_ref()
            .is_some_and(|a| a.draws_blended_sprites())
        {
            let mut bg = BATTLE_ANIM_BG
                .with(|c| c.borrow_mut().take())
                .unwrap_or_else(|| {
                    FrameBuffer::new(
                        dotzuki_engine::render_config::RenderConfig::new(fb.width, fb.height),
                        Rgba::BLACK,
                    )
                });
            if bg.width == fb.width && bg.height == fb.height {
                bg.data.copy_from_slice(&fb.data);
            } else {
                bg = fb.clone();
            }
            Some(bg)
        } else {
            None
        };
        #[cfg(target_os = "none")]
        let anim_background: Option<FrameBuffer> = None;
        #[cfg(not(target_os = "none"))]
        let minimize_under=self.move_anim.as_ref().filter(|a|a.drawn_minimize().is_some()).map(|_|fb.data.clone());
        #[cfg(target_os = "none")]
        let minimize_under: Option<Vec<u8>> = None;
        #[cfg(not(target_os = "none"))]
        let role_play_under = self.move_anim.as_ref().filter(|a|a.drawn_role_play().is_some()).map(|_|fb.data.clone());
        #[cfg(target_os = "none")]
        let role_play_under: Option<Vec<u8>> = None;
        #[cfg(not(target_os = "none"))]
        let tray_under: Option<Vec<u8>> = self
            .party_tray
            .as_ref()
            .filter(|tray| (0..2).any(|side| (1..16).contains(&tray.weight(side))))
            .map(|_| fb.data.clone());
        #[cfg(target_os = "none")]
        let tray_under: Option<Vec<u8>> = None;
        // Battle sprites (M348): the enemy front 64×64 sits top-right and
        // the player's menu icon 32×32 bottom-left (FRLG placement; the
        // player back sheet is unwired). UNOWN picks its letter form by
        // personality (decomp GetUnownLetter).
        let icons = self.studio_icons.as_deref().unwrap_or_else(|| firered_data::icons::IconDb::shared());
        if learning_fade.is_none() && self.native_sendout_rendering() {
            self.native_sendout_draw_scene(fb,&bg_mix,&obj_mix);
        } else {
        // Ball flow: the pull-in shrinks the target sprite into the ball
        // (SpriteCB_ThrowBall_ShrinkMon); a scale of 0 hides it.
        let ball_frame = self.ball_anim.as_ref().map(|b| b.frame());
        // A caught mon is *in* the ball (`BattleScript_SuccessBallThrow`): the
        // ROM stops drawing it the moment the catch lands, so the screen the
        // registration page is over carries no PIDGEY (M861).
        let mon_scale = if self.caught.is_some() || self.old_man_caught || self.pokedude_caught_ball.is_some() {
            0.0
        } else {
            ball_frame.map(|f| f.mon_scale).unwrap_or(1.0)
        };
        // Trainer intro (OpponentHandleDrawTrainerPic / SpriteCB_TrainerSlideIn):
        // while "X wants to battle!" is on screen the enemy slot holds the
        // trainer's portrait; the mon only appears once the battle starts.
        // A move script's `invisible <side>` hides that battler's own sprite
        // for the duration (src/battle_anim.c Cmd_invisible, cleared by
        // `visible`).
        let (mut foe_hidden, mut player_hidden) = self
            .move_anim
            .as_ref()
            .map(|ma| ma.mon_hidden())
            .unwrap_or((false, false));
        foe_hidden |= semi_target_move(self, true).is_some();
        player_hidden |= self.forced_switch_picture_offscreen(true) || self.faint_picture_hidden(false) || semi_target_move(self, false).is_some() || self.future_hit_hidden(true);
        let foe_sendout = self.foe_sendout_t;
        // The portrait slides off as the throw starts; the mon takes its place
        // the moment the ball pops open (SpriteCB_OpponentMonSendOut).
        let portrait_name: Option<&str> =
            if self.win_slide.is_some() || matches!(self.phase, BattlePhase::Intro) {
                match self.phase {
                    BattlePhase::Intro if !foe_sendout.is_some_and(|t| t >= FOE_BALL_OPEN) => {
                        self.trainer_pic.as_deref()
                    }
                    BattlePhase::Intro => None,
                    _ => self.trainer_pic.as_deref(),
                }
            } else {
                None
            };
        #[cfg(target_os = "none")]
        let portrait_packed = portrait_name.and_then(firered_data::battle_bg::trainer_pic_packed);
        #[cfg(target_os = "none")]
        let portrait = if portrait_packed.is_some() {
            None
        } else {
            portrait_name.and_then(firered_data::battle_bg::trainer_pic)
        };
        #[cfg(not(target_os = "none"))]
        let portrait = portrait_name.and_then(firered_data::battle_bg::trainer_pic);
        #[cfg(target_os = "none")]
        let has_portrait = portrait_packed.is_some() || portrait.is_some();
        #[cfg(not(target_os = "none"))]
        let has_portrait = portrait.is_some();
        // The enemy picture is placed by the ROM's battler coordinate:
        // centre (176, 40 + MonCoords.y_offset - gEnemyMonElevation).
        let (mut enemy_ox, mut enemy_oy) = self.single_picture_origin(icons,false);
        let (mut player_ox, mut player_oy) = self.single_picture_origin(icons,true);
        if enemy_substitute {(enemy_ox,enemy_oy)=Self::substitute_origin(false);}
        if player_substitute {(player_ox,player_oy)=Self::substitute_origin(true);}
        if let Some(f)=&self.single_faint {if f.phase==1 {if f.enemy {enemy_oy+=f.visual.offset;}else{player_oy+=f.visual.offset;}}}
        // Ground shadow: the ROM's 32x8 sprite centred on (COORD_X, COORD_Y+29),
        // shown only for species that float (gEnemyMonElevation != 0).  It
        // rides the battler's *horizontal* displacement alone: its callback
        // copies `x`/`x2` and nothing else (`SpriteCB_EnemyShadow`,
        // src/battle_gfx_sfx_util.c:907-927) — a `ShakeMon`/emerge y2 moves the
        // picture while the shadow stays on the ground (M1021).
        let (_, enemy_elevation) = firered_data::battle_bg::mon_coords(icons.graphics_source(&self.single_animation_species(1)));
        if !self.ghost_art_visible() && !enemy_substitute && !has_portrait && mon_scale > 0.0 && enemy_elevation != 0 && !self.faint_picture_hidden(true) && !self.forced_switch_picture_offscreen(false) {
            let shadow = firered_data::battle_bg::enemy_mon_shadow();
            let sx0 = firered_data::battle_bg::OPPONENT_LEFT_CENTER.0
                - firered_data::battle_bg::ENEMY_SHADOW_W / 2;
            let sy0 = firered_data::battle_bg::OPPONENT_LEFT_CENTER.1
                + firered_data::battle_bg::ENEMY_SHADOW_CENTER_Y_OFFSET
                - firered_data::battle_bg::ENEMY_SHADOW_H / 2;
            for y in 0..firered_data::battle_bg::ENEMY_SHADOW_H {
                for x in 0..firered_data::battle_bg::ENEMY_SHADOW_W {
                    let i = ((y * 32 + x) as usize) * 4;
                    if shadow[i + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        (sx0 + x + enemy_sprite_x) as u32,
                        (sy0 + y) as u32,
                        Rgba::new(shadow[i], shadow[i + 1], shadow[i + 2], 255),
                    );
                }
            }
        }
        // Animation sprites the ROM ranks behind the foe's picture — the
        // shadow above keeps its own 200/priority-3 rank, the farthest of all.
        if let Some(ma) = self.move_anim.as_ref() {
            draw_anim_sprite_band(self, fb, ma, !ma.enemy_is_attacker(), AnimBand::BehindBoth,anim_background.as_ref(),obj_mix);
        }
        foe_hidden |= self.forced_switch_picture_offscreen(false) || (self.faint_picture_hidden(true) && !has_portrait) || self.future_hit_hidden(false);
        if foe_hidden {
            // nothing: the script hid the foe's sprite
        } else if has_portrait {
            let x2 = match self.win_slide {
                Some(elapsed) => (96 - 2 * elapsed as i32).max(0),
                None => match foe_sendout {
                    Some(t) => (2 * t.min(SEND_OUT_TRAINER_OUT) as i32).min(240),
                    None => (-240 + 2 * self.frame as i32).min(0),
                },
            };
            let px0 = firered_data::battle_bg::TRAINER_PIC_X + x2 + enemy_sprite_x;
            let py0 = firered_data::battle_bg::TRAINER_PIC_Y + enemy_sprite_y;
            #[cfg(target_os = "none")]
            if let Some(packed_pic) = portrait_packed {
                let fb_w = fb.width as i32;
                let fb_h = fb.height as i32;
                packed_pic.for_each_rgba(|idx, px| {
                    if px[3] != 0 {
                        let x = px0 + (idx % 64) as i32;
                        let y = py0 + (idx / 64) as i32;
                        if x >= 0 && x < fb_w && y >= 0 && y < fb_h {
                            let d = ((y * fb_w + x) as usize) * 4;
                            fb.data[d..d + 4].copy_from_slice(&[px[0], px[1], px[2], 255]);
                        }
                    }
                });
            }
            if let Some(pic) = portrait {
                for y in 0..64i32 {
                    for x in 0..64i32 {
                        let i = ((y as usize) * 64 + x as usize) * 4;
                        let px = &pic.pixels[i..i + 4];
                        if px[3] != 0 {
                            fb.set_pixel(
                                (px0 + x) as u32,
                                (py0 + y) as u32,
                                Rgba::new(px[0], px[1], px[2], 255),
                            );
                        }
                    }
                }
            }
        } else if mon_scale > 0.0 {
            let transformed_front = self.single_transform_art(false);
            let form_front = self.single_castform_art(icons, false);
            let packed_front = (cfg!(target_os = "none")
                && !self.enemy.shiny
                && !self.ghost_art_visible()
                && !enemy_substitute
                && transformed_front.is_none()
                && form_front.is_none())
                .then(|| icons.front_packed(&self.enemy.species, enemy_picture_personality))
                .flatten();
            #[cfg(target_os = "none")]
            let fast_front_steady = packed_front.is_some()
                && self.single_faint.is_none()
                && foe_sendout.is_none_or(|t| t >= 60)
                && self.picture_animation().and_then(|a| a.drawn_picture_matrix(1)).is_none()
                && !self.move_anim.as_ref().and_then(|a| a.drawn_minimize()).is_some_and(|v| v.actor == 1)
                && enemy_sprite_rot.is_none()
                && enemy_picture_alpha == 16
                && mon_scale == 1.0;
            #[cfg(not(target_os = "none"))]
            let fast_front_steady = false;

            #[cfg(target_os = "none")]
            if fast_front_steady {
                let pf = packed_front.unwrap();
                let ex = enemy_ox + enemy_sprite_x;
                let ey = enemy_oy + enemy_sprite_y;
                let fb_w = fb.width as i32;
                let fb_h = fb.height as i32;
                pf.for_each_rgba(|idx, px| {
                    if px[3] != 0 {
                        let x = ex + (idx % 64) as i32;
                        let y = ey + (idx / 64) as i32;
                        if x >= 0 && x < fb_w && y >= 0 && y < fb_h {
                            let c = mon_mix(Rgba::new(px[0], px[1], px[2], 255), 1);
                            let d = ((y * fb_w + x) as usize) * 4;
                            fb.data[d..d + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                        }
                    }
                });
            }
            if !fast_front_steady {
                let stale = self
                    .enemy_shiny
                    .as_ref()
                    .map(|(sp, personality, _)| {
                        sp != &self.enemy.species || *personality != enemy_picture_personality
                    })
                    .unwrap_or(true);
                let normal_front = if packed_front.is_some() {
                    None
                } else {
                    icons.front_for(&self.enemy.species, enemy_picture_personality)
                };
                if self.enemy.shiny && stale && form_front.is_none() && transformed_front.is_none()
                {
                    self.enemy_shiny = None;
                    if let Some(base) = normal_front.as_deref() {
                        self.enemy_shiny =
                            firered_data::battle_bg::tint_shiny(&self.enemy.species, base)
                                .map(|px| (self.enemy.species.clone(), enemy_picture_personality, px));
                    }
                }
                let shiny_front = self.enemy_shiny.as_ref().map(|(_, _, px)| px.as_slice());
                let front_rgba = if packed_front.is_some() {
                    None
                } else if self.ghost_art_visible() {
                    Some(include_bytes!("../../../../assets/battle_ghost.rgba").as_slice())
                } else if enemy_substitute {
                    Some(Self::substitute_art(false))
                } else if transformed_front.is_some() {
                    transformed_front.as_deref()
                } else if let Some(art) = form_front {
                    Some(art)
                } else if self.enemy.shiny {
                    shiny_front.or(normal_front.as_deref())
                } else {
                    normal_front.as_deref()
                };
                let foe_blend = match foe_sendout {
                    Some(t) if t >= FOE_MATERIALIZE => Some(
                        ((t - FOE_MATERIALIZE) * 16 / SEND_OUT_MATERIALIZE_LEN).min(16),
                    ),
                    Some(_) => Some(0),
                    None => None,
                };
                let erased = front_rgba.and_then(|front| {
                    self.single_faint
                        .as_ref()
                        .filter(|f| f.enemy && f.phase == 1 && f.visual.offset > 0)
                        .map(|f| {
                            let mut art = front.to_vec();
                            let start = (f.visual.rows.max(0) as usize * 8 * 64 * 4).min(art.len());
                            art[start..].fill(0);
                            art
                        })
                });
                let front_src: Option<MonArt<'_>> = if let Some(pf) = packed_front {
                    Some(
                        match self
                            .single_faint
                            .as_ref()
                            .filter(|f| f.enemy && f.phase == 1 && f.visual.offset > 0)
                        {
                            Some(f) => MonArt::FaintRows(pf, (f.visual.rows.max(0) as usize * 8).min(64)),
                            None => MonArt::Packed(pf),
                        },
                    )
                } else {
                    erased
                        .as_deref()
                        .or(front_rgba)
                        .map(MonArt::Rgba)
                };
                if let Some(front_src) = front_src {
                    let paint = move |r: u8, g: u8, b: u8| {
                        let c = match foe_blend {
                            Some(a) => mix_silhouette(&[r, g, b, 255], a),
                            None => Rgba::new(r, g, b, 255),
                        };
                        mon_mix(c, 1)
                    };
                    let picture_matrix = self
                        .picture_animation()
                        .and_then(|anim| anim.drawn_picture_matrix(1));
                    match (picture_matrix, foe_sendout.filter(|&t| t >= FOE_BALL_OPEN)) {
                        (Some(matrix), _) => {
                            blit_affine_mon_matrix_alpha_src(
                                fb,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + enemy_sprite_y,
                                matrix,
                                front_src,
                                enemy_picture_alpha,
                                paint,
                            );
                        }
                        (None, Some(t)) => {
                            let m = sendout_emerge_scale(t, FOE_BALL_OPEN).unwrap();
                            let rise = sendout_emergence(t, FOE_BALL_OPEN).unwrap().1;
                            blit_affine_mon_src(
                                fb,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + rise + enemy_sprite_y,
                                m,
                                enemy_sprite_rot,
                                front_src,
                                paint,
                            );
                        }
                        (None, None)
                            if self
                                .move_anim
                                .as_ref()
                                .and_then(|a| a.drawn_minimize())
                                .is_some_and(|v| v.actor == 1) =>
                        {
                            let matrix = self.move_anim.as_ref().unwrap().drawn_battler_matrix(1);
                            blit_affine_mon_matrix_src(
                                fb,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + enemy_sprite_y,
                                (matrix, 0, 0, matrix),
                                front_src,
                                paint,
                            );
                        }
                        (None, None) if enemy_sprite_rot.is_some() => {
                            blit_affine_mon_src(
                                fb,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + enemy_sprite_y,
                                0x100,
                                enemy_sprite_rot,
                                front_src,
                                paint,
                            );
                        }
                        (None, None) if enemy_picture_alpha < 16 => {
                            blit_affine_mon_alpha_src(
                                fb,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + enemy_sprite_y,
                                256,
                                enemy_sprite_rot,
                                front_src,
                                enemy_picture_alpha,
                                paint,
                            );
                        }
                        (None, None) => {
                            let size = ((64.0 * mon_scale) as i32).max(1);
                            let ex = enemy_ox + (64 - size) / 2 + enemy_sprite_x;
                            let ey = enemy_oy + (64 - size) + (64.0 * (1.0 - mon_scale)) as i32
                                + enemy_sprite_y;
                            for y in 0..size {
                                let sy = (y as f32 / mon_scale) as usize;
                                for x in 0..size {
                                    let sx = (x as f32 / mon_scale) as usize;
                                    let px = front_src.pixel_at(sx, sy);
                                    if px[3] != 0 {
                                        fb.set_pixel(
                                            (ex + x) as u32,
                                            (ey + y) as u32,
                                            paint(px[0], px[1], px[2]),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Player back sprite 64×64 bottom-left (FRLG placement; the
        // message box overlaps its lower edge like the original). The
        // menu icon is the fallback when no back sheet exists (egg,
        // ghost).
        let stale_back = self
            .player_shiny
            .as_ref()
            .map(|(sp, personality, _)| sp != &self.player.species || *personality != player_picture_personality)
            .unwrap_or(true);
        let transformed_back = self.single_transform_art(true);
        let form_back = self.single_castform_art(icons,true);
        if self.player.shiny && stale_back && form_back.is_none() && transformed_back.is_none() {
            self.player_shiny = None;
            if let Some(base) = icons.back_for(&self.player.species, player_picture_personality) {
                self.player_shiny = firered_data::battle_bg::tint_shiny(&self.player.species, base)
                    .map(|px| (self.player.species.clone(), player_picture_personality, px));
            }
        }
        // …and the ones between the two pictures, drawn once the foe's is down
        // (M1040).
        if let Some(ma) = self.move_anim.as_ref() {
            draw_anim_sprite_band(self, fb, ma, !ma.enemy_is_attacker(), AnimBand::Between,anim_background.as_ref(),obj_mix);
        }
        // The player's side shows the trainer back picture until the send-out
        // replaces it with the mon's back sprite (PlayerHandleDrawTrainerPic:
        // the sprite slides in from x2 = 240 at 2 px per frame,
        // SpriteCB_TrainerSlideIn; SpriteCB_TrainerSlideOut walks it back out
        // at the same speed once the ball is thrown, docs/regression-m420). A
        // Safari Zone battle never sends a mon (its battler data is zeroed,
        // BattleIntroDrawTrainersOrMonsSprites), so the picture stays for the
        // whole battle.
        let sendout = self.sendout_t;
        let mon_out = !self.safari && !self.old_man
            && match sendout {
                // The mon rises out of the ball the moment it pops open — ten
                // frames of silhouette before the burst takes over.
                Some(t) => t >= SEND_OUT_RELEASE,
                None => !matches!(self.phase, BattlePhase::Intro),
            };
        let show_back_pic =
            self.safari || self.old_man || (matches!(self.phase, BattlePhase::Intro) && !mon_out);
        if show_back_pic {
            // The throw's own animation starts on the frame the walk does
            // (`PlayerHandleIntroTrainerBallThrow`'s `StartSpriteAnim(sprite, 1)`
            // — the sheet's second frame, then 6/6/24 through the follow-through
            // and back to the idle, `sAnimCmd_Red_1`,
            // src/data/trainer_graphics/back_pic_anims.h:1-8).
            //
            // M970: that frame is `t = 1`, not `t = 0`. The send-out clock runs
            // one past the ROM's throw frame — the ball's first flight frame is
            // `t = 34` and the throw's walk already takes its immediate first
            // step there (`PlayerThrowBall_StartAnimLinearTranslation` calls
            // `AnimTranslateLinear` itself, src/battle_anim_mons.c:1025-1031) —
            // and the ROM's own frames show the *picture* untouched by that
            // offset: f19, f26 and f32 still show `sAnimCmd_Red_1`'s first,
            // second and third frames, where feeding `t` had the port a frame
            // ahead on each (docs/regression-m970). `t = 0` is the frame before
            // the throw, when the portrait is still the idle sheet frame.
            let frame = if self.old_man {
                self.ball_anim.as_ref().map_or(0, |a| match a.t {
                    0..=23 => 1, 24..=32 => 2, 33..=56 => 3, _ => 0,
                })
            } else if self.pokedude.is_some() {match sendout {Some(1..=24)=>1,Some(25..=33)=>2,Some(34..=57)=>3,_=>0}} else { match sendout {
                Some(0) => 0,
                Some(t) => firered_data::battle_bg::trainer_back_throw_frame(t - 1),
                None => 0,
            }};
            let safari_pose=self.move_anim.as_ref().and_then(|a|a.drawn_safari_player_pose());
            let frame=safari_pose.map_or(frame,|pose|pose.0);
            if let Some(pic) = firered_data::battle_bg::trainer_back_pic_frame(if self.old_man {"old_man"} else if self.pokedude.is_some() {"pokedude"} else if self.player_female {"leaf"} else {"red"}, frame) {
                let x2 = match sendout {
                    // The walk out (see `SEND_OUT_TRAINER_OUT`): a straight
                    // 120 px over its fifty frames, then the portrait is gone.
                    Some(t) => {
                        -(SEND_OUT_TRAINER_WALK * t.min(SEND_OUT_TRAINER_OUT) as i32
                            / SEND_OUT_TRAINER_OUT as i32)
                    }
                    // Native DrawTrainer already completed the slide. Safari
                    // retains that portrait when the ordinary renderer resumes.
                    None if self.native_sendout_completed() => 0,
                    None => (240 - 2 * self.frame as i32).max(0),
                };
                blit_rgba_faded(
                    fb,
                    pic,
                    64,
                    64,
                    firered_data::battle_bg::TRAINER_BACK_PIC_X + x2 + safari_pose.map_or(0,|pose|pose.1),
                    firered_data::battle_bg::TRAINER_BACK_PIC_Y,
                    obj_mix,
                );
            }
        }
        let player_bob = self.bounce_off(true)+i32::from(player_substitute && self.bounce_t.is_none());
        let packed_back = (cfg!(target_os = "none")
            && !player_hidden
            && mon_out
            && !player_substitute
            && transformed_back.is_none()
            && form_back.is_none()
            && !self.player.shiny)
            .then(|| icons.back_packed(&self.player.species, player_picture_personality))
            .flatten();
        #[cfg(target_os = "none")]
        let fast_back_steady = packed_back.is_some()
            && self.single_faint.is_none()
            && sendout.is_none_or(|t| t >= 122)
            && self.picture_animation().and_then(|a| a.drawn_picture_matrix(0)).is_none()
            && !self.move_anim.as_ref().and_then(|a| a.drawn_minimize()).is_some_and(|v| v.actor == 0)
            && player_sprite_rot.is_none()
            && player_picture_alpha == 16;
        #[cfg(not(target_os = "none"))]
        let fast_back_steady = false;

        let shiny_back = if player_hidden || !mon_out || packed_back.is_some() {
            None
        } else {
            self.player_shiny.as_ref().map(|(_, _, px)| px.as_slice())
        };
        let back_rgba = if player_hidden || packed_back.is_some() {
            None
        } else if player_substitute && mon_out {
            Some(Self::substitute_art(true))
        } else if transformed_back.is_some() && mon_out {
            transformed_back.as_deref()
        } else if form_back.is_some() && mon_out {
            form_back
        } else if self.player.shiny && mon_out {
            shiny_back.or_else(|| icons.back_for(&self.player.species, player_picture_personality))
        } else if !mon_out {
            None
        } else {
            icons.back_for(&self.player.species, player_picture_personality)
        };
        let back_src: Option<MonArt<'_>> = packed_back
            .map(|pb| {
                match self
                    .single_faint
                    .as_ref()
                    .filter(|f| !f.enemy && f.phase == 1 && f.visual.offset > 0)
                {
                    Some(f) => MonArt::FaintRows(pb, (f.visual.rows.max(0) as usize * 8).min(64)),
                    None => MonArt::Packed(pb),
                }
            })
            .or_else(|| back_rgba.map(MonArt::Rgba));
        let materialize = match sendout {
            Some(t) if t >= SEND_OUT_MATERIALIZE => Some(
                ((t - SEND_OUT_MATERIALIZE) * 16 / SEND_OUT_MATERIALIZE_LEN).min(16),
            ),
            Some(_) => Some(0),
            None => None,
        };
        #[cfg(target_os = "none")]
        if fast_back_steady {
            let pb = packed_back.unwrap();
            let bx = player_ox + player_sprite_x;
            let by = player_oy + player_bob + player_sprite_y;
            let fb_w = fb.width as i32;
            let fb_h = fb.height as i32;
            pb.for_each_rgba(|idx, px| {
                if px[3] != 0 {
                    let x = bx + (idx % 64) as i32;
                    let y = by + (idx / 64) as i32;
                    if x >= 0 && x < fb_w && y >= 0 && y < fb_h {
                        let c = mon_mix(Rgba::new(px[0], px[1], px[2], 255), 0);
                        let d = ((y * fb_w + x) as usize) * 4;
                        fb.data[d..d + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                    }
                }
            });
        }
        if player_hidden || fast_back_steady {
            // nothing: the script hid the player's sprite (or fast ROM path drew it)
        } else if let Some(back_src) = back_src {
            let (m, rise) = match sendout {
                Some(t) => (
                    sendout_emerge_scale(t + SEND_OUT_EMERGE_LEAD, SEND_OUT_BALL_OPEN)
                        .unwrap_or(0x100),
                    sendout_emergence(t, SEND_OUT_BALL_OPEN)
                        .map(|(_, rise)| rise)
                        .unwrap_or(0),
                ),
                None => (0x100, 0),
            };
            let paint = |r: u8, g: u8, b: u8| {
                let c = match materialize {
                    Some(a) => mix_silhouette(&[r, g, b, 255], a),
                    None => Rgba::new(r, g, b, 255),
                };
                mon_mix(c, 0)
            };
            if let Some(matrix)=self.picture_animation().and_then(|a|a.drawn_picture_matrix(0)) {
                blit_affine_mon_matrix_alpha_src(fb,player_ox+32+player_sprite_x,player_oy+32+rise+player_bob+player_sprite_y,matrix,back_src,player_picture_alpha,paint);
            } else if self.move_anim.as_ref().and_then(|a|a.drawn_minimize()).is_some_and(|v|v.actor==0) {
                let matrix=self.move_anim.as_ref().unwrap().drawn_battler_matrix(0);
                blit_affine_mon_matrix_src(fb,player_ox+32+player_sprite_x,player_oy+32+rise+player_bob+player_sprite_y,(matrix,0,0,matrix),back_src,paint);
            } else {
                blit_affine_mon_alpha_src(
                    fb,
                    player_ox + 32 + player_sprite_x,
                    player_oy + 32 + rise + player_bob + player_sprite_y,
                    m,
                    player_sprite_rot,
                    back_src,
                    player_picture_alpha,
                    paint,
                );
            }

        } else if !show_back_pic && !player_hidden {
            if let Some(icon) = icons.icon_for(&self.player.species, player_picture_personality) {
                for y in 0..32i32 {
                    for x in 0..32i32 {
                        let i = ((y as usize) * 32 + x as usize) * 4;
                        let px = &icon[i..i + 4];
                        if px[3] != 0 {
                            fb.set_pixel(
                                (player_ox + 8 + x + player_sprite_x) as u32,
                                (player_oy + y + player_bob + player_sprite_y) as u32,
                                Rgba::new(px[0], px[1], px[2], 255),
                            );
                        }
                    }
                }
            }
        }

        let mut sendout_objects=self.pokedude.as_ref().filter(|p|p.exit_normal.is_some()||p.exit_fast.is_some()).map(|_|FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0)));
        {let fb=sendout_objects.as_mut().unwrap_or(&mut *fb);
        // The foe's send-out is the ROM's other path (SpriteCB_OpponentMonSendOut,
        // src/pokeball.c): nothing is thrown — its ball simply sits on the
        // mon's spot, `BATTLER_COORD_Y + 24`, closed for sixteen frames and
        // then playing its opening frame and the lid-off shell
        // (docs/regression-m449).
        if let Some(t) = self.foe_sendout_t {
            if (FOE_BALL_APPEAR..FOE_BALL_GONE).contains(&t) {
                let frame = if t < FOE_BALL_OPEN {
                    0
                } else if t < FOE_BALL_OPEN + 5 {
                    1
                } else {
                    2
                };
                crate::ball_anim::draw_ball_frame(
                    fb,
                    firered_data::battle_bg::OPPONENT_LEFT_CENTER.0,
                    firered_data::battle_bg::OPPONENT_LEFT_CENTER.1 + 24,
                    enemy_ball_kind,
                    frame,
                );
            }
        }
        // The ball's own burst: 16 particles leave its mouth a frame apart
        // (subpriority 28, in front of the ball's 29) — the ROM's frames have
        // them hiding part of the ball while it opens (docs/regression-m450).
        // **The task's first run is the frame *after* the ball's own switch**:
        // `AnimateBallOpenParticles` is called in the same callback as
        // `StartSpriteAnim(sprite, 1)` (SpriteCB_ReleaseMonFromBall /
        // SpriteCB_PokeballReleaseMon), and `PokeBallOpenParticleAnimation`
        // creates its first particle on its own first run — so the ROM's frame
        // after the open still reads 26 reds with no orange, and the first five
        // orange pixels land on `release + 1` (M912: the foe's own frames,
        // docs/regression-m912, which is also what the intro's `OPEN + 1` says).
        if let Some(t) = self.foe_sendout_t {
            crate::ball_anim::draw_ball_open_particles(
                fb,
                firered_data::battle_bg::OPPONENT_LEFT_CENTER.0,
                firered_data::battle_bg::OPPONENT_LEFT_CENTER.1 + 24 - 5,
                enemy_ball_kind,
                t,
                FOE_BALL_OPEN + 1,
            );
        }
        if let Some(t) = self.sendout_t {
            // `SpriteCB_ReleaseMonFromBall` anchors the burst on the ball's own
            // x/y (`AnimateBallOpenParticles(sprite->x, sprite->y - 5, ...)`,
            // src/pokeball.c:759-771), which by then is wherever the walk left
            // it — not the aim point (M970).
            //
            // The anchor is the ROM's **code** ("the release's own next frame",
            // as above), and the clock is the ROM's own *displayed* timeline:
            // its machine holds the whole sprite layer for one frame at
            // `SEND_OUT_DISPLAY_HOLD`, so the particles' own step for that
            // frame never happens. Between the two, every frame the particles
            // are visible on matches the ROM (M1005: 0 px, whole window);
            // M971 measured both halves of this separately — the code anchor
            // alone leaves f94..f118 1745 px out, the old `+ 1` alone leaves
            // f87..f93 226 px out — and left the constant on the later one
            // because the hold's *cause* in the ROM's own code is only
            // suspected. The hold itself is not: the ROM's f93 and f94 are
            // byte-identical (re-measured, two runs), and a sprite-table dump
            // reads every x/y, x2/y2, callback and invisibility bit unchanged
            // across that frame while the task-driven healthbox slide starts on
            // it (M965).
            let ((px, py), _) = ball_throw_pose(
                SEND_OUT_BALL_FROM,
                sendout_ball_dest(icons.graphics_source(&self.player.species)),
                SEND_OUT_BALL_SPEED,
                SEND_OUT_BALL_END - SEND_OUT_BALL_START,
            );
            crate::ball_anim::draw_ball_open_particles(
                fb,
                px,
                py - 5,
                crate::ball_anim::BallKind::from_mon(&self.player),
                sendout_sprite_clock(t),
                SEND_OUT_RELEASE,
            );
        }
        // The send-out's ball: thrown from the trainer's raised hand (48, 70)
        // down toward the mon's own slot, the fall accelerating — the ROM's own
        // aim point, `sendout_ball_dest` — then resting where its own walk left
        // it until the release pops it open (docs/regression-m449). The shell
        // holds **six** frames, not five: the anim's `ANIMCMD_END` leaves the
        // last art up for the frame it is read on and `SpriteCB_ReleasedMonFlyOut`
        // only hides the sprite the frame after (the intro's `OPEN + 11`).
        //
        // The ROM never snaps the ball onto the aim point: the walk stops when
        // its counter runs out, one slow-sub-step short (M970 measured the ball
        // at 25, 50, 75, ... steps of its own spin across the whole flight), and
        // the flight's last frames put the closed ball behind the message box's
        // own top edge — the ROM's frames have no ball pixels from f75 on.
        if let Some(t) = self.sendout_t {
            if (SEND_OUT_BALL_START..SEND_OUT_RELEASE + 11).contains(&t) {
                let walk = (t - SEND_OUT_BALL_START)
                    .min(SEND_OUT_BALL_END - SEND_OUT_BALL_START);
                let ((bx, by), turns) = ball_throw_pose(
                    SEND_OUT_BALL_FROM,
                    sendout_ball_dest(icons.graphics_source(&self.player.species)),
                    SEND_OUT_BALL_SPEED,
                    walk,
                );
                let frame = if t < SEND_OUT_RELEASE {
                    0
                } else if t < SEND_OUT_RELEASE + 5 {
                    1
                } else {
                    2
                };
                draw_rolling_ball(
                    fb,
                    bx,
                    by,
                    crate::ball_anim::BallKind::from_mon(&self.player),
                    frame,
                    turns,
                );
            }
        }

        }
        if let Some(layer)=sendout_objects {for y in 0..160u32 {for x in 0..240u32 {if let Some(c)=layer.get_pixel(x,y).filter(|c|c.a!=0){fb.set_pixel(x,y,obj_mix(c));}}}}

        // Move-animation sprites (createsprite): real tile graphics from
        // the ROM's animation sheets (M367), keyed by the sprite template.
        // Templates without a sheet (tag-0 utility sprites) fall back to
        // the mote; mon-move sprites render as battler displacement.
        //
        // The layer is painted in three bands around the two battler pictures
        // (M1040): the ROM's `SortSprites` ranks the pictures and these
        // sprites in *one* list, so a `createsprite …, 66` sprite (two ranks
        // behind the picture it names) has to come out from behind it.
        if let Some(ma) = self.move_anim.as_ref() {
            draw_anim_sprite_band(self, fb, ma, !ma.enemy_is_attacker(), AnimBand::InFront,anim_background.as_ref(),obj_mix);
            if let (Some(picture),Some(under))=(ma.drawn_role_play(),role_play_under.as_deref()) {
                draw_role_play_silhouette(fb,ma.alpha_blend(),picture,under);
            }
            if let (Some(view),Some(under))=(ma.drawn_minimize(),minimize_under.as_deref()) {
                let transform_front=self.single_transform_art(false);let transform_back=self.single_transform_art(true);
                let back=transform_back.as_deref().or_else(|| self.single_castform_art(icons,true)).or_else(|| icons.back_for(&self.player.species,player_picture_personality));let front=transform_front.as_deref().or_else(|| self.single_castform_art(icons,false)).map(std::borrow::Cow::Borrowed).or_else(|| icons.front_for(&self.enemy.species,enemy_picture_personality));
                if let (Some(back),Some(front))=(back,front.as_deref()) {
                    let (dx0,dy0)=ma.drawn_battler_offset(0);let (dx1,dy1)=ma.drawn_battler_offset(1);
                    let blockers=[MinimizeOccluder {rank:542,origin:(player_ox+dx0,player_oy+player_bob+dy0),matrix:ma.drawn_battler_matrix(0),art:back},MinimizeOccluder {rank:552,origin:(enemy_ox+dx1,enemy_oy+dy1),matrix:ma.drawn_battler_matrix(1),art:front}];
                    let (origin,art)=if view.actor==0 {((player_ox,player_oy+player_bob),back)}else{((enemy_ox,enemy_oy),front)};
                    let actor=if view.actor==0 {&self.player}else{&self.enemy};
                    let shiny=if actor.shiny && self.single_castform_art(icons,view.actor==0).is_none() && self.transform.pictures[view.actor].is_none() {firered_data::battle_bg::tint_shiny(&actor.species,art)}else{None};
                    draw_minimize_clones(fb,ma,origin,shiny.as_deref().unwrap_or(art),under,&blockers);
                }
            }
            draw_surf_wave(fb, ma);
            if let Some(mask)=ma.picture_window() {
                let player = mask.actor() == 0;
                let mon=if player {&self.player}else{&self.enemy};
                let transformed=self.single_transform_art(player);
                let form_art = self.single_castform_art(icons, player);
                let substitute = if player { player_substitute } else { enemy_substitute };
                let (x, y) = if player { (player_ox, player_oy + player_bob) } else { (enemy_ox, enemy_oy) };
                let (dx, dy) = ma.drawn_battler_offset(mask.actor());
                if !substitute && transformed.is_none() && form_art.is_none() {
                    let packed = if cfg!(target_os = "none") {
                        if player {
                            icons.back_packed(&mon.species, mon.personality)
                        } else {
                            icons.front_packed(&mon.species, mon.personality)
                        }
                    } else {
                        None
                    };
                    if let Some(packed) = packed {
                        draw_picture_window_src(fb, ma, mask, (x + dx, y + dy), MonArt::Packed(packed), None);
                    } else if let Some(art) = if player {
                        icons.back_for(&mon.species, mon.personality).map(std::borrow::Cow::Borrowed)
                    } else {
                        icons.front_for(&mon.species, mon.personality)
                    } {
                        draw_picture_window(fb, ma, mask, (x + dx, y + dy), &art, None);
                    }
                } else {
                    let art = if substitute {
                        Some(Self::substitute_art(player))
                    } else {
                        transformed.as_deref().or(form_art)
                    };
                    if let Some(art) = art {
                        draw_picture_window(fb, ma, mask, (x + dx, y + dy), art, None);
                    }
                }
            }
        }

        /// Paint one band of the animation layer, farthest sprite first.
        ///
        /// `SortSprites` (src/sprite.c:368-437) is a stable ascending sort of
        /// `gSprites` by `subpriority | (oam.priority << 8)` (:363-372) whose
        /// head takes OAM entry 0 — the entry the hardware draws *in front*.
        /// The port paints, so `MoveAnim::sprites_in_band` hands this the band
        /// the other way (largest rank first); a "band" is one stretch of that
        /// order with no battler picture inside, so `draw` paints
        /// `BehindBoth` before the foe's picture, `Between` between the two and
        /// `InFront` after the player's.  A nested fn because the body needs
        /// this function's `fb` and no `self`.
        fn draw_anim_sprite_band(
            battle: &Battle,
            fb: &mut FrameBuffer,
            ma: &crate::move_anim::MoveAnim,
            attacker_is_player: bool,
            band: AnimBand,
            background: Option<&FrameBuffer>,
            mix:impl Fn(Rgba)->Rgba,
        ) {
            let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
            for layer in ma.picture_layers(band) {
                let sp = match layer {
                    crate::move_anim::PictureLayer::Sprite(sprite) => sprite,
                    crate::move_anim::PictureLayer::Trace(trace) => {
                        if let Some(background) = background {
                            battle.draw_trace_picture(fb, ma, trace, background);
                        }
                        continue;
                    }
                };
                // `sprite->invisible` sprites (AnimStringWrap_Step's blink) are
                // in `gSprites` but not on screen.
                if crate::move_anim::MoveAnim::sprite_hidden(sp) {
                    continue;
                }
                // Re-anchoring templates (hit splats) override their side
                // from args[2]; others anchor to the createsprite side.
                let side = sp.anchor_override.unwrap_or(sp.side);
                let anchor_player =
                    (side as i32 == crate::move_anim::ANIM_TARGET) != attacker_is_player;
                // The sprite's own x/y are offsets from its *anchor mon's*
                // centre (decomp InitSpritePosToAnimTarget's BATTLER_COORD_X_2
                // / Y_PIC_OFFSET), not from the capture tool's synthetic
                // anchors — M583 found them 24px/4px off the real ones.
                let (cx, cy) = if anchor_player {
                    let side = if attacker_is_player {
                        crate::move_anim::ANIM_ATTACKER
                    } else {
                        crate::move_anim::ANIM_TARGET
                    };
                    (ma.anchor(side).coord_x(), ma.pic_offset_y_side(side))
                } else {
                    let side = if attacker_is_player {
                        crate::move_anim::ANIM_TARGET
                    } else {
                        crate::move_anim::ANIM_ATTACKER
                    };
                    (ma.anchor(side).coord_x(), ma.pic_offset_y_side(side))
                };
                // `sprite->x2`/`y2` ride on top: several callbacks drift their
                // sprite away from the anchor (`AnimRoarNoiseLine_Step`).
                //
                // What does *not* ride along is the mon's own displacement: an
                // anim sprite's `x`/`y` are written once, when it is created
                // (`AnimSpriteOnMonPos` only places itself on its first
                // callback, src/battle_anim_mons.c:1409-1430), while `ShakeMon`
                // / `ShakeMon2` write the *battler* sprite's `x2`/`y2` and
                // nothing else (src/battle_anim_mon_movement.c:94-137), as do
                // the Lunge/Dip movers. SCRATCH's animation is the proof: the
                // ROM's scratch sprite stays at x=176 — its creation x — across
                // all six shakes of the target it is anchored to
                // (tools/mgba/stinger_probe.lua, `M857_TAG=10137` =
                // ANIM_TAG_SCRATCH, whose `x`/`x2` columns read 176/0 on every
                // frame), so the shake terms that used to be added here put
                // ours 3 px right on the frame `battle_move_anim` captures.
                let (ox, oy) = crate::move_anim::MoveAnim::offset(sp);
                let x = cx + sp.x as i32 + ox;
                let y = cy + sp.y as i32 + oy;
                match sp.kind {
                    crate::move_anim::SpriteKind::HitSplat
                    | crate::move_anim::SpriteKind::Particle => {
                        // Templates with no graphics of their own: the palette
                        // blends run on the hardware registers (setalpha /
                        // BlendBattleAnimPal) and the mon movers drive the
                        // battler's own sprite (MoveAnim::mon_sprite_offsets).
                        // Painting a placeholder mote for them speckled four of
                        // them through 77 moves (audit §4.2).
                        const GFX_LESS: &[&str] = &[
                            "gSimplePaletteBlendSpriteTemplate",
                            "gComplexPaletteBlendSpriteTemplate",
                            "gSlideMonToOriginalPosSpriteTemplate",
                            "gSlideMonToOffsetSpriteTemplate",
                            "gSlideMonToOffsetAndBackSpriteTemplate",
                            "gHorizontalLungeSpriteTemplate",
                            "gVerticalDipSpriteTemplate",
                            "gBowMonSpriteTemplate",
                            "gShakeMonOrTerrainSpriteTemplate",
                        ];
                        if GFX_LESS.contains(&sp.template.as_str()) {
                            continue;
                        }
                        let drawn=if sp.template.starts_with("StudioSprite:")&&ma.preview_sprites.is_some(){
                            draw_studio_particle(fb,sp,x,y,ma.preview_sprites.as_deref())
                        }else{draw_anim_sprite_blended_with_mix(fb,gfx,sp,x,y,ma.alpha_blend(),background,&mix)};
                        if !drawn {
                            let c = mix(move_anim_tag_color(sp.tag));
                            for dy in -1i32..=1 {
                                for dx in -1i32..=1 {
                                    if dx.abs() + dy.abs() <= 1 {
                                        let (px, py) = (x + dx, y + dy);
                                        if (0..SCREEN_W).contains(&px)
                                            && (0..SCREEN_H).contains(&py)
                                        {
                                            fb.set_pixel(px as u32, py as u32, c);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    crate::move_anim::SpriteKind::MonMove => {}
                }
            }
        }

        // AnimTask_ThrowBall uses priority2/subpriority29 (rank541), in
        // front of both battlers, but LaunchBattleAnimation promotes the
        // healthboxes to priority0. Paint this raw OBJ before those boxes.
        if let Some((kind,x,y)) = self.move_anim.as_ref().and_then(|a|a.drawn_trainer_ball()) {
            blit_rgba_faded(fb,firered_data::battle_balls::frame(kind.art_name(),0),16,16,x-8,y-8,obj_mix);
        }

        let eff_tint = |is_enemy_victim: bool| {
            if self.hit_anim.is_none() {
                return panel;
            }
            let victim_is_enemy = matches!(self.hit_anim, Some((_, true)));
            if victim_is_enemy != is_enemy_victim {
                return panel;
            }
            match self.last_eff {
                n if n > 10 => Rgba::rgb(0xF8, 0xDC, 0xDC),
                n if n > 0 && n < 10 => Rgba::rgb(0xDC, 0xE8, 0xF8),
                _ => panel,
            }
        };
        // Party tray: the battle-start party balls, drawn *before* the
        // healthboxes — the ROM's OAM sort puts the boxes (subpriority 1) in
        // front of the balls (9) and the tray (10), and the tray only ever
        // shows while the boxes are still off-screen (they arrive with the
        // send-out), so the layering costs nothing and the fade runs behind
        // the incoming boxes exactly like the ROM's.
        if let Some(tray) = self.party_tray.as_ref().filter(|t| !t.finished()) {
            if tray.weight(0) > 0 {
                draw_party_tray(fb, tray, false, tray_under.as_deref());
            }
            if tray.weight(1) > 0 {
                draw_party_tray(fb, tray, true, tray_under.as_deref());
            }
        }

        // Enemy healthbox: the ROM's 128x32 art (two 64x32 OAM sprites) whose
        // top-left is (12, 14) in a single battle — centre (44, 30) minus the
        // sprite's centre-to-corner vector (-32, -16)
        // (InitBattlerHealthboxCoords, battle_interface.c:733).
        // The player's box art lands one pixel lower than the sprite maths
        // suggests: sliding the art over the ROM's battle frame picks (126, 73)
        // as the best match (70.8% of its opaque pixels, the rest covered by
        // the nickname, level and HP bar).
        // Both boxes carry the entry slide (box_slide_dx): the foe's comes in
        // from the left, the player's from the right.
        {
        let mix_original=obj_mix;
        let obj_mix=|c|mix_original(crate::studio_ui::hud_color(c,self.level_flash.map(|f|f.coeff())));
        let player_mix_original=player_box_mix;
        let player_box_mix=|c|player_mix_original(crate::studio_ui::hud_color(c,self.level_flash.map(|f|f.coeff())));
        let ink=obj_mix(Rgba::rgb(hb_ink[0],hb_ink[1],hb_ink[2]));
        let ink_shadow=obj_mix(Rgba::rgb(hb_shadow[0],hb_shadow[1],hb_shadow[2]));
        let (enemy_x,enemy_y)=crate::studio_ui::hud_offset("single_opponent");
        let (player_x,player_y)=crate::studio_ui::hud_offset(if self.safari{"safari"}else{"single_player"});
        let enemy_dx = self.box_slide_dx(true)+enemy_x;
        let player_dx = self.box_slide_dx(false)+player_x;
        // The player's box rides the action menu's bounce (docs/regression-m402
        // saw it as a static one-row difference between the two oracle frames;
        // it is the same sine the mon sprite rides).
        let enemy_future_y=self.future_healthbox_y(false)+enemy_y;
        let player_future_y=self.future_healthbox_y(true)+player_y;
        let player_box_y = PLAYER_BOX.1 + self.bounce_off(false);
        if !self.faint_hidden[1] {
        blit_rgba_faded(
            fb,
            firered_data::battle_bg::healthbox_opponent(),
            firered_data::battle_bg::HEALTHBOX_W as i32,
            firered_data::battle_bg::HEALTHBOX_OPPONENT_H as i32,
            OPPONENT_BOX.0 + enemy_dx + enemy_hit_x + enemy_dash_x,
            OPPONENT_BOX.1 + enemy_hit_y + enemy_future_y,
            obj_mix,
        );
        #[cfg(not(target_os = "none"))]
        if let Some(bg) = anim_background {
            BATTLE_ANIM_BG.with(|c| *c.borrow_mut() = Some(bg));
        }
        let foe_label: &str = if self.ghost_art_visible() { "GHOST" } else { self.healthbox_mon(false).display_name() };
        // Nickname slot: art rows 5..15 land on screen y 19..29 (the ROM's
        // window paste drops the first five rows), x from art 8 -> 20.
        draw_text_small(fb, 20 + enemy_dx, 17 + enemy_future_y, foe_label, ink, ink_shadow);
        // UpdateNickInHealthbox omits gender for the displayed GHOST identity.
        // Keep the actual Mon's gender available once the Scope reveals it.
        if let Some(code) = gender_symbol(self.healthbox_mon(false)).filter(|_| !self.ghost_art_visible()) {
            let w = firered_data::SmallFont::text_width(foe_label);
            draw_glyph_small(
                fb,
                20 + enemy_dx + w,
                17 + enemy_future_y,
                code,
                obj_mix(gender_ink(code)),
                ink_shadow,
            );
        }
        // Level: `UpdateLvlInHealthbox` prints "{LV_2}" — one 8-px ligature
        // glyph (small-font code 0x105) — followed by the digits, the pair
        // right-aligned in the 24-px field at art 64..88 -> screen 76..100 by
        // x = 5*(3-digits) (battle_interface.c:763-770).
        let mut num_buf = [0u8; 8];
        let lv_len = {
            let mut c = std::io::Cursor::new(&mut num_buf[..]);
            let _ = std::io::Write::write_fmt(&mut c, format_args!("{enemy_level}"));
            c.position() as usize
        };
        let lv = std::str::from_utf8(&num_buf[..lv_len]).unwrap_or("");
        let lv_x = 76 + 5 * (3 - lv.len() as i32);
        draw_glyph_small(fb, lv_x + enemy_dx, 17 + enemy_future_y, CHAR_LV_2, ink, ink_shadow);
        draw_text_small(fb, lv_x + 8 + enemy_dx, 17 + enemy_future_y, lv, ink, ink_shadow);
        let enemy_status=self.healthbox_status(false);
        if !enemy_status.is_none() {
            // Status badge slot: art 8..32 x 16..24 -> screen (20, 30).
            draw_status_badge_faded(fb, 20 + enemy_dx, 30 + enemy_future_y, &enemy_status, obj_mix);
        }
        let enemy_shown = self
            .hp_anim
            .filter(|(e, _, _)| *e)
            .map(|(_, s, _)| s as u16)
            .or(self.hp_show[1])
            .unwrap_or(enemy_hp);
        // HP bar: the 48-px strip starts at x 52; the ROM frame puts its top
        // at y 30 (= the box sprite's y). The "HP" label is the bar sprite's
        // first two tiles, drawn to the left of the strip (x-16).
        draw_hp_bar_with_pixels(fb, 52 + enemy_dx, 30 + enemy_future_y, 48, enemy_shown, self.enemy.max_hp, self.native_bar_pixels(true), None, obj_mix);
        draw_healthbar_label(fb,36 + enemy_dx,30 + enemy_future_y,healthbox_has_major_status(&enemy_status),None,obj_mix);

        // Player info panel (bottom-right above message box). In Safari Zone
        // battles the player's mon is on the sidelines: the decomp's safari
        // healthbox shows the catch/escape factors instead.
        }
        if self.safari {
            // Safari Zone: the player's mon is on the sidelines, so its slot
            // holds the safari box instead (healthbox_safari.png — two 64x64
            // sprites at the player's healthbox centre (158, 88), art top-left
            // (126, 56)). It carries the same entry slide and menu bounce as
            // the other boxes.
            let dx = player_dx + player_hit_x + player_dash_x;
            let dy = self.bounce_off(false) + player_hit_y+player_y;
            if crate::studio_ui::hud_enabled(){blit_rgba_faded(fb, firered_data::battle_bg::healthbox_safari(), 128, 64, 126 + dx, 56 + dy,obj_mix);}else{blit_rgba(fb,firered_data::battle_bg::healthbox_safari(),128,64,126+dx,56+dy);}
            // The ROM's two runtime texts: UpdateSafariBallsTextOnHealthbox
            // pastes the 8-tile run at tile 2 (+0x800 for its tail) and
            // UpdateLeftNoOfBallsTextOnHealthbox right-aligns "Left: N" to
            // x 47 of the block pasted at tile 22.
            draw_text_small(fb, 142 + dx, 59 + dy, "SAFARI BALLS", ink, ink_shadow);
            let left = format!("Left: {}", self.safari_shown_balls());
            let w = firered_data::SmallFont::text_width(&left);
            draw_text_small(fb, 221 + dx - w, 75 + dy, &left, ink, ink_shadow);
        } else if !self.old_man && !self.faint_hidden[0] {
            let ink=player_box_mix(Rgba::rgb(hb_ink[0],hb_ink[1],hb_ink[2]));
            let ink_shadow=player_box_mix(Rgba::rgb(hb_shadow[0],hb_shadow[1],hb_shadow[2]));
            // Player healthbox: 128x64 art, top-left (126, 72) — centre
            // (158, 88) minus the sprite's vector (-32, -16); the right 14
            // columns fall off the 240-px screen exactly like the ROM.
            blit_rgba_tinted(
                fb,
                firered_data::battle_bg::healthbox_player(),
                firered_data::battle_bg::HEALTHBOX_W as i32,
                firered_data::battle_bg::HEALTHBOX_PLAYER_H as i32,
                PLAYER_BOX.0 + player_dx + player_hit_x + player_dash_x,
                player_box_y + player_hit_y + player_future_y,
                // The level-up's flash blends the box's frame colour in
                // place (`B_ANIM_LVL_UP`).
                self.level_flash.map(|f| f.coeff()),
                // …and the palette fade's OBJ half, on top (M862).
                player_box_mix,
            );
            // Every field inside the box follows the art (the ROM moves the
            // whole box, text included, when the FIGHT list opens).
            let dy = player_box_y - PLAYER_BOX.1 + player_future_y;
            // Nickname slot starts at 142 with the gender symbol appended to
            // the same run, both on the ink row at y 76.
            draw_text_small(fb, 142 + player_dx, 76 + dy, self.player.display_name(), ink, ink_shadow);
            if let Some(code) = gender_symbol(self.healthbox_mon(true)) {
                let w = firered_data::SmallFont::text_width(self.player.display_name());
                draw_glyph_small(
                    fb,
                    142 + player_dx + w,
                    76 + dy,
                    code,
                    player_box_mix(gender_ink(code)),
                    ink_shadow,
                );
            }
            // Same level field as the enemy (art 72..96 -> screen 198..222).
            // A gain's own beats carry the level the bar belongs to — the ROM
            // redraws the level with the bar's reset
            // (`Task_UpdateLvlInHealthbox` → `UpdateHealthboxAttribute`).
            let level_shown = self.exp_bar.as_ref().map(|b| b.level()).unwrap_or(self.player.level);
            let mut num_buf = [0u8; 8];
            let lv_len = {
                let mut c = std::io::Cursor::new(&mut num_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{level_shown}"));
                c.position() as usize
            };
            let lv = std::str::from_utf8(&num_buf[..lv_len]).unwrap_or("");
            let lv_x = 198 + 5 * (3 - lv.len() as i32);
            draw_glyph_small(fb, lv_x + player_dx, 76 + dy, CHAR_LV_2, ink, ink_shadow);
            draw_text_small(fb, lv_x + 8 + player_dx, 76 + dy, lv, ink, ink_shadow);
            let player_status=self.healthbox_status(true);
            if !player_status.is_none() {
                // UpdateStatusIconInHealthbox copies three tiles starting at 0x1A
                // in the player's single-battle OBJ (column 2, row 3).
                draw_status_badge_faded(fb,
                    PLAYER_BOX.0 + player_dx + player_hit_x + player_dash_x + 16,
                    player_box_y + player_hit_y + player_future_y + 24,
                    &player_status, player_box_mix);
            }
            // While a gain's bar is up the box's numbers are the pass's own
            // (`ExpPass::hp`) — the ROM's record only catches up on the
            // landing, and the port's strike holds (M583's `hp_show`) belong
            // to a different window.
            let player_shown = if let Some(bar) = &self.exp_bar {
                bar.hp().0
            } else {
                self.hp_anim
                    .filter(|(e, _, _)| !*e)
                    .map(|(_, s, _)| s as u16)
                    .or(self.hp_show[0])
                    .unwrap_or(self.player.hp)
            };
            // Bar strip: the ROM frame puts its top at y 89; the "HP" label
            // sits 16 px to the left.
            // The level-up's flash covers the whole healthbox palette, so
            // the HP bar's frame moves with it too.
            let flash = self.level_flash.map(|f| f.coeff());
            let player_max_shown = self
                .exp_bar
                .as_ref()
                .map(|b| b.max_hp())
                .unwrap_or(self.player.max_hp);
            draw_hp_bar_with_pixels(
                fb,
                174 + player_dx,
                89 + dy,
                48,
                player_shown,
                player_max_shown,
                self.native_bar_pixels(false),
                flash,
                player_box_mix,
            );
            blit_element_faded(fb, "hp_bar_hp_text", 158 + player_dx, 89 + dy, flash, player_box_mix);
            // HP numbers strip (player-only). `UpdateHpTextInHealthbox` prints
            // the current HP as a three-char right-aligned field with the "/"
            // appended (window x 4) and the max HP as its own three-char field
            // (window x 0), then pastes them at different tile offsets — so the
            // two sit 20 px apart rather than being one string: the ROM frame
            // puts the fields at x 186 and 206, ink rows 97..104.
            let mut hp_buf = [0u8; 8];
            let cur_len = {
                let mut c = std::io::Cursor::new(&mut hp_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{:>3}/", player_shown));
                c.position() as usize
            };
            draw_text_small(
                fb,
                186 + player_dx,
                94 + dy,
                std::str::from_utf8(&hp_buf[..cur_len]).unwrap_or(""),
                ink,
                ink_shadow,
            );
            let max_len = {
                let mut c = std::io::Cursor::new(&mut hp_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{:>3}", player_max_shown));
                c.position() as usize
            };
            draw_text_small(
                fb,
                206 + player_dx,
                94 + dy,
                std::str::from_utf8(&hp_buf[..max_len]).unwrap_or(""),
                ink,
                ink_shadow,
            );
            // EXP bar: art rows 32..40 -> screen y 104, x 158..222 (64 px).
            // While a gain is playing out the strip is the animation's own
            // value (`battleBars[]`, `MoveBattleBarGraphically`); otherwise it
            // is the record's own fill of the level it is in
            // (`UpdateHealthboxAttribute`'s HEALTHBOX_EXP_BAR block,
            // battle_interface.c:1801-1812). Both go through the ROM's integer
            // arithmetic (`CalcBarFilledPixels`), and both blank the strip at
            // MAX_LEVEL.
            let filled = match &self.exp_bar {
                Some(bar) => bar.filled_pixels(),
                None => {
                    let growth = self.growth.clone();
                    exp_bar_rest_pixels(
                        &growth,
                        &self.player.species,
                        self.player.level,
                        self.player.exp,
                    )
                }
            };
            draw_exp_bar(
                fb,
                158 + player_dx,
                105 + dy,
                EXP_BAR_PIXELS,
                filled,
                flash,
                player_box_mix,
            );
        }
        }

        // The thrown ball itself (SpriteCB_ThrowBall_* positions).
        if let Some(ba) = &self.ball_anim {
            let f = ba.frame();
            if let Some((bx, by)) = f.ball {
                blit_rgba_faded(fb,firered_data::battle_balls::frame(ba.kind.art_name(),usize::from(f.open)),16,16,bx-8,by-8,obj_mix);
            }
        } else if let Some((kind, frame)) = self.old_man_caught_ball.or(self.pokedude_caught_ball) {
            if let Some((x, y)) = frame.ball {
                blit_rgba_faded(fb,firered_data::battle_balls::frame(kind.art_name(),usize::from(frame.open)),16,16,x-8,y-8,obj_mix);
            }
        }

        }

        // Message box (bottom): BG0's frame graphic (textbox.png + .bin), the
        // drop shadow and border rows come straight from the ROM art. From
        // SEND_OUT_BOX_CLEAR the ROM has already erased that window and the
        // frames carry the *field's* standard window instead (M927) — and it is
        // not faded: the field window's palette is the same one the dark stage
        // leaves alone. That window is where the first battle's voiceover puts
        // its line, one character per `per_char` frames from the frame the
        // graphic shows up on (`VOICEOVER_LINES`).
        //
        // The first battle's Oak page wears the same window (M1014): the page's
        // own graphic appears on `BtlCtrl_DrawVoiceoverMessageFrame`'s frame
        // (`OAK_PAGE_SWAP`) and its text types at the (16,121) pen, one line
        // every `OAK_PAGE_LINE_ADVANCE` px — `FONT_MALE`'s 14-px cell plus the
        // window's `lineSpacing = 1`, which is one pixel tighter than the
        // battle box's own 16.
        let oak_win: Option<(Vec<String>, usize)> = self
            .oak_page
            .as_ref()
            .filter(|p| p.swapped())
            .map(|p| (p.lines.to_vec(), p.revealed(self.per_char())));
        if box_cleared || oak_win.is_some() {
            let mut native_layer=self.pokedude.as_ref().map(|_|FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0)));
            {let fb=native_layer.as_mut().unwrap_or(&mut *fb);
            crate::game::draw_field_message_frame(fb, false);
            // …with the window's own white field: `DrawDialogueFrame` sits over
            // `sStandardTextBox_WindowTemplates[0]`, whose buffer the field's
            // dialogue fills with its base colour (new_menu_helpers.c:422-437's
            // WHITE), and the ROM's own cleared frame reads (255,255,255) across
            // the 208x32 interior.
            for y in 120..152u32 {
                for x in 16..224u32 {
                    fb.set_pixel(x, y, Rgba::rgb(255, 255, 255));
                }
            }
            let voiceover = match &oak_win {
                Some((lines, revealed)) => Some((lines.clone(), *revealed)),
                None if self.has_first_battle_tutorial() => {
                    let per = self.per_char();
                    let budget = self
                        .sendout_t
                        .map(|t| crate::battle::voiceover_revealed(t, per))
                        .unwrap_or(0);
                    Some((VOICEOVER_LINES.iter().map(|s| (*s).to_string()).collect(), budget))
                }
                None => None,
            };
            if let Some((lines, mut budget)) = voiceover {
                // The window's own printer: the field palette's
                // DARK_GRAY/LIGHT_GRAY pair, which the ROM's "O" pixels read as
                // (99,99,99)/(214,214,206) (`sTextOnWindowsInfo_Normal`
                // [B_WIN_OAK_OLD_MAN]: x 0, y 1, fgColor 2, shadowColor 3,
                // src/battle_message.c:2688-2697).
                let ink_c = firered_data::text_codes::text_color_rgb(
                    firered_data::text_codes::color::DARK_GRAY,
                );
                let shadow_c = firered_data::text_codes::text_color_rgb(
                    firered_data::text_codes::color::LIGHT_GRAY,
                );
                for (i, line) in lines.iter().enumerate().take(2) {
                    let chars = line.chars().count();
                    let shown: String = if budget >= chars {
                        line.clone()
                    } else {
                        line.chars().take(budget).collect()
                    };
                    draw_text_shadow_ls(
                        fb,
                        crate::battle::OAK_PAGE_PEN.0,
                        crate::battle::OAK_PAGE_PEN.1
                            + i as i32 * crate::battle::OAK_PAGE_LINE_ADVANCE,
                        &shown,
                        Rgba::new(ink_c[0], ink_c[1], ink_c[2], 255),
                        Rgba::new(shadow_c[0], shadow_c[1], shadow_c[2], 255),
                        0,
                    );
                    budget = budget.saturating_sub(chars);
                }
            }
            }
            if let (Some(layer),Some(owner))=(native_layer,self.pokedude.as_ref()) {
                for y in 112..160u32 {for x in 0..240u32 {if let Some(c)=layer.get_pixel(x,y).filter(|c|c.a!=0) {fb.set_pixel(x,y,owner.mix_voice_window(c));}}}
            }
        } else {
            #[cfg(target_os = "none")]
            {
                let frame = firered_data::battle_bg::textbox_frame_packed();
                if fb.width == SCREEN_W as u32 && fb.height >= SCREEN_H as u32 {
                    if let Some((src4, pal64)) = frame.mode_4bpp_raw() {
                        let lut: [[u8; 4]; 16] = core::array::from_fn(|idx| {
                            let p = idx * 4;
                            if pal64[p + 3] == 0 {
                                [0, 0, 0, 0]
                            } else {
                                let c = bg_mix(Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255));
                                [c.r, c.g, c.b, 255]
                            }
                        });
                        for py in 112..SCREEN_H as usize {
                            let row_px = py * SCREEN_W as usize;
                            let dst_row = row_px * 4;
                            for px in 0..SCREEN_W as usize {
                                let idx = row_px + px;
                                let b = src4[idx >> 1];
                                let ci = if (idx & 1) == 0 { b >> 4 } else { b & 0xF } as usize;
                                let c = lut[ci];
                                if c[3] != 0 {
                                    let d = dst_row + px * 4;
                                    fb.data[d..d + 4].copy_from_slice(&c);
                                }
                            }
                        }
                    } else {
                        for py in 112..SCREEN_H as usize {
                            let row_px = py * SCREEN_W as usize;
                            let dst_row = row_px * 4;
                            for px in 0..SCREEN_W as usize {
                                let c_px = frame.rgba_at(row_px + px);
                                if c_px[3] != 0 {
                                    let c = bg_mix(Rgba::new(c_px[0], c_px[1], c_px[2], 255));
                                    let d = dst_row + px * 4;
                                    fb.data[d..d + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                                }
                            }
                        }
                    }
                } else {
                    for py in 112..SCREEN_H as usize {
                        for px in 0..SCREEN_W as usize {
                            let c_px = frame.rgba_at(py * SCREEN_W as usize + px);
                            if c_px[3] == 0 {
                                continue;
                            }
                            fb.set_pixel(
                                px as u32,
                                py as u32,
                                bg_mix(Rgba::new(c_px[0], c_px[1], c_px[2], 255)),
                            );
                        }
                    }
                }
            }
            #[cfg(not(target_os = "none"))]
            {
                let frame = firered_data::battle_bg::textbox_frame();
                // (the box is BG0's graphic: the fade's BG half covers it)
                if fb.width >= SCREEN_W as u32 && fb.height >= SCREEN_H as u32 {
                    let stride = fb.width as usize * 4;
                    for py in 112..SCREEN_H as usize {
                        let src_row = &frame[py * SCREEN_W as usize * 4..(py + 1) * SCREEN_W as usize * 4];
                        let dst_row = &mut fb.data[py * stride..py * stride + SCREEN_W as usize * 4];
                        for (src, dst) in src_row.chunks_exact(4).zip(dst_row.chunks_exact_mut(4)) {
                            if src[3] == 0 {
                                continue;
                            }
                            let c = bg_mix(Rgba::new(src[0], src[1], src[2], 255));
                            dst.copy_from_slice(&[c.r, c.g, c.b, c.a]);
                        }
                    }
                } else {
                    for py in 0..SCREEN_H as usize {
                        for px in 0..SCREEN_W as usize {
                            let i = (py * SCREEN_W as usize + px) * 4;
                            if frame[i + 3] == 0 {
                                continue;
                            }
                            fb.set_pixel(
                                px as u32,
                                py as u32,
                                bg_mix(Rgba::new(frame[i], frame[i + 1], frame[i + 2], 255)),
                            );
                        }
                    }
                }
            }
        }
        // The message window prints with FONT_NORMAL (sBattleTextColors
        // [B_WIN_MSG].fontId) at window + (2, 2) = (10, 122), two 16-px lines
        // 16 px apart (lineSpacing 2 + the font's own cell).
        let mut budget = if self.native_text.is_none() && self.message_up() && !box_hidden && self.move_selection_page.is_none() {
            self.typed_revealed()
        } else {
            0
        };
        let underlay=self.pokedude.as_ref().filter(|p|p.voice.as_ref().is_some_and(|v|v.command==crate::teachy_battle::Command::ChooseAction));
        let message=underlay.map_or(&self.message,|p|&p.last_message);
        if underlay.is_some() && !box_hidden {budget=usize::MAX;}
        for (i, line) in message.iter().take(2).enumerate() {
            if budget == 0 {
                break;
            }
            let chars = line.chars().count();
            let shown: &str = if budget >= chars {
                line.as_str()
            } else {
                let end = line.char_indices().nth(budget).map_or(line.len(), |(idx, _)| idx);
                &line[..end]
            };
            draw_text_shadow_ls(
                fb,
                10,
                122 + i as i32 * 16,
                shown,
                bg_mix(msg_ink),
                bg_mix(msg_shadow),
                0,
            );
            budget = budget.saturating_sub(chars);
        }
        // The waiting cursor: while the printer sits on a press-wait the ROM
        // redraws a 9x5 red triangle at the cursor position every frame,
        // stepping it through sDownArrowYCoords (text.c TextPrinterDrawDownArrow)
        // — four nine-frame phases, 0/-1/0/+1 px (measured off the intro,
        // docs/regression-m419). The tile's arrow art starts three rows into
        // its cell, one pixel right of the line's last glyph.
        // An empty box has no cursor: the ROM's own registration frames carry
        // the "…data was added to the POKéDEX." line already paged away (M861).
        // Neither does the window the send-out's tail swaps in: that box is the
        // voiceover's own and the port's line is not on screen there, so its
        // cursor must not be either (the ROM's own arrow for that window is the
        // plain art, not the battle box's dark one — `useAlternateDownArrow =
        // FALSE`, src/battle_message.c:2768-2771, src/text.c:492-501).
        if !self.escape_keeps_action_menu() && self.native_text.is_none() && self.message_waits_for_a() && !self.message.is_empty() && !box_hidden && self.move_selection_page.is_none() {
            let line_idx = self.message.len().saturating_sub(1).min(1);
            let line = self.message.get(line_idx).cloned().unwrap_or_default();
            let mut pen_x = 10;
            for ch in line.chars() {
                if let Some(code) = LatinFont::code_char(ch) {
                    pen_x += LatinFont::width(code) as i32;
                } else {
                    pen_x += 8;
                }
            }
            let top = 122 + line_idx as i32 * 16 + 3 + self.arrow_dy();
            // The art (graphics/fonts/down_arrows.png cell 0): a 9x5 triangle,
            // one pixel narrower each row, with a one-pixel shadow outline
            // down its left flank, two pixels on the right and the bottom row
            // under the tip.
            let mut put = |dx: i32, dy: i32, ink: bool| {
                let px = pen_x + dx;
                let py = top + dy;
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    // The outline rides the window frame's own colour, not
                    // the text shadow's (measured: (41,49,49)).
                    let c = if ink {
                        Rgba::new(255, 0, 0, 255)
                    } else {
                        Rgba::new(41, 49, 49, 255)
                    };
                    fb.set_pixel(px as u32, py as u32, c);
                }
            };
            for r in 0..6i32 {
                if r <= 4 {
                    for dx in r..=(8 - r) {
                        put(dx, r, true);
                    }
                }
                if r >= 1 {
                    put(r - 1, r, false);
                }
                put(9 - r, r, false);
                if r >= 1 {
                    // The top row's outline is a single pixel; the rows below
                    // carry two (graphics/fonts/down_arrows.png cell 0).
                    put(10 - r, r, false);
                }
            }
        }

        if !box_hidden {if let Some(text)=&self.native_text {text.draw(fb,&bg_mix);}}
        self.draw_oak_run_warning(fb);
        if let Some(flute) = &self.flute_script {
            flute.draw(fb);
        } else if let Some(page) = &self.move_selection_page {
            page.printer.draw_message(fb);
        }

        // `drawlvlupbox`'s stat box rides in front of the message box: it is
        // BG1 (priority 0) against the message window's BG0 (priority 1), and
        // the ROM raises BG1 the moment the box opens (`Cmd_drawlvlupbox`
        // state 3).
        if let Some(up_box) = self.level_box {
            draw_level_up_box(fb, up_box);
        }

        // Action menu: FIGHT / BAG / POKéMON / RUN as the ROM's 2x2 menu
        // window, which sits over the message box's right end. Geometry and
        // colours measured from the ROM frame (docs/regression-m381/
        // visual_oracle/rom_battle_oaks_lab_rival.png): the window's outer box
        // is (118, 112) 120x47 with a 2-px dark border and a 1-px lavender
        // inner line around a white field; the two label columns sit at x 131
        // and 193, the two rows' ink at y 124..133 and 141..149.
        let voice_action_underlay=pokedude_voice.is_some_and(|v|matches!(v.command,crate::teachy_battle::Command::ChooseMove|crate::teachy_battle::Command::OpenBag|crate::teachy_battle::Command::ChoosePokemon));
        if (((matches!(self.phase, BattlePhase::Menu) || self.single_party_leaving_action_menu() || self.escape_keeps_action_menu()) && pokedude_voice.is_none()) || voice_action_underlay) && self.move_selection_page.is_none() {
            let faded = cfg!(not(target_os = "none")) && (self.single_party_out_fade().is_some()
                || self.pokedude.as_ref().is_some_and(|p|p.voice.is_some()||p.exit_normal.is_some()||p.exit_fast.is_some()));
            let mut menu_layer=faded.then(||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0)));
            {let fb=menu_layer.as_mut().unwrap_or(&mut *fb);
            // The Safari Zone's menu rides the ROM's *same* window — the
            // controller swaps only the string, `gText_SafariZoneMenu`'s
            // "BALL{CLEAR_TO 56}BAIT\nROCK{CLEAR_TO 56}RUN" against
            // `gText_BattleMenu`'s FIGHT/BAG/POKéMON/RUN
            // (battle_controller_safari.c:442 vs battle_controller_player.c:
            // 2418, both `B_WIN_ACTION_MENU`, battle_bg.c:161).
            let labels: [&str; 4] = if self.safari {
                ["BALL", "BAIT", "ROCK", "RUN"]
            } else {
                ["FIGHT", "BAG", "POKéMON", "RUN"]
            };
            draw_battle_actions(fb, self.cursor, &labels, self.safari);
            }
            if let Some(menu_layer)=menu_layer {for y in 112..160u32 {for x in 118..240u32 {if let Some(c)=menu_layer.get_pixel(x,y).filter(|c|c.a!=0) {fb.set_pixel(x,y,bg_mix(c));}}}}
        }

        // Move-select list: FIGHT opens the ROM's two windows over the message
        // box — the move list on the left and the PP/TYPE window on the right
        // (shared with the double battle's FIGHT; docs/regression-m400/m403).
        if matches!(self.phase, BattlePhase::MoveSelect) && self.move_selection_page.is_none() && pokedude_voice.is_none() {
            let mut layer=self.pokedude.as_ref().filter(|p|p.exit_normal.is_some()||p.exit_fast.is_some()).map(|_|FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0)));
            let display_moves = (!self.studio_moves.is_empty()).then(|| self.player.moves.iter().map(|(name, pp)| (self.move_label(name).to_string(), *pp)).collect::<Vec<_>>());
            // Read the active battler each frame: switching, Transform and
            // PP Ups change these values independently of the opening party.
            let move_info = self.active_move_info();
            crate::battle::draw_move_list(
                layer.as_mut().unwrap_or(&mut *fb),
                display_moves.as_deref().unwrap_or(&self.player.moves),
                &move_info,
                self.move_cursor,
            );            if let Some(layer)=layer {for y in 112..160u32 {for x in 0..240u32 {if let Some(c)=layer.get_pixel(x,y).filter(|c|c.a!=0){fb.set_pixel(x,y,bg_mix(c));}}}}

        }



        // The intro's dark stage, OBJ half (docs/regression-m420/m925): the
        // sprites drawn since the BG pass are the pixels that differ from that
        // pass's copy of the rows, and they take the OBJ step — one frame
        // behind the BG's, the same order the registration screen's fade
        // documents at the top of `draw`. Anything below `SEND_OUT_DARK_ROWS`
        // (the message window, which the ROM leaves out of the fade) is not
        // touched, and with no fade active there is no copy to compare against.
        if let Some(bg) = backdrop_rows.as_ref() {
            let keep = dark_obj_keep;
            if keep < 8 {
                for y in 0..SEND_OUT_DARK_ROWS {
                    for x in 0..SCREEN_W as u32 {
                        let o = ((y * SCREEN_W as u32 + x) * 4) as usize;
                        if fb.data[o..o + 4] == bg[o..o + 4] {
                            continue; // a BG pixel: already stepped
                        }
                        fb.data[o] = darken_pixel(fb.data[o], keep);
                        fb.data[o + 1] = darken_pixel(fb.data[o + 1], keep);
                        fb.data[o + 2] = darken_pixel(fb.data[o + 2], keep);
                    }
                }
            }
        }

        // `Cmd_displaydexinfo` case 3/4's rebuilt screen (M861): the ROM's
        // `InitBattleBgsVideo` + `LoadBattleTextboxAndBackground` put the
        // *background* back and `CreateMonPicSprite_HandleDeoxys(species, …,
        // TRUE, 120, 64, …)` adds the caught mon's own picture — the
        // healthboxes and the player's sprite are not back yet, and the ROM's
        // frames after the black show exactly that screen. The picture window
        // is the top 112 pixels; the textbox below keeps what the box draw put
        // there (the empty box the script is still sitting on).
        if self.caught_backdrop || self.dex_info.as_ref().is_some_and(|i| i.rebuilt()) {
            #[cfg(target_os = "none")]
            if let Some((_, w, h, packed)) = terrain.packed_image() {
                let margin = w.saturating_sub(SCREEN_W as usize) / 2;
                let vmargin = h.saturating_sub(SCREEN_H as usize) / 2;
                let sky_row = 32usize;
                for y in 0..112usize {
                    for x in 0..SCREEN_W as usize {
                        let src_y = if y < sky_row { y } else { sky_row + (y - sky_row) % 8 };
                        let c_px = packed.rgba_at((vmargin + src_y) * w + margin + x);
                        fb.set_pixel(
                            x as u32,
                            y as u32,
                            bg_mix(Rgba::new(c_px[0], c_px[1], c_px[2], 255)),
                        );
                    }
                }
            }
            #[cfg(not(target_os = "none"))]
            if let Some(img) = terrain.image() {
                let w = img.width as usize;
                let margin = img.margin();
                let vmargin = img.vmargin();
                let sky_row = 32usize; // the first sky row under the band
                for y in 0..112usize {
                    for x in 0..SCREEN_W as usize {
                        let src_y = if y < sky_row { y } else { sky_row + (y - sky_row) % 8 };
                        let i = ((vmargin + src_y) * w + margin + x) * 4;
                        fb.set_pixel(
                            x as u32,
                            y as u32,
                            bg_mix(Rgba::new(
                                img.pixels[i],
                                img.pixels[i + 1],
                                img.pixels[i + 2],
                                255,
                            )),
                        );
                    }
                }
            }
            let mon_visible = self.dex_info.as_ref().and_then(|info| info.gate.as_ref())
                .is_none_or(|gate| gate.mon_visible());
            if let Some(caught) = self.caught.as_ref().filter(|_| mon_visible) {
                let packed_caught = if cfg!(target_os = "none") && !caught.shiny {
                    icons.front_packed(&caught.species, caught.personality)
                } else {
                    None
                };
                if let Some(pf) = packed_caught {
                    pf.for_each_rgba(|idx, px| {
                        if px[3] != 0 {
                            fb.set_pixel(
                                (88 + (idx % 64)) as u32,
                                (32 + (idx / 64)) as u32,
                                obj_mix(Rgba::new(px[0], px[1], px[2], 255)),
                            );
                        }
                    });
                } else if let Some(front) = icons.front_for(&caught.species, caught.personality) {
                    let shiny = if caught.shiny {firered_data::battle_bg::tint_shiny(&caught.species,&front)} else {None};
                    let front = shiny.as_deref().unwrap_or(&front);
                    // `CreateMonPicSprite_HandleDeoxys(…, 120, 64, …)`: the
                    // sprite's *centre* is (120, 64), so the 64x64 picture
                    // starts 32 up and left of it.
                    for y in 0..64 {
                        for x in 0..64 {
                            let i = (y * 64 + x) * 4;
                            let px = &front[i..i + 4];
                            if px[3] != 0 {
                                fb.set_pixel(
                                    (88 + x) as u32,
                                    (32 + y) as u32,
                                    obj_mix(Rgba::new(px[0], px[1], px[2], 255)),
                                );
                            }
                        }
                    }
                }
            }
        }
        // The nickname choice is BG0 over the rebuilt backdrop; draw it last.
        let nickname_cursor = match self.phase {
            BattlePhase::NicknameAsk { cursor } if self.nickname_prompt_ready => Some(cursor),
            BattlePhase::CaughtNaming if self.caught_naming_enter_fade.is_some() => Some(0),
            _ => None,
        };
        if let Some(cursor) = nickname_cursor.or_else(|| self.single_faint_decision_cursor()) {
            // The YES/NO window is not removed in trygivecaughtmonnick case 2.
            draw_battle_yes_no_choice(fb,cursor,bg_mix);
        }
        if let Some(voice)=pokedude_voice {
            let mut layer=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));voice.draw(&mut layer);
            let owner=self.pokedude.as_ref().expect("voice owner");
            for y in 112..160u32 {for x in 0..240u32 {if let Some(c)=layer.get_pixel(x,y).filter(|c|c.a!=0){fb.set_pixel(x,y,owner.mix_voice_window(c));}}}
        }
    }

    pub(crate) fn static_mode3_frame_key(&self) -> Option<u64> {
        let tray_active = self.party_tray.as_ref().is_some_and(|t| !t.finished());
        let foe_sendout_active = self.foe_sendout_t.is_some_and(|t| t < 60);
        let sendout_limit = if matches!(self.phase, BattlePhase::Intro)
            && self.has_first_battle_tutorial()
        {
            350
        } else {
            SEND_OUT_LEN
        };
        let sendout_active = self.sendout_t.is_some_and(|t| t < sendout_limit);
        let phase_id: u64 = match self.phase {
            BattlePhase::Menu => 1,
            BattlePhase::MoveSelect => 2,
            BattlePhase::Intro
                if self.frame >= 120
                    && !foe_sendout_active
                    && self
                        .party_tray
                        .as_ref()
                        .is_none_or(|t| t.finished() || (t.t >= 96 && t.hide_at == [None, None]))
                    && self.box_entry.is_none_or(|t| t >= 23)
                    && self.foe_box_entry.is_none_or(|t| t >= 23) =>
            {
                3
            }
            BattlePhase::Resolving { .. }
                if !foe_sendout_active
                    && !tray_active
                    && self.exp_bar.is_none()
                    && self.level_flash.is_none()
                    && self.win_slide.is_none_or(|t| t >= 48)
                    && self.box_entry.is_none_or(|t| t >= 23)
                    && self.foe_box_entry.is_none_or(|t| t >= 23) =>
            {
                4
            }
            _ => return None,
        };
        if sendout_active
            || self.native_sendout_rendering()
            || self
                .native_sendout
                .as_ref()
                .is_some_and(|n| n.stage != super::battle_bridge::Stage::Done && n.opening.is_some())
            || self.single_party.is_some()
            || self.single_party_out_fade().is_some()
            || self.caught_naming_enter_fade.is_some()
            || self.picture_animation().is_some()
            || self.learn_page.is_some()
            || self.move_anim.is_some()
            || (phase_id <= 2 && tray_active)
            || self.ball_anim.is_some()
            || self.hp_anim.is_some()
            || self.hp_native.is_some()
            || self.pokedude.is_some()
            || self.dex_info.is_some()
            || self.move_selection_page.is_some()
            || self.flute_script.is_some()
            || self.single_faint.is_some()
            || self.safari_selection.is_some()
            || self.single_party_leaving_action_menu()
            || self.escape_keeps_action_menu()
            || self.debug_dash_offsets() != (0, 0)
            || self.debug_hit_offsets() != (0, 0, 0, 0)
            || self.debug_mon_sprite_offsets() != (0, 0, 0, 0)
            || self.debug_mon_sprite_rotation() != (None, None)
        {
            return None;
        }
        let bob_mon = (self.bounce_off(true) + 4) as u8;
        let bob_box = (self.bounce_off(false) + 4) as u8;
        let revealed = self.typed_revealed().min(255) as u8;
        let arrow_bits = if self.message_waits_for_a() {
            (self.arrow_dy() + 4) as u8
        } else {
            0
        };
        let oak_hash = self.oak_page.as_ref().map_or(0u64, |p| {
            ((u64::from(p.swapped()) + 1) << 16)
                | (u64::from(p.keep() & 0xF) << 8)
                | (p.revealed(self.per_char()).min(255) as u64)
                ^ (p.lines[0].len() as u64).wrapping_mul(0x9E37_79B9)
        });
        let native_txt_epoch = self.native_text.as_ref().map_or(0, |t| t.visible_epoch());
        let mut msg_hash = 0xcbf2_9ce4_8422_2325u64;
        for line in &self.message {
            for &b in line.as_bytes() {
                msg_hash = (msg_hash ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
            }
            msg_hash = (msg_hash ^ 0xFF).wrapping_mul(0x1000_0000_01b3);
        }
        let hp_hash = ((u64::from(self.player_hp_shown()) << 32)
            | (u64::from(self.displayed_enemy().hp) << 16)
            | (u64::from(self.player.level) << 8)
            | u64::from(self.displayed_enemy().level))
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Some(
            (0xB100_0000_0000_0000
                | (phase_id << 48)
                | (((self.cursor as u64) & 0xF) << 40)
                | (((self.move_cursor as u64) & 0xF) << 36)
                | (u64::from(self.level_box.is_some()) << 32)
                | (u64::from(arrow_bits) << 24)
                | (u64::from(revealed) << 16)
                | (u64::from(bob_mon) << 8)
                | u64::from(bob_box))
                ^ msg_hash.rotate_left(13)
                ^ hp_hash
                ^ oak_hash.rotate_left(29)
                ^ native_txt_epoch.wrapping_mul(0x94d0_49bb_1331_11eb)
                ^ ((self.script_pos as u64).wrapping_mul(0x517c_c1b7_2722_0a95)),
        )
    }
}
