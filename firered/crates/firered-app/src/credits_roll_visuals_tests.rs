use super::*;
use dotzuki_engine::render_config::RenderConfig;
use firered_data::font::LatinFont;
use serde_json::Value;
const ORACLE:&str=include_str!("../../../../assets/recreation-credits-roll/effects/visuals/render-oracle-001/cases.json");
const SOURCE_TEXT:&str=include_str!("../../../../assets/recreation-credits-roll/effects/visuals/render-oracle-001/text-source.json");
const SOURCE_MAP:&[u8]=include_bytes!("../../../../assets/recreation-credits-roll/effects/visuals/render-oracle-001/map.rgba");
const SOURCE_BANKS:&[u8]=include_bytes!("../../../../assets/recreation-credits-roll/effects/visuals/render-oracle-001/map.banks");
fn framebuffer()->FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK)}
fn fnv(data:&[u8])->String {
    let hash=data.iter().fold(0xcbf29ce484222325u64,|a,b|(a^u64::from(*b)).wrapping_mul(0x100000001b3));
    format!("{hash:016x}")
}
fn state(v:&Value)->VisualState {
    let mut s=VisualState::default();
    s.bldy=v["bldy"].as_u64().unwrap()as u8;
    s.window=v["window"].as_array().map(|w|WindowVisual{top:w[0].as_u64().unwrap()as u8,bottom:w[1].as_u64().unwrap()as u8,inside:w[2].as_u64().unwrap()as u8,outside:w[3].as_u64().unwrap()as u8});
    s.scene=match v["scene"].as_str().unwrap(){
        "map"=>SceneVisual::Map,
        "mon"=>{let m=&v["mon"];SceneVisual::Mon(MonVisual{which:m[0].as_u64().unwrap()as u8,bg0:m[1].as_bool().unwrap(),bg1:m[2].as_bool().unwrap(),bg2:m[3].as_bool().unwrap(),windows:m[4].as_u64().unwrap()as u8,scale_q8:m[5].as_i64().unwrap()as i16})},
        other=>panic!("unknown fixture scene {other}"),
    };
    s.text=if v["text"].is_null(){TextVisual::Empty}else if v["text"].as_str()==Some("title"){TextVisual::TitleStaff}else{TextVisual::Entry(v["text"].as_u64().unwrap()as usize)};
    s.character=v["character"].as_array().map(|a|CharacterVisual{
        kind:[CharacterKind::Red,CharacterKind::Leaf,CharacterKind::Rival][a[0].as_u64().unwrap()as usize],x:a[1].as_i64().unwrap()as i16,y:a[2].as_i64().unwrap()as i16,frame:a[3].as_u64().unwrap()as u8,
        ground:[GroundKind::Grass,GroundKind::Dirt,GroundKind::City][a[4].as_u64().unwrap()as usize],ground_frame:a[5].as_u64().unwrap()as u8,
    });
    for i in 0..16 {s.palettes.bg[i]=v["bg"][i].as_u64().unwrap()as u8;s.palettes.obj[i]=v["obj"][i].as_u64().unwrap()as u8;}
    s
}
#[test]
fn credits_roll_visuals_full_frames_match_independent_source_png_maps_and_windows() {
    let cases:Vec<Value>=serde_json::from_str(ORACLE).unwrap();
    assert_eq!(cases.len(),178);
    let mut map=framebuffer();map.data.copy_from_slice(SOURCE_MAP);let mut actual=framebuffer();
    for case in cases {
        let s=state(&case["state"]);
        draw(&mut actual,&s,Some(MapFrame{framebuffer:&map,palette_banks:Some(SOURCE_BANKS)}));
        assert_eq!(fnv(&actual.data),case["fnv64"].as_str().unwrap(),"original PNG/map/text composition {} state={s:?}",case["name"]);
    }
}
#[test]
fn credits_roll_visuals_all_source_normal_and_copy1_glyphs_and_metrics_are_exact() {
    let widths=include_bytes!("../../../../assets/recreation-credits-roll/effects/visuals/oracle-001/font_widths.bin");
    let shades=include_bytes!("../../../../assets/recreation-credits-roll/effects/visuals/oracle-001/font_shades.bin");
    for code in 0..512usize {
        assert_eq!(LatinFont::width(code as u16),usize::from(widths[code]),"glyph advance {code:03x}");
        for y in 0..16 {for x in 0..16 {assert_eq!(LatinFont::shade(code as u16,x,y),shades[code*256+y*16+x],"glyph pixel {code:03x}({x},{y})");}}
    }
}
#[test]
fn credits_roll_visuals_raw_credit_strings_keep_padding_and_clear_to_controls() {
    let source:Value=serde_json::from_str(SOURCE_TEXT).unwrap();
    assert_eq!(STAFF_TITLE,source["title"].as_str().unwrap());
    let pages=firered_data::credits::pages();assert_eq!(pages.len(),42);
    for(i,page)in pages.iter().enumerate(){assert_eq!(page.title,source["pages"][i]["title"].as_str().unwrap());assert_eq!(page.names,source["pages"][i]["names"].as_str().unwrap());}
    assert_eq!(pages[0].title,"\n\nDirector\n\n\n\n");
    assert_eq!(pages[0].names,"\n\n\nJunichi Masuda\n\n\n");
    assert!(pages[36].names.contains("{CLEAR_TO 0x13}"));
    assert!(pages[37].names.contains("{CLEAR_TO 0x2D}"));
    assert!(text_image(TextVisual::Entry(42)).is_none(),"source Dummy/EOS clears the committed window");
}
#[test]
fn credits_roll_visuals_rgb555_hardware_bldy_is_separate_from_software_palette_fade() {
    // Hardware BLDY subtracts floor(component*EVY/16); software BlendPalette
    // arithmetic-shifts a negative difference. A one-level component exposes it.
    let c=rgb555(1|(1<<5)|(1<<10));
    assert_eq!(darken(c,10),c);
    assert_eq!(fade(c,10),rgb555(0));
    assert_ne!(darken(fade(rgb555(31),7),10),fade(darken(rgb555(31),10),7),"palette then BLDY has observable integer rounding");
    for component in 0..32u16 {for coefficient in 0..=16u8 {
        let actual=darken(rgb555(component),coefficient).r>>3;
        assert_eq!(u16::from(actual),component-(component*u16::from(coefficient)/16));
    }}
}
#[test]
fn credits_roll_visuals_obj_banks_are_excluded_from_map_darken_and_bg15_text_fade() {
    let mut base=framebuffer();base.data.copy_from_slice(SOURCE_MAP);
    let mut s=VisualState{window:Some(WindowVisual::credits(36,124)),bldy:10,text:TextVisual::Entry(0),character:Some(CharacterVisual{kind:CharacterKind::Leaf,x:208,y:80,frame:0,ground:GroundKind::City,ground_frame:0}),..VisualState::default()};
    let mut before=framebuffer();draw(&mut before,&s,Some(MapFrame{framebuffer:&base,palette_banks:Some(SOURCE_BANKS)}));
    s.palettes.bg=[16;16];s.bldy=16;
    let mut after=framebuffer();draw(&mut after,&s,Some(MapFrame{framebuffer:&base,palette_banks:Some(SOURCE_BANKS)}));
    let mut opaque=0;
    for y in 0..64usize {for x in 0..64usize {
        if tile4(CHARACTER_TILES[1],8,x,y)==0{continue;}
        let sx=176+x;let sy=48+y;if sx>=240||sy>=124{continue;}
        let p=(sy*240+sx)*4;assert_eq!(&before.data[p..p+4],&after.data[p..p+4],"OBJ15 must ignore map darken and BG fades");opaque+=1;
    }}
    assert!(opaque>500);
}
