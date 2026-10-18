# Original replay terminal attacker witnesses

Run `python3 reproduce.py` with Python 3 and a GNU-compatible `cc`. No ROM,
source checkout, Cargo or network is needed. It builds in a temporary directory,
executes original C, requires byte-identical output and leaves the fixture intact.

The frozen 42 rows extend the existing 37-row `native-action-followups-002/
replay-handoff` experiment. The host driver appends the complete original
`Cmd_moveend`, entered at its native UPDATE_LAST_MOVES phase, after each actual
original interception prefix. All code before the inherited host `main` is
unchanged. The 11 relevant complete command bodies were also compared directly
with pinned `pret/pokefirered` commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`;
their hashes and the inherited source hash are in `provenance.json`.

The five added terminal rows retain attacker 1: three Metronome→ThunderWave
Magic Coat cases (ordinary target, Follow Me target and both Pressure), and two
Metronome→SwordsDance Snatch cases (one/both Pressure). These are independent C
outputs, not product expectations generated from Rust. In particular the later
ActionFinished must not assume scheduled attacker 0 owns the final register.

This is command-boundary evidence, with the inherited admitted entry states and
omitted printing/pause/animation callbacks. It is not a full original script VM,
whole battle, raw state ABI or TryFinish subcallback proof. The inherited host
declares LastHitType as u8; these witnesses check attacker identity, not that
bank's width. The separate `action-finished-native` fixture retains the correct
u16 bank. No claim is made for a non-self-target Snatch branch here.
