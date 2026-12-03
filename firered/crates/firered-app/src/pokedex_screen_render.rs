//! Native FRLG Pokédex graphics. Indexed CPU windows/tilemaps, queued copies
//! and VBlank-visible VRAM/OAM are deliberately distinct. No owner clock,
//! input, RNG, save mutation or autonomous palette fade belongs here.
//!
//! Uses original indexed artwork and original integer geometry. Alpha output
//! follows mGBA0.10.5's RGB8 mColorMix5Bit reference, not a physical-LCD claim.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::pokedex_screen::{self as data, Snapshot};
use firered_data::{LatinFont, SmallFont};
use serde::Deserialize;
use std::collections::BTreeMap;
use crate::pokedex_screen::ScreenState;

const TILES: &[u8] = include_bytes!("../../../assets/pokedex_native/tiles.4bpp");
const PALS: &[u8] = include_bytes!("../../../assets/pokedex_native/palettes.u16le");
const CATALOG: &str = include_str!("../../../assets/pokedex_native/catalog.json");
pub(crate) static FRONTS: &[u8] = include_bytes!("../../../assets/pokedex_native/fronts.4bpp");
pub(crate) static MON_PALS: &[u8] = include_bytes!("../../../assets/pokedex_native/mon_palettes.u16le");
pub(crate) static SHINY_PALS: &[u8] = include_bytes!("../../../assets/pokedex_native/shiny_palettes.u16le");
const MENU_INFO: &[u8] = include_bytes!("../../../assets/pokedex_native/menu_info.4bpp");
pub(crate) static ICONS: &[u8] = include_bytes!("../../../assets/trainer_card_original/mon_icons.4bpp");
pub(crate) static ICON_OFFSETS: &[u8] = include_bytes!("../../../assets/trainer_card_original/mon_icon_offsets.u32");
pub(crate) static ICON_PALS: &[u8] = include_bytes!("../../../assets/trainer_card_original/mon_icon_palettes.u8");
pub(crate) static ICON_PALETTES: [&[u8]; 3] = [
    include_bytes!("../../../assets/trainer_card_original/icons0.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/icons1.gbapal"),
    include_bytes!("../../../assets/trainer_card_original/icons2.gbapal"),
];
pub(crate) fn picture_catalog() -> &'static BTreeMap<String, Chunk> {
    static DATA: std::sync::OnceLock<BTreeMap<String, Chunk>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../../assets/pokedex_native/front_catalog.json")).unwrap())
}

#[cfg(test)]
#[path = "tests/pokedex_screen_render_native_leaves_tests.rs"]
mod native_leaves_tests;
#[cfg(test)]
#[path = "tests/pokedex_screen_render_graphics_rom_tests.rs"]
mod graphics_rom_tests;
pub(crate) fn mon_palette_catalog(shiny: bool) -> &'static BTreeMap<String, Chunk> {
    static NORMAL: std::sync::OnceLock<BTreeMap<String, Chunk>> = std::sync::OnceLock::new();
    static SHINY: std::sync::OnceLock<BTreeMap<String, Chunk>> = std::sync::OnceLock::new();
    if shiny { SHINY.get_or_init(|| serde_json::from_str(include_str!("../../../assets/pokedex_native/shiny_palette_catalog.json")).unwrap()) }
    else { NORMAL.get_or_init(|| serde_json::from_str(include_str!("../../../assets/pokedex_native/mon_palette_catalog.json")).unwrap()) }
}
fn words(bytes: &[u8]) -> Vec<u16> { bytes.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect() }

#[derive(Deserialize)]
pub(crate) struct Chunk {
    pub(crate) offset: usize,
    pub(crate) bytes: usize,
    #[serde(default)]
    pub(crate) width: usize,
    #[serde(default)]
    pub(crate) height: usize,
}
#[derive(Deserialize)]
struct Catalog {
    tiles: BTreeMap<String, Chunk>,
    palettes: BTreeMap<String, Chunk>,
}
fn catalog() -> &'static Catalog {
    static DATA: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(CATALOG).expect("original dex graphics catalog"))
}
fn art(name: &str) -> (&'static [u8], usize, usize) {
    let c = &catalog().tiles[name];
    (&TILES[c.offset..c.offset + c.bytes], c.width, c.height)
}
fn palette(name: &str) -> Vec<u16> {
    let c = &catalog().palettes[name];
    PALS[c.offset..c.offset + c.bytes]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect()
}
fn rgb(c: u16) -> Rgba {
    let channel = |shift: u32| {
        let v = ((c >> shift) & 31u16) as u8;
        (v << 3) | (v >> 2)
    };
    Rgba::rgb(channel(0), channel(5), channel(10))
}
fn native_pixel(data: &[u8], width: usize, x: usize, y: usize) -> u8 {
    let tile = (y / 8) * (width / 8) + x / 8;
    let byte = data.get(tile * 32 + (y & 7) * 4 + (x & 7) / 2).copied().unwrap_or(0);
    (byte >> ((x & 1) * 4)) & 15
}

#[derive(Clone, Debug)]
pub(crate) struct PaletteWrite {
    /// Native color offset0..511, not a byte offset.
    pub offset: usize,
    pub colors: Vec<u16>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowTemplate {
    pub bg: u8,
    pub left: u8,
    pub top: u8,
    pub width: u8,
    pub height: u8,
    pub palette: u8,
    pub base: u16,
}
impl WindowTemplate {
    pub(crate) const fn new(bg: u8, left: u8, top: u8, width: u8, height: u8, palette: u8, base: u16) -> Self {
        Self { bg, left, top, width, height, palette, base }
    }
}

#[derive(Clone)]
struct Window {
    template: WindowTemplate,
    pixels: Vec<u8>,
}
#[derive(Clone)]
struct Bg {
    map: [u16; 1024],
    char_base: usize,
    map_base: usize,
    visible: bool,
    x: i32,
    y: i32,
}
#[derive(Clone)]
struct Object {
    pixels: Vec<u8>, width: usize, height: usize,
    left: i32, top: i32, scale: u16, priority: u8, bank: u8, visible: bool,
    arrow: Option<(u8,u8,bool)>, // direction, sine position, initialized
}
#[derive(Clone)]
struct ArrowPair { ids:[u8;2], current:u16, min:u16, max:u16 }

pub(crate) struct DexGraphics {
    national: bool,
    bgs: [Bg; 4],
    windows: Vec<Option<Window>>,
    vram: Vec<u8>,
    pending_vram: Vec<(usize, Vec<u8>)>,
    palette_writes: Vec<PaletteWrite>,
    turn_maps: Option<[[u16; 1024]; 3]>,
    objects: Vec<Option<Object>>,
    arrows: BTreeMap<u8,ArrowPair>,
    cursors: BTreeMap<u8,u8>,
    oam: Vec<Option<Object>>,
    pending_oam: Option<Vec<Option<Object>>>,
    area_markers: Vec<firered_data::dex_area::AreaMarker>,
    area_visible: bool,
    area_voff: i32,
    shown_area: (Vec<firered_data::dex_area::AreaMarker>,bool,i32),
    pending_area: Option<(Vec<firered_data::dex_area::AreaMarker>,bool,i32)>,
    objwin: bool,
}

impl DexGraphics {
    pub(crate) fn debug_area_markers(&self) -> Vec<usize> {
        self.area_markers.iter().map(|m| m.area).collect()
    }

