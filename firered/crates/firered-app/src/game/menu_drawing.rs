use super::*;

/// The red-arrow cursor sprite (`red_arrow.png`) with its top-left at (x, y).
pub(super) fn blit_red_arrow(fb: &mut FrameBuffer, x: i32, y: i32) {
    let art = firered_data::battle_bg::red_arrow();
    for gy in 0..16usize {
        for gx in 0..16usize {
            let o = (gy * 16 + gx) * 4;
            if art[o + 3] == 0 {
                continue;
            }
            let (px, py) = (x + gx as i32, y + gy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::new(art[o], art[o + 1], art[o + 2], 255));
            }
        }
    }
}

/// One cell of the item menus' swap line: `cell` 0 is the left cap (drawn
/// h-flipped when `flip`), 1 the plain middle segment (`bag_swap.png`).
pub(super) fn blit_swap_line(fb: &mut FrameBuffer, cell: usize, flip: bool, x: i32, y: i32) {
    let art = firered_data::battle_bg::bag_swap(cell);
    for gy in 0..16usize {
        for gx in 0..16usize {
            let sx = if flip { 15 - gx } else { gx };
            let o = (gy * 16 + sx) * 4;
            if art[o + 3] == 0 {
                continue;
            }
            let (px, py) = (x + gx as i32, y + gy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::new(art[o], art[o + 1], art[o + 2], 255));
            }
        }
    }
}

/// The Coins Case's own box (`ShowCoinsWindow(coins, x, y)`: the window
/// template is `(x + 1, y + 1)` 8x3 tiles, so the prize counter's
/// `showcoinsbox 0, 0` rides at (8,8) and the coin counter's
/// `showcoinsbox 0, 5` at (8,48)) — `gText_Coins_2` "COINS" at its top-left and
/// `PrintCoinsString`'s "{N} COINS" in the small font right-aligned below.
pub(super) fn draw_coins_box(fb: &mut FrameBuffer, x: i32, y: i32, coins: u32) {
    crate::coins_box::draw(fb, x, y, coins);
}

#[cfg(test)]
mod coins_original_tests {
    use super::*;
    const CASES:&str=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../assets/coins_window_native/cases.json"));
    const PIXELS:&[u8]=include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../assets/coins_window_native/windows.rgba"));
    fn framebuffer()->FrameBuffer {
        FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(17,33,51))
    }
    fn compare(fb:&FrameBuffer,case:&serde_json::Value,index:usize,before:Option<&FrameBuffer>) {
        let ox=case["x"].as_u64().unwrap()as usize*8;let oy=case["y"].as_u64().unwrap()as usize*8;
        let expected=&PIXELS[index*80*40*4..(index+1)*80*40*4];let mut differences=Vec::new();
        for y in 0..40 {for x in 0..80 {
            let at=((oy+y)*240+ox+x)*4;let e=&expected[(y*80+x)*4..(y*80+x+1)*4];
            let e=if e==[17,33,51,255] {before.map_or(e,|b|&b.data[at..at+4])}else{e};
            if &fb.data[at..at+4]!=e {differences.push((x,y));}
        }}
        assert!(differences.is_empty(),"original coins window case {index} xy({ox},{oy}) amount {}: {} differing pixels, first {:?}",case["amount"],differences.len(),&differences[..differences.len().min(12)]);
    }
    #[test]
    fn coins_window_original_c_52_amount_position_font_and_frame_cases_match_pixels() {
        let cases:Vec<serde_json::Value>=serde_json::from_str(CASES).unwrap();assert_eq!(cases.len(),52);assert_eq!(PIXELS.len(),52*80*40*4);
        for(index,case)in cases.iter().enumerate(){
            let mut fb=framebuffer();
            draw_coins_box(&mut fb,case["x"].as_i64().unwrap()as i32,case["y"].as_i64().unwrap()as i32,case["amount"].as_u64().unwrap()as u32);
            compare(&fb,case,index,None);
        }
    }
    #[test]
    fn coins_window_original_script_xy_render_integration_preserves_native_window_pixels() {
        let cases:Vec<serde_json::Value>=serde_json::from_str(CASES).unwrap();
        for(index,case)in cases.iter().enumerate().filter(|(_,c)|c["amount"]==210) {
            let mut g=crate::game::tests::game_on("CeladonCity_GameCorner",4,8);
            for _ in 0..200 {g.update(&InputState::new());}
            let mut before=framebuffer();g.draw(&mut before);
            g.coins=210;g.coins_box=Some((case["x"].as_i64().unwrap()as i32,case["y"].as_i64().unwrap()as i32));
            let mut fb=framebuffer();g.draw(&mut fb);compare(&fb,case,index,Some(&before));
        }
    }
}
