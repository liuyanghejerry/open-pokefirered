import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from pathlib import Path
import studio_authoring as authoring
import studio_content_tools as tools
import test_studio_authoring_transactions as transactions
from studio_pixel_patch import apply,copy_frame
class ProjectPixels(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown
    def bundle(self):
        b=json.loads((Path(__file__).resolve().parents[2]/'examples/spring-garden/art-drafts/gardener-indexed.json').read_text());b['id']='project-pixel-test';return b
    def pixel_op(self,b):return dict(tool='assets.paint',target=b['id'],args_json=json.dumps(dict(kind='sprites',item=b['sprites'][0]['id'],frame=8,pixels=[[2,3,15]])))
    def test_create_paint_and_text_in_one_saved_transaction(self):
        b=self.bundle();b['sprites'][0]['npc_graphics']='OBJ_EVENT_GFX_PROJECT_PIXELS';ops=[dict(action='create',table='assets',id=b['id'],value=b),dict(action='create',table='texts',id='Studio_Pixel_Text',value='KEEP$')]
        events=copy.deepcopy(authoring.snapshot()['events']['PalletTown']);npc=copy.deepcopy(events['objects'][0]);npc.update(local_id='STUDIO_PIXEL_NPC',graphics_id='OBJ_EVENT_GFX_PROJECT_PIXELS',x=9,y=9,script='0',flag='0');events['objects'].append(npc)
        ops.append(dict(action='put',table='events',id='PalletTown',value=events))
        context=authoring.read();context['value']={'operations':ops};before=copy.deepcopy(context)
        result=tools.preview(dict(operations=[self.pixel_op(b)]),context);draft=result['drafts'][0]
        self.assertEqual(len(result['drafts']),1);self.assertEqual(draft['table'],'project');self.assertEqual(draft['value']['operations'][:len(ops)],ops)
        self.assertEqual(context,before)
        self.assertEqual(draft['asset_reviews'][0]['before'],b)
        self.assertEqual(draft['asset_reviews'][0]['value'],draft['value']['operations'][-1]['value'])
        final=authoring.plan(draft['value']['operations'],with_state=True)['state']
        expected=apply(b,json.loads(self.pixel_op(b)['args_json']))
        self.assertEqual(next(v for v in final['assets']['tilesets'] if v['id']==b['id']),expected)
        tools.save_batch(result['drafts']);self.assertEqual(tools.read_target('assets',b['id'])['value'],expected)
        self.assertEqual(authoring.projected_record('texts','Studio_Pixel_Text',[])['value'],'KEEP$')
        self.assertEqual(authoring.snapshot()['events']['PalletTown']['objects'][-1]['graphics_id'],'OBJ_EVENT_GFX_PROJECT_PIXELS')
    def test_created_sprite_copy_then_paint_saves_in_same_transaction(self):
        b=self.bundle();args=dict(item=b['sprites'][0]['id'],source_frame=0,target_frame=8,flip_x=True)
        ops=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=[dict(action='create',table='assets',id=b['id'],value=b)]))),dict(tool='assets.frame.copy',target=b['id'],args_json=json.dumps(args)),self.pixel_op(b)]
        result=tools.preview(dict(operations=ops));expected=apply(copy_frame(b,args),json.loads(self.pixel_op(b)['args_json']))
        self.assertEqual(result['drafts'][0]['value']['operations'][-1]['value'],expected)
        tools.save_batch(result['drafts']);self.assertEqual(tools.read_target('assets',b['id'])['value'],expected)

    def test_same_proposal_clone_and_pixel_patch_and_conflict_rejection(self):
        b=self.bundle();authoring.save(dict(operations=[dict(action='create',table='assets',id=b['id'],value=b)]),authoring.read()['revision'])
        copied=copy.deepcopy(b);copied['id']='project-pixel-copy'
        plan=dict(operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=[dict(action='clone',table='assets',id=copied['id'],source=b['id'])]))),self.pixel_op(copied)])
        result=tools.preview(plan);ops=result['drafts'][0]['value']['operations'];self.assertEqual(ops[0]['action'],'create');self.assertEqual(ops[1]['action'],'put')
        self.assertEqual(ops[1]['value']['sprites'][0]['frames'][8][50],15)
        self.assertIsNone(result['drafts'][0]['asset_reviews'][0]['before'])
        self.assertEqual(result['drafts'][0]['asset_reviews'][0]['id'],copied['id'])
        self.assertEqual(tools.read_target('assets',b['id'])['value'],b)
        context=authoring.read();context['drafts']=[tools.read_target('assets',b['id'])]
        with self.assertRaisesRegex(ValueError,'独立草稿'):tools.preview(dict(operations=[self.pixel_op(b)]),context)
        with self.assertRaisesRegex(ValueError,'不存在'):tools.preview(dict(operations=[self.pixel_op(copied)]),authoring.read())
if __name__=='__main__':unittest.main()
