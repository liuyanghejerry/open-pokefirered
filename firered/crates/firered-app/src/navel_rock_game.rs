//! Original scripted legendary setup and the Navel Rock field-task bridge.
//! The map's compiled bytecode owns Ho-Oh's choreography and outcome flags.

use super::{FireRedGame, ScriptRun, ScriptWait, ScriptEngine};
use super::field_picture_game;

impl FireRedGame {
    /// The existing actor reports its completed step after this callback's
    /// script/task pass. Set up PC0 here; the next actual ScriptContext call
    /// executes the approach before that callback's RunTasks/held sprites.
    /// Do not run a second task/sprite pass on the landing callback.
    pub(super) fn queue_hooh_coordinate_script(&mut self) -> bool {
        if self.script_run.is_some() { return false; }
        self.msgbox_cancelable = false;
        self.msgbox_walkaway_disabled = false;
        let label = "NavelRock_Summit_EventScript_HoOh".to_string();
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: label.clone(), owner: None, frames: vec![(label, 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0,
        });
        true
    }

    /// field_specials.c LoopWingFlapSound: create priority8 task and play the
    /// first wing immediately, even when no task slot is available.
    pub(super) fn loop_wing_flap_sound(&mut self) {
        let sound = self.native_field_tasks.loop_wing_flap_sound();
        self.sfx.play(sound);
    }

    /// One field RunTasks boundary, after ScriptContext and before sprites.
    /// Counters are read from live special vars on every callback.
    pub(super) fn tick_native_field_tasks(&mut self) {
        self.tick_native_field_tasks_with_return_task(|game,_|
            game.note_script_gap("Field-return task lost its owner"));
    }

    /// The active field-return owner supplies the actual weather predicate.
    /// Keep the task in this live pool, including allocation and traversal.
    pub(super) fn tick_native_field_tasks_with_return_task(
        &mut self, mut continue_script: impl FnMut(&mut Self,u8),
    ) {
        use crate::field_tasks::Function;
        let mut id=self.native_field_tasks.pool.first_active();
        if usize::from(id)==crate::native_tasks::CAPACITY {return;}
        loop {
            match self.native_field_tasks.pool.slots[usize::from(id)].function {
                Function::Dummy|Function::ListMenuDummy=>{},
                Function::MapNamePopup => self.run_map_name_popup(id),
                Function::ScreenShake|Function::ElevatorShake|Function::ElevatorWindow=>self.run_field_shake_task(id),
                Function::SsAnneInit|Function::SsAnneRun|Function::SsAnneFinish=>self.run_ss_anne_task(id),
                Function::CableLinkup => self.run_cable_linkup_task(id),
                Function::ShopMenu|Function::ShopGoToBuyOrSell|Function::ShopReturnMessage=>self.run_shop_field_task(id),
                Function::ContinueScript|Function::ExitNonDoor=>continue_script(self,id),
                Function::DiplomaInit|Function::DiplomaInput=>self.run_diploma_task(id),
                Function::DeoxysInteraction|Function::DeoxysWait|Function::DeoxysMove=>self.run_deoxys_triangle_task(id),
                Function::InitEasyChat|Function::RunEasyChat=>self.run_field_easy_chat_task(id),
                Function::ScriptListCreate|Function::ScriptListInput|Function::ScriptListSuspend
                    |Function::ScriptListRedraw|Function::ScriptListArrows=>self.run_script_list_task(id),
                Function::HandleDaycareLevelMenuInput=>self.run_daycare_level_menu_task(id),
                Function::GameCornerRecords=>self.run_game_corner_records_task(id),
                Function::ChoosePartyMon=>self.run_party_choose_field_task(id),
                Function::InitMoveRelearner=>self.run_move_relearner_field_task(id),
                Function::Battle(_)=>unreachable!("battle task reached native field RunTasks"),
                Function::WingFlapSound=>{
                    let count=self.vars.get("VAR_0x8004");let delay=self.vars.get("VAR_0x8005");
                    if let Some(sound)=self.native_field_tasks.pool.wing_callback(id,count,delay) {self.sfx.play(sound);}
                },
                Function::ScriptMovement=>{
                    if let Err(error)=self.native_run_movement_task(id) {self.note_script_gap(&error);}
                },
                Function::FreezePlayer|Function::FreezeSelected=>self.native_run_freeze_task(id),
                Function::BoulderPush=>self.native_run_boulder_task(id),
                Function::DrawFieldMessage=>self.native_run_field_message_task(id),
                Function::FieldYesNo=>self.native_run_field_yes_no_task(id),
                Function::FieldMultichoice|Function::FieldMultichoiceGrid=>self.run_script_multichoice_task(id),
                Function::QuestLogOpenStartMenu=>self.run_signpost_start_menu_task(id),
                Function::ScriptShowMonPic=>self.run_field_picture_task(id,field_picture_game::Kind::Mon),
                Function::WaitMuseumFossilPic=>self.run_field_picture_task(id,field_picture_game::Kind::Fossil),
                Function::TrainerApproach=>self.run_native_trainer_approach(id),
                Function::DestroyTrainerApproach=>self.destroy_native_trainer_approach(id),
                Function::EggHatch=>self.run_egg_hatch_field_task(id),
                Function::InGameTrade=>self.run_in_game_trade_field_task(id),
                Function::FieldPoisonWhiteOut=>self.run_field_poison_whiteout_task(id),
                Function::FieldPoisonEffect=>self.native_field_tasks.tick_poison(id),
                Function::FlashUpdate|Function::FlashWait=>{
                    if self.flash_screen.task(&mut self.native_field_tasks.pool,id) {self.native_script_enable();}
                },
                Function::FlashShowMon|Function::FieldMoveBanner=>self.run_flash_show_mon_task(id),
            }
            // Diploma's sole Init task has not returned from its synchronous
            // printers. Resume it before another ReadKeys/RunTasks boundary.
            if self.diploma_callback_in_progress() {return;}
            id=self.native_field_tasks.pool.slots[usize::from(id)].next;
            if id==crate::native_tasks::TAIL {break;}
        }
    }

