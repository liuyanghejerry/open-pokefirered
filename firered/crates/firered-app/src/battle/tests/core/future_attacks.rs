//! Future attacks regression tests.

use super::*;

/// M1045 (M1044 §4-0c): the delayed FUTURE_SIGHT hit must run the
/// `tryfaintmon` its own ROM script ends with
/// (`BattleScript_MonTookFutureAttack`, data/battle_scripts_1.s:3473-3474)
/// — the port used to just subtract the 100 points and carry on, which
/// left the struck battler **in play at 0 HP** (M1044's Sabrina fight read
/// `hp 0 / max 143` from her MR_MIME's FUTURE_SIGHT until the next
/// damaging hit, and the debug state fed the driver that 0).
#[test]
fn the_delayed_future_sight_faints_the_mon_it_drops() {
    let d = dex();
    let c = chart();
    // ── The foe's shot lands on the player's mon ──
    let party = vec![
        Mon::new(&d, "CHARIZARD", 30, &["GROWL"]),
        Mon::new(&d, "ODDISH", 20, &["ABSORB"]),
    ];
    let mut b = Battle::new(&d, party, "MR_MIME", 30, 5);
    b.enemy.moves = vec![("FUTURE_SIGHT".into(), 10)];
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.plan_turn(&d, &c, "GROWL");
    // M1048: the blast is the damage the foe's own `CalculateBaseDamage`
    // returned at use, not a constant — so the HP that guarantees the
    // landing takes the mon down is the *spread floor* of that stored
    // number (`adjustnormaldamage2` only ever cuts it: 85..100%).
    let stored = b.future_shot.clone().expect("the foe's shot is armed").damage;
    b.player.hp = firered_data::damage_spread(stored as u32, 15) as u16;
    assert!(b.player.hp > 0, "the mon is alive when the blast lands");
    b.plan_turn(&d, &c, "GROWL");
    assert!(b.future_shot.is_some(), "one turn still to count down");
    let steps = b.plan_turn(&d, &c, "GROWL");
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowTextPage(a, t) if a.contains("took the") && t == "FUTURE SIGHT attack!")),
        "the landing's own string is up"
    );
    assert_eq!(b.player.hp, 0, "the blast took the last of its HP");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted: false })),
        "…and the mon actually faints"
    );
    assert!(
        steps.iter().any(|s| matches!(s, Step::AutoSwitchBackup { .. })),
        "a healthy backup takes its place"
    );
    // ── The player's own shot lands on the foe: same tail, other side ──
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "GROWL"])];
    let mut b2 = Battle::new(&d, party, "SNORLAX", 40, 5);
    b2.player.max_hp = 1000;
    b2.player.hp = 1000;
    b2.enemy.hp = 3000;
    b2.enemy.max_hp = 3000;
    b2.enemy.moves = vec![("TACKLE".into(), 10)];
    b2.admit_test_enemy(Mon::new(&d, "PIDGEY", 20, &["GUST"]));
    b2.is_trainer = true;
    b2.trainer_name = "YOUNGSTER JOEY".into();
    b2.plan_turn(&d, &c, "FUTURE_SIGHT");
    let stored = b2.future_shot.clone().expect("the shot is armed").damage;
    b2.enemy.hp = firered_data::damage_spread(stored as u32, 15) as u16;
    b2.plan_turn(&d, &c, "GROWL");
    assert!(b2.future_shot.is_some(), "one turn still to count down");
    let steps = b2.plan_turn(&d, &c, "GROWL");
    assert!(b2.future_shot.is_none(), "the shot was consumed");
    assert_eq!(b2.enemy.species, "PIDGEY", "the queue's next mon took the field");
    assert!(
        steps.iter().any(|s| matches!(s, Step::Faint { enemy_fainted: true })),
        "the foe's faint beat is emitted"
    );
    assert!(
        steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("sent out PIDGEY"))),
        "the next mon steps in"
    );
}

