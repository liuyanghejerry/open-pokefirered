//! Editor-authored ability rules shared by both battle engines.
use std::{collections::BTreeMap, sync::OnceLock};
use serde::Deserialize;

#[derive(Debug,Clone,PartialEq,Deserialize)]
pub struct Ability {
    pub name: String,
    pub description: String,
    rules: Vec<Rule>,
}
#[derive(Debug,Clone,PartialEq,Deserialize)]
pub(crate) struct Rule {
    kind: String,
    move_type: Option<String>,
    #[serde(default)]
    category: String,
    #[serde(default)]
    hp_at_most: u32,
    #[serde(default)]
    percent: u32,
    #[serde(default)]
    weather: String,
    #[serde(default)]
    self_status: String,
    #[serde(default)]
    opponent_status: String,
    #[serde(default)]
    opponent_hp_at_least: u32,
    #[serde(default = "full_hp_percent")]
    opponent_hp_at_most: u32,
    #[serde(default)]
    turns: u8,
    #[serde(default)]
    stat: String,
    #[serde(default)]
    stages: i8,
}
fn full_hp_percent() -> u32 { 100 }

#[derive(Deserialize)]
struct Document { abilities: BTreeMap<String, Ability> }

pub(crate) fn parse_catalog(source:&str)->Result<BTreeMap<String,Ability>,serde_json::Error> {
    #[derive(Deserialize)] struct Raw {abilities:BTreeMap<String,serde_json::Value>}
    let raw:Raw=serde_json::from_str(source)?;
    raw.abilities.into_iter().filter(|(_,v)|v.get("rules").is_some()).map(|(id,v)|serde_json::from_value(v).map(|ability|(id,ability))).collect()
}

pub fn get(id: &str) -> Option<&'static Ability> {
    let raw = include_str!("../../../assets/editor/abilities.json");
    if raw.trim() == "{\"version\":1,\"abilities\":{}}" {
        return None;
    }
    static DOC: OnceLock<Document> = OnceLock::new();
    DOC.get_or_init(||Document{abilities:parse_catalog(raw).expect("Studio rule ability document")}).abilities.get(id)
}

/// Resolve rules through the current preview catalog, preserving native defaults.
pub fn get_for(mon:&crate::Mon)->Option<&Ability>{
    let id=mon.ability.as_deref()?;
    if mon.preview_authored_abilities.as_ref().is_some_and(|catalog|catalog.contains_key(id)){return None;}
    mon.preview_abilities.as_ref().and_then(|catalog|catalog.get(id)).or_else(||get(id))
}

