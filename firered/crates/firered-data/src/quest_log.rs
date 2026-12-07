//! Native FR/LG Quest Log scene and command format. Recording and field/UI
//! playback belong to the app; this layer preserves the native snapshots and
//! interleaved action/event stream without replacing them with text summaries.

#[path = "quest_log_text.rs"]
pub mod text;
#[path = "quest_log_shop.rs"]
pub mod shop;

pub const SCENE_COUNT: usize = 4;
pub const SCENE_BYTES: usize = 0x668;
pub const SCRIPT_BYTES: usize = 256;
pub const MAX_COMMANDS: usize = 32;

/// Original region_map_sections.json ordering, not Pokédex area indices.
pub fn native_map_section(map: &str) -> Option<u16> {
    crate::static_catalogs::ql_map_section(crate::dex_area::map_section(map)?)
}

pub fn records_arrival_flag(flag: &str) -> bool {
    matches!(flag, "FLAG_WORLD_MAP_VIRIDIAN_CITY" | "FLAG_WORLD_MAP_PEWTER_CITY" |
        "FLAG_WORLD_MAP_CERULEAN_CITY" | "FLAG_WORLD_MAP_LAVENDER_TOWN" |
        "FLAG_WORLD_MAP_VERMILION_CITY" | "FLAG_WORLD_MAP_CELADON_CITY" |
        "FLAG_WORLD_MAP_FUCHSIA_CITY" | "FLAG_WORLD_MAP_CINNABAR_ISLAND" |
        "FLAG_WORLD_MAP_INDIGO_PLATEAU_EXTERIOR" | "FLAG_WORLD_MAP_SAFFRON_CITY" |
        "FLAG_WORLD_MAP_ONE_ISLAND" | "FLAG_WORLD_MAP_TWO_ISLAND" |
        "FLAG_WORLD_MAP_THREE_ISLAND" | "FLAG_WORLD_MAP_FOUR_ISLAND" |
        "FLAG_WORLD_MAP_FIVE_ISLAND" | "FLAG_WORLD_MAP_SEVEN_ISLAND" | "FLAG_WORLD_MAP_SIX_ISLAND")
}
pub const OBJECT_TEMPLATE_COUNT: usize = 64;
pub const OBJECT_EVENT_COUNT: usize = 16;
pub const OBJECT_EVENT_BYTES: usize = 20;
// Use actual sizeof fields, not global.h's stale offset comments. Flags end
// at 0x268; the following 256 vars end at 0x468. Verified in retail RAM.
pub const FLAG_BYTES: usize = 288;
pub const VAR_COUNT: usize = 256;
pub const EVENT_MASK: u16 = 0x0fff;
pub const USED_ITEM_EVENT: u16 = 4;
pub const USED_CENTER_EVENT: u16 = 11;
pub const DEPARTED_EVENT: u16 = 35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepartureLocation {
    pub id: u8,
    pub inside: &'static str,
    pub outside: &'static str,
}
pub fn departure_locations() -> &'static [DepartureLocation] {
    crate::static_catalogs::STATIC_QL_DEPARTURES
}

/// QuestLog_CheckDepartingIndoorsMap's first matching pair wins. Visiting the
/// Game Corner must not overwrite a pending Rocket Hideout departure.
pub fn indoor_departure_entrance(map: &str, previous: u16) -> Option<u16> {
    let location = departure_locations().iter().find(|location| location.inside == map)?;
    if previous == 35 && location.id == 32 { return None; }
    Some(u16::from(location.id))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepartedLocation {
    pub map_section: u8,
    pub location: u8,
}
impl DepartedLocation {
    pub fn payload(self) -> [u8; 2] { [self.map_section, self.location] }
}

/// QuestLog_TryRecordDepartedLocation, using the loaded destination map and
/// native player destination coords (including the seven-tile map border).
pub fn departed_location(map: &str, coords: (i32,i32), entrance: u16) -> Option<DepartedLocation> {
    let pair = departure_locations().get(usize::from(entrance))?;
    let mut location = pair.id;
    let section = if entrance == 5 && matches!(map,
        "Route2_ViridianForest_SouthEntrance" | "Route2_ViridianForest_NorthEntrance") {
        if map == "Route2_ViridianForest_NorthEntrance" { location += 1; }
        native_map_section("Route2")?
    } else if entrance == 3 && matches!(map, "Route22" | "Route23") {
        if map == "Route23" { location += 1; }
        native_map_section(&pair.inside)?
    } else {
        if map != pair.outside { return None; }
        if (entrance == 22 && coords != (15,26)) || (entrance == 42 && coords != (67,15)) {
            location += 1;
        }
        native_map_section(&pair.inside)?
    };
    Some(DepartedLocation { map_section: u8::try_from(section).ok()?, location })
}

/// ItemUse_SetQuestLogEvent(NULL, itemId, param) uses 0xffff for species.
/// Preserve all three native u16 fields, including TM/HM move parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsedItem {
    pub item: u16,
    pub species: u16,
    pub param: u16,
}
impl UsedItem {
    pub fn payload(self) -> [u8; 6] {
        let mut bytes=[0;6];
        for (dst,value) in bytes.chunks_exact_mut(2).zip([self.item,self.species,self.param]) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }
    pub fn from_payload(bytes:&[u8]) -> Option<Self> {
        if bytes.len()!=6 {return None;}
        Some(Self { item:u16::from_le_bytes([bytes[0],bytes[1]]),
            species:u16::from_le_bytes([bytes[2],bytes[3]]),
            param:u16::from_le_bytes([bytes[4],bytes[5]]) })
    }
}
/// Native QuestLogEvent_TrainerBattle input. Script order differs from this
/// struct: opponent/player species precede the trainer ID in ordinary events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrainerBattle {
    pub trainer_id: u16,
    pub species_opponent: u16,
    pub species_player: u16,
    pub hp_fraction: u8,
    pub map_section: u8,
}
impl TrainerBattle {
    pub fn payload(self) -> [u8; 8] {
        let mut out = [0; 8];
        for (dst, value) in out[..6].chunks_exact_mut(2).zip(
            [self.species_opponent, self.species_player, self.trainer_id]) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        out[6] = self.map_section; out[7] = self.hp_fraction; out
    }
}

/// sQuestLogEventCmdSizes, verified against BPRE's table at 0x08456aa0.
pub const COMMAND_SIZES: [usize; 43] = [
    8, 8, 8, 8, 10, 8, 8, 8, 8, 10, 10, 4, 16, 12, 12, 26, 4, 4, 16, 12, 10, 10, 10, 8, 8, 8, 8, 6,
    6, 6, 12, 12, 12, 10, 12, 6, 8, 14, 14, 2, 8, 4, 6,
];

/// Native QL_StartRecordingAction writes these into the actual save vars
/// before copying them into a scene. Party/PC counts include eggs with
/// SANITY_HAS_SPECIES; the owner supplies those counts, not Pokédex counts.
pub fn prepare_scene_vars(
    vars: &mut crate::vars::VarStore,
    party_count: u16,
    box_mon_count: u16,
    trainer_rematches: &[u8; 100],
    map_layout: u16,
) {
    vars.set(
        "VAR_QUEST_LOG_MON_COUNTS",
        (party_count << 12).wrapping_add(box_mon_count),
    );
    for word in 0..4 {
        let mut bits = 0u16;
        for bit in 0..16 {
            if trainer_rematches[word * 16 + bit] != 0 {
                bits |= 1 << bit;
            }
        }
        vars.set(&format!("VAR_0x{:04X}", 0x40aa + word), bits);
    }
    vars.set("VAR_QLBAK_MAP_LAYOUT", map_layout);
}

/// RestoreTrainerRematches expands only the first 64 of 100 slots, restoring
/// ready values as 30 rather than their original byte. QL_RestoreMapLayoutId
/// falls back to the map header when the backed-up layout is zero.
pub fn restore_scene_backups(
    vars: &crate::vars::VarStore,
    trainer_rematches: &mut [u8; 100],
    map_header_layout: u16,
) -> u16 {
    for word in 0..4 {
        let bits = vars.get(&format!("VAR_0x{:04X}", 0x40aa + word));
        for bit in 0..16 {
            trainer_rematches[word * 16 + bit] = if bits & (1 << bit) != 0 { 30 } else { 0 };
        }
    }
    let layout = vars.get("VAR_QLBAK_MAP_LAYOUT");
    if layout == 0 {
        map_header_layout
    } else {
        layout
    }
}

