//! Native renewable hidden items, retaining the original map/tier/slot order.
//! No independent per-flag probability rolls: each map row chooses ONE whole tier.
pub const RENEWABLE_SAMPLE_STEPS: u16 = 1500;
pub const HIDDEN_ITEMS_START: u16 = 1000;
pub const NO_ITEM: u8 = 0xff;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenewableMap {
    pub map: &'static str, pub map_group: i8, pub map_num: i8,
    pub rare: [u8;8], pub uncommon: [u8;8], pub common: [u8;8],
}
pub const RENEWABLE_MAPS: &[RenewableMap] = &[
    RenewableMap { map: "Route20", map_group: 3, map_num: 38,
        rare: [255,255,255,255,255,255,255,255],
        uncommon: [153,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "Route21_North", map_group: 3, map_num: 39,
        rare: [255,255,255,255,255,255,255,255],
        uncommon: [154,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "UndergroundPath_NorthSouthTunnel", map_group: 1, map_num: 31,
        rare: [76,255,255,255,255,255,255,255],
        uncommon: [70,71,72,73,74,75,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "UndergroundPath_EastWestTunnel", map_group: 1, map_num: 34,
        rare: [83,255,255,255,255,255,255,255],
        uncommon: [77,78,79,80,81,82,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "SevenIsland_TanobyRuins", map_group: 3, map_num: 65,
        rare: [64,65,66,67,255,255,255,255],
        uncommon: [255,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "MtMoon_B1F", map_group: 1, map_num: 2,
        rare: [84,85,86,87,88,89,255,255],
        uncommon: [84,85,86,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "ThreeIsland_BerryForest", map_group: 1, map_num: 109,
        rare: [91,93,94,95,99,100,101,102],
        uncommon: [91,93,94,95,99,100,101,255],
        common: [90,92,96,97,98,255,255,255],
    },
    RenewableMap { map: "OneIsland_TreasureBeach", map_group: 3, map_num: 46,
        rare: [107,108,109,110,255,255,255,255],
        uncommon: [103,104,105,106,107,108,255,255],
        common: [107,108,255,255,255,255,255,255],
    },
    RenewableMap { map: "ThreeIsland_BondBridge", map_group: 3, map_num: 48,
        rare: [255,255,255,255,255,255,255,255],
        uncommon: [166,167,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "FourIsland", map_group: 3, map_num: 15,
        rare: [255,255,255,255,255,255,255,255],
        uncommon: [168,255,255,255,255,255,255,255],
        common: [169,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "FiveIsland_MemorialPillar", map_group: 3, map_num: 57,
        rare: [170,255,255,255,255,255,255,255],
        uncommon: [255,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "FiveIsland_ResortGorgeous", map_group: 3, map_num: 54,
        rare: [174,176,255,255,255,255,255,255],
        uncommon: [175,177,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "SixIsland_OutcastIsland", map_group: 3, map_num: 58,
        rare: [178,179,255,255,255,255,255,255],
        uncommon: [255,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "SixIsland_GreenPath", map_group: 3, map_num: 59,
        rare: [255,255,255,255,255,255,255,255],
        uncommon: [255,255,255,255,255,255,255,255],
        common: [180,255,255,255,255,255,255,255],
    },
    RenewableMap { map: "SevenIsland_TrainerTower", map_group: 3, map_num: 62,
        rare: [185,255,255,255,255,255,255,255],
        uncommon: [186,255,255,255,255,255,255,255],
        common: [255,255,255,255,255,255,255,255],
    },
];
/// Native u16 counter stops increasing at1500; corrupted higher values remain unchanged.
pub fn increment_step_counter(counter:u16)->u16 {
    if counter < RENEWABLE_SAMPLE_STEPS {counter + 1} else {counter}
}
/// Flag operations retain native rare[j],uncommon[j],common[j] interleaving,
/// including duplicate writes. Used by both NewGameInitData and regeneration.
pub fn set_all(mut write:impl FnMut(u16,bool)) {
    for row in RENEWABLE_MAPS { for j in 0..8 {
        for id in [row.rare[j],row.uncommon[j],row.common[j]] {
            if id != NO_ITEM {write(HIDDEN_ITEMS_START + u16::from(id),true);}
        }
    }}
}
/// Raw Random() service returns16 bits; exactly ONE call for every native row,
/// including rows whose chosen tier contains only NO_ITEM entries.
pub fn sample(mut write:impl FnMut(u16,bool),mut random:impl FnMut()->u16) {
    for row in RENEWABLE_MAPS {
        let value = random() % 100;
        let flags=if value>=90 {&row.rare} else if value>=60 {&row.uncommon} else {&row.common};
        for &id in flags {if id != NO_ITEM {write(HIDDEN_ITEMS_START + u16::from(id),false);}}
    }
}
/// The actual loader calls after OnTransition. The reset callback must publish
/// VarSet(0) BEFORE any flag write or random draw, exactly as native source.
pub fn try_regenerate(map_group:i8,map_num:i8,counter:u16,
    mut reset_counter:impl FnMut(),mut write:impl FnMut(u16,bool),mut random:impl FnMut()->u16)->bool {
    if !RENEWABLE_MAPS.iter().any(|row|row.map_group==map_group&&row.map_num==map_num)
        || counter<RENEWABLE_SAMPLE_STEPS {return false;}
    reset_counter();
    set_all(&mut write);
    sample(&mut write,&mut random);
    true
}

/// Source flag names also keep Game legacy readable mirrors synchronized.
pub fn flag_name(flag:u16)->Option<&'static str> {match flag {
    1064 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_4"),
    1065 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE"),
    1066 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_2"),
    1067 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE_3"),
    1070 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_POTION"),
    1071 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ANTIDOTE"),
    1072 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_PARALYZE_HEAL"),
    1073 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_AWAKENING"),
    1074 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_BURN_HEAL"),
    1075 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ICE_HEAL"),
    1076 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_NORTH_SOUTH_TUNNEL_ETHER"),
    1077 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_POTION"),
    1078 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ANTIDOTE"),
    1079 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_PARALYZE_HEAL"),
    1080 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_AWAKENING"),
    1081 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_BURN_HEAL"),
    1082 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ICE_HEAL"),
    1083 => Some("FLAG_HIDDEN_ITEM_UNDERGROUND_PATH_EAST_WEST_TUNNEL_ETHER"),
    1084 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM"),
    1085 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM_2"),
    1086 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_TINY_MUSHROOM_3"),
    1087 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM"),
    1088 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM_2"),
    1089 => Some("FLAG_HIDDEN_ITEM_MT_MOON_B1F_BIG_MUSHROOM_3"),
    1090 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAZZ_BERRY"),
    1091 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_BLUK_BERRY"),
    1092 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_NANAB_BERRY"),
    1093 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_WEPEAR_BERRY"),
    1094 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ORAN_BERRY"),
    1095 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHERI_BERRY"),
    1096 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_CHESTO_BERRY"),
    1097 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PECHA_BERRY"),
    1098 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_RAWST_BERRY"),
    1099 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_ASPEAR_BERRY"),
    1100 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PERSIM_BERRY"),
    1101 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_PINAP_BERRY"),
    1102 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BERRY_FOREST_LUM_BERRY"),
    1103 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST"),
    1104 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STARDUST_2"),
    1105 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL"),
    1106 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_PEARL_2"),
    1107 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL"),
    1108 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_ULTRA_BALL_2"),
    1109 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_STAR_PIECE"),
    1110 => Some("FLAG_HIDDEN_ITEM_ONE_ISLAND_TREASURE_BEACH_BIG_PEARL"),
    1153 => Some("FLAG_HIDDEN_ITEM_ROUTE20_STARDUST"),
    1154 => Some("FLAG_HIDDEN_ITEM_ROUTE21_NORTH_PEARL"),
    1166 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BOND_BRIDGE_PEARL"),
    1167 => Some("FLAG_HIDDEN_ITEM_THREE_ISLAND_BOND_BRIDGE_STARDUST"),
    1168 => Some("FLAG_HIDDEN_ITEM_FOUR_ISLAND_PEARL"),
    1169 => Some("FLAG_HIDDEN_ITEM_FOUR_ISLAND_ULTRA_BALL"),
    1170 => Some("FLAG_HIDDEN_ITEM_FIVE_ISLAND_MEMORIAL_PILLAR_BIG_PEARL"),
    1174 => Some("FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_NEST_BALL"),
    1175 => Some("FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STARDUST"),
    1176 => Some("FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STAR_PIECE"),
    1177 => Some("FLAG_HIDDEN_ITEM_FIVE_ISLAND_RESORT_GORGEOUS_STARDUST_2"),
    1178 => Some("FLAG_HIDDEN_ITEM_SIX_ISLAND_OUTCAST_ISLAND_STAR_PIECE"),
    1179 => Some("FLAG_HIDDEN_ITEM_SIX_ISLAND_OUTCAST_ISLAND_NET_BALL"),
    1180 => Some("FLAG_HIDDEN_ITEM_SIX_ISLAND_GREEN_PATH_ULTRA_BALL"),
    1185 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TRAINER_TOWER_BIG_PEARL"),
    1186 => Some("FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TRAINER_TOWER_PEARL"),
    _ => None,
}}

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/tests/renewable_data_original_001.rs"]
mod original_tests;
