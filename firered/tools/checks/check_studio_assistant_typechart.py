"""Real Codex edits existing trainer presentation and existing move animation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取当前内容工具及 typechart 的 TYPE_FIRE、TYPE_WATER 两行。请用 record.patch 将火对草改为半伤（5），水对火改为无效（0），两项放在同一方案。保留其他属性关系，不修改宝可梦或招式，不写文件。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;names=('typechart.json',)
    digest=lambda:{n:hashlib.sha256((original/'assets'/n).read_bytes()).hexdigest() for n in names}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-ai-native-edits-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in names:shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            old_fire=studio.read_record('typechart','TYPE_FIRE')['value'];old_water=studio.read_record('typechart','TYPE_WATER')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            assert len(job['plan']['operations'])==2 and all(o['tool']=='record.patch' for o in job['plan']['operations'])
            rows=job['proposal']['drafts'];assert len(rows)==2
            fire=next(d['value'] for d in rows if d['id']=='TYPE_FIRE');water=next(d['value'] for d in rows if d['id']=='TYPE_WATER')
            assert fire==dict(old_fire,TYPE_GRASS=5);assert water==dict(old_water,TYPE_FIRE=0)
            content.save_batch(rows)
            assert studio.read_record('typechart','TYPE_FIRE')['value']==fire
            assert studio.read_record('typechart','TYPE_WATER')['value']==water
            saved=json.loads((root/'assets/typechart.json').read_text());old=json.loads(raw['typechart.json'])
            assert [r for r in saved if r[0] not in ('TYPE_FIRE','TYPE_WATER')]==[r for r in old if r[0] not in ('TYPE_FIRE','TYPE_WATER')]
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker reads and patches two type-chart rows; unchanged plan saves atomically, only FIRE→GRASS and WATER→FIRE differ; source untouched. Runtime evidence separate.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
