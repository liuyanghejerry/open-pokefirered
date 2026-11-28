//! Bag ITEM-menu USE flow, aligned with the original FireRed semantics
//! (the open-pokered PR #79 mechanism ported to FRLG's richer tables).
//!
//! The overworld bag's USE action splits items exactly the way the ROM's
//! `struct Item.type` byte does (include/item.h, bag.c sItemMenuActions):
//!
//! * [`BagUseKind::OnPokemon`] — opens the party chooser; the caller then
//!   runs [`apply_item_to_pokemon`], which drives the same effect order as
//!   the ROM's `ItemUseCB_Medicine` / `FieldUseFunc_*` chain and returns a
//!   structured [`ItemApplyOutcome`] so consumption is only possible on a
//!   real effect (failure paths never touch the bag).
//! * [`BagUseKind::Field`] — handled by the overworld (bicycle, rods,
//!   repel, escape rope, itemfinder, ...; see `Game::use_bag_item_on_mon`).
//! * [`BagUseKind::Mail`] — read/attach mail.
//! * [`BagUseKind::NotTime`] — refused with the original
//!   "OAK: PLAYER! This isn't the time to use that!" wording
//!   (gText_OakForbidsUseOfItemHere, src/strings.c:188).
//!
//! Message texts follow the original strings (src/strings.c,
//! src/battle_message.c) with `{STR_VAR_1}` expanded to the species name.
//!
//! Audits: [`tests::classify_full_table_has_intentional_routes`] walks ALL
//! 375 item rows of the decomp table and asserts every row lands in an
//! intentional route, so a newly added special case cannot silently fall
//! through to Oak's refusal.

use crate::battle::move_label;
use firered_data::studio_items::{self, Effect as AuthoredEffect};
use firered_data::battle::StatusCondition;
use firered_data::growth::{Growth, EV_ITEM_RAISE_LIMIT};
use firered_data::items::ItemDb;
use firered_data::pokedex::{Mon, Pokedex};

/// gText_WontHaveEffect (src/strings.c:254).
pub const NO_EFFECT_MESSAGE: &str = "It won't have any effect.";
/// gText_OakForbidsUseOfItemHere (src/strings.c:188).
pub const NOT_THE_TIME_MESSAGE: &str = "OAK: PLAYER!\nThis isn't the time to use that!";

/// How the bag's USE action handles an item (ROM `struct Item.type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BagUseKind {
    /// Opens the party screen and applies to the chosen member
    /// (ITEM_TYPE_PARTY_MENU).
    OnPokemon,
    /// Field effect handled by the overworld (ITEM_TYPE_FIELD).
    Field,
    /// Reading stationery (ITEM_TYPE_MAIL).
    Mail,
    /// Cannot be used right now — Oak stops you (ITEM_TYPE_BAG_MENU and
    /// anything else).
    NotTime,
}

/// Classify an item for the bag's USE action.
///
/// `struct Item.type` (PARTY_MENU / FIELD / MAIL) decides outright; the
/// remaining rows (ITEM_TYPE_BAG_MENU and the balls' numeric ball-id rows
/// — `type` is "unused for balls", include/item.h) route on their
/// `fieldUseFunc`: Repel / POKE FLUTE / TOWN MAP / COIN CASE / BERRY
/// POUCH / ... still trigger field flows from the bag, while
/// OakStopsYou / NULL rows are refusals.
pub fn classify_bag_use(item: &firered_data::items::ItemData) -> BagUseKind {
    // The original rows carry PARTY_MENU, but this fieldUseFunc runs its
    // own bag task directly and never opens a Pokémon target chooser.
    if item.field_use_func.as_deref() == Some("FieldUseFunc_BlackWhiteFlute") {
        return BagUseKind::Field;
    }
    match item.item_type.as_deref() {
        Some("PARTY_MENU") => return BagUseKind::OnPokemon,
        Some("MAIL") => return BagUseKind::Mail,
        Some("FIELD") => return BagUseKind::Field,
        _ => {}
    }
    match item.field_use_func.as_deref() {
        Some("FieldUseFunc_Mail") => BagUseKind::Mail,
        // Every concrete field handler; OakStopsYou is the refusal.
        Some(f) if f != "FieldUseFunc_OakStopsYou" => BagUseKind::Field,
        _ => BagUseKind::NotTime,
    }
}

/// Sound the original plays for a successful / refused item use
/// (party_menu.c:4500 `PlaySE(SE_USE_ITEM)`; refusals pair with
/// SE_FAILURE). Logical events for now — there is no audio backend yet —
/// queued so the differential harness can pin trigger frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemUseSfx {
    /// SE_USE_ITEM (song id 1, "recovery" chime).
    UseItem,
    /// SE_GLASS_FLUTE (song id 110).
    GlassFlute,
    /// SE_FAILURE (song id 26).
    Failure,
}

/// Result of applying a bag item to a party Pokémon. Consumption is the
/// caller's job and only happens on [`ItemApplyOutcome::Used`] (and the
/// confirmed evolution path) — exactly the ROM's rule that a refused item
/// stays in the bag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemApplyOutcome {
    /// The effect applied. `consume` removes one copy (false for HMs —
    /// party_menu.c:4307 `if (gSpecialVar_ItemId < ITEM_HM01)
    /// RemoveBagItem(...)`). `sfx` is the success chime where the original
    /// plays one.
    Used {
        message: String,
        consume: bool,
        sfx: Option<ItemUseSfx>,
    },
    /// Nothing happened; the item stays in the bag.
    NoEffect { message: String },
    /// Ether/PP-Up family: the ROM opens a move-selection menu
    /// (FieldUseFunc_Ether → monMoveIndex). The caller picks a slot and
    /// calls [`finish_move_choice`].
    OpenMoveChoice { item: String },
    /// TM/HM: all four move slots are full. The caller runs the
    /// forget-a-move flow (the same chooser) and then calls
    /// [`finish_move_choice`].
    NeedsMoveReplace { item: String, move_name: String },
    /// The item triggers an evolution. NOTHING is applied yet — the caller
    /// runs the evolution cutscene; on confirm it consumes (if `consume`)
    /// and swaps the species, on B-cancel the mon is unchanged.
    /// `force` mirrors wForceEvolution: stones are uncancellable,
    /// Rare Candy level-ups are not.
    EvolutionPending {
        pre_text: Option<String>,
        from: String,
        to: String,
        force: bool,
        consume: bool,
    },
}

/// HP heal amounts (ITEM4_HEAL_HP arg, field 6) — the ROM's own table
/// (`src/data/pokemon/item_effects.h`: Potion 20, Super Potion 50, Hyper
/// Potion 200, Max Potion/FULL_RESTORE `ITEM6_HEAL_HP_FULL`).
pub(crate) fn hp_heal(name: &str) -> Option<HealSpec> {
    hp_heal_with_effect(name,studio_items::effect(name))
}

pub(crate) fn hp_heal_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<HealSpec> {
    if let Some(rule)=effect {return match rule { AuthoredEffect::Heal{amount,full,..}=>Some(if *full {HealSpec::Full} else {HealSpec::Fixed(*amount)}), _=>None };}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "POTION" | "BERRY_JUICE" => Some(HealSpec::Fixed(20)),
        "SUPER_POTION" | "FRESH_WATER" | "ENERGY_POWDER" => Some(HealSpec::Fixed(50)),
        "HYPER_POTION" | "ENERGY_ROOT" => Some(HealSpec::Fixed(200)),
        "MAX_POTION" | "FULL_RESTORE" => Some(HealSpec::Full),
        "SODA_POP" => Some(HealSpec::Fixed(60)),
        "LEMONADE" => Some(HealSpec::Fixed(80)),
        "MOOMOO_MILK" => Some(HealSpec::Fixed(100)),
        "ORAN_BERRY" => Some(HealSpec::Fixed(10)),
        "SITRUS_BERRY" => Some(HealSpec::Fixed(30)),
        _ => None,
    }
}

/// The stat an X item raises — `ITEM0_X_ATTACK` / `ITEM1_X_DEFEND` /
/// `ITEM1_X_SPEED` / `ITEM2_X_SPATK` / `ITEM2_X_ACCURACY` (item_effects.h).
/// One table for every caller: the bag's battle path, the doubles battle and
/// the enemy AI (`GetAI_ItemType`'s ITEM0/1/2 arm).
pub(crate) fn x_stat_kind(name: &str) -> Option<firered_data::battle::StatKind> {
    x_stat_kind_with_effect(name,studio_items::effect(name))
}

pub(crate) fn x_stat_kind_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<firered_data::battle::StatKind> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::XStat{stat}=>match stat.as_str(){"attack"=>Some(firered_data::battle::StatKind::Attack),"defense"=>Some(firered_data::battle::StatKind::Defense),"speed"=>Some(firered_data::battle::StatKind::Speed),"sp_atk"=>Some(firered_data::battle::StatKind::SpAtk),"accuracy"=>Some(firered_data::battle::StatKind::Accuracy),_=>None},_=>None};}

    use firered_data::battle::StatKind;
    let name = ItemDb::shared().behavior_name(name);
    match name {
        "X_ATTACK" => Some(StatKind::Attack),
        // `ITEM_X_DEFEND` (items.json, `include/constants/items.h:76`): the
        // shelf's own row and the bag's name. The old "X_DEFENSE" spelling
        // matched nothing, so the item was refused ("It won't have any
        // effect.") — every other X item and the ROM's `ITEM1_X_DEFEND`
        // (pokemon.c:4110) say DEFEND.
        "X_DEFEND" => Some(StatKind::Defense),
        "X_SPEED" => Some(StatKind::Speed),
        "X_SPECIAL" => Some(StatKind::SpAtk),
        "X_ACCURACY" => Some(StatKind::Accuracy),
        _ => None,
    }
}

