#!/usr/bin/env python3
"""Execute complete original C callbacks; never imports product Rust."""
from pathlib import Path
import argparse,json,hashlib,subprocess,tempfile
D=Path(__file__).resolve().parent
p=argparse.ArgumentParser();p.add_argument('--reference',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();assert not a.output.exists()
m=json.loads((D/'manifest.json').read_text());assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==m['reference_commit']
for x in m['functions']:
 actual='\n'.join((a.reference/x['source']).read_text().splitlines()[x['start_line']-1:x['end_line']]);assert actual==x['text'];assert hashlib.sha256(actual.encode()).hexdigest()==x['sha256']
assert (D/'original-functions.c').read_text()=='\n\n'.join(x['text']for x in m['functions'])+'\n'
expected=(D/'expected.jsonl').read_bytes();runs=[]
with tempfile.TemporaryDirectory(prefix='capture-callback-original-')as t:
 for opt in ['0','2']:
  exe=Path(t)/('oracle-O'+opt);subprocess.run(['cc','-std=gnu11','-O'+opt,str(D/'driver.c'),'-o',str(exe)],check=True)
  result=subprocess.run([str(exe)],capture_output=True,check=True);assert result.stdout==expected
  runs.append({'optimization':opt,'exit_code':result.returncode,'sha256':hashlib.sha256(result.stdout).hexdigest()})
r={'status':'pass','complete_literal_functions':len(m['functions']),'rows':len(expected.splitlines()),'runs':runs,'reference_commit':m['reference_commit'],'scope':m['scope']};a.output.write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r))
