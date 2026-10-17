#[derive(Clone)]
pub(crate) struct FaintVisual {pub(crate) converted:bool,pub(crate) battler:usize,pub(crate) player:bool,pub(crate) center_y:i32,pub(crate) offset:i32,pub(crate) rows:i32,pub(crate) delay:u8,pub(crate) initialized:bool}
impl FaintVisual {
    pub(crate) fn tick(&mut self)->bool {
        if self.player {self.offset+=5;return self.center_y+self.offset>160;}
        if !self.initialized {self.initialized=true;return false;}
        self.delay-=1;
        if self.delay==0 {self.delay=2;self.offset+=8;self.rows-=1;return self.rows<0;}
        false
    }
}

