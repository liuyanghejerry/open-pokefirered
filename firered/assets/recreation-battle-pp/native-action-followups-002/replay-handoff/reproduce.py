#!/usr/bin/env python3
"""Compile original C handoff witnesses and reproduce the frozen 37-row trace."""
import argparse,hashlib,json,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()

def main(out):
    out=out.resolve()
    if out==HERE or HERE in out.parents:raise ValueError('use a fresh external output')
    for line in (HERE/'SHA256SUMS').read_text().splitlines():
        digest,name=line.split('  ',1);path=Path(name)
        if path.is_absolute() or '..' in path.parts:raise ValueError('invalid manifest path')
        f=HERE/path
        if f.is_symlink() or sha(f.read_bytes())!=digest:raise ValueError('file hash mismatch: '+name)
    provenance=json.loads((HERE/'provenance.json').read_text())
    source=HERE/'replay_handoff.c';raw=source.read_bytes()
    if sha(raw)!=provenance['translation_unit_sha256']:raise ValueError('translation unit differs')
    for entry in provenance['compiled_additional_complete_functions']+provenance['inherited_exercised_complete_functions']:
        body=(HERE/'source'/(entry['symbol']+'.c')).read_bytes()
        if sha(body)!=entry['sha256'] or body not in raw:raise ValueError('literal complete original body differs: '+entry['symbol'])
    for entry in provenance['metadata']:
        body=(HERE/'source'/('metadata_'+entry['name']+'.c')).read_bytes()
        if sha(body)!=entry['sha256'] or body.rstrip() not in raw:raise ValueError('literal native metadata differs')
    out.mkdir(parents=True,exist_ok=False)
    binary=out/'replay-handoff';cmd=['cc','-std=gnu11','-O2','-Wall','-Wextra',str(source),'-o',str(binary)]
    built=subprocess.run(cmd,check=True,capture_output=True,text=True)
    (out/'compiler.log').write_text(built.stdout+built.stderr)
    run=subprocess.run([str(binary)],check=True,capture_output=True)
    (out/'trace.jsonl').write_bytes(run.stdout);(out/'stderr.log').write_bytes(run.stderr)
    if run.stdout!=(HERE/'trace.jsonl').read_bytes():raise ValueError('original C trace differs')
    if sha(run.stdout)!=provenance['trace']['sha256']:raise ValueError('expected trace hash differs')
    receipt={'verified':True,'rows':len(run.stdout.splitlines()),'sha256':sha(run.stdout),'source_sha256':sha(raw),'scope':provenance['scope'],'compiler':cmd}
    (out/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path,required=True);main(p.parse_args().output)
