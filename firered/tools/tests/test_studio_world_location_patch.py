import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
import studio_content_tools as content
import studio_authoring as authoring
import studio_world_map as world
import test_studio_authoring_transactions as transactions

class LocationPatch(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    def test_unsaved_location_increment_preserves_atlas_and_project(self):
        native=world.read();atlas=copy.deepcopy(native['value']);r=atlas['regions'][0]
        r['locations'].append(dict(id='STUDIO_PATCH_PLACE',name='Draft place',x=0,y=0,width=1,height=1,kind='landmark',maps=[]))
        project=authoring.read();project['value']={'operations':[dict(action='create',table='texts',id='Studio_Location_Keep',value='KEEP$')]}
        context={'region_editor':{'mode':'world-maps','value':atlas,'revision':native['revision']},'drafts':[project]}
        def op(changes):return dict(tool='world.location.patch',target='atlas',args_json=json.dumps(dict(region=r['id'],location='STUDIO_PATCH_PLACE',changes=changes)))
        before=world.path().read_bytes();snapshot=copy.deepcopy(context)
        result=content.preview({'operations':[op({'name':'SELECTED GARDEN'}),op({'x':2})]},context)
        self.assertEqual(result['drafts'][0]['region_context'],context['region_editor'])
        self.assertEqual(result['drafts'][0]['world_review']['before'],atlas)
        operations=result['drafts'][0]['value']['operations'];expected=copy.deepcopy(atlas);expected['regions'][0]['locations'][-1].update(name='SELECTED GARDEN',x=2)
        self.assertEqual(operations[0],project['value']['operations'][0]);self.assertEqual(operations[-1]['value'],expected)
        self.assertEqual(context,snapshot);self.assertEqual(world.path().read_bytes(),before)
        stale=copy.deepcopy(context);stale['region_editor']['revision']='stale'
        with self.assertRaises(FileExistsError):content.preview({'operations':[op({'name':'Hi'})]},stale)
        for changes in [{'id':'RENAME'},{'x':99},{'width':0}]:
            with self.assertRaises(ValueError):content.preview({'operations':[op(changes)]},context)
        bad=op({'name':'Hi'});args=json.loads(bad['args_json']);args['location']='MISSING';bad['args_json']=json.dumps(args)
        with self.assertRaises(ValueError):content.preview({'operations':[bad]},context)
        self.assertEqual(world.path().read_bytes(),before)

    def test_create_patch_delete_and_same_batch_map_binding(self):
        atlas=world.read()['value'];region=atlas['regions'][0]['id']
        location=dict(id='STUDIO_NEW_PLACE',name='New garden',x=2,y=3,width=1,height=1,kind='landmark',maps=['Studio_Location_Map'])
        def op(tool,args):return dict(tool=tool,target='atlas',args_json=json.dumps(args))
        create_map=dict(tool='content.batch',target='project',args_json=json.dumps({'operations':[dict(action='create',table='maps',id='Studio_Location_Map',value=dict(template_map='PalletTown',width=4,height=4,fill=0x3001))]}))
        create=op('world.location.create',dict(region=region,location=location))
        patch=op('world.location.patch',dict(region=region,location=location['id'],changes={'name':'Refined garden'}))
        delete=op('world.location.delete',dict(region=region,location=location['id']))
        before=world.path().read_bytes()
        context_atlas=copy.deepcopy(atlas);context_atlas['regions'][0]['name']='MANUAL REGION'
        context={'region_editor':dict(mode='world-maps',value=context_atlas,revision=world.read()['revision'])}
        preserved=content.preview({'operations':[create_map,create,patch]},context)
        self.assertEqual(preserved['drafts'][0]['value']['operations'][-1]['value']['regions'][0]['name'],'MANUAL REGION')
        self.assertEqual(preserved['drafts'][0]['region_context'],context['region_editor'])
        result=content.preview({'operations':[create_map,create,patch]})
        expected=copy.deepcopy(atlas);expected['regions'][0]['locations'].append({**location,'name':'Refined garden'})
        self.assertEqual(result['drafts'][0]['value']['operations'][-1]['value'],expected)
        with self.assertRaises(ValueError):content.preview({'operations':[create_map,create,create]})
        restored=content.preview({'operations':[create_map,create,patch,delete]})
        self.assertEqual(restored['drafts'][0]['value']['operations'][-1]['value'],atlas)
        self.assertEqual(world.path().read_bytes(),before)
        self.assertEqual(result['drafts'][0]['world_review']['value'],expected)
        content.save_batch(result['drafts'])
        self.assertEqual(world.read()['value'],expected)
        self.assertIn('Studio_Location_Map',authoring.snapshot()['registry'])
        protected=world.fly_ids()[0]
        owner=next(r['id'] for r in atlas['regions'] if any(l['id']==protected for l in r['locations']))
        with self.assertRaises(ValueError):content.preview({'operations':[op('world.location.delete',dict(region=owner,location=protected))]})

    def test_sparse_world_paint_preserves_locations_and_unsaved_changes(self):
        native=world.read();atlas=copy.deepcopy(native['value']);region=atlas['regions'][0]['id']
        atlas['regions'][0]['name']='Manual name'
        context={'region_editor':dict(mode='world-maps',value=atlas,revision=native['revision'])}
        def paint(cells):return dict(tool='world.paint',target='atlas',args_json=json.dumps(dict(region=region,cells=cells)))
        before=world.path().read_bytes();source=copy.deepcopy(context)
        result=content.preview({'operations':[paint([[0,0,'water'],[19,14,'snow']]),paint([[0,0,'sand']])]},context)
        expected=copy.deepcopy(atlas);expected['regions'][0]['cells'][0]=2;expected['regions'][0]['cells'][299]=4
        self.assertEqual(result['drafts'][0]['value']['operations'][-1]['value'],expected)
        self.assertEqual(result['drafts'][0]['region_context'],context['region_editor'])
        self.assertEqual(result['drafts'][0]['world_review']['before'],atlas)
        self.assertEqual(context,source);self.assertEqual(world.path().read_bytes(),before)
        for cells in [[],[[20,0,'land']],[[0,-1,'land']],[[True,0,'water']],[[0,0,'lava']],[[0,0,1]],[[0,0,'land'],[0,0,'snow']],[[0,0]],[[0,0,{}]]]:
            with self.assertRaises(ValueError):content.preview({'operations':[paint(cells)]},context)
        self.assertEqual(result['drafts'][0]['world_review']['value'],expected)
        content.save_batch(result['drafts'])
        self.assertEqual(world.read()['value'],expected)

if __name__=='__main__':unittest.main()
