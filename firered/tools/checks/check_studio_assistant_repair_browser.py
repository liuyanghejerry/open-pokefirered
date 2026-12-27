"""Replay one captured rejected plan, then use real Codex for automatic repair."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,sys
from pathlib import Path


def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--failed-job',type=Path,required=True);a=p.parse_args();original=Path(__file__).resolve().parents[1];real=shutil.which('codex');assert real
 job=json.loads(a.failed_job.read_text());assert job['error'] and job.get('plan',{}).get('operations')
 provider=a.output.resolve().parent/(a.output.name+'-provider');provider.mkdir(parents=True,exist_ok=False);seed=provider/'captured-plan.json';seed.write_text(json.dumps(job['plan']));trace=provider/'trace.jsonl'
 shim=provider/'codex';shim.write_text('''#!/usr/bin/env python3
import hashlib,json,os,subprocess,sys
from pathlib import Path
args=sys.argv[1:];prompt=sys.stdin.read();repair='\\nVALIDATION REPAIR (one final attempt):' in prompt
context=prompt.split('CURRENT EDITOR CONTEXT:\\n',1)[1].split('\\nRECENT CONVERSATION:',1)[0]
image=Path(args[args.index('--image')+1]);metadata=dict(actual_codex=repair,replayed_captured_plan=not repair,context_sha256=hashlib.sha256(context.encode()).hexdigest(),image_sha256=hashlib.sha256(image.read_bytes()).hexdigest())
with Path(os.environ['STUDIO_REPAIR_TRACE']).open('a') as f:f.write(json.dumps(metadata)+'\\n')
if repair:
 result=subprocess.run([os.environ['STUDIO_REAL_CODEX'],*args],input=prompt,text=True);sys.exit(result.returncode)
Path(args[args.index('-o')+1]).write_bytes(Path(os.environ['STUDIO_REPAIR_SEED']).read_bytes())
print(json.dumps(dict(type='turn.completed',usage={})))
''');shim.chmod(0o755)
 env={**os.environ,'PATH':str(provider)+os.pathsep+os.environ['PATH'],'STUDIO_REAL_CODEX':real,'STUDIO_REPAIR_SEED':str(seed),'STUDIO_REPAIR_TRACE':str(trace)}
 result=subprocess.run([sys.executable,str(original/'check_studio_assistant_focus_browser.py'),'--output',str(a.output),'--browser-script','test_studio_assistant_repair_browser.cjs'],env=env);assert result.returncode==0
 calls=[json.loads(s) for s in trace.read_text().splitlines()];assert len(calls)==2 and not calls[0]['actual_codex'] and calls[1]['actual_codex'];assert calls[0]['context_sha256']==calls[1]['context_sha256'];assert calls[0]['image_sha256']==calls[1]['image_sha256']
 report=a.output/'report.json';data=json.loads(report.read_text());data.update(provider_trace=str(trace.relative_to(a.output.resolve().parent)),one_replayed_rejection_then_one_live_model=True);report.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
if __name__=='__main__':main()
