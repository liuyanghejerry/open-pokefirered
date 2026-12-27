use super::*;

impl FireRedGame {
    /// One frame of the evolution cutscene (decomp `Task_EvolutionScene`,
    /// src/evolution_scene.c:634-1049). The ROM's frame order is
    /// `CB2_EvolutionSceneUpdate`'s (:532-539): `AnimateSprites` →
    /// `BuildOamBuffer` → `RunTextPrinters` → `UpdatePaletteFade` →
    /// `RunTasks` — the sparkle sprites move, the printer runs, the palette
    /// walk steps, and only then do the tasks (the moving background, the
    /// sparkle creators, the silhouette cycle) and the state machine itself.
    pub(super) fn tick_evolution(&mut self, input: &InputState) -> bool {
        let Some(mut ev) = self.evolution_scene.take() else {
            return false;
        };
        ev.t += 1;
        // `AnimateSprites`: the sparkle sprites' own callbacks.
        ev.anim.animate_sprites();
        // `RunTextPrinters`: the congrats line rides the battle box's printer
        // (`BattlePutTextOnWindow(…, B_WIN_MSG)`, src/evolution_scene.c:776),
        // so the beat is the shared one — a glyph every
        // `CONGRATS_FRAMES_PER_CHAR` frames and `per - 1` extra at a `\n` —
        // on top of the window's own one-frame lag (the first glyph lands a
        // frame after the window fill; docs/regression-m907 §1 measured both
        // off the ROM's frames).
        let per = CONGRATS_FRAMES_PER_CHAR;
        let total = ev.total_frames();
        if ev.phase==EVO_LEARN_MOVES && ev.learn_stage==EvolutionLearnStage::Poof && ev.learn_pause==0 {
            // sText_123Poof's five inline PAUSE 15 commands and PLAY_SE.
            let pauses=[3usize,9,11,13,15];
            if ev.learn_control<pauses.len() && ev.revealed==pauses[ev.learn_control] {
                ev.learn_pause=15;ev.learn_control+=1;
            } else if ev.learn_control==pauses.len() && ev.revealed==15 {
                self.sfx.play(firered_data::sfx::SE_BALL_BOUNCE_1);ev.learn_control+=1;
            }
        }
        if ev.typed < total && ev.learn_pause==0 {
            ev.typed += 1;
            if ev.break_wait > 0 {
                ev.break_wait -= 1;
            } else {
                ev.type_acc += 1;
                if ev.type_acc >= per {
                    ev.type_acc = 0;
                    ev.revealed += 1;
                    // `CHAR_NEWLINE`'s own re-armed counter (`line_break_frames`).
                    let line1 = ev
                        .text
                        .split('\n')
                        .next()
                        .map(|l| l.chars().count())
                        .unwrap_or(0);
                    if line1 > 0 && ev.revealed == line1 {
                        ev.break_wait += crate::game::line_break_frames(per);
                    }
                }
            }
        }
        if ev.learn_pause>0 {ev.learn_pause-=1;}
        // Summary updates palette fades after RunTasks; evolution does it before.
        let summary_callback=ev.phase==EVO_LEARN_MOVES && matches!(ev.learn_stage,
            EvolutionLearnStage::SummaryFadeInStart|EvolutionLearnStage::SummaryFadeIn|
            EvolutionLearnStage::Summary|EvolutionLearnStage::SummaryExitStart|EvolutionLearnStage::SummaryExitFade);
        let summary_loader=ev.phase==EVO_LEARN_MOVES && ev.learn_stage==EvolutionLearnStage::SummaryLoad;
        if !summary_callback && !summary_loader {ev.tick_fade();}
        // `RunTasks`: the scene's own state machine is the *first* task in the
        // pass (the ROM's `Task_EvolutionScene` sits in slot 0), so it runs
        // before the tasks it creates — `StartBgAnimation`'s two tasks and the
        // sparkle/cycle tasks all tick in the frame they are created in
        // (M878, measured against the ROM's own task data: `Task_AnimateBg`'s
        // angle is already 5 at state 5's first frame). The animation's tasks
        // run at the bottom of this function for that reason.
        // The spray's `Random()` draws are the animation's own stream — see
        // `Anim::spray_rng` (the ROM shares `gRngValue` with everything else,
        // and its state can never match the port's).
        // The cancel window (`gMain.heldKeys == B_BUTTON', EVOSTATE_WAIT_CYCLE_MON_SPRITE
        // and TASK_BIT_CAN_STOP, :652-662).
        // The National Dex gate precedes player cancellation and also applies
        // to forced evolutions. It tests the target, not the current species.
        let dex_locked=ev.phase==EVO_WAIT_CYCLE_MON
            && !self.national_dex_enabled()
            && self.pokedex.national_no(&ev.to).is_some_and(|no|no>151);
        if dex_locked || (ev.phase == EVO_WAIT_CYCLE_MON
            && !ev.force
            && ev.anim.cycle.stopped == false
            && input.raw_current()==GbButton::B.bit_mask()
            && !ev.anim.cycle.done)
        {
            ev.dex_locked=dex_locked;
            ev.cancelled=true;ev.phase=EVO_CANCEL;ev.t=0;
            ev.anim.cycle.stopped=true;
            ev.anim.bg.pause_and_black();ev.anim.bg.restore();
            // The scene returns before its switch, but later graphics tasks run.
            ev.anim.run_tasks();self.evolution_scene=Some(ev);
            return true;
        }
        match ev.phase {
            EVO_PRE_TEXT => {
                // The port's own stand-in for the ROM's party-menu page
                // ("grew to LV. N!"), before the scene's own first state.
                if ev.t > 150 {
                    ev.phase = EVO_FADE_IN;
                    ev.t = 0;
                }
            }
            EVO_FADE_IN => {
                if ev.t == 1 {
                    // `BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, RGB_BLACK)`
                    // (:667) — the battle screen fades up. Measured: the BG
                    // half leads (the port's `obj_first = false`).
                    ev.begin_fade(0, 0x10, 0, crate::fade::FadeColor::Black, PALETTES_ALL, false);
                }
                if ev.fade_done() {
                    ev.phase = EVO_INTRO_MSG;
                    ev.t = 0;
                }
            }
            EVO_INTRO_MSG => {
                if ev.t == 1 {
                    // `StringExpandPlaceholders(gStringVar4, gText_PkmnIsEvolving);
                    // BattlePutTextOnWindow(gStringVar4, B_WIN_MSG)` (:678).
                    let nickname = self.party.get(ev.idx).map(|mon| mon.display_name()).unwrap_or(&ev.from);
                    ev.text = format!("What?\n{nickname} is evolving!");
                    ev.typed = 0;
                }
                if ev.typed >= ev.text.chars().count() as u32 * CONGRATS_FRAMES_PER_CHAR {
                    ev.phase = EVO_INTRO_MON_ANIM;
                    ev.t = 0;
                }
            }
            EVO_INTRO_MON_ANIM => {
                if ev.t == 1 {
                    // `PlayCry_Normal(gTasks[taskId].tPreEvoSpecies, 0)` (:686).
                    self.sfx.cry(&ev.from, firered_data::cries::CryMode::Normal, 0);
                }
                if self.sfx.cry_finished_after(EVO_CRY_RELEASE) {
                    ev.phase = EVO_INTRO_SOUND;
                    ev.t = 0;
                }
            }
            EVO_INTRO_SOUND => {
                if ev.t == 1 {
                    // `PlaySE(MUS_EVOLUTION_INTRO)` (:693).
                    self.sfx.play(firered_data::sfx::MUS_EVOLUTION_INTRO);
                }
                if !self.sfx.se_playing_after(EVO_SE_RELEASE) {
                    ev.phase = EVO_START_MUSIC;
                    ev.t = 0;
                }
            }
            EVO_START_MUSIC => {
                if ev.t == 1 {
                    // `PlayNewMapMusic(MUS_EVOLUTION)` and the dip to black
                    // over the terrain's own three banks (:701-703).
                    self.sfx.bgm(firered_data::sfx::MUS_EVOLUTION);
                    ev.begin_fade(4, 0, 0x10, crate::fade::FadeColor::Black, PALETTES_TERRAIN, false);
                }
                if ev.fade_done() {
                    ev.phase = EVO_BG_AND_SPIRAL;
                    ev.t = 0;
                }
            }
            EVO_BG_AND_SPIRAL => {
                if ev.t == 1 {
                    // `StartBgAnimation(FALSE)` + `EvolutionSparkles_SpiralUpward(17)`
                    // (:709-711); the spiral's own init fades the two mon
                    // palettes to white (`BeginNormalPaletteFade(3 << 17, 10, 0, 16,
                    // RGB_WHITE)`, evolution_graphics.c:273). The background's
                    // own two tasks start *here* (M878) — the port used to run
                    // them from the scene's first frame.
                    ev.anim.bg.start_bg();
                    ev.anim.start_spiral();
                    ev.begin_fade(10, 0, 16, crate::fade::FadeColor::White, PALETTES_MON_OBJ, false);
                    self.sfx.play(SE_M_MEGA_KICK);
                }
                if !ev.anim.spiral_running {
                    ev.phase = EVO_SPARKLE_ARC;
                    ev.t = 0;
                }
            }
            EVO_SPARKLE_ARC => {
                if ev.t == 1 {
                    // `EvolutionSparkles_ArcDown()` (:719) — its init also
                    // resets the cycle's polling timer to 1.
                    ev.anim.start_arc();
                    self.sfx.play(SE_M_BUBBLE_BEAM2);
                }
                if !ev.anim.arc_running {
                    ev.phase = EVO_CYCLE_MON;
                    ev.t = 0;
                }
            }
            EVO_CYCLE_MON => {
                if ev.t == 1 {
                    // `CycleEvolutionMonSprite(...)` (:725).
                    ev.anim.start_cycle();
                    ev.phase = EVO_WAIT_CYCLE_MON;
                    ev.t = 0;
                }
            }
            EVO_WAIT_CYCLE_MON => {
                // `if (--sEvoStructPtr->delayTimer == 0) { delayTimer = 3; if
                // (!gTasks[sEvoGraphicsTaskId].isActive) tState++; }` (:730-735):
                // the task is polled every third frame.
                if ev.t % 3 == 0 && ev.anim.cycle.done {
                    ev.phase = EVO_SPARKLE_CIRCLE;
                    ev.t = 0;
                }
            }
            EVO_SPARKLE_CIRCLE => {
                if ev.t == 1 {
                    // `sEvoGraphicsTaskId = EvolutionSparkles_CircleInward();
                    // tState++` (:737-740).
                    ev.anim.start_circle();
                    ev.phase = EVO_SPARKLE_SPRAY;
                    ev.t = 0;
                }
            }
            EVO_SPARKLE_SPRAY => {
                // `if (!gTasks[sEvoGraphicsTaskId].isActive)` (:742-746): the
                // circle's task has to finish before the spray starts.
                if !ev.anim.circle_running {
                    // `EvolutionSparkles_SprayAndFlash(postEvoSpecies)`: the
                    // walk stops, the bank goes black, the terrain's faded
                    // palettes are restored and the flash starts
                    // (`evolution_graphics.c:395-404`).
                    ev.anim.start_spray();
                    ev.anim.bg.pause_and_black();
                    ev.begin_fade(0, 0, 16, crate::fade::FadeColor::White, PALETTES_FLASH_OUT, false);
                    self.sfx.play(SE_M_PETAL_DANCE);
                    ev.phase = EVO_EVO_SOUND;
                    ev.t = 0;
                }
            }
            EVO_EVO_SOUND => {
                // `if (!gTasks[sEvoGraphicsTaskId].isActive) { PlaySE(SE_EXP);
                // tState++ }` (:748-754): the spray's own twice-a-frame
                // palette walk is what ends it.
                if ev.anim.spray.t == 32
                    && ev.fade.as_ref().map(|(_, m)| *m != PALETTES_FLASH_IN).unwrap_or(false)
                {
                    // `BeginNormalPaletteFade(0xFFFF0F1C, 16, 16, 0, RGB_WHITE)`
                    // (`EvoTask_CreatePostEvoSparklesSet2`'s case 32).
                    ev.begin_fade(16, 16, 0, crate::fade::FadeColor::White, PALETTES_FLASH_IN, false);
                }
                if !ev.anim.spray_running {
                    self.sfx.play(firered_data::sfx::SE_EXP);
                    ev.phase = EVO_RESTORE_SCREEN;
                    ev.t = 0;
                }
            }
            EVO_RESTORE_SCREEN => {
                // `if (IsSEPlaying())` (:756) — the decomp's own gate is "the
                // SE has *started*" (the frame after `EVOSTATE_EVO_SOUND` fired
                // it), not "has ended": the restore is what stops the music.
                if ev.t >= 1 && self.sfx.se_busy_until().is_some() {
                    // `m4aMPlayAllStop()` (:758): the music stops (the theme
                    // is replaced by the new form's cry, silence in between)
                    // and any SE still sounding is cut.
                    self.sfx.bgm(firered_data::sfx::MUS_NONE);
                    self.sfx.stop_se(firered_data::sfx::SE_EXP);
                    ev.anim.bg.restore();
                    ev.begin_fade(0, 0x10, 0, crate::fade::FadeColor::Black, PALETTES_TERRAIN, false);
                    ev.phase = EVO_EVO_MON_ANIM;
                    ev.t = 0;
                }
            }
            EVO_EVO_MON_ANIM => {
                if ev.t == 1 {
                    // `PlayCry_Normal(postEvoSpecies, 0)` (:768).
                    self.sfx.cry(&ev.to, firered_data::cries::CryMode::Normal, 0);
                }
                if self.sfx.cry_finished_after(EVO_CRY_RELEASE) {
                    ev.phase = EVO_SET_MON_EVOLVED;
                    ev.t = 0;
                }
            }
            EVO_SET_MON_EVOLVED => {
                if ev.t == 1 {
                    self.finish_evolution_swap(&mut ev);
                }
                // The page's own press-wait (`\p`), with the port's
                // auto-confirm so scripted runs proceed.
                if ev.congrats_waiting()
                    && (input.is_just_pressed(GbButton::A) || ev.t > 2000)
                {
                    ev.phase = EVO_LEARN_MOVES;
                    ev.t = 0;
                }
            }
            EVO_LEARN_MOVES => {
                if ev.t==1 {
                    self.enable_help_for_current_playback();
                    let growth=firered_data::Growth::load();
                    if let Some(mon)=self.party.get(ev.idx) {
                        for name in growth.moves_at_exact_level(&mon.species,mon.level) {
                            self.pending_learns.push((ev.idx,name));
                        }
                    }
                    self.try_next_evolution_move(&mut ev);
                } else if self.pending_learns.is_empty() {
                    ev.phase=EVO_END;ev.t=0;
                } else {
                    self.update_evolution_learn_prompt(&mut ev,input);
                }
            }
            EVO_CANCEL => {
                if ev.anim.cycle.done {
                    self.sfx.stop_all();
                    ev.begin_fade(0,16,0,crate::fade::FadeColor::White,
                        PALETTES_MON_OBJ|PALETTES_TERRAIN,false);
                    ev.phase=EVO_CANCEL_MON_ANIM;ev.t=0;
                }
            }
            EVO_CANCEL_MON_ANIM => {
                if ev.fade_done() {
                    self.sfx.cry(&ev.from,firered_data::cries::CryMode::Normal,0);
                    ev.phase=EVO_CANCEL_MSG;ev.t=0;
                }
            }
            EVO_CANCEL_MSG => {
                if self.sfx.cry_finished_after(EVO_CRY_RELEASE) {
                    let nick=self.party.get(ev.idx).map(|m|m.display_name()).unwrap_or(&ev.from);
                    ev.text=if ev.dex_locked {"……?".into()} else {format!("Huh? {nick}\nstopped evolving!")};
                    ev.typed=0;ev.revealed=0;ev.type_acc=CONGRATS_FRAMES_PER_CHAR.saturating_sub(1);
                    ev.break_wait=0;ev.phase=EVO_CANCEL_TEXT;ev.t=0;
                }
            }
            EVO_CANCEL_TEXT => {
                if ev.typed>=ev.total_frames()
                    && (input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B)) {
                    self.enable_help_for_current_playback();
                    ev.phase=EVO_END;ev.t=0;
                }
            }
            EVO_END => {
                if ev.t == 1 {
                    // `BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10,
                    // RGB_BLACK)` (:813) and the field comes back.
                    ev.begin_fade(0, 0, 0x10, crate::fade::FadeColor::Black, PALETTES_ALL, false);
                }
                if ev.fade_done() {
                    if !ev.learn_music_restored {self.sfx.stop_map_music();self.play_special_map_music();}
                    self.create_shedinja_after_evolution(&ev);
                    return false;
                }
            }
            _ => return false,
        }
        // The animation's own tasks run last in the pass (the ROM's
        // `RunTasks` order): the moving background, the sparkle creators and
        // the silhouette cycle, all ticking in the frame their creator ran.
        ev.anim.run_tasks();
        if summary_callback {ev.tick_fade();}
        if ev.phase==EVO_LEARN_MOVES {
            if let Some(menu)=self.menu.as_mut().filter(|m|m.state==crate::battle::MenuState::Summary) {
                menu.summary_palette_fade=ev.fade.as_ref().map(|(f,_)|*f);
            }
        }
        self.evolution_scene = Some(ev);
        true
    }

    /// CreateShedinja runs at EVOSTATE_END only on successful evolution.
    pub(super) fn create_shedinja_after_evolution(&mut self, ev: &EvolutionScene) {
        if ev.cancelled || ev.from!="NINCADA" || ev.to!="NINJASK" || self.party.len()>=6 {return;}
        let Some(body)=self.party.get(ev.idx).filter(|m|m.species=="NINJASK") else {return;};
        let mut shed=body.clone();
        firered_data::Growth::load().evolve_to(&mut shed,&self.pokedex,"SHEDINJA");
        shed.nickname=if shed.language==1 {"ヌケニン".into()} else {String::new()};
        shed.held_item=None;shed.champion_ribbon=false;shed.ribbons=Default::default();shed.status=None;shed.mail=None;
        // CreateShedinja clears markings after copying the evolved mon.
        // Pokerus remains part of that copy (evolution_scene.c:550-585).
        shed.markings=0;
        self.dex_catch_with_personality("SHEDINJA",shed.personality);
        self.party.push(shed);
    }

    /// `EVOSTATE_SET_MON_EVOLVED`'s own work (:772-785): the species swap, the
    /// dex, the stat, the fanfare and the "Congratulations!" page. The scene's
    /// learn step follows the completed page (`MonTryLearningNewMove`, :787).
    pub(super) fn finish_evolution_swap(&mut self, ev: &mut EvolutionScene) {
        let (idx, to) = (ev.idx, ev.to.clone());
        let growth = self.pokedex.growth();
        // The page names the mon by the nickname it had *before* the swap:
        // `StringCopy_Nickname(gStringVar1, name)` is read when the scene opens
        // (:255), and `EvolutionRenameMon` (:781) may rewrite the nickname
        // during the swap itself.
        let nick = self
            .party
            .get(idx)
            .map(|m| m.display_name().to_string())
            .unwrap_or_else(|| ev.from.clone());
        if let Some(mon)=self.party.get_mut(idx) {
            growth.evolve_to(mon,&self.pokedex,&to);
        }
        let personality = self.party.get(idx).map(|m| m.personality).unwrap_or(0);
        self.dex_catch_with_personality(&to,personality);
        // `IncrementGameStat(GAME_STAT_EVOLVED_POKEMON)` rides the species swap
        // itself (:784).
        self.game_stats.increment("GAME_STAT_EVOLVED_POKEMON");
        if let Some(item) = ev.consume_item.clone() {
            self.bag.take(&item);
        }
        // The "evolved!" fanfare (:777) — the new form's cry was already
        // played by `EVOSTATE_EVO_MON_ANIM`.
        self.sfx.fanfare(firered_data::sfx::MUS_EVOLVED);
        ev.congrats = format!("Congratulations! Your {}\nevolved into {}!", nick, to);
        ev.text = ev.congrats.clone();
        ev.typed = 0;
        // The beat's own arming: the window fill is this frame's work, so the
        // first glyph lands on the next one (`type_acc` starts a frame short of
        // `per`), and the `\n`'s counter starts clean.
        ev.revealed = 0;
        ev.type_acc = CONGRATS_FRAMES_PER_CHAR.saturating_sub(1);
        ev.break_wait = 0;

    }

    /// MonTryLearningNewMove scans one current-level row per callback;
    /// a free slot gets the move now, its learned page starts next callback.
    pub(super) fn try_next_evolution_move(&mut self,ev:&mut EvolutionScene) {
        ev.learn_stage=EvolutionLearnStage::TryNext;
        let Some((who,name))=self.pending_learns.first().cloned() else {return;};
        if self.party.get(who).is_none() {self.pending_learns.remove(0);return;}
        // StopMapMusic + Overworld_PlaySpecialMapMusic coalesce into the
        // selected song in MapMusicMain after this callback (sound.c:73).
        self.sfx.stop_map_music();self.play_special_map_music();ev.learn_music_restored=true;
        let mon=&mut self.party[who];
        if mon.moves.iter().any(|(n,_)|n==&name) {
            self.pending_learns.remove(0);
        } else if mon.moves.len()<4 {
            mon.moves.push((name.clone(),self.pokedex.move_(&name).map(|m|m.pp).unwrap_or(0)));
            ev.learn_stage=EvolutionLearnStage::StartLearned;
        } else {self.begin_evolution_learn_page(ev,EvolutionLearnStage::Intro1);}
    }

    pub(super) fn begin_evolution_learn_page(&self,ev:&mut EvolutionScene,stage:EvolutionLearnStage) {
        let Some((who,name))=self.pending_learns.first() else {return;};
        let nick=self.party.get(*who).map(|m|m.display_name()).unwrap_or("");
        let mv=crate::battle::move_label(name);
        ev.learn_stage=stage;ev.learn_cursor=0;
        ev.learn_pause=if matches!(stage,EvolutionLearnStage::StopText|EvolutionLearnStage::Poof) {32} else {0};
        ev.learn_control=0;
        ev.text=match stage {
            EvolutionLearnStage::Intro1=>format!("{nick} is trying to\nlearn {mv}."),
            EvolutionLearnStage::Intro2=>format!("But, {nick} can't learn\nmore than four moves."),
            EvolutionLearnStage::DeleteText=>format!("Delete a move to make\nroom for {mv}?"),
            EvolutionLearnStage::StopText=>format!("Stop learning\n{mv}?"),
            EvolutionLearnStage::Skipped=>format!("{nick} did not learn\n{mv}."),
            EvolutionLearnStage::HmWarning=>"HM moves can't be\nforgotten now.".into(),
            EvolutionLearnStage::Poof=>"1, 2, and… … … Poof!".into(),
            EvolutionLearnStage::Forgot=>format!("{nick} forgot\n{}.",crate::battle::move_label(&ev.learn_forgot)),
            EvolutionLearnStage::And=>"And…".into(),
            EvolutionLearnStage::Learned=>format!("{nick} learned\n{mv}!"),
            _=>return,
        };
        ev.typed=0;ev.revealed=0;ev.type_acc=CONGRATS_FRAMES_PER_CHAR.saturating_sub(1);
        ev.break_wait=0;
    }

    pub(super) fn update_evolution_learn_prompt(&mut self,ev:&mut EvolutionScene,input:&InputState) {
        use EvolutionLearnStage::*;
        let printed=ev.typed>=ev.total_frames();
        let press=input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B);
        match ev.learn_stage {
            Intro1|Intro2|Skipped if printed && press=> {
                self.sfx.play(firered_data::sfx::SE_SELECT);
                match ev.learn_stage {
                    Intro1=>self.begin_evolution_learn_page(ev,Intro2),
                    Intro2=>self.begin_evolution_learn_page(ev,DeleteText),
                    Skipped=> {
                        self.pending_learns.remove(0);
                        ev.learn_stage=TryNext;
                    }
                    _=>{}
                }
            }
            DeleteText|StopText if printed=> {
                ev.learn_stage=if ev.learn_stage==DeleteText {DeleteChoice} else {StopChoice};
                ev.learn_cursor=0;
            }
            DeleteChoice|StopChoice=> {
                if input.is_just_pressed(GbButton::Up)&&ev.learn_cursor!=0 {
                    ev.learn_cursor=0;self.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::Down)&&ev.learn_cursor==0 {
                    ev.learn_cursor=1;self.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if press {
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    let yes=input.is_just_pressed(GbButton::A)&&!input.is_just_pressed(GbButton::B)&&ev.learn_cursor==0;
                    match (ev.learn_stage,yes) {
                        (DeleteChoice,true)=> {
                            ev.begin_fade(0,0,16,crate::fade::FadeColor::Black,PALETTES_ALL,false);
                            ev.learn_stage=SummaryFadeOut;
                        }
                        (DeleteChoice,false)=>self.begin_evolution_learn_page(ev,StopText),
                        (StopChoice,true)=>self.begin_evolution_learn_page(ev,Skipped),
                        (StopChoice,false)=>self.begin_evolution_learn_page(ev,Intro1),
                        _=>{}
                    }
                }
            }
            Poof|Forgot if printed && press && self.sfx.se_busy_until().is_none()=> {
                match ev.learn_stage {
                    Poof=>self.begin_evolution_learn_page(ev,Forgot),
                    Forgot=>self.begin_evolution_learn_page(ev,And),
                    _=>{}
                }
            }
            And|Learned if printed && self.sfx.se_busy_until().is_none()=> {
                match ev.learn_stage {
                    And=> {
                        self.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
                        self.begin_evolution_learn_page(ev,Learned);
                    }
                    Learned=> {ev.learn_stage=Next;ev.learn_wait=64;}
                    _=>{}
                }
            }
            Next if self.sfx.se_busy_until().is_none()=> {
                ev.learn_wait=ev.learn_wait.saturating_sub(1);
                if ev.learn_wait==0 {
                    self.pending_learns.remove(0);
                    ev.learn_stage=TryNext;
                }
            }
            TryNext=>self.try_next_evolution_move(ev),
            StartLearned if self.sfx.se_busy_until().is_none()=> {
                self.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
                self.begin_evolution_learn_page(ev,Learned);
            }
            // MVSTATE_RETRY_AFTER_HM returns straight to SHOW_MOVE_SELECT;
            // keep the move queued and wait one callback before reopening.
            HmWarning if printed && press && self.sfx.se_busy_until().is_none()=> {
                self.sfx.play(firered_data::sfx::SE_SELECT);
                ev.learn_stage=RetrySummary;
            }
            RetrySummary=>self.begin_evolution_summary_load(ev),
            SummaryFadeOut if ev.fade_done()=>self.begin_evolution_summary_load(ev),
            SummaryLoad=> {
                // CB2_SetUpPSS: each top-level and nested setup step owns a callback.
                let last=match ev.summary_setup {3=>7,4=>9,6=>3,_=>0};
                if ev.summary_substep<last {ev.summary_substep+=1;} else {
                    ev.summary_setup+=1;ev.summary_substep=0;
                    if ev.summary_setup==17 {ev.learn_stage=SummaryFadeInStart;}
                }
            }
            SummaryFadeInStart=> {
                ev.begin_fade(0,16,0,crate::fade::FadeColor::Black,PALETTES_ALL,false);
                ev.learn_stage=SummaryFadeIn;
            }
            SummaryFadeIn if ev.fade_done()=> {
                if let Some(mon)=self.party.get(ev.idx).filter(|m|firered_data::cries::summary_mode(m).is_some()) {
                    let mode=firered_data::cries::mode_for_mon(mon);
                    self.sfx.cry(&mon.species,mode,0);
                }
                if let Some(menu)=self.menu.as_mut() {menu.swallow_input=0;}
                ev.learn_stage=Summary;
            }
            SummaryExitStart=> {
                ev.begin_fade(0,0,16,crate::fade::FadeColor::Black,PALETTES_ALL,false);
                ev.learn_stage=SummaryExitFade;
            }
            SummaryExitFade if ev.fade_done()=> {
                // External selection ownership leaves this resource cleanup
                // to the evolution callback, before restoring its graphics.
                self.sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(true));
                self.menu=None;ev.learn_stage=SummaryReturnLoad;
            }
            SummaryReturnLoad=> {
                // CB2_EvolutionSceneLoadGraphics is one callback, then the
                // still-live HANDLE_MOVE_SELECT task waits for the fade-in.
                ev.text.clear();ev.typed=0;ev.revealed=0;ev.break_wait=0;
                ev.begin_fade(0,16,0,crate::fade::FadeColor::Black,PALETTES_ALL,false);
                ev.learn_stage=SummaryReturnFade;
            }
            SummaryReturnFade if ev.fade_done()=>self.finish_evolution_summary_answer(ev),
            Summary=>self.update_evolution_move_summary(ev,input),
            _=>{}
        }
    }

    /// The summary returns to the still-live evolution task, never the field.
    pub(super) fn update_evolution_move_summary(&mut self,ev:&mut EvolutionScene,input:&InputState) {
        let party_refs:Vec<_>=self.party.iter().collect();
        let held:Vec<_>=self.party.iter().map(|m|m.held_item.is_some()).collect();
        let Some(menu)=self.menu.as_mut() else {return;};
        let previous_warning=menu.summary_hm_warning;
        menu.update(input,&self.bag,&self.items,&self.dex_seen,&self.dex_caught,
            self.story_flags.iter().any(|f|f=="got_pokedex"),self.party.len(),
            &held,&party_refs,self.registered_item.as_deref(),self.got_bike,&mut self.sfx);
        let request=menu.request.take();
        let answer=match request {
            Some(crate::battle::MenuAction::LearnMove(mon,slot))=>Some((mon,Some(slot))),
            Some(crate::battle::MenuAction::SkipLearn(mon))=>Some((mon,None)),
            _=>None,
        };
        if let Some(answer)=answer {
            ev.summary_answer=Some(answer);ev.learn_stage=EvolutionLearnStage::SummaryExitStart;
            if let Some(menu)=self.menu.as_mut() {
                menu.summary_hm_warning=previous_warning;
                menu.state=crate::battle::MenuState::Summary;
                let (who,name)=self.pending_learns[0].clone();
                menu.move_select=Some(crate::battle::MoveSelect {target:who,name,item:None,purpose:crate::battle::MovePurpose::Learn});
            }
        }
        if self.pending_learns.is_empty() {self.menu=None;}
    }

    pub(super) fn begin_evolution_summary_load(&mut self,ev:&mut EvolutionScene) {
        let (who,name)=self.pending_learns[0].clone();self.enter_learn_move_summary(who,name);
        // The still-live evolution task owns setup, fade, cry and return.
        // Replace the unticked ordinary selection lifecycle before loading.
        if let Some(menu)=self.menu.as_mut() {menu.begin_move_selection(true);}
        ev.summary_setup=0;ev.summary_substep=0;ev.learn_stage=EvolutionLearnStage::SummaryLoad;
        ev.begin_fade(0,16,16,crate::fade::FadeColor::Black,PALETTES_ALL,false);
    }

    pub(super) fn finish_evolution_summary_answer(&mut self,ev:&mut EvolutionScene) {
        let Some((mon,slot))=ev.summary_answer.take() else {return;};
        if let Some(slot)=slot {
            let (_,name)=self.pending_learns[0].clone();
            ev.learn_forgot=self.party.get(mon).and_then(|m|m.moves.get(slot)).map(|m|m.0.clone()).unwrap_or_default();
            if crate::bag_use::is_hm_move_name(&ev.learn_forgot) {
                self.begin_evolution_learn_page(ev,EvolutionLearnStage::HmWarning);
            } else {
                let _ = self.write_learn_move(mon, &name, slot);
                self.begin_evolution_learn_page(ev,EvolutionLearnStage::Poof);
            }
        } else {self.begin_evolution_learn_page(ev,EvolutionLearnStage::StopText);}
    }

    /// Render the evolution cutscene.
    ///
    /// The states before the scene's own background (the port's pre-text page,
    /// the fade-up, the "What? … is evolving!" page) show the battle screen the
    /// ROM opens on: BG3's terrain, the old form's front picture at (88, 32)
    /// and the message box. From `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL` the
    /// moving background takes BG1/BG2 (blended 8/8), the two silhouettes
    /// scale against each other and the sparkle sprites fly; `EVOSTATE_RESTORE_SCREEN`
    /// puts the terrain back with the new form.
    pub(super) fn draw_evolution(&self, fb: &mut FrameBuffer, ev: &EvolutionScene) {
        if ev.phase == EVO_PRE_TEXT {
            // The port's own leading page (the Rare Candy's line): the white
            // wash the ROM's own scene never shows.
            let white = Rgba::rgb(0xF8, 0xF8, 0xF8);
            fb.clear(white);
            let icons = self.pokedex.preview_icons_ref().unwrap_or(&self.icons);
            if let Some(icon) = icons.front_for(&ev.from, 0) {
                crate::evolution::draw_silhouette(fb, &icon, 88, 40, 0x100);
            }
            let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
            let border = Rgba::rgb(0x40, 0x40, 0x40);
            let ink = Rgba::rgb(0x58, 0x58, 0x58);
            crate::battle::draw_panel(fb, 0, SCREEN_H - 48, SCREEN_W, 48, panel, border);
            let text = ev
                .pre_text
                .clone()
                .unwrap_or_else(|| format!("What?\n{} is evolving!", ev.from));
            for (li, line) in text.lines().enumerate() {
                crate::battle::draw_text(fb, 8, SCREEN_H - 40 + li as i32 * 14, line, ink);
            }
            return;
        }
        let spin = (EVO_BG_AND_SPIRAL..=EVO_SPARKLE_SPRAY).contains(&ev.phase);
        let restored = ev.phase >= EVO_RESTORE_SCREEN && !ev.cancelled;
        // BG3: the terrain, at the scene's own scroll (M863's asset). While
        // the moving background is up it is still there, under BG1/BG2 and
        // their blend.
        self.draw_evolution_terrain(fb, ev);
        if spin {
            ev.anim.bg.draw(fb);
        }
        // The mon sprites: the old form during the intro, both during the
        // cycle (white silhouettes), the new form from the restore on.
        let icons = self.pokedex.preview_icons_ref().unwrap_or(&self.icons);
        match ev.phase {
            EVO_FADE_IN | EVO_INTRO_MSG | EVO_INTRO_MON_ANIM | EVO_INTRO_SOUND | EVO_START_MUSIC => {
                if let Some(icon) = icons.front_for(&ev.from, 0) {
                    crate::evolution::draw_mon(fb, &icon, 88, 32, 0x100, self.fade_color(ev), ev.obj_coeff(1));
                }
            }
            EVO_BG_AND_SPIRAL | EVO_SPARKLE_ARC | EVO_CYCLE_MON | EVO_WAIT_CYCLE_MON
            | EVO_SPARKLE_CIRCLE | EVO_SPARKLE_SPRAY | EVO_CANCEL => {
                // The sparkles first (their subpriority sits under the mons'),
                // then the two silhouettes: the ROM loads an all-white palette
                // into the two OBJ banks, so both are white shapes whose sizes
                // the cycle walks apart.
                ev.anim.draw_sparkles(fb);
                if !ev.anim.cycle_started {
                    // Before `CycleEvolutionMonSprite` the new form's sprite is
                    // still `invisible = TRUE` (:287): the old form is alone on
                    // screen, full size (M878).
                    if let Some(icon) = icons.front_for(&ev.from, 0) {
                        crate::evolution::draw_silhouette(fb, &icon, 88, 32, 0x100);
                    }
                } else if !ev.anim.cycle.done {
                    if ev.anim.cycle.pre_visible {
                        if let Some(icon) = icons.front_for(&ev.from, 0) {
                            crate::evolution::draw_silhouette(
                                fb,
                                &icon,
                                88,
                                32,
                                ev.anim.cycle.pre_matrix(),
                            );
                        }
                    }
                    if ev.anim.cycle.post_visible {
                        if let Some(icon) = icons.front_for(&ev.to, 0) {
                            crate::evolution::draw_silhouette(
                                fb,
                                &icon,
                                88,
                                32,
                                ev.anim.cycle.post_matrix(),
                            );
                        }
                    }
                } else if let Some(icon) = icons.front_for(if ev.cancelled {&ev.from} else {&ev.to}, 0) {
                    // `PreEvoInvisible_PostEvoVisible_KillTask`: the new form
                    // takes the screen at its own size (`affineMode = OFF`).
                    crate::evolution::draw_silhouette(fb, &icon, 88, 32, 0x100);
                }
            }
            _ => {
                let species = if restored { ev.to.as_str() } else { ev.from.as_str() };
                if let Some(icon) = icons.front_for(species, 0) {
                    let palette = if restored { 2 } else { 1 };
                    crate::evolution::draw_mon(fb, &icon, 88, 32, 0x100, self.fade_color(ev), ev.obj_coeff(palette));
                }
            }
        }
        // BG0: the message box, over everything the background layers drew.
        self.draw_evolution_box(fb, ev);
        if ev.phase==EVO_LEARN_MOVES && matches!(ev.learn_stage,
            EvolutionLearnStage::DeleteChoice|EvolutionLearnStage::StopChoice) {
            crate::battle::draw_battle_yes_no_choice(fb,ev.learn_cursor,|c|c);
        }
    }

    /// BG3 for the scene: the plain terrain at the cutscene's own scroll, mixed
    /// by the BG coefficient of the terrain's three palettes (BG palettes 2, 3
    /// and 4 — the ones every fade in the scene names together).
    pub(super) fn draw_evolution_terrain(&self, fb: &mut FrameBuffer, ev: &EvolutionScene) {
        let bg = ev.bg_coeff(2);
        #[cfg(target_os = "none")]
        {
            let terrain = firered_data::battle_bg::evolution_terrain_packed();
            for y in 0..SCREEN_H as usize {
                for x in 0..SCREEN_W as usize {
                    let c_px = terrain.rgba_at(y * SCREEN_W as usize + x);
                    if c_px[3] == 0 {
                        continue;
                    }
                    let c = Rgba::new(c_px[0], c_px[1], c_px[2], 255);
                    fb.set_pixel(x as u32, y as u32, crate::fade::blend_rgb(c, self.fade_color(ev), bg));
                }
            }
        }
        #[cfg(not(target_os = "none"))]
        {
            let terrain = firered_data::battle_bg::evolution_terrain();
            for y in 0..SCREEN_H as usize {
                for x in 0..SCREEN_W as usize {
                    let i = (y * SCREEN_W as usize + x) * 4;
                    if terrain[i + 3] == 0 {
                        continue;
                    }
                    let c = Rgba::new(terrain[i], terrain[i + 1], terrain[i + 2], 255);
                    fb.set_pixel(x as u32, y as u32, crate::fade::blend_rgb(c, self.fade_color(ev), bg));
                }
            }
        }
    }

    /// The fade's own blend colour (`gPaletteFade.blendColor`).
    pub(super) fn fade_color(&self, ev: &EvolutionScene) -> crate::fade::FadeColor {
        ev.fade
            .as_ref()
            .map(|(f, _)| f.color())
            .unwrap_or(crate::fade::FadeColor::Black)
    }

    /// BG0: the scene's message box with the page's own line (the ROM prints
    /// both through `BattlePutTextOnWindow(…, B_WIN_MSG)`).
    pub(super) fn draw_evolution_box(&self, fb: &mut FrameBuffer, ev: &EvolutionScene) {
        use firered_data::battle_bg::{
            textbox_color, TEXTBOX_INK, TEXTBOX_INK_SHADOW,
        };
        let bg = ev.bg_coeff(0);
        let color = self.fade_color(ev);
        #[cfg(target_os = "none")]
        {
            let frame = firered_data::battle_bg::textbox_frame_packed();
            for py in 0..SCREEN_H as usize {
                for px in 0..SCREEN_W as usize {
                    let c_px = frame.rgba_at(py * SCREEN_W as usize + px);
                    if c_px[3] == 0 {
                        continue;
                    }
                    let c = Rgba::new(c_px[0], c_px[1], c_px[2], 255);
                    fb.set_pixel(px as u32, py as u32, crate::fade::blend_rgb(c, color, bg));
                }
            }
        }
        #[cfg(not(target_os = "none"))]
        {
            let frame = firered_data::battle_bg::textbox_frame();
            for py in 0..SCREEN_H as usize {
                for px in 0..SCREEN_W as usize {
                    let i = (py * SCREEN_W as usize + px) * 4;
                    if frame[i + 3] == 0 {
                        continue;
                    }
                    let c = Rgba::new(frame[i], frame[i + 1], frame[i + 2], 255);
                    fb.set_pixel(px as u32, py as u32, crate::fade::blend_rgb(c, color, bg));
                }
            }
        }
        let ink_c = textbox_color(TEXTBOX_INK);
        let shadow_c = textbox_color(TEXTBOX_INK_SHADOW);
        let ink = crate::fade::blend_rgb(Rgba::new(ink_c[0], ink_c[1], ink_c[2], 255), color, bg);
        let shadow =
            crate::fade::blend_rgb(Rgba::new(shadow_c[0], shadow_c[1], shadow_c[2], 255), color, bg);
        let shown = ev.page_text();
        let lines: Vec<&str> = ev.text.split('\n').collect();
        let mut budget = ev.revealed();
        for (i, line) in lines.iter().take(2).enumerate() {
            let chars = line.chars().count();
            let visible: String = if budget >= chars {
                line.chars().collect()
            } else {
                line.chars().take(budget).collect()
            };
            crate::battle::draw_text_shadow_ls(
                fb,
                10,
                122 + i as i32 * 16,
                &visible,
                ink,
                shadow,
                0,
            );
            budget = budget.saturating_sub(chars);
        }
        let _ = shown;
        // `TextPrinterWaitWithDownArrow`: the 9x5 triangle one pixel right of
        // the last line's glyphs, bobbing 0/-1/0/+1 on nine-frame phases once
        // the printer is parked.
        if ev.congrats_waiting() || (ev.phase==EVO_CANCEL_TEXT && ev.typed>=ev.total_frames()) || (ev.phase==EVO_LEARN_MOVES
            && matches!(ev.learn_stage,EvolutionLearnStage::Intro1|EvolutionLearnStage::Intro2|EvolutionLearnStage::Skipped|EvolutionLearnStage::HmWarning|EvolutionLearnStage::Poof|EvolutionLearnStage::Forgot|EvolutionLearnStage::And|EvolutionLearnStage::Learned)
            && ev.typed>=ev.total_frames()) {
            let typed = ev.text.chars().count() as u32 * CONGRATS_FRAMES_PER_CHAR;
            let line = lines.last().copied().unwrap_or("");
            let mut pen_x = 10;
            for ch in line.chars() {
                if let Some(code) = firered_data::LatinFont::code_char(ch) {
                    pen_x += firered_data::LatinFont::width(code) as i32;
                } else {
                    pen_x += 8;
                }
            }
            // The bob's own clock is the state's (`congrats_waiting` has
            // already established `t >= typed + 8`).
            let dy = [0i32, -1, 0, 1][((ev.t.saturating_sub(typed + 8)) / 9 % 4) as usize];
            let top = 122 + (lines.len().min(2) as i32 - 1) * 16 + 3 + dy;
            let mut put = |dx: i32, dy: i32, arrow: bool| {
                let (px, py) = (pen_x + dx, top + dy);
                if (0..SCREEN_W as i32).contains(&px) && (0..SCREEN_H as i32).contains(&py) {
                    let c = if arrow {
                        Rgba::new(255, 0, 0, 255)
                    } else {
                        Rgba::new(41, 49, 49, 255)
                    };
                    let c = crate::fade::blend_rgb(c, color, bg);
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
                    put(10 - r, r, false);
                }
            }
        }
    }


    /// The field special starts Task_EggHatch; loader state 4 owns the mon.
    pub(super) fn start_egg_hatch(&mut self, idx: usize) {
        let Some(mon) = self.party.get(idx) else {
            return;
        };
        let species = mon.species.clone();
        self.help.disable();
        let flow = self.begin_egg_hatch_field_task();
        self.egg_hatch = Some(Box::new(EggHatchScene {
            flow,
            idx,
            species,
            phase: 0,
            t: 0,
            palette: None,
            video: Default::default(),
            bgm_counter: None,
            message: None,
            egg_visible: false,
            egg: EggSprite {
                cb: 6,
                data0: 0,
                data1: 0,
                data2: 0,
                x2: 0,
                anim: 0,
            },
            shards: Vec::new(),
            shard_vel: 0,
            mon_visible: false,
            mon_t: 0,
            mon_y: 70,
            mon_y2: 0,
            choice_cursor: 0,
            naming: None,
        }));
    }

    /// CB2_EggHatch_1, then RunTasks / RunTextPrinters / AnimateSprites /
    /// UpdatePaletteFade. Predicates observe the previous callback's tail.
    pub(super) fn tick_egg_hatch(&mut self, input: &InputState) -> bool {
        use crate::fade::FadeColor;
        let Some(mut sc) = self.egg_hatch.take() else {
            return false;
        };
        match sc.phase {
            0 => {
                sc.begin_palette(0, 16, 0, FadeColor::Black);
                sc.egg_visible = true;
                sc.bgm_counter = Some(0);
                sc.phase = 1;
            }
            1 => {
                if !sc.palette.as_ref().is_some_and(|p| p.active()) {
                    sc.t = 0;
                    sc.phase = 2;
                }
            }
            2 => {
                sc.t += 1;
                if sc.t > 30 {
                    sc.phase = 3;
                    sc.egg.cb = 0;
                }
            }
            3 => {
                if sc.egg.cb == 6 {
                    self.sfx
                        .cry(&sc.species, firered_data::cries::CryMode::Normal, 0);
                    sc.phase = 4;
                }
            }
            4 => {
                if self.sfx.script_cry_finished() {
                    sc.phase = 5;
                }
            }
            5 => {
                self.hatch_print_message(&mut sc, "gText_HatchedFromEgg", 3, true);
                self.sfx.fanfare(firered_data::sfx::MUS_EVOLVED);
                sc.phase = 6;
            }
            6 | 7 => {
                if !self.sfx.fanfare_task_active() {
                    sc.phase += 1;
                }
            }
            8 => {
                self.hatch_print_message(&mut sc, "gText_NickHatchPrompt", 2, false);
                sc.phase = 9;
            }
            9 => {
                if sc.message.as_ref().is_some_and(|m| !m.active()) {
                    sc.choice_cursor = 0;
                    sc.phase = 10;
                }
            }
            10 => {
                // Menu_ProcessInputNoWrapAround: fresh A, B, UP, DOWN in
                // that order; UP on YES and DOWN on NO do not wrap or beep.
                if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    if sc.choice_cursor == 0 {
                        let mon = &self.party[sc.idx];
                        self.script_strings[2] = mon.display_name().to_owned();
                        sc.naming = Some(Box::new(crate::naming_screen::NamingScreen::new_mon_nickname(mon)));
                        sc.flow = super::egg_hatch_flow::Flow::Naming;
                    } else {
                        sc.phase = 11;
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    sc.phase = 11;
                } else if input.is_just_pressed(GbButton::Up) {
                    if sc.choice_cursor > 0 {
                        self.sfx.play(firered_data::sfx::SE_SELECT);
                        sc.choice_cursor = 0;
                    }
                } else if input.is_just_pressed(GbButton::Down) && sc.choice_cursor == 0 {
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    sc.choice_cursor = 1;
                }
            }
            11 => {
                sc.begin_palette(0, 0, 16, FadeColor::Black);
                sc.phase = 12;
            }
            12 => {
                if !sc.palette.as_ref().is_some_and(|p| p.active()) {
                    self.begin_egg_hatch_return(&mut sc);
                }
            }
            _ => unreachable!("CB2_EggHatch_1 state {}", sc.phase),
        }
        // Task_EggHatchPlayBGM runs on its creation frame, at priority 5.
        if let Some(counter) = sc.bgm_counter {
            match counter {
                0 => self.sfx.stop_map_music(),
                1 => {
                    self.sfx.bgm(firered_data::sfx::MUS_EVOLUTION_INTRO);
                }
                61 => {
                    self.sfx.bgm(firered_data::sfx::MUS_EVOLUTION);
                }
                _ => {}
            }
            sc.bgm_counter = (counter <= 60).then_some(counter + 1);
        }
        if let Some(message) = &mut sc.message {
            message
                .run(input, self.sfx.se_busy_until().is_some())
                .expect("original hatch message printer");
        }
        // Loader creates the mon in slot 0, then the egg in slot 1. Mon's
        // affine callback therefore precedes Egg_5's StartSpriteAffineAnim.
        if sc.mon_visible {
            sc.mon_t += 1;
        }
        self.step_egg_sprite(&mut sc);
        step_egg_shards(&mut sc);
        if let Some(palette) = &mut sc.palette {
            palette.tick();
        }
        self.egg_hatch = Some(sc);
        true
    }

    fn hatch_print_message(&mut self, sc: &mut EggHatchScene, label: &str, y: u8, instant: bool) {
        self.script_strings[0] = self.party[sc.idx].display_name().to_string();
        let context = self
            .script_field_text_context()
            .expect("hatch name buffers");
        let raw = firered_data::field_text_native::line(label, &context)
            .expect("original hatch message resource");
        sc.message = Some(
            crate::mail_message::MailMessage::hatch(
                raw,
                y,
                instant,
                self.native_text_flags(),
                sc.message.as_ref(),
            )
            .expect("original hatch window/printer policy"),
        );
    }

    /// Original SpriteCB_Egg_0..5, in AnimateSprites order. The flash waits
    /// for the actual palette owner before the shell vanishes or cry starts.
    pub(super) fn step_egg_sprite(&mut self, sc: &mut EggHatchScene) {
        use crate::fade::FadeColor;
        match sc.egg.cb {
            0 => {
                sc.egg.data0 += 1;
                if sc.egg.data0 > 20 {
                    sc.egg.cb = 1;
                    sc.egg.data0 = 0;
                } else {
                    sc.egg.data1 = sc.egg.data1.wrapping_add(20);
                    sc.egg.x2 = crate::battle::sin_scaled(sc.egg.data1, 1);
                    if sc.egg.data0 == 15 {
                        self.sfx.play(firered_data::sfx::SE_BALL);
                        sc.egg.anim = 1;
                        spawn_egg_shard(sc, &mut self.rng);
                    }
                }
            }
            1 | 2 => {
                sc.egg.data2 += 1;
                if sc.egg.data2 > 30 {
                    sc.egg.data0 += 1;
                    if sc.egg.data0 > if sc.egg.cb == 1 { 20 } else { 38 } {
                        let previous = sc.egg.cb;
                        sc.egg.cb += 1;
                        sc.egg.data0 = 0;
                        if previous == 1 {
                            sc.egg.data2 = 0;
                        } else {
                            sc.mon_y2 = i32::from(
                                firered_data::battle_bg::mon_coords(&sc.species).0.front_y,
                            );
                        }
                    } else {
                        sc.egg.data1 = sc.egg.data1.wrapping_add(20);
                        sc.egg.x2 = crate::battle::sin_scaled(sc.egg.data1, 2);
                        if sc.egg.data0 == 15 {
                            self.sfx.play(firered_data::sfx::SE_BALL);
                            sc.egg.anim = 2;
                            if sc.egg.cb == 2 {
                                spawn_egg_shard(sc, &mut self.rng);
                                spawn_egg_shard(sc, &mut self.rng);
                            }
                        }
                        if sc.egg.cb == 2 && sc.egg.data0 == 30 {
                            self.sfx.play(firered_data::sfx::SE_BALL);
                        }
                    }
                }
            }
            3 => {
                sc.egg.data0 += 1;
                if sc.egg.data0 > 50 {
                    sc.egg.cb = 4;
                    sc.egg.data0 = 0;
                }
            }
            4 => {
                if sc.egg.data0 == 0 {
                    sc.begin_palette(-1, 0, 16, FadeColor::White);
                }
                if sc.egg.data0 < 4 {
                    for _ in 0..4 {
                        spawn_egg_shard(sc, &mut self.rng);
                    }
                }
                sc.egg.data0 += 1;
                if !sc.palette.as_ref().is_some_and(|p| p.active()) {
                    self.sfx.play(firered_data::sfx::SE_EGG_HATCH);
                    sc.egg_visible = false;
                    sc.egg.cb = 5;
                    sc.egg.data0 = 0;
                }
            }
            5 => {
                if sc.egg.data0 == 0 {
                    sc.mon_visible = true;
                    sc.mon_t = 0;
                }
                if sc.egg.data0 == 8 {
                    sc.begin_palette(-1, 16, 0, FadeColor::White);
                }
                if sc.egg.data0 <= 9 {
                    sc.mon_y -= 1;
                }
                if sc.egg.data0 > 40 {
                    sc.egg.cb = 6;
                }
                sc.egg.data0 += 1;
            }
            _ => {}
        }
    }
}
