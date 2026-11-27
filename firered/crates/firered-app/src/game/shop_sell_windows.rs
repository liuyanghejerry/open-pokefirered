//! Owned native window pixels. CPU writes become visible only at VBlank.
//! Money, quantity and YES/NO cannot read live simulation state during draw.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Quantity { pub qty: u16, pub total: u32 }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SellUi {
    pub money: Option<u32>, pub quantity: Option<Quantity>, pub yes_no: Option<bool>, pub message: bool,
    pub buy: bool, pub in_bag: Option<u16>, pub cleared_yes_no: bool,
}
#[derive(Clone)]
struct Window { x: i32, y: i32, standard: bool, pixels: TextWindow }
#[derive(Default)]
pub(super) struct SellWindows {
    cpu: SellUi,
    cpu_windows: Vec<Window>,
    cpu_arrows: Option<u32>,
    visible: SellUi,
    visible_windows: Vec<Window>,
    visible_arrows: Option<u32>,
    visible_message: Option<TextWindow>,
    pending: bool,
    delay_vblanks: u8,
    hold_arrows_vblank: bool,
    generation: u64,
    published: u64,
}
fn print(window: &mut TextWindow, x: i32, y: i32, text: &str, font: u8) {
    let raw = firered_data::field_text_native::literal(text).expect("native sale window literal");
    crate::native_menu_text::walk_text(&raw, font, [1,2,3], |px,py,c|window.set(x+px,y+py,c))
        .expect("native sale window font");
}
impl SellWindows {
    pub(super) fn queue(&mut self, ui: SellUi, arrows: Option<u32>) {
        // OAM moves every sprite callback; unchanged BG windows need no new copy.
        self.cpu_arrows = arrows;
        if self.cpu == ui { return; }
        self.cpu_windows.clear();
        if let Some(money) = ui.money {
            self.cpu_windows.push(Window { x:8, y:8, standard:true,
                pixels:crate::money_box::amount_window("MONEY",&crate::money_box::amount_text(money)) });
        }
        if let Some(q) = ui.quantity {
            let mut pixels = TextWindow::new(96,32,1);
            print(&mut pixels,if ui.buy {2}else{4},10,&format!("×{:02}",q.qty),0);
            print(&mut pixels,if ui.buy {54}else{56},10,&crate::money_box::amount_text(q.total),0);
            self.cpu_windows.push(Window { x:136, y:72, standard:false, pixels });
        }
        if let Some(count) = ui.in_bag {
            let mut pixels = TextWindow::new(104,16,1);
            let ctx = firered_data::field_text_native::Context { player:vec![255],rival:vec![255],female:false,
                strings:[firered_data::field_text_native::literal(&format!("{count:>3}")).expect("native bag amount"),vec![255],vec![255]] };
            let raw=firered_data::field_text_native::line("gText_InBagVar1",&ctx).expect("native IN BAG label");
            crate::native_menu_text::walk_text(&raw,2,[1,2,3],|x,y,c|pixels.set(x,2+y,c)).expect("native bag count font");
            self.cpu_windows.push(Window {x:8,y:88,standard:true,pixels});
        }
        if let Some(yes) = ui.yes_no {
            let mut pixels = TextWindow::new(48,32,1);
            print(&mut pixels,8,2,"YES",2); print(&mut pixels,8,16,"NO",2);
            crate::native_menu_text::walk_text(&[0xef,0xff],2,[1,2,3],|x,y,c|
                pixels.set(x,2+(if yes {0}else{14})+y,c)).expect("native menu cursor");
            self.cpu_windows.push(Window { x:168, y:72, standard:false, pixels });
        }
        self.cpu = ui;
        self.pending = true;
        self.generation += 1;
    }
    pub(super) fn delay_publish(&mut self, vblanks: u8) {
        self.delay_vblanks = vblanks;
    }
    pub(super) fn hold_arrows_one_vblank(&mut self) {
        self.hold_arrows_vblank = true;
    }
    pub(super) fn covers_bg0(&self, px: i32, py: i32) -> bool {
        (self.visible.cleared_yes_no && (160..224).contains(&px) && (64..112).contains(&py))
            || self.visible_windows.iter().any(|w| {
                let (width, height) = (w.pixels.width() as i32, w.pixels.height() as i32);
                (w.x - 8..w.x + width + 8).contains(&px) && (w.y - 8..w.y + height + 8).contains(&py)
            })
    }
    pub(super) fn vblank(&mut self, message: Option<&TextWindow>) {
        if self.delay_vblanks > 0 {
            self.delay_vblanks -= 1;
            return;
        }
        if self.pending {
            self.visible = self.cpu.clone();
            self.visible_windows = self.cpu_windows.clone();
            self.published = self.generation;
            self.pending = false;
        }
        if self.hold_arrows_vblank {
            self.hold_arrows_vblank = false;
        } else {
            self.visible_arrows = self.cpu_arrows;
        }
        self.visible_message = if self.visible.message { message.cloned() } else { None };
    }
    pub(super) fn message_visible(&self) -> bool { self.visible.message }
    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_bg(fb);self.draw_obj(fb);
    }
    pub(super) fn draw_bg(&self, fb: &mut FrameBuffer) {
        if self.visible.message {
            crate::storage_item_bag_render::draw_message_frame(fb,0);
            if let Some(pixels) = &self.visible_message { crate::storage_item_bag_render::draw_message_pixels(fb,pixels,0); }
        }
        for w in &self.visible_windows {
            let (width,height) = (w.pixels.width() as i32,w.pixels.height() as i32);
            if w.standard { draw_std_tiles_window(fb,w.x,w.y,width,height); }
            else { crate::battle::draw_user_window(fb,w.x,w.y,width,height); }
            for y in 0..height { for x in 0..width {
                let c=firered_data::text_codes::WINDOW_PALETTE[w.pixels.at(x as usize,y as usize) as usize];
                fb.set_pixel((w.x+x) as u32,(w.y+y) as u32,Rgba::rgb(c[0],c[1],c[2]));
            }}
        }
    }
    pub(super) fn draw_obj(&self, fb: &mut FrameBuffer) {
        if let Some(frame) = self.visible_arrows {
            crate::battle::draw_scroll_arrow(fb,144,64,2,frame,1);
            crate::battle::draw_scroll_arrow(fb,144,96,3,frame,-1);
        }
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"cpu_money":self.cpu.money,"visible_money":self.visible.money,
            "cpu_quantity":self.cpu.quantity.map(|q|q.qty),"visible_quantity":self.visible.quantity.map(|q|q.qty),
            "cpu_yes":self.cpu.yes_no,"visible_yes":self.visible.yes_no,
            "cpu_message":self.cpu.message,"visible_message":self.visible.message,
            "generation":self.generation,"published":self.published,"pending":self.pending,
            "arrows_visible":self.visible_arrows.is_some(),"window_count":self.visible_windows.len()})
    }
}
