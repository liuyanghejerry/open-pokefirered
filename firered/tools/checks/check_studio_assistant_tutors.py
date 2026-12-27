"""Real Codex edits a species tutor compatibility while preserving other progression."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取 growth:BULBASAUR 成长记录和 choices.tutor，用 growth.replace 将其 tutors 改为仅教学编号 0 与 15（MEGA_PUNCH、FRENZY_PLANT），保留经验曲线、等级招式、遗传招式、进化和技能机列表。不修改其他宝可梦，不写文件，只生成方案。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;names=studio.studio_growth.FILES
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
            old_growth=studio.read_record('growth','BULBASAUR')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            assert len(job['plan']['operations'])==1 and job['plan']['operations'][0]['tool']=='growth.replace'
            rows=job['proposal']['drafts'];assert len(rows)==1 and rows[0]['table']=='growth' and rows[0]['id']=='BULBASAUR'
            expected=dict(old_growth,tutors=[0,15]);assert rows[0]['value']==expected
            content.save_batch(rows);assert studio.read_record('growth','BULBASAUR')['value']==expected
            saved=json.loads((root/'assets/tutor_learnsets.json').read_text());old=json.loads(raw['tutor_learnsets.json']);old['learnsets']['BULBASAUR']=(1<<0)|(1<<15);assert saved==old
            for name in names:
                if name!='tutor_learnsets.json':assert json.loads((root/'assets'/name).read_text())==json.loads(raw[name])
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker changes only BULBASAUR tutors through growth.replace; unchanged proposal saves, other species and progression preserved, no pre-save writes and source untouched. Runtime proof separate.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
