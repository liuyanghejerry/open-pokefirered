//! Data-authored stat changes shared by the single and double battle engines.
use serde::{Deserialize,Deserializer};
use crate::battle::StatKind;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Stat { Attack,Defense,Speed,SpAtk,SpDef,Accuracy,Evasion }
impl Stat {pub fn kind(self)->StatKind{match self{Self::Attack=>StatKind::Attack,Self::Defense=>StatKind::Defense,Self::Speed=>StatKind::Speed,Self::SpAtk=>StatKind::SpAtk,Self::SpDef=>StatKind::SpDef,Self::Accuracy=>StatKind::Accuracy,Self::Evasion=>StatKind::Evasion}}}
fn stages<'de,D:Deserializer<'de>>(d:D)->Result<i8,D::Error>{
 let n=i8::deserialize(d)?;
 if n==0||!(-6..=6).contains(&n){return Err(serde::de::Error::custom("stat stages require -6..-1 or 1..6"))}Ok(n)
}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatChange {
 pub stat:Stat,
 #[serde(deserialize_with="stages")]
 pub stages:i8,
}
impl StatChange {pub fn change(&self)->(StatKind,i8){(self.stat.kind(),self.stages)}}

/// Legacy single change or an ordered group sharing one move/accuracy check.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct StatChanges(pub Vec<StatChange>);
impl StatChanges {
 pub fn change(&self)->(StatKind,i8){self.0[0].change()}
 pub fn changes(&self)->Vec<(StatKind,i8)>{self.0.iter().map(StatChange::change).collect()}
}
impl<'de> Deserialize<'de> for StatChanges {
 fn deserialize<D:Deserializer<'de>>(d:D)->Result<Self,D::Error>{
  #[derive(Deserialize)] #[serde(untagged)] enum Input { Single(StatChange), Multiple(Vec<StatChange>) }
  let rows=match Input::deserialize(d)?{Input::Single(s)=>vec![s],Input::Multiple(v)=>v};
  let mut seen=std::collections::HashSet::new();
  if rows.is_empty()||rows.len()>7||rows.iter().any(|s|!seen.insert(s.stat as u8)){return Err(serde::de::Error::custom("stat changes require 1-7 distinct stats"))}
  Ok(Self(rows))
 }
}

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn grouped_stat_changes_preserve_order_and_reject_duplicate_or_empty(){
  let rows:StatChanges=serde_json::from_value(serde_json::json!([{"stat":"attack","stages":2},{"stat":"defense","stages":-1}])).unwrap();
  assert_eq!(rows.changes(),vec![(StatKind::Attack,2),(StatKind::Defense,-1)]);
  let legacy:StatChanges=serde_json::from_value(serde_json::json!({"stat":"speed","stages":1})).unwrap();assert_eq!(legacy.change(),(StatKind::Speed,1));
  for v in [serde_json::json!([]),serde_json::json!([{"stat":"attack","stages":1},{"stat":"attack","stages":-1}]),serde_json::json!([{"stat":"attack","stages":0}])]{assert!(serde_json::from_value::<StatChanges>(v).is_err());}
 }
 #[test] fn authored_stat_config_is_typed_and_bounded(){
  for n in [-6,-1,1,6]{let s:StatChange=serde_json::from_value(serde_json::json!({"stat":"sp_atk","stages":n})).unwrap();assert_eq!(s.change(),(StatKind::SpAtk,n));}
  for value in [serde_json::json!({"stat":"attack","stages":0}),serde_json::json!({"stat":"attack","stages":7}),serde_json::json!({"stat":"hp","stages":1}),serde_json::json!({"stat":"attack","stages":1,"extra":true})]{assert!(serde_json::from_value::<StatChange>(value).is_err());}
 }
}
