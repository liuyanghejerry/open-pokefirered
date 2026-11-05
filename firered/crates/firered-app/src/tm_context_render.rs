//! tm_case.c's two field context windows, using its native fonts and palettes.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Context {
    pub cursor: u8,
    pub restricted: bool,
}

fn native(text: &str) -> Vec<u8> {
    text.chars().map(|c| if c == '\n' { 254 } else {
        firered_data::LatinFont::code_char(c).expect("native TM context text") as u8
    }).chain([255]).collect()
}

pub(crate) fn draw(fb: &mut FrameBuffer, item: u16, context: Context, frame: u8, fade: u8) {
    let labels: &[&str] = if context.restricted { &["GIVE", "EXIT"] } else { &["USE", "GIVE", "EXIT"] };
    let top = 152 - labels.len() as i32 * 16;
    let bounds = (176, top, 56, labels.len() as i32 * 16);
    let frame = usize::from(frame.min(9));
    let palette = tm_text_palette();
    teachy::box_frame(fb, bounds, teachy::USER_FRAMES[frame], teachy::USER_PALS[frame], fade);
    for y in top..152 { for x in 176..232 { put(fb,x,y,font_rgb(word(&palette,1),fade)); } }
    for (row, label) in labels.iter().enumerate() {
        print(fb,bounds,2,&native(label),(10,2+row as i32*16),0,0,[1,2,3],&palette,fade,None);
    }
    print(fb,bounds,2,&[239,255],(0,2+i32::from(context.cursor)*16),0,0,[1,2,3],&palette,fade,None);

    // WIN_SELECTED_MSG differs from the ordinary Bag: left5, width15, BG1/pal13.
    let selected = (40,120,120,32);
    let mut selected_palette = teachy::STD_FRAME_PAL.to_vec();
    selected_palette[6..10].copy_from_slice(&palette[6..10]);
    teachy::box_frame(fb,selected,teachy::STD_FRAME,&selected_palette,fade);
    for y in 120..152 { for x in 40..160 { put(fb,x,y,font_rgb(word(&selected_palette,1),fade)); } }
    let mut text=row_label(BagScreen::TmCase,item);
    text.pop();append(&mut text,&native(" is\nselected."));text.push(255);
    print(fb,selected,2,&text,(0,2),1,0,[0,2,3],&selected_palette,fade,None);
    if item>=339 {
        for y in 0..12 {for x in 0..16 {
            let n=tile_pixel(HM_TILES,0,2,x,y);
            if n!=0 {put(fb,40+x as i32,122+y as i32,font_rgb(word(&selected_palette,n as usize),fade));}
        }}
    }
}
