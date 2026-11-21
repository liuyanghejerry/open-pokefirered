//! Target iteration for the four-bank battle scripts. The hit controller
//! returns here at MoveEnd, before the turn owner can award EXP or switch.
use super::*;
mod damage;
mod field;
mod series;
mod status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Both,
    Ground,
    Magnitude,
    Explosion,
    Multi,
    TripleKick,
    BeatUp,
    Dance,
    Stat,
    Charge,
    Field,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Start,
    AttackString,
    Pp,
    Setup,
    UserHp,
    ExplosionMovie,
    Select,
    Accuracy,
    Critical,
    BaseDamage,
    TypeCalc,
    GroundMiss,
    AdjustDamage,
    Member,
    BeatDamage,
    MultiSummary,
    MultiCount,
    MultiEffect,
    BetweenHits,
    AfterBlank,
    Status,
    StatusApply,
    ChargeReady,
    FieldReturn,
    Drain,
    DrainText,
    Shared,
    End,
}

pub(super) struct Group {
    kind: Kind,
    targets: Vec<(Side, usize)>,
    index: usize,
    command: Command,
    wait: u16,
    caption: Option<(u16, String)>,
    movies: u32,
    pub(super) movie_turn: u32,
    hits: u8,
    landed: u8,
    member: usize,
    band: bool,
    damage_state: Option<Box<firered_data::opponent_switch::State>>,
    packet_power: u16,
    type_no_effect: bool,
    empty_move_end: bool,
    partner_pass: bool,
    stat_accuracy: bool,
    status_caption: Option<(u16, String)>,
    field_text: std::collections::VecDeque<(u16, String)>,
}

impl Group {
    pub(super) fn animation_power(&self) -> u16 {
        self.packet_power
    }

    pub(super) fn remaining_animation_hits(&self) -> u8 {
        if matches!(self.kind, Kind::Multi | Kind::TripleKick) {
            self.hits.saturating_sub(self.landed)
        } else {
            0
        }
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"kind": format!("{:?}", self.kind), "command": format!("{:?}", self.command),
            "target_index": self.index, "landed": self.landed, "hit_count": self.hits,
            "party_cursor": self.member, "packet_power": self.packet_power, "animation_turn": self.movie_turn})
    }
}

pub(super) fn semi_multiplier(semi: Option<&str>, name: &str) -> u8 {
    match (semi, name) {
        (None, _) => 1,
        (Some("FLY" | "BOUNCE"), "TWISTER" | "GUST")
        | (Some("DIG"), "EARTHQUAKE" | "MAGNITUDE")
        | (Some("DIVE"), "SURF" | "WHIRLPOOL") => 2,
        (Some("FLY" | "BOUNCE"), "THUNDER" | "SKY_UPPERCUT") => 1,
        _ => 0,
    }
}

