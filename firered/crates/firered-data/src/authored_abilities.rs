//! Studio-authored ability definitions. Native ability dispatch remains unchanged.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};
use crate::authored_moves::StatChange;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ability {
    #[serde(default)]
    pub studio_retired: bool,
    pub display: String,
    pub description: String,
    pub on_entry: Vec<StatChange>,
    #[serde(default)]
    pub on_turn_end: Vec<StatChange>,
    #[serde(default)]
    pub on_damage_taken: Vec<StatChange>,
    #[serde(default)]
    pub on_damage_dealt: Vec<StatChange>,
    #[serde(default)]
    pub damage_taken_filter: Option<HitFilter>,
    #[serde(default)]
    pub damage_dealt_filter: Option<HitFilter>,
    #[serde(default, deserialize_with="heal_percent")]
    pub turn_end_heal_percent: u8,
    #[serde(default, deserialize_with="heal_percent")]
    pub entry_heal_percent: u8,
    #[serde(default, deserialize_with="heal_percent")]
    pub damage_taken_heal_percent: u8,
    #[serde(default, deserialize_with="heal_percent")]
    pub damage_dealt_heal_percent: u8,
    #[serde(default, deserialize_with="damage_rules")]
    pub damage_rules: Vec<DamageRule>,
}
fn heal_percent<'de,D:serde::Deserializer<'de>>(d:D)->Result<u8,D::Error>{
 let n=u8::deserialize(d)?;
 if n>100{return Err(serde::de::Error::custom("heal percent must be 0..100"))}Ok(n)
}
#[derive(Clone, Copy)]
pub enum Trigger { Entry, TurnEnd, DamageTaken, DamageDealt }
impl Ability {
    /// Conditions use the living bearer's current HP after the hit and native
    /// contact reactions. None means ineligible, 100 must not draw randomness.
    pub fn hit_chance(&self, trigger:Trigger, mv:&crate::MoveData, physical:bool, hp:u16, max_hp:u16)->Option<u8> {
        if (self.changes(trigger).is_empty() && self.heal_percent_for(trigger)==0) || hp==0 || max_hp==0 {return None;}
        let filter=match trigger {Trigger::DamageTaken=>self.damage_taken_filter.as_ref(),Trigger::DamageDealt=>self.damage_dealt_filter.as_ref(),_=>return None};
        let Some(f)=filter else{return Some(100)};
        if f.move_type!="ANY" && f.move_type!=mv.move_type
            || matches!(f.contact,ContactKind::Contact)&&!mv.makes_contact
            || matches!(f.contact,ContactKind::NonContact)&&mv.makes_contact
            || matches!(f.category,DamageCategory::Physical)&&!physical
            || matches!(f.category,DamageCategory::Special)&&physical
            || hp as u32*100>max_hp as u32*f.hp_at_most_percent as u32 {return None;}
        Some(f.chance_percent)
    }
    /// Floor the percentage, minimum one for an enabled heal; never revive or overheal.
    pub fn heal_amount(&self,hp:u16,max_hp:u16)->u16 {
        self.heal_amount_for(Trigger::TurnEnd,hp,max_hp)
    }
    pub fn heal_percent_for(&self,trigger:Trigger)->u8 {
        match trigger {Trigger::Entry=>self.entry_heal_percent,Trigger::TurnEnd=>self.turn_end_heal_percent,Trigger::DamageTaken=>self.damage_taken_heal_percent,Trigger::DamageDealt=>self.damage_dealt_heal_percent}
    }
    pub fn heal_amount_for(&self,trigger:Trigger,hp:u16,max_hp:u16)->u16 {
        let percent=self.heal_percent_for(trigger);
        if percent==0 || hp==0 || hp>=max_hp{return 0}
        let amount=(max_hp as u32*percent as u32/100).max(1) as u16;
        amount.min(max_hp-hp)
    }

