use super::*;

impl FireRedGame {
    /// SetDefaultFlashLevel (overworld.c:956): a requires_flash map
    /// renders dark (flash level 4, radius-24 light circle) unless
    /// FLAG_SYS_FLASH_ACTIVE was set by the FLASH field move.
    pub(super) fn darkness_active(&self) -> bool {
        !self.flash_active && self.map.instance_requires_flash()
    }

    /// POKéMON CENTER heal: full HP / status cure / PP restore for the whole
    /// party (the decomp's nurse script's `PkmnHeal` effect).
    pub(super) fn heal_party(&mut self) {
        for m in &mut self.party {
            m.hp = m.max_hp;
            m.status = None;
            for (slot, (name, pp)) in m.moves.iter_mut().enumerate() {
                *pp = self.pokedex.move_(name)
                    .map(|d| crate::bag_use::max_pp_with_bonus(d.pp, m.pp_ups.get(slot).copied().unwrap_or(0)))
                    .unwrap_or(*pp);
            }
        }
        // Native HealPlayerParty only restores the party. Its caller owns
        // dialogue and music (OutOfCenterPartyHeal even waits for MUS_HEAL
        // before this special). A synthetic notice here leaked into later maps.
    }

    /// Write quiz door `quiz`'s tiles (decomp EventScript_OpenDoorN): a 2x3
    /// wall block replaced by its floor variants plus the floor tile beside
    /// it. Door 4's retracted barrier stays impassable (the script's imp 1).
    pub(super) fn write_cinnabar_door(&mut self, quiz: u8) {
        if let Some((_, tiles)) = Self::CINNABAR_DOORS.iter().find(|(n, _)| *n == quiz) {
            for &(x, y, block) in *tiles {
                self.map.set_block(x, y, block);
            }
        }
    }

    /// Open quiz door `quiz` and latch `FLAG_CINNABAR_GYM_QUIZ_N` — the flag
    /// the gym's own OnLoad reads on the next visit
    /// (`call_if_set FLAG_CINNABAR_GYM_QUIZ_N, …_OpenDoorN`,
    /// CinnabarIsland_Gym/scripts.inc:180-200). The port's lowercase spelling
    /// rides along as its mirror, the way `FLAG_GOT_OLD_AMBER` does (M752).
    pub(super) fn open_cinnabar_door(&mut self, quiz: u8) {
        self.write_cinnabar_door(quiz);
        self.set_flag(&format!("FLAG_CINNABAR_GYM_QUIZ_{quiz}"));
        let flag = format!("cinnabar_quiz_{quiz}");
        if !self.story_flags.iter().any(|f| *f == flag) {
            self.story_flags.push(flag);
        }
    }

    /// The counters' own steps: once the greeting page is dismissed the
    /// clerk's list takes over with his own line still in the message window
    /// (`message` + `waitmessage` + `multichoice`), and the last line of the
    /// exchange puts the boxes away (`hidecoinsbox`).
    pub(super) fn counter_stage_transitions(&mut self) {
        if self.dialogue.is_some() {
            return;
        }
        enum Next {
            PrizeList,
            CoinList,
            VendingList,
            CloseThirstyGirl,
            ClosePrize,
            CloseCoin,
            CloseVending,
        }
        let next = if let Some(pm) = self.prize_menu.as_mut() {
            match pm.stage {
                CounterStage::Greeting => {
                    pm.stage = CounterStage::Choose;
                    Some(Next::PrizeList)
                }
                CounterStage::Choose => None,
                // The confirm row (or a pick's result) is dismissed: done.
                CounterStage::Confirm | CounterStage::Result => Some(Next::ClosePrize),
            }
        } else if let Some(vm) = self.vending.as_mut() {
            // The machine's own line (`message` + `waitmessage`) opens the
            // list; after a can (or the exit line) the box closes.
            match vm.stage {
                CounterStage::Greeting => {
                    vm.stage = CounterStage::Choose;
                    Some(Next::VendingList)
                }
                CounterStage::Choose => None,
                CounterStage::Confirm | CounterStage::Result => Some(Next::CloseVending),
            }
        } else if let Some(tg) = self.thirsty_girl.as_mut() {
            // The girl's own list has no greeting of its own ("Give her which
            // drink?" is on screen with the list); the reward line ends it.
            match tg.stage {
                CounterStage::Greeting | CounterStage::Choose => None,
                CounterStage::Confirm | CounterStage::Result => Some(Next::CloseThirstyGirl),
            }
        } else if let Some(cc) = self.coin_counter.as_mut() {
            match cc.stage {
                CounterStage::Greeting => {
                    cc.stage = CounterStage::Choose;
                    Some(Next::CoinList)
                }
                CounterStage::Choose => None,
                CounterStage::Confirm | CounterStage::Result => Some(Next::CloseCoin),
            }
        } else {
            None
        };
        match next {
            Some(Next::PrizeList) => {
                self.dialogue = Some(Dialogue::new("Which prize would you like?"))
            }
            Some(Next::CoinList) => {
                self.dialogue = Some(Dialogue::new(
                    "Do you need some game COINS?\\nWould you like to buy some?",
                ))
            }
            Some(Next::VendingList) => {
                self.dialogue = Some(Dialogue::new("A vending machine!\\nWhat does it have?"))
            }
            Some(Next::CloseThirstyGirl) => self.thirsty_girl = None,
            Some(Next::ClosePrize) => self.prize_menu = None,
            Some(Next::CloseCoin) => self.coin_counter = None,
            // `hidemoneybox`: the message window stays up while the box goes.
            Some(Next::CloseVending) => self.vending = None,
            None => {}
        }
    }