/// CURSE (ghost: lay a 1/4-max night drain on the foe, cutting the
/// user's HP; non-ghost: Attack/Defense +1, Speed -1) and WISH (two
/// turns later the side heals half its max HP).
#[test]
fn curse_and_wish() {
    let d = dex();
    let c = chart();
    // Ghost user: GASTLY curses the enemy.
    let party = vec![Mon::new(&d, "GASTLY", 30, &["CURSE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let before = b.player.hp;
    let steps = b.plan_turn(&d, &c, "CURSE");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "It cut its HP and cursed the foe!")), "curse laid");
    assert_eq!(before as u32 - b.player.hp as u32, (b.player.max_hp / 2) as u32, "user halved");
    assert!(b.enemy_cursed, "enemy cursed");
    // The first turn's EOT drain already cost one 1/4; the second
    // turn (CURSE now fails) drains another.
    b.plan_turn(&d, &c, "CURSE");
    assert_eq!(b.enemy.hp, 500 - b.enemy.max_hp / 2, "two curse drains (1/4 per turn)");
    // Non-ghost user: Attack/Defense up, Speed down.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CURSE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 6);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.plan_turn(&d, &c, "CURSE");
    assert_eq!((b.player_stages.attack, b.player_stages.defense, b.player_stages.speed), (1, 1, -1), "stat trio");
    // WISH: set, ticks 2 turns, then heals half.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["WISH", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    b.plan_turn(&d, &c, "WISH");
    assert_eq!(b.player_wish, 1, "wish set (2 -> ticked)");
    b.player.hp = (b.player.max_hp / 4).max(1);
    let before = b.player.hp;
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player.hp as u32 - before as u32, (b.player.max_hp / 2) as u32, "wish heals half");
}

/// FUTURE_SIGHT (M1048): the blast is the damage `CalculateBaseDamage`
    /// returned the moment the move was used (`Cmd_trysetfutureattack`,
    /// battle_script_commands.c:8556-8560) — **not** a constant — stored under
    /// `futureSightCounter = 3`, ticked once per turn end and applied the turn
    /// it reaches 0 (`BattleScript_MonTookFutureAttack` /
    /// `adjustnormaldamage2`, data/battle_scripts_1.s:3461-3480, which only
    /// spreads it: 85..100%). The port used to store `(attacker, 2, 100)` and
    /// land on the *next* turn; this is the rewritten pin.
    #[test]
    fn future_sight_strikes_late() {
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "TACKLE"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(9);
        let before = b.enemy.hp;
        // Turn 1: the shot is set — counter 3, one tick already on this turn's
        // own end — with the damage of *this* moment stored.
        b.plan_turn(&d, &c, "FUTURE_SIGHT");
        let shot = b.future_shot.clone().expect("shot set");
        assert_eq!(shot.turns, 2, "3 at use, one off at the use turn's end");
        assert_eq!(shot.move_name, "FUTURE_SIGHT");
        assert_eq!(
            shot.damage, 22,
            "the stored `CalculateBaseDamage` of ALAKAZAM 30 into SNORLAX 40 \
             (base formula, no typecalc and no spread)"
        );
        // Turn 2: still counting, nothing lands.
        b.plan_turn(&d, &c, "GROWL");
        assert_eq!(b.future_shot.as_ref().expect("still pending").turns, 1);
        assert_eq!(b.enemy.hp, before, "the second turn end only ticks");
        // Turn 3: the counter reaches 0 and the stored blast lands.
        let steps2 = b.plan_turn(&d, &c, "GROWL");
        assert!(
            steps2
                .iter()
                .any(|s| matches!(s, Step::ShowTextPage(a, t) if a.contains("took the") && t == "FUTURE SIGHT attack!")),
            "the landing's own string is up"
        );
        let landed = before - b.enemy.hp;
        assert!(
            landed >= firered_data::damage_spread(22, 15) as u16 && landed <= 22,
            "the landing is the stored 22 through the 85..100% spread, got {landed}"
        );
        assert!(b.future_shot.is_none(), "consumed");
    }

