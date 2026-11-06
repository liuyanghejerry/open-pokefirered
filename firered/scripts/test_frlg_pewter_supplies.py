"""Pewter's ordinary shopping route must respect the actual adventure wallet."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import playthrough_frlg as p


class PewterShop:
    def __init__(self, money):
        self.money = money
        self.map = 'PewterCity'
        self.mode = 'overworld'
        self.bag = {'POTION': 1, 'POKE_BALL': 5}
        self.bought = []
        self.d = SimpleNamespace(press=self.press)

    def st(self):
        return {'map': self.map, 'mode': self.mode, 'money': self.money,
                'bag': [f'{item}x{count}' for item, count in self.bag.items()]}

    def pos(self):
        return self.map, 4, 6

    def nav_to(self, *args, **kwargs):
        pass

    def face(self, direction):
        pass

    def step(self, frames):
        pass

    def wait(self, event, *args, **kwargs):
        if event == 'shop_open':
            assert self.mode == 'shop'

    def press(self, button):
        if button == 'up':
            self.map = 'PewterCity_Mart'
        elif button == 'a':
            self.mode = 'shop'
        elif button == 'b':
            self.mode = 'overworld'
        elif button == 'down':
            assert self.mode == 'overworld', 'the shop must release the field first'
            self.map = 'PewterCity'

    def bag_count(self, item):
        return self.bag.get(item, 0)

    def shop_buy(self, item, qty):
        price = {'POTION': 300, 'REPEL': 350, 'POKE_BALL': 200}[item]
        assert 0 < qty <= self.money // price, 'requested an unaffordable quantity'
        self.money -= price * qty
        self.bag[item] = self.bag_count(item) + qty
        self.bought.append((item, qty))

    def shop_close(self):
        self.mode = 'overworld'


class PewterSupplies(unittest.TestCase):
    def buy(self, game):
        with patch.object(p, 'to_pewter'):
            p._buy_potions(game, 8, repels=4, balls=6)
        self.assertEqual(game.map, 'PewterCity')
        self.assertEqual(game.mode, 'overworld')

    def test_short_wallet_caps_each_purchase_using_the_remaining_money(self):
        game = PewterShop(860)
        self.buy(game)
        self.assertEqual(game.bought, [('POTION', 2), ('POKE_BALL', 1)])
        self.assertEqual(game.bag, {'POTION': 3, 'POKE_BALL': 6})
        self.assertEqual(game.money, 60)

    def test_full_wallet_keeps_the_requested_kit_and_existing_items(self):
        game = PewterShop(10000)
        self.buy(game)
        self.assertEqual(game.bought, [('POTION', 8), ('REPEL', 4), ('POKE_BALL', 6)])
        self.assertEqual(game.bag, {'POTION': 9, 'POKE_BALL': 11, 'REPEL': 4})
        self.assertEqual(game.money, 5000)

    def test_no_affordable_purchase_still_closes_the_native_shop(self):
        game = PewterShop(150)
        self.buy(game)
        self.assertEqual(game.bought, [])
        self.assertEqual(game.bag, {'POTION': 1, 'POKE_BALL': 5})
        self.assertEqual(game.money, 150)


if __name__ == '__main__':
    unittest.main()
