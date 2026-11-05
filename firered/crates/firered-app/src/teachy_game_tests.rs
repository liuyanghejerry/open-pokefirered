use super::*;
use firered_data::Bag;
use std::collections::BTreeSet;

struct Pad {
    input: InputState,
}
impl Pad {
    fn new() -> Self {
        super::super::init_keys();
        Self {
            input: InputState::new(),
        }
    }
    fn frame(&mut self, game: &mut FireRedGame, button: Option<GbButton>) {
        self.input.begin_frame();
        for key in [
            GbButton::A,
            GbButton::B,
            GbButton::Select,
            GbButton::Start,
            GbButton::Right,
            GbButton::Left,
            GbButton::Up,
            GbButton::Down,
            GbButton::L,
            GbButton::R,
        ] {
            if Some(key) == button {
                self.input.press(key);
            } else {
                self.input.release(key);
            }
        }
        game.update(&self.input);
    }
    fn idle(&mut self, game: &mut FireRedGame, n: usize) {
        for _ in 0..n {
            self.frame(game, None);
        }
    }
    fn tap(&mut self, game: &mut FireRedGame, key: GbButton) {
        self.frame(game, Some(key));
        self.frame(game, None);
        self.frame(game, None);
    }
}

fn fixture(empty_party: bool, has_tm: bool) -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    // Fixture construction skips only the already completed opening story;
    // every Teachy owner and its course selection is driven through real input.
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.player_name = "VERIFY".into();
    g.rival_name = "RIVAL".into();
    g.text_speed = 2;
    g.trainer_id = 0x13579bdf;
    g.rng = firered_data::EncounterRng::from_native_state(0x12345678);
    g.money = 27183;
    g.coins = 127;
    g.bag = Bag::default();
    assert!(g.bag.add("TEACHY_TV", 1));
    assert!(g.bag.add("OLD_ROD", 1));
    assert!(g.bag.add("POTION", 3));
    assert!(g.bag.add("ANTIDOTE", 2));
    if has_tm {
        assert!(g.bag.add("TM_CASE", 1));
        assert!(g.bag.add("TM02", 1));
    }
    g.registered_item = Some("TEACHY_TV".into());
    if !empty_party {
        g.set_flag("FLAG_SYS_POKEMON_GET");
        let mut mon = Mon::new(&g.pokedex, "SPINDA", 27, &["TACKLE", "PSYBEAM"]);
        mon.hp = 1;
        mon.status = Some(firered_data::battle::StatusCondition::Poison);
        mon.held_item = Some("ORAN_BERRY".into());
        mon.markings = 0xa7;
        mon.pokerus = 0x31;
        mon.apply_personality(0x88776655, &g.pokedex);
        g.party.push(mon);
    }
    g.pc_boxes[3].name = "VERIFY BOX".into();
    g.pc_boxes[3].wallpaper = 12;
    let stored = Mon::new(&g.pokedex, "SQUIRTLE", 12, &["TACKLE", "WATER_GUN"]);
    g.pc_boxes[3].insert_slot(29, stored).unwrap();
    assert!(g.pc_items.add("POTION", 7));
    g.dex_seen.push("EEVEE".into());
    g.dex_caught.push("EEVEE".into());
    g.game_stats.set("GAME_STAT_SAVED_GAME", 11);
    g.game_stats.set("GAME_STAT_USED_CUT", 3);
    g
}

/// Full real Mon/Bag/PC payloads and persistent counters, not a species/count
/// approximation. VBlank RNG and play time deliberately remain live clocks;
/// the one native QL USED_ITEM entry belongs to entering TV, not a leak.
fn payload(g: &FireRedGame) -> serde_json::Value {
    let full = serde_json::to_value(g.to_save()).unwrap();
    let keys = [
        "party",
        "bag",
        "registered_item",
        "money",
        "coins",
        "dex_seen",
        "dex_caught",
        "dex_personalities",
        "pc_boxes",
        "pc_current_box",
        "pc_items",
        "game_stats",
        "defeated_trainers",
        "picked_items",
        "hall_of_fame",
        "hall_of_fame_records",
        "player_name",
        "rival_name",
        "trainer_id",
        "player_female",
        "total_steps",
        "vs_seeker_steps",
        "vs_seeker_ready_steps",
        "trainer_rematches",
        "rematch_wins",
        "daycare",
        "daycare2",
        "daycare_egg",
        "berry_powder",
        "safari_active",
        "safari_steps",
        "repel_steps",
    ];
    serde_json::Value::Object(
        keys.into_iter()
            .map(|key| {
                (
                    key.to_string(),
                    full.get(key).cloned().unwrap_or(serde_json::Value::Null),
                )
            })
            .collect(),
    )
}

