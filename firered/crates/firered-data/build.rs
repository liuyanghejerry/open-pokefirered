use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::{env, fs, path::{Path, PathBuf}};

#[path = "src/split_music/delta.rs"]
mod music_delta;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets_dir = manifest_dir.join("../../assets");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    if env::var_os("CARGO_FEATURE_SPLIT_BGM").is_some()
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32")
    {
        generate_split_bgm(&assets_dir.join("bgm"), &out_dir);
    }
    generate_studio_audio(&assets_dir, &out_dir);
    generate_static_cries_meta(&manifest_dir, &out_dir);
    generate_static_text_lines(&assets_dir, &out_dir);
    generate_static_field_text_native(&assets_dir, &out_dir);
    generate_static_move_anims(&assets_dir, &out_dir);
    generate_static_move_anim_gfx(&assets_dir, &out_dir);
    generate_static_move_anim_bgs(&assets_dir, &out_dir);
    generate_static_packed_rgba(&manifest_dir, &assets_dir, &out_dir);
    generate_all_static_tables(&manifest_dir, &assets_dir, &out_dir);
    generate_static_move_display_names(&assets_dir, &out_dir);
    generate_static_trainer_common(&assets_dir, &out_dir);
    generate_static_quest_log_text(&assets_dir, &out_dir);
}

// Keep the opening playable while the browser fetches the rest. The very
// same cuts drive the embedded table and the files staged by build-web.sh.
fn generate_split_bgm(dir: &Path, out: &Path) {
    let index = dir.join("index.json");
    println!("cargo:rerun-if-changed={}", index.display());
    let songs: serde_json::Value = serde_json::from_slice(&fs::read(index).unwrap()).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let mut table = String::new();
    let mut tails = Vec::new();
    for row in songs["songs"].as_array().unwrap() {
        let file = row["file"].as_str().unwrap();
        if !seen.insert(file) {
            continue;
        }
        assert_eq!(Path::new(file).file_name().unwrap(), file);
        let path = dir.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        let mut wav = fs::read(&path).unwrap();
        let mut suffix = String::from("None");
        // Only split the converter's canonical stereo BFP6 layout. Each
        // independent 16-frame block uses 13 bytes per channel.
        if file != "mus_title.wav" && wav.len() > 256 * 1024
            && wav.get(34..40) == Some(b"\x06\0data")
            && wav[22..24] == [2, 0]
            && wav[40..44] == ((wav.len() - 44) as u32).to_le_bytes()
            && (wav.len() - 44) % music_delta::BLOCK == 0
        {
            let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap()) as usize;
            // Budget more playback time for larger downloads. Use the
            // uncompressed size as a conservative estimate and cap the
            // opening so that the credits do not dominate the boot bundle.
            let seconds = wav.len().div_ceil(180 * 1024).clamp(4, 15);
            let cut = 44 + (rate * seconds).div_ceil(16) * music_delta::BLOCK;
            assert!(cut < wav.len() && rate > 0, "invalid music length: {file}");
            let hash = fnv1a_64(&wav);
            let len = wav.len();
            let filtered = music_delta::encode(&wav[cut..]);
            let mut check = vec![0; len - cut];
            music_delta::decode(&filtered, &mut check);
            assert!(check == wav[cut..], "lossless music filter: {file}");
            // A new cut or filter must also invalidate the browser cache,
            // even if the original full song did not change.
            let name = format!("{:016x}", fnv1a_64(&filtered));
            fs::write(out.join(&name), filtered).unwrap();
            suffix = format!("Some(Continuation::new(\"{name}.gz\", {hash}, {len}))");
            tails.push(name);
            wav.truncate(cut);
            wav[4..8].copy_from_slice(&((cut - 8) as u32).to_le_bytes());
            wav[40..44].copy_from_slice(&((cut - 44) as u32).to_le_bytes());
        }
        fs::write(out.join(file), wav).unwrap();
        writeln!(table, "MusicFile {{ file: {file:?}, wav: include_bytes!({file:?}), tail: {suffix} }},").unwrap();
    }
    let table = format!("static FILES: [MusicFile; {}] = [\n{table}];\npub static MUSIC_FILES: &[MusicFile] = &FILES;\n", seen.len());
    fs::write(out.join("music_web.rs"), table).unwrap();
    fs::write(out.join("music_tails.json"), serde_json::to_vec(&tails).unwrap()).unwrap();
}

