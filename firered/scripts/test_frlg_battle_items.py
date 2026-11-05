"""A successful medicine turn can hand input to required party replacement."""
import unittest

from frlg import Game


class MedicineCourse:
    use_item_in_battle = Game.use_item_in_battle

    def __init__(self):
        self.phase = 'menu'
        self.count = 1
        self.keys = []
        self.party = [{'hp': 49}, {'hp': 0}]

    def battle_state(self):
        target = None
        if self.phase in ('target', 'healed'):
            target = {'cursor': 1, 'hp': None,
                      'line': 'CHARIZARD\'s HP was restored by 101 point(s).'
                      if self.phase == 'healed' else None}
        return {'phase': self.phase, 'party': self.party, 'item_target': target,
                'msg': '', 'cursor': 1,
                'party_menu': {'purpose': 'Required'} if self.phase == 'switch' else None}

    def bag_count(self, item):
        assert item == 'REVIVE'
        return self.count

    def battle_action(self, action):
        assert self.phase == 'menu' and action == 'BAG'

    def bag_use(self, item):
        assert item == 'REVIVE'
        self.phase = 'target'

    def tap(self, key, gap=12):
        assert self.phase != 'switch', 'item driver must not select the fallen member'
        assert key == 'a'
        self.keys.append(key)
        if self.phase == 'target':
            self.phase = 'healed'
            self.count = 0
            self.party[1]['hp'] = 101
        elif self.phase == 'healed':
            self.phase = 'resolving'
        else:
            # The opponent defeats the active backup after REVIVE succeeds.
            self.party[0]['hp'] = 0
            self.phase = 'switch'


class MedicineHandoff(unittest.TestCase):
    def test_successful_revive_returns_at_required_switch_after_enemy_attack(self):
        g = MedicineCourse()
        self.assertEqual(g.use_item_in_battle('REVIVE', slot=1), 101)
        self.assertEqual(g.count, 0)
        self.assertEqual(g.party, [{'hp': 0}, {'hp': 101}])
        self.assertEqual(g.phase, 'switch')
        self.assertEqual(g.keys, ['a', 'a', 'a'])


if __name__ == '__main__':
    unittest.main()
