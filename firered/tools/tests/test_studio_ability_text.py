import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_record_removal as removal

class AbilityTextTests(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name);(self.root/'assets/summary').mkdir(parents=True)
  self.path=self.root/'assets/summary/ability_text.json';self.path.write_text(json.dumps({'OVERGROW':'Ups GRASS moves in a pinch.','BLAZE':'Ups FIRE moves in a pinch.'}))
  self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
 def tearDown(self):self.patch.stop();self.tmp.cleanup()
 def test_patch_saved_to_runtime_resource_and_stale_rejected(self):
  plan=dict(operations=[dict(tool='record.patch',target='ability-text:OVERGROW',args_json=json.dumps(dict(path=[],value='Boosts GRASS at low HP.')))])
  with patch.object(studio,'field_choices',return_value={}):
   before=self.path.read_bytes();proposal=content.preview(plan);self.assertEqual(self.path.read_bytes(),before)
   content.save_batch(proposal['drafts']);saved=json.loads(self.path.read_text());self.assertEqual(saved['OVERGROW'],'Boosts GRASS at low HP.');self.assertEqual(saved['BLAZE'],'Ups FIRE moves in a pinch.')
   with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
 def test_single_line_and_fixed_identity(self):
  for text in ('','A'*33,'line\nbreak','tab\there',None):
   with self.assertRaises(ValueError):studio.validate_record_value('ability-text','old',text)
  with patch.object(studio,'field_choices',return_value={}):
   with self.assertRaises(ValueError):studio.read_record('ability-text','NEW_ABILITY')
 def test_non_gameplay_editors_do_not_load_entity_catalogs(self):
  with patch.object(studio,'table_root',side_effect=AssertionError('Unexpected entity catalog access')):
   for table,value in [('ability-text','Boosts GRASS at low HP.'),('texts',{'text':'POTION'}),('menus',{'labels':['TACKLE']}),('assets',{'name':'PIKACHU'})]:
    removal.reject_retired_references(studio,table,value)
 def test_gameplay_editors_keep_all_retirement_guards(self):
  with patch.object(removal.studio_item_removal,'reject_retired') as items,patch.object(removal.studio_move_removal,'reject_retired') as moves,patch.object(removal.studio_species_removal,'reject_retired') as species:
   value={'party':[]}
   removal.reject_retired_references(studio,'trainers',value)
   for guard in (items,moves,species):guard.assert_called_once_with(studio,value)
if __name__=='__main__':unittest.main()
