#!/usr/bin/env python3
"""Recompile complete native Present chooser/typecalc; no checkout/ROM/Cargo."""
from pathlib import Path
from collections import Counter,defaultdict
import hashlib,json,re,subprocess,tempfile
R=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def source_hashes(source):
    hashes=defaultdict(set)
    for m in re.finditer(r'^(?:static )?(?:void|u8|u16) (\w+)\([^;\n]*\)[^\n]*\n\{',source,re.M):
        depth=0
        for end in range(source.index('{',m.start()),len(source)):
            if source[end]=='{':depth+=1
            elif source[end]=='}':
                depth-=1
                if depth==0:break
        hashes[m[1]].add(sha(source[m.start():end+1].encode()))
    m=re.search(r'^const u8 gTypeEffectiveness\[336\] =\n\{.*?\n\};',source,re.M|re.S)
    assert m;hashes['gTypeEffectiveness'].add(sha(m.group().encode()))
    return hashes

def main():
    p=json.loads((R/'provenance.json').read_text());source=(R/'present-branch.original.c').read_bytes();expected=(R/'trace.jsonl').read_bytes()
    assert sha(source)==p['source_sha256']and sha(expected)==p['trace_sha256']
    actual_hashes=source_hashes(source.decode())
    for item in json.loads((R/'functions.json').read_text())['literal_sources']:
        assert item['sha256']in actual_hashes[item['symbol']],item
    with tempfile.TemporaryDirectory(prefix='firered-present-branch-')as tmp:
        binary=Path(tmp)/'original'
        subprocess.run(['cc','-std=c99','-O0','-Wall','-Wextra','-Wno-unused-parameter','-Werror',str(R/'present-branch.original.c'),'-o',str(binary)],check=True)
        actual=subprocess.check_output([str(binary)])
    assert actual==expected
    rows=[json.loads(line)for line in actual.splitlines()]
    assert len(rows)==16608
    suites=Counter(r['suite']for r in rows)
    assert suites=={'all-low-byte-buckets':12288,'all-result-byte-values':4096,'literal-typecalc-before-present':224}
    buckets=set()
    for r in rows:
        assert r['target']==1-r['actor']and r['rng_calls']==1
        assert r['random16']==r['rng_after']>>16 and (r['random16']&255)==r['bucket']
        if r['suite']=='all-low-byte-buckets':buckets.add(r['bucket'])
        if r['branch']=='hit-from-critcalc':
            assert r['damage_after']==r['damage_before']
            assert r['flags_after']==r['flags_before']
        else:
            assert r['damage_after']<0 and r['dynamic_power']==777
            if r['branch']=='already-full-hp':
                assert r['hp']==r['max_hp']and r['flags_after']==r['flags_before']
            else:
                assert r['hp']!=r['max_hp']and r['flags_after']==r['flags_before']&~8
    assert buckets==set(range(256))
    baseline=[r for r in rows if r['suite']=='all-low-byte-buckets'and r['actor']==0 and r['profile']==0 and r['flags_before']==0]
    counts=Counter(r['dynamic_power']for r in baseline)
    assert counts=={40:102,80:76,120:26,777:52}
    type_heals=[r for r in rows if r['suite']=='literal-typecalc-before-present'and r['actor']==0 and r['profile']<10 and r['bucket']==204]
    assert [(r['profile'],r['flags_before'],r['flags_after'],r['target_not_affected'])for r in type_heals]==[(0,0,0,0),(1,8,0,1),(2,9,1,1),(3,1,1,0),(4,0,0,0),(5,4,4,0),(6,5,5,0)]
    print(json.dumps({'status':'verified','rows':len(rows),'suites':dict(suites),'trace_sha256':p['trace_sha256'],'scope':p['scope']}))
if __name__=='__main__':main()
