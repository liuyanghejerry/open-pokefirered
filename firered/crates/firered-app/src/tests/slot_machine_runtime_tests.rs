use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Full native callback/task bodies, with external DMA completion at VBlank.
/// Native allocator bytes are controlled zero; the original native sound.c
/// priority80 fanfare task runs after slots tasks. Forced payout contexts are
/// explicit test inputs, not claimed natural RNG discoveries or full-game runs.
#[test]
fn slot_machine_original_c_all_callback_tasks_reels_palette_and_sound_traces() {
    let csv = include_str!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/trace.csv");
    let mut lines = csv.lines();
    let names: Vec<_> = lines.next().unwrap().split(',').collect();
    let columns: BTreeMap<_, _> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();
    let mut machine = SlotMachine::new(0);
    let mut coins = 0;
    let mut rng = EncounterRng::from_native_state(0);
    let mut bus = SfxBus::new();
    let mut case = u32::MAX;
    let mut played = 0u32;
    let mut jackpot_effects = 0u32;
    let mut rows = 0;
    let mut ranks = BTreeSet::new();
    let mut cases = BTreeSet::new();
    let mut mismatches = 0usize;
    let mut first_mismatches = Vec::new();
    for line in lines {
        let values: Vec<i64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(values.len(), names.len());
        let value = |name: &str| values[*columns.get(name).unwrap()];
        let current = value("case") as u32;
        let frame = value("frame");
        if case != current {
            case = current;
            cases.insert(case);
            machine = SlotMachine::new_with_palette_toggle((case % 8) as u8, case & 1 != 0);
            coins = if case >= 36 {
                100
            } else {
                [0, 1, 2, 20, 9997, 9999][case as usize % 6]
            };
            rng = EncounterRng::from_native_state(0x5EED + case * 0x10203);
            bus = SfxBus::new();
            played = 0;
            jackpot_effects = 0;
        }
        machine.vblank();
        bus.begin_frame();
        if value("inject") != 0 {
            for i in 0..3 {
                machine.reels[i] = Reel {
                    pos: value(&format!("pos{i}")) as i16,
                    subpixel: 0,
                    spinning: false,
                    dest: 21,
                };
            }
            machine.bet = 3;
            machine.bias.cooldown = 47;
        }
        let input =
            InputState::from_explicit_channels(value("held") as u16, 0, value("new") as u16);
        let keep = machine.update(
            &input,
            &mut SlotsHost {
                coins: &mut coins,
                rng: &mut rng,
                sfx: &mut bus,
            },
        );
        let effects = machine.take_effects();
        played += u32::from(effects.played_slots);
        jackpot_effects += effects.jackpots;
        bus.finish_frame();
        // Collect the complete replay before failing, retaining the first
        // 50 diagnostics so one actual run exposes independent differences.
        macro_rules! compare {
            ($name:expr, $actual:expr, $expected:expr) => {{
                let actual = $actual;
                let expected = $expected;
                if actual != expected {
                    mismatches += 1;
                    if first_mismatches.len() < 50 {
                        first_mismatches.push(format!(
                            "case {case} cb {frame} field {}: Rust {actual:?}, C {expected:?}",
                            $name
                        ));
                    }
                }
            }};
        }
        macro_rules! eq {
            ($name:expr,$actual:expr) => {
                compare!($name, $actual as i64, value($name));
            };
        }
        eq!("done", !keep);
        eq!("machine", machine.machine_idx);
        eq!("coins", coins);
        eq!("rng", rng.state());
        eq!("played", played);
        eq!("jackpots", jackpot_effects);
        eq!("bet", machine.bet);
        eq!("current", machine.current_reel);
        eq!("bias", machine.bias.machine_bias);
        eq!("cooldown", machine.bias.cooldown);
        eq!("reward", machine.last_eval.best_match);
        eq!("payout", machine.payout);
        eq!("reel2_bias", machine.reel2_bias_in_play);
        // CalcPayout is committed by GameLoop case4 after the controlled
        // input row; sample the resulting Win/Lose task, not injection time.
        if matches!(value("main"), 4 | 5) && value("state") == 0 {
            ranks.insert(value("reward"));
        }
        let callback = match machine.callback {
            Callback::Init0 => 0,
            Callback::Init1 => 1,
            Callback::Run => 2,
            Callback::Done => 3,
        };
        eq!("callback", callback);
        if machine.callback == Callback::Run || !keep {
            let main = match machine.main {
                MainTask::Game => 0,
                MainTask::NoCoins => 1,
                MainTask::Help => 2,
                MainTask::Quit => 3,
                MainTask::Lose => 4,
                MainTask::Win => 5,
                MainTask::Exit => 6,
            };
            eq!("main", main);
            eq!("state", machine.data[0]);
            eq!("counter", machine.data[1]);
        }
        for i in 0..3 {
            let r = machine.reels[i];
            eq!(&format!("pos{i}"), r.pos);
            eq!(&format!("sub{i}"), r.subpixel);
            eq!(&format!("spin{i}"), r.spinning);
            eq!(&format!("dest{i}"), r.dest);
        }
        for i in 0..2 {
            eq!(&format!("order{i}"), machine.stop_order[i]);
        }
        for i in 0..5 {
            eq!(&format!("win{i}"), machine.last_eval.win_lines[i]);
        }
        if keep {
            for i in 0..8 {
                let s = machine.setup[i];
                eq!(&format!("setup{i}fn"), s.function);
                eq!(&format!("setup{i}st"), s.state);
                eq!(&format!("setup{i}active"), s.active);
            }
            eq!(
                "msg",
                match machine.cpu.message {
                    None => 0,
                    Some(SlotMessage::OutOfCoins) => 1,
                    Some(SlotMessage::Quit) => 2,
                }
            );
            eq!("yesno", machine.cpu.yes_no.map_or(0, |n| n + 1));
            eq!("help_x", machine.cpu.help_x);
            eq!("window", machine.cpu.win0_enabled);
            for i in 0..4 {
                eq!(&format!("bg{i}"), machine.cpu.bg_visible[i]);
            }
            eq!("hblank", machine.cpu.hblank_enabled);
            eq!("fadeactive", machine.fade_active());
            eq!("fadey", machine.fade.as_ref().map_or(0, PaletteFade::y));
            eq!("toggle", !machine.palette_next_bg);
            eq!(
                "finishing",
                machine
                    .fade
                    .as_ref()
                    .is_some_and(|f| f.active() && f.finishing())
            );
            // Native TransferPlttBuffer stores a u32 selected-palette mask;
            // this host controller represents only its nonzero pending gate.
            // The complete native mask remains unchanged in the C trace.
            compare!(
                "pending (nonzero native mask)",
                machine.palette_pending,
                value("pending") != 0
            );
            eq!("cpubg", machine.cpu.fade_bg);
            eq!("cpuobj", machine.cpu.fade_obj);
            eq!("shownbg", machine.shown.fade_bg);
            eq!("shownobj", machine.shown.fade_obj);
            for i in 0..5 {
                eq!(&format!("line{i}"), machine.cpu.line_palettes[i]);
            }
            for i in 0..3 {
                eq!(&format!("button{i}"), machine.cpu.pressed[i]);
            }
            if machine.cpu.graphics_loaded {
                eq!("anim", machine.animation.number);
                eq!("cmd", machine.animation.command);
                eq!("delay", machine.animation.delay);
                eq!("beginning", machine.animation.beginning);
                eq!("ended", machine.animation.ended);
                eq!("clefairyframe", machine.cpu.clefairy_frame);
            }
            for i in 0..4 {
                eq!(&format!("credit{i}"), machine.cpu.digits_credit[i]);
                eq!(&format!("pay{i}"), machine.cpu.digits_payout[i]);
            }
            eq!("dma_busy", machine.dma_busy);
            eq!("temp_busy", machine.temp_busy);
            eq!("flash_active", machine.flash.is_some());
            let d = machine.flash.unwrap_or([0; 16]);
            for (i, name) in [
                "flashst",
                "flashcounter",
                "flashindex",
                "flashmode",
                "flashangle",
                "flashcoeff",
            ]
            .iter()
            .enumerate()
            {
                eq!(name, d[i]);
            }
            eq!("bank6coeff", machine.cpu.line_black_coeff);
            eq!(
                "payoutpalette",
                machine.cpu.payout_light_palette.unwrap_or(255)
            );
            eq!("bank1coeff", machine.cpu.payout_light_coeff);
        }
        let mut expected = Vec::new();
        for _ in 0..value("sound_count") {
            expected.push(value("sound_id") as u16);
        }
        if value("fanfare_id") != 0 {
            expected.push(value("fanfare_id") as u16);
        }
        compare!(
            "original PlaySE/PlayFanfare order",
            bus.fired_on(bus.frame())
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>(),
            expected
        );
        eq!("fanfare_active", bus.fanfare_task_active());
        rows += 1;
    }
    assert_eq!(mismatches, 0, "{}", first_mismatches.join("\n"));
    assert_eq!(cases.len(), 50);
    assert_eq!(ranks, BTreeSet::from([0, 1, 2, 3, 4, 5, 6]));
    assert_eq!(rows, 11_888);
}

