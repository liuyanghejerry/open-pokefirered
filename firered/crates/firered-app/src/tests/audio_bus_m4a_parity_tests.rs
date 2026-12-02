use super::*;
use crate::sfx::{AudioCommand, SfxBus, SfxRequest, SfxSource};
use firered_data::cries::{cry, CryMode};
use firered_data::sfx;

fn drain_to_mixer(bus: &mut SfxBus, mixer: &mut Mixer, rate: u32) {
    mixer.stereo = bus.sound_stereo();
    for cmd in bus.take_audio_commands() {
        assert!(mixer.command(cmd.clone(), rate), "Mixer rejected command: {cmd:?}");
    }
}

fn step_game_frame(bus: &mut SfxBus, mixer: &mut Mixer, rate: u32) -> f64 {
    bus.frame_tick();
    drain_to_mixer(bus, mixer, rate);
    let next_tick = bus.frame() as u64;
    let target_samples = (next_tick * u64::from(rate)).div_ceil(60);
    let mut energy = 0.0f64;
    while mixer.frames() < target_samples {
        let (l, r) = mixer.next_frame();
        energy += f64::from(l * l + r * r);
    }
    energy
}

#[test]
fn all_13_cry_modes_across_short_medium_long_species_and_sources_match_m4a_ducking() {
    let mut by_len: Vec<_> = firered_data::cries::cries()
        .iter()
        .filter(|c| c.frames > 0 && cry(c.species).map(|k| k.cry_id) == Some(c.cry_id))
        .collect();
    by_len.sort_by_key(|c| c.frames);
    let short_sp = by_len[0].species;
    let med_sp = by_len[by_len.len() / 2].species;
    let long_sp = by_len.last().unwrap().species;
    let roster = [short_sp, med_sp, long_sp];
    assert!(
        cry(short_sp).unwrap().frames < cry(med_sp).unwrap().frames
            && cry(med_sp).unwrap().frames < cry(long_sp).unwrap().frames,
        "expected short < medium < long WAVs"
    );
    assert!(cry(long_sp).unwrap().frames > 20_000, "long cry exceeds >115 native frames");

    for &rate in &[13_379u32, 48_000u32] {
        for &species in &roster {
            let entry = cry(species).expect("species cry exists");
            for mode_id in 0..=12u8 {
                let mode = CryMode::from_id(mode_id);
                let expected_link = mode.params().primary_link_frames(entry);
                assert!(expected_link >= 3, "{species} mode {mode_id} link frames >= 3");

                // 1) SfxSource::Cry (`PlayCry_ByMode` / `PlayCry_Normal`)
                {
                    let mut bus = SfxBus::new();
                    bus.enable_external_audio();
                    bus.set_sound_stereo(true);
                    bus.bgm(sfx::MUS_PALLET);
                    let mut mixer = Mixer::default();
                    drain_to_mixer(&mut bus, &mut mixer, rate);

                    bus.cry(species, mode, -25);
                    drain_to_mixer(&mut bus, &mut mixer, rate);

                    let player = mixer.latest_cry_player.expect("cry player selected");
                    assert_eq!(player, CRY_PLAYER);
                    // Immediate start (`start_at == 0`) for non-script cries.
                    assert!(mixer
                        .voices
                        .iter()
                        .filter(|v| v.player == player)
                        .all(|v| v.start_at == 0));

                    if mode == CryMode::Doubles {
                        assert_eq!(bus.bgm_volume(), 256);
                        assert_eq!(mixer.bgm_duck(), 1.0);
                        assert!(!mixer.duck_task_active);
                    } else {
                        assert_eq!(bus.bgm_volume(), 85);
                        assert_eq!(mixer.bgm_duck(), BGM_DUCK);
                        assert_eq!(mixer.duck_hold, 2);

                        for f in 1..expected_link {
                            step_game_frame(&mut bus, &mut mixer, rate);
                            assert_eq!(
                                bus.bgm_volume(),
                                85,
                                "SfxBus restored early at f={f}/{expected_link} ({species}, mode={mode_id}, rate={rate})"
                            );
                            assert_eq!(
                                mixer.bgm_duck(),
                                BGM_DUCK,
                                "Mixer restored early at f={f}/{expected_link} ({species}, mode={mode_id}, rate={rate})"
                            );
                        }
                        step_game_frame(&mut bus, &mut mixer, rate);
                        assert_eq!(
                            bus.bgm_volume(),
                            256,
                            "SfxBus failed to restore at exact end frame {expected_link} ({species}, mode={mode_id})"
                        );
                        assert_eq!(
                            mixer.bgm_duck(),
                            1.0,
                            "Mixer failed to restore at exact end frame {expected_link} ({species}, mode={mode_id}, rate={rate})"
                        );
                        assert!(!bus.native_cry_primary_active());
                        assert!(!mixer.cry_primary_playing(player));
                    }
                }

                // 2) SfxSource::ScriptCry (`PlayCry_Script`): ALWAYS ducks (including Doubles),
                // starts at `next_sound_tick`, `duck_hold = 1`, restores on exact `expected_link`.
                {
                    let mut bus = SfxBus::new();
                    bus.enable_external_audio();
                    bus.bgm(sfx::MUS_PALLET);
                    let mut mixer = Mixer::default();
                    drain_to_mixer(&mut bus, &mut mixer, rate);

                    bus.script_cry(species, mode);
                    drain_to_mixer(&mut bus, &mut mixer, rate);
                    let player = mixer.latest_cry_player.unwrap();
                    let first_vblank = u64::from(rate).div_ceil(60);
                    assert!(mixer
                        .voices
                        .iter()
                        .filter(|v| v.player == player)
                        .all(|v| v.start_at == first_vblank));
                    assert_eq!(mixer.duck_hold, 1);
                    assert_eq!(bus.bgm_volume(), 85);
                    assert_eq!(mixer.bgm_duck(), BGM_DUCK);

                    for f in 1..expected_link {
                        step_game_frame(&mut bus, &mut mixer, rate);
                        assert_eq!(bus.bgm_volume(), 85, "ScriptCry SfxBus early at f={f}");
                        assert_eq!(mixer.bgm_duck(), BGM_DUCK, "ScriptCry Mixer early at f={f}");
                        assert!(!bus.script_cry_finished());
                    }
                    step_game_frame(&mut bus, &mut mixer, rate);
                    assert_eq!(bus.bgm_volume(), 256);
                    assert_eq!(mixer.bgm_duck(), 1.0);
                    // ScriptContext_RunScript precedes RunTasks on frame `expected_link`,
                    // so `IsCryFinished` observes task destruction on `expected_link + 1`.
                    assert!(!bus.script_cry_finished());
                    step_game_frame(&mut bus, &mut mixer, rate);
                    assert!(bus.script_cry_finished());
                    drain_to_mixer(&mut bus, &mut mixer, rate);
                    step_game_frame(&mut bus, &mut mixer, rate);
                    assert_eq!(mixer.cry_players[0].rate, 0, "ClearCrySongs freed cry player 0");
                }

                // 3) SfxSource::CryReleaseDouble (`PlayCry_ReleaseDouble`): no duck task created,
                // caller-owned BGM volume (e.g. 85 or 128) stays intact past natural WAV end.
                {
                    let mut bus = SfxBus::new();
                    bus.enable_external_audio();
                    bus.bgm(sfx::MUS_VS_GYM_LEADER);
                    bus.set_bgm_volume(85);
                    let mut mixer = Mixer::default();
                    drain_to_mixer(&mut bus, &mut mixer, rate);

                    bus.native_cry_release_double(species, mode, 63);
                    drain_to_mixer(&mut bus, &mut mixer, rate);
                    assert!(!mixer.duck_task_active);
                    for _ in 0..=expected_link {
                        step_game_frame(&mut bus, &mut mixer, rate);
                    }
                    assert_eq!(bus.bgm_volume(), 85, "ReleaseDouble must not auto-restore caller duck");
                    assert_eq!(mixer.bgm_duck(), BGM_DUCK);
                    assert!(!mixer.cry_primary_playing(CRY_PLAYER));
                }
            }

            // 4) SfxSource::CryNoDuckingRs (`PlayCry_NormalNoDucking`): volume 125, no ducking.
            let mut bus = SfxBus::new();
            bus.enable_external_audio();
            bus.bgm(sfx::MUS_CREDITS);
            bus.set_bgm_volume(128);
            let mut mixer = Mixer::default();
            drain_to_mixer(&mut bus, &mut mixer, rate);
            let ev = bus.cry_no_ducking_rs(species, 0);
            assert_eq!(ev.volume, 125);
            assert_eq!(ev.source, SfxSource::CryNoDuckingRs);
            drain_to_mixer(&mut bus, &mut mixer, rate);
            assert_eq!(mixer.bgm_duck(), 0.5);
            assert!(!mixer.duck_task_active);
            let normal_link = CryMode::Normal.params().primary_link_frames(entry);
            for _ in 0..normal_link {
                step_game_frame(&mut bus, &mut mixer, rate);
            }
            assert!(!mixer.cry_primary_playing(CRY_PLAYER));
            assert_eq!(mixer.bgm_duck(), 0.5);
        }
    }
}

