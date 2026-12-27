import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import firered_studio as studio
import studio_intro_art as art
import studio_assets as assets
import studio_battle_art as render
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class IntroArtTests(unittest.TestCase):
 def test_all_portraits_preserve_native_colors_and_transparency(self):
  for slot,file in art.SLOTS.items():
   with self.subTest(slot=slot):
    b=art.create(studio,'portrait',dict(slot=slot));im=Image.new('RGBA',(64,96))
    for p in b['prefabs']:im.alpha_composite(render.render(b,p['id']))
    native=(studio.ROOT/'assets/intro'/file).read_bytes()
    expected=b''.join(native[i:i+4] if native[i+3] else bytes(4) for i in range(0,len(native),4))
    self.assertEqual(im.tobytes(),expected)
    self.assertGreater(len(b['prefabs']),1)
 def test_copy_bind_protect_and_restore(self):
  ops=[op('assets.copy-intro-portrait','test_intro',slot='oak'),op('assets.bind-intro-portrait','test_intro',slot='oak',prefabs=['portrait_0','portrait_1'])]
  b=content.preview(dict(operations=ops))['drafts'][0]['value']
  self.assertEqual(b['intro_portraits'],{'oak':['portrait_0','portrait_1']})
  with self.assertRaises(ValueError):content.preview(dict(operations=ops+[op('assets.remove-item','test_intro',kind='prefabs',id='portrait_0')]))
  with self.assertRaises(ValueError):
   b['prefabs'][0]['width']=3;b['prefabs'][0]['cells']=b['prefabs'][0]['cells'][:18];assets.validate(b)
  result=content.preview(dict(operations=ops+[op('assets.bind-intro-portrait','test_intro',slot='oak',prefabs=None),op('assets.remove-item','test_intro',kind='prefabs',id='portrait_0')]))
  self.assertEqual(result['drafts'][0]['value']['intro_portraits'],{})
 def test_invalid_binding(self):
  b=art.create(studio,'portrait',dict(slot='red'))
  for value in (None,[],['missing'],['portrait_0']*2,[{}]):
   with self.subTest(value=value),self.assertRaises(ValueError):
    b['intro_portraits']={'red':value};assets.validate(b)
 def test_atomic_migration_and_rollback(self):
  first=art.create(studio,'a',dict(slot='leaf'));first['intro_portraits']={'leaf':[p['id'] for p in first['prefabs']]}
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   assets.save(studio.ROOT,first,'new');second=copy.deepcopy(first);second['id']='b';before=assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):assets.save(studio.ROOT,second,'new')
   cleared=copy.deepcopy(first);cleared['intro_portraits']={}
   drafts=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(first))]
   save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('injected portrait failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(drafts)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(drafts);self.assertEqual(assets.read(studio.ROOT,'b')['value']['intro_portraits'],first['intro_portraits'])
if __name__=='__main__':unittest.main()
