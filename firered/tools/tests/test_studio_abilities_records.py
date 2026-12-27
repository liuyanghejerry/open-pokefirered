import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from types import SimpleNamespace
import firered_studio as studio
import studio_abilities as abilities

class AbilityTests(unittest.TestCase):
 def setUp(self):
  self.temp=tempfile.TemporaryDirectory();root=Path(self.temp.name)
  (root/'assets/editor').mkdir(parents=True);(root/'assets/summary').mkdir()
  (root/'assets/editor/abilities.json').write_text('{"version":1,"abilities":{}}\n')
  (root/'assets/summary/ability_text.json').write_text('{"INTIMIDATE":"Lowers attack."}')
  self.studio=SimpleNamespace(ROOT=root,revision=studio.revision,write_checked=studio.write_checked)
  self.value=dict(display='FOCUS',description='Raises special defense on entry.',on_entry=[dict(stat='sp_def',stages=3)])
 def tearDown(self):self.temp.cleanup()
 def test_create_save_stale_revision_and_update(self):
  v=abilities.create(self.studio,'CUSTOM_FOCUS',self.value)
  self.assertFalse(abilities.library(self.studio)['abilities'])
  rev=abilities.save(self.studio,'CUSTOM_FOCUS',v,'new')
  self.assertEqual(abilities.library(self.studio)['abilities']['CUSTOM_FOCUS'],v)
  with self.assertRaises(FileExistsError):abilities.save(self.studio,'CUSTOM_FOCUS',v,'new')
  v['on_entry'].append(dict(stat='speed',stages=-1));abilities.save(self.studio,'CUSTOM_FOCUS',v,rev)
  with self.assertRaises(FileExistsError):abilities.save(self.studio,'CUSTOM_FOCUS',v,rev)
 def test_turn_end_only_and_combined_triggers_roundtrip(self):
  for entry in ([],[dict(stat='speed',stages=-1)]):
   value=copy.deepcopy(self.value);value.update(on_entry=entry,on_turn_end=[dict(stat='speed',stages=2)])
   key='TURN_ONLY' if not entry else 'BOTH_TRIGGERS'
   abilities.save(self.studio,key,value,'new')
   self.assertEqual(abilities.read(self.studio,key)['value'],value)
  for bad in (None,[dict(stat='speed',stages=0)],[dict(stat='speed',stages=1)]*2):
   value=copy.deepcopy(self.value);value['on_turn_end']=bad
   with self.assertRaises(ValueError):abilities.validate_value(value)
  value=copy.deepcopy(self.value);value.update(on_entry=[],on_turn_end=[])
  with self.assertRaises(ValueError):abilities.validate_value(value)
 def test_heal_only_roundtrip_and_bounds(self):
  value=dict(display='REGEN',description='Recovers HP each turn.',on_entry=[],turn_end_heal_percent=25)
  abilities.save(self.studio,'CUSTOM_REGEN',value,'new')
  self.assertEqual(abilities.read(self.studio,'CUSTOM_REGEN')['value'],value)
  for bad in (True,1.5,-1,101,None,'25'):
   with self.subTest(bad=bad),self.assertRaises(ValueError):abilities.validate_value({**value,'turn_end_heal_percent':bad})
  with self.assertRaises(ValueError):abilities.validate_value({**value,'turn_end_heal_percent':0})
 def test_four_heal_fields_roundtrip_types_and_filter_eligibility(self):
  rule=dict(chance_percent=35,contact='contact',move_type='ANY',category='physical',hp_at_most_percent=50)
  for field in abilities.HEAL_FIELDS:
   value=dict(display='RECOVERY',description='Recovers at chosen trigger.',on_entry=[],**{field:25})
   if field.startswith('damage_'):value[field.replace('_heal_percent','_filter')]=rule
   key='HEAL_'+field.upper();abilities.save(self.studio,key,value,'new')
   self.assertEqual(abilities.read(self.studio,key)['value'],value)
   for bad in (True,1.5,-1,101,None,'25',0):
    with self.subTest(field=field,bad=bad),self.assertRaises(ValueError):abilities.validate_value({**value,field:bad})
  for name in ('damage_taken','damage_dealt'):
   value=dict(display='OTHER',description='Entry does not enable hit filter.',on_entry=[],entry_heal_percent=25,**{name+'_filter':rule})
   with self.assertRaises(ValueError):abilities.validate_value(value)
 def test_hit_trigger_only_combined_and_invalid_definitions(self):
  for trigger in ('on_damage_taken','on_damage_dealt'):
   value=dict(display='MOMENTUM',description='Changes stats after real hits.',on_entry=[],**{trigger:[dict(stat='attack',stages=1)]})
   abilities.save(self.studio,'CUSTOM_'+trigger.upper(),value,'new')
   self.assertEqual(abilities.read(self.studio,'CUSTOM_'+trigger.upper())['value'],value)
   for bad in (None,True,[dict(stat='hp',stages=1)],[dict(stat='attack',stages=0)],[dict(stat='attack',stages=True)],[dict(stat='attack',stages=1)]*2):
    with self.subTest(trigger=trigger,bad=bad),self.assertRaises(ValueError):abilities.validate_value({**value,trigger:bad})
  value=dict(display='MOMENTUM',description='Changes stats after real hits.',on_entry=[],on_damage_taken=[dict(stat='defense',stages=1)],on_damage_dealt=[dict(stat='attack',stages=1)])
  abilities.validate_value(value)
  with self.assertRaises(ValueError):abilities.validate_value({**value,'on_damage_taken':[],'on_damage_dealt':[]})
 def test_hit_filters_validate_and_persist_and_reject_orphans(self):
  rule=dict(chance_percent=30,contact='contact',move_type='TYPE_NORMAL',category='physical',hp_at_most_percent=50)
  value=dict(display='CONTACT',description='Responds to contact damage.',on_entry=[],on_damage_taken=[dict(stat='defense',stages=1)],damage_taken_filter=rule)
  abilities.save(self.studio,'FILTERED_HIT',value,'new');self.assertEqual(abilities.read(self.studio,'FILTERED_HIT')['value'],value)
  for key,bad in [('chance_percent',0),('chance_percent',101),('chance_percent',True),('chance_percent',1.5),('hp_at_most_percent',0),('contact','touch'),('category','magic'),('move_type','TYPE_FAIRY')]:
   with self.subTest(key=key,bad=bad),self.assertRaises(ValueError):abilities.validate_value({**value,'damage_taken_filter':{**rule,key:bad}})
  for bad in (None,{},dict(rule,extra=1)):
   with self.assertRaises(ValueError):abilities.validate_value({**value,'damage_taken_filter':bad})
  with self.assertRaises(ValueError):abilities.validate_value({**value,'on_damage_taken':[],'on_entry':[dict(stat='speed',stages=1)]})
 def test_invalid_and_native_identity_never_writes(self):
  before=abilities.path(self.studio).read_bytes()
  for key in ['INTIMIDATE','NONE','bad-name']:
   with self.assertRaises(ValueError):abilities.save(self.studio,key,self.value,'new')
  for changes in [[],[dict(stat='hp',stages=1)],[dict(stat='attack',stages=0)],[dict(stat='attack',stages=True)],[dict(stat='attack',stages=7)],[dict(stat='attack',stages=1)]*2]:
   v=copy.deepcopy(self.value);v['on_entry']=changes
   with self.assertRaises(ValueError):abilities.save(self.studio,'CUSTOM_FOCUS',v,'new')
  self.assertEqual(abilities.path(self.studio).read_bytes(),before)
if __name__=='__main__':unittest.main()
