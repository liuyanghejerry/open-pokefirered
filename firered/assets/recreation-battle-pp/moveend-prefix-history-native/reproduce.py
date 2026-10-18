#!/usr/bin/env python3
"""Original C finite command composition; no Rust, Cargo, ROM or game process."""
from pathlib import Path
import argparse,hashlib,json,re,subprocess,tempfile,sys
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def extract(text,name):
 m=list(re.finditer(r'(?m)^(?:static )?[^\n;]*\b'+re.escape(name)+r'\([^;\n]*\)[^\n]*\n\{',text))
 if len(m)!=1:raise RuntimeError(f'{name}: {len(m)} definitions')
 a=m[0].start();i=text.index('{',a)+1;d=1
 while d:d+=(text[i]=='{')-(text[i]=='}');i+=1
 return text[a:i]
def main():
 p=argparse.ArgumentParser();p.add_argument('--reference',type=Path);args=p.parse_args()
 provenance=json.loads((HERE/'provenance.json').read_text())
 for name,h in provenance['files'].items():
  if sha((HERE/name).read_bytes())!=h:raise RuntimeError('input hash mismatch '+name)
 oracle=(HERE/'oracle.c').read_text();funcs=json.loads((HERE/'functions.json').read_text())
 for name,f in funcs.items():
  if sha(extract(oracle,name).encode())!=f['sha256']:raise RuntimeError('compiled literal differs '+name)
  if args.reference and sha(extract((args.reference/f['path']).read_text(),name).encode())!=f['sha256']:raise RuntimeError('reference function differs '+name)
 if (HERE/'original-move-table.h').read_text().rstrip() not in oracle:raise RuntimeError('complete native move table is missing')
 tables=json.loads((HERE/'tables.json').read_text())
 if args.reference:
  for t in tables:
   if t['body'] not in (args.reference/t['path']).read_text():raise RuntimeError('reference table differs '+t['name'])
  for r in json.loads((HERE/'script-routes.json').read_text()):
   if r['body'] not in (args.reference/r['path']).read_text():raise RuntimeError('reference script differs '+r['name'])
 expected=(HERE/'trace.jsonl').read_bytes();rows=[json.loads(l)for l in expected.splitlines()]
 if len(rows)!=80 or len({r['case']for r in rows})!=80:raise RuntimeError('wrong case count')
 for r in rows:
  if r['actor'] not in range(4) or r['target'] not in range(4):raise RuntimeError('wrong native bank')
  for stage,s in r.items():
   if not isinstance(s,dict):continue
   for field,bits in [('landed',16),('hit_type',16),('source',8),('last',16),('resulting',16),('printed',16)]:
    if len(s[field])!=4 or any(type(x)!=int or not 0<=x<2**bits for x in s[field]):raise RuntimeError(f'invalid {r["case"]}/{stage}/{field}')
 result={'status':'pass','cases':80,'literal_functions':len(funcs),'trace_sha256':sha(expected),'reference_checked':bool(args.reference),'variants':[]}
 with tempfile.TemporaryDirectory(prefix='firered-prefix-history-')as tmp:
  for opt in ['-O0','-O2']:
   exe=Path(tmp)/('original'+opt[1:]);cmd=['cc','-std=gnu11',opt,'-fno-pie','-no-pie','-w','-I',str(HERE),str(HERE/'oracle.c'),'-o',str(exe)]
   c=subprocess.run(cmd,capture_output=True)
   if c.returncode:raise RuntimeError(c.stderr.decode())
   run=subprocess.run([str(exe)],capture_output=True)
   if run.returncode or run.stderr or run.stdout!=expected:raise RuntimeError(f'{opt} run exit{run.returncode}; identical={run.stdout==expected}; stderr={run.stderr.decode()}')
   result['variants'].append({'optimization':opt,'compile_exit':0,'run_exit':0,'byte_identical':True})
 print(json.dumps(result,indent=2));return 0
if __name__=='__main__':
 try:sys.exit(main())
 except Exception as e:print(str(e),file=sys.stderr);sys.exit(1)