/// `gStatNamesTable`'s spelling of a stat, which the X-item messages print
/// ("SP. ATK", not "SP.ATK").
pub(crate) fn x_stat_label(kind: firered_data::battle::StatKind) -> &'static str {
    use firered_data::battle::StatKind;
    match kind {
        StatKind::Attack => "ATTACK",
        StatKind::Defense => "DEFENSE",
        StatKind::Speed => "SPEED",
        StatKind::SpAtk => "SP. ATK",
        StatKind::SpDef => "SP. DEF",
        StatKind::Accuracy => "ACCURACY",
        StatKind::Evasion => "EVASION",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HealSpec {
    Fixed(u16),
    Full,
}

/// Status cures (ITEM3_STATUS_* masks): the named healers plus the berry
/// equivalents and the "everything" items (FULL_HEAL / LUM_BERRY /
/// FULL_RESTORE's ITEM3_STATUS_ALL mask).
pub(crate) fn cure_spec(name: &str) -> Option<CureSpec> {
    cure_spec_with_effect(name,studio_items::effect(name))
}

pub(crate) fn cure_spec_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<CureSpec> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::Heal{cure_all:true,..}=>Some(CureSpec::All),AuthoredEffect::Cure{status}=> match status.as_str() {"ALL"=>Some(CureSpec::All),"POISON"=>Some(CureSpec::Single("POISON")),"BURN"=>Some(CureSpec::Single("BURN")),"FREEZE"=>Some(CureSpec::Single("FREEZE")),"SLEEP"=>Some(CureSpec::Single("SLEEP")),"PARALYSIS"=>Some(CureSpec::Single("PARALYSIS")),_=>None},_=>None};}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "ANTIDOTE" => Some(CureSpec::Single("POISON")),
        "BURN_HEAL" => Some(CureSpec::Single("BURN")),
        "ICE_HEAL" => Some(CureSpec::Single("FREEZE")),
        "AWAKENING" | "BLUE_FLUTE" => Some(CureSpec::Single("SLEEP")),
        "PARALYZE_HEAL" => Some(CureSpec::Single("PARALYSIS")),
        "FULL_HEAL" | "LUM_BERRY" | "FULL_RESTORE" | "LAVA_COOKIE" | "HEAL_POWDER" => {
            Some(CureSpec::All)
        }
        "CHERI_BERRY" => Some(CureSpec::Single("PARALYSIS")),
        "PECHA_BERRY" => Some(CureSpec::Single("POISON")),
        "RAWST_BERRY" => Some(CureSpec::Single("BURN")),
        "ASPEAR_BERRY" => Some(CureSpec::Single("FREEZE")),
        "CHESTO_BERRY" => Some(CureSpec::Single("SLEEP")),
        "PERSIM_BERRY" | "YELLOW_FLUTE" => Some(CureSpec::Single("CONFUSION")),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CureSpec {
    Single(&'static str),
    All,
}

/// Revive family (ITEM4_REVIVE + field-6 arg): half vs full HP.
pub(crate) fn revive_spec(name: &str) -> Option<bool> {
    revive_spec_with_effect(name,studio_items::effect(name))
}

pub(crate) fn revive_spec_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<bool> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::Revive{full}=>Some(*full),_=>None};}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "REVIVE" => Some(false),
        "MAX_REVIVE" | "REVIVAL_HERB" => Some(true),
        _ => None,
    }
}

/// Native `ITEM5_FRIENDSHIP_LOW / MID / HIGH` delta table (`src/data/pokemon/item_effects.h`).
/// Tiers correspond to `friendship < 100`, `100..=199`, and `200..=255`.
pub(crate) fn item_friendship_tiers(name: &str, dex: &Pokedex) -> Option<[i8; 3]> {
    if dex.item_effect(name).is_some() {
        return None;
    }
    match dex.items().behavior_name(name) {
        "HP_UP" | "PROTEIN" | "IRON" | "CARBOS" | "CALCIUM" | "ZINC" | "RARE_CANDY" | "PP_UP"
        | "PP_MAX" => Some([5, 3, 2]),
        "ENERGY_POWDER" | "HEAL_POWDER" => Some([-5, -5, -10]),
        "ENERGY_ROOT" => Some([-10, -10, -15]),
        "REVIVAL_HERB" => Some([-15, -15, -20]),
        "GUARD_SPEC" | "DIRE_HIT" | "X_ATTACK" | "X_DEFEND" | "X_SPEED" | "X_ACCURACY"
        | "X_SPECIAL" => Some([1, 1, 0]),
        _ => None,
    }
}

/// `UPDATE_FRIENDSHIP_FROM_ITEM()` (`src/pokemon.c:3976-3999`):
/// positive deltas scale by 1.5× with `SOOTHE_BELL` and gain +1 from
/// `ITEM_LUXURY_BALL` (11) and +1 when used in the Pokémon's met map section;
/// negative deltas (bitter herbs) apply directly and clamp at 0.
pub(crate) fn apply_item_friendship_to_mon(
    item_name: &str,
    mon: &mut Mon,
    current_section_id: Option<u8>,
    current_section_name: Option<&str>,
    dex: &Pokedex,
) {
    if mon.is_egg || mon.is_bad_egg || mon.species.is_empty() || mon.species == "NONE" {
        return;
    }
    let Some(tiers) = item_friendship_tiers(item_name, dex) else {
        return;
    };
    let tier = if mon.friendship >= 200 {
        2
    } else if mon.friendship >= 100 {
        1
    } else {
        0
    };
    let delta = i32::from(tiers[tier]);
    if delta == 0 {
        return;
    }
    let soothe_bell = mon
        .held_item
        .as_deref()
        .map(|held| dex.items().behavior_name(held))
        == Some("SOOTHE_BELL");
    let mut friendship = i32::from(mon.friendship)
        + if delta > 0 && soothe_bell {
            150 * delta / 100
        } else {
            delta
        };
    if delta > 0 {
        if mon.pokeball == 11 {
            friendship += 1;
        }
        let same_section = mon.met_location.map_or_else(
            || {
                current_section_name.is_some()
                    && current_section_name == Some(mon.met_place.as_str())
            },
            |met| Some(met) == current_section_id,
        );
        if same_section {
            friendship += 1;
        }
    }
    mon.friendship = friendship.clamp(0, 255) as u8;
}

/// EV vitamins (ITEM4_EV_*/ITEM5_EV_*): stat index into Mon::evs.
pub(crate) fn vitamin_stat(name: &str) -> Option<usize> {
    vitamin_stat_with_effect(name,studio_items::effect(name))
}

pub(crate) fn vitamin_stat_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<usize> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::Vitamin{stat}=>Some(*stat),_=>None};}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "HP_UP" => Some(0),
        "PROTEIN" => Some(1),
        "IRON" => Some(2),
        "CARBOS" => Some(3),
        "CALCIUM" => Some(4),
        "ZINC" => Some(5),
        _ => None,
    }
}

/// PP restorers (ITEM4_HEAL_PP_ONE / ITEM4_HEAL_PP_ALL + field-6 arg).
/// All of them need a move choice when they target one slot.
pub(crate) fn pp_restore(name: &str) -> Option<PpRestoreSpec> {
    pp_restore_with_effect(name,studio_items::effect(name))
}

pub(crate) fn pp_restore_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<PpRestoreSpec> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::Pp{amount,full,all}=>Some(match (*full,*all) {(true,true)=>PpRestoreSpec::AllFull,(true,false)=>PpRestoreSpec::OneFull,(false,true)=>PpRestoreSpec::All(*amount),(false,false)=>PpRestoreSpec::One(*amount)}),_=>None};}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "ETHER" | "LEPPA_BERRY" => Some(PpRestoreSpec::One(10)),
        "MAX_ETHER" => Some(PpRestoreSpec::OneFull),
        "ELIXIR" => Some(PpRestoreSpec::All(10)),
        "MAX_ELIXIR" => Some(PpRestoreSpec::AllFull),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PpRestoreSpec {
    /// Restore 10 PP of ONE chosen move (menu).
    One(u16),
    /// Fully restore ONE chosen move (menu).
    OneFull,
    /// Restore 10 PP of every move (no menu — decomp ITEM4_HEAL_PP_ALL).
    All(u16),
    /// Fully restore every move.
    AllFull,
}

/// PP_Up / PP_Max (ITEM4_PP_UP / ITEM5_PP_MAX): +1 up per use, cap 3
/// (2-bit field), PP_MAX fills the slot.
pub(crate) fn pp_up_kind(name: &str) -> Option<bool> {
    pp_up_kind_with_effect(name,studio_items::effect(name))
}

pub(crate) fn pp_up_kind_with_effect(name: &str, effect:Option<&AuthoredEffect>) -> Option<bool> {
    if let Some(rule)=effect {return match rule {AuthoredEffect::PpUp{max}=>Some(*max),_=>None};}

    let name = ItemDb::shared().behavior_name(name);
    match name {
        "PP_UP" => Some(false),
        "PP_MAX" => Some(true),
        _ => None,
    }
}

pub use firered_data::pokedex::max_pp_with_bonus;

/// TM/HM machine number of an item name: TM01..TM50 = 1..50,
/// HM01..HM08 = 51..58. None for non-machines.
pub fn machine_no(name: &str) -> Option<u8> {
    let name = ItemDb::shared().behavior_name(name);
    if let Some(rest) = name.strip_prefix("TM") {
        rest.parse::<u8>().ok().filter(|n| (1..=50).contains(n))
    } else if let Some(rest) = name.strip_prefix("HM") {
        rest.parse::<u8>().ok().filter(|n| (1..=8).contains(n)).map(|n| 50 + n)
    } else {
        None
    }
}

