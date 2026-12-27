import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
def plan(op):
 import studio_trade_runtime_fixture
 result=studio_trade_runtime_fixture.plan(op,True);name='Studio_Runtime_Trade'
 texts=dict(question='Trade with me?',thanks='Trade complete.',after='Already traded.',declined='Trade cancelled.',wrong='Wrong species.')
 args=dict(trade='9')
 for key,value in texts.items():
  args[key]=name+'_Text_'+key;result['operations'].append(op('text.create',args[key],value=value))
 result['operations'] += [op('script.trade',name,**args),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=name)]
 return result
TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 fn drive(g:&mut FireRedGame,s:&str){crate::debug_proto::run_script(g,s).unwrap();}
 fn start(g:&mut FireRedGame){drive(g,"teleport 4,10\ntap LEFT\ntap A\nstep 40\n");}
 fn choice(g:&mut FireRedGame){for _ in 0..100 {if g.dialogue.as_ref().is_some_and(|d|d.awaiting_choice()){return;}drive(g,"tap A\nstep 4\n");}panic!("missing choice");}
 fn close(g:&mut FireRedGame){for _ in 0..100 {if g.dialogue.is_none()&&g.script_run.is_none(){assert!(!g.script_lock);return;}drive(g,"tap A\nstep 4\n");}panic!("script did not release");}
 fn text(g:&FireRedGame)->String{g.dialogue.as_ref().expect("dialogue").text()}
 fn fresh(species:&str)->FireRedGame{let mut g=FireRedGame::new("PalletTown").unwrap();g.party=vec![firered_data::Mon::new(&g.pokedex,species,22,&["TACKLE"])];g}
 #[test] fn saved_trade_npc_all_branches(){
  for mode in ["decline","cancel","wrong","success"] {
   let mut g=fresh(if mode=="wrong"{"BULBASAUR"}else{"PIKACHU"});start(&mut g);choice(&mut g);
   if mode=="decline" {drive(&mut g,"tap B\nstep 40\n");assert!(text(&g).contains("cancelled"));close(&mut g);start(&mut g);choice(&mut g);continue;}
   drive(&mut g,"tap A\nstep 100\n");assert!(g.menu.is_some(),"party opens");
   drive(&mut g,if mode=="cancel"{"tap B\nstep 40\n"}else{"tap A\nstep 40\n"});
   if mode=="cancel"||mode=="wrong" {assert!(text(&g).contains(if mode=="cancel"{"cancelled"}else{"Wrong"}));assert_eq!(g.party[0].species,if mode=="wrong"{"BULBASAUR"}else{"PIKACHU"});close(&mut g);start(&mut g);choice(&mut g);continue;}
   let mut saw_scene=g.script_overlay_kind()==Some("trade");
   for _ in 0..1200 {saw_scene |= g.script_overlay_kind()==Some("trade");if g.party[0].species=="RATTATA" {break;}drive(&mut g,"step 1\n");}
   assert!(saw_scene,"trade animation ran");assert_eq!(g.party[0].species,"RATTATA");assert_eq!(g.party[0].nickname,"WHISK");assert_eq!(g.party[0].level,22);
   drive(&mut g,"step 100\n");assert!(text(&g).contains("complete"));close(&mut g);start(&mut g);assert!(text(&g).contains("Already"));assert!(g.menu.is_none());close(&mut g);
  }
 }
}
'''
