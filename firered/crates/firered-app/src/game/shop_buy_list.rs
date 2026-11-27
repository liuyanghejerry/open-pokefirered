//! Original shop.c / list_menu.c buy windows and native shop frame resources.
//! List BG pixels, description and cursor selection publish together at VBlank.
use super::*;
use super::shop_menu::ShopMenu;
const GFX: &[u8] = include_bytes!("../../../../assets/shop_buy_native/frame.4bpp");
const PAL: &[u8] = include_bytes!("../../../../assets/shop_buy_native/frame.gbapal");
const NORMAL: &[u8] = include_bytes!("../../../../assets/shop_buy_native/normal.bin");
const TM: &[u8] = include_bytes!("../../../../assets/shop_buy_native/tm.bin");
#[derive(Clone, Copy, PartialEq, Eq)]
struct Selection { cursor: usize, top: usize, message: bool }
#[derive(Default)]
pub(super) struct BuyList {
    cpu: Option<Selection>, visible: Option<Selection>,
    cpu_objects: Option<Selection>, visible_objects: Option<Selection>,
    cpu_arrow_top: Option<usize>, visible_arrow_top: Option<usize>,
    cpu_windows: Vec<(i32,i32,TextWindow)>, windows: Vec<(i32,i32,TextWindow)>,
    pending: bool, delay_vblanks: u8, cpu_frame: u32, frame: u32,
    prepared_frames: Option<[Vec<u8>;2]>,
}
fn print(w: &mut TextWindow,x:i32,y:i32,raw:&[u8],font:u8,colors:[u8;3]) {
    crate::native_menu_text::walk_text(raw,font,colors,|px,py,c|w.set(x+px,y+py,c))
        .expect("native shop window text");
}
fn literal(s:&str)->Vec<u8> {firered_data::field_text_native::literal(s).expect("native shop literal")}
fn draw_pixels(fb:&mut FrameBuffer,x:i32,y:i32,w:&TextWindow) {
    for py in 0..w.height() {for px in 0..w.width() {
        let c=w.at(px,py);if c==0 {continue;}
        let [r,g,b]=firered_data::text_codes::WINDOW_PALETTE[usize::from(c)];
        fb.set_pixel((x+px as i32) as u32,(y+py as i32) as u32,Rgba::rgb(r,g,b));
    }}
}
fn draw_frame(fb:&mut FrameBuffer,tm:bool,message:bool) {
    let map=if tm {TM}else{NORMAL};
    for y in 0..160usize {for x in 0..240usize {
        let at=(y/8*32+x/8)*2;let entry=u16::from_le_bytes([map[at],map[at+1]]);
        if entry==0 {continue;} // BuyMenuCopyTilemapData leaves the map view here.
        let sx=if entry&0x400!=0 {7-x%8}else{x%8};let sy=if entry&0x800!=0 {7-y%8}else{y%8};
        let at=usize::from(entry&1023)*32+sy*4+sx/2;
        let c=(GFX[at]>>((sx&1)*4))&15;if c==0 {continue;}
        let bank=usize::from(message&&y>=if tm {96}else{112});
        let at=bank*32+usize::from(c)*2;let v=u16::from_le_bytes([PAL[at],PAL[at+1]]);
        let rgb=|n:u16|((n&31)<<3|((n&31)>>2)) as u8;
        fb.set_pixel(x as u32,y as u32,Rgba::rgb(rgb(v),rgb(v>>5),rgb(v>>10)));
    }}
}
impl ShopMenu {
    /// Display refreshes crossed by BuyMenuDrawGraphics and ListMenuInit.
    /// The variable work is the first description and the visible names with
    /// their five-character prices. The fixed work also loads the map view.
    /// Calibrated against all 23 retail stock lists (including the TM counter).
    pub(super) fn buy_graphics_vblanks(&self) -> u8 {
        let rows = crate::studio_ui::shop_rows(self.tm_mart);
        let mut glyphs = self.stock.first().and_then(|item| self.items.description(item))
            .map_or(0, |description| description.chars().count());
        for item in self.stock.iter().take(rows) {
            glyphs += self.items.display_name(item).chars().count() + 5;
        }
        if self.stock.len() < rows { glyphs += "CANCEL".len(); }
        ((glyphs + 62 - usize::from(self.tm_mart)) / 20).min(usize::from(u8::MAX)) as u8
    }