pub fn parse_overrides(raw:&str,dex:&crate::Pokedex)->Result<BTreeMap<String,Ability>,String>{
    let values:BTreeMap<String,serde_json::Value>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
    if values.len()>128{return Err("特性草稿最多128项".into());}
    let native:serde_json::Value=serde_json::from_str(include_str!("../../../assets/summary/ability_text.json")).map_err(|e|e.to_string())?;
    let fields=|value:&serde_json::Value,keys:&[&str]|value.as_object().is_some_and(|o|o.len()==keys.len()&&keys.iter().all(|k|o.contains_key(*k)));
    let number=|value:&serde_json::Value,key:&str,lo:i64,hi:i64|value[key].as_i64().is_some_and(|n|(lo..=hi).contains(&n));
    for(id,value)in &values{
        let suffix=id.strip_prefix("STUDIO_").ok_or("自制特性需要STUDIO_标识")?;
        if suffix.is_empty()||suffix.len()>64||!suffix.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'_')||native.get(id).is_some()||!fields(value,&["name","description","rules"]){return Err(format!("特性草稿标识或字段无效：{id}"));}
        for(key,max)in [("name",18),("description",34)]{if !value[key].as_str().is_some_and(|s|!s.is_empty()&&s.len()<=max&&s.bytes().all(|c|(32..=126).contains(&c))){return Err(format!("特性文本无效：{id}"));}}
        let rules=value["rules"].as_array().ok_or("特性规则需要数组")?;
        if rules.is_empty()||rules.len()>8{return Err("特性规则需要1–8项".into());}
        let mut weather=false;
        for r in rules{
            let valid=match r["kind"].as_str().unwrap_or(""){
                "entry_weather"=>{let unique=!weather;weather=true;unique&&fields(r,&["kind","weather","turns"])&&matches!(r["weather"].as_str(),Some("rain"|"sun"|"sandstorm"|"hail"))&&number(r,"turns",0,8)},
                "entry_heal"|"turn_end_heal"=>(fields(r,&["kind","hp_at_most","percent"])||fields(r,&["kind","hp_at_most","percent","self_status"]))&&r.get("self_status").is_none_or(|v|matches!(v.as_str(),Some("any"|"healthy"|"afflicted"|"poison"|"burn"|"paralysis"|"sleep"|"freeze")))&&number(r,"hp_at_most",1,100)&&number(r,"percent",1,100),
                "entry_stat"|"turn_end_stat"=>fields(r,&["kind","hp_at_most","stat","stages"])&&number(r,"hp_at_most",1,100)&&number(r,"stages",-6,6)&&r["stages"].as_i64()!=Some(0)&&matches!(r["stat"].as_str(),Some("attack"|"defense"|"speed"|"sp_atk"|"sp_def"|"accuracy"|"evasion")),
                "damage_dealt"|"damage_taken"=>r.as_object().is_some_and(|o|{
                    let required=["kind","move_type","category","hp_at_most","percent"];
                    required.iter().all(|k|o.contains_key(*k))&&o.keys().all(|k|required.contains(&k.as_str())||["weather","self_status","opponent_status","opponent_hp_at_least","opponent_hp_at_most"].contains(&k.as_str()))
                })&&r.get("opponent_hp_at_least").is_none_or(|_|number(r,"opponent_hp_at_least",0,100))&&r.get("opponent_hp_at_most").is_none_or(|_|number(r,"opponent_hp_at_most",1,100))&&r["opponent_hp_at_least"].as_u64().unwrap_or(0)<=r["opponent_hp_at_most"].as_u64().unwrap_or(100)&&r.get("weather").is_none_or(|v|matches!(v.as_str(),Some("any"|"clear"|"rain"|"sun"|"sandstorm"|"hail")))&&["self_status","opponent_status"].iter().all(|key|r.get(*key).is_none_or(|v|matches!(v.as_str(),Some("any"|"healthy"|"afflicted"|"poison"|"burn"|"paralysis"|"sleep"|"freeze"))))&&number(r,"hp_at_most",1,100)&&number(r,"percent",1,400)&&(r["move_type"].is_null()||r["move_type"].as_str().is_some_and(|t|dex.type_id(t).is_some()))&&matches!(r["category"].as_str(),Some("any"|"physical"|"special")),
                _=>false,
            };if !valid{return Err(format!("特性规则无效：{id}"));}
        }
    }
    values.into_iter().map(|(id,v)|serde_json::from_value(v).map(|a|(id,a)).map_err(|e|e.to_string())).collect()
}

pub fn display_name(id: &str) -> String {
    get(id).map(|a| a.name.clone()).unwrap_or_else(|| id.replace('_', " "))
}

/// Entry weather is independent of HP thresholds, before entry healing. A
/// single rule per ability avoids contradictory weather in the same event.
pub fn entry_weather(mon: &crate::Mon) -> Option<(u8, u8, String)> {
    if mon.hp == 0 { return None; }
    let ability = get_for(mon)?;
    let rule = ability.rules.iter().find(|r| r.kind == "entry_weather")?;
    let weather = match rule.weather.as_str() { "rain" => 1, "sun" => 2, "sandstorm" => 3, "hail" => 4, _ => return None };
    Some((weather, rule.turns, format!("{}'s {} brought {}!", mon.display_name(), ability.name, rule.weather.to_uppercase())))
}

/// Ordered healing rules see HP after the preceding rule. No resurrection;
/// each matching rule restores a percentage of maximum HP, at least one HP.
pub(crate) fn heal_rules(mon: &mut crate::Mon, rules: &[Rule], kind: &str) -> bool {
    heal_rules_with_status(mon,rules,kind,mon.status)
}

pub(crate) fn heal_rules_with_status(mon: &mut crate::Mon, rules: &[Rule], kind: &str, status: Option<crate::battle::StatusCondition>) -> bool {
    let before = mon.hp;
    if before == 0 || mon.max_hp == 0 { return false; }
    for r in rules {
        if r.kind == kind && status_matches(&r.self_status,status) && u32::from(mon.hp) * 100 <= u32::from(mon.max_hp) * r.hp_at_most {
            let heal = (u32::from(mon.max_hp) * r.percent / 100).max(1);
            mon.hp = (u32::from(mon.hp) + heal).min(u32::from(mon.max_hp)) as u16;
        }
    }
    mon.hp > before
}

