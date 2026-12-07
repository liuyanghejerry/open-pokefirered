//! field_screen_effect.c's Flash window and priority80 update/wait tasks.
//! CPU writes target the non-displayed scanline buffer; VBlank publishes it.
use crate::field_tasks::{Function, TaskPool};
use dotzuki_engine::render::FrameBuffer;

const RADII: [i16; 5] = [200, 72, 56, 40, 24];
const BLACK_ROW: [u8; 240*4] = {
    let mut row=[0;240*4];let mut i=3;
    while i<240*4 {row[i]=255;i+=4;}
    row
};

static ZERO_FLASH_BUF: [u16; 960] = [0; 960];

#[derive(Debug)]
pub(crate) struct FlashScreen {
    pub(crate) level: u8,
    buffers: Option<Box<[[u16; 960]; 2]>>,
    visible: [u16; 160],
    src: usize,
    dma: bool,
    window: bool,
    last_win0h: u16,
}

impl Default for FlashScreen {
    fn default() -> Self {
        Self { level: 0, buffers: None, visible: [0; 160],
            src: 0, dma: false, window: false, last_win0h: 0 }
    }
}

/// This is the original integer circle, including repeated writes and row160.
/// Untouched rows retain their old register value; a fresh distance mask differs.
fn write_circle(dest: &mut [u16], center_x: i32, center_y: i32, radius: i32) {
    fn boundary(dest: &mut [u16], y: i32, left: i32, right: i32) {
        if (0..=160).contains(&y) {
            dest[y as usize] = ((left.clamp(0, 255) as u16) << 8) | right.clamp(0, 255) as u16;
        }
    }
    let (mut xy, mut error, mut yx) = (radius, radius, 0);
    while xy >= yx {
        boundary(dest, center_y - yx, center_x - xy, center_x + xy);
        boundary(dest, center_y + yx, center_x - xy, center_x + xy);
        boundary(dest, center_y - xy, center_x - yx, center_x + yx);
        boundary(dest, center_y + xy, center_x - yx, center_x + yx);
        error -= yx * 2 - 1;
        yx += 1;
        if error < 0 { error += 2 * (xy - 1); xy -= 1; }
    }
}