/// M1048 (b): the landing turn, frame by frame — the HP moves on the
/// *third* turn end and nowhere earlier, the landing's own line is the
/// step that carries it, and the menu comes back after that line (nothing
/// hangs on an animation gate the landing never opens).
#[test]
fn the_future_sight_lands_on_its_third_turn_end() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "GROWL"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(9);
    settle_intro(&mut b, &d, &c);
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    plan(&mut b, &d, &c, "FUTURE_SIGHT");
    assert_eq!(b.future_shot.as_ref().expect("armed").turns, 2, "3 at use, ticked once");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the use turn ends");
    // Second turn end: the counter ticks, nothing lands.
    let before = b.enemy.hp;
    plan(&mut b, &d, &c, "GROWL");
    assert_eq!(b.future_shot.as_ref().expect("pending").turns, 1);
    assert_eq!(b.enemy.hp, before, "the second turn end only ticks");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the idle turn ends");
    // Third turn end: this is the one that moves the HP.
    plan(&mut b, &d, &c, "GROWL");
    assert!(b.future_shot.is_none(), "the counter reached zero");
    assert!(b.enemy.hp < before, "the blast took its HP on this plan");
    let landing_step = b
        .script
        .iter()
        .position(|s| matches!(s, Step::ShowTextPage(a, t) if a.contains("took the") && t == "FUTURE SIGHT attack!"))
        .expect("the landing line is in the plan");
    let mut a = InputState::new();
    let mut line_frame = None;
    let mut menu_frame = None;
    for f in 0..900u32 {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if line_frame.is_none() && b.message.iter().any(|m| m.contains("took the")) {
            line_frame = Some(f);
            assert!(
                b.script_pos >= landing_step,
                "the line goes up at its own step, not before (script_pos {} vs {landing_step})",
                b.script_pos
            );
        }
        if matches!(b.phase, BattlePhase::Menu) {
            menu_frame = Some(f);
            break;
        }
    }
    let line_frame = line_frame.expect("the landing line reached the box");
    let menu_frame = menu_frame.expect("the turn came back to the menu");
    assert!(line_frame < menu_frame, "the line is up before the menu returns");
}

/// M1072: the landing's own `playanimation BS_ATTACKER,
/// B_ANIM_FUTURE_SIGHT_HIT` beat (`data/battle_scripts_1.s:3472`) — the
/// **general** table's `General_FutureSightHit`
/// (`data/battle_anim_scripts.s:10804-10822`), stepped in right after the
/// "took the … attack!" page.  Its attacker is the shot's side
/// (`BS_ATTACKER`) and its target the side the blast struck — the port
/// spells the script's own opening `AnimTask_SetAnimTargetToBattlerTarget`
/// redirect as the step's two flags.  The step owns the strike chain while
/// the animation runs, so the menu only comes back after the label's own
/// script has run out, and no other animation belongs to this beat.
#[test]
fn the_future_sight_landing_plays_its_own_label_anim() {
    let d = dex();
    let c = chart();
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    fn landing_line(b: &Battle) -> Option<usize> {
        b.script
            .iter()
            .position(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("took the")))
    }
    // Seed 5 lands the blast on the third turn end (`future_sight_strikes_late`).
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "GROWL"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(9);
    settle_intro(&mut b, &d, &c);
    plan(&mut b, &d, &c, "FUTURE_SIGHT");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the use turn ends");
    plan(&mut b, &d, &c, "GROWL");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the idle turn ends");
    plan(&mut b, &d, &c, "GROWL");
    let line = landing_line(&b).expect("the landing's page is in the plan");
    let anim_step = line + 1;
    assert!(
        matches!(
            b.script[anim_step],
            Step::PlayLabelAnim {
                label: "General_FutureSightHit",
                attacker_is_player: true,
                target_is_player: false,
                ..
            }
        ),
        "the animation follows the landing's own page, on the shot's side, at the side struck"
    );
    // Frame by frame: the landing's beat runs **one** animation, and it is
    // the label's (its entry is up on the first frame — `script_label`
    // follows the script into the labels it `call`s, e.g. the psychic
    // background's).
    let mut a = InputState::new();
    let mut line_frame = None;
    let mut runs: Vec<(String, u32, u32)> = Vec::new();
    let mut menu_frame = None;
    for f in 0..3000u32 {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if line_frame.is_none() && b.script_pos >= line {
            line_frame = Some(f);
        }
        if b.script_pos >= line {
            if let Some(anim) = b.move_anim.as_ref() {
                match runs.last_mut() {
                    // A frame that does not join the last run starts one.
                    Some(last) if last.2 + 1 != f => {
                        runs.push((anim.script_label().to_string(), 1, f));
                    }
                    Some(last) => {
                        last.1 += 1;
                        last.2 = f;
                    }
                    None => runs.push((anim.script_label().to_string(), 1, f)),
                }
            }
        }
        if matches!(b.phase, BattlePhase::Menu) {
            menu_frame = Some(f);
            break;
        }
    }
    let line_frame = line_frame.expect("the landing's page reached the box");
    let menu_frame = menu_frame.expect("the turn came back to the menu");
    assert_eq!(runs.len(), 1, "exactly one animation runs in the landing's beat: {runs:?}");
    let (label, anim_frames, last_anim_frame) = &runs[0];
    assert_eq!(label, "General_FutureSightHit", "and it is the landing's own label");
    assert_eq!(*anim_frames, 158, "the label's own 158 frames (including fadetobg/restorebg 17f legs)");
    assert!(
        menu_frame - line_frame >= *anim_frames,
        "the beat is at least as long as its animation ({menu_frame} - {line_frame} vs {anim_frames})"
    );
    assert!(
        *last_anim_frame < menu_frame,
        "the menu only returns after the animation ends"
    );
}

