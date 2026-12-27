import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json, os, tempfile, time, unittest
from pathlib import Path
from unittest.mock import patch
import studio_assistant as assistant

class AssistantTests(unittest.TestCase):
    def setUp(self):
        self.store=tempfile.TemporaryDirectory()
        self.patches=[patch.object(assistant.job_store,'directory',return_value=Path(self.store.name)),patch.object(assistant,'JOBS',{})]
        for p in self.patches:p.start()
    def tearDown(self):
        for p in reversed(self.patches):p.stop()
        self.store.cleanup()

    def test_prompt_distinguishes_selection_from_unstaged_form_values(self):
        context=dict(table='project',id='content',value=dict(operations=[]),editing=dict(scope='selection_only',table='scripts',id='Route3_EventScript_Ben',path=['stmts','Route3_EventScript_Ben',0],form_values_included=False))
        before=json.dumps(context,sort_keys=True)
        prompt=assistant.build_prompt('修改当前剧情',context,[])
        self.assertIn('form_values_included=false means unstaged form values are absent',prompt)
        self.assertIn('overlay existing project draft operations',prompt)
        self.assertIn('Return only this request',prompt)
        self.assertIn('never repeat existing draft create/clone/rename/delete',prompt)
        self.assertIn('Route3_EventScript_Ben',prompt)
        self.assertEqual(json.dumps(context,sort_keys=True),before)

    def test_runtime_observation_is_diagnostic_not_editable_state(self):
        context={'scene_preview':{'scope':'runtime_observation_only','project_matches':False,'form_matches':True,'state':{'bag':{'POTION':3},'watch':{'FLAG_TEST':True}},'inputs':[{'frame':10,'button':'A'}]}}
        before=json.dumps(context,sort_keys=True)
        prompt=assistant.build_prompt('解释当前场景',context,[])
        self.assertIn('not player save data or editable content',prompt)
        self.assertIn('observation is stale',prompt)
        self.assertIn('historical script',prompt)
        self.assertIn('unless the user requests those changes',prompt)
        self.assertIn('FLAG_TEST',prompt)
        self.assertEqual(json.dumps(context,sort_keys=True),before)

    def test_audio_context_keeps_metadata_without_sending_pcm(self):
        audio=dict(kind='bgm',rate=32000,channels=2,samples=[1000,-1000]*400000,loop_start=100,loop_end=400000,volume=90)
        context=dict(value=dict(operations=[dict(table='audio',id='AUDIO_LONG',value=audio)]))
        compact=assistant.model_context(context)
        record=compact['value']['operations'][0]['value']
        self.assertNotIn('samples',record);self.assertEqual(record['sample_count'],800000)
        self.assertEqual(record['loop_start'],100);self.assertTrue(record['samples_omitted'])
        self.assertLess(len(json.dumps(compact)),1000);self.assertEqual(len(audio['samples']),800000)

    def test_running_cli_exposes_bounded_redacted_diagnostics(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/'stderr.log';path.write_text('old noise'*1000+'\nERROR model discovery timed out https://example.test/?token=secret\n')
            job=assistant.new_job('codex')
            try:
                assistant.JOBS[job]['diagnostic_file']=str(path)
                result=assistant.get(job)
                self.assertTrue(result['running']);self.assertNotIn('diagnostic_file',result)
                self.assertIn('model discovery timed out',result['diagnostics'][0])
                self.assertNotIn('token=secret',result['diagnostics'][0]);self.assertLess(len(assistant.diagnostic_tail(path)),4097)
            finally:assistant.JOBS[job]['running']=False

    def test_failed_cli_preserves_redacted_provider_diagnostic(self):
        with tempfile.TemporaryDirectory() as temp:
            exe=Path(temp)/'codex'
            exe.write_text('#!/usr/bin/env python3\nimport json,sys\nsys.stdin.read()\nprint(json.dumps({"type":"turn.failed","error":{"message":"HTTP 429 retry exhausted; Bearer sk-test-secret https://example.test/?token=secret"}}))\nsys.exit(7)\n')
            exe.chmod(0o755)
            with patch.dict(os.environ,{'PATH':temp+os.pathsep+os.environ['PATH']}):
                job=assistant.start('diagnostic test',{})
                for _ in range(200):
                    result=assistant.get(job['id'])
                    if not result['running']:break
                    time.sleep(.01)
                self.assertFalse(result['running']);self.assertEqual(result['exit_code'],7)
                self.assertIn('HTTP 429',result['error']);self.assertIn('退出码 7',result['error'])
                self.assertNotIn('sk-test-secret',json.dumps(result));self.assertNotIn('token=secret',json.dumps(result))
                self.assertTrue(result['diagnostics'])

    def test_selected_asset_is_attached_to_cli_as_rendered_image(self):
        from test_studio_assistant_visuals import bundle
        with tempfile.TemporaryDirectory() as temp:
            exe=Path(temp)/'codex'
            exe.write_text("""#!/usr/bin/env python3
import json,sys
from pathlib import Path
from PIL import Image
args=sys.argv[1:];prompt=sys.stdin.read()
import os
context_path=Path(os.environ['STUDIO_PREVIEW_CONTEXT_FILE'])
assert context_path.stat().st_mode & 0o777 == 0o600
snapshot=json.loads(context_path.read_text())
assert snapshot['editing']['frame']==1 and snapshot['value']['sprites'][0]['frames']
assert 'CLI PREVIEW CONTEXT' in prompt
assert args.count('--image')==6
image=Path(args[args.index('--image')+1]);assert image.name=='selected-asset.png'
assert Image.open(image).getpixel((0,0))==(0,0,255)
assert 'ATTACHED VISUAL PREVIEWS' in prompt and 'whole_selected_item_frame' in prompt
assert 'whole_selected_sprite_all_frames' in prompt and 'Extra frames are context' in prompt
images=[Path(args[i+1]) for i,a in enumerate(args) if a=='--image'];assert images[1].name=='selected-sprite-frames.png'
assert Image.open(images[1]).width>0
assert {p.name for p in images[2:]}=={'asset-overview-'+k+'.png' for k in ('tiles','metatiles','prefabs','sprites')}
assert 'asset_overview' in prompt and 'downsampled thumbnails' in prompt
Path(args[args.index('-o')+1]).write_text(json.dumps(dict(summary='图片已读取',operations=[],notes=[])))
print(json.dumps(dict(type='turn.completed',usage={'input_tokens':1})))
""");exe.chmod(0o755)
            context=dict(table='assets',id='visual',value=bundle(),revision='new',asset_overview=True,editing=dict(table='assets',id='visual',kind='sprites',item_id='sprite',frame=1))
            before=json.dumps(context,sort_keys=True)
            with patch.dict(os.environ,{'PATH':temp+os.pathsep+os.environ['PATH']}):
                job=assistant.start('审阅当前帧',context)
                for _ in range(300):
                    result=assistant.get(job['id'])
                    if not result['running']:break
                    time.sleep(.02)
            self.assertFalse(result['running']);self.assertIsNone(result['error']);self.assertEqual(result['exit_code'],0)
            self.assertEqual(result['visual_previews'][0]['frame'],1);self.assertEqual(result['visual_previews'][0]['width'],8)
            self.assertEqual(json.dumps(context,sort_keys=True),before)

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

    def test_rejected_plan_is_preserved_without_applicable_proposal(self):
        plan=dict(summary='broken escape',operations=[dict(tool='content.batch',target='project',args_json='{"operations":[],"text":"bad\\p"}')],notes=[])
        with tempfile.TemporaryDirectory() as temp:
            exe=Path(temp)/'codex'
            exe.write_text('#!/usr/bin/env python3\nimport sys,json\nfrom pathlib import Path\nsys.stdin.read()\nargs=sys.argv[1:]\nPath(args[args.index("-o")+1]).write_text('+repr(json.dumps(plan))+')\n')
            exe.chmod(0o755)
            with patch.dict(os.environ,{'PATH':temp+os.pathsep+os.environ['PATH']}):
                job=assistant.start('rejected proposal test',{})
                deadline=time.monotonic()+10
                while assistant.get(job['id'])['running'] and time.monotonic()<deadline:time.sleep(.05)
                result=assistant.get(job['id'])
                self.assertFalse(result['running']);self.assertEqual(result['exit_code'],0)
                self.assertEqual(result['rejected_plan'],plan);self.assertNotIn('proposal',result)
                self.assertIn('操作 1 (content.batch:project)',result['error'])
                self.assertIn('整组未应用',result['error'])
                assistant.JOBS.pop(job['id'])
                self.assertEqual(assistant.get(job['id'])['rejected_plan'],plan)

if __name__=='__main__':unittest.main()