    /// The MSGBOX_YESNO answer: close the box and run what asked. `pick` is
    /// the row the cursor confirmed, `None` when the player backed out with
    /// B (which every YES/NO reads as NO); multi-row menus (the MOVE
    /// MANIAC's mushroom choice) read the index itself.
    pub(super) fn resolve_choice(&mut self, pick: Option<usize>) {
        if matches!(self.pending_choice, Some(ChoiceAction::Script)) {
            self.pending_choice = None;
            self.vars.set("VAR_RESULT", u16::from(pick == Some(0)));
            if let Some(dialogue) = self.dialogue.as_mut() { dialogue.choice = None; }
            if let Some(run) = self.script_run.as_mut() { run.wait = ScriptWait::YesNoAnswer; }
            // The task clears its own YES/NO window. The field message stays
            // up until another message or release/closemessage replaces it.
            return;
        }
        self.dialogue = None;
        let yes = pick == Some(0);
        match self.pending_choice.take() {
            Some(ChoiceAction::WardenTeeth) => self.warden_answer(yes),
            Some(ChoiceAction::BillHelp) => self.bill_answer(yes),
            Some(ChoiceAction::Snorlax) => self.snorlax_answer(yes),
            Some(ChoiceAction::MoveDeleter) => self.move_deleter_answer(yes),
            Some(ChoiceAction::MoveDeleterConfirm) => self.move_deleter_confirm_answer(yes),
            Some(ChoiceAction::NameRater) => self.name_rater_answer(yes),
            Some(ChoiceAction::NameRaterRename(mon)) => self.name_rater_rename_answer(mon, yes),
            Some(ChoiceAction::MoveManiac) => self.move_maniac_answer(yes),
            Some(ChoiceAction::MoveManiacPay) => self.move_maniac_pay(pick),
            Some(ChoiceAction::ManiacTeach) => self.maniac_teach(yes),
            Some(ChoiceAction::ManiacDelete) => self.maniac_delete(yes),
            Some(ChoiceAction::ManiacStop) => self.maniac_stop(yes),
            Some(ChoiceAction::MtMoonFossil(dome)) => self.mtmoon_fossil_answer(dome, yes),
            Some(ChoiceAction::OaksAide(idx)) => self.oaks_aide_answer(idx, yes),
            Some(ChoiceAction::MuseumTicket) => self.museum_ticket_answer(yes),
            Some(ChoiceAction::Script) => {
                self.vars.set("VAR_RESULT", if yes { 1 } else { 0 });
            }
            Some(ChoiceAction::SafariEntry) => self.safari_entry_answer(yes),
            Some(ChoiceAction::FanClubChairman) => self.fan_club_chairman_answer(yes),
            Some(ChoiceAction::MuseumGuide) => {
                // `goto_if_eq VAR_RESULT, YES, …_CheckedOutMuseum` and the
                // fall-through box (the port answers NO with VAR_RESULT 2).
                self.vars.set("VAR_RESULT", if yes { 1 } else { 2 });
                if yes {
                    self.say_branch_line("PewterCity_EventScript_CheckedOutMuseum");
                } else {
                    // NO is `PewterCity_EventScript_MuseumGuide`'s scene
                    // (scripts.inc:63-100): he walks the player to the
                    // museum, says his piece and goes back inside. The four
                    // facing variants pick which `*_Movement_*` pair runs;
                    // this port always has the player face him from the
                    // south (the only approach in the map's layout).
                    let guide = "PewterCity_EventScript_MuseumGuide".to_string();
                    self.start_cutscene(vec![
                        CutsceneStep::Say("Really?\\nYou absolutely have to go!"),
                        CutsceneStep::Bgm("MUS_FOLLOW_ME"),
                        CutsceneStep::Move {
                            who: Some(guide.clone()),
                            label: "PewterCity_Movement_GuideWalkToMuseumSouth",
                            wait: true,
                        },
                        CutsceneStep::Move {
                            who: None,
                            label: "PewterCity_Movement_PlayerWalkToMuseumSouth",
                            wait: true,
                        },
                        CutsceneStep::Say(
                            "This is it, the MUSEUM.\\pYou have to pay to get in, but it's\\nworth it!",
                        ),
                        CutsceneStep::Move {
                            who: Some(guide.clone()),
                            label: "PewterCity_Movement_MuseumGuideExit",
                            wait: true,
                        },
                        CutsceneStep::Remove(guide),
                        CutsceneStep::Flag("hidden:FLAG_HIDE_PEWTER_MUSEUM_GUIDE".into()),
                    ]);
                }
            }
            Some(ChoiceAction::SsnRestAsk) => {
                if yes {
                    self.heal_party();
                    self.dialogue = Some(Dialogue::new(
                        "I'm glad to see that everyone is\nlooking refreshed and chipper.",
                    ));
                } else {
                    self.say_branch_line("SSAnne_1F_Room6_EventScript_DeclineHealMale");
                }
            }
            Some(ChoiceAction::ThirstyGirlAsk) => {
                if yes {
                    // `message …_Text_GiveWhichDrink` + `multichoice`, with
                    // only the drinks actually held on the list.
                    self.thirsty_girl = Some(ThirstyGirl::new(&self.bag));
                    self.dialogue = Some(Dialogue::new("Give her which drink?"));
                }
            }
            Some(ChoiceAction::StoryQuestion(script)) => {
                // `MSGBOX_YESNO` answers land in VAR_RESULT: 1 for YES, 2 for
                // NO (this port keeps 0 = "not answered", see story_text.rs).
                self.vars.set("VAR_RESULT", if yes { 1 } else { 2 });
                self.say_branch_line(&script);
            }
            Some(ChoiceAction::SaveConfirm) => self.save_confirm_answer(yes),
            Some(ChoiceAction::SaveOverwrite) => self.save_overwrite_answer(yes),
            Some(ChoiceAction::SaveFieldAsk) => self.save_field_ask_answer(yes),
            Some(ChoiceAction::SaveFieldOverwrite) => self.save_field_overwrite_answer(yes),
            Some(ChoiceAction::PrizeConfirm) => {
                // The answer runs the counter's own `TryGivePrize`.
                if let Some(mut pm) = self.prize_menu.take() {
                    pm.answer_confirm(yes, self);
                    self.prize_menu = Some(pm);
                }
            }
            // YES to a slot machine rolls which one (the script's
            // `specialvar VAR_RESULT, GetRandomSlotMachineId`, M525).
            Some(ChoiceAction::PlaySlots) => {
                if yes {
                    let idx = crate::slot_machine::roll_machine_idx(&mut self.rng);
                    self.begin_slot_machine(idx);
                }
            }
            // The field party page's TELEPORT (`FieldCallback_Teleport`,
            // src/fldeff_teleport.c:23-28): the state reset, then the heal
            // spot — B answers NO, which leaves the run standing.
            Some(ChoiceAction::FieldMoveTeleport(ref dest_map, _, _)) => {
                if yes {
                    // `FieldCallback_Teleport`: the state reset and the effect —
                    // the warp itself is the effect's own last act.
                    let mon = usize::from(self.field_effect_args.get(&0).copied().unwrap_or(0));
                    let dest = dest_map.clone();
                    self.record_quest_log_field_move(mon, "TELEPORT", Some(&dest));
                    self.reset_state_after_teleport();
                    self.start_show_mon(Some(ShowMonAfter::Teleport));
                }
            }
            // …and DIG (`FieldCallback_Dig`, src/fldeff_dig.c:23-28).
            Some(ChoiceAction::FieldMoveDig(_, _, _)) => {
                if yes {
                    let mon = usize::from(self.field_effect_args.get(&0).copied().unwrap_or(0));
                    let cur = self.map.name().to_string();
                    self.record_quest_log_field_move(mon, "DIG", Some(&cur));
                    self.reset_state_after_teleport();
                    self.start_show_mon(Some(ShowMonAfter::Dig));
                }
            }
            None => {}
        }
    }

