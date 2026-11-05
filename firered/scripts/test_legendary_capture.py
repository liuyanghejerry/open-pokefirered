"""Ordinary capture inputs must not turn weakening into an accidental KO."""

import json
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import Mock, patch

from legendary_playthrough import capture_move, play_capture_move
import legendary_playthrough as legendary
import playthrough_frlg as playthrough


def magneton(hp, pp=(20, 20)):
    return {'player_species': 'MAGNETON', 'foe_hp': hp,
            'moves': ['SONIC_BOOM', 'THUNDER_WAVE'], 'pp': list(pp)}


class CaptureSafety(unittest.TestCase):
    def test_capture_checks_current_pc_before_reaching_the_boundary(self):
        for delivered in (False, True):
            with self.subTest(delivered=delivered), TemporaryDirectory() as directory:
                path = Path(directory) / 'save.json'
                stale = {'party': [{}] * 6, 'pc_boxes': [{'mons': []}]}
                path.write_text(json.dumps(stale))
                current = {'party': [{}] * 6, 'pc_boxes': [{'mons':
                    [{'species': 'ZAPDOS', 'level': 50}] if delivered else []}]}
                state = {'party': [{'sp': 'MAGNETON'}], 'flags': [], 'dex': [61, 61]}
                battle = dict(magneton(18, pp=(0, 0)), foe='ZAPDOS', foe_lv=50,
                              hp=84, max=84, party=[])

                def catch(**_):
                    state['flags'] = ['FLAG_FOUGHT_ZAPDOS', 'FLAG_HIDE_ZAPDOS']
                    state['dex'][1] += 1
                    return 'caught'

                game = SimpleNamespace(
                    pos=lambda: ('PowerPlant', 5, 12), st=lambda: state,
                    face=Mock(), tap=Mock(), battle_menu_to=Mock(),
                    battle_state=lambda: battle, bag_count=lambda _: 1,
                    catch_mon=Mock(side_effect=catch), save_path=path,
                    save=Mock(side_effect=lambda: path.write_text(json.dumps(current))))
                checkpoint = Mock()  # ordinary segments need not archive every boundary
                with patch.object(playthrough, 'settle_field'), patch('builtins.print'):
                    if delivered:
                        legendary.catch_zapdos(game, checkpoint)
                        self.assertEqual(checkpoint.call_args.args, ('zapdos_caught',))
                    else:
                        with self.assertRaisesRegex(AssertionError, 'send exactly one'):
                            legendary.catch_zapdos(game, checkpoint)
                        self.assertEqual(checkpoint.call_args.args, ('zapdos_ready',))
                game.save.assert_called_once_with()

    def test_resume_after_capture_only_verifies_reentry(self):
        game = SimpleNamespace(st=lambda: {'mode': 'overworld'})
        event = Mock()
        with patch.object(legendary, 'catch_zapdos') as catch, \
                patch.object(legendary, 'raise_capture_funds') as fund, \
                patch.object(legendary, 'prepare_capture_party') as party, \
                patch.object(legendary, 'revisit_zapdos') as revisit:
            playthrough.m37_zapdos(game, event, resume='m37e_caught')
        catch.assert_not_called()
        fund.assert_not_called()
        party.assert_not_called()
        self.assertEqual(revisit.call_count, 1)
        event.assert_called_once_with('m37_zapdos', {'mode': 'overworld'})

    def test_sonic_boom_can_leave_one_hp_but_must_never_knock_out(self):
        for hp in (1, 19, 20, 21, 40, 150):
            with self.subTest(hp=hp):
                move = capture_move(magneton(hp), paralyzed=True)
                if hp > 20:
                    self.assertEqual(move, 'SONIC_BOOM')
                    self.assertGreater(hp - 20, 0)
                else:
                    self.assertIsNone(move)

    def test_low_hp_still_allows_status_without_damage(self):
        self.assertEqual(capture_move(magneton(1), paralyzed=False), 'THUNDER_WAVE')

    def test_empty_pp_or_a_replacement_never_selects_a_damaging_fallback(self):
        self.assertIsNone(capture_move(magneton(100, pp=(0, 0)), paralyzed=False))
        self.assertIsNone(capture_move(magneton(100, pp=(0, 10)), paralyzed=True))
        other = {'player_species': 'MEWTWO', 'foe_hp': 100,
                 'moves': ['SWIFT', 'PSYCHIC'], 'pp': [20, 10]}
        self.assertIsNone(capture_move(other, paralyzed=False))

    def test_turn_rechecks_live_hp_before_confirming_a_lethal_move(self):
        g = SimpleNamespace(battle_menu_to=Mock(), battle_state=lambda: magneton(20),
                            battle_action=Mock())
        with self.assertRaisesRegex(AssertionError, 'knock out'):
            play_capture_move(g, 'SONIC_BOOM')
        g.battle_action.assert_not_called()

    def test_turn_refuses_a_dry_slot_before_it_could_select_struggle(self):
        g = SimpleNamespace(battle_menu_to=Mock(), battle_state=lambda: magneton(100, (0, 1)),
                            battle_action=Mock())
        with self.assertRaisesRegex(AssertionError, 'remaining PP'):
            play_capture_move(g, 'SONIC_BOOM')
        g.battle_action.assert_not_called()


if __name__ == '__main__':
    unittest.main()
