"""Verify real Codex proposes asset removal without writes, then save in isolation."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,argparse,hashlib,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''读取当前工具和素材集 pixel_cleanup。删除 unused_tile 图块，并删除 animation 精灵的第 2 帧（从 0 开始编号为 1）。请使用 assets.remove-item 和 assets.remove-frame，两项放在同一方案，保留其他素材、调色板和帧顺序。仅生成方案，不写文件。'''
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
            bundle=dict(version=1,id='pixel_cleanup',name='Pixel cleanup',palette=['#000000','#abcdef']+['#ffffff']*14,tiles=[dict(id='unused_tile',name='Unused',pixels=[1]*64),dict(id='keep_tile',name='Keep',pixels=[2]*64)],metatiles=[],prefabs=[],sprites=[dict(id='animation',name='Animation',width=16,height=16,frames=[[i]*256 for i in (1,2,3)]),dict(id='keep_sprite',name='Keep sprite',width=16,height=16,frames=[[1]*256])])
            studio.studio_assets.save(root,bundle,'new');initial=hashes(root)
            expected=copy.deepcopy(bundle);expected['tiles']=expected['tiles'][1:];del expected['sprites'][0]['frames'][1]
            (out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error')
            assert initial==hashes(root),'worker wrote before save'
            ops=job['plan']['operations'];assert len(ops)==2 and {o['tool'] for o in ops}=={'assets.remove-item','assets.remove-frame'}
            drafts=job['proposal']['drafts'];assert len(drafts)==1 and drafts[0]['value']==expected
            content.save_batch(drafts)
            assert studio.studio_assets.read(root,'pixel_cleanup')['value']==expected
            (out/'plan.json').write_text(json.dumps(job['plan'],ensure_ascii=False,indent=2))
        finally:studio.ROOT=original
    assert hashlib.sha256(source.read_bytes()).hexdigest()==before
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_unchanged=True,scope='Real worker uses typed item/frame deletion, preserves every unrelated field and remaining frame order, no pre-save writes, unchanged proposal saved in isolation.')
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
if __name__=='__main__':main()
