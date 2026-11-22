//! Experience regression tests.

use super::*;

/// M951 §6's recorded gap, closed: the mon `tryfaintmon_spikes`' bill takes
/// is a faint like any other — `BattleScript_SpikesOnTargetFainted` runs
/// `getexp` where it drops (data/battle_scripts_1.s:3365-3368) and the beat
/// before it is `tryfaintmon`'s own — so the walk leaves the same record the
/// active foe's own faint leaves (`note_enemy_fainted`), pays the exp before
/// the survivor is sent out, and announces the kill with the walker's own
/// name (`Step::FaintNamed`) instead of naming the mon that stepped in.
#[test]
fn enemy_spikes_walk_pays_the_exp_of_the_mon_its_bill_takes() {
    let d = dex();
    let c = chart();
    // Three layers bill a quarter of max HP; RATTATA sits exactly on its
    // bill, so the walk takes it and GEODUDE steps in to stay.
    let queue = vec![
        Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        Mon::new(&d, "GEODUDE", 20, &["TACKLE"]),
    ];
    let first_bill = (queue[0].max_hp / 4).max(1);
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    b.enemy.hp = 5;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(queue.clone());
    b.enemy_queue[0].hp = first_bill;
    let before = b.party[0].exp;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    // `Cmd_getexp`'s own arithmetic: the yield * level / 7, ×1.5 in a
    // trainer battle. The foe's faint pays first (PIDGEY, 55 * 22 / 7 =
    // 172, ×1.5 = 258) and the bill's kill second (RATTATA, 57 * 20 / 7 =
    // 162, ×1.5 = 243).
    let award = |species: &str, level: u8| {
        (d.species(species).unwrap().exp_yield as u32 * level as u32 / 7) * 150 / 100
    };
    assert_eq!(award("RATTATA", 20), 243, "the walker's own award");
    assert_eq!(b.party[0].exp,before,"planning does not bank either faint award");
    let rat_beat = steps
        .iter()
        .position(
            |s| matches!(s, Step::ExpBar { text: Some(t), .. }
                if t == "SNORLAX gained\n243 EXP. Points!")
        )
        .expect("the kill's exp reaches the party with its own beat");
    let sent_out = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t.ends_with("sent out GEODUDE!")))
        .expect("the survivor is the one sent out");
    assert!(rat_beat < sent_out, "getexp runs at the kill, before the send-out");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
    b.script=steps.clone();b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
    let mut input=InputState::default();
    for _ in 0..8000 {
        if b.script_pos>=sent_out {break;}
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert!(b.script_pos>=sent_out,"both awards finish before the survivor is sent out");
    assert_eq!(b.party[0].exp,before+award("PIDGEY",22)+award("RATTATA",20),"queued faint awards accumulate without overwriting");
    // The walker's record is the one the exp read: species, level and the
    // participants of the moment.
    assert_eq!(
        b.fainted_enemies
            .iter()
            .filter(|(s, l, _)| s == "RATTATA" && *l == 20)
            .count(),
        1,
        "the kill is noted as a faint: {:?}",
        b.fainted_enemies.iter().map(|(s, l, _)| (s.clone(), *l)).collect::<Vec<_>>()
    );
    assert!(
        b.fainted_enemies.iter().any(|(s, _, _)| s == "PIDGEY"),
        "and the active foe's own faint is noted the same way"
    );
    // Every line the walk's own name appears on: its bill and its faint.
    let named: Vec<String> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ShowText(t) => Some(t.clone()),
            Step::ExpBar { text: Some(t), .. } => Some(t.clone()),
            Step::FaintNamed { name, .. } => Some(format!("{name} fainted!")),
            _ => None,
        })
        .filter(|t| t.contains("RATTATA"))
        .collect();
    assert_eq!(
        named,
        vec!["Foe RATTATA is hurt by SPIKES!".to_string(), "Foe RATTATA fainted!".to_string()],
        "the bill and the faint are what names it: no send-out, no `Step::Faint`"
    );
    assert_eq!(
        steps.iter().filter(|s| matches!(s, Step::Faint { .. })).count(),
        1,
        "the display's own faint step stays the active foe's"
    );
    // The step's handler renders and cues it like `Step::Faint` would, off
    // the fields the step carries instead of off the battler on the field.
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    b.script = vec![Step::FaintNamed {
        is_player: false,
        name: "Foe RATTATA".into(),
        species: "RATTATA".into(),
    }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.message, vec!["Foe RATTATA".to_string(), "fainted!".to_string()]);
    let cues = b.take_sfx_requests();
    let cry = firered_data::cries::cry("RATTATA").unwrap().cry_id;
    assert!(
        cues.iter().any(|r| r.id == firered_data::sfx::SE_FAINT
            && r.pan == Some(crate::sfx::SOUND_PAN_TARGET)),
        "the faint cue pans to the foe's side: {cues:?}"
    );
    assert!(
        cues.iter().any(|r| r.id == cry
            && r.cry_mode == Some(firered_data::cries::CryMode::Faint)
            && r.pan == Some(25)),
        "and the walker's own cry plays: {cues:?}"
    );
    // The queue runs out on the spikes: that last mon's kill is the very
    // case the walk stops on, and its exp pays too (the send-out branch is
    // never reached, so the walk's last entry is a dead one).
    let mut b = Battle::new(&d, vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])], "PIDGEY", 22, 5);
    b.enemy.hp = 5;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    b.player_spikes = 3;
    b.admit_test_enemy_bench(vec![queue[0].clone()]);
    b.enemy_queue[0].hp = first_bill;
    let before = b.party[0].exp;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(b.enemy_queue.is_empty(), "the queue ran out on the spikes");
    assert_eq!(b.party[0].exp,before,"last-walker reward also waits for playback");
    b.script=steps.clone();b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
    let mut input=InputState::default();
    for _ in 0..8000 {
        if b.outcome.is_some() {break;}
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert!(b.outcome.is_some(),"last-walker EXP resolves before victory");
    assert_eq!(
        b.party[0].exp,
        before + award("PIDGEY", 22) + award("RATTATA", 20),
        "the last walked mon's kill pays like the others"
    );
    // The last walker died on its bill, so it still gets the walk's own hurt
    // line, where `BattleScript_SpikesOnFaintedBattler` prints it: ahead of
    // its `tryfaintmon` and the `getexp` that follows
    // (data/battle_scripts_1.s:3371-3390).
    let hurt = steps
        .iter()
        .position(|s| matches!(s, Step::ShowText(t) if t == "Foe RATTATA is hurt by SPIKES!"))
        .expect("the last walker's bill is printed even though it died");
    let rat_beat = steps
        .iter()
        .position(
            |s| matches!(s, Step::ExpBar { text: Some(t), .. }
                if t == "SNORLAX gained\n243 EXP. Points!")
        )
        .expect("and its exp gets its beats");
    assert_walker_faints_where_it_drops(&steps, "Foe RATTATA", "RATTATA", rat_beat);
    let end = steps
        .iter()
        .position(|s| matches!(s, Step::End(BattleOutcome::Won)))
        .expect("the trainer is done");
    assert!(
        hurt < rat_beat && rat_beat < end,
        "the hurt line runs before the kill's getexp, and that before the battle is called"
    );
}