pub fn scene_pokemon_counts(vars: &crate::vars::VarStore) -> (u16, u16) {
    let packed = vars.get("VAR_QUEST_LOG_MON_COUNTS");
    (packed >> 12, packed & 0x0fff)
}

/// ShouldRegisterEvent_HandlePartyActions applies when no action recording
/// is running. Other eligibility gates (location, links, deferred battles,
/// departure suppression, special wild species) remain the scene owner's job.
pub fn party_action_blocks_scene_start(
    event_id: u16,
    game_clear: bool,
    can_link_with_rs: bool,
    ordinary_trainer: bool,
) -> bool {
    if matches!(event_id, 11 | 36) {
        return true;
    }
    if !game_clear && (matches!(event_id, 3 | 31) || event_id == 34 && ordinary_trainer) {
        return true;
    }
    !can_link_with_rs && (matches!(event_id, 4..=10 | 22 | 25 | 26))
}

static EMPTY_SCENES: [NativeScene; SCENE_COUNT] = [const {
    NativeScene {
        bytes: [0; SCENE_BYTES],
    }
}; SCENE_COUNT];

/// Four raw scene slots plus the native EWRAM next-scene cursor. Begin clears
/// that slot, RecordSceneEnd advances it, and saving packs occupied scenes in
/// chronological order starting at the cursor (SortQuestLogInSav1).
#[derive(Debug, Eq)]
pub struct SceneBank {
    scenes: Option<Box<[NativeScene; SCENE_COUNT]>>,
    next: usize,
}
impl PartialEq for SceneBank {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.scenes() == other.scenes()
    }
}
impl Clone for SceneBank {
    fn clone(&self) -> Self {
        let scenes = self.scenes.as_ref().map(|src| {
            let mut out = Self::alloc_scenes();
            for i in 0..SCENE_COUNT {
                out[i].bytes.copy_from_slice(&src[i].bytes);
            }
            out
        });
        Self {
            scenes,
            next: self.next,
        }
    }
}
impl Default for SceneBank {
    fn default() -> Self {
        Self {
            scenes: None,
            next: 0,
        }
    }
}
impl SceneBank {
    pub fn clear_heap(&mut self) {
        self.scenes = None;
        self.next = 0;
    }

    fn alloc_scenes() -> Box<[NativeScene; SCENE_COUNT]> {
        let v: Vec<NativeScene> = (0..SCENE_COUNT)
            .map(|_| NativeScene {
                bytes: [0; SCENE_BYTES],
            })
            .collect();
        v.into_boxed_slice().try_into().unwrap_or_else(|_| unreachable!())
    }

    fn scenes_mut(&mut self) -> &mut [NativeScene; SCENE_COUNT] {
        self.scenes.get_or_insert_with(Self::alloc_scenes)
    }

    /// RAM import requires the separate cursor: it is not stored in the raw
    /// four-scene block, and cannot be inferred from a full wrapped bank.
    pub fn from_bytes(bytes: &[u8], next: u8) -> Option<Self> {
        if bytes.len() != SCENE_COUNT * SCENE_BYTES || usize::from(next) >= SCENE_COUNT {
            return None;
        }
        if bytes.iter().all(|&b| b == 0) {
            return Some(Self {
                scenes: None,
                next: usize::from(next),
            });
        }
        let mut scenes = Self::alloc_scenes();
        for i in 0..SCENE_COUNT {
            scenes[i]
                .bytes
                .copy_from_slice(&bytes[i * SCENE_BYTES..(i + 1) * SCENE_BYTES]);
        }
        Some(Self {
            scenes: Some(scenes),
            next: usize::from(next),
        })
    }
    pub fn next_scene(&self) -> usize {
        self.next
    }
    pub fn scenes(&self) -> &[NativeScene; SCENE_COUNT] {
        self.scenes.as_deref().unwrap_or(&EMPTY_SCENES)
    }
    pub fn begin(&mut self, scene: NativeScene) {
        let next = self.next;
        self.scenes_mut()[next] = scene;
    }
    pub fn update_script(&mut self, script: &[u8; SCRIPT_BYTES]) {
        let next = self.next;
        self.scenes_mut()[next].bytes[0x568..].copy_from_slice(script);
    }
    pub fn end_scene(&mut self) {
        self.next = (self.next + 1) % SCENE_COUNT;
    }
    /// The scene owner must CutRecording first, as SaveQuestLogData does.
    /// This does not invent a SceneEnd or discard a valid overflow recording.
    pub fn sort_for_save(&mut self) {
        let Some(current) = self.scenes.as_ref() else {
            self.next = 0;
            return;
        };
        let mut sorted = Self::alloc_scenes();
        let mut count = 0;
        for offset in 0..SCENE_COUNT {
            let scene = &current[(self.next + offset) % SCENE_COUNT];
            if scene.start_type() != 0 {
                sorted[count].bytes.copy_from_slice(&scene.bytes);
                count += 1;
            }
        }
        self.scenes = if count == 0 { None } else { Some(sorted) };
        self.next = count % SCENE_COUNT;
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.scenes()
            .iter()
            .flat_map(|scene| scene.bytes.iter().copied())
            .collect()
    }
}

/// SaveQuestLogData's sorted four native scenes. The RAM cursor and active
/// recording pointer are not save fields; Restore uses the first empty slot.
#[cfg(not(target_os = "none"))]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct SavedScenes(Vec<u8>);

#[cfg(target_os = "none")]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct SavedScenes(Vec<Box<[u8]>>);

#[cfg(not(target_os = "none"))]
impl SavedScenes {
    pub fn from_bank(bank:&SceneBank) -> Self {
        let mut out = vec![0u8; SCENE_BYTES * SCENE_COUNT];
        let current = bank.scenes();
        let mut count = 0usize;
        for offset in 0..SCENE_COUNT {
            let scene = &current[(bank.next + offset) % SCENE_COUNT];
            if scene.start_type() != 0 {
                out[count * SCENE_BYTES..(count + 1) * SCENE_BYTES]
                    .copy_from_slice(&scene.bytes);
                count += 1;
            }
        }
        Self(out)
    }
    pub fn bank(&self) -> SceneBank {
        let count=self.0.chunks_exact(SCENE_BYTES).filter(|scene|scene[0]!=0).count();
        SceneBank::from_bytes(&self.0,(count%SCENE_COUNT) as u8).expect("validated saved scenes")
    }
    pub fn start_types(&self) -> [u8; SCENE_COUNT] {
        let mut out = [0u8; SCENE_COUNT];
        for (i, chunk) in self.0.chunks_exact(SCENE_BYTES).take(SCENE_COUNT).enumerate() {
            out[i] = chunk[0];
        }
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != SCENE_BYTES * SCENE_COUNT {
            return Err("Quest Log must contain four 0x668-byte native scenes");
        }
        Ok(Self(bytes.to_vec()))
    }
    pub fn bytes(&self) -> &[u8] {&self.0}
    pub fn write_into(&self, dst: &mut [u8]) {
        if dst.len() >= SCENE_BYTES * SCENE_COUNT && self.0.len() == SCENE_BYTES * SCENE_COUNT {
            dst[..SCENE_BYTES * SCENE_COUNT].copy_from_slice(&self.0);
        }
    }
}