#[test]
fn se1_se2_priority_preemption_and_se3_weather_unconditional_replacement() {
    let rate = sfx::WAV_RATE;
    let mut bus = SfxBus::new();
    bus.enable_external_audio();
    bus.bgm(sfx::MUS_PALLET);
    let mut mixer = Mixer::default();
    drain_to_mixer(&mut bus, &mut mixer, rate);

    for player in [1u8, 2u8] {
        let mut candidates: Vec<_> = sfx::songs()
            .iter()
            .filter(|s| s.player == player && s.id > 0 && s.frames >= 8 && sfx::wav(s.label).is_some())
            .collect();
        candidates.sort_by_key(|s| s.priority);
        let low = candidates.first().expect("low-priority SE exists");
        let high = candidates.last().expect("high-priority SE exists");
        assert!(low.priority < high.priority, "player {player} has distinct priorities");

        // Start low-priority SE, then preempt with high-priority SE.
        assert!(bus.play(low.id).started);
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert!(mixer.voices.iter().any(|v| v.player == player && v.song == low.id));

        step_game_frame(&mut bus, &mut mixer, rate);
        assert!(bus.play(high.id).started, "higher priority must preempt player {player}");
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert_eq!(
            mixer.voices.iter().filter(|v| v.player == player).map(|v| v.song).collect::<Vec<_>>(),
            vec![high.id]
        );

        // Strictly lower priority is rejected while `high` owns the player.
        let before_pos = mixer.voices.iter().find(|v| v.player == player).unwrap().pos;
        assert!(!bus.play(low.id).started, "lower priority must be gated out on player {player}");
        assert!(bus.take_audio_commands().is_empty(), "gated request must not reach Mixer");
        let after_pos = mixer.voices.iter().find(|v| v.player == player).unwrap().pos;
        assert_eq!(before_pos, after_pos);

        // Equal priority restarts the player (`MPlayStart` accepts >=).
        step_game_frame(&mut bus, &mut mixer, rate);
        assert!(bus.play(high.id).started);
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert_eq!(mixer.voices.iter().find(|v| v.player == player).unwrap().pos, 0.0);

        // Once `high.frames` elapse, `low` is accepted again.
        for _ in 0..high.frames {
            step_game_frame(&mut bus, &mut mixer, rate);
        }
        assert!(bus.play(low.id).started);
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert_eq!(mixer.voices.iter().find(|v| v.player == player).unwrap().song, low.id);
    }

    // SE3 (player 3, weather / environment cues) replaces unconditionally and survives StopSePlayers.
    let se3 = sfx::songs()
        .iter()
        .find(|s| s.player == 3 && s.id > 0 && s.frames > 4 && sfx::wav(s.label).is_some())
        .expect("SE3 song with WAV exists");
    assert!(bus.play(se3.id).started);
    drain_to_mixer(&mut bus, &mut mixer, rate);
    step_game_frame(&mut bus, &mut mixer, rate);
    assert!(bus.play(se3.id).started, "SE3 replaces itself");
    drain_to_mixer(&mut bus, &mut mixer, rate);
    assert!(mixer.voices.iter().any(|v| v.player == 3 && v.song == se3.id));

    bus.request(SfxRequest::stop_se_players());
    drain_to_mixer(&mut bus, &mut mixer, rate);
    assert!(!mixer.voices.iter().any(|v| matches!(v.player, 1 | 2)));
    assert!(mixer.voices.iter().any(|v| v.player == 3 && v.song == se3.id), "SE3 survives StopSePlayers");
    assert!(mixer.music_playing(), "BGM survives StopSePlayers");
}

