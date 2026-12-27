import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op,new=False,new_mail=False):
 mail=[op('mail.create','1',words=['HELLO','A','HEALTHY','JYNX','!','BE','KIND','TO','IT'])] if new_mail else [op('record.patch','trade-mail:0',path=['words',0],value='HELLO')]
 changes=dict(species='RATTATA',requested_species='PIKACHU',nickname='WHISK',ot_name='ALICE',ot_gender='FEMALE',conditions=[11,180,33,44,55],sheen=66,ability_num=1,held_item='FAB_MAIL',mail_num=1 if new_mail else 0,ivs=[31]*6)
 if new:return dict(operations=mail+[op('trade.create','9',template='8',name='INGAME_TRADE_STUDIO',changes=changes)])
 return dict(operations=mail+[op('record.patch','trades:8',path=[key],value=value) for key,value in changes.items()])
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn edited_trade_creates_and_exchanges_requested_mon() {
  let mut game=FireRedGame::new("PalletTown").unwrap();game.party=vec![firered_data::Mon::new(&game.pokedex,"PIKACHU",22,&["THUNDER_SHOCK"])];
  game.vars.set("VAR_0x8004",8);
  assert_eq!(game.value_special("GetInGameTradeSpeciesInfo"),game.pokedex.national_no("PIKACHU"));
  game.create_in_game_trade_mon(8,0);game.finish_in_game_trade(8,0);
  let mon=&game.party[0];assert_eq!(mon.species,"RATTATA");assert_eq!(mon.nickname,"WHISK");assert_eq!(mon.ot_name,"ALICE");assert_eq!(mon.level,22);assert_eq!(mon.ivs,[31;6]);assert_eq!(mon.held_item.as_deref(),Some("FAB_MAIL"));assert!(mon.traded);
  assert_eq!(mon.ot_female,Some(true));assert_eq!([mon.cool,mon.beauty,mon.cute,mon.smart,mon.tough,mon.sheen],[11,180,33,44,55,66]);
  assert_eq!(mon.mail.as_ref().unwrap().words,vec!["HELLO","A","HEALTHY","JYNX","!","BE","KIND","TO","IT"]);
  assert_eq!(mon.mail.as_ref().unwrap().author.as_deref(),Some("ALICE"));
  game.read_held_mail(0);assert_eq!(game.mail_view.as_ref().unwrap().author,"ALICE");assert_eq!(game.mail_view.as_ref().unwrap().words.len(),9);
  crate::debug_proto::run_script(&mut game,"step 20\n").unwrap();
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("mail.png").display())).unwrap();
  game.mail_view=None;game.menu=None;
  let save=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap()).join("trade-save.json");game.save_to_file(&save).unwrap();
  let loaded=FireRedGame::load_from_file(&save).unwrap();assert_eq!(loaded.party[0],game.party[0]);
  let mon=&game.party[0];
  let mut old=serde_json::to_value(mon).unwrap();for key in ["ot_female","cool","cute","smart","tough","sheen"]{old.as_object_mut().unwrap().remove(key);}
  let legacy:firered_data::Mon=serde_json::from_value(old).unwrap();assert_eq!(legacy.ot_female,None);assert_eq!(legacy.sheen,0);
  let mut feebas=mon.clone();feebas.species="FEEBAS".into();feebas.held_item=None;assert_eq!(firered_data::Growth::load().evolve_normal_target(&feebas).as_deref(),Some("MILOTIC"));
  let mut evolved=mon.clone();firered_data::Growth::load().evolve_to(&mut evolved,&game.pokedex,"RATICATE");
  assert_eq!(evolved.ot_name,"ALICE");assert_eq!(evolved.ot_female,Some(true));assert_eq!(evolved.nickname,"WHISK");assert_eq!(evolved.beauty,180);assert_eq!(evolved.sheen,66);assert_eq!(evolved.mail,mon.mail);
  assert_eq!(mon.ability.as_deref(),Some("GUTS"));assert!(game.notice.as_deref().unwrap().contains("ALICE sent over WHISK"));
 }
}
'''
