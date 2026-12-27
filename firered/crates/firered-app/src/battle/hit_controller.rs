//! Hit controller for single battles and field menus.

use super::*;

impl Battle {

    pub(super) fn land_timed_strike_hp(&mut self) {
        if let Some((enemy,after))=self.legacy_strike_hp_target.take() {
            let side=usize::from(enemy);
            let before=self.hp_show[side].unwrap_or(after);
            self.hp_show[side]=Some(after);
            if before!=after {self.hp_anim=Some((enemy,before as i32,after));}
        }
    }

    pub(super) fn multi_attack_display_endpoints(script: &[Step], position: usize) -> Option<([u16; 2], [u16; 2])> {
        let Step::MultiAttack { before_hp, after_hp, .. } = script.get(position)? else { return None };
        let mut endpoints = *after_hp;
        let mut timed = [false; 2];
        for step in &script[position + 1..] {
            match step {
                Step::MultiAttack { .. } | Step::Attack { .. } | Step::Faint { .. }
                    | Step::ExecuteSingleAction { .. } | Step::FinishSingleTurn => break,
                Step::ChangeHp { enemy, before, .. } => {
                    let side = usize::from(*enemy);
                    if !timed[side] { endpoints[side] = *before; timed[side] = true; }
                }
                _ => {}
            }
        }
        Some((*before_hp, endpoints))
    }

    pub(super) fn commit_single_damage(&mut self,_pokedex:&Pokedex)->bool {
        let Some(mut prepared)=self.pending_single_damage.take() else {return false;};
        let mut steps=Vec::new();commit_single_data_only(self,&mut steps,&mut prepared);
        self.multi_hit_data_committed(&prepared, &mut steps);
        if prepared.pursuit_switch {
            let target_hp = if prepared.attacker_is_player { self.enemy.hp } else { self.player.hp };
            self.live_switch_cancelled |= target_hp == 0;
        }
        // Substitute fade is a datahp branch. Survival result follows critical text.
        let mut at=self.script_pos+1;
        if prepared.before_sub==0 && matches!(self.script.get(at),Some(Step::ShowText(s)) if s=="A critical hit!") {at+=1;}
        self.script.splice(at..at,steps);
        self.pending_single_post=Some(prepared);
        true
    }

    pub(super) fn apply_single_post_hit(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(mut p)=self.pending_single_post.take() else {return;};
        if self.single_multi_hit.is_some() {
            // Multi-hit's chance effect and target faint are after the loop.
            // Each individual hit returns through its own MoveEnd first.
            p.pre_faint_committed=true;
            self.pending_single_post=Some(p);
            self.single_multi_hit_hp_return(steps);
            return;
        }
        let player=p.attacker_is_player;let had_sub=p.before_sub>0;
        if p.live_secondary {
            (p.pending_flinch,p.pending_confusion,p.flinch_focus_band)=apply_single_riders(self,pokedex,player,p.mv_name.clone(),p.mv.clone(),p.mv_use.clone(),p.mv_dmg_class.clone(),p.eff_x10,steps,p.pending_flinch,p.pending_confusion,p.flinch_focus_band,true,had_sub);
        }
        if p.mv_name == "BOUNCE" {
            bounce_paralysis(self,pokedex,player,had_sub,p.mv.secondary_effect_chance,steps);
        }
        if p.pending_confusion && !had_sub {
            if let Some(turns)=self.try_confuse(!player) {
                steps.push(Step::StatusInflict {is_player_target:!player,status:StatusCondition::Confusion(turns)});
            }
        }
        p.pending_confusion=false;
        if let Some(certain)=p.pending_flinch.take() {apply_flinch(self,player,had_sub,certain,steps);}
        self.pending_single_post=Some(p);
        steps.push(Step::ApplySinglePreFaint);
    }

    pub(super) fn apply_single_pre_faint(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(mut p)=self.pending_single_post.take() else {return;};
        let player=p.attacker_is_player;
        let (hp,sub)=if player {(self.enemy.hp,self.enemy_sub)}else{(self.player.hp,self.player_sub)};
        let dealt=if p.before_sub>0 {p.before_sub.saturating_sub(sub)}else{p.before_hp.saturating_sub(hp)};
        let before=steps.len();
        steps.append(&mut p.ohko_results);
        recoil_before_target_faint(self,player,&p.mv,dealt,steps);
        drain_before_target_faint(self,player,&p.mv,dealt,is_physical(&p.mv_dmg_class),steps);
        self.pending_single_post=Some(p);
        if steps.len()>before {steps.push(Step::ApplySingleTryFaint);}
        else {self.apply_single_try_faint(pokedex,steps);}
    }

