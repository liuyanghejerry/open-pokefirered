"""Unchanged GhostGetOut, wave, ShakeMon2 and sweat callbacks from the pinned C.

The harness supplies Sprite/Task/GPU/palette service boundaries. It is a callback
oracle, not a ROM/whole-animation emulator; real asset composition and controller
lifetimes are independently exercised by native host and Game tests.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_summary_original import function

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/ghost_animation'
GROUPS = {
    'commands': ('src/battle_script_commands.c', ['Cmd_printstring','Cmd_waitmessage','Cmd_playanimation','Cmd_pause','Cmd_return','Cmd_goto']),
    'dispatch': ('src/battle_main.c', ['RunBattleScriptCommands']),
    'ghost': ('src/battle_anim_ghost.c', ['AnimTask_GhostGetOut', 'AnimTask_GhostGetOut_Step1', 'AnimTask_GhostGetOut_Step2', 'AnimTask_GhostGetOut_Step3']),
    'wave': ('src/scanline_effect.c', ['TaskFunc_UpdateWavePerFrame', 'GenerateWave', 'ScanlineEffect_InitWave']),
    'fear': ('src/battle_anim_mon_movement.c', ['AnimTask_ShakeMon2', 'AnimTask_ShakeMon2Step']),
    'sweat': ('src/battle_anim_flying.c', ['AnimSprayWaterDroplet', 'AnimSprayWaterDroplet_Step']),
}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write',action='store_true')
    parser.add_argument('--reference',type=Path)
    args=parser.parse_args();manifest=FIXTURE/'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git','-C',str(args.reference),'rev-parse','HEAD'],text=True).strip()==PIN
        data={'reference':PIN,'scope':__doc__,'functions':{}}
        for group,(path,names) in GROUPS.items():
            source=(args.reference/path).read_text()
            bodies={name:function(source,name)for name in names}
            prefix=''
            if group=='wave':
                prefix=source[source.index('#define tStartLine'):source.index('static void TaskFunc_UpdateWavePerFrame(u8 taskId)\n{')]
            (FIXTURE/(group+'.inc')).write_text(prefix+'\n\n'.join(bodies.values())+'\n')
            data['functions'][group]={name:digest(body.encode())for name,body in bodies.items()}
        script=(args.reference/'data/battle_scripts_1.s').read_text()
        parts=[]
        for label,expected in [
            ('BattleScript_TooScaredToMove',['printstring STRINGID_MONTOOSCAREDTOMOVE','waitmessage B_WAIT_TIME_LONG','playanimation BS_ATTACKER, B_ANIM_MON_SCARED','goto BattleScript_MoveEnd']),
            ('BattleScript_GhostGetOutGetOut',['printstring STRINGID_GHOSTGETOUTGETOUT','playanimation BS_ATTACKER, B_ANIM_GHOST_GET_OUT','goto BattleScript_MoveEnd'])]:
            body=script.split(label+'::\n',1)[1].split('\n\n',1)[0]
            assert [line.strip()for line in body.splitlines()]==expected
            parts.append(label+'::\n'+body)
        (FIXTURE/'script.s').write_text('\n\n'.join(parts)+'\n')
        source=(args.reference/'src/trig.c').read_text()
        sine=re.search(r'const s16 gSineTable\[\] =\s*\{.*?\};',source,re.S)[0]
        (FIXTURE/'sine.inc').write_text(sine+'\n')
    else:
        data=json.loads(manifest.read_text())
        for name,sha in data['files'].items():assert digest((FIXTURE/name).read_bytes())==sha,name
    for group,hashes in data['functions'].items():
        source=(FIXTURE/(group+'.inc')).read_text()
        for name,sha in hashes.items():assert digest(function(source,name).encode())==sha,name
    outputs={}
    with tempfile.TemporaryDirectory(prefix='firered-ghost-animation-')as directory:
        for source,name in [('host','expected'),('script','script')]:
            binary=Path(directory)/source
            subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra','-Werror','-Wno-unused-parameter','-Wno-unused-function','-Wno-int-to-pointer-cast',str(FIXTURE/(source+'.c')),'-o',str(binary)],check=True)
            outputs[name+'.txt']=subprocess.check_output([str(binary)])
    if args.write:
        for name,output in outputs.items():(FIXTURE/name).write_bytes(output)
        data['files']={p.name:digest(p.read_bytes())for p in sorted(FIXTURE.iterdir())if p.name!=manifest.name}
        manifest.write_text(json.dumps(data,indent=2)+'\n')
    else:
        for name,output in outputs.items():assert output==(FIXTURE/name).read_bytes(),name
    print(f'PASS: {sum(len(o.splitlines())for o in outputs.values())} original ghost script/callback observations; temporary binaries removed')

if __name__=='__main__':main()
