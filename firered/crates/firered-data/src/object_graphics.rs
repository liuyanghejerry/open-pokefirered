//! Native object graphics IDs, including VarGetObjectEventGraphicsId and
//! GetObjectEventGraphicsInfo's one-pass resolution and little-boy fallback.

use crate::vars::VarStore;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub struct ObjectGraphics {
    by_name: BTreeMap<String, u8>,
    sprites: Vec<String>,
}
impl ObjectGraphics {
    pub fn shared() -> &'static Self {
        static TABLE: OnceLock<ObjectGraphics> = OnceLock::new();
        TABLE.get_or_init(|| {
            let by_name: BTreeMap<String, u8> =
                serde_json::from_str(include_str!("../../../assets/object_graphics.json"))
                    .expect("object graphics table parses");
            let sprites = (0..152)
                .map(|id| {
                    by_name
                        .iter()
                        .find(|(_, value)| **value == id)
                        .unwrap()
                        .0
                        .trim_start_matches("OBJ_EVENT_GFX_")
                        .to_lowercase()
                })
                .collect();
            Self { by_name, sprites }
        })
    }
    pub fn num(&self, token: &str) -> Option<u8> {
        self.by_name.get(token).copied().or_else(|| {
            if token.starts_with("0x") || token.starts_with("0X") {
                u8::from_str_radix(&token[2..], 16).ok()
            } else {
                token.parse().ok()
            }
        })
    }
    /// SetObjectEventDynamicGraphicsId: resolve once and truncate VarGet's
    /// u16 result to u8, even if the resulting graphics ID is invalid.
    pub fn resolve(&self, id: u8, vars: &VarStore) -> u8 {
        if id >= 240 {
            vars.get(&format!("VAR_0x{:04X}", 0x4010 + u16::from(id - 240))) as u8
        } else {
            id
        }
    }
    /// GetObjectEventGraphicsInfo resolves once, then falls back to ID16.
    /// Do not recursively resolve a variable that points at another variable.
    pub fn info_id(&self, id: u8, vars: &VarStore) -> u8 {
        let id = self.resolve(id, vars);
        if id >= 152 {
            16
        } else {
            id
        }
    }
    pub fn sprite_name(&self, id: u8, vars: &VarStore) -> &str {
        &self.sprites[usize::from(self.info_id(id, vars))]
    }
    /// RestoreAnimation and sprite creation use the actual graphics-info bit.
    pub fn inanimate(&self, id: u8, vars: &VarStore) -> bool {
        static VALUES: OnceLock<Vec<bool>> = OnceLock::new();
        let values = VALUES.get_or_init(|| serde_json::from_str(include_str!(
            "../../../assets/object_inanimate.json")).expect("native inanimate defaults"));
        values[usize::from(self.info_id(id, vars))]
    }
    /// Width/height come from graphics info, which can exceed image/OAM size
    /// for a subsprite object (SS ANNE is 128×64). Resolve dynamic IDs once.
    pub fn dimensions(&self, id: u8, vars: &VarStore) -> (u16,u16) {
        static VALUES: OnceLock<Vec<[u16;2]>> = OnceLock::new();
        let values=VALUES.get_or_init(||serde_json::from_str(include_str!(
            "../../../assets/object_dimensions.json")).expect("native graphics dimensions"));
        let [w,h]=values[usize::from(self.info_id(id,vars))];(w,h)
    }

    /// Original graphics-info tag. Fixed object slots and dynamic tagged
    /// sprite allocation are different original call paths.
    pub fn palette_tag(&self,id:u8,vars:&VarStore)->u16 {
        crate::object_palettes::graphics_tag(self.info_id(id,vars)).expect("resolved native graphics ID")
    }

    /// Actual OAM palette slot from ObjectEventGraphicsInfo, not its tag.
    pub fn palette_slot(&self, id: u8, vars: &VarStore) -> u8 {
        static SLOTS: OnceLock<Vec<u8>> = OnceLock::new();
        let slots=SLOTS.get_or_init(||serde_json::from_str(include_str!(
            "../../../assets/object_palette_slots.json")).expect("native object palette slots"));
        slots[usize::from(self.info_id(id,vars))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_inanimate_defaults_resolve_dynamic_ids_and_fallback() {
        let graphics = ObjectGraphics::shared();
        let mut vars = VarStore::new();
        let values: Vec<bool> = serde_json::from_str(include_str!(
            "../../../assets/object_inanimate.json")).unwrap();
        assert_eq!(values.len(), 152);
        assert_eq!(values.iter().filter(|v| **v).count(), 16);
        for id in 0..152u8 { assert_eq!(graphics.inanimate(id, &vars), values[usize::from(id)]); }
        assert!(!graphics.inanimate(graphics.num("OBJ_EVENT_GFX_SCIENTIST").unwrap(), &vars));
        let tree = graphics.num("OBJ_EVENT_GFX_CUT_TREE").unwrap();
        assert!(graphics.inanimate(tree, &vars));
        vars.set("VAR_OBJ_GFX_ID_0", u16::from(tree));
        assert!(graphics.inanimate(240, &vars));
        vars.set("VAR_OBJ_GFX_ID_0", 241);
        assert!(!graphics.inanimate(240, &vars), "one-pass invalid ID falls back to little boy");
        for id in [152, 239] { assert!(!graphics.inanimate(id, &vars)); }
        for id in 0..14 { assert!(!graphics.inanimate(id, &vars), "all native player forms animate"); }
    }

    #[test]
    fn all_sixteen_graphics_vars_resolve_the_native_save_slots() {
        let graphics = ObjectGraphics::shared();
        let mut vars = VarStore::new();
        for slot in 0..16 {
            vars.set(&format!("VAR_OBJ_GFX_ID_{slot:X}"), 16 + slot);
            let token = format!("OBJ_EVENT_GFX_VAR_{slot:X}");
            let id = graphics.num(&token).unwrap();
            assert_eq!(id, 240 + slot as u8);
            assert_eq!(graphics.resolve(id, &vars), 16 + slot as u8);
            assert_eq!(graphics.info_id(id, &vars), 16 + slot as u8);
        }
        vars.set("VAR_OBJ_GFX_ID_F", 0x100 + 16);
        assert_eq!(graphics.resolve(255, &vars), 16);
        assert_eq!(graphics.sprite_name(255, &vars), "little_boy");
        assert_eq!(graphics.num("OBJ_EVENT_GFX_RED_NORMAL"), Some(0));
        assert_eq!(graphics.sprite_name(0, &vars), "red_normal");
    }

    #[test]
    fn invalid_ids_and_variable_chains_use_native_little_boy_fallback() {
        let graphics = ObjectGraphics::shared();
        let mut vars = VarStore::new();
        for id in [152, 200, 239] {
            assert_eq!(graphics.resolve(id, &vars), id);
            assert_eq!(graphics.info_id(id, &vars), 16);
            assert_eq!(graphics.sprite_name(id, &vars), "little_boy");
        }
        vars.set("VAR_OBJ_GFX_ID_0", 241);
        vars.set("VAR_OBJ_GFX_ID_1", 23);
        assert_eq!(graphics.resolve(240, &vars), 241);
        assert_eq!(graphics.info_id(240, &vars), 16);
        assert_eq!(graphics.sprite_name(241, &vars), "woman_1");
        assert_eq!(graphics.num("OBJ_EVENT_GFX_UNKNOWN"), None);
        assert_eq!(graphics.num("256"), None);
    }
}
