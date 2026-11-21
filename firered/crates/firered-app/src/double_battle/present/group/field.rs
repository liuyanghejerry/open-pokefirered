use super::*;

impl DoubleBattle {
    pub(in crate::double_battle) fn can_help_partner(&self, action: &Action) -> bool {
        let partner = action.slot ^ 1;
        !self.native_absent[battler_index(action.side, partner)]
            && !self.battler(action.side, action.slot).helping_hand
            && !self.battler(action.side, partner).helping_hand
    }

    pub(in crate::double_battle) fn set_perish_song(&mut self) -> bool {
        let mut changed = false;
        for (side, slot) in (0..4).map(battler_at) {
            let b = self.battler_mut(side, slot);
            if b.perish == 0 && b.mon.ability.as_deref() != Some("SOUNDPROOF") {
                // Zero encodes an inactive fuse in the portable battler. The
                // four end-turn prints are the native counts 3, 2, 1, 0.
                b.perish = 4;
                changed = true;
            }
        }
        changed
    }

    pub(in crate::double_battle) fn perish_pressure(&mut self, action: &Action) {
        let user = (action.side, action.slot);
        let cost = (0..4)
            .map(battler_at)
            .filter(|&(s, i)| {
                (s, i) != user && self.battler(s, i).mon.ability.as_deref() == Some("PRESSURE")
            })
            .count() as u8;
        if cost == 0 {
            return;
        }
        // PressurePPLoseOnUsingPerishSong searches for Perish Song itself,
        // independent of the physical slot that selected a calling move.
        let actor = self.battler_mut(user.0, user.1);
        let Some(slot) = actor
            .mon
            .moves
            .iter()
            .position(|(name, _)| name == "PERISH_SONG")
        else {
            return;
        };
        actor.mon.moves[slot].1 = actor.mon.moves[slot].1.saturating_sub(cost);
        if !actor.transformed
            && actor.pre_transform.is_none()
            && actor
                .party_moves
                .get(slot)
                .is_some_and(|m| m.0 == "PERISH_SONG")
        {
            let pp = actor.mon.moves[slot].1;
            self.commit_action_pp(action, Some((slot, pp)));
        }
    }

    pub(super) fn prepare_group_field(&mut self, p: &mut Present, g: &mut Group, mv: &MoveData) {
        let actor = self.prefixed_battler_name(p.action.side, p.action.slot);
        let text = match mv.effect.as_str() {
            "EFFECT_HAZE" => Some((249, "All stat changes were\neliminated!".into())),
            "EFFECT_HELPING_HAND" => {
                let target = self.prefixed_battler_name(p.target.0, p.target.1);
                self.can_help_partner(&p.action).then(|| {
                    self.battler_mut(p.target.0, p.target.1).helping_hand = true;
                    (174, format!("{actor} is ready to\nhelp {target}!"))
                })
            }
            "EFFECT_PERISH_SONG" => {
                self.perish_pressure(&p.action);
                if self.set_perish_song() {
                    for (side, slot) in (0..4).map(battler_at) {
                        if self.battler(side, slot).mon.ability.as_deref() == Some("SOUNDPROOF") {
                            g.field_text.push_back((
                                350,
                                format!(
                                    "{}'s SOUNDPROOF\nblocks PERISH SONG!",
                                    self.prefixed_battler_name(side, slot)
                                ),
                            ));
                        }
                    }
                    Some((
                        254,
                        "All affected POKéMON will\nfaint in three turns!".into(),
                    ))
                } else {
                    None
                }
            }
            _ => {
                let aroma = mv.name == "AROMATHERAPY";
                let blocked = self.heal_party_status(p.action.side, p.action.slot, aroma);
                for slot in blocked {
                    let id = if slot == p.action.slot { 306 } else { 350 };
                    g.field_text.push_back((
                        id,
                        format!(
                            "{}'s SOUNDPROOF\nblocks HEAL BELL!",
                            self.prefixed_battler_name(p.action.side, slot)
                        ),
                    ));
                }
                Some(if aroma {
                    (322, "A soothing aroma wafted\nthrough the area!".into())
                } else {
                    (253, "A bell chimed!".into())
                })
            }
        };
        if let Some(text) = text {
            g.field_text.push_front(text);
            p.pc = Pc::AttackAnimation;
            g.command = Command::Shared;
        } else {
            p.flags |= 0x20;
            g.wait = 32;
            g.caption = Some((13, "But it failed!".into()));
            g.command = Command::End;
        }
    }
}
