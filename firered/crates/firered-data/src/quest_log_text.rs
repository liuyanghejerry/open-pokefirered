//! Pure native event description leaves from `quest_log_events.c`.
//!
//! The playback owner owns QL_LoadEvent/TryRepeat timing. This module reads the
//! original payload, including the fixed champion and wild aggregate formats,
//! and returns native text; it never substitutes a generic recap sentence.
use super::{Command, COMMAND_SIZES, EVENT_MASK};
use crate::field_text_native::left_aligned_decimal as decimal;
use serde::Deserialize;
use std::{collections::BTreeMap, fmt, sync::OnceLock};

pub const EOS: u8 = 0xff;
pub const NEWLINE: u8 = 0xfe;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeText {
    pub bytes: Vec<u8>,
}
impl NativeText {
    /// Same encoded-byte domain as QuestLog_GetSceneDescriptionLength. The
    /// controller retains ownership of the source's 0x400 scan bound/timers.
    pub fn encoded_len_without_newline(&self) -> usize {
        self.bytes
            .iter()
            .take_while(|&&b| b != EOS)
            .filter(|&&b| b != NEWLINE)
            .count()
    }
}

/// Names are native strings, not translated display identifiers. The box
/// names and badge flags are the values read while the scene is playing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextContext {
    pub player_name: Vec<u8>,
    pub rival_name: Vec<u8>,
    pub box_names: [Vec<u8>; 14],
    pub badges: [bool; 8],
    /// GetMapName's exceptional CELADON CITY -> CELADON DEPT. substitution.
    pub celadon_department_store: bool,
    /// GetBerryInfo(ENIGMA)'s name, before the source's gText_Berry suffix.
    pub enigma_berry_name: Vec<u8>,
    /// `gSaveBlock2Ptr->playerGender == FEMALE` for `{KUN}` / empty `{RIVAL}` fallbacks.
    pub female: bool,
}
impl Default for TextContext {
    fn default() -> Self {
        Self {
            player_name: vec![EOS],
            rival_name: vec![EOS],
            box_names: std::array::from_fn(|i| encode_name(&format!("BOX{}", i + 1))),
            badges: [false; 8],
            celadon_department_store: false,
            enigma_berry_name: encode_name("ENIGMA"),
            female: false,
        }
    }
}
impl TextContext {
    /// Host-save adapter for the established Unicode player/box-name format.
    /// Native imports may supply byte fields directly (including JP controls).
    pub fn from_names(player: &str, rival: &str, boxes: &[String; 14], badges: [bool; 8]) -> Self {
        Self {
            player_name: encode_name(player),
            rival_name: encode_name(rival),
            box_names: std::array::from_fn(|i| encode_name(&boxes[i])),
            badges,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    NotEvent,
    MalformedEvent,
    InvalidRepeat(u8),
    MissingLookup(&'static str, u16),
    MissingTemplate(String),
}
impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Quest Log text: {self:?}")
    }
}
impl std::error::Error for FormatError {}

#[derive(Deserialize)]
struct ItemText {
    name: Vec<u8>,
    pocket: u16,
    move_id: Option<u16>,
}
#[derive(Deserialize)]
struct TrainerText {
    name: Vec<u8>,
    class: u16,
}
#[derive(Deserialize)]
struct Tables {
    templates: BTreeMap<String, Vec<u8>>,
    species: Vec<Option<Vec<u8>>>,
    moves: Vec<Option<Vec<u8>>>,
    items: Vec<Option<ItemText>>,
    trainers: Vec<Option<TrainerText>>,
    map_names: Vec<Vec<u8>>,
    tables: BTreeMap<String, Vec<serde_json::Value>>,
    constants: BTreeMap<String, u16>,
    charmap: BTreeMap<String, Vec<u8>>,
}
fn tables() -> &'static Tables {
    static DATA: OnceLock<Tables> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/quest_log_text_native.json"))
            .expect("native Quest Log text tables")
    })
}
fn c(name: &str) -> u16 {
    tables().constants[name]
}
fn template(name: &str) -> Result<Vec<u8>, FormatError> {
    tables()
        .templates
        .get(name)
        .cloned()
        .ok_or_else(|| FormatError::MissingTemplate(name.into()))
}
fn table_text(name: &str, index: u16) -> Result<Vec<u8>, FormatError> {
    let key = tables()
        .tables
        .get(name)
        .and_then(|v| v.get(usize::from(index)))
        .and_then(|v| v.as_str())
        .ok_or(FormatError::MissingLookup("text table", index))?;
    template(key)
}
fn table_number(name: &str, index: u16) -> Result<u16, FormatError> {
    tables()
        .tables
        .get(name)
        .and_then(|v| v.get(usize::from(index)))
        .and_then(|v| v.as_u64())
        .map(|v| v as u16)
        .ok_or(FormatError::MissingLookup("number table", index))
}
fn trimmed(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().position(|&b| b == EOS).unwrap_or(bytes.len())]
}
pub fn encode_name(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in s.chars() {
        out.extend(
            tables()
                .charmap
                .get(&ch.to_string())
                .map(Vec::as_slice)
                .unwrap_or(&[0xac]),
        );
    }
    out.push(EOS);
    out
}

