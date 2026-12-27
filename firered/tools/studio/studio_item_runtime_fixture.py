"""Real game-handler proof using item records saved by Studio in an isolated build."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST = r'''
#[cfg(test)]
mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn long_authored_bag_scrolls_and_uses_visible_item(){
  let mut game=FireRedGame::new("PalletTown").unwrap();game.party=vec![firered_data::Mon::new(&game.pokedex,"BULBASAUR",20,&["TACKLE"])];game.party[0].hp=1;game.bag.slots.clear();
  for name in ["POTION","ANTIDOTE","BURN_HEAL","ICE_HEAL","AWAKENING","PARALYZE_HEAL","SUPER_POTION","HYPER_POTION","CUSTOM_RUNTIME_POTION"]{assert!(game.bag.add(name,2),"{name}");}
  let drive=|g:&mut FireRedGame,s:&str|{crate::debug_proto::run_script(g,s).unwrap();};
  drive(&mut game,"teleport 8,9\ntap START\nstep 30\n");for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len(){drive(&mut game,"tap UP\n");}
  let index=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="BAG").unwrap();for _ in 0..index{drive(&mut game,"tap DOWN\n");}drive(&mut game,"tap A\nstep 100\n");
  for _ in 0..8{drive(&mut game,"tap DOWN\n");}assert_eq!(game.menu.as_ref().unwrap().cursor,8);
  let config=dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);
  let mut actual=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);game.draw(&mut actual);let mut expected=FrameBuffer::new(config,Rgba::TRANSPARENT);
  crate::battle::draw_text_shadow_ls(&mut expected,97,90,"Studio Potion",Rgba::new(99,99,99,255),Rgba::new(214,214,206,255),0);
  for (line,text) in ["A custom medicine.","Restores 35 HP."].iter().enumerate(){crate::battle::draw_text_shadow_ls(&mut expected,40,115+line as i32*14,text,Rgba::new(255,255,255,255),Rgba::new(99,99,99,255),0);}
  let mut checked=0;for(a,b)in actual.data.chunks_exact(4).zip(expected.data.chunks_exact(4)){if b[3]!=0{assert_eq!(a,b,"selected last item appears in row six");checked+=1;}}assert!(checked>80);
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());drive(&mut game,&format!("shot {}\n",output.join("long-bag.png").display()));
  drive(&mut game,"tap DOWN\n");assert_eq!(game.menu.as_ref().unwrap().cursor,9);drive(&mut game,&format!("shot {}\n",output.join("long-bag-cancel.png").display()));
  drive(&mut game,"tap UP\ntap A\nstep 20\ntap A\nstep 60\ntap A\nstep 60\n");assert_eq!(game.bag.count("CUSTOM_RUNTIME_POTION"),1);assert_eq!(game.bag.count("POTION"),2);assert!(game.party[0].hp>1);
  for _ in 0..8{drive(&mut game,"tap B\nstep 30\n");if game.menu.is_none(){break;}}assert!(game.menu.is_none());
 }
 #[test]
 fn custom_machines_can_be_used_from_the_visible_bag() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  for (item,native,mv,left) in [("CUSTOM_RUNTIME_HM","HM01","CUT",2),("CUSTOM_RUNTIME_TM","TM09","THUNDERBOLT",1)] {
   let mut game=FireRedGame::new("PalletTown").unwrap();game.party=vec![firered_data::Mon::new(&game.pokedex,"BULBASAUR",20,&["TACKLE"])];game.bag.slots.clear();
   assert!(game.bag.add(item,2));assert!(game.bag.add(native,3));assert_eq!(game.bag.count("TM_CASE"),1);
   let drive=|g:&mut FireRedGame,s:&str|{crate::debug_proto::run_script(g,s).unwrap();};
   drive(&mut game,"teleport 8,9\ntap START\nstep 30\n");
   for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len(){drive(&mut game,"tap UP\n");}
   let index=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="BAG").unwrap();for _ in 0..index{drive(&mut game,"tap DOWN\n");}
   drive(&mut game,"tap A\nstep 100\ntap RIGHT\ntap RIGHT\nstep 20\n");
   assert_eq!(game.menu.as_ref().unwrap().bag_pocket,2);
   let rows=crate::battle::StartMenu::pocket_items(&game.bag,firered_data::ItemDb::shared(),2);assert_eq!(rows[0].0,item);
   drive(&mut game,&format!("shot {}\n",output.join(format!("{item}-bag.png")).display()));
   drive(&mut game,"tap A\nstep 20\ntap A\nstep 60\ntap A\nstep 60\n");
   assert!(game.party[0].moves.iter().any(|(n,_)|n==mv),"visible USE and party selection teach {mv}");
   assert_eq!(game.bag.count(item),left);assert_eq!(game.bag.count(native),3);
   drive(&mut game,&format!("shot {}\n",output.join(format!("{item}-learned.png")).display()));
   for _ in 0..8{drive(&mut game,"tap B\nstep 30\n");if game.menu.is_none(){break;}}
   assert!(game.menu.is_none());let before=game.actor.tile();drive(&mut game,"hold DOWN 16\nstep 20\n");assert_ne!(game.actor.tile(),before);
  }
 }
 #[test]
 fn custom_machines_preserve_hm_reuse_and_tm_consumption() {
  use crate::bag_use::{apply_item_to_pokemon,finish_move_choice,ItemApplyOutcome};
  let mut game=FireRedGame::new("PalletTown").unwrap();let dex=firered_data::Pokedex::load();let growth=firered_data::Growth::load();
  game.party=vec![firered_data::Mon::new(&dex,"BULBASAUR",20,&["TACKLE"])];game.bag.slots.clear();
  for (item,count) in [("CUSTOM_RUNTIME_HM",2),("HM01",3),("CUSTOM_RUNTIME_TM",2),("TM09",3)] {assert!(game.bag.add(item,count));}
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_HM",0);assert!(game.party[0].moves.iter().any(|(n,_)|n=="CUT"));assert_eq!(game.bag.count("CUSTOM_RUNTIME_HM"),2);assert_eq!(game.bag.count("HM01"),3);
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_TM",0);assert!(game.party[0].moves.iter().any(|(n,_)|n=="THUNDERBOLT"));assert_eq!(game.bag.count("CUSTOM_RUNTIME_TM"),1);assert_eq!(game.bag.count("TM09"),3);
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_TM",0);assert_eq!(game.bag.count("CUSTOM_RUNTIME_TM"),1,"already known move is not consumed");
  for (item,want,consume) in [("CUSTOM_RUNTIME_HM","CUT",false),("CUSTOM_RUNTIME_TM","THUNDERBOLT",true)] {
   let mut mon=firered_data::Mon::new(&dex,"BULBASAUR",20,&["TACKLE","GROWL","LEECH_SEED","VINE_WHIP"]);
   match apply_item_to_pokemon(item,&mut mon,&growth,&dex) {ItemApplyOutcome::NeedsMoveReplace{item:id,move_name}=>{assert_eq!(id,item);assert_eq!(move_name,want);},other=>panic!("expected replacement, got {other:?}")}
   match finish_move_choice(item,&mut mon,0,&dex) {ItemApplyOutcome::Used{consume:c,..}=>assert_eq!(c,consume),other=>panic!("expected learned, got {other:?}")}
   assert_eq!(mon.moves[0].0,want);
   mon.moves[0].0="CUT".into();assert!(matches!(finish_move_choice(item,&mut mon,0,&dex),ItemApplyOutcome::NoEffect{..}));assert_eq!(mon.moves[0].0,"CUT");
   let mut incompatible=firered_data::Mon::new(&dex,"CATERPIE",20,&["TACKLE"]);
   assert!(matches!(apply_item_to_pokemon(item,&mut incompatible,&growth,&dex),ItemApplyOutcome::NoEffect{..}));
  }
 }
 #[test]
 fn custom_evolution_items_retain_identity_and_use_templates() {
  let dex=firered_data::Pokedex::load();let growth=firered_data::Growth::load();
  let ids=crate::bag_use::evo_item_ids("CUSTOM_RUNTIME_THUNDERSTONE");
  assert_eq!(ids[0],"ITEM_CUSTOM_RUNTIME_THUNDERSTONE");
  let custom=firered_data::growth::EvolutionEntry{kind:"EVO_ITEM".into(),param:ids[0].clone(),to:"RAICHU".into()};
  assert!(custom.is_item(&ids[0]));assert!(!custom.is_item("ITEM_THUNDER_STONE"));
  assert_eq!(ids.iter().find_map(|id|growth.evolve_at_item("EEVEE",id)).as_deref(),Some("JOLTEON"));
  let mut eevee=firered_data::Mon::new(&dex,"EEVEE",20,&[]);
  match crate::bag_use::apply_item_to_pokemon("CUSTOM_RUNTIME_THUNDERSTONE",&mut eevee,&growth,&dex) {
   crate::bag_use::ItemApplyOutcome::EvolutionPending{to,force,consume,..}=>{assert_eq!(to,"JOLTEON");assert!(force&&consume);},
   other=>panic!("expected stone evolution, got {other:?}"),
  }
  assert_eq!(eevee.species,"EEVEE","species changes only when evolution completes");
  let mut mon=firered_data::Mon::new(&dex,"SCYTHER",40,&[]);
  for item in ["CUSTOM_RUNTIME_METAL_COAT","ITEM_CUSTOM_RUNTIME_METAL_COAT","METAL_COAT","ITEM_METAL_COAT"] {
   mon.held_item=Some(item.into());assert!(growth.evolve_trade(&mut mon,false).is_none());assert_eq!(mon.held_item.as_deref(),Some(item));
   assert_eq!(growth.evolve_trade(&mut mon,true).as_deref(),Some("SCIZOR"));assert!(mon.held_item.is_none());
  }
  mon.held_item=Some("CUSTOM_RUNTIME_THUNDERSTONE".into());assert!(growth.evolve_trade(&mut mon,true).is_none());assert_eq!(mon.held_item.as_deref(),Some("CUSTOM_RUNTIME_THUNDERSTONE"));
 }
 #[test]
 fn custom_field_held_items_match_native_effects() {
  let mut game=FireRedGame::new("PalletTown").unwrap();let dex=firered_data::Pokedex::load();let growth=firered_data::Growth::load();
  for (species,target) in [("BULBASAUR","IVYSAUR"),("GOLBAT","CROBAT")] {
   let mut mon=firered_data::Mon::new(&dex,species,40,&[]);mon.friendship=255;
   assert_eq!(growth.evolve_normal_target(&mon).as_deref(),Some(target));
   mon.held_item=Some("CUSTOM_RUNTIME_EVERSTONE".into());assert!(growth.evolve_normal_target(&mon).is_none());
   assert_eq!(mon.held_item.as_deref(),Some("CUSTOM_RUNTIME_EVERSTONE"));
  }
  let mut kadabra=firered_data::Mon::new(&dex,"KADABRA",40,&[]);kadabra.held_item=Some("CUSTOM_RUNTIME_EVERSTONE".into());
  assert!(growth.evolve_trade(&mut kadabra,true).is_none());assert_eq!(kadabra.held_item.as_deref(),Some("CUSTOM_RUNTIME_EVERSTONE"));
  kadabra.held_item=None;assert_eq!(growth.evolve_trade(&mut kadabra,true).as_deref(),Some("ALAKAZAM"));
  for (species,baby,item) in [("WOBBUFFET","WYNAUT","LAX_INCENSE"),("MARILL","AZURILL","SEA_INCENSE")] {
   let mut mother=firered_data::Mon::new(&dex,species,30,&[]);mother.female=Some(true);
   let mut father=mother.clone();father.female=Some(false);father.ot_id=mother.ot_id+1;
   let mut rng=firered_data::encounters::EncounterRng::new(3);
   assert_eq!(firered_data::daycare::make_egg(&dex,&growth,&mother,&father,&mut rng).unwrap().species,species);
   for parent in 0..2 {
    mother.held_item=None;father.held_item=None;
    let identity=format!("CUSTOM_RUNTIME_{item}");
    if parent==0 {mother.held_item=Some(identity.clone());}else{father.held_item=Some(identity.clone());}
    assert_eq!(firered_data::daycare::make_egg(&dex,&growth,&mother,&father,&mut rng).unwrap().species,baby);
    assert_eq!(if parent==0 {&mother.held_item}else{&father.held_item},&Some(identity));
   }
  }
  for friendship in [50,150,220,254] {
   let mut base=firered_data::Mon::new(&dex,"BULBASAUR",30,&[]);base.friendship=friendship;base.met_place="OTHER".into();
   game.party=vec![base.clone(),base.clone(),base];game.party[1].held_item=Some("SOOTHE_BELL".into());game.party[2].held_item=Some("CUSTOM_RUNTIME_SOOTHE_BELL".into());
   for i in 0..3 {game.adjust_friendship(i,FriendshipEvent::Massage);}
   assert_eq!(game.party[1].friendship,game.party[2].friendship);assert_eq!(game.party[2].friendship,friendship.saturating_add(4));
   assert_eq!(game.party[0].friendship,friendship.saturating_add(3));
   assert_eq!(game.party[2].held_item.as_deref(),Some("CUSTOM_RUNTIME_SOOTHE_BELL"));
  }
  game.party=vec![firered_data::Mon::new(&dex,"BULBASAUR",30,&[])];game.party[0].held_item=Some("CUSTOM_RUNTIME_MACHO_BRACE".into());
  game.grant_exp_from_foes(&[("RATTATA".into(),5,vec![0])],false);
  assert_eq!(game.party[0].evs[3],2);
 }
 #[test]
 fn custom_choice_band_and_experience_items_use_their_templates() {
  use firered_data::battle::{calc_damage,exp_awards,TypeChart};
  let dex=firered_data::Pokedex::load();let chart=TypeChart::load();
  let mut mon=firered_data::Mon::new(&dex,"CHARIZARD",50,&["SCRATCH","EMBER"]);
  let target=firered_data::Mon::new(&dex,"RATTATA",50,&[]);
  let physical=dex.move_("SCRATCH").unwrap();let special=dex.move_("EMBER").unwrap();
  let neutral=calc_damage(&dex,&chart,&mon,&target,physical).0;
  let neutral_special=calc_damage(&dex,&chart,&mon,&target,special).0;
  mon.held_item=Some("CHOICE_BAND".into());let native=calc_damage(&dex,&chart,&mon,&target,physical).0;
  mon.held_item=Some("CUSTOM_RUNTIME_CHOICE_BAND".into());
  assert_eq!(calc_damage(&dex,&chart,&mon,&target,physical).0,native);assert!(native>neutral);
  assert_eq!(calc_damage(&dex,&chart,&mon,&target,special).0,neutral_special);
  assert_eq!(mon.held_item.as_deref(),Some("CUSTOM_RUNTIME_CHOICE_BAND"));
  for trainer in [false,true] {for traded in [false,true] {for unavailable in 0..3 {
   let mut party=vec![mon.clone(),mon.clone()];party[0].held_item=Some("LUCKY_EGG".into());party[1].held_item=Some("EXP_SHARE".into());
   party[0].traded=traded;party[1].traded=traded;
   if unavailable==1 {party[1].hp=0;}if unavailable==2 {party[1].level=100;}
   let expected=exp_awards(&party,140,&[0],trainer);
   party[0].held_item=Some("CUSTOM_RUNTIME_LUCKY_EGG".into());party[1].held_item=Some("CUSTOM_RUNTIME_EXP_SHARE".into());
   assert_eq!(exp_awards(&party,140,&[0],trainer),expected);
   assert_eq!(party[1].held_item.as_deref(),Some("CUSTOM_RUNTIME_EXP_SHARE"));
   if !trainer&&!traded&&unavailable==0 {assert_eq!(expected[0].gained,105);assert_eq!(expected[1].gained,70);}
  }}}
 }
 #[test]
 fn custom_icon_is_drawn_in_the_field_bag() {
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.bag.slots.clear();assert!(game.bag.add("CUSTOM_RUNTIME_POTION",2));
  crate::debug_proto::run_script(&mut game,"teleport 8,9\ntap START\nstep 30\n").unwrap();
  let index=crate::battle::StartMenu::ROOT_ITEMS.iter().position(|s|*s=="BAG").unwrap();
  for _ in 0..crate::battle::StartMenu::ROOT_ITEMS.len() {crate::debug_proto::run_script(&mut game,"tap UP\n").unwrap();}
  for _ in 0..index {crate::debug_proto::run_script(&mut game,"tap DOWN\n").unwrap();}
  crate::debug_proto::run_script(&mut game,"tap A\nstep 100\n").unwrap();
  assert!(matches!(game.menu.as_ref().unwrap().state,crate::battle::MenuState::Bag));
  assert_eq!(game.menu.as_ref().unwrap().bag_pocket,0);
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::rgb(0,0,0));
  game.draw(&mut fb);
  let db=firered_data::ItemDb::shared();let icon=db.icon("CUSTOM_RUNTIME_POTION").unwrap();let native=db.icon("POTION").unwrap();
  let (sx,sy)=crate::battle::ITEM_MENU_ICON;let mut visible=0;let mut different=0;
  for y in 0..24 {for x in 0..24 {
   if let Some(px)=icon.pixel(x,y) {
    visible+=1;if Some(px)!=native.pixel(x,y){different+=1;}
    let off=((sy as usize+y)*SCREEN_W as usize+sx as usize+x)*4;
    assert_eq!(fb.data[off..off+3],px[..3],"custom icon at {x},{y}");
   }
  }}
  assert!(visible>100);assert!(different>0,"recolored art must reach screen");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("custom-item-bag.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"tap B\nstep 100\ntap B\nstep 40\n").unwrap();
  assert!(game.menu.is_none());let before=game.actor.tile();
  crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();assert_ne!(game.actor.tile(),before);
  std::fs::write(output.join("custom-item-art.json"),serde_json::to_string_pretty(&serde_json::json!({"visible_pixels":visible,"recolored_pixels":different,"bag_closed":true,"walked":true})).unwrap()).unwrap();
 }
 #[test]
 fn custom_items_apply_and_consume_their_own_identity() {
  let mut game=FireRedGame::new("PalletTown").unwrap();
  game.party.clear();
  let mut mon=firered_data::Mon::new(&game.pokedex,"CHARIZARD",100,&["SCRATCH"]);
  mon.hp=1;let max_hp=mon.max_hp;assert!(max_hp>36);game.party.push(mon);
  assert!(game.bag.add("CUSTOM_RUNTIME_POTION",2));
  let original=game.bag.count("POTION");
  let message=game.use_bag_item_on_mon("CUSTOM_RUNTIME_POTION",0);
  assert_eq!(game.party[0].hp,36);
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_POTION"),1);
  assert_eq!(game.bag.count("POTION"),original);
  assert!(!message.is_empty());
  game.party[0].hp=max_hp;
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_POTION",0);
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_POTION"),1,"no effect must not consume");
  assert!(game.bag.add("CUSTOM_RUNTIME_CURE",2));
  game.party[0].status=Some(firered_data::battle::StatusCondition::Burn);
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_CURE",0);
  assert!(game.party[0].status.is_none());
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_CURE"),1);
  game.party[0].status=Some(firered_data::battle::StatusCondition::Poison);
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_CURE",0);
  assert!(matches!(game.party[0].status,Some(firered_data::battle::StatusCondition::Poison)));
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_CURE"),1,"custom cure overrides the template");
  assert!(game.bag.add("CUSTOM_RUNTIME_REPEL",2));
  let original_repel=game.bag.count("SUPER_REPEL");
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_REPEL",0);
  assert_eq!(game.repel_steps,200);
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_REPEL"),1);
  assert_eq!(game.bag.count("SUPER_REPEL"),original_repel);
  game.use_bag_item_on_mon("CUSTOM_RUNTIME_REPEL",0);
  assert_eq!(game.bag.count("CUSTOM_RUNTIME_REPEL"),1);
  let db=firered_data::ItemDb::load();
  assert_eq!(db.get("CUSTOM_RUNTIME_POTION").unwrap().display,"Studio Potion");
  assert!(db.icon("CUSTOM_RUNTIME_POTION").is_some());
  let mut held=firered_data::Mon::new(&game.pokedex,"PIKACHU",50,&["THUNDER_SHOCK"]);
  held.held_item=Some("CUSTOM_RUNTIME_LIGHT_BALL".into());
  assert_eq!(crate::battle::held_species_atk_mult(&held,false),200);
  assert_eq!(crate::battle::held_species_atk_mult(&held,true),100);
  held.held_item=Some("CUSTOM_RUNTIME_CHARCOAL".into());
  assert_eq!(crate::battle::held_type_boost(&held,"TYPE_FIRE"),110);
  assert_eq!(crate::battle::held_type_boost(&held,"TYPE_WATER"),100);
  assert_eq!(held.held_item.as_deref(),Some("CUSTOM_RUNTIME_CHARCOAL"));
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  std::fs::write(output.join("item-runtime.json"),serde_json::to_string_pretty(&serde_json::json!({
   "heal":35,"remaining_potion":game.bag.count("CUSTOM_RUNTIME_POTION"),
   "remaining_cure":game.bag.count("CUSTOM_RUNTIME_CURE"),"repel_steps":game.repel_steps,
   "native_inventory_unchanged":true,"ineffective_use_preserves_inventory":true
  })).unwrap()).unwrap();
 }
}
'''

BATTLE_TEST = r'''
#[cfg(test)]
mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn battle_bag_scroll_input_keeps_item_identity(){
  let mut bag=firered_data::Bag::default();for name in ["POTION","ANTIDOTE","BURN_HEAL","ICE_HEAL","AWAKENING","PARALYZE_HEAL","SUPER_POTION","HYPER_POTION","CUSTOM_RUNTIME_POTION"]{assert!(bag.add(name,2));}
  let items=firered_data::ItemDb::shared();let mut state=BattleBag::new();
  let press=|s:&mut BattleBag,key|{let mut input=InputState::new();input.press(key);s.update(&input,&bag,items)};
  for _ in 0..8{press(&mut state,GbButton::Down);}assert_eq!(state.cursor_item(&bag,items).as_deref(),Some("CUSTOM_RUNTIME_POTION"));
  let config=dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32);let mut actual=FrameBuffer::new(config.clone(),Rgba::TRANSPARENT);let mut expected=FrameBuffer::new(config,Rgba::TRANSPARENT);
  draw_battle_bag(&mut actual,&bag,&state);draw_text_shadow_ls(&mut expected,97,90,"Studio Potion",Rgba::new(99,99,99,255),Rgba::new(214,214,206,255),0);
  for(a,b)in actual.data.chunks_exact(4).zip(expected.data.chunks_exact(4)){if b[3]!=0{assert_eq!(a,b);}}
  press(&mut state,GbButton::A);assert_eq!(press(&mut state,GbButton::A),BattleBagAction::Use("CUSTOM_RUNTIME_POTION".into()));
  press(&mut state,GbButton::Down);assert_eq!(press(&mut state,GbButton::A),BattleBagAction::Close);
 }
 #[test] fn authored_bag_labels_reserve_quantity_space() {
  assert_eq!(bag_row_label("POTION"),("POTION".to_string(),150));
  for name in ["Studio Cut","Studio Bolt","A VERY LONG CUSTOM MACHINE DISPLAY NAME"] {
   let (label,x)=bag_row_label(name);assert!(x>=97+latin_width(&label)+4);assert!(x<=199);assert!(latin_width(&label)<=98);
  }
  assert!(bag_row_label("A VERY LONG CUSTOM MACHINE DISPLAY NAME").0.ends_with("..."));
 }

 #[test]
 fn custom_single_battle_accuracy_and_critical_items_match_templates() {
  let d=Pokedex::load();let c=TypeChart::load();
  let run=|seed:u32,species:&str,item:Option<&str>,defender:bool| {
   let party=vec![Mon::new(&d,species,30,&["TACKLE"])];let mut b=Battle::new(&d,party,"PIDGEY",22,seed);
   b.enemy.hp=500;b.enemy.max_hp=500;b.enemy_status=StatusCondition::Sleep(3);
   if defender {b.enemy.held_item=item.map(str::to_owned);}else{b.player.held_item=item.map(str::to_owned);}
   let steps=b.plan_turn(&d,&c,"TACKLE");
   assert_eq!(if defender {b.enemy.held_item.as_deref()}else{b.player.held_item.as_deref()},item);
   let missed=steps.iter().any(|s|matches!(s,Step::Attack{move_name,missed,..} if move_name=="TACKLE"&&*missed));
   let critical=steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="A critical hit!"));
   (b.enemy.hp,missed,critical)
  };
  for (name,species,defender) in [("BRIGHT_POWDER","SNORLAX",true),("LAX_INCENSE","SNORLAX",true),("SCOPE_LENS","SNORLAX",false),("LUCKY_PUNCH","CHANSEY",false),("STICK","FARFETCHD",false)] {
   let custom=format!("CUSTOM_RUNTIME_{name}");let mut plain=0;let mut boosted=0;
   for seed in 0..120u32 {
    let base=run(seed,species,None,defender);let native=run(seed,species,Some(name),defender);
    assert_eq!(run(seed,species,Some(&custom),defender),native,"{name} seed {seed}");
    plain+=if defender {base.1}else{base.2} as usize;boosted+=if defender {native.1}else{native.2} as usize;
   }
   assert!(boosted>plain,"{name} must have a real effect");
   if name=="LUCKY_PUNCH"||name=="STICK" {
    for seed in 0..30 {assert_eq!(run(seed,"SNORLAX",Some(&custom),false),run(seed,"SNORLAX",None,false),"species restriction");}
   }
  }
 }
 #[test]
 fn saved_items_work_in_battle_with_independent_consumption() {
  let dex=Pokedex::load();
  let mut mon=Mon::new(&dex,"CHARIZARD",50,&["SCRATCH"]);mon.hp=1;
  let mut battle=Battle::new(&dex,vec![mon],"RATTATA",5,123);
  battle.player.held_item=Some("CUSTOM_RUNTIME_LEFTOVERS".into());
  battle.player.hp=1;
  let expected=1+(battle.player.max_hp/16).max(1);
  let mut steps=Vec::new();battle.ent_leftovers(true,&mut steps);
  assert_eq!(battle.player.hp,expected);
  assert_eq!(battle.player.held_item.as_deref(),Some("CUSTOM_RUNTIME_LEFTOVERS"));
  battle.player.hp=1;
  battle.player.held_item=Some("CUSTOM_RUNTIME_BERRY".into());
  battle.ent_items(true,false,&mut steps);
  assert_eq!(battle.player.hp,11);
  assert!(battle.player.held_item.is_none());
  assert_eq!(battle.player_last_consumed.as_deref(),Some("CUSTOM_RUNTIME_BERRY"));
  battle.ent_items(true,false,&mut steps);
  assert_eq!(battle.player.hp,11,"consumed berry cannot trigger twice");
  battle.player.held_item=Some("CUSTOM_RUNTIME_CHESTO".into());
  battle.player_status=StatusCondition::Sleep(2);battle.player_nightmare=true;
  battle.ent_items(true,false,&mut steps);
  assert!(matches!(battle.player_status,StatusCondition::None));
  assert!(!battle.player_nightmare);
  assert_eq!(battle.player_last_consumed.as_deref(),Some("CUSTOM_RUNTIME_CHESTO"));
  battle.player.hp=1;
  assert!(battle.bag.add("CUSTOM_RUNTIME_POTION",2));
  let native=battle.bag.count("POTION");
  battle.use_item("CUSTOM_RUNTIME_POTION");
  assert_eq!(battle.item_party.as_ref().unwrap().0,"CUSTOM_RUNTIME_POTION");
  battle.apply_medicine(&dex,"CUSTOM_RUNTIME_POTION",0);
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_POTION"),1);
  assert_eq!(battle.bag.count("POTION"),native);
  assert_eq!(battle.item_party_hp.as_ref().unwrap().2,36);
  for _ in 0..100 {battle.tick_item_party_hp();}
  assert_eq!(battle.player.hp,36);
  battle.player.hp=battle.player.max_hp;
  battle.apply_medicine(&dex,"CUSTOM_RUNTIME_POTION",0);
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_POTION"),1);
  assert!(battle.bag.add("CUSTOM_RUNTIME_CURE",1));
  battle.player_status=StatusCondition::Burn;
  battle.apply_medicine(&dex,"CUSTOM_RUNTIME_CURE",0);
  assert!(matches!(battle.player_status,StatusCondition::None));
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_CURE"),0);
  assert!(battle.bag.add("CUSTOM_RUNTIME_GUARD",2));
  battle.use_item("CUSTOM_RUNTIME_GUARD");
  assert_eq!(battle.player_mist,5);
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_GUARD"),1);
  battle.use_item("CUSTOM_RUNTIME_GUARD");
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_GUARD"),1);
  assert!(battle.bag.add("CUSTOM_RUNTIME_BALL",2));
  battle.is_trainer=true;
  battle.use_item("CUSTOM_RUNTIME_BALL");
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_BALL"),2);
  battle.is_trainer=false;
  battle.use_item("CUSTOM_RUNTIME_BALL");
  assert_eq!(battle.bag.count("CUSTOM_RUNTIME_BALL"),1);
  assert!(matches!(battle.pending_ball.as_ref().unwrap().outcome,firered_data::CatchOutcome::Caught));
  assert!(matches!(crate::ball_anim::BallKind::from_item("CUSTOM_RUNTIME_BALL"),crate::ball_anim::BallKind::Master));
 }
}
'''

# Insert inside the existing UI regression module to reuse its real menu/input helpers.
DOUBLE_TEST = r'''
    #[test]
    fn studio_authored_dialogue_runtime_custom_items_through_double_bag_ui() {
        let d=dex();let c=chart();
        let mut b=at_menu();
        b.player[1].mon.held_item=Some("CUSTOM_RUNTIME_LEFTOVERS".into());
        b.player[1].mon.hp=40;
        b.ent_leftovers(Side::Player,1);
        assert_eq!(b.player[1].mon.hp,52);
        assert_eq!(b.player[1].mon.held_item.as_deref(),Some("CUSTOM_RUNTIME_LEFTOVERS"));
        b.player[1].mon.held_item=Some("CUSTOM_RUNTIME_BERRY".into());
        b.ent_items(Side::Player,1,false);
        assert_eq!(b.player[1].mon.hp,62);
        assert!(b.player[1].mon.held_item.is_none());
        assert_eq!(b.player[1].last_consumed.as_deref(),Some("CUSTOM_RUNTIME_BERRY"));
        b.ent_items(Side::Player,1,false);
        assert_eq!(b.player[1].mon.hp,62);
        b.player[1].mon.held_item=Some("CUSTOM_RUNTIME_BERRY".into());
        b.player[1].mon.hp=200;
        b.ent_items(Side::Player,1,false);
        assert_eq!(b.player[1].mon.held_item.as_deref(),Some("CUSTOM_RUNTIME_BERRY"));
        b.player[1].mon.held_item=None;
        b.bag.add("CUSTOM_RUNTIME_POTION",2);
        b.player[1].mon.hp=40;b.player_party[1].hp=40;
        pick_item(&mut b,"CUSTOM_RUNTIME_POTION");
        assert_eq!(b.item_picking.as_deref(),Some("CUSTOM_RUNTIME_POTION"));
        tap(&mut b,GbButton::Down);tap(&mut b,GbButton::A);
        assert_eq!(b.player[1].mon.hp,75);
        assert_eq!(b.player_party[1].hp,75);
        assert_eq!(b.player[0].mon.hp,200);
        assert_eq!(b.bag.count("CUSTOM_RUNTIME_POTION"),1);
        assert_eq!(b.bag.count("POTION"),3);
        tap(&mut b,GbButton::B);
        let queued=b.pending[0].as_ref().unwrap();
        assert!(queued.is_item);assert_eq!(queued.move_name,"CUSTOM_RUNTIME_POTION");
        assert!(matches!(b.phase,DPhase::Choose{slot:1}));
        b.choose_action(&d,&c,1,"TACKLE",0);
        assert!(matches!(b.phase,DPhase::Resolve));
        assert_eq!(b.bag.count("CUSTOM_RUNTIME_POTION"),1);

        let mut b=at_menu();
        b.bag.add("CUSTOM_RUNTIME_POTION",1);
        pick_item(&mut b,"CUSTOM_RUNTIME_POTION");
        tap(&mut b,GbButton::A);
        assert_eq!(b.bag.count("CUSTOM_RUNTIME_POTION"),1);
        assert!(b.bench_msg.is_some());
        assert!(b.pending[0].is_none());

        let mut b=at_menu();
        b.bag.add("CUSTOM_RUNTIME_GUARD",2);
        pick_item(&mut b,"CUSTOM_RUNTIME_GUARD");
        assert_eq!(b.mist[side_index(Side::Player)],5);
        assert_eq!(b.bag.count("CUSTOM_RUNTIME_GUARD"),1);
        assert_eq!(b.used_item.as_deref(),Some("CUSTOM_RUNTIME_GUARD"));

        let mut b=at_menu();
        b.bag.add("CUSTOM_RUNTIME_BALL",2);
        pick_item_in(&mut b,"CUSTOM_RUNTIME_BALL",1);
        assert!(bag_msg(&b).unwrap().contains("TRAINER blocked"));
        assert_eq!(b.bag.count("CUSTOM_RUNTIME_BALL"),2);
        assert!(b.used_item.is_none());
    }
'''

DOUBLE_ACCURACY_TEST=r'''
    #[test]
    fn studio_authored_dialogue_runtime_evasion_items_in_double_battle() {
        let d=dex();let c=chart();
        let run=|seed:u32,item:Option<&str>| {
            let mut b=session(seed,&["TACKLE"],"MEOWTH");
            b.enemy[0].mon.held_item=item.map(str::to_owned);
            b.enemy[0].mon.hp=300;b.enemy[0].mon.max_hp=300;
            b.choose_action(&d,&c,0,"TACKLE",0);b.choose_action(&d,&c,1,"TACKLE",0);
            assert_eq!(b.enemy[0].mon.held_item.as_deref(),item,"evasion item remains held");
            b.enemy[0].mon.hp as u32
        };
        let mut bare=0;let mut incense=0;let mut powder=0;
        for seed in 0..120u32 {
            bare+=run(seed,None);
            let i=run(seed,Some("LAX_INCENSE"));let p=run(seed,Some("BRIGHT_POWDER"));
            assert_eq!(run(seed,Some("CUSTOM_RUNTIME_LAX_INCENSE")),i,"incense seed {seed}");
            assert_eq!(run(seed,Some("CUSTOM_RUNTIME_BRIGHT_POWDER")),p,"powder seed {seed}");
            incense+=i;powder+=p;
        }
        assert!(incense>bare);assert!(powder>incense);
    }
'''
