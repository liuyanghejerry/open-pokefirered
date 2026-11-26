//! Original host log projection, separate from the controller's typed protocol.
use crate::mail_read::controller::*;
use std::fmt::Write;

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(s, "{b:02x}").unwrap()
    }
    s
}
fn graphics(t: u8, k: AssetKind) -> String {
    let stem = [
        "orange", "harbor", "glitter", "mech", "wood", "wave", "bead", "shadow", "tropic", "dream",
        "fab", "retro",
    ][t as usize];
    let tail = match k {
        AssetKind::Palette => "palette_pal",
        AssetKind::Tiles => "tiles_sheet",
        AssetKind::Map => "map_tilemap",
    };
    format!("gFile_graphics_mail_{stem}_{tail}")
}
pub fn project(events: &[TraceEvent], intl_label: &str) -> String {
    let mut s = String::new();
    for e in events {
        match e {
        TraceEvent::Enter(name,state)|TraceEvent::Exit(name,state)=>{let prefix=if matches!(e,TraceEvent::Enter(..)){"ENTER"}else{"EXIT"};write!(s,"{prefix}.{name}").unwrap();if let Some(state)=state{write!(s,"(state={state})").unwrap();}s.push(';');},
        TraceEvent::StringCopy(n)=>write!(s,"StringCopy(length={n});").unwrap(),
        TraceEvent::StringLength(n)=>write!(s,"StringLength={n};").unwrap(),
        TraceEvent::Request(r)=>match r {
            Request::Allocate{host_bytes,..}=>write!(s,"AllocZeroed(host_bytes={host_bytes});").unwrap(),
            Request::FreeResources{zeroed}=>write!(s,"FreeMailResources(nonzero_bytes={});",if *zeroed{0}else{1}).unwrap(),
            Request::SetMain(c)=>write!(s,"SetMainCallback2({});",c.name()).unwrap(),
            Request::SetVBlank(c)=>write!(s,"SetVBlankCallback({});",c.name()).unwrap(),
            Request::Simple(v)=>s.push_str(match v {
                Simple::ScanlineStop=>"ScanlineEffect_Stop;",Simple::ResetTasks=>"ResetTasks;",Simple::ResetSpriteData=>"ResetSpriteData;",Simple::FreeSpritePalettes=>"FreeAllSpritePalettes;",Simple::ResetTempTiles=>"ResetTempTileDataBuffers;",Simple::DeactivateTextPrinters=>"DeactivateAllTextPrinters;",Simple::RunTextPrinters=>"RunTextPrinters;",Simple::LoadOam=>"LoadOam;",Simple::SpriteCopyRequests=>"ProcessSpriteCopyRequests;",Simple::TransferPalette=>"TransferPlttBuffer;",Simple::AnimateSprites=>"AnimateSprites;",Simple::BuildOam=>"BuildOamBuffer;",Simple::FreeWindows=>"FreeAllWindowBuffers;"}),
            Request::Gpu{offset,value}=>write!(s,"SetGpuReg({offset},{value});").unwrap(),
            Request::Help(n)=>write!(s,"SetHelpContext({n});").unwrap(),
            Request::ClearOam{value,bytes}=>write!(s,"CpuFill16(OAM,{value},{bytes});").unwrap(),
            Request::ResetFade=>s.push_str("ResetPaletteFade;"),
            Request::ResetBgs(flag)=>write!(s,"ResetBgsAndClearDma3BusyFlags({});",*flag as u8).unwrap(),
            Request::InitBgs{mode,templates}=>{write!(s,"InitBgs(mode={mode},count={},templates=",templates.len()).unwrap();for t in templates{write!(s,"{}:{}:{}:{}:{}:{}:{},",t[0],t[1],t[2],t[3],t[4],t[5],t[6]).unwrap();}s.push_str(");");},
            Request::SetTilemapBuffer(bg)=>write!(s,"SetBgTilemapBuffer({bg});").unwrap(),
            Request::InitWindows{templates,..}=>{s.push_str("InitWindows(");for t in templates{write!(s,"{}:{}:{}:{}:{}:{}:{},",t[0],t[1],t[2],t[3],t[4],t[5],t[6]).unwrap();}s.push_str(");");},
            Request::Decompress{bg,stationery,size,offset,mode}=>write!(s,"DecompressTiles(bg={bg},src={},size={size},offset={offset},mode={mode});",graphics(*stationery,AssetKind::Tiles)).unwrap(),
            Request::DmaBusy(b)=>write!(s,"FreeTempTileDataBuffersIfPossible={};",*b as u8).unwrap(),
            Request::FillBg{bg,tile,x,y,width,height}=>write!(s,"FillBg(bg={bg},tile={tile},x={x},y={y},w={width},h={height});").unwrap(),
            Request::CopyMap{bg,stationery,size,offset}=>write!(s,"CopyMap(bg={bg},src={},size={size},offset={offset});",graphics(*stationery,AssetKind::Map)).unwrap(),
            Request::CopyBg(bg)=>write!(s,"CopyBgTilemapToVram({bg});").unwrap(),
            Request::TextPalette{index}=>write!(s,"GetTextWindowPalette({index})=FIXTURE;").unwrap(),
            Request::LoadPalette{source,offset,..}=>{let name=match source{PaletteSource::TextWindow(_)=>"TEXT_PALETTE_FIXTURE".to_string(),PaletteSource::Stationery(t)=>graphics(*t,AssetKind::Palette)};write!(s,"LoadPalette(src={name},offset={offset},size=32);").unwrap();},
            Request::QueueBusy(b)=>write!(s,"LinkRecvQueueMoreThan2={};",*b as u8).unwrap(),
            Request::LoadIconPalette(sp)=>write!(s,"LoadMonIconPalette({sp});").unwrap(),
            Request::CreateIcon{species,x,y,priority,extra,sprite_id}=>write!(s,"CreateMonIcon(species={species},x={x},y={y},priority={priority},extra={})={sprite_id};",*extra as u8).unwrap(),
            Request::ShowBg(bg)=>write!(s,"ShowBg({bg});").unwrap(),
            Request::BeginFade{selected,delay,start,end,color,..}=>write!(s,"BeginNormalPaletteFade(selected={selected},delay={delay},start={start},end={end},color={color});").unwrap(),
            Request::LinkActive(b)=>write!(s,"MenuHelpers_IsLinkActive={};",*b as u8).unwrap(),
            Request::WordInvalid{word,invalid}=>write!(s,"IsECWordInvalid({word})={};",*invalid as u8).unwrap(),
            Request::WordLookup{group,index,..}=>write!(s,"GetECWord(group={group},index={index})=FIXTURE;").unwrap(),
            Request::Internationalize{language,..}=>write!(s,"ConvertInternationalString(lang={language},{intl_label});").unwrap(),
            Request::PutWindow(window)=>write!(s,"PutWindowTilemap({window});").unwrap(),
            Request::FillWindow{window,value}=>write!(s,"FillWindowPixelBuffer({window},{value});").unwrap(),
            Request::Text{window,font,x,y,color,speed,bytes}=>write!(s,"Text3(win={window},font={font},x={x},y={y},color={}:{}:{},speed={speed},bytes={});",color[0],color[1],color[2],hex(bytes)).unwrap(),
            Request::Width{font,spacing,width,..}=>write!(s,"GetStringWidth(font={font},From,spacing={spacing})={width};").unwrap(),
            Request::CopyWindow{window,mode}=>write!(s,"CopyWindowToVram({window},{mode});").unwrap(),
            Request::UpdateFade(b)=>write!(s,"UpdatePaletteFade={};",*b as u8).unwrap(),
            Request::FreeIconPalette(sp)=>write!(s,"FreeMonIconPalette({sp});").unwrap(),
            Request::DestroyIcon(id)=>write!(s,"DestroyMonIcon({id});").unwrap(),
            Request::OwnerMain(id)=>write!(s,"SAVED_CALLBACK_{};",if *id==0{"A"}else{"B"}).unwrap(),
            Request::OwnerVBlank(id)=>write!(s,"OWNER_VBLANK_{id};").unwrap(),
        }
    }
    }
    s
}
