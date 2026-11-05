//! Trainer items for single battles and field menus.

use super::*;

/// `AI_itemFlags` for a cure item (battle_ai_switch_items.c:602-631): which
/// of the statuses the item's ITEM3 bits cover the mon actually has.
pub fn ai_cure_flags(name: &str, status: StatusCondition) -> u8 {
    ai_cure_flags_for(Pokedex::shared(),name,status)
}

pub fn ai_cure_flags_for(dex:&Pokedex,name: &str, status: StatusCondition) -> u8 {
    use crate::bag_use::CureSpec;
    let Some(spec) = crate::bag_use::cure_spec_with_effect(name,dex.item_effect(name)) else { return 0 };
    let covers = |kind: &str| match spec {
        CureSpec::All => true,
        CureSpec::Single(k) => k == kind,
    };
    let mut bits = 0u8;
    match status {
        StatusCondition::Sleep(_) if covers("SLEEP") => bits |= ai_item_flags::SLEEP,
        StatusCondition::Poison if covers("POISON") => bits |= ai_item_flags::POISON,
        StatusCondition::Burn if covers("BURN") => bits |= ai_item_flags::BURN,
        StatusCondition::Freeze if covers("FREEZE") => bits |= ai_item_flags::FREEZE,
        StatusCondition::Paralysis if covers("PARALYSIS") => bits |= ai_item_flags::PARALYSIS,
        StatusCondition::Confusion(_) if covers("CONFUSION") => bits |= ai_item_flags::CONFUSION,
        _ => {}
    }
    bits
}

/// Native medicine decisions read status1 and STATUS2_CONFUSION separately.
pub fn ai_battler_cure_flags(name: &str, status: StatusCondition, confusion: u8) -> u8 {
    ai_battler_cure_flags_for(Pokedex::shared(), name, status, confusion)
}

pub fn ai_battler_cure_flags_for(dex: &Pokedex, name: &str, status: StatusCondition, confusion: u8) -> u8 {
    ai_cure_flags_for(dex, name, status)
        | if confusion > 0 { ai_cure_flags_for(dex, name, StatusCondition::Confusion(confusion)) } else { 0 }
}

/// `AI_itemFlags` for an X item (battle_ai_switch_items.c:632-654) — the
/// LOWEST set bit is the stat the message names.
pub fn ai_x_stat_flags(name: &str) -> u8 {
    ai_x_stat_flags_for(Pokedex::shared(),name)
}

pub fn ai_x_stat_flags_for(dex:&Pokedex,name: &str) -> u8 {
    if name == "DIRE_HIT" {
        return ai_item_flags::DIRE_HIT;
    }
    match crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name)) {
        Some(StatKind::Attack) => ai_item_flags::X_ATTACK,
        Some(StatKind::Defense) => ai_item_flags::X_DEFEND,
        Some(StatKind::Speed) => ai_item_flags::X_SPEED,
        Some(StatKind::SpAtk) => ai_item_flags::X_SPATK,
        Some(StatKind::Accuracy) => ai_item_flags::X_ACCURACY,
        _ => 0,
    }
}

/// `HandleAction_UseItem`'s `MULTISTRING_CHOOSER` for a cured status
/// (battle_main.c:4178-4193) over `gTrainerItemCuredStatusStringIds`
/// (battle_message.c:1195-1203): confusion is reported alone when it is the
/// only thing cured, and otherwise the flags shift down to their lowest set
/// bit.
pub fn ai_cure_message_line(flags: u8, mon: &str, item: &str) -> (String, String) {
    const SUFFIX: [&str; 6] = [
        "snapped it out of confusion!",
        "cured paralysis!",
        "defrosted it!",
        "healed its burn!",
        "cured poison!",
        "woke it from its sleep!",
    ];
    let mut shift = 0usize;
    let mut bits = flags;
    if bits & ai_item_flags::CONFUSION != 0 {
        if bits & 0x3E != 0 {
            shift = 5;
        }
    } else {
        while bits & 1 == 0 && shift < 7 {
            bits >>= 1;
            shift += 1;
        }
    }
    let suffix = SUFFIX.get(shift).copied().unwrap_or(SUFFIX[0]);
    (format!("{mon}'s {item}"), suffix.to_string())
}

