import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import test_studio_species
import firered_studio as studio
import studio_content_tools as content

class AbilityBatchTests(unittest.TestCase):
 def setUp(self):
  test_studio_species.SpeciesTests.setUp(self)
  self.before['editor/abilities.json']=(self.root/'assets/editor/abilities.json').read_bytes()
 def tearDown(self):test_studio_species.SpeciesTests.tearDown(self)
 def plan(self):
  value=dict(display='FOCUS',description='Raises special defense on entry.',on_entry=[dict(stat='sp_def',stages=3)])
  def op(tool,target,args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  return content.preview(dict(operations=[op('ability.create','CUSTOM_FOCUS',dict(value=value)),op('record.patch','species:RATTATA',dict(path=['abilities'],value=['CUSTOM_FOCUS','NONE']))]))
 def test_create_assign_atomic_reversed_save_and_reload(self):
  proposal=self.plan()
  for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
  content.save_batch(list(reversed(proposal['drafts'])))
  self.assertEqual(studio.read_record('species','RATTATA')['value']['abilities'][0],'CUSTOM_FOCUS')
  self.assertEqual(studio.read_record('abilities','CUSTOM_FOCUS')['value']['on_entry'],[dict(stat='sp_def',stages=3)])
  self.assertIn('CUSTOM_FOCUS',studio.field_choices()['abilities'])
 def test_late_species_failure_restores_ability_library(self):
  proposal=self.plan();save=studio.save_record
  def fail(table,*args,**kwargs):
   if table=='species':raise OSError('late species failure')
   return save(table,*args,**kwargs)
  with patch.object(studio,'save_record',side_effect=fail):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
 def new_species_plan(self,ability='CUSTOM_FOCUS'):
  value=dict(display='FOCUS',description='Raises special defense on entry.',on_entry=[dict(stat='sp_def',stages=3)])
  def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
  return content.preview(dict(operations=[op('ability.create','CUSTOM_FOCUS',value=value),op('species.create','CUSTOM_FOCUS_MOUSE',template='RATTATA',changes=dict(abilities=[ability,'NONE']))]))
 def test_create_ability_and_species_in_one_batch(self):
  proposal=self.new_species_plan()
  for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
  content.save_batch(list(reversed(proposal['drafts'])))
  self.assertEqual(studio.read_record('species','CUSTOM_FOCUS_MOUSE')['value']['abilities'],['CUSTOM_FOCUS','NONE'])
  self.assertIn('CUSTOM_FOCUS_MOUSE',json.loads((self.root/'assets/growth.json').read_text())['learnsets'])
 def test_new_species_unknown_ability_rejected(self):
  with self.assertRaises(ValueError):self.new_species_plan('MISSING')
  for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
 def test_new_species_partial_save_rolls_back_ability_and_linked_resources(self):
  proposal=self.new_species_plan();write=studio.write_checked
  def fail(path,*args):
   if path.name=='battle_backs.json':raise OSError('late linked resource failure')
   return write(path,*args)
  with patch.object(studio,'write_checked',side_effect=fail):
   with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
  for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)
 def test_unknown_ability_reference_rejected(self):
  with self.assertRaises(ValueError):content.preview(dict(operations=[dict(tool='record.patch',target='species:RATTATA',args_json=json.dumps(dict(path=['abilities'],value=['MISSING','NONE'])))]))
if __name__=='__main__':unittest.main()
