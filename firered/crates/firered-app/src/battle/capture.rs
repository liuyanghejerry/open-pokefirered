//! Capture for single battles and field menus.

use super::*;

mod ending;
pub(super) use ending::Ending;

/// Naming's saved CB2 returns a private caughtMonNick buffer. The following
/// BattleMainCB1 commits it; both states keep naming's black screen visible.
#[derive(Default)]
pub(super) enum NamingReturn {
    #[default]
    None,
    Pending(String),
    Committed,
}

impl NamingReturn {
    pub(super) fn returned(&self) -> bool {
        !matches!(self, Self::None)
    }
}

/// The running ball animation's choreography + SFX plan, for the
/// item-animation-frames capture (meta.json).
pub fn debug_ball_flow_meta(
    game: &crate::game::FireRedGame,
) -> (Vec<(String, u32)>, Vec<(u32, &'static str)>) {
    let Some(b) = game.battle.as_ref() else { return (Vec::new(), Vec::new()) };
    let Some(anim) = b.ball_anim.as_ref() else { return (Vec::new(), Vec::new()) };
    let choreo: Vec<(String, u32)> = anim
        .choreo
        .iter()
        .map(|p| (format!("{:?}", p.kind), p.frames))
        .collect();
    let sfx = crate::ball_anim::sfx_events(&anim.choreo)
        .into_iter()
        .map(|(f, e)| {
            let name = match e {
                crate::ball_anim::BallSfx::Throw => "SE_BALL_THROW",
                crate::ball_anim::BallSfx::Open => "SE_BALL_OPEN",
                crate::ball_anim::BallSfx::Trade => "SE_BALL_TRADE",
                crate::ball_anim::BallSfx::Bounce(n) => {
                    return (f, match n {
                        1 => "SE_BALL_BOUNCE_1",
                        2 => "SE_BALL_BOUNCE_2",
                        3 => "SE_BALL_BOUNCE_3",
                        _ => "SE_BALL_BOUNCE_4",
                    })
                }
                crate::ball_anim::BallSfx::Shake => "SE_BALL",
                crate::ball_anim::BallSfx::Caught => "MUS_CAUGHT",
            };
            (f, name)
        })
        .collect();
    (choreo, sfx)
}

/// Battle message prompt, at the last line's pen position.
pub(crate) fn draw_battle_wait_arrow(fb:&mut FrameBuffer,line:&str,row:usize,dy:i32) {
    let x=10+line.chars().map(|ch|LatinFont::code_char(ch)
        .map(|code|LatinFont::width(code) as i32).unwrap_or(8)).sum::<i32>();
    let top=122+row as i32*16+3+dy;
    let mut put=|dx:i32,dy:i32,ink:bool| {
        let (px,py)=(x+dx,top+dy);
        if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
            fb.set_pixel(px as u32,py as u32,if ink {Rgba::rgb(255,0,0)} else {Rgba::rgb(41,49,49)});
        }
    };
    for r in 0..6 {
        if r<=4 {for dx in r..=8-r {put(dx,r,true);}}
        if r>=1 {put(r-1,r,false);}
        put(9-r,r,false);
        if r>=1 {put(10-r,r,false);}
    }
}

impl Battle {

    pub fn awaiting_caught_naming(&self) -> bool {
        matches!(self.phase, BattlePhase::CaughtNaming)
            && self.caught_naming_enter_fade.is_none_or(|_| self.caught_naming_ready)
    }

    pub fn caught_naming_enter_fade(&self) -> Option<&crate::fade::FastBlackFade> {
        self.caught_naming_enter_fade.as_ref()
    }

    /// MainState_Exit returns directly to BattleMainCB2, without reshow.
    /// The naming palettes remain black until the field callback takes over.
    pub(crate) fn begin_caught_naming_return(&mut self, nickname: String) {
        assert!(
            self.awaiting_caught_naming(),
            "caught naming return requires its waiting battle command"
        );
        self.caught_naming_return = NamingReturn::Pending(nickname);
    }

