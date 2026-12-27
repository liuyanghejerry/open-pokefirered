import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import firered_studio as studio
import studio_authoring as a
import studio_map_delete
import test_studio_authoring_transactions as transactions

class EscapeSettings(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def operations(self):
        return [dict(action='create',table='maps',id=name,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001)) for name in ['Studio_Cave','Studio_Exit']]+[dict(action='put',table='map_settings',id='Studio_Cave',value=dict(allow_escaping=True,escape_target=dict(map='Studio_Exit',x=3,y=3)))]

    def test_save_preview_rename_and_delete_protection(self):
        ops=self.operations();before=a.read()['revision']
        p=a.projected_maps_preview(ops,['Studio_Cave'])['layouts']['Studio_Cave']['settings']
        self.assertEqual(p['escape_target'],dict(map='Studio_Exit',x=3,y=3));self.assertTrue(p['allow_escaping'])
        self.assertEqual(a.projected_events_preview(ops,['Studio_Cave'])['related_maps'],['Studio_Exit'])
        a.save(dict(operations=ops),before)
        a.save(dict(operations=[dict(action='rename',table='maps',id='Studio_Exit',new_id='Studio_Renamed_Exit')]),a.read()['revision'])
        self.assertEqual(a.projected_maps_preview([],['Studio_Cave'])['layouts']['Studio_Cave']['settings']['escape_target']['map'],'Studio_Renamed_Exit')
        with self.assertRaisesRegex(ValueError,'引用'):a.plan([dict(action='delete',table='maps',id='Studio_Renamed_Exit',fallback=dict(map='Studio_Cave',x=3,y=3))])
        clear=dict(action='put',table='map_settings',id='Studio_Cave',value=dict(allow_escaping=None,escape_target=None))
        a.save(dict(operations=[clear]),a.read()['revision'])
        self.assertIsNone(a.projected_maps_preview([],['Studio_Cave'])['layouts']['Studio_Cave']['settings']['escape_target'])

    def test_region_projection_revision_and_saved_isolation(self):
        import studio_regions
        before=studio_regions.read();ops=self.operations()
        ops[-1]['value']['map_type']='MAP_TYPE_UNDERGROUND'
        state=a.plan(ops,with_state=True)['state'];draft=studio_regions.read(state)
        node=next(n for n in draft['nodes'] if n['id']=='Studio_Cave')
        self.assertFalse(node['outdoors']);self.assertEqual(node['map_settings']['escape_target']['map'],'Studio_Exit')
        node['map_settings']['escape_target']['x']=99
        self.assertEqual(state['tables']['map_settings']['Studio_Cave']['escape_target']['x'],3)
        self.assertEqual(studio_regions.read()['revision'],before['revision'])
        a.save(dict(operations=ops),a.read()['revision']);saved=studio_regions.read()
        a.save(dict(operations=[dict(action='put',table='map_settings',id='Studio_Cave',value=dict(allow_escaping=False))]),a.read()['revision'])
        self.assertNotEqual(studio_regions.read()['revision'],saved['revision'])
        with self.assertRaises(FileExistsError):studio_regions.save(saved['value'],saved['revision'])

    def test_final_geometry_types_and_independent_editor_protection(self):
        ops=self.operations()
        for target in [dict(map='Missing',x=1,y=1),dict(map='Studio_Exit',x=8,y=1),dict(map='Studio_Exit',x=True,y=1),dict(map='Studio_Exit',x=-1,y=1),dict(map='Studio_Exit',x=1,y=1,extra=1)]:
            bad=copy.deepcopy(ops);bad[-1]['value']['escape_target']=target
            with self.assertRaises(ValueError):a.plan(bad)
        for value in [1,0,'true',[],{}]:
            bad=copy.deepcopy(ops);bad[-1]['value']['allow_escaping']=value
            with self.assertRaises(ValueError):a.plan(bad)
        blocked=copy.deepcopy(ops);blocked[1]['value']['fill']=0x3401
        with self.assertRaisesRegex(ValueError,'不可通行'):a.plan(blocked)
        a.save(dict(operations=ops),a.read()['revision'])
        state=a.snapshot();layout=copy.deepcopy(state['overlays']['maps']['Studio_Exit']);layout['width']=2;layout['blocks']=layout['blocks'][:16]
        with self.assertRaisesRegex(ValueError,'离洞'):studio_map_delete.protect_destination(studio.ROOT,'Studio_Exit',layout,state['events']['Studio_Exit'])
        with self.assertRaises(ValueError):a.plan([dict(action='put',table='maps',id='Studio_Exit',value=layout)])
        events=copy.deepcopy(state['events']['Studio_Exit']);events['coord_events']=[dict(x=3,y=3,elevation=0,var='VAR_TEMP_0',var_value=0,script='0')]
        with self.assertRaisesRegex(ValueError,'离洞'):studio_map_delete.protect_destination(studio.ROOT,'Studio_Exit',state['overlays']['maps']['Studio_Exit'],events)

if __name__=='__main__':unittest.main()
