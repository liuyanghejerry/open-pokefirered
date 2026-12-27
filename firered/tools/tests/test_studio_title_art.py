import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from unittest.mock import patch
import studio_assets as assets
from pathlib import Path
import firered_studio as studio
import studio_title_art as art
import studio_battle_art
import studio_content_tools as content

class TitleArtTests(unittest.TestCase):
 def test_all_layers_roundtrip_native_pixels(self):
  for slot,(pixels,palette) in art.SLOTS.items():
   with self.subTest(slot=slot):
    bundle=art.create(studio,'title_test',dict(slot=slot))
    from PIL import Image
    restored=Image.new('RGBA',(256,160))
    for prefab in bundle['prefabs']:restored.alpha_composite(studio_battle_art.render(bundle,prefab['id']))
    self.assertEqual(restored.size,(256,160))
    raw=(studio.ROOT/'assets'/pixels).read_bytes();pal=(studio.ROOT/'assets'/palette).read_bytes()
    expected=bytearray()
    for i in raw:
     if not i:expected.extend(bytes(4));continue
     value=int.from_bytes(pal[2*i:2*i+2],'little')
     for shift in (0,5,10):
      v=(value>>shift)&31;expected.append((v<<3)|(v>>2))
     expected.append(255)
    self.assertEqual(restored.tobytes(),bytes(expected))
 def test_copy_proposal_does_not_modify_source_or_bind(self):
  path=studio.ROOT/'assets/editor/tilesets.json';before=path.read_bytes()
  proposal=content.preview(dict(operations=[dict(tool='assets.copy-title',target='title_logo_test',args_json=json.dumps(dict(slot='logo')))]))
  self.assertEqual(path.read_bytes(),before)
  draft=proposal['drafts'][0];self.assertEqual(draft['table'],'assets');self.assertEqual(draft['revision'],'new')
  self.assertEqual(draft['value']['source_resource']['title_layer'],'logo')
  self.assertNotIn('title_layers',draft['value'])
 def test_invalid_layer(self):
  for slot in ('missing','../title_box_art.bin',None,[]):
   with self.subTest(slot=slot),self.assertRaises(ValueError):art.create(studio,'title_test',dict(slot=slot))
class TitleBindingTests(unittest.TestCase):
 def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def test_copy_bind_delete_protection_and_unbind(self):
  ops=[self.op('assets.copy-title','title_binding',slot='box'),self.op('assets.bind-title','title_binding',slot='box',prefabs=['title_layer'])]
  b=content.preview(dict(operations=ops))['drafts'][0]['value']
  self.assertEqual(b['title_layers'],{'box':['title_layer']})
  with self.assertRaises(ValueError):content.preview(dict(operations=ops+[self.op('assets.remove-item','title_binding',kind='prefabs',id='title_layer')]))
  with self.assertRaises(ValueError):
   b['prefabs'][0]['width']=15;b['prefabs'][0]['cells']=b['prefabs'][0]['cells'][:150];assets.validate(b)
  result=content.preview(dict(operations=ops+[self.op('assets.bind-title','title_binding',slot='box',prefabs=None),self.op('assets.remove-item','title_binding',kind='prefabs',id='title_layer')]))
  self.assertEqual(result['drafts'][0]['value']['prefabs'],[])
 def test_binding_invalid_inputs(self):
  b=art.create(studio,'title_binding',dict(slot='box'))
  for value in (None,[],['missing'],['title_layer']*2,[{}]):
   with self.subTest(value=value),self.assertRaises(ValueError):
    b['title_layers']={'box':value};assets.validate(b)
 def test_duplicate_owner_migration_and_rollback(self):
  first=art.create(studio,'a',dict(slot='box'));first['title_layers']={'box':['title_layer']}
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   assets.save(studio.ROOT,first,'new');second=copy.deepcopy(first);second['id']='b'
   before=assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):assets.save(studio.ROOT,second,'new')
   cleared=copy.deepcopy(first);cleared['title_layers']={}
   drafts=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(first))]
   save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('injected title migration failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(drafts)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(drafts)
   self.assertEqual(assets.read(studio.ROOT,'b')['value']['title_layers'],{'box':['title_layer']})
   self.assertEqual(assets.read(studio.ROOT,'a')['value']['title_layers'],{})

if __name__=='__main__':unittest.main()
