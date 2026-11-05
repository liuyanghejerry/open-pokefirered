"""Original escape-ending commands, Smoke Ball and OAK RUN warning callbacks.

C supplies deterministic controller busy periods and Sprite/Task/GPU services;
it is not a whole-ROM animation oracle. Native host/Game regressions separately
exercise the imported script, actual assets, affine matrices, input and return.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest
from reproduce_party_summary_original import function

FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/escape_ending'
GROUPS = {
    'commands': ('src/battle_script_commands.c', ['Cmd_printstring','Cmd_waitmessage','Cmd_playanimation','Cmd_pause','Cmd_return','Cmd_end2']),
    'ending': ('src/battle_main.c', ['HandleEndTurn_RanFromBattle','HandleEndTurn_FinishBattle']),
    'cloud': ('src/battle_anim_effects_3.c', ['AnimSmokeBallEscapeCloud']),
    'timer': ('src/battle_anim_flying.c', ['DestroyAnimSpriteAfterTimer']),
    'fade': ('src/battle_anim_dark.c', ['AnimTask_AttackerFadeToInvisible','AnimTask_AttackerFadeToInvisible_Step']),
    'oak': ('src/battle_controller_oak_old_man.c', ['PrintOakTextWithMainBgDarkened',
        'PrintOakText_OakNoRunningFromATrainer', 'BtlCtrl_DrawVoiceoverMessageFrame', 'BtlCtrl_RemoveVoiceoverMessageFrame']),
}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    parser.add_argument('--reference', type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git','-C',str(args.reference),'rev-parse','HEAD'],text=True).strip() == PIN
        data = {'reference':PIN, 'scope':__doc__, 'functions':{}}
        for group,(path,names) in GROUPS.items():
            source = (args.reference/path).read_text()
            bodies = {name:function(source,name) for name in names}
            (FIXTURE/(group+'.inc')).write_text('\n\n'.join(bodies.values())+'\n')
            data['functions'][group] = {name:digest(body.encode()) for name,body in bodies.items()}
        source = (args.reference/'data/battle_scripts_1.s').read_text()
        parts = []
        for label,expected in [
            ('BattleScript_SmokeBallEscape',['playanimation BS_ATTACKER, B_ANIM_SMOKEBALL_ESCAPE','printstring STRINGID_PKMNFLEDUSINGITS','waitmessage B_WAIT_TIME_LONG','end2']),
            ('BattleScript_RanAwayUsingMonAbility',['printstring STRINGID_PKMNFLEDUSING','waitmessage B_WAIT_TIME_LONG','end2']),
            ('BattleScript_GotAwaySafely',['printstring STRINGID_GOTAWAYSAFELY','waitmessage B_WAIT_TIME_LONG','end2'])]:
            body = source.split(label+'::\n',1)[1].split('\n\n',1)[0]
            assert [line.strip() for line in body.splitlines()] == expected
            parts.append(label+'::\n'+body)
        (FIXTURE/'script.s').write_text('\n\n'.join(parts)+'\n')
    else:
        data = json.loads(manifest.read_text())
        for name,sha in data['files'].items():
            assert digest((FIXTURE/name).read_bytes()) == sha, name
    for group,hashes in data['functions'].items():
        source = (FIXTURE/(group+'.inc')).read_text()
        for name,sha in hashes.items():
            assert digest(function(source,name).encode()) == sha, name
    outputs = {}
    with tempfile.TemporaryDirectory(prefix='firered-escape-original-') as directory:
        for source in ['script','animation','oak']:
            binary = Path(directory)/source
            subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra','-Werror','-Wno-unused-parameter','-Wno-unused-function','-Wno-int-to-pointer-cast',str(FIXTURE/(source+'.c')),'-o',str(binary)],check=True)
            outputs[source+'.csv'] = subprocess.check_output([str(binary)])
    if args.write:
        for name,output in outputs.items(): (FIXTURE/name).write_bytes(output)
        data['files'] = {p.name:digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p.name != manifest.name}
        manifest.write_text(json.dumps(data,indent=2)+'\n')
    else:
        for name,output in outputs.items(): assert output == (FIXTURE/name).read_bytes(), name
    print(f'PASS: {sum(len(o.splitlines()) for o in outputs.values())} original escape script/callback observations; temporary binaries removed')

if __name__ == '__main__': main()