    pub fn changes(&self, trigger: Trigger) -> &[StatChange] {
        match trigger { Trigger::Entry=>&self.on_entry, Trigger::TurnEnd=>&self.on_turn_end, Trigger::DamageTaken=>&self.on_damage_taken, Trigger::DamageDealt=>&self.on_damage_dealt }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Library { version: u8, abilities: BTreeMap<String, Ability> }

fn parse_catalog(source:&str)->Result<Library,String> {
    #[derive(Deserialize)] struct Raw {version:u8,abilities:BTreeMap<String,serde_json::Value>}
    let raw:Raw=serde_json::from_str(source).map_err(|e|e.to_string())?;
    if raw.version!=1{return Err("unsupported ability library version".into());}
    let abilities=raw.abilities.into_iter().filter(|(_,v)|v.get("on_entry").is_some()).map(|(id,v)|serde_json::from_value(v).map(|ability|(id,ability))).collect::<Result<_,_>>().map_err(|e|e.to_string())?;
    Ok(Library{version:raw.version,abilities})
}

pub fn get(id: &str) -> Option<&'static Ability> {
    let raw = include_str!("../../../assets/editor/abilities.json");
    if raw.trim() == "{\"version\":1,\"abilities\":{}}" {
        return None;
    }
    static DATA: OnceLock<Library> = OnceLock::new();
    DATA.get_or_init(||parse_catalog(raw).expect("authored abilities must validate before build")).abilities.get(id).filter(|a|!a.studio_retired)
}

/// Resolve immutable owned trigger rules before the compiled catalog. A rule
/// override with the same ID deliberately replaces the trigger schema.
pub fn get_for(mon:&crate::Mon)->Option<&Ability> {
    let id=mon.ability.as_deref()?;
    if mon.preview_abilities.as_ref().is_some_and(|catalog|catalog.contains_key(id)){return None;}
    mon.preview_authored_abilities.as_ref().and_then(|catalog|catalog.get(id)).or_else(||get(id)).filter(|a|!a.studio_retired)
}

/// Typed, bounded Studio trigger drafts. Both formats are selected explicitly
/// by Pokedex before parsing, so no malformed own-schema field is discarded.
pub fn parse_overrides(source:&str)->Result<BTreeMap<String,Ability>,String> {
    let raw:BTreeMap<String,serde_json::Value>=serde_json::from_str(source).map_err(|e|e.to_string())?;
    if raw.len()>128{return Err("特性草稿最多128项".into());}
    let native:serde_json::Value=serde_json::from_str(include_str!("../../../assets/summary/ability_text.json")).map_err(|e|e.to_string())?;
    let mut catalog=BTreeMap::new();
    for (id,value) in raw {
        if id.is_empty()||id.len()>64||!id.as_bytes()[0].is_ascii_uppercase()||!id.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'_')||id=="NONE"||native.get(&id).is_some(){return Err(format!("特性草稿标识无效：{id}"));}
        let ability:Ability=serde_json::from_value(value).map_err(|e|format!("特性草稿 {id}：{e}"))?;
        if ability.studio_retired{return Err(format!("特性已删除：{id}"));}
        for (label,text,limit) in [("display",ability.display.as_str(),12),("description",ability.description.as_str(),32)] {
            if text.trim().is_empty()||text.chars().count()>limit||text.chars().any(|c|c<' '||c=='\u{7f}'){return Err(format!("特性文本无效：{id}/{label}"));}
        }
        for changes in [&ability.on_entry,&ability.on_turn_end,&ability.on_damage_taken,&ability.on_damage_dealt] {
            let mut seen=Vec::new();
            if changes.len()>7{return Err(format!("特性能力变化最多7项：{id}"));}
            for change in changes {if seen.contains(&change.stat){return Err(format!("特性能力变化重复：{id}"));}seen.push(change.stat);}
        }
        if ability.damage_taken_filter.is_some()&&ability.on_damage_taken.is_empty()&&ability.damage_taken_heal_percent==0
            ||ability.damage_dealt_filter.is_some()&&ability.on_damage_dealt.is_empty()&&ability.damage_dealt_heal_percent==0{return Err(format!("特性命中条件缺少对应效果：{id}"));}
        if ability.on_entry.is_empty()&&ability.on_turn_end.is_empty()&&ability.on_damage_taken.is_empty()&&ability.on_damage_dealt.is_empty()
            &&ability.entry_heal_percent==0&&ability.turn_end_heal_percent==0&&ability.damage_taken_heal_percent==0&&ability.damage_dealt_heal_percent==0&&ability.damage_rules.is_empty(){return Err(format!("特性至少需要一个触发效果：{id}"));}
        catalog.insert(id,ability);
    }
    Ok(catalog)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn healing_rounds_down_caps_and_never_revives(){
        let raw=r#"{"display":"REGEN","description":"Recovers HP.","on_entry":[],"turn_end_heal_percent":25}"#;
        let a:Ability=serde_json::from_str(raw).unwrap();
        assert_eq!(a.heal_amount(1,101),25);assert_eq!(a.heal_amount(100,101),1);
        assert_eq!(a.heal_amount(0,101),0);assert_eq!(a.heal_amount(101,101),0);
        assert_eq!(a.heal_amount(1,2),1);assert_eq!(a.heal_amount(1,65535),16383);
        for invalid in ["101","-1","true","1.5"]{assert!(serde_json::from_str::<Ability>(&raw.replace(":25",&format!(":{invalid}"))).is_err());}
    }
    #[test] fn each_heal_trigger_is_independent_and_hit_filters_allow_healing_only() {
        let raw=serde_json::json!({"display":"REGEN","description":"Recovery.","on_entry":[],
            "entry_heal_percent":10,"turn_end_heal_percent":20,
            "damage_taken_heal_percent":30,"damage_dealt_heal_percent":40,
            "damage_taken_filter":{"chance_percent":35,"contact":"contact","move_type":"ANY","category":"physical","hp_at_most_percent":50}});
        let a:Ability=serde_json::from_value(raw.clone()).unwrap();
        for (trigger,n) in [(Trigger::Entry,10),(Trigger::TurnEnd,20),(Trigger::DamageTaken,30),(Trigger::DamageDealt,40)] {
            assert_eq!(a.heal_amount_for(trigger,1,101),n);
            assert_eq!(a.heal_amount_for(trigger,100,101),1);
            assert_eq!(a.heal_amount_for(trigger,0,101),0);
            assert_eq!(a.heal_amount_for(trigger,101,101),0);
            assert_eq!(a.heal_amount_for(trigger,1,2),1);
        }
        let dex=crate::Pokedex::load();let mv=dex.move_("TACKLE").unwrap();
        assert_eq!(a.hit_chance(Trigger::DamageTaken,mv,true,50,100),Some(35));
        assert_eq!(a.hit_chance(Trigger::DamageTaken,mv,true,51,100),None);
        assert_eq!(a.hit_chance(Trigger::DamageTaken,mv,false,50,100),None);
        assert_eq!(a.hit_chance(Trigger::DamageDealt,mv,true,100,100),Some(100));
        assert_eq!(a.hit_chance(Trigger::DamageDealt,mv,true,0,100),None);
        for field in ["entry_heal_percent","turn_end_heal_percent","damage_taken_heal_percent","damage_dealt_heal_percent"] {
            for bad in [serde_json::json!(101),serde_json::json!(-1),serde_json::json!(true),serde_json::json!(1.5),serde_json::Value::Null] {
                let mut v=raw.clone();v[field]=bad;assert!(serde_json::from_value::<Ability>(v).is_err());
            }
        }
        let old:Ability=serde_json::from_str(r#"{"display":"OLD","description":"Legacy.","on_entry":[]}"#).unwrap();
        assert_eq!(old.hit_chance(Trigger::DamageTaken,mv,true,1,100),None);
        assert_eq!(old.heal_amount_for(Trigger::Entry,1,100),0);
    }
    #[test] fn hit_triggers_are_optional_typed_and_distinct_from_entry() {
        let raw=r#"{"display":"MOMENTUM","description":"Stats rise after move damage.","on_entry":[],"on_damage_taken":[{"stat":"defense","stages":1}],"on_damage_dealt":[{"stat":"attack","stages":1}]}"#;
        let a:Ability=serde_json::from_str(raw).unwrap();
        assert!(a.changes(Trigger::Entry).is_empty());
        assert!(a.changes(Trigger::TurnEnd).is_empty());
        assert_eq!(a.changes(Trigger::DamageTaken)[0].stages,1);
        assert_eq!(a.changes(Trigger::DamageDealt)[0].stages,1);
        for bad in [raw.replace("defense","hp"),raw.replace(":1",":0"),raw.replace(":1",":true"),raw.replace("on_damage_taken","on_unknown_hit")] {
            assert!(serde_json::from_str::<Ability>(&bad).is_err());
        }
    }
    #[test] fn authored_ability_requires_typed_nonzero_stat_changes() {
        let good=r#"{"display":"Focus","description":"Raises special defense on entry.","on_entry":[{"stat":"sp_def","stages":3}]}"#;
        let ability:Ability=serde_json::from_str(good).unwrap();
        assert_eq!(ability.on_entry[0].stages,3);
        for bad in [good.replace("sp_def","hp"),good.replace(":3",":0"),good.replace(":3",":7")] {
            assert!(serde_json::from_str::<Ability>(&bad).is_err());
        }
        assert!(get("INTIMIDATE").is_none(),"native identities never shadowed by empty library");
    }
}


