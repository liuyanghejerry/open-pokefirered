//! Reshow's actual shared OBJ/image/palette resources. Calls from the 21-state
//! source owner, never a post-menu frame threshold or a second Sprite pool.
use super::{assets,ball,ball_host,Host,Opening,PictureRequest,SpriteFunction};
use super::sprites::Slot;
use firered_data::sprite_anims::AnimCmd;
const SUBSTITUTE_FRONT:&[u8;0x800]=include_bytes!("../../../../assets/battle_move_end_native/substitute_front.4bpp");
const SUBSTITUTE_BACK:&[u8;0x800]=include_bytes!("../../../../assets/battle_move_end_native/substitute_back.4bpp");
const SUBSTITUTE_PAL:&[u8;32]=include_bytes!("../../../../assets/battle_move_end_native/substitute.gbapal");
impl Opening {
    /// ResetSpriteData does not erase physical VRAM, image banks, PLTT or
    /// already published OAM. Reshow state2 is the separate real VRAM fill.
    pub fn reshow_reset_sprite_data(&mut self){
        self.sprites.reset_cpu_sprite_data();self.state.sheet_tags.fill(None);
    }
    pub fn reshow_clear_vram(&mut self){self.state.backgrounds.clear_bg_vram();self.sprites.obj_vram.fill(0);}
    pub fn reshow_free_palette_tags(&mut self){self.state.palette_tags.fill(0xffff);}
    pub fn reshow_clear_health_animation_data(&mut self){
        self.state.health.fill(super::Healthbox::default());self.state.animation=super::AnimationData::default();
        self.state.shadow_sprites.fill(0);self.state.low_hp_song.fill(false);
    }
    /// BattleLoad{Player,Opponent}MonSpriteGfx's independent image PID and
    /// palette PID are supplied from the live party/transform producers.
    pub fn reshow_load_picture(&mut self,b:u8,graphics:PictureRequest,palette:PictureRequest,substitute:bool,transformed:bool)->Result<(),String>{
        let i=usize::from(b);let position=usize::from(self.state.positions[i]);
        if position>=4{return Err("native Reshow position outside four image banks".into());}
        if substitute{
            let image=if graphics.side==0{SUBSTITUTE_BACK.as_slice()}else{SUBSTITUTE_FRONT.as_slice()};
            // The original copies frame0 into the remaining three images.
            self.sprites.image_banks[position]=vec![image.to_vec();4];
            let words:Vec<_>=SUBSTITUTE_PAL.chunks_exact(2).map(|v|u16::from_le_bytes([v[0],v[1]])).collect();
            self.palettes.load(256+i*16,&words);
        }else{
            let icons=self.state.icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared());
            let mut image=assets::mon_with_icons(&graphics,icons);let colors=assets::mon_with_icons(&palette,icons).palette;
            // BattleLoadPlayerMonSpriteGfx -> DuplicateDeoxysTiles copies
            // FireRed's second back frame to frame0. Transform explicitly
            // calls the DontHandleDeoxys loader and retains the normal back.
            if graphics.side==0 && !transformed && !self.state.flags.multi()
                && icons.graphics_source(&graphics.species_name)=="DEOXYS"
                && icons.battle_override(&graphics.species_name,true).is_none() {
                image.frames[0]=image.frames.get(1).expect("original Deoxys back frame1").clone();
            }
            if self.state.forms[i]!=0&&image.frames.len()<=usize::from(self.state.forms[i]){return Err("Reshow needs actual form-indexed image bank; no fabricated frame completion".into());}
            self.sprites.image_banks[position]=image.frames;self.palettes.load(256+i*16,&colors);
            self.palettes.load(128+i*16,&colors);
            if transformed{
                self.palettes.blend(256+i*16,16,6,0x7fff);
                let pink=self.palettes.faded[256+i*16..272+i*16].to_vec();
                self.palettes.unfaded[256+i*16..272+i*16].copy_from_slice(&pink);
            }
        }
        self.state.transform_species[i]=if transformed{graphics.species}else{0};self.state.behind_substitute[i]=substitute;
        self.state.pictures[i]=Some(graphics);Ok(())
    }
    /// Source CreateBattlerSprite's Mon branch. Caller chooses its Y by the
    /// original Ghost/Substitute/default precedence before entering here.
    pub fn reshow_create_battler(&mut self,b:u8,party_species:u16,party_hp:u16,x:i16,y:i16)->Result<(),String>{
        if b>=self.state.battler_count{return Ok(());}
        if party_hp==0{return Ok(());}
        let i=usize::from(b);let position=self.state.positions[i];let subpriority=match position{0=>30,2=>20,1=>40,_=>50};
        let mut s=Slot::new(64,64,x,y,subpriority);s.using_sheet=false;s.frame_bytes=0x800;
        s.image_bank=Some(position);s.palette=b;s.priority=2;s.matrix=Some(self.sprites.alloc_matrix());
        s.start_affine(ball_host::affine(ball::Affine::MonNormal),0);
        let id=self.sprites.create(s);self.state.mon_sprites[i]=id;
        // CreateSprite failure returns legal dummy64; subsequent source writes
        // still target it, but it never participates in AnimateSprites/OAM.
        let s=self.sprites.slot_mut(id);s.palette=b;s.callback=SpriteFunction::Dummy;
        s.data[0]=i16::from(b);s.data[2]=party_species as i16;
        s.start_image(vec![AnimCmd::frame(i16::from(self.state.forms[i]),1),AnimCmd::End]);
        s.invisible=self.state.battler_invisible[i];Ok(())
    }
}
impl Host<'_>{
    pub fn reshow_create_healthbox_from(&mut self,b:u8,mon:&firered_data::Mon)->Result<(),String>{
        self.reshow_create_healthbox(b)?;
        self.update_healthbox_from(b,mon);
        Ok(())
    }
    pub fn reshow_battler_coords(&self,b:u8,substitute:bool)->(i16,i16){
        let x=self.coord(b,ball::Coord::X2);
        let y=if substitute{self.coord(b,ball::Coord::Y)+if self.side(b)==0{17}else{16}}
            else{self.coord(b,ball::Coord::DefaultY)};
        (x,y)
    }
    pub fn reshow_create_healthbox(&mut self,b:u8)->Result<(),String>{
        if b>=self.state.battler_count{return Ok(());}
        if self.state.flags.0&0x200!=0&&b==0{return Ok(());}
        if self.state.flags.safari(){return Err("Reshow Safari healthbox constructor not admitted by this ordinary-single bridge".into());}
        self.create_healthbox(b);self.show_healthbox(b);self.update_healthbox(b);
        if self.mon(self.party_mon(b)).hp==0{
            let id=self.state.healthbox_sprites[usize::from(b)];let other=self.sprites.slot(id).affine_param as u8;let bar=self.sprites.slot(id).data[5]as u8;
            for id in[id,other,bar]{self.sprites.slot_mut(id).invisible=true;}
        }Ok(())
    }
    pub fn reshow_shadows(&mut self)->Result<(),String>{
        for b in 0..self.state.battler_count{if self.side(b)!=0{self.create_enemy_shadow(b);self.set_shadow(b);}}
        Ok(())
    }
}
