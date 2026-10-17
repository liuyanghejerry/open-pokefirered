//! Original storage SetMenuTextsForMon/AddMenu/HandleMenuInput.
//! This module does not execute an action; PcMenu owns the selected mon and
//! each action's task, including caller-owned selection sounds on A.
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use crate::mon_markings::blit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Action {
    Cancel = 0, Store = 1, Withdraw = 2, Move = 3, Shift = 4, Place = 5,
    Summary = 6, Release = 7, Mark = 8,
    TakeItem = 12, GiveItem = 13, GiveFromBag = 14, SwitchItem = 15,
    ItemToBag = 16, ItemInfo = 17,
}

impl Action {
    pub fn text(self) -> &'static str {
        match self {
            Self::Cancel => "CANCEL", Self::Store => "STORE", Self::Withdraw => "WITHDRAW",
            Self::Move => "MOVE", Self::Shift => "SHIFT", Self::Place => "PLACE",
            Self::Summary => "SUMMARY", Self::Release => "RELEASE", Self::Mark => "MARK",
            Self::TakeItem => "TAKE", Self::GiveItem | Self::GiveFromBag => "GIVE",
            Self::SwitchItem => "SWITCH", Self::ItemToBag => "BAG", Self::ItemInfo => "INFO",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PopupTick {
    pub answer: Option<Action>,
    pub cancelled: bool,
    pub select_sounds: u8,
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-items/integration/popup-tests.rs"]
mod storage_items_popup_tests;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActionPopup {
    rows: Vec<Action>,
    cursor: usize,
    open: bool,
}

impl ActionPopup {
    /// OPTION_WITHDRAW0, DEPOSIT1, MOVE_MONS2. MOVE_ITEMS3 uses the separate
    /// item menu and therefore cannot create a mon popup or MARK entry here.
    pub fn new(option: u8, area: u8, moving: bool, species_present: bool) -> Option<Self> {
        // Original GetSpeciesAtCursorPosition returns SPECIES_NONE on the
        // title/buttons even if a diagnostic supplies a species there.
        let species_present=species_present && area<2;
        let lead = match option {
            0 if species_present => Action::Withdraw,
            1 if species_present => Action::Store,
            2 if moving => if species_present { Action::Shift } else { Action::Place },
            2 if species_present => Action::Move,
            _ => return None,
        };
        let mut rows = vec![lead, Action::Summary];
        if option == 2 { rows.push(if area == 0 { Action::Withdraw } else { Action::Store }); }
        rows.extend([Action::Mark, Action::Release, Action::Cancel]);
        Some(Self { rows, cursor: 0, open: true })
    }

    /// Original SetMenuTextsForItem. The sprite service owns `moving`: a
    /// retained movingItemId alone is not an active hand-held item.
    pub fn new_items(area: u8, moving: bool, species_present: bool, egg: bool,
                     has_item: bool, mail: bool) -> Option<Self> {
        if egg { return None; }
        let species_present = species_present && area < 2;
        let mut rows = Vec::new();
        if !moving {
            if !has_item {
                if !species_present { return None; }
                rows.push(Action::GiveFromBag);
            } else {
                if !mail { rows.extend([Action::TakeItem, Action::ItemToBag]); }
                rows.push(Action::ItemInfo);
            }
        } else if !has_item {
            if !species_present { return None; }
            rows.push(Action::GiveItem);
        } else {
            if mail { return None; }
            rows.push(Action::SwitchItem);
        }
        rows.push(Action::Cancel);
        Some(Self { rows, cursor: 0, open: true })
    }

    pub fn rows(&self) -> &[Action] { &self.rows }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn is_open(&self) -> bool { self.open }

    /// A breaks before other keys and plays no sound here. B sets cancel,
    /// then may still move the wrapping cursor (Up before Down) and play a
    /// second sound. This unusual combined-key path is original behavior.
    pub fn update(&mut self, input: &InputState) -> PopupTick {
        if !self.open { return PopupTick::default(); }
        if input.is_just_pressed(GbButton::A) {
            self.open = false;
            return PopupTick { answer: Some(self.rows[self.cursor]), ..PopupTick::default() };
        }
        let mut tick = PopupTick::default();
        if input.is_just_pressed(GbButton::B) {
            tick.answer = Some(Action::Cancel);
            tick.cancelled = true;
            tick.select_sounds += 1;
        }
        if input.is_just_pressed(GbButton::Up) {
            self.cursor = if self.cursor == 0 { self.rows.len() - 1 } else { self.cursor - 1 };
            tick.select_sounds += 1;
        } else if input.is_just_pressed(GbButton::Down) {
            self.cursor = (self.cursor + 1) % self.rows.len();
            tick.select_sounds += 1;
        }
        if tick.answer.is_some() { self.open = false; }
        tick
    }

    pub fn geometry(&self) -> (i32, i32, i32, i32) {
        let width = self.rows.iter().map(|row| row.text().len()).max().unwrap_or(0) as i32 + 2;
        let height = self.rows.len() as i32 * 2;
        ((29 - width) * 8, (15 - height) * 8, width * 8, height * 8)
    }

    pub fn draw(&self, fb: &mut FrameBuffer, frame_type: u8) {
        if !self.open { return; }
        use firered_data::mon_markings as art;
        let (x, y, width, height) = self.geometry();
        draw_frame(fb, x, y, width, height, |i| art::user_frame_tile(frame_type, i), art::popup_color(1));
        let colors = [art::popup_color(1), art::popup_color(2), art::popup_color(3)];
        for (i, row) in self.rows.iter().enumerate() {
            draw_copy1(fb, row.text(), x + 8, y + 2 + i as i32 * 16,
                       (x, y, width, height), colors);
        }
        draw_copy1(fb, "▶", x, y + 2 + self.cursor as i32 * 16,
                   (x, y, width, height), colors);
    }

    pub fn debug(&self) -> serde_json::Value {
        let (x, y, w, h) = self.geometry();
        serde_json::json!({"rows":self.rows.iter().map(|r|*r as u8).collect::<Vec<_>>(),
                          "cursor":self.cursor,"open":self.open,"x":x,"y":y,"w":w,"h":h})
    }
}

/// Storage's window1 uses a standard frame/palette13, unlike the action
/// popup's user frame/palette14. Copy1 glyphs are clipped to144x16 pixels.
pub(crate) fn draw_storage_message(fb: &mut FrameBuffer, text: &str) {
    use firered_data::mon_markings as art;
    draw_frame(fb, 88, 136, 144, 16, art::message_frame_tile, art::message_color(1));
    draw_copy1(fb, text, 88, 138, (88, 136, 144, 16),
               [art::message_color(1), art::message_color(2), art::message_color(3)]);
}

/// `ShowYesNoWindow` uses the selected user frame (BG palette14) around
/// window(24,11),5x4. COPY1's newline and cursor pitch are14, unlike the
/// action popup's explicit16. Core owns the menu's NEW-key input and removal.
pub(crate) fn draw_storage_yes_no(fb: &mut FrameBuffer, choice: u8, frame_type: u8) {
    use firered_data::mon_markings as art;
    draw_frame(fb, 192, 88, 40, 32, |i| art::user_frame_tile(frame_type, i), art::popup_color(1));
    let colors = [art::popup_color(1), art::popup_color(2), art::popup_color(3)];
    draw_copy1(fb, "YES\nNO", 200, 90, (192, 88, 40, 32), colors);
    draw_copy1(fb, "▶", 192, 90 + i32::from(choice.min(1)) * 14,
               (192, 88, 40, 32), colors);
}

fn draw_frame<F>(fb: &mut FrameBuffer, x: i32, y: i32, width: i32, height: i32, tile: F, fill: [u8; 3])
where F: Fn(usize) -> &'static [u8] {
    for row in 0..height / 8 + 2 {
        for col in 0..width / 8 + 2 {
            let edge_y = if row == 0 { 0 } else if row == height / 8 + 1 { 2 } else { 1 };
            let edge_x = if col == 0 { 0 } else if col == width / 8 + 1 { 2 } else { 1 };
            if edge_x != 1 || edge_y != 1 {
                blit(fb, tile((edge_y * 3 + edge_x) as usize), 8, 8,
                     x - 8 + col * 8, y - 8 + row * 8);
            }
        }
    }
    for py in y..y + height {
        for px in x..x + width {
            if (0..240).contains(&px) && (0..160).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(fill[0], fill[1], fill[2]));
            }
        }
    }
}

