use super::*;
use crate::sfx::{AudioCommand, SfxBus, SfxRequest};
use firered_data::cries::{cry, CryMode};

#[test]
fn credits_cry_portable_bus_to_mixer_keeps_music_and_uses125_with_normal_pitch_and_envelope() {
    for rate in [32000, 44100, 48000] {
        for species in ["CHARIZARD", "VENUSAUR", "BLASTOISE", "PIKACHU"] {
            let mut bus = SfxBus::new();
            bus.enable_external_audio();
            bus.bgm(sfx::MUS_CREDITS);
            bus.set_bgm_volume(128);
            bus.cry_no_ducking_rs(species, 0);
            let mut mixer = Mixer::default();
            for command in bus.take_audio_commands() {
                assert!(mixer.command(command, rate));
            }
            assert_eq!(mixer.bgm_duck, 0.5);
            assert!(!mixer.duck_task_active);
            assert_eq!(mixer.duck_hold, 0);
            assert!(mixer
                .voices
                .iter()
                .any(|v| v.player == BGM_PLAYER && v.looping));
            let mut normal = Mixer::default();
            normal.command(
                AudioCommand::Request(SfxRequest::cry(
                    cry(species).unwrap().cry_id,
                    CryMode::Normal,
                    0,
                )),
                rate,
            );
            assert!(
                normal.duck_task_active,
                "ordinary calls retain original ducking"
            );
            assert_eq!(normal.bgm_duck, BGM_DUCK);
            let actual = mixer
                .voices
                .iter()
                .filter(|v| is_cry_player(v.player))
                .collect::<Vec<_>>();
            let reference = normal
                .voices
                .iter()
                .filter(|v| is_cry_player(v.player))
                .collect::<Vec<_>>();
            assert!(!actual.is_empty());
            assert_eq!(actual.len(), reference.len());
            for (a, n) in actual.into_iter().zip(reference) {
                assert!((a.gain_l / n.gain_l - 125.0 / 120.0).abs() < 1e-6);
                assert!((a.gain_r / n.gain_r - 125.0 / 120.0).abs() < 1e-6);
                assert_eq!(
                    (a.step, a.reverse, a.cry_track),
                    (n.step, n.reverse, n.cry_track)
                );
                let (a, n) = (a.cry_envelope.unwrap(), n.cry_envelope.unwrap());
                assert_eq!((a.length, a.release, a.rate), (n.length, n.release, n.rate));
            }
            for _ in 0..1000 {
                mixer.next_frame();
            }
            assert_eq!(
                mixer.bgm_duck, 0.5,
                "real PCM frames preserve the caller's BGM control"
            );
            assert!(!mixer.duck_task_active);
        }
    }
}

#[test]
fn credits_cry_portable_mixer_preserves_existing_duck_counter_phase_and_volume() {
    for rate in [32000, 44100, 48000] {
        let mut mixer = Mixer::default();
        mixer.command(
            AudioCommand::Request(SfxRequest::cry(
                cry("CHARIZARD").unwrap().cry_id,
                CryMode::Normal,
                0,
            )),
            rate,
        );
        for _ in 0..17 {
            mixer.next_frame();
        }
        let before = (
            mixer.duck_task_active,
            mixer.duck_hold,
            mixer.duck_clock,
            mixer.duck_rate,
            mixer.bgm_duck,
        );
        mixer.command(
            AudioCommand::Request(SfxRequest::cry_no_ducking_rs(
                cry("VENUSAUR").unwrap().cry_id,
                0,
            )),
            rate,
        );
        assert_eq!(
            (
                mixer.duck_task_active,
                mixer.duck_hold,
                mixer.duck_clock,
                mixer.duck_rate,
                mixer.bgm_duck
            ),
            before
        );
    }
}
