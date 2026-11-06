"""Ship checkpoints resume their actual map and retain completed story steps."""
from contextlib import ExitStack
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import playthrough_frlg as p


class Ship:
    def __init__(self, location, *, rival=False, hm=False):
        self.state = {'map': location, 'mode': 'overworld', 'locked': False,
                      'script': None, 'trainers': int(rival), 'bag': [],
                      'flags': ['FLAG_GOT_HM01'] if hm else []}
        self.rival, self.hm, self.gifts = rival, hm, 0
        self.events = []
        self.d = SimpleNamespace(press=self.press)

    def st(self):
        return self.state

    def pos(self):
        return self.state['map'], 5, 5

    def cmd(self, *, cmd):
        assert cmd == 'get_flags'
        return {'defeated_trainers': ['RIVAL_SS_ANNE_SQUIRTLE'] if self.rival else []}

    def bag_count(self, item):
        return int(self.hm) if item == 'HM01' else 0

    def nav_to(self, x, y, **kwargs):
        if self.state['map'] == 'SSAnne_2F_Corridor' and (x, y) == (30, 5) and not self.rival:
            self.state.update(mode='battle')

    def face(self, direction):
        pass

    def step(self, frames):
        pass

    def wait(self, *args, **kwargs):
        pass

    def press(self, button):
        if button == 'a' and self.state['map'] == 'SSAnne_CaptainsOffice':
            self.state.update(script='Captain', locked=True)

    def in_battle_chain(self, state=None):
        return (state or self.state)['mode'] == 'battle'

    def battle_state(self):
        return {'phase': 'menu', 'foe': 'PIDGEOTTO', 'foe_lv': 19, 'hp': 81, 'max': 81}

    def finish_battle(self, **kwargs):
        self.events.append('rival')
        self.rival = True
        self.state['trainers'] += 1
        self.state.update(mode='overworld', script='RivalExit', locked=True)

    def finish_scene(self, *args, **kwargs):
        if self.state['script'] == 'Captain' and not self.hm:
            self.hm = True
            self.gifts += 1
            self.state['flags'].append('FLAG_GOT_HM01')
        self.state.update(script=None, locked=False)

    def interact(self):
        self.finish_scene()


class ShipResume(unittest.TestCase):
    def run_route(self, game):
        def cross(g, at, direction, target):
            self.assertEqual(g.st()['map'], 'Route6', 'Route 6 coordinates cannot resume a ship SAVE')
            g.state['map'] = target

        def warp(g, tile, direction, *, expect_map):
            g.events.append(('warp', g.st()['map'], expect_map))
            g.state['map'] = expect_map

        def heal(g, *args, **kwargs):
            self.assertEqual(g.st()['map'], 'VermilionCity')
            g.events.append('center')
            g.state['map'] = 'VermilionCity_PokemonCenter_1F'

        def nurse(g, *args, **kwargs):
            self.assertEqual(g.st()['map'], 'VermilionCity_PokemonCenter_1F')
            g.events.append('nurse')

        with ExitStack() as stack:
            for name, function in [('cross', cross), ('enter_warp', warp),
                                   ('heal_at_center', heal), ('nurse_heal', nurse),
                                   ('leave_center', lambda g: g.state.update(map='VermilionCity')),
                                   ('page_scene', lambda g, *a: g.finish_scene()),
                                   ('clear_prompts', lambda g: g.finish_scene()),
                                   ('fight', lambda g, **k: g.finish_battle()),
                                   ('road_battle', lambda g, **k: g.finish_battle()),
                                   ('road_item', lambda g: None)]:
                stack.enter_context(patch.object(p, name, side_effect=function))
            return p.m13_vermilion_to_captain(game)

    def test_boarded_checkpoint_reaches_rival_and_captain_without_land_route(self):
        game = Ship('SSAnne_1F_Corridor')
        self.run_route(game)
        self.assertEqual(game.events.count('rival'), 1)
        self.assertEqual(game.gifts, 1)
        self.assertNotIn('center', game.events)

    def test_defeated_rival_checkpoint_does_not_require_another_battle(self):
        game = Ship('SSAnne_2F_Corridor', rival=True)
        self.run_route(game)
        self.assertNotIn('rival', game.events)
        self.assertEqual(game.gifts, 1)

    def test_captain_checkpoint_does_not_repeat_boarding_or_rival(self):
        game = Ship('SSAnne_CaptainsOffice', rival=True)
        self.run_route(game)
        self.assertEqual(game.events, [])
        self.assertEqual(game.gifts, 1)

    def test_completed_hm_does_not_try_to_reboard_the_departed_ship(self):
        game = Ship('VermilionCity', rival=True, hm=True)
        result = self.run_route(game)
        self.assertEqual(result['map'], 'VermilionCity')
        self.assertEqual(game.events, [])
        self.assertEqual(game.gifts, 0)

    def test_center_checkpoint_uses_its_nurse_before_boarding(self):
        game = Ship('VermilionCity_PokemonCenter_1F')
        self.run_route(game)
        self.assertEqual(game.events.count('nurse'), 1)
        self.assertNotIn('center', game.events)
        self.assertEqual(game.gifts, 1)

    def test_other_trainer_count_cannot_replace_the_ship_rival_record(self):
        class MissingRival(Ship):
            def finish_battle(self, **kwargs):
                super().finish_battle(**kwargs)
                self.rival = False
        game = MissingRival('SSAnne_2F_Corridor')
        with self.assertRaisesRegex(AssertionError, 'actual defeat record'):
            self.run_route(game)
        self.assertEqual(game.gifts, 0)


if __name__ == '__main__':
    unittest.main()
