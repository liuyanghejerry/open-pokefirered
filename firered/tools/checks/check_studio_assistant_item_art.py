"""Actual Studio Codex worker creates an independently illustrated item."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
import studio_ow
from check_studio_assistant_world import hashes
PROMPT='''读取当前工具和道具模板 POTION，生成方案，不写文件。
先用 assets.copy-resource 将 POTION 的道具图标（读取 resources.cards 确认）复制到新素材集 ai_potion_art，精灵标识 icon。
使用 item.create 从 POTION 创建新道具 AI_ART_POTION，显示名 Blue Tonic，回复量 35。
用 item.bind-art 将 ai_potion_art 的 icon 绑定给 AI_ART_POTION。
绑定后用 record.patch 将新道具价格改为 450。全部放进同一方案，不改原道具，不创建地图或其他内容。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT
    digest=lambda:{name:hashlib.sha256((original/'assets'/name).read_bytes()).hexdigest() for name in ('items.json','item_icons.json','editor/tilesets.json')}
    before=digest()
    with tempfile.TemporaryDirectory(prefix='studio-ai-item-art-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in ('items.json','item_icons.json'):shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            baseline=json.loads((root/'assets/items.json').read_text());initial=hashes(root);raw={n:(root/'assets'/n).read_bytes() for n in ('items.json','item_icons.json')}
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
            assert not job.get('error'),job.get('error')
            assert initial==hashes(root) and all((root/'assets'/n).read_bytes()==r for n,r in raw.items()),'worker wrote before save'
            tools=[o['tool'] for o in job['plan']['operations']];assert sorted(tools)==sorted(['assets.copy-resource','item.create','item.bind-art','record.patch']),tools
            rows=job['proposal']['drafts'];assert len(rows)==2
            value=next(d['value'] for d in rows if d['table']=='items')
            assert value['name']=='AI_ART_POTION' and value['display']=='Blue Tonic' and value['heal']==35 and value['price']==450
            assert value['behavior']=='POTION' and value['icon']==studio_ow.name('ai_potion_art','icon')
            content.save_batch(rows);saved=json.loads((root/'assets/items.json').read_text());assert saved[:-1]==baseline and saved[-1]==value
            resources=studio.read_record('items','AI_ART_POTION')['resources'];(out/'icon.png').write_bytes(base64.b64decode(resources['cards'][0]['image'].split(',')[1]))
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert before==digest()
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Actual worker copies native item icon, creates independent item, binds art, patches price and saves unchanged proposal in isolation; no separate bag rendering for model output')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