    /// Cmd_trygivecaughtmonnick case 3 resumes only after the naming callback.
    pub(super) fn finish_caught_naming(&mut self) -> bool {
        if !self.awaiting_caught_naming() {
            return false;
        }
        let nickname = match &mut self.caught_naming_return {
            NamingReturn::Pending(name) => std::mem::take(name),
            _ => return false,
        };
        self.caught
            .as_mut()
            .expect("captured mon remains owned by battle")
            .nickname = nickname;
        self.nicknaming = false;
        self.caught_naming_return = NamingReturn::Committed;
        self.caught_naming_enter_fade = None;
        self.caught_naming_ready = false;
        self.script_pos += 1;
        // The naming callback showed the PC message; givecaughtmon still
        // runs, but the battle's following copy is skipped on this branch.
        self.caught_skip_pc_message = true;
        self.phase = BattlePhase::Resolving { t: 0 };
        // Case 3 only changes the instruction pointer. The next CB1, not
        // this callback's presentation tail, executes givecaughtmon.
        true
    }

    /// SuccessBallThrow increments before Gotcha; Safari is skipped by item.
    pub fn take_capture_stat_request(&mut self) -> bool {
        std::mem::take(&mut self.capture_stat_requested)
    }

    pub fn caught_delivery_uses_pc_message(&self) -> bool {
        !self.caught_skip_pc_message && self.transfer_line.is_some()
    }

    pub(crate) fn set_caught_pc_transfer_message(&mut self, text:crate::battle_text::PcTransferText) {
        if !matches!(self.script.get(self.script_pos),Some(Step::ShowText(_))) {return;}
        self.transfer_line=Some(text.text.clone());
        self.script[self.script_pos]=Step::NativePcText(text);
        self.native_message_wait=None;
        // GiveMonToPlayer is the current CB1 command. printfromtable is the
        // following CB1, and its first glyph is that callback's CB2, not this
        // Game host's already-completed printer tail.
    }

    pub fn caught_pc_page_waits_for_input(&self)->bool {
        matches!(self.script.get(self.script_pos),Some(Step::NativePcText(_)))
            && self.native_text_debug().is_some_and(|p|p["waiting_new_ab"]==true)
    }

    pub(crate) fn free_caught_naming_windows(&mut self) {
        // Cmd_trygivecaughtmonnick case2 explicitly FreeAllWindowBuffers
        // before selecting CB2_LoadNamingScreen. This is a genuine new owner.
        self.drop_native_text_windows();
    }

    pub(crate) fn reset_caught_naming_palette(&mut self) {
        if let Some(native) = &mut self.native_sendout {
            native.owner.palettes.reset_control();
        }
    }

    pub(crate) fn reset_caught_naming_sprites(&mut self) {
        if let Some(native) = &mut self.native_sendout {
            // CB2_LoadNamingScreen state3: ResetSpriteData then
            // FreeAllSpritePalettes. Reuse the source resource operations;
            // do not resurrect battle sprites when BattleMainCB2 returns.
            native.owner.reshow_reset_sprite_data();
            native.owner.reshow_free_palette_tags();
        }
    }

    pub fn caught_delivery_pending(&self) -> bool {
        self.caught_delivery_requested && !self.caught_delivered
    }

    pub fn take_caught_delivery_request(&mut self) -> Option<Mon> {
        if !self.caught_delivery_pending() { return None; }
        let caught = self.caught.clone()?;
        self.caught_delivery_requested = false;
        self.caught_delivered = true;
        Some(caught)
    }

    pub fn caught_was_delivered(&self) -> bool { self.caught_delivered }

