"""Verify real Codex proposes asset removal without writes, then save in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取当前内容工具、素材集 remove_ai_unused 和道具 POTION。请在同一方案中将 POTION 的 icon 字段恢复为原生 potion（用 record.patch），然后用 record.remove 删除 assets:remove_ai_unused。只生成这两项操作，不写文件，不修改其他字段或素材。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;source=original/'assets/editor/tilesets.json';before=hashlib.sha256(source.read_bytes()).hexdigest()
    with tempfile.TemporaryDirectory(prefix='studio-ai-asset-removal-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            elif src.name in ('items.json','item_icons.json'):shutil.copy2(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            for key in ('remove_ai_unused','remove_ai_keep'):
                plan={'operations':[dict(tool='assets.copy-resource',target=key,args_json=json.dumps(dict(table='items',id='POTION',sprite='icon',name=key)))]}
                content.save_batch(content.preview(plan)['drafts'])
            content.save_batch(content.preview({'operations':[dict(tool='item.bind-art',target='POTION',args_json=json.dumps(dict(asset='remove_ai_unused',sprite='icon')))]})['drafts'])
            keep=studio.studio_assets.read(root,'remove_ai_keep');initial=hashes(root)
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root),'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==2 and {(o['tool'],o['target']) for o in ops}=={('record.remove','assets:remove_ai_unused'),('record.patch','items:POTION')}
            drafts=job['proposal']['drafts'];assert len(drafts)==2 and next(d['value'] for d in drafts if d['table']=='assets')=={'_studio_delete':True}
            content.save_batch(drafts)
            assert studio.studio_assets.read(root,'remove_ai_keep')==keep
            assert studio.read_record('items','POTION')['value']['icon']=='potion'
            assert 'remove_ai_unused' not in [v['id'] for v in studio.studio_assets.library(root)['tilesets']]
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert hashlib.sha256(source.read_bytes()).hexdigest()==before
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker restores a native item icon and removes its old custom asset in one unchanged batch; no pre-save writes and unrelated assets preserved.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
