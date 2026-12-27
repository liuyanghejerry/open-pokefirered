"""Real Codex creates an NPC exchange script."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取 trades:8（INGAME_TRADE_SEEL），用 record.patch 将收到的 species 改为 PIKACHU、requested_species 改为 RATTATA、nickname 改为 SPARK、ot_name 改为 ALICE，四项放同一方案。保留其他交换资料和其他记录，不写文件。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--create',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;names=('ingame_trades.json','scripts/objects.json')
    digest=lambda:{n:hashlib.sha256((original/'assets'/n).read_bytes()).hexdigest() for n in names}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-ai-native-edits-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name=='scripts':shutil.copytree(src,root/'assets/scripts')
            elif src.name in names:shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            old_trade=studio.read_record('trades','8')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            prompt='用 script.trade 新建 Studio_AI_Trade，使用交换编号 8。question=Trade_Text_DoYouHaveMonWouldYouTradeForMon，thanks=Trade_Text_Thanks，after=Trade_Text_HasTradedMonGrownStronger，declined=Trade_Text_WellIfYouDontWantTo，wrong=Trade_Text_ThisIsntMon。先读取记录确认引用，只生成这一个交换脚本操作，不改 NPC 或交换数据，不写文件。'
            (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==1 and ops[0]['tool']=='script.trade' and ops[0]['target']=='Studio_AI_Trade'
            rows=job['proposal']['drafts'];assert len(rows)==1
            expected=studio.studio_trades.script('Studio_AI_Trade','8','Trade_Text_DoYouHaveMonWouldYouTradeForMon','Trade_Text_Thanks','Trade_Text_HasTradedMonGrownStronger','Trade_Text_WellIfYouDontWantTo','Trade_Text_ThisIsntMon')
            assert rows[0]['value']==expected
            content.save_batch(rows);assert studio.read_record('scripts','Studio_AI_Trade')['value']==expected
            assert (root/'assets/ingame_trades.json').read_bytes()==raw['ingame_trades.json']
            saved=json.loads((root/'assets/scripts/objects.json').read_text());old=json.loads(raw['scripts/objects.json']);assert {k:v for k,v in saved['scripts'].items() if k!='Studio_AI_Trade'}==old['scripts']
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real Codex generates script.trade referencing saved trade and texts; exact generated script saved unchanged. Trade table and existing scripts preserved. NPC binding tested separately in browser.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
