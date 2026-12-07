//! Authored item behavior and icon sources, embedded with the item table.
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    None,
    Repel {
        steps: u32,
        consume: bool,
    },
    Escape {
        all_maps: bool,
        maps: Vec<String>,
        consume: bool,
    },
    LevelUp {
        consume: bool,
    },
    Teach {
        move_name: String,
        all_species: bool,
        species: Vec<String>,
        consume: bool,
    },
    Evolution {
        consume: bool,
        force: bool,
    },
    Ball {
        base: u8,
        bonus: u8,
        rule: String,
        guaranteed: bool,
        art_source: String,
    },
    Heal {
        amount: u16,
        full: bool,
        cure_all: bool,
    },
    Cure {
        status: String,
    },
    Revive {
        full: bool,
    },
    Pp {
        amount: u16,
        full: bool,
        all: bool,
    },
    Vitamin {
        stat: usize,
    },
    PpUp {
        max: bool,
    },
    XStat {
        stat: String,
    },
}
#[derive(Deserialize)]
struct Entry {
    name: String,
    studio_effect: Option<Effect>,
    studio_held: Option<Vec<crate::studio_abilities::Rule>>,
    #[serde(default)]
    studio_held_consume: bool,
    display: String,
    icon_source: Option<String>,
}
include!(concat!(env!("OUT_DIR"), "/static_studio_items.rs"));

fn entries() -> &'static HashMap<String, Entry> {
    static DATA: OnceLock<HashMap<String, Entry>> = OnceLock::new();
    DATA.get_or_init(|| {
        if STATIC_AUTHORED_ITEMS_JSON == "[]" {
            return HashMap::new();
        }
        serde_json::from_str::<Vec<Entry>>(STATIC_AUTHORED_ITEMS_JSON)
            .expect("parse authored item rules")
            .into_iter()
            .map(|e| (e.name.clone(), e))
            .collect()
    })
}
pub fn effect(name: &str) -> Option<&'static Effect> {
    entries().get(name)?.studio_effect.as_ref()
}
/// Owned preview rules. Presence with `null` explicitly clears a compiled rule.
pub type PreviewEffects = std::collections::BTreeMap<String, Option<Effect>>;
pub fn parse_preview_effects(raw: &str, dex: &crate::Pokedex) -> Result<PreviewEffects, String> {
    let rules: PreviewEffects = serde_json::from_str(raw).map_err(|e|e.to_string())?;
    if rules.len()>128 {return Err("道具效果草稿最多128项".into());}
    for (name, rule) in &rules {
        if name.is_empty() || name.len()>64 || !name.as_bytes()[0].is_ascii_uppercase() || !name.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'_') {return Err("道具效果标识无效".into());}
        let valid = match rule {
            None | Some(Effect::None | Effect::LevelUp{..} | Effect::Evolution{..} | Effect::Revive{..} | Effect::PpUp{..}) => true,
            Some(Effect::Heal{amount,..} | Effect::Pp{amount,..}) => *amount>0,
            Some(Effect::Repel{steps,..}) => (1..=65535).contains(steps),
            Some(Effect::Cure{status}) => matches!(status.as_str(),"ALL"|"POISON"|"PARALYSIS"|"SLEEP"|"BURN"|"FREEZE"),
            Some(Effect::Vitamin{stat}) => *stat<6,
            Some(Effect::XStat{stat}) => matches!(stat.as_str(),"attack"|"defense"|"speed"|"sp_atk"|"accuracy"),
            Some(Effect::Teach{move_name,all_species,species,..}) => dex.move_(move_name).is_some() && (*all_species||!species.is_empty()) && species.len()<=2048 && species.iter().all(|n|dex.species(n).is_some()) && species.iter().collect::<std::collections::HashSet<_>>().len()==species.len(),
            Some(Effect::Escape{all_maps,maps,..}) => (*all_maps||!maps.is_empty()) && maps.len()<=1024 && maps.iter().all(|m|crate::maps::GameMap::available().contains(&m.as_str())) && maps.iter().collect::<std::collections::HashSet<_>>().len()==maps.len(),
            Some(Effect::Ball{base,bonus,rule,art_source,..}) => *base>0 && *bonus>0 && (rule=="fixed"||bonus>=base) && matches!(rule.as_str(),"fixed"|"net"|"repeat"|"nest"|"timer") && matches!(art_source.as_str(),"POKE_BALL"|"GREAT_BALL"|"ULTRA_BALL"|"MASTER_BALL"|"SAFARI_BALL"|"NET_BALL"|"DIVE_BALL"|"NEST_BALL"|"REPEAT_BALL"|"TIMER_BALL"|"LUXURY_BALL"|"PREMIER_BALL"),
        };
        if !valid {return Err(format!("道具效果字段或引用无效：{name}"));}
    }
    Ok(rules)
}

