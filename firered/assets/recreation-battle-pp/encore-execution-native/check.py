#!/usr/bin/env python3
import argparse,hashlib,json
from pathlib import Path
HERE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description='Compare actual original-C output with its frozen original-C observation trace, then check representative observed fields; these constants are not a second model of Encore.')
parser.add_argument('--trace',type=Path,default=HERE/'trace.jsonl')
args=parser.parse_args();raw=args.trace.read_bytes()
provenance=json.loads((HERE/'provenance.json').read_text())
assert hashlib.sha256(raw).hexdigest()==provenance['trace_sha256'],'reproduced C output differs from frozen C output'
rows=[json.loads(line)for line in raw.decode().splitlines()];by={r['case']:r for r in rows};assert len(rows)==len(by)==38
recover=by['single-same-turn-recover'];assert (recover['current_move'],recover['chosen_move'],recover['curr_slot'],recover['chosen_slot'])==(105,105,1,1)
assert (recover['selection_move'],recover['selection_slot'])==(150,2)
assert recover['rng_values']==[2929] and recover['rng_after']==0x0b71c18b
for name in ['single-encore-slot-overwritten','single-encore-moved-to-other-slot']:
 r=by[name];assert (r['current_move'],r['curr_slot'],r['encore_move'],r['encore_slot'],r['encore_timer'])==(33,1,0,0,0)
assert by['single-duplicate-first-slot']['encore_slot']==0
r=by['single-duplicate-first-zero-pp'];assert not r['applied'] and r['rng_values']==[]
for name in ['single-natural-charge-priority','single-natural-recharge-priority']:
 assert by[name]['action_target_calls']==0
r=by['single-all-pp-zero-struggle'];assert (r['current_move'],r['hit_marker'])==(165,2048) and not r['applied']
r=by['double-random-two-stage-seed1'];assert (r['stored_target'],r['final_target'],r['rng_values'])==(1,3,[16838,44065,53998])
r=by['double-random-follow-me-late-reroll'];assert (r['stored_target'],r['final_target'],r['rng_values'])==(3,1,[16838,44065])
r=by['double-selected-lightning-rod'];assert r['stored_target']==r['final_target']==3 and r['lightning_rod'][3]==1 and r['ability_records']==1
for name,called in [('metronome-calls-hyper-beam-identity',63),('metronome-calls-skull-bash-identity',130)]:
 r=by[name];assert r['current_move']==called and r['chosen_move']==118
for name,called in [('source-derived-metronome-encore-vs-hyper-lock',63),('source-derived-metronome-encore-vs-skull-lock',130)]:
 r=by[name];assert r['encore_move']==118 and r['encore_slot']==1 and r['current_move']==r['chosen_move']==called and r['action_target_calls']==0
assert by['jump-called-true-keeps-chosen']['chosen_move']==118
assert by['jump-called-false-rewrites-chosen']['chosen_move']==63
print(json.dumps({'verified':True,'cases':len(rows),'trace_sha256':hashlib.sha256(raw).hexdigest(),'complete_original_functions':provenance['functions'],'scope':provenance['scope']},indent=2))
