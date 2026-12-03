//! Declared final-field load boundary; actual Game callbacks run the original
//! map script, message tasks and recap ending. Ordinary Title/SAVE validation
//! uses an unmodified checkpoint separately, not this controlled fixture.
use super::*;

fn frame(game: &mut FireRedGame, keys: &[GbButton]) {
    let mut input = InputState::new();
    for key in keys {
        input.press(*key);
    }
    game.update(&input);
}

fn message_waits_for_input(game: &FireRedGame) -> bool {
    game.native_field_message.debug()["printer"]["waiting_new_ab"] == true
        || game
            .script_run
            .as_ref()
            .is_some_and(|r| r.wait == ScriptWait::Button)
}

fn final_field(oak: bool, skip: bool) -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.story_flags
        .extend(["oak_intro_seen", "pika_intro_seen", "starter_chosen"].map(str::to_string));
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.set_flag("FLAG_SYS_POKEDEX_GET");
    game.set_flag("FLAG_SYS_GAME_CLEAR");
    game.set_flag("FLAG_WORLD_MAP_ONE_ISLAND");
    game.party = vec![Mon::new(&game.pokedex, "CHARIZARD", 77, &["FLAMETHROWER"])];
    game.dex_seen = vec!["CHARIZARD".into()];
    game.dex_caught = game.dex_seen.clone();
    game.vars
        .set("VAR_MAP_SCENE_PALLET_TOWN_OAK", if oak { 2 } else { 3 });
    game.teleport(6, 8);
    let save = game.to_save();

    // End the controller through its real skip/advance callbacks. Admit the
    // saved-field loader boundary without writing a global persistent slot.
    let mut owner = QuestLogPlayback::new([1, 0, 0, 0]).unwrap();
    owner.take_effects();
    owner.scene_started();
    if skip {
        let mut input = InputState::new();
        input.press(GbButton::B);
        owner.actions_before_field_input(&input, false);
    } else {
        owner.run_quest_log_callback(false, &mut |_: &_, _| Ok(vec![0xff]));
    }
    owner.run_quest_log_callback(false, &mut |_: &_, _| Ok(vec![0xff]));
    assert_eq!(owner.phase(), Phase::LoadingSavedField);
    assert_eq!(owner.quest_state(), 3);
    owner.take_effects();
    game.quest_log_playback = Some(Box::new(owner));
    game.restore_quest_log_saved_field(&save);
    game
}

#[test]
fn quest_log_final_field_allows_oak_dialogue_before_waiting_for_unlock() {
    for (skip, confirm) in [
        (true, GbButton::A),
        (true, GbButton::B),
        (false, GbButton::A),
        (false, GbButton::B),
    ] {
        let mut game = final_field(true, skip);
        let saved = game.to_save();
        for _ in 0..2000 {
            if game.native_field_message.debug()["source"] == "PalletTown_Text_OakLetMeSeePokedex"
                && message_waits_for_input(&game)
            {
                break;
            }
            frame(&mut game, &[]);
        }
        assert_eq!(
            game.native_field_message.debug()["source"],
            "PalletTown_Text_OakLetMeSeePokedex"
        );
        assert!(message_waits_for_input(&game));
        assert_eq!(
            game.debug_quest_log_playback()["controller"]["final_task"]["kind"],
            "WaitFieldUnlock"
        );
        let offset = game.native_field_message.debug()["printer"]["offset"].clone();
        for _ in 0..130 {
            frame(&mut game, &[]);
        }
        assert_eq!(
            game.native_field_message.debug()["printer"]["offset"],
            offset,
            "the real final field requires player input, unlike automatic recorded dialogue"
        );
        frame(&mut game, &[GbButton::Right, GbButton::Start]);
        frame(&mut game, &[]);
        assert_eq!(game.actor.tile(), (6, 8));
        assert!(game.menu.is_none() && game.field_controls_locked());

        let mut saw_rating = false;
        let confirm_keys = [confirm];
        for tick in 0..2400 {
            saw_rating |= game.native_field_message.debug()["source"]
                == "PalletTown_Text_CaughtXPuttingInHonestEffort";
            if game.quest_log_playback.is_none()
                && game.script_run.is_none()
                && !game.field_controls_locked()
            {
                break;
            }
            frame(&mut game, if tick % 8 == 0 { &confirm_keys } else { &[] });
        }
        assert!(
            saw_rating,
            "{confirm:?}: actual A/B must advance Oak's first message"
        );
        assert_eq!(game.vars.get("VAR_MAP_SCENE_PALLET_TOWN_OAK"), 3);
        assert!(!game.has_flag("FLAG_SYS_NATIONAL_DEX"));
        assert!(game.script_run.is_none() && game.quest_log_playback.is_none());
        assert!(!game.field_controls_locked());
        assert_eq!(game.actor.tile(), (6, 8));
        let after = game.to_save();
        assert_eq!(after.party, saved.party);
        assert_eq!(after.bag, saved.bag);
        assert_eq!(after.pc_boxes, saved.pc_boxes);
        assert_eq!(after.money, saved.money);
    }
}

#[test]
fn quest_log_final_caption_keeps_physical_task_input_without_moving_player() {
    let mut game = final_field(false, false);
    for _ in 0..500 {
        if game.debug_quest_log_playback()["controller"]["final_task"]["kind"] == "WaitAtEnd" {
            break;
        }
        frame(&mut game, &[]);
    }
    assert_eq!(
        game.debug_quest_log_playback()["controller"]["final_task"]["kind"],
        "WaitAtEnd"
    );
    assert!(game.field_controls_locked());
    let position = game.actor.tile();
    frame(&mut game, &[GbButton::A, GbButton::Right]);
    assert_eq!(
        game.quest_log_state(),
        0,
        "the same physical A reaches the ending task"
    );
    assert_eq!(
        game.actor.tile(),
        position,
        "the frame's field lock still blocks movement"
    );
    for _ in 0..100 {
        if game.quest_log_playback.is_none() {
            break;
        }
        frame(&mut game, &[]);
    }
    assert!(game.quest_log_playback.is_none());
    assert!(!game.field_controls_locked());
    assert_eq!(game.actor.tile(), position);
}