#[derive(Debug,Deserialize,Clone,Copy,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum DamageDirection { Outgoing, Incoming }
#[derive(Debug,Deserialize,Clone,Copy,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum DamageCategory { Any, Physical, Special }
#[derive(Debug,Clone,PartialEq,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageRule {
 pub direction:DamageDirection,
 #[serde(deserialize_with="damage_type")] pub move_type:String,
 pub category:DamageCategory,
 #[serde(deserialize_with="hp_percent")] pub hp_at_most_percent:u8,
 #[serde(deserialize_with="damage_percent")] pub multiplier_percent:u16,
}
fn damage_type<'de,D:serde::Deserializer<'de>>(d:D)->Result<String,D::Error>{
 let s=String::deserialize(d)?;
 if !matches!(s.as_str(),"ANY"|"TYPE_NORMAL"|"TYPE_FIGHTING"|"TYPE_FLYING"|"TYPE_POISON"|"TYPE_GROUND"|"TYPE_ROCK"|"TYPE_BUG"|"TYPE_GHOST"|"TYPE_STEEL"|"TYPE_MYSTERY"|"TYPE_FIRE"|"TYPE_WATER"|"TYPE_GRASS"|"TYPE_ELECTRIC"|"TYPE_PSYCHIC"|"TYPE_ICE"|"TYPE_DRAGON"|"TYPE_DARK"){return Err(serde::de::Error::custom("unknown damage move type"))}Ok(s)
}
fn hp_percent<'de,D:serde::Deserializer<'de>>(d:D)->Result<u8,D::Error>{
 let n=u8::deserialize(d)?;if !(1..=100).contains(&n){return Err(serde::de::Error::custom("HP percent must be 1..100"))}Ok(n)
}
fn damage_percent<'de,D:serde::Deserializer<'de>>(d:D)->Result<u16,D::Error>{
 let n=u16::deserialize(d)?;if !(1..=400).contains(&n)||n==100{return Err(serde::de::Error::custom("damage percent must be 1..400 except 100"))}Ok(n)
}
fn damage_rules<'de,D:serde::Deserializer<'de>>(d:D)->Result<Vec<DamageRule>,D::Error>{
 let rules=Vec::<DamageRule>::deserialize(d)?;if rules.len()>8{return Err(serde::de::Error::custom("at most eight damage rules"))}Ok(rules)
}
impl Ability {
 /// Apply matching ordinary-damage rules in list order, flooring after each.
 /// HP conditions belong to this ability's bearer; immunity is never overridden.
 pub fn damage_amount(&self,mut damage:u32,direction:DamageDirection,mv:&crate::MoveData,physical:bool,hp:u16,max_hp:u16)->u32{
  if damage==0||mv.power==0||hp==0||max_hp==0{return damage;}
  use crate::battle::{move_effect,MoveEffect};
  if matches!(move_effect(mv),MoveEffect::FixedDamage(_)|MoveEffect::LevelDamage|MoveEffect::HalfTargetHp|MoveEffect::Psywave|MoveEffect::Ohko|MoveEffect::Counter|MoveEffect::MirrorCoat|MoveEffect::PainSplit|MoveEffect::Endeavor){return damage;}
  for rule in &self.damage_rules {
   if rule.direction!=direction || rule.move_type!="ANY"&&rule.move_type!=mv.move_type || hp as u32*100>max_hp as u32*rule.hp_at_most_percent as u32 {continue;}
   if matches!(rule.category,DamageCategory::Physical)&&!physical || matches!(rule.category,DamageCategory::Special)&&physical {continue;}
   damage=((damage as u64*rule.multiplier_percent as u64/100).max(1).min(u16::MAX as u64)) as u32;
  }
  damage
 }
}