    /// Roll already done: play the ball animation, then land the result.
    pub(super) fn start_ball_anim(
        &mut self,
        ball: String,
        outcome: firered_data::CatchOutcome,
        safari: bool,
        safari_flee: bool,
    ) {
        self.start_ball_anim_for(Pokedex::shared(),ball,outcome,safari,safari_flee)
    }
    pub(super) fn start_ball_anim_for(&mut self,dex:&Pokedex,ball:String,outcome:firered_data::CatchOutcome,safari:bool,safari_flee:bool) {
        if outcome == firered_data::CatchOutcome::Caught {
            let ball_id = dex.items().index_of(&ball)
                .and_then(|id| u8::try_from(id).ok())
                .filter(|id| (1..=12).contains(id)).unwrap_or(4);
            // Cmd_handleballthrow commits this before the ball controller
            // animation. Preserve it even when Transform has a scratch mon.
            self.enemy.pokeball = ball_id;
            self.enemy.capture_ball = ball.clone();
            if let Some(original) = self.enemy_transform_original.as_mut() {
                original.pokeball = ball_id;
                original.capture_ball = ball.clone();
            }
        }
        let (shakes, caught) = match outcome {
            firered_data::CatchOutcome::Caught => (3, true),
            firered_data::CatchOutcome::BrokeOut(n) => (n, false),
        };
        let kind = crate::ball_anim::BallKind::from_item_with_effect(&ball, self.studio_item_effects.get(&ball).and_then(Option::as_ref).or_else(|| dex.item_effect(&ball)));
        self.ball_anim = Some(crate::ball_anim::BallAnim::start(
            kind,
            shakes,
            if self.ghost_battle {
                crate::ball_anim::BallOutcome::GhostDodge
            } else if caught {
                crate::ball_anim::BallOutcome::Caught
            } else {
                crate::ball_anim::BallOutcome::BrokeFree
            },
        ));
        // `BattleScript_ThrowBall` / `BattleScript_ThrowSafariBall` print
        // `STRINGID_PLAYERUSEDITEM` = "{B_PLAYER_NAME} used\n{B_LAST_ITEM}!"
        // (data/battle_scripts_2.s:54-70, src/battle_message.c).
        let items = self.studio_items.as_deref().unwrap_or_else(|| dex.items());
        self.message = vec![format!("{} used", self.player_name), format!("{}!", items.display_name(&ball))];
        self.pending_ball = Some(PendingBall { outcome, ball, safari, safari_flee });
        // Hold the script until the animation finishes (update() gates the
        // Resolving timer on ball_anim).
        self.phase = BattlePhase::Resolving { t: 0 };
    }

