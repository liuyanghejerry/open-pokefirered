"""Preserved single/double state checks plus visible doubles HP timeline cases."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_healing_preserved_runtime_fixture as previous
import studio_double_hp_runtime_fixture as doubles
TEST_FILTER='studio_double_hp_acceptance_'
SCOPE='Fourteen preserved healing acceptance cases plus five doubles UI-frame cases: four slots/ally, multi-hit, spread, delayed landing, cap/burn and substitute. Whole combat parity is not claimed.'
SINGLE=previous.SINGLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')
DOUBLE=previous.DOUBLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')+doubles.DOUBLE.replace(doubles.TEST_FILTER,TEST_FILTER+'new')
