#!/usr/bin/env python3
from pathlib import Path
import argparse,subprocess,json,hashlib,copy
P=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def validate(rows):
 groups={n:[x for x in rows if x['case']==n]for n in dict.fromkeys(x['case']for x in rows)}
 assert len(groups)==10
 summary=[]
 for name,a in groups.items():
  end=next(x for x in a if x['last_render']==1);assert not end['active'] and end['field_hidden'] and not end['task_live']
  poll=next(x for x in a if x['before_script_mode']==2 and x['after_script_mode']==1);mark=next(x for x in a if x['after_script_marker'])
  assert poll['frame']==end['frame']+1 and poll['after_script_marker']==0
  assert mark['frame']==poll['frame']+1
  assert all(x['active'] and not x['field_hidden'] and x['task_live']for x in a if x['frame']<end['frame'])
  release=next((x for x in a if x['before_state']==1 and x['state']==0),None)
  if release:
   assert release['last_render']==3 and release['active'] and not release['field_hidden']
   assert release['offset']==release['before_offset']
   delta=2 if any(k in name for k in ['speed1','mid','speed7'])else 1
   assert end['frame']==release['frame']+delta
   if delta==2:
    gap=next(x for x in a if x['frame']==release['frame']+1);assert gap['last_render']==3 and gap['active'] and gap['delay']==0 and gap['offset']==release['offset']
   if name.startswith('QL_'):assert release['auto_delay']==50
  if name=='QL_EOS_only_no_wait':assert end['frame']==1 and end['auto_delay']==0
  if 'final_glyph'in name:assert a[0]['glyphs']==1 and a[0]['active'] and not a[0]['field_hidden']
  summary.append({'case':name,'WAIT_success':release['frame']if release else None,'EOS_FINISH':end['frame'],'native_success_poll':poll['frame'],'successor_bytecode':mark['frame']})
 return summary

def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args();assert not a.output.exists();a.output.mkdir()
 funcs=json.loads((P/'functions.json').read_text())
 for f in funcs:
  assert sha(f['text'].encode())==f['sha256']
  if a.reference:assert f['text']in(a.reference/f['source']).read_text()
 outputs=[];builds=[]
 for opt in ['O0','O2']:
  cmd=['cc','-std=gnu11','-'+opt,'-Wall',str(P/'driver.c'),'-o',str(a.output/('run-'+opt))];c=subprocess.run(cmd,capture_output=True,text=True);builds.append({'argv':cmd,'exit':c.returncode,'stderr':c.stderr});assert c.returncode==0,c.stderr
  r=subprocess.run([str(a.output/('run-'+opt))],capture_output=True);assert r.returncode==0;outputs.append(r.stdout);(a.output/('trace-'+opt+'.jsonl')).write_bytes(r.stdout)
 assert outputs[0]==outputs[1];rows=[json.loads(x)for x in outputs[0].splitlines()];summary=validate(rows)
 probes=[]
 mutations=[('early-active-clear','QL_terminal_pause_EOS_fast',53,'active',0),('early-hidden','QL_terminal_pause_EOS_fast',53,'field_hidden',1),('same-poll-EOS','QL_terminal_pause_EOS_fast',53,'last_render',1),('missing-retained-delay','QL_terminal_pause_EOS_mid',55,'last_render',1),('bytecode-on-native-success','QL_terminal_pause_EOS_fast',55,'after_script_marker',1),('final-glyph-is-inactive','QL_final_glyph_EOS_fast',1,'active',0),('auto50-is49','QL_terminal_pause_EOS_fast',53,'auto_delay',49)]
 for n,case,fr,k,v in mutations:
  bad=copy.deepcopy(rows);next(x for x in bad if x['case']==case and x['frame']==fr)[k]=v
  try:validate(bad)
  except(AssertionError,StopIteration):probes.append(n)
  else:raise AssertionError('false-pass '+n)
 result={'pin':'037335f4c725d7c9aecdac87066f2002b4bd7e14','literal_functions':len(funcs),'builds':builds,'run_exit':[0,0],'O0_O2_identical':True,'rows':len(rows),'trace_sha256':sha(outputs[0]),'cases':summary,'negative_controls_rejected':probes,'scope':'Admitted pre-existing field task case2; literal original RenderText/RenderFont/RunTextPrinters/field-task/native waitmessage/ScriptContext sequence. No real engine initialization, glyph pixels, DMA, whole VM or GBA ABI claim. Host successor is a counter leaf, never represented as original opcode. Unreachable ARM sentinel HALT macro disabled only for host compile.'}
 (a.output/'receipt.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({'rows':len(rows),'sha256':sha(outputs[0]),'cases':len(summary),'negative_controls':len(probes),'all_compile_run_exit':0}))
if __name__=='__main__':main()
