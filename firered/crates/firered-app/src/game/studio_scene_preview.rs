//! An isolated game instance for replaying built scripts. Never loads or exports saves.
use super::*;
#[cfg(not(target_os = "none"))]
use serde::Deserialize;

#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {#[serde(default)] trainer_progress:std::collections::BTreeMap<String,u32>,#[serde(default)] rematch_ready:Vec<String>,#[serde(default)] party:Option<Vec<PartySeed>>,#[serde(default)] bag:Option<std::collections::BTreeMap<String,u16>>,map:String,script:String,x:i32,y:i32,#[serde(default)] owner:Option<String>,#[serde(default)] inputs:Vec<Press>,#[serde(default)] draft:Option<DraftInput>,#[serde(default)] flags:std::collections::BTreeMap<String,bool>,#[serde(default)] variables:std::collections::BTreeMap<String,u16>}
#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct PartySeed {#[serde(default)] friendship:Option<u8>,#[serde(default)] held_item:Option<String>,species:String,level:u8,moves:Vec<String>}
#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct Press {frame:u32,button:String}

pub(super) const ITEM_STD_PREFIX:&str="__STUDIO_ITEM_STD__::";
pub(super) const DRAFT_LABEL:&str="__STUDIO_SCENE_DRAFT__";
#[derive(Clone)]
#[cfg_attr(not(target_os = "none"), derive(Deserialize))]
#[cfg_attr(not(target_os = "none"), serde(deny_unknown_fields))]
pub(super) struct DraftMove {pub record:firered_data::MoveData,pub animation_source:String,#[cfg(not(target_os = "none"))] #[serde(default)] pub animation:Option<DraftAnimation>}
#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DraftAnimation {commands:serde_json::Value,assets:serde_json::Value}
#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftPokemon {
 species:firered_data::pokedex::SpeciesData,dex:firered_data::DexEntryText,
 growth_rate:String,learnset:Vec<(u8,String)>,evolutions:Vec<firered_data::growth::EvolutionEntry>,machines:Vec<u8>,
 graphics_source:String,cry_source:String,#[serde(default)] display_name:Option<String>,#[serde(default)] habitat:Option<usize>,
}
#[cfg(not(target_os = "none"))]
impl DraftPokemon {
 fn growth(&self)->firered_data::growth::SpeciesGrowth{firered_data::growth::SpeciesGrowth{growth_rate:self.growth_rate.clone(),learnset:self.learnset.clone(),evolutions:self.evolutions.clone(),machines:self.machines.clone()}}
}
pub(crate) type PreparedAnimation=(std::sync::Arc<firered_data::move_anims::MoveAnimsDb>,std::sync::Arc<firered_data::studio_graphics::PreviewSprites>);
#[cfg(not(target_os = "none"))]
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct DraftInput {#[serde(default)] card_layout:Option<serde_json::Value>,#[serde(default)] map_movements:std::collections::HashMap<String,std::collections::HashMap<String,Vec<String>>>,#[serde(default)] card_assets:Option<serde_json::Value>,#[serde(default)] rematches:std::collections::BTreeMap<String,Option<firered_data::rematches::RematchEntry>>,#[serde(default)] interface_assets:Option<serde_json::Value>,#[serde(default)] interfaces:std::collections::BTreeMap<String,serde_json::Value>,#[serde(default)] encounters:std::collections::BTreeMap<String,Option<firered_data::encounters::MapTable>>,#[serde(default)] templates:std::collections::BTreeMap<String,String>,#[serde(default)] layouts:std::collections::BTreeMap<String,firered_data::maps::PreviewLayout>,#[serde(default)] events:std::collections::BTreeMap<String,MapEvents>,#[serde(default)] npc_assets:Option<serde_json::Value>,#[serde(default)] map_music:std::collections::BTreeMap<String,Option<String>>,#[serde(default)] music:std::collections::BTreeMap<String,serde_json::Value>,#[serde(default)] sounds:std::collections::BTreeMap<String,serde_json::Value>,#[serde(default)] item_assets:Option<serde_json::Value>,#[serde(default)] held_items:serde_json::Value,#[serde(default)] item_effects:serde_json::Value,#[serde(default)] items:Vec<firered_data::items::ItemData>,#[serde(default)] cries:std::collections::BTreeMap<String,serde_json::Value>,#[serde(default)] abilities:std::collections::BTreeMap<String,serde_json::Value>,#[serde(default)] pokemon:Vec<DraftPokemon>,#[serde(default)] pokemon_assets:Option<serde_json::Value>,#[serde(default)] moves:Vec<DraftMove>,#[serde(default)] trainers:Vec<firered_data::trainers::TrainerData>,#[serde(default)] statements:Vec<(String,Vec<String>)>,#[serde(default)] movements:std::collections::HashMap<String,Vec<String>>,#[serde(default)] entry:Option<String>,#[serde(default)] branches:std::collections::HashMap<String,Vec<(String,Vec<String>)>>,#[serde(default)] texts:std::collections::HashMap<String,String>}
#[allow(dead_code)]
pub(super) struct DraftScene {pub map_movements:std::collections::HashMap<String,std::collections::HashMap<String,Vec<firered_data::movement::Instruction>>>,pub rematch_overrides:std::collections::BTreeSet<String>,pub rematches:firered_data::rematches::RematchTable,pub interfaces:std::collections::BTreeMap<String,crate::studio_ui::InterfaceState>,pub animations:std::collections::HashMap<String,PreparedAnimation>,pub moves:Vec<DraftMove>,pub trainers:Vec<firered_data::trainers::TrainerData>,pub entry:String,pub branches:std::collections::HashMap<String,Vec<(String,Vec<String>)>>,pub texts:std::collections::HashMap<String,String>,pub movements:std::collections::HashMap<String,Vec<firered_data::movement::Instruction>>}
#[cfg(not(target_os = "none"))]
impl DraftInput {
 fn apply_items(&self,game:&mut FireRedGame)->Result<(),String>{
  if self.items.len()>128{return Err("道具草稿最多128项".into());}
  let mut names=std::collections::HashSet::new();
  for item in &self.items {
   if !state_name(&format!("ITEM_{}",item.name),"ITEM_")||item.name.len()>64||!names.insert(item.name.replace('_',"").to_uppercase())||item.studio_retired||game.items.is_retired(&item.name)||item.display.is_empty()||item.display.len()>64||item.description.len()>1024||item.icon_source.as_deref().is_some_and(|source|firered_data::ItemDb::shared().get(source).is_none_or(|i|i.icon_source.is_some())||firered_data::ItemDb::shared().icon(source).is_none())||item.battle_usage>2||!matches!(item.pocket.as_deref(),Some("ITEMS"|"KEY_ITEMS"|"POKE_BALLS"|"TM_CASE"|"BERRY_POUCH"))||item.teach.as_deref().is_some_and(|m|game.pokedex.move_(m).is_none())||item.item_type.as_ref().is_some_and(|v|!game.items.iter().any(|i|i.item_type.as_ref()==Some(v)))||item.field_use_func.as_ref().is_some_and(|v|!game.items.iter().any(|i|i.field_use_func.as_ref()==Some(v)))||item.cures.as_ref().is_some_and(|v|!game.items.iter().any(|i|i.cures.as_ref()==Some(v))) {
    return Err(format!("道具草稿字段或引用无效：{}",item.name));
   }
   if game.items.get(&item.name).is_some_and(|original|original.name!=item.name){return Err(format!("道具草稿标识冲突：{}",item.name));}
  }
  game.items=firered_data::ItemDb::with_overrides(self.items.clone());
  if let Some(assets)=&self.item_assets{game.items.set_preview_graphics(std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&assets.to_string())?))?;}
  game.pokedex.set_preview_items(game.items.clone());Ok(())
 }
 fn apply_pokemon(&self,game:&mut FireRedGame)->Result<(),String>{
  if self.pokemon.is_empty(){if self.pokemon_assets.is_some(){return Err("物种素材需要对应物种草稿".into());}return Ok(());}
  if self.pokemon.len()>128{return Err("物种草稿最多128项".into());}
  let names:std::collections::HashSet<_>=self.pokemon.iter().map(|p|p.species.name.as_str()).collect();
  if names.len()!=self.pokemon.len(){return Err("物种草稿标识重复".into());}
  let native:serde_json::Value=serde_json::from_str(firered_data::growth::GROWTH_JSON).map_err(|e|e.to_string())?;
  let rates:std::collections::HashSet<_>=native["growth_rate"].as_object().unwrap().values().filter_map(|v|v.as_str()).collect();
  let kinds:std::collections::HashSet<_>=native["evolutions"].as_object().unwrap().values().flat_map(|v|v.as_array().unwrap()).filter_map(|v|v["kind"].as_str()).collect();
  let known=game.pokedex.species_names();
  for p in &self.pokemon{let s=&p.species;
   let valid_label=p.display_name.as_ref().is_none_or(|label|!label.is_empty()&&label.trim()==label&&label.chars().count()<=10&&label.chars().try_fold(0usize,|n,c|firered_data::font::LatinFont::code_char(c).map(|code|n+firered_data::font::LatinFont::width(code))).is_some_and(|n|n<=60));
   if !state_name(&format!("SPECIES_{}",s.name),"SPECIES_")||s.name.len()>64||s.studio_retired||!valid_label||p.habitat.is_some_and(|h|h>=9)||[s.base_hp,s.base_atk,s.base_def,s.base_speed,s.base_spatk,s.base_spdef].iter().any(|n|!(1..=255).contains(n))||s.egg_cycles==0||s.ev_yield.iter().any(|n|*n>3)||s.types.len()!=2||s.types.iter().any(|t|game.pokedex.type_id(t).is_none())||s.abilities.len()!=2||s.abilities.iter().any(|a|!game.pokedex.has_preview_ability(a)&&firered_data::studio_abilities::get(a).is_none()&&!known.iter().any(|n|game.pokedex.species(n).is_some_and(|v|v.abilities.contains(a))))||s.egg_groups.iter().any(|group|!known.iter().any(|n|game.pokedex.species(n).is_some_and(|v|v.egg_groups.contains(group))))||!rates.contains(p.growth_rate.as_str()){
    return Err(format!("物种草稿字段无效：{}",s.name));
   }
   if p.learnset.is_empty()||p.learnset.len()>512||p.learnset.iter().any(|(level,name)|!(1..=100).contains(level)||game.pokedex.move_(name).is_none())||p.learnset.windows(2).any(|w|w[0].0>w[1].0)||p.machines.iter().any(|n|!(1..=58).contains(n))||p.machines.iter().collect::<std::collections::HashSet<_>>().len()!=p.machines.len(){return Err(format!("物种学习表或机器无效：{}",s.name));}
   if p.evolutions.len()>16||p.evolutions.iter().any(|e|!kinds.contains(e.kind.as_str())||e.to==s.name||(!names.contains(e.to.as_str())&&game.pokedex.species(&e.to).is_none())||if e.kind.starts_with("EVO_LEVEL"){!e.param.parse::<u8>().is_ok_and(|n|(1..=100).contains(&n))}else if matches!(e.kind.as_str(),"EVO_ITEM"|"EVO_TRADE_ITEM"){game.items.get(e.param.strip_prefix("ITEM_").unwrap_or(&e.param)).is_none()}else{e.param.parse::<u8>().is_err()}){return Err(format!("物种进化引用无效：{}",s.name));}
   if p.dex.category.len()>4096||p.dex.desc.len()>4096||p.dex.height==0||p.dex.weight==0||p.dex.pokemon_scale==0||p.dex.trainer_scale==0||firered_data::IconDb::shared().front(&p.graphics_source).is_none()||game.pokedex.preview_cries().clip(&p.cry_source).is_none(){return Err(format!("物种图鉴或已构建素材来源无效：{}",s.name));}
  }
  let assets=self.pokemon_assets.clone().unwrap_or_else(||serde_json::json!({"tilesets":[]}));
  let images=std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&assets.to_string())?);
  game.pokedex.apply_species_overrides(self.pokemon.iter().map(|p|(p.species.clone(),p.growth())));
  game.pokedex.set_preview_dex_entries(self.pokemon.iter().map(|p|(p.species.name.clone(),p.dex.clone())).collect())?;
  for p in &self.pokemon{
   game.pokedex.set_species_display_name(&p.species.name,p.display_name.clone())?;
   game.pokedex.set_species_cry_source(&p.species.name,&p.cry_source)?;
   let habitat=p.habitat.or_else(||firered_data::dex_habitats::DexHabitats::default_category(&p.species.name,&p.graphics_source));
   if let Some(habitat)=habitat{game.pokedex.set_species_habitat(&p.species.name,habitat)?;}
  }
  game.pokedex.set_preview_graphics(self.pokemon.iter().map(|p|(p.species.name.clone(),p.graphics_source.clone())).collect(),images);
  Ok(())
 }
 fn apply_moves(&self,game:&mut FireRedGame)->Result<(),String>{
  if self.moves.len()>128{return Err("招式草稿最多128项".into());}let mut names=std::collections::HashSet::new();
  for draft in &self.moves{let m=&draft.record;
   if !state_name(&format!("MOVE_{}",m.name),"MOVE_")||m.name.len()>64||!names.insert(&m.name)||m.description.as_ref().is_some_and(|text|text.len()>512||text.split('\n').count()>4||text.split('\n').any(|line|line.chars().try_fold(0usize,|w,c|firered_data::font::LatinFont::code_char(c).map(|code|w+firered_data::font::LatinFont::width(code))).is_none_or(|w|w>104)))||m.studio_retired||m.pp==0||m.accuracy>100||m.secondary_effect_chance>100||game.pokedex.type_id(&m.move_type)!=Some(m.type_id)||!game.pokedex.all_moves().any(|original|original.effect==m.effect)||![0,1,2,4,8,16,32,64].contains(&m.target)||m.display_name.as_ref().is_some_and(|label|label.is_empty()||label.chars().count()>12||label.trim()!=label)||(draft.animation.is_none()&&firered_data::move_anims::MoveAnimsDb::shared().script_for(&draft.animation_source).is_none()){return Err(format!("招式草稿参数或动画来源无效：{}",m.name));}
  }
  game.pokedex.apply_move_overrides(self.moves.iter().map(|m|m.record.clone()));Ok(())
 }
 fn compile(&self,game:&FireRedGame,_owner:Option<usize>)->Result<DraftScene,String>{
  let entry=self.entry.clone().unwrap_or_else(||DRAFT_LABEL.into());let mut branches=self.branches.clone();
  if !self.statements.is_empty(){if !branches.is_empty(){return Err("不能同时提供线性指令和分支脚本".into());}branches.insert(entry.clone(),self.statements.clone());}
  if !branches.contains_key(&entry)||branches.len()>128||branches.values().any(|rows|rows.is_empty()||rows.len()>1024)||self.movements.len()>256||self.texts.len()>256||self.texts.values().any(|s|s.len()>8192){return Err("脚本草稿入口、分支、文本或移动序列上限无效".into());}
  // Native extraction includes the first following label's body after a table.
  // A table preview evaluates ordered rows once and never falls into that body.
  for rows in branches.values_mut() {
   let count=rows.iter().take_while(|(cmd,_)|cmd=="map_script_2").count();
   if count>0 {rows.truncate(count);for (cmd,_) in rows.iter_mut(){*cmd="goto_if_eq".into();}rows.push(("end".into(),vec![]));}
  }
  let mut movements=std::collections::HashMap::new();
  for(name,rows)in &self.movements{
   if rows.is_empty()||rows.len()>1024||rows.last().map(String::as_str)!=Some("step_end")||rows[..rows.len()-1].iter().any(|s|s=="step_end"){return Err("移动序列需要唯一的末尾 step_end".into());}
   let seq:Result<Vec<_>,_>=rows.iter().map(|row|firered_data::movement::Instruction::parse(row).ok_or_else(||format!("未知移动动作：{row}"))).collect();movements.insert(name.clone(),seq?);
  }
  if self.map_movements.len()>128{return Err("地图移动序列超过预览上限".into());}
  let mut map_movements=std::collections::HashMap::new();
  for(map,sequences)in &self.map_movements{
   if !self.layouts.contains_key(map)&&GameMap::load(map).is_none(){return Err(format!("移动序列地图不存在：{map}"));}
   if sequences.len()>1024{return Err("地图移动序列超过预览上限".into());}
   let mut compiled=std::collections::HashMap::new();
   for(name,rows)in sequences{
    if let Some(native)=firered_data::movement::MovementSet::shared().unchanged_local_sequence(map,name,rows){compiled.insert(name.clone(),native.to_vec());continue;}
    if name.is_empty()||name.len()>128||rows.is_empty()||rows.len()>1024||rows.last().map(String::as_str)!=Some("step_end")||rows[..rows.len()-1].iter().any(|s|s=="step_end"){return Err("地图移动序列格式无效".into());}
    let seq:Result<Vec<_>,_>=rows.iter().map(|row|firered_data::movement::Instruction::parse(row).ok_or_else(||format!("未知移动动作：{row}"))).collect();compiled.insert(name.clone(),seq?);
   }
   map_movements.insert(map.clone(),compiled);
  }
  if self.trainers.len()>64{return Err("预览训练师最多64个".into());}
  let mut trainer_ids=std::collections::HashSet::new();
  for trainer in &self.trainers{
   if !state_name(&format!("TRAINER_{}",trainer.id),"TRAINER_")||!trainer_ids.insert(&trainer.id)||trainer.name.is_empty()||trainer.name.len()>64||trainer.class.len()>128||trainer.class_display.len()>64||trainer.party.is_empty()||(trainer.double_battle&&trainer.party.len()<2)||trainer.party.len()>6||trainer.items.len()>4||trainer.items.iter().any(|id|game.items.get(id.trim_start_matches("ITEM_")).is_none())||trainer.pic.as_deref().is_some_and(|pic|firered_data::battle_bg::trainer_pic(pic).is_none()){
    return Err(format!("训练师草稿标识、外观或队伍配置无效：{}",trainer.id));
   }
   for mon in &trainer.party{
    if mon.held_item.as_deref().is_some_and(|id|game.items.get(id).is_none_or(|item|item.name!=id)){return Err(format!("训练师队员携带道具不存在：{}",trainer.id));}
    if !(1..=100).contains(&mon.level)||game.pokedex.species(&mon.species).is_none()||mon.moves.len()>4||mon.moves.iter().any(|m|game.pokedex.move_(m).is_none()){return Err(format!("训练师草稿需要已构建的物种与招式：{}",trainer.id));}
   }
  }
  if self.interfaces.len()>64{return Err("界面草稿最多64项".into());}
  let interface_assets=self.interface_assets.as_ref().map(|v|firered_data::studio_graphics::PreviewSprites::from_json(&v.to_string()).map(std::sync::Arc::new)).transpose()?;
  let mut interfaces=std::collections::BTreeMap::new();
  for(id,value)in &self.interfaces {if !state_name(id,"STUDIO_UI_"){return Err("自定义界面标识无效".into());}interfaces.insert(id.clone(),crate::studio_ui::InterfaceState::from_value_with_images(value,interface_assets.clone())?);}
  let trainer_db=firered_data::TrainerDb::with_overrides(self.trainers.clone());
  let rematches=firered_data::rematches::RematchTable::with_overrides(&self.rematches,&trainer_db)?;
  let text_exists=|id:&str|self.texts.contains_key(id)||firered_data::text_lines::line(id).is_some();
  for(cmd,args)in branches.values().flatten(){
   let valid=match cmd.as_str(){
    "showinterface"=>args.len()==1&&(interfaces.contains_key(&args[0])||crate::studio_ui::InterfaceState::new(&args[0]).is_some()),
    "lock"|"release"|"lockall"|"releaseall"|"waitse"|"waitmoncry"|"waitfanfare"|"waitstate"|"end"|"return"|"waitmessage"|"waitbuttonpress"|"closemessage"|"faceplayer"|"signmsg"|"normalmsg"=>args.is_empty(),
    "msgbox"=> (1..=2).contains(&args.len())&&(self.texts.contains_key(&args[0])||firered_data::text_lines::line(&args[0]).is_some())&&(args.len()==1||matches!(args[1].as_str(),"MSGBOX_DEFAULT"|"MSGBOX_NPC"|"MSGBOX_YESNO"|"MSGBOX_SIGN")),
    "message"=>args.len()==1&&(self.texts.contains_key(&args[0])||firered_data::text_lines::line(&args[0]).is_some()),
    "goto"|"call"|"goto_if_questlog"=>args.len()==1&&branches.contains_key(&args[0]),
    "setflag"|"clearflag"=>args.len()==1&&state_name(&args[0],"FLAG_"),
    "setvar"=>args.len()==2&&state_name(&args[0],"VAR_")&&(args[1].parse::<u16>().is_ok()||args[1].strip_prefix("0x").is_some_and(|v|u16::from_str_radix(v,16).is_ok())||firered_data::events::graphics_number(&args[1]).is_some()||game.local_id_number(&args[1]).is_some()||matches!(args[1].as_str(),"TRUE"|"FALSE"|"ITEM_NONE"|"SPECIES_NONE"|"SPECIES_EGG"|"MON_ICON_TINT_NORMAL"|"MON_ICON_TINT_BLACK"|"MON_ICON_TINT_PINK"|"MON_ICON_TINT_SEPIA")||args[1].strip_prefix("SPECIES_").is_some_and(|id|game.pokedex.species(id).is_some())),
    "copyvar"=>args.len()==2&&args.iter().all(|arg|state_name(arg,"VAR_")),
    "bufferleadmonspeciesname"=>args.len()==1&&matches!(args[0].as_str(),"STR_VAR_1"|"STR_VAR_2"|"STR_VAR_3"),
    "bufferspeciesname"=>args.len()==2&&matches!(args[0].as_str(),"STR_VAR_1"|"STR_VAR_2"|"STR_VAR_3")&&(state_name(&args[1],"VAR_")||args[1].strip_prefix("SPECIES_").is_some_and(|id|game.pokedex.species(id).is_some())),
    "textcolor"=>args.len()==1&&firered_data::SpeakerColor::from_script_name(&args[0]).is_some(),
    "addvar"|"subvar"=>args.len()==2&&state_name(&args[0],"VAR_")&&args[1].parse::<u16>().is_ok(),
    "goto_if_set"|"goto_if_unset"|"call_if_set"|"call_if_unset"=>args.len()==2&&state_name(&args[0],"FLAG_")&&branches.contains_key(&args[1]),
    "goto_if_eq"|"goto_if_ne"|"goto_if_lt"|"goto_if_le"|"goto_if_gt"|"goto_if_ge"|"call_if_eq"|"call_if_ne"|"call_if_lt"|"call_if_le"|"call_if_gt"|"call_if_ge"=>args.len()==3&&state_name(&args[0],"VAR_")&&(state_name(&args[1],"VAR_")||args[1].parse::<u16>().is_ok()||args[1].strip_prefix("0x").is_some_and(|v|u16::from_str_radix(v,16).is_ok())||matches!(args[1].as_str(),"SCR_MENU_CANCEL"|"SPECIES_NONE"|"POCKET_ITEMS"|"POCKET_KEY_ITEMS"|"POCKET_POKE_BALLS"|"POCKET_TM_CASE"|"POCKET_BERRY_POUCH"|"TRUE"|"FALSE"|"YES"|"NO"|"MALE"|"FEMALE"|"DIR_NORTH"|"DIR_SOUTH"|"DIR_EAST"|"DIR_WEST"|"PARTY_SIZE"|"B_OUTCOME_WON"|"B_OUTCOME_LOST"|"B_OUTCOME_DREW"|"B_OUTCOME_RAN"|"B_OUTCOME_PLAYER_TELEPORTED"|"B_OUTCOME_MON_FLED"|"B_OUTCOME_CAUGHT"|"B_OUTCOME_NO_SAFARI_BALLS"|"B_OUTCOME_FORFEITED"|"B_OUTCOME_MON_TELEPORTED"))&&branches.contains_key(&args[2]),
    "setwildbattle"|"seteventmon"=> (2..=3).contains(&args.len())&&args[0].strip_prefix("SPECIES_").is_some_and(|id|game.pokedex.species(id).is_some())&&args[1].parse::<u8>().is_ok_and(|n|(1..=100).contains(&n))&&(args.len()==2||matches!(args[2].as_str(),""|"0"|"ITEM_NONE")||args[2].strip_prefix("ITEM_").is_some_and(|id|game.items.get(id).is_some())),
    "getpartysize"=>args.is_empty(),
    "givemon"=>(2..=3).contains(&args.len())&&(state_name(&args[0],"VAR_")||args[0].strip_prefix("SPECIES_").is_some_and(|id|id!="NONE"&&game.pokedex.species(id).is_some()))&&args[1].parse::<u8>().is_ok_and(|n|(1..=100).contains(&n))&&(args.len()==2||matches!(args[2].as_str(),""|"0"|"ITEM_NONE")||state_name(&args[2],"VAR_")||args[2].strip_prefix("ITEM_").is_some_and(|id|game.items.get(id).is_some())),
    "giveegg"=>args.len()==1&&args[0].strip_prefix("SPECIES_").is_some_and(|id|id!="NONE"&&game.pokedex.species(id).is_some()),
    "dowildbattle"=>args.is_empty(),
    "specialvar"=>args.len()==2&&state_name(&args[0],"VAR_")&&matches!(args[1].as_str(),"StickerManGetBragFlags"|"DoesPlayerPartyContainSpecies"|"CapeBrinkGetMoveToTeachLeadPokemon"|"HasLearnedAllMovesFromCapeBrinkTutor"|"GetLeadMonFriendship"|"GetBattleOutcome"|"IsThereRoomInAnyBoxForMorePokemon"|"HasAllKantoMons"|"HasAllMons"|"PlayerPartyContainsSpeciesWithPlayerID"),
    "trainerbattle_rematch"|"trainerbattle_rematch_double"=>args.len()==(if cmd=="trainerbattle_rematch"{3}else{4})&&args[0].strip_prefix("TRAINER_").is_some_and(|id|trainer_db.get(id).is_some())&&args[1..].iter().all(|t|text_exists(t)),
    "trainerbattle_single"=> (3..=4).contains(&args.len())&&args[0].strip_prefix("TRAINER_").is_some_and(|id|trainer_db.get(id).is_some_and(|t|!t.party.is_empty()))&&text_exists(&args[1])&&text_exists(&args[2])&&(args.len()==3||["","TRUE","FALSE"].contains(&args[3].as_str())||branches.contains_key(&args[3])),
    "trainerbattle_no_intro"=>args.len()==2&&args[0].strip_prefix("TRAINER_").is_some_and(|id|trainer_db.get(id).is_some_and(|t|!t.party.is_empty()))&&text_exists(&args[1]),
    "giveitem"|"additem"|"removeitem"|"checkitem"|"checkitemspace"=> (1..=2).contains(&args.len())&&(state_name(&args[0],"VAR_")||args[0].strip_prefix("ITEM_").is_some_and(|id|game.items.get(id).is_some()))&&(args.len()==1||state_name(&args[1],"VAR_")||args[1].parse::<u16>().is_ok_and(|n|n>0)),
    "checkitemtype"=>args.len()==1&&(state_name(&args[0],"VAR_")||args[0].strip_prefix("ITEM_").is_some_and(|id|game.items.get(id).is_some())),
    "bufferstdstring"=>args.len()==2&&matches!(args[0].as_str(),"STR_VAR_1"|"STR_VAR_2"|"STR_VAR_3")&&firered_data::std_strings::id_of(&args[1]).is_some(),
    "bufferitemnameplural"=>args.len()==3&&matches!(args[0].as_str(),"STR_VAR_1"|"STR_VAR_2"|"STR_VAR_3")&&(state_name(&args[1],"VAR_")||args[1].strip_prefix("ITEM_").is_some_and(|id|game.items.get(id).is_some()))&&(state_name(&args[2],"VAR_")||args[2].parse::<u16>().is_ok_and(|n|n>0)),
    "setstepcallback"=>args.len()==1&&matches!(args[0].as_str(),"STEP_CB_ICE"|"STEP_CB_DUMMY"|"4"|"0"),
    "warphole"=>args.len()==1&&game.registry.resolve_name(&args[0]).is_some(),
    "warp"|"warpsilent"=>(args.len()==3||cmd=="warp"&&args.len()==4&&args[1]=="255")&&game.registry.resolve_name(&args[0]).and_then(|name|game.registry.find(name)).is_some_and(|map|{let i=args.len()-2;args[i].parse::<u16>().is_ok_and(|x|(x as usize)<map.map_width())&&args[i+1].parse::<u16>().is_ok_and(|y|(y as usize)<map.map_height())}),
    "waitmovement"=>args==&["0"],
    "multichoice"=>args.len()==4&&args[0].parse::<u8>().is_ok_and(|x|x<30)&&args[1].parse::<u8>().is_ok_and(|y|y<20)&&!game.multichoice_items(&args[2]).is_empty()&&matches!(args[3].as_str(),"TRUE"|"FALSE"|"0"|"1"),
    "hidemoneybox"|"updatemoneybox"=>args.is_empty(),
    "showmoneybox"=>args.len()==2&&args[0].parse::<u8>().is_ok_and(|x|x<30)&&args[1].parse::<u8>().is_ok_and(|y|y<20),
    "checkmoney"|"removemoney"=>args.len()==1&&args[0].parse::<u32>().is_ok_and(|amount|amount<=999999),
    "dofieldeffect"|"waitfieldeffect"=>args.len()==1&&matches!(args[0].as_str(),"FLDEFF_PHOTO_FLASH"|"FLDEFF_DESTROY_DEOXYS_ROCK"),
    "setfieldeffectargument"=>args.len()==2&&args[0].parse::<u16>().is_ok_and(|n|n<8)&&(args[1].parse::<u16>().is_ok()||state_name(&args[1],"VAR_")||game.local_id_number(&args[1]).is_some()||["MAP_GROUP(","MAP_NUM("].iter().any(|p|args[1].strip_prefix(p).and_then(|v|v.strip_suffix(')')).and_then(|v|firered_data::maps::script_map_number(v.trim())).is_some())),
    "fadescreen"=>args.len()==1&&matches!(args[0].as_str(),"FADE_TO_BLACK"|"FADE_FROM_BLACK"|"FADE_TO_WHITE"|"FADE_FROM_WHITE"),
    "setobjectxyperm"=>args.len()==3&&(args[0]=="VAR_LAST_TALKED"||game.local_id_number(&args[0]).is_some()||self.events.values().any(|events|events.objects.iter().any(|o|o.local_id.as_deref()==Some(args[0].as_str()))))&&args[1..].iter().all(|arg|arg.parse::<u16>().is_ok()||state_name(arg,"VAR_")),
    "addobject"|"removeobject"|"copyobjectxytoperm"=>args.len()==1&&(args[0]=="VAR_LAST_TALKED"||game.local_id_number(&args[0]).is_some()),
    "delay"=>args.len()==1&&args[0].parse::<u16>().is_ok(),
    "special"=>args.len()==1&&matches!(args[0].as_str(),"SetIcefallCaveCrackedIceMetatiles"|"EnterSafariMode"|"ExitSafariMode"|"IsThereRoomInAnyBoxForMorePokemon"|"CreateEnemyEventMon"|"DoDeoxysTriangleInteraction"|"SetDeoxysTrianglePalette"|"UpdateTrainerCardPhotoIcons"|"StickerManGetBragFlags"|"SampleResortGorgeousMonAndReward"|"IsSelectedMonEgg"|"ChooseMonForMoveRelearner"|"TeachMoveRelearnerMove"|"ChooseMonForMoveTutor"|"DisableMsgBoxWalkaway"|"CapeBrinkGetMoveToTeachLeadPokemon"|"HasLearnedAllMovesFromCapeBrinkTutor"|"ShakeScreen"|"StartLegendaryBattle"|"StartMarowakBattle"|"LoopWingFlapSound"|"QuestLog_CutRecording"|"SetFlavorTextFlagFromSpecialVars"|"SpawnCameraObject"|"RemoveCameraObject"|"ShowDiploma"|"HasAllKantoMons"|"HasAllMons"|"PlayerPartyContainsSpeciesWithPlayerID"),
    "playmoncry"=>args.len()==2&&args[0].strip_prefix("SPECIES_").is_some_and(|name|game.pokedex.species(name).is_some())&&["CRY_MODE_NORMAL","CRY_MODE_ENCOUNTER","CRY_MODE_WEAK","CRY_MODE_FAINT"].contains(&args[1].as_str()),
    "playfanfare"=>args.len()==1&&firered_data::sfx::fanfares().iter().any(|f|firered_data::sfx::id_of(&args[0])==Some(f.song_id)),
    "playse"=>args.len()==1&&(game.sfx.is_sound_effect(&args[0])||args[0]=="MUS_PHOTO"),
    "playbgm"=>(1..=2).contains(&args.len())&&game.sfx.is_music(&args[0])&&(args.len()==1||args[1].parse::<u8>().is_ok()),
    "savebgm"|"fadenewbgm"=>args.len()==1&&game.sfx.is_music(&args[0]),
    "fadedefaultbgm"=>args.is_empty(),
    "fadeoutbgm"|"fadeinbgm"=>args.len()==1&&args[0].parse::<u8>().is_ok_and(|speed|speed<=63),
    "applymovement"=>args.len()==2&&args.iter().all(|a|!a.is_empty()&&a.len()<=128),
    _=>false,
   };if !valid{return Err(format!("演出预览指令或引用无效：{cmd} {args:?}"));}
  }
  if branches.keys().any(|name|name.starts_with(ITEM_STD_PREFIX)){return Err("预览分支使用了保留的标准脚本名称".into());}
  if branches.values().flatten().any(|(cmd,_)|cmd=="giveitem"){
   // Use the corpus closure, including pocket, capacity, messages and fanfare.
   let donor=firered_data::object_scripts::runnable_labels().into_iter().filter_map(firered_data::object_scripts::get).find(|script|script.stmts.contains_key("Std_ObtainItem")).ok_or("当前构建缺少标准领取脚本")?;
   let mut pending=vec!["Std_ObtainItem"];
   while let Some(name)=pending.pop(){
    let key=format!("{ITEM_STD_PREFIX}{name}");if branches.contains_key(&key){continue;}
    let rows=donor.stmts.get(name).ok_or("标准领取脚本分支缺失")?;
    let mut result=Vec::new();
    for row in rows{
     let mut args:Vec<String>=row.args.iter().map(|s|s.to_string()).collect();
     if row.cmd.starts_with("call")||row.cmd.starts_with("goto"){
      if let Some(target)=row.args.last().filter(|target|donor.stmts.contains_key(**target)){
       pending.push(*target);*args.last_mut().unwrap()=format!("{ITEM_STD_PREFIX}{target}");
      }
     }
     result.push((row.cmd.to_string(),args));
    }
    branches.insert(key,result);
   }
  }
  let mut animations=std::collections::HashMap::new();
  for m in &self.moves{if let Some(a)=&m.animation{let(db,sprites)=crate::studio_animation_preview::prepare(&a.commands.to_string(),&a.assets.to_string())?;animations.insert(m.record.name.clone(),(std::sync::Arc::new(db),std::sync::Arc::new(sprites)));}}
  Ok(DraftScene{map_movements,rematch_overrides:self.rematches.keys().cloned().collect(),rematches,interfaces,animations,moves:self.moves.clone(),trainers:self.trainers.clone(),entry,branches,texts:self.texts.clone(),movements})
 }
}

