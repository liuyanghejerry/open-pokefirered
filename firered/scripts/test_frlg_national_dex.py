"""The postgame tour resumes the player's actual caught-species record."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

import playthrough_frlg as driver


class NationalDexResume(unittest.TestCase):
    def test_supply_sales_fit_the_actual_post_league_bag_and_keep_safari_fare(self):
        bag = {'X_ATTACK': 78, 'X_DEFEND': 16, 'GUARD_SPEC': 8, 'HYPER_POTION': 34}
        money = 18838
        game = SimpleNamespace(bag_count=lambda item: bag.get(item, 0),
                               st=lambda: {'money': money})
        sales = driver.national_dex_ball_sales(game)
        for item, quantity in sales.items():
            self.assertGreater(quantity, 0)
            self.assertLessEqual(quantity, bag[item])
        money += sum(driver.item_price(item) // 2 * quantity for item, quantity in sales.items())
        self.assertGreaterEqual(money - 218 * driver.item_price('POKE_BALL'), 500)
        self.assertGreaterEqual(bag['HYPER_POTION'] - sales.get('HYPER_POTION', 0), 8)

    def test_existing_balls_and_money_avoid_unnecessary_sales(self):
        game = SimpleNamespace(bag_count=lambda item: 218 if item == 'POKE_BALL' else 0,
                               st=lambda: {'money': 500})
        self.assertEqual(driver.national_dex_ball_sales(game), {})

    def test_unfunded_trip_stops_before_selling_required_medicine(self):
        game = SimpleNamespace(bag_count=lambda item: 8 if item == 'HYPER_POTION' else 0,
                               st=lambda: {'money': 0})
        with self.assertRaisesRegex(AssertionError, 'still needs'):
            driver.national_dex_ball_sales(game)

    def game(self, directory, caught, count=None):
        path = Path(directory) / 'play.json'
        path.write_text(json.dumps({'dex_caught': ['CHARMANDER']}))
        return SimpleNamespace(
            whiteouts=0, save_path=path,
            save=lambda: path.write_text(json.dumps({'dex_caught': caught})),
            st=lambda: {'dex': [100, len(caught) if count is None else count]},
        )

    def test_resumed_tour_keeps_species_caught_after_the_initial_checkpoint(self):
        caught = ['CHARMANDER', 'HORSEA', 'MAGIKARP', 'TENTACOOL']
        with TemporaryDirectory() as directory:
            game = self.game(directory, caught)
            with patch.object(driver, 'leg_parts', return_value=[]), \
                    patch.object(driver, 'oak_national_dex') as oak:
                driver.m33_national_dex(game, None, resume='m33k_sea')
        self.assertEqual(oak.call_args.args[2], set(caught))

    def test_inconsistent_save_cannot_seed_the_tour(self):
        with TemporaryDirectory() as directory:
            game = self.game(directory, ['CHARMANDER'], count=2)
            with self.assertRaisesRegex(AssertionError, 'saved caught species'):
                driver.m33_national_dex(game, None, resume='m33b_shore')


class RubySupplies(unittest.TestCase):
    def test_post_capture_stock_can_fund_repels_without_overselling_or_spending_reserves(self):
        bag = {'X_ATTACK': 8, 'X_DEFEND': 4, 'GUARD_SPEC': 2, 'HYPER_POTION': 13}
        money = 3352
        game = SimpleNamespace(bag_count=lambda item: bag.get(item, 0),
                               st=lambda: {'money': money})
        sales = driver.ruby_repel_sales(game)
        for item, quantity in sales.items():
            self.assertGreater(quantity, 0)
            self.assertLessEqual(quantity, bag[item])
            bag[item] -= quantity
            money += quantity * driver.item_price(item) // 2
        self.assertGreaterEqual(money - 18 * driver.item_price('REPEL'), 500)
        for item, reserve in [('X_ATTACK', 4), ('X_DEFEND', 2), ('GUARD_SPEC', 1), ('HYPER_POTION', 8)]:
            self.assertGreaterEqual(bag[item], reserve)

    def test_existing_repels_avoid_selling_supplies_again(self):
        game = SimpleNamespace(bag_count=lambda item: 18 if item == 'REPEL' else 0,
                               st=lambda: {'money': 500})
        self.assertEqual(driver.ruby_repel_sales(game), {})

    def test_unfunded_cave_trip_stops_before_mart_input(self):
        game = SimpleNamespace(bag_count=lambda item: 8 if item == 'HYPER_POTION' else 0,
                               st=lambda: {'money': 0})
        with self.assertRaisesRegex(AssertionError, 'REPEL supply plan still needs'):
            driver.ruby_repel_sales(game)


class SeafoamCurrent(unittest.TestCase):
    def test_crossing_requires_effective_current_flag_and_both_drain_rocks(self):
        for stopped in (False, True):
            for rocks in range(3):
                with self.subTest(stopped=stopped, rocks=rocks):
                    state = {'seafoam': {'b3f': {
                        'current_stopped': stopped, 'drain_boulders': rocks}}}
                    game = SimpleNamespace(st=lambda: state)
                    self.assertEqual(driver.seafoam_current_ready(game),
                                     stopped and rocks == 2)

    def test_old_debug_binary_cannot_silently_skip_or_replay_the_rock_chain(self):
        game = SimpleNamespace(st=lambda: {'flags': ['FLAG_STOPPED_SEAFOAM_B3F_CURRENT']})
        with self.assertRaisesRegex(AssertionError, 'rebuild the debug-server'):
            driver.seafoam_current_ready(game)


class OakUpgrade(unittest.TestCase):
    def scene(self, directory, *, busy=False, magic=0xB9, scene=8):
        state = {'map': 'PalletTown_ProfessorOaksLab', 'mode': 'overworld',
                 'flags': ['FLAG_SYS_GAME_CLEAR', 'FLAG_WORLD_MAP_ONE_ISLAND'],
                 'party': [], 'money': 500}
        path = Path(directory) / 'play.json'

        def interact(**kwargs):
            state['flags'].append('FLAG_SYS_NATIONAL_DEX')
            state['script'] = busy
            state['locked_all'] = busy

        def save():
            self.assertFalse(state.get('script'), 'must not save mid-scene')
            path.write_text(json.dumps({
                'flags': state['flags'], 'story_flags': [],
                'national_dex_magic': magic,
                'vars': [['VAR_NATIONAL_DEX', 0x6258],
                         ['VAR_MAP_SCENE_PALLET_TOWN_OAK', 3],
                         ['VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB', scene]],
            }))

        return SimpleNamespace(
            st=lambda: state, pos=lambda: (state['map'], 6, 4), save_path=path,
            bag_count=lambda item: 0, d=SimpleNamespace(press=Mock()), step=Mock(),
            interact=Mock(side_effect=interact), save=Mock(side_effect=save),
        )

    def test_original_upgrade_needs_no_port_marker_and_saves_after_the_scene(self):
        with TemporaryDirectory() as directory:
            game = self.scene(directory)
            evidence = Mock()
            with patch.object(driver, 'walk') as walk:
                driver.oak_national_dex(game, evidence, set(), [], 0)
            game.save.assert_called_once()
            evidence.assert_called_once_with('m33', game.st())
            self.assertEqual([call.args[1:] for call in walk.call_args_list], [(6, 4)])
            self.assertEqual(json.loads(game.save_path.read_text())['story_flags'], [])

    def test_upgrade_flag_during_closing_speech_is_not_a_checkpoint(self):
        with TemporaryDirectory() as directory:
            game = self.scene(directory, busy=True)
            evidence = Mock()
            with patch.object(driver, 'walk'), self.assertRaisesRegex(
                    AssertionError, 'has not returned field control'):
                driver.oak_national_dex(game, evidence, set(), [], 0)
            game.save.assert_not_called()
            evidence.assert_not_called()

    def test_original_magic_and_rival_exit_must_both_persist(self):
        for options, message in [({'magic': 0}, 'magic byte'),
                                 ({'scene': 6}, "rival's exit")]:
            with self.subTest(options=options), TemporaryDirectory() as directory:
                game = self.scene(directory, **options)
                evidence = Mock()
                with patch.object(driver, 'walk'), self.assertRaisesRegex(AssertionError, message):
                    driver.oak_national_dex(game, evidence, set(), [], 0)
                evidence.assert_not_called()


if __name__ == '__main__':
    unittest.main()