    /// Quiz answer branch (decomp QuizNCorrect / QuizNIncorrect): a right
    /// answer opens the door; a wrong one hands the room's trainer the
    /// battle — unless they are already beaten, in which case nothing more
    /// happens (the script's goto_if_not_defeated).
    /// A Cinnabar Gym trainer's defeat opens that room's door too (decomp
    /// Defeated… → `call_if_unset FLAG_CINNABAR_GYM_QUIZ_N` → QuizNComplete).
    pub(super) fn cinnabar_door_after_battle(&mut self, trainer_id: &str) {
        let Some(idx) = Self::CINNABAR_TRAINERS
            .iter()
            .position(|t| *t == trainer_id)
        else {
            return;
        };
        let quiz = idx as u8 + 1;
        if !self
            .story_flags
            .iter()
            .any(|f| *f == format!("cinnabar_quiz_{quiz}"))
        {
            self.open_cinnabar_door(quiz);
            self.notice = Some("The door opened!".into());
        }
    }

    /// The WARDEN's conversation (FuchsiaCity_WardensHouse_EventScript_Warden):
    /// he hands over HM04 once the GOLD TEETH from Safari Zone West are in
    /// the bag, and explains STRENGTH afterwards.
    pub(super) fn warden_interact(&mut self) {
        if self.story_flags.iter().any(|f| f == "got_hm04") {
            self.dialogue = Some(Dialogue::new(
                "WARDEN: Inside HM04 you'll find\nSTRENGTH.\\pIt lets POKéMON move boulders when\nyou're outside of battle.\\pOh yes, did you find the SECRET\nHOUSE in the SAFARI ZONE?",
            ));
            return;
        }
        // The GOLD TEETH came out of the Safari Zone ball (its FLAG_HIDE_...
        // marker is what the decomp tests), so the exchange keys on the flag.
        let has_teeth = self.bag.count("GOLD_TEETH") > 0;
        if has_teeth {
            self.bag.take("GOLD_TEETH");
            self.add_bag_item("HM04", 1);
            self.story_flags.push("got_hm04".into());
            let thanks = "WARDEN: Thanks, son!\nYou're a real lifesaver!\\pNo one could understand a word\nthat I said, not a one!\\pI was too ashamed to show my face\naround the OFFICE, even.\\pLet me give you something for your\ntrouble.\\pThe WARDEN popped in his teeth!\\p{P} received HM04\nfrom the WARDEN.";
            self.dialogue = Some(Dialogue::new(&thanks.replace("{P}", &self.player_name)));
            self.notice = Some("Obtained the HM04!".into());
            return;
        }
        self.pending_choice = Some(ChoiceAction::WardenTeeth);
        self.dialogue = Some(Dialogue::with_choice(
            "WARDEN: Hif fuff hefifoo!\\pHa lof ha feef ee hafahi ho.\nHeff hee fwee!",
            &["YES", "NO"],
        ));
    }

