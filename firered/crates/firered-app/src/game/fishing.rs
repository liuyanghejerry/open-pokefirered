use super::*;

impl FireRedGame {
    /// The exploration shell shares the overworld while keeping its own menu.
    pub fn current_map_name(&self) -> &str {
        self.map.name()
    }

    pub(crate) fn review_pose(&self) -> ((i32, i32), Direction) {
        (self.actor.tile(), self.actor.facing())
    }

    pub(crate) fn enter_review_map(&mut self, name: &str, x: i32, y: i32, facing: Direction) {
        let expected=self.map_entry_epoch.wrapping_add(1);
        self.enter_map(name, x, y);
        if self.map_entry_epoch==expected {self.actor.place(x, y, facing);}
    }

    pub(crate) fn exploration_menu_available(&self) -> bool {
        !self.actor.is_moving() && self.dialogue.is_none()
            && self.shop.is_none() && self.poke_heal.is_none()
            && self.pc_menu.is_none() && self.menu.is_none()
            && self.warp_anim.is_none()
            && self.script_run.is_none() && !self.field_controls_locked()
            && self.movements.is_empty() && self.battle.is_none()
    }

    /// The tile the PC sits on: the one the player faces
    /// (`PcTurnOnUpdateMetatileId`'s switch, src/field_specials.c:243-281) —
    /// north is `(0, -1)`, west `(-1, -1)`, east `(+1, -1)`, and the ROM's
    /// switch has no south case, so that direction leaves the tile as it is.
    pub(super) fn pc_screen_tile(&self) -> (i32, i32) {
        let (x, y) = self.actor.tile();
        match self.actor.facing() {
            Direction::Up => (x, y - 1),
            Direction::Left => (x - 1, y - 1),
            Direction::Right => (x + 1, y - 1),
            Direction::Down => (x, y),
        }
    }

    /// `METATILE_*_PC{On,Off}`: `gSpecialVar_0x8004` 0 is the generic machine,
    /// 1/2 the player's own.
    pub(super) fn pc_metatile(&self, on: bool) -> u16 {
        match (self.vars.get("VAR_0x8004"), on) {
            (0, false) => 0x062,
            (0, true) => 0x063,
            (_, false) => 0x28F,
            (_, true) => 0x28A,
        }
    }

    /// `MapGridSetMetatileIdAt(…, id | MAPGRID_COLLISION_MASK)`: the screen's
    /// tile keeps its elevation and is solid either way.
    pub(super) fn write_pc_screen(&mut self, on: bool) {
        let (x, y) = self.pc_screen_tile();
        let old = self.map.block_at(x, y);
        let id = self.pc_metatile(on);
        self.map.set_block(x, y, (id & 0x3FF) | (old & 0xF000) | 0xC00);
    }

    /// `special AnimatePcTurnOn` (src/field_specials.c:212-222).
    pub(super) fn start_pc_turn_on(&mut self) {
        if self.pc_anim.is_none() {
            self.pc_anim = Some((0, 0));
        }
    }

    /// `special AnimatePcTurnOff` (:281-330): a single write, no task.
    pub(super) fn animate_pc_turn_off(&mut self) {
        self.write_pc_screen(false);
    }

    /// One frame of `Task_AnimatePcTurnOn` (:225-240): every six frames the
    /// screen flips — state 0 lights it, 1 darkens it, … and state 4 leaves it
    /// lit before the task destroys itself.
    pub(super) fn tick_pc_anim(&mut self) {
        let Some((mut state, mut timer)) = self.pc_anim.take() else {
            return;
        };
        if timer == 6 {
            self.write_pc_screen(state & 1 == 0);
            timer = 0;
            state += 1;
            if state == 5 {
                return; // `DestroyTask`
            }
        }
        self.pc_anim = Some((state, timer + 1));
    }