impl DoubleBattle {
    pub(in crate::double_battle) fn start_group_move(
        &mut self,
        dex: &Pokedex,
        action: &Action,
        printed: bool,
        paid: bool,
        skipped: Option<(Side, usize)>,
        one_target: bool,
    ) -> bool {
        if !self.live_action_callbacks {
            return false;
        }
        let Some(mv) = dex.move_(&action.move_name) else {
            return false;
        };
        use firered_data::pokedex::{TARGET_BOTH, TARGET_FOES_AND_ALLY};
        let mut kind = match (mv.target, mv.effect.as_str()) {
            (TARGET_FOES_AND_ALLY, "EFFECT_EXPLOSION") => Kind::Explosion,
            (TARGET_FOES_AND_ALLY, "EFFECT_MAGNITUDE") => Kind::Magnitude,
            (TARGET_FOES_AND_ALLY, "EFFECT_TEETER_DANCE") => Kind::Dance,
            (TARGET_FOES_AND_ALLY, _) if mv.power > 0 => Kind::Ground,
            (TARGET_BOTH, _) if mv.power > 0 => Kind::Both,
            (TARGET_BOTH, _) if super::super::effects::parse_stat_effects(&mv.effect).is_some() => {
                Kind::Stat
            }
            (_, "EFFECT_TRIPLE_KICK") => Kind::TripleKick,
            (_, "EFFECT_BEAT_UP") => Kind::BeatUp,
            (
                _,
                "EFFECT_HAZE" | "EFFECT_PERISH_SONG" | "EFFECT_HEAL_BELL" | "EFFECT_HELPING_HAND",
            ) => Kind::Field,
            _ if firered_data::battle::MultiHitSpec::from_move(mv).is_some() => Kind::Multi,
            _ => return false,
        };
        let mut targets = match kind {
            Kind::Dance => (0..4).map(battler_at).collect(),
            Kind::Field => vec![(
                action.side,
                if mv.effect == "EFFECT_HELPING_HAND" {
                    action.slot ^ 1
                } else {
                    action.slot
                },
            )],
            Kind::Both | Kind::Stat => skipped
                .map(|(s, i)| (s, i ^ 1))
                .or_else(|| self.pick_target(action, mv))
                .into_iter()
                .collect(),
            Kind::Multi | Kind::TripleKick | Kind::BeatUp => {
                self.pick_target(action, mv).into_iter().collect()
            }
            _ => self.spread_targets(action, mv, one_target),
        };
        targets.retain(|t| Some(*t) != skipped);
        let Some(&first) = targets.first() else {
            return true;
        };
        let mut release = false;
        if move_effect(mv) == MoveEffect::ChargeUp {
            let actor = self.battler_mut(action.side, action.slot);
            if actor.charging || printed {
                release = true;
                actor.charging = false;
                actor.multiple_turns = false;
                actor.locked_action = None;
            } else {
                kind = Kind::Charge;
                targets.truncate(1);
            }
        }
        let mut p = Present::new(self, action, first, false, printed);
        p.pay = !paid && !printed;
        p.power = u16::from(mv.power);
        if move_effect(mv) == MoveEffect::HpScaled {
            let user = &self.battler(action.side, action.slot).mon;
            p.power = firered_data::battle::hp_scaled_power(mv.power, user.hp, user.max_hp);
        }
        p.group = Some(Group {
            kind,
            targets,
            index: 0,
            command: Command::Start,
            wait: 0,
            caption: None,
            movies: 0,
            movie_turn: u32::from(release),
            hits: 0,
            landed: 0,
            member: 0,
            band: false,
            type_no_effect: false,
            empty_move_end: false,
            status_caption: None,
            field_text: Default::default(),
            damage_state: None,
            packet_power: 0,
            partner_pass: !one_target
                && skipped.is_none()
                && matches!(kind, Kind::Both | Kind::Stat),
            stat_accuracy: false,
        });
        self.queue_native_move_script(p);
        true
    }

    fn group_begin_target(&mut self, p: &mut Present, mv: &MoveData, target: (Side, usize)) {
        p.target = target;
        self.native_target_pass(&p.action, target, mv.type_id);
        self.native_move_result(0);
        p.flags = 0;
        p.raw_damage = 0;
        p.miss = None;
        p.immune = false;
        p.band = false;
        p.critical = false;
        p.healing = false;
        p.full = false;
        p.counter = 0;
        p.start = self.battler(target.0, target.1).mon.hp;
        p.final_hp = p.start;
        p.bar = None;
        p.shown = None;
        p.text_current = true;
    }

    pub(super) fn group_command(
        &mut self,
        page: &mut LiveDoubleStrike,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
    ) -> bool {
        let mut g = p.group.take().unwrap();
        let handled = self.step_group(page, p, &mut g, dex, chart, mv);
        p.group = Some(g);
        handled
    }

