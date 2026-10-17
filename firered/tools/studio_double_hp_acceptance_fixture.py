"""Preserved single/double state checks plus visible doubles HP timeline cases."""
import studio_healing_preserved_runtime_fixture as previous
import studio_double_hp_runtime_fixture as doubles
TEST_FILTER='studio_double_hp_acceptance_'
SCOPE='Fourteen preserved healing acceptance cases plus five doubles UI-frame cases: four slots/ally, multi-hit, spread, delayed landing, cap/burn and substitute. Whole combat parity is not claimed.'
SINGLE=previous.SINGLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')
DOUBLE=previous.DOUBLE.replace(previous.TEST_FILTER,TEST_FILTER+'old_')+doubles.DOUBLE.replace(doubles.TEST_FILTER,TEST_FILTER+'new')
