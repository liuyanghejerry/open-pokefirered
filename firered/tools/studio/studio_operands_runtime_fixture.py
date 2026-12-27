"""Actual AI item reference must resolve through native acquisition into the bag."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
TEST=r'''
#[cfg(test)]mod studio_operands_runtime {
 use super::*;
 #[test]fn saved_actual_ai_symbol_resolves_to_new_item_in_native_gift_flow(){
  let mut g=FireRedGame::new("Custom_Operand_Test").unwrap();crate::debug_proto::run_script(&mut g,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();assert!(g.dialogue.is_some());
  for _ in 0..600 {if g.var_value("VAR_STUDIO_OPERAND_DONE")==1&&g.script_run.is_none(){break;}crate::debug_proto::run_script(&mut g,"tap A\nstep 10\n").unwrap();}
  assert_eq!(g.var_value("VAR_STUDIO_OPERAND_DONE"),1);assert_eq!(g.bag.count("STUDIO_OPERAND_TOKEN"),1);assert!(!g.script_lock);
 }
}
'''
