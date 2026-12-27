//! Native successful move-healing tail. The selected/called action owns its
//! preparation and PP; this owner runs the subsequent script before controllers.
//! Animation VM, native HP bar and native text printer supply completion, never
//! an estimated movie length. See battle_scripts_1.s:673-686,735-747,2028-2037.
use super::*;
use crate::battle_sendout::Controller as SharedController;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Pc {
    AttackString,PreHeal(u8),PrepareRest,PrepareRefresh,RestPause,RestString,RestWait,StatusIcon,WaitStatus,
    AttackAnimation,NoAnimationPause,WaitAnimation,IgnoreSubstitute,HealthBar,
    DataHp,ResultString,ResultWait,FullPause,FullString,Finish,
}
#[derive(Clone,Debug)]
enum Controller {
    Idle,Print {id:u16,text:String},WaitPrinter,
    HandleMove,DoMove(u8),HandleBar,BarDone,SetHp(u16),SetStatus(Option<StatusCondition>),StatusIcon,StatusIconDone,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Movie {Main,Special}
#[derive(Clone,Copy,PartialEq,Eq)]
enum AnimationCallback {MainScript,MainTail,SpecialTail}

#[derive(Clone)]
pub struct MoveHeal {
    pub(super) actor:bool,pub(super) target:bool,
    pub(super) move_name:String,pub(super) raw_damage:i32,
    pub(super) start:u16,pub(super) final_hp:u16,
    pub(super) pc:Pc,
    pub(super) visible_status:StatusCondition,
    rest:Option<bool>,refresh:bool,anim_turn:u32,move_power:u16,
    controllers:[Controller;2],local_exec:u32,
    sound_timer:[u8;2],
    movie:Option<Movie>,ignore_substitute:bool,counter:u16,
    // The enemy's active permanent row otherwise aliases its Battle mon in
    // this host. Retain its actual pre-request data until SetMonData consumes
    // the packet, just as the player's independent party[0] does.
    enemy_party_hp:u16,
    result_flags:u8,
}
impl MoveHeal {
    pub(super) fn new(b:&Battle,context:&mut native_action::ActionContext,amount:u16,rest:Option<bool>,anim_turn:u32)->Self {
        let target=context.target==0;
        let mon=if target {&b.player}else {&b.enemy};
        let print=context.marker&(native_pp::NO_ATTACK_STRING|native_action::ATTACKSTRING_PRINTED)==0;
        if print {context.marker|=native_action::ATTACKSTRING_PRINTED;}
        let raw_damage=-i32::from(amount);
        Self {actor:context.player,target,move_name:context.current.clone(),raw_damage,
            start:mon.hp,final_hp:mon.hp.wrapping_sub(raw_damage as u16).min(mon.max_hp),
            pc:if print {Pc::AttackString}else if rest.is_some(){Pc::PrepareRest}else{Pc::AttackAnimation},
            visible_status:b.healthbox_status(context.player),
            rest,refresh:false,anim_turn,move_power:b.studio_moves.get(&context.current).map(|(m,_)|m)
                .or_else(||Pokedex::shared().move_(&context.current)).map_or(0,|m|u16::from(m.power)),
            controllers:[Controller::Idle,Controller::Idle],local_exec:0,sound_timer:[0;2],movie:None,
            ignore_substitute:false,counter:0,enemy_party_hp:b.enemy_party_mon().hp,result_flags:0}
    }
    pub(super) fn present(b:&Battle,context:&mut native_action::ActionContext,amount:u16,flags:u8,full:bool)->Self {
        let mut p=Self::new(b,context,amount,None,0);p.result_flags=flags;
        p.pc=if full {Pc::FullPause}else {Pc::AttackAnimation};
        if flags&0x29!=0 {p.final_hp=p.start;}p
    }
    pub(super) fn refresh(b: &Battle, context: &mut native_action::ActionContext) -> Self {
        let mut state = Self::new(b, context, 0, None, 0);
        state.refresh = true;
        if state.pc != Pc::AttackString { state.pc = Pc::PrepareRefresh; }
        state
    }

    pub(super) fn status_icon(&self, player: bool) -> Option<StatusCondition> {
        (self.actor == player && (self.rest.is_some() || self.refresh)).then_some(self.visible_status)
    }

