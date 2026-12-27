import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import firered_studio as studio
import studio_metatile_copy as copy
import studio_terrain

class CopyTests(unittest.TestCase):
    def test_native_parts_pixels_and_attributes(self):
        info=studio.map_info('PalletTown');entries,attrs=studio_terrain.definitions(info)
        # Include both flip directions and different banks where possible.
        ids=[i for i,row in entries.items() if any(v&3072 for v in row)][:20]+[1]
        raw=info['tiles'].read_bytes();palette=info['palettes'].read_bytes();checked=0
        for id in ids:
            try:bundle=copy.create(studio,'copied',dict(map='PalletTown',block=id|0x7c00))
            except ValueError as e:
                self.assertIn('15 色',str(e));continue
            checked+=1;mt=bundle['metatiles'][0];tiles={t['id']:t['pixels'] for t in bundle['tiles']}
            self.assertEqual((mt['collision'],mt['elevation'],mt['behavior'],mt['layer']),(3,7,attrs[id]&511,(attrs[id]>>29)&3))
            for entry,part in zip(entries[id],mt['tiles']):
                self.assertEqual((part['flip_x'],part['flip_y']),(bool(entry&1024),bool(entry&2048)))
                for ink,new in zip(raw[(entry&1023)*64:(entry&1023)*64+64],tiles[part['tile']]):
                    if ink==0:self.assertEqual(new,0)
                    else:
                        offset=((entry>>12)*16+ink)*4
                        self.assertEqual(bytes.fromhex(bundle['palette'][new][1:]),palette[offset:offset+3])
        self.assertGreater(checked,5)
    def test_mounted_copy_keeps_composite_and_foreground_pixels(self):
        import base64,io
        from PIL import Image
        info=studio.map_info('PalletTown');native,_=studio.atlas(info);foreground,_=studio.atlas(info,foreground=True)
        layout=studio.read_map('PalletTown');mt=14
        bundle=copy.create(studio,'copied_tree',dict(map='PalletTown',block=mt|0x3c00))
        mounted=studio.mount_asset('PalletTown',layout,bundle['id'],bundle)
        new_id=mounted['custom_packs'][0]['metatiles']['metatile']
        for result in (studio.read_map('PalletTown',mounted['value']),studio.preview_mounts('PalletTown',mounted['value'])):
            for field,source in [('atlas',native),('foreground_atlas',foreground)]:
                image=Image.open(io.BytesIO(base64.b64decode(result[field].split(',')[1]))).convert('RGBA')
                actual=image.crop((new_id%16*16,new_id//16*16,new_id%16*16+16,new_id//16*16+16))
                expected=source.crop((mt%16*16,mt//16*16,mt%16*16+16,mt//16*16+16))
                self.assertEqual(actual.tobytes(),expected.tobytes(),field)

    def test_whole_tree_pattern_and_holes(self):
        blocks=[0x3c00|n for n in (14,15,22,23,30,31)]
        bundle=copy.pattern(studio,'tree',dict(map='PalletTown',width=2,height=3,blocks=blocks))
        prefab=bundle['prefabs'][0];self.assertEqual((prefab['width'],prefab['height']),(2,3));self.assertEqual(len(prefab['cells']),6)
        self.assertLess(len(bundle['tiles']),48)
        info=studio.map_info('PalletTown');native,_=studio.atlas(info)
        mounted=studio.mount_asset('PalletTown',studio.read_map('PalletTown'),'tree',bundle)
        import base64,io
        from PIL import Image
        image=Image.open(io.BytesIO(base64.b64decode(mounted['atlas'].split(',')[1]))).convert('RGBA')
        for cell,block in zip(prefab['cells'],blocks):
            n=mounted['custom_packs'][0]['metatiles'][cell];old=block&1023
            crop=lambda im,k:im.crop((k%16*16,k//16*16,k%16*16+16,k//16*16+16)).tobytes()
            self.assertEqual(crop(image,n),crop(native,old))
        holes=copy.pattern(studio,'holes',dict(map='PalletTown',width=2,height=2,blocks=[blocks[0],None,blocks[0],blocks[0]^0x400]))
        self.assertIsNone(holes['prefabs'][0]['cells'][1]);self.assertEqual(len(holes['metatiles']),2)
        self.assertNotEqual(holes['prefabs'][0]['cells'][0],holes['prefabs'][0]['cells'][3])

    def test_complete_house_multiple_palettes(self):
        import base64,io
        from PIL import Image
        info=studio.read_map('PalletTown');pattern=next(p['pattern'] for p in info['prefabs']['items'] if p['name']=='真新镇住宅')
        bundle=copy.pattern(studio,'house',dict(map='PalletTown',width=pattern['width'],height=pattern['height'],blocks=pattern['cells']))
        self.assertGreater(len(bundle['extra_palettes']),0)
        native,_=studio.atlas(studio.map_info('PalletTown'));mounted=studio.mount_asset('PalletTown',info,'house',bundle)
        image=Image.open(io.BytesIO(base64.b64decode(mounted['atlas'].split(',')[1]))).convert('RGBA')
        for cell,block in zip(bundle['prefabs'][0]['cells'],pattern['cells']):
            if cell is None:continue
            n=mounted['custom_packs'][0]['metatiles'][cell];old=block&1023
            crop=lambda im,k:im.crop((k%16*16,k//16*16,k%16*16+16,k//16*16+16)).tobytes()
            self.assertEqual(crop(image,n),crop(native,old))
        self.assertFalse(mounted['custom_packs'][0]['remapped'])

    def test_invalid_block(self):
        for block in (-1,65536,True):
            with self.assertRaises(ValueError):copy.create(studio,'copied',dict(map='PalletTown',block=block))

if __name__=='__main__':unittest.main()
