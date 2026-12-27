import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
ROOM='CeladonCity_GameCorner_PrizeRoom'
class PrizeTests(unittest.TestCase):
 def setUp(self):
  self.original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir();(self.root/'crates').symlink_to(self.original/'crates')
  for p in (self.original/'assets').iterdir():
   if p.name in ('editor','text','scripts'):shutil.copytree(p,self.root/'assets'/p.name)
   elif p.name in ('prizes.json','pokedex.json','trainers.json','items.json','item_icons.json'):shutil.copy2(p,self.root/'assets'/p.name)
   else:(self.root/'assets'/p.name).symlink_to(p)
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.temp.cleanup()
 def plan(self,value):return content.preview(dict(operations=[dict(tool='prizes.replace',target=ROOM,args_json=json.dumps(value))]))
 def test_native_order_resources_and_replacement_save(self):
  p=self.root/'assets/prizes.json';raw=p.read_bytes();r=studio.read_record('prizes',ROOM);v=r['value'];self.assertEqual(v['order']['mons'][0],'ABRA');self.assertEqual(len(r['resources']['cards']),15)
  v['mons'].pop('ABRA');v['mons']['RATTATA']=dict(coins=123,level=17);v['order']['mons'][0]='RATTATA';v['items']['SMOKE_BALL']=321
  proposal=self.plan(v);self.assertEqual(p.read_bytes(),raw);content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('prizes',ROOM)['value'],v)
  with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
 def test_invalid_values_and_mismatched_order_never_write(self):
  p=self.root/'assets/prizes.json';before=p.read_bytes();base=studio.read_record('prizes',ROOM)['value']
  for coins in [0,10000,True,'100']:
   v=copy.deepcopy(base);v['items']['SMOKE_BALL']=coins
   with self.assertRaises(ValueError):self.plan(v)
  for level in [0,101,True]:
   v=copy.deepcopy(base);v['mons']['ABRA']['level']=level
   with self.assertRaises(ValueError):self.plan(v)
  v=copy.deepcopy(base);v['order']['mons'].append('ABRA')
  with self.assertRaises(ValueError):self.plan(v)
  v=copy.deepcopy(base);v['order']['mons'].pop()
  with self.assertRaises(ValueError):self.plan(v)
  v=copy.deepcopy(base);v['tms']['POTION']=100;v['order']['tms'].append('POTION')
  with self.assertRaises(ValueError):self.plan(v)
  self.assertEqual(p.read_bytes(),before)
 def test_empty_counter_valid_and_retired_prizes_reject(self):
  v=studio.read_record('prizes',ROOM)['value'];v['mons']={};v['order']['mons']=[];content.save_batch(self.plan(v)['drafts']);self.assertEqual(studio.read_record('prizes',ROOM)['value']['mons'],{})
  v['mons']['NOT_REAL']=dict(coins=1,level=1);v['order']['mons']=['NOT_REAL']
  with self.assertRaises(ValueError):self.plan(v)
 def test_same_batch_item_creation_reference_guard_migration_and_rollback(self):
  args=dict(template='POTION',changes=dict(display='PRIZE TONIC'));new=dict(tool='item.create',target='STUDIO_PRIZE_TONIC',args_json=json.dumps(args));v=studio.read_record('prizes',ROOM)['value'];v['items']['STUDIO_PRIZE_TONIC']=55;v['order']['items'].append('STUDIO_PRIZE_TONIC')
  plan=dict(operations=[new,dict(tool='prizes.replace',target=ROOM,args_json=json.dumps(v))]);proposal=content.preview(plan);paths=[self.root/'assets'/n for n in ('items.json','item_icons.json','prizes.json')];before=[p.read_bytes() for p in paths];save=studio.save_record
  def fail(table,*args,**kw):
   if table=='prizes':raise OSError('late failure')
   return save(table,*args,**kw)
  with patch.object(studio,'save_record',side_effect=fail):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  self.assertEqual([p.read_bytes() for p in paths],before);content.save_batch(proposal['drafts'])
  self.assertTrue(any('prizes.json' in s for s in studio.studio_record_removal.studio_item_removal.references(studio,'STUDIO_PRIZE_TONIC')))
  with self.assertRaisesRegex(ValueError,'仍被引用'):content.preview(dict(operations=[dict(tool='record.remove',target='items:STUDIO_PRIZE_TONIC',args_json='{}')]))
if __name__=='__main__':unittest.main()
