"""Real Codex creates an NPC multichoice script."""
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
    original=studio.ROOT;names=('multichoice.json','scripts/objects.json')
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
            old_menu=studio.read_record('menus','16')['value']
            initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in names}
            prompt='读取菜单 menus:16，用 script.menu 新建 Studio_AI_Menu。menu=16，responses 按顺序为 Trade_Text_Thanks、Trade_Text_WellIfYouDontWantTo、Trade_Text_HasTradedMonGrownStronger；cancel=Trade_Text_ThisIsntMon。只生成一个脚本操作，不修改菜单，不绑定 NPC，不写文件。'
            (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==1 and ops[0]['tool']=='script.menu' and ops[0]['target']=='Studio_AI_Menu'
            rows=job['proposal']['drafts'];assert len(rows)==1
            expected=studio.studio_menus.script('Studio_AI_Menu',old_menu,['Trade_Text_Thanks','Trade_Text_WellIfYouDontWantTo','Trade_Text_HasTradedMonGrownStronger'],'Trade_Text_ThisIsntMon')
            assert rows[0]['value']==expected
            content.save_batch(rows);assert studio.read_record('scripts','Studio_AI_Menu')['value']==expected
            assert (root/'assets/multichoice.json').read_bytes()==raw['multichoice.json']
            saved=json.loads((root/'assets/scripts/objects.json').read_text());old=json.loads(raw['scripts/objects.json']);assert {k:v for k,v in saved['scripts'].items() if k!='Studio_AI_Menu'}==old['scripts']
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real Codex generates script.menu referencing saved menu and texts; exact generated script saved unchanged. Menu table and existing scripts preserved. NPC binding tested separately in browser.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
