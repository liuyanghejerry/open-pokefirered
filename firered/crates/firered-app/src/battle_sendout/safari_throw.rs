//! Literal Safari projectile, sound-task and Sway lifecycles on shared owners.
use super::{Host,TaskFunction,SpriteFunction,sprites::Slot,reaction::Reaction,ball::Coord};
use firered_data::{move_anims::AnimCmd,move_anim_gfx::MoveAnimGfx,sprite_anims::AnimCmd as ImageCmd};
pub const BAIT:u16=10269;
fn tag_name(tag:u16)->&'static str {match tag{
    10031=>"ANIM_TAG_BLUE_STAR",
    10049=>"ANIM_TAG_SPARKLE_2",
    10058=>"ANIM_TAG_ROCKS",
    10087=>"ANIM_TAG_ANGER",
    10115=>"ANIM_TAG_RAIN_DROPS",
    10135=>"ANIM_TAG_IMPACT",
    10141=>"ANIM_TAG_ICE_CRYSTALS",
    10147=>"ANIM_TAG_ORBS",
    10157=>"ANIM_TAG_SUNLIGHT",
    10203=>"ANIM_TAG_THIN_RING",
    10224=>"ANIM_TAG_ITEM_BAG",
    10261=>"ANIM_TAG_FLYING_DIRT",
    10263=>"ANIM_TAG_HAIL",
    BAIT=>"ANIM_TAG_SAFARI_BAIT",
    super::fear::SWEAT=>"ANIM_TAG_SWEAT_BEAD",
    super::smoke_escape::PINK_CLOUD=>"ANIM_TAG_PINK_CLOUD",
    _=>panic!("unadmitted Safari graphics tag {tag}")
}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Projectile {Wait,Arc,Finish}
impl Host<'_> {
    pub(super) fn safari_general_load(&mut self,tag:u16) {
        let gfx=MoveAnimGfx::shared();let name=tag_name(tag);let mut bytes=Vec::new();let mut i=0;
        while let Some(tile)=gfx.tile(name,i){for p in tile.chunks_exact(2){bytes.push(p[0]|p[1]<<4);}i+=1;}
        assert!(!bytes.is_empty());self.load_tagged_sheet(tag,&bytes);
        let words:Vec<_>=gfx.palette(name).unwrap().iter().map(|&[r,g,b]|u16::from(r>>3)|(u16::from(g>>3)<<5)|(u16::from(b>>3)<<10)).collect();self.load_palette(tag,&words);
    }
    pub(super) fn safari_general_visual(&mut self,r:&mut Reaction,name:&str,cmd:&AnimCmd) {
        match name {
            "AnimTask_SafariOrGhost_DecideAnimSides"|"AnimTask_LoadBaitGfx"|"AnimTask_FreeBaitGfx"=>{
                let task=self.create_task(TaskFunction::SafariReactionImmediate,cmd.arg(1)as u8);
                match name {
                    "AnimTask_SafariOrGhost_DecideAnimSides"=>{assert!((0..=1).contains(&cmd.arg(2)));self.state.animation_battlers[0]=cmd.arg(2)as u8;self.state.animation_battlers[1]=self.state.animation_battlers[0]^1;},
                    "AnimTask_LoadBaitGfx"=>{self.safari_general_load(BAIT);r.loaded_tags.push(BAIT);r.loaded=true;},
                    _=>{self.free_sheet(BAIT);self.free_palette_tag(BAIT);r.loaded_tags.retain(|&t|t!=BAIT);r.loaded=!r.loaded_tags.is_empty();},
                }self.tasks.pool.destroy(task);
            },
            "AnimTask_SwayMon"=>{
                let task=self.create_task(TaskFunction::SafariSway,cmd.arg(1)as u8);
                let b=if cmd.arg(6)==0{self.state.animation_battlers[0]}else{self.state.animation_battlers[1]};
                let sprite=self.state.mon_sprites[b as usize];let enemy=self.side(self.state.animation_battlers[0])!=0;
                let d=&mut self.tasks.pool.slots[task as usize].data;
                d[0]=cmd.arg(2)as i16;d[1]=cmd.arg(3)as i16;if enemy{d[1]=d[1].wrapping_neg();}
                d[2]=cmd.arg(4)as i16;d[3]=cmd.arg(5)as i16;d[4]=i16::from(sprite);d[5]=i16::from(b);d[12]=1;r.visual+=1;
            },_=>panic!("unadmitted Safari visual task {name}"),
        }
    }
    pub(super) fn safari_general_sprite(&mut self,r:&mut Reaction,cmd:&AnimCmd) {
        let name=cmd.args()[0].sym().unwrap();let (tag,projectile)=match name{
            "gSafariBaitSpriteTemplate"=>(BAIT,true),"gSafariRockTemplate"=>(10058,true),"gBasicHitSplatSpriteTemplate"=>(10135,false),_=>panic!("unadmitted Safari template {name}")};
        let t=MoveAnimGfx::shared().template(name).unwrap();let target=self.state.mon_sprites[1];
        let delta=cmd.arg(2)as i16;let delta=if delta>=64{delta-64}else{-delta};
        let mut s=Slot::new(t.w as u8,t.h as u8,self.coord(1,Coord::X2),self.coord(1,Coord::YPictureOffset),(i16::from(self.sprites.slot(target).subpriority)+delta).max(3)as u8);
        s.priority=2;s.semi_transparent=t.blend;s.sheet_start=self.sheet(tag).unwrap();s.tile_num=s.sheet_start;
        s.palette=(4..16).find(|&i|self.state.palette_tags[i]==tag).unwrap()as u8;
        let frames=&t.variants[0];let mut images:Vec<_>=frames.iter().map(|f|ImageCmd::frame(f.off as i16,f.dur as u8)).collect();images.push(ImageCmd::End);s.start_image(images);
        if projectile {
            s.x=self.coord(0,Coord::X)+cmd.arg(3)as i16;s.y=self.coord(0,Coord::Y)+cmd.arg(4)as i16;
            s.data[0]=30;s.data[2]=self.coord(1,Coord::X)+cmd.arg(5)as i16;s.data[4]=self.coord(1,Coord::Y)+cmd.arg(6)as i16;s.data[5]=-32;
            super::capture::init_arc(&mut s);s.callback=SpriteFunction::SafariProjectile(Projectile::Wait);
            let player=self.state.mon_sprites[0];self.sprites.slot_mut(player).callback=SpriteFunction::CapturePlayerInit;
        }else{
            s.x+=cmd.arg(3)as i16;s.y+=cmd.arg(4)as i16;
            s.matrix=Some(self.sprites.alloc_matrix());s.start_affine(t.affine.as_ref().unwrap().variants[cmd.arg(6)as usize].clone(),cmd.arg(6)as usize);
            s.callback=SpriteFunction::SafariAnger;
        }
        let id=self.sprites.create(s);assert!(id<64);if projectile{r.projectile=Some(id);}self.sprites.animate_one(id);r.visual+=1;
    }
    pub fn safari_projectile(&mut self,id:u8,callback:Projectile) {
        let player=self.state.mon_sprites[0];
        match callback {
            Projectile::Wait=>{if self.sprites.slot(player).image.cmd_index()==1{self.sprites.slot_mut(id).callback=SpriteFunction::SafariProjectile(Projectile::Arc);}},
            Projectile::Arc=>{let s=self.sprites.slot_mut(id);if super::capture::arc(s){s.data[0]=0;s.invisible=true;s.callback=SpriteFunction::SafariProjectile(Projectile::Finish);}},
            Projectile::Finish=>{if self.sprites.slot(player).image.ended(){let s=self.sprites.slot_mut(id);s.data[0]=s.data[0].wrapping_add(1);if s.data[0]>0{
                use super::ball::Services;self.start_image_anim(player,0);self.sprites.destroy(id);self.state.reaction.as_mut().unwrap().visual-=1;
            }}},
        }
    }
    pub fn safari_sway(&mut self,task:u8) {
        let mut d=self.tasks.pool.slots[task as usize].data;
        let index=(d[10]as u16).wrapping_add(d[2]as u16);d[10]=index as i16;let wave=index>>8;
        let sine=firered_data::trig::sin_scaled(wave as u8,i32::from(d[1]))as i16;
        let side=self.side(d[5]as u8);let s=self.sprites.slot_mut(d[4]as u8);
        if d[0]==0{s.x2=sine;}else{s.y2=if side==0{sine.abs()}else{-sine.abs()};}
        let crossing=(wave>127&&d[11]==0&&d[12]==1)||(wave<127&&d[11]==1&&d[12]==0);
        if crossing{d[11]^=1;d[12]^=1;d[3]=d[3].wrapping_sub(1);}
        self.tasks.pool.slots[task as usize].data=d;
        if crossing&&d[3]==0{s.x2=0;s.y2=0;self.tasks.pool.destroy(task);self.state.reaction.as_mut().unwrap().visual-=1;}
    }
    pub(super) fn safari_general_sound(&mut self,r:&mut Reaction,cmd:&AnimCmd) {
        let looping=cmd.op()=="loopsewithpan";
        let task=self.create_task(if looping{TaskFunction::SafariLoopSe}else{TaskFunction::SafariWaitSe},1);
        let pan=self.general_panning(cmd.arg(1)as i8);
        let d=&mut self.tasks.pool.slots[task as usize].data;d[0]=cmd.arg(0)as i16;d[1]=i16::from(pan);d[2]=cmd.arg(2)as i16;
        if looping{d[3]=cmd.arg(3)as i16;d[8]=d[2];self.safari_sound_step(task,true);}
        r.sound=r.sound.wrapping_add(1);
    }
    pub fn safari_sound_step(&mut self,task:u8,looping:bool) {
        let d=&mut self.tasks.pool.slots[task as usize].data;let fire;
        if looping{let old=d[8];d[8]=d[8].wrapping_add(1);fire=old>=d[2];}
        else{let old=d[2];d[2]=d[2].wrapping_sub(1);fire=old<=0;}
        if fire{
            let song=d[0]as u16;let pan=d[1]as i8;let done=if looping{d[8]=0;d[3]=d[3].wrapping_sub(1);d[3]==0}else{true};
            self.sfx.play_panned(song,pan);
            if done{self.tasks.pool.destroy(task);let r=self.state.reaction.as_mut().expect("sound outlives immediate command");r.sound=r.sound.wrapping_sub(1);}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use firered_data::{Pokedex,Mon,move_anims::MoveAnimsDb};
    use crate::{field_tasks::{FieldTasks,Function},sfx::SfxBus};
    fn run_tasks(h:&mut Host<'_>){let mut id=h.tasks.pool.first_active();while id<16{let i=id as usize;if h.tasks.pool.slots[i].active{if let Function::Battle(f)=h.tasks.pool.slots[i].function{h.task_callback(id,f);}}id=h.tasks.pool.slots[i].next;}}
    #[test]
    fn both_genders_bait_and_rock_use_shared_tasks_sprites_sound_bg_alpha_and_real_cleanup() {
        let dex=Pokedex::shared();let growth=dex.growth();let player=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"VENONAT",22,&["TACKLE"]);
        for gender in 0..2{for label in ["General_BaitThrow","General_SafariRockThrow"]{
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],gender);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,mons:LiveParty{player:vec![&player],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.seed_post_greeting_single();
            for id in 0..64 {h.sprites.animate_one(id);}let before_matrices=h.sprites.matrix_used;
            let target=h.state.mon_sprites[1];h.sprites.slot_mut(target).priority=0;h.sprites.slot_mut(target).subpriority=7;
            h.state.backgrounds.window_registers=[1,2,3,4];h.sfx.set_bgm_volume(64);
            h.start_safari_general(label,0);assert_eq!(h.sprites.slot(target).priority,2);assert_eq!(h.sprites.slot(target).subpriority,40);assert_eq!(h.state.backgrounds.window_registers,[0;4]);
            let mut saw_bg=false;let mut saw_alpha=false;let mut saw_sway=false;let mut done=false;let mut seen_projectile=false;
            for _ in 0..700 {
                h.sfx.begin_frame();h.cb2_sprites_and_oam();h.palette_tail();run_tasks(&mut h);
                let r=h.state.reaction.as_ref().unwrap();
                seen_projectile|=h.sprites.slots.iter().any(|s|s.in_use&&matches!(s.callback,SpriteFunction::SafariProjectile(_)));
                saw_sway|=h.sprites.slot(target).y2<0;
                saw_alpha|=h.state.backgrounds.bldcnt==0x3f40&&h.state.backgrounds.bldalpha==0x080c;
                if r.monbg_task.is_some(){saw_bg=true;assert!(h.sprites.slot(target).invisible||h.tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::Battle(TaskFunction::SafariMonBgClear)));}
                h.state.backgrounds.vblank_registers();h.sprites.vblank();h.palettes.vblank_transfer();h.state.backgrounds.global_dma_tail();h.sfx.finish_frame();
                if r.monbg_task.is_some()&&h.sprites.slot(target).invisible {
                    let[x,y]=h.state.backgrounds.planes[0].live_scroll;
                    // Every source picture nibble is present in its real BG1
                    // tile/palette location, with transparent zero preserved.
                    for yy in 0..64 {for xx in 0..64 {
                        let raw=h.sprites.image_banks[1][0][(yy/8*8+xx/8)*32+(yy%8)*4+xx%8/2];let q=(raw>>((xx&1)*4))&15;
                        let target_sprite=h.sprites.slot(target);
                        assert_eq!([x,y],[32-target_sprite.x-target_sprite.x2,32-target_sprite.y-target_sprite.y2]);
                        let screen_x=(xx as i16+target_sprite.x+target_sprite.x2-32).rem_euclid(512)as usize;let screen_y=(yy as i16+target_sprite.y+target_sprite.y2-32).rem_euclid(256)as usize;
                        let pixel=h.state.backgrounds.pixel(0,screen_x,screen_y);assert_eq!(pixel,(q!=0).then_some((2,128+usize::from(q))));
                    }}
                }
                if !r.active{done=true;break;}
            }
            assert!(done&&seen_projectile,"{label} gender{gender}");assert_eq!(saw_bg,label=="General_SafariRockThrow");assert_eq!(saw_alpha,saw_bg);assert_eq!(saw_sway,!saw_bg);
            let r=h.state.reaction.as_ref().unwrap();assert_eq!((r.visual,r.sound,r.loaded,r.monbg_task),(0,0,false,None));
            assert!(!h.tasks.pool.slots.iter().any(|t|t.active));assert_eq!(h.sprites.matrix_used,before_matrices);assert!(!h.sprites.slot(target).invisible);assert_eq!(h.sprites.slot(target).y2,0);
            assert_eq!(h.sfx.bgm_volume(),256,"original Cmd_end restores direct BGM track volume");
            assert_eq!([h.state.backgrounds.bldcnt,h.state.backgrounds.bldalpha],[0,0]);assert!(h.state.backgrounds.vram[0x4000..0x6000].iter().all(|&b|b==0));
            for tag in [BAIT,10058,10135]{assert!(h.sheet(tag).is_none());}
        }}
    }
    #[test]
    fn native_projectiles_and_player_image_clock_match_492_original_c_post_init_rows_in_both_sprite_orders() {
        let rows:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/safari-animation-native/trace.jsonl").lines().map(|s|serde_json::from_str(s).unwrap()).filter(|r:&serde_json::Value|r["suite"]=="projectile-player-image").collect();
        let dex=Pokedex::shared();let growth=dex.growth();let mon=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"VENONAT",22,&["TACKLE"]);let mut compared=0;
        for gender in 0..2{for kind in ["bait","rock"]{for order in ["player-first","projectile-first"]{
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],gender);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,mons:LiveParty{player:vec![&mon],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            h.seed_post_greeting_single();let mut player=h.sprites.slot(h.state.mon_sprites[0]).clone();h.sprites.reset();player.x=72;player.y=80;player.matrix=None;player.affine=None;
            if order=="projectile-first"{h.sprites.create(Slot::new(8,8,0,0,0));}
            let player_id=h.sprites.create(player);h.state.mon_sprites[0]=player_id;
            // The literal C host executes BeginAnim before frame0.
            h.sprites.animate_one(player_id);
            if order=="player-first"{h.sprites.create(Slot::new(8,8,0,0,0));}
            let target=h.sprites.create(Slot::new(64,64,176,40,40));h.state.mon_sprites[1]=target;
            let hole=if order=="player-first"{1}else{0};h.sprites.destroy(hole);
            let label=if kind=="bait"{"General_BaitThrow"}else{"General_SafariRockThrow"};h.start_safari_general(label,0);
            let script=h.tasks.pool.first_active();h.tasks.pool.destroy(script);let mut r=h.state.reaction.take().unwrap();h.state.animation_battlers[1]=1;
            h.safari_general_load(if kind=="bait"{BAIT}else{10058});
            if order=="player-first"{h.sprite_callback(player_id);h.sprites.animate_one(player_id);}
            let cmd=MoveAnimsDb::shared().label(label).unwrap().iter().find(|c|c.op()=="createsprite").unwrap();h.safari_general_sprite(&mut r,cmd);let id=r.projectile.unwrap();h.state.reaction=Some(r);
            if order=="projectile-first"{h.sprite_callback(player_id);h.sprites.animate_one(player_id);}
            let case:Vec<_>=rows.iter().filter(|r|r["gender"]==if gender==0{"Red"}else{"Leaf"}&&r["kind"]==kind&&r["sprite_order"]==order&&r["frame"]!=0).collect();
            for (index,row) in case.iter().enumerate(){
                if index!=0{h.cb2_sprites_and_oam();}
                let p=h.sprites.slot(player_id);let e=&row["player"];
                assert_eq!(serde_json::json!([p.x,p.y]),e["xy"],"{row}");assert_eq!(serde_json::json!([p.x2,p.y2]),e["xy2"],"{row}");assert_eq!(serde_json::json!(p.data),e["data"],"{row}");
                assert_eq!(p.image.cmd_index(),e["anim_command"].as_u64().unwrap()as i16);assert_eq!(p.image.native_delay(),e["anim_delay"].as_u64().unwrap()as u8);assert_eq!(u8::from(p.image.ended()),e["anim_ended"].as_u64().unwrap()as u8,"{row}");
                let callback=match p.callback{SpriteFunction::Dummy=>"Idle",SpriteFunction::CapturePlayerInit=>"PlayerThrowInit",SpriteFunction::CapturePlayerUpdate=>"PlayerThrowUpdate",_=>panic!("unexpected trainer callback")};assert_eq!(callback,e["callback"].as_str().unwrap());assert_eq!(p.center_x,e["corner_x"].as_i64().unwrap()as i16);
                let s=h.sprites.slot(id);let e=&row["projectile"];assert_eq!(u8::from(s.in_use),e["in_use"].as_u64().unwrap()as u8);
                if s.in_use{assert_eq!(serde_json::json!([s.x,s.y]),e["xy"]);assert_eq!(serde_json::json!([s.x2,s.y2]),e["xy2"]);assert_eq!(serde_json::json!(s.data),e["data"]);assert_eq!(u8::from(s.invisible),e["hidden"].as_u64().unwrap()as u8);}
                compared+=1;
            }
        }}}// The C fixture has eight additional pre-initializer snapshots.
        // CreateSpriteAndAnimate initializes immediately; 492 rows share the
        // actual post-init callback boundary used by the product.
        assert_eq!(compared,492);
    }
    #[test]
    fn native_sway_matches_all_704_original_c_task_words_and_sprite_offsets() {
        let rows:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/safari-animation-native/trace.jsonl").lines().map(|s|serde_json::from_str(s).unwrap()).filter(|r:&serde_json::Value|r["suite"]=="sway-task").collect();
        let dex=Pokedex::shared();let growth=dex.growth();let mon=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let mut checked=0;
        for actor in 0..4{for role in 0..2{for axis in 0..2{
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],0);let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,mons:LiveParty{player:vec![&mon],enemy:vec![&mon]},growth:&growth,dex_seen:&[],dex_caught:&[]};
            for id in 0..4{assert_eq!(h.sprites.create(Slot::new(8,8,0,0,0)),id);h.state.mon_sprites[id as usize]=id;}
            h.start_safari_general("General_BaitThrow",0);let task=h.tasks.pool.first_active();h.tasks.pool.destroy(task);h.state.animation_battlers[0]=actor;h.state.animation_battlers[1]=actor^1;
            let mut r=h.state.reaction.take().unwrap();let mut cmd=MoveAnimsDb::shared().label("General_BaitThrow").unwrap().iter().find(|c|c.args().first().and_then(|v|v.sym())==Some("AnimTask_SwayMon")).unwrap().clone();
            {let ops=cmd.0.to_mut();ops[3]=firered_data::move_anims::Operand::Num(axis);ops[7]=firered_data::move_anims::Operand::Num(role);}
            h.safari_general_visual(&mut r,"AnimTask_SwayMon",&cmd);h.state.reaction=Some(r);let task=h.tasks.pool.first_active();
            for row in rows.iter().filter(|r|r["actor"]==actor&&r["role"]==role&&r["axis"]==axis){
                if row["frame"]!=0{h.safari_sway(task);}
                let t=&h.tasks.pool.slots[task as usize];assert_eq!(serde_json::json!(t.data),row["data"]);assert_eq!(u8::from(t.active),row["active"].as_u64().unwrap()as u8);
                let s=h.sprites.slot(t.data[4]as u8);assert_eq!(serde_json::json!([s.x2,s.y2]),row["offset"]);checked+=1;
            }
            assert_eq!(h.state.reaction.as_ref().unwrap().visual,0);
        }}}assert_eq!(checked,704);
    }

}
