"""Actual Codex authors lifecycle hooks for an existing browser-only map/text draft."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,shutil,subprocess,tempfile,time
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_assistant as assistant
from studio_lifecycle_fixture import plan
from check_studio_assistant_script_catalog import hashes
PROMPT='''先读取工具及当前未保存上下文。用户已创建 Custom_Lifecycle 地图与 Studio_Lifecycle_Text 文本。现在生成恰好六个操作，不重建地图或文本、不写文件或保存：
1 script.program map-scripts:Studio_Lifecycle_Load，根标签 Studio_Lifecycle_Load：addvar VAR_STUDIO_LOAD_COUNT 1；msgbox Studio_Lifecycle_Text MSGBOX_DEFAULT；end。
2 script.program map-scripts:Studio_Lifecycle_Resume，根标签 Studio_Lifecycle_Resume：copyvar VAR_STUDIO_RESUME_ORDER VAR_STUDIO_LOAD_COUNT；addvar VAR_STUDIO_RESUME_COUNT 1；setvar VAR_STUDIO_WARP_READY 1；end。
3 script.program Studio_Lifecycle_Warp，根标签 Studio_Lifecycle_Warp：copyvar VAR_STUDIO_WARP_ORDER VAR_STUDIO_RESUME_COUNT；addvar VAR_STUDIO_WARP_COUNT 1；end。
4 map.bind-script 给 Custom_Lifecycle 的 on_load 绑定 Studio_Lifecycle_Load。
5 map.bind-script 给 Custom_Lifecycle 的 on_resume 绑定 Studio_Lifecycle_Resume。
6 map.set-conditions 给 Custom_Lifecycle 的 on_warp_into_map 设置一行：var VAR_STUDIO_WARP_READY，value 字符串1，script Studio_Lifecycle_Warp。
所有指令参数写字符串，输出可应用方案，保留其他内容。'''
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-ai-lifecycle-') as tmp:
  repo=Path(tmp);root=repo/'firered';(root/'assets').mkdir(parents=True);subprocess.run(['git','init','-q',str(repo)],check=True);shutil.copytree(original/'tools',root/'tools',ignore=shutil.ignore_patterns('__pycache__'));shutil.copytree(original/'crates',root/'crates')
  (root/'docs').symlink_to(original/'docs')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  studio.ROOT=root
  try:
   staged=content.preview(dict(operations=plan()['operations'][:2]));context=dict(drafts=staged['drafts']);(out/'context.json').write_text(json.dumps(context,ensure_ascii=False,indent=2));initial=hashes(root);(out/'prompt.txt').write_text(PROMPT);job=assistant.start(PROMPT,context);phase=None
   while job['running']:
    if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
    time.sleep(1);job=assistant.get(job['id'])
   (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2));assert not job.get('error'),job.get('error');assert hashes(root)==initial;assert len(job['plan']['operations'])==6
   assert {('maps','Custom_Lifecycle'),('texts','Studio_Lifecycle_Text')}<={(d['table'],d['id']) for d in job['proposal']['drafts']};content.save_batch(job['proposal']['drafts'])
   assert studio.read_record('map-bindings','Custom_Lifecycle')['value']['on_resume']=='Studio_Lifecycle_Resume'
  finally:studio.ROOT=original
 assert before==hashes(original);report=dict(passed=True,real_codex=True,proposal_saved_unchanged=True,source_assets_unchanged=True,scope='Actual Codex six-operation lifecycle continuation on manually staged map/text; parent and text carried to atomic group.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
