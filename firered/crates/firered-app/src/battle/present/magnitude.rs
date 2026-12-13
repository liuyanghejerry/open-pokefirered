//! Native `BattleScript_EffectMagnitude` pre-animation command sequence
//! (`data/battle_scripts_1.s:1679-1688`, BPRE `0x1D7982..0x1D7B52`):
//! `attackstring` -> `ppreduce` -> `magnitudedamagecalculation` -> `pause 32` ->
//! `printstring STRINGID_MAGNITUDESTRENGTH` -> `waitmessage 64` ->
//! underground check -> `accuracycheck` -> `critcalc` -> `damagecalc` ->
//! `typecalc` -> `adjustnormaldamage` -> `attackanimation` handoff.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    Canceler,
    AttackString,
    Pp,
    Roll,
    Pause,
    StrengthText,
    StrengthWait,
    PreHit(u8),
    Accuracy,
    CritCalc,
    DamageCalc,
    DamageType,
    AdjustDamage,
    LaunchAnim(u8),
    DamageReady,
    NoEffectPause,
    NoEffectCommands,
    MissPause,
    MissString,
    WaitMessage,
    Finish,
}

#[derive(Clone)]
pub(super) struct Magnitude {
    pc: Pc,
    level: u8,
    power: u16,
    underground: bool,
    counter: u16,
}

impl Magnitude {
    pub(super) fn phase(&self) -> String {
        format!("{:?}", self.pc)
    }

    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({
            "level": self.level,
            "power": self.power,
            "underground": self.underground,
            "counter": self.counter,
        })
    }
}

impl Present {
    pub(in crate::battle) fn magnitude(b: &Battle, context: native_action::ActionContext) -> Self {
        let mut p = Self::new(b, context);
        p.magnitude = Some(Magnitude {
            pc: Pc::Canceler,
            level: 0,
            power: 0,
            underground: false,
            counter: 0,
        });
        p
    }
}

