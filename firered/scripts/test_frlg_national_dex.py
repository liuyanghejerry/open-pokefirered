"""The postgame tour resumes the player's actual caught-species record."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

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


if __name__ == '__main__':
    unittest.main()
