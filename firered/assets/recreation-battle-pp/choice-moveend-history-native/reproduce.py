#!/usr/bin/env python3
"""Normal local C compatibility fixture; no network, game mutation, or Cargo."""
from pathlib import Path
import argparse,hashlib,json,re,subprocess,tempfile,sys
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def extract(text,name):
 matches=list(re.finditer(r'(?m)^(?:static )?[^\n;]*\b'+re.escape(name)+r'\([^;\n]*\)\n\{',text))
 if len(matches)!=1:raise RuntimeError(f'{name}: expected one complete literal definition, found {len(matches)}')
 st=matches[0].start();i=text.index('{',st)+1;d=1
 while d:
  d+=(text[i]=='{')-(text[i]=='}');i+=1
 return text[st:i]
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path);args=ap.parse_args()
 manifest=json.loads((HERE/'provenance.json').read_text());expected=(HERE/'trace.jsonl').read_bytes()
 for name,h in manifest['files'].items():
  actual=sha((HERE/name).read_bytes())
  if actual!=h:raise RuntimeError(f'input hash mismatch: {name}: {actual} != {h}')
 funcs=json.loads((HERE/'functions.json').read_text());oracle=(HERE/'oracle.c').read_text()
 for name,f in funcs.items():
  if sha(extract(oracle,name).encode())!=f['sha256']:raise RuntimeError(f'literal function mismatch in oracle: {name}')
  if args.reference:
   body=extract((args.reference/f['path']).read_text(),name)
   if sha(body.encode())!=f['sha256']:raise RuntimeError(f'pinned reference function differs: {name}')
 if (HERE/'original-move-table.h').read_text().rstrip() not in oracle:raise RuntimeError('complete move table missing from oracle')
 rows=[json.loads(line) for line in expected.splitlines()]
 if len(rows)!=manifest['trace']['rows'] or len({r['case'] for r in rows})!=len(rows):raise RuntimeError('trace rows/unique cases differ')
 for r in rows:
  for stage in ['before_choice','native_return_0','after_update_last','after_action_finished']:
   d=r[stage]
   for name,bits in [('last_landed',16),('last_hit_by_type',16),('last_hit_by',8)]:
    if len(d[name])!=4 or any(type(x)!=int or not 0<=x<2**bits for x in d[name]):raise RuntimeError(f'{r["case"]}/{stage}/{name}: invalid raw native bank')
 result={'status':'pass','rows':len(rows),'trace_sha256':sha(expected),'literal_functions':len(funcs),'reference_checked':bool(args.reference),'variants':[]}
 with tempfile.TemporaryDirectory(prefix='firered-choice-history-') as d:
  for opt in ['-O0','-O2']:
   exe=Path(d)/('oracle'+opt[1:]);command=['cc','-std=gnu11',opt,'-w','-I',str(HERE),str(HERE/'oracle.c'),'-o',str(exe)]
   c=subprocess.run(command,capture_output=True)
   if c.returncode:raise RuntimeError(f'normal C compile {opt} exit{c.returncode}: {c.stderr.decode(errors="replace")}')
   r=subprocess.run([str(exe)],capture_output=True)
   if r.returncode or r.stdout!=expected or r.stderr:raise RuntimeError(f'normal C run {opt}: exit{r.returncode}; stdout same={r.stdout==expected}; stderr={r.stderr.decode(errors="replace")}')
   result['variants'].append({'optimization':opt,'compile_exit':0,'run_exit':0,'byte_identical':True})
 print(json.dumps(result,indent=2));return 0
if __name__=='__main__':
 try:sys.exit(main())
 except Exception as e:print(str(e),file=sys.stderr);sys.exit(1)
