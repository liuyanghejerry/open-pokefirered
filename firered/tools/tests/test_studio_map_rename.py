import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from unittest.mock import patch
import studio_authoring as a
import firered_studio as studio
import studio_regions
from test_studio_authoring_transactions import ContentTransactionTests

class MapRename(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    old='Studio_Rename_Old';new='Studio_Rename_New'
    def create(self,name=None):return dict(action='create',table='maps',id=name or self.old,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))
    def rename(self,old=None,new=None):return dict(action='rename',table='maps',id=old or self.old,new_id=new or self.new)
    def save(self,ops):return a.save(dict(operations=ops),a.read()['revision'])
    def test_map_local_movements_follow_rename_and_delete(self):
        label='Studio_Rename_Local_Move';sequence=['walk_right','step_end']
        self.save([self.create(),dict(action='create',table='map_movements',id=self.old,value={label:sequence})])
        self.save([self.rename()])
        state=a.snapshot();self.assertNotIn(self.old,state['tables']['map_movements'])
        self.assertEqual(state['tables']['map_movements'][self.new][label],sequence)
        self.save([dict(action='put',table='map_movements',id=self.new,value={label:['walk_left','step_end']})])
        self.save([dict(action='delete',table='maps',id=self.new,fallback=dict(map='PalletTown',x=8,y=8))])
        self.assertNotIn(self.new,a.snapshot()['tables']['map_movements'])
        self.assertNotIn(self.old,a.snapshot()['tables']['map_movements'])

    def test_references_geometry_aliases_and_subsequent_changes(self):
        events=dict(objects=[],warps=[dict(x=1,y=1,elevation=0,dest_map_name=self.old,dest_warp_id=0)],coord_events=[],bg_events=[],connections=[dict(direction='right',offset=0,map_name=self.old)])
        home=copy.deepcopy(events);home['connections']=[dict(direction='left',offset=0,map_name='Studio_Rename_Other')]
        encounters=copy.deepcopy(studio.table_root('encounters')[3]['Route1'])
        starts=copy.deepcopy(a.snapshot()['tables']['starts']['firered']);starts.update(enabled=True,map=self.old,x=3,y=3)
        ops=[self.create(),self.create('Studio_Rename_Other'),dict(action='put',table='events',id=self.old,value=home),dict(action='put',table='events',id='Studio_Rename_Other',value=events),dict(action='create',table='encounters',id=self.old,value=encounters),dict(action='put',table='map_settings',id=self.old,value={'music':'MUS_NONE'}),dict(action='put',table='starts',id='firered',value=starts),dict(action='create',table='heal_locations',id='STUDIO_RENAME',value=dict(map=self.old,center=self.old,x=3,y=3,respawn=[3,3],healer=None,recovery_script='')),dict(action='create',table='texts',id='Studio_Rename_Prose',value=self.old),dict(action='create',table='scripts',id='Studio_Rename_Warp',value=dict(runnable=True,gap=None,stmts={'Studio_Rename_Warp':[['setdynamicwarp',[self.old,'0','2','3']],['warp',[self.old,'2','3']],['end',[]]]}))]
        self.save(ops)
        regions=studio_regions.read()['value'];regions.pop('links');self.save([dict(action='put',table='regions',id='layout',value=regions)])
        atlas=json.loads((studio.ROOT/'assets/editor/world-maps.json').read_text());atlas['regions'][0]['locations'].append(dict(id='STUDIO_RENAME',name='Test',x=1,y=1,width=1,height=1,kind='city',maps=[self.old],fly=dict(enabled=True,map=self.old,x=3,y=3,flag=None)))
        self.save([dict(action='put',table='world_maps',id='atlas',value=atlas)])
        original=copy.deepcopy(a.snapshot()['overlays']['maps'][self.old])
        result=a.plan([self.rename()],with_state=True);state=result['state']
        self.assertNotIn(self.old,state['registry']);self.assertEqual(state['overlays']['maps'][self.new]['blocks'],original['blocks'])
        self.assertEqual(state['tables']['texts']['Studio_Rename_Prose'],self.old)
        self.assertEqual(state['tables']['starts']['firered']['map'],self.new)
        self.assertEqual(state['tables']['heal_locations']['STUDIO_RENAME']['center'],self.new)
        self.assertEqual(state['events']['Studio_Rename_Other']['connections'][0]['map_name'],self.new)
        self.assertEqual(state['events'][self.new]['warps'][0]['dest_map_name'],self.new)
        self.assertEqual(state['world_map']['regions'][0]['locations'][-1]['fly']['map'],self.new)
        self.assertEqual(state['tables']['scripts']['Studio_Rename_Warp']['stmts']['Studio_Rename_Warp'][0][1][0],self.new)
        self.assertEqual(state['tables']['encounters'][self.new],encounters)
        self.assertTrue(any(self.new in r['positions'] for r in state['region_layout']['regions']))
        region_preview=a.preview_regions([self.rename()]);node=next(n for n in region_preview['nodes'] if n['id']==self.new);self.assertTrue(node['preview_image'].startswith('data:image/png'))
        self.save([self.rename()]);self.assertIn(self.new,studio.map_registry())
        self.assertEqual(a.snapshot()['overlays']['aliases'],{self.old:self.new})
        self.save([self.rename(old=self.new,new='Studio_Rename_Final')])
        self.assertEqual(a.snapshot()['overlays']['aliases'],{self.old:'Studio_Rename_Final',self.new:'Studio_Rename_Final'})
        with self.assertRaisesRegex(FileExistsError,'别名'):self.save([self.create()])
    def test_create_rename_then_edit_geometry_same_transaction(self):
        ops=[self.create(),self.rename(),dict(action='put',table='map_settings',id=self.new,value={'music':'MUS_NONE'})]
        self.save(ops)
        geometry=copy.deepcopy(a.snapshot()['overlays']['maps'][self.new]);geometry['blocks'][0]=0x3002
        self.save([self.rename(old=self.new,new='Studio_Rename_Final'),dict(action='put',table='maps',id='Studio_Rename_Final',value=geometry)])
        self.assertEqual(a.snapshot()['overlays']['maps']['Studio_Rename_Final']['blocks'][0],0x3002)
    def test_native_collision_unknown_dependency_and_write_rollback(self):
        with self.assertRaisesRegex(ValueError,'原生'):a.plan([self.rename(old='PalletTown')])
        self.save([self.create()]);before=(self.root/'assets/editor/map-layouts.json').read_bytes()
        with self.assertRaisesRegex(ValueError,'已存在'):a.plan([self.rename(new='PalletTown')])
        with self.assertRaisesRegex(ValueError,'已存在'):a.plan([self.rename(new='MAP_PALLET_TOWN')])
        with self.assertRaises(FileExistsError):a.plan([self.create('MAP_PALLET_TOWN')])
        bad=self.root/'assets/unsupported.json';bad.write_text(json.dumps({self.old:{}}))
        with self.assertRaisesRegex(ValueError,'未支持'):a.plan([self.rename()])
        bad.unlink()
        # A second file failure must restore all previously replaced assets.
        from pathlib import Path
        original=Path.replace;calls=0
        def fail(p,target):
            nonlocal calls
            calls+=1
            if calls==2:raise OSError('test write failure')
            return original(p,target)
        self.save([dict(action='put',table='map_settings',id=self.old,value={'music':'MUS_NONE'})])
        with patch.object(Path,'replace',fail):
            with self.assertRaises(OSError):self.save([self.rename()])
        self.assertEqual((self.root/'assets/editor/map-layouts.json').read_bytes(),before)
        self.assertIn(self.old,a.snapshot()['tables']['map_settings'])
    def test_cave_sources_and_revision_guard_follow_new_identity(self):
        import studio_cave_model as model
        doc=model.new_cave_document(self.old,12,10);doc['terrain'][0]='#'*12
        op=dict(action='create',table='maps',id=self.old,value=dict(template_map='MtMoon_1F',width=12,height=10,fill=12289,source_document=doc))
        self.save([op,self.rename()])
        before=studio.read_map(self.new);self.assertEqual(before['authoring']['document']['id'],self.new)
        self.assertEqual(before['blocks'][0]&0xC00,0xC00)
        geometry=copy.deepcopy(a.snapshot()['overlays']['maps'][self.new]);geometry['source_document']['id']='Studio_Rename_Final'
        self.save([self.rename(old=self.new,new='Studio_Rename_Final'),dict(action='put',table='maps',id='Studio_Rename_Final',value=geometry,source_revision=before['revision'])])
        self.assertEqual(studio.read_map('Studio_Rename_Final')['blocks'],before['blocks'])

    def test_region_move_after_rename_preserves_explicit_position(self):
        self.save([self.create()])
        regions=studio_regions.read()['value'];regions.pop('links')
        # The editor updates the earlier region operation with its final new identity.
        owner=next(r for r in regions['regions'] if self.old in r['positions'])
        owner['positions'].pop(self.old);owner['positions'][self.new]={'x':4321,'y':-123}
        result=a.plan([dict(action='put',table='regions',id='layout',value=regions),self.rename()],with_state=True)
        positions=next(r['positions'] for r in result['state']['region_layout']['regions'] if self.new in r['positions'])
        self.assertEqual(positions[self.new],{'x':4321,'y':-123});self.assertNotIn(self.old,positions)

    def test_unknown_script_operand_rejected(self):
        self.save([self.create()])
        script=dict(runnable=True,gap=None,stmts={'Studio_Bad_Map':[['setvar',['VAR_RESULT',self.old]],['end',[]]]})
        self.save([dict(action='create',table='scripts',id='Studio_Bad_Map',value=script)])
        with self.assertRaisesRegex(ValueError,'脚本参数'):a.plan([self.rename()])

if __name__=='__main__':unittest.main()
