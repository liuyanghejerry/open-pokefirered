//! Hit controller for double battles.

use super::*;

impl DoubleBattle {
    fn start_live_attack_animation(&self, page: &mut LiveDoubleStrike) {
        let (action, _, _) = page.roles().expect("strike with an attacker");
        if !crate::move_anim::move_animation_enabled(self.anim_on, &action.move_name) {
            page.anim = None;
            page.phase = DoubleStrikePhase::MoveAnimationPause(32);
            return;
        }
        page.move_substitute = self.battler(action.side, action.slot).sub_hp > 0;
        page.phase = if page.move_substitute {
            page.swap_anim = Some(self.attack_substitute_swap(page, true));
            DoubleStrikePhase::AttackSubstituteOut
        } else if page.utility_move.is_some() || page.stat_boost.is_some() {
            DoubleStrikePhase::UtilityAnimation
        } else {
            DoubleStrikePhase::Animation
        };
    }

    pub(super) fn begin_live_post_stage(&mut self)->usize {
        self.post_hp_capture=Some(None);
        self.faint_visual_capture=Some(Vec::new());
        self.status_visual_capture=Some(StatusVisualCapture {old_icons:std::array::from_fn(|id|{let (side,slot)=battler_at(id);box_status(self.battler(side,slot))}),events:Vec::new()});
        self.messages.len()
    }

    pub(super) fn boost_stat_label(stat:StatKind)->&'static str {match stat {StatKind::Attack=>"ATTACK",StatKind::Defense=>"DEFENSE",StatKind::Speed=>"SPEED",StatKind::SpAtk=>"SP. ATK",StatKind::SpDef=>"SP. DEF",StatKind::Accuracy=>"ACCURACY",StatKind::Evasion=>"EVASION"}}

