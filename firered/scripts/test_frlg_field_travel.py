"""Travel must wait for native input and the actual landing callback."""

import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

import field_travel_playthrough as travel
import frlg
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


class CinnabarMansionApproach(unittest.TestCase):
    def field(self, start):
        fixture = json.loads((Path(__file__).parent / 'test_fixtures' /
                              'cinnabar_mansion_navigation.json').read_text())
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        game.automatic_repels = False
        state = {'map': 'CinnabarIsland', 'x': start[0], 'y': start[1],
                 'mode': 'overworld', 'party': [{'hp': 100}], 'flags': []}
        visits = []

        def press(direction):
            dx, dy = {'up': (0, -1), 'down': (0, 1),
                      'left': (-1, 0), 'right': (1, 0)}[direction]
            target = state['x'] + dx, state['y'] + dy
            visits.append(target)
            # This walkable tile runs the locked-door event and pushes the
            # player south. Repeating the same BFS route cannot pass it.
            self.assertNotEqual(target, (20, 5), 'walk entered the locked Gym event')
            self.assertNotIn(fixture['grid']['grid'][target[1]][target[0]], frlg.NAV_BLOCKED)
            state.update(x=target[0], y=target[1])

        game.st = lambda: dict(state)
        game.pos = lambda: (state['map'], state['x'], state['y'])
        game.grid = lambda: fixture['grid']
        game.step = lambda frames: None
        game.d = SimpleNamespace(npcs=lambda: [], press=press)
        return game, state, visits

    def enter(self, game, state):
        def door(g, approach, direction, destination, **kwargs):
            self.assertEqual(g.pos(), ('CinnabarIsland', 8, 4))
            self.assertEqual((approach, direction, destination),
                             ((8, 4), 'up', 'PokemonMansion_1F'))
            state.update(map=destination, x=7, y=32)

        with patch.object(p, 'take_door', side_effect=door), \
             patch.object(p, 'step_off_warp', side_effect=lambda g: g.st()):
            p.mansion_enter(game)
        self.assertEqual(game.pos(), ('PokemonMansion_1F', 7, 32))

    def test_mansion_approach_from_mart_center_and_locked_door(self):
        for start in ((19, 12), (14, 12), (20, 6), (21, 5)):
            with self.subTest(start=start):
                game, state, visits = self.field(start)
                self.enter(game, state)
                self.assertNotIn((20, 5), visits)

    def test_locked_door_exclusion_survives_sight_line_fallback(self):
        game, state, visits = self.field((19, 12))
        # Close every exit from the start with trainer sight. The driver's
        # fallback may relax sight, but must still respect the story event.
        with patch.object(p, 'sight_tiles', return_value={
                (18, 12), (20, 12), (19, 11), (19, 13)}):
            self.enter(game, state)
        self.assertNotIn((20, 5), visits)


if __name__ == '__main__':
    unittest.main()
