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
    def test_dragon_rage_never_spends_the_targets_last_forty_hp(self):
        for hp in (1, 39, 40, 41, 75):
            battle = {'player_species': 'CHARIZARD', 'foe_hp': hp,
                      'moves': ['DRAGON_RAGE'], 'pp': [10], 'usable_moves': [0]}
            self.assertEqual(capture_move(battle, True), 'DRAGON_RAGE' if hp > 40 else None)
            if hp <= 40:
                game = SimpleNamespace(battle_state=lambda: battle, battle_menu_to=Mock(),
                                       battle_action=Mock())
                with self.assertRaisesRegex(AssertionError, 'would knock out'):
                    play_capture_move(game, 'DRAGON_RAGE')
                game.battle_action.assert_not_called()
        for pp, usable in [(0, [0]), (10, [])]:
            battle.update(foe_hp=75, pp=[pp], usable_moves=usable)
            self.assertIsNone(capture_move(battle, True))

    def test_switch_to_prepared_weakener_spends_a_turn_before_throwing(self):
        party = [{'sp': 'ZAPDOS', 'lv': 50, 'hp': 158},
                 {'sp': 'CHARIZARD', 'lv': 97, 'hp': 266},
                 {'sp': 'MEWTWO', 'lv': 70, 'hp': 243}]
        state = {'party': party, 'flags': [], 'dex': [67, 67]}
        battle = {'player_species': 'ZAPDOS', 'foe': 'DEOXYS', 'foe_lv': 30,
                  'foe_hp': 75, 'hp': 158, 'max': 158, 'party': party,
                  'moves': ['THUNDER_WAVE'], 'pp': [20]}
        actions = []

        def move(g, name):
            actions.append(name)
            if name == 'DRAGON_RAGE':
                battle['foe_hp'] -= 40
            return ['DEOXYS is paralyzed!']

        def switch(slot):
            self.assertEqual(slot, 1)
            actions.append('switch CHARIZARD')
            battle.update(player_species='CHARIZARD', moves=['DRAGON_RAGE'], pp=[10])

        game = SimpleNamespace(pos=lambda: ('BirthIsland_Exterior', 15, 14), st=lambda: state,
                               battle_state=lambda: battle, battle_menu_to=Mock(),
                               switch_in=Mock(side_effect=switch), save=Mock(), catch_mon=Mock())
        with patch.object(legendary, 'play_capture_move', side_effect=move), \
                patch.object(legendary, 'capture_heal', return_value=False), \
                patch.object(legendary, 'escape_capture') as escape, \
                patch.object(playthrough, 'settle_field'), patch('builtins.print'):
            with self.assertRaises(legendary.CaptureTurnLimit):
                legendary.catch_static_legendary(game, Mock(), species='DEOXYS', level=30,
                                                map_name='BirthIsland_Exterior', stand=(15, 14),
                                                lead_species='ZAPDOS', weakener_species='CHARIZARD',
                                                max_turns=3, start=Mock())
        self.assertEqual(actions, ['THUNDER_WAVE', 'switch CHARIZARD', 'DRAGON_RAGE'])
        self.assertEqual(battle['foe_hp'], 35)
        escape.assert_called_once_with(game)
        game.catch_mon.assert_not_called()

    def test_owned_zapdos_can_paralyze_without_a_species_specific_capture_rule(self):
        battle = {'player_species': 'ZAPDOS', 'foe_hp': 230,
                  'moves': ['THUNDER_WAVE', 'DRILL_PECK'], 'pp': [20, 20], 'usable_moves': [0, 1]}
        self.assertEqual(capture_move(battle, False), 'THUNDER_WAVE')
        self.assertIsNone(capture_move(battle, True), 'do not substitute damaging attacks for safe weakening')

    def test_taunt_or_disable_uses_medicine_instead_of_repeated_refused_recover(self):
        battle = {'hp': 30, 'max': 200, 'moves': ['RECOVER', 'PSYCHIC'],
                  'pp': [20, 10], 'usable_moves': [1], 'party': [{'status': 'None'}]}
        game = SimpleNamespace(battle_state=lambda: battle, bag_count=lambda item: int(item == 'HYPER_POTION'),
                               use_item_in_battle=Mock(), battle_menu_to=Mock(), battle_action=Mock())
        with patch.object(legendary, 'play_capture_move') as move:
            self.assertTrue(legendary.capture_heal(game))
        move.assert_not_called()
        game.use_item_in_battle.assert_called_once_with('HYPER_POTION')
        with self.assertRaisesRegex(AssertionError, 'blocked by the current battle rules'):
            play_capture_move(game, 'RECOVER')
        game.battle_action.assert_not_called()

    def test_event_callback_cannot_accept_a_wrong_level_before_throwing_a_ball(self):
        state = {'party': [{'sp': 'MEWTWO', 'lv': 70}], 'flags': [], 'dex': [66, 66]}
        game = SimpleNamespace(pos=lambda: ('NavelRock_Base', 10, 16), st=lambda: state,
                               battle_state=lambda: {'foe': 'LUGIA', 'foe_lv': 50})
        start = Mock()
        with self.assertRaisesRegex(AssertionError, 'original LUGIA encounter'):
            legendary.catch_static_legendary(game, Mock(), species='LUGIA', level=70,
                                            map_name='NavelRock_Base', stand=(10, 16),
                                            lead_species='MEWTWO', start=start)
        start.assert_called_once_with(game, 'LUGIA')

    def test_turn_limit_counts_healing_and_weakening_then_saves_a_real_escape(self):
        state = {'party': [{'sp': 'MEWTWO', 'lv': 70}], 'flags': [], 'dex': [63, 63]}
        battle = {'player_species': 'MEWTWO', 'foe': 'MOLTRES', 'foe_lv': 50,
                  'foe_hp': 18, 'foe_max': 158, 'hp': 200, 'max': 243}
        progress = {'ready': False, 'balls': 8}
        game = SimpleNamespace(pos=lambda: ('MtEmber_Summit', 9, 7), st=lambda: state,
                               battle_state=lambda: battle, battle_menu_to=Mock(),
                               face=Mock(), tap=Mock(), bag_count=lambda _: progress['balls'],
                               save=Mock())

        def weaken(*_):
            progress['ready'] = True
            return ['MOLTRES is paralyzed!']

        def throw(**_):
            progress['balls'] -= 1
            return 'broke'

        game.catch_mon = Mock(side_effect=throw)
        with patch.object(legendary, 'capture_move', side_effect=lambda *_: None
                          if progress['ready'] else 'THUNDER_WAVE'), \
                patch.object(legendary, 'play_capture_move', side_effect=weaken), \
                patch.object(legendary, 'capture_heal', side_effect=[True, False, True, False]), \
                patch.object(playthrough, 'settle_field'), \
                patch.object(legendary, 'escape_capture') as flee, patch('builtins.print'):
            def checkpoint(name):
                if name == 'moltres_turn_limit':
                    game.save.assert_called_once_with()
                    self.assertEqual(progress['balls'], 7)
            with self.assertRaises(legendary.CaptureTurnLimit):
                legendary.catch_static_bird(game, checkpoint, species='MOLTRES',
                                           map_name='MtEmber_Summit', stand=(9, 7),
                                           lead_species='MEWTWO', max_turns=4)
        flee.assert_called_once_with(game)
        self.assertEqual(game.catch_mon.call_count, 1)
        game.save.assert_called_once_with()

    def test_binding_refusal_takes_a_harmless_turn_instead_of_repeating_run_forever(self):
        state = {'runs': 0, 'phase': 'menu'}
        game = SimpleNamespace()

        def run(action):
            self.assertEqual(action, 'RUN')
            state['runs'] += 1
            state['phase'] = 'refusal'

        game.battle_action = run
        game.battle_state = lambda: None if state['runs'] == 2 else {
            'phase': state['phase'], 'moves': ['PSYCHIC', 'RECOVER'], 'pp': [10, 15]}
        game._advance_capture_page = lambda _: state.update(phase='menu')
        with patch.object(legendary, 'capture_heal', return_value=False), \
                patch.object(legendary, 'play_capture_move') as move, \
                patch.object(playthrough, 'settle_field') as settle:
            legendary.escape_capture(game)
        self.assertEqual(state['runs'], 2)
        move.assert_called_once_with(game, 'RECOVER')
        settle.assert_called_once_with(game)

    def test_turn_limit_reenters_with_remaining_supplies_and_bounds_retries(self):
        costs = []
        game = SimpleNamespace(st=lambda: {'flags': []}, npc_at=lambda *_: object())

        def attempt(g, checkpoint, **kwargs):
            self.assertEqual(kwargs['max_turns'], 30)
            costs.append(len(costs) + 1)
            raise legendary.CaptureTurnLimit('escaped')

        with patch.object(legendary, 'catch_static_bird', side_effect=attempt) as catch, \
                patch.object(legendary, 'reenter_ember_summit',
                             side_effect=lambda g: self.assertLess(len(costs), 3)) as revisit, \
                patch.object(legendary, 'refill_moltres') as refill:
            with self.assertRaises(legendary.CaptureTurnLimit):
                legendary.catch_moltres(game, Mock())
        self.assertEqual(catch.call_count, 3)
        self.assertEqual(revisit.call_count, 2)
        refill.assert_not_called()

    def test_unexpected_battle_end_settles_and_saves_its_real_outcome_before_failure(self):
        state = {'party': [{'sp': 'MAGNETON'}], 'flags': [], 'dex': [62, 62]}
        battle = dict(magneton(18, pp=(0, 0)), foe='ZAPDOS', foe_lv=50,
                      hp=84, max=84, party=[])
        events = []
        game = SimpleNamespace(pos=lambda: ('PowerPlant', 5, 12), st=lambda: state,
                               battle_state=lambda: battle, battle_menu_to=Mock(),
                               face=Mock(), tap=Mock(), bag_count=lambda _: 1,
                               save=lambda: events.append('save'), catch_mon=lambda **_: 'ended')
        with patch.object(playthrough, 'settle_field', side_effect=lambda g: events.append('settle')), \
                patch('builtins.print'):
            with self.assertRaisesRegex(AssertionError, 'ended without capture'):
                legendary.catch_zapdos(game, events.append)
        self.assertEqual(events[-3:], ['settle', 'save', 'zapdos_ended'])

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

    def test_zapdos_retry_restocks_without_overwriting_first_visit_checkpoints(self):
        game = SimpleNamespace(st=lambda: {'flags': []})
        observed = []

        def stage(name):
            return lambda same_game, checkpoint: checkpoint(name)

        with patch.object(legendary, 'restore_field_lead') as restore, \
                patch.object(legendary, 'power_plant_to_saffron', stage('route10_return')), \
                patch.object(legendary, 'raise_capture_funds', stage('capture_supplies_city')), \
                patch.object(legendary, 'buy_capture_supplies', stage('capture_kit_ready')), \
                patch.object(legendary, 'saffron_to_zapdos', stage('zapdos_approach')):
            legendary.refill_zapdos(game, observed.append)
        restore.assert_called_once_with(game)
        self.assertEqual(observed, ['zapdos_refill_route10_return', 'zapdos_refill_capture_supplies_city',
                                    'zapdos_refill_capture_kit_ready', 'zapdos_refill_zapdos_approach'])

    def test_zapdos_leg_retries_exhausted_supplies_only_twice(self):
        with patch.object(legendary, 'catch_zapdos',
                          side_effect=legendary.CaptureSuppliesExhausted('empty')) as catch, \
                patch.object(legendary, 'refill_zapdos') as restock, \
                patch.object(legendary, 'revisit_zapdos') as revisit:
            with self.assertRaises(legendary.CaptureSuppliesExhausted):
                playthrough.m37_zapdos(object(), Mock(), resume='m37d_plant')
        self.assertEqual(catch.call_count, 3)
        self.assertEqual(restock.call_count, 2)
        revisit.assert_not_called()

    def test_articuno_reports_failure_after_its_bounded_ordinary_retries(self):
        with patch.object(legendary, 'catch_static_bird',
                          side_effect=legendary.CaptureSuppliesExhausted('empty')) as catch, \
                patch.object(legendary, 'refill_articuno') as trip:
            with self.assertRaises(legendary.CaptureSuppliesExhausted):
                legendary.catch_articuno(object(), Mock())
        self.assertEqual(catch.call_count, 3)
        self.assertEqual(trip.call_count, 2)

    def test_moltres_refills_from_the_failed_state_and_stops_after_three_attempts(self):
        game = {'spent': 0}

        def catch(g, checkpoint, **kwargs):
            self.assertEqual(kwargs['lead_species'], 'MEWTWO')
            g['spent'] += 80
            raise legendary.CaptureSuppliesExhausted('empty')

        costs = []
        with patch.object(legendary, 'catch_static_bird', side_effect=catch) as attempt, \
                patch.object(legendary, 'refill_moltres',
                             side_effect=lambda g, checkpoint: costs.append(g['spent'])):
            with self.assertRaises(legendary.CaptureSuppliesExhausted):
                legendary.catch_moltres(game, Mock())
        self.assertEqual(attempt.call_count, 3)
        self.assertEqual(costs, [80, 160])
        self.assertEqual(game['spent'], 240)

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
        birds = {
            'ZAPDOS': (('PowerPlant', 5, 12), legendary.catch_zapdos),
            'ARTICUNO': (('SeafoamIslands_B4F', 9, 3), legendary.catch_articuno),
            'MOLTRES': (('MtEmber_Summit', 9, 7), legendary.catch_moltres),
        }
        for species, delivered in product(birds, (False, True)):
            with self.subTest(species=species, delivered=delivered), TemporaryDirectory() as directory:
                path = Path(directory) / 'save.json'
                stale = {'party': [{}] * 6, 'pc_boxes': [{'mons': []}]}
                path.write_text(json.dumps(stale))
                current = {'party': [{}] * 6, 'pc_boxes': [{'mons':
                    [{'species': species, 'level': 50}] if delivered else []}]}
                state = {'party': [{'sp': 'MAGNETON'}], 'flags': [], 'dex': [61, 61]}
                battle = dict(magneton(18, pp=(0, 0)), foe=species, foe_lv=50,
                              hp=84, max=84, party=[])
                if species == 'MOLTRES':
                    state['party'] = [{'sp': 'MEWTWO', 'lv': 70}]
                    battle.update(player_species='MEWTWO', moves=[], pp=[])

                def catch(**_):
                    state['flags'] = [f'FLAG_FOUGHT_{species}', f'FLAG_HIDE_{species}']
                    state['dex'][1] += 1
                    return 'caught'

                position, encounter = birds[species]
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

    def test_moltres_resume_after_capture_does_not_repeat_trip_or_battle(self):
        game = SimpleNamespace(st=lambda: {'mode': 'overworld'})
        event = Mock()
        with patch.object(legendary, 'catch_moltres') as catch, \
                patch.object(legendary, 'prepare_moltres_supplies') as supplies, \
                patch.object(legendary, 'ember_to_moltres') as puzzle, \
                patch.object(legendary, 'revisit_moltres') as revisit:
            playthrough.m39_moltres(game, event, resume='m39e_caught')
        catch.assert_not_called()
        supplies.assert_not_called()
        puzzle.assert_not_called()
        self.assertEqual(revisit.call_count, 1)
        event.assert_called_once_with('m39_moltres', {'mode': 'overworld'})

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

    def test_seismic_toss_uses_actual_level_and_stops_before_a_knockout(self):
        for level in (50, 70, 100):
            for hp in (1, level, level + 1, level * 2):
                with self.subTest(level=level, hp=hp):
                    battle = {'player_species': 'MEWTWO', 'foe_hp': hp,
                              'moves': ['SEISMIC_TOSS', 'THUNDER_WAVE'], 'pp': [20, 20]}
                    self.assertEqual(capture_move(battle, False, level), 'THUNDER_WAVE')
                    self.assertEqual(capture_move(battle, True, level),
                                     'SEISMIC_TOSS' if hp > level else None)
                    self.assertIsNone(capture_move(battle, True), 'unknown level is not safe damage')

    def test_seismic_toss_rechecks_hp_before_confirming_the_attack(self):
        battle = {'player_species': 'MEWTWO', 'foe_hp': 70,
                  'moves': ['SEISMIC_TOSS'], 'pp': [20]}
        game = SimpleNamespace(battle_menu_to=Mock(), battle_state=lambda: battle,
                               st=lambda: {'party': [{'sp': 'MEWTWO', 'lv': 70}]},
                               battle_action=Mock())
        with self.assertRaisesRegex(AssertionError, 'knock out'):
            play_capture_move(game, 'SEISMIC_TOSS')
        game.battle_action.assert_not_called()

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
