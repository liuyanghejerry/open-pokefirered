//! Hit effects for single battles and field menus.

use super::*;

/// Transform grants min(base PP, 5), independently of the target's spent PP.
pub(crate) fn transform_move_pp(dex: &Pokedex, target: &Mon) -> Vec<(String, u8)> {
    target.moves.iter().map(|(name, _)| {
        (name.clone(), dex.move_(name).map(|m| m.pp.min(5)).unwrap_or(0))
    }).collect()
}

/// EFFECT_TRANSFORM: copy the target's species, stats (except HP), types,
/// ability, stat stages and moves (5 PP each) — decomp
/// Cmd_transformdataexecution byte-copies the BattlePokemon up to the PP
/// block; types/ability/stages follow the documented Gen3 behaviour.
pub(crate) fn apply_transform(dex: &Pokedex, user: &mut Mon, user_stages: &mut StatStages, target: &Mon, target_stages: &StatStages) {
    // BattlePokemon.nickname is outside the copied prefix. Materialize the
    // original default name before species changes; the permanent party copy
    // still retains its original empty-nickname representation.
    if user.nickname.is_empty() { user.nickname = user.display_name().to_string(); }
    user.species = target.species.clone();
    user.ivs = target.ivs;
    user.attack = target.attack;
    user.defense = target.defense;
    user.speed = target.speed;
    user.sp_atk = target.sp_atk;
    user.sp_def = target.sp_def;
    user.type_ids = target.type_ids.clone();
    user.ability = target.ability.clone();
    user.moves = transform_move_pp(dex, target);
    *user_stages = target_stages.clone();
}

/// CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER / KEEN_EYE: a decrease aimed at
/// `defender` never reaches the stage table. Returns the message the ROM
/// prints (BattleScript_AbilityNoStatLoss /
/// BattleScript_AbilityNoSpecificStatLoss, battle_script_commands.c:6705-6751).
pub(super) fn stat_drop_guard(defender: &firered_data::Mon, stat: StatKind, delta: i8) -> Option<String> {
    let ability = defender.ability.as_deref()?;
    if !abilities::stat_drop_blocked(Some(ability), stat, delta) {
        return None;
    }
    let name = defender.display_name();
    Some(match ability {
        "KEEN_EYE" | "HYPER_CUTTER" => {
            format!("{name}'s {ability} prevents {} loss!", stat_label(stat))
        }
        _ => format!("{name}'s {ability} prevents stat loss!"),
    })
}

/// One secondary-effect roll with its two ability riders: SERENE_GRACE
/// doubles the listed chance on the attacker's side
/// (battle_script_commands.c:2778), SHIELD_DUST on the victim refuses the
/// effect outright (:2132, and the `flags == 0` arm at :6753).
pub(super) fn secondary_fires(b: &mut Battle, attacker_is_player: bool, chance: u8, rolls: usize) -> bool {
    let (atk_ability, def_ability) = if attacker_is_player {
        (b.player.ability.clone(), b.enemy.ability.clone())
    } else {
        (b.enemy.ability.clone(), b.player.ability.clone())
    };
    if abilities::blocks_secondary(def_ability.as_deref()) {
        return false;
    }
    let chance = (chance as u32 * abilities::secondary_chance_percent(atk_ability.as_deref()) / 100)
        .min(100) as u8;
    (0..rolls).any(|_| secondary_triggers(chance, b.rng.next(100)))
}

/// Bounce's release script sets paralysis before seteffectwithchance.
pub(super) fn bounce_paralysis(
    b: &mut Battle,
    _dex: &Pokedex,
    player: bool,
    had_sub: bool,
    chance: u8,
    steps: &mut Vec<Step>,
) {
    let actor = if player { &b.player } else { &b.enemy };
    let chance = chance as u32 * abilities::secondary_chance_percent(actor.ability.as_deref()) / 100;
    let roll = b.rng.next(100);
    if roll > chance || b.single_move_registers.result & 0x29 != 0 {
        return;
    }
    let change = b.apply_single_major_status(
        status_effect::Effect::Paralysis,
        false,
        chance >= 100,
        false,
        had_sub,
    );
    b.queue_single_status(change, b.live_strike_execution, steps);
}