    /// The ball animation landed: print the result and continue the turn
    /// (BattleScript_SuccessBallThrow / ShakeBallThrow / UseFluffyTail
    /// message flow).
    pub(super) fn finish_ball_throw(&mut self, pokedex: &Pokedex) {
        let Some(pending) = self.pending_ball.take() else {
            self.ball_anim = None;
            return;
        };
        let landed = self.ball_anim.as_ref().map(|a| (a.kind, a.frame()));
        self.ball_anim = None;
        if self.ghost_battle {
            let mut steps = vec![Step::ShowText("It dodged the thrown BALL!\nThis POKéMON can't be caught!".into())];
            steps.extend(self.live_enemy_free_hit(pokedex, action_finished::Terminal::FinishAction));
            self.play_steps(steps);
            return;
        }
        if self.old_man {
            self.old_man_caught = true;
            self.old_man_caught_ball = landed;
            self.message = vec![format!("Gotcha!\n{} was caught!", self.enemy.display_name())];
            self.typing = true; self.typed_frames = 0; self.old_man_clock = 0;
            self.phase = BattlePhase::Resolving { t: 0 };
            return;
        }
        if self.pokedude.is_some() {
            self.pending_ball_enemy_action=None;
            self.pokedude_caught_ball=landed;
            // SuccessBallThrow's POKEDUDE branch bypasses dex registration,
            // nicknaming, givecaughtmon and every real party/PC award.
            let music=firered_data::sfx::MUS_CAUGHT.to_le_bytes();
            self.play_steps(vec![Step::NativeText {string_id:268,
                text:format!("Gotcha!\n{} was caught!",self.enemy.display_name()),
                suffix:vec![0xfc,10,0xfc,11,music[0],music[1],0xfc,8,127]},
                Step::End(BattleOutcome::Caught)]);
            return;
        }
        match pending.outcome {
            firered_data::CatchOutcome::Caught => {
                self.pending_ball_enemy_action=None;
                let mut caught = self.enemy_party_mon();
                caught.capture_ball = pending.ball.clone();
                let caught_species = caught.species.clone();
                let caught_personality = caught.personality;
                self.caught = Some(caught);
                self.caught_in_safari = pending.ball == "SAFARI_BALL";
                self.capture_stat_requested = !self.caught_in_safari;
                // `BattleScript_SuccessBallThrow` (data/battle_scripts_2.s:
                // 72-95): the caught line, the new-dex line, the nickname ask,
                // then `givecaughtmon`'s own line when the mon went to the PC.
                let who = self.enemy.display_name().to_string();
                let music=firered_data::sfx::MUS_CAUGHT.to_le_bytes();
                let suffix=vec![0xfc,10,0xfc,11,music[0],music[1],0xfb];
                let mut script = vec![Step::NativeText {string_id:267,
                    text:format!("Gotcha!\n{who} was caught!"),suffix}];
                if self.caught_new_dex {
                    // Source data/battle_scripts_2.s:78: Cmd_trysetcaughtmon-
                    // dexflags writes after Gotcha, before DATA ADDED. The
                    // later registration callback intentionally writes again.
                    script.push(Step::TrySetCaughtDexFlags {
                        species: caught_species.clone(), personality: caught_personality,
                    });
                    // `sText_PkmnDataAddedToDex` (src/battle_message.c:481).
                    script.push(Step::NativeText {string_id:271,
                        text:format!("{who}'s data was\nadded to the POKéDEX."),suffix:vec![0xfb]});
                    // `displaydexinfo` (data/battle_scripts_2.s:82), between
                    // that line and the nickname ask: the page, then the
                    // battle rebuilt under it (M861).
                    script.push(Step::DexInfo { species: caught_species });
                }
                // `BattleScript_SafariNoIncGameStat` skips only the capture
                // stat (data/battle_scripts_2.s:74-76); the rest of the tail —
                // the dex line, `displaydexinfo`, the nickname ask and
                // `givecaughtmon` — runs for a SAFARI BALL like any other.
                script.push(Step::NicknameAsk);
                script.push(Step::GiveCaughtMon);
                if let Some(line) = self.transfer_line.clone() {
                    script.push(Step::ShowText(line));
                    script.push(Step::CaughtPcDone);
                }
                script.push(Step::CaughtOutcome);
                self.script = script;
                self.script_pos = 0;
                self.phase = BattlePhase::Resolving { t: 0 };
                self.apply_step_text();
            }
            firered_data::CatchOutcome::BrokeOut(shakes) => {
                if pending.safari && self.safari_ball_landed(shakes) {return;}
                // gBallEscapeStringIds (battle_message.c:470-473).
                let line = match shakes {
                    0 => "Oh, no!\nThe POKéMON broke free!",
                    1 => "Aww!\nIt appeared to be caught!",
                    2 => "Aargh!\nAlmost had it!",
                    _ => "Shoot!\nIt was so close, too!",
                };
                let mut script = vec![Step::ShowText(line.to_string())];
                if pending.safari {
                    // `BattleScript_ShakeBallThrow` (data/battle_scripts_2.s:
                    // 104-113): the last ball's break ends the visit instead —
                    // the ANNOUNCER line, `B_OUTCOME_NO_SAFARI_BALLS`, and
                    // neither the mon's action nor the flee roll.
                    if self.bag.count("SAFARI_BALL") == 0 {
                        script.push(Step::ShowText(
                            "ANNOUNCER: You're out of\nSAFARI BALLS! Game over!".into(),
                        ));
                        self.safari_no_balls = true;
                        script.push(Step::End(BattleOutcome::Ran));
                    } else {
                        // The mon's own action for the turn comes after the
                        // player's throw (`SetActionsAndBattlersTurnOrder`).
                        self.safari_mon_action(pending.safari_flee, &mut script);
                    }
                } else {
                    // Failed capture: the enemy attacks.
                    script.extend(self.live_enemy_free_hit(pokedex, action_finished::Terminal::FinishAction).drain(..));
                }
                self.script = script;
                self.script_pos = 0;
                self.phase = BattlePhase::Resolving { t: 0 };
                self.apply_step_text();
            }
        }
    }

