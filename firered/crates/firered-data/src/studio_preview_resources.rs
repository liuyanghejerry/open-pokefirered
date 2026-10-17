//! The normal embedded pixel library, with one immutable resource snapshot per
//! disposable Studio preview process. No runtime mutators enter the game build.
const EMBEDDED: &str=include_str!("../../../assets/editor/tilesets.json");
#[cfg(feature="studio-preview")]
static INPUT:std::sync::OnceLock<serde_json::Value>=std::sync::OnceLock::new();

pub(crate) fn pixel_library()->&'static str {
 #[cfg(feature="studio-preview")]
 if let Some(value)=INPUT.get().and_then(|v|v.get("library")) {
  static JSON:std::sync::OnceLock<String>=std::sync::OnceLock::new();
  return JSON.get_or_init(||serde_json::to_string(value).expect("preview library"));
 }
 EMBEDDED
}

#[cfg(feature="studio-preview")]
pub fn configure(value:serde_json::Value)->Result<(),&'static str> {
 if !value["library"]["tilesets"].is_array()||!value["species_art"].is_object(){return Err("invalid preview resource snapshot");}
 INPUT.set(value).map_err(|_|"preview resources already initialized")
}

#[cfg(feature="studio-preview")]
pub(crate) fn apply_species_art(rows:&mut Vec<crate::pokedex::SpeciesData>) {
 if let Some(overrides)=INPUT.get().and_then(|v|v["species_rows"].as_array()) {
  for value in overrides {
   let row:crate::pokedex::SpeciesData=serde_json::from_value(value.clone()).expect("validated preview species");
   if let Some(existing)=rows.iter_mut().find(|existing|existing.name==row.name){*existing=row;}else{rows.push(row);}
  }
 }
 let Some(bindings)=INPUT.get().and_then(|v|v["species_art"].as_object()) else{return};
 for row in rows {
  let Some(value)=bindings.get(&row.name) else{continue};
  for (name,slot) in [("front_sprite",&mut row.front_sprite),("back_sprite",&mut row.back_sprite),("icon_sprite",&mut row.icon_sprite),("footprint_sprite",&mut row.footprint_sprite)] {
   if let Some(key)=value[name].as_str(){*slot=Some(key.to_string());}
  }
 }
}

/// Pending appended species reuse their source template's native art when unbound.
#[cfg(feature="studio-preview")]
pub(crate) fn apply_icon_templates(offsets:&mut std::collections::BTreeMap<String,usize>) {
 let Some(templates)=INPUT.get().and_then(|v|v["species_templates"].as_object()) else{return};
 for (name,value) in templates {
  let Some(template)=value.as_str() else{continue};
  for (target,source) in [(name.clone(),template.to_string()),(format!("FRONT:{}",name.to_lowercase()),format!("FRONT:{}",template.to_lowercase())),(format!("BACK:{}",name.to_lowercase()),format!("BACK:{}",template.to_lowercase()))] {
   if let Some(offset)=offsets.get(&source).copied(){offsets.insert(target,offset);}
  }
 }
}
