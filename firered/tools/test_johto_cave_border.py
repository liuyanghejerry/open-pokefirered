import copy
import json
import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import johto_cave_border as border
import johto_editor_model as model
import build_johto_maps as compiler
import studio_content_tools as content

class CaveBorderTests(unittest.TestCase):
    def test_invalid_and_periodic_water_seam(self):
        for value in ({'width':True,'height':1,'terrain':['#']},{'width':9,'height':1,'terrain':['#'*9]},{'width':1,'height':1,'terrain':['x']}):
            with self.assertRaises(ValueError):border.validate(value)
        border.validate(dict(width=1,height=2,terrain=['#','~']))
        border.validate(dict(width=1,height=2,terrain=['.','~']))

    def test_compiler_preserves_room_and_exports_semantic_border(self):
        original,_=model.read_document('slowpoke-well')
        def compile_document(doc):
            out={};ts=compiler.Tileset()
            with patch.object(model,'read_document',return_value=(doc,'test')),patch.object(compiler,'write_asset',side_effect=lambda p,b:out.__setitem__(str(p),b)),patch.object(compiler,'NAMES',[]),patch.object(compiler,'BORDER_SIZES',{}),patch.object(compiler,'MAP_WRITES',{}):
                compiler.slowpoke_well(ts,'Johto_AzaleaTown')
                ts.save('well')
                sizes=dict(compiler.BORDER_SIZES)
                out.update({str(p):b for p,b in compiler.MAP_WRITES.items()})
            return ts,out,sizes
        _,before,_=compile_document(original)
        doc=copy.deepcopy(original);doc['border']=dict(width=2,height=2,terrain=['HH','HH'])
        ts,after,sizes=compile_document(doc)
        path=str(compiler.OUT/'Johto_Azalea_SlowpokeWell_B1F')
        self.assertEqual(before[path+'/map.bin'],after[path+'/map.bin'])
        self.assertEqual(before[path+'/events.json'],after[path+'/events.json'])
        self.assertEqual(sizes['Johto_Azalea_SlowpokeWell_B1F'],(2,2))
        blocks=struct.unpack('<4H',after[path+'/border.bin'])
        self.assertTrue(all(v&0xC00==0xC00 for v in blocks))
        meta=after[str(compiler.OUT/'well/metatiles_secondary.bin')]
        for v in blocks:self.assertLess((v&1023)-640,len(meta)//16)
        expected=border.compile_pattern(ts,doc['border'])
        self.assertEqual(list(blocks),sum(expected,[]))
        # Changing unrelated in-map terrain must not change the border pixels.
        im=model.render_metatiles(ts,[[v&1023 for v in row] for row in expected])
        extra=compiler.Tileset();extra.metatile(__import__('PIL').Image.new('P',(16,16),3),0,0,8,covered=True)
        other=border.compile_pattern(extra,doc['border'])
        self.assertEqual(im.tobytes(),model.render_metatiles(extra,[[v&1023 for v in row] for row in other]).tobytes())

    def test_repeated_recipe_keeps_the_same_pixels(self):
        for rows in (['HH','##'],['~#','~H'],['.,',':;'],['..','~~'],['.~','~.'],['--','~~']):
            with self.subTest(rows=rows):
                small=compiler.Tileset();large=compiler.Tileset()
                a=border.compile_pattern(small,dict(width=2,height=2,terrain=rows))
                b=border.compile_pattern(large,dict(width=4,height=4,terrain=[r*2 for r in rows]*2))
                ai=model.render_metatiles(small,[[v&1023 for v in row] for row in a])
                bi=model.render_metatiles(large,[[v&1023 for v in row] for row in b])
                for x,y in ((0,0),(32,0),(0,32),(32,32)):
                    self.assertEqual(ai.tobytes(),bi.crop((x,y,x+32,y+32)).tobytes())

    def test_ai_preview_and_source_save(self):
        doc,_=model.read_document('slowpoke-well')
        with tempfile.TemporaryDirectory() as temp:
            p=Path(temp)/'slowpoke-well.json';p.write_text(json.dumps(doc))
            with patch.object(model,'project_path',return_value=p):
                raw=p.read_bytes()
                result=content.preview(dict(operations=[dict(tool='cave.border',target='Johto_Azalea_SlowpokeWell_B1F',args_json=json.dumps(dict(width=2,height=2,terrain=['##','HH'])))]))
                self.assertEqual(p.read_bytes(),raw)
                draft=result['drafts'][0]
                self.assertTrue(draft['border_image'])
                value=draft['value']['source_document']
                _,revision=model.read_document('slowpoke-well');model.save_document(value,revision)
                saved,_=model.read_document('slowpoke-well')
                self.assertEqual(saved['terrain'],doc['terrain'])
                self.assertEqual(saved['border'],value['border'])
                self.assertNotIn('blocks',saved['border'])

if __name__=='__main__':unittest.main()
