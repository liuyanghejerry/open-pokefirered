import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_window_art as art
import studio_assets as assets
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class WindowArtTests(unittest.TestCase):
 def test_native_frames_roundtrip(self):
  for slot in art.SLOTS:
   b=art.create(studio,'test_window',dict(slot=slot));pixels=b['sprites'][0]['frames'][0]
   raw=bytes((pixels[i]<<4)|pixels[i+1] for i in range(0,len(pixels),2))
   expected,colors=art.native(studio,slot)
   self.assertEqual(raw,expected)
   self.assertEqual(b['palette'],['#'+bytes(c).hex() for c in colors])
 def test_copy_bind_unbind_and_frame_protection(self):
  operations=[op('assets.copy-window','test_window',slot='dialogue'),op('assets.bind-window','test_window',slot='dialogue',sprite='dialogue')]
  d=content.preview(dict(operations=operations))['drafts'][0];self.assertEqual(d['value']['window_frames'],{'dialogue':'dialogue'})
  for tool,args in [('assets.remove-frame',dict(sprite='dialogue',frame=0)),('assets.remove-item',dict(kind='sprites',id='dialogue'))]:
   with self.assertRaises(ValueError):content.preview(dict(operations=operations+[op(tool,'test_window',**args)]))
  operations.append(op('assets.bind-window','test_window',slot='dialogue',sprite=None))
  self.assertEqual(content.preview(dict(operations=operations))['drafts'][0]['value']['window_frames'],{})
 def test_bad_slot_and_dimensions(self):
  with self.assertRaises(ValueError):art.create(studio,'bad',dict(slot='../window'))
  b=art.create(studio,'test_window',dict(slot='user_1'));b['window_frames']={'dialogue':'user_1'}
  with self.assertRaises(ValueError):assets.validate(b)
 def test_duplicate_migration_and_rollback(self):
  first=art.create(studio,'a',dict(slot='dialogue'));first['window_frames']={'dialogue':'dialogue'}
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   assets.save(studio.ROOT,first,'new');second=copy.deepcopy(first);second['id']='b'
   before=assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):assets.save(studio.ROOT,second,'new')
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   cleared=copy.deepcopy(first);cleared['window_frames']={}
   ds=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(first))]
   save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('injected write failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(ds)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(ds);self.assertEqual(assets.read(studio.ROOT,'b')['value']['window_frames'],{'dialogue':'dialogue'});self.assertEqual(assets.read(studio.ROOT,'a')['value']['window_frames'],{})
if __name__=='__main__':unittest.main()