    /// One row of `Task_ShowBerryCrushRankings` (src/berry_crush.c:3138-3174):
    /// the record's high byte is the press count (`pressingSpeeds >> 8`,
    /// right-aligned in three digits), its low byte a timing bitmask whose set
    /// bits add up through `sPressingSpeedConversionTable` (:635-643) in
    /// hundred-millionths of a second — divided down and printed with a leading
    /// zero in hundredths, then the "Times/sec." tail.
    pub(super) fn berry_speed_row(speed: u16) -> String {
        const TABLE: [u32; 8] = [
            50_000_000, 25_000_000, 12_500_000, 6_250_000, 3_125_000, 1_562_500, 781_250, 390_625,
        ];
        let mut score = 0u32;
        for (j, unit) in TABLE.iter().enumerate() {
            if (speed as u32 >> (7 - j)) & 1 == 1 {
                score += unit;
            }
        }
        format!("{:>3}.{:02} Times/sec.", speed >> 8, score / 1_000_000)
    }

    /// `Task_ShowBerryCrushRankings`'s window (`sWindowTemplate_BerryCrushRankings`,
    /// src/berry_crush.c:545-554): bg 0, tilemap (3, 4), 24x13 tiles — the two
    /// centred headings and the four records, the value right-aligned to the
    /// window's 192px edge. The port draws both fonts with its own normal font
    /// (`FONT_NORMAL_COPY_2` is a spacing variant of the same glyphs).
    pub(super) fn draw_berry_rankings(&self, fb: &mut FrameBuffer) {
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        let (wx, wy) = (3 * 8, 4 * 8);
        let (ww, wh) = (24 * 8, 13 * 8);
        crate::battle::draw_panel(fb, wx, wy, ww, wh, panel, border);
        let centered = |fb: &mut FrameBuffer, text: &str, y: i32| {
            let w: i32 = firered_data::font::LatinFont::expand_codes(text)
                .iter()
                .map(|c| firered_data::font::LatinFont::width(*c) as i32)
                .sum();
            crate::battle::draw_text_shadow_ls(fb, wx + 96 - w / 2, wy + y, text, ink, ink, 0);
        };
        centered(fb, "BERRY CRUSH", 2);
        centered(fb, "Pressing-Speed Rankings", 18);
        for i in 0..4usize {
            let y = wy + 42 + i as i32 * 14;
            let label = format!("{} PLAYERS", i + 2);
            crate::battle::draw_text_shadow_ls(fb, wx + 4, y, &label, ink, ink, 0);
            let row = Self::berry_speed_row(self.berry_speeds[i]);
            let w: i32 = firered_data::font::LatinFont::expand_codes(&row)
                .iter()
                .map(|c| firered_data::font::LatinFont::width(*c) as i32)
                .sum();
            crate::battle::draw_text_shadow_ls(fb, wx + ww - w, y, &row, ink, ink, 0);
        }
    }

    /// `FadeScreen` (src/field_weather.c:691-757): the mode picks the direction
    /// and the colour, the step starts at the near end (0 when fading in, 16
    /// when fading out), and `delay` is `fadescreenspeed`'s frames-per-step
    /// bonus. An unknown mode is the ROM's own no-op.
    pub(super) fn start_screen_fade(&mut self, mode: &str, delay: u8) {
        let (code, fade_out, white) = match mode {
            "FADE_FROM_BLACK" => (0u8, false, false),
            "FADE_TO_BLACK" => (1, true, false),
            "FADE_FROM_WHITE" => (2, false, true),
            "FADE_TO_WHITE" => (3, true, true),
            // A bare mode (`fadeout`, or a numeric the extractor could not
            // name): `FadeScreen`'s own default arm does nothing, but the port's
            // `fadeout` spelling has always meant "to black".
            _ => (1, true, false),
        };
        self.fade_color = if white { (1.0, 1.0, 1.0) } else { (0.0, 0.0, 0.0) };
        // `FadeScreen`'s `BeginNormalPaletteFade(…, startY, targetY, …)`: a
        // fade-in starts at 16 (a black screen) and counts down to 0.
        let y = if fade_out { 0 } else { 16 };
        self.fade_level = y as f32 / 16.0;
        self.screen_fade = Some(ScreenFade { mode: code, y, frames: 1 + delay, speed: delay });
    }

