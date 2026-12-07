//! Original ordinary/Safari Special scripts over Game's actual tasks, OBJ and PLTT.
//! Case0..4 callbacks from battle_anim_special.c; tutorial/trainer/ghost keep
//! their separately admitted owners. Script EOF and controller ACK differ.
use super::{ball::{self,Services},sprites::Slot,Host,TaskFunction,SpriteFunction,Controller};
use firered_data::{sprite_anims::AnimCmd,move_anim_gfx::AffineOp};
use crate::{fade::FadeColor,field_tasks::Function};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Callback {Init,Arc,Delay,Shrink,Fall,Bounce,InitShake,Shake,DelayBreak,
    InitClick,Click,FinishClick,SignalEnd,BeginBreak,RunBreak,Star}
#[derive(Debug)]
pub struct Capture {
    pub item:u16,pub case:u8,pub target:u8,pub wild_invisible:bool,pub subpx:u16,
    pub active:bool,pub controller_pending:bool,pub acknowledged:bool,
    pub sprite:Option<u8>,pub loaded:bool,pub visual_tasks:u8,
    label:String,pc:usize,wait:Option<i16>,sound_wait:u8,
}
impl Capture {
    pub fn new(item:u16,case:u8)->Self {
        assert!((1..=12).contains(&item)&&case<=4);
        Self{item,case,target:1,wild_invisible:false,subpx:0,active:true,
            controller_pending:true,acknowledged:false,sprite:None,loaded:false,visual_tasks:0,
            label:"Special_BallThrow".into(),pc:0,wait:None,sound_wait:0}
    }
    pub fn projection(&self)->serde_json::Value {serde_json::json!({
        "item":self.item,"case":self.case,"active":self.active,"controller_pending":self.controller_pending,
        "acknowledged":self.acknowledged,"sprite":self.sprite,"loaded":self.loaded,
        "visual_tasks":self.visual_tasks,"label":self.label,"pc":self.pc,"wait":self.wait,"subpx":self.subpx})}
}
fn start_image(s:&mut Slot,n:u8) {
    s.start_image(match n {
        0=>vec![AnimCmd::frame(0,1),AnimCmd::End],
        1=>vec![AnimCmd::frame(4,5),AnimCmd::frame(8,5),AnimCmd::End],
        2=>vec![AnimCmd::frame(4,5),AnimCmd::frame(0,5),AnimCmd::End],_=>unreachable!(),
    });
}
fn start_affine(s:&mut Slot,n:u8,change:bool) {
    use AffineOp::{Frame,Jump,End};
    let ops=match n {
        0=>vec![Frame{x:0,y:0,rot:0,dur:1},Jump{target:0}],
        1|2=>vec![Frame{x:0,y:0,rot:if n==1{-3}else{3},dur:1},Jump{target:0}],
        3=>vec![Frame{x:256,y:256,rot:0,dur:0},End],_=>unreachable!(),
    };
    if change {s.affine.as_mut().expect("ball affine").native_change(ops,n as usize);}
    else {s.start_affine(ops,n as usize);}
}
fn pause_affine(s:&mut Slot,v:bool) {s.affine.as_mut().expect("capture affine").paused=v;}
fn cos(angle:i16,amp:i16)->i16 {firered_data::trig::sin_scaled((angle as u8).wrapping_add(64),i32::from(amp))as i16}
pub(super) fn init_arc(s:&mut Slot) {
    s.data[1]=s.x;s.data[3]=s.y;
    ball::init_linear(s);s.data[6]=(0x8000/i32::from(s.data[0]))as i16;s.data[7]=0;
}
pub(super) fn arc(s:&mut Slot)->bool {
    if ball::linear(s){return true;}
    s.data[7]=s.data[7].wrapping_add(s.data[6]);
    s.y2=s.y2.wrapping_add(firered_data::trig::sin_scaled((s.data[7]>>8)as u8,i32::from(s.data[5]))as i16);false
}
impl Host<'_> {
    pub fn start_capture(&mut self,item:u16,case:u8) {
        assert!(self.state.capture.as_ref().is_none_or(|c|!c.active));
        self.state.capture=Some(Capture::new(item,case));self.state.target=1;
        if self.state.flags.safari() {self.state.capture.as_mut().unwrap().label="Special_BallThrowWithTrainer".into();}
        self.state.doing_animation=true;
        self.begin_nonmove_animation_resources();
        self.state.exec_mask|=1;self.state.completed_mask&=!1;
        self.state.controllers[0]=Controller::MoveAnimation;
        self.create_task(TaskFunction::CaptureScript,10);
    }
    /// CompleteOnSpecialAnimDone samples the PRECEDING CB2. Neither task EOF
    /// nor the ball/target's destruction is fabricated by this controller.
    pub fn capture_controller(&mut self) {
        let Some(c)=self.state.capture.as_mut()else{return;};
        if c.controller_pending&&(!self.state.doing_animation||!c.active) {
            c.controller_pending=false;c.acknowledged=true;
            self.state.exec_mask&=!1;self.state.completed_mask|=1;
            self.state.controllers[0]=Controller::RunCommand;
        }
    }
    pub fn capture_script(&mut self,task:u8) {
        let Some(mut c)=self.state.capture.take()else{panic!("capture task lost script owner");};
        if let Some(n)=c.wait {
            if n<=0 {c.wait=None;}else{c.wait=Some(n-1);}
            self.state.capture=Some(c);return;
        }
        let db=firered_data::move_anims::MoveAnimsDb::shared();
        loop {
            let stream=db.label(&c.label).expect("original capture label");
            if c.pc==stream.len(){c.label=db.next_label(&c.label).expect("capture fallthrough").into();c.pc=0;continue;}
            let cmd=&stream[c.pc];
            match cmd.op() {
                "createvisualtask"=>{
                    let name=cmd.args()[0].sym().unwrap();let ball=self.ball_id(c.item);
                    match name {
                        // Original immediate visual tasks destroy their own
                        // task before command's count increment: net zero.
                        "AnimTask_LoadBallGfx"|"AnimTask_FreeBallGfx"|"AnimTask_IsBallBlockedByTrainerOrDodged"=>{
                            let function=match name {"AnimTask_LoadBallGfx"=>TaskFunction::CaptureLoad,
                                "AnimTask_FreeBallGfx"=>TaskFunction::CaptureFree,_=>TaskFunction::CaptureCheck};
                            let immediate=self.create_task(function,cmd.arg(1)as u8);
                            self.capture_immediate(immediate,function,c.item);
                            if function==TaskFunction::CaptureLoad{c.loaded=true;}
                            if function==TaskFunction::CaptureFree{c.loaded=false;}
                        },
                        "AnimTask_ThrowBall"|"AnimTask_ThrowBallSpecial"=>{
                            let special=name=="AnimTask_ThrowBallSpecial";
                            let (x,y,subpriority)=if special {
                                let (x,y)=if self.state.flags.0&0x200!=0{(28,11)}else{(23,if self.state.player_gender==1{13}else{11})};
                                (x|32,y|80,[30,40,20,50][self.position(1)as usize]+1)
                            }else{(32,80,29)};
                            let id=self.create_ball_sprite(ball,x,y,subpriority);
                            let x=self.coord(c.target,ball::Coord::X)as u8;
                            let y=self.coord(c.target,ball::Coord::Y)as u8;
                            let s=self.sprites.slot_mut(id);s.data[0]=34;s.data[1]=i16::from(x);s.data[2]=i16::from(y)-16;
                            s.callback=if special{SpriteFunction::Dummy}else{SpriteFunction::Capture(Callback::Init)};
                            if special {
                                let player=self.state.mon_sprites[0];self.sprites.slot_mut(player).callback=SpriteFunction::CapturePlayerInit;
                            }else{c.wild_invisible=self.sprites.slot(self.state.mon_sprites[c.target as usize]).invisible;}
                            c.sprite=Some(id);c.visual_tasks=c.visual_tasks.wrapping_add(1);
                            let wait=self.create_task(if special{TaskFunction::CaptureSpecialRelease}else{TaskFunction::CaptureWait},cmd.arg(1)as u8);
                            self.tasks.pool.slots[wait as usize].data[0]=i16::from(id);
                        },_=>panic!("unadmitted capture visual task {name}"),
                    }
                    c.pc+=1;
                },
                "delay"=>{c.wait=Some(if cmd.arg(0)==0{-1}else{cmd.arg(0)as i16});c.pc+=1;break;},
                "playsewithpan"=>{self.sfx.play_panned(cmd.arg(0)as u16,cmd.arg(1)as i8);c.pc+=1;},
                "jumpreteq"=>{
                    // IsBallBlocked returns0 for the admitted ordinary cases.
                    if cmd.arg(0)==0 {c.label=cmd.args()[1].sym().unwrap().into();c.pc=0;}else{c.pc+=1;}
                },
                "waitforvisualfinish"=>{if c.visual_tasks!=0 {break;}c.pc+=1;},
                "end"=>{
                    if c.visual_tasks!=0 {c.sound_wait=0;break;}
                    if self.sfx.native_se_playing() {c.sound_wait=c.sound_wait.saturating_add(1);if c.sound_wait<=90{break;}
                        self.sfx.request(crate::sfx::SfxRequest::stop_se_players());}
                    c.sound_wait=0;self.end_animation_resources();c.active=false;self.tasks.pool.destroy(task);break;
                },_=>panic!("unadmitted ordinary capture opcode {}",cmd.op()),
            }
        }
        self.state.capture=Some(c);
    }
    pub fn capture_wait(&mut self,task:u8) {
        let id=self.tasks.pool.slots[task as usize].data[0]as u8;
        if self.sprites.slot(id).data[0]as u16==0xffff {
            let c=self.state.capture.as_mut().expect("ball visual owner");
            c.visual_tasks=c.visual_tasks.wrapping_sub(1);self.tasks.pool.destroy(task);
        }
    }
    pub fn capture_special_release(&mut self,task:u8) {
        let player=self.state.mon_sprites[0];
        if self.sprites.slot(player).image.cmd_index()==1 {
            self.sfx.play_panned(firered_data::sfx::SE_BALL_THROW,0);
            let ball=self.tasks.pool.slots[task as usize].data[0]as u8;
            self.sprites.slot_mut(ball).callback=SpriteFunction::Capture(Callback::Init);
            self.create_task(TaskFunction::CaptureResetPlayer,10);
            self.set_task_function(task,TaskFunction::CaptureWait);
        }
    }
    pub fn capture_reset_player(&mut self,task:u8) {
        let player=self.state.mon_sprites[0];
        if self.sprites.slot(player).image.ended() {
            self.start_image_anim(player,0);self.tasks.pool.destroy(task);
        }
    }
    pub fn capture_player_sprite(&mut self,id:u8) {
        if self.sprites.slot(id).callback==SpriteFunction::CapturePlayerInit {
            self.start_image_anim(id,1);self.sprites.slot_mut(id).callback=SpriteFunction::CapturePlayerUpdate;
        }else{
            let s=self.sprites.slot_mut(id);
            if s.image.native_delay()==0 {s.center_x=[-32,-16,-16,-32,-32,0,0,0][s.image.cmd_index()as usize];}
            if s.image.ended(){s.callback=SpriteFunction::Dummy;}
        }
    }
    pub fn capture_immediate(&mut self,task:u8,function:TaskFunction,item:u16) {
        let ball=self.ball_id(item);
        match function {
            TaskFunction::CaptureLoad=>self.load_ball_gfx(ball),
            TaskFunction::CaptureFree=>self.free_ball_gfx(ball),
            TaskFunction::CaptureCheck=>{}, // original return0 in admitted case0..4
            _=>unreachable!(),
        }
        self.tasks.pool.destroy(task);
    }
    pub(super) fn capture_health_priorities(&mut self,priority:u8) {
        for id in self.state.healthbox_sprites {if id<64{self.sprites.slot_mut(id).priority=priority;}}
        for s in &mut self.sprites.slots[..] {if matches!(s.callback,SpriteFunction::HealthbarFollow|SpriteFunction::HealthboxOtherFollow){
            s.priority=priority;
        }}
    }
    fn capture_open(&mut self,s:&Slot,c:&Capture,unfade:bool) {
        let ball=self.ball_id(c.item);self.animate_ball_open_particles(s.x as u8,s.y.wrapping_sub(5)as u8,1,28,ball);
        self.launch_ball_fade(unfade,c.target,14,ball);
    }
    fn capture_stars(&mut self,s:&mut Slot) {
        let sub=if s.subpriority==0{s.subpriority=1;0}else{s.subpriority-1};
        self.load_particle_gfx(4); // original BALL_MASTER
        for (dx,dy,amp) in [(10,2,-3),(15,0,-4),(-10,2,-4)] {
            let id=self.create_particle_sprite(4,s.x as u8,s.y as u8,sub);
            if id==64{continue;}
            self.start_particle_image(id,1); // sBallParticleAnimNums[BALL_MASTER]
            let p=self.sprites.slot_mut(id);p.data[0]=24;p.data[2]=s.x.wrapping_add(dx);p.data[4]=s.y.wrapping_add(dy);p.data[5]=amp;
            init_arc(p);p.callback=SpriteFunction::Capture(Callback::Star);
        }
    }
    pub fn capture_sprite(&mut self,id:u8,callback:Callback) {
        use Callback::*;
        // Keep the slot allocated in the real pool while callback leaves create
        // particles/tasks. Only local arithmetic is staged; publish it back to
        // this exact slot before AnimateSprite reads its image/affine owners.
        let mut s=self.sprites.slot(id).clone();
        if callback==Star {
            s.invisible=!s.invisible;
            if arc(&mut s){self.sprites.destroy(id);}else{*self.sprites.slot_mut(id)=s;}
            return;
        }
        let mut c=self.state.capture.take().expect("capture sprite state");
        let target=self.state.mon_sprites[c.target as usize];
        let mut next=None;
        match callback {
            Init=>{let x=s.data[1];let y=s.data[2];s.data[2]=x;s.data[4]=y;s.data[5]=-40;init_arc(&mut s);next=Some(Arc);},
            Arc=>{if arc(&mut s){start_image(&mut s,1);s.x=s.x.wrapping_add(s.x2);s.y=s.y.wrapping_add(s.y2);s.x2=0;s.y2=0;s.data=[0;8];next=Some(Delay);self.capture_open(&s,&c,false);}},
            Delay=>{s.data[5]=s.data[5].wrapping_add(1);if s.data[5]==10{
                s.data[5]=i16::from(self.tasks.pool.create(Function::Dummy,50));next=Some(Shrink);self.sprites.slot_mut(target).data[1]=0;
            }},
            Shrink=>{
                let task=s.data[5]as usize;let data=&mut self.tasks.pool.slots[task].data;
                data[1]=data[1].wrapping_add(1);if data[1]==11{self.sfx.play(firered_data::sfx::SE_BALL_TRADE);}
                match data[0] {
                    0=>{let mon=self.sprites.slot_mut(target);mon.invisible=false;mon.semi_transparent=false;pause_affine(mon,true);mon.set_affine_double(true);
                        data[10]=256;let distance=mon.y.wrapping_add(mon.y2).wrapping_sub(s.y.wrapping_add(s.y2));
                        data[2]=(i32::from(distance)*256/28)as i16;data[0]=1;},
                    1=>{data[10]=data[10].wrapping_add(32);let mon=self.sprites.slot_mut(target);let matrix=mon.matrix.expect("target matrix");
                        self.sprites.matrices[matrix as usize]=[data[10],0,0,data[10]];
                        data[3]=data[3].wrapping_add(data[2]);self.sprites.slot_mut(target).y2=(-i32::from(data[3])>>8)as i16;
                        if data[10]>=0x480{data[0]=2;}
                    },
                    2=>{let mon=self.sprites.slot_mut(target);let matrix=mon.matrix.unwrap();self.sprites.matrices[matrix as usize]=[256,0,0,256];
                        let mon=self.sprites.slot_mut(target);mon.set_affine_double(false);mon.semi_transparent=false;pause_affine(mon,false);mon.invisible=true;data[0]=3;},
                    _=>{if data[1]>10{self.tasks.pool.destroy(task as u8);start_image(&mut s,2);s.data[5]=0;next=Some(Fall);}},
                }
            },
            Fall=>{if s.image.ended(){s.data[3]=0;s.data[4]=40;s.data[5]=0;s.y=s.y.wrapping_add(cos(0,40));s.y2=-cos(0,s.data[4]);next=Some(Bounce);}},
            Bounce=>{
                let mut last=false;
                match s.data[3]&255 {
                    0=>{s.y2=-cos(s.data[5],s.data[4]);s.data[5]=s.data[5].wrapping_add((s.data[3]>>8)+4);
                        if s.data[5]>=64{s.data[4]-=10;s.data[3]=s.data[3].wrapping_add(257);let count=s.data[3]>>8;last=count==4;
                            self.sfx.play(match count{1=>firered_data::sfx::SE_BALL_BOUNCE_1,2=>firered_data::sfx::id_of("SE_BALL_BOUNCE_2").unwrap(),3=>firered_data::sfx::id_of("SE_BALL_BOUNCE_3").unwrap(),_=>firered_data::sfx::SE_BALL_BOUNCE_4});}},
                    1=>{s.y2=-cos(s.data[5],s.data[4]);s.data[5]=s.data[5].wrapping_sub((s.data[3]>>8)+4);if s.data[5]<=0{s.data[5]=0;s.data[3]&=-256;}},_=>{},
                }
                if last{s.data[3]=0;s.y=s.y.wrapping_add(cos(64,40));s.y2=0;s.data[5]=0;
                    if c.case==0{next=Some(DelayBreak);}else{next=Some(InitShake);s.data[4]=1;}}
            },
            InitShake=>{s.data[3]+=1;if s.data[3]==31{s.data[3]=0;pause_affine(&mut s,true);start_affine(&mut s,1,false);c.subpx=0;next=Some(Shake);self.sfx.play(firered_data::sfx::id_of("SE_BALL").unwrap());}},
            Shake=>{
                let state=s.data[3]&255;
                match state {
                    0|2|4=>self.capture_shake_move(&mut s,&mut c,state),
                    1=>{s.data[5]=s.data[5].wrapping_add(1);if s.data[5]==1{s.data[5]=0;s.data[4]=-s.data[4];s.data[3]+=1;pause_affine(&mut s,false);let n=if s.data[4]<0{2}else{1};start_affine(&mut s,n,true);}else{pause_affine(&mut s,true);}},
                    3=>{let before=s.data[5];s.data[5]=s.data[5].wrapping_add(1);if before<0{pause_affine(&mut s,true);}else{
                        s.data[5]=0;s.data[4]=-s.data[4];s.data[3]+=1;pause_affine(&mut s,false);let n=if s.data[4]<0{2}else{1};start_affine(&mut s,n,true);
                        self.capture_shake_move(&mut s,&mut c,4);
                    }},
                    5=>{s.data[3]=s.data[3].wrapping_add(256);let count=(s.data[3]>>8)as i8;pause_affine(&mut s,true);
                        if count==c.case as i8{next=Some(DelayBreak);}else if c.case==4&&count==3{next=Some(InitClick);}else{s.data[3]+=1;}},
                    _=>{s.data[5]=s.data[5].wrapping_add(1);if s.data[5]==31{s.data[5]=0;s.data[3]&=-256;start_affine(&mut s,3,false);let n=if s.data[4]<0{2}else{1};start_affine(&mut s,n,false);self.sfx.play(firered_data::sfx::id_of("SE_BALL").unwrap());}},
                }
            },
            DelayBreak=>{s.data[5]+=1;if s.data[5]==31{s.data[5]=0;next=Some(BeginBreak);}},
            InitClick=>{s.image_paused=true;s.data[3]=0;s.data[4]=0;s.data[5]=0;next=Some(Click);},
            Click=>{s.data[4]+=1;match s.data[4] {
                40=>{self.sfx.play(firered_data::sfx::id_of("SE_BALL_CLICK").unwrap());self.palettes.blend(256+usize::from(s.palette)*16,16,6,0);self.capture_stars(&mut s);},
                60=>{self.palettes.begin_normal(0x10000<<s.palette,2,6,0,FadeColor::Black);},
                95=>{self.state.doing_animation=false;self.capture_health_priorities(1);self.sfx.stop_all();self.sfx.play(firered_data::sfx::id_of("MUS_CAUGHT_INTRO").unwrap());},
                315=>{self.sprites.free_matrix(target);self.sprites.destroy(target);s.data[0]=0;next=Some(FinishClick);},_=>{},
            }},
            FinishClick=>{match s.data[0] {
                0=>{s.data[1]=0;s.data[2]=0;s.semi_transparent=true;self.state.backgrounds.bldcnt=0x3f40;self.state.backgrounds.bldalpha=16;
                    self.palettes.begin_normal(1<<(s.palette+16),0,0,16,FadeColor::White);s.data[0]+=1;},
                1=>{let old=s.data[1];s.data[1]+=1;if old>0{s.data[1]=0;s.data[2]+=1;self.state.backgrounds.bldalpha=((s.data[2]as u16)<<8)|(16-s.data[2])as u16;if s.data[2]==16{s.data[0]+=1;}}},
                2=>{s.invisible=true;s.data[0]+=1;},
                _=>{if !self.palettes.active(){self.state.backgrounds.bldcnt=0;self.state.backgrounds.bldalpha=0;s.data[0]=0;next=Some(SignalEnd);}},
            }},
            SignalEnd=>{if s.data[0]==0{s.data[0]=-1;}else{self.sprites.free_matrix(id);self.sprites.destroy(id);self.state.capture=Some(c);return;}},
            BeginBreak=>{start_image(&mut s,1);start_affine(&mut s,0,false);next=Some(RunBreak);self.capture_open(&s,&c,true);
                self.sprites.slot_mut(target).invisible=false;self.start_affine(target,ball::Affine::MonEmerge);self.sprites.animate_one(target);self.sprites.slot_mut(target).data[1]=0x1000;
            },
            RunBreak=>{if s.image.ended(){s.invisible=true;}
                let ended=self.sprites.slot(target).affine.as_ref().unwrap().ended;
                if ended{self.start_affine(target,ball::Affine::MonNormal);}else{let mon=self.sprites.slot_mut(target);mon.data[1]=mon.data[1].wrapping_sub(288);mon.y2=mon.data[1]>>8;}
                if s.image.ended()&&ended {let mon=self.sprites.slot_mut(target);mon.y2=0;mon.invisible=c.wild_invisible;s.data[0]=0;next=Some(SignalEnd);self.state.doing_animation=false;self.capture_health_priorities(1);}
            },Star=>unreachable!(),
        }
        if let Some(next)=next{s.callback=SpriteFunction::Capture(next);}
        *self.sprites.slot_mut(id)=s;self.state.capture=Some(c);
    }
    fn capture_shake_move(&mut self,s:&mut Slot,c:&mut Capture,state:i16) {
        if c.subpx>255{s.x2=s.x2.wrapping_add(s.data[4]);c.subpx&=255;}else{c.subpx=c.subpx.wrapping_add(0xb0);}
        s.data[5]=s.data[5].wrapping_add(1);pause_affine(s,false);
        let(offset,limit)=match state{0=>(7,14),2=>(12,24),4=>(4,8),_=>unreachable!()};
        if s.data[5].wrapping_add(offset)as u16>limit {c.subpx=0;s.data[3]+=1;s.data[5]=0;if state==4{s.data[4]=-s.data[4];}}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use firered_data::{Pokedex,Mon};
    use crate::{field_tasks::FieldTasks,sfx::SfxBus};

    #[test]
    fn all_stock_balls_and_five_results_run_shared_sprite_task_palette_owners_to_real_cleanup() {
        let dex=Pokedex::shared();let growth=dex.growth();
        let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"MAGIKARP",20,&["SPLASH"]);
        for item in 1..=12 {for case in 0..=4 {
            let mut opening=Opening::new(NativeFlags(0),[0,1,2,3],[0;4],0);
            let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut host=Host{state:&mut opening.state,sprites:&mut opening.sprites,palettes:&mut opening.palettes,
                tasks:&mut tasks,sfx:&mut sfx,mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            host.load_mon_picture(1);let target=host.create_mon_sprite(1,0,176,40);host.state.mon_sprites[1]=target;
            host.sprites.slot_mut(target).start_image(vec![AnimCmd::frame(0,1),AnimCmd::End]);
            host.sprites.animate_one(target);
            host.sprites.slot_mut(target).priority=0;host.sprites.slot_mut(target).subpriority=7;
            host.state.backgrounds.window_registers=[1,2,3,4];host.sfx.set_bgm_volume(64);
            host.start_capture(item,case);
            assert_eq!((host.sprites.slot(target).priority,host.sprites.slot(target).subpriority),(2,40));
            assert_eq!(host.state.backgrounds.window_registers,[0;4]);
            let mut saw_early_release=false;let mut saw_ack_before_eof=false;let mut saw_target_destroy=false;let mut done=false;
            for _ in 0..1600 {
                host.sfx.begin_frame();host.capture_controller();
                let c=host.state.capture.as_ref().unwrap();
                if c.acknowledged&&c.active{saw_ack_before_eof=true;if case==4&&host.sprites.slot(target).in_use{assert!(host.sprites.slot(target).invisible);}}
                host.cb2_sprites_and_oam();host.palette_tail();
                let mut id=host.tasks.pool.first_active();
                while id<16 {
                    let index=id as usize;
                    if host.tasks.pool.slots[index].active {match host.tasks.pool.slots[index].function {
                        Function::Battle(f)=>host.task_callback(id,f),Function::Dummy=>{},_=>panic!("foreign task"),
                    }}id=host.tasks.pool.slots[index].next;
                }
                let c=host.state.capture.as_ref().unwrap();
                if !host.state.doing_animation&&c.controller_pending {
                    saw_early_release=true;assert!(c.active,"callback clears doing before Special VM EOF");
                    if case==4 {assert!(host.sprites.slot(target).in_use,"95 releases controller before315 target cleanup");}
                }
                saw_target_destroy|=!host.sprites.slot(target).in_use;
                host.sprites.vblank();host.palettes.vblank_transfer();host.sfx.finish_frame();
                if !c.active&&c.acknowledged
                    &&!host.sprites.slot(c.sprite.unwrap()).in_use
                    &&!host.tasks.pool.slots.iter().any(|t|t.active) {done=true;break;}
            }
            assert!(done&&saw_early_release&&saw_ack_before_eof,"item{item} case{case}: {:?}",host.state.capture);
            let c=host.state.capture.as_ref().unwrap();assert!(!c.loaded);assert_eq!(c.visual_tasks,0);assert_eq!(host.state.exec_mask,0);let ball_sprite=c.sprite.unwrap();
            assert!(!host.tasks.pool.slots.iter().any(|t|t.active),"all native callback tasks finished");
            assert_eq!(host.sfx.bgm_volume(),256,"original Cmd_end restores BGM after actual child/resource EOF");
            let ball=host.ball_id(item);assert!(host.sheet(55000+u16::from(ball)).is_none(),"actual sheet released");
            assert!(!host.sprites.slot(ball_sprite).in_use,"ball destroyed independently of ACK");
            assert_eq!(saw_target_destroy,case==4);
            if case!=4 {assert!(!host.sprites.slot(target).invisible);assert_eq!(host.sprites.slot(target).y2,0);}
        }}
    }

    #[test]
    fn paused_target_matrix_survives_animate_sprite_and_change_affine_keeps_accumulated_rotation() {
        use crate::move_anim::AffineAnim;
        let mut s=Slot::new(16,16,0,0,0);s.affine=Some(AffineAnim::new(vec![AffineOp::Frame{x:0,y:0,rot:0,dur:1},AffineOp::Jump{target:0}]));
        let mut pool=super::super::sprites::Pool::default();s.matrix=Some(pool.alloc_matrix());let id=pool.create(s);pool.animate_one(id);
        let m=pool.slot(id).matrix.unwrap()as usize;pause_affine(pool.slot_mut(id),true);pool.matrices[m]=[1024,0,0,1024];pool.animate_one(id);
        assert_eq!(pool.matrices[m],[1024,0,0,1024],"paused native affine must not overwrite SetSpriteRotScale's actual matrix");
        start_affine(pool.slot_mut(id),1,false);pause_affine(pool.slot_mut(id),false);pool.animate_one(id);
        assert_eq!(pool.slot(id).affine.as_ref().unwrap().rotation,-768);
        start_affine(pool.slot_mut(id),2,true);pool.animate_one(id);
        assert_eq!(pool.slot(id).affine.as_ref().unwrap().rotation,0,"Change preserves -3 before applying +3");
    }
}