    fn after_attack(&self)->Pc {
        if self.refresh { Pc::PrepareRefresh }
        else if self.rest.is_some() { Pc::PrepareRest }
        else { Pc::PreHeal(0) }
    }
}

impl Battle {
    fn heal_exec(&self,p:&MoveHeal)->u32 {
        self.native_sendout.as_ref().map_or(p.local_exec,|n|n.owner.state.exec_mask)
    }
    fn heal_register(&mut self,p:&mut MoveHeal,id:usize,controller:Controller,shared:SharedController) {
        assert!(matches!(p.controllers[id],Controller::Idle),"one actual controller command per battler");
        p.controllers[id]=controller;
        if let Some(n)=&mut self.native_sendout {
            n.owner.state.exec_mask|=1<<id;n.owner.state.completed_mask&=!(1<<id);
            n.owner.state.controllers[id]=shared;
        }else {p.local_exec|=1<<id;}
    }
    fn heal_ack(&mut self,p:&mut MoveHeal,id:usize) {
        p.controllers[id]=Controller::Idle;
        if let Some(n)=&mut self.native_sendout {
            n.owner.state.exec_mask&=!(1<<id);n.owner.state.completed_mask|=1<<id;
            n.owner.state.controllers[id]=SharedController::RunCommand;
        }else {p.local_exec&=!(1<<id);}
    }
    fn heal_name(&self,player:bool)->String {
        if player {self.player.display_name().to_owned()}else {self.foe_name()}
    }
    fn heal_se_playing(&mut self,p:&mut MoveHeal,id:usize)->bool {
        // Literal IsBattleSEPlaying: thirty busy controller observations stop
        // both native SE players, rather than waiting forever on a loop.
        if self.native_se_playing {
            p.sound_timer[id]=p.sound_timer[id].wrapping_add(1);
            if p.sound_timer[id]<30 {return true;}
            self.pending_sfx.push(crate::sfx::SfxRequest::stop_se_players());
        }
        p.sound_timer[id]=0;false
    }
    fn heal_print(&mut self,p:&mut MoveHeal,id:u16,text:String) {
        self.heal_register(p,usize::from(!p.actor),Controller::Print {id,text},SharedController::WaitTextPrinter);
    }

