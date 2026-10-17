//! The Seagallop crossing's art (M576): `graphics/seagallop/*` as the ROM
//! loads it (`src/seagallop.c:42-48`).
//!
//! The scene paints BG3 with `water.bin` under the 32x32-tile `wb_tilemap` /
//! `eb_tilemap` (west- / eastbound, scrolled by `ChangeBgX(3, 0x600, …)`) and
//! rides a 64x64 ferry sprite with a 32x32 wake sheet, both through
//! `ferry_and_wake.pal`. `scripts/extract_seagallop.py` copies them out of the
//! reference checkout.

use std::sync::OnceLock;

const WATER: &[u8] = include_bytes!("../../../assets/seagallop/water.bin");
const WATER_PAL: &[u8] = include_bytes!("../../../assets/seagallop/water_pal.bin");
const WB_MAP: &[u8] = include_bytes!("../../../assets/seagallop/wb_tilemap.bin");
const EB_MAP: &[u8] = include_bytes!("../../../assets/seagallop/eb_tilemap.bin");
const FERRY: &[u8] = include_bytes!("../../../assets/seagallop/ferry.bin");
const WAKE: &[u8] = include_bytes!("../../../assets/seagallop/wake.bin");
const FERRY_PAL: &[u8] = include_bytes!("../../../assets/seagallop/ferry_pal.bin");
const DESTINATIONS: &str = include_str!("../../../assets/seagallop/destinations.json");

fn authored_sheet(slot:&str)->Option<&'static [u8]>{
    static ART:OnceLock<std::collections::HashMap<&'static str,Vec<u8>>>=OnceLock::new();
    ART.get_or_init(||{
        let mut result=std::collections::HashMap::new();
        for (slot,w,h,n) in [("ferry_boat",64,40,1),("ferry_wake",32,32,4)]{
            if let Some((packed,_))=crate::studio_ui_art::indexed(slot){
                let pixels:Vec<u8>=packed.iter().flat_map(|b|[b>>4,b&15]).collect();let mut tiles=Vec::with_capacity(w*h*n);
                for f in 0..n{for ty in 0..h/8{for tx in 0..w/8{for y in 0..8{for x in 0..8{tiles.push(pixels[f*w*h+(ty*8+y)*w+tx*8+x]);}}}}}
                result.insert(slot,tiles);
            }
        }result
    }).get(slot).map(Vec::as_slice)
}

/// `SEAGALLOP_*` (`include/constants/seagallop.h:4-16`): the destination ids
/// the harbor scripts hand around in `VAR_0x8004` (where the menu starts) and
/// `VAR_0x8006` (where the ship goes).
pub mod dest {
    pub const VERMILION_CITY: u16 = 0;
    pub const ONE_ISLAND: u16 = 1;
    pub const TWO_ISLAND: u16 = 2;
    pub const THREE_ISLAND: u16 = 3;
    pub const FOUR_ISLAND: u16 = 4;
    pub const FIVE_ISLAND: u16 = 5;
    pub const SIX_ISLAND: u16 = 6;
    pub const SEVEN_ISLAND: u16 = 7;
    pub const CINNABAR_ISLAND: u16 = 8;
    pub const NAVEL_ROCK: u16 = 9;
    pub const BIRTH_ISLAND: u16 = 10;
    /// "MORE" — page 1's way into page 2 (`GetSelectedSeagallopDestination`).
    pub const MORE: u16 = 254;
}

#[derive(serde::Deserialize)]
struct DestinationText {
    other: String,
    exit: String,
}

struct DestinationTable {
    other: String,
    exit: String,
}

fn destination_table() -> &'static DestinationTable {
    static TABLE: OnceLock<DestinationTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: DestinationText =
            serde_json::from_str(DESTINATIONS).expect("seagallop destination parse");
        DestinationTable { other: raw.other, exit: raw.exit }
    })
}

/// `sSeagallopDestStrings[i]` (`src/script_menu.c:664-673`): the island's own
/// label, indexed by `SEAGALLOP_*`.
pub fn destination_name(id: u16) -> Option<&'static str> {
    ports().get(&id.to_string())?.name.as_deref()
}

/// `gText_Other` (`:1283`) — the list's "OTHER" row (page 1 → page 2).
pub fn other_label() -> &'static str {
    &destination_table().other
}

