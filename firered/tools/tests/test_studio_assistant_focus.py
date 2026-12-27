"""Selected event AI context resolves live draft relationships and stable NPC identity."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from unittest.mock import patch
import test_studio_linked_resources as resource_tests
import studio_links as links
import studio_linked_resource_fixture as fixture
import firered_studio as studio
import studio_assistant as assistant
from check_studio_assistant_script_catalog import hashes
class AssistantFocusTests(unittest.TestCase):
 setUp=resource_tests.LinkedResourcesTests.setUp
 tearDown=resource_tests.LinkedResourcesTests.tearDown
 staged=resource_tests.LinkedResourcesTests.staged
 def test_focus_links_pending_text_and_trainer_without_binary_resources(self):
  staged=self.staged();next(d for d in staged if d['table']=='texts' and d['id']=='Studio_Preview_Intro')['value']='Manually refined draft.$';before=hashes(self.root)
  result=links.assistant_focus(studio,dict(map=fixture.MAP,group='objects',index=0,local_id='LOCALID_PREVIEW'),dict(drafts=staged))
  self.assertEqual(result['focus']['event']['script'],fixture.SCRIPT);self.assertEqual(next(r['value'] for r in result['related_records'] if r['id']=='Studio_Preview_Intro'),'Manually refined draft.$');self.assertTrue(any(r['table']=='trainers' for r in result['related_records']));self.assertNotIn('data:image',str(result));self.assertEqual(before,hashes(self.root))
 def test_stable_npc_selection_tracks_reorder_and_rejects_deletion(self):
  staged=self.staged();events=next(d for d in staged if d['table']=='events');events['value']['objects'].insert(0,dict(events['value']['objects'][0],local_id='LOCALID_OTHER'))
  selector=dict(map=fixture.MAP,group='objects',index=0,local_id='LOCALID_PREVIEW');self.assertEqual(links.assistant_focus(studio,selector,dict(drafts=staged))['focus']['index'],1)
  events['value']['objects'].pop()
  with self.assertRaisesRegex(ValueError,'已删除'):links.assistant_focus(studio,selector,dict(drafts=staged))
 def test_start_hydrates_before_worker_and_does_not_mutate_caller(self):
  c=dict(table='maps',id=fixture.MAP,drafts=self.staged(),focus=dict(map=fixture.MAP,group='objects',index=0,local_id='LOCALID_PREVIEW'));before=copy.deepcopy(c)
  with patch.object(assistant.shutil,'which',return_value='/bin/codex'),patch.object(assistant.threading,'Thread') as thread:
   job=assistant.start('修改这个NPC的战前对话',c);worker_context=thread.call_args.kwargs['args'][2];self.assertIn('related_records',worker_context);self.assertEqual(worker_context['focus']['event']['local_id'],'LOCALID_PREVIEW');assistant.JOBS[job['id']]['running']=False
  self.assertEqual(c,before)
if __name__=='__main__':unittest.main()