#[test]
fn slot_machine_original_betting_ready_gate_excludes_loader_setup_and_other_tasks() {
    let mut m = SlotMachine::new(0);
    let mut coins = 20;
    let mut rng = EncounterRng::from_native_state(1);
    let mut bus = SfxBus::new();
    assert!(!m.betting_input_ready());
    for _ in 0..100 {
        m.vblank();
        bus.begin_frame();
        m.update(
            &InputState::new(),
            &mut SlotsHost {
                coins: &mut coins,
                rng: &mut rng,
                sfx: &mut bus,
            },
        );
        bus.finish_frame();
        if m.betting_input_ready() {
            break;
        }
    }
    assert!(m.betting_input_ready());
    m.vblank();
    m.update(
        &InputState::from_explicit_channels(128, 0, 128),
        &mut SlotsHost {
            coins: &mut coins,
            rng: &mut rng,
            sfx: &mut bus,
        },
    );
    assert_eq!((m.bet, coins), (1, 19));
    assert!(!m.betting_input_ready());
    assert_eq!(m.data[0], 1);
    assert!(m.reels.iter().all(|r| !r.spinning));
}

#[test]
fn slot_machine_original_c_all_reel_positions_bets_and_first_stop_random_residues() {
    let payout = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/payout.bin");
    let mut at = 0;
    for a in 0..21 {
        for b in 0..21 {
            for c in 0..21 {
                for bet in 0..4 {
                    let e = calc_payout(bet, &visible_icons([a, b, c]));
                    assert_eq!(
                        [
                            e.best_match,
                            e.payout as u8,
                            (e.payout >> 8) as u8,
                            e.win_lines
                                .iter()
                                .enumerate()
                                .fold(0u8, |n, (i, &v)| n | ((v as u8) << i))
                        ],
                        payout[at..at + 4],
                        "native payout pos{a},{b},{c} bet{bet}"
                    );
                    at += 4;
                }
            }
        }
    }
    assert_eq!(at, 148_176);
    let expected = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/stop1.bin");
    at = 0;
    for reel in 0..3 {
        for pos in 0..21 {
            for sub in 0..3 {
                for bias in 0..7 {
                    for draw in 0u32..60 {
                        let mut reels = [Reel::default(); 3];
                        reels[reel].pos = pos;
                        reels[reel].subpixel = sub;
                        let seed = (draw << 16).wrapping_sub(24691).wrapping_mul(4005161829);
                        let mut rng = EncounterRng::from_native_state(seed);
                        let d = stop_reel1(reel, &reels, bias, &mut rng);
                        assert_eq!(
                            d.dest as u8, expected[at],
                            "native first stop reel{reel} pos{pos} sub{sub} bias{bias} draw{draw}"
                        );
                        assert_eq!(rng.state(), draw << 16);
                        assert_eq!(rng.calls(), 1);
                        at += 1;
                    }
                }
            }
        }
    }
    assert_eq!(at, 79_380);
}

