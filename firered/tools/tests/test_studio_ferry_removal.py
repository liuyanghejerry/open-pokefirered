import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from unittest.mock import patch
import test_studio_ferry_ports as fixture
from test_studio_ferry_network import operations as network_operations,NORTH,SOUTH,Q,C
from test_studio_audio_import import op
import firered_studio as studio,studio_content_tools as content,studio_ferry_ports as ports,studio_ferry_removal as removal,studio_map_removal as maps
EAST='Studio_AI_FerryEast'
def seed_operations():
 return network_operations()+[op('script.program','Studio_Ferry_LegacyDynamic',stmts={'Studio_Ferry_LegacyDynamic':[['setvar',['VAR_0x8004','12']],['copyvar',['VAR_0x8006','VAR_TEMP_1']],['special',['DoSeagallopFerryScene']],['waitstate',[]],['release',[]],['end',[]]]})]
def operations():
 return [op('map.create',EAST,template='PalletTown',width=12,height=10,fill=12289),op('ferry.port','13',changes=dict(name='EAST DOCK',map=EAST,x=4,y=6)),op('ferry.route','12:13',eastbound=True,number=43),op('ferry.route','13:12',eastbound=False,number=43),op('script.ferry','Studio_Ferry_East',origin=13,question=Q,cancel=C),op('npc.create',EAST,local_id='LOCALID_STUDIO_CAPTAIN',graphics_id='OBJ_EVENT_GFX_SAILOR',x=4,y=5,script='Studio_Ferry_East'),op('record.remove','ferry-routes:11:12'),op('record.remove','ferry-routes:12:11'),op('record.remove','scripts:Studio_Ferry_North'),op('record.remove','ferry-ports:11'),op('record.remove','maps:'+NORTH)]