pub fn trainer_class_of(id: u16) -> Option<u16> {
    tables().trainers.get(usize::from(id)).and_then(Option::as_ref).map(|t| t.class)
}

pub fn decode_bytes(bytes: &[u8]) -> String {
    static REV: OnceLock<BTreeMap<u8, String>> = OnceLock::new();
    let rev = REV.get_or_init(|| {
        let mut m = BTreeMap::new();
        for (ch, seq) in &tables().charmap {
            if seq.len() == 1 {
                m.insert(seq[0], ch.clone());
            }
        }
        m
    });
    let mut out = String::new();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        i += 1;
        match b {
            EOS => break,
            NEWLINE | 0xfa | 0xfb => out.push('\n'),
            0xfc => {
                let Some(&kind) = bytes.get(i) else { break };
                i += 1 + crate::text_codes::arg_count(kind);
            }
            0xf9 => {
                i += 1;
            }
            0x1b => out.push_str("PK"),
            0x1c => out.push_str("MN"),
            _ => {
                if let Some(s) = rev.get(&b) {
                    out.push_str(s);
                }
            }
        }
    }
    out
}
fn species(id: u16) -> Result<Vec<u8>, FormatError> {
    if id == c("SPECIES_EGG") {
        return template("gText_EggNickname");
    }
    tables()
        .species
        .get(usize::from(id))
        .and_then(Option::as_ref)
        .cloned()
        .ok_or(FormatError::MissingLookup("species", id))
}
fn item(id: u16) -> Result<&'static ItemText, FormatError> {
    // ItemId_GetName/GetPocket sanitize invalid IDs to ITEM_NONE.
    Ok(tables()
        .items
        .get(usize::from(id))
        .and_then(Option::as_ref)
        .unwrap_or_else(|| tables().items[0].as_ref().expect("ITEM_NONE")))
}
fn item_name(id: u16, copy: bool, ctx: &TextContext) -> Result<Vec<u8>, FormatError> {
    if copy && id == c("ITEM_ENIGMA_BERRY") {
        let mut out = trimmed(&ctx.enigma_berry_name).to_vec();
        out.extend(template("gText_Berry")?);
        Ok(out)
    } else {
        Ok(item(id)?.name.clone())
    }
}
fn mv(id: u16) -> Result<Vec<u8>, FormatError> {
    tables()
        .moves
        .get(usize::from(id))
        .and_then(Option::as_ref)
        .cloned()
        .ok_or(FormatError::MissingLookup("move", id))
}
fn trainer(id: u16) -> Result<&'static TrainerText, FormatError> {
    tables()
        .trainers
        .get(usize::from(id))
        .and_then(Option::as_ref)
        .ok_or(FormatError::MissingLookup("trainer", id))
}
fn map_name(id: u16, ctx: &TextContext) -> Vec<u8> {
    if id < c("KANTO_MAPSEC_START") || id >= c("MAPSEC_NONE") {
        let mut s = vec![0; 18];
        s.push(EOS);
        return s;
    }
    let idx = if id == c("MAPSEC_CELADON_CITY") && ctx.celadon_department_store {
        tables().map_names.len() - 1
    } else {
        usize::from(id)
    };
    tables().map_names[idx].clone()
}
fn box_name(id: u8, ctx: &TextContext) -> Result<Vec<u8>, FormatError> {
    ctx.box_names
        .get(usize::from(id))
        .cloned()
        .ok_or(FormatError::MissingLookup("box", u16::from(id)))
}
fn link_name(bytes: &[u8]) -> Vec<u8> {
    let mut out = trimmed(&bytes[..bytes.len().min(7)]).to_vec();
    // TranslateLinkPartnersName: its pre-incremented pointer starts at byte2.
    if out.starts_with(&[0xfc, 0x15]) {
        let mut at = 2;
        for _ in 0..5 {
            if out.get(at) == Some(&0xfc) {
                break;
            }
            at += 1;
        }
        out.truncate(at);
        out.extend([0xfc, 0x16]);
    }
    out.push(EOS);
    out
}
fn expand(
    name: &str,
    normal: &[Vec<u8>; 3],
    dynamic: &[Vec<u8>; 8],
    ctx: &TextContext,
    dynamic_only: bool,
) -> Result<NativeText, FormatError> {
    let src = template(name)?;
    expand_slice(&src, normal, dynamic, ctx, dynamic_only)
}

