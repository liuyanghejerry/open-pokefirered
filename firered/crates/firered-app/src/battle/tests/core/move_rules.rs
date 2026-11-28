//! Move rules regression tests.

use super::*;

/// M858: the battle prints the ROM's own move names (`gMoveNames`), not
/// the engine's identifiers — the font has no `_` glyph, so `TAIL_WHIP`
/// used to come out `TAILWHIP` in both the "used X!" box and the FIGHT
/// list.  The list is rendered twice and the two spellings must land on
/// the same pixels.
#[test]
fn the_battle_writes_the_roms_move_names() {
    // The FIGHT list's own band: the four rows' windows span y 113..158,
    // the names sit at (17, 122) and (89, 122) with FONT_SMALL.
    fn list_frame(name: &str) -> FrameBuffer {
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        draw_move_list(&mut fb, &[(name.to_string(), 30)], &[(30, "TYPE_NORMAL".into())], 0);
        fb
    }
    fn list_diff(a: &FrameBuffer, b: &FrameBuffer) -> usize {
        let mut n = 0;
        for y in 120..138usize {
            for x in 16..80usize {
                let o = (y * SCREEN_W as usize + x) * 4;
                if a.data[o..o + 4] != b.data[o..o + 4] {
                    n += 1;
                }
            }
        }
        n
    }
    assert_eq!(
        list_diff(&list_frame("TAIL_WHIP"), &list_frame("TAIL WHIP")),
        0,
        "the FIGHT list prints TAIL WHIP"
    );
    assert!(
        list_diff(&list_frame("TAIL_WHIP"), &list_frame("TAILXWHIP")) > 0,
        "different names still differ"
    );

    // …and the "used X!" box goes through the same name: run a turn with
    // the two-word move and read the pages it printed.
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 12, &["TAIL_WHIP"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 7);
    b.script = b.plan_turn(&d, &c, "TAIL_WHIP");
    b.script_pos = 0;
    let mut pages: Vec<String> = Vec::new();
    for _ in 0..12 {
        if b.script_pos >= b.script.len() {
            break;
        }
        b.apply_step_text();
        pages.push(b.message.join(" "));
        b.script_pos += 1;
    }
    assert!(
        pages.iter().any(|p| p.contains("used TAIL WHIP!")),
        "{pages:?}"
    );
}

