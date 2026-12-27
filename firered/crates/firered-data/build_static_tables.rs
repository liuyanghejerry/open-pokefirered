// Included by `firered-data/build.rs` to precompile cold-boot & script JSON
// catalogs into ROM `.rodata` static tables (`$OUT_DIR/static_*.rs`).

fn generate_all_static_tables(manifest_dir: &Path, assets_dir: &Path, out_dir: &Path) {
    generate_static_typechart(assets_dir, out_dir);
    generate_static_flags(assets_dir, out_dir);
    generate_static_vars(assets_dir, out_dir);
    generate_static_object_templates(assets_dir, out_dir);
    generate_static_object_subsprites(assets_dir, out_dir);
    generate_static_footprints(assets_dir, out_dir);
    generate_static_dex_entries(assets_dir, out_dir);
    generate_static_growth(assets_dir, out_dir);
    generate_static_icon_offsets(assets_dir, out_dir);
    generate_static_items(assets_dir, out_dir);
    generate_static_pokedex(assets_dir, out_dir);
    generate_static_encounters(assets_dir, out_dir);
    generate_static_trainers(assets_dir, out_dir);
    generate_static_map_headers(manifest_dir, assets_dir, out_dir);
    generate_static_object_scripts(assets_dir, out_dir);
    generate_static_object_pictures(assets_dir, out_dir);
    generate_static_field_tables(assets_dir, out_dir);
    generate_static_sfx_tables(assets_dir, out_dir);
    generate_static_battle_ui_tables(assets_dir, out_dir);
    generate_static_runtime_tables(assets_dir, out_dir);
}

fn fmt_opt_str(opt: &Option<String>) -> String {
    match opt {
        Some(s) => format!("Some({s:?})"),
        None => String::from("None"),
    }
}

fn fmt_opt_bool(opt: Option<bool>) -> &'static str {
    match opt {
        Some(true) => "Some(true)",
        Some(false) => "Some(false)",
        None => "None",
    }
}

fn generate_static_typechart(assets_dir: &Path, out_dir: &Path) {
    let raw_bytes = read_asset(assets_dir, "typechart.json");
    let raw: Vec<[serde_json::Value; 3]> =
        serde_json::from_slice(&raw_bytes).expect("parse typechart.json");
    let mut code = String::from("static STATIC_TYPECHART: &[(&str, &str, u8)] = &[\n");
    for t in &raw {
        let atk = t[0].as_str().unwrap();
        let def = t[1].as_str().unwrap();
        let mul = t[2].as_u64().unwrap() as u8;
        let _ = writeln!(code, "    ({atk:?}, {def:?}, {mul}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_typechart.rs"), code).unwrap();
}

