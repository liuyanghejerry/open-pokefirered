//! Original shop questionnaire -> type14 Easy Chat -> original clerk script.
//!
//! Source: field_control_avatar.c:GetInteractedMetatileScript,
//! easy_chat_2.c:ShowEasyChatScreen/CompareQuestionnaireResponseWithPassphrase,
//! and data/scripts/questionnaire.inc (BPRE revision0).
use super::*;

impl FireRedGame {
    /// GetInteractedMetatileScript returns this original root for every paper
    /// with MB_QUESTIONNAIRE, regardless of the Mart's map or clerk position.
    pub(super) fn try_questionnaire_paper(&mut self, x: i32, y: i32) -> bool {
        self.map.behavior_at(x, y) == 0x8f
            && self.start_object_script("EventScript_Questionnaire", None)
    }

    pub(super) fn open_questionnaire_chat(&mut self) {
        let words = self.mystery_gift.get_or_insert_with(
            firered_data::mystery_gift_native::MysteryGiftSave876::cleared).questionnaire_words();
        let mut fields = [0xffff; 9];
        fields[..4].copy_from_slice(&words);
        self.profile_chat = Some(crate::easy_chat::EasyChat::new(
            &self.dex_seen, self.has_flag("FLAG_SYS_GAME_CLEAR"), self.national_dex_enabled())
            .with_native_words(&fields)
            .with_template(crate::easy_chat::Template::Questionnaire)
            .with_frame_type(self.frame_type));
    }

