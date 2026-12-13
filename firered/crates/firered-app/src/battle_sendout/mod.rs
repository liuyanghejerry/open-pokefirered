//! Actual shared opening/capture host; bridge admissions declare supported paths.
//! One Game-owned native task pool is borrowed; Sprite/OBJ/palette state is the
//! actual opening view. This module has no aggregate send-out frame endpoint.
mod animation_lifecycle;mod api;mod assets;mod ball;mod ball_host;mod bootstrap;mod controllers;mod healthbox;mod particles;mod palettes;mod shiny;mod sprites;
pub(crate) mod switch_in;
mod return_to_ball;
mod replacement_scene;
mod faint;
mod party_summary;
mod trainer_intro;
mod wild_intro;
mod ghost_unveil;
mod general_animation;
pub use general_animation::Animation as GeneralAnimation;
mod fear;
mod smoke_escape;
mod ghost_get_out;
mod stats_change;
mod held_weather;
mod scanline;
mod intro_background;
mod initialization;
pub use initialization::Initialization;
pub use replacement_scene::BattlerHandoff;
pub(crate) mod capture;
pub(crate) mod reaction;
pub(crate) mod safari_throw;mod safari_monbg;
pub use api::*;
pub(crate) use palettes::Palettes as ObjPalettes;
pub(crate) use assets::{healthbar_palette, picture_palette, picture_tiles};
pub(crate) use sprites::{Pool as ObjPool, Slot as ObjSlot};
pub(crate) mod backgrounds;mod obj_composite;mod reshow;
use firered_data::{Mon,Growth};
use crate::{field_tasks::{FieldTasks,Function},sfx::SfxBus};

