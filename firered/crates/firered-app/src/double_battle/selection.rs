//! Selection for double battles.

use super::*;

/// Compatibility sentinel. The native party input adapter translates it to
/// SLOT_CANCEL (7); native slot 6 is CONFIRM, absent from in-battle menus.
pub(super) const BENCH_CANCEL: usize = 6;

impl DoubleBattle {


    /// Menu slot → physical party ID. Switch scripts retain and swap the
    /// side's permutation; menu entry/summary/cancellation only read it.
    pub fn bench_order(&self) -> Vec<usize> {
        self.party_order[side_index(Side::Player)].slots().into_iter()
            .filter(|&id| id < self.player_party.len()).collect()
    }

    pub(super) fn party_repeated_keys(&self, input: &InputState) -> u16 {
        if self.replacement.connected { crate::game::repeated_keys() }
        else { input.pressed_mask() } // standalone rule callers have no ReadKeys service
    }

    /// One actual PartyMenuButtonHandler, including START/DPAD/A/B priority.
    /// Only this boundary maps the compatibility CANCEL index to native 7.
    pub(super) fn bench_button_handler(&mut self, input: &InputState) -> u16 {
        use crate::party_menu::input::CANCEL;
        let before = self.cursor;
        let mut slot = if before == BENCH_CANCEL { CANCEL } else { before as u8 };
        let present = self.bench_order().iter().enumerate().fold(0, |mask, (slot, &index)| {
            let species = self.player_party[index].species_data();
            mask | if species.is_empty() || species == "NONE" { 0 } else { 1 << slot }
        });
        let repeated = self.party_repeated_keys(input);
        let mode = if self.replacement.connected { crate::game::input_button_mode() } else { 0 };
        let result = self.bench_navigation.buttons(&mut slot, present, input.pressed_mask(), repeated,
            crate::mailbox_party_input::lr_from_repeat(mode, repeated));
        self.cursor = if slot == CANCEL { BENCH_CANCEL } else { usize::from(slot) };
        if self.cursor != before {
            self.bench_msg = None;
            self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
        }
        result
    }

    /// Re-capture both active player slots' move info for the move-list
    /// window: each move's max PP and type name (`Mon` carries only the
    /// current PP). Switches, Transform and faint replacements all happen
    /// inside `resolve_turn`, which refreshes this at its end.
    pub(super) fn refresh_move_info(&mut self, dex: &Pokedex) {
        for slot in 0..2 {
            self.move_info[slot] = crate::battle::move_window_info(dex, &self.player[slot].mon);
        }
    }

    /// CheckMoveLimitations includes both opponents' active IMPRISON lists.
    pub(super) fn move_limited(&self, side: Side, slot: usize, name: &str, pp: u8, mv: &firered_data::MoveData) -> bool {
        let b=self.battler(side,slot);
        pp==0 || b.disabled.as_ref().is_some_and(|(n,_)|n==name)
            || (b.tormented && b.last_move.as_deref()==Some(name))
            || (b.taunted>0 && mv.power==0)
            || (0..2).any(|s| {let foe=self.battler(side.other(),s);
                foe.imprison && foe.mon.moves.iter().any(|(n,_)|n==name)})
            || b.encored.as_ref().is_some_and(|(n,_)|n!=name)
            || (b.mon.held_behavior()==Some("CHOICE_BAND")
                && b.choiced.as_ref().is_some_and(|n|n!=name))
    }

    pub(super) fn all_moves_unusable(&self, dex: &Pokedex, side: Side, slot: usize) -> bool {
        self.battler(side,slot).mon.moves.iter().all(|(name,pp)|dex.move_(name)
            .is_none_or(|mv|self.move_limited(side,slot,name,*pp,mv)))
    }

    pub(super) fn struggle_action(&mut self, side: Side, slot: usize) -> Action {
        // AreAllMovesUnusable draws Random() & BIT_FLANK, even if absent.
        let target=(self.rng.next(4) as usize & 2)>>1;
        Action {side,slot,move_name:"STRUGGLE".into(),target,target_side:side.other(),
            is_switch:false,is_item:false,item:None}
    }

    pub(super) fn struggle_execution_target(&mut self, side: Side) -> Option<usize> {
        let foes=self.alive_foes(side);
        if foes.is_empty() {return None;}
        if let Some(lure)=self.followme[side_index(side.other())].filter(|slot|foes.contains(slot)) {
            return Some(lure);
        }
        // HandleAction_UseMove calls GetMoveTarget again for noValidMoves.
        loop {
            let (candidate,slot)=battler_at(self.rng.next(4) as usize);
            if candidate==side.other() && foes.contains(&slot) {return Some(slot);}
        }
    }

    pub(super) fn move_selection_refusal(&self, dex: &Pokedex, slot: usize, index: usize) -> Option<String> {
        let b=&self.player[slot];let (name,pp)=b.mon.moves.get(index)?;
        let mv=dex.move_(name)?;let mon=b.mon.display_name();let label=self.move_label(name);
        let mut text=None;
        if b.disabled.as_ref().is_some_and(|(n,_)|n==name) {text=Some(format!("{mon}'s {label}\nis disabled!"));}
        if b.tormented && name!="STRUGGLE" && b.last_move.as_ref()==Some(name) {text=Some(format!("{mon} can't use the same\nmove in a row due to the TORMENT!"));}
        if b.taunted>0 && mv.power==0 {text=Some(format!("{mon} can't use\n{label} after the TAUNT!"));}
        if (0..2).any(|s| {let foe=&self.enemy[s];foe.imprison && foe.mon.moves.iter().any(|(n,_)|n==name)}) {text=Some(format!("{mon} can't use the\nsealed {label}!"));}
        if b.mon.held_behavior()==Some("CHOICE_BAND") {
            if let Some(locked)=b.choiced.as_ref().filter(|n|*n!=name) {text=Some(format!("CHOICE BAND's effect allows only\n{} to be used!",self.move_label(locked)));}
        }
        if *pp==0 {text=Some("There's no PP left for\nthis move!".into());}
        text
    }

