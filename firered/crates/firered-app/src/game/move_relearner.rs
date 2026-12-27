use super::*;

pub(super) mod native;

impl FireRedGame {
    /// Compatibility interaction for handwritten content. The original
    /// TeachMoveRelearnerMove special is owned by `native`.
    pub(super) fn maniac_choose(&mut self, mon: usize, row: usize) -> Option<String> {        // The list's trailing CANCEL row (`MoveRelearnerMenuHandleInput`'s
        // `selectedIndex == 0xFE`): the player gives up
        // (`gText_GiveUpTryingToTeachNewMove`) and the maniac asks which
        // POKéMON again.
        if row >= self.maniac.list.len() {
            let name = self
                .party
                .get(mon)
                .map(|m| m.display_name().to_string())
                .unwrap_or_default();
            self.maniac.pick = None;
            self.menu = None;
            self.pending_party_pick = Some(crate::battle::PartyPick::MoveManiac);
            self.dialogue = Some(Dialogue::new(&format!(
                "Give up trying to teach a new\nmove to {name}?"
            )));
            return None;
        }
        let Some(mv) = self.maniac.list.get(row).cloned() else {
            return None;
        };
        // `MoveRelearnerMenuHandleInput` asks "Teach {MOVE}?" first
        // (`MENU_STATE_PRINT_TEACH_MOVE_PROMPT`).
        self.maniac.pending = Some((mon, mv));
        self.maniac_teach_ask();
        None
    }

    /// "Teach {MOVE}?" (`gText_TeachMoveQues`): the box rides over the list
    /// (the dialogue owns input while it is up, so the list just waits).
    pub(super) fn maniac_teach_ask(&mut self) {
        let Some((_, mv)) = self.maniac.pending.clone() else {
            return;
        };
        self.pending_choice = Some(ChoiceAction::ManiacTeach);
        self.dialogue = Some(Dialogue::with_choice(
            &format!("Teach {move}?", move = crate::battle::move_label(&mv)),
            &["YES", "NO"],
        ));
    }

    /// The answer to "Teach {MOVE}?": a mon with room learns it straight away
    /// (`GiveMoveToMon` succeeds → `gText_MonLearnedMove`), a full one gets the
    /// "…can't learn more than four moves" prompt instead.
    pub(super) fn maniac_teach(&mut self, yes: bool) {
        if !yes {
            self.maniac_back_to_list();
            return;
        }
        let Some((mon, mv)) = self.maniac.pending.clone() else {
            return;
        };
        let has_room = self.party.get(mon).map(|m| m.moves.len() < 4).unwrap_or(false);
        if !has_room {
            self.maniac_delete_ask();
            return;
        }
        let pp = self.pokedex.move_(&mv).map(|m| m.pp).unwrap_or(10);
        let name = match self.party.get_mut(mon) {
            Some(m) => {
                m.moves.push((mv.clone(), pp));
                m.display_name().to_string()
            }
            None => return,
        };
        self.maniac.pending = None;
        let text = format!(
            "{name} learned\\n{move}.",
            move = crate::battle::move_label(&mv)
        );
        self.maniac_finish(mon, mv, text);
    }

    /// "{MON} is trying to learn {MOVE}. But … can't learn more than four
    /// moves. Delete an older move to make room for {MOVE}?"
    /// (`gText_MonIsTryingToLearnMove`).
    pub(super) fn maniac_delete_ask(&mut self) {
        let Some((mon, mv)) = self.maniac.pending.clone() else {
            return;
        };
        let name = self
            .party
            .get(mon)
            .map(|m| m.display_name().to_string())
            .unwrap_or_default();
        self.pending_choice = Some(ChoiceAction::ManiacDelete);
        self.dialogue = Some(Dialogue::with_choice(
            &format!(
                "{name} is trying to learn\\n{move}.\\pBut {name} can't learn more\\nthan four moves.\\pDelete an older move to make\\nroom for {move}?",
                move = crate::battle::move_label(&mv)
            ),
            &["YES", "NO"],
        ));
    }

