import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from unittest.mock import patch
import studio_assets as assets
from pathlib import Path
import firered_studio as studio
import studio_screen_art as art
import studio_battle_art
import studio_content_tools as content

class ScreenArtTests(unittest.TestCase):
 def test_all_layers_roundtrip_native_pixels(self):
  from PIL import Image
  for slot,(path,w,h) in art.SLOTS.items():
   with self.subTest(slot=slot):
    bundle=art.create(studio,'screen_test',dict(slot=slot));restored=Image.new('RGBA',(w,h))
    for prefab in bundle['prefabs']:restored.alpha_composite(studio_battle_art.render(bundle,prefab['id']))
    raw=(studio.ROOT/'assets'/path).read_bytes()
    if slot in art.CREDITS:
     e=art.CREDITS[slot]
     if 'map' in e:
      atlas=Image.frombytes('RGBA',(e['source_w'],e['source_h']),raw);layout=(studio.ROOT/'assets'/e['map']).read_bytes();image=Image.new('RGBA',(w,h))
      for ty in range(h//8):
       for tx in range(w//8):
        k=(ty*32+tx)*2;v=int.from_bytes(layout[k:k+2],'little');tile=v&1023;sx=tile%(e['source_w']//8)*8;sy=tile//(e['source_w']//8)*8;piece=atlas.crop((sx,sy,sx+8,sy+8))
        if v&1024:piece=piece.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        if v&2048:piece=piece.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
        image.paste(piece,(tx*8,ty*8))
     else:image=Image.frombytes('RGBA',(e['w'],e['h']),raw[e['off']:e['off']+e['w']*e['h']*4])
     padded=Image.new('RGBA',(w,h));padded.paste(image,(0,0));raw=padded.tobytes()
    if slot in art.MOVE_BACKGROUNDS:
     entry=art.MOVE_BACKGROUNDS[slot];raw=raw[entry['offset']:entry['offset']+entry['len']]
    expected=b''.join(raw[i:i+4] if raw[i+3] else bytes(4) for i in range(0,len(raw),4))
    self.assertEqual(restored.tobytes(),expected)
 def test_copy_proposal_does_not_modify_source_or_bind(self):
  path=studio.ROOT/'assets/editor/tilesets.json';before=path.read_bytes()
  proposal=content.preview(dict(operations=[dict(tool='assets.copy-screen',target='screen_sprite_test',args_json=json.dumps(dict(slot='berry_pouch_sprite')))]))
  self.assertEqual(path.read_bytes(),before)
  draft=proposal['drafts'][0];self.assertEqual(draft['table'],'assets');self.assertEqual(draft['revision'],'new')
  self.assertEqual(draft['value']['source_resource']['screen_layer'],'berry_pouch_sprite')
  self.assertNotIn('screen_layers',draft['value'])
 def test_invalid_layer(self):
  for slot in ('missing','../berry_pouch/bg.bin',None,[]):
   with self.subTest(slot=slot),self.assertRaises(ValueError):art.create(studio,'screen_test',dict(slot=slot))
class ScreenBindingTests(unittest.TestCase):
 def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def test_copy_bind_delete_protection_and_unbind(self):
  ops=[self.op('assets.copy-screen','screen_binding',slot='berry_pouch_bg'),self.op('assets.bind-screen','screen_binding',slot='berry_pouch_bg',prefabs=['screen_layer_0'])]
  b=content.preview(dict(operations=ops))['drafts'][0]['value']
  self.assertEqual(b['screen_layers'],{'berry_pouch_bg':['screen_layer_0']})
  with self.assertRaises(ValueError):content.preview(dict(operations=ops+[self.op('assets.remove-item','screen_binding',kind='prefabs',id='screen_layer_0')]))
  with self.assertRaises(ValueError):
   b['prefabs'][0]['width']=14;b['prefabs'][0]['cells']=b['prefabs'][0]['cells'][:140];assets.validate(b)
  result=content.preview(dict(operations=ops+[self.op('assets.bind-screen','screen_binding',slot='berry_pouch_bg',prefabs=None),self.op('assets.remove-item','screen_binding',kind='prefabs',id='screen_layer_0')]))
  self.assertEqual(result['drafts'][0]['value']['prefabs'],[])
 def test_binding_invalid_inputs(self):
  b=art.create(studio,'screen_binding',dict(slot='berry_pouch_bg'))
  for value in (None,[],['missing'],['screen_layer_0']*2,[{}]):
   with self.subTest(value=value),self.assertRaises(ValueError):
    b['screen_layers']={'berry_pouch_bg':value};assets.validate(b)
 def test_duplicate_owner_migration_and_rollback(self):
  first=art.create(studio,'a',dict(slot='berry_pouch_bg'));first['screen_layers']={'berry_pouch_bg':['screen_layer_0']}
  original=studio.ROOT
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   (studio.ROOT/'assets').mkdir();(studio.ROOT/'assets/editor').mkdir()
   for source in (original/'assets').iterdir():
    if source.name!='editor':(studio.ROOT/'assets'/source.name).symlink_to(source)
   (studio.ROOT/'crates').symlink_to(original/'crates')
   assets.save(studio.ROOT,first,'new');second=copy.deepcopy(first);second['id']='b'
   before=assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):assets.save(studio.ROOT,second,'new')
   cleared=copy.deepcopy(first);cleared['screen_layers']={}
   drafts=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(first))]
   save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('injected screen migration failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(drafts)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(drafts)
   self.assertEqual(assets.read(studio.ROOT,'b')['value']['screen_layers'],{'berry_pouch_bg':['screen_layer_0']})
   self.assertEqual(assets.read(studio.ROOT,'a')['value']['screen_layers'],{})

if __name__=='__main__':unittest.main()
