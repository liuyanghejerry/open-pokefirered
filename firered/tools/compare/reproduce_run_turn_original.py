"""Original wild move selection, RUN ordering, pre-turn gate and action entry.

Actual original functions execute with deterministic Random and controller/AI
service stubs. This proves command-boundary state, not full ROM frame timing.
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path
from reproduce_forced_switch_original import PIN, digest
def function(source, name):
    start = re.search(r"^(?:static )?(?:void|u8|bool8) " + name + r"\([^;]*?\)\n\{", source, re.M)
    assert start, name
    return source[start.start():source.index("\n}\n", start.start())+2]


FIXTURE = Path(__file__).resolve().parents[2] / 'crates/firered-app/tests/fixtures/run_turn'
GROUPS = {
    'selection': ('src/battle_controller_opponent.c', ['OpponentHandleChooseMove']),
    'turn': ('src/battle_main.c', ['SetActionsAndBattlersTurnOrder', 'CheckFocusPunch_ClearVarsBeforeTurnStarts', 'TryRunFromBattle', 'HandleAction_Run']),
    'cleanup': ('src/battle_util.c', ['TryClearRageStatuses', 'ClearFuryCutterDestinyBondGrudge']),
}
CONSTANTS = {
    'include/constants/battle.h': ['B_POSITION_PLAYER_LEFT', 'B_POSITION_PLAYER_RIGHT', 'B_SIDE_PLAYER', 'BATTLE_TYPE_DOUBLE', 'BATTLE_TYPE_LINK', 'BATTLE_TYPE_TRAINER', 'BATTLE_TYPE_FIRST_BATTLE', 'BATTLE_TYPE_SAFARI', 'BATTLE_TYPE_ROAMER', 'BATTLE_TYPE_GHOST', 'BATTLE_TYPE_GHOST_UNVEILED', 'IS_BATTLE_TYPE_GHOST_WITHOUT_SCOPE', 'B_OUTCOME_WON', 'B_OUTCOME_LOST', 'B_OUTCOME_RAN', 'B_OUTCOME_MON_FLED', 'B_OUTCOME_LINK_BATTLE_RAN', 'STATUS1_SLEEP', 'STATUS2_WRAPPED', 'STATUS2_ESCAPE_PREVENTION', 'STATUS2_RAGE', 'STATUS2_DESTINY_BOND', 'STATUS3_GRUDGE', 'HITMARKER_RUN', 'FLEE_ITEM', 'FLEE_ABILITY'],
    'include/battle.h': ['B_ACTION_USE_MOVE', 'B_ACTION_USE_ITEM', 'B_ACTION_SWITCH', 'B_ACTION_RUN', 'B_ACTION_SAFARI_WATCH_CAREFULLY', 'B_ACTION_EXEC_SCRIPT', 'MOVE_TARGET_USER_OR_SELECTED', 'MOVE_TARGET_USER', 'MOVE_TARGET_BOTH'],
    'include/constants/moves.h': ['MOVE_NONE', 'MOVE_SPLASH', 'MOVE_FOCUS_PUNCH', 'MOVE_RAGE'],
    'include/constants/battle_script_commands.h': ['MULTISTRING_CHOOSER'],
    'include/constants/items.h': ['ITEM_SMOKE_BALL', 'ITEM_ENIGMA_BERRY'],
    'include/constants/abilities.h': ['ABILITY_RUN_AWAY'],
    'include/constants/hold_effects.h': ['HOLD_EFFECT_CAN_ALWAYS_RUN'],
    'include/battle_ai_script_commands.h': ['AI_CHOICE_WATCH', 'AI_CHOICE_FLEE'],
}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    parser.add_argument('--reference', type=Path)
    args = parser.parse_args()
    manifest = FIXTURE / 'provenance.json'
    if args.write:
        assert args.reference
        assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
        data = {'reference': PIN, 'scope': __doc__, 'functions': {}}
        for group, (path, names) in GROUPS.items():
            source = (args.reference / path).read_text()
            bodies = {name: function(source, name) for name in names}
            (FIXTURE / (group + '.inc')).write_text('\n\n'.join(bodies.values()) + '\n')
            data['functions'][group] = {name: digest(body.encode()) for name, body in bodies.items()}
        constants = []
        for path, names in CONSTANTS.items():
            source = (args.reference / path).read_text()
            for name in names:
                constants.append(re.search(r'^#define ' + name + r'(?=\s|\().*$', source, re.M)[0])
        (FIXTURE / 'constants.h').write_text('\n'.join(constants) + '\n')
    else:
        data = json.loads(manifest.read_text())
        for name, sha in data['files'].items():
            assert digest((FIXTURE / name).read_bytes()) == sha, name
    for group, hashes in data['functions'].items():
        source = (FIXTURE / (group + '.inc')).read_text()
        for name, sha in hashes.items():
            assert digest(function(source, name).encode()) == sha, name
    with tempfile.TemporaryDirectory(prefix='firered-run-original-') as temporary:
        binary = Path(temporary) / 'oracle'
        subprocess.run(['cc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-Wno-unused-parameter', '-Wno-sign-compare', str(FIXTURE / 'oracle.c'), '-o', str(binary)], check=True)
        output = subprocess.check_output([str(binary)])
    if args.write:
        (FIXTURE / 'trace.csv').write_bytes(output)
        data['files'] = {p.name: digest(p.read_bytes()) for p in sorted(FIXTURE.iterdir()) if p != manifest}
        manifest.write_text(json.dumps(data, indent=2) + '\n')
    else:
        assert output == (FIXTURE / 'trace.csv').read_bytes()
    print(f'PASS: {len(output.splitlines())} original RUN selection/action observations; temporary executable removed')

if __name__ == '__main__':
    main()