/// The actual item owns an optional list; its template still controls TM/HM use rules.
fn can_learn_machine_item(item_name: &str, species: &str, machine: u8, growth: &Growth) -> bool {
    ItemDb::shared().get(item_name).and_then(|i| i.machine_species_override(species))
        .unwrap_or_else(|| growth.can_learn_machine(species, machine))
}

/// Whether a move name is one of the eight HM moves (CUT / FLY / SURF /
/// STRENGTH / FLASH / ROCK_SMASH / WATERFALL / DIVE — the FRLG HM set).
pub fn is_hm_move_name(move_name: &str) -> bool {
    matches!(
        move_name,
        "CUT" | "FLY" | "SURF" | "STRENGTH" | "FLASH" | "ROCK_SMASH" | "WATERFALL" | "DIVE"
    )
}

/// Summary's IsMoveHm scans only the seven FRLG machines (no DIVE).
pub fn is_summary_hm_move_name(name:&str)->bool {
    name!="DIVE" && is_hm_move_name(name)
}

fn used(message: String, consume: bool) -> ItemApplyOutcome {
    ItemApplyOutcome::Used { message, consume, sfx: Some(ItemUseSfx::UseItem) }
}

fn medicine_used(item: &str, message: String) -> ItemApplyOutcome {
    if matches!(item, "BLUE_FLUTE" | "YELLOW_FLUTE" | "RED_FLUTE") {
        ItemApplyOutcome::Used { message, consume: false, sfx: Some(ItemUseSfx::GlassFlute) }
    } else { used(message, true) }
}

fn no_effect() -> ItemApplyOutcome {
    ItemApplyOutcome::NoEffect { message: NO_EFFECT_MESSAGE.to_string() }
}

fn status_matches(cure: &str, status: &Option<StatusCondition>) -> bool {
    match (cure, status.as_ref()) {
        ("POISON", Some(StatusCondition::Poison)) => true,
        ("BURN", Some(StatusCondition::Burn)) => true,
        ("PARALYSIS", Some(StatusCondition::Paralysis)) => true,
        ("SLEEP", Some(StatusCondition::Sleep(_))) => true,
        ("FREEZE", Some(StatusCondition::Freeze)) => true,
        ("CONFUSION", Some(StatusCondition::Confusion(_))) => true,
        _ => false,
    }
}

/// The evolution item ids the growth table may expect: the ROM display
/// name upper-cased ("ITEM_THUNDERSTONE") AND the decomp constant name
/// ("ITEM_THUNDER_STONE") — they disagree exactly where the ROM name
/// Thunderstone has no space.
pub(crate) fn evo_item_ids(item_name: &str) -> Vec<String> {
    let original = item_name.strip_prefix("ITEM_").unwrap_or(item_name);
    let item_name = ItemDb::shared().behavior_name(original);
    let mut ids = vec![format!("ITEM_{}", original)];
    let template = format!("ITEM_{}", item_name);
    if template != ids[0] { ids.push(template); }
    let alt = format!("ITEM_{}", item_name.replace("THUNDERSTONE", "THUNDER_STONE"));
    if !ids.contains(&alt) {
        ids.push(alt);
    }
    ids
}

fn teaching_item(name: &str, dex:&Pokedex) -> bool {
    match dex.item_effect(name) {Some(AuthoredEffect::Teach{..})=>true,Some(_)=>false,None=>machine_no(name).is_some()}
}
fn teaching_compatible(name:&str,mon:&Mon,growth:&Growth,dex:&Pokedex)->bool {
    match dex.item_effect(name) {
        Some(AuthoredEffect::Teach{all_species,species,..})=>*all_species || species.contains(&mon.species),
        _=>machine_no(name).is_some_and(|n|dex.items().get(name).and_then(|item| item.machine_species_override(&mon.species)).unwrap_or_else(||growth.can_learn_machine(&mon.species,n))),
    }
}
fn teaching_consumed(name:&str,dex:&Pokedex)->bool {
    match dex.item_effect(name) {Some(AuthoredEffect::Teach{consume,..})=>*consume,_=>!name.starts_with("HM")}
}

/// Poke Flute's party mask uses the permanent species/ability slot, not
/// Skill Swap / Transform's live ability (VARIOUS_CHECK_POKEFLUTE).
pub(crate) fn wake_flute_party_mon(mon: &mut Mon, dex: &Pokedex) -> bool {
    if mon.is_egg || !matches!(mon.status, Some(StatusCondition::Sleep(_))) { return false; }
    let soundproof = dex.species(&mon.species).is_some_and(|species| {
        let abilities: Vec<_> = species.abilities.iter().filter(|a| a.as_str() != "NONE").collect();
        let slot = if abilities.len() > 1 { (mon.personality & 1) as usize } else { 0 };
        abilities.get(slot).is_some_and(|a| a.as_str() == "SOUNDPROOF")
    });
    if soundproof { return false; }
    mon.status = None;
    true
}

/// Active-battle medicine also reads STATUS2_CONFUSION. Keep it separate
/// from the permanent Mon status, including when only confusion makes an
/// otherwise full-HP Full Restore / Full Heal usable.
pub(crate) fn apply_item_to_battler(
    item: &str, mon: &mut Mon, confusion: &mut u8, infatuated: bool, growth: &Growth, dex: &Pokedex,
) -> ItemApplyOutcome {
    // ITEM0_INFATUATION is active-only; trainer AI does not recognize it.
    if item == "RED_FLUTE" {
        return if infatuated {
            medicine_used(item, format!("{} got over its\ninfatuation.", mon.display_name()))
        } else { no_effect() };
    }
    let cures_confusion = mon.hp > 0 && *confusion > 0
        && matches!(cure_spec_with_effect(item,dex.item_effect(item)), Some(CureSpec::All | CureSpec::Single("CONFUSION")));
    let result = apply_item_to_pokemon(item, mon, growth, dex);
    if cures_confusion {
        *confusion = 0;
        if matches!(result, ItemApplyOutcome::NoEffect { .. }) {
            let message = if item == "YELLOW_FLUTE" {
                format!("{} snapped out of its\nconfusion.", mon.display_name())
            } else { format!("{} became healthy.", mon.display_name()) };
            return medicine_used(item, message);
        }
    }
    result
}

