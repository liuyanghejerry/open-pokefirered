"""Exercise actual Studio Codex proposals for a new species family and progression."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant

PROMPT='''请读取实际内容工具说明，创建一个可整组预览和保存的宝可梦家族，不直接写文件或调用保存接口。
新增 CUSTOM_AI_SEED，以 PIKACHU 为模板，显示名称 SEED，基础 HP 65。
新增 CUSTOM_AI_BLOOM，以 RAICHU 为模板，显示名称 BLOOM。
新增招式 CUSTOM_AI_SPARK，以 THUNDERSHOCK 为模板。
在同一方案中配置 CUSTOM_AI_SEED 的完整成长数据：GROWTH_FAST；等级招式仅为 1 级 TACKLE 和 7 级 CUSTOM_AI_SPARK；唯一进化分支为 25 级进化到 CUSTOM_AI_BLOOM；仅兼容编号 1 和 33 的技能机。
必须在这一次方案里完成新建和成长配置，不要求用户先保存一次种族。不要修改其他内容，不生成图片。'''
FILES=tuple(dict.fromkeys((*studio.studio_species.FILES,'move_anims.json')))
def hashes(root):return {name:hashlib.sha256((root/'assets'/name).read_bytes()).hexdigest() for name in FILES}

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;source_before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-ai-growth-') as temporary:
        repo=Path(temporary);root=repo/'firered';root.mkdir();(root/'assets').mkdir()
        subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name in FILES:shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            before=hashes(root);(out/'prompt.txt').write_text(PROMPT)
            job=assistant.start(PROMPT,{'drafts':[]});phase=None
            while job['running']:
                if job['phase']!=phase:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
            assert before==hashes(root),'Assistant modified fixture before save'
            assert not job.get('error'),job.get('error')
            rows={(d['table'],d['id']):d['value'] for d in job['proposal']['drafts']}
            assert set(rows)=={('species','CUSTOM_AI_SEED'),('species','CUSTOM_AI_BLOOM'),('moves','CUSTOM_AI_SPARK'),('growth','CUSTOM_AI_SEED')},set(rows)
            expected=dict(rate='GROWTH_FAST',learnset=[dict(level=1,move='TACKLE'),dict(level=7,move='CUSTOM_AI_SPARK')],evolutions=[dict(kind='EVO_LEVEL',param='25',to='CUSTOM_AI_BLOOM')],machines=[1,33])
            assert rows['growth','CUSTOM_AI_SEED']==expected
            assert rows['species','CUSTOM_AI_SEED']['base_hp']==65
            assert rows['species','CUSTOM_AI_SEED']['display']=='SEED'
            assert rows['species','CUSTOM_AI_BLOOM']['display']=='BLOOM'
            content.save_batch(job['proposal']['drafts'])
            assert studio.read_record('growth','CUSTOM_AI_SEED')['value']==expected
            assert studio.read_record('species','CUSTOM_AI_SEED')['value']['tmhm']==[1,1]
            assert studio.read_record('moves','CUSTOM_AI_SPARK')['value']['name']=='CUSTOM_AI_SPARK'
        finally:studio.ROOT=original
    assert source_before==hashes(original),'Original content changed'
    report=dict(passed=True,real_codex=True,preview_validated=True,isolated_save_verified=True,source_species_files_unchanged=True,scope='Actual Studio worker creates two species, a move and growth in one proposal; exact requested values and references checked, proposal saved unchanged to isolated fixture. Runtime mechanics covered separately by studio-growth-creation-batch.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