#[cfg(not(target_os = "none"))]
fn state_name(name:&str,prefix:&str)->bool{name.starts_with(prefix)&&name.len()>prefix.len()&&name.len()<=128&&name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}

#[cfg(not(target_os = "none"))]
pub struct ScenePreview {game:FireRedGame,config:Config,frame:u32,pending_entry:Option<String>}
#[cfg(not(target_os = "none"))]
impl ScenePreview {
    pub fn new(encoded:&str)->Result<Self,String>{
        if encoded.len()>128*1024*1024{return Err("场景预览请求过大".into());}
        let config:Config=serde_json::from_str(encoded).map_err(|e|format!("场景参数无效：{e}"))?;
        if config.inputs.len()>256 || config.inputs.iter().any(|p|p.frame>=6000||!matches!(p.button.as_str(),"A"|"B"|"Up"|"Down"|"Left"|"Right"|"Start"|"Select")){return Err("预览输入仅支持 6000 帧内的 A/B/Start/Select/方向键，最多 256 次".into());}
        if config.draft.is_none(){let script=firered_data::object_scripts::get(&config.script).or_else(||firered_data::object_scripts::get_trigger(&config.script)).ok_or("当前构建中不存在该脚本")?;
        if !script.runnable{return Err("当前构建尚不能运行该脚本".into());}}
        if config.flags.len()>128||config.variables.len()>128||config.flags.keys().any(|s|!state_name(s,"FLAG_"))||config.variables.keys().any(|s|!state_name(s,"VAR_")){return Err("初始状态需要最多128个FLAG_及128个VAR_标识".into());}
        crate::sfx::notify_external_preview_frame(0);
        let bootstrap = {
            let mut bootstrap = config.map.as_str();
            let mut seen = std::collections::HashSet::new();
            while GameMap::load(bootstrap).is_none() {
                if !seen.insert(bootstrap) {
                    return Err("地图模板存在循环".into());
                }
                bootstrap = config
                    .draft
                    .as_ref()
                    .and_then(|draft| draft.templates.get(bootstrap))
                    .ok_or("新地图缺少已构建模板")?;
            }
            bootstrap
        };
        let mut game = FireRedGame::new_with_slot(bootstrap, true, crate::storage::SaveSlot::Memory(None))?;
        if let Some(draft)=&config.draft{
            game.registry.apply_preview_maps(&draft.layouts,&draft.templates)?;
            game.map=game.registry.find(&config.map).ok_or("初始草稿地图不存在")?.clone();
        }
        if let Some(draft)=&config.draft{if !draft.music.is_empty(){game.sfx.set_preview_music(std::sync::Arc::new(firered_data::studio_audio::PreviewMusicCatalog::from_json(&serde_json::to_string(&draft.music).map_err(|e|e.to_string())?)?));}if !draft.sounds.is_empty(){game.sfx.set_preview_sounds(std::sync::Arc::new(firered_data::studio_audio::PreviewSounds::from_json(&serde_json::to_string(&draft.sounds).map_err(|e|e.to_string())?)?));}if !draft.cries.is_empty(){game.pokedex.set_preview_cries(&serde_json::to_string(&draft.cries).map_err(|e|e.to_string())?)?;}if !draft.abilities.is_empty(){game.pokedex.set_preview_abilities(&serde_json::to_string(&draft.abilities).map_err(|e|e.to_string())?)?;}draft.apply_moves(&mut game)?;draft.apply_items(&mut game)?;draft.apply_pokemon(&mut game)?;if !draft.item_effects.is_null(){
 if !draft.item_effects.as_object().is_some_and(|rules|rules.keys().all(|id|game.items.get(id).is_some_and(|i|i.name==*id))){return Err("道具效果需要对应的实例道具记录".into());}
 game.pokedex.set_preview_item_effects(&draft.item_effects.to_string())?;
 }if !draft.held_items.is_null(){
 if !draft.held_items.as_object().is_some_and(|rules|rules.keys().all(|id|game.items.get(id).is_some_and(|i|i.name==*id))){return Err("携带规则需要对应实例道具记录".into());}
 game.pokedex.set_preview_held_items(&draft.held_items.to_string())?;
 }}
        if let Some(draft)=&config.draft{
            if draft.encounters.len()>128||draft.encounters.keys().any(|name|game.registry.find(name).is_none()){return Err("遭遇草稿地图不存在或超过128张".into());}
            game.encounters.apply_preview(&draft.encounters,|name|game.pokedex.species(name).is_some())?;
            for name in draft.layouts.keys(){
                let map=game.registry.get(name);
                if !game.sfx.is_music(map.instance_music()) || !game.sfx.is_music(map.instance_default_music()) {return Err(format!("地图属性引用未加载的音乐：{name}"));}
            }
            if draft.map_music.len()>1024{return Err("地图音乐草稿最多1024项".into());}
            for (map,music) in &draft.map_music {
                if game.registry.find(map).is_none()||music.as_deref().is_some_and(|name|!game.sfx.is_music(name)){return Err(format!("地图音乐草稿的地图或音乐无效：{map}"));}
            }
            game.studio.map_music=draft.map_music.clone();
            // New() started compiled map music before the draft catalog existed.
            // Re-resolve even unchanged bindings: their AUDIO_ record may be edited.
            game.play_map_music();
        }
        if let Some(raw)=config.draft.as_ref().and_then(|draft|draft.card_layout.as_ref()){
            game.studio.card_layout=Some(std::sync::Arc::new(crate::studio_ui::CardLayout::from_json(&raw.to_string())?));
        }
        if let Some(raw)=config.draft.as_ref().and_then(|draft|draft.card_assets.as_ref()){
            game.studio.card_assets=Some(std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&raw.to_string())?));
        }
        if let Some(raw)=config.draft.as_ref().and_then(|draft|draft.npc_assets.as_ref()){
            let assets=std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&raw.to_string())?);
            if assets.npc_targets().any(|name|assets.npc(name).is_none()){return Err("人物草稿移除绑定后没有原生素材可恢复".into());}
            for (name,sheet) in &mut game.sprites{if let Some(replacement)=assets.npc(name){*sheet=replacement;}}
            game.studio.npc_assets=Some(assets);
        }
        if let Some(draft)=&config.draft{
            if draft.events.len()>128{return Err("事件草稿最多128张地图".into());}
            let mut effective_events=draft.events.clone();
            for name in draft.layouts.keys(){if !effective_events.contains_key(name){
                let map=game.registry.get(name);
                // Native data contains off-map events. Revalidate inherited events
                // when shrinking; unchanged geometry must preserve that behavior.
                let cropped=GameMap::load(name).is_none_or(|base|map.map_width()<base.map_width()||map.map_height()<base.map_height());
                if cropped{effective_events.insert(name.clone(),MapEvents::parse(map.events_json()).map_err(|e|e.to_string())?);}
            }}
            for(name,events)in &effective_events{
                let map=game.registry.find(name).ok_or_else(||format!("事件草稿地图不存在：{name}"))?;
                if events.objects.len()>256||events.warps.len()>256||events.bg_events.len()>1024||events.coord_events.len()>1024||events.connections.len()>64{return Err("地图事件草稿条目过多".into());}
                let coordinates=events.objects.iter().map(|e|(e.x,e.y)).chain(events.warps.iter().map(|e|(e.x,e.y))).chain(events.bg_events.iter().map(|e|(e.x,e.y))).chain(events.coord_events.iter().map(|e|(e.x,e.y)));
                if coordinates.into_iter().any(|(x,y)|x<0||y<0||x>=map.map_width() as i32||y>=map.map_height() as i32){return Err(format!("事件草稿坐标超出地图：{name}"));}
                let mut ids=std::collections::HashSet::new();
                if events.objects.iter().filter_map(|o|o.local_id.as_deref()).any(|id|id.is_empty()||!ids.insert(id)){return Err("事件草稿NPC标识重复或为空".into());}
                for connection in &events.connections{if let Some(dest)=&connection.map_name{
                    let target=game.registry.find(dest).ok_or("事件草稿连接地图不存在")?;
                    let vertical=matches!(connection.direction,firered_data::events::ConnectDir::Up|firered_data::events::ConnectDir::Down);
                    let (own,other)=if vertical{(map.map_width(),target.map_width())}else{(map.map_height(),target.map_height())};
                    let offset=connection.offset as i64;if offset>=own as i64||offset+other as i64<=0{return Err("事件草稿连接没有重叠边界".into());}
                }}
                for warp in &events.warps{if let Some(dest)=&warp.dest_map_name{
                    let target=game.registry.find(dest).ok_or("事件草稿传送目的地不存在")?;
                    let target_events=draft.events.get(dest).cloned().unwrap_or_else(||MapEvents::parse(target.events_json()).expect("embedded events parse"));
                    if target_events.warp_tile(warp.dest_warp_id).is_none(){return Err("事件草稿传送落点不存在".into());}
                }}
            }
            game.studio.map_events=draft.events.clone();
        }
        // Entry callbacks can inspect inventory or immediately start a battle.
        // Seed player resources before executing any authored map phase.
        if let Some(items)=&config.bag{
            if items.len()>256{return Err("初始背包条目过多".into());}
            game.bag=firered_data::Bag::default();
            for(id,count)in items{if *count==0||game.items.get(id).is_none()||!game.bag.add_with_items(&game.items,id,*count){return Err(format!("初始背包道具或容量无效：{id}"));}}
        }
        if let Some(party)=&config.party{
            if party.is_empty()||party.len()>6{return Err("初始队伍需要1至6只宝可梦".into());}
            game.party.clear();
            for seed in party{
                if !(1..=100).contains(&seed.level)||game.pokedex.species(&seed.species).is_none()||seed.moves.is_empty()||seed.moves.len()>4||seed.moves.iter().any(|m|game.pokedex.move_(m).is_none()){return Err("初始队伍的物种、等级或招式无效".into());}
                if seed.held_item.as_deref().is_some_and(|id|game.items.get(id).is_none()){return Err("初始队伍携带道具不存在".into());}
                let mut mon=firered_data::Mon::new(&game.pokedex,&seed.species,seed.level,&seed.moves.iter().map(String::as_str).collect::<Vec<_>>());mon.held_item=seed.held_item.clone();game.stamp_mon_origin(&mut mon);if let Some(friendship)=seed.friendship{mon.friendship=friendship;}game.party.push(mon);
            }
        }
        game.sfx.set_cry_sources(game.pokedex.cry_sources());
        game.sfx.set_preview_cries(game.pokedex.preview_cries());
        Self::seed_trainers(&mut game,&config)?;
        // Entry callbacks run during enter_review_map, before NPC spawning.
        // Install the complete draft closure first so their custom roots and
        // resource references use the same transaction as the preview entry.
        if let Some(draft)=&config.draft{
            game.studio.scene_draft=Some(std::sync::Arc::new(draft.compile(&game,None)?));
        }
        for(name,set)in &config.flags{if *set{game.set_flag(name);}else{game.clear_flag(name);}}
        for(name,value)in &config.variables{game.set_var(name,*value);}
        if config.x<0||config.y<0||config.x>=game.map.map_width() as i32||config.y>=game.map.map_height() as i32{return Err("预览起点需要地图内的可通行格".into());}
        game.teleport(config.x,config.y);
        game.actor.set_facing(Direction::Down);
        if !config.flags.is_empty()||!config.variables.is_empty()||!game.studio.map_events.is_empty()||config.draft.as_ref().is_some_and(|d|!d.layouts.is_empty()){
            game.enter_review_map(&config.map,config.x,config.y,Direction::Down);
            // Map transitions reset temporary variables; explicit preview seeds win.
            for(name,value)in &config.variables{game.set_var(name,*value);}
        }
        if game.map.is_blocked(game.actor.tile().0,game.actor.tile().1){return Err("预览起点需要地图内的可通行格".into());}
        let entry=game.studio.scene_draft.as_ref().map(|d|d.entry.clone()).unwrap_or_else(||config.script.clone());
        let mut preview=Self{game,config,frame:0,pending_entry:Some(entry)};
        preview.start_pending_entry()?;
        if let Some(error)=&preview.game.studio.scene_error{return Err(error.clone());}
        if preview.game.script_run.as_ref().is_some_and(|run|run.frames.len()>128){return Err("预览脚本调用深度超过128，请检查递归调用".into());}
        Ok(preview)
    }
    fn start_pending_entry(&mut self)->Result<(),String>{
        if self.game.script_run.is_some() || self.game.field_callback_continuation.is_some() || !self.game.pending_map_callbacks.is_empty() || !self.game.map_warp_continuations.is_empty(){return Ok(());}
        let Some(entry)=self.pending_entry.take() else{return Ok(());};
        // Resolve the object after initialization, which may move or replace NPCs.
        let owner=match self.config.owner.as_deref().filter(|s|!s.is_empty()){
            Some(_) if self.game.map.name()!=self.config.map=>return Err("初始化已切换地图，原地图的演出 NPC 上下文已失效".into()),
            Some(handle)=>Some(self.game.scene_object(handle).ok_or("初始化结束后找不到演出 NPC")?),None=>None,
        };
        // A direct preview entry must seed the same facing context as an NPC interaction.
        let facing=match self.config.variables.get("VAR_FACING").copied() {
            Some(1)=>Direction::Down,Some(2)=>Direction::Up,Some(3)=>Direction::Left,Some(4)=>Direction::Right,
            _=>owner.and_then(|id|self.game.npcs.get(id)).map(|npc|{
                let (x,y)=npc.tile();let (px,py)=self.game.actor.tile();if x==px&&y<py{Direction::Up}else if x==px&&y>py{Direction::Down}else if y==py&&x<px{Direction::Left}else if y==py&&x>px{Direction::Right}else{Direction::Down}
            }).unwrap_or(Direction::Down),
        };
        self.game.actor.set_facing(facing);
        if !self.config.variables.contains_key("VAR_FACING") {self.game.vars.set("VAR_FACING",match facing{Direction::Down=>1,Direction::Up=>2,Direction::Left=>3,Direction::Right=>4});}
        // Explicit preview readiness is applied after map callbacks spawn the
        // current objects, to the same local-ID state the VS SEEKER writes.
        for trainer in &self.config.rematch_ready {
            for npc in self.game.npcs.iter().filter(|npc|npc.trainer_id.as_deref()==Some(trainer.as_str())) {
                self.game.trainer_rematches.set(npc.local_id_num as usize,1);
            }
        }
        if let Some(owner)=owner {self.game.select_object_event(owner);}
        if !self.game.start_script(&entry,owner){return Err("无法启动预览脚本".into());}
        Ok(())
    }

    fn seed_trainers(game:&mut FireRedGame,config:&Config)->Result<(),String>{
        let trainers=game.trainer_db();let rematches=game.rematch_table();
        if config.trainer_progress.len()>128||config.rematch_ready.len()>128||config.trainer_progress.iter().any(|(id,w)|trainers.get(id).is_none()||*w>1_000_000)||config.rematch_ready.iter().any(|id|!config.trainer_progress.contains_key(id)||!rematches.is_rematchable(id)){return Err("初始训练师进度或再战就绪标识无效".into());}
        for(id,wins)in &config.trainer_progress{game.defeated_trainers.push(id.clone());game.rematch_wins.push((id.clone(),*wins));}
        game.rematch_ready=config.rematch_ready.clone();Ok(())
    }
    /// Seek backwards by rebuilding this fresh scene, not by changing any player save.
    pub fn render(&mut self,requested:u32)->Result<Vec<u8>,String>{
        if let Some(error)=&self.game.studio.scene_error{return Err(error.clone());}
        if let Some(error)=&self.game.legacy_field_text.fault{return Err(error.clone());}
        if requested>6000{return Err("场景预览最多 6000 帧".into());}
        if requested<self.frame{return Err("回退需要重新创建场景".into());}
        while self.frame<requested{
            let mut input=InputState::new();
            for press in self.config.inputs.iter().filter(|p|p.frame==self.frame){input.press(match press.button.as_str(){"A"=>GbButton::A,"B"=>GbButton::B,"Up"=>GbButton::Up,"Down"=>GbButton::Down,"Left"=>GbButton::Left,"Start"=>GbButton::Start,"Select"=>GbButton::Select,_=>GbButton::Right});}
            crate::sfx::notify_external_preview_frame(self.frame + 1);
            self.game.update(&input);self.frame+=1;
            self.start_pending_entry()?;
            if let Some(error)=&self.game.studio.scene_error{return Err(error.clone());}
        if let Some(error)=&self.game.legacy_field_text.fault{return Err(error.clone());}
            if self.game.script_run.as_ref().is_some_and(|run|run.frames.len()>128){return Err("预览脚本调用深度超过128，请检查递归调用".into());}
        }
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));self.game.draw(&mut fb);
        let mut bytes=fb.data;
        let mut watch=std::collections::BTreeMap::new();let mut names:Vec<&str>=self.config.flags.keys().chain(self.config.variables.keys()).map(String::as_str).collect();
        if let Some(draft)=&self.game.studio.scene_draft{for(_,args)in draft.branches.values().flatten(){names.extend(args.iter().map(String::as_str).filter(|s|s.starts_with("FLAG_")||s.starts_with("VAR_")));}}
        if self.game.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.values().flatten().any(|(cmd,_)|matches!(cmd.as_str(),"giveitem"|"additem"|"removeitem"|"checkitem"|"checkitemspace"|"showinterface"))){names.push("VAR_RESULT");}
        if let Some(menu)=&self.game.studio.interface{names.extend(menu.condition_names());names.extend(menu.value_names());}
        for name in names{watch.insert(name,if name.starts_with("FLAG_"){serde_json::json!(self.game.has_flag(name))}else{serde_json::json!(self.game.var_value(name))});}
        let bag:std::collections::BTreeMap<_,_>=self.game.items.iter().filter_map(|item|{let count=self.game.bag.count(&item.name);(count>0).then_some((item.name.clone(),count))}).collect();
        let battle=self.game.battle.as_ref().map(|b|serde_json::json!({"phase":b.debug_phase(),"ghost":b.studio_ghost_observation(),"move_cursor":b.debug_move_cursor_dbg(),"moves":b.player.moves,"trainer":b.trainer_name,"trainer_id":b.trainer_id,"enemy":b.enemy.species,"enemy_hp":b.enemy.hp,"hp_display":b.studio_hp_observation(),"player":b.player.species,"player_hp":b.player.hp,"weather":b.current_weather(),"player_ability":b.player.ability,"enemy_ability":b.enemy.ability})).or_else(||self.game.double_battle.as_ref().map(|b|b.studio_snapshot()));
        let party:Vec<_>=self.game.party.iter().map(|m|serde_json::json!({"species":m.species,"level":m.level,"hp":m.hp,"max_hp":m.max_hp,"is_egg":m.is_egg,"modern_fateful_encounter":m.modern_fateful_encounter,"held_item":m.held_item,"friendship":m.friendship,"moves":m.moves})).collect();
        let menu=self.game.menu.as_ref().map(|m|serde_json::json!({"state":format!("{:?}",m.state),"trainer_card":if matches!(m.state,crate::battle::MenuState::Player){Some(serde_json::json!({"side":if m.trainer_card_back{"back"}else{"front"},"stickers":(["VAR_HOF_BRAG_STATE","VAR_EGG_BRAG_STATE","VAR_LINK_WIN_BRAG_STATE"].map(|id|self.game.vars.get(id)))}))}else{None},"cursor":m.cursor,"party_cursor":m.party_cursor,"summary_cursor":m.summary_cursor_row,"move_selection":m.move_select.as_ref().map(|s|serde_json::json!({"target":s.target,"move":s.name,"purpose":format!("{:?}",s.purpose)})),"bag_pocket":m.bag_pocket,"message":m.message,"bag_item":crate::battle::StartMenu::pocket_items(&self.game.bag,&self.game.items,m.bag_pocket).get(m.cursor).map(|(name,_)|name)}));
        let status=serde_json::json!({"money":self.game.money,"trainer_progress":self.game.rematch_wins.iter().cloned().collect::<std::collections::BTreeMap<_,_>>(),"rematch_ready":self.game.rematch_ready,"menu":menu,"interface":self.game.studio.interface.as_ref().map(|menu|menu.debug_snapshot()),"battle":battle,"party":party,"outcome":self.game.battle_outcome,"bag":bag,"watch":watch,"source":if self.config.draft.is_some(){"draft"}else{"built"},"frame":self.frame,"map":self.game.map.name(),"script":self.game.script_trace_snapshot()["active"],"diploma_open":self.game.diploma.is_some(),"choices":self.game.multichoice.as_ref().map(|m|serde_json::json!({"labels":m.row_labels(),"cursor":m.menu.cursor,"ignore_b":m.ignore_b})),"notice":self.game.notice,"dialogue":self.game.debug_dialogue_open(),"field_message":self.game.native_field_message.debug(),"moving":self.game.movements.len(),"camera_locked":self.game.camera_locked,"script_locked":self.game.script_lock,"player":[self.game.actor.px(),self.game.actor.py()],"finished":self.pending_entry.is_none()&&self.game.pending_map_callbacks.is_empty()&&self.game.map_warp_continuations.is_empty()&&!self.game.map_callback_active&&self.game.screen_fade.is_none()&&self.game.warp_anim.is_none()&&self.game.diploma.is_none()&&self.game.menu.is_none()&&self.game.script_run.is_none()&&self.game.movements.is_empty()&&!self.game.debug_dialogue_open()&&self.game.battle.is_none()&&self.game.double_battle.is_none()&&self.game.trainer_intro.is_none()&&!self.game.pending_cb2_whiteout&&self.game.whiteout_text.is_none()&&self.game.whiteout_blackout.is_none()});
        bytes.extend_from_slice(status.to_string().as_bytes());Ok(bytes)
    }
    pub fn frame(&self)->u32{self.frame}
}

