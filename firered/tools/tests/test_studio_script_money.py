"""Currency operand validation for structural and legacy parameter editing."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio
import studio_content_tools as content
import studio_script_flow as flow
import test_studio_new_game as fixtures
class MoneyTests(unittest.TestCase):
 setUp=fixtures.NewGameTests.setUp
 tearDown=fixtures.NewGameTests.tearDown
 def test_full_word_amount_forms_and_invalid_tokens(self):
  for op in flow.MONEY_COMMANDS:
   for amount in ['0','65535','65536','100000','999999','4294967295','0xFFFFFFFF','0X11170','VAR_STUDIO_COST']:
    for ignore in [[],['0'],['1'],['255'],['TRUE'],['FALSE']]:flow.validate_money(op,[amount,*ignore])
   for args in [[],['-1'],['4294967296'],['0x100000000'],['1.5'],['1e5'],['MISSING'],['VAR_'],['100','-1'],['100','256'],['100','MISSING'],['100','0','extra']]:
    with self.subTest(op=op,args=args),self.assertRaises(ValueError):flow.validate_money(op,args)
   self.assertEqual(flow.commands(studio.ROOT)[op]['arities'],[1,2])
 def test_structural_ai_preview_save_and_invalid_write_preservation(self):
  op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
  stmts={'Studio_Money':[['addmoney',['100000']],['checkmoney',['70000','FALSE']],['removemoney',['0x11170']],['end',[]]]}
  content.save_batch(content.preview(dict(operations=[op('script.program','Studio_Money',stmts=stmts)]))['drafts']);r=studio.read_record('scripts','Studio_Money');self.assertEqual(r['value']['stmts'],stmts)
  p=studio.table_root('scripts')[0];before=p.read_bytes();v=copy.deepcopy(r['value']);v['stmts']['Studio_Money'][0][1][0]='4294967296'
  with self.assertRaisesRegex(ValueError,'金钱'):studio.save_record('scripts','Studio_Money',v,r['revision'])
  self.assertEqual(p.read_bytes(),before)
 def test_legacy_parameter_patch_shares_amount_validation(self):
  key,label,index=next((key,label,i) for key,value in studio.table_root('scripts')[3].items() for label,rows in value['stmts'].items() for i,(op,args) in enumerate(rows) if op=='checkmoney')
  r=studio.read_record('scripts',key);v=copy.deepcopy(r['value']);v['stmts'][label][index][1][0]='70000';studio.save_record('scripts',key,v,r['revision']);r=studio.read_record('scripts',key);p=studio.table_root('scripts')[0];before=p.read_bytes();v=copy.deepcopy(r['value']);v['stmts'][label][index][1][0]='-1'
  with self.assertRaisesRegex(ValueError,'金钱'):studio.save_record('scripts',key,v,r['revision'])
  self.assertEqual(p.read_bytes(),before)
if __name__=='__main__':unittest.main()