/// FONT_NORMAL_COPY_1 shares Latin glyph art with NORMAL, but its width table
/// and letterSpacing0 are distinct. The original copies only width×14 pixels
/// and paints bgColor1 into source shades0/3.
pub(crate) fn draw_copy1(fb: &mut FrameBuffer, text: &str, x: i32, y: i32,
              clip: (i32, i32, i32, i32), colors: [[u8; 3]; 3]) {
    let (left, top, width, height) = clip;
    let mut pen = x;
    let mut line_y = y;
    for ch in text.chars() {
        if ch == '\n' { pen = x; line_y += 14; continue; }
        let Some(code) = firered_data::LatinFont::code_char(ch) else { continue; };
        let glyph_width = firered_data::mon_markings::copy1_width(code);
        for dy in 0..14usize {
            for dx in 0..glyph_width {
                let (px, py) = (pen + dx as i32, line_y + dy as i32);
                if px < left || px >= left + width || py < top || py >= top + height
                    || !(0..240).contains(&px) || !(0..160).contains(&py) { continue; }
                let shade = firered_data::LatinFont::shade(code, dx, dy);
                let color = colors[if shade == 1 { 1 } else if shade == 2 { 2 } else { 0 }];
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(color[0], color[1], color[2]));
            }
        }
        pen += glyph_width as i32;
    }
}