/// `GetAI_ItemType` (battle_ai_switch_items.c:546-560) — the ROM tests
/// FULL_RESTORE, then ITEM4_HEAL_HP, then ITEM3_STATUS_ALL, then the
/// ITEM0/1/2 stat bits, then ITEM3_GUARD_SPEC, in that order. The port's item
/// table carries those effects as derived fields (heal amount / cure mask /
/// the X-item names), so the same order is expressed over them.
pub fn ai_item_type_of(name: &str, item: &firered_data::items::ItemData) -> AiItemType {
    ai_item_type(name, item)
}

pub(super) fn ai_item_type(name: &str, _item: &firered_data::items::ItemData) -> AiItemType {
    ai_item_type_for(Pokedex::shared(),name)
}

pub fn ai_item_type_for(dex:&Pokedex,name:&str)->AiItemType {
    let effect_name = dex.items().behavior_name(name);
    if effect_name == "FULL_RESTORE" && dex.item_effect(name).is_none() {
        return AiItemType::FullRestore;
    }
    if crate::bag_use::hp_heal_with_effect(name,dex.item_effect(name)).is_some() {
        return AiItemType::HealHp;
    }
    if crate::bag_use::cure_spec_with_effect(name,dex.item_effect(name)).is_some() {
        return AiItemType::CureCondition;
    }
    if crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name)).is_some() || (effect_name == "DIRE_HIT" && dex.item_effect(name).is_none()) {
        return AiItemType::XStat;
    }
    if effect_name == "GUARD_SPEC" && dex.item_effect(name).is_none() {
        return AiItemType::GuardSpec;
    }
    AiItemType::NotRecognizable
}

/// `MAX_TRAINER_ITEMS` (include/constants/battle.h): the trainer's battle
/// item tray is four slots wide.
pub const MAX_TRAINER_ITEMS: usize = 4;

/// The trainer's battle item tray — `BATTLE_HISTORY->trainerItems` plus the
/// `itemsNo` it was filled with (battle_ai_script_commands.c:262-286, only
/// filled for ordinary trainer battles).
///
/// The ROM zeroes a spent slot instead of compacting the list: `ShouldUseItem`'s
/// budget rule (battle_ai_switch_items.c:578) counts *remaining slots* against
/// the number of living party mons (`validMons > (itemsNo - i) + 1`), so the
/// slot positions and the original count both matter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrainerItems {
    pub(super) slots: [Option<String>; MAX_TRAINER_ITEMS],
    /// `itemsNo`: how many items the battle started with (never recomputed).
    pub(super) no: u8,
}

impl TrainerItems {
    /// Fill the tray from the trainer's `.items` list (`BattleAI_HandleItemUse
    /// BeforeAISetup`: at most four, `ITEM_NONE` entries dropped).
    pub fn from_list(list: &[String]) -> Self {
        let mut slots: [Option<String>; MAX_TRAINER_ITEMS] = Default::default();
        let mut no = 0u8;
        for (i, name) in list.iter().take(MAX_TRAINER_ITEMS).enumerate() {
            if name.is_empty() {
                continue;
            }
            slots[i] = Some(name.clone());
            no += 1;
        }
        Self { slots, no }
    }

    /// Convenience for tests and fixtures.
    pub fn from_names(names: &[&str]) -> Self {
        Self::from_list(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>())
    }

    /// The `itemsNo` the tray was filled with.
    pub fn no(&self) -> u8 {
        self.no
    }

    /// The item still sitting in `slot`, if any.
    pub fn name(&self, slot: usize) -> Option<&str> {
        self.slots.get(slot)?.as_deref()
    }

    /// `BATTLE_HISTORY->trainerItems[i] = 0` (battle_ai_switch_items.c:669):
    /// the slot is spent.
    pub fn spend(&mut self, slot: usize) {
        if let Some(s) = self.slots.get_mut(slot) {
            *s = None;
        }
    }

