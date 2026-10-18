#!/usr/bin/env python3
"""Actual literal Double damage arithmetic and Cmd_damagecalc; no ROM/checkout/Cargo/network."""
from pathlib import Path
from collections import Counter
import hashlib,json,re,subprocess,tempfile
p=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def main():
 meta=json.loads((p/'provenance.json').read_text())
 for name,expected in meta['files'].items():assert sha((p/name).read_bytes())==expected,name
 source=(p/'present-double-damage.original.c').read_text()
 record=json.loads((p/'functions.json').read_text())['original_move_record']
 assert record['literal']in source and sha(record['literal'].encode())==record['sha256']
 for item in json.loads((p/'functions.json').read_text())['literal_sources']:
  if item['symbol'].endswith('(direct JSON projection)'):continue
  if item['symbol']in ['gStatStageRatios','sHoldEffectToType']:
   pattern=r'^(?:static )?const u8 '+item['symbol']+r'.*?\n\{.*?\n\};'
   m=re.search(pattern,source,re.M|re.S);assert m;body=m.group()
  else:
   m=re.search(r'^(?:static )?(?:s32|u8|u16|void) '+item['symbol']+r'\([^;\n]*\)\n\{',source,re.M);assert m,item
   depth=0
   for end in range(source.index('{',m.start()),len(source)):
    if source[end]=='{':depth+=1
    elif source[end]=='}':
     depth-=1
     if depth==0:break
   body=source[m.start():end+1]
  assert sha(body.encode())==item['sha256'],item['symbol']
 with tempfile.TemporaryDirectory(prefix='present-double-damage-native-')as d:
  exe=Path(d)/'oracle'
  subprocess.run(['cc','-std=c11','-O2','-fwrapv','-Wall','-Wextra','-Wno-unused-but-set-variable','-Werror',str(p/'present-double-damage.original.c'),'-o',str(exe)],check=True)
  trace=subprocess.check_output([str(exe)])
 assert trace==(p/'trace.jsonl').read_bytes()
 rows=[json.loads(line)for line in trace.splitlines()]
 assert len(rows)==meta['rows']
 assert all(r['base']>=3 and r['dynamic_power']==r['power'] for r in rows)
 assert dict(Counter(r['suite'] for r in rows))==meta['suites']
 assert {r['actor'] for r in rows}=={0,1,2,3}
 assert {r['defender_count'] for r in rows}=={1,2}
 assert all(r['defender_count']==2 for r in rows if r['partner_hp_zero'])
 assert any(r['actor']%2==r['target']%2 for r in rows)
 print(json.dumps(dict(status='verified',rows=len(rows),suites=dict(Counter(r['suite']for r in rows)),trace_sha256=sha(trace))))
if __name__=='__main__':main()