    /// CommitECWords writes only the questionnaire's native four-word array;
    /// the profile destination and trainer-card flag belong exclusively to0.
    pub(super) fn questionnaire_chat_callback(&mut self, chat: crate::easy_chat::EasyChat, keep: bool) {
        if chat.has_copied_words() {
            let fields = chat.committed_native_words();
            self.mystery_gift.get_or_insert_with(
                firered_data::mystery_gift_native::MysteryGiftSave876::cleared)
                .set_questionnaire_words(std::array::from_fn(|i|fields[i]));
        }
        if keep { self.profile_chat = Some(chat); }
        else {
            self.vars.set("VAR_RESULT", u16::from(chat.wrote));
            // Task_RunEasyChat compares ecWordBuffer even when Cancel did not
            // copy it. The original questionnaire script chooses the branch.
            self.vars.set("VAR_0x8004", u16::from(
                chat.edited_native_words()[..4] != [0x0209, 0x140b, 0x1030, 0x102a]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::easy_chat::Stage;

    const PHRASE: [u16; 4] = [0x0209, 0x140b, 0x1030, 0x102a];

    fn idle(g: &mut FireRedGame, frames: usize) {
        for _ in 0..frames { g.update(&InputState::from_explicit_channels(0, 0, 0)); }
    }
    fn key(g: &mut FireRedGame, button: GbButton) {
        g.update(&InputState::from_explicit_channels(button.bit_mask(), 0, button.bit_mask()));
        idle(g, 1);
    }
    fn fixture(map: &str) -> FireRedGame {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
        g.player_name = "LEAF".into(); g.rival_name = "BLUE".into(); g.text_speed = 0;
        g.set_flag("FLAG_SYS_POKEMON_GET");
        // Viridian's original OnLoad hides the paper before Oak's parcel is
        // delivered; its scene0 also starts that delivery. Enter only after
        // the real post-parcel/Pokedex conditions, before its OnLoad runs.
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2);
        g.easy_chat_profile = vec!["I CHOOSE YOU".into(); 4];
        g.easy_chat_profile_native_hints = Some([Some(0x0200); 4]);
        g.enter_map(map, 1, 5);
        paper_position(&mut g);
        g
    }
    fn paper_position(g: &mut FireRedGame) {
        // Fresh field bootstrap/fade owns input before ordinary exploration.
        idle(g, 120);
        let paper = (0..g.map.map_height() as i32).find_map(|y|
            (0..g.map.map_width() as i32).find_map(|x|
                (g.map.behavior_at(x, y) == 0x8f && !g.map.is_blocked(x, y + 1)).then_some((x, y))));
        let (x,y) = paper.expect("original Mart layout contains the MB_QUESTIONNAIRE paper");
        g.teleport(x, y + 1);
        key(g, GbButton::Up);
        idle(g, 16);
        assert_eq!(g.actor.facing(), Direction::Up, "actual field input faces the original paper");
    }
    fn prompt(g: &mut FireRedGame) {
        // Returning from the screen may restore a different facing. A second
        // interaction must face the paper again, after the field callback.
        idle(g, 120);
        key(g, GbButton::Up);
        idle(g, 16);
        assert_eq!(g.actor.facing(), Direction::Up);
        key(g, GbButton::A);
        for _ in 0..600 {
            if g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice()) { return; }
            if g.dialogue.is_some() { key(g, GbButton::A); } else { idle(g, 1); }
        }
        panic!("MB_QUESTIONNAIRE must start the original YES/NO prompt: {}", g.debug_server_state());
    }
    fn open(g: &mut FireRedGame) {
        prompt(g);
        key(g, GbButton::A); // YES
        for _ in 0..2048 {
            if g.profile_chat.as_ref().is_some_and(|c|c.ready_for_input()) {
                let c = g.profile_chat.as_ref().unwrap();
                assert_eq!(c.debug_snapshot()["template"], 14, "questionnaire is not the profile template");
                assert_eq!(c.count, 4);
                assert_eq!(c.stage, Stage::Field);
                return;
            }
            idle(g, 1);
        }
        panic!("original Common_ShowEasyChatScreen must open type14: {}", g.debug_server_state());
    }
    fn chat_key(g: &mut FireRedGame, b: GbButton) {
        assert!(g.profile_chat.as_ref().is_some_and(|c|c.ready_for_input()));
        key(g, b);
        for _ in 0..4096 {
            if g.profile_chat.as_ref().is_none_or(|c|c.ready_for_input()) { return; }
            idle(g, 1);
        }
        panic!("original Easy Chat command did not finish: {}", g.debug_server_state());
    }
    fn pick(g: &mut FireRedGame, field: usize, id: u16) {
        let (row,col) = ((field / 2) as i32,(field % 2) as i32);
        while g.profile_chat.as_ref().unwrap().main_row != row {
            let b=if g.profile_chat.as_ref().unwrap().main_row > row {GbButton::Up}else{GbButton::Down};chat_key(g,b);
        }
        while g.profile_chat.as_ref().unwrap().main_col != col {
            let b=if g.profile_chat.as_ref().unwrap().main_col > col {GbButton::Left}else{GbButton::Right};chat_key(g,b);
        }
        chat_key(g, GbButton::A);
        let position = g.profile_chat.as_ref().unwrap().groups.iter().position(|&group|group==usize::from(id>>9)).unwrap();
        for _ in 0..position/2 { chat_key(g, GbButton::Down); }
        if position%2 != 0 { chat_key(g, GbButton::Right); }
        chat_key(g, GbButton::A);
        let word = firered_data::easy_chat::WordDb::shared().word(id).unwrap();
        let position = g.profile_chat.as_ref().unwrap().words.iter().position(|s|s==word).unwrap();
        for _ in 0..position/2 { chat_key(g, GbButton::Down); }
        if position%2 != 0 { chat_key(g, GbButton::Right); }
        assert_eq!(g.profile_chat.as_ref().unwrap().selected_native_word(), Some(id), "choose native word identity");
        chat_key(g, GbButton::A);
        assert_eq!(g.profile_chat.as_ref().unwrap().stage, Stage::Field);
    }
    fn answer(g: &mut FireRedGame, words: [u16;4]) {
        for (field,id) in words.into_iter().enumerate() { pick(g, field, id); }
        assert_eq!(&g.profile_chat.as_ref().unwrap().edited_native_words()[..4], &words);
    }
    fn finish(g: &mut FireRedGame) -> Vec<String> {
        let mut said=Vec::new();
        for frame in 0..4000 {
            if let Some(d)=g.dialogue.as_ref() { let s=d.text();if !said.contains(&s){said.push(s);} }
            if g.profile_chat.is_none() && g.script_run.is_none() && g.dialogue.is_none()
                && !g.script_lock && !g.script_lock_all {return said;}
            if g.dialogue.is_some() || frame%2==0 {key(g,GbButton::A);}else{idle(g,1);}
        }
        panic!("original questionnaire must release: {}",g.debug_server_state());
    }
    fn unchanged_profile(g: &FireRedGame) {
        assert_eq!(g.easy_chat_profile,vec!["I CHOOSE YOU".to_string();4]);
        assert_eq!(g.easy_chat_profile_native_hints,Some([Some(0x0200);4]));
        assert!(!g.has_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE"));
        assert!(g.script_gaps.is_empty(),"complete original script closure: {:?}",g.script_gaps);
    }

    #[test]
    fn questionnaire_paper_decline_does_not_edit_profile_or_enable_gift() {
        let mut g=fixture("ViridianCity_Mart");prompt(&mut g);
        key(&mut g,GbButton::Down);key(&mut g,GbButton::A);finish(&mut g);
        assert!(g.profile_chat.is_none());assert!(!g.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));unchanged_profile(&g);
    }
    #[test]
    fn questionnaire_partial_cancel_keeps_original_words_and_profile() {
        let mut g=fixture("ViridianCity_Mart");open(&mut g);pick(&mut g,0,PHRASE[0]);
        chat_key(&mut g,GbButton::B);chat_key(&mut g,GbButton::Up);chat_key(&mut g,GbButton::A);finish(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"),0);assert!(!g.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));unchanged_profile(&g);
        open(&mut g);assert_eq!(&g.profile_chat.as_ref().unwrap().edited_native_words()[..4],&[0xffff;4]);
    }
    #[test]
    fn questionnaire_wrong_phrase_uses_original_thanks_without_editing_profile() {
        let mut g=fixture("PewterCity_Mart");open(&mut g);answer(&mut g,[0x0209;4]);
        chat_key(&mut g,GbButton::Start);chat_key(&mut g,GbButton::A);let said=finish(&mut g);
        assert!(said.iter().any(|s|s.contains("Thank you for taking the time")),"{said:?}");
        assert_eq!(g.vars.get("VAR_0x8008"),3,"original Pewter clerk local id");
        assert!(!g.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));unchanged_profile(&g);
        open(&mut g);assert_eq!(&g.profile_chat.as_ref().unwrap().edited_native_words()[..4],&[0x0209;4]);
    }
    #[test]
    fn questionnaire_native_phrase_enables_gift_and_survives_save_reload() {
        let mut g=fixture("ViridianCity_Mart");open(&mut g);answer(&mut g,PHRASE);
        chat_key(&mut g,GbButton::Start);chat_key(&mut g,GbButton::A);let said=finish(&mut g);
        assert!(said.iter().any(|s|s.contains("You know those words?")),"{said:?}");
        assert!(said.iter().any(|s|s.contains("Once you save your game")),"{said:?}");
        assert!(g.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));assert_eq!(g.vars.get("VAR_0x8008"),1);unchanged_profile(&g);
        let saved=g.to_save();let mut loaded=FireRedGame::new("PalletTown").unwrap();loaded.load_save(&saved);
        assert!(loaded.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));unchanged_profile(&loaded);
        paper_position(&mut loaded);open(&mut loaded);
        assert_eq!(&loaded.profile_chat.as_ref().unwrap().edited_native_words()[..4],&PHRASE);
    }
    #[test]
    fn questionnaire_original_cancel_compares_edited_buffer_before_saved_result() {
        // Original Task_RunEasyChat compares the edited buffer even on Cancel;
        // questionnaire.inc checks VAR8004 before VAR_RESULT. No invented guard.
        let mut g=fixture("ViridianCity_Mart");open(&mut g);answer(&mut g,PHRASE);
        chat_key(&mut g,GbButton::B);chat_key(&mut g,GbButton::Up);chat_key(&mut g,GbButton::A);finish(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"),0);assert!(g.has_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED"));unchanged_profile(&g);
        open(&mut g);assert_eq!(&g.profile_chat.as_ref().unwrap().edited_native_words()[..4],&[0xffff;4]);
    }
}
