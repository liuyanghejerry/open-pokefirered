#!/usr/bin/env python3
"""Declared inputs for the unmodified C oracle. No expected choice is computed here."""
from pathlib import Path
import copy,json,random,subprocess,hashlib
P=Path(__file__).resolve().parent
C=json.loads((P/'catalog.json').read_text());K=C['constants'];M=C['moves']
def mon():return dict(species=19,types=[0,0],ability=0,hold_effect=0,hold_param=0,level=50,hp=100,max_hp=100,stats=[100]*4,stages=[6]*4,status1=0,status2=0,status3=0,flash_fire=False,helping_hand=False)
def state():return dict(party=[dict(species=0,hp=0,types=[0,0],moves=[0]*4)for _ in range(6)],battlers=[mon()for _ in range(4)],positions=[0,1,2,3],party_indexes=[0,0,1,1],pending=[6]*4,ai_choice=[6]*2,active=1,absent=12,battlers_count=2,battle_type=K['BATTLE_TYPE_TRAINER'],target=0,weather=0,side_status=[0,0],badges=0,current_move=M['TACKLE'][0],hitmarker=0,damage=17,move_power=37,dynamic_power=17,dynamic_type=64,damage_multiplier=3,critical_multiplier=2,result_flags=0x42,last_ability=255)
def member(i,types,moves,hp=100):return dict(species=i+1,hp=hp,types=types,moves=([M[m][0]for m in moves]+[0]*4)[:4])
def encode(s,mode,raw,arg,defender):
    v=[mode,raw]+[s[k] for k in ['active','absent','battlers_count','battle_type','target','weather','badges','current_move','hitmarker','damage','move_power','dynamic_power','dynamic_type','damage_multiplier','critical_multiplier','result_flags','last_ability']]
    for k in ['positions','party_indexes','pending','ai_choice','side_status']:v+=s[k]
    for b in s['party']:v+=[b['species'],b['hp']]+b['types']+b['moves']
    for b in s['battlers']:
        v+=[b['species']]+b['types']+[b[k]for k in ['ability','hold_effect','hold_param','level','hp','max_hp']]+b['stats']+b['stages']
        v+=[b[k]for k in ['status1','status2','status3','flash_fire','helping_hand']]
    v += [arg,defender]
    return ' '.join(str(int(x)&0xffffffff)for x in v)

