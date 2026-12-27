"""Retain prior 19 checks and add replacement/level-up ownership acceptance."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_double_hp_acceptance_fixture as previous
import studio_double_identity_runtime_fixture as identity
TEST_FILTER='studio_identity_acceptance_'
SCOPE='Prior nineteen healing/state/UI checks plus six double replacement/native-level-up checks; actor identity, maximum HP and outgoing live-state synchronization. Full combat parity is not claimed.'
SINGLE=previous.SINGLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')
DOUBLE=previous.DOUBLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')+identity.DOUBLE.replace(identity.TEST_FILTER,TEST_FILTER+'new')
