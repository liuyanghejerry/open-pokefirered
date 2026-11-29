use super::*;

/// End-credits presentation. Staff pages and the scene sequence/timing are
/// editable data; A advances staff pages, copyright advances after its hold,
/// and THE END waits for A/B before restoring the field.
pub(crate) struct AuthoredCreditsScreen {
    pub(super) timeline: Option<credits_timeline::Timeline>,
    pub(super) female: bool,
    pub(super) page: usize,
    pub(super) frame: u32,
    /// Scene ground scroll offset (M340): the backdrop crawls downward.
    pub(super) scroll: u32,
}

impl AuthoredCreditsScreen {
    pub(super) fn new() -> Self {
        Self {
            timeline: None,
            female: false,
            page: 0,
            frame: 0,
            scroll: 0,
        }
    }

    pub(super) fn new_authored(female:bool)->Self{
        let mut screen=Self::new();
        screen.female=female;
        if credits_timeline::config()["enabled"].as_bool().unwrap_or(false){screen.timeline=Some(credits_timeline::Timeline::new(female));}
        screen
    }

    /// Returns false when the roll is over.
    pub(super) fn update(&mut self, input: &InputState) -> bool {
        if let Some(timeline)=&mut self.timeline{let running=timeline.update(input);self.page=timeline.index;self.frame=timeline.frame;self.scroll=timeline.clock;return running;}
        let pages = firered_data::credits::pages();
        self.scroll = self.scroll.wrapping_add(1);
        if self.page == pages.len() {
            self.frame += 1;
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) || self.frame>=firered_data::credits::playback().copyright_frames {self.page+=1;self.frame=0;}
            return true;
        }
        if self.page > pages.len() {
            // THE END page: WAITBUTTON — any of A/B closes.
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                return false;
            }
            return true;
        }
        // A skips to the next page instantly.
        if input.is_just_pressed(GbButton::A) {
            self.page += 1;
            self.frame = 0;
            return true;
        }
        self.frame += 1;
        if self.frame >= firered_data::credits::playback().page_frames {
            self.frame = 0;
            self.page += 1;
        }
        true
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        if let Some(timeline)=&self.timeline{timeline.draw(fb);return;}
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::BLACK);
            }
        }
        let pages = firered_data::credits::pages();
        if self.page < pages.len() {
            let playback = firered_data::credits::playback();
            if let Some((scene, ordinal)) = playback.scene(self.page) {
                let ground = match scene.ground.as_str() {
                    "cycle" => Some(ordinal % 3),
                    "city" => Some(0), "dirt" => Some(1), "grass" => Some(2),
                    _ => None,
                };
                if let Some(index) = ground {
                    let gnd = &firered_data::credits::grounds()[index];
                    let pose = (self.scroll as u64 * playback.scroll_speed as u64 / 8 % 8) as usize;
                    let stride=gnd.w as usize*32*4;
                    Self::draw_scene_art(fb,gnd.w,32,&gnd.pixels[pose*stride..(pose+1)*stride],scene.x-32,scene.y+54);
                }
                if scene.halo {
                    let (w,h,pixels)=firered_data::credits::circle();
                    Self::draw_scene_art(fb,w,h,pixels,scene.x-80,scene.y-24);
                }
                let sprite_name = if self.female && matches!(scene.sprite.as_str(), "player" | "player_male") {
                    "player_female"
                } else if !self.female && scene.sprite == "player" {
                    "player_male"
                } else {
                    scene.sprite.as_str()
                };
                let art=if sprite_name=="white_circle" {Some(firered_data::credits::circle())} else {firered_data::credits::scene_sprite(sprite_name)};
                if let Some((w,h,pixels)) = art {
                    let (h,pixels) = if matches!(sprite_name,"player_male"|"player_female"|"rival") {
                        let pose = (self.scroll / scene.frame_ticks.max(1)) as usize % 6;
                        let stride = w as usize * 64 * 4;
                        (64,&pixels[pose*stride..(pose+1)*stride])
                    } else { (h,pixels) };
                    Self::draw_scene_art(fb,w,h,pixels,scene.x-w as i32/2,scene.y);
                }
            }
            Self::draw_staff_page(fb,&pages[self.page],10,20,120);
        } else {
            // CreditsClosingText THE END page — the ROM's own art
            // (graphics/credits/*.png and their tilemaps), one full page at a time.
            let name=if self.page==pages.len(){"credits_copyright"}else{"credits_the_end"};
            Self::draw_image_scaled(fb,name,240,160,1,0);
        }
    }
    pub(super) fn draw_staff_page(fb:&mut FrameBuffer,page:&firered_data::credits::CreditsPage,y:i32,line_height:i32,center:i32){
        let ink=Rgba::rgb(0xF8,0xF8,0xF8);
        for text in [&page.title,&page.names]{for (row,line) in text.split('\n').take(7).enumerate(){let line=Self::staff_line(line);crate::battle::draw_text(fb,(center*2-Self::line_px(&line))/2,y+row as i32*line_height,&line,ink);}}
    }

    /// Blit a centered RGBA raster (M314 asset extraction) scaled ×scale.
    pub(super) fn draw_image_scaled(fb: &mut FrameBuffer, name: &str, w: u32, h: u32, scale: i32, y0:i32) {
        let (w, h) = (w as i32 * scale, h as i32 * scale);
        let x0 = (SCREEN_W - w) / 2;
        let Some(img) = firered_data::credits_image(name) else {
            return;
        };
        let bin = img.pixels;
        for yy in 0..h {
            for xx in 0..w {
                let i = (((yy / scale) as usize) * (w as usize / scale as usize)
                    + (xx / scale) as usize)
                    * 4;
                let px = &bin[i..i + 4];
                if px[3] != 0 {
                    fb.set_pixel((x0 + xx) as u32, (y0 + yy) as u32, {
                        Rgba::new(px[0], px[1], px[2], 255)
                    });
                }
            }
        }
    }


    pub(super) fn draw_scene_art(fb: &mut FrameBuffer, w:u32, h:u32, pixels:&[u8], x:i32, y:i32) {
        for sy in 0..h as i32 { for sx in 0..w as i32 {
            let (dx,dy) = (x+sx,y+sy);
            if !(0..SCREEN_W).contains(&dx) || !(0..SCREEN_H).contains(&dy) { continue; }
            let i = (sy as usize*w as usize+sx as usize)*4;
            let p = &pixels[i..i+4];
            if p[3] != 0 { fb.set_pixel(dx as u32,dy as u32,Rgba::new(p[0],p[1],p[2],255)); }
        }}
    }

    /// Native CLEAR_TO padding is redundant when each staff line is centered.
    pub(super) fn staff_line(line: &str) -> String {
        let mut result = line.to_string();
        while let Some(start) = result.find("{CLEAR_TO 0x") {
            let Some(relative_end) = result[start..].find('}') else { break };
            result.replace_range(start..=start + relative_end, "");
        }
        result
    }

    /// Pixel width of a single line at the dialog font metrics.
    pub(super) fn line_px(s: &str) -> i32 {
        use firered_data::font::LatinFont;
        LatinFont::expand_codes(s).into_iter()
            .map(|code| LatinFont::width(code) as i32 + 1)
            .sum()
    }
}