    /// One frame of that blend, driving the game's `fade_level` / `fade_color`
    /// — the same pair the warp and battle fades use, so the field draw needs
    /// nothing new.
    pub(super) fn tick_screen_fade(&mut self) {
        let Some(mut fade) = self.screen_fade.take() else {
            return;
        };
        if fade.mode == 4 {
            // Photo flash: BeginNormalPaletteFade delay -1 advances two
            // blend coefficients per frame, from 15 toward the scene.
            fade.y=fade.y.saturating_sub(2);
            self.fade_level=fade.y as f32/16.0;
            if fade.y>0 {self.screen_fade=Some(fade);}
            return;
        }
        if fade.frames > 0 {
            fade.frames -= 1;
            self.screen_fade = Some(fade);
            return;
        }
        // `FADE_TO_*` (1, 3) blend up to a solid screen, `FADE_FROM_*` (0, 2)
        // back toward the picture.
        let fade_out = matches!(fade.mode, 1 | 3);
        fade.y = if fade_out {
            (fade.y + 1).min(16)
        } else {
            fade.y.saturating_sub(1)
        };
        self.fade_level = fade.y as f32 / 16.0;
        if (fade_out && fade.y == 16) || (!fade_out && fade.y == 0) {
            // The blend landed: `gPaletteFade.active` goes false and the script
            // held on it resumes.
            if !fade_out {
                self.fade_level = 0.0;
            }
            return;
        }
        fade.frames = 1 + fade.speed;
        self.screen_fade = Some(fade);
    }

    /// `CanFish` (src/item_use.c:297-320): a rod only works facing fishable
    /// water. A waterfall is out, and the surfing arm is the same water test
    /// here — the port has no `PLAYER_AVATAR_FLAG_SURFING` state at all (a SURF
    /// party walks onto the water it opens, M593 notes). The port's water test
    /// is the metatile's encounter type (`IsPlayerFacingSurfableFishableWater`
    /// reads the TERRAIN attribute, which the importer does not carry yet —
    /// docs/regression-m766).
    pub(super) fn can_fish(&self) -> bool {
        let (tx, ty) = self.actor.tile();
        let (fx, fy) = match self.actor.facing() {
            Direction::Up => (tx, ty - 1),
            Direction::Down => (tx, ty + 1),
            Direction::Left => (tx - 1, ty),
            Direction::Right => (tx + 1, ty),
        };
        if self.map.behavior_at(fx, fy) == firered_data::battle_bg::behavior::WATERFALL {
            return false;
        }
        self.map.encounter_type_at(fx, fy) == 2
    }

    /// `StartFishing(u8 rod)` (src/field_player_avatar.c:1679-1688): `rod` is
    /// the item's `secondaryId` — 0 OLD ROD, 1 GOOD ROD, 2 SUPER ROD
    /// (src/data/items.h:4010-4040).
    pub(super) fn start_fishing(&mut self, rod: &str) {
        let rod = match rod {
            "GOOD_ROD" => 1,
            "SUPER_ROD" => 2,
            _ => 0,
        };
        // The rod's window is a plain field message box: the neutral speaker
        // colour is the `TEXT_COLOR_DARK_GRAY` its lines print in
        // (`AddTextPrinterParameterized2`, :1820).
        self.speaker_color = firered_data::SpeakerColor::Neutral;
        // The bag page does not stay up under the task: the use hands the
        // field over (`SetUpItemUseOnFieldCallback`, src/item_use.c:286-291,
        // switches the field callback away from the bag) and the rod's own
        // window takes the screen.
        self.menu = None;
        self.fishing = Some(Fishing {
            rod,
            step: 0,
            frames: 0,
            rounds: 0,
            min_rounds: 0,
            num_dots: 0,
            dots_required: 0,
            msgbox: false,
            text: None,
            done: false,
        });
    }

    /// One frame of `Task_Fishing`: `while (sFishingStateFuncs[tStep](&task))`
    /// (src/field_player_avatar.c:1690-1693) — the states that answer TRUE only
    /// set the next state up, so one frame runs through as many of them as it
    /// takes to reach a wait.
    pub(super) fn tick_fishing(&mut self, input: &InputState) {
        let Some(mut f) = self.fishing.take() else {
            return;
        };
        // The window's printer is the field's own `RunTextPrinters`, and the
        // A/B it reads is this frame's press.
        self.tick_fishing_box(&mut f, input);
        for _ in 0..16 {
            if !self.fishing_state(&mut f, input) {
                break;
            }
        }
        if !f.done {
            self.fishing = Some(f);
        }
    }

