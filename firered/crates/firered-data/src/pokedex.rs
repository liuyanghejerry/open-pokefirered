//! Species base stats and battle moves, parsed from the decomp's
//! `species_info.h` and `battle_moves.h` (see assets/pokedex.json), plus the
//! Gen III stat formulas used to build a battle-ready [`Mon`] at a level.

use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/static_pokedex.rs"));
#[path = "species_numbers.rs"]
pub mod species_numbers;

#[derive(Deserialize, Debug, Clone)]
pub struct SpeciesData {
    pub name: String,
    #[serde(default)]
    pub studio_retired: bool,
    /// Authored display label, independent of the stable species identifier.
    #[serde(default)]
    pub display: Option<String>,
    /// Native cry sample selected for an authored species.
    #[serde(default)]
    pub cry: Option<String>,
    #[serde(default)]
    pub front_sprite: Option<String>,
    #[serde(default)]
    pub back_sprite: Option<String>,
    #[serde(default)]
    pub icon_sprite: Option<String>,
    #[serde(default)]
    pub footprint_sprite: Option<String>,
    pub base_hp: u16,
    pub base_atk: u16,
    pub base_def: u16,
    pub base_speed: u16,
    pub base_spatk: u16,
    pub base_spdef: u16,
    /// `TYPE_*` constant names, in slot order.
    #[serde(default)]
    pub types: Vec<String>,
    pub catch_rate: u8,
    pub exp_yield: u16,
    /// Original itemCommon/itemRare; NONE is represented by None. These are
    /// assigned during battle initialization, never when creating a gift/egg.
    #[serde(default)]
    pub wild_held_items: [Option<String>; 2],
    /// Safari Zone flee rate (species_info.h safariZoneFleeRate); a
    /// nonzero value scales the bounce-escape chance in Safari battles.
    #[serde(default)]
    pub flee_rate: u8,
    /// effortYield per faint (species_info.h evYield_* 2-bit fields):
    /// [HP, Atk, Def, Spe, SpA, SpD] — every exp receiver earns the full
    /// yield (pokemon.c MonGainEVs).
    #[serde(default)]
    pub ev_yield: [u8; 6],
    /// Two ability slots from species_info.h ("NONE" = empty).
    #[serde(default)]
    pub abilities: Vec<String>,
    /// Gender byte: 255 = genderless, else female-per-255 ratio.
    #[serde(default = "default_genderless")]
    pub gender_ratio: u8,
    /// Base friendship on catch (gBaseStats 0x12; ROM-verified per species,
    /// see tools/compare/extract_base_stats.py). FRLG modal value 70.
    #[serde(default = "default_base_friendship")]
    pub base_friendship: u8,
    /// TM/HM learnability bitfield (tmhm_learnsets.h sTMHMLearnsets):
    /// 64-bit spread as [lo, hi]; bit 0..49 = TM01..TM50, 50..57 =
    /// HM01..HM08. None on legacy data (treated as empty).
    #[serde(default)]
    pub tmhm: Option<[u32; 2]>,
    /// Breeding egg groups (species_info.h .eggGroups, e.g.
    /// BULBASAUR = [MONSTER, GRASS]; UNDISCOVERED = cannot breed).
    #[serde(default = "default_egg_groups")]
    pub egg_groups: [String; 2],
    /// eggCycles: steps-per-cycle for hatching (a freshly produced egg
    /// starts at this count; the counter ticks down per player step).
    #[serde(default = "default_egg_cycles")]
    pub egg_cycles: u16,
}

fn default_egg_groups() -> [String; 2] {
    ["UNDISCOVERED".to_string(), "UNDISCOVERED".to_string()]
}

fn default_egg_cycles() -> u16 {
    120
}

fn default_genderless() -> u8 {
    255
}

fn default_base_friendship() -> u8 {
    70
}

fn default_capture_ball() -> String { "POKE_BALL".into() }

fn default_mon_friendship() -> u8 {
    70
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct MoveData {
    pub name: String,
    /// Player-facing label; the identifier remains the move and save key.
    #[serde(default)]
    pub display_name: Option<String>,
    /// Optional authored summary text; absent preserves the native description.
    #[serde(default)]
    pub description: Option<String>,
    /// Reserved numeric slot for a deleted custom move.
    #[serde(default)]
    pub studio_retired: bool,
    /// Alternate Studio display spelling.
    #[serde(default)]
    pub display: Option<String>,
    pub power: u8,
    /// `TYPE_*` constant name.
    pub move_type: String,
    /// Numeric type id (TYPE_NORMAL = 0 ...).
    pub type_id: u8,
    pub accuracy: u8,
    pub pp: u8,
    /// Battle effect id (e.g. `EFFECT_HIT`, `EFFECT_ATTACK_DOWN`,
    /// `EFFECT_BURN_HIT`, `EFFECT_PARALYZE`).
    #[serde(default)]
    pub effect: String,
    /// Parameterized, non-damaging stat effect authored in Studio.
    #[serde(default)]
    pub stat_change: Option<crate::authored_moves::StatChanges>,
    /// Secondary effect chance (%; 0 = none).
    #[serde(default)]
    pub secondary_effect_chance: u8,
    /// Move priority (QUICK_ATTACK = 1; default 0; lower acts first).
    #[serde(default)]
    pub priority: i8,
    /// PROTECT/DETECT blocks this move (decomp FLAG_PROTECT_AFFECTED);
    /// self-boosts (SWORDS_DANCE etc.) pass through. Old data = true.
    #[serde(default = "default_true")]
    pub protect_affected: bool,
    /// Move targets the user itself (SWORDS_DANCE, RECOVER; MOVE_TARGET_USER).
    #[serde(default)]
    pub target_user: bool,
    /// Contact move (decomp FLAG_MAKES_CONTACT) — contact-ability triggers.
    #[serde(default)]
    pub makes_contact: bool,
    /// Bounceable by MAGIC_COAT (ROM flags bit2; 41 moves).
    #[serde(default)]
    pub magic_coat: bool,
    /// Stealable by SNATCH (ROM flags bit3; 44 moves).
    #[serde(default)]
    pub snatch: bool,
    /// Copyable by MIRROR_MOVE (ROM flags bit4; 269 moves).
    #[serde(default)]
    pub mirror_move: bool,
    /// Eligible for the King's Rock flinch roll on hit (ROM flags bit 5).
    #[serde(default)]
    pub kings_rock: bool,
    /// Raw `.target` bitmask (battle.h MOVE_TARGET_*): 0 selected,
    /// 1 depends, 2 user-or-selected, 4 random, 8 both foes,
    /// 16 user, 32 foes-and-ally, 64 opponents-field.
    #[serde(default)]
    pub target: u8,
}

/// MOVE_TARGET_* bit flags (battle.h:59-66).
pub const TARGET_SELECTED: u8 = 0;
pub const TARGET_USER_OR_SELECTED: u8 = 1 << 1;
pub const TARGET_RANDOM: u8 = 1 << 2;
pub const TARGET_BOTH: u8 = 1 << 3;
pub const TARGET_USER: u8 = 1 << 4;
pub const TARGET_FOES_AND_ALLY: u8 = 1 << 5;

impl StaticSpecies {
    fn to_owned(&self) -> SpeciesData {
        SpeciesData {
            name: self.name.to_string(),
            studio_retired: self.studio_retired,
            display: self.display.map(str::to_string),
            cry: self.cry.map(str::to_string),
            front_sprite: self.front_sprite.map(str::to_string),
            back_sprite: self.back_sprite.map(str::to_string),
            icon_sprite: self.icon_sprite.map(str::to_string),
            footprint_sprite: self.footprint_sprite.map(str::to_string),
            base_hp: self.base_hp,
            base_atk: self.base_atk,
            base_def: self.base_def,
            base_speed: self.base_speed,
            base_spatk: self.base_spatk,
            base_spdef: self.base_spdef,
            types: self.types.iter().map(|s| (*s).to_string()).collect(),
            catch_rate: self.catch_rate,
            exp_yield: self.exp_yield,
            wild_held_items: [
                self.wild_held_items[0].map(str::to_string),
                self.wild_held_items[1].map(str::to_string),
            ],
            flee_rate: self.flee_rate,
            ev_yield: self.ev_yield,
            abilities: self.abilities.iter().map(|s| (*s).to_string()).collect(),
            gender_ratio: self.gender_ratio,
            base_friendship: self.base_friendship,
            tmhm: self.tmhm,
            egg_groups: [
                self.egg_groups[0].to_string(),
                self.egg_groups[1].to_string(),
            ],
            egg_cycles: self.egg_cycles,
        }
    }
}

impl StaticMove {
    fn to_owned(&self) -> MoveData {
        MoveData {
            name: self.name.to_string(),
            display_name: self.display_name.map(str::to_string),
            description: self.description.map(str::to_string),
            studio_retired: self.studio_retired,
            display: self.display.map(str::to_string),
            power: self.power,
            move_type: self.move_type.to_string(),
            type_id: self.type_id,
            accuracy: self.accuracy,
            pp: self.pp,
            effect: self.effect.to_string(),
            stat_change: None,
            secondary_effect_chance: self.secondary_effect_chance,
            priority: self.priority,
            protect_affected: self.protect_affected,
            target_user: self.target_user,
            makes_contact: self.makes_contact,
            magic_coat: self.magic_coat,
            snatch: self.snatch,
            mirror_move: self.mirror_move,
            kings_rock: self.kings_rock,
            target: self.target,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone)]
struct CustomSpeciesCatalog {
    species: std::sync::Arc<Vec<SpeciesData>>,
    species_index: std::sync::Arc<std::collections::HashMap<String, usize>>,
}

#[derive(Clone)]
struct CustomMovesCatalog {
    moves: std::sync::Arc<Vec<MoveData>>,
    move_index: std::sync::Arc<std::collections::HashMap<String, usize>>,
}

enum SpeciesNamesIter<'a> {
    Static(std::slice::Iter<'static, StaticSpecies>),
    Custom(std::slice::Iter<'a, SpeciesData>),
}

impl<'a> Iterator for SpeciesNamesIter<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Static(it) => it.next().map(|s| s.name),
            Self::Custom(it) => it.next().map(|s| s.name.as_str()),
        }
    }
}

/// Full imported dataset (species by name, moves by name, type name -> id).
#[derive(Clone)]
pub struct Pokedex {
    preview_held_items:std::sync::Arc<crate::studio_items::PreviewHeldItems>,
    preview_items:Option<std::sync::Arc<crate::ItemDb>>,
    preview_item_effects:std::sync::Arc<crate::studio_items::PreviewEffects>,
    preview_cries:std::sync::Arc<crate::studio_audio::PreviewCries>,
    preview_abilities:Option<std::sync::Arc<std::collections::BTreeMap<String,crate::studio_abilities::Ability>>>,
    preview_authored_abilities:Option<std::sync::Arc<std::collections::BTreeMap<String,crate::authored_abilities::Ability>>>,
    habitats:std::sync::Arc<crate::dex_habitats::DexHabitats>,
    entries: std::sync::Arc<crate::DexEntries>,
    preview_icons:Option<std::sync::Arc<crate::IconDb>>,
    cry_sources:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    presentations:std::collections::BTreeMap<String,std::sync::Arc<SpeciesPresentation>>,
    growth: std::sync::Arc<crate::growth::Growth>,
    custom_species: Option<CustomSpeciesCatalog>,
    custom_moves: Option<CustomMovesCatalog>,
}

