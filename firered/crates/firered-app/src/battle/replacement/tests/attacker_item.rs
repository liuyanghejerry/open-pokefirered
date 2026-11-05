use super::*;
use crate::battle::action_finished::{Kind, Stage};
use firered_data::EncounterRng;

fn capture(b: &mut Battle, name: &str) {
    use dotzuki_engine::{
        render::{FrameBuffer, Rgba},
        render_config::RenderConfig,
    };
    let Some(dir) = std::env::var_os("FIRERED_SINGLE_ITEM_CAPTURE") else {
        return;
    };
    let before = (
        b.single_replacement_debug(),
        b.rng.state(),
        b.rng.calls(),
        b.player.hp,
        b.enemy.hp,
    );
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw(&mut fb);
    let pixels = fb.data.clone();
    b.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(
        before,
        (
            b.single_replacement_debug(),
            b.rng.state(),
            b.rng.calls(),
            b.player.hp,
            b.enemy.hp
        )
    );
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).unwrap();
    fb.save_png(&dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn switching_pursuit_returns_before_shell_bell_and_retains_its_damage_until_action_finished() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut random_states = Vec::new();
    for item in [None, Some("SHELL_BELL"), Some("KINGS_ROCK")] {
        let mut b = battle(d);
        b.enemy.moves = vec![("PURSUIT".into(), 20)];
        b.enemy.held_item = item.map(str::to_owned);
        b.enemy.max_hp = 160;
        b.enemy.hp = 80;
        b.enemy.sp_atk = 50;
        b.player.hp = 160;
        b.player.max_hp = 160;
        b.player.sp_def = 100;
        b.party[0] = b.player.clone();
        b.player_rage = true;
        tap(&mut b, d, &c, GbButton::Down);
        tap(&mut b, d, &c, GbButton::A);
        choose(&mut b, d, &c, 1);
        let mut damage = false;
        let mut retained = false;
        let mut finished = false;
        for frame in 0..8000 {
            assert_eq!(
                b.player_stages.attack, 0,
                "Pursuit starts after the Rage check"
            );
            damage |= b.single_move_registers.special[0].first_damage > 0;
            assert_eq!(
                b.enemy.hp, 80,
                "Pursuit's switch child returns after Choice, before case 9"
            );
            if b.single_replacement_debug()
                .is_some_and(|r| r["reason"] == "Switch")
            {
                retained = true;
                assert!(b.single_move_registers.special[0].first_damage > 0);
                assert!(b.single_move_registers.special[0].special_damage > 0);
            }
            if b.single_action_owner.projection()["last"]["kind"] == "Switch" {
                finished = true;
                break;
            }
            tick(&mut b, d, &c, frame);
        }
        assert!(damage && retained && finished);
        assert_eq!(b.player.species, "PIKACHU");
        assert_eq!(b.enemy.moves[0].1, 19);
        assert_eq!(b.single_move_registers.damage, 0);
        assert!(b
            .single_move_registers
            .special
            .iter()
            .all(|s| *s == Default::default()));
        random_states.push((b.rng.state(), b.rng.calls()));
    }
    assert!(
        random_states.windows(2).all(|pair| pair[0] == pair[1]),
        "Pursuit must not draw for King's Rock: {random_states:?}"
    );
}

#[test]
fn single_replacement_attacker_item_matches_original_c_banks_rng_and_dispatch() {
    let d = Pokedex::shared();
    let mut checked = 0;
    for line in include_str!("../../../../tests/fixtures/switch_tail/items.csv").lines() {
        let row: Vec<i64> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, target, shell, profile) =
            (row[0] as usize, row[1] as usize, row[2] != 0, row[3]);
        if actor >= 2 || target >= 2 {
            continue;
        }
        let mut b = battle(d);
        b.native_single_action_actor(actor);
        b.single_move_registers.target = target;
        b.native_single_move_current(None);
        b.rng = EncounterRng::from_native_state(41);
        b.player.hp = 0;
        b.enemy.hp = 0;
        let holder = if actor == 0 {
            &mut b.player
        } else {
            &mut b.enemy
        };
        holder.held_item = Some(if shell { "SHELL_BELL" } else { "KINGS_ROCK" }.into());
        holder.hp = match profile {
            3 => 0,
            4 => 100,
            _ => 90,
        };
        holder.max_hp = 100;
        b.single_move_registers.result = if profile == 1 { 0x20 } else { 0 };
        b.single_move_registers.damage = if profile == 2 { 0 } else { 20 };
        let bank = &mut b.single_move_registers.special[target];
        bank.first_damage = match profile {
            5 => 0,
            6 => 0xFFFF,
            7 => 1,
            _ => 160,
        };
        bank.physical_damage = if profile == 8 { 0 } else { 20 };
        let hp = [b.player.hp, b.enemy.hp];
        let effect = b.prepare_single_replacement_attacker_item();
        assert_eq!(b.rng.state(), row[4] as u32, "{line}");
        assert_eq!(b.single_move_registers.damage, row[5] as i32, "{line}");
        assert_eq!(
            b.single_move_registers.special[target].first_damage, row[6] as i32,
            "{line}"
        );
        assert_eq!(effect.is_some(), row[7] != 0, "{line}");
        assert_eq!(effect.is_some(), row[8] != 0 && row[9] != 0, "{line}");
        assert_eq!(
            [b.player.hp, b.enemy.hp],
            hp,
            "dispatch does not execute datahpupdate"
        );
        assert_eq!(b.single_action_owner.native_attacker(), actor);
        assert_eq!(b.single_move_registers.target, target);
        checked += 1;
    }
    assert_eq!(checked, 72);
}