/// M1073: DOOM_DESIRE's landing chooses the *other* twin of the
/// `playanimation` pair.  `BattleScript_MonTookFutureAttack` branches on
/// `cMULTISTRING_CHOOSER` (`data/battle_scripts_1.s:3471`), which
/// `Cmd_trysetfutureattack` (:8562-8565) and the landing walk
/// (`HandleWishPerishSongOnTurnEnd`, src/battle_util.c:1085-1088) set to
/// `B_MSG_FUTURE_SIGHT` only for a stored FUTURE_SIGHT — anything else
/// (DOOM_DESIRE is the only other `EFFECT_FUTURE_SIGHT` row) gets
/// `:3475`'s `B_ANIM_DOOM_DESIRE_HIT` → `General_DoomDesireHit`.  The
/// beat is otherwise exactly FUTURE_SIGHT's: the page, then the label's
/// own animation (224 frames) with the shot's side as the attacker and
/// the struck side as the target.
#[test]
fn the_doom_desire_landing_plays_its_label_anim() {
    let d = dex();
    let c = chart();
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    fn landing_line(b: &Battle) -> Option<usize> {
        b.script
            .iter()
            .position(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("took the")))
    }
    // Seed 1 lands the blast on the third turn end (seed 4 misses).
    let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["DOOM_DESIRE", "GROWL"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 1);
    b.enemy.hp = 3000;
    b.enemy.max_hp = 3000;
    b.enemy_status = StatusCondition::Sleep(9);
    settle_intro(&mut b, &d, &c);
    plan(&mut b, &d, &c, "DOOM_DESIRE");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the use turn ends");
    plan(&mut b, &d, &c, "GROWL");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the idle turn ends");
    plan(&mut b, &d, &c, "GROWL");
    let line = landing_line(&b).expect("the landing's page is in the plan");
    let anim_step = line + 1;
    assert!(
        matches!(
            b.script[anim_step],
            Step::PlayLabelAnim {
                label: "General_DoomDesireHit",
                attacker_is_player: true,
                target_is_player: false,
                ..
            }
        ),
        "the DOOM_DESIRE branch's own label follows the landing page"
    );
    // Frame by frame: one animation, the label's own, 224 frames, and the
    // shake lands on the foe's leg (`target_is_player == false`).
    let mut a = InputState::new();
    let mut line_frame = None;
    let mut runs: Vec<(String, u32, u32)> = Vec::new();
    let mut shakes = 0;
    let mut menu_frame = None;
    for f in 0..3000u32 {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if line_frame.is_none() && b.script_pos >= line {
            line_frame = Some(f);
        }
        if b.script_pos >= line {
            if let Some(anim) = b.move_anim.as_ref() {
                match runs.last_mut() {
                    Some(last) if last.2 + 1 != f => {
                        runs.push((anim.script_label().to_string(), 1, f));
                    }
                    Some(last) => {
                        last.1 += 1;
                        last.2 = f;
                    }
                    None => runs.push((anim.script_label().to_string(), 1, f)),
                }
                if anim.live_mon_shake().0 != 0 {
                    shakes += 1;
                }
            }
        }
        if matches!(b.phase, BattlePhase::Menu) {
            menu_frame = Some(f);
            break;
        }
    }
    let line_frame = line_frame.expect("the landing's page reached the box");
    let menu_frame = menu_frame.expect("the turn came back to the menu");
    assert_eq!(runs.len(), 1, "exactly one animation runs in the landing's beat: {runs:?}");
    let (label, anim_frames, last_anim_frame) = &runs[0];
    assert_eq!(label, "General_DoomDesireHit", "and it is the landing's own label");
    assert_eq!(*anim_frames, 224, "the label's own 224 frames");
    assert_eq!(shakes, 37, "the script's ShakeMonInPlace rocks the struck foe");
    assert!(
        menu_frame - line_frame >= *anim_frames,
        "the beat is at least as long as its animation ({menu_frame} - {line_frame} vs {anim_frames})"
    );
    assert!(
        *last_anim_frame < menu_frame,
        "the menu only returns after the animation ends"
    );
}

