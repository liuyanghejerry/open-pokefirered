"""Exercise actual Studio Codex with building and maze operations in one map."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,base64,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from check_studio_assistant_world import hashes
PROMPT='''请先读取当前工具和 PalletTown 兼容预制件，生成方案，不写文件。
创建 Custom_AI_Landscape，使用 PalletTown 素材，32×28 格，填充原始 block 0x3001。
用 map.building 将“真新镇住宅”拉伸到矩形 [2,2,10,8]。
用 map.maze 在 [3,12,24,24] 创建森林迷宫，seed=42，floor=1。
三项放在同一方案中。保留矩形以外的地面；不加角色、传送、地区绑定或图片。'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-ai-landscape-') as tmp:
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
            plan=job['plan'];assert [op['tool'] for op in plan['operations']]==['map.create','map.building','map.maze']
            assert all(op['target']=='Custom_AI_Landscape' for op in plan['operations'])
            rows=job['proposal']['drafts'];assert len(rows)==1;v=rows[0]['value'];assert (v['width'],v['height'])==(32,28)
            for y in range(28):
                for x in range(32):
                    if not(2<=x<=10 and 2<=y<=8 or 3<=x<=24 and 12<=y<=24):assert v['blocks'][y*32+x]==0x3001
            info=studio.read_map('PalletTown');doors=set(info['door_tiles']);assert [(x,y) for y in range(28) for x in range(32) if v['blocks'][y*32+x]&1023 in doors]==[(6,8)]
            # Check an actual collision corridor from left to right, independent
            # of the abstract procedural mask and of the model's explanation.
            start=(3,15);goal=(24,19);seen={start};queue=[start]
            for x,y in queue:
                for q in ((x-1,y),(x+1,y),(x,y-1),(x,y+1)):
                    a,b=q
                    if 3<=a<=24 and 12<=b<=24 and not(v['blocks'][b*32+a]&0xc00) and q not in seen:seen.add(q);queue.append(q)
            assert goal in seen,'maze corridor disconnected'
            content.save_batch(rows);assert studio.read_map('Custom_AI_Landscape')['blocks']==v['blocks']
            (out/'plan.json').write_text(json.dumps(plan,ensure_ascii=False,indent=2)+'\n');(out/'preview.png').write_bytes(base64.b64decode(rows[0]['image'].split(',')[1]))
        finally:studio.ROOT=original
    assert before==hashes(original)
    report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_editor_resources_unchanged=True,scope='Actual worker creates map, stretches compatible house, generates seeded forest maze; checks outside preservation, single door, actual block-collision entrance/exit reachability and isolated save. No game input playthrough.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