/// References to real party owners, rebuilt at each callback boundary. The
/// active single Mon is the actual Battle.player/enemy, not its stale reserve
/// row; no Mon/HP/shiny clone is retained by an opening task.
pub struct LiveParty<'a> {pub player:Vec<&'a Mon>,pub enemy:Vec<&'a Mon>}
impl LiveParty<'_> {
    pub fn get(&self,id:MonHandle)->&Mon {
        if id.side==0 {self.player[usize::from(id.party_slot)]}else{self.enemy[usize::from(id.party_slot)]}
    }
}
#[derive(Clone,Copy)]
struct Sheet {tag:u16,start:u16,count:usize}
pub struct State {
    pub icons:Option<std::sync::Arc<firered_data::IconDb>>,
    custom_species:std::collections::BTreeMap<u16,String>,
    pub flags:NativeFlags,pub battler_count:u8,pub active:u8,pub target:u8,pub backgrounds:backgrounds::Backgrounds,
    pub transform_species:[u16;4],pub behind_substitute:[bool;4],pub battle_animation_active:bool,
    pub positions:[u8;4],pub party_indexes:[u8;4],pub buffer_party_indexes:[u8;4],
    pub hp_numbers_no_bars:[bool;4],pub health:[Healthbox;4],pub animation:AnimationData,
    pub(crate) hp_bars:[Option<crate::hp_bar::HpBar>;4],
    pub controllers:[Controller;4],pub kinds:[Kind;4],pub exec_mask:u32,
    pub mon_data:[Option<Mon>;4],
    pub mon_sprites:[u8;4],pub controller_sprites:[u8;4],pub healthbox_sprites:[u8;4],
    pub forms:[u8;4],pub battler_invisible:[bool;4],pub doing_animation:bool,
    pub absent:[bool;4],pub low_hp_song:[bool;4],pub shadow_sprites:[u8;4],
    pub player_gender:u8,pub safari_balls:u8,pub terrain:u8,
    pub intro_slide_active:bool,
    pub pictures:[Option<PictureRequest>;4],
    pub healthbox_tiles:[Option<(u16,usize)>;4],
    pub healthbar_tiles:[Option<u16>;4],
    pub healthbox_palette:u8,pub healthbar_palette:u8,
    palette_tags:[u16;16],sheet_tags:[Option<Sheet>;64],
    pub pending_seen:Vec<(u8,String,u32)>,
    /// Completion output consumed by the actual director, never an input used
    /// to force a controller to finish. A bit clears only via BufferExecDone.
    pub completed_mask:u32,
    pub capture:Option<capture::Capture>,
    /// gBattleAnimAttacker/Target survive the gActiveBattler controller loop.
    pub animation_battlers:[u8;2],
    pub reaction:Option<reaction::Reaction>,
    pub recall:Option<return_to_ball::Special>,
    party_summary:party_summary::State,
}
impl State {
    pub fn new(flags:NativeFlags,positions:[u8;4],party_indexes:[u8;4],gender:u8)->Self {
        Self {icons:None,custom_species:Default::default(),flags,backgrounds:backgrounds::Backgrounds::default(),transform_species:[0;4],behind_substitute:[false;4],battle_animation_active:false,battler_count:if flags.double(){4}else{2},active:0,target:0,
            positions,party_indexes,buffer_party_indexes:[0;4],hp_numbers_no_bars:[false;4],health:[Healthbox::default();4],
            hp_bars:std::array::from_fn(|_|None),
            animation:AnimationData::default(),controllers:[Controller::RunCommand;4],
            kinds:[Kind::Player,Kind::Opponent,Kind::Player,Kind::Opponent],exec_mask:0,
            mon_data:std::array::from_fn(|_|None),
            mon_sprites:[64;4],controller_sprites:[64;4],healthbox_sprites:[64;4],forms:[0;4],
            battler_invisible:[false;4],absent:[false;4],low_hp_song:[false;4],shadow_sprites:[64;4],doing_animation:false,player_gender:gender,safari_balls:0,terrain:9,intro_slide_active:false,
            pictures:std::array::from_fn(|_|None),healthbox_tiles:[None;4],healthbar_tiles:[None;4],
            healthbox_palette:4,healthbar_palette:5,palette_tags:[0xffff;16],
            sheet_tags:[None;64],pending_seen:Vec::new(),completed_mask:0,capture:None,reaction:None,animation_battlers:[0;2],recall:None,party_summary:Default::default()}
    }
    pub fn species_id(&mut self,name:&str)->u16 {
        if let Some(id)=firered_data::Pokedex::shared().native_species_id(name){return id;}
        if let Some((&id,_))=self.custom_species.iter().find(|(_,value)|value.as_str()==name){return id;}
        let id=0x8000+u16::try_from(self.custom_species.len()).expect("battle species catalog");
        self.custom_species.insert(id,name.to_owned());id
    }
    pub fn species_name(&self,id:u16)->&str {
        self.custom_species.get(&id).map(String::as_str)
            .or_else(||firered_data::Pokedex::shared().native_species_name(id)).expect("battle picture species")
    }
    pub fn graphics_source<'a>(&'a self,name:&'a str)->&'a str {
        self.icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()).graphics_source(name)
    }
}
pub struct Opening {pub state:Box<State>,pub sprites:Box<sprites::Pool>,pub palettes:Box<palettes::Palettes>}
impl Opening {
    pub fn new(flags:NativeFlags,positions:[u8;4],party_indexes:[u8;4],gender:u8)->Self {
        Self{state:Box::new(State::new(flags,positions,party_indexes,gender)),sprites:Box::new(sprites::Pool::default()),palettes:Box::new(palettes::Palettes::default())}
    }
    /// DestroySprite leaves the native battler ID unchanged. A new party bar
    /// or particle may reuse that slot before the next send-out creates a mon.
    pub fn live_battler_sprite(&self,b:u8)->Option<u8> {
        let id=self.state.mon_sprites[usize::from(b)];
        (id<64&&self.sprites.slot(id).in_use&&self.sprites.slot(id).image_bank==Some(b)).then_some(id)
    }
    /// VBlankCB_Battle's actual three owning services, no draw-side advance.
    pub fn vblank(&mut self) {
        self.state.backgrounds.vblank_registers();self.sprites.vblank();self.palettes.vblank_transfer();
        if let Some([cnt,y])=self.palettes.take_blend_register_write(){self.state.backgrounds.bldcnt=cnt;self.state.backgrounds.bldy=y;}
        self.state.backgrounds.global_dma_tail();
    }
    pub fn draw_objects(&self,fb:&mut dotzuki_engine::render::FrameBuffer) {self.sprites.draw_composited(fb,&self.palettes,&self.state.backgrounds);}
    pub fn draw_terrain(&self,fb:&mut dotzuki_engine::render::FrameBuffer) {
        use dotzuki_engine::render::Rgba;
        let name=firered_data::BattleTerrain::from_id(self.state.terrain).asset_name();
        let tiles=assets::art(&format!("terrain/{name}/tiles"));let map=assets::art(&format!("terrain/{name}/map"));
        for y in 0..160usize {for x in 0..240usize {
            let at=((y/8)*32+x/8)*2;let entry=u16::from_le_bytes([map[at],map[at+1]]);
            let xx=if entry&0x400!=0{7-x%8}else{x%8};let yy=if entry&0x800!=0{7-y%8}else{y%8};
            let tile=usize::from(entry&0x3ff)*32+yy*4+xx/2;let q=(tiles[tile]>>((xx&1)*4))&15;
            let index=if q==0{0}else{usize::from(entry>>12)*16+usize::from(q)};
            let[r,g,b]=self.palettes.rgb(index);fb.set_pixel(x as u32,y as u32,Rgba::new(r,g,b,255));
        }}
    }
}
pub struct Host<'a> {
    pub state:&'a mut State,pub sprites:&'a mut sprites::Pool,pub palettes:&'a mut palettes::Palettes,
    pub tasks:&'a mut FieldTasks,pub sfx:&'a mut SfxBus,pub mons:LiveParty<'a>,pub growth:&'a Growth,
    pub dex_seen:&'a [String],pub dex_caught:&'a [String],
}
impl Host<'_> {
    pub fn side(&self,b:u8)->u8 {self.state.positions[usize::from(b)]&1}
    pub fn position(&self,b:u8)->u8 {self.state.positions[usize::from(b)]}
    pub fn party_mon(&self,b:u8)->MonHandle {MonHandle{side:self.side(b),party_slot:self.state.party_indexes[usize::from(b)]}}
    pub fn mon(&self,id:MonHandle)->&Mon {self.mons.get(id)}
    pub fn valid_caught(&self,b:u8)->bool {let species=&self.mon(self.party_mon(b)).species;self.dex_caught.contains(species)&&self.dex_seen.contains(species)}
    pub fn raw_status(&self,id:MonHandle)->u32 {
        use firered_data::battle::StatusCondition::*;
        match self.mon(id).status {Some(Poison)=>8,Some(Burn)=>16,Some(Freeze)=>32,
            Some(Paralysis)=>64,Some(Sleep(n))=>u32::from(n&7),_=>0}
    }
    pub fn create_task(&mut self,function:TaskFunction,priority:u8)->u8 {self.tasks.pool.create(Function::Battle(function),priority)}
    pub fn set_task_function(&mut self,id:u8,function:TaskFunction) {self.tasks.pool.slots[usize::from(id)].function=Function::Battle(function);}
    pub fn sprite_callback(&mut self,id:u8) {
        use SpriteFunction::*;
        match self.sprites.slot(id).callback {
            Dummy|IdleMon=>{},
            TrainerSlideIn=>self.trainer_slide_sprite(id),
            WildMonStart|WildMonSlide|WildMonHealthbox=>self.wild_intro_sprite(id),
            HealthboxSlide|HealthboxDelay|HealthbarFollow|HealthboxOtherFollow=>self.healthbox_sprite_callback(id),
            ShinyOrbit|ShinyDiagonal=>self.shiny_sprite(id),
            EnemyShadow|SetInvisible=>self.shadow_sprite_callback(id),
            ParticlePokeDelay|ParticlePoke|ParticleFan|ParticleRepeat|ParticlePremier=>self.particle_sprite(id),
            Capture(callback)=>self.capture_sprite(id,callback),
            CapturePlayerInit|CapturePlayerUpdate=>self.capture_player_sprite(id),
            SimplePaletteBlend|SprayWaterDroplet=>self.fear_sprite_step(id),
            SafariAnger=>self.safari_anger_sprite(id),
            SmokeCloud=>self.smoke_cloud_step(id),
            SafariProjectile(callback)=>self.safari_projectile(id,callback),
            FaintPlayerSlide|FaintOpponentStart|FaintOpponentErase=>self.faint_sprite(id),
            PartySummaryBar|PartySummaryBarExit|PartySummaryBallEnter|PartySummaryBallExit|PartySummaryBallFollow=>self.party_summary_sprite(id),
            GrantingStar|SunlightRay|FlyingSand|Raindrop|HailParticle|HailCrystal|HealingBlueStar|AbsorptionOrb|ItemSteal|ItemKnockoff=>self.held_weather_sprite_step(id,self.sprites.slot(id).callback),
            _=>ball::sprite_callback(self,id),
        }
    }
    /// CB2 starts with the live ascending-ID Sprite callbacks. New sprites
    /// allocated at a later ID can run in this pass; new task-created sprites
    /// cannot, because RunTasks follows printer/palette later in this CB2.
    pub fn cb2_sprites_and_oam(&mut self) {
        for id in 0..64u8 {if self.sprites.slot(id).in_use {
            self.sprite_callback(id);
            if self.sprites.slot(id).in_use {self.sprites.animate_one(id);}
        }}self.sprites.build_oam_buffer();
    }
    /// Run AFTER actual RunTextPrinters and UpdatePaletteFade. The Game's
    /// unified dispatcher invokes task_callback for Battle variants, and its
    /// field callbacks for their variants, reading this SAME slot's live next.
    pub fn task_callback(&mut self,id:u8,function:TaskFunction) {
        match function {
            TaskFunction::IntroSlide=>self.intro_slide_task(id),
            TaskFunction::StartPlayerSendout=>self.start_sendout_task(id,Kind::Player),
            TaskFunction::StartOpponentSendout=>self.start_sendout_task(id,Kind::Opponent),
            TaskFunction::DoBall=>ball::task_do_ball(self,id),
            TaskFunction::RecallScript=>self.recall_script(id),
            TaskFunction::RecallBallEffect|TaskFunction::RecallShrink|TaskFunction::RecallSubstitute=>self.recall_task(id,function),
            TaskFunction::PlayCry=>ball::cry_task(self,id),
            TaskFunction::ShinySpawn=>self.shiny_task(id),
            TaskFunction::ShinyWaitChildren=>self.shiny_wait(id),
            TaskFunction::PartySummaryHide|TaskFunction::PartySummaryIntroFade|TaskFunction::PartySummaryIntroFree|TaskFunction::PartySummaryBattleFade=>self.party_summary_task(id,function),
            TaskFunction::Particles(pattern)=>self.particle_task(id,pattern),
            TaskFunction::FadeMonToColor|TaskFunction::FadeMonToNormal|TaskFunction::FadeMonToNormalStep=>self.fade_mon_task(id,function),
            TaskFunction::CaptureScript=>self.capture_script(id),
            TaskFunction::CaptureWait=>self.capture_wait(id),
            TaskFunction::CaptureSpecialRelease=>self.capture_special_release(id),
            TaskFunction::CaptureResetPlayer=>self.capture_reset_player(id),
            TaskFunction::SafariReactionScript=>self.safari_reaction_script(id,&mut ||panic!("General animation needs the live battle RNG")),
            TaskFunction::SafariReactionRotate=>self.safari_reaction_rotate(id),
            TaskFunction::SafariSway=>self.safari_sway(id),
            TaskFunction::SafariLoopSe=>self.safari_sound_step(id,true),
            TaskFunction::SafariWaitSe=>self.safari_sound_step(id,false),
            TaskFunction::AttackerFade=>self.attacker_fade(id),
            TaskFunction::SafariMonBgUpdate=>self.safari_monbg_update(id),
            TaskFunction::SafariMonBgClear=>self.safari_monbg_clear(id),
            TaskFunction::GhostTransform=>self.ghost_transform_task(id),
            TaskFunction::ShakeMon|TaskFunction::StretchMon=>self.fear_task(id,function),
            TaskFunction::FadeToBackground=>self.fade_to_background(id),
            TaskFunction::StaticMonBgClear=>self.safari_monbg_clear(id),
            TaskFunction::GhostGetOut(phase)=>self.ghost_get_out(id,phase),
            TaskFunction::GhostWave=>self.ghost_wave_task(id),
            TaskFunction::StatsChange(step)=>self.stats_change_task(id,step),
            TaskFunction::Raindrops=>self.raindrops_task(id,&mut ||panic!("Raindrops task needs the live battle RNG")),
            TaskFunction::BlendBattleAnimPal|TaskFunction::PanSe|TaskFunction::SandstormBg|TaskFunction::Hail=>self.held_weather_task(id,function),
            TaskFunction::SafariReactionImmediate=>unreachable!("immediate reaction task destroyed in command"),
            TaskFunction::CaptureLoad|TaskFunction::CaptureFree|TaskFunction::CaptureCheck=>{
                let item=self.state.capture.as_ref().expect("capture immediate task owner").item;
                self.capture_immediate(id,function,item);
            },
        }
    }
    pub fn palette_tail(&mut self) {self.palettes.update();}
    fn load_tagged_sheet(&mut self,tag:u16,bytes:&[u8])->u16 {
        let start=self.sprites.load_sheet(bytes).expect("source-reachable native OBJ allocation");
        let slot=self.state.sheet_tags.iter_mut().find(|s|s.is_none()).expect("native sheet tag table");
        *slot=Some(Sheet{tag,start,count:bytes.len()/32});start
    }
    fn load_tagged_sheet_reserved(&mut self,tag:u16,bytes:&[u8],reserved:usize)->u16 {
        assert!(bytes.len()<=reserved);
        let start=self.sprites.alloc_tiles(reserved/32).expect("native OBJ sheet allocation");
        let off=usize::from(start)*32;self.sprites.obj_vram[off..off+bytes.len()].copy_from_slice(bytes);
        let slot=self.state.sheet_tags.iter_mut().find(|s|s.is_none()).expect("native sheet tag table");
        *slot=Some(Sheet{tag,start,count:reserved/32});start
    }
    fn sheet(&self,tag:u16)->Option<u16> {self.state.sheet_tags.iter().flatten().find(|s|s.tag==tag).map(|s|s.start)}
    fn free_sheet(&mut self,tag:u16) {
        if let Some(i)=self.state.sheet_tags.iter().position(|s|s.is_some_and(|s|s.tag==tag)) {
            let sheet=self.state.sheet_tags[i].take().unwrap();self.sprites.free_tiles(sheet.start,sheet.count);
        }
    }
    fn alloc_palette(&mut self,tag:u16)->u8 {
        let Some(i)=(4..16).find(|&i|self.state.palette_tags[i]==0xffff)else{return 0xff;};
        self.state.palette_tags[i]=tag;i as u8
    }
    fn load_palette(&mut self,tag:u16,words:&[u16])->u8 {
        if let Some(i)=(4..16).find(|&i|self.state.palette_tags[i]==tag){return i as u8;}
        let id=self.alloc_palette(tag);if id!=0xff {self.palettes.load(256+usize::from(id)*16,words);}id
    }
    fn free_palette_tag(&mut self,tag:u16) {if let Some(i)=(4..16).find(|&i|self.state.palette_tags[i]==tag){self.state.palette_tags[i]=0xffff;}}
    pub fn load_particle_gfx(&mut self,ball:u8) {
        let tag=55020+u16::from(ball);
        if self.sheet(tag).is_none(){self.load_tagged_sheet(tag,assets::art("particles"));self.load_palette(tag,&assets::palette("particles"));}
    }
    pub fn free_particle_gfx(&mut self,ball:u8) {let tag=55020+u16::from(ball);self.free_sheet(tag);self.free_palette_tag(tag);}
    pub fn create_particle_sprite(&mut self,ball:u8,x:u8,y:u8,subpriority:u8)->u8 {
        let tag=55020+u16::from(ball);let mut s=sprites::Slot::new(8,8,i16::from(x),i16::from(y),subpriority);
        s.sheet_start=self.sheet(tag).expect("particle gfx loaded");s.tile_num=s.sheet_start;
        s.palette=(4..16).find(|&i|self.state.palette_tags[i]==tag).expect("particle palette")as u8;
        s.priority=2;self.sprites.create(s)
    }
    pub fn start_particle_image(&mut self,id:u8,number:u8) {
        use firered_data::sprite_anims::AnimCmd::{self,End,Jump};
        let program=match number {
            0=>vec![AnimCmd::frame(0,1),AnimCmd::frame(1,1),AnimCmd::frame(2,1),AnimCmd::frame(0,1),AnimCmd::frame(2,1),AnimCmd::frame(1,1),Jump{target:0}],
            1=>vec![AnimCmd::frame(3,1),End],2=>vec![AnimCmd::frame(4,1),End],3=>vec![AnimCmd::frame(5,1),End],
            4=>vec![AnimCmd::frame(6,4),AnimCmd::frame(7,4),Jump{target:0}],5=>vec![AnimCmd::frame(7,4),End],_=>unreachable!(),
        };
        let s=self.sprites.slot_mut(id);s.start_image(program);s.image_flips=if number==0 {vec![[false,false],[false,false],[false,false],[true,false],[false,false],[false,false],[false,false]]}else{Vec::new()};
    }
    fn request_picture(&mut self,b:u8)->PictureRequest {
        let mon=self.mon(self.party_mon(b));let(name,ot_id,personality)=(mon.species_data().to_owned(),mon.ot_id,mon.personality);
        PictureRequest{species:self.state.species_id(&name),
            species_name:name,kind:if self.side(b)!=0&&self.state.flags.ghost(){PictureKind::Ghost}else{PictureKind::RealMon},
            ot_id,personality,form:self.state.forms[usize::from(b)],side:self.side(b)}
    }
    pub fn load_mon_picture(&mut self,b:u8) {
        let request=self.request_picture(b);let picture=assets::mon_with_icons(&request,self.state.icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()));
        self.sprites.image_banks[usize::from(b)]=picture.frames;
        self.palettes.load(256+usize::from(b)*16,&picture.palette);
        self.state.pictures[usize::from(b)]=Some(request);
    }
    /// Type255 art change uses the existing battler sprite and live image bank.
    /// No stats/Mon mutation and no animation completion are synthesized here.
    pub fn replace_battler_picture(&mut self,b:u8,request:PictureRequest)->AppliedPicture {
        let picture=assets::mon_with_icons(&request,self.state.icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()));self.sprites.image_banks[usize::from(b)]=picture.frames;
        self.palettes.load(256+usize::from(b)*16,&picture.palette);
        let form=request.form;self.state.forms[usize::from(b)]=form;
        self.state.pictures[usize::from(b)]=Some(request);
        let id=self.state.mon_sprites[usize::from(b)];
        let y=self.coord(b,ball::Coord::DefaultY);
        let s=self.sprites.slot_mut(id);s.y=y;s.palette=b;
        s.start_image(vec![firered_data::sprite_anims::AnimCmd::frame(i16::from(form),1),firered_data::sprite_anims::AnimCmd::End]);
        AppliedPicture{sprite_id:id,image_restart_requested:true}
    }
    /// Actual initial DrawTrainers owner calls this for the single active
    /// battler it processes; it is not a field-side whole-roster eager hook.
    pub fn initial_draw_seen(&mut self,b:u8,entry_exec_flags:u32) {
        if firered_data::battle_seen::intro_draw_sets_seen(self.state.flags.0,self.side(b),entry_exec_flags) {
            let mon=self.mon(self.party_mon(b));let event=(b,mon.species.clone(),mon.personality);self.state.pending_seen.push(event);
        }
    }
    pub fn coord(&self,b:u8,which:ball::Coord)->i16 {
        let xy=if self.state.flags.double(){[(32,80),(200,40),(90,88),(152,32)]}else{[(72,80),(176,40),(48,40),(112,80)]}[usize::from(self.position(b))];
        match which {
            ball::Coord::X|ball::Coord::X2=>xy.0,ball::Coord::Y=>xy.1,
            ball::Coord::DefaultY|ball::Coord::YPictureOffset=>{
                let mon=self.mon(self.party_mon(b));let transform=self.state.transform_species[usize::from(b)];
                let name=if transform==0{mon.species_data()}else{self.state.species_name(transform)};
                let source=self.state.graphics_source(name);
                let(coords,mut elevation)=firered_data::battle_bg::mon_coords(source);
                let offset=if source=="UNOWN" {
                    let pid=self.state.pictures[usize::from(b)].as_ref().map_or(mon.personality,|p|p.personality);
                    let(front,back)=firered_data::unown::battle_y_offsets(pid);
                    u16::from(if self.side(b)==0{back}else{front})
                }else if source=="CASTFORM" {
                    let form=self.state.pictures[usize::from(b)].as_ref().map(|p|p.form).unwrap_or(self.state.forms[usize::from(b)])as usize;
                    elevation=[13,14,13,13][form];
                    if self.side(b)==0{0}else{[17,9,9,8][form]}
                }else if self.side(b)==0{coords.back_y}else{coords.front_y};
                let mut y=(xy.1+offset as i16-if self.side(b)!=0{i16::from(elevation)}else{0})as u8;
                if which==ball::Coord::YPictureOffset {if self.side(b)==0{y=y.wrapping_add(8);}if y>104{y=104;}}
                i16::from(y)
            }
        }
    }
}

#[cfg(test)]
mod ghost_animation_tests;

#[cfg(test)]
mod smoke_escape_tests;
