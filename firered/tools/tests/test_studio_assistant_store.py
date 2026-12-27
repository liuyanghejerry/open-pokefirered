import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import studio_assistant as assistant
import studio_assistant_store as store

class DurableJobs(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        self.patches=[patch.object(store,'directory',return_value=self.root/'jobs'),patch.object(assistant,'JOBS',{})]
        for p in self.patches:p.start()
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
        self.temp.cleanup()
    def test_completed_proposal_and_images_recover_without_private_data(self):
        id=assistant.new_job('codex');assistant.JOBS[id].update(context={'private':'do not cache'},diagnostic_file='/tmp/private',process=object())
        proposal=dict(summary='恢复',drafts=[dict(table='project',value={'operations':[]})],images=[],notes=[])
        assistant.update_job(id,running=False,proposal=proposal,usage={'input_tokens':4},exit_code=0)
        raw=json.loads(store.path(id).read_text());self.assertNotIn('context',raw['job']);self.assertNotIn('diagnostic_file',raw['job']);self.assertNotIn('process',raw['job'])
        assistant.JOBS.clear();self.assertEqual(assistant.get(id)['proposal'],proposal);self.assertNotIn('owner',assistant.get(id));self.assertFalse(assistant.cancel(id)['cancelled'])
        self.assertEqual(store.path(id).stat().st_mode&0o777,0o600)
        code="import json,sys;from pathlib import Path;import studio_assistant as a;a.job_store.directory=lambda:Path(sys.argv[1]);print(json.dumps(a.get(sys.argv[2])))"
        restored=json.loads(subprocess.check_output([sys.executable,'-c',code,str(self.root/'jobs'),id],env=dict(os.environ,PYTHONPATH=str(Path(__file__).resolve().parents[1])),text=True))
        self.assertEqual(restored['proposal'],proposal)
    def test_dead_owner_interrupts_without_regenerating_and_preserves_images(self):
        id=assistant.new_job('imagegen');assistant.update_job(id,images=[{'id':'saved-draft'}]);assistant.JOBS.clear()
        with patch.object(store,'owner_alive',return_value=False):result=assistant.get(id)
        self.assertFalse(result['running']);self.assertTrue(result['interrupted']);self.assertEqual(result['images'],[{'id':'saved-draft'}]);self.assertIn('不会重复生成',result['error'])
        self.assertFalse(store.read(id)['running']);self.assertEqual(assistant.cancel(id),result)
    def test_actual_exited_owner_recovers_as_interrupted(self):
        code="import sys;from pathlib import Path;import studio_assistant as a;a.job_store.directory=lambda:Path(sys.argv[1]);id=a.new_job('imagegen');a.update_job(id,images=[{'id':'partial-image'}]);print(id)"
        id=subprocess.check_output([sys.executable,'-c',code,str(self.root/'jobs')],env=dict(os.environ,PYTHONPATH=str(Path(__file__).resolve().parents[1])),text=True).strip()
        self.assertFalse(store.owner_alive(store.read(id)['owner']))
        restored=assistant.get(id);self.assertTrue(restored['interrupted']);self.assertFalse(restored['running']);self.assertEqual(restored['images'][0]['id'],'partial-image')
    def test_live_or_unverifiable_owner_is_never_declared_dead(self):
        id=assistant.new_job('codex');assistant.JOBS.clear()
        for alive in (True,None):
            with patch.object(store,'owner_alive',return_value=alive):
                self.assertTrue(assistant.get(id)['running'])
                with self.assertRaisesRegex(ValueError,'另一个'):assistant.cancel(id)
        self.assertTrue(store.owner_alive(store.process_identity()))
        with patch.object(Path,'read_text',side_effect=PermissionError()):self.assertIsNone(store.owner_alive(store.process_identity() or {'pid':os.getpid()}))
    def test_atomic_failure_retains_previous_record_and_reports_warning(self):
        id=assistant.new_job('codex');before=store.path(id).read_bytes()
        with patch.object(store.os,'replace',side_effect=OSError('disk failure')):assistant.update_job(id,phase='next')
        self.assertEqual(store.path(id).read_bytes(),before);self.assertIn('缓存保存失败',assistant.get(id)['persistence_error']);self.assertEqual(list((self.root/'jobs').glob('*.tmp')),[])
        assistant.update_job(id,running=False);self.assertNotIn('persistence_error',store.read(id))
    def test_retention_unknown_ids_and_corrupt_files(self):
        for _ in range(33):id=assistant.new_job('codex');assistant.update_job(id,running=False)
        self.assertEqual(len(store.records()),30)
        with self.assertRaises(ValueError):assistant.get('../secrets')
        store.path(id).write_text('{')
        assistant.JOBS.clear()
        with self.assertRaises(ValueError):assistant.get(id)
    def test_read_permission_failure_is_not_a_missing_task(self):
        id=assistant.new_job('codex');assistant.JOBS.clear()
        with patch.object(Path,'read_text',side_effect=PermissionError('temporarily unavailable')):
            with self.assertRaises(PermissionError):assistant.get(id)
    def test_foreign_live_result_is_refreshed_and_counts_towards_limit(self):
        ids=[assistant.new_job('codex') for _ in range(2)];assistant.JOBS.clear()
        with patch.object(store,'owner_alive',return_value=None):
            with self.assertRaisesRegex(ValueError,'已有两个'):assistant.new_job('codex')
            self.assertTrue(assistant.get(ids[0])['running'])
        job=store.read(ids[0]);job.update(running=False,phase='finished',proposal={'summary':'new result'});store.write(job)
        self.assertEqual(assistant.get(ids[0])['proposal']['summary'],'new result')
    def test_history_returns_only_summaries_and_all_terminal_states(self):
        ids=[]
        for state in ('completed','failed','cancelled','interrupted'):
            id=assistant.new_job('codex','长标题'*80);ids.append(id)
            assistant.update_job(id,running=False,created=len(ids),error='error' if state=='failed' else None,cancelled=state=='cancelled',interrupted=state=='interrupted',proposal={'summary':'hidden full payload','drafts':[{'data':'huge'}]},images=[{'id':'art','image':'large pixels'}])
        active=assistant.new_job('imagegen','生成角色');assistant.JOBS.clear()
        rows=assistant.recent_jobs();self.assertEqual(rows[0]['id'],active);self.assertEqual(rows[0]['state'],'running')
        self.assertEqual([r['state'] for r in rows[1:]],['interrupted','cancelled','failed','completed'])
        for r in rows:
            self.assertNotIn('owner',r);self.assertNotIn('proposal',r);self.assertNotIn('images',r);self.assertLessEqual(len(r['title']),120)
        self.assertEqual(rows[1]['image_count'],1);self.assertTrue(rows[1]['has_proposal'])
        job=store.read(active);job['cancelled']=True;store.write(job);self.assertEqual(assistant.recent_jobs()[0]['state'],'stopping')
    def test_history_recognizes_exited_owner_and_keeps_live_unknown(self):
        id=assistant.new_job('codex');assistant.JOBS.clear()
        with patch.object(store,'owner_alive',return_value=None):self.assertEqual(assistant.recent_jobs()[0]['state'],'running')
        with patch.object(store,'owner_alive',return_value=False):self.assertEqual(assistant.recent_jobs()[0]['state'],'interrupted')
    def test_initial_storage_failure_starts_nothing(self):
        with patch.object(store,'write',side_effect=OSError('full')):
            with self.assertRaisesRegex(ValueError,'无法保存'):assistant.new_job('codex')
        self.assertFalse(assistant.JOBS)
if __name__=='__main__':unittest.main()
