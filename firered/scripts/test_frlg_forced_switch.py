"""Actual required-party input ownership must precede optional-screen cancel."""
import unittest
from types import SimpleNamespace
import playthrough_frlg as driver
from frlg import Game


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
    def test_wild_use_next_waits_for_the_native_decision_input(self):
        actions = []
        g = SimpleNamespace(tap=lambda key, gap: actions.append(key),
                            step=lambda frames: actions.append(('wait', frames)))
        decision = {'phase': 'Text', 'cursor': 1}
        battle = {'phase': 'resolving', 'hp': 0, 'replacement': {
            'player': True, 'reason': 'UseNext', 'phase': 'Decision', 'decision': decision}}
        self.assertEqual(driver.required_party_input(g, battle, {}), (True, None))
        self.assertEqual(actions, [('wait', 4)])
        decision['phase'] = 'Input'
        driver.required_party_input(g, battle, {})
        decision['cursor'] = 0
        driver.required_party_input(g, battle, {})
        self.assertEqual(actions, [('wait', 4), 'up', 'a'])

    def test_navigation_battle_cancels_optional_shift_instead_of_reselecting_active(self):
        state = {'mode': 'battle', 'battle': {'phase': 'switch', 'hp': 186,
                 'party': [{'sp': 'CHARIZARD', 'hp': 186, 'max': 210}],
                 'party_menu': {'purpose': 'Shift', 'phase': 'Picking', 'refusal': True}}}
        keys = []
        def tap(key):
            self.assertEqual(key, 'b', 'A repeatedly selects the already active member')
            keys.append(key)
            state['mode'] = 'overworld'
        g = SimpleNamespace(st=lambda: state, steer_level_up_learning=lambda s: False,
                            tap=tap, battles=0)
        self.assertEqual(Game.battle_loop(g, max_iters=3)['mode'], 'overworld')
        self.assertEqual((keys, g.battles), (['b'], 1))

    def test_navigation_battle_answers_required_party_selection(self):
        g = Course()
        self.assertEqual(Game.battle_loop(g, max_iters=8)['mode'], 'overworld')
        self.assertEqual(g.selected, 2)

    def test_named_fight_cancels_optional_shift_without_selecting_active_member(self):
        state = {'mode': 'battle', 'party': [{'moves': ['ABSORB']}],
                 'battle': {'phase': 'switch', 'hp': 41, 'max': 45,
                            'party': [{'sp': 'ODDISH', 'hp': 41, 'max': 45}],
                            'party_menu': {'purpose': 'Shift', 'phase': 'Picking'}}}
        keys = []

        def tap(key):
            self.assertEqual(key, 'b', 'A reselects the already active member')
            keys.append(key)
            state['mode'] = 'overworld'

        g = SimpleNamespace(st=lambda: state, whiteouts=0,
                            steer_level_up_learning=lambda s: False, tap=tap,
                            battle_state=lambda: state['battle'],
                            wait=lambda *a, **kw: None)
        self.assertEqual(driver.fight(g, moves=['ABSORB'], max_iters=3)['mode'], 'overworld')
        self.assertEqual(keys, ['b'])

    def test_named_fight_selects_required_replacement_using_live_hp(self):
        g = Course()
        g.battle['move_count'] = 1
        g.battle_state = lambda: g.battle
        self.assertEqual(driver.fight(g, moves=['ABSORB'], max_iters=8)['mode'], 'overworld')
        self.assertEqual(g.selected, 2)
        self.assertEqual(g.keys, ['down', 'a'])

    def test_named_fight_leaves_bag_and_selects_fight_after_item_turn(self):
        battle = {'phase': 'bag', 'cursor': 1}
        state = {'mode': 'battle', 'battle': battle, 'party': [{'moves': ['ABSORB']}]}
        actions = []

        def tap(key):
            actions.append(key)
            if battle['phase'] == 'bag':
                self.assertEqual(key, 'b')
                battle['phase'] = 'menu'
            else:
                self.assertEqual((key, battle['cursor']), ('a', 0))
                state['mode'] = 'overworld'

        def menu_to(cursor):
            actions.append(('menu', cursor))
            battle['cursor'] = cursor

        g = SimpleNamespace(st=lambda: state, whiteouts=0,
                            steer_level_up_learning=lambda s: False, tap=tap,
                            battle_state=lambda: battle, battle_menu_to=menu_to,
                            wait=lambda *a, **kw: None)
        self.assertEqual(driver.fight(g, moves=['ABSORB'], max_iters=4)['mode'], 'overworld')
        self.assertEqual(actions, ['b', ('menu', 0), 'a'])

    def test_optional_switch_uses_current_party_hp_after_an_earlier_revive(self):
        battle = {'phase': 'menu', 'party': [{'hp': 10}, {'hp': 101}], 'switch_cursor': 1}
        def field():
            self.fail('field party is frozen and may still show the revived member as fainted')
        g = SimpleNamespace(st=field, battle_state=lambda: battle,
                            battle_action=lambda action: battle.update(phase='switch'),
                            tap=lambda key: battle.update(phase='menu'))
        self.assertEqual(Game.switch_in(g, 1), 1)

    def test_road_selects_fight_after_shift_returns_with_bag_highlighted(self):
        battle = {'phase': 'bag', 'cursor': 1, 'party': [{'sp': 'CHARIZARD', 'hp': 183, 'max': 208}]}
        state = {'mode': 'battle', 'battle': battle, 'party': [{'sp': 'CHARIZARD', 'max': 205}]}
        actions = []
        def tap(key):
            actions.append(key)
            if battle['phase'] == 'bag':
                self.assertEqual(key, 'b', 'a closed medicine task leaves an optional bag page')
                battle['phase'] = 'menu'
            else:
                self.assertEqual((key, battle['cursor']), ('a', 0))
                state['mode'] = 'overworld'
        def menu_to(cursor):
            actions.append(('menu', cursor))
            battle['cursor'] = cursor
        g = SimpleNamespace(whiteouts=0, battles=0, st=lambda: state,
                            steer_level_up_learning=lambda s: False, tap=tap,
                            battle_menu_to=menu_to, wait=lambda *a, **kw: None)
        driver.road_battle(g, max_iters=4)
        self.assertEqual(actions, ['b', ('menu', 0), 'a'])

    def test_opening_matchup_hands_over_at_the_next_foes_first_action_menu(self):
        battle = {'phase': 'resolving', 'foe': 'HITMONCHAN', 'hp': 170}
        state = {'mode': 'battle', 'party': [{'sp': 'CHARIZARD', 'max': 202}], 'battle': battle}
        keys = []

        def tap(key):
            keys.append(key)
            battle['phase'] = 'menu'

        game = SimpleNamespace(st=lambda: state, steer_level_up_learning=lambda s: False,
                               whiteouts=0, battles=0, tap=tap)
        self.assertIs(driver.road_battle(game, opening_foe='ONIX', max_iters=2), state)
        self.assertEqual((keys, game.battles), (['a'], 0))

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
        for i, mon in enumerate(party):
            mon['identity'] = [0, i, mon['sp']]
        roster = driver.BattleRoster(party)
        g = Course()
        g.battle['party'] = [dict(mon) for mon in party]
        g.battle['party'][0]['hp'] = 0
        roster.observe(g.battle)
        self.assertEqual(roster.hp[0], 0, 'read the native fallen row before selecting backup')
        roster.observe({'hp': 64, 'max': 64, 'party': [party[2], party[1],
                        {**party[0], 'hp': 0}]})
        self.assertEqual(roster.active(), 2)
        self.assertEqual(roster.slot_of(0), 2, 'REVIVE must target the actual fallen lead')
        self.assertEqual(roster.hp[0], 0)

    def test_legacy_zero_bar_does_not_override_a_live_party_row(self):
        row = {'identity': [0, 10, 'VENOMOTH'], 'sp': 'VENOMOTH', 'hp': 50, 'max': 100}
        roster = driver.BattleRoster([row])
        roster.observe({'hp': 0, 'max': 100, 'party': [row]})
        self.assertEqual(roster.hp, [50])

    def test_equal_names_and_max_hp_do_not_hide_a_swap_or_level_up(self):
        a = {'identity': [0, 11, 'DITTO'], 'sp': 'SAME', 'hp': 50, 'max': 100}
        b = {**a, 'identity': [0, 12, 'DITTO']}
        roster = driver.BattleRoster([a, b])
        roster.observe({'party': [b, {**a, 'hp': 0}]})
        self.assertEqual((roster.active(), roster.slot_of(0), roster.hp[0]), (1, 1, 0))
        roster.observe({'party': [{**b, 'max': 102, 'hp': 52}, {**a, 'hp': 50}]})
        self.assertEqual(roster.order, [1, 0])
        self.assertEqual(roster.hp, [50, 52], 'read the actual revived HP without predicting it')
        self.assertEqual(roster.max, [100, 102])

    def test_ambiguous_fixture_identity_is_not_guessed_from_hp(self):
        mon = {'identity': [0, 0, 'DITTO'], 'hp': 50, 'max': 100}
        with self.assertRaisesRegex(AssertionError, 'ambiguous party identities'):
            driver.BattleRoster([mon, mon])

    def test_second_fainted_member_can_be_the_explicit_revive_target(self):
        party = [
            {'identity': [0, 1, 'CHARIZARD'], 'sp': 'NICK', 'hp': 200, 'max': 200},
            {'identity': [0, 2, 'ODDISH'], 'sp': 'NICK', 'hp': 50, 'max': 50},
            {'identity': [0, 3, 'PIDGEY'], 'sp': 'NICK', 'hp': 50, 'max': 50},
        ]
        state = {'mode': 'battle', 'party': party,
                 'battle': {'phase': 'menu', 'hp': 50, 'max': 50,
                            'party': [party[2], {**party[1], 'hp': 0}, {**party[0], 'hp': 0}]}}
        uses = []
        def revive(item, slot=None):
            uses.append((item, slot))
            state['mode'] = 'overworld'
            return 'NICK\'s HP was restored by 100 point(s).'
        g = SimpleNamespace(whiteouts=0, battles=0, st=lambda: state,
                            steer_level_up_learning=lambda s: False,
                            bag_count=lambda name: int(name == 'REVIVE'),
                            revive_in_battle=revive, wait=lambda *a, **kw: None)
        driver.road_battle(g, revive=True, max_iters=3)
        self.assertEqual(uses, [('REVIVE', 2)])

    def test_cure_reads_live_battle_status_despite_healthy_field_copy(self):
        for status, confusion in [('Poison', 0), ('None', 3)]:
            with self.subTest(status=status, confusion=confusion):
                state = {'mode': 'battle', 'party': [{'sp': 'CHARIZARD', 'status': 'None'}],
                         'battle': {'phase': 'menu', 'hp': 100, 'max': 200,
                                    'party': [{'sp': 'NICK', 'hp': 100, 'max': 200,
                                               'status': status, 'confusion': confusion}]}}
                uses = []
                def use(item):
                    uses.append(item)
                    state['mode'] = 'overworld'
                g = SimpleNamespace(whiteouts=0, battles=0, st=lambda: state,
                                    steer_level_up_learning=lambda s: False,
                                    bag_count=lambda name: int(name == 'FULL_HEAL'),
                                    use_item_in_battle=use, wait=lambda *a, **kw: None)
                driver.road_battle(g, cure_status=True, max_iters=3)
                self.assertEqual(uses, ['FULL_HEAL'])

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
