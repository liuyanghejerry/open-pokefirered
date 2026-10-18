#!/usr/bin/env python3
"""Literal native SE polling/stop replay. No original checkout/ROM required."""
from pathlib import Path
from collections import defaultdict
import hashlib,json,subprocess,tempfile
R=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
def main():
    p=json.loads((R/'provenance.json').read_text());source=(R/'se-timeout.original.c').read_bytes();trace=(R/'trace.jsonl').read_bytes()
    assert sha(source)==p['source_sha256']and sha(trace)==p['trace_sha256']
    with tempfile.TemporaryDirectory(prefix='firered-se-timeout-')as tmp:
        binary=Path(tmp)/'original'
        subprocess.run(['cc','-std=gnu99','-O0','-Wall','-Wextra','-Wno-unused-variable','-Werror',str(R/'se-timeout.original.c'),'-o',str(binary)],check=True)
        actual=subprocess.check_output([str(binary)])
    assert actual==trace
    cases=defaultdict(list)
    for line in actual.splitlines():
        r=json.loads(line);assert r['argument_battler']==r['active_battler'];cases[r['case']].append(r)
    assert len(cases)==14 and len(actual.splitlines())==398
    for name,rows in cases.items():
        calls=[r for r in rows if r['kind']=='literal-native-call'];actor=calls[0]['active_battler']
        assert all(r['timer'][1-actor]==0 for r in rows)
        if 'timeout-and-poststop'in name:
            assert all(r['result']==1 and r['stop_track_calls']==[0,0]for r in calls[:29])
            assert calls[28]['timer'][actor]==29
            assert calls[29]['result']==0 and calls[29]['timer'][actor]==0 and calls[29]['stop_track_calls']==[1,1]
            assert all(r['result']==0 and r['stop_track_calls']==[1,1]for r in calls[29:])
        elif 'release-then-new-busy-streak'in name:
            assert calls[10]['timer'][actor]==11
            assert calls[11]['result']==0 and calls[11]['timer'][actor]==0 and calls[11]['stop_track_calls']==[0,0]
            assert calls[40]['result']==1 and calls[40]['timer'][actor]==29
            assert calls[41]['result']==0 and calls[41]['stop_track_calls']==[1,1]
        else:
            assert all(r['result']==0 and r['timer'][actor]==0 and r['stop_track_calls']==[0,0]for r in calls)
    print(json.dumps({'status':'verified','rows':398,'cases':14,'trace_sha256':p['trace_sha256'],'scope':p['scope']}))
if __name__=='__main__':main()