    /// The rod's window, one frame: the printer walks the line out at the
    /// player's text speed and A/B is what it answers — `{PAUSE_UNTIL_PRESS}`
    /// is released by a press (`TextPrinterWait`) and a press mid-line prints
    /// the rest at once (`canABSpeedUpPrint`, src/text_printer.c:193-210).
    pub(super) fn tick_fishing_box(&mut self, f: &mut Fishing, input: &InputState) {
        let Some(d) = f.text.as_mut() else {
            return;
        };
        if (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B))
            && !d.printer_done()
        {
            d.advance();
        }
        // decomp sTextSpeedFrameDelays: SLOW 8 / MID 4 / FAST 1 frames per
        // character (M267).
        let per_char = text_speed_per_char(self.text_speed) as usize;
        d.tick(per_char);
    }

    fn fishing_dir_anim(&self, base: u8) -> u8 {
        base + match self.actor.facing() {
            Direction::Down => 0,
            Direction::Up => 1,
            Direction::Left => 2,
            Direction::Right => 3,
        }
    }

    /// `StartPlayerAvatarFishAnim` / `StartSpriteAnim` on `OBJ_EVENT_GFX_{RED,GREEN}_FISH`
    /// (`src/field_player_avatar.c:1140, 1706, 1775, 1852`).
    fn start_player_fish_anim(&mut self, anim: u8) {
        let id = if self.player_female { 11 } else { 4 };
        self.clear_held_owner(ObjectSlotOwner::Player);
        self.player_fishing_graphics = Some(id);
        self.player_fishing_offset = (0, 0);
        self.player_inanimate = false;
        self.player_animation = Default::default();
        self.player_animation_graphics = id;
        self.player_animation.start(anim);
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        if let Ok(program) = tables.program(tables.table_for_graphics(id, &self.vars), anim) {
            let _ = self.player_animation.seek(program, 0, false);
        }
    }

    /// `AlignFishingAnimationFrames` (`src/field_player_avatar.c:1954-1985`).
    fn align_player_fish_anim(&mut self) -> bool {
        let db = firered_data::object_animation::ObjectAnimations::shared();
        let result = db.program(
            db.table_for_graphics(self.player_graphics_id(), &self.vars),
            self.player_animation.number,
        );
        let Ok(program) = result else {
            self.player_animation_error = result.err();
            return true;
        };
        if let Err(error) = self.player_animation.advance(program, false) {
            self.player_animation_error = Some(error);
            return true;
        }
        self.player_fishing_offset = (0, 0);
        let mut index = usize::from(self.player_animation.command);
        if program.get(index).is_some_and(|p| p[0] == -1) {
            index = index.saturating_sub(1);
        } else {
            self.player_animation.delay = self.player_animation.delay.wrapping_add(1) & 63;
        }
        let image = program.get(index).map_or(0, |p| p[0]);
        if matches!(image, 1..=3) {
            self.player_fishing_offset.0 = if self.actor.facing() == Direction::Left { -8 } else { 8 };
        }
        if image == 5 {
            self.player_fishing_offset.1 = -8;
        }
        if matches!(image, 10 | 11) {
            self.player_fishing_offset.1 = 8;
        }
        self.player_animation.ended
    }

    fn restore_player_from_fish_anim(&mut self) {
        if self.player_fishing_graphics.take().is_some() {
            self.player_fishing_offset = (0, 0);
            self.reset_player_animation();
            self.face_player_animation();
        }
    }

    /// One of `sFishingStateFuncs` (src/field_player_avatar.c:1695-1960).
    /// Returns the ROM's own answer: TRUE runs the next state in the same
    /// frame.
    pub(super) fn fishing_state(&mut self, f: &mut Fishing, input: &InputState) -> bool {
        match f.step {
            // Fishing1: `LockPlayerFieldControls()` + `preventStep = TRUE`.
            0 => {
                self.script_lock = true;
                f.step += 1;
                false
            }
            // Fishing2: the rod's round budget (`arr1 + Random() % arr2`) and
            // `StartPlayerAvatarFishAnim` (`sAnim_TakeOutRod*`, indices 0..=3).
            1 => {
                f.rounds = 0;
                f.min_rounds = 1 + self.rng.next(FISHING_ROD_ROUNDS[f.rod as usize]);
                let cast_anim = self.fishing_dir_anim(0);
                self.start_player_fish_anim(cast_anim);
                f.step += 1;
                false
            }
            // Fishing3: one second on the water before the rod does anything.
            2 => {
                self.align_player_fish_anim();
                f.frames += 1;
                if f.frames >= 60 {
                    f.step += 1;
                }
                false
            }
            // Fishing4: the window comes up and the round's target is drawn —
            // `Random() % 10 + 1`, three more on the first round, capped at 10.
            3 => {
                self.align_player_fish_anim();
                f.msgbox = true;
                f.step += 1;
                f.frames = 0;
                f.num_dots = 0;
                let rand = self.rng.next(10);
                let mut dots = rand + 1;
                if f.rounds == 0 {
                    dots = rand + 4;
                }
                if dots >= 10 {
                    dots = 10;
                }
                f.dots_required = dots;
                true
            }
            // Fishing5: one dot every 20 frames; a round that has printed its
            // target banks itself and steps on (twice past the first round).
            4 => {
                self.align_player_fish_anim();
                f.frames += 1;
                if f.frames >= 20 {
                    f.frames = 0;
                    if f.num_dots >= f.dots_required {
                        f.step += 1;
                        if f.rounds != 0 {
                            f.step += 1;
                        }
                        f.rounds += 1;
                    } else {
                        f.num_dots += 1;
                    }
                }
                false
            }
            // Fishing6: the bite roll — `!DoesCurrentMapHaveFishingMons() ||
            // Random() & 1`. The short circuit matters: a map with no fishing
            // table spends no random number.
            5 => {
                self.align_player_fish_anim();
                f.step += 1;
                if !self.encounters.has_fishing(self.map.name()) || self.rng.next(2) == 1 {
                    f.step = FISHING_NO_BITE;
                } else {
                    let bite_anim = self.fishing_dir_anim(8);
                    self.start_player_fish_anim(bite_anim);
                }
                true
            }
            // Fishing7 ("Oh! A bite!"): the animation said it, and three steps
            // on is the on-hook line (`tStep += 3` from `FISHING_GOT_BITE`).
            6 => {
                self.align_player_fish_anim();
                f.step = FISHING_ON_HOOK;
                false
            }
            // Fishing8: the reel window (`reelTimeouts[3] = {36, 33, 30}`).
            // FRLG's own flow never lands here — Fishing7 jumps straight past
            // it to the on-hook line — but the state is mirrored as it stands.
            7 => {
                self.align_player_fish_anim();
                f.frames += 1;
                if f.frames >= FISHING_REEL_TIMEOUTS[f.rod as usize] {
                    f.step = FISHING_GOT_AWAY;
                } else if input.is_just_pressed(GbButton::A) {
                    f.step += 1;
                }
                false
            }
            // Fishing9: whether the dot round is played again.
            8 => {
                self.align_player_fish_anim();
                f.step += 1;
                if f.rounds < f.min_rounds {
                    f.step = FISHING_START_ROUND;
                } else if f.rounds < 2 {
                    let probability = self.rng.next(100);
                    if FISHING_EXTRA_ROUND[f.rod as usize][f.rounds as usize] > probability {
                        f.step = FISHING_START_ROUND;
                    }
                }
                false
            }
            // Fishing10 (FISHING_ON_HOOK): "A POKéMON's on the hook!".
            9 => {
                self.align_player_fish_anim();
                f.text = Some(Dialogue::new(TEXT_POKEMON_ON_HOOK));
                f.step += 1;
                f.frames = 0;
                false
            }
            // Fishing11: the line waits for its press, then restores the player's
            // walking/surfing graphics and hands off to `FishingWildEncounter`
            // on the next frame (`src/field_player_avatar.c:1828-1848`).
            10 => {
                if f.frames == 0 {
                    self.align_player_fish_anim();
                    if f.text.as_ref().is_some_and(|d| d.printer_done()) {
                        self.restore_player_from_fish_anim();
                        f.text = None;
                        f.msgbox = false;
                        f.frames = 1;
                    }
                } else {
                    self.restore_player_from_fish_anim();
                    self.script_lock = false;
                    self.fishing_wild_encounter(f.rod);
                    f.done = true;
                }
                false
            }
            // Fishing12: "Not even a nibble" — starts `sAnim_PutAwayRod*` (`4..=7`).
            11 => {
                self.align_player_fish_anim();
                let put_away = self.fishing_dir_anim(4);
                self.start_player_fish_anim(put_away);
                f.text = Some(Dialogue::new(TEXT_NOT_EVEN_A_NIBBLE));
                f.step = FISHING_SHOW_RESULT;
                true
            }
            // Fishing13: "It got away" — starts `sAnim_PutAwayRod*` (`4..=7`).
            12 => {
                self.align_player_fish_anim();
                let put_away = self.fishing_dir_anim(4);
                self.start_player_fish_anim(put_away);
                f.text = Some(Dialogue::new(TEXT_IT_GOT_AWAY));
                f.step += 1;
                true
            }
            // Fishing14 (FISHING_SHOW_RESULT): steps into `Fishing15`.
            13 => {
                self.align_player_fish_anim();
                f.step += 1;
                false
            }
            // Fishing15: waits for `sAnim_PutAwayRod*` `animEnded`, then restores
            // the player's walking/surfing avatar (`src/field_player_avatar.c:1872-1884`).
            14 => {
                if self.align_player_fish_anim() {
                    self.restore_player_from_fish_anim();
                    f.step += 1;
                }
                false
            }
            // Fishing16: the line waits for its press and the window closes;
            // the field controls come back with it.
            15 => {
                if f.text.as_ref().is_none_or(|d| d.printer_done()) {
                    self.restore_player_from_fish_anim();
                    self.script_lock = false;
                    f.text = None;
                    f.msgbox = false;
                    f.done = true;
                }
                false
            }
            _ => false,
        }
    }

    /// RockSmashWildEncounter: independent rate dice, then global slot/level,
    /// repel, and creation before the transition. Both field entry points
    /// use this order; smashing never consults the roaming encounter.
    pub(super) fn prepare_rock_smash_encounter(&mut self) -> bool {
        let map_name = self.map.name().to_string();
        let Some(rate) = self.encounters.rock_smash(&map_name).map(|t| t.rate) else {
            return false;
        };
        let mods = self.encounter_rate_modifiers();
        if !self.wild_encounter.rate_test(rate, mods, true) {
            return false;
        }
        let Some((species, level)) = self.encounters.generate_rock_smash(&map_name, &mut self.rng) else {
            return false;
        };
        if !self.wild_level_allowed_by_repel(level) {
            return false;
        }
        self.prepared_enemy_mon = Some(self.create_field_wild_mon(&species, level, 0));
        self.pending_encounter_slot = None;
        self.queue_field_wild_battle((species, level), !self.safari_active);
        true
    }

    /// `FishingWildEncounter(tFishingRod)` (src/wild_encounter.c:519-524):
    /// `GenerateFishingEncounter` picks the slot and the level, the catch
    /// counter runs and the battle starts. A hooked rod never comes up empty —
    /// only the bite's own coin flip can end a cast.
    pub(super) fn fishing_wild_encounter(&mut self, rod: u8) {
        let name = match rod {
            1 => "GOOD_ROD",
            2 => "SUPER_ROD",
            _ => "OLD_ROD",
        };
        let map_name = self.map.name().to_string();
        if let Some((species, level)) =
            self.encounters.fishing_encounter(&map_name, name, &mut self.rng)
        {
            // GenerateFishingEncounter -> GenerateWildMon precedes
            // IncrementGameStat and StartWildBattle in the original.
            self.prepared_enemy_mon = Some(self.create_field_wild_mon(&species, level, 0));
            self.pending_encounter_slot = None;
            self.game_stats.increment("GAME_STAT_FISHING_CAPTURES");
            self.queue_field_wild_battle((species, level), !self.safari_active);
        }
    }
}

