//! Cave preview and native flash entry/exit tasks; forest runs independently.
//! Asset loads are synchronous here; hardware DMA/VBlank timing still needs
//! ROM frame comparison. Forest previews have a separate native task.
use crate::fade::{PaletteFade, FadeColor};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::map_preview::MapPreviewScreen;

#[derive(Clone, Copy)]
pub(crate) struct CavePreviewTask {
    pub screen: &'static MapPreviewScreen,
    pub phase: u8,
    pub timer: u16,
    pub duration: u16,
    pub from_underground: bool,
    fade: Option<PaletteFade>,
    count: u8,
    alpha: u8,
    flash_palette: [u16; 16],
}
impl CavePreviewTask {
    pub fn new(screen: &'static MapPreviewScreen, visited: bool, from_underground: bool) -> Self {
        Self { screen, phase: 0, timer: 0, duration: if visited {40} else {120},
            from_underground, fade: None, count: 0, alpha: 16,
            flash_palette: [0x7fff;16] }
    }
    pub fn tick(&mut self, b_held: bool) -> bool {
        match self.phase {
            0 => self.phase=1, // InitBgs/LoadGfx and BlendPalettes to black
            1 => self.phase=2, // load completed; CreateMapNameWindow/Copy
            2 => {
                self.fade=Some(PaletteFade::begin(-1,16,0,FadeColor::Black,false));
                self.phase=3;
            }
            3 | 5 => {
                let fade=self.fade.as_mut().unwrap();fade.tick();
                if !fade.active() {self.phase+=1;}
            }
            4 => {
                self.timer+=1;
                if self.timer>self.duration || b_held {
                    self.fade=Some(PaletteFade::begin(-2,0,16,FadeColor::White,false));
                    self.phase=5;
                }
            }
            6 => { // Unload preview; Task_FlashTransition_Enter_1
                self.fade=None;self.timer=0;self.count=0;self.alpha=16;
                self.flash_palette=[0x7fff;16];self.phase=7;
            }
            7 => {
                if self.count<16 {
                    let count=self.count as usize;
                    for i in 0..=count {
                        let off=(15-count+i)*2;
                        self.flash_palette[i]=u16::from_le_bytes([FLASH_PAL[off],FLASH_PAL[off+1]]);
                    }
                    self.count+=2;
                } else {self.phase=8;}
            }
            8 => {
                // The task writes 16-data[1], then increments data[1].
                self.alpha=16-self.timer as u8;
                if self.alpha!=0 {self.timer+=1;} else {self.phase=9;return true;}
            }
            9 => return true,
            _ => unreachable!("native cave preview phase"),
        }
        // CB2_ChangeMapMain: RunTasks, AnimateSprites, BuildOamBuffer,
        // UpdatePaletteFade. Cases 3/5 also update inside the task above.
        if let Some(fade)=self.fade.as_mut() {fade.tick();}
        false
    }
    pub fn draw(&self, fb: &mut FrameBuffer) {
        if self.phase<6 {
            let coeff=match self.phase {
                0..=2=>16,
                3|5=>self.fade.unwrap().bg_coeff(),
                _=>0,
            };
            let color=if self.phase==5 {FadeColor::White} else {FadeColor::Black};
            for (i,rgb) in self.screen.image_rgb555(self.phase>=2).into_iter().enumerate() {
                fb.set_pixel((i%240) as u32,(i/240) as u32,
                    crate::fade::blend_rgb(rgb555(rgb),color,coeff));
            }
        } else if self.phase==6 {
            for y in 0..160 {for x in 0..240 {fb.set_pixel(x,y,Rgba::new(255,255,255,255));}}
        } else {
            draw_flash(fb,&self.flash_palette,self.alpha,0);
        }
    }
}
/// The flash BG has the original 32-column map, bank 0 black and bank 14
/// gradient; blending is performed in the native five-bit channels.
fn draw_flash(fb:&mut FrameBuffer,palette:&[u16;16],alpha:u8,backdrop:u16) {
            for y in 0..160usize {for x in 0..240usize {
                let cell=((y/8)*32+x/8)*2;
                let entry=u16::from_le_bytes([FLASH_MAP[cell],FLASH_MAP[cell+1]]);
                let px=if entry&0x400!=0 {7-x%8} else {x%8};
                let py=if entry&0x800!=0 {7-y%8} else {y%8};
                let byte=FLASH_TILES[(entry as usize&1023)*32+py*4+px/2];
                let ink=if px%2==0 {byte&15} else {byte>>4};
                let transparent=ink==0 || entry>>12==0;
                let rgb=if transparent {backdrop} else {palette[ink as usize]};
                let mut scaled=0u16;
                for shift in [0,5,10] {
                    let channel=if transparent {(rgb>>shift)&31} else {
                        ((((rgb>>shift)&31)*alpha.min(16) as u16
                            +((backdrop>>shift)&31)*16)>>4).min(31)
                    };
                    scaled|=channel<<shift;
                }
                fb.set_pixel(x as u32,y as u32,rgb555(scaled));
            }}
}

