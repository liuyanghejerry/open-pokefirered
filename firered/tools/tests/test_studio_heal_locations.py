import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
from test_studio_audio_import import AudioImportTests,op
import firered_studio as studio,studio_content_tools as content,studio_heal_locations as heal
TOWN='Studio_HealTown';CENTER='Studio_HealCenter';KEY='STUDIO_TEST_HEAL'
def value():return dict(map=TOWN,x=2,y=2,center=CENTER,respawn=[4,6],healer='LOCALID_STUDIO_NURSE')
def operations():
 info=studio.map_info('ViridianCity_PokemonCenter_1F');l=studio.studio_layouts.effective(studio.ROOT,info['name'] if 'name' in info else 'ViridianCity_PokemonCenter_1F',info);floor=l['blocks'][4*l['width']+7]
 return [op('map.create',TOWN,template='PalletTown',width=12,height=10,fill=0x3001),op('map.create',CENTER,template='ViridianCity_PokemonCenter_1F',width=12,height=10,fill=floor),op('npc.create',CENTER,local_id='LOCALID_STUDIO_NURSE',graphics_id='OBJ_EVENT_GFX_NURSE',x=7,y=2,script='ViridianCity_PokemonCenter_1F_EventScript_Nurse'),op('heal.location',KEY,value=value())]
class HealLocationTests(unittest.TestCase):
 def setUp(self):
  AudioImportTests.setUp(self);p=self.root/'assets/heal_locations.json';raw=p.read_bytes();p.unlink();p.write_bytes(raw)
 tearDown=AudioImportTests.tearDown
 def plan(self,*ops):return content.preview(dict(operations=list(ops)))['drafts']
 def seed(self,activate=False):
  ops=operations();
  if activate:ops.append(op('heal.activate',CENTER,location=KEY))
  p=self.plan(*ops);content.save_batch(p);return p
 def test_batch_create_activation_and_stale_source_guard(self):
  p=self.seed(True);self.assertEqual(heal.read(studio,KEY)['value'],value());binding=studio.read_record('map-bindings',CENTER)['value']['on_transition'];self.assertEqual(studio.read_record('map-scripts',binding)['value']['stmts'][binding],[['setrespawn',['HEAL_LOCATION_'+KEY]],['end',[]]])
  with self.assertRaises(FileExistsError):content.save_batch(p)
 def test_activation_promotes_unsaved_map_and_npc_dependencies(self):
  drafts=self.plan(*operations());proposal=content.preview(dict(operations=[op('heal.activate',CENTER,location=KEY)]),dict(drafts=drafts));self.assertTrue({('maps',TOWN),('maps',CENTER),('events',CENTER)}<={(d['table'],d['id']) for d in proposal['drafts']});content.save_batch(proposal['drafts']);self.assertEqual(heal.read(studio,KEY)['value'],value())
 def test_native_edits_bounds_types_duplicate_center_and_missing_healer(self):
  old=heal.read(studio,'VIRIDIAN_CITY');v=copy.deepcopy(old['value']);v['respawn']=[7,5];content.save_batch(self.plan(op('heal.location','VIRIDIAN_CITY',value=v)))
  self.assertEqual(heal.read(studio,'VIRIDIAN_CITY')['value']['respawn'],[7,5])
  for changes in [dict(x=True),dict(respawn=[999,0]),dict(healer='NO_NPC'),dict(respawn=[7,2]),dict(center='NoSuchMap')]:
   with self.subTest(changes=changes),self.assertRaises(ValueError):self.plan(op('heal.location','VIRIDIAN_CITY',value={**v,**changes}))
  with self.assertRaises(ValueError):self.plan(op('heal.location','STUDIO_DUP',value=v))
 def test_map_collision_resize_and_healer_removal_require_migration(self):
  self.seed();m=content.read_target('maps',CENTER);m['value']['blocks'][6*12+4]|=0xC00
  with self.assertRaises(ValueError):content.save_batch([dict(table='maps',id=CENTER,value=m['value'],revision=m['revision'])])
  with self.assertRaisesRegex(ValueError,'落点'):self.plan(op('map.resize',CENTER,width=12,height=6,fill=content.read_target('maps',CENTER)['value']['blocks'][0]))
  with self.assertRaises(ValueError):self.plan(op('npc.remove',CENTER,local_id='LOCALID_STUDIO_NURSE'))
  with self.assertRaises(ValueError):self.plan(op('record.remove','maps:'+CENTER))
  self.assertEqual(heal.read(studio,KEY)['value'],value())
 def test_resize_with_point_migration_and_center_retirement_same_batch(self):
  self.seed();moved={**value(),'respawn':[4,4]};content.save_batch(self.plan(op('heal.location',KEY,value=moved),op('map.resize',CENTER,width=12,height=6,fill=content.read_target('maps',CENTER)['value']['blocks'][0])));self.assertEqual(heal.read(studio,KEY)['value']['respawn'],[4,4])
  moved['center']='Studio_NewHealCenter';content.save_batch(self.plan(op('map.create',moved['center'],template='PalletTown',width=12,height=10,fill=0x3001),op('npc.create',moved['center'],local_id='LOCALID_STUDIO_NURSE',graphics_id='OBJ_EVENT_GFX_NURSE',x=7,y=2,script='ViridianCity_PokemonCenter_1F_EventScript_Nurse'),op('heal.location',KEY,value=moved),op('record.remove','maps:'+CENTER)));self.assertNotIn(CENTER,studio.map_registry());self.assertEqual(heal.read(studio,KEY)['value']['center'],moved['center'])
 def test_unknown_script_literal_and_existing_entry_hook_protected(self):
  with self.assertRaises(ValueError):self.plan(op('script.program','map-scripts:Studio_MissingHeal',stmts={'Studio_MissingHeal':[['setrespawn',['HEAL_LOCATION_NO_SUCH']],['end',[]]]}))
  self.seed();content.save_batch(self.plan(op('map.bind-script',CENTER,tag='on_transition',script='ViridianCity_PokemonCenter_1F_EventScript_Nurse')))
  with self.assertRaisesRegex(ValueError,'已有进入脚本'):self.plan(op('heal.activate',CENTER,location=KEY))
 def test_custom_delete_requires_script_migration_and_native_protected(self):
  self.seed(True)
  with self.assertRaises(ValueError):self.plan(op('record.remove','heal-locations:'+KEY))
  with self.assertRaises(ValueError):self.plan(op('record.remove','heal-locations:VIRIDIAN_CITY'))
  binding=studio.read_record('map-bindings',CENTER)['value']['on_transition'];content.save_batch(self.plan(op('map.bind-script',CENTER,tag='on_transition',script=None),op('record.remove','map-scripts:'+binding),op('record.remove','heal-locations:'+KEY)))
  self.assertIsNone(heal.read(studio,KEY)['value'])
 def test_late_failure_restores_maps_events_scripts_and_heal_table(self):
  p=self.plan(*operations(),op('heal.activate',CENTER,location=KEY));paths=[studio.studio_layouts.path(self.root),studio.table_root('map-scripts')[0],studio.table_root('heal-locations')[0]];before={p:p.read_bytes() for p in paths};save=heal.save
  with patch.object(heal,'save',side_effect=OSError('late heal save failure')),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() for p in paths},before);self.assertNotIn(CENTER,studio.map_registry())
if __name__=='__main__':unittest.main()
