//! Exact 21-stage ordering against independently executed original C. These
//! controlled services log the same resource leaves as that C closure. This
//! is not a runtime/pixel acceptance test of the concrete resource adapter.
use super::{Reshow,ReshowServices};
struct Trace {flags:u32,wireless:u8,main:u32,vblank:u32,hblank:u32,disabled:u32,active:u32,reserved:u32,help:u32,ops:u32,hash:u32,gpu:[u16;128],interrupts:u32}
impl Trace{
    fn new(flags:u32,wireless:u8)->Self{Self{flags,wireless,main:99,vblank:99,hblank:99,disabled:0,active:0,reserved:7,help:99,ops:0,hash:2166136261,gpu:[0;128],interrupts:0}}
    fn op(&mut self,a:u32,b:u32,c:u32){for v in[a,b,c]{self.hash=(self.hash^v).wrapping_mul(16777619);}self.ops+=1;}
    fn reg(&mut self,offset:usize,value:u16){self.gpu[offset]=value;self.op(4,offset as u32,u32::from(value));}
}
impl ReshowServices for Trace{
    type Error=String;
    fn begin_reshow(&mut self)->Result<(),String>{
        self.disabled=1;self.hblank=0;self.op(3,0,0);self.reg(0x4c,0);
        if self.flags&2==0{self.help=if self.flags&8!=0{if self.flags&1!=0{25}else{24}}else if self.flags&128!=0{26}else{23};self.op(7,self.help,0);}
        self.main=2;self.op(1,2,0);Ok(())
    }
    fn reset_sprite_data(&mut self)->Result<(),String>{self.op(8,0,0);Ok(())}
    fn init_bgs_windows_and_reset_fade(&mut self)->Result<(),String>{
        self.vblank=0;self.op(2,0,0);self.op(9,0,0);self.op(10,0,0);self.op(11,1,1<<8);self.op(11,2,1<<8);
        for bg in 0..4{self.op(12,bg,0);}self.active=0;self.disabled=0;self.op(13,0,0);Ok(())
    }
    fn clear_vram(&mut self)->Result<(),String>{self.op(14,0x18000,0);Ok(())}
    fn load_textbox_background(&mut self)->Result<(),String>{self.op(15,0,0);Ok(())}
    fn free_all_sprite_palettes_and_reserve4(&mut self)->Result<(),String>{self.reserved=0;self.op(16,0,0);self.reserved=4;Ok(())}
    fn clear_healthbox_animation_data(&mut self)->Result<(),String>{self.op(17,0,0);Ok(())}
    fn load_all_healthbox_gfx(&mut self,state:u8)->Result<bool,String>{
        if state==0{return Ok(false);}if state==1{self.op(28,100,0);self.op(28,101,0);return Ok(false);}
        let id=if self.flags&1==0{match state{2=>if self.flags&128!=0{3}else{1},3=>2,4=>8,5=>9,_=>return Ok(true)}}
            else{match state{2=>4,3=>5,4=>6,5=>7,6=>8,7=>9,8=>10,9=>11,_=>return Ok(true)}};
        self.op(29,id,0);Ok(false)
    }
    fn load_battler_gfx(&mut self,b:u8)->Result<bool,String>{self.op(18,u32::from(b),0);Ok(true)}
    fn create_battler(&mut self,b:u8)->Result<(),String>{self.op(19,u32::from(b),0);Ok(())}
    fn create_healthbox(&mut self,b:u8)->Result<(),String>{self.op(20,u32::from(b),0);Ok(())}
    fn shadows_action_cursor_wireless(&mut self)->Result<(),String>{
        self.op(21,0,0);self.op(22,1,12);if self.flags&1!=0{self.op(22,3,10);}self.op(23,2,0);
        if self.wireless==3{self.op(24,0,0);self.op(25,0,0);}Ok(())
    }
    fn restore_display_and_battle_callback(&mut self)->Result<(),String>{
        self.vblank=1;self.op(2,1,0);self.interrupts|=1;self.op(6,1,0);
        for(reg,value)in[(0x50,0),(0x52,0),(0x54,0),(0x48,0x3f),(0x4a,0x3f),(0x40,0),(0x44,0),(0x42,0),(0x46,0)]{self.reg(reg,value);}
        self.gpu[0]|=0xb040;self.op(5,0,0xb040);self.active=1;self.op(26,0xff,(16<<16)|1);self.disabled=0;self.main=1;self.op(1,1,0);self.op(27,0,0);Ok(())
    }
}
#[test]
fn original_reshow_callback_order_and_healthbox_loader_loops(){
    const FLAGS:[u32;16]=[0,8,1,9,128,512,0x8000,0xa000,0x42000,2,3,10,64,65,0x42001,0x8001];
    let mut course=u32::MAX;let mut owner=Reshow::default();let mut trace=Trace::new(0,0);let mut rows=0;
    for line in include_str!("../../../../../assets/recreation-battle-pp/drafts/move-end-owner-next-004/reshow-original-002/plain-0.csv").lines(){
        let v:Vec<u32>=line.split(',').map(|q|q.parse().unwrap()).collect();assert_eq!(v.len(),17);
        if v[0]!=course{course=v[0];owner=Reshow::default();trace=Trace::new(FLAGS[(course/4)as usize],(course%4)as u8);owner.begin(&mut trace).unwrap();assert_eq!(v[1],0);}
        else{let done=owner.callback(&mut trace).unwrap();assert_eq!(done,v[4]==1,"completion must come from original case20: {line}");}
        let actual=[course,v[1],u32::from(owner.main_state),u32::from(owner.helper_state),trace.main,trace.vblank,trace.hblank,trace.disabled,trace.active,trace.reserved,trace.help,trace.ops,trace.hash,u32::from(trace.gpu[0]),u32::from(trace.gpu[0x50]),u32::from(trace.gpu[0x54]),trace.interrupts];
        assert_eq!(actual.as_slice(),v.as_slice(),"original C row {rows}: {line}");rows+=1;
    }
    assert_eq!(rows,1888);assert_eq!(course+1,64);
}
