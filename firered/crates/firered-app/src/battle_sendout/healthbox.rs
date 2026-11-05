//! Actual healthbox OBJ sheets, linked sprite IDs and dynamic 4bpp writes.
//! The numeric doubles mode is retained across replacement handoffs.
use super::{assets,Controller,Host,SpriteFunction};
use super::sprites::{Slot,Subsprite};
use firered_data::font::{SmallFont,LatinFont,LV_GLYPH};

fn write_pixel(bytes:&mut[u8],x:usize,y:usize,value:u8) {
    if x>=64||y>=16{return;}
    let at=(y/8*8+x/8)*32+(y%8)*4+(x%8)/2;let shift=(x&1)*4;
    bytes[at]=(bytes[at]&!(15<<shift))|((value&15)<<shift);
}

#[cfg(test)]
#[path = "healthbar_tests.rs"]
mod tests;
fn window(codes:&[(u16,u8)],x:usize,y:usize)->Vec<u8> {
    let mut out=vec![0x22;512];let mut pen=x;
    for &(code,fg) in codes {
        let width=SmallFont::width(code);
        for yy in 0..16 {for xx in 0..width {
            let value=match SmallFont::shade(code,xx,yy){1=>fg,2=>3,_=>2};
            write_pixel(&mut out,pen+xx,y+yy,value);
        }}pen+=width;
    }out
}
fn codes(text:&str,fg:u8)->Vec<(u16,u8)> {LatinFont::expand_codes(text).into_iter().map(|q|(q,fg)).collect()}
impl Host<'_> {
    /// Player/OpponentHandleHealthBarUpdate reads the party at command time.
    /// The HP data command follows completion; these callbacks only write OBJ.
    pub fn command_health_bar(&mut self, b: u8, damage: i16) {
        let mon = self.mon(self.party_mon(b));
        let old = if damage == 0x7fff { 0 } else { mon.hp };
        let target = (i32::from(old) - i32::from(damage)).clamp(0, i32::from(mon.max_hp)) as u16;
        let max = mon.max_hp;
        self.state.hp_bars[usize::from(b)] = Some(crate::hp_bar::HpBar::new(max, old, target));
        if damage == 0x7fff && self.side(b) == 0 { self.write_current_hp(b, 0, max); }
        self.state.controllers[usize::from(b)] = Controller::HpBarStep;
    }

    /// A child script can own its bar while replacement keeps the OBJ pool.
    /// Publish that owner's existing position without advancing it again.
    pub(crate) fn update_child_health_bar(&mut self, b: u8, pixels: u16, shown: u16, max: u16) {
        if !self.state.hp_numbers_no_bars[usize::from(b)] {
            self.write_hp_pixels(b, usize::from(pixels));
        }
        self.write_current_hp(b, shown, max);
    }

    pub(super) fn step_health_bar(&mut self, b: u8) {
        let bar = self.state.hp_bars[usize::from(b)].as_mut().expect("health bar command");
        let done = bar.tick();
        let (pixels, shown, max) = (usize::from(bar.pixels()), bar.shown, bar.max);
        // MoveBattleBar paints the Q8 position, not the rounded HP number.
        if !self.state.hp_numbers_no_bars[usize::from(b)] {
            self.write_hp_pixels(b, pixels);
        }
        self.show_healthbox(b);
        if !done { self.write_current_hp(b, shown, max); }
        else {
            if self.side(b) == 0 { self.low_hp_music(b); }
            self.state.hp_bars[usize::from(b)] = None;
            self.buffer_exec_completed(b);
        }
    }

    fn write_current_hp(&mut self, b: u8, hp: u16, max: u16) {
        if self.side(b) != 0 { return; }
        if self.state.flags.double() {
            if self.state.hp_numbers_no_bars[usize::from(b)] { self.write_double_hp_numbers(b, hp, max); }
        } else {
            let id = self.state.healthbox_sprites[usize::from(b)];
            let base = usize::from(self.sprites.slot(id).tile_num) * 32;
            let current = window(&codes(&format!("{hp:>3}/"), 1), 4, 5);
            self.text_into_healthbox(base + 0x2e0, &current, 1);
            self.text_into_healthbox(base + 0xa00, &current[0x20..], 2);
        }
    }

    fn write_hp_pixels(&mut self, b: u8, pixels: usize) {
        let main = self.state.healthbox_sprites[usize::from(b)];
        let bar = self.sprites.slot(main).data[5] as u8;
        let base = usize::from(self.sprites.slot(bar).tile_num) * 32;
        let element = if pixels > 24 { 3 } else if pixels > 9 { 47 } else { 56 };
        for i in 0..6 {
            self.interface_tile(element + pixels.saturating_sub(i * 8).min(8), base + (2 + i) * 32, 1);
        }
    }

    fn obj_copy(&mut self,offset:usize,bytes:&[u8]) {self.sprites.obj_vram[offset..offset+bytes.len()].copy_from_slice(bytes);}
    fn interface_tile(&mut self,id:usize,dest:usize,count:usize) {
        self.obj_copy(dest,&assets::art("interface/healthbox_elements")[id*32..(id+count)*32]);
    }
    fn text_into_healthbox(&mut self,dest:usize,source:&[u8],width:usize) {
        self.obj_copy(dest+256,&source[256..256+width*32]);
        for tile in 0..width {self.obj_copy(dest+tile*32+20,&source[tile*32+20..tile*32+32]);}
    }
    pub fn create_healthbox(&mut self,b:u8) {
        self.create_healthbox_unpositioned(b);
        self.init_healthbox_coords(b);
    }
    pub(super) fn create_healthbox_unpositioned(&mut self,b:u8) {
        let player=self.side(b)==0;
        let tile=self.state.healthbox_tiles[usize::from(b)].expect("native healthbox graphics load precedes Sprite creation").0;
        let mut main=Slot::new(64,32,240,160,1);main.priority=1;main.palette=self.state.healthbox_palette;
        main.tile_num=tile;main.sheet_start=tile;main.invisible=true;
        // Native changes OAM shape after creation without recalculating center.
        if player&&!self.state.flags.double() {main.width=64;main.height=64;}
        let main_id=self.sprites.create(main.clone());
        let mut other=main;
        other.tile_num=tile.wrapping_add(if player&&!self.state.flags.double(){64}else{32});
        other.callback=SpriteFunction::HealthboxOtherFollow;other.data[5]=i16::from(main_id);
        let other_id=self.sprites.create_at_end(other);
        let healthbar=if self.state.flags.safari()&&player {None}else {
            let tile=self.state.healthbar_tiles[usize::from(b)].expect("native healthbar graphics preloaded");
            let mut bar=Slot::new(32,8,140,60,0);bar.tile_num=tile;bar.sheet_start=tile;
            bar.palette=self.state.healthbar_palette;bar.priority=1;bar.invisible=true;
            bar.callback=SpriteFunction::HealthbarFollow;bar.data[5]=i16::from(main_id);
            bar.data[6]=if !player{2}else if self.state.flags.double(){1}else{0};
            bar.subsprite_ignore_priority=true;
            bar.subsprites=vec![Subsprite{x:-16,y:0,width:32,height:8,tile_offset:0,priority:1},
                Subsprite{x:16,y:0,width:32,height:8,tile_offset:4,priority:1}];
            if !player{bar.subsprites.push(Subsprite{x:-32,y:0,width:8,height:8,tile_offset:8,priority:1});}
            self.interface_tile(1,usize::from(tile)*32,2);
            Some(self.sprites.create_at_end(bar))
        };
        let s=self.sprites.slot_mut(main_id);s.affine_param=u16::from(other_id);
        // Safari never reads data5 through ordinary SetHealthboxSpriteVisible.
        if let Some(bar)=healthbar {s.data[5]=i16::from(bar);}
        s.data[6]=i16::from(b);
        self.state.healthbox_sprites[usize::from(b)]=main_id;
    }
    pub(super) fn init_healthbox_coords(&mut self,b:u8) {
        let position=self.position(b);let player=self.side(b)==0;
        let(x,y)=if !self.state.flags.double(){if player{(158,88)}else{(44,30)}}
            else{[(159,75),(44,19),(171,100),(32,44)][usize::from(position)]};
        let id=self.state.healthbox_sprites[usize::from(b)];
        let s=self.sprites.slot_mut(id);s.x=x;s.y=y;
    }
    pub fn start_healthbox_slide(&mut self,b:u8) {
        let id=self.state.healthbox_sprites[usize::from(b)];let opponent=self.side(b)!=0;
        let s=self.sprites.slot_mut(id);s.data[0]=if opponent{-5}else{5};s.data[1]=0;
        s.x2=if opponent{-115}else{115};s.y2=0;s.callback=SpriteFunction::HealthboxSlide;
        let linked=s.data[5]as u8;
        self.sprite_callback(linked);
        if self.position(b)==2 {self.sprites.slot_mut(id).callback=SpriteFunction::HealthboxDelay;}
    }
    pub fn healthbox_sprite_callback(&mut self,id:u8) {
        match self.sprites.slot(id).callback {
            SpriteFunction::HealthboxSlide=>{
                let s=self.sprites.slot_mut(id);s.x2=s.x2.wrapping_sub(s.data[0]);s.y2=s.y2.wrapping_sub(s.data[1]);
                if s.x2==0&&s.y2==0{s.callback=SpriteFunction::Dummy;}
            }
            SpriteFunction::HealthboxDelay=>{
                let s=self.sprites.slot_mut(id);s.data[1]=s.data[1].wrapping_add(1);
                if s.data[1]==20{s.data[1]=0;s.callback=SpriteFunction::HealthboxSlide;}
            }
            SpriteFunction::HealthbarFollow|SpriteFunction::HealthboxOtherFollow=>{
                let parent=self.sprites.slot(id).data[5]as u8;let p=self.sprites.slot(parent);
                let(x,y,x2,y2)=(p.x,p.y,p.x2,p.y2);let s=self.sprites.slot_mut(id);
                s.x=x.wrapping_add(if s.callback==SpriteFunction::HealthboxOtherFollow{64}else if matches!(s.data[6],0|1){16}else{8});
                s.y=y;s.x2=x2;s.y2=y2;
            }
            _=>unreachable!("non-healthbox sprite callback"),
        }
    }
    pub fn show_healthbox(&mut self,b:u8) {
        let id=self.state.healthbox_sprites[usize::from(b)];
        let other=self.sprites.slot(id).affine_param as u8;let bar=self.sprites.slot(id).data[5]as u8;
        self.sprites.slot_mut(id).invisible=false;self.sprites.slot_mut(other).invisible=false;
        if !self.state.flags.safari()||self.side(b)!=0{self.sprites.slot_mut(bar).invisible=false;}
    }
    pub fn update_healthbox(&mut self,b:u8) {
        // A controller writes the current party data once; it does not retain
        // a copied Mon as a later callback's HP or completion source.
        let mon=self.mon(self.party_mon(b)).clone();
        self.update_healthbox_from(b,&mon);
    }
    pub(crate) fn update_healthbox_from(&mut self,b:u8,mon:&firered_data::Mon) {
        let id=self.state.healthbox_sprites[usize::from(b)];
        let base=usize::from(self.sprites.slot(id).tile_num)*32;let player=self.side(b)==0;
        if self.state.flags.safari()&&player {self.update_safari_healthbox(id);return;}
        let(level,hp,max_hp,exp,species)=(mon.level,mon.hp,mon.max_hp,mon.exp,mon.species.clone());
        let ghost=self.healthbox_ghost_identity(b);
        let mut nickname=if ghost {"GHOST".to_string()}else{mon.display_name().to_string()};let gender=mon.gender();
        use firered_data::StatusCondition::*;
        let status=match mon.status {Some(Poison)=>8,Some(Burn)=>16,Some(Freeze)=>32,Some(Paralysis)=>64,Some(Sleep(n))=>u32::from(n&7),_=>0};
        // Native StringGet_Nickname enforces the ten-character Pokemon name.
        nickname=nickname.chars().take(10).collect();
        let mut name=codes(&nickname,1);
        if !(matches!(species.as_str(),"NIDORAN_F"|"NIDORAN_M")&&nickname==firered_data::pokedex::species_display_name(&species))
            && !ghost {
            use firered_data::pokedex::Gender;
            match gender {Gender::Male=>name.extend(codes("♂",11)),Gender::Female=>name.extend(codes("♀",10)),_=>{}}
        }
        let win=window(&name,0,3);
        if player {
            self.text_into_healthbox(base+0x40,&win,6);
            self.text_into_healthbox(base+if self.state.flags.double(){0x400}else{0x800},&win[0xc0..],1);
        }else{self.text_into_healthbox(base+0x20,&win,7);}
        let number=level.to_string();let mut level_codes=vec![(LV_GLYPH,1)];level_codes.extend(codes(&number,1));
        let win=window(&level_codes,5*(3-number.len()),3);
        self.text_into_healthbox(base+if player{if self.state.flags.double(){0x420}else{0x820}}else{0x400},&win,3);
        if player&&!self.state.flags.double() {
            let max=window(&codes(&format!("{max_hp:>3}"),1),0,5);self.text_into_healthbox(base+0xa40,&max,2);
            let current=window(&codes(&format!("{hp:>3}/"),1),4,5);self.text_into_healthbox(base+0x2e0,&current,1);
            self.text_into_healthbox(base+0xa00,&current[0x20..],2);
        }
        self.write_bar(b,u32::from(hp),u32::from(max_hp),false);
        if player&&!self.state.flags.double() {
            let start=self.growth.exp_for_level(&species,level);
            let end=self.growth.exp_for_level(&species,level.saturating_add(1));
            self.write_bar(b,if level==100{0}else{exp.wrapping_sub(start)},end.wrapping_sub(start),true);
        }
        self.write_status(b,status);
        if player&&self.state.flags.double()&&self.state.hp_numbers_no_bars[usize::from(b)] {
            self.write_double_hp_numbers(b,hp,max_hp);
        }
    }
    fn write_double_hp_numbers(&mut self,b:u8,hp:u16,max:u16) {
        let main=self.state.healthbox_sprites[usize::from(b)];
        let bar=self.sprites.slot(main).data[5]as u8;
        let base=usize::from(self.sprites.slot(bar).tile_num)*32;
        self.sprites.obj_vram[base..base+256].fill(0);
        let font=include_bytes!("../../../../assets/font/battle_bold_hp.bin");
        for (slot,ch) in format!("{hp:>3}/{max:>3}").chars().enumerate() {
            let glyph=if ch==' ' {0}else if ch=='/' {11}else{ch.to_digit(10).unwrap()as usize+1};
            for y in 0..8 {for x in 0..8 {
                let shade=font[glyph*64+y*8+x];let color=if shade==0{0}else if shade==1{1}else{3};
                self.sprites.obj_vram[base+(slot+1)*32+y*4+x/2]|=color<<((x&1)*4);
            }}
        }
        let corner=(usize::from(self.sprites.slot(main).tile_num)+52)*32;
        self.interface_tile(116,corner,1);
    }
    fn write_bar(&mut self,b:u8,current:u32,max:u32,exp:bool) {
        let id=self.state.healthbox_sprites[usize::from(b)];let main=usize::from(self.sprites.slot(id).tile_num);
        let bar=self.sprites.slot(id).data[5]as u8;let tile=usize::from(self.sprites.slot(bar).tile_num);
        let n=if exp{8}else{6};let total=n*8;
        let pixels=if max==0 {0}else{((u64::from(current)*total as u64)/u64::from(max))as usize};
        let pixels=if pixels==0&&current>0{1}else{pixels};
        let element=if exp{12}else if pixels>24{3}else if pixels>9{47}else{56};
        for i in 0..n {
            let fill=pixels.saturating_sub(i*8).min(8);
            let dest=if exp {if i<4{(main+36+i)*32}else{0xb80+(main+i)*32}}
                else{(tile+2+i)*32};
            self.interface_tile(element+fill,dest,1);
        }
    }
    pub(crate) fn update_status_icon(&mut self, b: u8, status: Option<firered_data::StatusCondition>) {
        use firered_data::StatusCondition::*;
        let status = match status {
            Some(Poison) => 8, Some(Burn) => 16, Some(Freeze) => 32,
            Some(Paralysis) => 64, Some(Sleep(n)) => u32::from(n & 7), _ => 0,
        };
        self.write_status(b, status);
    }
    fn write_status(&mut self,b:u8,status:u32) {
        let id=self.state.healthbox_sprites[usize::from(b)];let base=usize::from(self.sprites.slot(id).tile_num);
        let bar=self.sprites.slot(id).data[5]as u8;let bar_tile=usize::from(self.sprites.slot(bar).tile_num);
        let adder=if self.side(b)!=0{17}else if self.state.flags.double(){18}else{26};
        let status_index=if status&7!=0{Some((27,20|(20<<5)|(17<<10)))}
            else if status&0x88!=0{Some((21,24|(12<<5)|(24<<10)))}
            else if status&0x10!=0{Some((33,28|(14<<5)|(10<<10)))}
            else if status&0x20!=0{Some((30,17|(22<<5)|(28<<10)))}
            else if status&0x40!=0{Some((24,23|(23<<5)|(3<<10)))}else{None};
        if let Some((element,color))=status_index {
            let first=if b==0{element}else{element+50+usize::from(b-1)*15};
            self.interface_tile(first,(base+adder)*32,3);
            let p=256+usize::from(self.sprites.slot(id).palette)*16+usize::from(b)+12;
            self.palettes.load(p,&[color]);self.palettes.published[p]=self.palettes.unfaded[p];
            if self.state.flags.double()||self.side(b)!=0 {
                self.interface_tile(0,bar_tile*32,1);self.interface_tile(65,(bar_tile+1)*32,1);
            }
        }else{
            for i in 0..3{self.interface_tile(39,(base+adder+i)*32,1);}
            self.interface_tile(1,bar_tile*32,2);
        }
        let caught=self.valid_caught(b)&&!self.state.flags.trainer()&&self.side(b)!=0
            && !self.healthbox_ghost_identity(b)&&self.state.flags.0&(0x1000|0x200|0x800)==0&&status_index.is_none();
        if caught {self.interface_tile(70,(bar_tile+8)*32,1);}
        else if self.side(b)!=0 {self.obj_copy((bar_tile+8)*32,&[0;32]);}
    }
    fn update_safari_healthbox(&mut self,id:u8) {
        let base=usize::from(self.sprites.slot(id).tile_num)*32;
        let win=window(&codes("SAFARI BALLS",1),0,3);
        self.text_into_healthbox(base+0x40,&win,6);self.text_into_healthbox(base+0x800,&win[0xc0..],2);
        self.write_safari_balls_text(id);
    }
    fn healthbox_ghost_identity(&self,b:u8)->bool {
        self.side(b)!=0&&self.state.flags.ghost()
            &&self.state.pictures[usize::from(b)].as_ref().is_none_or(|p|p.kind==super::PictureKind::Ghost)
    }
    pub fn update_safari_balls_text(&mut self,b:u8) {
        self.write_safari_balls_text(self.state.healthbox_sprites[usize::from(b)]);
    }
    fn write_safari_balls_text(&mut self,id:u8) {
        let base=usize::from(self.sprites.slot(id).tile_num)*32;
        let value=format!("Left: {}",self.state.safari_balls);
        let chars=codes(&value,1);let width=chars.iter().map(|(c,_)|SmallFont::width(*c)).sum::<usize>();
        let win=window(&chars,47usize.saturating_sub(width),3);
        self.obj_copy(base+0x2c0,&win[..64]);self.obj_copy(base+0x2c0+256,&win[256..320]);
        self.obj_copy(base+0xa00,&win[0x40..0xc0]);self.obj_copy(base+0xa00+256,&win[0x140..0x1c0]);
    }
}