fn expand_slice(
    src: &[u8],
    normal: &[Vec<u8>; 3],
    dynamic: &[Vec<u8>; 8],
    ctx: &TextContext,
    dynamic_only: bool,
) -> Result<NativeText, FormatError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() && src[i] != EOS {
        let ch = src[i];
        i += 1;
        if ch == 0xf7 && dynamic_only {
            let idx = *src.get(i).ok_or(FormatError::MalformedEvent)?;
            i += 1;
            out.extend(trimmed(
                dynamic
                    .get(usize::from(idx))
                    .ok_or(FormatError::MalformedEvent)?,
            ));
        } else if ch == 0xfd && !dynamic_only {
            let idx = *src.get(i).ok_or(FormatError::MalformedEvent)?;
            i += 1;
            let s: &[u8] = match idx {
                1 => &ctx.player_name,
                2..=4 => &normal[usize::from(idx - 2)],
                5 => crate::field_text_native::source(if ctx.female {
                    "gExpandedPlaceholder_Chan"
                } else {
                    "gExpandedPlaceholder_Kun"
                })
                .unwrap_or(&[EOS]),
                6 if ctx.rival_name.first() != Some(&EOS) => &ctx.rival_name,
                6 => crate::field_text_native::source(if ctx.female {
                    "gExpandedPlaceholder_Red"
                } else {
                    "gExpandedPlaceholder_Green"
                })
                .unwrap_or(&[EOS]),
                _ => return Err(FormatError::MalformedEvent),
            };
            // Native StringExpandPlaceholders recurses; names need no second
            // expansion, but retain their original international controls.
            out.extend(trimmed(s));
        } else {
            out.push(ch);
        }
    }
    out.push(EOS);
    Ok(NativeText { bytes: out })
}

pub fn format_saved_at_location(
    map_section: u16,
    ctx: &TextContext,
) -> Result<NativeText, FormatError> {
    let mut normal = std::array::from_fn(|_| vec![EOS]);
    normal[0] = map_name(map_section, ctx);
    expand(
        "gText_QuestLog_SavedGameAtLocation",
        &normal,
        &std::array::from_fn(|_| vec![EOS]),
        ctx,
        false,
    )
}