/// The mirror image of the test above: the *foe's* DOOM_DESIRE lands on
/// the player.  Its `BS_ATTACKER` is the foe and the struck side the
/// player, so the step's two flags flip — and the animation target the
/// script's opening redirect would have written is the player's mon.
#[test]
fn the_foes_doom_desire_landing_carries_the_mirrored_cast() {
    let d = dex();
    let c = chart();
    fn plan(b: &mut Battle, d: &Pokedex, c: &TypeChart, mv: &str) {
        b.script = b.plan_turn(d, c, mv);
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
    }
    let party = vec![Mon::new(&d, "SNORLAX", 40, &["GROWL"])];
    let mut b = Battle::new(&d, party, "ALAKAZAM", 30, 1);
    b.player.hp = 3000;
    b.player.max_hp = 3000;
    b.enemy.moves = vec![("DOOM_DESIRE".into(), 5)];
    settle_intro(&mut b, &d, &c);
    plan(&mut b, &d, &c, "GROWL");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the use turn ends");
    plan(&mut b, &d, &c, "GROWL");
    assert!(frames_to_menu(&mut b, &d, &c, 3000).is_some(), "the idle turn ends");
    plan(&mut b, &d, &c, "GROWL");
    let line = b
        .script
        .iter()
        .position(|s| matches!(s, Step::ShowTextPage(a, _) if a.contains("took the")))
        .expect("the landing's page is in the plan");
    assert!(
        matches!(
            b.script[line + 1],
            Step::PlayLabelAnim {
                label: "General_DoomDesireHit",
                attacker_is_player: false,
                target_is_player: true,
                ..
            }
        ),
        "the foe's shot animates from its own side at the player"
    );
    let mut a = InputState::new();
    let mut runs: Vec<(String, u32, u32)> = Vec::new();
    let mut player_shakes = 0;
    for f in 0..3000u32 {
        a.begin_frame();
        a.press(GbButton::A);
        b.update(&d, &c, &a);
        a.release(GbButton::A);
        if b.script_pos >= line {
            if let Some(anim) = b.move_anim.as_ref() {
                match runs.last_mut() {
                    Some(last) if last.2 + 1 != f => {
                        runs.push((anim.script_label().to_string(), 1, f));
                    }
                    Some(last) => {
                        last.1 += 1;
                        last.2 = f;
                    }
                    None => runs.push((anim.script_label().to_string(), 1, f)),
                }
                let (_, _, px, _) = anim.live_mon_shake();
                if px != 0 {
                    player_shakes += 1;
                }
            }
        }
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
    }
    assert_eq!(runs.len(), 1, "one animation: {runs:?}");
    assert_eq!(runs[0].0, "General_DoomDesireHit");
    assert_eq!(runs[0].1, 224, "the same script, the same length");
    assert_eq!(player_shakes, 37, "the mirrored cast shakes the player's mon");
}