impl Pokedex {
    #[inline]
    fn lazy_static_species(idx: usize) -> Option<&'static SpeciesData> {
        static CACHE: crate::static_catalogs::LazyIdxCache<SpeciesData> =
            crate::static_catalogs::LazyIdxCache::new();
        let row = STATIC_SPECIES.get(idx)?;
        Some(CACHE.get_or_init(idx, || row.to_owned()))
    }

    #[inline]
    fn lazy_static_move(idx: usize) -> Option<&'static MoveData> {
        static CACHE: crate::static_catalogs::LazyIdxCache<MoveData> =
            crate::static_catalogs::LazyIdxCache::new();
        let row = STATIC_MOVES.get(idx)?;
        Some(CACHE.get_or_init(idx, || row.to_owned()))
    }

    fn build_species_index(
        species: &[SpeciesData],
    ) -> std::sync::Arc<std::collections::HashMap<String, usize>> {
        let mut map = std::collections::HashMap::with_capacity(species.len());
        for (i, s) in species.iter().enumerate() {
            map.entry(s.name.clone()).or_insert(i);
        }
        std::sync::Arc::new(map)
    }

    fn build_move_index(
        moves: &[MoveData],
    ) -> std::sync::Arc<std::collections::HashMap<String, usize>> {
        let mut map = std::collections::HashMap::with_capacity(moves.len());
        for (i, m) in moves.iter().enumerate() {
            map.entry(m.name.clone()).or_insert(i);
        }
        std::sync::Arc::new(map)
    }

    fn ensure_custom_species(&mut self) -> &mut CustomSpeciesCatalog {
        self.custom_species.get_or_insert_with(|| {
            let species: Vec<SpeciesData> =
                STATIC_SPECIES.iter().map(StaticSpecies::to_owned).collect();
            let species_index = Self::build_species_index(&species);
            CustomSpeciesCatalog {
                species: std::sync::Arc::new(species),
                species_index,
            }
        })
    }

    fn ensure_custom_moves(&mut self) -> &mut CustomMovesCatalog {
        self.custom_moves.get_or_insert_with(|| {
            let moves: Vec<MoveData> = STATIC_MOVES.iter().map(StaticMove::to_owned).collect();
            let move_index = Self::build_move_index(&moves);
            CustomMovesCatalog {
                moves: std::sync::Arc::new(moves),
                move_index,
            }
        })
    }

    /// The embedded dex, parsed once (the `IconDb::shared` pattern).
    pub fn shared() -> &'static Pokedex {
        static SHARED: std::sync::OnceLock<Pokedex> = std::sync::OnceLock::new();
        SHARED.get_or_init(Pokedex::load_fresh)
    }

    fn load_fresh() -> Self {
        #[cfg(feature = "studio-preview")]
        let custom_species = {
            let mut species: Vec<SpeciesData> =
                STATIC_SPECIES.iter().map(StaticSpecies::to_owned).collect();
            crate::studio_preview_resources::apply_species_art(&mut species);
            let species_index = Self::build_species_index(&species);
            Some(CustomSpeciesCatalog {
                species: std::sync::Arc::new(species),
                species_index,
            })
        };
        #[cfg(not(feature = "studio-preview"))]
        let custom_species = None;
        Self {
            habitats:crate::dex_habitats::DexHabitats::shared(),
            entries: crate::DexEntries::shared().clone(),
            preview_cries:Default::default(),
            preview_abilities:None,
            preview_authored_abilities:None,
            preview_item_effects:empty_item_effects(),
            preview_held_items:empty_held_items(),
            preview_items:None,
            preview_icons:None,
            cry_sources:Default::default(),
            presentations:Default::default(),
            growth: crate::growth::Growth::shared(),
            custom_species,
            custom_moves: None,
        }
    }

    pub fn load() -> Self {
        #[cfg(feature = "studio-preview")]
        {
            return Self::load_fresh();
        }
        #[cfg(not(feature = "studio-preview"))]
        {
            Self::shared().clone()
        }
    }

    pub(crate) fn shares_default_species(&self) -> bool {
        self.custom_species.is_none()
    }

    /// Read `(front_sprite, back_sprite, footprint_sprite)` without materializing `SpeciesData` on heap.
    pub(crate) fn species_sprite_keys(
        &self,
        name: &str,
    ) -> Option<(Option<&str>, Option<&str>, Option<&str>)> {
        if let Some(c) = &self.custom_species {
            let &idx = c.species_index.get(name)?;
            let hit = c.species.get(idx)?;
            if hit.studio_retired {
                return None;
            }
            return Some((
                hit.front_sprite.as_deref(),
                hit.back_sprite.as_deref(),
                hit.footprint_sprite.as_deref(),
            ));
        }
        let pos = STATIC_SPECIES_BY_NAME
            .binary_search_by_key(&name, |&(k, _)| k)
            .ok()?;
        let row = &STATIC_SPECIES[usize::from(STATIC_SPECIES_BY_NAME[pos].1)];
        if row.studio_retired {
            return None;
        }
        Some((row.front_sprite, row.back_sprite, row.footprint_sprite))
    }

    pub fn species_count(&self) -> usize {
        self.custom_species
            .as_ref()
            .map_or(STATIC_SPECIES_COUNT, |c| c.species.len())
    }

    pub fn species(&self, name: &str) -> Option<&SpeciesData> {
        if let Some(c) = &self.custom_species {
            let &idx = c.species_index.get(name)?;
            let hit = c.species.get(idx)?;
            return (!hit.studio_retired).then_some(hit);
        }
        let pos = STATIC_SPECIES_BY_NAME
            .binary_search_by_key(&name, |&(k, _)| k)
            .ok()?;
        let idx = usize::from(STATIC_SPECIES_BY_NAME[pos].1);
        if STATIC_SPECIES[idx].studio_retired {
            return None;
        }
        Self::lazy_static_species(idx)
    }

    /// National index (position in the species table; the NONE dummy sits
    /// at 0, so BULBASAUR is 1 — matching the official numbering).
    pub fn habitats(&self)->&crate::dex_habitats::DexHabitats{&self.habitats}
    pub fn habitat_snapshot(&self)->std::sync::Arc<crate::dex_habitats::DexHabitats>{self.habitats.clone()}
    pub fn set_species_habitat(&mut self,name:&str,category:usize)->Result<(),String>{
        if self.species(name).is_none(){return Err(format!("Unknown species: {name}"));}
        if category>=9{return Err("Unknown habitat".into());}
        std::sync::Arc::make_mut(&mut self.habitats).assign(name,category)
    }
    pub fn preview_items(&self)->Option<std::sync::Arc<crate::ItemDb>>{self.preview_items.clone()}
    pub fn preview_item_effects(&self)->std::sync::Arc<crate::studio_items::PreviewEffects>{self.preview_item_effects.clone()}
    pub fn set_preview_items(&mut self, items:crate::ItemDb){self.preview_items=Some(std::sync::Arc::new(items));}
    pub fn items(&self)->&crate::ItemDb{self.preview_items.as_deref().unwrap_or_else(||crate::ItemDb::shared())}
    fn held_behavior_overrides(&self)->std::sync::Arc<std::collections::BTreeMap<String,String>> {
        match &self.preview_items {
            None => empty_held_behaviors(),
            Some(items) => {
                let map: std::collections::BTreeMap<String, String> = items
                    .iter()
                    .filter_map(|item| {
                        item.behavior
                            .as_ref()
                            .filter(|name| *name != &item.name)
                            .map(|name| (item.name.clone(), name.clone()))
                    })
                    .collect();
                if map.is_empty() {
                    empty_held_behaviors()
                } else {
                    std::sync::Arc::new(map)
                }
            }
        }
    }
    pub fn set_preview_held_items(&mut self,raw:&str)->Result<(),String>{
        self.preview_held_items=std::sync::Arc::new(crate::studio_items::parse_preview_held(raw,self)?);Ok(())
    }
    pub fn set_preview_item_effects(&mut self, raw:&str)->Result<(),String>{
        self.preview_item_effects=std::sync::Arc::new(crate::studio_items::parse_preview_effects(raw,self)?);Ok(())
    }
    pub fn item_effect(&self,name:&str)->Option<&crate::studio_items::Effect>{
        match self.preview_item_effects.get(name){Some(rule)=>rule.as_ref(),None=>crate::studio_items::effect(name)}
    }
    pub fn set_preview_abilities(&mut self,raw:&str)->Result<(),String>{
        let values:std::collections::BTreeMap<String,serde_json::Value>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if values.len()>128{return Err("特性草稿最多128项".into());}
        let mut rules=std::collections::BTreeMap::new();let mut triggers=std::collections::BTreeMap::new();
        for (id,value) in values {
            match (value.get("rules").is_some(),value.get("on_entry").is_some()) {
                (true,false)=>{rules.insert(id,value);},
                (false,true)=>{triggers.insert(id,value);},
                _=>return Err(format!("特性草稿需要唯一 rules 或 on_entry 格式：{id}")),
            }
        }
        let rules=crate::studio_abilities::parse_overrides(&serde_json::to_string(&rules).map_err(|e|e.to_string())?,self)?;
        let triggers=crate::authored_abilities::parse_overrides(&serde_json::to_string(&triggers).map_err(|e|e.to_string())?)?;
        self.preview_abilities=Some(std::sync::Arc::new(rules));
        self.preview_authored_abilities=Some(std::sync::Arc::new(triggers));Ok(())
    }
    pub fn has_preview_ability(&self,id:&str)->bool{
        self.preview_abilities.as_ref().is_some_and(|a|a.contains_key(id))||self.preview_authored_abilities.as_ref().is_some_and(|a|a.contains_key(id))
    }
    pub fn preview_species_names(&self)->Vec<String>{self.presentations.keys().cloned().collect()}
    pub fn species_label<'a>(&'a self,name:&'a str)->&'a str{self.presentations.get(name).and_then(|p|p.display_name.as_deref()).unwrap_or_else(||species_display_name(name))}

    /// Original National number for an imported statistics record (including
    /// NONE at 0). Hoenn's imported vector uses native order, not National
    /// order. Egg, old Unown placeholders and graphics forms have no imported
    /// statistics record, so this method does not promote them to normal mons.
    pub fn national_no(&self, name: &str) -> Option<u16> {
        // Retired authored records keep their reserved numeric identity.
        let idx = if let Some(c) = &self.custom_species {
            *c.species_index.get(name)?
        } else {
            let pos = STATIC_SPECIES_BY_NAME
                .binary_search_by_key(&name, |&(k, _)| k)
                .ok()?;
            usize::from(STATIC_SPECIES_BY_NAME[pos].1)
        };
        match species_numbers::native_species_id(name) {
            Some(id) => species_numbers::native_to_national(id),
            None => u16::try_from(idx).ok(),
        }
    }

    /// Original SPECIES_* constant, including Egg/old Unown/graphics forms.
    /// A successful constant lookup alone does not imply imported statistics.
    pub fn native_species_id(&self, name: &str) -> Option<u16> {
        species_numbers::native_species_id(name)
    }

    /// Original native constant label, without the SPECIES_ prefix.
    pub fn native_species_name(&self, species: u16) -> Option<&'static str> {
        species_numbers::native_species_name(species)
    }

    /// Statistics species by National number. Rejects old Unown placeholder
    /// indices as well as Egg/forms, which have no imported normal mon stats.
    pub fn national_species_name(&self, national: u16) -> Option<&'static str> {
        let name = species_numbers::national_species_name(national)?;
        self.species(name)?;
        Some(name)
    }

    /// CanMonLearnTMHM (pokemon.c:5722): the species' 64-bit learnset
    /// bitfield checked against the machine for `move`.
    pub fn can_learn_tmhm(&self, species: &str, mv: &str) -> bool {
        let Some(bit) = STATIC_TMHM_MOVES.iter().position(|&m| m == mv) else {
            return false;
        };
        let tmhm = if let Some(c) = &self.custom_species {
            c.species_index
                .get(species)
                .and_then(|&idx| c.species.get(idx))
                .filter(|s| !s.studio_retired)
                .and_then(|s| s.tmhm)
        } else {
            STATIC_SPECIES_BY_NAME
                .binary_search_by_key(&species, |&(k, _)| k)
                .ok()
                .map(|p| usize::from(STATIC_SPECIES_BY_NAME[p].1))
                .filter(|&idx| !STATIC_SPECIES[idx].studio_retired)
                .and_then(|idx| STATIC_SPECIES[idx].tmhm)
        };
        match tmhm {
            Some([lo, hi]) => {
                if bit < 32 {
                    lo >> bit & 1 == 1
                } else {
                    hi >> (bit - 32) & 1 == 1
                }
            }
            None => false,
        }
    }

    /// Every species name in table order (including the NONE dummy at 0).
    pub fn species_names(&self) -> Vec<String> {
        self.species_names_iter().map(str::to_string).collect()
    }

    /// Zero-allocation iterator over every species name in table order (including NONE at 0).
    pub fn species_names_iter(&self) -> impl Iterator<Item = &str> {
        match &self.custom_species {
            Some(c) => SpeciesNamesIter::Custom(c.species.iter()),
            None => SpeciesNamesIter::Static(STATIC_SPECIES.iter()),
        }
    }

    /// Apply owned preview records without changing shared data or existing ids.
    pub fn apply_move_overrides(&mut self, records: impl IntoIterator<Item=MoveData>) {
        let cat = self.ensure_custom_moves();
        let moves = std::sync::Arc::make_mut(&mut cat.moves);
        for record in records {
            if let Some(slot)=moves.iter_mut().find(|m|m.name==record.name){*slot=record;}
            else{moves.push(record);}
        }
        cat.move_index = Self::build_move_index(moves);
    }

    pub fn set_preview_graphics(&mut self,sources:std::collections::BTreeMap<String,String>,images:std::sync::Arc<crate::studio_graphics::PreviewSprites>){
        self.preview_icons=Some(std::sync::Arc::new(crate::IconDb::with_preview(self,sources,images)));
    }
    /// Owned cry aliases leave the shared rendered audio table unchanged.
    pub fn set_species_cry_source(&mut self,name:&str,source:&str)->Result<(),String>{
        if self.species(name).is_none(){return Err(format!("Unknown species: {name}"));}
        if self.preview_cries.clip(source).is_none(){return Err(format!("Unknown cry source: {source}"));}
        std::sync::Arc::make_mut(&mut self.cry_sources).insert(name.into(),source.into());Ok(())
    }
    pub fn set_preview_cries(&mut self,raw:&str)->Result<(),String>{
        let catalog=crate::studio_audio::PreviewCries::from_json(raw)?;
        for source in self.cry_sources.values(){if catalog.clip(source).is_none(){return Err(format!("Missing bound cry source: {source}"));}}
        self.preview_cries=std::sync::Arc::new(catalog);Ok(())
    }
    pub fn preview_cries(&self)->std::sync::Arc<crate::studio_audio::PreviewCries>{self.preview_cries.clone()}
    #[inline]
    pub fn preview_cries_ref(&self)->&std::sync::Arc<crate::studio_audio::PreviewCries>{&self.preview_cries}
    pub fn cry_clip(&self,name:&str)->Option<crate::cries::CryView<'_>>{self.preview_cries.clip(self.cry_source(name))}
    pub fn cry_sources(&self)->std::sync::Arc<std::collections::BTreeMap<String,String>>{self.cry_sources.clone()}
    #[inline]
    pub fn cry_sources_ref(&self)->&std::sync::Arc<std::collections::BTreeMap<String,String>>{&self.cry_sources}
    pub fn cry_source<'a>(&'a self,name:&'a str)->&'a str{self.cry_sources.get(name).map(String::as_str).unwrap_or(name)}
    pub fn preview_icons(&self)->Option<std::sync::Arc<crate::IconDb>>{self.preview_icons.clone()}
    pub fn set_preview_dex_entries(&mut self,entries:Vec<(String,crate::DexEntryText)>)->Result<(),String>{
        for (name,_) in &entries{if self.species(name).is_none(){return Err(format!("Unknown species: {name}"));}}
        std::sync::Arc::make_mut(&mut self.entries).apply_overrides(entries);
        Ok(())
    }
    pub fn species_weight(&self, species: &str) -> u16 {
        self.entries.get(species).map_or(0, |entry| entry.weight)
    }

    pub fn preview_dex_entries(&self) -> Option<std::sync::Arc<crate::DexEntries>> {
        (!std::sync::Arc::ptr_eq(&self.entries, crate::DexEntries::shared())).then(|| self.entries.clone())
    }
    pub fn preview_icons_ref(&self)->Option<&crate::IconDb>{self.preview_icons.as_deref()}

    /// Runtime presentation belongs to this catalog and is never serialized into a save.
    pub fn set_species_display_name(&mut self,name:&str,label:Option<String>)->Result<(),String>{
        let species=self.species(name).ok_or_else(||format!("Unknown species: {name}"))?;
        if label.as_ref().is_some_and(|s|s.is_empty()||s.chars().count()>10||s.trim()!=s){return Err("Invalid species display name".into());}
        self.presentations.insert(name.into(),std::sync::Arc::new(SpeciesPresentation{species:name.into(),display_name:label,gender_ratio:species.gender_ratio}));Ok(())
    }

    /// Growth follows this catalog's species; native instances share immutable defaults.
    pub fn growth(&self) -> std::sync::Arc<crate::growth::Growth> { self.growth.clone() }

    /// Install validated, owned species definitions without renumbering existing entries.
    /// Detach growth on first modification so other games and previews keep their data.
    pub fn apply_species_overrides(&mut self, records: impl IntoIterator<Item=(SpeciesData,crate::growth::SpeciesGrowth)>) {
        for (mut species,growth) in records {
            let mut bits=[0u32;2];
            for &machine in &growth.machines {if (1..=58).contains(&machine){let bit=usize::from(machine-1);bits[bit/32]|=1u32<<(bit%32);}}
            species.tmhm=Some(bits);
            let display_name=self.presentations.get(&species.name).map(|p|p.display_name.clone()).unwrap_or_else(||crate::studio_species::display_name(&species.name).map(str::to_string));
            self.presentations.insert(species.name.clone(),std::sync::Arc::new(SpeciesPresentation{species:species.name.clone(),display_name,gender_ratio:species.gender_ratio}));
            std::sync::Arc::make_mut(&mut self.growth).apply_species(species.name.clone(),growth);
            let cat = self.ensure_custom_species();
            let species_vec = std::sync::Arc::make_mut(&mut cat.species);
            if let Some(slot)=species_vec.iter_mut().find(|s|s.name==species.name){*slot=species;}
            else{species_vec.push(species);}
        }
        if let Some(cat) = &mut self.custom_species {
            cat.species_index = Self::build_species_index(&cat.species);
        }
    }

    pub fn move_(&self, name: &str) -> Option<&MoveData> {
        if let Some(c) = &self.custom_moves {
            let &idx = c.move_index.get(name)?;
            let hit = c.moves.get(idx)?;
            return (!hit.studio_retired).then_some(hit);
        }
        let pos = STATIC_MOVES_BY_NAME
            .binary_search_by_key(&name, |&(k, _)| k)
            .ok()?;
        let idx = usize::from(STATIC_MOVES_BY_NAME[pos].1);
        if STATIC_MOVES[idx].studio_retired {
            return None;
        }
        Self::lazy_static_move(idx)
    }

    fn move_at_slot(&self, id: usize) -> Option<&MoveData> {
        if let Some(c) = &self.custom_moves {
            return c.moves.get(id);
        }
        Self::lazy_static_move(id)
    }

    /// All known moves (METRONOME picker).
    pub fn all_moves(&self) -> impl Iterator<Item = &MoveData> {
        let n = self.moves_count() as usize;
        (0..n).filter_map(move |i| self.move_at_slot(i))
    }

    /// `MOVES_COUNT`: the table's length, NONE dummy included — the bound
    /// `Cmd_metronome` re-rolls against (`battle_script_commands.c:7526`).
    pub fn moves_count(&self) -> u32 {
        self.custom_moves
            .as_ref()
            .map_or(STATIC_MOVES_COUNT, |c| c.moves.len()) as u32
    }

    /// O(1) lookup of a move's index in the `moves` table (including retired rows).
    #[inline]
    pub(crate) fn move_table_position(&self, name: &str) -> Option<usize> {
        if let Some(c) = &self.custom_moves {
            return c.move_index.get(name).copied();
        }
        STATIC_MOVES_BY_NAME
            .binary_search_by_key(&name, |&(k, _)| k)
            .ok()
            .map(|p| usize::from(STATIC_MOVES_BY_NAME[p].1))
    }

    /// A move by its numeric id, which is the table index (`MOVE_POUND` = 1).
    pub fn move_by_id(&self, id: u32) -> Option<&MoveData> {
        let idx = id as usize;
        if let Some(c) = &self.custom_moves {
            return c.moves.get(idx).filter(|m| !m.studio_retired);
        }
        if STATIC_MOVES.get(idx)?.studio_retired {
            return None;
        }
        Self::lazy_static_move(idx)
    }

    /// Numeric id of a `TYPE_*` name (None if unknown).
    pub fn type_id(&self, type_name: &str) -> Option<u8> {
        STATIC_TYPES
            .binary_search_by_key(&type_name, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_TYPES[i].1)
    }

    /// Reverse lookup: numeric id -> `TYPE_*` name (None if unknown).
    pub fn type_name(&self, id: u8) -> Option<&str> {
        STATIC_TYPES
            .iter()
            .find(|&&(_, v)| v == id)
            .map(|&(k, _)| k)
    }
}

