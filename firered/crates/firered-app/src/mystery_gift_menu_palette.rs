//! Normal palette owner from BPRE palette.c. BG and OBJ are separate half
//! updates; pending PLTT transfer is a barrier, not an elapsed-frame estimate.
pub(crate) struct Palette {
    pub unfaded: Box<[u16;512]>,
    pub faded: Box<[u16;512]>,
    pub hardware: Box<[u16;512]>,
    pub active: bool,
    pub disabled: bool,
    pub y:u8,
    pub obj:bool,
    selected:u32,
    pending:u32,
    target:u8,
    blend:u16,
    delay:u8,
    delay_counter:u8,
    delta:u8,
    finishing:bool,
    finish_count:u8,
}
impl Palette {
    pub fn new()->Self {Self {unfaded:Box::new([0;512]),faded:Box::new([0;512]),hardware:Box::new([0;512]),active:false,disabled:false,y:0,obj:false,selected:0,pending:0,target:0,blend:0,delay:0,delay_counter:0,delta:2,finishing:false,finish_count:0}}
    pub fn load(&mut self,offset:usize,raw:&[u8]) {
        for (i,c) in raw.chunks_exact(2).enumerate() {let c=u16::from_le_bytes([c[0],c[1]]);self.unfaded[offset+i]=c;self.faded[offset+i]=c;}
    }
    pub fn begin(&mut self,start:u8,target:u8) {
        if self.active{return;}
        self.selected=u32::MAX;self.delay=0;self.delay_counter=0;self.delta=2;self.y=start;self.target=target;self.blend=0;self.active=true;
        self.update();
        // BeginNormalPaletteFade uses CpuCopy32 even when normal VBlank
        // palette transfer is disabled, and clears the pending barrier.
        self.hardware.copy_from_slice(self.faded.as_slice());self.pending=0;
    }
    pub fn update(&mut self)->u8 {
        if self.pending!=0{return 255;}
        let result=self.normal();self.pending=self.selected;result
    }
    fn normal(&mut self)->u8 {
        if !self.active{return 0;}
        if self.finishing {
            if self.finish_count==4 {self.active=false;self.finishing=false;self.finish_count=0;}
            else {self.finish_count+=1;}
            return u8::from(self.active);
        }
        if !self.obj {
            if self.delay_counter<self.delay {self.delay_counter+=1;return 2;}
            self.delay_counter=0;
        }
        let offset=if self.obj{256}else{0};let mask=if self.obj{self.selected>>16}else{self.selected&65535};
        for pal in 0..16 {if mask&(1<<pal)!=0 {for i in offset+pal*16..offset+pal*16+16 {
            let original=self.unfaded[i];let mut result=0u16;
            for shift in [0,5,10] {let c=i32::from((original>>shift)&31);let dest=i32::from((self.blend>>shift)&31);let c=c+(((dest-c)*i32::from(self.y))>>4);result|=(c as u16)<<shift;}
            self.faded[i]=result;
        }}}
        self.obj=!self.obj;
        if !self.obj {
            if self.y==self.target {self.selected=0;self.finishing=true;}
            else if self.y<self.target {self.y=(self.y+self.delta).min(self.target);}
            else {self.y=self.y.saturating_sub(self.delta).max(self.target);}
        }
        1
    }
    pub fn transfer(&mut self) {if !self.disabled {self.hardware.copy_from_slice(self.faded.as_slice());self.pending=0;}}
}

impl Palette {
    #[cfg(test)]
    pub(crate) fn channels(&self)->(u8,bool,u32,bool,u8) {
        (self.y,self.obj,self.pending,self.finishing,self.finish_count)
    }
}
#[cfg(test)]
#[path="mystery_gift_menu_palette_tests.rs"]
mod original_c_tests;
