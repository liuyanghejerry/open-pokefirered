"""Content edits run in temporary project roots; provider requests are mocked."""
import base64, copy, io, json, os, shutil, tempfile, unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import firered_studio as studio
import studio_assets as assets
import studio_content_tools as content
import studio_images as images
import studio_layouts as layouts


def bundle():
    return dict(version=1,id='test_pack',name='测试素材',palette=['#000000']+['#a08060']*15,
        tiles=[dict(id='plank',name='木板',pixels=[1 if i%3 else 0 for i in range(64)])],
        metatiles=[dict(id='floor',name='地板',tiles=[dict(tile='plank')]*4+[None]*4,collision=0,elevation=3,behavior=0,layer=0)],
        prefabs=[dict(id='house',name='测试组合',width=2,height=1,cells=['floor','floor'])],sprites=[])

class ContentTests(unittest.TestCase):
    def setUp(self):
        self.real=studio.ROOT;self.info=studio.map_info('PalletTown');self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir()
        for name in ('pokedex.json','trainers.json','items.json'):shutil.copy(self.real/'assets'/name,self.root/'assets'/name)
        self.patches=[patch.object(studio,'ROOT',self.root),patch.object(studio,'map_info',return_value=self.info)]
        for p in self.patches:p.start()
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
        self.temp.cleanup()
    def test_asset_mount_roundtrip_and_limits(self):
        b=bundle();rev=assets.save(self.root,b,'new')['revision'];self.assertEqual(assets.read(self.root,b['id'])['revision'],rev)
        with self.assertRaises(FileExistsError):assets.save(self.root,b,'new')
        bad=copy.deepcopy(b);bad['metatiles'][0]['tiles'][0]['tile']='unknown'
        with self.assertRaises(ValueError):assets.validate(bad)
        d=content.read_target('maps','PalletTown');mounted=studio.mount_asset('PalletTown',d['value'],b['id']);v=mounted['value'];self.assertEqual(mounted['custom_start'],1023)
        v['blocks'][0]=0x3000|1023
        studio.save_map('PalletTown',v['blocks'],d['revision'],v['width'],v['height'],v['extra'],v['border_fill'],custom_tilesets=v['custom_tilesets'])
        after=studio.read_map('PalletTown');self.assertEqual(after['blocks'][0]&1023,1023);self.assertIn(1023,after['valid']);self.assertEqual(after['custom_packs'][0]['metatiles']['floor'],1023)
        layer=layouts.entry(self.root,'PalletTown');self.assertTrue(layer['graphics']['tiles']);self.assertEqual(len(layer['metatiles'])+len(self.info['metatiles_secondary'].read_bytes())//16,384)
        self.assertLessEqual(len(self.info['tiles'].read_bytes())//64+len(layer['graphics']['tiles']),1024)
        with self.assertRaises(ValueError):assets.compile_mounts(self.info,[],[b,b])
    def test_batch_preview_stale_conflict_and_atomic_rollback(self):
        before=(self.root/'assets/pokedex.json').read_bytes()
        def op(id,hp):return dict(tool='record.patch',target='species:'+id,args_json=json.dumps(dict(path=['base_hp'],value=hp)))
        p=content.preview(dict(summary='测试',operations=[op('1',46),op('2',61)],notes=[]))
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),before)
        bad=copy.deepcopy(p['drafts']);bad[1]['value']['base_hp']=999
        with self.assertRaises(ValueError):content.save_batch(bad)
        self.assertEqual((self.root/'assets/pokedex.json').read_bytes(),before)
        content.save_batch(p['drafts']);self.assertEqual(studio.read_record('species','1')['value']['base_hp'],46);self.assertEqual(studio.read_record('species','2')['value']['base_hp'],61)
        with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
    def test_terrain_proposal_uses_shared_rules(self):
        p=content.preview(dict(operations=[dict(tool='map.paint',target='PalletTown',args_json=json.dumps(dict(brush='pond',rect=[0,0,3,3])))],notes=[]))
        self.assertEqual(len(p['drafts']),1);self.assertNotEqual(p['drafts'][0]['before']['blocks'],p['drafts'][0]['value']['blocks']);self.assertFalse(layouts.path(self.root).exists())
        with self.assertRaises(ValueError):content.preview(dict(operations=[dict(tool='map.resize',target='PalletTown',args_json=json.dumps(dict(width=2,height=2,fill=0x3001)))],notes=[]))
    def test_create_mount_stamp_in_one_proposal(self):
        operations=[dict(tool='assets.replace',target='test_pack',args_json=json.dumps(dict(value=bundle()))),dict(tool='map.mount',target='PalletTown',args_json=json.dumps(dict(asset='test_pack'))),dict(tool='map.stamp',target='PalletTown',args_json=json.dumps(dict(prefab='test_pack:house',x=0,y=0)))]
        p=content.preview(dict(operations=operations,notes=[]));self.assertEqual(len(p['drafts']),2)
        self.assertEqual(p['drafts'][1]['value']['blocks'][0]&1023,1023)
        self.assertEqual(p['drafts'][1]['value']['blocks'][1]&1023,1023)
        self.assertFalse(assets.path(self.root).exists());self.assertFalse(layouts.path(self.root).exists())
        content.save_batch(p['drafts']);self.assertEqual(studio.read_map('PalletTown')['blocks'][0]&1023,1023)

    def test_image_draft_retains_original_and_metadata(self):
        raw=io.BytesIO();Image.new('RGBA',(32,32),(120,80,60,255)).save(raw,format='PNG')
        payload=json.dumps(dict(data=[dict(b64_json=base64.b64encode(raw.getvalue()).decode())])).encode()
        with patch.dict(os.environ,{'OPENAI_API_KEY':'test-only'}):
            def transport(req,timeout):
                self.assertEqual(req.full_url,'https://api.openai.com/v1/images/generations');self.assertEqual(json.loads(req.data)['background'],'transparent');return io.BytesIO(payload)
            d=images.generate(self.root,dict(prompt='树木草稿',name='树',kind='tile',columns=1,rows=1,frame_width=16,frame_height=16),transport)
        self.assertEqual(d['status'],'draft');self.assertTrue(d['image'].startswith('data:image/png;base64,'));self.assertEqual(images.drafts(self.root)[0]['id'],d['id']);self.assertTrue((images.folder(self.root)/(d['id']+'.png')).exists())
        with patch.dict(os.environ,{},clear=True):
            with self.assertRaisesRegex(ValueError,'未配置'):images.generate(self.root,dict(prompt='test'),transport)
        with self.assertRaises(ValueError):images.read(self.root,'../secret')

if __name__=='__main__':unittest.main()
