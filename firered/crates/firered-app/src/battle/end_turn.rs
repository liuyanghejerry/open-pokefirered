//! End turn for single battles and field menus.

use super::*;

impl Battle {

    /// Resume one original table slot only after its presentation completes.
    pub(super) fn advance_single_endturn(&mut self,pokedex:&Pokedex,mut cursor:u8,order:[bool;2],was_alive:[bool;2],steps:&mut Vec<Step>) {
        loop {
        // checkteamslost returns to BattleTurnPassed with a nonzero outcome;
        // the remaining field/battler slots must not run in that case.
        let p_alive=self.player.hp>0 || self.party.iter().skip(1).any(|m|m.hp>0 && !m.is_egg);
        let e_alive=self.enemy.hp>0 || self.is_trainer && self.enemy_queue.iter().any(|m|m.hp>0 && !m.is_egg);
        if cursor<48 && (!p_alive || !e_alive) {cursor=48;}
        match cursor {
            0=>self.ent_side_timers(steps),
            1|2=>self.ent_wish(order[usize::from(cursor-1)],steps),
            3=>self.ent_weather_timer(steps),
            4|5=>self.ent_weather_chip(pokedex,order[usize::from(cursor-4)],steps),
            6..=47=>{
                let slot=cursor-6;let player=order[usize::from(slot/21)];
                if (if player {self.player.hp}else {self.enemy.hp})>0 {
                    match slot%21 {
                        0=>self.ent_ingrain(player,steps),
                        1=>self.ent_rain_dish(player,steps),
                        2=>self.ent_speed_boost(player,steps),
                        3=>self.ent_shed_skin(player,steps),
                        4=>self.ent_truant(player),
                        5=>self.ent_leftovers(player,steps),
                        6=>self.ent_items(player,false,steps),
                        7=>self.ent_leech_seed(player,steps),
                        8=>self.ent_poison_burn(player,steps),
                        9=>self.ent_nightmares(player,steps),
                        10=>self.ent_curse(player,steps),
                        11=>self.ent_wrap(player,steps),
                        12=>self.ent_uproar(player,steps),
                        13=>self.ent_thrash(player,steps),
                        14=>self.ent_disable(player,steps),
                        15=>self.ent_encore(player,steps),
                        16=>self.ent_lock_on(player,steps),
                        17=>self.ent_charge(player,steps),
                        18=>self.ent_taunt(player,steps),
                        19=>self.ent_yawn(player,steps),
                        20=>self.ent_items(player,true,steps),
                        _=>unreachable!(),
                    }
                }
            }
            48=>self.resolve_residual_faints(pokedex,was_alive,steps),
            49=>self.ent_future_attack(pokedex,steps),
            50=>self.ent_perish(pokedex,order[0],steps),
            51=>self.ent_perish(pokedex,order[1],steps),
            52=>{
                self.enemy_truant_late_entry=false;
                if !self.finish_perish_pass(steps) {
                    self.single_forecast_steps(steps);
                    if steps.is_empty() {self.battle_turn+=1;}
                    else {steps.push(Step::AdvanceSingleEndTurn {cursor:53,order,was_alive});}
                }
                return;
            },
            53=>{self.battle_turn+=1;return;},
            _=>unreachable!("end-turn table cursor"),
        }
        if steps.iter().any(|s|matches!(s,Step::End(_))) {self.enemy_truant_late_entry=false;return;}
        cursor+=1;
        // The original DoField/DoBattlerEndTurnEffects loops over silent
        // slots in the same invocation; only an actual script yields.
        if !steps.is_empty() {steps.push(Step::AdvanceSingleEndTurn {cursor,order,was_alive});return;}
        }
    }