/// M1048 (a): the stored blast is a *damage calculation*, not the old
/// constant 100 — a stronger attacker or a softer target stores more.
#[test]
fn the_future_sight_blast_is_the_use_time_damage() {
    let d = dex();
    let c = chart();
    fn stored(d: &Pokedex, c: &TypeChart, level: u8, foe: &str, foe_level: u8) -> u16 {
        let party = vec![Mon::new(d, "ALAKAZAM", level, &["FUTURE_SIGHT"])];
        let mut b = Battle::new(d, party, foe, foe_level, 5);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(9);
        b.plan_turn(d, c, "FUTURE_SIGHT");
        b.future_shot.clone().expect("armed").damage
    }
    let base = stored(&d, &c, 30, "SNORLAX", 40);
    assert_ne!(base, 100, "the old port's constant is gone");
    assert!(
        stored(&d, &c, 50, "SNORLAX", 40) > base,
        "the attacker's own level/Sp.Atk feeds the stored number"
    );
    assert!(
        stored(&d, &c, 30, "ODDISH", 20) > base,
        "so does the target's Sp.Def"
    );
}

/// M1048: the stored number is `CalculateBaseDamage`'s own half
    /// (`calc_base_damage_ctx`) plus Helping Hand — no STAB, no type
    /// multiplier, no spread: `BattleScript_MonTookFutureAttack` runs no
    /// `typecalc`, and the spread is `adjustnormaldamage2`'s, at the landing.
    #[test]
    fn the_future_attack_damage_stops_before_typecalc() {
        let d = dex();
        let c = chart();
        let atk = Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT"]);
        let def = Mon::new(&d, "SNORLAX", 40, &["TACKLE"]);
        let mv = d.move_("FUTURE_SIGHT").expect("move").clone();
        let st = StatStages::default();
        let call = |helping_hand: bool, screen_half: bool| {
            future_attack_damage(
                firered_data::battle::DamageModifiers::default(),
                &atk,
                &st,
                StatusCondition::None,
                &def,
                &st,
                StatusCondition::None,
                &mv,
                helping_hand,
                screen_half,
                0,
            )
        };
        let (base, eff) =
            firered_data::battle::calc_base_damage_ctx(&d, &c, &atk, &st, StatusCondition::None, &def, &st, &mv);
        assert_eq!(call(false, false) as u32, base, "the base half, verbatim");
        assert_eq!(eff, 10, "NORMAL takes PSYCHIC plainly");
        let (whole, _) =
            calc_damage_ctx(&d, &c, &atk, &st, StatusCondition::None, &def, &st, &mv);
        assert!(
            whole > call(false, false),
            "the ordinary strike core is bigger — STAB ×1.5 is `typecalc`'s, \
             and the landing never runs it ({whole} vs {})",
            call(false, false)
        );
        assert_eq!(
            call(true, false),
            call(false, false) * 15 / 10,
            "Helping Hand ×1.5 (battle_script_commands.c:8562-8563)"
        );
        assert_eq!(
            call(false, true),
            (call(false, false).saturating_sub(2) / 2) + 2,
            "Reflect / Light Screen sit inside CalculateBaseDamage before +2 (pokemon.c:2595-2679)"
        );
    }

