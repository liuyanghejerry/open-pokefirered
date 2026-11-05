"""Capture automation must respect the printer and stop on field return."""
import unittest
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


if __name__ == "__main__":
    unittest.main()