#[cfg(test)] mod damage_rule_tests {
 use super::*;
 fn definition()->String{r#"{"display":"FOCUS","description":"Changes ordinary damage.","on_entry":[],"damage_rules":[{"direction":"outgoing","move_type":"TYPE_NORMAL","category":"physical","hp_at_most_percent":50,"multiplier_percent":150}]}"#.into()}
 #[test]fn typed_rules_reject_unknowns_ranges_and_excess(){
  let raw=definition();assert!(serde_json::from_str::<Ability>(&raw).is_ok());
  for bad in [raw.replace("outgoing","sideways"),raw.replace("TYPE_NORMAL","TYPE_FAIRY"),raw.replace("physical","magic"),raw.replace(":50",":0"),raw.replace(":150",":100"),raw.replace(":150",":401"),raw.replace(":150",":true")]{assert!(serde_json::from_str::<Ability>(&bad).is_err(),"{bad}");}
  let mut v:serde_json::Value=serde_json::from_str(&raw).unwrap();let rule=v["damage_rules"][0].clone();v["damage_rules"]=serde_json::json!(vec![rule;9]);assert!(serde_json::from_value::<Ability>(v).is_err());
 }
 #[test]fn damage_filters_threshold_rounding_immunity_and_caps(){
  let a:Ability=serde_json::from_str(&definition()).unwrap();let dex=crate::Pokedex::load();let mut mv=dex.move_("TACKLE").unwrap().clone();
  assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,true,50,100),16);assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,true,51,100),11);
  assert_eq!(a.damage_amount(11,DamageDirection::Incoming,&mv,true,50,100),11);assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,false,50,100),11);assert_eq!(a.damage_amount(0,DamageDirection::Outgoing,&mv,true,50,100),0);assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,true,0,100),11);
  let fixed=dex.move_("SONIC_BOOM").unwrap();assert_eq!(a.damage_amount(20,DamageDirection::Outgoing,fixed,true,50,100),20);
  mv.power=0;assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,true,50,100),11);mv.power=40;
  let raw=definition().replace(":150",":1");let low:Ability=serde_json::from_str(&raw).unwrap();assert_eq!(low.damage_amount(1,DamageDirection::Outgoing,&mv,true,50,100),1);
  assert_eq!(a.damage_amount(u32::MAX,DamageDirection::Outgoing,&mv,true,50,100),65535);
  mv.move_type="TYPE_FIRE".into();assert_eq!(a.damage_amount(11,DamageDirection::Outgoing,&mv,true,50,100),11);
 }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ContactKind { Any, Contact, NonContact }