#[test]
fn slot_machine_original_c_second_and_third_stop_full_native_domains() {
    let expected = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/stop2.bin");
    let mut at = 0;
    for first in 0..3 {
        for reel in 0..3 {
            if reel == first {
                continue;
            }
            for p0 in 0..21 {
                for p in 0..21 {
                    for sub in 0..3 {
                        for bias in 0..7 {
                            let mut reels = [Reel::default(); 3];
                            reels[first].pos = p0;
                            reels[reel].pos = p;
                            reels[reel].subpixel = sub;
                            let d = stop_reel2(reel, &reels, [first, reel], bias);
                            assert_eq!(
                                [d.dest as u8, u8::from(d.bias_in_play)],
                                expected[at..at + 2],
                                "native second stop {first}/{reel}, {p0}/{p}/{sub}, bias{bias}"
                            );
                            at += 2;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(at, 111_132);
    let expected = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/stop3.bin");
    at = 0;
    for first in 0..3 {
        for second in 0..3 {
            if second == first {
                continue;
            }
            let reel = 3 - first - second;
            for p0 in 0..21 {
                for p1 in 0..21 {
                    for p in 0..21 {
                        for sub in 0..3 {
                            for bias in 0..7 {
                                let mut reels = [Reel::default(); 3];
                                reels[first].pos = p0;
                                reels[second].pos = p1;
                                reels[reel].pos = p;
                                reels[reel].subpixel = sub;
                                let d = stop_reel3(reel, &reels, [first, second], bias);
                                assert_eq!(d.dest as u8,expected[at],"native third stop {first}/{second}/{reel}, {p0}/{p1}/{p}/{sub}, bias{bias}");
                                at += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(at, 1_166_886);
}

#[test]
fn slot_machine_original_c_bias_cooldown_and_lcg_consumption_all_native_machine_classes() {
    let expected = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/controller-host-010/bias.bin");
    let mut at = 0;
    for machine in 0..6 {
        for old in 0..7 {
            for cooldown in [0, 1, 5, 60] {
                for seed in 0u32..512 {
                    let mut rng = EncounterRng::from_native_state(seed * 0x10203 + 0x5EED);
                    let b = calc_slot_bias(
                        machine,
                        &Bias {
                            machine_bias: old,
                            cooldown,
                        },
                        &mut rng,
                    );
                    let x = &expected[at..at + 7];
                    assert_eq!(
                        (b.machine_bias, b.cooldown, rng.state()),
                        (
                            x[0],
                            u16::from_le_bytes([x[1], x[2]]),
                            u32::from_le_bytes([x[3], x[4], x[5], x[6]])
                        ),
                        "native bias machine{machine} old{old} cooldown{cooldown} seed{seed}"
                    );
                    at += 7;
                }
            }
        }
    }
    assert_eq!(at, 602_112);
}
