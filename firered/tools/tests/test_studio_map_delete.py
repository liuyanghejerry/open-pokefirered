import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_authoring as a
import studio_regions
from test_studio_authoring_transactions import ContentTransactionTests

class MapDelete(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    old='Studio_Delete_Old';safe='Studio_Delete_Safe'
    def create(self,name):return dict(action='create',table='maps',id=name,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))
    def delete(self,name=None,target=None,x=2,y=2):return dict(action='delete',table='maps',id=name or self.old,fallback=dict(map=target or self.safe,x=x,y=y))
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def setup_maps(self):self.save([self.create(self.old),self.create(self.safe)])
    def test_cleanup_owned_content_keep_aliases_and_flatten_later_migrations(self):
        self.setup_maps();enc=copy.deepcopy(studio.table_root('encounters')[3]['Route1'])
        self.save([dict(action='put',table='map_settings',id=self.old,value={'music':'MUS_NONE'}),dict(action='create',table='encounters',id=self.old,value=enc)])
        regions=studio_regions.read()['value'];regions.pop('links');self.save([dict(action='put',table='regions',id='layout',value=regions)])
        atlas=json.loads((studio.ROOT/'assets/editor/world-maps.json').read_text());atlas['regions'][0]['locations'].append(dict(id='STUDIO_DELETE_LOC',name='Keep the landmark',x=1,y=1,width=1,height=1,kind='landmark',maps=[self.old]))
        self.save([dict(action='put',table='world_maps',id='atlas',value=atlas),dict(action='rename',table='maps',id=self.old,new_id='Studio_Delete_Middle')])
        self.save([self.delete('Studio_Delete_Middle')]);state=a.snapshot();self.assertNotIn('Studio_Delete_Middle',state['registry']);self.assertNotIn('Studio_Delete_Middle',state['events'])
        for table in ('map_settings','encounters'):self.assertNotIn('Studio_Delete_Middle',state['tables'][table])
        for old in (self.old,'Studio_Delete_Middle'):
            self.assertEqual(state['overlays']['aliases'][old],self.safe);self.assertEqual(state['overlays']['retired'][old],{'map':self.safe,'x':2,'y':2})
            with self.assertRaises(FileExistsError):self.save([self.create(old)])
        self.assertEqual(json.loads((self.root/'assets/editor/world-maps.json').read_text())['regions'][0]['locations'][-1]['maps'],[])
        self.save([dict(action='rename',table='maps',id=self.safe,new_id='Studio_Delete_Landing')]);self.assertEqual(a.snapshot()['overlays']['retired'][self.old]['map'],'Studio_Delete_Landing')
        self.save([self.create('Studio_Delete_Final'),self.delete('Studio_Delete_Landing','Studio_Delete_Final',3,4)])
        self.assertEqual(a.snapshot()['overlays']['retired'][self.old],{'map':'Studio_Delete_Final','x':3,'y':4})
    def test_external_references_must_be_removed_in_same_batch(self):
        self.setup_maps();events=copy.deepcopy(a.snapshot()['events'][self.safe]);events['connections']=[dict(direction='right',offset=0,map_name=self.old)]
        self.save([dict(action='put',table='events',id=self.safe,value=events)])
        with self.assertRaisesRegex(ValueError,'events:'+self.safe):a.plan([self.delete()])
        events['connections']=[];self.save([self.delete(),dict(action='put',table='events',id=self.safe,value=events)])
        self.assertNotIn(self.old,studio.map_registry())
    def test_scripts_starts_flight_unknown_and_native_dependencies_rejected(self):
        self.setup_maps()
        script=dict(runnable=True,gap=None,stmts={'Studio_Delete_Warp':[['warp',[self.old,'3','3']],['end',[]]]})
        with self.assertRaisesRegex(ValueError,'scripts:'):a.plan([dict(action='create',table='scripts',id='Studio_Delete_Warp',value=script),self.delete()])
        start=copy.deepcopy(a.snapshot()['tables']['starts']['firered']);start.update(map=self.old,x=3,y=3,enabled=True)
        with self.assertRaisesRegex(ValueError,'starts:'):a.plan([dict(action='put',table='starts',id='firered',value=start),self.delete()])
        atlas=json.loads((self.root/'assets/editor/world-maps.json').read_text());atlas['regions'][0]['locations'].append(dict(id='STUDIO_DELETE_LOC',name='Test',x=1,y=1,width=1,height=1,kind='city',maps=[self.old],fly=dict(enabled=True,map=self.old,x=3,y=3,flag=None)))
        with self.assertRaisesRegex(ValueError,'world_maps:fly'):a.plan([dict(action='put',table='world_maps',id='atlas',value=atlas),self.delete()])
        extra=self.root/'assets/unknown.json';extra.write_text(json.dumps({self.old:[]}))
        with self.assertRaisesRegex(ValueError,'unknown.json'):a.plan([self.delete()])
        with self.assertRaisesRegex(ValueError,'原生'):a.plan([self.delete('PalletTown')])
    def test_landing_guard_and_rollback(self):
        self.setup_maps()
        for op in (self.delete(target=self.old),self.delete(x=99),self.delete(target='Unknown'),dict(action='delete',table='maps',id=self.old)):
            with self.assertRaises(ValueError):a.plan([op])
        layout=copy.deepcopy(a.snapshot()['overlays']['maps'][self.safe]);layout['blocks'][18]|=0xC00
        with self.assertRaisesRegex(ValueError,'不可通行'):a.plan([dict(action='put',table='maps',id=self.safe,value=layout),self.delete()])
        self.save([dict(action='put',table='map_settings',id=self.old,value={'music':'MUS_NONE'})]);before={p:p.read_bytes() for p in (self.root/'assets/editor').glob('*.json')}
        original=Path.replace;calls=0
        def fail(p,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('write failure')
            return original(p,target)
        with patch.object(Path,'replace',fail):
            with self.assertRaises(OSError):self.save([self.delete()])
        self.assertEqual({p:p.read_bytes() for p in before},before);self.assertIn(self.old,studio.map_registry())
    def test_nested_engine_dependency_blocks_rename_and_delete_without_writes(self):
        self.setup_maps()
        # Replace only the temporary fixture symlink; never write into the real crates.
        crates=self.root/'crates';assert crates.is_symlink();crates.unlink();crates.mkdir()
        for source in (self.real/'crates').iterdir():
            (crates/source.name).symlink_to(source,target_is_directory=source.is_dir())
        source=crates/'studio-test-engine/src/story/chapter/location.rs'
        source.parent.mkdir(parents=True)
        source.write_text('const MAP: &str = "'+self.old+'";\n')
        text_id='Studio_Nested_Engine_Text'
        self.save([dict(action='create',table='texts',id=text_id,value='Engine text')])
        source.write_text(source.read_text()+'const TEXT: &str = "'+text_id+'";\n')
        refs=a.references(a.snapshot(),text_id)
        self.assertTrue(any(r.get('source')==str(source.relative_to(self.root)) for r in refs))
        before={p:p.read_bytes() for p in (self.root/'assets').rglob('*.json')}
        operations=(self.delete(),dict(action='rename',table='maps',id=self.old,new_id='Studio_Delete_Renamed'),
                    dict(action='delete',table='texts',id=text_id),dict(action='rename',table='texts',id=text_id,new_id='Studio_Nested_Text_New'))
        for operation in operations:
            with self.subTest(table=operation['table'],action=operation['action']):
                with self.assertRaisesRegex(ValueError,'story/chapter/location.rs'):
                    self.save([operation])
                self.assertEqual({p:p.read_bytes() for p in before},before)
        source.write_text('const MAP: &str = "Unrelated_Map";\n')
        self.save([self.delete()])
        self.assertNotIn(self.old,studio.map_registry())

    def test_new_script_cannot_reintroduce_retired_map_operand(self):
        self.setup_maps();self.save([self.delete()])
        script=dict(runnable=True,gap=None,stmts={'Studio_Delete_Warp':[['warp',[self.old,'3','3']],['end',[]]]})
        with self.assertRaisesRegex(ValueError,'已迁移或删除'):a.plan([dict(action='create',table='scripts',id='Studio_Delete_Warp',value=script)])
        script['stmts']['Studio_Delete_Warp'][0][1][0]=self.safe
        self.save([dict(action='create',table='scripts',id='Studio_Delete_Warp',value=script)])
        row=studio.read_record('scripts','Studio_Delete_Warp');row['value']['stmts']['Studio_Delete_Warp'][0][1][0]=self.old
        with self.assertRaisesRegex(ValueError,'已迁移或删除'):studio.save_record('scripts','Studio_Delete_Warp',row['value'],row['revision'])

    def test_later_map_and_event_edit_cannot_block_migration_landing(self):
        self.setup_maps();events=copy.deepcopy(a.snapshot()['events'][self.safe]);npc=copy.deepcopy(a.snapshot()['events']['PalletTown']['objects'][0]);npc.update(x=3,y=3);events['objects']=[npc]
        self.save([dict(action='put',table='events',id=self.safe,value=events),self.delete()])
        info=studio.map_info(self.safe);layer=studio.studio_layouts.effective(studio.ROOT,self.safe,info);blocks=list(layer['blocks']);blocks[18]|=0xC00
        with self.assertRaisesRegex(ValueError,'不可通行'):studio.save_map(self.safe,blocks,studio.map_revision(info))
        value=copy.deepcopy(studio.read_record('events',self.safe)['value']);value['objects'][0].update(x=2,y=2)
        with self.assertRaisesRegex(ValueError,'重叠'):studio.save_record('events',self.safe,value,studio.read_record('events',self.safe)['revision'])
        with self.assertRaisesRegex(ValueError,'重叠'):a.plan([dict(action='put',table='events',id=self.safe,value=value)])
        region=studio_regions.read();region['value']['warps']={self.safe:[dict(x=2,y=2,elevation=0,dest_map_name=self.safe,dest_warp_id=0)]}
        with self.assertRaisesRegex(ValueError,'重叠'):studio_regions.save(region['value'],region['revision'])

if __name__=='__main__':unittest.main()