class FerryRemovalTests(unittest.TestCase):
 setUp=fixture.FerryPortTests.setUp
 tearDown=fixture.FerryPortTests.tearDown
 def preview(self,*ops):return content.preview(dict(operations=list(ops)))['drafts']
 def seed(self):content.save_batch(self.preview(*seed_operations()))
 def migrate(self):self.seed();p=self.preview(*operations());content.save_batch(p);return p
 def test_specialvar_wrappers_and_unrelated_numeric_arguments(self):
  value=lambda stmts:dict(gap=None,runnable=True,studio_flow=True,stmts=stmts)
  caller=value({'Studio_TripCaller':[['setvar',['VAR_0x8004','11']],['setvar',['VAR_0x8006','12']],['call',['Studio_TripWrapper']],['end',[]]]})
  wrapper=value({'Studio_TripWrapper':[['specialvar',['VAR_RESULT','DoSeagallopFerryScene']],['waitstate',[]],['return',[]]]})
  unrelated=value({'Studio_Unrelated':[['setvar',['VAR_0x8004','11']],['end',[]]]})
  hits,pairs=removal.script_references(studio,{('scripts','Studio_TripCaller'):caller,('scripts','Studio_TripWrapper'):wrapper,('scripts','Studio_Unrelated'):unrelated})
  self.assertTrue(any(port==11 and 'Studio_TripCaller' in src for port,src in hits));self.assertIn('11:12',{pair for pair,src in pairs});self.assertFalse(any('Studio_Unrelated' in src for port,src in hits))
 def test_native_ports_and_referenced_custom_port_protected(self):
  self.seed()
  with self.assertRaises(ValueError):self.preview(op('record.remove','ferry-ports:0'))
  with self.assertRaises(ValueError):self.preview(op('record.remove','ferry-ports:11'))
  refs=removal.references(studio,'ferry-ports','11');self.assertIn('ferry-routes:12:11',refs);self.assertTrue(any('Studio_Ferry_North' in r for r in refs))
 def test_retirement_migration_and_old_map_script_cleanup(self):
  p=self.migrate();self.assertNotIn(NORTH,studio.map_registry());self.assertEqual(ports.retired(studio),[11]);self.assertIsNone(ports.read(studio,'11')['value']);self.assertNotEqual(ports.read(studio,'11')['revision'],'new')
  self.assertEqual(studio.read_record('ferry-routes','12:13')['value']['number'],43);self.assertEqual(studio.read_record('events',EAST)['value']['objects'][0]['script'],'Studio_Ferry_East')
  self.assertEqual(studio.table_root('ferry-routes')[3].keys(),{'12:13','13:12'})
  with self.assertRaises(FileExistsError):content.save_batch(p)
 def test_retired_identity_and_literal_script_cannot_be_reintroduced(self):
  self.migrate()
  with self.assertRaisesRegex(ValueError,'不能复用'):self.preview(op('ferry.port','11',changes=dict(name='REUSED',map=SOUTH,x=2,y=6)))
  commands=[['setvar',['VAR_0x8004','12']],['setvar',['VAR_0x8006','0xb']],['special',['DoSeagallopFerryScene']],['waitstate',[]],['release',[]],['end',[]]]
  with self.assertRaisesRegex(ValueError,'已删除'):self.preview(op('script.program','Studio_ReusedPort',stmts={'Studio_ReusedPort':commands}))
  # Numeric11 in unrelated gameplay is not a ferry reference.
  content.save_batch(self.preview(op('script.program','Studio_UnrelatedEleven',stmts={'Studio_UnrelatedEleven':[['setvar',['VAR_0x8004','11']],['end',[]]]})))
 def test_single_direction_remove_and_recreation_keep_reverse_independent(self):
  self.seed();before=studio.read_record('ferry-routes','12:11')['value'];d=studio.read_record('ferry-routes','11:12');studio.save_record('ferry-routes','11:12',{'_studio_delete':True},d['revision'])
  self.assertIsNone(studio.read_record('ferry-routes','11:12')['value']);self.assertEqual(studio.read_record('ferry-routes','12:11')['value'],before)
  content.save_batch(self.preview(op('ferry.route','11:12',eastbound=False,number=17)));self.assertEqual(studio.read_record('ferry-routes','11:12')['value']['number'],17)
 def test_fixed_trip_reference_requires_same_batch_script_migration(self):
  self.seed();label='Studio_FixedFerry';content.save_batch(self.preview(op('script.program',label,stmts={label:[['setvar',['VAR_0x8004','11']],['setvar',['VAR_0x8006','12']],['special',['DoSeagallopFerryScene']],['waitstate',[]],['release',[]],['end',[]]]})))
  with self.assertRaisesRegex(ValueError,'仍被引用'):self.preview(op('record.remove','ferry-routes:11:12'))
  content.save_batch(self.preview(op('record.remove','scripts:'+label),op('record.remove','ferry-routes:11:12')));self.assertIsNone(studio.read_record('ferry-routes','11:12')['value'])
 def test_late_failure_restores_tombstone_routes_scripts_and_map(self):
  self.seed();p=self.preview(*operations());files=set(maps.paths(studio))|{studio.table_root(t)[0] for t in ['ferry-ports','ferry-routes','scripts','texts']};before={p:p.read_bytes() if p.exists() else None for p in files}
  with patch.object(maps,'save',side_effect=OSError('late map deletion failure')),self.assertRaises(OSError):content.save_batch(p)
  self.assertEqual({p:p.read_bytes() if p.exists() else None for p in files},before);self.assertEqual(ports.retired(studio),[]);self.assertIn(NORTH,studio.map_registry());self.assertNotIn(EAST,studio.map_registry())
 def test_direct_unused_port_delete_reserves_id(self):
  content.save_batch(self.preview(op('ferry.port','14',changes=dict(name='UNUSED',map='PalletTown',x=8,y=10))));d=ports.read(studio,'14');studio.save_record('ferry-ports','14',{'_studio_delete':True},d['revision']);self.assertEqual(ports.retired(studio),[14]);self.assertIsNone(ports.read(studio,'14')['value'])
if __name__=='__main__':unittest.main()