    fn step_group(
        &mut self,
        page: &mut LiveDoubleStrike,
        p: &mut Present,
        g: &mut Group,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
    ) -> bool {
        if g.wait != 0 {
            g.wait -= 1;
            return true;
        }
        if let Some((id, text)) = g.caption.take() {
            p.print(id, text);
            g.wait = 64;
            return true;
        }
        match g.command {
            Command::Start => {
                self.group_begin_target(p, mv, g.targets[0]);
                if matches!(g.kind, Kind::Both | Kind::Multi | Kind::BeatUp) {
                    self.present_check_accuracy(p, mv, dex, chart);
                } else if g.kind == Kind::Stat {
                    let target = self.battler(p.target.0, p.target.1);
                    if !target.magic_coat
                        && target.sub_hp == 0
                        && !self.soundproof_blocks(p.target.0, p.target.1, &mv.name)
                    {
                        self.present_check_accuracy(p, mv, dex, chart);
                        g.stat_accuracy = true;
                    }
                }
                g.command = Command::AttackString;
            }
            Command::AttackString => {
                if g.kind == Kind::Charge {
                    p.print(304, String::new());
                } else if p.print {
                    self.record_attack_string(&p.action);
                    let actor = self.prefixed_battler_name(p.action.side, p.action.slot);
                    p.print(4, format!("{actor} used\n{}!", self.move_label(&mv.name)));
                }
                if g.kind == Kind::BeatUp && p.miss.is_none() {
                    g.wait = 32;
                }
                g.command = Command::Pp;
            }
            Command::Pp => {
                if p.pay {
                    let cost = self.move_pp_cost(dex, &p.action);
                    if let Some((slot, value)) = self.pay_action_pp(&p.action, cost) {
                        p.register(p.actor(), Controller::PartyPp(slot, value));
                    }
                }
                g.command = Command::Setup;
            }
            Command::Setup => {
                g.command = Command::Select;
                match g.kind {
                    Kind::Magnitude => {
                        let (power, level) = crate::battle::magnitude_power(self.rng.next(100));
                        p.power = power;
                        g.wait = 32;
                        g.caption = Some((154, format!("MAGNITUDE {level}!")));
                    }
                    Kind::Explosion => {
                        if let Some((side, slot)) = (0..4).map(battler_at).find(|&(s, i)| {
                            abilities::blocks_explosion(self.battler(s, i).mon.ability.as_deref())
                        }) {
                            let holder = self.prefixed_battler_name(side, slot);
                            let actor = self.prefixed_battler_name(p.action.side, p.action.slot);
                            g.caption = Some((
                                13,
                                format!(
                                    "{holder}'s DAMP prevents\n{actor} from using {}!",
                                    self.move_label(&mv.name)
                                ),
                            ));
                            g.command = Command::End;
                        } else {
                            p.target = (p.action.side, p.action.slot);
                            p.shown = Some(0);
                            p.raw_damage = i32::from(self.battler(p.target.0, p.target.1).mon.hp);
                            g.command = Command::UserHp;
                        }
                    }
                    Kind::Both | Kind::Multi | Kind::BeatUp => {
                        if p.miss.is_some() {
                            p.pc = Pc::MissPause;
                            g.command = Command::Shared;
                        } else if !self.group_absorbed(p, g, mv) {
                            g.command = match g.kind {
                                Kind::Multi => {
                                    g.hits = firered_data::battle::MultiHitSpec::from_move(mv)
                                        .unwrap()
                                        .count(|| self.rng.next(65536));
                                    Command::Critical
                                }
                                Kind::BeatUp => Command::Member,
                                _ => Command::Critical,
                            };
                        }
                    }
                    Kind::TripleKick => {
                        g.hits = 3;
                    }
                    Kind::Charge => {
                        p.pc = Pc::AttackAnimation;
                        g.command = Command::Shared;
                    }
                    Kind::Field => self.prepare_group_field(p, g, mv),
                    Kind::Stat => {
                        if p.miss.is_some() {
                            p.pc = Pc::MissPause;
                            g.command = Command::Shared;
                        } else {
                            g.command = Command::Status;
                        }
                    }
                    Kind::Ground | Kind::Dance => {}
                }
            }
            Command::UserHp => {
                self.battler_mut(p.action.side, p.action.slot).mon.hp = 0;
                p.register(p.actor(), Controller::SetHp(0));
                g.command = Command::ExplosionMovie;
            }
            Command::ExplosionMovie => {
                p.target = g.targets[0];
                if self.anim_on {
                    p.register(p.actor(), Controller::HandleMove);
                } else {
                    g.wait = 32;
                }
                g.movies += 1;
                g.command = Command::Select;
            }
            Command::Select => {
                g.empty_move_end = false;
                self.group_begin_target(p, mv, g.targets[g.index]);
                if g.kind == Kind::Dance || g.kind == Kind::Stat {
                    g.command = Command::Status;
                } else if self.soundproof_blocks(p.target.0, p.target.1, &mv.name) {
                    let name = self.prefixed_battler_name(p.target.0, p.target.1);
                    g.caption = Some((
                        13,
                        format!("{name}'s SOUNDPROOF\nblocks {}!", self.move_label(&mv.name)),
                    ));
                    p.pc = Pc::Finish;
                    g.command = Command::Shared;
                } else {
                    g.command = if g.kind == Kind::Explosion {
                        Command::Critical
                    } else {
                        Command::Accuracy
                    };
                }
            }
            Command::Accuracy => {
                let flags = (p.flags, p.miss, p.immune);
                self.present_check_accuracy(p, mv, dex, chart);
                if p.miss.is_some() {
                    if g.kind == Kind::TripleKick && g.landed != 0 {
                        p.flags = 0;
                        p.miss = None;
                        g.wait = 32;
                        g.command = Command::MultiSummary;
                    } else if matches!(g.kind, Kind::Magnitude | Kind::Ground) {
                        g.wait = 32;
                        g.command = Command::GroundMiss;
                    } else {
                        p.pc = Pc::MissPause;
                        g.command = Command::Shared;
                    }
                } else if g.kind == Kind::Explosion {
                    (p.flags, p.miss, p.immune) = flags;
                    p.pc = if p.flags & NO_EFFECT != 0 {
                        Pc::MissString
                    } else {
                        Pc::EffectivenessSound
                    };
                    g.command = Command::Shared;
                } else if !self.group_absorbed(p, g, mv) {
                    g.command = Command::Critical;
                }
            }
            Command::GroundMiss => {
                self.group_ground_miss(p, mv, dex);
                p.pc = Pc::MissString;
                g.command = Command::Shared;
            }
            Command::Critical | Command::BaseDamage | Command::TypeCalc | Command::AdjustDamage => {
                self.group_damage_command(p, g, mv, dex);
            }
            Command::Member
            | Command::BeatDamage
            | Command::MultiSummary
            | Command::MultiCount
            | Command::MultiEffect
            | Command::BetweenHits
            | Command::AfterBlank => {
                self.group_series_command(page, p, g, dex, mv);
            }
            Command::Status | Command::StatusApply => {
                self.group_status_command(page, p, g, dex, chart, mv)
            }
            Command::Drain => {
                p.register(p.target_id(), Controller::HandleBar);
                g.command = Command::DrainText;
            }
            Command::DrainText => {
                self.battler_mut(p.target.0, p.target.1).mon.hp = p.final_hp;
                p.register(p.target_id(), Controller::SetHp(p.final_hp));
                g.caption = g.status_caption.take();
                p.pc = Pc::Finish;
                g.command = Command::Shared;
            }
            Command::ChargeReady => {
                self.native_switch_hitmarker |=
                    firered_data::opponent_switch::native::HITMARKER_CHARGING;
                let actor = self.battler_mut(p.action.side, p.action.slot);
                actor.charging = true;
                actor.multiple_turns = true;
                actor.locked_action = Some(p.action.clone());
                let name = self.prefixed_battler_name(p.action.side, p.action.slot);
                g.caption = Some((84, format!("{name} whipped\nup a whirlwind!")));
                g.command = Command::End;
            }
            Command::FieldReturn => {
                if let Some((id, text)) = g.field_text.pop_front() {
                    p.print(id, text);
                    g.wait = 64;
                } else {
                    g.command = Command::End;
                }
            }
            Command::Shared => match p.pc {
                Pc::AttackAnimation => {
                    if g.movies != 0 {
                        g.movie_turn = g.movies;
                    }
                    if !self.anim_on {
                        g.movies += 1;
                        p.pc = Pc::NoAnimationPause;
                    } else if g.movies != 0
                        && !matches!(g.kind, Kind::Multi | Kind::TripleKick | Kind::BeatUp)
                    {
                        p.pc = Pc::WaitAnimation;
                    } else if p.flags & NO_EFFECT != 0 {
                        p.pc = Pc::NoAnimationPause;
                    } else {
                        p.register(p.actor(), Controller::HandleMove);
                        g.movies += 1;
                        p.pc = Pc::WaitAnimation;
                    }
                }
                Pc::WaitAnimation if g.kind == Kind::Charge => g.command = Command::ChargeReady,
                Pc::WaitAnimation if g.kind == Kind::Field => {
                    if mv.effect == "EFFECT_HAZE" {
                        for (s, i) in (0..4).map(battler_at) {
                            self.battler_mut(s, i).stages = StatStages::default();
                        }
                    }
                    g.command = Command::FieldReturn;
                }
                Pc::WaitAnimation if matches!(g.kind, Kind::Stat | Kind::Dance) => {
                    g.command = Command::StatusApply
                }
                Pc::WaitAnimation if p.flags & NO_EFFECT != 0 => {
                    g.type_no_effect = g.kind == Kind::Both;
                    p.pc = Pc::MissString;
                }
                Pc::Finish => page.phase = DoubleStrikePhase::AfterHit,
                _ => return false,
            },
            Command::End => page.phase = DoubleStrikePhase::AfterHit,
        }
        true
    }

