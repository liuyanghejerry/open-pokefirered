//! Debug protocol v1 (M264) — deterministic scripted replay with JSONL
//! state traces, plus a first-divergence trace differ.
//!
//! The same line-based script drives a fresh game twice; the emitted trace
//! (`{"i":rec,"f":frame,"ev":cmd,"st":{…},"fb":hash}` per record) must be
//! byte-identical between the runs. That gives three tools in one:
//!
//! * **replay determinism** — diff two traces of *this* build to prove a
//!   scenario is reproducible (no wall-clock / RNG drift);
//! * **A/B regression** — diff traces across commits to find the exact
//!   frame and field where behavior changed;
//! * **1:1 comparison** — an emulator-side adapter (mGBA Lua, M265) can
//!   emit the same `st` shape from the reference ROM, and `--diff` then
//!   locates the first behavioral divergence between this engine and the
//!   original game.

use crate::game::{FireRedGame, FIELD_BOX_DRAW_FRAMES, INTRO_BLINK_FRAMES, INTRO_HANDOVER_FRAMES};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "../../../../assets/recreation-input-platform/app-tests/debug_proto.rs"]
mod input_platform_debug_proto_tests;
use firered_data::{EncounterRng, GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};
use serde_json::{json, Value};

/// One parsed script line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    /// Press for one frame, release for one frame, record the result.
    Tap(GbButton),
    /// Hold from the next stepped frame on.
    Press(GbButton),
    /// Stop holding.
    Release(GbButton),
    /// Hold BTN while stepping N frames, one record per frame.
    Hold(GbButton, u32),
    /// Step N frames silently (held buttons stay held), no records.
    Wait(u32),
    /// Step N frames, one record per frame.
    Step(u32),
    /// Record the current state without stepping.
    State,
    /// Save the current framebuffer as a PNG.
    Shot(String),
    /// Place the player on a metatile.
    Teleport(i32, i32),
    /// Reseed the encounter LCG.
    Seed(u32),
    /// Start the new-game intro cut-scene.
    NewGame,
    /// Replace the game with a save file.
    Load(String),
    /// Section marker: record with the note text, no state.
    Note(String),
}

fn button(name: &str) -> Result<GbButton, String> {
    Ok(match name.to_ascii_uppercase().as_str() {
        "A" => GbButton::A,
        "B" => GbButton::B,
        "START" => GbButton::Start,
        "SELECT" => GbButton::Select,
        "UP" => GbButton::Up,
        "DOWN" => GbButton::Down,
        "LEFT" => GbButton::Left,
        "RIGHT" => GbButton::Right,
        "L" => GbButton::L,
        "R" => GbButton::R,
        other => return Err(format!("unknown button '{other}'")),
    })
}

/// Parse one script line. `Ok(None)` = blank / comment.
pub fn parse_line(line: &str) -> Result<Option<Cmd>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let (head, rest) = match line.split_once(char::is_whitespace) {
        Some((h, r)) => (h, r.trim()),
        None => (line, ""),
    };
    let cmd = match head.to_ascii_lowercase().as_str() {
        "tap" => Cmd::Tap(button(rest)?),
        "press" => Cmd::Press(button(rest)?),
        "release" => Cmd::Release(button(rest)?),
        "hold" => {
            let (b, n) = rest
                .split_once(char::is_whitespace)
                .ok_or_else(|| "hold needs: hold BTN N".to_string())?;
            Cmd::Hold(button(b)?, n.trim().parse().map_err(|_| "hold N not a number")?)
        }
        "wait" => Cmd::Wait(rest.parse().map_err(|_| "wait N not a number")?),
        "step" => Cmd::Step(rest.parse().map_err(|_| "step N not a number")?),
        "state" => Cmd::State,
        "shot" => Cmd::Shot(rest.to_string()),
        "teleport" => {
            let (x, y) = rest
                .split_once(',')
                .ok_or_else(|| "teleport needs: teleport X,Y".to_string())?;
            Cmd::Teleport(
                x.trim().parse().map_err(|_| "teleport X not a number")?,
                y.trim().parse().map_err(|_| "teleport Y not a number")?,
            )
        }
        "seed" => Cmd::Seed(rest.parse().map_err(|_| "seed N not a number")?),
        "newgame" => Cmd::NewGame,
        "load" => Cmd::Load(rest.to_string()),
        "note" => Cmd::Note(rest.to_string()),
        other => return Err(format!("unknown command '{other}'")),
    };
    Ok(Some(cmd))
}

