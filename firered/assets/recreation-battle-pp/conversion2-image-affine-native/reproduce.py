#!/usr/bin/env python3
from pathlib import Path
import argparse,hashlib,json,re,subprocess,tempfile,sys
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def extract(text,name):
 m=list(re.finditer(r'(?m)^(?:static )?[^\n;]*\b'+re.escape(name)+r'\([^;\n]*\)\n\{',text))
 if len(m)!=1:raise RuntimeError(f'{name}: {len(m)} complete definitions')
 a=m[0].start();i=text.index('{',a)+1;d=1
 while d:d+=(text[i]=='{')-(text[i]=='}');i+=1
 return text[a:i]
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path);args=ap.parse_args();prov=json.loads((HERE/'provenance.json').read_text())
 for name,h in prov['files'].items():
  if sha((HERE/name).read_bytes())!=h:raise RuntimeError(f'input mismatch {name}')
 compiled=(HERE/'compiled-original-functions.c').read_text();functions=json.loads((HERE/'functions.json').read_text())
 for name,m in functions.items():
  if sha(extract(compiled,name).encode())!=m['sha256']:raise RuntimeError(f'compiled body differs: {name}')
  if args.reference and sha(extract((args.reference/m['path']).read_text(),name).encode())!=m['sha256']:raise RuntimeError(f'original differs: {name}')
 expected=(HERE/'trace.jsonl').read_bytes();rows=[json.loads(x) for x in expected.splitlines()]
 if len(rows)!=4200 or len({x['case'] for x in rows})!=8:raise RuntimeError('wrong row/case count')
 for x in rows:
  if len(x['matrix'])!=4 or x['actor'] not in range(4) or x['wait'] not in [60,135]:raise RuntimeError('trace schema invalid')
 result={'status':'pass','rows':len(rows),'cases':8,'literal_functions':len(functions),'reference_checked':bool(args.reference),'trace_sha256':sha(expected),'variants':[]}
 with tempfile.TemporaryDirectory(prefix='firered-c2-image-affine-') as tmp:
  for opt in ['-O0','-O2']:
   exe=Path(tmp)/('oracle'+opt[1:]);cmd=['cc','-std=gnu11',opt,'-fno-pie','-no-pie','-w','-I',str(HERE),str(HERE/'oracle.c'),'-o',str(exe)];c=subprocess.run(cmd,capture_output=True)
   if c.returncode:raise RuntimeError(c.stderr.decode())
   r=subprocess.run([str(exe)],capture_output=True)
   if r.returncode or r.stderr or r.stdout!=expected:raise RuntimeError(f'{opt} run exit{r.returncode}; identical={r.stdout==expected}; stderr={r.stderr.decode()}')
   result['variants'].append({'optimization':opt,'compile_exit':0,'run_exit':0,'byte_identical':True})
 print(json.dumps(result,indent=2));return 0
if __name__=='__main__':
 try:sys.exit(main())
 except Exception as e:print(e,file=sys.stderr);sys.exit(1)
