import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as authoring
import studio_world_map as world
import test_studio_authoring_transactions as transactions

class WorldProjection(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def test_ai_project_read_uses_pending_region_and_atlas_bindings(self):
        import studio_content_tools as content
        import studio_regions as regions
        context=authoring.read();ops=[dict(action='create',table='maps',id='Studio_Projected_Region',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]
        state=authoring.plan(ops,with_state=True)['state']
        layout=regions.read(state)['value'];layout.pop('links')
        for r in layout['regions']:r['positions'].pop('Studio_Projected_Region',None)
        layout['regions'].append(dict(id='spring',name='SPRING',positions={'Studio_Projected_Region':dict(x=4,y=8)}))
        atlas=world.read()['value'];atlas['regions'].append(dict(id='spring',name='SPRING',width=20,height=15,cells=[1]*300,locations=[dict(id='STUDIO_PROJECTION_GARDEN',name='GARDEN',x=3,y=4,width=1,height=1,kind='landmark',maps=['Studio_Projected_Region'])]))
        ops.extend([dict(action='put',table='regions',id='layout',value=layout),dict(action='put',table='world_maps',id='atlas',value=atlas)])
        context['value']={'operations':ops};before=world.path().read_bytes()
        result=content.read_project_target('regions','layout',context)
        self.assertEqual(result['value']['regions'][-1]['positions'],{'Studio_Projected_Region':dict(x=4,y=8)})
        self.assertEqual(result['revision'],context['revision']);self.assertEqual(result['source'],'project_projection')
        projected=content.read_project_target('world_maps','atlas',context)
        self.assertEqual(projected['value'],atlas);projected['value']['regions'][-1]['cells'][0]=4
        self.assertEqual(context['value']['operations'][-1]['value']['regions'][-1]['cells'][0],1)
        self.assertEqual(world.path().read_bytes(),before);self.assertFalse(regions.path().exists())
        canvas=copy.deepcopy(context);canvas['region_editor']={'mode':'world-maps','value':atlas}
        with self.assertRaisesRegex(ValueError,'区域画布快照'):content.read_project_target('world_maps','atlas',canvas)
        stale=copy.deepcopy(context);stale['revision']='stale'
        with self.assertRaises(FileExistsError):content.read_project_target('regions','layout',stale)
        for table,id in [('regions','wrong'),('world_maps','wrong')]:
            with self.assertRaises(ValueError):content.read_project_target(table,id,context)

    def test_projection_preserves_source_revision_and_roundtrips_refinement(self):
        before=world.path().read_bytes()
        native=world.read()
        value=copy.deepcopy(native['value'])
        value['regions'][0]['name']='Projected region'
        ops=[dict(action='put',table='world_maps',id='atlas',value=value,source_revision=native['revision'])]
        original=copy.deepcopy(ops)
        projected=authoring.preview_world_map(ops)
        self.assertEqual(projected['value'],value)
        self.assertEqual(projected['source_revision'],native['revision'])
        self.assertNotEqual(projected['revision'],native['revision'])
        self.assertTrue(projected['project_draft'])
        self.assertEqual(projected['palette'],native['palette'])
        self.assertEqual(projected['protected_locations'],native['protected_locations'])
        projected['value']['regions'][0]['name']='Refined region'
        self.assertEqual(ops,original)
        ops.append(dict(action='put',table='world_maps',id='atlas',value=projected['value'],source_revision=projected['source_revision']))
        refined=authoring.preview_world_map(ops)
        self.assertNotEqual(refined['revision'],projected['revision'])
        self.assertEqual(refined['value']['regions'][0]['name'],'Refined region')
        self.assertEqual(world.path().read_bytes(),before)
        authoring.save(dict(operations=ops),authoring.read()['revision'])
        self.assertEqual(world.read()['value'],refined['value'])

    def test_project_without_atlas_edit_retains_native_world(self):
        result=authoring.preview_world_map([dict(action='create',table='texts',id='Studio_Atlas_Keep',value='KEEP$')])
        self.assertEqual(result['value'],world.read()['value'])

    def test_invalid_final_atlas_is_rejected_without_writes(self):
        native=world.read();before=world.path().read_bytes()
        native['value']['regions'][0]['cells']=[]
        with self.assertRaises(ValueError):
            authoring.preview_world_map([dict(action='put',table='world_maps',id='atlas',value=native['value'])])
        self.assertEqual(world.path().read_bytes(),before)

if __name__=='__main__':unittest.main()
