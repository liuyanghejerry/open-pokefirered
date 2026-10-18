#!/usr/bin/env python3
"""Recompile original Present prefix functions without ROM/upstream/Rust."""
from pathlib import Path
from collections import Counter,defaultdict
import hashlib,json,re,subprocess,tempfile
R=Path(__file__).resolve().parent
sha=lambda data:hashlib.sha256(data).hexdigest()
def literal_hashes(source):
 result=defaultdict(set)
 for m in re.finditer(r'^(?:static )?(?:void|u8|u16|bool8) (\w+)\([^;\n]*\)[^\n]*\n\{',source,re.M):
  depth=0
  for end in range(source.index('{',m.start()),len(source)):
   if source[end]=='{':depth+=1
   elif source[end]=='}':
    depth-=1
    if depth==0:break
  result[m[1]].add(sha(source[m.start():end+1].encode()))
 for name,pattern in [('gTypeEffectiveness',r'^const u8 gTypeEffectiveness\[336\] =\n\{.*?\n\};'),('sAccuracyStageRatios',r'^static const struct StatFractions sAccuracyStageRatios\[\] =\n\{.*?\n\};')]:
  m=re.search(pattern,source,re.M|re.S);assert m;result[name].add(sha(m.group().encode()))
 return result

def main():
 p=json.loads((R/'provenance.json').read_text());source=(R/'present-prefix.original.c').read_bytes();expected=(R/'trace.jsonl').read_bytes()
 assert sha(source)==p['source_sha256'] and sha(expected)==p['trace_sha256']
 inventory=json.loads((R/'functions.json').read_text());available=literal_hashes(source.decode())
 items=inventory['base_literal_sources']+inventory['additional_literal_sources']
 for entry in items:assert entry['sha256'] in available[entry['symbol']],entry
 assert len(items)==17
 with tempfile.TemporaryDirectory(prefix='firered-present-prefix-')as tmp:
  binary=Path(tmp)/'original'
  subprocess.run(['cc','-std=c99','-O0','-Wall','-Wextra','-Wno-unused-parameter','-Werror',str(R/'present-prefix.original.c'),'-o',str(binary)],check=True)
  actual=subprocess.check_output([str(binary)])
 assert actual==expected
 rows=[json.loads(line) for line in actual.splitlines()];assert len(rows)==6672
 stages=Counter(r['stage']for r in rows)
 for stage in ['after-native-accuracy','usedmove-controller-pending','pp-command-blocked-by-printer','admitted-printer-ack','physical-pp-controller-pending','admitted-pp-ack']:assert stages[stage]==980
 assert stages['after-native-typecalc']==stages['after-native-present-choice']==392
 assert stages['pressure-physical-slot-after-choice']==8
 for r in rows:
  assert r['target']==1-r['actor'] and r['current_slot']==3 and r['pp'][0]==9
  if r['stage']=='after-native-accuracy':
   assert r['rng_calls']==(1 if r['gate']in(0,2)else 0)
   if r['gate']==4:assert r['miss_type']==0 and r['flags']==1
   if r['gate']==3:assert r['miss_type']==1 and r['flags']==1
   if r['gate']==2 and r['profile']in(2,3,6):assert r['miss_type']==3 and r['last_ability']==25
  if r['stage']in('usedmove-controller-pending','pp-command-blocked-by-printer'):
   assert r['pp'][3]==7 and r['exec']==1<<r['actor'] and r['string_id']==4 and r['printed_on']==r['actor']
  if r['stage']=='physical-pp-controller-pending':assert r['pp'][3]==6 and r['pp_request']==12 and r['pp_packet']==6
  if r['stage']=='after-native-present-choice':
   bucket=(r['rng_state']>>16)&255;assert bucket==r['intended_bucket'] and r['rng_calls']==(2 if r['gate']==0 else 1)
   if bucket>=204:
    assert r['power']==777 and r['raw_damage']==-37 and r['branch']==('FullHp'if r['full']else'Heal')
    flags=[0,8,9,1,0,4,5][r['profile']]
    assert r['flags']==(flags if r['full']else flags&~8)
   else:assert r['power']==(40 if bucket<102 else 80 if bucket<178 else 120) and r['branch']=='Damage'
  if r['stage']=='pressure-physical-slot-after-choice':assert r['pp'][3]==max(0,r['initial_pp']-2) and r['pp_packet']==r['pp'][3]
 print(json.dumps({'status':'verified','rows':len(rows),'stages':dict(stages),'trace_sha256':p['trace_sha256'],'scope':p['scope']}))
if __name__=='__main__':main()
