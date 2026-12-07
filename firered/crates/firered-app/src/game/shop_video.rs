//! shop.c callback transitions and the palette published by its VBlank.
use super::*;
use crate::fade::{FadeColor, PaletteFade};

#[derive(Default)]
pub(super) struct ShopVideo {
    pub fade: Option<PaletteFade>,
    pub visible: (u8, u8),
    pub init_state: u8,
    pub(super) load_vblanks: u8,
    pub(super) selection_vblanks: u8,
    pub(super) selection_bg_before_oam: bool,
}
impl ShopVideo {
    pub(super) fn loading_frame(&mut self) -> bool {
        if self.load_vblanks == 0 { return false; }
        self.load_vblanks -= 1;
        true
    }

    pub fn begin(&mut self, from: u8, to: u8) {
        let obj_first=self.fade.as_ref().is_some_and(|f|!f.next_is_bg());
        self.fade=Some(PaletteFade::begin(0,from,to,FadeColor::Black,obj_first));
        // BeginNormalPaletteFade performs a forced PLTT copy after its eager
        // first pass, even before the next VBlank (palette.c:183).
        self.vblank();
    }
    pub fn active(&self)->bool {self.fade.as_ref().is_some_and(|f|f.active())}
    pub fn tick(&mut self) {if let Some(f)=&mut self.fade {f.tick();}}
    pub fn vblank(&mut self) {
        if let Some(f)=&self.fade {self.visible=(f.bg_coeff(),f.obj_coeff());}
    }
    pub fn debug(&self)->serde_json::Value {
        serde_json::json!({"init_state":self.init_state,"active":self.active(),
            "cpu_bg":self.fade.as_ref().map(|f|f.bg_coeff()),"cpu_obj":self.fade.as_ref().map(|f|f.obj_coeff()),
            "visible_bg":self.visible.0,"visible_obj":self.visible.1})
    }
}

/// A single BG or OBJ layer. Transparency is retained until composition, so
/// an icon cannot inherit the background palette's alternating coefficient.
pub(super) fn draw_layer(fb:&mut FrameBuffer, coefficient:u8, draw:impl FnOnce(&mut FrameBuffer)) {
    #[cfg(target_os = "none")]
    {
        draw(fb);
        if coefficient != 0 {
            for dst in fb.data.chunks_exact_mut(4) {
                let c = crate::fade::blend_rgb(Rgba::new(dst[0], dst[1], dst[2], dst[3]), FadeColor::Black, coefficient);
                dst.copy_from_slice(&[c.r, c.g, c.b, c.a]);
            }
        }
        return;
    }
    #[cfg(not(target_os = "none"))]
    {
    if coefficient==0 {draw(fb);return;}
    let mut layer=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(fb.width(),fb.height()),Rgba::TRANSPARENT);
    draw(&mut layer);
    for (dst,src) in fb.data.chunks_exact_mut(4).zip(layer.data.chunks_exact(4)) {
        if src[3]==0 {continue;}
        let c=crate::fade::blend_rgb(Rgba::new(src[0],src[1],src[2],src[3]),FadeColor::Black,coefficient);
        dst.copy_from_slice(&[c.r,c.g,c.b,c.a]);
    }
    }
}
pub(super) fn fade_field(fb:&mut FrameBuffer,banks:&[bool],coefficients:(u8,u8)) {
    for (p,is_obj) in fb.data.chunks_exact_mut(4).zip(banks) {
        let c=crate::fade::blend_rgb(Rgba::new(p[0],p[1],p[2],p[3]),FadeColor::Black,
            if *is_obj {coefficients.1}else{coefficients.0});
        p.copy_from_slice(&[c.r,c.g,c.b,c.a]);
    }
}
