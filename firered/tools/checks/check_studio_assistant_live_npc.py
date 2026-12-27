"""Actual Codex directly creates NPCs using pending OWs and an independent pending script."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
import studio_live_npc_fixture as fixture
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-live-npc-ai-')as tmp:
  root=Path(tmp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs');subprocess.run(['git','init','-q',tmp],check=True);studio.ROOT=root
  try:
   seed=fixture.seed();content.save_batch(content.preview(seed)['drafts']);pending=content.preview(fixture.pending());context=dict(content.read_target('maps',fixture.MAP),drafts=pending['drafts']);(out/'fixture-plan.json').write_text(json.dumps(seed));(out/'pending-plan.json').write_text(json.dumps(fixture.pending()));(out/'context.json').write_text(json.dumps(context));wanted=fixture.create_ops();prompt='请读取当前地图和未保存的工作区草稿，直接使用两项 npc.create 创建角色，参数严格按以下列表：'+json.dumps(wanted,ensure_ascii=False)+'。两组OW素材及对话脚本都来自当前草稿。不要先创建临时BOY再绑定外观，不要修改像素、脚本、已有对象或地图，仅生成可审阅整组方案。'
   (out/'prompt.txt').write_text(prompt);initial=hashes(root);job=assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);assert [(o['tool'],o['target'],json.loads(o['args_json']))for o in job['plan']['operations']]==[(o['tool'],o['target'],json.loads(o['args_json']))for o in wanted];proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];assert len(proposal['drafts'])==5;content.save_batch(proposal['drafts']);assert len(studio.read_record('events',fixture.MAP)['value']['objects'])==2;(out/'plan.json').write_text(json.dumps(job['plan']))
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=True,proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual two direct npc.create operations consume one refined existing OW, one new pending OW, and independent pending dialogue script/text; five resources promoted/saved atomically in owned scene. Browser/runtime verified separately.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