#[cfg(test)]mod tests{
 use super::*;

 #[cfg(not(target_arch = "wasm32"))]
 #[test]
 fn hall_of_fame_preview_writes_only_its_own_save_slot() {
     let dir = std::env::temp_dir().join(format!("firered-studio-hof-{}", std::process::id()));
     crate::storage::set_save_directory(&dir).unwrap();
     let config = serde_json::json!({
         "map": "PokemonLeague_HallOfFame", "script": "RecordCorner_EventScript_Attendant",
         "x": 5, "y": 12, "party": [{"species": "PIDGEY", "level": 5, "moves": ["TACKLE"]}],
         "inputs": (180..3500).step_by(18).map(|frame| serde_json::json!({"frame": frame, "button": "A"})).collect::<Vec<_>>()
     }).to_string();
     let mut player = FireRedGame::new("PalletTown").unwrap();
     player.player_name = "ORIGINAL".into();
     let original = player.to_save().to_json();
     for platform_save in [None, Some(&original)] {
         if let Some(raw) = platform_save { crate::storage::write_save(raw).unwrap(); }
         let mut preview = ScenePreview::new(&config).unwrap();
         assert!(!preview.game.save_slot.exists());
         preview.render(3500).unwrap();
         let saved = preview.game.save_slot.read_hall_of_fame().unwrap();
         let saved = firered_data::SaveState::from_json(&saved).unwrap();
         assert_eq!(saved.party[0].species, "PIDGEY");
         assert!(saved.party[0].champion_ribbon);
         assert!(saved.hall_of_fame_records[0].is_some());
         let other = ScenePreview::new(&config).unwrap();
         assert!(!other.game.save_slot.exists());
         assert_eq!(crate::storage::read_save().transpose().unwrap().as_ref(), platform_save);
     }
     std::fs::remove_dir_all(dir).unwrap();
 }

 // Observe the actual published field printer; never create a Dialogue for
 // a script just to retain the old preview-test representation.
 fn published_text(g:&FireRedGame)->Option<String>{crate::game::tests::field082_text_now(g)}
 fn advance_until(scene:&mut ScenePreview,limit:u32,ready:impl Fn(&FireRedGame)->bool){
  let end=(scene.frame+limit).min(6000);
  while !ready(&scene.game)&&scene.frame<end {scene.render(scene.frame+1).unwrap();}
  assert!(ready(&scene.game),"native callback did not reach the expected state by frame {}: {}",scene.frame,scene.game.script_trace_snapshot());
 }
 #[test]
 fn authored_rematch_script_wins_and_releases_wait_with_draft_text() {
  let mut row=serde_json::from_str::<Vec<serde_json::Value>>(include_str!("../../../../assets/trainers.json")).unwrap().into_iter().find(|r|r["id"]=="YOUNGSTER_BEN").unwrap();
  row["id"]=serde_json::json!("STUDIO_SCRIPT_REMATCH_STAGE");row["party"]=serde_json::json!([{"species":"PIDGEY","level":3,"iv":0,"moves":["TACKLE"]}]);
  let inputs:Vec<_>=(10..5000).step_by(20).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect();
  let mut value=serde_json::json!({"map":"Route3","script":"Entry","x":29,"y":11,"party":[{"species":"CHARIZARD","level":80,"moves":["FLAMETHROWER"]}],"trainer_progress":{"YOUNGSTER_CALVIN":0},"rematch_ready":["YOUNGSTER_CALVIN"],"inputs":inputs,"draft":{"trainers":[row],"rematches":{"YOUNGSTER_CALVIN":{"map":"ROUTE3","stages":["YOUNGSTER_CALVIN","STUDIO_SCRIPT_REMATCH_STAGE"]}},"texts":{"Intro":"DRAFT REMATCH!$","Lost":"DRAFT DEFEAT!$"},"statements":[["trainerbattle_rematch",["TRAINER_YOUNGSTER_CALVIN","Intro","Lost"]],["setflag",["FLAG_STUDIO_REMATCH_WON"]],["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  advance_until(&mut scene,5000,|g|published_text(g).is_some_and(|t|t.contains("DRAFT REMATCH")));
  assert!(scene.game.dialogue.is_none());
  advance_until(&mut scene,5000,|g|g.battle.is_some());
  assert_eq!(scene.game.battle.as_ref().unwrap().trainer_id.as_deref(),Some("STUDIO_SCRIPT_REMATCH_STAGE"));
  assert!(scene.game.battle.as_ref().unwrap().trainer_defeat_text.as_ref().unwrap().contains("DRAFT DEFEAT"));
  assert!(!scene.game.has_flag("FLAG_STUDIO_REMATCH_WON"));
  advance_until(&mut scene,5000,|g|g.battle_outcome==1&&g.battle.is_none()&&g.script_run.is_none()&&!g.script_lock);
  // Original TryDoRematchBattle releases and ends after victory. The
  // statements following the macro belong only to its unready return path.
  assert!(!scene.game.has_flag("FLAG_STUDIO_REMATCH_WON"));assert_eq!(scene.game.battle_outcome,1);assert_eq!(scene.game.rematch_wins,vec![("YOUNGSTER_CALVIN".into(),1)]);assert!(scene.game.battle.is_none());assert!(scene.game.rematch_ready.is_empty());
  let mut double=value.clone();double["draft"]["texts"]["Short"]=serde_json::json!("NEED TWO PARTNERS!$");double["draft"]["statements"]=serde_json::json!([["trainerbattle_rematch_double",["TRAINER_YOUNGSTER_CALVIN","Intro","Lost","Short"]],["end",[]]]);
  let mut limited=ScenePreview::new(&double.to_string()).unwrap();advance_until(&mut limited,5000,|g|published_text(g).is_some_and(|t|t.contains("TWO PARTNERS")));assert!(limited.game.battle.is_none());assert!(limited.game.double_battle.is_none());assert!(limited.game.dialogue.is_none());assert_eq!(limited.game.rematch_ready,vec!["YOUNGSTER_CALVIN"]);
  value["rematch_ready"]=serde_json::json!([]);let mut unready=ScenePreview::new(&value.to_string()).unwrap();unready.render(1).unwrap();assert!(unready.game.battle.is_none());assert_eq!(unready.game.rematch_wins,vec![("YOUNGSTER_CALVIN".into(),0)]);
 }
 #[test]
 fn preview_party_friendship_and_owner_are_explicit_and_bounded() {
  let mut value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"party":[{"species":"TOGEPI","level":5,"moves":["GROWL"],"friendship":255}],"draft":{"entry":"Entry","branches":{"Entry":[["specialvar",["VAR_STUDIO_FRIENDSHIP","GetLeadMonFriendship"]],["setvar",["VAR_0x8004","SPECIES_TOGEPI"]],["specialvar",["VAR_STUDIO_OWN","PlayerPartyContainsSpeciesWithPlayerID"]],["end",[]]]}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(10).unwrap();
  assert_eq!(scene.game.vars.get("VAR_STUDIO_FRIENDSHIP"),6);assert_eq!(scene.game.vars.get("VAR_STUDIO_OWN"),1);
  for bad in [serde_json::json!(-1),serde_json::json!(256),serde_json::json!(1.5)] {value["party"][0]["friendship"]=bad;assert!(ScenePreview::new(&value.to_string()).is_err());}
 }
 #[test]
 fn native_egg_gentleman_runs_as_editable_draft() {
  const ENTRY:&str="FiveIsland_WaterLabyrinth_EventScript_EggGentleman";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let mut branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  branches.insert("PreviewBoot".into(),vec![("delay".into(),vec!["10".into()]),("goto".into(),vec![ENTRY.into()])]);
  for (friendship,count,received,egg,foreign) in [(0,1,false,false,false),(255,1,false,false,false),(255,6,false,false,false),(0,1,true,false,false),(0,1,true,true,false),(0,1,true,false,true)] {
   let presses:Vec<_>=(30..3000).step_by(20).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect();
   let value=serde_json::json!({"map":"FiveIsland_WaterLabyrinth","script":"PreviewBoot","owner":ENTRY,"x":14,"y":12,"inputs":presses,"flags":{"FLAG_GOT_TOGEPI_EGG":received},"draft":{"entry":"PreviewBoot","branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   let mut mon=firered_data::Mon::new(&scene.game.pokedex,if received{"TOGEPI"}else{"PIDGEY"},5,&["GROWL"]);
   mon.friendship=friendship;mon.is_egg=egg;mon.ot_id=scene.game.trainer_id ^ if foreign{0x10000}else{0};
   scene.game.party=vec![mon;count];
   scene.game.script_run.as_mut().unwrap().owner=scene.game.npcs.iter().position(|n|n.script==ENTRY);
   assert_eq!(scene.game.script_run.as_ref().unwrap().label,DRAFT_LABEL);
   // Stop at this interaction's completion; later scheduled A presses would
   // talk to the real gentleman again after the authored entry released.
   for frame in 1..=2999 {scene.render(frame).unwrap();if scene.pending_entry.is_none()&&scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&!scene.game.script_lock{break;}}
   let awarded=!received&&friendship==255&&count<6;
   assert_eq!(scene.game.party.len(),count+usize::from(awarded));
   assert_eq!(scene.game.has_flag("FLAG_GOT_TOGEPI_EGG"),received||awarded);
   assert_eq!(scene.game.has_flag("FLAG_NO_ROOM_FOR_TOGEPI_EGG"),!received&&friendship==255&&count==6);
   assert_eq!(scene.game.story_flags.iter().any(|f|f=="fame_DAISY_2"),received&&!egg&&!foreign);
   if awarded {assert!(scene.game.party.last().unwrap().is_egg);}
   assert!(scene.game.script_run.is_none(),"friendship={friendship} received={received} egg={egg} foreign={foreign}: {:?}",scene.game.script_run.as_ref().map(|run|(&run.frames,&run.wait,run.delay)));assert!(!scene.game.script_lock);
  }
 }
 #[test]
 fn authored_givemon_preserves_level_moves_item_and_storage_results() {
  for (count,full_pc,result) in [(1,false,0),(6,false,1),(6,true,2)] {
   let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"draft":{"entry":"Entry","branches":{"Entry":[["delay",["10"]],["setvar",["VAR_STUDIO_SPECIES","SPECIES_EEVEE"]],["givemon",["VAR_STUDIO_SPECIES","25","ITEM_POTION"]],["end",[]]]}}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   let base=firered_data::Mon::new(&scene.game.pokedex,"PIDGEY",5,&["TACKLE"]);
   scene.game.party=vec![base.clone();count];
   if full_pc {for b in &mut scene.game.pc_boxes {b.mons=vec![base.clone();firered_data::save::PC_BOX_CAPACITY];}}
   scene.render(50).unwrap();assert_eq!(scene.game.vars.get("VAR_RESULT"),result);assert!(scene.game.script_run.is_none());
   let gifts:Vec<_>=scene.game.party.iter().chain(scene.game.pc_boxes.iter().flat_map(|b|&b.mons)).filter(|m|m.species=="EEVEE").collect();
   assert_eq!(gifts.len(),usize::from(result!=2));assert_eq!(scene.game.party.len(),if result==0{count+1}else{count});
   assert_eq!(scene.game.dex_caught.iter().any(|s|s=="EEVEE"),result!=2);
   if let Some(mon)=gifts.first() {
    assert!(!mon.is_egg);assert_eq!(mon.level,25);assert_eq!(mon.ot_id,scene.game.trainer_id);assert_eq!(mon.held_item.as_deref(),Some("POTION"));
    assert_eq!(mon.moves.iter().map(|(m,_)|m.as_str()).collect::<Vec<_>>(),vec!["HELPING_HAND","SAND_ATTACK","GROWL","QUICK_ATTACK"]);
   }
  }
 }
 #[test]
 fn authored_gift_capacity_branch_preserves_full_party() {
  let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"draft":{"entry":"Entry","branches":{"Entry":[["delay",["10"]],["getpartysize",[]],["goto_if_eq",["VAR_RESULT","PARTY_SIZE","Full"]],["giveegg",["SPECIES_TOGEPI"]],["goto_if_ne",["VAR_RESULT","0","Full"]],["setflag",["FLAG_STUDIO_EGG_GIVEN"]],["end",[]]],"Full":[["end",[]]]}}});
  for count in [1,5,6] {
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   scene.game.party=vec![firered_data::Mon::new(&scene.game.pokedex,"PIDGEY",5,&["TACKLE"]);count];
   scene.render(50).unwrap();assert_eq!(scene.game.party.len(),if count<6{count+1}else{6});
   assert_eq!(scene.game.has_flag("FLAG_STUDIO_EGG_GIVEN"),count<6);
   assert_eq!(scene.game.party.iter().filter(|m|m.is_egg).count(),usize::from(count<6));
   assert!(scene.game.pc_boxes.iter().all(|b|b.mons.is_empty()));assert!(scene.game.script_run.is_none());
  }
 }
 #[test]
 fn authored_egg_is_given_unhatched_without_dex_registration() {
  let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"draft":{"entry":"Entry","branches":{"Entry":[["giveegg",["SPECIES_TOGEPI"]],["setflag",["FLAG_STUDIO_EGG_GIVEN"]],["end",[]]]}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(10).unwrap();
  let egg=scene.game.party.iter().find(|m|m.species=="TOGEPI").unwrap();
  assert!(egg.is_egg);assert_eq!(egg.ot_id,scene.game.trainer_id);assert!(egg.egg_steps>0);
  assert!(!scene.game.dex_caught.iter().any(|id|id=="TOGEPI"));
  assert_eq!(scene.game.vars.get("VAR_RESULT"),0);assert!(scene.game.has_flag("FLAG_STUDIO_EGG_GIVEN"));
 }
 #[test]
 fn authored_original_trainer_query_distinguishes_eggs_and_full_ot_id() {
  for (egg, foreign, requested, expected) in [
   (false,false,"SPECIES_TOGEPI",1),(false,true,"SPECIES_TOGEPI",0),
   (true,false,"SPECIES_TOGEPI",0),(true,false,"SPECIES_EGG",1),
   (true,true,"SPECIES_EGG",0),(false,false,"SPECIES_TOGETIC",0),
  ] {
   let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"draft":{"entry":"Entry","branches":{"Entry":[["delay",["10"]],["setvar",["VAR_0x8004",requested]],["setvar",["VAR_RESULT","73"]],["specialvar",["VAR_STUDIO_OWNER","PlayerPartyContainsSpeciesWithPlayerID"]],["special",["PlayerPartyContainsSpeciesWithPlayerID"]],["end",[]]]}}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   let mut mon=firered_data::Mon::new(&scene.game.pokedex,"TOGEPI",5,&["GROWL"]);
   mon.is_egg=egg;mon.ot_id=scene.game.trainer_id ^ if foreign { 0x10000 } else { 0 };
   scene.game.party=vec![mon];scene.render(50).unwrap();
   assert_eq!(scene.game.vars.get("VAR_STUDIO_OWNER"),expected,"egg={egg}, foreign={foreign}, requested={requested}");
   assert_eq!(scene.game.vars.get("VAR_RESULT"),73,"plain query discards its return");
   assert!(scene.game.script_run.is_none());
  }
 }
 #[test]
 fn plain_dex_query_preserves_result_and_continues_script() {
  for service in ["HasAllKantoMons","HasAllMons"] {
   let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"draft":{"statements":[["lockall",[]],["setvar",["VAR_RESULT","73"]],["special",[service]],["setflag",["FLAG_STUDIO_QUERY_CONTINUED"]],["releaseall",[]],["end",[]]]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(60).unwrap();
   assert_eq!(scene.game.vars.get("VAR_RESULT"),73, "{service}");
   assert!(scene.game.has_flag("FLAG_STUDIO_QUERY_CONTINUED"),"{service}");
   assert!(!scene.game.script_lock);assert!(scene.game.script_run.is_none());
  }
 }
 #[test]
 fn authored_diploma_checks_dex_and_returns_without_resuming_waitstate() {
  let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":8,"y":8,"inputs":[{"frame":100,"button":"B"},{"frame":500,"button":"A"}],"draft":{"entry":"Entry","branches":{"Entry":[["delay",["10"]],["lockall",[]],["specialvar",["VAR_0x8000","HasAllKantoMons"]],["goto_if_eq",["VAR_0x8000","0","Incomplete"]],["special",["ShowDiploma"]],["waitstate",[]],["setflag",["FLAG_STUDIO_DIPLOMA_DISMISSED"]],["releaseall",[]],["end",[]]],"Incomplete":[["releaseall",[]],["end",[]]]}}});
  let mut incomplete=ScenePreview::new(&value.to_string()).unwrap();incomplete.render(50).unwrap();assert!(incomplete.game.diploma.is_none());assert!(!incomplete.game.script_lock);assert_eq!(incomplete.game.vars.get("VAR_0x8000"),0);
  for national in [false,true] {
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   scene.game.dex_caught=scene.game.pokedex.species_names().into_iter().filter(|name|scene.game.pokedex.national_no(name).is_some_and(|n|n>0&&n<=if national {386}else{150})).collect();
   scene.render(50).unwrap();assert_eq!(scene.game.vars.get("VAR_0x8000"),1);assert_eq!(scene.game.diploma.as_ref().unwrap().national,national);assert!(scene.game.script_lock);assert!(!scene.game.has_flag("FLAG_STUDIO_DIPLOMA_DISMISSED"));
   scene.render(150).unwrap();assert!(scene.game.diploma.is_some(),"B cannot dismiss during the fanfare");
   scene.render(650).unwrap();assert!(scene.game.diploma.is_none());assert!(!scene.game.has_flag("FLAG_STUDIO_DIPLOMA_DISMISSED"),"original warp return never enables the old waitstate");assert!(!scene.game.script_lock);assert!(scene.game.script_run.is_none());
  }
 }
 #[test]
 fn authored_sign_overrides_native_sign_script() {
  let value=serde_json::json!({"map":"PalletTown","script":"Entry","x":4,"y":8,"inputs":[{"frame":10,"button":"Up"},{"frame":20,"button":"A"}],"draft":{"entry":"Entry","branches":{"Entry":[["end",[]]],"PalletTown_EventScript_PlayersHouseSign":[["setflag",["FLAG_STUDIO_SIGN_OVERRIDE"]],["giveitem",["ITEM_POTION","2"]],["end",[]]]}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let potions=scene.game.bag.count("POTION");
  scene.render(100).unwrap();
  assert!(scene.game.has_flag("FLAG_STUDIO_SIGN_OVERRIDE"));
  assert_eq!(scene.game.bag.count("POTION"),potions+2);
 }
 #[test]
 fn authored_service_npcs_use_current_script_instead_of_builtin_service() {
  for (map,gfx,x,y) in [("PewterCity_Mart","OBJ_EVENT_GFX_CLERK",2,5),("ViridianCity_PokemonCenter_1F","OBJ_EVENT_GFX_NURSE",7,4)] {
   let mut events:serde_json::Value=serde_json::from_str(if map=="PewterCity_Mart" {include_str!("../../../../assets/maps/PewterCity_Mart/events.json")} else {include_str!("../../../../assets/maps/ViridianCity_PokemonCenter_1F/events.json")}).unwrap();
   events["objects"].as_array_mut().unwrap().iter_mut().find(|n|n["graphics_id"]==gfx).unwrap()["script"]=serde_json::json!("Studio_ServiceOverride");
   let value=serde_json::json!({"map":map,"script":"Entry","x":x,"y":y,"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER"]}],"inputs":[{"frame":10,"button":"Up"},{"frame":20,"button":"A"}],"draft":{"events":{map:events},"entry":"Entry","branches":{"Entry":[["end",[]]],"Studio_ServiceOverride":[["setflag",["FLAG_STUDIO_SERVICE_OVERRIDE"]],["end",[]]]}}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.party[0].hp=1;
   scene.render(100).unwrap();assert!(scene.game.has_flag("FLAG_STUDIO_SERVICE_OVERRIDE"),"{map}");
   assert!(scene.game.shop.is_none());assert!(scene.game.poke_heal.is_none());assert_eq!(scene.game.party[0].hp,1);
  }
 }
 #[test]
 fn authored_sight_script_runs_once_until_contact_is_broken() {
  let mut events:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/maps/Route3/events.json")).unwrap();
  let npc=events["objects"].as_array_mut().unwrap().iter_mut().find(|n|n["trainer_id"]=="YOUNGSTER_BEN").unwrap();
  npc["script"]=serde_json::json!("Studio_SightPeace");
  let value=serde_json::json!({"map":"Route3","script":"Entry","x":17,"y":5,"inputs":[{"frame":1300,"button":"Left"},{"frame":1310,"button":"Left"},{"frame":1600,"button":"Right"},{"frame":1610,"button":"Right"}],"party":[{"species":"CHARIZARD","level":80,"moves":["FLAMETHROWER"]}],"draft":{"events":{"Route3":events},"entry":"Entry","branches":{"Entry":[["end",[]]],"Studio_SightPeace":[["addvar",["VAR_0x8000","1"]],["end",[]]]}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(600).unwrap();
  assert_eq!(scene.game.vars.get("VAR_0x8000"),1);
  assert!(scene.game.battle.is_none());assert!(scene.game.sight_anim.is_none());assert!(scene.game.script_run.is_none());
  scene.render(1200).unwrap();assert_eq!(scene.game.vars.get("VAR_0x8000"),1);
  // Normal movement remains available and rearms only after leaving the ray.
  scene.render(1500).unwrap();assert_eq!(scene.game.actor.tile(),(16,5));
  assert_eq!(scene.game.vars.get("VAR_0x8000"),1);
  scene.render(1900).unwrap();assert_eq!(scene.game.actor.tile(),(17,5));
  assert_eq!(scene.game.vars.get("VAR_0x8000"),2);assert!(scene.game.battle.is_none());
  let mut fighting=value.clone();
  fighting["inputs"]=serde_json::json!((40..1200).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  fighting["draft"]["texts"]=serde_json::json!({"Intro":"SIGHT SCRIPT!$","Lost":"AUTHORED SIGHT DEFEAT!$"});
  fighting["draft"]["branches"]["Studio_SightPeace"]=serde_json::json!([["trainerbattle_single",["TRAINER_YOUNGSTER_BEN","Intro","Lost"]],["end",[]]]);
  let mut battle=ScenePreview::new(&fighting.to_string()).unwrap();
  advance_until(&mut battle,1200,|g|g.battle.is_some());
  let battle=battle.game.battle.as_ref().expect("authored sight starts requested battle");
  assert_eq!(battle.trainer_id.as_deref(),Some("YOUNGSTER_BEN"));
  assert!(battle.trainer_defeat_text.as_deref().unwrap_or("").contains("AUTHORED SIGHT DEFEAT"));
 }
 #[test]
 fn npc_interaction_obeys_unsaved_rematch_script_and_replacement() {
  let mut events:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/maps/Route3/events.json")).unwrap();
  let npc=events["objects"].as_array_mut().unwrap().iter_mut().find(|n|n["trainer_id"]=="YOUNGSTER_CALVIN").unwrap();
  npc["script"]=serde_json::json!("Studio_DraftNpcRematch");
  let mut inputs:Vec<_>=(10..30).map(|frame|serde_json::json!({"frame":frame,"button":"Up"})).collect();
  inputs.extend((40..5000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})));
  let mut value=serde_json::json!({"map":"Route3","script":"Entry","x":29,"y":11,"party":[{"species":"CHARIZARD","level":80,"moves":["FLAMETHROWER"]}],"trainer_progress":{"YOUNGSTER_CALVIN":0},"rematch_ready":["YOUNGSTER_CALVIN"],"inputs":inputs,"draft":{"events":{"Route3":events},"entry":"Entry","branches":{"Entry":[["end",[]]],"Studio_DraftNpcRematch":[["trainerbattle_rematch",["TRAINER_YOUNGSTER_CALVIN","Intro","Lost"]],["setflag",["FLAG_STUDIO_NPC_REMATCH"]],["end",[]]]},"texts":{"Intro":"UNSAVED NPC!$","Lost":"UNSAVED DEFEAT!$"}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(50).unwrap();
  advance_until(&mut scene,5000,|g|g.battle.is_some());
  let battle=scene.game.battle.as_ref().expect("NPC talk starts draft battle");
  assert!(battle.trainer_defeat_text.as_deref().unwrap_or("").contains("UNSAVED DEFEAT"));
  advance_until(&mut scene,5000,|g|g.battle_outcome==1&&g.battle.is_none()&&g.script_run.is_none()&&!g.script_lock);
  assert!(!scene.game.has_flag("FLAG_STUDIO_NPC_REMATCH"),"successful original rematch releases and ends");assert!(scene.game.battle.is_none());assert!(scene.game.rematch_ready.is_empty());
  assert_eq!(scene.game.rematch_wins,vec![("YOUNGSTER_CALVIN".into(),1)]);
  // Removing combat from the unsaved script must not fall through to the
  // old ready-trainer shortcut and silently start a battle anyway.
  value["draft"]["branches"]["Studio_DraftNpcRematch"]=serde_json::json!([["setflag",["FLAG_STUDIO_NPC_PEACE"]],["end",[]]]);
  let mut peaceful=ScenePreview::new(&value.to_string()).unwrap();peaceful.render(50).unwrap();
  assert!(peaceful.game.has_flag("FLAG_STUDIO_NPC_PEACE"));assert!(peaceful.game.battle.is_none());
  assert_eq!(peaceful.game.rematch_ready,vec!["YOUNGSTER_CALVIN"]);
 }
 #[test]
 fn rematch_draft_overrides_and_deletions_are_instance_local() {
  let mut row=serde_json::from_str::<Vec<serde_json::Value>>(include_str!("../../../../assets/trainers.json")).unwrap().into_iter().find(|r|r["id"]=="YOUNGSTER_BEN").unwrap();
  row["id"]=serde_json::json!("STUDIO_DRAFT_REMATCH");row["party"]=serde_json::json!([{"species":"PIDGEY","level":7,"iv":0,"moves":["TACKLE"]}]);
  let mut inputs:Vec<_>=(420..440).map(|frame|serde_json::json!({"frame":frame,"button":"Up"})).collect();
  inputs.push(serde_json::json!({"frame":450,"button":"A"}));
  // The original trainer script turns, prints its introduction and waits for A.
  inputs.push(serde_json::json!({"frame":900,"button":"A"}));
  let mut value=serde_json::json!({"map":"Route3","script":"Entry","x":29,"y":11,"party":[{"species":"CHARMANDER","level":30,"moves":["EMBER"]}],"bag":{"VS_SEEKER":1},"inputs":inputs,"draft":{"statements":[["end",[]]],"trainers":[row],"rematches":{"YOUNGSTER_CALVIN":{"map":"ROUTE3","stages":["YOUNGSTER_CALVIN","STUDIO_DRAFT_REMATCH"]}}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(1).unwrap();
  scene.game.defeated_trainers.push("YOUNGSTER_CALVIN".into());scene.game.vs_seeker_steps=100;
  let index=scene.game.bag.slots.iter().position(|(n,_)|n=="VS_SEEKER").unwrap();
  scene.game.rng=EncounterRng::new(0);
  assert!(scene.game.use_bag_item_on(index,0).is_empty());
  for _ in 0..400 {
   let Some(task)=scene.game.vs_seeker_task.as_ref() else{break;};
   if task.phase==3{scene.config.inputs.push(Press{frame:scene.frame,button:"A".into()});}
   scene.render(scene.frame+1).unwrap();
  }
  assert!(scene.game.vs_seeker_task.is_none());assert!(scene.game.rematch_ready.iter().any(|id|id=="YOUNGSTER_CALVIN"));
  scene.render(1300).unwrap();
  let battle=scene.game.battle.as_ref().expect("draft rematch battle");assert_eq!(battle.trainer_id.as_deref(),Some("STUDIO_DRAFT_REMATCH"));assert_eq!(battle.enemy.species,"PIDGEY");assert_eq!(battle.enemy.level,7);
  assert_eq!(firered_data::rematches::RematchTable::load().next_stage("YOUNGSTER_CALVIN",0).as_deref(),Some("YOUNGSTER_CALVIN"));
  let mut seeded=value.clone();seeded["trainer_progress"]=serde_json::json!({"YOUNGSTER_CALVIN":0});seeded["rematch_ready"]=serde_json::json!(["YOUNGSTER_CALVIN"]);
  let mut replay=ScenePreview::new(&seeded.to_string()).unwrap();let first=replay.render(1300).unwrap();assert_eq!(replay.game.battle.as_ref().unwrap().trainer_id.as_deref(),Some("STUDIO_DRAFT_REMATCH"));let mut rebuilt=ScenePreview::new(&seeded.to_string()).unwrap();assert_eq!(rebuilt.render(1300).unwrap(),first);
  seeded["trainer_progress"]=serde_json::json!({"MISSING":0});assert!(ScenePreview::new(&seeded.to_string()).is_err());
  value["draft"]["rematches"]["YOUNGSTER_CALVIN"]=serde_json::Value::Null;
  let mut removed=ScenePreview::new(&value.to_string()).unwrap();removed.render(1).unwrap();removed.game.defeated_trainers.push("YOUNGSTER_CALVIN".into());removed.game.vs_seeker_steps=100;
  let index=removed.game.bag.slots.iter().position(|(n,_)|n=="VS_SEEKER").unwrap();removed.game.use_bag_item_on(index,0);assert!(removed.game.rematch_ready.is_empty());removed.render(1300).unwrap();assert!(removed.game.battle.is_none());
  value["draft"]["rematches"]["YOUNGSTER_CALVIN"]=serde_json::json!({"map":"ROUTE3","stages":["YOUNGSTER_CALVIN","MISSING"]});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn custom_interface_conditions_use_script_state_on_each_open(){
  let ui=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[]},"buttons":[
   {"id":"FLAG","label":"FLAG","x":10,"y":20,"width":80,"height":24,"result":42,"condition":{"kind":"flag","id":"FLAG_INTERFACE_UNLOCK","value":true}},
   {"id":"VAR","label":"VAR","x":110,"y":20,"width":80,"height":24,"result":9,"condition":{"kind":"var","id":"VAR_INTERFACE_PROGRESS","op":"ge","value":3}},
   {"id":"CLOSE","label":"CLOSE","x":10,"y":80,"width":80,"height":24,"result":0}],"initial":0,"navigation":"spatial","cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"interfaces":{"STUDIO_UI_LOCK":ui},"statements":[["showinterface",["STUDIO_UI_LOCK"]],["delay",["20"]],["setflag",["FLAG_INTERFACE_UNLOCK"]],["setvar",["VAR_INTERFACE_PROGRESS","3"]],["showinterface",["STUDIO_UI_LOCK"]],["end",[]]]});
  value["inputs"]=serde_json::json!([{"frame":5,"button":"Up"},{"frame":10,"button":"A"},{"frame":50,"button":"Right"},{"frame":60,"button":"A"}]);
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(8).unwrap();let tile=scene.game.actor.tile();
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);scene.game.draw(&mut fb);
  assert_eq!(fb.get_pixel(80,100),Some(Rgba::rgb(88,120,104)),"initial focus skips locked buttons");fb.save_png(&crate::regression_scratch_dir().join("studio-interface-conditions.png")).unwrap();
  scene.render(15).unwrap();assert_eq!(scene.game.vars.get("VAR_RESULT"),0);assert!(!scene.game.has_flag("FLAG_INTERFACE_UNLOCK"));scene.render(40).unwrap();assert!(scene.game.has_flag("FLAG_INTERFACE_UNLOCK"));assert!(scene.game.studio.interface.is_some());
  scene.render(65).unwrap();assert_eq!(scene.game.vars.get("VAR_RESULT"),9);assert!(scene.game.studio.interface.is_none());assert_eq!(scene.game.actor.tile(),tile);
  // All locked remains cancellable, and A cannot return a locked result.
  value["draft"]["interfaces"]["STUDIO_UI_LOCK"]["buttons"].as_array_mut().unwrap().pop();
  value["draft"]["statements"]=serde_json::json!([["showinterface",["STUDIO_UI_LOCK"]],["end",[]]]);
  value["inputs"]=serde_json::json!([{"frame":5,"button":"A"},{"frame":10,"button":"Right"},{"frame":20,"button":"B"}]);
  let mut locked=ScenePreview::new(&value.to_string()).unwrap();let rendered=locked.render(15).unwrap();let status:serde_json::Value=serde_json::from_slice(&rendered[240*160*4..]).unwrap();assert_eq!(status["watch"]["FLAG_INTERFACE_UNLOCK"],false);assert_eq!(status["watch"]["VAR_INTERFACE_PROGRESS"],0);assert_eq!(status["interface"]["buttons"][0]["enabled"],false);assert_eq!(status["interface"]["buttons"][1]["selected"],false);assert!(locked.game.studio.interface.is_some());assert_eq!(locked.game.vars.get("VAR_RESULT"),65535);locked.render(25).unwrap();assert_eq!(locked.game.vars.get("VAR_RESULT"),127);
  value["draft"]["interfaces"]["STUDIO_UI_LOCK"]["cancel_result"]=serde_json::Value::Null;assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn custom_interface_pauses_script_consumes_input_and_returns_choice(){
  let ui=serde_json::json!({"kind":"interface","layout":{"enabled":true,"background":"#183040","layers":[]},"buttons":[{"id":"YES","label":"YES","x":10,"y":40,"width":80,"height":24,"result":42},{"id":"NO","label":"NO","x":110,"y":40,"width":80,"height":24,"result":9}],"initial":0,"cancel_result":127,"colors":{"button":"#304858","selected":"#587868","text":"#FFFFFF","border":"#A0B8C0"}});
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"interfaces":{"STUDIO_UI_TEST":ui},"statements":[["waitbuttonpress",[]],["showinterface",["STUDIO_UI_TEST"]],["setflag",["FLAG_STUDIO_INTERFACE_DONE"]],["end",[]]]});
  let mut first=vec![1u8;64];first[0]=0;let mut second=vec![2u8;64];second[0]=0;
  let mut palette=vec!["#FFFFFF";16];palette[0]="#000000";palette[1]="#FF8800";palette[2]="#00FF00";
  value["draft"]["interface_assets"]=serde_json::json!({"tilesets":[{"version":1,"id":"draft-ui-art","name":"UI","palette":palette,"tiles":[],"metatiles":[],"prefabs":[],"sprites":[{"id":"logo","name":"Logo","width":8,"height":8,"fps":6,"frames":[first,second]}]}]});
  value["draft"]["interfaces"]["STUDIO_UI_TEST"]["layout"]["layers"]=serde_json::json!([{"kind":"image","x":4,"y":4,"asset":"draft-ui-art","sprite":"logo","frame":0,"scale":2,"animation":{"frames":[0,1],"ticks":2,"delay":0,"mode":"loop"}}]);
  value["inputs"]=serde_json::json!([{"frame":0,"button":"A"},{"frame":10,"button":"Down"},{"frame":20,"button":"A"},{"frame":40,"button":"Start"}]);
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let tile=scene.game.actor.tile();
  advance_until(&mut scene,15,|g|g.studio.interface.is_some());
  let born=scene.frame;
  assert_eq!(born,2,"waitbuttonpress success yields before the next callback creates the interface");
  let mut animation_fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
  scene.game.draw(&mut animation_fb);assert_eq!(animation_fb.get_pixel(8,8),Some(Rgba::rgb(255,136,0)),"owned initial image at creation");
  scene.render(born+2).unwrap();scene.game.draw(&mut animation_fb);assert_eq!(animation_fb.get_pixel(8,8),Some(Rgba::rgb(0,255,0)),"second image after two real callbacks");
  scene.render(born+4).unwrap();scene.game.draw(&mut animation_fb);assert_eq!(animation_fb.get_pixel(8,8),Some(Rgba::rgb(255,136,0)),"original image after one complete loop");
  scene.render(15).unwrap();assert!(scene.game.studio.interface.is_some());assert!(!scene.game.has_flag("FLAG_STUDIO_INTERFACE_DONE"));assert_eq!(scene.game.actor.tile(),tile);
  assert_eq!(scene.game.vars.get("VAR_RESULT"),u16::MAX);
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);scene.game.draw(&mut fb);assert_eq!(fb.get_pixel(4,4),Some(Rgba::rgb(24,48,64)));assert!(firered_data::studio_graphics::sprite_frame("draft-ui-art","logo",0).is_none());assert_eq!(fb.get_pixel(180,60),Some(Rgba::rgb(88,120,104)));fb.save_png(&crate::regression_scratch_dir().join("studio-interface-game.png")).unwrap();
  scene.render(25).unwrap();assert!(scene.game.studio.interface.is_none());assert!(scene.game.has_flag("FLAG_STUDIO_INTERFACE_DONE"));assert_eq!(scene.game.vars.get("VAR_RESULT"),9);
  scene.render(45).unwrap();assert!(scene.game.menu.is_some(),"normal Start menu works after returning");
  value["inputs"]=serde_json::json!([{"frame":0,"button":"B"},{"frame":10,"button":"B"}]);let mut cancelled=ScenePreview::new(&value.to_string()).unwrap();cancelled.render(15).unwrap();assert_eq!(cancelled.game.vars.get("VAR_RESULT"),127);assert!(cancelled.game.has_flag("FLAG_STUDIO_INTERFACE_DONE"));
  value["draft"]["interfaces"]["STUDIO_UI_TEST"]["cancel_result"]=serde_json::Value::Null;let mut locked=ScenePreview::new(&value.to_string()).unwrap();locked.render(15).unwrap();assert!(locked.game.studio.interface.is_some());assert!(!locked.game.has_flag("FLAG_STUDIO_INTERFACE_DONE"));
  let mut missing=value.clone();missing["draft"]["interface_assets"]=serde_json::json!({"tilesets":[]});assert!(ScenePreview::new(&missing.to_string()).is_err());
  let mut bad=value.clone();bad["draft"]["interfaces"]["STUDIO_UI_TEST"]["layout"]["layers"][0]["frame"]=serde_json::json!(2);assert!(ScenePreview::new(&bad.to_string()).is_err());
  value["draft"]["interfaces"]=serde_json::json!({});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_callbacks_are_available_before_initial_map_entry(){
  let map=GameMap::load("PalletTown").unwrap();let w=map.map_width();let h=map.map_height();
  let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
  let value=serde_json::json!({"map":"PalletTown","script":"Studio_Entry","x":8,"y":8,"draft":{
   "entry":"Studio_Entry","branches":{
    "Studio_Entry":[["end",[]]],
    "Studio_Transition":[["addvar",["VAR_STUDIO_CB_ENTER","1"]],["end",[]]],
    "Studio_Load":[["addvar",["VAR_STUDIO_CB_LOAD","1"]],["end",[]]],
    "Studio_Resume":[["addvar",["VAR_STUDIO_CB_RESUME","1"]],["end",[]]]
   },"layouts":{"PalletTown":{"width":w,"height":h,"blocks":blocks,"settings":{
    "callbacks":{"on_transition":"Studio_Transition","on_load":"Studio_Load","on_resume":"Studio_Resume"},
    "map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE",
    "allow_running":true,"allow_cycling":true,"weather":0,"battle_weather":"none"
   }}}
  }});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_ENTER"),1,"initial transition must see draft scripts");
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_LOAD"),1);
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_RESUME"),1);
  scene.game.enter_review_map("PalletTown",8,8,Direction::Down);
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_ENTER"),2);
 }
 #[test]fn conditional_arrival_callback_preserves_dialogue_and_first_variable_match(){
  let map=GameMap::load("PalletTown").unwrap();let w=map.map_width();let h=map.map_height();
  let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
  let value=serde_json::json!({"map":"PalletTown","script":"Studio_Entry","x":8,"y":8,"variables":{"VAR_STUDIO_CB_RIGHT":2},"draft":{
   "entry":"Studio_Entry","texts":{"Studio_Arrival_Text":"ARRIVAL CALLBACK$"},"branches":{
    "Studio_Entry":[["end",[]]],
    "Studio_First":[["lockall",[]],["setvar",["VAR_STUDIO_CB_SELECTED","11"]],["setvar",["VAR_STUDIO_CB_LEFT","3"]],["msgbox",["Studio_Arrival_Text"]],["delay",["20"]],["setflag",["FLAG_STUDIO_ARRIVAL_DONE"]],["releaseall",[]],["end",[]]],
    "Studio_Second":[["setvar",["VAR_STUDIO_CB_SELECTED","22"]],["end",[]]]
   },"layouts":{"PalletTown":{"width":w,"height":h,"blocks":blocks,"settings":{
    "callbacks":{"on_warp_into_map":[{"var":"VAR_STUDIO_CB_LEFT","value":"VAR_STUDIO_CB_RIGHT","script":"Studio_First"},{"var":"VAR_STUDIO_CB_LEFT","value":2,"script":"Studio_Second"}]},
    "map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE",
    "allow_running":true,"allow_cycling":true,"weather":0,"battle_weather":"none"
   }}}
  }});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_SELECTED"),0,"no matching arrival condition");
  scene.game.set_var("VAR_STUDIO_CB_LEFT",2);
  scene.game.enter_review_map("PalletTown",8,8,Direction::Down);
  advance_until(&mut scene,120,|game|game.var_value("VAR_STUDIO_CB_SELECTED")==11);
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_SELECTED"),11,"first matching variable comparison wins");
  advance_until(&mut scene,120,|g|published_text(g).is_some());
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_SELECTED"),11);
  assert!(scene.game.debug_dialogue_open(),"map load retains the actual arrival callback's field message");
  assert!(!scene.game.has_flag("FLAG_STUDIO_ARRIVAL_DONE"));
  for frame in (scene.frame+30..scene.frame+900).step_by(30){scene.config.inputs.push(Press{frame,button:"A".into()});}
  scene.render(900).unwrap();
  assert!(scene.game.has_flag("FLAG_STUDIO_ARRIVAL_DONE"));assert!(!scene.game.script_lock);
  assert_eq!(scene.game.var_value("VAR_STUDIO_CB_SELECTED"),11);
  scene.game.enter_review_map("PalletTown",8,8,Direction::Down);
  assert!(!scene.game.debug_dialogue_open(),"changed condition prevents reentry field message");
  let mut initial=value.clone();initial["variables"]["VAR_STUDIO_CB_RIGHT"]=serde_json::json!(0);
  initial["draft"]["branches"]["Studio_Entry"]=serde_json::json!([["setflag",["FLAG_STUDIO_PREVIEW_ENTRY"]],["end",[]]]);
  let mut waiting=ScenePreview::new(&initial.to_string()).unwrap();
  advance_until(&mut waiting,120,|game|published_text(game).is_some());
  assert!(waiting.game.debug_dialogue_open());
  assert!(!waiting.game.has_flag("FLAG_STUDIO_PREVIEW_ENTRY"),"explicit preview entry waits for arrival dialogue");
  for frame in (30..900).step_by(30){waiting.config.inputs.push(Press{frame,button:"A".into()});}
  waiting.render(900).unwrap();
  assert!(waiting.game.has_flag("FLAG_STUDIO_ARRIVAL_DONE"));
  assert!(waiting.game.has_flag("FLAG_STUDIO_PREVIEW_ENTRY"));
  assert!(!waiting.game.script_lock);
 }
 #[test]fn delayed_map_callbacks_run_in_phase_order_before_preview_entry(){
  let map=GameMap::load("PalletTown").unwrap();let w=map.map_width();let h=map.map_height();
  let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
  let mut value=serde_json::json!({"map":"PalletTown","script":"Studio_Entry","x":8,"y":8,"draft":{
   "entry":"Studio_Entry","branches":{
    "Studio_Entry":[["copyvar",["VAR_STUDIO_ENTRY_SAW","VAR_STUDIO_PHASE"]],["end",[]]],
    "Studio_Battle_Continuation":[["delay",["1000"]],["copyvar",["VAR_STUDIO_BATTLE_SAW","VAR_STUDIO_PHASE"]],["releaseall",[]],["end",[]]],
    "Studio_Return":[["delay",["10"]],["setvar",["VAR_STUDIO_PHASE","5"]],["end",[]]],
    "Studio_Transition":[["delay",["10"]],["setobjectxyperm",["LOCALID_PALLET_SIGN_LADY","9","8"]],["setvar",["VAR_STUDIO_PHASE","1"]],["end",[]]],
    "Studio_Load":[["copyvar",["VAR_STUDIO_LOAD_SAW","VAR_STUDIO_PHASE"]],["delay",["10"]],["setvar",["VAR_STUDIO_PHASE","2"]],["end",[]]],
    "Studio_Resume":[["copyvar",["VAR_STUDIO_RESUME_SAW","VAR_STUDIO_PHASE"]],["delay",["10"]],["setvar",["VAR_STUDIO_PHASE","3"]],["end",[]]],
    "Studio_Arrival":[["delay",["10"]],["setvar",["VAR_STUDIO_PHASE","4"]],["end",[]]]
   },"layouts":{"PalletTown":{"width":w,"height":h,"blocks":blocks,"settings":{
    "callbacks":{"on_transition":"Studio_Transition","on_load":"Studio_Load","on_resume":"Studio_Resume","on_return_to_field":"Studio_Return","on_warp_into_map":[{"var":"VAR_STUDIO_PHASE","value":3,"script":"Studio_Arrival"}]},
    "map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE",
    "allow_running":true,"allow_cycling":true,"weather":0,"battle_weather":"none"
   }}}
  }});
  let mut events:serde_json::Value=serde_json::from_str(map.events_json()).unwrap();
  for object in events["objects"].as_array_mut().unwrap(){if object["local_id"]=="LOCALID_PALLET_SIGN_LADY"{object["movement_type"]=serde_json::json!("MOVEMENT_TYPE_FACE_DOWN");}}
  value["draft"]["events"]=serde_json::json!({"PalletTown":events});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  assert_eq!(scene.game.var_value("VAR_STUDIO_PHASE"),0);
  scene.render(240).unwrap();
  assert_eq!(scene.game.npcs.iter().find(|n|n.local_id.as_deref()==Some("LOCALID_PALLET_SIGN_LADY")).unwrap().tile(),(9,8),"spawn must read transition writes made after a delay");
  assert_eq!(scene.game.var_value("VAR_STUDIO_LOAD_SAW"),1);
  assert_eq!(scene.game.var_value("VAR_STUDIO_RESUME_SAW"),2);
  assert_eq!(scene.game.var_value("VAR_STUDIO_ENTRY_SAW"),4,"entry must follow the matching arrival callback");
  assert!(scene.game.script_run.is_none());
  assert!(scene.game.pending_map_callbacks.is_empty());assert!(!scene.game.map_callback_active);
  // Model the exact executor continuation held while a battle owns the screen.
  scene.game.script_lock=true;
  assert!(scene.game.start_script("Studio_Battle_Continuation",None));
  let run=scene.game.script_run.as_mut().unwrap();run.delay=0;run.wait=ScriptWait::Battle(String::new());
  assert!(scene.game.run_map_script_now("PalletTown","on_resume"));
  assert!(scene.game.run_map_script_now("PalletTown","on_return_to_field"));
  assert!(scene.game.field_callback_continuation.is_some());
  scene.render(360).unwrap();
  assert_eq!(scene.game.var_value("VAR_STUDIO_BATTLE_SAW"),5,"both field callbacks precede the saved battle continuation");
  assert!(scene.game.field_callback_continuation.is_none());assert!(!scene.game.script_lock);
  // Entering a different map drops queued stages from this map.
  scene.game.enter_review_map("PalletTown",8,8,Direction::Down);
  assert!(!scene.game.pending_map_callbacks.is_empty());
  scene.game.enter_review_map("ViridianCity",8,8,Direction::Down);
  assert!(scene.game.pending_map_callbacks.is_empty());
 }
 #[test]fn callback_warp_waits_for_destination_initialization_then_resumes(){
  fn layout(name:&str,callbacks:serde_json::Value)->serde_json::Value{
   let map=GameMap::load(name).unwrap();let w=map.map_width();let h=map.map_height();
   let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
   serde_json::json!({"width":w,"height":h,"blocks":blocks,"settings":{"callbacks":callbacks,"map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE","allow_running":true,"allow_cycling":false,"weather":0,"battle_weather":"none"}})
  }
  for command in ["warp","warpsilent"]{for immediate in [false,true]{
   let mut value=serde_json::json!({"map":"PalletTown","script":"Studio_Entry","x":8,"y":8,"draft":{
    "entry":"Studio_Entry","branches":{
     "Studio_Entry":[["setflag",["FLAG_STUDIO_ENTRY_DONE"]],["end",[]]],
     "Studio_Depart":[["delay",["5"]],[command,["MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE","4","7"]],["copyvar",["VAR_STUDIO_ORIGIN_SAW","VAR_STUDIO_DEST_PHASE"]],["setflag",["FLAG_STUDIO_ORIGIN_RESUMED"]],["end",[]]],
     "Studio_Old_Load":[["setflag",["FLAG_STUDIO_OLD_LOAD"]],["end",[]]],
     "Studio_Dest_Transition":[["delay",["5"]],["setvar",["VAR_STUDIO_DEST_PHASE","1"]],["end",[]]],
     "Studio_Dest_Load":[["delay",["5"]],["setvar",["VAR_STUDIO_DEST_PHASE","2"]],["end",[]]]
    },"layouts":{
     "PalletTown":layout("PalletTown",serde_json::json!({"on_transition":"Studio_Depart","on_load":"Studio_Old_Load"})),
     "LavenderTown_VolunteerPokemonHouse":layout("LavenderTown_VolunteerPokemonHouse",serde_json::json!({"on_transition":"Studio_Dest_Transition","on_load":"Studio_Dest_Load"}))
    }
   }});
   if immediate{value["draft"]["branches"]["Studio_Depart"].as_array_mut().unwrap().remove(0);}
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(240).unwrap();
   assert_eq!(scene.game.map.name(),"LavenderTown_VolunteerPokemonHouse");
   assert_eq!(scene.game.actor.tile(),(4,7));
   assert_eq!(scene.game.var_value("VAR_STUDIO_ORIGIN_SAW"),2,"warp continuation must wait for destination phases");
   assert!(scene.game.has_flag("FLAG_STUDIO_ORIGIN_RESUMED"));assert!(scene.game.has_flag("FLAG_STUDIO_ENTRY_DONE"));
   assert!(!scene.game.has_flag("FLAG_STUDIO_OLD_LOAD"));assert!(scene.game.exploration_menu_available());
   let mut load_warp=value.clone();load_warp["draft"]["layouts"]["PalletTown"]["settings"]["callbacks"]=serde_json::json!({"on_transition":null,"on_load":"Studio_Depart","on_resume":"Studio_Old_Load"});
   let mut load_scene=ScenePreview::new(&load_warp.to_string()).unwrap();load_scene.render(240).unwrap();
   assert_eq!(load_scene.game.var_value("VAR_STUDIO_ORIGIN_SAW"),2);
   assert!(!load_scene.game.has_flag("FLAG_STUDIO_OLD_LOAD"),"on-load warp cancels the source resume stage too");
   let mut owned=value.clone();owned["owner"]=serde_json::json!("LOCALID_PALLET_SIGN_LADY");
   let owner_error=match ScenePreview::new(&owned.to_string()) {Err(e)=>e,Ok(mut scene)=>scene.render(240).unwrap_err()};
   assert!(owner_error.contains("原地图的演出 NPC 上下文已失效"));
   // A destination callback can itself redirect; resume innermost first.
   let mut nested=value.clone();
   nested["draft"]["branches"]["Studio_Dest_Transition"]=serde_json::json!([["delay",["5"]],[command,["MAP_PALLET_TOWN_PLAYERS_HOUSE_1F","4","6"]],["copyvar",["VAR_STUDIO_MIDDLE_SAW","VAR_STUDIO_DEST_PHASE"]],["end",[]]]);
   nested["draft"]["branches"]["Studio_Third_Load"]=serde_json::json!([["delay",["5"]],["setvar",["VAR_STUDIO_DEST_PHASE","7"]],["end",[]]]);
   nested["draft"]["layouts"]["PalletTown_PlayersHouse_1F"]=layout("PalletTown_PlayersHouse_1F",serde_json::json!({"on_transition":null,"on_load":"Studio_Third_Load","on_resume":null}));
   let mut scene=ScenePreview::new(&nested.to_string()).unwrap();scene.render(240).unwrap();
   assert_eq!(scene.game.map.name(),"PalletTown_PlayersHouse_1F");assert_eq!(scene.game.actor.tile(),(4,6));
   assert_eq!(scene.game.var_value("VAR_STUDIO_MIDDLE_SAW"),7);
   assert_eq!(scene.game.var_value("VAR_STUDIO_ORIGIN_SAW"),7);
   assert!(scene.game.has_flag("FLAG_STUDIO_ENTRY_DONE"));
   assert!(scene.game.map_warp_continuations.is_empty());assert!(scene.game.exploration_menu_available());

  }}
 }
 #[test]fn ghost_service_draft_starts_with_scope_state_and_rejects_missing_enemy(){
  for scope in [false,true]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["party"]=serde_json::json!([{"species":"SNORLAX","level":50,"moves":["TACKLE"]}]);
   value["bag"]=if scope{serde_json::json!({"SILPH_SCOPE":1})}else{serde_json::json!({})};
   value["draft"]=serde_json::json!({"entry":"Entry","branches":{"Entry":[["setwildbattle",["SPECIES_MAROWAK","30"]],["special",["StartMarowakBattle"]],["copyvar",["VAR_STUDIO_GHOST_RESULT","VAR_RESULT"]],["end",[]]]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   for _ in 0..600 {if scene.game.battle.is_some(){break;}scene.render(scene.frame+1).unwrap();}
   let battle=scene.game.battle.as_mut().expect("draft starts battle and suspends script");
   assert!(battle.marowak_event && battle.ghost_battle);assert_eq!(battle.ghost_concealed,!scope);
   battle.outcome=Some(crate::battle::BattleOutcome::Ran);
   for _ in 0..600 {if scene.game.battle.is_none() && scene.game.script_run.is_none(){break;}scene.render(scene.frame+1).unwrap();}
   assert_eq!(scene.game.var_value("VAR_STUDIO_GHOST_RESULT"),1);
   assert!(scene.game.script_run.is_none());
   value["draft"]["branches"]["Entry"].as_array_mut().unwrap().remove(0);
   let error=match ScenePreview::new(&value.to_string()){Err(e)=>e,Ok(mut s)=>s.render(180).unwrap_err()};
   assert!(error.contains("setwildbattle"));
  }
 }
 #[test]fn safari_capacity_and_entry_specials_use_current_boxes_without_double_charge(){
  for full in [false,true]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["draft"]=serde_json::json!({"entry":"Entry","branches":{
    "Entry":[["delay",["1"]],["specialvar",["VAR_STUDIO_PC_ROOM","IsThereRoomInAnyBoxForMorePokemon"]],["goto_if_eq",["VAR_STUDIO_PC_ROOM","0","Done"]],["removemoney",["500"]],["special",["EnterSafariMode"]],["end",[]]],
    "Done":[["end",[]]]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   let mon=Mon::new(&scene.game.pokedex,"PIDGEY",5,&["TACKLE"]);
   for b in &mut scene.game.pc_boxes{b.mons=vec![mon.clone();firered_data::save::PC_BOX_CAPACITY];}
   if !full{scene.game.pc_boxes.last_mut().unwrap().mons.pop();}
   scene.game.money=1000;scene.game.bag.add("SAFARI_BALL",9);scene.render(30).unwrap();
   assert_eq!(scene.game.var_value("VAR_STUDIO_PC_ROOM"),u16::from(!full));
   assert_eq!(scene.game.money,if full{1000}else{500});assert_eq!(scene.game.safari_active,!full);
   if !full{
    assert_eq!(scene.game.safari_steps,600);assert_eq!(scene.game.bag.count("SAFARI_BALL"),30);
    assert!(scene.game.try_enter_safari());assert_eq!(scene.game.money,500,"warp after script payment must not charge again");
    scene.game.exit_safari();assert!(!scene.game.safari_active);assert_eq!(scene.game.bag.count("SAFARI_BALL"),0);
   }
  }
 }
 #[test]fn native_safari_entry_draft_checks_pc_capacity_and_charges_once(){
  const ENTRY:&str="FuchsiaCity_SafariZone_Entrance_EventScript_EntryTriggerMid";
  let doc:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/scripts/triggers.json")).unwrap();
  for (full,money) in [(false,1000),(true,1000),(false,499)]{
   let entered=!full&&money>=500;
   let value=serde_json::json!({"map":"FuchsiaCity_SafariZone_Entrance","script":ENTRY,"x":4,"y":3,"draft":{"entry":ENTRY,"branches":doc["scripts"][ENTRY]["stmts"]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.money=money;
   let mon=Mon::new(&scene.game.pokedex,"PIDGEY",5,&["TACKLE"]);scene.game.party=vec![mon.clone();6];
   for b in &mut scene.game.pc_boxes{b.mons=vec![mon.clone();firered_data::save::PC_BOX_CAPACITY];}
   if !full{scene.game.pc_boxes.last_mut().unwrap().mons.pop();}
   let mut done=false;
   for _ in 0..180{
    scene.render(scene.frame+24).unwrap();
    if scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&scene.game.exploration_menu_available(){done=true;break;}
    scene.config.inputs.push(Press{frame:scene.frame,button:"A".into()});scene.render(scene.frame+1).unwrap();
   }
   assert!(done,"native Safari entry must finish, full={full}");
   assert_eq!(scene.game.safari_active,entered);assert_eq!(scene.game.money,if entered{money-500}else{money});
   assert_eq!(scene.game.map.name(),if entered{"SafariZone_Center"}else{"FuchsiaCity_SafariZone_Entrance"});
   assert_eq!(scene.game.actor.tile(),if entered{(26,30)}else{(4,4)});
   if entered{assert_eq!(scene.game.bag.count("SAFARI_BALL"),30);assert_eq!(scene.game.safari_steps,600);}
  }
 }
 #[test]fn warphole_keeps_coordinates_fades_and_resumes_after_map_callbacks(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["x"]=8.into();value["y"]=8.into();
  value["draft"]=serde_json::json!({"entry":"Entry","branches":{
   "Entry":[["lockall",[]],["warphole",["MAP_VIRIDIAN_CITY"]],["waitstate",[]],["copyvar",["VAR_STUDIO_AFTER_FALL","VAR_STUDIO_FALL_LOAD"]],["releaseall",[]],["end",[]]],
   "Destination":[["setvar",["VAR_STUDIO_FALL_LOAD","7"]],["end",[]]]}});
  let map=GameMap::load("ViridianCity").unwrap();let w=map.map_width();let h=map.map_height();
  let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
  value["draft"]["layouts"]=serde_json::json!({"ViridianCity":{"width":w,"height":h,"blocks":blocks,"settings":{"callbacks":{"on_load":"Destination"},"map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE","allow_running":true,"allow_cycling":false,"weather":0,"battle_weather":"none"}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  advance_until(&mut scene,120,|game|game.warp_anim.is_some());
  assert_eq!(scene.game.map.name(),"ViridianCity");assert_eq!(scene.game.actor.tile(),(8,8));
  assert!(scene.game.warp_anim.is_some());assert_eq!(scene.game.fade_level,1.0);
  advance_until(&mut scene,300,|game|game.warp_anim.is_none()&&game.fade_level==0.0&&game.exploration_menu_available());assert_eq!(scene.game.fade_level,0.0);
  assert_eq!(scene.game.var_value("VAR_STUDIO_AFTER_FALL"),7);assert!(scene.game.exploration_menu_available());
  let mut too_small=value.clone();
  too_small["draft"]["events"]=serde_json::json!({"ViridianCity":{}});
  too_small["draft"]["layouts"]["ViridianCity"]["width"]=4.into();too_small["draft"]["layouts"]["ViridianCity"]["height"]=4.into();
  too_small["draft"]["layouts"]["ViridianCity"]["blocks"]=serde_json::json!(vec![0u16;16]);
  let error=match ScenePreview::new(&too_small.to_string()){Err(error)=>error,Ok(mut scene)=>scene.render(120).expect_err("out-of-bounds hole warp must fail")};assert!(error.contains("落洞目标地图不能容纳当前坐标"),"{error}");
  value["draft"]["branches"]["Entry"][1][1]=serde_json::json!(["MAP_UNDEFINED"]);
  assert!(ScenePreview::new(&value.to_string()).is_err(),"fixed-hole state is not implemented and must not be advertised");
 }
 #[test]fn native_condition_table_preview_selects_first_match_without_fallthrough(){
  for (test,want) in [(0,0),(1,11),(2,22)] {
   let value=serde_json::json!({"map":"PalletTown","script":"Table","x":8,"y":8,"variables":{"VAR_STUDIO_TEST":test,"VAR_STUDIO_COMPARE":1},"draft":{"entry":"Table","branches":{
    "Table":[["map_script_2",["VAR_STUDIO_TEST","VAR_STUDIO_COMPARE","First"]],["map_script_2",["VAR_STUDIO_TEST","1","Second"]],["map_script_2",["VAR_STUDIO_TEST","2","Second"]],["setvar",["VAR_STUDIO_CHOSEN","99"]],["end",[]]],
    "First":[["setvar",["VAR_STUDIO_CHOSEN","11"]],["end",[]]],
    "Second":[["setvar",["VAR_STUDIO_CHOSEN","22"]],["end",[]]]}}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(2).unwrap();
   assert_eq!(scene.game.var_value("VAR_STUDIO_CHOSEN"),want);assert!(scene.game.exploration_menu_available());
  }
 }
 fn config()->String{serde_json::json!({"map":"PalletTown","script":"PalletTown_EventScript_FatMan","x":8,"y":8,"inputs":[]}).to_string()}
 #[test]fn menu_after_script_remains_playable_and_reports_state(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"statements":[["end",[]]]});
  value["inputs"]=serde_json::json!([{"frame":10,"button":"Start"}]);
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let bytes=scene.render(80).unwrap();let state:serde_json::Value=serde_json::from_slice(&bytes[240*160*4..]).unwrap();
  assert_eq!(state["menu"]["state"],"Root");assert_eq!(state["finished"],false);
  scene.config.inputs.push(Press{frame:90,button:"B".into()});
  let bytes=scene.render(180).unwrap();let state:serde_json::Value=serde_json::from_slice(&bytes[240*160*4..]).unwrap();
  assert!(state["menu"].is_null());assert_eq!(state["finished"],true);
 }
 fn pokemon_record(name:&str,template:&str)->serde_json::Value{
  let data:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/pokedex.json")).unwrap();
  let entries:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/pokedex_entries.json")).unwrap();
  let mut species=data["species"].as_array().unwrap().iter().find(|s|s["name"]==template).unwrap().clone();species["name"]=serde_json::json!(name);
  serde_json::json!({"species":species,"dex":entries[template],"growth_rate":"GROWTH_FAST","learnset":[[1,"EMBER"],[9,"LEER"]],"evolutions":[],"machines":[],"graphics_source":template,"cry_source":template,"display_name":"SPROUT","habitat":2})
 }
 #[test]fn encounters_are_owned_validated_and_trigger_by_walking(){
  let map=GameMap::load("Route1").unwrap();
  let grass=(0..map.map_height() as i32).flat_map(|y|(0..map.map_width() as i32).map(move|x|(x,y))).find(|(x,y)|map.encounter_type_at(*x,*y)==1&&!map.is_blocked(*x,*y)).unwrap();
  let block=map.block_at(grass.0,grass.1)&!0xc00;
  let species="STUDIO_WALK_ENCOUNTER";let slot=serde_json::json!({"species":species,"min_level":7,"max_level":7});
  let table=serde_json::json!({"rate":100,"mons":vec![slot.clone();12],"water":{"rate":100,"mons":vec![slot.clone();5]},"fishing":{"rate":0,"mons":vec![slot.clone();10]},"rock_smash":{"rate":100,"mons":vec![slot;5]}});
  let mut value=serde_json::json!({"map":"Studio_Encounter_Draft","script":"Entry","x":3,"y":3,"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER"]}],"inputs":[{"frame":30,"button":"Right"},{"frame":40,"button":"Right"},{"frame":60,"button":"Right"},{"frame":90,"button":"Right"}],"draft":{"templates":{"Studio_Encounter_Draft":"Route1"},"layouts":{"Studio_Encounter_Draft":{"width":8,"height":8,"blocks":vec![block;64]}},"events":{"Studio_Encounter_Draft":{}},"encounters":{"Studio_Encounter_Draft":table},"pokemon":[pokemon_record(species,"CHARMANDER")],"statements":[["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let mut rng=firered_data::EncounterRng::new(123);
  assert_eq!(scene.game.encounters.roll_water("Studio_Encounter_Draft",&mut rng),Some((species.into(),7)));
  assert_eq!(scene.game.encounters.roll_rock_smash("Studio_Encounter_Draft",&mut rng),Some((species.into(),7)));
  for rod in ["OLD_ROD","GOOD_ROD","SUPER_ROD"]{assert_eq!(scene.game.encounters.fishing_encounter("Studio_Encounter_Draft",rod,&mut rng),Some((species.into(),7)));}
  scene.render(200).unwrap();assert!(scene.game.battle.is_some(),"walking onto draft grass starts battle: tile={:?}, type={}, pending={:?}, map={}",scene.game.actor.tile(),scene.game.map.encounter_type_at(3,3),scene.game.pending_encounter,scene.game.map.name());
  advance_until(&mut scene,1200,|g|g.battle.as_ref().is_some_and(|b|b.message==["Wild SPROUT appeared!"]));
  assert_eq!(scene.game.battle.as_ref().unwrap().message,vec!["Wild SPROUT appeared!"]);
  assert_eq!(scene.game.battle.as_ref().unwrap().enemy.species,species);assert_eq!(scene.game.battle.as_ref().unwrap().enemy.level,7);
  scene.render(scene.frame+120).unwrap();let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);scene.game.draw(&mut fb);fb.save_png(&crate::regression_scratch_dir().join("studio-draft-walk-encounter.png")).unwrap();
  assert!(firered_data::EncounterTables::load().land("Studio_Encounter_Draft").is_none());
  value["draft"]["encounters"]["Studio_Encounter_Draft"]=serde_json::Value::Null;
  let mut disabled=ScenePreview::new(&value.to_string()).unwrap();disabled.render(200).unwrap();assert!(disabled.game.battle.is_none());
  value["draft"]["encounters"]["Studio_Encounter_Draft"]=serde_json::json!({"rate":100,"mons":[{"species":"MISSING","min_level":1,"max_level":1}]});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_species_labels_cover_wild_safari_and_nicknames(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"pokemon":[pokemon_record("STUDIO_LABEL_WILD","CHARMANDER")],"statements":[["end",[]]]});
  let scene=ScenePreview::new(&value.to_string()).unwrap();let dex=&scene.game.pokedex;
  let mut player=firered_data::Mon::new(dex,"STUDIO_LABEL_WILD",10,&["EMBER"]);player.nickname="BUDDY".into();
  let battle=crate::battle::Battle::new_safari(dex,vec![player],"STUDIO_LABEL_WILD",7,1,[0;6]);
  assert_eq!(battle.message,vec!["A wild SPROUT appeared!"]);assert_eq!(battle.player.display_name(),"BUDDY");assert_eq!(battle.enemy.display_name(),"SPROUT");assert_eq!(battle.enemy.species,"STUDIO_LABEL_WILD");
 }
 #[test]fn draft_rock_smash_table_follows_actual_npc_interaction(){
  let species="STUDIO_ROCK_FIND";let mon=serde_json::json!({"species":species,"min_level":7,"max_level":7});
  let mut inputs=vec![serde_json::json!({"frame":30,"button":"Right"}),serde_json::json!({"frame":40,"button":"A"})];
  inputs.extend((60..1200).step_by(20).map(|frame|serde_json::json!({"frame":frame,"button":"A"})));
  let value=serde_json::json!({"map":"CeruleanCave_B1F","script":"Entry","x":36,"y":1,"flags":{"FLAG_BADGE06_GET":true},"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER","ROCK_SMASH"]}],"inputs":inputs,"draft":{"pokemon":[pokemon_record(species,"CHARMANDER")],"encounters":{"CeruleanCave_B1F":{"rate":0,"mons":[],"rock_smash":{"rate":100,"mons":vec![mon;5]}}},"statements":[["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  for frame in (60..1200).step_by(10){scene.render(frame).unwrap();if let Some(b)=&scene.game.battle{assert_eq!(b.enemy.species,species);assert_eq!(b.enemy.level,7);return;}}
  panic!("rock interaction must reach authored encounter: {:?}",scene.game.actor.tile());
 }
 #[test]fn draft_water_encounter_after_actual_surf_interaction(){
  let species="STUDIO_SURF_FIND";let slot=serde_json::json!({"species":species,"min_level":7,"max_level":7});
  let inputs:Vec<serde_json::Value>=vec![];
  let value=serde_json::json!({"map":"Route19","script":"Entry","x":15,"y":13,"flags":{"FLAG_BADGE05_GET":true,"FLAG_SYS_POKEMON_GET":true},"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER","SURF"]}],"inputs":inputs,"draft":{"pokemon":[pokemon_record(species,"CHARMANDER")],"encounters":{"Route19":{"rate":0,"mons":[],"water":{"rate":100,"mons":vec![slot;5]}}},"statements":[["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  fn tap(s:&mut ScenePreview,key:&str){s.config.inputs.push(Press{frame:s.frame,button:key.into()});s.render(s.frame+30).unwrap();}
  advance_until(&mut scene,240,|game|game.exploration_menu_available());
  tap(&mut scene,"Start");
  let index=scene.game.menu.as_ref().unwrap().root_items().iter().position(|s|*s=="POKéMON").unwrap();
  for _ in 0..index{tap(&mut scene,"Down");}tap(&mut scene,"A");
  advance_until(&mut scene,240,|game|game.menu.as_ref().is_some_and(|menu|menu.state==crate::battle::MenuState::Party&&menu.menu_entry.is_none()));tap(&mut scene,"A");
  assert!(scene.game.menu.as_ref().is_some_and(|menu|menu.state==crate::battle::MenuState::MonMenu),"party action owner: {}",scene.game.debug_state());
  let actions=scene.game.menu.as_ref().unwrap().field_party_actions(&scene.game.party.iter().collect::<Vec<_>>());let row=actions.iter().position(|(s,_)|s=="SURF").unwrap();
  for _ in 0..row{tap(&mut scene,"Down");}tap(&mut scene,"A");
  let mut surfing=false;let begin=scene.frame;
  for frame in (begin+10..begin+1000).step_by(10){scene.render(frame).unwrap();if scene.game.surfing&&scene.game.surf_effect.is_none()&&scene.game.show_mon.is_none(){surfing=true;break;}}
  assert!(surfing,"shore interaction must complete SURF");assert_eq!(scene.game.actor.tile(),(15,14));
  scene.config.inputs.retain(|p|p.frame<scene.frame);
  scene.config.inputs.push(Press{frame:scene.frame+1,button:"Down".into()});scene.config.inputs.push(Press{frame:scene.frame+21,button:"Down".into()});
  scene.render(scene.frame+300).unwrap();let battle=scene.game.battle.as_ref().expect("water step must trigger authored encounter");assert_eq!(battle.enemy.species,species);assert_eq!(battle.enemy.level,7);assert_eq!(battle.message,vec!["Wild SPROUT appeared!"]);
 }
 #[test]fn draft_fishing_tables_follow_bag_cast_and_hook_inputs(){
  fn tap(s:&mut ScenePreview,key:&str){s.config.inputs.push(Press{frame:s.frame,button:key.into()});s.render(s.frame+25).unwrap();}
  fn bag_ready(s:&mut ScenePreview){advance_until(s,512,|g|g.native_party_bag_parent.as_ref().is_some_and(|host|{let p=host.debug();p["ready"]==true&&p["callback"]=="RunBag"&&p["task"]=="BagInput"}));}
  for rod in ["OLD_ROD","GOOD_ROD","SUPER_ROD"] {
   let species="STUDIO_FISH_FIND";let mons:Vec<_>=[7,7,8,8,8,9,9,9,9,9].into_iter().map(|level|serde_json::json!({"species":species,"min_level":level,"max_level":level})).collect();
   let value=serde_json::json!({"map":"VermilionCity","script":"Entry","x":1,"y":1,"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER"]}],"bag":{rod:1},"draft":{"pokemon":[pokemon_record(species,"CHARMANDER")],"encounters":{"VermilionCity":{"rate":0,"mons":[],"fishing":{"rate":0,"mons":mons}}},"statements":[["end",[]]]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();let mut caught=false;
   for _attempt in 0..8 {
    scene.render(scene.frame+17).unwrap();
    assert!(scene.game.encounters.has_fishing(scene.game.map.name()));
    tap(&mut scene,"Start");while scene.game.menu.as_ref().unwrap().cursor>0{tap(&mut scene,"Up");}
    let index=scene.game.menu.as_ref().unwrap().root_items().iter().position(|s|*s=="BAG").unwrap();for _ in 0..index{tap(&mut scene,"Down");}tap(&mut scene,"A");scene.render(scene.frame+120).unwrap();
    bag_ready(&mut scene);
    for _ in 0..3 {if scene.game.menu.as_ref().unwrap().bag_pocket==4{break;}tap(&mut scene,"Right");bag_ready(&mut scene);}
    assert_eq!(scene.game.menu.as_ref().unwrap().bag_pocket,4);
    tap(&mut scene,"A");tap(&mut scene,"A");
    advance_until(&mut scene,512,|g|g.fishing.is_some());
    assert!(scene.game.fishing.is_some(),"{rod}: actual bag USE starts cast after field return");
    for _ in 0..100 {if scene.game.battle.is_some(){caught=true;break;}if scene.game.fishing.as_ref().is_some_and(|f|f.text.is_some()){tap(&mut scene,"A");}else{scene.render(scene.frame+10).unwrap();}if scene.game.fishing.is_none(){scene.render(scene.frame+300).unwrap();caught=scene.game.battle.is_some();break;}}
    if caught{break;}
   }
   assert!(caught,"{rod} must hook an authored encounter");let battle=scene.game.battle.as_ref().unwrap();assert_eq!(battle.enemy.species,species);assert_eq!(battle.enemy.level,match rod{"OLD_ROD"=>7,"GOOD_ROD"=>8,_=>9});assert_eq!(scene.game.bag.count(rod),1);
  }
 }
 #[test]fn connected_maps_keep_encounter_overrides_and_replay_is_deterministic(){
  let native=GameMap::load("Route1").unwrap();
  let tile=(0..native.map_height() as i32).flat_map(|y|(0..native.map_width() as i32).map(move|x|(x,y))).find(|(x,y)|native.encounter_type_at(*x,*y)==1&&!native.is_blocked(*x,*y)).unwrap();let block=native.block_at(tile.0,tile.1)&!0xc00;
  let a="Studio_Encounter_West";let b="Studio_Encounter_East";let species="STUDIO_CONNECTED_WILD";
  let value=serde_json::json!({"map":a,"script":"Entry","x":6,"y":3,"party":[{"species":"CHARMANDER","level":10,"moves":["EMBER"]}],"inputs":[{"frame":30,"button":"Right"},{"frame":40,"button":"Right"},{"frame":60,"button":"Right"},{"frame":90,"button":"Right"}],"draft":{"templates":{a:"Route1",b:"Route1"},"layouts":{a:{"width":8,"height":8,"blocks":vec![block;64]},b:{"width":8,"height":8,"blocks":vec![block;64]}},"events":{a:{"connections":[{"direction":"right","offset":0,"map_name":b}]},b:{"connections":[{"direction":"left","offset":0,"map_name":a}]}},"encounters":{a:null,b:{"rate":100,"mons":vec![serde_json::json!({"species":species,"min_level":7,"max_level":7});12]}},"pokemon":[pokemon_record(species,"CHARMANDER")],"statements":[["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(55).unwrap();assert_eq!(scene.game.map.name(),a);assert!(scene.game.battle.is_none());
  let first=scene.render(500).unwrap();assert_eq!(scene.game.map.name(),b);assert_eq!(scene.game.battle.as_ref().unwrap().enemy.species,species);
  let mut replay=ScenePreview::new(&value.to_string()).unwrap();replay.render(55).unwrap();assert_eq!(replay.render(500).unwrap(),first,"fresh instance replays the same pixels and state");
  let mut quiet=value.clone();quiet["draft"]["encounters"][b]=serde_json::Value::Null;quiet["inputs"]=serde_json::json!([{"frame":30,"button":"Right"},{"frame":40,"button":"Right"},{"frame":60,"button":"Right"},{"frame":110,"button":"Left"},{"frame":130,"button":"Left"}]);
  let mut returning=ScenePreview::new(&quiet.to_string()).unwrap();returning.render(100).unwrap();assert_eq!(returning.game.map.name(),b);returning.render(200).unwrap();assert_eq!(returning.game.map.name(),a);assert!(returning.game.battle.is_none());assert!(scene.game.battle.is_some(),"other instance retains its battle");
 }
 #[test]fn trainer_only_override_reaches_unchanged_native_npc(){
  let trainers:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../../assets/trainers.json")).unwrap();let mut trainer=trainers.into_iter().find(|r|r["id"]=="BUG_CATCHER_RICK").unwrap();
  trainer["party"]=serde_json::json!([{"species":"STUDIO_NATIVE_ROSTER","level":12,"iv":0,"moves":["EMBER"],"held_item":"LEFTOVERS"}]);
  let inputs:Vec<_>=(30..1000).step_by(20).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect();
  let value=serde_json::json!({"map":"ViridianForest","script":"Entry","x":47,"y":44,"party":[{"species":"CHARMANDER","level":20,"moves":["EMBER"]}],"inputs":inputs,"draft":{"trainers":[trainer],"pokemon":[pokemon_record("STUDIO_NATIVE_ROSTER","CHARMANDER")],"statements":[["end",[]]]}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert!(scene.game.studio.map_events.is_empty());
  for frame in (40..1000).step_by(10){scene.render(frame).unwrap();if let Some(b)=&scene.game.battle{assert_eq!(b.enemy.species,"STUDIO_NATIVE_ROSTER");assert_eq!(b.enemy.level,12);assert_eq!(b.enemy.moves[0].0,"EMBER");assert_eq!(b.enemy.held_item.as_deref(),Some("LEFTOVERS"));assert_eq!(firered_data::TrainerDb::load().get("BUG_CATCHER_RICK").unwrap().party[0].species,"WEEDLE");return;}}
  panic!("unchanged native trainer interaction must use draft roster");
 }
 #[test]fn draft_music_scripts_restore_owned_song_and_reject_non_music(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"music":{"AUDIO_SCENE_THEME":{"name":"Theme","kind":"bgm","rate":8000,"channels":2,"volume":63,"loop_start":100,"loop_end":800,"samples":vec![100;1600]}},"statements":[["savebgm",["AUDIO_SCENE_THEME"]],["playbgm",["AUDIO_SCENE_THEME","0"]],["delay",["2"]],["fadenewbgm",["MUS_SURF"]],["delay",["140"]],["fadenewbgm",["AUDIO_SCENE_THEME"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let id=scene.game.sfx.music_id("AUDIO_SCENE_THEME").unwrap();
  assert_eq!(scene.game.saved_bgm,Some(id));assert_eq!(scene.game.sfx.current_bgm(),Some(id));
  advance_until(&mut scene,140,|game|game.sfx.current_bgm()==Some(firered_data::sfx::MUS_SURF));
  scene.render(300).unwrap();assert_eq!(scene.game.sfx.current_bgm(),Some(id));assert_eq!(scene.game.sfx.last().unwrap().volume,63);
  scene.game.sfx.pause_bgm();assert!(scene.game.sfx.music_paused());scene.game.sfx.resume_bgm();assert!(!scene.game.sfx.music_paused());assert_eq!(scene.game.sfx.last().unwrap().name,"AUDIO_SCENE_THEME");
  scene.game.sfx.bgm(firered_data::sfx::MUS_SURF);scene.game.play_special_map_music();assert_eq!(scene.game.sfx.current_bgm(),Some(id));
  assert!(firered_data::sfx::id_of("AUDIO_SCENE_THEME").is_none());
  for cmd in ["playbgm","savebgm","fadenewbgm"]{value["draft"]["statements"]=serde_json::json!([[cmd,["SE_SELECT"]],["end",[]]]);assert!(ScenePreview::new(&value.to_string()).is_err(),"{cmd}");}
  value["draft"]["statements"]=serde_json::json!([["playse",["AUDIO_SCENE_THEME"]],["end",[]]]);assert!(ScenePreview::new(&value.to_string()).is_err());
  value["draft"]["statements"]=serde_json::json!([["playbgm",["AUDIO_MISSING"]],["end",[]]]);assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn map_music_null_restores_template_and_invalid_bindings_reject(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"map_music":{"PalletTown":null},"statements":[["delay",["10"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let expected=firered_data::sfx::id_of(GameMap::default_music("PalletTown"));assert_eq!(scene.game.sfx.current_bgm(),expected);
  scene.game.sfx.bgm(firered_data::sfx::MUS_SURF);scene.game.play_special_map_music();assert_eq!(scene.game.sfx.current_bgm(),expected);
  for binding in [serde_json::json!({"MissingMap":"MUS_SURF"}),serde_json::json!({"PalletTown":"AUDIO_MISSING"}),serde_json::json!({"PalletTown":"SE_SELECT"})]{value["draft"]["map_music"]=binding;assert!(ScenePreview::new(&value.to_string()).is_err());}
 }
 #[test]fn npc_assets_draw_owned_pixels_and_survive_real_map_round_trip(){
  let base=ScenePreview::new(&config()).unwrap();
  let names:Vec<_>=base.game.sprites.iter().map(|(name,_)|name.clone()).collect();assert!(!names.is_empty());
  let sprites:Vec<_>=names.iter().enumerate().map(|(i,name)|{let mut pixels=vec![1;512];pixels[0]=0;serde_json::json!({"id":format!("npc{i}"),"width":16,"height":32,"frames":[pixels.clone(),pixels.clone(),pixels],"npc_graphics":format!("OBJ_EVENT_GFX_{}",name.to_uppercase())})}).collect();
  let mut palette=vec!["#000000";16];palette[1]="#173B59";
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["draft"]=serde_json::json!({"npc_assets":{"tilesets":[{"id":"npc-preview","palette":palette,"sprites":sprites}],"authoritative_npcs":names},"statements":[["delay",["30"]],["warpsilent",["MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE","4","7"]],["delay",["120"]],["warpsilent",["MAP_PALLET_TOWN","8","14"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let weak=std::sync::Arc::downgrade(scene.game.studio.npc_assets.as_ref().unwrap());
  for (name,sheet) in &scene.game.sprites{assert_eq!(sheet.frames(),3);assert_eq!(sheet.pixel(0,0,0),Rgba::TRANSPARENT);assert_eq!(sheet.pixel(2,1,1),Rgba::rgb(0x17,0x3b,0x59));assert_ne!(SpriteSheet::npc(name).unwrap().pixel(2,1,1),sheet.pixel(2,1,1));}
  let rendered=scene.render(20).unwrap();assert!(rendered[..240*160*4].chunks_exact(4).filter(|p|*p==[0x17,0x3b,0x59,255]).count()>100,"NPCs {:?}",scene.game.npcs.iter().map(|n|(&n.sprite_name,n.tile(),n.hidden)).collect::<Vec<_>>());
  scene.render(100).unwrap();assert_eq!(scene.game.map.name(),"LavenderTown_VolunteerPokemonHouse");
  let returned=scene.render(350).unwrap();assert!(returned[..240*160*4].chunks_exact(4).filter(|p|*p==[0x17,0x3b,0x59,255]).count()>100,"returned NPCs {:?}",scene.game.npcs.iter().map(|n|(&n.sprite_name,n.tile(),n.hidden)).collect::<Vec<_>>());assert_eq!(scene.game.map.name(),"PalletTown");for(name,sheet)in &scene.game.sprites{if names.contains(name){assert_eq!(sheet.pixel(2,1,1),Rgba::rgb(0x17,0x3b,0x59));}}
  drop(scene);assert!(weak.upgrade().is_none());
  value["draft"]["npc_assets"]=serde_json::json!({"tilesets":[],"authoritative_npcs":["missing_preview_character"]});assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("原生素材"));
  value["draft"]["npc_assets"]=serde_json::json!({"tilesets":[],"authoritative_npcs":names});let restored=ScenePreview::new(&value.to_string()).unwrap();for(name,sheet)in &restored.game.sprites{assert_eq!(sheet.pixel(0,1,1),SpriteSheet::native_npc(name).unwrap().pixel(0,1,1));}
 }
 #[test]fn event_draft_spawns_npc_and_actual_input_runs_owned_dialogue_and_triggers(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"entry":"Start","texts":{"Greeting":"HELLO DRAFT!$"},"branches":{"Start":[["end",[]]],"Talk":[["setflag",["FLAG_PREVIEW_TALKED"]],["msgbox",["Greeting"]],["end",[]]],"Step":[["setflag",["FLAG_PREVIEW_STEPPED"]],["end",[]]]},"events":{"PalletTown":{"objects":[{"local_id":"LOCALID_PREVIEW_PERSON","graphics_id":"OBJ_EVENT_GFX_BOY","x":8,"y":9,"movement_type":"MOVEMENT_TYPE_FACE_UP","script":"Talk"}]}}});
  value["inputs"]=serde_json::json!([{"frame":10,"button":"Down"},{"frame":30,"button":"A"}]);
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.npcs.len(),1);assert_eq!(scene.game.npcs[0].tile(),(8,9));assert!(!scene.game.has_flag("FLAG_PREVIEW_TALKED"));
  scene.render(60).unwrap();assert_eq!(scene.game.actor.tile(),(8,8));assert!(scene.game.has_flag("FLAG_PREVIEW_TALKED"));assert!(published_text(&scene.game).unwrap().contains("HELLO DRAFT!"));
  assert!(firered_data::object_scripts::get("Talk").is_none());assert!(MapEvents::parse(GameMap::load("PalletTown").unwrap().events_json()).unwrap().objects.iter().all(|o|o.local_id.as_deref()!=Some("LOCALID_PREVIEW_PERSON")));
  value["draft"]["events"]["PalletTown"]=serde_json::json!({"coord_events":[{"x":9,"y":8,"var":"VAR_PREVIEW_STEP","var_value":"0","script":"Step"}]});value["inputs"]=serde_json::json!([{"frame":30,"button":"Right"},{"frame":40,"button":"Right"}]);
  let mut step=ScenePreview::new(&value.to_string()).unwrap();step.render(80).unwrap();assert_eq!(step.game.actor.tile(),(9,8));assert!(step.game.has_flag("FLAG_PREVIEW_STEPPED"));assert!(step.game.npcs.is_empty());
  value["draft"]["events"]["PalletTown"]=serde_json::json!({"bg_events":[{"type":"sign","x":8,"y":9,"script":"Talk"}]});value["inputs"]=serde_json::json!([{"frame":30,"button":"A"}]);let mut sign=ScenePreview::new(&value.to_string()).unwrap();sign.render(60).unwrap();assert!(sign.game.has_flag("FLAG_PREVIEW_TALKED"));
  value["draft"]["events"]["PalletTown"]["bg_events"][0]["x"]=serde_json::json!(-1);assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("坐标"));
 }
 #[test]fn event_warp_destination_and_map_reload_use_owned_catalog(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"statements":[["end",[]]],"events":{"PalletTown":{"warps":[{"x":8,"y":9,"dest_map_name":"LavenderTown_VolunteerPokemonHouse","dest_warp_id":0}]},"LavenderTown_VolunteerPokemonHouse":{"warps":[{"x":4,"y":7,"dest_map_name":"PalletTown","dest_warp_id":0}],"objects":[]}}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let warp=scene.game.events.warps[0].clone();assert_eq!(scene.game.resolve_warp_dest(&warp),Some(("LavenderTown_VolunteerPokemonHouse".into(),4,7)));
  scene.game.enter_review_map("LavenderTown_VolunteerPokemonHouse",4,7,Direction::Down);assert!(scene.game.npcs.is_empty());let back=scene.game.events.warps[0].clone();assert_eq!(scene.game.resolve_warp_dest(&back),Some(("PalletTown".into(),8,9)));
  scene.game.enter_review_map("PalletTown",8,8,Direction::Down);assert!(scene.game.npcs.is_empty());assert_eq!(scene.game.events.warps[0].x,8);
  let mut bad=value.clone();bad["draft"]["events"]["PalletTown"]["warps"][0]["dest_warp_id"]=serde_json::json!(99);assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("落点"));
  let mut bad=value.clone();bad["draft"]["events"]["PalletTown"]["connections"]=serde_json::json!([{"direction":"right","offset":2147483647,"map_name":"PalletTown"}]);assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("重叠"));
  value["draft"]["events"]["PalletTown"]["objects"]=serde_json::json!([{"local_id":"REPEAT","graphics_id":"OBJ_EVENT_GFX_BOY","x":8,"y":9},{"local_id":"REPEAT","graphics_id":"OBJ_EVENT_GFX_BOY","x":9,"y":9}]);assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("标识"));
 }
 #[test]fn new_map_instances_start_and_warp_without_global_registration(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  let base=GameMap::load("PalletTown").unwrap();let floor=base.block_at(8,8)&!0x0c00;
  let layout=serde_json::json!({"width":18,"height":20,"blocks":vec![floor;360],"border_fill":floor|0x400});
  value["map"]=serde_json::json!("Studio_Owned_A");
  value["draft"]=serde_json::json!({"layouts":{"Studio_Owned_A":layout,"Studio_Owned_B":layout},"templates":{"Studio_Owned_A":"Studio_Owned_B","Studio_Owned_B":"PalletTown"},"statements":[["delay",["30"]],["warpsilent",["Studio_Owned_B","16","18"]],["delay",["30"]],["warpsilent",["Studio_Owned_A","8","8"]],["end",[]]]});
  let indoor=serde_json::json!({"allow_escaping":true,"escape_target":{"map":"Studio_Owned_B","x":16,"y":18},"requires_flash":true,"display_name":"DRAFT GARDEN","map_type":"MAP_TYPE_INDOOR","battle_scene":"MAP_BATTLE_SCENE_GYM","music":"MUS_NONE","default_music":"MUS_NONE","allow_running":false,"allow_cycling":false,"weather":3,"battle_weather":"field"});
  let mut outdoor=indoor.clone();outdoor["allow_escaping"]=serde_json::json!(false);outdoor["escape_target"]=serde_json::Value::Null;outdoor["requires_flash"]=serde_json::json!(false);outdoor["display_name"]=serde_json::json!("DRAFT ROOM");outdoor["map_type"]=serde_json::json!("MAP_TYPE_ROUTE");outdoor["allow_running"]=serde_json::json!(true);outdoor["allow_cycling"]=serde_json::json!(true);outdoor["weather"]=serde_json::json!(12);outdoor["battle_weather"]=serde_json::json!("hail");
  value["draft"]["layouts"]["Studio_Owned_A"]["settings"]=indoor;
  value["draft"]["layouts"]["Studio_Owned_B"]["settings"]=outdoor;
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.map.name(),"Studio_Owned_A");assert!(scene.game.map.instance_requires_flash());assert_eq!(scene.game.escape_destination(),Some(("Studio_Owned_B".into(),16,18)));assert!(scene.game.npcs.is_empty());assert_eq!(scene.game.field_weather,3);assert!(!scene.game.biking_allowed_here());assert!(!scene.game.map_allows_teleport_and_fly("Studio_Owned_A"));assert_eq!(scene.game.map.instance_battle_weather(scene.game.field_weather),1);
  scene.render(45).unwrap();assert_eq!(scene.game.map.name(),"Studio_Owned_B");assert!(!scene.game.map.instance_requires_flash());assert!(scene.game.escape_destination().is_none());assert_eq!(scene.game.actor.tile(),(16,18));assert_eq!(scene.game.native_field_tasks.map_name_popup.as_ref().unwrap().text,"DRAFT ROOM");assert_eq!(scene.game.field_weather,12);assert!(scene.game.biking_allowed_here());assert!(scene.game.map_allows_teleport_and_fly("Studio_Owned_B"));assert!(scene.game.map.instance_allow_running());assert_eq!(scene.game.map.instance_battle_weather(scene.game.field_weather),4);assert!(scene.game.npcs.is_empty());
  scene.render(120).unwrap();assert_eq!(scene.game.map.name(),"Studio_Owned_A");assert_eq!(scene.game.actor.tile(),(8,8));assert_eq!(scene.game.native_field_tasks.map_name_popup.as_ref().unwrap().text,"DRAFT GARDEN");assert_eq!(scene.game.map.map_width(),18);assert_eq!(scene.game.field_weather,3);assert!(!scene.game.biking_allowed_here());
  assert!(GameMap::load("Studio_Owned_A").is_none());assert!(firered_data::maps::MapRegistry::load_all().find("Studio_Owned_B").is_none());
  let mut bad=value.clone();bad["draft"]["layouts"]["Studio_Owned_A"]["settings"]["escape_target"]["x"]=serde_json::json!(999);assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("离洞"));
  let mut bad=value.clone();bad["draft"]["layouts"]["Studio_Owned_A"]["settings"]["weather"]=serde_json::json!(255);assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("属性"));
  let mut bad=value.clone();bad["draft"]["layouts"]["Studio_Owned_A"]["settings"]["display_name"]=serde_json::json!("W".repeat(40));assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("显示名"));
  let mut bad=value.clone();bad["draft"]["templates"]["Studio_Owned_B"]=serde_json::json!("Studio_Owned_A");assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("循环"));
  let mut bad=value.clone();bad["draft"]["layouts"].as_object_mut().unwrap().remove("Studio_Owned_A");assert!(ScenePreview::new(&bad.to_string()).is_err());
 }
 #[test]fn unchanged_native_grid_keeps_legacy_off_map_events(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();let base=GameMap::load("Route21_North").unwrap();
  let blocks:Vec<_>=(0..base.map_height()).flat_map(|y|(0..base.map_width()).map(move|x|(x,y))).map(|(x,y)|base.block_at(x as i32,y as i32)).collect();
  assert!(MapEvents::parse(base.events_json()).unwrap().objects.iter().any(|o|o.x<0||o.y<0||o.x>=base.map_width() as i32||o.y>=base.map_height() as i32));
  value["draft"]=serde_json::json!({"layouts":{"Route21_North":{"width":base.map_width(),"height":base.map_height(),"blocks":blocks}},"statements":[["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(20).unwrap();assert_eq!(scene.game.map.name(),"PalletTown");
 }
 #[test]fn grid_draft_changes_collision_dimensions_and_warp_bounds_in_instance(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();let base=GameMap::load("PalletTown").unwrap();let floor=base.block_at(8,8)&!0x0c00;let mut blocks=vec![floor;360];blocks[8*18+9]=floor|0x400;
  let target=GameMap::load("LavenderTown_VolunteerPokemonHouse").unwrap();let indoor=target.block_at(4,7)&!0x0c00;
  value["draft"]=serde_json::json!({"layouts":{"PalletTown":{"width":18,"height":20,"blocks":blocks},"LavenderTown_VolunteerPokemonHouse":{"width":18,"height":20,"blocks":vec![indoor;360]}},"events":{"PalletTown":{},"LavenderTown_VolunteerPokemonHouse":{}},"statements":[["delay",["120"]],["warpsilent",["MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE","16","18"]],["delay",["30"]],["warpsilent",["MAP_PALLET_TOWN","8","8"]],["end",[]]]});
  value["inputs"]=serde_json::json!([{"frame":30,"button":"Right"},{"frame":40,"button":"Right"}]);
  for (collision,expected_x) in [(0x400,8),(0,9)]{let mut walking=value.clone();walking["draft"]["statements"]=serde_json::json!([["end",[]]]);walking["draft"]["layouts"]["PalletTown"]["blocks"][8*18+9]=serde_json::json!(floor|collision);let mut walk=ScenePreview::new(&walking.to_string()).unwrap();walk.render(90).unwrap();assert_eq!(walk.game.actor.tile(),(expected_x,8));}
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!((scene.game.map.map_width(),scene.game.map.map_height()),(18,20));scene.render(90).unwrap();assert_eq!(scene.game.actor.tile(),(8,8));assert!(scene.game.map.is_blocked(9,8));
  scene.render(140).unwrap();assert_eq!(scene.game.map.name(),"LavenderTown_VolunteerPokemonHouse");assert_eq!(scene.game.actor.tile(),(16,18));
  scene.render(260).unwrap();assert_eq!(scene.game.map.name(),"PalletTown");assert_eq!(scene.game.map.map_width(),18);assert!(scene.game.map.is_blocked(9,8));assert_eq!(GameMap::load("PalletTown").unwrap().map_width(),base.map_width());
  let mut bad=value.clone();bad["draft"].as_object_mut().unwrap().remove("events");bad["draft"]["layouts"]["PalletTown"]=serde_json::json!({"width":9,"height":9,"blocks":vec![floor;81]});assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("坐标"));
 }
 #[test]fn draft_sound_waits_for_owned_pcm_and_keeps_native_catalog_unchanged(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"sounds":{"AUDIO_SCENE_DRAFT_SE":{"name":"Call","kind":"sfx","rate":8000,"samples":vec![100;8000]}},"statements":[["playse",["AUDIO_SCENE_DRAFT_SE"]],["waitse",[]],["setflag",["FLAG_STUDIO_SOUND_DONE"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.sfx.last().unwrap().name,"AUDIO_SCENE_DRAFT_SE");assert_eq!(scene.game.sfx.se_busy_until(),Some(60));
  scene.render(59).unwrap();assert!(!scene.game.has_flag("FLAG_STUDIO_SOUND_DONE"));scene.render(61).unwrap();assert!(scene.game.has_flag("FLAG_STUDIO_SOUND_DONE"));
  assert!(firered_data::sfx::lookup_name("AUDIO_SCENE_DRAFT_SE").is_none());
  value["draft"]["sounds"]["AUDIO_SCENE_DRAFT_SE"]["kind"]=serde_json::json!("bgm");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn ability_payload_runs_entry_rules_in_single_and_double_battles(){
  for double in [false,true]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   let mut pokemon=pokemon_record("STUDIO_RULE_MON","CHARMANDER");pokemon["species"]["abilities"]=serde_json::json!(["STUDIO_PREVIEW_RAIN","STUDIO_PREVIEW_RAIN"]);
   let trainers:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../../assets/trainers.json")).unwrap();let mut trainer=trainers.into_iter().find(|r|r["id"]=="BUG_CATCHER_RICK").unwrap();trainer["double_battle"]=serde_json::json!(double);
   value["party"]=serde_json::json!([{"species":"STUDIO_RULE_MON","level":8,"moves":["EMBER"]},{"species":"SQUIRTLE","level":8,"moves":["TACKLE"]}]);
   value["draft"]=serde_json::json!({"pokemon":[pokemon],"abilities":{"STUDIO_PREVIEW_RAIN":{"name":"DRAFT RAIN","description":"Rain and attack on entry.","rules":[{"kind":"entry_weather","weather":"rain","turns":5},{"kind":"entry_stat","stat":"attack","stages":2,"hp_at_most":100}]}},"trainers":[trainer],"texts":{"Lost":"DONE!$"},"statements":[["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["end",[]]]});
   value["inputs"]=serde_json::json!((120..3000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();let mut triggered=false;
   for tick in (24..3000).step_by(24){scene.render(tick).unwrap();triggered=if double{scene.game.double_battle.as_ref().is_some_and(|b|b.weather==1&&b.player[0].stages.attack==2)}else{scene.game.battle.as_ref().is_some_and(|b|b.current_weather()==1&&b.debug_player_stage_attack()==2)};if triggered{break;}}
   assert!(triggered,"owned weather and stat rules must execute in double={double}");
   assert!(firered_data::studio_abilities::get("STUDIO_PREVIEW_RAIN").is_none());
   value["draft"]["abilities"]["STUDIO_PREVIEW_RAIN"]["rules"][0]["turns"]=serde_json::json!(99);assert!(ScenePreview::new(&value.to_string()).is_err());
  }
 }
 #[test]fn pokemon_payload_owns_bound_images_and_transparency(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  let mut pixels=vec![1;4096];pixels[0]=0;
  let mut palette=vec!["#000000";16];palette[1]="#112233";
  value["draft"]=serde_json::json!({"pokemon":[pokemon_record("STUDIO_ART_PAYLOAD","CHARMANDER")],"pokemon_assets":{"authoritative_species":["STUDIO_ART_PAYLOAD"],"tilesets":[{"id":"art","palette":palette,"sprites":[{"id":"front","width":64,"height":64,"frames":[pixels],"resource":{"kind":"battle_front","target":"STUDIO_ART_PAYLOAD"}}]}]},"statements":[["end",[]]]});
  let scene=ScenePreview::new(&value.to_string()).unwrap();
  let icons=scene.game.pokedex.preview_icons().unwrap();
  assert_eq!(&icons.front("STUDIO_ART_PAYLOAD").unwrap()[..8],&[0,0,0,0,17,34,51,255]);
  assert_eq!(icons.back("STUDIO_ART_PAYLOAD"),firered_data::IconDb::shared().back("CHARMANDER"));
  value["draft"]["pokemon_assets"]["tilesets"]=serde_json::json!([]);
  let removed=ScenePreview::new(&value.to_string()).unwrap();
  assert_eq!(removed.game.pokedex.preview_icons().unwrap().front("STUDIO_ART_PAYLOAD"),firered_data::IconDb::shared().front("CHARMANDER"));
  assert_eq!(&icons.front("STUDIO_ART_PAYLOAD").unwrap()[4..8],&[17,34,51,255]);
  assert!(firered_data::IconDb::shared().front("STUDIO_ART_PAYLOAD").is_none());
 }
 #[test]fn habitat_defaults_restore_native_category_and_use_template_for_new_species(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();let mut native=pokemon_record("PIDGEY","CHARMANDER");native["habitat"]=serde_json::Value::Null;let mut custom=pokemon_record("STUDIO_DEFAULT_HABITAT","MAGIKARP");custom["habitat"]=serde_json::Value::Null;
  value["draft"]=serde_json::json!({"pokemon":[native,custom],"statements":[["end",[]]]});let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(20).unwrap();
  let base=firered_data::dex_habitats::DexHabitats::native();assert_eq!(scene.game.pokedex.habitats().locate("PIDGEY").unwrap().0,base.locate("PIDGEY").unwrap().0);assert_eq!(scene.game.pokedex.habitats().locate("STUDIO_DEFAULT_HABITAT").unwrap().0,base.locate("MAGIKARP").unwrap().0);
 }
 #[test]fn pokemon_payload_creates_owned_party_and_runs_real_battle(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"STUDIO_PAYLOAD_MON","level":8,"moves":["EMBER"]}]);
  value["draft"]=serde_json::json!({"pokemon":[pokemon_record("STUDIO_PAYLOAD_MON","CHARMANDER")],"texts":{"Lost":"DONE!$"},"statements":[["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["setflag",["FLAG_STUDIO_PAYLOAD_DONE"]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..6000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.party[0].display_name(),"SPROUT");assert_eq!(scene.game.party[0].exp,409);
  assert_eq!(scene.game.pokedex.habitats().locate("STUDIO_PAYLOAD_MON").unwrap().0,2);
  assert!(scene.game.pokedex.preview_dex_entries().unwrap().get("STUDIO_PAYLOAD_MON").is_some());
  for frame in (24..=6000).step_by(24){scene.render(frame).unwrap();if scene.game.has_flag("FLAG_STUDIO_PAYLOAD_DONE"){break;}}
  assert!(scene.game.has_flag("FLAG_STUDIO_PAYLOAD_DONE"));assert_eq!(scene.game.battle_outcome,1);assert!(firered_data::Pokedex::shared().species("STUDIO_PAYLOAD_MON").is_none());
  for (key,bad) in [("graphics_source",serde_json::json!("MISSING")),("cry_source",serde_json::json!("MISSING")),("habitat",serde_json::json!(9)),("growth_rate",serde_json::json!("BAD")),("learnset",serde_json::json!([[0,"EMBER"]])),("machines",serde_json::json!([1,1])),("display_name",serde_json::json!("TOO LONG NAME"))]{let mut invalid=value.clone();invalid["draft"]["pokemon"][0][key]=bad;assert!(ScenePreview::new(&invalid.to_string()).is_err(),"{key}");}
  let mut duplicate=value.clone();duplicate["draft"]["pokemon"].as_array_mut().unwrap().push(pokemon_record("STUDIO_PAYLOAD_MON","CHARMANDER"));assert!(ScenePreview::new(&duplicate.to_string()).is_err());
 }
 #[test]fn map_local_movement_drafts_follow_map_scope_and_mask_deleted_native_labels(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"movements":{"SharedName":["face_up","step_end"]},"map_movements":{"PalletTown":{"SharedName":["face_left","step_end"]},"ViridianCity":{"SharedName":["face_right","step_end"]}},"statements":[["lockall",[]],["applymovement",["LOCALID_PLAYER","SharedName"]],["waitmovement",["0"]],["releaseall",[]],["end",[]]]});
  for(map,facing)in [("PalletTown","Left"),("ViridianCity","Right")]{
   value["map"]=serde_json::json!(map);let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(40).unwrap();assert_eq!(format!("{:?}",scene.game.actor.facing()),facing);assert!(scene.game.movements.is_empty());
  }
  let mut trip=value.clone();trip["map"]=serde_json::json!("PalletTown");
  trip["draft"]["statements"]=serde_json::json!([["lockall",[]],["applymovement",["LOCALID_PLAYER","SharedName"]],["waitmovement",["0"]],["delay",["60"]],["warpsilent",["ViridianCity","8","8"]],["applymovement",["LOCALID_PLAYER","SharedName"]],["waitmovement",["0"]],["releaseall",[]],["end",[]]]);
  let mut crossing=ScenePreview::new(&trip.to_string()).unwrap();crossing.render(30).unwrap();assert_eq!(crossing.game.map.name(),"PalletTown");assert_eq!(format!("{:?}",crossing.game.actor.facing()),"Left");
  crossing.render(150).unwrap();assert_eq!(crossing.game.map.name(),"ViridianCity");assert_eq!(format!("{:?}",crossing.game.actor.facing()),"Right");
  value["map"]=serde_json::json!("PalletTown");value["draft"]["map_movements"]["PalletTown"]=serde_json::json!({});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(40).unwrap();assert_eq!(format!("{:?}",scene.game.actor.facing()),"Up");
  let native=firered_data::movement::MovementSet::shared();let labels=native.map_labels("PalletTown");assert!(!labels.is_empty());
  for label in labels {if native.common_sequence(label).is_none(){assert!(scene.game.movement_sequence(label).is_none());}}
  let mut bad=value.clone();bad["draft"]["map_movements"]["Missing_Map"]=serde_json::json!({});assert!(ScenePreview::new(&bad.to_string()).is_err());
  bad=value;bad["draft"]["map_movements"]["PalletTown"]=serde_json::json!({"Bad":["invalid","step_end"]});assert!(ScenePreview::new(&bad.to_string()).is_err());
 }
 #[test]fn scene_preview_uses_native_dialogue_and_deterministic_frames(){
  let mut a=ScenePreview::new(&config()).unwrap();let shown=a.render(90).unwrap();let state:serde_json::Value=serde_json::from_slice(&shown[240*160*4..]).unwrap();assert_eq!(state["dialogue"],true);assert_eq!(state["finished"],false);
  let mut b=ScenePreview::new(&config()).unwrap();assert_eq!(shown,b.render(90).unwrap());assert!(a.render(89).is_err());assert!(a.render(6001).is_err());
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["inputs"]=serde_json::json!((0..12).map(|i|serde_json::json!({"frame":100+i*40,"button":"A"})).collect::<Vec<_>>());let mut c=ScenePreview::new(&value.to_string()).unwrap();let out=c.render(600).unwrap();let done:serde_json::Value=serde_json::from_slice(&out[240*160*4..]).unwrap();assert_eq!(done["dialogue"],false,"{done}");
 }
 #[test]fn unsaved_choreography_runs_native_movement_and_camera_without_registration(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["script"]=serde_json::json!("Not_Compiled_Anywhere");
  value["draft"]=serde_json::json!({"movements":{"Draft_Walk":["walk_right","step_end"],"Draft_Camera":["walk_up","step_end"]},"statements":[["lockall",[]],["special",["SpawnCameraObject"]],["applymovement",["LOCALID_PLAYER","Draft_Walk"]],["applymovement",["LOCALID_CAMERA","Draft_Camera"]],["waitmovement",["0"]],["delay",["8"]],["applymovement",["LOCALID_PLAYER","Draft_Walk"]],["applymovement",["LOCALID_CAMERA","Draft_Camera"]],["waitmovement",["0"]],["special",["RemoveCameraObject"]],["releaseall",[]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let first=scene.render(8).unwrap();let state:serde_json::Value=serde_json::from_slice(&first[240*160*4..]).unwrap();assert_eq!(state["source"],"draft");assert_eq!(state["camera_locked"],true);assert!(state["player"][0].as_f64().unwrap()>128.0);
  let end=scene.render(90).unwrap();let state:serde_json::Value=serde_json::from_slice(&end[240*160*4..]).unwrap();assert_eq!(state["finished"],true);assert_eq!(state["camera_locked"],false);assert_eq!(state["script_locked"],false);assert_eq!(state["player"][0],160.0);
  assert!(firered_data::movement::MovementSet::shared().sequence("PalletTown","Draft_Walk").is_none());
  let mut bad=value.clone();bad["draft"]["statements"]=serde_json::json!([["giveitem",["ITEM_MISSING"]]]);assert!(ScenePreview::new(&bad.to_string()).is_err());
  bad=value.clone();bad["draft"]["movements"]["Draft_Walk"]=serde_json::json!(["invalid","step_end"]);assert!(ScenePreview::new(&bad.to_string()).is_err());
  value.as_object_mut().unwrap().remove("draft");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_dialogue_branches_calls_and_initial_state_stay_instance_local(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["script"]=serde_json::json!("DraftQuest");value["variables"]=serde_json::json!({"VAR_STUDIO_PREVIEW_COUNT":2});
  value["draft"]=serde_json::json!({"entry":"Quest","branches":{"Quest":[["lockall",[]],["goto_if_set",["FLAG_STUDIO_PREVIEW_DONE","Done"]],["call",["Count"]],["msgbox",["DraftHello"]],["setflag",["FLAG_STUDIO_PREVIEW_DONE"]],["releaseall",[]],["end",[]]],"Count":[["addvar",["VAR_STUDIO_PREVIEW_COUNT","1"]],["return",[]]],"Done":[["msgbox",["DraftDone"]],["releaseall",[]],["end",[]]]},"texts":{"DraftHello":"FIRST VISIT!$","DraftDone":"WELCOME BACK!$"},"movements":{}});
  let mut first=ScenePreview::new(&value.to_string()).unwrap();first.render(90).unwrap();assert_eq!(first.game.var_value("VAR_STUDIO_PREVIEW_COUNT"),3);assert_eq!(published_text(&first.game).unwrap(),"FIRST VISIT!");
  value["inputs"]=serde_json::json!([{"frame":100,"button":"A"},{"frame":150,"button":"A"}]);let mut completed=ScenePreview::new(&value.to_string()).unwrap();completed.render(200).unwrap();assert!(completed.game.has_flag("FLAG_STUDIO_PREVIEW_DONE"));assert!(!completed.game.script_lock);assert!(completed.game.script_run.is_none());
  value["inputs"]=serde_json::json!([]);value["flags"]=serde_json::json!({"FLAG_STUDIO_PREVIEW_DONE":true});let mut returning=ScenePreview::new(&value.to_string()).unwrap();returning.render(90).unwrap();assert_eq!(returning.game.var_value("VAR_STUDIO_PREVIEW_COUNT"),2);assert_eq!(published_text(&returning.game).unwrap(),"WELCOME BACK!");
  assert!(firered_data::text_lines::line("DraftHello").is_none());let fresh=FireRedGame::new("PalletTown").unwrap();assert!(!fresh.has_flag("FLAG_STUDIO_PREVIEW_DONE"));
  let mut recursive=value.clone();recursive["draft"]["branches"]["Quest"]=serde_json::json!([["call",["Quest"]],["return",[]]]);match ScenePreview::new(&recursive.to_string()){Err(e)=>assert!(e.contains("调用深度")),Ok(mut scene)=>assert!(scene.render(100).unwrap_err().contains("调用深度"))};
  value["draft"]["branches"]["Quest"]=serde_json::json!([["call",["Missing"]]]);assert!(ScenePreview::new(&value.to_string()).is_err());value["variables"]=serde_json::json!({"NotAVariable":2});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_boolean_branches_match_runtime_constants(){
  for (constant,number) in [("TRUE",1),("FALSE",0)] {
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["draft"]=serde_json::json!({"entry":"Start","branches":{
    "Start":[["setvar",["VAR_RESULT",number.to_string()]],["goto_if_eq",["VAR_RESULT",constant,"Matched"]],["end",[]]],
    "Matched":[["setflag",["FLAG_STUDIO_BOOLEAN_MATCH"]],["end",[]]]}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(60).unwrap();
   assert!(scene.game.has_flag("FLAG_STUDIO_BOOLEAN_MATCH"));
   value["draft"]["branches"]["Start"][0][1][1]=serde_json::json!((1-number).to_string());
   let mut other=ScenePreview::new(&value.to_string()).unwrap();other.render(60).unwrap();
   assert!(!other.game.has_flag("FLAG_STUDIO_BOOLEAN_MATCH"));
   value["draft"]["branches"]["Start"][1][1][1]=serde_json::json!("NOT_A_BOOLEAN");
   assert!(ScenePreview::new(&value.to_string()).is_err());
  }
 }
 #[test]fn draft_rewards_use_standard_messages_capacity_and_return_values(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["bag"]=serde_json::json!({"POTION":3});
  value["draft"]=serde_json::json!({"statements":[["lockall",[]],["giveitem",["ITEM_POTION","2"]],["goto_if_eq",["VAR_RESULT","FALSE","Full"]],["setflag",["FLAG_STUDIO_REWARDED"]],["releaseall",[]],["end",[]]]});
  let rows=value["draft"]["statements"].take();value["draft"]=serde_json::json!({"entry":"Quest","branches":{"Quest":rows,"Full":[["releaseall",[]],["end",[]]]}});
  value["inputs"]=serde_json::json!((100..1800).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.render(90).unwrap();assert!(scene.game.debug_dialogue_open());scene.render(1800).unwrap();
  assert_eq!(scene.game.bag.count("POTION"),5);assert!(scene.game.has_flag("FLAG_STUDIO_REWARDED"));assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);
  value["bag"]=serde_json::json!({"POTION":999});
  let mut full=ScenePreview::new(&value.to_string()).unwrap();full.render(1800).unwrap();assert_eq!(full.game.bag.count("POTION"),999);assert!(!full.game.has_flag("FLAG_STUDIO_REWARDED"));assert_eq!(full.game.var_value("VAR_RESULT"),0);assert!(full.game.script_run.is_none());
  value["bag"]=serde_json::json!({"Missing":1});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn owned_item_effects_apply_real_field_medicine_and_remain_isolated(){
  let records:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/items.json")).unwrap();
  let mut item=records.as_array().unwrap().iter().find(|r|r["name"]=="POTION").unwrap().clone();
  item["name"]=serde_json::json!("STUDIO_DRAFT_TONIC");item["display"]=serde_json::json!("DRAFT TONIC");
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["bag"]=serde_json::json!({"STUDIO_DRAFT_TONIC":3});value["party"]=serde_json::json!([{"species":"CHARMANDER","level":50,"moves":["EMBER"]}]);
  value["draft"]=serde_json::json!({"items":[item],"item_effects":{"STUDIO_DRAFT_TONIC":{"kind":"heal","amount":77,"full":false,"cure_all":true}},"statements":[["end",[]]]});
  value["draft"]["item_assets"]=serde_json::json!({"authoritative_items":["STUDIO_DRAFT_TONIC"],"tilesets":[{"palette":vec!["#13a75b";16],"sprites":[{"width":24,"height":24,"frames":[vec![1;576]],"resource":{"kind":"item_icon","target":"STUDIO_DRAFT_TONIC"}}]}]});
  value["party"][0]["held_item"]=serde_json::json!("STUDIO_DRAFT_TONIC");
  value["draft"]["held_items"]=serde_json::json!({"STUDIO_DRAFT_TONIC":{"display":"DRAFT TONIC","consume":true,"rules":[{"kind":"after_hit_heal","hp_at_most":50,"percent":25}]}});
  let mut invalid=value.clone();invalid["party"][0]["held_item"]=serde_json::json!("MISSING");assert!(ScenePreview::new(&invalid.to_string()).is_err());
  invalid=value.clone();invalid["draft"]["held_items"]=serde_json::json!({"MISSING":{"display":"MISSING","consume":false,"rules":[]}});assert!(ScenePreview::new(&invalid.to_string()).is_err());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.party[0].held_item.as_deref(),Some("STUDIO_DRAFT_TONIC"));assert!(scene.game.party[0].preview_held_items.contains_key("STUDIO_DRAFT_TONIC"));assert_eq!(scene.game.items.icon("STUDIO_DRAFT_TONIC").unwrap().pixel(0,0),Some([19,167,91,255]));assert_eq!(scene.game.pokedex.items().icon("STUDIO_DRAFT_TONIC").unwrap().pixel(0,0),Some([19,167,91,255]));scene.game.party[0].hp=1;scene.game.party[0].status=Some(firered_data::battle::StatusCondition::Poison);
  let message=scene.game.use_bag_item_on_mon("STUDIO_DRAFT_TONIC",0);assert!(message.contains("77"));assert_eq!(scene.game.party[0].hp,78);assert!(scene.game.party[0].status.is_none());assert_eq!(scene.game.bag.count("STUDIO_DRAFT_TONIC"),2);
  scene.game.party[0].hp=0;scene.game.use_bag_item_on_mon("STUDIO_DRAFT_TONIC",0);assert_eq!(scene.game.party[0].hp,0);assert_eq!(scene.game.bag.count("STUDIO_DRAFT_TONIC"),2);
  value["draft"]["item_effects"]["STUDIO_DRAFT_TONIC"]["amount"]=serde_json::json!(5);
  let mut other=ScenePreview::new(&value.to_string()).unwrap();other.game.party[0].hp=1;other.game.use_bag_item_on_mon("STUDIO_DRAFT_TONIC",0);assert_eq!(other.game.party[0].hp,6);
  scene.game.party[0].hp=1;scene.game.use_bag_item_on_mon("STUDIO_DRAFT_TONIC",0);assert_eq!(scene.game.party[0].hp,78);
  assert!(firered_data::studio_items::effect("STUDIO_DRAFT_TONIC").is_none());assert!(firered_data::Pokedex::shared().item_effect("STUDIO_DRAFT_TONIC").is_none());
  value["draft"]["item_effects"]["STUDIO_DRAFT_TONIC"]=serde_json::json!({"kind":"vitamin","stat":6});assert!(ScenePreview::new(&value.to_string()).is_err());
  value["draft"]["item_effects"]=serde_json::json!({"MISSING":{"kind":"none"}});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_items_drive_standard_rewards_names_and_owned_capacity(){
  let rows:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/items.json")).unwrap();
  let mut item=rows.as_array().unwrap().iter().find(|r|r["name"]=="POTION").unwrap().clone();
  item["name"]=serde_json::json!("STUDIO_DRAFT_TONIC");item["display"]=serde_json::json!("DRAFT TONIC");item["heal"]=serde_json::json!(77);
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["bag"]=serde_json::json!({"STUDIO_DRAFT_TONIC":3});
  value["draft"]=serde_json::json!({"items":[item],"statements":[["giveitem",["ITEM_STUDIO_DRAFT_TONIC","2"]],["setflag",["FLAG_DRAFT_ITEM_DONE"]],["end",[]]]});
  value["inputs"]=serde_json::json!((100..1800).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  scene.render(90).unwrap();
  assert!(published_text(&scene.game).is_some_and(|text|text.contains("DRAFT TONIC")));
  let bytes=scene.render(1800).unwrap();let state:serde_json::Value=serde_json::from_slice(&bytes[240*160*4..]).unwrap();
  assert_eq!(state["bag"]["STUDIO_DRAFT_TONIC"],5);assert!(scene.game.has_flag("FLAG_DRAFT_ITEM_DONE"));
  assert_eq!(scene.game.items.get("STUDIO_DRAFT_TONIC").unwrap().heal,Some(77));
  let id=item_id_of(&scene.game.items,"STUDIO_DRAFT_TONIC");assert!(id>0);assert_eq!(scene.game.item_token(&id.to_string()),"STUDIO_DRAFT_TONIC");
  assert!(firered_data::ItemDb::shared().get("STUDIO_DRAFT_TONIC").is_none());
  // Standard obtain-item checks the actual draft pocket, not the native catalog.
  let native=firered_data::ItemDb::shared();
  value["bag"]=serde_json::json!(native.iter().filter(|i|!i.studio_retired&&i.pocket.as_deref()==Some("POKE_BALLS")).take(firered_data::items::BAG_POKEBALLS_COUNT).map(|i|(i.name.clone(),1)).collect::<std::collections::BTreeMap<_,_>>());
  let mut extra=rows.as_array().unwrap().iter().find(|r|r["name"]=="POKE_BALL").unwrap().clone();extra["name"]=serde_json::json!("STUDIO_EXTRA_BALL");
  value["draft"]["items"].as_array_mut().unwrap().push(extra);value["bag"]["STUDIO_EXTRA_BALL"]=serde_json::json!(1);
  assert_eq!(value["bag"].as_object().unwrap().len(),firered_data::items::BAG_POKEBALLS_COUNT);
  value["draft"]["items"][0]["pocket"]=serde_json::json!("POKE_BALLS");
  let mut full=ScenePreview::new(&value.to_string()).unwrap();full.render(1800).unwrap();assert_eq!(full.game.bag.count("STUDIO_DRAFT_TONIC"),0);assert_eq!(full.game.var_value("VAR_RESULT"),0);
  value["draft"]["items"][0]["pocket"]=serde_json::json!("INVALID");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_warps_continue_dialogue_and_return_across_built_maps(){
  for command in ["warp","warpsilent"]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["draft"]=serde_json::json!({"texts":{"Arrival":"ARRIVED!$"},"statements":[["lockall",[]],["delay",["30"]],[command,["MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE","4","7"]],["setflag",["FLAG_STUDIO_ARRIVED"]],["msgbox",["Arrival"]],[command,["MAP_PALLET_TOWN","8","8"]],["releaseall",[]],["end",[]]]});
   value["draft"]["music"]=serde_json::json!({"AUDIO_MAP_THEME":{"name":"Map Theme","kind":"bgm","rate":8000,"channels":1,"volume":77,"loop_start":0,"loop_end":800,"samples":vec![200;800]}});
   value["draft"]["map_music"]=serde_json::json!({"PalletTown":"AUDIO_MAP_THEME","LavenderTown_VolunteerPokemonHouse":"MUS_NONE"});
   let destination=FireRedGame::new("LavenderTown_VolunteerPokemonHouse").unwrap();let target=destination.npcs.iter().find(|n|!n.hidden&&!n.script.is_empty()).unwrap().script.clone();
   assert!(FireRedGame::new("PalletTown").unwrap().scene_object(&target).is_none());
   value["draft"]["movements"]=serde_json::json!({"ArrivalTurn":["face_right","step_end"]});
   value["draft"]["statements"].as_array_mut().unwrap().insert(3,serde_json::json!(["applymovement",[target,"ArrivalTurn"]]));
   value["draft"]["statements"].as_array_mut().unwrap().insert(4,serde_json::json!(["waitmovement",["0"]]));
   value["inputs"]=serde_json::json!([{"frame":180,"button":"A"},{"frame":240,"button":"A"}]);
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.sfx.current_bgm(),scene.game.sfx.music_id("AUDIO_MAP_THEME"));scene.game.script_run.as_mut().unwrap().owner=Some(0);
   let arrived=scene.render(120).unwrap();assert_eq!(scene.game.map.name(),"LavenderTown_VolunteerPokemonHouse");assert_eq!(scene.game.actor.tile(),(4,7));assert!(scene.game.has_flag("FLAG_STUDIO_ARRIVED"));assert!(scene.game.debug_dialogue_open());assert_eq!(scene.game.sfx.current_bgm(),firered_data::sfx::id_of("MUS_NONE"));assert!(scene.game.script_run.as_ref().unwrap().owner.is_none());assert_eq!(scene.game.npcs[scene.game.scene_object(&target).unwrap()].facing,Direction::Right);
   let mut replay=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(replay.render(120).unwrap(),arrived);
   scene.render(350).unwrap();assert_eq!(scene.game.sfx.current_bgm(),scene.game.sfx.music_id("AUDIO_MAP_THEME"));assert_eq!(scene.game.map.name(),"PalletTown");assert_eq!(scene.game.actor.tile(),(8,8));assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);
   for args in [serde_json::json!(["MAP_MISSING","4","7"]),serde_json::json!(["MAP_PALLET_TOWN","65535","7"]),serde_json::json!(["MAP_PALLET_TOWN","-1","7"]) ]{value["draft"]["statements"][2][1]=args;assert!(ScenePreview::new(&value.to_string()).is_err());}
  }
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  let blocked=GameMap::load("PalletTown").unwrap();let (x,y)=(0..blocked.map_height()).flat_map(|y|(0..blocked.map_width()).map(move |x|(x as i32,y as i32))).find(|&(x,y)|blocked.is_blocked(x,y)).unwrap();
  value["draft"]=serde_json::json!({"statements":[["warp",["MAP_PALLET_TOWN",&x.to_string(),&y.to_string()]] ]});
  assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("不可通行"));
  value["draft"]["statements"].as_array_mut().unwrap().insert(0,serde_json::json!(["delay",["30"]]));
  let mut later=ScenePreview::new(&value.to_string()).unwrap();assert!(later.render(60).unwrap_err().contains("不可通行"));assert!(later.render(later.frame()).unwrap_err().contains("不可通行"));
  value["draft"]=serde_json::json!({"statements":[["special",["SpawnCameraObject"]],["warp",["MAP_PALLET_TOWN","8","8"]]]});
  assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("恢复跟随镜头"));
 }
 #[test]fn draft_trainer_battle_plays_and_resumes_the_reward_branch(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER","SCRATCH"]}]);value["bag"]=serde_json::json!({});
  value["draft"]=serde_json::json!({"entry":"Quest","texts":{"Intro":"LET US BATTLE!$","Lost":"YOU WON!$"},"branches":{"Quest":[["trainerbattle_single",["TRAINER_BUG_CATCHER_RICK","Intro","Lost","Reward"]],["setflag",["FLAG_STUDIO_WRONG"]],["end",[]]],"Reward":[["additem",["ITEM_POTION","1"]],["setflag",["FLAG_STUDIO_BATTLE_REWARD"]],["releaseall",[]],["end",[]]]}});
  value["draft"]["music"]=serde_json::json!({"AUDIO_BATTLE_RETURN":{"name":"Return Theme","kind":"bgm","rate":8000,"channels":2,"volume":51,"loop_start":100,"loop_end":800,"samples":vec![200;1600]}});
  value["draft"]["map_music"]=serde_json::json!({"PalletTown":"AUDIO_BATTLE_RETURN"});
  value["inputs"]=serde_json::json!((120..6000).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert!(scene.game.battle.is_none(),"field introduction precedes battle admission");
  let (mut saw_intro,mut saw_battle)=(false,false);
  for frame in (0..=6000).step_by(30){
   scene.render(frame).unwrap();
   if let Some(text)=crate::game::tests::field082_registered_text(&scene.game){saw_intro|=text.contains("LET US BATTLE!");}
   if !saw_battle {if let Some(b)=&scene.game.battle {assert!(saw_intro);assert_eq!(b.trainer_defeat_text.as_deref(),Some("YOU WON!$"));saw_battle=true;}}
   if scene.game.has_flag("FLAG_STUDIO_BATTLE_REWARD"){break;}
  }
  assert!(saw_intro&&saw_battle);assert_eq!(scene.game.battle_outcome,1,"{:?}",scene.game.battle.as_ref().map(|b|(b.debug_phase(),b.player.hp,b.enemy.hp)));
  assert!(scene.game.defeated_trainers.contains(&"BUG_CATCHER_RICK".to_string()));assert!(scene.game.has_flag("FLAG_STUDIO_BATTLE_REWARD"));assert!(!scene.game.has_flag("FLAG_STUDIO_WRONG"));assert_eq!(scene.game.bag.count("POTION"),1);assert!(scene.game.script_run.is_none());
  assert_eq!(scene.game.sfx.current_bgm(),scene.game.sfx.music_id("AUDIO_BATTLE_RETURN"));
  let mut silent=value.clone();silent["draft"]["branches"]["Quest"]=serde_json::json!([["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["end",[]]]);
  let mut no_intro=ScenePreview::new(&silent.to_string()).unwrap();
  for frame in (0..=600).step_by(30){no_intro.render(frame).unwrap();assert!(!no_intro.game.debug_dialogue_open());if no_intro.game.battle.is_some(){break;}}
  assert_eq!(no_intro.game.battle.as_ref().expect("no-intro script admits the battle").trainer_defeat_text.as_deref(),Some("YOU WON!$"));
  let mut loss=value.clone();loss["party"]=serde_json::json!([{"species":"MAGIKARP","level":5,"moves":["SPLASH"]}]);
  let mut defeated=ScenePreview::new(&loss.to_string()).unwrap();
  // A fragile checkpoint reaches the actual loss/whiteout without waiting
  // through repeated SPLASH turns; battle admission still comes from Quest.
  defeated.game.party[0].hp=1;
  defeated.render(6000).unwrap();assert_eq!(defeated.game.battle_outcome,2);assert!(defeated.game.whiteouts>0);assert!(!defeated.game.has_flag("FLAG_STUDIO_BATTLE_REWARD"));assert!(!defeated.game.has_flag("FLAG_STUDIO_WRONG"));assert_eq!(defeated.game.bag.count("POTION"),0);
  let mut missing=value.clone();missing.as_object_mut().unwrap().remove("party");assert!(ScenePreview::new(&missing.to_string()).err().unwrap().contains("初始队伍"));
  value["party"][0]["species"]=serde_json::json!("MISSING");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn draft_variable_item_commands_reject_invalid_tokens() {
  for (cmd,args) in [("giveitem",vec!["VAR_BAD-ITEM"]),("giveitem",vec!["VAR_REWARD","0"]),("additem",vec!["VAR_REWARD","VAR_BAD-COUNT"]),("checkitemtype",vec!["ITEM_MISSING"]),("bufferstdstring",vec!["STR_VAR_1","STDSTRING_MISSING"]),("bufferitemnameplural",vec!["STR_VAR_9","VAR_REWARD","1"]),("setvar",vec!["VAR_REWARD","0x10000"]),("addobject",vec!["LOCALID_MISSING"])] {
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["draft"]=serde_json::json!({"statements":[[cmd,args],["end",[]]]});assert!(ScenePreview::new(&value.to_string()).is_err(),"{cmd}");
  }
 }
 #[test]fn selphy_preview_uses_interaction_facing_for_butler_approach() {
  const ENTRY:&str="FiveIsland_ResortGorgeous_House_EventScript_Selphy";
  for (x,y,facing,expected) in [(4,5,2,(3,5)),(4,3,1,(4,2)),(3,4,4,(3,3))] {
   let value=serde_json::json!({"map":"FiveIsland_ResortGorgeous_House","script":ENTRY,"x":x,"y":y,"owner":"LOCALID_RESORT_GORGEOUS_HOUSE_SELPHY","flags":{"FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY":false,"FLAG_HIDE_LOST_CAVE_SELPHY":true},"variables":{"VAR_MAP_SCENE_FIVE_ISLAND_LOST_CAVE_ROOM10":1,"VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS":2,"VAR_RESORT_GORGEOUS_REQUESTED_MON":25,"VAR_RESORT_GORGEOUS_REWARD":item_id_of(&firered_data::ItemDb::load(),"NUGGET")},"party":[{"species":"PIKACHU","level":20,"moves":["THUNDER_SHOCK"]}],"bag":{},"inputs":(30..5800).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>()});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.vars.get("VAR_FACING"),facing);
   // Keep native callback timing, but do not start another NPC conversation
   // with the remaining periodic presses after Selphy has finished.
   for frame in 1..=5800 {scene.render(frame).unwrap();if scene.pending_entry.is_none()&&scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&!scene.game.script_lock{break;}}
   let id=scene.game.scene_object("LOCALID_RESORT_GORGEOUS_HOUSE_BUTLER").unwrap();assert_eq!(scene.game.npcs[id].tile(),expected);assert!(!scene.game.script_lock);assert!(scene.game.movements.is_empty());assert_eq!(scene.game.bag.count("NUGGET"),1);
  }
 }
 #[test]fn deoxys_draft_rejects_invalid_field_effect_operands() {
  for (cmd,args) in [("setfieldeffectargument",vec!["8","1"]),("setfieldeffectargument",vec!["0","LOCALID_MISSING"]),("setfieldeffectargument",vec!["1","MAP_NUM(MAP_MISSING)"]),("setfieldeffectargument",vec!["2","MAP_GROUP(MAP_PALLET_TOWN"]),("waitfieldeffect",vec!["FLDEFF_MISSING"])] {
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["draft"]=serde_json::json!({"statements":[[cmd,args],["end",[]]]});
   assert!(ScenePreview::new(&value.to_string()).is_err(),"{cmd}");
  }
 }
 #[test]fn deoxys_original_script_can_be_rehearsed_as_editable_draft() {
  const ENTRY:&str="BirthIsland_Exterior_EventScript_Triangle";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  for stage in [0,10] {
   let value=serde_json::json!({"map":"BirthIsland_Exterior","script":ENTRY,"x":15,"y":13,"owner":"LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK","variables":{"VAR_DEOXYS_INTERACTION_NUM":stage},"party":[{"species":"PIKACHU","level":40,"moves":["THUNDER_SHOCK"]}],"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   let deoxys=scene.game.npcs.iter().find(|n|n.local_id.as_deref()==Some("LOCALID_BIRTH_ISLAND_DEOXYS")).unwrap();
   assert_eq!(deoxys.sprite_name,"deoxys_n");
   let sheet=scene.game.sprites.iter().find(|(n,_)|n=="deoxys_n").unwrap();assert_eq!(sheet.1.frame_size(),(32,32));
   for frame in 1..2400 {scene.render(frame).unwrap();if scene.game.battle.is_some()||scene.game.script_run.is_none(){break;}}
   if stage==0 {assert!(scene.game.script_run.is_none());assert_eq!(scene.game.vars.get("VAR_DEOXYS_INTERACTION_NUM"),1);}
   else {let b=scene.game.battle.as_ref().expect("draft starts legendary encounter");assert_eq!(b.enemy.species,"DEOXYS");assert_eq!(b.enemy.level,30);}
  }
 }
 #[test]fn native_photo_printer_draft_captures_and_charges_only_with_funds() {
  const ENTRY:&str="CeladonCity_GameCorner_EventScript_PhotoPrinter";
  let script=firered_data::object_scripts::get_trigger(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  for money in [49,100] {
   let value=serde_json::json!({"map":"CeladonCity_GameCorner","script":ENTRY,"x":16,"y":13,"party":[{"species":"PIKACHU","level":20,"moves":["THUNDER_SHOCK"]}],"inputs":(30..2400).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>(),"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.money=money;
   for frame in 1..2400 {scene.render(frame).unwrap();if scene.game.script_run.is_none()&&scene.game.dialogue.is_none(){break;}}
   assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);assert_eq!(scene.game.money,if money==49{49}else{50});
   assert_eq!(scene.game.trainer_card_photo.is_some(),money==100);assert!(scene.game.screen_fade.is_none());
  }
 }
 #[test]fn native_sticker_draft_releases_without_achievements() {
  const ENTRY:&str="FourIsland_House2_EventScript_StickerMan";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  let value=serde_json::json!({"map":"FourIsland_House2","script":ENTRY,"x":4,"y":5,"owner":"LOCALID_STICKER_MAN","inputs":(30..1800).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>(),"draft":{"entry":ENTRY,"branches":branches}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();for frame in 1..=1800 {scene.render(frame).unwrap();if scene.game.script_run.is_none()&&scene.game.dialogue.is_none(){break;}}
  assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);assert!(scene.game.has_flag("FLAG_MET_STICKER_MAN"));assert_eq!(scene.game.vars.get("VAR_HOF_BRAG_STATE"),0);
 }
 #[test]fn native_selphy_draft_runs_variable_reward_and_capacity_branches() {
  const ENTRY:&str="FiveIsland_ResortGorgeous_House_EventScript_Selphy";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  for full in [false,true] {
   let items=firered_data::ItemDb::load();let reward=item_id_of(&items,"NUGGET");
   let value=serde_json::json!({"map":"FiveIsland_ResortGorgeous_House","script":ENTRY,"x":4,"y":5,"owner":"LOCALID_RESORT_GORGEOUS_HOUSE_SELPHY","flags":{"FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY":false,"FLAG_HIDE_LOST_CAVE_SELPHY":true},"variables":{"VAR_MAP_SCENE_FIVE_ISLAND_LOST_CAVE_ROOM10":1,"VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS":2,"VAR_RESORT_GORGEOUS_REQUESTED_MON":25,"VAR_RESORT_GORGEOUS_REWARD":reward},"party":[{"species":"PIKACHU","level":20,"moves":["THUNDER_SHOCK"]}],"bag":if full{serde_json::json!({"NUGGET":999})}else{serde_json::json!({})},"inputs":(30..5800).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>(),"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert_eq!(scene.game.script_run.as_ref().unwrap().label,DRAFT_LABEL);
   for frame in 1..=5800 {scene.render(frame).unwrap();if scene.pending_entry.is_none()&&scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&!scene.game.script_lock{break;}}
   assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);assert!(scene.game.has_flag("FLAG_TEMP_2"));assert_eq!(scene.game.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"),0);assert_eq!(scene.game.bag.count("NUGGET"),if full{999}else{1});
  }
 }
 #[test]fn resort_gorgeous_sampler_runs_in_draft_without_granting_rewards() {
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["inputs"]=serde_json::json!([{"frame":30,"button":"A"}]);
  value["draft"]=serde_json::json!({"statements":[["waitbuttonpress",[]],["special",["SampleResortGorgeousMonAndReward"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.dex_seen=vec!["PIKACHU".into()];let bag=scene.game.bag.slots.clone();
  scene.render(60).unwrap();assert!(scene.game.script_run.is_none());assert_eq!(scene.game.script_strings[0],"PIKACHU");assert_eq!(scene.game.bag.slots,bag);
 }
 #[test]fn relearner_native_draft_and_multichoice_validation() {
  const ENTRY:&str="TwoIsland_House_EventScript_MoveManiac";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  let value=serde_json::json!({"map":"TwoIsland_House","script":ENTRY,"x":7,"y":6,"party":[{"species":"CHARMANDER","level":20,"moves":["GROWL"]}],"bag":{},"inputs":[],"draft":{"entry":ENTRY,"branches":branches}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let party_before=scene.game.party.clone();let bag_before=scene.game.bag.slots.clone();
  let mut release=false;let mut saw_mushroom_refusal=false;
  for _ in 0..3000 {
   saw_mushroom_refusal|=published_text(&scene.game).is_some_and(|text|text.contains("MUSHROOM"));
   if scene.game.script_run.is_none(){break;}
   let due=crate::game::tests::field029_text_ack_due(&scene.game)
    ||crate::game::tests::field082_choice_ready(&scene.game);
   if !release&&due {scene.config.inputs.push(Press{frame:scene.frame,button:"A".into()});release=true;}
   else {release=false;}
   scene.render(scene.frame+1).unwrap();
  }
  assert!(saw_mushroom_refusal,"the original no-payment message must actually publish");
  assert!(scene.game.script_run.is_none(),"real relearner closure: {}",scene.game.debug_server_state());
  // Remain in the ordinary field through the old observation budget without
  // starting another conversation. All progress above used preview inputs.
  scene.render(3000).unwrap();assert!(scene.game.script_run.is_none());
  assert!(!scene.game.script_lock);assert_eq!(scene.game.party,party_before);assert_eq!(scene.game.bag.slots,bag_before);assert_eq!(scene.game.party[0].moves.len(),1);
  for args in [vec!["0","0","MULTICHOICE_MISSING","TRUE"],vec!["30","0","MULTICHOICE_MUSHROOMS","TRUE"],vec!["0","20","MULTICHOICE_MUSHROOMS","TRUE"],vec!["0","0","MULTICHOICE_MUSHROOMS","MAYBE"],vec!["0"]] {
   let mut bad:serde_json::Value=serde_json::from_str(&config()).unwrap();bad["draft"]=serde_json::json!({"statements":[["multichoice",args],["end",[]]]});assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("multichoice"));
  }
 }
 #[test]fn native_relearner_draft_rejects_eggs_and_exhausted_moves_without_payment() {
  const ENTRY:&str="TwoIsland_House_EventScript_MoveManiac";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  fn press(scene:&mut ScenePreview,key:&str){let frame=scene.frame+1;scene.config.inputs.push(Press{frame,button:key.into()});scene.render(frame+2).unwrap();}
  for egg in [true,false] {
   let value=serde_json::json!({"map":"TwoIsland_House","script":ENTRY,"x":7,"y":6,"party":[{"species":"MAGIKARP","level":5,"moves":["SPLASH"]}],"bag":{"BIG_MUSHROOM":1},"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.party[0].is_egg=egg;
   let before=scene.game.party[0].moves.clone();let mut selections=0;
   for _ in 0..160 {
    scene.render(scene.frame+30).unwrap();
    if scene.game.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Party) {
     scene.render(scene.frame+30).unwrap();selections+=1;press(&mut scene,if selections==1{"A"}else{"B"});
    }else{press(&mut scene,"A");}
    if scene.game.script_run.is_none()&&scene.game.dialogue.is_none(){break;}
   }
   assert_eq!(selections,2,"rejection must return to party selection, egg={egg}");
   assert_eq!(scene.game.vars.get("VAR_RESULT"),if egg{1}else{0});
   assert_eq!(scene.game.party[0].moves,before);assert_eq!(scene.game.party[0].is_egg,egg);
   assert!(scene.game.script_run.is_none());assert!(!scene.game.script_lock);
   assert_eq!(scene.game.bag.count("BIG_MUSHROOM"),1);
  }
 }
 #[test]fn native_relearner_draft_replaces_only_selected_slot_and_charges_after_success() {
  const ENTRY:&str="TwoIsland_House_EventScript_MoveManiac";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  fn press(scene:&mut ScenePreview,key:&str){let frame=scene.frame+1;scene.config.inputs.push(Press{frame,button:key.into()});scene.render(frame+2).unwrap();}
  for cancel in [true,false] {
   let value=serde_json::json!({"map":"TwoIsland_House","script":ENTRY,"x":7,"y":6,"party":[{"species":"CHARMANDER","level":20,"moves":["GROWL","EMBER","SMOKESCREEN","METAL_CLAW"]}],"bag":{"BIG_MUSHROOM":1},"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();let before=scene.game.party[0].moves.clone();
   let mut saw_actual_relearner_window=false;
   for _ in 0..150 {
    scene.render(scene.frame+30).unwrap();
    if scene.game.debug_server_state()["move_relearner_native"]["scene"]=="Menu" {
     let first_handoff=!saw_actual_relearner_window;
     saw_actual_relearner_window=true;
     let field=scene.game.native_field_message.debug();
     assert_eq!(field["box_type"],0,"menu handoff does not replace a running field printer");
     assert!(field["printer"].is_null()&&field["frame_cpu"].is_null()&&field["frame_visible"].is_null(),
       "the actual relearner window owner retired the old field resources: {field}");
     assert!(!scene.game.native_field_tasks.pool.slots.iter().any(|task|task.active&&matches!(task.function,
       crate::field_tasks::Function::DrawFieldMessage|crate::field_tasks::Function::FieldYesNo)));
     if first_handoff {
      assert!(scene.game.dialogue.is_none(),"the actual list entry retired the previous display");
     }
     assert!(scene.game.dialogue.is_none(),
       "the original callback owns printing without a secondary Dialogue");
     assert!(scene.game.script_gaps.is_empty(),"canonical serialized menu handoff must not fault");
    }
    if scene.game.menu.as_ref().is_some_and(|m|m.move_select.is_some()){break;}
    press(&mut scene,"A");
   }
   assert!(saw_actual_relearner_window,"the real story opened the move relearner list");
   assert!(scene.game.menu.as_ref().is_some_and(|m|m.move_select.is_some()),"replacement picker must open");
   assert_eq!(scene.game.party[0].moves,before);assert_eq!(scene.game.bag.count("BIG_MUSHROOM"),1);
   scene.render(scene.frame+60).unwrap();
   if cancel{press(&mut scene,"B");}else{press(&mut scene,"Down");press(&mut scene,"Down");press(&mut scene,"A");}
   let mut observed_learning=false;
   for _ in 0..160 {
    assert!(scene.frame<5800,"cancel={cancel}, menu={:?}, dialogue={}, pending={}",scene.game.menu.as_ref().map(|m|m.state),scene.game.dialogue.is_some(),scene.game.pending_choice.is_some());
    scene.render(scene.frame+30).unwrap();
    if !cancel&&!observed_learning&&scene.game.party[0].moves!=before {observed_learning=true;assert_eq!(scene.game.bag.count("BIG_MUSHROOM"),1);}
    if scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&scene.game.menu.is_none(){break;}
    let state=scene.game.debug_server_state()["move_relearner_native"].clone();
    let cancel_list=state["scene"]=="Menu"&&state["stage"]==4&&state["ready"]==true;
    let cancel_party=scene.game.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Party);
    if cancel&&(cancel_list||cancel_party){scene.render(scene.frame+30).unwrap();press(&mut scene,"B");}else{press(&mut scene,"A");}
   }
   assert!(scene.game.script_run.is_none());assert!(scene.game.menu.is_none());assert!(!scene.game.script_lock);
   assert_eq!(scene.game.bag.count("BIG_MUSHROOM"),if cancel{1}else{0});
   if cancel{assert_eq!(scene.game.party[0].moves,before);}else{assert!(observed_learning);assert_eq!(scene.game.party[0].moves[2].0,"SCRATCH");for i in [0,1,3]{assert_eq!(scene.game.party[0].moves[i],before[i]);}}
  }
 }
 #[test]fn native_cape_draft_preserves_moves_on_cancel_and_replaces_selected_slot() {
  const ENTRY:&str="TwoIsland_CapeBrink_House_EventScript_StarterTutor";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  fn press(scene:&mut ScenePreview,key:&str){let frame=scene.frame+1;scene.config.inputs.push(Press{frame,button:key.into()});scene.render(frame+2).unwrap();}
  for cancel in [true,false] {
   let value=serde_json::json!({"map":"TwoIsland_CapeBrink_House","script":ENTRY,"x":4,"y":5,"owner":"LOCALID_CAPE_BRINK_TUTOR","party":[{"species":"CHARIZARD","level":50,"friendship":255,"moves":["FLAMETHROWER","GROWL","SCRATCH","SMOKESCREEN"]}],"draft":{"entry":ENTRY,"branches":branches}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();let before=scene.game.party[0].moves.clone();
   for _ in 0..120{scene.render(scene.frame+25).unwrap();if scene.game.menu.as_ref().is_some_and(|m|m.move_select.is_some()){break;}press(&mut scene,"A");}
   assert!(scene.game.menu.as_ref().is_some_and(|m|m.move_select.is_some()));assert_eq!(scene.game.party[0].moves,before);assert!(!scene.game.has_flag("FLAG_TUTOR_BLAST_BURN"));
   scene.render(scene.frame+60).unwrap();
   if cancel{press(&mut scene,"B");}else{press(&mut scene,"Down");press(&mut scene,"Down");press(&mut scene,"A");}
   for _ in 0..100{scene.render(scene.frame+25).unwrap();if scene.game.script_run.is_none()&&scene.game.dialogue.is_none()&&scene.game.menu.is_none(){break;}press(&mut scene,"A");}
   assert!(scene.game.script_run.is_none());assert!(scene.game.menu.is_none());assert!(!scene.game.script_lock);
   assert_eq!(scene.game.has_flag("FLAG_TUTOR_BLAST_BURN"),!cancel);
   // The native tutor presents its result through its own text task; the
   // completion flag and exact move replacement below are the saved result.
   if cancel{assert_eq!(scene.game.party[0].moves,before);}else{assert_eq!(scene.game.party[0].moves[2].0,"BLAST_BURN");for i in [0,1,3]{assert_eq!(scene.game.party[0].moves[i],before[i]);}}
  }
 }
 #[test]fn initialization_battle_uses_preview_party_and_resumes_after_field_callbacks(){
  let map=GameMap::load("PalletTown").unwrap();let w=map.map_width();let h=map.map_height();
  let blocks=(0..h).flat_map(|y|(0..w).map(move|x|(x,y))).map(|(x,y)|map.block_at(x as i32,y as i32)).collect::<Vec<_>>();
  for lose in [false,true]{
   let species=if lose{"GYARADOS"}else{"PIDGEY"};let level=if lose{"50"}else{"5"};
   let value=serde_json::json!({"map":"PalletTown","script":"Studio_Entry","x":8,"y":8,
    "bag":{"POTION":2},"party":if lose{serde_json::json!([{"species":"MAGIKARP","level":1,"moves":["SPLASH"]}])}else{serde_json::json!([{"species":"CHARMANDER","level":35,"moves":["EMBER"]}])},
    "draft":{"entry":"Studio_Entry","branches":{
     "Studio_Entry":[["end",[]]],
     "Studio_LoadBattle":[["lockall",[]],["removeitem",["ITEM_POTION","1"]],["setwildbattle",[format!("SPECIES_{species}"),level.to_string(),"ITEM_NONE"]],["dowildbattle",[]],["copyvar",["VAR_STUDIO_BATTLE_SAW","VAR_STUDIO_PHASE"]],["setflag",["FLAG_STUDIO_BATTLE_RETURN"]],["releaseall",[]],["end",[]]],
     "Studio_Resume":[["delay",["5"]],["setvar",["VAR_STUDIO_PHASE","1"]],["end",[]]],
     "Studio_Return":[["delay",["5"]],["setvar",["VAR_STUDIO_PHASE","2"]],["end",[]]]
    },"layouts":{"PalletTown":{"width":w,"height":h,"blocks":blocks,"settings":{
     "callbacks":{"on_transition":null,"on_load":"Studio_LoadBattle","on_resume":"Studio_Resume","on_return_to_field":"Studio_Return"},
     "map_type":"MAP_TYPE_TOWN","battle_scene":"MAP_BATTLE_SCENE_NORMAL","music":"MUS_NONE","default_music":"MUS_NONE","allow_running":true,"allow_cycling":false,"weather":0,"battle_weather":"none"
    }}}}});
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   for _ in 0..120{if scene.game.battle.is_some(){break;}scene.render(scene.frame+1).unwrap();}
   assert!(scene.game.battle.is_some(),"initialization must launch the battle with the configured party");
   assert_eq!(scene.game.bag.count("POTION"),1,"initialization sees and updates the seeded inventory");
   assert_eq!(scene.game.battle.as_ref().unwrap().player.species,if lose{"MAGIKARP"}else{"CHARMANDER"});
   let mut recovered=false;
   while scene.frame<5800{
    if scene.frame%30==0{scene.config.inputs.push(Press{frame:scene.frame,button:"A".into()});}
    scene.render(scene.frame+1).unwrap();
    if (if lose{scene.game.whiteouts>0&&scene.game.whiteout_text.is_none()&&scene.game.whiteout_blackout.is_none()}else{scene.game.has_flag("FLAG_STUDIO_BATTLE_RETURN")})&&scene.game.exploration_menu_available(){recovered=true;break;}
   }
   assert!(recovered,"battle callback must return field control, lose={lose}");
   assert!(scene.game.field_callback_continuation.is_none());assert!(scene.game.map_warp_continuations.is_empty());
   if lose{assert!(!scene.game.has_flag("FLAG_STUDIO_BATTLE_RETURN"));}else{assert_eq!(scene.game.battle_outcome,1);assert_eq!(scene.game.var_value("VAR_STUDIO_BATTLE_SAW"),2);}
  }
 }
 #[test]fn native_lugia_draft_waits_for_intro_and_handles_player_loss() {
  const ENTRY:&str="NavelRock_Base_EventScript_Lugia";
  let script=firered_data::object_scripts::get(ENTRY).unwrap();
  let branches:std::collections::BTreeMap<String,Vec<(String,Vec<String>)>>=script.stmts.iter().map(|(label,rows)|((*label).into(),rows.iter().map(|r|(r.cmd.into(),r.args.iter().map(|a|(*a).into()).collect())).collect())).collect();
  let inputs:Vec<_>=(30..5900).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect();
  let value=serde_json::json!({"map":"NavelRock_Base","script":ENTRY,"x":10,"y":16,"owner":"LOCALID_NAVEL_ROCK_LUGIA","inputs":inputs,"party":[{"species":"MAGIKARP","level":1,"moves":["SPLASH"]}],"draft":{"entry":ENTRY,"branches":branches}});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  scene.render(60).unwrap();assert!(scene.game.battle.is_none());assert!(scene.game.script_run.is_some());
  // Stop when recovery returns control. Blind A presses until frame 5900
  // can start a fresh conversation with Mom and legitimately lock the field.
  while scene.frame<5900 {
   scene.render(scene.frame+1).unwrap();
   if scene.game.whiteouts>0 && scene.game.whiteout_text.is_none() && scene.game.whiteout_blackout.is_none()
      && scene.game.exploration_menu_available(){break;}
  }
  assert!(scene.game.whiteouts>0);assert!(!scene.game.has_flag("FLAG_FOUGHT_LUGIA"));assert!(!scene.game.has_flag("FLAG_LUGIA_FLEW_AWAY"));
  assert!(scene.game.field_callback_continuation.is_none());assert!(scene.game.exploration_menu_available(),"recovery must release the field before the frame budget");
  scene.config.inputs.clear();
  let before=scene.game.actor.tile();
  let (button,target)=[("Down",(before.0,before.1+1)),("Left",(before.0-1,before.1)),("Right",(before.0+1,before.1)),("Up",(before.0,before.1-1))].into_iter()
   .find(|(_,target)|!scene.game.map.is_blocked(target.0,target.1)&&!scene.game.npcs.iter().any(|npc|npc.tile()==*target)).expect("recovery tile has an open neighboring floor");
  // Hold through the native turn-in-place beat, then release after a step begins.
  for _ in 0..32 {
   scene.config.inputs.push(Press{frame:scene.frame,button:button.into()});
   scene.render(scene.frame+1).unwrap();
   if scene.game.actor.is_moving(){break;}
  }
  scene.render(scene.frame+24).unwrap();
  assert_eq!(scene.game.actor.tile(),target,"actual movement after recovery");

  let mut invalid=value;invalid["party"]=serde_json::json!([]);assert!(ScenePreview::new(&invalid.to_string()).err().unwrap().contains("初始队伍"));
 }
 #[test]fn wild_draft_run_capture_and_loss_use_actual_input_and_correct_continuations(){
  fn press(scene:&mut ScenePreview,key:&str){let frame=scene.frame;scene.config.inputs.push(Press{frame,button:key.into()});scene.render(frame+2).unwrap();}
  for (outcome,event,reset) in [(4u16,false,false),(7,false,false),(2,false,false),(7,true,false),(7,true,true)]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["party"]=if outcome==2{serde_json::json!([{"species":"MAGIKARP","level":5,"moves":["SPLASH"]}])}else{serde_json::json!([{"species":"CHARMANDER","level":35,"moves":["GROWL"]}])};
   value["bag"]=serde_json::json!({"MASTER_BALL":1});
   let species=if outcome==2{"GYARADOS"}else{"PIDGEY"};let level=if outcome==2{"50"}else{"5"};
   value["draft"]=serde_json::json!({"statements":[["setwildbattle",[format!("SPECIES_{species}"),level.to_string(),"ITEM_LEFTOVERS"]],["dowildbattle",[]],["specialvar",["VAR_STUDIO_WILD_END","GetBattleOutcome"]],["setflag",["FLAG_STUDIO_WILD_RETURN"]],["end",[]]]});
   if event { value["draft"]["statements"][0][0]=serde_json::json!("seteventmon"); }
   if reset { value["draft"]["statements"].as_array_mut().unwrap().insert(1,serde_json::json!(["setwildbattle",["SPECIES_PIDGEY","5","ITEM_LEFTOVERS"]])); }
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   for _ in 0..80{scene.render(scene.frame+24).unwrap();if scene.game.battle.as_ref().is_some_and(|b|b.debug_phase()=="menu"){break;}press(&mut scene,"A");}
   assert_eq!(scene.game.battle.as_ref().unwrap().debug_phase(),"menu");assert!(!scene.game.has_flag("FLAG_STUDIO_WILD_RETURN"));
   if outcome==4{press(&mut scene,"Right");press(&mut scene,"Down");press(&mut scene,"A");}
   if outcome==7{press(&mut scene,"Right");press(&mut scene,"A");assert_eq!(scene.game.battle.as_ref().unwrap().debug_phase(),"bag");press(&mut scene,"Right");press(&mut scene,"A");press(&mut scene,"A");}
   for _ in 0..180{scene.render(scene.frame+24).unwrap();if scene.game.has_flag("FLAG_STUDIO_WILD_RETURN")||scene.game.whiteouts>0{break;}press(&mut scene,if outcome==7{"B"}else{"A"});}
   assert_eq!(scene.game.battle_outcome as u16,outcome,"expected {outcome}, phase {:?}",scene.game.battle.as_ref().map(|b|b.debug_phase()));
   if outcome==2{assert!(scene.game.whiteouts>0);assert!(!scene.game.has_flag("FLAG_STUDIO_WILD_RETURN"));}
   else{assert_eq!(scene.game.var_value("VAR_STUDIO_WILD_END"),outcome);assert!(scene.game.has_flag("FLAG_STUDIO_WILD_RETURN"));}
   // Scripted wild and seteventmon battles still run SetWildMonHeldItem.
   // PIDGEY's equal NONE slots replace the scripted LEFTOVERS at initialization.
   if outcome==7{let caught=scene.game.party.iter().find(|m|m.species=="PIDGEY").unwrap();assert!(caught.held_item.is_none());assert_eq!(caught.capture_ball,"MASTER_BALL");assert_eq!(caught.modern_fateful_encounter,event&&!reset);
    let encoded=serde_json::to_value(caught).unwrap();
    let restored:Mon=serde_json::from_value(encoded.clone()).unwrap();assert_eq!(restored.modern_fateful_encounter,event&&!reset);
    let mut legacy=encoded;legacy.as_object_mut().unwrap().remove("modern_fateful_encounter");let legacy:Mon=serde_json::from_value(legacy).unwrap();assert!(!legacy.modern_fateful_encounter);assert_eq!(scene.game.bag.count("MASTER_BALL"),0);
    if event {assert_eq!(scene.game.var_value("VAR_0x8004"),scene.game.pokedex.national_no("PIDGEY").unwrap() as u16);assert_eq!(scene.game.var_value("VAR_0x8005"),5);assert!(scene.game.var_value("VAR_0x8006")>0);}
    let saved=firered_data::SaveState::from_json(&scene.game.to_save().to_json()).unwrap();scene.game.load_save(&saved);
    assert_eq!(scene.game.party.iter().find(|m|m.species=="PIDGEY").unwrap().modern_fateful_encounter,event&&!reset);
   }
  }
 }
 #[test]fn wild_draft_species_held_item_and_outcome_follow_real_battle(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":35,"moves":["EMBER"]}]);
  let mut species=pokemon_record("STUDIO_WILD_PREVIEW_MON","PIDGEY");species["learnset"]=serde_json::json!([[1,"TACKLE"]]);
  value["draft"]=serde_json::json!({"pokemon":[species],"statements":[["setwildbattle",["SPECIES_STUDIO_WILD_PREVIEW_MON","5","ITEM_LEFTOVERS"]],["dowildbattle",[]],["specialvar",["VAR_STUDIO_WILD_OUTCOME","GetBattleOutcome"]],["setflag",["FLAG_STUDIO_WILD_DONE"]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..6000).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let mut entered=false;
  // The authored PIDGEY clone inherits NONE/NONE; the original initialization
  // consumes its draw and clears the scripted item before the opening reads it.
  for frame in (30..6000).step_by(30){scene.render(frame).unwrap();if let Some(b)=&scene.game.battle{if !entered{assert_eq!(b.enemy.species,"STUDIO_WILD_PREVIEW_MON");assert_eq!(b.enemy.level,5);assert!(b.enemy.held_item.is_none());entered=true;}}if scene.game.has_flag("FLAG_STUDIO_WILD_DONE"){break;}}
  assert!(entered);assert!(scene.game.has_flag("FLAG_STUDIO_WILD_DONE"));assert_eq!(scene.game.var_value("VAR_STUDIO_WILD_OUTCOME"),1);
  assert!(scene.game.prepared_enemy_mon.is_none());
  let mut missing=value.clone();missing["draft"]["statements"]=serde_json::json!([["dowildbattle",[]],["end",[]]]);assert!(ScenePreview::new(&missing.to_string()).err().unwrap().contains("setwildbattle"));
  let mut empty=value.clone();empty.as_object_mut().unwrap().remove("party");assert!(ScenePreview::new(&empty.to_string()).err().unwrap().contains("可战斗"));
  let mut symbolic=value.clone();symbolic["draft"].as_object_mut().unwrap().remove("statements");symbolic["draft"]["entry"]=serde_json::json!("Start");symbolic["draft"]["branches"]=serde_json::json!({"Start":[["setwildbattle",["SPECIES_STUDIO_WILD_PREVIEW_MON","5"]],["dowildbattle",[]],["specialvar",["VAR_RESULT","GetBattleOutcome"]],["goto_if_eq",["VAR_RESULT","B_OUTCOME_WON","Won"]],["end",[]]],"Won":[["setflag",["FLAG_STUDIO_WILD_DONE"]],["end",[]]]});
  let mut symbolic_scene=ScenePreview::new(&symbolic.to_string()).unwrap();for frame in (30..6000).step_by(30){symbolic_scene.render(frame).unwrap();if symbolic_scene.game.has_flag("FLAG_STUDIO_WILD_DONE"){break;}}assert!(symbolic_scene.game.has_flag("FLAG_STUDIO_WILD_DONE"));
  for args in [serde_json::json!(["SPECIES_MISSING","5"]),serde_json::json!(["SPECIES_PIDGEY","0"]),serde_json::json!(["SPECIES_PIDGEY","101"]),serde_json::json!(["SPECIES_PIDGEY","5","ITEM_MISSING"])]{let mut bad=value.clone();bad["draft"]["statements"][0][1]=args;assert!(ScenePreview::new(&bad.to_string()).is_err());}
 }
 #[test]fn trainer_held_draft_reaches_real_battle_and_consumes_after_healing(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":20,"moves":["GROWL"]}]);
  let mut item:serde_json::Value=serde_json::from_str::<serde_json::Value>(include_str!("../../../../assets/items.json")).unwrap().as_array().unwrap().iter().find(|r|r["name"]=="POTION").unwrap().clone();
  item["name"]=serde_json::json!("STUDIO_SCENE_ROSTER_CHARM");item["icon_source"]=serde_json::json!("POTION");
  value["draft"]=serde_json::json!({"items":[item],"held_items":{"STUDIO_SCENE_ROSTER_CHARM":{"display":"DRAFT CHARM","consume":true,"rules":[{"kind":"turn_end_heal","hp_at_most":100,"percent":50}]}},"trainers":[{"id":"STUDIO_HELD_COACH","name":"COACH","class":"TRAINER_CLASS_YOUNGSTER","class_display":"YOUNGSTER","pic":"TRAINER_PIC_YOUNGSTER","party":[{"species":"PIDGEY","level":20,"moves":["GROWL"],"held_item":"STUDIO_SCENE_ROSTER_CHARM"}]}],"texts":{"Lost":"GOOD!$"},"statements":[["trainerbattle_no_intro",["TRAINER_STUDIO_HELD_COACH","Lost"]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..2400).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut bad=value.clone();bad["draft"]["trainers"][0]["party"][0]["held_item"]=serde_json::json!("MISSING_ROSTER_HELD");assert!(ScenePreview::new(&bad.to_string()).err().unwrap().contains("携带道具"));
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  // Scene creation queues the map/script/encounter callbacks. Wait for their
  // real Battle allocation before applying this test's low-HP fixture.
  advance_until(&mut scene,1200,|game|game.battle.is_some());
  let b=scene.game.battle.as_mut().unwrap();assert_eq!(b.enemy.held_item.as_deref(),Some("STUDIO_SCENE_ROSTER_CHARM"));b.enemy.hp=1;let expected=1+b.enemy.max_hp/2;
  advance_until(&mut scene,2400,|game|game.battle.as_ref().is_some_and(|b|b.enemy.held_item.is_none()));
  let b=scene.game.battle.as_ref().unwrap();assert!(b.enemy.held_item.is_none());assert_eq!(b.enemy.hp,expected);
  assert!(firered_data::TrainerDb::load().get("STUDIO_HELD_COACH").is_none());
 }
 #[test]fn unsaved_trainer_roster_drives_party_portrait_prize_and_stays_local(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER","SCRATCH"]}]);
  let trainer=serde_json::json!({"id":"STUDIO_PREVIEW_COACH","name":"COACH","class":"TRAINER_CLASS_YOUNGSTER","class_display":"YOUNGSTER","pic":"TRAINER_PIC_YOUNGSTER","money_mult":7,"party":[{"species":"PIDGEY","level":5,"moves":["TACKLE"],"iv":64}],"items":[],"ai_flags":1});
  value["draft"]=serde_json::json!({"trainers":[trainer],"texts":{"Intro":"A DRAFT CHALLENGE!$","Lost":"NICE BATTLE!$"},"statements":[["trainerbattle_single",["TRAINER_STUDIO_PREVIEW_COACH","Intro","Lost"]],["setflag",["FLAG_STUDIO_COACH_DONE"]],["releaseall",[]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..6000).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  assert!(firered_data::TrainerDb::load().get("STUDIO_PREVIEW_COACH").is_none());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let money=scene.game.money;
  advance_until(&mut scene,1200,|game|game.battle.is_some());
  let battle=scene.game.battle.as_ref().unwrap();assert_eq!(battle.enemy.species,"PIDGEY");assert_eq!(battle.enemy.level,5);assert_eq!(battle.enemy.moves[0].0,"TACKLE");assert_eq!(battle.trainer_pic.as_deref(),Some("TRAINER_PIC_YOUNGSTER"));assert!(battle.trainer_name.contains("COACH"));assert_eq!(battle.trainer_money_mult,7);
  while scene.frame<6000 {
   if scene.game.battle_outcome==1&&scene.game.exploration_menu_available(){break;}
   scene.render((scene.frame+30).min(6000)).unwrap();
  }
  assert_eq!(scene.game.battle_outcome,1);assert!(scene.game.exploration_menu_available());
  // Original TRAINER_BATTLE_SINGLE releases and ends after the first win.
  // EventScript_NoTrainerBattle uses the post-macro address on a repeat talk.
  assert!(!scene.game.has_flag("FLAG_STUDIO_COACH_DONE"));
  assert_eq!(scene.game.money,money+140);assert!(scene.game.defeated_trainers.contains(&"STUDIO_PREVIEW_COACH".into()));assert!(firered_data::TrainerDb::load().get("STUDIO_PREVIEW_COACH").is_none());
  let entry=scene.game.studio.scene_draft.as_ref().unwrap().entry.clone();assert!(scene.game.start_script(&entry,None));
  advance_until(&mut scene,240,|game|game.has_flag("FLAG_STUDIO_COACH_DONE")&&game.exploration_menu_available());
  assert_eq!(scene.game.money,money+140,"repeat interaction cannot award the prize twice");
  assert!(scene.game.battle.is_none());
  value["draft"]["trainers"][0]["id"]=serde_json::json!("BUG_CATCHER_RICK");value["draft"]["statements"][0][1][0]=serde_json::json!("TRAINER_BUG_CATCHER_RICK");
  let mut overridden=ScenePreview::new(&value.to_string()).unwrap();
  advance_until(&mut overridden,1200,|game|game.battle.is_some());
  assert_eq!(overridden.game.battle.as_ref().unwrap().enemy.species,"PIDGEY");assert_eq!(firered_data::TrainerDb::load().get("BUG_CATCHER_RICK").unwrap().party[0].species,"WEEDLE");
  let mut incomplete=value.clone();incomplete["draft"]["trainers"][0]["double_battle"]=serde_json::json!(true);assert!(ScenePreview::new(&incomplete.to_string()).err().unwrap().contains("队伍配置无效"));
  value["draft"]["trainers"][0]["party"][0]["species"]=serde_json::json!("MISSING");assert!(ScenePreview::new(&value.to_string()).err().unwrap().contains("已构建"));
 }
 #[test]fn draft_moves_use_owned_stats_animation_and_pp_through_battle_finish(){
  let dex:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/pokedex.json")).unwrap();
  let template=dex["moves"].as_array().unwrap().iter().find(|m|m["name"]=="EMBER").unwrap();
  for name in ["EMBER","STUDIO_PREVIEW_FLARE"]{
   let mut record=template.clone();record["name"]=serde_json::json!(name);record["display_name"]=serde_json::json!("FLARE");record["power"]=serde_json::json!(80);record["pp"]=serde_json::json!(40);record["effect"]=serde_json::json!("EFFECT_HIT");record["secondary_effect_chance"]=serde_json::json!(0);
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();value["party"]=serde_json::json!([{"species":"CHARMANDER","level":8,"moves":[name]}]);
   value["draft"]=serde_json::json!({"moves":[{"record":record,"animation_source":"EMBER"}],"texts":{"Intro":"TRY MY MOVE!$","Lost":"WELL DONE!$"},"statements":[["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["setflag",["FLAG_STUDIO_MOVE_DONE"]],["end",[]]]});
   value["inputs"]=serde_json::json!((120..6000).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();
   advance_until(&mut scene,1200,|game|game.battle.is_some());
   let battle=scene.game.battle.as_ref().unwrap();assert_eq!(battle.player.moves[0],(name.into(),40));assert_eq!(battle.active_move_info()[0].0,40);assert_eq!(scene.game.pokedex.move_(name).unwrap().power,80);
   let mut animated=false;for frame in (scene.frame()+1..=6000).step_by(5){scene.render(frame).unwrap();if let Some(anim)=scene.game.battle.as_ref().and_then(|b|b.move_anim.as_ref()){animated|=anim.move_power==80;}if scene.game.has_flag("FLAG_STUDIO_MOVE_DONE"){break;}}
   assert!(animated);assert_eq!(scene.game.battle_outcome,1);assert!(scene.game.has_flag("FLAG_STUDIO_MOVE_DONE"));let pp=scene.game.party[0].moves.iter().find(|(n,_)|n==name).unwrap().1;assert!((26..40).contains(&pp),"draft PP was clipped or not spent: {pp}");
   let mut weak_value=value.clone();weak_value["draft"]["moves"][0]["record"]["power"]=serde_json::json!(1);
   let mut weak=ScenePreview::new(&weak_value.to_string()).unwrap();weak.render(scene.frame()).unwrap();assert!(!weak.game.has_flag("FLAG_STUDIO_MOVE_DONE"));assert_ne!(weak.game.battle_outcome,1);assert!(weak.game.battle.as_ref().is_some_and(|b|b.enemy.hp>0&&b.player.moves[0].1<40));
   assert_eq!(firered_data::Pokedex::shared().move_("EMBER").unwrap().pp,25);assert!(firered_data::Pokedex::shared().move_("STUDIO_PREVIEW_FLARE").is_none());
   value["draft"]["moves"][0]["animation_source"]=serde_json::json!("MISSING");assert!(ScenePreview::new(&value.to_string()).is_err());
  }
 }
 #[test]fn draft_animation_draws_custom_frames_in_real_battle_and_releases_assets(){
  let dex:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/pokedex.json")).unwrap();
  let record=dex["moves"].as_array().unwrap().iter().find(|m|m["name"]=="EMBER").unwrap();
  let mut palette=vec!["#000000";16];palette[1]="#112233";palette[2]="#abcdef";
  let mut first=vec![1;64];first[0]=0;let mut second=vec![2;64];second[0]=0;
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER"]}]);
  value["draft"]=serde_json::json!({"moves":[{"record":record,"animation_source":"DRAFT_ONLY","animation":{"commands":[["createsprite","StudioSprite:battle-draft:spark:4",1,2,30,0,24],["waitforvisualfinish"],["end"]],"assets":{"tilesets":[{"id":"battle-draft","palette":palette,"sprites":[{"id":"spark","width":8,"height":8,"frames":[first,second]}]}]}}}],"texts":{"Lost":"DONE!$"},"statements":[["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..6000).step_by(30).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  let (db,sprites)=scene.game.studio.scene_draft.as_ref().unwrap().animations.get("EMBER").unwrap();
  let db_ref=std::sync::Arc::downgrade(db);let sprite_ref=std::sync::Arc::downgrade(sprites);
  let mut colors=[false;2];let mut finished=false;let mut maxima=[0;2];
  for frame in (2..=6000).step_by(2){let image=scene.render(frame).unwrap();

   for (i,color) in [[17,34,51,255],[171,205,239,255]].iter().enumerate(){let n=image[..240*160*4].chunks_exact(4).filter(|p|*p==color).count();maxima[i]=maxima[i].max(n);colors[i]|=n==63;}
   if colors.iter().all(|v|*v)&&scene.game.battle.is_none(){finished=true;break;}
  }
  assert_eq!(colors,[true,true],"both indexed particle frames must render in the actual battle: maxima={maxima:?}");assert!(finished);
  assert!(firered_data::studio_graphics::particle_frame("battle-draft","spark",0).is_none());
  drop(scene);assert!(db_ref.upgrade().is_none());assert!(sprite_ref.upgrade().is_none());
  value["draft"]["moves"][0]["animation"]["assets"]=serde_json::json!({"tilesets":[]});assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn double_scene_uses_unsaved_moves_animation_and_returns_to_script(){
  let dex:serde_json::Value=serde_json::from_str(include_str!("../../../../assets/pokedex.json")).unwrap();
  let mut record=dex["moves"].as_array().unwrap().iter().find(|m|m["name"]=="TACKLE").unwrap().clone();
  record["name"]=serde_json::json!("STUDIO_DOUBLE_SPARK");record["display_name"]=serde_json::json!("SPARK");record["pp"]=serde_json::json!(60);record["accuracy"]=serde_json::json!(100);
  let mut palette=vec!["#000000";16];palette[1]="#112233";
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["party"]=serde_json::json!([{"species":"CHARMANDER","level":12,"moves":["STUDIO_DOUBLE_SPARK"]},{"species":"SQUIRTLE","level":12,"moves":["STUDIO_DOUBLE_SPARK"]}]);
  let trainer=serde_json::json!({"id":"STUDIO_DOUBLE_COACH","name":"PAIR","class":"TRAINER_CLASS_YOUNGSTER","class_display":"YOUNGSTER","pic":"TRAINER_PIC_YOUNGSTER","double_battle":true,"money_mult":7,"party":[{"species":"PIDGEY","level":10,"moves":["STUDIO_DOUBLE_SPARK"],"iv":64},{"species":"BULBASAUR","level":10,"moves":["STUDIO_DOUBLE_SPARK"],"iv":64}],"items":["POTION"],"ai_flags":1});
  value["draft"]=serde_json::json!({"moves":[{"record":record,"animation_source":"TACKLE","animation":{"commands":[["createsprite","StudioSprite:double-draft:spark:4",1,2,0,-20,24],["waitforvisualfinish"],["end"]],"assets":{"tilesets":[{"id":"double-draft","palette":palette,"sprites":[{"id":"spark","width":8,"height":8,"frames":[vec![1;64]]}]}]}}}],"trainers":[trainer],"texts":{"Lost":"WELL DONE!$"},"statements":[["trainerbattle_no_intro",["TRAINER_STUDIO_DOUBLE_COACH","Lost"]],["setflag",["FLAG_STUDIO_DOUBLE_DONE"]],["end",[]]]});
  value["inputs"]=serde_json::json!((120..6000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  // The field's real script callbacks start the trainer battle. Do not assume
  // construction has already crossed that boundary or inject a battle phase.
  let mut started=0;
  for frame in (2..=6000).step_by(2) {
   if scene.game.double_battle.is_some(){break;}
   scene.render(frame).unwrap();started=frame;
  }
  let battle=scene.game.double_battle.as_ref().expect("script must start the double battle");assert_eq!(battle.trainer_items,crate::battle::TrainerItems::from_names(&["POTION"]));
  for mon in battle.player.iter().chain(battle.enemy.iter()){assert_eq!(mon.mon.moves[0].1,60);}
  let mut roles=std::collections::HashSet::new();let mut particles=false;let mut named=false;
  for frame in ((started+2)..=6000).step_by(2){let image=scene.render(frame).unwrap();
   let state:serde_json::Value=serde_json::from_slice(&image[240*160*4..]).unwrap();
   if let Some(positions)=state["battle"]["animation"]["positions"].as_array(){roles.insert(positions[0].as_u64().unwrap());}
   named|=state["battle"]["message"].as_str().is_some_and(|text|text.contains("SPARK")&&!text.contains("STUDIO_DOUBLE"));
   particles|=image[..240*160*4].chunks_exact(4).filter(|p|*p==[17,34,51,255]).count()>=64;
   if scene.game.has_flag("FLAG_STUDIO_DOUBLE_DONE"){break;}
  }
  assert_eq!(roles,std::collections::HashSet::from([0,1,2,3]),"both player and enemy slots must animate");assert!(particles);assert!(named);
  assert_eq!(scene.game.battle_outcome,1);assert!(scene.game.has_flag("FLAG_STUDIO_DOUBLE_DONE"));assert!(scene.game.double_battle.is_none());
  for mon in &scene.game.party{assert!(mon.moves[0].1>35&&mon.moves[0].1<60,"draft PP must survive battle synchronization");}
  assert!(firered_data::Pokedex::shared().move_("STUDIO_DOUBLE_SPARK").is_none());assert!(firered_data::studio_graphics::particle_frame("double-draft","spark",0).is_none());
 }
 #[test]fn public_cry_payload_is_ready_before_the_first_script_command(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();let mut pokemon=pokemon_record("CHARMANDER","CHARMANDER");pokemon["cry_source"]=serde_json::json!("AUDIO_IMMEDIATE_CRY");
  value["draft"]=serde_json::json!({"pokemon":[pokemon],"cries":{"AUDIO_IMMEDIATE_CRY":{"name":"Immediate","kind":"cry","rate":8000,"samples":vec![100;8000]}},"statements":[["playmoncry",["SPECIES_CHARMANDER","CRY_MODE_NORMAL"]],["waitmoncry",[]],["setflag",["FLAG_IMMEDIATE_CRY_DONE"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();let event=scene.game.sfx.last_from(crate::sfx::SfxSource::Cry).unwrap();assert_eq!(event.frame,0);assert_eq!(event.name,"AUDIO_IMMEDIATE_CRY");assert_eq!(scene.game.sfx.cry_busy_until(),Some(60));
  scene.render(59).unwrap();assert!(!scene.game.has_flag("FLAG_IMMEDIATE_CRY_DONE"));scene.render(70).unwrap();assert!(scene.game.has_flag("FLAG_IMMEDIATE_CRY_DONE"));
  value["draft"]["cries"]["AUDIO_IMMEDIATE_CRY"]["kind"]=serde_json::json!("sfx");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn owned_pcm_cries_drive_script_wait_and_battle_requests(){
  let raw=serde_json::json!({"AUDIO_SCENE_DRAFT":{"name":"Scene cry","kind":"cry","rate":8000,"samples":vec![100;8000]}}).to_string();
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"statements":[["delay",["1"]],["playmoncry",["SPECIES_CHARMANDER","CRY_MODE_NORMAL"]],["waitmoncry",[]],["setflag",["FLAG_STUDIO_PCM_DONE"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();scene.game.pokedex.set_preview_cries(&raw).unwrap();scene.game.pokedex.set_species_cry_source("CHARMANDER","AUDIO_SCENE_DRAFT").unwrap();
  scene.render(8).unwrap();assert!(!scene.game.has_flag("FLAG_STUDIO_PCM_DONE"));
  let event=scene.game.sfx.last_from(crate::sfx::SfxSource::Cry).unwrap();assert_eq!(event.name,"AUDIO_SCENE_DRAFT");let end=scene.game.sfx.cry_busy_until().unwrap();assert_eq!(end,event.frame+60);
  scene.render(end+10).unwrap();assert!(scene.game.has_flag("FLAG_STUDIO_PCM_DONE"));
  for double in [false,true]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   let trainers:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../../assets/trainers.json")).unwrap();let mut trainer=trainers.into_iter().find(|r|r["id"]=="BUG_CATCHER_RICK").unwrap();trainer["double_battle"]=serde_json::json!(double);
   value["party"]=serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER"]},{"species":"SQUIRTLE","level":8,"moves":["TACKLE"]}]);
   value["draft"]=serde_json::json!({"trainers":[trainer],"texts":{"Lost":"DONE!$"},"statements":[["delay",["1"]],["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["end",[]]]});
   value["inputs"]=serde_json::json!((120..3000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
   let mut battle=ScenePreview::new(&value.to_string()).unwrap();battle.game.pokedex.set_preview_cries(&raw).unwrap();battle.game.pokedex.set_species_cry_source("CHARMANDER","AUDIO_SCENE_DRAFT").unwrap();
   let mut heard=false;for tick in (24..2400).step_by(24){battle.render(tick).unwrap();if battle.game.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::Cry&&e.name=="AUDIO_SCENE_DRAFT"){heard=true;break;}}assert!(heard,"owned cry request double={double}");
  }
  assert!(firered_data::cries::cry("AUDIO_SCENE_DRAFT").is_none());
 }
 #[test]fn field_cry_script_uses_owned_source_and_waits_for_it(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::json!({"statements":[["delay",["1"]],["playmoncry",["SPECIES_CHARMANDER","CRY_MODE_NORMAL"]],["waitmoncry",[]],["setflag",["FLAG_STUDIO_CRY_DONE"]],["end",[]]]});
  let mut scene=ScenePreview::new(&value.to_string()).unwrap();
  scene.game.pokedex.set_species_cry_source("CHARMANDER","WEEZING").unwrap();
  scene.render(8).unwrap();
  let expected=firered_data::cries::cry("WEEZING").unwrap().cry_id;
  assert!(scene.game.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::Cry&&e.id==expected));
  assert!(!scene.game.has_flag("FLAG_STUDIO_CRY_DONE"));
  let end=scene.game.sfx.cry_busy_until().unwrap();scene.render(end+10).unwrap();assert!(scene.game.has_flag("FLAG_STUDIO_CRY_DONE"));
  let mut original=ScenePreview::new(&value.to_string()).unwrap();original.render(8).unwrap();
  assert!(original.game.sfx.recent().iter().any(|e|e.source==crate::sfx::SfxSource::Cry&&e.id==firered_data::cries::cry("CHARMANDER").unwrap().cry_id));
  value["draft"]["statements"][1][1][1]=serde_json::json!("INVALID_MODE");assert!(ScenePreview::new(&value.to_string()).is_err());
 }
 #[test]fn ai_medicine_uses_owned_species_stats_and_preserves_live_status(){
  use firered_data::StatusCondition;
  let mut dex=firered_data::Pokedex::load();
  let mut species=dex.species("CHARMANDER").unwrap().clone();species.name="STUDIO_MEDICINE_MON".into();
  dex.apply_species_overrides([(species,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"TACKLE".into())],evolutions:vec![],machines:vec![]})]);
  let mut mon=firered_data::Mon::new(&dex,"STUDIO_MEDICINE_MON",50,&["TACKLE"]);mon.hp=1;
  let before=mon.clone();
  let healed=crate::battle::apply_ai_medicine_with_catalog(&dex,"FULL_RESTORE",&mon,StatusCondition::Poison,&mut 0).unwrap();
  assert_eq!(healed.hp,healed.max_hp);assert_eq!(healed.status,None);assert_eq!(mon.hp,before.hp);
  let mut expected=mon.clone();let outcome=crate::bag_use::apply_item_to_pokemon("HP_UP",&mut expected,&dex.growth(),&dex);
  assert!(matches!(outcome,crate::bag_use::ItemApplyOutcome::Used{..}));assert!(expected.max_hp>mon.max_hp);
  let raised=crate::battle::apply_ai_medicine_with_catalog(&dex,"HP_UP",&mon,StatusCondition::None,&mut 0).unwrap();
  assert_eq!(raised.max_hp,expected.max_hp);assert_eq!(raised.hp,expected.hp);assert_eq!(raised.evs,expected.evs);
  assert!(firered_data::Pokedex::shared().species("STUDIO_MEDICINE_MON").is_none());
 }
 #[test]fn owned_species_growth_drives_single_and_double_runtime(){
  for double in [false,true]{
   let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
   value["party"]=if double{serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER"]},{"species":"SQUIRTLE","level":8,"moves":["WATER_GUN"]}])}else{serde_json::json!([{"species":"CHARMANDER","level":8,"moves":["EMBER"]}])};
   let trainers:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../../assets/trainers.json")).unwrap();let mut trainer=trainers.into_iter().find(|r|r["id"]=="BUG_CATCHER_RICK").unwrap();trainer["double_battle"]=serde_json::json!(double);
   value["draft"]=serde_json::json!({"trainers":[trainer],"texts":{"Lost":"DONE!$"},"statements":[["delay",["1"]],["trainerbattle_no_intro",["TRAINER_BUG_CATCHER_RICK","Lost"]],["setflag",["FLAG_STUDIO_GROWTH_DONE"]],["end",[]]]});
   value["inputs"]=serde_json::json!((120..6000).step_by(24).map(|frame|serde_json::json!({"frame":frame,"button":"A"})).collect::<Vec<_>>());
   let mut scene=ScenePreview::new(&value.to_string()).unwrap();assert!(scene.game.battle.is_none()&&scene.game.double_battle.is_none());
   // Prepare the owned catalog before combat. The public species preview payload
   // remains closed until presentation resources are also instance-local.
   for species in ["CHARMANDER","SQUIRTLE"]{
    let stats=scene.game.pokedex.species(species).unwrap().clone();
    scene.game.pokedex.apply_species_overrides([(stats,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"TACKLE".into()),(9,"LEER".into())],evolutions:vec![],machines:vec![]})]);
   }
   let growth=scene.game.pokedex.growth();
   for mon in &mut scene.game.party{mon.exp=growth.exp_for_level(&mon.species,9)-1;}
   for frame in (24..=6000).step_by(24){scene.render(frame).unwrap();if scene.game.has_flag("FLAG_STUDIO_GROWTH_DONE"){break;}}
   assert_eq!(scene.game.battle_outcome,1,"double={double}");assert!(scene.game.has_flag("FLAG_STUDIO_GROWTH_DONE"));
   for mon in &scene.game.party{assert_eq!(mon.level,9,"double={double}, mon={}",mon.species);assert!(mon.moves.iter().any(|(name,_)|name=="LEER"));assert!(mon.exp>=growth.exp_for_level(&mon.species,9));assert!(mon.exp<growth.exp_for_level(&mon.species,10));}
   assert_eq!(firered_data::Pokedex::shared().growth().exp_for_level("CHARMANDER",8),314);assert!(!firered_data::Pokedex::shared().growth().moves_at_exact_level("SQUIRTLE",9).contains(&"LEER".to_string()));
  }
 }
 #[test]fn owned_species_names_and_images_render_in_both_battles_and_party_menus(){
  use dotzuki_engine::render_config::RenderConfig;
  let mut dex=firered_data::Pokedex::load();
  for (name,template,label) in [("STUDIO_ART_PLAYER","CHARMANDER","SPROUT"),("STUDIO_ART_FOE","PIDGEY","BRAMBLE")]{
   let mut species=dex.species(template).unwrap().clone();species.name=name.into();species.gender_ratio=254;
   dex.apply_species_overrides([(species,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![(1,"TACKLE".into())],evolutions:vec![],machines:vec![]})]);dex.set_species_display_name(name,Some(label.into())).unwrap();
  }
  let mut palette=vec!["#000000";16];palette[1]="#112233";palette[2]="#adceef";palette[3]="#992244";
  let sprite=|id:&str,kind:&str,target:&str,size:usize,color:u8|{let mut pixels=vec![0u8;size*size];for y in size/2-4..size/2+4{for x in size/2-4..size/2+4{pixels[y*size+x]=color;}}serde_json::json!({"id":id,"width":size,"height":size,"resource":{"kind":kind,"target":target},"frames":[pixels]})};
  let assets=serde_json::json!({"tilesets":[{"id":"owned-mon-art","palette":palette,"sprites":[sprite("front","battle_front","STUDIO_ART_FOE",64,1),sprite("back","battle_back","STUDIO_ART_PLAYER",64,2),sprite("icon","species_icon","STUDIO_ART_PLAYER",32,3)]}]}).to_string();
  dex.set_preview_graphics(std::collections::BTreeMap::from([("STUDIO_ART_PLAYER".into(),"CHARMANDER".into()),("STUDIO_ART_FOE".into(),"PIDGEY".into())]),std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&assets).unwrap()));
  dex.set_species_cry_source("STUDIO_ART_PLAYER","SQUIRTLE").unwrap();
  dex.set_species_cry_source("STUDIO_ART_FOE","WEEZING").unwrap();
  assert!(dex.set_species_cry_source("STUDIO_ART_FOE","MISSING_CRY").is_err());
  assert!(dex.set_species_cry_source("MISSING_MON","PIDGEY").is_err());
  let cry_snapshot=dex.cry_sources();let cry_weak=std::sync::Arc::downgrade(&cry_snapshot);
  dex.set_species_cry_source("STUDIO_ART_FOE","DIGLETT").unwrap();
  assert_eq!(cry_snapshot.get("STUDIO_ART_FOE").unwrap(),"WEEZING");drop(cry_snapshot);assert!(cry_weak.upgrade().is_none());
  let check_cries=|requests:Vec<crate::sfx::SfxRequest>|{
   for source in ["SQUIRTLE","DIGLETT"]{let id=firered_data::cries::cry(source).unwrap().cry_id;assert!(requests.iter().any(|r|r.source==crate::sfx::SfxSource::Cry&&r.id==id),"missing owned cry {source}");}
  };
  let weak=std::sync::Arc::downgrade(&dex.preview_icons().unwrap());
  let player=firered_data::Mon::new(&dex,"STUDIO_ART_PLAYER",8,&["TACKLE"]);let foe=firered_data::Mon::new(&dex,"STUDIO_ART_FOE",5,&["TACKLE"]);assert_eq!(player.display_name(),"SPROUT");assert_eq!(foe.display_name(),"BRAMBLE");assert_eq!(player.gender(),firered_data::pokedex::Gender::Female);
  let count=|fb:&FrameBuffer,color:[u8;4]|fb.data.chunks_exact(4).filter(|p|*p==color).count();
  let mut single=crate::battle::Battle::new(&dex,vec![player.clone(),player.clone()],&foe.species,5,3);
  let chart=firered_data::TypeChart::load();
  for tick in 0..1500{let mut input=InputState::new();if tick%24==0{input.press(GbButton::A);}single.update(&dex,&chart,&input);if single.debug_phase()=="menu"{break;}}
  assert_eq!(single.debug_phase(),"menu");for _ in 0..24{single.update(&dex,&chart,&InputState::new());}let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));single.draw(&mut fb);if let Ok(dir)=std::env::var("STUDIO_SPECIES_CAPTURE_DIR"){std::fs::create_dir_all(&dir).unwrap();std::fs::write(format!("{dir}/single.rgba"),&fb.data).unwrap();}assert_eq!(count(&fb,[17,34,51,255]),64);assert_eq!(count(&fb,[173,206,239,255]),64);
  check_cries(single.take_sfx_requests());
  for key in [GbButton::Down,GbButton::A]{let mut input=InputState::new();input.press(key);single.update(&dex,&chart,&input);single.update(&dex,&chart,&InputState::new());}
  for _ in 0..240 {
   if single.single_party_debug().is_some_and(|d| d["phase"]=="Picking") {break;}
   single.update(&dex,&chart,&InputState::new());
  }
  assert_eq!(single.single_party_debug().unwrap()["phase"],"Picking");
  single.draw(&mut fb);assert!(count(&fb,[156,33,66,255])>=64,"single party OBJ must use the owned RGB555 icon");
  let mut double=crate::double_battle::DoubleBattle::new_trainer(&dex,&[player.clone(),player],"STUDIO_ART_PAIR","PAIR",1,vec![foe.clone(),foe],3);
  for tick in 0..1500{let mut input=InputState::new();if tick%24==0{input.press(GbButton::A);}double.update_ui(&dex,&chart,&input);if double.debug_phase()=="choose0"{break;}}
  assert_eq!(double.debug_phase(),"choose0");for _ in 0..240{double.update_ui(&dex,&chart,&InputState::new());}double.draw(&mut fb);if let Ok(dir)=std::env::var("STUDIO_SPECIES_CAPTURE_DIR"){std::fs::write(format!("{dir}/double.rgba"),&fb.data).unwrap();}assert!(count(&fb,[17,34,51,255])>=64);assert!(count(&fb,[173,206,239,255])>=64);
  if let Ok(dir)=std::env::var("STUDIO_SPECIES_CAPTURE_DIR"){std::fs::write(format!("{dir}/double.rgba"),&fb.data).unwrap();}
  check_cries(double.take_sfx_requests());
  for key in [GbButton::Down,GbButton::A]{let mut input=InputState::new();input.press(key);double.update_ui(&dex,&chart,&input);double.update_ui(&dex,&chart,&InputState::new());}
  double.draw(&mut fb);assert!(count(&fb,[153,34,68,255])>=64,"double party menu must use owned icons");
  if let Ok(dir)=std::env::var("STUDIO_SPECIES_CAPTURE_DIR"){std::fs::write(format!("{dir}/party.rgba"),&fb.data).unwrap();}
  drop(single);drop(double);
  let mut field=FireRedGame::new("PalletTown").unwrap();field.pokedex=dex;
  assert!(field.show_field_mon_picture("STUDIO_ART_FOE".into(),2,2));field.field_pictures.build_oam();field.field_pictures.vblank();field.draw(&mut fb);
  assert_eq!(count(&fb,[17,34,51,255]),64,"field picture must use owned art");
  let mut evolution=EvolutionScene::new(0,"STUDIO_ART_FOE".into(),"STUDIO_ART_FOE".into(),false,None,None);
  evolution.phase=EVO_INTRO_MSG;field.draw_evolution(&mut fb,&evolution);
  assert_eq!(count(&fb,[17,34,51,255]),64,"evolution picture must use owned art");
  field.cancel_field_mon_picture();field.field_pictures.build_oam();field.field_pictures.vblank();
  field.party=vec![firered_data::Mon::new(&field.pokedex,"STUDIO_ART_FOE",8,&["TACKLE"])];
  let mut menu=crate::battle::StartMenu::new(1,true);menu.state=crate::battle::MenuState::Summary;menu.summary_page=crate::summary::Page::Skills;field.menu=Some(menu);
  field.draw(&mut fb);let fast=fb.data.clone();
  let stats=field.pokedex.species("STUDIO_ART_FOE").unwrap().clone();
  field.pokedex.apply_species_overrides([(stats,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_SLOW".into(),learnset:vec![(1,"TACKLE".into())],evolutions:vec![],machines:vec![]})]);
  field.draw(&mut fb);assert_ne!(fast,fb.data,"summary must recompute experience band from the scene catalog");
  field.menu.as_mut().unwrap().summary_page=crate::summary::Page::MovesInfo;
  field.draw(&mut fb);let original_move=fb.data.clone();let mut mv=field.pokedex.move_("TACKLE").unwrap().clone();mv.pp=60;mv.power=120;field.pokedex.apply_move_overrides([mv]);
  field.draw(&mut fb);assert_ne!(original_move,fb.data,"summary move details must use the scene catalog");
  let unlabelled=fb.data.clone();let mut mv=field.pokedex.move_("TACKLE").unwrap().clone();mv.display_name=Some("BUMP".into());field.pokedex.apply_move_overrides([mv]);
  field.draw(&mut fb);assert_ne!(unlabelled,fb.data,"summary must display the draft move label");
  let default_description=fb.data.clone();let mut mv=field.pokedex.move_("TACKLE").unwrap().clone();mv.description=Some("A draft move.".into());field.pokedex.apply_move_overrides([mv]);field.draw(&mut fb);assert_ne!(default_description,fb.data,"summary must display the draft description");
  field.dex_seen.push("STUDIO_ART_FOE".into());field.dex_caught.push("STUDIO_ART_FOE".into());
  let menu=field.menu.as_mut().unwrap();menu.state=crate::battle::MenuState::DexDetail;menu.detail_species=Some("STUDIO_ART_FOE".into());
  field.draw(&mut fb);let no_entry=fb.data.clone();
  let mut entry=firered_data::DexEntries::load().get("PIDGEY").unwrap().clone();entry.category="SPROUT".into();entry.desc="A garden bird.".into();entry.height=12;entry.weight=345;
  field.pokedex.set_preview_dex_entries(vec![("STUDIO_ART_FOE".into(),entry.clone())]).unwrap();field.draw(&mut fb);assert_ne!(no_entry,fb.data,"dex detail must render owned entry");
  let snapshot=field.pokedex.preview_dex_entries().unwrap();let entry_weak=std::sync::Arc::downgrade(&snapshot);
  entry.category="FLOWER".into();entry.desc="A different bird.".into();entry.height=23;
  field.pokedex.set_preview_dex_entries(vec![("STUDIO_ART_FOE".into(),entry.clone())]).unwrap();
  assert_eq!(snapshot.get("STUDIO_ART_FOE").unwrap().category,"SPROUT");
  assert_eq!(field.pokedex.preview_dex_entries().unwrap().get("STUDIO_ART_FOE").unwrap().height,23);
  let before_invalid=field.pokedex.preview_dex_entries().unwrap();
  assert!(field.pokedex.set_preview_dex_entries(vec![("STUDIO_ART_FOE".into(),entry.clone()),("MISSING_SPECIES".into(),entry)]).is_err());
  assert!(std::sync::Arc::ptr_eq(&before_invalid,&field.pokedex.preview_dex_entries().unwrap()));drop(before_invalid);
  assert!(firered_data::DexEntries::load().get("STUDIO_ART_FOE").is_none());drop(snapshot);assert!(entry_weak.upgrade().is_none());
  let menu=field.menu.as_mut().unwrap();menu.state=crate::battle::MenuState::Dex;menu.dex_list=true;menu.dex_order=firered_data::pokedex_orders::DexOrder::AToZ;menu.cursor=0;
  field.draw(&mut fb);let named_list=fb.data.clone();field.pokedex.set_species_display_name("STUDIO_ART_FOE",Some("BLOSSOM".into())).unwrap();field.draw(&mut fb);assert_ne!(named_list,fb.data,"dex list must draw owned label");
  field.update(&InputState::new());let mut select=InputState::new();select.press(GbButton::A);field.update(&select);
  assert!(matches!(field.menu.as_ref().unwrap().state,crate::battle::MenuState::DexDetail));assert_eq!(field.menu.as_ref().unwrap().detail_species.as_deref(),Some("STUDIO_ART_FOE"));
  field.draw(&mut fb);let detail_before=fb.data.clone();field.pokedex.set_species_display_name("STUDIO_ART_FOE",Some("PETAL".into())).unwrap();field.draw(&mut fb);assert_ne!(detail_before,fb.data,"detail name must follow scene catalog");
  field.menu.as_mut().unwrap().state=crate::battle::MenuState::DexArea;field.draw(&mut fb);let area_before=fb.data.clone();
  field.pokedex.set_species_display_name("STUDIO_ART_FOE",Some("BUD".into())).unwrap();field.draw(&mut fb);assert_ne!(area_before,fb.data,"area page name must follow scene catalog");
  let area_before=fb.data.clone();let mut stats=field.pokedex.species("STUDIO_ART_FOE").unwrap().clone();stats.types=vec!["TYPE_WATER".into(),"TYPE_WATER".into()];
  field.pokedex.apply_species_overrides([(stats,firered_data::growth::SpeciesGrowth{growth_rate:"GROWTH_SLOW".into(),learnset:vec![],evolutions:vec![],machines:vec![]})]);field.draw(&mut fb);assert_ne!(area_before,fb.data,"area type chips must follow scene catalog");
  field.pokedex.set_species_habitat("STUDIO_ART_FOE",0).unwrap();
  let habitat_page=field.pokedex.habitats().unlocked_pages(0,|s|s=="STUDIO_ART_FOE")[0];
  let menu=field.menu.as_mut().unwrap();menu.state=crate::battle::MenuState::DexCategory;menu.dex_category=0;menu.dex_page=habitat_page;menu.dex_slot=0;
  field.draw(&mut fb);let habitat_before=fb.data.clone();field.pokedex.set_species_display_name("STUDIO_ART_FOE",Some("SPROUT".into())).unwrap();field.draw(&mut fb);assert_ne!(habitat_before,fb.data,"habitat plate must use the owned species label");
  field.update(&InputState::new());let mut select=InputState::new();select.press(GbButton::A);field.update(&select);
  assert!(matches!(field.menu.as_ref().unwrap().state,crate::battle::MenuState::DexDetail));assert_eq!(field.menu.as_ref().unwrap().detail_species.as_deref(),Some("STUDIO_ART_FOE"));
  field.open_dex_entry("STUDIO_ART_FOE");let registration=field.menu.as_ref().unwrap().dex_registration.as_ref().unwrap();let expected=field.pokedex.habitats().locate("STUDIO_ART_FOE").unwrap();assert_eq!((registration.category,registration.page,registration.slot),expected);
  drop(field);assert!(weak.upgrade().is_none());assert!(firered_data::IconDb::shared().front("STUDIO_ART_FOE").is_none());
 }
 #[test]fn linked_scripts_keep_local_scopes_and_return_to_caller(){
  let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();
  value["draft"]=serde_json::from_str(include_str!("../../../../tools/fixtures/studio-linked-scene.json")).unwrap();
  let mut preview=ScenePreview::new(&value.to_string()).unwrap();preview.render(90).unwrap();
  assert_eq!(preview.game.var_value("VAR_ROOT"),1);assert_eq!(preview.game.var_value("VAR_CHILD"),2);assert!(preview.game.script_run.is_none());
 }
 #[test]fn scene_preview_rejects_missing_content_invalid_positions_and_inputs(){
  for change in [serde_json::json!({"script":"Missing"}),serde_json::json!({"x":-1}),serde_json::json!({"owner":"Missing"}),serde_json::json!({"inputs":[{"frame":0,"button":"Invalid"}]})]{let mut value:serde_json::Value=serde_json::from_str(&config()).unwrap();for(k,v)in change.as_object().unwrap(){value[k]=v.clone();}assert!(ScenePreview::new(&value.to_string()).is_err());}
 }
}
