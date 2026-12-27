import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import studio_authoring as authoring
import studio_content_tools as content
import studio_regions as regions
import studio_world_map as world
from test_studio_authoring_transactions import ContentTransactionTests

class RegionCreateTools(unittest.TestCase):
    setUp=ContentTransactionTests.setUp
    tearDown=ContentTransactionTests.tearDown
    def op(self,tool,args,target=None):return dict(tool=tool,target=target or ('layout' if tool.startswith('regions.') else 'atlas'),args_json=json.dumps(args))
    def test_create_both_regions_preserves_other_data_and_pending_maps(self):
        context=authoring.read();context['value']={'operations':[dict(action='create',table='maps',id='Studio_Region_Tool',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]}
        before=copy.deepcopy(context);native=world.read()['value'];raw=world.path().read_bytes()
        ops=[self.op('regions.region.create',dict(id='spring',name='SPRING',maps=[dict(id='Studio_Region_Tool',x=0,y=0)])),self.op('world.region.create',dict(id='spring',name='SPRING',terrain='land')),self.op('world.paint',dict(region='spring',cells=[[0,0,'water']])),self.op('world.location.create',dict(region='spring',location=dict(id='SPRING_TEST',name='SPRING',x=2,y=3,width=1,height=1,kind='landmark',maps=['Studio_Region_Tool'])))]
        result=content.preview(dict(operations=ops),context);draft=result['drafts'][0];state=authoring.plan(draft['value']['operations'],with_state=True)['state']
        self.assertEqual(state['world_map']['regions'][:-1],native['regions'])
        new=state['world_map']['regions'][-1];self.assertEqual(new['cells'],[0]+[1]*299)
        self.assertEqual(new['locations'][0]['maps'],['Studio_Region_Tool'])
        layout=regions.read(state)['value']['regions'];self.assertEqual(layout[-1]['positions'],{'Studio_Region_Tool':dict(x=0,y=0)})
        self.assertEqual(sum('Studio_Region_Tool' in r['positions'] for r in layout),1)
        self.assertEqual(context,before);self.assertEqual(world.path().read_bytes(),raw)
        self.assertEqual(draft['value']['operations'][0],before['value']['operations'][0])
    def test_canvas_snapshots_are_preserved_and_stale_sources_rejected(self):
        atlas=world.read();atlas['value']['regions'][0]['cells'][0]=4
        ctx={'region_editor':dict(mode='world-maps',value=atlas['value'],revision=atlas['revision'])}
        plan=dict(operations=[self.op('world.region.create',dict(id='new_world',name='NEW',terrain='water'))])
        out=content.preview(plan,ctx)['drafts'][0];self.assertEqual(out['world_review']['value']['regions'][:-1],atlas['value']['regions'])
        layout=regions.read();layout['value']['regions'][0]['name']='UNSAVED'
        ctx={'region_editor':dict(mode='regions',value=layout['value'],revision=layout['revision'])}
        plan=dict(operations=[self.op('regions.region.create',dict(id='new_layout',name='NEW',maps=[]))])
        out=content.preview(plan,ctx)['drafts'][0];self.assertEqual(out['value']['operations'][-1]['value']['regions'][0]['name'],'UNSAVED')
        ctx['region_editor']['revision']='stale'
        with self.assertRaises(FileExistsError):content.preview(plan,ctx)
    def test_both_views_in_one_proposal_preserve_each_canvas_mode(self):
        ops=[self.op('regions.region.create',dict(id='mixed',name='MIXED',maps=[dict(id='PalletTown',x=0,y=0)])),self.op('world.region.create',dict(id='mixed',name='MIXED',terrain='land'))]
        for mode,source in [('regions',regions.read()),('world-maps',world.read())]:
            with self.subTest(mode=mode):
                source['value']['regions'][0]['name']='UNSAVED CANVAS'
                ctx={'region_editor':dict(mode=mode,value=source['value'],revision=source['revision'])}
                before=copy.deepcopy(ctx)
                out=content.preview(dict(operations=ops),ctx)['drafts'][0]
                state=authoring.plan(out['value']['operations'],with_state=True)['state']
                layout=regions.read(state)['value'];atlas=state['world_map']
                self.assertEqual((layout if mode=='regions' else atlas)['regions'][0]['name'],'UNSAVED CANVAS')
                self.assertEqual(layout['regions'][-1]['positions'],{'PalletTown':dict(x=0,y=0)})
                self.assertEqual(atlas['regions'][-1]['cells'],[1]*300)
                self.assertIn('cells',out['world_review']['before']['regions'][0])
                self.assertEqual(ctx,before)
    def test_invalid_duplicate_regions_maps_and_coordinates_reject(self):
        for tool,args in [('world.region.create',dict(id='kanto',name='Duplicate',terrain='land')),('world.region.create',dict(id='bad',name='BAD',terrain='invalid')),('regions.region.create',dict(id='bad',name='BAD',maps=[dict(id='Missing',x=0,y=0)])),('regions.region.create',dict(id='bad',name='BAD',maps=[dict(id='PalletTown',x=True,y=0)])),('regions.region.create',dict(id='bad',name='BAD',maps=[dict(id='PalletTown',x=0,y=0)]*2))]:
            with self.subTest(tool=tool,args=args):
                with self.assertRaises(ValueError):content.preview(dict(operations=[self.op(tool,args)]))

if __name__=='__main__':unittest.main()
