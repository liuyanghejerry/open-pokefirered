#!/usr/bin/env python3
import argparse,hashlib,json,subprocess,tempfile
from collections import defaultdict
from pathlib import Path
HERE=Path(__file__).resolve().parent
EXPECTED='8344581414bc3bcf404bd907fd625c7fce2ec3b81ebfa9ba7e4925d213c9fe40'
def sha(b):return hashlib.sha256(b).hexdigest()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args()
 if a.output.exists():raise SystemExit('fresh output required; prior evidence immutable')
 m=json.loads((HERE/'literal-manifest.json').read_text());sourceonly=json.loads((HERE/'source-only-general-animation-contract.json').read_text());assert len(m['functions'])==48 and len(sourceonly['functions'])==8
 assert(HERE/'original-functions.c').read_text()=='\n\n'.join(x['text']for x in m['functions'])+'\n'
 records=m['functions']+[m['random']]+m['declarations']+m['extra_action_macros']+m['script_fragments']+sourceonly['functions']
 for x in records:assert sha(x['text'].encode())==x['sha256']
 if a.reference:
  assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==m['reference_commit']
  for x in records:assert '\n'.join((a.reference/x['source']).read_text().splitlines()[x['start_line']-1:x['end_line']])==x['text'],x['source']
  for x in m['headers']:assert(HERE/x['file']).read_bytes()==(a.reference/x['source']).read_bytes()
 runs=[];summary=[]
 with tempfile.TemporaryDirectory(prefix='native-safari-callback-')as tmp:
  for opt in['0','2']:
   exe=Path(tmp)/('oracleO'+opt);p=subprocess.run(['cc','-std=gnu11','-finstrument-functions','-O'+opt,str(HERE/'driver.c'),'-o',str(exe)],capture_output=True);assert p.returncode==0,p.stderr.decode();r=subprocess.run([str(exe)],capture_output=True);assert r.returncode==0,r.stderr.decode();assert sha(r.stdout)==EXPECTED
   rows=[json.loads(s)for s in r.stdout.splitlines()];assert len(rows)==4477;groups=defaultdict(list)
   for x in rows:
    if x['row']!='literal-function-entries':groups[(x['case'],x['clock'])].append(x)
   assert len(groups)==60
   coverage={x['name']:x['calls']for x in rows if x['row']=='literal-function-entries'};assert len(coverage)==49 and coverage['Cmd_finishturn']==0 and sum(v>0 for v in coverage.values())==48
   for(case,clock),group in groups.items():
    state=[x for x in group if x['row']=='state'];draw=[x for x in group if x['row']=='draw'and x['domain']=='engine'];assert len(draw)>=5
    assert all(x['frame']==2 and x['callback_entry']=='Selection'and x['active_battler']==1 for x in draw[:5]);assert [x['ai_flags']for x in draw[:5]]==[0,0,0,0,1];assert draw[4]['ai_logic']==30
    if clock==0:assert not any(x['domain']=='VBlank'for x in group if x['row']=='draw')
    else:assert any(x['domain']=='VBlank'for x in group if x['row']=='draw')
    if case in['idle-no-player-choice','full344-wait-A-retry-ball-twice']:assert len(draw)==5 and state[-1]['af_count']==0 and state[-1]['ball_count']==30
    if state[-1]['outcome']in[4,6,7,8]:assert state[-1]['turn_counter']==0 and state[-1]['native_main'].startswith('Terminal')
    if state[-1]['outcome']in[7,8]:assert state[-1]['af_count']==2 and state[-1]['native_attacker']==0 and len(draw)==5
    if state[-1]['outcome']==4:assert state[-1]['af_count']==0
    if state[-1]['outcome']==6:assert state[-1]['af_count']==1
    if clock==0:summary.append({'case':case,'end_frame':state[-1]['frame'],'native_main':state[-1]['native_main'],'outcome':state[-1]['outcome'],'AF':state[-1]['af_count'],'non_VBlank_draws':len(draw),'draw_locations':[{'callback':x['frame'],'callback_entry':x['callback_entry'],'active_battler':x['active_battler'],'native_attacker':x['native_attacker'],'ai_flags':x['ai_flags'],'ai_logic':x['ai_logic'],'returned':x['returned'],'rng_state':x['state']}for x in draw]})
   runs.append({'optimization':'O'+opt,'compile_exit':0,'run_exit':0,'rows':len(rows),'trace_sha256':sha(r.stdout)})
 result={'status':'complete_literal_prototype_reproduced','reference_commit':m['reference_commit'],'source_text_checked':bool(a.reference),'runs':runs,'declared_scenarios':20,'clock_profiles':3,'functions_compiled':49,'functions_actually_entered':48,'compiled_but_not_entered':['Cmd_finishturn'],'source_only_unexecuted_general_animation_functions':8,'scope':'Original selection/action-entry/scheduler terminal prototype with explicit script-tail admissions and bounded DMA/transport/renderer/species/clock leaves. Not whole capture/text/animation VM or retail CPU/interrupt clock.','no_product_source_edits':True,'no_cargo':True,'no_game_launch':True,'clock0_examples':summary[:20]};a.output.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items()if k!='clock0_examples'}))
if __name__=='__main__':main()