/// Family audit fixes: ALWAYS_HIT (SWIFT) never misses; HEAL BELL
/// cures the party's statuses; special-down hits stage down.
#[test]
fn audit_family_fixes() {
    let d = dex();
    let c = chart();
    // SWIFT: no miss across seeds.
    let mut misses = 0usize;
    for seed in 0..30u32 {
        let party = vec![Mon::new(&d, "NIDOKING", 30, &["SWIFT"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 25, seed);
        b.enemy.hp = 900;
        b.enemy.max_hp = 900;
        let steps = b.plan_turn(&d, &c, "SWIFT");
        if steps.iter().any(|s| matches!(s, Step::Attack { move_name, missed, .. } if move_name == "SWIFT" && *missed)) {
            misses += 1;
        }
    }
    assert_eq!(misses, 0, "always-hit never misses");
    // HEAL BELL: cures a poisoned party.
    let party = vec![Mon::new(&d, "PIDGEOT", 30, &["HEAL_BELL"])];
    let mut b = Battle::new(&d, party, "RATTATA", 22, 6);
    b.player_status = StatusCondition::Poison;
    b.plan_turn(&d, &c, "HEAL_BELL");
    assert_eq!(b.player_status, StatusCondition::None, "poison cured");
    // SPECIAL_DEFENSE_DOWN_HIT: CRUNCH class stages the foe's sp.def.
    let party = vec![Mon::new(&d, "HOUNDOOM", 30, &["CRUNCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 25, 4);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    let steps = b.plan_turn(&d, &c, "CRUNCH");
    assert!(
        steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text.contains("SP.DEF fell"))),
        "sp.def staged down"
    );
}

/// Move-effect damage specials: FACADE ×2 while statused (poison),
/// SMELLINGSALT ×2 vs paralysis + cures it, DOUBLE_EDGE 1/3 recoil,
/// FALSE_SWIPE leaves ≥1 HP.
#[test]
fn move_effect_multipliers() {
    let d = dex();
    let c = chart();
    let run = |mv: &str, p_status: StatusCondition, e_status: StatusCondition| -> (Battle, u16) {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &[mv])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.player_status = p_status;
        b.enemy_status = e_status;
        b.player.ability = None; // IMMUNITY would cure the poisoned Snorlax before its action.
        let steps = b.plan_turn(&d, &c, mv);
        let dmg = steps.iter().find_map(|st| match st {
            Step::Attack { move_name, damage, .. } if move_name == mv => Some(*damage),
            _ => None,
        }).unwrap_or(0);
        (b, dmg)
    };
    // FACADE: poison doubles (no stat penalty, unlike burn).
    let clean = run("FACADE", StatusCondition::None, StatusCondition::Sleep(3)).1;
    let poisoned = run("FACADE", StatusCondition::Poison, StatusCondition::Sleep(3)).1;
    assert_eq!((clean, poisoned), (97, 195), "double before STAB and the damage roll");
    // SMELLINGSALT: ×2 vs paralysis and cures it.
    let (b_para, dmg_para) = run("SMELLING_SALT", StatusCondition::None, StatusCondition::Paralysis);
    let (_, dmg_clean) = run("SMELLING_SALT", StatusCondition::None, StatusCondition::Sleep(3));
    assert_eq!(dmg_para, dmg_clean * 2, "smelling salt ×2 vs paralysis");
    assert!(matches!(b_para.enemy_status, StatusCondition::None), "paralysis cured");
    // DOUBLE_EDGE: 1/3 recoil back on the attacker.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["DOUBLE_EDGE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let before = b.player.hp;
    let steps = b.plan_turn(&d, &c, "DOUBLE_EDGE");
    let dmg = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "DOUBLE_EDGE" => Some(*damage as u32),
        _ => None,
    }).unwrap_or(0);
    let lost = before as u32 - b.player.hp as u32;
    assert_eq!(lost, (dmg / 3).max(1), "double edge recoil 1/3 (dmg {dmg}, lost {lost})");
    // FALSE_SWIPE: a tiny target is left at 1 HP.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["FALSE_SWIPE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 7);
    b.enemy.hp = 10;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "FALSE_SWIPE");
    assert_eq!(b.enemy.hp, 1, "false swipe leaves the target at 1 hp");
}

/// Self-lowering hits (decomp MOVE_EFFECT_CERTAIN + AFFECTS_USER):
/// OVERHEAT/PSYCHO_BOOST drop the user's Sp. Atk 2 stages after the
/// hit; SUPERPOWER drops Attack and Defense 1 stage each.
#[test]
fn self_down_hits() {
    let d = dex();
    let c = chart();
    // OVERHEAT: spAtk -2, with the harsh-fell message.
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["OVERHEAT"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "OVERHEAT");
    assert!(steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text == "Sp. Atk harshly fell!")),
            "overheat message");
    assert_eq!(b.player_stages.sp_atk, -2, "sp atk dropped 2 stages");
    // SUPERPOWER: attack and defense -1 each.
    let party = vec![Mon::new(&d, "CHARMELEON", 30, &["SUPERPOWER"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 6);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "SUPERPOWER");
    assert!(steps.iter().any(|s| matches!(s, Step::StatChange { text, .. } if text == "Its Attack and Defense fell!")),
            "superpower message");
    assert_eq!(b.player_stages.attack, -1, "attack dropped 1");
    assert_eq!(b.player_stages.defense, -1, "defense dropped 1");
}

