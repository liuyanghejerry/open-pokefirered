use super::*;
use firered_data::cries::CryMode;

#[test]
fn help_stops_only_se1_and_se2_without_sound_events_or_cry_changes() {
    let mut bus = SfxBus::new(); bus.enable_external_audio();
    bus.bgm(sfx::MUS_PALLET);
    for player in [1, 2, 3] {
        let song = sfx::songs().iter().find(|song| song.player == player && song.frames > 10).unwrap();
        assert!(bus.play(song.id).started);
    }
    bus.script_cry("CHARIZARD", CryMode::Roar1);
    let bgm = bus.player_state(0); let bgm_loaded = bus.players[0].current; let se3 = bus.player_state(3);
    let cry = (bus.cry_primary_end, bus.cry_task_counter, bus.cry_free_at);
    let count = bus.total(); bus.take_audio_commands();
    bus.stop_player(1); bus.stop_player(2);
    assert_eq!(bus.player_state(1), None); assert_eq!(bus.player_state(2), None);
    assert_eq!(bus.player_state(0), bgm); assert_eq!(bus.player_state(3), se3);
    assert_eq!(bus.players[0].current, bgm_loaded); assert!(!bus.music_paused());
    assert_eq!((bus.cry_primary_end, bus.cry_task_counter, bus.cry_free_at), cry);
    assert_eq!(bus.total(), count);
    assert!(matches!(bus.take_audio_commands().as_slice(), [AudioCommand::StopPlayer(1), AudioCommand::StopPlayer(2)]));
}

#[test]
fn help_uses_direct_volume_and_original_pokedex_suppression_helpers() {
    let mut bus = SfxBus::new(); bus.enable_external_audio();
    assert_eq!(bus.bgm_volume(), 256); assert!(!bus.help_volume_reduction_disabled());
    bus.cry("BULBASAUR", CryMode::Normal, 0);
    assert_eq!(bus.bgm_volume(), 85); assert!(!bus.help_volume_reduction_disabled());
    let task = bus.cry_task_counter; let count = bus.total(); bus.take_audio_commands();
    bus.set_bgm_volume(128); assert_eq!(bus.bgm_volume(), 128);
    bus.set_bgm_volume(256); assert_eq!(bus.bgm_volume(), 256);
    assert_eq!(bus.cry_task_counter, task);
    bus.set_bgm_volume_suppress_help_system_reduction(128);
    assert!(bus.help_volume_reduction_disabled());
    bus.bgm_volume_max_enable_help_system_reduction();
    assert!(!bus.help_volume_reduction_disabled()); assert_eq!(bus.bgm_volume(), 256);
    assert_eq!(bus.total(), count);
    assert!(matches!(bus.take_audio_commands().as_slice(), [AudioCommand::BgmVolume(128), AudioCommand::BgmVolume(256), AudioCommand::BgmVolume(128), AudioCommand::BgmVolume(256)]));
}

#[test]
fn help_preserves_cry_and_fanfare_task_counters_while_sound_time_advances() {
    let mut bus = SfxBus::new(); bus.enable_external_audio();
    bus.script_cry("CHARIZARD", CryMode::Roar1);
    bus.fanfare(sfx::fanfares()[0].song_id);
    let cry_counter = bus.cry_task_counter; let fanfare_counter = bus.fanfare_task_counter;
    let end = bus.cry_primary_end; let before = bus.frame();
    bus.suspend_tasks(true);
    for _ in 0..100 { bus.begin_suspended_frame(); bus.finish_suspended_frame(); }
    assert_eq!(bus.frame(), before+100); assert!(bus.frame() > end);
    assert_eq!(bus.cry_task_counter, cry_counter); assert_eq!(bus.fanfare_task_counter, fanfare_counter);
    assert!(!bus.script_cry_finished());
    bus.suspend_tasks(false);
    bus.begin_frame(); bus.finish_frame(); assert_eq!(bus.cry_task_counter, Some(0));
    bus.begin_frame(); bus.finish_frame(); assert_eq!(bus.cry_task_counter, None);
    assert_eq!(bus.bgm_volume(), 256);
    assert_eq!(bus.fanfare_task_counter, fanfare_counter.map(|counter| counter-2));
}

#[test]
fn map_music_and_soundmain_fades_continue_during_help_callback_suspension() {
    let mut bus = SfxBus::new(); bus.bgm(sfx::MUS_PALLET); bus.suspend_tasks(true);
    bus.play_new_map_music(sfx::MUS_POKE_CENTER);
    bus.begin_suspended_frame(); bus.finish_suspended_frame();
    assert_eq!(bus.current_bgm(), Some(sfx::MUS_POKE_CENTER));
    assert_eq!(bus.player_state(0).unwrap().0, sfx::MUS_POKE_CENTER);
    bus.fade_out_map_music(4);
    for _ in 0..64 { bus.begin_suspended_frame(); bus.finish_suspended_frame(); }
    assert!(!bus.map_music_stopped());
    assert!(!bus.bgm_tracks_active);
    bus.begin_suspended_frame(); bus.finish_suspended_frame();
    assert!(bus.map_music_stopped());
}