    /// How many items are left.
    pub fn len(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The remaining items in slot order.
    pub fn names(&self) -> Vec<String> {
        self.slots.iter().flatten().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.slots = Default::default();
        self.no = 0;
    }
}

/// `GetAI_ItemType` (battle_ai_switch_items.c:546-560): what an item does,
/// tested in the ROM's own order. The port's item table carries the derived
/// effect fields (heal amount, cure mask) rather than the raw `ITEM0..4`
/// bytes, so the classification reads those — see docs/regression-m548.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiItemType {
    FullRestore,
    HealHp,
    CureCondition,
    XStat,
    GuardSpec,
    /// No AI use case: `ShouldUseItem` aborts the whole scan on one of these
    /// (:655-656) — the ROM returns FALSE immediately.
    NotRecognizable,
}

/// Everything `ShouldUseItem` reads that is *not* engine-specific: the two
/// battle engines (single and double) each build one of these from their own
/// battler state.
pub struct AiItemContext<'a> {
    /// The battler that would drink it (`gBattleMons[gActiveBattler]`).
    pub mon: &'a Mon,
    /// Its battle-side status mirror.
    pub status: StatusCondition,
    /// STATUS2_CONFUSION, independent of the primary status mirror.
    pub confusion: u8,
    /// Living party members behind it — the ROM's `validMons`
    /// (battle_ai_switch_items.c:568-573 walks the whole party).
    pub valid_mons: usize,
    /// `gDisableStructs[battler].isFirstTurn` (this port's stand-in is the
    /// battle's first turn, the same one Fake Out uses).
    pub first_turn: bool,
    /// The side's MIST timer (`gSideTimers[side].mistTimer`).
    pub mist: u8,
    /// The trainer's four-slot tray (`BATTLE_HISTORY->trainerItems`).
    pub slots: &'a TrainerItems,
}

/// `ShouldUseItem` (battle_ai_switch_items.c:562-674): walk the tray in slot
/// order, apply the budget rule and each item class's own trigger, and return
/// the slot it would spend. No RNG — every branch is a threshold.
pub fn should_use_item(ctx: &AiItemContext) -> Option<(usize, AiItemType)> {
    should_use_item_for(Pokedex::shared(),ctx)
}

pub fn should_use_item_for(dex:&Pokedex,ctx:&AiItemContext)->Option<(usize,AiItemType)> {
    let db = dex.items();
    let items_no = ctx.slots.no() as i32;
    for i in 0..MAX_TRAINER_ITEMS {
        // :578 — later slots are only worth spending while the party is
        // small: `if (i && validMons > (itemsNo - i) + 1) continue;`
        if i > 0 && ctx.valid_mons as i32 > (items_no - i as i32) + 1 {
            continue;
        }
        let Some(name) = ctx.slots.name(i).map(|n| n.to_string()) else { continue };
        let Some(_item) = db.get(&name) else { continue };
        let kind = ai_item_type_for(dex,&name);
        let hp = ctx.mon.hp;
        let max_hp = ctx.mon.max_hp.max(1);
        let should_use = match kind {
            // :587-593 — AI_ITEM_FULL_RESTORE.
            AiItemType::FullRestore => hp != 0 && hp < max_hp / 4,
            // :594-601 — AI_ITEM_HEAL_HP: below a quarter, or the wound is
            // bigger than the potion (the ROM's own, backwards-looking test:
            // `maxHP - hp > itemEffects[paramOffset]`).
            AiItemType::HealHp => match crate::bag_use::hp_heal_with_effect(&name,dex.item_effect(&name)) {
                None => false,
                Some(spec) => {
                    let healed = match spec {
                        crate::bag_use::HealSpec::Fixed(n) => n,
                        crate::bag_use::HealSpec::Full => u16::MAX,
                    };
                    hp != 0 && (hp < max_hp / 4 || max_hp - hp > healed)
                }
            },
            // :602-631 — AI_ITEM_CURE_CONDITION: any status the item's ITEM3
            // bits cover (the flags pick the message).
            AiItemType::CureCondition => ai_battler_cure_flags_for(dex, &name, ctx.status, ctx.confusion) != 0,
            // :632-654 — AI_ITEM_X_STAT / GUARD_SPEC only on the first turn.
            AiItemType::XStat => ctx.first_turn,
            AiItemType::GuardSpec => ctx.first_turn && ctx.mist == 0,
            // :655-656 — the ROM aborts the whole scan here.
            AiItemType::NotRecognizable => return None,
        };
        if should_use {
            return Some((i, kind));
        }
    }
    None
}

