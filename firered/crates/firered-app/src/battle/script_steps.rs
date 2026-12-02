//! Script steps for single battles and field menus.

use super::*;

impl Battle {

    pub(super) fn apply_step_text(&mut self) {
        // Metadata shares the following visible beat and consumes no input or
        // message time. Values are snapshots, independent of settled turn HP.
        while let Some(step)=self.script.get(self.script_pos).cloned() {
            match step {
                Step::EnemyDisplay{mon,status,reset_hp}=>{
                    self.enemy_display=Some((mon,status));
                    if reset_hp {
                        self.hp_show[1]=None;self.hp_hold_recoil[1]=false;self.faint_hidden[1]=false;
                        self.strike_hp_target[1]=None;
                        if self.hp_native.as_ref().is_some_and(|(enemy,_)|*enemy) { self.hp_native=None; }
                        if self.hp_anim.is_some_and(|(enemy,_,_)|enemy){self.hp_anim=None;}
                        if self.legacy_strike_hp_target.is_some_and(|(enemy,_)|enemy){self.legacy_strike_hp_target=None;}
                    }
                }
                Step::HoldHp{enemy,hp}=>{
                    self.hp_timeline_active=true;
                    self.hp_show[usize::from(enemy)]=Some(hp);
                    self.hp_hold_recoil[usize::from(enemy)]=false;
                }
                Step::StrikeHp{enemy,before,after}=>{
                    self.hp_timeline_active=true;
                    self.hp_show[usize::from(enemy)]=Some(before);
                    self.legacy_strike_hp_target=Some((enemy,after));
                }
                Step::ChangeHp{enemy,before,after}=>{
                    self.hp_timeline_active=true;
                    self.hp_show[usize::from(enemy)]=Some(after);
                    if before!=after {self.hp_anim=Some((enemy,before as i32,after));}
                }
                Step::AttackStringComplete=>{self.next_attack_printed=true;}
                Step::AnimationDamage(damage)=>{self.next_animation_damage=Some(damage);}
                _=>break,
            }
            self.script_pos+=1;
        }
        if self.script_pos >= self.script.len() {
            return;
        }
        if matches!(self.script[self.script_pos], Step::GiveCaughtMon | Step::CaughtPcDone | Step::CaughtOutcome) {
            // Capture commands run one at a time in the following CB1, never
            // recursively in the preceding opcode's presentation callback.
            return;
        }
        if self.pokedude_intercept_step() {return;}
        if let Step::SingleTransform {player} = self.script[self.script_pos] {
            self.start_single_transform(player);return;
        }
        if let Step::SingleWeather(effect) = self.script[self.script_pos].clone() {
            self.start_single_weather(*effect);
            return;
        }
        if matches!(self.script[self.script_pos],Step::SingleShiftOffer {..}|Step::SingleShiftSwitch {..}|Step::ResetSingleSentMons {..}|Step::SingleUseNext|Step::SingleSpikesFaint {..}|Step::SingleSpikesReplacements {..}|Step::SingleReplacementMoveEnd|Step::SingleReplacementDefrost|Step::SingleReplacementChoice|Step::SingleReplacementVisible|Step::SingleReplacementHistory|Step::SingleReplacementAttackerItem|Step::SingleMoveEndItems|Step::SingleChangedItems|Step::SingleTryTrick {..}|Step::SingleItemData(_)|Step::SingleItemAnimation {..}|Step::SingleItemText {..}|Step::SingleHeldItemAnimation|Step::SingleHeldItemReturn|Step::SingleSwitchTail|Step::EndSingleSwitch|Step::SingleImmunityScan|Step::SingleSynchronize {..}|Step::SingleGhostTurn {..}|Step::SingleStatusEffect|Step::SingleStatusAnimation|Step::SingleStatusReturn|Step::SingleContact|Step::SingleContactReturn|Step::SingleMirrorMoveEnd|Step::CancelSingleRemainingActions|Step::RecordSingleSwitchHp {..}|Step::PrintSingleSwitchOut {..}|Step::ReplaceSingleFainted {..}|Step::ChooseBatonPass {..}|Step::CompleteBatonPass {..}|Step::ForceSingleSwitch {..}|Step::FinishSingleForcedExit|Step::FinishSingleForcedEntry {..}|Step::ExecuteSingleAction {..}|Step::ExecuteSingleTryFinishSlot {..}|Step::FinishPlayerItemAction {..}|Step::ResumeCalledAction(_)|Step::FinishChosenAction(_)|Step::TryFinishSingleAction|Step::SingleFaintReplacements {..}|Step::SingleReplacementEntry {..}|Step::SingleEntryEffects {..}|Step::SingleInitialEntry {..}|Step::SingleForecast|Step::FinishSingleAction|Step::ExecutePursuitSingle {..}|Step::ExecutePlayerSwitch {..}|Step::ExecuteEnemySwitch {..}|Step::ExecuteTrainerItem {..}|Step::ApplySinglePostHit|Step::AdvanceSingleMultiHit|Step::FinishSubstituteMove(_)|Step::ApplySinglePreFaint|Step::ApplySingleTryFaint|Step::ApplySingleMoveEnd|Step::ApplySingleDefrost|Step::ApplySingleDamageTail|Step::FinishSingleTurn|Step::RollKickCrash {..}|Step::ApplyKickCrash {..}|Step::ApplySingleFutureDamage {..}|Step::FinishSingleFutureAttack {..}|Step::AdvanceSingleEndTurn {..}|Step::TrySingleResidualFaint {..}|Step::FinishSinglePerish {..}|Step::ExecuteSingleRun|Step::ExecutePlayerRun|Step::SingleRunFailure {..}|Step::SingleSelectionRefusal(_)) {return;}
        // The box's own line a step hands the printer (M1014): every message
        // the ROM puts up goes through `BattlePutTextOnWindow` →
        // `AddTextPrinter`, so a step's line types out like any other. The
        // compare at the end of this function starts the printer on the
        // frame the line lands — the ROM's own first character is drawn in
        // the frame the window's graphic is written (measured frame by frame
        // off the lab rival battle, docs/regression-m1014 §1).
        let box_before = self.message.clone();
        self.learn_page = None;
        if !matches!(self.script.get(self.script_pos),Some(Step::NativeText {..}|Step::PrintAndWait {..}|Step::TrainerPrize(_)|Step::NativePcText(_)|Step::NicknameAsk|Step::TrySetCaughtDexFlags {..}|Step::DexInfo {..}|Step::GiveCaughtMon|Step::End(_))) {self.native_text=None;}
        let who = |is_player: bool, b: &Battle| {
            if is_player {
                b.player.display_name().to_string()
            } else {
                format!("{}{}",if b.is_trainer{"Foe "}else{"Wild "},b.displayed_enemy().display_name())
            }
        };
        let raw_step = self.script[self.script_pos].clone();
        let caller_animation=matches!(raw_step,Step::CallerAnimation{..});
        let step=match raw_step {
            Step::CallerAnimation{player,move_name,..}=>Step::Attack{attacker_is_player:player,move_name,damage:0,eff_x10:10,missed:false,dyn_power:None},
            other=>other,
        };
        // A new step means the last strike's chain is over (the attack step is
        // the only one that sets them, and the script only gets here once that
        // chain has landed — M867's `strike`).
        self.strike = None;
        self.strike_result = None;
        // The exp strip belongs to the gain's own beats: every other step
        // hands it back to the live record — the ROM redraws the whole
        // healthbox on a switch, a send-out and whenever another element
        // changes, and a bench mon's award has no bar of its own (`pass: None`
        // beats count for nothing here). Two things keep it: the beat that is
        // on screen, and a bar the gain has banked but not yet reached the beat
        // of (`ExpBar::bank` — the record is already settled, M824, while the
        // ROM's strip still shows the pass's own start under the faint's
        // lines). Both only while a bar beat is really still to come, so a
        // plan that never reaches its beats cannot leave one stuck up.
        let beats_ahead = self.script[self.script_pos..]
            .iter()
            .any(|s| matches!(s, Step::ExpBar { pass: Some(_), .. }));
        let keeps_bar = beats_ahead
            && (matches!(step, Step::ExpBar { pass: Some(_), .. })
                || self.exp_bar.as_ref().is_some_and(ExpBar::armed));
        if !keeps_bar {
            self.exp_bar = None;
        }
        match &step {
            Step::ChooseSingleShift => {
                self.single_action_owner.actor(0); // setatktoplayer0, even on later cancel
                self.switch_cursor = 0;
                self.switch_t = 0;
                self.switch_msg = None;
                self.phase = BattlePhase::SwitchMenu;
                self.open_single_party();
                return;
            },
            Step::ChooseSingleReplacement => {
                self.single_required_switch = true;
                self.switch_cursor = self.party.iter().position(|m| m.hp > 0 && !m.is_egg).unwrap_or(0);
                self.switch_t = 0;
                self.switch_msg = None;
                self.phase = BattlePhase::SwitchMenu;
                self.open_single_party();
                return;
            },
            Step::EnemyDisplay{..}|Step::HoldHp{..}|Step::StrikeHp{..}|Step::ChangeHp{..}|Step::AttackStringComplete|Step::AnimationDamage(_)=>unreachable!("metadata consumed above"),
            Step::TrySetCaughtDexFlags { species, personality } => {
                self.dex_registration_request = Some(DexFlagRequest::CaughtOnly {
                    species: species.clone(), personality: *personality,
                });
                self.script_pos += 1;
                self.apply_step_text();
                return;
            }
            Step::ArmSingleMoveHeal(prepared)=> {
                self.single_move_heal=Some((**prepared).clone());
                self.strike=None;self.pending_hit=None;self.hit_anim=None;self.dash_anim=None;
                self.pending_anim=None;
                let target=usize::from(!prepared.target);
                self.strike_hp_target[target]=None;self.hp_hold_recoil[target]=false;
                self.hp_show[target]=None;self.strike_show_side=None;
            }
            Step::ArmSinglePresent(prepared)=> {
                self.strike=None;self.pending_hit=None;self.hit_anim=None;self.dash_anim=None;
                self.pending_anim=None;self.strike_hp_target=[None;2];
                self.hp_hold_recoil=[false;2];self.hp_show=[None;2];self.strike_show_side=None;
                self.single_present=Some(prepared.clone());self.present_trace=None;
            }
            Step::ArmSingleDamage(prepared)=> {
                let side=usize::from(prepared.attacker_is_player);
                self.hp_show[side]=Some(if side==1 {self.enemy.hp}else{self.player.hp});
                self.strike_hp_target[side]=Some(prepared.preview_hp);
                self.pending_single_damage=Some(prepared.clone());
                self.script_pos+=1;self.apply_step_text();return;
            },
            Step::SingleShiftOffer {..}|Step::SingleShiftSwitch {..}|Step::ResetSingleSentMons {..}|Step::SingleUseNext|Step::SingleSpikesFaint {..}|Step::SingleSpikesReplacements {..}|Step::SingleReplacementMoveEnd|Step::SingleReplacementDefrost|Step::SingleReplacementChoice|Step::SingleReplacementVisible|Step::SingleReplacementHistory|Step::SingleReplacementAttackerItem|Step::SingleMoveEndItems|Step::SingleChangedItems|Step::SingleTryTrick {..}|Step::SingleItemData(_)|Step::SingleItemAnimation {..}|Step::SingleItemText {..}|Step::SingleHeldItemAnimation|Step::SingleHeldItemReturn|Step::SingleSwitchTail|Step::EndSingleSwitch|Step::SingleImmunityScan|Step::SingleSynchronize {..}|Step::SingleGhostTurn {..}|Step::SingleStatusEffect|Step::SingleStatusAnimation|Step::SingleStatusReturn|Step::SingleContact|Step::SingleContactReturn|Step::SingleMirrorMoveEnd|Step::CancelSingleRemainingActions|Step::RecordSingleSwitchHp {..}|Step::PrintSingleSwitchOut {..}|Step::ReplaceSingleFainted {..}|Step::ChooseBatonPass {..}|Step::CompleteBatonPass {..}|Step::ForceSingleSwitch {..}|Step::FinishSingleForcedExit|Step::FinishSingleForcedEntry {..}|Step::ExecuteSingleAction {..}|Step::ExecuteSingleTryFinishSlot {..}|Step::FinishPlayerItemAction {..}|Step::ResumeCalledAction(_)|Step::FinishChosenAction(_)|Step::TryFinishSingleAction|Step::SingleFaintReplacements {..}|Step::SingleReplacementEntry {..}|Step::SingleEntryEffects {..}|Step::SingleInitialEntry {..}|Step::SingleForecast|Step::FinishSingleAction|Step::ExecutePursuitSingle {..}|Step::ExecutePlayerSwitch {..}|Step::ExecuteEnemySwitch {..}|Step::ExecuteTrainerItem {..}|Step::ApplySinglePostHit|Step::AdvanceSingleMultiHit|Step::FinishSubstituteMove(_)|Step::ApplySinglePreFaint|Step::ApplySingleTryFaint|Step::ApplySingleMoveEnd|Step::ApplySingleDefrost|Step::ApplySingleDamageTail|Step::FinishSingleTurn|Step::RollKickCrash {..}|Step::ApplyKickCrash {..}|Step::ApplySingleFutureDamage {..}|Step::FinishSingleFutureAttack {..}|Step::AdvanceSingleEndTurn {..}|Step::TrySingleResidualFaint {..}|Step::FinishSinglePerish {..}|Step::ExecuteSingleRun|Step::ExecutePlayerRun|Step::SingleRunFailure {..}|Step::SingleSelectionRefusal(_)=>unreachable!("deferred handler expanded before presentation"),
            Step::SingleWeather(_)|Step::SingleTransform {..}=>unreachable!("picture script admitted above"),
            Step::CallerAnimation{..}=>unreachable!("caller animation normalized before presentation"),
            Step::WildVictoryMusic => {
                if self.player.hp!=0 && self.pokedude.is_none() {
                    self.start_victory_music(firered_data::sfx::MUS_VICTORY_WILD);
                }
                self.script_pos+=1;
                self.apply_step_text();
                return;
            }
            Step::ArmSubstituteCost {player,start,cost}=>{
                self.single_substitute_cost=Some(SingleSubstituteCost {player:*player,start:*start,cost:*cost,phase:0,pause:0,failure:None});
                self.script_pos+=1;self.apply_step_text();return;
            }
            Step::SubstituteRefusal {player,already}=>{
                let name=if *player {self.player.display_name().to_string()}else{self.foe_name()};
                self.message=vec![format!("{name} used"),"SUBSTITUTE!".into()];
                self.single_substitute_cost=Some(SingleSubstituteCost {player:*player,start:if *player {self.player.hp}else{self.enemy.hp},cost:0,phase:4,pause:0,failure:Some(*already)});
            }
            Step::ExplosionHpZero { is_player } => {
                self.hp_show[usize::from(!*is_player)] = Some(0);
                self.strike_hp_target[usize::from(!*is_player)] = None;
                self.hp_hold_recoil[usize::from(!*is_player)] = false;
            }
            Step::DexInfo { species } => {
                // `case 0` starts the fade on this frame (it still shows the
                // battle it was started over) and case 1 starts the page: the
                // box goes empty under the page, which is what the ROM's own
                // screen carries by then (M861).
                self.dex_info = DexInfo::for_species_in(species, &self.studio_habitats);
                if !self.national_dex_enabled
                    && firered_data::Pokedex::shared().national_no(species).is_some_and(|number| number > 151)
                {
                    if let Some(info) = self.dex_info.as_mut() {
                        info.registration_pending = false;
                        info.gate = Some(crate::pokedex_registration_gate::RegistrationGate::new(false));
                    }
                }
                self.message = Vec::new();
            }
            Step::Immobile { is_player, reason } => {
                self.message = vec![who(*is_player, self), format!("{}!", reason)];
            }
            Step::SelfHit { is_player, damage: _ } => {
                self.message = vec!["It hurt itself in its".into(), "confusion!".into()];
                self.typing = true;
                self.typed_frames = self.per_char();
                self.pending_anim = None;
                self.pending_hit = None;
                self.move_anim = None;
                self.strike_result = None;
                self.strike = Some(StrikeBeat::SelfHitText { frames: 0, is_player: *is_player });
            }
            Step::PlannedAttackResult { sound_eff } => {
                self.next_attack_result_sound = Some(*sound_eff);
                self.script_pos += 1;
                self.apply_step_text();
                return;
            }
            Step::Attack { attacker_is_player, move_name, damage, eff_x10, missed, dyn_power }
            | Step::MultiAttack { attacker_is_player, move_name, damage, eff_x10, missed, dyn_power, .. } => {
                if let Some((before_hp, after_hp)) = Self::multi_attack_display_endpoints(&self.script, self.script_pos).filter(|_| self.pending_single_damage.is_none()) {
                    for side in 0..2 {
                        let actor = side == usize::from(!*attacker_is_player);
                        let changed = before_hp[side] != after_hp[side];
                        self.hp_show[side] = Some(before_hp[side]);
                        self.strike_hp_target[side] = (!actor || changed).then_some(after_hp[side]);
                        self.hp_hold_recoil[side] = actor && changed;
                    }
                }
                let power = dyn_power.map(|p| p.power);
                let skip = *missed || *eff_x10 == 0
                    || !crate::move_anim::move_animation_enabled(self.anim_on, move_name);
                let sound_effectiveness = self.next_attack_result_sound.unwrap_or(*eff_x10);
                let animation = if skip {
                    let hit_sound = (!*missed && *eff_x10 != 0).then_some((sound_effectiveness, *attacker_is_player));
                    PendingAnim::Pause { hit_sound }
                } else {
                    PendingAnim::Move { name: move_name.clone(), attacker_is_player: *attacker_is_player, power }
                };
                // MAGNITUDE's script prints `STRINGID_MAGNITUDESTRENGTH`
                // ("MAGNITUDE {n}!") between the attack string and the hit
                // chain (`BattleScript_EffectMagnitude`,
                // data/battle_scripts_1.s:1679-1688: `attackstring` →
                // `magnitudedamagecalculation` → `pause B_WAIT_TIME_SHORT` →
                // `printstring` → `waitmessage B_WAIT_TIME_LONG` →
                // `BattleScript_HitsAll…`).  Those beats run first; the
                // animation is created only once they are through, so the box
                // shows the strength line for the whole animation.
                let strength = dyn_power.and_then(|p| p.magnitude);
                // The line this strike's own `attackstring` prints — it goes up
                // *first*, and the animation waits for it (below; M1014).
                let name = if *attacker_is_player {
                    self.player.display_name().to_string()
                } else {
                    format!("{}{}",if self.is_trainer{"Foe "}else{"Wild "},self.displayed_enemy().display_name())
                };
                self.last_attack_is_player = *attacker_is_player;
                if std::mem::take(&mut self.next_attack_printed) {
                    self.typing=false;self.typed_frames=self.typed_cost();
                } else if caller_animation {
                    self.typing=false;
                } else if matches!(step, Step::MultiAttack { first: false, .. }) {
                    self.message.clear(); self.typing = false; self.typed_frames = 0;
                } else if self.script_pos > 0 && matches!(self.script[self.script_pos - 1], Step::ExplosionHpZero { .. }) {
                    self.message = vec![format!("{} used", name), format!("{}!", self.move_label(move_name))];
                    self.typing = false; self.typed_frames = self.typed_cost();
                } else {
                    self.message = vec![format!("{} used", name), format!("{}!", self.move_label(move_name))];
                    self.typing = true; self.typed_frames = self.per_char();
                }
                self.strike = Some(StrikeBeat::Anim);
                let scripted = if let Some(n) = strength {
                    // The animation waits for the beats: `StrikeBeat::PreText`
                    // owns the step until they are through and creates it then.
                    self.pending_magnitude = Some(PendingMagnitude {
                        line: format!("MAGNITUDE {n}!"),
                        animation,
                    });
                    self.strike = Some(StrikeBeat::PreText { frames: 0 });
                    true
                } else if self.message_typed() {
                    // The line is already up (a message-less attack, or one
                    // whose text the player fast-forwarded): `attackanimation`
                    // runs straight on.
                    self.start_strike_animation(animation)
                } else {
                    // `attackstring`'s own printer blocks the battler's
                    // controller, so `attackanimation` — and with it the whole
                    // hit chain — is created only once the line is up
                    // (`OpponentHandlePrintString` hands the battler to
                    // `CompleteOnInactiveTextPrinter`, src/battle_controller_
                    // opponent.c:1329-1345).  Measured off the lab rival
                    // battle: the "used SCRATCH!" box's last glyph lands 108
                    // frames before the animation's first visible frame
                    // (docs/regression-m1014 §1.2).  `StrikeBeat::Anim` starts
                    // it then; the flag it needs (`scripted`) is the same
                    // lookup `start_move_anim` does.
                    self.pending_anim = Some(animation);
                    skip || self.studio_animations.contains_key(move_name)||firered_data::move_anims::MoveAnimsDb::shared()
                        .script_for(self.move_animation_source(move_name))
                        .is_some()
                };
                // M583: the *victim's* healthbox catches up when this
                // animation ends (the decomp's healthbarupdate beat).
                self.strike_show_side = Some(*attacker_is_player);
                // Hit shake: the victim side shivers; the attacker dashes in.
                if !*missed && *eff_x10 != 0 {
                    // A strike that was still waiting for its animation when
                    // the next one starts (input can skip steps faster than
                    // the animation runs) lands its feedback now.
                    if let Some(prev) = self.pending_hit.take() {
                        self.hit_anim = Some(prev);
                    }
                    // A scripted move's hit feedback waits for its animation
                    // to end (M583): the ROM jitters the victim's healthbox
                    // when the damage lands, not while the move plays.
                    if scripted {
                        self.pending_hit = Some((10, *attacker_is_player));
                    } else {
                        self.hit_anim = Some((10, *attacker_is_player));
                        self.dash_anim = Some((12, *attacker_is_player));
                    }
                    self.last_eff = *eff_x10;
                    // `Cmd_effectivenesssound`: super effective →
                    // SE_SUPER_EFFECTIVE, not very → SE_NOT_EFFECTIVE, plain
                    // → SE_EFFECTIVE; a miss or "doesn't affect" is silent
                    // (src/battle_script_commands.c:1884-1924).
                    if !skip { self.queue_effectiveness_sound(sound_effectiveness, *attacker_is_player); }
                } else {
                    self.hit_anim = None;
                    self.pending_hit = None;
                    if !scripted {
                        self.dash_anim = None;
                    }
                }
                // `sText_AttackerUsedX` = "{B_ATK_NAME_WITH_PREFIX} used\n
                // {B_BUFF2}" (src/battle_message.c:421) — the attacker's name
                // carries the wild/foe prefix (M709), and `{B_BUFF2}` is the
                // move's own name (`gMoveNames`) with its "!": the line carries
                // *nothing* else.  The effectiveness/miss words are the ROM's
                // `resultmessage`, a separate string printed once the animation
                // and the bar have landed (M867; `strike` walks those beats).
                // (The line itself went up above, with the animation's own
                // gate — M1014.)
                let _ = damage;
                // `Cmd_resultmessage` (src/battle_script_commands.c:1930-2017)
                // picks its string from the move's result flags: a miss and a
                // no-effect hit answer with `gMissStringIds` / `sText_
                // ItDoesntAffect` (whose `{B_DEF_NAME_WITH_PREFIX}` is the
                // *defender*, the one the strike failed to touch), a super- or
                // not-very-effective one with its own line, and a plain hit
                // leaves the "used MOVE!" box up untouched.
                let planned_result = self.next_attack_result_sound.take().is_some();
                self.strike_result = if planned_result { None } else if *missed {
                    // `Cmd_resultmessage` answers a `MOVE_RESULT_MISSED`
                    // strike with `sText_AttackMissed` ("…'s\nattack missed!",
                    // src/battle_message.c:65).  The shield's own line is not
                    // here: the ROM's protected strike leaves the script at
                    // `BattleScript_PrintMoveMissed` and plans its page where
                    // the shield is detected (M1051 §4.1).
                    Some(vec![format!("{}'s", name), "attack missed!".into()])
                } else if *eff_x10 == 0 {
                    let defender = if *attacker_is_player { format!("{}{}",if self.is_trainer{"Foe "}else{"Wild "},self.displayed_enemy().display_name()) } else { self.player.display_name().to_string() };
                    Some(vec!["It doesn't affect".into(), format!("{}…", defender)])
                } else if matches!(step, Step::MultiAttack { .. }) {
                    // BattleScript_MultiHitPrintStrings runs resultmessage
                    // once after the loop. The planner emits that final page;
                    // each strike only owns its animation and healthbar.
                    None
                } else {
                    match *eff_x10 {
                        n if n > 0 && n < 10 => Some(vec!["It's not very effective…".into()]),
                        n if n > 10 => Some(vec!["It's super effective!".into()]),
                        _ => None,
                    }
                };
                if self.pending_single_damage.is_some() {self.strike_result=None;}
            }
            Step::PlayLabelAnim { label, attacker_is_player, target_is_player, controller_behind_substitute } => {
                if *label=="General_FocusPunchSetUp" {
                    // EMPTYSTRING3 before playanimation; this setup has no
                    // hit shake, healthbar update or effectiveness result.
                    self.message.clear();self.typing=false;self.typed_frames=0;
                    self.pending_hit=None;self.strike_show_side=None;self.strike_result=None;
                }
                // `playanimation BS_ATTACKER, B_ANIM_…_HIT`
                // (src/battle_script_commands.c:3849-3889) — a general-table
                // animation, created on the spot: the landing's "took the …
                // attack!" page already has its printer through
                // (`waitmessage` came before `adjustnormaldamage2`) and this
                // beat leaves the box as it is, so there is nothing to wait
                // for here.  The chain waits the animation itself out
                // (`StrikeBeat::Anim`), exactly like a move's own.
                let animation = if crate::move_anim::general_animation_enabled(self.anim_on, label) {
                    PendingAnim::Label {
                        label: *label,
                        attacker_is_player: *attacker_is_player,
                        target_is_player: *target_is_player,
                        controller_behind_substitute: *controller_behind_substitute,
                    }
                } else {
                    PendingAnim::Pause { hit_sound: None }
                };
                if self.message_typed() {
                    self.start_strike_animation(animation);
                } else {
                    self.pending_anim = Some(animation);
                    self.strike = Some(StrikeBeat::Anim);
                }
            }
            Step::PlayStatChangeAnim { target_is_player, arg, controller_behind_substitute } => {
                self.pending_hit = None;
                self.strike_show_side = None;
                self.strike_result = None;
                let animation = PendingAnim::StatChange {
                    target_is_player: *target_is_player,
                    arg: *arg,
                    controller_behind_substitute: *controller_behind_substitute,
                };
                if self.message_typed() {
                    self.start_strike_animation(animation);
                } else {
                    self.pending_anim = Some(animation);
                    self.strike = Some(StrikeBeat::Anim);
                }
            }
            Step::StatChange { is_player_target, text } => {
                let name = who(*is_player_target, self);
                self.message = vec![name, text.clone()];
                // The first battle's second hook (M1014): when the *player's*
                // own controller prints "…'s DEFENSE fell!" the ROM pages
                // `gText_LoweringStats` (`OakOldManHandlePrintString`'s
                // `STRINGID_DEFENDERSSTATFELL` case, src/battle_controller_oak_
                // old_man.c:1766-1775). The port's step knows the *target* of
                // the change; the attacker is the last strike's side, which is
                // the side whose controller would print it.
                if !*is_player_target && text.contains("fell") && self.last_attack_is_player {
                    self.start_oak_page(OakPageKind::LoweringStats);
                }
            }
            Step::StatusInflict { is_player_target, status } => {
                let name = who(*is_player_target, self);
                let verb = match status {
                    StatusCondition::Poison => "was poisoned!",
                    StatusCondition::Burn => "was burned!",
                    StatusCondition::Paralysis => "is paralyzed!",
                    StatusCondition::Sleep(_) => "fell asleep!",
                    StatusCondition::Freeze => "was frozen solid!",
                    StatusCondition::Confusion(_) => "became confused!",
                    StatusCondition::None => unreachable!(),
                };
                self.message = vec![name, verb.into()];
            }
            Step::SeedPlant { is_player_target } => {
                let name = who(*is_player_target, self);
                self.message = vec![name, "was seeded!".into()];
            }
            Step::SeedDrain { is_player, damage } => {
                let name = who(*is_player, self);
                self.message = vec![
                    name,
                    format!("is felled by the seed! ({} dmg)", damage),
                ];
            }
            Step::Chip {
                is_player,
                damage,
                text,
            } => {
                let name = who(*is_player, self);
                self.message = vec![name, format!("{text} ({} dmg)", damage)];
            }
            Step::ArmSingleEndTurnHeal {player,start,target,kind} => {
                // playanimation preserves the prior page until printstring.
                let mut p=SingleEndTurnHeal {player:*player,start:*start,target:*target,kind:*kind,phase:1,wait:0};
                let label=match kind {0=>Some("General_IngrainHeal"),2=>Some("General_HeldItemEffect"),3 if start!=target=>Some("General_WishHeal"),_=>None};
                if let Some(label)=label {
                    let sub=if *player {self.player_sub>0}else {self.enemy_sub>0};
                    if !crate::move_anim::general_animation_skipped_behind_substitute(label,sub) {
                        if label == "General_HeldItemEffect"
                            && self.queue_native_general_animation(
                                crate::battle_sendout::GeneralAnimation::HeldItemEffect,
                                *player,
                                sub,
                            )
                        {
                            p.phase=0;
                        } else {
                            let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,*player,*player,0).expect("original heal animation");
                            anim.species=[self.player.species.clone(),self.enemy.species.clone()];
                            anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                            self.move_anim=Some(anim);p.phase=0;
                        }
                    }
                } else {self.message=self.endturn_heal_caption(*player,*kind);p.phase=2;}
                self.single_endturn_heal=Some(p);
            }
            Step::ArmSingleEndTurnWeather { weather, caption } => {
                self.single_endturn_weather = Some(SingleEndTurnWeather {
                    weather: *weather,
                    phase: 0,
                    wait: 0,
                });
                self.message = vec![(*caption).to_string()];
            }
            Step::ArmSingleShedSkin {player,old_status} => {
                self.single_shed_skin=Some(SingleShedSkin {player:*player,old_status:*old_status,phase:0,wait:0});
                self.message=self.shed_skin_caption(*player,*old_status);
            }
            Step::ArmSingleFutureAttack(shot) => {
                let player=!shot.attacker_is_player;
                let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
                self.show_box(vec![format!("{name} took the"),format!("{} attack!",move_label(&shot.move_name))]);
                self.single_future_attack=Some(SingleFutureAttack {shot:shot.clone(),phase:0,wait:0,start:if player {self.player.hp}else {self.enemy.hp},sub_start:if player {self.player_sub}else {self.enemy_sub},damage:0,survival:0,blink_count:0,blink_hidden:false});
            }
            Step::ArmSingleWrapResidual {player,start,damage,move_name,freed} => {
                let caption=self.wrap_caption(*player,move_name,*freed);
                let mut p=SingleResidual {player:*player,start:*start,damage:*damage,status:if *player {self.player_status}else {self.enemy_status},kind:if *freed {4}else {3},phase:if *freed {0}else {8},wait:0};
                if *freed {self.message=caption;}
                else {
                    self.wrap_residual_caption=Some(caption);
                    let sub=if *player {self.player_sub>0}else {self.enemy_sub>0};
                    if !crate::move_anim::general_animation_skipped_behind_substitute("General_TurnTrap",sub) {
                        let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),"General_TurnTrap",*player,*player,0).expect("original turn-trap animation");
                        let d=Pokedex::load();let id=d.all_moves().position(|m|m.name==*move_name).unwrap_or(35) as u16;
                        anim.bind_battle_animation_arg(id);anim.species=[self.player.species.clone(),self.enemy.species.clone()];
                        anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                        self.move_anim=Some(anim);p.phase=7;
                    }
                }
                self.single_residual=Some(p);
            }
            Step::ArmSinglePerish {player,start} => {
                // PerishSongTakesLife has no status animation: count/wait64,
                // IGNORE_SUBSTITUTE|PASSIVE_DAMAGE, healthbar, dataHP, faint.
                self.single_residual=Some(SingleResidual {player:*player,start:*start,damage:*start,
                    status:StatusCondition::None,kind:5,phase:0,wait:0});
                self.message=self.perish_count_caption(*player,0);
            }
            Step::ArmSingleVolatileResidual {player,start,damage,nightmare} => {
                self.single_residual=Some(SingleResidual {player:*player,start:*start,damage:*damage,status:if *player {self.player_status}else {self.enemy_status},kind:if *nightmare {1}else {2},phase:0,wait:0});
                self.message=self.volatile_residual_caption(*player,*nightmare);
            }
            Step::Residual { is_player, status, .. } | Step::ArmSingleResidual {is_player,status,..} => {
                if let Step::ArmSingleResidual {start,damage,..}=&step {
                    self.single_residual=Some(SingleResidual {player:*is_player,start:*start,damage:*damage,status:*status,kind:0,phase:0,wait:0});
                }
                let name = who(*is_player, self);
                // STRINGID_PKMNHURTBYPOISON / STRINGID_PKMNHURTBYBURN.
                let second = match status {
                    StatusCondition::Poison => "by poison!",
                    StatusCondition::Burn => "by its burn!",
                    _ => "by its status!",
                };
                self.message = vec![format!("{name} is hurt"), second.into()];
            }
            Step::DestinyBond { is_player } => {
                let player=*is_player;
                let target=if player {self.foe_name()}else{self.player.display_name().to_string()};
                let actor=if player {self.player.display_name().to_string()}else{self.foe_name()};
                self.message=vec![format!("{target} took"),format!("{actor} with it!")];
                self.single_destiny_bond=Some(SingleDestinyBond {player,hp:if player {self.player.hp}else{self.enemy.hp},phase:0,wait:0});
            }
            Step::Faint { enemy_fainted } => {
                if self.single_action_active() {
                    if *enemy_fainted && !self.single_pending_faints[1] { self.single_exp_due = true; }
                    self.single_pending_faints[usize::from(*enemy_fainted)] = true;
                    self.native_single_move_fainted(usize::from(*enemy_fainted));
                }
                let enemy=*enemy_fainted;
                let mon=if enemy {self.displayed_enemy()}else{&self.player};
                let species=mon.species.clone();
                let (coords,_)=firered_data::battle_bg::mon_coords(&species);
                let caption=vec![if enemy {format!("{}{}",if self.is_trainer {"Foe "} else {"Wild "},mon.display_name())}else{self.player.display_name().to_string()},"fainted!".into()];
                let converted=if enemy {self.enemy_sub==0}else{self.player_sub==0};
                self.single_faint=Some(SingleFaint {enemy,phase:0,pause:0,caption,swap:None,
                    visual:crate::faint_visual::FaintVisual {converted,battler:usize::from(enemy),player:!enemy,center_y:80+i32::from(coords.back_y),offset:0,rows:8-i32::from(coords.front_y)/8,delay:1,initialized:false}});
                self.typing=false;
                self.queue_cry(&species,firered_data::cries::CryMode::Faint,if enemy {25}else{-25});
                return;
            }
            Step::FaintNamed { is_player, name, species } => {
                // The beat `Step::Faint` renders, for a mon the field never
                // showed: the walker's own name and species ride on the step,
                // since reading them off the active battler would name the mon
                // that took its place (`tryfaintmon` → `BattleScript_FaintTarget`,
                // data/battle_scripts_1.s:2801-2812).
                self.message = vec![name.clone(), "fainted!".into()];
                // The faint cue pans to the side that went down — the same
                // `queue_faint_se` call `Step::Faint` makes.
                self.queue_faint_se(*is_player);
                // `playfaintcry` for the step's own species (the pan sign the
                // faint handler uses: the foe at +25, the player at -25).
                self.queue_cry(species, firered_data::cries::CryMode::Faint, if *is_player { -25 } else { 25 });
            }
            Step::AutoSwitchBackup { slot } => {
                // Sync the fallen lead, then send out the plan's own pick (M945:
                // `Cmd_switchineffects` bills the mon it sends out). A stale slot
                // — out of range, or a mon the plan's own SPIKES bill took down —
                // falls back to the previous rule, the first healthy mon after
                // the lead; the ROM's `tryfaintmon_spikes` cascade, which would
                // faint that mon and pick again, is not modelled.
                let i = if self.party.get(*slot).map_or(false, |m| m.hp > 0 && !m.is_egg) {
                    Some(*slot)
                } else {
                    self.party.iter().skip(1).position(|m| m.hp > 0 && !m.is_egg).map(|k| k + 1)
                };
                if let Some(i) = i {
                    // Faint replacement also discards the live battler copy.
                    // Keep spent PP and consumed/swapped items in the original
                    // party row before changing owners, as voluntary switch
                    // and finish already do. TRANSFORM keeps permanent moves.
                    self.party[0].status = Some(self.player_status);
                    if !self.player_moves_are_transformed() {
                        let live = self.player.moves.clone();
                        sync_battle_pp(&mut self.party[0], &live);
                    }
                    self.party[0].held_item = self.single_party_item(0);
                    // NATURAL_CURE: the outgoing mon sheds its status.
                    if self.party[0].ability.as_deref() == Some("NATURAL_CURE") {
                        self.party[0].status = None;
                    }
                    self.party[0].hp = 0;
                    self.party.swap(0, i);
                    self.track_swap(i);
                    let new_mon = self.party[0].clone();
                    self.player = new_mon;
                    // This display snapshot belongs to the fallen lead, not
                    // the replacement. Clear it at the visible send-out only;
                    // planning a switch must not expose the new HP early.
                    self.hp_show[0] = None;
                    self.hp_hold_recoil[0] = false;
                    if self.hp_anim.is_some_and(|(enemy, _, _)| !enemy) {
                        self.hp_anim = None;
                    }
                    if self.legacy_strike_hp_target.is_some_and(|(enemy, _)| !enemy) {
                        self.legacy_strike_hp_target = None;
                    }
                    // A switch-in like any other: the whole volatile set is
                    // shed (`Cmd_switchineffects` → `SwitchInClearSetData`).
                    self.switch_in_clear(true, false);
                    // This is a switch-in like any other (the ROM's send-out
                    // animation runs `PlayerHandleSwitchInAnim`), so both menu
                    // cursors restart on slot 0 — otherwise a fresh mon with
                    // fewer moves opens the list on a stale cursor
                    // (battle_controller_player.c:2099-2100).
                    self.cursor = 0;
                    self.move_cursor = 0;
                    self.message = vec![format!("Go, {}!", self.player.display_name()), String::new()];
                    // The fresh mon's switch-in abilities fire here too
                    // (battle_util.c:1748/2231) — one line at most, since a mon
                    // carries a single ability. Not when the spikes claimed the
                    // switch-in: `Cmd_switchineffects` runs the ability only in
                    // its `else` branch (battle_script_commands.c:5014-5016),
                    // and the bill's own branch returns before it.
                    let claimed = self.enemy_spikes > 0
                        && self.player.ability.as_deref() != Some("LEVITATE")
                        && !self.is_type(&self.player, self.flying_type_id);
                    if !claimed && !self.single_replacement_entry {
                        if let Some(line) = self.switchin_lines(true).into_iter().next() {
                            self.message = vec![line, String::new()];
                        }
                    }
                }
            }
            Step::BeginBallThrow {policy} => {
                self.start_capture_prefix(policy.clone());
            }
            Step::NativeText {string_id,text,suffix} | Step::PrintAndWait {string_id,text,suffix} => {
                if matches!(step, Step::PrintAndWait {..}) { self.native_message_wait = Some(0); }
                self.message=text.split('\n').map(str::to_owned).collect();
                self.put_native_message(*string_id,text.clone(),suffix);
            }
            Step::ShowText(text) => {
                // Message rows drive both the printer's CHAR_NEWLINE beat
                // and the window's 16-pixel row offset. A newline embedded
                // in one row is otherwise skipped by the glyph renderer.
                self.message = text.split('\n').map(str::to_owned).collect();
                if self.message.len() == 1 {
                    self.message.push(String::new());
                }
            }
            Step::NativePcText(text) => {
                self.message=text.text.split('\n').map(str::to_owned).collect();
                let mut next=crate::battle_text::Message::from_raw(text.string_id,text.raw.clone(),self.native_text_policy());
                if let Some(previous)=&self.native_text {next.reuse_window(previous);}
                self.native_text=Some(next);self.native_message_wait=Some(0);
            }
            Step::TrainerPrize(prize) => {
                self.battle_money.award_trainer_prize(*prize);
                self.message = vec![format!("{} got ¥{prize}", self.player_name), "for winning!".into()];
                self.put_native_message(30, self.message.join("\n"), &[0xfb]);
                self.native_message_wait = Some(0);
            }
            Step::ShowTextPage(first, second) => {
                self.message = vec![first.clone(), second.clone()];
            }
            Step::LearnMoveText { text, learned } => {
                let page = crate::game::BattleLearnPage::new(&text, *learned, self.per_char() as usize);
                self.message = page.lines();
                self.learn_page = Some(page);
                if *learned {
                    self.pending_sfx.push(crate::sfx::SfxRequest::fanfare(firered_data::sfx::MUS_LEVEL_UP));
                }
            }
            Step::ExpBar { text, pass, level_up, grant } => {
                if let Some(grant) = grant {
                    self.party[grant.party_slot].evs = grant.evs;
                    if pass.is_some() {
                        self.pending_exp_grant = Some(grant.clone());
                    } else {
                        self.commit_exp_grant(grant.clone());
                    }
                }

                if let Some(text) = text {
                    // Both of the ROM's own lines carry their break
                    // (`sText_PkmnGainedEXP` = "{mon} gained\n{n} EXP.
                    // Points!", `sText_PkmnGrewToLv` = "{mon} grew to\nLV.
                    // {n}!"), so the box takes one row per line.
                    self.message = text.split('\n').map(str::to_string).collect();
                    self.message.resize(2, String::new());
                }
                if let Some(pass) = pass {
                    self.exp_bar = Some(ExpBar::start(*pass));
                    // `Task_PrepareToGiveExpWithExpBar` plays `SE_EXP` as it
                    // banks the pass (src/battle_controller_player.c:1086-1088);
                    // it is stopped again when the bar lands (`m4aSongNumStop`,
                    // :1120).
                    self.exp_sound_pending=true;
                }
                if *level_up {
                    // `playfanfare MUS_LEVEL_UP` (data/battle_scripts_1.s:3114).
                    self.pending_sfx.push(crate::sfx::SfxRequest::fanfare(
                        firered_data::sfx::MUS_LEVEL_UP,
                    ));
                    // A mon that is *not* on screen (an EXP SHARE award to the
                    // bench) still gets the level-up animation on the healthbox
                    // that is up — `Task_GiveExpToMon`'s first branch reaches
                    // `Task_LaunchLvlUpAnim` with the same battler — but it has
                    // no bar of its own whose landing could start it, so its
                    // beat starts the flash.
                    if pass.is_none() {
                        self.level_flash = Some(LevelFlash::start());
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_EXP_MAX));
                    }
                }
            }
            Step::LearnMoveAsk { party_slot, name } => {
                use firered_data::pokedex::GiveMoveError;
                let pp = Pokedex::shared().move_(name).map(|mv| mv.pp).unwrap_or(0);
                match self.party[*party_slot].give_level_move(name, pp) {
                    Ok(_) => {
                        if *party_slot == 0 && !self.player_moves_are_transformed() {
                            self.player.give_battle_move(name, pp);
                        }
                        let mon = self.party[*party_slot].display_name();
                        self.script[self.script_pos] = Step::LearnMoveText {
                            text: format!("{mon} learned\n{}!{{WAIT_SE}}", move_label(name)), learned: true,
                        };
                        self.apply_step_text();
                        return;
                    }
                    Err(GiveMoveError::AlreadyKnown) => {
                        self.script_pos += 1;
                        self.apply_step_text();
                    }
                    Err(GiveMoveError::Full) => {
                        let who = self.origin.get(*party_slot).copied().unwrap_or(*party_slot);
                        self.move_learn = Some((who, name.clone()));
                    }
                }
            }
            Step::LevelUpBox { rows } => {
                // `Cmd_drawlvlupbox`: the line is already up; the box sits on
                // the healthbox with page 1 and waits for presses.
                self.level_box = Some(LevelUpBox::new(*rows));
            }
            Step::NicknameAsk => {
                // `sText_GiveNicknameCaptured` (src/battle_message.c:477).
                let who = self.enemy.display_name().to_string();
                self.message = vec![
                    format!("Give a nickname to the"),
                    format!("captured {who}?"),
                ];
                self.put_native_message(269,self.message.join("\n"),&[]);
                self.nickname_prompt_ready=false;
                self.native_nickname_command=crate::battle_text::NicknameCommand::WaitState;
                self.phase = BattlePhase::NicknameAsk { cursor: 0 };
            }
            Step::GiveCaughtMon | Step::CaughtPcDone | Step::CaughtOutcome =>
                unreachable!("deferred capture command"),
            Step::End(o) => {
                if matches!(o, BattleOutcome::Ran | BattleOutcome::Fled) {
                    let player = matches!(o, BattleOutcome::Ran) && self.single_action_owner.native_attacker() == 0;
                    let reason = if matches!(o, BattleOutcome::Fled) { replacement::Reason::EnemyEscape } else { replacement::Reason::Escape };
                    if self.start_single_replacement(player, 0, reason) { return; }
                }
                // A trainer win's own lines come first (M693): splice them in
                // front of the End step and let the executor page them; the
                // End runs again once they are through.
                if matches!(o, BattleOutcome::Won) && self.is_trainer && !self.victory_shown {
                    self.victory_shown = true;
                    // HandleEndTurn_BattleWon selects LEADER/CHAMPION only;
                    // ELITE_FOUR uses the ordinary trainer victory theme.
                    let class=self.trainer_id.as_deref()
                        .and_then(|id|firered_data::TrainerDb::load().get(id).map(|t|t.class.clone()))
                        .unwrap_or_default();
                    let song=if matches!(class.as_str(),"TRAINER_CLASS_LEADER"|"TRAINER_CLASS_CHAMPION") {
                        firered_data::sfx::MUS_VICTORY_GYM_LEADER
                    } else {firered_data::sfx::MUS_VICTORY_TRAINER};
                    self.start_victory_music(song);
                    // `trainerslidein BS_ATTACKER` (data/battle_scripts_1.s:
                    // 2914): the trainer's portrait slides back in while the
                    // win's pages print.
                    self.win_slide = Some(0);
                    let mut steps = self.victory_steps();
                    steps.push(self.script[self.script_pos].clone());
                    self.script.splice(self.script_pos..=self.script_pos, steps);
                    self.apply_step_text();
                    return;
                }
                // A loss prints its own pages first (M703): the wild and
                // trainer branches of `BattleScript_LocalBattleLost` both
                // print before `end2` hands the field back.
                if matches!(o, BattleOutcome::Lost | BattleOutcome::Drew) && !self.loss_shown {
                    self.loss_shown = true;
                    // `trainerslidein BS_ATTACKER` in `BattleScript_
                    // RivalBattleLost` (data/battle_scripts_1.s:2959): the
                    // winner's portrait slides back in while it talks.
                    if self.loss_multistring != 0 {
                        self.win_slide = Some(0);
                    }
                    let mut steps = self.loss_steps();
                    steps.push(self.script[self.script_pos].clone());
                    self.script.splice(self.script_pos..=self.script_pos, steps);
                    self.apply_step_text();
                    return;
                }
                if *o == BattleOutcome::Won && self.outcome.is_none()
                    && self.native_sendout_flags & firered_data::battle_seen::LINK == 0
                    && self.pokedude.is_none() && !self.old_man {
                    use firered_data::battle_seen::{BATTLE_TOWER, EREADER_TRAINER, TRAINER_TOWER};
                    if self.native_sendout_flags & (BATTLE_TOWER | EREADER_TRAINER | TRAINER_TOWER) == 0 {
                        if let Some(amount) = self.battle_money.give(self.money_multiplier()) {
                            self.script.insert(self.script_pos, Step::PrintAndWait {
                                string_id: 123, text: format!("{} picked up\n¥{amount}!", self.player_name),
                                suffix: vec![0xfb],
                            });
                            self.apply_step_text();
                            return;
                        }
                    }
                    self.pickup_after_win();
                }
                self.outcome = Some(match o {
                    BattleOutcome::Caught => BattleOutcome::Caught,
                    BattleOutcome::Won => BattleOutcome::Won,
                    BattleOutcome::Ran => BattleOutcome::Ran,
                    BattleOutcome::PlayerTeleported => BattleOutcome::PlayerTeleported,
                    BattleOutcome::Fled => BattleOutcome::Fled,
                    BattleOutcome::Lost => BattleOutcome::Lost,
                    BattleOutcome::Drew => BattleOutcome::Drew,
                });
                // The battle's own last box, by outcome and type (M694):
                //   * a **win** prints nothing here — the wild win just hands
                //     the field back (the ROM's faint path runs the EXP script
                //     and `end2`), and a trainer win's three pages ran above
                //     (`victory_steps`);
                //   * running away is `sText_GotAwaySafely` = "Got away
                //     safely!" (src/battle_message.c:320);
                //   * a loss's pages ran above too (M703, `loss_steps`), and
                //     `end2` hands the field back with nothing more to say
                //     (data/battle_scripts_1.s:2937/:2947).
                self.message = match o {
                    BattleOutcome::Won | BattleOutcome::Caught => Vec::new(),
                    BattleOutcome::Ran => vec!["Got away safely!".into(), String::new()],
                    BattleOutcome::PlayerTeleported | BattleOutcome::Fled => self.message.clone(),
                    BattleOutcome::Lost | BattleOutcome::Drew => Vec::new(),
                };
            }
        }
        // A step that put a new line up hands it to the printer (M1014). The
        // first character lands on this frame — the ROM's `AddTextPrinter`
        // draws its first glyph on the frame the window's graphic is written
        // (measured: the lab rival battle's "CHARMANDER used\nSCRATCH!" has
        // its "C" on the same frame the box's graphic appears, its "H" four
        // frames later; docs/regression-m1014 §1.2) — which is what starting
        // `typed_frames` at one beat (`per_char`) buys the shared
        // `glyphs_revealed` clock.
        if self.message != box_before {
            self.typing = true;
            self.typed_frames = self.per_char();
            // The step's own beat: the ROM's printer blocks the controller
            // until the line is up (`CompleteOnInactiveTextPrinter`) and the
            // script's `waitmessage B_WAIT_TIME_LONG` then counts 64 frames
            // from there (`Cmd_waitmessage`, src/battle_script_commands.c:
            // 2041-2058) — so a step whose line types out holds for its own
            // typing plus that count. A step with no line keeps the plain
            // 64-frame beat.
            self.step_beat = self.typed_cost() + B_WAIT_TIME_LONG;
        } else {
            self.step_beat = B_WAIT_TIME_LONG;
        }
        if matches!(step, Step::ExplosionHpZero { .. }) { self.step_beat = 0; }
        if self.pokedude_caught_ball.is_some() && matches!(&step,Step::ShowText(text) if text.starts_with("Gotcha!")) {
            // GOTCHAPKMNCAUGHT2 carries WAIT_SE, PLAY_BGM and PAUSE127;
            // this tutorial script has no ordinary waitmessage64 command.
            self.step_beat=self.typed_cost()+127;
        }
    }
}
