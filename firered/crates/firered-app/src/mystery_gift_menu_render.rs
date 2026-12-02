//! Original Mystery Gift BG3 checkerboard, native windows and Wonder Card/News
//! layouts. Indexed tiles, palettes and encoded labels are preserved source
//! assets; glyphs use the shared original native font decompressor.
use super::*;
use dotzuki_engine::render::Rgba;
use firered_data::{field_text_native::literal, mystery_gift_native::WonderCardRef};

macro_rules! asset {($n:literal)=>{include_bytes!(concat!("../../../assets/recreation-mystery-gift/native/ui/",$n)).as_slice()};}
const BACKGROUND:&[u8]=asset!("menu-background.4bpp");
const BACKGROUND_PAL:&[u8]=asset!("menu-background.gbapal");
const STANDARD:&[u8]=asset!("standard.4bpp");
const STANDARD_PAL:&[u8]=asset!("standard.gbapal");

type Palette=[Rgba;16];
#[derive(Clone,Copy)]
struct Clip {x:i32,y:i32,w:i32,h:i32}
impl Clip {fn contains(self,x:i32,y:i32)->bool{x>=self.x&&x<self.x+self.w&&y>=self.y&&y<self.y+self.h}}
const SCREEN:Clip=Clip{x:0,y:0,w:240,h:160};
fn palette(raw:&[u8])->Palette {std::array::from_fn(|i| {
    let value=u16::from_le_bytes([raw[2*i],raw[2*i+1]]);
    let channel=|n:u16|{let v=(value>>n)&31;((v<<3)|(v>>2)) as u8};
    Rgba::new(channel(0),channel(5),channel(10),255)
})}
fn put(fb:&mut FrameBuffer,x:i32,y:i32,c:Rgba,clip:Clip) {if SCREEN.contains(x,y)&&clip.contains(x,y){fb.set_pixel(x as u32,y as u32,c);}}
fn tile(fb:&mut FrameBuffer,raw:&[u8],index:usize,x:i32,y:i32,pal:&Palette,flip:u16,opaque:bool,clip:Clip) {
    if let Some(raw)=raw.get(index*32..index*32+32) {
        for yy in 0..8 {for xx in 0..8 {
            let sx=if flip&0x400!=0{7-xx}else{xx};let sy=if flip&0x800!=0{7-yy}else{yy};
            let q=(raw[sy*4+sx/2]>>((sx&1)*4))&15;
            if q!=0||opaque {put(fb,x+xx as i32,y+yy as i32,pal[q as usize],clip);}
        }}
    }
}
fn checker(fb:&mut FrameBuffer) {
    let pal=palette(BACKGROUND_PAL);fb.clear(pal[0]);
    for y in 0..20 {for x in 0..30 {
        let id=if y<2 {3}else if (y&1)!=(x&1){1}else{2};
        tile(fb,BACKGROUND,id,x*8,y*8,&pal,0,true,SCREEN);
    }}
}
fn down_arrow(fb:&mut FrameBuffer,frame:u32) {
    let x_offset=[0,16,32,16][((frame/9)%4) as usize];let raw=asset!("down-arrows.4bpp");let p=palette(STANDARD_PAL);
    for y in 0..12 {for x in 0..10 {
        let sx=x+x_offset;let tile_index=(y/8)*16+sx/8;
        let index=tile_index*32+(y%8)*4+(sx%8)/2;
        let q=(raw[index]>>((sx&1)*4))&15;
        if q!=0 {put(fb,216+x as i32,140+y as i32,p[q as usize],SCREEN);}
    }}
}

