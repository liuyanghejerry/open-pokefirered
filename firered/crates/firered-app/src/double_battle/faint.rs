//! tryfaintmon's nested Grudge / Destiny Bond calls, before the target movie.
//! Ordinary hits and Pursuit share this owner and the existing HP/faint
//! controllers. EXP and replacement remain with the enclosing action.

use super::{
    battler_at, battler_index, CommittedDoubleStrike, DoubleBattle, DoubleStrikePhase,
    LiveDoubleStrike, PostHpKind, PostHpPlan, Side,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    GrudgeData,
    GrudgeCaption,
    DestinyBond,
    Target,
    Return,
}

pub(super) struct Hit {
    actor: usize,
    target: usize,
    grudge: Option<(usize, String)>,
    destiny_bond: bool,
    phase: Phase,
}

impl DoubleBattle {
    fn prepare_hit_faint(&self, hit: &CommittedDoubleStrike) -> Option<Hit> {
        let p = &hit.prepared;
        let action = &p.action;
        let actor = battler_index(action.side, action.slot);
        let target = battler_index(p.foe_side, p.target_slot);
        let a = self.battler(action.side, action.slot);
        let t = self.battler(p.foe_side, p.target_slot);
        if !hit.ko || t.mon.hp != 0 || self.native_absent[target] {
            return None;
        }
        // Cmd_tryfaintmon and TrySetDestinyBondToHappen: these effects need
        // opposite sides and a living attacker. Absence, PP, substitute and
        // Endure on the attacker do not otherwise veto the child scripts.
        let opposing = action.side != p.foe_side && a.mon.hp != 0;
        let destiny_bond = opposing && t.destiny_bond;
        let grudge = (opposing && t.grudge && p.mv.name != "STRUGGLE")
            .then(|| self.action_move_slot(action))
            .flatten()
            .map(|slot| (slot, a.mon.moves[slot].0.clone()));
        let phase = if grudge.is_some() {
            Phase::GrudgeData
        } else if destiny_bond {
            Phase::DestinyBond
        } else {
            Phase::Target
        };
        Some(Hit {
            actor,
            target,
            grudge,
            destiny_bond,
            phase,
        })
    }

    fn begin_hit_faint(&mut self, call: &Hit) {
        let (side, slot) = battler_at(call.target);
        // The target's faint marker precedes either child; its visual and
        // volatile cleanup wait until both have returned.
        self.native_move_fainted(side, slot);
        if let Some((cell, _)) = &call.grudge {
            let (side, slot) = battler_at(call.actor);
            self.battler_mut(side, slot).mon.moves[*cell].1 = 0;
        }
    }

    fn commit_grudge_pp(&mut self, call: &Hit) {
        let (cell, _) = call.grudge.as_ref().expect("Grudge's physical PP cell");
        let (side, slot) = battler_at(call.actor);
        // Unlike ppreduce, tryfaintmon emits REQUEST_PPMOVEn_BATTLE without
        // MOVE_IS_PERMANENT. Both original controllers always write the
        // party cell, even if Transform or Mimic supplied the battle move.
        if let Some(row) = self.battler_mut(side, slot).party_moves.get_mut(*cell) {
            row.1 = 0;
        }
        if side == Side::Player {
            let index = self.slot_party_index[slot];
            if let Some(row) = self
                .player_party
                .get_mut(index)
                .and_then(|m| m.moves.get_mut(*cell))
            {
                row.1 = 0;
            }
        }
    }

    fn grudge_caption(&self, call: &Hit) -> String {
        let (side, slot) = battler_at(call.actor);
        let actor = self.prefixed_battler_name(side, slot);
        let name = self.move_label(&call.grudge.as_ref().unwrap().1);
        format!("{actor}'s {name} lost\nall its PP due to the GRUDGE!")
    }

    fn destiny_bond_caption(&self, call: &Hit) -> String {
        let (side, slot) = battler_at(call.actor);
        let actor = self.prefixed_battler_name(side, slot);
        let (side, slot) = battler_at(call.target);
        let target = self.prefixed_battler_name(side, slot);
        format!("{target} took\n{actor} with it!")
    }