/// SPLASH (nothing), PAIN_SPLIT (average HP), BELLY_DRUM (halve + max
/// Attack), jump-kick crash on a miss.
#[test]
fn move_effect_specials_four() {
    let d = dex();
    let c = chart();
    // SPLASH: nothing happens.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "SPLASH");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But nothing happened!")), "splash");
    assert_eq!(b.player.hp, b.player.max_hp, "no damage taken");
    // PAIN_SPLIT: both sides meet in the middle (clamped to max_hp).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PAIN_SPLIT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.player.max_hp = 400;
    b.player.hp = 100;
    b.enemy.hp = 300;
    b.enemy.max_hp = 400;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "PAIN_SPLIT");
    assert_eq!(b.player.hp, 200, "player averaged");
    assert_eq!(b.enemy.hp, 200, "enemy averaged");
    // BELLY_DRUM: hp halved, attack to max; low HP fails cleanly.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["BELLY_DRUM"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let before = b.player.max_hp;
    b.plan_turn(&d, &c, "BELLY_DRUM");
    assert_eq!(b.player.hp, before / 2, "hp halved");
    assert_eq!(b.player_stages.attack, 6, "attack maximised");
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.player.hp = 10;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "BELLY_DRUM");
    assert_eq!(b.player.hp, 10, "low hp unchanged");
    assert_eq!(b.player_stages.attack, 0, "no boost at low hp");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")), "failed message");
    // A lethal would-be hit is capped at half of the target's maximum HP.
    let mut saw_miss = false;
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["JUMP_KICK"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 19;
        b.enemy.max_hp = 19;
        b.player.attack = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        let before = b.player.hp;
        let steps = b.plan_turn(&d, &c, "JUMP_KICK");
        if b.player.hp < before {
            assert_eq!(before - b.player.hp, 9, "target HP cap");
            assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.ends_with("crashed!"))), "crash message");
            saw_miss = true;
            break;
        }
    }
    assert!(saw_miss, "a jump kick misses within 60 seeds");
}

/// SNORE (sleep-only: bypasses sleep immobility, 30% flinch rider) and
/// the MIST / SAFEGUARD side shields (5 turns, timers tick each turn).
#[test]
fn snore_and_side_shields() {
    let d = dex();
    let c = chart();
    // SNORE while asleep: lands despite the sleep immobility.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SNORE"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player_status = StatusCondition::Sleep(2);
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "SNORE");
    assert!(steps.iter().any(|s| matches!(s, Step::Attack { move_name, damage, .. } if move_name == "SNORE" && *damage > 0)),
            "snore lands while asleep");
    // SNORE awake: fails outright.
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    let steps = b.plan_turn(&d, &c, "SNORE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")), "snore fails awake");
    // MIST: set (5, ticked to 4 in the same turn).
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["MIST"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "MIST");
    assert_eq!(b.player_mist, 4, "mist set (5) then ticked to 4 this turn");
    // An enemy GROWL against the shielded side is blocked.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.player_mist = 4;
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("GROWL".into(), 30)];
    b.player.speed = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The mist protected it!")), "drop blocked");
    assert_eq!(b.player_stages.attack, 0, "no drop under mist");
    // SAFEGUARD on the enemy side blocks THUNDER_WAVE.
    let party = vec![Mon::new(&d, "PIKACHU", 30, &["THUNDER_WAVE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_safeguard = 5;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    // The board is about SAFEGUARD's own gate, so keep the contact-ability
    // path out of it: PIKACHU's STATIC would paralyse the TACKLING foe,
    // and a *ability*-inflicted status runs past SAFEGUARD in the ROM
    // (`Cmd_moveeffect` only consults `SIDE_STATUS_SAFEGUARD` when
    // HITMARKER_STATUS_ABILITY_EFFECT is clear, battle_script_commands.c:
    // 2135-2137; the contact arms set that marker, battle_util.c:2043).
    b.player.ability = None;
    b.plan_turn(&d, &c, "THUNDER_WAVE");
    assert!(matches!(b.enemy_status, StatusCondition::None), "tw blocked by safeguard");
    // Timers tick once per turn for both sides.
    assert_eq!(b.enemy_safeguard, 4, "safeguard ticked");
    assert_eq!(b.player_mist, 0, "enemy-side mist untouched");
}

/// STOCKPILE/SPIT_UP/SWALLOW: bank up to 3 charges; SPIT_UP deals
/// base × charges, SWALLOW heals max/(1 << (3-charges)) — both consume
/// the stock and fail at zero (Swallow also at full HP).
#[test]
fn stockpile_family() {
    let d = dex();
    let c = chart();
    let new_battle = |seed: u32| -> Battle {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["STOCKPILE", "SPIT_UP", "SWALLOW"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.player.speed = 200;
        b
    };
    // Fail paths: no stock.
    let mut b = new_battle(5);
    let steps = b.plan_turn(&d, &c, "SPIT_UP");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t.contains("failed to spit up"))), "no stock -> spit up fails");
    assert_eq!(b.player_stockpile, 0, "stock untouched");
    let steps = b.plan_turn(&d, &c, "SWALLOW");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "swallow fails with no stock");
    // Stock 2 then SpitUp: damage doubles, stock consumed.
    let mut b = new_battle(7);
    b.plan_turn(&d, &c, "STOCKPILE");
    b.plan_turn(&d, &c, "STOCKPILE");
    assert_eq!(b.player_stockpile, 2, "two charges");
    let steps = b.plan_turn(&d, &c, "SPIT_UP");
    let dmg2 = steps.iter().find_map(|st| match st {
        Step::Attack { move_name, damage, .. } if move_name == "SPIT_UP" => Some(*damage),
        _ => None,
    }).unwrap_or(0);
    assert!(dmg2 > 0, "spit up lands");
    assert_eq!(b.player_stockpile, 0, "consumed");
    // A third stockpile caps at 3.
    let mut b = new_battle(9);
    b.plan_turn(&d, &c, "STOCKPILE");
    b.plan_turn(&d, &c, "STOCKPILE");
    b.plan_turn(&d, &c, "STOCKPILE");
    let steps = b.plan_turn(&d, &c, "STOCKPILE");
    assert_eq!(b.player_stockpile, 3, "cap at 3");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "But it failed!")), "cap message");
    // SWALLOW: 1 charge heals a quarter (100 -> 140 with max 160).
    let mut b = new_battle(11);
    b.plan_turn(&d, &c, "STOCKPILE");
    b.player.hp = (b.player.max_hp / 2).max(1);
    let before = b.player.hp;
    b.plan_turn(&d, &c, "SWALLOW");
    let healed = b.player.hp as u32 - before as u32;
    assert_eq!(healed, (b.player.max_hp / 4) as u32, "one charge heals a quarter");
    assert_eq!(b.player_stockpile, 0, "consumed");
}

