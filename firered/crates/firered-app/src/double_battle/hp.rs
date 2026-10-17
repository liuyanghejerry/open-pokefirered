//! Healthbox snapshots follow resolution pages, independently of live combat data.
use super::*;

pub(super) struct HpCue {
    page: usize,
    after: [u16; 4],
    actors: [Mon; 4],
    instant: [bool; 4],
}

impl DoubleBattle {
    pub(super) fn live_hp(&self) -> [u16; 4] {
        [self.player[0].mon.hp, self.enemy[0].mon.hp, self.player[1].mon.hp, self.enemy[1].mon.hp]
    }

    pub(super) fn begin_hp_presentation(&mut self) {
        let hp = self.live_hp();
        self.hp_shown = Some(hp);
        let actors = self.live_presentation_actors();
        self.hp_actors = Some(actors.clone());
        self.hp_actor_recorded = Some(actors);
        self.hp_owner_recorded = self.actor_revision;
        self.hp_recorded = hp;
        self.hp_target = None;
        self.hp_cues.clear();
    }

    pub(super) fn record_hp_at(&mut self, page: usize) {
        if self.hp_shown.is_none() { return; }
        let after = self.live_hp();
        let actors = self.live_presentation_actors();
        let old = self.hp_actor_recorded.as_ref().expect("presentation actors initialized");
        let changed = std::array::from_fn::<_, 4, _>(|id| self.actor_revision[id] != self.hp_owner_recorded[id]
            || actors[id].species != old[id].species || actors[id].personality != old[id].personality
            || actors[id].max_hp != old[id].max_hp || actors[id].level != old[id].level
            || actors[id].nickname != old[id].nickname || actors[id].status != old[id].status);
        let instant = std::array::from_fn(|id| self.actor_revision[id] != self.hp_owner_recorded[id]
            || actors[id].species != old[id].species || actors[id].personality != old[id].personality
            || actors[id].max_hp != old[id].max_hp);
        if after != self.hp_recorded || changed.iter().any(|changed| *changed) {
            // Spread moves reuse one animation cue for multiple targets.
            // A later target must not rewind already-queued recovery pages.
            let page = match self.hp_cues.last() {
                Some(previous) if page < previous.page => self.messages.len().saturating_sub(1).max(previous.page),
                _ => page,
            };
            self.hp_cues.push(HpCue { page, after, actors: actors.clone(), instant });
            self.hp_recorded = after;
            self.hp_actor_recorded = Some(actors);
            self.hp_owner_recorded = self.actor_revision;
        }
    }

    fn live_presentation_actors(&self) -> [Mon; 4] {
        std::array::from_fn(|id| {
            let battler = self.battler(if id % 2 == 0 { Side::Player } else { Side::Enemy }, id / 2);
            let mut mon = battler.mon.clone();
            mon.status = box_status(battler);
            mon
        })
    }

    pub(super) fn record_actor_at(&mut self, side: Side, slot: usize, page: usize) {
        let id = slot * 2 + usize::from(side == Side::Enemy);
        self.actor_revision[id] = self.actor_revision[id].wrapping_add(1);
        self.record_hp_at(page);
    }

    pub(super) fn displayed_actor(&self, side: Side, slot: usize) -> &Mon {
        let id = slot * 2 + usize::from(side == Side::Enemy);
        self.hp_actors.as_ref().map(|actors| &actors[id]).unwrap_or_else(|| &self.battler(side, slot).mon)
    }

    pub(super) fn displayed_status(&self, side: Side, slot: usize) -> Option<StatusCondition> {
        if let Some(actors) = &self.hp_actors {
            actors[slot * 2 + usize::from(side == Side::Enemy)].status
        } else { box_status(self.battler(side, slot)) }
    }

    pub(super) fn displayed_hp(&self, side: Side, slot: usize) -> u16 {
        let id = slot * 2 + usize::from(side == Side::Enemy);
        self.hp_shown.map(|hp| hp[id]).unwrap_or_else(|| self.battler(side, slot).mon.hp)
    }

    fn start_hp_page(&mut self) {
        if self.hp_target.is_none() {
            if let Some(index) = self.hp_cues.iter().position(|cue| cue.page == 0) {
                let cue = self.hp_cues.remove(index);
                self.hp_actors = Some(cue.actors);
                let shown = self.hp_shown.as_mut().unwrap();
                for id in 0..4 { if cue.instant[id] { shown[id] = cue.after[id]; } }
                self.hp_target = Some(cue.after);
            }
        }
    }

    /// Called after the move animation; input cannot skip a running bar.
    pub(super) fn tick_hp_presentation(&mut self) -> bool {
        if self.hp_shown.is_none() { return false; }
        self.start_hp_page();
        let Some(target) = self.hp_target else { return false; };
        let max = self.hp_actors.as_ref().map(|actors| actors.each_ref().map(|mon| mon.max_hp))
            .unwrap_or_else(|| [self.player[0].mon.max_hp, self.enemy[0].mon.max_hp, self.player[1].mon.max_hp, self.enemy[1].mon.max_hp]);
        let shown = self.hp_shown.as_mut().unwrap();
        for id in 0..4 {
            let step = (max[id] / 32).max(1);
            if shown[id] < target[id] { shown[id] = shown[id].saturating_add(step).min(target[id]); }
            else if shown[id] > target[id] { shown[id] = shown[id].saturating_sub(step).max(target[id]); }
        }
        if *shown == target { self.hp_target = None; }
        true
    }

    /// Direct page callers (headless resolution and explicit page advance)
    /// settle this page; the UI waits for tick_hp_presentation first.
    pub(super) fn advance_hp_page(&mut self) {
        if let Some(target) = self.hp_target.take() { self.hp_shown = Some(target); }
        self.hp_cues.retain_mut(|cue| {
            if cue.page == 0 { self.hp_shown = Some(cue.after); self.hp_actors = Some(cue.actors.clone()); false }
            else { cue.page -= 1; true }
        });
        self.start_hp_page();
    }
}
