import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import test_studio_ability_batch
import firered_studio as studio
import studio_content_tools as content

class AbilityRemovalTests(unittest.TestCase):
 def setUp(self):
  test_studio_ability_batch.AbilityBatchTests.setUp(self)
  content.save_batch(test_studio_ability_batch.AbilityBatchTests.plan(self)['drafts'])
  self.saved={n:(self.root/'assets'/n).read_bytes() for n in self.before}
 def tearDown(self):test_studio_ability_batch.AbilityBatchTests.tearDown(self)
 def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def removal(self):return self.op('record.remove','abilities:CUSTOM_FOCUS')
 def migration(self):return content.preview(dict(operations=[self.op('record.patch','species:RATTATA',path=['abilities'],value=['RUN_AWAY','GUTS']),self.removal()]))
 def test_references_and_atomic_migration_keep_runtime_definition(self):
  with self.assertRaisesRegex(ValueError,'引用'):content.preview(dict(operations=[self.removal()]))
  original=studio.read_record('abilities','CUSTOM_FOCUS')['value']
  proposal=self.migration();content.save_batch(list(reversed(proposal['drafts'])))
  saved=studio.read_record('abilities','CUSTOM_FOCUS')['value']
  self.assertEqual(saved,{**original,'studio_retired':True})
  self.assertNotIn('CUSTOM_FOCUS',studio.field_choices()['abilities'])
  self.assertNotIn('CUSTOM_FOCUS',[r['id'] for r in studio.records('abilities')])
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.patch','species:RATTATA',path=['abilities'],value=['CUSTOM_FOCUS','NONE'])]))
  with self.assertRaises((ValueError,FileExistsError)):content.preview(dict(operations=[self.op('ability.create','CUSTOM_FOCUS',value=original)]))
  record=studio.read_record('abilities','CUSTOM_FOCUS')
  with self.assertRaises(ValueError):studio.save_record('abilities','CUSTOM_FOCUS',original,record['revision'])
 def test_late_retirement_failure_rolls_back_migration(self):
  proposal=self.migration();save=studio.studio_record_removal.save
  def fail(*args,**kwargs):raise OSError('retirement write failed')
  with patch.object(studio.studio_record_removal,'save',side_effect=fail):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  for n,raw in self.saved.items():self.assertEqual((self.root/'assets'/n).read_bytes(),raw)
 def test_reference_added_after_preview_blocks_save(self):
  proposal=self.migration()
  record=studio.read_record('species','PIKACHU');record['value']['abilities']=['CUSTOM_FOCUS','NONE'];studio.save_record('species','PIKACHU',record['value'],record['revision'])
  before=(self.root/'assets/editor/abilities.json').read_bytes()
  with self.assertRaises((ValueError,FileExistsError)):content.save_batch(proposal['drafts'])
  self.assertEqual((self.root/'assets/editor/abilities.json').read_bytes(),before)
 def test_native_removal_rejected(self):
  with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('record.remove','abilities:INTIMIDATE')]))
if __name__=='__main__':unittest.main()