def main():
    cases=[];names=[]
    def add(name,s,mode=0,raw=0,arg=0,defender=0):
        names.append(name);cases.append(encode(s,mode,raw,arg,defender))
    # Giovanni original party slots: current slot0 fainted versus Charizard.
    s=state();s['battlers'][0]['types']=[10,2];s['battlers'][0]['ability']=K['ABILITY_BLAZE'];s['battlers'][1]['types']=[4,5]
    roster=[([4,5],['TAKE_DOWN','ROCK_BLAST','SCARY_FACE','EARTHQUAKE']),([4,4],['SLASH','SAND_TOMB','MUD_SLAP','EARTHQUAKE']),([3,4],['BODY_SLAM','DOUBLE_KICK','POISON_STING','EARTHQUAKE']),([3,4],['THRASH','DOUBLE_KICK','POISON_STING','EARTHQUAKE']),([4,5],['TAKE_DOWN','ROCK_BLAST','SCARY_FACE','EARTHQUAKE'])]
    for i,(t,m)in enumerate(roster):s['party'][i]=member(i,t,m,hp=0 if i==0 else 100)
    add('giovanni-slot4',s)
    t=copy.deepcopy(s);t['party'][4]['hp']=0;t['party_indexes'][1]=4;t['current_move']=M['NONE'][0]
    add('giovanni-spikes-slot1',t)
    t=state();t['party_indexes'][1]=1;t['current_move']=M['NONE'][0]
    t['battlers'][0]['types']=[0,0];t['battlers'][1]['types']=[0,0]
    t['party'][0]=member(0,[0,2],['TACKLE','GUST','SAND_ATTACK','QUICK_ATTACK'],500)
    t['party'][1]=member(1,[0,0],['TACKLE'],0);t['party'][2]=member(2,[4,5],['TACKLE'])
    add('roar-spikes-recalled-slot0',t)
    # HandleAction_ActionFinished clears Current before end-turn poison.
    # A stale Water Gun can instead select the later row through u8 damage
    # truncation; the paired original-C record distinguishes the two states.
    for current in ['NONE','WATER_GUN']:
        t=state();t['current_move']=M[current][0]
        t['battlers'][0]['types']=[0,0];t['battlers'][0]['stats']=[60,200,60,200]
        t['battlers'][1]['types']=[11,11];t['battlers'][1]['stats']=[60,200,60000,200]
        t['battlers'][1]['level']=50
        t['party'][0]=member(0,[11,11],['WATER_GUN'],0)
        t['party'][1]=member(1,[11,11],['WATER_GUN'])
        t['party'][2]=member(2,[0,0],['TACKLE'])
        add('residual-current-'+current,t)
    for mode in [0,1]:
        for cached in [1,4,6]:
            for pending in [2,5,6]:
                for raw in [0,1,2,3]:
                    t=copy.deepcopy(s);t['battle_type']|=K['BATTLE_TYPE_DOUBLE'];t['battlers_count']=4;t['absent']=0
                    t['ai_choice'][0]=cached;t['pending'][1]=pending;t['pending'][3]=2
                    add(f'caches-{mode}-{cached}-{pending}-{raw}',t,mode,raw)
    for absent in [0,1,4,5,8,12]:
        for active in [1,3]:
            for raw in [0,1,2,3,0xffff]:
                t=copy.deepcopy(s);t['battle_type']|=K['BATTLE_TYPE_DOUBLE'];t['battlers_count']=4;t['absent']=absent;t['active']=active
                t['battlers'][2]['types']=[11,11]
                add(f'double-absence-{absent}-{active}-{raw}',t,0,raw)
    # Every native move against representative mono/dual types and abilities.
    for name,row in M.items():
        for defender_types,ability,foresight in [([0,0],0,False),([7,8],0,True),([4,2],K['ABILITY_LEVITATE'],False),([6,7],K['ABILITY_WONDER_GUARD'],False)]:
            t=state();t['battlers'][0]['types']=defender_types;t['battlers'][0]['ability']=ability;t['battlers'][0]['status2']=K['STATUS2_FORESIGHT']if foresight else 0
            t['battlers'][1]['types']=[row[2],row[2]]
            add(f'type-{name}-{defender_types}-{ability}',t,2,arg=row[0])
    for t1 in range(18):
        for t2 in range(18):
            s=state();s['battlers'][0]['types']=[t1,t2]
            move=list(M.values())[(t1*18+t2)%355]
            add(f'type-slot-order-{t1}-{t2}',s,2,arg=move[0])
    for name in ['SKULL_BASH','RAZOR_WIND','SKY_ATTACK','SOLAR_BEAM','FLY','DIG','DIVE','BOUNCE','BIDE','STRUGGLE']:
        for charging in [0,K['HITMARKER_CHARGING']]:
            for weather in [0,K['B_WEATHER_SUN']]:
                s=state();s['battlers'][0]['ability']=K['ABILITY_WONDER_GUARD'];s['hitmarker']=charging;s['weather']=weather
                add(f'wonder-charge-{name}-{charging}-{weather}',s,2,arg=M[name][0])
    # All stage pairs in physical and special formula; AI uses the actual live
    # attacker/current move even if candidate species/stats/moves differ.
    for move in ['TACKLE','FLAMETHROWER']:
        for a in range(13):
            for d in range(13):
                s=state();s['current_move']=M[move][0];s['dynamic_power']=0;s['dynamic_type']=0;s['critical_multiplier']=1
                s['battlers'][1]['stages']=[a]*4;s['battlers'][0]['stages']=[d]*4
                add(f'base-stages-{move}-{a}-{d}',s,3)
    rng=random.Random(20261025)
    abilities=[0]+[K['ABILITY_'+n]for n in ['HUGE_POWER','PURE_POWER','HUSTLE','GUTS','MARVEL_SCALE','THICK_FAT','PLUS','MINUS','OVERGROW','BLAZE','TORRENT','SWARM','CLOUD_NINE','AIR_LOCK','LEVITATE','WONDER_GUARD','TRACE']]
    items=list(C['items'].values());species=[K['SPECIES_'+n]for n in ['CLAMPERL','PIKACHU','DITTO','CUBONE','MAROWAK','LATIAS','LATIOS']]
    move_list=list(M.values())
    for i in range(700):
        s=state();s['battle_type']|=rng.choice([0,K['BATTLE_TYPE_DOUBLE'],K['BATTLE_TYPE_BATTLE_TOWER'],K['BATTLE_TYPE_LINK'],K['BATTLE_TYPE_EREADER_TRAINER'],K['BATTLE_TYPE_SAFARI']]);s['battlers_count']=4 if s['battle_type']&1 else 2
        s['absent']=rng.randrange(16)if s['battlers_count']==4 else 12;s['target']=rng.randrange(s['battlers_count']);s['weather']=rng.choice([0,1,2,4,8,16,32,64,128,255]);s['badges']=rng.randrange(8)
        s['side_status']=[rng.choice([0,1,2,3])for _ in range(2)];s['current_move']=rng.choice(move_list)[0];s['dynamic_power']=rng.choice([0,0,0,1,40,120,255]);s['dynamic_type']=rng.choice([0,0,64+rng.randrange(18)])
        s['critical_multiplier']=rng.choice([1,2]);s['damage_multiplier']=rng.choice([1,2]);s['hitmarker']=rng.choice([0,K['HITMARKER_CHARGING']])
        for b in s['battlers']:
            b['species']=rng.choice(species);b['ability']=rng.choice(abilities);b['types']=[rng.randrange(18),rng.randrange(18)]
            b['hold_effect'],b['hold_param']=rng.choice(items);b['hp']=rng.choice([0,1,33,34,100]);b['stats']=[rng.randrange(50,1000)for _ in range(4)];b['level']=rng.randrange(1,101);b['stages']=[rng.randrange(13)for _ in range(4)]
            b['status1']=rng.choice([0,1,8,16,32,64]);b['status2']=rng.choice([0,K['STATUS2_FORESIGHT']]);b['status3']=rng.choice([0,K['STATUS3_MUDSPORT'],K['STATUS3_WATERSPORT'],K['STATUS3_CHARGED_UP']]);b['flash_fire']=bool(rng.randrange(2));b['helping_hand']=bool(rng.randrange(2))
        add(f'base-modifiers-{i}',s,4 if i%2 else 3)
    # Controlled fallback families: status/one-power/empty slots, no-se first
    # pass, current-move dependence, repeated ties and u8 narrowing around 256.
    for stat in [1,10,50,100,150,200,300,500,1000,10000,32767,60000]:
        for current in ['NONE','SPLASH','TACKLE','HYPER_BEAM','FLAMETHROWER','SOLAR_BEAM','EXPLOSION']:
            for candidate in ['SPLASH','TACKLE','SONIC_BOOM','STRUGGLE']:
                s=state();s['current_move']=M[current][0];s['battlers'][1]['stats']=[stat,100,stat,100]
                for j in range(1,6):s['party'][j]=member(j,[0,0],[candidate,'TACKLE']if j%2 else ['TACKLE',candidate])
                add(f'fallback-{stat}-{current}-{candidate}',s)
    for i in range(450):
        s=state();s['current_move']=rng.choice(move_list)[0];s['battlers'][0]['types']=[rng.randrange(18),rng.randrange(18)]
        s['battlers'][1]['types']=[rng.randrange(18),rng.randrange(18)];s['battlers'][0]['ability']=rng.choice(abilities)
        for j in range(6):s['party'][j]=member(j,[rng.randrange(18),rng.randrange(18)],[],rng.choice([0,10,100]));s['party'][j]['moves']=[rng.choice(move_list)[0]for _ in range(4)]
        s['party_indexes'][1]=rng.randrange(6);s['pending'][3]=rng.randrange(7)
        if i%2:s['battle_type']|=1;s['battlers_count']=4;s['absent']=rng.randrange(16);s['party_indexes'][3]=rng.randrange(6)
        add(f'selection-records-{i}',s,0,raw=rng.randrange(65536))
    data=('\n'.join(cases)+'\n').encode();result=subprocess.run([str(P/'oracle')],input=data,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    output=result.stdout;rows=[json.loads(x)for x in output.splitlines()];assert len(rows)==len(cases)
    assert rows[0]['chosen']==4 and rows[0]['completed']==1
    assert rows[1]['chosen']==1 and rows[2]['chosen']==0
    assert rows[3]['chosen']==1 and rows[4]['chosen']==2
    (P/'inputs.txt').write_bytes(data);(P/'trace.jsonl').write_bytes(output);(P/'cases.json').write_text(json.dumps(names,indent=2)+'\n')
    report=dict(rows=len(cases),giovanni=rows[0],suites={x:sum(n.startswith(x)for n in names)for x in ['giovanni','residual-current','caches','double-absence','type-','wonder-charge','base-stages','base-modifiers','fallback','selection-records']},files={n:hashlib.sha256((P/n).read_bytes()).hexdigest()for n in ['inputs.txt','trace.jsonl','cases.json','cases.py']})
    (P/'cases-report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))

if __name__=='__main__':main()
