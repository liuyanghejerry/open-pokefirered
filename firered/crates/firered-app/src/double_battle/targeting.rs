//! Targeting for double battles.

use super::*;

/// `sTargetIdentities` (battle_controller_player.c:171): the ring the target
/// cursor walks — player left, player right, opponent right, opponent left.
/// LEFT/UP step one entry back and RIGHT/DOWN one forward
/// (HandleInputChooseTarget, :319 / :360).
pub(super) const TARGET_IDENTITIES: [(Side, usize); 4] = [
    (Side::Player, 0),
    (Side::Player, 1),
    (Side::Enemy, 1),
    (Side::Enemy, 0),
];

impl DoubleBattle {

    pub(super) fn counter_target(&self, action: &Action) -> Option<(Side, usize)> {
        let b = self.battler(action.side, action.slot);
        let (damage, source) = if action.move_name == "MIRROR_COAT" {
            (b.took_spec, b.special_source)
        } else { (b.took_phys, b.physical_source) };
        let (side, slot) = source?;
        if damage == 0 || side == action.side || !self.battler(side, slot).alive() { return None; }
        let target = self.followme[side_index(side)]
            .filter(|&slot| self.battler(side, slot).alive()).unwrap_or(slot);
        Some((side, target))
    }

    /// The occupied slots on the field, in battler-id order
    /// skipping the attacker — the sweep `selectfirstvalidtarget` +
    /// `jumpifnexttargetvalid` walk (battle_script_commands.c:8532-8542,
    /// 6307-6330). EARTHQUAKE-class moves hit the ally *between* the two
    /// foes for a left-side attacker.
    pub(super) fn sweep_targets(&self, side: Side, slot: usize) -> Vec<(Side, usize)> {
        let me = battler_index(side, slot);
        let mut out = Vec::new();
        for i in 0..4usize {
            if i == me {
                continue;
            }
            let (s, sl) = match i {
                0 => (Side::Player, 0),
                1 => (Side::Enemy, 0),
                2 => (Side::Player, 1),
                _ => (Side::Enemy, 1),
            };
            if !self.native_absent[i] {
                out.push((s, sl));
            }
        }
        out
    }

    /// MOVEEND_NEXT_TARGET starts on the actual chosen bank, even on the
    /// right flank. Only the partner's HP is consulted for the second pass.
    pub(super) fn spread_targets(&mut self, action: &Action, mv: &MoveData, one_target: bool) -> Vec<(Side, usize)> {
        if !one_target && mv.target == firered_data::pokedex::TARGET_FOES_AND_ALLY {
            return self.sweep_targets(action.side, action.slot);
        }
        let Some(first) = self.pick_target(action, mv) else { return Vec::new(); };
        let mut targets = vec![first];
        let partner = (first.0, first.1 ^ 1);
        if !one_target && self.battler(partner.0, partner.1).alive() {
            targets.push(partner);
        }
        targets
    }

    /// The battler an action resolves against, in the decomp's order
    /// (HandleAction_UseMove, battle_main.c:4026-4115):
    ///
    /// 1. FOLLOW_ME's lure takes every SELECTED/RANDOM attack from the
    ///    opposite side while it is up and alive (battle_main.c:4027-4033,
    ///    battle_util.c:3067-3071, 3098-3099);
    /// 2. LIGHTNING_ROD draws an Electric move to the holder when that is
    ///    not already the chosen target (battle_main.c:4035-4085,
    ///    battle_util.c:3072-3077) — the attack still lands, with
    ///    "{name}'s LIGHTNING ROD took the attack!" in front of it
    ///    (BattleScript_TookAttack, battle_script_commands.c:888-895);
    /// 3. MOVE_TARGET_RANDOM (THRASH/PETAL_DANCE/OUTRAGE/UPROAR) rolls a
    ///    coin between the two foes instead of honouring the pick
    ///    (battle_main.c:4095-4115);
    /// 4. otherwise the chosen slot, with the remaining living foe standing
    ///    in when it is already down.
    ///
    /// The ROM's branches are exclusive on the ordered side's lure timer:
    /// while a lure is *registered* LIGHTNING_ROD stays out of the way even
    /// if the lure itself has already gone down.
    ///
    /// The pick's own side comes back with the slot: the cursor can settle
    /// on the user's partner (MOVE_TARGET_SELECTED, which is what
    /// `sTargetIdentities`' player entries are for), and redirections are a
    /// move aimed at the *other* side's business — `gBattlerTarget` stands
    /// as the controller emitted it (battle_controller_player.c:339-346).
    pub(super) fn pick_target(&mut self, action: &Action, mv: &MoveData) -> Option<(Side, usize)> {
        let target=self.pick_target_inner(action,mv);
        if let Some(target)=target {self.native_move_target(target);}
        target
    }