#[test]
fn mono_vs_stereo_panned_se_and_cry_preserve_full_energy_without_6db_loss() {
    let rate = 48_000u32;
    let measure_se = |stereo: bool, pan: i8| -> (f64, f64, f32, f32) {
        let mut bus = SfxBus::new();
        bus.enable_external_audio();
        bus.set_sound_stereo(stereo);
        let mut mixer = Mixer::default();
        bus.play_panned(sfx::SE_EFFECTIVE, pan);
        drain_to_mixer(&mut bus, &mut mixer, rate);
        let mut energy_l = 0.0f64;
        let mut energy_r = 0.0f64;
        let mut peak_l = 0.0f32;
        let mut peak_r = 0.0f32;
        while mixer.active() > 0 {
            let (l, r) = mixer.next_frame();
            if !stereo {
                assert_eq!(l, r, "MONO output must feed identical L and R");
            }
            energy_l += f64::from(l * l);
            energy_r += f64::from(r * r);
            peak_l = peak_l.max(l.abs());
            peak_r = peak_r.max(r.abs());
        }
        (energy_l, energy_r, peak_l, peak_r)
    };

    let (mono_c_l, _mono_c_r, mono_c_pk, _) = measure_se(false, 0);
    assert!(mono_c_l > 0.1 && mono_c_pk > 0.05);
    for &pan in &[-64i8, -25, 25, 63] {
        let (el, er, pkl, pkr) = measure_se(false, pan);
        assert!(
            (el - mono_c_l).abs() <= 1e-6 * mono_c_l,
            "MONO pan={pan} attenuated left energy: {el} vs center {mono_c_l}"
        );
        assert_eq!(el, er);
        assert!((pkl - mono_c_pk).abs() <= 1e-6);
        assert_eq!(pkl, pkr);
    }

    // STEREO preserves retail asymmetric panning (-64 = full left / 0 right; +63 = 1/64 left / full right).
    let (st_l_el, st_l_er, st_l_pkl, st_l_pkr) = measure_se(true, -64);
    assert!((st_l_el - mono_c_l).abs() <= 1e-6 * mono_c_l);
    assert_eq!(st_l_er, 0.0);
    assert!((st_l_pkl - mono_c_pk).abs() <= 1e-6);
    assert_eq!(st_l_pkr, 0.0);

    let (_st_r_el, st_r_er, st_r_pkl, st_r_pkr) = measure_se(true, 63);
    assert!((st_r_er - mono_c_l).abs() <= 1e-6 * mono_c_l);
    assert!((st_r_pkr - mono_c_pk).abs() <= 1e-6);
    assert!((st_r_pkl - st_r_pkr / 64.0).abs() <= 1e-6);

    // Live `SePanpot` sweep on an active SE in MONO keeps constant amplitude.
    let mut bus = SfxBus::new();
    bus.enable_external_audio();
    bus.set_sound_stereo(false);
    let mut mixer = Mixer::default();
    bus.play_panned(sfx::SE_SUPER_EFFECTIVE, 0);
    drain_to_mixer(&mut bus, &mut mixer, rate);
    bus.request(SfxRequest::se_pan(-64));
    drain_to_mixer(&mut bus, &mut mixer, rate);
    let mut swept_energy = 0.0f64;
    let mut center_mixer = Mixer::default();
    center_mixer.stereo = false;
    center_mixer.command(AudioCommand::Request(SfxRequest::panned(sfx::SE_SUPER_EFFECTIVE, 0, SfxSource::PannedSe)), rate);
    let mut center_energy = 0.0f64;
    while mixer.active() > 0 || center_mixer.active() > 0 {
        let (l1, r1) = mixer.next_frame();
        let (l0, r0) = center_mixer.next_frame();
        assert_eq!(l1, r1);
        assert!((l1 - l0).abs() <= 1e-6);
        swept_energy += f64::from(l1 * l1);
        center_energy += f64::from(l0 * r0);
    }
    assert!((swept_energy - center_energy).abs() <= 1e-6 * center_energy);
}