/// FNV-1a 64 over the framebuffer's RGBA bytes — cheap visual fingerprint
/// (any rendered-pixel divergence flips it).
pub fn fb_hash(fb: &FrameBuffer) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in &fb.data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Execute a script against `game`, returning one JSON record per emitted
/// line, in order. Steps the game exactly like the windowed loop
/// (update + draw per frame) so frame numbers match live play.
pub fn run_script(game: &mut FireRedGame, script: &str) -> Result<Vec<Value>, String> {
    let mut fb = FrameBuffer::new(
        RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
        Rgba::BLACK,
    );
    game.draw(&mut fb); // first frame matches what a player sees at t=0
    let mut input = InputState::new();
    let mut frame: u64 = 0;
    let mut recs = Vec::new();

    // One update+draw frame. The caller drives `input` edges FIRST
    // (begin_frame, then press/release) so `is_just_pressed` sees the
    // rising edge — same order as the windowed loop and the test `press`
    // helper.
    let tick = |game: &mut FireRedGame, input: &mut InputState, fb: &mut FrameBuffer, frame: &mut u64| {
        game.update(input);
        game.draw(fb);
        *frame += 1;
    };
    let frame_with = |game: &mut FireRedGame, input: &mut InputState, fb: &mut FrameBuffer, frame: &mut u64, edge: Option<(GbButton, bool)>| {
        input.begin_frame();
        if let Some((b, down)) = edge {
            if down { input.press(b) } else { input.release(b) };
        }
        tick(game, input, fb, frame);
    };
    let emit = |recs: &mut Vec<Value>, frame: u64, ev: &str, game: &FireRedGame, fb: &FrameBuffer, with_state: bool| {
        let mut v = json!({ "i": recs.len(), "f": frame, "ev": ev });
        if with_state {
            v["st"] = game.debug_state();
            v["fb"] = Value::String(fb_hash(fb));
        }
        recs.push(v);
    };

    for (lineno, raw) in script.lines().enumerate() {
        let cmd = parse_line(raw)
            .map_err(|e| format!("line {}: {e}", lineno + 1))?
            .unwrap_or_else(|| Cmd::Note(String::new()));
        let ev = raw.trim();
        match cmd {
            Cmd::Tap(b) => {
                frame_with(game, &mut input, &mut fb, &mut frame, Some((b, true)));
                frame_with(game, &mut input, &mut fb, &mut frame, Some((b, false)));
                emit(&mut recs, frame, ev, game, &fb, true);
            }
            // press/release step one frame so the edge registers (the
            // button stays held afterwards until `release`).
            Cmd::Press(b) => frame_with(game, &mut input, &mut fb, &mut frame, Some((b, true))),
            Cmd::Release(b) => frame_with(game, &mut input, &mut fb, &mut frame, Some((b, false))),
            Cmd::Hold(b, n) => {
                for i in 0..n {
                    let edge = (i == 0).then_some((b, true));
                    frame_with(game, &mut input, &mut fb, &mut frame, edge);
                    emit(&mut recs, frame, ev, game, &fb, true);
                }
                frame_with(game, &mut input, &mut fb, &mut frame, Some((b, false)));
            }
            Cmd::Wait(n) => {
                for _ in 0..n {
                    frame_with(game, &mut input, &mut fb, &mut frame, None);
                }
            }
            Cmd::Step(n) => {
                for _ in 0..n {
                    frame_with(game, &mut input, &mut fb, &mut frame, None);
                    emit(&mut recs, frame, ev, game, &fb, true);
                }
            }
            Cmd::State => emit(&mut recs, frame, ev, game, &fb, true),
            Cmd::Shot(path) => {
                if let Err(e) = fb.save_png(std::path::Path::new(&path)) {
                    return Err(format!("shot {path}: {e}"));
                }
            }
            Cmd::Teleport(x, y) => game.teleport(x, y),
            Cmd::Seed(n) => game.rng = EncounterRng::new(n),
            Cmd::NewGame => game.start_intro(),
            Cmd::Load(path) => {
                *game = FireRedGame::load_from_file(std::path::Path::new(&path))
                    .map_err(|e| format!("load {path}: {e}"))?;
                game.draw(&mut fb);
            }
            Cmd::Note(text) => {
                if !text.is_empty() {
                    emit(&mut recs, frame, ev, game, &fb, false);
                }
            }
        }
    }
    Ok(recs)
}

/// Result of comparing two traces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffReport {
    pub equal: bool,
    /// 0-based record index of the first divergence (None if equal-length
    /// and identical).
    pub first_record: Option<usize>,
    /// Frame number at the divergence, when known.
    pub frame: Option<u64>,
    /// Differing field paths at the first divergence (JSON-pointer-ish,
    /// e.g. `st.party[0].hp`), capped at 20.
    pub paths: Vec<String>,
    /// True when the traces have different record counts.
    pub length_mismatch: bool,
}

/// Compare two traces record by record, **state only**: each record's `st`
/// object must match (the `ev` command text and `fb` render hash are ignored
/// — they differ across engines/renderers even when behavior is identical,
/// and `fb` can be included via `with_fb` for same-engine A/B runs). When
/// `fields` is non-empty only those `st` keys are compared — the
/// cross-engine mode (e.g. `mid,x,y,money,party` against an mGBA trace,
/// which cannot report our UI/mode/RNG internals). On the first mismatching
/// record, collect the differing field paths recursively.
pub fn diff_traces(a: &[Value], b: &[Value], with_fb: bool, fields: &[String]) -> DiffReport {
    if a.is_empty() && b.is_empty() {
        return DiffReport { equal: true, first_record: None, frame: None, paths: Vec::new(), length_mismatch: false };
    }
    let pick = |st: &Value| -> Value {
        if fields.is_empty() {
            return st.clone();
        }
        let mut out = serde_json::Map::new();
        if let Some(m) = st.as_object() {
            for f in fields {
                if let Some(v) = m.get(f) {
                    out.insert(f.clone(), v.clone());
                }
            }
        }
        Value::Object(out)
    };
    let n = a.len().min(b.len());
    for i in 0..n {
        let mut paths = Vec::new();
        match (a[i].get("st"), b[i].get("st")) {
            (Some(sa), Some(sb)) => value_diff(&mut paths, "st".into(), &pick(sa), &pick(sb)),
            (None, None) => {}
            (Some(_), None) => paths.push("st <missing in b>".into()),
            (None, Some(_)) => paths.push("st <missing in a>".into()),
        }
        if with_fb {
            let (fa, fbh) = (a[i].get("fb"), b[i].get("fb"));
            if fa != fbh {
                paths.push("fb".into());
            }
        }
        if !paths.is_empty() {
            let frame = a[i].get("f").and_then(Value::as_u64);
            return DiffReport {
                equal: false,
                first_record: Some(i),
                frame,
                paths: paths.into_iter().take(20).collect(),
                length_mismatch: a.len() != b.len(),
            };
        }
    }
    if a.len() != b.len() {
        let i = n;
        let frame = a.get(i).or_else(|| b.get(i)).and_then(|v| v.get("f")).and_then(Value::as_u64);
        return DiffReport {
            equal: false,
            first_record: Some(i),
            frame,
            paths: vec!["<record count>".into()],
            length_mismatch: true,
        };
    }
    DiffReport { equal: true, first_record: None, frame: None, paths: Vec::new(), length_mismatch: false }
}

