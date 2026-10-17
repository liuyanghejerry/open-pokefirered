use super::*;
use serde_json::Value;
use dotzuki_engine::render_config::RenderConfig;
const CASES:&str=include_str!("../../../../assets/recreation-trainer-card/oracle/render/frames-hblank-002/cases.json");
const CARDS:&str=include_str!("../../../../assets/recreation-trainer-card/oracle/render/frames-hblank-002/cards.json");
fn fnv(bytes:&[u8])->String {format!("{:016x}",bytes.iter().fold(0xcbf29ce484222325u64,|h,b|(h^u64::from(*b)).wrapping_mul(0x100000001b3)))}
fn card(v:&Value)->CardData {
    use crate::trainer_card_data::HofDebut;
    let mut c=CardData::default();c.player_name=v["player_name"].as_str().unwrap().into();c.female=v["female"].as_bool().unwrap();c.stars=v["stars"].as_u64().unwrap()as u8;c.trainer_id=v["trainer_id"].as_u64().unwrap()as u16;c.money=v["money"].as_u64().unwrap()as u32;c.has_pokedex=v["has_pokedex"].as_bool().unwrap();c.caught_mons=v["caught_mons"].as_u64().unwrap()as u16;
    c.hof_debut=HofDebut{hours:v["hof_debut"][0].as_u64().unwrap()as u16,minutes:v["hof_debut"][1].as_u64().unwrap()as u16,seconds:v["hof_debut"][2].as_u64().unwrap()as u16};c.badges=std::array::from_fn(|i|v["badges"][i].as_bool().unwrap());c.link_battle_wins=v["link_battle_wins"].as_u64().unwrap()as u16;c.link_battle_losses=v["link_battle_losses"].as_u64().unwrap()as u16;c.pokemon_trades=v["pokemon_trades"].as_u64().unwrap()as u16;c.berry_crush_points=v["berry_crush_points"].as_u64().unwrap()as u32;c.union_room_num=v["union_room_num"].as_u64().unwrap()as u32;c.should_draw_stickers=v["should_draw_stickers"].as_bool().unwrap();c.stickers=std::array::from_fn(|i|v["stickers"][i].as_u64().unwrap()as u8);c.mon_icon_tint=v["mon_icon_tint"].as_u64().unwrap()as u8;c.mon_species=std::array::from_fn(|i|v["mon_species"][i].as_u64().unwrap()as u16);c
}
#[test]
fn trainer_card_render_matches_original_C_prints_tilemap_commands_and_ROM_native_graphics() {
    let cards:Vec<Value>=serde_json::from_str(CARDS).unwrap();let cases:Vec<Value>=serde_json::from_str(CASES).unwrap();assert_eq!(cases.len(),61);
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);let mut failures=Vec::new();
    for fixture in cases {
        let ci=fixture["card"].as_u64().unwrap()as usize;let c=card(&cards[ci]);let side=if fixture["side"]=="front"{Side::Front}else{Side::Back};let mut offsets=[0u16;160];let flip=&fixture["flip"];
        if let Some(a)=flip["offsets"].as_array(){for(i,v)in a.iter().enumerate(){offsets[i]=v.as_u64().unwrap()as u16;}}
        let top=flip["top"].as_u64().unwrap_or(0)as u16;
        let view=VisualState{card:&c,bg_visible:std::array::from_fn(|i|fixture["bgvis"][i].as_u64().unwrap()!=0),body:Some(if fixture["body"]=="front"{Side::Front}else{Side::Back}),background:fixture["background"].as_bool().unwrap(),bg3:if !fixture["bg3"].as_bool().unwrap(){Bg3Content::Empty}else if side==Side::Front{Bg3Content::Front{portrait:true,stars_badges:true}}else{Bg3Content::Back},text:fixture["text"].as_bool().unwrap().then_some(TextVisual{side,hours:cards[ci]["hours"].as_u64().unwrap()as u16,minutes:cards[ci]["minutes"].as_u64().unwrap()as u16,colon_visible:fixture["colon"].as_bool().unwrap()}),scanline_offsets:&offsets,win0_v:[top,160-top],bldy:flip["bldy"].as_u64().unwrap_or(0)as u8,palette_fade:fixture["fade"].as_u64().unwrap()as u8};draw(&mut fb,&view);
        let got=fnv(&fb.data);if got!=fixture["fnv64"].as_str().unwrap(){let name=fixture["name"].as_str().unwrap();let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-trainer-card/runtime/render-diagnostic-002");std::fs::create_dir_all(&dir).unwrap();let raw=dir.join(format!("{name}.rgba"));use std::io::Write;std::fs::OpenOptions::new().create_new(true).write(true).open(raw).unwrap().write_all(&fb.data).unwrap();fb.save_png(&dir.join(format!("{name}.png"))).unwrap();failures.push(format!("{name} actual{got} expected{}",fixture["fnv64"]));}
    }
    assert!(failures.is_empty(),"{}",failures.join("; "));
}
#[test]
fn trainer_card_render_all_32768_native_colors_match_original_four_palette_tint_modes() {
    let original=include_bytes!("../../../../assets/recreation-trainer-card/oracle/render/tint-001/all-native-tints.u16");assert_eq!(original.len(),262144);
    for mode in 0..4u8 {for color in 0..32768u16 {let n=(usize::from(mode)*32768+usize::from(color))*2;assert_eq!(tint(color,mode),u16::from_le_bytes([original[n],original[n+1]]),"mode{mode} color{color:04x}");}}
}
#[test]
fn trainer_card_render_font_and_advance_match_all_original_512_native_glyphs() {
    use firered_data::font::LatinFont;
    let widths=include_bytes!("../../../../assets/recreation-trainer-card/oracle/render/assets-005/normal-widths.bin");let shades=include_bytes!("../../../../assets/recreation-trainer-card/oracle/render/assets-005/normal-shades.bin");
    for code in 0..512usize {assert_eq!(LatinFont::width(code as u16),usize::from(widths[code]));for y in 0..16 {for x in 0..16 {assert_eq!(LatinFont::shade(code as u16,x,y),shades[code*256+y*16+x],"{code:03x}({x},{y})");}}}
}