    /// One native battle-script command. Controller callbacks run afterwards;
    /// clearing a bit in this CB1 cannot admit another command in the same CB1.
    fn heal_script(&mut self,p:&mut MoveHeal) {
        // RunBattleScriptCommands guards *every* opcode before dispatch,
        // including Cmd_orword, whose own body has no additional check.
        if self.heal_exec(p)!=0 {return;}
        match p.pc {
            Pc::AttackString=>{
                let text=format!("{} used\n{}!",self.heal_name(p.actor),self.move_label(&p.move_name));
                self.heal_print(p,4,text);p.pc=p.after_attack();
            }
            // Original ppreduce -> recoverbasedonsunlight/setdamage -> jump to PresentHealTarget.
            Pc::PreHeal(step)=>{
                p.pc=if step+1<3 {Pc::PreHeal(step+1)}else {Pc::AttackAnimation};
            }
            Pc::PrepareRest=>{
                if p.actor {self.player_status=StatusCondition::Sleep(3);self.player_toxic_turns=0;}
                else {self.enemy_status=StatusCondition::Sleep(3);self.enemy_toxic_turns=0;}
                self.heal_register(p,usize::from(!p.actor),Controller::SetStatus(Some(StatusCondition::Sleep(3))),SharedController::SetMonData);
                p.counter=0;p.pc=Pc::RestPause;
            }
            Pc::PrepareRefresh => {
                if p.actor { self.player_status = StatusCondition::None; self.player_toxic_turns = 0; }
                else { self.enemy_status = StatusCondition::None; self.enemy_toxic_turns = 0; }
                self.heal_register(p, usize::from(!p.actor), Controller::SetStatus(None), SharedController::SetMonData);
                p.pc = Pc::AttackAnimation;
            }
            Pc::RestPause=>{p.counter+=1;if p.counter>=32 {p.counter=0;p.pc=Pc::RestString;}},
            Pc::RestString=>{
                let statused=p.rest.unwrap();
                let text=if statused {format!("{} slept and\nbecame healthy!",self.heal_name(p.actor))}
                    else {format!("{} went\nto sleep!",self.heal_name(p.actor))};
                self.heal_print(p,if statused {83}else {82},text);p.pc=Pc::RestWait;
            }
            Pc::RestWait|Pc::ResultWait=>{
                p.counter+=1;
                if p.counter>=B_WAIT_TIME_LONG as u16 {p.counter=0;p.pc=if p.pc==Pc::RestWait || p.refresh {Pc::StatusIcon}else {Pc::Finish};}
            }
            Pc::StatusIcon=>{
                self.heal_register(p,usize::from(!p.actor),Controller::StatusIcon,SharedController::StatusIcon);
                p.pc=Pc::WaitStatus;
            }
            Pc::WaitStatus=>{p.pc=if p.refresh {Pc::Finish}else {Pc::AttackAnimation};},
            Pc::AttackAnimation=>{
                if !self.anim_on || p.result_flags&0x29!=0 {p.counter=0;p.pc=Pc::NoAnimationPause;}
                else {self.heal_register(p,usize::from(!p.actor),Controller::HandleMove,SharedController::MoveAnimation);p.pc=Pc::WaitAnimation;}
            }
            // Original BattleScript_Pausex20, not an estimated movie duration.
            Pc::NoAnimationPause=>{p.counter+=1;if p.counter>=32 {p.counter=0;p.pc=Pc::WaitAnimation;}},
            Pc::WaitAnimation=>{p.pc=if p.refresh {Pc::ResultString}else {Pc::IgnoreSubstitute};},
            Pc::IgnoreSubstitute=>{p.ignore_substitute=true;p.pc=Pc::HealthBar;},
            Pc::HealthBar=>{
                assert!(p.ignore_substitute);
                if p.result_flags&0x29==0 {self.heal_register(p,usize::from(!p.target),Controller::HandleBar,SharedController::HealthBarUpdate);}
                p.pc=Pc::DataHp;
            }
            Pc::DataHp=>{
                assert!(p.ignore_substitute);
                if p.result_flags&0x29!=0 {p.pc=Pc::ResultString;return;}
                p.ignore_substitute=false;
                let mon=if p.target {&mut self.player}else {&mut self.enemy};
                // Literal u16 assignment and then clamp from Cmd_datahpupdate.
                mon.hp=mon.hp.wrapping_sub(p.raw_damage as u16).min(mon.max_hp);
                let hp=mon.hp;p.final_hp=hp;
                self.heal_register(p,usize::from(!p.target),Controller::SetHp(hp),SharedController::SetMonData);
                p.pc=Pc::ResultString;
            }
            Pc::ResultString=>{
                if p.refresh {
                    self.heal_print(p, 167, format!("{}'s status\nreturned to normal!", self.heal_name(p.actor)));
                } else {
                    self.heal_print(p,75,format!("{} regained\nhealth!",self.heal_name(p.target)));
                }
                p.pc=Pc::ResultWait;
            }
            Pc::FullPause=>{p.counter+=1;if p.counter>=32 {p.counter=0;p.pc=Pc::FullString;}},
            Pc::FullString=>{
                self.heal_print(p,76,format!("{}'s\nHP is full!",self.heal_name(p.target)));p.pc=Pc::ResultWait;
            }
            Pc::Finish=>{},
        }
    }