fn generate_static_flags(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct Ranges {
        temp: Option<[u16; 2]>,
    }
    #[derive(Deserialize)]
    struct Raw {
        count: usize,
        ranges: Ranges,
        temp_cleared: Vec<String>,
        #[serde(default)]
        new_game_set: Vec<String>,
        flags: BTreeMap<String, u16>,
    }
    let raw: Raw = serde_json::from_slice(&read_asset(assets_dir, "flags.json"))
        .expect("parse flags.json");
    let mut by_num: BTreeMap<u16, &str> = BTreeMap::new();
    for (name, &num) in &raw.flags {
        by_num.entry(num).or_insert(name.as_str());
    }
    let temp = raw.ranges.temp.map(|r| (r[0], r[1])).unwrap_or((0, 0x1F));
    let mut code = String::with_capacity(65536);
    let _ = writeln!(code, "const STATIC_FLAG_COUNT: usize = {};", raw.count);
    let _ = writeln!(
        code,
        "const STATIC_FLAG_TEMP_RANGE: (u16, u16) = ({}, {});",
        temp.0, temp.1
    );
    code.push_str("static STATIC_FLAG_BY_NAME: &[(&str, u16)] = &[\n");
    for (name, num) in &raw.flags {
        let _ = writeln!(code, "    ({name:?}, {num}),");
    }
    code.push_str("];\nstatic STATIC_FLAG_BY_NUM: &[(u16, &str)] = &[\n");
    for (num, name) in &by_num {
        let _ = writeln!(code, "    ({num}, {name:?}),");
    }
    code.push_str("];\nstatic STATIC_FLAG_TEMP_CLEARED: &[&str] = &[\n");
    for name in &raw.temp_cleared {
        let _ = writeln!(code, "    {name:?},");
    }
    code.push_str("];\nstatic STATIC_FLAG_NEW_GAME_SET: &[&str] = &[\n");
    for name in &raw.new_game_set {
        let _ = writeln!(code, "    {name:?},");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_flags.rs"), code).unwrap();
}

fn generate_static_vars(assets_dir: &Path, out_dir: &Path) {
    let by_name: BTreeMap<String, u16> =
        serde_json::from_slice(&read_asset(assets_dir, "vars.json")).expect("parse vars.json");
    let mut by_id: BTreeMap<u16, &str> = BTreeMap::new();
    for (name, &id) in &by_name {
        by_id.insert(id, name.as_str());
    }
    let mut code = String::with_capacity(16384);
    code.push_str("static STATIC_VAR_BY_NAME: &[(&str, u16)] = &[\n");
    for (name, id) in &by_name {
        let _ = writeln!(code, "    ({name:?}, {id}),");
    }
    code.push_str("];\nstatic STATIC_VAR_BY_ID: &[(u16, &str)] = &[\n");
    for (id, name) in &by_id {
        let _ = writeln!(code, "    ({id}, {name:?}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_vars.rs"), code).unwrap();
}

fn generate_static_object_templates(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct Header {
        objects: Vec<[u8; 24]>,
        scripts: Option<Vec<u32>>,
    }
    let headers: BTreeMap<String, Header> = serde_json::from_slice(&read_asset(
        assets_dir,
        "object_template_headers.json",
    ))
    .expect("parse object_template_headers.json");
    let mtypes: BTreeMap<String, u8> = serde_json::from_slice(&read_asset(
        assets_dir,
        "object_movement_types.json",
    ))
    .expect("parse object_movement_types.json");
    let ranged: Vec<bool> = serde_json::from_slice(&read_asset(
        assets_dir,
        "object_ranged_movement.json",
    ))
    .expect("parse object_ranged_movement.json");

    let mut code = String::with_capacity(262_144);
    code.push_str(
        "struct StaticObjHeader {\n\
         \x20   objects: &'static [[u8; 24]],\n\
         \x20   scripts: Option<&'static [u32; 64]>,\n\
         }\n",
    );
    code.push_str("static STATIC_OBJ_HEADERS: &[(&str, StaticObjHeader)] = &[\n");
    for (map, h) in &headers {
        let _ = write!(code, "    ({map:?}, StaticObjHeader {{ objects: &[");
        for obj in &h.objects {
            let _ = write!(code, "{obj:?},");
        }
        code.push_str("], scripts: ");
        match &h.scripts {
            None => code.push_str("None"),
            Some(words) => {
                assert_eq!(words.len(), 64);
                let _ = write!(code, "Some(&{words:?})");
            }
        }
        code.push_str(" }),\n");
    }
    code.push_str("];\nstatic STATIC_MOVEMENT_TYPES: &[(&str, u8)] = &[\n");
    let mut by_id: BTreeMap<u8, &str> = BTreeMap::new();
    for (name, &id) in &mtypes {
        let _ = writeln!(code, "    ({name:?}, {id}),");
        by_id.entry(id).or_insert(name.as_str());
    }
    code.push_str("];\nstatic STATIC_MOVEMENT_BY_ID: &[(u8, &str)] = &[\n");
    for (id, name) in &by_id {
        let _ = writeln!(code, "    ({id}, {name:?}),");
    }
    let _ = writeln!(code, "];\nstatic STATIC_RANGED_MOVEMENT: &[bool] = &{ranged:?};");
    fs::write(out_dir.join("static_object_templates.rs"), code).unwrap();
}

fn generate_static_object_subsprites(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawPart {
        x: i16,
        y: i16,
        width: u16,
        height: u16,
        tile_offset: u16,
        priority: u8,
    }
    #[derive(Deserialize)]
    struct RawSub {
        graphics: Vec<Option<String>>,
        tables: BTreeMap<String, Vec<Vec<RawPart>>>,
    }
    let sub: RawSub = serde_json::from_slice(&read_asset(assets_dir, "object_subsprites.json"))
        .expect("parse object_subsprites.json");
    let dims: Vec<[u16; 2]> =
        serde_json::from_slice(&read_asset(assets_dir, "object_base_oam.json"))
            .expect("parse object_base_oam.json");

    let mut code = String::with_capacity(32768);
    code.push_str("static STATIC_SUBSPRITE_GFX: &[Option<&str>] = &[\n");
    for g in &sub.graphics {
        let _ = writeln!(code, "    {},", fmt_opt_str(g));
    }
    code.push_str("];\nstatic STATIC_SUBSPRITE_TABLES: &[(&str, &[&[Part]])] = &[\n");
    for (name, list) in &sub.tables {
        let _ = write!(code, "    ({name:?}, &[");
        for parts in list {
            code.push_str("&[");
            for p in parts {
                let _ = write!(
                    code,
                    "Part{{x:{},y:{},width:{},height:{},tile_offset:{},priority:{}}},",
                    p.x, p.y, p.width, p.height, p.tile_offset, p.priority
                );
            }
            code.push_str("],");
        }
        code.push_str("]),\n");
    }
    let _ = writeln!(code, "];\nstatic STATIC_BASE_OAM_DIMS: &[[u16; 2]] = &{dims:?};");
    fs::write(out_dir.join("static_object_subsprites.rs"), code).unwrap();
}

fn generate_static_footprints(assets_dir: &Path, out_dir: &Path) {
    let raw: BTreeMap<String, Vec<u8>> =
        serde_json::from_slice(&read_asset(assets_dir, "dex_footprints.json"))
            .expect("parse dex_footprints.json");
    let mut code = String::with_capacity(49152);
    code.push_str("static STATIC_FOOTPRINTS: &[(&str, [u8; 32])] = &[\n");
    for (sp, v) in &raw {
        let mut arr = [0u8; 32];
        let n = v.len().min(32);
        arr[..n].copy_from_slice(&v[..n]);
        let _ = writeln!(code, "    ({sp:?}, {arr:?}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_footprints.rs"), code).unwrap();
}

fn generate_static_dex_entries(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawEntry {
        #[serde(default)]
        category: String,
        #[serde(default)]
        desc: String,
        #[serde(default)]
        height: u16,
        #[serde(default)]
        weight: u16,
        #[serde(default)]
        pokemon_scale: u16,
        #[serde(default)]
        pokemon_offset: i16,
        #[serde(default)]
        trainer_scale: u16,
        #[serde(default)]
        trainer_offset: i16,
    }
    let raw: BTreeMap<String, RawEntry> =
        serde_json::from_slice(&read_asset(assets_dir, "pokedex_entries.json"))
            .expect("parse pokedex_entries.json");
    let mut code = String::with_capacity(98304);
    code.push_str(
        "struct StaticDexEntry {\n\
         \x20   species: &'static str,\n\
         \x20   category: &'static str,\n\
         \x20   desc: &'static str,\n\
         \x20   height: u16,\n\
         \x20   weight: u16,\n\
         \x20   pokemon_scale: u16,\n\
         \x20   pokemon_offset: i16,\n\
         \x20   trainer_scale: u16,\n\
         \x20   trainer_offset: i16,\n\
         }\n\
         static STATIC_DEX_ENTRIES: &[StaticDexEntry] = &[\n",
    );
    for (sp, e) in &raw {
        let _ = writeln!(
            code,
            "    StaticDexEntry {{ species: {sp:?}, category: {:?}, desc: {:?}, height: {}, weight: {}, pokemon_scale: {}, pokemon_offset: {}, trainer_scale: {}, trainer_offset: {} }},",
            e.category,
            e.desc,
            e.height,
            e.weight,
            e.pokemon_scale,
            e.pokemon_offset,
            e.trainer_scale,
            e.trainer_offset
        );
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_dex_entries.rs"), code).unwrap();
}

fn generate_static_growth(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawEvo {
        kind: String,
        param: String,
        to: String,
    }
    #[derive(Deserialize)]
    struct RawGrowth {
        learnsets: BTreeMap<String, Vec<(u8, String)>>,
        evolutions: BTreeMap<String, Vec<RawEvo>>,
        growth_rate: BTreeMap<String, String>,
    }
    let g: RawGrowth = serde_json::from_slice(&read_asset(assets_dir, "growth.json"))
        .expect("parse growth.json");
    let tmhm: BTreeMap<String, Vec<u8>> =
        serde_json::from_slice(&read_asset(assets_dir, "tmhm_learnsets.json"))
            .expect("parse tmhm_learnsets.json");

    let mut all_species = std::collections::BTreeSet::new();
    all_species.extend(g.learnsets.keys().cloned());
    all_species.extend(g.evolutions.keys().cloned());
    all_species.extend(g.growth_rate.keys().cloned());
    all_species.extend(tmhm.keys().cloned());

    let curve_id = |s: &str| -> u8 {
        match s {
            "GROWTH_FAST" => 0,
            "GROWTH_MEDIUM_SLOW" => 1,
            "GROWTH_SLOW" => 2,
            "GROWTH_ERRATIC" => 3,
            "GROWTH_FLUCTUATING" => 4,
            _ => 5,
        }
    };

    let mut code = String::with_capacity(131072);
    code.push_str(
        "struct StaticSpeciesGrowth {\n\
         \x20   species: &'static str,\n\
         \x20   curve: u8,\n\
         \x20   has_rate: bool,\n\
         \x20   learnset: &'static [(u8, &'static str)],\n\
         \x20   evolutions: &'static [(&'static str, &'static str, &'static str)],\n\
         \x20   tmhm_mask: u64,\n\
         }\n\
         static STATIC_GROWTH: &[StaticSpeciesGrowth] = &[\n",
    );
    for sp in &all_species {
        let rate_opt = g.growth_rate.get(sp).map(|s| curve_id(s));
        let has_rate = rate_opt.is_some();
        let c = rate_opt.unwrap_or(5);
        let mut mask = 0u64;
        if let Some(list) = tmhm.get(sp) {
            for &m in list {
                if m < 64 {
                    mask |= 1u64 << m;
                }
            }
        }
        let _ = write!(
            code,
            "    StaticSpeciesGrowth {{ species: {sp:?}, curve: {c}, has_rate: {has_rate}, learnset: &["
        );
        if let Some(ls) = g.learnsets.get(sp) {
            for (lv, mv) in ls {
                let _ = write!(code, "({lv},{mv:?}),");
            }
        }
        code.push_str("], evolutions: &[");
        if let Some(evos) = g.evolutions.get(sp) {
            for e in evos {
                let _ = write!(code, "({:?},{:?},{:?}),", e.kind, e.param, e.to);
            }
        }
        let _ = writeln!(code, "], tmhm_mask: {mask:#x} }},");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_growth.rs"), code).unwrap();
}

fn generate_static_icon_offsets(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct DexSp {
        name: String,
    }
    #[derive(Deserialize)]
    struct DexRaw {
        species: Vec<DexSp>,
    }
    let dex: DexRaw = serde_json::from_slice(&read_asset(assets_dir, "pokedex.json"))
        .expect("parse pokedex.json");
    let fronts: BTreeMap<String, usize> =
        serde_json::from_slice(&read_asset(assets_dir, "battle_fronts.json"))
            .expect("parse battle_fronts.json");
    let backs: BTreeMap<String, usize> =
        serde_json::from_slice(&read_asset(assets_dir, "battle_backs.json"))
            .expect("parse battle_backs.json");

    let mut icons_map: BTreeMap<String, usize> = BTreeMap::new();
    for (i, sp) in dex.species.iter().enumerate() {
        icons_map.entry(sp.name.clone()).or_insert(i * 8192);
    }
    let mut fronts_map: BTreeMap<String, usize> = BTreeMap::new();
    for (k, v) in fronts {
        fronts_map.insert(k.to_ascii_uppercase(), v);
    }
    let mut backs_map: BTreeMap<String, usize> = BTreeMap::new();
    for (k, v) in backs {
        backs_map.insert(k.to_ascii_uppercase(), v);
    }

    let mut code = String::with_capacity(49152);
    code.push_str("static STATIC_ICON_OFFSETS: &[(&str, usize)] = &[\n");
    for (k, v) in &icons_map {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_FRONT_OFFSETS: &[(&str, usize)] = &[\n");
    for (k, v) in &fronts_map {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_BACK_OFFSETS: &[(&str, usize)] = &[\n");
    for (k, v) in &backs_map {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_icon_offsets.rs"), code).unwrap();
}

fn norm_item_key(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_' && *c != ' ' && *c != '\'')
        .flat_map(|c| c.to_uppercase())
        .collect()
}

fn generate_static_items(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawItem {
        #[serde(default)]
        icon_source: Option<String>,
        #[serde(default)]
        icon: Option<String>,
        name: String,
        #[serde(default)]
        studio_retired: bool,
        #[serde(default)]
        behavior: Option<String>,
        #[serde(default)]
        display: String,
        #[serde(default)]
        price: u16,
        #[serde(default)]
        battle_usage: u8,
        #[serde(default)]
        item_type: Option<String>,
        #[serde(default)]
        field_use_func: Option<String>,
        #[serde(default)]
        heal: Option<u16>,
        #[serde(default)]
        ball_bonus: Option<u8>,
        #[serde(default)]
        cures: Option<String>,
        #[serde(default)]
        teach: Option<String>,
        #[serde(default)]
        pocket: Option<String>,
        #[serde(default)]
        importance: u8,
        #[serde(default)]
        description: String,
    }
    #[derive(Deserialize)]
    struct RawIconEntry {
        tiles: usize,
        pal: usize,
    }
    #[derive(Deserialize)]
    struct RawIconIndex {
        icons: BTreeMap<String, RawIconEntry>,
        items: BTreeMap<String, String>,
    }

    let items: Vec<RawItem> =
        serde_json::from_slice(&read_asset(assets_dir, "items.json")).expect("parse items.json");
    let icon_idx: RawIconIndex = serde_json::from_slice(&read_asset(assets_dir, "item_icons.json"))
        .expect("parse item_icons.json");

    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_norm: BTreeMap<String, usize> = BTreeMap::new();
    for (idx, it) in items.iter().enumerate() {
        by_name.entry(it.name.clone()).or_insert(idx);
        if !it.studio_retired {
            by_norm.entry(norm_item_key(&it.name)).or_insert(idx);
            if !it.display.is_empty() {
                by_norm.entry(norm_item_key(&it.display)).or_insert(idx);
            }
        }
    }

    let mut code = String::with_capacity(131072);
    code.push_str(
        "struct StaticItem {\n\
         \x20   icon_source: Option<&'static str>,\n\
         \x20   icon: Option<&'static str>,\n\
         \x20   name: &'static str,\n\
         \x20   studio_retired: bool,\n\
         \x20   behavior: Option<&'static str>,\n\
         \x20   display: &'static str,\n\
         \x20   price: u16,\n\
         \x20   battle_usage: u8,\n\
         \x20   item_type: Option<&'static str>,\n\
         \x20   field_use_func: Option<&'static str>,\n\
         \x20   heal: Option<u16>,\n\
         \x20   ball_bonus: Option<u8>,\n\
         \x20   cures: Option<&'static str>,\n\
         \x20   teach: Option<&'static str>,\n\
         \x20   pocket: Option<&'static str>,\n\
         \x20   importance: u8,\n\
         \x20   description: &'static str,\n\
         }\n",
    );
    let _ = writeln!(code, "const STATIC_ITEMS_COUNT: usize = {};", items.len());
    code.push_str("static STATIC_ITEMS: &[StaticItem] = &[\n");
    for it in &items {
        let _ = writeln!(
            code,
            "    StaticItem {{ icon_source: {}, icon: {}, name: {:?}, studio_retired: {}, behavior: {}, display: {:?}, price: {}, battle_usage: {}, item_type: {}, field_use_func: {}, heal: {:?}, ball_bonus: {:?}, cures: {}, teach: {}, pocket: {}, importance: {}, description: {:?} }},",
            fmt_opt_str(&it.icon_source),
            fmt_opt_str(&it.icon),
            it.name,
            it.studio_retired,
            fmt_opt_str(&it.behavior),
            it.display,
            it.price,
            it.battle_usage,
            fmt_opt_str(&it.item_type),
            fmt_opt_str(&it.field_use_func),
            it.heal,
            it.ball_bonus,
            fmt_opt_str(&it.cures),
            fmt_opt_str(&it.teach),
            fmt_opt_str(&it.pocket),
            it.importance,
            it.description
        );
    }
    code.push_str("];\nstatic STATIC_ITEM_BY_NAME: &[(&str, u16)] = &[\n");
    for (k, &v) in &by_name {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_ITEM_BY_NORM: &[(&str, u16)] = &[\n");
    for (k, &v) in &by_norm {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_ITEM_ICON_ENTRIES: &[(&str, usize, usize)] = &[\n");
    for (k, e) in &icon_idx.icons {
        let _ = writeln!(code, "    ({k:?}, {}, {}),", e.tiles, e.pal);
    }
    code.push_str("];\nstatic STATIC_ITEM_ICON_ITEMS: &[(&str, &str)] = &[\n");
    for (k, v) in &icon_idx.items {
        let _ = writeln!(code, "    ({k:?}, {v:?}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_items.rs"), code).unwrap();
}

fn generate_static_pokedex(assets_dir: &Path, out_dir: &Path) {
    fn def_egg_groups() -> [String; 2] {
        ["UNDISCOVERED".into(), "UNDISCOVERED".into()]
    }
    fn def_egg_cycles() -> u16 {
        120
    }
    fn def_genderless() -> u8 {
        255
    }
    fn def_friendship() -> u8 {
        70
    }
    fn def_true() -> bool {
        true
    }

    #[derive(Deserialize)]
    struct RawSp {
        name: String,
        #[serde(default)]
        studio_retired: bool,
        #[serde(default)]
        display: Option<String>,
        #[serde(default)]
        cry: Option<String>,
        #[serde(default)]
        front_sprite: Option<String>,
        #[serde(default)]
        back_sprite: Option<String>,
        #[serde(default)]
        icon_sprite: Option<String>,
        #[serde(default)]
        footprint_sprite: Option<String>,
        base_hp: u16,
        base_atk: u16,
        base_def: u16,
        base_speed: u16,
        base_spatk: u16,
        base_spdef: u16,
        #[serde(default)]
        types: Vec<String>,
        catch_rate: u8,
        exp_yield: u16,
        #[serde(default)]
        wild_held_items: [Option<String>; 2],
        #[serde(default)]
        flee_rate: u8,
        #[serde(default)]
        ev_yield: [u8; 6],
        #[serde(default)]
        abilities: Vec<String>,
        #[serde(default = "def_genderless")]
        gender_ratio: u8,
        #[serde(default = "def_friendship")]
        base_friendship: u8,
        #[serde(default)]
        tmhm: Option<[u32; 2]>,
        #[serde(default = "def_egg_groups")]
        egg_groups: [String; 2],
        #[serde(default = "def_egg_cycles")]
        egg_cycles: u16,
    }

    #[derive(Deserialize)]
    struct RawMv {
        name: String,
        #[serde(default)]
        display_name: Option<String>,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        studio_retired: bool,
        #[serde(default)]
        display: Option<String>,
        power: u8,
        move_type: String,
        type_id: u8,
        accuracy: u8,
        pp: u8,
        #[serde(default)]
        effect: String,
        #[serde(default)]
        secondary_effect_chance: u8,
        #[serde(default)]
        priority: i8,
        #[serde(default = "def_true")]
        protect_affected: bool,
        #[serde(default)]
        target_user: bool,
        #[serde(default)]
        makes_contact: bool,
        #[serde(default)]
        magic_coat: bool,
        #[serde(default)]
        snatch: bool,
        #[serde(default)]
        mirror_move: bool,
        #[serde(default)]
        kings_rock: bool,
        #[serde(default)]
        target: u8,
    }

    #[derive(Deserialize)]
    struct RawDex {
        #[serde(default)]
        types: BTreeMap<String, u8>,
        species: Vec<RawSp>,
        moves: Vec<RawMv>,
        #[serde(default)]
        tmhm_moves: Vec<String>,
    }

    let raw: RawDex = serde_json::from_slice(&read_asset(assets_dir, "pokedex.json"))
        .expect("parse pokedex.json");

    let mut sp_by_name: BTreeMap<String, usize> = BTreeMap::new();
    for (i, s) in raw.species.iter().enumerate() {
        sp_by_name.entry(s.name.clone()).or_insert(i);
    }
    let mut mv_by_name: BTreeMap<String, usize> = BTreeMap::new();
    for (i, m) in raw.moves.iter().enumerate() {
        mv_by_name.entry(m.name.clone()).or_insert(i);
    }

    let mut code = String::with_capacity(262_144);
    code.push_str(
        "struct StaticSpecies {\n\
         \x20   name: &'static str,\n\
         \x20   studio_retired: bool,\n\
         \x20   display: Option<&'static str>,\n\
         \x20   cry: Option<&'static str>,\n\
         \x20   front_sprite: Option<&'static str>,\n\
         \x20   back_sprite: Option<&'static str>,\n\
         \x20   icon_sprite: Option<&'static str>,\n\
         \x20   footprint_sprite: Option<&'static str>,\n\
         \x20   base_hp: u16,\n\
         \x20   base_atk: u16,\n\
         \x20   base_def: u16,\n\
         \x20   base_speed: u16,\n\
         \x20   base_spatk: u16,\n\
         \x20   base_spdef: u16,\n\
         \x20   types: &'static [&'static str],\n\
         \x20   catch_rate: u8,\n\
         \x20   exp_yield: u16,\n\
         \x20   wild_held_items: [Option<&'static str>; 2],\n\
         \x20   flee_rate: u8,\n\
         \x20   ev_yield: [u8; 6],\n\
         \x20   abilities: &'static [&'static str],\n\
         \x20   gender_ratio: u8,\n\
         \x20   base_friendship: u8,\n\
         \x20   tmhm: Option<[u32; 2]>,\n\
         \x20   egg_groups: [&'static str; 2],\n\
         \x20   egg_cycles: u16,\n\
         }\n\
         struct StaticMove {\n\
         \x20   name: &'static str,\n\
         \x20   display_name: Option<&'static str>,\n\
         \x20   description: Option<&'static str>,\n\
         \x20   studio_retired: bool,\n\
         \x20   display: Option<&'static str>,\n\
         \x20   power: u8,\n\
         \x20   move_type: &'static str,\n\
         \x20   type_id: u8,\n\
         \x20   accuracy: u8,\n\
         \x20   pp: u8,\n\
         \x20   effect: &'static str,\n\
         \x20   secondary_effect_chance: u8,\n\
         \x20   priority: i8,\n\
         \x20   protect_affected: bool,\n\
         \x20   target_user: bool,\n\
         \x20   makes_contact: bool,\n\
         \x20   magic_coat: bool,\n\
         \x20   snatch: bool,\n\
         \x20   mirror_move: bool,\n\
         \x20   kings_rock: bool,\n\
         \x20   target: u8,\n\
         }\n",
    );
    let _ = writeln!(code, "const STATIC_SPECIES_COUNT: usize = {};", raw.species.len());
    let _ = writeln!(code, "const STATIC_MOVES_COUNT: usize = {};", raw.moves.len());
    code.push_str("static STATIC_SPECIES: &[StaticSpecies] = &[\n");
    for s in &raw.species {
        let _ = write!(
            code,
            "    StaticSpecies {{ name: {:?}, studio_retired: {}, display: {}, cry: {}, front_sprite: {}, back_sprite: {}, icon_sprite: {}, footprint_sprite: {}, base_hp: {}, base_atk: {}, base_def: {}, base_speed: {}, base_spatk: {}, base_spdef: {}, types: &[",
            s.name,
            s.studio_retired,
            fmt_opt_str(&s.display),
            fmt_opt_str(&s.cry),
            fmt_opt_str(&s.front_sprite),
            fmt_opt_str(&s.back_sprite),
            fmt_opt_str(&s.icon_sprite),
            fmt_opt_str(&s.footprint_sprite),
            s.base_hp,
            s.base_atk,
            s.base_def,
            s.base_speed,
            s.base_spatk,
            s.base_spdef,
        );
        for t in &s.types {
            let _ = write!(code, "{t:?},");
        }
        let _ = write!(
            code,
            "], catch_rate: {}, exp_yield: {}, wild_held_items: [{}, {}], flee_rate: {}, ev_yield: {:?}, abilities: &[",
            s.catch_rate,
            s.exp_yield,
            fmt_opt_str(&s.wild_held_items[0]),
            fmt_opt_str(&s.wild_held_items[1]),
            s.flee_rate,
            s.ev_yield,
        );
        for a in &s.abilities {
            let _ = write!(code, "{a:?},");
        }
        let _ = writeln!(
            code,
            "], gender_ratio: {}, base_friendship: {}, tmhm: {:?}, egg_groups: [{:?}, {:?}], egg_cycles: {} }},",
            s.gender_ratio,
            s.base_friendship,
            s.tmhm,
            s.egg_groups[0],
            s.egg_groups[1],
            s.egg_cycles,
        );
    }
    code.push_str("];\nstatic STATIC_SPECIES_BY_NAME: &[(&str, u16)] = &[\n");
    for (k, &v) in &sp_by_name {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_MOVES: &[StaticMove] = &[\n");
    for m in &raw.moves {
        let _ = writeln!(
            code,
            "    StaticMove {{ name: {:?}, display_name: {}, description: {}, studio_retired: {}, display: {}, power: {}, move_type: {:?}, type_id: {}, accuracy: {}, pp: {}, effect: {:?}, secondary_effect_chance: {}, priority: {}, protect_affected: {}, target_user: {}, makes_contact: {}, magic_coat: {}, snatch: {}, mirror_move: {}, kings_rock: {}, target: {} }},",
            m.name,
            fmt_opt_str(&m.display_name),
            fmt_opt_str(&m.description),
            m.studio_retired,
            fmt_opt_str(&m.display),
            m.power,
            m.move_type,
            m.type_id,
            m.accuracy,
            m.pp,
            m.effect,
            m.secondary_effect_chance,
            m.priority,
            m.protect_affected,
            m.target_user,
            m.makes_contact,
            m.magic_coat,
            m.snatch,
            m.mirror_move,
            m.kings_rock,
            m.target,
        );
    }
    code.push_str("];\nstatic STATIC_MOVES_BY_NAME: &[(&str, u16)] = &[\n");
    for (k, &v) in &mv_by_name {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_TYPES: &[(&str, u8)] = &[\n");
    for (k, &v) in &raw.types {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\nstatic STATIC_TMHM_MOVES: &[&str] = &[\n");
    for m in &raw.tmhm_moves {
        let _ = writeln!(code, "    {m:?},");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_pokedex.rs"), code).unwrap();
}

fn generate_static_encounters(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawWild {
        species: String,
        min_level: u8,
        max_level: u8,
    }
    #[derive(Deserialize)]
    struct RawLand {
        rate: u16,
        mons: Vec<RawWild>,
    }
    #[derive(Deserialize)]
    struct RawMap {
        rate: u16,
        #[serde(default)]
        mons: Vec<RawWild>,
        #[serde(default)]
        water: Option<RawLand>,
        #[serde(default)]
        fishing: Option<RawLand>,
        #[serde(default)]
        rock_smash: Option<RawLand>,
    }
    #[derive(Deserialize)]
    struct RawEnc {
        land_slot_weights: Option<Vec<u8>>,
        water_slot_weights: Vec<u8>,
        rock_smash_slot_weights: Vec<u8>,
        #[serde(default)]
        fishing_slot_rates: Option<Vec<u8>>,
        #[serde(default)]
        fishing_groups: Option<BTreeMap<String, Vec<u8>>>,
        maps: BTreeMap<String, RawMap>,
        #[serde(default)]
        altering_cave_sets: Vec<RawMap>,
    }

    let f: RawEnc = serde_json::from_slice(&read_asset(assets_dir, "encounters.json"))
        .expect("parse encounters.json");

    let fmt_wilds = |mons: &[RawWild], out: &mut String| {
        out.push_str("&[");
        for m in mons {
            let _ = write!(
                out,
                "StaticWildMon{{species:{:?},min_level:{},max_level:{}}},",
                m.species, m.min_level, m.max_level
            );
        }
        out.push(']');
    };
    let fmt_land = |land: &Option<RawLand>, out: &mut String| match land {
        None => out.push_str("None"),
        Some(l) => {
            let _ = write!(out, "Some(StaticLandMons{{rate:{},mons:", l.rate);
            fmt_wilds(&l.mons, out);
            out.push_str("})");
        }
    };
    let fmt_map = |m: &RawMap, out: &mut String| {
        let _ = write!(out, "StaticMapTable{{rate:{},mons:", m.rate);
        fmt_wilds(&m.mons, out);
        out.push_str(",water:");
        fmt_land(&m.water, out);
        out.push_str(",fishing:");
        fmt_land(&m.fishing, out);
        out.push_str(",rock_smash:");
        fmt_land(&m.rock_smash, out);
        out.push('}');
    };

    let mut code = String::with_capacity(131072);
    code.push_str(
        "#[derive(Clone, Copy)]\n\
         struct StaticWildMon {\n\
         \x20   species: &'static str,\n\
         \x20   min_level: u8,\n\
         \x20   max_level: u8,\n\
         }\n\
         #[derive(Clone, Copy)]\n\
         struct StaticLandMons {\n\
         \x20   rate: u16,\n\
         \x20   mons: &'static [StaticWildMon],\n\
         }\n\
         #[derive(Clone, Copy)]\n\
         struct StaticMapTable {\n\
         \x20   rate: u16,\n\
         \x20   mons: &'static [StaticWildMon],\n\
         \x20   water: Option<StaticLandMons>,\n\
         \x20   fishing: Option<StaticLandMons>,\n\
         \x20   rock_smash: Option<StaticLandMons>,\n\
         }\n",
    );
    let _ = writeln!(code, "const STATIC_ENCOUNTER_MAP_COUNT: usize = {};", f.maps.len());
    let _ = writeln!(
        code,
        "const STATIC_ALTERING_CAVE_COUNT: usize = {};",
        f.altering_cave_sets.len()
    );
    code.push_str("static STATIC_ENCOUNTER_MAPS: &[(&str, StaticMapTable)] = &[\n");
    for (name, m) in &f.maps {
        let _ = write!(code, "    ({name:?}, ");
        fmt_map(m, &mut code);
        code.push_str("),\n");
    }
    code.push_str("];\nstatic STATIC_ALTERING_CAVE: &[StaticMapTable] = &[\n");
    for m in &f.altering_cave_sets {
        code.push_str("    ");
        fmt_map(m, &mut code);
        code.push_str(",\n");
    }
    let land_w = f.land_slot_weights.unwrap_or_default();
    let fish_r = f.fishing_slot_rates.unwrap_or_default();
    let _ = writeln!(code, "];\nstatic STATIC_LAND_WEIGHTS: &[u8] = &{land_w:?};");
    let _ = writeln!(
        code,
        "static STATIC_WATER_WEIGHTS: &[u8] = &{:?};",
        f.water_slot_weights
    );
    let _ = writeln!(
        code,
        "static STATIC_ROCK_SMASH_WEIGHTS: &[u8] = &{:?};",
        f.rock_smash_slot_weights
    );
    let _ = writeln!(code, "static STATIC_FISHING_RATES: &[u8] = &{fish_r:?};");
    code.push_str("static STATIC_FISHING_GROUPS: &[(&str, &[u8])] = &[\n");
    if let Some(groups) = &f.fishing_groups {
        for (rod, slots) in groups {
            let _ = writeln!(code, "    ({rod:?}, &{slots:?}),");
        }
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_encounters.rs"), code).unwrap();
}

fn generate_static_trainers(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawTMon {
        level: u8,
        species: String,
        #[serde(default)]
        moves: Vec<String>,
        #[serde(default)]
        iv: u8,
        #[serde(default)]
        held_item: Option<String>,
    }
    #[derive(Deserialize)]
    struct RawTr {
        #[serde(default)]
        studio_retired: bool,
        id: String,
        name: String,
        class: String,
        #[serde(default)]
        class_display: String,
        #[serde(default)]
        pic: Option<String>,
        #[serde(default)]
        money_mult: u8,
        party: Vec<RawTMon>,
        #[serde(default)]
        ai_flags: u8,
        #[serde(default)]
        items: Vec<String>,
        #[serde(default)]
        double_battle: bool,
        #[serde(default)]
        female: bool,
    }
    let trainers: Vec<RawTr> =
        serde_json::from_slice(&read_asset(assets_dir, "trainers.json"))
            .expect("parse trainers.json");
    let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
    for (i, t) in trainers.iter().enumerate() {
        by_id.entry(t.id.clone()).or_insert(i);
    }

    let mut code = String::with_capacity(262_144);
    code.push_str(
        "#[derive(Clone, Copy)]\n\
         struct StaticTrainerMon {\n\
         \x20   level: u8,\n\
         \x20   species: &'static str,\n\
         \x20   moves: &'static [&'static str],\n\
         \x20   iv: u8,\n\
         \x20   held_item: Option<&'static str>,\n\
         }\n\
         #[derive(Clone, Copy)]\n\
         struct StaticTrainer {\n\
         \x20   studio_retired: bool,\n\
         \x20   id: &'static str,\n\
         \x20   name: &'static str,\n\
         \x20   class: &'static str,\n\
         \x20   class_display: &'static str,\n\
         \x20   pic: Option<&'static str>,\n\
         \x20   money_mult: u8,\n\
         \x20   party: &'static [StaticTrainerMon],\n\
         \x20   ai_flags: u8,\n\
         \x20   items: &'static [&'static str],\n\
         \x20   double_battle: bool,\n\
         \x20   female: bool,\n\
         }\n",
    );
    let _ = writeln!(code, "const STATIC_TRAINERS_COUNT: usize = {};", trainers.len());
    code.push_str("static STATIC_TRAINERS: &[StaticTrainer] = &[\n");
    for t in &trainers {
        let _ = write!(
            code,
            "    StaticTrainer {{ studio_retired: {}, id: {:?}, name: {:?}, class: {:?}, class_display: {:?}, pic: {}, money_mult: {}, party: &[",
            t.studio_retired,
            t.id,
            t.name,
            t.class,
            t.class_display,
            fmt_opt_str(&t.pic),
            t.money_mult,
        );
        for pm in &t.party {
            let _ = write!(
                code,
                "StaticTrainerMon{{level:{},species:{:?},moves:&[",
                pm.level, pm.species
            );
            for mv in &pm.moves {
                let _ = write!(code, "{mv:?},");
            }
            let _ = write!(code, "],iv:{},held_item:{}}},", pm.iv, fmt_opt_str(&pm.held_item));
        }
        code.push_str("], ai_flags: ");
        let _ = write!(code, "{}, items: &[", t.ai_flags);
        for it in &t.items {
            let _ = write!(code, "{it:?},");
        }
        let _ = writeln!(
            code,
            "], double_battle: {}, female: {} }},",
            t.double_battle, t.female
        );
    }
    code.push_str("];\nstatic STATIC_TRAINERS_BY_ID: &[(&str, u16)] = &[\n");
    for (k, &v) in &by_id {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_trainers.rs"), code).unwrap();
}

fn generate_static_map_headers(manifest_dir: &Path, assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct IdxMap {
        name: String,
        map_id: String,
        #[serde(rename = "map_type")]
        ty: String,
        battle_scene: Option<String>,
        music: Option<String>,
        allow_running: Option<bool>,
        allow_cycling: Option<bool>,
        allow_escaping: Option<bool>,
        floor_number: i8,
        weather: String,
    }
    #[derive(Deserialize)]
    struct Idx {
        maps: Vec<IdxMap>,
    }
    let idx: Idx = serde_json::from_slice(&read_asset(assets_dir, "maps/index.json"))
        .expect("parse maps/index.json");

    let mut by_name: BTreeMap<&str, &IdxMap> = BTreeMap::new();
    let mut by_map_id: BTreeMap<&str, &str> = BTreeMap::new();
    for m in &idx.maps {
        by_name.insert(m.name.as_str(), m);
        by_map_id.insert(m.map_id.as_str(), m.name.as_str());
    }

    // Also precompile deduplicated static Metatile slices from `src/maps_gen.rs`
    // so `GameMap::from_files` allocates ZERO heap for `primary_metatiles` and
    // `secondary_metatiles` across all 480+ native maps!
    let maps_gen_path = manifest_dir.join("src/maps_gen.rs");
    println!("cargo:rerun-if-changed={}", maps_gen_path.display());
    let maps_gen_src = fs::read_to_string(&maps_gen_path).expect("read src/maps_gen.rs");
    let mut blob_paths: HashMap<String, String> = HashMap::new();
    for line in maps_gen_src.lines() {
        if let Some(rest) = line.strip_prefix("const MAP_BLOB_") {
            if let Some((num_part, inc_part)) = rest.split_once(": &[u8] = include_bytes!(\"../../../assets/") {
                if let Some((rel, _)) = inc_part.split_once("\")") {
                    blob_paths.insert(format!("MAP_BLOB_{num_part}"), rel.to_string());
                }
            }
        }
    }

    let mut metatile_sets: Vec<Vec<([u16; 8], u32)>> = Vec::new();
    let mut set_dedup: HashMap<(String, String), usize> = HashMap::new();
    let mut map_mt_bindings: BTreeMap<String, (usize, usize)> = BTreeMap::new();

    let (_, entries_section) = maps_gen_src
        .split_once("pub static MAP_ASSETS:")
        .expect("MAP_ASSETS in maps_gen.rs");
    for block in entries_section.split("MapFiles {").skip(1) {
        let Some((body, _)) = block.split_once('}') else { continue };
        let mut map_name = "";
        let mut mt_p = "";
        let mut mt_s = "";
        let mut at_p = "";
        let mut at_s = "";
        for line in body.lines() {
            let line = line.trim().trim_end_matches(',');
            if let Some(r) = line.strip_prefix("name: \"") {
                map_name = r.trim_end_matches('"');
            } else if let Some(r) = line.strip_prefix("metatiles_primary: ") {
                mt_p = r.trim();
            } else if let Some(r) = line.strip_prefix("metatiles_secondary: ") {
                mt_s = r.trim();
            } else if let Some(r) = line.strip_prefix("attributes_primary: ") {
                at_p = r.trim();
            } else if let Some(r) = line.strip_prefix("attributes_secondary: ") {
                at_s = r.trim();
            }
        }
        if map_name.is_empty() {
            continue;
        }
        let mut intern_mt = |mt_sym: &str, at_sym: &str| -> usize {
            let key = (mt_sym.to_string(), at_sym.to_string());
            if let Some(&existing) = set_dedup.get(&key) {
                return existing;
            }
            let mt_rel = &blob_paths[mt_sym];
            let at_rel = &blob_paths[at_sym];
            let mt_raw = fs::read(assets_dir.join(mt_rel)).expect("read metatiles bin");
            let at_raw = fs::read(assets_dir.join(at_rel)).expect("read attributes bin");
            let mut decoded = Vec::with_capacity(mt_raw.len() / 16);
            for (mc, ac) in mt_raw.chunks_exact(16).zip(at_raw.chunks_exact(4)) {
                let mut e = [0u16; 8];
                for i in 0..8 {
                    e[i] = u16::from_le_bytes([mc[2 * i], mc[2 * i + 1]]);
                }
                let attr = u32::from_le_bytes([ac[0], ac[1], ac[2], ac[3]]);
                decoded.push((e, attr));
            }
            let idx = metatile_sets.len();
            metatile_sets.push(decoded);
            set_dedup.insert(key, idx);
            idx
        };
        let pidx = intern_mt(mt_p, at_p);
        let sidx = intern_mt(mt_s, at_s);
        map_mt_bindings.insert(map_name.to_string(), (pidx, sidx));
    }

    let mut code = String::with_capacity(524_288);
    code.push_str(
        "type StaticMapHeaderRow = (&'static str, &'static str, &'static str, Option<bool>, Option<bool>, Option<bool>, i8, &'static str);\n\
         static STATIC_MAP_HEADERS: &[(&str, StaticMapHeaderRow)] = &[\n",
    );
    for (name, m) in &by_name {
        let bs = m.battle_scene.as_deref().unwrap_or("MAP_BATTLE_SCENE_NORMAL");
        let mu = m.music.as_deref().unwrap_or("MUS_NONE");
        let _ = writeln!(
            code,
            "    ({name:?}, ({:?}, {bs:?}, {mu:?}, {}, {}, {}, {}, {:?})),",
            m.ty,
            fmt_opt_bool(m.allow_running),
            fmt_opt_bool(m.allow_cycling),
            fmt_opt_bool(m.allow_escaping),
            m.floor_number,
            m.weather
        );
    }
    code.push_str("];\nstatic STATIC_MAP_ID_LOOKUP: &[(&str, &str)] = &[\n");
    for (mid, name) in &by_map_id {
        let _ = writeln!(code, "    ({mid:?}, {name:?}),");
    }
    code.push_str("];\nstatic STATIC_METATILE_SETS: &[&[Metatile]] = &[\n");
    for set in &metatile_sets {
        code.push_str("    &[");
        for (entries, a) in set {
            let layer = match (a >> 29) & 0x3 {
                1 => "LayerType::Covered",
                2 => "LayerType::Split",
                _ => "LayerType::Normal",
            };
            let behavior = (a & 0x1FF) as u16;
            let encounter = ((a >> 24) & 0x7) as u8;
            let _ = write!(
                code,
                "Metatile{{entries:{entries:?},attributes:{a},layer:{layer},behavior:{behavior},encounter:{encounter}}},",
            );
        }
        code.push_str("],\n");
    }
    code.push_str("];\nstatic STATIC_MAP_METATILE_BINDINGS: &[(&str, u16, u16)] = &[\n");
    for (name, &(pidx, sidx)) in &map_mt_bindings {
        let _ = writeln!(code, "    ({name:?}, {pidx}, {sidx}),");
    }
    code.push_str("];\n");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("none") {
        #[derive(Deserialize)]
        struct RawWarp {
            x: i32,
            y: i32,
            #[serde(default)]
            elevation: u8,
            #[serde(default)]
            dest_map_name: Option<String>,
            dest_warp_id: usize,
        }
        #[derive(Deserialize)]
        struct RawObj {
            #[serde(default)]
            local_id: Option<String>,
            #[serde(default)]
            object_id: Option<u16>,
            graphics_id: String,
            x: i32,
            y: i32,
            #[serde(default)]
            elevation: u8,
            #[serde(default)]
            movement_type: String,
            #[serde(default)]
            movement_range_x: u8,
            #[serde(default)]
            movement_range_y: u8,
            #[serde(default)]
            script: String,
            #[serde(default)]
            text: Option<String>,
            #[serde(default)]
            trainer_id: Option<String>,
            #[serde(default)]
            trainer_type: String,
            #[serde(default, rename = "trainer_sight_or_berry_tree_id")]
            trainer_sight: String,
            #[serde(default)]
            item: Option<String>,
            #[serde(default)]
            mart_label: Option<String>,
            #[serde(default)]
            prize_counter: Option<String>,
            #[serde(default)]
            flag: Option<serde_json::Value>,
        }
        #[derive(Deserialize)]
        struct RawCoord {
            #[serde(default, rename = "type")]
            kind: String,
            x: i32,
            y: i32,
            #[serde(default)]
            elevation: i32,
            #[serde(default)]
            var: String,
            #[serde(default)]
            var_value: String,
            #[serde(default)]
            script: Option<String>,
        }
        #[derive(Deserialize)]
        struct RawBg {
            #[serde(default, rename = "type")]
            kind: String,
            x: i32,
            y: i32,
            #[serde(default)]
            elevation: i32,
            #[serde(default)]
            player_facing_dir: String,
            #[serde(default)]
            script: String,
            #[serde(default)]
            text: Option<String>,
            #[serde(default)]
            item: Option<String>,
            #[serde(default)]
            flag: Option<String>,
            #[serde(default)]
            quantity: u32,
            #[serde(default)]
            underfoot: bool,
        }
        #[derive(Deserialize)]
        struct RawConn {
            direction: String,
            offset: i32,
            #[serde(default)]
            map_name: Option<String>,
        }
        #[derive(Deserialize)]
        struct RawMapEvents {
            #[serde(default)]
            warps: Vec<RawWarp>,
            #[serde(default)]
            objects: Vec<RawObj>,
            #[serde(default)]
            coord_events: Vec<RawCoord>,
            #[serde(default)]
            bg_events: Vec<RawBg>,
            #[serde(default)]
            connections: Vec<RawConn>,
            #[serde(default)]
            mart: Vec<String>,
            #[serde(default)]
            marts: BTreeMap<String, Vec<String>>,
        }

        let mut tile_pool = BytePool::new();
        let mut blob_pool = BytePool::new();
        let mut ev_str_pool = StrPool::new();
        let mut gba_gen = String::with_capacity(524_288);
        let tile_bin_path = out_dir.join("static_gba_map_tiles.bin");
        let blob_bin_path = out_dir.join("static_gba_map_blobs.bin");
        let ev_str_path = out_dir.join("static_gba_map_events_strs.txt");

        let pack_str = |pool: &mut StrPool, s: &str| -> u32 {
            if s.is_empty() {
                return 0;
            }
            let (off, len) = pool.intern(s);
            assert!(off < (1 << 20) && len < (1 << 12), "event string span overflow: off={off} len={len}");
            (off << 12) | len
        };
        let pack_opt = |pool: &mut StrPool, opt: Option<&str>| -> u32 {
            match opt {
                None => u32::MAX,
                Some(s) => pack_str(pool, s),
            }
        };

        let _ = writeln!(
            gba_gen,
            "static GBA_MAP_TILES_BLOB: &[u8] = include_bytes!({:?});",
            tile_bin_path.to_str().unwrap()
        );
        let _ = writeln!(
            gba_gen,
            "static GBA_MAP_BLOBS: &[u8] = include_bytes!({:?});",
            blob_bin_path.to_str().unwrap()
        );
        let _ = writeln!(
            gba_gen,
            "static GBA_MAP_EVENTS_STR_POOL: &str = include_str!({:?});",
            ev_str_path.to_str().unwrap()
        );
        gba_gen.push_str(
            "const fn bslice(o: usize, l: usize) -> &'static [u8] {\n\
             \x20   unsafe { core::slice::from_raw_parts(GBA_MAP_BLOBS.as_ptr().add(o), l) }\n\
             }\n",
        );
        gba_gen.push_str(
            "pub struct MapFiles {\n\
             \x20   pub name: &'static str,\n\
             \x20   pub width: usize,\n\
             \x20   pub height: usize,\n\
             \x20   pub border_width: usize,\n\
             \x20   pub border_height: usize,\n\
             \x20   pub tiles: &'static [u8],\n\
             \x20   pub palettes: &'static [u8],\n\
             \x20   pub metatiles_primary: &'static [u8],\n\
             \x20   pub metatiles_secondary: &'static [u8],\n\
             \x20   pub attributes_primary: &'static [u8],\n\
             \x20   pub attributes_secondary: &'static [u8],\n\
             \x20   pub map: &'static [u8],\n\
             \x20   pub border: &'static [u8],\n\
             \x20   pub events: &'static str,\n\
             \x20   pub show_map_name: bool,\n\
             \x20   pub primary_tileset: &'static str,\n\
             \x20   pub secondary_tileset: &'static str,\n\
             }\n\
             pub static MAP_ASSETS: &[MapFiles] = &[\n",
        );

        let mut split_bindings: BTreeMap<String, ((u32, u32), (u32, u32))> = BTreeMap::new();
        let mut all_warps: Vec<(i16, i16, u8, u16, u32)> = Vec::new();
        let mut all_objs: Vec<(u32, i32, u32, i16, i16, u8, u32, u8, u8, u32, u32, u32, u32, u32, u32, u32, u32, u32)> = Vec::new();
        let mut all_coords: Vec<(u32, i16, i16, i16, u32, u32, u32)> = Vec::new();
        let mut all_bgs: Vec<(u32, i16, i16, i16, u32, u32, u32, u32, u32, u32, bool)> = Vec::new();
        let mut all_conns: Vec<(u8, i16, u32)> = Vec::new();
        let mut all_mart_items: Vec<u32> = Vec::new();
        let mut all_marts_entries: Vec<(u32, u16, u16)> = Vec::new();
        let mut map_ev_headers: BTreeMap<String, (u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16)> = BTreeMap::new();

        for block in entries_section.split("MapFiles {").skip(1) {
            let Some((body, _)) = block.split_once('}') else { continue };
            let mut m_name = "";
            let mut m_w = 0usize;
            let mut m_h = 0usize;
            let mut m_bw = 0usize;
            let mut m_bh = 0usize;
            let mut s_tiles = "";
            let mut s_pal = "";
            let mut s_map = "";
            let mut s_border = "";
            let mut s_events_rel = "";
            let mut s_show = false;
            let mut s_pri_ts = "";
            let mut s_sec_ts = "";

            for line in body.lines() {
                let line = line.trim().trim_end_matches(',');
                if let Some(r) = line.strip_prefix("name: \"") {
                    m_name = r.trim_end_matches('"');
                } else if let Some(r) = line.strip_prefix("width: ") {
                    m_w = r.trim().parse().unwrap();
                } else if let Some(r) = line.strip_prefix("height: ") {
                    m_h = r.trim().parse().unwrap();
                } else if let Some(r) = line.strip_prefix("border_width: ") {
                    m_bw = r.trim().parse().unwrap();
                } else if let Some(r) = line.strip_prefix("border_height: ") {
                    m_bh = r.trim().parse().unwrap();
                } else if let Some(r) = line.strip_prefix("tiles: ") {
                    s_tiles = r.trim();
                } else if let Some(r) = line.strip_prefix("palettes: ") {
                    s_pal = r.trim();
                } else if let Some(r) = line.strip_prefix("map: ") {
                    s_map = r.trim();
                } else if let Some(r) = line.strip_prefix("border: ") {
                    s_border = r.trim();
                } else if let Some(r) = line.strip_prefix("events: include_str!(\"../../../assets/") {
                    s_events_rel = r.trim_end_matches("\")");
                } else if let Some(r) = line.strip_prefix("show_map_name: ") {
                    s_show = r.trim() == "true";
                } else if let Some(r) = line.strip_prefix("primary_tileset: \"") {
                    s_pri_ts = r.trim_end_matches('"');
                } else if let Some(r) = line.strip_prefix("secondary_tileset: \"") {
                    s_sec_ts = r.trim_end_matches('"');
                }
            }
            if m_name.is_empty() {
                continue;
            }
            let tiles_raw = fs::read(assets_dir.join(&blob_paths[s_tiles])).expect("read tiles.bin");
            let pri_cut = tiles_raw.len().min(640 * 64);
            let pri_span = tile_pool.intern(&tiles_raw[..pri_cut]);
            let sec_span = tile_pool.intern(&tiles_raw[pri_cut..]);
            split_bindings.insert(m_name.to_string(), (pri_span, sec_span));

            let pal_raw = fs::read(assets_dir.join(&blob_paths[s_pal])).expect("read palettes.bin");
            let map_raw = fs::read(assets_dir.join(&blob_paths[s_map])).expect("read map.bin");
            let brd_raw = fs::read(assets_dir.join(&blob_paths[s_border])).expect("read border.bin");
            let (pal_o, pal_l) = blob_pool.intern(&pal_raw);
            let (map_o, map_l) = blob_pool.intern(&map_raw);
            let (brd_o, brd_l) = blob_pool.intern(&brd_raw);

            let ev_src = fs::read_to_string(assets_dir.join(s_events_rel)).expect("read events.json");
            let ev: RawMapEvents = serde_json::from_str(&ev_src).expect("parse events.json");

            let w0 = u16::try_from(all_warps.len()).unwrap();
            for w in &ev.warps {
                all_warps.push((
                    i16::try_from(w.x).unwrap(),
                    i16::try_from(w.y).unwrap(),
                    w.elevation,
                    u16::try_from(w.dest_warp_id).unwrap(),
                    pack_opt(&mut ev_str_pool, w.dest_map_name.as_deref()),
                ));
            }
            let wl = u16::try_from(ev.warps.len()).unwrap();

            let o0 = u16::try_from(all_objs.len()).unwrap();
            for o in &ev.objects {
                let flag_str = o.flag.as_ref().and_then(|v| match v {
                    serde_json::Value::String(s) if s != "0" => Some(s.as_str()),
                    _ => None,
                });
                all_objs.push((
                    pack_opt(&mut ev_str_pool, o.local_id.as_deref()),
                    o.object_id.map_or(-1i32, i32::from),
                    pack_str(&mut ev_str_pool, &o.graphics_id),
                    i16::try_from(o.x).unwrap(),
                    i16::try_from(o.y).unwrap(),
                    o.elevation,
                    pack_str(&mut ev_str_pool, &o.movement_type),
                    o.movement_range_x,
                    o.movement_range_y,
                    pack_str(&mut ev_str_pool, &o.script),
                    pack_opt(&mut ev_str_pool, o.text.as_deref()),
                    pack_opt(&mut ev_str_pool, o.trainer_id.as_deref()),
                    pack_str(&mut ev_str_pool, &o.trainer_type),
                    pack_str(&mut ev_str_pool, &o.trainer_sight),
                    pack_opt(&mut ev_str_pool, o.item.as_deref()),
                    pack_opt(&mut ev_str_pool, o.mart_label.as_deref()),
                    pack_opt(&mut ev_str_pool, o.prize_counter.as_deref()),
                    pack_opt(&mut ev_str_pool, flag_str),
                ));
            }
            let ol = u16::try_from(ev.objects.len()).unwrap();

            let c0 = u16::try_from(all_coords.len()).unwrap();
            for c in &ev.coord_events {
                all_coords.push((
                    pack_str(&mut ev_str_pool, &c.kind),
                    i16::try_from(c.x).unwrap(),
                    i16::try_from(c.y).unwrap(),
                    i16::try_from(c.elevation).unwrap(),
                    pack_str(&mut ev_str_pool, &c.var),
                    pack_str(&mut ev_str_pool, &c.var_value),
                    pack_opt(&mut ev_str_pool, c.script.as_deref()),
                ));
            }
            let cl = u16::try_from(ev.coord_events.len()).unwrap();

            let b0 = u16::try_from(all_bgs.len()).unwrap();
            for b in &ev.bg_events {
                all_bgs.push((
                    pack_str(&mut ev_str_pool, &b.kind),
                    i16::try_from(b.x).unwrap(),
                    i16::try_from(b.y).unwrap(),
                    i16::try_from(b.elevation).unwrap(),
                    pack_str(&mut ev_str_pool, &b.player_facing_dir),
                    pack_str(&mut ev_str_pool, &b.script),
                    pack_opt(&mut ev_str_pool, b.text.as_deref()),
                    pack_opt(&mut ev_str_pool, b.item.as_deref()),
                    pack_opt(&mut ev_str_pool, b.flag.as_deref()),
                    b.quantity,
                    b.underfoot,
                ));
            }
            let bl = u16::try_from(ev.bg_events.len()).unwrap();

            let cn0 = u16::try_from(all_conns.len()).unwrap();
            for cn in &ev.connections {
                let dir_code = match cn.direction.as_str() {
                    "up" => 0u8,
                    "down" => 1u8,
                    "left" => 2u8,
                    "right" => 3u8,
                    other => panic!("unknown connection dir {other}"),
                };
                all_conns.push((
                    dir_code,
                    i16::try_from(cn.offset).unwrap(),
                    pack_opt(&mut ev_str_pool, cn.map_name.as_deref()),
                ));
            }
            let cnl = u16::try_from(ev.connections.len()).unwrap();

            let m0 = u16::try_from(all_mart_items.len()).unwrap();
            for item in &ev.mart {
                all_mart_items.push(pack_str(&mut ev_str_pool, item));
            }
            let ml = u16::try_from(ev.mart.len()).unwrap();

            let me0 = u16::try_from(all_marts_entries.len()).unwrap();
            for (label, items) in &ev.marts {
                let mi0 = u16::try_from(all_mart_items.len()).unwrap();
                for item in items {
                    all_mart_items.push(pack_str(&mut ev_str_pool, item));
                }
                let mil = u16::try_from(items.len()).unwrap();
                all_marts_entries.push((pack_str(&mut ev_str_pool, label), mi0, mil));
            }
            let mel = u16::try_from(ev.marts.len()).unwrap();

            map_ev_headers.insert(
                m_name.to_string(),
                (w0, wl, o0, ol, c0, cl, b0, bl, cn0, cnl, m0, ml, me0, mel),
            );

            let _ = writeln!(
                gba_gen,
                "    MapFiles {{ name: {m_name:?}, width: {m_w}, height: {m_h}, border_width: {m_bw}, border_height: {m_bh}, tiles: &[], palettes: bslice({pal_o}, {pal_l}), metatiles_primary: &[], metatiles_secondary: &[], attributes_primary: &[], attributes_secondary: &[], map: bslice({map_o}, {map_l}), border: bslice({brd_o}, {brd_l}), events: {m_name:?}, show_map_name: {s_show}, primary_tileset: {s_pri_ts:?}, secondary_tileset: {s_sec_ts:?} }},",
            );
        }
        gba_gen.push_str("];\n");
        gba_gen.push_str("pub(crate) static GBA_SPLIT_TILE_BINDINGS: &[(&str, u32, u32, u32, u32)] = &[\n");
        for (nm, &((po, pl), (so, sl))) in &split_bindings {
            let _ = writeln!(gba_gen, "    ({nm:?}, {po}, {pl}, {so}, {sl}),");
        }
        gba_gen.push_str("];\n");
        gba_gen.push_str(
            "pub(crate) fn gba_split_tiles_for(name: &str) -> Option<(&'static [u8], &'static [u8])> {\n\
             \x20   let i = GBA_SPLIT_TILE_BINDINGS.binary_search_by_key(&name, |&(k, ..)| k).ok()?;\n\
             \x20   let (_, po, pl, so, sl) = GBA_SPLIT_TILE_BINDINGS[i];\n\
             \x20   Some((&GBA_MAP_TILES_BLOB[po as usize..(po + pl) as usize], &GBA_MAP_TILES_BLOB[so as usize..(so + sl) as usize]))\n\
             }\n",
        );

        gba_gen.push_str("static GBA_EV_WARPS: &[(i16, i16, u8, u16, u32)] = &[\n");
        for r in &all_warps {
            let _ = writeln!(gba_gen, "({},{},{},{},{}),", r.0, r.1, r.2, r.3, r.4);
        }
        gba_gen.push_str("];\nstatic GBA_EV_OBJS: &[(u32, i32, u32, i16, i16, u8, u32, u8, u8, u32, u32, u32, u32, u32, u32, u32, u32, u32)] = &[\n");
        for r in &all_objs {
            let _ = writeln!(
                gba_gen,
                "({},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}),",
                r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, r.8, r.9, r.10, r.11, r.12, r.13, r.14, r.15, r.16, r.17
            );
        }
        gba_gen.push_str("];\nstatic GBA_EV_COORDS: &[(u32, i16, i16, i16, u32, u32, u32)] = &[\n");
        for r in &all_coords {
            let _ = writeln!(gba_gen, "({},{},{},{},{},{},{}),", r.0, r.1, r.2, r.3, r.4, r.5, r.6);
        }
        gba_gen.push_str("];\nstatic GBA_EV_BGS: &[(u32, i16, i16, i16, u32, u32, u32, u32, u32, u32, bool)] = &[\n");
        for r in &all_bgs {
            let _ = writeln!(
                gba_gen,
                "({},{},{},{},{},{},{},{},{},{},{}),",
                r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7, r.8, r.9, r.10
            );
        }
        gba_gen.push_str("];\nstatic GBA_EV_CONNS: &[(u8, i16, u32)] = &[\n");
        for r in &all_conns {
            let _ = writeln!(gba_gen, "({},{},{}),", r.0, r.1, r.2);
        }
        gba_gen.push_str("];\nstatic GBA_EV_MART_ITEMS: &[u32] = &[\n");
        for &s in &all_mart_items {
            let _ = writeln!(gba_gen, "{s},");
        }
        gba_gen.push_str("];\nstatic GBA_EV_MARTS: &[(u32, u16, u16)] = &[\n");
        for &(lbl, i0, il) in &all_marts_entries {
            let _ = writeln!(gba_gen, "({lbl},{i0},{il}),");
        }
        gba_gen.push_str("];\nstatic GBA_EV_HEADERS: &[(&str, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16, u16)] = &[\n");
        for (nm, h) in &map_ev_headers {
            let _ = writeln!(
                gba_gen,
                "({nm:?},{},{},{},{},{},{},{},{},{},{},{},{},{},{}),",
                h.0, h.1, h.2, h.3, h.4, h.5, h.6, h.7, h.8, h.9, h.10, h.11, h.12, h.13
            );
        }
        gba_gen.push_str(
            "];\n\
             #[inline]\n\
             fn ev_str(span: u32) -> String {\n\
             \x20   if span == 0 { return String::new(); }\n\
             \x20   let off = (span >> 12) as usize;\n\
             \x20   let len = (span & 0x0FFF) as usize;\n\
             \x20   String::from(&GBA_MAP_EVENTS_STR_POOL[off..off + len])\n\
             }\n\
             #[inline]\n\
             fn ev_opt(span: u32) -> Option<String> {\n\
             \x20   if span == u32::MAX { None } else { Some(ev_str(span)) }\n\
             }\n\
             pub(crate) fn gba_load_static_map_events(name: &str) -> Option<crate::events::MapEvents> {\n\
             \x20   use crate::events::{BgEvent, ConnectDir, Connection, CoordEvent, MapEvents, ObjectEvent, WarpEvent};\n\
             \x20   let idx = GBA_EV_HEADERS.binary_search_by_key(&name, |&(k, ..)| k).ok()?;\n\
             \x20   let &(_, w0, wl, o0, ol, c0, cl, b0, bl, cn0, cnl, m0, ml, me0, mel) = &GBA_EV_HEADERS[idx];\n\
             \x20   let warps = GBA_EV_WARPS[w0 as usize..(w0 + wl) as usize].iter().map(|&(x, y, elev, dw, dm)| WarpEvent {\n\
             \x20       x: i32::from(x), y: i32::from(y), elevation: elev, dest_map_name: ev_opt(dm), dest_warp_id: usize::from(dw),\n\
             \x20   }).collect();\n\
             \x20   let objects = GBA_EV_OBJS[o0 as usize..(o0 + ol) as usize].iter().map(|r| ObjectEvent {\n\
             \x20       local_id: ev_opt(r.0),\n\
             \x20       object_id: u16::try_from(r.1).ok(),\n\
             \x20       graphics_id: ev_str(r.2),\n\
             \x20       x: i32::from(r.3),\n\
             \x20       y: i32::from(r.4),\n\
             \x20       elevation: r.5,\n\
             \x20       movement_type: ev_str(r.6),\n\
             \x20       movement_range_x: r.7,\n\
             \x20       movement_range_y: r.8,\n\
             \x20       script: ev_str(r.9),\n\
             \x20       text: ev_opt(r.10),\n\
             \x20       trainer_id: ev_opt(r.11),\n\
             \x20       trainer_type: ev_str(r.12),\n\
             \x20       trainer_sight: ev_str(r.13),\n\
             \x20       item: ev_opt(r.14),\n\
             \x20       mart_label: ev_opt(r.15),\n\
             \x20       prize_counter: ev_opt(r.16),\n\
             \x20       flag: ev_opt(r.17),\n\
             \x20   }).collect();\n\
             \x20   let coord_events = GBA_EV_COORDS[c0 as usize..(c0 + cl) as usize].iter().map(|&(k, x, y, el, v, vv, sc)| CoordEvent {\n\
             \x20       kind: ev_str(k), x: i32::from(x), y: i32::from(y), elevation: i32::from(el), var: ev_str(v), var_value: ev_str(vv), script: ev_opt(sc),\n\
             \x20   }).collect();\n\
             \x20   let bg_events = GBA_EV_BGS[b0 as usize..(b0 + bl) as usize].iter().map(|r| BgEvent {\n\
             \x20       kind: ev_str(r.0), x: i32::from(r.1), y: i32::from(r.2), elevation: i32::from(r.3),\n\
             \x20       player_facing_dir: ev_str(r.4), script: ev_str(r.5), text: ev_opt(r.6),\n\
             \x20       item: ev_opt(r.7), flag: ev_opt(r.8), quantity: r.9, underfoot: r.10,\n\
             \x20   }).collect();\n\
             \x20   let connections = GBA_EV_CONNS[cn0 as usize..(cn0 + cnl) as usize].iter().map(|&(d, off, mn)| Connection {\n\
             \x20       direction: match d { 0 => ConnectDir::Up, 1 => ConnectDir::Down, 2 => ConnectDir::Left, _ => ConnectDir::Right },\n\
             \x20       offset: i32::from(off), map_name: ev_opt(mn),\n\
             \x20   }).collect();\n\
             \x20   let mart = GBA_EV_MART_ITEMS[m0 as usize..(m0 + ml) as usize].iter().map(|&s| ev_str(s)).collect();\n\
             \x20   let mut marts = std::collections::HashMap::with_capacity(mel as usize);\n\
             \x20   for &(lbl, mi0, mil) in &GBA_EV_MARTS[me0 as usize..(me0 + mel) as usize] {\n\
             \x20       marts.insert(ev_str(lbl), GBA_EV_MART_ITEMS[mi0 as usize..(mi0 + mil) as usize].iter().map(|&s| ev_str(s)).collect());\n\
             \x20   }\n\
             \x20   Some(MapEvents { warps, objects, coord_events, bg_events, connections, mart, marts })\n\
             }\n",
        );

        fs::write(&tile_bin_path, &tile_pool.buf).unwrap();
        fs::write(&blob_bin_path, &blob_pool.buf).unwrap();
        fs::write(&ev_str_path, &ev_str_pool.buf).unwrap();
        fs::write(out_dir.join("static_gba_maps_gen.rs"), gba_gen).unwrap();
    }

    fs::write(out_dir.join("static_map_headers.rs"), code).unwrap();
}

fn generate_static_object_scripts(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct SpecialsRaw {
        specials: Vec<String>,
    }
    #[derive(Deserialize)]
    struct AuthoredMeta {
        #[serde(default)]
        studio_authored_scripts: Vec<String>,
    }

    let specials_raw: SpecialsRaw =
        serde_json::from_slice(&read_asset(assets_dir, "scripts/specials.json"))
            .expect("parse scripts/specials.json");
    let obj_bytes = read_asset(assets_dir, "scripts/objects.json");
    let trig_bytes = read_asset(assets_dir, "scripts/triggers.json");
    let map_bytes = read_asset(assets_dir, "scripts/map_scripts.json");

    let mut specials_sorted = specials_raw.specials;
    specials_sorted.sort();
    specials_sorted.dedup();

    let mut authored_sorted = Vec::new();
    for raw in [&obj_bytes, &trig_bytes, &map_bytes] {
        let meta: AuthoredMeta = serde_json::from_slice(raw).expect("parse script authored meta");
        authored_sorted.extend(meta.studio_authored_scripts);
    }
    authored_sorted.sort();
    authored_sorted.dedup();

    let mut code = String::with_capacity(262_144);
    code.push_str("static STATIC_SPECIALS_WRITING_RESULT: &[&str] = &[\n");
    for s in &specials_sorted {
        let _ = writeln!(code, "    {s:?},");
    }
    code.push_str("];\nstatic STATIC_AUTHORED_SCRIPTS: &[&str] = &[\n");
    for s in &authored_sorted {
        let _ = writeln!(code, "    {s:?},");
    }
    code.push_str("];\n");

    // On bare-metal GBA (`CARGO_CFG_TARGET_OS == "none"`), precompile ALL object,
    // trigger, and map scripts (with `Std_ObtainItem` attachment, external scope
    // linking, and `EXPORTS` resolution already applied!) into ROM `.rodata`
    // slices (`0 B` runtime heap, `-3.7 MiB` ROM vs raw JSON)!
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("none") {
        #[derive(Clone)]
        struct BStmt {
            cmd: String,
            args: Vec<String>,
        }
        #[derive(Clone)]
        struct BScript {
            runnable: bool,
            stmts: BTreeMap<String, Vec<BStmt>>,
        }
        #[derive(Deserialize)]
        struct RawStmt(String, #[serde(default)] Vec<String>);
        #[derive(Deserialize)]
        struct RawScript {
            runnable: bool,
            stmts: BTreeMap<String, Vec<RawStmt>>,
        }
        #[derive(Deserialize)]
        struct RawEngine {
            #[serde(default)]
            scripts: BTreeMap<String, RawScript>,
        }
        #[derive(Deserialize)]
        struct RawObj {
            #[serde(default)]
            disconnected_counters: Vec<String>,
            supported: Vec<String>,
            objects: usize,
            compiled: usize,
            runnable: usize,
            scripts: BTreeMap<String, RawScript>,
            #[serde(default)]
            engine: Option<RawEngine>,
        }
        #[derive(Deserialize)]
        struct RawTrig {
            triggers: usize,
            compiled: usize,
            runnable: usize,
            scripts: BTreeMap<String, RawScript>,
        }
        #[derive(Deserialize)]
        struct RawCond {
            var: String,
            value: String,
            script: String,
        }
        #[derive(Deserialize)]
        struct RawMapScripts {
            maps: BTreeMap<String, BTreeMap<String, String>>,
            #[serde(default)]
            studio_bindings: BTreeMap<String, Vec<String>>,
            #[serde(default)]
            studio_conditions: BTreeMap<String, Vec<RawCond>>,
            compiled: usize,
            runnable: usize,
            scripts: BTreeMap<String, RawScript>,
        }

        let conv_script = |rs: RawScript| -> BScript {
            BScript {
                runnable: rs.runnable,
                stmts: rs
                    .stmts
                    .into_iter()
                    .map(|(k, v)| {
                        (
                            k,
                            v.into_iter()
                                .map(|RawStmt(cmd, args)| BStmt { cmd, args })
                                .collect(),
                        )
                    })
                    .collect(),
            }
        };

        let raw_obj: RawObj = serde_json::from_slice(&obj_bytes).unwrap();
        let mut obj_scripts: BTreeMap<String, BScript> = raw_obj
            .scripts
            .into_iter()
            .map(|(k, v)| (k, conv_script(v)))
            .collect();
        if let Some(eng) = raw_obj.engine {
            for (k, v) in eng.scripts {
                obj_scripts.insert(k, conv_script(v));
            }
        }

        // 1. attach_item_standard_scripts
        if let Some((_, donor)) = obj_scripts
            .iter()
            .find(|(_, s)| s.stmts.contains_key("Std_ObtainItem"))
        {
            let donor = donor.clone();
            let mut standard = BTreeMap::new();
            let mut pending = vec![String::from("Std_ObtainItem")];
            while let Some(label) = pending.pop() {
                if standard.contains_key(&label) {
                    continue;
                }
                let Some(commands) = donor.stmts.get(&label) else { continue };
                for stmt in commands {
                    if stmt.cmd.starts_with("call") || stmt.cmd.starts_with("goto") {
                        if let Some(target) = stmt.args.last() {
                            if donor.stmts.contains_key(target) {
                                pending.push(target.clone());
                            }
                        }
                    }
                }
                standard.insert(label, commands.clone());
            }
            for script in obj_scripts.values_mut() {
                if !script.stmts.contains_key("Std_ObtainItem")
                    && script
                        .stmts
                        .values()
                        .any(|cmds| cmds.iter().any(|s| s.cmd == "giveitem"))
                {
                    for (label, cmds) in &standard {
                        script
                            .stmts
                            .entry(label.clone())
                            .or_insert_with(|| cmds.clone());
                    }
                }
            }
        }

        // 2. link_external_scripts
        let target_index = |stmt: &BStmt| -> Option<usize> {
            match stmt.cmd.as_str() {
                "call" | "goto" => Some(0),
                "trainerbattle_single" => Some(3),
                "trainerbattle_double" => Some(4),
                cmd if cmd.starts_with("call_if_") || cmd.starts_with("goto_if_") => {
                    stmt.args.len().checked_sub(1)
                }
                _ => None,
            }
        };
        let mut updates = Vec::new();
        for (entry, script) in &obj_scripts {
            let external = script.stmts.values().flatten().any(|stmt| {
                target_index(stmt)
                    .and_then(|i| stmt.args.get(i))
                    .is_some_and(|target| {
                        !script.stmts.contains_key(target)
                            && obj_scripts
                                .get(target)
                                .is_some_and(|s| s.runnable && s.stmts.contains_key(target))
                    })
            });
            if !external {
                continue;
            }
            let mut linked = BTreeMap::new();
            let mut names: HashMap<(String, String), String> = HashMap::new();
            let mut pending: Vec<(String, String)> = script
                .stmts
                .keys()
                .map(|l| (entry.clone(), l.clone()))
                .collect();
            let mut visited = std::collections::HashSet::new();
            while let Some((scope, label)) = pending.pop() {
                if !visited.insert((scope.clone(), label.clone())) {
                    continue;
                }
                let source = &obj_scripts[&scope];
                let mut commands = source.stmts[&label].clone();
                let key = names
                    .entry((scope.clone(), label.clone()))
                    .or_insert_with(|| {
                        if &scope == entry {
                            label.clone()
                        } else {
                            format!("{scope}::{label}")
                        }
                    })
                    .clone();
                for stmt in &mut commands {
                    let Some(idx) = target_index(stmt) else { continue };
                    let Some(target) = stmt.args.get(idx).cloned() else { continue };
                    let target_scope = if source.stmts.contains_key(&target) {
                        scope.clone()
                    } else if obj_scripts
                        .get(&target)
                        .is_some_and(|s| s.runnable && s.stmts.contains_key(&target))
                    {
                        target.clone()
                    } else {
                        continue;
                    };
                    let mapped = names
                        .entry((target_scope.clone(), target.clone()))
                        .or_insert_with(|| {
                            if &target_scope == entry {
                                target.clone()
                            } else {
                                format!("{target_scope}::{target}")
                            }
                        })
                        .clone();
                    stmt.args[idx] = mapped;
                    pending.push((target_scope, target));
                }
                if commands.iter().any(|s| s.cmd == "giveitem")
                    && source.stmts.contains_key("Std_ObtainItem")
                {
                    pending.push((scope, String::from("Std_ObtainItem")));
                }
                linked.insert(key, commands);
            }
            updates.push((entry.clone(), linked));
        }
        for (entry, linked) in updates {
            obj_scripts.get_mut(&entry).unwrap().stmts = linked;
        }

        let raw_trig: RawTrig = serde_json::from_slice(&trig_bytes).unwrap();
        let trig_scripts: BTreeMap<String, BScript> = raw_trig
            .scripts
            .into_iter()
            .map(|(k, v)| (k, conv_script(v)))
            .collect();

        let raw_map: RawMapScripts = serde_json::from_slice(&map_bytes).unwrap();
        let map_scripts: BTreeMap<String, BScript> = raw_map
            .scripts
            .into_iter()
            .map(|(k, v)| (k, conv_script(v)))
            .collect();

        // Deduplicate statement sequences across all closures!
        // Many closures embed identical helper blocks (`Std_ObtainItem`, movement helpers, etc.).
        let mut args_pool: Vec<&str> = Vec::new();
        let mut str_keep: Vec<String> = Vec::new();
        // Simpler & super-fast for rustc: intern unique `Vec<(String, Vec<String>)>` blocks into
        // a single flat `STATIC_ALL_STMTS: &[Stmt]` array and `STATIC_ALL_BLOCKS: &[(&str, &[Stmt])]`!
        let mut all_stmts_code = String::with_capacity(2 * 1024 * 1024);
        all_stmts_code.push_str("static STATIC_ALL_STMTS: &[Stmt] = &[\n");
        let mut stmt_cursor = 0usize;
        let mut block_dedup: HashMap<Vec<(String, Vec<String>)>, (usize, usize)> = HashMap::new();

        let mut intern_block = |stmts: &[BStmt], out_stmts: &mut String| -> (usize, usize) {
            let key: Vec<(String, Vec<String>)> = stmts
                .iter()
                .map(|s| (s.cmd.clone(), s.args.clone()))
                .collect();
            if let Some(&span) = block_dedup.get(&key) {
                return span;
            }
            let start = stmt_cursor;
            for s in stmts {
                let _ = write!(out_stmts, "Stmt{{cmd:{:?},args:&[", s.cmd);
                for a in &s.args {
                    let _ = write!(out_stmts, "{a:?},");
                }
                out_stmts.push_str("]},\n");
                stmt_cursor += 1;
            }
            let span = (start, stmt_cursor);
            block_dedup.insert(key, span);
            span
        };

        let mut emit_script_table =
            |table_name: &str, scripts: &BTreeMap<String, BScript>, out_stmts: &mut String| -> String {
                let mut tcode = String::with_capacity(262_144);
                let _ = writeln!(tcode, "static {table_name}: &[(&str, Script)] = &[");
                for (root, sc) in scripts {
                    let _ = write!(
                        tcode,
                        "    ({root:?}, Script {{ runnable: {}, stmts: StmtMap(&[",
                        sc.runnable
                    );
                    for (lbl, body) in &sc.stmts {
                        let (s, e) = intern_block(body, out_stmts);
                        let _ = write!(tcode, "({lbl:?}, ({s}, {e})),");
                    }
                    tcode.push_str("]) }),\n");
                }
                tcode.push_str("];\n");
                tcode
            };

        let obj_table_code = emit_script_table("STATIC_OBJ_SCRIPTS", &obj_scripts, &mut all_stmts_code);
        let trig_table_code = emit_script_table("STATIC_TRIG_SCRIPTS", &trig_scripts, &mut all_stmts_code);
        let map_table_code = emit_script_table("STATIC_MAP_SCRIPTS", &map_scripts, &mut all_stmts_code);

        // Precompute EXPORTS in exact stable root order (`tables`, `map_script_tables`, `trigger_tables`)
        let mut exports: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for scripts in [&obj_scripts, &map_scripts, &trig_scripts] {
            for (_, sc) in scripts.iter().filter(|(_, s)| s.runnable) {
                for (lbl, body) in &sc.stmts {
                    if !exports.contains_key(lbl) {
                        let span = intern_block(body, &mut all_stmts_code);
                        exports.insert(lbl.clone(), span);
                    }
                }
            }
        }
        all_stmts_code.push_str("];\n");
        let _ = (&mut args_pool, &mut str_keep);

        code.push_str(&all_stmts_code);
        code.push_str(&obj_table_code);
        code.push_str(&trig_table_code);
        code.push_str(&map_table_code);

        code.push_str("static STATIC_SCRIPT_EXPORTS: &[(&str, (u32, u32))] = &[\n");
        for (lbl, (s, e)) in &exports {
            let _ = writeln!(code, "    ({lbl:?}, ({s}, {e})),");
        }
        code.push_str("];\n");

        let mut disc = raw_obj.disconnected_counters;
        disc.sort();
        disc.dedup();
        code.push_str("static STATIC_DISCONNECTED_COUNTERS: &[&str] = &[\n");
        for d in &disc {
            let _ = writeln!(code, "    {d:?},");
        }
        code.push_str("];\nstatic STATIC_SUPPORTED_CMDS: &[&str] = &[\n");
        for s in &raw_obj.supported {
            let _ = writeln!(code, "    {s:?},");
        }
        code.push_str("    \"showinterface\",\n];\n");

        let _ = writeln!(
            code,
            "const STATIC_OBJ_STATS: (usize, usize, usize) = ({}, {}, {});",
            raw_obj.objects, raw_obj.compiled, raw_obj.runnable
        );
        let _ = writeln!(
            code,
            "const STATIC_TRIG_STATS: (usize, usize, usize) = ({}, {}, {});",
            raw_trig.triggers, raw_trig.compiled, raw_trig.runnable
        );
        let _ = writeln!(
            code,
            "const STATIC_MAP_STATS: (usize, usize, usize) = ({}, {}, {});",
            raw_map.maps.len(),
            raw_map.compiled,
            raw_map.runnable
        );

        code.push_str("static STATIC_MAP_SCRIPT_HOOKS: &[(&str, &[(&str, &str)])] = &[\n");
        for (map, hooks) in &raw_map.maps {
            let _ = write!(code, "    ({map:?}, &[");
            for (tag, lbl) in hooks {
                let _ = write!(code, "({tag:?},{lbl:?}),");
            }
            code.push_str("]),\n");
        }
        code.push_str("];\nstatic STATIC_MAP_AUTHORED_HOOKS: &[(&str, &[&str])] = &[\n");
        for (map, tags) in &raw_map.studio_bindings {
            let _ = write!(code, "    ({map:?}, &[");
            for t in tags {
                let _ = write!(code, "{t:?},");
            }
            code.push_str("]),\n");
        }
        code.push_str("];\nstatic STATIC_MAP_CONDITIONS: &[(&str, &[(&str, &str, &str)])] = &[\n");
        for (lbl, conds) in &raw_map.studio_conditions {
            let _ = write!(code, "    ({lbl:?}, &[");
            for c in conds {
                let _ = write!(code, "({:?},{:?},{:?}),", c.var, c.value, c.script);
            }
            code.push_str("]),\n");
        }
        code.push_str("];\n");
    }

    fs::write(out_dir.join("static_object_scripts.rs"), code).unwrap();
}

fn generate_static_object_pictures(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct PictureInfo {
        width: usize,
        height: usize,
        offset: usize,
        size: usize,
    }
    #[derive(Deserialize)]
    struct Metadata {
        pictures: Vec<PictureInfo>,
        tables: BTreeMap<String, Vec<usize>>,
        graphics: Vec<String>,
    }

    let meta: Metadata =
        serde_json::from_slice(&read_asset(assets_dir, "object_pictures.json"))
            .expect("parse object_pictures.json");
    let raw_4bpp = read_asset(assets_dir, "object_pictures_indexed.bin");

    let mut ci_blob = Vec::with_capacity(460_000);
    let mut pic_spans = Vec::with_capacity(meta.pictures.len());
    for p in &meta.pictures {
        assert_eq!(p.offset % 8, 0);
        assert_eq!(p.size % 8, 0);
        assert_eq!(p.size, p.width * p.height * 4);
        let tiles = &raw_4bpp[p.offset / 8..(p.offset + p.size) / 8];
        let ci_start = ci_blob.len();
        for i in 0..p.width * p.height {
            let (x, y) = (i % p.width, i / p.width);
            let texel = ((y / 8) * (p.width / 8) + x / 8) * 64 + (y % 8) * 8 + x % 8;
            ci_blob.push((tiles[texel / 2] >> ((texel % 2) * 4)) & 15);
        }
        let ci_end = ci_blob.len();
        pic_spans.push((
            p.width,
            p.height,
            ci_start,
            ci_end,
            p.offset / 8,
            (p.offset + p.size) / 8,
        ));
    }
    fs::write(out_dir.join("object_pictures_ci.bin"), &ci_blob).unwrap();

    let table_names: Vec<&String> = meta.tables.keys().collect();
    let mut code = String::with_capacity(131_072);
    code.push_str(
        "static OBJECT_PICTURES_RAW_4BPP: &[u8] = include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets/object_pictures_indexed.bin\"));\n\
         static OBJECT_PICTURES_CI: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/object_pictures_ci.bin\"));\n\
         const fn subslice_u8(s: &'static [u8], start: usize, len: usize) -> &'static [u8] { s.split_at(start).1.split_at(len).0 }\n",
    );
    let _ = writeln!(
        code,
        "static STATIC_OBJECT_PICTURE_SHEETS: [SpriteSheet; {}] = [",
        meta.pictures.len()
    );
    for (idx, p) in meta.pictures.iter().enumerate() {
        let _ = writeln!(
            code,
            "    SpriteSheet::from_packed_desc(crate::packed_rgba::STATIC_OBJECT_PICTURES[{idx}], {}, {}),",
            p.width, p.height
        );
    }
    code.push_str("];\n");
    let _ = writeln!(
        code,
        "static STATIC_OBJECT_INDEXED_PICTURES: [IndexedObjectPicture; {}] = [",
        pic_spans.len()
    );
    for &(w, h, cs, ce, rs, re) in &pic_spans {
        let clen = ce - cs;
        let rlen = re - rs;
        let _ = writeln!(
            code,
            "    IndexedObjectPicture {{ width: {w}, height: {h}, pixels: subslice_u8(OBJECT_PICTURES_CI, {cs}, {clen}), raw_4bpp: subslice_u8(OBJECT_PICTURES_RAW_4BPP, {rs}, {rlen}) }},",
        );
    }
    code.push_str("];\nstatic STATIC_OBJECT_PICTURE_TABLES: &[&[u16]] = &[\n");
    for indices in meta.tables.values() {
        code.push_str("    &[");
        for &i in indices {
            let _ = write!(code, "{i},");
        }
        code.push_str("],\n");
    }
    code.push_str("];\nstatic STATIC_OBJECT_PICTURE_GRAPHICS_TABLE: &[u16] = &[\n    ");
    for g in &meta.graphics {
        let pos = table_names
            .binary_search(&g)
            .expect("graphics table exists in object_pictures.json");
        let _ = write!(code, "{pos},");
    }
    code.push_str("\n];\n");
    fs::write(out_dir.join("static_object_pictures.rs"), code).unwrap();
}

fn parse_movement_token_code(name: &str) -> Option<String> {
    let dir = |d: &str| match d {
        "down" => Some("Dir::Down"),
        "up" => Some("Dir::Up"),
        "left" => Some("Dir::Left"),
        "right" => Some("Dir::Right"),
        _ => None,
    };
    if let Some(rest) = name.strip_prefix("face_") {
        let rest = rest.strip_suffix("_fast").unwrap_or(rest);
        if let Some(d) = dir(rest) {
            return Some(format!("Instruction::Face({d})"));
        }
        return match name {
            "face_player" => Some("Instruction::FacePlayer".into()),
            "face_away_player" => Some("Instruction::FaceAwayPlayer".into()),
            "face_original_direction" => Some("Instruction::FaceOriginalDirection".into()),
            _ => None,
        };
    }
    if name == "reveal_trainer" {
        return Some("Instruction::RevealTrainer".into());
    }
    if name == "step_end" {
        return Some("Instruction::StepEnd".into());
    }
    if let Some(rest) = name.strip_prefix("delay_") {
        return rest.parse::<u8>().ok().map(|n| format!("Instruction::Delay({n})"));
    }
    if let Some(rest) = name.strip_prefix("emote_") {
        return match rest {
            "exclamation_mark" => Some("Instruction::Emote(Emote::Exclamation)".into()),
            "question_mark" => Some("Instruction::Emote(Emote::Question)".into()),
            "x" => Some("Instruction::Emote(Emote::X)".into()),
            "double_exclamation_mark" => Some("Instruction::Emote(Emote::DoubleExclamation)".into()),
            "smile" => Some("Instruction::Emote(Emote::Smile)".into()),
            _ => None,
        };
    }
    match name {
        "set_invisible" => return Some("Instruction::SetVisible(false)".into()),
        "set_visible" => return Some("Instruction::SetVisible(true)".into()),
        "lock_facing_direction" => return Some("Instruction::FacingLocked(true)".into()),
        "unlock_facing_direction" => return Some("Instruction::FacingLocked(false)".into()),
        "set_fixed_priority" => return Some("Instruction::FixedPriority(true)".into()),
        "clear_fixed_priority" => return Some("Instruction::FixedPriority(false)".into()),
        "enable_jump_landing_ground_effect" => {
            return Some("Instruction::JumpLandingGroundEffect(true)".into())
        }
        "disable_jump_landing_ground_effect" => {
            return Some("Instruction::JumpLandingGroundEffect(false)".into())
        }
        "disable_anim" => return Some("Instruction::Inanimate(true)".into()),
        "restore_anim" => return Some("Instruction::Inanimate(false)".into()),
        "nurse_joy_bow" => return Some("Instruction::NurseBow".into()),
        "cut_tree" => {
            return Some("Instruction::ObstacleBreak { pic_frames: CUT_TREE_PIC_FRAMES }".into())
        }
        "rock_smash_break" => {
            return Some("Instruction::ObstacleBreak { pic_frames: ROCK_SMASH_PIC_FRAMES }".into())
        }
        _ => {}
    }
    if let Some(rest) = name.strip_prefix("jump_in_place_") {
        if let Some((a, b)) = rest.split_once('_') {
            return Some(format!(
                "Instruction::Jump {{ dir: {}, distance: JumpDistance::InPlace, turn: Some({}) }}",
                dir(a)?,
                dir(b)?
            ));
        }
        return dir(rest).map(|d| {
            format!("Instruction::Jump {{ dir: {d}, distance: JumpDistance::InPlace, turn: None }}")
        });
    }
    if let Some(rest) = name.strip_prefix("jump_2_") {
        return dir(rest).map(|d| {
            format!("Instruction::Jump {{ dir: {d}, distance: JumpDistance::Far, turn: None }}")
        });
    }
    if let Some(rest) = name.strip_prefix("jump_") {
        return dir(rest).map(|d| {
            format!("Instruction::Jump {{ dir: {d}, distance: JumpDistance::Normal, turn: None }}")
        });
    }
    if let Some(rest) = name.strip_prefix("slide_") {
        return dir(rest).map(|d| format!("Instruction::Slide({d})"));
    }
    if let Some(rest) = name.strip_prefix("player_run_") {
        return if let Some(r) = rest.strip_suffix("_slow") {
            dir(r).map(|d| format!("Instruction::PlayerRunSlow({d})"))
        } else {
            dir(rest).map(|d| format!("Instruction::PlayerRun({d})"))
        };
    }
    if let Some(rest) = name.strip_prefix("ride_water_current_") {
        let d = if rest == "lefft" {
            Some("Dir::Left")
        } else {
            dir(rest)
        }?;
        return Some(format!("Instruction::Walk {{ dir: {d}, speed: Speed::Fast2 }}"));
    }
    if let Some(rest) = name.strip_prefix("walk_in_place_") {
        let (sp, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
            ("Speed::Slowest", t)
        } else if let Some(t) = rest.strip_prefix("slower_") {
            ("Speed::Slower", t)
        } else if let Some(t) = rest.strip_prefix("slow_") {
            ("Speed::Slow", t)
        } else if let Some(t) = rest.strip_prefix("normal_") {
            ("Speed::Normal", t)
        } else if let Some(t) = rest.strip_prefix("faster_") {
            ("Speed::Faster", t)
        } else if let Some(t) = rest.strip_prefix("fast_") {
            ("Speed::Fast", t)
        } else {
            ("Speed::Normal", rest)
        };
        return dir(tail).map(|d| format!("Instruction::WalkInPlace {{ dir: {d}, speed: {sp} }}"));
    }
    if let Some(rest) = name.strip_prefix("walk_") {
        let (sp, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
            ("Speed::Slowest", t)
        } else if let Some(t) = rest.strip_prefix("slower_") {
            ("Speed::Slower", t)
        } else if let Some(t) = rest.strip_prefix("slow_") {
            ("Speed::Slow", t)
        } else if let Some(t) = rest.strip_prefix("fast_") {
            ("Speed::Fast", t)
        } else if let Some(t) = rest.strip_prefix("faster_") {
            ("Speed::Faster", t)
        } else {
            ("Speed::Normal", rest)
        };
        return dir(tail).map(|d| format!("Instruction::Walk {{ dir: {d}, speed: {sp} }}"));
    }
    None
}

fn generate_static_field_tables(assets_dir: &Path, out_dir: &Path) {
    // 1. object_graphics.json + inanimate + dimensions + palette_slots
    {
        let by_name: BTreeMap<String, u8> =
            serde_json::from_slice(&read_asset(assets_dir, "object_graphics.json"))
                .expect("parse object_graphics.json");
        let inanim: Vec<bool> =
            serde_json::from_slice(&read_asset(assets_dir, "object_inanimate.json"))
                .expect("parse object_inanimate.json");
        let dims: Vec<[u16; 2]> =
            serde_json::from_slice(&read_asset(assets_dir, "object_dimensions.json"))
                .expect("parse object_dimensions.json");
        let slots: Vec<u8> =
            serde_json::from_slice(&read_asset(assets_dir, "object_palette_slots.json"))
                .expect("parse object_palette_slots.json");
        let mut code = String::with_capacity(16_384);
        code.push_str("static STATIC_OBJECT_GFX_BY_NAME: &[(&str, u8)] = &[\n");
        for (k, &v) in &by_name {
            let _ = writeln!(code, "    ({k:?}, {v}),");
        }
        code.push_str("];\nstatic STATIC_OBJECT_GFX_SPRITES: [&str; 152] = [\n");
        for id in 0..152u8 {
            let name = by_name
                .iter()
                .find(|(_, v)| **v == id)
                .unwrap()
                .0
                .trim_start_matches("OBJ_EVENT_GFX_")
                .to_lowercase();
            let _ = writeln!(code, "    {name:?},");
        }
        let _ = writeln!(code, "];\nstatic STATIC_OBJECT_INANIMATE: [bool; 152] = {inanim:?};");
        let _ = writeln!(code, "static STATIC_OBJECT_DIMENSIONS: [[u16; 2]; 152] = {dims:?};");
        let _ = writeln!(code, "static STATIC_OBJECT_PALETTE_SLOTS: [u8; 152] = {slots:?};");
        fs::write(out_dir.join("static_object_graphics.rs"), code).unwrap();
    }

    // 2. object_animations.json
    {
        #[derive(Deserialize)]
        struct RawAnims {
            animations: BTreeMap<String, Vec<[i16; 2]>>,
            tables: BTreeMap<String, Vec<Option<String>>>,
            graphics: Vec<String>,
            step_positions: BTreeMap<String, [u8; 4]>,
        }
        let raw: RawAnims =
            serde_json::from_slice(&read_asset(assets_dir, "object_animations.json"))
                .expect("parse object_animations.json");
        let mut code = String::with_capacity(65_536);
        code.push_str("static STATIC_OBJ_ANIMS: &[(&str, &[[i16; 2]])] = &[\n");
        for (k, cmds) in &raw.animations {
            let _ = writeln!(code, "    ({k:?}, &{cmds:?}),");
        }
        code.push_str("];\nstatic STATIC_OBJ_ANIM_TABLES: &[(&str, &[Option<&str>])] = &[\n");
        for (k, rows) in &raw.tables {
            let _ = write!(code, "    ({k:?}, &[");
            for r in rows {
                let _ = write!(code, "{},", fmt_opt_str(r));
            }
            code.push_str("]),\n");
        }
        code.push_str("];\nstatic STATIC_OBJ_ANIM_GRAPHICS: &[&str] = &[\n");
        for g in &raw.graphics {
            let _ = writeln!(code, "    {g:?},");
        }
        code.push_str("];\nstatic STATIC_OBJ_STEP_POSITIONS: &[(&str, [u8; 4])] = &[\n");
        for (k, &v) in &raw.step_positions {
            let _ = writeln!(code, "    ({k:?}, {v:?}),");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_object_animations.rs"), code).unwrap();
    }

    // 3. object_palettes.json
    {
        #[derive(Deserialize)]
        struct PalRow {
            tag: u16,
            offset: usize,
        }
        #[derive(Deserialize)]
        struct RawPals {
            palettes: Vec<PalRow>,
            field_effect_palettes: Vec<PalRow>,
            tag_sets: [[u16; 10]; 4],
            reflection_map: [u8; 16],
            player_pairs: Vec<(u16, [u16; 4])>,
            special_pairs: Vec<(u16, [u16; 4])>,
            graphics_tags: Vec<u16>,
        }
        let raw: RawPals =
            serde_json::from_slice(&read_asset(assets_dir, "object_palettes.json"))
                .expect("parse object_palettes.json");
        let mut code = String::with_capacity(16_384);
        code.push_str("static STATIC_OBJ_PALETTES: &[(u16, usize)] = &[");
        for p in &raw.palettes {
            let _ = write!(code, "({},{}),", p.tag, p.offset);
        }
        code.push_str("];\nstatic STATIC_FIELD_EFFECT_PALETTES: &[(u16, usize)] = &[");
        for p in &raw.field_effect_palettes {
            let _ = write!(code, "({},{}),", p.tag, p.offset);
        }
        let _ = writeln!(code, "];\nstatic STATIC_OBJ_TAG_SETS: [[u16; 10]; 4] = {:?};", raw.tag_sets);
        let _ = writeln!(
            code,
            "static STATIC_OBJ_REFLECTION_MAP: [u8; 16] = {:?};",
            raw.reflection_map
        );
        let _ = writeln!(
            code,
            "static STATIC_OBJ_PLAYER_PAIRS: &[(u16, [u16; 4])] = &{:?};",
            raw.player_pairs
        );
        let _ = writeln!(
            code,
            "static STATIC_OBJ_SPECIAL_PAIRS: &[(u16, [u16; 4])] = &{:?};",
            raw.special_pairs
        );
        let _ = writeln!(
            code,
            "static STATIC_OBJ_GRAPHICS_TAGS: &[u16] = &{:?};",
            raw.graphics_tags
        );
        fs::write(out_dir.join("static_object_palettes.rs"), code).unwrap();
    }

    // 4. local_ids.json
    {
        #[derive(Deserialize)]
        struct RawLocal {
            count: usize,
            local_ids: BTreeMap<String, u16>,
        }
        let raw: RawLocal = serde_json::from_slice(&read_asset(assets_dir, "local_ids.json"))
            .expect("parse local_ids.json");
        let mut code = format!("const STATIC_LOCAL_IDS_COUNT: usize = {};\nstatic STATIC_LOCAL_IDS: &[(&str, u16)] = &[\n", raw.count);
        for (k, &v) in &raw.local_ids {
            let _ = writeln!(code, "    ({k:?}, {v}),");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_local_ids.rs"), code).unwrap();
    }

    // 5. silph_doors.json
    {
        #[derive(Deserialize)]
        struct RawTile {
            x: i32,
            y: i32,
            meta: String,
            id: u16,
            imp: u8,
        }
        #[derive(Deserialize)]
        struct RawDoor {
            map: String,
            flag: String,
            lock_script: String,
            close: Vec<RawTile>,
            open: Vec<RawTile>,
        }
        let doors: Vec<RawDoor> =
            serde_json::from_slice(&read_asset(assets_dir, "silph_doors.json"))
                .expect("parse silph_doors.json");
        let mut code = String::from(
            "struct StaticDoorTile { x: i32, y: i32, meta: &'static str, id: u16, imp: u8 }\n\
             struct StaticSilphDoor { map: &'static str, flag: &'static str, lock_script: &'static str, close: &'static [StaticDoorTile], open: &'static [StaticDoorTile] }\n\
             static STATIC_SILPH_DOORS: &[StaticSilphDoor] = &[\n",
        );
        let fmt_tiles = |tiles: &[RawTile], out: &mut String| {
            out.push_str("&[");
            for t in tiles {
                let _ = write!(
                    out,
                    "StaticDoorTile{{x:{},y:{},meta:{:?},id:{},imp:{}}},",
                    t.x, t.y, t.meta, t.id, t.imp
                );
            }
            out.push(']');
        };
        for d in &doors {
            let _ = write!(
                code,
                "    StaticSilphDoor {{ map: {:?}, flag: {:?}, lock_script: {:?}, close: ",
                d.map, d.flag, d.lock_script
            );
            fmt_tiles(&d.close, &mut code);
            code.push_str(", open: ");
            fmt_tiles(&d.open, &mut code);
            code.push_str(" },\n");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_silph_doors.rs"), code).unwrap();
    }

    // 6. map_layouts/table.json
    {
        #[derive(Deserialize)]
        struct RawLayout {
            symbol: String,
            width: usize,
            height: usize,
            border_width: usize,
            border_height: usize,
            primary_tileset: String,
            secondary_tileset: String,
            graphics_map: Option<String>,
            border_words: usize,
            offset: usize,
        }
        #[derive(Deserialize)]
        struct RawTable {
            layouts: Vec<Option<RawLayout>>,
            maps: BTreeMap<String, u16>,
        }
        let raw: RawTable =
            serde_json::from_slice(&read_asset(assets_dir, "map_layouts/table.json"))
                .expect("parse map_layouts/table.json");
        let mut code = String::with_capacity(65_536);
        code.push_str("static STATIC_MAP_LAYOUTS: &[Option<Layout>] = &[\n");
        for row in &raw.layouts {
            match row {
                None => code.push_str("    None,\n"),
                Some(l) => {
                    let _ = writeln!(
                        code,
                        "    Some(Layout {{ symbol: {:?}, width: {}, height: {}, border_width: {}, border_height: {}, primary_tileset: {:?}, secondary_tileset: {:?}, graphics_map: {}, border_words: {}, offset: {} }}),",
                        l.symbol,
                        l.width,
                        l.height,
                        l.border_width,
                        l.border_height,
                        l.primary_tileset,
                        l.secondary_tileset,
                        fmt_opt_str(&l.graphics_map),
                        l.border_words,
                        l.offset
                    );
                }
            }
        }
        code.push_str("];\nstatic STATIC_MAP_DEFAULT_LAYOUTS: &[(&str, u16)] = &[\n");
        for (m, &id) in &raw.maps {
            let _ = writeln!(code, "    ({m:?}, {id}),");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_map_layouts.rs"), code).unwrap();
    }

    // 7. movements.json
    {
        #[derive(Deserialize)]
        struct RawMov {
            common: BTreeMap<String, Vec<String>>,
            maps: BTreeMap<String, BTreeMap<String, Vec<String>>>,
        }
        let raw: RawMov = serde_json::from_slice(&read_asset(assets_dir, "movements.json"))
            .expect("parse movements.json");
        let mut code = String::with_capacity(131_072);
        code.push_str("static STATIC_COMMON_MOVEMENTS: &[(&str, &[&str], &[Instruction])] = &[\n");
        for (lbl, names) in &raw.common {
            let _ = write!(code, "    ({lbl:?}, &[");
            for n in names {
                let _ = write!(code, "{n:?},");
            }
            code.push_str("], &[");
            for n in names {
                if let Some(tok) = parse_movement_token_code(n) {
                    let _ = write!(code, "{tok},");
                }
            }
            code.push_str("]),\n");
        }
        code.push_str("];\nstatic STATIC_MAP_MOVEMENTS: &[(&str, &[(&str, &[&str], &[Instruction])])] = &[\n");
        for (map, seqs) in &raw.maps {
            let _ = write!(code, "    ({map:?}, &[");
            for (lbl, names) in seqs {
                let _ = write!(code, "({lbl:?}, &[");
                for n in names {
                    let _ = write!(code, "{n:?},");
                }
                code.push_str("], &[");
                for n in names {
                    if let Some(tok) = parse_movement_token_code(n) {
                        let _ = write!(code, "{tok},");
                    }
                }
                code.push_str("]),");
            }
            code.push_str("]),\n");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_movements.rs"), code).unwrap();
    }

    // 8. tileset_anims.json
    {
        #[derive(Deserialize)]
        struct RawAnim {
            name: String,
            tile_offset: usize,
            tiles: usize,
            period: u16,
            phase: u16,
            frames: usize,
            frame_bytes: usize,
            blob_offset: usize,
        }
        #[derive(Deserialize)]
        struct RawTsAnims {
            kind: String,
            cycle: u16,
            anims: Vec<RawAnim>,
        }
        #[derive(Deserialize)]
        struct RawFile {
            tilesets: BTreeMap<String, RawTsAnims>,
        }
        let raw: RawFile = serde_json::from_slice(&read_asset(assets_dir, "tileset_anims.json"))
            .expect("parse tileset_anims.json");
        let mut code = String::from(
            "#[derive(Clone, Copy)]\nstruct StaticTilesetAnim { name: &'static str, tile_offset: usize, tiles: usize, period: u16, phase: u16, frames: usize, frame_bytes: usize, blob_offset: usize }\n\
             #[derive(Clone, Copy)]\nstruct StaticTilesetAnims { kind: &'static str, cycle: u16, anims: &'static [StaticTilesetAnim] }\n\
             static STATIC_TILESET_ANIMS: &[(&str, StaticTilesetAnims)] = &[\n",
        );
        for (ts, d) in &raw.tilesets {
            let _ = write!(
                code,
                "    ({ts:?}, StaticTilesetAnims {{ kind: {:?}, cycle: {}, anims: &[",
                d.kind, d.cycle
            );
            for a in &d.anims {
                let _ = write!(
                    code,
                    "StaticTilesetAnim{{name:{:?},tile_offset:{},tiles:{},period:{},phase:{},frames:{},frame_bytes:{},blob_offset:{}}},",
                    a.name,
                    a.tile_offset,
                    a.tiles,
                    a.period,
                    a.phase,
                    a.frames,
                    a.frame_bytes,
                    a.blob_offset
                );
            }
            code.push_str("] }),\n");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_tileset_anims.rs"), code).unwrap();
    }

    // 9. rematches.json + region_map_names.json + region_map_fly.json
    {
        #[derive(Deserialize)]
        struct RawRematch {
            map: String,
            stages: Vec<String>,
        }
        let rem: BTreeMap<String, RawRematch> =
            serde_json::from_slice(&read_asset(assets_dir, "rematches.json"))
                .expect("parse rematches.json");
        let mut code = String::from("static STATIC_REMATCHES: &[(&str, &str, &[&str])] = &[\n");
        for (k, v) in &rem {
            let _ = write!(code, "    ({k:?}, {:?}, &[", v.map);
            for s in &v.stages {
                let _ = write!(code, "{s:?},");
            }
            code.push_str("]),\n");
        }
        code.push_str("];\n");
        #[derive(Deserialize)]
        struct RawNativeRematch {
            map: String,
            slots: [Option<String>; 6],
        }
        let nrem: Vec<RawNativeRematch> =
            serde_json::from_slice(&read_asset(assets_dir, "native_rematches.json"))
                .expect("parse native_rematches.json");
        code.push_str("static STATIC_NATIVE_REMATCHES: &[NativeRematchRow] = &[\n");
        for r in &nrem {
            let _ = writeln!(
                code,
                "    NativeRematchRow {{ map: {:?}, slots: [{}, {}, {}, {}, {}, {}] }},",
                r.map,
                fmt_opt_str(&r.slots[0]),
                fmt_opt_str(&r.slots[1]),
                fmt_opt_str(&r.slots[2]),
                fmt_opt_str(&r.slots[3]),
                fmt_opt_str(&r.slots[4]),
                fmt_opt_str(&r.slots[5]),
            );
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_rematches.rs"), code).unwrap();

        let rnames: BTreeMap<String, String> =
            serde_json::from_slice(&read_asset(assets_dir, "region_map_names.json"))
                .expect("parse region_map_names.json");
        #[derive(Deserialize)]
        struct RawFly {
            section: String,
            visit_flag: String,
        }
        #[derive(Deserialize)]
        struct RawFlyDoc {
            destinations: Vec<RawFly>,
        }
        let rfly: RawFlyDoc =
            serde_json::from_slice(&read_asset(assets_dir, "region_map_fly.json"))
                .expect("parse region_map_fly.json");
        let mut rcode = String::from("static STATIC_REGION_SECTION_NAMES: &[(&str, &str)] = &[\n");
        for (k, v) in &rnames {
            let _ = writeln!(rcode, "    ({k:?}, {v:?}),");
        }
        rcode.push_str("];\nstatic STATIC_NATIVE_FLY_DESTINATIONS: &[(&str, &str)] = &[\n");
        for f in &rfly.destinations {
            let _ = writeln!(rcode, "    ({:?}, {:?}),", f.section, f.visit_flag);
        }
        rcode.push_str("];\n");
        fs::write(out_dir.join("static_region_map.rs"), rcode).unwrap();
    }
}

fn generate_static_sfx_tables(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawSong {
        id: u16,
        name: String,
        label: String,
        rs_name: String,
        player: u8,
        priority: u8,
        volume: u8,
        reverb: i16,
        voicegroup: u16,
        frames: u32,
    }
    #[derive(Deserialize)]
    struct RawPlayer {
        tracks: u8,
        gate: u8,
    }
    #[derive(Deserialize)]
    struct RawFanfare {
        num: u8,
        name: String,
        song_id: u16,
        frames: u16,
    }
    #[derive(Deserialize)]
    struct RawSongsFile {
        entries: Vec<RawSong>,
        players: Vec<RawPlayer>,
        fanfares: Vec<RawFanfare>,
    }
    #[derive(Deserialize)]
    struct RawSe {
        label: String,
        name: String,
        id: u16,
        player: u8,
        volume: u8,
        voicegroup: u16,
        rate: u32,
        bytes: u32,
        samples: u32,
        seconds: f32,
        peak: u16,
        loops: bool,
        loop_seconds: f32,
        track_ticks: u32,
        track_frames: u32,
        loop_ticks: u32,
    }
    #[derive(Deserialize)]
    struct RawSeFile {
        ses: Vec<RawSe>,
    }
    fn def_bits() -> u8 {
        16
    }
    #[derive(Deserialize)]
    struct RawMusic {
        label: String,
        file: String,
        name: String,
        id: u16,
        rate: u32,
        #[serde(default = "def_bits")]
        bits: u8,
        channels: u16,
        frames: u32,
        seconds: f32,
        loop_start_tick: u32,
        loop_end_tick: u32,
        loop_seconds: f32,
        #[serde(default)]
        loop_start_frame: u32,
        #[serde(default)]
        loop_frames: u32,
        tracks: u32,
        notes: u32,
        voicegroup: u16,
        volume: u8,
        bytes: u32,
    }
    #[derive(Deserialize)]
    struct RawCapOverride {
        label: String,
        bytes: u64,
    }
    #[derive(Deserialize)]
    struct RawSkipped {
        label: String,
        reason: String,
    }
    #[derive(Deserialize)]
    struct RawBgmFile {
        song_bytes_cap: u64,
        #[serde(default)]
        song_cap_overrides: Vec<RawCapOverride>,
        #[serde(default)]
        skipped: Vec<RawSkipped>,
        songs: Vec<RawMusic>,
    }

    let sf: RawSongsFile = serde_json::from_slice(&read_asset(assets_dir, "sfx/songs.json"))
        .expect("parse sfx/songs.json");
    let sef: RawSeFile = serde_json::from_slice(&read_asset(assets_dir, "sfx/index.json"))
        .expect("parse sfx/index.json");
    let bgmf: RawBgmFile = serde_json::from_slice(&read_asset(assets_dir, "bgm/index.json"))
        .expect("parse bgm/index.json");

    let mut code = String::with_capacity(262_144);
    code.push_str("static STATIC_SONGS: &[SongName] = &[\n");
    for e in &sf.entries {
        let _ = writeln!(
            code,
            "    SongName {{ id: {}, name: {:?}, label: {:?}, rs_name: {:?}, player: {}, priority: {}, volume: {}, reverb: {}, voicegroup: {}, frames: {} }},",
            e.id, e.name, e.label, e.rs_name, e.player, e.priority, e.volume, e.reverb, e.voicegroup, e.frames
        );
    }
    code.push_str("];\nstatic STATIC_PLAYERS: &[Player] = &[\n");
    for p in &sf.players {
        let _ = writeln!(
            code,
            "    Player {{ tracks: {}, gate: {} }},",
            p.tracks,
            p.gate != 0
        );
    }
    code.push_str("];\nstatic STATIC_FANFARES: &[Fanfare] = &[\n");
    for f in &sf.fanfares {
        let sname = sf
            .entries
            .get(f.song_id as usize)
            .filter(|s| s.id == f.song_id)
            .map(|s| s.name.as_str())
            .unwrap_or("UNKNOWN_SONG");
        let _ = writeln!(
            code,
            "    Fanfare {{ num: {}, name: {:?}, song_name: {:?}, song_id: {}, frames: {} }},",
            f.num, f.name, sname, f.song_id, f.frames
        );
    }
    code.push_str(
        "];\n\
         struct StaticRenderedSe { label: &'static str, name: &'static str, id: u16, player: u8, volume: u8, voicegroup: u16, rate: u32, bytes: u32, samples: u32, seconds: f32, peak: u16, loops: bool, loop_seconds: f32, track_ticks: u32, track_frames: u32, loop_ticks: u32 }\n\
         static STATIC_RENDERED_SES: &[StaticRenderedSe] = &[\n",
    );
    for s in &sef.ses {
        let _ = writeln!(
            code,
            "    StaticRenderedSe {{ label: {:?}, name: {:?}, id: {}, player: {}, volume: {}, voicegroup: {}, rate: {}, bytes: {}, samples: {}, seconds: {:?}, peak: {}, loops: {}, loop_seconds: {:?}, track_ticks: {}, track_frames: {}, loop_ticks: {} }},",
            s.label, s.name, s.id, s.player, s.volume, s.voicegroup, s.rate, s.bytes, s.samples, s.seconds, s.peak, s.loops, s.loop_seconds, s.track_ticks, s.track_frames, s.loop_ticks
        );
    }
    code.push_str(
        "];\n\
         struct StaticMusicLoop { label: &'static str, file: &'static str, name: &'static str, id: u16, rate: u32, bits: u8, channels: u16, frames: u32, seconds: f32, loop_start_tick: u32, loop_end_tick: u32, loop_seconds: f32, loop_start_frame: u32, loop_frames: u32, tracks: u32, notes: u32, voicegroup: u16, volume: u8, bytes: u32 }\n\
         static STATIC_MUSIC_LOOPS: &[StaticMusicLoop] = &[\n",
    );
    for m in &bgmf.songs {
        let _ = writeln!(
            code,
            "    StaticMusicLoop {{ label: {:?}, file: {:?}, name: {:?}, id: {}, rate: {}, bits: {}, channels: {}, frames: {}, seconds: {:?}, loop_start_tick: {}, loop_end_tick: {}, loop_seconds: {:?}, loop_start_frame: {}, loop_frames: {}, tracks: {}, notes: {}, voicegroup: {}, volume: {}, bytes: {} }},",
            m.label, m.file, m.name, m.id, m.rate, m.bits, m.channels, m.frames, m.seconds, m.loop_start_tick, m.loop_end_tick, m.loop_seconds, m.loop_start_frame, m.loop_frames, m.tracks, m.notes, m.voicegroup, m.volume, m.bytes
        );
    }
    let _ = writeln!(
        code,
        "];\nconst STATIC_BGM_DEFAULT_CAP: u64 = {};\nstatic STATIC_BGM_CAP_OVERRIDES: &[(&str, u64)] = &[",
        bgmf.song_bytes_cap
    );
    for o in &bgmf.song_cap_overrides {
        let _ = writeln!(code, "    ({:?}, {}),", o.label, o.bytes);
    }
    code.push_str("];\nstatic STATIC_BGM_SKIPPED: &[(&str, &str)] = &[\n");
    for sk in &bgmf.skipped {
        let _ = writeln!(code, "    ({:?}, {:?}),", sk.label, sk.reason);
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_sfx_tables.rs"), code).unwrap();
}

fn generate_static_battle_ui_tables(assets_dir: &Path, out_dir: &Path) {
    // 1. mon_coords.json + shiny_map.json + menu_descs.json
    {
        #[derive(Deserialize)]
        struct RawCoords {
            front_w: u16,
            front_h: u16,
            front_y: u16,
            back_w: u16,
            back_h: u16,
            back_y: u16,
        }
        #[derive(Deserialize)]
        struct RawMonCoordsFile {
            species: BTreeMap<String, RawCoords>,
            elevation: BTreeMap<String, u8>,
        }
        #[derive(Deserialize)]
        struct RawShinyPair {
            from: [u8; 3],
            to: [u8; 3],
        }
        #[derive(Deserialize)]
        struct RawShinyEntry {
            map: Vec<RawShinyPair>,
        }
        let mc: RawMonCoordsFile =
            serde_json::from_slice(&read_asset(assets_dir, "mon_coords.json"))
                .expect("parse mon_coords.json");
        let sm: BTreeMap<String, RawShinyEntry> =
            serde_json::from_slice(&read_asset(assets_dir, "shiny_map.json"))
                .expect("parse shiny_map.json");
        let descs: Vec<String> =
            serde_json::from_slice(&read_asset(assets_dir, "menu_descs.json"))
                .expect("parse menu_descs.json");

        let mut code = String::with_capacity(131_072);
        code.push_str("static STATIC_MON_COORDS: &[(&str, MonCoords, u8)] = &[\n");
        for (sp, c) in &mc.species {
            let elev = mc.elevation.get(sp).copied().unwrap_or(0);
            let _ = writeln!(
                code,
                "    ({sp:?}, MonCoords {{ front_w: {}, front_h: {}, front_y: {}, back_w: {}, back_h: {}, back_y: {} }}, {elev}),",
                c.front_w, c.front_h, c.front_y, c.back_w, c.back_h, c.back_y
            );
        }
        code.push_str("];\nstatic STATIC_SHINY_MAP: &[(&str, &[([u8; 3], [u8; 3])])] = &[\n");
        for (sp, entry) in &sm {
            let _ = write!(code, "    ({sp:?}, &[");
            for p in &entry.map {
                let _ = write!(code, "({:?},{:?}),", p.from, p.to);
            }
            code.push_str("]),\n");
        }
        code.push_str("];\nstatic STATIC_MENU_DESCS: &[&str] = &[\n");
        for d in &descs {
            let _ = writeln!(code, "    {d:?},");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_battle_bg.rs"), code).unwrap();
    }

    // 2. Filtered Studio items.json (only entries with studio_effect / studio_held / icon_source)
    {
        let raw_items: Vec<serde_json::Value> =
            serde_json::from_slice(&read_asset(assets_dir, "items.json"))
                .expect("parse items.json");
        let authored: Vec<&serde_json::Value> = raw_items
            .iter()
            .filter(|row| {
                !row["studio_effect"].is_null()
                    || !row["studio_held"].is_null()
                    || !row["icon_source"].is_null()
            })
            .collect();
        let json_str = serde_json::to_string(&authored).unwrap();
        let code = format!("const STATIC_AUTHORED_ITEMS_JSON: &str = {json_str:?};\n");
        fs::write(out_dir.join("static_studio_items.rs"), code).unwrap();
    }

    // 3. Shared static catalogs for battle_sendout, pokedex_native, and trainer encounter music
    {
        #[derive(Deserialize)]
        struct RawChunk {
            offset: usize,
            bytes: usize,
            #[serde(default)]
            width: usize,
            #[serde(default)]
            height: usize,
        }
        #[derive(Deserialize)]
        struct RawDexCat {
            tiles: BTreeMap<String, RawChunk>,
            palettes: BTreeMap<String, RawChunk>,
        }
        let bs: BTreeMap<String, RawChunk> = serde_json::from_slice(&read_asset(
            assets_dir,
            "battle_sendout_native/catalog.json",
        ))
        .expect("parse battle_sendout_native/catalog.json");
        let pf: BTreeMap<String, RawChunk> =
            serde_json::from_slice(&read_asset(assets_dir, "pokedex_native/front_catalog.json"))
                .expect("parse pokedex_native/front_catalog.json");
        let pm_norm: BTreeMap<String, RawChunk> = serde_json::from_slice(&read_asset(
            assets_dir,
            "pokedex_native/mon_palette_catalog.json",
        ))
        .expect("parse mon_palette_catalog.json");
        let pm_shiny: BTreeMap<String, RawChunk> = serde_json::from_slice(&read_asset(
            assets_dir,
            "pokedex_native/shiny_palette_catalog.json",
        ))
        .expect("parse shiny_palette_catalog.json");
        let pcat: RawDexCat =
            serde_json::from_slice(&read_asset(assets_dir, "pokedex_native/catalog.json"))
                .expect("parse pokedex_native/catalog.json");
        let em: BTreeMap<String, String> = serde_json::from_slice(&read_asset(
            assets_dir,
            "trainer_common_native/encounter-music.json",
        ))
        .expect("parse encounter-music.json");
        #[derive(Deserialize)]
        struct RawSendoutTrainer {
            id: u16,
            key: String,
            size: u8,
        }
        let st: BTreeMap<String, RawSendoutTrainer> = serde_json::from_slice(&read_asset(
            assets_dir,
            "battle_sendout_native/trainers.json",
        ))
        .expect("parse battle_sendout_native/trainers.json");
        let mn: BTreeMap<String, [u16; 2]> =
            serde_json::from_slice(&read_asset(assets_dir, "map_numbers.json"))
                .expect("parse map_numbers.json");

        let mut code = String::with_capacity(163_840);
        let emit_chunks = |name: &str, map: &BTreeMap<String, RawChunk>, out: &mut String| {
            let _ = writeln!(out, "static {name}: &[(&str, StaticChunk)] = &[");
            for (k, c) in map {
                let _ = writeln!(
                    out,
                    "    ({k:?}, StaticChunk {{ offset: {}, bytes: {}, width: {}, height: {} }}),",
                    c.offset, c.bytes, c.width, c.height
                );
            }
            out.push_str("];\n");
        };
        emit_chunks("STATIC_SENDOUT_CATALOG", &bs, &mut code);
        emit_chunks("STATIC_DEX_FRONT_CATALOG", &pf, &mut code);
        emit_chunks("STATIC_DEX_MON_PAL_CATALOG", &pm_norm, &mut code);
        emit_chunks("STATIC_DEX_SHINY_PAL_CATALOG", &pm_shiny, &mut code);
        emit_chunks("STATIC_DEX_UI_TILES_CATALOG", &pcat.tiles, &mut code);
        emit_chunks("STATIC_DEX_UI_PALS_CATALOG", &pcat.palettes, &mut code);
        code.push_str("static STATIC_TRAINER_ENCOUNTER_MUSIC: &[(&str, &str)] = &[\n");
        for (k, v) in &em {
            let _ = writeln!(code, "    ({k:?}, {v:?}),");
        }
        code.push_str("];\nstatic STATIC_SENDOUT_TRAINERS: &[(&str, (u16, &str, u8))] = &[\n");
        for (k, t) in &st {
            let _ = writeln!(code, "    ({k:?}, ({}, {:?}, {})),", t.id, t.key, t.size);
        }
        code.push_str("];\nstatic STATIC_SCRIPT_MAP_NUMBERS: &[(&str, (u16, u16))] = &[\n");
        for (k, n) in &mn {
            let _ = writeln!(code, "    ({k:?}, ({}, {})),", n[0], n[1]);
        }
        code.push_str("];\n");

        // Additional zero-heap ROM tables for events, quest_log, text_codes, game_stats,
        // std_strings, multichoice, summary, and battle single_effect_metadata:
        let gfx_nums: BTreeMap<String, u16> =
            serde_json::from_slice(&read_asset(assets_dir, "object_graphics_numbers.json"))
                .expect("parse object_graphics_numbers.json");
        let mut gfx_by_num: BTreeMap<u16, String> = BTreeMap::new();
        for (k, &v) in &gfx_nums {
            gfx_by_num
                .entry(v)
                .or_insert_with(|| k.trim_start_matches("OBJ_EVENT_GFX_").to_ascii_lowercase());
        }
        code.push_str("static STATIC_OBJ_GFX_NUMBERS: &[(&str, u16)] = &[\n");
        for (k, v) in &gfx_nums {
            let _ = writeln!(code, "    ({k:?}, {v}),");
        }
        code.push_str("];\nstatic STATIC_OBJ_GFX_NAMES_BY_NUM: &[(u16, &str)] = &[\n");
        for (num, lower) in &gfx_by_num {
            let _ = writeln!(code, "    ({num}, {lower:?}),");
        }
        code.push_str("];\n");

        let gfx_sizes: BTreeMap<String, [u16; 2]> =
            serde_json::from_slice(&read_asset(assets_dir, "object_graphics_sizes.json"))
                .expect("parse object_graphics_sizes.json");
        code.push_str("static STATIC_OBJ_GFX_SIZES: &[(&str, (u16, u16))] = &[\n");
        for (k, sz) in &gfx_sizes {
            let _ = writeln!(code, "    ({k:?}, ({}, {})),", sz[0], sz[1]);
        }
        code.push_str("];\n");

        let ql_sec: BTreeMap<String, u16> =
            serde_json::from_slice(&read_asset(assets_dir, "quest_log_map_sections.json"))
                .expect("parse quest_log_map_sections.json");
        code.push_str("static STATIC_QL_MAP_SECTIONS: &[(&str, u16)] = &[\n");
        for (k, v) in &ql_sec {
            let _ = writeln!(code, "    ({k:?}, {v}),");
        }
        code.push_str("];\n");

        #[derive(Deserialize)]
        struct RawDep {
            id: u8,
            inside: String,
            outside: String,
        }
        let ql_deps: Vec<RawDep> =
            serde_json::from_slice(&read_asset(assets_dir, "quest_log_departures.json"))
                .expect("parse quest_log_departures.json");
        code.push_str("pub static STATIC_QL_DEPARTURES: &[crate::quest_log::DepartureLocation] = &[\n");
        for d in &ql_deps {
            let _ = writeln!(
                code,
                "    crate::quest_log::DepartureLocation {{ id: {}, inside: {:?}, outside: {:?} }},",
                d.id, d.inside, d.outside
            );
        }
        code.push_str("];\n");

        let se_meta: BTreeMap<String, [bool; 3]> =
            serde_json::from_slice(&read_asset(assets_dir, "single_effect_metadata.json"))
                .expect("parse single_effect_metadata.json");
        code.push_str("static STATIC_SINGLE_EFFECT_META: &[(&str, u8)] = &[\n");
        for (k, f) in &se_meta {
            let bits = (u8::from(f[0])) | (u8::from(f[1]) << 1) | (u8::from(f[2]) << 2);
            let _ = writeln!(code, "    ({k:?}, {bits}),");
        }
        code.push_str("];\n");

        let npc_cols: BTreeMap<String, String> =
            serde_json::from_slice(&read_asset(assets_dir, "npc_text_colors.json"))
                .expect("parse npc_text_colors.json");
        code.push_str("static STATIC_NPC_TEXT_COLORS: &[(&str, u8)] = &[\n");
        for (k, c) in &npc_cols {
            let code_u8: u8 = match c.as_str() {
                "MALE" => 1,
                "FEMALE" => 2,
                _ => 0,
            };
            let _ = writeln!(code, "    ({k:?}, {code_u8}),");
        }
        code.push_str("];\n");

        #[derive(Deserialize)]
        struct RawGameStats {
            names: Vec<String>,
        }
        let gs: RawGameStats =
            serde_json::from_slice(&read_asset(assets_dir, "game_stats.json"))
                .expect("parse game_stats.json");
        let mut gs_by_name: BTreeMap<&str, u16> = BTreeMap::new();
        for (i, n) in gs.names.iter().enumerate() {
            gs_by_name.insert(n.as_str(), i as u16);
        }
        code.push_str("pub static STATIC_GAME_STAT_NAMES: &[&str] = &[\n");
        for n in &gs.names {
            let _ = writeln!(code, "    {n:?},");
        }
        code.push_str("];\nstatic STATIC_GAME_STAT_IDS: &[(&str, u16)] = &[\n");
        for (n, i) in &gs_by_name {
            let _ = writeln!(code, "    ({n:?}, {i}),");
        }
        code.push_str("];\n");

        #[derive(Deserialize)]
        struct RawStdStrings {
            strings: BTreeMap<String, String>,
            #[serde(default)]
            names: BTreeMap<String, String>,
        }
        let ss: RawStdStrings =
            serde_json::from_slice(&read_asset(assets_dir, "std_strings.json"))
                .expect("parse std_strings.json");
        let ss_max = ss
            .strings
            .keys()
            .filter_map(|k| k.parse::<usize>().ok())
            .max()
            .map_or(0, |m| m + 1);
        let mut ss_texts = vec![""; ss_max];
        for (k, v) in &ss.strings {
            if let Ok(i) = k.parse::<usize>() {
                if i < ss_max {
                    ss_texts[i] = v.as_str();
                }
            }
        }
        let mut ss_ids: BTreeMap<&str, u16> = BTreeMap::new();
        for (k, name) in &ss.names {
            if let Ok(i) = k.parse::<u16>() {
                ss_ids.insert(name.as_str(), i);
            }
        }
        code.push_str("pub static STATIC_STD_STRINGS: &[&str] = &[\n");
        for t in &ss_texts {
            let _ = writeln!(code, "    {t:?},");
        }
        code.push_str("];\nstatic STATIC_STD_STRING_IDS: &[(&str, u16)] = &[\n");
        for (name, id) in &ss_ids {
            let _ = writeln!(code, "    ({name:?}, {id}),");
        }
        code.push_str("];\n");

        #[derive(Deserialize)]
        struct RawMcEntry {
            name: String,
            items: Vec<String>,
        }
        #[derive(Deserialize)]
        struct RawMc {
            lists: BTreeMap<String, RawMcEntry>,
        }
        let mc: RawMc = serde_json::from_slice(&read_asset(assets_dir, "multichoice.json"))
            .expect("parse multichoice.json");
        let mc_max = mc
            .lists
            .keys()
            .filter_map(|k| k.parse::<usize>().ok())
            .max()
            .map_or(0, |m| m + 1);
        let mut mc_slots: Vec<Option<&RawMcEntry>> = vec![None; mc_max];
        let mut mc_by_name: BTreeMap<&str, u16> = BTreeMap::new();
        for (k, e) in &mc.lists {
            if let Ok(id) = k.parse::<usize>() {
                mc_slots[id] = Some(e);
                mc_by_name.insert(e.name.as_str(), id as u16);
            }
        }
        code.push_str("pub static STATIC_MULTICHOICE_LISTS: &[Option<&[&str]>] = &[\n");
        for slot in &mc_slots {
            match slot {
                Some(e) => {
                    code.push_str("    Some(&[");
                    for item in &e.items {
                        let _ = write!(code, "{item:?}, ");
                    }
                    code.push_str("]),\n");
                }
                None => code.push_str("    None,\n"),
            }
        }
        code.push_str("];\nstatic STATIC_MULTICHOICE_IDS: &[(&str, u16)] = &[\n");
        for (name, id) in &mc_by_name {
            let _ = writeln!(code, "    ({name:?}, {id}),");
        }
        code.push_str("];\n");

        let sum_moves: BTreeMap<String, String> =
            serde_json::from_slice(&read_asset(assets_dir, "summary/move_text.json"))
                .expect("parse summary/move_text.json");
        code.push_str("static STATIC_SUMMARY_MOVE_TEXT: &[(&str, &str)] = &[\n");
        for (k, v) in &sum_moves {
            let _ = writeln!(code, "    ({k:?}, {v:?}),");
        }
        code.push_str("];\n");

        let sum_abils: BTreeMap<String, String> =
            serde_json::from_slice(&read_asset(assets_dir, "summary/ability_text.json"))
                .expect("parse summary/ability_text.json");
        code.push_str("static STATIC_SUMMARY_ABILITY_TEXT: &[(&str, &str)] = &[\n");
        for (k, v) in &sum_abils {
            let _ = writeln!(code, "    ({k:?}, {v:?}),");
        }
        code.push_str("];\n");

        fs::write(out_dir.join("static_catalogs.rs"), code).unwrap();
    }
}

fn generate_static_runtime_tables(assets_dir: &Path, out_dir: &Path) {
    // 1. `party_menu/obj_catalog.json` -> sorted `&[(&str, [usize; 3])]`
    {
        #[derive(Deserialize)]
        struct RawPartyObjCatalog {
            entries: BTreeMap<String, [usize; 3]>,
        }
        let raw: RawPartyObjCatalog =
            serde_json::from_slice(&read_asset(assets_dir, "party_menu/obj_catalog.json"))
                .expect("parse party_menu/obj_catalog.json");
        let mut code = String::from("static STATIC_PARTY_OBJ_CATALOG: &[(&str, [usize; 3])] = &[\n");
        for (k, [a, b, c]) in &raw.entries {
            let _ = writeln!(code, "    ({k:?}, [{a}, {b}, {c}]),");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_party_objects.rs"), code).unwrap();
    }

    // 2. `field_tileset_palettes_native/{index.json, palettes.bin}` -> `&[TilesetPalette]`
    {
        #[derive(Deserialize)]
        struct RawPalIndex {
            sets: Vec<RawPalEntry>,
        }
        #[derive(Deserialize)]
        struct RawPalEntry {
            symbol: String,
            key: String,
            secondary: bool,
            offset: usize,
            words: usize,
        }
        let pal_bytes = read_asset(assets_dir, "field_tileset_palettes_native/palettes.bin");
        let idx: RawPalIndex = serde_json::from_slice(&read_asset(
            assets_dir,
            "field_tileset_palettes_native/index.json",
        ))
        .expect("parse field_tileset_palettes_native/index.json");
        let mut code = String::from("static STATIC_TILESET_PALETTES: &[TilesetPalette] = &[\n");
        for row in &idx.sets {
            assert_eq!(row.words, 256);
            let slice = &pal_bytes[row.offset..row.offset + 512];
            let _ = write!(
                code,
                "    TilesetPalette {{ symbol: {:?}, key: {:?}, secondary: {}, colors: [",
                row.symbol, row.key, row.secondary
            );
            for i in 0..256 {
                let w = u16::from_le_bytes([slice[i * 2], slice[i * 2 + 1]]);
                let _ = write!(code, "{w},");
            }
            code.push_str("] },\n");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_tileset_palettes.rs"), code).unwrap();
    }

    // 3. `field_effects/shadow_metadata.json` -> `&[[u8; 2]]`
    {
        let rows: Vec<[u8; 2]> =
            serde_json::from_slice(&read_asset(assets_dir, "field_effects/shadow_metadata.json"))
                .expect("parse field_effects/shadow_metadata.json");
        let mut code = String::from("static STATIC_FIELD_SHADOWS: &[[u8; 2]] = &[");
        for [h, s] in &rows {
            let _ = write!(code, "[{h},{s}],");
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_field_shadows.rs"), code).unwrap();
    }

    // 4. `map_previews.json` -> `&[MapPreviewScreen]`
    {
        #[derive(Deserialize)]
        struct RawPreview {
            map_section: String,
            section_id: u8,
            #[serde(rename = "type")]
            kind: u8,
            flag: String,
            flag_id: u16,
            tiles: u32,
            tilemap: u32,
            palette: u32,
        }
        let rows: Vec<RawPreview> =
            serde_json::from_slice(&read_asset(assets_dir, "map_previews.json"))
                .expect("parse map_previews.json");
        let mut code = String::from("static STATIC_MAP_PREVIEWS: &[MapPreviewScreen] = &[\n");
        for r in &rows {
            let _ = writeln!(
                code,
                "    MapPreviewScreen {{ map_section: {:?}, section_id: {}, kind: {}, flag: {:?}, flag_id: {}, tiles: {}, tilemap: {}, palette: {} }},",
                r.map_section, r.section_id, r.kind, r.flag, r.flag_id, r.tiles, r.tilemap, r.palette
            );
        }
        code.push_str("];\n");
        fs::write(out_dir.join("static_map_previews.rs"), code).unwrap();
    }
}
