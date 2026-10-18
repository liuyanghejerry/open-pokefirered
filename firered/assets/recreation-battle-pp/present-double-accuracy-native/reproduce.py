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
 p=json.loads((R/'provenance.json').read_text());source=(R/'present-accuracy.original.c').read_bytes();expected=(R/'trace.jsonl').read_bytes()
 assert sha(source)==p['source_sha256'] and sha(expected)==p['trace_sha256']
 inventory=json.loads((R/'functions.json').read_text());available=literal_hashes(source.decode())
 items=inventory['base_literal_sources']+inventory['additional_literal_sources']
 for entry in items:assert entry['sha256'] in available[entry['symbol']],entry
 assert len(items)==17
 with tempfile.TemporaryDirectory(prefix='firered-present-prefix-')as tmp:
  binary=Path(tmp)/'original'
  subprocess.run(['cc','-std=c99','-O0','-Wall','-Wextra','-Wno-unused-parameter','-Werror',str(R/'present-accuracy.original.c'),'-o',str(binary)],check=True)
  actual=subprocess.check_output([str(binary)])
 assert actual==expected
 rows=[json.loads(line) for line in actual.splitlines()];assert len(rows)==p['rows']
 assert all(r['rng_calls']==1 and bool(r['miss'])==(r['roll']>r['native_hit_cutoff']) for r in rows)
 assert {r['actor'] for r in rows}=={0,1,2,3}
 assert {r['attacker_ability'] for r in rows}=={0,14,55}
 assert {r['item'] for r in rows}=={0,179,221}
 print(json.dumps({'status':'verified','rows':len(rows),'trace_sha256':p['trace_sha256'],'scope':p['scope']}))
if __name__=='__main__':main()
