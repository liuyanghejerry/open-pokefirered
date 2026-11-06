use super::*;

impl FireRedGame {
    /// [`Self::say_branch_line`] with the script's `bufferitemname`/`bufferstring`
    /// slots filled: a few rows carry the decomp's own `{STR_VAR_1}` /
    /// `{STR_VAR_2}` placeholders (`…_Text_DrinkCanPoppedOut` "A can of
    /// {STR_VAR_1} popped out!", `Text_ReceivedItemFromLittleGirl`), and the
    /// caller knows what the script buffered.
    /// DAISY's mood line while the massage is on cooldown
    /// (`…_RateMonFriendship`, scripts.inc:78-90): she asks to see the lead
    /// and rates its friendship — the same four tiers the ROM uses.
    /// A record keeper measures the member the player picks
    /// (`Route12_FishingHouse/scripts.inc:30-53` for the MAGIKARP,
    /// `SixIsland_WaterPath_House1/scripts.inc:3-31` for the HERACROSS): the
    /// greeting goes up with the party menu, `CompareMonSize` answers, and
    /// the script's own four-way branch follows — including its guard that a
    /// "no bigger than the record" result is a *new* record while
    /// `FLAG_GOT_RECORD_SETTING_*` is still clear.
    pub(super) fn size_record_talk(&mut self, hera: bool, mon: usize) {
        self.menu = None;
        // `copyvar VAR_RESULT, VAR_0x8004` + `goto_if_ge VAR_RESULT,
        // PARTY_SIZE, …_CancelShowMon`: backing out says nothing.
        if mon == usize::MAX {
            return;
        }
        let keeper = if hera {
            firered_data::size_record::HERACROSS_KEEPER
        } else {
            firered_data::size_record::MAGIKARP_KEEPER
        };
        let flag = if hera {
            "got_nest_ball_from_water_path_house_1"
        } else {
            "got_record_setting_magikarp"
        };
        let reward_no_room = if hera {
            "SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall"
        } else {
            "Route12_FishingHouse_EventScript_NoRoomForNetBall"
        };
        let Some(member) = self.party.get(mon).cloned() else {
            return;
        };
        let record = self.vars.get(keeper.record_var);
        let (mut verdict, stored, new_text, old_text) =
            firered_data::size_record::compare(keeper, &member, record);
        // `…_NotRecordMagikarp` / `…_ShownSmallHeracross` fall through to the
        // new-record branch while the keeper has never written a record.
        if !self.story_flags.iter().any(|f| f == flag) {
            if matches!(
                verdict,
                firered_data::size_record::Verdict::Smaller
                    | firered_data::size_record::Verdict::Tie
            ) {
                verdict = firered_data::size_record::Verdict::NewRecord;
            }
        }
        // `specialvar VAR_RESULT, CompareMagikarpSize` / `CompareHeracrossSize`:
        // the port keeps the verdict in VAR_TEMP_1, the same numbering the
        // decomp's `goto_if_eq VAR_RESULT, N` chain uses.
        self.vars.set(
            "VAR_TEMP_1",
            match verdict {
                firered_data::size_record::Verdict::WrongMon => 1,
                firered_data::size_record::Verdict::Smaller => 2,
                firered_data::size_record::Verdict::NewRecord => 3,
                firered_data::size_record::Verdict::Tie => 4,
            },
        );
        let script = match (hera, verdict) {
            (_, firered_data::size_record::Verdict::WrongMon) => {
                if hera {
                    "SixIsland_WaterPath_House1_EventScript_ShownNonHeracross"
                } else {
                    "Route12_FishingHouse_EventScript_NotMagikarp"
                }
            }
            (false, firered_data::size_record::Verdict::Smaller) => {
                "Route12_FishingHouse_EventScript_NotRecordMagikarp"
            }
            (false, firered_data::size_record::Verdict::Tie) => {
                "Route12_FishingHouse_EventScript_TieRecordMagikarp"
            }
            (true, firered_data::size_record::Verdict::Smaller) => {
                "SixIsland_WaterPath_House1_EventScript_ShownSmallHeracross"
            }
            (true, firered_data::size_record::Verdict::Tie) => {
                "SixIsland_WaterPath_House1_EventScript_ShownTiedHeracross"
            }
            (false, firered_data::size_record::Verdict::NewRecord) => {
                "Route12_FishingHouse_EventScript_NewRecordMagikarp"
            }
            (true, firered_data::size_record::Verdict::NewRecord) => {
                "SixIsland_WaterPath_House1_EventScript_ShownBigHeracross"
            }
        };
        let is_record = verdict == firered_data::size_record::Verdict::NewRecord;
        if is_record {
            // `giveitem`'s own failure path: the record still counts, the
            // reward is what the pocket refused.
            let given = self.give_item_or(keeper.reward, 1, reward_no_room);
            self.vars.set(keeper.record_var, stored);
            self.story_flags.push(flag.into());
            if !given {
                return;
            }
            self.notice = Some(format!("Obtained the {}!", keeper.reward.replace('_', " ")));
        }
        // The two lines of a new record (`msgbox …TakeThis` + `giveitem` +
        // `msgbox …LookForwardToGreaterRecords`) ride one box.
        let after = if is_record {
            if hera {
                "\\pI want to see a much, much bigger\\nHERACROSS than that one.\\pOh, how I adore them, big\\nHERACROSS!"
            } else {
                "\\pI'll look forward to seeing greater\\nrecords from you!"
            }
        } else {
            ""
        };
        let line = self
            .branch_line(script)
            .map(|line| line.to_string())
            .unwrap_or_default();
        if line.is_empty() {
            return;
        }
        // `{STR_VAR_2}` is the monster that was just measured, `{STR_VAR_3}`
        // the record already on the books (`FormatMonSizeRecord`), and the
        // new-record scripts print their follow-up box right after.
        let text = format!(
            "{line}{after}",
            after = if is_record { after } else { "" },
        )
        .replace("{STR_VAR_2}", &new_text)
        .replace("{STR_VAR_3}", &old_text);
        self.dialogue = Some(Dialogue::with_names(
            &text,
            &self.player_name,
            &self.rival_name,
        ));
    }