    /// …and its answer: YES prints "Which move should be forgotten?" and opens
    /// the summary's forget page (`MENU_STATE_PRINT_WHICH_MOVE_PROMPT` →
    /// `SHOW_MOVE_SUMMARY_SCREEN`), NO asks "Stop learning {MOVE}?".
    pub(super) fn maniac_delete(&mut self, yes: bool) {
        if yes {
            self.maniac.pending_summary = true;
            self.dialogue = Some(Dialogue::new("Which move should be forgotten?"));
        } else {
            let Some((_, mv)) = self.maniac.pending.clone() else {
                return;
            };
            self.pending_choice = Some(ChoiceAction::ManiacStop);
            self.dialogue = Some(Dialogue::with_choice(
                &format!("Stop learning {move}?", move = crate::battle::move_label(&mv)),
                &["YES", "NO"],
            ));
        }
    }

    /// "Stop learning {MOVE}?" (`gText_StopLearningMove`): YES drops the whole
    /// attempt and returns to the list (`MENU_STATE_CHOOSE_SETUP_STATE`), NO
    /// goes back to the delete prompt.
    pub(super) fn maniac_stop(&mut self, yes: bool) {
        if yes {
            self.maniac_back_to_list();
        } else {
            self.maniac_delete_ask();
        }
    }

    /// The summary's forget page for the move being taught
    /// (`MENU_STATE_SHOW_MOVE_SUMMARY_SCREEN`).
    pub(super) fn open_maniac_summary(&mut self) {
        let Some((mon, mv)) = self.maniac.pending.clone() else {
            return;
        };
        if !self.retire_field_message_for_menu("move relearner summary initialization") {return;}
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = self.menu.as_mut() {
            menu.party_cursor = mon;
            menu.move_select = Some(crate::battle::MoveSelect {
                target: mon,
                name: mv,
                item: None,
                purpose: crate::battle::MovePurpose::Learn,
            });
            menu.summary_move_refresh=0;menu.summary_detail_row=None;menu.summary_hm_warning=0;
            menu.summary_cursor_row = 0;
            menu.summary_page = crate::summary::Page::MovesInfo;
            menu.state = crate::battle::MenuState::Summary;
            menu.begin_move_selection(false);
        }
    }

    /// SETUP_BATTLE_MODE retains ListMenu's scroll and visible row. Summary
    /// returns also retain the same position, as ListMenuGetScrollAndRow does.
    pub(super) fn maniac_back_to_list(&mut self) {
        let list = self.maniac.list.clone();
        let mon = self.maniac.pick;
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = self.menu.as_mut() {
            menu.state = crate::battle::MenuState::MoveChoice;
            menu.move_choice_list = list;
            menu.move_choice_mon = mon;
            menu.sub_cursor = usize::from(menu.move_choice_position.scroll + menu.move_choice_position.row);
        }
        self.maniac.pending = None;
    }

    /// The learn's own tail: the message, then the script's mushroom payment.
    pub(super) fn maniac_finish(&mut self, mon: usize, mv: String, text: String) {
        self.maniac.learned = Some((mon, mv));
        self.maniac.pending = None;
        self.menu = None;
        let both = self.bag.count("BIG_MUSHROOM") >= 1
            && self.bag.count("TINY_MUSHROOM") >= 2;
        if both {
            self.pending_choice = Some(ChoiceAction::MoveManiacPay);
            self.dialogue = Some(Dialogue::with_choice(
                &format!(
                    "{text}\\pThen, I'll need a MUSHROOM or two.\\nWhat are you going to give me?"
                ),
                &["2 TINYMUSHROOMS", "1 BIG MUSHROOM"],
            ));
        } else {
            let follow = if self.bag.count("BIG_MUSHROOM") >= 1 {
                self.bag.take("BIG_MUSHROOM");
                r"\p{PLAYER} handed over one\nBIG MUSHROOM in exchange."
            } else {
                self.bag.take("TINY_MUSHROOM");
                self.bag.take("TINY_MUSHROOM");
                r"\p{PLAYER} handed over two\nTINYMUSHROOMS in exchange."
            };
            let name = self.player_name.clone();
            let full = format!("{text}{follow}").replace("{PLAYER}", &name);
            self.dialogue = Some(Dialogue::new(&full));
        }
    }