pub fn species_display_name(species: &str) -> &str {
    if let Some(label)=crate::studio_species::display_name(species) { return label; }
    if let Ok(pos) = STATIC_SPECIES_BY_NAME.binary_search_by_key(&species, |&(k, _)| k) {
        let idx = usize::from(STATIC_SPECIES_BY_NAME[pos].1);
        if !STATIC_SPECIES[idx].studio_retired {
            if let Some(display) = STATIC_SPECIES[idx].display.filter(|s| !s.is_empty()) {
                return display;
            }
        }
    }
    #[cfg(feature = "studio-preview")]
    if let Some(display) = Pokedex::shared().species(species).and_then(|s| s.display.as_deref()).filter(|s| !s.is_empty()) {
        return display;
    }
    match species {
        "NIDORAN_M" => "NIDORAN♂",
        "NIDORAN_F" => "NIDORAN♀",
        "FARFETCHD" => "FARFETCH'D",
        "MR_MIME" => "MR. MIME",
        "HO_OH" => "HO-OH",
        other => other,
    }
}

#[cfg(test)]
#[path = "tests/pokedex_original_species_display_names.rs"]
mod original_species_display_names_001;

/// `GetGenderFromSpeciesAndPersonality` (pokemon.c:2733) against the cached
/// species table — the draw path cannot afford a full `Pokedex::load()`.
pub fn gender_of(species: &str, personality: u32) -> Gender {
    let ratio = gender_ratio(species);
    match ratio {
        0 => Gender::Male,
        254 => Gender::Female,
        255 => Gender::Genderless,
        r if r > (personality & 0xFF) as u8 => Gender::Female,
        _ => Gender::Male,
    }
}

/// The species' `genderRatio` (O(log N) ROM binary search, zero heap).
pub fn gender_ratio(species: &str) -> u8 {
    STATIC_SPECIES_BY_NAME
        .binary_search_by_key(&species, |&(k, _)| k)
        .ok()
        .map(|p| STATIC_SPECIES[usize::from(STATIC_SPECIES_BY_NAME[p].1)].gender_ratio)
        .unwrap_or(255)
}

/// `MON_MALE` / `MON_FEMALE` / `MON_GENDERLESS` (include/constants/pokemon.h).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gender {
    Male,
    Female,
    Genderless,
}

/// CalculatePPWithBonus, shared by boarding, healing and item use.
pub fn max_pp_with_bonus(base: u8, ups: u8) -> u8 {
    let base = base as u16;
    (base + (base * 20 * ups.min(3) as u16) / 100) as u8
}

/// A battle-ready Pokémon: species + level + computed stats + moves.
/// The met/OT data a debug or capture path can hand a new mon (the fields
/// the summary's INFO page prints but the engine's own flows never set).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MonRibbons {
    #[serde(default)]
    pub cool_ribbon: u8,
    #[serde(default)]
    pub beauty_ribbon: u8,
    #[serde(default)]
    pub cute_ribbon: u8,
    #[serde(default)]
    pub smart_ribbon: u8,
    #[serde(default)]
    pub tough_ribbon: u8,
    #[serde(default)]
    pub winning_ribbon: bool,
    #[serde(default)]
    pub victory_ribbon: bool,
    #[serde(default)]
    pub artist_ribbon: bool,
    #[serde(default)]
    pub effort_ribbon: bool,
    #[serde(default)]
    pub marine_ribbon: bool,
    #[serde(default)]
    pub land_ribbon: bool,
    #[serde(default)]
    pub sky_ribbon: bool,
    #[serde(default)]
    pub country_ribbon: bool,
    #[serde(default)]
    pub national_ribbon: bool,
    #[serde(default)]
    pub earth_ribbon: bool,
    #[serde(default)]
    pub world_ribbon: bool,
}

