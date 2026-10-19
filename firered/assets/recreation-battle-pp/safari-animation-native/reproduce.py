#!/usr/bin/env python3
"""Compile frozen literal C in fresh output; optional pinned source comparison."""
from pathlib import Path
import argparse,hashlib,json,subprocess
P=Path(__file__).resolve().parent
ap=argparse.ArgumentParser();ap.add_argument('--output',type=Path,required=True);ap.add_argument('--reference',type=Path);a=ap.parse_args()
h=lambda b:hashlib.sha256(b).hexdigest();provenance=json.load(open(P/'provenance.json'));literals=json.load(open(P/'functions.json'))
for name,want in provenance['files'].items():
 assert h((P/name).read_bytes())==want,('input changed',name)
if a.reference:
 assert subprocess.check_output(['git','-C',str(a.reference),'rev-parse','HEAD'],text=True).strip()==literals['original_commit']
 for row in literals['literal_sources']:
  text=(a.reference/row['file']).read_text();start=sum(len(x)for x in text.splitlines(keepends=True)[:row['line']-1]);actual=text[start:start+len(row['literal'])]
  assert actual==row['literal'] and h(actual.encode())==row['sha256'],('original body mismatch',row['symbol'])
assert not a.output.exists(),'fresh output required';a.output.mkdir(parents=True)
expected=(P/'trace.jsonl').read_bytes();runs=[]
for mode in ['O0','O2']:
 exe=a.output/('oracle-'+mode);cmd=['cc','-std=c11','-'+mode,'-Wall','-Wextra',str(P/'host-driver.c'),'-o',str(exe)]
 c=subprocess.run(cmd,capture_output=True);(a.output/('compile-'+mode+'.log')).write_bytes(c.stdout+c.stderr);assert c.returncode==0,mode+' compile failed'
 r=subprocess.run([str(exe)],capture_output=True);(a.output/('trace-'+mode+'.jsonl')).write_bytes(r.stdout);(a.output/('run-'+mode+'.stderr')).write_bytes(r.stderr);assert r.returncode==0 and r.stdout==expected,mode+' run/trace differs'
 runs.append({'optimization':mode,'compile_exit':c.returncode,'run_exit':r.returncode,'rows':len(r.stdout.splitlines()),'sha256':h(r.stdout)})
receipt={'verified':True,'original_commit':literals['original_commit'],'reference_checked':bool(a.reference),'literal_fragments':len(literals['literal_sources']),'source_only_fragments':sum(r['execution']=='source-only'for r in literals['literal_sources']),'runs':runs,'scope':'34 complete literal functions compile with declared host leaves; separate entry instrumentation establishes 29 entered and 5 compiled-only for these programs. This uninstrumented reproduction checks input hashes and frozen trace, not entry coverage; README documents excluded full VM, affine, GPU/heap/PPU scope.'};(a.output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt))