pub(super) fn raw(symbol:&str)->&'static [u8] {match symbol {
    "gText_MysteryGift2"=>asset!("gText_MysteryGift2.bin"),
    "gText_PickOKCancel"=>asset!("gText_PickOKCancel.bin"),
    "gText_PickOKExit"=>asset!("gText_PickOKExit.bin"),
    "gText_DontHaveCardNewOneInput"=>asset!("gText_DontHaveCardNewOneInput.bin"),
    "gText_DontHaveNewsNewOneInput"=>asset!("gText_DontHaveNewsNewOneInput.bin"),
    "gText_WhereShouldCardBeAccessed"=>asset!("gText_WhereShouldCardBeAccessed.bin"),
    "gText_WhereShouldNewsBeAccessed"=>asset!("gText_WhereShouldNewsBeAccessed.bin"),
    "gText_ThrowAwayWonderCard"=>asset!("gText_ThrowAwayWonderCard.bin"),
    "gText_HaventReceivedCardsGift"=>asset!("gText_HaventReceivedCardsGift.bin"),
    "gText_WhatToDoWithCards"=>asset!("gText_WhatToDoWithCards.bin"),
    "gText_WhatToDoWithNews"=>asset!("gText_WhatToDoWithNews.bin"),
    "gText_IfThrowAwayCardEventWontHappen"=>asset!("gText_IfThrowAwayCardEventWontHappen.bin"),
    "gText_OkayToDiscardNews"=>asset!("gText_OkayToDiscardNews.bin"),
    "gText_HaventReceivedGiftOkayToDiscard"=>asset!("gText_HaventReceivedGiftOkayToDiscard.bin"),
    "gText_DataWillBeSaved"=>asset!("gText_DataWillBeSaved.bin"),
    "gText_SaveCompletedPressA"=>asset!("gText_SaveCompletedPressA.bin"),
    "gText_WonderCardThrownAway"=>asset!("gText_WonderCardThrownAway.bin"),
    "gText_WonderNewsThrownAway"=>asset!("gText_WonderNewsThrownAway.bin"),
    "gText_WonderCardReceived"=>asset!("gText_WonderCardReceived.bin"),
    "gText_NothingSentOver"=>asset!("gText_NothingSentOver.bin"),
    "gText_AlreadyHadCard"=>asset!("gText_AlreadyHadCard.bin"),
    "gText_CommunicationCanceled"=>asset!("gText_CommunicationCanceled.bin"),
    _=>asset!("gText_CommunicationError.bin"),
}}

pub(super) fn encode_msg(s: &str) -> Vec<u8> {
    literal(s)
        .or_else(|_| literal(&s.replace('…', "...").replace('’', "'")))
        .unwrap_or_else(|_| asset!("gText_CommunicationError.bin").to_vec())
}

pub(super) fn notice_bytes(symbol: &str, peer: &str) -> Vec<u8> {
    let peer = if peer.is_empty() { "TRAINER" } else { peer };
    match symbol {
        "gText_Communicating" => encode_msg("Communicating…"),
        "gText_SendingWonderCard" => encode_msg("Sending your WONDER CARD…"),
        "gText_SendingWonderNews" => encode_msg("Sending your WONDER NEWS item…"),
        "gText_WonderCardReceivedFrom" => {
            encode_msg(&format!("A WONDER CARD has been received\nfrom {peer}."))
        }
        "gText_WonderNewsReceivedFrom" => {
            encode_msg(&format!("A WONDER NEWS item has been\nreceived from {peer}."))
        }
        "gText_WonderNewsReceived" => encode_msg("A new WONDER NEWS item has been\nreceived."),
        "gText_WonderCardSentTo" => {
            encode_msg(&format!("Your WONDER CARD has been sent\nto {peer}."))
        }
        "gText_WonderNewsSentTo" => {
            encode_msg(&format!("Your WONDER NEWS item has been\nsent to {peer}."))
        }
        "gText_NewStampReceived" => encode_msg("A new STAMP has been received."),
        "gText_StampSentTo" => encode_msg(&format!("A STAMP has been sent to {peer}.")),
        "gText_AlreadyHadNews" => encode_msg("You already had that\nWONDER NEWS item."),
        "gText_AlreadyHadStamp" => encode_msg("You already had that\nSTAMP."),
        "gText_NoMoreRoomForStamps" => encode_msg("There's no more room for adding\nSTAMPS."),
        "gText_OtherTrainerHasCard" => {
            encode_msg("The other TRAINER has the same\nWONDER CARD already.")
        }
        "gText_OtherTrainerHasNews" => {
            encode_msg("The other TRAINER has the same\nWONDER NEWS already.")
        }
        "gText_OtherTrainerHasStamp" => {
            encode_msg("The other TRAINER has the same\nSTAMP already.")
        }
        "gText_OtherTrainerCanceled" => {
            encode_msg("The other TRAINER canceled\ncommunication.")
        }
        "gText_CantSendGiftToTrainer" => {
            encode_msg("You can't send a MYSTERY GIFT to\nthis TRAINER.")
        }
        "gText_CantAcceptCardFromTrainer" => {
            encode_msg("You can't accept a WONDER CARD\nfrom this TRAINER.")
        }
        "gText_CantAcceptNewsFromTrainer" => {
            encode_msg("You can't accept WONDER NEWS\nfrom this TRAINER.")
        }
        other => raw(other).to_vec(),
    }
}

