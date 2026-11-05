#!/usr/bin/env python3
"""Literal original trainer throw/image/task witness; no product Rust reads."""
import argparse,json,hashlib,subprocess,tempfile
from pathlib import Path
D=Path(__file__).resolve().parent
p=argparse.ArgumentParser();p.add_argument('--reference',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();assert not a.output.exists()
m=json.loads((D/'manifest.json').read_text());assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==m['reference_commit']
for r in m['functions']:
 actual='\n'.join((a.reference/r['source']).read_text().splitlines()[r['start_line']-1:r['end_line']]);assert actual==r['text'];assert hashlib.sha256(actual.encode()).hexdigest()==r['sha256']
for r in m['tables_provenance']['literal_sources']:
 assert '\n'.join((a.reference/r['file']).read_text().splitlines()[r['line']-1:]).startswith(r['literal'])
assert (D/'original-functions.c').read_text()=='\n\n'.join(r['text']for r in m['functions'])+'\n'
expected=(D/'expected.jsonl').read_bytes();runs=[]
with tempfile.TemporaryDirectory(prefix='safari-original-special-')as tmp:
 for opt in ['0','2']:
  exe=Path(tmp)/('oracle-O'+opt);c=subprocess.run(['cc','-std=gnu11','-O'+opt,str(D/'driver.c'),'-o',str(exe)],capture_output=True,text=True);assert c.returncode==0,c.stderr
  r=subprocess.run([str(exe)],capture_output=True,check=True);assert r.stdout==expected;runs.append({'optimization':opt,'exit_code':0,'sha256':hashlib.sha256(r.stdout).hexdigest()})
result={'status':'pass','complete_original_functions':len(m['functions']),'rows':len(expected.splitlines()),'runs':runs,'reference_commit':m['reference_commit'],'scope':m['scope']};a.output.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
