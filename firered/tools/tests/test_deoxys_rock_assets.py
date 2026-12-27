"""Native indexed rock and palette extraction, independent of game rendering."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import importlib.util
import tempfile
import unittest
from pathlib import Path
from PIL import Image

ROOT=Path(__file__).resolve().parents[2]
REF=Path('/tmp/open-pokefirered-audit-reference')

@unittest.skipUnless(REF.is_dir(),'local reference checkout required')
class DeoxysRockAssets(unittest.TestCase):
    def test_object_graphics_sizes_match_original_and_fit_strips(self):
        import json
        spec=importlib.util.spec_from_file_location('converter_sizes',ROOT/'tools/firered-asset-converter/convert.py')
        converter=importlib.util.module_from_spec(spec);spec.loader.exec_module(converter)
        sizes=json.loads((ROOT/'assets/object_graphics_sizes.json').read_text())
        self.assertEqual(sizes,converter.object_graphics_sizes(REF))
        self.assertEqual(sizes['meteorite'],[32,32])
        self.assertEqual(sizes['snorlax'],[32,32])
        index=json.loads((ROOT/'assets/sprites/npc_index.json').read_text())
        for name,(w,h) in sizes.items():
            if name in index and not index[name].get('skipped'):
                self.assertEqual(index[name]['height'],h,name)
                self.assertEqual(index[name]['width']%w,0,name)

    def test_script_map_numbers_match_original_group_order(self):
        import json
        groups=json.loads((REF/'data/maps/map_groups.json').read_text())
        actual=json.loads((ROOT/'assets/map_numbers.json').read_text())
        expected={}
        for group,key in enumerate(groups['group_order']):
            for number,name in enumerate(groups[key]):
                header=json.loads((REF/'data/maps'/name/'map.json').read_text())
                expected[header['id']]=[group,number]
        self.assertEqual(actual,expected)
        self.assertEqual(actual['MAP_BIRTH_ISLAND_EXTERIOR'],[2,56])

    def test_all_original_pixels_and_stage_palettes(self):
        src=Image.open(REF/'graphics/object_events/pics/misc/birth_island_stone.png')
        indices=bytes(src.getdata())
        self.assertEqual(indices,(ROOT/'assets/deoxys_rock/indices.bin').read_bytes())
        raw=(ROOT/'assets/deoxys_rock/stages.bin').read_bytes()
        self.assertEqual(len(raw),11*32*32*4)
        frames=[]
        for stage in range(11):
            lines=(REF/f'graphics/field_specials/deoxys_rock_{stage}.pal').read_text().splitlines()
            colors=[[int(v) for v in row.split()] for row in lines[3:19]]
            frame=raw[stage*4096:(stage+1)*4096];frames.append(frame)
            for i,index in enumerate(indices):
                expected=bytes([((c//8)<<3)|((c//8)>>2) for c in colors[index]]+[255 if index else 0])
                self.assertEqual(frame[i*4:i*4+4],expected)
        self.assertEqual(len(set(frames)),11)
        fragments=(ROOT/'assets/deoxys_rock/fragments.bin').read_bytes()
        self.assertEqual(len(fragments),4*8*8*4)
        for corner,name in enumerate(('top_left','top_right','bottom_left','bottom_right')):
            fragment=Image.open(REF/f'graphics/field_effects/pics/deoxys_rock_fragment_{name}.png')
            for i,index in enumerate(fragment.getdata()):
                expected=bytes([((c//8)<<3)|((c//8)>>2) for c in colors[index]]+[255 if index else 0])
                offset=corner*256+i*4
                self.assertEqual(fragments[offset:offset+4],expected)
        spec=importlib.util.spec_from_file_location('convert',ROOT/'tools/firered-asset-converter/convert.py');converter=importlib.util.module_from_spec(spec);spec.loader.exec_module(converter)
        self.assertEqual(converter.npc_png_name(REF,'OBJ_EVENT_GFX_METEORITE'),REF/'graphics/object_events/pics/misc/birth_island_stone.png')
        with tempfile.TemporaryDirectory() as directory:
            converter.extract_deoxys_rock(REF,Path(directory))
            self.assertEqual(raw,(Path(directory)/'deoxys_rock/stages.bin').read_bytes())
            self.assertEqual(fragments,(Path(directory)/'deoxys_rock/fragments.bin').read_bytes())

if __name__=='__main__':unittest.main()