    pub(super) fn start_live_stat_boost(&mut self,action:&Action,changes:Vec<(StatKind,i8)>,precommit:bool) {
        let position=self.messages.len().saturating_sub(1);let text=self.messages[position].clone();let per=crate::game::text_speed_per_char(self.text_speed) as usize;
        let available:Vec<_>=changes.iter().filter(|(stat,_)|stage_of(&self.battler(action.side,action.slot).stages,*stat)<6).collect();
        let failed=available.is_empty();let stat_id=|s:StatKind|match s {StatKind::Attack=>1,StatKind::Defense=>2,StatKind::Speed=>3,StatKind::SpAtk=>4,StatKind::SpDef=>5,StatKind::Accuracy=>6,StatKind::Evasion=>7};
        let graphical_arg=if available.len()>1 {55} else {available.first().map_or(0,|(s,delta)|if *delta==2 {38+stat_id(*s)}else{14+stat_id(*s)})};
        let caption=if precommit {let stat=changes[0].0;format!("{}'s {}\nwon't go higher!",self.prefixed_battler_name(action.side,action.slot),Self::boost_stat_label(stat))}else{format!("{}'s stats won't\ngo any higher!",self.prefixed_battler_name(action.side,action.slot))};
        let id=battler_index(action.side,action.slot);let mut anim=self.animation_for_move(&action.move_name,id&1==0,id&1==0,self.turn);
        if let Some(anim)=anim.as_mut() {anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(id,id,std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).mon.species.clone()}));}
        let mut page=LiveDoubleStrike::new_page(position,crate::game::BattleLearnPage::new_script_wait(&text.replace(char::from(10),r"\n"),1,per),anim);
        page.stat_boost=Some(StatBoostAction {action:action.clone(),changes,cursor:0,caption,graphical_arg,failed,precommit});self.live_strike=Some(page);
    }

    pub(super) fn start_live_utility_move(&mut self,action:&Action,target_side:Side,target_slot:usize,kind:UtilityMoveKind) {
        let position=self.messages.len().saturating_sub(1);let per=crate::game::text_speed_per_char(self.text_speed) as usize;
        let text=format!("{} used\n{}!",self.prefixed_battler_name(action.side,action.slot),self.move_label(&action.move_name));
        if let Some(message)=self.messages.get_mut(position) {*message=text.clone();}
        let mut anim=self.animation_for_move(&action.move_name,action.side==Side::Player,target_side==Side::Player,self.turn);
        if let Some(a)=anim.as_mut() {a.preview_icons=self.studio_icons.clone();a.bind_picture_forms(self.animation_forms());a.bind_double_participants(battler_index(action.side,action.slot),battler_index(target_side,target_slot),std::array::from_fn(|id|{let (s,i)=battler_at(id);self.battler(s,i).mon.species.clone()}));}
        let mut page=LiveDoubleStrike::new_page(position,crate::game::BattleLearnPage::new_script_wait(&text.replace(char::from(10),r"\n"),1,per),anim);
        page.utility_move=Some(UtilityMove {action:action.clone(),target_side,target_slot,kind,caption:String::new()});self.live_strike=Some(page);
    }

    pub(super) fn commit_utility_move(&mut self,u:&mut UtilityMove,dex:&Pokedex)->bool {
        if u.kind == UtilityMoveKind::Refresh {
            let a = &u.action;
            let b = self.battler_mut(a.side, a.slot);
            if !b.status.curable_by_refresh() {
                u.caption = "But it failed!".into();
                self.native_move_flag(0x20);
                return false;
            }
            b.status = StatusCondition::None;
            b.toxic = 0;
            u.caption = format!("{}'s status\nreturned to normal!", self.prefixed_battler_name(a.side, a.slot));
            return true;
        }
        let a=&u.action;let target=self.battler(u.target_side,u.target_slot);
        // NO_ACC_CALC_CHECK_LOCK_ON: no accuracy draw; matching sure-hit bypasses the following gates.
        if !self.sure_hit(a,u.target_side,u.target_slot)
            && (target.semi_move().is_some() || target.protected && dex.move_(&a.move_name).is_some_and(|m|m.protect_affected)) {
            u.caption="But it failed!".into();return false;
        }
        let mine=self.battler(a.side,a.slot).mon.ability.clone();let theirs=target.mon.ability.clone();
        let none=|v:&Option<String>|matches!(v.as_deref(),None|Some("NONE"));
        let blocked=if u.kind == UtilityMoveKind::SkillSwap {(none(&mine) && none(&theirs)) || mine.as_deref()==Some("WONDER_GUARD") || theirs.as_deref()==Some("WONDER_GUARD")}
            else {none(&theirs) || theirs.as_deref()==Some("WONDER_GUARD")};
        if blocked {u.caption="But it failed!".into();return false;}
        let actor_name=self.prefixed_battler_name(a.side,a.slot);let target_name=self.prefixed_battler_name(u.target_side,u.target_slot);
        if u.kind == UtilityMoveKind::SkillSwap {
            self.battler_mut(a.side,a.slot).set_temporary_ability(theirs);
            self.battler_mut(u.target_side,u.target_slot).set_temporary_ability(mine);
            u.caption=format!("{actor_name} swapped abilities\nwith its opponent!");
        } else {
            let ability=theirs.as_deref().unwrap().replace('_'," ");self.battler_mut(a.side,a.slot).set_temporary_ability(theirs);
            u.caption=format!("{actor_name} copied\n{target_name}'s {ability}!");
        }
        true
    }

    pub(super) fn next_immunity_cure(&self)->Option<ImmunityCure> {
        for id in 0..4 {
            let (side,slot)=battler_at(id);let b=self.battler(side,slot);
            let Some(ability)=b.mon.ability.as_deref() else {continue;};
            let (kind,ability,reason)=match ability {
                "IMMUNITY" if b.status==StatusCondition::Poison || b.toxic>0=>(ImmunityKind::Major,"IMMUNITY","poison"),
                "OWN_TEMPO" if b.confusion>0=>(ImmunityKind::Confusion,"OWN_TEMPO","confusion"),
                "LIMBER" if b.status==StatusCondition::Paralysis=>(ImmunityKind::Major,"LIMBER","paralysis"),
                "INSOMNIA"|"VITAL_SPIRIT" if matches!(b.status,StatusCondition::Sleep(n) if n>0)=>(ImmunityKind::Major,if ability=="INSOMNIA" {"INSOMNIA"} else {"VITAL_SPIRIT"},"sleep"),
                "WATER_VEIL" if b.status==StatusCondition::Burn=>(ImmunityKind::Major,"WATER_VEIL","burn"),
                "MAGMA_ARMOR" if b.status==StatusCondition::Freeze=>(ImmunityKind::Major,"MAGMA_ARMOR","ice"),
                "OBLIVIOUS" if b.infatuated=>(ImmunityKind::Love,"OBLIVIOUS","love"),
                _=>continue,
            };
            return Some(ImmunityCure {battler:id,kind,ability,reason});
        }
        None
    }

    pub(super) fn apply_immunity_cure(&mut self,cure:ImmunityCure) {
        let (side,slot)=battler_at(cure.battler);let b=self.battler_mut(side,slot);
        match cure.kind {
            ImmunityKind::Major=>{if matches!(cure.ability,"INSOMNIA"|"VITAL_SPIRIT") {b.nightmare=false;}b.status=StatusCondition::None;b.toxic=0;}
            ImmunityKind::Confusion=>b.confusion=0,
            ImmunityKind::Love=>{b.infatuated=false;b.infatuated_by=None;}
        }
    }
    pub(super) fn write_immunity_status(&mut self,cure:ImmunityCure) {
        let (side,slot)=battler_at(cure.battler);let status=self.battler(side,slot).status;
        self.battler_mut(side,slot).mon.status=Some(status);
        if side==Side::Player {let index=self.slot_party_index[slot];if let Some(mon)=self.player_party.get_mut(index) {mon.status=Some(status);}}
    }

    pub(super) fn immunity_caption(&self, cure: ImmunityCure) -> String {
        let (side, slot) = battler_at(cure.battler);
        format!("{}'s {}\ncured its {} problem!", self.prefixed_battler_name(side, slot), cure.ability.replace('_', " "), cure.reason)
    }

    /// The same MOVEEND_IMMUNITY_ABILITIES child is called by a hit and by
    /// ActionSwitch. Its caller supplies the continuation, never a fake hit.
    pub(super) fn tick_immunity_scan(&mut self, page: &mut LiveDoubleStrike, input: &InputState) -> bool {
        match page.phase {
            DoubleStrikePhase::ImmunityScan => {
                let Some(cure) = self.next_immunity_cure() else { return true; };
                let (side, slot) = battler_at(cure.battler);
                page.icon_holds[cure.battler] = Some(box_status(self.battler(side, slot)));
                self.apply_immunity_cure(cure);
                page.immunity = Some(cure);
                page.phase = DoubleStrikePhase::ImmunityDataController;
            }
            DoubleStrikePhase::ImmunityDataController => {
                self.write_immunity_status(page.immunity.unwrap());
                page.phase = DoubleStrikePhase::ImmunityCaptionRegister;
            }
            DoubleStrikePhase::ImmunityCaptionRegister => {
                let caption = self.immunity_caption(page.immunity.unwrap());
                let per = crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer = crate::game::BattleLearnPage::new_script_wait(&caption.replace('\n', "\\n"), 64, per);
                page.phase = DoubleStrikePhase::ImmunityCaptionWait;
            }
            DoubleStrikePhase::ImmunityCaptionWait => {
                let per = crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done, sounds) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(sounds);
                if done || page.printer.script_wait_finished() { page.phase = DoubleStrikePhase::ImmunityIcon; }
            }
            DoubleStrikePhase::ImmunityIcon => {
                let id = page.immunity.unwrap().battler;
                page.icon_holds[id] = None;
                self.refresh_replacement_healthbox(id);
                page.phase = DoubleStrikePhase::ImmunityIconController;
            }
            DoubleStrikePhase::ImmunityIconController => {
                page.immunity = None;
                page.phase = DoubleStrikePhase::ImmunityScan;
            }
            _ => unreachable!("immunity child phase"),
        }
        false
    }

    pub(super) fn immunity_scan_immediate(&mut self) {
        while let Some(cure) = self.next_immunity_cure() {
            self.apply_immunity_cure(cure);
            self.write_immunity_status(cure);
            self.messages.push(self.immunity_caption(cure));
        }
    }

    pub(super) fn attack_substitute_swap(&self,page:&LiveDoubleStrike,load_mon:bool)->crate::move_anim::MoveAnim<'static> {
        let (action,_,_)=page.roles().unwrap();let id=battler_index(action.side,action.slot);
        let label=if load_mon {"Special_SubstituteToMon"} else {"Special_MonToSubstitute"};
        let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,id&1==0,id&1==0,self.turn).expect("native attack substitute swap");
        anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(id,id,std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).mon.species.clone()}));
        let mut pictures=std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).sub_hp>0});
        pictures[id]=load_mon;anim.bind_substitute_pictures(pictures);anim
    }

    pub(super) fn faint_caption(&self,side:Side,slot:usize)->String {
        // Original placeholders read party identity, including after Transform.
        let name=self.battler(side,slot).healthbox_mon().display_name();
        let prefix=if side==Side::Enemy {"Foe "} else {""};
        format!(r"{prefix}{name}\nfainted!\p")
    }

    pub(super) fn live_status_anim(&self)->Option<(usize,&crate::move_anim::MoveAnim<'static>)> {
        let page=self.live_strike.as_ref()?;
        if page.position!=0 || !matches!(page.phase,DoubleStrikePhase::StatusAnimation|DoubleStrikePhase::StatusAnimationController) {return None;}
        Some((page.status_visual?.battler,page.status_anim.as_ref()?))
    }

    pub(super) fn finish_live_post_stage(&mut self,page:&mut LiveDoubleStrike,before:usize,next:DoubleStrikePhase) {
        let faints=self.faint_visual_capture.take().unwrap();
        if let Some(plan)=self.post_hp_capture.take().flatten() {
            let visual=self.status_visual_capture.take().unwrap();assert!(visual.events.is_empty() && faints.is_empty());assert_eq!(self.messages.len(),before);
            let (side,slot)=battler_at(plan.actor);
            page.hp_resume=next;page.post_hp_bar=Some(DoubleHpBar::new(self.battler(side,slot).mon.max_hp,plan.start,plan.target));
            if matches!(plan.kind,PostHpKind::ShellBell) {
                let skip=crate::move_anim::general_animation_skipped_behind_substitute("General_HeldItemEffect",self.battler(side,slot).sub_hp>0);
                if !skip {
                    let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),"General_HeldItemEffect",side==Side::Player,side==Side::Player,self.turn).unwrap();
                    anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(plan.actor,plan.actor,std::array::from_fn(|id|{let (side,slot)=battler_at(id);self.battler(side,slot).mon.species.clone()}));page.hp_anim=Some(anim);
                }
                page.phase=if page.hp_anim.is_some() {DoubleStrikePhase::PostHpAnimation} else {DoubleStrikePhase::PostHpCaptionRegister};
            } else {page.phase=if plan.caption.is_some() {DoubleStrikePhase::PostHpCaptionRegister} else {DoubleStrikePhase::PostHpBar};}
            page.hp_effect=Some(plan);return;
        }
        page.post_messages=self.messages.split_off(before);page.post_cursor=0;page.post_resume=next;
        page.post_visuals=vec![None;page.post_messages.len()];page.post_faints=vec![None;page.post_messages.len()];
        for (position,id) in faints {let index=position.checked_sub(before).unwrap();assert!(index<page.post_faints.len());page.post_faints[index]=Some(id);}
        for (position,visual) in self.status_visual_capture.take().unwrap().events {
            let index=position.checked_sub(before).expect("visual belongs to current post-hit helper");
            assert!(index<page.post_visuals.len());page.post_visuals[index]=Some(visual);
            if visual.major {page.icon_holds[visual.battler]=Some(visual.old_icon);}
        }
        page.status_visual=None;page.status_anim=None;
        page.phase=if page.post_messages.is_empty() {next} else {DoubleStrikePhase::PostMessageRegister};
    }

    #[cfg(test)]
    pub(super) fn update_live_strike(&mut self,dex:&Pokedex,input:&InputState)->bool {self.update_live_strike_with_chart(dex,&TypeChart::load(),input)}
    pub(super) fn update_live_strike_with_chart(&mut self,dex:&Pokedex,chart:&TypeChart,input:&InputState)->bool {
        if !self.live_strike.as_ref().is_some_and(|p|p.position==0) {return false;}
        let mut page=self.live_strike.take().unwrap();
        if self.replacement_tail_live() {
            if self.tick_replacement_tail(&mut page,input) {
                self.retain_replacement_caption(page.printer);
                self.remove_front_message();
                self.continue_messages();
            } else {self.live_strike=Some(page);}
            return true;
        }
        if page.mirror.is_some() {
            match self.tick_mirror_move(&mut page,input) {
                mirror_move::Outcome::Waiting=>self.live_strike=Some(page),
                outcome=>{
                    self.remove_front_message();
                    if let mirror_move::Outcome::Call(action,name)=outcome {
                        self.execute_called_move(dex,chart,&action,name);
                    }
                    if self.live_strike.is_none() {self.finish_native_move();}
                    else {self.defer_move_end_to_entry_effect();}
                    self.continue_messages();
                }
            }
            return true;
        }
        if page.phase==DoubleStrikePhase::ActionSwitch {
            self.tick_action_switch(&mut page,input);
            self.live_strike=Some(page);return true;
        }
        if page.phase==DoubleStrikePhase::NativePursuit {
            self.tick_pursuit(&mut page,dex,input);
            self.live_strike=Some(page);return true;
        }
        if page.phase==DoubleStrikePhase::MoveEndReturn {
            if self.tick_moveend_items(&mut page,input) {
                self.finish_native_move();self.remove_front_message();self.continue_messages();
            } else {self.live_strike=Some(page);}
            return true;
        }
        if page.phase==DoubleStrikePhase::Transform {
            if self.tick_transform(dex,&mut page,input) {self.remove_front_message();self.continue_messages();}
            else {self.live_strike=Some(page);}
            return true;
        }
        if page.phase==DoubleStrikePhase::Weather {
            if self.tick_weather_effect(&mut page,input) {
                self.retain_replacement_caption(page.printer);
                self.remove_front_message();
                if self.phase==DPhase::Entry {self.advance_initial_entry(dex);} else {self.continue_messages();}
            } else {self.live_strike=Some(page);}
            return true;
        }
        if page.phase==DoubleStrikePhase::HeldItem {
            if self.tick_held_item(&mut page,input) {
                self.retain_replacement_caption(page.printer);
                self.remove_front_message();
                if self.phase==DPhase::Entry {self.advance_initial_entry(dex);} else {self.continue_messages();}
            } else {self.live_strike=Some(page);}
            return true;
        }
        if page.phase==DoubleStrikePhase::EntryAbility {
            if self.tick_entry_effect(&mut page,input) {self.remove_front_message();self.continue_messages();}
            else {self.live_strike=Some(page);}
            return true;
        }
        if matches!(page.phase, DoubleStrikePhase::ForcedSwitch | DoubleStrikePhase::BatonPass) {
            if page.phase == DoubleStrikePhase::BatonPass { self.tick_baton_pass(&mut page, dex, input); }
            else { self.tick_live_roar(&mut page, dex, input); }
            if page.phase==DoubleStrikePhase::AfterHit {
                self.retain_replacement_caption(page.printer);
                if !self.has_replacement_return() { self.finish_native_move(); }
                self.continue_messages();return true;
            }
            self.live_strike=Some(page);return true;
        }
        if page.phase==DoubleStrikePhase::NativeReplacement {
            if self.tick_native_replacement(&mut page,dex,input) {self.retain_replacement_caption(page.printer);self.remove_front_message();self.continue_messages();}
            else {self.live_strike=Some(page);}
            return true;
        }
        if page.phase==DoubleStrikePhase::NativePresent {
            self.tick_native_present(&mut page,dex,chart,input);
            if page.phase==DoubleStrikePhase::AfterHit && !self.return_group_pass(&mut page,dex) {self.finish_native_present_target(&page);self.finish_native_move();self.continue_messages();return true;}
            self.live_strike=Some(page);return true;
        }
        if self.tick_native_present_damage_text(&mut page,input) {self.live_strike=Some(page);return true;}
        match page.phase {
            DoubleStrikePhase::ActionSwitch|DoubleStrikePhase::NativePursuit|DoubleStrikePhase::MoveEndReturn|DoubleStrikePhase::Transform|DoubleStrikePhase::Weather|DoubleStrikePhase::HeldItem|DoubleStrikePhase::EntryAbility|DoubleStrikePhase::ForcedSwitch|DoubleStrikePhase::BatonPass|DoubleStrikePhase::NativeReplacement|DoubleStrikePhase::NativePresent=>unreachable!(),
            DoubleStrikePhase::Text=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done {
                    if page.stat_boost.is_some() {
                        let boost=page.stat_boost.as_mut().unwrap();
                        let curl=boost.precommit&&boost.action.move_name=="DEFENSE_CURL";
                        if curl {self.battler_mut(boost.action.side,boost.action.slot).defense_curl=true;}
                        if boost.precommit && !boost.failed {
                            let (stat,delta)=boost.changes[0];let a=&boost.action;self.apply_stage(a.side,a.slot,stat,delta);self.messages.pop().expect("single stat caption");boost.cursor=1;
                            boost.caption=format!("{}'s {}\n{}rose!",self.prefixed_battler_name(a.side,a.slot),Self::boost_stat_label(stat),if delta==2 {"sharply "}else{""});
                        }
                        if boost.failed {self.native_move_flag(1);page.anim=None;if curl {page.phase=DoubleStrikePhase::BoostCaptionRegister;}else{page.utility_failed_wait=32;page.phase=DoubleStrikePhase::UtilityFailurePause;}}
                        else { self.start_live_attack_animation(&mut page); }
                    } else if let Some(mut utility)=page.utility_move.take() {
                        let actor = battler_index(utility.action.side, utility.action.slot);
                        let old_icon = box_status(self.battler(utility.action.side, utility.action.slot));
                        let refresh = utility.kind == UtilityMoveKind::Refresh;
                        let success=self.commit_utility_move(&mut utility,dex);page.utility_move=Some(utility);
                        if success && refresh {
                            page.icon_holds[actor] = Some(old_icon);
                            page.phase = DoubleStrikePhase::RefreshData;
                        } else if success {
                            self.start_live_attack_animation(&mut page);
                        } else {page.utility_failed_wait=32;page.anim=None;page.phase=DoubleStrikePhase::UtilityFailurePause;}
                    } else {
                    let chart=TypeChart::load();
                    page.prepared=self.calculate_strike(dex,&chart,page.matched.take().unwrap());
                    if let Some(hit)=page.prepared.as_ref() {
                        let damage=self.strike_animation_damage(hit);
                        if let Some(anim)=page.anim.as_mut() {anim.move_damage=damage;}
                        self.start_live_attack_animation(&mut page);
                    }
                    else {self.remove_front_message();page.phase=DoubleStrikePhase::AfterHit;}
                    }
                }
            }
            DoubleStrikePhase::AttackSubstituteOut|DoubleStrikePhase::AttackSubstituteBack=>{
                let anim=page.swap_anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                if anim.is_done() {page.phase=if page.phase==DoubleStrikePhase::AttackSubstituteOut {DoubleStrikePhase::AttackSubstituteOutController} else {DoubleStrikePhase::AttackSubstituteBackController};}
            }
            DoubleStrikePhase::AttackSubstituteOutController=>{
                let (action,_,_)=page.roles().unwrap();let actor=battler_index(action.side,action.slot);
                let mut pictures=std::array::from_fn(|id|{let (side,slot)=battler_at(id);self.battler(side,slot).sub_hp>0});pictures[actor]=false;
                if let Some(anim)=page.anim.as_mut() {anim.bind_substitute_pictures(pictures);}
                page.swap_anim=None;page.phase=if page.utility_move.is_some() || page.stat_boost.is_some() {DoubleStrikePhase::UtilityAnimation} else {DoubleStrikePhase::Animation};
            }
            DoubleStrikePhase::AttackSubstituteBackController=>{
                page.swap_anim=None;page.anim=None;page.phase=if page.stat_boost.is_some() {DoubleStrikePhase::UtilityAnimationController} else if page.utility_move.is_some() {DoubleStrikePhase::UtilityCaptionRegister} else {DoubleStrikePhase::AnimationController};
            }
            DoubleStrikePhase::UtilityAnimation=>{
                let done=page.anim.as_mut().map_or(true,|anim|{anim.tick_shared(&mut self.rng);
                    for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::MoveAnim));}
                    anim.is_done()});
                if done {
                    if page.move_substitute {page.swap_anim=Some(self.attack_substitute_swap(&page,false));page.phase=DoubleStrikePhase::AttackSubstituteBack;}
                    else {page.phase=DoubleStrikePhase::UtilityAnimationController;}
                }
            }
            DoubleStrikePhase::UtilityAnimationController=>{
                page.anim=None;
                if page.stat_boost.is_some() {
                    let boost=page.stat_boost.as_ref().unwrap();let id=battler_index(boost.action.side,boost.action.slot);
                    let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),"General_StatsChange",id&1==0,id&1==0,self.turn).expect("native stat-change animation");
                    anim.bind_battle_animation_arg(boost.graphical_arg);anim.bind_battler_visibility(std::array::from_fn(|n|{let (side,slot)=battler_at(n);let b=self.battler(side,slot);b.mon.hp>0 && b.semi_move().is_none()}));
                    anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(id,id,std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).mon.species.clone()}));
                    anim.bind_substitute_pictures(std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).sub_hp>0}));
                    page.anim=Some(anim);page.phase=DoubleStrikePhase::BoostGraphical;
                } else {page.phase=DoubleStrikePhase::UtilityCaptionRegister;}
            }
            DoubleStrikePhase::BoostGraphical=>{
                let anim=page.anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::MoveAnim));}
                if anim.is_done() {page.phase=DoubleStrikePhase::BoostGraphicalController;}
            }
            DoubleStrikePhase::BoostGraphicalController=>{page.anim=None;page.phase=if page.stat_boost.as_ref().unwrap().precommit {DoubleStrikePhase::BoostCaptionRegister}else{DoubleStrikePhase::BoostApply};}
            DoubleStrikePhase::BoostApply=>{
                let boost=page.stat_boost.as_mut().unwrap();let a=&boost.action;
                while boost.cursor<boost.changes.len() {
                    let (stat,delta)=boost.changes[boost.cursor];boost.cursor+=1;
                    if stage_of(&self.battler(a.side,a.slot).stages,stat)>=6 {continue;}
                    self.apply_stage(a.side,a.slot,stat,delta);
                    self.messages.pop().expect("stat change caption");
                    let label=match stat {StatKind::Attack=>"ATTACK",StatKind::Defense=>"DEFENSE",StatKind::Speed=>"SPEED",StatKind::SpAtk=>"SP. ATK",StatKind::SpDef=>"SP. DEF",StatKind::Accuracy=>"ACCURACY",StatKind::Evasion=>"EVASION"};
                    boost.caption=format!("{}'s {label}\nrose!",self.prefixed_battler_name(a.side,a.slot));page.phase=DoubleStrikePhase::BoostCaptionRegister;break;
                }
                if page.phase==DoubleStrikePhase::BoostApply {self.remove_front_message();page.phase=DoubleStrikePhase::ImmunityScan;}
            }
            DoubleStrikePhase::BoostCaptionRegister=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer=crate::game::BattleLearnPage::new_script_wait(&page.stat_boost.as_ref().unwrap().caption.replace(char::from(10),r"\n"),64,per);page.phase=DoubleStrikePhase::BoostCaptionWait;
            }
            DoubleStrikePhase::BoostCaptionWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {
                    if page.stat_boost.as_ref().unwrap().failed || page.stat_boost.as_ref().unwrap().precommit {self.remove_front_message();page.phase=DoubleStrikePhase::ImmunityScan;}
                    else {page.phase=DoubleStrikePhase::BoostApply;}
                }
            }
            DoubleStrikePhase::UtilityFailurePause=>{page.utility_failed_wait-=1;if page.utility_failed_wait==0 {page.phase=if page.stat_boost.is_some() {DoubleStrikePhase::BoostCaptionRegister} else {DoubleStrikePhase::UtilityCaptionRegister};}}
            DoubleStrikePhase::UtilityCaptionRegister=>{
                self.remove_front_message();let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer=crate::game::BattleLearnPage::new_script_wait(&page.utility_move.as_ref().unwrap().caption.replace(char::from(10),r"\n"),64,per);page.phase=DoubleStrikePhase::UtilityCaptionWait;
            }
            DoubleStrikePhase::UtilityCaptionWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {
                    page.phase = if page.utility_move.as_ref().is_some_and(|u| u.kind == UtilityMoveKind::Refresh
                        && page.icon_holds[battler_index(u.action.side, u.action.slot)].is_some()) {
                        DoubleStrikePhase::RefreshIcon
                    } else { DoubleStrikePhase::ImmunityScan };
                }
            }
            DoubleStrikePhase::RefreshData => {
                let a = &page.utility_move.as_ref().unwrap().action;
                self.write_status_data(battler_index(a.side, a.slot));
                self.start_live_attack_animation(&mut page);
            }
            DoubleStrikePhase::RefreshIcon => {
                let a = &page.utility_move.as_ref().unwrap().action;
                page.icon_holds[battler_index(a.side, a.slot)] = None;
                page.phase = DoubleStrikePhase::RefreshIconController;
            }
            DoubleStrikePhase::RefreshIconController => { page.phase = DoubleStrikePhase::ImmunityScan; }
            DoubleStrikePhase::MoveAnimationPause(remaining) => {
                page.phase = if remaining > 0 {
                    DoubleStrikePhase::MoveAnimationPause(remaining - 1)
                } else if page.utility_move.is_some() || page.stat_boost.is_some() {
                    DoubleStrikePhase::UtilityAnimationController
                } else {
                    DoubleStrikePhase::AnimationController
                };
            }
            DoubleStrikePhase::Animation=>{
                let hit=page.prepared.as_ref().unwrap();
                let actor=battler_index(hit.action.side,hit.action.slot);
                let target=battler_index(hit.foe_side,hit.target_slot);
                let cry_ids:[u16;4]=std::array::from_fn(|id|{let (side,slot)=battler_at(id);cry_id(&self.battler(side,slot).mon.species)});
                let done=page.anim.as_mut().map_or(true,|anim| {
                    anim.tick_shared(&mut self.rng);
                    for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::MoveAnim));}
                    for cue in anim.cry_log.drain(..) {
                        let id=match cue.side {1=>target,2=>actor^2,3=>target^2,_=>actor};
                        self.pending_sfx.push(crate::sfx::SfxRequest::cry(cry_ids[id],cue.mode,if id&1==0 {-25} else {25}));
                    }
                    anim.is_done()
                });
                if done {
                    if page.move_substitute {page.swap_anim=Some(self.attack_substitute_swap(&page,false));page.phase=DoubleStrikePhase::AttackSubstituteBack;}
                    else {page.phase=DoubleStrikePhase::AnimationController;}
                }
            }
            DoubleStrikePhase::AnimationController=>{
                if let Some(wall) = page.prepared.as_mut().unwrap().broken_screen.take() {
                    page.post_messages.clear();
                    let hit = self.shatter_screen(wall, &mut page.post_messages);
                    page.post_cursor = 0;
                    page.post_faints = vec![None; page.post_messages.len()];
                    page.post_visuals = vec![None; page.post_messages.len()];
                    page.post_resume = if hit { DoubleStrikePhase::AnimationController } else {
                        self.remove_front_message();
                        DoubleStrikePhase::FaintRegistration
                    };
                    page.phase = DoubleStrikePhase::PostMessageRegister;
                    self.live_strike = Some(page);
                    return true;
                }
                let hit=page.prepared.as_ref().unwrap();let defender=self.battler(hit.foe_side,hit.target_slot);
                let effect=move_effect(&hit.mv);
                let damage=if hit.mv.effect=="EFFECT_FALSE_SWIPE" {hit.dmg.min(u32::from(defender.mon.hp.saturating_sub(1)))} else {hit.dmg};
                let mut target=if defender.sub_hp>0 {defender.mon.hp} else {defender.mon.hp.saturating_sub(damage as u16)};
                if target==0 && (defender.endured && effect!=MoveEffect::HalfTargetHp || hit.focus_banded) {target=1;}
                if defender.sub_hp>0 {
                    let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                    page.printer=crate::game::BattleLearnPage::new_script_wait(&format!(r"The SUBSTITUTE took damage\nfor {}!\p",hit.def_name),1,per);
                    page.phase=DoubleStrikePhase::SubstituteDamageCaption;
                } else {page.hp_bar=Some(DoubleHpBar::new(defender.mon.max_hp,defender.mon.hp,target));page.phase=DoubleStrikePhase::Healthbar;}
            }
            DoubleStrikePhase::SubstituteDamageCaption=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {page.phase=DoubleStrikePhase::DataHp;}
            }
            DoubleStrikePhase::Healthbar=>{
                if page.hp_bar.as_mut().unwrap().tick() {page.phase=DoubleStrikePhase::DataHp;}
            }
            DoubleStrikePhase::DataHp=>{
                if !Self::group_active(&page) {self.remove_front_message();}
                page.committed=Some(self.commit_strike_hp(page.prepared.take().unwrap()));
                self.present_damage_results(&mut page);
                {let hit=&page.committed.as_ref().unwrap();if hit.sub_hp.is_none() {self.present_commit_party_hp(hit.prepared.foe_side,hit.prepared.target_slot);}
                    if let Some(p)=&mut page.native_present {self.present_capture_data_hp(p);}}
                let committed=page.committed.as_mut().unwrap();
                if committed.sub_hp.is_some() {
                    committed.results.remove(0); // already printed by healthbarupdate's substitute branch
                    let hit=&committed.prepared;
                    if self.battler(hit.foe_side,hit.target_slot).sub_hp==0 {
                        committed.results.remove(0);
                        let caption=format!(r"{}'s\nSUBSTITUTE faded!\p",committed.prepared.def_name);
                        let id=battler_index(hit.foe_side,hit.target_slot);
                        let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),"General_SubstituteFade",id&1==0,id&1==0,self.turn).expect("native substitute fade");
                        anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(id,id,std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).mon.species.clone()}));
                        let mut pictures=std::array::from_fn(|n|{let (side,slot)=battler_at(n);self.battler(side,slot).sub_hp>0});pictures[id]=true;anim.bind_substitute_pictures(pictures);
                        page.swap_anim=Some(anim);
                        page.sub_fade_caption=Some(caption);page.phase=DoubleStrikePhase::SubstituteFadeAnimation;
                    } else {page.phase=DoubleStrikePhase::CriticalRegister;}
                } else {page.phase=DoubleStrikePhase::CriticalRegister;}
                self.refresh_move_info(dex);
            }
            DoubleStrikePhase::SubstituteFadeAnimation=>{
                let anim=page.swap_anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                if anim.is_done() {page.phase=DoubleStrikePhase::SubstituteFadeController;}
            }
            DoubleStrikePhase::SubstituteFadeController=>{
                let hit = &page.committed.as_ref().unwrap().prepared;
                self.refresh_native_substitute(battler_index(hit.foe_side, hit.target_slot));
                page.swap_anim=None;let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer=crate::game::BattleLearnPage::new_script_wait(&page.sub_fade_caption.take().unwrap(),1,per);page.phase=DoubleStrikePhase::SubstituteFadeCaption;
            }
            DoubleStrikePhase::SubstituteFadeCaption=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {page.phase=DoubleStrikePhase::CriticalRegister;}
            }
            DoubleStrikePhase::CriticalRegister=>{
                self.pursuit_damage_results(&mut page);
                page.message_active=page.committed.as_ref().unwrap().prepared.critical;
                if page.message_active {
                    let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                    page.printer=crate::game::BattleLearnPage::new_script_wait("A critical hit!",64,per);
                }
                page.phase=DoubleStrikePhase::CriticalWait;
            }
            DoubleStrikePhase::CriticalWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let done=if page.message_active {
                    let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);done || page.printer.script_wait_finished()
                } else {true};
                if done {page.phase=DoubleStrikePhase::ResultRegister;}
            }
            DoubleStrikePhase::ResultRegister=>{
                let results=&page.committed.as_ref().unwrap().results;
                page.message_active=page.result_cursor<results.len();
                if page.message_active {
                    let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                    page.printer=crate::game::BattleLearnPage::new_script_wait(&results[page.result_cursor].replace(char::from(10),r"\n"),64,per);
                }
                page.phase=DoubleStrikePhase::ResultWait;
            }
            DoubleStrikePhase::ResultWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let done=if page.message_active {
                    let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);done || page.printer.script_wait_finished()
                } else {true};
                if done {
                    page.result_cursor+=usize::from(page.message_active);
                    page.phase=if page.result_cursor<page.committed.as_ref().unwrap().results.len() {DoubleStrikePhase::ResultRegister} else if page.pursuit.is_some() {DoubleStrikePhase::Faint} else {DoubleStrikePhase::Effects};
                }
            }
            DoubleStrikePhase::Effects=>{
                let before=self.begin_live_post_stage();self.synchronize_capture=Some(Vec::new());
                if !self.group_hit_effect(dex, &page) {
                    self.apply_hit_riders(dex,page.committed.as_ref().unwrap());
                    self.apply_hit_script_effects(page.committed.as_ref().unwrap());
                }
                page.synchronize_target=self.synchronize_capture.take().unwrap();
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::UserHp);
            }
            DoubleStrikePhase::UserHp=>{
                let before=self.begin_live_post_stage();self.apply_hit_user_hp(page.committed.as_ref().unwrap());
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::Faint);
            }
            DoubleStrikePhase::Faint=>{
                if self.tick_hit_faint(&mut page) {
                    page.phase=if Self::triple_final_faint(&page) {DoubleStrikePhase::AfterHit} else if page.pursuit.is_some() {DoubleStrikePhase::Contact} else if page.committed.as_ref().is_some_and(|hit| self.hit_rage_needed(hit)) {DoubleStrikePhase::Rage} else {DoubleStrikePhase::SynchronizeTarget};
                }
            }
            DoubleStrikePhase::Rage=>{
                let before=self.begin_live_post_stage();
                self.apply_hit_rage(page.committed.as_ref().unwrap());
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::SynchronizeTarget);
            }
            DoubleStrikePhase::SynchronizeTarget|DoubleStrikePhase::SynchronizeAttacker=>{
                let target=page.phase==DoubleStrikePhase::SynchronizeTarget;let before=self.begin_live_post_stage();
                let requests=if target {&mut page.synchronize_target} else {&mut page.synchronize_attacker};
                if !requests.is_empty() {
                    let r=requests.remove(0);self.synchronize_reflect(dex,r.from_contact,r.victim_side,r.victim_slot,r.source_side,r.source_slot,&r.status);
                }
                let next=if !requests.is_empty() {page.phase} else if target && Self::multi_final_faint(&page) {DoubleStrikePhase::ImmunityScan} else if target {DoubleStrikePhase::Contact} else if page.pursuit.is_some() {DoubleStrikePhase::PursuitChoice} else if self.moveend_items_needed() {DoubleStrikePhase::MoveEndItems} else {
                    self.mark_native_items_complete();DoubleStrikePhase::AttackerItem
                };
                self.finish_live_post_stage(&mut page,before,next);
            }
            DoubleStrikePhase::Contact=>{
                let before=self.begin_live_post_stage();self.synchronize_capture=Some(Vec::new());
                if page.pursuit.as_ref().is_none_or(|p|p.affected()) {self.apply_hit_contact(dex,page.committed.as_ref().unwrap());}
                page.synchronize_attacker=self.synchronize_capture.take().unwrap();
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::ImmunityScan);
            }
            DoubleStrikePhase::ImmunityScan | DoubleStrikePhase::ImmunityDataController
            | DoubleStrikePhase::ImmunityCaptionRegister | DoubleStrikePhase::ImmunityCaptionWait
            | DoubleStrikePhase::ImmunityIcon | DoubleStrikePhase::ImmunityIconController => {
                if self.tick_immunity_scan(&mut page, input) {
                    page.phase = if Self::group_active(&page) && page.committed.is_none() {
                        if self.moveend_items_needed() {DoubleStrikePhase::MoveEndItems}
                        else {self.mark_native_items_complete();DoubleStrikePhase::AfterHit}
                    } else if page.utility_move.is_some() || page.stat_boost.is_some() {DoubleStrikePhase::AfterHit} else {DoubleStrikePhase::SynchronizeAttacker};
                }
            }
            DoubleStrikePhase::AttackerItem=>{
                let before=self.begin_live_post_stage();self.apply_hit_attacker_item(page.committed.as_ref().unwrap(),&mut page.bell_record);
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::Tail);
            }
            DoubleStrikePhase::MoveEndItems=>{
                if self.tick_moveend_items(&mut page,input) {page.phase=if Self::group_active(&page) && page.committed.is_none() {DoubleStrikePhase::AfterHit} else {DoubleStrikePhase::AttackerItem};}
            }
            DoubleStrikePhase::Tail=>{
                page.phase=DoubleStrikePhase::FaintRegistration;
            }
            DoubleStrikePhase::FaintRegistration=>{
                if !Self::group_active(&page) {self.faint_pass(dex);self.refresh_move_info(dex);}
                page.phase=DoubleStrikePhase::AfterHit;
            }
            DoubleStrikePhase::PostMessageRegister=>{
                if let Some(id)=page.post_faints[page.post_cursor].take() {
                    let (side,slot)=battler_at(id);let (coords,_)=firered_data::battle_bg::mon_coords(&self.battler(side,slot).mon.species);
                    let center=if slot==0 {80} else {88};
                    page.faint_visual=Some(FaintVisual {converted:false,battler:id,player:side==Side::Player,center_y:center+i32::from(coords.back_y),offset:0,rows:8-i32::from(coords.front_y)/8,delay:1,initialized:false});
                    page.phase=DoubleStrikePhase::FaintCry;
                } else if let Some(visual)=page.post_visuals[page.post_cursor].take() {
                    if visual.major {page.icon_holds[visual.battler]=Some(visual.old_icon);}
                    page.status_visual=Some(visual);
                    let (side,slot)=battler_at(visual.battler);let host=self.battler(side,slot);
                    if host.sub_hp==0 && host.semi_move().is_none() {
                        let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),visual.label,side==Side::Player,side==Side::Player,self.turn).expect("original status animation label");
                        anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(visual.battler,visual.battler,std::array::from_fn(|id|{let (side,slot)=battler_at(id);self.battler(side,slot).mon.species.clone()}));
                        page.status_anim=Some(anim);page.phase=DoubleStrikePhase::StatusAnimation;
                    }
                    // A denied statusanimation command advances straight to the
                    // following print command on its next script callback.
                } else {
                    let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                    page.printer=crate::game::BattleLearnPage::new_script_wait(&page.post_messages[page.post_cursor].replace(char::from(10),r"\n"),64,per);
                    page.message_active=true;page.phase=DoubleStrikePhase::PostMessageWait;
                }
            }
            DoubleStrikePhase::StatusAnimation=>{
                let anim=page.status_anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::MoveAnim));}
                if anim.is_done() {page.phase=DoubleStrikePhase::StatusAnimationController;}
            }
            DoubleStrikePhase::StatusAnimationController=>{page.status_anim=None;page.phase=DoubleStrikePhase::PostMessageRegister;}
            DoubleStrikePhase::PostMessageWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {
                    if page.status_visual.is_some_and(|visual|visual.major) {page.phase=DoubleStrikePhase::StatusIcon;}
                    else {
                        page.status_visual=None;page.post_cursor+=1;
                        page.phase=if page.post_cursor<page.post_messages.len() {DoubleStrikePhase::PostMessageRegister} else {page.post_resume};
                    }
                }
            }
            DoubleStrikePhase::StatusIcon=>{
                let visual=page.status_visual.unwrap();page.icon_holds[visual.battler]=None;page.phase=DoubleStrikePhase::StatusIconController;
            }
            DoubleStrikePhase::StatusIconController=>{
                page.status_visual=None;page.post_cursor+=1;
                page.phase=if page.post_cursor<page.post_messages.len() {DoubleStrikePhase::PostMessageRegister} else {page.post_resume};
            }
            DoubleStrikePhase::PostHpAnimation=>{
                let anim=page.hp_anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::MoveAnim));}
                if anim.is_done() {page.phase=DoubleStrikePhase::PostHpAnimationController;}
            }
            DoubleStrikePhase::PostHpAnimationController=>{page.hp_anim=None;page.phase=DoubleStrikePhase::PostHpCaptionRegister;}
            DoubleStrikePhase::PostHpCaptionRegister=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer=crate::game::BattleLearnPage::new_script_wait(&page.hp_effect.as_ref().unwrap().caption.as_ref().unwrap().replace(char::from(10),r"\n"),64,per);
                page.phase=DoubleStrikePhase::PostHpCaptionWait;
            }
            DoubleStrikePhase::PostHpCaptionWait=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {
                    page.phase=DoubleStrikePhase::PostHpBar;
                }
            }
            DoubleStrikePhase::RollKickCrash { actor, source, kick } => {
                self.remove_front_message();
                let damage = kick.roll(&mut self.rng);
                let (side, slot) = battler_at(actor);
                let mon = &self.battler(side, slot).mon;
                let start = mon.hp;
                let target = start.saturating_sub(damage);
                page.post_hp_bar = Some(DoubleHpBar::new(mon.max_hp, start, target));
                page.hp_effect = Some(PostHpPlan { actor, start, target, kind: PostHpKind::KickCrash { source, damage }, caption: None });
                page.hp_resume = DoubleStrikePhase::FaintRegistration;
                page.phase = DoubleStrikePhase::PostHpBar;
            }
            DoubleStrikePhase::PostHpBar=>{if page.post_hp_bar.as_mut().unwrap().tick() {page.phase=DoubleStrikePhase::PostHpData;}}
            DoubleStrikePhase::PostHpData=>{
                let plan=page.hp_effect.take().unwrap();let (side,slot)=battler_at(plan.actor);
                self.native_passive_hp_packet(i32::from(plan.start) - i32::from(plan.target));
                assert_eq!(self.battler(side,slot).mon.hp,plan.start,"pending HP command owns the unchanged endpoint");
                let before=self.begin_live_post_stage();self.post_hp_capture=None;
                match plan.kind {
                    PostHpKind::User {action,target_side,target_slot,mv,dealt}=>self.user_hp_before_target_faint(&action,target_side,target_slot,&mv,dealt),
                    PostHpKind::RoughSkin {action,target_side,target_slot,actor_name,def_name}=>self.commit_rough_skin_hp(&action,target_side,target_slot,&actor_name,&def_name),
                    PostHpKind::KickCrash {source, damage}=>self.commit_kick_crash(plan.actor, source, damage),
                    PostHpKind::ShellBell=>{self.battler_mut(side,slot).mon.hp=plan.target;page.bell_record=0;}
                    PostHpKind::DestinyBond {source}=>self.commit_destiny_bond(plan.actor,source),
                }
                assert_eq!(self.battler(side,slot).mon.hp,plan.target);
                self.present_commit_party_hp(side,slot);
                self.finish_live_post_stage(&mut page,before,DoubleStrikePhase::PostHpReturn);
            }
            DoubleStrikePhase::PostHpReturn=>{page.post_hp_bar=None;page.phase=page.hp_resume;}
            DoubleStrikePhase::FaintCry=>{
                let id=page.faint_visual.as_ref().unwrap().battler;let (side,slot)=battler_at(id);
                self.pending_sfx.push(crate::sfx::SfxRequest::cry(cry_id(&self.battler(side,slot).mon.species),firered_data::cries::CryMode::Faint,if side==Side::Player {-25} else {25}));
                page.faint_pause=64;page.phase=DoubleStrikePhase::FaintPause;
            }
            DoubleStrikePhase::FaintPause=>{page.faint_pause-=1;if page.faint_pause==0 {page.phase=DoubleStrikePhase::FaintStart;}}
            DoubleStrikePhase::FaintStart=>{
                let id=page.faint_visual.as_ref().unwrap().battler;let (side,slot)=battler_at(id);
                if self.battler(side,slot).sub_hp>0 {
                    let mut anim=crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),"Special_SubstituteToMon",side==Side::Player,side==Side::Player,self.turn).expect("native substitute swap script");
                    anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(id,id,std::array::from_fn(|n|{let (s,i)=battler_at(n);self.battler(s,i).mon.species.clone()}));
                    anim.bind_substitute_pictures(std::array::from_fn(|n|{let (s,i)=battler_at(n);self.shown_substitute(s,i,None)}));
                    page.faint_anim=Some(anim);page.phase=DoubleStrikePhase::FaintSwap;
                } else {page.phase=DoubleStrikePhase::FaintSwapController;}
            }
            DoubleStrikePhase::FaintSwap=>{
                let anim=page.faint_anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                if anim.is_done() {page.phase=DoubleStrikePhase::FaintSwapController;}
            }
            DoubleStrikePhase::FaintSwapController=>{
                let v=page.faint_visual.as_mut().unwrap();v.converted=true;page.faint_anim=None;
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(firered_data::sfx::SE_FAINT,if v.player {-64} else {63},crate::sfx::SfxSource::Battle));page.phase=DoubleStrikePhase::FaintSlide;
            }
            DoubleStrikePhase::FaintSlide=>{if page.faint_visual.as_mut().unwrap().tick() {page.phase=DoubleStrikePhase::FaintController;}}
            DoubleStrikePhase::FaintController=>{self.faint_hidden[page.faint_visual.as_ref().unwrap().battler]=true;page.phase=DoubleStrikePhase::FaintClear;}
            DoubleStrikePhase::FaintClear=>{
                let (side,slot)=battler_at(page.faint_visual.as_ref().unwrap().battler);self.clear_fainted_battler(dex,side,slot);
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                page.printer=crate::game::BattleLearnPage::new_script_wait(&self.faint_caption(side,slot),1,per);page.phase=DoubleStrikePhase::FaintCaption;
            }
            DoubleStrikePhase::FaintCaption=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {page.printer=crate::game::BattleLearnPage::new_script_wait("",1,per);page.phase=DoubleStrikePhase::FaintEmpty;}
            }
            DoubleStrikePhase::FaintEmpty=>{
                let per=crate::game::text_speed_per_char(self.text_speed) as usize;let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done || page.printer.script_wait_finished() {
                    let (side,slot)=battler_at(page.faint_visual.as_ref().unwrap().battler);
                    // tryfaintmon's movie returns to moveend. GiveExp belongs to
                    // HandleFaintedMonActions after contact/item effects, not here.
                    if side==Side::Player {self.store_battler(slot);}
                    page.phase=DoubleStrikePhase::FaintReturn;
                }
            }
            DoubleStrikePhase::FaintReturn=>{
                page.faint_visual=None;page.post_cursor+=1;
                page.phase=if page.post_cursor<page.post_messages.len() {DoubleStrikePhase::PostMessageRegister} else {page.post_resume};
            }
            DoubleStrikePhase::PursuitChoice=>{self.pursuit_choice(&page);page.phase=DoubleStrikePhase::AfterHit;}
            DoubleStrikePhase::AfterHit=>{
                if self.return_group_pass(&mut page,dex) {self.live_strike=Some(page);return true;}
                if page.pursuit.is_some() {self.finish_pursuit(dex,&page);}
                else {self.finish_native_present_target(&page);self.finish_native_move();}
                self.continue_messages();return true;
            }
        }
        if matches!(page.phase,DoubleStrikePhase::SubstituteDamageCaption|DoubleStrikePhase::SubstituteFadeCaption|DoubleStrikePhase::PostMessageWait|DoubleStrikePhase::FaintCaption|DoubleStrikePhase::FaintEmpty) {
            if let Some(p)=&mut page.native_present {p.text_current=false;}
        }
        self.live_strike=Some(page);true
    }
}
