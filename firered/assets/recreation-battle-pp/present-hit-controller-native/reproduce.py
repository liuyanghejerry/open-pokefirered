#!/usr/bin/env python3
"""Compile the embedded complete original C bodies to a fresh output path."""
import argparse,hashlib,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument('--output',type=pathlib.Path,required=True);a=p.parse_args()
base=pathlib.Path(__file__).resolve().parent
a.output.mkdir(parents=True,exist_ok=False)
exe=a.output/'oracle'
cmd=['cc','-std=c99','-O0','-Wall','-Wextra','-Werror',str(base/'hit-healthbox.original.c'),'-o',str(exe)]
subprocess.run(cmd,check=True)
trace=subprocess.check_output([str(exe)]);(a.output/'trace.jsonl').write_bytes(trace)
sha=lambda b:hashlib.sha256(b).hexdigest()
rows=[json.loads(l) for l in trace.splitlines()]
verified=trace==(base/'trace.jsonl').read_bytes() and len(rows)==88
receipt={'verified':verified,'rows':len(rows),'actors':4,'callbacks_per_actor':21,'source_sha256':sha((base/'hit-healthbox.original.c').read_bytes()),'trace_sha256':sha(trace),'frozen_trace_sha256':sha((base/'trace.jsonl').read_bytes()),'compile_command':cmd,'scope':'Complete two original C functions; four admitted healthbox IDs; host allocation/destroy leaves. No original PPU/main scheduler execution.'}
(a.output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt));raise SystemExit(0 if verified else 1)
