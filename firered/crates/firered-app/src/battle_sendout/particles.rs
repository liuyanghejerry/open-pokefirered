//! WIP unregistered host implementation. Every task/sprite word below is the
//! actual Game-owned pool word; no particle age evaluator or count surrogate.
use super::{Host, SpriteFunction, TaskFunction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {Poke,Great,Safari,Ultra,Master,Dive,Repeat,Timer,Premier}
pub const PATTERN: [Pattern;12] = [Pattern::Poke,Pattern::Great,Pattern::Safari,
    Pattern::Ultra,Pattern::Master,Pattern::Safari,Pattern::Dive,Pattern::Ultra,
    Pattern::Repeat,Pattern::Timer,Pattern::Great,Pattern::Premier];
pub const ANIMATION: [u8;12] = [0,0,0,5,1,2,2,3,5,5,4,4];

impl Host<'_> {
    pub fn animate_ball_open_particles(&mut self,x:u8,y:u8,priority:u8,subpriority:u8,ball:u8)->u8 {
        self.load_particle_gfx(ball);
        let task=self.create_task(TaskFunction::Particles(PATTERN[usize::from(ball)]),5);
        let data=&mut self.tasks.pool.slots[usize::from(task)].data;
        data[1]=i16::from(x);data[2]=i16::from(y);data[3]=i16::from(priority);
        data[4]=i16::from(subpriority);data[15]=i16::from(ball);
        // Synchronous PlaySE belongs to this sprite callback, before printer.
        self.sfx.play(firered_data::sfx::SE_BALL_OPEN);task
    }
    fn create_particle_from_task(&mut self,task:u8,callback:SpriteFunction)->u8 {
        let data=self.tasks.pool.slots[usize::from(task)].data;
        let ball=data[15] as u8;
        let sprite=self.create_particle_sprite(ball,data[1] as u8,data[2] as u8,data[4] as u8);
        if sprite!=64 {
            self.state.animation.num_ball_particles=self.state.animation.num_ball_particles.wrapping_add(1);
            self.start_particle_image(sprite,ANIMATION[usize::from(ball)]);
            let slot=self.sprites.slot_mut(sprite);
            slot.callback=callback;slot.priority=data[3] as u8;
        }
        sprite
    }
    pub fn particle_task(&mut self,task:u8,pattern:Pattern) {
        match pattern {
            Pattern::Poke=>{
                let count=self.tasks.pool.slots[usize::from(task)].data[0];
                if count<16 {
                    let sprite=self.create_particle_from_task(task,SpriteFunction::ParticlePokeDelay);
                    if sprite!=64 {
                        let mut index=count as u8;if index>=8 {index-=8;}
                        self.sprites.slot_mut(sprite).data[0]=i16::from(index)*32;
                    }
                    if count==15 {self.tasks.pool.destroy(task);return;}
                }
                let data=&mut self.tasks.pool.slots[usize::from(task)].data;
                data[0]=data[0].wrapping_add(1);
            }
            Pattern::Great=>{
                let delay=self.tasks.pool.slots[usize::from(task)].data[7];
                if delay!=0 {self.tasks.pool.slots[usize::from(task)].data[7]=delay.wrapping_sub(1);}
                else {
                    for index in 0..8 {
                        let sprite=self.create_particle_from_task(task,SpriteFunction::ParticleFan);
                        if sprite!=64 {let slot=self.sprites.slot_mut(sprite);slot.data[0]=index*32;slot.data[4]=8;slot.data[5]=2;slot.data[6]=2;}
                    }
                    let data=&mut self.tasks.pool.slots[usize::from(task)].data;
                    data[7]=8;data[0]=data[0].wrapping_add(1);
                    if data[0]==2 {self.tasks.pool.destroy(task);}
                }
            }
            Pattern::Timer|Pattern::Dive|Pattern::Safari|Pattern::Ultra=>{
                let (count,angle,rotation,x_delta,y_delta)=match pattern {
                    Pattern::Timer=>(8,32,10,2,1),Pattern::Dive=>(8,32,10,1,2),
                    Pattern::Safari=>(8,32,4,1,1),Pattern::Ultra=>(10,25,5,1,1),_=>unreachable!(),
                };
                for index in 0..count {
                    let sprite=self.create_particle_from_task(task,SpriteFunction::ParticleFan);
                    if sprite!=64 {let slot=self.sprites.slot_mut(sprite);slot.data[0]=index*angle;slot.data[4]=rotation;slot.data[5]=x_delta;slot.data[6]=y_delta;}
                }
                self.tasks.pool.destroy(task);
            }
            Pattern::Master=>{
                for row in 0..2 {for index in 0..8 {
                    let sprite=self.create_particle_from_task(task,SpriteFunction::ParticleFan);
                    if sprite!=64 {let slot=self.sprites.slot_mut(sprite);slot.data[0]=index*32;slot.data[4]=8;
                        slot.data[5]=if row==0 {2}else{1};slot.data[6]=if row==0 {1}else{2};}
                }}
                self.tasks.pool.destroy(task);
            }
            Pattern::Repeat|Pattern::Premier=>{
                let (count,angle,callback)=if pattern==Pattern::Repeat {(12,21,SpriteFunction::ParticleRepeat)}else{(8,32,SpriteFunction::ParticlePremier)};
                for index in 0..count {
                    let sprite=self.create_particle_from_task(task,callback);
                    if sprite!=64 {self.sprites.slot_mut(sprite).data[0]=index*angle;}
                }
                self.tasks.pool.destroy(task);
            }
        }
    }
    pub fn particle_sprite(&mut self,sprite:u8) {
        use firered_data::trig::{sin_scaled,cos_scaled};
        match self.sprites.slot(sprite).callback {
            SpriteFunction::ParticlePokeDelay=>{
                let slot=self.sprites.slot_mut(sprite);
                if slot.data[1]==0 {slot.callback=SpriteFunction::ParticlePoke;}else{slot.data[1]=slot.data[1].wrapping_sub(1);}
            }
            SpriteFunction::ParticlePoke=>{
                let data=self.sprites.slot(sprite).data;
                let slot=self.sprites.slot_mut(sprite);
                slot.x2=sin_scaled(data[0] as u8,i32::from(data[1])) as i16;
                slot.y2=cos_scaled(data[0] as u8,i32::from(data[1])) as i16;
                slot.data[1]=data[1].wrapping_add(2);
                if slot.data[1]==50 {self.destroy_particle(sprite);}
            }
            SpriteFunction::ParticleFan|SpriteFunction::ParticleRepeat|SpriteFunction::ParticlePremier=>{
                let data=self.sprites.slot(sprite).data;let callback=self.sprites.slot(sprite).callback;
                let x2=sin_scaled(data[0] as u8,i32::from(data[1])) as i16;
                let inner=if callback==SpriteFunction::ParticleRepeat {sin_scaled(data[0] as u8,i32::from(data[2]))}
                    else if callback==SpriteFunction::ParticlePremier {sin_scaled((data[0]&0x3f) as u8,i32::from(data[2]))}
                    else {i32::from(data[2])};
                let y2=cos_scaled(data[0] as u8,inner) as i16;
                let slot=self.sprites.slot_mut(sprite);slot.x2=x2;slot.y2=y2;
                let (rotation,dx,dy)=if callback==SpriteFunction::ParticleFan {(data[4],data[5],data[6])}
                    else if callback==SpriteFunction::ParticleRepeat {(6,1,1)}else{(10,1,1)};
                slot.data[0]=data[0].wrapping_add(rotation)&0xff;
                slot.data[1]=data[1].wrapping_add(dx);slot.data[2]=data[2].wrapping_add(dy);
                slot.data[3]=data[3].wrapping_add(1);
                if slot.data[3]==51 {self.destroy_particle(sprite);}
            }
            _=>unreachable!("non-particle callback dispatched to particle executor"),
        }
    }
    fn destroy_particle(&mut self,sprite:u8) {
        self.state.animation.num_ball_particles=self.state.animation.num_ball_particles.wrapping_sub(1);
        if self.state.animation.num_ball_particles==0 {
            for ball in 0..12 {self.free_particle_gfx(ball);}
        }
        self.sprites.destroy(sprite);
    }
}
