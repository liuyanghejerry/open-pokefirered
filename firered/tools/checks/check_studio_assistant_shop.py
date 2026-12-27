"""Real Codex authors a shop inventory, script and NPC binding in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取当前内容工具以及 PalletTown 的事件。在 PalletTown 创建库存 AI_Shop_Items，按顺序只出售 POTION、ANTIDOTE。创建新对象脚本 AI_Shop_Clerk：lock、faceplayer、pokemart AI_Shop_Items、release、end。把 LOCALID_PALLET_SIGN_LADY 绑定到此脚本，保留位置外观及其他 NPC。请用 shop.stock、script.program、npc.bind-script 生成同一方案，不写文件，不修改其他内容。'''
MIGRATE_PROMPT='''读取 PalletTown 事件及对象脚本 AI_Shop_Clerk。把现有店员从 AI_Shop_Old 库存迁移到新库存 AI_Shop_Items（依次 POTION、ANTIDOTE），删除旧库存 AI_Shop_Old。用 shop.remove、shop.stock 和 script.program replace:true 放在同一个方案；保留原脚本名、lock/faceplayer/release/end，保留全部 NPC、出口和默认库存。不要先保存或写文件。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--migrate',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;paths=[original/'assets/scripts/objects.json',original/'assets/maps/PalletTown/events.json'];before={p:p.read_bytes() for p in paths}
    with tempfile.TemporaryDirectory(prefix='studio-ai-shop-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        (root/'docs').symlink_to(original/'docs');(root/'crates').mkdir();shutil.copytree(original/'crates/firered-data',root/'crates/firered-data')
        for src in (original/'assets').iterdir():
            dst=root/'assets'/src.name
            if src.name in ('scripts','editor'):shutil.copytree(src,dst)
            elif src.name=='maps':
                dst.mkdir()
                for child in src.iterdir():
                    if child.name=='PalletTown':shutil.copytree(child,dst/child.name)
                    else:(dst/child.name).symlink_to(child)
            else:dst.symlink_to(src)
        studio.ROOT=root
        try:
            seed=None
            if args.migrate:
                def op(tool,target,**params):return dict(tool=tool,target=target,args_json=json.dumps(params))
                name='AI_Shop_Clerk';seed=dict(operations=[op('shop.stock','PalletTown',label='AI_Shop_Old',items=['ANTIDOTE']),op('script.program',name,stmts={name:[['lock',[]],['faceplayer',[]],['pokemart',['AI_Shop_Old']],['release',[]],['end',[]]]}),op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script=name)])
                content.save_batch(content.preview(seed)['drafts']);(out/'seed-plan.json').write_text(json.dumps(seed,indent=2))
            initial=hashes(root);event_path=root/'assets/maps/PalletTown/events.json';raw=event_path.read_bytes();old=json.loads(raw)
            prompt=MIGRATE_PROMPT if args.migrate else PROMPT
            (out/'prompt.txt').write_text(prompt);job=assistant.start(prompt,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            if seed:job['seed_plan']=seed
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and event_path.read_bytes()==raw,'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==3 and {o['tool'] for o in ops}==({'shop.stock','script.program','shop.remove'} if args.migrate else {'shop.stock','script.program','npc.bind-script'})
            content.save_batch(job['proposal']['drafts']);saved=studio.read_record('events','PalletTown')['value']
            assert saved['marts']['AI_Shop_Items']==['POTION','ANTIDOTE']
            if args.migrate:assert 'AI_Shop_Old' not in saved['marts']
            for a,b in zip(old['objects'],saved['objects']):
                if a['local_id']=='LOCALID_PALLET_SIGN_LADY':assert b==dict(a,script='AI_Shop_Clerk')
                else:assert a==b
            assert saved['warps']==old['warps'];assert saved.get('mart')==old.get('mart')
            script=studio.read_record('scripts','AI_Shop_Clerk')['value'];assert script['stmts']['AI_Shop_Clerk']==[['lock',[]],['faceplayer',[]],['pokemart',['AI_Shop_Items']],['release',[]],['end',[]]]
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert all(p.read_bytes()==raw for p,raw in before.items())
    report=dict(passed=True,real_codex=True,migration=args.migrate,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker creates one shop stock and script and binds existing NPC; no pre-save writes; unchanged batch saves, other NPCs/warps/default stock unchanged. Runtime purchase verified separately.')
    if args.migrate:report['scope']='Real worker replaces existing shop script, creates new stock and removes its old referenced stock in one unchanged batch. No pre-save writes; NPCs/warps/default stock and original project unchanged.'
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
