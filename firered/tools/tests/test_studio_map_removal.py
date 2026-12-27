import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,unittest
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_map_removal as removal
import test_studio_record_removal as fixtures

class MapRemovalTests(unittest.TestCase):
    tearDown=fixtures.RecordRemovalTests.tearDown
    op=fixtures.RecordRemovalTests.op
    plan=fixtures.RecordRemovalTests.plan
    def setUp(self):
        fixtures.RecordRemovalTests.setUp(self)
        for name in ('movements.json','encounters.json'):
            p=self.root/'assets'/name;source=p.resolve();p.unlink();shutil.copyfile(source,p)
        content.save_batch(self.plan(self.op('map.create','Custom_DeleteMap',template='PalletTown',width=10,height=10,fill=0x3001))['drafts'])
    def test_owned_content_cleanup_and_catalog(self):
        name='Custom_DeleteMap'
        content.save_batch(self.plan(self.op('movement.replace',name+'/Studio_Local',steps=['face_down','step_end']),self.op('map.bind-script',name,tag='on_load',script='Studio_Delete_Script'))['drafts'])
        for filename in ('editor/map-settings.json','encounters.json'):
            path=self.root/'assets'/filename;doc=json.loads(path.read_text());doc['maps'][name]={};path.write_text(json.dumps(doc))
        region=self.root/'assets/editor/regions.json';region.write_text(json.dumps({'regions':[{'id':'custom','name':'Custom','positions':{name:{'x':0,'y':0}}}]}))
        world=self.root/'assets/editor/world-maps.json';doc=json.loads(world.read_text());doc['regions'][0]['locations'][0]['maps'].append(name);world.write_text(json.dumps(doc))
        before={p:p.read_bytes() for p in removal.paths(studio) if p.exists()}
        proposal=self.plan(self.op('record.remove','maps:'+name))
        self.assertEqual({p:p.read_bytes() for p in before},before)
        content.save_batch(proposal['drafts'])
        self.assertNotIn(name,studio.map_registry())
        self.assertFalse(any(m['id']==name for m in studio.catalog()['maps']))
        self.assertIn('Studio_Delete_Script',studio.table_root('scripts')[3])
        for filename in ('editor/map-layouts.json','editor/map-settings.json','encounters.json','movements.json','scripts/map_scripts.json'):
            self.assertNotIn(name,json.loads((self.root/'assets'/filename).read_text()).get('maps',{}))
        self.assertNotIn(name,json.loads(region.read_text())['regions'][0]['positions'])
        self.assertNotIn(name,json.loads(world.read_text())['regions'][0]['locations'][0]['maps'])
    def test_incoming_warp_and_late_script_reference_block_deletion(self):
        name='Custom_DeleteMap';proposal=self.plan(self.op('record.remove','maps:'+name))
        content.save_batch(self.plan(self.op('map.create','Custom_MapNeighbor',template='PalletTown',width=10,height=10,fill=0x3001),self.op('warp.connect',name,destination='Custom_MapNeighbor',x=2,y=2,dest_x=3,dest_y=3))['drafts'])
        with self.assertRaisesRegex(ValueError,'Custom_MapNeighbor'):
            self.plan(self.op('record.remove','maps:'+name))
        self.assertIn(name,studio.map_registry())
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
        # A script reference added after preview must be checked again at save.
        content.save_batch(self.plan(self.op('map.create','Custom_LateDeleteMap',template='PalletTown',width=10,height=10,fill=0x3001))['drafts'])
        proposal=self.plan(self.op('record.remove','maps:Custom_LateDeleteMap'))
        path,_,doc,_=studio.table_root('trigger-scripts');doc.setdefault('engine',{}).setdefault('scripts',{})['EngineMapRef']={'stmts':{'EngineMapRef':[['warp',['Custom_LateDeleteMap']]]}};path.write_text(json.dumps(doc))
        with self.assertRaisesRegex(ValueError,'EngineMapRef'):content.save_batch(proposal['drafts'])
        self.assertIn('Custom_LateDeleteMap',studio.map_registry())
    def test_owned_settings_changed_after_preview_are_not_deleted(self):
        proposal=self.plan(self.op('record.remove','maps:Custom_DeleteMap'))
        path=self.root/'assets/editor/map-settings.json';doc=json.loads(path.read_text());doc['maps']['Custom_DeleteMap']={'music':'MUS_PALLET'};path.write_text(json.dumps(doc))
        before=path.read_bytes()
        with self.assertRaisesRegex(FileExistsError,'关联内容已变化'):content.save_batch(proposal['drafts'])
        self.assertEqual(path.read_bytes(),before)
        self.assertIn('Custom_DeleteMap',studio.map_registry())
    def test_native_protection_and_atomic_rollback(self):
        with self.assertRaisesRegex(ValueError,'原作'):self.plan(self.op('record.remove','maps:PalletTown'))
        path=self.root/'assets/editor/map-settings.json';doc=json.loads(path.read_text());doc['maps']['Custom_DeleteMap']={};path.write_text(json.dumps(doc))
        proposal=self.plan(self.op('record.remove','maps:Custom_DeleteMap'))
        before={p:p.read_bytes() for p in removal.paths(studio) if p.exists()};real=studio.write_checked;count=0
        def fail(*args,**kwargs):
            nonlocal count
            count+=1
            if count==2:raise OSError('late cleanup failure')
            return real(*args,**kwargs)
        with patch.object(studio,'write_checked',side_effect=fail):
            with self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertGreaterEqual(count,2)
        self.assertEqual({p:p.read_bytes() for p in before},before)
        self.assertIn('Custom_DeleteMap',studio.map_registry())

if __name__=='__main__':unittest.main()
