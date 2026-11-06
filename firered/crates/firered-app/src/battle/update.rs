//! Update for single battles and field menus.

use super::*;

impl Battle {

    /// Retain legacy visual controllers after CB1 switches to FreeResetData.
    /// Game still runs the shared sprite/printer/palette/task tail; the
    /// director no longer executes battle scripts or menu input.
    pub(crate) fn tick_exit_visuals(&mut self) {
        if let Some(text) = &mut self.native_text { text.controller(); }
        self.tick_hp_scroll();
        self.tick_level_flash();
        self.tick_exp_bar();
        self.sync_low_hp_sound();
    }

    pub fn update(&mut self, pokedex: &Pokedex, chart: &TypeChart, input: &InputState) {
        if self.single_party_standalone(pokedex, chart, input) { return; }
        if self.single_replacement_standalone(pokedex, input) { return; }
        // Standalone callers supply a controlled audio leaf through
        // set_native_text_audio_state. Game uses the split callbacks below.
        self.update_main_callback(pokedex,chart,input);
        self.native_text_printer(input,self.native_se_playing);
    }
    pub(crate) fn update_main_callback(&mut self,pokedex:&Pokedex,chart:&TypeChart,input:&InputState) {
        if self.tick_caught_ending() {
            if let Some(text)=&mut self.native_text {text.controller();}
            return;
        }
        if self.native_pc_wait.is_none()
            && matches!(self.script.get(self.script_pos),Some(Step::NativePcText(_))) {
            self.apply_step_text();
        }
        self.update_main(pokedex,chart,input);
        if let Some(text)=&mut self.native_text {text.controller();}
    }
    pub(crate) fn native_text_printer(&mut self,input:&InputState,se_playing:bool) {
        if let Some(text)=&mut self.native_text {self.native_text_audio.extend(text.printer(input,se_playing));}
        self.oak_run_warning_printer(input,se_playing);
    }

