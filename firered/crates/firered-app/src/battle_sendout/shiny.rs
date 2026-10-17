//! Actual native shiny tasks and children, sharing the Game task pool and OBJ.
use super::{assets,Host,SpriteFunction,TaskFunction};
use super::sprites::Slot;
impl Host<'_> {
    pub fn try_shiny(&mut self,b:u8) {
        self.state.health[usize::from(b)].tried_shiny=true;
        let m=self.mon(self.party_mon(b));let(ot,pid)=(m.ot_id,m.personality);
        let present=b<self.state.battler_count&&!self.state.absent[usize::from(b)];
        let id=self.state.mon_sprites[usize::from(b)];
        let visible=present&&(!self.state.battler_invisible[usize::from(b)]||!self.sprites.slot(id).invisible);
        if visible&&((ot>>16)^(ot&0xffff)^(pid>>16)^(pid&0xffff))<8 {
            if self.sheet(10233).is_none(){self.load_tagged_sheet(10233,assets::art("gold_stars"));self.load_palette(10233,&assets::palette("gold_stars"));}
            let first=self.create_task(TaskFunction::ShinySpawn,10);let second=self.create_task(TaskFunction::ShinySpawn,10);
            self.tasks.pool.slots[usize::from(first)].data[0]=i16::from(b);
            self.tasks.pool.slots[usize::from(second)].data[0]=i16::from(b);
            self.tasks.pool.slots[usize::from(first)].data[1]=0;self.tasks.pool.slots[usize::from(second)].data[1]=1;
        }else{self.state.health[usize::from(b)].finished_shiny=true;}
    }
    pub fn shiny_task(&mut self,id:u8) {
        let data=self.tasks.pool.slots[usize::from(id)].data;
        if data[13]<60{self.tasks.pool.slots[usize::from(id)].data[13]=data[13].wrapping_add(1);return;}
        if self.state.animation.num_ball_particles!=0{return;}
        self.tasks.pool.slots[usize::from(id)].data[10]=data[10].wrapping_add(1);
        if data[10]&3!=0{return;}
        let b=data[0]as u8;let x=self.coord(b,super::ball::Coord::X);let y=self.coord(b,super::ball::Coord::Y);
        let size=if data[11]==0{16}else{8};let mut s=Slot::new(size,size,x,y,5);
        s.sheet_start=self.sheet(10233).unwrap();s.tile_num=s.sheet_start;
        s.palette=(4..16).find(|&i|self.state.palette_tags[i]==10233).expect("native star palette")as u8;s.priority=2;
        if data[11]!=0{s.tile_num=s.tile_num.wrapping_add(if data[11]<4{4}else{5})&0x3ff;}
        // Dummy END table preserves manual tile+4/+5; no WishStar or MiniStar
        // callback executes at CreateSprite, and no Random is consumed here.
        s.callback=if data[1]==0{SpriteFunction::ShinyOrbit}else{SpriteFunction::ShinyDiagonal};
        s.data[0]=i16::from(id);
        if data[1]!=0 {
            s.x2=-32;s.y2=32;s.invisible=true;
            if data[11]==0{self.sfx.play_panned(95,if self.side(b)==0{-64}else{63});}
        }
        let sprite=self.sprites.create(s);
        let live=&mut self.tasks.pool.slots[usize::from(id)].data;
        live[11]=live[11].wrapping_add(1);
        if sprite!=64{live[12]=live[12].wrapping_add(1);}
        if live[11]==5{self.set_task_function(id,TaskFunction::ShinyWaitChildren);}
    }
    pub fn shiny_wait(&mut self,id:u8) {
        let data=self.tasks.pool.slots[usize::from(id)].data;
        if data[12]==0 {
            if data[1]==1{self.state.health[usize::from(data[0]as u8)].finished_shiny=true;}
            self.tasks.pool.destroy(id);
        }
    }
    pub fn shiny_sprite(&mut self,id:u8) {
        let data=self.sprites.slot(id).data;
        match self.sprites.slot(id).callback {
            SpriteFunction::ShinyOrbit=>{
                let s=self.sprites.slot_mut(id);s.x2=firered_data::trig::sin_scaled(data[1]as u8,24)as i16;
                s.y2=firered_data::trig::cos_scaled(data[1]as u8,24)as i16;s.data[1]=data[1].wrapping_add(12);
                if s.data[1]>255{self.destroy_star(id,data[0]as u8);}
            }
            SpriteFunction::ShinyDiagonal=>{
                let s=self.sprites.slot_mut(id);
                if data[1]<4{s.data[1]=data[1].wrapping_add(1);}
                else{s.invisible=false;s.x2=s.x2.wrapping_add(5);s.y2=s.y2.wrapping_sub(5);if s.x2>32{self.destroy_star(id,data[0]as u8);}}
            }
            _=>unreachable!("non-shiny sprite callback"),
        }
    }
    fn destroy_star(&mut self,sprite:u8,parent:u8) {
        let data=&mut self.tasks.pool.slots[usize::from(parent)].data;data[12]=data[12].wrapping_sub(1);
        self.sprites.free_matrix(sprite);self.sprites.destroy(sprite);
    }
}
