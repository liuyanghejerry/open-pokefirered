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
                with patch.object(assistant.content,'preview',side_effect=ValueError('map.building：建筑区域包含事件')):
                    failed=assistant.start('生成失败方案',{})
                    deadline=time.monotonic()+10
                    while assistant.get(failed['id'])['running'] and time.monotonic()<deadline:time.sleep(.05)
                    rejected=assistant.get(failed['id'])
                    self.assertEqual(rejected['error'],'map.building：建筑区域包含事件')
                    self.assertEqual(rejected['plan']['summary'],'测试计划')
                    self.assertNotIn('proposal',rejected)
                job=assistant.start('WAIT_TEST',{})
                deadline=time.monotonic()+5
                while not assistant.JOBS[job['id']].get('process') and time.monotonic()<deadline:time.sleep(.05)
                process=assistant.JOBS[job['id']]['process'];assistant.cancel(job['id']);process.wait(timeout=5)
                deadline=time.monotonic()+5
                while assistant.get(job['id'])['running'] and time.monotonic()<deadline:time.sleep(.05)
                self.assertTrue(assistant.get(job['id'])['cancelled']);self.assertFalse(assistant.get(job['id'])['running'])
    def test_worker_reads_current_repository_skill_and_guide(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo=Path(tmp);root=repo/'firered';docs=root/'docs';docs.mkdir(parents=True)
            (docs/'studio-content-tools.md').write_text('supported tool guide')
            with patch.object(assistant.studio,'ROOT',root):
                self.assertEqual(assistant.editing_instructions(),'supported tool guide')
                skill=repo/'.agents/skills/firered-content-editor/SKILL.md';skill.parent.mkdir(parents=True)
                skill.write_text('Use the repository script workflow.')
                self.assertIn('Use the repository script workflow.',assistant.editing_instructions())
                self.assertIn('supported tool guide',assistant.editing_instructions())
                skill.write_text('Updated script workflow.')
                self.assertIn('Updated script workflow.',assistant.editing_instructions())

    def test_large_guide_is_live_indexed_without_filtering_tools(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'guide.md'
            intro='# Guide\n\nRead current drafts.\n'
            path.write_text(intro+'## First\n'+('private detail\n'*3000)+'## Pixel selection\nUse current frame.\n```md\n## Fake heading\n```\n')
            text=assistant.guide_context(path)
            self.assertLess(len(text),5000)
            self.assertIn(str(path.resolve()),text)
            self.assertIn('Pixel selection',text)
            self.assertNotIn(': Fake heading',text)
            self.assertIn('no capabilities are filtered',text)
            self.assertIn('read all relevant sections',text)
            path.write_text(path.read_text()+'## Newly added tool\nUpdated instructions.\n')
            updated=assistant.guide_context(path)
            self.assertIn('Newly added tool',updated)
            self.assertNotEqual(text,updated)

    def test_prompt_keeps_complete_catalog_and_current_context(self):
        captured=[]
        def candidate(_id,text,*_):
            captured.append(text)
            return dict(summary='只读检查',operations=[],notes=[])
        context=dict(table='items',id='POTION',value=dict(price=321),revision='current')
        job=assistant.new_job('codex')
        with patch.object(assistant,'_candidate',side_effect=candidate),patch.object(assistant.content,'preview',return_value=dict(summary='检查',drafts=[],images=[],notes=[])):
            assistant.run(job,'跨内容编辑检查',context,[])
        self.assertIsNone(assistant.get(job)['error'])
        self.assertIn(json.dumps(assistant.content.TOOLS,ensure_ascii=False),captured[0])
        self.assertIn(json.dumps(context,ensure_ascii=False),captured[0])

    def test_missing_image_provider_does_not_start_job(self):
        with patch.dict(os.environ,{},clear=True):
            with self.assertRaisesRegex(ValueError,'未配置'):assistant.start_images([dict(prompt='测试图像')])

if __name__=='__main__':unittest.main()
