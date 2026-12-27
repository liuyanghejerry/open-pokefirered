import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from test_studio_abilities_records import AbilityTests
import studio_abilities as abilities

def rule(**changes):return dict(direction='outgoing',move_type='TYPE_NORMAL',category='physical',hp_at_most_percent=50,multiplier_percent=150,**changes) if not changes else {**rule(),**changes}
class AbilityDamageTests(unittest.TestCase):
 setUp=AbilityTests.setUp
 tearDown=AbilityTests.tearDown
 def damage_value(self):return dict(display='POWER',description='Changes damage.',on_entry=[],damage_rules=[rule()])
 def test_damage_only_roundtrip_edit_and_combined_effects(self):
  value=self.damage_value();rev=abilities.save(self.studio,'CUSTOM_POWER',value,'new');self.assertEqual(abilities.read(self.studio,'CUSTOM_POWER')['value'],value)
  value['damage_rules'].append(rule(direction='incoming',category='special',move_type='TYPE_FIRE',multiplier_percent=50));value['turn_end_heal_percent']=5;abilities.save(self.studio,'CUSTOM_POWER',value,rev);self.assertEqual(abilities.read(self.studio,'CUSTOM_POWER')['value'],value)
 def test_invalid_rules_are_rejected_without_writes(self):
  before=abilities.path(self.studio).read_bytes()
  for changes in [dict(direction='any'),dict(category='magic'),dict(move_type='TYPE_FAIRY'),dict(hp_at_most_percent=0),dict(hp_at_most_percent=101),dict(hp_at_most_percent=True),dict(multiplier_percent=100),dict(multiplier_percent=0),dict(multiplier_percent=401),dict(multiplier_percent=True),dict(extra=1)]:
   with self.subTest(changes=changes),self.assertRaises(ValueError):abilities.save(self.studio,'CUSTOM_POWER',{**self.damage_value(),'damage_rules':[rule(**changes)]},'new')
  for rules in [None,{},[rule()]*9]:
   with self.assertRaises(ValueError):abilities.validate_value({**self.damage_value(),'damage_rules':rules})
  self.assertEqual(abilities.path(self.studio).read_bytes(),before)
 def test_reorder_retains_explicit_stacking_and_nonempty_guard(self):
  value=self.damage_value();value['damage_rules']+=[rule(multiplier_percent=50)];abilities.validate_value(value);value['damage_rules'].reverse();abilities.validate_value(value)
  with self.assertRaises(ValueError):abilities.validate_value({**value,'damage_rules':[]})
if __name__=='__main__':unittest.main()