    /// One of the club's eight members
    /// (`SaffronCity_PokemonTrainerFanClub/scripts.inc:96-330`): the script
    /// buffers the trainer it talks about (`Script_BufferFanClubTrainerName`,
    /// `VAR_0x8004` = the member id), then walks
    /// `VAR_MAP_SCENE_… == 0` → not a champion yet,
    /// `IsFanClubMemberFanOfPlayer` → a fan (one fan left = OnlyFan), else
    /// `GetNumFans… == 7` → the lone hold-out, else the "I was your fan
    /// before" line. This port runs the same steps and asks `story_text` for
    /// the line the script reaches; the two `specialvar`s land in `VAR_TEMP_1`
    /// (0/1: is this member a fan?) and `VAR_TEMP_2` (how many fans there
    /// are) so the rows can be keyed on them.
    pub(super) fn fan_club_member(&mut self, member: usize) {
        let counter = self.fan_counter();
        let scene = self.fan_club_scene();
        let is_fan = firered_data::fan_club::is_fan(counter, member);
        let fans = firered_data::fan_club::num_fans(counter);
        self.vars.set("VAR_TEMP_1", if is_fan { 1 } else { 0 });
        self.vars.set("VAR_TEMP_2", fans as u16);
        let name = firered_data::fan_club::member_name(member, &self.rival_name);
        let base = firered_data::fan_club::MEMBERS[member].script;
        let key = if scene == 0 {
            // `goto_if_eq VAR_MAP_SCENE_…, 0, …PlayerNotChampion`.
            Some("PlayerNotChampion")
        } else if is_fan {
            if fans == 1 {
                Some("OnlyFan")
            } else {
                Some("PlayersFan")
            }
        } else if fans == firered_data::fan_club::NUM_MEMBERS as u8 - 1 {
            Some("OnlyNonFan")
        } else {
            None
        };
        let script = match key {
            Some(suffix) => format!("{base}{suffix}"),
            // The "I was your fan before" box is in the member's own body.
            None => base.to_string(),
        };
        if !self.say_branch_line_buffers(&script, &[("STR_VAR_1", &name)]) {
            if let Some(text) = self
                .npcs
                .iter()
                .find(|n| n.script == script)
                .and_then(|n| n.text.clone())
            {
                self.dialogue = Some(Dialogue::with_names(
                    &text,
                    &self.player_name,
                    &self.rival_name,
                ));
            }
        }
    }

