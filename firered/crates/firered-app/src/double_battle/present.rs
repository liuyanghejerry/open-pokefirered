//! Four-bank host for Present, Conversion 2 and group battle scripts. Each
//! script owns its command cursor, selected move and physical PP cell.
//! Script commands run once in CB1, then ascending controllers, then the real
//! animation/text CB2 callbacks. No animation or HP completion is timer guessed.
use super::*;

mod conversion2;
mod group;
use conversion2::Conversion2;

const NO_EFFECT: u8 = 0x29;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    Accuracy,
    AttackString,
    Pp,
    TypeCalc,
    Choice,
    CritCalc,
    DamageCalc,
    DamageType,
    AdjustDamage,
    AttackAnimation,
    NoAnimationPause,
    WaitAnimation,
    EffectivenessSound,
    HitAnimation,
    WaitHit,
    IgnoreSubstitute,
    HealthBar,
    DataHp,
    ResultString,
    ResultWait,
    FullPause,
    FullString,
    MissPause,
    MissString,
    WaitMessage,
    NoEffectAnimation,
    NoEffectPause,
    NoEffectReturn,
    NoEffectCommands,
    DamageTail,
    Finish,
}
#[derive(Clone, Copy, Debug)]
struct AccuracyMiss {
    kind: u8,
    flags: u8,
    immune: bool,
    ability: Option<&'static str>,
}
impl AccuracyMiss {
    fn gate(kind: u8) -> Self {
        Self {
            kind,
            flags: 1,
            immune: false,
            ability: None,
        }
    }
}
#[derive(Clone, Debug)]
enum Controller {
    Idle,
    Print(u16, String),
    WaitPrinter,
    PartyPp(usize, u8),
    HandleMove,
    DoMove(u8),
    HandleBar,
    BarDone,
    SetHp(u16),
    PlaySe(u16),
    HitStart,
    HitBlink(u8),
    WaitMovie,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Movie {
    Main,
    Special,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Callback {
    MainScript,
    MainTail,
    SpecialTail,
}

pub(super) struct Present {
    group: Option<group::Group>,
    conversion2: Option<Conversion2>,
    pub(super) action: Action,
    pub(super) target: (Side, usize),
    slot: Option<usize>,
    chosen: String,
    pc: Pc,
    controllers: [Controller; 4],
    exec: u32,
    flags: u8,
    immune: bool,
    miss: Option<u8>,
    counter: u16,
    print: bool,
    pay: bool,
    power: u16,
    critical: bool,
    damage: u32,
    hp_damage: u32,
    eff: u16,
    band: bool,
    external_exec: u32,
    raw_damage: i32,
    start: u16,
    final_hp: u16,
    healing: bool,
    full: bool,
    party_hp: [u16; 4],
    pub(super) bar: Option<DoubleHpBar>,
    shown: Option<u16>,
    pub(super) text: Option<crate::battle_text::Message>,
    pub(super) text_current: bool,
    movie: Option<Movie>,
    animation: Option<crate::move_anim::MoveAnim<'static>>,
    main_tail: Option<Box<crate::move_anim::MoveAnim<'static>>>,
    sound_timer: [u8; 4],
    ignore_substitute: bool,
    actor_body: bool,
    hit_invisible: bool,
    healthbox_effect: Option<(i16, u8)>,
    healthbox_y: i16,
    choice_draw: Option<u32>,
    last_used_ability: Option<&'static str>,
    last_used_item: Option<String>,
}
impl Present {
    fn new(
        b: &DoubleBattle,
        action: &Action,
        target: (Side, usize),
        replay: bool,
        printed: bool,
    ) -> Self {
        let hp = b.battler(target.0, target.1).mon.hp;
        Self {
            group: None,
            conversion2: None,
            action: action.clone(),
            target,
            slot: b.action_move_slot(action),
            chosen: b
                .current_chosen_move
                .clone()
                .unwrap_or_else(|| action.move_name.clone()),
            pc: Pc::Accuracy,
            controllers: std::array::from_fn(|_| Controller::Idle),
            exec: 0,
            flags: 0,
            immune: false,
            miss: None,
            counter: 0,
            print: !replay && !printed,
            pay: !replay && !printed,
            power: 0,
            critical: false,
            damage: 0,
            hp_damage: 0,
            eff: 10,
            band: false,
            external_exec: 0,
            raw_damage: 0,
            start: hp,
            final_hp: hp,
            healing: false,
            full: false,
            party_hp: std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                b.present_party_hp(side, slot)
            }),
            bar: None,
            shown: None,
            text: None,
            text_current: true,
            movie: None,
            animation: None,
            main_tail: None,
            sound_timer: [0; 4],
            ignore_substitute: false,
            actor_body: false,
            hit_invisible: false,
            healthbox_effect: None,
            healthbox_y: 0,
            choice_draw: None,
            last_used_ability: None,
            last_used_item: None,
        }
    }
    fn actor(&self) -> usize {
        battler_index(self.action.side, self.action.slot)
    }
    fn target_id(&self) -> usize {
        battler_index(self.target.0, self.target.1)
    }
    fn register(&mut self, id: usize, c: Controller) {
        assert!(matches!(self.controllers[id], Controller::Idle));
        self.controllers[id] = c;
        self.exec |= 1 << id;
    }
    fn ack(&mut self, id: usize) {
        self.controllers[id] = Controller::Idle;
        self.exec &= !(1 << id);
    }
    fn print(&mut self, id: u16, text: String) {
        self.register(self.actor(), Controller::Print(id, text));
    }
}