    pub(super) fn apply_single_try_faint(&mut self,_pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(mut p)=self.pending_single_post.take() else {return;};
        p.target_faint_announced=target_faint_before_contact(self,p.attacker_is_player,&p.mv_name,true,steps);
        p.pre_faint_committed=true;
        self.pending_single_post=Some(p);
        // tryfaintmon returns to a later moveend opcode, including the
        // no-faint branch. Do not execute contact inside this callback.
        steps.push(Step::ApplySingleMoveEnd);
    }

    pub(super) fn apply_single_move_end(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(p)=self.pending_single_post.take() else {return;};
        if p.pursuit_switch {
            // BattleScript_PursuitDmgOnSwitchOut executes cases 3..6:
            // ON_DAMAGE through CHOICE, without Rage/Defrost or case 9.
            self.pending_single_post=Some(p);
            self.apply_single_damage_tail_live(pokedex,steps);
            return;
        }
        let player=p.attacker_is_player;
        let target=if player {&self.enemy}else{&self.player};
        let rage=if player {self.enemy_rage}else{self.player_rage};
        let attack=if player {self.enemy_stages.attack}else{self.player_stages.attack};
        let fires=p.before_sub==0 && target.hp>0 && target.hp<p.before_hp
            && p.mv.power!=0 && rage && attack<6;
        if fires {
            if player {self.enemy_stages.modify(StatKind::Attack,1);}
            else {self.player_stages.modify(StatKind::Attack,1);}
            let name=if player {self.foe_name()}else{self.player.display_name().to_string()};
            steps.push(Step::ShowText(format!("{name}'s\nrage is building!")));
        }
        self.pending_single_post=Some(p);
        if fires {steps.push(Step::ApplySingleDefrost);}
        else {self.apply_single_defrost(pokedex,steps);}
    }

    pub(super) fn apply_single_defrost(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(p)=self.pending_single_post.take() else {return;};
        let player=p.attacker_is_player;
        let target=if player {&self.enemy}else{&self.player};
        let frozen=if player {self.enemy_status}else{self.player_status};
        // MOVEEND_DEFROST: the body must have taken special FIRE damage.
        let fires=p.before_sub==0 && target.hp>0 && target.hp<p.before_hp
            && p.mv_use.move_type=="TYPE_FIRE" && !is_physical(&p.mv_dmg_class)
            && frozen==StatusCondition::Freeze;
        if fires {
            self.pending_defrost_icon=Some(!player);
            if player {self.enemy_status=StatusCondition::None;}
            else {self.player_status=StatusCondition::None;}
            let name=if player {self.foe_name()}else{self.player.display_name().to_string()};
            steps.push(Step::ShowText(format!("{name} was\ndefrosted!")));
        }
        self.pending_single_post=Some(p);
        if fires {steps.push(Step::ApplySingleDamageTail);}
        else {self.apply_single_damage_tail_live(pokedex,steps);}
    }

    pub(super) fn apply_single_damage_tail_live(&mut self,pokedex:&Pokedex,steps:&mut Vec<Step>) {
        let Some(p)=self.pending_single_post.take() else {return;};
        // BattleScript_DefrostedViaFireMove updates the icon after its wait.
        self.pending_defrost_icon=None;
        if !p.pursuit_switch && self.single_move_end_synchronize(false) {
            self.pending_single_post=Some(p);
            steps.extend([Step::SingleSynchronize {attacker:false}, Step::ApplySingleDamageTail]);
            return;
        }
        let player=p.attacker_is_player;
        if self.queue_single_contact(&p, steps) {
            self.pending_single_post=Some(p);
            steps.push(Step::ApplySingleDamageTail);
            return;
        }
        apply_single_damage_tail(self,pokedex,steps,*p,None);
        finish_explosion(self,pokedex,steps,0);
        self.release_strike_hp(!player);
    }

    pub(super) fn tick_single_destiny_bond(&mut self, input:&InputState) -> bool {
        let Some(mut bond)=self.single_destiny_bond.take() else {return false;};
        match bond.phase {
            0=>{
                if self.message_typed() {bond.phase=1;bond.wait=1;}
                else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.typed_frames=self.typed_cost();
                } else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            1=>{
                bond.wait+=1;
                if bond.wait>=B_WAIT_TIME_LONG {
                    let side=usize::from(!bond.player);
                    self.hp_show[side]=None;self.strike_hp_target[side]=None;self.hp_hold_recoil[side]=false;
                    self.hp_anim=Some((!bond.player,i32::from(bond.hp),0));
                    bond.phase=2;
                }
            }
            2=>{
                if self.hp_anim.is_none() {
                    // Controller endpoint stays visible until datahpupdate.
                    self.hp_show[usize::from(!bond.player)]=Some(0);
                    bond.phase=3;
                }
            }
            3=>{
                if bond.player {self.player.hp=0;}else {self.enemy.hp=0;}
                self.bide_feed(bond.player,u32::from(bond.hp));
                self.hp_show[usize::from(!bond.player)]=None;
                bond.phase=4;
            }
            _=>{
                self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();
                return true;
            }
        }
        self.single_destiny_bond=Some(bond);true
    }

