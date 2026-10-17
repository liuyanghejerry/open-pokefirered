//! Original palette.c hardware-fade control. Shares Palettes.active with the
//! normal-fade mode; register writes occur only in TransferPlttBuffer/VBlank.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Control {
    pub blend_cnt:u8,pub delay_counter:u8,pub delay:u8,pub y:u8,pub target:u8,
    pub active:bool,pub decreasing:bool,pub reset_registers:bool,pub finishing:bool,
}
impl Control {
    /// BeginHardwarePaletteFade has no immediate UpdatePaletteFade call.
    pub fn begin(blend_cnt:u8,delay:u8,y:u8,target:u8,reset:u8)->Self {
        Self{blend_cnt,delay_counter:delay&63,delay:delay&63,y:y&31,target:target&31,
            active:true,decreasing:y>=target,reset_registers:reset&1!=0,finishing:false}
    }
    pub fn update(&mut self)->u8 {
        if !self.active{return 0;}
        if self.delay_counter<self.delay{self.delay_counter=(self.delay_counter+1)&63;return 2;}
        self.delay_counter=0;
        if !self.decreasing{
            self.y=self.y.wrapping_add(1)&31;
            if self.y>self.target{self.finishing=!self.finishing;self.y=self.y.wrapping_sub(1)&31;}
        }else{
            let old=self.y;self.y=self.y.wrapping_sub(1)&31;
            if i16::from(old)-1<i16::from(self.target){self.finishing=!self.finishing;self.y=self.y.wrapping_add(1)&31;}
        }
        if self.finishing{
            if self.reset_registers{self.blend_cnt=0;self.y=0;}
            self.reset_registers=false;
        }1
    }
    /// Called only after the real palette-buffer DMA is admitted. Returns the
    /// hardware BLDCNT/BLDY values written BEFORE retiring the finishing bit.
    pub fn transfer_registers(&mut self)->Option<[u16;2]>{
        if !self.active{return None;}
        let registers=[u16::from(self.blend_cnt),u16::from(self.y)];
        if self.finishing{self.finishing=false;self.blend_cnt=0;self.y=0;self.active=false;}
        Some(registers)
    }
}

#[cfg(test)]
#[path="hardware_original_tests.rs"]
mod original_control_tests;
