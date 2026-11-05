//! Concrete ball/trainer/cry services over the actual host owners.
use super::{ball,assets,Host,Kind,MonHandle,SpriteFunction,TaskFunction};
use super::sprites::Slot;
use firered_data::sprite_anims::AnimCmd;

impl ball::Services for Host<'_> {
    type Mon=MonHandle;
    fn sprite(&self,id:u8)->&Slot {self.sprites.slot(id)}
    fn sprite_mut(&mut self,id:u8)->&mut Slot {self.sprites.slot_mut(id)}
    fn mon_sprite(&self,b:u8)->u8 {self.state.mon_sprites[usize::from(b)]}
    fn set_mon_sprite(&mut self,b:u8,id:u8) {self.state.mon_sprites[usize::from(b)]=id;}
    fn set_controller_sprite(&mut self,b:u8,id:u8) {self.state.controller_sprites[usize::from(b)]=id;}
    fn coord(&mut self,b:u8,kind:ball::Coord)->i16 {Host::coord(self,b,kind)}
    fn position(&self,b:u8)->u8 {Host::position(self,b)}
    fn side(&self,b:u8)->u8 {Host::side(self,b)}
    fn party_mon(&self,b:u8)->MonHandle {Host::party_mon(self,b)}
    fn species(&mut self,mon:MonHandle)->u16 {let name=self.mon(mon).species_data().to_owned();self.state.species_id(&name)}
    fn mon_ball(&mut self,mon:MonHandle)->u16 {u16::from(self.mon(mon).pokeball)}
    fn ball_id(&mut self,item:u16)->u8 {match item {1=>4,2=>3,3=>1,5=>2,6=>5,7=>6,8=>7,9=>8,10=>9,11=>10,12=>11,_=>0}}
    fn battler_ball_item(&mut self,b:u8)->u16 {u16::from(self.mon(self.party_mon(b)).pokeball)}
    fn double(&self)->bool {self.state.flags.double()}
    fn multi(&self)->bool {self.state.flags.multi()}
    fn intro_active(&self)->bool {self.state.animation.intro_active}
    fn in_battle(&self)->bool {true}
    fn set_target(&mut self,b:u8) {self.state.target=b;}
    fn set_doing_animation(&mut self,value:bool) {self.state.doing_animation=value;}
    fn ball_active(&self,b:u8)->bool {self.state.health[usize::from(b)].ball_active}
    fn set_ball_active(&mut self,b:u8,value:bool) {self.state.health[usize::from(b)].ball_active=value;}
    fn clear_temp_species(&mut self,b:u8,dont_clear_substitute:bool) {
        // ClearTemporarySpeciesSpriteData; ordinary forced replacement clears
        // the picture identity before loading the newly selected party row.
        let i=usize::from(b);self.state.transform_species[i]=0;
        if !dont_clear_substitute {self.state.behind_substitute[i]=false;}
        self.state.forms[i]=0;
    }
    fn accept_buffer_party_index(&mut self,b:u8) {self.state.party_indexes[usize::from(b)]=self.state.buffer_party_indexes[usize::from(b)];}
    fn create_invisible_wait_sprite(&mut self)->u8 {
        let mut s=Slot::new(8,8,0,0,31);s.invisible=true;s.callback=SpriteFunction::WaitBattlerRelease;self.sprites.create(s)
    }
    fn load_player_mon(&mut self,b:u8) {self.load_mon_picture(b);}
    fn load_opponent_mon(&mut self,b:u8) {self.load_mon_picture(b);}
    fn create_mon_sprite(&mut self,b:u8,_species:u16,x:i16,y:i16)->u8 {
        let mut s=Slot::new(64,64,x,y,[30,40,20,50][usize::from(self.position(b))]);
        s.using_sheet=false;s.frame_bytes=2048;s.image_bank=Some(b);s.priority=2;
        s.matrix=Some(self.sprites.alloc_matrix());s.affine_double=false;
        s.start_affine(affine(ball::Affine::MonNormal),0);
        self.sprites.create(s)
    }
    fn mon_form(&self,b:u8)->u8 {self.state.forms[usize::from(b)]}
    fn load_ball_gfx(&mut self,ball:u8) {
        let tag=55000+u16::from(ball);
        if self.sheet(tag).is_none() {
            self.load_tagged_sheet(tag,assets::art(&format!("ball/{}",assets::BALL_NAMES[usize::from(ball)])));
            self.load_palette(tag,&assets::palette(&format!("ball/{}",assets::BALL_NAMES[usize::from(ball)])));
        }
        if !matches!(ball,6|10|11) {
            let at=usize::from(self.sheet(tag).unwrap())*32+0x100;let data=assets::art("ball_open");
            self.sprites.obj_vram[at..at+data.len()].copy_from_slice(data);
        }
    }
    fn free_ball_gfx(&mut self,ball:u8) {let tag=55000+u16::from(ball);self.free_sheet(tag);self.free_palette_tag(tag);}
    fn create_ball_sprite(&mut self,ball:u8,x:i16,y:i16,subpriority:u8)->u8 {
        let tag=55000+u16::from(ball);let mut s=Slot::new(16,16,x,y,subpriority);
        s.sheet_start=self.sheet(tag).unwrap();s.tile_num=s.sheet_start;s.priority=2;
        s.palette=(4..16).find(|&i|self.state.palette_tags[i]==tag).expect("ball palette")as u8;
        s.matrix=Some(self.sprites.alloc_matrix());s.set_affine_double(true);
        s.start_affine(affine(ball::Affine::BallStill),0);s.start_image(vec![AnimCmd::frame(0,1),AnimCmd::End]);self.sprites.create(s)
    }
    fn create_task(&mut self,callback:ball::TaskCallback,priority:u8)->u8 {Host::create_task(self,match callback{ball::TaskCallback::DoBall=>TaskFunction::DoBall,ball::TaskCallback::PlayCry=>TaskFunction::PlayCry},priority)}
    fn task_data(&self,id:u8,word:usize)->i16 {self.tasks.pool.slots[usize::from(id)].data[word]}
    fn set_task_data(&mut self,id:u8,word:usize,value:i16) {self.tasks.pool.slots[usize::from(id)].data[word]=value;}
    fn set_task_mon_handle(&mut self,id:u8,mon:MonHandle) {let[a,b]=mon.words();let data=&mut self.tasks.pool.slots[usize::from(id)].data;data[3]=a;data[4]=b;}
    fn task_mon_handle(&self,id:u8)->MonHandle {let d=&self.tasks.pool.slots[usize::from(id)].data;MonHandle::from_words([d[3],d[4]])}
    fn destroy_task(&mut self,id:u8) {self.tasks.pool.destroy(id);}
    fn start_image_anim(&mut self,id:u8,number:u8) {
        let s=self.sprites.slot_mut(id);
        let program=if s.image_bank.is_some(){vec![AnimCmd::frame(i16::from(number),1),AnimCmd::End]}
            else if s.width==16&&s.height==16{match number{0=>vec![AnimCmd::frame(0,1),AnimCmd::End],1=>vec![AnimCmd::frame(4,5),AnimCmd::frame(8,5),AnimCmd::End],_=>unreachable!("sendout ball image")}}
            else{match number {0=>vec![AnimCmd::frame(0,1),AnimCmd::End],1=>vec![AnimCmd::frame(1,20),AnimCmd::frame(2,6),AnimCmd::frame(3,6),AnimCmd::frame(4,24),AnimCmd::frame(0,1),AnimCmd::End],_=>unreachable!("trainer image animation")}};
        s.start_image(program);
    }
    fn start_affine(&mut self,id:u8,which:ball::Affine) {
        let number=match which{ball::Affine::BallStill|ball::Affine::MonNormal=>0,ball::Affine::BallSpin25=>4,ball::Affine::MonEmerge=>1};
        self.sprites.slot_mut(id).start_affine(affine(which),number);
    }
    fn animate_sprite(&mut self,id:u8) {self.sprites.animate_one(id);}
    fn image_anim_ended(&self,id:u8)->bool {self.sprites.slot(id).image.ended()}
    fn image_anim_paused(&self,id:u8)->bool {self.sprites.slot(id).image_paused}
    fn set_image_anim_paused(&mut self,id:u8,v:bool) {self.sprites.slot_mut(id).image_paused=v;}
    fn image_anim_delay(&self,id:u8)->u8 {self.sprites.slot(id).image.native_delay()}
    fn image_anim_command(&self,id:u8)->i16 {self.sprites.slot(id).image.cmd_index()}
    fn affine_anim_ended(&self,id:u8)->bool {self.sprites.slot(id).affine.as_ref().is_some_and(|a|a.ended)}
    fn allocate_player_throw_palette(&mut self)->u8 {
        let id=self.alloc_palette(0xd6f8);let gender=if self.state.player_gender==0{"red"}else{"leaf"};
        self.palettes.load(256+usize::from(id)*16,&assets::palette(&format!("trainer_back/{gender}")));id
    }
    fn free_sprite_palette(&mut self,id:u8) {self.state.palette_tags[usize::from(id)]=0xffff;}
    fn free_opponent_trainer_gfx(&mut self,id:u16) {self.free_sheet(id);}
    fn free_oam_matrix(&mut self,id:u8) {self.sprites.free_matrix(id);}
    fn destroy_sprite(&mut self,id:u8) {self.sprites.destroy(id);}
    fn sin(&mut self,angle:u8,amplitude:i16)->i16 {firered_data::trig::sin_scaled(angle,i32::from(amplitude))as i16}
    fn open_particles(&mut self,x:i16,y:i16,priority:u8,subpriority:u8,ball:u8) {self.animate_ball_open_particles(x as u8,y as u8,priority,subpriority,ball);}
    fn launch_ball_fade_mon_task(&mut self,unfade:bool,b:u8,selected:u32,ball:u8)->u8 {self.launch_ball_fade(unfade,b,selected,ball)}
    fn is_bgm_playing(&mut self)->bool {self.sfx.native_bgm_playing()}
    fn stop_bgm(&mut self) {self.sfx.pause_bgm();}
    fn set_bgm_volume(&mut self,volume:u16) {self.sfx.set_bgm_volume(volume);}
    fn should_play_normal_cry(&mut self,id:MonHandle)->bool {let mon=self.mon(id);ball::should_play_normal_cry(self.raw_status(id),mon.hp,mon.max_hp)}
    fn play_cry(&mut self,species:u16,pan:i8,mode:ball::Cry,release_double:bool) {
        let name=self.state.species_name(species).to_owned();
        let mode=firered_data::cries::CryMode::from_id(mode as u8);
        if release_double {
            if mode!=firered_data::cries::CryMode::Doubles&&!self.state.flags.multi(){self.sfx.set_bgm_volume(85);}
            self.sfx.native_cry_release_double(&name,mode,pan);
        }else{self.sfx.cry(&name,mode,pan);}
    }
    fn stop_cry_and_clear_songs(&mut self) {self.sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(false));}
    fn is_cry_playing_or_clear_songs(&mut self)->bool {self.sfx.native_cry_playing_or_clear_songs()}
}
pub(super) fn affine(which:ball::Affine)->Vec<firered_data::move_anim_gfx::AffineOp> {
    use firered_data::move_anim_gfx::AffineOp::{Frame,Jump,End};
    match which {
        ball::Affine::BallStill=>vec![Frame{x:0,y:0,rot:0,dur:1},Jump{target:0}],
        ball::Affine::BallSpin25=>vec![Frame{x:0,y:0,rot:25,dur:1},Jump{target:0}],
        ball::Affine::MonNormal=>vec![Frame{x:256,y:256,rot:0,dur:0},End],
        ball::Affine::MonEmerge=>vec![Frame{x:40,y:40,rot:0,dur:0},Frame{x:18,y:18,rot:0,dur:12},End],
    }
}