    pub(super) fn set_single_substitute(&mut self,player:bool)->Result<(u16,u16),SubstituteRefusal> {
        let (mon,sub)=if player {(&self.player,self.player_sub)}else{(&self.enemy,self.enemy_sub)};
        if sub>0 {return Err(SubstituteRefusal::Already);}
        let cost=(mon.max_hp/4).max(1);let start=mon.hp;
        if start<=cost {return Err(SubstituteRefusal::TooWeak);}
        if player {self.player_sub=cost;self.player_trapped=0;self.player_wrap_move=None;}
        else {self.enemy_sub=cost;self.enemy_trapped=0;self.enemy_wrap_move=None;}
        self.substitute_picture[usize::from(!player)]=Some(false);
        Ok((start,cost))
    }
    pub(super) fn commit_single_substitute_cost(&mut self,player:bool,start:u16,cost:u16) {
        let target=start.saturating_sub(cost);
        if player {self.player.hp=target;if let Some(row)=self.party.first_mut() {row.hp=target;}self.player_took_phys=cost;}
        else {self.enemy.hp=target;self.enemy_took_phys=cost;}
        self.bide_feed(player,u32::from(cost));
    }
    pub(super) fn tick_single_substitute_cost(&mut self,input:&InputState)->bool {
        let Some(mut p)=self.single_substitute_cost.take() else {return false;};
        match p.phase {
            0=>{self.single_substitute_cost=Some(p);return false;}
            1=>{if self.hp_anim.is_none() {self.hp_show[usize::from(!p.player)]=Some(p.start.saturating_sub(p.cost.min(10000)));p.phase=2;}}
            2=>{
                assert_eq!(if p.player {self.player.hp}else{self.enemy.hp},p.start,"substitute cost owns unchanged body HP");
                self.commit_single_substitute_cost(p.player,p.start,p.cost);self.hp_show[usize::from(!p.player)]=None;p.phase=3;
            }
            3=>{self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;}
            4=>{
                if self.message_typed() {p.phase=5;p.pause=1;}
                else if input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B) {self.typed_frames=self.typed_cost();}
                else {self.typed_frames=self.typed_frames.saturating_add(1);}
            }
            _=>{
                p.pause+=1;
                if p.pause>=32 {
                    let text=if p.failure==Some(true) {
                        let name=if p.player {self.player.display_name().to_string()}else{self.foe_name()};format!("{name} already\nhas a SUBSTITUTE!")
                    }else {"It was too weak to make\na SUBSTITUTE!".into()};
                    self.show_box(text.split('\n').map(str::to_string).collect());self.step_beat=self.typed_cost()+B_WAIT_TIME_LONG;self.phase=BattlePhase::Resolving {t:0};return true;
                }
            }
        }
        self.single_substitute_cost=Some(p);true
    }

    #[inline(never)]
    pub(super) fn substitute_swap_animation(&self,player:bool,load_mon:bool)->Box<crate::move_anim::MoveAnim<'static>> {
        let label=if load_mon {"Special_SubstituteToMon"}else{"Special_MonToSubstitute"};
        let mut anim=crate::move_anim::MoveAnim::from_label_boxed(firered_data::move_anims::MoveAnimsDb::shared(),label,player,player,0).expect("original substitute swap");
        anim.species=std::array::from_fn(|id|self.single_animation_species(id));anim.bind_picture_forms(self.animation_forms());
        anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);anim
    }
    pub(super) fn advance_single_move_controller(&mut self) {
        let mut controller=self.single_move_controller.take().unwrap();
        match controller.phase {
            0=>{
                let mut main=controller.main.take().unwrap();
                main.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                self.move_anim=Some(main);controller.phase=1;
            }
            1=>{
                if controller.remaining<2 {
                    self.move_anim=Some(self.substitute_swap_animation(controller.player,false));
                    self.substitute_move_body[usize::from(!controller.player)]=false;controller.phase=2;
                } else {self.move_anim=None;controller.phase=3;}
            }
            2=>{self.move_anim=None;controller.phase=3;}
            _=>unreachable!("controller acknowledgement runs on its own callback"),
        }
        self.single_move_controller=Some(controller);
    }
    pub(super) fn finish_move_animation_controller(&mut self,player:bool) {
        if let Some(p)=self.single_substitute_cost.as_mut().filter(|p|p.phase==0 && p.player==player) {
            let target=p.start.saturating_sub(p.cost.min(10000));p.phase=1;
            let id=usize::from(!player);self.hp_show[id]=None;self.strike_hp_target[id]=None;self.hp_hold_recoil[id]=false;
            self.hp_anim=Some((!player,i32::from(p.start),target));self.strike=None;
            return;
        }
        let victim_enemy=player;
        if let Some(hit)=self.pending_hit.take() {self.hit_anim=Some(hit);}
        if self.pending_single_damage.is_some() {self.strike=Some(StrikeBeat::Hit {victim_enemy});}
        else {self.strike_show_side=None;self.release_strike_hp(victim_enemy);}
    }

    pub(super) fn tick_single_faint(&mut self,pokedex:&Pokedex)->bool {
        let Some(mut f)=self.single_faint.take() else {return false;};
        match f.phase {
            0=>{f.pause+=1;if f.pause>=64 {
                if !f.visual.converted {
                    let mut anim=crate::move_anim::MoveAnim::from_label_boxed(firered_data::move_anims::MoveAnimsDb::shared(),"Special_SubstituteToMon",!f.enemy,!f.enemy,0).expect("original substitute swap");
                    anim.species=[self.player.species.clone(),self.enemy.species.clone()];
                    anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                    f.swap=Some(anim);f.phase=4;
                } else {f.phase=1;self.queue_faint_se(!f.enemy);}
            }}
            1=>{if f.visual.tick() {f.phase=2;}}
            2=>{self.faint_hidden[usize::from(f.enemy)]=true;if !f.enemy {self.apply_player_faint_friendship(self.enemy.level);}self.clear_effects_on_faint(!f.enemy,pokedex);f.phase=3;self.show_box(f.caption.clone());}
            4=>{let anim=f.swap.as_mut().unwrap();anim.tick_shared(&mut self.rng);if anim.is_done() {f.phase=5;}}
            5=>{f.swap=None;f.visual.converted=true;self.substitute_picture[usize::from(f.enemy)]=Some(false);f.phase=1;self.queue_faint_se(!f.enemy);}
            _=>{
                if self.message_typed() {
                    self.message.clear();self.typing=false;self.script_pos+=1;
                    self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
                }
                self.typed_frames=self.typed_frames.saturating_add(1);
            }
        }
        self.single_faint=Some(f);true
    }

    /// Release this strike's healthboxes at healthbarupdate, using the
    /// recorded hit endpoint rather than the already-planned turn's HP.
    /// The single animation slot scrolls the victim; simultaneous contact
    /// damage on the attacker still jumps to this hit's own endpoint.
    pub(super) fn release_strike_hp(&mut self, victim_enemy: bool) {
        self.strike_show_side = None;
        for enemy in [victim_enemy, !victim_enemy] {
            // The victim's box always catches up here; the other
            // side's only when its held value is this strike's own
            // recoil (M1014).
            if enemy != victim_enemy && !self.hp_hold_recoil[usize::from(enemy)] {
                continue;
            }
            self.hp_hold_recoil[usize::from(enemy)] = false;
            let Some(old) = self.hp_show[usize::from(enemy)].take() else {
                continue;
            };
            let live = if enemy { self.enemy.hp } else { self.player.hp };
            let real = self.strike_hp_target[usize::from(enemy)].take().unwrap_or(live);
            if real != live { self.hp_show[usize::from(enemy)] = Some(real); }
            let native_controller=self.pending_single_damage.as_ref().is_some_and(|p|p.attacker_is_player==enemy)
                && if enemy {self.enemy_sub==0}else{self.player_sub==0};
            if (old!=real || native_controller) && self.hp_anim.is_none() {
                self.hp_anim = Some((enemy, old as i32, real));
            }
        }
    }

    /// One native CalcNewBarValue callback; endpoint has a separate -1 callback.
    pub(super) fn tick_hp_scroll(&mut self) {
        self.frame+=1;
        if self.ball_anim.is_some() {return;}
        let Some((enemy,shown,target))=&mut self.hp_anim else {self.hp_native=None;return;};
        let max=if *enemy {self.enemy.max_hp}else{self.player.max_hp};
        let needs_init=self.hp_native.as_ref().is_none_or(|(side,bar)|*side!=*enemy || bar.max!=max || bar.target!=*target || i32::from(bar.shown)!=*shown);
        if needs_init {self.hp_native=Some((*enemy,crate::hp_bar::HpBar::new(max,*shown as u16,*target)));}
        let bar=&mut self.hp_native.as_mut().unwrap().1;
        let finished=bar.tick();*shown=i32::from(bar.shown);
        if finished {self.hp_anim=None;self.hp_native=None;}
    }
}
