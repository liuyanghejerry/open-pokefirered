use super::*;
use crate::storage_item_bag::BagRow;
use dotzuki_engine::render_config::RenderConfig;
fn view<'a>(screen:BagScreen)->BagView<'a> {
    static ROWS:[BagRow;1]=[BagRow{item_id:289,quantity:1}];
    BagView{screen,rows:&ROWS,cursor:0,items_above:0,max_showed:1,selected_item:289,
        female:false,frame:0,pocket:0,visual_pocket:0,pocket_switch_revealed_rows:None,
        selected_cursor:false,message:None,message_chars:None,win0_v:0,fade_bg:0,fade_obj:0,
        wobble_remaining:0,scroll_arrows:false,switch_arrows:false}
}
fn fb()->FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK)}
fn overlay()->TeachyBagOverlay<'static> {TeachyBagOverlay{context:None,registered_item:0,desc_shade:false,palette_coefficients:[0;32],window_frame:0,text:None}}
#[test]
fn teachy_tm_restore_fades_only_native_description_palette_ten() {
    let view=view(BagScreen::TmCase);let sprites=BagSprites::new(&view);let items=firered_data::ItemDb::load();
    let mut op=overlay();op.desc_shade=true;for i in 0..32 {if 0xffff8405u32&(1<<i)!=0{op.palette_coefficients[i]=6;}}
    let mut dark=fb();draw(&mut dark,&view,&sprites,&items,&op);op.palette_coefficients[10]=0;
    let mut restored=fb();draw(&mut restored,&view,&sprites,&items,&op);let mut changed=0;
    for y in 0..160 {for x in 0..240 {if dark.get_pixel(x,y)!=restored.get_pixel(x,y){changed+=1;assert!((96..240).contains(&x)&&(96..160).contains(&y),"palette10 changedoutsideitswindow ({x},{y})");}}}
    assert!(changed>20);
}
#[test]
fn teachy_bag_context_uses_exact_native_menu_and_cursor_geometry() {
    let mut view=view(BagScreen::Main);view.selected_item=366;view.pocket=1;
    let mut a=fb();let mut b=fb();context(&mut a,&view,Menu::Register,0,0,&[0;32]);context(&mut b,&view,Menu::Register,1,0,&[0;32]);
    let mut changed=0;for y in 0..160 {for x in 0..240 {if a.get_pixel(x,y)!=b.get_pixel(x,y){changed+=1;assert!((176..186).contains(&x)&&(106..136).contains(&y));}}}assert!(changed>5);
}
#[test]
fn teachy_registered_select_marker_draws_only_its_native_list_bitmap() {
    static ROWS:[BagRow;1]=[BagRow{item_id:366,quantity:1}];let mut view=view(BagScreen::Main);
    view.rows=&ROWS;view.selected_item=366;view.pocket=1;view.visual_pocket=1;let sprites=BagSprites::new(&view);let items=firered_data::ItemDb::load();
    let mut a=fb();let mut b=fb();let mut op=overlay();draw(&mut a,&view,&sprites,&items,&op);op.registered_item=366;draw(&mut b,&view,&sprites,&items,&op);
    let mut changed=0;for y in 0..160 {for x in 0..240 {if a.get_pixel(x,y)!=b.get_pixel(x,y){changed+=1;assert!((200..224).contains(&x)&&(10..26).contains(&y));}}}assert!(changed>5);
}
#[test]
fn teachy_context_original_c_frames_and_glyph_copy_match_28_full_overlays() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-teachy-tv/oracle/graphics-bag-001/cases.json")).unwrap();
    let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-bag-001/frames-a.rgb555");
    for(i,c)in cases.as_array().unwrap().iter().enumerate(){
        let mut v=view(BagScreen::Main);v.selected_item=c["item"].as_u64().unwrap()as u16;
        let menu=match c["menu"].as_str().unwrap(){"use"=>Menu::UseCancel,"open"=>Menu::OpenCancel,_=>Menu::Register};
        let mut image=fb();context(&mut image,&v,menu,c["cursor"].as_u64().unwrap()as u8,c["frame"].as_u64().unwrap()as u8,&[c["fade"].as_u64().unwrap()as u8;32]);
        for y in 0..160 {for x in 0..240 {let o=(i*240*160+y*240+x)*2;let want=u16::from_le_bytes([expected[o],expected[o+1]]);let p=image.get_pixel(x as u32,y as u32).unwrap();
            let actual=u16::from(p.r>>3)|u16::from(p.g>>3)<<5|u16::from(p.b>>3)<<10;assert_eq!(actual,want,"case{i} {c} ({x},{y})");}}
    }
}