    pub(crate) fn new(snapshot: &Snapshot) -> Self {
        Self {
            national: snapshot.national,
            bgs: std::array::from_fn(|i| Bg {
                map: [0; 1024],
                char_base: [0, 2, 2, 0][i],
                map_base: [5, 4, 6, 7][i],
                visible: false,
                x: 0,
                y: 0,
            }),
            windows: vec![None; 32],
            vram: vec![0; 0x10000],
            pending_vram: Vec::new(),
            palette_writes: Vec::new(),
            turn_maps: None,
            objects:vec![None;64],arrows:BTreeMap::new(),cursors:BTreeMap::new(),
            oam:vec![None;64],pending_oam:None,
            area_markers:Vec::new(),area_visible:false,area_voff:0,
            shown_area:(Vec::new(),false,0),pending_area:None,objwin:false,
        }
    }

    pub(crate) fn load_resources(&mut self) {
        let theme = if self.national { "national_bg" } else { "kanto_bg" };
        self.load_palette(0, palette(theme));
        self.pending_vram.push((0, art(theme).0.to_vec()));
        assert_eq!(self.add_window(WindowTemplate::new(0, 0, 0, 30, 2, 15, 0x3c4)), 0);
        assert_eq!(self.add_window(WindowTemplate::new(0, 0, 18, 30, 2, 15, 0x388)), 1);
        self.fill_bg(3, 1, 0, 0, 32, 32, Some(0));
        self.fill_bg(2, 0, 0, 0, 32, 32, None);
        self.fill_bg(1, 0, 0, 0, 32, 32, None);
        self.fill_bg(0, 3, 0, 0, 32, 2, Some(15));
        self.fill_bg(0, 0, 0, 2, 32, 16, None);
        self.fill_bg(0, 3, 0, 18, 32, 2, Some(15));
    }

