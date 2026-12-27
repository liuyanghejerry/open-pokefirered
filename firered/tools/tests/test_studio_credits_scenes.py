import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from unittest.mock import patch
import test_studio_credits as fixture
import firered_studio as studio,studio_content_tools as content
class ScenesTests(unittest.TestCase):
 def setUp(self):
  fixture.CreditsTests.setUp(self);self.path=self.root/'assets/credits_playback.json';raw=self.path.read_bytes();self.path.unlink();self.path.write_bytes(raw);self.before=raw
 def tearDown(self):fixture.CreditsTests.tearDown(self)
 def op(self,tool='credits.scenes',target='overview',**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
 def value(self):return studio.read_record('credits-scenes','overview')['value']
 def test_native_defaults_and_repeated_cycle(self):
  v=self.value();studio.studio_credits_scenes.validate(studio.ROOT,v);self.assertEqual(len(v['scenes']),8);self.assertEqual(content.read_target('credits-scenes','overview')['choices']['ground'],['cycle','none','city','dirt','grass'])
  for page in range(96):
   s,ordinal=studio.studio_credits_scenes.select(v,page);self.assertEqual(s,v['scenes'][page//4%8]);self.assertEqual(ordinal,page//4)
  with self.assertRaises(ValueError):studio.read_record('credits-scenes','0')
 def test_replace_patch_context_save_and_conflict(self):
  d=content.read_target('credits-scenes','overview');d['value']['page_frames']=77;v=copy.deepcopy(d['value']);v['scenes'].reverse();v['scenes'].pop();v['scenes'].append(dict(sprite='charizard_2',ground='none',halo=False,pages=2,x=60,y=-20,frame_ticks=3))
  p=content.preview(dict(operations=[self.op(**v),self.op('record.patch','credits-scenes:overview',path=['scenes',0,'pages'],value=7)]),dict(drafts=[d]));self.assertEqual(self.path.read_bytes(),self.before);content.save_batch(p['drafts']);saved=json.loads(self.path.read_text());self.assertEqual(saved['page_frames'],77);self.assertEqual(saved['scenes'][0]['pages'],7);self.assertEqual(saved['scenes'][-1]['sprite'],'charizard_2')
  with self.assertRaises(FileExistsError):content.save_batch(p['drafts'])
  with self.assertRaises(FileExistsError):content.preview(dict(operations=[self.op(**v)]),dict(drafts=[d]))
 def test_empty_and_bad_parameters(self):
  v=self.value();v['scenes']=[];content.save_batch(content.preview(dict(operations=[self.op(**v)]))['drafts']);self.assertEqual(studio.studio_credits_scenes.frame(studio,v,0,0).getpixel((0,0)),(0,0,0,255))
  base=json.loads(self.before)
  for path,value in [(['page_frames'],0),(['copyright_frames'],True),(['scroll_speed'],1.5),(['scenes'],[base['scenes'][0]]*65),(['scenes',0,'sprite'],'unknown'),(['scenes',0,'ground'],None),(['scenes',0,'pages'],0),(['scenes',0,'frame_ticks'],0),(['scenes',0,'x'],241),(['scenes',0,'y'],-129),(['scenes',0,'halo'],1)]:
   v=copy.deepcopy(base);obj=v
   for key in path[:-1]:obj=obj[key]
   obj[path[-1]]=value
   with self.subTest(path=path),self.assertRaises(ValueError):content.preview(dict(operations=[self.op(**v)]))
 def test_preview_poses_clipping_and_input_bounds(self):
  v=self.value();v['scroll_speed']=0;v['scenes']=[dict(sprite='rival',ground='none',halo=True,pages=1,x=0,y=-20,frame_ticks=3)]
  a=studio.studio_credits_scenes.frame(studio,v,0,0);b=studio.studio_credits_scenes.frame(studio,v,0,3);self.assertNotEqual(a.tobytes(),b.tobytes());self.assertEqual(a.size,(240,160));self.assertEqual(studio.studio_credits_scenes.frame(studio,v,0,18).tobytes(),a.tobytes())
  for page,tick in [(-1,0),(0,-1),(True,0),(0,2**32)]:
   with self.assertRaises(ValueError):studio.studio_credits_scenes.frame(studio,v,page,tick)
 def test_atomic_rollback_with_staff_pages(self):
  credits=self.root/'assets/credits.json';original=credits.read_bytes();v=self.value();v['scenes']=[]
  drafts=content.preview(dict(operations=[self.op(**v),self.op('credits.replace',pages=[dict(title='Thanks',names='\nALICE')])]))['drafts'];write=studio.write_checked;calls=[]
  def fail_after_second(*args):
   calls.append(args[0]);result=write(*args)
   if len(calls)==2:raise OSError('injected after write')
   return result
  with patch.object(studio,'write_checked',side_effect=fail_after_second),self.assertRaises(OSError):content.save_batch(drafts)
  self.assertEqual(len(calls),2);self.assertEqual(self.path.read_bytes(),self.before);self.assertEqual(credits.read_bytes(),original)
if __name__=='__main__':unittest.main()
