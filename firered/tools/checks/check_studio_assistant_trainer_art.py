"""Actual Codex creates and edits a trainer using a saved pixel-editor portrait."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
import studio_assets,studio_ow
from check_studio_assistant_world import hashes
from studio_trainer_art_runtime_fixture import operations
PROMPT='''读取当前工具和训练师模板 YOUNGSTER_BEN，生成方案，不写文件。
创建训练师 Custom_AI_Portrait，显示名 ALEX，队伍只有一只等级 12、IV 0 的 PIKACHU，招式为 THUNDER_SHOCK。
使用 trainer.bind-art 绑定已保存素材集 battle_portrait 的 hiker 精灵。
绑定后再用 record.patch 将 money_mult 改为 9。三项放在同一方案中。
不要创建地图、NPC、图片或修改素材，不要改动任何其他训练师。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--copy-resource',action='store_true');p.add_argument('--recolor',action='store_true');p.add_argument('--result',type=Path,help='Revalidate an existing actual worker result without requesting another model run');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original);trainers_before=hashlib.sha256((original/'assets/trainers.json').read_bytes()).hexdigest()
    with tempfile.TemporaryDirectory(prefix='studio-ai-portrait-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name=='trainers.json':shutil.copy2(src,root/'assets/trainers.json')
            else:(root/'assets'/src.name).symlink_to(src)
        if not args.copy_resource:
            bundle=operations(root,out,lambda tool,target,**args:args)[0]['value'];studio_assets.save(root,bundle,'new')
        prompt=PROMPT
        if args.copy_resource:
            prompt=prompt.replace('使用 trainer.bind-art 绑定已保存素材集 battle_portrait 的 hiker 精灵。','先用 assets.copy-resource 将 YOUNGSTER_BEN 的训练师立绘（读取 resources.cards 确认）复制到新素材集 battle_portrait，精灵标识 hiker；再用 trainer.bind-art 绑定这张副本。').replace('三项放在同一方案中。','四项放在同一方案中。').replace('不要创建地图、NPC、图片或修改素材','不要创建地图、NPC 或生成新图片，不要修改原素材')
        if args.recolor:prompt=prompt.replace('不要创建地图、NPC、图片或修改素材','不要创建地图、NPC 或生成图片').replace('三项放在同一方案中。','所有操作放在同一方案中。').replace('四项放在同一方案中。','所有操作放在同一方案中。')+'\n额外使用 assets.recolor 将 battle_portrait 的调色板索引 1 改为 #245070，索引 3 改为 #88c8d0；其他颜色和全部像素结构不变。'
        studio.ROOT=root
        try:
            baseline=json.loads((root/'assets/trainers.json').read_text());initial=hashes(root);initial_trainers=(root/'assets/trainers.json').read_bytes()
            (out/'prompt.txt').write_text(prompt);job=json.loads(args.result.read_text()) if args.result else assistant.start(prompt,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
            assert initial==hashes(root) and initial_trainers==(root/'assets/trainers.json').read_bytes(),'worker wrote before save'
            assert not job.get('error'),job.get('error')
            plan=job['plan'];tools=[o['tool'] for o in plan['operations']];assert [t for t in tools if t not in ('assets.copy-resource','assets.recolor')]==['trainer.create','trainer.bind-art','record.patch'];assert tools.count('assets.copy-resource')==int(args.copy_resource);assert tools.count('assets.recolor')==int(args.recolor)
            rows=job['proposal']['drafts'];assert len(rows)==1+int(args.copy_resource or args.recolor);value=next(d['value'] for d in rows if d['table']=='trainers')
            assert value['id']=='Custom_AI_Portrait' and value['name']=='ALEX' and value['money_mult']==9
            assert value['pic']==studio_ow.name('battle_portrait','hiker')
            assert value['party']==[dict(species='PIKACHU',level=12,iv=0,moves=['THUNDER_SHOCK'])]
            if args.recolor:
                import copy,base64,studio_resource_copy
                original_bundle=studio_resource_copy.create(studio,'battle_portrait',dict(table='trainers',id='YOUNGSTER_BEN',sprite='hiker')) if args.copy_resource else bundle
                art=next(d for d in rows if d['table']=='assets');actual=art['value']
                assert len(actual['sprites'])==len(original_bundle['sprites'])
                for a,b in zip(actual['sprites'],original_bundle['sprites']):
                    assert all(a.get(k)==b.get(k) for k in ('id','width','height','frames','fps'))
                expected=copy.deepcopy(original_bundle['palette']);expected[1]='#245070';expected[3]='#88c8d0';assert actual['palette']==expected
                (out/'before.png').write_bytes(base64.b64decode(studio_resource_copy.preview(original_bundle).split(',')[1]))
                (out/'after.png').write_bytes(base64.b64decode(art['image'].split(',')[1]))
            content.save_batch(rows);saved=json.loads((root/'assets/trainers.json').read_text());assert saved[:-1]==baseline and saved[-1]==value
            (out/'plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2)+'\n')
        finally:studio.ROOT=original
    assert before==hashes(original) and trainers_before==hashlib.sha256((original/'assets/trainers.json').read_bytes()).hexdigest()
    report=dict(passed=True,copy_native_resource=args.copy_resource,recolor=args.recolor,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual Studio worker: create trainer, bind saved custom portrait, patch reward; exact party/portrait/reward verified and unchanged proposal saved in isolation. No separate battle run for this model output.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
