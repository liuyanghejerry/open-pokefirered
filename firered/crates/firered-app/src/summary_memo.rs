//! Original normal-Mon TRAINER MEMO selection and English templates.
//! Egg-origin selection remains in firered_data::summary_egg.
use firered_data::Mon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Met, Hatched, FatefulMet, FatefulHatched, ApparentlyMet, ApparentlyFatefulHatched, Trade }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memo { pub kind: Kind, pub level: u8, pub place: String }

impl Memo {
    pub fn new(same_owner: bool, location: u8, version: u8, met_level: u8, fateful: bool) -> Self {
        let in_region=(88..197).contains(&location);
        let from_gba=(1..=5).contains(&version);
        let kind=if same_owner {
            if met_level==0 {if fateful {Kind::FatefulHatched}else{Kind::Hatched}}
            else if location==255 {Kind::FatefulMet}else{Kind::Met}
        } else if !in_region || !from_gba {
            if location==255 {Kind::FatefulMet}else{Kind::Trade}
        } else if met_level==0 && fateful {Kind::ApparentlyFatefulHatched}
        else {Kind::ApparentlyMet};
        let place=if in_region {SECTION_NAMES[usize::from(location)]}else{"a trade"}.into();
        Self {kind,level:if met_level==0 {5}else{met_level},place}
    }

    pub fn plain_text(&self, nature: &str) -> String {
        let template=match self.kind {
            Kind::Met=>"{DYNAMIC 0x00} nature.\nMet in {DYNAMIC 0x02} at Lv. {DYNAMIC 0x01}.",
            Kind::Hatched=>"{DYNAMIC 0x00} nature.\nHatched: {DYNAMIC 0x02}\nat Lv. {DYNAMIC 0x01}.",
            Kind::FatefulMet=>"{DYNAMIC 0x00} nature.\nMet in a fateful encounter when\nat Lv. {DYNAMIC 0x01}.",
            Kind::FatefulHatched=>"{DYNAMIC 0x00} nature. Met in a fateful\nencounter (hatched: {DYNAMIC 0x02}\nat Lv. {DYNAMIC 0x01}).",
            Kind::ApparentlyMet=>"{DYNAMIC 0x00} nature.\nApparently met in {DYNAMIC 0x02}\nat Lv. {DYNAMIC 0x01}.",
            Kind::ApparentlyFatefulHatched=>"{DYNAMIC 0x00} nature. Apparently met in\na fateful encounter (hatched:\n{DYNAMIC 0x02} at Lv. {DYNAMIC 0x01}).",
            Kind::Trade=>"{DYNAMIC 0x00} nature.\nMet in a trade.",
        };
        template
            .replace("{DYNAMIC 0x00}", nature)
            .replace("{DYNAMIC 0x01}", &self.level.to_string())
            .replace("{DYNAMIC 0x02}", &self.place)
    }

    pub fn lines(&self, nature: &str) -> Vec<Vec<u16>> {
        let template=match self.kind {
            Kind::Met=>"{DYNAMIC 0x00} nature.\nMet in {DYNAMIC 0x02} at {LV_2} {DYNAMIC 0x01}.",
            Kind::Hatched=>"{DYNAMIC 0x00} nature.\nHatched: {DYNAMIC 0x02}\nat {LV_2} {DYNAMIC 0x01}.",
            Kind::FatefulMet=>"{DYNAMIC 0x00} nature.\nMet in a fateful encounter when\nat {LV_2} {DYNAMIC 0x01}.",
            Kind::FatefulHatched=>"{DYNAMIC 0x00} nature. Met in a fateful\nencounter (hatched: {DYNAMIC 0x02}\nat {LV_2} {DYNAMIC 0x01}).",
            Kind::ApparentlyMet=>"{DYNAMIC 0x00} nature.\nApparently met in {DYNAMIC 0x02}\nat {LV_2} {DYNAMIC 0x01}.",
            Kind::ApparentlyFatefulHatched=>"{DYNAMIC 0x00} nature. Apparently met in\na fateful encounter (hatched:\n{DYNAMIC 0x02} at {LV_2} {DYNAMIC 0x01}).",
            Kind::Trade=>"{DYNAMIC 0x00} nature.\nMet in a trade.",
        };
        let text=template.replace("{DYNAMIC 0x00}",nature)
            .replace("{DYNAMIC 0x01}",&self.level.to_string()).replace("{DYNAMIC 0x02}",&self.place);
        text.split('\n').map(|line| {
            let mut codes=Vec::new();
            for (i,part) in line.split("{LV_2}").enumerate() {
                if i!=0 {codes.push(firered_data::font::LV_GLYPH);}
                codes.extend(firered_data::font::LatinFont::expand_codes(part));
            }
            codes
        }).collect()
    }
}

