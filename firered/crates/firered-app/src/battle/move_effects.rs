//! Move effects for single battles and field menus.

use super::*;

/// `Cmd_magnitudedamagecalculation`'s table (battle_script_commands.c:
/// 8286-8321): the 0..99 roll picks base power 10/30/50/70/90/110/150 and the
/// number the strength line prints (4/5/6/7/8/9/10 — 5, 10, 20, 30, 20, 10
/// and 5 percent of the rolls).
pub fn magnitude_power(roll: u32) -> (u16, u8) {
    match roll % 100 {
        0..=4 => (10, 4),
        5..=14 => (30, 5),
        15..=34 => (50, 6),
        35..=64 => (70, 7),
        65..=84 => (90, 8),
        85..=94 => (110, 9),
        _ => (150, 10),
    }
}

/// The same table read backwards: the magnitude a *given* power stands for.
/// The debug fixture pins a power (`gDynamicBasePower`), and the line still
/// has to print the number that power means.
pub fn magnitude_number(power: u16) -> u8 {
    match power {
        10 => 4,
        30 => 5,
        50 => 6,
        70 => 7,
        90 => 8,
        110 => 9,
        _ => 10,
    }
}

pub(super) fn dispatch_effect(
    b: &mut Battle,
    pokedex: &Pokedex,
    chart: &TypeChart,
    steps: &mut Vec<Step>,
    attacker_is_player: bool,
    mut mv_name: String,
    rebound: bool,
    mut series: Option<&mut HitSeries>,
    context:&mut native_action::ActionContext,
) {
    if b.outcome.is_some() {
        return;
    }
    let Some(mv0) = pokedex.move_(&mv_name).cloned() else { return };
    let mut mv = mv0;
    b.native_single_move_type(mv.type_id);
    if let Some(power)=context.present_power {mv.power=power as u8;}
    let followup = series.as_ref().is_some_and(|s| s.index > 0);
    let live_series = b.live_strike_execution && series.is_some();
    if mv.effect != "EFFECT_FURY_CUTTER" && !followup {
        b.fury_count[usize::from(!attacker_is_player)] = 0;
    }
    if mv.effect == "EFFECT_TRIPLE_KICK" {
        if let Some(s) = series.as_ref() { mv.power = 10 * (s.index + 1) as u8; }
    }
    let target_switching = if attacker_is_player { b.enemy_pending_switch.is_some() } else { b.pending_switch.is_some() };
    if mv.effect == "EFFECT_PURSUIT" && target_switching {
        mv.power = mv.power.saturating_mul(2);
    }
    // The line a move's own `attackstring` prints. A branch the ROM
    // reaches *before* `attackanimation` prints it and then stops: the
    // strike step would open the animation gate (`StrikeBeat::Anim`),
    // and the ROM runs no animation here to close it (M1046).
    // PrintMoveMissed's ppreduce is unconditional, unlike the
    // successful rampage continuation. Called moves retain NO_PPDEDUCT.
    if context.metronome_after_animation {
        context.metronome_after_animation=false;
        let called=loop{let id=b.rng.next(0x200)+1;if id>=pokedex.moves_count(){continue;}
            if let Some(m)=pokedex.move_by_id(id){if !firered_data::battle::metronome_forbidden(&m.name){break m.name.clone();}}};
        context.set_called(b,pokedex,called,None,false);context.activate_called();return;
    }
    if prologue::try_dispatch_prologue(
        b, pokedex, chart, steps, attacker_is_player, &mut mv_name, &mut mv, rebound, followup,
        live_series, &series, context,
    ) {
        return;
    }
    let status = if attacker_is_player { b.player_status } else { b.enemy_status };
    if mv.effect == "EFFECT_SNORE" && !matches!(status, StatusCondition::Sleep(_)) {
        steps.extend(context.attack_string(b));
        if !rebound && !followup {
            context.pp(b,&mv,false);
        }
        b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
        return;
    }

    if !matches!(move_effect(&mv), MoveEffect::Protect | MoveEffect::Endure) {
        if attacker_is_player { b.player_protect_uses = 0; }
        else { b.enemy_protect_uses = 0; }
    }

    let mut semi_release = false;
    let mut charge_release = false;
    if charge_and_heal::try_dispatch_charge_or_heal(
        b, pokedex, chart, steps, attacker_is_player, &mv_name, &mv, rebound, followup, context,
        &mut semi_release, &mut charge_release,
    ) {
        return;
    }
    if tactical::try_dispatch_tactical(
        b, pokedex, chart, steps, attacker_is_player, &mut mv_name, &mut mv, rebound, followup,
        &mut series, context,
    ) {
        return;
    }
    // Move scripts set their semi-invulnerable damage multiplier
    // before accuracycheck. Lock-On bypasses the miss, not this bonus.
    let invuln_mult = semi_invul_bonus(&mv_name, semi_target_move(b, attacker_is_player));
    let locked_target = if attacker_is_player { b.player_lock_enemy > 0 }
        else { b.enemy_lock_player > 0 };
    let semi_miss = invuln_mult == 0
        && semi_target_move(b, attacker_is_player).is_some() && !locked_target;
    // PP comes off *before* the target-side ability blocks: the ROM's
    // `ppreduce` sits at the head of every move script, so a strike
    // that DAMP / STURDY / SOUNDPROOF / a shield turns aside still
    // costs its PP (BattleScript_EffectExplosion:379,
    // BattleScript_SoundproofProtected:4121-4123).
    //
    // The cost follows `Cmd_ppreduce`'s target-class switch
    // (battle_script_commands.c:1123-1144): one, plus one per PRESSURE
    // bearer the move's scope covers — the opposing side for
    // MOVE_TARGET_BOTH / OPPONENTS_FIELD, every other battler for
    // FOES_AND_ALLY, otherwise just the chosen target.
    //
    // The rebound channel (snatched/bounced replay) spends no PP and
    // leaves gLastMoves untouched (M352 semantics).
    let rampage_continuing = move_effect(&mv) == MoveEffect::Rampage
        && (if attacker_is_player { b.player_rampage } else { b.enemy_rampage }) > 0;
    let uproar_continuing = move_effect(&mv) == MoveEffect::Uproar
        && (if attacker_is_player { b.player_uproar } else { b.enemy_uproar }) > 0;
    let bide_continuing = move_effect(&mv) == MoveEffect::Bide
        && (if attacker_is_player { b.bide_phase } else { b.enemy_bide_phase }) != 0;
    if !rebound && !followup && !semi_release && !charge_release && !bide_continuing {
        // Single battle: every scope collapses onto the one foe, and a
        // self-directed move has no second battler to bill (the ROM's
        // `gBattlerAttacker != gBattlerTarget` guard).
        let counter_failed = match (attacker_is_player, move_effect(&mv)) {
            (true, MoveEffect::Counter) => b.player_took_phys == 0 || b.enemy.hp == 0,
            (false, MoveEffect::Counter) => b.enemy_took_phys == 0 || b.player.hp == 0,
            (true, MoveEffect::MirrorCoat) => b.player_took_special == 0 || b.enemy.hp == 0,
            (false, MoveEffect::MirrorCoat) => b.enemy_took_special == 0 || b.player.hp == 0,
            _ => false,
        };
        if !rampage_continuing && !uproar_continuing && (mv.effect!="EFFECT_ROLLOUT"||if attacker_is_player{b.rollout_count==0}else{b.enemy_rollout_count==0}) {
            context.pp(b,&mv,counter_failed);
        }
        // Record the move each side truly attempted (TORMENT uses it).

    }

    if mv.effect == "EFFECT_HELPING_HAND" {
        steps.extend(context.attack_string(b));
        b.native_single_move_flag(0x20);
        steps.push(Step::ShowText("But it failed!".into()));
        return;
    }
    if mv.effect == "EFFECT_FOLLOW_ME" {
        b.follow_me[usize::from(!attacker_is_player)] = true;
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name,
            damage: 0, eff_x10: 10, missed: false, dyn_power: None });
        let name = if attacker_is_player { b.player.display_name().to_string() } else { b.foe_name() };
        steps.push(Step::ShowText(format!("{name} became the center of attention!")));
        return;
    }

    // Bide's storing/empty-counter scripts never run accuracycheck.
    // Continuations enter through CANCELLER_BIDE and have no ppreduce;
    // clear the lock before the damaging release's target gates.
    let bide_damage = if move_effect(&mv) == MoveEffect::Bide {
        let (phase, stored, lock) = if attacker_is_player {
            (&mut b.bide_phase, &mut b.bide_stored, &mut b.bide_lock)
        } else {
            (&mut b.enemy_bide_phase, &mut b.enemy_bide_stored, &mut b.enemy_bide_lock)
        };
        if *phase < 3 {
            if *phase == 0 {
                *phase = 1;
                *stored = 0;
                *lock = Some(mv_name.clone());
            } else {
                *phase += 1;
            }
            if bide_continuing {
                // CANCELLER_BIDE's storing return precedes the original
                // attackcanceler OBEYS assignment. The release re-enters it.
                context.obeyed = false;
                context.marker &= !native_action::OBEYS;
            }
            if !bide_continuing {
                emit_attack_step(context, steps, Step::Attack { attacker_is_player,
                    move_name: mv_name.clone(), damage: 0, eff_x10: 10,
                    missed: false, dyn_power: None });
            }
            steps.push(Step::ShowText("Biding its time!".into()));
            return;
        }
        let damage = stored.saturating_mul(2).min(u16::MAX as u32) as u16;
        *phase = 0;
        *stored = 0;
        *lock = None;
        steps.push(Step::ShowText("The bide attack returned!".into()));
        if damage == 0 {
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
        damage
    } else { 0 };

    // TripleKick initializes its series before the accuracy gate,
    // including a first miss or a Protect result.
    if mv.effect == "EFFECT_TRIPLE_KICK" {
        if let Some(s) = series.as_deref_mut() { s.entered = true; }
    }
    // Failed damage calculators mark ppNotAffectedByPressure and
    // branch before accuracycheck, even if the target used Protect.
    if matches!(move_effect(&mv), MoveEffect::Counter | MoveEffect::MirrorCoat) {
        let taken = match (attacker_is_player, move_effect(&mv)) {
            (true, MoveEffect::Counter) => b.player_took_phys,
            (false, MoveEffect::Counter) => b.enemy_took_phys,
            (true, _) => b.player_took_special,
            (false, _) => b.enemy_took_special,
        };
        let target_hp = if attacker_is_player { b.enemy.hp } else { b.player.hp };
        if taken == 0 || target_hp == 0 {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
    }

    // Endeavor checks the health difference after spending PP but
    // before accuracy/typecalc (including the ability notice).
    if mv.effect == "EFFECT_ENDEAVOR" {
        let (user, target) = if attacker_is_player { (&b.player, &b.enemy) }
            else { (&b.enemy, &b.player) };
        if target.hp <= user.hp {
            steps.extend(context.attack_string(b));
            b.native_single_move_flag(0x20); steps.push(Step::ShowText("But it failed!".into()));
            return;
        }
    }
    // DAMP (Cmd_tryexplosion, battle_script_commands.c:6261-6289):
    // any battler on the field with DAMP stops EXPLOSION/SELF_DESTRUCT
    // before the user can spend its HP.
    if matches!(move_effect(&mv), MoveEffect::Explosion) {
        let (atk_mon_name, def_mon_name) = if attacker_is_player {
            (b.player.display_name().to_string(), b.enemy.display_name().to_string())
        } else {
            (b.enemy.display_name().to_string(), b.player.display_name().to_string())
        };
        let (atk_ability, def_ability) = if attacker_is_player {
            (b.player.ability.as_deref(), b.enemy.ability.as_deref())
        } else {
            (b.enemy.ability.as_deref(), b.player.ability.as_deref())
        };
        let holder = if abilities::blocks_explosion(atk_ability) {
            Some(atk_mon_name.clone())
        } else if abilities::blocks_explosion(def_ability) {
            Some(def_mon_name.clone())
        } else {
            None
        };
        if let Some(holder) = holder {
            // `BattleScript_DampStopsExplosion` (:4035-4039) is a bare
            // `printstring`; nothing animates.
            steps.extend(context.attack_string(b));
            steps.push(Step::ShowText(format!(
                "{holder}'s DAMP prevents {atk_mon_name} from using {mv_name}!"
            )));
            return;
        }
    }
    let exploding = matches!(move_effect(&mv), MoveEffect::Explosion);
    if exploding {
        steps.extend(context.attack_string(b));
        steps.push(Step::ExplosionHpZero { is_player: attacker_is_player });
        if attacker_is_player { b.player.hp = 0; b.party[0].hp = 0; }
        else { b.enemy.hp = 0; }
    }
    // The defender shielded this turn: absorb the strike — but
    // only moves flagged PROTECT_AFFECTED (self-boosts and the like
    // pass through, Gen3 rules).
    let defender_protected=context.protected;
    if defender_protected && mv.protect_affected && (!mv.target_user || bide_damage > 0) {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
        rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
        if matches!(move_effect(&mv), MoveEffect::Rollout | MoveEffect::Rampage) { b.cancel_multi_turn(attacker_is_player); }
        // `Cmd_attackcanceler` (src/battle_script_commands.c:896-906)
        // marks the strike `MOVE_RESULT_MISSED` and
        // `gBattleCommunication[MISS_TYPE] = B_MSG_PROTECTED`, then
        // only steps its own command.  `accuracycheck` hands the PC to
        // `JumpIfMoveFailed`'s *failure* address, because
        // `MOVE_RESULT_MISSED` is one of `MOVE_RESULT_NO_EFFECT`'s own
        // bits (include/constants/battle.h:203) — so the script lands on
        // `BattleScript_PrintMoveMissed` (data/battle_scripts_1.s:
        // 276-285): `attackstring` → `ppreduce` (above) → pause →
        // `resultmessage` → `waitmessage`, and **never reaches
        // `attackanimation`**.  "X used MOVE!" then
        // `sText_PkmnProtectedItself` ("{defender}\nprotected itself!",
        // src/battle_message.c:66) — the shield shows no move animation
        // (the counter-evidence is M1051 §4.1).
        let defender = if attacker_is_player {
            b.foe_name()
        } else {
            b.player.display_name().to_string()
        };
        if !exploding { steps.extend(context.attack_string(b)); }
        steps.push(Step::ShowTextPage(defender, "protected itself!".to_string()));
        if move_effect(&mv) == MoveEffect::RecoilIfMiss { b.missed_kick(pokedex, chart, &mv, attacker_is_player, steps); }
        if move_effect(&mv) == MoveEffect::FuryCutter {
            b.fury_count[usize::from(!attacker_is_player)] = 0;
        }
        return;
    }
    // attackstring/ppreduce and Protect precede the accuracy miss.
    if semi_miss {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
        rampage_miss_pp(b,context,&mv, rampage_continuing && !rebound);
        emit_attack_step(context, steps, Step::Attack { attacker_is_player, move_name: mv_name.clone(),
            damage: 0, eff_x10: 10, missed: true, dyn_power: None });
        steps.push(Step::ShowText("It missed because of evasiveness!".into()));
        if move_effect(&mv) == MoveEffect::RecoilIfMiss { b.missed_kick(pokedex, chart, &mv, attacker_is_player, steps); }
        if move_effect(&mv) == MoveEffect::FuryCutter {
            b.fury_count[usize::from(!attacker_is_player)] = 0;
        }
        return;
    }
    // Riders (stat/status effects) collected here, appended after the
    // Attack step in order.
    let mut riders: Vec<Step> = Vec::new();
    let mut pending_flinch=None;
    let mut pending_confusion=false;
    let mut target_faint_announced=false;
    let mut flinch_focus_band=None;
    let mut ohko_results: Vec<Step> = Vec::new();
    let mut ohko_sound = None;
    // Crit check happens before damage (attacker focus + high-crit move).
    // FORESIGHT / ODOR_SLEUTH: the *marked* battler's evasion stops
    // counting — whichever side carries the mark (`STATUS2_FORESIGHT`,
    // the accuracy half at battle_script_commands.c:1045-1052).
    let (attacker_focus, attacker_acc, attacker_eva) = if attacker_is_player {
        let eva = if b.enemy_foresight { 0 } else { b.enemy_stages.evasion };
        (b.player_focus, b.player_stages.accuracy, eva)
    } else {
        let eva = if b.player_foresight { 0 } else { b.player_stages.evasion };
        (b.enemy_focus, b.enemy_stages.accuracy, eva)
    };
    // ALWAYS_HIT (SWIFT/AERIAL_ACE): never misses.
    let mut acc_pct = if mv.effect == "EFFECT_ALWAYS_HIT" {
        100
    } else {
        accuracy_eff(mv.accuracy, attacker_acc, attacker_eva)
    };
    // MIND_READER/LOCK_ON (STATUS3_ALWAYS_HITS): the locked-in strike
    // never misses. The mark is a timer, not a one-shot — the ROM
    // never spends it on the hit, ENDTURN_LOCK_ON does.
    let locked = (attacker_is_player && b.player_lock_enemy > 0)
        || (!attacker_is_player && b.enemy_lock_player > 0);
    if locked {
        acc_pct = 100;
    }
    // Weather accuracy: THUNDER is perfect in rain and shaky in
    // harsh sunlight (Gen3).
    if mv.effect == "EFFECT_THUNDER" {
        acc_pct = match b.eff_weather() {
            1 => 100,
            2 => 50,
            _ => acc_pct,
        };
    }
    // `dynamicMoveType` for this strike (HIDDEN_POWER's IVs /
    // WEATHER_BALL's weather): every type read below — the HUSTLE
    // accuracy cut, the immunity tables, the damage core's item / sport
    // / weather / FLASH_FIRE modifiers — goes through this view, like
    // the ROM's `GET_MOVE_TYPE` (include/battle.h:463-471). `None` for
    // every move without a dynamic type.
    let mv_dyn = dynamic_move_view(
        pokedex,
        &mv,
        if attacker_is_player { &b.player.ivs } else { &b.enemy.ivs },
        b.eff_weather(),
    );
    // `mv_use` is that view for the whole strike (the damage core, the
    // item/ability chain, sports, weather, FLASH_FIRE, the immunity and
    // COLOR_CHANGE tables); `mv_dmg_class` is `Cmd_datahpupdate`'s
    // narrower one (see below).
    let mv_use = mv_dyn.clone().unwrap_or_else(|| mv.clone());
    b.native_single_move_type(mv_use.type_id);
    if mv_dyn.is_some() && (move_effect(&mv) != MoveEffect::WeatherBall || b.weather_has_effect()) {
        b.single_move_registers.dynamic_type = mv_use.type_id | 0x80
            | if matches!(move_effect(&mv), MoveEffect::HiddenPower) { 0x40 } else { 0 };
    }
    // `Cmd_datahpupdate` (battle_script_commands.c:1751-1756) splits
    // damage into the physical/special buckets Counter and Mirror Coat
    // read — through the dynamic type, *except* when
    // `F_DYNAMIC_TYPE_1` is set, which is exactly HIDDEN_POWER
    // (`Cmd_hiddenpowercalc` :8527 sets both flags,
    // `Cmd_setweatherballtype` :9352 only flag 2), so a hidden-power
    // strike books against the move table's type.
    let mv_dmg_class = if matches!(move_effect(&mv), MoveEffect::HiddenPower) {
        mv.clone()
    } else {
        mv_use.clone()
    };
    // HUSTLE: physical moves lose 20% accuracy (decomp ×80/100 —
    // `Cmd_accuracycheck`'s `IS_TYPE_PHYSICAL(type)` reads the dynamic
    // type, battle_script_commands.c:1073).
    let mv_phys = match &mv_dyn {
        Some(d) => is_physical_type(&d.move_type),
        None => is_physical(&mv),
    };
    if (if attacker_is_player { b.player.ability.as_deref() } else { b.enemy.ability.as_deref() }) == Some("HUSTLE")
        && mv_phys
    {
        acc_pct = acc_pct * 80 / 100;
    }
    // COMPOUND_EYES (attacker ×130/100) and SAND_VEIL (defender
    // ×80/100 in a sandstorm) ride on the same stage-scaled accuracy
    // (battle_script_commands.c:1069-1073).
    {
        let (atk_ability, def_ability) = if attacker_is_player {
            (b.player.ability.as_deref(), b.enemy.ability.as_deref())
        } else {
            (b.enemy.ability.as_deref(), b.player.ability.as_deref())
        };
        acc_pct = acc_pct
            * abilities::accuracy_percent(atk_ability, def_ability, b.eff_weather())
            / 100;
    }
    // The *defender's* EVASION_UP hold item (BRIGHT_POWDER param 10,
    // LAX_INCENSE param 5) scales the finished accuracy down by
    // `(100 - param)/100` — the last step of `Cmd_accuracycheck`
    // (battle_script_commands.c:1085-1090), after COMPOUND_EYES /
    // SAND_VEIL / HUSTLE.
    {
        let def_item = if attacker_is_player {
            b.enemy.held_behavior()
        } else {
            b.player.held_behavior()
        };
        let param = match def_item {
            Some("BRIGHT_POWDER") => 10,
            Some("LAX_INCENSE") => 5,
            _ => 0,
        };
        if param > 0 {
            acc_pct = acc_pct * (100 - param) / 100;
        }
    }
    // SCOPE_LENS (+1 crit stage), LUCKY_PUNCH/STICK (+2 for
    // CHANSEY/FARFETCHD) — decomp critChance accumulation.
    let held_crit = {
        let mon = if attacker_is_player { &b.player } else { &b.enemy };
        match mon.held_behavior() {
            Some("SCOPE_LENS") => 1,
            Some("LUCKY_PUNCH") if mon.species == "CHANSEY" => 2,
            Some("STICK") if mon.species == "FARFETCHD" => 2,
            _ => 0,
        }
    };
    let stage = crit_stage(attacker_focus, move_high_crit(&mv.effect))
        .saturating_add(held_crit).min(4);
    // `gDynamicBasePower` for this strike (M892): the value the
    // damage and the animation share.  Declared out here so the
    // damage block below can fill it in and the step can carry it.
    let mut dyn_power: Option<DynPower> = if let Some(power)=context.present_power {Some(DynPower {power,magnitude:None})}
    else if mv.effect == "EFFECT_PURSUIT" && target_switching {
        Some(DynPower { power: mv.power as u16, magnitude: None })
    } else if mv.effect == "EFFECT_TRIPLE_KICK" && series.is_some() {
        Some(DynPower { power: mv.power as u16, magnitude: None })
    } else { None };
    let (damage, eff_x10, missed, crit) = if let Some(p)=context.present_damage.clone() {
        flinch_focus_band=p.band;
        if p.crit {riders.push(Step::ShowText("A critical hit!".into()));}
        if !b.live_strike_execution {
            (pending_flinch,pending_confusion,flinch_focus_band)=apply_single_riders(b,pokedex,attacker_is_player,mv_name.clone(),mv.clone(),mv_use.clone(),mv_dmg_class.clone(),p.eff_x10,&mut riders,pending_flinch,pending_confusion,flinch_focus_band,false,false);
        }
        (p.damage,p.eff_x10,false,p.crit)
    } else {
        let Some(res) = strike_branch::resolve_strike_branch(
            b, pokedex, chart, steps, attacker_is_player, &mv_name, &mut mv, &mv_use, &mv_dmg_class,
            mv_phys, rebound, followup, live_series, rampage_continuing, bide_damage, exploding,
            defender_protected, semi_miss, invuln_mult, acc_pct, locked, stage, &mut dyn_power,
            &mut riders, &mut pending_flinch, &mut pending_confusion, &mut target_faint_announced,
            &mut flinch_focus_band, &mut ohko_results, &mut ohko_sound, &mut series, context,
        ) else {
            return;
        };
        res
    };
    // Command-produced typecalc immunity is distinct from JumpIfMoveFailed:
    // a pure matrix immunity retains the previous incoming type. Levitate's
    // explicit command arm clears the incoming pair before MoveEnd.
    if !missed && mv.name != "STRUGGLE" && (mv.power != 0 || matches!(move_effect(&mv), MoveEffect::Bide)) {
        let mut target = if context.target == 0 { b.player.clone() } else { b.enemy.clone() };
        let foresight = if context.target == 0 { b.player_foresight } else { b.enemy_foresight };
        if foresight && matches!(mv_use.move_type.as_str(), "TYPE_NORMAL" | "TYPE_FIGHTING") {
            target.type_ids.retain(|t| Some(*t) != pokedex.type_id("TYPE_GHOST"));
        }
        if chart.effectiveness(pokedex, mv_use.type_id, &target) == 0 {
            b.native_single_move_flag(8);
        }
        if mv_use.move_type == "TYPE_GROUND" && target.ability.as_deref() == Some("LEVITATE") {
            b.native_single_move_flag(8);
            b.native_single_move_flag(1);
            b.native_single_clear_incoming(context.target);
        }
    }
    if missed {
        b.native_single_move_flag(1);
        b.native_single_clear_incoming(context.target);
    }
    if let Some(sound_eff)=ohko_sound {steps.push(Step::PlannedAttackResult {sound_eff});}
    if let Some(p)=&context.present_damage {steps.push(Step::AnimationDamage(p.animation_damage));}
    emit_attack_step(context, steps, Step::Attack {
        attacker_is_player,
        move_name: mv_name.clone(),
        damage,
        eff_x10,
        missed,
        dyn_power,
    });
    steps.extend(riders);
    let _ = crit;

    // The rollout script advances before HP/substitute/faint work,
    // including hits that break the doll or knock out the target.
    if matches!(move_effect(&mv), MoveEffect::Rollout) {
        let count = if attacker_is_player { &mut b.rollout_count }
            else { &mut b.enemy_rollout_count };
        *count = if missed || eff_x10 == 0 { 0 } else { (*count + 1) % 5 };
        let lock = if attacker_is_player { &mut b.forced_move }
            else { &mut b.enemy_forced_move };
        *lock = (*count > 0).then(|| mv_name.clone());
    }

    let mut prepared=SinglePreparedDamage {attacker_is_player,mv_name,mv,mv_use,mv_dmg_class,
        damage,eff_x10,missed,pending_confusion,pending_flinch,flinch_focus_band,ohko_results,preview_hp:0,exploding,target_faint_announced,pursuit_switch:target_switching,pre_faint_committed:false,data_committed:false,before_hp:0,before_sub:0,live_secondary:b.live_strike_execution && series.is_none() && !exploding};
    if b.live_strike_execution && !missed && eff_x10>0 && damage>0
        && move_effect(&prepared.mv)!=MoveEffect::Explosion {
        let (target,sub,endure)=if attacker_is_player {(&b.enemy,b.enemy_sub,b.enemy_endure)} else {(&b.player,b.player_sub,b.player_endure)};
        if prepared.mv.effect!="EFFECT_SUPER_FANG" && move_effect(&prepared.mv)!=MoveEffect::Ohko
            && target.held_behavior()==Some("FOCUS_BAND") && prepared.flinch_focus_band.is_none() {
            prepared.flinch_focus_band=Some(b.rng.next(100)<10);
        }
        let effective=if prepared.mv.effect=="EFFECT_FALSE_SWIPE" {damage.min(target.hp.saturating_sub(1))} else {damage};
        let mut hp=target.hp.saturating_sub(effective);
        if sub>0 {hp=target.hp;}
        else if hp==0 && prepared.mv.effect!="EFFECT_SUPER_FANG"
            && (endure || move_effect(&prepared.mv)!=MoveEffect::Ohko && prepared.flinch_focus_band==Some(true)) {hp=1;}
        prepared.preview_hp=hp;
        let at=steps.iter().rposition(|step|matches!(step,Step::Attack {..})).expect("prepared hit attack step");
        steps.insert(at,Step::ArmSingleDamage(Box::new(prepared)));
        if series.is_none() {
            if eff_x10<10 {steps.push(Step::ShowText("It's not very effective…".into()));}
            else if eff_x10>10 {steps.push(Step::ShowText("It's super effective!".into()));}
        }
        steps.push(Step::ApplySinglePostHit);
    } else if !live_series {apply_single_damage_tail(b,pokedex,steps,prepared,series);}
}

mod prologue;
mod charge_and_heal;
mod tactical;
mod strike_branch;

pub(super) fn emit_attack_step(
    context: &mut native_action::ActionContext,
    steps: &mut Vec<Step>,
    step: Step,
) {
    if let Step::Attack { attacker_is_player, move_name, .. } = &step {
        let _ = (attacker_is_player, move_name);
        context.marker |= native_action::ATTACKSTRING_PRINTED;
    }
    if context.entry == native_action::Entry::Replay {
        if let Step::Attack { attacker_is_player, move_name, damage: 0, .. } = &step {
            steps.push(Step::CallerAnimation {
                player: *attacker_is_player,
                target: context.target,
                move_name: move_name.clone(),
            });
        } else {
            steps.push(step);
        }
    } else {
        steps.push(step);
    }
}

pub(super) fn rampage_miss_pp(
    b: &mut Battle,
    context: &mut native_action::ActionContext,
    mv: &firered_data::MoveData,
    bill: bool,
) {
    if bill {
        context.pp(b, mv, false);
    }
}

pub(super) fn spend_copy_pp(
    b: &mut Battle,
    context: &mut native_action::ActionContext,
    mv: &firered_data::MoveData,
    suppressed: bool,
) {
    if !suppressed {
        context.pp(b, mv, false);
    }
}

pub(super) fn full_hp_line(b: &Battle, attacker_is_player: bool) -> Step {
    let name = if attacker_is_player {
        b.player.display_name().to_string()
    } else {
        b.foe_name()
    };
    Step::ShowText(format!("{name}'s HP is full!"))
}
