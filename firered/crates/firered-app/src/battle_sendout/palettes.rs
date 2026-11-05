//! One real battle palette buffer/fade owner; task blending and drawing share it.
//! BeginNormalPaletteFade performs its real immediate Update + PLTT copy;
//! ordinary task BlendPalette writes become visible at actual VBlank transfer.
use crate::fade::{FadeBank,FadeColor,PaletteFade};
use super::{Host,TaskFunction};

pub struct Palettes {
    pub unfaded:[u16;512],
    pub faded:[u16;512],
    pub published:[u16;512],
    pub fade:Option<PaletteFade>,
    /// RGBA layer adapters read the same bank coefficients as published PLTT,
    /// never the next CPU pass queued by UpdatePaletteFade.
    pub published_normal:Option<PaletteFade>,
    pub selected:u32,
    pub transfer_pending:u32,
    pub transfer_disabled:bool,
    pub hardware:Option<crate::battle_reshow::hardware::Control>,blend_register_write:Option<[u16;2]>, 
}
impl Default for Palettes {
    fn default()->Self {Self{unfaded:[0;512],faded:[0;512],published:[0;512],fade:None,published_normal:None,
        selected:0,transfer_pending:0,transfer_disabled:false,hardware:None,blend_register_write:None}}
}
impl Palettes {
    pub fn active(&self)->bool {self.hardware.as_ref().is_some_and(|h|h.active)||self.fade.as_ref().is_some_and(PaletteFade::active)}
    pub fn load(&mut self,offset:usize,colors:&[u16]) {
        self.unfaded[offset..offset+colors.len()].copy_from_slice(colors);
        self.faded[offset..offset+colors.len()].copy_from_slice(colors);
    }
    pub fn blend(&mut self,offset:usize,count:usize,coefficient:u8,color:u16) {
        for i in offset..offset+count {
            let source=self.unfaded[i];let mut out=0u16;
            for shift in [0,5,10] {
                let channel=i32::from((source>>shift)&31);
                let target=i32::from((color>>shift)&31);
                let blended=channel+(((target-channel)*i32::from(coefficient))>>4);
                out|=((blended as u16)&31)<<shift;
            }
            self.faded[i]=out;
        }
    }
    pub fn begin_normal(&mut self,selected:u32,delay:i8,start:u8,target:u8,color:FadeColor)->bool {
        if self.active() {return false;}
        self.hardware=None;self.selected=selected;
        let obj_first=self.fade.as_ref().is_some_and(|fade| !fade.next_is_bg());
        self.fade=Some(PaletteFade::begin_native_unstepped(i32::from(delay),start,target,color,obj_first));
        self.update();
        // Native Begin temporarily enables transfer and CpuCopy32s even when
        // bufferTransferDisabled was true. This is NOT deferred to VBlank.
        self.published.copy_from_slice(&self.faded);self.published_normal=self.fade;self.transfer_pending=0;true
    }
    pub fn update(&mut self) {
        if self.transfer_pending!=0 {return;}
        if let Some(hardware)=self.hardware.as_mut(){hardware.update();self.transfer_pending=u32::from(hardware.blend_cnt);return;}
        let pass=self.fade.as_mut().and_then(PaletteFade::tick);
        if let Some((bank,coefficient))=pass {
            let (offset,selected)=if bank==FadeBank::Bg {(0,self.selected as u16)}else{(256,(self.selected>>16) as u16)};
            let target=self.fade.as_ref().unwrap().target5();
            let color=(target[0] as u16)|((target[1] as u16)<<5)|((target[2] as u16)<<10);
            for palette in 0..16 {if selected&(1<<palette)!=0 {self.blend(offset+palette*16,16,coefficient,color);}}
            if self.fade.as_ref().unwrap().finishing() {self.selected=0;}
        }
        self.transfer_pending=self.selected;
    }
    pub fn vblank_transfer(&mut self) {
        if !self.transfer_disabled {self.published.copy_from_slice(&self.faded);self.published_normal=self.fade;self.transfer_pending=0;
            if let Some(hardware)=self.hardware.as_mut(){self.blend_register_write=hardware.transfer_registers();}
        }
    }
    pub fn reset_control(&mut self) {
        self.fade=None;self.hardware=None;self.selected=0;self.transfer_disabled=false;
        // ResetPaletteFadeControl does not clear sPlttBufferTransferPending.
    }
    pub fn begin_hardware(&mut self,cnt:u8,delay:u8,y:u8,target:u8,reset:u8){
        self.fade=None;self.hardware=Some(crate::battle_reshow::hardware::Control::begin(cnt,delay,y,target,reset));
    }
    pub fn take_blend_register_write(&mut self)->Option<[u16;2]>{self.blend_register_write.take()}
    pub fn rgb(&self,index:usize)->[u8;3] {
        let color=self.published[index];
        [0,5,10].map(|shift|{let v=((color>>shift)&31) as u8;(v<<3)|(v>>2)})
    }
}
const fn rgb(r:u16,g:u16,b:u16)->u16 {r|(g<<5)|(b<<10)}
pub const BALL_COLORS:[u16;12]=[rgb(31,22,30),rgb(16,23,30),rgb(23,30,20),rgb(31,31,15),
    rgb(23,20,28),rgb(21,31,25),rgb(12,25,30),rgb(30,27,10),rgb(31,24,16),rgb(29,30,30),
    rgb(31,17,10),rgb(31,9,10)];

