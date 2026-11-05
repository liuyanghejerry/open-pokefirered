use super::*;

#[test]
fn cumulative_party_orders_match_original_initialization_and_all_permutation_swaps() {
    let packed = |order: Order| -> [u8; 3] {
        std::array::from_fn(|i| (order.0[2 * i] << 4) | order.0[2 * i + 1])
    };
    let mut initial = 0;
    let mut permutations = 0;
    for line in include_str!("../../tests/fixtures/party_order/expected.csv").lines() {
        let (kind, values) = line.split_once(',').unwrap();
        let values: Vec<u32> = values.split(',').map(|s| s.parse().unwrap()).collect();
        if kind == "I" {
            assert_eq!(packed(Order::double([values[0] as usize, values[1] as usize])),
                [values[2] as u8, values[3] as u8, values[4] as u8]);
            initial += 1;
            continue;
        }
        assert_eq!(kind, "P");
        let mut digits = values[0];
        let original = Order(std::array::from_fn(|_| {
            let id = (digits % 6) as u8;
            digits /= 6;
            id
        }));
        let mut hash = 2166136261u32;
        let mut mix = |value: u8| { hash = (hash ^ u32::from(value)).wrapping_mul(16777619); };
        for actor in 0..4 {
            for outgoing in 0..6 {
                for incoming in 0..6 {
                    let mut order = original;
                    order.switch(outgoing, incoming);
                    let current = packed(order);
                    for byte in current { mix(byte); }
                    for id in 0..4 {
                        for byte in if id & 1 == actor & 1 {current} else {[0x54, 0x32, 0x10]} {
                            mix(byte);
                        }
                    }
                }
            }
        }
        assert_eq!(hash, values[1], "original permutation {:?}", original.slots());
        permutations += 1;
    }
    assert_eq!((initial, permutations), (30, 720));
}

#[test]
fn initial_slots_admission_and_level_sum_match_all_original_party_cases() {
    let rows: Vec<Vec<u32>> = include_str!("../../tests/fixtures/battle_party/expected.csv")
        .lines()
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let dex = crate::Pokedex::shared();
    let mon = Mon::new(dex, "BULBASAUR", 5, &["TACKLE"]);
    let mut party = vec![mon; 6];
    for (shard, row) in rows.iter().enumerate() {
        assert_eq!(row[0], shard as u32);
        let mut hash = 2166136261u32;
        let mut mix = |value: u32| {
            hash = (hash ^ value).wrapping_mul(16777619);
        };
        for code in shard * 32768..(shard + 1) * 32768 {
            let mut digits = code;
            for (slot, mon) in party.iter_mut().enumerate() {
                let kind = digits & 7;
                digits >>= 3;
                mon.species = match kind {
                    0 | 5 => "NONE",
                    6 => "EGG",
                    _ => "BULBASAUR",
                }
                .into();
                mon.hp = if kind == 2 { 0 } else { 100 };
                mon.is_egg = kind == 3;
                mon.is_bad_egg = kind == 4 || kind == 5;
                mon.level = [1, 50, 100, 200, 80, 255][slot];
                mon.status = if kind == 7 {
                    Some(crate::StatusCondition::Poison)
                } else {
                    None
                };
            }
            let player = initial_double(&party, true);
            party.reverse();
            let enemy = initial_double(&party, false);
            party.reverse();
            mix(code as u32);
            for slot in [player[0], enemy[0], player[1], enemy[1]] {
                mix(slot.unwrap_or(6) as u32);
            }
            mix(doubles_state(&party) as u32);
            for count in 0..=6 {
                mix(u32::from(player_level_sum(&party, count)));
            }
            mix(u32::from(crate::trainer_tower::party_max_level(&party)));
        }
        assert_eq!(hash, row[1], "original party matrix shard {shard}");
    }
    assert_eq!(rows.len(), 8);
}
