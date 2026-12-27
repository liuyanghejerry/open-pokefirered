#!/usr/bin/env python3
"""Exercise the actual Studio Codex worker against a disposable authored dialogue."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''请读取当前游戏内容和最新工具说明，生成可审阅的修改提案，不直接写文件或保存。
把已保存脚本 Custom_Studio_Runtime_Script 重命名为 Custom_Studio_Renamed_Script。
使用 script.rename，保留对话内容和所有 NPC 行为，同步 NPC 及关联引用。不要修改其他内容或创建图片。'''

def hashes(root):
    return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
            for folder in ('text','scripts','editor','maps') for p in (root/'assets'/folder).rglob('*') if p.is_file()}

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;source_before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-ai-script-rename-') as temporary:
        repo=Path(temporary);root=repo/'firered';root.mkdir();(root/'assets').mkdir()
        subprocess.run(['git','init','-q',str(repo)],check=True)
        for name in ('tools',):shutil.copytree(original/name,root/name,ignore=shutil.ignore_patterns('__pycache__'))
        (root/'docs').symlink_to(original/'docs')
        (root/'crates').mkdir()
        for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
        for p in (original/'assets').iterdir():
            dst=root/'assets'/p.name
            if p.name in ('editor','text','scripts','maps'):shutil.copytree(p,dst)
            else:dst.symlink_to(p)
        studio.ROOT=root
        def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
        setup=dict(operations=[op('text.create','Custom_Studio_Runtime_Text',value='Studio runtime proof.$'),op('script.dialogue','Custom_Studio_Runtime_Script',text='Custom_Studio_Runtime_Text'),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script='Custom_Studio_Runtime_Script')])
        content.save_batch(content.preview(setup)['drafts']);before=hashes(root)
        (output/'prompt.txt').write_text(PROMPT)
        job=assistant.start(PROMPT,{'drafts':[]});phase=None
        while job['running']:
            if job['phase']!=phase:phase=job['phase'];print(phase,flush=True)
            time.sleep(1);job=assistant.get(job['id'])
        (output/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
        assert before==hashes(root),'Codex modified fixture content'
        assert not job.get('error'),job.get('error')
        ops=job['plan']['operations'];assert len(ops)==1 and ops[0]['tool']=='script.rename',ops
        drafts={(d['table'],d['id']):d['value'] for d in job['proposal']['drafts']}
        assert set(drafts)=={('scripts','Custom_Studio_Runtime_Script'),('scripts','Custom_Studio_Renamed_Script'),('events','PalletTown')}
        assert drafts['scripts','Custom_Studio_Runtime_Script']=={'_studio_delete':True}
        assert drafts['scripts','Custom_Studio_Renamed_Script']['stmts']['Custom_Studio_Renamed_Script'][2][1][0]=='Custom_Studio_Runtime_Text'
        npc=next(n for n in drafts['events','PalletTown']['objects'] if n['local_id']=='LOCALID_PALLET_SIGN_LADY')
        assert npc['script']=='Custom_Studio_Renamed_Script'
        studio.ROOT=original
    assert source_before==hashes(original),'Original content changed'
    report=dict(passed=True,real_codex=True,monitored_source_unchanged=True,monitored_fixture_unchanged=True,monitored_directories=['assets/text','assets/scripts','assets/editor','assets/maps'],scope='Actual Studio worker reads isolated authored content and proposes script.rename; shared backend expands and validates all three drafts. Runtime must consume the unchanged returned plan.')
    (output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)

if __name__=='__main__':main()
