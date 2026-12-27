import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import studio_sprite_prefab as convert
import studio_battle_art
import studio_content_tools as content

def bundle():
 return dict(version=1,id='sprite_prefab_test',name='Fixture',palette=['#000000','#123456','#abcdef']+['#000000']*13,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='tree',name='Tree',width=24,height=40,frames=[[1 if x<16 and y<32 else 0 for y in range(40) for x in range(24)],[2]*960],fps=6)])

class SpritePrefabTests(unittest.TestCase):
 def test_pixels_padding_transparency_and_frame_choice(self):
  original=bundle();before=copy.deepcopy(original)
  for frame in (0,1):
   result=convert.convert(original,dict(sprite='tree',frame=frame,prefab='tree_map'))
   image=studio_battle_art.render(result,'tree_map');self.assertEqual(image.size,(32,48))
   colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(original['palette'])]
   expected=b''.join(colors[i] for i in original['sprites'][0]['frames'][frame])
   self.assertEqual(image.crop((0,0,24,40)).tobytes(),expected)
   self.assertEqual(image.crop((24,0,32,48)).getchannel('A').getextrema(),(0,0))
   self.assertEqual(image.crop((0,40,32,48)).getchannel('A').getextrema(),(0,0))
   if frame==0:self.assertIn(None,result['prefabs'][0]['cells'])
   again=convert.convert(result,dict(sprite='tree',frame=frame,prefab='copy'))
   self.assertEqual(len(again['tiles']),len(result['tiles']));self.assertEqual(len(again['metatiles']),len(result['metatiles']))
  self.assertEqual(original,before)
 def test_ai_pending_asset_and_attributes(self):
  value=bundle();plan=dict(operations=[dict(tool='assets.sprite-to-prefab',target=value['id'],args_json=json.dumps(dict(sprite='tree',prefab='building',collision=3,layer=1)))])
  result=content.preview(plan,dict(drafts=[dict(table='assets',id=value['id'],value=value,revision='new')]))
  draft=result['drafts'][0]['value'];self.assertEqual(draft['sprites'],value['sprites'])
  self.assertTrue(all(m['collision']==3 and m['layer']==1 for m in draft['metatiles']))
 def test_conversion_mount_and_stamp_in_one_proposal(self):
  import firered_studio as studio
  value=bundle()
  op=lambda tool,target,**args:dict(tool=tool,target=target,args_json=json.dumps(args))
  before=studio.read_map('PalletTown')['blocks']
  plan=dict(operations=[op('assets.replace',value['id'],value=value),op('assets.sprite-to-prefab',value['id'],sprite='tree',prefab='tree_map',collision=3),op('map.mount','PalletTown',asset=value['id']),op('map.stamp','PalletTown',prefab=value['id']+':tree_map',x=0,y=0)])
  result=content.preview(plan)
  layout=next(d['value'] for d in result['drafts'] if d['table']=='maps')
  self.assertNotEqual(layout['blocks'][0],before[0])
  self.assertEqual((layout['blocks'][0]>>10)&3,3)
  self.assertEqual(layout['blocks'][1],before[1],'transparent prefab cell preserves existing map')
  self.assertEqual(studio.read_map('PalletTown')['blocks'],before)
 def test_underlay_preserves_banks_flips_and_transparent_holes(self):
  value=bundle();value['extra_palettes']=[['#000000','#778899','#ddeeff']+['#000000']*13]
  value['tiles']=[dict(id='ground',name='Ground',palette_index=1,pixels=[2]+[1]*63)]
  value['metatiles']=[dict(id='grass',name='Grass',tiles=[dict(tile='ground',flip_x=True)]*4+[None]*4,collision=0,elevation=3,layer=0,behavior=0)]
  value['sprites'][0]['frames'][1][0]=0;value['sprites'][0]['frames'][1][7]=0
  before=copy.deepcopy(value)
  result=convert.convert(value,dict(sprite='tree',frame=1,prefab='with_ground',ground='grass'))
  image=studio_battle_art.render(result,'with_ground')
  self.assertEqual(image.getpixel((0,0)),(0x77,0x88,0x99,255))
  self.assertEqual(image.getpixel((7,0)),(0xdd,0xee,0xff,255))
  self.assertEqual(image.getpixel((1,0)),(0xab,0xcd,0xef,255))
  self.assertEqual(image.getpixel((24,0)),(0x77,0x88,0x99,255))
  self.assertEqual(image.getchannel('A').getextrema(),(255,255))
  self.assertEqual(result['extra_palettes'],value['extra_palettes']);self.assertEqual(value,before)
  again=convert.convert(result,dict(sprite='tree',frame=1,prefab='second',ground='grass'))
  self.assertEqual(len(again['metatiles']),len(result['metatiles']))
  for change in ('transparent','upper','unknown'):
   broken=copy.deepcopy(value);args=dict(sprite='tree',prefab='bad',ground='grass')
   if change=='transparent':broken['tiles'][0]['pixels'][0]=0
   elif change=='upper':broken['metatiles'][0]['tiles'][4]=dict(tile='ground')
   else:args['ground']='missing'
   with self.subTest(change=change),self.assertRaises(ValueError):convert.convert(broken,args)
 def test_invalid_requests_do_not_mutate_source(self):
  value=bundle();before=copy.deepcopy(value)
  for args in [dict(sprite='missing',prefab='x'),dict(sprite='tree',prefab='x',frame=2),dict(sprite='tree',prefab='x',collision=9),dict(sprite='tree',prefab='../bad')]:
   with self.assertRaises(ValueError):convert.convert(value,args)
  filled=convert.convert(value,dict(sprite='tree',prefab='x'))
  with self.assertRaises(FileExistsError):convert.convert(filled,dict(sprite='tree',prefab='x'))
  self.assertEqual(value,before)
if __name__=='__main__':unittest.main()