/// BULK_UP family (two-stat self boosts), HAZE (reset both sides) and
/// PSYCH_UP (copy the foe's stages; fails when already equal).
#[test]
fn multi_boost_family() {
    let d = dex();
    let c = chart();
    let run = |mv: &str| -> Battle {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &[mv])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(3);
        b.plan_turn(&d, &c, mv);
        b
    };
    // BULK_UP: attack + defense.
    let b = run("BULK_UP");
    assert_eq!((b.player_stages.attack, b.player_stages.defense), (1, 1), "bulk up");
    // CALM_MIND: sp atk / sp def.
    let b = run("CALM_MIND");
    assert_eq!((b.player_stages.sp_atk, b.player_stages.sp_def), (1, 1), "calm mind");
    // DRAGON_DANCE: attack / speed.
    let b = run("DRAGON_DANCE");
    assert_eq!((b.player_stages.attack, b.player_stages.speed), (1, 1), "dragon dance");
    // HAZE erases both sides.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["HAZE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player_stages.attack = 3;
    b.enemy_stages.sp_def = -2;
    let steps = b.plan_turn(&d, &c, "HAZE");
    assert_eq!(b.player_stages.attack, 0, "haze clears player side");
    assert_eq!(b.enemy_stages.sp_def, 0, "haze clears enemy side");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "All stat changes were eliminated!")), "haze text");
    // Cmd_copyfoestats copies every stage and ignores its jump pointer.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["PSYCH_UP"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.enemy_stages.attack = 4;
    let steps = b.plan_turn(&d, &c, "PSYCH_UP");
    assert_eq!(b.player_stages.attack, 4, "copied");
    let message = format!("SNORLAX copied\n{}'s stat changes!", b.foe_name());
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == &message)));
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 5);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.enemy_status = StatusCondition::Sleep(3);
    let steps2 = b2.plan_turn(&d, &c, "PSYCH_UP");
    assert!(steps2.iter().any(|st| matches!(st, Step::Attack { move_name, .. } if move_name == "PSYCH_UP")));
    assert!(steps2.iter().any(|st| matches!(st, Step::ShowText(t) if t == &message)));
}