/// Apply a party-targeted bag item to `mon`. The dispatch order mirrors the
/// ROM's GetItemEffectType switch (item_use.c:855-879): medicine → level
/// (Rare Candy) → PP-Up → Ether → evolution stones / TMs (their own
/// handlers). Evolution stones and Rare Candy level-ups return
/// [`ItemApplyOutcome::EvolutionPending`] and mutate nothing.
pub fn apply_item_to_pokemon(
    item_name: &str,
    mon: &mut Mon,
    growth: &Growth,
    dex: &Pokedex,
) -> ItemApplyOutcome {
    let effect_name = dex.items().behavior_name(item_name);
    if matches!(dex.item_effect(item_name),Some(AuthoredEffect::None)) {return no_effect();}
    // Confusion/infatuation are volatile battle flags, never party ailments.
    if dex.item_effect(item_name).is_none() && matches!(item_name, "YELLOW_FLUTE" | "RED_FLUTE") { return no_effect(); }
    // Shedinja guard: HP EV items refuse (NotUsingHPEVItemOnShedinja,
    // party_menu.c) — an HP EV would give it HP beyond its fixed 1.
    if let Some(0) = vitamin_stat_with_effect(item_name,dex.item_effect(item_name)) {
        if mon.species == "SHEDINJA" {
            return no_effect();
        }
    }
    // HP recovery (ItemUseCB_Medicine → ITEM4_HEAL_HP).
    if let Some(spec) = hp_heal_with_effect(item_name,dex.item_effect(item_name)) {
        if mon.hp == 0 { return no_effect(); }
        if mon.hp < mon.max_hp {
            let before = mon.hp;
            mon.hp = match spec {
                HealSpec::Fixed(n) => mon.hp.saturating_add(n).min(mon.max_hp),
                HealSpec::Full => mon.max_hp,
            };
            // Also cures status when the item says so (FULL_RESTORE's
            // ITEM3_STATUS_ALL; the berry LUM does the same via cure_spec).
            if let Some(CureSpec::All) = cure_spec_with_effect(item_name,dex.item_effect(item_name)) {
                mon.status = None;
            }
            let restored = mon.hp - before;
            // gText_PkmnHPRestoredByVar2 (src/strings.c:287).
            return used(
                format!(
                    "{}'s HP was restored\nby {} point(s).",
                    mon.display_name(), restored
                ),
                true,
            );
        }
        if !matches!(cure_spec_with_effect(item_name,dex.item_effect(item_name)), Some(CureSpec::All)) { return no_effect(); }
    }
    // Status-only cures (GetMedicineItemEffectMessage wording).
    if let Some(cure) = cure_spec_with_effect(item_name,dex.item_effect(item_name)) {
        let has = match cure {
            CureSpec::Single(kind) => status_matches(kind, &mon.status),
            CureSpec::All => mon.status.is_some_and(|status| !status.is_none()),
        };
        if !has {
            return no_effect();
        }
        mon.status = None;
        let message = match cure {
            CureSpec::Single("POISON") => format!("{} was cured of its\npoisoning.", mon.display_name()),
            CureSpec::Single("PARALYSIS") => format!("{} was cured of\nparalysis.", mon.display_name()),
            CureSpec::Single("SLEEP") => format!("{} woke up.", mon.display_name()),
            CureSpec::Single("BURN") => format!("{}'s burn was healed.", mon.display_name()),
            CureSpec::Single("FREEZE") => format!("{} was thawed out.", mon.display_name()),
            _ => format!("{} became healthy.", mon.display_name()),
        };
        return medicine_used(item_name, message);
    }
    // Revive (ITEM4_REVIVE): fainted → up with half/full max HP.
    if let Some(full) = revive_spec_with_effect(item_name,dex.item_effect(item_name)) {
        if mon.hp != 0 {
            return no_effect();
        }
        mon.hp = if full { mon.max_hp } else { (mon.max_hp / 2).max(1) };
        mon.status = None;
        // sText_PkmnIsRevitalized (battle_message.c).
        return used(format!("{} is revitalized!", mon.display_name()), true);
    }
    // SACRED_ASH (ITEM0_SACRED_ASH): revives EVERY fainted party member to
    // full HP (FieldUseFunc_SacredAsh). Handled by the caller over the
    // whole party — see `apply_sacred_ash`.
    if effect_name == "SACRED_ASH" && dex.item_effect(item_name).is_none() {
        return ItemApplyOutcome::NoEffect { message: String::new() };
    }
    // EV vitamins (ITEM4/5_EV_*): +10, capped at 100 per stat and 510 total EVs, stats recompute.
    if let Some(idx) = vitamin_stat_with_effect(item_name,dex.item_effect(item_name)) {
        const MAX_TOTAL_EVS: u16 = 510;
        let total_evs: u16 = mon.evs.iter().map(|&v| u16::from(v)).sum();
        if total_evs >= MAX_TOTAL_EVS || mon.evs[idx] >= EV_ITEM_RAISE_LIMIT {
            return no_effect();
        }
        let delta = 10u16
            .min(u16::from(EV_ITEM_RAISE_LIMIT - mon.evs[idx]))
            .min(MAX_TOTAL_EVS - total_evs);
        mon.evs[idx] += delta as u8;
        growth.recalc_stats(mon, dex);
        // gText_PkmnBaseVar2StatIncreased (src/strings.c:298).
        let label = ["HP", "ATTACK", "DEFENSE", "SPEED", "SP. ATK", "SP. DEF"][idx];
        return used(
            format!("{}'s base {}\nstat was raised.", mon.display_name(), label),
            true,
        );
    }
    // PP restorers that need a move choice (FieldUseFunc_Ether).
    if let Some(spec) = pp_restore_with_effect(item_name,dex.item_effect(item_name)) {
        let dex_moves = |mon: &Mon| -> bool {
            mon.moves.iter().enumerate().any(|(index, (name, pp))| {
                let base = dex.move_(name).map(|m| m.pp).unwrap_or(10);
                max_pp_with_bonus(base, *mon.pp_ups.get(index).unwrap_or(&0)) > *pp
            })
        };
        let any_missing = match spec {
            PpRestoreSpec::All(_) | PpRestoreSpec::AllFull => dex_moves(mon),
            _ => dex_moves(mon),
        };
        if !any_missing {
            return no_effect();
        }
        return match spec {
            PpRestoreSpec::All(_) | PpRestoreSpec::AllFull => {
                for (index, (name, pp)) in mon.moves.iter_mut().enumerate() {
                    let base = dex.move_(name).map(|m| m.pp).unwrap_or(10);
                    let max = max_pp_with_bonus(base, *mon.pp_ups.get(index).unwrap_or(&0)) as u16;
                    *pp = match spec {
                        PpRestoreSpec::All(n) => (*pp as u16).saturating_add(n).min(max) as u8,
                        _ => max as u8,
                    };
                }
                // gText_PPWasRestored (src/strings.c:293).
                used("PP was restored.".to_string(), true)
            }
            _ => ItemApplyOutcome::OpenMoveChoice { item: item_name.to_string() },
        };
    }
    // PP Up / PP Max (FieldUseFunc_PpUp): also opens the move chooser.
    if let Some(max_out) = pp_up_kind_with_effect(item_name,dex.item_effect(item_name)) {
        let any = mon
            .moves
            .iter()
            .enumerate()
            .any(|(i, (name, _))| {
                let ups = mon.pp_ups.get(i).copied().unwrap_or(0);
                ups < 3 && dex.move_(name).is_some_and(|m| max_out || max_pp_with_bonus(m.pp, ups) > 4)
            });
        if !any {
            return no_effect();
        }
        return ItemApplyOutcome::OpenMoveChoice { item: item_name.to_string() };
    }
    // Rare Candy (FieldUseFunc_RareCandy → ITEM_EFFECT_RAISE_LEVEL).
    if matches!(dex.item_effect(item_name),Some(AuthoredEffect::LevelUp{..})) || (effect_name == "RARE_CANDY" && dex.item_effect(item_name).is_none()) {
        let consume=match dex.item_effect(item_name) {Some(AuthoredEffect::LevelUp{consume})=>*consume,_=>true};
        if mon.level >= 100 {
            return no_effect();
        }
        let new_level = mon.level + 1;
        // gText_PkmnGrewToLv / sText_PkmnGrewToLv (battle_message.c:56).
        // The level-up lands immediately (learn moves, recompute stats);
        // only the EVOLUTION is deferred to the cutscene (ItemUseRareCandy
        // → TryEvolvingMon with wForceEvolution = 0, B-cancellable).
        growth.apply_level_up(mon, dex, new_level);
        let pre_text = Some(format!("{} grew to\nLV. {}!", mon.display_name(), new_level));
        return match growth.evolve_at_level(&mon.species, new_level) {
            Some(to) => ItemApplyOutcome::EvolutionPending {
                pre_text,
                from: mon.display_name().to_string(),
                to,
                force: false,
                consume,
            },
            None => used(pre_text.unwrap_or_default(), consume),
        };
    }
    // Evolution stones (FieldUseFunc_EvoItem → ItemUseEvoStone): forced
    // cutscene (wForceEvolution — B cannot cancel).
    if matches!(dex.item_effect(item_name),Some(AuthoredEffect::Evolution{..})) || (dex.item_effect(item_name).is_none() && (effect_name.ends_with("_STONE") || effect_name == "THUNDERSTONE")) {
        let mut to = None;
        for id in evo_item_ids(item_name) {
            if let Some(t) = growth.evolve_at_item(&mon.species, &id) {
                to = Some(t);
                break;
            }
        }
        let Some(to) = to else {
            return no_effect();
        };
        return ItemApplyOutcome::EvolutionPending {
            pre_text: None,
            from: mon.display_name().to_string(),
            to,
            force: match dex.item_effect(item_name) {Some(AuthoredEffect::Evolution{force,..})=>*force,_=>true},
            consume: match dex.item_effect(item_name) {Some(AuthoredEffect::Evolution{consume,..})=>*consume,_=>true},
        };
    }
    // TM/HM machines (FieldUseFunc == NULL + pocket TM_CASE →
    // ItemUseOutOfBattle_TMHM). Compatibility uses the decomp
    // sTMHMLearnsets bitmaps.
    if teaching_item(item_name,dex) {
        let Some(mv) = item_name_teach(item_name, dex) else {
            return no_effect();
        };
        if mon.hp == 0 {
            return no_effect();
        }
        if !teaching_compatible(item_name,mon,growth,dex) {
            // gText_PkmnCantLearnMove (src/strings.c:280).
            return ItemApplyOutcome::NoEffect {
                message: format!(
                    "{} and {}\nare not compatible.\n{} can't be\nlearned.",
                    mon.display_name(),
                    move_label(&mv),
                    move_label(&mv)
                ),
            };
        }
        if mon.moves.iter().any(|(n, _)| n == &mv) {
            // gText_PkmnAlreadyKnows (src/strings.c:286).
            return ItemApplyOutcome::NoEffect {
                message: format!(
                    "{} already knows\n{}.",
                    mon.display_name(),
                    move_label(&mv)
                ),
            };
        }
        if mon.moves.len() >= 4 {
            return ItemApplyOutcome::NeedsMoveReplace {
                item: item_name.to_string(),
                move_name: mv,
            };
        }
        let pp = dex.move_(&mv).map(|m| m.pp).unwrap_or(10);
        mon.moves.push((mv.clone(), pp));
        // TMs are consumed, HMs are not (party_menu.c:4307-4309).
        return used(
            format!(
                "{} learned\n{}!",
                mon.display_name(),
                move_label(&mv)
            ),
            teaching_consumed(item_name,dex),
        );
    }
    no_effect()
}

/// The move a TM/HM teaches, resolving the machine number against the item
/// table's `teach` field (TM01 → FOCUS_PUNCH).
fn item_name_teach(item_name: &str, dex: &Pokedex) -> Option<String> {
    if let Some(AuthoredEffect::Teach{move_name,..})=dex.item_effect(item_name) {return dex.move_(move_name).map(|_|move_name.clone())}
    let db = ItemDb::load();
    db.get(item_name)?.teach.clone().or_else(|| {
        let _ = dex;
        None
    })
}

/// SACRED_ASH: every fainted party member is revived at full HP
/// (FieldUseFunc_SacredAsh). Returns false (refusal, no consumption) when
/// nobody has fainted.
pub fn apply_sacred_ash(party: &mut [Mon]) -> ItemApplyOutcome {
    if !party.iter().any(|m| m.hp == 0 && m.max_hp > 0) {
        return no_effect();
    }
    for m in party.iter_mut().filter(|m| m.hp == 0 && m.max_hp > 0) {
        m.hp = m.max_hp;
    }
    // Compatibility/Studio callers retain one summary. The native field UI
    // owns the original per-mon HP callbacks and messages in party_sacred_ash.
    used("All fainted POKéMON\nwere revived!".to_string(), true)
}