impl DoubleBattle {
    pub(crate) fn set_native_se_playing(&mut self, value: bool) {
        self.native_se_playing = value;
    }
    pub(crate) fn take_native_present_text_audio(&mut self) -> Vec<crate::mail_message::Sound> {
        std::mem::take(&mut self.native_present_text_audio)
    }
    fn present_party_hp(&self, side: Side, slot: usize) -> u16 {
        if side == Side::Player {
            self.player_party
                .get(self.slot_party_index[slot])
                .map_or(self.player[slot].mon.hp, |m| m.hp)
        } else {
            self.battler(side, slot)
                .pre_transform
                .as_ref()
                .map_or(self.battler(side, slot).mon.hp, |m| m.hp)
        }
    }
    pub(super) fn present_commit_party_hp(&mut self, side: Side, slot: usize) {
        let hp = self.battler(side, slot).mon.hp;
        if side == Side::Player {
            if let Some(row) = self.player_party.get_mut(self.slot_party_index[slot]) {
                row.hp = hp;
            }
        }
        if let Some(original) = &mut self.battler_mut(side, slot).pre_transform {
            original.hp = hp;
        }
    }
    fn present_accuracy(
        &mut self,
        p: &Present,
        mv: &MoveData,
        dex: &Pokedex,
        chart: &TypeChart,
    ) -> Result<(), AccuracyMiss> {
        let target = self.battler(p.target.0, p.target.1);
        if target.protected && mv.protect_affected {
            return Err(AccuracyMiss::gate(1));
        }
        if self.sure_hit(&p.action, p.target.0, p.target.1) {
            return Ok(());
        }
        if target.semi_move().is_some() && group::semi_multiplier(target.semi_move(), &mv.name) == 0 {
            return Err(AccuracyMiss::gate(0));
        }
        if mv.effect == "EFFECT_ALWAYS_HIT" || mv.effect == "EFFECT_VITAL_THROW" {
            return Ok(());
        }
        let actor = self.battler(p.action.side, p.action.slot);
        let chance = firered_data::battle::status_accuracy(
            &actor.mon,
            actor.stages.accuracy,
            &target.mon,
            target.stages.evasion,
            target.foresight,
            self.eff_weather(),
            mv.accuracy,
            is_physical_type(mv),
        );
        if self.rng.next(100) + 1 <= chance {
            Ok(())
        } else {
            // CheckWonderGuardAndLevitate classifies the failed random
            // comparison; the following JumpIfMoveFailed owns register
            // clearing (not this helper, and not MoveEnd).
            let spread = matches!(mv.target, firered_data::pokedex::TARGET_BOTH | firered_data::pokedex::TARGET_FOES_AND_ALLY);
            let ordinary = if spread { 2 } else { 0 };
            if mv.power == 0 || mv.name == "STRUGGLE" { return Err(AccuracyMiss::gate(ordinary)); }
            let target = self.battler(p.target.0, p.target.1);
            if target.mon.ability.as_deref() == Some("LEVITATE") && mv.move_type == "TYPE_GROUND" {
                return Err(AccuracyMiss { ability: Some("LEVITATE"), ..AccuracyMiss::gate(4) });
            }
            let mut mon = target.mon.clone();
            if target.foresight {
                mon.type_ids
                    .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
            }
            let effect = chart.effectiveness(dex, mv.type_id, &mon);
            let immune = effect == 0;
            let wg = mon.ability.as_deref() == Some("WONDER_GUARD") && effect <= 10;
            Err(AccuracyMiss {
                kind: if wg { 3 } else { ordinary },
                flags: 1 | if immune { 8 } else { 0 },
                immune,
                ability: wg.then_some("WONDER_GUARD"),
            })
        }
    }
    fn present_check_accuracy(
        &mut self,
        p: &mut Present,
        mv: &MoveData,
        dex: &Pokedex,
        chart: &TypeChart,
    ) {
        match self.present_accuracy(p, mv, dex, chart) {
            Ok(()) => {
                p.miss = None;
                p.flags = 0;
                p.immune = false;
            }
            Err(miss) => {
                self.native_clear_incoming(p.target);
                p.miss = Some(miss.kind);
                p.flags = miss.flags;
                p.immune = miss.immune;
                p.last_used_ability = miss.ability;
            }
        }
    }
    fn present_type(&mut self, p: &mut Present, dex: &Pokedex, chart: &TypeChart, mv: &MoveData) {
        let target = self.battler(p.target.0, p.target.1);
        let mut mon = target.mon.clone();
        if target.foresight {
            mon.type_ids
                .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        p.eff = chart.effectiveness(dex, mv.type_id, &mon);
        p.flags = if p.eff == 0 {
            8
        } else if p.eff < 10 {
            4
        } else if p.eff > 10 {
            2
        } else {
            0
        };
        if mon.ability.as_deref() == Some("WONDER_GUARD") && p.eff <= 10 {
            p.flags |= 1;
            p.miss = Some(3);
            p.last_used_ability = Some("WONDER_GUARD");
        }
        p.immune = p.flags & 8 != 0;
        // Typecalc clears these registers for Wonder Guard. Pure matrix
        // immunity is only DOESNT_AFFECT: accuracy/JumpIfMoveFailed was
        // earlier, so full-HP/damage Ghost branches retain their old type.
        if p.flags & 1 != 0 {
            self.native_clear_incoming(p.target);
        }
    }
    fn present_pp(&mut self, p: &mut Present) {
        if !p.pay {
            return;
        }
        let Some(slot) = p.slot else {
            return;
        };
        let target = self.battler(p.target.0, p.target.1);
        let cost = 1 + u8::from(
            p.actor() != p.target_id() && target.mon.ability.as_deref() == Some("PRESSURE"),
        );
        let actor = self.battler_mut(p.action.side, p.action.slot);
        let Some(entry) = actor.mon.moves.get_mut(slot) else {
            return;
        };
        if entry.1 == 0 {
            return;
        }
        entry.1 = entry.1.saturating_sub(cost);
        let value = entry.1;
        let permanent = !actor.transformed
            && actor.pre_transform.is_none()
            && actor.party_moves.get(slot).is_some_and(|m| m.0 == entry.0);
        if permanent {
            p.register(p.actor(), Controller::PartyPp(slot, value));
        }
    }
    fn present_critical(&mut self, p: &Present, mv: &MoveData) -> bool {
        let actor = self.battler(p.action.side, p.action.slot);
        let target = self.battler(p.target.0, p.target.1);
        if abilities::crit_immune(target.mon.ability.as_deref()) {
            return false;
        }
        let held = match actor.mon.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if actor.mon.species == "CHANSEY" => 2,
            Some("STICK") if actor.mon.species == "FARFETCHD" => 2,
            _ => 0,
        };
        let stage = crit_stage(actor.focus_energy, move_high_crit(&mv.effect))
            .saturating_add(held)
            .min(4);
        crit_rolls(stage, self.rng.next(65536))
    }
    fn present_base(&self, p: &Present) -> u32 {
        let a = self.battler(p.action.side, p.action.slot);
        let d = self.battler(p.target.0, p.target.1);
        // CountAliveMonsInBattle counts absence, not live HP. A zero-HP
        // battler remains on the field until its faint controller clears it.
        let double_reflect = (0..2).all(|slot| !self.battler(p.target.0, slot).fainted);
        let damage = crate::battle::present_damage::normal_base_damage(
            &a.mon,
            &a.stages,
            a.status,
            &d.mon,
            &d.stages,
            d.status,
            p.power,
            p.critical,
            p.action.side == Side::Player && self.badges.atk,
            p.target.0 == Side::Player && self.badges.def,
            self.reflect[side_index(p.target.0)] != 0,
            double_reflect,
        )
        .wrapping_mul(if p.critical { 2 } else { 1 });
        if a.helping_hand {
            damage.wrapping_mul(15) / 10
        } else {
            damage
        }
    }
    fn present_damage_type(
        &self,
        p: &Present,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
    ) -> u32 {
        let actor = self.battler(p.action.side, p.action.slot);
        let target = self.battler(p.target.0, p.target.1);
        let mut mon = target.mon.clone();
        if target.foresight {
            mon.type_ids
                .retain(|t| Some(*t) != dex.type_id("TYPE_GHOST"));
        }
        let mut damage = p.damage;
        if actor.mon.type_ids.contains(&mv.type_id) {
            damage = damage.wrapping_mul(15) / 10;
        }
        damage = chart.modulate_damage(dex, mv.type_id, &mon, damage);
        if damage != 0 {
            damage =
                firered_data::battle::apply_authored_damage_rules(damage, &actor.mon, &mon, mv);
            let percent = firered_data::studio_abilities::damage_percent(
                100,
                &actor.mon,
                &mon,
                mv,
                true,
                self.eff_weather(),
            );
            let percent = firered_data::studio_items::held_damage_percent(
                percent,
                &actor.mon,
                &mon,
                mv,
                true,
                self.eff_weather(),
            );
            damage = (u64::from(damage) * u64::from(percent) / 100).min(u64::from(u32::MAX)) as u32;
        }
        damage
    }
    fn present_prepared(&self, p: &Present, mv: &MoveData) -> PreparedDoubleStrike {
        PreparedDoubleStrike {
            action: p.action.clone(),
            mv: mv.clone(),
            mv_use: mv.clone(),
            foe_side: p.target.0,
            target_slot: p.target.1,
            dmg: p.raw_damage as u32,
            eff: p.eff,
            fixed_damage: None,
            actor_name: self
                .battler(p.action.side, p.action.slot)
                .mon
                .display_name()
                .to_owned(),
            def_name: self
                .battler(p.target.0, p.target.1)
                .mon
                .display_name()
                .to_owned(),
            broken_screen: None,
            ohko_result: None,
            ohko_effectiveness: None,
            focus_banded: p.band,
            critical: p.critical,
        }
    }
    fn present_failure(&self, p: &Present) -> (u16, String) {
        let target = self.prefixed_battler_name(p.target.0, p.target.1);
        if p.flags & 8 != 0 && p.miss.unwrap_or(0) <= 2 {
            (27, format!("It doesn't affect\n{target}…"))
        } else if p.miss == Some(1) {
            (24, format!("{target}\nprotected itself!"))
        } else if p.miss == Some(4) {
            (332, format!("{target} makes GROUND\nmoves miss with LEVITATE!"))
        } else if p.miss == Some(2) {
            (345, format!("{target} avoided\nthe attack!"))
        } else if p.miss == Some(3) || p.miss.is_none() && p.flags & 1 != 0 {
            (26, format!("{target} avoided\ndamage with WONDER GUARD!"))
        } else {
            (
                23,
                format!(
                    "{}'s\nattack missed!",
                    self.prefixed_battler_name(p.action.side, p.action.slot)
                ),
            )
        }
    }
    pub(super) fn start_native_present(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        replay: bool,
        printed: bool,
    ) {
        let mv = dex.move_(&action.move_name).expect("Present data");
        let Some(target) = self.pick_target(action, mv) else {
            return;
        };
        let p = Present::new(self, action, target, replay, printed);
        if !self.live_action_callbacks {
            self.present_eager(dex, chart, p, mv);
            return;
        }
        self.queue_native_move_script(p);
    }

