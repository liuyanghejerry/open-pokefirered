//! Complete original FireRed HELP catalogue and progress-dependent item selection.
//!
//! Text is the original charmap byte stream, including EOS, keypad icons,
//! extra glyphs, placeholders and line/paragraph controls. No reflow or
//! Unicode substitution is performed here. Generated data and its ROM/source
//! provenance live in assets/recreation-help-system/content/.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    pub symbol: &'static str,
    pub encoded: &'static [u8],
    /// Concatenated original assembly/C string literals, before charmap encoding.
    pub source_text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Topic {
    WhatToDo = 0,
    HowToDo = 1,
    Terms = 2,
    AboutGame = 3,
    TypeMatchup = 4,
    Exit = 5,
}

impl Topic {
    pub fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::WhatToDo),
            1 => Some(Self::HowToDo),
            2 => Some(Self::Terms),
            3 => Some(Self::AboutGame),
            4 => Some(Self::TypeMatchup),
            5 => Some(Self::Exit),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u8,
    pub label: &'static Text,
    pub body: &'static Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// Original ListMenuItem index. EXIT and appended CANCEL are -2.
    pub index: i32,
    pub text: &'static Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginalMap {
    pub name: &'static str,
    pub map_id: &'static str,
    pub group: u8,
    pub number: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DungeonRange {
    pub group: u8,
    pub start: u8,
    pub count: u8,
    pub requires_tanoby_unlock: bool,
    pub maps: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Always,
    Never,
    Flag(&'static str),
    HasTownMap,
    CaughtAfterStarter,
    AnyHm,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgressFacts {
    pub flags: [bool; 20],
    pub has_town_map: bool,
    pub kanto_caught_count: u16,
}

impl ProgressFacts {
    pub fn from_flags(
        mut has_flag: impl FnMut(&str) -> bool,
        has_town_map: bool,
        kanto_caught_count: u16,
    ) -> Self {
        let mut flags = [false; 20];
        for (index, name) in FLAG_NAMES.iter().enumerate() {
            flags[index] = has_flag(name);
        }
        Self { flags, has_town_map, kanto_caught_count }
    }

    pub fn flag(&self, name: &str) -> bool {
        FLAG_NAMES.iter().position(|candidate| *candidate == name)
            .map(|index| self.flags[index]).unwrap_or(false)
    }

    pub fn basic_terms_unlocked(&self) -> bool {
        self.flag("FLAG_DEFEATED_BROCK")
    }

    pub fn allows(&self, gate: Gate) -> bool {
        match gate {
            Gate::Always => true,
            Gate::Never => false,
            Gate::Flag(name) => self.flag(name),
            Gate::HasTownMap => self.has_town_map,
            Gate::CaughtAfterStarter => self.kanto_caught_count > 1,
            Gate::AnyHm => HM_FLAGS.iter().any(|name| self.flag(name)),
        }
    }
}

include!("../../../../assets/recreation-help-system/content/data.rs");

pub fn all_texts() -> &'static [Text] { &TEXTS }

pub fn common_text(symbol: &str) -> Option<&'static Text> {
    TEXTS.iter().find(|text| text.symbol == symbol)
}

pub fn topic_label(topic: Topic) -> &'static Text {
    &TEXTS[TOPIC_LABEL_INDICES[topic as usize]]
}

pub fn topic_description(topic: Topic) -> &'static Text {
    &TEXTS[TOPIC_DESCRIPTION_INDICES[topic as usize]]
}

pub fn item(topic: Topic, id: u8) -> Option<&'static Item> {
    let index = usize::from(id.checked_sub(1)?);
    match topic {
        Topic::WhatToDo => WHAT_TO_DO_ITEMS.get(index),
        Topic::HowToDo => HOW_TO_DO_ITEMS.get(index),
        Topic::Terms => TERMS_ITEMS.get(index),
        Topic::AboutGame => ABOUT_GAME_ITEMS.get(index),
        Topic::TypeMatchup => TYPE_MATCHUP_ITEMS.get(index),
        Topic::Exit => None,
    }
}

pub fn raw_topic_flags(context: Context) -> &'static [bool; 6] {
    &CONTEXT_TOPIC_FLAGS[context as usize]
}

/// Includes the original 0xff HELP_END terminator; NULL remains None.
pub fn raw_submenu_ids(context: Context, topic: Topic) -> Option<&'static [u8]> {
    if topic == Topic::Exit { return None; }
    CONTEXT_SUBMENUS[context as usize][topic as usize]
}

pub fn main_items(context: Context) -> Vec<MenuItem> {
    let mut result: Vec<_> = TOPIC_ORDER.iter().copied()
        .filter(|topic| raw_topic_flags(context)[*topic as usize])
        .map(|topic| MenuItem { index: topic as i32, text: topic_label(topic) })
        .collect();
    if let Some(last) = result.last_mut() { last.index = -2; }
    result
}

/// Null/unavailable source submenus return empty; controllers call this only
/// for a main topic actually present in main_items.
pub fn submenu_items(context: Context, topic: Topic, progress: &ProgressFacts) -> Vec<MenuItem> {
    let Some(ids) = raw_submenu_ids(context, topic) else { return Vec::new(); };
    let mut result = Vec::new();
    for &id in ids.iter().take_while(|&&id| id != 0xff) {
        if progress.allows(item_gate(topic, id, progress.basic_terms_unlocked())) {
            let selected = item(topic, id).expect("original HELP submenu references a valid item");
            result.push(MenuItem { index: i32::from(id), text: selected.label });
        }
    }
    if topic == Topic::Terms && progress.basic_terms_unlocked() {
        // Original appends every basic term unconditionally, including HM
        // entries even for synthetic Brock-only facts with no HM flag.
        for &id in BASIC_TERMS.iter().take_while(|&&id| id != 0xff) {
            result.push(MenuItem { index: i32::from(id), text: item(Topic::Terms, id).unwrap().label });
        }
    }
    result.push(MenuItem { index: -2, text: common_text("Help_Text_Cancel").unwrap() });
    result
}

/// Original group/number, resolved through the same map IDs as GameMap.
pub fn map_coordinates(map: &str) -> Option<(u8, u8)> {
    ORIGINAL_MAPS.iter().find(|entry| entry.name == map)
        .map(|entry| (entry.group, entry.number))
}

/// Exact SetHelpContextForMap classification. Map type/PokéCenter are caller
/// facts; dungeon membership is the original sixteen group/number ranges.
pub fn map_context(
    map: &str,
    surfing: bool,
    indoors: bool,
    is_pokecenter: bool,
    tanoby_unlocked: bool,
) -> Context {
    if surfing { return Context::Surfing; }
    if let Some((group, number)) = map_coordinates(map) {
        if DUNGEON_RANGES.iter().any(|range| range.group == group
            && number >= range.start && u16::from(number) < u16::from(range.start) + u16::from(range.count)
            && (!range.requires_tanoby_unlock || tanoby_unlocked)) {
            return Context::Dungeon;
        }
    }
    if !indoors { return Context::Overworld; }
    if PLAYER_HOUSE_MAPS.contains(&map) { Context::PlayersHouse }
    else if OAK_LAB_MAPS.contains(&map) { Context::OaksLab }
    else if is_pokecenter { Context::PokeCenter }
    else if MART_MAPS.contains(&map) { Context::Mart }
    else if GYM_MAPS.contains(&map) { Context::Gym }
    else { Context::Indoors }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-help-system/content/tests.rs"]
mod tests;