    /// The selected item's text is drawn synchronously before CB2 can build
    /// the new OAM. Scrolling the list also prints a new name and price.
    pub(super) fn buy_description_vblanks(&self, scrolled: bool) -> u8 {
        let text = self.stock.get(self.cursor).and_then(|item| self.items.description(item))
            .unwrap_or("Quit shopping.");
        let refreshes = text.chars().count().div_ceil(20) + usize::from(scrolled);
        refreshes.clamp(1, usize::from(u8::MAX)) as u8
    }

    /// Header-free ListMenuUpdateSelectedRowIndexAndScrollOffset. The two
    /// thresholds differ: six-row DOWN holds row3, UP holds row2.
    pub(super) fn move_buy_cursor(&mut self,down:bool) {
        let (_,shown,last)=self.scroll_window(self.stock.len());
        let row=self.cursor-self.scroll_top;
        let mut row=row;
        if down {
            let threshold=if shown==1 {0}else{shown.div_ceil(2)};
            if self.scroll_top==last {row=(row+1).min(shown-1);}
            else if row<threshold {row+=1;}
            else {self.scroll_top+=1;row=threshold;}
        } else {
            let threshold=if shown==1 {0}else{shown-shown.div_ceil(2)-1};
            if self.scroll_top==0 {row=row.saturating_sub(1);}
            else if row>threshold {row-=1;}
            else {self.scroll_top-=1;row=threshold;}
        }
        self.cursor=self.scroll_top+row;
    }
    pub(super) fn queue_buy_list(&mut self) {
        let selection=Selection {cursor:self.cursor,top:self.scroll_top,message:self.buy_printer.is_some()};
        // Task_ScrollIndicatorArrowPair (priority 0) runs before Task_BuyMenu
        // (priority 8): arrow visibility observes the previous callback's top,
        // and newly created arrows after a message start invisible for 1 frame.
        let returning_from_msg = self.buy_list.delay_vblanks > 0
            || self.buy_list.visible_objects.is_some_and(|v| v.message);
        self.buy_list.cpu_arrow_top = if selection.message || returning_from_msg {
            None
        } else {
            match self.buy_list.cpu_objects {
                None => Some(selection.top),
                Some(prev) if prev.message => None,
                Some(prev) => Some(prev.top),
            }
        };
        self.buy_list.cpu_frame=if selection.message {0} else if self.buy_list.cpu_objects.is_none_or(|s|s.message) {0} else {self.buy_list.cpu_frame.wrapping_add(1)};
        self.buy_list.cpu_objects = Some(selection);
        self.queue_buy_background();
    }