/// `gOtherText_Exit` (`:1285`) — the list's "EXIT" row.
pub fn exit_label() -> &'static str {
    &destination_table().exit
}

#[derive(serde::Deserialize)]
struct FerryPort { name: Option<String>, map: String, x: i32, y: i32 }
#[derive(serde::Deserialize)]
struct FerryPorts { ports: std::collections::BTreeMap<String, FerryPort> }
fn ports() -> &'static std::collections::BTreeMap<String, FerryPort> {
    static PORTS: OnceLock<FerryPorts> = OnceLock::new();
    &PORTS.get_or_init(||serde_json::from_str(include_str!("../../../assets/seagallop/ports.json")).expect("ferry ports parse")).ports
}

/// Stable script IDs resolve authored arrival maps and tiles after building.
pub fn dock(id: u16) -> Option<(&'static str, i32, i32)> {
    let port = ports().get(&id.to_string())?;
    Some((port.map.as_str(), port.x, port.y))
}

#[derive(serde::Deserialize)]
struct FerryRoute { eastbound: bool, number: u8, #[serde(default)] requirements: Vec<FerryRequirement> }
#[derive(serde::Deserialize)]
#[serde(tag="kind",rename_all="lowercase",deny_unknown_fields)]
enum FerryRequirement {
    Flag { flag:String, value:bool },
    Var { var:String, op:FerryComparison, value:u16 },
    Item { item:String, count:u16 },
}
#[derive(serde::Deserialize)]
#[serde(rename_all="lowercase")]
enum FerryComparison { Eq,Ne,Lt,Le,Gt,Ge }
impl FerryRequirement {
    fn satisfied(&self,flag:&impl Fn(&str)->bool,var:&impl Fn(&str)->u16,item:&impl Fn(&str)->u16)->bool {
        match self {
            Self::Flag{flag:name,value}=>flag(name)==*value,
            Self::Var{var:name,op,value}=>{let n=var(name);match op{FerryComparison::Eq=>n==*value,FerryComparison::Ne=>n!=*value,FerryComparison::Lt=>n<*value,FerryComparison::Le=>n<=*value,FerryComparison::Gt=>n>*value,FerryComparison::Ge=>n>=*value}},
            Self::Item{item:name,count}=>item(name.trim_start_matches("ITEM_"))>=*count,
        }
    }
}
#[derive(serde::Deserialize)]
struct FerryRoutes { routes: std::collections::BTreeMap<String, FerryRoute> }
fn routes() -> &'static std::collections::BTreeMap<String, FerryRoute> {
    static ROUTES: OnceLock<FerryRoutes> = OnceLock::new();
    &ROUTES.get_or_init(||serde_json::from_str(include_str!("../../../assets/seagallop/routes.json")).expect("ferry routes parse")).routes
}
fn route(origin:u16,destination:u16)->Option<&'static FerryRoute>{routes().get(&format!("{origin}:{destination}"))}
pub fn has_authored_route(origin:u16,destination:u16)->bool{route(origin,destination).is_some()&&dock(origin).is_some()&&dock(destination).is_some()}
/// Non-consuming availability; callers supply the actual live game state.
pub fn route_available(origin:u16,destination:u16,flag:impl Fn(&str)->bool,var:impl Fn(&str)->u16,item:impl Fn(&str)->u16)->bool {
    has_authored_route(origin,destination)&&route(origin,destination).is_some_and(|r|r.requirements.iter().all(|q|q.satisfied(&flag,&var,&item)))
}
pub fn authored_destinations(origin:u16)->Vec<(u16,&'static str)>{
    let mut result:Vec<_>=routes().keys().filter_map(|key|{
        let (a,b)=key.split_once(':')?;
        if a.parse::<u16>().ok()?!=origin{return None}
        let id=b.parse::<u16>().ok()?;let port=ports().get(b)?;
        let label=port.name.as_deref().unwrap_or(match id{8=>"CINNABAR",9=>"NAVEL ROCK",10=>"BIRTH ISLAND",_=>"PORT"});
        Some((id,label))
    }).collect();result.sort_by_key(|(id,_)|*id);result
}

