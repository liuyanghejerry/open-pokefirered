"""Ordinary capture inputs must not turn weakening into an accidental KO."""

import json
import unittest
from itertools import product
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
    def test_out_of_balls_saves_the_normal_escape_before_reporting_failure(self):
        state = {'party': [{'sp': 'MAGNETON'}], 'flags': [], 'dex': [62, 62]}
        battle = dict(magneton(18, pp=(0, 0)), foe='ZAPDOS', foe_lv=50,
                      hp=84, max=84, party=[])
        game = SimpleNamespace(pos=lambda: ('PowerPlant', 5, 12), st=lambda: state,
                               battle_state=lambda: battle, battle_menu_to=Mock(),
                               face=Mock(), tap=Mock(), bag_count=lambda _: 0,
                               save=Mock(), catch_mon=Mock())

        def checkpoint(name):
            if name == 'zapdos_out_of_balls':
                game.save.assert_called_once_with()

        with patch.object(playthrough, 'settle_field'), \
                patch.object(playthrough, 'road_flee') as flee, patch('builtins.print'):
            with self.assertRaises(legendary.CaptureSuppliesExhausted):
                legendary.catch_zapdos(game, checkpoint)
        flee.assert_called_once_with(game)
        game.catch_mon.assert_not_called()
        game.save.assert_called_once_with()

    def test_articuno_retry_carries_consumed_supplies_into_the_real_trip(self):
        game = {'balls': 40, 'spent': 0}

        def catch(g, checkpoint, **_):
            if not g['spent']:
                g.update(balls=0, spent=40)
                raise legendary.CaptureSuppliesExhausted('used forty balls')
            self.assertEqual(g, {'balls': 80, 'spent': 40})

        def refill(g, checkpoint):
            self.assertEqual(g, {'balls': 0, 'spent': 40})
            g['balls'] = 80

        with patch.object(legendary, 'catch_static_bird', side_effect=catch), \
                patch.object(legendary, 'refill_articuno', side_effect=refill) as trip:
            legendary.catch_articuno(game, Mock())
        self.assertEqual(trip.call_count, 1)
        self.assertEqual(game['spent'], 40)

    def test_articuno_reports_failure_after_its_bounded_ordinary_retries(self):
        with patch.object(legendary, 'catch_static_bird',
                          side_effect=legendary.CaptureSuppliesExhausted('empty')) as catch, \
                patch.object(legendary, 'refill_articuno') as trip:
            with self.assertRaises(legendary.CaptureSuppliesExhausted):
                legendary.catch_articuno(object(), Mock())
        self.assertEqual(catch.call_count, 3)
        self.assertEqual(trip.call_count, 2)

    def test_frozen_recover_user_uses_owned_cure(self):
        battle = {'hp': 150, 'max': 200, 'moves': ['RECOVER'], 'pp': [10],
                  'party': [{'status': 'Freeze'}]}
        game = SimpleNamespace(battle_state=lambda: battle,
                               bag_count=lambda item: int(item == 'FULL_HEAL'),
                               use_item_in_battle=Mock(), battle_menu_to=Mock())
        with patch.object(legendary, 'play_capture_move') as move:
            self.assertTrue(legendary.capture_heal(game))
        game.use_item_in_battle.assert_called_once_with('FULL_HEAL')
        move.assert_not_called()

    def test_low_hp_frozen_user_heals_before_curing_or_attempting_recover(self):
        battle = {'hp': 30, 'max': 200, 'moves': ['RECOVER'], 'pp': [10],
                  'party': [{'status': 'Freeze'}]}
        game = SimpleNamespace(battle_state=lambda: battle,
                               bag_count=lambda item: int(item in ('HYPER_POTION', 'FULL_HEAL')),
                               use_item_in_battle=Mock(), battle_menu_to=Mock())
        with patch.object(legendary, 'play_capture_move') as move:
            self.assertTrue(legendary.capture_heal(game))
        game.use_item_in_battle.assert_called_once_with('HYPER_POTION')
        move.assert_not_called()

    def test_capture_checks_current_pc_before_reaching_the_boundary(self):
        for species, delivered in product(('ZAPDOS', 'ARTICUNO'), (False, True)):
            with self.subTest(species=species, delivered=delivered), TemporaryDirectory() as directory:
                path = Path(directory) / 'save.json'
                stale = {'party': [{}] * 6, 'pc_boxes': [{'mons': []}]}
                path.write_text(json.dumps(stale))
                current = {'party': [{}] * 6, 'pc_boxes': [{'mons':
                    [{'species': species, 'level': 50}] if delivered else []}]}
                state = {'party': [{'sp': 'MAGNETON'}], 'flags': [], 'dex': [61, 61]}
                battle = dict(magneton(18, pp=(0, 0)), foe=species, foe_lv=50,
                              hp=84, max=84, party=[])

                def catch(**_):
                    state['flags'] = [f'FLAG_FOUGHT_{species}', f'FLAG_HIDE_{species}']
                    state['dex'][1] += 1
                    return 'caught'

                position = ('PowerPlant', 5, 12) if species == 'ZAPDOS' else ('SeafoamIslands_B4F', 9, 3)
                encounter = legendary.catch_zapdos if species == 'ZAPDOS' else legendary.catch_articuno
                game = SimpleNamespace(
                    pos=lambda: position, st=lambda: state,
                    face=Mock(), tap=Mock(), battle_menu_to=Mock(),
                    battle_state=lambda: battle, bag_count=lambda _: 1,
                    catch_mon=Mock(side_effect=catch), save_path=path,
                    save=Mock(side_effect=lambda: path.write_text(json.dumps(current))))
                checkpoint = Mock()  # ordinary segments need not archive every boundary
                with patch.object(playthrough, 'settle_field'), patch('builtins.print'):
                    if delivered:
                        encounter(game, checkpoint)
                        self.assertEqual(checkpoint.call_args.args, (f'{species.lower()}_caught',))
                    else:
                        with self.assertRaisesRegex(AssertionError, 'send exactly one'):
                            encounter(game, checkpoint)
                        self.assertEqual(checkpoint.call_args.args, (f'{species.lower()}_ready',))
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

    def test_articuno_resume_after_capture_preserves_the_completed_puzzle(self):
        game = SimpleNamespace(st=lambda: {'mode': 'overworld'})
        event = Mock()
        with patch.object(legendary, 'catch_articuno') as catch, \
                patch.object(legendary, 'prepare_articuno_supplies') as supplies, \
                patch.object(legendary, 'seafoam_to_articuno') as puzzle, \
                patch.object(legendary, 'revisit_articuno') as revisit:
            playthrough.m38_articuno(game, event, resume='m38e_caught')
        catch.assert_not_called()
        supplies.assert_not_called()
        puzzle.assert_not_called()
        self.assertEqual(revisit.call_count, 1)
        event.assert_called_once_with('m38_articuno', {'mode': 'overworld'})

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