// BattleLoadAllHealthBoxesGfx is shared by initial entry and reshow.
impl Host<'_> {
    pub fn load_healthbox_graphics_step(&mut self,step:u8)->Result<bool,String>{
        if step==0{return Ok(false);}
        if step==1{
            self.state.healthbox_palette=self.load_palette(55039,&assets::palette("interface/healthbox"));
            self.state.healthbar_palette=self.load_palette(55044,&assets::palette("interface/healthbar"));return Ok(false);
        }
        let double=self.state.flags.double();
        if !double{
            match step{
                2=>{let safari=self.state.flags.safari();let tag=if safari{55051}else{55039};let key=if safari{"interface/healthbox_safari"}else{"interface/healthbox_singles_player"};
                    let start=self.load_tagged_sheet_reserved(tag,assets::art(key),0x1000);self.state.healthbox_tiles[0]=Some((start,128));},
                3=>{let start=self.load_tagged_sheet_reserved(55041,assets::art("interface/healthbox_singles_opponent"),0x1000);self.state.healthbox_tiles[1]=Some((start,128));},
                4|5=>self.load_healthbar_graphics(step-4),_=>return Ok(true),
            }
        }else{
            match step{
                2..=5=>{
                    let b=[0u8,2,1,3][usize::from(step-2)];let player=self.side(b)==0;
                    let tag=[55039u16,55041,55040,55042][usize::from(b)];
                    let key=if player{"interface/healthbox_doubles_player"}else{"interface/healthbox_doubles_opponent"};
                    let start=self.load_tagged_sheet_reserved(tag,assets::art(key),0x800);self.state.healthbox_tiles[usize::from(b)]=Some((start,64));
                },
                6..=9=>self.load_healthbar_graphics(step-6),_=>return Ok(true),
            }
        }Ok(false)
    }
    fn load_healthbar_graphics(&mut self,b:u8){
        let position=self.position(b);let size=if position&1!=0{0x120}else{0x100};
        // gBlankGfxCompressed whole source/ROM-qualified payload is all zero;
        // LoadSpriteSheet copies declared .size, not all decompressed2048B.
        let start=self.load_tagged_sheet(55044+u16::from(position),&vec![0;size]);self.state.healthbar_tiles[usize::from(b)]=Some(start);
    }
}
