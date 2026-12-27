"""Actual model cancels one uncommitted NPC, retaining its manually moved sibling."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,copy,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio,studio_content_tools as content,studio_assistant as assistant
import studio_live_npc_fixture as fixture
from check_studio_assistant_world import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--replay',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-pending-cancel-ai-')as tmp:
  root=Path(tmp)/'firered';shutil.copytree(original/'assets',root/'assets');shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates');(root/'docs').symlink_to(original/'docs');subprocess.run(['git','init','-q',tmp],check=True);studio.ROOT=root
  try:
   seed=fixture.seed();content.save_batch(content.preview(seed)['drafts']);pending=content.preview(fixture.pending());created=content.preview(dict(operations=fixture.create_ops()),dict(drafts=pending['drafts']));events=next(d for d in created['drafts']if d['table']=='events');events['value']['objects'][1]['x']=10;context=dict(content.read_target('events',fixture.MAP),value=events['value'],drafts=created['drafts']);original_context=copy.deepcopy(context)
   (out/'fixture-plan.json').write_text(json.dumps(seed));(out/'context.json').write_text(json.dumps(context));prompt='取消尚未保存的 LOCALID_LIVE_0。只使用一项 npc.remove，target=Custom_Live_Npc，args={"local_id":"LOCALID_LIVE_0"}。保留 LOCALID_LIVE_1 的 object_id=2、手工位置(10,6)、外观与对话；保留素材和脚本草稿。不要保存文件，只给可审阅方案。';(out/'prompt.txt').write_text(prompt);initial=hashes(root);job=json.loads(a.replay.read_text())if a.replay else assistant.start(prompt,context)
   while job['running']:time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert initial==hashes(root);ops=job['plan']['operations'];assert len(ops)==1 and ops[0]['tool']=='npc.remove'and ops[0]['target']==fixture.MAP and json.loads(ops[0]['args_json'])==dict(local_id='LOCALID_LIVE_0');proposal=content.preview(job['plan'],context);assert proposal['drafts']==job['proposal']['drafts'];assert context==original_context;v=next(d['value']for d in proposal['drafts']if d['table']=='events');assert v['objects']==[events['value']['objects'][1]]and not v.get('retired_objects');content.save_batch(proposal['drafts']);assert studio.read_record('events',fixture.MAP)['value']==v;assert content.read_target('assets',fixture.BUNDLE)['value']==fixture.bundle();(out/'plan.json').write_text(json.dumps(job['plan']));(out/'saved-events.json').write_text(json.dumps(v,indent=2))
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=True,real_codex=True,live_model_call=not bool(a.replay),proposal_revalidated_unchanged=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual one-op pending NPC cancellation, unchanged sibling object_id2/manual x10 and resource drafts, no retirement or pre-save writes. Referenced sibling assets/script/text promoted and saved; unrelated existing-art refinement remains unsaved, not deleted.')
 (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