    /// The WARDEN's YES/NO replies (AhHowheeHoHoo / HeOhayHeHaHoo): he can't
    /// say anything useful until his teeth are back.
    pub(super) fn warden_answer(&mut self, yes: bool) {
        self.dialogue = Some(Dialogue::new(if yes {
            "Ah howhee ho hoo!\nEef ee hafahi ho!"
        } else {
            "Ha?\nHe ohay heh ha hoo ee haheh!"
        }));
    }

    /// BILL's conversation in the Sea Cottage (Route25_SeaCottage_
    /// EventScript_Bill): he is stuck in the teleporter at first and asks for
    /// help; running the Cell Separation System at his PC frees him and he
    /// hands over the S.S. TICKET. His own script runs this now (M754); what
    /// stays here is the fallback for a corpus that does not carry it, keyed on
    /// the same two flags the script sets (`FLAG_HELPED_BILL_IN_SEA_COTTAGE`,
    /// and `BILL_IN_TELEPORTER` = `FLAG_TEMP_2`, scripts.inc:1).
    pub(super) fn bill_interact(&mut self) {
        if self.has_flag("FLAG_HELPED_BILL_IN_SEA_COTTAGE") {
            self.dialogue = Some(Dialogue::new(
                "BILL: Feel like checking out some\nof my rare POKéMON on my PC?\\pGo on, check out my PC.",
            ));
            return;
        }
        if self.has_flag("FLAG_TEMP_2") {
            self.dialogue = Some(Dialogue::new(
                "Wait till I get inside the\nTELEPORTER.\\pWhen I do, go to my PC and run\nthe Cell Separation System.",
            ));
            return;
        }
        self.pending_choice = Some(ChoiceAction::BillHelp);
        self.dialogue = Some(Dialogue::with_choice(
            "Hiya! I'm a POKéMON…\n…No I'm not!\\pCall me BILL!\nI'm a true-blue POKéMANIAC!\\pHey!\nWhat's with that skeptical look?\\pI'm not joshing you, pal.\\pI screwed up an experiment and got\ncombined with a POKéMON!\\pSo, how about it?\nHelp me out here!",
            &["YES", "NO"],
        ));
    }

