//! Original task and sprite callbacks; printer readiness is a host service.
use super::search::{Hit,direction};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum Phase { Response=1, Underfoot=2, PrintResponse=3, PrintUnderfoot=4, Wait=5, Done=6 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action { None, Ding, Print(u8), Finish(bool) }
#[derive(Clone,Debug)]
pub struct Sprite { pub x:i16,pub y:i16,pub dx:i16,pub dy:i16,pub cx:i16,pub cy:i16,
    pub picture:u8,pub angle:u8,pub destroy:bool }
#[derive(Debug)]
pub struct Task {
    pub hit:Option<Hit>, pub phase:Phase, pub timer:i16, pub remaining:i16, pub ding:i16,
    pub sprites:Vec<Option<Sprite>>, pub message:u8, pub sounds:u16,
}
impl Task {
    pub fn new(hit:Option<Hit>)->Self {
        Self{phase:match hit {None=>Phase::Wait,Some(h) if h.underfoot.is_some()=>Phase::Underfoot,_=>Phase::Response},
            remaining:hit.map_or(0,|h|h.dings),hit,timer:0,ding:0,sprites:vec![None;8],message:0,sounds:0}
    }
    pub fn step(&mut self, facing:u8, printer_active:bool)->Action {
        match self.phase {
            Phase::Response|Phase::Underfoot=>{
                if self.timer%25==0 {
                    if self.remaining==0 {
                        self.phase=if self.phase==Phase::Underfoot {Phase::PrintUnderfoot}else{Phase::PrintResponse};
                        return Action::None;
                    }
                    let h=self.hit.unwrap();let star=h.underfoot.is_some();
                    let d=direction(h.x,h.y);
                    let cardinal=if star {2}else if d==0 {facing}else{match d {1=>2,2=>4,3=>1,_=>3}};
                    let (dx,dy,angle)=match cardinal {1=>(0,100,1),2=>(0,-100,3),3=>(-100,0,0),_=>(100,0,2)};
                    let slot=self.sprites.iter_mut().find(|s|s.is_none()).expect("at most two Itemfinder sprites overlap");
                    *slot=Some(Sprite{x:120,y:76,dx,dy,cx:0,cy:0,picture:if star {4}else{self.ding as u8},angle:if star {0}else{angle},destroy:false});
                    self.ding+=1;self.remaining-=1;self.timer+=1;self.sounds+=1;
                    return Action::Ding;
                }
                self.timer+=1;
            }
            Phase::PrintResponse|Phase::PrintUnderfoot=>{
                self.message=if self.phase==Phase::PrintUnderfoot {2}else{1};
                self.phase=Phase::Wait;return Action::Print(self.message);
            }
            Phase::Wait if !printer_active=>{
                self.phase=Phase::Done;return Action::Finish(self.hit.is_some_and(|h|h.underfoot.is_some()));
            }
            _=>{},
        }
        Action::None
    }
    pub fn animate(&mut self) {
        for slot in &mut self.sprites {
            let Some(s)=slot else {continue;};
            if s.destroy {*slot=None;continue;}
            s.cx=s.cx.wrapping_add(s.dx);s.cy=s.cy.wrapping_add(s.dy);
            s.x=120+(s.cx>>8);s.y=76+(s.cy>>8);
            if s.x<=104 || s.x>132 || s.y<=60 || s.y>88 {s.destroy=true;}
        }
    }
}
