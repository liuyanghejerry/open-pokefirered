//! The original mon_markings.c editor, used by Task_ShowMarkMenu.
//! The caller owns its task0 creation and task1 input, sound playback, saving
//! the returned byte and removal of the whole OBJ layer on close.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MarkTick {
    pub still_open: bool,
    pub result_raw: u8,
    pub select_sounds: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MarkMenu {
    raw: u8,
    draft: [bool; 4],
    cursor: u8,
    open: bool,
}

impl MarkMenu {
    pub fn new(raw: u8) -> Self {
        Self { raw, draft: std::array::from_fn(|i| (raw >> i) & 1 != 0), cursor: 0, open: true }
    }

    pub fn cursor(&self) -> u8 { self.cursor }
    pub fn original_raw(&self) -> u8 { self.raw }
    pub fn draft_raw(&self) -> u8 {
        self.draft.iter().enumerate().fold(0, |v, (i, &on)| v | (u8::from(on) << i))
    }
    pub fn is_open(&self) -> bool { self.open }

    /// Source JOY_NEW priority is Up, Down, A, B. Left/Right/Start/Select are
    /// ignored; directions wrap through the four marks, OK and CANCEL.
    pub fn update(&mut self, input: &InputState) -> MarkTick {
        let mut sounds = 0;
        if self.open {
            if input.is_just_pressed(GbButton::Up) {
                self.cursor = if self.cursor == 0 { 5 } else { self.cursor - 1 };
                sounds = 1;
            } else if input.is_just_pressed(GbButton::Down) {
                self.cursor = if self.cursor == 5 { 0 } else { self.cursor + 1 };
                sounds = 1;
            } else if input.is_just_pressed(GbButton::A) {
                sounds = 1;
                match self.cursor {
                    4 => { self.raw = self.draft_raw(); self.open = false; }
                    5 => self.open = false,
                    i => self.draft[usize::from(i)] = !self.draft[usize::from(i)],
                }
            } else if input.is_just_pressed(GbButton::B) {
                sounds = 1;
                self.open = false;
            }
        }
        MarkTick { still_open: self.open, result_raw: self.raw, select_sounds: sounds }
    }

    /// Run after storage tasks and sprites. All these editor OBJs have
    /// priority0, ahead of the priority1 storage hand and mon icons.
    pub fn draw(&self, fb: &mut FrameBuffer, frame_type: u8) {
        if !self.open { return; }
        use firered_data::mon_markings as art;
        blit(fb, art::menu_frame(frame_type), 64, 128, 176, 16);
        for i in 0..4 {
            blit(fb, art::menu_icon(i * 2 + usize::from(self.draft[i])), 8, 8,
                 204, 28 + i as i32 * 16);
        }
        // Source's CalcCenterToCornerVec32x16 positions the32x32 OAM here.
        blit(fb, art::menu_text(), 32, 32, 192, 88);
        blit(fb, art::menu_icon(8), 8, 8, 184, 28 + i32::from(self.cursor) * 16);
    }

    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"original_raw":self.raw,"draft_raw":self.draft_raw(),
                           "cursor":self.cursor,"open":self.open})
    }
}

pub(crate) fn blit(fb: &mut FrameBuffer, data: &[u8], width: usize, height: usize, x: i32, y: i32) {
    for dy in 0..height {
        for dx in 0..width {
            let p = (dy * width + dx) * 4;
            let (px, py) = (x + dx as i32, y + dy as i32);
            if data[p + 3] != 0 && (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(data[p], data[p + 1], data[p + 2]));
            }
        }
    }
}

pub(crate) fn blit_flipped(fb:&mut FrameBuffer,data:&[u8],width:usize,height:usize,
                           x:i32,y:i32,vflip:bool) {
    for dy in 0..height {
        for dx in 0..width {
            let sy=if vflip {height-1-dy}else{dy};
            let i=(sy*width+dx)*4;
            let (px,py)=(x+dx as i32,y+dy as i32);
            if data[i+3] != 0 && (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32,py as u32,Rgba::rgb(data[i],data[i+1],data[i+2]));
            }
        }
    }
}