fn generate_static_quest_log_text(assets_dir: &Path, out_dir: &Path) {
    let path = assets_dir.join("quest_log_text_native.json");
    println!("cargo:rerun-if-changed={}", path.display());
    #[derive(Deserialize)]
    struct RawItemText {
        name: Vec<u8>,
        pocket: u16,
        move_id: Option<u16>,
    }
    #[derive(Deserialize)]
    struct RawTrainerText {
        name: Vec<u8>,
        class: u16,
    }
    #[derive(Deserialize)]
    struct RawTables {
        templates: BTreeMap<String, Vec<u8>>,
        species: Vec<Option<Vec<u8>>>,
        moves: Vec<Option<Vec<u8>>>,
        items: Vec<Option<RawItemText>>,
        trainers: Vec<Option<RawTrainerText>>,
        map_names: Vec<Vec<u8>>,
        tables: BTreeMap<String, Vec<serde_json::Value>>,
        constants: BTreeMap<String, u16>,
        charmap: BTreeMap<String, Vec<u8>>,
    }
    let raw: RawTables =
        serde_json::from_slice(&fs::read(&path).expect("read quest_log_text_native.json"))
            .expect("parse quest_log_text_native.json");

    let mut code = String::new();
    let _ = writeln!(code, "struct StaticItemText {{ name: &'static [u8], pocket: u16, move_id: Option<u16> }}");
    let _ = writeln!(code, "struct StaticTrainerText {{ name: &'static [u8], class: u16 }}");

    let _ = writeln!(code, "static STATIC_QL_TEMPLATES: &[(&str, &[u8])] = &[");
    for (k, v) in &raw.templates {
        let _ = writeln!(code, "    ({k:?}, &{v:?}),");
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_SPECIES: &[Option<&[u8]>] = &[");
    for opt in &raw.species {
        match opt {
            Some(v) => { let _ = writeln!(code, "    Some(&{v:?}),"); }
            None => code.push_str("    None,\n"),
        }
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_MOVES: &[Option<&[u8]>] = &[");
    for opt in &raw.moves {
        match opt {
            Some(v) => { let _ = writeln!(code, "    Some(&{v:?}),"); }
            None => code.push_str("    None,\n"),
        }
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_ITEMS: &[Option<StaticItemText>] = &[");
    for opt in &raw.items {
        match opt {
            Some(it) => {
                let _ = writeln!(
                    code,
                    "    Some(StaticItemText {{ name: &{:?}, pocket: {}, move_id: {:?} }}),",
                    it.name, it.pocket, it.move_id
                );
            }
            None => code.push_str("    None,\n"),
        }
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_TRAINERS: &[Option<StaticTrainerText>] = &[");
    for opt in &raw.trainers {
        match opt {
            Some(tr) => {
                let _ = writeln!(
                    code,
                    "    Some(StaticTrainerText {{ name: &{:?}, class: {} }}),",
                    tr.name, tr.class
                );
            }
            None => code.push_str("    None,\n"),
        }
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_MAP_NAMES: &[&[u8]] = &[");
    for v in &raw.map_names {
        let _ = writeln!(code, "    &{v:?},");
    }
    code.push_str("];\n");

    let mut str_tables: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut num_tables: BTreeMap<&str, Vec<u16>> = BTreeMap::new();
    for (k, vals) in &raw.tables {
        if vals.first().and_then(|v| v.as_str()).is_some() {
            str_tables.insert(k.as_str(), vals.iter().map(|v| v.as_str().unwrap()).collect());
        } else {
            num_tables.insert(k.as_str(), vals.iter().map(|v| v.as_u64().unwrap() as u16).collect());
        }
    }
    let _ = writeln!(code, "static STATIC_QL_STR_TABLES: &[(&str, &[&str])] = &[");
    for (k, vals) in &str_tables {
        let _ = writeln!(code, "    ({k:?}, &{vals:?}),");
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_NUM_TABLES: &[(&str, &[u16])] = &[");
    for (k, vals) in &num_tables {
        let _ = writeln!(code, "    ({k:?}, &{vals:?}),");
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_CONSTANTS: &[(&str, u16)] = &[");
    for (k, v) in &raw.constants {
        let _ = writeln!(code, "    ({k:?}, {v}),");
    }
    code.push_str("];\n");

    let mut single_charmap: BTreeMap<char, Vec<u8>> = BTreeMap::new();
    let mut rev: [Option<&str>; 256] = [None; 256];
    for (k, seq) in &raw.charmap {
        if seq.len() == 1 {
            rev[seq[0] as usize] = Some(k.as_str());
        }
        let mut chars = k.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            single_charmap.insert(ch, seq.clone());
        }
    }
    let _ = writeln!(code, "static STATIC_QL_CHARMAP: &[(char, &[u8])] = &[");
    for (ch, seq) in &single_charmap {
        let _ = writeln!(code, "    ({ch:?}, &{seq:?}),");
    }
    code.push_str("];\n");

    let _ = writeln!(code, "static STATIC_QL_REV: [Option<&str>; 256] = [");
    for entry in &rev {
        match entry {
            Some(s) => { let _ = writeln!(code, "    Some({s:?}),"); }
            None => code.push_str("    None,\n"),
        }
    }
    code.push_str("];\n");

    fs::write(out_dir.join("static_quest_log_text.rs"), code).unwrap();
}

fn generate_static_move_display_names(assets_dir: &Path, out_dir: &Path) {
    let path = assets_dir.join("easy_chat_native/writer-groups.json");
    println!("cargo:rerun-if-changed={}", path.display());
    #[derive(Deserialize)]
    struct RawGroup {
        id: String,
        words: Vec<String>,
    }
    let groups: Vec<RawGroup> =
        serde_json::from_slice(&fs::read(&path).expect("read writer-groups.json"))
            .expect("parse writer-groups.json");
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for gid in ["MOVE_1", "MOVE_2"] {
        if let Some(g) = groups.iter().find(|g| g.id == gid) {
            for word in &g.words {
                let key: String = word
                    .chars()
                    .filter(|c| !matches!(c, '_' | ' ' | '-'))
                    .collect();
                map.insert(key, word.clone());
            }
        }
    }
    let mut code = format!(
        "static STATIC_MOVE_DISPLAY_NAMES: [(&str, &str); {}] = [\n",
        map.len()
    );
    for (k, v) in &map {
        let _ = writeln!(code, "    ({k:?}, {v:?}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_move_display_names.rs"), code).unwrap();
}

fn generate_static_trainer_common(assets_dir: &Path, out_dir: &Path) {
    let path = assets_dir.join("trainer_common_native/trainer_battle.inc");
    println!("cargo:rerun-if-changed={}", path.display());
    let src = fs::read_to_string(&path).expect("read trainer_battle.inc");
    let mut blocks: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for raw in src.lines() {
        let line = raw.split('@').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        if let Some(label) = line.strip_suffix("::") {
            if let Some(prev) = &current {
                let rows = blocks.get_mut(prev).unwrap();
                if !prev.starts_with("Movement_")
                    && rows.last().is_some_and(|(cmd, _)| {
                        !matches!(
                            cmd.as_str(),
                            "goto" | "end" | "return" | "gotopostbattlescript" | "gotobeatenscript"
                        )
                    })
                {
                    rows.push(("goto".to_string(), vec![label.to_string()]));
                }
            }
            blocks.insert(label.to_string(), Vec::new());
            current = Some(label.to_string());
            continue;
        }
        let Some(label) = &current else { continue };
        let (cmd, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let args: Vec<String> = rest
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        blocks
            .get_mut(label)
            .unwrap()
            .push((cmd.to_string(), args));
    }

    let mut code = String::from(
        "#[cfg(target_os = \"none\")]\n\
         pub fn trainer_common_statements(label: &str) -> Option<&'static [Stmt]> {\n\
             static BLOCKS: &[(&str, &[Stmt])] = &[\n",
    );
    for (label, rows) in &blocks {
        let _ = writeln!(code, "        ({label:?}, &[");
        for (cmd, args) in rows {
            let _ = write!(code, "            Stmt {{ cmd: {cmd:?}, args: &[");
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    code.push_str(", ");
                }
                let _ = write!(code, "{a:?}");
            }
            code.push_str("] },\n");
        }
        code.push_str("        ]),\n");
    }
    code.push_str(
        "    ];\n\
             BLOCKS.binary_search_by_key(&label, |&(k, _)| k).ok().map(|i| BLOCKS[i].1)\n\
         }\n",
    );
    fs::write(out_dir.join("static_trainer_common.rs"), code).unwrap();
}

include!("build_static_tables.rs");

fn generate_static_cries_meta(manifest_dir: &Path, out_dir: &Path) {
    let cries_gen_path = manifest_dir.join("src/cries_gen.rs");
    println!("cargo:rerun-if-changed={}", cries_gen_path.display());
    let src = fs::read_to_string(&cries_gen_path).expect("read src/cries_gen.rs");
    let mut code = String::from(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct CryFile {\n\
             pub species: &'static str,\n\
             pub cry_id: u16,\n\
             pub rate: u32,\n\
             pub frames: u32,\n\
             pub bytes: u32,\n\
             pub wav: &'static [u8],\n\
         }\n\
         pub static CRY_FILES: &[CryFile] = &[\n",
    );
    for block in src.split("CryFile {").skip(1) {
        let end = block.find('}').expect("CryFile closing brace");
        let body = &block[..end];
        let mut species = "";
        let mut cry_id = 0u16;
        let mut rate = 10512u32;
        let mut frames = 0u32;
        let mut bytes = 0u32;
        for line in body.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("species:") {
                let first = rest.find('"').unwrap() + 1;
                let last = rest.rfind('"').unwrap();
                species = &rest[first..last];
            } else if let Some(rest) = line.strip_prefix("cry_id:") {
                cry_id = rest.trim().trim_end_matches(',').parse().unwrap();
            } else if let Some(rest) = line.strip_prefix("rate:") {
                rate = rest.trim().trim_end_matches(',').parse().unwrap();
            } else if let Some(rest) = line.strip_prefix("frames:") {
                frames = rest.trim().trim_end_matches(',').parse().unwrap();
            } else if let Some(rest) = line.strip_prefix("bytes:") {
                bytes = rest.trim().trim_end_matches(',').parse().unwrap();
            }
        }
        let _ = writeln!(
            code,
            "    CryFile {{ species: {species:?}, cry_id: {cry_id}, rate: {rate}, frames: {frames}, bytes: {bytes}, wav: &[] }},"
        );
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_cries_meta.rs"), code).unwrap();
}

fn generate_studio_audio(assets_dir: &Path, out_dir: &Path) {
    if env::var("CARGO_FEATURE_STUDIO").is_err() {
        fs::write(
            out_dir.join("studio_audio_files.rs"),
            "pub static FILES: &[(&str, &[u8])] = &[];\n",
        )
        .unwrap();
        return;
    }
    let dir = assets_dir.join("editor/audio");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed={}", dir.with_extension("json").display());
    let mut files = Vec::new();
    if dir.exists() {
        for entry in fs::read_dir(&dir).expect("Studio audio directory") {
            let file = entry.unwrap().path();
            if file.extension().and_then(|s| s.to_str()) == Some("wav") {
                files.push(file);
            }
        }
    }
    files.sort();
    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for file in files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        println!("cargo:rerun-if-changed={}", file.display());
        let _ = writeln!(code, "({name:?}, include_bytes!({:?})),", file.to_str().unwrap());
    }
    code.push_str("];\n");
    fs::write(out_dir.join("studio_audio_files.rs"), code).unwrap();
}

struct StrPool {
    buf: String,
    seen: HashMap<String, (u32, u32)>,
}

impl StrPool {
    fn new() -> Self {
        Self {
            buf: String::new(),
            seen: HashMap::new(),
        }
    }

    fn intern(&mut self, s: &str) -> (u32, u32) {
        if let Some(&span) = self.seen.get(s) {
            return span;
        }
        let off = u32::try_from(self.buf.len()).expect("str pool offset fits u32");
        let len = u32::try_from(s.len()).expect("str len fits u32");
        self.buf.push_str(s);
        self.seen.insert(s.to_owned(), (off, len));
        (off, len)
    }
}

struct BytePool {
    buf: Vec<u8>,
    seen: HashMap<Vec<u8>, (u32, u32)>,
}

impl BytePool {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            seen: HashMap::new(),
        }
    }

    fn intern(&mut self, bytes: &[u8]) -> (u32, u32) {
        if let Some(&span) = self.seen.get(bytes) {
            return span;
        }
        let off = u32::try_from(self.buf.len()).expect("byte pool offset fits u32");
        let len = u32::try_from(bytes.len()).expect("byte len fits u32");
        self.buf.extend_from_slice(bytes);
        self.seen.insert(bytes.to_vec(), (off, len));
        (off, len)
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn sort_and_assert_unique_hashes(rows: &mut [(u64, u32, u32)], table_name: &str) {
    rows.sort_by_key(|r| r.0);
    for w in rows.windows(2) {
        assert!(
            w[0].0 < w[1].0,
            "64-bit FNV-1a hash collision in {table_name}: {:#018x}",
            w[0].0
        );
    }
}

fn generate_static_text_lines(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct Raw {
        #[serde(default)]
        lines: BTreeMap<String, String>,
        #[serde(default)]
        braille: BTreeMap<String, String>,
    }

    let path = assets_dir.join("text/lines.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let raw: Raw = serde_json::from_str(&fs::read_to_string(&path).expect("read text/lines.json"))
        .expect("parse text/lines.json");

    let mut pool = StrPool::new();
    let mut lines_entries = Vec::with_capacity(raw.lines.len());
    for (k, v) in &raw.lines {
        let vs = pool.intern(v);
        lines_entries.push((fnv1a_64(k.as_bytes()), vs.0, vs.1));
    }
    sort_and_assert_unique_hashes(&mut lines_entries, "STATIC_LINES");

    let mut braille_entries = Vec::with_capacity(raw.braille.len());
    for (k, v) in &raw.braille {
        let vs = pool.intern(v);
        braille_entries.push((fnv1a_64(k.as_bytes()), vs.0, vs.1));
    }
    sort_and_assert_unique_hashes(&mut braille_entries, "STATIC_BRAILLE");

    let blob_path = out_dir.join("static_text_lines_blob.txt");
    fs::write(&blob_path, &pool.buf).unwrap();

    let mut code = String::with_capacity(lines_entries.len() * 36 + 1024);
    let _ = writeln!(
        code,
        "static TEXT_LINES_BLOB: &str = include_str!({:?});",
        blob_path.to_str().unwrap()
    );
    code.push_str("static STATIC_LINES: &[(u64, u32, u32)] = &[\n");
    for (kh, vo, vl) in lines_entries {
        let _ = writeln!(code, "({kh:#018x},{vo},{vl}),");
    }
    code.push_str("];\nstatic STATIC_BRAILLE: &[(u64, u32, u32)] = &[\n");
    for (kh, vo, vl) in braille_entries {
        let _ = writeln!(code, "({kh:#018x},{vo},{vl}),");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_text_lines.rs"), code).unwrap();
}

fn generate_static_field_text_native(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawTables {
        templates: BTreeMap<String, Vec<u8>>,
        charmap: BTreeMap<String, Vec<u8>>,
    }
    #[derive(Deserialize)]
    struct RawLines {
        #[serde(default)]
        lines: BTreeMap<String, String>,
    }

    let templates_path = assets_dir.join("field_message_native/templates.json");
    let baseline_path = assets_dir.join("field_message_native/original-source-baseline.json");
    let lines_path = assets_dir.join("text/lines.json");
    println!("cargo:rerun-if-changed={}", templates_path.display());
    println!("cargo:rerun-if-changed={}", baseline_path.display());
    println!("cargo:rerun-if-changed={}", lines_path.display());

    let tables: RawTables = serde_json::from_str(
        &fs::read_to_string(&templates_path).expect("read templates.json"),
    )
    .expect("parse templates.json");
    let baseline: BTreeMap<String, String> = serde_json::from_str(
        &fs::read_to_string(&baseline_path).expect("read original-source-baseline.json"),
    )
    .expect("parse original-source-baseline.json");

    let is_gba = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("none");
    let mut byte_pool = BytePool::new();

    let mut template_rows = Vec::with_capacity(tables.templates.len());
    for (k, v) in &tables.templates {
        let bs = byte_pool.intern(v);
        template_rows.push((fnv1a_64(k.as_bytes()), bs.0, bs.1));
    }
    sort_and_assert_unique_hashes(&mut template_rows, "STATIC_TEMPLATES");

    let mut charmap_rows = Vec::with_capacity(tables.charmap.len());
    for (k, v) in &tables.charmap {
        let bs = byte_pool.intern(v);
        charmap_rows.push((fnv1a_64(k.as_bytes()), bs.0, bs.1));
    }
    sort_and_assert_unique_hashes(&mut charmap_rows, "STATIC_CHARMAP");

    let byte_blob_path = out_dir.join("static_field_text_bytes.bin");
    fs::write(&byte_blob_path, &byte_pool.buf).unwrap();

    let mut code = String::with_capacity((template_rows.len() + charmap_rows.len()) * 36 + 4096);
    let _ = writeln!(
        code,
        "static FIELD_TEXT_BYTE_BLOB: &[u8] = include_bytes!({:?});",
        byte_blob_path.to_str().unwrap()
    );
    code.push_str("static STATIC_TEMPLATES: &[(u64, u32, u32)] = &[\n");
    for (kh, bo, bl) in template_rows {
        let _ = writeln!(code, "({kh:#018x},{bo},{bl}),");
    }
    code.push_str("];\nstatic STATIC_CHARMAP: &[(u64, u32, u32)] = &[\n");
    for (kh, bo, bl) in charmap_rows {
        let _ = writeln!(code, "({kh:#018x},{bo},{bl}),");
    }
    code.push_str("];\n");

    if is_gba {
        let raw_lines: RawLines =
            serde_json::from_str(&fs::read_to_string(&lines_path).expect("read text/lines.json"))
                .expect("parse text/lines.json");
        let mut changed_hashes = Vec::new();
        for (k, orig) in &baseline {
            if raw_lines.lines.get(k) != Some(orig) {
                changed_hashes.push(fnv1a_64(k.as_bytes()));
            }
        }
        for k in raw_lines.lines.keys() {
            if !baseline.contains_key(k) {
                changed_hashes.push(fnv1a_64(k.as_bytes()));
            }
        }
        changed_hashes.sort_unstable();
        changed_hashes.dedup();
        code.push_str("static STATIC_GBA_CHANGED_LABELS: &[u64] = &[\n");
        for kh in changed_hashes {
            let _ = writeln!(code, "{kh:#018x},");
        }
        code.push_str("];\n");
    } else {
        let mut str_pool = StrPool::new();
        let mut baseline_rows = Vec::with_capacity(baseline.len());
        for (k, v) in &baseline {
            let vs = str_pool.intern(v);
            baseline_rows.push((fnv1a_64(k.as_bytes()), vs.0, vs.1));
        }
        sort_and_assert_unique_hashes(&mut baseline_rows, "STATIC_ORIGINAL_SOURCES");
        let str_blob_path = out_dir.join("static_field_text_strs.txt");
        fs::write(&str_blob_path, &str_pool.buf).unwrap();
        let _ = writeln!(
            code,
            "static FIELD_TEXT_STR_BLOB: &str = include_str!({:?});",
            str_blob_path.to_str().unwrap()
        );
        code.push_str("static STATIC_ORIGINAL_SOURCES: &[(u64, u32, u32)] = &[\n");
        for (kh, vo, vl) in baseline_rows {
            let _ = writeln!(code, "({kh:#018x},{vo},{vl}),");
        }
        code.push_str("];\n");
    }
    fs::write(out_dir.join("static_field_text_native.rs"), code).unwrap();
}

fn generate_static_move_anims(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum RawOperand {
        Num(i32),
        Sym(String),
    }

    #[derive(Deserialize)]
    struct RawMoveEntry {
        id: usize,
        entry: String,
    }

    #[derive(Deserialize)]
    struct RawRetiredMove {
        index: usize,
        save_policy: String,
    }

    #[derive(Deserialize)]
    struct RawDb {
        moves: BTreeMap<String, RawMoveEntry>,
        labels: BTreeMap<String, Vec<Vec<RawOperand>>>,
        #[serde(default)]
        label_order: Vec<String>,
        #[serde(default)]
        aliases: BTreeMap<String, String>,
        #[serde(default)]
        retired: BTreeMap<String, RawRetiredMove>,
    }

    let path = assets_dir.join("move_anims.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let raw: RawDb = serde_json::from_str(&fs::read_to_string(&path).expect("read move_anims.json"))
        .expect("parse move_anims.json");

    let mut code = String::with_capacity(1024 * 512);
    code.push_str("static STATIC_CMDS: &[AnimCmd] = &[\n");
    let mut label_spans = Vec::with_capacity(raw.labels.len());
    let mut cmd_count = 0usize;
    for (label_name, cmds) in &raw.labels {
        let cmd_start = cmd_count;
        for cmd in cmds {
            code.push_str("AnimCmd(std::borrow::Cow::Borrowed(&[");
            for op in cmd {
                match op {
                    RawOperand::Num(n) => {
                        let _ = write!(code, "Operand::Num({n}),");
                    }
                    RawOperand::Sym(s) => {
                        let _ = write!(code, "Operand::StaticSym({s:?}),");
                    }
                }
            }
            code.push_str("])),\n");
            cmd_count += 1;
        }
        let cmd_end = cmd_count;
        label_spans.push((label_name.as_str(), cmd_start, cmd_end));
    }
    code.push_str("];\nstatic STATIC_MOVES: &[(&str, usize, &str)] = &[\n");
    for (name, m) in &raw.moves {
        let _ = writeln!(code, "({name:?},{},{:?}),", m.id, m.entry);
    }
    code.push_str("];\nstatic STATIC_LABELS: &[(&str, usize, usize)] = &[\n");
    for (label_name, start, end) in label_spans {
        let _ = writeln!(code, "({label_name:?},{start},{end}),");
    }
    let mut next_pairs: Vec<(&str, &str)> = Vec::new();
    for window in raw.label_order.windows(2) {
        let cur = window[0].as_str();
        let next = window[1].as_str();
        if raw.labels.contains_key(next) {
            next_pairs.push((cur, next));
        }
    }
    next_pairs.sort_by_key(|(cur, _)| *cur);
    next_pairs.dedup_by_key(|(cur, _)| *cur);
    code.push_str("];\nstatic STATIC_LABEL_NEXT: &[(&str, &str)] = &[\n");
    for (cur, next) in next_pairs {
        let _ = writeln!(code, "({cur:?},{next:?}),");
    }
    code.push_str("];\npub(crate) static STATIC_MOVE_ALIASES: &[(&str, &str)] = &[\n");
    for (k, v) in &raw.aliases {
        let _ = writeln!(code, "({k:?},{v:?}),");
    }
    code.push_str("];\npub(crate) static STATIC_RETIRED_MOVES: &[(&str, usize, &str)] = &[\n");
    for (k, r) in &raw.retired {
        let _ = writeln!(code, "({k:?},{},{:?}),", r.index, r.save_policy);
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_move_anims.rs"), code).unwrap();
}

fn generate_static_move_anim_gfx(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawTagGfx {
        off: usize,
        tiles: usize,
        pal: Vec<[u8; 3]>,
    }

    #[derive(Deserialize)]
    struct RawAnimFrame {
        off: i32,
        dur: i32,
        #[serde(default)]
        hf: bool,
        #[serde(default)]
        vf: bool,
    }

    #[derive(Deserialize)]
    #[serde(tag = "op", rename_all = "lowercase")]
    enum RawAffineOp {
        Frame { x: i32, y: i32, rot: i32, dur: i32 },
        Jump { target: i32 },
        Loop { count: i32 },
        End,
    }

    #[derive(Deserialize)]
    struct RawAffineGfx {
        table: String,
        variants: Vec<Vec<RawAffineOp>>,
    }

    #[derive(Deserialize)]
    struct RawTemplateGfx {
        tag: String,
        w: u32,
        h: u32,
        #[serde(default)]
        blend: bool,
        #[serde(default)]
        double_size: bool,
        variants: Vec<Vec<RawAnimFrame>>,
        #[serde(rename = "loop", default)]
        loops: bool,
        #[serde(default)]
        affine: Option<RawAffineGfx>,
    }

    #[derive(Deserialize)]
    struct RawGfxIndex {
        tags: BTreeMap<String, RawTagGfx>,
        templates: BTreeMap<String, RawTemplateGfx>,
    }

    let path = assets_dir.join("move_anim_sprites.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let raw: RawGfxIndex = serde_json::from_str(
        &fs::read_to_string(&path).expect("read move_anim_sprites.json"),
    )
    .expect("parse move_anim_sprites.json");

    let mut code = String::with_capacity(131072);
    code.push_str("static STATIC_TAGS: &[(&str, TagGfx)] = &[\n");
    for (name, t) in &raw.tags {
        let _ = write!(code, "({name:?}, TagGfx{{off:{},tiles:{},pal:&[", t.off, t.tiles);
        for [r, g, b] in &t.pal {
            let _ = write!(code, "[{r},{g},{b}],");
        }
        code.push_str("]}),\n");
    }
    code.push_str("];\nstatic STATIC_TEMPLATES: &[(&str, TemplateGfx)] = &[\n");
    for (name, tmpl) in &raw.templates {
        let _ = write!(
            code,
            "({name:?}, TemplateGfx{{tag:{:?},w:{},h:{},blend:{},double_size:{},variants:&[",
            tmpl.tag, tmpl.w, tmpl.h, tmpl.blend, tmpl.double_size
        );
        for v in &tmpl.variants {
            code.push_str("&[");
            for f in v {
                let _ = write!(
                    code,
                    "AnimFrame{{off:{},dur:{},hf:{},vf:{}}},",
                    f.off, f.dur, f.hf, f.vf
                );
            }
            code.push_str("],");
        }
        let _ = write!(code, "],loops:{},affine:", tmpl.loops);
        match &tmpl.affine {
            None => code.push_str("None"),
            Some(aff) => {
                let _ = write!(code, "Some(AffineGfx{{table:{:?},variants:&[", aff.table);
                for v in &aff.variants {
                    code.push_str("&[");
                    for op in v {
                        match op {
                            RawAffineOp::Frame { x, y, rot, dur } => {
                                let _ = write!(
                                    code,
                                    "AffineOp::Frame{{x:{x},y:{y},rot:{rot},dur:{dur}}},"
                                );
                            }
                            RawAffineOp::Jump { target } => {
                                let _ = write!(code, "AffineOp::Jump{{target:{target}}},");
                            }
                            RawAffineOp::Loop { count } => {
                                let _ = write!(code, "AffineOp::Loop{{count:{count}}},");
                            }
                            RawAffineOp::End => {
                                code.push_str("AffineOp::End,");
                            }
                        }
                    }
                    code.push_str("],");
                }
                code.push_str("]})");
            }
        }
        code.push_str("}),\n");
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_move_anim_gfx.rs"), code).unwrap();
}

struct BlobDedup {
    buf: Vec<u8>,
    seen: HashMap<Vec<u8>, u32>,
}

impl BlobDedup {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            seen: HashMap::new(),
        }
    }

    fn intern(&mut self, bytes: &[u8]) -> u32 {
        if let Some(&off) = self.seen.get(bytes) {
            return off;
        }
        let off = self.buf.len() as u32;
        self.buf.extend_from_slice(bytes);
        self.seen.insert(bytes.to_vec(), off);
        off
    }

    fn intern_aligned4(&mut self, bytes: &[u8]) -> u32 {
        if let Some(&off) = self.seen.get(bytes) {
            if off % 4 == 0 {
                return off;
            }
        }
        while self.buf.len() % 4 != 0 {
            self.buf.push(0);
        }
        let off = self.buf.len() as u32;
        self.buf.extend_from_slice(bytes);
        self.seen.insert(bytes.to_vec(), off);
        off
    }
}

fn rle_encode_packbits(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 2);
    let mut i = 0usize;
    let n = data.len();
    while i < n {
        let mut run = 1usize;
        while i + run < n && run < 130 && data[i + run] == data[i] {
            run += 1;
        }
        if run >= 3 {
            out.push(128 + (run - 3) as u8);
            out.push(data[i]);
            i += run;
        } else {
            let lit_start = i;
            while i < n && (i - lit_start) < 128 {
                let mut r = 1usize;
                while i + r < n && r < 3 && data[i + r] == data[i] {
                    r += 1;
                }
                if r >= 3 {
                    break;
                }
                i += 1;
            }
            out.push(((i - lit_start) - 1) as u8);
            out.extend_from_slice(&data[lit_start..i]);
        }
    }
    out
}

struct RgbaPacker {
    blob: BlobDedup,
    pals: BlobDedup,
    sprite_blob: BlobDedup,
    sprite_pals: BlobDedup,
}

impl RgbaPacker {
    fn new() -> Self {
        Self {
            blob: BlobDedup::new(),
            pals: BlobDedup::new(),
            sprite_blob: BlobDedup::new(),
            sprite_pals: BlobDedup::new(),
        }
    }

    fn pack_rgba_expr(&mut self, rgba: &[u8], allow_rle: bool) -> String {
        assert_eq!(rgba.len() % 4, 0, "RGBA buffer length must be multiple of 4");
        let px_count = rgba.len() / 4;
        let mut pal_map: HashMap<[u8; 4], usize> = HashMap::with_capacity(32);
        let mut pal_bytes: Vec<u8> = Vec::with_capacity(128);
        for chunk in rgba.chunks_exact(4) {
            let c = [chunk[0], chunk[1], chunk[2], chunk[3]];
            let next_idx = pal_bytes.len() / 4;
            if let std::collections::hash_map::Entry::Vacant(e) = pal_map.entry(c) {
                e.insert(next_idx);
                pal_bytes.extend_from_slice(&c);
                if pal_bytes.len() > 256 * 4 {
                    break;
                }
            }
        }
        let color_count = pal_bytes.len() / 4;
        if color_count > 256 {
            let data_off = self.blob.intern_aligned4(rgba);
            return format!(
                "PackedRgba::new({}, 0, {}, {}, MODE_RAW)",
                px_count,
                data_off,
                rgba.len()
            );
        }
        let pal_off = self.pals.intern_aligned4(&pal_bytes);
        if color_count <= 16 {
            let mut nibbles = vec![0u8; px_count.div_ceil(2)];
            for (p, chunk) in rgba.chunks_exact(4).enumerate() {
                let idx = pal_map[&[chunk[0], chunk[1], chunk[2], chunk[3]]] as u8;
                if p & 1 == 0 {
                    nibbles[p >> 1] = idx << 4;
                } else {
                    nibbles[p >> 1] |= idx;
                }
            }
            if allow_rle {
                let rle = rle_encode_packbits(&nibbles);
                if rle.len() < nibbles.len() {
                    let data_off = self.blob.intern(&rle);
                    return format!(
                        "PackedRgba::new({}, {}, {}, {}, MODE_4BPP_RLE)",
                        px_count,
                        pal_off,
                        data_off,
                        rle.len()
                    );
                }
            }
            let data_off = self.blob.intern(&nibbles);
            format!(
                "PackedRgba::new({}, {}, {}, {}, MODE_4BPP)",
                px_count,
                pal_off,
                data_off,
                nibbles.len()
            )
        } else {
            let mut indices = Vec::with_capacity(px_count);
            for chunk in rgba.chunks_exact(4) {
                indices.push(pal_map[&[chunk[0], chunk[1], chunk[2], chunk[3]]] as u8);
            }
            if allow_rle {
                let rle = rle_encode_packbits(&indices);
                if rle.len() < indices.len() {
                    let data_off = self.blob.intern(&rle);
                    return format!(
                        "PackedRgba::new({}, {}, {}, {}, MODE_8BPP_RLE)",
                        px_count,
                        pal_off,
                        data_off,
                        rle.len()
                    );
                }
            }
            let data_off = self.blob.intern(&indices);
            format!(
                "PackedRgba::new({}, {}, {}, {}, MODE_8BPP)",
                px_count,
                pal_off,
                data_off,
                indices.len()
            )
        }
    }

    fn pack_sprite_expr(&mut self, rgba: &[u8], width: usize, height: usize) -> String {
        assert_eq!(rgba.len(), width * height * 4);
        let px_count = width * height;
        let mut pal_map: HashMap<[u8; 4], usize> = HashMap::with_capacity(32);
        let mut pal_bytes: Vec<u8> = Vec::with_capacity(128);
        for chunk in rgba.chunks_exact(4) {
            let c = [chunk[0], chunk[1], chunk[2], chunk[3]];
            let next_idx = pal_bytes.len() / 4;
            if let std::collections::hash_map::Entry::Vacant(e) = pal_map.entry(c) {
                e.insert(next_idx);
                pal_bytes.extend_from_slice(&c);
            }
        }
        let color_count = pal_bytes.len() / 4;
        assert!(color_count <= 256, "sprite sheet exceeded 256 unique RGBA colors");
        let pal_off = self.sprite_pals.intern(&pal_bytes);
        if color_count <= 16 {
            let mut nibbles = vec![0u8; px_count.div_ceil(2)];
            for (p, chunk) in rgba.chunks_exact(4).enumerate() {
                let idx = pal_map[&[chunk[0], chunk[1], chunk[2], chunk[3]]] as u8;
                if p & 1 == 0 {
                    nibbles[p >> 1] = idx << 4;
                } else {
                    nibbles[p >> 1] |= idx;
                }
            }
            let data_off = self.sprite_blob.intern(&nibbles);
            format!(
                "PackedSpriteDesc {{ width: {width}, height: {height}, pal_off: {pal_off}, data_off: {data_off}, bpp: 4 }}"
            )
        } else {
            let mut indices = Vec::with_capacity(px_count);
            for chunk in rgba.chunks_exact(4) {
                indices.push(pal_map[&[chunk[0], chunk[1], chunk[2], chunk[3]]] as u8);
            }
            let data_off = self.sprite_blob.intern(&indices);
            format!(
                "PackedSpriteDesc {{ width: {width}, height: {height}, pal_off: {pal_off}, data_off: {data_off}, bpp: 8 }}"
            )
        }
    }
}

fn parse_gen_entries(section: &str) -> Vec<(String, usize, usize, String)> {
    let mut out = Vec::new();
    for block in section.split("name: \"").skip(1) {
        let Some((name, rest)) = block.split_once('"') else { continue };
        let Some((_, w_rest)) = rest.split_once("width: ") else { continue };
        let Some((w_str, h_rest0)) = w_rest.split_once(',') else { continue };
        let Some((_, h_rest)) = h_rest0.split_once("height: ") else { continue };
        let Some((h_str, p_rest0)) = h_rest.split_once(',') else { continue };
        let Some((_, p_rest)) = p_rest0.split_once("include_bytes!(\"../../../assets/") else { continue };
        let Some((rel_path, _)) = p_rest.split_once("\")") else { continue };
        out.push((
            name.to_string(),
            w_str.trim().parse().expect("width int"),
            h_str.trim().parse().expect("height int"),
            rel_path.to_string(),
        ));
    }
    out
}

fn read_asset(assets_dir: &Path, rel: &str) -> Vec<u8> {
    let p = assets_dir.join(rel);
    println!("cargo:rerun-if-changed={}", p.display());
    fs::read(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

fn generate_static_move_anim_bgs(assets_dir: &Path, out_dir: &Path) {
    #[derive(Deserialize)]
    struct RawMoveAnimBgEntry {
        id: u8,
        palette_bank: u8,
        indexed_offset: usize,
        screen_offset: usize,
        screen_len: usize,
        palette: [u16; 16],
    }

    let entries: Vec<RawMoveAnimBgEntry> =
        serde_json::from_slice(&read_asset(assets_dir, "move_anim_bgs.json"))
            .expect("parse move_anim_bgs.json");
    let indexed_raw = read_asset(assets_dir, "move_anim_bgs_indexed.bin");
    let screen_raw = read_asset(assets_dir, "move_anim_bgs_screen.bin");
    let stat_mask_raw = read_asset(assets_dir, "stat_change_mask.bin");
    assert_eq!(stat_mask_raw.len(), 2 * 65536);

    let mut tiles_blob: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut tile_lookup: HashMap<[u8; 32], u16> = HashMap::with_capacity(2048);
    let mut maps_blob: Vec<u8> = Vec::with_capacity(96 * 1024);

    fn intern_tile(
        tiles_blob: &mut Vec<u8>,
        tile_lookup: &mut HashMap<[u8; 32], u16>,
        rows: &[[u8; 8]; 8],
        bank: u8,
    ) -> u16 {
        assert!(bank <= 3, "move_anim_bg tile palette bank {bank} > 3");
        for (vf_idx, vf) in [false, true].into_iter().enumerate() {
            for (hf_idx, hf) in [false, true].into_iter().enumerate() {
                let mut g = [0u8; 32];
                for py in 0..8 {
                    let ry = if vf { 7 - py } else { py };
                    for px in (0..8).step_by(2) {
                        let rx0 = if hf { 7 - px } else { px };
                        let rx1 = if hf { 7 - (px + 1) } else { px + 1 };
                        g[py * 4 + px / 2] = (rows[ry][rx0] & 0x0F) | ((rows[ry][rx1] & 0x0F) << 4);
                    }
                }
                if let Some(&tid) = tile_lookup.get(&g) {
                    return tid
                        | ((hf_idx as u16) << 12)
                        | ((vf_idx as u16) << 13)
                        | ((bank as u16) << 14);
                }
            }
        }
        let mut g = [0u8; 32];
        for py in 0..8 {
            for px in (0..8).step_by(2) {
                g[py * 4 + px / 2] = (rows[py][px] & 0x0F) | ((rows[py][px + 1] & 0x0F) << 4);
            }
        }
        let tid = u16::try_from(tile_lookup.len()).expect("tile count u16");
        assert!(tid < 4096, "move_anim_bg unique 8x8 tiles exceeded 12-bit limit (4096)");
        tile_lookup.insert(g, tid);
        tiles_blob.extend_from_slice(&g);
        tid | ((bank as u16) << 14)
    }

    let decode_check = |tiles: &[u8], maps: &[u8], map_off: usize, cols: usize, x: usize, y: usize| -> (u8, u8) {
        let entry_off = map_off + ((y / 8) * cols + (x / 8)) * 2;
        let entry = u16::from_le_bytes([maps[entry_off], maps[entry_off + 1]]);
        let tid = (entry & 0x0FFF) as usize;
        let px = if (entry & 0x1000) != 0 { 7 - (x & 7) } else { x & 7 };
        let py = if (entry & 0x2000) != 0 { 7 - (y & 7) } else { y & 7 };
        let packed = tiles[tid * 32 + py * 4 + (px >> 1)];
        let idx = (packed >> ((px & 1) * 4)) & 0x0F;
        let bank = (entry >> 14) as u8;
        (idx, bank)
    };

    let mut static_rows = Vec::with_capacity(entries.len());
    for e in &entries {
        let idx_slice = &indexed_raw[e.indexed_offset..e.indexed_offset + 240 * 112];
        let idx_map_off = maps_blob.len();
        for ty in 0..14 {
            for tx in 0..30 {
                let mut rows = [[0u8; 8]; 8];
                for py in 0..8 {
                    for px in 0..8 {
                        let v = idx_slice[(ty * 8 + py) * 240 + tx * 8 + px];
                        assert!(v <= 15, "move_anim_bg indexed pixel > 15");
                        rows[py][px] = v;
                    }
                }
                let entry = intern_tile(&mut tiles_blob, &mut tile_lookup, &rows, 0);
                maps_blob.extend_from_slice(&entry.to_le_bytes());
            }
        }
        for y in 0..112 {
            for x in 0..240 {
                let (dec_idx, _) = decode_check(&tiles_blob, &maps_blob, idx_map_off, 30, x, y);
                assert_eq!(dec_idx, idx_slice[y * 240 + x], "move_anim_bg indexed mismatch id={}", e.id);
            }
        }

        let (has_screen, scr_map_off) = if e.screen_len == 0 {
            (false, 0usize)
        } else {
            assert_eq!(e.screen_len, 65536, "unexpected screen_len for id={}", e.id);
            let scr_slice = &screen_raw[e.screen_offset..e.screen_offset + 65536];
            let scr_off = maps_blob.len();
            for ty in 0..32 {
                for tx in 0..32 {
                    let mut rows = [[0u8; 8]; 8];
                    let bank = scr_slice[ty * 8 * 256 + tx * 8] >> 4;
                    for py in 0..8 {
                        for px in 0..8 {
                            let v = scr_slice[(ty * 8 + py) * 256 + tx * 8 + px];
                            assert_eq!(v >> 4, bank, "non-uniform tile bank in move_anim_bg id={}", e.id);
                            rows[py][px] = v & 0x0F;
                        }
                    }
                    let entry = intern_tile(&mut tiles_blob, &mut tile_lookup, &rows, bank);
                    maps_blob.extend_from_slice(&entry.to_le_bytes());
                }
            }
            for y in 0..256 {
                for x in 0..256 {
                    let (dec_idx, dec_bank) = decode_check(&tiles_blob, &maps_blob, scr_off, 32, x, y);
                    assert_eq!((dec_bank << 4) | dec_idx, scr_slice[y * 256 + x], "move_anim_bg screen mismatch id={}", e.id);
                }
            }
            (true, scr_off)
        };
        static_rows.push((e.id, e.palette_bank, idx_map_off as u32, scr_map_off as u32, has_screen, e.palette));
    }

    let stat_mask_map_off = maps_blob.len();
    for half in 0..2 {
        let half_slice = &stat_mask_raw[half * 65536..(half + 1) * 65536];
        let half_off = maps_blob.len();
        for ty in 0..32 {
            for tx in 0..32 {
                let mut rows = [[0u8; 8]; 8];
                for py in 0..8 {
                    for px in 0..8 {
                        let v = half_slice[(ty * 8 + py) * 256 + tx * 8 + px];
                        assert!(v <= 15);
                        rows[py][px] = v;
                    }
                }
                let entry = intern_tile(&mut tiles_blob, &mut tile_lookup, &rows, 0);
                maps_blob.extend_from_slice(&entry.to_le_bytes());
            }
        }
        for y in 0..256 {
            for x in 0..256 {
                let (dec_idx, _) = decode_check(&tiles_blob, &maps_blob, half_off, 32, x, y);
                assert_eq!(dec_idx, half_slice[y * 256 + x], "stat_change_mask mismatch half={half}");
            }
        }
    }

    let tiles_path = out_dir.join("static_move_anim_bg_tiles.bin");
    let maps_path = out_dir.join("static_move_anim_bg_maps.bin");
    fs::write(&tiles_path, &tiles_blob).unwrap();
    fs::write(&maps_path, &maps_blob).unwrap();

    let mut code = String::with_capacity(8192);
    let _ = writeln!(
        code,
        "static MOVE_ANIM_BG_TILES: &[u8] = include_bytes!({:?});",
        tiles_path.to_str().unwrap()
    );
    let _ = writeln!(
        code,
        "static MOVE_ANIM_BG_MAPS: &[u8] = include_bytes!({:?});",
        maps_path.to_str().unwrap()
    );
    let _ = writeln!(code, "const STAT_MASK_MAP_OFF: usize = {stat_mask_map_off};");
    code.push_str(
        "struct StaticMoveAnimBgMeta {\n\
         \x20   id: u8,\n\
         \x20   palette_bank: u8,\n\
         \x20   has_screen: bool,\n\
         \x20   idx_map_off: u32,\n\
         \x20   scr_map_off: u32,\n\
         \x20   palette: [u16; 16],\n\
         }\n\
         static STATIC_MOVE_ANIM_BGS: &[StaticMoveAnimBgMeta] = &[\n",
    );
    for (id, bank, io, so, hs, pal) in static_rows {
        let _ = writeln!(
            code,
            "    StaticMoveAnimBgMeta {{ id: {id}, palette_bank: {bank}, has_screen: {hs}, idx_map_off: {io}, scr_map_off: {so}, palette: {pal:?} }},",
        );
    }
    code.push_str("];\n");
    fs::write(out_dir.join("static_move_anim_bgs.rs"), code).unwrap();
}

fn generate_static_packed_rgba(manifest_dir: &Path, assets_dir: &Path, out_dir: &Path) {
    let mut packer = RgbaPacker::new();
    let mut code = String::with_capacity(262_144);
    let host_rle = env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("none");

    // 1. Object pictures (zero-heap random access)
    #[derive(Deserialize)]
    struct ObjPicInfo {
        width: usize,
        height: usize,
        offset: usize,
        size: usize,
    }
    #[derive(Deserialize)]
    struct ObjPicMeta {
        pictures: Vec<ObjPicInfo>,
    }
    let obj_meta_bytes = read_asset(assets_dir, "object_pictures.json");
    let obj_meta: ObjPicMeta = serde_json::from_slice(&obj_meta_bytes).expect("object_pictures.json");
    let obj_raw = read_asset(assets_dir, "object_pictures.bin");
    code.push_str("pub(crate) static STATIC_OBJECT_PICTURES: &[PackedSpriteDesc] = &[\n");
    for p in &obj_meta.pictures {
        let expr = packer.pack_sprite_expr(&obj_raw[p.offset..p.offset + p.size], p.width, p.height);
        let _ = writeln!(code, "    {expr},");
    }
    code.push_str("];\n");

    // 2. NPC sprites parsed from src/sprites_gen.rs + player sprites
    let sprites_gen_path = manifest_dir.join("src/sprites_gen.rs");
    println!("cargo:rerun-if-changed={}", sprites_gen_path.display());
    let sprites_gen_src = fs::read_to_string(&sprites_gen_path).expect("read sprites_gen.rs");
    code.push_str("pub(crate) static STATIC_NPC_SPRITES: &[(&str, PackedSpriteDesc)] = &[\n");
    for (name, w, h, rel) in parse_gen_entries(&sprites_gen_src) {
        let bytes = read_asset(assets_dir, &rel);
        let expr = packer.pack_sprite_expr(&bytes, w, h);
        let _ = writeln!(code, "    ({name:?}, {expr}),");
    }
    code.push_str("];\n");

    for (const_name, rel, w, h) in [
        ("PLAYER_WALK_MALE", "sprites/player.bin", 144usize, 32usize),
        ("PLAYER_WALK_FEMALE", "sprites/player_female.bin", 144, 32),
        ("PLAYER_FIELD_MOVE_MALE", "sprites/player_field_move.bin", 80, 32),
        ("PLAYER_FIELD_MOVE_FEMALE", "sprites/player_female_field_move.bin", 80, 32),
        ("PLAYER_SURF_MALE", "sprites/player_surf.bin", 48, 32),
        ("PLAYER_SURF_FEMALE", "sprites/player_female_surf.bin", 48, 32),
        ("SURF_BLOB_SPRITE", "sprites/surf_blob.bin", 192, 32),
    ] {
        let bytes = read_asset(assets_dir, rel);
        let expr = packer.pack_sprite_expr(&bytes, w, h);
        let _ = writeln!(code, "pub(crate) static {const_name}: PackedSpriteDesc = {expr};");
    }

    // 3. Icons, Battle Fronts, Battle Backs, Unown forms
    for (static_name, rel, chunk_bytes, allow_rle) in [
        ("POKEMON_ICON_FRAMES", "pokemon_icons.bin", 32 * 32 * 4, true),
        ("BATTLE_FRONT_SPRITES", "battle_fronts.bin", 64 * 64 * 4, host_rle),
        ("BATTLE_BACK_SPRITES", "battle_backs.bin", 64 * 64 * 4, host_rle),
        ("UNOWN_FRONT_SPRITES", "unown_fronts.bin", 64 * 64 * 4, host_rle),
        ("UNOWN_BACK_SPRITES", "unown_backs.bin", 64 * 64 * 4, host_rle),
        ("UNOWN_ICON_F0_SPRITES", "unown_icons.bin", 32 * 32 * 4, true),
        ("UNOWN_ICON_F1_SPRITES", "unown_icons_frame1.bin", 32 * 32 * 4, true),
    ] {
        let raw = read_asset(assets_dir, rel);
        assert_eq!(raw.len() % chunk_bytes, 0);
        let n = raw.len() / chunk_bytes;
        let _ = writeln!(code, "pub(crate) static {static_name}: [PackedRgba; {n}] = [");
        for chunk in raw.chunks_exact(chunk_bytes) {
            let expr = packer.pack_rgba_expr(chunk, allow_rle);
            let _ = writeln!(code, "    {expr},");
        }
        code.push_str("];\n");
    }

    // 4. Battle terrains, Trainer pics, Move Anim BGs, & Battle/Bag/Storage chrome
    let battle_gen_path = manifest_dir.join("src/battle_gen.rs");
    println!("cargo:rerun-if-changed={}", battle_gen_path.display());
    let battle_gen_src = fs::read_to_string(&battle_gen_path).expect("read battle_gen.rs");
    let (terrains_part, trainers_part) = battle_gen_src
        .split_once("pub static TRAINER_PIC_IMAGES:")
        .expect("TRAINER_PIC_IMAGES split");
    let (trainers_only, _) = trainers_part
        .split_once("pub struct BattleIfaceElement")
        .expect("BattleIfaceElement split");

    let terrain_entries = parse_gen_entries(terrains_part);
    let _ = writeln!(
        code,
        "pub(crate) static BATTLE_TERRAIN_PACKED: [(&str, usize, usize, PackedRgba); {}] = [",
        terrain_entries.len()
    );
    for (name, w, h, rel) in terrain_entries {
        let bytes = read_asset(assets_dir, &rel);
        let expr = packer.pack_rgba_expr(&bytes, host_rle);
        let _ = writeln!(code, "    ({name:?}, {w}, {h}, {expr}),");
    }
    code.push_str("];\n");

    let trainer_entries = parse_gen_entries(trainers_only);
    let _ = writeln!(
        code,
        "pub(crate) static TRAINER_PIC_PACKED: [(&str, usize, usize, PackedRgba); {}] = [",
        trainer_entries.len()
    );
    for (name, w, h, rel) in trainer_entries {
        let bytes = read_asset(assets_dir, &rel);
        let expr = packer.pack_rgba_expr(&bytes, host_rle);
        let _ = writeln!(code, "    ({name:?}, {w}, {h}, {expr}),");
    }
    code.push_str("];\n");

    #[derive(Deserialize)]
    struct RawMoveBg {
        id: u8,
        offset: usize,
        len: usize,
    }
    let move_bg_meta: Vec<RawMoveBg> =
        serde_json::from_slice(&read_asset(assets_dir, "move_anim_bgs.json")).expect("move_anim_bgs.json");
    let move_bg_raw = read_asset(assets_dir, "move_anim_bgs.bin");
    let _ = writeln!(
        code,
        "pub(crate) static MOVE_ANIM_BG_PACKED: [(u8, PackedRgba); {}] = [",
        move_bg_meta.len()
    );
    for e in &move_bg_meta {
        let expr = packer.pack_rgba_expr(&move_bg_raw[e.offset..e.offset + e.len], true);
        let _ = writeln!(code, "    ({}, {expr}),", e.id);
    }
    code.push_str("];\n");

    for (static_name, rel, allow_rle) in [
        ("EVOLUTION_TERRAIN_PACKED", "battle_terrain/plain_evolution.bin", host_rle),
        ("BAG_BG_PACKED", "bag/bg.bin", true),
        ("BAG_BG_FEMALE_PACKED", "bag/bg_female.bin", true),
        ("BAG_MALE_PACKED", "bag/bag_male.bin", true),
        ("BAG_FEMALE_PACKED", "bag/bag_female.bin", true),
        ("ITEM_PC_BG_PACKED", "item_pc/bg.bin", true),
        ("POKEMON_STORAGE_SCREEN_PACKED", "pokemon_storage/screen.bin", true),
        ("POKEMON_STORAGE_SCREEN_BASE_PACKED", "pokemon_storage/screen_base.bin", true),
        ("TEXTBOX_FRAME_PACKED", "battle_interface/textbox_frame.bin", host_rle),
        ("WALLPAPER_INTERFACE_BASE_PACKED", "pokemon_storage/interface_base.bin", true),
        ("CREDITS_CIRCLE_PACKED", "credits_circle.bin", true),
        ("BOOT_COPYRIGHT_RGBA", "boot/copyright.bin", host_rle),
        ("BOOT_GF_BG_RGBA", "boot/gf_bg.bin", host_rle),
        ("BOOT_GF_TEXT_RGBA", "boot/gf_text.bin", host_rle),
        ("BOOT_GF_LOGO_RGBA", "boot/gf_logo.bin", host_rle),
        ("BOOT_GF_PRESENTS_RGBA", "boot/gf_presents.bin", host_rle),
        ("BOOT_GF_STAR_RGBA", "boot/gf_star.bin", host_rle),
        ("BOOT_GF_SPARKLES_SMALL_RGBA", "boot/gf_sparkles_small.bin", host_rle),
        ("BOOT_GF_SPARKLES_BIG_RGBA", "boot/gf_sparkles_big.bin", host_rle),
        ("BOOT_S1_GRASS_RGBA", "boot/gf_s1_grass.bin", host_rle),
        ("BOOT_S1_BG_RGBA", "boot/gf_s1_bg.bin", host_rle),
        ("BOOT_S2_BG_RGBA", "boot/gf_s2_bg.bin", host_rle),
        ("BOOT_S2_PLANTS_RGBA", "boot/gf_s2_plants.bin", host_rle),
        ("BOOT_S2_GENGAR_CLOSE_RGBA", "boot/gf_s2_gengar_close.bin", host_rle),
        ("BOOT_S2_NIDORINO_CLOSE_RGBA", "boot/gf_s2_nidorino_close.bin", host_rle),
        ("BOOT_S2_GENGAR_RGBA", "boot/gf_s2_gengar.bin", host_rle),
        ("BOOT_S2_NIDORINO_RGBA", "boot/gf_s2_nidorino.bin", host_rle),
        ("BOOT_S3_BG_RGBA", "boot/gf_s3_bg.bin", host_rle),
        ("BOOT_S3_GENGAR_RGBA", "boot/gf_s3_gengar.bin", host_rle),
        ("BOOT_S3_NIDORINO_RGBA", "boot/gf_s3_nidorino.bin", host_rle),
        ("BOOT_S3_GRASS_RGBA", "boot/gf_s3_grass.bin", host_rle),
        ("BOOT_S3_GENGAR_BACK_RGBA", "boot/gf_s3_gengar_back.bin", host_rle),
        ("BOOT_S3_SWIPE_RGBA", "boot/gf_s3_swipe.bin", host_rle),
        ("BOOT_S3_RECOIL_RGBA", "boot/gf_s3_recoil.bin", host_rle),
        ("INTRO_OAK_BG_RGBA", "intro/oak_bg.bin", host_rle),
        ("INTRO_CONTROLS_GUIDE_1_RGBA", "intro/controls_guide_1.bin", host_rle),
        ("INTRO_CONTROLS_GUIDE_2_RGBA", "intro/controls_guide_2.bin", host_rle),
        ("INTRO_CONTROLS_GUIDE_3_RGBA", "intro/controls_guide_3.bin", host_rle),
        ("INTRO_PIKA_BG_RGBA", "intro/pika_bg.bin", host_rle),
        ("NAMING_BACKGROUND_RGBA", "naming/background.bin", host_rle),
        ("NAMING_KEYBOARD_1_RGBA", "naming/keyboard_1.bin", host_rle),
        ("NAMING_KEYBOARD_2_RGBA", "naming/keyboard_2.bin", host_rle),
        ("NAMING_KEYBOARD_3_RGBA", "naming/keyboard_3.bin", host_rle),
    ] {
        let bytes = read_asset(assets_dir, rel);
        let expr = packer.pack_rgba_expr(&bytes, allow_rle);
        let _ = writeln!(code, "pub static {static_name}: PackedRgba = {expr};");
    }

    // 5. Wallpapers (16) & Mail (12) & Credits grounds (3) & Credits scenes (13)
    code.push_str("pub(crate) static WALLPAPER_PLANES_PACKED: [PackedRgba; 16] = [\n");
    for name in [
        "forest", "city", "desert", "savanna", "crag", "volcano", "snow", "cave",
        "beach", "seafloor", "river", "sky", "stars", "pokecenter", "tiles", "simple",
    ] {
        let bytes = read_asset(assets_dir, &format!("pokemon_storage/wallpapers/{name}.bin"));
        let expr = packer.pack_rgba_expr(&bytes, true);
        let _ = writeln!(code, "    {expr},");
    }
    code.push_str("];\n");

    code.push_str("pub(crate) static MAIL_ART_PACKED: [PackedRgba; 12] = [\n");
    for name in [
        "orange", "harbor", "glitter", "mech", "wood", "wave",
        "bead", "shadow", "tropic", "dream", "fab", "retro",
    ] {
        let bytes = read_asset(assets_dir, &format!("mail/{name}.bin"));
        let expr = packer.pack_rgba_expr(&bytes, true);
        let _ = writeln!(code, "    {expr},");
    }
    code.push_str("];\n");

    code.push_str("pub(crate) static CREDITS_GROUNDS_PACKED: [PackedRgba; 3] = [\n");
    for name in ["city", "dirt", "grass"] {
        let bytes = read_asset(assets_dir, &format!("credits_ground_{name}.bin"));
        let expr = packer.pack_rgba_expr(&bytes, true);
        let _ = writeln!(code, "    {expr},");
    }
    code.push_str("];\n");

    #[derive(Deserialize)]
    struct CreditsSceneMeta {
        w: u32,
        h: u32,
        off: usize,
    }
    let credits_meta: BTreeMap<String, CreditsSceneMeta> =
        serde_json::from_slice(&read_asset(assets_dir, "credits_scenes.json")).expect("credits_scenes.json");
    let credits_raw = read_asset(assets_dir, "credits_scenes.bin");
    let _ = writeln!(
        code,
        "pub(crate) static CREDITS_SCENES_PACKED: [(&str, u32, u32, PackedRgba); {}] = [",
        credits_meta.len()
    );
    for (name, m) in &credits_meta {
        let end = m.off + (m.w as usize) * (m.h as usize) * 4;
        let expr = packer.pack_rgba_expr(&credits_raw[m.off..end], true);
        let _ = writeln!(code, "    ({name:?}, {}, {}, {expr}),", m.w, m.h);
    }
    code.push_str("];\n");

    fs::write(out_dir.join("packed_rgba.blob"), &packer.blob.buf).unwrap();
    fs::write(out_dir.join("packed_rgba_pals.blob"), &packer.pals.buf).unwrap();
    fs::write(out_dir.join("packed_sprites.blob"), &packer.sprite_blob.buf).unwrap();
    fs::write(out_dir.join("packed_sprite_pals.blob"), &packer.sprite_pals.buf).unwrap();
    fs::write(out_dir.join("static_packed_rgba.rs"), code).unwrap();
}