    pub(crate) fn init_top(&mut self, s: &mut ScreenState, snap: &Snapshot) {
        self.fill_bg(3,14,0,0,30,20,Some(0));
        self.fill_bg(2,0,0,0,30,20,None);
        self.fill_bg(1,0,0,0,30,20,None);
        s.mode_select_window_id=self.add_window(WindowTemplate::new(1,1,2,20,16,0,8));
        s.selection_icon_window_id=self.add_window(WindowTemplate::new(1,21,11,8,6,1,0x148));
        s.dex_counts_window_id=self.add_window(WindowTemplate::new(1,21,2,9,9,0,0x178));
        self.redraw_top_list(s,snap);
        let id=s.dex_counts_window_id;
        self.fill_window(id,0);
        if snap.national {
            for (text,x,y) in [("Seen:",0,2),("KANTO",8,13),("NATIONAL",8,24),("Owned:",0,37),("KANTO",8,48),("NATIONAL",8,59)] {self.text(id,0,text,x,y,0);}
            for (value,y) in [(s.num_seen_kanto,13),(s.num_seen_national,24),(s.num_owned_kanto,48),(s.num_owned_national,59)] {self.number(id,0,value,52,y,true,2);}
        } else {
            self.text(id,1,"Seen:",0,9,0);self.number(id,1,s.num_seen_kanto,32,21,true,2);
            self.text(id,1,"Owned:",0,37,0);self.number(id,1,s.num_owned_kanto,32,49,true,2);
        }
        self.fill_window(0,15);self.heading("POKéDEX   TABLE OF CONTENTS",1);
        self.fill_window(1,15);self.footer(&[(Some(10),"PICK "),(Some(0),"OK")]);
        for id in [0,1,s.dex_counts_window_id] {self.put_window(id);self.copy_window(id,2);}
    }
    pub(crate) fn redraw_top_list(&mut self,s:&mut ScreenState,snap:&Snapshot) {
        let id=s.mode_select_window_id;self.fill_window(id,0);
        let rows=data::toc(snap.national);let scroll=usize::from(s.mode_select_cursor_pos);let cursor=usize::from(s.mode_select_items_above);
        for (visible,row) in rows.iter().skip(scroll).take(9).enumerate() {
            let y=2+visible as i32*14;
            if row.id==data::LIST_HEADER {self.text(id,2,row.label,0,y,2);} else {
                let unlocked=row.id>=9||row.id<0||(s.unlocked_categories&(1<<row.id))!=0;
                let colors=if unlocked {[0,1,3]}else{[0,10,11]};
                let mut x=12;
                for code in Self::native_codes(row.label) {x+=self.glyph(id,2,code,x,y,colors);}
            }
        }
        self.glyph(id,2,0xef,4,2+cursor as i32*14,[0,1,3]);self.put_window(id);self.copy_window(id,2);
        if let Some(row)=rows.get(scroll+cursor) {
            let names=["grassland","forest","waters_edge","sea","cave","mountain","rough_terrain","urban","rare","numerical","abc","type","lightest","smallest","numerical"];
            let name=if row.id==data::LIST_CANCEL {"cancel"} else {names[usize::try_from(row.id).expect("native mode cursor skips header")]};
            let name=format!("cat_{name}");self.blit_art(s.selection_icon_window_id,&name,0,0,true);self.load_palette(16,palette(&name));
            self.put_window(s.selection_icon_window_id);self.copy_window(s.selection_icon_window_id,2);
        }
    }
    pub(crate) fn load_order_palettes(&mut self) {
        for (bank,bytes) in [(1,firered_data::learn_move::menu_info::pal1()),(2,firered_data::learn_move::menu_info::pal2())] {
            let colors=bytes.chunks_exact(4).take(16).map(|c|u16::from(c[0]>>3)|(u16::from(c[1]>>3)<<5)|(u16::from(c[2]>>3)<<10)).collect();self.load_palette(bank*16,colors);
        }
    }
    pub(crate) fn init_ordered(&mut self, s: &mut ScreenState, snap: &Snapshot, characteristic: bool) {
        self.fill_bg(3,14,0,0,30,20,Some(0));self.fill_bg(1,0,0,0,32,32,None);
        s.numerical_order_window_id=self.add_window(WindowTemplate::new(1,2,2,23,16,0,8));
        self.redraw_ordered_list(s,snap);
        self.fill_window(0,15);self.heading(if characteristic {"SEARCH"}else{"POKéMON LIST"},1);
        self.fill_window(1,15);self.footer(&[(Some(10),"PICK "),(Some(0),"OK "),(Some(1),"CANCEL")]);
        self.copy_window(0,2);self.copy_window(1,2);
    }
    pub(crate) fn redraw_ordered_list(&mut self,s:&mut ScreenState,_snap:&Snapshot) {
        let (scroll,cursor)=match s.dex_order_id {
            0=>(s.kanto_order_menu_cursor_pos,s.kanto_order_menu_items_above),
            5=>(s.national_order_menu_cursor_pos,s.national_order_menu_items_above),
            _=>(s.characteristic_order_menu_cursor_pos,s.characteristic_order_menu_items_above),
        };
        let id=s.numerical_order_window_id;self.fill_window(id,0);
        for (i,item) in s.list_items.iter().skip(usize::from(scroll)).take(9).enumerate() {
            let y=2+i as i32*14;self.dex_number(id,0,item.species,12,y);
            if item.caught {
                self.menu_info(id,0,40,y);
                let types=Self::species_types(item.species);
                for (n,&t) in types.iter().take(2).enumerate() {if n==1&&types[0]==t {break;}self.menu_info(id,usize::from(t)+1,120+n as i32*32,y);}
            }
            self.text(id,2,if item.seen {Self::name(item.species)}else{"-----"},56,y,0);
        }
        self.glyph(id,2,0xef,4,2+i32::from(cursor)*14,[0,1,3]);self.put_window(id);
        // ListMenuInitInRect changes palette fields on the existing window
        // map, independently of its single indexed pixel buffer.
        let t=self.windows[usize::from(id)].as_ref().unwrap().template;
        for y in 0..16usize {for x in 0..23usize {
            let bank=if x<5 {0}else if x<7 {1}else if x<15 {0}else{2};
            let entry=&mut self.bgs[1].map[(usize::from(t.top)+y)*32+usize::from(t.left)+x];*entry=(*entry&0xfff)|(bank<<12);
        }}
        self.copy_window(id,2);
    }
    pub(crate) fn create_category_page(&mut self, s: &mut ScreenState, snap: &Snapshot) {
        self.fill_bg(3,2,0,0,30,20,Some(0));
        for bg in [1,2] {self.fill_bg(bg,0,0,0,32,20,None);}
        let species=data::visible_species(usize::from(s.category),usize::from(s.page_num),&snap.flags,snap.national);
        s.page_species=[65535;4];s.num_mons_on_page=species.len() as u8;
        s.page_species[..species.len()].copy_from_slice(&species);
        const TITLES:[&str;9]=["Grassland POKéMON","Forest POKéMON","Water's-edge POKéMON","Sea POKéMON","Cave POKéMON","Mountain POKéMON","Rough-terrain POKéMON","Urban POKéMON","Rare POKéMON"];
        self.fill_window(0,15);self.heading(TITLES[usize::from(s.category)],0);
        let pages=data::unlocked_pages(usize::from(s.category),&snap.flags,snap.national);
        let page=pages.iter().position(|&p|p==usize::from(s.page_num)).map_or(0,|i|i+1);
        self.heading(&format!("PAGE{:>2}/{:>2}",page,pages.len()),2);self.copy_window(0,2);
        self.fill_window(1,15);self.footer(&[(Some(11),"PICK+FLIP PAGE "),(Some(0),"CHECK "),(Some(1),"CANCEL")]);self.copy_window(1,2);
        let page_map=firered_data::pokedex_gen::PAGE_ICON_TILEMAP;
        for (slot,&species) in species.iter().enumerate() {
            let p=Self::category_coords(s.num_mons_on_page,slot as u8);
            for yy in 0..8usize {for xx in 0..8usize {
                let i=(yy*8+xx)*2;let tile=u16::from_le_bytes([page_map[i],page_map[i+1]]);
                self.bgs[3].map[(usize::from(p[1])+yy)*32+usize::from(p[0])+xx]=(tile&0xfff)|((slot as u16+5)<<12);
            }}
            if s.category_mon_window_ids[slot]==255 {
                let id=self.add_window(WindowTemplate::new(2,p[0],p[1],8,8,slot as u8+1,slot as u16*64+8));s.category_mon_window_ids[slot]=id;
                self.fill_window(id,0);self.mon_picture(id,species,snap,slot*16+16);self.put_window(id);self.copy_window(id,2);
            } else {self.put_window(s.category_mon_window_ids[slot]);}
            if s.category_mon_info_window_ids[slot]==255 {
                let id=self.add_window(WindowTemplate::new(1,p[2],p[3],8,5,0,slot as u16*40+0x108));s.category_mon_info_window_ids[slot]=id;
                self.blit_art(id,"mini_page",0,0,true);self.dex_number(id,0,species,12,0);self.text(id,2,Self::name(species),2,13,0);
                if snap.flags.is_caught(species) {self.blit_art(id,"caught_marker",2,3,false);}
                self.put_window(id);self.copy_window(id,2);
            } else {self.put_window(s.category_mon_info_window_ids[slot]);}
        }
    }
    pub(crate) fn draw_mon_page(&mut self, s: &mut ScreenState, snap: &Snapshot) {
        self.zoom(3,6,s);for bg in [1,2] {self.fill_bg(bg,0,0,0,30,20,None);}self.fill_bg(0,0,0,2,30,16,None);
        for (i,t) in [WindowTemplate::new(1,19,3,8,8,9,0x1a8),WindowTemplate::new(1,2,3,13,8,0,0x1e8),WindowTemplate::new(1,0,11,30,7,0,0x250)].into_iter().enumerate() {s.window_ids[i]=self.add_window(t);self.fill_window(s.window_ids[i],0);}
        let species=s.dex_species;self.mon_picture(s.window_ids[0],species,snap,144);
        let id=s.window_ids[1];self.dex_number(id,0,species,0,8);self.text(id,2,Self::name(species),28,8,0);
        let entries=firered_data::DexEntries::shared();let entry=entries.get(Self::native_name(species)).expect("original native dex entry");
        let caught=snap.flags.is_caught(species);
        let category=if caught {entry.category.split(' ').next().unwrap_or("").chars().take(11).collect::<String>()}else{"???????????".into()};
        let x=self.text(id,0,&category,0,24,0);self.text(id,0," POKéMON",x,24,0);
        self.text(id,0,"HT",0,36,0);self.text(id,0,"WT",0,48,0);
        self.text_min(id,&if caught {entry.feet_inches()}else{" ??’??”".into()},30,36,5);
        let x=self.text_min(id,&if caught {entry.pounds()}else{"????.?".into()},30,48,5);let x=self.text(id,0," ",x,48,0);self.text(id,0,"lbs.",x,48,0);
        if caught {
            if let Some(fp)=firered_data::Footprints::shared().get(Self::native_name(species)) {for y in 0..16 {for x in 0..16 {self.put_window_pixel(id,88+x,40+y,if fp[y as usize*2+x as usize/8]&(0x80>>(x&7))!=0 {1}else{0});}}}
            let text=&entry.desc;let x=((240-Self::text_width(2,text))/2).max(0);self.text(s.window_ids[2],2,text,x,8,4);
        }
        for id in s.window_ids[..3].iter().copied() {self.put_window(id);self.copy_window(id,2);}
        self.fill_window(1,15);self.keypad(1,4,8,2);self.text(1,0,"CRY",8+i32::from(firered_data::font::KEYPAD_ICON_SIZES[4].1),2,4);self.footer(&[(Some(0),"NEXT DATA "),(Some(1),"CANCEL")]);self.put_window(1);self.copy_window(1,2);
    }
    pub(crate) fn draw_area_page(&mut self, s: &mut ScreenState, snap: &Snapshot) {
        self.rectangle(3,0,2,28,14,4,5,6,1);self.fill_bg(0,0,0,2,30,16,None);self.rectangle(0,1,9,10,6,29,30,31,0);
        for bg in [1,2] {self.fill_bg(bg,0,0,0,30,20,None);}
        s.unlocked_sevii_areas=snap.areas.unlocked_sevii;let voff=(firered_data::pokedex_area::kanto_vertical_offset(&snap.areas)/8) as u8;
        let maps=[("kanto",17,4,12,9,0x208),("one_island",13,4,4,3,0x274),("two_island",13,7,4,3,0x280),("three_island",13,10,4,3,0x28c),("four_island",13,13,4,4,0x298),("five_island",17,13,4,4,0x2a8),("six_island",21,13,4,4,0x2b8),("seven_island",25,13,4,4,0x2c8)];
        for (i,(key,x,y,w,h,base)) in maps.into_iter().enumerate() {if i==0||(s.unlocked_sevii_areas>>(i-1))&1!=0 {
            let id=self.add_window(WindowTemplate::new(2,x,y+voff,w,h,0,base));s.window_ids[i]=id;self.blit_art(id,&format!("map_{key}"),0,0,true);self.put_window(id);if i!=0 {self.copy_window(id,2);}
        }}
        for (i,t) in [WindowTemplate::new(2,5,2,8,3,0,0x1b8),WindowTemplate::new(2,2,7,10,2,0,0x1d0),WindowTemplate::new(2,18,2+voff,10,2,0,0x1e4),WindowTemplate::new(2,1,2,4,4,10,0x1a8),WindowTemplate::new(2,5,5,8,2,11,0x1f8)].into_iter().enumerate() {s.window_ids[i+8]=self.add_window(t);self.fill_window(s.window_ids[i+8],0);}
        let species=s.dex_species;self.mon_icon(s.window_ids[11],species,snap.personality(species),160);
        let id=s.window_ids[8];self.dex_number(id,0,species,0,0);self.text(id,2,Self::name(species),3,12,0);
        for (id,label) in [(s.window_ids[9],"SIZE"),(s.window_ids[10],"AREA")] {self.text(id,0,label,(80-Self::text_width(0,label))/2,4,0);}
        self.load_palette(176,words(firered_data::learn_move::menu_info::pal2().chunks_exact(4).take(16).flat_map(|c|(u16::from(c[0]>>3)|(u16::from(c[1]>>3)<<5)|(u16::from(c[2]>>3)<<10)).to_le_bytes()).collect::<Vec<_>>().as_slice()));
        if snap.flags.is_caught(species) {let ts=Self::species_types(species);for(i,&t)in ts.iter().enumerate().take(2) {if i==1&&ts[0]==t {break;}self.menu_info(s.window_ids[12],usize::from(t)+1,i as i32*32,1);}}
        for id in s.window_ids[8..13].iter().copied() {self.put_window(id);self.copy_window(id,2);}
        self.load_palette(288,palette("silhouette"));
        self.create_area_objects(s,snap);
        if self.area_markers.is_empty() {let id=s.window_ids[0];self.blit_art(id,"wide_ellipse",4,28,false);self.text(id,0,"AREA UNKNOWN",(96-Self::text_width(0,"AREA UNKNOWN"))/2,29,0);}
        self.copy_window(s.window_ids[0],2);
        self.fill_window(1,15);self.keypad(1,4,8,2);self.text(1,0,"CRY",8+i32::from(firered_data::font::KEYPAD_ICON_SIZES[4].1),2,4);self.footer(&[(Some(0),"CANCEL "),(Some(1),"PREVIOUS DATA")]);self.put_window(1);self.copy_window(1,2);
    }
    pub(crate) fn remove_category_windows(&mut self, s: &mut ScreenState) {
        for id in &mut s.category_mon_window_ids { self.remove_window(id); }
        for id in &mut s.category_mon_info_window_ids { self.remove_window(id); }
    }
    pub(crate) fn remove_dex_windows(&mut self, s: &mut ScreenState) {
        for id in &mut s.window_ids[..3] { self.remove_window(id); }
    }
    pub(crate) fn destroy_area_resources(&mut self, s: &mut ScreenState) {
        for id in &mut s.window_ids[..13] {self.remove_window(id);}
        for i in [14,15] {if s.window_ids[i]!=255 {self.objects[usize::from(s.window_ids[i])]=None;s.window_ids[i]=255;}}
        self.area_markers.clear();self.area_visible=false;self.objwin=false;
        self.hide_bg(1);self.bgs[1].char_base=2;self.fill_bg(1,0,0,0,30,20,None);self.copy_bg(1);self.show_bg(1);
    }
    pub(crate) fn zoom(&mut self, bg: u8, scale: u8, s: &ScreenState) {
        let position=Self::category_coords(s.num_mons_on_page.max(1),s.category_cursor_pos_in_page);
        let width=(6+i32::from(scale)*4).min(28);let height=(3+i32::from(scale)*2).min(14);
        let mut left=i32::from(position[2])-i32::from(scale)*2;let mut top=i32::from(position[3])-i32::from(scale);
        if left+width+2>=30 {left-=left+width+2-30;}else if left<0 {left=0;}
        if top+height+2>=18 {top-=top+height+2-18;}else if top<2 {top=2;}
        let div=top+1+height/2+1;
        let mut fill=|tile:u16,x:i32,y:i32,w:i32,h:i32| {if w>0&&h>0 {self.fill_bg(bg,tile,x as usize,y as usize,w as usize,h as usize,Some(0));}};
        fill(4,left,top,1,1);fill(5,left+1,top,width,1);fill(0x404,left+1+width,top,1,1);
        fill(10,left,top+1+height,1,1);fill(11,left+1,top+1+height,width,1);fill(0x40a,left+1+width,top+1+height,1,1);
        for (x,flip) in [(left,0),(left+1+width,0x400)] {fill(6|flip,x,top+1,1,div-top-1);fill(7|flip,x,div,1,1);fill(9|flip,x,div+1,1,top+height-div);}
        fill(1,left+1,top+1,width,div-top-1);fill(8,left+1,div,width,1);fill(2,left+1,div+1,width,top+height-div);
    }
    pub(crate) fn capture_page_turn(&mut self) {
        self.turn_maps = Some([self.bgs[3].map, self.bgs[2].map, self.bgs[1].map]);
    }
    pub(crate) fn turn_page(&mut self, row: u8) {
        let saved = self.turn_maps.as_ref().expect("original page-turn buffer allocated");
        let columns = firered_data::pokedex_gen::PAGE_TURN_COLUMNS[usize::from(row)];
        for (i, bg) in [3usize, 2, 1].into_iter().enumerate() {
            for (x, &source) in columns.iter().enumerate() {
                for y in 0..20 {
                    self.bgs[bg].map[y * 32 + x] = if source == 30 {
                        if bg == 3 { 12 } else { 0 }
                    } else { saved[i][y * 32 + usize::from(source)] };
                }
            }
        }
        for bg in 1..=3 { self.copy_bg(bg); }
    }
    pub(crate) fn free_page_turn(&mut self) {
        self.turn_maps = None;
    }
    pub(crate) fn category_palette_cursor(&mut self, slot: u8, timer: u8) {
        let colors = palette("category_cursor");
        let pulse = usize::from((timer & 15) >> 2) * 2 + 2;
        for i in 0..4u8 {
            let first = if i == slot { pulse } else { 0 };
            self.load_palette(usize::from(i + 5) * 16 + 2, vec![colors[first]]);
            self.load_palette(usize::from(i + 5) * 16 + 8, vec![colors[first + 1]]);
        }
        self.load_palette(0x141, vec![colors[if slot == 255 { 0 } else { pulse }]]);
    }

