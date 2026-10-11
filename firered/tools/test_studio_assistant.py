import json, os, tempfile, time, unittest
from pathlib import Path
from unittest.mock import patch
import studio_assistant as assistant

class AssistantTests(unittest.TestCase):
    def test_structured_cli_proposal_and_cancellation(self):
        with tempfile.TemporaryDirectory() as temp:
            exe=Path(temp)/'codex'
            exe.write_text('''#!/usr/bin/env python3
import sys,json,time
from pathlib import Path
args=sys.argv[1:];prompt=sys.stdin.read()
assert '--sandbox' in args and args[args.index('--sandbox')+1]=='read-only'
assert '--ignore-user-config' in args
if 'WAIT_TEST' in prompt:time.sleep(30)
Path(args[args.index('-o')+1]).write_text(json.dumps(dict(summary='测试计划',operations=[],notes=[])))
print(json.dumps(dict(type='turn.completed',usage={'input_tokens':1})))
''');exe.chmod(0o755)
            with patch.dict(os.environ,{'PATH':temp+os.pathsep+os.environ['PATH']}):
                job=assistant.start('读取当前地图并返回空方案',{})
                deadline=time.monotonic()+10
                while assistant.get(job['id'])['running'] and time.monotonic()<deadline:time.sleep(.05)
                result=assistant.get(job['id']);self.assertFalse(result['running']);self.assertIsNone(result['error']);self.assertEqual(result['proposal']['summary'],'测试计划');self.assertNotIn('process',result)
                job=assistant.start('WAIT_TEST',{})
                deadline=time.monotonic()+5
                while not assistant.JOBS[job['id']].get('process') and time.monotonic()<deadline:time.sleep(.05)
                process=assistant.JOBS[job['id']]['process'];assistant.cancel(job['id']);process.wait(timeout=5)
                deadline=time.monotonic()+5
                while assistant.get(job['id'])['running'] and time.monotonic()<deadline:time.sleep(.05)
                self.assertTrue(assistant.get(job['id'])['cancelled']);self.assertFalse(assistant.get(job['id'])['running'])
    def test_missing_image_provider_does_not_start_job(self):
        with patch.dict(os.environ,{},clear=True):
            with self.assertRaisesRegex(ValueError,'未配置'):assistant.start_images([dict(prompt='测试图像')])

if __name__=='__main__':unittest.main()
