import copy
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_layouts as layouts
import studio_regions as regions
import studio_world_map as world

class RegionTests(unittest.TestCase):
    def setUp(self):
        self.real=studio.ROOT
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'crates').symlink_to(self.real/'crates',target_is_directory=True)
        (self.root/'assets').mkdir();(self.root/'assets/editor').mkdir()
        for p in (self.real/'assets').iterdir():
            if p.name!='editor':(self.root/'assets'/p.name).symlink_to(p,target_is_directory=p.is_dir())
        (self.root/'assets/editor/world-maps.json').write_bytes((self.real/'assets/editor/world-maps.json').read_bytes())
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
    def tearDown(self):self.patch.stop();self.tmp.cleanup()
    def create(self,name='Custom_Test',w=12,h=10):studio.create_map(name,'PalletTown',w,h,0x3001)
    def test_long_region_preview_keeps_native_tile_pixels(self):
        import base64,io
        from PIL import Image
        for name in ('Route16','Route17'):
            info=studio.map_info(name);layout=layouts.effective(studio.ROOT,name,info)
            image=Image.open(io.BytesIO(base64.b64decode(regions.thumbnail(name).split(',')[1])))
            self.assertEqual(image.size,(layout['width']*16,layout['height']*16))
            atlas=studio.atlas(info)[0];tile=layout['blocks'][0]&1023
            self.assertEqual(image.crop((0,0,16,16)).tobytes(),atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16)).tobytes())
            self.assertEqual(regions.thumbnail(name),regions.thumbnail(name,info,layout))
    def test_new_map_resize_events_isolation_and_metadata(self):
        self.create();info=studio.map_info('Custom_Test');self.assertEqual(info['template_map'],'PalletTown')
        before=studio.read_map('Custom_Test');self.assertEqual(before['blocks'],[0x3001]*120)
        self.assertEqual(before['events']['objects'],[]);self.assertEqual(before['events']['warps'],[])
        studio.save_map('Custom_Test',[0x3001]*156,before['revision'],13,12)
        self.assertEqual(layouts.entry(self.root,'Custom_Test')['template_map'],'PalletTown')
        self.assertEqual(studio.map_info('Custom_Test')['width'],13)
        self.assertIsNone(layouts.entry(self.root,'PalletTown'))
        with self.assertRaises(FileExistsError):self.create()
        with self.assertRaises(ValueError):studio.create_map('../oops','PalletTown',2,2,0x3001)
        with self.assertRaises(ValueError):studio.create_map('Bad','Custom_Test',2,2,0x3001)
        with self.assertRaises(ValueError):studio.create_map('Bad','PalletTown',255,255,0x3001)
    def test_multiple_connection_segments_and_overlap_rejection(self):
        self.create('Segment_A',8,12);self.create('Segment_B',8,4);self.create('Segment_C',8,5)
        r=regions.read();v=copy.deepcopy(r['value'])
        v['links'] += [dict(source='Segment_A',target='Segment_B',direction='right',offset=0),dict(source='Segment_A',target='Segment_C',direction='right',offset=6)]
        after=regions.save(v,r['revision'])
        links=json.loads(layouts.entry(self.root,'Segment_A')['events_json'])['connections'];self.assertEqual(len(links),2)
        bad=copy.deepcopy(after['value']);bad['links'][-1]['offset']=3
        with self.assertRaisesRegex(ValueError,'区段重叠'):regions.save(bad,after['revision'])
        # Touching ends are allowed; clipping outside the source edge is allowed.
        v=copy.deepcopy(after['value']);v['links'][-1]['offset']=4
        regions.save(v,after['revision'])

    def test_connections_warps_and_conflict_are_atomic(self):
        self.create('Custom_A');self.create('Custom_B')
        r=regions.read();v=copy.deepcopy(r['value'])
        v['links'] += [dict(source='Custom_A',target='Custom_B',direction='right',offset=2),dict(source='Custom_B',target='Custom_A',direction='left',offset=-2)]
        v['warps']={'Custom_A':[dict(x=2,y=2,elevation=0,dest_map_name='Custom_B',dest_warp_id=0)],'Custom_B':[dict(x=3,y=3,elevation=0,dest_map_name='Custom_A',dest_warp_id=0)]}
        after=regions.save(v,r['revision'])
        events=json.loads(layouts.entry(self.root,'Custom_A')['events_json'])
        self.assertEqual(events['connections'][0]['map_name'],'Custom_B');self.assertEqual(events['warps'][0]['dest_warp_id'],0)
        self.assertEqual(layouts.entry(self.root,'Custom_A')['template_map'],'PalletTown')
        with self.assertRaises(FileExistsError):regions.save(v,r['revision'])
        bad=copy.deepcopy(after['value']);bad['links'][-1]['offset']=255
        original=layouts.path(self.root).read_bytes()
        with self.assertRaises(ValueError):regions.save(bad,after['revision'])
        self.assertEqual(layouts.path(self.root).read_bytes(),original)
        bad=copy.deepcopy(after['value']);bad['warps']={'Custom_A':[dict(x=2,y=2,elevation=0,dest_map_name='Custom_B',dest_warp_id=99)]}
        with self.assertRaises(ValueError):regions.save(bad,after['revision'])
        self.assertEqual(layouts.path(self.root).read_bytes(),original)
        # Shrinking must not orphan newly authored entry coordinates.
        m=studio.read_map('Custom_A')
        with self.assertRaisesRegex(ValueError,'裁掉'):studio.save_map('Custom_A',[0x3001]*4,m['revision'],2,2)
    def test_defaults_connections_align_and_native_noop_does_not_copy_maps(self):
        r=regions.read();p=r['value']['regions'][0]['positions'];pallet=next(n for n in r['nodes'] if n['id']=='PalletTown');route=next(n for n in r['nodes'] if n['id']=='Route1')
        self.assertEqual(p['Route1']['x'],p['PalletTown']['x'])
        self.assertEqual(p['Route1']['y']+route['height'],p['PalletTown']['y'])
        regions.save(r['value'],r['revision']);self.assertEqual(layouts.document(self.root)['maps'],{})
    def test_world_roundtrip_bounds_bindings_and_preserve_fly(self):
        self.create();r=world.read();v=copy.deepcopy(r['value']);w=v['regions'][1]
        w['cells'][0]=3;w['locations'].append(dict(id='CUSTOM_PLACE',name='TEST PLACE',x=1,y=1,width=2,height=1,kind='landmark',maps=['Custom_Test']))
        saved=world.save(v,r['revision']);self.assertEqual(saved['value'],v)
        with self.assertRaises(FileExistsError):world.save(v,r['revision'])
        bad=copy.deepcopy(v);bad['regions'][1]['locations'][-1]['width']=20
        with self.assertRaisesRegex(ValueError,'超出'):world.save(bad,saved['revision'])
        bad=copy.deepcopy(v);bad['regions'][0]['locations'].pop(0)
        with self.assertRaisesRegex(ValueError,'飞行地点'):world.save(bad,saved['revision'])
        bad=copy.deepcopy(v);bad['regions'][1]['locations'][0]['maps'].append('Custom_Test')
        with self.assertRaisesRegex(ValueError,'重复'):world.save(bad,saved['revision'])

if __name__=='__main__':unittest.main()