    pub(super) fn update_main(&mut self, pokedex: &Pokedex, chart: &TypeChart, input: &InputState) {
        // The old man's distinct opening also runs SetWildMonHeldItem. Its
        // WEEDLE has NONE/NONE, but still consumes one draw on the first frame.
        if self.old_man && self.intro_frame == 0 && matches!(self.phase, BattlePhase::Intro) {
            self.initialize_wild_held_item(pokedex, firered_data::battle_seen::OLD_MAN_TUTORIAL);
        }
        let physical_input=input;
        // BattleMainCB2 tests HELD B, including during text, animations and
        // nested controller waits. Only the TV return owner restores save RAM.
        if self.pokedude.is_some() && input.is_held(GbButton::B) {
            self.cancel_pokedude();return;
        }
        if self.pokedude.is_some() {self.anim_on=true;}
        let mut simulated_input=InputState::new();
        if self.pokedude.is_some() && matches!(self.phase,BattlePhase::Intro)
            && self.message_up() && self.message_typed()
            && !self.sendout_pending && !self.sendout_t.is_some_and(|t|t<SEND_OUT_LEN) {
            simulated_input.press(GbButton::A);
        }
        let input=if self.pokedude.is_some() {&simulated_input}else{input};
        // Native CB1 runs the script before controller/task completion.
        let hp_controller_busy_at_start=self.hp_anim.is_some() || self.hit_anim.is_some();
        if let Some(flute) = &mut self.flute_script {
            let (done, audio) = flute.update(self.text_speed, input);
            self.pending_sfx.extend(audio);
            self.message = vec![flute.text().to_string()];
            if done {
                self.flute_script = None;
                self.item_turn_to_enemy(pokedex);
                self.apply_step_text();
            }
            return;
        }

        if self.move_learn.is_some() {return;}
        if self.tick_safari(input) {return;}
        if self.tick_trainer_ball(pokedex) {return;}
        if self.tick_capture_prefix(pokedex) {return;}
        if self.tick_native_capture_result(pokedex) {return;}
        if self.tick_present(pokedex,chart) {return;}
        if self.tick_move_heal() {return;}
        // Cache the STEEL type id from the dex (MAGNET_PULL escape screen).
        self.steel_type_id = pokedex.type_id("TYPE_STEEL").unwrap_or(255);
        self.flying_type_id = pokedex.type_id("TYPE_FLYING").unwrap_or(255);
        // Ball-throw animation owns the frame: tick it and hold the
        // turn until the choreography lands (the decomp runs
        // TossBallAnimation inside the move anim slot).
        if self.ball_anim.is_some() {
            let sfx = self.ball_anim.as_mut().unwrap().tick();
            let f = self.frame;
            self.sfx_log.extend(sfx.iter().map(|e| (f, *e)));
            // The same cues in the game's event shape (M511): the throw is
            // `PlaySE12WithPanning(SE_BALL_THROW, 0)`, the rest plain
            // `PlaySE`s, and the catch's jingle is `MUS_CAUGHT`. The SE cues
            // carry the choreography as their source (the same way the move
            // animation's cues carry `MoveAnim`), the pan field says which
            // call it was.
            for cue in &sfx {
                let req = match (cue.is_music(), cue.pan()) {
                    // MUS_CAUGHT belongs to the native Gotcha printer's
                    // WAIT_SE/PLAY_BGM, rather than the ball's aggregate clock.
                    (true, _) if cue.se_id()==firered_data::sfx::MUS_CAUGHT && !self.old_man => continue,
                    (true, _) => crate::sfx::SfxRequest::bgm(cue.se_id()),
                    (false, pan) => crate::sfx::SfxRequest {
                        id: cue.se_id(),
                        pan,
                        source: crate::sfx::SfxSource::BallAnim,
                        cry_mode: None,
                    },
                };
                self.pending_sfx.push(req);
            }
            if self.ball_anim.as_ref().unwrap().is_done() {
                self.finish_ball_throw(pokedex);
            }
            self.tick_hp_scroll();
            self.sync_low_hp_sound();
            return;
        }
        self.tick_hp_scroll();
        if self.tick_single_substitute_cost(input) {return;}
        if self.tick_single_destiny_bond(input) {return;}
        if self.tick_single_residual(input) {return;}
        if self.tick_single_future_attack(pokedex,input) {return;}
        if self.tick_single_shed_skin(input) {return;}
        if self.tick_single_endturn_heal(input) {return;}
        if self.tick_single_faint(pokedex) {return;}
        // The exp strip crawls on its own clock (`Task_GiveExpWithExpBar`
        // runs off `gTasks`, src/battle_controller_player.c:1092).
        // The level-up's flash is ticked *first*: the frame the bar lands
        // creates it at `t = 0` (the ROM's landing frame), so its own frames
        // sit where the ROM's do.
        self.tick_level_flash();
        self.tick_exp_bar();
        // The low-HP beep follows the player's healthbar every frame
        // (`HandleLowHpMusicChange` runs off the bar's own animation).
        self.sync_low_hp_sound();

        // The intro's lead-in: the trainer pictures slide in first; the tray
        // (and with it the greeting) starts once they have landed.
        if matches!(self.phase, BattlePhase::Intro) {
            self.intro_frame = self.intro_frame.saturating_add(1);
        }
        if self.intro_frame >= INTRO_LEAD_FRAMES {
            if let Some((player, enemy)) = self.tray_pending.take() {
                self.party_tray = Some(PartyTray::new(player, enemy));
                // `CreatePartyStatusSummarySprites` plays the tray's entry cue
                // as it is built (src/battle_interface.c:1247).
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                    firered_data::sfx::SE_BALL_TRAY_ENTER,
                    0,
                    crate::sfx::SfxSource::Battle,
                ));
            }
            // A wild battle's foe is never thrown (no `foe_sendout_t`): its
            // sprite slides in over the intro's lead-in instead, and the cry
            // plays when it lands — `PlayCry_Normal(species, 25)` at the end
            // of `SpriteCB_MoveWildMonToRight` (src/battle_main.c:1891-1902).
            // (The lead-in can also be *skipped* by a press, which jumps
            // `intro_frame` straight to the end, so this is a one-shot flag
            // rather than an equality test.)
            if !self.is_trainer && !self.wild_intro_cry && !self.ghost_battle {
                self.wild_intro_cry = true;
                let species = self.enemy.species.clone();
                self.queue_cry(&species, firered_data::cries::CryMode::Normal, 25);
            }
        }
        // Party tray: one timeline frame per update, dropped once its fade
        // has run out (trainer battles only).
        self.scene_party_tray_tail();
        // The text printer: `sTextSpeedFrameDelays` frames per character
        // (measured off the ROM's intro frames at MID, docs/regression-m414;
        // the line break's own `per - 1` frames are m898's).
        if self.typing && self.message_up() {
            self.typed_frames = self.typed_frames.saturating_add(1);
        }
        // A throw follows its message: the ROM's script waits for the line to
        // finish (plus a beat), then the trainer moves — the foe first, then
        // the player's "Go! <mon>!".
        let typed_enough = self.typing && self.typed_frames >= self.typed_cost() + SEND_OUT_LEAD;
        if self.foe_sendout_pending && typed_enough {
            self.foe_sendout_pending = false;
            if let Some(tray) = &mut self.party_tray {
                tray.hide(1);
            }
            self.queue_tray_exit_se(1);
            self.foe_sendout_t = Some(0);
        }
        if self.sendout_pending && typed_enough {
            self.sendout_pending = false;
            if let Some(tray) = &mut self.party_tray {
                tray.hide(0);
            }
            self.queue_tray_exit_se(0);
            self.sendout_t = Some(0);
        }
        // Healthbox entry slide (StartHealthboxSlideIn): 115 px at 5 px/frame.
        self.scene_healthbox_tail();
        // The win's trainer slide runs 48 frames (96 px at 2 a frame); the
        // portrait stays put once it lands.
        if let Some(t) = &mut self.win_slide {
            *t = (*t + 1).min(48);
        }
        // The send-out clock: the boxes slide in with their own burst — the
        // foe's at t=39, the player's at t=84 (docs/regression-m420/449) —
        // everything else is read off `t` by the drawing code.
        if let Some(t) = &mut self.foe_sendout_t {
            *t += 1;
            if *t == FOE_BOX_IN {
                self.foe_box_entry = Some(0);
            }
            // The ball's own open cue: `SpriteCB_ReleaseMonFromBall` calls
            // `AnimateBallOpenParticles` in the *same* callback as
            // `StartSpriteAnim(sprite, 1)` (src/pokeball.c:763-770), and that
            // function ends with a plain `PlaySE(SE_BALL_OPEN)`
            // (src/battle_anim_special.c:1438) — a `PlaySE` is synchronous, so
            // the cue lands on the open frame itself. Only the particle task the
            // same call creates waits a frame for its first run.
            if *t == FOE_BALL_OPEN {
                self.pending_sfx
                    .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_BALL_OPEN));
            }
            // The released mon cries as it appears out of its ball
            // (`Task_PlayCryWhenReleasedFromBall`, src/pokeball.c:680-702):
            // NORMAL for a healthy mon, WEAK otherwise
            // (`ShouldPlayNormalMonCry`, src/battle_gfx_sfx_util.c:1045-1061).
            // The foe sits on the target's side, so the ROM's own +25 pan
            // (battle_main.c:1899) applies.
            if *t == FOE_BALL_OPEN {
                let mode = firered_data::cries::mode_for(
                    self.enemy.hp,
                    self.enemy.max_hp,
                    firered_data::cries::has_major_status(self.enemy_status),
                );
                let species = self.enemy.species.clone();
                self.queue_cry(&species, mode, 25);
            }
        }
        if let Some(t) = &mut self.sendout_t {
            *t += 1;
            // The throw's own cue and the ball's open, both on this clock: the
            // throw once the portrait's throw pose has held for its 20 frames
            // (`SEND_OUT_THROW_SE`), the open on the release's own frame (the
            // same rule as the foe's side above).
            if *t == SEND_OUT_THROW_SE {
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                    firered_data::sfx::SE_BALL_THROW,
                    0,
                    crate::sfx::SfxSource::PannedSe,
                ));
            }
            if *t == SEND_OUT_RELEASE {
                self.pending_sfx
                    .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_BALL_OPEN));
            }
            if *t == SEND_OUT_BOX_IN {
                self.box_entry = Some(0);
                if !self.is_trainer {
                    // A wild battle has no foe's throw: its box slides in with
                    // the player's.
                    self.foe_box_entry = Some(0);
                }
                // The player's mon cries as it is released too
                // (`Task_PlayCryWhenReleasedFromBall` runs for every
                // send-out, src/pokeball.c:680-702); the player's side pans
                // the other way (−25, the same sign the player's faint cry
                // uses in src/battle_controller_player.c:2698).
                let mode = firered_data::cries::mode_for(
                    self.player.hp,
                    self.player.max_hp,
                    firered_data::cries::has_major_status(self.player_status),
                );
                let species = self.player.species.clone();
                self.queue_cry(&species, mode, -25);
            }
        }
        // The player's-side bounce runs while a menu is up (the ROM stops it
        // with EndBounceEffect when the action is committed).
        self.scene_bounce_tail();

        // OPTION battle animation off: skip frames twice as fast.
        let anim_step = if self.anim_on { 1 } else { 2 };
        if let Some((t, _)) = &mut self.hit_anim {
            *t = t.saturating_sub(anim_step);
            if *t == 0 {
                self.hit_anim = None;
            }
        }
        if let Some((t, _)) = &mut self.dash_anim {
            *t = t.saturating_sub(anim_step);
            if *t == 0 {
                self.dash_anim = None;
            }
        }
        // Move-animation interpreter: one display frame per update.  A move
        // with a script suppresses the generic dash at spawn time (the
        // script's lunge / ShakeMon tasks carry that role, like the decomp).
        if self.single_move_controller.as_ref().is_some_and(|c|c.phase==3) {
            let controller=self.single_move_controller.take().unwrap();
            self.finish_move_animation_controller(controller.player);
        }
        self.publish_single_transforms();
        if self.move_anim.is_some() {
            // The animation's own `playsound`/`playse` cues (its `sfx_log`
            // keeps the animation-relative frames the differential harness
            // pins) go to the game's bus with this update's frame.
            let before = self.move_anim.as_ref().unwrap().sfx_log.len();
            // Its own cries too (`SoundTask_PlayCry*`; `cry_log` holds the
            // side the script named, the battle resolves the species).
            let before_cries = self.move_anim.as_ref().unwrap().cry_log.len();
            let done = !self.move_anim.as_mut().unwrap().tick_shared(&mut self.rng);
            let fresh: Vec<(u16, i8)> = self
                .move_anim
                .as_ref()
                .map(|a| {
                    a.sfx_log[before..]
                        .iter()
                        .map(|e| (e.song as u16, e.pan as i8))
                        .collect()
                })
                .unwrap_or_default();
            for (id, pan) in fresh {
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                    id,
                    pan,
                    crate::sfx::SfxSource::MoveAnim,
                ));
            }
            // `BattleAnimAdjustPanning` maps the anim's own panning constants:
            // the attacker's side is SOUND_PAN_ATTACKER, the target's
            // SOUND_PAN_TARGET (include/constants/battle_anim.h:317-318).
            let (fresh_cries, attacker_is_player) = match &self.move_anim {
                Some(a) => (
                    a.cry_log[before_cries..]
                        .iter()
                        .map(|c| (c.mode, c.side))
                        .collect::<Vec<_>>(),
                    a.attacker_is_player(),
                ),
                None => (Vec::new(), true),
            };
            for (mode, side) in fresh_cries {
                // `ANIM_ATK_PARTNER` / `ANIM_DEF_PARTNER` have no partner in a
                // single battle, so they fall in with the attacker / target
                // side (the port's anim layer is single-sided).
                let on_attacker = side == 0 || side == 2;
                let is_player = if on_attacker { attacker_is_player } else { !attacker_is_player };
                let species = if is_player {
                    self.player.species.clone()
                } else {
                    self.displayed_enemy().species.clone()
                };
                self.queue_cry(
                    &species,
                    mode,
                    if is_player {
                        crate::sfx::SOUND_PAN_ATTACKER
                    } else {
                        crate::sfx::SOUND_PAN_TARGET
                    },
                );
            }
            self.commit_single_form_graphics();
            self.commit_single_transform_graphics();
            if done {
                if let Some(anim)=&self.move_anim {
                    for id in 0..2 {self.substitute_picture[id]=anim.drawn_substitute_picture(id);}
                }
                if self.single_move_controller.is_some() {
                    self.advance_single_move_controller();
                } else {
                    let player=self.move_anim.as_ref().unwrap().attacker_is_player();
                    self.move_anim=None;
                    if self.weather_forms.active.is_none() && self.transform.active.is_none() {self.finish_move_animation_controller(player);}
                }
            }
        }
        if self.tick_single_weather() || self.tick_single_transform(pokedex) { return; }
        if let Some(page) = &mut self.move_selection_page {
            let per = crate::game::text_speed_per_char(self.text_speed) as usize;
            let (done, audio) = page.printer.update(per, input, &mut page.se_left);
            self.pending_sfx.extend(audio);
            if done {
                let page = self.move_selection_page.take().unwrap();
                if page.struggle {
                    self.begin_selected_move(pokedex, chart, "STRUGGLE");
                } else {
                    self.phase = BattlePhase::MoveSelect;
                    self.message.clear();
                    self.typing = false;
                }
            }
            return;
        }
        if self.pokedude.is_some() && self.tick_pokedude(pokedex,chart,physical_input) {return;}
        if self.old_man && self.tick_old_man() { return; }
        // end2 hands the director to the exit owner. Visual work above and
        // the controller/printer tail still run, but a completed script must
        // never advance past End and reopen the action-selection window.
        if self.is_over() { return; }
        match &self.phase {
            BattlePhase::Intro if !self.message_up() => {
                // The lead-in: the pictures are still sliding in. The ROM has
                // no message box yet, so an A press does nothing there; this
                // port lets it skip the rest of the lead-in (our battle screen
                // appears without the ROM's ~200-frame transition).
                if input.is_just_pressed(GbButton::A)
                    || input.is_just_pressed(GbButton::B)
                    || input.is_held(GbButton::A)
                {
                    self.intro_frame = INTRO_LEAD_FRAMES;
                }
            }
            BattlePhase::Intro => {
                if input.is_just_pressed(GbButton::A)
                    || input.is_just_pressed(GbButton::B)
                    || input.is_held(GbButton::A)
                {
                    // The switch-in abilities' own boxes (M711) page first and
                    // the last one opens the action menu.
                    if self.show_next_intro_ability_box() {
                        return;
                    }
                    if self.intro_ability_lines.is_empty() && self.abilities_pending {
                        self.abilities_pending = false;
                        self.prompt();
                        self.phase = BattlePhase::Menu;
                        return;
                    }
                    // A half-typed line is fast-forwarded first, like the ROM's
                    // text printer (the next press pages it away).
                    if self.typing && self.typed_frames < self.typed_cost() {
                        self.typed_frames = self.typed_cost();
                        return;
                    }
                    if self.native_sendout_enabled && self.native_sendout.is_none() {
                        self.request_native_single_sendout();
                        return;
                    }
                    // A Safari Zone battle never sends a mon out (its battler
                    // data is zeroed, BattleIntroDrawTrainersOrMonsSprites), so
                    // the intro closes the moment the greeting is paged.
                    if self.safari {
                        if let Some(tray) = &mut self.party_tray {
                            tray.hide(0);
                            tray.hide(1);
                        }
                        self.box_entry = Some(0);
                        self.foe_box_entry = Some(0);
                        self.bounce_t = Some(0);
                        self.open_action_menu_or_abilities();
                        return;
                    }
                    // Paging the greeting sends the FOE's mon out first
                    // (sText_Trainer1SentOutPkmn: "{class} {name} sent\nout
                    // {mon}!", battle_message.c:391), whose throw follows once
                    // the line has typed out; ours ("Go! <mon>!") comes next.
                    if self.is_trainer
                        && self.foe_sendout_t.is_none()
                        && !self.foe_sendout_pending
                    {
                        self.message = vec![
                            format!("{} sent", self.trainer_name),
                            format!("out {}!", self.enemy.display_name()),
                        ];
                        self.typing = true;
                        self.typed_frames = 0;
                        self.foe_sendout_pending = true;
                        return;
                    }
                    if self.sendout_t.is_none() && !self.sendout_pending {
                        self.message =
                            vec![format!("Go! {}!", self.player.display_name()), String::new()];
                        self.typing = true;
                        self.typed_frames = 0;
                        self.sendout_pending = true;
                        return;
                    }
                    // A throw's frames belong to the ROM's battle script:
                    // presses are ignored until the timeline has run out.
                    //
                    // M920 量过、但**没有**把这道检查提到上面两段之前：原作那边
                    // 玩家侧控制器在整段送出里是 `BattleControllerDummy`
                    // (`PlayerHandleIntroTrainerBallThrow` 结尾，
                    // src/battle_controller_player.c:2732)，于是"敌对那台球飞着的时候
                    // 按 A"在原作里是**被丢掉**的；可端口这两句话是**按键驱动**的
                    // （原作那两句由 `BattleIntroPrintPlayerSendsOut` 在动画结束时
                    // 自己接上，src/battle_main.c:2790-2805）。只把检查提前，会让
                    // oracle 驱动里那一记"foe done → Go!"的 tap 落进敌对送出的尾巴里被
                    // 吞掉，`battle_sendout`/`battle_throw` 两个场景直接停在 intro。
                    // 要真的对齐，得先让这两句话**自己接上**（不靠按键），再把喂它们的
                    // 驱动时钟按原作的绝对帧重标一遍 —— 见 docs/regression-m920 §3。
                    if self.foe_sendout_pending
                        || self.foe_sendout_t.is_some_and(|t| t < SEND_OUT_LEN)
                        || self.sendout_pending
                        || self.sendout_t.is_some_and(|t| t < SEND_OUT_LEN)
                    {
                        return;
                    }
                    // The party tray leaves with the player's throw, which has
                    // long happened by the time the menu opens; a Safari battle
                    // never shows a throw at all (handled above).
                    // The action menu's input handler starts the bounce
                    // (HandleInputChooseAction).
                    self.bounce_t = Some(0);
                    self.open_action_menu_or_abilities();
                }
            }
            BattlePhase::Menu => {
                if let Some(locked) = self.locked_action_move(true).map(str::to_string) {
                    self.script = self.begin_live_turn(pokedex, chart, &locked,true);
                    self.script_pos = 0;
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.apply_step_text();
                    return;
                }
                // The action menu is the ROM's 2x2 grid with the same two-bit
                // cursor as the move list (`HandleInputChooseAction`,
                // battle_controller_player.c:246-285; the Safari Zone's own
                // controller runs the identical handler,
                // battle_controller_safari.c:185-224): LEFT/RIGHT toggle the
                // column bit, UP/DOWN the row bit, and a direction whose bit
                // is already at its target is refused. All four slots are
                // always valid here, so there is no count check.
                let cursor = self.cursor;
                let next = if input.is_just_pressed(GbButton::Left) {
                    (cursor & 1 != 0).then(|| cursor ^ 1)
                } else if input.is_just_pressed(GbButton::Right) {
                    (cursor & 1 == 0).then(|| cursor ^ 1)
                } else if input.is_just_pressed(GbButton::Up) {
                    (cursor & 2 != 0).then(|| cursor ^ 2)
                } else if input.is_just_pressed(GbButton::Down) {
                    (cursor & 2 == 0).then(|| cursor ^ 2)
                } else {
                    None
                };
                if let Some(next) = next {
                    self.cursor = next;
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                if input.is_just_pressed(GbButton::A) {
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    if self.safari {
                        unreachable!("Safari menu input is owned by its selected controller");
                    }
                    match self.cursor {
                        0 => {
                            // The move cursor keeps its place between turns:
                            // the ROM clears it only at a switch-in, a faint
                            // or a transform, never when the list opens
                            // (PlayerHandleSwitchInAnim,
                            // PlayerHandleResetActionMoveSelection).
                            if self.all_moves_unusable(pokedex,true) {
                                self.show_move_selection_page(vec![format!("{} has no",self.player.display_name()),"moves left!".into()],true);
                            } else if let Some((name,_))=self.player_encore.clone() {
                                self.begin_selected_move(pokedex,chart,&name);
                            } else {self.phase = BattlePhase::MoveSelect;}
                            return;
                        }
                        1 => {
                            self.phase = BattlePhase::BagMenu;
                            self.bag_state = BattleBag::new();
                            return;
                        }
                        2 => {
                            self.phase = BattlePhase::SwitchMenu;
                            self.switch_t = 0;
                            self.switch_cursor = 0;
                            self.open_single_party();
                            return;
                        }
                        _ => {
                            self.script = self.plan_run(pokedex, chart);
                            self.script_pos = 0;
                            self.phase = BattlePhase::Resolving { t: 0 };
                            self.apply_step_text();
                        }
                    }
                }
            }
            BattlePhase::MoveSelect => {
                let slots = self.player.moves.len();
                // The ROM's move cursor is two bits, not a linear index
                // (`PlayerHandleChooseMove`, battle_controller_player.c:511-564):
                // bit 0 is the column, bit 1 the row, and DOWN/RIGHT are taken
                // only when the toggle stays inside `gNumberOfMovesToChoose`.
                // Nothing wraps: LEFT/UP at the first column/row do nothing.
                // RIGHT and DOWN are what reach a *new* slot, and both are
                // count-checked, so the empty slots past the last move are
                // unreachable — LEFT/UP only ever walk back toward slot 0. The
                // grid's mapping (col = i % 2, row = i / 2, draw_move_list)
                // makes the index the same value the ROM's cursor holds.
                let cursor = self.move_cursor;
                let next = if input.is_just_pressed(GbButton::Left) {
                    (cursor & 1 != 0).then(|| cursor ^ 1)
                } else if input.is_just_pressed(GbButton::Right) {
                    (cursor & 1 == 0 && (cursor ^ 1) < slots).then(|| cursor ^ 1)
                } else if input.is_just_pressed(GbButton::Up) {
                    (cursor & 2 != 0).then(|| cursor ^ 2)
                } else if input.is_just_pressed(GbButton::Down) {
                    (cursor & 2 == 0 && (cursor ^ 2) < slots).then(|| cursor ^ 2)
                } else {
                    None
                };
                if let Some(next) = next {
                    self.move_cursor = next;
                    // Every accepted step plays the cursor cue — the ROM's
                    // `PlaySE(SE_SELECT)` sits inside each direction's if body.
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                if input.is_just_pressed(GbButton::B) {
                    // B is a cue as well (`PlaySE(SE_SELECT)`, line 505).
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    if self.pp_choice.take().is_some() {
                        // Cancelled PP pick: back to the bag, item kept.
                        self.phase = BattlePhase::BagMenu;
                        return;
                    }
                    self.phase = BattlePhase::Menu;
                    return;
                }
                // Defence in depth: the ROM's own reset points (switch-in,
                // faint, transform) keep the cursor inside the list, but a
                // moveset that shrank under a cursor the port failed to reset
                // would otherwise index out of range here.
                if slots == 0 && self.pp_choice.is_none() && input.is_just_pressed(GbButton::A) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    self.player_last_move=Some("STRUGGLE".into());
                    self.script=self.plan_turn(pokedex,chart,"STRUGGLE");
                    self.script_pos=0;self.phase=BattlePhase::Resolving{t:0};self.apply_step_text();return;
                }
                if self.move_cursor >= slots {
                    return;
                }
                if input.is_just_pressed(GbButton::A) {
                    // A's cue comes first and is unconditional (line 447) —
                    // a 0-PP pick still clicks, then the refusal prints.
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                if input.is_just_pressed(GbButton::A) && self.pp_choice.is_some() {
                    // Ether/PP-Up target pick: apply to the chosen slot via
                    // the shared effect layer, then the turn passes.
                    let item = self.pp_choice.take().unwrap();
                    let slot = self.move_cursor;
                    let outcome = crate::bag_use::finish_move_choice(
                        &item,
                        &mut self.player,
                        slot,
                        pokedex,
                    );
                    match outcome {
                        crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                            if consume && !self.bag.take(&item) {
                                return;
                            }
                            self.message = vec![
                                format!("{} used\n{}!", self.player.display_name(), item),
                                message,
                            ];
                            self.item_turn_to_enemy(pokedex);
                        }
                        crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                            let lines: Vec<String> =
                                message.split('\n').map(|l| l.to_string()).collect();
                            self.message = lines;
                            self.phase = BattlePhase::BagMenu;
                        }
                        _ => {
                            self.phase = BattlePhase::BagMenu;
                        }
                    }
                    return;
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.all_moves_unusable(pokedex,true) {
                        self.show_move_selection_page(vec![format!("{} has no",self.player.display_name()),"moves left!".into()],true);
                        return;
                    }
                    if let Some(text)=self.move_selection_refusal(pokedex,self.move_cursor) {
                        if self.player_tormented && self.player_last_move.as_ref()==Some(&self.player.moves[self.move_cursor].0) {
                            self.cancel_multi_turn(true);
                        }
                        self.show_move_selection_page(text,false);return;
                    }
                    let mv_name = if invuln_active_for(self) {
                        self.invuln_lock.clone().unwrap_or_default()
                    } else if let Some(f) = &self.forced_move {
                        f.clone()
                    } else {
                        self.player.moves[self.move_cursor].0.clone()
                    };
                    self.script = self.begin_live_turn(pokedex, chart, &mv_name,true);
                    self.script_pos = 0;
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.apply_step_text();
                }
            }
            BattlePhase::SwitchMenu => {
                self.switch_t = self.switch_t.saturating_add(1);
                // The party screen's cursor (UpdatePartySelectionSingle
                // Layout, party_menu.c): up/down walk the screen slots, the
                // ends reach the CANCEL button, and left/right jump between
                // the current mon's big box and the row the cursor came from.
                let len = self.party.len().min(6);
                let (up, down) = (
                    input.is_just_pressed(GbButton::Up),
                    input.is_just_pressed(GbButton::Down),
                );
                let (left, right) = (
                    input.is_just_pressed(GbButton::Left),
                    input.is_just_pressed(GbButton::Right),
                );
                const CANCEL: usize = 6;
                if up || down || left || right {
                    self.switch_msg = None;
                }
                if up {
                    if self.switch_cursor == 0 {
                        self.switch_cursor = CANCEL;
                    } else if self.switch_cursor == CANCEL {
                        self.switch_cursor = len.saturating_sub(1);
                    } else {
                        self.switch_cursor -= 1;
                    }
                }
                if down {
                    if self.switch_cursor == CANCEL {
                        self.switch_cursor = 0;
                    } else if self.switch_cursor + 1 < len {
                        self.switch_cursor += 1;
                    } else {
                        self.switch_cursor = CANCEL;
                    }
                }
                if right && len > 1 && self.switch_cursor == 0 {
                    self.switch_cursor = if self.switch_last_slot > 0 {
                        self.switch_last_slot.min(len - 1)
                    } else {
                        1
                    };
                }
                if left && self.switch_cursor != 0 && self.switch_cursor != CANCEL {
                    self.switch_last_slot = self.switch_cursor;
                    self.switch_cursor = 0;
                }
                if input.is_just_pressed(GbButton::B) && !self.single_required_switch && !self.single_baton_choice_pending() {
                    self.phase = BattlePhase::Menu;
                    self.switch_msg = None;
                    return;
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.switch_cursor == CANCEL {
                        if self.single_required_switch || self.single_baton_choice_pending() { return; }
                        self.phase = BattlePhase::Menu;
                        self.switch_msg = None;
                        return;
                    }
                    if let Some(mon) = self.party.get(self.switch_cursor) {
                        let name = mon.display_name().to_string();
                        // TrySwitchInPokemon's own refusals, in its order.
                        if mon.is_egg {
                            self.switch_msg = Some("An EGG can't battle!".into());
                        } else if mon.hp == 0 {
                            self.switch_msg =
                                Some(format!("{name} has no energy\nleft to battle!"));
                        } else if self.switch_cursor == 0 {
                            self.switch_msg = Some(format!("{name} is already\nin battle!"));
                        } else if let Some(refusal) = self.switch_refusal().filter(|_| !self.single_required_switch && !self.single_baton_choice_pending()) {
                            self.switch_msg = Some(refusal);
                        } else if self.single_baton_choice_pending() {
                            self.script[self.script_pos] = Step::CompleteBatonPass {player:true,slot:self.switch_cursor};
                            self.phase = BattlePhase::Resolving {t:0};
                            self.apply_step_text();
                        } else if self.single_required_switch {
                            self.single_required_switch = false;
                            self.single_pending_faints[0] = false;
                            self.single_replacement_entry = true;
                            self.switch_msg = None;
                            self.script[self.script_pos] = Step::AutoSwitchBackup { slot: self.switch_cursor };
                            self.phase = BattlePhase::Resolving { t: 0 };
                            self.apply_step_text();
                        } else {
                            // The switch is deferred into plan_turn so the
                            // foe's PURSUIT can strike the outgoing mon first
                            // (FRLG HandleAction_Switch + PURSUIT order).
                            self.switch_msg = None;
                            self.pending_switch = Some(self.switch_cursor);
                            self.phase = BattlePhase::Resolving { t: 0 };
                            self.script = self.begin_live_turn(pokedex, chart, "STRUGGLE",true);
                            self.script_pos = 0;
                            self.apply_step_text();
                        }
                    }
                }
            }
            BattlePhase::BagMenu => {
                if self.capture_capacity_refusal {
                    // Only this Single ItemUse refusal is a Bag-local
                    // PAUSE_UNTIL_PRESS. Shared BattleBag.msg also carries
                    // Double item results whose B must still return Close.
                    if input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B) {
                        self.capture_capacity_refusal=false;
                        self.bag_state.msg=None;
                    }
                    return;
                }
                // The party screen's own clock runs even when no input comes
                // (`Task_PartyMenuModifyHP` is a task): the heal's crawl.
                self.tick_item_party_hp();
                if self.item_screen_input(pokedex, input) {
                    return;
                }
                // The bag page's own walk (pockets, rows, the A menu) — the
                // same one the field bag runs; in battle its A menu offers
                // USE alone (item_menu.c:1344-1358).
                let items = pokedex.items();
                match self.bag_state.update(input, &self.bag, items) {
                    BattleBagAction::Use(name) => self.use_item(pokedex, &name),
                    BattleBagAction::Close => self.phase = BattlePhase::Menu,
                    BattleBagAction::None => {}
                }
            }
            BattlePhase::Resolving { t } => {
                let t = *t;
                if self.single_substitute_cost.as_ref().is_some_and(|p|p.phase==1) {return;}
                if self.execute_deferred_single_step(pokedex,chart) {return;}
                // The first battle's Oak page owns the frame while it is up
                // (M1014): the script sits where it is (`gBattlerControllerFuncs`
                // is `PrintOakText_InflictingDamageIsKey` for the whole page)
                // and the step's own beat only resumes once the fade back has
                // landed.
                if self.oak_page.is_some() {
                    self.tick_oak_page(input);
                    let finished = self
                        .oak_page
                        .as_ref()
                        .is_some_and(|p| p.done());
                    if finished {
                        self.oak_page = None;
                        // The step that was interrupted picks its chain up
                        // where it was: `StrikeBeat::Bar` has landed, so the
                        // next frame prints `resultmessage` the way it would
                        // have without the page.
                    }
                    self.phase = BattlePhase::Resolving { t: t + 1 };
                    return;
                }
                // The level-up box's own pages: `Cmd_drawlvlupbox` states 6
                // and 8 wait for `gMain.newKeys` — a press flips to page 2
                // (`SE_SELECT`), the next closes the box — and the script
                // only carries on afterwards. The port's 60-frame clock does
                // not apply while the box is up.
                if self.dex_info.is_some() {
                    // The page owns the frame (`Cmd_displaydexinfo` cases 0..5):
                    // the script sits on the step until the close's fade back
                    // in has landed, so "Gotcha!" and the nickname ask are one
                    // battle either side of it (M861).
                    let mut cry: Option<String> = None;
                    let mut registration: Option<String> = None;
                    let done = {
                        let info = self.dex_info.as_mut().expect("just checked");
                        if let Some(gate) = info.gate.as_mut() {
                            // This host's battle background writes complete
                            // synchronously; the gate still models the source
                            // DMA predicate and tests its busy branch.
                            let done = gate.tick(false);
                            if gate.take_registration() {
                                registration = Some(info.screen.species.clone());
                            }
                            done
                        } else {
                        // Cmd_displaydexinfo case1 checks the preceding
                        // palette active state before RegisterMonToPokedex.
                        // The same palette owner drives the visible white-out;
                        // do not let the legacy resource clock start fade-in
                        // before this source state1 has registered the mon.
                        if info.registration_pending {
                            if !info.fade.active() {
                                info.registration_pending = false;
                                registration = Some(info.screen.species.clone());
                                info.screen.t = DexRegistration::WHITE_OUT;
                            }
                            info.fade.tick();
                            false
                        } else {
                        // One `UpdatePaletteFade` call a frame, whatever the
                        // beat (`gPaletteFade.active` is checked by the frame
                        // that runs it, src/palette.c:373-389).
                        info.fade.tick();
                        match info.close {
                            None => {
                                let before = info.screen.t;
                                info.screen.t = info.screen.t.saturating_add(1);
                                // The walk is a y-unit a frame (a two-unit
                                // step every other call), so the fade back
                                // from white has to open two frames before the
                                // page's own colours arrive on `FADE_IN_END`.
                                if info.screen.t == DexRegistration::PAGE_AT - 2 {
                                    // `case 4`: `BeginNormalPaletteFade(
                                    // PALETTES_ALL, 0, 16, 0, 0xffff)` — the
                                    // page comes back out of the white.
                                    info.fade = crate::fade::PaletteFade::begin(
                                        0,
                                        16,
                                        0,
                                        crate::fade::FadeColor::White,
                                        false,
                                    );
                                }
                                let _ = before;
                                if info.screen.t == DexRegistration::CRY_AT {
                                    // `case 10`'s tail: `PlayCry_NormalNoDucking`.
                                    cry = Some(info.screen.species.clone());
                                }
                                if info.screen.ready()
                                    && (input.is_just_pressed(GbButton::A)
                                        || input.is_just_pressed(GbButton::B))
                                {
                                    info.close = Some(0);
                                    // `DoClosePokedex` case 0's own fade to
                                    // black. The capture's frames open this one
                                    // on the OBJ half (the page itself is BG,
                                    // and it dims a frame later).
                                    info.fade = crate::fade::PaletteFade::begin(
                                        0,
                                        0,
                                        16,
                                        crate::fade::FadeColor::Black,
                                        true,
                                    );
                                }
                                false
                            }
                            Some(c) => {
                                let c = c + 1;
                                info.close = Some(c);
                                // The fade's own two invisible frames: its
                                // begin (the BG pass at 16) and the OBJ pass
                                // that steps it to 14 both land under the
                                // black, so the rebuilt screen's first visible
                                // frame is `DIM + BLACK + 1` — which is where
                                // the capture's own means lift.
                                if c == DexInfo::DIM + DexInfo::BLACK - 1 {
                                    // `case 4`: `BeginNormalPaletteFade(0x1FFFF,
                                    // 0, 16, 0, RGB_BLACK)` — the rebuilt battle
                                    // comes back out of the black.
                                    info.fade = crate::fade::PaletteFade::begin(
                                        0,
                                        16,
                                        0,
                                        crate::fade::FadeColor::Black,
                                        false,
                                    );
                                }
                                c > DexInfo::CLOSE_END
                            }
                        }
                        }
                        }
                    };
                    if let Some(species) = registration {
                        // Cmd_displaydexinfo case1: FreeAllWindowBuffers is
                        // here, after fade-inactive, not at fade registration.
                        self.native_text=None;
                        self.dex_registration_request = Some(DexFlagRequest::RegisterScreen { species });
                    }
                    if let Some(species) = cry {
                        self.queue_cry(&species, firered_data::cries::CryMode::Normal, 0);
                    }
                    if done {
                        self.caught_backdrop = true;
                        self.dex_info = None;
                        self.script_pos += 1;
                        if self.script_pos >= self.script.len() {
                            self.prompt();
                            self.phase = BattlePhase::Menu;
                        } else {
                            self.phase = BattlePhase::Resolving { t: 0 };
                            self.apply_step_text();
                        }
                    } else {
                        self.phase = BattlePhase::Resolving { t: t + 1 };
                    }
                } else if let Some(up_box) = &mut self.level_box {
                    if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                        if up_box.page == 1 {
                            up_box.page = 2;
                        } else {
                            self.level_box = None;
                        }
                    }
                    self.phase = BattlePhase::Resolving { t: t + 1 };
                } else {
                    // The exp bar's crawl is not skippable: `PlayerHandleExpUpdate`
                    // leaves the exp task owning the battler, so the script sits
                    // where it is until `Task_GiveExpWithExpBar` sees −1
                    // (src/battle_controller_player.c:1092-1131), and the
                    // level-up's flash owns it until the redraw
                    // (`Task_UpdateLvlInHealthbox`). Presses still count the
                    // beat's own clock — the ROM's line waits for one — they
                    // just cannot cut either animation short.
                    //
                    // A *pass's* own beat is nothing but those animations
                    // (`Cmd_getexp` case 3 hands the battler over and takes it
                    // back when they end), so it advances as soon as they are
                    // done instead of sitting out the port's 60-frame
                    // press-wait; the ROM's print of the next line lands on
                    // that same frame.
                    let pass_beat = matches!(
                        self.script.get(self.script_pos),
                        Some(Step::ExpBar { pass: Some(p), .. }) if p.gained > 0
                    );
                    // M867: a strike's own chain runs before the beat clock —
                    // `waitanimation` (the move's anim script), then the damage
                    // beats (the victim's shake and its bar), and then
                    // `resultmessage`.  It owns the step until the result line
                    // is up; from there the ordinary beat (a press or the
                    // 60-frame clock) carries the script on.
                    let mut strike_printed = false;
                    let strike_holding = match self.strike {
                        None | Some(StrikeBeat::Printed) => false,
                        Some(StrikeBeat::SelfHitText { mut frames, is_player }) => {
                            if !self.message_typed() {
                                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                                    self.typed_frames = self.typed_cost();
                                }
                            } else {
                                frames += 1;
                            }
                            if frames >= B_WAIT_TIME_LONG {
                                let enemy = !is_player;
                                self.hit_anim = Some((10, enemy));
                                self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                                    firered_data::sfx::SE_EFFECTIVE,
                                    if is_player { crate::sfx::SOUND_PAN_ATTACKER } else { crate::sfx::SOUND_PAN_TARGET },
                                    crate::sfx::SfxSource::Battle));
                                if let Some(old) = self.hp_show[usize::from(enemy)].take() {
                                    let hp = if is_player { self.player.hp } else { self.enemy.hp };
                                    if old != hp { self.hp_anim = Some((enemy, old as i32, hp)); }
                                }
                                self.strike = Some(StrikeBeat::Bar);
                            } else {
                                self.strike = Some(StrikeBeat::SelfHitText { frames, is_player });
                            }
                            true
                        }
                        Some(StrikeBeat::PreText { frames }) => {
                            // MAGNITUDE's beats (M892).  `pause
                            // B_WAIT_TIME_SHORT` only starts counting once the
                            // attack string has finished printing (the ROM's
                            // `gBattleControllerExecFlags == 0` gate), then
                            // `printstring` puts the strength line up and
                            // `waitmessage B_WAIT_TIME_LONG` holds it — 64
                            // frames, or until a press (`Cmd_waitmessage`'s
                            // early-out).  The move's animation is created when
                            // both are through.
                            let mut frames = frames;
                            if frames < MAGNITUDE_PAUSE_FRAMES {
                                if self.message_typed() {
                                    frames += 1;
                                }
                                if frames >= MAGNITUDE_PAUSE_FRAMES {
                                    if let Some(p) = self.pending_magnitude.as_ref() {
                                        self.message = vec![p.line.clone()];
                                        self.typed_frames = self.per_char();
                                    }
                                }
                            } else {
                                frames += 1;
                            }
                            let done = frames >= MAGNITUDE_PAUSE_FRAMES + MAGNITUDE_WAIT_FRAMES
                                || (frames > MAGNITUDE_PAUSE_FRAMES
                                    && (input.is_just_pressed(GbButton::A)
                                        || input.is_just_pressed(GbButton::B)));
                            if done {
                                if let Some(p) = self.pending_magnitude.take() {
                                    self.start_move_anim(
                                        &p.move_name,
                                        p.attacker_is_player,
                                        Some(p.power),
                                    );
                                }
                                self.strike = Some(StrikeBeat::Anim);
                            } else {
                                self.strike = Some(StrikeBeat::PreText { frames });
                            }
                            true
                        }
                        Some(StrikeBeat::Anim) => {
                            // `attackanimation` is created once the attack
                            // string's printer is through (M1014; see the
                            // `Step::Attack` arm's `pending_anim`) — until then
                            // the beats hold, or the chain would walk past the
                            // animation it has not started yet. A press while
                            // the line is still printing is the ROM's
                            // `canABSpeedUpPrint`: the line finishes on the
                            // spot and the animation starts with it.
                            if let Some(pending) = self.pending_anim.clone() {
                                if !self.message_typed()
                                    && (input.is_just_pressed(GbButton::A)
                                        || input.is_just_pressed(GbButton::B))
                                {
                                    self.typed_frames = self.typed_cost();
                                    self.step_beat = t + B_WAIT_TIME_LONG;
                                }
                                if self.message_typed() {
                                    match &pending {
                                        PendingAnim::Move { name, attacker_is_player, power } => {
                                            self.start_move_anim(
                                                name,
                                                *attacker_is_player,
                                                *power,
                                            );
                                        }
                                        PendingAnim::Label {
                                            label,
                                            attacker_is_player,
                                            target_is_player,
                                            controller_behind_substitute,
                                        } => {
                                            self.start_label_anim_with_substitute_state(
                                                label,
                                                *attacker_is_player,
                                                *target_is_player,
                                                None,
                                                *controller_behind_substitute,
                                            );
                                        }
                                    }
                                    self.pending_anim = None;
                                }
                            }
                            if self.pending_anim.is_some() {
                                true
                            } else if self.move_anim.is_some() || self.single_move_controller.is_some() {
                                true
                            } else {
                                // A move without an animation script has no
                                // interpreter completion callback. It reaches
                                // the same healthbarupdate beat here.
                                if self.pending_single_damage.is_some() {
                                    if let Some(hit)=self.pending_hit.take() {self.hit_anim=Some(hit);}
                                    let victim_enemy=self.strike_show_side.unwrap_or(self.pending_single_damage.as_ref().unwrap().attacker_is_player);
                                    self.strike=Some(StrikeBeat::Hit {victim_enemy});
                                } else {
                                    if let Some(enemy)=self.strike_show_side {self.release_strike_hp(enemy);}
                                    self.strike=Some(StrikeBeat::Bar);
                                }
                                true
                            }
                        }
                        Some(StrikeBeat::Hit {victim_enemy}) => {
                            if self.hit_anim.is_some() || hp_controller_busy_at_start {true}
                            else {
                                self.release_strike_hp(victim_enemy);
                                self.strike=Some(StrikeBeat::Bar);
                                true
                            }
                        }
                        Some(StrikeBeat::Bar) => {
                            // `hitanimation`/`waitstate` (the victim's jitter)
                            // then `healthbarupdate`/`datahpupdate` (the bar —
                            // `Cmd_datahpupdate` blocks on the controller's own
                            // exec flag, so the next line waits for it).
                            if let Some((enemy, _, _)) = self.hp_anim {
                                // Which box's bar this is: the first battle's
                                // Oak hook hangs off the *foe's* own healthbar
                                // beat (M1014).
                                self.strike_bar_enemy.get_or_insert(enemy);
                            }
                            if self.hp_anim.is_some() || self.hit_anim.is_some() {
                                true
                            } else if self.pending_single_damage.is_some() && hp_controller_busy_at_start {
                                true
                            } else if self.commit_single_damage(pokedex) {
                                true
                            } else if self.foe_bar_landed()
                                && self.start_oak_page(OakPageKind::InflictingDamage)
                            {
                                // The bar has landed and this battle is the
                                // tutorial one: the ROM inserts the page
                                // *here* (`CompleteOnHealthbarDone`,
                                // src/battle_controller_opponent.c:298-311),
                                // before the `resultmessage` the script has
                                // next. The step's chain waits it out.
                                self.strike_bar_enemy = None;
                                true
                            } else {
                                self.strike_bar_enemy = None;
                                // `resultmessage`: its own line goes up here (a
                                // plain hit prints nothing, `Cmd_resultmessage`
                                // src/battle_script_commands.c:1930-2017) and
                                // the `waitmessage B_WAIT_TIME_LONG` that
                                // follows counts from *this* beat — the
                                // strike's chain is over, so the step's own
                                // clock restarts behind it (M1014).
                                match self.strike_result.take() {
                                    Some(text) => {
                                        self.show_box(text);
                                        self.step_beat =
                                            self.typed_cost() + B_WAIT_TIME_LONG;
                                    }
                                    // Multi-hit's critmessage is the next
                                    // step when present; an empty message
                                    // does not incur waitmessage64.
                                    None => self.step_beat = if self.single_multi_hit.is_some() {0}else{B_WAIT_TIME_LONG},
                                }
                                self.strike = Some(StrikeBeat::Printed);
                                strike_printed = true;
                                false
                            }
                        }
                    };
                    let animated = matches!(&self.exp_bar, Some(bar) if !bar.done)
                        || self.level_flash.is_some()
                        || (self.hp_timeline_active && self.hp_anim.is_some());
                    if strike_holding {
                        // The chain's own beats do not take presses: the ROM's
                        // `waitanimation` and the bar's `waitstate` are blocked
                        // on the battler's controller, not on `gMain.newKeys`.
                        self.phase = BattlePhase::Resolving { t: t + 1 };
                    } else if strike_printed {
                        // `resultmessage` has just landed: its line starts its
                        // own printer beat and its own wait (`waitmessage
                        // B_WAIT_TIME_LONG`).
                        self.phase = BattlePhase::Resolving { t: 0 };
                    } else if !animated
                        && self.resolving_beat_done(t, pass_beat, input)
                    {
                        self.script_pos += 1;
                        if self.script_pos >= self.script.len() {
                            self.prompt();
                            self.phase = BattlePhase::Menu;
                        } else {
                            self.phase = BattlePhase::Resolving { t: 0 };
                            self.apply_step_text();
                        }
                    } else {
                        self.phase = BattlePhase::Resolving { t: t + 1 };
                    }
                }
            }
            BattlePhase::CaughtNaming => {
                // Naming's exit only selects BattleMainCB2. This next CB1
                // performs case 3; the ordinary CB2 tail must still run, and
                // givecaughtmon remains the following script command.
                if self.finish_caught_naming() { return; }
                // CB1's case 2 observes the previous CB2's active flag.
                // Only a later frame may switch to CB2_LoadNamingScreen.
                if let Some(fade) = self.caught_naming_enter_fade.as_mut() {
                    self.caught_naming_ready = !fade.active();
                    if !self.caught_naming_ready { fade.tick(); }
                }
            }
            // `trygivecaughtmonnick`'s own YES/NO (battle_script_commands.c:
            // 9789-9850): row 0 is YES (`BattleCreateYesNoCursorAt`), A takes
            // the row, B is a NO, and both play SE_SELECT.
            BattlePhase::NicknameAsk { cursor } => {
                if self.native_nickname_command == crate::battle_text::NicknameCommand::DeclineBranch {
                    // case1 records NO; case4 branches on the following CB1.
                    // givecaughtmon is the command after that branch.
                    self.script_pos += 1;
                    self.phase = BattlePhase::Resolving { t: 0 };
                    return;
                }
                // Cmd_trygivecaughtmonnick case0 waits for controller EOS,
                // creates YES/NO and returns. Only case1 consumes fresh input.
                if !self.nickname_prompt_ready {
                    if self.native_text.as_ref().is_none_or(|text|text.complete()) {
                        use crate::battle_text::NicknameCommand;
                        match self.native_nickname_command {
                            NicknameCommand::WaitState=>self.native_nickname_command=NicknameCommand::ResetState,
                            NicknameCommand::ResetState=>self.native_nickname_command=NicknameCommand::CreateChoice,
                            NicknameCommand::CreateChoice=>{
                                self.native_nickname_command=NicknameCommand::Input;self.nickname_prompt_ready=true;
                            }
                            NicknameCommand::Input=>self.nickname_prompt_ready=true,
                            NicknameCommand::DeclineBranch=>unreachable!(),
                        }
                    }
                    return;
                }
                let mut cursor = *cursor;
                let mut cue = false;
                if input.is_just_pressed(GbButton::Up) && cursor != 0 {
                    cursor = 0;
                    cue = true;
                }
                if input.is_just_pressed(GbButton::Down) && cursor == 0 {
                    cursor = 1;
                    cue = true;
                }
                let answered = if input.is_just_pressed(GbButton::A) {
                    cue = true;
                    Some(cursor == 0)
                } else if input.is_just_pressed(GbButton::B) {
                    cue = true;
                    Some(false)
                } else {
                    None
                };
                if cue {
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                match answered {
                    Some(yes) => {
                        self.nicknaming = yes;
                        if yes {
                            let mut fade=crate::fade::FastBlackFade::begin(false);
                            // Begin took the BG pass in CB1; BattleMainCB2's
                            // UpdatePaletteFade also runs on this SAME frame.
                            fade.tick();
                            self.caught_naming_enter_fade = Some(fade);
                            self.caught_naming_ready = false;
                            self.phase = BattlePhase::CaughtNaming;
                            return;
                        }
                        self.native_nickname_command = crate::battle_text::NicknameCommand::DeclineBranch;
                    }
                    None => self.phase = BattlePhase::NicknameAsk { cursor },
                }
            }
        }
    }
}
