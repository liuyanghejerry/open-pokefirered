"""Run with python3 -m unittest discover -s firered/tools -p test_johto_editor.py."""
import copy
import json
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch
from urllib.request import Request, build_opener, ProxyHandler
from urllib.error import HTTPError
from http.server import ThreadingHTTPServer
import johto_editor_model as model
from johto_map_editor import Handler


class AuthoringTests(unittest.TestCase):
    def test_generic_cave_sizes_and_collision_export_match_preview(self):
        import struct,io,base64
        from PIL import Image
        for width,height in [(1,1),(9,7),(24,21)]:
            with self.subTest(size=(width,height)):
                doc=model.new_cave_document('Studio_Test_Cave',width,height)
                if width>1:
                    doc['terrain'][0]='#~'+'.'*(width-2)
                    doc['terrain'][1]='##'+'.'*(width-2)
                    doc['terrain'][2]='L'+'.'*(width-1)
                    doc['props'][3]='c'+'-'*(width-1)
                before=copy.deepcopy(doc);assets=model.compile_cave_assets(doc)
                self.assertEqual(doc,before)
                self.assertEqual(assets,model.compile_cave_assets(doc))
                ts,_,blocks=model.compile_cave(doc)
                raw=assets['files']['map.bin']
                self.assertEqual(len(raw),width*height*2)
                if width>1:
                    self.assertEqual(blocks[0][0]&0xC00,0xC00)
                    self.assertEqual(blocks[0][1]&0xC00,0xC00)
                    self.assertEqual(blocks[2][0]&0xC00,0)
                    self.assertEqual(blocks[3][0]&0xC00,0xC00)
                    ladder=blocks[2][0]&1023
                    self.assertEqual(ts.attrs[ladder-640]&511,0x61)
                result=model.preview(doc);self.assertEqual(result['anchors'],[])
                image=Image.open(io.BytesIO(base64.b64decode(result['image'].split(',')[1])))
                self.assertEqual(image.size,(width*16,height*16))
                self.assertEqual(image.tobytes(),model.render_metatiles(ts,blocks).tobytes())
                self.assertEqual(list(struct.unpack('<'+'H'*(width*height),raw)),[b for row in blocks for b in row])
        for width,height in [(0,8),(True,8),(256,1),(200,200)]:
            with self.assertRaises(ValueError):model.new_cave_document('Studio_Cave',width,height)
        doc=model.new_cave_document('Studio_Cave',9,7);doc['upper'][0]='1'+doc['upper'][0][1:]
        with self.assertRaisesRegex(ValueError,'下方不是岩层'):model.compile_cave_assets(doc)
        doc=model.new_cave_document('Studio_Cave',9,7);doc['terrain'][-1]='~'+'.'*8
        self.assertEqual(model.diagnostics(doc),[])
        self.assertEqual(model.compile_cave_assets(doc)['height'],7)

    def test_painting_water_supports_flat_southern_bank(self):
        doc=model.default_cave_document()
        rows=[list(r) for r in doc['terrain']]
        rows[2][2]='~'
        doc['terrain']=[''.join(r) for r in rows]
        self.assertEqual(model.diagnostics(doc),[])
        self.assertEqual(model.preview(doc)['errors'],[])

    def test_sealed_exit_or_floating_rock_cannot_be_saved(self):
        doc=model.default_cave_document()
        doc['terrain'][15]=doc['terrain'][15][:17]+'#'+doc['terrain'][15][18:]
        with self.assertRaisesRegex(ValueError,'出口'):
            model.save_document(doc,'new')
        doc=model.default_cave_document()
        doc['upper'][30]=doc['upper'][30][:34]+'1'+doc['upper'][30][35:]
        self.assertTrue(any('下方不是岩层' in e for e in model.diagnostics(doc)))

    def test_roundtrip_and_conflict_preserve_other_editors_work(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/'azalea-houses.json'
            with patch.object(model,'project_path',return_value=path):
                doc=model.default_house_document()
                revision=model.save_document(doc,'new')
                loaded,etag=model.read_document(doc['id'])
                self.assertEqual((loaded,etag),(doc,revision))
                edited=copy.deepcopy(doc);edited['style']='components'
                current=model.save_document(edited,etag)
                with self.assertRaises(FileExistsError):model.save_document(doc,etag)
                self.assertEqual(model.read_document(doc['id']),(edited,current))

    def test_preview_does_not_write_game_or_editable_assets(self):
        paths=[p for p in (model.ROOT/'assets/johto').rglob('*') if p.is_file()]
        before={p:p.read_bytes() for p in paths}
        for project in model.PROJECTS:
            doc,_=model.read_document(project)
            first=model.preview(doc)
            self.assertEqual(first,model.preview(doc))
            self.assertTrue(first['image'].startswith('data:image/png;base64,'))
        self.assertEqual(before,{p:p.read_bytes() for p in paths})

    def test_upper_repairs_preserve_valid_mass_and_remove_narrow_spurs(self):
        from johto_rock_terraces import resolve_upper
        doc=model.default_cave_document()
        resolved,removed=resolve_upper(model.cave_cells(doc),doc['upper'])
        self.assertEqual(resolved,doc['upper']);self.assertEqual(removed,[])
        cells=[['ROCK']*10 for _ in range(10)]
        rows=[''.join('1' if (3<=x<13 and 3<=y<13) or (x==13 and y==8) else '0' for x in range(20)) for y in range(20)]
        resolved,removed=resolve_upper(cells,rows)
        self.assertIn((13,8),removed)
        self.assertEqual(resolved[8][8],'1')
        self.assertEqual(resolve_upper(cells,resolved),(resolved,[]))
        self.assertTrue(all(rows[y][x]=='1' for y,r in enumerate(resolved) for x,c in enumerate(r) if c=='1'))

    def test_all_boundary_fixtures_render_both_layers(self):
        doc=model.default_cave_document();doc['corner_mode']='native'
        for shape in model.LAB_SHAPES:
            result=model.corner_lab(doc,shape)
            self.assertEqual(result['errors'],[])
            self.assertEqual((result['width'],result['height']),(320,704))
        materials=model.material_catalog()
        self.assertEqual(len({m['value'] for m in materials}),12)
        self.assertEqual(len({m['image'] for m in materials[:6]}),6)

    def test_export_and_preview_agree_for_new_ground_and_blocking_props(self):
        import struct,io,base64
        from PIL import Image
        import build_johto_maps as compiler
        doc,_=model.read_document('slowpoke-well');doc=copy.deepcopy(doc)
        doc['terrain'][7]=doc['terrain'][7][:14]+';'+doc['terrain'][7][15:]
        doc['props']=['-'*20 for _ in range(18)]
        doc['props'][7]='-'*14+'c'+'-'*5
        self.assertEqual(model.diagnostics(doc),[])
        reader=model.read_document
        pending={}
        compiler.NAMES.clear();compiler.BORDER_SIZES.clear();compiler.MAP_WRITES.clear()
        with patch.object(model,'read_document',side_effect=lambda p:(doc,'test') if p=='slowpoke-well' else reader(p)),patch.object(compiler,'write_asset',side_effect=lambda p,d:pending.__setitem__(p,d)):
            compiler.build()
        root=model.ROOT/'assets/johto'
        raw=pending[root/'Johto_Azalea_SlowpokeWell_B1F/map.bin']
        self.assertEqual(struct.unpack_from('<H',raw,(7*20+14)*2)[0]&0xC00,0xC00)
        ts=compiler.Tileset()
        ts.tiles=bytearray(pending[root/'well/tiles.bin'])
        ts.pal=bytearray(pending[root/'well/palettes.bin'])
        ts.primary=bytearray(pending[root/'well/metatiles_primary.bin'])
        ts.attributes=bytearray(pending[root/'well/attributes_primary.bin'])
        ts.extra=list(struct.iter_unpack('<8H',pending[root/'well/metatiles_secondary.bin']))
        ts.attrs=[a for a, in struct.iter_unpack('<I',pending[root/'well/attributes_secondary.bin'])]
        ids=[v&1023 for v, in struct.iter_unpack('<H',raw)]
        actual=model.render_metatiles(ts,[ids[y*20:(y+1)*20] for y in range(18)])
        shown=Image.open(io.BytesIO(base64.b64decode(model.preview(doc)['image'].split(',')[1])))
        self.assertEqual(actual.tobytes(),shown.tobytes())

    def test_animated_water_never_changes_rock_pixels(self):
        from build_johto_maps import Tileset
        from johto_cave_art import cave_materials
        doc=model.default_cave_document();cells=model.cave_cells(doc)
        ts=Tileset();art=cave_materials(ts,cells,doc['upper'],'native')
        before=model.render_metatiles(ts,art['blocks'])
        animations=json.loads((model.ROOT/'assets/tileset_anims.json').read_text())
        indices={i for a in animations['tilesets']['general']['anims']
                 for i in range(a['tile_offset'],a['tile_offset']+a['tiles'])}
        for i in indices:ts.tiles[i*64:(i+1)*64]=bytes([1])*64
        after=model.render_metatiles(ts,art['blocks'])
        water_changed=False
        for y,row in enumerate(cells):
            for x,c in enumerate(row):
                box=(x*16,y*16,x*16+16,y*16+16)
                same=before.crop(box).tobytes()==after.crop(box).tobytes()
                if c=='ROCK':self.assertTrue(same,f'animated water leaked into rock {x},{y}')
                if c=='WATER' and not same:water_changed=True
        self.assertTrue(water_changed)

    def test_flat_bank_keeps_animated_water_under_static_foreground(self):
        from build_johto_maps import Tileset
        from johto_cave_art import cave_materials
        import struct
        cells=[['WATER' if 2<=x<=7 and 2<=y<=7 and not(x>5 and y>5) else 'FLOOR'
                for x in range(10)] for y in range(10)]
        ts=Tileset();art=cave_materials(ts,cells,corner_mode='native')
        before=model.render_metatiles(ts,art['blocks'])
        animations=json.loads((model.ROOT/'assets/tileset_anims.json').read_text())
        indices={i for a in animations['tilesets']['general']['anims']
                 for i in range(a['tile_offset'],a['tile_offset']+a['tiles'])}
        for i in indices:ts.tiles[i*64:(i+1)*64]=bytes([1])*64
        after=model.render_metatiles(ts,art['blocks'])
        for y,row in enumerate(cells):
            for x,c in enumerate(row):
                box=(x*16,y*16,x*16+16,y*16+16)
                if c=='FLOOR':self.assertEqual(before.crop(box).tobytes(),after.crop(box).tobytes())
                else:self.assertNotEqual(before.crop(box).tobytes(),after.crop(box).tobytes())
        # The straight southern bank must retain both visible static shoreline
        # pixels and animated water below it, with no transparency holes.
        box=(3*16,7*16,4*16,8*16)
        a=list(before.crop(box).getdata());b=list(after.crop(box).getdata())
        self.assertTrue(any(p==q for p,q in zip(a,b)))
        self.assertTrue(any(p!=q for p,q in zip(a,b)))
        self.assertTrue(all(p[3]==255 for p in a))

    def test_half_tile_staircase_resolves_into_whole_corner_components(self):
        from johto_rock_terraces import resolve_upper,concave_components
        cells=[['ROCK']*12 for _ in range(12)]
        mask=[''.join('1' if 3<=y<21 and 3<=x<min(21,6+y) else '0' for x in range(24)) for y in range(24)]
        rows,removed=resolve_upper(cells,mask)
        self.assertTrue(removed)
        self.assertEqual(resolve_upper(cells,rows),(rows,[]))
        points={(x,y) for y,row in enumerate(rows) for x,c in enumerate(row) if c=='1'}
        corners=list(concave_components(points,24,24));self.assertTrue(corners)
        for x,y,missing in corners:
            self.assertEqual((x%2,y%2),(1,1),'corner must fit a whole native 16px component')
            ox,oy=[(0,0),(-2,0),(0,-2),(-2,-2)][missing]
            self.assertTrue({(x+ox+dx,y+oy+dy) for dx in (0,1) for dy in (0,1)}<=points)

    def test_http_editor_and_invalid_import(self):
        class QuietHandler(Handler):
            def log_message(self,*args):pass
        server=ThreadingHTTPServer(('127.0.0.1',0),QuietHandler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        opener=build_opener(ProxyHandler({}));base=f'http://127.0.0.1:{server.server_port}'
        def post(path,doc,origin=None):
            headers={'Content-Type':'application/json'}
            if origin:headers['Origin']=origin
            return opener.open(Request(base+path,data=json.dumps(doc).encode(),headers=headers),timeout=10)
        try:
            for path,needle in [('/editor/','地图工坊'),('/editor/editor.js','finishStroke'),('/api/editor/projects','slowpoke-well')]:
                with opener.open(base+path) as response:self.assertIn(needle,response.read().decode())
            doc=model.default_cave_document();doc['corner_mode']='native'
            for endpoint in ('preview','lab','terraces','repair-upper'):
                with post('/api/editor/'+endpoint,{'document':doc}) as response:self.assertEqual(response.status,200)
            generic=model.new_cave_document('Studio_HTTP_Cave',24,21)
            generic['terrain']=['#'*24 for _ in range(21)]
            with post('/api/editor/terraces',{'document':generic}) as response:
                generated=json.load(response)['document']
                self.assertEqual((len(generated['upper']),len(generated['upper'][0])),(42,48))
                self.assertEqual(model.validate(generated),generated)
            for endpoint in ('preview','repair-upper'):
                with post('/api/editor/'+endpoint,{'document':generated}) as response:self.assertEqual(response.status,200)
            doc['terrain']=['invalid']
            with self.assertRaises(HTTPError) as error:post('/api/editor/save',{'document':doc,'revision':'new'})
            self.assertEqual(error.exception.code,400);error.exception.close()
            with self.assertRaises(HTTPError) as error:post('/api/editor/build',{},'http://unrelated.example')
            self.assertEqual(error.exception.code,403);error.exception.close()
        finally:
            server.shutdown();server.server_close();thread.join()


if __name__=='__main__':unittest.main()
