//! General scripts on actual shared task/Sprite/OBJ/BG/palette owners.
//! Script operands and affine tables come from the imported original streams.
use super::{Host,TaskFunction,SpriteFunction,sprites::Slot};
use firered_data::{move_anims::MoveAnimsDb,move_anim_gfx::MoveAnimGfx,sprite_anims::AnimCmd};
const ANGER:u16=10087;
#[derive(Debug)]
pub struct Reaction {
    pub active:bool,pub visual:u8,pub chooser:u8,
    pub sound:u8,pub monbg_task:Option<u8>,pub projectile:Option<u8>,pub(super) loaded_tags:Vec<u16>,
    pub(crate) label:String,pc:usize,wait:Option<i16>,sound_wait:u8,pub(super) loaded:bool,pub(super) background_fade:u8,
    pub(super) transform:Option<crate::move_anim::MonMosaicChange>,
    stack:Vec<(String,usize)>,
}
impl Reaction {
    pub fn projection(&self)->serde_json::Value {serde_json::json!({"active":self.active,"visual":self.visual,
        "sound":self.sound,"monbg":self.monbg_task,"projectile":self.projectile,"chooser":self.chooser,"label":self.label,"pc":self.pc,"wait":self.wait,"loaded":self.loaded,"background_fade":self.background_fade,"transform":self.transform.map(|t|t.observation())})}
}
impl Host<'_> {
    pub fn start_safari_reaction(&mut self,chooser:u8) {self.start_safari_general("General_SafariReaction",chooser);}
    pub fn start_safari_general(&mut self,label:&str,chooser:u8) {
        self.start_general(label,if label=="General_SafariReaction"{1}else{0},chooser);
    }
    pub(super) fn start_general(&mut self,label:&str,actor:u8,chooser:u8) {
        assert!(!self.state.reaction.as_ref().is_some_and(|r|r.active));
        self.state.reaction=Some(Reaction{active:true,visual:0,chooser,label:label.into(),sound:0,monbg_task:None,projectile:None,loaded_tags:Vec::new(),pc:0,wait:None,sound_wait:0,loaded:false,background_fade:0,transform:None,stack:Vec::new()});
        // OpponentHandleBattleAnimation sets both animation battlers to actor1.
        self.state.animation_battlers[0]=actor;self.state.animation_battlers[1]=actor;
        self.begin_nonmove_animation_resources();
        self.create_task(TaskFunction::SafariReactionScript,10);
    }
    pub fn safari_reaction_script(&mut self,task:u8,random:&mut dyn FnMut()->u16) {
        let mut r=self.state.reaction.take().expect("actual reaction script");
        if let Some(n)=r.wait {r.wait=if n<=0{None}else{Some(n-1)};self.state.reaction=Some(r);return;}
        let db=MoveAnimsDb::shared();
        loop {
            let stream=db.label(&r.label).expect("original reaction label");
            if r.pc==stream.len(){r.label=db.next_label(&r.label).expect("reaction fallthrough").into();r.pc=0;continue;}
            let cmd=&stream[r.pc];
            match cmd.op() {
                "createvisualtask"=>{
                    match cmd.args()[0].sym().unwrap() {
                        "AnimTask_ShakeMon2"|"AnimTask_StretchTargetUp"=>self.fear_visual(&mut r,cmd.args()[0].sym().unwrap(),cmd),
                        "AnimTask_AttackerFadeToInvisible"=>self.begin_attacker_fade(&mut r,cmd.arg(1)as u8,cmd.arg(2)as i16),
                        "AnimTask_GhostGetOut"=>self.begin_ghost_get_out(&mut r,cmd.arg(1)as u8),
                        "AnimTask_StatsChange"=>self.begin_stats_change(&mut r,cmd.arg(1)as u8),
                        "AnimTask_TransformMon"=>{
                            assert_eq!(cmd.arg(2),255,"this General path owns the Silph Scope branch");
                            self.begin_ghost_transform(&mut r,cmd.arg(1)as u8);
                        },
                        "AnimTask_SafariGetReaction"=>{
                            // The immediate task destroys itself before Cmd's
                            // increment: its net visual count is zero.
                            let id=self.create_task(TaskFunction::SafariReactionImmediate,cmd.arg(1)as u8);
                            if r.chooser>=3{r.chooser=0;}self.tasks.pool.destroy(id);
                        },
                        "AnimTask_RotateMonToSideAndRestore"=>{
                            let id=self.create_task(TaskFunction::SafariReactionRotate,cmd.arg(1)as u8);
                            assert_eq!(cmd.arg(4),0,"registered reaction rotates attacker");
                            self.init_reaction_rotation(id,cmd.arg(2)as i16,cmd.arg(3)as i16,cmd.arg(5)as i16);
                            r.visual=r.visual.wrapping_add(1);
                        },
                        name @ ("AnimTask_BlendBattleAnimPal"
                        | "AnimTask_CreateRaindrops"
                        | "AnimTask_LoadSandstormBackground"
                        | "AnimTask_Hail"
                        | "AnimTask_SetAnimAttackerAndTargetForEffectAtk"
                        | "AnimTask_SetTargetToEffectBattler") => self.held_weather_visual(&mut r, name, cmd),
                        name=>self.safari_general_visual(&mut r,name,cmd),
                    }r.pc+=1;
                },
                "jumpreteq"=>{if i32::from(r.chooser)==cmd.arg(0){r.label=cmd.args()[1].sym().unwrap().into();r.pc=0;}else{r.pc+=1;}},
                "goto"=>{r.label=cmd.args()[0].sym().unwrap().into();r.pc=0;},
                "call"=>{
                    let dst=cmd.args()[0].sym().unwrap().to_owned();
                    r.stack.push((r.label.clone(),r.pc+1));
                    r.label=dst;r.pc=0;
                },
                "return"=>{
                    let (lbl,pc)=r.stack.pop().expect("reaction call stack");
                    r.label=lbl;r.pc=pc;
                },
                "loadspritegfx"=>{
                    let tag=cmd.arg(0)as u16;self.safari_general_load(tag);r.loaded_tags.push(tag);r.loaded=true;
                    r.pc+=1;r.wait=Some(1);break;
                },
                "createsprite"=>{
                    if cmd.args()[0].sym()==Some("gSmokeBallEscapeCloudSpriteTemplate") {
                        self.smoke_cloud(&mut r,cmd);r.pc+=1;continue;
                    }
                    if matches!(cmd.args()[0].sym(),Some("gSimplePaletteBlendSpriteTemplate"|"gSprayWaterDropletSpriteTemplate")) {
                        self.fear_sprite(&mut r,cmd,random);r.pc+=1;continue;
                    }
                    if matches!(
                        cmd.args()[0].sym(),
                        Some(
                            "gGrantingStarsSpriteTemplate"
                                | "gThinRingExpandingSpriteTemplate"
                                | "gSunlightRaySpriteTemplate"
                                | "gFlyingSandCrescentSpriteTemplate"
                                | "gHealingBlueStarSpriteTemplate"
                                | "gAbsorptionOrbSpriteTemplate"
                                | "gItemStealSpriteTemplate"
                                | "gKnockOffItemSpriteTemplate"
                        )
                    ) {
                        self.held_weather_sprite(&mut r, cmd);
                        r.pc += 1;
                        continue;
                    }
                    if cmd.args()[0].sym()!=Some("gAngerMarkSpriteTemplate") {
                        self.safari_general_sprite(&mut r,cmd);r.pc+=1;continue;
                    }
                    let t=MoveAnimGfx::shared().template("gAngerMarkSpriteTemplate").unwrap();
                    let x=self.coord(1,super::ball::Coord::X2)-(cmd.arg(4)as i16);
                    let y=(self.coord(1,super::ball::Coord::YPictureOffset)+cmd.arg(5)as i16).max(8);
                    let base=self.sprites.slot(self.state.mon_sprites[1]).subpriority;
                    let delta=cmd.arg(2)as i16;let delta=if delta>=64{delta-64}else{-delta};
                    let mut s=Slot::new(t.w as u8,t.h as u8,x,y,(i16::from(base)+delta).max(3)as u8);
                    s.priority=2;s.sheet_start=self.sheet(ANGER).unwrap();s.tile_num=s.sheet_start;
                    s.palette=(4..16).find(|&i|self.state.palette_tags[i]==ANGER).unwrap()as u8;
                    s.callback=SpriteFunction::SafariAnger;s.matrix=Some(self.sprites.alloc_matrix());
                    s.start_image(vec![AnimCmd::frame(0,1),AnimCmd::End]);
                    s.start_affine(t.affine.as_ref().unwrap().variants[0].clone(),0);
                    let id=self.sprites.create(s);assert!(id<64);self.sprites.animate_one(id);
                    r.visual=r.visual.wrapping_add(1);r.pc+=1;
                },
                "playsewithpan"=>{
                    // Attacker==target==opponent: native BattleAnimAdjustPanning
                    // preserves SOUND_PAN_TARGET (63), not player-side pan.
                    self.sfx.play_panned(cmd.arg(0)as u16,self.general_panning(cmd.arg(1)as i8));r.pc+=1;
                },
                "panse_adjustnone"=>{
                    self.held_weather_panse(&mut r,cmd);r.pc+=1;
                },
                "waitplaysewithpan"|"loopsewithpan"=>{self.safari_general_sound(&mut r,cmd);r.pc+=1;},
                "monbg"=>{let b=self.single_monbg_actor(cmd.arg(0));self.safari_monbg(&mut r,b);r.pc+=1;},
                "clearmonbg"=>{let b=self.single_monbg_actor(cmd.arg(0));self.safari_clear_monbg(&mut r,b);r.pc+=1;},
                "fadetobg"|"restorebg"=>{self.begin_background_fade(&mut r,if cmd.op()=="restorebg"{-1}else{cmd.arg(0)as i16});r.pc+=1;},
                "waitbgfadeout"=>{if r.background_fade!=2{break;}r.pc+=1;},
                "waitbgfadein"=>{if r.background_fade!=0{break;}r.pc+=1;},
                "monbg_static"=>{self.assert_opponent_monbg(cmd.arg(0));self.static_opponent_monbg();r.pc+=1;},
                "clearmonbg_static"=>{self.assert_opponent_monbg(cmd.arg(0));self.create_task(TaskFunction::StaticMonBgClear,5);r.pc+=1;},
                "setalpha"=>{self.state.backgrounds.bldcnt=0x3f40;self.state.backgrounds.bldalpha=(cmd.arg(0)as u16)|((cmd.arg(1)as u16)<<8);r.pc+=1;},
                "invisible"=>{let b=self.single_monbg_actor(cmd.arg(0));let id=self.state.mon_sprites[usize::from(b)];if id<64{self.sprites.slot_mut(id).invisible=true;}r.pc+=1;},
                "blendoff"=>{self.state.backgrounds.bldcnt=0;self.state.backgrounds.bldalpha=0;r.pc+=1;},
                "delay"=>{r.wait=Some(if cmd.arg(0)==0{-1}else{cmd.arg(0)as i16});r.pc+=1;break;},
                "waitforvisualfinish"=>{if r.visual!=0{break;}r.pc+=1;},
                "waitsound"=>{
                    if r.sound!=0 {r.sound_wait=0;break;}
                    if self.sfx.native_se_playing() {
                        r.sound_wait=r.sound_wait.saturating_add(1);
                        if r.sound_wait>90 {self.sfx.request(crate::sfx::SfxRequest::stop_se_players());r.sound_wait=0;}
                        break;
                    }
                    r.sound_wait=0;r.pc+=1;
                },
                "end"=>{
                    if r.visual!=0||r.sound!=0||r.monbg_task.is_some(){r.sound_wait=0;break;}
                    if self.sfx.native_se_playing(){r.sound_wait=r.sound_wait.saturating_add(1);if r.sound_wait<=90{break;}self.sfx.request(crate::sfx::SfxRequest::stop_se_players());}
                    for tag in r.loaded_tags.drain(..){self.free_sheet(tag);self.free_palette_tag(tag);}r.loaded=false;
                    self.end_animation_resources();
                    r.active=false;self.tasks.pool.destroy(task);break;
                },op=>panic!("unadmitted reaction opcode {op}"),
            }
        }
        self.state.reaction=Some(r);
    }
    fn single_monbg_actor(&self,operand:i32)->u8 {
        assert!(!self.state.flags.double());
        match operand {0|2=>self.state.animation_battlers[0],1|3=>self.state.animation_battlers[1],_=>panic!("unadmitted General monbg operand {operand}")}
    }
    fn assert_opponent_monbg(&self,operand:i32) {
        let actor=match operand {0=>self.state.animation_battlers[0],3=>self.state.animation_battlers[1],_=>panic!("unadmitted General monbg operand {operand}")};
        assert!(!self.state.flags.double()&&actor==1,"shared single-opponent BG1 owner");
    }
    pub(super) fn general_panning(&self,mut pan:i8)->i8 {
        // BattleAnimAdjustPanning, for these non-status General animations.
        if self.side(self.state.animation_battlers[0])==0 {
            if self.side(self.state.animation_battlers[1])==0 {pan=if pan==63{-64}else if pan != -64{pan.wrapping_neg()}else{pan};}
        }else if self.side(self.state.animation_battlers[1])!=0 {if pan == -64 {pan=63;}}
        else {pan=pan.wrapping_neg();}
        pan.clamp(-64,63)
    }
    fn init_reaction_rotation(&mut self,id:u8,frames:i16,mut delta:i16,mode:i16) {
        let actor=self.state.animation_battlers[0];let sprite=self.state.mon_sprites[actor as usize];
        let s=self.sprites.slot_mut(sprite);s.invisible=false;s.semi_transparent=false;
        s.affine.as_mut().expect("battler affine owner").paused=true;s.set_affine_double(true);
        if self.side(actor)!=0{delta=delta.wrapping_neg();}
        let d=&mut self.tasks.pool.slots[id as usize].data;
        d[1]=0;d[2]=frames;d[3]=if mode==1{frames.wrapping_mul(delta)}else{0};
        d[4]=delta;d[5]=i16::from(sprite);d[6]=mode;d[7]=1;
        d[3]=d[3].wrapping_neg();d[4]=d[4].wrapping_neg();
    }
    pub fn safari_reaction_rotate(&mut self,task:u8) {
        let d=&mut self.tasks.pool.slots[task as usize].data;
        d[3]=d[3].wrapping_add(d[4]);let sprite=d[5]as u8;
        let angle=(d[3]as u16>>8)as u8;let table=firered_data::trig::sine_table();
        let sin=table[angle as usize];let cos=table[angle.wrapping_add(64)as usize];
        let matrix=self.sprites.slot(sprite).matrix.unwrap()as usize;
        self.sprites.matrices[matrix]=[cos,-sin,sin,cos];
        self.sprites.slot_mut(sprite).y2=sin.abs()>>3;
        d[1]=d[1].wrapping_add(1);
        if d[1]>=d[2] {
            if d[6]==2{d[1]=0;d[4]=d[4].wrapping_neg();d[6]=1;}
            else {
                if d[6]==1{self.sprites.matrices[matrix]=[256,0,0,256];let s=self.sprites.slot_mut(sprite);s.set_affine_double(false);s.semi_transparent=false;s.affine.as_mut().unwrap().paused=false;}
                self.tasks.pool.destroy(task);self.state.reaction.as_mut().unwrap().visual-=1;
            }
        }
    }
    pub fn safari_anger_sprite(&mut self,id:u8) {
        if self.sprites.slot(id).affine.as_ref().unwrap().ended {
            self.sprites.free_matrix(id);self.sprites.destroy(id);
            self.state.reaction.as_mut().expect("anger visual owner").visual-=1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use super::super::ball::Services;
    use firered_data::{Pokedex,Mon};
    use crate::{field_tasks::{FieldTasks,Function},sfx::SfxBus};
    fn run_tasks(h:&mut Host<'_>){
        let mut id=h.tasks.pool.first_active();
        while id<16{let i=id as usize;if h.tasks.pool.slots[i].active{
            if let Function::Battle(f)=h.tasks.pool.slots[i].function{h.task_callback(id,f);}
        }id=h.tasks.pool.slots[i].next;}
    }
    #[test]
    fn reaction_rotation_matches_338_original_c_task_boundary_rows() {
        let dex=Pokedex::shared();let growth=dex.growth();let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"VENONAT",22,&["TACKLE"]);
        let rows:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/safari-reaction-rotation-native/expected.jsonl").lines().map(|l|serde_json::from_str(l).unwrap()).collect();
        let mut checked=0;
        for case in rows.split_inclusive(|r|r["active"]==0){
            let first=&case[0];let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],0);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            for _ in 0..3{h.sprites.create(Slot::new(8,8,0,0,0));}
            let actor=first["actor"].as_u64().unwrap()as u8;h.load_mon_picture(actor);
            let sprite=h.create_mon_sprite(actor,0,176,40);assert_eq!(sprite,3);h.state.mon_sprites[actor as usize]=sprite;h.state.animation_battlers[0]=actor;
            h.sprites.animate_one(sprite);
            h.state.reaction=Some(Reaction{active:true,visual:1,chooser:0,label:String::new(),sound:0,monbg_task:None,projectile:None,loaded_tags:Vec::new(),pc:0,wait:None,sound_wait:0,loaded:false,background_fade:0,transform:None,stack:Vec::new()});
            let task=h.create_task(TaskFunction::SafariReactionRotate,2);
            h.init_reaction_rotation(task,first["frames"].as_i64().unwrap()as i16,first["delta"].as_i64().unwrap()as i16,first["mode"].as_i64().unwrap()as i16);
            for row in case {
                if row["frame"]!=0 {h.safari_reaction_rotate(task);}
                let t=&h.tasks.pool.slots[task as usize];assert_eq!(t.active,row["active"]==1);
                assert_eq!(serde_json::json!(t.data),row["data"],"{row}");
                let matrix=h.sprites.slot(sprite).matrix.unwrap()as usize;
                // During manual rotation, AnimateSprite must retain the live
                // SetSpriteRotScale matrix through the shared affine pause.
                if t.active {let expected=h.sprites.matrices[matrix];h.sprites.animate_one(sprite);assert_eq!(h.sprites.matrices[matrix],expected);}
                checked+=1;
            }
            assert_eq!(h.state.reaction.as_ref().unwrap().visual,0);
        }
        assert_eq!(checked,338);
    }
    #[test]
    fn all_safari_reactions_run_shared_sprites_matrices_tasks_and_release_resources() {
        let dex=Pokedex::shared();let growth=dex.growth();let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"VENONAT",22,&["TACKLE"]);
        for chooser in 0..=4 {
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],0);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.load_mon_picture(1);let target=h.create_mon_sprite(1,0,176,40);h.state.mon_sprites[1]=target;h.sprites.animate_one(target);
            let matrices=h.sprites.matrix_used;h.start_safari_reaction(chooser);let mut saw_rotation=false;let mut saw_anger=false;let mut done=false;
            for _ in 0..500 {
                h.sfx.begin_frame();h.cb2_sprites_and_oam();h.palette_tail();run_tasks(&mut h);
                saw_rotation|=h.sprites.slot(target).y2!=0;
                saw_anger|=h.sprites.slots.iter().any(|s|s.in_use&&s.callback==SpriteFunction::SafariAnger);
                h.sprites.vblank();h.palettes.vblank_transfer();h.sfx.finish_frame();
                if !h.state.reaction.as_ref().unwrap().active {done=true;break;}
            }
            assert!(done,"chooser{chooser}: {:?}",h.state.reaction);
            assert_eq!(saw_anger,chooser==1);assert_eq!(saw_rotation,chooser!=1);
            assert_eq!(h.state.reaction.as_ref().unwrap().visual,0);assert!(!h.state.reaction.as_ref().unwrap().loaded);
            assert_eq!(h.sprites.matrix_used,matrices);assert!(h.sheet(ANGER).is_none());
            assert!(!h.tasks.pool.slots.iter().any(|t|t.active));assert_eq!(h.sprites.slot(target).y2,0);
            assert!(!h.sprites.slot(target).affine_double);assert!(!h.sprites.slot(target).invisible);
        }
    }
}