impl MonRibbons {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn to_substruct3_bits(&self, champion_ribbon: bool, modern_fateful_encounter: bool) -> u32 {
        (u32::from(self.cool_ribbon & 7))
            | (u32::from(self.beauty_ribbon & 7) << 3)
            | (u32::from(self.cute_ribbon & 7) << 6)
            | (u32::from(self.smart_ribbon & 7) << 9)
            | (u32::from(self.tough_ribbon & 7) << 12)
            | (u32::from(champion_ribbon) << 15)
            | (u32::from(self.winning_ribbon) << 16)
            | (u32::from(self.victory_ribbon) << 17)
            | (u32::from(self.artist_ribbon) << 18)
            | (u32::from(self.effort_ribbon) << 19)
            | (u32::from(self.marine_ribbon) << 20)
            | (u32::from(self.land_ribbon) << 21)
            | (u32::from(self.sky_ribbon) << 22)
            | (u32::from(self.country_ribbon) << 23)
            | (u32::from(self.national_ribbon) << 24)
            | (u32::from(self.earth_ribbon) << 25)
            | (u32::from(self.world_ribbon) << 26)
            | (u32::from(modern_fateful_encounter) << 31)
    }

    pub fn from_substruct3_bits(bits: u32) -> (Self, bool, bool) {
        let ribbons = Self {
            cool_ribbon: (bits & 7) as u8,
            beauty_ribbon: ((bits >> 3) & 7) as u8,
            cute_ribbon: ((bits >> 6) & 7) as u8,
            smart_ribbon: ((bits >> 9) & 7) as u8,
            tough_ribbon: ((bits >> 12) & 7) as u8,
            winning_ribbon: (bits & (1 << 16)) != 0,
            victory_ribbon: (bits & (1 << 17)) != 0,
            artist_ribbon: (bits & (1 << 18)) != 0,
            effort_ribbon: (bits & (1 << 19)) != 0,
            marine_ribbon: (bits & (1 << 20)) != 0,
            land_ribbon: (bits & (1 << 21)) != 0,
            sky_ribbon: (bits & (1 << 22)) != 0,
            country_ribbon: (bits & (1 << 23)) != 0,
            national_ribbon: (bits & (1 << 24)) != 0,
            earth_ribbon: (bits & (1 << 25)) != 0,
            world_ribbon: (bits & (1 << 26)) != 0,
        };
        let champion = (bits & (1 << 15)) != 0;
        let fateful = (bits & (1 << 31)) != 0;
        (ribbons, champion, fateful)
    }
}

#[derive(Debug, Default, Clone)]
pub struct MonMeta {
    pub ot_name: Option<String>,
    pub ot_female: Option<bool>,
    pub met_place: Option<String>,
    pub met_location: Option<u8>,
    pub met_level: Option<u8>,
    pub met_game: Option<u8>,
    pub ot_id: Option<u32>,
    pub personality: Option<u32>,
    pub pokeball: Option<u8>,
    pub markings: Option<u8>,
    pub champion_ribbon: Option<bool>,
    pub ribbons: Option<MonRibbons>,
    pub modern_fateful_encounter: Option<bool>,
    /// The mon's experience (BufferMonSkills' "EXP. POINTS"); None leaves the
    /// level's own band start (what CreateMon hands a fresh mon).
    pub exp: Option<u32>,
    /// Mint an unhatched EGG instead of a live mon.
    pub egg: bool,
    /// The egg's remaining cycles (the species' eggCycles by default).
    pub egg_cycles_left: Option<u16>,
    /// M868: start the mon hurt — the item scene's fixture (the lab battle
    /// never hurts CHARMANDER, so a healing item would have nothing to heal).
    pub hp: Option<u16>,
    pub status: Option<crate::battle::StatusCondition>,
    pub friendship: Option<u8>,
    pub held_item: Option<String>,
}

#[derive(Debug,Clone,PartialEq)]
pub struct SpeciesPresentation {
    pub species:String,
    pub display_name:Option<String>,
    pub gender_ratio:u8,
}

