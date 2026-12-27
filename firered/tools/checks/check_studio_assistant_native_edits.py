"""Real Codex edits existing trainer presentation and existing move animation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取当前工具和已有训练师 YOUNGSTER_BEN、招式 TACKLE、EMBER，生成方案，不写文件。
用 record.patch 将 YOUNGSTER_BEN 的显示名称 name 改为 ALEX，保留训练师 ID、立绘、队伍、奖励及其他字段。
用 record.patch 将已有 TACKLE 的 animation 改为 EMBER，保留其标识、普通属性、威力、PP 和其他字段。
两项放在同一方案中，不创建新记录或修改任何其他内容。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;names=('trainers.json','pokedex.json','move_anims.json')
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
            old_trainer=studio.read_record('trainers','YOUNGSTER_BEN')['value'];old_move=studio.read_record('moves','TACKLE')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            assert len(job['plan']['operations'])==2 and all(o['tool']=='record.patch' for o in job['plan']['operations'])
            rows=job['proposal']['drafts'];assert len(rows)==2
            trainer=next(d['value'] for d in rows if d['table']=='trainers');move=next(d['value'] for d in rows if d['table']=='moves')
            assert trainer==dict(old_trainer,name='ALEX');assert move==dict(old_move,animation='EMBER')
            content.save_batch(rows)
            assert studio.read_record('trainers','YOUNGSTER_BEN')['value']==trainer
            assert studio.read_record('moves','TACKLE')['value']==move
            saved=json.loads((root/'assets/move_anims.json').read_text());original_anims=json.loads(raw['move_anims.json'])
            assert saved['moves']['TACKLE']['entry']==original_anims['moves']['EMBER']['entry']
            assert saved['studio_sources']['TACKLE']==original_anims['moves']['TACKLE']
            for table,filename in [('trainers','trainers.json'),('moves','pokedex.json')]:
                old=json.loads(raw[filename]);new=json.loads((root/'assets'/filename).read_text())
                if table=='trainers':
                    for a,b in zip(old,new):assert a==b or b==trainer
                    assert len(old)==len(new)
                else:
                    expected=copy.deepcopy(old);i=next(i for i,v in enumerate(expected['moves']) if v['name']=='TACKLE');expected['moves'][i]=move;assert new==expected
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker patches native trainer display name and native move animation, unchanged plan saves atomically in isolation; identities and all other record fields preserved, native animation restoration source retained. Runtime evidence separate.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