fn name_bytes(name:&str)->Option<Vec<u8>> {
    let mut bytes=Vec::new();
    for ch in name.chars().take(7) {bytes.push(u8::try_from(firered_data::font::LatinFont::code_char(ch)?).ok()?);}
    bytes.push(0xff);Some(bytes)
}

pub fn for_mon(mon:&Mon,owner_id:u32,owner_name:&str)->Memo {
    let location=mon.met_location.unwrap_or_else(|| {
        match mon.met_place.as_str() {
            "FATEFUL ENCOUNTER"=>255,"SPECIAL EGG"=>253,"IN-GAME TRADE"=>254,
            place=>{
                let normalized=place.replace('_'," ").to_uppercase();
                SECTION_NAMES.iter().position(|&n|n==normalized).map(|n|n as u8).unwrap_or(0)
            }
        }
    });
    let same_owner=match (name_bytes(&mon.ot_name),name_bytes(owner_name)) {
        (Some(ot),Some(owner))=>firered_data::summary_egg::owner_equal_raw(mon.ot_id,&ot,owner_id,&owner),
        _=>false,
    };
    Memo::new(same_owner,location,mon.met_game,mon.met_level,mon.modern_fateful_encounter)
}

// Generated from the original region_map_sections.json in source enum order.
const SECTION_NAMES: &[&str] = &[
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "PALLET TOWN",
    "VIRIDIAN CITY",
    "PEWTER CITY",
    "CERULEAN CITY",
    "LAVENDER TOWN",
    "VERMILION CITY",
    "CELADON CITY",
    "FUCHSIA CITY",
    "CINNABAR ISLAND",
    "INDIGO PLATEAU",
    "SAFFRON CITY",
    "ROUTE 4",
    "ROUTE 10",
    "ROUTE 1",
    "ROUTE 2",
    "ROUTE 3",
    "ROUTE 4",
    "ROUTE 5",
    "ROUTE 6",
    "ROUTE 7",
    "ROUTE 8",
    "ROUTE 9",
    "ROUTE 10",
    "ROUTE 11",
    "ROUTE 12",
    "ROUTE 13",
    "ROUTE 14",
    "ROUTE 15",
    "ROUTE 16",
    "ROUTE 17",
    "ROUTE 18",
    "ROUTE 19",
    "ROUTE 20",
    "ROUTE 21",
    "ROUTE 22",
    "ROUTE 23",
    "ROUTE 24",
    "ROUTE 25",
    "VIRIDIAN FOREST",
    "MT. MOON",
    "S.S. ANNE",
    "UNDERGROUND PATH",
    "UNDERGROUND PATH",
    "DIGLETT'S CAVE",
    "VICTORY ROAD",
    "ROCKET HIDEOUT",
    "SILPH CO.",
    "POKéMON MANSION",
    "SAFARI ZONE",
    "POKéMON LEAGUE",
    "ROCK TUNNEL",
    "SEAFOAM ISLANDS",
    "POKéMON TOWER",
    "CERULEAN CAVE",
    "POWER PLANT",
    "ONE ISLAND",
    "TWO ISLAND",
    "THREE ISLAND",
    "FOUR ISLAND",
    "FIVE ISLAND",
    "SEVEN ISLAND",
    "SIX ISLAND",
    "KINDLE ROAD",
    "TREASURE BEACH",
    "CAPE BRINK",
    "BOND BRIDGE",
    "THREE ISLE PORT",
    "SEVII ISLE 6",
    "SEVII ISLE 7",
    "SEVII ISLE 8",
    "SEVII ISLE 9",
    "RESORT GORGEOUS",
    "WATER LABYRINTH",
    "FIVE ISLE MEADOW",
    "MEMORIAL PILLAR",
    "OUTCAST ISLAND",
    "GREEN PATH",
    "WATER PATH",
    "RUIN VALLEY",
    "TRAINER TOWER",
    "CANYON ENTRANCE",
    "SEVAULT CANYON",
    "TANOBY RUINS",
    "SEVII ISLE 22",
    "SEVII ISLE 23",
    "SEVII ISLE 24",
    "NAVEL ROCK",
    "MT. EMBER",
    "BERRY FOREST",
    "ICEFALL CAVE",
    "ROCKET WAREHOUSE",
    "TRAINER TOWER",
    "DOTTED HOLE",
    "LOST CAVE",
    "PATTERN BUSH",
    "ALTERING CAVE",
    "TANOBY CHAMBERS",
    "THREE ISLE PATH",
    "TANOBY KEY",
    "BIRTH ISLAND",
    "MONEAN CHAMBER",
    "LIPTOO CHAMBER",
    "WEEPTH CHAMBER",
    "DILFORD CHAMBER",
    "SCUFIB CHAMBER",
    "RIXY CHAMBER",
    "VIAPOIS CHAMBER",
    "EMBER SPA",
    "CELADON DEPT.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_memo_matches_original_complete_functions_and_text_64512_rows() {
        let kinds=[Kind::Met,Kind::Hatched,Kind::FatefulMet,Kind::FatefulHatched,
            Kind::ApparentlyMet,Kind::ApparentlyFatefulHatched,Kind::Trade];
        let mut count=0;
        for line in include_str!("../../../../assets/recreation-storage-roundtrip/oracle/summary-memo/memo.csv").lines().skip(1) {
            let v:Vec<_>=line.splitn(10,',').collect();
            let n=|i:usize|v[i].parse::<u8>().unwrap();
            let memo=Memo::new(n(0)!=0,n(1),n(2),n(3),n(4)!=0);
            assert_eq!(memo.kind,kinds[usize::from(n(6))],"{line}");
            assert_eq!(memo.level,n(7),"{line}");
            let expected:Vec<Vec<u16>>=v[9].split('|').map(|line| {
                let mut codes=Vec::new();
                for (i,part) in line.split("{LV_2}").enumerate() {
                    if i!=0 {codes.push(firered_data::font::LV_GLYPH);}
                    codes.extend(firered_data::font::LatinFont::expand_codes(part));
                }
                codes
            }).collect();
            assert_eq!(memo.lines("HARDY"),expected,"{line}");count+=1;
        }
        assert_eq!(count,64512);
    }

    #[test]
    fn memo_adapter_uses_original_owner_low16_and_raw_location_over_legacy_name() {
        let mut mon=Mon::new(firered_data::Pokedex::shared(),"TOGEPI",5,&[]);
        mon.ot_name="RED".into();mon.ot_id=0x12345678;mon.met_game=4;
        mon.met_location=Some(88);mon.met_place="wrong legacy place".into();mon.met_level=0;
        let own=for_mon(&mon,0xabcd5678,"RED");
        assert_eq!((own.kind,own.level,own.place.as_str()),(Kind::Hatched,5,"PALLET TOWN"));
        assert_eq!(for_mon(&mon,0xabcd5678,"LEAF").kind,Kind::ApparentlyMet);
        mon.modern_fateful_encounter=true;
        assert_eq!(for_mon(&mon,0xabcd5678,"RED").kind,Kind::FatefulHatched);
        assert_eq!(for_mon(&mon,0xabcd5678,"LEAF").kind,Kind::ApparentlyFatefulHatched);
        mon.met_level=5;mon.met_location=Some(255);
        assert_eq!(for_mon(&mon,0xabcd5678,"LEAF").kind,Kind::FatefulMet);
        mon.met_location=None;mon.met_place="Pallet Town".into();
        assert_eq!(for_mon(&mon,0xabcd5678,"RED").place,"PALLET TOWN");
    }
}
