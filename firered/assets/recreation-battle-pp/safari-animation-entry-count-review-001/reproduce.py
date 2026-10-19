#!/usr/bin/env python3
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
def digest(data): return hashlib.sha256(data).hexdigest()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--reference', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists(): raise SystemExit('fresh independent receipt required')
    for name, sha in json.loads((HERE/'copied-input-hashes.json').read_text()).items():
        assert digest((HERE/name).read_bytes()) == sha, name
    sources = json.loads((HERE/'functions.json').read_text())['literal_sources']
    checked = []
    if args.reference:
        for item in sources:
            body = item['literal'].encode()
            assert digest(body) == item['sha256'], item['symbol']
            assert body in (args.reference/item['file']).read_bytes(), item['symbol']
            checked.append({'file':item['file'],'symbol':item['symbol'],'sha256':item['sha256']})
    original_trace = (HERE/'trace.jsonl').read_bytes()
    runs = []
    for opt in ['O0','O2']:
        binary = HERE/('instrument-'+opt)
        argv = ['cc','-std=gnu11','-'+opt,'-finstrument-functions',str(HERE/'instrument.c'),'-o',str(binary)]
        compiled = subprocess.run(argv,capture_output=True,text=True)
        assert compiled.returncode == 0, compiled.stderr
        run = subprocess.run([str(binary)],capture_output=True)
        assert run.returncode == 0
        assert run.stdout == original_trace
        entries = [json.loads(line)for line in run.stderr.splitlines()]
        assert len(entries) == 34
        runs.append({'optimization':opt,'compile_exit':compiled.returncode,'run_exit':run.returncode,
            'argv':argv,'trace_rows':len(run.stdout.splitlines()),'trace_sha256':digest(run.stdout),'function_entries':entries})
    assert runs[0]['function_entries'] == runs[1]['function_entries']
    entries = runs[0]['function_entries']
    receipt = {'scope':'External instrumentation review only; not gameplay or retail CPU timing.',
        'source_fragments_checked':checked,'runs':runs,'compiled_original_functions':len(entries),
        'actually_entered_functions':sum(row['entries']>0 for row in entries),
        'compiled_but_not_entered':[row['function']for row in entries if not row['entries']],
        'source_only_fragments':[{'file':item['file'],'symbol':item['symbol']}for item in sources if item['execution']=='source-only'],
        'original_function_bodies_unchanged':True,'original_trace_byte_identical':True,
        'instrument_source_sha256':digest((HERE/'instrument.c').read_bytes()),'exit':0}
    args.output.write_text(json.dumps(receipt,indent=2)+'\n')
    print(json.dumps({'compiled':len(entries),'entered':receipt['actually_entered_functions'],
        'source_checked_fragments':len(checked),'exit':0}))
if __name__=='__main__':main()