/// M845: `drawlvlupbox`'s box — the ROM's own rows and its two pages.
    /// The mon is the ROM's save's Charmander (the dump test below has the
    /// same fixture): level 5 with the stats its frames show, so the level-up
    /// to 6 reads MAX. HP + 2, ATTACK + 1, … and the new values exactly as
    /// the ROM's box does (the box's own frames match pixel for pixel —
    /// docs/regression-m845).
    #[test]
    fn level_up_box_shows_the_roms_own_rows() {
        let d = dex();
        let c = chart();
        let g = firered_data::Growth::load();
        let mut mon = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
        mon.ivs = [22, 5, 15, 20, 20, 17];
        mon.nature = 4; // Naughty: +Attack, -Sp. Def
        mon.personality = 0x0000_0080;
        g.recalc_stats(&mut mon, &d);
        mon.hp = 8;
        let mut b = Battle::new_trainer(
            &d,
            vec![mon],
            vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])],
            "RIVAL".into(),
            3,
        );
        b.terrain = firered_data::battle::TERRAIN_BUILDING;
        settle_intro(&mut b, &d, &c);
        b.party[0].hp = 8;
        b.player.hp = 8;
        b.enemy.hp = 1;
        b.player.speed = 999;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        let box_beat = steps
            .iter()
            .position(|s| matches!(s, Step::LevelUpBox { .. }))
            .expect("the level-up's box");
        let rows = match steps[box_beat] {
            Step::LevelUpBox { rows } => rows,
            _ => unreachable!(),
        };
        assert_eq!(
            rows,
            [(2, 22), (1, 12), (1, 11), (1, 13), (1, 10), (2, 14)],
            "the ROM's own deltas and values (its frame shows +2/+1/+1/+1/+1/+2 \
             and 22/12/11/13/10/14)"
        );
        b.script = steps;
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        let mut input = InputState::new();
        let mut pages = Vec::new();
        // 2000: the strike's own beats (the attack line, the animation, the
        // bar, `resultmessage`) plus the exp line's before the box appears —
        // each line holds the script's own wait (M1014).
        for _ in 0..2000 {
            input.begin_frame();
            if b.level_box.is_some() {
                input.press(GbButton::A);
            }
            b.update(&d, &c, &input);
            input.release(GbButton::A);
            pages.push(b.level_box.map(|x| x.page).unwrap_or(0));
        }
        // Page 1 while the line is up, page 2 on the first press, gone on the
        // next (`Cmd_drawlvlupbox` states 6 and 8).
        assert!(pages.contains(&1) && pages.contains(&2), "both pages come up: {pages:?}");
        let p1 = pages.iter().position(|p| *p == 1).unwrap();
        let p2 = pages.iter().position(|p| *p == 2).unwrap();
        assert!(p2 > p1, "page 2 follows page 1");
        assert!(
            pages[p2 + 1..].iter().all(|p| *p == 0),
            "the second press closes it: {:?}",
            &pages[p2..p2 + 4]
        );
    }