/// Recursively collect paths where two JSON values differ.
fn value_diff(out: &mut Vec<String>, prefix: String, a: &Value, b: &Value) {
    if a == b {
        return;
    }
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            for (k, va) in ma {
                let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                match mb.get(k) {
                    Some(vb) => value_diff(out, path, va, vb),
                    None => out.push(format!("{path} <missing in b>")),
                }
            }
            for k in mb.keys() {
                if !ma.contains_key(k) {
                    out.push(format!("{k} <missing in a>"));
                }
            }
        }
        (Value::Array(aa), Value::Array(ab)) => {
            for (i, (va, vb)) in aa.iter().zip(ab.iter()).enumerate() {
                value_diff(out, format!("{prefix}[{i}]"), va, vb);
            }
            if aa.len() != ab.len() {
                out.push(format!("{prefix}.len {} != {}", aa.len(), ab.len()));
            }
        }
        _ => out.push(prefix),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> FireRedGame {
        // Pallet Town fresh start, player at the default spawn (deterministic).
        FireRedGame::new("PalletTown").expect("map loads")
    }

    fn fresh_on(map: &str) -> FireRedGame {
        FireRedGame::new(map).expect("map loads")
    }

    /// Fresh start with a lead mon (game_on's setup, protocol-side): the
    /// empty-party guard blocks wild encounters otherwise.
    fn fresh_battler(map: &str) -> FireRedGame {
        let mut g = FireRedGame::new(map).expect("map loads");
        let dex = firered_data::Pokedex::load();
        g.party
            .push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]));
        g
    }

    /// Extend the old trace schema with explicit idle-owner defaults. These
    /// values come from FireRedGame::new and the three debug projections, not
    /// from the replay being compared. Both unchanged original scripts were
    /// actually replayed with the qualified progress009 native binary; every
    /// old state field and frame matched in all79/138 records. See the new
    /// full-App029-golden-diagnostic-001 evidence. FB was already excluded by
    /// this behavioral test and those image hashes are not claimed equal.
    fn golden_schema_extensions(mut trace: Vec<Value>) -> Vec<Value> {
        let idle = json!({
            "continue_warp_status": false,
            "credits_at_end": false,
            "credits_closing": null,
            "credits_page": null,
            "credits_roll": null,
            "hof_entries": 0,
            "hof_pc": null,
            "hof_pc_pending": false,
            "hof_pc_resume_choice": null,
            "hof_pc_return": null,
            "hof_screen": null,
            "money_box": null,
            "photo_dialog": null,
            "photo_flash": null,
            "photo_flash_last": null,
            "photo_flash_starts": 0,
            "photo_icons": [0, 0, 0, 0, 0, 0],
            "photo_tint": 0,
            "pokedex_screen": {
                "entry": null, "national_enabled": false, "national_magic": 0,
                "return": null, "screen": null
            },
            "quest_log_playback": {
                "avatar": {"fishing": [], "vs_tasks": 0}, "controller": null,
                "error": null, "fade": 0, "loads": 0, "music_disabled": false,
                "obj_fade": 0, "pending": null, "slot_reads": 0, "tint": 0,
                "tone": 0, "wild_disabled": false
            },
            "script_delay": null,
            "slot_machine": {
                "callback_started": false, "callbacks": 0,
                "machine": null, "return": null
            },
            "trainer_card": null,
            "trainer_card_entry": null,
            "trainer_card_return": null
        });
        for record in &mut trace {
            let Some(state) = record.get_mut("st").and_then(Value::as_object_mut) else {
                continue;
            };
            for (key, value) in idle.as_object().unwrap() {
                assert!(state.insert(key.clone(), value.clone()).is_none(),
                    "golden already defines schema extension {key}");
            }
            for mon in state.get_mut("party").unwrap().as_array_mut().unwrap() {
                // Only sight has a lead: fresh_battler's CHARMANDER, whose
                // native and national identifiers are both4.
                assert_eq!(mon["sp"], json!("CHARMANDER"));
                assert!(mon.as_object_mut().unwrap().insert("national".into(), json!(4)).is_none());
            }
            if let Some(battle) = state.get_mut("battle").and_then(Value::as_object_mut) {
                // Sight's three battle records stop in the intro, before any
                // selected action. These are literal constructor defaults;
                // never obtain an expected history from the replay itself.
                assert_eq!(battle["phase"], json!("intro"));
                let substitute = battle.get_mut("substitute_state").unwrap().as_object_mut().unwrap();
                assert!(substitute.insert("action_finished".into(),
                    json!({"pending":null,"completed":0,"last":null})).is_none());
                assert!(substitute.insert("history".into(), json!({
                    "last_moves":[null,null],"printed":[null,null],
                    "resulting":[null,null],"landed":[null,null],
                    "source":[null,null],"types":[null,null],
                    "pending_faints":[false,false],"experience_due":false,
                    "required_switch":false,"absent":[false,false],
                    "selected_absent":[false,false]
                })).is_none());
            }
        }
        trace
    }

    #[test]
    fn parse_roundtrip() {
        assert_eq!(parse_line(""), Ok(None));
        assert_eq!(parse_line("  # comment"), Ok(None));
        assert_eq!(parse_line("tap a"), Ok(Some(Cmd::Tap(GbButton::A))));
        assert_eq!(parse_line("press START"), Ok(Some(Cmd::Press(GbButton::Start))));
        assert_eq!(parse_line("hold up 16"), Ok(Some(Cmd::Hold(GbButton::Up, 16))));
        assert_eq!(parse_line("wait 4"), Ok(Some(Cmd::Wait(4))));
        assert_eq!(parse_line("teleport 12,1"), Ok(Some(Cmd::Teleport(12, 1))));
        assert!(parse_line("tap Q").is_err());
        assert!(parse_line("frobnicate 1").is_err());
        assert!(parse_line("hold up").is_err());
    }

    #[test]
    fn replay_is_deterministic() {
        // Same script, two fresh games -> byte-identical records.
        let script = "\
# walk down two tiles, open the menu, close it
hold down 32
tap START
state
tap B
";
        let a = run_script(&mut fresh(), script).unwrap();
        let b = run_script(&mut fresh(), script).unwrap();
        assert!(!a.is_empty());
        // Serialize to strings so equality is byte-level, not Value-level.
        let sa: Vec<String> = a.iter().map(|v| v.to_string()).collect();
        let sb: Vec<String> = b.iter().map(|v| v.to_string()).collect();
        assert_eq!(sa, sb, "same script must replay identically");
    }

    #[test]
    fn movement_advances_traced_position() {
        // Walking down must move the traced tile y within 32 frames.
        let script = "hold down 32\n";
        let recs = run_script(&mut fresh(), script).unwrap();
        let last = recs.last().unwrap();
        let first = recs.first().unwrap();
        let y0 = first["st"]["y"].as_i64().unwrap();
        let y1 = last["st"]["y"].as_i64().unwrap();
        assert!(y1 > y0, "walked {y0} -> {y1}");
        assert_eq!(last["st"]["map"], "PalletTown");
    }

    #[test]
    fn diff_finds_first_divergence_field() {
        let base = "wait 2\nstate\n";
        let a = run_script(&mut fresh(), base).unwrap();
        let mut b = run_script(&mut fresh(), base).unwrap();
        // Flip one nested field and confirm the differ pinpoints it.
        b[0]["st"]["money"] = json!(999);
        let r = diff_traces(&a, &b, false, &[]);
        assert!(!r.equal);
        assert_eq!(r.first_record, Some(0));
        assert!(r.paths.contains(&"st.money".to_string()), "paths: {:?}", r.paths);
    }

    #[test]
    fn diff_equal_traces() {
        let recs = run_script(&mut fresh(), "tap A\n").unwrap();
        let r = diff_traces(&recs, &recs, false, &[]);
        assert!(r.equal);
    }

    #[test]
    fn diff_length_mismatch() {
        let a = run_script(&mut fresh(), "tap A\n").unwrap();
        let b = run_script(&mut fresh(), "tap A\ntap B\n").unwrap();
        let r = diff_traces(&a, &b, false, &[]);
        assert!(!r.equal && r.length_mismatch);
        assert_eq!(r.paths, vec!["<record count>".to_string()]);
    }

    #[test]
    fn diff_ignores_ev_and_fb_by_default() {
        // Two runs of the same script: rewrite the command text and the
        // render hash on one side — state equality must still hold.
        let mut a = run_script(&mut fresh(), "tap A\n").unwrap();
        let b = run_script(&mut fresh(), "tap A\n").unwrap();
        for r in a.iter_mut() {
            r["ev"] = json!("different command text");
            r["fb"] = json!("deadbeefdeadbeef");
        }
        assert!(diff_traces(&a, &b, false, &[]).equal);
        assert!(!diff_traces(&a, &b, true, &[]).equal);
    }

    #[test]
    fn diff_fields_subset_ignores_rest() {
        // Cross-engine mode: a divergence outside the chosen field subset
        // must not be reported.
        let a = run_script(&mut fresh(), "wait 2\nstate\n").unwrap();
        let mut b = a.clone();
        b[0]["st"]["mode"] = json!("rom-cannot-know");
        b[0]["st"]["rng"] = json!(1);
        let fields: Vec<String> = ["x", "y", "map"].iter().map(|s| s.to_string()).collect();
        assert!(diff_traces(&a, &b, false, &fields).equal);
        // but a change inside the subset is still caught
        b[0]["st"]["x"] = json!(99);
        assert!(!diff_traces(&a, &b, false, &fields).equal);
    }

    #[test]
    fn typewriter_cadence_matches_decomp() {
        // sTextSpeedFrameDelays[MID] = 4 frames per character (default
        // option). Talk to the PalletTown SignLady (home 3,10) from (4,10)
        // and trace `shown`: the frame the box opens on shows nothing, the
        // box only reaches the screen four frames later
        // (`FIELD_BOX_DRAW_FRAMES` — the ROM's `msgbox` reaches
        // `ShowFieldMessage` two frames after the press and
        // `Task_DrawFieldMessageBox` draws the box the frame after that, with
        // its copy landing on screen on the frame after *that*:
        // docs/regression-m896), the next one shows the first glyph, and each
        // 4 frames after that one more — the beat the ROM's own pixels show
        // (the box is drawn a frame before its printer runs,
        // `Task_DrawFieldMessageBox` case 1 vs case 2,
        // src/field_message_box.c:38-46; docs/regression-m895).
        //
        // Her line is `PalletTown_Text_HmmIsThatRight` — "Hmm…\nIs that
        // right…" — so the fourth glyph is the first line's last and the
        // printer's own `\n` sits right after it: that break costs `per - 1` =
        // 3 frames before the fifth glyph (the second line's first), which is
        // `2 * 4 - 1` = 7 frames after the fourth and not 4
        // (docs/regression-m899, the same `CHAR_NEWLINE` /
        // `RENDER_REPEAT` chain docs/regression-m898 measured on the battle
        // box).
        //
        // `press` + `state` rather than `tap`: a `tap` emits its record after
        // its two frames, which would hide the frame the box opened on.
        let script = "teleport 4,10\ntap LEFT\npress A\nstate\nstep 40\n";
        let recs = run_script(&mut fresh(), script).unwrap();
        let states: Vec<(u64, Value)> = recs
            .iter()
            .filter(|r| r["st"].get("dlg").is_some())
            .map(|r| (r["f"].as_u64().unwrap(), r["st"]["dlg"]["shown"].clone()))
            .collect();
        assert!(states.len() >= 30, "dialogue records: {}", states.len());
        // Lock now yields to its native callback. Anchor the ROM-measured
        // pixel/printing cadence to the interaction press, not the later
        // creation of the dialogue object.
        let f0 = recs.iter().find(|r| r["ev"] == "state").unwrap()["f"].as_u64().unwrap();
        let s0 = states[0].1.clone();
        assert_eq!(s0.as_u64().unwrap(), 0, "the box's own frame");
        // …and it stays empty until the box has landed: the arrival window is
        // `FIELD_BOX_DRAW_FRAMES` frames wide, the last of which is the box's
        // own draw (still no glyph).
        for k in 1..=FIELD_BOX_DRAW_FRAMES as u64 {
            let at = states
                .iter()
                .find(|(f, _)| *f == f0 + k)
                .unwrap_or_else(|| panic!("no record at frame {}", f0 + k));
            assert_eq!(at.1.as_u64().unwrap(), 0, "frame {} is still the field", f0 + k);
        }
        // The first line's four glyphs, four frames apart.
        let first_glyph = f0 + FIELD_BOX_DRAW_FRAMES as u64 + 1;
        for k in 1..=4u64 {
            let at = states
                .iter()
                .find(|(f, _)| *f == first_glyph + (k - 1) * 4)
                .unwrap_or_else(|| panic!("no record at frame {}", first_glyph + (k - 1) * 4));
            assert_eq!(at.1.as_u64().unwrap(), k, "frame {}", first_glyph + (k - 1) * 4);
        }
        // …and the break's three frames print nothing: the second line's glyph
        // is the fourth's `2 * per - 1` = 7 frames on, so the six frames in
        // between still show four.
        for f in first_glyph + 12 + 1..first_glyph + 12 + 7 {
            let at = states
                .iter()
                .find(|(f2, _)| *f2 == f)
                .unwrap_or_else(|| panic!("no record at frame {f}"));
            assert_eq!(at.1.as_u64().unwrap(), 4, "frame {f} is still the break");
        }
        // The second line then keeps the same four-frame beat.
        for k in 5..8u64 {
            let want = first_glyph + 4 * 4 + 3 + (k - 5) * 4;
            let at = states
                .iter()
                .find(|(f, _)| *f == want)
                .unwrap_or_else(|| panic!("no record at frame {want}"));
            assert_eq!(at.1.as_u64().unwrap(), k, "frame {want}");
        }
    }

    #[test]
    fn door_warp_cutscene_stages() {
        // Task_DoorWarp + Task_Teleport2Warp (M268): door opens 16f,
        // player walks up 16f, door closes 16f, fade-out 16f (map switch at
        // its end). Arrival dispatches FieldCB_DefaultWarpExit and waits
        // for the actual palette fade and weather instead of a fixed 16f.
        let script = "teleport 6,8\ntap UP\nstep 120\n";
        let recs = run_script(&mut fresh(), script).unwrap();
        let st = |f: u64| -> serde_json::Value {
            recs.iter()
                .find(|r| r["f"].as_u64() == Some(f))
                .unwrap_or_else(|| panic!("no record at f={f}"))["st"]
                .clone()
        };
        // The trigger frame creates the anim; advances start the NEXT
        // frame, so stage boundaries land at f17/33/49/65/81.
        assert_eq!(st(17)["warp"]["stage"].as_u64().unwrap(), 1, "walk-up at f17");
        assert_eq!(st(17)["map"], "PalletTown");
        assert_eq!(st(33)["warp"]["stage"].as_u64().unwrap(), 2, "door-close at f33");
        assert_eq!(st(49)["warp"]["stage"].as_u64().unwrap(), 3, "fade-out at f49");
        assert_eq!(st(49)["map"], "PalletTown", "map holds through fade-out");
        // The fade-out's 16th frame switches the map.
        assert_eq!(st(65)["mid"], "MAP_PALLET_TOWN_PLAYERS_HOUSE_1F");
        assert_eq!(st(65)["warp"]["stage"].as_u64().unwrap(), 4, "fade-in at f65");
        assert_eq!(st(65)["warp"]["kind"], "default_exit");
        assert_eq!(st(65)["x"].as_i64().unwrap(), 4, "landed on the exit mat");
        assert!(st(81).get("warp").is_some(), "palette active tail keeps field locked");
        assert_eq!(st(121)["mode"], "overworld");
        assert!(st(121).get("warp").is_none(), "arrival finished");
    }

    #[test]
    fn the_state_names_the_script_position_and_the_rng_calls() {
        // Talking to a Pallet Town NPC runs one of the corpus' own object
        // scripts (M737's `script_pos` names the label and the statement it is
        // on at that frame), and the RNG's draw count rides along so a shifted
        // *order* shows up at the first divergence (M738).
        // The PalletTown SignLady (home 3,10), the same talk the typewriter
        // cadence test drives.
        let script = "state\nteleport 4,10\ntap LEFT\ntap A\nstep 24\n";
        let recs = run_script(&mut fresh(), script).unwrap();
        let positions: Vec<String> = recs
            .iter()
            .filter_map(|r| r["st"].get("script_pos"))
            .filter_map(|p| p.as_array())
            .map(|p| format!("{}#{}", p[0], p[1]))
            .collect();
        assert!(!positions.is_empty(), "the talk runs a script");
        assert!(
            positions.iter().any(|p| p.contains("EventScript")),
            "the position names the corpus label: {positions:?}"
        );
        // The statement index only ever moves on (never jumps back), and the
        // RNG's counter is a plain monotone count.
        let calls: Vec<u64> = recs
            .iter()
            .filter_map(|r| r["st"].get("rng_calls").and_then(|c| c.as_u64()))
            .collect();
        assert_eq!(calls.first(), Some(&0), "the run starts at zero draws");
        assert!(calls.windows(2).all(|w| w[1] >= w[0]), "…and only climbs");
        for record in &recs {
            assert!(record["st"]["rng_calls"].as_u64().unwrap() >= record["f"].as_u64().unwrap(),
                "each simulated frame includes VBlank's shared draw");
        }
    }

    #[test]
    fn encounter_intro_plays_the_maps_transition() {
        // `GetWildBattleTransition` on Route 1 (M723): a `MAP_TYPE_ROUTE` map
        // is `TRANSITION_TYPE_NORMAL`, and a Route 1 PIDGEY's level is below
        // the party's level *sum*, so the row's first body plays — the SLICE
        // (`sBattleTransitionTable_Wild[NORMAL][0]`, src/battle_setup.c:89).
        // `Slice_Main` pushes the rows apart until the screen's width, then
        // `FadeScreenBlack` hands the frame to the battle (battle_transition.c:
        // 2318-2360).
        let script = "seed 42\nteleport 10,6\nhold right 280\n";
        let recs = run_script(&mut fresh_battler("Route1"), script).unwrap();
        let first = recs
            .iter()
            .position(|r| r["st"].get("enc").is_some())
            .expect("an encounter fires");
        let intro: Vec<(u64, u64)> = recs[first..]
            .iter()
            .take_while(|r| r["st"].get("enc").is_some())
            .map(|r| {
                let enc = &r["st"]["enc"];
                assert_eq!(enc["id"].as_u64().unwrap(), 0x12, "the SLICE body");
                (r["f"].as_u64().unwrap(), enc["x"].as_u64().unwrap())
            })
            .collect();
        assert!(intro.len() > 8, "the push takes frames: {}", intro.len());
        // `Task_Intro`'s two gray blinks are shared by every transition and
        // come first — `Transition_WaitForIntro` holds the body back until
        // `IsIntroTaskDone`, the chain's own hand-over frame sits after them
        // (`INTRO_HANDOVER_FRAMES`), and the push only starts once that is
        // past: every opening record sits at x = 0.
        assert_eq!(
            intro[..(INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES) as usize]
                .iter()
                .map(|(_, x)| *x)
                .collect::<Vec<u64>>(),
            vec![0u64; (INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES) as usize]
        );
        assert!(
            intro[(INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES) as usize].1 > 0,
            "the push starts"
        );
        // The last recorded frame is the one before the push lands: that
        // frame's step crosses the width, the clamp puts it at 240 and the
        // battle builds in the same update (so no record carries 240).
        assert!(
            intro.last().unwrap().1 >= 200,
            "the push is nearly there: {}",
            intro.last().unwrap().1
        );
        let after = &recs[first + intro.len()];
        assert!(after["st"].get("battle").is_some(), "battle built at f={}", after["f"]);
    }

    #[test]
    fn sight_ritual_exclam_then_walk() {
        // trainer_see.c: the "!" hangs over the trainer (SIGHT_EXCL_FRAMES),
        // then the trainer walks to the tile adjacent to the player at
        // MOVE_SPEED_NORMAL (16 frames/tile), then the battle starts
        // (M273). Calvin (Route3 29,10) faces LEFT with sight 5; stepping
        // to (24,10) is 5 tiles away -> he walks 4.
        let script = "teleport 23,10\nhold RIGHT 16\nstep 120\n";
        let recs = run_script(&mut fresh_battler("Route3"), script).unwrap();
        let sight: Vec<(u64, u8, u32)> = recs
            .iter()
            .filter_map(|r| {
                r["st"].get("sight").map(|si| {
                    (r["f"].as_u64().unwrap(), si["phase"].as_u64().unwrap() as u8, si["left"].as_u64().unwrap() as u32)
                })
            })
            .collect();
        assert!(!sight.is_empty(), "sight ritual fires");
        // 59 records carry the exclamation: `TrainerSeeFunc_WaitExclMark`
        // (src/trainer_see.c:307-310) holds until the icon's own 4/4/52
        // animation is gone, i.e. 60 frames (M562 made the ritual wear the
        // real emote bubble), and the 60th advance flips to the walk phase in
        // the same frame. Then 4 tiles at 16 frames/tile.
        let exclam = sight.iter().filter(|(_, p, _)| *p == 0).count() as u64;
        let walk = sight.iter().filter(|(_, p, _)| *p == 1).count() as u64;
        assert_eq!(exclam, 59, "exclamation records");
        assert_eq!(walk, 65, "walk frames: 4 tiles x 16 + arrival frame");
        let first = sight[0].0;
        let battle = recs
            .iter()
            .find(|r| r["st"].get("battle").is_some())
            .expect("battle starts");
        assert_eq!(battle["f"].as_u64().unwrap(), first + exclam + walk + 2);
        // The trainer ended adjacent to the player, facing right (at us).
    }

    #[test]
    fn map_banner_slide_hold_slide_timing() {
        // Task_MapNamePopup: slide-in 12 frames, hold 121, slide-out 12 —
        // the banner is gone by frame 146 after entering a shown map
        // (M272). Crossing into Route 1 from Pallet Town's top edge.
        let script = "teleport 12,0\nhold UP 200\n";
        let recs = run_script(&mut fresh(), script).unwrap();
        let banner_frames: Vec<(u64, Value)> = recs
            .iter()
            .filter(|r| r["st"].get("banner").is_some() && r["st"]["mid"] == "MAP_ROUTE1")
            .map(|r| (r["f"].as_u64().unwrap(), r["st"]["banner"]["frame"].clone()))
            .collect();
        assert!(!banner_frames.is_empty(), "banner shows on Route1 entry");
        let last = banner_frames.last().cloned().unwrap();
        assert_eq!(last.1.as_u64().unwrap(), 144, "last banner frame 144");
        // Frames 0..=144 present, then gone (145 total post-entry frames).
        assert_eq!(banner_frames.len(), 145);
    }

    #[test]
    fn arrow_mat_fade_warp_timing() {
        // DoWarp (TryArrowWarp): plain fade-out 16f, map switch on its
        // 16th frame. The destination is a door: Task_ExitDoor hides,
        // opens after 25 callbacks, walks down, closes, then unlocks.
        let script = "teleport 4,8\ntap DOWN\nstep 120\n";
        let recs = run_script(&mut fresh_on("PalletTown_PlayersHouse_1F"), script).unwrap();
        let st = |f: u64| -> Value {
            recs.iter().find(|r| r["f"].as_u64() == Some(f)).expect("record").clone()
        };
        let r2 = st(2);
        assert_eq!(r2["st"]["warp"]["kind"], "fade", "fade cutscene at f2");
        assert_eq!(r2["st"]["map"], "PalletTown_PlayersHouse_1F", "holds through fade-out");
        // 16 advances later (f17) the map switched and fade-in began.
        let r17 = st(17);
        assert_eq!(r17["st"]["mid"], "MAP_PALLET_TOWN");
        assert_eq!(r17["st"]["warp"]["kind"], "default_exit");
        assert_eq!(r17["st"]["warp"]["stage"].as_u64().unwrap(), 4, "arrival owner");
        assert!(st(35)["st"].get("warp").is_some(), "door still owns input");
        assert_eq!(st(121)["st"]["mode"], "overworld");
        assert!(st(121)["st"].get("warp").is_none());
        assert_eq!(st(121)["st"]["y"], 8, "actual held walk leaves Pallet door at 6,8");
    }

    #[test]
    fn start_menu_progressive_draw_lock() {
        // DoDrawStartMenu draws the start menu over 9 frames (window at
        // f3, two items per frame from f4, cursor at f9) and input stays
        // dead until the draw task hands over (M269).
        let recs = run_script(&mut fresh(), "tap START\nstep 12\n").unwrap();
        let st = |f: u64| -> Value {
            recs.iter().find(|r| r["f"].as_u64() == Some(f)).expect("record").clone()
        };
        // tap START's own record lands at f=2 (press + release frames).
        let r2 = st(2);
        assert_eq!(r2["st"]["mode"], "menu", "menu owns the screen");
        assert_eq!(r2["st"]["menu"]["locked"], true, "draw lock at f2");
        // Items keep appearing: the framebuffer hash changes while the
        // list draws (f5 -> f8 all differ).
        let hashes: Vec<String> = (5..=8)
            .map(|f| st(f)["fb"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(hashes.iter().collect::<std::collections::HashSet<_>>().len(), 4);
        // By f12 the draw finished and input is live.
        let r12 = st(12);
        assert_eq!(r12["st"]["menu"]["locked"], false, "unlocked by f12");
    }

    /// Golden-trace regression (M274): the committed baselines under
    /// assets/golden/ lock whole-scenario behavior (state only — the fb
    /// render hash is excluded so pixel refactors don't trip the guard).
    /// Regenerate with:
    ///   firered-app --script tools/examples/golden_smoke.txt --map PalletTown --trace assets/golden/smoke.jsonl
    ///   firered-app --script tools/examples/golden_sight.txt --map Route3 --party --trace assets/golden/sight.jsonl
    #[test]
    fn golden_traces_hold() {
        let parse = |raw: &str| -> Vec<Value> {
            raw.lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| serde_json::from_str(l).expect("golden line parses"))
                .collect()
        };
        let cases: [(&str, &str, Box<dyn FnMut() -> FireRedGame>); 2] = [
            (
                include_str!("../../../tools/examples/golden_smoke.txt"),
                include_str!("../../../assets/golden/smoke.jsonl"),
                Box::new(fresh),
            ),
            (
                include_str!("../../../tools/examples/golden_sight.txt"),
                include_str!("../../../assets/golden/sight.jsonl"),
                Box::new(|| fresh_battler("Route3")),
            ),
        ];
        for (script, baseline, mut setup) in cases {
            let recs = run_script(&mut setup(), script).unwrap();
            let golden = golden_schema_extensions(parse(baseline));
            assert_eq!(recs.len(), golden.len(), "golden record count");
            for (actual, expected) in recs.iter().zip(&golden) {
                for key in ["i", "f", "ev"] {
                    assert_eq!(actual.get(key), expected.get(key), "golden record metadata {key}");
                }
            }
            let report = diff_traces(&recs, &golden, false, &[]);
            assert!(
                report.equal,
                "golden trace diverged: {:?} at frame {:?} — {:?}",
                report.first_record, report.frame, report.paths
            );
        }
    }

    /// One-off baseline regeneration: run with
    /// `cargo test --ignored regenerate_golden_traces` after an intentional
    /// st schema change (e.g. M317's snapshot sync), then commit the two
    /// rewritten files together with the change.
    #[test]
    #[ignore]
    fn regenerate_golden_traces() {
        let cases: [(&str, &str, Box<dyn FnMut() -> FireRedGame>); 2] = [
            (
                include_str!("../../../tools/examples/golden_smoke.txt"),
                "../../../assets/golden/smoke.jsonl",
                Box::new(fresh),
            ),
            (
                include_str!("../../../tools/examples/golden_sight.txt"),
                "../../../assets/golden/sight.jsonl",
                Box::new(|| fresh_battler("Route3")),
            ),
        ];
        for (script, baseline, mut setup) in cases {
            let recs = run_script(&mut setup(), script).unwrap();
            let mut out = String::new();
            for r in recs {
                out.push_str(&serde_json::to_string(&r).unwrap());
                out.push('\n');
            }
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string()
                    + &baseline[3..],
                out,
            )
            .expect("golden baseline write");
        }
    }

    #[test]
    fn walk_cadence_matches_decomp() {
        // MOVE_SPEED_NORMAL: 16 frames per 16px metatile (M266). The tile
        // changes every 16 frames starting at 17 (first full step).
        let recs = run_script(&mut fresh(), "hold down 50\n").unwrap();
        let ys: Vec<(u64, i64)> = recs
            .iter()
            .map(|r| (r["f"].as_u64().unwrap(), r["st"]["y"].as_i64().unwrap()))
            .collect();
        let mut crossings = vec![];
        for w in ys.windows(2) {
            if w[0].1 != w[1].1 {
                crossings.push(w[1].0); // frame the tile changed
            }
        }
        assert_eq!(crossings, vec![17, 33, 49]);
        assert_eq!(crossings[1] - crossings[0], 16);
        assert_eq!(crossings[2] - crossings[1], 16);
    }

    #[test]
    fn fb_hash_detects_pixel_change() {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        let h0 = fb_hash(&fb);
        fb.set_pixel(5, 5, Rgba::WHITE);
        let h1 = fb_hash(&fb);
        assert_ne!(h0, h1);
    }

    /// M317: the snapshot carries the persistent state introduced since
    /// M264 — traces must see the whole board for diffs to stay meaningful.
    #[test]
    fn debug_state_syncs_new_fields() {
        let mut g = fresh_battler("PalletTown");
        g.trainer_id = 0x1234_5678;
        g.flash_active = true;
        g.repel_steps = 42;
        g.vs_seeker_steps = 7;
        g.total_steps = 500;
        g.rematch_wins.push(("YOUNGSTER_BEN".to_string(), 1));
        g.story_flags.push("tanoby_unlocked".into());
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "RAIKOU".into(),
            level: 50,
            ivs: [0; 6],
            hp: 100,
            personality: None,
            status: None,
            active: true,
            location: "Route10".into(),
            history: Default::default(),
        });
        g.set_escape_warp("Route4",-1,12,7);
        let st = g.debug_state();
        assert_eq!(st["tid"], 0x1234_5678u32);
        assert_eq!(st["flash"], true);
        assert_eq!(st["repel"], 42);
        assert_eq!(st["steps"], 500);
        assert_eq!(st["vss"], 7);
        assert_eq!(st["rematches"], 1);
        // PC: 14 boxes, cursor on BOX1, all empty.
        assert_eq!(st["pc"], serde_json::json!([14, 0, 0]));
        assert_eq!(st["boxed"].as_array().unwrap().len(), 14);
        // Roamer: species id + ROM map id + activity.
        assert_eq!(st["roamer"]["sp"], 243, "RAIKOU is national 243");
        assert_eq!(st["roamer"]["map"], "MAP_ROUTE10");
        assert_eq!(st["roamer"]["on"], true);
        assert_eq!(st["escw"], serde_json::json!(["MAP_ROUTE4", 12, 7]));
        // Last heal point resolves to a ROM map id (default: Mom's house).
        assert_eq!(
            st["lastheal"],
            "MAP_PALLET_TOWN_PLAYERS_HOUSE_1F"
        );
    }
}