/// Cmd_seteffectwithchance rolls before secondary immunities. Its inclusive
/// comparison and Serene Grace can mark an ordinary effect as Certain.
pub(super) fn flinch_chance(b: &mut Battle, player: bool, chance: u8) -> Option<bool> {
    let actor=if player {&b.player} else {&b.enemy};
    let percent=u32::from(chance)*abilities::secondary_chance_percent(actor.ability.as_deref())/100;
    (b.rng.next(100)<=percent).then_some(percent>=100)
}

/// Fake Out sets MOVE_EFFECT_CERTAIN: no chance draw. The target must
/// survive the HP update and still have an action left; Shield Dust and
/// Inner Focus remain secondary-effect gates (SetMoveEffect).
pub(super) fn fake_out_flinch(b: &mut Battle, player: bool, had_sub: bool, steps: &mut Vec<Step>) {
    apply_flinch(b,player,had_sub,true,steps);
}

pub(super) fn apply_flinch(b: &mut Battle, player: bool, had_sub: bool, certain: bool, steps: &mut Vec<Step>) {
    let target=if player {&b.enemy} else {&b.player};
    let flinched=if player {b.enemy_flinched} else {b.player_flinched};
    if had_sub || target.hp==0 || flinched
        || abilities::blocks_secondary(target.ability.as_deref()) {return;}
    if target.ability.as_deref()==Some("INNER_FOCUS") {
        let name=if player {b.foe_name()} else {b.player.display_name().to_string()};
        if certain {steps.push(Step::ShowTextPage(format!("{name}'s INNER FOCUS"),"prevents flinching!".into()));}
        return;
    }
    if player==b.last_player_first && !(player && b.enemy_action_spent) {
        if player {b.enemy_flinched=true;} else {b.player_flinched=true;}
    }
}

/// ITEMEFFECT_KINGSROCK_SHELLBELL: damage to the body admits the draw;
/// move flags and surviving HP are checked afterwards, then SetMoveEffect.
pub(super) fn kings_rock_flinch(b: &mut Battle, player: bool, had_sub: bool, flagged: bool, steps: &mut Vec<Step>) {
    let actor=if player {&b.player} else {&b.enemy};
    if had_sub || actor.held_behavior()!=Some("KINGS_ROCK") {return;}
    if b.rng.next(100)>=10 || !flagged {return;}
    apply_flinch(b,player,had_sub,false,steps);
}

/// Cmd_tryfaintmon stacks Grudge above Destiny Bond above target faint.
/// Contact abilities run after that stack has returned.
pub(super) fn target_faint_before_contact(b: &mut Battle, player: bool, move_name: &str, live: bool, steps: &mut Vec<Step>) -> bool {
    if (if player {b.enemy.hp} else {b.player.hp})!=0 {return false;}
    let actor_alive=(if player {b.player.hp} else {b.enemy.hp})>0;
    let name=if player {b.player.display_name().to_string()} else {b.foe_name()};
    let grudge=if player {b.enemy_grudge} else {b.player_grudge};
    let destiny=if player {b.enemy_destiny} else {b.player_destiny};
    if player {b.enemy_grudge=false;b.enemy_destiny=false;} else {b.player_grudge=false;b.player_destiny=false;}
    if grudge && actor_alive && move_name!="STRUGGLE" {
        let actor=if player {&mut b.player} else {&mut b.enemy};
        if let Some((_,pp))=actor.moves.iter_mut().find(|(n,_)|n==move_name) {*pp=0;}
        steps.push(Step::ShowText(format!("{name}'s {} lost all its PP due to the GRUDGE!",move_label(move_name))));
    }
    if destiny && actor_alive {
        b.move_end_faints[usize::from(!player)]=true;
        if live {
            steps.push(Step::DestinyBond {is_player:player});
        } else {
            if player {b.player.hp=0;} else {b.enemy.hp=0;}
            let target=if player {b.foe_name()}else{b.player.display_name().to_string()};
            steps.push(Step::ShowText(format!("{target} took\n{name} with it!")));
        }
        steps.push(Step::Faint {enemy_fainted:!player});
    }
    if b.player.hp==0 {b.player_minimized=false;}
    if b.enemy.hp==0 {b.enemy_minimized=false;}
    steps.push(Step::Faint {enemy_fainted:player});
    b.move_end_turn_stopped=true;
    true
}

