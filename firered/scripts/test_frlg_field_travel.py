"""Travel must wait for native input and the actual landing callback."""

from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

import field_travel_playthrough as travel
import playthrough_frlg as p


class FieldTravel(unittest.TestCase):
    def test_fly_waits_for_native_cursor_and_landing_not_battle_animation_option(self):
        party = [{'sp': 'ZAPDOS', 'moves': ['FLY'], 'pp': [15]}]
        before = {'party': party, 'flags': ['FLAG_WORLD_MAP_FUCHSIA_CITY']}
        def cursor(x, ready=True):
            return {'menu': {'region_map': {'destinations': ['FUCHSIA_CITY'], 'native': {
                'ready': ready, 'region': 0, 'cursor': [x, 12], 'section': 'FUCHSIA_CITY'}}}}
        def landing(stage=None, locked=False):
            return {'map': 'FuchsiaCity', 'mode': 'overworld', 'party': party,
                    'anim': True, 'locked': locked,
                    'fly': {'stage': stage} if stage else None}
        arrived = landing()
        game = SimpleNamespace(st=Mock(side_effect=[before, cursor(12, False), cursor(11),
            cursor(12), landing('Out'), landing('Load'), landing('In'),
            landing(locked=True), arrived]), step=Mock(), tap=Mock())
        with patch.object(travel, 'pick_field_move') as pick:
            self.assertEqual(travel.fly(game, 'FUCHSIA_CITY', 'FuchsiaCity'), arrived)
        pick.assert_called_once_with(game, 'FLY', slot=0)
        self.assertEqual(game.tap.call_args_list, [call('right', gap=1), call('a', gap=1)])
        self.assertEqual(game.step.call_args_list, [call(4)] * 5)

    def test_unvisited_destination_cannot_open_the_fly_menu(self):
        game = SimpleNamespace(st=lambda: {'party': [{'moves': ['FLY'], 'pp': [15]}], 'flags': []})
        with patch.object(travel, 'pick_field_move') as pick:
            with self.assertRaisesRegex(AssertionError, 'visit flag'):
                travel.fly(game, 'FUCHSIA_CITY', 'FuchsiaCity')
        pick.assert_not_called()

    def test_mansion_item_revisit_is_not_short_circuited_by_secret_key_receipt(self):
        receipt = 'FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY'
        states = [{'map': 'PokemonMansion_1F', 'flags': [receipt]},
                  {'map': 'PokemonMansion_B1F', 'flags': [receipt]}]
        game = SimpleNamespace(st=Mock(side_effect=states))
        with patch.object(p, 'step_off_warp'), patch.object(p, 'mansion_walk'), \
             patch.object(p, 'take_door') as door, patch.object(p, 'reachable', return_value=True) as reach:
            self.assertEqual(p.mansion_route(game, target=(23, 5)), states[-1])
        door.assert_called_once()
        reach.assert_called_once_with(game, (23, 5), npcs=True)
        game.st = Mock(return_value=states[0])
        with patch.object(p, 'take_door') as door:
            self.assertEqual(p.mansion_route(game), states[0])
        door.assert_not_called()


if __name__ == '__main__':
    unittest.main()
