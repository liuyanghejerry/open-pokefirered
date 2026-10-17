use super::*;
use dotzuki_engine::render_config::RenderConfig;
use serde_json::Value;
const CASES:&str=include_str!("../../../../assets/recreation-hof-viewer/effects/visuals/render-oracle-002/cases.json");
fn framebuffer()->FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK)}
fn fnv(bytes:&[u8])->String {format!("{:016x}",bytes.iter().fold(0xcbf29ce484222325u64,|v,b|(v^u64::from(*b)).wrapping_mul(0x100000001b3)))}
#[test]
fn hof_pc_render_matches_independent_source_windows_fonts_palettes_priority_and_crt() {
    let cases:Vec<Value>=serde_json::from_str(CASES).unwrap();assert_eq!(cases.len(),37);
    let mut fb=framebuffer();let mut mismatches=Vec::new();
    for case in cases {
        let v=&case["state"];
        let team:Option<HallOfFameTeam>=v["team"].as_array().map(|a|HallOfFameTeam{mons:std::array::from_fn(|i|serde_json::from_value(a[i].clone()).unwrap())});
        let info:Option<HallOfFameMon>=if v["mon_info"].is_null(){None}else{Some(serde_json::from_value(v["mon_info"].clone()).unwrap())};
        let top_bar=if v["top_bar"].is_null(){None}else if v["top_bar"]["kind"]=="corrupt" {Some(TopBar::Corrupted)}else{Some(TopBar::Team{number:v["top_bar"]["number"].as_u64().unwrap()as u16,oldest:v["top_bar"]["oldest"].as_bool().unwrap()})};
        let window=v["crt"]["window"].as_array().map(|a|std::array::from_fn(|i|a[i].as_u64().unwrap()as u16));
        let state=VisualState{bg_visible:v["bg_visible"].as_bool().unwrap(),border_evb:v["border_evb"].as_u64().unwrap()as u8,team:team.as_ref(),selected:v["selected"].as_u64().map(|i|i as usize),top_bar,mon_info:info.as_ref(),corrupt_dialog:v["corrupt_dialog"].as_bool().unwrap(),crt:CrtVisual{window,lighten:v["crt"]["lighten"].as_u64().unwrap()as u8,all_black:v["crt"]["all_black"].as_bool().unwrap()}};
        draw(&mut fb,&state);
        let actual=fnv(&fb.data);let expected=case["fnv64"].as_str().unwrap();
        if actual!=expected {
            let name=case["name"].as_str().unwrap();
            let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-hof-viewer/runtime/render-diagnostic-002");
            std::fs::create_dir_all(&dir).unwrap();
            let raw=dir.join(format!("{name}.rgba"));
            use std::io::Write;
            std::fs::OpenOptions::new().write(true).create_new(true).open(&raw).unwrap().write_all(&fb.data).unwrap();
            fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
            let report=serde_json::json!({"name":name,"actual_fnv64":actual,"expected_fnv64":expected,"state":v,"boundary":"Actual controlled render-test output; this is not natural Game UI evidence."});
            std::fs::write(dir.join(format!("{name}.json")),serde_json::to_string_pretty(&report).unwrap()).unwrap();
            mismatches.push(format!("{name}: actual={actual}, expected={expected}"));
        }
    }
    assert!(mismatches.is_empty(),"source full-frame mismatches: {}",mismatches.join("; "));
}
#[test]
fn hof_pc_render_reused_normal_small_font_pixels_and_advance_match_original_sources() {
    use firered_data::font::{LatinFont,SmallFont};
    let nw=include_bytes!("../../../../assets/recreation-hof-viewer/effects/visuals/oracle-001/normal_widths.bin");
    let ns=include_bytes!("../../../../assets/recreation-hof-viewer/effects/visuals/oracle-001/normal_shades.bin");
    let sw=include_bytes!("../../../../assets/recreation-hof-viewer/effects/visuals/oracle-001/small_widths.bin");
    let ss=include_bytes!("../../../../assets/recreation-hof-viewer/effects/visuals/oracle-001/small_shades.bin");
    for code in 0..512usize {
        assert_eq!(LatinFont::width(code as u16),usize::from(nw[code]),"normal {code:03x}");
        assert_eq!(SmallFont::width(code as u16),usize::from(sw[code]),"small {code:03x}");
        for y in 0..16usize {
            for x in 0..16usize {assert_eq!(LatinFont::shade(code as u16,x,y),ns[code*256+y*16+x],"normal {code:03x}({x},{y})");}
            for x in 0..8usize {assert_eq!(SmallFont::shade(code as u16,x,y),ss[code*128+y*8+x],"small {code:03x}({x},{y})");}
        }
    }
}

#[test]
fn hof_pc_render_national_number_uses_entire_original_native_species_mapping() {
    // Actual original C leaf output; table also independently matched whole to ROM.
    let source=include_bytes!("../../../../assets/recreation-hof-viewer/effects/visuals/national-oracle-001/species-to-national-u16le.bin");
    assert_eq!(source.len(),824);
    for species in 0..412u16 {assert_eq!(national_no(species),Some(u16::from_le_bytes([source[usize::from(species)*2],source[usize::from(species)*2+1]])),"native {species}");}
    assert_eq!(national_no(410),Some(386));assert_eq!(national_no(411),Some(358));
    assert_eq!(national_no(412),None);
}
