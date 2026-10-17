//! Original PC marking editor assets. These use markings2 and the player's
//! selected user window, separately from Summary's marking combinations.

pub fn copy1_width(code: u16) -> usize {
    crate::font_gen::WIDTHS_COPY1.get(usize::from(code)).copied().unwrap_or(6) as usize
}

pub fn menu_frame(frame_type: u8) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/menu_frames.bin");
    let start = usize::from(frame_type % 10) * 64 * 128 * 4;
    &data[start..start + 64 * 128 * 4]
}

pub fn menu_icon(tile: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/menu_icons.bin");
    &data[tile * 8 * 8 * 4..(tile + 1) * 8 * 8 * 4]
}

/// OAM is32x32, although the source explicitly uses a32x16 center-to-corner.
pub fn menu_text() -> &'static [u8] {
    include_bytes!("../../../assets/mon_markings/menu_text.bin")
}

pub fn combo(markings: u8) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/combo.bin");
    let start = usize::from(markings & 15) * 32 * 8 * 4;
    &data[start..start + 32 * 8 * 4]
}

pub fn user_frame_tile(frame_type: u8, tile: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/user_frame_tiles.bin");
    let start = (usize::from(frame_type % 10) * 9 + tile) * 8 * 8 * 4;
    &data[start..start + 8 * 8 * 4]
}

pub fn message_frame_tile(tile: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/message_frame_tiles.bin");
    &data[tile * 8 * 8 * 4..(tile + 1) * 8 * 8 * 4]
}

pub fn popup_color(index: usize) -> [u8; 3] {
    let data = include_bytes!("../../../assets/mon_markings/popup_palette.bin");
    [data[index * 4], data[index * 4 + 1], data[index * 4 + 2]]
}

pub fn message_color(index: usize) -> [u8; 3] {
    let data = include_bytes!("../../../assets/mon_markings/message_palette.bin");
    [data[index * 4], data[index * 4 + 1], data[index * 4 + 2]]
}

pub fn party_tile(tile: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/party_bg_tiles.bin");
    &data[tile * 256..(tile + 1) * 256]
}

pub fn party_map() -> &'static [u8] {
    include_bytes!("../../../assets/mon_markings/party_map.bin")
}

pub fn party_slot_map(filled: bool) -> &'static [u8] {
    if filled { include_bytes!("../../../assets/mon_markings/party_slot_filled.bin") }
    else { include_bytes!("../../../assets/mon_markings/party_slot_empty.bin") }
}

pub fn choose_box_center() -> &'static [u8] {
    include_bytes!("../../../assets/mon_markings/choose_box_center.bin")
}

pub fn choose_box_corner(index: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/choose_box_corners.bin");
    &data[index * 8 * 32 * 4..(index + 1) * 8 * 32 * 4]
}

pub fn choose_box_arrow(index: usize) -> &'static [u8] {
    let data = include_bytes!("../../../assets/mon_markings/choose_box_arrows.bin");
    &data[index * 8 * 16 * 4..(index + 1) * 8 * 16 * 4]
}

pub fn choose_box_color(index: usize) -> [u8; 3] {
    let data = include_bytes!("../../../assets/mon_markings/choose_box_palette.bin");
    [data[index * 4], data[index * 4 + 1], data[index * 4 + 2]]
}

pub fn display_color(index: usize) -> [u8; 3] {
    let data = include_bytes!("../../../assets/mon_markings/display_palette.bin");
    [data[index * 4], data[index * 4 + 1], data[index * 4 + 2]]
}

pub fn egg_front() -> &'static [u8] {
    include_bytes!("../../../assets/mon_markings/egg_front.bin")
}

pub fn hand(frame: usize, quick: bool) -> &'static [u8] {
    let data:&[u8] = if quick {include_bytes!("../../../assets/mon_markings/hand1.bin")}
                     else {include_bytes!("../../../assets/mon_markings/hand0.bin")};
    let start=frame.min(3)*32*32*4;
    &data[start..start+32*32*4]
}

pub fn hand_shadow(quick: bool) -> &'static [u8] {
    if quick {include_bytes!("../../../assets/mon_markings/hand_shadow1.bin")}
    else {include_bytes!("../../../assets/mon_markings/hand_shadow0.bin")}
}

pub fn waveform(frame: usize) -> &'static [u8] {
    let data=include_bytes!("../../../assets/mon_markings/waveform.bin");
    let start=frame.min(6)*16*8*4;
    &data[start..start+16*8*4]
}