impl Host<'_> {
    pub fn launch_ball_fade(&mut self,unfade:bool,battler:u8,selected:u32,ball:u8)->u8 {
        let task=self.create_task(TaskFunction::FadeMonToColor,5);
        let data=&mut self.tasks.pool.slots[usize::from(task)].data;
        data[15]=i16::from(ball);data[3]=i16::from(battler);
        data[10]=selected as i16;data[11]=(selected>>16) as i16;
        if !unfade {data[1]=1;self.palettes.blend(256+usize::from(battler)*16,16,0,BALL_COLORS[usize::from(ball)]);}
        else {
            data[0]=16;data[1]=-1;
            self.set_task_function(task,TaskFunction::FadeMonToNormal);
            self.palettes.blend(256+usize::from(battler)*16,16,16,BALL_COLORS[usize::from(ball)]);
        }
        self.palettes.begin_normal(selected,0,0,16,FadeColor::White);task
    }
    pub fn fade_mon_task(&mut self,task:u8,function:TaskFunction) {
        let data=self.tasks.pool.slots[usize::from(task)].data;
        match function {
            TaskFunction::FadeMonToColor=>{
                if data[2]<=16 {self.blend_task_mon(task,data);}
                else if !self.palettes.active() {
                    let selected=u32::from(data[10] as u16)|(u32::from(data[11] as u16)<<16);
                    self.palettes.begin_normal(selected,0,16,0,FadeColor::White);self.tasks.pool.destroy(task);
                }
            }
            TaskFunction::FadeMonToNormal=>{
                if !self.palettes.active() {
                    let selected=u32::from(data[10] as u16)|(u32::from(data[11] as u16)<<16);
                    self.palettes.begin_normal(selected,0,16,0,FadeColor::White);
                    self.set_task_function(task,TaskFunction::FadeMonToNormalStep);
                }
            }
            TaskFunction::FadeMonToNormalStep=>{
                if data[2]<=16 {self.blend_task_mon(task,data);}else{self.tasks.pool.destroy(task);}
            }
            _=>unreachable!("non-palette task dispatched to mon fade executor"),
        }
    }
    fn blend_task_mon(&mut self,task:u8,data:[i16;16]) {
        let ball=data[15] as u8;let battler=data[3] as u8;
        self.palettes.blend(256+usize::from(battler)*16,16,data[0] as u8,BALL_COLORS[usize::from(ball)]);
        let live=&mut self.tasks.pool.slots[usize::from(task)].data;
        live[0]=live[0].wrapping_add(live[1]);live[2]=live[2].wrapping_add(1);
    }
}