    /// BILL's answer: agreeing sends him into the teleporter (the PC then
    /// runs the separator); refusing gets his "don't be so cold" plea.
    pub(super) fn bill_answer(&mut self, yes: bool) {
        if yes {
            self.set_flag("FLAG_TEMP_2");
            self.dialogue = Some(Dialogue::new(
                "Wait till I get inside the\nTELEPORTER.\\pWhen I do, go to my PC and run\nthe Cell Separation System.",
            ));
        } else {
            self.dialogue = Some(Dialogue::new(
                "No!?\nNow don't be so cold!\\pCome on, you gotta help a guy in\ndeep, deep trouble!\\pWhat do you say, chief?\nPlease?\\lOkay?\\lAll right!",
            ));
        }
    }

    /// Mt. Moon's fossil pair (`MtMoon_B2F/scripts.inc:53-110`): each fossil
    /// asks `MSG_BOX_YESNO` first. Taking one removes BOTH — the other is
    /// MIGUEL's ("All right. Then this fossil is mine!"), which is what makes
    /// the pair a choice instead of two ground pickups.
    pub(super) fn mtmoon_fossil_ask(&mut self, dome: bool) {
        self.pending_choice = Some(ChoiceAction::MtMoonFossil(dome));
        self.dialogue = Some(Dialogue::with_choice(
            if dome {
                "Do you want the DOME FOSSIL?"
            } else {
                "Do you want the HELIX FOSSIL?"
            },
            &["YES", "NO"],
        ));
    }