/// The medicine half of an AI item use: the shared bag table
/// (`PokemonUseItemEffects`) on a copy of the battler, with the battle-side
/// status mirror folded in first (mid-battle that mirror is the live status).
/// `None` means no effect at execution; the caller owns tray consumption.
/// Doubles reserves and spends its chosen item during action selection.
pub fn apply_ai_medicine(name: &str, mon: &Mon, status: StatusCondition, confusion: &mut u8) -> Option<Mon> {
    apply_ai_medicine_with_catalog(Pokedex::shared(), name, mon, status, confusion)
}

pub fn apply_ai_medicine_with_catalog(dex: &Pokedex, name: &str, mon: &Mon, status: StatusCondition, confusion: &mut u8) -> Option<Mon> {
    let growth = dex.growth();
    let mut copy = mon.clone();
    copy.status = status_option(status);
    match crate::bag_use::apply_item_to_battler(name, &mut copy, confusion, false, &growth, &dex) {
        crate::bag_use::ItemApplyOutcome::Used { .. } => Some(copy),
        _ => None,
    }
}

/// The ROM's item page for the *opponent* (`BattleScript_AIUse*`,
/// data/battle_scripts_2.s:134-169): the effect line under the
/// "{trainer} / used {item}!" page both engines print first.
pub fn ai_item_effect_page(
    mon_name: &str,
    display: &str,
    kind: AiItemType,
    flags: u8,
) -> (String, String) {
    match kind {
        AiItemType::FullRestore | AiItemType::HealHp => {
            (format!("{mon_name}'s {display}"), "restored health!".to_string())
        }
        AiItemType::CureCondition => ai_cure_message_line(flags, mon_name, display),
        AiItemType::XStat => {
            if flags & ai_item_flags::DIRE_HIT != 0 {
                // gText_PkmnUsedXToGetPumped ("to hustle!").
                (format!("{mon_name} used"), format!("{display} to hustle!"))
            } else {
                let stat = match flags {
                    ai_item_flags::X_ATTACK => StatKind::Attack,
                    ai_item_flags::X_DEFEND => StatKind::Defense,
                    ai_item_flags::X_SPEED => StatKind::Speed,
                    ai_item_flags::X_SPATK => StatKind::SpAtk,
                    _ => StatKind::Accuracy,
                };
                (
                    format!("Using {display}, the {}", crate::bag_use::x_stat_label(stat)),
                    format!("of {mon_name} rose!"),
                )
            }
        }
        AiItemType::GuardSpec => (format!("{mon_name} became"), "shrouded in MIST!".to_string()),
        AiItemType::NotRecognizable => (String::new(), String::new()),
    }
}

/// `TypeCalc(move, foe) & MOVE_RESULT_SUPER_EFFECTIVE`: one of `mon`'s moves
/// is super effective against `foe` — the check both
/// `GetMostSuitableMonToSwitchInto` (:497) and
/// `FindMonWithFlagsAndSuperEffective` (:290) run on a bench candidate.
pub fn mon_has_se_move(pokedex: &Pokedex, chart: &TypeChart, mon: &Mon, foe: &Mon) -> bool {
    mon.moves.iter().any(|(n, _)| {
        pokedex
            .move_(n)
            .is_some_and(|mv| matches!(chart.effectiveness(pokedex, mv.type_id, foe), 20 | 40))
    })
}

/// `AreStatsRaised` (:223-234): more than three stages above neutral, the
/// decomp's stages being 0..12 with 6 neutral.
pub fn stats_raised(stages: &StatStages) -> bool {
    (0..7)
        .map(|k| stage_of(stages, stat_kind(k)) as i32)
        .filter(|s| *s > 0)
        .sum::<i32>()
        > 3
}

