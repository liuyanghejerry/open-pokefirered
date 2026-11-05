use super::*;

impl FireRedGame {
    /// load_save.c::SavePlayerParty copies to the RAM SaveBlock, not disk.
    /// LoadPlayerParty can restore this repeatedly and never heals it.
    pub(super) fn save_player_party_to_bank(&mut self) {
        self.saved_player_party = self.party.clone();
    }

    pub(super) fn load_player_party_from_bank(&mut self) {
        self.party = self.saved_player_party.clone();
    }

    pub(super) fn reduce_player_party_to_three(&mut self) -> Result<(), String> {
        let party = self.selected_party_order.reduced_party(&self.party)
            .map_err(|error| format!("invalid selected party order: {error:?}"))?;
        self.party = party;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> FireRedGame {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.party = ["CHARMANDER", "SQUIRTLE", "BULBASAUR", "PIKACHU", "PIDGEY", "MEOWTH"]
            .into_iter().map(|species| Mon::new(&g.pokedex, species, 50, &["TACKLE"])).collect();
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::battle::StatusCondition::Poison);
        g.party[1].moves[0].1 = 1;
        g.party[3].held_item = Some("LEFTOVERS".into());
        g.party[2].mail = Some(firered_data::pokedex::MonMail {
            words: vec!["HELLO".into(), "POKéMON".into()],
            native_word_hints: Some([Some(0), Some(1), None, None, None, None, None, None, None]),
            author: Some("FOREIGN".into()),
        });
        g.party[4].is_egg = true;
        g.party[5].hp = 0;
        g
    }

    fn ordinary_party(count: usize) -> FireRedGame {
        let mut g=fixture();g.party.truncate(count);
        g.enter_map("PalletTown_PlayersHouse_1F",4,8);
        let mut menu=g.new_start_menu();menu.state=crate::battle::MenuState::Party;
        g.menu=Some(menu);g
    }

    fn tap(g:&mut FireRedGame,key:GbButton) {
        let mut input=InputState::new();input.press(key);g.update(&input);
        input.begin_frame();input.release(key);g.update(&input);
    }

    #[test]
    fn ordinary_party_up_wraps_through_physical_cancel_for_all_six_counts() {
        for count in 1..=6 {
            let mut g=ordinary_party(count);
            tap(&mut g,GbButton::Up);assert_eq!(g.menu.as_ref().unwrap().party_cursor,7,"count {count}");
            tap(&mut g,GbButton::Up);assert_eq!(g.menu.as_ref().unwrap().party_cursor,count-1);
            tap(&mut g,GbButton::Down);assert_eq!(g.menu.as_ref().unwrap().party_cursor,7);
            tap(&mut g,GbButton::Down);assert_eq!(g.menu.as_ref().unwrap().party_cursor,0);
        }
    }

    #[test]
    fn ordinary_party_start_is_ignored_and_a_on_cancel_closes_without_changing_party() {
        let mut g=ordinary_party(6);let before=g.party.clone();
        tap(&mut g,GbButton::Start);assert!(g.menu.as_ref().unwrap().owned_party_fade_ready());
        tap(&mut g,GbButton::Up);assert_eq!(g.menu.as_ref().unwrap().party_cursor,7);
        tap(&mut g,GbButton::A);assert!(!g.menu.as_ref().unwrap().owned_party_fade_ready());
        assert_eq!(g.party,before);
    }

    #[test]
    fn ordinary_party_horizontal_route_remembers_last_right_column_slot() {
        let mut g=ordinary_party(6);
        for key in [GbButton::Right,GbButton::Down,GbButton::Down,GbButton::Left] {tap(&mut g,key);}
        assert_eq!(g.menu.as_ref().unwrap().party_cursor,0);
        tap(&mut g,GbButton::Right);assert_eq!(g.menu.as_ref().unwrap().party_cursor,3);
    }

    fn special(g: &mut FireRedGame, name: &str) {
        let mut run = ScriptRun {
            ram: Default::default(), engine: ScriptEngine::Legacy,
            label: "SevenIsland_House_Room1_EventScript_OldWoman".into(),
            owner: None, frames: Vec::new(), last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0,
        };
        assert!(matches!(g.execute_script_statement(&mut run, "special", &[name], None, &|_| false), ScriptFlow::Continue));
    }

    #[test]
    fn original_party_specials_restore_full_party_without_healing_or_consuming_bank() {
        let mut g = fixture();
        let full = g.party.clone();
        g.vars.set("VAR_RESULT", 0xABCD);
        special(&mut g, "SavePlayerParty");
        for slot in [2, 0, 3] {
            g.selected_party_order.enter(&g.party, slot).unwrap();
        }
        special(&mut g, "ReducePlayerPartyToThree");
        assert_eq!(g.party, vec![full[2].clone(), full[0].clone(), full[3].clone()]);
        g.party[0].hp = 0;
        g.party[1].status = None;
        for _ in 0..2 {
            special(&mut g, "LoadPlayerParty");
            assert_eq!(g.party, full);
            assert_eq!(g.selected_party_order.native_indices(), [3, 1, 4], "Load does not clear the chosen order");
        }
        assert_eq!(g.vars.get("VAR_RESULT"), 0xABCD, "none of these C functions assigns VAR_RESULT");
        assert!(!firered_data::object_scripts::is_runnable("SevenIsland_House_Room1_EventScript_OldWoman"), "no admission before real selection and name buffering exist");
    }

    #[test]
    fn ordinary_save_updates_party_bank_and_cold_continue_clears_only_ewram_order() {
        let mut g = fixture();
        let expected = serde_json::to_value(&g.party).unwrap();
        g.save_player_party_to_bank();
        g.party[0].hp = 2;
        let path = std::env::temp_dir().join(format!("firered-party-bank-{}.json", std::process::id()));
        g.save_to_file(&path).unwrap();
        assert_eq!(g.saved_player_party, g.party);
        let mut cold = FireRedGame::load_from_file(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(cold.selected_party_order.native_indices(), [0; 3]);
        cold.party.clear();
        cold.load_player_party_from_bank();
        let restored = serde_json::to_value(&cold.party).unwrap();
        assert_ne!(restored, expected, "ordinary SAVE captured the current HP=2");
        assert_eq!(restored, serde_json::to_value(&g.party).unwrap());
    }

    #[test]
    fn original_house_comment_on_all_three_outcomes_restores_party_then_releases() {
        for outcome in 1..=3 {
            let mut g = fixture();
            let full = g.party.clone();
            g.save_player_party_to_bank();
            g.selected_party_order.enter(&g.party, 1).unwrap();
            g.reduce_player_party_to_three().unwrap();
            let map = "SevenIsland_House_Room1";
            g.enter_map(map, 4, 2);
            g.vars.set("VAR_MAP_SCENE_SEVEN_ISLAND_HOUSE_ROOM1", outcome);
            assert!(g.run_map_script_now(map, "on_transition"));
            let mut input = InputState::new();
            let mut completed = false;
            for frame in 0..12000 {
                input.begin_frame();
                if frame % 16 == 0 { input.press(GbButton::A); }
                else { input.release(GbButton::A); }
                g.update(&input);
                if g.vars.get("VAR_MAP_SCENE_SEVEN_ISLAND_HOUSE_ROOM1") == 0
                    && g.script_run.is_none() && !g.script_lock && !g.script_lock_all {
                    completed = true;
                    break;
                }
            }
            assert!(completed, "outcome {outcome} original comment/release did not finish");
            assert_eq!(g.party, full, "outcome {outcome} restores full party without healing");
        }
    }
}