/// Dump the level-up's own frames — the healthbox flash and the box —
/// for the ROM comparison (writes /tmp, ignored by default):
/// `cargo test -p firered-app -- --ignored level_up_frame_dump`.
///
/// The battle is the ROM's own first one, matched down to the mon:
/// CHARMANDER at level 5 with the six stats the ROM's save shows
/// (20/11/10/12/9/12, so the level-up's box reads +2/+1/+1/+1/+1/+2 and
/// 22/12/11/13/10/14), 8 HP of 20 (it took two Tackles), exp at the
/// level's own entry (135) and a SQUIRTLE at level 5 for the foe — the
/// 70-exp award the ROM's frame prints comes out of that by itself.
#[test]
#[ignore]
fn level_up_frame_dump() {
    use dotzuki_engine::render_config::RenderConfig;
    // The dump's own directory: it used to be assumed to exist, so a
    // machine whose /tmp has never held it died on a NotFound in the first
    // frame write (M871).  `M845_DIR` lets the caller redirect it.
    let out_dir =
        std::env::var_os("M845_DIR").map(std::path::PathBuf::from)
            .unwrap_or_else(|| crate::regression_scratch_dir().join("m845"));
    std::fs::create_dir_all(&out_dir).unwrap();
    let d = dex();
    let c = chart();
    let mut mon = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
    // Naughty (+Atk, -SpD) with the IVs that land the ROM's two sets.
    mon.ivs = [22, 5, 15, 20, 20, 17];
    mon.nature = 4;
    mon.personality = 0x0000_0080; // male (`GenderFromSpeciesAndPersonality`)
    firered_data::Growth::load().recalc_stats(&mut mon, &d);
    assert_eq!(
        (mon.max_hp, mon.attack, mon.defense, mon.sp_atk, mon.sp_def, mon.speed),
        (20, 11, 10, 12, 9, 12),
        "the ROM's own level-5 stats (its box's deltas come out of these)"
    );
    mon.hp = 8; // two Tackles in
    let mut b = Battle::new_trainer(&d, vec![mon], vec![Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"])], "RIVAL".into(), 3);
    // Oak's lab is the building terrain.
    b.terrain = firered_data::battle::TERRAIN_BUILDING; // Oak's lab
    settle_intro(&mut b, &d, &c);
    b.party[0].hp = 8;
    b.player.hp = 8;
    assert_eq!(b.player.max_hp, 20, "level 5's max HP");
    b.enemy.hp = 1;
    b.player.speed = 999;
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    let first_beat = steps.iter().position(|s| matches!(s, Step::ExpBar { .. })).unwrap();
    b.script = steps;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut input = InputState::new();
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    let mut log = String::new();
    let mut n = 0usize;
    for f in 0..1400 {
        input.begin_frame();
        if b.level_box.is_some() {
            input.press(GbButton::A);
        }
        b.update(&d, &c, &input);
        input.release(GbButton::A);
        b.draw(&mut fb);
        // Only the level-up's own windows: from the exp beat until the
        // box is gone again.
        if b.script_pos >= first_beat {
            std::fs::write(out_dir.join(format!("port_{f:04}.rgba")), &fb.data).unwrap();
            log.push_str(&format!(
                "{f} pos={} flash={} box={} strip_level={:?} hp={}\n",
                b.script_pos,
                b.level_flash.map(|x| x.t).unwrap_or(9999),
                b.level_box.map(|x| x.page).unwrap_or(0),
                b.exp_bar.as_ref().map(|x| x.level()),
                b.player.hp,
            ));
            n += 1;
        }
        if b.level_box.is_none() && b.script_pos > first_beat + 3 {
            break;
        }
    }
    std::fs::write(out_dir.join("port_frames.log"), log).unwrap();
    eprintln!("dumped {n} frames to {}", out_dir.display());
}

/// M381: the player's healthbox carries the ROM's EXP strip — frame y
/// 104, x 158..222, filled from the level's experience range.
#[test]
fn player_exp_bar_follows_the_level_range() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let growth = firered_data::Growth::load();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    settle_intro(&mut b, &d, &chart());
    let element = firered_data::battle_bg::element("exp_bar").unwrap();
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    // Count the element's own fill colour (the art's baked frame is
    // opaque everywhere, so "non-black" would not tell the fill apart).
    let full = element.tile(8);
    let mid = (3 * 8) * 4;
    let fill = [full[mid], full[mid + 1], full[mid + 2]];
    let count = |fb: &FrameBuffer| {
        let mut n = 0;
        for y in 104..112 {
            for x in 158..222 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb.data[i..i + 3] == fill {
                    n += 1;
                }
            }
        }
        n
    };
    // A freshly built mon sits at the bottom of its level (exp = the
    // level's entry point) -> at most a sliver of bar.
    b.draw(&mut fb);
    let at_level_start = count(&fb);
    // Halfway to the next level fills about half the strip.
    let base = growth.exp_for_level(&b.player.species, b.player.level);
    let next = growth.exp_for_level(&b.player.species, b.player.level + 1);
    b.player.exp = base + (next - base) / 2;
    let mut fb2 = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    b.draw(&mut fb2);
    let halfway = count(&fb2);
    assert!(
        halfway > at_level_start + 40,
        "halfway exp draws more bar ({halfway} vs {at_level_start})"
    );
}

/// M844: the exp bar's own clock (`Task_GiveExpWithExpBar`,
/// src/battle_controller_player.c:1092-1131 over `MoveBattleBar`'s exp
/// branch, src/battle_interface.c:1857-1884): the strip sits still for
/// 13 frames — the beat `SE_EXP` plays over — and then crawls
/// `increment = gained / (pixels the pass covers)` exp points a frame,
/// which is the ROM's about-one-pixel-a-frame.
///
/// Numbers pinned by hand for CHARMANDER's level 12 -> 13 (medium-slow:
/// 973 -> 1261, so the strip's 64 px span 288 exp) and the 39-exp award a
/// level-5 PIDGEY pays: `px(0) = 0` and `px(39) = 39 * 64 / 288 = 8`, so
/// `increment = 39 / 8 = 4`, ten steps to 39, and the strip lights
/// 0,0,0,0,0,0,0,0,0,0,0,0,0, 1,1,2,3,4,5,6,7,8,8 — the first step's `4`
/// exp is too little for a pixel of its own, so `CalcBarFilledPixels`'
/// floor (`numPixelsToFill == 0 && newValue > 0`) lights the strip's
/// first one instead, and the last step lands on the same 8 px.
#[test]
fn exp_bar_holds_thirteen_frames_then_crawls_a_pixel_a_frame() {
    let mut bar = ExpBar::start(ExpPass { old: 0, gained: 39, max: 288, level: 12, levels_up: false, hp: (0, 0) });
    let mut seen = Vec::new();
    for _ in 0..24 {
        bar.tick();
        seen.push((bar.filled_pixels(), bar.done));
    }
    // 13 frames of hold, nothing drawn differently.
    assert!(
        seen[..13].iter().all(|&(px, done)| px == 0 && !done),
        "the 13-frame hold: {:?}",
        &seen[..13]
    );
    // …then one step a frame, the detect frame included.
    assert_eq!(
        &seen[13..],
        &[
            (1, false), (1, false), (2, false), (3, false), (4, false),
            (5, false), (6, false), (7, false), (8, false), (8, false),
            (8, true),
        ],
        "the crawl's own frames"
    );
    // A 14th call never comes: the task hands the battler back on the
    // frame it sees −1.
    bar.tick();
    assert_eq!((bar.filled_pixels(), bar.done), (8, true));
}