#[test]
fn single_replacement_shell_bell_runs_animation_print_wait_bar_then_data_without_consumption() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for actor in 0..2 {
        for animate in [false, true] {
            for substitute in [false, true] {
                let mut b = battle(d);
                b.anim_on = animate;
                for mon in [&mut b.player, &mut b.enemy] {
                    // Keep PID-derived native palettes/gender consistent
                    // with the ordinary renderer's non-shiny fixture.
                    mon.apply_personality(10_000, d);
                    mon.hp = 50;
                    mon.max_hp = 160;
                    mon.held_item = Some("SHELL_BELL".into());
                }
                b.party[0] = b.player.clone();
                b.player_sub = if substitute { 29 } else { 0 };
                b.enemy_sub = if substitute { 31 } else { 0 };
                b.begin_single_action(actor, Kind::Switch);
                b.native_single_action_actor(actor);
                b.single_move_registers.target = actor ^ 1;
                b.single_move_registers.damage = 40;
                b.single_move_registers.special[actor ^ 1].first_damage = 160;
                b.native_single_move_current(None);
                b.play_steps(vec![
                    Step::SingleReplacementAttackerItem,
                    Step::ShowText("returned".into()),
                ]);
                let mut seen = false;
                let mut animation = false;
                let mut pause = 0;
                let mut wait = 0;
                let mut bar = false;
                let mut endpoint = false;
                let mut bar_frames = 0;
                for frame in 0..4000 {
                    assert_eq!(
                        b.single_action_owner.pending().unwrap().stage,
                        Stage::Script
                    );
                    assert_eq!(b.single_action_owner.native_attacker(), actor);
                    assert_eq!(b.single_move_registers.target, actor ^ 1);
                    if b.single_replacement.held.is_some() {
                        seen = true;
                        animation |= b.move_anim.is_some();
                        if matches!(
                            b.script.get(b.script_pos),
                            Some(Step::SingleHeldItemAnimation)
                        ) {
                            pause += 1;
                        }
                    }
                    if let Some(r) = &b.single_replacement.active {
                        if r.reason == Reason::HeldItemReturn {
                            let phase = r.items.debug();
                            let n = &b.native_sendout.as_ref().unwrap().owner.state;
                            if phase["phase"] == "Wait" && n.exec_mask == 0 {
                                wait += 1;
                            }
                            if phase["phase"] == "DataHp" {
                                bar |= n.hp_bars[actor].is_some();
                                bar_frames += usize::from(n.hp_bars[actor].is_some());
                                endpoint |= n.exec_mask == 0;
                                assert_eq!([b.player.hp, b.enemy.hp], [50, 50]);
                                assert_eq!(b.party[0].hp, 50);
                            }
                        }
                    }
                    if !animate && !substitute && bar_frames == 6 {
                        capture(&mut b, &format!("shell-bell-bar-{actor}"));
                    }
                    if seen && b.single_replacement.held.is_none() && !b.single_replacement_active()
                    {
                        break;
                    }
                    tick(&mut b, d, &c, frame);
                }
                if !animate && !substitute {
                    capture(&mut b, &format!("shell-bell-return-{actor}"));
                }
                assert!(seen && bar && endpoint, "{actor} {animate}");
                assert_eq!(animation, animate && !substitute);
                assert_eq!(pause, if animate { 1 } else { 32 });
                assert_eq!(wait, 64);
                assert_eq!(
                    [b.player.hp, b.enemy.hp],
                    if actor == 0 { [70, 50] } else { [50, 70] }
                );
                assert_eq!(b.party[0].hp, b.player.hp);
                assert_eq!(
                    (b.player_sub, b.enemy_sub),
                    if substitute { (29, 31) } else { (0, 0) }
                );
                assert_eq!(b.single_move_registers.damage, -20);
                assert_eq!(b.single_move_registers.special[actor ^ 1].first_damage, 0);
                for mon in [&b.player, &b.enemy, &b.party[0]] {
                    assert_eq!(mon.held_item.as_deref(), Some("SHELL_BELL"));
                }
                assert!(b.player_last_consumed.is_none() && b.enemy_last_consumed.is_none());
            }
        }
    }
}
