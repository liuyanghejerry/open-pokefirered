"""Run saved healing state, hazard and presentation acceptance together."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import studio_trigger_healing_runtime_fixture as state
import studio_healing_integration_runtime_fixture as integration
import studio_healing_presentation_runtime_fixture as presentation
TEST_FILTER='studio_hp_acceptance_'
SCOPE='Saved actual Codex healing definitions: state, switches/hazards, delayed landing, plus single-battle frame-by-frame and rendered-bar presentation. Doubles HP presentation remains unverified.'
def combine(field):
 return '\n'.join(getattr(module,field).replace(module.TEST_FILTER,TEST_FILTER+str(i)) for i,module in enumerate((state,integration,presentation)))
SINGLE=combine('SINGLE')
DOUBLE=combine('DOUBLE')