fn field_owner_snapshot(g: &FireRedGame) -> serde_json::Value {
    let save = serde_json::to_value(g.to_save()).unwrap();
    serde_json::json!({
        "epoch":g.object_pool_epoch,"generations":g.object_slot_generation,
        "object_slots":format!("{:?}",g.object_slots),
        "sprite_slots":format!("{:?}",g.field_sprite_slots),
        "sprite_ids":g.object_sprite_ids,"camera_helper":g.camera_helper_sprite,
        "camera_followed":g.camera_followed_sprite,"warp_arrow":g.warp_arrow_sprite,
        "npc":g.npcs.iter().map(|n|serde_json::json!({"map":n.object_map,"active":n.active,
            "sprite":n.sprite_name,"graphics":n.graphics_id,"x":n.px,"y":n.py,
            "facing":format!("{:?}",n.facing),"hidden":n.hidden,"invisible":n.sprite_invisible,
            "local_id":n.local_id_num,"script":n.script,"movement_type":n.movement_type,
            "frozen_frame":n.frozen_frame,"walking_to":n.walking_to,"cooldown":n.cooldown,
            "first_dock_pending":n.first_dock_pending,"route_index":n.route_idx,
            "script_step":n.script_step})).collect::<Vec<_>>(),
        "script":g.debug_state()["script"],"script_pos":g.debug_state()["script_pos"],
        "script_delay":g.debug_state()["script_delay"],"script_lock":g.script_lock,
        "story_flags":save["story_flags"],"flags":save["flags"],"vars":save["vars"],
        "object_templates":save["object_templates"],"field_objects":save["field_objects"],
        "auxiliary_objects":save["auxiliary_objects"],"map_view":save["map_view"]
    })
}