    // ── input ────────────────────────────────────────────────────────────

    /// Pick a move aimed at the opposite side's `target` slot (the picker
    /// opens on the left foe, so this is what every menu pick used to hand
    /// over). When both slots have acted the turn resolves into messages.
    pub fn choose_action(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        move_name: &str,
        target: usize,
    ) {
        self.choose_action_at(dex, chart, slot, move_name, Side::Player.other(), target);
    }

    /// Pick a move for `slot` and aim it at `(target_side, target)` — the
    /// four-cell cursor hands over whichever battler it settled on, the
    /// user's own partner included (HandleInputChooseTarget's A branch,
    /// battle_controller_player.c:339-346, emits the cursor as a battler id).
    pub fn choose_action_at(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        move_name: &str,
        target_side: Side,
        target: usize,
    ) {
        if slot >= self.player.len()
            || !matches!(self.phase, DPhase::Choose { .. }) || self.outcome.is_some() {
            return;
        }
        // The name-only planning API has no physical-cell argument. Resolve
        // the effective Choice Band move and its cell together, once here.
        // The real controller below supplies its actual physical cell and
        // never reconstructs it from a name (including equal move IDs).
        let locked = self.player[slot].choiced.as_ref().filter(|locked| {
            move_name != "STRUGGLE"
                && self.player[slot].mon.held_behavior() == Some("CHOICE_BAND")
                && self.player[slot].mon.moves.iter().any(|m| &m.0 == *locked)
        }).cloned();
        let move_name = locked.as_deref().unwrap_or(move_name);
        let selected = self.player[slot].mon.moves.iter().position(|m| m.0 == move_name);
        self.choose_action_from_cell(dex,chart,slot,move_name,target_side,target,selected);
    }

    pub(super) fn choose_action_from_cell(
        &mut self, dex:&Pokedex, chart:&TypeChart, slot:usize,
        move_name:&str, target_side:Side, target:usize, selected:Option<usize>,
    ) {
        if !matches!(self.phase, DPhase::Choose { .. }) || self.outcome.is_some() {
            return;
        }
        if let Some(action)=self.player[slot].forced_action().cloned() {
            self.pending[slot]=Some(action);self.after_action(dex,chart,slot);return;
        }
        if move_name=="STRUGGLE" && self.all_moves_unusable(dex,Side::Player,slot) {
            self.pending[slot]=Some(self.struggle_action(Side::Player,slot));
            self.after_action(dex,chart,slot);return;
        }
        let has_pp = self.player[slot]
            .mon
            .moves
            .iter()
            .any(|(n, pp)| n == move_name && *pp > 0);
        let struggle=move_name=="STRUGGLE" && self.player[slot].mon.moves.iter().all(|(_,pp)|*pp==0);
        if !has_pp && !struggle {
            return;
        }
        self.controller_move_slots[battler_index(Side::Player,slot)] = selected;
        let needs_target = !dex
            .move_(move_name)
            .map(|m| m.target_user)
            .unwrap_or(false);
        // The ROM's picker hands out the cursor as a battler id: a picked
        // move carries the chosen battler, everything else the user itself
        // (HandleInputChooseMove, battle_controller_player.c:493-500).
        let (target, target_side) = if needs_target {
            (target, target_side)
        } else {
            (slot, Side::Player)
        };
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: move_name.to_string(),
            target,
            target_side,
            is_switch: false,
            is_item: false,
            item: None,
        });
        self.after_action(dex, chart, slot);
    }

    /// The action is in: back to the menu chrome and on to the next battler
    /// (or the turn). Each battler's menu opens with its own bounce —
    /// `HandleInputChooseAction` runs once per active.
    pub(super) fn after_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize) {
        self.action_list = true;
        self.cursor = 0;
        self.picking_target = false;
        self.pending_move = None;
        self.pending_move_slot = None;
        self.move_selection_page=None;
        self.bounce_t = Some(0);
        self.phase = if slot == 0 {
            DPhase::Choose { slot: 1 }
        } else {
            self.resolve_turn(dex, chart);
            DPhase::Resolve
        };
    }

    /// The bag closed with an item used: the battler's action is the item
    /// (`B_ACTION_USE_ITEM`), which spends its turn and runs the item's own
    /// script at its turn-order slot — `BattleScript_PlayerUseItem` is
    /// `moveendcase 15; end`, i.e. nothing at all: the effect already landed
    /// while the bag was open (battle_scripts_2.s:130-132).
    pub(super) fn commit_item_action(&mut self, dex: &Pokedex, chart: &TypeChart, slot: usize, item: &str) {
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: item.to_string(),
            target: slot,
            target_side: Side::Player,
            is_switch: false,
            is_item: true,
            item: None,
        });
        self.after_action(dex, chart, slot);
    }

    pub(super) fn action_move_slot(&self, action:&Action)->Option<usize> {
        let b=self.battler(action.side,action.slot);
        self.current_move_slot.filter(|&(side,slot,_)|side==action.side && slot==action.slot)
            .map(|(_,_,pos)|pos)
            .filter(|&pos|pos<b.mon.moves.len())
            .or_else(||b.mon.moves.iter().position(|(name,_)|name==&action.move_name))
    }
}