pub fn icon_source(name: &str) -> Option<&'static str> {
    entries().get(name)?.icon_source.as_deref()
}

/// Context-dependent multiplier in tenths; no randomness is consumed here.
pub fn ball_bonus(
    name: &str,
    level: u8,
    water_or_bug: bool,
    already_caught: bool,
    turn: u32,
) -> Option<u8> {
    ball_bonus_with_effect(effect(name),level,water_or_bug,already_caught,turn)
}
pub fn ball_bonus_with_effect(effect:Option<&Effect>,level:u8,water_or_bug:bool,already_caught:bool,turn:u32)->Option<u8> {
    let Effect::Ball {
        base, bonus, rule, ..
    } = effect?
    else {
        return None;
    };
    Some(match rule.as_str() {
        "net" => {
            if water_or_bug {
                *bonus
            } else {
                *base
            }
        }
        "repeat" => {
            if already_caught {
                *bonus
            } else {
                *base
            }
        }
        "nest" => bonus.saturating_sub(level).max(*base),
        "timer" => (*base as u32)
            .saturating_add(turn.saturating_sub(1))
            .min(*bonus as u32) as u8,
        _ => *base,
    })
}
pub fn guaranteed_capture(name: &str) -> bool {
    matches!(
        effect(name),
        Some(Effect::Ball {
            guaranteed: true,
            ..
        })
    )
}
pub fn ball_art(name: &str) -> Option<&'static str> {
    match effect(name) {
        Some(Effect::Ball { art_source, .. }) => Some(art_source.as_str()),
        _ => None,
    }
}

/// Instance-owned held rules. An empty rules list explicitly clears a binding.
#[derive(Debug,Clone,PartialEq,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewHeldItem {
    pub display:String,
    rules:Vec<crate::studio_abilities::Rule>,
    pub consume:bool,
}
pub type PreviewHeldItems=std::collections::BTreeMap<String,PreviewHeldItem>;
pub fn parse_preview_held(raw:&str,dex:&crate::Pokedex)->Result<PreviewHeldItems,String>{
    let values:std::collections::BTreeMap<String,serde_json::Value>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
    if values.len()>128{return Err("携带道具草稿最多128项".into());}
    for (id,value) in &values {
        let row=value.as_object().ok_or("携带规则需要对象")?;
        if row.len()!=3||!row.contains_key("display")||!row.contains_key("rules")||!row.contains_key("consume")||!value["consume"].is_boolean()||!value["display"].as_str().is_some_and(|s|!s.is_empty()&&s.len()<=128&&s.chars().all(|c|!c.is_control())) {return Err("携带道具字段无效".into());}
        if id.is_empty()||id.len()>64||!id.as_bytes()[0].is_ascii_uppercase()||!id.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'_'){return Err("携带道具标识无效".into());}
        let rules=value["rules"].as_array().ok_or("携带规则需要数组")?;
        if rules.len()>8||(!rules.is_empty()&&!id.starts_with("STUDIO_")){return Err("自制携带规则需要STUDIO_标识及最多8项规则".into());}
        if rules.is_empty(){continue;}
        let mut check=rules.clone();
        for r in &mut check {
            match r["kind"].as_str(){Some("after_hit_heal")=>r["kind"]=serde_json::json!("turn_end_heal"),Some("damage_dealt"|"damage_taken"|"turn_end_heal")=>{},_=>return Err("携带规则类型无效".into())}
        }
        crate::studio_abilities::parse_overrides(&serde_json::json!({"STUDIO_HELD_VALIDATION":{"name":"HELD","description":"HELD RULES","rules":check}}).to_string(),dex)?;
    }
    values.into_iter().map(|(id,value)|serde_json::from_value(value).map(|v|(id,v)).map_err(|e|e.to_string())).collect()
}

