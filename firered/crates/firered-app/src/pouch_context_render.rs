//! Berry Pouch variable windows share the original indexed font/frame renderer.
use super::*;
use crate::berry_pouch::{PouchMessage, PouchPiece, PouchScreen};

// src/berry_pouch.c:sWindowTemplates_Variable, in pixels.
const WINDOWS: [(i32, i32, i32, i32); 14] = [
    (192,120,40,32), (136,72,96,32), (8,8,64,24), (184,120,48,32),
    (168,72,48,32), (16,120,208,32), (48,120,112,32), (48,120,120,32),
    (48,120,128,32), (48,120,184,32), (176,136,56,16), (176,120,56,32),
    (176,104,56,48), (176,88,56,64),
];

fn encoded(text: &str) -> Vec<u8> {
    text.split('\n').enumerate().flat_map(|(i,line)| {
        let mut raw=Vec::new();
        if i!=0 {raw.push(254);}
        raw.extend(firered_data::LatinFont::expand_codes(line).into_iter().map(|c|c as u8));
        raw
    }).chain([255]).collect()
}

fn window(fb: &mut FrameBuffer, index: usize, frame: u8) {
    let b=WINDOWS[index];
    let standard=matches!(index,2|6|7|8|9);
    let palette=if standard {teachy::STD_FRAME_PAL} else {STD_PAL};
    teachy::box_frame(fb,b,
        if standard {teachy::STD_FRAME} else {teachy::USER_FRAMES[usize::from(frame.min(9))]},
        if standard {palette} else {teachy::USER_PALS[usize::from(frame.min(9))]},0);
    // DrawStdFrameWithCustomTileAndPalette fills the interior with index 1.
    for y in b.1..b.1+b.3 {for x in b.0..b.0+b.2 {
        put(fb,x,y,font_rgb(word(palette,1),0));
    }}
}

fn text(fb: &mut FrameBuffer, index: usize, raw: &[u8], pos: (i32,i32), font: u8, line_spacing: i32) {
    let palette=if matches!(index,2|6|7|8|9) {teachy::STD_FRAME_PAL} else {STD_PAL};
    print(fb,WINDOWS[index],font,raw,pos,1,line_spacing,[0,2,3],palette,0,None);
}

fn message(fb: &mut FrameBuffer, item: u16, msg: &PouchMessage, frame: u8) {
    window(fb,msg.window,frame);
    let mut raw=Vec::new();
    for (i,line) in msg.lines.iter().enumerate() {
        if i!=0 {raw.push(254);}
        for piece in line {
            match piece {
                PouchPiece::Text(s)=>append(&mut raw,&encoded(s)),
                PouchPiece::Label=>append(&mut raw,&row_label(BagScreen::BerryPouch,item)),
            }
        }
    }
    raw.push(255);
    text(fb,msg.window,&raw,(0,2),2,2);
}

pub(crate) fn draw(fb: &mut FrameBuffer, screen: &PouchScreen<'_>, item: u16, frame: u8, age: u32) {
    if let Some(row)=screen.menu {
        window(fb,13,frame);
        for (i,label) in crate::berry_pouch::MENU_ROWS.iter().enumerate() {
            text(fb,13,&encoded(label),(8,2+i as i32*16),2,2);
        }
        text(fb,13,&[239,255],(0,2+row as i32*16),2,0);
    }
    if let Some(msg)=&screen.message {message(fb,item,msg,frame);}
    if let Some(qty)=screen.quantity {
        window(fb,0,frame);
        let mut raw=vec![0xb9];number(&mut raw,qty,3,true);raw.push(255);
        text(fb,0,&raw,(4,10),0,0);
        let phase=if age<2 {0} else {((age-2)*8&255) as usize};
        let sine=firered_data::trig::sine_table();
        draw_obj(fb,ARROW_TILES,ARROW_PAL,16,128,
            (212,120+((i32::from(sine[phase])*2)>>8)),(256,0,0,256),0);
        let cy=152+((i32::from(sine[(256-phase)&255])*2)>>8);
        for y in 0..16 {for x in 0..16 {
            let n=tile_pixel(ARROW_TILES,128,2,x,15-y);
            if n!=0 {put(fb,204+x as i32,cy-8+y as i32,rgb(word(ARROW_PAL,n as usize),0));}
        }}
    }
    if let Some(yes)=screen.yes_no {
        window(fb,3,frame);
        text(fb,3,&encoded("YES\nNO"),(8,2),2,2);
        text(fb,3,&[239,255],(0,if yes {2} else {18}),2,0);
    }
}

// Studio's explicit preview text uses the same clipped window as native data.
pub(crate) fn preview_description(fb: &mut FrameBuffer, view: &BagView<'_>, description: &str) {
    let mut back=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    draw_bg(&mut back,view,POUCH_TILES,POUCH_MAP,false);
    for y in 128..160 {let start=(y*240+40)*4;let end=(y*240+240)*4;
        fb.data[start..end].copy_from_slice(&back.data[start..end]);
    }
    print(fb,(40,128,200,32),2,&encoded(description),(0,2),2,0,[0,1,2],STD_PAL,0,None);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pouch_variable_windows_match_original_c_templates() {
        let original:serde_json::Value=serde_json::from_str(include_str!("../../../assets/berry_pouch_render_native/cases.json")).unwrap();
        let rows=original["variable_windows"].as_array().unwrap();
        assert_eq!(rows.len(),WINDOWS.len());
        for (index,(b,r)) in WINDOWS.iter().zip(rows).enumerate() {
            let pixel=|i:usize|r[i].as_i64().unwrap() as i32*8;
            assert_eq!(*b,(pixel(1),pixel(2),pixel(3),pixel(4)),"window {index}");
            assert_eq!(r[5],if matches!(index,2|6|7|8|9){12}else{15});
        }
        assert_eq!(original["sprite"],serde_json::json!([40,76,0]));
        for (i,call) in original["description_calls"].as_array().unwrap().iter().enumerate() {
            assert_eq!(call, &serde_json::json!([1,2,0,2,2,0,0,0,1,2,1,0,if i==43 {375}else{133+i}]));
        }
    }
}