#[cfg(target_os = "none")]
impl SavedScenes {
    pub fn from_bank(bank: &SceneBank) -> Self {
        let current = bank.scenes();
        let mut chunks = Vec::new();
        for offset in 0..SCENE_COUNT {
            let scene = &current[(bank.next + offset) % SCENE_COUNT];
            if scene.start_type() != 0 {
                chunks.push(scene.bytes.to_vec().into_boxed_slice());
            }
        }
        Self(chunks)
    }
    pub fn bank(&self) -> SceneBank {
        if self.0.is_empty() {
            return SceneBank { scenes: None, next: 0 };
        }
        let mut scenes = SceneBank::alloc_scenes();
        let mut count = 0usize;
        for chunk in self.0.iter().take(SCENE_COUNT) {
            if chunk[0] != 0 {
                scenes[count].bytes.copy_from_slice(&chunk[..]);
                count += 1;
            }
        }
        SceneBank {
            scenes: if count == 0 { None } else { Some(scenes) },
            next: count % SCENE_COUNT,
        }
    }
    pub fn start_types(&self) -> [u8; SCENE_COUNT] {
        let mut out = [0u8; SCENE_COUNT];
        for (i, chunk) in self.0.iter().take(SCENE_COUNT).enumerate() {
            out[i] = chunk.first().copied().unwrap_or(0);
        }
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != SCENE_BYTES * SCENE_COUNT {
            return Err("Quest Log must contain four 0x668-byte native scenes");
        }
        let mut chunks = Vec::new();
        for raw in bytes.chunks_exact(SCENE_BYTES) {
            if raw[0] != 0 {
                chunks.push(raw.to_vec().into_boxed_slice());
            }
        }
        Ok(Self(chunks))
    }
    pub fn write_into(&self, dst: &mut [u8]) {
        if dst.len() < SCENE_BYTES * SCENE_COUNT {
            return;
        }
        dst[..SCENE_BYTES * SCENE_COUNT].fill(0);
        for (i, chunk) in self.0.iter().take(SCENE_COUNT).enumerate() {
            dst[i * SCENE_BYTES..(i + 1) * SCENE_BYTES].copy_from_slice(&chunk[..]);
        }
    }
}

#[cfg(not(target_os = "none"))]
impl<'de> serde::Deserialize<'de> for SavedScenes {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D) -> Result<Self,D::Error> {
        let bytes=<Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
        if bytes.len()!=SCENE_BYTES*SCENE_COUNT {
            return Err(serde::de::Error::custom("Quest Log must contain four 0x668-byte native scenes"));
        }
        Ok(Self(bytes))
    }
}

#[cfg(target_os = "none")]
impl<'de> serde::Deserialize<'de> for SavedScenes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_bytes(&bytes).map_err(serde::de::Error::custom)
    }
}

/// A native scene's recording pointer. A failed write becomes NULL in the
/// original and cannot be recovered by a later smaller command.
#[derive(Debug, Clone)]
pub struct ScriptWriter {
    bytes: [u8; SCRIPT_BYTES],
    cursor: usize,
    failed: bool,
    // Native repeat tracker plus the beginning of its current event command.
    repeat: Option<(usize,u16,u16,usize)>,
    last_event: Option<(u16,u16)>,
    wild_record: Option<usize>,
}
impl Default for ScriptWriter {
    fn default() -> Self {
        Self {
            bytes: [0; SCRIPT_BYTES],
            cursor: 0,
            failed: false,
            repeat: None,
            last_event: None,
            wild_record: None,
        }
    }
}
impl ScriptWriter {
    pub fn bytes(&self) -> &[u8; SCRIPT_BYTES] {
        &self.bytes
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn failed(&self) -> bool {
        self.failed
    }
    pub fn has_wild_record(&self) -> bool {
        self.wild_record.is_some()
    }
    pub fn clear_wild_record(&mut self) {
        self.wild_record = None;
    }
    /// Direct assignment of a failed native RecordEvent result sets the
    /// recording pointer to NULL (deferred events), unlike SetQuestLogEvent.
    pub fn clear_recording_pointer(&mut self) { self.failed = true; }

    pub fn record_wild_battle(&mut self, action_index: u16, defeated_species: u16, caught_species: u16, map_section: u8) -> bool {
        if self.failed || (defeated_species == 0 && caught_species == 0) {
            return false;
        }
        if let Some(start) = self.wild_record {
            if defeated_species != 0 {
                self.bytes[start + 4..start + 6].copy_from_slice(&defeated_species.to_le_bytes());
                self.bytes[start + 8] = self.bytes[start + 8].saturating_add(1).min(99);
            }
            if caught_species != 0 {
                self.bytes[start + 6..start + 8].copy_from_slice(&caught_species.to_le_bytes());
                self.bytes[start + 9] = self.bytes[start + 9].saturating_add(1).min(99);
            }
            self.bytes[start + 10] = map_section;
            self.last_event = Some((31, action_index));
            return true;
        }
        if self.cursor + COMMAND_SIZES[31] > SCRIPT_BYTES {
            return false;
        }
        let start = self.cursor;
        let mut payload = [0u8; 8];
        if defeated_species != 0 {
            payload[0..2].copy_from_slice(&defeated_species.to_le_bytes());
            payload[4] = 1;
        }
        if caught_species != 0 {
            payload[2..4].copy_from_slice(&caught_species.to_le_bytes());
            payload[5] = 1;
        }
        payload[6] = map_section;
        if !self.append(&Command::Event { header: 31, action_index, payloads: vec![payload.to_vec()] }) {
            return false;
        }
        self.wild_record = Some(start);
        self.last_event = Some((31, action_index));
        true
    }

    pub fn record_trainer_battle(&mut self, id: u16, action_index: u16, battle: TrainerBattle) -> bool {
        if matches!(id, 30 | 32 | 34) {
            return self.record_event(id, action_index, &battle.payload());
        }
        if id != 33 || self.failed || self.cursor + COMMAND_SIZES[33] > SCRIPT_BYTES { return false; }
        // Champion describes three narrative states from one six-byte payload;
        // its header count is two, without three separately encoded payloads.
        // Native writes only the low byte of its final word: preserve padding.
        let mut payload = Vec::with_capacity(6);
        payload.extend(battle.species_opponent.to_le_bytes());
        payload.extend(battle.species_player.to_le_bytes());
        payload.extend([battle.hp_fraction, self.bytes[self.cursor + 9]]);
        self.last_event = Some((id, action_index));
        self.append(&Command::Event { header: 0x2021, action_index, payloads: vec![payload] })
    }

    pub fn append(&mut self, command: &Command) -> bool {
        if self.failed {
            return false;
        }
        let Some(encoded) = command.encode() else {
            self.failed = true;
            return false;
        };
        if self.cursor + encoded.len() > SCRIPT_BYTES {
            self.failed = true;
            return false;
        }
        self.bytes[self.cursor..self.cursor + encoded.len()].copy_from_slice(&encoded);
        self.cursor += encoded.len();
        self.repeat=None;
        true
    }

    /// RecordEventHeader: same event at the same action index shares its
    /// header, and the sixth occurrence shifts out the oldest of five.
    /// Check room for one more payload even when that shift reuses storage,
    /// matching QL_IsRoomToSaveEvent's original overflow behavior.
    pub fn record_event(&mut self,id:u16,action_index:u16,payload:&[u8]) -> bool {
        if self.failed {return false;}
        let Some(&size)=COMMAND_SIZES.get(usize::from(id)) else {return false;};
        if id<3 || matches!(id,33|39|41) || payload.len()!=size-4 {
            return false;
        }
        // RecordEvent_UsedPkmnCenter drops repeats before checking room.
        let duplicate=self.last_event==Some((id,action_index));
        self.last_event=Some((id,action_index));
        if id==USED_CENTER_EVENT && duplicate {return true;}
        if let Some((start,old_id,old_index,count))=self.repeat {
            if old_id==id && old_index==action_index {
                if self.cursor+payload.len()>SCRIPT_BYTES {return false;}
                let new_count=(count+1).min(5);
                if count==5 {
                    self.bytes.copy_within(start+4+payload.len()..self.cursor,start+4);
                } else {self.cursor+=payload.len();}
                let dest=start+4+(new_count-1)*payload.len();
                self.bytes[dest..dest+payload.len()].copy_from_slice(payload);
                self.bytes[start..start+2].copy_from_slice(&(id|(((new_count-1) as u16)<<12)).to_le_bytes());
                self.repeat=Some((start,id,action_index,new_count));
                return true;
            }
        }
        // Event rejection leaves gQuestLogRecordingPointer at its old value;
        // unlike a failed action write, Finish may still append SceneEnd.
        if self.cursor+size>SCRIPT_BYTES {return false;}
        let start=self.cursor;
        if !self.append(&Command::Event {header:id,action_index,payloads:vec![payload.to_vec()]}) {return false;}
        self.repeat=Some((start,id,action_index,1));
        true
    }
}

/// Packed QuestLogObjectEventTemplate. Keep the raw word so even an imported
/// negative-zero coordinate round trips without losing its sign bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectTemplate(u32);
impl ObjectTemplate {
    pub fn from_bytes(bytes: [u8; 4]) -> Self {
        Self(u32::from_le_bytes(bytes))
    }
    pub fn bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
    /// SetNPCInitialCoordsAtScene stores 8-bit magnitudes and independent
    /// signs, not signed 8-bit coordinates. Overflow truncates as in C.
    pub fn capture(x: i16, y: i16, elevation: u8, movement_type: u8) -> Self {
        Self(
            u32::from(x.unsigned_abs() as u8)
                | (u32::from(x < 0) << 8)
                | (u32::from(y.unsigned_abs() as u8) << 9)
                | (u32::from(y < 0) << 17)
                | (u32::from(elevation & 0x3f) << 18)
                | (u32::from(movement_type) << 24),
        )
    }
    pub fn position(self) -> (i16, i16) {
        let x = (self.0 & 0xff) as i16;
        let y = ((self.0 >> 9) & 0xff) as i16;
        (
            if self.0 & (1 << 8) != 0 { -x } else { x },
            if self.0 & (1 << 17) != 0 { -y } else { y },
        )
    }
    pub fn elevation(self) -> u8 {
        ((self.0 >> 18) & 0x3f) as u8
    }
    pub fn movement_type(self) -> u8 {
        (self.0 >> 24) as u8
    }
}

/// Prepared native snapshot. The owner must first back up trainer rematches,
/// map layout and Pokémon counts into the native vars. Object records are
/// QuestLogObjectEvent bytes, not the larger live ObjectEvent struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneSnapshot {
    pub start_type: u8,
    pub map_group: u8,
    pub map_num: u8,
    pub warp_id: i8,
    pub x: i16,
    pub y: i16,
    pub objects: [[u8; OBJECT_EVENT_BYTES]; OBJECT_EVENT_COUNT],
    pub flags: [u8; FLAG_BYTES],
    pub vars: [u16; VAR_COUNT],
    pub templates: [ObjectTemplate; OBJECT_TEMPLATE_COUNT],
}
impl SceneSnapshot {
    /// Capture QL_RecordObjects' exact native physical-slot source. The field
    /// owner supplies the complete array; this does not synthesize live state.
    pub fn capture_native_objects(&mut self, objects: &crate::object_events::ObjectEvents) {
        self.capture_objects(&std::array::from_fn(|i|
            crate::quest_log_objects::ObjectState::from_native(objects.slots()[i])));
    }