    /// Safari Zone THROW BALL: consumes one SAFARI_BALL and rolls
    /// `Cmd_handleballthrow` with the safari catch factor standing in for the
    /// species rate (src/battle_script_commands.c:9493-9497,
    /// `sBallCatchBonuses[SAFARI_BALL] = 15`), then plays the ball's own
    /// animation (`BattleScript_ThrowSafariBall`, data/battle_scripts_2.s:68-70).
    /// `fled` is this turn's own `if_random_safari_flee` roll, spent when the
    /// wobbles land (or dropped when the ball catches).
    pub(super) fn launch_safari_ball_movie(&mut self, fled: bool) {
        // The selected Safari handler already decremented the physical ball.
        // The old capture movie remains isolated; the selected owner retains
        // its generation and resumes only from the actual landed callback.
        let outcome = self.native_ball_outcome(Pokedex::shared(), 5);
        let case=match outcome {firered_data::CatchOutcome::Caught=>4,firered_data::CatchOutcome::BrokeOut(n)=>n};
        self.start_ball_anim("SAFARI_BALL".into(), outcome, true, fled);
        if self.queue_native_capture(5,case) {self.ball_anim=None;}
    }

    /// This turn's own flee chance, in `Cmd_if_random_safari_flee`'s own
    /// integer order (src/battle_ai_script_commands.c:1713-1736): a thrown
    /// rock doubles the escape factor (cap 20), bait quarters it (floor 1),
    /// and the result is `* 5` percent. The bait branch divides *before* the
    /// multiply, so a CHANSEY (factor 9) calms to 10%, not 11%.
    pub(super) fn safari_flee_pct_now(&self) -> u32 {
        let factor = self.safari_escape_factor;
        let rate = if self.safari_rock > 0 {
            (factor * 2).min(20)
        } else if self.safari_bait > 0 {
            (factor / 4).max(1)
        } else {
            factor
        };
        rate * 5
    }

    /// The wild mon's slot in the turn — second, after the player's throw
    /// (`SetActionsAndBattlersTurnOrder`'s safari branch, src/battle_main.c:
    /// 3534-3546): `AI_CHOICE_FLEE` runs off with `B_OUTCOME_MON_FLED`
    /// (`HandleAction_Run`), otherwise it watches carefully
    /// (`HandleAction_WatchesCarefully`, :4334-4366).
    pub(super) fn safari_mon_action(&mut self, fled: bool, steps: &mut Vec<Step>) {
        if fled {
            // `sText_WildPkmnFled` (src/battle_message.c:323).
            steps.push(Step::ShowText(format!(
                "Wild {} fled!",
                self.enemy.display_name()
            )));
            steps.push(Step::End(BattleOutcome::Fled));
        } else {
            steps.push(Step::ShowText(self.safari_watch_tick()));
        }
    }

    /// `HandleAction_WatchesCarefully` (src/battle_main.c:4334-4366): tick the
    /// live counter down; a rock that expires puts the catch factor back to
    /// its base. The line is the matching `gSafariReactionStringIds` entry
    /// (src/battle_message.c:1188-1193) — "watching carefully" whenever the
    /// counter has just run out.
    pub(super) fn safari_watch_tick(&mut self) -> String {
        let reaction = if self.safari_rock > 0 {
            self.safari_rock -= 1;
            if self.safari_rock == 0 {
                self.safari_catch_factor = self.safari_catch_base;
                "watching"
            } else {
                "angry"
            }
        } else if self.safari_bait > 0 {
            self.safari_bait -= 1;
            if self.safari_bait == 0 {
                "watching"
            } else {
                "eating"
            }
        } else {
            "watching"
        };
        let mon = self.enemy.display_name().to_string();
        match reaction {
            "angry" => format!("{mon} is angry!"),
            "eating" => format!("{mon} is eating!"),
            _ => format!("{mon} is watching\ncarefully!"),
        }
    }