impl FlashScreen {
    fn bufs_mut(&mut self) -> &mut [[u16; 960]; 2] {
        self.buffers.get_or_insert_with(|| {
            vec![[0u16; 960]; 2].into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!())
        })
    }

    fn buf(&self, idx: usize) -> &[u16; 960] {
        self.buffers.as_ref().map_or(&ZERO_FLASH_BUF, |b| &b[idx])
    }

    pub(crate) fn set_level(&mut self, level: u16) {
        self.level = if level <= 4 { level as u8 } else { 0 };
    }

    /// Map load / local field return's WriteFlashScanlineEffectBuffer and
    /// SetUpScanlineEffect. Does not change FLAG_SYS_FLASH_ACTIVE.
    pub(crate) fn load(&mut self, level: u8) {
        self.clear();
        self.set_level(u16::from(level));
        self.window = self.level != 0;
        if self.window {
            let r = i32::from(RADII[self.level as usize]);
            let bufs = self.bufs_mut();
            write_circle(&mut bufs[0], 120, 80, r);
            bufs[1] = bufs[0];
            self.dma = true;
        }
    }

    fn clear(&mut self) {
        if let Some(bufs) = &mut self.buffers {
            bufs[0].fill(0);
            bufs[1].fill(0);
        }
        self.src = 0;
        self.dma = false;
        // ScanlineEffect_Clear does not write WIN0H or disable WIN0.
    }

    pub(crate) fn vblank(&mut self) {
        if self.dma {
            let src_buf = *self.buf(self.src);
            self.visible.copy_from_slice(&src_buf[..160]);
            self.last_win0h = src_buf[160];
            self.src ^= 1;
        } else {
            self.visible.fill(self.last_win0h);
        }
    }

    pub(crate) fn animate(&mut self, tasks: &mut TaskPool<Function>, target: u8) {
        let current = RADII[self.level as usize];
        let dest = RADII[target as usize];
        let id = tasks.create(Function::FlashUpdate, 80);
        let data = &mut tasks.slots[id as usize].data;
        data[1] = 120;
        data[2] = 80;
        data[3] = current;
        data[4] = dest;
        data[5] = if current < dest { 2 } else { -2 };
        data[6] = i16::from(target == 0);
        if !tasks.slots.iter().any(|t| t.active && t.function == Function::FlashWait) {
            tasks.create(Function::FlashWait, 80);
        }
    }

    /// Return TRUE only when the original wait task calls ScriptContext_Enable.
    pub(crate) fn task(&mut self, tasks: &mut TaskPool<Function>, id: u8) -> bool {
        if tasks.slots[id as usize].function == Function::FlashWait {
            if !tasks.slots.iter().any(|t| t.active && t.function == Function::FlashUpdate) {
                tasks.destroy(id);
                return true;
            }
            return false;
        }
        let data = &mut tasks.slots[id as usize].data;
        match data[0] {
            0 | 1 => {
                let src_idx = self.src;
                let (cx, cy, rad) = (i32::from(data[1]), i32::from(data[2]), i32::from(data[3]));
                write_circle(&mut self.bufs_mut()[src_idx], cx, cy, rad);
                if data[0] == 0 { data[0] = 1; }
                else {
                    data[0] = 0;
                    data[3] = data[3].wrapping_add(data[5]);
                    // Keep the original comparison, including decreasing/equal
                    // radius cases. Normal field FLASH is level4 -> level0.
                    if data[3] > data[4] {
                        if data[6] == 1 { self.dma = false; data[0] = 2; }
                        else { tasks.destroy(id); }
                    }
                }
            }
            2 => { self.clear(); tasks.destroy(id); }
            _ => {}
        }
        false
    }

    /// WIN0 contains the field; WINOUT selects the black backdrop. Right edges
    /// are exclusive, as on GBA. The window is fixed at (120,80), not the actor.
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        if !self.window { return; }
        for (y, row) in fb.data.chunks_exact_mut(fb.width as usize * 4).take(160).enumerate() {
            let width=(row.len()/4).min(240);
            let left = usize::from(self.visible[y] >> 8).min(width);
            let right = usize::from(self.visible[y] & 255).min(width);
            // One copy per black span. In particular, a completed FLASH's
            // frozen WIN0H=00ff must not scan all 38,400 already-lit pixels.
            if left<=right {
                if left>0 {row[..left*4].copy_from_slice(&BLACK_ROW[..left*4]);}
                if right<width {row[right*4..width*4].copy_from_slice(&BLACK_ROW[..(width-right)*4]);}
            } else {
                row[right*4..left*4].copy_from_slice(&BLACK_ROW[..(left-right)*4]);
            }
        }
    }

    pub(crate) fn contains(&self, x:usize, y:usize)->bool {
        if !self.window {return true;}
        let left=usize::from(self.visible[y]>>8);let right=usize::from(self.visible[y]&255);
        if left<=right {x>=left&&x<right}else{x>=left||x<right}
    }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"level":self.level,"src_buffer":self.src,"dma":self.dma,
            "window":self.window,"center_row":self.visible[80]})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ORIGINAL: &[u8] = include_bytes!("../../../assets/flash_native/scanline.bin");
    fn hash(words: &[u16]) -> u32 {
        words.iter().flat_map(|v|v.to_le_bytes()).fold(2166136261u32,|h,v|(h^u32::from(v)).wrapping_mul(16777619))
    }

    #[test]
    fn flash_circle_matches_201_original_c_radii_and_untouched_rows() {
        assert_eq!(&ORIGINAL[..8],b"FLASH001");
        for radius in 0..=200 {
            let mut rows = [0x1234;161];
            write_circle(&mut rows,120,80,radius);
            for (y,got) in rows.into_iter().enumerate() {
                let offset=8+(radius as usize*161+y)*2;
                let expected=u16::from_le_bytes(ORIGINAL[offset..offset+2].try_into().unwrap());
                assert_eq!(got,expected,"radius {radius}, row {y}");
            }
        }
    }

    #[test]
    fn flash_window_pixels_match_original_boundaries_before_and_after_wipe() {
        for radius in [24usize,40,56,72,120,168,200] {
            let mut flash=FlashScreen::default();flash.window=true;
            for (y,value) in flash.visible.iter_mut().enumerate() {
                let at=8+(radius*161+y)*2;
                let native=u16::from_le_bytes(ORIGINAL[at..at+2].try_into().unwrap());
                *value=if native==0x1234 {0}else{native};
            }
            let mut fb=FrameBuffer {data:vec![255;240*160*4],width:240,height:160,
                dirty_region:dotzuki_engine::render::DirtyRegion::full(240,160)};
            flash.draw(&mut fb);
            for y in 0..160 {for x in 0..240 {
                let word=flash.visible[y];
                let expected=if x>=usize::from(word>>8)&&x<usize::from(word&255) {[255;4]}else{[0,0,0,255]};
                assert_eq!(&fb.data[(y*240+x)*4..(y*240+x+1)*4],&expected,"r={radius},({x},{y})");
            }}
        }
    }

    #[test]
    fn flash_tasks_and_vblank_match_5025_original_c_snapshots() {
        let mut at=8+201*161*2;
        for current in 0..5 {for target in 0..5 {
            let mut flash=FlashScreen::default(); let mut pool=TaskPool::default();
            flash.load(current); flash.vblank(); flash.animate(&mut pool,target);
            let mut enables=0;
            for frame in 0..=200 {
                if frame>0 {
                    pool.run(|pool,id| { if flash.task(pool,id) {enables+=1;} });
                    flash.vblank();
                }
                let update=pool.slots.iter().position(|t|t.active&&t.function==Function::FlashUpdate);
                let data=update.map_or([0;16],|id|pool.slots[id].data);
                let got=[frame,flash.src as u32,u32::from(flash.dma),enables,1,update.map_or(255,|id|id as u32),
                    data[0] as i32 as u32,data[3] as i32 as u32,
                    u32::from(pool.slots.iter().any(|t|t.active&&t.function==Function::FlashWait)),
                    hash(flash.buf(0)),hash(flash.buf(1)),hash(&flash.visible),u32::from(flash.last_win0h)];
                let expected:Vec<u32>=ORIGINAL[at..at+52].chunks_exact(4)
                    .map(|b|u32::from_le_bytes(b.try_into().unwrap())).collect();
                assert_eq!(got.as_slice(),expected,"level {current}->{target}, frame {frame}");
                at+=52;
            }
        }}
        assert_eq!(at,ORIGINAL.len());
    }
}