    pub(crate) fn load_palette(&mut self, offset: usize, colors: Vec<u16>) {
        assert!(offset + colors.len() <= 512);
        self.palette_writes.push(PaletteWrite { offset, colors });
    }
    pub(crate) fn take_palette_writes(&mut self) -> Vec<PaletteWrite> {
        std::mem::take(&mut self.palette_writes)
    }
    pub(crate) fn show_bg(&mut self, bg: u8) { self.bgs[usize::from(bg)].visible = true; }
    pub(crate) fn hide_bg(&mut self, bg: u8) { self.bgs[usize::from(bg)].visible = false; }
    pub(crate) fn fill_bg(&mut self, bg: u8, tile: u16, x: usize, y: usize, width: usize, height: usize, pal: Option<u8>) {
        let value = pal.map(|p| (tile & 0xfff) | (u16::from(p) << 12)).unwrap_or(tile);
        for yy in y..(y + height).min(32) {
            for xx in x..(x + width).min(32) { self.bgs[usize::from(bg)].map[yy * 32 + xx] = value; }
        }
    }
    pub(crate) fn copy_bg(&mut self, bg: u8) {
        let b = &self.bgs[usize::from(bg)];
        self.pending_vram.push((b.map_base * 0x800, b.map.iter().flat_map(|c| c.to_le_bytes()).collect()));
    }
    pub(crate) fn add_window(&mut self, template: WindowTemplate) -> u8 {
        let id = self.windows.iter().position(Option::is_none).expect("native dex window capacity");
        self.windows[id] = Some(Window { template, pixels: vec![0; usize::from(template.width) * usize::from(template.height) * 64] });
        id as u8
    }
    pub(crate) fn remove_window(&mut self, id: &mut u8) {
        if *id != 255 { self.windows[usize::from(*id)] = None; *id = 255; }
    }
    pub(crate) fn fill_window(&mut self, id: u8, index: u8) {
        self.windows[usize::from(id)].as_mut().expect("allocated dex window").pixels.fill(index & 15);
    }
    pub(crate) fn put_window(&mut self, id: u8) {
        let w = self.windows[usize::from(id)].as_ref().expect("allocated dex window");
        let t = w.template;
        for y in 0..usize::from(t.height) {
            for x in 0..usize::from(t.width) {
                let tile = t.base + (y * usize::from(t.width) + x) as u16;
                self.bgs[usize::from(t.bg)].map[(usize::from(t.top) + y) * 32 + usize::from(t.left) + x] = tile | (u16::from(t.palette) << 12);
            }
        }
    }
    pub(crate) fn copy_window(&mut self, id: u8, mode: u8) {
        let w = self.windows[usize::from(id)].as_ref().expect("allocated dex window");
        let t = w.template;
        if mode & 2 != 0 {
            let width = usize::from(t.width) * 8;
            let mut bytes = Vec::with_capacity(w.pixels.len() / 2);
            for ty in 0..usize::from(t.height) {
                for tx in 0..usize::from(t.width) {
                    for y in 0..8 {
                        for x in (0..8).step_by(2) {
                            let p = (ty * 8 + y) * width + tx * 8 + x;
                            bytes.push(w.pixels[p] | (w.pixels[p + 1] << 4));
                        }
                    }
                }
            }
            self.pending_vram.push((self.bgs[usize::from(t.bg)].char_base * 0x4000 + usize::from(t.base) * 32, bytes));
        }
        if mode & 1 != 0 { self.copy_bg(t.bg); }
    }
    fn put_window_pixel(&mut self, id: u8, x: i32, y: i32, value: u8) {
        let w = self.windows[usize::from(id)].as_mut().expect("allocated dex window");
        let width = usize::from(w.template.width) * 8;
        let height = usize::from(w.template.height) * 8;
        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
            w.pixels[y as usize * width + x as usize] = value & 15;
        }
    }
    fn blit_art(&mut self, id: u8, name: &str, x: i32, y: i32, copy_zero: bool) {
        let (bytes, width, height) = art(name);
        for yy in 0..height {
            for xx in 0..width {
                let q = native_pixel(bytes, width, xx, yy);
                if q != 0 || copy_zero { self.put_window_pixel(id, x + xx as i32, y + yy as i32, q); }
            }
        }
    }
    fn glyph_width(font: u8, code: u16) -> usize {
        if font == 0 { SmallFont::width(code) } else { LatinFont::width(code) }
    }
    fn native_codes(value:&str)->Vec<u16> {
        // The source footer spells this {PLUS}=F9 04, not ASCII '+'=2E.
        // These strings are original screen labels, never player text.
        LatinFont::expand_codes(value).into_iter().map(|code|if code==0x2e {0x104}else{code}).collect()
    }
    fn text_width(font: u8, value: &str) -> i32 {
        value.split('\n').map(|line| Self::native_codes(line).iter().map(|&c| Self::glyph_width(font,c) as i32).sum()).max().unwrap_or(0)
    }
    fn glyph(&mut self, id: u8, font: u8, code: u16, x: i32, y: i32, colors: [u8; 3]) -> i32 {
        let width = Self::glyph_width(font, code);
        // Original text_printer.c GLYPH_COPY skips index0; in particular a
        // transparent text background must preserve the mini-page bitmap.
        for gy in 0..16 {
            for gx in 0..width {
                let shade = if font == 0 { SmallFont::shade(code,gx,gy) } else { LatinFont::shade(code,gx,gy) };
                let q = match shade { 1 => colors[1], 2 => colors[2], _ => colors[0] };
                if q != 0 { self.put_window_pixel(id,x+gx as i32,y+gy as i32,q); }
            }
        }
        width as i32
    }
    fn text(&mut self, id: u8, font: u8, value: &str, x: i32, y: i32, color: u8) -> i32 {
        let colors = match color { 0 => [0,1,3], 1 => [0,5,1], 2 => [0,15,14], 3 => [0,11,1], 4 => [0,1,2], _ => unreachable!() };
        let mut pen=x; let mut row=y;
        for (i,line) in value.split('\n').enumerate() {
            if i != 0 { pen=x;row += if font==0 {13}else{14}; }
            for code in Self::native_codes(line) { pen += self.glyph(id,font,code,pen,row,colors); }
        }
        pen
    }
    fn keypad(&mut self,id:u8,key:usize,x:i32,y:i32)->i32 {
        let (_,width,height)=firered_data::font::KEYPAD_ICON_SIZES[key];
        for yy in 0..usize::from(height) {
            for xx in 0..usize::from(width) {
                let q=firered_data::font::keypad_icon_pixel(key,xx,yy).unwrap_or(0);
                if q!=0 {self.put_window_pixel(id,x+xx as i32,y+yy as i32,q);}
            }
        }
        i32::from(width)
    }
    fn heading(&mut self,value:&str,align:u8) {
        let width=Self::text_width(2,value);
        let x=match align {0=>8,1=>(240-width)/2,2=>232-width,_=>unreachable!()};
        self.text(0,2,value,x,2,4);
    }
    fn footer(&mut self,parts:&[(Option<usize>,&str)]) {
        let width:i32=parts.iter().map(|(key,text)|key.map_or(0,|k|i32::from(firered_data::font::KEYPAD_ICON_SIZES[k].1))+Self::text_width(0,text)).sum();
        let mut x=236-width;
        for &(key,text) in parts {
            if let Some(key)=key {x+=self.keypad(1,key,x,2);}
            x=self.text(1,0,text,x,2,4);
        }
    }
    fn number(&mut self,id:u8,font:u8,number:u16,x:i32,y:i32,right:bool,color:u8) {
        let mut text=format!("{:03}",number);
        if right {
            let mut s=text.into_bytes();for value in &mut s {if *value==b'0' {*value=b' ';}else{break;}}text=String::from_utf8(s).unwrap();
        }
        self.text(id,font,&text,x,y,color);
    }
    fn dex_number(&mut self,id:u8,font:u8,species:u16,x:i32,y:i32) {
        self.glyph(id,font,firered_data::NO_GLYPH,x,y,[0,1,3]);
        let n=firered_data::pokedex::species_numbers::native_to_national(species).unwrap_or(0);
        self.number(id,font,n,x+9,y,false,0);
    }
    fn native_name(species:u16)->&'static str {
        firered_data::pokedex::species_numbers::native_species_name(species).unwrap_or("NONE")
    }
    fn name(species:u16)->&'static str {
        // gSpeciesNames is displayed text, not the SPECIES_* identifier.
        // Keep this local to the original screen; registration and shared
        // legacy UI helpers retain their existing ownership/contracts.
        match Self::native_name(species) {
            "FARFETCHD"=>"FARFETCH'D",
            "MR_MIME"=>"MR. MIME",
            "HO_OH"=>"HO-OH",
            "NIDORAN_F"=>"NIDORAN♀",
            "NIDORAN_M"=>"NIDORAN♂",
            other=>other,
        }
    }
    fn category_coords(count:u8,slot:u8)->[u8;4] {
        const P:[[[u8;4];4];4]=[
            [[11,3,11,11],[0;4],[0;4],[0;4]],
            [[3,3,11,3],[18,9,10,11],[0;4],[0;4]],
            [[1,2,9,2],[11,9,3,11],[21,3,21,11],[0;4]],
            [[0,2,6,3],[7,10,0,12],[15,10,22,11],[22,2,15,4]],
        ];P[usize::from(count.saturating_sub(1).min(3))][usize::from(slot.min(3))]
    }
    fn species_types(species:u16)->Vec<u8> {
        let dex=firered_data::Pokedex::shared();dex.species(Self::native_name(species)).map(|s|s.types.iter().filter_map(|t|dex.type_id(t)).collect()).unwrap_or_default()
    }
    fn menu_info(&mut self,id:u8,element:usize,x:i32,y:i32) {
        let offset=if element==0 {0}else{firered_data::learn_move::menu_info::type_tile_offset(element-1).expect("native type icon")};
        let bytes=&MENU_INFO[offset*32..];let width=if element==0 {12}else{32};
        for yy in 0..12 {for xx in 0..width {let q=native_pixel(bytes,128,xx,yy);if q!=0 {self.put_window_pixel(id,x+xx as i32,y+yy as i32,q);}}}
    }
    fn unown_letter(pid:u32)->usize {(((pid&0x3000000)>>18)|((pid&0x30000)>>12)|((pid&0x300)>>6)|(pid&3)) as usize%28}
    fn mon_pixels(species:u16,pid:u32)->(Vec<u8>,Vec<u16>) {
        let mut name=Self::native_name(species).to_ascii_lowercase();
        let palette_name=if name=="unown" {"unown".to_owned()}else if name=="castform" {"castform/normal".to_owned()}else{name.clone()};
        if name=="unown" {let letter=Self::unown_letter(pid);name=format!("unown/{}",if letter<26 {((b'a'+letter as u8)as char).to_string()}else if letter==26 {"exclamation_mark".into()}else{"question_mark".into()});}
        if name=="castform" {name="castform/normal".into();}
        let c=&picture_catalog()[&name];let bytes=&FRONTS[c.offset..c.offset+c.bytes];
        let mut out=(0..64*64).map(|i|native_pixel(bytes,64,i%64,i/64)).collect::<Vec<_>>();
        if Self::native_name(species)=="SPINDA" {
            let spots=include_bytes!("../../../assets/spinda_spots.bin");let mut p=pid;
            for (spot,(bx,by)) in [(16,7),(40,8),(22,25),(34,26)].into_iter().enumerate() {
                let ox=bx+(p&15)as i32-8;let oy=by+((p>>4)&15)as i32-8;
                for y in 0..16 {let r=spot*32+y*2;let mask=u16::from_le_bytes([spots[r],spots[r+1]]);for x in 0..16 {let (xx,yy)=(ox+x,oy+y as i32);if mask&(1<<x)!=0&&(0..64).contains(&xx)&&(0..64).contains(&yy) {let q=&mut out[yy as usize*64+xx as usize];if (1..=3).contains(q) {*q+=4;}}}}
                p>>=8;
            }
        }
        // DexScreen uses OTID SHINY_ODDS (8), not a forced nonshiny path.
        let shiny=(8^(pid as u16)^(pid>>16)as u16)<8;let pc=&mon_palette_catalog(shiny)[&palette_name];let pals=if shiny {SHINY_PALS}else{MON_PALS};
        (out,words(&pals[pc.offset..pc.offset+pc.bytes]))
    }
    fn mon_picture(&mut self,id:u8,species:u16,snap:&Snapshot,offset:usize) {
        let (pixels,pal)=Self::mon_pixels(species,snap.personality(species));self.load_palette(offset,pal);
        for (i,&q) in pixels.iter().enumerate() {self.put_window_pixel(id,(i%64)as i32,(i/64)as i32,q);}
    }
    fn mon_icon(&mut self,id:u8,species:u16,pid:u32,palette_offset:usize) {
        let mut native=usize::from(species);if Self::native_name(species)=="UNOWN" {let letter=Self::unown_letter(pid);if letter!=0 {native=412+letter;}}
        let offset=u32::from_le_bytes(ICON_OFFSETS[native*4..native*4+4].try_into().unwrap())as usize+if Self::native_name(species)=="DEOXYS" {0x400}else{0};
        let pal=usize::from(ICON_PALS[usize::from(species)]);self.load_palette(palette_offset,words(ICON_PALETTES[pal]));
        for y in 0..32 {for x in 0..32 {self.put_window_pixel(id,x as i32,y as i32,native_pixel(&ICONS[offset..],32,x,y));}}
    }
    fn text_min(&mut self,id:u8,value:&str,x:i32,y:i32,min:i32)->i32 {
        let mut x=x;for code in LatinFont::expand_codes(value) {let width=self.glyph(id,0,code,x,y,[0,1,3]);x+=width.max(min);}x
    }
    fn rectangle(&mut self,bg:u8,left:usize,top:usize,width:usize,height:usize,corner:u16,edge:u16,side:u16,body:u16) {
        for (x,y,flip) in [(left,top,0),(left+width+1,top,0x400),(left,top+height+1,0x800),(left+width+1,top+height+1,0xc00)] {self.fill_bg(bg,corner|flip,x,y,1,1,Some(0));}
        self.fill_bg(bg,edge,left+1,top,width,1,Some(0));self.fill_bg(bg,edge|0x800,left+1,top+height+1,width,1,Some(0));
        self.fill_bg(bg,side,left,top+1,1,height,Some(0));self.fill_bg(bg,side|0x400,left+width+1,top+1,1,height,Some(0));self.fill_bg(bg,body,left+1,top+1,width,height,Some(0));
    }
    fn add_object(&mut self,object:Object)->u8 {let id=self.objects.iter().position(Option::is_none).expect("native sprite capacity");self.objects[id]=Some(object);id as u8}
    fn create_area_objects(&mut self,s:&mut ScreenState,snap:&Snapshot) {
        if snap.flags.is_caught(s.dex_species) {
            let entries=firered_data::DexEntries::shared();let e=entries.get(Self::native_name(s.dex_species)).unwrap();
            let mon=Self::mon_pixels(s.dex_species,snap.personality(s.dex_species)).0;
            let trainer:&[u8]=if snap.female {include_bytes!("../../../assets/trainer_card_original/leaf.4bpp")}else{include_bytes!("../../../assets/trainer_card_original/red.4bpp")};
            let trainer=(0..4096).map(|i|native_pixel(trainer,64,i%64,i/64)).collect();
            for (i,pixels,x,offset,scale) in [(14,mon,40,e.pokemon_offset,e.pokemon_scale),(15,trainer,80,e.trainer_offset,e.trainer_scale)] {
                s.window_ids[i]=self.add_object(Object{pixels,width:64,height:64,left:x-32,top:72+i32::from(offset),scale,priority:1,bank:2,visible:true,arrow:None});
            }
        } else {s.window_ids[14]=255;s.window_ids[15]=255;}
        self.area_markers=firered_data::pokedex_area::markers_for(s.dex_species,&snap.areas);self.area_voff=firered_data::pokedex_area::kanto_vertical_offset(&snap.areas);self.area_visible=false;self.objwin=true;
        self.load_palette(304,palette("marker"));self.hide_bg(1);self.bgs[1].char_base=0;self.fill_bg(1,15,0,0,30,20,None);self.copy_bg(1);self.show_bg(1);
    }
    pub(crate) fn create_arrows(&mut self,id:u8,kind:u8,current:u16,max:u16) {
        let positions=if kind==3 {[(0,16,80),(1,224,80)]}else{[(2,200,19),(3,200,141)]};
        let mut ids=[0;2];let bytes=art("red_arrow_other").0;
        for (i,(dir,x,y)) in positions.into_iter().enumerate() {let pixels=(0..256).map(|p|{let xx=p%16;let yy=p/16;let sx=if dir==1 {15-xx}else{xx};let sy=if dir==3 {15-yy}else{yy};native_pixel(&bytes[if dir>=2 {128}else{0}..],16,sx,sy)}).collect();
            ids[i]=self.add_object(Object{pixels,width:16,height:16,left:x-8,top:y-8,scale:256,priority:0,bank:1,visible:false,arrow:Some((dir,0,false))});
        }
        self.load_palette(272,palette("red_arrow"));self.arrows.insert(id,ArrowPair{ids,current,min:0,max});
    }
    pub(crate) fn set_arrow_min(&mut self,id:u8,min:u16) {if let Some(pair)=self.arrows.get_mut(&id) {pair.min=min;}}
    pub(crate) fn update_arrows(&mut self,id:u8,current:u16) {if let Some(pair)=self.arrows.get_mut(&id) {pair.current=current;}}
    pub(crate) fn destroy_arrows(&mut self,id:u8) {if let Some(pair)=self.arrows.remove(&id) {for id in pair.ids {self.objects[usize::from(id)]=None;}}}
    pub(crate) fn create_cursor(&mut self,id:u8) {
        let bytes=art("selector_outline").0;let mut pixels=vec![0;64*40];
        let mut tile=|n:usize,x:usize,y:usize| {for yy in 0..8 {for xx in 0..8 {pixels[(y+yy)*64+x+xx]=native_pixel(&bytes[n*32..],8,xx,yy);}}};
        for (n,x,y) in [(0,0,0),(1,56,0),(6,0,32),(7,56,32)] {tile(n,x,y);}
        for x in (8..56).step_by(8) {tile(2,x,0);tile(5,x,32);}for y in (8..32).step_by(8) {tile(3,0,y);tile(4,56,y);}
        let sprite=self.add_object(Object{pixels,width:64,height:40,left:0,top:160,scale:256,priority:0,bank:4,visible:true,arrow:None});self.cursors.insert(id,sprite);self.load_palette(320,palette("red_arrow"));
    }
    pub(crate) fn update_cursor(&mut self,id:u8,left:i16,top:i16) {if let Some(&sprite)=self.cursors.get(&id) {let o=self.objects[usize::from(sprite)].as_mut().unwrap();o.left=i32::from(left);o.top=i32::from(top);}}
    pub(crate) fn destroy_cursor(&mut self,id:u8) {if let Some(sprite)=self.cursors.remove(&id) {self.objects[usize::from(sprite)]=None;}}
    pub(crate) fn run_aux_tasks(&mut self) {
        for pair in self.arrows.values() {for (i,id) in pair.ids.iter().copied().enumerate() {if let Some(o)=self.objects[usize::from(id)].as_mut() {o.visible=pair.current!=if i==0 {pair.min}else{pair.max};}}}
        if self.objwin {self.area_visible=true;}
    }
    pub(crate) fn animate_sprites(&mut self) {
        for o in self.objects.iter_mut().flatten() {if let Some((dir,pos,initialized))=o.arrow {
            if !initialized {o.arrow=Some((dir,pos,true));} else {let delta=i32::from(firered_data::trig::sine_table()[usize::from(pos)])*2/256;let oldpos=pos.wrapping_sub(if dir==1||dir==3 {248}else{8});let old=i32::from(firered_data::trig::sine_table()[usize::from(oldpos)])*2/256;
                if dir<2 {o.left+=delta-old;}else{o.top+=delta-old;}o.arrow=Some((dir,pos.wrapping_add(if dir==1||dir==3 {248}else{8}),true));
            }
        }}
    }
    pub(crate) fn build_oam(&mut self) {self.pending_oam=Some(self.objects.clone());self.pending_area=Some((self.area_markers.clone(),self.area_visible,self.area_voff));}
    pub(crate) fn dma_busy(&self) -> bool { !self.pending_vram.is_empty() }
    pub(crate) fn vblank(&mut self) {
        for (offset, bytes) in self.pending_vram.drain(..) {
            assert!(offset + bytes.len() <= self.vram.len());
            self.vram[offset..offset + bytes.len()].copy_from_slice(&bytes);
        }
        if let Some(oam)=self.pending_oam.take() {self.oam=oam;}
        if let Some(area)=self.pending_area.take() {self.shown_area=area;}
    }
    fn bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<usize> {
        let b=&self.bgs[bg];if !b.visible {return None;}
        let xx=((x as i32+b.x)&255)as usize;let yy=((y as i32+b.y)&255)as usize;
        let m=b.map_base*0x800+((yy>>3)*32+(xx>>3))*2;let e=u16::from_le_bytes([self.vram[m],self.vram[m+1]]);
        let sx=if e&0x400!=0 {7-(xx&7)}else{xx&7};let sy=if e&0x800!=0 {7-(yy&7)}else{yy&7};
        let address=b.char_base*0x4000+usize::from(e&1023)*32+sy*4+(sx>>1);let q=(self.vram[address]>>((sx&1)*4))&15;
        (q!=0).then_some(usize::from(e>>12)*16+usize::from(q))
    }
    fn object_pixel(o:&Object,x:usize,y:usize)->Option<usize> {
        if !o.visible {return None;}let (dx,dy)=(x as i32-o.left,y as i32-o.top);
        if dx<0||dy<0||dx>=o.width as i32||dy>=o.height as i32 {return None;}
        // Normal affine OAM keeps its64x64 destination bounds. Matrix values
        // are inverse Q8.8 texture steps, with hardware arithmetic shifts.
        let sx=(((dx-o.width as i32/2)*i32::from(o.scale))>>8)+o.width as i32/2;
        let sy=(((dy-o.height as i32/2)*i32::from(o.scale))>>8)+o.height as i32/2;
        if sx<0||sy<0||sx>=o.width as i32||sy>=o.height as i32 {return None;}
        let q=o.pixels[sy as usize*o.width+sx as usize];(q!=0).then_some(256+usize::from(o.bank)*16+usize::from(q))
    }
    fn fill_area_mask(&self, mask: &mut [bool]) -> bool {
        if !self.objwin || !self.shown_area.1 {
            return false;
        }
        mask.fill(false);
        const SHAPES:[&str;7]=["CIRCULAR","SMALL_H","SMALL_V","MED_H","MED_V","LARGE_H","LARGE_V"];
        const MARKER_NAMES:[&str;7]=["marker_0","marker_1","marker_2","marker_3","marker_4","marker_5","marker_6"];
        for m in &self.shown_area.0 {
            let n=SHAPES.iter().position(|s|m.shape.ends_with(s)).expect("source area marker shape");
            let (bytes,w,h)=art(MARKER_NAMES[n]);
            for y in 0..h {for x in 0..w {let dx=104+m.x+x as i32;let dy=32+self.shown_area.2+m.y+y as i32;
                if (0..240).contains(&dx)&&(0..160).contains(&dy)&&native_pixel(bytes,w,x,y)!=0 {mask[dy as usize*240+dx as usize]=true;}
            }}
        }
        true
    }
    /// Source priority/window composition. CPU writes are never implicitly
    /// copied here; the owner invokes VBlank separately.
    pub(crate) fn draw(&self, fb: &mut FrameBuffer, visible_palette: &[u16; 512]) {
        let palette=visible_palette.map(rgb);
        if fb.width!=240 || fb.height!=160 {fb.clear(palette[0]);}
        struct DexDrawScratch {
            mask: Vec<bool>,
            objs: Vec<u16>,
        }
        thread_local! {
            static DEX_SCRATCH: std::cell::RefCell<DexDrawScratch> =
                const { std::cell::RefCell::new(DexDrawScratch { mask: Vec::new(), objs: Vec::new() }) };
        }
        DEX_SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let DexDrawScratch { mask, objs } = &mut *scratch;
            let has_mask = if self.objwin && self.shown_area.1 {
                if mask.len() != 240 * 160 {
                    mask.resize(240 * 160, false);
                }
                self.fill_area_mask(mask)
            } else {
                false
            };
            if objs.len() != 240 * 160 {
                objs.resize(240 * 160, u16::MAX);
            } else {
                objs.fill(u16::MAX);
            }
            // Pre-rasterize visible OAM sprites by bounding box in committed OAM
            // order; the first opaque sprite at each pixel wins.
            for o in self.oam.iter().flatten().filter(|o| o.visible) {
                let x0 = o.left.max(0) as usize;
                let x1 = (o.left + o.width as i32).clamp(0, 240) as usize;
                let y0 = o.top.max(0) as usize;
                let y1 = (o.top + o.height as i32).clamp(0, 160) as usize;
                let prio2 = u16::from(o.priority * 2) << 10;
                for y in y0..y1 {
                    let row = y * 240;
                    for x in x0..x1 {
                        let idx = row + x;
                        if objs[idx] == u16::MAX {
                            if let Some(p) = Self::object_pixel(o, x, y) {
                                objs[idx] = prio2 | (p as u16);
                            }
                        }
                    }
                }
            }
            for y in 0..fb.height.min(160) as usize {
                let start = y * fb.width as usize * 4;
                let width = fb.width.min(240) as usize;
                let row = y * 240;
                for (x, pixel) in fb.data[start..start + width * 4].chunks_exact_mut(4).enumerate() {
                    let idx = row + x;
                    let inside = has_mask && mask[idx];
                    let mut layers = [(9u8, 0usize, 5u8); 2];
                    let mut count = 0;
                    for bg in 0..4 {
                        if bg == 1 && self.objwin && !inside {
                            continue;
                        }
                        if let Some(p) = self.bg_pixel(bg, x, y) {
                            layers[count] = (bg as u8 * 2 + 1, p, bg as u8);
                            count += 1;
                            if count == 2 {
                                break;
                            }
                        }
                    }
                    if !(self.objwin && inside) {
                        let packed = objs[idx];
                        if packed != u16::MAX {
                            let object = ((packed >> 10) as u8, usize::from(packed & 0x3FF), 4);
                            if object.0 < layers[0].0 {
                                layers[1] = layers[0];
                                layers[0] = object;
                            } else if object.0 < layers[1].0 {
                                layers[1] = object;
                            }
                        }
                    }
                    let (_, p, bg) = layers[0];
                    let mut color = palette[p];
                    if self.objwin && inside && bg == 1 && layers[1].2 != 4 {
                        let next = palette[layers[1].1];
                        let blend = |a: u8, b: u8| (((u16::from(a) * 12 + u16::from(b) * 8) >> 4).min(255)) as u8;
                        color = Rgba::rgb(blend(color.r, next.r), blend(color.g, next.g), blend(color.b, next.b));
                    }
                    pixel.copy_from_slice(&[color.r, color.g, color.b, color.a]);
                }
            }
        });
    }
}