/// FlashTransition_Enter without a map-preview screen. The initial task swap
/// is a real frame; B and the preview's 120/40-frame hold do not apply.
#[derive(Clone,Copy)]
pub(crate) struct FlashEnterTask {
    pub phase:u8,
    pub count:u8,
    pub alpha:u8,
    timer:u8,
    palette:[u16;16],
}
impl FlashEnterTask {
    pub fn new()->Self {
        Self {phase:0,count:0,alpha:16,timer:0,palette:[0x7fff;16]}
    }
    pub fn applies(from:&str,to:&str)->bool {
        to=="MAP_TYPE_UNDERGROUND" && matches!(from,
            "MAP_TYPE_TOWN"|"MAP_TYPE_CITY"|"MAP_TYPE_ROUTE"|"MAP_TYPE_UNDERWATER"
            |"MAP_TYPE_OCEAN_ROUTE"|"MAP_TYPE_UNKNOWN"|"MAP_TYPE_INDOOR"|"MAP_TYPE_SECRET_BASE")
    }
    pub fn tick(&mut self)->bool {
        match self.phase {
            0=>self.phase=1, // Task_FlashTransition_Enter_0
            1=>{self.palette=[0x7fff;16];self.count=0;self.timer=0;self.alpha=16;self.phase=2;}
            2=>{
                if self.count<16 {
                    let count=self.count as usize;
                    for i in 0..=count {
                        let off=(15-count+i)*2;
                        self.palette[i]=u16::from_le_bytes([FLASH_PAL[off],FLASH_PAL[off+1]]);
                    }
                    self.count+=2;
                } else {self.phase=3;}
            }
            3=>{
                self.alpha=16-self.timer;
                if self.alpha!=0 {self.timer+=1;} else {self.phase=4;return true;}
            }
            4=>return true,
            _=>unreachable!("native generic flash entry phase"),
        }
        false
    }
    pub fn draw(&self,fb:&mut FrameBuffer) {
        if self.phase<=1 {
            // CB2_DoChangeMap disables BGs and clears PLTT starting at +2.
            // Palette zero retains the outgoing FADE_TO_WHITE backdrop until
            // Task_Enter_1 explicitly loads bank zero black.
            for y in 0..160 {for x in 0..240 {fb.set_pixel(x,y,Rgba::new(255,255,255,255));}}
        } else {draw_flash(fb,&self.palette,self.alpha,0);}
    }
}

/// Task_FlashTransition_Exit_0..4. A separate native sequence: alpha 0..17
/// (hardware clamps coefficients to16), eight shrinking gradient writes,
/// then white bank zero and the original eight-count hold.
#[derive(Clone,Copy)]
pub(crate) struct FlashExitTask {
    pub phase:u8,
    pub count:u8,
    pub alpha:u8,
    pub timer:u8,
    pub white_backdrop:bool,
    palette:[u16;16],
}
impl FlashExitTask {
    pub fn new()->Self {
        Self {phase:0,count:0,alpha:0,timer:0,white_backdrop:false,palette:[0x7fff;16]}
    }
    pub fn applies(from:&str,to:&str)->bool {
        FlashEnterTask::applies(to,from)
    }
    fn copy_gradient(&mut self,count:usize) {
        for i in 0..8-count {
            let off=(8+count+i)*2;
            self.palette[i]=u16::from_le_bytes([FLASH_PAL[off],FLASH_PAL[off+1]]);
        }
    }
    pub fn tick(&mut self)->bool {
        match self.phase {
            0=>self.phase=1,
            1=>{self.palette=[0x7fff;16];self.copy_gradient(0);self.timer=0;self.alpha=0;self.phase=2;}
            2=>{
                self.alpha=self.timer;
                if self.timer<=16 {self.timer+=1;} else {self.count=0;self.phase=3;}
            }
            3=>{
                self.alpha=16;
                if self.count<8 {self.copy_gradient(self.count as usize);self.count+=1;}
                else {self.white_backdrop=true;self.timer=8;self.phase=4;}
            }
            4=>{
                if self.timer!=0 {self.timer-=1;}
                else {self.phase=5;return true;}
            }
            5=>return true,
            _=>unreachable!("native generic flash exit phase"),
        }
        false
    }
    pub fn draw(&self,fb:&mut FrameBuffer) {
        if self.phase<=1 {
            // Exit pairs fade TO_BLACK; CB2_DoChangeMap retains palette zero.
            for y in 0..160 {for x in 0..240 {fb.set_pixel(x,y,Rgba::BLACK);}}
        } else {draw_flash(fb,&self.palette,self.alpha,if self.white_backdrop {0x7fff} else {0});}
    }
}

