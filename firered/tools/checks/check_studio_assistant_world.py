"""Real Codex creates a map plus a player atlas location without losing drafts."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''请先读取实际工具说明和编辑上下文，生成一个完整可预览方案，不直接写文件或保存。
创建地图 Custom_AI_Haven，以 PalletTown 为素材模板，12×10，填充原始 block 0x3001。
在玩家地区大地图的 kanto 区域新增地点 MAPSEC_STUDIO_AI_HAVEN，显示名称 AI Haven，类型 city，坐标 (2,3)，宽高均 1，绑定且仅绑定新地图 Custom_AI_Haven。
使用 world.location 与 map.create 放在同一方案，不要重写整份大地图文档。必须以当前编辑器未保存大地图为基础，完整保留已有地区、地点、底图与未保存改动；仅追加此地点。不要修改地图拼接总览、其他内容或生成图片。'''
def hashes(root):return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (root/'assets/editor').rglob('*') if p.is_file()}
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--fly',action='store_true');a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;source_before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-ai-world-') as temporary:
        repo=Path(temporary);root=repo/'firered';root.mkdir();(root/'assets').mkdir();subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            before=hashes(root);context=content.read_target('world-maps','overview')
            kanto=next(r for r in context['value']['regions'] if r['id']=='kanto');kanto['name']='Manual Kanto';kanto['cells'][0]=4
            context['drafts']=[{k:copy.deepcopy(context[k]) for k in ('table','id','value','revision')}]
            expected=copy.deepcopy(context['value']);next(r for r in expected['regions'] if r['id']=='kanto')['locations'].append(dict(id='MAPSEC_STUDIO_AI_HAVEN',name='AI Haven',kind='city',x=2,y=3,width=1,height=1,maps=['Custom_AI_Haven']))
            prompt=PROMPT
            if a.fly:
                prompt+='\n同时为新地点设置 fly={map:Custom_AI_Haven,x:3,y:4}，使其成为可选飞行落点。'
                next(r for r in expected['regions'] if r['id']=='kanto')['locations'][-1]['fly']=dict(map='Custom_AI_Haven',x=3,y=4)
            (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,context);phase=None
            while job['running']:
                if job['phase']!=phase:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
            assert before==hashes(root),'Assistant modified content before save'
            assert not job.get('error'),job.get('error')
            rows={(d['table'],d['id']):d for d in job['proposal']['drafts']}
            assert set(rows)=={('maps','Custom_AI_Haven'),('world-maps','overview')},set(rows)
            assert rows['world-maps','overview']['before']==context['value']
            assert rows['world-maps','overview']['value']==expected
            m=rows['maps','Custom_AI_Haven']['value'];assert (m['width'],m['height'])==(12,10);assert m['blocks']==[0x3001]*120
            content.save_batch(job['proposal']['drafts'])
            assert content.read_target('world-maps','overview')['value']==expected
            assert studio.read_map('Custom_AI_Haven')['blocks']==[0x3001]*120
        finally:studio.ROOT=original
    assert source_before==hashes(original),'Original editor resources changed'
    report=dict(passed=True,real_codex=True,unsaved_world_draft_preserved=True,isolated_save_verified=True,source_editor_resources_unchanged=True,scope='Actual Studio worker proposes map.create + world.location. Existing atlas content and manual name/cell changes preserved exactly; returned proposal saved unchanged to isolated project. Runtime atlas rendering not tested here.')
    if a.fly:report['scope']+=' Explicit authored flight landing (Custom_AI_Haven,3,4) included in original model proposal and saved unchanged.'
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
