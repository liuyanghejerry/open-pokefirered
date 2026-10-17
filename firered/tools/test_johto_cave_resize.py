import base64,copy,io,json,struct,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import johto_editor_model as model
import build_johto_maps as compiler
import firered_studio as studio
import studio_content_tools as content
import studio_regions as regions

NAME='Johto_Azalea_SlowpokeWell_B1F'
class CaveResizeTests(unittest.TestCase):
    def test_preserves_layers_and_anchors_and_rejects_cropped_events(self):
        original,_=model.read_document('slowpoke-well');old=copy.deepcopy(original)
        value=model.resize_cave(original,22,20)
        self.assertEqual(original,old)
        self.assertEqual([r[:20] for r in value['terrain'][:18]],original['terrain'])
        self.assertEqual([r[:40] for r in value['upper'][:36]],original['upper'])
        self.assertEqual(value['terrain'][15][17],'L');self.assertEqual(model.diagnostics(value),[])
        self.assertEqual(model.resize_cave(value,20,18),original)
        for w,h,fill in [(17,18,'#'),(20,15,'#'),(True,18,'#'),(255,255,'#'),(22,20,'~')]:
            with self.assertRaises(ValueError):model.resize_cave(original,w,h,fill)
        with self.assertRaisesRegex(ValueError,'裁掉'):
            model.resize_cave(value,20,18,events={'coord_events':[{'x':21,'y':19}]})

    def test_ai_save_reload_region_preview_and_export_dimensions(self):
        original,_=model.read_document('slowpoke-well')
        with tempfile.TemporaryDirectory() as temp:
            source=Path(temp)/'source.json';source.write_text(json.dumps(original))
            with patch.object(model,'project_path',return_value=source):
                before=source.read_bytes()
                operations=[dict(tool='cave.resize',target=NAME,args_json=json.dumps({'width':22,'height':20})),
                    dict(tool='cave.paint',target=NAME,args_json=json.dumps({'material':'#','points':[[17,15]]}))]
                proposal=content.preview({'operations':operations});value=proposal['drafts'][0]['value']
                self.assertEqual(source.read_bytes(),before)
                self.assertEqual((value['width'],value['height'],len(value['blocks'])),(22,20,440))
                self.assertEqual(value['source_document']['terrain'][15][17],'L','protected anchor uses resized stride')
                content.save_batch(proposal['drafts'])
                fresh=studio.read_map(NAME);self.assertEqual((fresh['width'],fresh['height']),(22,20))
                self.assertEqual(fresh['authoring']['preview']['width'],352)
                # Newly extended rock is blocked before the physical game export.
                self.assertEqual(fresh['blocks'][-1]&0xC00,0xC00)
                image=Image.open(io.BytesIO(base64.b64decode(regions.thumbnail(NAME).split(',',1)[1])))
                self.assertEqual(image.size,(352,320))
                nodes,_=regions.snapshot()
                node=next(n for n in nodes if n['id']==NAME)
                self.assertEqual((node['width'],node['height']),(22,20))
                document,_=model.read_document('slowpoke-well');out={}
                with patch.object(compiler,'write',lambda p,b:out.__setitem__(str(p),b)),patch.object(compiler,'MAP_WRITES',{}),patch.object(compiler,'NAMES',[]),patch.object(compiler,'BORDER_SIZES',{}):
                    compiler.slowpoke_well(compiler.Tileset(),'Johto_AzaleaTown')
                    out.update({str(p):b for p,b in compiler.MAP_WRITES.items()})
                prefix=str(compiler.OUT/NAME)
                self.assertEqual(len(out[prefix+'/map.bin']),22*20*2)
                events=json.loads(out[prefix+'/events.json'])
                self.assertEqual((events['warps'][0]['x'],events['warps'][0]['y']),(17,15))
                self.assertEqual(len(events['objects']),3)
                self.assertEqual(struct.unpack_from('<H',out[prefix+'/map.bin'],(11*22+7)*2)[0]&0xC00,0xC00)

if __name__=='__main__':unittest.main()
