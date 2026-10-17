"""Build a reviewable chapter package. Never saves game assets or player progress."""
import hashlib
import json
import math
from pathlib import Path
import struct
import sys
import wave

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
sys.path.insert(0,str(ROOT/'tools'))
import studio_authoring as authoring
import studio_content_tools as content
import studio_packages as packages
import studio_audio

RATE=8000

def wav(name,samples):
    with wave.open(str(HERE/name),'wb') as out:
        out.setnchannels(1);out.setsampwidth(2);out.setframerate(RATE)
        out.writeframes(struct.pack('<'+'h'*len(samples),*samples))

def music():
    # Original 4-bar C-major melody, 120 BPM, eighth-note grid.
    melody=[72,76,79,76,74,76,72,0,69,72,76,72,71,74,67,0,
            72,74,76,79,81,79,76,74,72,76,74,71,72,0,0,0]
    bass=[48,45,53,55]
    samples=[]
    for i in range(RATE*8):
        t=i/RATE;step=int(t/.25);local=t% .25;note=melody[min(step,31)]
        env=min(1,local/.008)*max(0,1-local/.23)
        tone=0 if not note else math.sin(2*math.pi*440*2**((note-69)/12)*t)*env*.22
        low=math.sin(2*math.pi*440*2**((bass[min(int(t/2),3)]-69)/12)*t)*.07
        edge=min(1,t/.025,(8-t)/.06)
        samples.append(round(32767*(tone+low)*max(0,edge)))
    samples[0]=samples[-1]=0
    return samples

def cry():
    samples=[]
    for i in range(RATE//2):
        t=i/RATE;part=int(t/.16);u=t% .16
        env=math.sin(math.pi*min(u/.12,1))**2 if u<.12 and part<3 else 0
        phase=2*math.pi*((1600+part*200)*u-2200*u*u)
        samples.append(round(32767*.24*env*math.sin(phase)))
    samples[0]=samples[-1]=0
    return samples

def main():
    source=ROOT/'tools/fixtures/studio-spring-labeled-move-plan.json'
    original=json.loads(source.read_text());ops=json.loads(original['operations'][0]['args_json'])['operations']
    bgm=dict(name='Spring Garden - original demo theme',kind='bgm',rate=RATE,samples=music(),channels=1,loop_start=0,loop_end=RATE*8,volume=88)
    bird=dict(name='Spring Finch - three-note call',kind='cry',rate=RATE,samples=cry())
    for id,value in [('AUDIO_SPRING_GARDEN_THEME',bgm),('AUDIO_SPRING_FINCH_CALL',bird)]:
        studio_audio.validate(id,value);ops.append(dict(action='create',table='audio',id=id,value=value))
    for op in ops:
        if op['table']=='map_settings' and op['id'].startswith('Studio_AI_Spring'):op['value']['music']='AUDIO_SPRING_GARDEN_THEME'
        if op['table']=='pokemon':op['value']['cry_source']='AUDIO_SPRING_FINCH_CALL'
    # The paths themselves remain safe. Encounters belong to existing ponds.
    for map_id in ['Studio_AI_SpringPath','Studio_AI_SpringGarden']:
        mons=lambda n,lo,hi:[dict(species='MAGIKARP',min_level=lo,max_level=hi) for _ in range(n)]
        ops.append(dict(action='create',table='encounters',id=map_id,value=dict(rate=0,mons=[],water=dict(rate=10,mons=mons(5,3,5)),fishing=dict(rate=0,mons=mons(2,3,3)+mons(3,4,6)+mons(5,6,8)),rock_smash=None)))
    plan=dict(summary='Spring Garden 可编辑章节样例：剧情、新物种/招式/药剂、池塘遭遇及独立音频',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops),ensure_ascii=False))],notes=['基于保留的真实 Codex 春泉提案，现以共享内容事务整理。','园丁 OW、鸟的战斗图片和药剂图标仍为原版占位；本包不是最终美术验收。','音乐和叫声为本样例原创合成草稿，可在音频编辑器试听和替换。','导入与校验不写游戏内容；应用进入草稿，保存构建后生效。'])
    content.preview(plan)
    package=packages.export(ops,authoring.read()['revision'],'Spring Garden / editable chapter draft')
    scenario=json.loads((ROOT/'tools/fixtures/studio-spring-labeled-move-scenario.json').read_text())
    current=scenario['start']['map']
    for step in scenario['steps']:
        expect=step.get('expect',{});current=expect.get('map',current)
        if expect.get('music')=='MUS_PALLET' and current.startswith('Studio_AI_Spring'):expect['music']='AUDIO_SPRING_GARDEN_THEME'
    for filename,data in [('proposal.json',plan),('chapter.firered.json',package),('playthrough.json',scenario)]:
        (HERE/filename).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    wav('theme.wav',bgm['samples']);wav('finch-call.wav',bird['samples'])
    manifest=dict(status='draft',source=str(source.relative_to(ROOT)),source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),operations=len(ops),authored_audio=dict(theme_seconds=8,cry_seconds=.5,rate=RATE),unfinished=['园丁方向/行走精修','新物种正背面与图标','药剂图标','章节界面与最终地图美术验收'])
    (HERE/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(package=str(HERE/'chapter.firered.json'),operations=len(ops),validated=True),ensure_ascii=False))

if __name__=='__main__':main()
