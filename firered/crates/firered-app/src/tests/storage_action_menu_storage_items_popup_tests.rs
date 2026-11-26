use super::*;
use std::io::{BufRead, BufReader};
fn rows(file: &str) -> impl Iterator<Item = Vec<String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures").join(file);
    let mut lines = BufReader::new(std::fs::File::open(path).unwrap()).lines();
    assert!(lines.next().unwrap().unwrap().starts_with("case,"));
    lines.map(|l| l.unwrap().split(',').map(str::to_owned).collect())
}
fn n(r: &[String], i: usize) -> i32 { r[i].parse().unwrap() }
fn popup(species: i32, item: i32, moving: i32) -> Option<ActionPopup> {
    ActionPopup::new_items(0, moving != 0, species != 0, species == 412,
        item != 0, (121..=132).contains(&item))
}
#[test]
fn storage_items_all_393216_original_popup_raw_id_species_and_owner_rows_match() {
    let mut count = 0;
    for r in rows("popup.csv") {
        let p = popup(n(&r,1), n(&r,2), n(&r,3));
        assert_eq!(p.is_some(), n(&r,4) != 0, "case {}", r[0]);
        if let Some(p) = p {
            let ids: Vec<u8> = r[10].split('|').map(|v| v.parse().unwrap()).collect();
            assert_eq!(p.rows.iter().map(|a| *a as u8).collect::<Vec<_>>(), ids);
            assert_eq!(p.rows.len(), n(&r,5) as usize);
            assert_eq!(p.geometry(), (n(&r,7)*8,n(&r,8)*8,n(&r,6)*8,n(&r,9)*8));
        }
        count += 1;
    }
    assert_eq!(count,393216);
}
#[test]
fn storage_items_all_55296_original_popup_input_channels_preserve_priority_wrap_and_sound() {
    let mut count = 0;
    for r in rows("popup-input.csv") {
        let mut p = popup(n(&r,1),n(&r,2),n(&r,3)).unwrap();
        p.cursor = n(&r,4) as usize;
        let input = crate::mon_markings::test_support::input(n(&r,5) as u16);
        let tick = p.update(&input);
        let result = if tick.cancelled {-1} else {tick.answer.map_or(-2,|a| a as i32)};
        assert_eq!((result,p.cursor as i32,i32::from(p.open),i32::from(tick.select_sounds)),
            (n(&r,7),n(&r,8),n(&r,9),n(&r,10)), "case {}",r[0]);
        count += 1;
    }
    assert_eq!(count,55296);
}