pub fn heal_event(mon: &mut crate::Mon, kind: &str) -> Option<String> {
    heal_event_with_status(mon,kind,mon.status)
}

/// Battle status lives separately from the persisted Mon snapshot.
pub fn heal_event_with_status(mon: &mut crate::Mon, kind: &str, status: Option<crate::battle::StatusCondition>) -> Option<String> {
    let ability = get_for(mon)?.clone();
    if !heal_rules_with_status(mon, &ability.rules, kind,status) { return None; }
    Some(format!("{}'s {} restored HP!", mon.display_name(), ability.name))
}

/// Self-directed stage changes, after healing in the matching event. Opponent
/// stat-drop guards are not involved. Standard stage caps remain authoritative.
pub fn stat_event(mon: &crate::Mon, stages: &mut crate::StatStages, kind: &str) -> Vec<String> {
    let Some(ability) = get_for(mon) else { return vec![]; };
    if mon.hp == 0 { return vec![]; }
    let mut lines = vec![];
    for rule in &ability.rules {
        if rule.kind != kind || u32::from(mon.hp)*100 > u32::from(mon.max_hp)*rule.hp_at_most { continue; }
        use crate::StatKind::*;
        let (stat, label) = match rule.stat.as_str() {
            "attack" => (Attack,"ATTACK"), "defense" => (Defense,"DEFENSE"),
            "speed" => (Speed,"SPEED"), "sp_atk" => (SpAtk,"SP. ATK"),
            "sp_def" => (SpDef,"SP. DEF"), "accuracy" => (Accuracy,"ACCURACY"),
            "evasion" => (Evasion,"EVASION"), _ => continue,
        };
        if stages.modify(stat,rule.stages) {
            let change = if rule.stages > 0 { "rose" } else { "fell" };
            lines.push(format!("{}'s {}: {} {}!",mon.display_name(),ability.name,label,change));
        }
    }
    lines
}

fn weather_matches(condition: &str, weather: u8) -> bool {
    match condition { "" | "any" => true, "clear" => weather == 0, "rain" => weather == 1,
        "sun" => weather == 2, "sandstorm" => weather == 3, "hail" => weather == 4, _ => false }
}

fn status_matches(condition:&str,status:Option<crate::battle::StatusCondition>)->bool {
    use crate::battle::StatusCondition::*;
    let afflicted=matches!(status,Some(Poison|Burn|Paralysis|Sleep(_)|Freeze));
    match condition {""|"any"=>true,"healthy"=>!afflicted,"afflicted"=>afflicted,
        "poison"=>matches!(status,Some(Poison)),"burn"=>matches!(status,Some(Burn)),
        "paralysis"=>matches!(status,Some(Paralysis)),"sleep"=>matches!(status,Some(Sleep(_))),
        "freeze"=>matches!(status,Some(Freeze)),_=>false}
}

fn apply(mut value: u64, ability: Option<&[Rule]>, kind: &str, hp: u16, max_hp: u16, move_type: &str, physical: bool, weather: u8, status:Option<crate::battle::StatusCondition>, opponent_status:Option<crate::battle::StatusCondition>, opponent_hp:(u16,u16)) -> u64 {
    if let Some(a) = ability {
        for r in a {
            if r.kind == kind && u32::from(opponent_hp.0)*100 >= u32::from(opponent_hp.1)*r.opponent_hp_at_least
                && u32::from(opponent_hp.0)*100 <= u32::from(opponent_hp.1)*r.opponent_hp_at_most && status_matches(&r.self_status,status) && status_matches(&r.opponent_status,opponent_status) && weather_matches(&r.weather, weather) && r.move_type.as_deref().is_none_or(|t| t == move_type)
                && (r.category == "any" || (r.category == "physical") == physical)
                && u32::from(hp) * 100 <= u32::from(max_hp) * r.hp_at_most {
                value = value.saturating_mul(u64::from(r.percent)) / 100;
            }
        }
    }
    value
}

/// Compose attacker then defender rules, in author order. Static damage and
/// status moves do not participate. Native-only battles preserve their result.
pub fn damage_percent(base: u32, attacker: &crate::Mon, defender: &crate::Mon, mv: &crate::MoveData, physical: bool, weather: u8) -> u32 {
    let atk = get_for(attacker).map(|a|a.rules.as_slice());
    let def = get_for(defender).map(|a|a.rules.as_slice());
    rules_damage_percent(base,attacker,defender,mv,physical,weather,atk,def)
}

