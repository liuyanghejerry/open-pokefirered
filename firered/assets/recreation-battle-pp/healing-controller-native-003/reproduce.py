#!/usr/bin/env python3
"""Self-contained native C replay. No ROM, checkout, Cargo, or writes to repo."""
from collections import defaultdict
import hashlib,json,subprocess,tempfile,re
from pathlib import Path
R=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()

def literal_hashes(source):
    hashes=defaultdict(set)
    pattern=r'^(?:(?:static )?(?:void|u8|s32|u32|bool8) (\w+)\([^;\n]*\)|struct (\w+))\n\{'
    for m in re.finditer(pattern,source,re.M):
        depth=0
        for end in range(source.index('{',m.start()),len(source)):
            if source[end]=='{':depth+=1
            elif source[end]=='}':
                depth-=1
                if depth==0:break
        body=source[m.start():end+1]+(';' if m[2] else '')
        hashes[m[1]or m[2]].add(sha(body.encode()))
    return hashes

def grouped(data):
    result=defaultdict(list)
    for line in data.splitlines():
        row=json.loads(line);result[row['case']].append(row)
    return result

def validate_controller(data):
    profiles=[(34,148,98),(38,155,103),(147,148,98),(1,33,22),(1,48,32),(1,714,476)]
    groups=grouped(data);assert len(groups)==26
    for case,rows in groups.items():
        event=lambda name:next(r for r in rows if r['event']==name)
        p=profiles[int(case[-1])]if 'profile'in case else profiles[1]
        old,maxhp,raw=p;final=min(old+raw,maxhp);a=rows[0]['actor'];t=rows[0]['target']
        previous=None
        for r in rows:
            if previous:
                if r['kind']=='admitted-engine-completion':
                    for k in ('exec','pc','battle_hp','party_hp','display_hp'):
                        assert r[k]==previous[k],(case,'engine admission performed native command/controller',k)
                if r['battle_hp']!=previous['battle_hp']:
                    assert r['event']=='datahpupdate'and r['kind']=='native-command'
                if r['party_hp']!=previous['party_hp']:
                    assert r['event']=='setmondata-native-party-hp-write-and-ack'and r['kind']=='native-controller-callback'
            previous=r
        movie=event('movie-state2-script-ended')
        assert movie['animation_state'][a]==3 and movie['exec']&(1<<a)
        assert event('waitanimation-state3-still-controller-busy')['pc']==1
        assert event('handle-movie-packet')['animation_damage']==-raw
        bar=event('handle-healthbar-reads-old-party')
        assert (bar['bar_old'],bar['bar_raw'])==(old,-raw)
        steps=[r for r in rows if r['event']=='healthbar-callback']
        assert all(r['battle_hp'][t]==r['party_hp'][t]==old for r in steps)
        assert steps[-2]['display_hp'][t]==final and steps[-2]['exec']&(1<<t)
        assert steps[-1]['display_hp'][t]==final and steps[-1]['exec']==0
        assert all(sum(r['bar_tiles'])<=48 for r in steps)
        end=event('bar-controller-ack-is-not-datahp-execution')
        assert end['battle_hp'][t]==end['party_hp'][t]==old
        command=event('datahpupdate');assert command['battle_hp'][t]==final and command['party_hp'][t]==old
        party=event('setmondata-native-party-hp-write-and-ack')
        assert party['party_hp'][t]==final and party['exec']==0 and party['text_started']==0
        text=event('handle-printstring-on-actor')
        assert text['active']==a and text['string_id']==75 and text['text_started']==1
    return len(groups)

def validate_scheduler(data):
    groups=grouped(data);assert len(groups)==16
    for case,rows in groups.items():
        event=lambda name:next(r for r in rows if r['event']==name)
        a=rows[0]['actor'];old=rows[0]['battle_hp'][a]
        pending=event('movie-state2-to-state3-still-busy')
        assert pending['animation_state'][a]==3 and pending['exec']and pending['pc']==1
        ack=event('movie-state3-ack-after-main-was-blocked');assert ack['pc']==1 and ack['exec']==0
        assert event('next-cb1-executes-waitanimation')['pc']==2
        barend=event('bar-ack-cycle-ended-with-battle-and-party-hp-old')
        assert barend['battle_hp'][a]==barend['party_hp'][a]==old and barend['pc']==13
        commit=event('next-cb1-datahp-then-setmondata-party-write-and-ack')
        assert commit['pc']==15 and commit['exec']==0
        assert commit['battle_hp'][a]==commit['party_hp'][a]>old
        text=event('next-cb1-printstring-and-print-controller')
        assert text['pc']==18 and text['text_active']and text['exec']&(1<<a)
    return len(groups)

def main():
    metadata=json.loads((R/'provenance.json').read_text())
    source=(R/'native-controller.original.c').read_bytes();assert sha(source)==metadata['source_sha256']
    literal=literal_hashes(source.decode())
    symbols=json.loads((R/'native-controller.functions.json').read_text())['literal_symbols']
    for s in symbols:assert s['sha256']in literal[s['symbol']],s
    with tempfile.TemporaryDirectory(prefix='firered-heal-controllers-')as tmp:
        binary=Path(tmp)/'native'
        subprocess.run(['cc','-std=gnu99','-O0','-Wall','-Wextra','-Wno-unused-parameter','-Wno-unused-variable','-Werror',str(R/'native-controller.original.c'),'-o',str(binary)],check=True)
        for name,args in [('native-controller',[]),('native-scheduler',['--scheduler'])]:
            actual=subprocess.check_output([str(binary),*args]);expected=(R/(name+'.trace.jsonl')).read_bytes()
            assert actual==expected and sha(actual)==metadata['traces'][name]['sha256'],name
            cases=validate_controller(actual)if name=='native-controller'else validate_scheduler(actual)
            assert len(actual.splitlines())==metadata['traces'][name]['rows']
            print(json.dumps({'name':name,'rows':len(actual.splitlines()),'cases':cases,'sha256':sha(actual),'status':'verified'}))
    subprocess.run(['python3',str(R/'command-gates/reproduce.py')],check=True)
    subprocess.run(['python3',str(R/'se-timeout/reproduce.py')],check=True)
if __name__=='__main__':main()