    /// Poison/burn script: printer, fixed wait, status controller, healthbar,
    /// actual datahp write, acknowledgement. Passive damage bypasses dolls
    /// and does not enter physical/special/Bide damage buckets.
    pub(super) fn endturn_heal_caption(&self,player:bool,kind:u8)->Vec<String> {
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
        match kind {
            0=>vec![format!("{name} absorbed"),"nutrients with its roots!".into()],
            1=>vec![format!("{name}'s RAIN DISH"),"restored its HP a little!".into()],
            2=>vec![format!("{name}'s LEFTOVERS"),"restored its HP a little!".into()],
            3=>vec![format!("{}'s WISH",self.wish_caster_name(player)),"came true!".into()],
            _=>unreachable!("end-turn healing kind"),
        }
    }
    pub(super) fn queue_endturn_heal(&mut self,player:bool,amount:u16,kind:u8,steps:&mut Vec<Step>) {
        let mon=if player {&self.player}else {&self.enemy};
        if amount==0 || mon.hp==0 || mon.hp>=mon.max_hp {return;}
        let start=mon.hp;let target=start.saturating_add(amount).min(mon.max_hp);
        if self.live_endturn_execution {steps.push(Step::ArmSingleEndTurnHeal {player,start,target,kind});}
        else {
            if player {self.player.hp=target;}else {self.enemy.hp=target;}
            steps.push(Step::ShowText(self.endturn_heal_caption(player,kind).join("\n")));
        }
    }
    pub(super) fn tick_single_endturn_heal(&mut self,input:&InputState)->bool {
        let Some(mut p)=self.single_endturn_heal.take() else {return false;};
        match p.phase {
            0=>{
                if self.native_general_animation_active() {
                } else if let Some(anim)=self.move_anim.as_mut() {
                    let before=anim.sfx_log.len();
                    anim.tick_shared(&mut self.rng);
                    for cue in &anim.sfx_log[before..] {self.pending_sfx.push(crate::sfx::SfxRequest::panned(cue.song as u16,cue.pan as i8,crate::sfx::SfxSource::MoveAnim));}
                    if anim.is_done() {self.move_anim=None;p.phase=1;}
                } else {
                    p.phase=1;
                }
            }
            1=>{self.show_box(self.endturn_heal_caption(p.player,p.kind));p.phase=2;}
            2=>{
                if self.message_typed() {p.phase=3;p.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            3=>{p.wait+=1;if p.wait>=B_WAIT_TIME_LONG {p.phase=if p.kind==3 && p.start==p.target {10}else {4};p.wait=0;}},
            4=>{
                let id=usize::from(!p.player);self.hp_show[id]=None;self.strike_hp_target[id]=None;self.hp_hold_recoil[id]=false;
                self.hp_anim=Some((!p.player,i32::from(p.start),p.target));p.phase=5;
            }
            5=>{if self.hp_anim.is_none() {self.hp_show[usize::from(!p.player)]=Some(p.target);p.phase=6;}},
            6=>{
                if p.player {self.player.hp=p.target;if let Some(mon)=self.party.first_mut() {mon.hp=p.target;}self.sync_low_hp_sound();}
                else {self.enemy.hp=p.target;}
                self.hp_show[usize::from(!p.player)]=None;p.phase=7;
            }
            7 if p.kind==3=>{self.show_box(self.wish_result_caption(p.player,false));p.phase=8;},
            8=>{
                if self.message_typed() {p.phase=9;p.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            9=>{p.wait+=1;if p.wait>=B_WAIT_TIME_LONG {self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;}},
            10=>{p.wait+=1;if p.wait>=32 {self.show_box(self.wish_result_caption(p.player,true));p.phase=8;}},
            _=>{self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;}
        }
        self.single_endturn_heal=Some(p);true
    }

    pub(super) fn tick_single_endturn_weather(&mut self,input:&InputState)->bool {
        let Some(mut p)=self.single_endturn_weather.take() else {return false;};
        match p.phase {
            0=>{
                if self.message_typed() {p.phase=1;p.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            1=>{
                p.wait+=1;
                if p.wait>=B_WAIT_TIME_LONG {
                    p.wait=0;
                    if self.anim_on {
                        let (native_anim,label)=match p.weather {
                            1=>(crate::battle_sendout::GeneralAnimation::Rain,"General_Rain"),
                            2=>(crate::battle_sendout::GeneralAnimation::Sun,"General_Sun"),
                            3=>(crate::battle_sendout::GeneralAnimation::Sandstorm,"General_Sandstorm"),
                            _=>(crate::battle_sendout::GeneralAnimation::Hail,"General_Hail"),
                        };
                        if !self.queue_native_general_animation(native_anim,true,false) {
                            self.single_weather_animation(label,0,0);
                        }
                        p.phase=2;
                    } else {
                        p.phase=3;
                    }
                }
            }
            2=>{
                if self.native_general_animation_active() {
                } else if let Some(anim)=self.move_anim.as_mut() {
                    let before=anim.sfx_log.len();
                    anim.tick_shared(&mut self.rng);
                    for cue in &anim.sfx_log[before..] {self.pending_sfx.push(crate::sfx::SfxRequest::panned(cue.song as u16,cue.pan as i8,crate::sfx::SfxSource::MoveAnim));}
                    if anim.is_done() {
                        self.move_anim=None;
                        self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
                    }
                } else {
                    self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
                }
            }
            _=>{
                p.wait+=1;
                if p.wait>=32 {
                    self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
                }
            }
        }
        self.single_endturn_weather=Some(p);true
    }

    pub(super) fn tick_single_residual(&mut self,input:&InputState)->bool {
        let Some(mut p)=self.single_residual.take() else {return false;};
        match p.phase {
            0=>{
                if self.message_typed() {p.phase=1;p.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            1=>{
                p.wait+=1;
                if p.wait>=B_WAIT_TIME_LONG {
                    if p.kind==4 {self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;}
                    if p.kind==3 || p.kind==5 {p.phase=3;self.single_residual=Some(p);return true;}
                    let sub=if p.player {self.player_sub}else {self.enemy_sub};
                    if sub==0 && semi_target_move(self,!p.player).is_none() {
                        let label=match p.kind {1=>"Status_Nightmare",2=>"Status_Curse",_ if p.status==StatusCondition::Burn=>"Status_Burn",_=>"Status_Poison"};
                        let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,p.player,p.player,0).expect("original status animation");
                        anim.species=[self.player.species.clone(),self.enemy.species.clone()];
                        anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                        self.move_anim=Some(Box::new(anim));p.phase=2;
                    } else {p.phase=3;}
                }
            }
            2=>{
                let anim=self.move_anim.as_mut().expect("active residual status animation");let before=anim.sfx_log.len();
                anim.tick_shared(&mut self.rng);
                for cue in &anim.sfx_log[before..] {self.pending_sfx.push(crate::sfx::SfxRequest::panned(cue.song as u16,cue.pan as i8,crate::sfx::SfxSource::MoveAnim));}
                if anim.is_done() {self.move_anim=None;p.phase=3;}
            }
            3=>{
                let id=usize::from(!p.player);self.hp_show[id]=None;self.strike_hp_target[id]=None;self.hp_hold_recoil[id]=false;
                self.hp_anim=Some((!p.player,i32::from(p.start),p.start.saturating_sub(p.damage.min(10000))));p.phase=4;
            }
            4=>{
                if self.hp_anim.is_none() {self.hp_show[usize::from(!p.player)]=Some(p.start.saturating_sub(p.damage.min(10000)));p.phase=5;}
            }
            5=>{
                let hp=p.start.saturating_sub(p.damage);
                if p.player {self.player.hp=hp;if let Some(mon)=self.party.first_mut() {mon.hp=hp;}}
                else {self.enemy.hp=hp;}
                // PlayerHandleSetMonData refreshes low-HP audio after the
                // actual party HP write, before controller acknowledgement.
                if p.player {self.sync_low_hp_sound();}
                self.hp_show[usize::from(!p.player)]=None;p.phase=6;
            }
            7=>{
                let anim=self.move_anim.as_mut().expect("active wrap animation");let before=anim.sfx_log.len();anim.tick_shared(&mut self.rng);
                for cue in &anim.sfx_log[before..] {self.pending_sfx.push(crate::sfx::SfxRequest::panned(cue.song as u16,cue.pan as i8,crate::sfx::SfxSource::MoveAnim));}
                if anim.is_done() {self.move_anim=None;p.phase=8;}
            }
            8=>{let caption=self.wrap_residual_caption.take().expect("deferred wrap caption");self.show_box(caption);p.phase=0;},
            _=>{self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;}
        }
        self.single_residual=Some(p);true
    }

    /// The true ItemBattleEffects predicate owns this receipt. Callers must
    /// not reconstruct an item child from a caption, HP delta or item name.
    pub(super) fn ent_items_report(&mut self, is_player: bool, move_turn: bool, steps: &mut Vec<Step>) -> bool {
        if !move_turn {
            let mon = if is_player { &mut self.player } else { &mut self.enemy };
            if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(mon,"turn_end_heal",Some(if is_player { self.player_status } else { self.enemy_status })) {
                if effect.consumed.is_some() {
                    if is_player { self.player_last_consumed = effect.consumed; } else { self.enemy_last_consumed = effect.consumed; }
                }
                steps.push(Step::ShowText(effect.text));
            }
        }
let (item, status, hp, max_hp) = if is_player {
    (self.player.held_item.clone(), self.player_status, self.player.hp, self.player.max_hp)
} else {
    (self.enemy.held_item.clone(), self.enemy_status, self.enemy.hp, self.enemy.max_hp)
};
let Some(raw_item) = item else { return false };
let effect_name = (if is_player {self.player.held_behavior()} else {self.enemy.held_behavior()}).unwrap_or(&raw_item).to_owned();
let enigma_param = if is_player { self.player.held_enigma_param() } else { self.enemy.held_enigma_param() };
let item = if raw_item == "ENIGMA_BERRY" {
    if is_player { self.player.held_display_name(firered_data::ItemDb::shared()) }
    else { self.enemy.held_display_name(firered_data::ItemDb::shared()) }
} else {
    raw_item
};
let confusion = if is_player { self.player_confusion } else { self.enemy_confusion };
let own_tempo = if is_player { self.player.ability.as_deref() } else { self.enemy.ability.as_deref() } == Some("OWN_TEMPO");
let status_cure = match effect_name.as_str() {
    "CHERI_BERRY" => matches!(status, StatusCondition::Paralysis),
    "CHESTO_BERRY" => matches!(status, StatusCondition::Sleep(_)),
    "PECHA_BERRY" => matches!(status, StatusCondition::Poison),
    "RAWST_BERRY" => matches!(status, StatusCondition::Burn),
    "ASPEAR_BERRY" => matches!(status, StatusCondition::Freeze),
    "PERSIM_BERRY" => confusion > 0,
    "LUM_BERRY" => !status.is_none() || confusion > 0,
    _ => false,
};
let crisis = hp > 0 && hp as u32 * 2 <= max_hp as u32;
let heal = if crisis && !move_turn {
    // `HOLD_EFFECT_RESTORE_HP` (battle_util.c:2562-2572): the item's own
    // param is the flat heap — ORAN 10, SITRUS 30 (`src/data/items.json`),
    // BERRY_JUICE 20 (the same branch; M1077).
    match effect_name.as_str() {
        "ORAN_BERRY" => u16::from(enigma_param.unwrap_or(10)),
        "SITRUS_BERRY" => 30,
        "BERRY_JUICE" => 20,
        _ => 0,
    }
} else {
    0
};
// ── M1076: the remaining ITEMEFFECT_NORMAL arms ──
let stages = if is_player { &self.player_stages } else { &self.enemy_stages };
// Flavor berries (FIGY/WIKI/MAGO/AGUAV/IAPAPA): at ≤ 1/2 HP, heal
// `maxHP / param(8)` (at least 1) and — when the eater's nature dislikes
// that flavor (`GetFlavorRelationByPersonality(personality, flavor) < 0`,
// pokemon.c:5959) — confuse it on the way (`BattleScript_BerryConfuseHealEnd2`,
// battle_scripts_1.s:4346-4358).
let flavor = firered_data::battle::flavor_berry_flavor(&effect_name);
let flavor_heal = if crisis && !move_turn && flavor.is_some() {
    (max_hp / 8).max(1)
} else {
    0
};
let flavor_confuses = flavor_heal > 0
    && flavor
        .map(|f| {
            let nature = if is_player { self.player.nature } else { self.enemy.nature };
            firered_data::battle::flavor_relation(nature, f) < 0
        })
        .unwrap_or(false);
// Pinch stat berries: at ≤ maxHP/4 (param 4), one stage, stat below +6.
let pinch = if !move_turn && hp > 0 && (hp as u32) * 4 <= max_hp as u32 {
    firered_data::battle::pinch_stat_berry(&effect_name).filter(|k| stage_of(stages, *k) < 6)
} else {
    None
};
// STARF: the same trigger, +2 on a random atk..spDef that isn't maxed
// (the ROM's do-while re-rolls until it finds one).
let starf = effect_name == "STARF_BERRY"
    && !move_turn
    && hp > 0
    && (hp as u32) * 4 <= max_hp as u32
    && [
        StatKind::Attack,
        StatKind::Defense,
        StatKind::Speed,
        StatKind::SpAtk,
        StatKind::SpDef,
    ]
    .iter()
    .any(|k| stage_of(stages, *k) < 6);
// LANSAT: grants FOCUS_ENERGY (STATUS2_FOCUS_ENERGY) at the same blood line.
let focus_up = effect_name == "LANSAT_BERRY"
    && !move_turn
    && hp > 0
    && (hp as u32) * 4 <= max_hp as u32
    && !(if is_player { self.player_focus } else { self.enemy_focus });
// WHITE_HERB: every lowered stage snaps back to neutral.
let restore_stats = effect_name == "WHITE_HERB"
    && [
        StatKind::Attack,
        StatKind::Defense,
        StatKind::Speed,
        StatKind::SpAtk,
        StatKind::SpDef,
        StatKind::Accuracy,
        StatKind::Evasion,
    ]
    .iter()
    .any(|k| stage_of(stages, *k) < 0);
// MENTAL_HERB: `HOLD_EFFECT_CURE_ATTRACT` — Gen III's herb sheds
// infatuation only (no taunt/encore/disable arm exists in this ROM).
let cure_attract = effect_name == "MENTAL_HERB"
    && (if is_player { self.player_love } else { self.enemy_love }) > 0;
// LEPPA_BERRY: restores 10 PP on the first exhausted move.
let mut pp_restored = false;
if effect_name == "LEPPA_BERRY" && !move_turn {
    let moves = if is_player { &self.player.moves } else { &self.enemy.moves };
    if moves.iter().any(|(_, pp)| *pp == 0) {
        pp_restored = true;
    }
}
if status_cure
    || heal > 0
    || pp_restored
    || flavor_heal > 0
    || pinch.is_some()
    || starf
    || focus_up
    || restore_stats
    || cure_attract
{
    // Original ItemBattleEffects ITEMEFFECT_NORMAL tail (:2822-2843) and
    // ON_SWITCH_IN White Herb (:2553) assign the actual attacker and never
    // restore it. This may change the later ActionFinished cleanup bank.
    self.native_single_action_actor(usize::from(!is_player));
    // The sleep berries clear the nightmare with the sleep
    // (`HOLD_EFFECT_CURE_SLP` :2757-2762 and `HOLD_EFFECT_CURE_STATUS`'s
    // sleep arm :2774-2779 both `status2 &= ~STATUS2_NIGHTMARE`).
    let was_asleep = matches!(status, StatusCondition::Sleep(_));
    let clears_nightmare = was_asleep && matches!(effect_name.as_str(), "CHESTO_BERRY" | "LUM_BERRY");
    let eater = if is_player { self.player.display_name().to_string() } else { self.foe_name() };
    if status_cure && effect_name != "PERSIM_BERRY" {
        if is_player { self.player_toxic_turns = 0; } else { self.enemy_toxic_turns = 0; }
    }
    // The apply half reads/writes the eater's own fields; a STARF pick rolls
    // its stat here (`Random() % NUM_STATS-1` until the slot isn't maxed).
    let (stages, love, focus, nightmare, status_slot, confusion_slot, hp_slot, moves) = if is_player {
        (
            &mut self.player_stages,
            &mut self.player_love,
            &mut self.player_focus,
            &mut self.player_nightmare,
            &mut self.player_status,
            &mut self.player_confusion,
            &mut self.player.hp,
            &mut self.player.moves,
        )
    } else {
        (
            &mut self.enemy_stages,
            &mut self.enemy_love,
            &mut self.enemy_focus,
            &mut self.enemy_nightmare,
            &mut self.enemy_status,
            &mut self.enemy_confusion,
            &mut self.enemy.hp,
            &mut self.enemy.moves,
        )
    };
    if status_cure {
        if effect_name != "PERSIM_BERRY" { *status_slot = StatusCondition::None; }
        if matches!(effect_name.as_str(), "PERSIM_BERRY" | "LUM_BERRY") { *confusion_slot = 0; }
        if clears_nightmare {
            *nightmare = false;
        }
    }
    if heal > 0 {
        *hp_slot = (*hp_slot + heal).min(max_hp);
    }
    let mut became_confused = false;
    if flavor_heal > 0 {
        *hp_slot = (*hp_slot + flavor_heal).min(max_hp);
        if flavor_confuses && *confusion_slot == 0 && !own_tempo {
            *confusion_slot = 2 + self.rng.next(4) as u8;
            became_confused = true;
        }
    }
    if pp_restored {
        let pp_ups = if is_player { self.player.pp_ups } else { self.enemy.pp_ups };
        if let Some((slot, (mv_name, pp))) = moves.iter_mut().enumerate().find(|(_, (_, p))| *p == 0) {
            let max_pp = firered_data::Pokedex::shared()
                .move_(mv_name)
                .map(|mv| (u16::from(mv.pp) * (5 + u16::from(pp_ups[slot].min(3))) / 5) as u8)
                .unwrap_or(u8::MAX);
            *pp = enigma_param.unwrap_or(10).min(max_pp);
        }
    }
    if let Some(kind) = pinch {
        stages.modify(kind, 1);
        steps.push(Step::ShowText(format!(
            "Using its {item}, {eater}'s {} rose!",
            stat_label(kind)
        )));
    }
    if starf {
        // The ROM draws `Random() % 5` and re-rolls while that stat is maxed.
        let pool = [
            StatKind::Attack,
            StatKind::Defense,
            StatKind::Speed,
            StatKind::SpAtk,
            StatKind::SpDef,
        ];
        let kind = loop {
            let k = pool[self.rng.next(5) as usize];
            if stage_of(stages, k) < 6 {
                break k;
            }
        };
        stages.modify(kind, 2);
        steps.push(Step::ShowText(format!(
            "Using its {item}, {eater}'s {} sharply rose!",
            stat_label(kind)
        )));
    }
    if focus_up {
        *focus = true;
        steps.push(Step::ShowText(format!("{eater} used its {item} to get pumped!")));
    }
    if restore_stats {
        stages.restore_lowered();
        steps.push(Step::ShowText(format!("{eater}'s {item} restored its status!")));
    }
    if cure_attract {
        *love = 0;
        steps.push(Step::ShowText(format!("{eater}'s {item} cured its infatuation!")));
    }
    if is_player {
        self.player_last_consumed = self.player.held_item.take();
        // Native removeitem/REQUEST_HELDITEM updates the permanent active
        // row too. party[0] follows live switches; origin is export identity.
        self.write_single_item_packet(0, None);
        if status_cure && effect_name != "PERSIM_BERRY" {
            // ITEM_STATUS_CHANGE's REQUEST_STATUS_BATTLE is independent of
            // temporary Transform/Mimic moves and never copies the whole Mon.
            self.player.status = status_option(self.player_status);
            self.party[0].status = self.player.status;
        }
        if heal > 0 || flavor_heal > 0 {
            self.party[0].hp = self.player.hp;
        }
    } else {
        self.enemy_last_consumed = self.enemy.held_item.take();
        self.write_single_item_packet(1, None);
    }
    steps.push(Step::ShowText(format!("It ate its {}!", item)));
    if became_confused {
        // `BattleScript_BerryConfuseHealEnd2`'s "…became confused!" line.
        steps.push(Step::ShowText(format!("{eater} became confused!")));
    }
    true
} else { false }
    }

    /// ENDTURN_POISON / ENDTURN_BAD_POISON / ENDTURN_BURN (battle_util.c:805-870).
    pub(super) fn ent_poison_burn(&mut self, is_player: bool, steps: &mut Vec<Step>) {
let toxic_ticks = if is_player {
    self.player_toxic_turns
} else {
    self.enemy_toxic_turns
};
let (status, hp, max_hp) = if is_player {
    (self.player_status, &mut self.player.hp, self.player.max_hp)
} else {
    (self.enemy_status, &mut self.enemy.hp, self.enemy.max_hp)
};
let toxic = status==StatusCondition::Poison && toxic_ticks>0;
let dmg = if toxic {
    // Original truncates the base before scaling.
    (max_hp / 16).max(1) * u16::from(toxic_ticks.min(15))
} else {
    residual_damage(status, max_hp)
};
if dmg > 0 && *hp > 0 {
    if toxic && toxic_ticks < 15 {
        if is_player {
            self.player_toxic_turns += 1;
        } else {
            self.enemy_toxic_turns += 1;
        }
    }
    if self.live_endturn_execution {
        steps.push(Step::ArmSingleResidual {is_player,start:*hp,damage:dmg,status});
        steps.push(Step::TrySingleResidualFaint {player:is_player});
        return;
    }
    let left = hp.saturating_sub(dmg);
    *hp = left;
    // `BattleScript_PoisonTurnDmg` / `BurnTurnDmg` reach
    // `BattleScript_DoTurnDmg`'s `datahpupdate BS_ATTACKER` (:3681-3685).
    // SKIP_DMG_TRACK: this residual does not fill Bide.
    steps.push(Step::Residual { is_player, damage: dmg, status });
    if left == 0 {
        steps.push(Step::Faint { enemy_fainted: !is_player });
    }
}
    }

    /// Original NIGHTMARE slot also clears the volatile once awake.
    pub(super) fn ent_nightmares(&mut self,player:bool,steps:&mut Vec<Step>) {
        let (status,flag,hp)=if player {(self.player_status,self.player_nightmare,self.player.hp)}else {(self.enemy_status,self.enemy_nightmare,self.enemy.hp)};
        if !flag || hp==0 {return;}
        if matches!(status,StatusCondition::Sleep(n) if n>0) {self.queue_volatile_residual(player,true,steps);}
        else {if player {self.player_nightmare=false;}else {self.enemy_nightmare=false;}}
    }
    pub(super) fn ent_curse(&mut self,player:bool,steps:&mut Vec<Step>) {
        if if player {self.player_cursed}else {self.enemy_cursed} {self.queue_volatile_residual(player,false,steps);}
    }
    pub(super) fn volatile_residual_caption(&self,player:bool,nightmare:bool)->Vec<String> {
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
        if nightmare {vec![format!("{name} is locked"),"in a NIGHTMARE!".into()]}
        else {vec![format!("{name} is afflicted"),"by the CURSE!".into()]}
    }
    pub(super) fn queue_volatile_residual(&mut self,player:bool,nightmare:bool,steps:&mut Vec<Step>) {
        let mon=if player {&self.player}else {&self.enemy};if mon.hp==0 {return;}
        let start=mon.hp;let damage=(mon.max_hp/4).max(1);
        if self.live_endturn_execution {
            steps.push(Step::ArmSingleVolatileResidual {player,start,damage,nightmare});steps.push(Step::TrySingleResidualFaint {player});
        } else {
            if player {self.player.hp=start.saturating_sub(damage);}else {self.enemy.hp=start.saturating_sub(damage);}
            steps.push(Step::ShowText(self.volatile_residual_caption(player,nightmare).join("\n")));
            if start<=damage {steps.push(Step::Faint {enemy_fainted:!player});}
        }
    }

    /// ENDTURN_INGRAIN: animation, caption, bar/data heal.
    pub(super) fn ent_ingrain(&mut self,player:bool,steps:&mut Vec<Step>) {
        if if player {self.player_ingrain}else {self.enemy_ingrain} {
            let max=if player {self.player.max_hp}else {self.enemy.max_hp};
            self.queue_endturn_heal(player,(max/16).max(1),0,steps);
        }
    }

    /// Native STATUS3_PERISH_SONG + timer, compacted into one portable byte:
    /// 0 inactive; 1 active timer0; 2 timer1; 3 timer2; 4 timer3.
    /// This retains native active0 without adding a second independently
    /// mutable flag. Baton Pass and switch clearing already move this byte.
    pub(super) fn try_set_perish_song(&mut self) -> bool {
        let p=self.player.ability.as_deref()!=Some("SOUNDPROOF") && self.player_perish==0;
        let e=self.enemy.ability.as_deref()!=Some("SOUNDPROOF") && self.enemy_perish==0;
        if p {self.player_perish=4;}
        if e {self.enemy_perish=4;}
        p || e
    }

    /// Cmd_trymemento branches before setatkhptozero. The bool is the
    /// native MISS_TYPE == B_MSG_PROTECTED result, not a new Protect pipeline.
    pub(super) fn memento_pre_faint_allowed(&self,player:bool,miss_type_protected:bool)->bool {
        let target=if player {&self.enemy_stages}else {&self.player_stages};
        miss_type_protected || target.attack!=-6 || target.sp_atk!=-6
    }

    /// Selected-target ppreduce leaf used before Memento's trymemento.
    /// The caller owns NO_PPDEDUCT/repeated-action gating. Only positive PP
    /// produces the native permanent controller's party-data assignment.
    pub(super) fn memento_reduce_pp(&mut self,player:bool,name:&str) {
        self.reduce_pp_command(player,name,0,false);
    }

    pub(super) fn perish_song_needs_switch(&self) -> bool {
        // Original ShouldSwitchIfPerishSong: active && native timer==0.
        self.enemy_perish==1
    }

    pub(super) fn perish_count_caption(&self,player:bool,count:u8) -> Vec<String> {
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
        vec![format!("{name}'s PERISH count"),format!("fell to {count}!")]
    }


    /// BattleTurnPassed re-enters HandleFaintedMonActions after each yielded
    /// Perish life script. Reuse its actual EXP/replacement services, without
    /// prematurely retiring the remaining native wish/perish cursor.
    pub(super) fn resolve_perish_faint(&mut self,pokedex:&Pokedex,player:bool,steps:&mut Vec<Step>) {
        let mut after=Vec::new();
        self.resolve_residual_faints(pokedex,[player,!player],&mut after);
        // Native checkteamslost may set the outcome here, but BattleTurnPassed
        // still calls HandleWishPerishSongOnTurnEnd until its cursor is done.
        // Publish the combined final team result only after that continuation.
        after.retain(|s|!matches!(s,Step::End(_)));
        steps.extend(after);
    }

    pub(super) fn finish_perish_pass(&self,steps:&mut Vec<Step>) -> bool {
        let p=self.player.hp>0 || self.party.iter().skip(1).any(|m|m.hp>0 && !m.is_egg);
        let e=self.enemy.hp>0 || self.is_trainer && self.enemy_queue.iter().any(|m|m.hp>0 && !m.is_egg);
        let outcome=match (p,e) {
            (false,false)=>Some(BattleOutcome::Drew),
            (false,true)=>Some(BattleOutcome::Lost),
            (true,false)=>Some(BattleOutcome::Won),
            (true,true)=>None,
        };
        if let Some(value)=outcome {steps.push(Step::End(value));true}else{false}
    }

    /// HandleWishPerishSongOnTurnEnd: yield the requested count/life script,
    /// then let the actual faint/EXP/replacement owner run before continuing.
    pub(super) fn ent_perish(&mut self,pokedex:&Pokedex,player:bool,steps:&mut Vec<Step>) {
        // Current portable absence projection; native has a separate mask.
        let hp=if player {self.player.hp}else{self.enemy.hp};
        if hp==0 {return;}
        let timer=if player {&mut self.player_perish}else{&mut self.enemy_perish};
        if *timer==0 {return;}
        let count=*timer-1;
        *timer-=1;
        if count==0 && self.live_endturn_execution {
            steps.push(Step::ArmSinglePerish {player,start:hp});
            steps.push(Step::TrySingleResidualFaint {player});
            steps.push(Step::FinishSinglePerish {player});
            return;
        }
        steps.push(Step::ShowText(self.perish_count_caption(player,count).join("\n")));
        if count==0 {
            if player {self.player.hp=0;self.party[0].hp=0;}else{self.enemy.hp=0;}
            steps.push(Step::Faint {enemy_fainted:!player});
            self.resolve_perish_faint(pokedex,player,steps);
        }
    }

    /// WISH belongs to the battler position, survives switching, and uses
    /// the recipient's max HP (Gen III); a fainted recipient is never revived.
    pub(super) fn ent_wish(&mut self,player:bool,steps:&mut Vec<Step>) {
        let counter=if player {&mut self.player_wish}else {&mut self.enemy_wish};
        if *counter==0 {return;}*counter-=1;if *counter!=0 {return;}
        let mon=if player {&self.player}else {&self.enemy};
        if mon.hp==0 {return;}
        let start=mon.hp;let target=start.saturating_add((mon.max_hp/2).max(1)).min(mon.max_hp);
        if self.live_endturn_execution {steps.push(Step::ArmSingleEndTurnHeal {player,start,target,kind:3});}
        else {
            steps.push(Step::ShowText(self.endturn_heal_caption(player,3).join("\n")));
            if player {self.player.hp=target;}else {self.enemy.hp=target;}
            steps.push(Step::ShowText(self.wish_result_caption(player,start==target).join("\n")));
        }
    }
    pub(super) fn wish_caster_name(&self,player:bool)->String {
        self.wish_names[usize::from(!player)].clone().unwrap_or_else(||self.original_wish_caster_name(player))
    }
    pub(super) fn original_wish_caster_name(&self,player:bool)->String {
        if player {self.party[0].display_name().to_string()}
        else {format!("{}{}",if self.is_trainer {"Foe "}else {"Wild "},self.enemy_transform_original.as_deref().unwrap_or(&self.enemy).display_name())}
    }
    pub(super) fn wish_result_caption(&self,player:bool,full:bool)->Vec<String> {
        // HANDLE_NICKNAME_STRING_CASE reads the original party nickname,
        // including while the current battler is transformed.
        let mon=self.healthbox_mon(player);
        let name=if player {mon.display_name().to_string()}else {format!("{}{}",if self.is_trainer {"Foe "}else {"Wild "},mon.display_name())};
        if full {vec![format!("{name}'s"),"HP is full!".into()]}
        else {vec![format!("{name} regained"),"health!".into()]}
    }

    /// ENDTURN_ITEMS1 — LEFTOVERS is retained, not consumed.
    pub(super) fn ent_leftovers(&mut self,player:bool,steps:&mut Vec<Step>) {
        let mon=if player {&self.player}else {&self.enemy};
        if mon.held_behavior()==Some("LEFTOVERS") {self.queue_endturn_heal(player,(mon.max_hp/16).max(1),2,steps);}
    }

    /// ENDTURN_ABILITIES — SPEED_BOOST (`battle_util.c:1858`: `isFirstTurn != 2`).
    pub(super) fn ent_speed_boost(&mut self, is_player: bool, steps: &mut Vec<Step>) {
let (boosted, first_turn) = if is_player {
    (self.player.ability.as_deref() == Some("SPEED_BOOST"), self.player_first_turn)
} else {
    (self.enemy.ability.as_deref() == Some("SPEED_BOOST"), self.enemy_first_turn)
};
if boosted && first_turn != 2 {
    let (stages, name) = if is_player {
        (&mut self.player_stages, self.player.species.clone())
    } else {
        (&mut self.enemy_stages, self.enemy.species.clone())
    };
    if stages.modify(StatKind::Speed, 1) {
        steps.push(Step::StatChange { is_player_target: is_player, text: format!("{} rose!", "SPEED") });
        let _ = name;
    }
}
    }

    /// Original SHED_SKIN resets the complete status1 and NIGHTMARE.
    pub(super) fn ent_shed_skin(&mut self,player:bool,steps:&mut Vec<Step>) {
        let ability=if player {self.player.ability.as_deref()}else {self.enemy.ability.as_deref()};
        if ability!=Some("SHED_SKIN") {return;}
        let old_status=if player {self.player_status}else {self.enemy_status};
        if old_status.is_none() || self.rng.next(3)!=0 {return;}
        if player {
            self.player_status=StatusCondition::None;self.player.status=None;self.player_toxic_turns=0;self.player_nightmare=false;
            if let Some(mon)=self.party.first_mut() {mon.status=None;}
        } else {self.enemy_status=StatusCondition::None;self.enemy.status=None;self.enemy_toxic_turns=0;self.enemy_nightmare=false;}
        if self.live_endturn_execution {steps.push(Step::ArmSingleShedSkin {player,old_status});}
        else {steps.push(Step::ShowText(self.shed_skin_caption(player,old_status).join("\n")));}
    }

    pub(super) fn shed_skin_caption(&self,player:bool,status:StatusCondition)->Vec<String> {
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};
        let condition=match status {
            StatusCondition::Poison=>"poison",StatusCondition::Burn=>"burn",StatusCondition::Sleep(_)=>"sleep",
            StatusCondition::Paralysis=>"paralysis",StatusCondition::Freeze=>"ice",_=>"status",
        };
        vec![format!("{name}'s SHED SKIN"),format!("cured its {condition} problem!")]
    }

    pub(super) fn tick_single_shed_skin(&mut self,input:&InputState)->bool {
        let Some(mut p)=self.single_shed_skin.take() else {return false;};
        match p.phase {
            0=>{
                if self.message_typed() {p.phase=1;p.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            1=>{p.wait+=1;if p.wait>=B_WAIT_TIME_LONG {p.phase=2;}},
            2=>{p.phase=3;}, // updatestatusicon, then its controller acknowledgement
            _=>{self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;},
        }
        self.single_shed_skin=Some(p);true
    }

    /// ENDTURN_UPROAR (battle_util.c:904-950): the racket wakes every sleeping
    /// battler on the field that can hear it, and the shouter either keeps
    /// going or runs out.
    pub(super) fn ent_uproar(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let turns = if is_player { self.player_uproar } else { self.enemy_uproar };
        if turns == 0 {
            return;
        }
        for sleeper in [true, false] {
            let status = if sleeper { self.player_status } else { self.enemy_status };
            let ability = if sleeper {
                self.player.ability.clone()
            } else {
                self.enemy.ability.clone()
            };
            if matches!(status, StatusCondition::Sleep(_))
                && ability.as_deref() != Some("SOUNDPROOF")
            {
                let name = if sleeper {
                    self.player.display_name().to_string()
                } else {
                    self.enemy.display_name().to_string()
                };
                if sleeper {
                    self.player_status = StatusCondition::None;
                    self.player_nightmare = false;
                } else {
                    self.enemy_status = StatusCondition::None;
                    self.enemy_nightmare = false;
                }
                steps.push(Step::ShowText(format!("{name} woke up in the UPROAR!")));
            }
        }
        let couldnt = if is_player { self.player_couldnt_move } else { self.enemy_couldnt_move };
        let name = if is_player {
            self.player.display_name().to_string()
        } else {
            self.enemy.display_name().to_string()
        };
        let left = turns - 1;
        if is_player {
            self.player_uproar = left;
        } else {
            self.enemy_uproar = left;
        }
        if couldnt || left == 0 {
            // Ran out (or lost the turn): the shout ends.
            if is_player {
                self.player_uproar = 0;
                self.forced_move = None;
            } else {
                self.enemy_uproar = 0;
                self.enemy_forced_move = None;
            }
            steps.push(Step::ShowText(format!("{name} calmed down.")));
        } else {
            steps.push(Step::ShowText(format!("{name} is making an UPROAR!")));
        }
    }

    /// ENDTURN_THRASH (battle_util.c:953-1000): the rampage counter drops, a
    /// lost turn cancels the lock outright, and reaching zero without a
    /// confusion leaves the bearer confused from the fatigue.
    pub(super) fn ent_thrash(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let left = if is_player { self.player_rampage } else { self.enemy_rampage };
        if left == 0 {
            return;
        }
        let couldnt = if is_player { self.player_couldnt_move } else { self.enemy_couldnt_move };
        let name = if is_player {
            self.player.display_name().to_string()
        } else {
            self.enemy.display_name().to_string()
        };
        if couldnt {
            if is_player {
                self.player_rampage = 0;
                self.forced_move = None;
            } else {
                self.enemy_rampage = 0;
                self.enemy_forced_move = None;
            }
            return;
        }
        let left = left - 1;
        if is_player {
            self.player_rampage = left;
        } else {
            self.enemy_rampage = left;
        }
        if left == 0 {
            if is_player { self.forced_move = None; } else { self.enemy_forced_move = None; }
            if self.try_confuse(is_player).is_some() {
                steps.push(Step::ShowText(format!("{name} became confused due to fatigue!")));
            }
        }
    }

    /// ENDTURN_DISABLE (battle_util.c:975-1007): the lock ticks down. Losing
    /// the move drops it silently (the ROM matches `disabledMove` against the
    /// moveset first); reaching zero clears it and prints the script's line.
    pub(super) fn ent_disable(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let Some((mv_name, turns)) = (if is_player { self.player_disabled.clone() } else { self.enemy_disabled.clone() }) else {
            return;
        };
        let known = {
            let mon = if is_player { &self.player } else { &self.enemy };
            mon.moves.iter().any(|(n, _)| n == &mv_name)
        };
        if !known {
            if is_player {
                self.player_disabled = None;
            } else {
                self.enemy_disabled = None;
            }
            return;
        }
        let name = if is_player {
            self.player.display_name().to_string()
        } else {
            self.enemy.display_name().to_string()
        };
        if turns <= 1 {
            if is_player {
                self.player_disabled = None;
            } else {
                self.enemy_disabled = None;
            }
            // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
            steps.push(Step::ShowText(format!("{name} is disabled no more!")));
        } else if is_player {
            self.player_disabled = Some((mv_name, turns - 1));
        } else {
            self.enemy_disabled = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_ENCORE (battle_util.c:1008-1016): the same tick, with the ROM's
    /// second escape — the encored move running out of PP ends the lock too.
    pub(super) fn ent_encore(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let Some((mv_name, turns)) = (if is_player { self.player_encore.clone() } else { self.enemy_encore.clone() }) else {
            return;
        };
        let pos=if is_player {self.player_encore_pos}else {self.enemy_encore_pos};
        let cell = {
            let mon = if is_player { &self.player } else { &self.enemy };
            mon.moves.get(pos)
        };
        if cell.is_none_or(|(name,_)|name!=&mv_name) {
            // ENDTURN_ENCORE tests its original physical cell before the
            // decrement. Overwrite expires silently and retains both the
            // position byte and encoreTimerStartValue (battle_util.c:1001).
            if is_player {self.player_encore=None;}else {self.enemy_encore=None;}
            return;
        }
        if cell.is_some_and(|(_,pp)|*pp==0) {
            // The ROM's second exit (battle_util.c:1006-1013): a run-out move
            // clears the lock with the same line as the timer's expiry.
            let name = if is_player {
                self.player.display_name().to_string()
            } else {
                self.enemy.display_name().to_string()
            };
            if is_player {
                self.player_encore = None;
            } else {
                self.enemy_encore = None;
            }
            steps.push(Step::ShowText(format!("{name}'s ENCORE ended!")));
            return;
        }
        let name = if is_player {
            self.player.display_name().to_string()
        } else {
            self.enemy.display_name().to_string()
        };
        if turns <= 1 {
            if is_player {
                self.player_encore = None;
            } else {
                self.enemy_encore = None;
            }
            // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
            steps.push(Step::ShowText(format!("{name}'s ENCORE ended!")));
        } else if is_player {
            self.player_encore = Some((mv_name, turns - 1));
        } else {
            self.enemy_encore = Some((mv_name, turns - 1));
        }
    }

    /// ENDTURN_LOCK_ON (battle_util.c:1017-1021): the sure-hit mark runs down;
    /// the ROM prints nothing when it lapses.
    pub(super) fn ent_lock_on(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let _ = steps;
        if is_player {
            self.player_lock_enemy = self.player_lock_enemy.saturating_sub(1);
        } else {
            self.enemy_lock_player = self.enemy_lock_player.saturating_sub(1);
        }
    }

    /// ENDTURN_CHARGE (battle_util.c:1022-1026): the charge counter runs down
    /// and clears STATUS3_CHARGED_UP at zero — silently, like the ROM.
    pub(super) fn ent_charge(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let _ = steps;
        if is_player {
            self.player_charged = self.player_charged.saturating_sub(1);
        } else {
            self.enemy_charged = self.enemy_charged.saturating_sub(1);
        }
    }

    /// ENDTURN_TAUNT (battle_util.c:1027-1031): the taunt timer runs down and
    /// nothing is printed — the ROM has no "taunt ended" message at all.
    pub(super) fn ent_taunt(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let _ = steps;
        if is_player {
            self.player_taunted = self.player_taunted.saturating_sub(1);
        } else {
            self.enemy_taunted = self.enemy_taunted.saturating_sub(1);
        }
    }

    /// Original WRAP decrements before either damage or the freed page.
    pub(super) fn ent_wrap(&mut self,player:bool,steps:&mut Vec<Step>) {
        let mon=if player {&self.player}else {&self.enemy};let start=mon.hp;let max=mon.max_hp;
        let counter=if player {self.player_trapped}else {self.enemy_trapped};
        if counter==0 || start==0 {return;}
        let left=counter-1;
        let move_name=if player {self.player_wrap_move.clone()}else {self.enemy_wrap_move.clone()}.unwrap_or_else(||"the bind".into());
        if player {self.player_trapped=left;if left==0 {self.player_wrap_move=None;}}
        else {self.enemy_trapped=left;if left==0 {self.enemy_wrap_move=None;}}
        let damage=if left>0 {(max/16).max(1)}else {0};
        if self.live_endturn_execution {
            steps.push(Step::ArmSingleWrapResidual {player,start,damage,move_name,freed:left==0});
            if left>0 {steps.push(Step::TrySingleResidualFaint {player});}
        } else if left==0 {steps.push(Step::ShowText(self.wrap_caption(player,&move_name,true).join("\n")));}
        else {
            if player {self.player.hp=start.saturating_sub(damage);}else {self.enemy.hp=start.saturating_sub(damage);}
            steps.push(Step::Chip {is_player:player,damage,text:format!("is hurt by {}!",move_label(&move_name))});
            if start<=damage {steps.push(Step::Faint {enemy_fainted:!player});}
        }
    }
    pub(super) fn wrap_caption(&self,player:bool,move_name:&str,freed:bool)->Vec<String> {
        let name=if player {self.player.display_name().to_string()}else {self.foe_name()};let move_name=move_label(move_name);
        if freed {vec![format!("{name} was freed"),format!("from {move_name}!")]}
        else {vec![format!("{name} is hurt"),format!("by {move_name}!")]}
    }

    /// ENDTURN_LEECH_SEED (battle_util.c:789-804).
    pub(super) fn ent_leech_seed(&mut self, is_player: bool, steps: &mut Vec<Step>) {
let seeded = if is_player { self.player_seeded } else { self.enemy_seeded };
if !seeded {
    return;
}
// The ROM gates the whole drain on the receiver (the battler that planted
// the seed) still standing: `gBattleMons[gStatuses3[gActiveBattler] &
// STATUS3_LEECHSEED_BATTLER].hp != 0` (src/battle_util.c:789-793). Without
// it a corpse kept sapping — and kept printing the line.
let receiver_hp = if is_player { self.enemy.hp } else { self.player.hp };
if receiver_hp == 0 {
    return;
}
let (victim_hp, victim_max, planter_max) = if is_player {
    (self.player.hp, self.player.max_hp, self.enemy.max_hp)
} else {
    (self.enemy.hp, self.enemy.max_hp, self.player.max_hp)
};
let drain = (victim_max / 8).max(1);
if victim_hp > 0 {
    // The script copies gHpDealt after the victim's datahpupdate, so the
    // receiver heals (or takes LIQUID_OOZE damage) only the HP actually lost.
    let transferred = drain.min(victim_hp);
    let new_victim = victim_hp.saturating_sub(drain);
    // LIQUID_OOZE (data/battle_scripts_1.s:3229): the *victim's*
    // ooze turns the sap into damage on the planter.
    let victim_ability = if is_player {
        self.player.ability.clone()
    } else {
        self.enemy.ability.clone()
    };
    let ooze = abilities::liquid_ooze(victim_ability.as_deref());
    let (new_planter, planter_name) = if ooze {
        let (hp, name) = if is_player {
            (self.enemy.hp, self.enemy.display_name().to_string())
        } else {
            (self.player.hp, self.player.display_name().to_string())
        };
        (hp.saturating_sub(transferred), name)
    } else if is_player {
        ((self.enemy.hp + transferred).min(planter_max), String::new())
    } else {
        ((self.player.hp + transferred).min(planter_max), String::new())
    };
    if is_player {
        self.player.hp = new_victim;
        self.enemy.hp = new_planter;
    } else {
        self.enemy.hp = new_victim;
        self.player.hp = new_planter;
    }
    // DoBattlerEndTurnEffects sets SKIP_DMG_TRACK. The first positive
    // update consumes it; only the later Liquid Ooze update is tracked.
    if ooze {
        self.bide_feed(!is_player, transferred as u32);
        steps.push(Step::ShowText(format!(
            "{planter_name} sucked up the liquid ooze!"
        )));
    } else {
        steps.push(Step::SeedDrain { is_player, damage: transferred });
    }
    if new_victim == 0 {
        steps.push(Step::Faint { enemy_fainted: !is_player });
    }
    if ooze && new_planter == 0 {
        steps.push(Step::Faint { enemy_fainted: is_player });
    }
}
    }

    /// The side-condition timers, the ROM's field-pass REFLECT / LIGHT_SCREEN /
    /// MIST / SAFEGUARD (`gSideTimers`, battle_util.c:505-590) plus the silent
    /// per-side counters (the sports). The per-battler volatiles (DISABLE /
    /// ENCORE / TAUNT / LOCK_ON / CHARGE) tick in their own chain slots, in
    /// strike order, further down.
    pub(super) fn ent_side_timers(&mut self, steps: &mut Vec<Step>) {
// Weather timer + sandstorm/hail residual (1/16; non-immune types).
// MIST/SAFEGUARD timers tick down each turn (simplified: both
// sides tick every turn regardless of whose turn it is).
self.player_mud_sport = self.player_mud_sport.saturating_sub(1);
self.enemy_mud_sport = self.enemy_mud_sport.saturating_sub(1);
self.player_water_sport = self.player_water_sport.saturating_sub(1);
self.enemy_water_sport = self.enemy_water_sport.saturating_sub(1);
for is_player in [true, false] {
    // STRINGID_PKMNSXWOREOFF = "{B_ATK_PREFIX1}'s {B_BUFF1} wore off!"
    // (src/battle_message.c:158) and STRINGID_PKMNSAFEGUARDEXPIRED =
    // "{B_ATK_PREFIX3}'s party is no longer protected by SAFEGUARD!" (:132).
    let whose = if is_player { "Your" } else { "The foe's" };
    let (reflect, light_screen, mist, safeguard) = if is_player {
        (
            &mut self.player_reflect,
            &mut self.player_light_screen,
            &mut self.player_mist,
            &mut self.player_safeguard,
        )
    } else {
        (
            &mut self.enemy_reflect,
            &mut self.enemy_light_screen,
            &mut self.enemy_mist,
            &mut self.enemy_safeguard,
        )
    };
    for (timer, line) in [
        (reflect, format!("{whose} REFLECT wore off!")),
        (light_screen, format!("{whose} LIGHT SCREEN wore off!")),
        (mist, format!("{whose} MIST wore off!")),
        (
            safeguard,
            format!("{whose} party is no longer protected by SAFEGUARD!"),
        ),
    ] {
        if *timer > 0 {
            *timer -= 1;
            if *timer == 0 {
                steps.push(Step::ShowText(line));
            }
        }
    }
}
    }

    /// The strike order the ROM rebuilds as ENDTURN_ORDER (battle_util.c:
    /// 485-509: a fresh `GetWhoStrikesFirst` pass over the pair — the turn's
    /// chosen moves' priorities, the QUICK_CLAW draw, the battlers' *current*
    /// effective speeds, and a new coin whenever they tie). The turn's own
    /// order is not reused: a same-speed pair can resolve its residuals the
    /// other way round, and a speed change during the turn counts here.
    pub(super) fn endturn_order(&mut self, pokedex: &Pokedex) -> [bool; 2] {
        // MOVE_NONE (bag/switch actions) has priority zero; the ROM still
        // rebuilds the residual order from the battlers' current speeds.
        self.refresh_quick_claw_flags();
        let p_prio = self.turn_player_move.as_deref().and_then(|n| pokedex.move_(n)).map(|m| m.priority).unwrap_or(0);
        let e_prio = self.turn_enemy_move.as_deref().and_then(|n| pokedex.move_(n)).map(|m| m.priority).unwrap_or(0);
        let player_first = if p_prio != e_prio {
            p_prio > e_prio
        } else if self.player_quick_claw != self.enemy_quick_claw {
            self.player_quick_claw
        } else {
            let (p_speed, e_speed) = (self.turn_order_speed(true), self.turn_order_speed(false));
            if p_speed == e_speed { self.rng.next(2) == 0 } else { p_speed > e_speed }
        };
        if player_first {
            [true, false]
        } else {
            [false, true]
        }
    }

    /// A turn's end, in the ROM's two tables (battle_util.c:451-463 for the
    /// field pass, :722-741 for the battler chain):
    ///
    ///   field:  ENDTURN_ORDER → REFLECT → LIGHT_SCREEN → MIST → SAFEGUARD →
    ///           WISH → RAIN → SANDSTORM → SUN → HAIL
    ///   battler (per battler, in strike order):
    ///           INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON →
    ///           BAD_POISON → BURN → NIGHTMARES → CURSE → WRAP → UPROAR →
    ///           THRASH → DISABLE → ENCORE → LOCK_ON → CHARGE → TAUNT →
    ///           YAWN → ITEMS2
    ///   then HandleWishPerishSongOnTurnEnd (:1063).
    ///
    /// ITEMS1 and ITEMS2 are the ROM's two `ItemBattleEffects(ITEMEFFECT_NORMAL,
    /// battler, moveTurn)` passes (:780-788): the second one carries moveTurn
    /// = TRUE, which switches off every HP / PP / flavour / stat branch, so it
    /// is a second chance for the status berries alone (a mon slept by YAWN a
    /// moment earlier is cured here). LOCK_ON / CHARGE / TAUNT tick silently
    /// inside their own slot functions — the ROM prints nothing for any of the
    /// three.
    pub(super) fn endturn_tables(&mut self, pokedex: &Pokedex, steps: &mut Vec<Step>) {
        let contact_faints=std::mem::take(&mut self.move_end_faints);
        let was_alive = [self.player.hp > 0 || contact_faints[0], self.enemy.hp > 0 || contact_faints[1]];
        let order = self.endturn_order(pokedex);
        if self.live_endturn_execution {
            steps.push(Step::AdvanceSingleEndTurn {cursor:0,order,was_alive});return;
        }
        // ── ENDTURN_ORDER: `order` is the strike order ──
        // ── ENDTURN_REFLECT / LIGHT_SCREEN / MIST / SAFEGUARD ──
        self.ent_side_timers(steps);
        // ── ENDTURN_WISH ──
        for is_player in order {
            self.ent_wish(is_player, steps);
        }
        // ── ENDTURN_RAIN / SANDSTORM / SUN / HAIL ──
        self.ent_weather_timer(steps);
        for is_player in order {
            self.ent_weather_chip(pokedex, is_player, steps);
        }
        // ── DoBattlerEndTurnEffects: the whole chain, one battler at a time ──
        for is_player in order {
            // The ROM skips a battler whose absent flag is set
            // (src/battle_util.c:748-751): a mon the sandstorm just took down
            // in the field pass must not eat LEFTOVERS back up
            // (review feedback, 2026-09-16).
            let hp = if is_player { self.player.hp } else { self.enemy.hp };
            if hp == 0 {
                continue;
            }
            self.ent_ingrain(is_player, steps); // ENDTURN_INGRAIN
            self.ent_rain_dish(is_player, steps); // ENDTURN_ABILITIES
            self.ent_speed_boost(is_player, steps); // ENDTURN_ABILITIES
            self.ent_shed_skin(is_player, steps); // ENDTURN_ABILITIES
            self.ent_truant(is_player);
            self.ent_leftovers(is_player, steps); // ENDTURN_ITEMS1
            self.ent_items(is_player, false, steps); // ENDTURN_ITEMS1
            self.ent_leech_seed(is_player, steps); // ENDTURN_LEECH_SEED
            if (if is_player { self.player.hp } else { self.enemy.hp }) == 0 { continue; }
            self.ent_poison_burn(is_player, steps); // ENDTURN_POISON / BAD_POISON / BURN
            if (if is_player { self.player.hp } else { self.enemy.hp }) == 0 { continue; }
            self.ent_nightmares(is_player, steps); // ENDTURN_NIGHTMARES
            if (if is_player { self.player.hp } else { self.enemy.hp }) == 0 { continue; }
            self.ent_curse(is_player, steps); // ENDTURN_CURSE
            if (if is_player { self.player.hp } else { self.enemy.hp }) == 0 { continue; }
            self.ent_wrap(is_player, steps); // ENDTURN_WRAP
            if (if is_player { self.player.hp } else { self.enemy.hp }) == 0 { continue; }
            self.ent_uproar(is_player, steps); // ENDTURN_UPROAR
            self.ent_thrash(is_player, steps); // ENDTURN_THRASH
            self.ent_disable(is_player, steps); // ENDTURN_DISABLE
            self.ent_encore(is_player, steps); // ENDTURN_ENCORE
            self.ent_lock_on(is_player, steps); // ENDTURN_LOCK_ON
            self.ent_charge(is_player, steps); // ENDTURN_CHARGE
            self.ent_taunt(is_player, steps); // ENDTURN_TAUNT
            self.ent_yawn(is_player, steps); // ENDTURN_YAWN
            self.ent_items(is_player, true, steps); // ENDTURN_ITEMS2
        }
        // HandleFaintedMonActions comes after residuals, before future/perish.
        self.resolve_residual_faints(pokedex, was_alive, steps);
        if steps.iter().any(|s| matches!(s, Step::End(_))) {
            self.enemy_truant_late_entry = false;
            return;
        }
        // ── HandleWishPerishSongOnTurnEnd (:1063) ──
        self.ent_future_attack(pokedex, steps);
        if !steps.iter().any(|s| matches!(s, Step::End(_))) {
            self.ent_perish(pokedex, order[0], steps);
            self.ent_perish(pokedex, order[1], steps);
            self.finish_perish_pass(steps);
        }
        self.enemy_truant_late_entry = false;
    }

    pub(super) fn resolve_residual_faints(&mut self, pokedex: &Pokedex, was_alive: [bool; 2], steps: &mut Vec<Step>) {
        let player_down = was_alive[0] && self.player.hp == 0;
        let enemy_down = was_alive[1] && self.enemy.hp == 0;
        if !player_down && !enemy_down { return; }
        if self.single_action_active() {
            if player_down { self.defer_single_faint(false, false, steps); }
            if enemy_down { self.defer_single_faint(true, false, steps); }
            return;
        }
        if player_down { self.party[0].hp = 0; }
        if enemy_down {
            self.note_enemy_fainted();
            steps.extend(self.grant_faint_exp(pokedex));
        }
        // checkteamslost examines whole parties, not just active slots. The
        // ROM combines WON/LOST bits when both are exhausted (DREW=3).
        // Non-link draws still use the local loss/whiteout presentation.
        let player_has_mon = self.player.hp > 0 || self.party.iter().skip(1).any(|m| m.hp > 0 && !m.is_egg);
        let enemy_has_mon = self.enemy.hp > 0 || self.is_trainer && self.enemy_queue.iter().any(|m| m.hp > 0 && !m.is_egg);
        if !player_has_mon { steps.push(Step::End(if enemy_has_mon { BattleOutcome::Lost } else { BattleOutcome::Drew })); return; }
        if !enemy_has_mon { steps.push(Step::End(BattleOutcome::Won)); return; }
        // Battler-index order: player, then opponent. Each faint was already
        // announced where its damage landed; experience was handled above.
        if player_down { self.faint_tail(pokedex, false, false, false, steps); }
        if enemy_down && !steps.iter().any(|s| matches!(s, Step::End(_))) {
            self.faint_tail(pokedex, true, false, false, steps);
        }
    }
}