    /// The fossil answer. NO is the script's `DontTakeFossil` (release; the
    /// fossils stay); YES takes the one asked about and hands the other over.
    pub(super) fn mtmoon_fossil_answer(&mut self, dome: bool, yes: bool) {
        if !yes {
            return;
        }
        let (item, obtained, taken, miguels) = if dome {
            (
                "DOME_FOSSIL",
                "Obtained the DOME FOSSIL!",
                "MtMoon_B2F_EventScript_DomeFossil",
                "MtMoon_B2F_EventScript_HelixFossil",
            )
        } else {
            (
                "HELIX_FOSSIL",
                "Obtained the HELIX FOSSIL!",
                "MtMoon_B2F_EventScript_HelixFossil",
                "MtMoon_B2F_EventScript_DomeFossil",
            )
        };
        self.add_bag_item(item, 1);
        // The decomp sets the taken fossil's flag plus GOT_FOSSIL_FROM_MT_MOON;
        // both fossils' own `FLAG_HIDE_*` go up here, so the map data keeps them
        // away on re-entry (M568).
        self.story_flags.push("FLAG_GOT_FOSSIL_FROM_MT_MOON".into());
        self.story_flags.push(format!("FLAG_GOT_{item}"));
        let flags: Vec<String> = [taken, miguels]
            .iter()
            .filter_map(|label| {
                self.events
                    .objects
                    .iter()
                    .find(|o| o.script == **label)
                    .and_then(|o| o.flag.clone())
            })
            .collect();
        let removed: Vec<_> = self.npcs.iter().enumerate()
            .filter(|(_, n)| n.script == taken || n.script == miguels).map(|(i, _)| i).collect();
        for i in removed { self.deactivate_object(i); }
        for flag in flags {
            self.set_flag(&flag);
        }
        self.dialogue = Some(Dialogue::new(&format!(
            "{obtained}\\pMIGUEL: All right.\nThen this fossil is mine!",
        )));
    }

    /// Oak's AIDE (one of [`FireRedGame::OAKS_AIDES`]): the script's
    /// YES/NO ask, then a POKéDEX-count check ("Let's see… Uh-oh!" when the
    /// count is short). Asking again after the reward just re-reads the
    /// EXPLAIN text (`…_EventScript_AlreadyGot…`).
    pub(super) fn oaks_aide_interact(&mut self, idx: usize, ask: Option<String>) {
        let (_, need, item, flag, explain) = Self::OAKS_AIDES[idx];
        if self.story_flags.iter().any(|f| f == flag) {
            self.dialogue = Some(Dialogue::new(explain));
            return;
        }
        let ask = ask.unwrap_or_default();
        let ask = ask
            .replace("{STR_VAR_1}", &need.to_string())
            .replace("{STR_VAR_2}", &item.replace('_', " "))
            .replace("{PLAYER}", &self.player_name);
        self.pending_choice = Some(ChoiceAction::OaksAide(idx));
        self.dialogue = Some(Dialogue::with_choice(&ask, &["YES", "NO"]));
    }

    /// The AIDE's answer: YES runs the `GetPokedexCount` comparison and hands
    /// the reward over (or the "you need N kinds" line); NO is
    /// `Aide_EventScript_DeclineCheckMons` — the ask simply ends.
    pub(super) fn oaks_aide_answer(&mut self, idx: usize, yes: bool) {
        if !yes {
            return;
        }
        let (_, need, item, flag, explain) = Self::OAKS_AIDES[idx];
        let owned = self.dex_caught.len();
        if owned < need {
            self.dialogue = Some(Dialogue::new(&format!(
                "Let's see…\nUh-oh! You have caught only\n{owned} kinds of POKéMON!\\pYou need {need} kinds\nif you want the {shown}.",
                shown = item.replace('_', " "),
            )));
            return;
        }
        if !self.give_item_or(item, 1, "Aide_EventScript_NoRoomForItem") {
            return;
        }
        self.story_flags.push(flag.to_string());
        self.notice = Some(format!(
            "{P} received the {shown}\nfrom the AIDE.",
            P = self.player_name,
            shown = item.replace('_', " "),
        ));
        self.dialogue = Some(Dialogue::new(&format!(
            "Great! You have caught or owned\n{owned} kinds of POKéMON!\\pCongratulations!\nHere you go!\\p{explain}",
        )));
    }

    /// The Pewter Museum ticket counter (`PewterCity_Museum_1F/scripts.inc:
    /// 34-90`): the player turns to the counter, ¥50 a child, and `checkmoney`
    /// decides whether the door opens. A refusal (or an empty wallet) walks the
    /// player back out — see [`Self::museum_ticket_answer`].
    pub(super) fn museum_ticket_ask(&mut self) {
        self.start_cutscene(vec![
            CutsceneStep::Move {
                who: None,
                label: "Common_Movement_WalkInPlaceFasterRight",
                wait: true,
            },
            CutsceneStep::Ask(
                "Yes, yes.\nIt's ¥50 for a child's ticket.\\pWould you like to come in?"
                    .to_string(),
                ChoiceAction::MuseumTicket,
            ),
        ]);
    }

