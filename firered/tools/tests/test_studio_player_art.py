import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_player_art as art
import studio_assets as assets
import studio_content_tools as content

def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
class PlayerArtTests(unittest.TestCase):
 def test_native_frames_roundtrip(self):
  for slot,(name,n) in art.SLOTS.items():
   b=art.create(studio,'test_player',dict(slot=slot));s=b['sprites'][0];colors=[bytes.fromhex(c[1:])+bytes([255 if i else 0]) for i,c in enumerate(b['palette'])]
   raw=b''.join(colors[s['frames'][f][y*16+x]] for y in range(32) for f in range(n) for x in range(16))
   expected=(studio.ROOT/'assets/sprites'/f'{name}.bin').read_bytes()
   # Invisible RGB is immaterial; every opaque source pixel must be exact.
   self.assertEqual(raw[3::4],expected[3::4]);self.assertTrue(all(a==b or b[3]==0 for a,b in zip([raw[i:i+4] for i in range(0,len(raw),4)],[expected[i:i+4] for i in range(0,len(expected),4)])))
 def test_copy_bind_unbind_and_frame_protection(self):
  for slot in art.SLOTS:
   operations=[op('assets.copy-player','test_player',slot=slot),op('assets.bind-player','test_player',slot=slot,sprite=slot)]
   d=content.preview(dict(operations=operations))['drafts'][0];self.assertEqual(d['value']['player_sheets'],{slot:slot})
   for tool,args in [('assets.remove-frame',dict(sprite=slot,frame=0)),('assets.remove-item',dict(kind='sprites',id=slot))]:
    with self.assertRaises(ValueError):content.preview(dict(operations=operations+[op(tool,'test_player',**args)]))
   operations.append(op('assets.bind-player','test_player',slot=slot,sprite=None))
   self.assertEqual(content.preview(dict(operations=operations))['drafts'][0]['value']['player_sheets'],{})
 def test_bad_slot_and_dimensions(self):
  with self.assertRaises(ValueError):art.create(studio,'bad',dict(slot='../player'))
  b=art.create(studio,'test_player',dict(slot='surf'));b['player_sheets']={'walk':'surf'}
  with self.assertRaises(ValueError):assets.validate(b)
 def test_duplicate_migration_and_rollback(self):
  first=art.create(studio,'a',dict(slot='walk'));first['player_sheets']={'walk':'walk'}
  original=studio.ROOT
  with tempfile.TemporaryDirectory() as tmp,patch.object(studio,'ROOT',Path(tmp)):
   (studio.ROOT/'crates').symlink_to(original/'crates');(studio.ROOT/'assets').mkdir()
   for source in (original/'assets').iterdir():
    if source.name=='editor':shutil.copytree(source,studio.ROOT/'assets/editor')
    else:(studio.ROOT/'assets'/source.name).symlink_to(source)
   assets.save(studio.ROOT,first,'new');second=copy.deepcopy(first);second['id']='b'
   before=assets.path(studio.ROOT).read_bytes()
   with self.assertRaises(ValueError):assets.save(studio.ROOT,second,'new')
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   cleared=copy.deepcopy(first);cleared['player_sheets']={}
   ds=[dict(table='assets',id='b',value=second,revision='new'),dict(table='assets',id='a',value=cleared,revision=assets.revision(first))]
   save=assets.save
   def fail(root,b,*args,**kwargs):
    if b['id']=='a':raise OSError('injected write failure')
    return save(root,b,*args,**kwargs)
   with patch.object(assets,'save',side_effect=fail):
    with self.assertRaises(OSError):content.save_batch(ds)
   self.assertEqual(assets.path(studio.ROOT).read_bytes(),before)
   content.save_batch(ds);self.assertEqual(assets.read(studio.ROOT,'b')['value']['player_sheets'],{'walk':'walk'});self.assertEqual(assets.read(studio.ROOT,'a')['value']['player_sheets'],{})
if __name__=='__main__':unittest.main()