fn rgb555(rgb:u16)->Rgba {
    let channel=|shift:u32| {let v=((rgb>>shift)&31u16) as u8;(v<<3)|(v>>2)};
    Rgba::new(channel(0),channel(5),channel(10),255)
}
const FLASH_TILES:&[u8]=include_bytes!("../../../assets/cave-transition/tiles.4bpp");
const FLASH_MAP:&[u8]=include_bytes!("../../../assets/cave-transition/tilemap.bin");
const FLASH_PAL:&[u8]=include_bytes!("../../../assets/cave-transition/tiles.gbapal");

#[cfg(test)]
mod tests {
    use super::*;
    fn task(visited:bool)->CavePreviewTask {
        CavePreviewTask::new(firered_data::map_preview::screen_for_map("MtMoon_1F").unwrap(),visited,false)
    }
    #[test]
    fn cave_preview_fade_updates_inside_task_and_outer_callback() {
        let mut t=task(false);
        while t.phase<3 {t.tick(false);}
        assert_eq!(t.fade.unwrap().bg_coeff(),16);
        t.tick(false);
        // BeginNormalPaletteFade starts deltaY at 2 and adds abs(-1).
        assert_eq!(t.fade.unwrap().bg_coeff(),13,
            "CB2_ChangeMapMain also calls UpdatePaletteFade after RunTasks");
    }
    #[test]
    fn cave_preview_uses_visited_duration_strict_timer_and_held_b() {
        for (visited,duration) in [(false,120),(true,40)] {
            let mut t=task(visited);
            while t.phase<4 {assert!(!t.tick(true));}
            assert_eq!(t.duration,duration);
            for _ in 0..duration {t.tick(false);assert_eq!(t.phase,4);}
            t.tick(false);assert_eq!(t.phase,5);
            let mut skipped=task(visited);
            while skipped.phase<4 {skipped.tick(true);}
            // B was held before the display state, without a new press edge.
            skipped.tick(true);assert_eq!(skipped.phase,5);assert_eq!(skipped.timer,1);
        }
    }
    #[test]
    fn cave_preview_finishes_palette_sequence_before_alpha_callback() {
        let mut t=task(false);
        while t.phase<7 {assert!(!t.tick(true));}
        for count in (0..16).step_by(2) {
            assert_eq!(t.count,count);assert!(!t.tick(false));assert_eq!(t.phase,7);
        }
        assert!(!t.tick(false));assert_eq!(t.phase,8);
        for alpha in (1..=16).rev() {assert!(!t.tick(false));assert_eq!(t.alpha,alpha);}
        assert!(t.tick(false));assert_eq!(t.alpha,0);assert_eq!(t.phase,9);
    }
}