    /// The ticket answer: money short of ¥50 is the decomp's
    /// `…_Text_DontHaveEnoughMoney`, a NO is `…_Text_ComeAgain`; both close the
    /// box and then walk the player one tile back out
    /// (`…_Movement_ForcePlayerExit` + `waitmovement 0`, `:63-70` / `:104-110`).
    pub(super) fn museum_ticket_answer(&mut self, yes: bool) {
        let price = 50u32;
        if !yes {
            self.dialogue = Some(Dialogue::new("Come again!"));
            self.start_museum_exit_walk();
            return;
        }
        if self.money < price {
            self.dialogue = Some(Dialogue::new("You don't have enough money."));
            self.start_museum_exit_walk();
            return;
        }
        self.money -= price;
        self.vars.set(Self::MUSEUM_TICKET_VAR, 1);
        // Paid: the player walks up to the counter first
        // (`…_EventScript_PlayerApproachCounter*`, `:88-103`), the till rings,
        // then the clerk hands the ticket over.
        let label = match self.vars.get("VAR_TEMP_1") {
            0 => "PewterCity_Museum_1F_Movement_ApproachCounterLeft",
            1 => "PewterCity_Museum_1F_Movement_ApproachCounterMid",
            _ => "PewterCity_Museum_1F_Movement_ApproachCounterRight",
        };
        self.start_cutscene(vec![
            CutsceneStep::Move { who: None, label, wait: true },
            CutsceneStep::Se("SE_SHOP"),
            CutsceneStep::Say("Right, ¥50!\nThank you!"),
        ]);
    }

    /// `…_Movement_ForcePlayerExit`: the box closes, then the player steps
    /// back down off the counter row.
    pub(super) fn start_museum_exit_walk(&mut self) {
        self.start_cutscene(vec![CutsceneStep::Move {
            who: None,
            label: "PewterCity_Museum_1F_Movement_ForcePlayerExit",
            wait: true,
        }]);
    }