/// `Task_Fishing`'s own task data (`src/field_player_avatar.c:1672-1960`): the
/// rod is used from the bag, casts, runs its dot round and hands the field to
/// the battle. `step` is the ROM's own `tStep` — the index into
/// `sFishingStateFuncs`, so `Fishing1` is step 0 and the `FISHING_*`
/// constants below read exactly as they do in the decomp.
#[derive(Clone)]
pub struct Fishing {
    /// `tFishingRod`: `ItemId_GetSecondaryId` — 0 OLD ROD, 1 GOOD ROD,
    /// 2 SUPER ROD (`ITEM_OLD_ROD`'s `secondaryId` = `OLD_ROD`,
    /// src/data/items.h:4010-4040).
    pub(super) rod: u8,
    /// `tStep`.
    pub(super) step: u8,
    /// `tFrameCounter` — reused by the states that count frames (the cast's
    /// second, the 20-frame dot beat, the reel window, Fishing11's hand-off).
    pub(super) frames: u32,
    /// `tRoundsPlayed`.
    pub(super) rounds: u32,
    /// `tMinRoundsRequired` = `1 + Random() % {1, 3, 6}` by rod.
    pub(super) min_rounds: u32,
    /// `tNumDots`.
    pub(super) num_dots: u32,
    /// `tDotsRequired` = `Random() % 10 + 1`, `+3` on the first round, capped
    /// at 10.
    pub(super) dots_required: u32,
    /// The message box is up (`LoadMessageBoxAndFrameGfx(0, TRUE)`, step 3).
    /// (`box` is a Rust keyword — the field holds the ROM's *window* 0.)
    pub(super) msgbox: bool,
    /// The window's result string, printing at the player's text speed
    /// (`AddTextPrinterParameterized2`, steps 9/11/12). A running round's dots
    /// are not text here: they are drawn from `num_dots` at the ROM's own
    /// 12-px pitch (`AddTextPrinterParameterized(…, tNumDots * 12, 1, 0, …)`).
    pub(super) text: Option<Dialogue>,
    /// `Task_Fishing` was destroyed (`FindTaskIdByFunc(Task_Fishing)`).
    pub(super) done: bool,
}

