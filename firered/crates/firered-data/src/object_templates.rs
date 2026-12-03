//! SaveBlock1.objectEventTemplates (offset 0x8E0): 64 full 0x18-byte
//! ObjectEventTemplate records. Unlike Quest Log's four-byte compression,
//! these include graphics, the normal/clone union, script and flag IDs.
//! Layout: include/global.fieldmap.h; mutations: src/overworld.c and
//! src/event_object_movement.c in the native game.

pub const TEMPLATE_SIZE: usize = 0x18;
pub const TEMPLATE_COUNT: usize = 64;
pub const BLOCK_SIZE: usize = TEMPLATE_SIZE * TEMPLATE_COUNT;

/// Keep padding and the union verbatim; cloning a template must not reinterpret
/// its normal-object fields as clone-target data or discard unknown bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Template([u8; TEMPLATE_SIZE]);

impl Template {
    pub fn from_bytes(bytes: [u8; TEMPLATE_SIZE]) -> Self {
        Self(bytes)
    }
    pub fn bytes(self) -> [u8; TEMPLATE_SIZE] {
        self.0
    }
    pub fn local_id(self) -> u8 {
        self.0[0]
    }
    pub fn graphics_id(self) -> u8 {
        self.0[1]
    }
    pub fn kind(self) -> u8 {
        self.0[2]
    }
    pub fn position(self) -> (i16, i16) {
        (
            i16::from_le_bytes([self.0[4], self.0[5]]),
            i16::from_le_bytes([self.0[6], self.0[7]]),
        )
    }
    pub fn script(self) -> u32 {
        u32::from_le_bytes(self.0[16..20].try_into().unwrap())
    }
    pub fn flag_id(self) -> u16 {
        u16::from_le_bytes([self.0[20], self.0[21]])
    }
    /// normal.trainerType also stores a falling boulder's reveal flag.
    pub fn trainer_type(self) -> u16 {
        u16::from_le_bytes([self.0[12], self.0[13]])
    }
    pub fn set_position(&mut self, x: i16, y: i16) {
        self.0[4..6].copy_from_slice(&x.to_le_bytes());
        self.0[6..8].copy_from_slice(&y.to_le_bytes());
    }
    pub fn set_script(&mut self, pointer: u32) {
        self.0[16..20].copy_from_slice(&pointer.to_le_bytes());
    }
    /// SetObjEventTemplateMovementType writes normal.movementType at byte 9;
    /// C does not branch on kind here. Preserve the rest of the union.
    pub fn set_movement_type(&mut self, value: u8) {
        self.0[9] = value;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTemplates(Box<[Template; TEMPLATE_COUNT]>);

impl Default for ObjectTemplates {
    fn default() -> Self {
        Self(
            vec![Template::default(); TEMPLATE_COUNT]
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
        )
    }
}

impl ObjectTemplates {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != BLOCK_SIZE {
            return Err("object templates must occupy 0x600 bytes");
        }
        let slots: Vec<Template> = (0..TEMPLATE_COUNT)
            .map(|i| {
                Template::from_bytes(
                    bytes[i * TEMPLATE_SIZE..(i + 1) * TEMPLATE_SIZE]
                        .try_into()
                        .unwrap(),
                )
            })
            .collect();
        Ok(Self(
            slots
                .into_boxed_slice()
                .try_into()
                .unwrap_or_else(|_| unreachable!()),
        ))
    }
    pub fn bytes(&self) -> [u8; BLOCK_SIZE] {
        let mut bytes = [0; BLOCK_SIZE];
        for (i, template) in self.0.iter().enumerate() {
            bytes[i * TEMPLATE_SIZE..(i + 1) * TEMPLATE_SIZE].copy_from_slice(&template.bytes());
        }
        bytes
    }
    pub fn slots(&self) -> &[Template; TEMPLATE_COUNT] {
        &self.0
    }
    pub fn slots_mut(&mut self) -> &mut [Template; TEMPLATE_COUNT] {
        &mut self.0
    }
    /// The native template writers scan all 64 slots and change the first
    /// matching localId, including zero; they do not renumber or deduplicate.
    pub fn set_coordinates(&mut self, local_id: u8, x: i16, y: i16) -> bool {
        let Some(template) = self.0.iter_mut().find(|t| t.local_id() == local_id) else {
            return false;
        };
        template.set_position(x, y);
        true
    }
    pub fn set_movement_type(&mut self, local_id: u8, value: u8) -> bool {
        let Some(template) = self.0.iter_mut().find(|t| t.local_id() == local_id) else {
            return false;
        };
        template.set_movement_type(value);
        true
    }
    /// Continue's LoadSaveblockObjEventScripts refreshes script pointers in
    /// slot order. Coordinates, graphics, union fields and flags stay saved.
    /// Callers provide all 64 pointer words read from the reference table.
    pub fn refresh_scripts(&mut self, scripts: &[u32; TEMPLATE_COUNT]) {
        for (template, pointer) in self.0.iter_mut().zip(scripts) {
            template.set_script(*pointer);
        }
    }
}

/// Original header bytes include script pointers and clone union fields.
#[derive(serde::Deserialize)]
struct Header {
    objects: Vec<[u8; TEMPLATE_SIZE]>,
    scripts: Option<Vec<u32>>,
}
fn headers() -> &'static std::collections::BTreeMap<String, Header> {
    static HEADERS: std::sync::OnceLock<std::collections::BTreeMap<String, Header>> = std::sync::OnceLock::new();
    HEADERS.get_or_init(|| serde_json::from_str(include_str!("../../../assets/object_template_headers.json"))
        .expect("verified native object headers"))
}
pub fn movement_type_number(name: &str) -> Option<u8> {
    static TYPES: std::sync::OnceLock<std::collections::BTreeMap<String, u8>> = std::sync::OnceLock::new();
    TYPES.get_or_init(|| serde_json::from_str(include_str!("../../../assets/object_movement_types.json"))
        .expect("native movement IDs")).get(name).copied()
        .or_else(|| name.strip_prefix("0x").and_then(|n| u8::from_str_radix(n, 16).ok()))
        .or_else(|| name.parse().ok())
}
pub fn movement_type_name(value: u8) -> Option<&'static str> {
    static TYPES: std::sync::OnceLock<std::collections::BTreeMap<String, u8>> = std::sync::OnceLock::new();
    TYPES.get_or_init(|| serde_json::from_str(include_str!("../../../assets/object_movement_types.json"))
        .expect("native movement IDs")).iter().find(|(_, id)| **id == value).map(|(name, _)| name.as_str())
}
/// Native fresh-object initialization increments each zero movement range
/// for the designated ranged movement types. Saved templates remain unchanged.
pub fn live_movement_ranges(movement_type: u8, x: u8, y: u8) -> (u8, u8) {
    static RANGED: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let ranged = RANGED.get_or_init(|| serde_json::from_str(include_str!(
        "../../../assets/object_ranged_movement.json")).expect("native ranged movement table"));
    if ranged.get(usize::from(movement_type)) == Some(&true) { (x.max(1), y.max(1)) }
    else { (x, y) }
}
/// Live InitObjectEventStateFromTemplate resolves clones again from the
/// target's original header, rather than using the saved clone union as normal.
#[derive(Debug, Clone, Copy)]
pub struct SpawnTemplate {
    pub map: &'static str,
    pub template: Template,
    pub is_clone: bool,
}
impl ObjectTemplates {
    pub fn for_spawn(&self, map: &str, slot: usize) -> Option<SpawnTemplate> {
        let saved = *self.slots().get(slot)?;
        let mut template = saved;
        let is_clone = saved.kind() == 255;
        let identity = if is_clone {
            let raw = saved.bytes();
            let num = u16::from_le_bytes([raw[12], raw[13]]);
            let group = u16::from_le_bytes([raw[14], raw[15]]);
            crate::rom_maps::ROM_MAPS.iter().find(|(_, _, id)| *id == (group << 8 | num))?.0
        } else {
            crate::rom_maps::ROM_MAPS.iter().find(|(name, _, _)| *name == map)?.0
        };
        if is_clone {
            let local_id = saved.bytes()[8].checked_sub(1)?;
            template = Template::from_bytes(*headers().get(identity)?.objects.get(usize::from(local_id))?);
            let (x, y) = saved.position();
            template.set_position(x, y);
        }
        Some(SpawnTemplate { map: identity, template, is_clone })
    }
}
impl ObjectTemplates {
    /// LoadObjEventTemplatesFromHeader copies only objectEventCount records;
    /// it does not clear trailing slots left by the previous map.
    pub fn load_header(&mut self, map: &str) -> bool {
        let Some(header) = headers().get(map) else { return false; };
        for (slot, bytes) in header.objects.iter().enumerate() {
            let mut template = Template::from_bytes(*bytes);
            if template.kind() == 255 {
                let group = u16::from_le_bytes([bytes[14], bytes[15]]);
                let num = u16::from_le_bytes([bytes[12], bytes[13]]);
                let target_map = crate::rom_maps::ROM_MAPS.iter()
                    .find(|(_, _, id)| *id == (group << 8 | num)).expect("clone map").0;
                let target = headers().get(target_map).expect("clone header").objects[usize::from(bytes[8]) - 1];
                let mut resolved = target;
                resolved[0] = bytes[0];
                resolved[2] = 255;
                resolved[4..8].copy_from_slice(&bytes[4..8]);
                resolved[8] = bytes[8];
                resolved[12..16].copy_from_slice(&bytes[12..16]);
                template = Template::from_bytes(resolved);
            }
            self.0[slot] = template;
        }
        true
    }
    /// Continue refreshes 64 script words, including words past the header's
    /// objectEventCount. Empty/null header sources have no ROM words to read.
    pub fn refresh_header_scripts(&mut self, map: &str) {
        if let Some(scripts) = headers().get(map).and_then(|h| h.scripts.as_ref()) {
            self.refresh_scripts(scripts.as_slice().try_into().expect("64 native script words"));
        }
    }
    /// SetNPCInitialCoordsAtScene reads normal union bytes even for a clone.
    pub fn quest_log_templates(&self) -> [crate::quest_log::ObjectTemplate; TEMPLATE_COUNT] {
        std::array::from_fn(|i| {
            let t = self.0[i];
            let (x, y) = t.position();
            crate::quest_log::ObjectTemplate::capture(x, y, t.0[8], t.0[9])
        })
    }
}
impl serde::Serialize for ObjectTemplates {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(self.bytes().as_slice(), serializer)
    }
}
impl<'de> serde::Deserialize<'de> for ObjectTemplates {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_bytes(&bytes).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> [u8; BLOCK_SIZE] {
        std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11))
    }

    #[test]
    fn retail_pallet_records_use_the_full_native_layout() {
        let raw =
            include_bytes!("../../../docs/regression-object-templates-rom/pallet_templates.bin");
        assert_eq!(raw.len(), 72);
        let mut bytes = [0; BLOCK_SIZE];
        bytes[..raw.len()].copy_from_slice(raw);
        let block = ObjectTemplates::from_bytes(&bytes).unwrap();
        assert_eq!(block.bytes(), bytes);
        for (i, gfx, x, y, movement, range, flag) in [
            (0, 23, 3, 10, 2, 0x41, 0),
            (1, 27, 13, 17, 2, 0x26, 0),
            (2, 71, 10, 8, 7, 0x11, 0x2C),
        ] {
            let t = block.slots()[i];
            assert_eq!(t.local_id(), i as u8 + 1);
            assert_eq!(t.graphics_id(), gfx);
            assert_eq!(t.kind(), 0);
            assert_eq!(t.position(), (x, y));
            assert_eq!(&t.bytes()[8..12], &[3, movement, range, 0]);
            assert_eq!(t.flag_id(), flag);
        }
        assert!((0x08000000..0x09000000).contains(&block.slots()[0].script()));
        assert_eq!(block.slots()[2].script(), 0);
        assert!(block.slots()[3..].iter().all(|t| t.bytes() == [0; 24]));
    }

    #[test]
    fn all_64_full_records_preserve_unions_padding_and_signed_coordinates() {
        let raw = fixture();
        let block = ObjectTemplates::from_bytes(&raw).unwrap();
        assert_eq!(block.bytes(), raw);
        assert_eq!(
            block.slots()[63].bytes(),
            <[u8; TEMPLATE_SIZE]>::try_from(&raw[63 * TEMPLATE_SIZE..]).unwrap()
        );
        let mut template = block.slots()[63];
        let before = template.bytes();
        template.set_position(i16::MIN, -1);
        assert_eq!(template.position(), (i16::MIN, -1));
        let after = template.bytes();
        assert_eq!(&after[4..8], &[0, 128, 255, 255]);
        assert_eq!(&after[..4], &before[..4]);
        assert_eq!(&after[8..], &before[8..]);
        assert!(ObjectTemplates::from_bytes(&raw[..BLOCK_SIZE - 1]).is_err());
    }

    #[test]
    fn native_writers_change_first_matching_slot_only() {
        let mut block = ObjectTemplates::from_bytes(&fixture()).unwrap();
        let mut first = block.slots()[2].bytes();
        first[0] = 240;
        let mut duplicate = block.slots()[63].bytes();
        duplicate[0] = 240;
        block.slots_mut()[2] = Template::from_bytes(first);
        block.slots_mut()[63] = Template::from_bytes(duplicate);
        // Remove accidental earlier IDs from this synthetic raw byte pattern.
        for i in 0..2 {
            let mut b = block.slots()[i].bytes();
            b[0] = 1;
            block.slots_mut()[i] = Template::from_bytes(b);
        }
        assert!(block.set_coordinates(240, -300, 32767));
        assert!(block.set_movement_type(240, 0xAB));
        assert_eq!(block.slots()[2].position(), (-300, 32767));
        assert_eq!(block.slots()[2].bytes()[9], 0xAB);
        assert_eq!(block.slots()[63].bytes(), duplicate);
        let before = block.bytes();
        assert!(!block.set_coordinates(255, 1, 2));
        assert_eq!(block.bytes(), before);
    }

    #[test]
    fn continue_refresh_preserves_all_non_script_bytes() {
        let raw = fixture();
        let mut block = ObjectTemplates::from_bytes(&raw).unwrap();
        let scripts = std::array::from_fn(|i| 0x08000000 + i as u32 * 4);
        block.refresh_scripts(&scripts);
        let restored = block.bytes();
        for slot in 0..64 {
            let offset = slot * TEMPLATE_SIZE;
            assert_eq!(&restored[offset..offset + 16], &raw[offset..offset + 16]);
            assert_eq!(
                &restored[offset + 20..offset + 24],
                &raw[offset + 20..offset + 24]
            );
            assert_eq!(block.slots()[slot].script(), scripts[slot]);
        }
    }
    #[test]
    fn rom_headers_resolve_clones_and_preserve_previous_map_tail() {
        let mut block = ObjectTemplates::default();
        assert!(block.load_header("PalletTown"));
        let raw = include_bytes!("../../../docs/regression-object-templates-rom/pallet_templates.bin");
        assert_eq!(&block.bytes()[..raw.len()], raw);
        assert!(block.load_header("CeladonCity"));
        let clone = block.slots().iter().find(|t| t.kind() == 255).unwrap();
        let bytes = clone.bytes();
        assert_eq!(clone.position(), (-7, 21));
        assert_eq!(bytes[8], 7); // target localId overwrites normal elevation
        assert_eq!(&bytes[12..16], &[34, 0, 3, 0]); // Route16 identity
        let compressed = block.quest_log_templates();
        let slot = block.slots().iter().position(|t| t.kind() == 255).unwrap();
        assert_eq!(compressed[slot].position(), (-7, 21));
        assert_eq!(compressed[slot].elevation(), 7);
        assert_eq!(compressed[slot].movement_type(), bytes[9]);
        let previous = block.clone();
        assert!(block.load_header("PalletTown"));
        assert_eq!(&block.slots()[3..], &previous.slots()[3..]);
        block.refresh_header_scripts("PalletTown");
        assert_eq!(block.slots()[63].script(), headers()["PalletTown"].scripts.as_ref().unwrap()[63]);
        let saved = serde_json::to_string(&block).unwrap();
        assert_eq!(serde_json::from_str::<ObjectTemplates>(&saved).unwrap(), block);
        assert!(serde_json::from_str::<ObjectTemplates>("[0]").is_err());
    }

    #[test]
    fn clone_spawn_uses_original_target_identity_and_normal_union() {
        let mut bank = ObjectTemplates::default();
        bank.load_header("CeladonCity");
        let source = bank.for_spawn("CeladonCity", 12).unwrap();
        assert!(source.is_clone);
        assert_eq!(source.map, "Route16");
        assert_eq!(source.template.local_id(), 7);
        assert_eq!(source.template.position(), (-7, 21));
        assert_eq!(source.template.bytes()[8], 3); // elevation, not clone localId 7
        assert_eq!(&source.template.bytes()[12..16], &[0;4]); // trainer fields, not map ID
        assert_eq!(source.template.flag_id(), 18);
        assert_ne!(source.template.script(), 0);
        bank.set_movement_type(13, 10);
        assert_eq!(bank.for_spawn("CeladonCity", 12).unwrap().template.bytes()[9], 8,
            "clone's movement override is discarded when native code re-reads its target header");
        let mut clone_count = 0;
        for (name, _, _) in crate::rom_maps::ROM_MAPS {
            bank.load_header(name);
            for (i, t) in headers()[*name].objects.iter().enumerate() {
                if t[2] == 255 {
                    let resolved = bank.for_spawn(name, i).unwrap();
                    assert!(resolved.is_clone);
                    assert_eq!(resolved.template.position(), bank.slots()[i].position());
                    assert_eq!(resolved.template.kind(), 0);
                    clone_count += 1;
                }
            }
        }
        assert_eq!(clone_count, 9);
    }

}
