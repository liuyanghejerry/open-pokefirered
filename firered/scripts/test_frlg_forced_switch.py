"""Actual required-party input ownership must precede optional-screen cancel."""
import unittest
import playthrough_frlg as driver


class Course:
    whiteouts = battles = 0

    def __init__(self, reject=None):
        self.d = self
        self.keys, self.selected, self.reject = [], None, reject
        self.battle = {'phase': 'switch', 'hp': 0, 'max': 221, 'switch_cursor': 1,
                       'party': [{'sp': 'CHARIZARD', 'hp': 0, 'max': 221},
                                 {'sp': 'ODDISHAAAA', 'hp': 59, 'max': 59},
                                 {'sp': 'RATICATE', 'hp': 64, 'max': 64}],
                       'substitute_state': {'history': {'required_switch': True}}}

    def st(self):
        # Field party is the frozen pre-battle snapshot, not current HP.
        return {'mode': 'battle' if self.selected is None else 'overworld',
                'battle': self.battle, 'party': [{'sp': 'CHARIZARD', 'hp': 195, 'max': 221}]}

    def steer_level_up_learning(self, state):
        return False

    def wait(self, *args, **kwargs):
        pass

    def step(self, frames):
        pass

    def press(self, key):
        self.keys.append(key)
        if key == 'down':
            self.battle['switch_cursor'] = (self.battle['switch_cursor'] + 1) % (len(self.battle['party']) + 1)
            self.battle['switch_msg'] = None

    def tap(self, key, gap=1):
        menu = self.battle.get('party_menu') or {}
        if menu.get('refusal'):
            self.keys.append(key)
            printer = menu['video']['menus']['printer']
            if key in ('a', 'b') and printer['waiting_new_ab']:
                menu['refusal'] = False
                self.battle['switch_msg'] = None
            return
        if 'action' in menu:
            action = menu['action']
            if action is not None:
                self.keys.append(key)
                if key == 'b':
                    menu['action'] = None
                elif key == 'up':
                    menu['action'] = max(0, action - 1)
                elif key == 'a' and action == 0:
                    self.selected = self.battle['switch_cursor']
                return
            if key == 'a':
                self.keys.append(key)
                menu['action'] = 0
                return
        self.press(key)
        if key == 'a':
            row = self.battle['switch_cursor']
            if row == self.reject:
                self.battle['switch_msg'] = 'An EGG cannot battle!'
            else:
                self.selected = row


