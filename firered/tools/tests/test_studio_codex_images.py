import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,os,shutil,tempfile,time,unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import studio_codex_images as images
import studio_assistant as assistant
import studio_images


class NativeImageTests(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory();self.base=Path(self.tmp.name);self.root=self.base/'game/firered';self.root.mkdir(parents=True);self.bin=self.base/'bin';self.bin.mkdir();self.home=self.base/'codex';self.managed=self.home/'generated_images';self.managed.mkdir(parents=True)
  self.trace=self.base/'trace.jsonl';exe=self.bin/'codex';exe.write_text('''#!/usr/bin/env python3
import json,os,shutil,sys,time,uuid,signal
from pathlib import Path
from PIL import Image
args=sys.argv[1:]
if 'features' in args:
 assert args==['features','list'], 'exec-only flags cannot precede features'
 print('image_generation stable '+('false' if os.environ.get('NATIVE_DISABLED') else 'true'));sys.exit(0)
prompt=sys.stdin.read();work=Path(args[args.index('-C')+1]);assert args[args.index('--sandbox')+1]=='workspace-write';assert '--skip-git-repo-check' in args;assert 'OPENAI_API_KEY' not in os.environ
with Path(os.environ['NATIVE_TRACE']).open('a') as out:out.write(json.dumps(dict(work=str(work),pid=os.getpid()))+'\\n')
if 'IGNORE_NATIVE' in prompt:signal.signal(signal.SIGTERM,signal.SIG_IGN)
if 'WAIT_NATIVE' in prompt or 'IGNORE_NATIVE' in prompt:time.sleep(60)
if 'FAIL_NATIVE' in prompt:sys.exit(3)
managed=Path(os.environ['CODEX_HOME'])/'generated_images';managed.mkdir(exist_ok=True,parents=True)
if 'FAKE_OLD' in prompt:source=managed/'old.png'
else:
 source=managed/(uuid.uuid4().hex+'.png');im=Image.new('RGBA',(16,32),(20,80,150,255));im.putpixel((0,0),(0,0,0,0))
 if 'OPAQUE_NATIVE' in prompt:im=im.convert('RGB')
 im.save(source)
output=work/'draft.png';shutil.copyfile(source,output)
result=dict(image_path=str(output),used_builtin=True,error='')
if 'NO_NATIVE' in prompt:result=dict(image_path='',used_builtin=False,error='tool unavailable')
Path(args[args.index('-o')+1]).write_text(json.dumps(result));print(json.dumps(dict(type='turn.completed',usage=dict(input_tokens=12,output_tokens=4))))
''');exe.chmod(0o755)
  self.env=patch.dict(os.environ,{'PATH':str(self.bin)+os.pathsep+os.environ['PATH'],'CODEX_HOME':str(self.home),'NATIVE_TRACE':str(self.trace),'OPENAI_API_KEY':'dummy-not-forwarded'});self.env.start();self.root_patch=patch.object(assistant.studio,'ROOT',self.root);self.root_patch.start();self.request=studio_images.validate_request(dict(name='Native fixture',prompt='blue jacket ranger',kind='ow',columns=1,rows=1,frame_width=16,frame_height=32));images._capability=None
 def tearDown(self):self.root_patch.stop();self.env.stop();self.tmp.cleanup();images._capability=None
 def wait(self,id):
  end=time.monotonic()+15
  while assistant.get(id)['running'] and time.monotonic()<end:time.sleep(.02)
  d=assistant.get(id);self.assertFalse(d['running']);return d
 def calls(self):return [json.loads(s) for s in self.trace.read_text().splitlines()] if self.trace.exists() else []
 def test_native_png_has_fresh_provenance_alpha_and_is_imported_as_draft(self):
  result=self.wait(assistant.start_images([self.request],provider='codex-imagegen')['id']);self.assertIsNone(result['error']);self.assertEqual(result['provider'],'codex-imagegen');self.assertEqual(result['usage']['input_tokens'],12);self.assertTrue(result['image_receipts'][0]['new_managed_png_verified']);self.assertTrue(result['image_receipts'][0]['transparent']);self.assertEqual(result['images'][0]['provider'],'codex-imagegen');self.assertEqual(len(studio_images.drafts(self.root)),1);self.assertFalse(Path(self.calls()[0]['work']).exists());self.assertFalse((self.root/'assets/editor/tilesets.json').exists())
 def test_existing_png_cannot_masquerade_as_native_generation(self):
  im=Image.new('RGBA',(16,32),(255,0,0,255));im.putpixel((0,0),(0,0,0,0));im.save(self.managed/'old.png');request=dict(self.request,prompt='FAKE_OLD')
  result=self.wait(assistant.start_images([request],provider='codex-imagegen')['id']);self.assertIn('新 Codex 托管 PNG',result['error']);self.assertFalse(studio_images.drafts(self.root))
 def test_missing_tool_or_opaque_ow_is_not_published(self):
  for prompt,error in [('NO_NATIVE','tool unavailable'),('OPAQUE_NATIVE','透明背景')]:
   with self.subTest(prompt=prompt):
    result=self.wait(assistant.start_images([dict(self.request,prompt=prompt)],provider='codex-imagegen')['id']);self.assertIn(error,result['error']);self.assertFalse(studio_images.drafts(self.root))
 def test_reference_can_keep_opaque_background(self):
  result=self.wait(assistant.start_images([dict(self.request,prompt='OPAQUE_NATIVE',kind='reference')],provider='codex-imagegen')['id']);self.assertIsNone(result['error']);self.assertFalse(result['image_receipts'][0]['transparent']);self.assertEqual(len(result['images']),1)
 def test_cancellation_preserves_completed_draft_and_stops_current_process(self):
  job=assistant.start_images([self.request,dict(self.request,prompt='WAIT_NATIVE')],provider='codex-imagegen');end=time.monotonic()+10
  while len(self.calls())<2 and time.monotonic()<end:time.sleep(.02)
  self.assertEqual(len(self.calls()),2);assistant.cancel(job['id']);result=self.wait(job['id']);self.assertTrue(result['cancelled']);self.assertIsNone(result['error']);self.assertEqual(len(studio_images.drafts(self.root)),1);self.assertEqual(len(result['images']),1)
  with self.assertRaises(ProcessLookupError):os.kill(self.calls()[-1]['pid'],0)
 def test_deadline_stops_generation_without_importing(self):
  with patch.object(images,'TIMEOUT',.4):result=self.wait(assistant.start_images([dict(self.request,prompt='WAIT_NATIVE')],provider='codex-imagegen')['id'])
  self.assertIn('超时',result['error']);self.assertFalse(studio_images.drafts(self.root))
 def test_deadline_kills_process_ignoring_termination(self):
  with patch.object(images,'TIMEOUT',.4):result=self.wait(assistant.start_images([dict(self.request,prompt='IGNORE_NATIVE')],provider='codex-imagegen')['id'])
  self.assertIn('超时',result['error']);self.assertFalse(studio_images.drafts(self.root))
  with self.assertRaises(ProcessLookupError):os.kill(self.calls()[-1]['pid'],0)
 def test_feature_disabled_and_unknown_provider_do_not_start_jobs(self):
  before=set(assistant.JOBS)
  with patch.dict(os.environ,{'NATIVE_DISABLED':'1'}):
   images._capability=None
   with self.assertRaisesRegex(ValueError,'未启用'):assistant.start_images([self.request],provider='codex-imagegen')
  with self.assertRaisesRegex(ValueError,'未知'):assistant.start_images([self.request],provider='unknown')
  self.assertEqual(set(assistant.JOBS),before)
 def test_execution_failure_is_reported_without_fallback(self):
  result=self.wait(assistant.start_images([dict(self.request,prompt='FAIL_NATIVE')],provider='codex-imagegen')['id']);self.assertIn('未完成图像生成',result['error']);self.assertFalse(studio_images.drafts(self.root));self.assertEqual(len(self.calls()),1)
 def test_nested_test_project_cannot_select_repository_tmpdir(self):
  checkout=self.base/'checkout';(checkout/'.git').mkdir(parents=True);tmpdir=checkout/'target/tmp';tmpdir.mkdir(parents=True);project=tmpdir/'owned/firered';project.mkdir(parents=True)
  with tempfile.TemporaryDirectory(prefix='studio-native-home-',dir='/tmp') as external,patch.object(images.tempfile,'gettempdir',return_value=str(tmpdir)),patch.object(images.Path,'home',return_value=Path(external)):
   selected=images.work_parent(project)
   self.assertFalse(selected.is_relative_to(checkout));self.assertTrue(selected.is_dir())

if __name__=='__main__':unittest.main()
