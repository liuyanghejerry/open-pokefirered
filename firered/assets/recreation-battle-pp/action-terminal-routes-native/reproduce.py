#!/usr/bin/env python3
"""Normal C reproduction; no game binary, private ROM, Rust, or Python dependencies."""
from pathlib import Path
import hashlib,json,os,subprocess,tempfile,collections
P=Path(__file__).resolve().parent
H=lambda b:hashlib.sha256(b).hexdigest()
FLAGS=['-std=c11','-O0','-Wall','-Wextra','-Werror','-Wno-sign-compare']
def run(cmd):
 r=subprocess.run(cmd,cwd=P,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 if r.returncode:raise RuntimeError(json.dumps({'command':list(map(str,cmd)),'exit':r.returncode,'stderr':r.stderr.decode(errors='replace')}))
 return r

def main():
 manifest=json.loads((P/'provenance.json').read_text())
 for name,meta in manifest['files'].items():
  data=(P/name).read_bytes();assert len(data)==meta['bytes']and H(data)==meta['sha256'],name
 source=(P/'oracle.c').read_text()
 for item in json.loads((P/'functions.json').read_text())['literal_sources']:
  if item['kind']!='function':continue
  start=source.index('static void '+item['symbol']+'(void)\n{');text=source[start:start+item['bytes']]
  assert H(text.encode())==item['sha256'],item['symbol']
 cc=os.environ.get('CC','cc')
 with tempfile.TemporaryDirectory(prefix='firered-terminal-c-')as tmp:
  binary=Path(tmp)/'oracle';build=run([cc,*FLAGS,str(P/'oracle.c'),'-o',str(binary)]);actual=run([str(binary)]);assert actual.stdout==(P/'trace.jsonl').read_bytes()
 rows=[json.loads(x)for x in actual.stdout.splitlines()]
 assert len(rows)==384
 counts=dict(collections.Counter(x['command']for x in rows));assert set(counts.values())=={96}
 for row in rows:
  a,b=row['before'],row['after'];command=row['command'];assert a['count']==b['count']
  if command in ('end','end2'):
   assert b['action']==11 and b['active']==0 and b['turn']==a['turn']
   assert b['flags']==(0 if command=='end'else a['flags'])
  else:
   assert b['action']==12 and b['active']==a['active']and b['flags']==a['flags']
   assert b['turn']==(a['count']if command=='finishturn'else a['turn'])
 print(json.dumps({'status':'PASS','reference_commit':manifest['reference_commit'],'compiler':run([cc,'--version']).stdout.decode().splitlines()[0],'flags':FLAGS,'build_exit':build.returncode,'run_exit':actual.returncode,'trace_rows':len(rows),'trace_sha256':H(actual.stdout),'commands':counts,'script_VM_executed':False,'scope':'Only four whole original terminal command bodies run. Script route endpoints are separate literal source evidence.'},indent=2))
if __name__=='__main__':main()