/// Task_RunMapPreviewScreenForest runs alongside the ordinary warp arrival.
/// FieldFadeTransitionBackgroundEffectIsFinished must wait for its cleanup.
#[derive(Clone, Copy)]
pub(crate) struct ForestPreviewTask {
    pub screen: &'static MapPreviewScreen,
    pub phase: u8,
    pub timer: u16,
    pub duration: u16,
    pub preview_alpha: u8,
    pub field_alpha: u8,
}
impl ForestPreviewTask {
    pub fn new(screen:&'static MapPreviewScreen,visited:bool)->Self {
        Self {screen,phase:0,timer:0,duration:if visited {40} else {120},
            preview_alpha:16,field_alpha:0}
    }
    /// Returns (task destroyed, play map music, restart FadeInFromBlack).
    /// Input B is deliberately absent.
    pub fn tick(&mut self,weather_ready:bool)->(bool,bool,bool) {
        let mut music=false;
        let mut fade_from_black=false;
        match self.phase {
            0=>self.phase=1, // graphics ready; copy name window
            1=>{fade_from_black=true;self.phase=2;} // BG copy ready; FadeInFromBlack
            2 if weather_ready=>{music=true;self.phase=3;}
            2=>{},
            3=>{
                self.timer+=1;
                if self.timer>self.duration {self.timer=0;self.phase=4;}
            }
            4=>{
                match self.timer {
                    0=>self.field_alpha=(self.field_alpha+1).min(16),
                    1=>self.preview_alpha=self.preview_alpha.saturating_sub(1),
                    _=>{},
                }
                self.timer=(self.timer+1)%3;
                if self.preview_alpha==0 && self.field_alpha==16 {self.phase=5;}
            }
            5=>return (true,false,false), // clear BG0 copy completed; unload/restore
            _=>unreachable!("native forest preview phase"),
        }
        (false,music,fade_from_black)
    }
    pub fn draw(&self,fb:&mut FrameBuffer,fade_coeff:u8) {
        if self.preview_alpha==0 {return;}
        for (i,rgb) in self.screen.image_rgb555(true).into_iter().enumerate() {
            let preview=crate::fade::blend_rgb(rgb555(rgb),FadeColor::Black,fade_coeff);
            let offset=i*4;
            let field=[fb.data[offset],fb.data[offset+1],fb.data[offset+2]];
            let foreground=[preview.r,preview.g,preview.b];
            for c in 0..3 {
                let v=(((foreground[c]>>3) as u16*self.preview_alpha as u16
                    +(field[c]>>3) as u16*self.field_alpha as u16)>>4).min(31) as u8;
                fb.data[offset+c]=(v<<3)|(v>>2);
            }
        }
    }
}

#[cfg(test)]
mod forest_tests {
    use super::*;
    fn task(visited:bool)->ForestPreviewTask {
        ForestPreviewTask::new(firered_data::map_preview::screen_for_map("ViridianForest").unwrap(),visited)
    }
    #[test]
    fn forest_preview_requests_black_fade_exactly_at_phase1() {
        let mut t=task(false);
        assert_eq!(t.tick(true),(false,false,false));assert_eq!(t.phase,1);
        assert_eq!(t.tick(true),(false,false,true));assert_eq!(t.phase,2);
        for _ in 0..30 {assert_eq!(t.tick(false),(false,false,false));}
        assert_eq!(t.tick(true),(false,true,false));
    }
    #[test]
    fn forest_preview_waits_for_weather_and_uses_first_visit_duration() {
        for (visited,duration) in [(false,120),(true,40)] {
            let mut t=task(visited);t.tick(false);t.tick(false);
            for _ in 0..20 {assert_eq!(t.tick(false),(false,false,false));assert_eq!(t.phase,2);}
            assert_eq!(t.tick(true),(false,true,false));assert_eq!(t.duration,duration);
            for _ in 0..duration {t.tick(true);assert_eq!(t.phase,3);}
            t.tick(true);assert_eq!(t.phase,4);
        }
    }
    #[test]
    fn forest_alpha_changes_background_then_preview_then_waits_one_frame() {
        let mut t=task(false);t.phase=4;
        for (a,b) in [(16,1),(15,1),(15,1),(15,2),(14,2),(14,2)] {
            assert!(!t.tick(true).0);assert_eq!((t.preview_alpha,t.field_alpha),(a,b));
        }
        for _ in 6..47 {assert!(!t.tick(true).0);}
        assert_eq!((t.preview_alpha,t.field_alpha),(0,16));assert_eq!(t.phase,5);assert_eq!(t.timer,2,"native data[1] preserves the final alpha cycle");
        assert!(t.tick(true).0);
    }
}

