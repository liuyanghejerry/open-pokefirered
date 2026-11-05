"""Regression for the real Fuchsia ReturnMessage/weather-fade wait."""
import unittest
from frlg import Game


class ShopClose(unittest.TestCase):
    def test_receipt_and_delayed_field_return_only_receive_owned_buttons(self):
        game = object.__new__(Game)
        phase = ['receipt']
        remaining = [0]
        buttons = []

        def state():
            if phase[0] == 'done':
                return {'mode': 'overworld', 'locked': False, 'script': None}
            if phase[0] == 'goodbye':
                return {'mode': 'dialog', 'locked': True}
            shop = {'phase': 'List', 'sell': False, 'buy_ready': True}
            if phase[0] == 'receipt':
                shop['await_ack'] = True
            elif phase[0] == 'list_loading':
                shop['buy_ready'] = False
            elif phase[0] == 'field_return':
                shop.update(phase='ReturnMessage', buy_ready=False,
                            field_return={'state': 5, 'palette_active': True})
            elif phase[0] == 'entry':
                shop['phase'] = 'Entry'
            return {'mode': 'shop', 'shop': shop}

        def tap(button):
            buttons.append((phase[0], button))
            if phase[0] == 'receipt' and button == 'a':
                phase[0], remaining[0] = 'list_loading', 96
            elif phase[0] == 'list' and button == 'b':
                phase[0], remaining[0] = 'field_return', 180
            elif phase[0] == 'entry' and button == 'b':
                phase[0] = 'goodbye'
            else:
                self.fail('button sent during a callback or purchase confirmation')

        def step(frames):
            self.assertIn(phase[0], ('list_loading', 'field_return'))
            remaining[0] -= frames
            if remaining[0] <= 0:
                phase[0] = 'list' if phase[0] == 'list_loading' else 'entry'

        game.st, game.tap, game.step = state, tap, step
        game.interact = lambda: phase.__setitem__(0, 'done')
        self.assertEqual(game.shop_close()['mode'], 'overworld')
        self.assertEqual(buttons, [('receipt', 'a'), ('list', 'b'), ('entry', 'b')])


if __name__ == '__main__':
    unittest.main()
