use super::*;
use crate::sfx::{AudioCommand, SfxRequest};
use firered_data::cries::{cry, CryMode};

#[test]
fn direct_help_volume_persists_without_creating_a_cry_task() {
    let mut mixer = Mixer::default();
    mixer.command(AudioCommand::BgmVolume(128), 8000);
    for _ in 0..8000 { mixer.next_frame(); }
    assert_eq!(mixer.bgm_duck(), 0.5); assert!(!mixer.duck_task_active);
    mixer.command(AudioCommand::Request(SfxRequest::cry(cry("BULBASAUR").unwrap().cry_id, CryMode::Normal, 0)), 8000);
    assert!(mixer.duck_task_active); assert_eq!(mixer.bgm_duck(), BGM_DUCK);
    let phase = (mixer.duck_clock, mixer.duck_hold);
    mixer.command(AudioCommand::BgmVolume(128), 8000);
    assert_eq!(mixer.bgm_duck(), 0.5); assert!(mixer.duck_task_active);
    mixer.command(AudioCommand::BgmVolume(256), 8000);
    assert_eq!(mixer.bgm_duck(), 1.0); assert!(mixer.duck_task_active);
    assert_eq!((mixer.duck_clock, mixer.duck_hold), phase);
}

#[test]
fn stop_player_keeps_bgm_se3_and_independent_cry_voices() {
    let mut mixer = Mixer::default(); let sample = cry("BULBASAUR").unwrap();
    for player in 0..4 { mixer.play(sample.wav, 127, 0, player, 8000, sample.rate, 1); }
    mixer.play_cry(sample.wav, CryMode::Normal.params(), 0, 0.0, 8000, sample.rate);
    assert!(mixer.voices.iter().any(|voice| is_cry_player(voice.player)));
    mixer.command(AudioCommand::StopPlayer(1), 8000);
    mixer.command(AudioCommand::StopPlayer(2), 8000);
    assert!(!mixer.voices.iter().any(|voice| matches!(voice.player, 1|2)));
    for player in [0, 3] { assert!(mixer.voices.iter().any(|voice| voice.player == player)); }
    assert!(mixer.voices.iter().any(|voice| is_cry_player(voice.player)));
    assert!(mixer.duck_task_active); assert!(!mixer.music_paused);
}

#[test]
fn help_pauses_duck_task_while_soundmain_samples_and_bgm_fade_continue() {
    let mut mixer = Mixer::default();
    assert!(mixer.command(AudioCommand::Request(SfxRequest::bgm(firered_data::sfx::MUS_PALLET)), 8000));
    assert!(mixer.command(AudioCommand::Request(SfxRequest::cry(cry("BULBASAUR").unwrap().cry_id, CryMode::Normal, 0)), 8000));
    mixer.command(AudioCommand::Fade { speed:1, up:false }, 8000);
    mixer.command(AudioCommand::SuspendTasks(true), 8000);
    mixer.command(AudioCommand::BgmVolume(128), 8000);
    let phase = (mixer.duck_clock, mixer.duck_hold); let before = mixer.frames();
    for _ in 0..8000 { mixer.next_frame(); }
    assert_eq!(mixer.frames(), before+8000); assert_eq!((mixer.duck_clock, mixer.duck_hold), phase);
    assert!(mixer.duck_task_active); assert_eq!(mixer.bgm_duck(), 0.5);
    assert!(!mixer.music_playing(), "SoundMain completed the BGM fade while RunTasks was suspended");
    mixer.command(AudioCommand::StopCryAndClearSongs, 8000);
    mixer.command(AudioCommand::SuspendTasks(false), 8000);
    for _ in 0..402 { mixer.next_frame(); }
    assert!(!mixer.duck_task_active); assert_eq!(mixer.bgm_duck(), 1.0);
}

#[test]
fn help_suspends_fanfare_counter_but_not_its_audio_samples() {
    let mut mixer = Mixer::default(); let rate = 8000;
    assert!(mixer.command(AudioCommand::Request(SfxRequest::bgm(firered_data::sfx::MUS_PALLET)), rate));
    let fanfare = firered_data::sfx::fanfares().iter().find(|row| firered_data::sfx::music_for(row.song_id).is_some()).unwrap();
    assert!(mixer.command(AudioCommand::Request(SfxRequest::fanfare(fanfare.song_id)), rate));
    let task_counter = mixer.fanfare_left; let before = mixer.frames();
    let parked_positions: Vec<_> = mixer.parked_music.iter().map(|voice| voice.pos).collect();
    mixer.command(AudioCommand::SuspendTasks(true), rate);
    let mut fanfare_energy = 0.0f64;
    for _ in 0..8000 { let (left, right) = mixer.next_frame(); fanfare_energy += f64::from(left * left + right * right); }
    assert_eq!(mixer.fanfare_left, task_counter); assert_eq!(mixer.frames(), before+8000);
    // PlayFanfare stops the BGM player; the separate explicit Pause flag is
    // not its task's ownership. Its saved playback cursor stays unchanged.
    assert!(!mixer.music_playing()); assert!(!mixer.parked_music.is_empty());
    assert_eq!(mixer.parked_music.iter().map(|voice| voice.pos).collect::<Vec<_>>(), parked_positions);
    assert!(fanfare_energy > 0.0, "Fanfare PCM continues while its task counter is suspended");
    mixer.command(AudioCommand::SuspendTasks(false), rate); mixer.next_frame();
    assert_eq!(mixer.fanfare_left, task_counter.map(|counter| counter-1));
}
