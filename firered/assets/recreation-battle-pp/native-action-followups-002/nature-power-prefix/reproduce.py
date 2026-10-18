#!/usr/bin/env python3
"""Compile literal NaturePower/target/PP bodies; reproduce five native C rows."""
import argparse,hashlib,json,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def main(out):
 out=out.resolve()
 if out==HERE or HERE in out.parents:raise ValueError('use a fresh external output')
 for line in (HERE/'SHA256SUMS').read_text().splitlines():
  digest,name=line.split('  ',1);rel=Path(name)
  if rel.is_absolute() or '..' in rel.parts:raise ValueError('invalid inventory')
  if sha((HERE/rel).read_bytes())!=digest:raise ValueError('fixture differs: '+name)
 p=json.loads((HERE/'provenance.json').read_text());source=HERE/'nature_power.c';raw=source.read_bytes()
 if sha(raw)!=p['source_sha256']:raise ValueError('translation unit differs')
 for file,record in [('Cmd_callterrainattack.c',p['additional_complete_function']),('sNaturePowerMoves.c',p['complete_native_table'])]+[('source/'+r['symbol']+'.c',r) for r in p['inherited_exercised_functions']]:
  body=(HERE/file).read_bytes()
  if sha(body)!=record['sha256'] or body not in raw:raise ValueError('complete original source differs: '+file)
 out.mkdir(parents=True,exist_ok=False);binary=out/'nature-power'
 cmd=['cc','-std=gnu11','-O2','-Wall','-Wextra',str(source),'-o',str(binary)]
 r=subprocess.run(cmd,capture_output=True,check=True);(out/'compiler.log').write_bytes(r.stdout+r.stderr)
 r=subprocess.run([str(binary)],capture_output=True,check=True);(out/'trace.jsonl').write_bytes(r.stdout);(out/'stderr.log').write_bytes(r.stderr)
 if r.stdout!=(HERE/'trace.jsonl').read_bytes() or sha(r.stdout)!=p['trace']['sha256']:raise ValueError('native C trace differs')
 receipt={'verified':True,'rows':len(r.stdout.splitlines()),'sha256':sha(r.stdout),'source_sha256':sha(raw),'scope':p['scope'],'compiler':cmd}
 (out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path,required=True);main(p.parse_args().output)
