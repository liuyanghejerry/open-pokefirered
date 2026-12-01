use super::*;

impl FireRedGame {
    /// `ScrCmd_givemon` → `ScriptGiveMon` (`src/script_pokemon_util.c:48-73`):
    /// build the mon with the player's OT, hand it to the party
    /// (`GiveMonToPlayer`, src/pokemon.c:3686-3706) or, the party being full,
    /// to the PC box (`SendMonToPC`, :3708-3741); the answer is
    /// `MON_GIVEN_TO_PARTY`(0) / `MON_GIVEN_TO_PC`(1) / `MON_CANT_GIVE`(2),
    /// and a given mon is registered as seen + caught.
    pub(super) fn run_givemon(&mut self, args: &[&str]) {
        let species = self.species_token(args.first().copied().unwrap_or(""));
        if species.is_empty() || species == "NONE" || self.pokedex.species(&species).is_none() {
            self.vars.set("VAR_RESULT", 2);
            return;
        }
        let level = args.get(1).map(|token| {
            token.strip_prefix("0x").or_else(|| token.strip_prefix("0X"))
                .and_then(|hex| u16::from_str_radix(hex, 16).ok())
                .unwrap_or_else(|| self.token_value(token))
        }).unwrap_or(5).clamp(1, 100) as u8;
        let item = args.get(2).map(|a| self.item_token(a)).unwrap_or_default();
        // `ScriptGiveMon` (`src/script_pokemon_util.c:48-50`) is a plain
        // `CreateMon(mon, species, level, 32, 0, 0, OT_ID_PLAYER_ID, 0)`, so a
        // gift's moves are `CreateBoxMon`'s own `GiveBoxMonInitialMoveset`
        // (src/pokemon.c:1861, :2265): the *initial* set for that level, not the
        // whole learnset. Handing `Mon::new` every row instead put the mon's
        // first four learnset rows in its battle slots (what the EEVEE ball's
        // L25 gift used to get: TACKLE/TAIL WHIP/HELPING HAND/SAND ATTACK,
        // where the ROM has HELPING HAND/SAND ATTACK/GROWL/QUICK ATTACK).
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level(&species, level);
        // CreateBoxMon's nonfixed personality is Random32 (low half first),
        // followed by two Random calls packing HP/Atk/Def and Spe/SpAtk/SpDef
        // into three five-bit IVs each. Creation still consumes these draws
        // when GiveMonToPlayer later discovers that all storage is full.
        let personality = self.rng.next(0x1_0000) | (self.rng.next(0x1_0000) << 16);
        let first = self.rng.next(0x1_0000);
        let second = self.rng.next(0x1_0000);
        let ivs = [first & 31, (first >> 5) & 31, (first >> 10) & 31,
            second & 31, (second >> 5) & 31, (second >> 10) & 31].map(|v| v as u8);
        let mut mon = firered_data::Mon::new_with_ivs(&self.pokedex, &species, level, &moves, ivs);
        mon.apply_personality(personality, &self.pokedex);
        self.stamp_mon_origin(&mut mon);
        mon.shiny = mon.shiny_value() < 8;
        mon.hp = mon.max_hp;
        if item != "NONE" && !item.is_empty() {
            mon.held_item = Some(item);
        }
        let personality = mon.personality;
        let result = if self.party.len() < 6 {
            self.party.push(mon);
            0
        } else {
            match self.pc_store_mon(mon) {
                Some((box_id, pos)) => {
                    self.vars.set("VAR_PC_BOX_TO_SEND_MON", box_id as u16);
                    self.vars.set("VAR_MON_BOX_ID", box_id as u16);
                    self.vars.set("VAR_MON_BOX_POS", pos as u16);
                    1
                }
                None => 2,
            }
        };
        if result != 2 {
            self.dex_catch_with_personality(&species,personality);
        }
        self.vars.set("VAR_RESULT", result);
    }

    // Compatibility entry for existing editor fixtures; both commands use
    // their native creation/receipt path and retain authored learnset data.
    pub(super) fn run_gift_mon(&mut self, args: &[&str], egg: bool) {
        if egg { self.run_giveegg(args.first().copied().unwrap_or("")); }
        else { self.run_givemon(args); }
    }

    /// `SendMonToPC` (`src/pokemon.c:3708-3741`): the first open slot from the
    /// current box onwards, wrapping; `None` when every box is full
    /// (`IN_BOX_COUNT` = 30 slots a box). Also keeps the ROM's
    /// `FLAG_SHOWN_BOX_WAS_FULL_MESSAGE` rule (`:3727-3732`).
    pub(super) fn pc_store_mon(&mut self, mon: firered_data::Mon) -> Option<(usize, usize)> {
        let current = self.pc_box_cursor.min(self.pc_boxes.len().saturating_sub(1));
        let previous_target = self.vars.get("VAR_PC_BOX_TO_SEND_MON");
        self.field_pc.box_to_send_mon = previous_target as u8;
        for step in 0..self.pc_boxes.len() {
            let box_id = (current + step) % self.pc_boxes.len();
            if let Some(pos) = self.pc_boxes[box_id].first_free_slot() {
                if self.pc_boxes[box_id].insert_slot(pos, mon).is_err() { return None; }
                if usize::from(self.field_pc.box_to_send_mon) != box_id {
                    self.clear_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE");
                }
                return Some((box_id, pos));
            }
        }
        None
    }

}
