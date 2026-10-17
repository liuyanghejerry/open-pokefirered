//! Bounded original-C outputs: no App results or Rust implementation output
//! is used to construct the expectations in these fixtures.
use super::*;

struct Read<'a> { bytes: &'a [u8], offset: usize }
impl<'a> Read<'a> {
    fn new(bytes: &'a [u8]) -> Self { Self { bytes, offset: 0 } }
    fn u8(&mut self) -> u8 { let n = self.bytes[self.offset]; self.offset += 1; n }
    fn u16(&mut self) -> u16 { u16::from_le_bytes([self.u8(), self.u8()]) }
    fn u32(&mut self) -> u32 { u32::from(self.u16()) | (u32::from(self.u16()) << 16) }
    fn done(&self) { assert_eq!(self.offset, self.bytes.len()); }
}

#[test]
fn pokedex_original_national_triples_and_explicit_magic() {
    let mut data = Read::new(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-pokedex-native/oracle/data-host-002/run-a/magic.bin")));
    for _ in 0..18 {
        let state = NationalDexState { magic: data.u8(), var: data.u16(), flag: data.u8() != 0 };
        assert_eq!(state.enabled(), data.u8() != 0, "{state:?}");
        let enabled = NationalDexState { magic: data.u8(), var: data.u16(), flag: data.u8() != 0 };
        assert!(enabled.enabled());
        let disabled = NationalDexState { magic: data.u8(), var: data.u16(), flag: data.u8() != 0 };
        assert!(!disabled.enabled());
        assert_eq!(disabled, NationalDexState::default());
    }
    data.done();
}

#[test]
fn pokedex_original_all_386_flags_and_16_mirror_combinations() {
    let mut data = Read::new(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-pokedex-native/oracle/data-host-002/run-a/flags.bin")));
    for number in 1..=386u16 {
        for bits in 0..16u8 {
            let mut planes = [[0u8; 52]; 4];
            for (i, plane) in planes.iter_mut().enumerate() {
                if bits & (1 << i) != 0 {
                    plane[usize::from((number - 1) / 8)] |= 1 << ((number - 1) % 8);
                }
            }
            let flags = DexFlags::from_raw(&planes[0], &planes[1], &planes[2], &planes[3]);
            let native = national_to_native(number).unwrap();
            assert_eq!(flags.is_seen(native), data.u8() != 0, "n{number} bits{bits}");
            assert_eq!(flags.is_caught(native), data.u8() != 0, "n{number} bits{bits}");
        }
    }
    data.done();
}

fn scenario_flags(scenario: usize) -> DexFlags {
    let mut flags = DexFlags::default();
    for number in 1..=386usize {
        let (seen, owned) = match scenario {
            0 => (false, false), 1 => (true, true), 2 => (true, false),
            3 => (false, true), 4 => (number % 3 != 0, number % 5 != 0),
            _ => (number == scenario - 4, number == scenario - 4 && number % 2 == 0),
        };
        flags.seen[number - 1] = seen;
        flags.caught[number - 1] = seen && owned;
    }
    flags
}

#[test]
fn pokedex_original_782_six_lists_all_habitat_pages_and_411_lookups() {
    let mut data = Read::new(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-pokedex-native/oracle/data-host-002/run-a/rules.bin")));
    for national in [false, true] {
        for scenario in 0..391 {
            let flags = scenario_flags(scenario);
            for (max, caught) in [(151, false), (151, true), (386, false), (386, true)] {
                assert_eq!(flags.count(max, caught), data.u16(), "{national}/{scenario} count{max}/{caught}");
            }
            for id in 0..6 {
                let count = usize::from(data.u16());
                let expected: Vec<u32> = (0..count).map(|_| data.u32()).collect();
                let actual: Vec<u32> = ordered_list(Order::from_id(id).unwrap(), &flags, national)
                    .into_iter().map(ListItem::packed).collect();
                assert_eq!(actual, expected, "national{national} scenario{scenario} order{id}");
            }
            for category in 0..9 {
                assert_eq!(category_unlocked(category, &flags, national), data.u8() != 0,
                    "{national}/{scenario}/category{category}");
                let limits = (usize::from(data.u8()), usize::from(data.u8()));
                assert_eq!(page_limits(category, &flags, national), limits);
                for page in 0..crate::dex_categories_gen::DEX_CATEGORY_PAGES[category].len() {
                    let count = usize::from(data.u8());
                    let expected: Vec<u16> = (0..4).map(|_| data.u16()).collect();
                    assert!(expected[count..].iter().all(|&n| n == 0xffff));
                    assert_eq!(visible_species(category, page, &flags, national), expected[..count],
                        "national{national} scenario{scenario} cat{category} page{page}");
                    assert_eq!(renderable_page(category, page, &flags, national), usize::from(data.u8()));
                }
            }
            for species in 1..=411 {
                let found = data.u8() != 0;
                let tuple = (usize::from(data.u8()), usize::from(data.u8()), usize::from(data.u8()));
                assert_eq!(lookup_category(species, &flags, national), found.then_some(tuple),
                    "national{national} scenario{scenario} native{species}");
            }
        }
    }
    data.done();
}

#[test]
fn pokedex_original_61089_area_rows_sevii_altering_and_roamer() {
    let mut data = Read::new(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-pokedex-native/oracle/data-host-002/run-a/areas.bin")));
    let mut count = 0;
    while data.offset < data.bytes.len() {
        let species = data.u16();
        let context = crate::pokedex_area::AreaContext {
            unlocked_sevii: data.u8(), altering_cave: data.u16(),
            starter_species: data.u16(), roamer_map_section: match data.u16() { 65535 => None, n => Some(n) },
        };
        let n = usize::from(data.u16());
        let expected: Vec<usize> = (0..n).map(|_| usize::from(data.u8())).collect();
        let actual: Vec<usize> = crate::pokedex_area::markers_for(species, &context)
            .iter().map(|marker| marker.area).collect();
        assert_eq!(actual, expected, "native{species} {context:?}");
        assert_eq!(crate::pokedex_area::kanto_vertical_offset(&context),
            if context.unlocked_sevii & 0x78 == 0 { 32 } else { 0 });
        count += 1;
    }
    assert_eq!(count, 61089);
    data.done();
}

#[test]
fn pokedex_portable_names_dedup_unknown_and_region_limits() {
    let seen: Vec<String> = ["PIKACHU", "PIKACHU", "DEOXYS", "CHIMECHO", "UNOWN",
        "NONE", "EGG", "OLD_UNOWN_B", "UNOWN_B", "DOES_NOT_EXIST"].iter().map(|n| (*n).into()).collect();
    let caught = ["PIKACHU", "PIKACHU", "DEOXYS", "SPINDA", "NONE"].iter().map(|n| (*n).into()).collect::<Vec<_>>();
    let flags = DexFlags::from_names(&seen, &caught);
    assert_eq!((flags.seen_count(151), flags.caught_count(151)), (1, 1));
    assert_eq!((flags.seen_count(386), flags.caught_count(386)), (4, 2));
    assert!(!flags.is_caught(308), "caught without the seen flag is not an effective source caught flag");
    assert_eq!(ordered_list(Order::NumericalKanto, &flags, false).len(), 25);
    let national = ordered_list(Order::NumericalNational, &flags, true);
    assert_eq!(national.len(), 386);
    assert_eq!(national[357].species, 411);
    assert_eq!(national[385].species, 410);
    let locked = ordered_list(Order::AToZ, &flags, false);
    assert_eq!(locked.iter().map(|row| row.species).collect::<Vec<_>>(), vec![25]);
    assert_eq!(toc(false).len(), 19);
    assert_eq!(toc(true).len(), 20);
    assert_eq!((toc(true)[1].id, toc(true)[2].id), (9, 14));
    assert_eq!(toc(true)[2].label, "NUMERICAL MODE: NATIONAL");
}