#[derive(Debug,Clone,PartialEq,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitFilter {
    #[serde(deserialize_with="hp_percent")] pub chance_percent:u8,
    pub contact:ContactKind,
    #[serde(deserialize_with="damage_type")] pub move_type:String,
    pub category:DamageCategory,
    #[serde(deserialize_with="hp_percent")] pub hp_at_most_percent:u8,
}

#[cfg(test)] mod hit_filter_tests {
 use super::*;
 fn definition()->String{r#"{"display":"FILTERED","description":"Selected hit effects.","on_entry":[],"on_damage_taken":[{"stat":"defense","stages":1}],"damage_taken_filter":{"chance_percent":30,"contact":"contact","move_type":"TYPE_NORMAL","category":"physical","hp_at_most_percent":50}}"#.into()}
 #[test]fn conditions_are_conjunctive_and_use_bearer_hp(){
  let a:Ability=serde_json::from_str(&definition()).unwrap();let d=crate::Pokedex::load();let mut mv=d.move_("TACKLE").unwrap().clone();
  assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,50,100),Some(30));
  assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,51,100),None);
  assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,0,100),None);
  assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,1,0),None);
  assert_eq!(a.hit_chance(Trigger::DamageDealt,&mv,true,50,100),None);
  assert_eq!(a.hit_chance(Trigger::Entry,&mv,true,50,100),None);
  assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,false,50,100),None);
  mv.makes_contact=false;assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,50,100),None);
  mv.makes_contact=true;mv.move_type="TYPE_WATER".into();assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,true,50,100),None);
  let raw=definition().replace("contact\",\"move_type", "non_contact\",\"move_type").replace("TYPE_NORMAL","ANY").replace("physical","any");let a:Ability=serde_json::from_str(&raw).unwrap();mv.makes_contact=false;assert_eq!(a.hit_chance(Trigger::DamageTaken,&mv,false,50,100),Some(30));
 }
 #[test]fn malformed_filters_rejected_and_omitted_filter_remains_unconditional(){
  let raw=definition();for bad in [raw.replace(":30",":0"),raw.replace(":30",":101"),raw.replace(":30",":true"),raw.replace("physical","magic"),raw.replace("TYPE_NORMAL","TYPE_FAIRY"),raw.replace("\"contact\":\"contact\"","\"contact\":\"touch\""),raw.replace(":50",":0")]{assert!(serde_json::from_str::<Ability>(&bad).is_err(),"{bad}");}
  let mut v:serde_json::Value=serde_json::from_str(&raw).unwrap();v.as_object_mut().unwrap().remove("damage_taken_filter");let a:Ability=serde_json::from_value(v).unwrap();let d=crate::Pokedex::load();assert_eq!(a.hit_chance(Trigger::DamageTaken,d.move_("TACKLE").unwrap(),true,100,100),Some(100));
 }
}