    pub(super) fn pick_target_inner(&mut self, action: &Action, mv: &MoveData) -> Option<(Side, usize)> {
        if let Some((side, slot)) = self.obedience_random_target {
            return self.battler(side, slot).alive().then_some((side, slot));
        }
        use firered_data::pokedex::{TARGET_BOTH, TARGET_FOES_AND_ALLY, TARGET_RANDOM, TARGET_SELECTED};
        let t_side = action.target_side;
        if t_side == action.side {
            let slot = action.target.min(1);
            if self.battler(t_side, slot).alive() {
                return Some((t_side, slot));
            }
            // HandleAction_UseMove replaces an absent ally with the foe
            // opposite the ATTACKER's flank, then the other foe if absent.
            // This happens after redirection: do not run Follow Me or
            // Lightning Rod again for the replacement target.
            let foe_side = action.side.other();
            let flank = action.slot.min(1);
            return [flank, flank ^ 1].into_iter()
                .find(|&s| self.battler(foe_side, s).alive())
                .map(|s| (foe_side, s));
        }
        let alive = self.alive_foes(action.side);
        if alive.is_empty() {
            return None;
        }
        let self_picked = mv.target
            & (TARGET_BOTH | TARGET_FOES_AND_ALLY | TARGET_RANDOM | TARGET_SELECTED);
        let lure_side = action.side.other();
        let lure_up = self.followme_active(lure_side);
        // (1) FOLLOW_ME: only the opposite side is lured — its own ally's
        // call never redirects the moves of the same side.
        if self_picked == 0 || mv.target & TARGET_RANDOM != 0 {
            if let Some(lure) = self.followme[side_index(lure_side)] {
                if alive.contains(&lure) {
                    return Some((t_side, lure));
                }
            }
        }
        // (2) LIGHTNING_ROD.
        let electric = mv.move_type == "TYPE_ELECTRIC";
        if electric && !lure_up {
            let chosen_has_lr = self.battler(t_side, action.target).mon.ability.as_deref()
                == Some("LIGHTNING_ROD");
            if !chosen_has_lr {
                if let Some(&slot) = alive
                    .iter()
                    .find(|&&s| {
                        self.battler(t_side, s).mon.ability.as_deref() == Some("LIGHTNING_ROD")
                    })
                {
                    let name = self
                        .battler(t_side, slot)
                        .mon
                        .display_name()
                        .to_string();
                    self.messages.push(format!(
                        "{name}'s LIGHTNING ROD took the attack!"
                    ));
                    return Some((t_side, slot));
                }
            }
        }
        // (3) MOVE_TARGET_RANDOM: `Random() & 1` between the two foes
        // (B_POSITION_OPPONENT/PLAYER_LEFT vs RIGHT).
        if mv.target & TARGET_RANDOM != 0 {
            let roll = self.rng.next(2);
            let slot = if roll & 1 != 0 { 0 } else { 1 };
            let picked = if alive.contains(&slot) { slot } else { slot ^ 1 };
            return Some((t_side, picked));
        }
        // (4) The chosen target, else the foe still standing.
        alive
            .iter()
            .find(|&&s| s == action.target)
            .copied()
            .or_else(|| alive.first().copied())
            .map(|slot| (t_side, slot))
    }

    /// Whether `side` has a FOLLOW_ME lure up this turn.
    pub(super) fn followme_active(&self, side: Side) -> bool {
        self.followme[side_index(side)].is_some()
    }