/// `GetMostSuitableMonToSwitchInto` (battle_ai_switch_items.c:428-544) over a
/// candidate list: first by defensive typing (the `foe`'s own types against
/// each candidate, `ModulateByTypeEffectiveness` :404-427), requiring a
/// super-effective move in return (:491-504), then by raw damage (:515-543).
/// The two engines differ only in what they hand in: the single battle passes
/// its whole queue with the player's active as `foe`, the double battle the
/// bench minus the mons already spoken for, with `foe` being one of the
/// player's two battlers drawn at random (:440-450).
pub fn best_switch_in(
    pokedex: &Pokedex,
    chart: &TypeChart,
    bench: &[Mon],
    foe: &Mon,
    foe_stages: &StatStages,
) -> Option<usize> {
    if bench.is_empty() {
        return None;
    }
    let mut invalid = vec![false; bench.len()];
    loop {
        let mut best: Option<usize> = None;
        let mut best_dmg = 0u32;
        for (i, m) in bench.iter().enumerate() {
            if invalid[i] {
                continue;
            }
            // ModulateByTypeEffectiveness (:404-427): the foe's own two
            // types, multiplied into a 10 base in integer steps.
            let mut type_dmg = 10u32;
            for t in &foe.type_ids {
                type_dmg = type_dmg * chart.effectiveness(pokedex, *t, m) as u32 / 10;
            }
            if best_dmg < type_dmg {
                best_dmg = type_dmg;
                best = Some(i);
            }
        }
        let Some(i) = best else { break };
        if mon_has_se_move(pokedex, chart, &bench[i], foe) {
            return Some(i);
        }
        invalid[i] = true;
    }
    // The fallback (:517-543): whoever deals the most damage with any move.
    let mut best: Option<usize> = None;
    let mut best_dmg = 0u16;
    for (i, m) in bench.iter().enumerate() {
        for (n, _) in &m.moves {
            let Some(mv) = pokedex.move_(n) else { continue };
            if mv.power <= 1 {
                continue;
            }
            let (dmg, _) = calc_damage_ctx(
                pokedex,
                chart,
                m,
                &StatStages::default(),
                m.status.unwrap_or(StatusCondition::None),
                foe,
                foe_stages,
                mv,
            );
            if best_dmg < dmg {
                best_dmg = dmg;
                best = Some(i);
            }
        }
    }
    best
}

impl Battle {

    /// `ShouldUseItem` (battle_ai_switch_items.c:562-674): walk the tray in
    /// slot order and decide whether to spend one. Returns the slot, the
    /// item's `GetAI_ItemType` class and the `AI_itemFlags` bits the message
    /// needs. No RNG: every branch is a threshold.
    pub(super) fn ai_should_use_item(&mut self) -> Option<(usize,AiItemType)> {self.ai_should_use_item_for(Pokedex::shared())}
    pub(super) fn ai_should_use_item_for(&self,dex:&Pokedex)->Option<(usize,AiItemType)> {
        if !self.is_trainer{return None;}
        should_use_item_for(dex,&AiItemContext{mon:&self.enemy,status:self.enemy_status,confusion:self.enemy_confusion,valid_mons:1+self.enemy_queue.iter().filter(|m|m.hp>0).count(),first_turn:self.battle_turn==1,mist:self.enemy_mist,slots:&self.trainer_items})
    }

