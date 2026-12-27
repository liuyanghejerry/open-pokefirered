import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import firered_studio as studio,studio_content_tools as content,studio_tileset_animation_art as art
from test_studio_record_removal import RecordRemovalTests
from check_studio_assistant_script_catalog import hashes
class TilesetAnimationTests(unittest.TestCase):
 setUp=RecordRemovalTests.setUp
 tearDown=RecordRemovalTests.tearDown
 op=RecordRemovalTests.op
 def plan(self,*ops,context=None):return content.preview(dict(operations=list(ops)),context)
 def test_all_native_slots_copy_losslessly_and_save_bind_restore(self):
  before=hashes(self.root);raw=(self.root/'assets/tileset_anims.bin').read_bytes();operations=[]
  for i,(slot,spec) in enumerate(art.SLOTS.items()):
   key='map_anim_'+str(i);bundle=art.create(studio,key,dict(slot=slot));sprite=bundle['sprites'][0];w,h,n=art.shape(spec);self.assertEqual((sprite['width'],sprite['height'],len(sprite['frames'])),(w,h,n))
   for frame,pixels in enumerate(sprite['frames']):
    decoded=bytes(pixels[(tile//(w//8)*8+y)*w+tile%(w//8)*8+x] for tile in range(spec['tiles']) for y in range(8) for x in range(8));start=spec['blob_offset']+frame*spec['frame_bytes'];self.assertEqual(decoded,raw[start:start+spec['frame_bytes']])
   operations.extend([self.op('assets.copy-tileset-animation',key,slot=slot),self.op('assets.bind-tileset-animation',key,slot=slot,sprite='animation')])
  proposal=self.plan(*operations);self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts']);self.assertEqual(len(proposal['drafts']),8)
  for i,slot in enumerate(art.SLOTS):
   b=studio.studio_assets.read(self.root,'map_anim_'+str(i));self.assertEqual(b['value']['tileset_animations'][slot],'animation')
  for i,slot in enumerate(art.SLOTS):content.save_batch(self.plan(self.op('assets.bind-tileset-animation','map_anim_'+str(i),slot=slot,sprite=None))['drafts'])
  self.assertTrue(all(not b.get('tileset_animations') for b in studio.studio_assets.library(self.root)['tilesets'] if b['id'].startswith('map_anim_')))
 def test_pending_pixel_paint_keeps_other_frames_and_manual_pixels(self):
  draft=self.plan(self.op('assets.copy-tileset-animation','map_anim_flower',slot='general/Flower'))['drafts'][0];draft['value']['sprites'][0]['frames'][0][7]=13;before=hashes(self.root);context=dict(drafts=[draft]);proposal=self.plan(self.op('assets.paint-sprite','map_anim_flower',sprite='animation',frame=1,color=14,rect=[2,3,4,5]),self.op('assets.bind-tileset-animation','map_anim_flower',slot='general/Flower',sprite='animation'),context=context);s=proposal['drafts'][0]['value']['sprites'][0];self.assertEqual(s['frames'][0][7],13)
  expected=copy.deepcopy(draft['value']['sprites'][0]['frames']);w=s['width']
  for y in range(3,6):
   for x in range(2,5):expected[1][y*w+x]=14
  self.assertEqual(s['frames'],expected);self.assertEqual(before,hashes(self.root));content.save_batch(proposal['drafts']);self.assertEqual(studio.studio_assets.read(self.root,'map_anim_flower')['value']['sprites'][0]['frames'],expected)
 def test_invalid_shape_pixels_duplicate_bindings_and_retirement_guard(self):
  p=self.plan(self.op('assets.copy-tileset-animation','map_anim_guard',slot='general/Flower'),self.op('assets.bind-tileset-animation','map_anim_guard',slot='general/Flower',sprite='animation'));content.save_batch(p['drafts']);before=hashes(self.root)
  for field,bad in [('width',8),('frames',[[0]*256])]:
   value=copy.deepcopy(p['drafts'][0]['value']);value['sprites'][0][field]=bad
   with self.assertRaises(ValueError):self.plan(self.op('assets.replace','map_anim_guard',value=value))
  with self.assertRaisesRegex(ValueError,'重复绑定'):self.plan(self.op('assets.copy-tileset-animation','map_anim_duplicate',slot='general/Flower'),self.op('assets.bind-tileset-animation','map_anim_duplicate',slot='general/Flower',sprite='animation'))
  with self.assertRaises(ValueError):self.plan(self.op('record.remove','assets:map_anim_guard'))
  for args in [dict(sprite='animation',frame=True,color=1,points=[[0,0]]),dict(sprite='animation',frame=0,color=16,points=[[0,0]]),dict(sprite='animation',frame=0,color=1,rect=[0,0,99,99]),dict(sprite='animation',frame=0,color=1,points=[[-1,0]])]:
   with self.assertRaises(ValueError):self.plan(self.op('assets.paint-sprite','map_anim_guard',**args))
  self.assertEqual(before,hashes(self.root))
if __name__=='__main__':unittest.main()