fn empty_held_items() -> std::sync::Arc<crate::studio_items::PreviewHeldItems> {
    static EMPTY: std::sync::OnceLock<std::sync::Arc<crate::studio_items::PreviewHeldItems>> =
        std::sync::OnceLock::new();
    EMPTY.get_or_init(|| std::sync::Arc::new(Default::default())).clone()
}
fn empty_held_behaviors() -> std::sync::Arc<std::collections::BTreeMap<String, String>> {
    static EMPTY: std::sync::OnceLock<std::sync::Arc<std::collections::BTreeMap<String, String>>> =
        std::sync::OnceLock::new();
    EMPTY.get_or_init(|| std::sync::Arc::new(Default::default())).clone()
}
fn empty_item_effects() -> std::sync::Arc<crate::studio_items::PreviewEffects> {
    static EMPTY: std::sync::OnceLock<std::sync::Arc<crate::studio_items::PreviewEffects>> =
        std::sync::OnceLock::new();
    EMPTY.get_or_init(|| std::sync::Arc::new(Default::default())).clone()
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mon {
    #[serde(skip, default = "empty_held_items")]
    pub preview_held_items:std::sync::Arc<crate::studio_items::PreviewHeldItems>,
    #[serde(skip, default = "empty_held_behaviors")]
    pub preview_held_behaviors:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    #[serde(skip, default = "empty_item_effects")]
    pub preview_item_effects:std::sync::Arc<crate::studio_items::PreviewEffects>,
    #[serde(skip)]
    pub preview_abilities:Option<std::sync::Arc<std::collections::BTreeMap<String,crate::studio_abilities::Ability>>>,
    #[serde(skip)]
    pub preview_authored_abilities:Option<std::sync::Arc<std::collections::BTreeMap<String,crate::authored_abilities::Ability>>>,
    #[serde(skip)]
    pub presentation:Option<std::sync::Arc<SpeciesPresentation>>,
    #[serde(skip)]
    pub enigma_berry:Option<std::sync::Arc<crate::enigma_berry::EnigmaBerry>>,
    pub species: String,
    pub level: u8,
    pub max_hp: u16,
    pub hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
    pub sp_atk: u16,
    pub sp_def: u16,
    /// Type ids in slot order (1 or 2 entries).
    pub type_ids: Vec<u8>,
    /// Known moves: (name, remaining PP).
    pub moves: Vec<(String, u8)>,
    /// Persisting status condition (None by default; carried out of battle).
    pub status: Option<crate::battle::StatusCondition>,
    /// Total accumulated experience points.
    pub exp: u32,
    /// Moves this mon knew at some point but forgot (move relearner fodder).
    #[serde(default)]
    pub known_moves: Vec<String>,
    /// Shiny (FRLG: GET_SHINY_VALUE(otId, personality) < 8 → 1/8192).
    /// Old saves without the field load as false.
    #[serde(default)]
    pub shiny: bool,
    /// Raw MON_DATA_MARKINGS byte. The PC editor uses its four low bits;
    /// save/clone preserve the complete byte, including imported high bits.
    #[serde(default)]
    pub markings: u8,
    /// Raw MON_DATA_POKERUS byte. FireRed retains received data but its
    /// random infection, time update and spread functions are empty stubs.
    #[serde(default)]
    pub pokerus: u8,
    /// Active ability (first non-NONE slot; "NONE" when absent). Old saves
    /// without the field load as None.
    #[serde(default)]
    pub ability: Option<String>,
    /// Mon gender: None = genderless, Some(true) = female. Derived from the
    /// species ratio at build time (simplified: >=50% female => female).
    #[serde(default)]
    pub female: Option<bool>,
    /// Held item (hold-items simplified: only auto-berries are wired).
    #[serde(default)]
    pub held_item: Option<String>,
    /// Original MON_DATA_POKEBALL item ID (1..12 for the twelve Gen III balls).
    /// Legacy JSON omitted it; those mons retain the historical Poké Ball.
    #[serde(default = "default_mon_pokeball", skip_serializing_if = "is_default_mon_pokeball")]
    pub pokeball: u8,
    /// The Champion Ribbon (`MON_DATA_CHAMPION_RIBBON`): every healthy party
    /// mon gets one the moment the player enters the Hall of Fame
    /// (`EnterHallOfFame`, src/post_battle_event_funcs.c:33-52). Old saves
    /// without the field load as false.
    #[serde(default)]
    pub champion_ribbon: bool,
    /// Additional Gen III ribbons (`PokemonSubstruct3`, `include/pokemon.h:59-76`).
    #[serde(default, skip_serializing_if = "MonRibbons::is_empty")]
    pub ribbons: MonRibbons,
    /// Friendship 0..255 (BattleMon 0x2B). Starts at the species base;
    /// +5/+3/+2 per level-up, -1 per faint. Old saves without the field
    /// load as 70 — the FRLG modal base.
    #[serde(default = "default_mon_friendship")]
    pub friendship: u8,
    /// Individual values 0..31 per stat ([HP, Atk, Def, Spe, SpA, SpD]).
    /// Factored into every stat recompute (level-up/evolution). Old saves
    /// without the field load as all-zero, matching their stored stats.
    #[serde(default)]
    pub ivs: [u8; 6],
    /// Trained by another trainer (decomp IsTradedMon: OT id/name differ
    /// from the player's): exp gains get the ×1.5 traded boost. Only the
    /// in-game trade receives set this. Old saves load as false.
    #[serde(default)]
    pub traded: bool,
    /// Personality word (decomp MON_DATA_PERSONALITY): drives the nature
    /// (`personality % 25`), the Wurmple split (`(personality >> 16) % 10
    /// <= 4` → Silcoon, else Cascoon), the ability slot and the shiny
    /// check. Wild/roamer/gift mons roll a true 32-bit word from the rng
    /// (`apply_personality`); constructor builds keep the deterministic
    /// IV mix so scripted tests stay reproducible.
    #[serde(default)]
    pub personality: u32,
    /// Original-trainer word (decomp MON_DATA_OT_ID): pairs with the
    /// personality in the shiny check (GET_SHINY_VALUE < SHINY_ODDS).
    /// 0 on constructor builds (shiny check inert there). Old saves load
    /// as 0.
    #[serde(default)]
    pub ot_id: u32,
    /// Original trainer's name (decomp MON_DATA_OT_NAME): the summary's OT
    /// row and nothing else reads it. Empty on constructor builds — the
    /// engine has no naming flow for it yet, so the debug harness supplies it
    /// (docs/regression-m453).
    #[serde(default)]
    pub ot_name: String,
    /// Known original trainer gender; absent in older saves.
    #[serde(default)]
    pub ot_female: Option<bool>,
    /// Nickname (decomp MON_DATA_NICKNAME): the game prints it instead of the
    /// species name everywhere a mon is named (`GetMonNickname`). Empty means
    /// "call it by its species name" — old saves load as empty, and the
    /// constructor builds leave it that way.
    #[serde(default)]
    pub nickname: String,
    /// MON_DATA_LANGUAGE. Old saves belong to the English game (2).
    #[serde(default = "default_mon_language")]
    pub language: u8,
    /// MON_DATA_MODERN_FATEFUL_ENCOUNTER, set by CreateEventMon.
    #[serde(default)]
    pub modern_fateful_encounter: bool,
    /// MON_DATA_MET_GAME. Legacy saves belong to this FireRed runtime.
    #[serde(default = "default_mon_met_game")]
    pub met_game: u8,
    /// Raw MON_DATA_MET_LOCATION when known; legacy readable labels remain.
    #[serde(default)]
    pub met_location: Option<u8>,
    /// Explicit original bad-egg marker; no GBA checksum inference from JSON.
    #[serde(default)]
    pub is_bad_egg: bool,
    /// Where the mon was met (decomp MON_DATA_MET_LOCATION) — the summary's
    /// trainer memo prints it as a place name plus the level met
    /// (MON_DATA_MET_LEVEL). Empty/0 on constructor builds.
    #[serde(default)]
    pub met_place: String,
    #[serde(default)]
    pub met_level: u8,
    /// Item identity of the capture ball. Old saves default to a Poke Ball.
    #[serde(default = "default_capture_ball")]
    pub capture_ball: String,
    /// Contest BEAUTY 0..255 (decomp MON_DATA_BEAUTY). FRLG has no contests
    /// so nothing raises it — Feebas needs 170 to become Milotic, kept for
    /// table completeness (GetEvolutionTargetSpecies EVO_BEAUTY).
    #[serde(default)]
    pub beauty: u8,
    #[serde(default)]
    pub cool: u8,
    #[serde(default)]
    pub cute: u8,
    #[serde(default)]
    pub smart: u8,
    #[serde(default)]
    pub tough: u8,
    #[serde(default)]
    pub sheen: u8,
    /// The mon is a Day-Care egg (MON_DATA_IS_EGG): hatches after the
    /// species' eggCycles counter ticks down. Old saves load as false.
    #[serde(default)]
    pub is_egg: bool,
    /// Hatching counter for eggs — remaining tick cycles (initialized
    /// from the species' eggCycles).
    #[serde(default)]
    pub egg_steps: u16,
    /// Effort values 0..255 per stat ([HP, Atk, Def, Spe, SpA, SpD]),
    /// total capped at 510 (MAX_PER_STAT_EVS / MAX_TOTAL_EVS). Factored
    /// into every stat recompute as EV/4. Old saves load as all-zero.
    #[serde(default)]
    pub evs: [u8; 6],
    /// PP-Up count per move slot 0..3 (decomp MON_DATA_PP_BONUSES packs
    /// these as 2-bit fields; PP_MAX fills a slot to 3). Max PP for a slot
    /// is `base + base * 20 * ups / 100` (CalculatePPWithBonus,
    /// src/pokemon.c:3898). Old saves load as all-zero.
    #[serde(default)]
    pub pp_ups: [u8; 4],
    /// Nature index 0..24 (decomp MON_DATA_PERSONALITY % 25; table
    /// sNatureStatTable). 0 = HARDY (neutral). Derived from the personality
    /// at build time; old saves load as HARDY.
    #[serde(default)]
    pub nature: u8,
    /// Raw MON_DATA_MAIL reference, independent of legacy inline words.
    /// None means a legacy save did not retain this identity; Some(0xFF)
    /// explicitly means native no-mail. Other raw bytes are preserved even
    /// when out of bank range, so the owner can report invalid references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_id: Option<u8>,
    /// Unresolved legacy inline mail, retained without guessing sender,
    /// trainer ID, native Easy Chat IDs or a bank slot. It may coexist with
    /// a known native reference and is never implicitly erased on load/save.
    #[serde(default)]
    pub mail: Option<MonMail>,
}

/// Legacy text-only mail. Spelling cannot recover sender identity or
/// distinguish duplicate native Easy Chat words. Preserve every position,
/// including empty/unknown strings and excess legacy entries, until an
/// explicit migration can account for them.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct MonMail(Box<MonMailData>);

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct MonMailData {
    pub words: Vec<String>,
    /// Identity retained by explicit editor selections. None at a position
    /// means its legacy spelling has not been resolved; never infer an ID
    /// from text because native Easy Chat includes duplicate spellings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_word_hints: Option<[Option<u16>; 9]>,
    #[serde(default)]
    pub author: Option<String>,
}

impl std::ops::Deref for MonMail {
    type Target = MonMailData;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for MonMail {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl MonMail {
    /// `MAIL_WORDS_COUNT` (include/mail.h:4): nine words, two to a line and
    /// one on the last (`sLayout_5x2`).
    pub const WORDS: usize = 9;

    /// Retain unresolved legacy content verbatim. The native writer validates
    /// its own nine-ID shape; this constructor must not discard legacy extras.
    pub fn new(words: Vec<String>) -> Self {
        Self(Box::new(MonMailData { words, native_word_hints: None, author: None }))
    }

    pub fn from_parts(
        words: Vec<String>,
        native_word_hints: Option<[Option<u16>; 9]>,
        author: Option<String>,
    ) -> Self {
        Self(Box::new(MonMailData {
            words,
            native_word_hints,
            author,
        }))
    }
}

fn default_mon_language() -> u8 { 2 }

#[cfg(test)]
#[path = "tests/pokedex_storage_roundtrip_mon_ball_tests.rs"]
mod storage_roundtrip_mon_ball_tests;
fn default_mon_met_game() -> u8 { crate::summary_egg::VERSION_FIRE_RED }
fn default_mon_pokeball() -> u8 { 4 }
fn is_default_mon_pokeball(value: &u8) -> bool { *value == default_mon_pokeball() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiveMoveError {
    AlreadyKnown,
    Full,
}

impl Mon {
    /// CheckPartyPokerus(mon, 0): the low nibble distinguishes active PKRS.
    pub fn pokerus_active(&self) -> bool {
        self.pokerus & 0x0f != 0
    }

    /// CheckPartyHasHadPokerus(mon, 0): active and cured data both qualify.
    pub fn had_pokerus(&self) -> bool {
        self.pokerus != 0
    }

    /// The mon's gender as the game derives it (`GetGenderFromSpeciesAndPersonality`,
    /// pokemon.c:2733): the species' gender ratio picks the fixed cases
    /// (MON_MALE 0 / MON_FEMALE 254 / MON_GENDERLESS 255) and otherwise the
    /// personality's low byte decides.
    pub fn gender(&self) -> Gender {
        if let Some(p)=self.presentation.as_ref().filter(|p|p.species==self.species){
            return match p.gender_ratio{0=>Gender::Male,254=>Gender::Female,255=>Gender::Genderless,r if r>(self.personality&0xff) as u8=>Gender::Female,_=>Gender::Male};
        }
        gender_of(&self.species, self.personality)
    }

    pub fn is_opposite_gender(&self, other: &Self) -> bool {
        matches!((self.gender(), other.gender()),
            (Gender::Male, Gender::Female) | (Gender::Female, Gender::Male))
    }

    /// MON_DATA_NICKNAME: bad and normal eggs override the stored nickname
    /// before the language branch. CreateEgg's raw Japanese name is retained
    /// in the save, while the English game prints EGG (or Bad EGG).
    pub fn display_name(&self) -> &str {
        if self.is_bad_egg {
            "Bad EGG"
        } else if self.is_egg {
            "EGG"
        } else if self.nickname.is_empty() {
            if let Some(p)=self.presentation.as_ref().filter(|p|p.species==self.species) {
                return p.display_name.as_deref().unwrap_or_else(|| species_display_name(&self.species));
            }
            species_display_name(&self.species)
        } else {
            &self.nickname
        }
    }

    /// SUMMARY explicitly forces its screen's isEgg when isBadEgg is set.
    /// This does not replace the raw MON_DATA_IS_EGG branch used by party.
    pub fn summary_is_egg(&self) -> bool {
        self.is_egg || self.is_bad_egg
    }

    /// MON_DATA_SPECIES (pokemon.c:3083): Bad Egg masks the stored species,
    /// while an ordinary Egg still returns its underlying species here.
    pub fn species_data(&self) -> &str {
        if self.is_bad_egg { "EGG" } else { &self.species }
    }

    /// MON_DATA_SPECIES_OR_EGG preserves SPECIES_NONE, otherwise egg or bad
    /// flags select the generic egg icon instead of the underlying species.
    pub fn species_or_egg(&self) -> &str {
        if !self.species.is_empty() && self.species != "NONE" && self.summary_is_egg() {
            "EGG"
        } else { &self.species }
    }

    /// [`Self::gender`] against an already-loaded table (kept for callers
    /// that hold a `Pokedex`).
    pub fn gender_with(&self, dex: &Pokedex) -> Gender {
        let ratio = dex.species(&self.species).map(|s| s.gender_ratio).unwrap_or(255);
        match ratio {
            0 => Gender::Male,
            254 => Gender::Female,
            255 => Gender::Genderless,
            r if r > (self.personality & 0xFF) as u8 => Gender::Female,
            _ => Gender::Male,
        }
    }

    /// Resolve an item's authored behavior without changing its saved identity.
    pub fn held_behavior(&self)->Option<&str> {
        let name=self.held_item.as_deref()?;
        if name == "ENIGMA_BERRY" {
            if let Some(effect) = self.enigma_berry.as_deref().and_then(|e| e.canonical_hold_behavior()) {
                return Some(effect);
            }
        }
        Some(self.preview_held_behaviors.get(name).map(String::as_str).unwrap_or_else(||crate::ItemDb::shared().behavior_name(name)))
    }

    pub fn bind_enigma_berry(&mut self, berry: Option<std::sync::Arc<crate::enigma_berry::EnigmaBerry>>) {
        self.enigma_berry = berry;
    }

    pub fn held_enigma_param(&self) -> Option<u8> {
        if self.held_item.as_deref() != Some("ENIGMA_BERRY") {
            return None;
        }
        self.enigma_berry
            .as_deref()
            .filter(|e| e.is_valid())
            .map(|e| e.hold_effect_param)
    }

    pub fn held_display_name(&self, db: &crate::ItemDb) -> String {
        let Some(name) = self.held_item.as_deref() else {
            return String::new();
        };
        if name == "ENIGMA_BERRY" {
            if let Some(e) = self.enigma_berry.as_deref().filter(|e| e.is_valid()) {
                return e.display_name();
            }
        }
        db.display_name(name)
    }

    /// Build a wild-style mon (EV 0, IV 0 unless `ivs` given) with moves.
    pub fn new(dex: &Pokedex, species: &str, level: u8, moves: &[&str]) -> Self {
        Self::new_with_ivs(dex, species, level, moves, [0; 6])
    }

    /// Build a mon with explicit IVs (stats via the Gen III formula).
    #[inline(never)]
    pub fn new_with_ivs(
        dex: &Pokedex,
        species: &str,
        level: u8,
        moves: &[&str],
        ivs: [u8; 6],
    ) -> Self {
        let s = dex
            .species(species)
            .unwrap_or_else(|| panic!("species {species} not in pokedex"));
        // FRLG version forme (pokemon.c GetDeoxysStat, battle-only): the
        // species table stores the NORMAL forme, but FRLG fights use the
        // ATTACK forme base stats 50/180/20/150/180/20.
        let (bs_hp, bs_atk, bs_def, bs_spe, bs_spa, bs_spd) = if s.name == "DEOXYS" {
            (50, 180, 20, 150, 180, 20)
        } else {
            (
                s.base_hp,
                s.base_atk,
                s.base_def,
                s.base_speed,
                s.base_spatk,
                s.base_spdef,
            )
        };
        let (iv_hp, iv_atk, iv_def, iv_spd, iv_spa, iv_spd2) = (
            ivs[0], ivs[1], ivs[2], ivs[3], ivs[4], ivs[5],
        );
        let nature = (Self::personality_from(&ivs) % 25) as u8;
        // Shedinja's max HP is hard-pinned to 1 (CalculateMonStats).
        let max_hp = if s.name == "SHEDINJA" {
            1
        } else {
            crate::growth::stat_hp_full(bs_hp, level, iv_hp, 0)
        };
        Self {
            presentation:dex.presentations.get(species).cloned(),
            enigma_berry:None,
            preview_abilities:dex.preview_abilities.clone(),
            preview_authored_abilities:dex.preview_authored_abilities.clone(),
            preview_item_effects:dex.preview_item_effects.clone(),
            preview_held_items:dex.preview_held_items.clone(),
            preview_held_behaviors:dex.held_behavior_overrides(),
            ot_name: String::new(),
            ot_female: None,
            nickname: String::new(),
            language: 2,
            modern_fateful_encounter: false,
            met_game: default_mon_met_game(),
            pokeball: default_mon_pokeball(),
            met_location: None,
            is_bad_egg: false,
            met_place: String::new(),
            met_level: 0,
            capture_ball: default_capture_ball(),
            champion_ribbon: false,
            ribbons: MonRibbons::default(),
            species: s.name.clone(),
            level,
            max_hp,
            hp: max_hp,
            attack: crate::growth::stat_other_full(bs_atk, level, iv_atk, 0, nature, 0),
            defense: crate::growth::stat_other_full(bs_def, level, iv_def, 0, nature, 1),
            speed: crate::growth::stat_other_full(bs_spe, level, iv_spd, 0, nature, 2),
            sp_atk: crate::growth::stat_other_full(bs_spa, level, iv_spa, 0, nature, 3),
            sp_def: crate::growth::stat_other_full(bs_spd, level, iv_spd2, 0, nature, 4),
            type_ids: s.types.iter().filter_map(|t| dex.type_id(t)).collect(),
            moves: moves
                .iter()
                .map(|&n| (n.to_string(), dex.move_(n).map(|m| m.pp).unwrap_or(0)))
                .collect(),
            status: None,
            pp_ups: [0; 4],
            exp: dex.growth()
                .exp_for_level(&s.name, level),
            known_moves: moves.iter().map(|n| n.to_string()).collect(),
            shiny: false,
            markings: 0,
            pokerus: 0,
            ability: s.abilities.iter().find(|a| a.as_str() != "NONE").cloned(),
            female: if s.gender_ratio == 255 {
                None
            } else {
                Some(s.gender_ratio >= 128)
            },
            held_item: None,
            friendship: s.base_friendship,
            ivs,
            traded: false,
            personality: Self::personality_from(&ivs),
            ot_id: 0,
            is_egg: false,
            egg_steps: 0,
            beauty: 0,
            cool: 0, cute: 0, smart: 0, tough: 0, sheen: 0,
            evs: [0; 6],
            nature,
            mail: None,
            mail_id: Some(crate::native_mail::NO_MAIL),
        }
    }

    /// Construct a `Mon` directly from decoded GBA `.sav` fields without
    /// allocating/discarding dummy moves, abilities, or double stat passes.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_blank_for_sav_decode(
        dex: &Pokedex,
        species: &str,
        level: u8,
        moves: Vec<(String, u8)>,
        ivs: [u8; 6],
        evs: [u8; 6],
        pid: u32,
        alt_ability: bool,
        capture_ball: String,
    ) -> Self {
        let s = dex
            .species(species)
            .unwrap_or_else(|| panic!("species {species} not in pokedex"));
        let known_moves = moves.iter().map(|(n, _)| n.clone()).collect();
        let nature = (pid % 25) as u8;
        let abil_name = if alt_ability {
            s.abilities
                .get(1)
                .filter(|a| a.as_str() != "NONE" && !a.is_empty())
                .or_else(|| s.abilities.first())
        } else {
            s.abilities.first()
        };
        let ability = abil_name
            .filter(|a| a.as_str() != "NONE" && !a.is_empty())
            .cloned();
        let female = match s.gender_ratio {
            0 => Some(false),
            254 => Some(true),
            255 => None,
            r => Some(r > (pid & 0xFF) as u8),
        };
        let mut type_ids = Vec::with_capacity(s.types.len());
        for t in &s.types {
            if let Some(tid) = dex.type_id(t) {
                type_ids.push(tid);
            }
        }
        Self {
            presentation: dex.presentations.get(species).cloned(),
            enigma_berry: None,
            preview_abilities: dex.preview_abilities.clone(),
            preview_authored_abilities: dex.preview_authored_abilities.clone(),
            preview_item_effects: dex.preview_item_effects.clone(),
            preview_held_items: dex.preview_held_items.clone(),
            preview_held_behaviors: dex.held_behavior_overrides(),
            ot_name: String::new(),
            ot_female: None,
            nickname: String::new(),
            language: 2,
            modern_fateful_encounter: false,
            met_game: default_mon_met_game(),
            pokeball: default_mon_pokeball(),
            met_location: None,
            is_bad_egg: false,
            met_place: String::new(),
            met_level: 0,
            capture_ball,
            champion_ribbon: false,
            ribbons: MonRibbons::default(),
            species: s.name.clone(),
            level,
            max_hp: 1,
            hp: 1,
            attack: 1,
            defense: 1,
            speed: 1,
            sp_atk: 1,
            sp_def: 1,
            type_ids,
            moves,
            status: None,
            pp_ups: [0; 4],
            exp: 0,
            known_moves,
            shiny: false,
            markings: 0,
            pokerus: 0,
            ability,
            female,
            held_item: None,
            friendship: s.base_friendship,
            ivs,
            traded: false,
            personality: pid,
            ot_id: 0,
            is_egg: false,
            egg_steps: 0,
            beauty: 0,
            cool: 0,
            cute: 0,
            smart: 0,
            tough: 0,
            sheen: 0,
            evs,
            nature,
            mail: None,
            mail_id: Some(crate::native_mail::NO_MAIL),
        }
    }

    /// Deterministic stand-in for the random personality word: mixed from
    /// the mon's IVs so sibling builds land in different Wurmple buckets
    /// without adding draws to the shared rng stream.
    pub fn personality_from(ivs: &[u8; 6]) -> u32 {
        (ivs[0] as u32)
            ^ (ivs[1] as u32) << 5
            ^ (ivs[2] as u32) << 10
            ^ (ivs[3] as u32) << 15
            ^ (ivs[4] as u32) << 20
            ^ (ivs[5] as u32) << 25
    }

    /// SetMonData(MON_DATA_PERSONALITY) + CalculateMonStats: install a
    /// rolled personality word and re-derive everything it feeds — the
    /// nature (`personality % 25`, sNatureStatTable), the ability slot
    /// (`personality & 1` when the species has a second ability,
    /// pokemon.c:1855), the gender (GetGenderFromSpeciesAndPersonality:
    /// `genderRatio > personality & 0xFF` → female; 0x00 all-male, 0xFE
    /// all-female, 0xFF genderless) and the stats (nature-scaled).
    pub fn apply_personality(&mut self, personality: u32, dex: &Pokedex) {
        self.presentation=dex.presentations.get(&self.species).cloned();
        self.preview_abilities=dex.preview_abilities.clone();
        self.preview_authored_abilities=dex.preview_authored_abilities.clone();
        self.preview_item_effects=dex.preview_item_effects.clone();
        self.preview_held_items=dex.preview_held_items.clone();
        self.preview_held_behaviors=dex.held_behavior_overrides();
        self.personality = personality;
        self.nature = (personality % 25) as u8;
        if let Some(s) = dex.species(&self.species) {
            let usable: Vec<&str> = s
                .abilities
                .iter()
                .map(|a| a.as_str())
                .filter(|a| *a != "NONE")
                .collect();
            self.ability = match usable.as_slice() {
                [] => None,
                [only] => Some((*only).to_string()),
                _ => Some(usable[(personality & 1) as usize].to_string()),
            };
            self.female = match s.gender_ratio {
                255 => None,
                254 => Some(true),
                0 => Some(false),
                r => Some((personality & 0xFF) < r as u32),
            };
        }
        dex.growth().recalc_stats(self, dex);
    }

    /// GET_SHINY_VALUE(otId, personality): XOR-fold the OT word against
    /// the personality word (`h ^ l` of `otId ^ personality`). Shiny when
    /// `< SHINY_ODDS` (8) — exactly 1/8192.
    pub fn shiny_value(&self) -> u32 {
        let v = self.ot_id ^ self.personality;
        (v >> 16) ^ (v & 0xFFFF)
    }

    /// Cmd_tryimprison compares move identities in the four active slots, including moves with zero PP.
    pub fn shares_move_with(&self, other: &Self) -> bool {
        self.moves.iter().take(4).any(|(name, _)| name != "NONE" &&
            other.moves.iter().take(4).any(|(foe_move, _)| foe_move == name))
    }

    /// GiveMoveToBoxMon scans physical slots in order. Imported sets may
    /// contain explicit MOVE_NONE entries as well as a short vector.
    pub fn give_level_move(&mut self, name: &str, pp: u8) -> Result<usize, GiveMoveError> {
        self.give_move(name, pp, true)
    }

    /// GiveMoveToBattleMon finds the active battler's own first free slot.
    /// A temporary move such as Mimic can already have the new move's name.
    pub fn give_battle_move(&mut self, name: &str, pp: u8) {
        let _ = self.give_move(name, pp, false);
    }

    fn give_move(&mut self, name: &str, pp: u8, check_known: bool) -> Result<usize, GiveMoveError> {
        for slot in 0..4 {
            match self.moves.get_mut(slot) {
                None => self.moves.push((name.into(), pp)),
                Some(entry) if entry.0 == "NONE" => *entry = (name.into(), pp),
                Some(entry) if check_known && entry.0 == name => return Err(GiveMoveError::AlreadyKnown),
                Some(_) => continue,
            }
            return Ok(slot);
        }
        Err(GiveMoveError::Full)
    }

    /// Forget a move and shift its PP Up bonuses with the remaining slots
    /// (MoveDeleterForgetMove / ShiftMoveSlot in the original).
    pub fn remove_move_slot(&mut self, slot: usize) -> Option<(String, u8)> {
        if slot >= self.moves.len() || slot >= self.pp_ups.len() { return None; }
        let removed = self.moves.remove(slot);
        self.pp_ups[slot..].rotate_left(1);
        self.pp_ups[3] = 0;
        Some(removed)
    }

    pub fn is_fainted(&self) -> bool {
        self.hp == 0
    }
}

/// One of the mode-select top menu's sixteen category icons, by its short
/// name (`"numerical"`, `"grassland"`, …): the icon's raw 4bpp (64x48 —
/// `sTopMenuIconTiles_*`, [`crate::pokedex_gen::ICON_BYTES`] bytes) and its
/// own 16-colour palette (`sTopMenuIconPals_*`), both borrowed from the
/// generated tables so the draw path can hand them straight to the tile and
/// palette loaders. `None` for a name the table does not list.
pub fn mode_icon(name: &str) -> Option<(&'static [u8], &'static [[u8; 3]; 16])> {
    let idx = crate::pokedex_gen::ICON_NAMES.iter().position(|n| *n == name)?;
    let bytes = crate::pokedex_gen::ICON_BYTES;
    Some((
        &crate::pokedex_gen::ICONS[idx * bytes..(idx + 1) * bytes],
        &crate::pokedex_gen::ICON_PALETTES[idx],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retired_species_hide_lookup_without_shifting_national_numbers() {
        let mut dex=Pokedex::load();let index=dex.national_no("BULBASAUR").unwrap();
        let following=dex.national_no("IVYSAUR").unwrap();let count=dex.species_count();
        std::sync::Arc::make_mut(&mut dex.ensure_custom_species().species)[index as usize].studio_retired=true;
        assert!(dex.species("BULBASAUR").is_none());
        assert!(dex.species("IVYSAUR").is_some());
        assert_eq!(dex.national_no("IVYSAUR"),Some(following));
        assert_eq!(dex.national_no("BULBASAUR"),Some(index));
        assert_eq!(dex.species_count(),count);
    }

    #[test]
    fn retired_moves_keep_numeric_slots_without_exposing_executable_moves() {
        let mut dex=Pokedex::load();let count=dex.moves_count();
        let index=dex.all_moves().position(|m|m.name=="EMBER").unwrap();
        let next=dex.all_moves().nth(index+1).unwrap().name.clone();
        std::sync::Arc::make_mut(&mut dex.ensure_custom_moves().moves)[index].studio_retired=true;
        assert!(dex.move_("EMBER").is_none());assert!(dex.move_by_id(index as u32).is_none());
        assert_eq!(dex.move_by_id(index as u32+1).unwrap().name,next);assert_eq!(dex.moves_count(),count);
        assert_eq!(dex.all_moves().nth(index+1).unwrap().name,next);
    }


    #[test]
    fn binary_species_ids_keep_original_unown_gap_and_egg_constant() {
        let dex = Pokedex::shared();
        for (name, expected) in [("CHARMANDER", 4), ("CELEBI", 251),
            ("TREECKO", 277), ("JIRACHI", 409), ("DEOXYS", 410),
            ("CHIMECHO", 411), ("EGG", 412)] {
            assert_eq!(dex.native_species_id(name), Some(expected), "{name}");
        }
        assert_ne!(dex.national_no("DEOXYS"), dex.native_species_id("DEOXYS"));
        assert_eq!(dex.native_species_id("NOT_A_SPECIES"), None);
    }

    /// The mode-select top menu's category icons: [`mode_icon`] slices the
    /// `sTopMenuIconTiles_*` blob by name, and each slice is a whole 64x48
    /// 4bpp picture wearing its own palette — index 0 is the PNG's colour 0
    /// (255,238,255), which the GBA's 5-bit expansion lands on 255,239,255.
    #[test]
    fn mode_icons_slice_the_blob_by_name() {
        for name in ["numerical", "cancel"] {
            let (gfx, pal) = mode_icon(name).unwrap_or_else(|| panic!("{name} icon"));
            assert_eq!(gfx.len(), crate::pokedex_gen::ICON_BYTES, "{name}: one icon");
            assert_eq!(pal[0], [255, 239, 255], "{name}: the PNG's colour 0");
            assert!(gfx.iter().any(|b| *b != 0), "{name}: the art is not blank");
        }
        assert_ne!(
            mode_icon("numerical").unwrap().0,
            mode_icon("cancel").unwrap().0,
            "each name slices its own icon"
        );
        assert!(mode_icon("not_a_category").is_none());
    }

    #[test]
    fn pokedex_loads() {
        let d = Pokedex::load();
        assert!(d.species_count() > 380);
        assert!(d.moves_count() > 350);
    }

    #[test]
    fn pidgey_base_stats_match_decomp() {
        let d = Pokedex::load();
        let p = d.species("PIDGEY").expect("PIDGEY");
        assert_eq!((p.base_hp, p.base_atk, p.base_def, p.base_speed), (40, 45, 40, 56));
        assert_eq!(p.types, vec!["TYPE_NORMAL", "TYPE_FLYING"]);
        assert_eq!(d.type_id("TYPE_FLYING"), Some(2));
    }

    #[test]
    fn tackle_matches_decomp() {
        let d = Pokedex::load();
        let t = d.move_("TACKLE").expect("TACKLE");
        assert_eq!((t.power, t.accuracy, t.pp), (35, 95, 35));
        assert_eq!(t.type_id, 0);
        let gu = d.move_("GUST").expect("GUST");
        assert_eq!(gu.move_type, "TYPE_FLYING");
    }

    /// apply_personality re-derives everything the word feeds (M311):
    /// nature = personality % 25 (stats rescale accordingly), the ability
    /// slot is `personality & 1` when the species has a second ability,
    /// and gender follows GetGenderFromSpeciesAndPersonality.
    #[test]
    fn apply_personality_drives_nature_stats_ability_gender() {
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "MAGNETON", 30, &["THUNDERSHOCK"]);
        let hardy_sp_atk = m.sp_atk;
        // 0x0000_0003: % 25 = 3 (ADAMANT: -Sp. Atk), & 1 = 1 (STURDY).
        m.apply_personality(3, &d);
        assert_eq!(m.nature, 3);
        assert!(m.sp_atk < hardy_sp_atk, "adamant drops special attack");
        assert_eq!(m.ability.as_deref(), Some("STURDY"), "odd word picks slot 1");
        // Even word keeps the first ability slot.
        m.apply_personality(4, &d);
        assert_eq!(m.ability.as_deref(), Some("MAGNET_PULL"));
        // Gender: MAGNETON is genderless (ratio 255).
        assert_eq!(m.female, None);
        // CHARMANDER (ratio 31): female iff `personality & 0xFF` < 31.
        let mut c = Mon::new(&d, "CHARMANDER", 5, &["SCRATCH"]);
        c.apply_personality(0x0000_0010, &d); // low byte 16 < 31
        assert_eq!(c.female, Some(true));
        c.apply_personality(0x0000_011F, &d); // low byte 31
        assert_eq!(c.female, Some(false));
        // NIDORAN_F (ratio 254): always female.
        let mut n = Mon::new(&d, "NIDORAN_F", 5, &["GROWL"]);
        n.apply_personality(0x0000_00FF, &d);
        assert_eq!(n.female, Some(true), "all-female species switch case");
        // Max HP is nature-independent and stays pinned.
        assert_eq!(m.max_hp, Mon::new(&d, "MAGNETON", 30, &["THUNDERSHOCK"]).max_hp);
    }

    /// Breeding data (species_info.h .eggGroups/.eggCycles): the chain
    /// start for the daycare egg system (M320).
    #[test]
    fn egg_breeding_data_matches_decomp() {
        let d = Pokedex::load();
        let bul = d.species("BULBASAUR").unwrap();
        assert_eq!(bul.egg_groups, ["MONSTER".to_string(), "GRASS".to_string()]);
        assert_eq!(bul.egg_cycles, 20);
        let mew = d.species("MEW").unwrap();
        assert_eq!(mew.egg_groups, ["UNDISCOVERED".to_string(), "UNDISCOVERED".to_string()]);
        assert_eq!(mew.egg_cycles, 120);
        let ditto = d.species("DITTO").unwrap();
        assert_eq!(ditto.egg_groups, ["DITTO".to_string(), "DITTO".to_string()]);
        // Every species carries both fields.
        for s in STATIC_SPECIES {
            assert_eq!(s.egg_groups.len(), 2);
            assert!(s.egg_cycles > 0);
        }
    }

    /// GET_SHINY_VALUE: XOR-fold the OT word against the personality word.
    #[test]
    fn shiny_value_folds_ot_xor() {
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "PIDGEY", 3, &["TACKLE"]);
        m.ot_id = 0x0001_0002;
        m.personality = 0x0002_0001;
        assert_eq!(m.shiny_value(), 0, "0x00030003 folds to 0");
        m.personality = 0;
        assert_eq!(m.shiny_value(), 3, "0x00010002 folds h=1 ^ l=2");
        assert_eq!(Mon::personality_from(&[0; 6]), 0, "zero IVs mix to word 0");
    }

    /// FRLG Deoxys version forme (GetDeoxysStat): battle-ready mons use
    /// the ATTACK forme base stats 50/180/20/150/180/20, not the table's
    /// NORMAL values.
    #[test]
    fn deoxys_uses_attack_forme_stats() {
        let d = Pokedex::load();
        let table = d.species("DEOXYS").unwrap();
        assert_eq!(
            (table.base_hp, table.base_atk, table.base_def, table.base_speed, table.base_spatk, table.base_spdef),
            (50, 150, 50, 150, 150, 50),
            "species table keeps the NORMAL forme"
        );
        // Lv50, IV 0: atk/spa = floor(2*180*50/100)+5 = 185 (the normal
        // forme's 150 bases would give 155).
        let m = Mon::new(&d, "DEOXYS", 50, &[]);
        assert_eq!(m.attack, 185);
        assert_eq!(m.sp_atk, 185);
        assert_eq!(m.defense, 25);
        assert_eq!(m.sp_def, 25);
        assert_eq!(m.max_hp, 110); // floor(2*50*50/100)+50+10
    }

    #[test]
    fn mon_stats_use_gen3_formula() {
        let d = Pokedex::load();
        // Pidgey lv3: HP = floor(2*40*3/100)+3+10 = 2+13 = 15
        let m = Mon::new(&d, "PIDGEY", 3, &["TACKLE"]);
        assert_eq!(m.max_hp, 15);
        // Atk = floor(2*45*3/100)+5 = 2+5 = 7
        assert_eq!(m.attack, 7);
        assert_eq!(m.hp, m.max_hp);
        assert_eq!(m.type_ids, vec![0, 2]);
    }

    /// [`Mon::display_name`]: an empty nickname falls back to the species
    /// name, a set one wins (`GetMonNickname`, party_menu.c:1511).
    #[test]
    fn display_name_prefers_the_nickname() {
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "PIKACHU", 5, &["THUNDERBOLT"]);
        assert!(m.nickname.is_empty(), "the constructor leaves it unnamed");
        assert_eq!(m.display_name(), "PIKACHU", "empty nickname -> species");
        m.nickname = "SPARKY".to_string();
        assert_eq!(m.display_name(), "SPARKY", "nickname wins");
    }

    /// The Nidoran pair print the ROM's own names, glyph and all
    /// (`gSpeciesNames`, src/data/text/species_names.h:31/34) — this port's
    /// species keys are the SPECIES_* constants, so `species_display_name`
    /// maps the two back. Every healthbox and message goes through
    /// `display_name`, so a nickname still wins over the glyph name.
    #[test]
    fn the_nidoran_species_print_their_gender_glyphs() {
        assert_eq!(species_display_name("NIDORAN_M"), "NIDORAN♂");
        assert_eq!(species_display_name("NIDORAN_F"), "NIDORAN♀");
        assert_eq!(species_display_name("CHARMANDER"), "CHARMANDER");
        let d = Pokedex::load();
        let mut m = Mon::new(&d, "NIDORAN_M", 24, &["TACKLE"]);
        assert_eq!(m.display_name(), "NIDORAN♂", "the printed name carries the glyph");
        m.nickname = "SPIKE".to_string();
        assert_eq!(m.display_name(), "SPIKE", "a nickname still wins");
    }
}

#[cfg(test)]
mod gender_tests {
    use super::*;

    /// M386: `GetGenderFromSpeciesAndPersonality` — fixed ratios win, the
    /// personality's low byte decides everything else.
    #[test]
    fn gender_follows_the_ratio() {
        assert_eq!(gender_of("NIDORAN_F", 0), Gender::Female, "ratio 254");
        assert_eq!(gender_of("NIDORAN_M", 255), Gender::Male, "ratio 0");
        assert_eq!(gender_of("MAGNEMITE", 0), Gender::Genderless, "ratio 255");
        // Charmander: ratio 31 -> the low byte decides.
        assert_eq!(gender_of("CHARMANDER", 0), Gender::Female, "31 > 0");
        assert_eq!(gender_of("CHARMANDER", 31), Gender::Male, "not > 31");
        assert_eq!(gender_of("CHARMANDER", 0x100), Gender::Female, "low byte 0");
        assert_eq!(gender_ratio("CHARMANDER"), 31);
        assert_eq!(gender_ratio("NOT_A_SPECIES"), 255);
    }

    #[test]
    fn fixed_gender_species_keep_original_male_and_female_constants() {
        // species_info.h's MON_MALE/MON_FEMALE entries, including names
        // without a suffix. These must never import as MON_GENDERLESS.
        let male = ["NIDORAN_M", "NIDORINO", "NIDOKING", "HITMONLEE",
                    "HITMONCHAN", "TAUROS", "TYROGUE", "HITMONTOP", "VOLBEAT", "LATIOS"];
        let female = ["NIDORAN_F", "NIDORINA", "NIDOQUEEN", "CHANSEY", "KANGASKHAN",
                      "JYNX", "SMOOCHUM", "MILTANK", "BLISSEY", "ILLUMISE", "LATIAS"];
        for (species, ratio, gender) in male.into_iter().map(|s| (s, 0, Gender::Male))
            .chain(female.into_iter().map(|s| (s, 254, Gender::Female)))
        {
            assert_eq!(gender_ratio(species), ratio, "{species}: original fixed gender byte");
            for personality in [0, 127, 254, 255, u32::MAX] {
                assert_eq!(gender_of(species, personality), gender, "{species} PID {personality}");
            }
        }
    }
}

/// Prof. Oak's POKéDEX rating (`GetProfOaksRatingMessageByCount`,
/// src/prof_pc.c:38-110): the message label is chosen by the number of caught
/// POKéMON, and one threshold is the "complete" one — 149 caught with MEW
/// still missing, or all 150 (`KANTO_DEX_COUNT`). The second return value is
/// the ROM's `gSpecialVar_Result`, which picks the fanfare.
pub fn oaks_rating(count: u16, mew_caught: bool) -> (&'static str, bool) {
    /// The Kanto dex is 151 species (MEW included), so a "complete" dex is
    /// 150 caught with MEW missing — or all 151.
    const KANTO_DEX_COUNT: u16 = 151;
    const LADDER: [(u16, &str); 15] = [
        (10, "PokedexRating_Text_LessThan10"),
        (20, "PokedexRating_Text_LessThan20"),
        (30, "PokedexRating_Text_LessThan30"),
        (40, "PokedexRating_Text_LessThan40"),
        (50, "PokedexRating_Text_LessThan50"),
        (60, "PokedexRating_Text_LessThan60"),
        (70, "PokedexRating_Text_LessThan70"),
        (80, "PokedexRating_Text_LessThan80"),
        (90, "PokedexRating_Text_LessThan90"),
        (100, "PokedexRating_Text_LessThan100"),
        (110, "PokedexRating_Text_LessThan110"),
        (120, "PokedexRating_Text_LessThan120"),
        (130, "PokedexRating_Text_LessThan130"),
        (140, "PokedexRating_Text_LessThan140"),
        (150, "PokedexRating_Text_LessThan150"),
    ];
    for (limit, label) in LADDER {
        if count < limit {
            return (label, false);
        }
    }
    if count == KANTO_DEX_COUNT - 1 {   // 150 caught: is MEW the one missing?
        // MEW does not count for completing the dex (src/prof_pc.c:88-95).
        if mew_caught {
            return ("PokedexRating_Text_LessThan150", false);
        }
        return ("PokedexRating_Text_Complete", true);
    }
    if count == KANTO_DEX_COUNT {
        return ("PokedexRating_Text_Complete", true);
    }
    ("PokedexRating_Text_LessThan10", false)
}

#[cfg(test)]
mod rating_tests {
    use super::oaks_rating;

    #[test]
    fn oaks_rating_follows_the_rom_ladder() {
        assert_eq!(oaks_rating(0, false).0, "PokedexRating_Text_LessThan10");
        assert_eq!(oaks_rating(9, false).0, "PokedexRating_Text_LessThan10");
        assert_eq!(oaks_rating(10, false).0, "PokedexRating_Text_LessThan20");
        assert_eq!(oaks_rating(149, false).0, "PokedexRating_Text_LessThan150");
        // 150 caught is complete *when MEW is the one still missing*.
        assert_eq!(oaks_rating(150, false), ("PokedexRating_Text_Complete", true));
        assert_eq!(oaks_rating(150, true).0, "PokedexRating_Text_LessThan150");
        assert_eq!(oaks_rating(151, true), ("PokedexRating_Text_Complete", true));
    }
}


#[cfg(test)]
mod owned_species_catalog_tests {
    use super::*;
    use crate::growth::{EvolutionEntry,SpeciesGrowth};

    #[test]
    fn species_catalog_keeps_ids_and_isolates_growth_learning_and_trainers() {
        let mut dex=Pokedex::load();let original=Pokedex::load();
        let before=dex.national_no("BULBASAUR");let count=dex.species_names().len();
        let mut species=dex.species("BULBASAUR").unwrap().clone();species.name="STUDIO_GROWTH_SEED".into();species.base_hp=110;
        let profile=SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"TACKLE".into()),(6,"EMBER".into()),(8,"SCRATCH".into())],evolutions:vec![EvolutionEntry{kind:"EVO_LEVEL".into(),param:"8".into(),to:"IVYSAUR".into()}],machines:vec![1,51]};
        dex.apply_species_overrides([(species.clone(),profile.clone())]);
        assert_eq!(dex.national_no(&species.name),Some(count as u16));assert_eq!(dex.national_no("BULBASAUR"),before);
        assert_eq!(dex.species(&species.name).unwrap().tmhm,Some([1,1<<18]));assert!(dex.growth().can_learn_machine(&species.name,51));assert!(!dex.growth().can_learn_machine(&species.name,2));
        let mut mon=Mon::new(&dex,&species.name,5,&["TACKLE"]);assert_eq!(mon.exp,100);assert_eq!(mon.max_hp,26);
        let result=dex.growth().grant_exp(&mut mon,309,&dex);assert_eq!(mon.level,8);assert_eq!(result.learned,vec!["EMBER","SCRATCH"]);assert_eq!(result.evolves_to.as_deref(),Some("IVYSAUR"));assert_eq!(mon.max_hp,35);
        let trainer:crate::trainers::TrainerData=serde_json::from_value(serde_json::json!({"id":"STUDIO_GROWTH_COACH","name":"COACH","class":"TRAINER_CLASS_YOUNGSTER","class_display":"YOUNGSTER","money_mult":1,"party":[{"species":species.name,"level":8,"iv":0,"moves":[]}],"items":[],"ai_flags":1})).unwrap();
        let party=crate::TrainerDb::with_overrides([trainer]).build_party(&dex,"STUDIO_GROWTH_COACH");assert_eq!(party[0].exp,409);assert_eq!(party[0].moves.iter().map(|m|m.0.as_str()).collect::<Vec<_>>(),vec!["TACKLE","EMBER","SCRATCH"]);
        let first_growth=dex.growth();species.base_hp=120;let mut slower=profile.clone();slower.growth_rate="GROWTH_SLOW".into();dex.apply_species_overrides([(species.clone(),slower)]);
        assert_eq!(dex.national_no(&species.name),Some(count as u16));assert_eq!(dex.species_names().len(),count+1);assert_eq!(first_growth.exp_for_level(&species.name,8),409);assert_eq!(dex.growth().exp_for_level(&species.name,8),640);
        let mut native=dex.species("BULBASAUR").unwrap().clone();native.base_hp=120;dex.apply_species_overrides([(native,profile)]);assert_eq!(dex.national_no("BULBASAUR"),before);assert_eq!(Mon::new(&dex,"BULBASAUR",5,&["TACKLE"]).exp,100);
        assert_eq!(original.species("BULBASAUR").unwrap().base_hp,45);assert_eq!(Mon::new(&original,"BULBASAUR",5,&["TACKLE"]).exp,135);assert!(Pokedex::shared().species(&species.name).is_none());assert!(!original.growth().can_learn_machine(&species.name,1));
    }
}


