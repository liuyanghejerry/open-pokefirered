#!/usr/bin/env python3
"""Re-run archived, unchanged C functions without a checkout, ROM or network."""
from pathlib import Path
import hashlib,json,re,subprocess,tempfile
P=Path(__file__).resolve().parent
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    manifest=json.loads((P/'provenance.json').read_text());cases=json.loads((P/'cases-report.json').read_text())
    for report in [manifest,cases]:
        for name,digest in report['files'].items():assert sha(P/name)==digest,name
    source=(P/'oracle.c').read_text()
    for name,record in manifest['functions'].items():
        m=re.search(r'^(?:static )?(?:u8|u16|u32|s32|void) '+name+r'\([^;]*?\)\s*(?://[^\n]*)?\n\{',source,re.M);assert m,name
        depth=0
        for end in range(source.index('{',m.start()),len(source)):
            if source[end]=='{':depth+=1
            elif source[end]=='}':
                depth-=1
                if depth==0:break
        assert hashlib.sha256(source[m.start():end+1].encode()).hexdigest()==record['sha256'],name
    with tempfile.TemporaryDirectory(prefix='firered-opponent-oracle-')as temp:
        exe=Path(temp)/'oracle'
        subprocess.run(['cc','-std=c11','-O2','-fwrapv',str(P/'oracle.c'),'-o',str(exe)],check=True)
        actual=subprocess.check_output([str(exe)],input=(P/'inputs.txt').read_bytes())
    assert actual==(P/'trace.jsonl').read_bytes();assert len(actual.splitlines())==cases['rows']
    print(json.dumps(dict(status='verified',rows=cases['rows'],literal_functions=len(manifest['functions']),reference=manifest['reference'],trace_sha256=sha(P/'trace.jsonl'))))
if __name__=='__main__':main()