/// TilemapUtil_SetRect/Move use a growing source rectangle whose top rows
/// land at screen y0. Draw this BG1 plane after priority2 box icons, before
/// priority1 party icons/hand. Slot0 always uses the initial filled tiles.
pub(crate) fn draw_party_overlay(fb: &mut FrameBuffer, occupancy: u8, shown_steps: u8) {
    use firered_data::mon_markings as art;
    let mut map = [0u16; 12 * 22];
    for (i, pair) in art::party_map().chunks_exact(2).enumerate() {
        map[i] = u16::from_le_bytes([pair[0], pair[1]]);
    }
    for slot in 1..6usize {
        let patch = art::party_slot_map(occupancy & (1 << slot) != 0);
        let start = 12 * (3 * (slot - 1) + 1) + 7;
        for row in 0..3 {
            for col in 0..4 {
                let i = (row * 4 + col) * 2;
                map[start + row * 12 + col] = u16::from_le_bytes([patch[i], patch[i + 1]]);
            }
        }
    }
    let start_row = 20 - usize::from(shown_steps.min(20));
    for row in start_row..22 {
        for col in 0..12 {
            let entry = map[row * 12 + col];
            let index = usize::from(entry & 1023);
            if index < 256 { continue; }
            let tile = art::party_tile(index - 256);
            for dy in 0..8usize {
                for dx in 0..8usize {
                    let sx = if entry & 1024 != 0 { 7 - dx } else { dx };
                    let sy = if entry & 2048 != 0 { 7 - dy } else { dy };
                    let i = (sy * 8 + sx) * 4;
                    let (px, py) = (80 + col * 8 + dx, (row - start_row) * 8 + dy);
                    if tile[i + 3] != 0 && py < 160 {
                        fb.set_pixel(px as u32, py as u32, Rgba::rgb(tile[i], tile[i + 1], tile[i + 2]));
                    }
                }
            }
        }
    }
}