impl Battle {
    pub(super) fn magnitude_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut m = p.magnitude.take().unwrap();
        let mut out = None;
        match m.pc {
            Pc::Canceler => {
                m.pc = Pc::AttackString;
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
                m.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                m.pc = Pc::Roll;
            }
            Pc::Roll => {
                let (power, level) = self
                    .forced_move_power
                    .take()
                    .map(|p| (p, magnitude_number(p)))
                    .unwrap_or_else(|| magnitude_power(self.rng.next(100)));
                m.power = power;
                m.level = level;
                p.context.present_power = Some(power);
                m.counter = 0;
                m.pc = Pc::Pause;
            }
            Pc::Pause => {
                m.counter += 1;
                if m.counter >= MAGNITUDE_PAUSE_FRAMES as u16 {
                    m.counter = 0;
                    m.pc = Pc::StrengthText;
                }
            }
            Pc::StrengthText => {
                self.present_register(
                    p,
                    Controller::Print(154, format!("MAGNITUDE {}!", m.level)),
                    SharedController::WaitTextPrinter,
                );
                m.counter = 0;
                m.pc = Pc::StrengthWait;
            }
            Pc::StrengthWait => {
                m.counter += 1;
                if m.counter >= MAGNITUDE_WAIT_FRAMES as u16 {
                    m.counter = 0;
                    m.pc = Pc::PreHit(0);
                }
            }
            // Original 0x1D7990..0x1D7B46: goto, cmd25, jumpifstatus3
            // (STATUS3_UNDERGROUND), bicword/orword, setbyte sDMG_MULTIPLIER.
            Pc::PreHit(step) => {
                if step == 2 {
                    m.underground =
                        crate::battle::semi_target_move(self, p.context.player) == Some("DIG");
                }
                m.pc = if step + 1 < 5 {
                    Pc::PreHit(step + 1)
                } else {
                    Pc::Accuracy
                };
            }
            Pc::Accuracy => {
                let hit = if m.underground && !p.context.protected {
                    self.native_single_move_result(0);
                    Ok(())
                } else {
                    self.present_accuracy(dex, chart, &mut p.context)
                };
                if let Err((kind, flags)) = hit {
                    p.miss = Some(kind);
                    p.flags = flags;
                    p.immune = flags & 8 != 0;
                    m.counter = 0;
                    m.pc = Pc::MissPause;
                } else {
                    m.pc = Pc::CritCalc;
                }
            }
            Pc::CritCalc => {
                p.critical = self.present_critical(p.context.player);
                m.pc = Pc::DamageCalc;
            }
            Pc::DamageCalc => {
                let mv = dex.move_(&p.context.current).unwrap();
                let mut base =
                    self.present_base_damage_for_type(p.context.player, mv.type_id, m.power, p.critical);
                if m.underground {
                    base = base.wrapping_mul(2);
                }
                p.damage = base.wrapping_mul(if p.critical { 2 } else { 1 });
                m.pc = Pc::DamageType;
            }
            Pc::DamageType => {
                let flags = self.present_type_flags(dex, chart, &p.context);
                let target = if p.context.target == 0 {
                    &self.player
                } else {
                    &self.enemy
                };
                let levitate = target.ability.as_deref() == Some("LEVITATE");
                let (damage, eff) = if levitate {
                    (0, 0)
                } else {
                    self.present_damage_type(dex, chart, &p.context, p.damage)
                };
                p.damage = damage;
                p.flags = if levitate { flags | 9 } else { flags };
                p.immune = eff == 0 || levitate;
                if levitate {
                    self.native_single_clear_incoming(p.context.target);
                    self.native_last_used_ability = native_action::ability_id(Some("LEVITATE"));
                    p.context.last_used_ability = self.native_last_used_ability;
                }
                self.present_record_type(&mut p.context, p.flags);
                m.pc = Pc::AdjustDamage;
            }
            Pc::AdjustDamage => {
                if p.flags & NO_EFFECT != 0 {
                    // Immunity/Levitate/Wonder Guard: no random spread draw.
                    m.counter = 0;
                    m.pc = Pc::NoEffectPause;
                } else {
                    let (_, eff) = self.present_damage_type(dex, chart, &p.context, 0);
                    self.present_adjust_damage(&mut p.context, p.damage, eff, p.critical);
                    m.pc = Pc::LaunchAnim(0);
                }
            }
            // Original attackanimation (HandleMove -> DoMove(0) -> DoMove(1))
            // takes 2 VBlanks between adjustnormaldamage and gAnimScriptActive.
            Pc::LaunchAnim(step) => {
                m.pc = if step == 0 {
                    Pc::LaunchAnim(1)
                } else {
                    Pc::DamageReady
                };
            }
            Pc::DamageReady => {
                self.native_single_move_result(p.flags);
                let mut steps = vec![Step::AttackStringComplete];
                self.live_strike_execution = true;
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
                steps.push(Step::FinishChosenAction(Box::new(p.context.clone())));
                out = Some(steps);
            }
            Pc::NoEffectPause => {
                m.counter += 1;
                if m.counter >= 32 {
                    m.counter = 0;
                    m.pc = Pc::NoEffectCommands;
                }
            }
            Pc::NoEffectCommands => {
                m.counter += 1;
                if m.counter >= 8 {
                    m.counter = 0;
                    m.pc = Pc::MissString;
                }
            }
            Pc::MissPause => {
                m.counter += 1;
                if m.counter >= 32 {
                    m.counter = 0;
                    m.pc = Pc::MissString;
                }
            }
            Pc::MissString => {
                let target = if p.context.target == 0 {
                    &self.player
                } else {
                    &self.enemy
                };
                let (id, text) = if target.ability.as_deref() == Some("LEVITATE") && p.immune {
                    let name = self.present_name(p.context.target == 0);
                    (201, format!("{name} makes GROUND\nmoves miss with LEVITATE!"))
                } else {
                    self.present_failure_text(p)
                };
                self.present_register(
                    p,
                    Controller::Print(id, text),
                    SharedController::WaitTextPrinter,
                );
                m.counter = 0;
                m.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                m.counter += 1;
                if m.counter >= 64 {
                    m.counter = 0;
                    m.pc = Pc::Finish;
                }
            }
            Pc::Finish => {
                self.native_single_move_result(p.flags);
                out = Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]);
            }
        }
        p.magnitude = Some(m);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_magnitude_rolls_after_attackstring_prints_strength_and_resolves_levitate() {
        let dex = Pokedex::shared();
        let chart = TypeChart::load();
        for levitate in [false, true] {
            let mut b = Battle::new_trainer(
                dex,
                vec![Mon::new(dex, "CHARMANDER", 5, &["MAGNITUDE"])],
                vec![Mon::new(dex, "SQUIRTLE", 5, &["SPLASH"])],
                "RIVAL".into(),
                3,
            );
            b.configure_early_rival(3);
            b.player.speed = 30;
            b.enemy.speed = 10;
            if levitate {
                b.enemy.ability = Some("LEVITATE".into());
            }
            b.text_speed = 1;
            b.anim_on = true;
            b.phase = BattlePhase::Menu;
            b.script = b.begin_live_turn(dex, &chart, "MAGNITUDE", true);
            b.script_pos = 0;
            b.phase = BattlePhase::Resolving { t: 0 };
            b.apply_step_text();

            let rng_at_start = b.rng.calls();
            let mut saw_attack_string_without_roll = false;
            let mut saw_strength_text = false;
            let mut saw_anim = false;
            let mut saw_levitate_text = false;
            for frame in 0..4000 {
                if matches!(b.phase, BattlePhase::Menu) {
                    break;
                }
                if let Some(proj) = b.present_projection() {
                    if proj["script"] == "Magnitude" {
                        if proj["pc"] == "Pp" && b.rng.calls() == rng_at_start {
                            saw_attack_string_without_roll = true;
                        }
                        if proj["pc"] == "StrengthWait" && proj["magnitude"]["level"].as_u64().unwrap_or(0) >= 4 {
                            saw_strength_text = true;
                        }
                    }
                }
                if b.move_anim.as_ref().is_some_and(|a| a.script_label() == "Move_MAGNITUDE") {
                    saw_anim = true;
                }
                if b.message.join(" ").contains("LEVITATE") {
                    saw_levitate_text = true;
                }
                let mut input = InputState::new();
                if b.oak_page.is_some() && frame % 4 == 0 {
                    input.press(GbButton::A);
                }
                b.update(dex, &chart, &input);
            }
            assert!(matches!(b.phase, BattlePhase::Menu), "levitate={levitate} did not settle");
            assert!(saw_attack_string_without_roll, "levitate={levitate}: must not roll before attackstring/pp");
            assert!(saw_strength_text, "levitate={levitate}: must print MAGNITUDE strength line");
            assert_eq!(saw_anim, !levitate, "levitate={levitate}: anim only when affected");
            assert_eq!(saw_levitate_text, levitate, "levitate={levitate}: Levitate text when immune");
            assert_eq!(b.enemy.hp < b.enemy.max_hp, !levitate);
        }
    }
}