/// M1048 (c): a second FUTURE_SIGHT while one is pending takes
    /// `Cmd_trysetfutureattack`'s failure jump
    /// (battle_script_commands.c:8546-8549): the attack string and "But it
    /// failed!" — the jump sits *before* `attackanimation`
    /// (`BattleScript_EffectFutureSight`, data/battle_scripts_1.s:1877-1886),
    /// so no strike step opens an animation gate — and the pending blast keeps
    /// its own damage while the counter still ticks.
    #[test]
    fn a_second_future_sight_while_one_is_pending_fails() {
        let d = dex();
        let c = chart();
        let party = vec![Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "GROWL"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(9);
        b.plan_turn(&d, &c, "FUTURE_SIGHT");
        let first = b.future_shot.clone().expect("armed");
        let before = b.enemy.hp;
        let steps = b.plan_turn(&d, &c, "FUTURE_SIGHT");
        assert!(
            steps
                .iter()
                .any(|s| matches!(s, Step::ShowTextPage(a, t) if a == "ALAKAZAM used" && t == "FUTURE SIGHT!")),
            "the attack string is up"
        );
        assert!(
            steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")),
            "…and the failure line"
        );
        assert!(
            !steps
                .iter()
                .any(|s| matches!(s, Step::Attack { move_name, .. } if move_name == "FUTURE_SIGHT")),
            "no `Step::Attack`: the ROM's jump skips `attackanimation`, and that \
             step is the animation gate"
        );
        let again = b.future_shot.clone().expect("still pending");
        assert_eq!(again.damage, first.damage, "the pending blast is not overwritten");
        assert_eq!(again.turns, first.turns - 1, "…and its counter still ticks");
        assert_eq!(b.enemy.hp, before, "the failed use deals nothing");
        // The beat ends in bounded frames (no gate nobody can release)…
        b.script = steps;
        b.script_pos = 0;
        b.phase = BattlePhase::Resolving { t: 0 };
        b.apply_step_text();
        let frames = frames_to_menu(&mut b, &d, &c, 1200);
        assert!(
            frames.is_some(),
            "the turn came back to the menu (phase {:?}, beat {:?})",
            b.debug_phase(),
            b.debug_beat()
        );
        // …and the blast the first use stored still lands on this turn's end
        // (the failed use ticked its counter without replacing it).
        let hp0 = b.enemy.hp;
        let steps = b.plan_turn(&d, &c, "GROWL");
        assert!(b.future_shot.is_none(), "the pending shot was spent");
        assert!(
            steps
                .iter()
                .any(|s| matches!(s, Step::ShowTextPage(a, t) if a.contains("took the") && t == "FUTURE SIGHT attack!")),
            "the landing line"
        );
        let landed = hp0 - b.enemy.hp;
        assert!(
            landed >= firered_data::damage_spread(first.damage as u32, 15) as u16
                && landed <= first.damage,
            "it lands with the first use's stored damage, got {landed}"
        );
    }

    #[test]
    fn residual_ko_replaces_before_future_sight_and_perish_song_follows_future_sight() {
        let d = dex();
        let c = chart();
        let mut lead = Mon::new(&d, "ALAKAZAM", 30, &["FUTURE_SIGHT", "PERISH_SONG", "SUBSTITUTE", "GROWL"]);
        lead.hp = 500;
        lead.max_hp = 500;
        let party = vec![lead, Mon::new(&d, "SNORLAX", 30, &["GROWL"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 25, 42);
        let mut foe2 = Mon::new(&d, "RATTATA", 25, &["GROWL"]);
        foe2.hp = 400;
        foe2.max_hp = 400;
        b.enemy_queue.push(foe2);
        b.enemy_queue_slots.push(1);
        b.player_stages.accuracy = 6;
        b.is_trainer = true;
        b.enemy.hp = 400;
        b.enemy.max_hp = 400;
        b.enemy_status = StatusCondition::Sleep(9);
        b.plan_turn(&d, &c, "FUTURE_SIGHT");
        b.plan_turn(&d, &c, "PERISH_SONG");
        assert_eq!(b.enemy_perish, 3);
        // On the landing turn, poison faints PIDGEY at cursor 48 (before Future Sight at 49).
        b.enemy.hp = 1;
        b.enemy_status = StatusCondition::Poison;
        b.player_perish = 1;
        let steps = b.plan_turn(&d, &c, "SUBSTITUTE");
        let sendout_idx = steps
            .iter()
            .position(|s| match s {
                Step::ShowText(t) => t.contains("RATTATA") && !t.contains("FUTURE SIGHT"),
                Step::ShowTextPage(a, t) => (a.contains("sent") || t.contains("RATTATA")) && !t.contains("FUTURE SIGHT"),
                Step::ReplaceSingleFainted { player: false, .. } | Step::SingleFaintReplacements { cursor: 48 } => true,
                _ => false,
            })
            .expect("poison KO replaces PIDGEY before Future Sight fires");
        let future_idx = steps
            .iter()
            .position(|s| matches!(s, Step::ShowTextPage(ref a, ref t) if a.contains("RATTATA") && t == "FUTURE SIGHT attack!"))
            .expect("Future Sight strikes the newly sent-in RATTATA");
        let perish_idx = steps
            .iter()
            .position(|s| {
                matches!(s, Step::ShowText(ref t) if t.contains("PERISH count"))
                    || matches!(s, Step::ArmSinglePerish { .. })
            })
            .expect("Perish Song runs at cursor 50 after Future Sight");
        assert!(sendout_idx < future_idx, "replacement precedes Future Sight ({sendout_idx} vs {future_idx})");
        assert!(future_idx < perish_idx, "Future Sight precedes Perish Song ({future_idx} vs {perish_idx})");
        assert!(b.enemy.hp < 400, "replacement RATTATA took stored Future Sight damage");
    }
