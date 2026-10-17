use super::*;
use firered_data::cries::{cry, CryMode};

#[test]
fn credits_cry_bus_four_original_calls_keep_bgm_and_emit_normal125_no_duck_requests() {
    // credits.c DoCreditsMonScene sub7 -> sound.c PlayCry_NormalNoDucking:
    // PlayCryInternal(species,0,CRY_VOLUME_RS125,CRY_PRIORITY_NORMAL10,NORMAL).
    // There is no m4a volume-control call or DuckBGM task creation in this path.
    let mut bus = SfxBus::new();
    bus.enable_external_audio();
    bus.bgm(sfx::MUS_CREDITS);
    bus.set_bgm_volume(128);
    bus.take_audio_commands();
    let music = (bus.players[0].current, bus.players[0].free_at);
    for species in ["CHARIZARD", "VENUSAUR", "BLASTOISE", "PIKACHU"] {
        let event = bus.cry_no_ducking_rs(species, 0);
        assert!(event.started);
        assert_eq!(event.id, cry(species).unwrap().cry_id);
        assert_eq!(event.source, SfxSource::CryNoDuckingRs);
        assert_eq!(event.volume, 125);
        assert_eq!(event.pan, 0);
        assert_eq!(event.cry_mode, Some(CryMode::Normal.name()));
        assert_eq!(
            bus.bgm_volume(),
            128,
            "do not force existing volume to256 either"
        );
        assert!(bus.cry_task_counter.is_none());
        assert_eq!((bus.players[0].current, bus.players[0].free_at), music);
        let commands = bus.take_audio_commands();
        let [AudioCommand::Request(request)] = commands.as_slice() else {
            panic!("one real portable request, no volume-control side effects: {commands:?}");
        };
        assert_eq!(request.source, SfxSource::CryNoDuckingRs);
        assert_eq!(request.cry_mode, Some(CryMode::Normal));
        assert!(!request.cry_ducks_bgm());
        let mut native = CryMode::Normal.params();
        native.volume = 125;
        assert_eq!(
            request.cry_params(),
            native,
            "normal pitch/length/chorus, not Doubles mode"
        );
    }
}

#[test]
fn credits_cry_bus_does_not_reset_or_cancel_an_existing_duck_task() {
    let mut bus = SfxBus::new();
    bus.cry("CHARIZARD", CryMode::Normal, 0);
    bus.frame_tick();
    assert_eq!(bus.cry_task_counter, Some(1));
    let before = (
        bus.cry_task_counter,
        bus.cry_task_stopped_at,
        bus.bgm_volume(),
    );
    bus.cry_no_ducking_rs("VENUSAUR", -20);
    assert_eq!(
        (
            bus.cry_task_counter,
            bus.cry_task_stopped_at,
            bus.bgm_volume()
        ),
        before
    );
    assert!(
        bus.cry_primary_end > bus.frame,
        "no-duck still starts a normal cry on its own player"
    );
    assert!(SfxRequest::cry(0, CryMode::Normal, 0).cry_ducks_bgm());
    assert!(!SfxRequest::cry(0, CryMode::Doubles, 0).cry_ducks_bgm());
    assert!(SfxRequest::script_cry(0, CryMode::Doubles).cry_ducks_bgm());
    assert_eq!(
        SfxRequest::cry(0, CryMode::Normal, 0).cry_params().volume,
        120
    );
}
