fn visiting_card(rows: [(u16, u8, u16); 3]) -> firered_data::ereader_trainer::EReaderTrainer {
    use firered_data::ereader_trainer::{EReaderTrainer, RECORD_BYTES};
    let mut raw = [0; RECORD_BYTES];
    raw[1] = 88; // FACILITY_CLASS_YOUNGSTER
    raw[4..9].copy_from_slice(&[0xbb, 0xbd, 0xbf, 255, 255]); // ACE
    for (speech, word) in [(0x10, 1u16), (0x1c, 4), (0x28, 7)] {
        for i in 0..6 {
            raw[speech + 2 * i..speech + 2 * i + 2].copy_from_slice(&word.to_le_bytes());
        }
    }
    for (slot, (species, level, mov)) in rows.into_iter().enumerate() {
        let p = 0x34 + slot * 0x2c;
        raw[p..p + 2].copy_from_slice(&species.to_le_bytes());
        raw[p + 4..p + 6].copy_from_slice(&mov.to_le_bytes());
        raw[p + 12] = level;
        raw[p + 32..p + 43].fill(255);
        raw[p + 32] = 0xbb + slot as u8;
        raw[p + 43] = 70;
    }
    let sum = raw[..184].chunks_exact(4)
        .fold(0u32, |sum, word| sum.wrapping_add(u32::from_le_bytes(word.try_into().unwrap())));
    raw[184..].copy_from_slice(&sum.to_le_bytes());
    EReaderTrainer::from_bytes(raw)
}

#[test]
fn visiting_trainer_original_room_scripts_win_loss_and_draw_restore_the_party() {
    use firered_data::ereader_trainer::Speech;
    for (outcome, player, mov, foes, comment) in [
        (1, "STARMIE", "SURF", [(129, 5, 150); 3], "astounding battle"),
        (2, "MAGIKARP", "SPLASH", [(101, 100, 85); 3], "your disappointment"),
        (3, "STARMIE", "SURF", [(129, 5, 150), (129, 5, 150), (101, 100, 153)], "draw"),
    ] {
        let mut g = game_on("SevenIsland", 11, 10);
        g.text_speed = 2;
        g.battle_anim = false;
        g.battle_style_set = true;
        let mut lead = Mon::new(&g.pokedex, player, 30, &[mov]);
        lead.ot_id = g.trainer_id;
        let mut reserve = Mon::new(&g.pokedex, "MEOWTH", 5, &["SCRATCH"]);
        reserve.hp = 0;
        reserve.held_item = Some("ORAN_BERRY".into());
        g.party = vec![lead, reserve.clone(), reserve.clone(), reserve];
        let full = g.party.clone();
        let (money, seen, beaten) = (g.money, g.dex_seen.clone(), g.defeated_trainers.clone());
        let card = visiting_card(foes);
        g.ereader_trainer = Some(card.clone());
        g.save_player_party_to_bank();
        g.party.truncate(3);
        g.enter_map("SevenIsland_House_Room2", 3, 1);
        field029_drive_until(&mut g, "visitor greeting and original battle start", |g| g.battle.is_some());
        let b = g.battle.as_ref().unwrap();
        assert!(b.is_ereader_trainer() && !b.grants_exp);
        assert_eq!(b.trainer_name, "YOUNGSTER ACE");
        assert_eq!(b.enemy_queue.len(), 2);
        assert_eq!(b.enemy_queue[1].level, foes[2].1);
        assert!(b.enemy.shiny);
        assert_eq!(b.enemy.nickname, "A");
        assert_eq!(b.enemy_queue[1].nickname, "C");
        assert_eq!(g.legacy_field_text_source_buffer4().unwrap(), card.speech(Speech::Greeting));
        if outcome == 1 {
            for _ in 0..5000 {
                if g.battle.as_ref().unwrap().debug_phase_is_menu() { break; }
                mash_frame(&mut g, GbButton::A);
            }
            assert!(g.battle.as_ref().unwrap().debug_phase_is_menu());
            field082_tap(&mut g, GbButton::Right);
            field082_tap(&mut g, GbButton::A);
            let mut refused = false;
            for _ in 0..1000 {
                let b = g.battle.as_ref().unwrap();
                refused |= b.message.iter().any(|line| line == "Items can't be used now.");
                if refused && b.debug_phase_is_menu() { break; }
                idle_frames(&mut g, 1);
            }
            assert!(refused && g.battle.as_ref().unwrap().debug_phase_is_menu());
            assert_eq!(g.battle.as_ref().unwrap().debug_action_cursor(), 1);
            assert_eq!(g.battle.as_ref().unwrap().player.hp, full[0].hp);
            field082_tap(&mut g, GbButton::Left);
        }
        tower_finish_battle(&mut g, outcome);
        let farewell = match outcome {
            1 => card.speech(Speech::PlayerWon),
            2 => card.speech(Speech::PlayerLost),
            _ => vec![255],
        };
        assert_eq!(g.legacy_field_text_source_buffer4().unwrap(), farewell);
        let comments = field029_drive_until(&mut g, "return from visiting match", |g|
            g.map.name() == "SevenIsland_House_Room1" && g.vars.get("VAR_MAP_SCENE_SEVEN_ISLAND_HOUSE_ROOM1") == 0
                && g.script_run.is_none() && !g.script_lock_all);
        assert!(comments.join(" ").to_lowercase().contains(comment), "{outcome}: {comments:?}");
        assert_eq!(g.party, full);
        assert_eq!(g.money, money);
        assert_eq!(g.defeated_trainers, beaten);
        assert_eq!(g.dex_seen, seen);
        assert_eq!(g.ereader_trainer, Some(card));
    }
}