/// ROAR/WHIRLWIND: a wild battle ends in a flee; a trainer battle
/// forces the foe's next mon out.
#[test]
fn roar_scares_out() {
    let d = dex();
    let c = chart();
    // Wild: BattleScript_SuccessForceOut writes outcome5.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "ROAR");
    assert!(steps.iter().any(|st| matches!(st, Step::End(BattleOutcome::PlayerTeleported))), "wild roar uses native outcome5");
    // Trainer: the foe's next mon replaces the current one.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["ROAR"])];
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 22, 7);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.is_trainer = true;
    b.trainer_name = "Youngster".into();
    let next = Mon::new(&d, "RATTATA", 10, &["TACKLE"]);
    b.admit_test_enemy(next);
    let steps = b.plan_turn(&d, &c, "ROAR");
    assert!(steps.iter().any(|st| matches!(st, Step::NativeText {string_id:340,text,..} if text == "Foe RATTATA was\ndragged out!")), "switch message");
    assert_eq!(b.enemy.species, "RATTATA", "next mon out");
    // Trainer with no backup: fails.
    let mut b2 = Battle::new(&d, party.clone(), "PIDGEY", 22, 7);
    b2.enemy.hp = 500;
    b2.enemy.max_hp = 500;
    b2.player.speed = 200;
    b2.is_trainer = true;
    b2.admit_test_enemy_bench(Vec::new());
    let steps2 = b2.plan_turn(&d, &c, "ROAR");
    assert!(steps2.iter().any(|st| matches!(st, Step::NativeText {string_id:229,text,..} if text == "But it failed!")), "no backup fails");
}

/// M355: CONVERSION_2 turns the user into a random type resisting
/// the last type that hit it; never being hit leaves it failing.
#[test]
fn conversion2_takes_resistant_type() {
    let d = dex();
    let c = chart();
    let water = d.type_id("TYPE_WATER").unwrap_or(0);
    // A real late Water Gun produces the complete incoming bank. Type0
    // alone and a stale hit-type cache are not command qualifications.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SPLASH", "CONVERSION_2"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy.moves = vec![("WATER_GUN".into(), 25)];
    b.player.speed = 200; b.enemy.speed = 1;
    b.player.ability = None; b.enemy.ability = None;
    b.plan_turn(&d, &c, "SPLASH");
    assert_eq!(b.single_history.landed[0].as_deref(),Some("WATER_GUN"));
    assert_eq!(b.single_history.source[0],Some(1));
    assert_eq!(b.player_last_hit_type,Some(water));
    b.plan_turn(&d, &c, "CONVERSION_2");
    assert_eq!(b.player.type_ids.len(), 1, "single-typed after conversion");
    assert!(
        c.resisting_defense_types(&d, water).contains(&b.player.type_ids[0]),
        "the picked type resists water"
    );
    // Never hit: fails outright.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["CONVERSION_2"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "CONVERSION_2");
    assert!(steps.iter().any(|st| matches!(st, Step::NativeText {string_id:229,text,..} if text == "But it failed!")), "fails with no incoming move, independently of the raw type register");
    assert!(b.player.type_ids.len() > 1 || b.player.type_ids != vec![0], "types untouched on failure");
}

/// CONVERSION: the user adopts an eligible known move's type not already held.
#[test]
fn conversion_takes_foe_types() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["EMBER", "CONVERSION"])];
    let mut b = Battle::new(&d, party, "CHARMELEON", 30, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.plan_turn(&d, &c, "CONVERSION");
    assert_eq!(b.player.type_ids, vec![d.type_id("TYPE_FIRE").unwrap()], "converted to eligible move type");
}
