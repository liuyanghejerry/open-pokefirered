"""Idempotent provider dispatch, including process restart and result expiry."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import concurrent.futures
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import studio_assistant as a

class Requests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        self.patches=[patch.object(a.job_store,'directory',return_value=self.root/'jobs'),patch.object(a,'JOBS',{})]
        for p in self.patches:p.start()
        self.id='a'*32
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
        self.temp.cleanup()
    def test_concurrent_duplicate_and_payload_binding(self):
        with patch.object(a.shutil,'which',return_value='/fake/codex'),patch.object(a,'run') as run:
            with concurrent.futures.ThreadPoolExecutor(8) as pool:
                rows=list(pool.map(lambda _:a.start('same',{'x':1},request_id=self.id),range(16)))
            self.assertEqual({r['id'] for r in rows},{self.id})
            # Wait for the single dispatched worker without assuming scheduling order.
            import time
            for _ in range(100):
                if run.call_count:break
                time.sleep(.01)
            self.assertEqual(run.call_count,1)
            for prompt,ctx,hist in [('other',{'x':1},None),('same',{'x':2},None),('same',{'x':1},['changed'])]:
                with self.assertRaisesRegex(ValueError,'不同内容'):a.start(prompt,ctx,hist,request_id=self.id)
        self.assertNotIn('request_hash',a.get(self.id))
        a.update_job(self.id,running=False,proposal={'summary':'done'})
        a.JOBS.clear()
        with patch.object(a.shutil,'which',return_value=None):
            self.assertEqual(a.start('same',{'x':1},request_id=self.id)['proposal'],{'summary':'done'})
    def test_separate_processes_reserve_once_and_restart_does_not_repeat(self):
        code="""import sys;from pathlib import Path
from unittest.mock import patch
import studio_assistant as a
a.job_store.directory=lambda:Path(sys.argv[1])/'jobs'
def launch(self):
 with (Path(sys.argv[1])/'calls').open('a') as f:f.write('started\\n')
with patch.object(a.shutil,'which',return_value='/fake/codex'),patch.object(a.threading.Thread,'start',launch):
 print(a.start('same',{},request_id='b'*32)['id'])
"""
        env=dict(os.environ,PYTHONPATH=str(Path(__file__).resolve().parents[1]))
        processes=[subprocess.Popen([sys.executable,'-c',code,str(self.root)],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True) for _ in range(4)]
        for proc in processes:
            out,err=proc.communicate(timeout=20);self.assertEqual(proc.returncode,0,err);self.assertEqual(out.strip(),'b'*32)
        self.assertEqual((self.root/'calls').read_text(),'started\n')
        self.assertTrue(a.get('b'*32)['interrupted'])
    def test_image_duplicate_and_kind_collision(self):
        with patch.object(a.studio_images,'configured',return_value=True),patch.object(a.threading.Thread,'start') as launch:
            first=a.start_images([{'prompt':'draw'}],request_id=self.id)
            self.assertEqual(a.start_images([{'prompt':'draw'}],request_id=self.id),first)
            self.assertEqual(launch.call_count,1)
        with patch.object(a.studio_images,'configured',return_value=False):
            self.assertEqual(a.start_images([{'prompt':'draw'}],request_id=self.id)['id'],self.id)
        with self.assertRaisesRegex(ValueError,'不同内容'):a.start('draw',{},request_id=self.id)
    def test_expired_receipt_and_corrupt_snapshot_never_restart(self):
        with patch.object(a.shutil,'which',return_value='/fake/codex'),patch.object(a.threading.Thread,'start') as launch:
            a.start('same',{},request_id=self.id);a.update_job(self.id,running=False,created=0)
            for _ in range(31):
                id=a.new_job('codex');a.update_job(id,running=False)
            self.assertTrue(a.get(self.id)['expired']);self.assertNotIn(self.id,[r['id'] for r in a.recent_jobs()])
            self.assertTrue(a.start('same',{},request_id=self.id)['expired']);self.assertEqual(launch.call_count,1)
            a.job_store.path(self.id).write_text('broken')
            with self.assertRaisesRegex(ValueError,'损坏'):a.start('same',{},request_id=self.id)
            self.assertEqual(launch.call_count,1)
    def test_invalid_id_and_storage_failure_never_launch(self):
        with patch.object(a.shutil,'which',return_value='/fake/codex'),patch.object(a.threading.Thread,'start') as launch:
            with self.assertRaises(ValueError):a.start('same',{},request_id='../bad')
            with patch.object(a.job_store,'write',side_effect=OSError('disk full')):
                with self.assertRaises(ValueError):a.start('same',{},request_id=self.id)
            self.assertFalse(launch.called);self.assertEqual(a.JOBS,{})

if __name__=='__main__':unittest.main()
