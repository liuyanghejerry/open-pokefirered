import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,hashlib,io,json,os,tempfile,time,unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import studio_assistant as assistant
import studio_assistant_repair as repair
import test_studio_new_game as fixture


class RepairTests(unittest.TestCase):
 def setUp(self):
  fixture.NewGameTests.setUp(self);self.bin=self.root/'bin';self.bin.mkdir();self.trace=self.root/'calls.jsonl'
  (self.root/'docs').mkdir();(self.root/'docs/studio-content-tools.md').write_text('Use typed operations, preserve drafts, and use assets.recolor for palette edits.')
  self.bundle=dict(version=1,id='repair_fixture',name='Repair fixture',palette=['#000000','#ff0000']+['#000000']*14,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='portrait',name='portrait',width=16,height=16,frames=[[1]*256],fps=6)])
  png=io.BytesIO();Image.new('RGB',(16,16),(255,0,0)).save(png,format='PNG')
  self.context=dict(table='assets',id=self.bundle['id'],revision='new',value=copy.deepcopy(self.bundle),visuals=[dict(kind='pixels',id=self.bundle['id'],value=copy.deepcopy(self.bundle),item_kind='sprites',item_id='portrait',frame=0,scale=1,image='data:image/png;base64,'+base64.b64encode(png.getvalue()).decode())])
  executable=self.bin/'codex';executable.write_text('''#!/usr/bin/env python3
import hashlib,json,os,subprocess,sys,time
from pathlib import Path
args=sys.argv[1:];prompt=sys.stdin.read();second='VALIDATION REPAIR (one final attempt)' in prompt
assert args[args.index('--sandbox')+1]=='read-only'
assert args[-2:]==['--','-']
context=json.loads(prompt.split('CURRENT EDITOR CONTEXT:\\n',1)[1].split('\\nRECENT CONVERSATION:',1)[0])
image=Path(args[args.index('--image')+1]);raw=image.read_bytes();trace=Path(os.environ['REPAIR_TEST_LOG'])
with trace.open('a') as out:out.write(json.dumps(dict(second=second,context=context,image_sha256=hashlib.sha256(raw).hexdigest(),image_path=str(image),pid=os.getpid()))+'\\n')
if 'EXEC_FAIL' in prompt:sys.exit(3)
if 'SPLIT_DEADLINE' in prompt:time.sleep(.55)
if 'HOLD_PIPE' in prompt:
 subprocess.Popen([sys.executable,'-c','import time;time.sleep(60)']);sys.exit(0)
if second and 'WAIT_REPAIR' in prompt:time.sleep(60)
operations=[dict(tool='assets.recolor',target='repair_fixture',args_json=json.dumps(dict(colors={'1':'#00ff00' if second and 'ALWAYS_BAD' not in prompt else 'broken'})))]
if second and 'EMPTY_REPAIR' in prompt:operations=[]
Path(args[args.index('-o')+1]).write_text(json.dumps(dict(summary='修正后的配色' if second else '待校验配色',operations=operations,notes=[])))
print(json.dumps(dict(type='turn.completed',usage=dict(input_tokens=10,output_tokens=2))))
''');executable.chmod(0o755)
  self.env=patch.dict(os.environ,{'PATH':str(self.bin)+os.pathsep+os.environ['PATH'],'REPAIR_TEST_LOG':str(self.trace)});self.env.start()
 def tearDown(self):self.env.stop();fixture.NewGameTests.tearDown(self)
 def wait(self,id):
  end=time.monotonic()+15
  while assistant.get(id)['running'] and time.monotonic()<end:time.sleep(.02)
  result=assistant.get(id);self.assertFalse(result['running']);return result
 def calls(self):return [json.loads(s) for s in self.trace.read_text().splitlines()] if self.trace.exists() else []
 def test_validation_repair_keeps_context_image_and_manual_arrays_without_saving(self):
  before=copy.deepcopy(self.context);result=self.wait(assistant.start('把当前红色改成绿色，保留已有像素和所有草稿',self.context)['id'])
  self.assertIsNone(result['error']);self.assertEqual([a['status'] for a in result['attempts']],['rejected','accepted']);self.assertEqual(result['usage']['input_tokens'],20);self.assertEqual(result['usage']['output_tokens'],4);self.assertEqual([a['summary'] for a in result['attempts']],['待校验配色','修正后的配色']);self.assertEqual([a['operation_count'] for a in result['attempts']],[1,1])
  calls=self.calls();self.assertEqual(len(calls),2);self.assertEqual(calls[0]['context'],calls[1]['context']);self.assertEqual(calls[0]['image_sha256'],calls[1]['image_sha256']);self.assertTrue(calls[1]['second']);self.assertEqual(self.context,before)
  value=result['proposal']['drafts'][0]['value'];expected=copy.deepcopy(self.bundle);expected['palette'][1]='#00ff00';self.assertEqual(value,expected)
  import studio_assets
  with self.assertRaisesRegex(ValueError,'未知素材集'):studio_assets.read(self.root,self.bundle['id'])
  self.assertNotIn('image_path',str(result));self.assertFalse(Path(calls[0]['image_path']).exists())
 def test_second_invalid_proposal_is_retained_and_no_third_attempt(self):
  result=self.wait(assistant.start('ALWAYS_BAD',self.context)['id']);self.assertIsNotNone(result['error']);self.assertNotIn('proposal',result);self.assertEqual(len(self.calls()),2);self.assertEqual([a['status'] for a in result['attempts']],['rejected','rejected']);self.assertEqual(json.loads(result['plan']['operations'][0]['args_json'])['colors']['1'],'broken')
 def test_stale_source_does_not_retry(self):
  context=copy.deepcopy(self.context);context['revision']='stale';result=self.wait(assistant.start('不能使用过期版本',context)['id']);self.assertIsNotNone(result['error']);self.assertEqual(len(self.calls()),1);self.assertEqual(result['attempts'][0]['status'],'failed');self.assertNotIn('proposal',result)
 def test_empty_repair_cannot_drop_the_requested_changes(self):
  result=self.wait(assistant.start('EMPTY_REPAIR',self.context)['id']);self.assertIn('丢弃',result['error']);self.assertNotIn('proposal',result);self.assertEqual(len(self.calls()),2)
 def test_cancellation_stops_the_second_process(self):
  job=assistant.start('WAIT_REPAIR',self.context);end=time.monotonic()+10
  while len(self.calls())<2 and time.monotonic()<end:time.sleep(.02)
  self.assertEqual(len(self.calls()),2);assistant.cancel(job['id']);result=self.wait(job['id']);self.assertTrue(result['cancelled']);self.assertEqual(result['attempts'][-1]['status'],'cancelled');self.assertNotIn('proposal',result)
  with self.assertRaises(ProcessLookupError):os.kill(self.calls()[-1]['pid'],0)
 def test_execution_failure_is_not_retried(self):
  result=self.wait(assistant.start('EXEC_FAIL',self.context)['id']);self.assertIsNotNone(result['error']);self.assertEqual(len(self.calls()),1);self.assertNotIn('proposal',result)
 def test_shared_deadline_kills_descendant_holding_stdout(self):
  with patch.object(assistant,'JOB_TIMEOUT_SECONDS',.4):result=self.wait(assistant.start('HOLD_PIPE',self.context)['id'])
  self.assertIn('超时',result['error']);self.assertEqual(len(self.calls()),1);self.assertNotIn('proposal',result)
 def test_two_attempts_share_one_deadline(self):
  with patch.object(assistant,'JOB_TIMEOUT_SECONDS',.9):result=self.wait(assistant.start('SPLIT_DEADLINE',self.context)['id'])
  self.assertIn('超时',result['error']);self.assertEqual(len(self.calls()),2);self.assertNotIn('proposal',result);self.assertEqual(result['attempts'][0]['status'],'rejected')
 def test_feedback_summarizes_large_pixel_arrays(self):
  value=copy.deepcopy(self.bundle);value['sprites'][0]['frames']=[[1]*12000]
  plan=dict(summary='仅换色',operations=[dict(tool='assets.replace',target='repair_fixture',args_json=json.dumps(dict(value=value)))])
  message=repair.feedback(plan,ValueError('像素长度错误'));self.assertLess(len(message),4000);self.assertIn('12000',message);self.assertIn('palette',message);self.assertNotIn('[1, 1, 1,',message)

if __name__=='__main__':unittest.main()