use crate::native_menu_text::walk_text;

fn text(fb:&mut FrameBuffer,raw:&[u8],x:i32,y:i32,font:u8,colors:[u8;3],pal:&Palette,clip:Clip)->Result<i32,String> {
    walk_text(raw,font,colors,|xx,yy,q|put(fb,x+xx,y+yy,pal[usize::from(q)],clip))
}
pub(super) fn width(raw:&[u8],font:u8)->Result<i32,String>{walk_text(raw,font,[0,1,2],|_,_,_|{})}
pub(super) fn field(raw:&[u8])->Vec<u8>{raw.iter().copied().chain([255]).collect()}
pub(super) fn validate_card(card:&[u8;332])->Result<(),String> {
    let card=WonderCardRef(card);
    for raw in [card.title(),card.subtitle(),card.body(0).unwrap(),card.body(1).unwrap(),card.body(2).unwrap(),card.body(3).unwrap(),card.footer(0).unwrap()] {
        width(&field(raw),3)?;
    }
    if card.card_type()==0 {width(&field(card.footer(1).unwrap()),3)?;}
    else if card.card_type()==2 {
        // Original BufferCardText consumes CHAR_DYNAMIC,id,width as a tuple.
        // The C loop assumes all operands fit its40-byte card field; admission
        // must not let an unterminated tuple strand the host render callback.
        let source=card.footer(1).unwrap();let mut at=0;
        while at<source.len()&&source[at]!=255 {
            let start=at;while at<source.len()&&source[at]!=0xf7&&source[at]!=255 {at+=1;}
            width(&field(&source[start..at]),3)?;
            if at<source.len()&&source[at]==0xf7 {
                if source.len()-at<3 {return Err("truncated native card stat tuple".into());}
                at+=3; // Complete unknown IDs retain the original skip rule.
            }
        }
    }
    Ok(())
}

