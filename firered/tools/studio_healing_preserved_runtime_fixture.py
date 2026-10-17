"""Run saved healing state, hazard and presentation acceptance together."""
import studio_trigger_healing_runtime_fixture as state
import studio_healing_integration_runtime_fixture as integration
import studio_healing_presentation_runtime_fixture as presentation
TEST_FILTER='studio_hp_acceptance_'
SCOPE='Saved actual Codex healing definitions: state, switches/hazards, delayed landing, plus single-battle frame-by-frame and rendered-bar presentation. Doubles HP presentation remains unverified.'
def combine(field):
 return '\n'.join(getattr(module,field).replace(module.TEST_FILTER,TEST_FILTER+str(i)) for i,module in enumerate((state,integration,presentation)))
SINGLE=combine('SINGLE')
DOUBLE=combine('DOUBLE')