#[cfg(test)]
mod original_callback_tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use firered_data::{Pokedex,Mon};
    use crate::{field_tasks::FieldTasks,sfx::SfxBus,fade::PaletteFade};
    #[test]
    fn bounce_shake_and_success_cleanup_match_2901_literal_original_c_callback_rows() {
        let rows=include_str!("../../../../assets/recreation-battle-pp/capture-movie-native/expected.jsonl")
            .lines().map(|l|serde_json::from_str::<serde_json::Value>(l).unwrap()).collect::<Vec<_>>();
        let dex=Pokedex::shared();let growth=dex.growth();let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"MAGIKARP",20,&["SPLASH"]);
        let mut checked=0;
        for scenario in 0..2 {for case in 0..5 {
            let mut opening=Opening::new(NativeFlags(0),[0,1,2,3],[0;4],0);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut host=Host{state:&mut opening.state,sprites:&mut opening.sprites,palettes:&mut opening.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            host.load_mon_picture(1);let target=host.create_mon_sprite(1,0,176,40);host.state.mon_sprites[1]=target;
            host.load_ball_gfx(4);let id=host.create_ball_sprite(4,176,24,29);
            for _ in 0..4 {host.sprites.animate_one(id);}
            assert!(host.sprites.slot(id).image.ended());host.sprites.slot_mut(id).palette=5;host.sprites.slot_mut(id).callback=SpriteFunction::Capture(Callback::Fall);
            host.state.doing_animation=true;host.state.capture=Some(Capture::new(1,case));
            for row in rows.iter().filter(|r|r["case"]==case&&r["scenario"]==scenario) {
                let label=format!("case{case} scenario{scenario} frame{}",row["frame"]);
                // Explicit external PLTT-active command-boundary input. This
                // oracle covers these callbacks, not palette fade timing.
                host.palettes.hardware=None;host.palettes.fade=if row["palette_active_input"]==1 {
                    Some(PaletteFade::begin_native_unstepped(0,0,16,FadeColor::Black,false))
                }else{None};
                let s=host.sprites.slot(id);
                assert_eq!(u8::from(s.in_use),row["ball_alive"],"{label}");
                assert_eq!(u8::from(host.sprites.slot(target).in_use),row["target_alive"],"{label}");
                assert_eq!(u8::from(host.state.doing_animation),row["doing"],"{label}");
                assert_eq!(host.state.capture.as_ref().unwrap().subpx,row["subpx"],"{label}");
                assert_eq!(serde_json::json!([host.state.backgrounds.bldcnt,host.state.backgrounds.bldalpha]),row["regs"],"{label}");
                if s.in_use {
                    let SpriteFunction::Capture(cb)=s.callback else{panic!("{label}");};
                    assert_eq!(format!("{cb:?}"),row["callback"],"{label}");assert_eq!(serde_json::json!(s.data),row["data"],"{label}");
                    assert_eq!(serde_json::json!([s.x,s.y,s.x2,s.y2]),row["xy"],"{label}");
                    assert_eq!(u8::from(s.image_paused),row["image_paused"],"{label}");assert_eq!(u8::from(s.affine.as_ref().unwrap().paused),row["affine_paused"],"{label}");
                    if cb!=Callback::BeginBreak {host.capture_sprite(id,cb);host.sprites.animate_one(id);}
                }
                checked+=1;
            }
        }}assert_eq!(checked,2901);
    }
}

