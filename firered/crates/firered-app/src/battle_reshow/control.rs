//! Original learning Summary handoff / CB2_ReshowBattleScreenAfterMenu owner.
//! This is callback identity and retained source state, never a fade clock.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum Callback {#[default] BattleMain,SummarySetup,Summary,ReshowBattle}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Request {pub physical:u8,pub move_to_learn:u16}
#[derive(Default)]
pub struct Transfer {pub callback:Callback,pub request:Option<Request>,pub answer:u8,pub reshow:Reshow}
impl Transfer {
    pub fn open(&mut self,physical:u8,move_to_learn:u16)->Result<(),String>{
        if self.callback!=Callback::BattleMain||self.request.is_some(){return Err("source Summary handoff overlaps live callback".into());}
        self.request=Some(Request{physical,move_to_learn});self.callback=Callback::SummarySetup;Ok(())
    }
    /// Called only by the actual Summary installer after consuming Request.
    pub fn installed(&mut self){assert_eq!(self.callback,Callback::SummarySetup);self.callback=Callback::Summary;self.request=None;}
    /// Actual Summary Destroy/request callback, after its own fade returned.
    pub fn return_from_summary<S:ReshowServices>(&mut self,answer:u8,s:&mut S)->Result<(),S::Error>{
        assert_eq!(self.callback,Callback::Summary);self.answer=answer;
        self.reshow=Reshow::default();self.reshow.begin(s)?;self.callback=Callback::ReshowBattle;Ok(())
    }
    pub fn reshow_callback<S:ReshowServices>(&mut self,s:&mut S)->Result<(),S::Error>{
        assert_eq!(self.callback,Callback::ReshowBattle);
        if self.reshow.callback(s)?{self.callback=Callback::BattleMain;}Ok(())
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Reshow{pub main_state:u8,pub helper_state:u8}
pub trait ReshowServices {
    type Error;
    fn begin_reshow(&mut self)->Result<(),Self::Error>;
    fn reset_sprite_data(&mut self)->Result<(),Self::Error>;
    fn init_bgs_windows_and_reset_fade(&mut self)->Result<(),Self::Error>;
    fn clear_vram(&mut self)->Result<(),Self::Error>;
    fn load_textbox_background(&mut self)->Result<(),Self::Error>;
    fn free_all_sprite_palettes_and_reserve4(&mut self)->Result<(),Self::Error>;
    fn clear_healthbox_animation_data(&mut self)->Result<(),Self::Error>;
    fn load_all_healthbox_gfx(&mut self,state:u8)->Result<bool,Self::Error>;
    fn load_battler_gfx(&mut self,b:u8)->Result<bool,Self::Error>;
    fn create_battler(&mut self,b:u8)->Result<(),Self::Error>;
    fn create_healthbox(&mut self,b:u8)->Result<(),Self::Error>;
    fn shadows_action_cursor_wireless(&mut self)->Result<(),Self::Error>;
    /// Real source ordered calls: VBlankCB_Battle, display registers, hardware
    /// palette fade, transfer enable, BattleMainCB2, interface window palettes.
    fn restore_display_and_battle_callback(&mut self)->Result<(),Self::Error>;
}
impl Reshow {
    pub fn begin<S:ReshowServices>(&mut self,s:&mut S)->Result<(),S::Error>{self.main_state=0;self.helper_state=0;s.begin_reshow()}
    pub fn callback<S:ReshowServices>(&mut self,s:&mut S)->Result<bool,S::Error>{
        let mut complete=false;
        match self.main_state{
            0=>s.reset_sprite_data()?,
            1=>s.init_bgs_windows_and_reset_fade()?,
            2=>s.clear_vram()?,
            3=>s.load_textbox_background()?,
            4=>s.free_all_sprite_palettes_and_reserve4()?,
            5=>s.clear_healthbox_animation_data()?,
            6=>if s.load_all_healthbox_gfx(self.helper_state)?{self.helper_state=0;}else{self.helper_state=self.helper_state.wrapping_add(1);self.main_state=self.main_state.wrapping_sub(1);},
            7..=10=>if !s.load_battler_gfx(self.main_state-7)?{self.main_state=self.main_state.wrapping_sub(1);},
            11..=14=>s.create_battler(self.main_state-11)?,
            15..=18=>s.create_healthbox(self.main_state-15)?,
            19=>s.shadows_action_cursor_wireless()?,
            20=>{s.restore_display_and_battle_callback()?;complete=true;},
            _=>{},
        }
        self.main_state=self.main_state.wrapping_add(1);Ok(complete)
    }
}

#[cfg(test)]
#[path="../../../../../assets/recreation-battle-pp/drafts/move-end-owner-next-004/reshow_original_tests.rs"]
mod original_control_tests;