fn wait(
    g: &mut FireRedGame,
    pad: &mut Pad,
    limit: usize,
    what: &str,
    ready: impl Fn(&FireRedGame) -> bool,
) {
    for _ in 0..limit {
        if ready(g) {
            return;
        }
        pad.frame(g, None);
    }
    panic!(
        "{what} did not become ready: {}",
        g.teachy_debug().unwrap_or_else(|| g.debug_server_state())
    );
}
fn menu_ready(g: &FireRedGame) -> bool {
    g.teachy_tv.as_ref().is_some_and(|o| {
        o.entry.is_none()
            && o.returning.is_none()
            && o.bag.is_none()
            && o.party.is_none()
            && !o.battle_started
            && o.tv.snapshot().callback == crate::teachy_tv::Callback::Active
            && o.tv.snapshot().task == crate::teachy_tv::Task::Menu
            && !o.tv.snapshot().fade_active
    })
}
fn enter_field(g: &mut FireRedGame, pad: &mut Pad) {
    pad.idle(g, 2);
    pad.tap(g, GbButton::Select);
    wait(g, pad, 300, "registered TV menu", menu_ready);
    assert_eq!(
        g.teachy_tv.as_ref().unwrap().tv.return_to(),
        ReturnTo::Field
    );
}
fn bag_state(g: &FireRedGame) -> serde_json::Value {
    g.native_party_bag_parent
        .as_ref()
        .map_or(serde_json::Value::Null, |host| host.debug())
}
fn wait_bag(g: &mut FireRedGame, pad: &mut Pad) {
    wait(g, pad, 400, "native field BAG input", |g| {
        let state = bag_state(g);
        state["field_bag"]["stage"] == "Active"
            && state["callback"] == "RunBag"
            && state["task"] == "BagInput"
            && state["ready"] == true
    });
}
fn bag_row(g: &FireRedGame) -> usize {
    let state = bag_state(g);
    let pocket = state["bag_pocket"].as_u64().unwrap() as usize;
    (state["bag_row"][pocket].as_u64().unwrap() + state["bag_scroll"][pocket].as_u64().unwrap())
        as usize
}
fn open_bag_context(g: &mut FireRedGame, pad: &mut Pad) {
    pad.tap(g, GbButton::A);
    wait(g, pad, 60, "native USE/REGISTER/CANCEL popup", |g| {
        let state = bag_state(g);
        state["task"] == "BagContext"
            && state["field_bag"]["panel"] == "Context"
            && state["field_bag"]["visible_panel"] == "Context"
    });
    assert_eq!(bag_state(g)["field_bag"]["choices"][0], "USE");
    assert_eq!(bag_state(g)["field_bag"]["cursor"], 0);
}
fn open_bag(g: &mut FireRedGame, pad: &mut Pad) {
    pad.idle(g, 2);
    pad.tap(g, GbButton::Start);
    wait(g, pad, 300, "START input", |g| {
        g.menu.as_ref().is_some_and(|m| !m.root_locked())
    });
    let target = g
        .menu
        .as_ref()
        .unwrap()
        .root_items()
        .iter()
        .position(|&s| s == "BAG")
        .unwrap();
    for _ in 0..12 {
        let m = g.menu.as_ref().unwrap();
        if m.cursor == target {
            break;
        }
        pad.tap(
            g,
            if m.cursor < target {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    assert_eq!(g.menu.as_ref().unwrap().cursor, target);
    pad.tap(g, GbButton::A);
    wait_bag(g, pad);
    // The native field Bag owns three pockets and its own ListMenu. The old
    // StartMenu's five-pocket cursor is only a compatibility projection.
    for _ in 0..3 {
        let pocket = bag_state(g)["bag_pocket"].as_u64().unwrap();
        if pocket == 1 {
            break;
        }
        pad.tap(
            g,
            if pocket < 1 {
                GbButton::Right
            } else {
                GbButton::Left
            },
        );
        wait_bag(g, pad);
    }
    assert_eq!(bag_state(g)["bag_pocket"], 1);
    let target = g
        .bag
        .slots
        .iter()
        .filter(|(name, count)| {
            *count > 0
                && g.items.get(name).and_then(|item| item.pocket.as_deref()) == Some("KEY_ITEMS")
        })
        .position(|(name, _)| name == "TEACHY_TV")
        .unwrap();
    for _ in 0..12 {
        let row = bag_row(g);
        if row == target {
            break;
        }
        pad.tap(
            g,
            if row < target {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    assert_eq!(bag_row(g), target);
}
fn enter_bag(g: &mut FireRedGame, pad: &mut Pad) {
    open_bag(g, pad);
    open_bag_context(g, pad);
    pad.tap(g, GbButton::A); // USE
    wait(g, pad, 300, "bag TV menu", menu_ready);
    assert_eq!(g.teachy_tv.as_ref().unwrap().tv.return_to(), ReturnTo::Bag);
}
fn select(g: &mut FireRedGame, pad: &mut Pad, course: u8) {
    assert!(menu_ready(g));
    for _ in 0..14 {
        let s = g.teachy_tv.as_ref().unwrap().tv.snapshot();
        let at = s.scroll + s.row;
        if at == u16::from(course) {
            break;
        }
        pad.tap(
            g,
            if at < u16::from(course) {
                GbButton::Down
            } else {
                GbButton::Up
            },
        );
    }
    let s = g.teachy_tv.as_ref().unwrap().tv.snapshot();
    assert_eq!(s.scroll + s.row, u16::from(course));
    pad.tap(g, GbButton::A);
    assert_eq!(
        g.teachy_tv.as_ref().unwrap().tv.snapshot().course as u8,
        course
    );
}

fn output_dir(label: &str) -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("FIRERED_TEACHY_CAPTURE")?);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let out = root.join(format!(
        "game-native-{}-{label}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir_all(&out).unwrap();
    Some(out)
}
fn capture(g: &mut FireRedGame, out: Option<&std::path::Path>, label: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let Some(out) = out else {
        return;
    };
    fb.save_png(&out.join(format!("{label}.png"))).unwrap();
    std::fs::write(
        out.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&g.teachy_debug().unwrap_or_else(|| g.debug_server_state()))
            .unwrap(),
    )
    .unwrap();
}

struct PrivateSave(std::path::PathBuf);
impl PrivateSave {
    fn new() -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "firered-teachy-save-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for PrivateSave {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn teachy_game_bag_and_registered_field_entries_work_with_no_real_party() {
    for bag_entry in [false, true] {
        let mut g = fixture(true, false);
        let mut pad = Pad::new();
        let before = payload(&g);
        if bag_entry {
            enter_bag(&mut g, &mut pad);
        } else {
            enter_field(&mut g, &mut pad);
        }
        assert!(g.party.is_empty());
        assert_eq!(payload(&g), before);
        let owner = g.teachy_tv.as_ref().unwrap();
        assert!(!owner.tv.has_tm_case());
        // Without TM_CASE RIGHT's page movement stops at Cancel: neither TM
        // nor Register is offered by this five-row native list.
        pad.tap(&mut g, GbButton::Right);
        let s = g.teachy_tv.as_ref().unwrap().tv.snapshot();
        assert_eq!(s.scroll + s.row, 4);
        pad.tap(&mut g, GbButton::B);
        wait(&mut g, &mut pad, 300, "TV exit", |g| g.teachy_tv.is_none());
        assert!(g.party.is_empty());
        assert_eq!(payload(&g), before);
        if bag_entry {
            wait_bag(&mut g, &mut pad);
            assert_eq!(bag_state(&g)["bag_pocket"], 1);
            assert!(g
                .menu
                .as_ref()
                .is_some_and(|m| m.state == crate::battle::MenuState::Bag));
        } else {
            assert!(g.menu.is_none());
        }
    }
}

#[test]
fn teachy_game_registration_survives_private_json_save_and_fresh_load_legacy_absent_clears_it() {
    let mut g = fixture(true, true);
    let mut pad = Pad::new();
    g.registered_item = Some("OLD_ROD".into());
    open_bag(&mut g, &mut pad);
    open_bag_context(&mut g, &mut pad);
    assert_eq!(bag_state(&g)["field_bag"]["choices"][1], "REGISTER");
    pad.tap(&mut g, GbButton::Down);
    pad.tap(&mut g, GbButton::A); // actual REGISTER popup row
    wait_bag(&mut g, &mut pad);
    assert_eq!(g.registered_item.as_deref(), Some("TEACHY_TV"));
    let out = PrivateSave::new();
    let path = out.0.join("private-save.json");
    g.save_to_file(&path).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    let state = SaveState::from_json(&raw).unwrap();
    assert_eq!(state.registered_item.as_deref(), Some("TEACHY_TV"));
    let mut fresh = FireRedGame::new("PalletTown").unwrap();
    fresh.load_save(&state);
    assert_eq!(fresh.registered_item.as_deref(), Some("TEACHY_TV"));
    let mut fresh_pad = Pad::new();
    fresh_pad.idle(&mut fresh, 100);
    enter_field(&mut fresh, &mut fresh_pad);
    assert!(fresh.party.is_empty());
    let mut legacy = serde_json::to_value(&state).unwrap();
    legacy.as_object_mut().unwrap().remove("registered_item");
    let legacy = SaveState::from_json(&legacy.to_string()).unwrap();
    assert_eq!(legacy.registered_item, None);
    let mut old = FireRedGame::new("PalletTown").unwrap();
    old.registered_item = Some("OLD_ROD".into());
    old.load_save(&legacy);
    assert_eq!(old.registered_item, None);
}

#[test]
fn teachy_game_all_six_original_programs_run_naturally_through_real_owners_preserving_payload() {
    let out = output_dir("six-natural");
    for course in 0u8..6 {
        let mut g = fixture(false, true);
        use crate::battle::turn_actions::Action;
        g.battle_actions.select([(0, Action::Move), (1, Action::Item), (2, Action::Finished), (3, Action::TryFinish)]);
        let mut pad = Pad::new();
        // Register's demonstration must restore a different real registration.
        if course % 2 == 1 {
            g.registered_item = Some("OLD_ROD".into());
            enter_bag(&mut g, &mut pad);
        } else {
            enter_field(&mut g, &mut pad);
        }
        let before = payload(&g);
        select(&mut g, &mut pad, course);
        let path = out.as_ref().map(|out| out.join(format!("course-{course}")));
        if let Some(path) = &path {
            std::fs::create_dir_all(path).unwrap();
            std::fs::write(
                path.join("payload-before.json"),
                serde_json::to_vec_pretty(&before).unwrap(),
            )
            .unwrap();
        }
        let mut saw_demo = false;
        let mut saw_outro = false;
        let mut phases = BTreeSet::new();
        let mut frames = 0;
        let mut rng_handoffs = 0;
        for n in 0..24000 {
            let d = g.teachy_debug().unwrap();
            if let Some(text) = g.teachy_tv.as_ref().and_then(|o| o.text.as_ref()) {
                for line in text.lines() {
                    assert!(
                        !line.contains('\n'),
                        "course{course} TV printer must split native LF into physical rows: {line:?}"
                    );
                }
            }
            if let Some(lines) = d["bag"]["text_lines"].as_array() {
                for line in lines {
                    assert!(
                        !line.as_str().expect("native TM text row").contains('\n'),
                        "course{course} nested TM printer must split native LF into physical rows: {line}"
                    );
                }
            }
            let phase = if !d["bag"].is_null() {
                format!("bag:{}", d["bag"]["kind"].as_str().unwrap_or(""))
            } else if !d["party"].is_null() {
                format!("party:{}", d["party"]["kind"].as_str().unwrap_or(""))
            } else if d["battle_started"].as_bool() == Some(true) {
                "battle".into()
            } else {
                format!("tv:{}:{}", d["task"].as_str().unwrap_or(""), d["command"])
            };
            if phases.insert(phase.clone()) {
                let label = format!("phase-{:02}", phases.len());
                capture(&mut g, path.as_deref(), &label);
                assert_eq!(
                    payload(&g),
                    before,
                    "real payload changed in course{course} {phase}"
                );
            }
            saw_demo |= !d["bag"].is_null()
                || !d["party"].is_null()
                || d["battle_started"].as_bool() == Some(true);
            saw_outro |=
                saw_demo && d["callback"] == "Active" && d["task"] == "Cluster" && d["mode"] == 2;
            if saw_outro && menu_ready(&g) {
                frames = n;
                break;
            }
            let had_reshow = g.teachy_tv.as_ref().unwrap().reshow.is_some();
            pad.frame(&mut g, if n % 8 < 4 { Some(GbButton::A) } else { None });
            if had_reshow {
                let owner = g.teachy_tv.as_ref().unwrap();
                if owner.reshow.is_none() && owner.battle_started && owner.battle_exit.is_none() {
                    let battle = owner
                        .battle
                        .as_ref()
                        .expect("reshow returns retained battle");
                    assert_eq!(
                        (battle.rng.state(), battle.rng.calls()),
                        (g.rng.state(), g.rng.calls()),
                        "course{course} reshow must retain both shared RNG value and draw count after actual nested VBlanks and resumed turn"
                    );
                    rng_handoffs += 1;
                }
            }
            if n == 23999 {
                panic!("course{course} failed natural completion: {d}");
            }
        }
        assert!(
            saw_demo && saw_outro,
            "course{course} must include real demonstration and postprogram script"
        );
        assert_eq!(
            payload(&g),
            before,
            "course{course} real payload at menu return"
        );
        if course == 1 {
            assert!(phases.contains("bag:StatusBag") && phases.contains("party:StatusParty"));
        }
        if [1, 2, 3].contains(&course) {
            assert!(
                rng_handoffs > 0,
                "course{course} must observe a real reshow RNG handoff"
            );
        }
        if course == 2 {
            assert!(phases.contains("party:MatchupsParty"));
        }
        if course == 3 {
            assert!(phases.contains("bag:CatchingBag"));
        }
        if course == 4 {
            assert!(phases.contains("bag:TmsBag") && phases.contains("bag:TmCase"));
        }
        if course == 5 {
            assert!(phases.contains("bag:RegisterBag"));
            assert_eq!(g.registered_item.as_deref(), Some("OLD_ROD"));
        }
        if let Some(path) = &path {
            let result = serde_json::json!({
                "course": course,
                "callbacks": frames,
                "phases": phases,
                "saw_demo": saw_demo,
                "saw_outro": saw_outro,
                "rng_handoffs": rng_handoffs,
                "payload_after": payload(&g),
            });
            std::fs::write(
                path.join("result.json"),
                serde_json::to_vec_pretty(&result).unwrap(),
            )
            .unwrap();
        }
        capture(&mut g, path.as_deref(), "returned-menu");
        pad.tap(&mut g, GbButton::B);
        wait(&mut g, &mut pad, 300, "completed program exits TV", |g| {
            g.teachy_tv.is_none()
        });
        if course % 2 == 1 {
            wait_bag(&mut g, &mut pad);
            assert_eq!(bag_state(&g)["bag_pocket"], 1);
        } else {
            assert!(g.menu.is_none());
        }
        assert_eq!(
            payload(&g),
            before,
            "course{course} payload after TV closes"
        );
        assert_eq!(&g.battle_actions.snapshot().0[2..], &[12, 11],
            "course{course} returns the original unused action slots, including after battle demos");
    }
}

#[test]
fn teachy_game_program_b_cancel_returns_through_snow_to_retained_menu_and_preserves_payload() {
    let mut g = fixture(false, true);
    let mut pad = Pad::new();
    enter_field(&mut g, &mut pad);
    let before = payload(&g);
    select(&mut g, &mut pad, 5);
    wait(&mut g, &mut pad, 600, "host introduction", |g| {
        g.teachy_tv
            .as_ref()
            .is_some_and(|o| o.tv.snapshot().command == 3)
    });
    pad.tap(&mut g, GbButton::B);
    wait(&mut g, &mut pad, 150, "retained menu", menu_ready);
    let s = g.teachy_tv.as_ref().unwrap().tv.snapshot();
    assert_eq!(s.scroll + s.row, 5);
    assert_eq!(payload(&g), before);
    pad.tap(&mut g, GbButton::Select);
    wait(&mut g, &mut pad, 300, "SELECT field return", |g| {
        g.teachy_tv.is_none()
    });
    assert_eq!(payload(&g), before);
    assert!(g.menu.is_none());
}

#[test]
fn teachy_game_native_hello_text_is_two_physical_font_male_rows() {
    let mut g = fixture(false, true);
    let mut pad = Pad::new();
    enter_field(&mut g, &mut pad);
    select(&mut g, &mut pad, 0);
    wait(
        &mut g,
        &mut pad,
        1200,
        "HELLO native paragraph prompt",
        |g| {
            g.teachy_tv
                .as_ref()
                .and_then(|o| o.text.as_ref())
                .is_some_and(|text| text.native_prompt_waiting())
        },
    );
    let text = g.teachy_tv.as_ref().unwrap().text.as_ref().unwrap();
    assert_eq!(
        text.lines(),
        ["Hey, all you TRAINERS out there!", "HELLO, TRAINERS!"]
    );
    assert!(text.lines().iter().all(|line| !line.contains('\n')));
    let out = output_dir("hello-native-lines");
    capture(&mut g, out.as_deref(), "hello-two-native-rows");
}

fn camera_walk_x(g: &mut FireRedGame, pad: &mut Pad, tiles: i32) {
    let start = g.actor.tile();
    let target = (start.0 + tiles, start.1);
    for _ in 0..160 {
        if g.actor.tile() == target && !g.actor.is_moving() {
            pad.idle(g, 4); // The helper may precede the followed sprite.
            return;
        }
        pad.frame(
            g,
            if g.actor.tile() == target {
                None
            } else if tiles > 0 {
                Some(GbButton::Right)
            } else {
                Some(GbButton::Left)
            },
        );
    }
    panic!(
        "real horizontal walk {start:?}->{target:?} failed: {}",
        g.debug_state()
    );
}

fn camera_fixture() -> (FireRedGame, Pad) {
    let mut g = fixture(false, true);
    g.party[0].hp = g.party[0].max_hp;
    g.party[0].status = None;
    g.repel_steps = 1000;
    // Fixture placement only: accumulated pixels below come from actual Game
    // D-pad callbacks over a clear, non-encounter horizontal corridor.
    let (mw, mh) = (g.map.map_width() as i32, g.map.map_height() as i32);
    let corridor = (mh / 2..mh - 2)
        .flat_map(|y| (2..mw - 5).map(move |x| (x, y)))
        .find(|&(x, y)| {
            (0..4).all(|dx| {
                !g.map.is_blocked(x + dx, y)
                    && g.map.behavior_at(x + dx, y) == 0
                    && !g.npcs.iter().any(|n| n.active && n.tile() == (x + dx, y))
            })
        })
        .expect("Pallet Town has a clear four-tile normal-ground corridor");
    g.teleport(corridor.0, corridor.1);
    let mut pad = Pad::new();
    pad.idle(&mut g, 4);
    assert_eq!(g.teachy_camera.ground_offset((0, 0)), Some((0, 8)));
    camera_walk_x(&mut g, &mut pad, 2);
    assert_eq!(g.actor.tile(), (corridor.0 + 2, corridor.1));
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)),
        Some((32, 8)),
        "real two-tile walk accumulates 32 native ground pixels"
    );
    (g, pad)
}

#[test]
fn teachy_game_real_walk_ground_offset_survives_select_and_bag_into_native_slice_and_music_handoff()
{
    use crate::sfx::{AudioCommand, SfxSource};
    for bag_entry in [false, true] {
        let (mut g, mut pad) = camera_fixture();
        if bag_entry {
            enter_bag(&mut g, &mut pad);
        } else {
            enter_field(&mut g, &mut pad);
        }
        assert_eq!(
            g.teachy_camera.ground_offset((0, 0)),
            Some((32, 8)),
            "entry must retain field ground counters"
        );
        select(&mut g, &mut pad, 1); // Status is the actual Slice branch.
        let mut reached = false;
        for n in 0..2500 {
            let state = g.teachy_tv.as_ref().unwrap().tv.snapshot();
            if state.task == crate::teachy_tv::Task::Cluster && state.command == 11 {
                reached = true;
                break;
            }
            pad.frame(&mut g, if n % 8 < 4 { Some(GbButton::A) } else { None });
        }
        assert!(
            reached,
            "course must reach original pre-battle command naturally"
        );
        g.sfx.enable_external_audio();
        g.sfx.loop_se(firered_data::sfx::SE_LOW_HEALTH);
        assert!(g.sfx.se_busy_until().is_some());
        g.sfx.take_audio_commands();
        pad.frame(&mut g, None); // PrepareBattle + ResetMapMusic + m4aMPlayAllStop.
        assert_eq!(g.sfx.current_bgm(), Some(firered_data::sfx::MUS_VS_WILD));
        assert!(
            g.sfx.se_busy_until().is_none(),
            "battle handoff stops a live looping SE"
        );
        let commands = g.sfx.take_audio_commands();
        let stop = commands
            .iter()
            .position(|c| matches!(c, AudioCommand::StopAll))
            .expect("actual production StopAll command");
        let stop_se = commands.iter().position(|c| matches!(c, AudioCommand::Request(r) if r.id == firered_data::sfx::SE_LOW_HEALTH && r.source == SfxSource::LoopSeStop)).expect("live SE stopped at handoff");
        assert!(
            stop < stop_se,
            "native AllStop precedes the individual active-player stop receipt"
        );
        let mut music_started = commands.iter().any(|c| matches!(c, AudioCommand::Request(r) if r.id == firered_data::sfx::MUS_VS_WILD && r.source == SfxSource::PlayBgm));
        pad.frame(&mut g, None); // Task_StartPokedudeBattle initializes Slice.
        music_started |= g.sfx.take_audio_commands().iter().any(|c| matches!(c, AudioCommand::Request(r) if r.id == firered_data::sfx::MUS_VS_WILD && r.source == SfxSource::PlayBgm));
        assert!(
            music_started,
            "reset map-music task starts native wild battle music"
        );
        let transition = g.teachy_tv.as_ref().unwrap().transition.as_ref().unwrap();
        assert_eq!(transition.debug_snapshot()["kind"], "Slice");
        assert_eq!(
            transition.debug_snapshot()["camera_x"],
            32,
            "Slice snapshots retained ground offset, not smoothed camera/world x"
        );
        wait(
            &mut g,
            &mut pad,
            160,
            "Slice publishes native scanline offsets",
            |g| {
                g.teachy_tv
                    .as_ref()
                    .and_then(|o| o.transition.as_ref())
                    .is_some_and(|t| t.bg_hofs().is_some())
            },
        );
        let rows = g
            .teachy_tv
            .as_ref()
            .unwrap()
            .transition
            .as_ref()
            .unwrap()
            .bg_hofs()
            .unwrap();
        assert_ne!(rows[1], rows[2]);
        assert_eq!(
            (i32::from(rows[1]) + i32::from(rows[2])) / 2,
            32,
            "the original alternating Slice rows retain their real ground origin"
        );
    }
}

#[test]
fn teachy_game_camera_retarget_real_script_movement_continue_and_field_return_have_native_reset_boundaries(
) {
    use firered_data::movement::{Dir, Instruction as I, Speed};
    let (mut g, mut pad) = camera_fixture();
    let player = g.actor.tile();
    g.spawn_camera_object();
    assert!(g.camera_locked && g.camera_event.is_some());
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)),
        Some((32, 8)),
        "retarget does not reset accumulated ground offset"
    );
    assert!(g.queue_script_movement(MovementTask::camera(vec![
        I::Walk {
            dir: Dir::Right,
            speed: Speed::Normal
        },
        I::StepEnd
    ])));
    wait(
        &mut g,
        &mut pad,
        120,
        "real scripted camera movement ends",
        |g| !g.object_movement_pending(g.map.name(), 127),
    );
    pad.idle(&mut g, 4);
    assert_eq!(
        g.actor.tile(),
        player,
        "camera movement leaves the player stationary"
    );
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)),
        Some((48, 8)),
        "followed camera's real one-tile walk adds sixteen pixels"
    );
    g.remove_camera_object();
    pad.idle(&mut g, 4);
    assert!(!g.camera_locked);
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)),
        Some((48, 8)),
        "retargeting back to a different physical Sprite must not add the position jump"
    );
    let save = g.to_save();
    let mut continued = FireRedGame::new("PalletTown").unwrap();
    continued.load_save(&save);
    let mut continued_pad = Pad::new();
    continued_pad.idle(&mut continued, 4);
    assert_eq!(
        continued.teachy_camera.ground_offset((0, 0)),
        Some((0, 8)),
        "Continue reloads native camera RAM instead of persisting its old BG counter"
    );
    enter_field(&mut g, &mut pad);
    assert_eq!(g.teachy_camera.ground_offset((0, 0)), Some((48, 8)));
    pad.tap(&mut g, GbButton::B);
    wait(&mut g, &mut pad, 300, "TV field resources recreated", |g| {
        g.teachy_tv.is_none()
    });
    pad.idle(&mut g, 4);
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)),
        Some((0, 8)),
        "real TV ReturnToField resets ground while retained Bag entry does not"
    );
}