/// Original seven choose-box OBJs. PrintStringToBufferCopyNow writes each
/// name/count rectangle into the64x64 center sprite's own tile rows.
pub(crate) fn draw_choose_box(fb: &mut FrameBuffer, name: &str, count: usize, frame: u32) {
    use firered_data::mon_markings as art;
    blit(fb, art::choose_box_center(), 64, 64, 128, 64);
    for i in 0..4 {
        let x = if i < 2 { 120 } else { 192 };
        let y = if i % 2 == 0 { 64 } else { 96 };
        blit(fb, art::choose_box_corner(i), 8, if i % 2 == 0 { 32 } else { 16 }, x, y);
    }
    let arrow_step = ((frame / 4) % 6) as i32;
    blit(fb, art::choose_box_arrow(0), 8, 16, 120 - arrow_step, 80);
    blit(fb, art::choose_box_arrow(1), 8, 16, 192 + arrow_step, 80);
    let colors = [art::choose_box_color(4), art::choose_box_color(15), art::choose_box_color(14)];
    let text = format!("{:<8}", name.chars().take(8).collect::<String>());
    let count_text = format!("{:>2}", count.min(30));
    for (text, x, y, width) in [(text.as_str(), 128, 72, 64),
                               (count_text.as_str(), 152, 88, 16),
                               ("/30", 168, 88, 24)] {
        for py in y..y + 16 {
            for px in x..x + width {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(colors[0][0], colors[0][1], colors[0][2]));
            }
        }
        draw_copy1(fb, text, x, y + 2, (x, y, width, 16), colors);
    }
}

/// PrintDisplayMonInfo's normal mon mode, using window0 at(0,88),72x56.
/// Egg/Bad Egg blank species/gender/item lines. The source FONT_NORMAL has
/// spacing1; the item row uses FONT_SMALL at its actual screen y132.
pub(crate) fn draw_storage_display_text(fb: &mut FrameBuffer, mon: &firered_data::Mon) {
    draw_storage_display_text_mode(fb, mon, false);
}

pub(crate) fn draw_storage_item_display_text(fb: &mut FrameBuffer, mon: &firered_data::Mon) {
    draw_storage_display_text_mode(fb, mon, true);
}

fn draw_storage_display_text_mode(fb: &mut FrameBuffer, mon: &firered_data::Mon, items: bool) {
    use firered_data::mon_markings as art;
    let bg=art::display_color(1);
    for y in 88..144u32 {
        for x in 0..72u32 {fb.set_pixel(x,y,Rgba::rgb(bg[0],bg[1],bg[2]));}
    }
    let colors=[bg,art::display_color(2),art::display_color(3)];
    let codes=|text:&str|firered_data::LatinFont::expand_codes(text);
    let egg=mon.is_egg || mon.is_bad_egg;
    let name=if mon.is_bad_egg {"Bad EGG"} else if mon.is_egg {"EGG"} else {mon.display_name()};
    let y_shift = if items { 15 } else { 0 };
    draw_display_codes(fb,&codes(name),6,88 + y_shift,colors,false);
    if egg {return;}
    draw_display_codes(fb,&codes(&format!("/{}",firered_data::pokedex::species_display_name(&mon.species))),6,102 + y_shift,colors,false);
    let female=if mon.species=="NIDORAN_F" || mon.species=="NIDORAN_M" {None} else {mon.female};
    let (gender,palette)=match female {
        Some(false)=>(crate::battle::CHAR_MALE,[bg,art::display_color(4),art::display_color(5)]),
        Some(true)=>(crate::battle::CHAR_FEMALE,[bg,art::display_color(6),art::display_color(7)]),
        None=>(0,colors),
    };
    let gender_width=draw_display_codes(fb,&[gender],10,116 + y_shift,palette,false);
    let mut level=vec![0,firered_data::LV_GLYPH];
    level.extend(codes(&mon.level.to_string()));
    level.push(0);
    draw_display_codes(fb,&level,10+gender_width,116 + y_shift,colors,false);
    if let Some(item)=&mon.held_item {
        let label=firered_data::ItemDb::shared().display_name(item);
        draw_display_codes(fb,&codes(&label),6,if items {88} else {132},colors,true);
    }
}