    /// battle_setup.c349 StartLegendaryBattle owns these counters at setup,
    /// before its field transition. CB2_InitBattle consumes the prepared mon.
    pub(super) fn start_scripted_legendary_battle(&mut self) -> bool {
        let Some((species, level)) = self.scripted_wild.clone() else {
            return false;
        };
        self.pending_encounter = Some((species, level));
        self.legendary_battle = true;
        // CreateBattleStartTask immediately calls PlayMapChosenOrBattleBGM;
        // the transition task has not yet run its intro body.
        let species = self.pending_encounter.as_ref().unwrap().0.as_str();
        self.sfx.reset_map_music();
        self.sfx.stop_all();
        self.sfx.play_new_map_music(Self::legendary_battle_music(species));
        self.record_wild_battle_start();
        true
    }

    pub(super) fn legendary_battle_music(species: &str) -> u16 {
        match species {
            "MEWTWO" => firered_data::sfx::MUS_VS_MEWTWO,
            "DEOXYS" => firered_data::sfx::MUS_VS_DEOXYS,
            "MOLTRES" | "ARTICUNO" | "ZAPDOS" | "HO_OH" | "LUGIA" =>
                firered_data::sfx::MUS_VS_LEGEND,
            _ => firered_data::sfx::MUS_RS_VS_TRAINER,
        }
    }

    /// Read-only scene diagnostics for physical platform verification. Keep
    /// this conditional on Navel Rock/owned tasks so unrelated state schemas
    /// do not acquire defaults for a scene that is not running.
    pub(super) fn navel_rock_debug_state(&self) -> serde_json::Value {
        serde_json::json!({
            "wing_tasks": self.native_field_tasks.active_count(),
            "legendary_setup_pending": self.legendary_battle,
            "special_vars": [self.vars.get("VAR_0x8004"), self.vars.get("VAR_0x8005")],
            "prepared_enemy": self.prepared_enemy_mon,
            "battle_enemy": self.battle.as_ref().map(|battle| &battle.enemy),
            "ai_flags": self.battle.as_ref().map(|battle| battle.ai_flags),
            "outcome": self.battle_outcome,
            "hooh_party": self.party.iter().filter(|mon| mon.species == "HO_OH").collect::<Vec<_>>(),
            "seen": self.dex_seen.iter().any(|species| species == "HO_OH"),
            "caught": self.dex_caught.iter().any(|species| species == "HO_OH"),
            "total_battles": self.game_stats.get("GAME_STAT_TOTAL_BATTLES"),
            "wild_battles": self.game_stats.get("GAME_STAT_WILD_BATTLES"),
            "bgm": self.sfx.current_bgm(),
            "temp1": self.vars.get("VAR_TEMP_1"),
            "special_wild": self.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"),
            "fought": self.has_flag("FLAG_FOUGHT_HO_OH"),
            "flew_away": self.has_flag("FLAG_HO_OH_FLEW_AWAY"),
            "hidden": self.has_flag("FLAG_HIDE_HO_OH"),
        })
    }
}