    pub(super) fn announce_faint_movie(&mut self, id: usize) {
        if self.native_absent[id] {
            return;
        }
        let (side, slot) = battler_at(id);
        self.battler_mut(side, slot).faint_announced = true;
        let name = self.prefixed_battler_name(side, slot);
        self.messages.push(format!("{name} fainted!"));
        self.record_faint_visual(side, slot);
    }

    pub(super) fn commit_destiny_bond(&mut self, actor: usize, source: usize) {
        let (side, slot) = battler_at(actor);
        let a = self.battler_mut(side, slot);
        // datahpupdate ignores Substitute and has PASSIVE_DAMAGE: it adds
        // to Bide's taken damage, but not Counter/Mirror Coat's buckets.
        if a.bide_phase > 0 {
            a.bide_stored = a.bide_stored.saturating_add(u32::from(a.mon.hp));
            a.bide_source = Some(battler_at(source));
        }
        a.mon.hp = 0;
        self.announce_faint_movie(actor);
    }

    /// The parent retains this call across PP, captions, HP and both movies.
    /// Only after Return may its move-end or Pursuit continuation run.
    pub(super) fn tick_hit_faint(&mut self, page: &mut LiveDoubleStrike) -> bool {
        let mut call = if let Some(call) = page.hit_faint.take() {
            call
        } else {
            let Some(call) = self.prepare_hit_faint(page.committed.as_ref().unwrap()) else {
                return true;
            };
            self.begin_hit_faint(&call);
            if call.grudge.is_some() {
                page.hit_faint = Some(call);
                return false; // The emitted PP controller runs next callback.
            }
            call
        };
        match call.phase {
            Phase::GrudgeData => {
                self.commit_grudge_pp(&call);
                call.phase = Phase::GrudgeCaption;
            }
            Phase::GrudgeCaption => {
                let before = self.begin_live_post_stage();
                self.messages.push(self.grudge_caption(&call));
                self.finish_live_post_stage(page, before, DoubleStrikePhase::Faint);
                call.phase = if call.destiny_bond {
                    Phase::DestinyBond
                } else {
                    Phase::Target
                };
            }
            Phase::DestinyBond => {
                if call.destiny_bond {
                    let (side, slot) = battler_at(call.actor);
                    let start = self.battler(side, slot).mon.hp;
                    let caption = self.destiny_bond_caption(&call);
                    let before = self.begin_live_post_stage();
                    self.post_hp_capture = Some(Some(PostHpPlan {
                        actor: call.actor,
                        start,
                        target: 0,
                        kind: PostHpKind::DestinyBond {
                            source: call.target,
                        },
                        caption: Some(caption),
                    }));
                    self.finish_live_post_stage(page, before, DoubleStrikePhase::Faint);
                }
                call.phase = Phase::Target;
            }
            Phase::Target => {
                let before = self.begin_live_post_stage();
                self.announce_faint_movie(call.target);
                self.finish_live_post_stage(page, before, DoubleStrikePhase::Faint);
                call.phase = Phase::Return;
            }
            Phase::Return => return true,
        }
        page.hit_faint = Some(call);
        false
    }

    /// Synchronous spread/multihit callers use the same gates and PP cell.
    /// They don't own live controllers; their outer loop still clears faints.
    pub(super) fn announce_hit_faint(&mut self, hit: &CommittedDoubleStrike) {
        let Some(call) = self.prepare_hit_faint(hit) else {
            return;
        };
        self.begin_hit_faint(&call);
        if call.grudge.is_some() {
            self.commit_grudge_pp(&call);
            self.messages.push(self.grudge_caption(&call));
        }
        if call.destiny_bond {
            self.messages.push(self.destiny_bond_caption(&call));
            self.commit_destiny_bond(call.actor, call.target);
            let (side, slot) = battler_at(call.actor);
            self.present_commit_party_hp(side, slot);
        }
        self.announce_faint_movie(call.target);
        let (side, slot) = battler_at(call.target);
        let target = self.battler_mut(side, slot);
        target.grudge = false;
        target.destiny_bond = false;
    }
}

#[cfg(test)]
mod tests;
