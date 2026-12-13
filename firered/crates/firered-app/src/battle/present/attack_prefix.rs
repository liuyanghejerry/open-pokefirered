//! Native pre-animation command sequence for ordinary single-battle hits,
//! multi-hits, status/weather/field moves, and semi-invulnerable turn 1.
//! Owns native `attackstring` printing and exact BPRE v1.0 command-frame RNG
//! timing (`accuracycheck`, `setmultihit`, `critcalc`, `adjustnormaldamage`),
//! then hands off to `dispatch_effect` so all damage, secondary, faint and
//! MoveEnd rules remain in one single authoritative owner.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Damage {
        pre_text: u8,
        pre_crit: u8,
        crit_to_adjust: u8,
        launch: u8,
        accuracy_before_text: bool,
        roll_multi_hit: bool,
    },
    NonDamage {
        pre_text: u8,
        post_text: u8,
        launch: u8,
        check_accuracy: bool,
    },
    SemiInvulnTurn1 {
        wait: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    PreText(u8),
    AttackString,
    Pp,
    RollMultiHit,
    PostText(u8),
    CritCalc,
    DamageWait(u8),
    AdjustDamage,
    LaunchAnim(u8),
    Handoff,
}

#[derive(Clone)]
pub(super) struct AttackPrefix {
    kind: Kind,
    pc: Pc,
    rolled: native_action::PreRolledAttack,
    missed: bool,
}