fn frame(fb:&mut FrameBuffer,x:i32,y:i32,w:i32,h:i32,user:Option<usize>)->Palette {
    let pal=if let Some(style)=user {
        let (_,p)=firered_data::studio_window_art::user(style);
        std::array::from_fn(|i|{let c=p[i];Rgba::new(c[0],c[1],c[2],255)})
    }else{palette(STANDARD_PAL)};
    for yy in 0..h{for xx in 0..w{put(fb,x+xx,y+yy,pal[1],SCREEN);}}
    for ty in -1..=h/8 {for tx in -1..=w/8 {
        if (0..w/8).contains(&tx)&&(0..h/8).contains(&ty){continue;}
        let row=if ty<0{0}else if ty>=h/8{2}else{1};let col=if tx<0{0}else if tx>=w/8{2}else{1};
        let index=(row*3+col) as usize;
        if let Some(style)=user {
            let (sheet,_)=firered_data::studio_window_art::user(style);
            for yy in 0..8 {for xx in 0..8 {
                let sx=col*8+xx;let sy=row*8+yy;let byte=sheet[(sy*12+sx/2) as usize];
                let q=(byte>>if sx&1==0{4}else{0})&15;
                if q!=0 {put(fb,x+tx*8+xx,y+ty*8+yy,pal[q as usize],SCREEN);}
            }}
        } else {tile(fb,STANDARD,index,x+tx*8,y+ty*8,&pal,0,false,SCREEN);}
    }}pal
}
fn message(fb:&mut FrameBuffer,source:&[u8],width:i32)->Result<(),String> {
    let p=frame(fb,8,120,width,32,None);
    text(fb,source,8,122,2,[1,2,3],&p,Clip{x:8,y:120,w:width,h:32})?;Ok(())
}
fn list(fb:&mut FrameBuffer,labels:&[Vec<u8>],x:i32,y:i32,w:i32,h:i32,cursor:usize,style:usize,spacing:i32)->Result<(),String> {
    let p=frame(fb,x,y,w,h,Some(style));let clip=Clip{x,y,w,h};
    for (i,label) in labels.iter().enumerate(){text(fb,label,x+8,y+i as i32*spacing,2,[1,2,3],&p,clip)?;}
    text(fb,asset!("gText_SelectorArrow2.bin"),x,y+cursor as i32*spacing,2,[1,2,3],&p,clip)?;Ok(())
}
fn centered_list(fb:&mut FrameBuffer,labels:&[&str],cursor:usize,style:usize)->Result<(),String> {
    let labels:Vec<_>=labels.iter().map(|s|literal(s)).collect::<Result<_,_>>()?;
    let max=labels.iter().map(|s|width(s,2)).collect::<Result<Vec<_>,_>>()?.into_iter().max().unwrap_or(0);
    let tiles=(((max+9)/8)+2)&!1;
    list(fb,&labels,(30-tiles)*4,40,tiles*8,40,cursor,style,14)
}
pub(super) fn graphics(bg:usize,news:bool)->(&'static [u8],&'static [u8],&'static [u8]) {
    let bg=bg.min(7);
    let card_tiles=[asset!("card-0.4bpp"),asset!("card-1.4bpp"),asset!("card-2.4bpp"),asset!("card-2.4bpp"),asset!("card-2.4bpp"),asset!("card-2.4bpp"),asset!("card-6.4bpp"),asset!("card-7.4bpp")];
    let card_maps=[asset!("card-0.map"),asset!("card-1.map"),asset!("card-2.map"),asset!("card-2.map"),asset!("card-2.map"),asset!("card-2.map"),asset!("card-6.map"),asset!("card-7.map")];
    let card_pals=[asset!("card-0.gbapal"),asset!("card-1.gbapal"),asset!("card-2.gbapal"),asset!("card-3.gbapal"),asset!("card-4.gbapal"),asset!("card-5.gbapal"),asset!("card-6.gbapal"),asset!("card-7.gbapal")];
    let news_tiles=[asset!("news-0.4bpp"),asset!("news-1.4bpp"),asset!("news-2.4bpp"),asset!("news-2.4bpp"),asset!("news-2.4bpp"),asset!("news-2.4bpp"),asset!("news-6.4bpp"),asset!("news-7.4bpp")];
    let news_maps=[asset!("news-0.map"),asset!("news-1.map"),asset!("news-2.map"),asset!("news-2.map"),asset!("news-2.map"),asset!("news-2.map"),asset!("news-6.map"),asset!("news-7.map")];
    let news_pals=[asset!("news-0.gbapal"),asset!("news-1.gbapal"),asset!("news-2.gbapal"),asset!("news-3.gbapal"),asset!("news-4.gbapal"),asset!("news-5.gbapal"),asset!("news-6.gbapal"),asset!("news-7.gbapal")];
    if news {(news_tiles[bg],news_maps[bg],news_pals[bg])}else{(card_tiles[bg],card_maps[bg],card_pals[bg])}
}
fn card(fb:&mut FrameBuffer,gift:&MysteryGiftSave876)->Result<(),String> {
    let card=gift.card();let (tiles,map,pal)=graphics(usize::from(card.background()),false);let pal=palette(pal);
    for (i,raw) in map.chunks_exact(2).enumerate(){let entry=u16::from_le_bytes(raw.try_into().unwrap());tile(fb,tiles,(entry&1023) as usize,(i%30) as i32*8,(i/30) as i32*8,&pal,entry,false,SCREEN);}
    let p=palette(STANDARD_PAL);
    let header=Clip{x:8,y:8,w:200,h:32};let body=Clip{x:8,y:48,w:224,h:64};let footer=Clip{x:8,y:112,w:224,h:40};
    text(fb,&field(card.title()),8,9,3,[0,1,2],&p,header)?;
    let subtitle=field(card.subtitle());let x=(160-width(&subtitle,3)?).max(0);
    text(fb,&subtitle,8+x,25,3,[0,1,2],&p,header)?;
    if card.id_number()!=0 {text(fb,&literal(&card.id_number().min(999999).to_string())?,174,25,2,[0,1,2],&p,header)?;}
    for line in 0..4 {text(fb,&field(card.body(line).unwrap()),8,50+line as i32*16,3,[0,2,3],&p,body)?;}
    let offset=if card.card_type()==1{4}else{7};
    text(fb,&field(card.footer(0).unwrap()),8,112+offset,3,[0,2,3],&p,footer)?;
    if card.card_type()==0 {text(fb,&field(card.footer(1).unwrap()),8,128+offset,3,[0,2,3],&p,footer)?;}
    else if card.card_type()==2 {stat_footer(fb,gift,&p,footer)?;}
    let icon=u16::from_le_bytes(gift.0[0x31a..0x31c].try_into().unwrap());
    if icon!=0 {mon_icon(fb,icon,204,4);}
    if card.card_type()==1&&card.max_stamps()>0 {
        for i in 0..usize::from(card.max_stamps()).min(7) {
            if let Some((sp,_))=gift.stamp_slot(i) {mon_icon(fb,sp,200-32*i as i32,120);}
        }
    }
    Ok(())
}
fn stat_footer(fb:&mut FrameBuffer,gift:&MysteryGiftSave876,p:&Palette,clip:Clip)->Result<(),String> {
    let source=gift.card().footer(1).unwrap();let mut at=0;let mut x=8;
    while at<40&&source[at]!=255 {
        let start=at;while at<40&&source[at]!=0xf7&&source[at]!=255{at+=1;}
        x+=text(fb,&field(&source[start..at]),x,135,3,[0,2,3],p,clip)?;
        if at<40&&source[at]==0xf7 {
            if at+2>=40 {return Err("truncated card stat field".into());}
            let id=usize::from(source[at+1]);let advance=source[at+2];at+=3;
            if id<3 {let value=u16::from_le_bytes(gift.0[0x314+2*id..0x316+2*id].try_into().unwrap()).min(999);
                x+=text(fb,&literal(&format!("{value:03}"))?,x,135,2,[0,2,3],p,clip)?+i32::from(advance);}
        }
    }Ok(())
}
fn mon_icon(fb:&mut FrameBuffer,species:u16,x:i32,y:i32) {
    let dex=firered_data::Pokedex::shared();
    if let Some(pixels)=dex.native_species_name(species).and_then(|name|firered_data::IconDb::shared().icon_frame_for(name,0,0,false)) {
        for yy in 0..32 {for xx in 0..32 {let i=(yy*32+xx)*4;let p=&pixels[i..i+4];if p[3]!=0 {put(fb,x+xx as i32,y+yy as i32,Rgba::new(p[0],p[1],p[2],p[3]),SCREEN);}}}
    } else {
        let p=palette(asset!("icon-palette-0.gbapal"));let raw=asset!("question-mark.4bpp");
        for row in 0..4 {for col in 0..4 {tile(fb,raw,row*4+col,x+col as i32*8,y+row as i32*8,&p,0,false,SCREEN);}}
    }
}
fn news(fb:&mut FrameBuffer,gift:&MysteryGiftSave876,scroll:u8)->Result<(),String> {
    let source=&gift.0[4..0x1c0];let bg=if source[3]<8{source[3] as usize}else{0};
    let (tiles,map,pal)=graphics(bg,true);let pal=palette(pal);let clip=Clip{x:0,y:26,w:240,h:126};
    for (i,raw) in map.chunks_exact(2).enumerate(){let entry=u16::from_le_bytes(raw.try_into().unwrap());let y=(i/30) as i32*8;
        tile(fb,tiles,(entry&1023) as usize,(i%30) as i32*8,if y<24{y}else{y-i32::from(scroll)*16},&pal,entry,false,if y<24{SCREEN}else{clip});}
    let p=palette(STANDARD_PAL);let title=field(&source[4..44]);let x=(224-width(&title,3)?).max(0)/2;
    text(fb,&title,8+x,6,3,[0,1,2],&p,Clip{x:8,y:0,w:224,h:24})?;
    for line in 0..10 {text(fb,&field(&source[44+line*40..84+line*40]),8,26+16*line as i32-i32::from(scroll)*16,3,[0,2,3],&p,clip)?;}Ok(())
}
fn draw_inner(menu:&MysteryGiftMenu,fb:&mut FrameBuffer)->Result<(),String> {
    checker(fb);let p=palette(STANDARD_PAL);
    let on_card=matches!(menu.phase,Phase::Card|Phase::CardOptions|Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm);
    if on_card {
        if let Some(gift)=&menu.committed.mystery_gift {if menu.is_news{news(fb,gift,menu.video.scroll_offset as u8)?;}else{card(fb,gift)?;}}
    } else {
        text(fb,raw("gText_MysteryGift2"),2,2,2,[0,1,2],&p,Clip{x:0,y:0,w:240,h:16})?;
        let hint=raw(if matches!(menu.phase,Phase::Source|Phase::Carrier|Phase::ReplaceConfirm|Phase::UnreceivedReplaceConfirm){"gText_PickOKExit"}else{"gText_PickOKCancel"});
        text(fb,hint,222-width(hint,0)?,2,0,[0,1,2],&p,Clip{x:0,y:0,w:240,h:16})?;
    }
    let style=usize::from(menu.committed.frame_type)%10;
    match menu.phase {
        Phase::Top=>centered_list(fb,&["WONDER CARDS","WONDER NEWS","EXIT"],menu.cursor,style)?,
        Phase::Source=>{
            message(fb,raw(if menu.is_news{"gText_WhereShouldNewsBeAccessed"}else{"gText_WhereShouldCardBeAccessed"}),224)?;
            centered_list(fb,&["WIRELESS COMMUNICATION","FRIEND","CANCEL"],menu.cursor,style)?;
        }
        Phase::Carrier=>{message(fb,&literal("Select a WONDER CARD.")?,224)?;centered_list(fb,&["AURORATICKET","MYSTICTICKET","CANCEL"],menu.cursor,style)?;}
        Phase::NoGift=>{message(fb,&notice_bytes(menu.notice,&menu.peer_name),224)?;down_arrow(fb,menu.frame);}
        Phase::WirelessReceiveWait=>message(fb,&notice_bytes("gText_Communicating",""),224)?,
        Phase::Sending=>message(fb,&notice_bytes(if menu.is_news{"gText_SendingWonderNews"}else{"gText_SendingWonderCard"},""),224)?,
        Phase::SendSuccess=>message(fb,&notice_bytes(if menu.is_news{"gText_WonderNewsSentTo"}else{"gText_WonderCardSentTo"},&menu.peer_name),224)?,
        Phase::CardOptions=>{
            message(fb,raw(if menu.is_news{"gText_WhatToDoWithNews"}else{"gText_WhatToDoWithCards"}),152)?;
            let options=menu.options();let labels=options.iter().map(|s|literal(s)).collect::<Result<Vec<_>,_>>()?;
            let (top,height)=if options.len()==4{(96,56)}else if options.len()==3{(112,40)}else{(120,32)};
            list(fb,&labels,176,top,56,height,menu.cursor,style,if options.len()==2{16}else{14})?;
        }
        Phase::ReplaceConfirm|Phase::UnreceivedReplaceConfirm|Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm=>{
            let symbol=match menu.phase {Phase::ReplaceConfirm=>"gText_ThrowAwayWonderCard",Phase::UnreceivedReplaceConfirm=>"gText_HaventReceivedCardsGift",Phase::DiscardConfirm=>"gText_IfThrowAwayCardEventWontHappen",_=>"gText_HaventReceivedGiftOkayToDiscard"};
            let discard=matches!(menu.phase,Phase::DiscardConfirm|Phase::UnreceivedDiscardConfirm);
            message(fb,raw(symbol),if discard{160}else{224})?;
            list(fb,&[literal("YES")?,literal("NO")?],184,if discard{120}else{72},48,32,menu.cursor,style,16)?;
        }
        Phase::ReceiveSuccess=>{
            let source=if menu.elapsed<=120{literal("Communication completed.")?}
            else if menu.is_news {notice_bytes(if menu.source_is_friend{"gText_WonderNewsReceivedFrom"}else{"gText_WonderNewsReceived"},&menu.peer_name)}
            else if menu.source_is_friend {notice_bytes("gText_WonderCardReceivedFrom",&menu.peer_name)}
            else {raw("gText_WonderCardReceived").to_vec()};
            message(fb,&source,224)?;
        }
        Phase::Saving=>message(fb,raw("gText_DataWillBeSaved"),224)?,
        Phase::SaveResult=>message(fb,raw("gText_SaveCompletedPressA"),224)?,
        Phase::Error=>message(fb,&literal("Save or communication failed.\nPlease try again.")?,224)?,
        Phase::Exit|Phase::Card=>(),
    }Ok(())
}
pub(super) fn draw(menu:&MysteryGiftMenu,fb:&mut FrameBuffer) {
    if draw_inner(menu,fb).is_err() {checker(fb);let _=message(fb,raw("gText_CommunicationError"),224);}
}