    fn queue_native_move_script(&mut self, p: Present) {
        // One placeholder occupies the action's queue position. Native print
        // commands replace it; subsequent actions remain suspended by this owner.
        let position = self.messages.len();
        self.messages.push(String::new());
        let printer = crate::game::BattleLearnPage::new_script_wait(
            "",
            1,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::NativePresent;
        page.native_present = Some(p);
        self.live_strike = Some(page);
    }
    fn present_eager(&mut self, dex: &Pokedex, chart: &TypeChart, mut p: Present, mv: &MoveData) {
        self.present_check_accuracy(&mut p, mv, dex, chart);
        if p.print {
            self.record_attack_string(&p.action);
            self.messages.push(format!(
                "{} used\n{}!",
                self.prefixed_battler_name(p.action.side, p.action.slot),
                self.move_label(&p.action.move_name)
            ));
        }
        self.present_pp(&mut p);
        self.present_controllers(&mut p, None);
        if p.miss.is_some() {
            let (_, text) = self.present_failure(&p);
            self.messages.push(text);
            self.present_move_end_target(&p);
            return;
        }
        self.present_type(&mut p, dex, chart, mv);
        self.present_choose(&mut p);
        if p.healing {
            if !p.full && p.flags & NO_EFFECT == 0 {
                let checkpoint = self.animation_checkpoint();
                let mut packet = mv.clone();
                packet.power = 0;
                self.queue_move_animation_packet_at(
                    &p.action,
                    p.target.0,
                    p.target.1,
                    &packet,
                    checkpoint,
                    Some(p.raw_damage),
                );
                self.battler_mut(p.target.0, p.target.1).mon.hp = p.final_hp;
                self.present_commit_party_hp(p.target.0, p.target.1);
            }
            let text = if p.full {
                format!(
                    "{}'s\nHP is full!",
                    self.prefixed_battler_name(p.target.0, p.target.1)
                )
            } else {
                format!(
                    "{} regained\nhealth!",
                    self.prefixed_battler_name(p.target.0, p.target.1)
                )
            };
            self.messages.push(text);
            self.present_move_end_target(&p);
            return;
        }
        p.critical = self.present_critical(&p, mv);
        p.damage = self.present_base(&p);
        p.damage = self.present_damage_type(&p, dex, chart, mv);
        self.present_adjust(&mut p);
        if p.flags & NO_EFFECT != 0 {
            let (_, text) = self.present_failure(&p);
            self.messages.push(text);
            self.present_move_end_target(&p);
            return;
        }
        let hit = self.present_prepared(&p, mv);
        let damage = p.raw_damage;
        let checkpoint = self.animation_checkpoint();
        let mut packet = mv.clone();
        packet.power = p.power.min(255) as u8;
        self.queue_move_animation_packet_at(
            &p.action,
            p.target.0,
            p.target.1,
            &packet,
            checkpoint,
            Some(damage),
        );
        let mut hit = self.commit_strike_hp(hit);
        if p.flags & 0x40 != 0 {
            hit.results
                .insert(0, format!("{} endured the hit!", hit.prepared.def_name));
        } else if p.flags & 0x80 != 0 {
            hit.results.insert(0, "The FOCUS BAND saved it!".into());
        }
        if hit.prepared.critical {
            self.messages.push("A critical hit!".into());
        }
        self.messages.extend(hit.results.iter().cloned());
        self.finish_strike_effects(dex, hit, &mut 0);
        self.present_commit_party_hp(p.target.0, p.target.1);
        self.present_move_end_target(&p);
    }
    fn present_choose(&mut self, p: &mut Present) {
        let draw = self.rng.next(256);
        p.choice_draw = Some(draw);
        p.power = if draw < 102 {
            40
        } else if draw < 178 {
            80
        } else if draw < 204 {
            120
        } else {
            0
        };
        if p.power == 0 {
            let mon = &self.battler(p.target.0, p.target.1).mon;
            p.healing = true;
            p.full = mon.hp == mon.max_hp;
            p.raw_damage = -i32::from((mon.max_hp / 4).max(1));
            if !p.full {
                p.flags &= !8;
            }
            p.final_hp = if p.full || p.flags & NO_EFFECT != 0 {
                p.start
            } else {
                mon.hp.wrapping_sub(p.raw_damage as u16).min(mon.max_hp)
            };
        }
    }
    fn present_adjust(&mut self, p: &mut Present) {
        let raw = firered_data::damage_spread(p.damage, self.rng.next(16) as u8);
        let target = self.battler(p.target.0, p.target.1);
        let held = target.mon.held_behavior() == Some("FOCUS_BAND");
        let hp = target.mon.hp;
        let sub = target.sub_hp;
        let endured = target.endured;
        let held_item = target.mon.held_item.clone();
        p.hp_damage = raw;
        p.band |= held && self.rng.next(100) < 10;
        p.raw_damage = if sub == 0 && (endured || p.band) && u32::from(hp) <= raw {
            p.flags |= if endured { 0x40 } else { 0x80 };
            if !endured {
                p.last_used_item = held_item;
            }
            i32::from(hp.wrapping_sub(1))
        } else {
            raw as i32
        };
        p.final_hp = if sub != 0 {
            hp
        } else {
            hp.saturating_sub((p.raw_damage as u32).min(u32::from(u16::MAX)) as u16)
        };
    }
    fn present_script(
        &mut self,
        page: &mut LiveDoubleStrike,
        p: &mut Present,
        dex: &Pokedex,
        chart: &TypeChart,
        mv: &MoveData,
    ) {
        if p.exec | p.external_exec != 0 {
            return;
        }
        if p.conversion2.is_some() {
            self.conversion2_script(page, p, dex);
            return;
        }
        if p.group.is_some() && self.group_command(page, p, dex, chart, mv) {
            return;
        }
        match p.pc {
            Pc::Accuracy => {
                self.present_check_accuracy(p, mv, dex, chart);
                p.pc = Pc::AttackString;
            }
            Pc::AttackString => {
                if p.print {
                    self.record_attack_string(&p.action);
                    p.print(
                        4,
                        format!(
                            "{} used\n{}!",
                            self.prefixed_battler_name(p.action.side, p.action.slot),
                            self.move_label(&p.action.move_name)
                        ),
                    );
                }
                p.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p);
                p.pc = if p.miss.is_some() {
                    Pc::MissPause
                } else {
                    Pc::TypeCalc
                };
            }
            Pc::TypeCalc => {
                self.present_type(p, dex, chart, mv);
                p.pc = Pc::Choice;
            }
            Pc::Choice => {
                self.present_choose(p);
                p.pc = if !p.healing {
                    Pc::CritCalc
                } else if p.full {
                    Pc::FullPause
                } else {
                    Pc::AttackAnimation
                };
            }
            Pc::CritCalc => {
                p.critical = self.present_critical(p, mv);
                p.pc = Pc::DamageCalc;
            }
            Pc::DamageCalc => {
                p.damage = self.present_base(p);
                p.pc = Pc::DamageType;
            }
            Pc::DamageType => {
                p.damage = self.present_damage_type(p, dex, chart, mv);
                p.pc = Pc::AdjustDamage;
            }
            Pc::AdjustDamage => {
                self.present_adjust(p);
                p.pc = if p.flags & NO_EFFECT != 0 {
                    Pc::NoEffectAnimation
                } else {
                    Pc::AttackAnimation
                };
            }
            Pc::AttackAnimation => {
                if !self.anim_on || p.flags & NO_EFFECT != 0 {
                    p.counter = 0;
                    p.pc = Pc::NoAnimationPause;
                } else {
                    p.register(p.actor(), Controller::HandleMove);
                    p.pc = Pc::WaitAnimation;
                }
            }
            Pc::NoAnimationPause => {
                p.counter += 1;
                if p.counter >= 32 {
                    p.counter = 0;
                    p.pc = Pc::WaitAnimation;
                }
            }
            Pc::WaitAnimation => {
                p.pc = if p.healing {
                    Pc::IgnoreSubstitute
                } else {
                    Pc::EffectivenessSound
                };
            }
            Pc::EffectivenessSound => {
                if p.flags & 1 == 0 && p.flags & (8 | 0x20) == 0 {
                    p.register(
                        p.target_id(),
                        Controller::PlaySe(if p.flags & 2 != 0 {
                            firered_data::sfx::SE_SUPER_EFFECTIVE
                        } else if p.flags & 4 != 0 {
                            firered_data::sfx::SE_NOT_EFFECTIVE
                        } else {
                            firered_data::sfx::SE_EFFECTIVE
                        }),
                    );
                }
                p.pc = Pc::HitAnimation;
            }
            Pc::HitAnimation => {
                if p.flags & NO_EFFECT == 0 {
                    p.register(p.target_id(), Controller::HitStart);
                }
                p.pc = Pc::WaitHit;
            }
            Pc::WaitHit => {
                p.pc = Pc::HealthBar;
            }
            Pc::IgnoreSubstitute => {
                p.ignore_substitute = true;
                p.pc = Pc::HealthBar;
            }
            Pc::HealthBar => {
                if p.flags & NO_EFFECT == 0 {
                    if !p.healing && self.battler(p.target.0, p.target.1).sub_hp > 0 {
                        // The ordinary substitute caption/fade owner owns the
                        // target's doll, without emitting a body HP packet.
                        page.prepared = Some(self.present_prepared(p, mv));
                        p.pc = Pc::DamageTail;
                        page.phase = DoubleStrikePhase::AnimationController;
                        return;
                    } else {
                        p.register(p.target_id(), Controller::HandleBar);
                    }
                }
                p.pc = Pc::DataHp;
            }
            Pc::DataHp => {
                if p.healing {
                    if p.flags & NO_EFFECT == 0 {
                        self.battler_mut(p.target.0, p.target.1).mon.hp = p.final_hp;
                        p.ignore_substitute = false;
                        p.register(p.target_id(), Controller::SetHp(p.final_hp));
                    }
                    p.pc = Pc::ResultString;
                } else {
                    page.prepared = Some(self.present_prepared(p, mv));
                    p.pc = Pc::DamageTail;
                    page.hp_bar = p.bar.take();
                    page.phase = DoubleStrikePhase::DataHp;
                }
            }
            Pc::ResultString => {
                p.print(
                    75,
                    format!(
                        "{} regained\nhealth!",
                        self.prefixed_battler_name(p.target.0, p.target.1)
                    ),
                );
                p.pc = Pc::ResultWait;
            }
            Pc::ResultWait | Pc::WaitMessage => {
                p.counter += 1;
                if p.counter >= 64 {
                    p.counter = 0;
                    p.pc = Pc::Finish;
                }
            }
            Pc::FullPause | Pc::MissPause => {
                p.counter += 1;
                if p.counter >= 32 {
                    p.counter = 0;
                    p.pc = if p.pc == Pc::FullPause {
                        Pc::FullString
                    } else {
                        Pc::MissString
                    };
                }
            }
            Pc::FullString => {
                p.print(
                    76,
                    format!(
                        "{}'s\nHP is full!",
                        self.prefixed_battler_name(p.target.0, p.target.1)
                    ),
                );
                p.pc = Pc::ResultWait;
            }
            Pc::MissString => {
                let (id, text) = self.present_failure(p);
                p.print(id, text);
                p.pc = Pc::WaitMessage;
            }
            Pc::NoEffectAnimation => {
                p.pc = Pc::NoEffectPause;
            }
            Pc::NoEffectPause => {
                p.counter += 1;
                if p.counter >= 32 {
                    p.counter = 0;
                    p.pc = Pc::NoEffectReturn;
                }
            }
            Pc::NoEffectReturn => {
                p.pc = Pc::NoEffectCommands;
            }
            Pc::NoEffectCommands => {
                p.counter += 1;
                if p.counter >= 8 {
                    p.counter = 0;
                    p.pc = Pc::MissString;
                }
            }
            Pc::DamageTail => {}
            Pc::Finish => {
                self.remove_front_message();
                page.phase = DoubleStrikePhase::AfterHit;
            }
        }
    }
    fn present_move_end_target(&mut self, p: &Present) {
        // The native director supplies actual command state; history is
        // written only by the same MoveEnd service as ordinary scripts.
        self.native_move_target(p.target);
        self.native_move_result(p.flags);
    }
    pub(super) fn finish_native_present_target(&mut self, page: &LiveDoubleStrike) {
        if let Some(p) = &page.native_present {
            self.present_move_end_target(p);
        }
    }
    fn present_main_movie(&self, p: &Present) -> crate::move_anim::MoveAnim<'static> {
        let mut anim = self
            .animation_for_move(
                &p.action.move_name,
                p.action.side == Side::Player,
                p.target.0 == Side::Player,
                p.group.as_ref().map_or(0, |g| g.movie_turn),
            )
            .expect("native Present movie");
        self.present_bind_movie(&mut anim, p, p.actor(), p.target_id());
        anim.move_power = p.group.as_ref().map_or(p.power, group::Group::animation_power).min(255) as u8;
        anim.move_damage = p.raw_damage;
        anim
    }
    fn present_bind_movie(
        &self,
        anim: &mut crate::move_anim::MoveAnim<'static>,
        p: &Present,
        actor: usize,
        target: usize,
    ) {
        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
        anim.bind_double_participants(
            actor,
            target,
            std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                self.battler(side, slot).mon.species.clone()
            }),
        );
        anim.bind_battler_visibility(std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            let b = self.battler(side, slot);
            !self.native_absent[id] && !self.faint_hidden[id] && b.semi_move().is_none()
                && (b.mon.hp > 0 || id == p.actor() && matches!(p.action.move_name.as_str(), "EXPLOSION" | "SELF_DESTRUCT"))
        }));
        let mut pictures = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).sub_hp > 0
        });
        if p.actor_body {
            pictures[p.actor()] = false;
        }
        anim.bind_substitute_pictures(pictures);
    }
    fn present_special_movie(&self, p: &Present, out: bool) -> crate::move_anim::MoveAnim<'static> {
        let mut anim = crate::move_anim::MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            if out {
                "Special_SubstituteToMon"
            } else {
                "Special_MonToSubstitute"
            },
            p.action.side == Side::Player,
            p.action.side == Side::Player,
            self.turn,
        )
        .expect("native substitute special");
        self.present_bind_movie(&mut anim, p, p.actor(), p.actor());
        let mut pictures = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).sub_hp > 0
        });
        pictures[p.actor()] = out;
        anim.bind_substitute_pictures(pictures);
        anim
    }
    fn present_movie_callback(
        &mut self,
        p: &Present,
        anim: &mut crate::move_anim::MoveAnim<'static>,
        callback: Callback,
    ) -> bool {
        let start = anim.sfx_log.len();
        let cries = anim.cry_log.len();
        let done = !match callback {
            Callback::MainScript => anim.native_main_callback_shared(&mut self.rng),
            Callback::MainTail => anim.native_main_cb2_shared(&mut self.rng),
            Callback::SpecialTail => anim.native_special_cb2_shared(&mut self.rng),
        };
        for cue in &anim.sfx_log[start..] {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                cue.song as u16,
                cue.pan as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
        for cue in &anim.cry_log[cries..] {
            let id = match cue.side {
                1 => p.target_id(),
                2 => p.actor() ^ 2,
                3 => p.target_id() ^ 2,
                _ => p.actor(),
            };
            let (side, slot) = battler_at(id);
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(
                cry_id(&self.battler(side, slot).mon.species),
                cue.mode,
                if side == Side::Player { -25 } else { 25 },
            ));
        }
        done
    }
    fn present_controllers(&mut self, p: &mut Present, input: Option<&InputState>) {
        for id in 0..4 {
            match p.controllers[id].clone() {
                Controller::Idle => {}
                Controller::WaitMovie => {
                    if p.animation.is_none() { p.ack(id); }
                }
                Controller::Print(string_id, text) => {
                    let mut message = crate::battle_text::Message::new(
                        string_id,
                        &text,
                        &[],
                        crate::battle_text::Policy {
                            text_speed: self.text_speed,
                            ..Default::default()
                        },
                    );
                    if let Some(previous) = &p.text {
                        message.reuse_window(previous);
                    }
                    if let Some(line) = self.messages.first_mut() {
                        *line = text;
                    }
                    p.text = Some(message);
                    p.controllers[id] = Controller::WaitPrinter;
                }
                Controller::WaitPrinter => {
                    if let Some(text) = &mut p.text {
                        text.controller();
                        if text.complete() {
                            p.ack(id);
                        }
                    }
                }
                Controller::PartyPp(slot, value) => {
                    let (side, index) = battler_at(id);
                    self.battler_mut(side, index).party_moves[slot].1 = value;
                    if side == Side::Player {
                        if let Some(entry) = self
                            .player_party
                            .get_mut(self.slot_party_index[index])
                            .and_then(|m| m.moves.get_mut(slot))
                        {
                            entry.1 = value;
                        }
                    }
                    p.ack(id);
                }
                Controller::HandleMove => {
                    if self.native_se_playing {
                        p.sound_timer[id] = p.sound_timer[id].wrapping_add(1);
                        if p.sound_timer[id] < 30 {
                            continue;
                        }
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::stop_se_players());
                    }
                    p.sound_timer[id] = 0;
                    p.controllers[id] = Controller::DoMove(0);
                }
                Controller::DoMove(0) => {
                    if self.battler(p.action.side, p.action.slot).sub_hp > 0 && !p.actor_body {
                        p.animation = Some(self.present_special_movie(p, true));
                        p.movie = Some(Movie::Special);
                        p.actor_body = true;
                    }
                    p.controllers[id] = Controller::DoMove(1);
                }
                Controller::DoMove(1) => {
                    if p.movie.is_none() {
                        p.animation = Some(self.present_main_movie(p));
                        p.movie = Some(Movie::Main);
                        p.controllers[id] = Controller::DoMove(2);
                    }
                }
                Controller::DoMove(2) => {
                    let mut anim = p.animation.take().expect("actual main callback");
                    if self.present_movie_callback(p, &mut anim, Callback::MainScript) {
                        p.main_tail = Some(Box::new(anim));
                        p.movie = None;
                        if self.battler(p.action.side, p.action.slot).sub_hp > 0
                            && p.group.as_ref().map_or(0, group::Group::remaining_animation_hits) < 2 {
                            p.animation = Some(self.present_special_movie(p, false));
                            p.movie = Some(Movie::Special);
                            p.actor_body = false;
                        }
                        p.controllers[id] = Controller::DoMove(3);
                    } else {
                        p.animation = Some(anim);
                    }
                }
                Controller::DoMove(3) => {
                    if p.movie.is_none() {
                        p.ack(id);
                    }
                }
                Controller::DoMove(_) => unreachable!(),
                Controller::HandleBar => {
                    let max = self.battler(p.target.0, p.target.1).mon.max_hp;
                    let old = if p.target.0 == Side::Player {
                        self.present_party_hp(p.target.0, p.target.1)
                    } else {
                        p.party_hp[id]
                    };
                    let target = (i32::from(old) - i32::from(p.raw_damage.min(10000) as i16))
                        .clamp(0, i32::from(max)) as u16;
                    p.bar = Some(DoubleHpBar::new(max, old, target));
                    p.shown = Some(old);
                    p.controllers[id] = Controller::BarDone;
                }
                Controller::BarDone => {
                    let bar = p.bar.as_mut().unwrap();
                    let done = bar.tick();
                    p.shown = Some(bar.shown);
                    if done {
                        p.ack(id);
                    }
                }
                Controller::PlaySe(song) => {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        song,
                        if id & 1 == 0 { -64 } else { 63 },
                        crate::sfx::SfxSource::Battle,
                    ));
                    p.ack(id);
                }
                Controller::HitStart => {
                    if self.battler(p.target.0, p.target.1).semi_move().is_some() {
                        p.ack(id);
                    } else {
                        p.controllers[id] = Controller::HitBlink(0);
                        p.healthbox_effect = Some((1, 0));
                    }
                }
                Controller::HitBlink(counter) => {
                    // DoHitAnimBlinkSpriteEffect's actual callback, both sides.
                    if counter == 32 {
                        p.hit_invisible = false;
                        p.ack(id);
                    } else {
                        if counter % 4 == 0 {
                            p.hit_invisible = !p.hit_invisible;
                        }
                        p.controllers[id] = Controller::HitBlink(counter + 1);
                    }
                }
                Controller::SetHp(hp) => {
                    self.present_commit_party_hp(p.target.0, p.target.1);
                    p.party_hp[id] = hp;
                    p.shown = None;
                    p.bar = None;
                    p.ack(id);
                }
            }
        }
        if let Some(mut main) = p.main_tail.take() {
            self.present_movie_callback(p, &mut main, Callback::MainTail);
        }
        if let Some(mut anim) = p.animation.take() {
            let callback = if p.movie == Some(Movie::Special) {
                Callback::SpecialTail
            } else {
                Callback::MainTail
            };
            if self.present_movie_callback(p, &mut anim, callback) {
                p.movie = None;
            } else {
                p.animation = Some(anim);
            }
        }
        // Literal SpriteCB_HitAnimHealthoxEffect in AnimateSprites. It
        // owns no exec bit; the independent 32-call blink owns controller ack.
        if let Some((direction, count)) = p.healthbox_effect {
            p.healthbox_y = direction;
            let count = count + 1;
            if count == 21 {
                p.healthbox_y = 0;
                p.healthbox_effect = None;
            } else {
                p.healthbox_effect = Some((-direction, count));
            }
        }
        let _ = input; // Text CB2 is explicitly run after the host flushes animation SE.
    }
    pub(super) fn tick_native_present(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        chart: &TypeChart,
        input: &InputState,
    ) {
        let mut p = page.native_present.take().expect("typed Present owner");
        let mv = dex
            .move_(&p.action.move_name)
            .expect("Present data")
            .clone();
        self.present_script(page, &mut p, dex, chart, &mv);
        self.present_controllers(&mut p, Some(input));
        self.sync_low_hp_sound();
        page.native_present = Some(p);
    }
    pub(super) fn present_healthbox_offset(&self, id: usize) -> i32 {
        self.live_strike
            .as_ref()
            .filter(|page| page.position == 0)
            .and_then(|page| page.native_present.as_ref())
            .filter(|p| p.target_id() == id)
            .map_or(0, |p| i32::from(p.healthbox_y))
    }
    pub(super) fn present_blink_off(&self, side: Side, slot: usize) -> bool {
        self.live_strike
            .as_ref()
            .and_then(|page| page.native_present.as_ref())
            .is_some_and(|p| p.target == (side, slot) && p.hit_invisible)
    }
    pub(super) fn native_present_animation(
        &self,
    ) -> Option<(usize, &crate::move_anim::MoveAnim<'static>)> {
        let p = self
            .live_strike
            .as_ref()
            .filter(|page| page.position == 0)?
            .native_present
            .as_ref()?;
        p.animation.as_ref().map(|a| (p.actor(), a))
    }
    pub(super) fn present_damage_results(&self, page: &mut LiveDoubleStrike) {
        if let Some(p) = &page.native_present {
            if let Some(hit) = &mut page.committed {
                if p.flags & 0x40 != 0 {
                    hit.results
                        .insert(0, format!("{} endured the hit!", hit.prepared.def_name));
                } else if p.flags & 0x80 != 0 {
                    hit.results.insert(0, "The FOCUS BAND saved it!".into());
                }
            }
        }
    }
    pub(super) fn present_capture_data_hp(&self, p: &mut Present) {
        p.party_hp[p.target_id()] = self.present_party_hp(p.target.0, p.target.1);
        p.shown = None;
    }
    /// The damage script rejoins the existing contact/item/faint tail only
    /// after actual HP controllers. Its crit/result commands retain native
    /// Message and waitmessage controllers, rather than the generic UI page.
    pub(super) fn tick_native_present_damage_text(
        &mut self,
        page: &mut LiveDoubleStrike,
        _input: &InputState,
    ) -> bool {
        if page.native_present.is_none()
            || !matches!(
                page.phase,
                DoubleStrikePhase::CriticalRegister
                    | DoubleStrikePhase::CriticalWait
                    | DoubleStrikePhase::ResultRegister
                    | DoubleStrikePhase::ResultWait
            )
        {
            return false;
        }
        let mut p = page.native_present.take().unwrap();
        if p.exec | p.external_exec == 0 {
            match page.phase {
                DoubleStrikePhase::CriticalRegister => {
                    page.message_active = page.committed.as_ref().unwrap().prepared.critical;
                    if page.message_active {
                        p.text_current = true;
                        p.print(217, "A critical hit!".into());
                    }
                    p.counter = 0;
                    page.phase = DoubleStrikePhase::CriticalWait;
                }
                DoubleStrikePhase::CriticalWait => {
                    if page.message_active {
                        p.counter += 1;
                    }
                    if !page.message_active || p.counter >= 64 {
                        p.counter = 0;
                        page.phase = Self::group_after_critical(&mut p);
                    }
                }
                DoubleStrikePhase::ResultRegister => {
                    let results = &page.committed.as_ref().unwrap().results;
                    page.message_active = page.result_cursor < results.len();
                    if page.message_active {
                        let text = results[page.result_cursor].clone();
                        let id = if text.contains("super effective") {
                            222
                        } else if text.contains("not very effective") {
                            221
                        } else if text.contains("endured") {
                            153
                        } else if text.contains("FOCUS BAND") {
                            303
                        } else {
                            13
                        };
                        let text = match id {
                            153 => format!(
                                "{} ENDURED\nthe hit!",
                                self.prefixed_battler_name(p.target.0, p.target.1)
                            ),
                            303 => {
                                let item = p
                                    .last_used_item
                                    .as_deref()
                                    .expect("adjustnormaldamage retains the actual hung-on item");
                                let name = match self.studio_items.as_deref() {
                                    Some(items) => items.display_name(item),
                                    None => firered_data::ItemDb::shared().display_name(item),
                                };
                                format!(
                                    "{} hung on\nusing its {name}!",
                                    self.prefixed_battler_name(p.target.0, p.target.1)
                                )
                            }
                            221 => "It's not very effective…".into(),
                            _ => text,
                        };
                        p.text_current = true;
                        p.print(id, text);
                    }
                    p.counter = 0;
                    page.phase = DoubleStrikePhase::ResultWait;
                }
                DoubleStrikePhase::ResultWait => {
                    if page.message_active {
                        p.counter += 1;
                    }
                    if !page.message_active || p.counter >= 64 {
                        p.counter = 0;
                        page.result_cursor += usize::from(page.message_active);
                        page.phase = if page.result_cursor
                            < page.committed.as_ref().unwrap().results.len()
                        {
                            DoubleStrikePhase::ResultRegister
                        } else {
                            Self::group_after_result(&mut p)
                        };
                    }
                }
                _ => unreachable!(),
            }
        }
        self.present_controllers(&mut p, None);
        page.native_present = Some(p);
        true
    }
    fn present_printer(&mut self, p: &mut Present, input: &InputState, se_playing: bool) {
        if let Some(text) = &mut p.text {
            self.native_present_text_audio
                .extend(text.printer(input, se_playing));
            text.vblank();
        }
    }
    pub(crate) fn native_present_text_printer(&mut self, input: &InputState, se_playing: bool) {
        let Some(mut page) = self.live_strike.take() else {
            return;
        };
        if let Some(mut p) = page.native_present.take() {
            self.present_printer(&mut p, input, se_playing);
            page.native_present = Some(p);
        }
        self.live_strike = Some(page);
    }
    #[cfg(test)]
    pub(super) fn test_present_raw_message(&self) -> Option<(u16, Vec<u8>)> {
        let text = self
            .live_strike
            .as_ref()?
            .native_present
            .as_ref()?
            .text
            .as_ref()?;
        Some((
            text.projection()["string_id"].as_u64()? as u16,
            text.debug_original_bytes_for_name_test(),
        ))
    }
    #[cfg(test)]
    pub(super) fn test_set_present_healthbox_y(&mut self, y: i16) -> i16 {
        let p = self
            .live_strike
            .as_mut()
            .unwrap()
            .native_present
            .as_mut()
            .unwrap();
        std::mem::replace(&mut p.healthbox_y, y)
    }
    #[cfg(test)]
    pub(super) fn test_native_present_animation_mut(
        &mut self,
    ) -> Option<&mut crate::move_anim::MoveAnim<'static>> {
        self.live_strike
            .as_mut()?
            .native_present
            .as_mut()?
            .animation
            .as_mut()
    }
    #[cfg(test)]
    pub(super) fn test_set_double_present_external_exec(&mut self, mask: u32) {
        if let Some(p) = self
            .live_strike
            .as_mut()
            .and_then(|p| p.native_present.as_mut())
        {
            p.external_exec = mask;
        }
    }
    pub(crate) fn double_present_projection(&self) -> Option<serde_json::Value> {
        self.live_strike.as_ref().filter(|page|page.position==0)?.native_present.as_ref().map(|p|serde_json::json!({"pc":p.conversion2.as_ref().map_or_else(||format!("{:?}",p.pc),Conversion2::pc_name),"script":if p.conversion2.is_some(){"Conversion2"}else if p.group.is_some(){"Group"}else{"Present"},"group":p.group.as_ref().map(group::Group::projection),"conversion2":p.conversion2.as_ref().map(Conversion2::projection),"exec":p.exec|p.external_exec,
            "controllers":p.controllers.iter().map(|v|format!("{v:?}")).collect::<Vec<_>>(),"actor":p.actor(),"target":p.target_id(),
            "chosen":p.chosen,"current":p.action.move_name,"slot":p.slot,"flags":p.flags,"target_not_affected":p.immune,"miss_type":p.miss,
            "raw_damage":p.raw_damage,"start":p.start,"final":p.final_hp,"power":p.power,"damage":p.damage,"choice_draw":p.choice_draw,
            "target_max":self.battler(p.target.0,p.target.1).mon.max_hp,"battle_hp":self.battler(p.target.0,p.target.1).mon.hp,"party_hp":if p.target.0==Side::Player {self.present_party_hp(p.target.0,p.target.1)}else{p.party_hp[p.target_id()]},
            "shown":p.shown.unwrap_or(self.battler(p.target.0,p.target.1).mon.hp),"bar":p.bar.as_ref().map(|b|serde_json::json!({"current":b.current,"shown":b.shown,"target":b.target,"pixels":b.pixels()})),
            "hit_invisible":p.hit_invisible,"healthbox_offset":p.healthbox_y,"healthbox_effect":p.healthbox_effect,"movie":p.movie.map(|m|format!("{m:?}")),"animation_state":p.controllers.iter().find_map(|c|if let Controller::DoMove(n)=c {Some(*n)}else{None}),
            "native_text":p.text.as_ref().map(|t|t.projection()),"last_used_ability":p.last_used_ability,"rng_state":self.rng.state(),"rng_calls":self.rng.calls()}))
    }
}