/// Resolve through the currently held identity; swapping/removing a held item
/// immediately changes the applicable rule without changing the snapshot.
fn held_rules(mon:&crate::Mon)->Option<&[crate::studio_abilities::Rule]> {
    let name=mon.held_item.as_deref()?;
    if let Some(entry)=mon.preview_held_items.get(name){return Some(&entry.rules);}
    entries().get(name)?.studio_held.as_deref().filter(|r|!r.is_empty())
}
pub fn held_damage_percent(base:u32, attacker:&crate::Mon, defender:&crate::Mon, mv:&crate::MoveData, physical:bool, weather:u8) -> u32 {
    crate::studio_abilities::rules_damage_percent(base,attacker,defender,mv,physical,weather,held_rules(attacker),held_rules(defender))
}
pub struct HeldActivation { pub text: String, pub consumed: Option<String> }
pub fn held_turn_end(mon:&mut crate::Mon) -> Option<HeldActivation> { held_heal_event(mon,"turn_end_heal") }
pub fn held_heal_event(mon:&mut crate::Mon,kind:&str) -> Option<HeldActivation> {
    held_heal_event_with_status(mon,kind,mon.status)
}

pub fn held_heal_event_with_status(mon:&mut crate::Mon,kind:&str,status:Option<crate::battle::StatusCondition>) -> Option<HeldActivation> {
    let name=mon.held_item.as_deref()?;
    let (rules,consume,display)=if let Some(entry)=mon.preview_held_items.get(name){
        (entry.rules.clone(),entry.consume,entry.display.clone())
    }else{
        let entry=entries().get(name)?;
        (entry.studio_held.as_ref()?.clone(),entry.studio_held_consume,entry.display.clone())
    };
    if !crate::studio_abilities::heal_rules_with_status(mon,&rules,kind,status) { return None; }
    let consumed=if consume {mon.held_item.take()}else{None};
    Some(HeldActivation{text:format!("{} restored HP with {}!",mon.display_name(),display),consumed})
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    #[test]
    fn held_opponent_hp_range_tracks_current_pair_and_item_removal() {
        let mut dex=crate::Pokedex::load();
        dex.set_preview_held_items(&serde_json::json!({"STUDIO_HP_CHARM":{"display":"CHARM","consume":false,"rules":[{"kind":"damage_taken","opponent_hp_at_least":50,"opponent_hp_at_most":100,"move_type":null,"category":"any","hp_at_most":100,"percent":50}]}}).to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);let mut b=a.clone();
        a.max_hp=200;a.hp=100;b.held_item=Some("STUDIO_HP_CHARM".into());let mv=dex.move_("TACKLE").unwrap();
        assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),50);
        a.hp=99;assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),100);
        a.hp=200;b.hp=1;assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),50);
        b.held_item=None;assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),100);
    }

    #[test]
    fn held_status_conditions_follow_current_holder_and_weather() {
        let mut dex=crate::Pokedex::load();
        dex.set_preview_held_items(&serde_json::json!({"STUDIO_STATUS_CHARM":{"display":"CHARM","consume":false,"rules":[{"kind":"damage_dealt","self_status":"afflicted","opponent_status":"poison","weather":"rain","move_type":null,"category":"any","hp_at_most":100,"percent":200}]}}).to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);let mut b=a.clone();let mv=dex.move_("TACKLE").unwrap();a.held_item=Some("STUDIO_STATUS_CHARM".into());
        assert_eq!(held_damage_percent(100,&a,&b,mv,true,1),100);b.status=Some(crate::battle::StatusCondition::Poison);assert_eq!(held_damage_percent(100,&a,&b,mv,true,1),100);
        a.status=Some(crate::battle::StatusCondition::Burn);assert_eq!(held_damage_percent(100,&a,&b,mv,true,1),200);assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),100);
        b.status=Some(crate::battle::StatusCondition::Burn);assert_eq!(held_damage_percent(100,&a,&b,mv,true,1),100);
        a.held_item=None;assert_eq!(held_damage_percent(100,&a,&b,mv,true,1),100);
    }
    #[test]
    fn owned_held_rules_follow_current_item_consume_and_keep_snapshot() {
        let mut dex=crate::Pokedex::load();
        let raw=serde_json::json!({
            "STUDIO_HELD_POWER":{"display":"POWER","consume":false,"rules":[{"kind":"damage_dealt","move_type":null,"category":"any","hp_at_most":100,"percent":200}]},
            "STUDIO_HELD_GUARD":{"display":"GUARD","consume":false,"rules":[{"kind":"damage_taken","move_type":null,"category":"any","hp_at_most":100,"percent":50}]},
            "STUDIO_HELD_HEAL":{"display":"DRAFT BERRY","consume":true,"rules":[{"kind":"after_hit_heal","hp_at_most":50,"percent":25}]}
        });
        dex.set_preview_held_items(&raw.to_string()).unwrap();
        let mut a=crate::Mon::new(&dex,"CHARMANDER",50,&["SCRATCH"]);let mut b=crate::Mon::new(&dex,"SQUIRTLE",50,&["TACKLE"]);
        a.held_item=Some("STUDIO_HELD_POWER".into());let mv=dex.move_("SCRATCH").unwrap();
        assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),200);
        b.held_item=Some("STUDIO_HELD_GUARD".into());assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),100);
        a.held_item=None;assert_eq!(held_damage_percent(100,&a,&b,mv,true,0),50);
        a.held_item=Some("STUDIO_HELD_HEAL".into());a.max_hp=200;a.hp=40;
        assert!(held_turn_end(&mut a).is_none());assert_eq!(a.hp,40);
        let fired=held_heal_event(&mut a,"after_hit_heal").unwrap();assert_eq!(a.hp,90);assert_eq!(fired.consumed.as_deref(),Some("STUDIO_HELD_HEAL"));assert!(fired.text.contains("DRAFT BERRY"));assert!(held_heal_event(&mut a,"after_hit_heal").is_none());
        a.held_item=Some("STUDIO_HELD_HEAL".into());a.hp=0;assert!(held_heal_event(&mut a,"after_hit_heal").is_none());assert!(a.held_item.is_some());
        a.hp=200;assert!(held_heal_event(&mut a,"after_hit_heal").is_none());assert!(a.held_item.is_some());
        let mut changed=raw.clone();changed["STUDIO_HELD_POWER"]["rules"][0]["percent"]=serde_json::json!(300);dex.set_preview_held_items(&changed.to_string()).unwrap();
        a.held_item=Some("STUDIO_HELD_POWER".into());b.held_item=None;
        assert_eq!(held_damage_percent(100,&a,&b,dex.move_("SCRATCH").unwrap(),true,0),200);
        let mut fresh=crate::Mon::new(&dex,"CHARMANDER",50,&["SCRATCH"]);fresh.held_item=a.held_item.clone();assert_eq!(held_damage_percent(100,&fresh,&b,dex.move_("SCRATCH").unwrap(),true,0),300);
        let encoded=serde_json::to_string(&a).unwrap();assert!(!encoded.contains("preview_held_items"));
        let restored:crate::Mon=serde_json::from_str(&encoded).unwrap();assert!(restored.preview_held_items.is_empty());
        let weak=std::sync::Arc::downgrade(&fresh.preview_held_items);drop(fresh);drop(dex);assert!(weak.upgrade().is_none());
        assert!(entries().get("STUDIO_HELD_POWER").is_none());
    }

    #[test]
    fn owned_held_validation_rejects_invalid_rules_and_preserves_catalog() {
        let mut dex=crate::Pokedex::load();let valid=serde_json::json!({"STUDIO_HELD":{"display":"HELD","consume":false,"rules":[{"kind":"turn_end_heal","hp_at_most":50,"percent":25}]}});
        dex.set_preview_held_items(&valid.to_string()).unwrap();
        for rule in [serde_json::json!({"kind":"entry_weather","weather":"rain","turns":5}),serde_json::json!({"kind":"after_hit_heal","hp_at_most":0,"percent":25}),serde_json::json!({"kind":"turn_end_heal","hp_at_most":50,"percent":101})] {
            let mut invalid=valid.clone();invalid["STUDIO_HELD"]["rules"]=serde_json::json!([rule]);assert!(dex.set_preview_held_items(&invalid.to_string()).is_err());
        }
        let mut native=valid.clone();let rule=native["STUDIO_HELD"].take();native=serde_json::json!({"POTION":rule});assert!(dex.set_preview_held_items(&native.to_string()).is_err());
        let mut m=crate::Mon::new(&dex,"CHARMANDER",10,&["SCRATCH"]);m.max_hp=100;m.hp=10;m.held_item=Some("STUDIO_HELD".into());assert!(held_turn_end(&mut m).is_some());assert_eq!(m.hp,35);assert!(m.held_item.is_some());
    }

    #[test]
    fn owned_ball_bonus_preserves_conditional_rules() {
        let rule=|kind:&str|Effect::Ball{base:10,bonus:30,rule:kind.into(),guaranteed:false,art_source:"ULTRA_BALL".into()};
        for (kind,level,wet,caught,turn,want) in [
            ("fixed",1,false,false,1,10),("net",1,true,false,1,30),("net",1,false,false,1,10),
            ("repeat",1,false,true,1,30),("repeat",1,false,false,1,10),
            ("nest",5,false,false,1,25),("nest",100,false,false,1,10),
            ("timer",1,false,false,1,10),("timer",1,false,false,11,20),("timer",1,false,false,u32::MAX,30),
        ] {assert_eq!(ball_bonus_with_effect(Some(&rule(kind)),level,wet,caught,turn),Some(want));}
        assert_eq!(ball_bonus_with_effect(Some(&Effect::None),1,false,false,1),None);
    }

    #[test]
    fn preview_effect_validation_is_atomic_and_instance_local() {
        let mut dex=crate::Pokedex::load();
        dex.set_preview_item_effects(r#"{"POTION":{"kind":"heal","amount":77,"full":false,"cure_all":true}}"#).unwrap();
        assert!(matches!(dex.item_effect("POTION"),Some(Effect::Heal{amount:77,..})));
        let original=crate::Pokedex::load();
        assert_ne!(original.item_effect("POTION"),dex.item_effect("POTION"));
        for rule in [
            serde_json::json!({"kind":"heal","amount":0,"full":false,"cure_all":false}),
            serde_json::json!({"kind":"heal","amount":1,"full":false,"cure_all":false,"extra":true}),
            serde_json::json!({"kind":"cure","status":"INVALID"}),
            serde_json::json!({"kind":"vitamin","stat":6}),
            serde_json::json!({"kind":"repel","steps":65536,"consume":true}),
            serde_json::json!({"kind":"teach","move_name":"MISSING","species":[],"all_species":true,"consume":false}),
            serde_json::json!({"kind":"ball","base":20,"bonus":10,"rule":"timer","guaranteed":false,"art_source":"POKE_BALL"}),
            serde_json::json!({"kind":"escape","maps":["MISSING"],"all_maps":false,"consume":true}),
        ] {
            assert!(dex.set_preview_item_effects(&serde_json::json!({"POTION":rule}).to_string()).is_err());
            assert!(matches!(dex.item_effect("POTION"),Some(Effect::Heal{amount:77,..})));
        }
        dex.set_preview_item_effects(r#"{"POTION":{"kind":"none"}}"#).unwrap();
        assert!(matches!(dex.item_effect("POTION"),Some(Effect::None)));
        dex.set_preview_item_effects(r#"{"POTION":null}"#).unwrap();
        assert!(dex.item_effect("POTION").is_none());
    }
}