    /// Summary's answer: a slot overwrites that move; backing out returns to
    /// the retained list behind "Stop learning {MOVE}?".
    pub(super) fn maniac_learn(&mut self, mon: usize, slot: Option<usize>) {
        let Some((_, mv)) = self.maniac.pending.take() else {
            return;
        };
        let Some(slot) = slot else {
            // Native MENU_STATE_TRY_OVERWRITE_MOVE sends slot 4 to
            // MENU_STATE_PRINT_STOP_TEACHING, allowing the player to leave.
            self.maniac_back_to_list();
            self.maniac.pending = Some((mon, mv));
            self.maniac.pending_summary = false;
            self.maniac_delete(false);
            return;
        };
        let Some(menu) = self.menu.as_mut() else { return };
        let Some(mon_ref) = self.party.get_mut(mon) else {
            return;
        };
        let pp = self.pokedex.move_(&mv).map(|m| m.pp).unwrap_or(10);
        let old = mon_ref
            .moves
            .get(slot)
            .map(|(n, _)| n.clone())
            .unwrap_or_default();
        if slot >= mon_ref.moves.len() {
            mon_ref.moves.push((mv.clone(), pp));
        } else {
            mon_ref.moves[slot] = (mv.clone(), pp);
            mon_ref.pp_ups[slot] = 0;
        }
        let name = mon_ref.display_name().to_string();
        // `gText_1_2_and_Poof` then `gText_MonForgotOldMoveAndMonLearnedNewMove`
        // ("{MON} forgot {OLD}.\pAnd…\p{MON}\nlearned {NEW}."); the ROM's own
        // {PAUSE} and {PLAY_SE} beats are not modelled.
        let text = format!(
            "1, 2, and ‥ ‥ ‥ Poof!\\p{name} forgot {old}.\\pAnd…\\p{name}\\nlearned {mv}."
        );
        let _ = menu;
        self.maniac_finish(mon, mv, text);
    }

    /// The mushroom payment (`HAS_BOTH_MUSHROOMS` → the multichoice, else
    /// whatever the player holds), then the script's handed-over text.
    pub(super) fn move_maniac_pay(&mut self, pick: Option<usize>) {
        let Some((_, mv)) = self.maniac.learned.clone() else {
            return;
        };
        let big = self.bag.count("BIG_MUSHROOM") >= 1;
        let tiny = self.bag.count("TINY_MUSHROOM") >= 2;
        let text = match pick {
            // `sMultichoiceList_Mushrooms`: row 0 = "2 TINYMUSHROOMS",
            // row 1 = "1 BIG MUSHROOM".
            Some(0) if tiny => {
                self.bag.take("TINY_MUSHROOM");
                self.bag.take("TINY_MUSHROOM");
                "{PLAYER} handed over two\\nTINYMUSHROOMS in exchange."
            }
            Some(1) if big => {
                self.bag.take("BIG_MUSHROOM");
                "{PLAYER} handed over one\\nBIG MUSHROOM in exchange."
            }
            // Backing out of the multichoice: the script's CANCEL branch
            // keeps the mushroom and ends the visit.
            _ => {
                self.dialogue = Some(Dialogue::new(
                    "If your POKéMON need to learn a\\nmove, I need a MUSHROOM or two.",
                ));
                return;
            }
        };
        let _ = mv;
        let name = self.player_name.clone();
        self.dialogue = Some(Dialogue::new(&text.replace("{PLAYER}", &name)));
    }

}