    pub(super) fn queue_buy_background(&mut self) {
        let selection=Selection {cursor:self.cursor,top:self.scroll_top,message:self.buy_printer.is_some()};
        if self.buy_list.cpu==Some(selection) {return;}
        let mut windows=Vec::new();
        let rows=crate::studio_ui::shop_rows(self.tm_mart);
        let mut list=TextWindow::new(136,rows*16,0);
        for (row,item) in (selection.top..=self.stock.len()).take(rows).enumerate() {
            let y=2+row as i32*16;
            if let Some(name)=self.stock.get(item) {
                let price=self.items.get(name).map_or(0,|d|d.price);
                // BuyMenuPrintPriceInList pads BEFORE the currency sign.
                let digits=price.to_string();
                let text=format!("{}¥{}"," ".repeat(4usize.saturating_sub(digits.len())),digits);
                print(&mut list,105,y,&literal(&text),0,[0,2,3]);
                print(&mut list,9,y,&firered_data::field_text_native::authored_source(&self.items.display_name(name)).expect("original item name"),2,[0,2,3]);
            } else {print(&mut list,9,y,&literal("CANCEL"),2,[0,2,3]);}
        }
        print(&mut list,1,2+(selection.cursor-selection.top) as i32*16,&[0xef,255],2,
            if selection.message {[0,3,2]}else{[0,2,3]});
        windows.push((88,8,list));
        if !selection.message {
            let mut desc=TextWindow::new(if self.tm_mart {144}else{200},if self.tm_mart {64}else{48},0);
            let text=self.stock.get(selection.cursor).and_then(|n|self.items.description(n)).unwrap_or("Quit shopping.");
            for (i,line) in text.split('\n').enumerate() {
                print(&mut desc,if self.tm_mart {2}else{0},3+i as i32*if self.tm_mart {14}else{15},&firered_data::field_text_native::authored_source(line).expect("original item description"),2,[0,1,2]);
            }
            windows.push((if self.tm_mart {96}else{40},if self.tm_mart {96}else{112},desc));
        }
        if self.tm_mart {
            let mut name=TextWindow::new(80,32,0);
            if let Some(item)=self.stock.get(selection.cursor) {
                let number=item.chars().filter(|c|c.is_ascii_digit()).collect::<String>();
                let mut raw=firered_data::field_text_native::source("gText_NumberClear01").expect("original TM number prefix").to_vec();raw.pop();
                raw.extend(literal(&format!("{:02}",number.parse::<u16>().unwrap_or(0))));
                print(&mut name,0,0,&raw,0,[0,2,3]);
                let mv=self.items.get(item).and_then(|d|d.teach.as_deref()).unwrap_or("");
                print(&mut name,0,16,&literal(crate::battle::move_label(mv)),2,[0,2,3]);
            } else {
                print(&mut name,0,0,&literal("---"),0,[0,2,3]);
                print(&mut name,0,16,&literal("-------"),2,[0,2,3]);
            }
            windows.push((8,112,name));
        }
        self.buy_list.cpu=Some(selection);self.buy_list.cpu_windows=windows;self.buy_list.pending=true;
    }
}
impl BuyList {
    pub(super) fn prepare(&mut self,tm:bool) {
        self.prepared_frames=Some(std::array::from_fn(|message| {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT);
            draw_frame(&mut fb,tm,message!=0);fb.data
        }));
    }
    pub(super) fn debug(&self)->serde_json::Value {
        serde_json::json!({"cpu_top":self.cpu.map(|s|s.top),"visible_top":self.visible.map(|s|s.top),
            "resources_loaded":self.prepared_frames.is_some(),
            "cpu_cursor":self.cpu.map(|s|s.cursor),"visible_cursor":self.visible.map(|s|s.cursor),
            "visible_message":self.visible.map(|s|s.message),"pending":self.pending,"arrow_frame":self.frame})
    }
    pub(super) fn delay_publish(&mut self, vblanks: u8) {
        self.delay_vblanks = vblanks;
    }
    pub(super) fn vblank(&mut self) {
        if self.delay_vblanks > 0 {
            self.delay_vblanks -= 1;
            // BuyMenuPrintCursor copies Window 4's GFX immediately before the
            // scheduled BG0/BG1 tilemap copies clear the message window.
            if let (Some(list), Some(dst)) = (self.cpu_windows.first(), self.windows.first_mut()) {
                *dst = list.clone();
            }
            return;
        }
        if self.pending {self.visible=self.cpu;self.windows=self.cpu_windows.clone();self.pending=false;}
        self.visible_objects = self.cpu_objects;
        self.visible_arrow_top = self.cpu_arrow_top;
        // The first AnimateSprites selects the arrow animation. The next
        // callback uses sine position zero before advancing its phase.
        self.frame = self.cpu_frame.saturating_sub(2);
    }
    pub(super) fn draw(&self,fb:&mut FrameBuffer,shop:&ShopMenu) {
        self.draw_bg(fb,shop);self.draw_obj(fb,shop);
    }
    pub(super) fn draw_bg(&self,fb:&mut FrameBuffer,shop:&ShopMenu) {
        let Some(s)=self.visible else{return;};
        if let Some(frames)=&self.prepared_frames {
            for (dst,src) in fb.data.chunks_exact_mut(4).zip(frames[usize::from(s.message)].chunks_exact(4)) {
                if src[3]!=0 {dst.copy_from_slice(src);}
            }
        } else {draw_frame(fb,shop.tm_mart,s.message);}
        for (x,y,w) in &self.windows {
            for py in 0..w.height() {for px in 0..w.width() {
                let (sx, sy) = (*x + px as i32, *y + py as i32);
                if shop.buy_windows.covers_bg0(sx, sy) {continue;}
                let c=w.at(px,py);if c==0 {continue;}
                let [r,g,b]=firered_data::text_codes::WINDOW_PALETTE[usize::from(c)];
                fb.set_pixel(sx as u32,sy as u32,Rgba::rgb(r,g,b));
            }}
        }
    }
    pub(super) fn draw_obj(&self,fb:&mut FrameBuffer,shop:&ShopMenu) {
        let Some(s)=self.visible_objects else{return;};
        if !s.message {
            if let Some(top)=self.visible_arrow_top {
                let (_,_,last)=shop.scroll_window(shop.stock.len());
                if top>0 {crate::battle::draw_scroll_arrow(fb,152,0,2,self.frame,1);}
                if top<last {crate::battle::draw_scroll_arrow(fb,152,if shop.tm_mart {80}else{96},3,self.frame,-1);}
            }
            if !shop.tm_mart {
                let icon=shop.stock.get(s.cursor).and_then(|n|shop.items.icon(n)).or_else(||shop.items.cancel_icon());
                if let Some(icon)=icon {crate::battle::draw_item_icon(fb,&icon,8,124);}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shop_buy_list_all_8646_original_c_scroll_states() {
        let cases=include_bytes!("../../../../assets/shop_buy_native/scroll-cases.bin");
        assert_eq!(cases.len(),8646*8);
        let mut shop=ShopMenu::new(vec![],"CeruleanCity_Mart",4);
        for c in cases.chunks_exact(8) {
            shop.tm_mart=c[0]!=0;shop.stock=vec!["POKE_BALL".into();usize::from(c[1])-1];
            shop.scroll_top=usize::from(c[2]);shop.cursor=usize::from(c[2]+c[3]);
            shop.move_buy_cursor(c[4]!=0);
            assert_eq!((shop.scroll_top,shop.cursor-shop.scroll_top),(usize::from(c[5]),usize::from(c[6])),"original C case {c:?}");
        }
    }
    #[test]
    fn shop_buy_list_all_catalogue_names_and_descriptions_use_native_encoding() {
        let items=firered_data::ItemDb::load();
        for item in items.iter() {
            let mut shop=ShopMenu::new(vec![item.name.clone()],"CeladonCity_DepartmentStore_2F",4);
            shop.queue_buy_list();shop.buy_list.vblank();
            shop.move_buy_cursor(true);shop.queue_buy_list();shop.buy_list.vblank();
        }
    }
    #[test]
    fn shop_buy_list_pixels_and_cursor_change_only_on_vblank_in_normal_and_tm() {
        for tm in [false,true] {
            let stock=if tm {vec!["TM05","TM15","TM28","TM31","TM43","TM45"]}
                else {vec!["POKE_BALL","SUPER_POTION","POTION","ANTIDOTE","PARLYZ_HEAL","AWAKENING"]};
            let mut shop=ShopMenu::new(stock.into_iter().map(str::to_owned).collect(),"CeladonCity_DepartmentStore_2F",4);
            assert_eq!(shop.tm_mart,tm);shop.queue_buy_list();assert!(shop.buy_list.visible.is_none());
            shop.buy_list.vblank();let old=shop.buy_list.visible;
            let old_pixels=shop.buy_list.windows[0].2.clone();
            for _ in 0..4 {shop.move_buy_cursor(true);}shop.queue_buy_list();
            assert!(shop.buy_list.visible==old);
            for y in 0..old_pixels.height() {for x in 0..old_pixels.width() {
                assert_eq!(old_pixels.at(x,y),shop.buy_list.windows[0].2.at(x,y));
            }}
            shop.buy_list.vblank();assert!(shop.buy_list.visible!=old);
            assert_eq!(shop.buy_list.visible.unwrap().top,1);
            if let Some(dir)=std::env::var_os("FRLG_SHOP_LIST_CAPTURE_DIR") {
                let dir=std::path::PathBuf::from(dir);std::fs::create_dir_all(&dir).unwrap();
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);shop.buy_list.draw(&mut fb,&shop);
                fb.save_png(&dir.join(if tm {"tm-controlled.png"}else{"normal-controlled.png"})).unwrap();
            }
        }
    }
}