/// Recoil's seteffectwithchance runs before target tryfaintmon/moveend.
/// gHpDealt is the actual body/substitute HP loss, not nominal overkill.
pub(super) fn recoil_before_target_faint(b: &mut Battle, player: bool, mv: &firered_data::MoveData, dealt: u16, steps: &mut Vec<Step>) {
    let actor=if player {&b.player} else {&b.enemy};
    if actor.hp==0 || abilities::ignores_recoil(actor.ability.as_deref(), &mv.name) {return;}
    let divisor=match move_effect(mv) {
        MoveEffect::Recoil=>4,
        _ if mv.effect=="EFFECT_DOUBLE_EDGE"=>3,
        _=>return,
    };
    let chip=(dealt/divisor).max(1);
    let name=actor.display_name().to_string();
    let side=usize::from(!player);
    if b.hp_show[side].is_none() {
        b.hp_show[side]=Some(actor.hp);
        b.hp_hold_recoil[side]=true;
    }
    if player {b.player.hp=b.player.hp.saturating_sub(chip);} else {b.enemy.hp=b.enemy.hp.saturating_sub(chip);}
    b.single_passive_hp_packet(i32::from(chip));
    // PASSIVE_DAMAGE preserves Counter/Mirror Coat's buckets; unlike
    // SKIP_DMG_TRACK it still adds the full recoil to gTakenDmg/Bide.
    b.bide_feed(player,u32::from(chip));
    steps.push(Step::ShowText(format!("{name} is hit by recoil!")));
    if player && mv.name == "STRUGGLE" && !b.old_man && b.pokedude.is_none() {
        use firered_data::battle_seen::{BATTLE_TOWER, EREADER_TRAINER, LINK, TRAINER_TOWER};
        if b.native_sendout_flags & (LINK | BATTLE_TOWER | EREADER_TRAINER | TRAINER_TOWER) == 0 {
            b.struggle_uses = b.struggle_uses.saturating_add(1);
        }
    }
    if (if player {b.player.hp} else {b.enemy.hp})==0 {
        b.move_end_faints[side]=true;
        b.move_end_turn_stopped=true;
        steps.push(Step::Faint {enemy_fainted:!player});
    }
}

/// Absorb transfers actual HP loss before either tryfaintmon. Dream Eater
/// uses a separate script with no Liquid Ooze branch.
pub(super) fn drain_before_target_faint(b: &mut Battle, player: bool, mv: &firered_data::MoveData,
    dealt: u16, physical: bool, steps: &mut Vec<Step>) {
    if move_effect(mv)!=MoveEffect::Absorb {return;}
    let amount=(dealt/2).max(1);
    let target=if player {&b.enemy} else {&b.player};
    let ooze=mv.effect!="EFFECT_DREAM_EATER" && abilities::liquid_ooze(target.ability.as_deref());
    let actor=if player {&mut b.player} else {&mut b.enemy};
    let name=actor.display_name().to_string();
    let before=actor.hp;
    if ooze {actor.hp=actor.hp.saturating_sub(amount);}
    else {actor.hp=actor.hp.saturating_add(amount).min(actor.max_hp);}
    let lost=before.saturating_sub(actor.hp);
    if ooze {
        // This script sets IGNORE_SUBSTITUTE, but not PASSIVE_DAMAGE:
        // Bide tracks full damage and Counter/Mirror Coat records actual loss.
        b.bide_feed(player,u32::from(amount));
        b.single_damage_record(usize::from(!player), amount, lost, Some(physical));
        if player {
            if physical {b.player_took_phys=lost;} else {b.player_took_special=lost;}
        } else if physical {b.enemy_took_phys=lost;} else {b.enemy_took_special=lost;}
        steps.push(Step::ShowText(format!("{name} sucked up the liquid ooze!")));
        if (if player {b.player.hp} else {b.enemy.hp})==0 {
            b.move_end_faints[usize::from(!player)]=true;
            b.move_end_turn_stopped=true;
            steps.push(Step::Faint {enemy_fainted:!player});
        }
    } else {
        b.single_passive_hp_packet(-i32::from(amount));
        steps.push(Step::ShowText(format!("{name} drained energy!")));
    }
}

