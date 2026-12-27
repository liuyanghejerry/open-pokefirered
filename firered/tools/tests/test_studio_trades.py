import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
class TradeTests(unittest.TestCase):
 def setUp(self):
  original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
  for src in (original/'assets').iterdir():
   dst=self.root/'assets'/src.name
   if src.name=='ingame_trades.json':shutil.copy2(src,dst)
   else:dst.symlink_to(src)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start();self.path=self.root/'assets/ingame_trades.json';self.before=self.path.read_bytes()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def op(self,id,field,value):return dict(tool='record.patch',target='trades:'+str(id),args_json=json.dumps(dict(path=[field],value=value)))
 def test_native_records_valid_and_pictures(self):
  for key,value in studio.table_root('trades')[3].items():
   studio.validate_record_value('trades',value,value);record=studio.read_record('trades',key);self.assertEqual(len(record['resources']['cards']),2)
 def test_batch_edit_preserves_other_trades_and_versions(self):
  ops=[self.op(0,'species','PIKACHU'),self.op(0,'requested_species','RATTATA'),self.op(0,'nickname','SPARK'),self.op(0,'ot_name','ALICE')]
  proposal=content.preview(dict(operations=ops));self.assertEqual(self.path.read_bytes(),self.before);content.save_batch(proposal['drafts'])
  old=json.loads(self.before);saved=json.loads(self.path.read_text());old['trades']['0'].update(species='PIKACHU',requested_species='RATTATA',nickname='SPARK',ot_name='ALICE');self.assertEqual(saved,old)
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
 def test_create_append_and_conflict(self):
  operation=dict(tool='trade.create',target='9',args_json=json.dumps(dict(template='8',name='INGAME_TRADE_STUDIO',changes=dict(species='PIKACHU',requested_species='RATTATA',nickname='SPARK',ot_name='ALICE'))))
  proposal=content.preview(dict(operations=[operation]));self.assertEqual(self.path.read_bytes(),self.before);content.save_batch(proposal['drafts'])
  saved=json.loads(self.path.read_text());old=json.loads(self.before);self.assertEqual(saved['count'],10);self.assertEqual({k:v for k,v in saved['trades'].items() if k!='9'},old['trades']);self.assertEqual(saved['trades']['9']['name'],'INGAME_TRADE_STUDIO')
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
  other=copy.deepcopy(operation);other['target']='10'
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[other]))
 def test_create_rejects_bad_identity_and_pending_duplicate(self):
  def op(id,name):return dict(tool='trade.create',target=id,args_json=json.dumps(dict(template='8',name=name)))
  for id,name in [('09','INGAME_TRADE_X'),('-1','INGAME_TRADE_X'),('65536','INGAME_TRADE_X'),('9','BAD'),('0','INGAME_TRADE_X')]:
   with self.subTest(id=id,name=name),self.assertRaises((ValueError,FileExistsError)):content.preview(dict(operations=[op(id,name)]))
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[op('9','INGAME_TRADE_DUP'),op('10','INGAME_TRADE_DUP')]))
  self.assertEqual(self.path.read_bytes(),self.before)
 def test_trade_script_create_and_save_with_new_record(self):
  scripts=self.root/'assets/scripts';origin=scripts.resolve();scripts.unlink();shutil.copytree(origin,scripts)
  def operation(tool,target,args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  texts=dict(question='Trade_Text_DoYouHaveMonWouldYouTradeForMon',thanks='Trade_Text_Thanks',after='Trade_Text_HasTradedMonGrownStronger',declined='Trade_Text_WellIfYouDontWantTo',wrong='Trade_Text_ThisIsntMon')
  ops=[operation('trade.create','9',dict(template='8',name='INGAME_TRADE_SCRIPT')),operation('script.trade','Studio_Trade_Test',dict(trade='9',**texts))]
  proposal=content.preview(dict(operations=ops));content.save_batch(proposal['drafts'])
  saved=studio.read_record('scripts','Studio_Trade_Test')['value'];rows=saved['stmts']['Studio_Trade_Test']
  self.assertIn(['setvar',['VAR_0x8008','9']],rows)
  self.assertIn(['goto_if_ge',['VAR_0x8004','6','Studio_Trade_Test_Declined']],rows)
  self.assertIn(['goto_if_ne',['VAR_RESULT','VAR_0x8009','Studio_Trade_Test_Wrong']],rows)
  self.assertGreater(next(i for i,r in enumerate(rows) if r[0]=='setflag'),next(i for i,r in enumerate(rows) if r==['special',['DoInGameTradeScene']]))
  with self.assertRaises(ValueError):content.preview(dict(operations=[operation('script.trade','Studio_Trade_Missing',dict(trade='99',**texts))]))
  with self.assertRaises(ValueError):content.preview(dict(operations=[operation('script.trade','Studio_Trade_BadText',dict(trade='9',**dict(texts,question='MISSING_TEXT')))]))
 def test_remove_unused_trade_preserves_numbering_and_native_rows(self):
  op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
  plan=content.preview(dict(operations=[op('trade.create','9',template='8',name='INGAME_TRADE_DELETE'),op('trade.create','10',template='8',name='INGAME_TRADE_KEEP')]))
  content.save_batch(plan['drafts'])
  deletion=content.preview(dict(operations=[op('record.remove','trades:9')]))
  content.save_batch(deletion['drafts'])
  saved=json.loads(self.path.read_text());self.assertNotIn('9',saved['trades']);self.assertEqual(saved['trades']['10']['name'],'INGAME_TRADE_KEEP');self.assertEqual(saved['count'],10)
  for k,v in json.loads(self.before)['trades'].items():self.assertEqual(saved['trades'][k],v)
  with self.assertRaises(ValueError):content.preview(dict(operations=[op('record.remove','trades:0')]))
 def test_trade_deletion_rejects_references_and_accepts_final_unbind(self):
  self.test_trade_script_create_and_save_with_new_record()
  op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[op('record.remove','trades:9')]))
  deletion=content.preview(dict(operations=[op('record.remove','scripts:Studio_Trade_Test'),op('record.remove','trades:9')]))
  content.save_batch(deletion['drafts']);self.assertNotIn('9',studio.table_root('trades')[3]);self.assertNotIn('Studio_Trade_Test',studio.table_root('scripts')[3])
 def test_trade_reference_scan_follows_calls_and_symbolic_or_hex_ids(self):
  op=dict(tool='trade.create',target='9',args_json=json.dumps(dict(template='8',name='INGAME_TRADE_REF')))
  content.save_batch(content.preview(dict(operations=[op]))['drafts'])
  def program(name,rows):return dict(stmts={name:rows})
  helper=program('Trade_Helper',[['special',['CreateInGameTradePokemon']],['return',[]]])
  for literal in ('9','0x9','INGAME_TRADE_REF'):
   caller=program('Trade_Caller',[['setvar',['VAR_0x8004',literal]],['call',['Trade_Helper']],['end',[]]])
   refs=studio.studio_trades.references(studio,'9',{('scripts','Trade_Helper'):helper,('scripts','Trade_Caller'):caller})
   self.assertTrue(any('Trade_Caller' in r for r in refs),literal)
  unrelated=program('Unrelated',[['setvar',['VAR_0x8004','9']],['end',[]]])
  self.assertFalse(studio.studio_trades.references(studio,'9',{('scripts','Unrelated'):unrelated}))
 def test_mail_template_edit_and_trade_reference_validation(self):
  path=self.root/'assets/ingame_trade_mail.json';raw=path.read_bytes();path.unlink();path.write_bytes(raw)
  mail=studio.read_record('trade-mail','0');value=copy.deepcopy(mail['value']);value['words'][0]='HELLO'
  studio.save_record('trade-mail','0',value,mail['revision']);self.assertEqual(studio.read_record('trade-mail','0')['value'],value)
  old=studio.read_record('trades','8');value=copy.deepcopy(old['value']);value.update(held_item='FAB_MAIL',mail_num=0)
  studio.save_record('trades','8',value,old['revision'])
  for changes in [dict(mail_num=1),dict(held_item='ORAN_BERRY')]:
   with self.assertRaises(ValueError):studio.studio_trades.validate(studio,value,dict(value,**changes))
  for words in [['A']*8,['X'*17]*9,['A\nB']*9]:
   with self.assertRaises(ValueError):studio.validate_record_value('trade-mail',mail['value'],dict(words=words))
 def test_invalid_fields_rejected(self):
  record=studio.read_record('trades','0')
  for field,value in [('species','NONE'),('requested_species','BAD'),('held_item','BAD'),('nickname','X'*11),('ot_name','X'*8),('ot_gender','UNKNOWN'),('ivs',[32]*6),('conditions',[256]*5),('ability_num',2),('name','OTHER'),('personality',-1),('ot_id',True)]:
   bad=copy.deepcopy(record['value']);bad[field]=value
   with self.subTest(field=field),self.assertRaises(ValueError):studio.save_record('trades','0',bad,record['revision'])
  self.assertEqual(self.path.read_bytes(),self.before)
 def test_batch_second_write_failure_rolls_back(self):
  proposal=content.preview(dict(operations=[self.op(0,'nickname','FIRST'),self.op(8,'nickname','SECOND')]))
  write=studio.write_checked;count=0
  def fail(*args):
   nonlocal count
   count+=1
   if count==2:raise OSError('second write')
   return write(*args)
  with patch.object(studio,'write_checked',side_effect=fail),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual(self.path.read_bytes(),self.before)
if __name__=='__main__':unittest.main()