impl AttackPrefix {
    pub(super) fn phase(&self) -> String {
        format!("{:?}", self.pc)
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": format!("{:?}", self.kind),
            "missed": self.missed,
        })
    }

    fn classify(b: &Battle, player: bool, mv: &firered_data::MoveData) -> Option<Kind> {
        // Exact BPRE v1.0 command-frame profiles measured against retail ROM
        // (`gBattleScriptsForMoveEffects` in `data/battle_scripts_1.s`).
        match mv.effect.as_str() {
            "EFFECT_HIT" => Some(Kind::Damage {
                pre_text: 2,
                pre_crit: 0,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: true,
                roll_multi_hit: false,
            }),
            "EFFECT_RECHARGE" => Some(Kind::Damage {
                pre_text: 3,
                pre_crit: 0,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: true,
                roll_multi_hit: false,
            }),
            "EFFECT_RAMPAGE" => Some(Kind::Damage {
                pre_text: 1,
                pre_crit: 3,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: false,
                roll_multi_hit: false,
            }),
            "EFFECT_FLAIL"
            | "EFFECT_ACCURACY_DOWN_HIT"
            | "EFFECT_SPECIAL_DEFENSE_DOWN_HIT"
            | "EFFECT_ATTACK_UP_HIT"
            | "EFFECT_CONFUSE_HIT" => Some(Kind::Damage {
                pre_text: 4,
                pre_crit: 0,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: true,
                roll_multi_hit: false,
            }),
            "EFFECT_TWISTER" | "EFFECT_FLINCH_MINIMIZE_HIT" => Some(Kind::Damage {
                pre_text: 5,
                pre_crit: 0,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: true,
                roll_multi_hit: false,
            }),
            "EFFECT_ROLLOUT" => Some(Kind::Damage {
                pre_text: 0,
                pre_crit: 5,
                crit_to_adjust: 3,
                launch: 2,
                accuracy_before_text: false,
                roll_multi_hit: false,
            }),
            "EFFECT_DOUBLE_HIT" => Some(Kind::Damage {
                pre_text: 1,
                pre_crit: 10,
                crit_to_adjust: 4,
                launch: 1,
                accuracy_before_text: true,
                roll_multi_hit: false,
            }),
            "EFFECT_MULTI_HIT" => Some(Kind::Damage {
                pre_text: 1,
                pre_crit: 8,
                crit_to_adjust: 4,
                launch: 1,
                accuracy_before_text: true,
                roll_multi_hit: true,
            }),
            "EFFECT_RAIN_DANCE"
            | "EFFECT_SUNNY_DAY"
            | "EFFECT_SANDSTORM"
            | "EFFECT_HAIL"
            | "EFFECT_WISH"
            | "EFFECT_WATER_SPORT"
            | "EFFECT_MUD_SPORT" => Some(Kind::NonDamage {
                pre_text: 0,
                post_text: 1,
                launch: 2,
                check_accuracy: false,
            }),
            "EFFECT_FLATTER" | "EFFECT_SWAGGER" => Some(Kind::NonDamage {
                pre_text: 2,
                post_text: 1,
                launch: 2,
                check_accuracy: true,
            }),
            "EFFECT_ACCURACY_DOWN" => Some(Kind::NonDamage {
                pre_text: 4,
                post_text: 2,
                launch: 2,
                check_accuracy: true,
            }),
            "EFFECT_SEMI_INVULNERABLE" => {
                let releasing = if player {
                    b.invuln_lock.as_deref() == Some(mv.name.as_str()) && b.invuln_phase == 1
                } else {
                    b.enemy_chargeup.as_deref() == Some(mv.name.as_str())
                };
                if !releasing {
                    Some(Kind::SemiInvulnTurn1 { wait: 12 })
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

impl Present {
    pub(in crate::battle) fn attack_prefix(
        b: &Battle,
        context: native_action::ActionContext,
        mv: &firered_data::MoveData,
    ) -> Option<Self> {
        let kind = AttackPrefix::classify(b, context.player, mv)?;
        let initial_pc = match kind {
            Kind::Damage { pre_text, .. } | Kind::NonDamage { pre_text, .. } => {
                if pre_text > 0 {
                    Pc::PreText(pre_text)
                } else {
                    Pc::AttackString
                }
            }
            Kind::SemiInvulnTurn1 { wait } => Pc::PreText(wait),
        };
        let mut p = Self::new(b, context);
        p.attack_prefix = Some(AttackPrefix {
            kind,
            pc: initial_pc,
            rolled: native_action::PreRolledAttack::default(),
            missed: false,
        });
        Some(p)
    }
}

impl Battle {
    fn prefix_target_immune(
        &self,
        dex: &Pokedex,
        chart: &TypeChart,
        ctx: &native_action::ActionContext,
        mv: &firered_data::MoveData,
    ) -> bool {
        let mut target = if ctx.target == 0 {
            self.player.clone()
        } else {
            self.enemy.clone()
        };
        let foresight = if ctx.target == 0 {
            self.player_foresight
        } else {
            self.enemy_foresight
        };
        if foresight && matches!(mv.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
            target
                .type_ids
                .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        let eff = chart.effectiveness(dex, mv.type_id, &target);
        if eff == 0 {
            return true;
        }
        if mv.move_type == "TYPE_GROUND" && target.ability.as_deref() == Some("LEVITATE") {
            return true;
        }
        if matches!(
            (target.ability.as_deref(), mv.move_type.as_str()),
            (Some("VOLT_ABSORB"), "TYPE_ELECTRIC")
                | (Some("WATER_ABSORB"), "TYPE_WATER")
                | (Some("FLASH_FIRE"), "TYPE_FIRE")
        ) {
            return true;
        }
        firered_data::wonder_guard_blocks(dex, chart, mv, &target)
    }

    fn prefix_accuracy_check(&mut self, dex: &Pokedex, ctx: &native_action::ActionContext) -> bool {
        let tutorial =
            self.has_first_battle_tutorial() && ctx.player && self.oak_pages_shown & 2 == 0;
        if tutorial || self.pokedude.is_some() {
            return true;
        }
        if ctx.protected {
            return false;
        }
        match self.future_accuracy_gate(dex, ctx.player, &ctx.current) {
            FutureAccuracyGate::Hit => true,
            FutureAccuracyGate::Miss => false,
            FutureAccuracyGate::Roll(calc) => self.rng.next(100) + 1 <= calc,
        }
    }

    pub(super) fn attack_prefix_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut ap = p.attack_prefix.take().unwrap();
        let mut out = None;
        match ap.pc {
            Pc::PreText(rem) => {
                if let Kind::SemiInvulnTurn1 { .. } = ap.kind {
                    if rem == 12 {
                        self.message.clear();
                        self.clear_native_text();
                    }
                    ap.pc = if rem > 1 {
                        Pc::PreText(rem - 1)
                    } else {
                        Pc::Handoff
                    };
                } else {
                    if rem == 1 {
                        let check_now = match ap.kind {
                            Kind::Damage {
                                accuracy_before_text,
                                ..
                            } => accuracy_before_text,
                            Kind::NonDamage { check_accuracy, .. } => check_accuracy,
                            Kind::SemiInvulnTurn1 { .. } => false,
                        };
                        if check_now {
                            let hit = self.prefix_accuracy_check(dex, &p.context);
                            ap.rolled.accuracy_hit = Some(hit);
                            ap.missed = !hit;
                        }
                    }
                    ap.pc = if rem > 1 {
                        Pc::PreText(rem - 1)
                    } else {
                        Pc::AttackString
                    };
                }
            }
            Pc::AttackString => {
                if p.context.marker
                    & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED)
                    == 0
                {
                    p.context.marker |= native_action::ATTACKSTRING_PRINTED;
                    let text = format!(
                        "{} used\n{}!",
                        self.present_name(p.context.player),
                        self.move_label(&p.context.current)
                    );
                    self.present_register(
                        p,
                        Controller::Print(4, text),
                        SharedController::WaitTextPrinter,
                    );
                }
                ap.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                ap.pc = match ap.kind {
                    Kind::Damage {
                        pre_crit,
                        roll_multi_hit,
                        ..
                    } => {
                        if ap.missed {
                            Pc::Handoff
                        } else if roll_multi_hit {
                            Pc::RollMultiHit
                        } else if pre_crit > 0 {
                            Pc::PostText(pre_crit)
                        } else {
                            Pc::CritCalc
                        }
                    }
                    Kind::NonDamage {
                        post_text, launch, ..
                    } => {
                        if ap.missed {
                            Pc::Handoff
                        } else if post_text > 0 {
                            Pc::PostText(post_text)
                        } else if launch > 0 {
                            Pc::LaunchAnim(launch)
                        } else {
                            Pc::Handoff
                        }
                    }
                    Kind::SemiInvulnTurn1 { .. } => Pc::Handoff,
                };
            }
            Pc::RollMultiHit => {
                if let Some(mv) = dex.move_(&p.context.current) {
                    if let Some(spec) = firered_data::battle::MultiHitSpec::from_move(mv) {
                        ap.rolled.multi_hit_count = Some(spec.count(|| self.rng.next(65536)));
                    }
                }
                let pre_crit = match ap.kind {
                    Kind::Damage { pre_crit, .. } => pre_crit,
                    _ => 0,
                };
                ap.pc = if pre_crit > 0 {
                    Pc::PostText(pre_crit)
                } else {
                    Pc::CritCalc
                };
            }
            Pc::PostText(rem) => match ap.kind {
                Kind::Damage {
                    accuracy_before_text,
                    ..
                } => {
                    if rem == 1 && !accuracy_before_text && ap.rolled.accuracy_hit.is_none() {
                        let hit = self.prefix_accuracy_check(dex, &p.context);
                        ap.rolled.accuracy_hit = Some(hit);
                        ap.missed = !hit;
                    }
                    ap.pc = if ap.missed {
                        Pc::Handoff
                    } else if rem > 1 {
                        Pc::PostText(rem - 1)
                    } else {
                        Pc::CritCalc
                    };
                }
                Kind::NonDamage { launch, .. } => {
                    ap.pc = if rem > 1 {
                        Pc::PostText(rem - 1)
                    } else if launch > 0 {
                        Pc::LaunchAnim(launch)
                    } else {
                        Pc::Handoff
                    };
                }
                Kind::SemiInvulnTurn1 { .. } => ap.pc = Pc::Handoff,
            },
            Pc::CritCalc => {
                let mv = dex.move_(&p.context.current).unwrap();
                let immune = self.prefix_target_immune(dex, chart, &p.context, mv);
                let target = if p.context.target == 0 {
                    &self.player
                } else {
                    &self.enemy
                };
                let rampage = move_effect(mv) == MoveEffect::Rampage;
                if !immune || rampage {
                    if !abilities::crit_immune(target.ability.as_deref()) {
                        ap.rolled.crit_roll = Some(self.rng.next(65536));
                    }
                    let wait = match ap.kind {
                        Kind::Damage { crit_to_adjust, .. } => crit_to_adjust.saturating_sub(1),
                        _ => 0,
                    };
                    ap.pc = if wait > 0 {
                        Pc::DamageWait(wait)
                    } else {
                        Pc::AdjustDamage
                    };
                } else {
                    ap.pc = Pc::Handoff;
                }
            }
            Pc::DamageWait(rem) => {
                ap.pc = if rem > 1 {
                    Pc::DamageWait(rem - 1)
                } else {
                    Pc::AdjustDamage
                };
            }
            Pc::AdjustDamage => {
                ap.rolled.damage_roll = Some(self.rng.next(16) as u8);
                let launch = match ap.kind {
                    Kind::Damage { launch, .. } => launch,
                    _ => 0,
                };
                ap.pc = if launch > 0 {
                    Pc::LaunchAnim(launch)
                } else {
                    Pc::Handoff
                };
            }
            Pc::LaunchAnim(rem) => {
                ap.pc = if rem > 1 {
                    Pc::LaunchAnim(rem - 1)
                } else {
                    Pc::Handoff
                };
            }
            Pc::Handoff => {
                p.context.pre_rolled = Some(ap.rolled);
                let mut steps = vec![Step::AttackStringComplete];
                self.live_strike_execution = true;
                let start = steps.len();
                dispatch_effect(
                    self,
                    dex,
                    chart,
                    &mut steps,
                    p.context.player,
                    p.context.current.clone(),
                    p.context.entry == native_action::Entry::Replay,
                    None,
                    &mut p.context,
                );
                self.live_strike_execution = false;
                if !steps[start..]
                    .iter()
                    .any(|s| matches!(s, Step::AdvanceSingleMultiHit | Step::ArmSinglePresent(_)))
                {
                    steps.push(Step::FinishChosenAction(Box::new(p.context.clone())));
                }
                out = Some(steps);
            }
        }
        p.attack_prefix = Some(ap);
        out
    }
}