/// GBA non-affine OBJ mosaic is aligned to the screen's mosaic grid and
/// clamps its samples to the sprite. See the archived mGBA renderer source
/// in this stage's oracle; the vertical range stays the object's range.
pub(crate) fn blit_mosaic(fb:&mut FrameBuffer,data:&[u8],width:usize,height:usize,
                          x:i32,y:i32,mosaic:u8) {
    if mosaic==0 {blit(fb,data,width,height,x,y);return;}
    let size=i32::from(mosaic)+1;
    let end=x+width as i32;
    let end=end+(-end).rem_euclid(size);
    for py in y..y+height as i32 {
        for px in x..end {
            let sx=(px-px.rem_euclid(size)-x).clamp(0,width as i32-1) as usize;
            let sy=(py-py.rem_euclid(size)-y).clamp(0,height as i32-1) as usize;
            let i=(sy*width+sx)*4;
            if data[i+3]!=0 && (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32,py as u32,Rgba::rgb(data[i],data[i+1],data[i+2]));
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    pub fn path(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-markings").join(name)
    }
    pub fn csv(name: &str) -> (Vec<String>, Vec<Vec<String>>) {
        let contents = std::fs::read_to_string(path(name)).unwrap();
        let mut lines = contents.lines();
        let headers = lines.next().unwrap().split(',').map(str::to_owned).collect();
        (headers, lines.map(|line| line.split(',').map(str::to_owned).collect()).collect())
    }
    pub fn text<'a>(headers: &[String], row: &'a [String], key: &str) -> &'a str {
        &row[headers.iter().position(|header| header == key).unwrap()]
    }
    pub fn n(headers: &[String], row: &[String], key: &str) -> i64 {
        text(headers, row, key).parse().unwrap()
    }
    pub fn input(keys: u16) -> InputState {
        let mut state = InputState::new();
        for button in GbButton::ALL {
            if keys & u16::from(button.bit_mask()) != 0 { state.press(button); }
        }
        state
    }
    pub fn rgba_rle(name: &str) -> Vec<u8> {
        let data = std::fs::read(path(name)).unwrap();
        let bytes = usize::try_from(u64::from_le_bytes(data[..8].try_into().unwrap())).unwrap();
        let mut pixels = Vec::with_capacity(bytes);
        assert_eq!((data.len() - 8) % 8, 0);
        for run in data[8..].chunks_exact(8) {
            let count = u32::from_le_bytes(run[..4].try_into().unwrap()) as usize;
            let start = pixels.len();
            pixels.resize(start + count * 4, 0);
            for pixel in pixels[start..].chunks_exact_mut(4) { pixel.copy_from_slice(&run[4..8]); }
        }
        assert_eq!(pixels.len(), bytes);
        pixels
    }
    pub fn fb() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(240,160), Rgba::rgb(19,37,73))
    }
    pub fn compare_full(fb: &FrameBuffer, rgba: &[u8], case: &str) {
        assert_eq!(rgba.len(), 240 * 160 * 4);
        for (index, expected) in rgba.chunks_exact(4).enumerate() {
            let clear = [19,37,73,255];
            let expected = if expected[3] != 0 { expected } else { &clear };
            assert_eq!(&fb.data[index * 4..index * 4 + 4], expected,
                       "{case}: x{} y{}", index % 240, index / 240);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_support::*;

    #[test]
    fn original_c_all_raw_bytes_rows_and_combined_keys() {
        let (headers, rows) = csv("oracle/control/input.csv");
        assert_eq!(rows.len(),256 * 6 * 16);
        for row in &rows {
            let mut menu = MarkMenu::new(n(&headers,row,"raw") as u8);
            menu.cursor = n(&headers,row,"cursor") as u8;
            let tick = menu.update(&input(n(&headers,row,"keys") as u16));
            assert_eq!(tick.still_open, n(&headers,row,"keeps_open") != 0, "{row:?}");
            assert_eq!(menu.cursor(), n(&headers,row,"after_cursor") as u8, "{row:?}");
            assert_eq!(tick.result_raw, n(&headers,row,"after_raw") as u8, "{row:?}");
            assert_eq!(menu.draft_raw(), n(&headers,row,"after_working") as u8, "{row:?}");
            assert_eq!(tick.select_sounds,n(&headers,row,"se_count") as u8,"{row:?}");
        }
    }

    #[test]
    fn original_c_pending_draft_commit_and_cancel_matrix() {
        let (headers, rows) = csv("oracle/control/working-input.csv");
        assert_eq!(rows.len(),16 * 6 * 16);
        for row in &rows {
            let mut menu = MarkMenu::new(n(&headers,row,"raw") as u8);
            let draft = n(&headers,row,"working") as u8;
            menu.draft = std::array::from_fn(|i| draft & (1 << i) != 0);
            menu.cursor = n(&headers,row,"cursor") as u8;
            let tick = menu.update(&input(n(&headers,row,"keys") as u16));
            assert_eq!(tick.still_open,n(&headers,row,"keeps_open") != 0,"{row:?}");
            assert_eq!(menu.cursor(),n(&headers,row,"after_cursor") as u8,"{row:?}");
            assert_eq!(tick.result_raw,n(&headers,row,"after_raw") as u8,"{row:?}");
            assert_eq!(menu.draft_raw(),n(&headers,row,"after_working") as u8,"{row:?}");
            assert_eq!(tick.select_sounds,n(&headers,row,"se_count") as u8,"{row:?}");
        }
    }

    #[test]
    fn all_960_editor_draws_match_original_gbagfx_source_c_rgba() {
        let expected = rgba_rle("render-oracle/rgba/menu-matrix-960.rgba.rle");
        assert_eq!(expected.len(),10 * 16 * 6 * 64 * 128 * 4);
        for frame in 0..10u8 {
            for raw in 0..16u8 {
                for cursor in 0..6u8 {
                    let mut menu = MarkMenu::new(raw);
                    menu.cursor = cursor;
                    let mut actual = fb();
                    menu.draw(&mut actual,frame);
                    let start = ((usize::from(frame) * 16 + usize::from(raw)) * 6
                                 + usize::from(cursor)) * 64 * 128 * 4;
                    let source = &expected[start..start + 64 * 128 * 4];
                    for y in 0..160usize {
                        for x in 0..240usize {
                            let clear = [19,37,73,255];
                            let pixel = if x >= 176 && (16..144).contains(&y) {
                                let i = ((y-16)*64+x-176)*4;
                                if source[i+3] != 0 { &source[i..i+4] } else { &clear }
                            } else { &clear };
                            assert_eq!(&actual.data[(y*240+x)*4..(y*240+x+1)*4],pixel,
                                       "frame{frame} raw{raw} cursor{cursor} pixel({x},{y})");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn freed_editor_draws_no_obj_and_ignored_keys_do_not_change_draft() {
        let mut menu = MarkMenu::new(0xa5);
        let ignored = input(u16::from(GbButton::Left.bit_mask() | GbButton::Right.bit_mask()
                            | GbButton::Start.bit_mask() | GbButton::Select.bit_mask()));
        assert_eq!(menu.update(&ignored),MarkTick{still_open:true,result_raw:0xa5,select_sounds:0});
        assert_eq!(menu.draft_raw(),5);
        let _ = menu.update(&input(u16::from(GbButton::B.bit_mask())));
        let mut actual = fb();
        let before = actual.data.clone();
        menu.draw(&mut actual,9);
        assert_eq!(actual.data,before);
        assert_eq!(menu.update(&input(u16::from(GbButton::A.bit_mask()))).select_sounds,0);
    }

    #[test]
    fn display_mosaic_matches_archived_mgba_macro_screen_grid_and_clamps() {
        let expected=std::fs::read(path("render-oracle/mgba/mosaic10.rgba")).unwrap();
        let mut sprite=vec![0u8;64*64*4];
        for y in 0..64usize {for x in 0..64usize {if (x+y)%7 != 0 {
            let i=(y*64+x)*4;sprite[i]=x as u8;sprite[i+1]=y as u8;
            sprite[i+2]=(x^y) as u8;sprite[i+3]=255;
        }}}
        for counter in 0..10u8 {
            let mut actual=fb();blit_mosaic(&mut actual,&sprite,64,64,8,16,counter);
            let start=usize::from(counter)*240*160*4;
            compare_full(&actual,&expected[start..start+240*160*4],&format!("mosaic{counter}"));
        }
    }
}