    #[inline(never)]
    fn heal_main_movie(&self,p:&MoveHeal)->Box<crate::move_anim::MoveAnim<'static>> {
        let db=firered_data::move_anims::MoveAnimsDb::shared();
        let mut anim=if let Some((owned,sprites))=self.studio_animations.get(&p.move_name) {
            let mut a=crate::move_anim::MoveAnim::from_owned_boxed(owned.clone(),"PREVIEW",p.actor,p.target,p.anim_turn).expect("owned healing move animation");
            a.preview_sprites=Some(sprites.clone());a
        }else {crate::move_anim::MoveAnim::new_boxed(db,self.move_animation_source(&p.move_name),p.actor,p.target,p.anim_turn).expect("original healing move animation")};
        anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());anim.species=[self.player.species.clone(),self.enemy.species.clone()];
        anim.friendship = [self.player.friendship, self.enemy.friendship, 0, 0];
        if self.is_trainer { anim.bind_single_trainer_slots(); }
        anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
        anim.move_power=p.move_power.min(255) as u8;anim.move_damage=p.raw_damage;anim
    }
    /// Actual VM callback and its audio leaves. Main animation is called from
    /// DoMoveAnimation state2; the substitute special is advanced after CB1.
    fn heal_movie_callback(&mut self,anim:&mut crate::move_anim::MoveAnim<'static>,p:&MoveHeal,phase:AnimationCallback)->bool {
        let before=anim.sfx_log.len();let cries=anim.cry_log.len();
        let done=!match phase {
            AnimationCallback::MainScript=>anim.native_main_callback_shared(&mut self.rng),
            AnimationCallback::MainTail=>anim.native_main_cb2_shared(&mut self.rng),
            AnimationCallback::SpecialTail=>anim.native_special_cb2_shared(&mut self.rng),
        };
        anim.queue_sound_requests(before, &mut self.pending_sfx);
        let fresh=anim.cry_log[cries..].iter().map(|c|(c.mode,c.side)).collect::<Vec<_>>();
        if done&&phase!=AnimationCallback::MainScript {for id in 0..2 {self.substitute_picture[id]=anim.drawn_substitute_picture(id);}}
        for (mode,side) in fresh {
            let player=if side==0||side==2 {p.actor}else {p.target};
            let species=if player {self.player.species.clone()}else {self.displayed_enemy().species.clone()};
            self.queue_cry(&species,mode,if player {crate::sfx::SOUND_PAN_ATTACKER}else {crate::sfx::SOUND_PAN_TARGET});
        }
        done
    }
    fn heal_controller(&mut self,p:&mut MoveHeal,id:usize) {
        match p.controllers[id].clone() {
            Controller::Idle=>{},
            Controller::Print {id:string_id,text}=>{
                self.put_native_message(string_id,text,&[]);p.controllers[id]=Controller::WaitPrinter;
            }
            Controller::WaitPrinter=>{
                if let Some(text)=&mut self.native_text {text.controller();}
                if self.native_text.as_ref().is_some_and(|text|text.complete()) {self.heal_ack(p,id);}
            }
            Controller::HandleMove=>{
                // Player/OpponentHandleMoveAnimation wait for actual SE state.
                if !self.heal_se_playing(p,id) {p.controllers[id]=Controller::DoMove(0);}
            }
            Controller::DoMove(0)=>{
                let behind=self.shown_substitute(p.actor);
                if behind&&!self.substitute_move_body[id] {
                    self.substitute_move_body[id]=true;
                    self.move_anim=Some(self.substitute_swap_animation(p.actor,true));p.movie=Some(Movie::Special);
                }
                p.controllers[id]=Controller::DoMove(1);
            }
            Controller::DoMove(1)=>{
                if p.movie.is_none() {self.move_anim=Some(self.heal_main_movie(p));p.movie=Some(Movie::Main);p.controllers[id]=Controller::DoMove(2);}
            }
            Controller::DoMove(2)=>{
                let mut anim=self.move_anim.take().expect("owned main move callback");
                if self.heal_movie_callback(&mut anim,p,AnimationCallback::MainScript) {
                    // EOF is observed in CB1. Its same-cycle CB2 must still
                    // publish/run the old scene before the object is retired.
                    self.move_heal_main_tail=Some(anim);
                    p.movie=None;
                    if if p.actor {self.player_sub>0}else {self.enemy_sub>0} {
                        self.move_anim=Some(self.substitute_swap_animation(p.actor,false));p.movie=Some(Movie::Special);
                        self.substitute_move_body[id]=false;
                    }
                    p.controllers[id]=Controller::DoMove(3);
                }else {self.move_anim=Some(anim);}
            }
            Controller::DoMove(3)=>{if p.movie.is_none(){self.heal_ack(p,id);}},
            Controller::DoMove(_)=>unreachable!("original move animation state"),
            Controller::HandleBar=>{
                let (max,old)=if p.target {let m=self.party.first().expect("active player party");(m.max_hp,m.hp)}
                    else {(self.enemy_party_mon().max_hp,p.enemy_party_hp)};
                // The packet carries raw signed damage, even if final HP
                // gains only one point. Native CalcNewBarValue does the clamp.
                let target=(i32::from(old)-i32::from(p.raw_damage as i16)).clamp(0,i32::from(max)) as u16;
                self.hp_anim=Some((!p.target,i32::from(old),target));
                self.hp_native=Some((!p.target,crate::hp_bar::HpBar::new(max,old,target)));
                self.hp_show[usize::from(!p.target)]=Some(old);
                p.controllers[id]=Controller::BarDone;
            }
            Controller::BarDone=>{
                let bar=&mut self.hp_native.as_mut().expect("actual healing bar callback").1;
                let done=bar.tick();let shown=bar.shown;
                self.hp_show[usize::from(!p.target)]=Some(shown);
                if let Some((_,n,_))=&mut self.hp_anim {*n=i32::from(shown);}
                if done {self.hp_anim=None;self.hp_native=None;self.heal_ack(p,id);self.sync_low_hp_sound();}
            }
            Controller::SetHp(hp)=>{
                if p.target {self.party.first_mut().expect("active player party").hp=hp;}
                else {p.enemy_party_hp=hp;if let Some(mon)=&mut self.enemy_transform_original {mon.hp=hp;}}
                self.hp_show[usize::from(!p.target)]=None;
                self.heal_ack(p,id);
            }
            Controller::SetStatus(status)=>{
                if p.actor {self.party.first_mut().expect("active player party").status=status;self.player.status=status;}
                else {self.enemy.status=status;if let Some(mon)=&mut self.enemy_transform_original {mon.status=status;}}
                self.heal_ack(p,id);
            }
            Controller::StatusIcon=>{
                if !self.heal_se_playing(p,id) {
                    // Oak's first battle keeps the original healthbox badge
                    // through Rest's movie and HP scroll. The party already
                    // sleeps for three turns, just as in an ordinary battle.
                    if p.rest.is_none() || !self.has_first_battle_tutorial() {
                        p.visible_status=if p.actor {self.player_status}else {self.enemy_status};
                    }
                    p.controllers[id]=Controller::StatusIconDone;
                }
            }
            // updatestatusicon launches no status animation. Its installed
            // CompleteOnFinishedStatusAnimation still runs on the next CB1.
            Controller::StatusIconDone=>{self.heal_ack(p,id);},
        }
    }
    pub(super) fn tick_move_heal(&mut self)->bool {
        let Some(mut p)=self.single_move_heal.take() else {return false;};
        self.frame+=1;
        let finishing=p.pc==Pc::Finish;
        self.heal_script(&mut p);
        if finishing && self.heal_exec(&p)==0 {
            // The real healing tail retains its final result bits through
            // movie/bar/data/text, before the shared MoveEnd consumes them.
            self.native_single_move_result(p.result_flags);
            self.script_pos+=1;self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();return true;
        }
        // Real ascending battler callbacks, following this frame's script.
        for id in 0..2 {self.heal_controller(&mut p,id);}
        if let Some(mut main)=self.move_heal_main_tail.take() {
            self.heal_movie_callback(&mut main,&p,AnimationCallback::MainTail);
        }
        // Special animation belongs to the sprite/task tail. It cannot clear
        // state3 before state3 sampled this frame's old special-active flag.
        if let Some(mut anim)=self.move_anim.take() {
            let phase=if p.movie==Some(Movie::Special) {AnimationCallback::SpecialTail}else {AnimationCallback::MainTail};
            if self.heal_movie_callback(&mut anim,&p,phase) {p.movie=None;}
            else {self.move_anim=Some(anim);}
        }
        self.sync_low_hp_sound();self.single_move_heal=Some(p);true
    }
    pub(super) fn move_heal_projection(&self)->Option<serde_json::Value> {
        self.single_move_heal.as_ref().map(|p|serde_json::json!({
            "pc":format!("{:?}",p.pc),"actor":p.actor,"target":p.target,
            "move":p.move_name,"raw_damage":p.raw_damage,"start":p.start,"final":p.final_hp,
            "exec":self.heal_exec(p),"controller":p.controllers.iter().map(|v|format!("{v:?}")).collect::<Vec<_>>(),
            "animation_state":p.controllers.iter().find_map(|c|if let Controller::DoMove(state)=c {Some(*state)}else {None}),
            "visible_status":format!("{:?}",p.visible_status),
            "sound_timer":p.sound_timer,
            "movie":p.movie.map(|v|format!("{v:?}")),"anim_turn":p.anim_turn,
            "battle_hp":if p.target {self.player.hp}else {self.enemy.hp},
            "party_hp":if p.target {self.party[0].hp}else {p.enemy_party_hp},
            "shown":self.hp_anim.as_ref().map(|(_,n,_)|*n as u16).or(self.hp_show[usize::from(!p.target)]).unwrap_or(if p.target {self.player.hp}else {self.enemy.hp}),
            "bar":self.hp_native.as_ref().map(|(_,bar)|serde_json::json!({"current":bar.current,"shown":bar.shown,"pixels":bar.pixels(),"target":bar.target})),
            "ignore_substitute":p.ignore_substitute,"counter":p.counter,
            "result_flags":p.result_flags,
        }))
    }
}
