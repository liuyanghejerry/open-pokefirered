//! Reachable AddBagItem failure ordering from original item.c:201–263.
use super::*;

#[test]
fn storage_items_spent_field_slots_survive_json_and_new_items_fill_first_physical_gap() {
    let mut bag = Bag::default();
    for name in ["POTION", "ANTIDOTE", "PARALYZE_HEAL", "AWAKENING"] {
        assert!(bag.add(name, 1));
    }
    assert!(bag.take("POTION"));
    assert!(bag.take("PARALYZE_HEAL"));
    assert_eq!(bag.physical_holes.iter().map(|h| h.index).collect::<Vec<_>>(), vec![0,2]);
    let json = serde_json::to_string(&bag).unwrap();
    let mut bag: Bag = serde_json::from_str(&json).unwrap();
    assert!(bag.add("BURN_HEAL", 1));
    assert!(bag.add("ICE_HEAL", 1));
    assert_eq!(bag.slots.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(),
        vec!["BURN_HEAL","ANTIDOTE","ICE_HEAL","AWAKENING"]);
    assert!(bag.physical_holes.is_empty());
    assert!(bag.take("ANTIDOTE"));
    bag.clear_pocket_holes("ITEMS");
    assert!(bag.add("FULL_HEAL", 1));
    assert_eq!(bag.slots.last().unwrap().0,"FULL_HEAL");
    let legacy: Bag = serde_json::from_str(r#"{"slots":[["POTION",1]],"kind":"Field"}"#).unwrap();
    assert!(legacy.physical_holes.is_empty());
    assert!(!serde_json::to_string(&legacy).unwrap().contains("physical_holes"));
}

#[test]
fn storage_items_all_954_original_normal_inventory_steps_keep_five_physical_pockets_across_json() {
    use std::io::{BufRead, BufReader};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures");
    let mut lines = BufReader::new(std::fs::File::open(root.join("normal-hole-sequences.csv")).unwrap()).lines();
    assert!(lines.next().unwrap().unwrap().starts_with("case,"));
    let bytes = std::fs::read(root.join("normal-hole-states.bin")).unwrap();
    let items = ItemDb::shared();
    let pockets = ["ITEMS","KEY_ITEMS","POKE_BALLS","TM_CASE","BERRY_POUCH"];
    let caps = [42,30,13,58,43];
    let mut bag = Bag::default();
    let mut count = 0;
    for line in lines {
        let line = line.unwrap(); let row: Vec<&str> = line.split(',').collect();
        let n = |i:usize| -> usize {row[i].parse().unwrap()};
        let name = items.iter().nth(n(4)).unwrap().name.as_str();
        let result = match n(2) {
            0 => {bag = Bag::default(); None},
            1 => Some(bag.add(name,n(5) as u16)),
            2 => Some(bag.take(name)),
            3 => {bag.clear_pocket_holes(pockets[n(3)-1]); None},
            4 => {bag.sort_pocket(items,pockets[n(3)-1]); None},
            5 => {bag = serde_json::from_str(&serde_json::to_string(&bag).unwrap()).unwrap(); None},
            6 => {let mut last=false; for _ in 0..n(5) {last=bag.take(name);} Some(last)},
            _ => panic!("undefined normal sequence"),
        };
        if let Some(result) = result {assert_eq!(i32::from(result),row[6].parse::<i32>().unwrap(),"case{} step{}",row[0],row[1]);}
        let key = n(7) as u16;
        let mut actual = Vec::with_capacity(744);
        for (pocket,capacity) in pockets.into_iter().zip(caps) {
            let slots: Vec<_> = bag.slots.iter().filter(|(n,_)| Bag::pocket_of(items,n).as_deref()==Some(pocket)).collect();
            let mut physical = vec![(0u16,0u16);capacity];
            let mut cursor=0;
            for i in 0..capacity {
                if bag.physical_holes.iter().any(|h| h.pocket==pocket && h.index==i) {continue;}
                if let Some((name,qty))=slots.get(cursor) {
                    physical[i]=(items.index_of(name).unwrap() as u16,*qty); cursor+=1;
                }
            }
            assert_eq!(cursor,slots.len());
            for (item,qty) in physical {actual.extend(item.to_le_bytes()); actual.extend((qty^key).to_le_bytes());}
        }
        let offset=n(10);
        assert_eq!(actual.as_slice(),&bytes[offset..offset+744],"complete original normal pockets case{} step{} op{}",row[0],row[1],row[2]);
        count+=1;
    }
    assert_eq!(count,954);
}

#[test]
fn full_target_pocket_keeps_the_case_or_pouch_inserted_before_failure() {
    for (target, other, container, capacity) in [
        ("TM01", "TM02", "TM_CASE", BAG_TMHM_COUNT),
        ("ORAN_BERRY", "CHERI_BERRY", "BERRY_POUCH", BAG_BERRIES_COUNT),
    ] {
        // Original raw pockets can contain duplicate IDs. This fills every
        // physical slot while leaving the requested target absent.
        let mut bag = Bag { slots: vec![(other.to_owned(), 1); capacity], kind: BagKind::Field, physical_holes: Vec::new() };
        let before = bag.slots.clone();
        assert!(!bag.can_add(target, 1));
        assert!(!bag.add(target, 1));
        assert_eq!(&bag.slots[..capacity], before.as_slice());
        assert_eq!(bag.count(container), 1);
        assert_eq!(bag.count(target), 0);
        assert_eq!(bag.slots.len(), capacity + 1);
    }
}

#[test]
fn a_matching_full_stack_returns_before_container_creation_and_uses_c_integer_promotion() {
    for (target, container) in [("TM01", "TM_CASE"), ("ORAN_BERRY", "BERRY_POUCH")] {
        for count in [1, 999, 1000, u16::MAX] {
            let mut bag = Bag { slots: vec![(target.to_owned(), 999)], kind: BagKind::Field, physical_holes: Vec::new() };
            let before = bag.clone();
            assert!(!bag.can_add(target, count));
            assert!(!bag.add(target, count));
            assert_eq!(bag, before);
            assert_eq!(bag.count(container), 0);
        }
    }
}

#[test]
fn zero_quantity_slots_occupy_capacity_and_auto_containers_use_a_new_physical_slot() {
    for (target, other, container, capacity) in [
        ("TM01", "TM02", "TM_CASE", BAG_TMHM_COUNT),
        ("ORAN_BERRY", "CHERI_BERRY", "BERRY_POUCH", BAG_BERRIES_COUNT),
    ] {
        let mut slots = vec![(other.to_owned(), 0); capacity];
        slots.push((container.to_owned(), 0));
        let mut bag = Bag { slots, kind: BagKind::Field, physical_holes: Vec::new() };
        assert!(!bag.can_add(target, 1));
        assert!(!bag.add(target, 1));
        assert_eq!(bag.slots[capacity], (container.to_owned(), 0));
        assert_eq!(bag.slots[capacity + 1], (container.to_owned(), 1));
        assert_eq!(bag.count(target), 0);
    }
}