    /// The `AI_itemFlags` bits for the tray's cure items — see the free
    /// `ai_cure_flags` below.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn ai_cure_flags(&self, name: &str) -> u8 {
        ai_battler_cure_flags(name, self.enemy_status, self.enemy_confusion)
    }

    /// `AI_itemFlags` for the tray's X items — see the free `ai_x_stat_flags`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn ai_x_stat_flags(&self, name: &str) -> u8 {
        ai_x_stat_flags(name)
    }

    /// `ShouldUseItem`'s effect half: `Cmd_useitemonopponent`
    /// (battle_script_commands.c:6050-6056) runs `PokemonUseItemEffects` on
    /// the *party row*, so this port runs the same shared table the bag uses
    /// (`crate::bag_use::apply_item_to_pokemon`) on a copy of the active mon.
    pub(super) fn ai_apply_item(&mut self, dex: &Pokedex, name: &str, kind: AiItemType) -> Option<u16> {
        match kind {
            AiItemType::FullRestore | AiItemType::HealHp | AiItemType::CureCondition => {
                let growth = dex.growth();
                let mut mon = self.enemy.clone();
                // Mid-battle the *mirror* is the live status (a party row only
                // learns about it on the way out), so it is written onto the
                // copy before the shared table reads it.
                mon.status = status_option(self.enemy_status);
                let old_hp = mon.hp;
                match crate::bag_use::apply_item_to_battler(name, &mut mon, &mut self.enemy_confusion, false, &growth, &dex) {
                    // A refused item (nothing to do) stays in the tray: the
                    // ROM never reaches the consume step.
                    crate::bag_use::ItemApplyOutcome::Used { .. } => {
                        self.enemy = mon;
                        // The party row stays the source of truth for the
                        // battle-side status mirror, as on the player's own
                        // item path (`use_item`).
                        self.enemy_status =
                            self.enemy.status.clone().unwrap_or(StatusCondition::None);
                        if self.enemy_status.is_none() { self.enemy_toxic_turns = 0; self.enemy_nightmare = false; }
                        Some(old_hp)
                    }
                    _ => None,
                }
            }
            AiItemType::XStat => {
                if name == "DIRE_HIT" {
                    self.enemy_focus = true;
                    return Some(0);
                }
                let stat = crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name))?;
                if self.enemy_stages.modify(stat, 1) {
                    Some(0)
                } else {
                    None
                }
            }
            // ITEM3_GUARD_SPEC rides the side's MIST timer
            // (gSideTimers[side].mistTimer = 5).
            AiItemType::GuardSpec => {
                self.enemy_mist = 5;
                Some(0)
            }
            AiItemType::NotRecognizable => None,
        }
    }

    /// `AI_TrySwitchOrUseItem`'s item half (battle_ai_switch_items.c:358-400
    /// over `ShouldUseItem`) with `HandleAction_UseItem`'s page for the
    /// opponent (battle_main.c:4150-4227 → `gBattlescriptsForUsingItem`,
    /// data/battle_scripts_2.s:134-169): an empty box, "{class} {name} /
    /// used {item}!", then the effect's own line. Using an item spends the
    /// turn (`B_ACTION_USE_ITEM`), which `plan_turn` turns into the flinch
    /// flag.
    pub(super) fn try_enemy_item(&mut self) -> Vec<Step> { self.try_enemy_item_for(Pokedex::shared()) }
    pub(super) fn try_enemy_item_for(&mut self, dex: &Pokedex) -> Vec<Step> {
        if self.locked_action_move(false).is_some() { return Vec::new(); }
        let Some((slot, kind)) = self.ai_should_use_item_for(dex) else { return Vec::new(); };
        let Some(name) = self.trainer_items.name(slot).map(|n| n.to_string()) else {
            return Vec::new();
        };
        // `AI_itemFlags` are set during the *decision* (battle_ai_switch_items.c:
        // 599-654) and only read back by the battle script, so they are
        // captured before the effect clears the status they describe.
        let flags = match kind {
            AiItemType::CureCondition => ai_battler_cure_flags_for(dex,&name,self.enemy_status,self.enemy_confusion),
            AiItemType::XStat => ai_x_stat_flags_for(dex,&name),
            _ => 0,
        };
        if self.defer_action_execution {
            // AI spends its inventory during selection; the actual item
            // script applies the effect only in its scheduled action slot.
            self.trainer_items.spend(slot);
            return vec![Step::ExecuteTrainerItem {name,kind,flags}];
        }
        self.trainer_items.spend(slot);
        self.execute_trainer_item(dex, name, kind, flags)
    }

    pub(super) fn execute_trainer_item(&mut self, dex: &Pokedex, name: String, kind: AiItemType, flags: u8) -> Vec<Step> {
        let Some(old_hp) = self.ai_apply_item(dex, &name, kind) else { return Vec::new() };
        // SE_USE_ITEM — the scripts' own `playse` (data/battle_scripts_2.s:138).
        self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_USE_ITEM));
        let display = dex.items().display_name(&name);
        let trainer = self.trainer_name.clone();
        let mon = self.enemy.display_name().to_string();
        let mut steps = vec![
            // `printstring STRINGID_EMPTYSTRING3` + `pause B_WAIT_TIME_MED`.
            Step::ShowText(String::new()),
            Step::ShowTextPage(trainer, format!("used {display}!")),
        ];
        let effect = ai_item_effect_page(&mon, &display, kind, flags);
        steps.push(Step::ShowTextPage(effect.0, effect.1));
        // The heal's HP bar crawls from where it was (healthbarupdate).
        if old_hp != self.enemy.hp {
            self.hp_anim = Some((true, old_hp as i32, self.enemy.hp));
        }
        steps
    }
}
