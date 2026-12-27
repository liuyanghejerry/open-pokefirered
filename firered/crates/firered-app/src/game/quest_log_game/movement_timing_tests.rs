use super::*;

#[test]
fn quest_log_recorded_walk_lands_without_consuming_the_later_recorded_field_input() {
    use firered_data::quest_log::Command;
    let mut game=FireRedGame::new("PalletTown").unwrap();
    game.actor.place(12,2,Direction::Up);
    game.vars.set("VAR_MAP_SCENE_PALLET_TOWN_OAK",0);
    let mut owner=QuestLogPlayback::new([1,0,0,0]).unwrap();
    // Native ResetActions initially queues the first saved movement. Its
    // corresponding tookStep field input belongs to a later CB1 callback.
    owner.install_scene_commands(&[Command::Action {
        header:2,duration:16,data:[0,0,0,0x11],
    }]).unwrap();
    owner.scene_started();owner.take_effects();game.quest_log_playback=Some(Box::new(owner));
    let steps=game.total_steps;
    game.queue_quest_log_actions();
    for _ in 0..20 {
        let running=std::mem::take(&mut game.movements);
        game.movements=game.tick_movement_sprite_pass(running);
    }
    assert_eq!(game.actor.tile(),(12,1));
    assert_eq!(game.total_steps,steps,"a replayed sprite walk cannot consume tookStep");
    assert!(game.script_run.is_none(),"the saved input must start Oak's coordinate scene later");
    assert!(game.process_quest_log_field_input([0x40,0,2,0]));
    assert_eq!(game.total_steps,steps+1);
    assert!(game.script_run.is_some());
}
