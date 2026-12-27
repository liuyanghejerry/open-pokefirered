import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,os,time,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_animation_preview as preview
import test_studio_new_game as setup
from check_studio_assistant_script_catalog import hashes
class AnimationPreviewTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_prepare_native_and_enabled_draft_without_writing(self):
  before=hashes(self.root);record=studio.read_record('move-animations','TACKLE');value=record['value'];value['labels'][value['entry']][4][1]=11
  native=preview.prepare(studio,dict(id='TACKLE',value=value));self.assertEqual(native['db']['labels']['StudioPreview_'+value['entry']][4],['delay',6])
  value['enabled']=True;draft=preview.prepare(studio,dict(id='CUSTOM_PREVIEW',value=value,context=dict(drafts=[dict(table='moves',id='CUSTOM_PREVIEW',value=dict(name='CUSTOM_PREVIEW',power=61))])));self.assertEqual(draft['power'],61);self.assertEqual(draft['db']['labels']['StudioPreview_'+value['entry']][4],['delay',11]);self.assertEqual(before,hashes(self.root))
 def test_invalid_config_and_program_do_not_start_jobs(self):
  value=studio.read_record('move-animations','TACKLE')['value'];before=hashes(self.root);count=len(preview.JOBS)
  for args in [dict(attacker=4),dict(doubles='yes'),dict(max_frames=0),dict(turn=True),dict(id='../escape')]:
   with self.subTest(args=args),self.assertRaises(ValueError):preview.start(studio,dict(dict(id='TACKLE',value=value),**args))
  bad=copy.deepcopy(value);bad['enabled']=True;bad['labels']={bad['entry']:[['goto',bad['entry']]]}
  with self.assertRaises(ValueError):preview.start(studio,dict(id='TACKLE',value=bad))
  self.assertEqual(len(preview.JOBS),count);self.assertEqual(before,hashes(self.root))
 def test_real_job_images_timings_doubles_self_target_and_no_source_writes(self):
  binary=Path(os.environ['STUDIO_PREVIEW_BINARY']);before=hashes(self.root)
  with patch.dict(os.environ,STUDIO_PREVIEW_BINARY=str(binary)):
   for doubles,attacker,target,delay in [(False,0,1,6),(False,1,0,11),(True,3,2,11),(True,0,0,6)]:
    value=studio.read_record('move-animations','TACKLE')['value'];value['enabled']=True;value['labels'][value['entry']][4][1]=delay
    job=preview.start(studio,dict(id='TACKLE',value=value,doubles=doubles,attacker=attacker,target=target))
    for _ in range(300):
     state=preview.get(job['id'])
     if not state['running']:break
     time.sleep(.05)
    self.assertFalse(state['running']);self.assertIsNone(state['error']);result=state['result'];self.assertTrue(result['terminated']);self.assertEqual(result['total_frames'],38+delay-6);self.assertEqual(result['sfx'][0]['frame'],12+delay-6);self.assertEqual(len(result['frames']),result['total_frames']+1);self.assertLess(len(result['images']),len(result['frames']));self.assertTrue(preview.image(job['id'],0).startswith(b'\x89PNG'))
  self.assertEqual(before,hashes(self.root))
 def test_truncation_is_explicit_and_invalid_frame_rejected(self):
  value=studio.read_record('move-animations','TACKLE')['value'];job=preview.start(studio,dict(id='TACKLE',value=value,max_frames=2))
  for _ in range(300):
   state=preview.get(job['id'])
   if not state['running']:break
   time.sleep(.05)
  self.assertIsNone(state['error']);self.assertFalse(state['result']['terminated']);self.assertEqual(state['result']['total_frames'],2)
  with self.assertRaises(ValueError):preview.image(job['id'],-1)
  with self.assertRaises(ValueError):preview.get('../escape')
if __name__=='__main__':unittest.main()