    pub fn capture_objects(
        &mut self,
        objects: &[crate::quest_log_objects::ObjectState; OBJECT_EVENT_COUNT],
    ) {
        self.objects = std::array::from_fn(|i| {
            crate::quest_log_objects::ObjectRecord::capture(objects[i]).bytes()
        });
    }
    /// Objects/templates and location must be supplied by the field owner.
    /// Backups must already be prepared with prepare_scene_vars.
    pub fn capture_state(&mut self, flags: &crate::flags::FlagSet, vars: &crate::vars::VarStore) {
        self.flags = flags.native_snapshot();
        self.vars = vars.native_snapshot();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeScene {
    bytes: [u8; SCENE_BYTES],
}
impl NativeScene {
    /// QL_CopySaveState plus layout restoration. The owner must also restore
    /// its derived story mirrors, objects and Pokémon-count presentation.
    pub fn restore_state(
        &self,
        flags: &mut crate::flags::FlagSet,
        vars: &mut crate::vars::VarStore,
        trainer_rematches: &mut [u8; 100],
        map_header_layout: u16,
    ) -> u16 {
        flags.restore_native_snapshot(self.flags().try_into().unwrap());
        let snapshot = self.snapshot();
        vars.restore_native_snapshot(&snapshot.vars);
        restore_scene_backups(vars, trainer_rematches, map_header_layout)
    }
    /// ClearSavedScene followed by snapshot capture; action/event script
    /// starts entirely zeroed and is filled separately by the scene owner.
    pub fn capture(snapshot: &SceneSnapshot) -> Self {
        let mut bytes = [0; SCENE_BYTES];
        bytes[..4].copy_from_slice(&[
            snapshot.start_type,
            snapshot.map_group,
            snapshot.map_num,
            snapshot.warp_id as u8,
        ]);
        bytes[4..6].copy_from_slice(&snapshot.x.to_le_bytes());
        bytes[6..8].copy_from_slice(&snapshot.y.to_le_bytes());
        for (dst, src) in bytes[8..0x148]
            .chunks_exact_mut(OBJECT_EVENT_BYTES)
            .zip(&snapshot.objects)
        {
            dst.copy_from_slice(src);
        }
        bytes[0x148..0x268].copy_from_slice(&snapshot.flags);
        for (dst, value) in bytes[0x268..0x468].chunks_exact_mut(2).zip(snapshot.vars) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        for (dst, template) in bytes[0x468..0x568]
            .chunks_exact_mut(4)
            .zip(snapshot.templates)
        {
            dst.copy_from_slice(&template.bytes());
        }
        Self { bytes }
    }
    pub fn snapshot(&self) -> SceneSnapshot {
        SceneSnapshot {
            start_type: self.start_type(),
            map_group: self.bytes[1],
            map_num: self.bytes[2],
            warp_id: self.warp_id(),
            x: self.position().0,
            y: self.position().1,
            objects: std::array::from_fn(|i| {
                self.bytes[8 + i * OBJECT_EVENT_BYTES..8 + (i + 1) * OBJECT_EVENT_BYTES]
                    .try_into()
                    .unwrap()
            }),
            flags: self.flags().try_into().unwrap(),
            vars: std::array::from_fn(|i| {
                u16::from_le_bytes(self.bytes[0x268 + i * 2..0x26a + i * 2].try_into().unwrap())
            }),
            templates: std::array::from_fn(|i| {
                ObjectTemplate::from_bytes(
                    self.bytes[0x468 + i * 4..0x46c + i * 4].try_into().unwrap(),
                )
            }),
        }
    }
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self {
            bytes: bytes.try_into().ok()?,
        })
    }
    pub fn bytes(&self) -> &[u8; SCENE_BYTES] {
        &self.bytes
    }
    pub fn start_type(&self) -> u8 {
        self.bytes[0]
    }
    pub fn map(&self) -> (u8, u8) {
        (self.bytes[1], self.bytes[2])
    }
    pub fn warp_id(&self) -> i8 {
        self.bytes[3] as i8
    }
    pub fn position(&self) -> (i16, i16) {
        (
            i16::from_le_bytes(self.bytes[4..6].try_into().unwrap()),
            i16::from_le_bytes(self.bytes[6..8].try_into().unwrap()),
        )
    }
    pub fn object_events(&self) -> &[u8] {
        &self.bytes[8..0x148]
    }
    pub fn objects(&self) -> impl Iterator<Item = crate::quest_log_objects::ObjectRecord> + '_ {
        self.object_events()
            .chunks_exact(OBJECT_EVENT_BYTES)
            .map(|bytes| {
                crate::quest_log_objects::ObjectRecord::from_bytes(bytes.try_into().unwrap())
            })
    }
    pub fn flags(&self) -> &[u8] {
        &self.bytes[0x148..0x268]
    }
    pub fn vars(&self) -> impl Iterator<Item = u16> + '_ {
        self.bytes[0x268..0x468]
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn object_templates(&self) -> &[u8] {
        &self.bytes[0x468..0x568]
    }
    pub fn script(&self) -> &[u8] {
        &self.bytes[0x568..]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    Input,
    Graphics,
    Movement,
    Wait,
    SceneEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Keep the original header: native loaders mask the dispatch id but
    /// the movement loader compares the full header to QL_EVENT_MOVEMENT.
    Action {
        header: u16,
        duration: u16,
        data: [u8; 4],
    },
    Event {
        header: u16,
        action_index: u16,
        payloads: Vec<Vec<u8>>,
    },
}
impl Command {
    pub fn action_kind(&self) -> Option<ActionKind> {
        let Self::Action { header, .. } = self else {
            return None;
        };
        match header & EVENT_MASK {
            0 => Some(ActionKind::Input),
            1 => Some(ActionKind::Graphics),
            2 => Some(if *header == 2 {
                ActionKind::Movement
            } else {
                ActionKind::Graphics
            }),
            39 => Some(ActionKind::SceneEnd),
            41 => Some(ActionKind::Wait),
            _ => None,
        }
    }
    /// Append exactly the native command bytes; reject inconsistent event
    /// payload counts/sizes and actions that cannot fit their native format.
    pub fn encode(&self) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        match self {
            Self::Action {
                header,
                duration,
                data,
            } => {
                let kind = self.action_kind()?;
                out.extend(header.to_le_bytes());
                if kind == ActionKind::SceneEnd {
                    if *duration != 0 || *data != [0; 4] {
                        return None;
                    }
                } else {
                    out.extend(duration.to_le_bytes());
                    if kind == ActionKind::Wait {
                        if *data != [0; 4] {
                            return None;
                        }
                    } else {
                        out.extend(data);
                    }
                }
            }
            Self::Event {
                header,
                action_index,
                payloads,
            } => {
                let id = usize::from(header & EVENT_MASK);
                if !(3..=42).contains(&id) || id == 39 || id == 41 {
                    return None;
                }
                let count = if id == 33 {
                    1
                } else {
                    usize::from(header >> 12) + 1
                };
                let size = COMMAND_SIZES[id] - 4;
                if payloads.len() != count || payloads.iter().any(|p| p.len() != size) {
                    return None;
                }
                out.extend(header.to_le_bytes());
                out.extend(action_index.to_le_bytes());
                for payload in payloads {
                    out.extend(payload);
                }
            }
        }
        Some(out)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseStop {
    CommandLimit,
    EndOfData,
    Truncated,
    InvalidId,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedScript {
    pub commands: Vec<Command>,
    pub consumed: usize,
    pub stop: ParseStop,
}

/// Mirrors ReadQuestLogScriptFromSav1's 32-command scan. SceneEnd is an
/// action for the playback runner, not a terminator for this scan. Padding
/// zeros decode as Input commands just as in the retail field-state fixture.
pub fn decode_script(bytes: &[u8]) -> DecodedScript {
    let bytes = &bytes[..bytes.len().min(SCRIPT_BYTES)];
    let mut result = DecodedScript {
        commands: Vec::new(),
        consumed: 0,
        stop: ParseStop::CommandLimit,
    };
    for _ in 0..MAX_COMMANDS {
        let at = result.consumed;
        if at == bytes.len() {
            result.stop = ParseStop::EndOfData;
            break;
        }
        if at + 2 > bytes.len() {
            result.stop = ParseStop::Truncated;
            break;
        }
        let header = u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let id = usize::from(header & EVENT_MASK);
        let Some(&base) = COMMAND_SIZES.get(id) else {
            result.stop = ParseStop::InvalidId;
            break;
        };
        let action = matches!(id, 0 | 1 | 2 | 39 | 41);
        // Champion uses the count nibble as battle flavor bits; QL_SkipCommand
        // explicitly ignores it when computing the stored payload length.
        let count = if action || id == 33 {
            1
        } else {
            usize::from(header >> 12) + 1
        };
        let size = if action { base } else { 4 + (base - 4) * count };
        if at + size > bytes.len() {
            result.stop = ParseStop::Truncated;
            break;
        }
        let word = |offset: usize| u16::from_le_bytes([bytes[at + offset], bytes[at + offset + 1]]);
        let command = if action {
            Command::Action {
                header,
                duration: if id == 39 { 0 } else { word(2) },
                data: if id == 39 || id == 41 {
                    [0; 4]
                } else {
                    bytes[at + 4..at + 8].try_into().unwrap()
                },
            }
        } else {
            let payload_size = base - 4;
            let payloads = (0..count)
                .map(|i| bytes[at + 4 + i * payload_size..at + 4 + (i + 1) * payload_size].to_vec())
                .collect();
            Command::Event {
                header,
                action_index: word(2),
                payloads,
            }
        };
        result.commands.push(command);
        result.consumed += size;
    }
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn departure_table_preserves_all_native_pairs_and_first_match() {
        let pairs=super::departure_locations();
        assert_eq!(pairs.len(),51);
        for (i,pair) in pairs.iter().enumerate() {
            assert_eq!(usize::from(pair.id),i);
            assert!(super::native_map_section(&pair.inside).is_some(),"{}",pair.inside);
            assert!(super::native_map_section(&pair.outside).is_some(),"{}",pair.outside);
            let first=pairs.iter().find(|p|p.inside==pair.inside).unwrap();
            assert_eq!(super::indoor_departure_entrance(&pair.inside,0),Some(u16::from(first.id)));
        }
        assert_eq!(super::indoor_departure_entrance("CeladonCity_GameCorner",35),None);
        assert_eq!(super::indoor_departure_entrance("CeladonCity_GameCorner",0),Some(32));
        assert_eq!(super::indoor_departure_entrance("PalletTown_PlayersHouse_2F",0),None);
    }

    #[test]
    fn departure_exits_use_native_border_coords_and_shared_entrances() {
        use super::{departed_location,native_map_section};
        for (map,coords,entry,location,section_map) in [
            ("Route2_ViridianForest_SouthEntrance",(1,1),5,5,"Route2"),
            ("Route2_ViridianForest_NorthEntrance",(1,1),5,6,"Route2"),
            ("Route22",(1,1),3,3,"Route22_NorthEntrance"),
            ("Route23",(1,1),3,4,"Route22_NorthEntrance"),
            ("Route10",(15,26),22,22,"RockTunnel_1F"),
            ("Route10",(15,64),22,23,"RockTunnel_1F"),
            ("Route20",(67,15),42,42,"SeafoamIslands_1F"),
            ("Route20",(79,21),42,43,"SeafoamIslands_1F"),
        ] {
            let event=departed_location(map,coords,entry).unwrap();
            assert_eq!(event.location,location);
            assert_eq!(u16::from(event.map_section),native_map_section(section_map).unwrap());
            assert_eq!(event.payload(),[event.map_section,location]);
        }
        assert_eq!(departed_location("Route10",(8,19),22).unwrap().location,23,
            "unbordered asset coords are not PlayerGetDestCoords");
        assert_eq!(departed_location("Route1",(1,1),0),None);
        assert_eq!(departed_location("PalletTown",(1,1),u16::MAX),None);
    }
    use super::*;

    #[test]
    fn arrival_sections_use_native_ids_and_exact_map_metadata() {
        assert_eq!(native_map_section("PalletTown"),Some(88));
        assert_eq!(native_map_section("ViridianCity"),Some(89));
        assert_eq!(native_map_section("Route1"),Some(101));
        assert_eq!(native_map_section("SixIsland"),Some(149));
        assert_eq!(native_map_section("SevenIsland"),Some(148));
        assert_eq!(native_map_section("ViridianCity_UnknownRoom"),None,
            "an unsupported map must not inherit a display-prefix guess");
        assert!(records_arrival_flag("FLAG_WORLD_MAP_VIRIDIAN_CITY"));
        assert!(records_arrival_flag("FLAG_WORLD_MAP_SIX_ISLAND"));
        assert!(!records_arrival_flag("FLAG_WORLD_MAP_PALLET_TOWN"));
        assert!(!records_arrival_flag("FLAG_WORLD_MAP_ROUTE_1"));
    }

    #[test]
    fn used_item_native_header_repeat_shift_and_index_split() {
        let mut writer=ScriptWriter::default();
        for item in [42,43,42,43,42,43] {
            assert!(writer.record_event(USED_ITEM_EVENT,2,&UsedItem {item,species:0xffff,param:0xffff}.payload()));
        }
        // Native count4 header means five occurrences, not four. Sixth use
        // drops the oldest; the remaining record still occupies 34 bytes.
        let mut expected=vec![4,0x40,2,0];
        for item in [43,42,43,42,43] {expected.extend([item,0,255,255,255,255]);}
        assert_eq!(writer.cursor(),34);
        assert_eq!(&writer.bytes()[..34],expected);
        assert!(writer.record_event(4,3,&[42,0,255,255,255,255]));
        assert_eq!(&writer.bytes()[34..44],&[4,0,3,0,42,0,255,255,255,255]);
        let decoded=decode_script(&writer.bytes()[..44]);
        let Command::Event {payloads,..}=&decoded.commands[0] else {panic!("used-item event");};
        assert_eq!(payloads.iter().map(|p|UsedItem::from_payload(p).unwrap().item).collect::<Vec<_>>(),[43,42,43,42,43]);
        assert_eq!(UsedItem::from_payload(&[1,0,25,0,0x34,0x12]),Some(UsedItem {item:1,species:25,param:0x1234}));
        assert_eq!(UsedItem::from_payload(&[1,2]),None);
    }

    #[test]
    fn trainer_battle_native_payload_order_champion_count_and_null_assignment() {
        let battle = TrainerBattle { trainer_id: 0x1234, species_opponent: 150,
            species_player: 6, hp_fraction: 2, map_section: 88 };
        assert_eq!(battle.payload(), [150, 0, 6, 0, 0x34, 0x12, 88, 2]);
        for id in [30, 32, 34] {
            let mut writer = ScriptWriter::default();
            assert!(writer.record_trainer_battle(id, 7, battle));
            assert_eq!(&writer.bytes()[..12], &[id as u8, 0, 7, 0, 150, 0, 6, 0, 0x34, 0x12, 88, 2]);
        }
        let mut writer = ScriptWriter::default(); writer.bytes[9] = 0xab;
        assert!(writer.record_trainer_battle(33, 7, battle));
        assert_eq!(&writer.bytes()[..10], &[33, 32, 7, 0, 150, 0, 6, 0, 2, 0xab]);
        let decoded = decode_script(&writer.bytes()[..10]);
        assert_eq!(decoded.commands.len(), 1);
        assert_eq!(decoded.commands[0].encode().unwrap(), writer.bytes()[..10]);
        for _ in 0..121 { assert!(writer.append(&Command::Action { header: 39, duration: 0, data: [0; 4] })); }
        assert_eq!(writer.cursor(), 252);
        assert!(!writer.record_trainer_battle(33, 8, battle));
        assert!(!writer.failed(), "raw event failure retains the pointer until its caller assigns NULL");
        writer.clear_recording_pointer();
        assert!(!writer.append(&Command::Action { header: 39, duration: 0, data: [0; 4] }));
        assert_eq!(writer.cursor(), 252);
    }

    #[test]
    fn champion_padding_and_script_match_retail_deferred_cpu_fixture() {
        let mut writer = ScriptWriter::default();
        writer.append(&Command::Action { header: 2, duration: 0, data: [0; 4] });
        writer.append(&Command::Action { header: 0, duration: 0, data: [0; 4] });
        writer.bytes[25] = 0xab;
        assert!(writer.record_trainer_battle(33, 2, TrainerBattle { trainer_id: 0x1234,
            species_opponent: 150, species_player: 6, hp_fraction: 2, map_section: 88 }));
        writer.append(&Command::Action { header: 41, duration: 1, data: [0; 4] });
        writer.append(&Command::Action { header: 0, duration: 0xffff, data: [0; 4] });
        writer.append(&Command::Action { header: 39, duration: 0, data: [0; 4] });
        assert_eq!(writer.bytes(), include_bytes!("../../../docs/regression-quest-log-deferred-rom/champion_padding-script.bin"));
    }

    #[test]
    fn event_repeat_shift_checks_room_even_when_its_size_would_stay_fixed() {
        let mut writer=ScriptWriter::default();
        for _ in 0..111 {assert!(writer.append(&Command::Action {header:39,duration:0,data:[0;4]}));}
        for _ in 0..5 {assert!(writer.record_event(4,2,&[43,0,255,255,255,255]));}
        assert_eq!(writer.cursor(),256);
        let before=*writer.bytes();
        assert!(!writer.record_event(4,2,&[42,0,255,255,255,255]));
        assert!(!writer.failed(),"an event failure does not null the recording pointer");assert_eq!(writer.bytes(),&before);
        assert!(!writer.append(&Command::Action {header:39,duration:0,data:[0;4]}));
    }

    #[test]
    fn event_failure_preserves_pointer_for_native_scene_end_and_center_repeats_are_dropped() {
        let mut writer=ScriptWriter::default();
        for _ in 0..123 {assert!(writer.append(&Command::Action {header:39,duration:0,data:[0;4]}));}
        assert!(writer.record_event(USED_CENTER_EVENT,2,&[]));assert_eq!(writer.cursor(),250);
        let before=*writer.bytes();assert!(writer.record_event(USED_CENTER_EVENT,2,&[]));
        assert_eq!(writer.bytes(),&before,"center never writes a repeat-count header");
        assert!(!writer.record_event(4,2,&[43,0,255,255,255,255]));
        assert!(!writer.failed());assert_eq!(writer.cursor(),250);
        assert!(writer.append(&Command::Action {header:39,duration:0,data:[0;4]}));
        assert_eq!(&writer.bytes()[250..252],&[39,0]);
    }
    #[test]
    fn saved_scene_bank_preserves_retail_bytes_and_native_sorted_cursor() {
        let bytes=include_bytes!("../../../docs/regression-quest-log-rom/pallet_scene.bin");
        let scene=NativeScene::from_bytes(bytes).unwrap();
        let mut bank=SceneBank::default();bank.begin(scene.clone());bank.end_scene();
        let saved=SavedScenes::from_bank(&bank);
        assert_eq!(&saved.bytes()[..SCENE_BYTES],bytes);
        assert_eq!(saved.bank().scenes()[0],scene);
        assert_eq!(saved.bank().next_scene(),1);
        let json=serde_json::to_string(&saved).unwrap();
        assert_eq!(serde_json::from_str::<SavedScenes>(&json).unwrap(),saved);
        assert!(serde_json::from_str::<SavedScenes>("[0,0]").is_err());
        assert!(serde_json::from_str::<SavedScenes>("[]").is_err());
    }

    #[test]
    fn scene_backups_use_four_rematch_words_and_restore_ready_values_as_30() {
        let mut vars = crate::vars::VarStore::new();
        vars.set("VAR_RESULT", 77);
        let mut rematches = [0u8; 100];
        for id in [0, 15, 16, 31, 32, 47, 48, 63, 64, 99] {
            rematches[id] = id as u8 + 1;
        }
        prepare_scene_vars(&mut vars, 6, 420, &rematches, 0x1234);
        assert_eq!(vars.get("VAR_QUEST_LOG_MON_COUNTS"), 0x61a4);
        assert_eq!(scene_pokemon_counts(&vars), (6, 420));
        for name in [
            "VAR_QLBAK_TRAINER_REMATCHES",
            "VAR_0x40AB",
            "VAR_0x40AC",
            "VAR_0x40AD",
        ] {
            assert_eq!(vars.get(name), 0x8001);
        }
        assert_eq!(vars.get("VAR_QLBAK_MAP_LAYOUT"), 0x1234);
        let mut restored = [99u8; 100];
        assert_eq!(restore_scene_backups(&vars, &mut restored, 78), 0x1234);
        for id in 0..64 {
            assert_eq!(restored[id], if rematches[id] == 0 { 0 } else { 30 });
        }
        assert_eq!(&restored[64..], &[99; 36]);
        assert_eq!(vars.get("VAR_RESULT"), 77);
        prepare_scene_vars(&mut vars, 0, 0, &[0; 100], 0);
        assert_eq!(restore_scene_backups(&vars, &mut restored, 78), 78);
        assert_eq!(&restored[..64], &[0; 64]);
        assert_eq!(&restored[64..], &[99; 36]);
        assert_eq!(scene_pokemon_counts(&vars), (0, 0));
    }

    #[test]
    fn state_capture_and_restore_preserve_native_and_special_lifetimes() {
        let scene = NativeScene::from_bytes(include_bytes!(
            "../../../docs/regression-quest-log-rom/pallet_scene.bin"
        ))
        .unwrap();
        let mut flags = crate::flags::FlagSet::new();
        flags.restore_native_snapshot(scene.flags().try_into().unwrap());
        flags.set("FLAG_DONT_SHOW_MAP_NAME_POPUP");
        let mut vars = crate::vars::VarStore::new();
        vars.restore_native_snapshot(&scene.snapshot().vars);
        vars.set("VAR_RESULT", 7);
        vars.set("PORT_EXTRA", 42);
        prepare_scene_vars(&mut vars, 0, 0, &[0; 100], 78);
        let mut captured = scene.snapshot();
        captured.capture_state(&flags, &vars);
        assert_eq!(captured.flags.as_slice(), scene.flags());
        assert_eq!(captured.vars.as_slice(), scene.vars().collect::<Vec<_>>());
        assert_eq!(
            &NativeScene::capture(&captured).bytes()[..0x568],
            &scene.bytes()[..0x568]
        );
        flags.clear("FLAG_SYS_QL_DEPARTED");
        flags.set("FLAG_TEMP_1");
        vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 0);
        vars.set("VAR_TEMP_1", 9);
        let mut rematches = [99; 100];
        assert_eq!(
            scene.restore_state(&mut flags, &mut vars, &mut rematches, 9),
            78
        );
        assert_eq!(flags.get("FLAG_SYS_QL_DEPARTED"), Some(true));
        assert_eq!(flags.get("FLAG_TEMP_1"), Some(false));
        assert_eq!(flags.get("FLAG_DONT_SHOW_MAP_NAME_POPUP"), Some(true));
        assert_eq!(vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER"), 500);
        assert_eq!(vars.get("VAR_TEMP_1"), 0);
        assert_eq!(vars.get("VAR_RESULT"), 7);
        assert_eq!(vars.get("PORT_EXTRA"), 42);
        assert_eq!(&rematches[..64], &[0; 64]);
        assert_eq!(&rematches[64..], &[99; 36]);
    }

    #[test]
    fn template_coordinates_follow_native_sign_magnitude_bitfields() {
        let template = ObjectTemplate::capture(-1, -2, 5, 16);
        assert_eq!(template.bytes(), [0x01, 0x05, 0x16, 0x10]);
        assert_eq!(template.position(), (-1, -2));
        assert_eq!(template.elevation(), 5);
        assert_eq!(template.movement_type(), 16);
        let template = ObjectTemplate::capture(-255, 128, 63, 0xab);
        assert_eq!(template.bytes(), [0xff, 0x01, 0xfd, 0xab]);
        assert_eq!(template.position(), (-255, 128));
        // ARM's int promotion permits negating -32768; the 8-bit magnitude
        // assignment then truncates. Elevation is a six-bit assignment.
        let overflow = ObjectTemplate::capture(i16::MIN, 511, 0xff, 255);
        assert_eq!(overflow.bytes(), [0x00, 0xff, 0xfd, 0xff]);
        assert_eq!(overflow.position(), (0, 255));
        assert_eq!(overflow.elevation(), 63);
        let negative_zero = ObjectTemplate::from_bytes([0, 1, 2, 0]);
        assert_eq!(negative_zero.position(), (0, 0));
        assert_eq!(negative_zero.bytes(), [0, 1, 2, 0]);
        for coordinate in i16::MIN..=i16::MAX {
            let template = ObjectTemplate::capture(coordinate, coordinate, 0, 0);
            let magnitude = (i32::from(coordinate).abs() % 256) as i16;
            let restored = if coordinate < 0 {
                -magnitude
            } else {
                magnitude
            };
            assert_eq!(template.position(), (restored, restored));
        }
    }

    #[test]
    fn captured_retail_snapshot_rebuilds_the_entire_scene_with_its_script() {
        let bytes = include_bytes!("../../../docs/regression-quest-log-rom/pallet_scene.bin");
        let original = NativeScene::from_bytes(bytes).unwrap();
        let snapshot = original.snapshot();
        assert_eq!(
            (snapshot.start_type, snapshot.map_group, snapshot.map_num),
            (2, 3, 0)
        );
        assert_eq!((snapshot.warp_id, snapshot.x, snapshot.y), (0, 6, 7));
        for (template, expected) in
            snapshot.templates[..3]
                .iter()
                .zip([(5, 15, 3, 7), (13, 17, 3, 2), (10, 8, 3, 7)])
        {
            assert_eq!(template.position(), (expected.0, expected.1));
            assert_eq!(template.elevation(), expected.2);
            assert_eq!(template.movement_type(), expected.3);
            assert_eq!(
                ObjectTemplate::capture(expected.0, expected.1, expected.2, expected.3),
                *template
            );
        }
        let captured = NativeScene::capture(&snapshot);
        assert_eq!(&captured.bytes()[..0x568], &bytes[..0x568]);
        assert_eq!(captured.script(), &[0; SCRIPT_BYTES]);
        let mut bank = SceneBank::default();
        bank.begin(captured);
        bank.update_script(original.script().try_into().unwrap());
        assert_eq!(bank.scenes()[0].bytes(), bytes);
    }

    #[test]
    fn snapshot_capture_keeps_all_native_slots_and_signed_metadata() {
        let mut snapshot = NativeScene::from_bytes(&[0; SCENE_BYTES])
            .unwrap()
            .snapshot();
        snapshot.start_type = 1;
        snapshot.map_group = 9;
        snapshot.map_num = 255;
        snapshot.warp_id = -1;
        snapshot.x = i16::MIN;
        snapshot.y = i16::MAX;
        snapshot.objects[15] = [0xab; OBJECT_EVENT_BYTES];
        snapshot.flags[287] = 0x80;
        snapshot.vars[255] = 0x1234;
        snapshot.templates[63] = ObjectTemplate::capture(-255, 255, 63, 255);
        let captured = NativeScene::capture(&snapshot);
        assert_eq!(&captured.bytes()[..8], &[1, 9, 255, 255, 0, 128, 255, 127]);
        assert_eq!(&captured.bytes()[0x134..0x148], &[0xab; 20]);
        assert_eq!(captured.bytes()[0x267], 0x80);
        assert_eq!(&captured.bytes()[0x466..0x468], &[0x34, 0x12]);
        assert_eq!(&captured.bytes()[0x564..0x568], &[0xff, 0xff, 0xfd, 0xff]);
        assert_eq!(captured.snapshot(), snapshot);
    }
    fn tagged_scene(tag: u8) -> NativeScene {
        let mut bytes = *include_bytes!("../../../docs/regression-quest-log-rom/pallet_scene.bin");
        bytes[2] = tag;
        NativeScene::from_bytes(&bytes).unwrap()
    }
    #[test]
    fn scene_ring_retains_the_latest_four_and_saves_in_native_order() {
        let mut bank = SceneBank::default();
        for tag in 0..6 {
            bank.begin(tagged_scene(tag));
            bank.end_scene();
        }
        assert_eq!(bank.next_scene(), 2);
        assert_eq!(bank.scenes().each_ref().map(|s| s.map().1), [4, 5, 2, 3]);
        bank.sort_for_save();
        assert_eq!(bank.scenes().each_ref().map(|s| s.map().1), [2, 3, 4, 5]);
        assert_eq!(bank.next_scene(), 0);
        for (scene, tag) in bank.scenes().iter().zip(2..6) {
            assert_eq!(
                scene.bytes(),
                tagged_scene(tag).bytes(),
                "all snapshots/script bytes preserved"
            );
        }
        bank.begin(tagged_scene(6));
        bank.end_scene();
        bank.sort_for_save();
        assert_eq!(bank.scenes().each_ref().map(|s| s.map().1), [3, 4, 5, 6]);
    }
    #[test]
    fn partial_and_empty_banks_pack_only_nonzero_start_types() {
        let mut bank = SceneBank::default();
        bank.sort_for_save();
        assert_eq!(bank.next_scene(), 0);
        bank.begin(tagged_scene(7));
        bank.end_scene();
        bank.sort_for_save();
        assert_eq!(bank.next_scene(), 1);
        assert_eq!(bank.scenes()[0].map().1, 7);
        assert!(bank.scenes()[1..]
            .iter()
            .all(|s| s.bytes().iter().all(|b| *b == 0)));
        let restored = SceneBank::from_bytes(&bank.bytes(), 1).unwrap();
        assert_eq!(restored, bank);
        assert!(SceneBank::from_bytes(&bank.bytes(), 4).is_none());
    }
    #[test]
    fn script_updates_change_only_the_current_scene_script() {
        let mut bank = SceneBank::default();
        bank.begin(tagged_scene(1));
        let original = bank.scenes()[0].bytes()[..0x568].to_vec();
        let mut writer = ScriptWriter::default();
        assert!(writer.append(&Command::Action {
            header: 39,
            duration: 0,
            data: [0; 4]
        }));
        bank.update_script(writer.bytes());
        assert_eq!(bank.scenes()[0].bytes()[..0x568], original);
        assert_eq!(bank.scenes()[0].script(), writer.bytes());
        assert!(bank.scenes()[1..].iter().all(|s| s.start_type() == 0));
    }
    #[test]
    fn party_start_gate_preserves_center_and_progression_exceptions() {
        for game_clear in [false, true] {
            for link_rs in [false, true] {
                assert!(party_action_blocks_scene_start(
                    11, game_clear, link_rs, false
                ));
                assert!(party_action_blocks_scene_start(
                    36, game_clear, link_rs, false
                ));
                assert_eq!(
                    party_action_blocks_scene_start(3, game_clear, link_rs, false),
                    !game_clear
                );
                assert_eq!(
                    party_action_blocks_scene_start(31, game_clear, link_rs, false),
                    !game_clear
                );
                assert_eq!(
                    party_action_blocks_scene_start(34, game_clear, link_rs, true),
                    !game_clear
                );
                assert!(
                    !party_action_blocks_scene_start(34, game_clear, link_rs, false),
                    "story trainer may start"
                );
                for event in [4, 5, 6, 7, 8, 9, 10, 22, 25, 26] {
                    assert_eq!(
                        party_action_blocks_scene_start(event, game_clear, link_rs, false),
                        !link_rs
                    );
                }
                for event in [27, 30, 32, 33, 35, 37, 38, 40, 42] {
                    assert!(!party_action_blocks_scene_start(
                        event, game_clear, link_rs, false
                    ));
                }
            }
        }
    }
    #[test]
    fn native_write_bounds_are_atomic_and_failed_pointer_is_sticky() {
        let input = Command::Action {
            header: 0,
            duration: 0,
            data: [0; 4],
        };
        let mut writer = ScriptWriter::default();
        for _ in 0..31 {
            assert!(writer.append(&input));
        }
        let before = *writer.bytes();
        assert!(!writer.append(&Command::Event {
            header: 34,
            action_index: 31,
            payloads: vec![vec![0; 8]]
        }));
        assert_eq!(writer.bytes(), &before);
        assert_eq!(writer.cursor(), 248);
        assert!(!writer.append(&Command::Action {
            header: 39,
            duration: 0,
            data: [0; 4]
        }));
        assert_eq!(
            writer.cursor(),
            248,
            "NULL cursor cannot recover with a smaller command"
        );
    }
    #[test]
    fn a_command_can_end_exactly_at_the_native_script_boundary() {
        let mut writer = ScriptWriter::default();
        for _ in 0..32 {
            assert!(writer.append(&Command::Action {
                header: 0,
                duration: 0,
                data: [0; 4]
            }));
        }
        assert_eq!(writer.cursor(), 256);
        assert!(!writer.failed());
        assert!(!writer.append(&Command::Action {
            header: 39,
            duration: 0,
            data: [0; 4]
        }));
    }
    #[test]
    fn actions_keep_native_byte_order_and_scene_end_is_not_scan_end() {
        let bytes = [2, 0, 0x34, 0x12, 7, 9, 3, 0x10, 39, 0, 41, 0, 1, 0];
        let parsed = decode_script(&bytes);
        assert_eq!(parsed.commands.len(), 3);
        assert_eq!(parsed.stop, ParseStop::EndOfData);
        assert_eq!(
            parsed.commands[0],
            Command::Action {
                header: 2,
                duration: 0x1234,
                data: [7, 9, 3, 0x10]
            }
        );
        assert_eq!(parsed.commands[2].action_kind(), Some(ActionKind::Wait));
        assert_eq!(
            parsed
                .commands
                .iter()
                .flat_map(|c| c.encode().unwrap())
                .collect::<Vec<_>>(),
            bytes
        );
    }
    #[test]
    fn repeated_events_and_champion_flavor_headers_have_different_lengths() {
        let repeated = Command::Event {
            header: 0x2004,
            action_index: 0x1234,
            payloads: vec![vec![1; 6], vec![2; 6], vec![3; 6]],
        };
        let champion = Command::Event {
            header: 0xf021,
            action_index: 9,
            payloads: vec![vec![4; 6]],
        };
        let mut bytes = repeated.encode().unwrap();
        bytes.extend(champion.encode().unwrap());
        assert_eq!(bytes.len(), 32);
        assert_eq!(decode_script(&bytes).commands, vec![repeated, champion]);
    }
    #[test]
    fn short_and_invalid_records_stop_without_consuming_a_partial_command() {
        assert_eq!(decode_script(&[43, 0]).stop, ParseStop::InvalidId);
        let parsed = decode_script(&[39, 0, 2, 0, 1]);
        assert_eq!(parsed.consumed, 2);
        assert_eq!(parsed.stop, ParseStop::Truncated);
        assert!(Command::Event {
            header: 4,
            action_index: 0,
            payloads: vec![vec![0; 5]]
        }
        .encode()
        .is_none());
    }
    #[test]
    fn native_movement_loader_compares_the_whole_header() {
        let parsed = decode_script(&[2, 0x10, 0, 0, 0, 0, 0, 1]);
        assert_eq!(parsed.commands[0].action_kind(), Some(ActionKind::Graphics));
        assert_eq!(
            parsed.commands[0].encode().unwrap(),
            [2, 0x10, 0, 0, 0, 0, 0, 1]
        );
    }
    #[test]
    fn retail_pallet_scene_preserves_snapshots_and_native_scan_limit() {
        let bytes = include_bytes!("../../../docs/regression-quest-log-rom/pallet_scene.bin");
        let scene = NativeScene::from_bytes(bytes).unwrap();
        assert_eq!(scene.start_type(), 2);
        assert_eq!(scene.map(), (3, 0));
        assert_eq!(scene.position(), (6, 7));
        assert_eq!(scene.warp_id(), 0);
        assert_eq!(scene.object_events().len(), 320);
        assert_eq!(scene.flags().len(), 288);
        assert_eq!(scene.vars().count(), 256);
        let vars: Vec<_> = scene.vars().collect();
        assert_eq!(vars[0x25], 500); // VAR_MASSAGE_COOLDOWN_STEP_COUNTER
        assert_eq!(vars[0x56], 1); // VAR_MAP_SCENE_PALLET_TOWN_PLAYERS_HOUSE_2F
        assert_eq!(vars[0xae], 78); // VAR_QLBAK_MAP_LAYOUT
        assert_eq!(scene.object_templates().len(), 256);
        assert_eq!(scene.bytes().as_slice(), bytes);
        let parsed = decode_script(scene.script());
        assert_eq!(
            (parsed.commands.len(), parsed.consumed, parsed.stop),
            (32, 254, ParseStop::CommandLimit)
        );
        assert_eq!(
            parsed.commands[2],
            Command::Event {
                header: 35,
                action_index: 2,
                payloads: vec![vec![88, 0]]
            }
        );
        assert_eq!(
            parsed.commands[5],
            Command::Action {
                header: 2,
                duration: 127,
                data: [2, 0, 3, 16]
            }
        );
        let encoded: Vec<_> = parsed
            .commands
            .iter()
            .flat_map(|c| c.encode().unwrap())
            .collect();
        assert_eq!(encoded, scene.script()[..254]);
    }
}
