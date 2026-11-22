//! Move selection for single battles and field menus.

use super::*;

/// A YES/NO box (`CreateYesNoMenu` + `Menu_InitCursor`): the frame, the rows at
/// the window's (12,2) on 14-px steps and the ▶ six pixels below the row's top.
/// The callers place it on the ROM's own window — (168,72) for the field's
/// `DisplayYesNoMenuDefaultYes`, (168,64) for the learn-move screen's own
/// `sMoveRelearnerYesNoMenuTemplate` at (21,8).
/// The battle's own PP back into a party row, matched by **move name** — the
/// ROM's battle menu reads and writes `gPlayerParty` itself (`MON_DATA_PP1 +
/// slot` through `Cmd_ppreduce`, battle_script_commands.c:1123-1144), so a
/// spent PP is a write to the party record. This port keeps two copies, so the
/// battle's wins here — except for the temporary morphs, which the ROM reverts
/// when the battler leaves the field and never persists at all (the battle mon
/// is discarded): MIMIC renames the slot it copied into, TRANSFORM replaces the
/// whole moveset, and neither matches its own row by name, so nothing leaks
/// (`Cmd_mimic` battle_script_commands.c, `Cmd_transformdataexecution`).
///
/// The stored value is clamped to the row's own ceiling, which carries the
/// *permanent* PP-Up bonuses (`CalculatePPWithBonus`, src/pokemon.c:3898) —
/// those live in `pp_ups` and are not touched here.
pub(crate) fn sync_battle_pp(
    dst: &mut firered_data::Mon,
    live_moves: &[(String, u8)],
) {
    sync_battle_pp_for_moves(dst,live_moves,None);
}

pub(crate) fn sync_battle_pp_for_moves(dst:&mut firered_data::Mon,live_moves:&[(String,u8)],overrides:Option<&std::collections::HashMap<String,(firered_data::MoveData,String)>>){
    let dex = Pokedex::shared();
    for (slot, (name, pp)) in dst.moves.iter_mut().enumerate() {
        let Some((_, live)) = live_moves.iter().find(|(n, _)| n == name) else {
            continue;
        };
        let base = overrides.and_then(|rows|rows.get(name)).map(|(m,_)|m.pp).or_else(||dex.move_(name).map(|m| m.pp)).unwrap_or(*pp);
        let cap = crate::bag_use::max_pp_with_bonus(base, *dst.pp_ups.get(slot).unwrap_or(&0));
        *pp = (*live).min(cap);
    }
}

impl Battle {

    pub(super) fn multi_turn_move(&self, player: bool) -> Option<&str> {
        if player {
            self.bide_lock.as_deref()
                .or_else(|| if invuln_active_for(self) { self.invuln_lock.as_deref() } else { None })
                .or(self.player_chargeup.as_deref()).or(self.forced_move.as_deref())
                .or_else(|| (self.player_uproar > 0).then_some("UPROAR"))
        } else {
            self.enemy_bide_lock.as_deref().or(self.enemy_chargeup.as_deref())
                .or(self.enemy_forced_move.as_deref())
                .or_else(|| (self.enemy_uproar > 0).then_some("UPROAR"))
        }
    }

    pub(super) fn locked_action_move(&self, player: bool) -> Option<&str> {
        self.multi_turn_move(player).or_else(|| {
            let recharge=if player {self.player_recharging} else {self.enemy_recharging};
            if recharge {if player {self.player_recharge_move.as_deref()} else {self.enemy_recharge_move.as_deref()}}
            else {None}
        })
    }

    pub(super) fn selected_single_action(&mut self,player:bool,name:&str)->native_action::SelectedAction {
        let actor=usize::from(!player);
        let mon=if player {&self.player}else {&self.enemy};
        let encore=if player {&self.player_encore}else {&self.enemy_encore};
        let slot=if name=="STRUGGLE" {None}
            else if self.locked_action_move(player).is_some() {self.native_chosen_move_positions[actor]}
            else if encore.as_ref().is_some_and(|(move_name,_)|move_name==name) {
                Some(if player {self.player_encore_pos}else {self.enemy_encore_pos})
            } else if player&&mon.moves.get(self.move_cursor).is_some_and(|(move_name,_)|move_name==name) {
                Some(self.move_cursor)
            } else if !player&&self.enemy_selected_move_slot.is_some_and(|pos|mon.moves.get(pos).is_some_and(|(move_name,_)|move_name==name)) {
                self.enemy_selected_move_slot
            } else {
                // The public name-only planner/direct strike fixtures have no
                // controller slot argument. Resolve that API input now, before
                // it is queued; execution never searches again by move name.
                mon.moves.iter().position(|(move_name,_)|move_name==name)
            };
        let raw=self.studio_moves.get(name).map(|(mv,_)|mv)
            .or_else(||Pokedex::shared().move_(name)).map_or(0,|mv|mv.target);
        self.native_chosen_move_positions[actor]=slot;
        native_action::SelectedAction {slot,target:if matches!(raw,2|16){actor}else{actor^1},no_valid_moves:name=="STRUGGLE"}
    }