#[test]
fn teachy_game_camera_offset_survives_real_connection_and_draw_help_do_not_drift_it() {
    let mut g = fixture(false, true);
    g.party[0].hp = g.party[0].max_hp;
    g.party[0].status = None;
    g.repel_steps = 1000;
    g.enter_map("Route1", 12, 0);
    let mut pad = Pad::new();
    pad.idle(&mut g, 4);
    camera_walk_x(&mut g, &mut pad, 1);
    assert_eq!(g.teachy_camera.ground_offset((0, 0)).map(|p| p.0), Some(16));
    let helper = g.camera_helper_sprite;
    let epoch = g.object_pool_epoch;
    for _ in 0..64 {
        if g.map.name() == "ViridianCity" {
            break;
        }
        pad.frame(&mut g, Some(GbButton::Up));
    }
    assert_eq!(
        g.map.name(),
        "ViridianCity",
        "physical Up crosses Route1's real connection with x+12 rebasing"
    );
    pad.idle(&mut g, 24);
    assert_eq!(g.camera_helper_sprite, helper);
    assert_eq!(
        g.object_pool_epoch, epoch,
        "retained connection keeps the original physical field pool"
    );
    assert_eq!(
        g.teachy_camera.ground_offset((0, 0)).map(|p| p.0),
        Some(16),
        "map-coordinate rebasing must not become a 192-pixel camera move"
    );
    let before = g.teachy_camera.debug_snapshot();
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    for _ in 0..8 {
        g.draw(&mut fb);
    }
    assert_eq!(
        g.teachy_camera.debug_snapshot(),
        before,
        "draw cannot consume camera movement"
    );
    g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    g.help.save_status = 1;
    g.help.enable(false);
    g.button_mode = 0;
    pad.tap(&mut g, GbButton::L);
    wait(&mut g, &mut pad, 20, "physical L opens native HELP", |g| {
        g.help.video_state == 5
    });
    for _ in 0..20 {
        pad.frame(&mut g, None);
        g.draw(&mut fb);
    }
    assert_eq!(
        g.teachy_camera.debug_snapshot(),
        before,
        "HELP's suspended Game callbacks do not advance retained camera RAM"
    );
    pad.tap(&mut g, GbButton::L);
    wait(&mut g, &mut pad, 20, "physical L closes native HELP", |g| {
        g.help.video_state == 0
    });
    assert_eq!(g.teachy_camera.debug_snapshot(), before);
}

