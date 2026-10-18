#!/usr/bin/env python3
"""Actual literal CalculateBaseDamage; no ROM/checkout/Cargo/network."""
from pathlib import Path
from collections import Counter
import hashlib,json,re,subprocess,tempfile
p=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def main():
 meta=json.loads((p/'provenance.json').read_text())
 for name,expected in meta['files'].items():assert sha((p/name).read_bytes())==expected,name
 source=(p/'present-damage.original.c').read_text()
 record=json.loads((p/'functions.json').read_text())['original_move_record']
 assert record['literal']in source and sha(record['literal'].encode())==record['sha256']
 for item in json.loads((p/'functions.json').read_text())['literal_sources']:
  if item['symbol'].endswith('(direct JSON projection)'):continue
  if item['symbol']in ['gStatStageRatios','sHoldEffectToType']:
   pattern=r'^(?:static )?const u8 '+item['symbol']+r'.*?\n\{.*?\n\};'
   m=re.search(pattern,source,re.M|re.S);assert m;body=m.group()
  else:
   m=re.search(r'^(?:static )?(?:s32|u8|u16) '+item['symbol']+r'\([^;\n]*\)\n\{',source,re.M);assert m,item
   depth=0
   for end in range(source.index('{',m.start()),len(source)):
    if source[end]=='{':depth+=1
    elif source[end]=='}':
     depth-=1
     if depth==0:break
   body=source[m.start():end+1]
  assert sha(body.encode())==item['sha256'],item['symbol']
 with tempfile.TemporaryDirectory(prefix='present-damage-native-')as d:
  exe=Path(d)/'oracle'
  subprocess.run(['cc','-std=c11','-O2','-fwrapv','-Wall','-Wextra','-Wno-unused-but-set-variable','-Werror',str(p/'present-damage.original.c'),'-o',str(exe)],check=True)
  trace=subprocess.check_output([str(exe)])
  packet_meta=json.loads((p/'high-packet-provenance.json').read_text())
  for name,expected in packet_meta['files'].items():assert sha((p/name).read_bytes())==expected,name
  subprocess.run(['cc','-std=c11','-O2','-fwrapv','-Wall','-Wextra','-Wno-unused-but-set-variable','-Werror',str(p/'high-packet-driver.c'),'-o',str(exe)],check=True)
  packet_trace=subprocess.check_output([str(exe)])
  assert packet_trace==(p/'high-packet-trace.jsonl').read_bytes()
  assert json.loads(packet_trace)['damage']==packet_meta['expected_base_before_critical_type_random']==100701
 assert trace==(p/'trace.jsonl').read_bytes()
 rows=[json.loads(line)for line in trace.splitlines()]
 assert len(rows)==meta['rows']
 assert all(r['damage']>=3 and r['dynamic_power']==(1 if r['power']==0 else r['power'])for r in rows)
 print(json.dumps(dict(status='verified',rows=len(rows),suites=dict(Counter(r['suite']for r in rows)),trace_sha256=sha(trace),diagnostic_packet_base=100701,packet_trace_sha256=sha(packet_trace))))
if __name__=='__main__':main()
