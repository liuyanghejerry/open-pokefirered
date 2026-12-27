"""Real Codex edits existing trainer presentation and existing move animation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取 trades:8（INGAME_TRADE_SEEL），用 record.patch 将收到的 species 改为 PIKACHU、requested_species 改为 RATTATA、nickname 改为 SPARK、ot_name 改为 ALICE，四项放同一方案。保留其他交换资料和其他记录，不写文件。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--create',action='store_true');p.add_argument('--metadata',action='store_true');p.add_argument('--mail',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;names=('ingame_trades.json','ingame_trade_mail.json')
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
            old_trade=studio.read_record('trades','8')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            prompt='读取现有交换表，以 trades:8 为模板，用 trade.create 新建编号 9、标识 INGAME_TRADE_STUDIO 的交换，收到 PIKACHU、请求 RATTATA、昵称 SPARK、原训练家 ALICE。保留模板其余资料和旧编号，只生成方案，不写文件。' if args.create else PROMPT
            if args.metadata:prompt='使用 record.patch 修改 trades:8 的 ot_gender 为 FEMALE、conditions 为 [11,180,33,44,55]、sheen 为 66。只生成这三个字段的修改，保留其他字段，不写文件。'
            if args.mail:prompt='用 record.patch 修改 trade-mail:0 的 words 第0项为 HELLO，只生成这一个操作。保留其余八段正文，不写文件。'
            (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            assert len(job['plan']['operations'])==(1 if args.create or args.mail else 3 if args.metadata else 4) and all(o['tool']==('trade.create' if args.create else 'record.patch') for o in job['plan']['operations'])
            rows=job['proposal']['drafts'];assert len(rows)==1
            expected=dict(old_trade,species='PIKACHU',requested_species='RATTATA',nickname='SPARK',ot_name='ALICE')
            if args.metadata:expected=dict(old_trade,ot_gender='FEMALE',conditions=[11,180,33,44,55],sheen=66)
            if args.create:expected['name']='INGAME_TRADE_STUDIO'
            if args.mail:expected=copy.deepcopy(studio.read_record('trade-mail','0')['value']);expected['words'][0]='HELLO'
            assert rows[0]['value']==expected
            content.save_batch(rows);assert studio.read_record('trade-mail' if args.mail else 'trades','0' if args.mail else '9' if args.create else '8')['value']==expected
            saved=json.loads((root/'assets/ingame_trades.json').read_text());old=json.loads(raw['ingame_trades.json']);old['trades']['9' if args.create else '8']=expected
            if args.create:old['count']=10
            if args.mail:
                old=json.loads(raw['ingame_trades.json']);assert saved==old
                mail=json.loads(raw['ingame_trade_mail.json']);mail['0']=expected;assert json.loads((root/'assets/ingame_trade_mail.json').read_text())==mail
            else:assert saved==old
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,created=args.create,proposal_saved_unchanged=True,source_unchanged=True,scope='Real model edits trade 8 requested/received species, nickname and OT using four patches. Unchanged proposal saved, all unrelated fields and records preserved; no pre-save writes and source unchanged.')
    if args.create:report['scope']='Real model appends trade 9 via trade.create; exact template fields retained except requested edits/name, all previous records and numbering preserved. Original plan saved unchanged; no pre-save writes and source unchanged.'
    if args.metadata:report['scope']='Real Codex updates OT gender, contest conditions and sheen via three record.patch operations; exact original proposal saved, unrelated records/fields and source unchanged.'
    if args.mail:report['scope']='Real Codex patches mail template 0 first word; exact proposal saved, eight other words and all trades unchanged; no writes before save.'
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