#[cfg(test)]
mod mixed_catalog_tests {
    use super::*;
    #[test]
    fn both_schemas_load_from_one_document_without_double_dispatch() {
        let raw=serde_json::json!({"version":1,"abilities":{
            "OWNED_RULE":{"name":"HEAL","description":"Recovers after turns.","rules":[{"kind":"turn_end_heal","percent":25}]},
            "ENTRY_STAT":{"display":"FOCUS","description":"Raises attack.","on_entry":[{"stat":"attack","stages":2}]}
        }});
        let source=raw.to_string();
        let rules=crate::studio_abilities::parse_catalog(&source).unwrap();
        let triggers=parse_catalog(&source).unwrap();
        assert!(rules.contains_key("OWNED_RULE"));assert!(!rules.contains_key("ENTRY_STAT"));
        assert!(!triggers.abilities.contains_key("OWNED_RULE"));
        let entry=triggers.abilities.get("ENTRY_STAT").unwrap();
        assert_eq!(entry.changes(Trigger::Entry)[0].stages,2);
        let mut bad=raw.clone();bad["abilities"]["ENTRY_STAT"]["on_entry"][0]["stages"]=serde_json::json!(0);
        assert!(parse_catalog(&bad.to_string()).is_err());
        bad=raw;bad["abilities"]["OWNED_RULE"]["rules"]=serde_json::json!("invalid");
        assert!(crate::studio_abilities::parse_catalog(&bad.to_string()).is_err());
    }
}