    pub(super) fn enemy_catch_rate(&self) -> u8 { self.enemy_catch_rate_for(Pokedex::shared()) }
    pub(super) fn enemy_catch_rate_for(&self, dex: &Pokedex) -> u8 {
        dex.species(&self.enemy.species).map(|s| s.catch_rate).unwrap_or(45)
    }

    /// Capture multiplier ×10 for the balls whose bonus depends on the
    /// battle context (Cmd_handleballthrow's ball switch; the basic four
    /// keep their items.json ball_bonus: ULTRA 20/GREAT 15/POKE 10/SAFARI
    /// 15, and LUXURY/PREMIER fall through to ×1).
    pub(super) fn conditional_ball_bonus(&self, ball: &str) -> u8 { self.conditional_ball_bonus_for(Pokedex::shared(), ball) }
    pub(super) fn conditional_ball_bonus_for(&self, dex: &Pokedex, ball: &str) -> u8 {
        let ball = dex.items().behavior_name(ball);
        match ball {
            "NET_BALL" => {
                let hit = self.enemy.type_ids.iter().any(|&t| {
                    matches!(dex.type_name(t), Some("TYPE_WATER") | Some("TYPE_BUG"))
                });
                if hit { 30 } else { 10 }
            }
            // DIVE_BALL is ×3.5 only on MAP_TYPE_UNDERWATER; FRLG has no
            // underwater maps, so the boosted branch never fires (×1).
            "NEST_BALL" => {
                if self.enemy.level < 40 {
                    (40 - self.enemy.level as u16).max(10) as u8
                } else {
                    10
                }
            }
            "REPEAT_BALL" => {
                if self.caught_species.iter().any(|s| s == &self.enemy.species) { 30 } else { 10 }
            }
            "TIMER_BALL" => {
                // gBattleResults' u8 counter saturates at255. The command
                // then assigns counter+10 to a u8 BEFORE capping at40, so
                // counter246 wraps to0 (not40). Keep that retail behavior
                // without a Rust debug overflow or restarting the counter.
                let counter = self.battle_turn.saturating_sub(1).min(255) as u8;
                counter.wrapping_add(10).min(40)
            }
            _ => 10,
        }
    }

    /// Prepare a soft-lock capture scene for the --ball screenshot mode.
    #[allow(unused)]
    /// weaken + sleep the enemy so one POKé BALL catches it.
    pub fn prepare_capture_scene(&mut self) {
        self.enemy.hp = 2;
        self.enemy_status = StatusCondition::Sleep(5);
        self.bag_state.cursor = 3; // POKE_BALL slot
        self.bag_state.pocket = 1;
        let rands = [0u32; 4];
        let outcome = firered_data::try_capture(
            127, 10, self.enemy.max_hp, self.enemy.hp, true, false, rands,
        );
        if let firered_data::CatchOutcome::Caught = outcome {
            let caught = self.enemy_party_mon();
            self.caught = Some(caught);
            self.outcome = Some(BattleOutcome::Caught);
            self.script = vec![
                Step::Attack { attacker_is_player: false, move_name: "Gotcha!".into(), damage: 0, eff_x10: 10, missed: false,
                    dyn_power: None,
                },
                Step::End(BattleOutcome::Caught),
            ];
            self.script_pos = 0;
            self.phase = BattlePhase::Resolving { t: 0 };
            self.apply_step_text();
        } else {
            self.message = vec!["Gotcha!".into(), "RATTATA was caught!".into()];
        }
    }
}
