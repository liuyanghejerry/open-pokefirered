use super::*;

impl FireRedGame {
    /// DoPoisonFieldEffect (field_poison.c): already-fainted poisoned slots
    /// still select FLDPSN_FNT. Eggs are not excluded by SANITY_HAS_SPECIES
    /// here; the subsequent faint task uses SPECIES_OR_EGG to exclude them.
    pub(super) fn do_field_poison_effect(&mut self) -> bool {
        let mut poisoned = false;
        let mut fainted = false;
        for mon in &mut self.party {
            if !mon.species.is_empty() && mon.species != "NONE"
                && mon.status == Some(firered_data::StatusCondition::Poison)
            {
                mon.hp = mon.hp.saturating_sub(1);
                fainted |= mon.hp == 0;
                poisoned = true;
            }
        }
        if poisoned {
            self.sfx.play(firered_data::sfx::SE_FIELD_POISON);
            self.native_field_tasks.pool.create(crate::field_tasks::Function::FieldPoisonEffect, 80);
        }
        fainted
    }

    /// Task_TryFieldPoisonWhiteOut's original state and party cursor live in
    /// priority-80 task data. Process one mon, wait for its actual field box,
    /// then scan again; later members must not be cured before their own turn.
    pub(super) fn run_field_poison_whiteout_task(&mut self, id: u8) {
        let slot = usize::from(id);
        match self.native_field_tasks.pool.slots[slot].data[0] {
            0 => {
                let start = self.native_field_tasks.pool.slots[slot].data[1] as usize;
                for i in start..6 {
                    self.native_field_tasks.pool.slots[slot].data[1] = i as i16;
                    let valid = self.party.get(i).is_some_and(|m| !m.is_egg
                        && !m.species.is_empty() && m.species != "NONE"
                        && m.hp == 0 && m.status == Some(firered_data::StatusCondition::Poison));
                    if !valid { continue; }
                    self.adjust_friendship(i, FriendshipEvent::FaintOutsideBattle);
                    self.party[i].status = None;
                    self.script_strings[0] = self.party[i].display_name().to_string();
                    if !self.native_field_message.hidden() {
                        self.native_field_tasks.pool.slots[slot].data[0] = 1;
                        return;
                    }
                    let text = self.script_run.as_ref().ok_or_else(||
                        "field poison task lost its waiting script".to_string())
                        .and_then(|run| self.prepare_script_field_message(run, "gText_PkmnFainted3"));
                    match text.and_then(|(label, raw)| self.show_script_field_message(
                        raw, false, ScriptEngine::Legacy, Some(label)))
                    {
                        Ok(_) => self.native_field_tasks.pool.slots[slot].data[0] = 1,
                        Err(error) => self.script_field_runtime_fault(error),
                    }
                    return;
                }
                self.native_field_tasks.pool.slots[slot].data[1] = 6;
                self.native_field_tasks.pool.slots[slot].data[0] = 2;
            }
            1 => {
                if self.native_field_message.hidden() {
                    self.native_field_tasks.pool.slots[slot].data[0] = 0;
                }
            }
            2 => {
                let all_fainted = !self.party.iter().take(6).any(|m| !m.is_egg
                    && !m.species.is_empty() && m.species != "NONE" && m.hp > 0);
                self.vars.set("VAR_RESULT", u16::from(all_fainted));
                self.script_lock = true; // ScriptContext_Enable
                if let Some(run) = self.script_run.as_mut() {
                    if run.wait == ScriptWait::FieldPoison { run.wait = ScriptWait::None; }
                }
                self.native_field_tasks.pool.destroy(id);
            }
            _ => {}
        }
    }
}