#[test]
fn play_fanfare_task_auto_resumes_while_polled_fanfare_holds_bgm_until_wait_fanfare() {
    let rate = sfx::WAV_RATE;

    // 1) Task-driven `PlayFanfare(MUS_HEAL)` (160 frames): pauses BGM on SfxBus + Mixer,
    // then auto-resumes on frame 161 without any `WaitFanfare` call.
    {
        let mut bus = SfxBus::new();
        bus.enable_external_audio();
        bus.bgm(sfx::MUS_POKE_CENTER);
        let mut mixer = Mixer::default();
        drain_to_mixer(&mut bus, &mut mixer, rate);
        for _ in 0..10 {
            step_game_frame(&mut bus, &mut mixer, rate);
        }
        let parked_pos = mixer.voices.iter().find(|v| v.player == BGM_PLAYER).unwrap().pos;

        bus.fanfare(sfx::MUS_HEAL);
        assert!(bus.music_paused(), "PlayFanfare pauses BGM on SfxBus");
        assert!(!bus.native_bgm_playing(), "IsBGMPlaying is false during fanfare");
        assert!(bus.fanfare_task_active());
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert!(mixer.music_paused);
        assert!(!mixer.music_playing());
        assert_eq!(mixer.parked_music[0].pos, parked_pos);

        for f in 1..=160 {
            step_game_frame(&mut bus, &mut mixer, rate);
            assert!(bus.music_paused(), "PlayFanfare resumed early on SfxBus at frame {f}");
            assert!(bus.fanfare_task_active(), "Task_Fanfare ended early at frame {f}");
            assert!(!mixer.music_playing(), "Mixer BGM resumed early at frame {f}");
        }
        step_game_frame(&mut bus, &mut mixer, rate);
        assert!(!bus.fanfare_task_active());
        assert!(!bus.music_paused());
        assert!(bus.native_bgm_playing());
        assert!(mixer.music_playing(), "Task_Fanfare resumed Mixer BGM on frame 161");
        assert!(mixer.voices.iter().find(|v| v.player == BGM_PLAYER).unwrap().pos > parked_pos);
    }

    // 2) Polled `play_polled_fanfare(0)` (`FANFARE_LEVEL_UP` = `MUS_LEVEL_UP`, 80 polls):
    // NO `Task_Fanfare` is created; even if 250 real-time frames elapse while text prints,
    // NEITHER `SfxBus` NOR `Mixer` auto-resumes BGM until `wait_polled_fanfare` completes 80+1 polls!
    {
        let mut bus = SfxBus::new();
        bus.enable_external_audio();
        bus.bgm(sfx::MUS_PALLET);
        let mut mixer = Mixer::default();
        drain_to_mixer(&mut bus, &mut mixer, rate);
        for _ in 0..15 {
            step_game_frame(&mut bus, &mut mixer, rate);
        }
        let parked_pos = mixer.voices.iter().find(|v| v.player == BGM_PLAYER).unwrap().pos;

        bus.play_polled_fanfare(0);
        assert!(bus.music_paused());
        assert!(!bus.fanfare_task_active(), "PlayFanfareByFanfareNum creates no Task_Fanfare");
        assert_eq!(bus.polled_fanfare_counter(), Some(80));
        drain_to_mixer(&mut bus, &mut mixer, rate);
        assert!(mixer.fanfare_left.is_none(), "Polled fanfare must not arm Mixer auto-resume timer");

        // Advance 250 game frames (> 3x the 80-frame fanfare duration!) without polling WaitFanfare.
        for f in 1..=250 {
            step_game_frame(&mut bus, &mut mixer, rate);
            assert!(bus.music_paused(), "Polled fanfare auto-resumed SfxBus at frame {f}");
            assert!(!mixer.music_playing(), "Polled fanfare prematurely resumed Mixer BGM at frame {f}");
            assert_eq!(mixer.parked_music[0].pos, parked_pos);
        }
        assert_eq!(mixer.active(), 0, "MUS_LEVEL_UP WAV finished playing once and stays silent");

        // Now poll `WaitFanfare(FALSE)` 80 times: still holding (`returns false`).
        for poll in 1..=80 {
            assert!(!bus.wait_polled_fanfare(), "WaitFanfare returned true early on poll {poll}");
            step_game_frame(&mut bus, &mut mixer, rate);
            assert!(bus.music_paused());
            assert!(!mixer.music_playing());
        }
        assert_eq!(bus.polled_fanfare_counter(), Some(0));

        // 81st call observes 0, calls `m4aMPlayContinue(&gMPlayInfo_BGM)`, and returns `true`!
        assert!(bus.wait_polled_fanfare());
        assert_eq!(bus.polled_fanfare_counter(), None);
        assert!(!bus.music_paused());
        assert!(bus.native_bgm_playing());
        step_game_frame(&mut bus, &mut mixer, rate);
        assert!(mixer.music_playing(), "WaitFanfare(FALSE) resumed Mixer BGM from parked cursor");
        assert!(mixer.voices.iter().find(|v| v.player == BGM_PLAYER).unwrap().pos > parked_pos);
    }
}
