import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content
import studio_assets,studio_ow

class ItemArtTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name);(self.root/'assets').mkdir()
        for src in (studio.ROOT/'assets').iterdir():
            dst=self.root/'assets'/src.name
            if src.name=='editor':shutil.copytree(src,dst)
            elif src.name in ('items.json','item_icons.json'):shutil.copy2(src,dst)
            else:dst.symlink_to(src)
        (self.root/'crates').symlink_to(studio.ROOT/'crates')
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.bundle=dict(version=1,id='item_art_test',name='道具测试',palette=['#000000','#abcdef']+['#ffffff']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='icon',name='图标',width=24,height=24,frames=[[0]+[1]*575])])
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def plan(self):
        return dict(operations=[dict(tool='assets.replace',target=self.bundle['id'],args_json=json.dumps(dict(value=self.bundle))),dict(tool='item.create',target='ART_POTION',args_json=json.dumps(dict(template='POTION'))),dict(tool='item.bind-art',target='ART_POTION',args_json=json.dumps(dict(asset=self.bundle['id'],sprite='icon')))])
    def test_save_preview_and_binding_protection(self):
        before=(self.root/'assets/items.json').read_bytes();proposal=content.preview(self.plan())
        self.assertEqual((self.root/'assets/items.json').read_bytes(),before)
        content.save_batch(proposal['drafts']);record=studio.read_record('items','ART_POTION');key=studio_ow.name(self.bundle['id'],'icon')
        self.assertEqual(record['value']['icon'],key);self.assertIn(key,record['choices']['icon'])
        self.assertIn('editor/tilesets.json',json.dumps(record['resources']))
        self.assertEqual(json.loads((self.root/'assets/item_icons.json').read_text())['items']['ART_POTION'],key)
        bad=copy.deepcopy(self.bundle);bad['sprites']=[]
        with self.assertRaisesRegex(ValueError,'道具使用'):studio_assets.save(self.root,bad,studio_assets.revision(self.bundle))
    def test_copy_native_icon_exact_pixels(self):
        plan=self.plan();plan['operations'][0]=dict(tool='assets.copy-resource',target=self.bundle['id'],args_json=json.dumps(dict(table='items',id='POTION',card=0,sprite='icon',name='Copied potion')))
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        import base64,io
        from PIL import Image
        def pixels(key):
            uri=studio.read_record('items',key)['resources']['cards'][0]['image']
            return Image.open(io.BytesIO(base64.b64decode(uri.split(',')[1]))).convert('RGBA')
        a,b=pixels('POTION'),pixels('ART_POTION');self.assertEqual(a.size,(24,24));self.assertEqual(a.size,b.size)
        for x,y in zip(a.getdata(),b.getdata()):
            self.assertEqual(x[3],y[3])
            if x[3]:self.assertEqual(x,y)

    def test_native_binding_preserves_table_and_can_restore(self):
        before=json.loads((self.root/'assets/items.json').read_text())
        original=studio.read_record('items','POTION');plan=self.plan()
        plan['operations']=[plan['operations'][0],dict(tool='item.bind-art',target='POTION',args_json=json.dumps(dict(asset=self.bundle['id'],sprite='icon')))]
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        after=json.loads((self.root/'assets/items.json').read_text())
        for row in after:row.pop('icon',None)
        expected=copy.deepcopy(before)
        for row in expected:row.pop('icon',None)
        self.assertEqual(after,expected)
        with self.assertRaises(FileExistsError):studio.save_record('items','POTION',original['value'],original['revision'])
        record=studio.read_record('items','POTION');self.assertEqual(record['value']['icon'],studio_ow.name(self.bundle['id'],'icon'))
        self.assertNotIn('behavior',record['value'])
        record['value']['icon']=original['value']['icon'];studio.save_record('items','POTION',record['value'],record['revision'])
        bad=copy.deepcopy(self.bundle);bad['sprites']=[]
        studio_assets.save(self.root,bad,studio_assets.revision(self.bundle))
        self.assertEqual(studio.read_record('items','POTION')['value'],original['value'])

    def test_native_patch_and_invalid_binding(self):
        plan=self.plan();plan['operations']=[plan['operations'][0],dict(tool='item.bind-art',target='POTION',args_json=json.dumps(dict(asset=self.bundle['id'],sprite='icon'))),dict(tool='record.patch',target='items:POTION',args_json=json.dumps(dict(path=['price'],value=450)))]
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        record=studio.read_record('items','POTION');self.assertEqual(record['value']['price'],450)
        record['value']['icon']='studio_missing'
        with self.assertRaisesRegex(ValueError,'24×24'):studio.save_record('items','POTION',record['value'],record['revision'])

    def test_late_asset_removal_rejected(self):
        plan=self.plan();bad=copy.deepcopy(self.bundle);bad['sprites']=[]
        plan['operations'].append(dict(tool='assets.replace',target=bad['id'],args_json=json.dumps(dict(value=bad))))
        with self.assertRaisesRegex(ValueError,'24×24'):content.preview(plan)
    def test_patch_after_binding(self):
        plan=self.plan();plan['operations'].append(dict(tool='record.patch',target='items:ART_POTION',args_json=json.dumps(dict(path=['heal'],value=30))))
        proposal=content.preview(plan);content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_record('items','ART_POTION')['value']['heal'],30)
    def test_incompatible_size_rejected(self):
        self.bundle['sprites'][0].update(width=32,height=32,frames=[[1]*1024])
        with self.assertRaisesRegex(ValueError,'24×24'):content.preview(self.plan())

if __name__=='__main__':unittest.main()
