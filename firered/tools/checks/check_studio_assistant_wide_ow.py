"""Real Codex binds saved 32x48 art without modifying pixels or NPC behavior."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
import studio_ow
from check_studio_assistant_world import hashes
PROMPT='''读取 PalletTown 的事件及素材集 wide_ow。把 LOCALID_PALLET_SIGN_LADY 的外观改为 wide_ow / walker（32×48 九帧），使用 npc.bind-ow。保留所有像素、调色板、NPC 位置、行为和脚本及其他事件，只生成方案，不写文件。'''
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--result',type=Path,help='Revalidate a previously completed real worker result without another generation');args=parser.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;paths=[original/'assets/editor/tilesets.json',original/'assets/maps/PalletTown/events.json'];before={p:p.read_bytes() for p in paths}
    with tempfile.TemporaryDirectory(prefix='studio-ai-wide-ow-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        (root/'docs').symlink_to(original/'docs');(root/'crates').mkdir();shutil.copytree(original/'crates/firered-data',root/'crates/firered-data')
        for src in (original/'assets').iterdir():
            dst=root/'assets'/src.name
            if src.name=='editor':shutil.copytree(src,dst)
            elif src.name=='maps':
                dst.mkdir()
                for child in src.iterdir():
                    if child.name=='PalletTown':shutil.copytree(child,dst/child.name)
                    else:(dst/child.name).symlink_to(child)
            else:dst.symlink_to(src)
        studio.ROOT=root
        try:
            bundle=dict(version=1,id='wide_ow',name='Wide OW',palette=['#000000','#3b708a','#84c4b0']+['#ffffff']*13,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='walker',name='Wide walker',width=32,height=48,fps=6,frames=[[1+f%2 if 2<=i%32<29 and 2<=i//32<47 else 0 for i in range(32*48)] for f in range(9)])])
            studio.studio_assets.save(root,bundle,'new');initial=hashes(root);event_path=root/'assets/maps/PalletTown/events.json';raw=event_path.read_bytes();old=json.loads(raw)
            (out/'prompt.txt').write_text(PROMPT);job=json.loads(args.result.read_text()) if args.result else assistant.start(PROMPT,{});phase=None
            if args.result:
                assert not job.get('running') and not job.get('error')
                job['proposal']=content.preview(job['plan'])
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            job['ow_bundle']=bundle;(out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and event_path.read_bytes()==raw,'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==1 and ops[0]['tool']=='npc.bind-ow'
            content.save_batch(job['proposal']['drafts']);saved=studio.read_record('events','PalletTown')['value'];expected=copy.deepcopy(old)
            npc=next(n for n in expected['objects'] if n['local_id']=='LOCALID_PALLET_SIGN_LADY');npc['graphics_id']='OBJ_EVENT_GFX_'+studio_ow.name('wide_ow','walker').upper();assert saved==expected
            assert studio.studio_assets.read(root,'wide_ow')['value']==bundle
            cards=studio.studio_resources.npc_sprites(root,saved);card=next(c for c in cards if c['local_id']=='LOCALID_PALLET_SIGN_LADY');assert (card['width'],card['height'])==(32,48)
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2));(out/'bundle.json').write_text(json.dumps(bundle))
        finally:studio.ROOT=original
    assert all(p.read_bytes()==raw for p,raw in before.items())
    report=dict(passed=True,real_codex=True,revalidated_result=bool(args.result),proposal_saved_unchanged=True,source_unchanged=True,scope='Real model binds saved 32x48 nine-frame art; exact original pixels/palette and all NPC/event fields except selected graphics ID preserved. No pre-save writes. Preview retains full dimensions; runtime verified separately.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
