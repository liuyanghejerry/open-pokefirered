"""Full-word currency cases and visible NPC purchase/reward flow."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
CASES=[
 ('addmoney',0,['65536'],65536,7),
 ('addmoney',1000,['4294967295','0'],999999,7),
 ('addmoney',1,['0xFFFFFFFF'],999999,7),
 ('addmoney',123,['0'],123,7),
 ('removemoney',200000,['100000'],100000,7),
 ('removemoney',200000,['4294967295'],0,7),
 ('checkmoney',65536,['70000','FALSE'],65536,0),
 ('checkmoney',70000,['70000'],70000,1),
 ('checkmoney',999999,['4294967295'],999999,0),
 ('addmoney',5000,['100000','TRUE'],5000,7),
 ('removemoney',100000,['100000','1'],100000,7),
 ('checkmoney',100000,['100000','TRUE'],100000,7),
 ('addmoney',1000,['VAR_STUDIO_CURRENCY'],66535,7),
 ('removemoney',100000,['VAR_STUDIO_CURRENCY'],34465,7),
 ('checkmoney',65534,['VAR_STUDIO_CURRENCY'],65534,0),
 ('addmoney',3,['100000','FALSE'],100003,7),
 ('addmoney',123,['100000','255'],123,7),
 ('removemoney',100000,['0X11170','0'],30000,7),
]
TEST=r'''
#[cfg(test)]mod studio_script_money_runtime {
 use super::*;
 fn settle(g:&mut FireRedGame){for _ in 0..160{g.update(&InputState::new());}}
 fn interact(g:&mut FireRedGame){crate::debug_proto::run_script(g,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();}
 fn close(g:&mut FireRedGame){crate::debug_proto::run_script(g,"tap A\nstep 60\n").unwrap();}
 fn out()->std::path::PathBuf{std::env::var("STUDIO_RUNTIME_OUT").unwrap().into()}
 #[test]fn full_word_currency_boundaries_and_ignore_flags(){
  for (index,before,after,result) in CASE_EXPECTATIONS {
   let mut g=FireRedGame::new("Route1").unwrap();g.money=before;g.vars.set("VAR_RESULT",7);g.vars.set("VAR_STUDIO_CURRENCY",65535);
   assert!(g.start_object_script(&format!("Studio_Money_Case_{index}"),None));settle(&mut g);
   assert_eq!(g.money,after,"case {index}");assert_eq!(g.vars.get("VAR_RESULT"),result,"case {index}");
  }
 }
 #[test]fn actual_codex_npc_awards_large_reward_charges_hex_fee_once_and_persists(){
  let mut g=FireRedGame::new("Custom_AI_Money").unwrap();g.money=5000;interact(&mut g);
  assert_eq!(g.money,35000);assert!(g.has_flag("FLAG_STUDIO_MONEY_REWARDED"));assert!(g.dialogue.as_ref().unwrap().text().contains("Entry approved"));assert!(g.money_box.is_some());
  let mut f=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT);g.draw(&mut f);f.save_png(&out().join("approved-money-box.png")).unwrap();close(&mut g);assert!(g.has_flag("FLAG_STUDIO_MONEY_DONE"));assert!(!g.script_lock);assert!(g.money_box.is_none());
  let path=out().join("money-save.json");g.save_to_file(&path).unwrap();let mut restored=FireRedGame::load_from_file(&path).unwrap();assert_eq!(restored.money,35000);interact(&mut restored);assert_eq!(restored.money,35000);close(&mut restored);assert!(!restored.script_lock);
 }
 #[test]fn actual_codex_npc_rejects_insufficient_balance_above_halfword_boundary(){
  let mut g=FireRedGame::new("Custom_AI_Money").unwrap();g.money=65536;g.set_flag_value("FLAG_STUDIO_MONEY_REWARDED",true);interact(&mut g);
  assert_eq!(g.money,65536);assert!(g.dialogue.as_ref().unwrap().text().contains("Need 70000"));assert!(!g.has_flag("FLAG_STUDIO_MONEY_DONE"));
  let mut f=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::TRANSPARENT);g.draw(&mut f);f.save_png(&out().join("insufficient-money-box.png")).unwrap();close(&mut g);assert!(!g.script_lock);assert!(g.money_box.is_none());
 }
 const CASE_EXPECTATIONS:&[(usize,u32,u32,u16)]=&[CASE_ROWS];
}
'''
def runtime_test():
 rows=','.join(f'({i},{before},{after},{result})' for i,(op,before,args,after,result) in enumerate(CASES))
 return TEST.replace('for (index,before,after,result) in CASE_EXPECTATIONS','for &(index,before,after,result) in CASE_EXPECTATIONS').replace('CASE_ROWS',rows)
def seed(studio,content):
 import json
 operations=[]
 for i,(op,before,args,after,result) in enumerate(CASES):
  name=f'Studio_Money_Case_{i}';operations.append(dict(tool='script.program',target=name,args_json=json.dumps(dict(stmts={name:[[op,args],['end',[]]]}))))
 content.save_batch(content.preview(dict(operations=operations))['drafts'])