/// M844: a pass that has nowhere to go is over on `MoveBattleBar`'s very
/// first call — that is the healthbox redraw a level-up gets
/// (`Task_UpdateLvlInHealthbox` → `UpdateHealthboxAttribute(HEALTHBOX_ALL)`
/// → `SetBattleBarStruct(maxExpBarValue, 0, 0)`), where the bar lands at
/// zero in the *new* level's range.
#[test]
fn exp_bar_at_rest_is_done_at_once() {
    let bar = ExpBar::start(ExpPass { old: 0, gained: 0, max: 351, level: 13, levels_up: false, hp: (0, 0) });
    assert!(bar.done, "nothing to move");
    assert_eq!(bar.filled_pixels(), 0, "the new range's empty bar");
    assert_eq!(bar.level(), 13);
    // A level shorter than the strip takes the ROM's fractional branch,
    // and its first call answers −1 the same way.
    let small = ExpBar::start(ExpPass { old: 0, gained: 0, max: 19, level: 2, levels_up: false, hp: (0, 0) });
    assert!(small.done);
    assert_eq!(small.filled_pixels(), 0);
}

/// M844: the drawn strip is the animation's while a gain plays out, and
/// the gain walks the bar through a level-up the way the ROM does — the
/// message and the first pass together, the level-up's own beat with the
/// bar reset into the new range, then the rest of the award in it.
#[test]
fn exp_gain_walks_the_bar_through_a_level_up() {
    use dotzuki_engine::render_config::RenderConfig;
    let d = dex();
    let c = chart();
    let g = firered_data::Growth::load();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    settle_intro(&mut b, &d, &c);
    // One exp short of level 13, so the 39-exp award levels up and has 38
    // to spare — the second pass, in the new level's range.
    b.party[0].exp = g.exp_for_level("CHARMANDER", 13) - 1;
    b.player.exp = b.party[0].exp;
    b.enemy.hp = 1;
    b.player.speed = 999; // the strike lands first
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    let beats: Vec<(u8, u32, u32, u32, bool, Option<&str>)> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ExpBar { text, pass, level_up, .. } => {
                let p = pass.expect("the mon on screen moves the bar");
                Some((p.level, p.old, p.gained, p.max, *level_up, text.as_deref()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        beats,
        vec![
            // `Task_PrepareToGiveExpWithExpBar` banks the last exp of
            // level 12 (287 of 288) with the award's own line.
            (12, 287, 1, 288, false, Some("CHARMANDER gained\n39 EXP. Points!")),
            // The level lands: `BattleScript_LevelUp`'s line, and the
            // healthbox redrawn with the bar empty in level 13's range
            // (1261 -> 1612 = 351).
            (13, 0, 0, 351, true, Some("CHARMANDER grew to\nLV. 13!")),
            // What is left walks the new range, with the same line up.
            (13, 0, 38, 351, false, None),
        ],
        "the award's own beats"
    );
    // The strip the healthbox draws, frame by frame (the beats are
    // applied by the ordinary step clock; the important part here is what
    // the bar itself does under them).
    let element = firered_data::battle_bg::element("exp_bar").unwrap();
    let full = element.tile(8);
    let mid = (3 * 8) * 4;
    let fill = [full[mid], full[mid + 1], full[mid + 2]];
    let mut fb = FrameBuffer::new(
        RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
        Rgba::rgb(0, 0, 0),
    );
    let count = |fb: &FrameBuffer| {
        let mut n = 0;
        for y in 104..112 {
            for x in 158..222 {
                let i = (y * SCREEN_W + x) as usize * 4;
                if fb.data[i..i + 3] == fill {
                    n += 1;
                }
            }
        }
        n
    };
    b.script = steps;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut idle = InputState::new();
    let first = b
        .script
        .iter()
        .position(|s| matches!(s, Step::ExpBar { .. }))
        .unwrap();
    let mut strip = Vec::new();
    let mut levels = Vec::new();
    let mut pos = Vec::new();
    let mut printed = Vec::new();
    for _ in 0..1200 {
        idle.begin_frame();
        // The level-up box's own pages wait for presses (`Cmd_drawlvlupbox`
        // states 6/8); the free-slot learned page also has its own prompt.
        if b.level_box.is_some() || b.learn_page.as_ref().is_some_and(|p|p.waiting()) {
            idle.press(GbButton::A);
        }
        b.update(&d, &c, &idle);
        idle.release(GbButton::A);
        b.draw(&mut fb);
        // The element's fill colour covers two pixel rows of each lit
        // column, so the count is the strip's own pixels × 2.
        strip.push(count(&fb) / 2);
        levels.push(b.exp_bar.as_ref().map(|x| x.level()));
        pos.push(b.script_pos);
        printed.push(b.message_typed());
        if b.script_pos >= b.script.len() {
            break;
        }
    }
    let frame_of = |want: usize| pos.iter().position(|&p| p == want).expect("a step's frame");
    // The strip is the pass's own start (287 of 288 exp -> 63 px) from the
    // moment the gain is banked, and the beat's 13-frame hold leaves it
    // there — the single exp the pass hands over takes it to 64 on the
    // first step.
    // Original getexp case 3 begins the bar only after print controller return.
    let beat = pos.iter().enumerate().find(|(i,p)|**p==first && printed[*i]).map(|(i,_)|i).expect("complete experience caption");
    assert!(strip[..beat].iter().all(|&p| p == 63), "the pre-gain strip is the pass's start");
    assert_eq!(levels[beat - 1], Some(12), "the level the pass belongs to");
    assert!(
        strip[beat..beat + 14].iter().all(|&p| p == 63),
        "the hold: {:?}",
        &strip[beat..beat + 14]
    );
    assert_eq!(strip[beat + 14], 64, "one pixel a frame into the last one");
    // …and the level-up's beat: the bar back at zero, in level 13's range.
    let level_beat = frame_of(first + 1);
    assert_eq!(strip[level_beat], 0, "the new range starts empty");
    assert_eq!(levels[level_beat], Some(13), "the level came with it");
    let reset = level_beat;
    // The second pass crawls 38 of 351 exp — 38 * 64 / 351 = 6 px — and
    // the strip lands there (the steps' own clock keeps it up).
    let last = strip[reset..].iter().copied().max().unwrap();
    assert_eq!(last, 6, "the rest of the award: {:?}", &strip[reset..]);
}

/// M844: frame-for-frame against the ROM's own first battle. The capture
    /// (/tmp/m844, an mGBA drive of Oak's lab from the saved action menu, a
    /// screenshot a frame) reads the strip's fill straight off the frames:
    ///
    /// - the exp gain's beat at 27401, the strip still 0 px;
    /// - 13 frames of nothing (27402-27414) — `Task_GiveExpWithExpBar`'s hold;
    /// - 27415..27478: exactly one pixel a frame, 1 px to 64 px;
    /// - 27479: the mon's level byte flips 5 -> 6 (the pass's −1 frame);
    /// - 27502: the strip drops back to 0 — the redraw after the level-up's
    ///   23-frame animation;
    /// - 27789..27817: the leftover exp crawls 1 px .. 29 px, one a frame.
    ///
    /// The award is the ROM's own 70 ("CHARMANDER gained 70 EXP. Points!" on
    /// the frame): SQUIRTLE's FRLG `expYield` is 66, so 66 * 5 / 7 = 47, and
    /// a trainer battle's ×1.5 makes 70. CHARMANDER at level 5 holds 135 exp
    /// of the level's 44 (135 -> 179), so the award fills the bar exactly once
    /// and leaves 26 of level 6's 57.
    #[test]
    fn exp_bar_matches_the_roms_own_frames() {
        use dotzuki_engine::render_config::RenderConfig;
        let d = dex();
        let c = chart();
        let g = firered_data::Growth::load();
        // The lab's starter: level 5, at the level's own entry.
        let party = vec![Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"])];
        assert_eq!(g.exp_for_level("CHARMANDER", 5), 135);
        assert_eq!(party[0].exp, 135);
        let foe = Mon::new(&d, "SQUIRTLE", 5, &["TACKLE"]);
        let mut b = Battle::new_trainer(&d, party, vec![foe], "RIVAL".into(), 3);
        settle_intro(&mut b, &d, &c);
        b.enemy.hp = 1;
        b.player.speed = 999;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        let beats: Vec<(u8, u32, u32, u32, bool, Option<&str>)> = steps
            .iter()
            .filter_map(|s| match s {
                Step::ExpBar { text, pass, level_up, .. } => {
                    let p = pass.expect("the mon on screen moves the bar");
                    Some((p.level, p.old, p.gained, p.max, *level_up, text.as_deref()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            beats,
            vec![
                (5, 0, 44, 44, false, Some("CHARMANDER gained\n70 EXP. Points!")),
                (6, 0, 0, 57, true, Some("CHARMANDER grew to\nLV. 6!")),
                (6, 0, 26, 57, false, None),
            ],
            "the ROM's own award and the levels it walks"
        );
        let element = firered_data::battle_bg::element("exp_bar").unwrap();
        let full = element.tile(8);
        let mid = (3 * 8) * 4;
        let fill = [full[mid], full[mid + 1], full[mid + 2]];
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let count = |fb: &FrameBuffer| {
            let mut n = 0;
            for y in 104..112 {
                for x in 158..222 {
                    let i = (y * SCREEN_W + x) as usize * 4;
                    if fb.data[i..i + 3] == fill {
                        n += 1;
                    }
                }
            }
            n
        };
        b.script = steps;
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        let mut idle = InputState::new();
        // One frame at a time: the strip's own pixels, the step the script is
        // parked on, and the level the box prints.
        let first_beat = b
            .script
            .iter()
            .position(|s| matches!(s, Step::ExpBar { .. }))
            .unwrap();
        let mut strip = Vec::new();
        let mut pos = Vec::new();
        let mut printed = Vec::new();
        let mut flash = Vec::new();
        let mut box_corner = Vec::new();
        for _ in 0..1400 {
            idle.begin_frame();
            // The level-up box's own pages wait for presses, like the ROM's;
            // the rest of the script does not.
            if b.level_box.is_some() {
                idle.press(GbButton::A);
            }
            b.update(&d, &c, &idle);
            idle.release(GbButton::A);
            b.draw(&mut fb);
            strip.push(count(&fb) / 2);
            pos.push(b.script_pos);
            printed.push(b.message_typed());
            flash.push(b.level_flash.map(|f| f.coeff()).unwrap_or(0));
            let i = ((107 * SCREEN_W + 160) as usize) * 4;
            box_corner.push(fb.data[i..i + 3] == [255, 255, 255]);
            if b.script_pos >= b.script.len() {
                break;
            }
        }
        let frame_of = |want: usize| pos.iter().position(|&p| p == want).expect("a step's frame");
        // The strip is still the pre-gain one — empty — while the faint's own
        // lines print (the ROM's own 27380..27400 read 0 px).
        // Original getexp case 3 begins the bar only after print controller return.
        let beat = pos.iter().enumerate().find(|(i,p)|**p==first_beat && printed[*i]).map(|(i,_)|i).expect("complete experience caption");
        assert!(
            strip[..beat].iter().all(|&p| p == 0),
            "nothing before the exp message: {:?}",
            &strip[..beat]
        );
        // The beat applies: the message, and 13 frames of hold — the ROM's
        // 27402..27414 — before the first pixel.
        assert!(beat > 0, "the faint's lines come first");
        assert_eq!(strip[beat], 0, "the banked pass starts where the record is");
        assert_eq!(
            &strip[beat + 1..beat + 14],
            &[0i32; 13],
            "the 13-frame hold"
        );
        // …then exactly one pixel a frame to the far end: the ROM's
        // 27415..27478, one line.
        assert_eq!(
            &strip[beat + 14..beat + 78],
            &(1..=64i32).collect::<Vec<_>>()[..],
            "one pixel a frame into the level's end"
        );
        // The landing frame launches the level-up's flash (`B_ANIM_LVL_UP`) —
        // the ROM's 27479..27501: 4 frames of setup, 8 up to the peak's
        // coefficient 16, 8 back down to 0, then 2 frames of nothing before
        // the redraw. The strip does not move through any of it.
        let land = beat + 78;
        assert_eq!(
            &flash[land..land + 23],
            &[0, 0, 0, 0, 0, 2, 4, 6, 8, 10, 12, 14, 16, 14, 12, 10, 8, 6, 4, 2, 0, 0, 0],
            "the flash's own frames"
        );
        assert!(
            strip[land..land + 23].iter().all(|&p| p == 64),
            "the bar holds at the level's end through the flash"
        );
        // The level-up's beat: the strip back at zero in the new range, 23
        // frames after the landing — the ROM's redraw
        // (`Task_UpdateLvlInHealthbox`), which the script's next line follows
        // (the ROM's print lands at 27508, the redraw at 27502, with the
        // fanfare and print commands in between).
        let level_beat = frame_of(first_beat + 1);
        assert_eq!(
            level_beat,
            beat + 101,
            "13 hold + 64 steps + the −1 frame + the 23-frame flash: \
             the ROM's 27401 -> 27479 -> 27502"
        );
        assert_eq!(strip[level_beat], 0, "the new range starts empty");
        let beat_level = |i: usize| match &b.script[i] {
            Step::ExpBar { text, pass, level_up, .. } => {
                (text.clone(), *pass, *level_up)
            }
            _ => panic!("step {i} is not an exp beat"),
        };
        assert_eq!(
            beat_level(first_beat + 1),
            (
                Some("CHARMANDER grew to\nLV. 6!".to_string()),
                // This test's mon sits at full HP 20 and its IVs leave the
                // level-6 max at 20 too, so the redraw shows 20/20 (the
                // ROM-matching mon's 8/20 -> 10/22 is the dump test's).
                Some(ExpPass { old: 0, gained: 0, max: 57, level: 6, levels_up: false, hp: (20, 20) }),
                true,
            ),
            "the redraw's own beat"
        );
        // The box sits between the level-up's line and the rest of the award
        // (`drawlvlupbox`), so the second pass's own beat is one step further
        // on: page 1, page 2 on a press, close on the next, then the bar.
        let box_beat = first_beat + 2;
        assert!(
            matches!(b.script[box_beat], Step::LevelUpBox { .. }),
            "the box's own beat"
        );
        // The box covers the strip's end of the healthbox (it is BG1 in front
        // of everything there), so the marker is its white field where the
        // strip's own pixels sat.
        let box_frame = frame_of(box_beat);
        assert!(box_corner[box_frame], "the box's frame is drawn");
        assert!(
            !box_corner[box_frame - 1] && !box_corner[box_frame + 3],
            "and only while the box is up: {:?}",
            &box_corner[box_frame - 1..box_frame + 4]
        );
        // The second pass: 26 of level 6's 57 exp — the ROM's own 29 pixels,
        // one a frame (27789..27817).
        let second_beat = frame_of(first_beat + 3);
        assert_eq!(
            &strip[second_beat + 14..second_beat + 43],
            &(1..=29i32).collect::<Vec<_>>()[..],
            "the leftover exp's crawl {:?}",
            &strip[second_beat..second_beat + 45]
        );
        assert_eq!(strip[second_beat + 43], 29, "…and it lands on the ROM's 29 px");
    }

/// M844: a press cannot cut the bar short — the ROM's exp task owns the
/// battler until `Task_GiveExpWithExpBar` sees −1
/// (src/battle_controller_player.c:1092-1131), so the script waits for the
/// strip however hard A is mashed.
#[test]
fn exp_bar_is_not_skippable() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    settle_intro(&mut b, &d, &c);
    b.enemy.hp = 1;
    b.player.speed = 999;
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    b.script = steps;
    b.script_pos = 0;
    b.phase = BattlePhase::Resolving { t: 0 };
    b.apply_step_text();
    let mut input = InputState::new();
    let mut a = InputState::new();
    let mut frames = 0;
    while !matches!(b.script[b.script_pos], Step::ExpBar { .. }) {
        input.begin_frame();
        b.update(&d, &c, &input);
        frames += 1;
        assert!(frames < 1000, "the win's lines never got to the exp");
    }
    while !b.message_typed() {
        input.begin_frame();b.update(&d,&c,&input);
        assert!(!b.exp_bar.as_ref().unwrap().stepped);
    }
    assert_eq!(b.exp_bar.as_ref().map(|bar| bar.done), Some(false));
    // Mash A for the whole crawl: the step must not move on until the bar
    // has landed, and the bar must not lose a frame of its hold.
    let pos = b.script_pos;
    let mut ticks = 0;
    while matches!(b.script[b.script_pos], Step::ExpBar { .. }) {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        ticks += 1;
        assert!(ticks < 2000, "the bar never landed");
        if let Some(bar) = &b.exp_bar {
            // 13 frames of hold + one ExpBar tick each: the crawl's own
            // clock ignores the presses.
            if ticks > 40 {
                assert!(bar.done, "still crawling after {ticks} mashed frames");
            }
        }
    }
    assert!(b.script_pos > pos);
    assert!(b.exp_bar.is_none(), "the next beat hands the strip back");
}

/// M844: only the mon that is actually out moves the bar. An EXP SHARE
/// award to the bench is given without touching the strip —
/// `Task_GiveExpToMon`'s first branch ("Give exp without moving the
/// expbar", src/battle_controller_player.c:1032-1067) — while the line
/// prints like any other and a level it buys still gets its own beat.
#[test]
fn exp_share_award_moves_no_bar() {
    let d = dex();
    let c = chart();
    let mut party = vec![Mon::new(&d, "CHARMANDER", 12, &["SCRATCH"])];
    let mut bench = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    bench.held_item = Some("EXP_SHARE".into());
    party.push(bench);
    let mut b = Battle::new(&d, party, "PIDGEY", 5, 3);
    settle_intro(&mut b, &d, &c);
    b.enemy.hp = 1;
    b.player.speed = 999;
    let steps = b.plan_turn(&d, &c, "SCRATCH");
    let lines: Vec<String> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ExpBar { text: Some(t), .. } if t.contains("EXP. Points!") => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert!(
        lines.iter().any(|t| t.contains("RATTATA")),
        "the share's own line: {lines:?}"
    );
    let bars: Vec<Option<u8>> = steps
        .iter()
        .filter_map(|s| match s {
            Step::ExpBar { pass, .. } => Some(pass.map(|p| p.level)),
            _ => None,
        })
        .collect();
    assert_eq!(
        bars,
        vec![Some(12), None],
        "the bench's award carries no pass (the active mon's own does)"
    );
}

/// M556: the player's low-HP beep — `HandleLowHpMusicChange` starts
/// `SE_LOW_HEALTH` once when the bar reaches the red band and
/// `m4aSongNumStop`s it when the bar leaves the band or the battle ends
/// (src/battle_gfx_sfx_util.c:811-832, src/battle_main.c:1470/:3937).
#[test]
fn exp_recipients_use_live_active_hp_and_leave_fainted_participants_unpaid() {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    let lead=Mon::new(&d,"CHARMANDER",5,&["SCRATCH"]);
    let mut share=Mon::new(&d,"PIDGEY",4,&["TACKLE"]);share.held_item=Some("EXP_SHARE".into());
    let before=[lead.exp,share.exp];
    let mut b=Battle::new(&d,vec![lead,share],"RATTATA",5,7);
    b.player.hp=0;b.sent_in[0]=true;
    b.fainted_enemies=vec![("RATTATA".into(),5,vec![0])];
    b.script=b.grant_faint_exp(&d);b.script.push(Step::ShowText("AFTER".into()));
    assert!(b.script.iter().all(|s| !matches!(s,Step::ExpBar {grant:Some(g),..} if g.party_slot==0)));
    b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
    let mut input=InputState::default();
    for _ in 0..2000 {
        if b.message.first().is_some_and(|s|s=="AFTER") {break;}
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.message[0],"AFTER");
    assert_eq!(b.party[0].exp,before[0]);assert_eq!(b.party[0].evs,[0;6]);
    let base=growth.exp_gain(d.species("RATTATA").unwrap().exp_yield,5);
    assert_eq!(b.party[1].exp,before[1]+base/2);
    assert_eq!(b.party[1].evs[3],1,"living EXP SHARE holder earns the faint's EV");
}

#[test]
fn multi_level_exp_commits_current_records_and_rechecks_moves_after_each_choice() {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    let mon=Mon::new(&d,"PIDGEY",4,&["TACKLE","GUST","SWIFT","SNORE"]);
    let initial=mon.clone();
    let mut b=Battle::new(&d,vec![mon],"BLISSEY",100,7);
    b.is_trainer=true;b.sent_in.fill(true);
    b.fainted_enemies=vec![("BLISSEY".into(),100,vec![0])];
    let mut steps=b.grant_faint_exp(&d);
    assert_eq!(b.party[0].exp,initial.exp);assert_eq!(b.party[0].level,4);
    assert_eq!(b.party[0].evs,initial.evs);assert_eq!(b.party[0].moves,initial.moves);
    assert!(b.exp_evolutions.is_empty(),"planning cannot bank future evolution");
    steps.push(Step::ShowText("AFTER".into()));
    b.script=steps;b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
    let mut choices=Vec::new();let mut input=InputState::default();
    for _ in 0..20000 {
        if b.message.first().is_some_and(|s|s=="AFTER") {break;}
        if let Some((_,name))=b.move_learn.clone() {
            let (level,slot)=match name.as_str() {
                "SAND_ATTACK"=>(5,Some(1)), // forget GUST before its level-9 row
                "GUST"=>(9,Some(0)),
                "QUICK_ATTACK"=>(13,None),
                "WHIRLWIND"=>(19,Some(2)),
                _=>panic!("unexpected lesson {name}"),
            };
            assert_eq!(b.party[0].level,level,"menu owns current level, not final award");
            assert_eq!(b.party[0].exp,growth.exp_for_level("PIDGEY",level));
            let mut expected=b.party[0].clone();growth.recalc_stats(&mut expected,&d);
            assert_eq!(level_box_stats(&b.party[0]),level_box_stats(&expected));
            assert_eq!(level_box_stats(&b.player),level_box_stats(&expected));
            if level<18 {assert!(b.exp_evolutions.is_empty());}
            let snapshot=b.party[0].clone();let frame=b.frame;
            for _ in 0..120 {b.update(&d,&c,&InputState::default());}
            assert_eq!(b.frame,frame);assert_eq!(b.party[0].exp,snapshot.exp);
            assert!(b.finish_move_learning(slot,&d));choices.push(name);
        }
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.message[0],"AFTER");
    assert_eq!(choices,["SAND_ATTACK","GUST","QUICK_ATTACK","WHIRLWIND"]);
    assert_eq!(b.party[0].moves.iter().map(|m|m.0.as_str()).collect::<Vec<_>>(),
        ["GUST","SAND_ATTACK","WHIRLWIND","SNORE"]);
    let gain=growth.exp_gain(d.species("BLISSEY").unwrap().exp_yield,100)*3/2;
    let mut expected=initial;
    firered_data::growth::gain_evs(&mut expected.evs,&d.species("BLISSEY").unwrap().ev_yield,false);
    growth.grant_exp(&mut expected,gain,&d);
    assert_eq!(b.party[0].exp,expected.exp);assert_eq!(b.party[0].level,expected.level);
    assert_eq!(b.party[0].friendship,expected.friendship);
    assert_eq!(level_box_stats(&b.party[0]),level_box_stats(&expected));
    assert_eq!(b.exp_evolutions,vec![(0,"PIDGEY".into(),"PIDGEOTTO".into())]);
}

#[test]
fn full_level_move_pauses_before_next_exp_or_victory_and_preserves_temporary_slots() {
    let d=dex();let c=TypeChart::load();let growth=firered_data::Growth::load();
    for temporary in 0..3 {
        let mut mon=Mon::new(&d,"CHARMANDER",18,&["SCRATCH","GROWL","EMBER","METAL_CLAW"]);
        mon.exp=growth.exp_for_level("CHARMANDER",19)-1;mon.pp_ups=[3,1,2,3];
        let mut b=Battle::new(&d,vec![mon],"RATTATA",5,7);
        b.sent_in.fill(true);b.fainted_enemies=vec![("RATTATA".into(),5,vec![0])];
        if temporary==1 {b.player.moves[0]=("TWISTER".into(),5);}
        if temporary==2 {b.player_transformed=true;}
        let old=b.player.moves[0].clone();
        b.script=b.grant_faint_exp(&d);
        b.script_pos=b.script.iter().position(|s|matches!(s,Step::LearnMoveAsk {..})).unwrap();
        assert!(matches!(b.script[b.script_pos-1],Step::LevelUpBox {..}));
        b.apply_step_text();assert_eq!(b.move_learn,Some((0,"SMOKESCREEN".into())));
        assert!(b.exp_learns.is_empty());let frame=b.frame;
        for _ in 0..120 {b.update(&d,&c,&InputState::default());}
        assert_eq!(b.frame,frame);assert!(b.outcome.is_none());
        assert!(b.finish_move_learning(Some(0),&d));assert!(b.move_learn.is_none());
        assert_eq!(b.party[0].moves[0],("SMOKESCREEN".into(),20));
        assert_eq!(b.party[0].pp_ups,[0,1,2,3]);
        if temporary==0 {assert_eq!(b.player.moves[0],("SMOKESCREEN".into(),20));}
        else {assert_eq!(b.player.moves[0],old);}
    }
}

#[test]
fn live_learning_releases_only_the_recipients_missing_choice_after_result_text() {
    let d = dex();
    for (recipient, transformed, forgotten, expected) in [
        (0, false, 1, None),
        (0, false, 2, Some("GROWL")),
        (0, true, 1, Some("GROWL")),
        (1, false, 1, Some("GROWL")),
    ] {
        let mon = Mon::new(&d, "CHARMANDER", 19, &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"]);
        let mut b = Battle::new(&d, vec![mon.clone(), mon], "RATTATA", 5, 7);
        b.move_learn = Some((recipient, "SMOKESCREEN".into()));
        b.player_transformed = transformed;
        b.player_choiced = Some("GROWL".into());
        if recipient == 1 {
            // A bench lesson cannot clear another battler's stale lock.
            b.player.moves[1] = ("TWISTER".into(), 5);
        }
        let calls = b.rng.calls();
        let position = b.script_pos;
        assert!(b.commit_live_move_learning(Some(forgotten), &d).is_some());
        assert_eq!(b.player_choiced.as_deref(), Some("GROWL"), "Summary commits before choice cleanup");
        assert!(b.move_learn.is_some(), "result paragraphs still suspend the script");
        b.update_learning_choice_lock();
        assert_eq!(b.player_choiced.as_deref(), expected);
        assert_eq!(b.script_pos, position);
        assert_eq!(b.rng.calls(), calls);
    }
}

#[test]
fn free_level_move_uses_the_party_and_live_battlers_own_empty_slots() {
    let d = dex();
    let mon = Mon::new(&d, "CHARMANDER", 7, &["SCRATCH", "GROWL", "TACKLE", "CUT"]);
    let mut b = Battle::new(&d, vec![mon], "RATTATA", 5, 7);
    b.party[0].moves[1] = ("NONE".into(), 0);
    b.player.moves[2] = ("NONE".into(), 0);
    b.player.moves[0] = ("EMBER".into(), 3); // temporary Mimic slot
    b.script = vec![Step::LearnMoveAsk { party_slot: 0, name: "EMBER".into() }];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.party[0].moves[1], ("EMBER".into(), 25));
    assert_eq!(b.player.moves[0], ("EMBER".into(), 3));
    assert_eq!(b.player.moves[2], ("EMBER".into(), 25));
    assert!(b.move_learn.is_none() && b.learn_page.is_some());
}

#[test]
fn free_level_move_is_available_in_the_live_battle_without_resetting_old_slots() {
    let d=dex();let growth=firered_data::Growth::load();
    for transformed in [false,true] {
        let mut mon=Mon::new(&d,"CHARMANDER",6,&["SCRATCH","GROWL"]);
        mon.exp=growth.exp_for_level("CHARMANDER",7)-1;
        mon.moves[0].1=0;mon.moves[1].1=0;mon.pp_ups=[3,1,0,0];
        let mut party=vec![mon];
        let mut b=Battle::new(&d,party.clone(),"RATTATA",5,7);
        // A temporary copied slot must survive a permanent free-slot learn.
        b.player.moves[1]=("TWISTER".into(),5);b.player_transformed=transformed;
        let old=b.player.moves.clone();
        b.sent_in.fill(true);b.fainted_enemies=vec![("RATTATA".into(),5,vec![0])];
        b.script=b.grant_faint_exp(&d);b.script_pos=0;
        assert_eq!(b.party[0].moves.len(),2,"planning cannot teach early");
        b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
        let mut input=InputState::default();
        for _ in 0..8000 {
            if matches!(b.phase,BattlePhase::Menu) {break;}
            input.begin_frame();input.press(GbButton::A);b.update(&d,&chart(),&input);input.release(GbButton::A);
        }
        assert!(matches!(b.phase,BattlePhase::Menu));
        assert!(b.outcome.is_none(),"battle has not ended");
        assert_eq!(b.party[0].moves[2],("EMBER".into(),25));
        assert_eq!(&b.player.moves[..2],old.as_slice());
        if transformed {assert_eq!(b.player.moves,old);} else {
            assert_eq!(b.player.moves[2],("EMBER".into(),25));
            assert_eq!(b.player.pp_ups,[3,1,0,0]);
        }
        assert!(b.exp_learns.is_empty(),"free slot needs no replacement prompt");
        let mut bag=firered_data::Bag::default();b.finish(&mut party,&mut bag);
        assert_eq!(party[0].moves.iter().map(|(n,_)|n.as_str()).collect::<Vec<_>>(),
            ["SCRATCH","GROWL","EMBER"]);
        assert_eq!(party[0].moves[0].1,0);assert_eq!(party[0].moves[2].1,25);
    }
}
