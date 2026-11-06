"""Event travel must use both received permissions and the real ticket bag."""
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import event_island_playthrough as event


class EventRoute(unittest.TestCase):
    def test_ferry_requires_ticket_and_receive_flag_and_can_cancel(self):
        for mystic_item, mystic_flag in [(0, True), (1, False), (1, True)]:
            with self.subTest(item=mystic_item, flag=mystic_flag):
                flags = ['FLAG_ENABLE_SHIP_BIRTH_ISLAND']
                if mystic_flag:
                    flags.append('FLAG_ENABLE_SHIP_NAVEL_ROCK')
                game = SimpleNamespace(pos=lambda: ('VermilionCity', 23, 32),
                                       face=lambda key: None, tap=lambda key: None,
                                       wait=lambda condition, frames: None,
                                       st=lambda: {'flags': flags},
                                       bag_count=lambda item: mystic_item if item == 'MYSTIC_TICKET' else 1)
                with patch.object(event.p, 'walk'), patch.object(event, 'scene'), \
                     patch.object(event, 'choose') as choose:
                    event.event_departures(game)
                expected = ['SEVII ISLANDS']
                if mystic_item and mystic_flag:
                    expected.append('NAVEL ROCK')
                expected += ['BIRTH ISLAND', 'EXIT']
                self.assertEqual(choose.call_args.args[2:], (expected, None))

    def test_triangle_route_does_not_claim_progress_after_an_excess_step_reset(self):
        game = SimpleNamespace(pos=lambda: ('BirthIsland_Exterior', 12, 14),
                               face=lambda key: None, tap=lambda key: None)
        with patch.object(event.p, 'walk'), patch.object(event, 'scene'), \
             patch.object(event.p, 'saved_var', side_effect=[1, 0]):
            with self.assertRaisesRegex(AssertionError, 'original step cap'):
                event.triangle_touch(game, 1)


if __name__ == '__main__':
    unittest.main()