pub fn saved_game_at_location(
    map_section: u16,
    ctx: &TextContext,
) -> Result<NativeText, FormatError> {
    format_saved_at_location(map_section, ctx)
}

pub fn expand_template(
    name: &str,
    ctx: &TextContext,
) -> Result<NativeText, FormatError> {
    expand(
        name,
        &std::array::from_fn(|_| vec![EOS]),
        &std::array::from_fn(|_| vec![EOS]),
        ctx,
        false,
    )
}

pub fn expand_placeholders(
    src: &[u8],
    ctx: &TextContext,
) -> Result<NativeText, FormatError> {
    expand_slice(
        src,
        &std::array::from_fn(|_| vec![EOS]),
        &std::array::from_fn(|_| vec![EOS]),
        ctx,
        false,
    )
}

/// DrawPreviouslyOnQuestHeader appends the source's one-digit conversion,
/// without inserting a space. Scene 0 is the location of the actual save.
pub fn previously_on_quest(scene_num: u8) -> Result<NativeText, FormatError> {
    let mut bytes = template("gText_QuestLog_PreviouslyOnYourQuest")?;
    if scene_num != 0 {
        bytes.pop();
        bytes.extend(decimal(u32::from(scene_num), 1));
    }
    Ok(NativeText { bytes })
}