#[cfg(test)]
mod owned_trigger_tests {
    use super::*;
    fn definition()->serde_json::Value {
        serde_json::json!({
            "STUDIO_RULE":{"name":"HEAL","description":"Native rules.","rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":25}]},
            "CUSTOM_TRIGGER":{"display":"TRIGGER","description":"Owned trigger effects.","on_entry":[{"stat":"attack","stages":2}],
                "on_turn_end":[{"stat":"speed","stages":1}],"on_damage_taken":[{"stat":"defense","stages":1}],
                "damage_taken_filter":{"chance_percent":30,"contact":"contact","move_type":"ANY","category":"any","hp_at_most_percent":50},
                "entry_heal_percent":10,"turn_end_heal_percent":20,"damage_taken_heal_percent":5,
                "damage_rules":[{"direction":"outgoing","move_type":"TYPE_NORMAL","category":"physical","hp_at_most_percent":100,"multiplier_percent":150}]}
        })
    }
    fn mon(dex:&crate::Pokedex,id:&str)->crate::Mon {
        let mut mon=crate::Mon::new(dex,"PIDGEY",20,&["TACKLE"]);mon.ability=Some(id.into());mon
    }
    #[test]
    fn mixed_owned_catalogs_dispatch_each_trigger_and_damage_schema_once() {
        let mut dex=crate::Pokedex::load();dex.set_preview_abilities(&definition().to_string()).unwrap();
        assert!(dex.has_preview_ability("STUDIO_RULE"));assert!(dex.has_preview_ability("CUSTOM_TRIGGER"));
        let trigger=mon(&dex,"CUSTOM_TRIGGER");let mut rule=mon(&dex,"STUDIO_RULE");
        assert!(crate::studio_abilities::get_for(&trigger).is_none());assert!(get_for(&rule).is_none());
        assert_eq!(get_for(&trigger).unwrap().changes(Trigger::Entry)[0].change(),(crate::StatKind::Attack,2));
        assert_eq!(get_for(&trigger).unwrap().changes(Trigger::TurnEnd)[0].change(),(crate::StatKind::Speed,1));
        assert_eq!(get_for(&trigger).unwrap().heal_amount_for(Trigger::TurnEnd,40,100),20);
        let mv=dex.move_("TACKLE").unwrap();
        assert_eq!(get_for(&trigger).unwrap().hit_chance(Trigger::DamageTaken,mv,true,40,100),Some(30));
        assert_eq!(get_for(&trigger).unwrap().hit_chance(Trigger::DamageTaken,mv,true,51,100),None);
        assert_eq!(crate::battle::apply_authored_damage_rules(20,&trigger,&rule,mv),30);
        rule.max_hp=100;rule.hp=50;assert!(crate::studio_abilities::heal_event(&mut rule,"turn_end_heal").is_some());assert_eq!(rule.hp,75);
        assert!(get("CUSTOM_TRIGGER").is_none());assert!(crate::studio_abilities::get("STUDIO_RULE").is_none());
    }
    #[test]
    fn trigger_snapshots_are_owned_immutable_and_absent_from_saves() {
        let mut dex=crate::Pokedex::load();let native=crate::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);
        assert_eq!(serde_json::from_value::<crate::Mon>(serde_json::to_value(&native).unwrap()).unwrap(),native);
        let mut value=definition();dex.set_preview_abilities(&value.to_string()).unwrap();let old=mon(&dex,"CUSTOM_TRIGGER");
        let weak=std::sync::Arc::downgrade(old.preview_authored_abilities.as_ref().unwrap());
        value["CUSTOM_TRIGGER"]["on_entry"][0]["stages"]=serde_json::json!(3);dex.set_preview_abilities(&value.to_string()).unwrap();let fresh=mon(&dex,"CUSTOM_TRIGGER");
        assert_eq!(get_for(&old).unwrap().changes(Trigger::Entry)[0].stages,2);assert_eq!(get_for(&fresh).unwrap().changes(Trigger::Entry)[0].stages,3);
        let saved=serde_json::to_value(&old).unwrap();assert!(saved.get("preview_authored_abilities").is_none());
        let restored:crate::Mon=serde_json::from_value(saved).unwrap();assert!(restored.preview_authored_abilities.is_none());assert_eq!(restored.ability.as_deref(),Some("CUSTOM_TRIGGER"));
        drop(old);assert!(weak.upgrade().is_none());assert!(native.preview_authored_abilities.is_none());
    }
    #[test]
    fn malformed_mixed_catalog_replacement_is_atomic_and_keeps_typed_fields() {
        let mut dex=crate::Pokedex::load();let valid=definition();dex.set_preview_abilities(&valid.to_string()).unwrap();
        let mut invalid=Vec::new();
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["unknown_field"]=serde_json::json!(true);invalid.push(v);
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["on_entry"][0]["stages"]=serde_json::json!(true);invalid.push(v);
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["on_entry"]=serde_json::json!([{"stat":"attack","stages":2},{"stat":"attack","stages":1}]);invalid.push(v);
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["on_damage_taken"]=serde_json::json!([]);v["CUSTOM_TRIGGER"]["damage_taken_heal_percent"]=serde_json::json!(0);invalid.push(v);
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["studio_retired"]=serde_json::json!(true);invalid.push(v);
        let mut v=valid.clone();v["CUSTOM_TRIGGER"]["rules"]=serde_json::json!([]);invalid.push(v);
        let mut v=valid.clone();v["STUDIO_RULE"]["rules"]=serde_json::json!("bad");invalid.push(v);
        let mut v=valid.clone();v["NO_SCHEMA"]=serde_json::json!({"display":"NO","description":"Missing discriminator."});invalid.push(v);
        let mut v=valid.clone();let ability=v["CUSTOM_TRIGGER"].take();v.as_object_mut().unwrap().remove("CUSTOM_TRIGGER");v["INTIMIDATE"]=ability;invalid.push(v);
        for bad in invalid {
            assert!(dex.set_preview_abilities(&bad.to_string()).is_err(),"{bad}");
            assert_eq!(get_for(&mon(&dex,"CUSTOM_TRIGGER")).unwrap().changes(Trigger::Entry)[0].stages,2);
            assert!(crate::studio_abilities::get_for(&mon(&dex,"STUDIO_RULE")).is_some());
        }
    }
}