/// Shell Bell requires a recorded nonzero HP loss (body or substitute).
/// A living, injured holder heals at least one HP; healing is untracked.
pub(super) fn shell_bell_after_hit(b: &mut Battle, player: bool, dealt: u16, steps: &mut Vec<Step>) -> bool {
    if dealt==0 || dealt==u16::MAX {return false;}
    let name=if player {b.player.display_name().to_string()} else {b.foe_name()};
    let actor=if player {&mut b.player} else {&mut b.enemy};
    if actor.hp==0 || actor.hp>=actor.max_hp || actor.held_behavior()!=Some("SHELL_BELL") {return false;}
    let item_label = if actor.held_item.as_deref() == Some("ENIGMA_BERRY") {
        actor.held_display_name(firered_data::ItemDb::shared())
    } else {
        "SHELL BELL".to_string()
    };
    actor.hp=actor.hp.saturating_add((dealt/8).max(1)).min(actor.max_hp);
    b.single_move_registers.special[usize::from(player)].first_damage = 0;
    b.single_passive_hp_packet(-i32::from((dealt/8).max(1)));
    steps.push(Step::ShowTextPage(format!("{name}'s {item_label}"),"restored its HP a little!".into()));
    true
}

/// ON_DAMAGE's Rough Skin accepts body damage even from a fainted
/// defender, rejects a dead attacker, and bypasses the attacker's substitute.
pub(super) fn rough_skin_after_hit(b: &mut Battle, player: bool, had_sub: bool, contact: bool, steps: &mut Vec<Step>) {
    let actor=if player {&b.player} else {&b.enemy};
    let target=if player {&b.enemy} else {&b.player};
    if !contact || had_sub || actor.hp==0 || target.ability.as_deref()!=Some("ROUGH_SKIN") {return;}
    let target_down=target.hp==0;
    let chip=abilities::rough_skin_damage(actor.max_hp);
    let name=actor.display_name().to_string();
    let left=actor.hp.saturating_sub(chip);
    if player {b.player.hp=left;} else {b.enemy.hp=left;}
    b.single_passive_hp_packet(i32::from(chip));
    b.move_end_turn_stopped=target_down || left==0;
    b.bide_feed(player,u32::from(chip));
    steps.push(Step::ShowText(format!("{name} was hurt by the rough skin!")));
    if left==0 {
        b.move_end_faints[usize::from(!player)]=true;
        steps.push(Step::Faint {enemy_fainted:!player});
    }
}

/// Contact status abilities and Cute Charm run after the target HP update.
/// Ability-originated status bypasses Safeguard/Shield Dust, but keeps
/// existing-status, type/ability immunity and Uproar's sleep gate.
pub(super) fn contact_status_after_hit(b: &mut Battle, dex: &Pokedex, player: bool, had_sub: bool,
    contact: bool, steps: &mut Vec<Step>) {
    let actor=if player {&b.player} else {&b.enemy};
    if !contact || had_sub || actor.hp==0 {return;}
    let target=if player {&b.enemy} else {&b.player};
    let ability=target.ability.clone();
    if ability.as_deref()==Some("CUTE_CHARM") {
        if target.hp==0 {return;}
        let roll=b.rng.next(3);
        let actor=if player {&b.player} else {&b.enemy};
        let target=if player {&b.enemy} else {&b.player};
        let love=if player {b.player_love} else {b.enemy_love};
        let compatible=matches!((actor.female,target.female),(Some(a),Some(d)) if a!=d);
        if roll==0 && compatible && love==0 && !abilities::oblivious(actor.ability.as_deref()) {
            if player {b.player_love=1;} else {b.enemy_love=1;}
            steps.push(Step::ShowText("It got infatuated!".into()));
        }
        return;
    }
    let status=match ability.as_deref() {
        Some("STATIC") if b.rng.next(3)==0=>Some(StatusCondition::Paralysis),
        Some("FLAME_BODY") if b.rng.next(3)==0=>Some(StatusCondition::Burn),
        Some("POISON_POINT") if b.rng.next(3)==0=>Some(StatusCondition::Poison),
        Some("EFFECT_SPORE") if b.rng.next(10)==0=>{
            let mut pick=b.rng.next(4);while pick==0 {pick=b.rng.next(4);}
            Some(match pick {1=>StatusCondition::Sleep(0),2=>StatusCondition::Poison,_=>StatusCondition::Paralysis})
        }
        _=>None,
    };
    let Some(mut status)=status else {return;};
    let actor=if player {&b.player} else {&b.enemy};
    let existing=if player {b.player_status} else {b.enemy_status};
    let sleeping=matches!(status,StatusCondition::Sleep(_));
    if !existing.is_none() || firered_data::status_immune(dex,actor.ability.as_deref(),&actor.type_ids,status)
        || (sleeping && actor.ability.as_deref()!=Some("SOUNDPROOF") && (b.player_uproar>0 || b.enemy_uproar>0)) {return;}
    if sleeping {b.cancel_multi_turn(player);status=StatusCondition::Sleep(roll_sleep_duration(b.rng.next(4)));}
    if player {b.player_status=status;} else {b.enemy_status=status;}
    steps.push(Step::StatusInflict {is_player_target:player,status});
    b.record_single_status_effect(status, false);
}