    /// The Fan Club chairman's answer
    /// (`VermilionCity_PokemonFanClub/scripts.inc:11-35`): NO is
    /// `…_Text_ComeBackToHearStory`, YES runs `…_Text_ChairmansStory` and the
    /// BIKE VOUCHER comes with it (`setflag FLAG_GOT_BIKE_VOUCHER` +
    /// `giveitem_msg`, then `…_Text_ExplainBikeVoucher`). The decomp's
    /// `checkitemspace ITEM_BIKE_VOUCHER` has no counterpart — this port's bag
    /// has no capacity model, so `…_Text_MakeRoomForThis` is unreachable.
    pub(super) fn fan_club_chairman_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("Oh. Come back when you want to\nhear my story!"));
            return;
        }
        if !self.give_item_or(
            "BIKE_VOUCHER",
            1,
            "VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher",
        ) {
            return;
        }
        self.story_flags.push("got_bike_voucher".into());
        self.notice = Some(format!(
            "{} received a BIKE VOUCHER\nfrom the CHAIRMAN.",
            self.player_name,
        ));
        self.dialogue = Some(Dialogue::new(
            "Good!\\nThen listen up!\\pMy favorite RAPIDASH…\\pIt's…cute…lovely…smart… \\nplus…amazing…you think so?…\\loh yes…it's…stunning…\\lkindly…love it!\\pHug it…when…sleeping…warm\\nand cuddly…spectacular…\\lravishing…\\l…Oops! Look at the time!\\lI kept you too long!\\pThanks for hearing me out!\\nI want you to have this!\\pTake that BIKE VOUCHER to the\\nBIKE SHOP in CERULEAN CITY.\\pExchange that for a BICYCLE\\nfree of charge!\\pDon't worry, my favorite FEAROW\\nwill FLY me anywhere I need to go.\\pSo, I have no need for a BICYCLE.\\pI hope you like cycling!",
        ));
    }

    /// The Safari counter's answer: YES runs the same `checkmoney 500` +
    /// `removemoney 500` + 30 balls the warp runs (safari_zone.c
    /// `EnterSafariMode`), a NO is the script's "Okay. Please come again!"
    /// and walks the player back out (`…_EventScript_ForcePlayerBack`).
    /// `PewterCity_EventScript_AideGiveRunningShoes` (`scripts.inc:683-720`):
    /// the aide catches up, hands the shoes over and leaves. Shared by his own
    /// object script and the three walk-on tiles on his lane.
    pub(super) fn running_shoes_aide_scene(&mut self, row: u16) -> bool {
        if self.running_shoes {
            self.dialogue = Some(Dialogue::new(
                "Press the B Button to run.\nBut only where there's room to run!",
            ));
            return true;
        }
        const AIDE: &str = "PewterCity_EventScript_RunningShoesAide";
        let aide = |label: &'static str| CutsceneStep::Move {
            who: Some(AIDE.to_string()),
            label,
            wait: true,
        };
        let player = |label: &'static str| CutsceneStep::Move {
            who: None,
            label,
            wait: true,
        };
        let mut steps = Vec::new();
        // `VAR_TEMP_1` 1-3 (the three lane tiles, `:660-675`): he notices the
        // player and turns down to them first (`…_AideNoticePlayer`).
        if row != 0 {
            steps.push(aide("Common_Movement_WalkInPlaceFasterDown"));
        }
        steps.extend([
            CutsceneStep::Se("SE_PIN"),
            aide("Common_Movement_ExclamationMark"),
            aide("Common_Movement_Delay48"),
            CutsceneStep::Say("Oh, {PLAYER}!\nI'm glad I caught up to you.\nI'm PROF. OAK's AIDE."),
        ]);
        // The four `…_AideApproachPlayerN` variants (`:732-758`): the lane
        // tile the player came off decides whether he steps down to meet
        // them, and the player always turns up to face him.
        match row {
            0 => steps.push(CutsceneStep::Delay(20)), // `delay 20` and nothing else
            1 => steps.push(player("Common_Movement_WalkInPlaceFasterUp")),
            2 => {
                steps.push(aide("PewterCity_Movement_AideApproachPlayerMid"));
                steps.push(player("Common_Movement_WalkInPlaceFasterUp"));
            }
            _ => {
                steps.push(aide("PewterCity_Movement_AideApproachPlayerBottom"));
                steps.push(player("Common_Movement_WalkInPlaceFasterUp"));
            }
        }
        steps.extend([
            CutsceneStep::Say("I've been asked to deliver this,\nso here you go."),
            // `playfanfare MUS_OBTAIN_KEY_ITEM` + the received message.
            CutsceneStep::Fanfare("MUS_OBTAIN_KEY_ITEM"),
            CutsceneStep::Say("{PLAYER} received the\nRUNNING SHOES from the AIDE."),
            CutsceneStep::Say(
                "{PLAYER} switched shoes with the\nRUNNING SHOES.",
            ),
            // `special DisableMsgBoxWalkaway` + `signmsg` … `normalmsg`: the
            // port's boxes never walk anyone away, so the pair is a no-op
            // (see the notes).
            CutsceneStep::Say(
                "Press the B Button to run.\nBut only where there's room to run!",
            ),
            CutsceneStep::Say("Well, I must be going back to\nthe LAB.\nBye-bye!"),
        ]);
        // The four `…_AideExitN` walks (`:760-778`), then `delay 30` and the
        // letter he left behind before he is removed.
        let exit = match row {
            1 => "PewterCity_Movement_AideExit1",
            2 => "PewterCity_Movement_AideExit2",
            3 => "PewterCity_Movement_AideExit3",
            _ => "PewterCity_Movement_AideExit0",
        };
        steps.extend([
            aide(exit),
            CutsceneStep::Delay(30),
            CutsceneStep::Say(
                "There's a letter attached...\\pDear {PLAYER},\\pHere is a pair of RUNNING SHOES\\nfor my beloved challenger.\\pRemember, I'll always cheer for\\nyou! Don't ever give up!\\pFrom Mom",
            ),
            CutsceneStep::Remove(AIDE.into()),
        ]);
        self.running_shoes = true;
        self.set_flag("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY");
        self.set_flag("FLAG_SYS_B_DASH");
        self.vars.set("VAR_MAP_SCENE_PEWTER_CITY", 2);
        self.start_cutscene(steps);
        true
    }

}
