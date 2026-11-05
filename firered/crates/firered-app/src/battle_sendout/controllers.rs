//! Controllers use real task/sprite/healthbox/audio state, not elapsed length.
use super::{ball,Host,Kind,Controller,SpriteFunction,TaskFunction};
impl Host<'_> {
    pub fn command_intro_throw(&mut self,b:u8,kind:Kind) {
        let i=usize::from(b);self.state.kinds[i]=kind;
        match kind {
            Kind::Safari=>{
                self.update_healthbox(b);self.start_healthbox_slide(b);self.show_healthbox(b);
                self.state.controllers[i]=Controller::SafariHealthbox;
            }
            Kind::Player|Kind::Opponent=>{
                ball::begin_trainer_throw(self,b,kind);
                let task=self.create_task(if kind==Kind::Player{TaskFunction::StartPlayerSendout}else{TaskFunction::StartOpponentSendout},5);
                self.tasks.pool.slots[usize::from(task)].data[0]=i16::from(b);
                self.request_hide_party_summary(b);
                self.state.animation.intro_active=true;self.state.controllers[i]=Controller::Dummy;
            }
        }
    }
    pub fn start_sendout_task(&mut self,id:u8,kind:Kind) {
        let data=self.tasks.pool.slots[usize::from(id)].data;
        if kind==Kind::Player&&data[1]<31 {
            self.tasks.pool.slots[usize::from(id)].data[1]=data[1].wrapping_add(1);return;
        }
        let saved=self.state.active;let b=data[0]as u8;self.state.active=b;
        self.state.buffer_party_indexes[usize::from(b)]=self.state.party_indexes[usize::from(b)];
        ball::start_send_out(self,b,kind,false);
        if self.state.flags.double()&&!self.state.flags.multi(){
            let flank=b^2;self.state.active=flank;
            self.state.buffer_party_indexes[usize::from(flank)]=self.state.party_indexes[usize::from(flank)];
            if kind==Kind::Player{self.load_mon_picture(flank);}
            ball::start_send_out(self,flank,kind,false);self.state.active=b;
        }
        self.state.controllers[usize::from(b)]=Controller::TryShinyHealthbox;
        self.state.active=saved;self.tasks.pool.destroy(id);
    }
    fn finish_healthbox(&mut self,b:u8,kind:Kind) {
        self.sprites.destroy(self.state.controller_sprites[usize::from(b)]);
        self.update_healthbox(b);self.start_healthbox_slide(b);self.show_healthbox(b);
        if kind==Kind::Opponent{self.set_shadow(b);}
    }
    pub(super) fn buffer_exec_completed(&mut self,b:u8) {
        let i=usize::from(b);self.state.controllers[i]=Controller::RunCommand;
        self.state.exec_mask&=!(1u32<<b);self.state.completed_mask|=1u32<<b;
    }
    pub fn run_controllers(&mut self) {
        // BattleMainCB1's live ascending-battler controller loop. Each callback
        // may change another battler's controller/exec bit before its turn.
        for b in 0..self.state.battler_count {self.state.active=b;self.run_controller(b);}
    }
    pub fn run_controller(&mut self,b:u8) {
        let i=usize::from(b);let other=b^2;let j=usize::from(other);let kind=self.state.kinds[i];
        match self.state.controllers[i] {
            Controller::Initialize=>{
                self.state.controllers[i]=Controller::RunCommand;
                if kind==Kind::Player{self.state.doing_animation=false;}
            },
            Controller::GetMonData=>self.get_mon_data_controller(b),
            Controller::RunCommand|Controller::Dummy=>{},
            // Actual Message lives in Battle and samples last CB2's active
            // flag at this CB1 controller site; never complete it here.
            Controller::WaitTextPrinter=>{},
            Controller::MoveAnimation|Controller::HealthBarUpdate|Controller::SetMonData|Controller::StatusIcon=>{},
            Controller::SwitchIn(phase)=>super::switch_in::step(self,b,kind,phase),
            Controller::ReturnToBall(phase)=>self.step_return_to_ball(b,phase),
            Controller::HpBarStep=>self.step_health_bar(b),
            Controller::Faint(phase)=>self.step_faint(b,phase),
            Controller::DrawPartySummary=>self.draw_party_summary_controller(b),
            Controller::WaitPartySummary=>self.wait_party_summary_controller(b),
            Controller::TrainerSlide=>{
                if self.sprites.slot(self.state.mon_sprites[i]).callback==SpriteFunction::Dummy {self.buffer_exec_completed(b);}
            }
            Controller::WildMonShiny=>self.wild_intro_controller(b),
            Controller::GeneralAnimationStart(..)|Controller::GeneralAnimationWait=>self.general_animation_controller(b),
            Controller::SafariHealthbox=>{if self.healthbox_callback_dummy(b){self.buffer_exec_completed(b);}}
            Controller::TryShinyHealthbox=>{
                if kind==Kind::Opponent {
                    if !self.state.health[i].tried_shiny&&!self.state.health[i].ball_active{self.try_shiny(b);}
                    if !self.state.health[j].tried_shiny&&!self.state.health[j].ball_active{self.try_shiny(other);}
                }
                if self.state.health[i].ball_active||self.state.health[j].ball_active{return;}
                if kind==Kind::Player {
                    if !self.state.health[i].tried_shiny{self.try_shiny(b);}
                    if !self.state.health[j].tried_shiny{self.try_shiny(other);}
                }
                if self.state.flags.double()&&!self.state.flags.multi(){self.finish_healthbox(other,kind);}
                self.finish_healthbox(b,kind);self.state.animation.intro_active=false;
                self.state.controllers[i]=Controller::WaitShinyHealthbox;
            }
            Controller::WaitShinyHealthbox=>{
                let mut ready=self.healthbox_callback_dummy(b);
                if self.state.flags.double()&&!self.state.flags.multi(){ready=ready&&self.healthbox_callback_dummy(other);}
                // Native queries primary cry even if healthbox is not ready.
                if self.sfx.native_cry_playing_or_clear_songs(){ready=false;}
                if ready&&self.state.health[i].finished_shiny&&self.state.health[j].finished_shiny {
                    for slot in [i,j]{self.state.health[slot].tried_shiny=false;self.state.health[slot].finished_shiny=false;}
                    self.free_sheet(10233);self.free_palette_tag(10233);
                    if self.state.flags.multi(){self.sfx.resume_bgm();}else{self.sfx.set_bgm_volume(256);}
                    if kind==Kind::Player {self.low_hp_music(b);if self.state.flags.double(){self.low_hp_music(other);}}
                    self.state.health[i].intro_delay=3;self.state.controllers[i]=Controller::DelayEnd;
                }
            }
            Controller::DelayEnd=>{
                self.state.health[i].intro_delay=self.state.health[i].intro_delay.wrapping_sub(1);
                if self.state.health[i].intro_delay==255 {self.state.health[i].intro_delay=0;self.buffer_exec_completed(b);}
            }
        }
    }
    pub fn healthbox_callback_dummy(&self,b:u8)->bool {self.sprites.slot(self.state.healthbox_sprites[usize::from(b)]).callback==SpriteFunction::Dummy}
    pub(super) fn low_hp_music(&mut self,b:u8) {
        let i=usize::from(b);let j=usize::from(b^2);let m=self.mon(self.party_mon(b));
        let pixels=if m.max_hp==0{0}else{(u32::from(m.hp)*48/u32::from(m.max_hp)).max(u32::from(m.hp>0))};
        if m.hp>0&&pixels<=9 {
            if !self.state.low_hp_song[i] {
                if !self.state.low_hp_song[j]{self.sfx.loop_se(firered_data::sfx::SE_LOW_HEALTH);}
                self.state.low_hp_song[i]=true;
            }
        }else{
            self.state.low_hp_song[i]=false;
            if !self.state.flags.double()||!self.state.low_hp_song[j]{self.sfx.stop_se(firered_data::sfx::SE_LOW_HEALTH);}
        }
    }
}