fn draw_display_codes(fb:&mut FrameBuffer,codes:&[u16],x:i32,y:i32,
                      colors:[[u8;3];3],small:bool)->i32 {
    let mut pen=x;
    for &code in codes {
        let width=if small {firered_data::SmallFont::width(code)} else {firered_data::LatinFont::width(code)};
        for dy in 0..if small {13} else {14} {
            for dx in 0..width {
                let (px,py)=(pen+dx as i32,y+dy as i32);
                if !(0..72).contains(&px) || !(88..144).contains(&py) {continue;}
                let shade=if small {firered_data::SmallFont::shade(code,dx,dy)} else {firered_data::LatinFont::shade(code,dx,dy)};
                let c=colors[if shade==1 {1}else if shade==2 {2}else {0}];
                fb.set_pixel(px as u32,py as u32,Rgba::rgb(c[0],c[1],c[2]));
            }
        }
        pen+=width as i32+if small {0}else {1};
    }
    pen-x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mon_markings::test_support::*;

    fn action(raw: u8) -> Action {
        [Action::Cancel,Action::Store,Action::Withdraw,Action::Move,Action::Shift,
         Action::Place,Action::Summary,Action::Release,Action::Mark][usize::from(raw)]
    }

    #[test]
    fn popup_options_and_geometry_match_original_c_all64_cases() {
        let (headers,rows)=csv("oracle/control/menu-layout.csv");
        assert_eq!(rows.len(),64);
        for row in &rows {
            let popup=ActionPopup::new(n(&headers,row,"option") as u8,n(&headers,row,"area") as u8,
                                       n(&headers,row,"moving") != 0,n(&headers,row,"species") != 0);
            assert_eq!(popup.is_some(),n(&headers,row,"available") != 0,"{row:?}");
            if let Some(popup)=popup {
                let expected:Vec<_>=text(&headers,row,"items").split('|').map(|s|action(s.parse().unwrap())).collect();
                assert_eq!(popup.rows(),expected,"{row:?}");
                assert_eq!(popup.geometry(),(n(&headers,row,"tile_left") as i32*8,
                                             n(&headers,row,"tile_top") as i32*8,
                                             n(&headers,row,"width") as i32*8,
                                             n(&headers,row,"height") as i32*8),"{row:?}");
            }
        }
    }

    #[test]
    fn original_c_popup_a_priority_b_direction_sounds_and_wrap() {
        let (headers,rows)=csv("oracle/control/popup-input.csv");
        assert_eq!(rows.len(),6*16);
        for row in &rows {
            let mut popup=ActionPopup::new(2,0,false,true).unwrap();
            popup.cursor=n(&headers,row,"cursor") as usize;
            let tick=popup.update(&input(n(&headers,row,"keys") as u16));
            let expected=n(&headers,row,"result");
            let answer=if expected >= 0 {Some(action(expected as u8))}
                       else if expected == -1 {Some(Action::Cancel)} else {None};
            assert_eq!(tick.answer,answer,"{row:?}");
            assert_eq!(tick.cancelled,expected == -1,"{row:?}");
            assert_eq!(tick.select_sounds,n(&headers,row,"se_count") as u8,"{row:?}");
            assert_eq!(popup.cursor,n(&headers,row,"after_cursor") as usize,"{row:?}");
            assert_eq!(popup.open,n(&headers,row,"menu_visible") != 0,"{row:?}");
        }
    }

    #[test]
    fn all460_popup_original_rgba_and_copy1_glyphs() {
        let expected=rgba_rle("render-oracle/rgba/popup-all.rgba.rle");
        let metadata:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(
            path("render-oracle/rgba/popup-all.json")).unwrap()).unwrap();
        let cases=metadata.as_array().unwrap();
        assert_eq!(cases.len(),460);
        assert_eq!(expected.len(),cases.len()*240*160*4);
        for (index,case) in cases.iter().enumerate() {
            let rows=case["actions"].as_array().unwrap().iter()
                .map(|v|action(v.as_u64().unwrap() as u8)).collect();
            let popup=ActionPopup{rows,cursor:case["cursor"].as_u64().unwrap() as usize,open:true};
            let mut actual=fb();popup.draw(&mut actual,case["frame"].as_u64().unwrap() as u8);
            compare_full(&actual,&expected[index*240*160*4..(index+1)*240*160*4],&case.to_string());
        }
    }

    #[test]
    fn party64_occupancies_and_all21_slide_rects_match_original_c_tilemaps() {
        let expected=rgba_rle("render-oracle/rgba/party64.rgba.rle");
        assert_eq!(expected.len(),64*96*176*4);
        for occupancy in 0..64u8 {
            let source=&expected[usize::from(occupancy)*96*176*4..(usize::from(occupancy)+1)*96*176*4];
            for step in 0..=20u8 {
                let mut actual=fb();draw_party_overlay(&mut actual,occupancy,step);
                let source_row=20-usize::from(step);
                for y in 0..160usize {
                    for x in 0..240usize {
                        let clear=[19,37,73,255];
                        let pixel=if (80..176).contains(&x) && y<(2+usize::from(step))*8 {
                            let off=((source_row*8+y)*96+x-80)*4;
                            if source[off+3] != 0 {&source[off..off+4]} else {&clear}
                        } else {&clear};
                        assert_eq!(&actual.data[(y*240+x)*4..(y*240+x+1)*4],pixel,
                                   "occupancy{occupancy} step{step} ({x},{y})");
                    }
                }
            }
        }
    }

    #[test]
    fn all72_choose_box_source_corner_vectors_arrows_and_text() {
        let expected=rgba_rle("render-oracle/rgba/choose-all.rgba.rle");
        let metadata:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(
            path("render-oracle/rgba/choose-all.json")).unwrap()).unwrap();
        let cases=metadata.as_array().unwrap();assert_eq!(cases.len(),72);
        for (index,case) in cases.iter().enumerate() {
            let mut actual=fb();draw_choose_box(&mut actual,case["name"].as_str().unwrap(),
                case["count"].as_u64().unwrap() as usize,case["frame"].as_u64().unwrap() as u32);
            compare_full(&actual,&expected[index*240*160*4..(index+1)*240*160*4],&case.to_string());
        }
    }

    #[test]
    fn storage_message_original_standard_frame_palette_and_window_clip() {
        let expected=std::fs::read(path("render-oracle/rgba/message-mark.rgba")).unwrap();
        let mut actual=fb();draw_storage_message(&mut actual,"Mark your POKéMON.");
        compare_full(&actual,&expected,"mark message");
        let mut clipped=fb();draw_storage_message(&mut clipped,"ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOPQRSTUVWXYZ");
        for y in 136..152usize {
            for x in 232..240usize {
                assert_eq!(&clipped.data[(y*240+x)*4..(y*240+x+1)*4],
                           &actual.data[(y*240+x)*4..(y*240+x+1)*4],"message must clip to inner width");
            }
        }
    }

    #[test]
    fn seven_display_panels_match_original_font_palette_layout_and_egg_branches() {
        let cases:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(
            path("render-oracle/rgba/display-cases.json")).unwrap()).unwrap();
        assert_eq!(cases.as_array().unwrap().len(),7);
        for (index,case) in cases.as_array().unwrap().iter().enumerate() {
            let mut mon=firered_data::Mon::new(firered_data::Pokedex::shared(),
                case["species"].as_str().unwrap(),case["level"].as_u64().unwrap() as u8,&[]);
            mon.nickname=case["nickname"].as_str().unwrap().to_owned();
            mon.female=case["female"].as_bool();
            mon.held_item=case["held_item"].as_str().map(str::to_owned);
            mon.is_egg=case["is_egg"].as_bool().unwrap();
            mon.is_bad_egg=case["is_bad_egg"].as_bool().unwrap();
            let expected=std::fs::read(path(&format!("render-oracle/rgba/display-case{index}.rgba"))).unwrap();
            let mut actual=fb();draw_storage_display_text(&mut actual,&mon);
            compare_full(&actual,&expected,&case.to_string());
        }
    }
}
