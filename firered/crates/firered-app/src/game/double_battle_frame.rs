//! Double battle's Game boundary: shared RNG, CB1 controllers, CB2 resources,
//! printer/palette/tasks, then ordinary party/learning/result handoff.
use super::*;

impl FireRedGame {
    pub(super) fn update_double_battle_frame(&mut self, input: &InputState) -> bool {
        let Some(db) = self.double_battle.as_mut() else {
            return false;
        };
        if db.connect_native_replacements() {
            // CB2_InitBattle retires field tasks before this battle begins,
            // never in the middle of an individual replacement animation.
            self.native_field_tasks.reset();
        }
        let growth = self.pokedex.growth();
        db.text_speed = self.text_speed;
        db.anim_on = self.battle_anim;
        db.rng = self.rng.clone();
        db.set_native_se_playing(self.sfx.native_se_playing());
        if db.native_opening_startup(
            &mut self.native_field_tasks, &mut self.sfx, &growth,
            &self.dex_seen, &self.dex_caught,
        ) {
            self.rng = db.rng.clone();
            return true;
        }
        let opening_running = db.native_opening_main(
            &mut self.native_field_tasks,
            &mut self.sfx,
            &growth,
            &self.dex_seen,
            &self.dex_caught,
        );
        let party_callback = db.required_party_callback(
            &self.pokedex,
            &self.chart,
            &mut self.native_field_tasks,
            &mut self.sfx,
            &growth,
            &self.dex_seen,
            &self.dex_caught,
        );
        let running =
            opening_running || party_callback || db.update_ui(&self.pokedex, &self.chart, input);
        let bonus = db.pay_day.take_credit();
        if bonus != 0 { self.money = self.money.saturating_add(bonus).min(999_999); }
        self.rng = db.rng.clone();
        if !running {
            let db = self.double_battle.take().unwrap();
            self.finish_double(db);
        }
        self.run_double_battle_cb2(input);
        let seen = self
            .double_battle
            .as_mut()
            .map(|db| {
                let mut seen = db.take_opening_seen();
                seen.extend(db.take_replacement_seen());
                seen
            })
            .unwrap_or_default();
        for (species, personality) in seen {
            self.dex_see_with_personality(&species, personality);
        }
        if let Some((who, mon)) = self
            .double_battle
            .as_ref()
            .and_then(|db| db.move_learning_mon())
        {
            self.party[who] = mon;
            let name = self
                .double_battle
                .as_ref()
                .unwrap()
                .move_learn
                .as_ref()
                .unwrap()
                .1
                .clone();
            self.pending_learns.push((who, name));
            self.battle_move_learning = true;
            self.begin_live_battle_learn_prompt();
            return true;
        }
        if let Some(db) = &self.double_battle {
            self.bag = db.bag.clone();
        }
        true
    }

    /// The existing double BattleMainCB2 tail also runs while learning waits
    /// in CB1. Summary owns a different callback and does not call this tail.
    pub(super) fn run_double_battle_cb2(&mut self, input: &InputState) {
        let growth = self.pokedex.growth();
        if let Some(db) = self.double_battle.as_mut() {
            if db.required_party_runs_battle() {
                db.native_opening_sprite_tail(
                    &mut self.native_field_tasks,
                    &mut self.sfx,
                    &growth,
                    &self.dex_seen,
                    &self.dex_caught,
                );
                db.native_replacement_controllers(
                    &mut self.native_field_tasks,
                    &mut self.sfx,
                    &growth,
                    &self.dex_seen,
                    &self.dex_caught,
                );
                db.required_party_begin_fade();
                db.native_replacement_sprite_tail(
                    &mut self.native_field_tasks,
                    &mut self.sfx,
                    &growth,
                    &self.dex_seen,
                    &self.dex_caught,
                );
            }
            for sound in db.required_party_text_tasks(input, self.sfx.native_se_playing()) {
                match sound {
                    crate::mail_message::Sound::Bgm(id) => { self.sfx.bgm(id); }
                    crate::mail_message::Sound::Se(id) => { self.sfx.play(id); }
                    crate::mail_message::Sound::PauseMusic => { self.sfx.pause_bgm(); }
                    crate::mail_message::Sound::ResumeMusic => { self.sfx.resume_bgm(); }
                }
            }
            db.required_party_video_tail();
            db.required_party_palette_tail();
            for req in db.take_sfx_requests() {
                self.sfx.request(req);
            }
            if db.required_party_runs_battle() {
                let opening_audio = db.native_opening_printer(input, self.sfx.native_se_playing());
                db.native_present_text_printer(input, self.sfx.native_se_playing());
                let learning_audio = self.native_battle_learn.as_mut()
                    .map_or_else(Vec::new, |prompt| prompt.printer(input, self.sfx.native_se_playing()));
                for sound in opening_audio
                    .into_iter()
                    .chain(db.take_native_present_text_audio())
                    .chain(learning_audio)
                {
                    match sound {
                        crate::mail_message::Sound::Bgm(id) => {
                            self.sfx.bgm(id);
                        }
                        crate::mail_message::Sound::Se(id) => {
                            self.sfx.play(id);
                        }
                        crate::mail_message::Sound::PauseMusic => {
                            self.sfx.pause_bgm();
                        }
                        crate::mail_message::Sound::ResumeMusic => {
                            self.sfx.resume_bgm();
                        }
                    }
                }
                if db.has_native_replacement() || db.has_native_opening() {
                    db.native_opening_palette_tail();
                    db.native_replacement_palette_tail();
                    let mut task = self.native_field_tasks.pool.first_active();
                    while task < crate::native_tasks::CAPACITY as u8 {
                        let index = usize::from(task);
                        if self.native_field_tasks.pool.slots[index].active {
                            match self.native_field_tasks.pool.slots[index].function {
                                crate::field_tasks::Function::Battle(function) => {
                                    if db.has_native_opening() {
                                        db.native_opening_task(
                                            task,
                                            function,
                                            &mut self.native_field_tasks,
                                            &mut self.sfx,
                                            &growth,
                                            &self.dex_seen,
                                            &self.dex_caught,
                                        );
                                    } else {
                                        db.native_replacement_task(
                                            task,
                                            function,
                                            &mut self.native_field_tasks,
                                            &mut self.sfx,
                                            &growth,
                                            &self.dex_seen,
                                            &self.dex_caught,
                                        );
                                    }
                                }
                                crate::field_tasks::Function::Dummy => {}
                                _ => unreachable!("field task survived double battle ResetTasks"),
                            }
                        }
                        // Read the live link AFTER the callback, including
                        // same-slot destruction/reallocation in RunTasks.
                        task = self.native_field_tasks.pool.slots[index].next;
                    }
                    db.native_replacement_task_tail(&self.native_field_tasks);
                }
            }
        }
        if let Some(db) = &self.double_battle { self.rng = db.rng.clone(); }
    }

}

#[cfg(test)]
#[path = "double_battle_frame_tests.rs"]
mod tests;