    /// Whether picking this move needs the target cursor
    /// (HandleInputChooseMove, battle_controller_player.c:470): moves that
    /// choose their own targets — MOVE_TARGET_RANDOM / BOTH / DEPENDS /
    /// FOES_AND_ALLY / OPPONENTS_FIELD / USER — skip it, and so does a board
    /// with at most one other live battler (the game auto-targets there).
    /// The engine's move table carries the same MOVE_TARGET_* bit values.
    pub(super) fn needs_target(&self, dex: &Pokedex, slot: usize, name: &str) -> bool {
        const SELF_PICKED: u8 = 1 | 4 | 8 | 16 | 32 | 64;
        let Some(d) = dex.move_(name) else {
            return false;
        };
        if d.target & SELF_PICKED != 0 {
            return false;
        }
        // CountAliveMonsInBattle(BATTLE_ALIVE_EXCEPT_ACTIVE): the acting
        // slot's ally plus both foes.
        let alive = (0..2).filter(|&s| s != slot && self.player[s].alive()).count()
            + (0..2).filter(|&s| self.enemy[s].alive()).count();
        alive > 1
    }

    /// The cursor the ROM opens target selection with: the foe on the left
    /// unless it is absent (fainted), else the right one
    /// (HandleInputChooseMove, battle_controller_player.c:493-497).
    pub(super) fn default_target(&self) -> usize {
        let left = TARGET_IDENTITIES
            .iter()
            .position(|&(s, sl)| (s, sl) == (Side::Enemy, 0))
            .unwrap_or(0);
        let right = TARGET_IDENTITIES
            .iter()
            .position(|&(s, sl)| (s, sl) == (Side::Enemy, 1))
            .unwrap_or(0);
        if self.enemy[0].alive() {
            left
        } else {
            right
        }
    }

    /// The battler the target cursor sits on, as the picker would hand it
    /// over (`gMultiUsePlayerCursor`, battle_controller_player.c:339-346).
    pub fn target_pick(&self) -> (Side, usize) {
        TARGET_IDENTITIES[self.target_cursor.min(3)]
    }

    /// One D-pad step of the target ring (HandleInputChooseTarget,
    /// battle_controller_player.c:319-434). `step` is ±1 through
    /// `sTargetIdentities`, and a candidate is walked over when it is
    /// 1. the battler being commanded — unless the move is
    ///    MOVE_TARGET_USER_OR_SELECTED, which is allowed to aim at its user,
    /// 2. absent (`gAbsentBattlerFlags`) or down.
    /// The ring is four long, so four steps always close it; when nothing
    /// else is pickable the cursor stays where it is.
    pub(super) fn target_step(&mut self, dex: &Pokedex, slot: usize, name: &str, step: isize) {
        let user_pickable = dex
            .move_(name)
            .map(|m| m.target & firered_data::pokedex::TARGET_USER_OR_SELECTED != 0)
            .unwrap_or(false);
        let mut idx = self.target_cursor.min(3);
        for _ in 0..TARGET_IDENTITIES.len() {
            idx = (idx as isize + step).rem_euclid(TARGET_IDENTITIES.len() as isize) as usize;
            let (side, sl) = TARGET_IDENTITIES[idx];
            if side == Side::Player && sl == slot && !user_pickable {
                continue;
            }
            if !self.battler(side, sl).alive() {
                continue;
            }
            self.target_cursor = idx;
            return;
        }
    }

    /// The ROM blinks the chosen battler's sprite: `SpriteCB_ShowAsMoveTarget`
    /// sets an 8-frame timer and `SpriteCB_BlinkVisible` toggles the sprite's
    /// visibility every time it runs out — visible for the first 8 frames,
    /// dark for the next 8, and so on.
    pub fn target_blink_off(&self, side: Side, slot: usize) -> bool {
        self.picking_target && self.target_pick() == (side, slot) && (self.target_t / 8) % 2 == 1
    }

    /// The chosen battler's healthbox ride: opening the picker hands the box
    /// `DoBounceEffect(gMultiUsePlayerCursor, BOUNCE_HEALTHBOX, 15, 1)` — the
    /// action menu's own ±1 px sine, stepped 15 frames a turn instead of 7
    /// (and every other box's bounce is ended,
    /// battle_controller_player.c:326-338).
    pub fn target_bounce_off(&self) -> i32 {
        if !self.picking_target {
            return 0;
        }
        let index = (128 + 15 * self.target_t as i32).rem_euclid(256) as u8;
        crate::battle::sin_scaled(index, 1)
    }
}