#[cfg(test)]
mod flash_enter_tests {
    use super::*;
    #[test]
    fn flash_enter_initial_task_swap_preserves_outgoing_white_backdrop() {
        let mut t=FlashEnterTask::new();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        for phase in 0..=1 {
            assert_eq!(t.phase,phase);t.draw(&mut fb);
            assert!(fb.data.chunks_exact(4).all(|p|p==[255,255,255,255]));
            t.tick();
        }
        assert_eq!(t.phase,2);t.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p|p==[255,255,255,255]));
        // The visible original tiles use bank 14. Black bank zero does not
        // imply an actually visible black pixel before the gradient writes.
        // The first gradient write touches palette index zero only; do not
        // infer a visible black/gray pixel from an unused palette entry.
    }
    #[test]
    fn flash_enter_exact_original_type_table() {
        for from in ["MAP_TYPE_TOWN","MAP_TYPE_CITY","MAP_TYPE_ROUTE","MAP_TYPE_UNDERWATER",
            "MAP_TYPE_OCEAN_ROUTE","MAP_TYPE_UNKNOWN","MAP_TYPE_INDOOR","MAP_TYPE_SECRET_BASE"] {
            assert!(FlashEnterTask::applies(from,"MAP_TYPE_UNDERGROUND"));
            assert!(!FlashEnterTask::applies("MAP_TYPE_UNDERGROUND",from));
        }
        for from in ["MAP_TYPE_NONE","MAP_TYPE_UNDERGROUND","MAP_TYPE_INVALID"] {
            assert!(!FlashEnterTask::applies(from,"MAP_TYPE_UNDERGROUND"));
        }
        assert!(!FlashEnterTask::applies("MAP_TYPE_ROUTE","MAP_TYPE_INDOOR"));
    }
    #[test]
    fn flash_enter_has_initial_task_swap_and_matches_preview_flash_tail() {
        let mut plain=FlashEnterTask::new();
        assert!(!plain.tick());assert_eq!(plain.phase,1);
        assert!(!plain.tick());assert_eq!(plain.phase,2);
        let mut preview=CavePreviewTask::new(
            firered_data::map_preview::screen_for_map("MtMoon_1F").unwrap(),false,false);
        while preview.phase<7 {assert!(!preview.tick(true));}
        for frame in 0..26 {
            let a=plain.tick();let b=preview.tick(false);
            assert_eq!(a,b);assert_eq!(a,frame==25);
            assert_eq!(plain.count,preview.count);
            assert_eq!(plain.alpha,preview.alpha);
            assert_eq!(plain.palette,preview.flash_palette);
            let mut fb1=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);let mut fb2=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            plain.draw(&mut fb1);preview.draw(&mut fb2);assert_eq!(fb1.data,fb2.data);
        }
        assert_eq!(plain.phase,4);
    }
}

#[cfg(test)]
mod flash_exit_tests {
    use super::*;
    fn fb()->FrameBuffer {
        FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK)
    }
    #[test]
    fn flash_exit_uses_original_reverse_type_table() {
        for to in ["MAP_TYPE_TOWN","MAP_TYPE_CITY","MAP_TYPE_ROUTE","MAP_TYPE_UNDERWATER",
            "MAP_TYPE_OCEAN_ROUTE","MAP_TYPE_UNKNOWN","MAP_TYPE_INDOOR","MAP_TYPE_SECRET_BASE"] {
            assert!(FlashExitTask::applies("MAP_TYPE_UNDERGROUND",to));
            assert!(!FlashExitTask::applies(to,"MAP_TYPE_UNDERGROUND"));
        }
        assert!(!FlashExitTask::applies("MAP_TYPE_UNDERGROUND","MAP_TYPE_UNDERGROUND"));
        assert!(!FlashExitTask::applies("MAP_TYPE_UNDERGROUND","MAP_TYPE_NONE"));
    }
    #[test]
    fn flash_exit_keeps_raw_alpha17_then_eight_gradient_writes_and_white_hold() {
        let mut t=FlashExitTask::new();let mut image=fb();
        assert!(!t.tick());assert_eq!(t.phase,1);
        assert!(!t.tick());assert_eq!(t.phase,2);
        let mut alpha16=None;
        for alpha in 0..=17 {
            assert!(!t.tick());assert_eq!(t.alpha,alpha);
            t.draw(&mut image);
            if alpha==0 {assert!(image.data.chunks_exact(4).all(|p|p==[0,0,0,255]));}
            if alpha==16 {alpha16=Some(image.data.clone());}
            if alpha==17 {assert_eq!(&image.data,alpha16.as_ref().unwrap(),"hardware clips EVA to16 while the native task still writes17");}
        }
        assert_eq!(t.phase,3);assert_eq!(t.count,0);
        for count in 0..8 {
            assert!(!t.tick());assert_eq!(t.count,count+1);assert_eq!(t.phase,3);
            assert!(!t.white_backdrop);
            let off=(8+count as usize)*2;
            assert_eq!(t.palette[0],u16::from_le_bytes([FLASH_PAL[off],FLASH_PAL[off+1]]));
        }
        assert!(!t.tick());assert_eq!(t.phase,4);assert_eq!(t.timer,8);assert!(t.white_backdrop);
        t.draw(&mut image);assert!(image.data.chunks_exact(4).all(|p|p==[255,255,255,255]));
        for timer in (0..8).rev() {assert!(!t.tick());assert_eq!(t.timer,timer);}
        assert!(t.tick());assert_eq!(t.phase,5);
    }
}
