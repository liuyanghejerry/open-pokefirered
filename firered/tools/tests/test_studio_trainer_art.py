import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_assets,studio_ow

class TrainerArtTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir()
        for source in (studio.ROOT/'assets').iterdir():
            if source.name=='editor':shutil.copytree(source,self.root/'assets/editor')
            elif source.name=='trainers.json':shutil.copy2(source,self.root/'assets/trainers.json')
            else:(self.root/'assets'/source.name).symlink_to(source)
        for name in ('crates','tools','docs'):(self.root/name).symlink_to(studio.ROOT/name)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.bundle=dict(version=1,id='portrait_test',name='训练师测试',palette=['#000000','#abcdef']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='portrait',name='立绘',width=64,height=64,frames=[[0]+[1]*4095])])
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def plan(self):
        return {'operations':[{'tool':'assets.replace','target':self.bundle['id'],'args_json':json.dumps({'value':self.bundle})},{'tool':'trainer.create','target':'ART_TEST','args_json':json.dumps({'template':'0'})},{'tool':'trainer.bind-art','target':'ART_TEST','args_json':json.dumps({'asset':self.bundle['id'],'sprite':'portrait'})}]}
    def test_batch_save_preview_and_protection(self):
        before=(self.root/'assets/trainers.json').read_bytes();proposal=content.preview(self.plan())
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),before)
        content.save_batch(proposal['drafts'])
        record=studio.read_record('trainers','ART_TEST');key=studio_ow.name(self.bundle['id'],'portrait')
        self.assertEqual(record['value']['pic'],key);self.assertIn(key,record['choices']['pic'])
        self.assertIn('editor/tilesets.json',json.dumps(record['resources']))
        broken=copy.deepcopy(self.bundle);broken['sprites']=[]
        with self.assertRaisesRegex(ValueError,'训练师使用'):studio_assets.save(self.root,broken,studio_assets.revision(self.bundle))
        self.assertEqual(studio_assets.read(self.root,self.bundle['id'])['value'],self.bundle)
    def test_display_name_patch_preserves_identity_party_and_usage(self):
        before=studio.read_record('trainers','YOUNGSTER_BEN')['value']
        plan=dict(operations=[dict(tool='record.patch',target='trainers:YOUNGSTER_BEN',args_json=json.dumps(dict(path=['name'],value='ALEX')))])
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        after=studio.read_record('trainers','YOUNGSTER_BEN')['value']
        expected=copy.deepcopy(before);expected['name']='ALEX';self.assertEqual(after,expected)
        for name in ('','X'*31,'A\nB'):
            plan['operations'][0]['args_json']=json.dumps(dict(path=['name'],value=name))
            with self.assertRaisesRegex(ValueError,'显示名称'):content.preview(plan)
        plan['operations'][0]['args_json']=json.dumps(dict(path=['id'],value='WRONG'))
        with self.assertRaises(ValueError):content.preview(plan)

    def test_patch_after_pending_art_binding(self):
        plan=self.plan();plan['operations'].append(dict(tool='record.patch',target='trainers:ART_TEST',args_json=json.dumps(dict(path=['money_mult'],value=9))))
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_record('trainers','ART_TEST')['value']['money_mult'],9)

    def test_reject_late_incompatible_asset_replacement(self):
        plan=self.plan();bad=copy.deepcopy(self.bundle);bad['sprites']=[]
        plan['operations'].append(dict(tool='assets.replace',target=bad['id'],args_json=json.dumps(dict(value=bad))))
        with self.assertRaisesRegex(ValueError,'64×64'):content.preview(plan)

    def test_copy_native_resource_and_bind_in_one_batch(self):
        plan=self.plan();plan['operations'][0]=dict(tool='assets.copy-resource',target=self.bundle['id'],args_json=json.dumps(dict(table='trainers',id='YOUNGSTER_BEN',card=0,sprite='portrait',name='Copied portrait')))
        proposal=content.preview(plan);bundle=next(d['value'] for d in proposal['drafts'] if d['table']=='assets')
        content.save_batch(proposal['drafts'])
        copied=studio.read_record('trainers','ART_TEST')['resources']['cards'][0]
        native=studio.read_record('trainers','YOUNGSTER_BEN')['resources']['cards'][0]
        import base64,io
        from PIL import Image
        a=Image.open(io.BytesIO(base64.b64decode(copied['image'].split(',')[1]))).convert('RGBA')
        b=Image.open(io.BytesIO(base64.b64decode(native['image'].split(',')[1]))).convert('RGBA')
        self.assertEqual(a.size,b.size)
        for x,y in zip(a.getdata(),b.getdata()):
            self.assertEqual(x[3],y[3])
            if x[3]:self.assertEqual(x,y)
        self.assertEqual(bundle['source_resource'],native['source'])
        with self.assertRaisesRegex(FileExistsError,'新的素材集'):content.preview(dict(operations=[plan['operations'][0]]))

    def test_resource_copy_rejects_invalid_selection(self):
        operation=dict(tool='assets.copy-resource',target='bad_resource',args_json=json.dumps(dict(table='trainers',id='YOUNGSTER_BEN',card=999)))
        with self.assertRaisesRegex(ValueError,'来源图片不存在'):content.preview(dict(operations=[operation]))
        operation['args_json']=json.dumps(dict(table='maps',id='PalletTown'))
        with self.assertRaisesRegex(ValueError,'资源来源'):content.preview(dict(operations=[operation]))

    def test_recolor_preserves_structure_and_saved_binding(self):
        plan=self.plan();plan['operations'].append(dict(tool='assets.recolor',target=self.bundle['id'],args_json=json.dumps(dict(colors={'1':'#123456','15':'#abcdef'}))))
        proposal=content.preview(plan);bundle=next(d['value'] for d in proposal['drafts'] if d['table']=='assets')
        self.assertTrue(next(d for d in proposal['drafts'] if d['table']=='assets')['image'].startswith('data:image/png;base64,'))
        expected=copy.deepcopy(self.bundle);expected['palette'][1]='#123456';expected['palette'][15]='#abcdef'
        self.assertEqual(bundle,expected);content.save_batch(proposal['drafts'])
        self.assertEqual(studio_assets.read(self.root,self.bundle['id'])['value'],expected)
        self.assertEqual(studio.read_record('trainers','ART_TEST')['value']['pic'],studio_ow.name(self.bundle['id'],'portrait'))
        for colors in ({'0':'#123456'},{'16':'#123456'},{'1':'red'},{}):
            with self.assertRaises(ValueError):content.preview(dict(operations=[dict(tool='assets.recolor',target=self.bundle['id'],args_json=json.dumps(dict(colors=colors)))]))
        self.assertEqual(studio_assets.read(self.root,self.bundle['id'])['value'],expected)

    def test_reject_incompatible_portrait(self):
        self.bundle['sprites'][0].update(width=32,height=32,frames=[[1]*1024])
        with self.assertRaisesRegex(ValueError,'64×64'):content.preview(self.plan())

if __name__=='__main__':unittest.main()
