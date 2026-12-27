"""Cross-content validation reads only catalogs that can affect that scope."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import tempfile,unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock,patch
import studio_prizes as prizes
import studio_ferry_ports as ports
import studio_heal_locations as heal
import studio_audio_bindings as audio
import studio_move_animations as animations

class ScopeDependencyTests(unittest.TestCase):
 def test_text_only_edits_do_not_load_unrelated_catalogs(self):
  with tempfile.TemporaryDirectory() as tmp:
   studio=SimpleNamespace(ROOT=Path(tmp),map_registry=Mock(side_effect=AssertionError('map catalog')),table_root=Mock(side_effect=AssertionError('record catalog')),studio_script_flow=SimpleNamespace(TABLES=('scripts','map-scripts','trigger-scripts')))
   for table in ('ability-text','texts','menus','credits'):
    for module in (prizes,ports,heal,audio,animations):
     with self.subTest(table=table,module=module.__name__):module.validate_scopes(studio,{(table,'sample'):'text'})
   studio.map_registry.assert_not_called();studio.table_root.assert_not_called()
 def test_event_prize_checks_do_not_need_the_map_catalog(self):
  with tempfile.TemporaryDirectory() as tmp:
   studio=SimpleNamespace(ROOT=Path(tmp),map_registry=Mock(side_effect=AssertionError('unrelated map catalog')))
   prizes.validate_scopes(studio,{('events','Town'):dict(objects=[])})
   with self.assertRaisesRegex(ValueError,'奖品柜台'):prizes.validate_scopes(studio,{('events','Town'):dict(objects=[dict(prize_counter='mons')])})
   studio.map_registry.assert_not_called()
 def test_changed_maps_still_validate_ports(self):
  studio=SimpleNamespace();value=dict(map='Town')
  with patch.object(ports,'effective',return_value={'11':value}),patch.object(ports,'validate') as validate:
   scopes={('maps','Town'):dict(width=1)};ports.validate_scopes(studio,scopes);validate.assert_called_once_with(studio,'11',value,scopes)
 def test_changed_center_events_still_validate_healer(self):
  studio=SimpleNamespace(studio_script_flow=SimpleNamespace(TABLES=('scripts',)));value=dict(map='Town',center='Center')
  with patch.object(heal,'rows',return_value={'CUSTOM':value}),patch.object(heal,'validate') as validate:
   scopes={('events','Center'):dict(objects=[])};heal.validate_scopes(studio,scopes);validate.assert_called_once_with(studio,'CUSTOM',value,scopes)
 def test_unknown_setrespawn_still_rejected(self):
  studio=SimpleNamespace(studio_script_flow=SimpleNamespace(TABLES=('scripts',)),studio_record_removal=SimpleNamespace(pending=lambda _:False))
  with patch.object(heal,'rows',return_value={}):
   with self.assertRaisesRegex(ValueError,'治疗点'):heal.validate_scopes(studio,{('scripts','Talk'):dict(stmts={'Talk':[['setrespawn',['MISSING']]]})})
 def test_audio_source_change_still_validates_bindings(self):
  studio=SimpleNamespace(ROOT=Path('/unused'));value=dict(version=1,bindings={})
  with patch.object(audio,'read',return_value=dict(value=value)),patch.object(audio,'validate') as validate:
   scopes={('audio','MUS_STUDIO_TEST'):dict()};audio.validate_scopes(studio,scopes);validate.assert_called_once_with(studio.ROOT,value,scopes)
 def test_move_changes_still_validate_program_bindings(self):
  studio=SimpleNamespace(table_root=Mock(return_value=(None,None,None,{})),studio_record_removal=SimpleNamespace(pending=lambda _:False),studio_moves=SimpleNamespace(validate=Mock()))
  value=dict(name='MOVE');scopes={('moves','MOVE'):value};animations.validate_scopes(studio,scopes);studio.studio_moves.validate.assert_called_once_with(studio,value,{})
if __name__=='__main__':unittest.main()