    /// battle_util.c CancelMultiTurnMoves, including the paralysis script.
    /// Sleep/freeze preserve multi-turn state while their primary gate blocks.
    pub(super) fn cancel_multi_turn(&mut self, is_player: bool) {
        if is_player {
            self.forced_move = None; self.player_rampage = 0; self.player_uproar = 0;
            self.bide_phase = 0; self.bide_lock = None; self.bide_stored = 0;
            self.invuln_phase = 2; self.invuln_lock = None;
            self.player_chargeup = None; self.rollout_count = 0; self.fury_count[0] = 0;
        } else {
            self.enemy_forced_move = None; self.enemy_rampage = 0; self.enemy_uproar = 0;
            self.enemy_bide_phase = 0; self.enemy_bide_lock = None; self.enemy_bide_stored = 0;
            self.enemy_chargeup = None; self.enemy_rollout_count = 0; self.fury_count[1] = 0;
        }
    }

    /// `CheckMoveLimitations` (battle_util.c:361-400), shared by action
    /// selection, the AI's initial scores and Focus Punch preparation.
    /// Encore and Choice Band constrain every slot even with PP remaining.
    pub(super) fn move_limited(&self, player: bool, name: &str, pp: u8, mv: &firered_data::MoveData) -> bool {
        self.move_limited_with_pp(player,name,pp,mv,true)
    }
    pub(super) fn move_limited_with_pp(&self, player: bool, name: &str, pp: u8, mv: &firered_data::MoveData, include_pp:bool) -> bool {
        let actor=if player {&self.player} else {&self.enemy};
        let disabled=if player {&self.player_disabled} else {&self.enemy_disabled};
        let tormented=if player {self.player_tormented} else {self.enemy_tormented};
        let last=if player {&self.player_last_move} else {&self.enemy_last_move};
        let taunted=if player {self.player_taunted} else {self.enemy_taunted};
        let encore=if player {&self.player_encore} else {&self.enemy_encore};
        let choice=if player {&self.player_choiced} else {&self.enemy_choiced};
        let opponent=if player {&self.enemy} else {&self.player};
        let imprisoned=if player {self.enemy_imprison} else {self.player_imprison};
        (include_pp&&pp==0) || disabled.as_ref().is_some_and(|(n,_)|n==name)
            || (tormented && last.as_deref()==Some(name))
            || (taunted>0 && mv.power==0)
            || (imprisoned && opponent.moves.iter().any(|(n,_)|n==name))
            || encore.as_ref().is_some_and(|(n,t)|*t!=0&&n!=name)
            || (actor.held_behavior()==Some("CHOICE_BAND")
                && choice.as_ref().is_some_and(|n|!matches!(n.as_str(),"NONE"|"UNAVAILABLE")&&n!=name))
    }

    pub(super) fn all_moves_unusable(&self, dex: &Pokedex, player: bool) -> bool {
        let actor=if player {&self.player} else {&self.enemy};
        actor.moves.iter().all(|(name,pp)|dex.move_(name)
            .is_none_or(|mv|self.move_limited(player,name,*pp,mv)))
    }

    // TrySetCantSelectMoveBattleScript overwrites earlier refusals in this order.
    pub(super) fn move_selection_refusal(&self, dex: &Pokedex, slot: usize) -> Option<Vec<String>> {
        let (name,pp)=self.player.moves.get(slot)?;
        let mv=dex.move_(name)?;let mon=self.player.display_name();let label=move_label(name);
        let mut text=None;
        if self.player_disabled.as_ref().is_some_and(|(n,_)|n==name) {
            text=Some(vec![format!("{mon}'s {label}"),"is disabled!".into()]);
        }
        if self.player_tormented && name!="STRUGGLE" && self.player_last_move.as_ref()==Some(name) {
            text=Some(vec![format!("{mon} can't use the same"),"move in a row due to the TORMENT!".into()]);
        }
        if self.player_taunted>0 && mv.power==0 {
            text=Some(vec![format!("{mon} can't use"),format!("{label} after the TAUNT!")]);
        }
        if self.enemy_imprison && self.enemy.moves.iter().any(|(n,_)|n==name) {
            text=Some(vec![format!("{mon} can't use the"),format!("sealed {label}!")]);
        }
        if self.player.held_behavior()==Some("CHOICE_BAND") {
            if let Some(locked)=self.player_choiced.as_ref().filter(|n|*n!=name) {
                text=Some(vec!["CHOICE BAND's effect allows only".into(),format!("{} to be used!",move_label(locked))]);
            }
        }
        if *pp==0 {text=Some(vec!["There's no PP left for".into(),"this move!".into()]);}
        text
    }

    pub(super) fn show_move_selection_page(&mut self, text: Vec<String>, struggle: bool) {
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        let printer = crate::game::BattleLearnPage::new_selection(&text.join("\\n"), per);
        self.message = text;
        self.typing = false;
        self.typed_frames = 0;
        self.move_selection_page = Some(SingleMoveSelectionPage { struggle, printer, se_left: 0 });
    }

    pub(super) fn begin_selected_move(&mut self, dex: &Pokedex, chart: &TypeChart, name: &str) {
        self.script=self.plan_turn(dex,chart,name);self.script_pos=0;
        self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();
    }

    pub(super) fn player_moves_are_transformed(&self) -> bool {
        self.player_transformed || self.player_fainted_transform
    }
}