/// `FISHING_START_ROUND` … `FISHING_SHOW_RESULT` (src/field_player_avatar.c:
/// 1672-1677): the `tStep` values the states jump to.
pub(super) const FISHING_START_ROUND: u8 = 3;

pub(super) const FISHING_ON_HOOK: u8 = 9;

pub(super) const FISHING_NO_BITE: u8 = 11;

pub(super) const FISHING_GOT_AWAY: u8 = 12;

pub(super) const FISHING_SHOW_RESULT: u8 = 13;

/// `Fishing8`'s `reelTimeouts[3] = {36, 33, 30}` (:1797) — frames the player
/// has to press A after a bite, by rod.
pub(super) const FISHING_REEL_TIMEOUTS: [u32; 3] = [36, 33, 30];

/// `Fishing9`'s `arr[][2] = {{0,0},{40,10},{70,30}}` (:1807-1812): the extra
/// round's own probability by rod and rounds played.
pub(super) const FISHING_EXTRA_ROUND: [[u32; 2]; 3] = [[0, 0], [40, 10], [70, 30]];

/// `Fishing2`'s `arr2[] = {1, 3, 6}` (:1702): the roll for the rod's minimum
/// round count.
pub(super) const FISHING_ROD_ROUNDS: [u32; 3] = [1, 3, 6];

/// `gText_PokemonOnHook` (src/strings.c:1059).
pub(super) const TEXT_POKEMON_ON_HOOK: &str = "A POKéMON's on the hook!{PAUSE_UNTIL_PRESS}";

/// `gText_NotEvenANibble` (src/strings.c:1060).
pub(super) const TEXT_NOT_EVEN_A_NIBBLE: &str = "Not even a nibble‥{PAUSE_UNTIL_PRESS}";

/// `gText_ItGotAway` (src/strings.c:1061).
pub(super) const TEXT_IT_GOT_AWAY: &str = "It got away‥{PAUSE_UNTIL_PRESS}";