/// `sTravelDirectionMatrix` (`src/seagallop.c:87-99`) read through
/// `GetDirectionOfTravel` (:443-450): eastbound (the ferry faces the other
/// way) for the pair of ports the matrix's bit marks.
pub fn eastbound(origin: u16, destination: u16) -> bool {
    if let Some(route)=route(origin,destination){return route.eastbound}
    if destination>=11{return true}
    const MATRIX: [u16; 11] = [0x6fe, 0x6fc, 0x6f8, 0x6f0, 0x6e0, 0x4c0, 0x400, 0x440, 0x7ff,
        0x6e0, 0x000];
    if origin as usize >= MATRIX.len() {
        return true; // the ROM's default for an out-of-range origin
    }
    (MATRIX[origin as usize] >> destination) & 1 != 0
}

fn colour(pal: &[u8], index: usize) -> [u8; 3] {
    let o = (index & 0xF) * 4;
    [pal[o], pal[o + 1], pal[o + 2]]
}

/// One 8x8 water tile (48 of them), one palette index per pixel.
pub fn water_tile(tile: usize) -> Option<&'static [u8]> {
    let start=tile.checked_mul(64)?;water_tiles().get(start..start.checked_add(64)?)
}

pub fn water_tiles()->&'static [u8]{crate::studio_ui_tiles::tiles("ferry_water").unwrap_or(WATER)}
pub fn water_map(westbound:bool)->&'static [u8]{
    crate::studio_ui_tiles::layout("ferry_water",if westbound{"wb_tilemap"}else{"eb_tilemap"}).unwrap_or(if westbound{WB_MAP}else{EB_MAP})
}

/// A colour of the water palette (16 entries).
pub fn water_colour(index: usize) -> [u8; 3] {
    colour(crate::studio_ui_tiles::palette("ferry_water").unwrap_or(WATER_PAL), index)
}

/// BG3's tilemap entry at `(tx, ty)` (32x32 two-byte entries, little-endian).
pub fn sea_map_entry(westbound: bool, tx: usize, ty: usize) -> u16 {
    let map = water_map(westbound);
    let o = (ty * 32 + tx) * 2;
    u16::from_le_bytes([map[o], map[o + 1]])
}

/// The ferry sprite's 8x8 tiles (64x40 sheet, 40 tiles).
pub fn ferry_tile(tile: usize) -> Option<&'static [u8]> {
    let start=tile.checked_mul(64)?;authored_sheet("ferry_boat").unwrap_or(FERRY).get(start..start.checked_add(64)?)
}

/// The wake sprite's 8x8 tiles (four source 32x32 frames, 64 tiles; the crossing uses frames 0–2).
pub fn wake_tile(tile: usize) -> Option<&'static [u8]> {
    let start=tile.checked_mul(64)?;authored_sheet("ferry_wake").unwrap_or(WAKE).get(start..start.checked_add(64)?)
}

/// A colour of the ferry/wake palette (16 entries, `ferry_and_wake.pal`).
pub fn ferry_colour(index: usize) -> [u8; 3] {
    if let Some((_,palette))=crate::studio_ui_art::indexed("ferry_boat"){return palette[index%16]}
    colour(FERRY_PAL, index)
}

/// Wake colors bind independently of the boat; native art shares their palette.
pub fn wake_colour(index:usize)->[u8;3]{
    if let Some((_,palette))=crate::studio_ui_art::indexed("ferry_wake"){return palette[index%16]}
    colour(FERRY_PAL,index)
}

/// `GetSelectedSeagallopDestination` (`src/script_menu.c:1291-1330`): the
/// list's row (`gSpecialVar_Result`) as a `SEAGALLOP_*` id, with the page's
/// own meaning for "MORE"/"EXIT" and the row-shift past the origin port.
pub fn selected_destination(page: u8, origin: u16, result: u16) -> u16 {
    const CANCEL: u16 = 127; // SCR_MENU_CANCEL
    if result == CANCEL {
        return CANCEL;
    }
    if page == 1 {
        return match result {
            3 => dest::MORE,
            4 => CANCEL,
            0 => if origin > dest::FOUR_ISLAND { dest::FOUR_ISLAND } else { dest::FIVE_ISLAND },
            1 => if origin > dest::FIVE_ISLAND { dest::FIVE_ISLAND } else { dest::SIX_ISLAND },
            2 => if origin > dest::SIX_ISLAND { dest::SIX_ISLAND } else { dest::SEVEN_ISLAND },
            _ => dest::VERMILION_CITY,
        };
    }
    match result {
        4 => dest::MORE,
        5 => CANCEL,
        r if r >= origin => r + 1,
        r => r,
    }
}