pub(crate) fn rules_damage_percent(base:u32, attacker:&crate::Mon, defender:&crate::Mon, mv:&crate::MoveData, physical:bool, weather:u8, atk:Option<&[Rule]>, def:Option<&[Rule]>) -> u32 {
    if mv.power == 0 || matches!(mv.effect.as_str(), "EFFECT_SONICBOOM" | "EFFECT_COUNTER" | "EFFECT_LEVEL_DAMAGE" | "EFFECT_DRAGON_RAGE" | "EFFECT_OHKO" | "EFFECT_BIDE" | "EFFECT_PSYWAVE" | "EFFECT_SUPER_FANG" | "EFFECT_MIRROR_COAT" | "EFFECT_ENDEAVOR") || atk.is_none() && def.is_none() { return base; }
    let value = apply(u64::from(base), atk, "damage_dealt", attacker.hp, attacker.max_hp, &mv.move_type, physical, weather, attacker.status, defender.status, (defender.hp, defender.max_hp));
    apply(value, def, "damage_taken", defender.hp, defender.max_hp, &mv.move_type, physical, weather, defender.status, attacker.status, (attacker.hp, attacker.max_hp)).clamp(1, 1600) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opponent_hp_range_uses_exact_inclusive_bounds_and_damage_direction() {
        let mut dex=crate::Pokedex::load();
        let mut raw=serde_json::json!({"STUDIO_HP_RANGE":{"name":"HP RANGE","description":"Exact opponent HP range.","rules":[{"kind":"damage_dealt","move_type":null,"category":"any","hp_at_most":100,"percent":200,"opponent_hp_at_least":25,"opponent_hp_at_most":50}]}});
        for kind in ["damage_dealt","damage_taken"] {
            raw["STUDIO_HP_RANGE"]["rules"][0]["kind"]=serde_json::json!(kind);
            dex.set_preview_abilities(&raw.to_string()).unwrap();
            let mut owner=crate::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);owner.ability=Some("STUDIO_HP_RANGE".into());
            let mut other=owner.clone();other.ability=None;other.max_hp=200;
            for (hp,expected) in [(49,100),(50,200),(99,200),(100,200),(101,100),(200,100)] {
                other.hp=hp;
                let (attacker,defender)=if kind=="damage_dealt"{(&owner,&other)}else{(&other,&owner)};
                assert_eq!(damage_percent(100,attacker,defender,dex.move_("TACKLE").unwrap(),true,0),expected,"{kind} at {hp}/200");
                assert_eq!(damage_percent(100,attacker,defender,dex.move_("SONIC_BOOM").unwrap(),false,0),100);
            }
        }
        for (key,value) in [("opponent_hp_at_least",serde_json::json!(51)),("opponent_hp_at_most",serde_json::json!(24)),("opponent_hp_at_most",serde_json::json!(0)),("opponent_hp_at_most",serde_json::json!(101)),("opponent_hp_at_least",serde_json::json!(-1)),("opponent_hp_at_least",serde_json::json!(true)),("opponent_hp_at_most",serde_json::Value::Null),("opponent_hp_at_least",serde_json::json!(25.5))] {
            let mut bad=raw.clone();bad["STUDIO_HP_RANGE"]["rules"][0][key]=value;
            assert!(dex.set_preview_abilities(&bad.to_string()).is_err());
        }
    }

    #[test]
    fn opponent_status_conditions_follow_damage_pair() {
        use crate::battle::StatusCondition::*;
        let mut dex=crate::Pokedex::load();
        let rule=|kind:&str,self_status:&str,opponent_status:&str,percent:u32|serde_json::json!({"kind":kind,"self_status":self_status,"opponent_status":opponent_status,"percent":percent,"hp_at_most":100,"category":"any","move_type":null});
        let mut raw=serde_json::json!({"STUDIO_PAIR":{"name":"PAIR","description":"Pair conditions.","rules":[rule("damage_dealt","healthy","poison",200),rule("damage_taken","poison","burn",50)]}});
        dex.set_preview_abilities(&raw.to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);let mut b=a.clone();a.ability=Some("STUDIO_PAIR".into());b.ability=a.ability.clone();let mv=dex.move_("TACKLE").unwrap();
        assert_eq!(damage_percent(100,&a,&b,mv,true,0),100);
        b.status=Some(Poison);assert_eq!(damage_percent(100,&a,&b,mv,true,0),200);
        a.status=Some(Burn);assert_eq!(damage_percent(100,&a,&b,mv,true,0),50);
        b.status=Some(Burn);assert_eq!(damage_percent(100,&a,&b,mv,true,0),100);
        for invalid in [serde_json::Value::Null,serde_json::json!("confusion"),serde_json::json!(true)]{raw["STUDIO_PAIR"]["rules"][0]["opponent_status"]=invalid;assert!(dex.set_preview_abilities(&raw.to_string()).is_err());}
    }

    #[test]
    fn status_damage_conditions_use_rule_owner_and_combine_weather() {
        use crate::battle::StatusCondition::*;
        let mut dex=crate::Pokedex::load();
        let mut raw=serde_json::json!({"STUDIO_STATUS":{"name":"STATUS","description":"Status damage.","rules":[{"kind":"damage_dealt","self_status":"burn","weather":"rain","percent":200,"hp_at_most":100,"category":"any","move_type":null},{"kind":"damage_taken","self_status":"poison","percent":50,"hp_at_most":100,"category":"any","move_type":null}]}});
        dex.set_preview_abilities(&raw.to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);a.ability=Some("STUDIO_STATUS".into());let mut b=a.clone();
        let mv=dex.move_("TACKLE").unwrap();
        assert_eq!(damage_percent(100,&a,&b,mv,true,1),100);
        a.status=Some(Burn);assert_eq!(damage_percent(100,&a,&b,mv,true,1),200);assert_eq!(damage_percent(100,&a,&b,mv,true,0),100);
        b.status=Some(Poison);assert_eq!(damage_percent(100,&a,&b,mv,true,1),100);assert_eq!(damage_percent(100,&a,&b,mv,true,0),50);
        assert_eq!(damage_percent(100,&a,&b,dex.move_("SONIC_BOOM").unwrap(),false,1),100);
        for (name,status) in [("poison",Poison),("burn",Burn),("paralysis",Paralysis),("sleep",Sleep(2)),("freeze",Freeze)] {
            assert!(status_matches(name,Some(status)));assert!(status_matches("afflicted",Some(status)));assert!(!status_matches("healthy",Some(status)));assert!(!status_matches(name,Option::None));
        }
        for status in [Option::None,Some(None),Some(Confusion(3))]{assert!(status_matches("healthy",status));assert!(!status_matches("afflicted",status));}
        for invalid in [serde_json::Value::Null,serde_json::json!("confusion"),serde_json::json!(true)]{raw["STUDIO_STATUS"]["rules"][0]["self_status"]=invalid;assert!(dex.set_preview_abilities(&raw.to_string()).is_err());}
    }

    #[test]
    fn weather_damage_conditions_compose_and_preserve_fixed_damage() {
        let mut dex=crate::Pokedex::load();
        let rule=|kind:&str,weather:&str,percent:u32|serde_json::json!({"kind":kind,"weather":weather,"percent":percent,"hp_at_most":100,"category":"any","move_type":null});
        let mut raw=serde_json::json!({"STUDIO_CLIMATE":{"name":"CLIMATE","description":"Weather damage.","rules":[rule("damage_dealt","rain",200),rule("damage_taken","rain",50)]}});
        dex.set_preview_abilities(&raw.to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);a.ability=Some("STUDIO_CLIMATE".into());
        let mut b=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);
        let mv=dex.move_("TACKLE").unwrap();
        for weather in 0..=4 { assert_eq!(damage_percent(100,&a,&b,mv,true,weather),if weather==1{200}else{100}); }
        b.ability=a.ability.clone();assert_eq!(damage_percent(100,&a,&b,mv,true,1),100);
        b.ability=None;
        assert_eq!(damage_percent(100,&a,&b,dex.move_("SONIC_BOOM").unwrap(),false,1),100);
        for (name,code) in [("clear",0),("rain",1),("sun",2),("sandstorm",3),("hail",4)] {
            for actual in 0..=4 {assert_eq!(weather_matches(name,actual),actual==code);}
        }
        for invalid in [serde_json::json!(null),serde_json::json!("snow"),serde_json::json!(true)] {
            raw["STUDIO_CLIMATE"]["rules"][0]["weather"]=invalid;
            assert!(dex.set_preview_abilities(&raw.to_string()).is_err());
        }
    }

    #[test]
    fn owned_catalogs_run_rules_without_global_or_save_changes(){
        let mut dex=crate::Pokedex::load();
        let raw=serde_json::json!({"STUDIO_PREVIEW_RULES":{"name":"DRAFT POWER","description":"An owned preview ability.","rules":[
            {"kind":"damage_dealt","move_type":null,"category":"any","hp_at_most":100,"percent":200},
            {"kind":"turn_end_heal","hp_at_most":100,"percent":25},
            {"kind":"entry_weather","weather":"rain","turns":5},
            {"kind":"entry_stat","stat":"attack","stages":2,"hp_at_most":100}
        ]}});
        dex.set_preview_abilities(&raw.to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);a.ability=Some("STUDIO_PREVIEW_RULES".into());
        let b=crate::Mon::new(&crate::Pokedex::load(),"PIDGEY",10,&["TACKLE"]);
        assert_eq!(damage_percent(100,&a,&b,dex.move_("TACKLE").unwrap(),true,0),200);
        a.max_hp=100;a.hp=50;assert!(heal_event(&mut a,"turn_end_heal").is_some());assert_eq!(a.hp,75);
        assert_eq!(entry_weather(&a).unwrap().0,1);
        let mut stages=crate::StatStages::default();assert_eq!(stat_event(&a,&mut stages,"entry_stat").len(),1);assert_eq!(stages.attack,2);
        let mut replacement=raw.clone();replacement["STUDIO_PREVIEW_RULES"]["name"]=serde_json::json!("SECOND");
        dex.set_preview_abilities(&replacement.to_string()).unwrap();assert_eq!(get_for(&a).unwrap().name,"DRAFT POWER");
        let mut next=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);next.ability=a.ability.clone();assert_eq!(get_for(&next).unwrap().name,"SECOND");
        let saved=serde_json::to_value(&a).unwrap();assert!(saved.get("preview_abilities").is_none());
        let restored:crate::Mon=serde_json::from_value(saved).unwrap();assert!(get_for(&restored).is_none());assert!(get("STUDIO_PREVIEW_RULES").is_none());
        for bad_rule in [serde_json::json!({"kind":"entry_weather","weather":"storm","turns":1}),serde_json::json!({"kind":"turn_end_heal","percent":0,"hp_at_most":100}),serde_json::json!({"kind":"entry_stat","stat":"attack","stages":0,"hp_at_most":100})]{let mut bad=raw.clone();bad["STUDIO_PREVIEW_RULES"]["rules"]=serde_json::json!([bad_rule]);assert!(dex.set_preview_abilities(&bad.to_string()).is_err());}
        assert!(dex.has_preview_ability("STUDIO_PREVIEW_RULES"));
        let weak=std::sync::Arc::downgrade(a.preview_abilities.as_ref().unwrap());drop(a);assert!(weak.upgrade().is_none());
    }
    #[test]
    fn healing_status_conditions_gate_abilities_and_consumable_items() {
        use crate::battle::StatusCondition;
        let mut dex=crate::Pokedex::load();
        for kind in ["entry_heal","turn_end_heal"] {
            let rule=serde_json::json!({"kind":kind,"hp_at_most":50,"percent":25,"self_status":"poison"});
            let raw=serde_json::json!({"STUDIO_STATUS_RENEWAL":{"name":"RENEWAL","description":"Conditional healing.","rules":[rule.clone()]}});
            dex.set_preview_abilities(&raw.to_string()).unwrap();
            let mut mon=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);mon.ability=Some("STUDIO_STATUS_RENEWAL".into());mon.max_hp=100;mon.hp=50;
            assert!(heal_event(&mut mon,kind).is_none());assert_eq!(mon.hp,50);
            mon.status=Some(StatusCondition::Burn);assert!(heal_event(&mut mon,kind).is_none());
            mon.status=Some(StatusCondition::Poison);assert!(heal_event(&mut mon,kind).is_some());assert_eq!(mon.hp,75);assert_eq!(mon.status,Some(StatusCondition::Poison));
            assert!(heal_event(&mut mon,kind).is_none());mon.hp=0;assert!(heal_event(&mut mon,kind).is_none());
            for bad in [serde_json::Value::Null,serde_json::json!(false),serde_json::json!("confusion")] {
                let mut invalid=raw.clone();invalid["STUDIO_STATUS_RENEWAL"]["rules"][0]["self_status"]=bad;
                assert!(dex.set_preview_abilities(&invalid.to_string()).is_err());
            }
        }
        for kind in ["turn_end_heal","after_hit_heal"] {
            let raw=serde_json::json!({"STUDIO_STATUS_BERRY":{"display":"STATUS BERRY","consume":true,"rules":[{"kind":kind,"hp_at_most":50,"percent":25,"self_status":"poison"}]}});
            dex.set_preview_held_items(&raw.to_string()).unwrap();
            let mut mon=crate::Mon::new(&dex,"PIDGEY",10,&["TACKLE"]);mon.held_item=Some("STUDIO_STATUS_BERRY".into());mon.max_hp=100;mon.hp=50;
            assert!(crate::studio_items::held_heal_event(&mut mon,kind).is_none());assert!(mon.held_item.is_some());
            mon.status=Some(StatusCondition::Poison);mon.hp=51;
            assert!(crate::studio_items::held_heal_event(&mut mon,kind).is_none());assert!(mon.held_item.is_some());mon.hp=50;
            assert_eq!(crate::studio_items::held_heal_event(&mut mon,kind).unwrap().consumed.as_deref(),Some("STUDIO_STATUS_BERRY"));assert_eq!(mon.hp,75);assert!(mon.held_item.is_none());
            assert!(crate::studio_items::held_heal_event(&mut mon,kind).is_none());
        }
    }
    #[test]
    fn healing_rules_use_updated_hp_and_never_revive() {
        let a: Ability = serde_json::from_str(r#"{"name":"RENEWAL","description":"Healing.","rules":[
          {"kind":"entry_heal","hp_at_most":50,"percent":25},
          {"kind":"entry_heal","hp_at_most":50,"percent":25},
          {"kind":"turn_end_heal","hp_at_most":100,"percent":1}]}"#).unwrap();
        let d=crate::Pokedex::load();let mut m=crate::Mon::new(&d,"PIDGEY",5,&["TACKLE"]);
        m.max_hp=100;m.hp=50;
        assert!(heal_rules(&mut m,&a.rules,"entry_heal"));assert_eq!(m.hp,75,"second rule sees healed HP");
        assert!(!heal_rules(&mut m,&a.rules,"entry_heal"));
        m.max_hp=9;m.hp=1;assert!(heal_rules(&mut m,&a.rules,"turn_end_heal"));assert_eq!(m.hp,2,"round down with minimum one");
        m.hp=9;assert!(!heal_rules(&mut m,&a.rules,"turn_end_heal"));
        m.hp=0;assert!(!heal_rules(&mut m,&a.rules,"turn_end_heal"));assert_eq!(m.hp,0);
        m.max_hp=u16::MAX;m.hp=u16::MAX-1;assert!(heal_rules(&mut m,&a.rules,"turn_end_heal"));assert_eq!(m.hp,u16::MAX);
    }
    #[test]
    fn ordered_rules_check_holder_hp_type_and_category() {
        let a: Ability = serde_json::from_str(r#"{"name":"EMBER HEART","description":"Damage rules.","rules":[
          {"kind":"damage_dealt","move_type":"TYPE_FIRE","category":"special","hp_at_most":50,"percent":200},
          {"kind":"damage_dealt","move_type":null,"category":"any","hp_at_most":100,"percent":150},
          {"kind":"damage_taken","move_type":"TYPE_WATER","category":"any","hp_at_most":100,"percent":50}]}"#).unwrap();
        assert_eq!(apply(100,Some(&a.rules),"damage_dealt",50,100,"TYPE_FIRE",false,0,None,None,(100,100)),300);
        assert_eq!(apply(100,Some(&a.rules),"damage_dealt",51,100,"TYPE_FIRE",false,0,None,None,(100,100)),150);
        assert_eq!(apply(100,Some(&a.rules),"damage_dealt",50,100,"TYPE_FIRE",true,0,None,None,(100,100)),150);
        assert_eq!(apply(100,Some(&a.rules),"damage_dealt",50,100,"TYPE_WATER",false,0,None,None,(100,100)),150);
        assert_eq!(apply(100,Some(&a.rules),"damage_taken",50,100,"TYPE_WATER",false,0,None,None,(100,100)),50);
        assert_eq!(apply(100,None,"damage_taken",1,100,"TYPE_WATER",false,0,None,None,(100,100)),100);
    }
}