class RequiredParty(unittest.TestCase):
    def test_wrong_members_action_menu_is_closed_before_party_navigation(self):
        g = Course()
        g.battle['switch_cursor'] = 0
        menu = g.battle['party_menu'] = {
            'phase': 'Picking', 'purpose': 'Required', 'refusal': False, 'action': 2,
        }
        memo = {}
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, None))
        self.assertEqual(g.keys, ['b'])
        self.assertIsNone(menu['action'], 'B only closes the member actions, not required replacement')
        for _ in range(6):
            driver.required_party_input(g, g.battle, memo)
            if g.selected is not None:
                break
        self.assertEqual(g.selected, 2)
        self.assertEqual(g.keys, ['b', 'down', 'down', 'a', 'a'])

    def test_correct_member_actions_select_send_out_before_confirming(self):
        g = Course()
        g.battle['switch_cursor'] = 2
        g.battle['party_menu'] = {
            'phase': 'Picking', 'purpose': 'Required', 'refusal': False, 'action': 2,
        }
        memo = {}
        for _ in range(3):
            driver.required_party_input(g, g.battle, memo)
        self.assertEqual(g.selected, 2)
        self.assertEqual(g.keys, ['up', 'up', 'a'])

    def test_accepted_member_waits_for_reshow_without_more_selection_input(self):
        g = Course()
        g.battle['party_menu'] = {'phase': 'Rebuild', 'purpose': 'Required',
                                  'response': 'Member(2)', 'action': None}
        self.assertEqual(driver.required_party_input(g, g.battle, {}), (True, None))
        self.assertEqual(g.keys, [])

    def test_native_refusal_must_be_acknowledged_before_moving_off_fainted_lead(self):
        g = Course()
        g.battle['switch_cursor'] = 0
        g.battle['switch_msg'] = 'CHARIZARD has no energy left to battle!'
        menu = g.battle['party_menu'] = {
            'phase': 'Picking', 'purpose': 'Required', 'refusal': True,
            'video': {'menus': {'printer': {'waiting_new_ab': False}}},
        }
        memo = {}
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, None))
        self.assertEqual(g.keys, [], 'printing owns input; navigation cannot dismiss it')
        menu['video']['menus']['printer']['waiting_new_ab'] = True
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, None))
        self.assertEqual(g.keys, ['a'], 'acknowledge an already-open refusal without selecting a row')
        self.assertIsNone(g.selected)
        menu['refusal'] = False
        g.battle['switch_msg'] = None
        g.keys.clear()
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, None))
        self.assertEqual(g.keys, ['down'], 'only after dismissal may the chooser navigate')

    def test_native_refused_attempt_is_skipped_after_its_acknowledgement(self):
        g = Course()
        g.battle['switch_cursor'] = 2
        g.battle['switch_msg'] = 'An EGG cannot battle!'
        menu = g.battle['party_menu'] = {
            'phase': 'Picking', 'refusal': True,
            'video': {'menus': {'printer': {'waiting_new_ab': True}}},
        }
        memo = {'attempt': 2}
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, None))
        self.assertEqual(memo['refused'], {2})
        self.assertNotIn('attempt', memo)
        menu['refusal'] = False
        # The compatibility line can outlive the modal window. It must not
        # make a later, otherwise valid selection into another refusal.
        g.battle['switch_cursor'] = 1
        self.assertEqual(driver.required_party_input(g, g.battle, memo), (True, 1))
        self.assertEqual(memo['refused'], {2})

    def test_required_replacement_keeps_native_fainted_lead_eligible_for_revive(self):
        party = [{'sp': 'CHARIZARD', 'hp': 195, 'max': 221},
                 {'sp': 'GLOOM', 'hp': 59, 'max': 59},
                 {'sp': 'RATICATE', 'hp': 64, 'max': 64}]
        roster = driver.BattleRoster(party)
        g = Course()
        roster.observe(g.battle)
        self.assertEqual(roster.hp[0], 0, 'read the native fallen row before selecting backup')
        roster.expect_switch(2)
        roster.observe({'hp': 64, 'max': 64, 'party': [party[2], party[1],
                        {'sp': 'CHARIZARD', 'hp': 0, 'max': 221}]})
        self.assertEqual(roster.active(), 2)
        self.assertEqual(roster.first_fainted(), 0, 'REVIVE must target the actual fallen lead')

    def test_legacy_zero_bar_does_not_override_a_live_party_row(self):
        roster = driver.BattleRoster([{'sp': 'VENOMOTH', 'hp': 50, 'max': 100}])
        roster.observe({'hp': 0, 'max': 100, 'party': [{'sp': 'VENOMOTH', 'hp': 50, 'max': 100}]})
        self.assertEqual(roster.hp, [50])

    def test_road_driver_selects_live_battle_row_despite_stale_field_hp(self):
        g = Course()
        driver.road_battle(g, max_iters=5)
        self.assertEqual(g.keys, ['down', 'a'])
        self.assertEqual(g.selected, 2)
        self.assertEqual(g.battles, 1)

    def test_refused_row_does_not_cancel_required_chooser(self):
        g = Course(reject=2)
        memo = {}
        for _ in range(10):
            driver.required_party_input(g, g.battle, memo)
            if g.selected is not None:
                break
        self.assertEqual(g.selected, 1)
        self.assertNotIn('b', g.keys)

    def test_optional_chooser_is_left_to_existing_cancel_path(self):
        g = Course()
        g.battle['hp'] = g.battle['party'][0]['hp'] = 100
        g.battle['substitute_state']['history']['required_switch'] = False
        self.assertEqual(driver.required_party_input(g, g.battle, {}), (False, None))
        self.assertEqual(g.keys, [])

    def test_no_live_row_fails_without_fabricating_a_switch(self):
        g = Course()
        for row in g.battle['party']:
            row['hp'] = 0
        with self.assertRaisesRegex(AssertionError, 'no accepted live party row'):
            driver.required_party_input(g, g.battle, {})
        self.assertEqual(g.keys, [])


if __name__ == '__main__':
    unittest.main()