#[test]
fn bag_and_tm_quantity_prefix_and_pixels_match_original_c_for_one_two_and_three_digits() {
    // The original callbacks expand retail gText_TimesStrVar1, not ASCII Q.
    assert_eq!(include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-quantity-001/gText_TimesStrVar1.bin"),
        &[0xb9,0xfd,2,0xff]);
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-teachy-tv/oracle/graphics-quantity-001/cases.json")).unwrap();
    let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-quantity-001/pixels-a.rgb555");
    for(i,c)in cases.as_array().unwrap().iter().enumerate(){
        let screen=if c["screen"]=="Main"{BagScreen::Main}else{BagScreen::TmCase};
        let rows=[BagRow{item_id:if screen==BagScreen::Main{13}else{289},quantity:c["quantity"].as_u64().unwrap()as u16}];
        let mut v=view(screen);v.rows=&rows;v.selected_item=rows[0].item_id;
        let mut image=fb();super::super::draw_windows_with_fades(&mut image,&v,None,0);
        let left=if screen==BagScreen::Main{88}else{80};
        let x=left+c["x"].as_i64().unwrap()as i32;let y=8+c["y"].as_i64().unwrap()as i32;
        assert_eq!(c["bytes"][0],0xb9);assert_eq!(c["bytes"].as_array().unwrap().len(),5);
        for yy in 0..13 {for xx in 0..32 {
            let at=(i*32*13+yy*32+xx)*2;let want=u16::from_le_bytes([expected[at],expected[at+1]]);
            let pixel=image.get_pixel((x+xx as i32)as u32,(y+yy as i32)as u32).unwrap();
            let actual=u16::from(pixel.r>>3)|u16::from(pixel.g>>3)<<5|u16::from(pixel.b>>3)<<10;
            assert_eq!(actual,want,"native quantity case{i} {c}, pixel({xx},{yy})");
        }}
    }
}

#[test]
fn all_58_tm_hm_item_pointer_bytes_and_description_pixels_match_original_c() {
    // Native gItems selects gMoveDescription_* for TMs/HMs. The longer unused
    // description_english strings are present in the ROM too, but do not drive
    // ItemId_GetDescription or its144x64 TM window.
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-teachy-tv/oracle/graphics-tm-descriptions-001/cases.json")).unwrap();
    let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-tm-descriptions-001/pixels-a.rgb555");
    assert_eq!(cases.as_array().unwrap().len(),58);
    assert_eq!(expected.len(),58*144*64*2);
    for(i,c)in cases.as_array().unwrap().iter().enumerate(){
        let item=c["item"].as_u64().unwrap()as u16;
        assert_eq!(item,289+i as u16);
        let bytes:Vec<u8>=c["bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();
        assert_eq!(crate::storage_item_icons::item_description(item),bytes,"retail item pointer{item}");
        assert_eq!((c["font"].as_u64(),c["x"].as_u64(),c["y"].as_u64()),(Some(2),Some(2),Some(3)));
        let mut v=view(BagScreen::TmCase);v.selected_item=item;
        let mut image=fb();super::super::draw_windows_with_fades(&mut image,&v,None,0);
        for y in 0..64 {for x in 0..144 {
            let at=(i*144*64+y*144+x)*2;let want=u16::from_le_bytes([expected[at],expected[at+1]]);
            let p=image.get_pixel(96+x as u32,96+y as u32).unwrap();
            let actual=u16::from(p.r>>3)|u16::from(p.g>>3)<<5|u16::from(p.b>>3)<<10;
            assert_eq!(actual,want,"retail TM/HM{item} description pixel({x},{y})");
        }}
    }
}

#[test]
fn native_tm_description_routing_preserves_all_non_tm_item_bytes() {
    // This frozen preexisting table is a compatibility fixture for every
    // unaffected item. It is intentionally not the native TM/HM oracle above.
    let index=include_str!("../storage_item_icons/data.rs").split("static DESCRIPTIONS:").nth(1).unwrap();
    let old=include_bytes!("../../../../../assets/recreation-storage-items/effects/graphics/assets/item_descriptions.bin");
    let mut item=0u16;
    for line in index.lines().filter(|s|s.trim_start().starts_with('(')) {
        let pair=line.trim_start().split(')').next().unwrap().trim_start_matches('(');
        let mut n=pair.split(',').map(|v|v.parse::<usize>().unwrap());
        let at=n.next().unwrap();let len=n.next().unwrap();
        if !(289..=346).contains(&item) {assert_eq!(crate::storage_item_icons::item_description(item),&old[at..at+len],"unaffected item{item}");}
        item+=1;
    }
    assert_eq!(item,375);
    assert_eq!(crate::storage_item_icons::item_description(375),crate::storage_item_icons::item_description(0));
}

#[test]
fn teachy_bag_and_battle_native_down_arrows_match_original_color_key_blit() {
    let expected=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/graphics-arrows-001/pixels-a.rgb555");
    let backdrop=0x1234u16;
    let channel=|shift:u32|{let n=((backdrop>>shift)&31u16)as u8;(n<<3)|(n>>2)};
    for phase in 0..4 {
        // Exercise the actual bag voice window, whose native background is1.
        let mut bag=fb();voice_box(&mut bag,&VoiceView{lines:&[],reveal:0,scroll_pixels:0,arrow:Some((50,1)),phase},0);
        // The battle helper already honors transparent0. Keep its behavior
        // covered against the same original C blit over an arbitrary backdrop.
        let mut battle=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(channel(0),channel(5),channel(10)));
        crate::teachy_battle::draw_native_down_arrow(&mut battle,66,121,phase,(16,120,224,152));
        for(kind,image)in[(1,&bag),(2,&battle)] {for y in 0..12 {for x in 0..10 {
            let at=((kind*4+phase)*120+y*10+x)*2;
            let want=u16::from_le_bytes([expected[at],expected[at+1]]);
            let p=image.get_pixel(66+x as u32,121+y as u32).unwrap();
            let actual=u16::from(p.r>>3)|u16::from(p.g>>3)<<5|u16::from(p.b>>3)<<10;
            assert_eq!(actual,want,"native arrow kind{kind} phase{phase} pixel({x},{y})");
        }}}
    }
}