#[cfg(test)]
mod owned_presentation_tests {
    use super::*;
    #[test]
    fn labels_and_gender_are_instance_owned_nicknames_win_and_saves_exclude_overrides(){
        let mut dex=Pokedex::load();let mut species=dex.species("CHARMANDER").unwrap().clone();species.gender_ratio=254;
        dex.apply_species_overrides([(species,crate::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"EMBER".into())],evolutions:vec![],machines:vec![]})]);
        dex.set_species_display_name("CHARMANDER",Some("DRAFT".into())).unwrap();
        let mut mon=Mon::new(&dex,"CHARMANDER",8,&["EMBER"]);mon.apply_personality(255,&dex);assert_eq!(mon.gender(),Gender::Female);assert_eq!(mon.display_name(),"DRAFT");
        let mut other=Pokedex::load();other.set_species_display_name("CHARMANDER",Some("OTHER".into())).unwrap();assert_eq!(Mon::new(&other,"CHARMANDER",8,&["EMBER"]).display_name(),"OTHER");assert_eq!(mon.display_name(),"DRAFT");
        mon.nickname="NICK".into();assert_eq!(mon.display_name(),"NICK");mon.nickname.clear();
        let encoded=serde_json::to_value(&mon).unwrap();assert!(encoded.get("presentation").is_none());let restored:Mon=serde_json::from_value(encoded).unwrap();assert!(restored.presentation.is_none());assert_eq!(restored.display_name(),"CHARMANDER");
        dex.set_species_display_name("CHARMANDER",None).unwrap();let reset=Mon::new(&dex,"CHARMANDER",8,&["EMBER"]);assert_eq!(reset.display_name(),"CHARMANDER");assert_eq!(mon.display_name(),"DRAFT");
        assert!(dex.set_species_display_name("MISSING",Some("NO".into())).is_err());assert!(dex.set_species_display_name("CHARMANDER",Some(" TOO LONG LABEL ".into())).is_err());
        let weak=std::sync::Arc::downgrade(mon.presentation.as_ref().unwrap());drop(dex);assert_eq!(mon.display_name(),"DRAFT");drop(mon);assert!(weak.upgrade().is_none());
        assert_eq!(Mon::new(Pokedex::shared(),"CHARMANDER",8,&["EMBER"]).display_name(),"CHARMANDER");
    }
}