impl Battle {

    /// Cmd_rapidspinfree repeats until wrap, seed and own-side spikes have
    /// each been cleared, printing one page for each in that order.
    pub(super) fn rapid_spin_free(&mut self,player:bool)->Vec<Step> {
        let (actor,source)=if player {(self.player.display_name().to_string(),self.enemy.display_name().to_string())}
            else {(self.enemy.display_name().to_string(),self.player.display_name().to_string())};
        let (bound,wrap,seeded,spikes)=if player {(&mut self.player_trapped,&mut self.player_wrap_move,&mut self.player_seeded,&mut self.enemy_spikes)}
            else {(&mut self.enemy_trapped,&mut self.enemy_wrap_move,&mut self.enemy_seeded,&mut self.player_spikes)};
        let mut pages=Vec::new();
        if *bound>0 {
            *bound=0;
            let label=wrap.take().map(|mv|move_label(&mv).to_string()).unwrap_or_else(||"the bind".into());
            pages.push(Step::ShowText(format!("{actor} got free of\n{source}'s {label}!")));
        }
        if *seeded {*seeded=false;pages.push(Step::ShowText(format!("{actor} shed\nLEECH SEED!")));}
        if *spikes>0 {*spikes=0;pages.push(Step::ShowText(format!("{actor} blew away\nSPIKES!")));}
        pages
    }

    /// ENDTURN_ITEMS1 / ENDTURN_ITEMS2 — `ItemBattleEffects(ITEMEFFECT_NORMAL,
    /// battler, moveTurn)` (battle_util.c:780-788). The `move_turn` flag is
    /// the ROM's own: every HP / PP / flavour / stat branch carries
    /// `&& !moveTurn`, so the second pass only re-checks the status berries,
    /// the two herbs and the flavour cure.
    ///
    /// M1076 adds the rest of the ROM's ITEMEFFECT_NORMAL arms that were still
    /// missing here: WHITE_HERB (`HOLD_EFFECT_RESTORE_STATS` :2609-2624),
    /// MENTAL_HERB (`HOLD_EFFECT_CURE_ATTRACT` :2819-2827), the five flavor
    /// berries (`TRY_EAT_CONFUSE_BERRY` :2454-2469), the five pinch stat
    /// berries (:2655-2688), LANSAT (`HOLD_EFFECT_CRITICAL_UP` :2681-2687) and
    /// STARF (`HOLD_EFFECT_RANDOM_STAT_UP` :2690-2718).
    pub(super) fn studio_held_hit_timed(&mut self,is_player:bool,steps:&mut Vec<Step>) {
        let before=if is_player {self.player.hp}else{self.enemy.hp};
        let index=steps.len();self.studio_held_hit(is_player,steps);
        let after=if is_player {self.player.hp}else{self.enemy.hp};
        if before!=after {steps.insert(index,Step::ChangeHp{enemy:!is_player,before,after});}
    }

    pub(super) fn studio_held_hit(&mut self, is_player: bool, steps: &mut Vec<Step>) {
        let mon = if is_player { &mut self.player } else { &mut self.enemy };
        if let Some(effect) = firered_data::studio_items::held_heal_event_with_status(mon,"after_hit_heal",Some(if is_player { self.player_status } else { self.enemy_status })) {
            if effect.consumed.is_some() {
                if is_player { self.player_last_consumed=effect.consumed; } else { self.enemy_last_consumed=effect.consumed; }
            }
            steps.push(Step::ShowText(effect.text));
        }
    }

    pub(super) fn ent_items(&mut self, is_player: bool, move_turn: bool, steps: &mut Vec<Step>) {
        self.ent_items_report(is_player, move_turn, steps);
    }
}