/// `repeat_index` is the native tracker counter *before* the LoadEvent leaf.
/// Champion uses 0/1/2 on its single stored body; other repeating events use
/// one body per counter. Bounds failures are explicit corrupt-input errors.
pub fn format_event(
    command: &Command,
    repeat_index: u8,
    ctx: &TextContext,
) -> Result<NativeText, FormatError> {
    let Command::Event {
        header, payloads, ..
    } = command
    else {
        return Err(FormatError::NotEvent);
    };
    let id = header & EVENT_MASK;
    if !(3..=42).contains(&id) || matches!(id, 39 | 41) {
        return Err(FormatError::NotEvent);
    }
    let count = header >> 12;
    if u16::from(repeat_index) > count {
        return Err(FormatError::InvalidRepeat(repeat_index));
    }
    let index = if id == 33 {
        0
    } else {
        usize::from(repeat_index)
    };
    let p = payloads.get(index).ok_or(FormatError::MalformedEvent)?;
    if p.len() != COMMAND_SIZES[usize::from(id)] - 4 {
        return Err(FormatError::MalformedEvent);
    }
    let w = |at: usize| u16::from_le_bytes([p[at], p[at + 1]]);
    let mut s: [Vec<u8>; 3] = std::array::from_fn(|_| vec![EOS]);
    let mut d: [Vec<u8>; 8] = std::array::from_fn(|_| vec![EOS]);
    let mut dynamic = false;
    let name = match id {
        3 => {
            s[0] = species(w(0))?;
            s[1] = species(w(2))?;
            "gText_QuestLog_SwitchMon1WithMon2"
        }
        4 => {
            let it = item(w(0))?;
            match it.pocket {
                pocket
                    if [
                        c("POCKET_ITEMS"),
                        c("POCKET_POKE_BALLS"),
                        c("POCKET_BERRY_POUCH"),
                    ]
                    .contains(&pocket) =>
                {
                    s[0] = it.name.clone();
                    if w(0) == c("ITEM_ESCAPE_ROPE") {
                        s[1] = map_name(u16::from(w(4) as u8), ctx);
                        "gText_QuestLog_UsedEscapeRope"
                    } else if w(2) != 0xffff {
                        s[1] = species(w(2))?;
                        "gText_QuestLog_UsedItemOnMonAtThisLocation"
                    } else {
                        "gText_QuestLog_UsedTheItem"
                    }
                }
                pocket if pocket == c("POCKET_KEY_ITEMS") => {
                    s[0] = it.name.clone();
                    "gText_QuestLog_UsedTheKeyItem"
                }
                pocket if pocket == c("POCKET_TM_CASE") => {
                    s[0] = species(w(2))?;
                    s[1] = mv(it
                        .move_id
                        .ok_or(FormatError::MissingLookup("TM/HM", w(0)))?)?;
                    match (w(0) >= c("ITEM_HM01"), w(4) != 0xffff) {
                        (true, true) => {
                            s[2] = mv(w(4))?;
                            "gText_QuestLog_MonReplacedMoveWithHM"
                        }
                        (false, true) => {
                            s[2] = mv(w(4))?;
                            "gText_QuestLog_MonReplacedMoveWithTM"
                        }
                        (true, false) => "gText_QuestLog_MonLearnedMoveFromHM",
                        (false, false) => "gText_QuestLog_MonLearnedMoveFromTM",
                    }
                }
                _ => return Err(FormatError::MissingLookup("pocket", it.pocket)),
            }
        }
        5 | 6 | 7 | 8 => {
            if id == 7 {
                s[0] = item_name(w(0), false, ctx)?;
                s[1] = species(w(2))?;
            } else {
                s[0] = species(w(2))?;
                s[1] = item_name(w(0), false, ctx)?;
            }
            match id {
                5 => "gText_QuestLog_GaveMonHeldItem",
                6 => "gText_QuestLog_GaveMonHeldItem2",
                7 => "gText_QuestLog_GaveMonHeldItemFromPC",
                _ => "gText_QuestLog_TookHeldItemFromMon",
            }
        }
        9 | 10 => {
            if id == 9 {
                s[0] = species(w(4))?;
                s[1] = item_name(w(0), false, ctx)?;
                s[2] = item_name(w(2), false, ctx)?;
                "gText_QuestLog_SwappedHeldItemsOnMon"
            } else {
                s[0] = item_name(w(2), false, ctx)?;
                s[1] = species(w(4))?;
                s[2] = item_name(w(0), false, ctx)?;
                "gText_QuestLog_SwappedHeldItemFromPC"
            }
        }
        11 => "gText_QuestLog_MonsWereFullyRestoredAtCenter",
        12 | 18 => {
            s[0] = link_name(&p[4..11]);
            s[1] = species(w(2))?;
            s[2] = species(w(0))?;
            if id == 12 {
                "gText_QuestLog_TradedMon1ForPersonsMon2"
            } else {
                "gText_QuestLog_TradedMon1ForTrainersMon2"
            }
        }
        13 | 14 | 19 => {
            let outcome = table_text("sBattleOutcomeTexts", u16::from(p[0]))?;
            if id == 19 {
                s[0] = link_name(&p[1..8]);
                s[1] = outcome;
                "gText_QuestLog_BattledTrainerEndedInOutcome"
            } else {
                dynamic = true;
                d[0] = link_name(&p[1..8]);
                d[1] = outcome;
                if id == 13 {
                    "gText_QuestLog_SingleBattleWithPersonResultedInOutcome"
                } else {
                    "gText_QuestLog_DoubleBattleWithPersonResultedInOutcome"
                }
            }
        }
        15 => {
            dynamic = true;
            d[0] = ctx.player_name.clone();
            d[1] = link_name(&p[1..8]);
            d[2] = link_name(&p[8..15]);
            d[3] = link_name(&p[15..22]);
            d[4] = table_text("sBattleOutcomeTexts", u16::from(p[0]))?;
            "gText_QuestLog_MultiBattleWithPeopleResultedInOutcome"
        }
        16 => "gText_QuestLog_MingledInUnionRoom",
        17 => "gText_QuestLog_ChattedWithManyTrainers",
        20 => {
            dynamic = true;
            d[0] = box_name(p[4], ctx)?;
            d[1] = species(w(0))?;
            d[2] = box_name(p[5], ctx)?;
            d[3] = species(w(2))?;
            "gText_QuestLog_SwitchedMonsBetweenBoxes"
        }
        21 | 22 => {
            dynamic = true;
            d[0] = box_name(p[4], ctx)?;
            d[1] = species(w(0))?;
            d[2] = species(w(2))?;
            if id == 21 {
                "gText_QuestLog_SwitchedMonsWithinBox"
            } else {
                "gText_QuestLog_SwitchedPartyMonForPCMon"
            }
        }
        23 => {
            dynamic = true;
            d[0] = box_name(p[2], ctx)?;
            d[1] = species(w(0))?;
            d[2] = box_name(p[3], ctx)?;
            "gText_QuestLog_MovedMonToNewBox"
        }
        24 | 25 => {
            dynamic = true;
            d[0] = box_name(p[2], ctx)?;
            d[1] = species(w(0))?;
            if id == 24 {
                "gText_QuestLog_MovedMonWithinBox"
            } else {
                "gText_QuestLog_WithdrewMonFromPC"
            }
        }
        26 => {
            dynamic = true;
            d[0] = species(w(0))?;
            d[1] = box_name(p[2], ctx)?;
            "gText_QuestLog_DepositedMonInPC"
        }
        27 => {
            dynamic = true;
            d[0] = box_name(p[0], ctx)?;
            d[1] = if p[0] == p[1] {
                template("gText_QuestLog_ADifferentSpot")?
            } else {
                box_name(p[1], ctx)?
            };
            "gText_QuestLog_SwitchedMultipleMons"
        }
        28 | 29 => {
            s[0] = item_name(w(0), true, ctx)?;
            if id == 28 {
                "gText_QuestLog_StoredItemInPC"
            } else {
                "gText_QuestLog_WithdrewItemFromPC"
            }
        }
        30 | 32 | 34 => {
            dynamic = true;
            let tr = trainer(w(4))?;
            let flav = table_text("sDefeatedOpponentFlavorTexts", u16::from(p[7]))?;
            if id == 32 {
                d[0] = tr.name.clone();
                d[1] = species(w(0))?;
                d[2] = species(w(2))?;
                d[3] = flav;
                "gText_QuestLog_TookOnEliteFoursMonWithMonAndWon"
            } else {
                d[0] = map_name(u16::from(p[6]), ctx);
                d[1] = if id == 34
                    && [
                        c("TRAINER_CLASS_RIVAL_EARLY"),
                        c("TRAINER_CLASS_RIVAL_LATE"),
                        c("TRAINER_CLASS_CHAMPION"),
                    ]
                    .contains(&tr.class)
                {
                    ctx.rival_name.clone()
                } else {
                    tr.name.clone()
                };
                d[2] = species(w(0))?;
                d[3] = species(w(2))?;
                d[4] = flav;
                if id == 30 {
                    "gText_QuestLog_TookOnGymLeadersMonWithMonAndWon"
                } else {
                    "gText_QuestLog_TookOnTrainersMonWithMonAndWon"
                }
            }
        }
        31 => {
            dynamic = true;
            d[0] = map_name(u16::from(p[6]), ctx);
            d[1] = species(w(0))?;
            d[2] = decimal(u32::from(p[4]), 3);
            d[3] = species(w(2))?;
            d[4] = decimal(u32::from(p[5]), 3);
            d[5] = ctx.player_name.clone();
            match (p[4], p[5]) {
                (0, 1) => "gText_QuestLog_CaughtWildMon",
                (0, _) => "gText_QuestLog_CaughtWildMons",
                (1, 0) => "gText_QuestLog_DefeatedWildMon",
                (_, 0) => "gText_QuestLog_DefeatedWildMons",
                (1, 1) => "gText_QuestLog_DefeatedWildMonAndCaughtWildMon",
                (1, _) => "gText_QuestLog_DefeatedWildMonAndCaughtWildMons",
                (_, 1) => "gText_QuestLog_DefeatedWildMonsAndCaughtWildMon",
                _ => "gText_QuestLog_DefeatedWildMonsAndCaughtWildMons",
            }
        }
        33 => {
            dynamic = true;
            match repeat_index {
                0 => {
                    d[0] = ctx.player_name.clone();
                    d[1] = ctx.rival_name.clone();
                    "gText_QuestLog_PlayerBattledChampionRival"
                }
                1 => {
                    d[0] = ctx.rival_name.clone();
                    d[1] = species(w(0))?;
                    d[2] = ctx.player_name.clone();
                    d[3] = species(w(2))?;
                    "gText_QuestLog_PlayerSentOutMon1RivalSentOutMon2"
                }
                2 => {
                    d[0] = table_text("sDefeatedChampionFlavorTexts", u16::from(p[4]))?;
                    "gText_QuestLog_WonTheMatchAsAResult"
                }
                _ => return Err(FormatError::InvalidRepeat(repeat_index)),
            }
        }
        35 => {
            s[0] = map_name(u16::from(p[0]), ctx);
            s[1] = table_text("sLocationNameTexts", u16::from(p[1]))?;
            let departed = table_number("sLocationToDepartedTextId", u16::from(p[1]))?;
            let normal_name = tables().tables["sDepartedLocationTexts"]
                .get(usize::from(departed))
                .and_then(|v| v.as_str())
                .ok_or(FormatError::MissingLookup("departed", departed))?;
            let gym_name = "gText_QuestLog_GymWasFullOfToughTrainers";
            if normal_name == gym_name {
                let index = tables().tables["sGymCityMapSecs"]
                    .iter()
                    .position(|v| v.as_u64() == Some(u64::from(p[0])));
                if index.is_some_and(|i| ctx.badges[i]) {
                    "gText_QuestLog_DepartedGym"
                } else {
                    gym_name
                }
            } else {
                normal_name
            }
        }
        36 => {
            s[0] = species(w(0))?;
            if p[3] != 0xff {
                s[1] = map_name(u16::from(p[3]), ctx);
            }
            if p[2] == 7 {
                s[2] = if u16::from(p[3]) == c("MAPSEC_PALLET_TOWN") {
                    template("gText_QuestLog_Home")?
                } else {
                    template("gText_PokemonCenter")?
                };
            }
            tables().tables["sUsedFieldMoveTexts"]
                .get(usize::from(p[2]))
                .and_then(|v| v.as_str())
                .ok_or(FormatError::MissingLookup("field move", u16::from(p[2])))?
        }
        37 => {
            dynamic = true;
            d[0] = map_name(u16::from(p[8]), ctx);
            d[1] = item_name(w(0), false, ctx)?;
            if w(2) < 2 {
                "gText_QuestLog_BoughtItem"
            } else {
                d[2] = decimal((u32::from(w(4)) << 16) + u32::from(w(6)), 6);
                "gText_QuestLog_BoughtItemsIncludingItem"
            }
        }
        38 => {
            dynamic = true;
            let amount = (u32::from(w(4)) << 16) + u32::from(w(6));
            if p[9] == 0 {
                d[0] = ctx.player_name.clone();
                d[1] = map_name(u16::from(p[8]), ctx);
                d[2] = item_name(w(0), false, ctx)?;
                d[3] = if w(2) == 1 {
                    template("gText_QuestLog_JustOne")?
                } else {
                    decimal(u32::from(w(2)), 3)
                };
                "gText_QuestLog_SoldNumOfItem"
            } else {
                d[0] = map_name(u16::from(p[8]), ctx);
                d[1] = item_name(w(0), false, ctx)?;
                d[2] = decimal(amount, 6);
                "gText_QuestLog_SoldItemsIncludingItem"
            }
        }
        40 => {
            s[0] = map_name(u16::from(p[2]), ctx);
            s[1] = item_name(w(0), false, ctx)?;
            "gText_QuestLog_ObtainedItemInLocation"
        }
        42 => {
            s[0] = map_name(u16::from(w(0) as u8), ctx);
            "gText_QuestLog_ArrivedInLocation"
        }
        _ => return Err(FormatError::NotEvent),
    };
    expand(name, &s, &d, ctx, dynamic)
}

#[cfg(test)]
#[path = "tests/quest_log_text_tests.rs"]
mod tests;