#[cfg(test)]
mod safari_tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use firered_data::{Pokedex,Mon};
    use crate::{field_tasks::FieldTasks,sfx::SfxBus};
    #[test]
    fn safari_red_and_leaf_throw_release_and_reset_match_172_literal_original_image_task_rows() {
        let rows=include_str!("../../../../assets/recreation-battle-pp/capture-special-native/expected.jsonl")
            .lines().map(|l|serde_json::from_str::<serde_json::Value>(l).unwrap()).collect::<Vec<_>>();
        let dex=Pokedex::shared();let growth=dex.growth();let mon=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"RATTATA",7,&["TACKLE"]);
        let mut checked=0;
        for gender in 0..2 {
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],gender);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&mon],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.seed_post_greeting_single();let player=h.state.mon_sprites[0];
            for _ in 0..2 {h.sprites.animate_one(player);}h.sprites.build_oam_buffer();h.sprites.vblank();
            h.start_capture(5,4);
            let script=h.tasks.pool.slots.iter().position(|t|t.active&&t.function==Function::Battle(TaskFunction::CaptureScript)).unwrap()as u8;
            h.capture_script(script);h.capture_script(script);h.capture_script(script);
            let ball=h.state.capture.as_ref().unwrap().sprite.expect("original Special admission");
            let wait=h.tasks.pool.slots.iter().position(|t|t.active&&t.function==Function::Battle(TaskFunction::CaptureSpecialRelease)).unwrap();
            for row in rows.iter().filter(|r|r["gender"]==gender) {
                let label=format!("gender{gender} original frame{}",row["frame"]);let p=h.sprites.slot(player);let b=h.sprites.slot(ball);
                let callback=match p.callback {SpriteFunction::CapturePlayerInit=>"Init",SpriteFunction::CapturePlayerUpdate=>"Update",SpriteFunction::Dummy=>"Idle",_=>panic!("{label}")};
                assert_eq!(callback,row["player"]["callback"],"{label}");
                assert_eq!(p.image.cmd_index(),row["player"]["cmd"],"{label}");assert_eq!(p.image.native_delay(),row["player"]["delay"],"{label}");
                assert_eq!(u8::from(p.image.native_beginning()),row["player"]["beginning"],"{label}");assert_eq!(u8::from(p.image.ended()),row["player"]["ended"],"{label}");
                assert_eq!(p.center_x,row["player"]["corner"],"{label}");
                let shown=row["player"]["image"].as_u64().unwrap()as usize;let at=usize::from(p.tile_num)*32;
                assert_eq!(&h.sprites.obj_vram[at..at+2048],p.frames[shown].as_slice(),"real VBlank trainer image copy {label}");
                assert_eq!(b.x,row["ball"]["x"],"{label}");assert_eq!(b.y,row["ball"]["y"],"{label}");assert_eq!(b.subpriority,row["ball"]["subpriority"],"{label}");
                assert_eq!(serde_json::json!(b.data),row["ball"]["data"],"{label}");
                assert_eq!(u8::from(h.tasks.pool.slots[wait].function==Function::Battle(TaskFunction::CaptureSpecialRelease)),row["release_wait"],"{label}");
                let reset=h.tasks.pool.slots.iter().filter(|t|t.function==Function::Battle(TaskFunction::CaptureResetPlayer)).collect::<Vec<_>>();
                assert_eq!(reset.len(),row["resets"],"{label}");assert_eq!(u8::from(reset.iter().any(|t|t.active)),row["reset_active"],"{label}");
                assert_eq!(h.sfx.recent().iter().filter(|e|e.name=="SE_BALL_THROW").count(),row["throws"],"{label}");
                checked+=1;if row["frame"]==85 {continue;}
                h.sprite_callback(player);h.sprites.animate_one(player);
                // Exactly the original entry/reset witness boundary: the
                // projectile's motion is covered separately, not dispatched.
                let mut id=h.tasks.pool.first_active();while id<16 {
                    let i=id as usize;if h.tasks.pool.slots[i].active {match h.tasks.pool.slots[i].function {
                        Function::Battle(f)=>h.task_callback(id,f),Function::Dummy=>{},_=>unreachable!(),
                    }}id=h.tasks.pool.slots[i].next;
                }
                h.sprites.build_oam_buffer();h.sprites.vblank();
            }
        }assert_eq!(checked,172);
    }

    #[test]
    fn safari_both_genders_and_all_five_results_finish_actual_shared_movie_resources() {
        let dex=Pokedex::shared();let growth=dex.growth();let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"RATTATA",7,&["TACKLE"]);
        for gender in 0..2 {for case in 0..5 {
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],gender);o.state.safari_balls=29;
            let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.seed_post_greeting_single();let trainer=h.state.mon_sprites[0];let target=h.state.mon_sprites[1];h.start_capture(5,case);
            let mut released=false;let mut done=false;
            for _ in 0..1600 {
                h.sfx.begin_frame();h.capture_controller();h.cb2_sprites_and_oam();h.palette_tail();
                let mut id=h.tasks.pool.first_active();while id<16 {let i=id as usize;if h.tasks.pool.slots[i].active{match h.tasks.pool.slots[i].function {
                    Function::Battle(f)=>h.task_callback(id,f),Function::Dummy=>{},_=>unreachable!(),
                }}id=h.tasks.pool.slots[i].next;}
                let c=h.state.capture.as_ref().unwrap();released|=c.acknowledged&&c.active;
                h.sprites.vblank();h.palettes.vblank_transfer();h.sfx.finish_frame();
                if !c.active&&c.acknowledged&&!h.sprites.slot(c.sprite.unwrap()).in_use&&!h.tasks.pool.slots.iter().any(|t|t.active){done=true;break;}
            }
            assert!(done&&released,"gender{gender} case{case}");
            assert_eq!(h.state.capture.as_ref().unwrap().label,"Special_BallThrowWithTrainer");assert_eq!(h.state.safari_balls,29,"movie cannot consume an extra ball");
            let p=h.sprites.slot(trainer);assert!(p.in_use);assert_eq!(p.callback,SpriteFunction::Dummy);assert_eq!(p.center_x,-32);assert_eq!(p.image.image(&p.image_program),Some(0));
            assert_eq!(!h.sprites.slot(target).in_use,case==4);assert!(!h.state.capture.as_ref().unwrap().loaded);
            assert_eq!(h.sfx.recent().iter().filter(|e|e.name=="SE_BALL_THROW").count(),1);
        }}
    }
}
