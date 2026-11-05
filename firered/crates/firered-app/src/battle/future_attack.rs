//! Future attack for single battles and field menus.

use super::*;

/// Custom aliases retain their native animation template's landing effect.
pub(crate) fn future_attack_label(name:&str)->&'static str {
    let db=firered_data::move_anims::MoveAnimsDb::shared();
    if name=="DOOM_DESIRE" || db.moves.get(name).zip(db.moves.get("DOOM_DESIRE")).is_some_and(|(a,b)|a.entry==b.entry) {
        "General_DoomDesireHit"
    } else {"General_FutureSightHit"}
}

/// `gWishFutureKnock.futureSightDmg` — the damage FUTURE_SIGHT / DOOM_DESIRE
/// store when they are used (`Cmd_trysetfutureattack`,
/// battle_script_commands.c:8556-8560).
///
/// The ROM's `CalculateBaseDamage` there is the *base* half of the port's
/// ordinary damage core: [`firered_data::battle::calc_base_damage_ctx`] — the
/// stats, stages, burn, GUTS and the `+2`, but no `typecalc` (the landing
/// script runs none either, so STAB and the type matchup never enter the
/// number). The riders `CalculateBaseDamage` carries inside it and the port's
/// strike applies outside its core are added here: Reflect/Light Screen against the target's side (pokemon.c:2540-2548 /
/// :2590-2598) and the ability riders (`ability_dmg_mult`: HUGE_POWER /
/// PURE_POWER / HUSTLE / THICK_FAT / MARVEL_SCALE). Weather and MUD/WATER
/// SPORT need no arm: they only move WATER/FIRE/ELECTRIC damage, and the two
/// moves here are PSYCHIC and STEEL. Helping Hand ×1.5 is the one the caller
/// supplies — `gProtectStructs[gBattlerAttacker].helpingHand`, a doubles-only
/// field with no writer in the singles engine (:8562-8563).
pub(crate) fn future_attack_damage(
    dex: &Pokedex,
    chart: &TypeChart,
    atk: &Mon,
    atk_stages: &StatStages,
    atk_status: StatusCondition,
    def: &Mon,
    def_stages: &StatStages,
    def_status: StatusCondition,
    mv: &firered_data::MoveData,
    helping_hand: bool,
    screen_half: bool,
    weather: u8,
) -> u16 {
    let mv_use = mv.clone();
    let base = firered_data::battle::calc_base_damage_untyped_ctx(
        atk, atk_stages, atk_status, def, def_stages, &mv_use,
    );
    let mut dmg = base as u32 * ability_dmg_mult(atk, def, &mv_use, def_status, weather) / 100;
    dmg = firered_data::battle::apply_authored_damage_rules(dmg, atk, def, &mv_use);
    if screen_half {
        dmg = (dmg / 2).max(1);
    }
    if helping_hand {
        dmg = dmg * 15 / 10;
    }
    dmg.min(u16::MAX as u32) as u16
}

impl Battle {

    pub(super) fn future_accuracy_gate(&self,pokedex:&Pokedex,attacker_is_player:bool,move_name:&str)->FutureAccuracyGate {
        let locked=if attacker_is_player {self.player_lock_enemy>0}else {self.enemy_lock_player>0};
        if locked {return FutureAccuracyGate::Hit;}
        if semi_target_move(self,attacker_is_player).is_some() {return FutureAccuracyGate::Miss;}
        let (attacker,target,accuracy,evasion,foresight)=if attacker_is_player {
            (&self.player,&self.enemy,self.player_stages.accuracy,self.enemy_stages.evasion,self.enemy_foresight)
        } else {(&self.enemy,&self.player,self.enemy_stages.accuracy,self.player_stages.evasion,self.player_foresight)};
        let Some(mv)=pokedex.move_(move_name) else {return FutureAccuracyGate::Miss;};
        let mut calc=accuracy_eff(mv.accuracy,accuracy,if foresight {0}else {evasion});
        // Preserve each original integer truncation, in Cmd_accuracycheck order.
        if attacker.ability.as_deref()==Some("COMPOUND_EYES") {calc=calc*130/100;}
        if target.ability.as_deref()==Some("SAND_VEIL") && self.eff_weather()==3 {calc=calc*80/100;}
        if attacker.ability.as_deref()==Some("HUSTLE") && is_physical(mv) {calc=calc*80/100;}
        let param=match target.held_behavior() {Some("BRIGHT_POWDER")=>10,Some("LAX_INCENSE")=>5,_=>0};
        calc=calc*(100-param)/100;
        FutureAccuracyGate::Roll(calc)
    }
    pub(super) fn future_accuracy_hits(&mut self,pokedex:&Pokedex,attacker_is_player:bool,move_name:&str)->bool {
        match self.future_accuracy_gate(pokedex,attacker_is_player,move_name) {
            FutureAccuracyGate::Hit=>true,FutureAccuracyGate::Miss=>false,
            FutureAccuracyGate::Roll(calc)=>self.rng.next(100)+1<=calc,
        }
    }

