"""Exercise actual Studio Codex copying and mounting a complete multi-palette house."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='请读取当前工具和 PalletTown 的预制件，生成方案，不写文件。\n用 assets.copy-pattern 将完整“真新镇住宅”复制到新素材集 ai_house，保留其原始 block 属性、颜色和尺寸。\n创建 Custom_AI_House，使用 PalletTown 素材，20×18 格，填充原始 block 0x3001。\n将 ai_house 挂载到新地图，并用 map.stamp 把 ai_house:selection 放在 (2,2)。\n只执行这四项；不要添加 NPC、出口、地区绑定或生成图片。'
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-ai-house-') as tmp:
        repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True)
        shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'))
        for name in ('docs','crates'):(root/name).symlink_to(original/name)
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            else:(root/'assets'/src.name).symlink_to(src)
        studio.ROOT=root
        try:
            initial=hashes(root);(out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,{});phase=None
            while job['running']:
                if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
                time.sleep(1);job=assistant.get(job['id'])
            (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n');assert initial==hashes(root),'worker wrote before save';assert not job.get('error'),job.get('error')
            plan=job['plan'];assert sorted(op['tool'] for op in plan['operations'])==sorted(['assets.copy-pattern','map.create','map.mount','map.stamp'])
            rows=job['proposal']['drafts'];assert len(rows)==2
            asset=next(d['value'] for d in rows if d['table']=='assets');v=next(d['value'] for d in rows if d['table']=='maps')
            assert asset['id']=='ai_house' and asset['extra_palettes'];assert (v['width'],v['height'])==(20,18)
            pattern=next(p['pattern'] for p in studio.read_map('PalletTown')['prefabs']['items'] if p['name']=='真新镇住宅')
            assert asset['source_resource']['blocks']==pattern['cells'];assert (asset['prefabs'][0]['width'],asset['prefabs'][0]['height'])==(5,5)
            content.save_batch(rows);saved=studio.read_map('Custom_AI_House')
            from PIL import Image
            import io
            for key in ('atlas','foreground_atlas'):
                im=Image.open(io.BytesIO(base64.b64decode(saved[key].split(',')[1]))).convert('RGBA')
                crop=lambda n:im.crop((n%16*16,n//16*16,n%16*16+16,n//16*16+16)).tobytes()
                for y in range(18):
                    for x in range(20):
                        value=saved['blocks'][y*20+x]
                        if 2<=x<7 and 2<=y<7:
                            old=pattern['cells'][(y-2)*5+x-2];assert value&0xfc00==old&0xfc00;assert crop(value&1023)==crop(old&1023)
                        else:assert value==0x3001
            (out/'plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2)+'\n')
            (out/'preview.png').write_bytes(base64.b64decode(next(d['image'] for d in rows if d['table']=='maps').split(',')[1]))
        finally:studio.ROOT=original
    assert before==hashes(original)
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_editor_resources_unchanged=True,scope='Actual Codex copies complete native multi-palette house, creates map, mounts and stamps prefab. Unchanged proposal saved in isolation; all 25 cells match native composite/foreground pixels and attributes; outside unchanged. No game input run for this model output.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