#[cfg(test)]
mod raw_summary_indicator_tests {
    use super::{Mon, Pokedex};

    // Actual CheckPartyPokerus / CheckPartyHasHadPokerus outputs from the
    // verbatim original-C numeric host, all 256 raw bytes (selection zero).
    // Host 7a932b6e..., trace 1c938d9c...; receipt and complete host in
    // assets/recreation-summary-indicators/oracle/raw-getters-audit.md.
    const ACTIVE_BITS: [u8; 32] = [254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255, 254, 255];
    const HAD_BITS: [u8; 32] = [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];

    #[test]
    fn raw_pokerus_predicates_match_original_c_for_every_byte() {
        let dex = Pokedex::load();
        let mut mon = Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
        for raw in 0u16..=255 {
            mon.pokerus = raw as u8;
            let byte = raw as usize / 8;
            let bit = 1 << (raw % 8);
            assert_eq!(mon.pokerus_active(), ACTIVE_BITS[byte] & bit != 0, "active {raw}");
            assert_eq!(mon.had_pokerus(), HAD_BITS[byte] & bit != 0, "had {raw}");
        }
    }

    #[test]
    fn raw_indicator_bytes_survive_clone_and_json_without_truncation() {
        let dex = Pokedex::load();
        let mut mon = Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
        assert_eq!((mon.markings, mon.pokerus), (0, 0));
        for raw in 0u16..=255 {
            mon.markings = raw as u8;
            mon.pokerus = 255 - raw as u8;
            let cloned = mon.clone();
            assert_eq!(cloned, mon);
            let json = serde_json::to_string(&mon).unwrap();
            let restored: Mon = serde_json::from_str(&json).unwrap();
            assert_eq!(restored, mon, "byte {raw}");
        }
    }