/// `GetSeagallopNumber` (`src/seagallop.c:454-491`): the HI-SPEED number the
/// "All aboard SEAGALLOP HI-SPEED ##" line names for an origin/destination
/// pair.
pub fn ferry_number(origin: u16, destination: u16) -> u8 {
    if let Some(route)=route(origin,destination){return route.number}
    if origin == dest::CINNABAR_ISLAND || destination == dest::CINNABAR_ISLAND {
        return 1;
    }
    if origin == dest::VERMILION_CITY || destination == dest::VERMILION_CITY {
        return 7;
    }
    if origin == dest::NAVEL_ROCK || destination == dest::NAVEL_ROCK {
        return 10;
    }
    if origin == dest::BIRTH_ISLAND || destination == dest::BIRTH_ISLAND {
        return 12;
    }
    let one_two_three = |d: u16| matches!(d, dest::ONE_ISLAND | dest::TWO_ISLAND | dest::THREE_ISLAND);
    let four_five = |d: u16| matches!(d, dest::FOUR_ISLAND | dest::FIVE_ISLAND);
    let six_seven = |d: u16| matches!(d, dest::SIX_ISLAND | dest::SEVEN_ISLAND);
    if one_two_three(origin) && one_two_three(destination) {
        return 2;
    }
    if four_five(origin) && four_five(destination) {
        return 3;
    }
    if six_seven(origin) && six_seven(destination) {
        return 5;
    }
    6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_requirements_compare_actual_state_without_consuming_items() {
        for (op,accepted) in [("eq",vec![3]),("ne",vec![2,4]),("lt",vec![2]),("le",vec![2,3]),("gt",vec![4]),("ge",vec![3,4])] {
            let q:FerryRequirement=serde_json::from_value(serde_json::json!({"kind":"var","var":"VAR_QUEST","op":op,"value":3})).unwrap();
            for value in [2,3,4] {assert_eq!(q.satisfied(&|_|false,&|name|{assert_eq!(name,"VAR_QUEST");value},&|_|0),accepted.contains(&value),"{op} {value}");}
        }
        for required in [false,true] {
            let q=FerryRequirement::Flag{flag:"FLAG_QUEST".into(),value:required};
            for actual in [false,true] {assert_eq!(q.satisfied(&|name|{assert_eq!(name,"FLAG_QUEST");actual},&|_|0,&|_|0),actual==required);}
        }
        let q=FerryRequirement::Item{item:"ITEM_TRI_PASS".into(),count:2};
        for n in [0,1,2,3] {assert_eq!(q.satisfied(&|_|false,&|_|0,&|name|{assert_eq!(name,"TRI_PASS");n}),n>=2);}
        let old:FerryRoute=serde_json::from_str(r#"{"eastbound":true,"number":7}"#).unwrap();assert!(old.requirements.is_empty());
    }

    #[test]
    fn the_shipped_art_has_the_roms_shape() {
        assert_eq!(WATER.len(), 48 * 64, "water.png is 8x6 tiles");
        assert_eq!(FERRY.len(), 40 * 64, "ferry_sprite.png is 8x5 tiles");
        assert_eq!(WAKE.len(), 64 * 64, "wake.png is two 32x32 frames");
        assert_eq!(WB_MAP.len(), 2048, "a 32x32 map of two-byte entries");
        assert!(water_tile(47).is_some());
        assert!(water_tile(48).is_none());
        assert_eq!(ferry_tile(39).map(|t| t.len()), Some(64));
        assert_eq!(wake_tile(63).map(|t| t.len()), Some(64));
        // The palettes are 16 RGBA colours each.
        assert_eq!(WATER_PAL.len(), 64);
        assert_eq!(FERRY_PAL.len(), 64);
        // The water map's entries stay inside the 48-tile sheet.
        let max = (0..32)
            .flat_map(|ty| (0..32).map(move |tx| (tx, ty)))
            .map(|(tx, ty)| sea_map_entry(true, tx, ty) & 0x3FF)
            .max()
            .unwrap();
        assert!(max < 48, "tile {max}");
    }

    #[test]
    fn the_destination_list_and_the_docks_match_the_rom() {
        assert_eq!(destination_name(dest::VERMILION_CITY), Some("VERMILION"));
        assert_eq!(destination_name(dest::SEVEN_ISLAND), Some("SEVEN ISLAND"));
        assert_eq!(destination_name(dest::CINNABAR_ISLAND), None, "not a menu row");
        assert_eq!(other_label(), "OTHER");
        assert_eq!(exit_label(), "EXIT");
        // `sSeag`'s two shapes: the Sevii harbors at (8,5), Vermilion's pier
        // at (0x17, 0x20) and Cinnabar's dock at (0x15, 0x07).
        assert_eq!(dock(dest::ONE_ISLAND), Some(("OneIsland_Harbor", 8, 5)));
        assert_eq!(dock(dest::VERMILION_CITY), Some(("VermilionCity", 23, 32)));
        assert_eq!(dock(dest::CINNABAR_ISLAND), Some(("CinnabarIsland", 21, 7)));
        assert_eq!(dock(dest::MORE), None);
        assert_eq!(dock(200), None);
        // `sTravelDirectionMatrix`: from Vermilion, the "to One Island" bit is
        // set (eastbound), the "to Vermilion" bit is not (you are there), and
        // from One Island the Vermilion bit is clear too — the row is the
        // origin port and the bit is the destination.
        assert!(eastbound(dest::VERMILION_CITY, dest::ONE_ISLAND));
        assert!(!eastbound(dest::VERMILION_CITY, dest::VERMILION_CITY));
        assert!(!eastbound(dest::ONE_ISLAND, dest::VERMILION_CITY));
        // Birth Island's row is all zeroes: always westbound.
        assert!(!eastbound(dest::BIRTH_ISLAND, dest::VERMILION_CITY));
        assert!(!eastbound(dest::BIRTH_ISLAND, dest::ONE_ISLAND));
    }

    #[test]
    fn the_selection_and_the_hi_speed_numbers_match_the_rom() {
        // Page 1 (`GetSelectedSeagallopDestination`'s else): rows 0..3 are the
        // islands before the origin, 4 is OTHER (→ MORE), 5 is EXIT, and a row
        // at or past the origin skips the origin's own slot.
        assert_eq!(selected_destination(0, dest::ONE_ISLAND, 0), dest::VERMILION_CITY);
        assert_eq!(selected_destination(0, dest::ONE_ISLAND, 3), dest::FOUR_ISLAND);
        assert_eq!(selected_destination(0, dest::ONE_ISLAND, 4), dest::MORE);
        assert_eq!(selected_destination(0, dest::ONE_ISLAND, 5), 127);
        // Page 2's three rows carry the "not this one" shifts.
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 0), dest::FIVE_ISLAND);
        assert_eq!(selected_destination(1, dest::FIVE_ISLAND, 0), dest::FOUR_ISLAND);
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 1), dest::SIX_ISLAND);
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 2), dest::SEVEN_ISLAND);
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 3), dest::MORE);
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 4), 127);
        // A cancel row stays a cancel.
        assert_eq!(selected_destination(1, dest::FOUR_ISLAND, 127), 127);
        // `GetSeagallopNumber`'s ladder.
        assert_eq!(ferry_number(dest::VERMILION_CITY, dest::ONE_ISLAND), 7);
        assert_eq!(ferry_number(dest::ONE_ISLAND, dest::TWO_ISLAND), 2);
        assert_eq!(ferry_number(dest::FOUR_ISLAND, dest::FIVE_ISLAND), 3);
        assert_eq!(ferry_number(dest::SIX_ISLAND, dest::SEVEN_ISLAND), 5);
        assert_eq!(ferry_number(dest::THREE_ISLAND, dest::FOUR_ISLAND), 6);
        assert_eq!(ferry_number(dest::CINNABAR_ISLAND, dest::SIX_ISLAND), 1);
        assert_eq!(ferry_number(dest::VERMILION_CITY, dest::NAVEL_ROCK), 7);
        assert_eq!(ferry_number(dest::NAVEL_ROCK, dest::BIRTH_ISLAND), 10);
        assert_eq!(ferry_number(dest::BIRTH_ISLAND, dest::VERMILION_CITY), 7);
    }
}
