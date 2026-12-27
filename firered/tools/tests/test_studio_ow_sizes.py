import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,tempfile,unittest
from pathlib import Path
import studio_assets,studio_ow,studio_resources
class OwSizesTests(unittest.TestCase):
    def test_static_and_walking_sizes_match_preview(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp);(root/'crates/firered-data/src').mkdir(parents=True);(root/'crates/firered-data/src/sprites_gen.rs').write_text('')
            for width,height in ((16,16),(16,32),(32,32),(64,64),(17,33),(128,128),(8,8)):
                for count in (1,9):
                    sprite=dict(id='npc',name='NPC',width=width,height=height,frames=[[1 if i%width==min(2,width-1) else 0 for i in range(width*height)] for _ in range(count)])
                    bundle=dict(version=1,id='test',name='Test',palette=['#000000','#abcdef']+['#000000']*14,tiles=[],metatiles=[],prefabs=[],sprites=[sprite])
                    self.assertTrue(studio_ow.compatible(sprite));sheet=studio_ow.sheets(root,[bundle])[studio_ow.name('test','npc')]
                    self.assertEqual((sheet['width'],sheet['height']),(width*count,height));self.assertEqual(len(sheet['raw']),width*count*height*4)
                    images=[]
                    for direction in ('DOWN','UP','LEFT','RIGHT'):
                        event=dict(x=1,y=1,graphics_id='OBJ_EVENT_GFX_'+studio_ow.name('test','npc').upper(),movement_type='MOVEMENT_TYPE_FACE_'+direction)
                        card=studio_resources.npc_sprites(root,dict(objects=[event]),[bundle])[0];self.assertNotIn('missing',card);self.assertEqual((card['width'],card['height']),(width,height));images.append(card['image'])
                    if count==1:self.assertEqual(len(set(images)),1)
            sprite['frames']=sprite['frames'][:2];self.assertFalse(studio_ow.compatible(sprite))
if __name__=='__main__':unittest.main()