#[test]
fn teachy_game_bag_return_keeps_existing_field_object_pool_and_does_not_run_field_resume_scripts() {
    let mut g = fixture(false, true);
    let mut pad = Pad::new();
    open_bag(&mut g, &mut pad);
    let field_before = field_owner_snapshot(&g);
    let payload_before = payload(&g);
    let bag_cursor = bag_row(&g);
    open_bag_context(&mut g, &mut pad);
    pad.tap(&mut g, GbButton::A);
    wait(&mut g, &mut pad, 300, "bag TV menu", menu_ready);
    assert_eq!(g.teachy_tv.as_ref().unwrap().tv.return_to(), ReturnTo::Bag);
    pad.tap(&mut g, GbButton::B);
    wait(&mut g, &mut pad, 300, "TV return to original bag", |g| {
        g.teachy_tv.is_none()
    });
    wait_bag(&mut g, &mut pad);
    let menu = g.menu.as_ref().unwrap();
    assert_eq!(menu.state, crate::battle::MenuState::Bag);
    assert_eq!(bag_state(&g)["bag_pocket"], 1);
    assert_eq!(bag_row(&g), bag_cursor);
    assert_eq!(bag_state(&g)["field_bag"]["panel"], "None");
    assert!(menu.message.is_empty());
    assert_eq!(payload(&g), payload_before);
    assert_eq!(field_owner_snapshot(&g),field_before,
        "CB2_BagMenuFromStartMenu owns return: field sprites/NPCs and map scripts must stay suspended");
}