    #[test]
    fn legacy_indicator_fields_default_zero_and_invalid_bytes_are_rejected() {
        let dex = Pokedex::load();
        let mon = Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
        let mut legacy = serde_json::to_value(&mon).unwrap();
        for field in ["markings", "pokerus"] {
            legacy.as_object_mut().unwrap().remove(field);
        }
        let restored: Mon = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!((restored.markings, restored.pokerus), (0, 0));
        for field in ["markings", "pokerus"] {
            for invalid in [serde_json::json!(-1), serde_json::json!(256),
                serde_json::json!(true), serde_json::json!("16")] {
                let mut bad = legacy.clone();
                bad[field] = invalid;
                assert!(serde_json::from_value::<Mon>(bad).is_err(), "{field}");
            }
        }
    }
}

#[cfg(test)]
mod held_behavior_snapshot_tests {
    use super::{Mon,Pokedex};
    #[test]
    fn preview_aliases_retain_item_identity_and_are_isolated_from_native_saves() {
        let mut dex=Pokedex::load();
        let native=Mon::new(&dex,"CHARMANDER",5,&["SCRATCH"]);
        assert!(native.preview_held_behaviors.is_empty());
        assert_eq!(serde_json::from_str::<Mon>(&serde_json::to_string(&native).unwrap()).unwrap(),native);
        let mut item=crate::ItemDb::shared().get("LEFTOVERS").unwrap().clone();
        item.name="CUSTOM_RECOVERY".into();item.behavior=Some("LEFTOVERS".into());
        dex.set_preview_items(crate::ItemDb::with_overrides([item]));
        let mut owned=Mon::new(&dex,"CHARMANDER",5,&["SCRATCH"]);
        owned.held_item=Some("CUSTOM_RECOVERY".into());
        assert_eq!(owned.held_behavior(),Some("LEFTOVERS"));
        assert_eq!(owned.held_item.as_deref(),Some("CUSTOM_RECOVERY"));
        assert_eq!(owned.clone().held_behavior(),Some("LEFTOVERS"));
        assert!(native.preview_held_behaviors.is_empty());
        let saved=serde_json::to_value(&owned).unwrap();
        assert_eq!(saved["held_item"],"CUSTOM_RECOVERY");
        assert!(saved.get("preview_held_behaviors").is_none());
    }
}