    pub(in crate::double_battle) fn group_active(page: &LiveDoubleStrike) -> bool {
        page.native_present
            .as_ref()
            .is_some_and(|p| p.group.is_some())
    }

    pub(in crate::double_battle) fn return_group_pass(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
    ) -> bool {
        let Some(p) = &mut page.native_present else {
            return false;
        };
        if p.group.is_none() {
            return false;
        }
        self.native_move_target(p.target);
        self.native_move_result(p.flags);
        if page.committed.is_none() && !p.group.as_ref().unwrap().empty_move_end {
            p.group.as_mut().unwrap().empty_move_end = true;
            page.phase = DoubleStrikePhase::ImmunityScan;
            return true;
        }
        if self.return_series_pass(page, dex) {
            return true;
        }
        let p = page.native_present.as_mut().unwrap();
        let g = p.group.as_mut().unwrap();
        if std::mem::take(&mut g.type_no_effect) {
            self.rng.next(100);
        }
        if std::mem::take(&mut g.partner_pass) {
            let partner = (p.target.0, p.target.1 ^ 1);
            if self.battler(partner.0, partner.1).alive() {
                g.targets.push(partner);
            }
        }
        g.index += 1;
        if g.command != Command::End
            && g.targets.get(g.index).is_some_and(|&(s, i)| {
                !matches!(g.kind, Kind::Both | Kind::Stat) || self.battler(s, i).alive()
            })
        {
            self.commit_native_move_pass();
            g.command = Command::Select;
            page.result_cursor = 0;
            page.committed = None;
            page.prepared = None;
            page.hp_bar = None;
            page.phase = DoubleStrikePhase::NativePresent;
            return true;
        }
        if g.kind == Kind::Explosion
            && g.command != Command::End
            && !self.battler(p.action.side, p.action.slot).faint_announced
        {
            g.command = Command::End;
            let actor = p.actor();
            let before = self.begin_live_post_stage();
            self.announce_faint_movie(actor);
            self.finish_live_post_stage(page, before, DoubleStrikePhase::AfterHit);
            return true;
        }
        self.remove_front_message();
        self.faint_pass(dex);
        self.refresh_move_info(dex);
        false
    }
}
