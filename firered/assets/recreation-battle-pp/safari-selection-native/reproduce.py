#!/usr/bin/env python3
"""Recompile a bounded literal original-C selection witness. No game/Cargo/network."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parent
EXPECTED='d353eb3b459d9e87d57dcc3be3eba68bdac8896f213877edae5330845774b6fb'
def sha(b):return hashlib.sha256(b).hexdigest()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--output',type=Path,required=True);ap.add_argument('--reference',type=Path);a=ap.parse_args()
 if a.output.exists():raise SystemExit('fresh receipt required; preserve old runs')
 m=json.loads((HERE/'literal-manifest.json').read_text());assert len(m['functions'])==25
 assert (HERE/'original-functions.c').read_text()=='\n\n'.join(x['text']for x in m['functions'])+'\n'
 assert (HERE/'original-random.c').read_text()==m['random']['text']+'\n'
 records=m['functions']+[m['random']]+m['declarations']+m['script_fragments']
 for x in records:assert sha(x['text'].encode())==x['sha256']
 if a.reference:
  assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==m['reference_commit']
  for x in records:assert '\n'.join((a.reference/x['source']).read_text().splitlines()[x['start_line']-1:x['end_line']])==x['text'],x['source']
  for x in m['headers']:assert (HERE/x['file']).read_bytes()==(a.reference/x['source']).read_bytes()
 runs=[]
 with tempfile.TemporaryDirectory(prefix='original-safari-selection-')as d:
  for opt in ['0','2']:
   exe=Path(d)/('oracleO'+opt);c=subprocess.run(['cc','-std=gnu11','-O'+opt,str(HERE/'driver.c'),'-o',str(exe)],capture_output=True);assert c.returncode==0,c.stderr.decode();p=subprocess.run([str(exe)],capture_output=True);assert p.returncode==0,p.stderr.decode();assert sha(p.stdout)==EXPECTED
   rows=[json.loads(s)for s in p.stdout.splitlines()];assert len(rows)==1290
   groups={}
   for x in rows:groups.setdefault((x['seed'],x['capacity_full'],x['bait_rock_mode']),[]).append(x)
   assert len(groups)==30
   for (_,full,_),g in groups.items():
    assert len(g)==43 and g[0]['rng_calls']==0
    assert g[14]['rng_calls']==5 and g[14]['capacity_checks']==0 and g[14]['enemy_has_frozen_action']
    assert all(x['rng_calls']==5 and x['rng_state']==g[14]['rng_state']for x in g[14:])
    if full:
     assert g[16]['refusals']==1 and g[33]['refusals']==2
     assert all(x['chosen'][1]==g[14]['chosen'][1]for x in g[14:])
     assert not any(x['next_is_turn_order']for x in g)
    else:assert g[-1]['next_is_turn_order'] and g[-1]['refusals']==0
   assert {x['chosen'][1]for x in rows if x['frame']==14}=={3,4}
   runs.append({'optimization':'O'+opt,'compile_exit':0,'run_exit':0,'rows':len(rows),'trace_sha256':sha(p.stdout)})
 result={'status':'literal_original_selection_prechooses_enemy_before_capacity_refusal','runs':runs,'reference_commit':m['reference_commit'],'source_text_checked':bool(a.reference),'literal_functions':26,'scenarios':30,'conclusion':'Each admitted selection has four AI simulatedRNG draws plus one Safari flee draw before player A. Full-box rejection and paragraph ACK/retry add zero AI draws and retain the already-confirmed opponent action.','scope':'Declared Safari two-bank initial selection, touched-field host types/transport and paragraph leaves; excludes VBlank/init/pre-intro RNG, native graphics/text timing, capture execution and full native struct/pointer ABI.','no_cargo':True,'no_game_launch':True};a.output.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