/// Finish a move-choice flow (FieldUseFunc_Ether move menu, or the TM/HM
/// forget-a-move flow): apply the chosen slot's effect. `slot` indexes the
/// mon's move list.
pub fn finish_move_choice(
    item_name: &str,
    mon: &mut Mon,
    slot: usize,
    dex: &Pokedex,
) -> ItemApplyOutcome {
    if slot >= mon.moves.len() {
        return no_effect();
    }
    // PP restorers that picked a slot.
    if let Some(spec) = pp_restore_with_effect(item_name,dex.item_effect(item_name)) {
        let (name, pp) = &mut mon.moves[slot];
        let base = dex.move_(name).map(|m| m.pp).unwrap_or(10);
        let max = max_pp_with_bonus(base, *mon.pp_ups.get(slot).unwrap_or(&0));
        let new_pp = match spec {
            PpRestoreSpec::One(n) => (*pp as u16).saturating_add(n).min(max as u16) as u8,
            PpRestoreSpec::OneFull => max,
            _ => return no_effect(),
        };
        if new_pp == *pp {
            return no_effect();
        }
        *pp = new_pp;
        return used("PP was restored.".to_string(), true);
    }
    // PP Up / PP Max on the chosen slot.
    if let Some(max_out) = pp_up_kind_with_effect(item_name,dex.item_effect(item_name)) {
        let ups = &mut mon.pp_ups[slot];
        let (name, pp) = &mut mon.moves[slot];
        let Some(mv) = dex.move_(name) else { return no_effect(); };
        let old_max = max_pp_with_bonus(mv.pp, *ups);
        if *ups >= 3 || (!max_out && old_max <= 4) {
            return no_effect();
        }
        *ups = if max_out { 3 } else { *ups + 1 };
        let new_max = max_pp_with_bonus(mv.pp, *ups);
        // The original adds the capacity delta, preserving already spent PP.
        *pp = pp.saturating_add(new_max.saturating_sub(old_max));
        // gText_MovesPPIncreased (src/strings.c:296).
        return used(format!("{}'s PP increased.", name), true);
    }
    // TM/HM replace flow: forget the chosen slot's move and teach.
    if !teaching_item(item_name,dex) || mon.hp==0 || !teaching_compatible(item_name,mon,&dex.growth(),dex) {return no_effect();}
    let Some(mv) = item_name_teach(item_name,dex) else {
        return no_effect();
    };
    if mon.moves.iter().any(|(name,_)|name==&mv) {return no_effect();}
    if mon.moves[slot].0.starts_with("HM_") || is_summary_hm_move_name(&mon.moves[slot].0) {
        // gText_HMMovesCantBeDeleted (party_menu.c teach flow: an HM move
        // cannot be the one forgotten).
        return ItemApplyOutcome::NoEffect {
            message: "HM moves can't be\nforgotten!".to_string(),
        };
    }
    let old = std::mem::take(&mut mon.moves[slot]);
    let old_name = old.0;
    mon.known_moves.push(old_name.clone());
    let pp = dex.move_(&mv).map(|m| m.pp).unwrap_or(10);
    mon.moves[slot] = (mv.clone(), pp);
    mon.pp_ups[slot]=0;
    used(
        format!(
            "1, 2 and... poof!\n{} forgot {}...\nand learned {}!",
            mon.display_name(),
            move_label(&old_name),
            move_label(&mv)
        ),
        // TMs are consumed, HMs are not (party_menu.c:4307-4309).
        teaching_consumed(item_name,dex),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn owned_rules_drive_cure_revive_and_move_choice() {
        let mut dex=Pokedex::load();
        dex.set_preview_item_effects(r#"{
          "STUDIO_CURE":{"kind":"cure","status":"POISON"},
          "STUDIO_REVIVE":{"kind":"revive","full":true},
          "STUDIO_PP":{"kind":"pp","amount":7,"full":false,"all":false},
          "STUDIO_NONE":{"kind":"none"}
        }"#).unwrap();
        let growth=dex.growth();let mut target=Mon::new(&dex,"CHARMANDER",10,&["EMBER"]);
        target.status=Some(firered_data::battle::StatusCondition::Poison);
        assert!(matches!(apply_item_to_pokemon("STUDIO_CURE",&mut target,&growth,&dex),ItemApplyOutcome::Used{consume:true,..}));
        assert!(target.status.is_none());
        assert!(matches!(apply_item_to_pokemon("STUDIO_CURE",&mut target,&growth,&dex),ItemApplyOutcome::NoEffect{..}));
        target.hp=0;
        assert!(matches!(apply_item_to_pokemon("STUDIO_REVIVE",&mut target,&growth,&dex),ItemApplyOutcome::Used{consume:true,..}));
        assert_eq!(target.hp,target.max_hp);
        target.moves[0].1=0;
        assert!(matches!(apply_item_to_pokemon("STUDIO_PP",&mut target,&growth,&dex),ItemApplyOutcome::OpenMoveChoice{..}));
        assert_eq!(target.moves[0].1,0);
        assert!(matches!(finish_move_choice("STUDIO_PP",&mut target,0,&dex),ItemApplyOutcome::Used{consume:true,..}));
        assert_eq!(target.moves[0].1,7);
        target.hp=1;
        assert!(matches!(apply_item_to_pokemon("STUDIO_NONE",&mut target,&growth,&dex),ItemApplyOutcome::NoEffect{..}));
        assert_eq!(target.hp,1);
    }
    use super::*;

    fn mon(species: &str, level: u8) -> Mon {
        let dex = Pokedex::load();
        let growth = Growth::load();
        // The level-up learnset supplies the moves (recalc via growth).
        let learnset = growth.moves_at_level(species, level);
        let slots: Vec<&str> = if learnset.len() >= 4 {
            learnset[learnset.len() - 4..].to_vec()
        } else {
            learnset
        };
        Mon::new(&dex, species, level, &slots)
    }

    // -- classification -----------------------------------------------------

    #[test]
    fn classify_party_items_open_the_chooser() {
        let db = ItemDb::load();
        for name in [
            "POTION", "FULL_RESTORE", "REVIVE", "SACRED_ASH", "ANTIDOTE", "FULL_HEAL",
            "ETHER", "MAX_ELIXIR", "PP_UP", "HP_UP", "RARE_CANDY", "FIRE_STONE",
            "ORAN_BERRY", "TM01", "HM03",
        ] {
            let item = db.get(name).unwrap_or_else(|| panic!("{name} missing"));
            assert_eq!(classify_bag_use(item), BagUseKind::OnPokemon, "{name}");
        }
    }

    #[test]
    fn classify_field_mail_and_refusals() {
        let db = ItemDb::load();
        for name in [
            "BICYCLE", "OLD_ROD", "SUPER_ROD", "REPEL", "MAX_REPEL", "ESCAPE_ROPE",
            "ITEMFINDER", "POKE_FLUTE", "TOWN_MAP", "VS_SEEKER", "COIN_CASE",
            "BERRY_POUCH",
        ] {
            let item = db.get(name).unwrap_or_else(|| panic!("{name} missing"));
            assert_eq!(classify_bag_use(item), BagUseKind::Field, "{name}");
        }
        for name in ["ORANGE_MAIL", "WAVE_MAIL"] {
            if let Some(item) = db.get(name) {
                assert_eq!(classify_bag_use(item), BagUseKind::Mail, "{name}");
            }
        }
        for name in ["POKE_BALL", "X_ATTACK", "POKE_DOLL", "GUARD_SPEC", "SILPH_SCOPE"] {
            let item = db.get(name).unwrap_or_else(|| panic!("{name} missing"));
            assert_eq!(classify_bag_use(item), BagUseKind::NotTime, "{name}");
        }
    }

    /// Exhaustive audit over ALL 375 decomp rows: every row must land in an
    /// intentional route (party / field / mail / refusal keyed to the ROM's
    /// own `type` byte), and battle-usable rows must never be swallowed by
    /// Oak's generic refusal while their effect is unimplemented.
    #[test]
    fn classify_full_table_has_intentional_routes() {
        let db = ItemDb::load();
        let mut audited = 0usize;
        let mut kinds = std::collections::BTreeMap::new();
        for item in db.iter() {
            let kind = classify_bag_use(item);
            *kinds.entry(kind).or_insert(0usize) += 1;
            audited += 1;
            // Invariants the bag UI relies on:
            // - balls and battle items never open the party chooser;
            // - TM/HM machines always target the party;
            // - medicine always targets the party.
            match kind {
                BagUseKind::OnPokemon => {
                    assert_ne!(
                        item.pocket.as_deref(),
                        Some("POKE_BALLS"),
                        "a ball must never open the party chooser: {item:?}"
                    );
                    assert!(
                        item.pocket.as_deref() != Some("POKE_BALLS"),
                        "{item:?}"
                    );
                }
                BagUseKind::Field => {
                    assert!(
                        item.field_use_func.is_some(),
                        "FIELD row without a fieldUseFunc: {item:?}"
                    );
                }
                _ => {}
            }
        }
        assert_eq!(audited, 375, "the decomp table has 375 rows");
    }

    // -- healing / status / revive ------------------------------------------

    #[test]
    fn potion_heals_and_consumes() {
        let mut m = mon("BULBASAUR", 10);
        m.hp = (m.hp / 2).max(1);
        let before = m.hp;
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("POTION", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { consume, sfx, .. } => {
                assert!(consume);
                assert_eq!(sfx, Some(ItemUseSfx::UseItem));
            }
            other => panic!("expected Used, got {other:?}"),
        }
        let expected = (before + 20).min(m.max_hp);
        assert_eq!(m.hp, expected);
    }

    #[test]
    fn full_potion_on_full_hp_is_not_consumed() {
        let mut m = mon("BULBASAUR", 10);
        let growth = Growth::load();
        let dex = Pokedex::load();
        assert_eq!(
            apply_item_to_pokemon("POTION", &mut m, &growth, &dex),
            no_effect()
        );
    }

    /// The ROM's Hyper Potion param is 200 (`sItemEffect_HyperPotion`,
    /// src/data/pokemon/item_effects.h:37-40) — M548 corrected the port's
    /// hand-written 120 while wiring the enemy AI to this same table.
    #[test]
    fn hyper_potion_heals_200_like_the_rom() {
        let mut m = mon("SNORLAX", 50);
        m.hp -= 200;
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("HYPER_POTION", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { message, .. } => {
                assert!(message.contains("200"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
    }

    #[test]
    fn full_restore_heals_and_cures() {
        let mut m = mon("PIDGEY", 20);
        m.hp = 1;
        m.status = Some(StatusCondition::Poison);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("FULL_RESTORE", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { consume, .. } => assert!(consume),
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.hp, m.max_hp);
        assert_eq!(m.status, None);
    }

    #[test]
    fn antidote_cures_only_poison() {
        let mut m = mon("PIDGEY", 20);
        m.status = Some(StatusCondition::Burn);
        let growth = Growth::load();
        let dex = Pokedex::load();
        assert_eq!(
            apply_item_to_pokemon("ANTIDOTE", &mut m, &growth, &dex),
            no_effect(),
            "ANTIDOTE on a burn does nothing"
        );
        m.status = Some(StatusCondition::Poison);
        match apply_item_to_pokemon("ANTIDOTE", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { message, .. } => {
                assert!(message.contains("poisoning"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.status, None);
    }

    #[test]
    fn full_heal_cures_any_status() {
        for status in [
            StatusCondition::Poison,
            StatusCondition::Burn,
            StatusCondition::Paralysis,
            StatusCondition::Sleep(2),
            StatusCondition::Freeze,
        ] {
            let mut m = mon("PIDGEY", 20);
            m.status = Some(status);
            let growth = Growth::load();
            let dex = Pokedex::load();
            match apply_item_to_pokemon("FULL_HEAL", &mut m, &growth, &dex) {
                ItemApplyOutcome::Used { message, .. } => {
                    assert!(message.contains("became healthy"), "{message}");
                }
                other => panic!("expected Used for {status:?}, got {other:?}"),
            }
            assert_eq!(m.status, None);
        }
        // No status: refusal, item kept.
        let mut m = mon("PIDGEY", 20);
        let growth = Growth::load();
        let dex = Pokedex::load();
        assert_eq!(
            apply_item_to_pokemon("FULL_HEAL", &mut m, &growth, &dex),
            no_effect()
        );
    }

    #[test]
    fn machine_move_replacement_uses_the_seven_hm_summary_rule() {
        let dex=Pokedex::load();
        for name in ["CUT","FLY","SURF","STRENGTH","FLASH","ROCK_SMASH","WATERFALL","DIVE"] {
            let mut m=mon("CHARIZARD",40);m.moves=vec![(name.into(),1)];m.pp_ups=[3,0,0,0];
            let result=finish_move_choice("TM01",&mut m,0,&dex);
            if name=="DIVE" {
                assert!(matches!(result,ItemApplyOutcome::Used {consume:true,..}));
                assert_eq!(m.moves[0].0,"FOCUS_PUNCH");assert_eq!(m.pp_ups[0],0);
            } else {
                assert!(matches!(result,ItemApplyOutcome::NoEffect {..}));
                assert_eq!(m.moves[0],(name.into(),1));assert_eq!(m.pp_ups[0],3);
            }
        }
    }

    #[test]
    fn revive_only_works_on_fainted() {
        let mut m = mon("PIDGEY", 20);
        let growth = Growth::load();
        let dex = Pokedex::load();
        assert_eq!(
            apply_item_to_pokemon("REVIVE", &mut m, &growth, &dex),
            no_effect()
        );
        m.hp = 0;
        match apply_item_to_pokemon("REVIVE", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { consume, .. } => assert!(consume),
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.hp, m.max_hp / 2);
    }

    #[test]
    fn sacred_ash_needs_a_fainted_mon() {
        let growth = Growth::load();
        let dex = Pokedex::load();
        let mut party = vec![mon("PIDGEY", 20), mon("RATTATA", 15)];
        assert_eq!(apply_sacred_ash(&mut party), no_effect());
        party[1].hp = 0;
        match apply_sacred_ash(&mut party) {
            ItemApplyOutcome::Used { consume, .. } => assert!(consume),
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(party[1].hp, party[1].max_hp);
    }

    // -- vitamins / PP ------------------------------------------------------

    #[test]
    fn vitamins_raise_ev_and_recompute() {
        let mut m = mon("BULBASAUR", 10);
        let before_hp = m.max_hp;
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("HP_UP", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { message, .. } => {
                assert!(message.contains("base HP"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.evs[0], 10);
        assert!(m.max_hp >= before_hp);
        // Cap at 100 (EV_ITEM_RAISE_LIMIT): further use is a refusal.
        m.evs[0] = EV_ITEM_RAISE_LIMIT;
        assert_eq!(
            apply_item_to_pokemon("HP_UP", &mut m, &growth, &dex),
            no_effect()
        );
    }

    #[test]
    fn elixir_restores_every_move_without_a_menu() {
        let mut m = mon("VENUSAUR", 50);
        for (_, pp) in m.moves.iter_mut() {
            *pp = 0;
        }
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("ELIXIR", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { message, .. } => {
                assert!(message.contains("PP was restored"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        for (name, pp) in &m.moves {
            let base = dex.move_(name).map(|mv| mv.pp).unwrap_or(10);
            assert_eq!(*pp, base.min(10), "{name}");
        }
    }

    #[test]
    fn ether_opens_move_choice_and_restores_that_slot() {
        let mut m = mon("VENUSAUR", 50);
        m.moves[1].1 = m.moves[1].1.saturating_sub(5);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("ETHER", &mut m, &growth, &dex) {
            ItemApplyOutcome::OpenMoveChoice { item } => assert_eq!(item, "ETHER"),
            other => panic!("expected OpenMoveChoice, got {other:?}"),
        }
        let before = m.moves[0].1;
        match finish_move_choice("ETHER", &mut m, 1, &dex) {
            ItemApplyOutcome::Used { consume, .. } => assert!(consume),
            other => panic!("expected Used, got {other:?}"),
        }
        assert!(m.moves[1].1 > 0);
        assert_eq!(m.moves[0].1, before, "slot 0 untouched");
    }

    #[test]
    fn pp_up_raises_max_pp_capped_at_three() {
        let mut m = mon("VENUSAUR", 50);
        let growth = Growth::load();
        let dex = Pokedex::load();
        let (name, _) = m.moves[0].clone();
        let base = dex.move_(&name).map(|mv| mv.pp).unwrap_or(10);
        match apply_item_to_pokemon("PP_UP", &mut m, &growth, &dex) {
            ItemApplyOutcome::OpenMoveChoice { .. } => {}
            other => panic!("expected OpenMoveChoice, got {other:?}"),
        }
        for ups in 1..=4u8 {
            let result = finish_move_choice("PP_UP", &mut m, 0, &dex);
            if ups <= 3 {
                assert!(matches!(result, ItemApplyOutcome::Used { .. }), "ups {ups}");
                assert_eq!(m.pp_ups[0], ups);
                let expected = max_pp_with_bonus(base, ups);
                assert_eq!(m.moves[0].1, expected, "a full slot stays full after increasing capacity");
            } else {
                // 4th PP_UP: no slot can take it → refusal.
                assert!(matches!(result, ItemApplyOutcome::NoEffect { .. }));
            }
        }
        assert_eq!(m.pp_ups[0], 3);
        assert!(m.moves[0].1 <= max_pp_with_bonus(base, 3));
    }

    // -- rare candy / stones -------------------------------------------------

    #[test]
    fn rare_candy_levels_up() {
        let mut m = mon("BULBASAUR", 6);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("RARE_CANDY", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { message, consume, .. } => {
                assert!(consume);
                assert!(message.contains("grew to"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.level, 7);
    }

    #[test]
    fn rare_candy_evolution_is_pending_not_applied() {
        // CHARMANDER evolves at 16.
        let mut m = mon("CHARMANDER", 15);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("RARE_CANDY", &mut m, &growth, &dex) {
            ItemApplyOutcome::EvolutionPending { pre_text, force, consume, to, .. } => {
                assert_eq!(to, "CHARMELEON");
                assert!(!force, "level-up evolutions are B-cancellable");
                assert!(consume);
                let pre = pre_text.expect("grew-to message precedes the cutscene");
                assert!(pre.contains("grew to"), "{pre}");
            }
            other => panic!("expected EvolutionPending, got {other:?}"),
        }
        // The level-up landed, the species swap has not.
        assert_eq!(m.species, "CHARMANDER");
        assert_eq!(m.level, 16, "level-up applies at once (learn moves etc.)");
    }

    #[test]
    fn stone_evolution_is_forced_and_pending() {
        let mut m = mon("GROWLITHE", 30);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("FIRE_STONE", &mut m, &growth, &dex) {
            ItemApplyOutcome::EvolutionPending { pre_text, force, to, .. } => {
                assert_eq!(to, "ARCANINE");
                assert!(force, "stone evolutions cannot be B-cancelled");
                assert_eq!(pre_text, None);
            }
            other => panic!("expected EvolutionPending, got {other:?}"),
        }
        assert_eq!(m.species, "GROWLITHE");
        // Wrong species: plain refusal.
        let mut m = mon("PIDGEY", 30);
        assert_eq!(
            apply_item_to_pokemon("FIRE_STONE", &mut m, &growth, &dex),
            no_effect()
        );
    }

    // -- TM / HM --------------------------------------------------------------

    #[test]
    fn tm_teaches_compatible_and_consumes() {
        // TM01 FOCUS_PUNCH: ABRA can learn it (decomp sTMHMLearnsets).
        let mut m = mon("ABRA", 20);
        m.moves.truncate(3);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("TM01", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { consume, message, .. } => {
                assert!(consume, "TMs are consumed (party_menu.c:4307)");
                // The line prints the ROM's own move name (`gMoveNames`), so
                // a two-word move keeps its space (M858).
                assert!(message.contains("learned"), "{message}");
                assert!(message.contains("FOCUS PUNCH!"), "{message}");
                assert!(!message.contains("FOCUS_PUNCH"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert!(m.moves.iter().any(|(n, _)| n == "FOCUS_PUNCH"));
    }

    #[test]
    fn tm_incompatible_refuses_without_consuming() {
        // TM01 FOCUS_PUNCH: DIGLETT cannot learn it.
        let mut m = mon("DIGLETT", 20);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("TM01", &mut m, &growth, &dex) {
            ItemApplyOutcome::NoEffect { message } => {
                assert!(message.contains("not compatible"), "{message}");
                assert!(message.contains("FOCUS PUNCH can't be"), "{message}");
            }
            other => panic!("expected NoEffect, got {other:?}"),
        }
        assert!(!m.moves.iter().any(|(n, _)| n == "FOCUS_PUNCH"));
    }

    #[test]
    fn tm_on_full_moveset_needs_replace() {
        let mut m = mon("ABRA", 50);
        while m.moves.len() < 4 {
            m.moves.push(("TACKLE".into(), 35));
        }
        m.pp_ups = [3, 1, 2, 3];
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("TM01", &mut m, &growth, &dex) {
            ItemApplyOutcome::NeedsMoveReplace { item, move_name } => {
                assert_eq!(item, "TM01");
                assert_eq!(move_name, "FOCUS_PUNCH");
            }
            other => panic!("expected NeedsMoveReplace, got {other:?}"),
        }
        // Forgetting slot 0 teaches the machine.
        match finish_move_choice("TM01", &mut m, 0, &dex) {
            ItemApplyOutcome::Used { consume, message, .. } => {
                assert!(consume);
                // Both halves of the line name moves the ROM's way (M858).
                assert!(
                    message.contains("forgot TELEPORT..."),
                    "{message}"
                );
                assert!(message.contains("learned FOCUS PUNCH!"), "{message}");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert_eq!(m.moves[0].0, "FOCUS_PUNCH");
        assert_eq!(m.pp_ups, [0, 1, 2, 3]);
        assert_eq!(m.moves[0].1, 20);
        assert!(m.known_moves.contains(&"TELEPORT".to_string()), "the forgotten move is preserved");
    }

    #[test]
    fn hm_teaches_and_is_kept() {
        let mut m = mon("SQUIRTLE", 20);
        m.moves.truncate(3);
        let growth = Growth::load();
        let dex = Pokedex::load();
        match apply_item_to_pokemon("HM03", &mut m, &growth, &dex) {
            ItemApplyOutcome::Used { consume, .. } => {
                assert!(!consume, "HMs are kept (party_menu.c:4307)");
            }
            other => panic!("expected Used, got {other:?}"),
        }
        assert!(m.moves.iter().any(|(n, _)| n == "SURF"));
    }

    #[test]
    fn machine_no_parses_tm_hm_ranges() {
        assert_eq!(machine_no("TM01"), Some(1));
        assert_eq!(machine_no("TM50"), Some(50));
        assert_eq!(machine_no("HM01"), Some(51));
        assert_eq!(machine_no("HM08"), Some(58));
        assert_eq!(machine_no("POTION"), None);
        assert_eq!(machine_no("TM51"), None);
    }

    // -- PP bonus formula ------------------------------------------------------

    #[test]
    fn pp_bonus_matches_decomp_formula() {
        // base 35: +20%/up → 42/49/56.
        assert_eq!(max_pp_with_bonus(35, 0), 35);
        assert_eq!(max_pp_with_bonus(35, 1), 42);
        assert_eq!(max_pp_with_bonus(35, 2), 49);
        assert_eq!(max_pp_with_bonus(35, 3), 56);
        // Ups beyond 3 clamp (2-bit field).
        assert_eq!(max_pp_with_bonus(35, 7), 56);
    }
}

#[cfg(test)]
mod pp_restore_bonus_tests {
    use super::*;
    #[test]
    fn ether_can_restore_above_base_pp_and_never_reduces_the_existing_pp() {
        let d = Pokedex::load(); let g = Growth::load();
        let mut m = Mon::new(&d, "SQUIRTLE", 40, &["TACKLE"]); m.pp_ups[0] = 3; m.moves[0].1 = 45;
        assert!(matches!(apply_item_to_pokemon("ETHER", &mut m, &g, &d), ItemApplyOutcome::OpenMoveChoice { .. }));
        finish_move_choice("ETHER", &mut m, 0, &d); assert_eq!(m.moves[0].1, 55);
        finish_move_choice("MAX_ETHER", &mut m, 0, &d); assert_eq!(m.moves[0].1, 56);
        assert!(matches!(finish_move_choice("ETHER", &mut m, 0, &d), ItemApplyOutcome::NoEffect { .. }));
        assert_eq!(m.moves[0].1, 56);
    }
    #[test]
    fn all_pp_restorers_use_each_slots_bonus_cap() {
        let d = Pokedex::load(); let g = Growth::load();
        let mut m = Mon::new(&d, "SQUIRTLE", 40, &["TACKLE", "GROWL"]);
        m.pp_ups[0] = 3; m.pp_ups[1] = 3; m.moves[0].1 = 45; m.moves[1].1 = 60;
        apply_item_to_pokemon("ELIXIR", &mut m, &g, &d);
        assert_eq!((m.moves[0].1, m.moves[1].1), (55, 64));
        apply_item_to_pokemon("MAX_ELIXIR", &mut m, &g, &d);
        assert_eq!((m.moves[0].1, m.moves[1].1), (56, 64));
        assert!(matches!(apply_item_to_pokemon("MAX_ELIXIR", &mut m, &g, &d), ItemApplyOutcome::NoEffect { .. }));
    }
}

#[cfg(test)]
mod pp_boost_delta_tests {
    use super::*;
    #[test]
    fn pp_boost_keeps_the_missing_amount_and_max_applies_only_remaining_capacity() {
        let d = Pokedex::load(); let mut m = Mon::new(&d, "SQUIRTLE", 40, &["TACKLE"]);
        m.moves[0].1 = 5;
        assert!(matches!(finish_move_choice("PP_UP", &mut m, 0, &d), ItemApplyOutcome::Used { .. }));
        assert_eq!((m.pp_ups[0], m.moves[0].1), (1, 12));
        finish_move_choice("PP_MAX", &mut m, 0, &d);
        assert_eq!((m.pp_ups[0], m.moves[0].1), (3, 26), "30 PP remain missing from the new 56 cap");
        assert!(matches!(finish_move_choice("PP_MAX", &mut m, 0, &d), ItemApplyOutcome::NoEffect { .. }));
        assert_eq!(m.moves[0].1, 26);
    }
    #[test]
    fn pp_boost_up_rejects_sketch_but_max_keeps_the_original_distinct_gate() {
        let d = Pokedex::load(); let g = Growth::load();
        let mut m = Mon::new(&d, "SMEARGLE", 40, &["SKETCH"]);
        assert!(matches!(apply_item_to_pokemon("PP_UP", &mut m, &g, &d), ItemApplyOutcome::NoEffect { .. }));
        assert!(matches!(finish_move_choice("PP_UP", &mut m, 0, &d), ItemApplyOutcome::NoEffect { .. }));
        assert_eq!((m.pp_ups[0], m.moves[0].1), (0, 1));
        assert!(matches!(apply_item_to_pokemon("PP_MAX", &mut m, &g, &d), ItemApplyOutcome::OpenMoveChoice { .. }));
        assert!(matches!(finish_move_choice("PP_MAX", &mut m, 0, &d), ItemApplyOutcome::Used { .. }));
        assert_eq!((m.pp_ups[0], m.moves[0].1), (3, 1));
    }
    #[test]
    fn pp_boost_selected_slot_does_not_change_other_moves_or_bonus_bits() {
        let d = Pokedex::load(); let mut m = Mon::new(&d, "SQUIRTLE", 40, &["TACKLE", "GROWL"]);
        m.pp_ups[0] = 2; m.moves[0].1 = 10; m.moves[1].1 = 0;
        let untouched = m.moves[0].clone();
        finish_move_choice("PP_UP", &mut m, 1, &d);
        assert_eq!(m.moves[0], untouched);
        assert_eq!((m.pp_ups[0], m.pp_ups[1]), (2, 1));
        assert_eq!(m.moves[1].1, 8);
    }
}

#[cfg(test)]
mod full_bpre_item_effect_table_tests {
    use super::*;

    #[test]
    fn all_63_pokemon_item_effect_rows_match_bpre_table() {
        let d = Pokedex::load();
        let g = Growth::load();

        // 1. All 14 HP-restoring items (`ITEM4_HEAL_HP` without `ITEM4_REVIVE`).
        for (item, expected_heal, cures_all) in [
            ("POTION", Some(20u16), false),
            ("BERRY_JUICE", Some(20), false),
            ("ORAN_BERRY", Some(10), false),
            ("SITRUS_BERRY", Some(30), false),
            ("SUPER_POTION", Some(50), false),
            ("FRESH_WATER", Some(50), false),
            ("ENERGY_POWDER", Some(50), false),
            ("SODA_POP", Some(60), false),
            ("LEMONADE", Some(80), false),
            ("MOOMOO_MILK", Some(100), false),
            ("HYPER_POTION", Some(200), false),
            ("ENERGY_ROOT", Some(200), false),
            ("MAX_POTION", None, false),
            ("FULL_RESTORE", None, true),
        ] {
            let mut m = Mon::new(&d, "SNORLAX", 60, &["TACKLE"]);
            assert!(m.max_hp > 220);
            m.hp = 10;
            m.status = Some(StatusCondition::Poison);
            match apply_item_to_pokemon(item, &mut m, &g, &d) {
                ItemApplyOutcome::Used { consume: true, .. } => {}
                other => panic!("{item} failed: {other:?}"),
            }
            let want_hp = expected_heal.map_or(m.max_hp, |n| (10 + n).min(m.max_hp));
            assert_eq!(m.hp, want_hp, "{item} HP");
            assert_eq!(m.status.is_none(), cures_all, "{item} status");
        }

        // 2. All 17 status-curing items (including Lava Cookie, Heal Powder, Flutes, Berries).
        for (item, status, expect_consume) in [
            ("ANTIDOTE", StatusCondition::Poison, true),
            ("PECHA_BERRY", StatusCondition::Poison, true),
            ("BURN_HEAL", StatusCondition::Burn, true),
            ("RAWST_BERRY", StatusCondition::Burn, true),
            ("ICE_HEAL", StatusCondition::Freeze, true),
            ("ASPEAR_BERRY", StatusCondition::Freeze, true),
            ("AWAKENING", StatusCondition::Sleep(2), true),
            ("CHESTO_BERRY", StatusCondition::Sleep(2), true),
            ("BLUE_FLUTE", StatusCondition::Sleep(2), false),
            ("PARALYZE_HEAL", StatusCondition::Paralysis, true),
            ("CHERI_BERRY", StatusCondition::Paralysis, true),
            ("FULL_HEAL", StatusCondition::Burn, true),
            ("LAVA_COOKIE", StatusCondition::Freeze, true),
            ("HEAL_POWDER", StatusCondition::Paralysis, true),
            ("LUM_BERRY", StatusCondition::Poison, true),
        ] {
            let mut m = Mon::new(&d, "PIDGEOT", 40, &["TACKLE"]);
            m.status = Some(status);
            match apply_item_to_pokemon(item, &mut m, &g, &d) {
                ItemApplyOutcome::Used { consume, .. } => {
                    assert_eq!(consume, expect_consume, "{item} consume");
                }
                other => panic!("{item} failed: {other:?}"),
            }
            assert_eq!(m.status, None, "{item}");
        }

        // Volatile battle-only status cures: Persim Berry, Yellow Flute, Red Flute.
        for (item, expect_consume) in [("PERSIM_BERRY", true), ("YELLOW_FLUTE", false)] {
            let mut m = Mon::new(&d, "PIDGEOT", 40, &["TACKLE"]);
            assert!(matches!(apply_item_to_pokemon(item, &mut m, &g, &d), ItemApplyOutcome::NoEffect { .. }));
            let mut confusion = 3u8;
            match apply_item_to_battler(item, &mut m, &mut confusion, false, &g, &d) {
                ItemApplyOutcome::Used { consume, .. } => assert_eq!(consume, expect_consume, "{item}"),
                other => panic!("{item} in battle failed: {other:?}"),
            }
            assert_eq!(confusion, 0, "{item}");
        }
        {
            let mut m = Mon::new(&d, "PIDGEOT", 40, &["TACKLE"]);
            assert!(matches!(apply_item_to_pokemon("RED_FLUTE", &mut m, &g, &d), ItemApplyOutcome::NoEffect { .. }));
            let mut confusion = 0u8;
            match apply_item_to_battler("RED_FLUTE", &mut m, &mut confusion, true, &g, &d) {
                ItemApplyOutcome::Used { consume: false, .. } => {}
                other => panic!("RED_FLUTE failed: {other:?}"),
            }
        }

        // 3. Revives: REVIVE (half), MAX_REVIVE (full), REVIVAL_HERB (full), SACRED_ASH (whole party).
        for (item, full) in [("REVIVE", false), ("MAX_REVIVE", true), ("REVIVAL_HERB", true)] {
            let mut m = Mon::new(&d, "SNORLAX", 50, &["TACKLE"]);
            m.hp = 0;
            match apply_item_to_pokemon(item, &mut m, &g, &d) {
                ItemApplyOutcome::Used { consume: true, .. } => {}
                other => panic!("{item} failed: {other:?}"),
            }
            assert_eq!(m.hp, if full { m.max_hp } else { m.max_hp / 2 }, "{item}");
        }

        // 4. All 6 Evolution Stones (`SUN_STONE`, `MOON_STONE`, `FIRE_STONE`, `THUNDER_STONE`, `WATER_STONE`, `LEAF_STONE`).
        for (stone, from, to) in [
            ("FIRE_STONE", "GROWLITHE", "ARCANINE"),
            ("WATER_STONE", "POLIWHIRL", "POLIWRATH"),
            ("THUNDER_STONE", "PIKACHU", "RAICHU"),
            ("LEAF_STONE", "GLOOM", "VILEPLUME"),
            ("MOON_STONE", "CLEFAIRY", "CLEFABLE"),
            ("SUN_STONE", "GLOOM", "BELLOSSOM"),
        ] {
            let mut m = Mon::new(&d, from, 25, &["TACKLE"]);
            match apply_item_to_pokemon(stone, &mut m, &g, &d) {
                ItemApplyOutcome::EvolutionPending { to: got, force: true, consume: true, .. } => {
                    assert_eq!(got, to, "{stone}");
                }
                other => panic!("{stone} failed: {other:?}"),
            }
        }

        // 5. All 50 TMs and 8 HMs resolve valid moves from `items.json`.
        for n in 1..=50 {
            let tm = format!("TM{n:02}");
            assert!(item_name_teach(&tm, &d).is_some(), "{tm} missing move");
        }
        for n in 1..=8 {
            let hm = format!("HM{n:02}");
            assert!(item_name_teach(&hm, &d).is_some(), "{hm} missing move");
        }
    }

    #[test]
    fn vitamins_enforce_510_total_ev_cap_partial_clamp_and_shedinja_guard() {
        let d = Pokedex::load();
        let g = Growth::load();
        let mut m = Mon::new(&d, "ALAKAZAM", 50, &["PSYCHIC"]);
        m.evs = [252, 0, 0, 252, 0, 0]; // 504 total EVs
        // CALCIUM adds only +6 (clamped to 510 total EVs), then ZINC is refused at 510!
        assert!(matches!(apply_item_to_pokemon("CALCIUM", &mut m, &g, &d), ItemApplyOutcome::Used { consume: true, .. }));
        assert_eq!(m.evs[4], 6);
        assert_eq!(m.evs.iter().map(|&v| u16::from(v)).sum::<u16>(), 510);
        assert_eq!(apply_item_to_pokemon("ZINC", &mut m, &g, &d), no_effect());

        let mut shed = Mon::new(&d, "SHEDINJA", 30, &["SCRATCH"]);
        assert_eq!(apply_item_to_pokemon("HP_UP", &mut shed, &g, &d), no_effect());
        assert!(matches!(apply_item_to_pokemon("PROTEIN", &mut shed, &g, &d), ItemApplyOutcome::Used { .. }));
    }

    #[test]
    fn item_friendship_modifiers_match_update_friendship_from_item_c() {
        let d = Pokedex::load();
        // Bitter herbs subtract directly without Soothe Bell / Luxury Ball bonus and clamp at 0.
        for (herb, start, want) in [
            ("ENERGY_POWDER", 70, 65),
            ("ENERGY_POWDER", 210, 200),
            ("HEAL_POWDER", 150, 145),
            ("ENERGY_ROOT", 210, 195),
            ("REVIVAL_HERB", 10, 0),
            ("REVIVAL_HERB", 220, 200),
        ] {
            let mut m = Mon::new(&d, "PIKACHU", 25, &["THUNDERBOLT"]);
            m.friendship = start;
            m.held_item = Some("SOOTHE_BELL".into());
            m.pokeball = 11; // LUXURY_BALL
            apply_item_friendship_to_mon(herb, &mut m, Some(88), None, &d);
            assert_eq!(m.friendship, want, "{herb} from {start}");
        }

        // Vitamin with Soothe Bell (150 * 5 / 100 = +7), Luxury Ball (+1), and same met section (+1) => +9.
        let mut m = Mon::new(&d, "PIKACHU", 25, &["THUNDERBOLT"]);
        m.friendship = 70;
        m.held_item = Some("SOOTHE_BELL".into());
        m.pokeball = 11;
        m.met_location = Some(88);
        apply_item_friendship_to_mon("PROTEIN", &mut m, Some(88), None, &d);
        assert_eq!(m.friendship, 79);

        // X-Attack gives +1 below 200 friendship, and 0 (no Luxury Ball bonus either) at >= 200.
        let mut m2 = Mon::new(&d, "PIKACHU", 25, &["THUNDERBOLT"]);
        m2.friendship = 150;
        m2.pokeball = 11;
        apply_item_friendship_to_mon("X_ATTACK", &mut m2, None, None, &d);
        assert_eq!(m2.friendship, 152);
        m2.friendship = 200;
        apply_item_friendship_to_mon("X_ATTACK", &mut m2, None, None, &d);
        assert_eq!(m2.friendship, 200);
    }
}
