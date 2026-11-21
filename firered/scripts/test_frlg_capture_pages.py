"""Capture automation must respect the printer and stop on field return."""
import unittest
from types import SimpleNamespace
from unittest.mock import Mock

import frlg


class CapturePages(unittest.TestCase):
    def game(self):
        game = frlg.Game.__new__(frlg.Game)
        game.tap = Mock()
        game.step = Mock()
        return game

    def test_nickname_waits_for_its_own_completed_printer(self):
        for printer in ({}, {"string_id": 269, "input_ready": False},
                        {"string_id": 257, "input_ready": True}):
            with self.subTest(printer=printer):
                game = self.game()
                game._advance_capture_page({"phase": "nickname_ask", "printer": printer})
                game.tap.assert_not_called()
                game.step.assert_called_once_with(1)

    def test_ready_nickname_selects_no(self):
        game = self.game()
        game._advance_capture_page({"phase": "nickname_ask", "printer": {
            "string_id": 269, "input_ready": True}})
        self.assertEqual(game.tap.call_args_list,
                         [unittest.mock.call("down", gap=1), unittest.mock.call("a", gap=1)])

    def test_busy_printer_waits_and_page_break_accepts_fresh_a(self):
        game = self.game()
        game._advance_capture_page({"printer": {"waiting_new_ab": False}})
        game.tap.assert_not_called()
        game.step.assert_called_once_with(1 + frlg.TAP_GAP)
        game._advance_capture_page({"printer": {"waiting_new_ab": True}})
        game.tap.assert_called_once_with("a")

    def catching_game(self, tail):
        game = self.game()
        game.st = Mock(side_effect=[{"dex": [1, 0]}, {"dex": [1, 1], "battle": {}}])
        game.bag_count = Mock(return_value=1)
        game.battle_state = Mock(side_effect=[{"phase": "menu"}] + tail)
        game.battle_action = Mock()
        game.bag_use = Mock()
        game.wait = Mock()
        return game

    def test_field_return_stops_input_immediately(self):
        game = self.catching_game([
            {"phase": "resolving"},
            {"phase": "nickname_ask", "printer": {"string_id": 269, "input_ready": False}},
            {"phase": "nickname_ask", "printer": {"string_id": 269, "input_ready": True}},
            {},
        ])
        self.assertEqual(game.catch_mon(), "caught")
        self.assertEqual(game.tap.call_args_list, [unittest.mock.call("a"),
            unittest.mock.call("down", gap=1), unittest.mock.call("a", gap=1)])
        self.assertEqual(game.battle_state.call_count, 5)

    def test_stuck_capture_is_not_reported_as_success(self):
        game = self.catching_game([{"phase": "resolving"}] * 600)
        with self.assertRaisesRegex(AssertionError, "capture pages did not return"):
            game.catch_mon()
        game.wait.assert_not_called()

    def test_already_owned_species_finishes_capture_without_another_dex_entry(self):
        prompt = {"phase": "nickname_ask", "printer": {"string_id": 269, "input_ready": True}}
        game = self.catching_game([prompt, None])
        game.st = Mock(side_effect=[{"dex": [12, 8]}, {"dex": [12, 8], "battle": prompt}])
        self.assertEqual(game.catch_mon(weaken=False), "caught")
        game.bag_use.assert_called_once_with("POKE_BALL")
        self.assertEqual(game.tap.call_args_list, [
            unittest.mock.call("down", gap=1), unittest.mock.call("a", gap=1)])
        game.wait.assert_called_once_with("control_ready", 900, must=False)

    def test_unresolved_throw_does_not_spend_another_ball(self):
        game = self.game()
        game.st = Mock(return_value={"dex": [1, 0], "battle": {
            "phase": "resolving", "printer": {"waiting_new_ab": False}}})
        game.bag_count = Mock(return_value=1)
        game.battle_state = Mock(return_value={"phase": "menu"})
        game.battle_action = Mock()
        game.bag_use = Mock()
        with self.assertRaisesRegex(AssertionError, "capture attempt did not resolve"):
            game.catch_mon(tries=2)
        game.bag_use.assert_called_once_with("POKE_BALL")
        game.tap.assert_not_called()

    def test_fainted_catch_answers_native_use_next_before_retrying(self):
        game = self.game()
        def prompt(cursor):
            return {"dex": [10, 8], "battle": {
                "phase": "resolving", "hp": 0,
                "printer": {"waiting_new_ab": False, "input_ready": False},
                "replacement": {"player": True, "reason": "UseNext", "phase": "Decision",
                                "decision": {"phase": "Input", "cursor": cursor}},
            }}
        game.st = Mock(side_effect=[{"dex": [10, 8]}, prompt(1), prompt(0),
                                  {"dex": [10, 8], "battle": {"phase": "menu"}},
                                  {"dex": [10, 8]}])
        game.bag_count = Mock(return_value=1)
        game.battle_state = Mock(return_value={"phase": "menu"})
        game.battle_action, game.bag_use = Mock(), Mock()
        self.assertEqual(game.catch_mon(tries=3, balls=1, weaken=False), "broke")
        self.assertEqual(game.tap.call_args_list,
                         [unittest.mock.call("up", gap=1), unittest.mock.call("a", gap=1)])
        game.bag_use.assert_called_once_with("POKE_BALL")

    def capture_with_damage(self, hp=150, medicine=200):
        game = self.game()
        state = {'hp': hp, 'throws': 0, 'caught': False}
        bag = {'POKE_BALL': 6, 'HYPER_POTION': 2 if medicine is not None else 0}
        actions = []
        game.battle_state = lambda: (None if state['caught'] else {
            'phase': 'menu', 'hp': state['hp'], 'max': 210})
        game.st = lambda: {'dex': [1, int(state['caught'])], 'battle': game.battle_state()}
        game.bag_count = lambda item: bag.get(item, 0)
        game.battle_menu_to, game.battle_action, game.wait = Mock(), Mock(), Mock()

        def ball(item):
            self.assertGreater(state['hp'], 0)
            actions.append('ball')
            bag[item] -= 1
            state['throws'] += 1
            state['caught'] = state['throws'] == 3
            if not state['caught']:
                state['hp'] -= 60

        def heal(item):
            actions.append('heal')
            restored = min(medicine, 210 - state['hp'])
            if restored:
                bag[item] -= 1
                state['hp'] += restored - 60  # the opponent still gets its turn
            return restored

        game.bag_use = Mock(side_effect=ball)
        game.use_item_in_battle = Mock(side_effect=heal)
        return game, bag, actions

    def test_rechecks_live_hp_and_can_heal_between_multiple_failed_throws(self):
        game, bag, actions = self.capture_with_damage()
        self.assertEqual(game.catch_mon(weaken=False, heal_item='HYPER_POTION'), 'caught')
        self.assertEqual(actions, ['ball', 'heal', 'ball', 'heal', 'ball'])
        self.assertEqual(bag, {'POKE_BALL': 3, 'HYPER_POTION': 0})

    def test_intro_hp_is_not_used_for_the_first_throw_decision(self):
        game, bag, actions = self.capture_with_damage(hp=50)
        bag['HYPER_POTION'] = 3
        live = game.battle_state
        intro = [True]
        game.battle_state = lambda: ({'phase': 'intro', 'hp': 0, 'max': 210}
                                    if intro[0] else live())
        game.battle_menu_to = Mock(side_effect=lambda target: intro.__setitem__(0, False))
        self.assertEqual(game.catch_mon(weaken=False, heal_item='HYPER_POTION'), 'caught')
        self.assertEqual(actions, ['heal', 'ball', 'heal', 'ball', 'heal', 'ball'])

    def test_missing_or_non_improving_medicine_stops_before_more_balls(self):
        for medicine in (None, 0, 30):
            with self.subTest(medicine=medicine):
                game, bag, actions = self.capture_with_damage(hp=50, medicine=medicine)
                self.assertEqual(game.catch_mon(weaken=False, heal_item='HYPER_POTION'), 'unsafe')
                self.assertEqual(actions, [] if medicine is None else ['heal'])
                self.assertEqual(bag['POKE_BALL'], 6)
                game.bag_use.assert_not_called()

    def test_refused_medicine_surfaces_the_input_failure_before_more_balls(self):
        game, bag, actions = self.capture_with_damage(hp=50)
        game.use_item_in_battle = Mock(side_effect=AssertionError('HYPER_POTION refused'))
        with self.assertRaisesRegex(AssertionError, 'HYPER_POTION refused'):
            game.catch_mon(weaken=False, heal_item='HYPER_POTION')
        self.assertEqual(bag['POKE_BALL'], 6)
        game.bag_use.assert_not_called()

    def test_partner_search_finishes_escape_before_next_encounter_or_restock(self):
        from playthrough_frlg import catch_partner
        for empty in (False, True):
            with self.subTest(empty=empty):
                game = self.game()
                game.whiteouts = 0
                balls = [0 if empty else 2]
                events = []
                oddish = {'sp': 'ODDISH', 'lv': 12, 'hp': 32, 'max': 32}
                state = {'map': 'Route24', 'mode': 'battle', 'dex': [2, 1],
                         'party': [{'sp': 'CHARMELEON', 'hp': 68, 'max': 68}],
                         'battle': {'foe': 'ODDISH' if empty else 'CATERPIE',
                                    'phase': 'resolving', 'trainer': None},
                         'bag': [], 'money': 400}
                game.st = lambda: state
                game.bag_count = lambda item: balls[0]
                game.wait = Mock()

                def finish_escape(button, **kwargs):
                    self.assertEqual(button, 'a')
                    self.assertEqual(state['battle']['phase'], 'resolving')
                    events.append('escape finished')
                    state.update(mode='overworld', battle=None)

                game.tap = Mock(side_effect=finish_escape)
                game.d = SimpleNamespace(press=game.tap)

                def walk(*args, **kwargs):
                    self.assertEqual(state['mode'], 'overworld')
                    events.append('walk')
                    state.update(mode='battle', battle={
                        'foe': 'ODDISH', 'phase': 'menu', 'trainer': None})

                def catch(**kwargs):
                    events.append('catch')
                    self.assertGreater(balls[0], 0)
                    balls[0] -= 1
                    state['party'].append(oddish)
                    state.update(mode='overworld', battle=None, dex=[2, 2])

                def restock():
                    self.assertEqual(state['mode'], 'overworld')
                    events.append('restock')
                    balls[0] = 2

                game.nav_to = Mock(side_effect=walk)
                game.catch_mon = Mock(side_effect=catch)
                result = catch_partner(game, species='ODDISH', map_name='Route24',
                                       run_from_others=True, tries=5,
                                       restock=restock if empty else None)
                self.assertIs(result, oddish)
                self.assertEqual(events, ['escape finished'] +
                                 (['restock'] if empty else []) + ['walk', 'catch'])
                self.assertEqual(balls[0], 1)


if __name__ == "__main__":
    unittest.main()