    /// SpriteCB_HitAnimHealthoxEffect starts in CB2 on the hit controller's
    /// arm frame, then runs alongside (and ends before) the 32-count blink.
    pub(super) fn future_healthbox_y(&self,player:bool)->i32 {
        let Some(p)=&self.single_future_attack else {return 0;};
        if p.shot.attacker_is_player==player || p.phase!=5 || p.blink_count>=20 {return 0;}
        if p.blink_count%2==0 {1}else {-1}
    }

    pub(super) fn future_hit_hidden(&self,player:bool)->bool {
        self.single_future_attack.as_ref().is_some_and(|p|!p.shot.attacker_is_player==player && p.phase==5 && p.blink_hidden)
    }
    pub(super) fn tick_future_animation(&mut self)->bool {
        let anim=self.move_anim.as_mut().expect("future script animation");let before=anim.sfx_log.len();anim.tick_shared(&mut self.rng);
        for cue in &anim.sfx_log[before..] {self.pending_sfx.push(crate::sfx::SfxRequest::panned(cue.song as u16,cue.pan as i8,crate::sfx::SfxSource::MoveAnim));}
        if anim.is_done() {
            for id in 0..2 {if let Some(picture)=anim.drawn_substitute_picture(id) {self.substitute_picture[id]=Some(picture);}}
            self.move_anim=None;true
        } else {false}
    }
    pub(super) fn future_controller_printed(&mut self,input:&InputState)->bool {
        if self.message_typed() {true}
        else {if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
            else {self.typed_frames=self.typed_frames.saturating_add(1);}false}
    }
    pub(super) fn tick_single_future_attack(&mut self,pokedex:&Pokedex,input:&InputState)->bool {
        let Some(mut p)=self.single_future_attack.take() else {return false;};
        let player=!p.shot.attacker_is_player;
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
        match p.phase {
            0=>{if self.future_controller_printed(input) {p.phase=1;p.wait=1;}},
            1=>{p.wait+=1;if p.wait>=B_WAIT_TIME_LONG {p.phase=2;p.wait=0;}},
            2=>{
                if !self.future_accuracy_hits(pokedex,p.shot.attacker_is_player,&p.shot.move_name) {p.phase=20;p.wait=0;}
                else {
                    p.damage=firered_data::damage_spread(u32::from(p.shot.damage),self.rng.next(16) as u8).min(u32::from(u16::MAX)) as u16;
                    let band=(if player {self.player.held_behavior()}else {self.enemy.held_behavior()})==Some("FOCUS_BAND");
                    let band_saved=band && self.rng.next(100)<10;
                    let endured=if player {self.player_endure}else {self.enemy_endure};
                    if p.sub_start==0 && (endured || band_saved) && p.start<=p.damage {
                        p.damage=p.start.saturating_sub(1);p.survival=if endured {1}else {2};
                    }
                    let label=future_attack_label(self.move_animation_source(&p.shot.move_name));
                    p.phase=if self.start_label_anim(label,p.shot.attacker_is_player,player,None) {3}else {4};
                }
            }
            3=>{if self.tick_future_animation() {p.phase=4;}},
            4=>{
                // Both original controllers acknowledge an already invisible
                // sprite without entering the 32-counter blink callback.
                if self.faint_picture_hidden(!player) || semi_target_move(self,!player).is_some() {p.phase=6;}
                else {p.blink_count=0;p.blink_hidden=false;p.phase=5;}
            }
            5=>{
                if p.blink_count==32 {p.blink_count=0;p.blink_hidden=false;p.phase=6;}
                else {if p.blink_count%4==0 {p.blink_hidden=!p.blink_hidden;}p.blink_count+=1;}
            }
            6=>{
                if p.sub_start>0 {self.show_box(vec!["The SUBSTITUTE took damage".into(),format!("for {name}!")]);p.phase=7;}
                else {
                    let id=usize::from(!player);self.hp_show[id]=None;self.strike_hp_target[id]=None;self.hp_hold_recoil[id]=false;
                    self.hp_anim=Some((!player,i32::from(p.start),p.start.saturating_sub(p.damage.min(10000))));p.phase=8;
                }
            }
            7=>{if self.future_controller_printed(input) && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)) {p.phase=9;}},
            8=>{if self.hp_anim.is_none() {self.hp_show[usize::from(!player)]=Some(p.start.saturating_sub(p.damage.min(10000)));p.phase=9;}},
            9=>{
                self.write_future_attack_hp(player,p.damage);self.hp_show[usize::from(!player)]=None;
                let mut effects=Vec::new();
                self.authored_future_attack_steps(pokedex,player,p.shot.attacker_is_player,&p.shot.move_name,
                    p.damage,p.sub_start>0,&mut effects);
                self.script.splice(self.script_pos+1..self.script_pos+1,effects);
                p.phase=10;
            },
            10=>{
                if p.sub_start>0 && (if player {self.player_sub}else {self.enemy_sub})==0 {
                    self.start_label_anim_with_substitute_state("General_SubstituteFade",player,player,None,true);p.phase=11;
                } else {p.phase=13;}
            }
            11=>{if self.tick_future_animation() {self.show_box(vec![format!("{name}'s"),"SUBSTITUTE faded!".into()]);p.phase=12;}},
            12=>{if self.future_controller_printed(input) && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)) {p.phase=13;}},
            13=>{
                if p.survival==1 {self.show_box(vec![format!("{name} ENDURED"),"the hit!".into()]);p.phase=14;}
                else if p.survival==2 {p.phase=if self.start_label_anim("General_FocusBand",player,player,None) {17}else {18};}
                else {p.phase=16;}
            }
            14|21=>{if self.future_controller_printed(input) {p.phase=if p.phase==14 {15}else {22};p.wait=1;}},
            15|22=>{p.wait+=1;if p.wait>=B_WAIT_TIME_LONG {p.phase=16;p.wait=0;}},
            17=>{if self.tick_future_animation() {p.phase=18;}},
            18=>{self.show_box(vec![format!("{name} hung on"),"using its FOCUS BAND!".into()]);p.phase=14;},
            20=>{p.wait+=1;if p.wait>=32 {self.show_box(vec!["But it failed!".into()]);p.phase=21;}},
            _=>{
                self.script[self.script_pos]=Step::FinishSingleFutureAttack {player};self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
            }
        }
        self.single_future_attack=Some(p);true
    }

    pub(super) fn has_future_attack(&self, attacker_is_player: bool) -> bool {
        [&self.future_shot, &self.future_shot_other].into_iter().flatten()
            .any(|shot| shot.attacker_is_player == attacker_is_player)
    }

    pub(super) fn store_future_attack(&mut self, shot: FutureShot) {
        if self.future_shot.is_none() { self.future_shot = Some(shot); }
        else { self.future_shot_other = Some(shot); }
    }

    /// Original BattleTurnPassed runs this after field/battler residuals and
    /// HandleFaintedMonActions, before the Perish Song pass.
    pub(super) fn ent_future_attack(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
// FUTURE_SIGHT / DOOM_DESIRE: the stored blast's counter
// (`gWishFutureKnock.futureSightCounter`, src/battle_util.c:1081-1095 — the
// turn-end walk takes one off each battler's and strikes with the stored
// damage the turn the counter reaches 0, on a battler still standing).
// `BattleScript_MonTookFutureAttack` (data/battle_scripts_1.s:3461-3480) is
// the landing beat: the "took the … attack!" string, an `accuracycheck`
// against the stored move, `adjustnormaldamage2` (spread + healthbar), then
// `tryfaintmon BS_TARGET` / `checkteamslost` — the tail M1045 added.
let mut shots: Vec<_> = [self.future_shot.take(), self.future_shot_other.take()].into_iter().flatten().collect();
// HandleWishPerishSongOnTurnEnd visits native target positions in order.
shots.sort_by_key(|shot| usize::from(shot.attacker_is_player));
for mut shot in shots {
    if steps.iter().any(|step| matches!(step, Step::End(_))) { break; }
    if shot.turns > 0 {
        shot.turns -= 1;
    }
    if shot.turns == 0 {
        // `--counter == 0` clears the slot whether or not the blast fires; a
        // battler at 0 HP is simply not struck (the ROM's `hp != 0` guard).
        let struck_side = if shot.attacker_is_player { &mut self.enemy } else { &mut self.player };
        if struck_side.hp != 0 {
            if self.live_endturn_execution {steps.push(Step::ArmSingleFutureAttack(shot));continue;}
            let move_name = shot.move_name.clone();
            // `printstring STRINGID_PKMNTOOKATTACK`, then the `accuracycheck`
            // the *landing* owns (the use's own script has none —
            // `BattleScript_EffectFutureSight` never rolls, the ROM's script
            // does it here, :3464-3467).
            let attacker_name = if shot.attacker_is_player {
                self.player.display_name().to_string()
            } else {
                self.foe_name()
            };
            let defender_name = if shot.attacker_is_player {
                self.foe_name()
            } else {
                self.player.display_name().to_string()
            };
            // `sText_PkmnTookAttack`'s two rows ("{B_DEF_NAME_WITH_PREFIX} took
            // the" / "{B_BUFF1} attack!", src/battle_message.c:216).
            steps.push(Step::ShowTextPage(
                format!("{defender_name} took the"),
                format!("{} attack!", self.move_label(&move_name)),
            ));
            if self.future_accuracy_hits(pokedex,shot.attacker_is_player,&move_name) {
                // `adjustnormaldamage2` (battle_script_commands.c:1620) —
                // `ApplyRandomDmgMultiplier` on the stored number, then
                // `datahpupdate`.
                let dmg = firered_data::damage_spread(shot.damage as u32, self.rng.next(16) as u8)
                    .min(u16::MAX as u32) as u16;
                // `playanimation BS_ATTACKER, B_ANIM_…_HIT` (data/battle_scripts_1.s:
                // 3471-3475): the blast's own animation, the beat between
                // `adjustnormaldamage2` and the `hitanimation`/`datahpupdate`
                // pair.  `BS_ATTACKER` is the side the shot was used from; the
                // animation's target is the side it struck, which the script's
                // own opening `AnimTask_SetAnimTargetToBattlerTarget` redirects
                // it to (M1072).  The label is the landing script's own branch
                // on `cMULTISTRING_CHOOSER` (`:3471`), which
                // `Cmd_trysetfutureattack` (:8562-8565) and the landing walk
                // (`HandleWishPerishSongOnTurnEnd`, battle_util.c:1085-1088)
                // set to `B_MSG_FUTURE_SIGHT` only for the stored
                // `MOVE_FUTURE_SIGHT` — every other stored move (in practice
                // DOOM_DESIRE, the only other `EFFECT_FUTURE_SIGHT` row) gets
                // `:3474`'s twin label.  The shot carries the move it was used
                // with, so the branch reads off that name.
                steps.push(Step::PlayLabelAnim {
                    label: future_attack_label(self.move_animation_source(&shot.move_name)),
                    attacker_is_player: shot.attacker_is_player,
                    target_is_player: !shot.attacker_is_player,
                    controller_behind_substitute: if shot.attacker_is_player { self.player_sub > 0 } else { self.enemy_sub > 0 },
                });
                let player=!shot.attacker_is_player;
                if (if player {self.player_sub}else {self.enemy_sub})>0 {
                    steps.push(Step::ShowTextPage("The SUBSTITUTE took damage".into(),format!("for {defender_name}!")));
                }
                if self.live_endturn_execution {
                    // Do not commit HP/doll damage before the landing movie and
                    // substitute's healthbar-message controller finish.
                    steps.push(Step::ApplySingleFutureDamage {player,damage:dmg});
                } else {self.apply_future_attack_damage_for(pokedex,player,dmg,steps,Some((shot.attacker_is_player,&shot.move_name)));}
            } else {
                // `BattleScript_FutureAttackMiss` (:3481-3488): the miss line
                // (`gMissStringIds` = "{B_ATK_NAME_WITH_PREFIX}'s" / "attack
                // missed!") and nothing else — the stored blast is spent.
                steps.push(Step::ShowTextPage(
                    format!("{attacker_name}'s"),
                    "attack missed!".into(),
                ));
            }
        }
    } else {
        self.store_future_attack(shot);
    }
}
    }

    /// HandleWishPerishSongOnTurnEnd sets SKIP_DMG_TRACK before this
    /// datahpupdate. The doll branch clamps its own HP and never spills into
    /// the body; neither branch contributes to gTakenDmg / Bide.
    pub(super) fn write_future_attack_hp(&mut self,player:bool,damage:u16)->bool {
        let sub=if player {&mut self.player_sub}else {&mut self.enemy_sub};
        if *sub>0 {*sub=sub.saturating_sub(damage);return *sub==0;}
        // HandleAction_ActionFinished clears gCurrentMove/dynamicMoveType
        // before the future pass. Cmd_datahpupdate therefore sees MOVE_NONE's
        // NORMAL type for its damage bucket, even for FUTURE_SIGHT. The skip
        // flag suppresses gTakenDmg/Bide only, not this actual HP-loss record.
        if player {
            let dealt=self.player.hp.min(damage);self.player.hp-=dealt;self.player_took_phys=dealt;
            self.party[0].hp=self.player.hp;self.sync_low_hp_sound();
        } else {let dealt=self.enemy.hp.min(damage);self.enemy.hp-=dealt;self.enemy_took_phys=dealt;}
        false
    }
    pub(super) fn authored_future_attack_steps(&mut self, dex:&Pokedex, victim:bool, attacker:bool,
        move_name:&str, damage:u16, had_sub:bool, steps:&mut Vec<Step>) {
        if damage == 0 || had_sub { return; }
        self.studio_held_hit_timed(victim, steps);
        if let Some(mv) = dex.move_(move_name) {
            steps.extend(self.authored_hit_steps(victim, AbilityTrigger::DamageTaken, mv, is_physical(mv)));
            steps.extend(self.authored_hit_steps(attacker, AbilityTrigger::DamageDealt, mv, is_physical(mv)));
        }
    }

    pub(super) fn apply_future_attack_damage(&mut self,pokedex:&Pokedex,player:bool,damage:u16,steps:&mut Vec<Step>) {
        self.apply_future_attack_damage_for(pokedex, player, damage, steps, None);
    }

    pub(super) fn apply_future_attack_damage_for(&mut self,pokedex:&Pokedex,player:bool,damage:u16,
        steps:&mut Vec<Step>, source:Option<(bool, &str)>) {
        let had_sub=(if player {self.player_sub}else {self.enemy_sub})>0;
        let broke=self.write_future_attack_hp(player,damage);
        if had_sub {
            if broke {
                steps.push(Step::PlayLabelAnim {label:"General_SubstituteFade",attacker_is_player:player,target_is_player:player,controller_behind_substitute:true});
                let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
                steps.push(Step::ShowTextPage(format!("{name}'s"),"SUBSTITUTE faded!".into()));
            }
            return;
        }
        if let Some((attacker, move_name)) = source {
            self.authored_future_attack_steps(pokedex, player, attacker, move_name, damage, false, steps);
        }
        if (if player {self.player.hp}else {self.enemy.hp})==0 {self.faint_followup(pokedex,!player,steps);}
    }

    /// Cmd_datahpupdate accumulates positive damage unless SKIP_DMG_TRACK
    /// is set. Substitute damage returns before that accumulation. Ordinary
    /// end-of-turn damage therefore does not call this helper; Liquid Ooze's
    /// second HP update can, after the first update consumed the skip flag.
    /// jumpifnodamage / doubledamagedealtifdamaged: in singles these
    /// damage buckets belong to the sole opponent, including Liquid Ooze.
    pub(super) fn took_body_damage(&self, player: bool) -> bool {
        if player {self.player_took_phys!=0 || self.player_took_special!=0}
        else {self.enemy_took_phys!=0 || self.enemy_took_special!=0}
    }

    pub(super) fn bide_feed(&mut self, is_player: bool, dmg: u32) {
        if is_player {
            if self.bide_phase != 0 {
                self.bide_stored = self.bide_stored.saturating_add(dmg);
            }
        } else if self.enemy_bide_phase != 0 {
            self.enemy_bide_stored = self.enemy_bide_stored.saturating_add(dmg);
        }
    }
}