    /// `GetFacingSignpostType` (src/field_control_avatar.c:787-804) on the tile
    /// the player faces: the only thing that decides `MsgSetSignpost()`
    /// (`:509`), and with it whether the message box is the grey signpost
    /// plaque. `MB_SIGNPOST` is every town/route sign; the POKé CENTER and MART
    /// boards (and the Indigo Plateau pair) are read facing north only.
    pub(super) fn faced_signpost(&self) -> bool {
        const MB_SIGNPOST: u16 = 0x84;
        const MB_POKEMON_CENTER_SIGN: u16 = 0x87;
        const MB_POKEMART_SIGN: u16 = 0x88;
        const MB_INDIGO_PLATEAU_SIGN_1: u16 = 0x91;
        const MB_INDIGO_PLATEAU_SIGN_2: u16 = 0x92;
        let (tx, ty) = self.actor.tile();
        let (dx, dy) = match self.actor.facing() {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        match self.map.behavior_at(tx + dx, ty + dy) {
            MB_POKEMON_CENTER_SIGN | MB_POKEMART_SIGN => self.actor.facing() == Direction::Up,
            MB_INDIGO_PLATEAU_SIGN_1 | MB_INDIGO_PLATEAU_SIGN_2 | MB_SIGNPOST => true,
            _ => false,
        }
    }

    /// `GetFacingSignpostType` on the tile in front *as a table row*: the four
    /// behaviors that are sign boards (`MB_POKEMON_CENTER_SIGN`,
    /// `MB_POKEMART_SIGN`, the Indigo pair) and nothing else — what
    /// `TrySetUpWalkIntoSignpostScript` (src/field_control_avatar.c:745-785)
    /// reads when the player walks into one.
    pub(super) fn facing_signpost_row(
        &self,
    ) -> Option<&'static firered_data::metatile_texts::MetatileText> {
        let (tx, ty) = self.actor.tile();
        let (dx, dy) = match self.actor.facing() {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let row = firered_data::metatile_texts::for_behavior(
            self.map.behavior_at(tx + dx, ty + dy),
            self.actor.facing() == Direction::Up,
        )?;
        row.signpost.then_some(row)
    }

    pub(super) fn say_branch_line_buffers(&mut self, script: &str, buffers: &[(&str, &str)]) -> bool {
        // A branch line belongs to the NPC whose script it is, so it speaks in
        // that sprite's colour too.
        if let Some(gfx) = self
            .npcs
            .iter()
            .find(|n| n.script == script)
            .map(|n| n.sprite_name.clone())
        {
            self.speaker_color = self
                .text_color
                .unwrap_or_else(|| firered_data::npc_text_color(&gfx));
        }
        match self.branch_line(script) {
            Some(line) => {
                let mut text = line.to_string();
                for (name, value) in buffers {
                    text = text.replace(&format!("{{{name}}}"), value);
                }
                self.dialogue = Some(Dialogue::with_names(
                    &text,
                    &self.player_name,
                    &self.rival_name,
                ));
                true
            }
            None => false,
        }
    }

    /// Fuchsia's MOVE DELETER (`FuchsiaCity_House3_EventScript_MoveDeleter`):
    /// the greeting asks whether to make one POKéMON forget a move; YES opens
    /// the party page for its "which POKéMON?" step.
    pub(super) fn move_deleter_interact(&mut self) {
        self.pending_choice = Some(ChoiceAction::MoveDeleter);
        self.dialogue = Some(Dialogue::with_choice(
            "Uh…\nOh, yes, I'm the MOVE DELETER.\\pI can make POKéMON forget their\nmoves.\\pWould you like me to do that?",
            &["YES", "NO"],
        ));
    }

    /// Its answer: YES prints the script's "Which POKéMON should forget a
    /// move?" box (its own `msgbox` before `special ChoosePartyMon`), NO sees
    /// the player off.
    pub(super) fn move_deleter_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return;
        }
        self.pending_party_pick = Some(crate::battle::PartyPick::MoveDeleter);
        self.dialogue = Some(Dialogue::new(
            "Which POKéMON should forget a\nmove?",
        ));
    }

    /// "Which POKéMON should forget a move?" — the party page, from which
    /// [`Self::deleter_picked`] takes over.
    pub(super) fn open_move_deleter_party(&mut self) {
        self.open_party_pick(
            crate::battle::PartyPick::MoveDeleter,
            "",
        );
    }

    /// The serialized party/relearner/summary entry installs new window
    /// templates. Retire the completed field owner at that real menu boundary
    /// rather than letting an old display block the new menu's input.
    /// Active printer/task reset belongs to its actual callback lifecycle;
    /// this service neither invents ResetTasks nor enables ScriptContext.
    pub(super) fn retire_field_message_for_menu(&mut self, menu: &str) -> bool {
        let engine=self.script_run.as_ref().map(|run|run.engine)
            .or_else(||self.native_field_message_engine());
        if let Err(error)=self.native_retire_inactive_field_message_window() {
            self.script_field_engine_fault(engine,format!("{menu}: {error}"));
            return false;
        }
        self.dialogue=None;
        true
    }

    /// Remaining compatibility service pickers. Script ChoosePartyMon and
    /// ChooseMonForMoveRelearner use party_choose_game's field task and loader.
    pub(super) fn open_party_pick(&mut self, kind: crate::battle::PartyPick, message: &str) {
        if !self.retire_field_message_for_menu("party menu initialization") {return;}
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(m) = self.menu.as_mut() {
            m.state = crate::battle::MenuState::Party;
            m.party_pick = Some(kind);
            m.message = message.to_string();
            m.party_msg_ack = false;
            m.party_cursor = 0;
            m.reset_give_picker_cursor();
            // Compatibility loader still owns these callers' window setup
            // and input gate; migrated script pickers no longer enter here.
            m.begin_entry(crate::battle::EntryPage::Party);
            // Existing Load(Party,0) owns new menu window templates. The
            // completed field resource was retired before creating this owner.
        }
    }

    /// The chosen member: an EGG or a one-move mon is refused the way the
    /// script does; otherwise the summary opens in `PSS_MODE_FORGET_MOVE`.
    pub(super) fn deleter_picked(&mut self, mon: usize) -> Option<String> {
        if mon == usize::MAX {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return None;
        }
        let Some(m) = self.party.get(mon) else {
            self.menu = None;
            return None;
        };
        let species = m.species.clone();
        if m.is_egg {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(
                "What?\nNo EGG should know any moves.",
            ));
            return None;
        }
        if m.moves.len() <= 1 {
            self.menu = None;
            self.dialogue = Some(Dialogue::new(&format!(
                "{species} seems to know only one\nmove…"
            )));
            return None;
        }
        // WHICH MOVE: the script's own box first, then the summary's
        // picked-move page (no fifth slot); its answer comes back as
        // `DeleteMovePick` (`PSS_MODE_FORGET_MOVE`).
        self.menu = None;
        self.pending_deleter_move = Some(mon);
        self.dialogue = Some(Dialogue::new("Which move should be forgotten?"));
        None
    }

    /// The "Which move should be forgotten?" box closed: the summary opens in
    /// `PSS_MODE_FORGET_MOVE`.
    pub(super) fn open_deleter_summary(&mut self, mon: usize) {
        if !self.retire_field_message_for_menu("move deleter summary initialization") {return;}
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = self.menu.as_mut() {
            menu.party_cursor = mon;
            menu.move_ctx = None;
            menu.move_select = Some(crate::battle::MoveSelect {
                target: mon,
                name: String::new(),
                item: None,
                purpose: crate::battle::MovePurpose::Forget,
            });
            menu.summary_move_refresh=0;menu.summary_detail_row=None;menu.summary_hm_warning=0;
            menu.summary_cursor_row = 0;
            menu.summary_page = crate::summary::Page::MovesInfo;
            menu.state = crate::battle::MenuState::Summary;
            menu.begin_move_selection(false);
        }
    }

    /// The summary's answer: a slot asks for confirmation, backing out goes
    /// back to the party step.
    pub(super) fn deleter_answered(&mut self, slot: Option<usize>) -> Option<String> {
        // Handwritten content only. Original script callbacks are owned by
        // move_deleter and return through FieldCB_ContinueScriptHandleMusic.
        let Some(slot) = slot else {
            self.menu = None;
            self.open_move_deleter_party();
            return None;
        };
        let Some(menu) = self.menu.as_ref() else { return None };
        let mon = menu.party_cursor;
        self.menu = None;
        let Some(m) = self.party.get(mon) else {
            return None;
        };
        let name = m.moves.get(slot).map(|(n, _)| n.clone()).unwrap_or_default();
        self.pending_delete = Some((mon, slot));
        self.pending_choice = Some(ChoiceAction::MoveDeleterConfirm);
        self.dialogue = Some(Dialogue::with_choice(
            &format!(
                "Hm! {species}'s {move_name}?\nThat move should be forgotten?",
                species = m.display_name(),
                move_name = crate::battle::move_label(&name),
            ),
            &["YES", "NO"],
        ));
        None
    }

    /// The confirmation's answer: YES deletes the move (the fanfare line
    /// included), NO just sees the player off.
    pub(super) fn move_deleter_confirm_answer(&mut self, yes: bool) {
        let Some((mon, slot)) = self.pending_delete.take() else {
            return;
        };
        if !yes {
            self.dialogue = Some(Dialogue::new(
                "Come again if there are other\nmoves to be forgotten.",
            ));
            return;
        }
        let Some(m) = self.party.get_mut(mon) else { return };
        if slot >= m.moves.len() {
            return;
        }
        let (name, _) = m.remove_move_slot(slot).expect("checked move slot");
        if !m.known_moves.iter().any(|k| k == &name) {
            m.known_moves.push(name.clone());
        }
        let species = m.species.clone();
        self.dialogue = Some(Dialogue::new(&format!(
            "It worked to perfection!\\p{species} has forgotten\n{label} completely.",
            label = crate::battle::move_label(&name)
        )));
    }

    /// Lavender's NAME RATER (`LavenderTown_House2_EventScript_NameRater`):
    /// "Want me to rate the nicknames of your POKéMON?" → YES asks which one
    /// (the party page's own `ChoosePartyMon` step), NO sees the player off.
    pub(super) fn name_rater_interact(&mut self) {
        self.pending_choice = Some(ChoiceAction::NameRater);
        self.dialogue = Some(Dialogue::with_choice(
            "Hello, hello!\nI am the official NAME RATER!\\pWant me to rate the nicknames of\nyour POKéMON?",
            &["YES", "NO"],
        ));
    }

    /// Its answer: YES asks which one (the script's own `msgbox` before the
    /// party page's `ChoosePartyMon` step), NO sees the player off.
    pub(super) fn name_rater_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return;
        }
        self.pending_party_pick = Some(crate::battle::PartyPick::NameRater);
        self.dialogue = Some(Dialogue::new(
            "Which POKéMON's nickname should\nI critique?",
        ));
    }

    /// The party page's answer (`CheckCanRateMon`): backing out sees the
    /// player off, an EGG and a traded mon are refused outright, anything
    /// else gets the "would you like me to give it a nicer name?" ask.
    /// `Task_TryUseSoftboiledOnPartyMon` (src/fldeff_softboiled.c:36-63): the
    /// user gives up a fifth of its own max HP and the chosen member gets that
    /// much back (`Task_SoftboiledRestoreHealth` — the *user's* max HP is the
    /// amount). A fainted member, the user itself and a member already at full
    /// HP are refused (`gText_CantBeUsedOnPkmn`) and the page goes back to
    /// asking who gets it; a success leaves the page on its plain "Choose a
    /// POKéMON." line (`Task_FinishSoftboiled`).
    pub(super) fn softboiled_picked(&mut self, user: usize, recipient: usize) -> Option<String> {
        let give = self.party.get(user).map(|m| m.max_hp / 5).unwrap_or(0);
        let refuse = |game: &mut FireRedGame| {
            game.open_party_pick(
                crate::battle::PartyPick::FieldMoveSoftBoiled(user),
                firered_data::party_menu::USE_ON_WHICH_MON,
            );
            Some(firered_data::party_menu::CANT_BE_USED_ON_POKEMON.to_string())
        };
        let Some((target_hp, target_max)) = self
            .party
            .get(recipient)
            .map(|m| (m.hp, m.max_hp))
        else {
            return refuse(self);
        };
        if recipient == usize::MAX
            || user == recipient
            || target_hp == 0
            || target_hp == target_max
        {
            return refuse(self);
        }
        // The user pays first (`PartyMenuModifyHP(…, userPartyId, -1, maxHp/5)`,
        // whose loop stops at 0 HP — the gate above keeps it at 1 or more) …
        self.party[user].hp = self.party[user].hp.saturating_sub(give).max(1);
        // …then the member takes what fits under its own max HP, and the page
        // reports the amount it actually got (`tHP - tStartHP`).
        let healed = give.min(target_max - target_hp);
        self.party[recipient].hp += healed;
        self.sfx.play(firered_data::sfx::SE_USE_ITEM);
        let who = self.party[recipient].display_name().to_string();
        self.open_party_pick(
            crate::battle::PartyPick::FieldMoveSoftBoiled(user),
            firered_data::party_menu::choose_mon_message(self.party.len(), false),
        );
        Some(firered_data::party_menu::hp_restored_message(&who, healed))
    }

    pub(super) fn rater_picked(&mut self, mon: usize) -> Option<String> {
        self.menu = None;
        if mon == usize::MAX {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return None;
        }
        let Some(m) = self.party.get(mon) else {
            return None;
        };
        let name = m.display_name().to_string();
        if m.is_egg {
            self.dialogue = Some(Dialogue::new("Now, now.\nThat is merely an EGG!"));
            return None;
        }
        // IsMonOTIDNotPlayers / IsMonOTNameNotPlayers: the OT word and name
        // are what the script compares, not the traded flag.
        if m.ot_id != self.trainer_id || m.ot_name != self.player_name {
            self.dialogue = Some(Dialogue::new(&format!(
                "{name}, is it?\\nThat is a truly impeccable name!\\pTake good care of {name}!"
            )));
            return None;
        }
        self.pending_choice = Some(ChoiceAction::NameRaterRename(mon));
        self.dialogue = Some(Dialogue::with_choice(
            &format!(
                "{name}, is it?\\nThat is a decent nickname!\\pBut, would you like me to give it\\na nicer name?\\pHow about it?"
            ),
            &["YES", "NO"],
        ));
        None
    }

    /// The "nicer name?" answer: YES opens the nickname keyboard
    /// (`ChangePokemonNickname`), NO sees the player off.
    pub(super) fn name_rater_rename_answer(&mut self, mon: usize, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("I see.\nDo come visit again."));
            return;
        }
        let current = self
            .party
            .get(mon)
            .map(|m| m.display_name().to_string())
            .unwrap_or_default();
        self.nickname_target = Some((mon, current.clone()));
        self.name_entry = self.party.get(mon).map(NameEntry::new_mon_nickname);
    }

    /// Two Island's MOVE MANIAC (`TwoIsland_House_EventScript_MoveManiac`):
    /// the first-visit intro and the mushroom check, then YES/NO, the party
    /// page's own "which POKéMON needs tutoring?" step and the relearnable
    /// move list.
    pub(super) fn move_maniac_interact(&mut self) {
        let first = !self.story_flags.iter().any(|f| f == "move_maniac_met");
        if first {
            self.story_flags.push("move_maniac_met".into());
        }
        let big = self.bag.count("BIG_MUSHROOM") >= 1;
        let tiny = self.bag.count("TINY_MUSHROOM") >= 2;
        const INTRO: &str = "I'm the POKéMON MOVE MANIAC.\\pI know every single move that\\nPOKéMON learn growing up.\\pI'm also a mushroom maniac.\\pBring me two TINYMUSHROOMS,\\nor one BIG MUSHROOM.\\pIf you do that for me, I'll teach\\na move to one POKéMON.";
        const NEED: &str = "If your POKéMON need to learn a\\nmove, I need a MUSHROOM or two.";
        const ASK: &str = "Sniff, sniff…\\nHm! You smell of MUSHROOMS!\\pDo you want me to teach a move\\nto a POKéMON of yours?";
        if !big && !tiny {
            let text = if first {
                format!("{INTRO}\\p{NEED}")
            } else {
                NEED.to_string()
            };
            self.dialogue = Some(Dialogue::new(&text));
            return;
        }
        self.pending_choice = Some(ChoiceAction::MoveManiac);
        let text = if first {
            format!("{INTRO}\\p{ASK}")
        } else {
            ASK.to_string()
        };
        self.dialogue = Some(Dialogue::with_choice(&text, &["YES", "NO"]));
    }

    /// The YES/NO answer: YES asks which member (the `msgbox` before the
    /// script's own `ChooseMonForMoveRelearner` step), NO ends the visit.
    pub(super) fn move_maniac_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new(
                "If your POKéMON need to learn a\\nmove, I need a MUSHROOM or two.",
            ));
            return;
        }
        self.pending_party_pick = Some(crate::battle::PartyPick::MoveManiac);
        self.dialogue = Some(Dialogue::new("Which POKéMON needs tutoring?"));
    }

    /// The party page's answer (the script's `IsSelectedMonEgg` and
    /// `VAR_0x8005` gates): an EGG and a mon with nothing to relearn are
    /// turned away, anything else opens the relearnable list.
    pub(super) fn maniac_picked(&mut self, mon: usize) -> Option<String> {
        self.menu = None;
        const NEED: &str = "If your POKéMON need to learn a\\nmove, I need a MUSHROOM or two.";
        if mon == usize::MAX {
            self.dialogue = Some(Dialogue::new(NEED));
            return None;
        }
        let Some(m) = self.party.get(mon) else {
            return None;
        };
        if m.is_egg {
            // CantTutorEgg → goto ChooseMonToTutor: the text, then the
            // "which POKéMON?" step again.
            self.pending_party_pick = Some(crate::battle::PartyPick::MoveManiac);
            self.dialogue = Some(Dialogue::new(
                "Hunh? There isn't a single move\\nthat I can teach an EGG.\\pWhich POKéMON needs tutoring?",
            ));
            return None;
        }
        // GetMoveRelearnerMoves: the species' level-up moves up to the mon's
        // level that it does not currently know — not just what it forgot.
        let known: Vec<String> = m.moves.iter().map(|(n, _)| n.clone()).collect();
        let growth = self.pokedex.growth();
        let list: Vec<String> = growth
            .relearner_moves(&m.species, m.level, &known)
            .into_iter()
            .map(|s| s.to_string())
            .collect();
        let name = m.display_name().to_string();
        if list.is_empty() {
            // NoMoveToTutorMon → goto ChooseMonToTutor, same as the EGG.
            self.pending_party_pick = Some(crate::battle::PartyPick::MoveManiac);
            self.dialogue = Some(Dialogue::new(
                "Sorry…\\pIt doesn't appear as if I have a\\nmove I can teach that POKéMON.\\pWhich POKéMON needs tutoring?",
            ));
            return None;
        }
        // "Teach which move to {mon}?": the chooser lists the relearnable
        // moves and comes back as MoveChosen(mon, row).
        if !self.retire_field_message_for_menu("move relearner list initialization") {return None;}
        self.maniac_pick = Some(mon);
        self.maniac_list = list.clone();
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = self.menu.as_mut() {
            menu.state = crate::battle::MenuState::MoveChoice;
            menu.move_choice_list = list;
            menu.move_choice_mon = Some(mon);
            menu.move_choice_position = crate::storage_item_bag::BagPosition::default();
            menu.sub_cursor = 0;
            menu.move_ctx = None;
            menu.message = format!("Teach which move to {name}?");
        }
        None
    }

    pub(super) fn migrate_selphy_request(&mut self) {
        let old=self.story_flags.iter().find_map(|flag|flag.strip_prefix("selphy_wants_").and_then(|name|self.pokedex.species_names().iter().position(|n|n==name)).filter(|id|*id>0));
        if let Some(id)=old {
            if self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON")==0 {
                self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON",id as u16);
                let reward=if self.rng.next(100)>=30 {"LUXURY_BALL"}else{["BIG_PEARL","PEARL","STARDUST","STAR_PIECE","NUGGET","RARE_CANDY"][self.rng.next(6) as usize]};
                self.vars.set("VAR_RESORT_GORGEOUS_REWARD",item_id_of(&self.items,reward));
                self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER",0);
            }
            self.story_flags.retain(|flag|!flag.starts_with("selphy_wants_"));
        }
    }

    pub(super) fn sample_resort_gorgeous_request(&mut self) {
        let requested=self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON");
        if requested==0||requested==u16::MAX {
            let names=self.pokedex.species_names();
            let available:Vec<bool>=names.iter().map(|name|name!="NONE"&&self.dex_seen.contains(name)&&self.pokedex.species(name).is_some()).collect();
            if !available.iter().skip(1).any(|v|*v) {
                // Empty/custom rehearsal dex must not reproduce the original's infinite scan.
                self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON",0);
                self.vars.set("VAR_RESORT_GORGEOUS_REWARD",0);
                self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER",0);
                self.script_strings[0]=String::new();
                return;
            }
            let mut chosen=1;
            for _ in 0..100 {chosen=self.rng.next((names.len()-1) as u32) as usize+1;if available[chosen]{break;}}
            while !available[chosen]{chosen=if chosen==1{names.len()-1}else{chosen-1};}
            let reward=if self.rng.next(100)>=30 {"LUXURY_BALL"}else{["BIG_PEARL","PEARL","STARDUST","STAR_PIECE","NUGGET","RARE_CANDY"][self.rng.next(6) as usize]};
            self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON",chosen as u16);
            self.vars.set("VAR_RESORT_GORGEOUS_REWARD",item_id_of(&self.items,reward));
            self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER",0);
        }
        let name=self.species_token("VAR_RESORT_GORGEOUS_REQUESTED_MON");
        self.script_strings[0]=name;
    }

    pub(super) fn interact_deoxys_triangle(&mut self) {
        use crate::deoxys_puzzle::{interact,Outcome,Slide};
        let stage=self.vars.get("VAR_DEOXYS_INTERACTION_NUM");
        let outcome=interact(stage,self.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER"),self.has_flag("FLAG_SYS_DEOXYS_AWAKENED"));
        self.vars.set("VAR_RESULT",outcome.result());
        if outcome==Outcome::AlreadyAwake {return;}
        self.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER",0);
        match outcome {
            Outcome::Reset=>self.vars.set("VAR_DEOXYS_INTERACTION_NUM",0),
            Outcome::Move(n)=>self.vars.set("VAR_DEOXYS_INTERACTION_NUM",n),
            Outcome::Awaken=>self.set_flag("FLAG_SYS_DEOXYS_AWAKENED"),
            Outcome::AlreadyAwake=>{},
        }
        if let Some((tile,frames))=outcome.movement() {
            const ROCK:&str="LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK";
            if let Some(index)=self.npcs.iter().position(|n|n.local_id.as_deref()==Some(ROCK)) {
                let npc=&mut self.npcs[index];let from=(npc.px.round() as i32,npc.py.round() as i32);
                npc.home=tile;
                self.deoxys_slide=Some((index,Slide::new(from,(tile.0*16,tile.1*16),frames)));
                self.record_template_write(ROCK,ObjectTemplateWrite::Position(tile.0,tile.1));
                if let Some(sound)=self.sfx.sound_id(if outcome==Outcome::Reset {"SE_M_CONFUSE_RAY"} else {"SE_DEOXYS_MOVE"}) {self.sfx.play(sound);}
            }
        }
    }

    pub(super) fn tick_deoxys_shatter(&mut self) {
        use crate::deoxys_puzzle::Shatter;
        let Some(effect)=self.deoxys_shatter.as_mut() else{return;};
        if self.map.name()!="BirthIsland_Exterior" || self.npcs.get(effect.object).and_then(|n|n.local_id.as_deref())!=Some("LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK") {self.deoxys_shatter=None;return;}
        effect.tick();
        let cue=if effect.frame==1 {Some("SE_THUNDER2")} else if effect.frame==Shatter::BURST {
            if let Some(npc)=self.npcs.get_mut(effect.object){npc.hidden=true;}
            Some("SE_THUNDER")
        } else {None};
        let done=effect.frame>=Shatter::END;
        if let Some(cue)=cue {if let Some(id)=self.sfx.sound_id(cue){self.sfx.play(id);}}
        if done {self.deoxys_shatter=None;}
    }

    pub(super) fn draw_studio_deoxys_fragments(&self,fb:&mut FrameBuffer,cam_x:i32,cam_y:i32) {
        let Some(positions)=self.deoxys_shatter.as_ref().and_then(|s|s.fragment_positions()) else{return;};
        const RAW:&[u8]=include_bytes!("../../../../assets/deoxys_rock/fragments.bin");
        for (i,(x,y)) in positions.into_iter().enumerate() {
            let (x,y)=(x-cam_x,y-cam_y);
            if x < -4 || x > SCREEN_W+4 || y < -4 || y > SCREEN_H+4 {continue;}
            for dy in 0..8 {for dx in 0..8 {
                let n=i*256+(dy*8+dx)*4;let (px,py)=(x-4+dx as i32,y-4+dy as i32);
                if RAW[n+3]!=0 && px>=0 && py>=0 && px<SCREEN_W && py<SCREEN_H {fb.set_pixel(px as u32,py as u32,Rgba::rgb(RAW[n],RAW[n+1],RAW[n+2]));}
            }}
        }
    }

    pub(super) fn tick_deoxys_slide(&mut self) {
        let Some((index,slide))=self.deoxys_slide.as_mut() else{return;};
        if self.map.name()!="BirthIsland_Exterior" {self.deoxys_slide=None;return;}
        let Some(npc)=self.npcs.get_mut(*index).filter(|n|n.local_id.as_deref()==Some("LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK")) else {self.deoxys_slide=None;return;};
        let ((x,y),done)=slide.tick();npc.px=x as f32;npc.py=y as f32;
        if done {self.deoxys_slide=None;}
    }

    pub(super) fn resort_gorgeous_step_tick(&mut self) {
        if self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON")==0{return;}
        let steps=self.vars.get("VAR_RESORT_GOREGEOUS_STEP_COUNTER").saturating_add(1);
        if steps>=250 {self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON",u16::MAX);self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER",0);}
        else {self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER",steps);}
    }

    pub(super) fn relearner_count(&self, slot:usize)->u16 {
        let Some(mon)=self.party.get(slot).filter(|m|!m.is_egg) else{return 0;};
        let known:Vec<String>=mon.moves.iter().map(|(name,_)|name.clone()).collect();
        self.pokedex.growth().relearner_moves(&mon.species,mon.level,&known).len() as u16
    }

    /// `special ChooseMonForMoveTutor`'s answer (M576). `TryTutorSelectedMon`
    /// (`src/party_menu.c:5391-5423`) teaches the tutor move and answers in
    /// `gSpecialVar_Result`: TRUE once the mon has learned it, FALSE when the
    /// lesson fell through (can't learn it, already knows it, backed out).
    /// A mon with four moves goes through the port's own "which move leaves?"
    /// page (`ShowSelectMovePokemonSummaryScreen`), the same screen the ROM
    /// opens for the replacement prompt.
    pub(super) fn script_tutor_pick(&mut self, mon: usize, tutor: u8) -> Option<String> {
        const CANT: &str = "It can't learn that move!";
        if mon == usize::MAX {
            // `HandleChooseMonCancel`'s default: the slot is `SLOT_CANCEL`,
            // the answer stays FALSE (the party menu never set it).
            self.menu = None;
            self.script_overlay = None;
            self.vars.set("VAR_0x8004", 6);
            self.vars.set("VAR_RESULT", 0);
            return None;
        }
        let db = firered_data::tutor_learnsets::TutorDb::load();
        let move_name = db.move_for(tutor).unwrap_or_default().to_string();
        let Some(member) = self.party.get(mon) else {
            return None;
        };
        let species = member.species.clone();
        let is_egg = member.is_egg;
        let knows = member.moves.iter().any(|(n, _)| *n == move_name);
        let full = member.moves.len() >= 4;
        let name = member.display_name().to_string();
        if is_egg || !db.can_learn(&species, tutor) || move_name.is_empty() {
            // `DisplayLearnMoveMessageAndClose(CANNOT_LEARN_MOVE)` — the menu
            // stays up, so the script keeps waiting.
            self.open_party_pick(
                crate::battle::PartyPick::ScriptTutor(tutor),
                "Teach which POKéMON?",
            );
            self.dialogue = Some(Dialogue::new(CANT));
            return None;
        }
        if knows {
            self.open_party_pick(
                crate::battle::PartyPick::ScriptTutor(tutor),
                "Teach which POKéMON?",
            );
            self.dialogue = Some(Dialogue::new(&format!(
                "{name} already knows\n{move}!",
                move = crate::battle::move_label(&move_name)
            )));
            return None;
        }
        if !full {
            let pp = self.pokedex.move_(&move_name).map(|m| m.pp).unwrap_or(0);
            if let Some(m) = self.party.get_mut(mon) {
                m.moves.push((move_name.clone(), pp));
                if !m.known_moves.iter().any(|k| *k == move_name) {
                    m.known_moves.push(move_name.clone());
                }
            }
            self.menu = None;
            self.script_overlay = None;
            self.vars.set("VAR_RESULT", 1);
            self.notice = Some(format!(
                "{name} learned {move}!",
                move = crate::battle::move_label(&move_name)
            ));
            return None;
        }
        // Four moves: the summary's select-move page picks the one that
        // leaves (`Task_ReplaceMoveYesNo` → the move list).
        self.pending_learns.push((mon, move_name.clone()));
        self.pending_tutor_learn = true;
        self.menu = None;
        self.announce_learn_ask(mon, move_name);
        None
    }

    /// `CreateInGameTradePokemon` (`src/trade_scene.c:2456-2512`): build the
    /// partner's mon from the trade table into the port's trade slot
    /// (`gEnemyParty[0]` in the ROM — the scene's own staging ground). The
    /// level follows the mon being offered; IVs, the ability slot, OT
    /// name/id, held item, nickname and personality are the table's. The
    /// moves are `CreateMon`'s own (the internal's first line,
    /// `src/trade_scene.c:2464`, is the only thing that touches them): the
    /// table never lists any, so `GiveBoxMonInitialMoveset` decides —
    /// `MEDITATE/DOUBLE_SLAP/LIGHT SCREEN/REFLECT` for a MR. MIME traded at
    /// L20, not the learnset's first four.
    pub(super) fn create_in_game_trade_mon(&mut self, id: u16, slot: usize) {
        let Some(trade) = firered_data::ingame_trades::TradeDb::load().get(id).cloned() else {
            return;
        };
        let level = self.party.get(slot).map(|m| m.level).unwrap_or(5);
        // CreateBoxMon still draws two random IV words before the trade
        // overwrites all six IVs. Fixed personality/OT do not remove them.
        self.rng.next(65536);
        self.rng.next(65536);
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level(&trade.species, level);
        let mut mon =
            firered_data::Mon::new(&self.pokedex, &trade.species, level, &moves);
        let mut ivs = [0u8; 6];
        for (dst, src) in ivs.iter_mut().zip(trade.ivs.iter()) {
            *dst = *src;
        }
        mon.ivs = ivs;
        // CreateMon uses the table's fixed personality. Derive its nature,
        // gender and stats before SetMonData's explicit ability override;
        // CH'DING and ESPHERE do not use the personality's ability bit.
        mon.apply_personality(trade.personality, &self.pokedex);
        mon.ability = self.pokedex.species(&trade.species).and_then(|s|s.abilities.get(trade.ability_num as usize).filter(|a|a.as_str()!="NONE").or_else(||s.abilities.iter().find(|a|a.as_str()!="NONE"))).cloned();
        mon.nickname = trade.nickname.clone();
        mon.ot_name = trade.ot_name.clone();
        mon.ot_female = Some(trade.ot_gender == "FEMALE");
        let condition = |i: usize| trade.conditions.get(i).copied().unwrap_or(0);
        mon.cool = condition(0); mon.beauty = condition(1);
        mon.cute = condition(2); mon.smart = condition(3); mon.tough = condition(4);
        mon.sheen = trade.sheen;
        mon.ot_id = trade.ot_id;
        mon.shiny = mon.shiny_value() < 8;
        mon.held_item = if trade.held_item == "NONE" {
            None
        } else {
            Some(trade.held_item.clone())
        };
        if firered_data::mail::index_of(&trade.held_item).is_some() {
            if let Some(words) = firered_data::ingame_trades::mail_words(trade.mail_num) {
                let mut mail = firered_data::pokedex::MonMail::new(words);
                mail.author = Some(trade.ot_name.clone()); mon.mail = Some(mail);
            }
        }
        mon.met_place = "IN_GAME_TRADE".to_string();
        mon.met_location = Some(254); // METLOC_IN_GAME_TRADE
        mon.met_level = level;
        // Another trainer's OT: `IsTradedMon` true, so its exp gains carry
        // the ×1.5 traded boost (src/pokemon.c).
        mon.traded = true;
        self.trade_mon = Some(mon);
    }

}
