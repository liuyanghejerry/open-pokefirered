"""Battle driver must acknowledge a real field intro before waiting for battle."""
import unittest
import frlg
import playthrough_frlg as driver

class Course:
    battle_loop = frlg.Game.battle_loop
    in_battle_chain = frlg.Game.in_battle_chain
    def __init__(self, mode, post):
        self.phase=mode;self.post=post;self.battles=0;self.reads=0;self.actions=[]
        self.party=[{'sp':'CHARMANDER','hp':20,'max':20,'moves':['SCRATCH']}]
    def st(self):return {'mode':self.phase,'party':self.party}
    def steer_level_up_learning(self,state):return False
    def battle_state(self):
        return ({'phase':'menu','cursor':0,'hp':20,'max':20,
                 'player_species':'CHARMANDER','party':self.party}
                if self.phase=='battle' else {})
    def step(self,frames):
        if self.phase=='sight':self.phase='dialog'
        elif self.phase in ('encounter','trainer_intro'):self.phase='battle'
    def wait(self,condition,frames,must=True):
        self.step(frames)
        reached=(self.phase=='battle' if condition=='battle' else self.phase=='overworld')
        if must and not reached:raise AssertionError('field intro still owns its button wait')
        return {'reached':reached}
    def interact(self):
        assert self.phase=='dialog'
        self.reads+=1
        self.phase='battle' if not self.actions else 'overworld'
        return 'original trainer speech'
    def tap(self,key):
        assert self.phase=='battle' and key=='a'
        self.actions.append(key);self.phase='dialog' if self.post else 'overworld'

class Prelude(unittest.TestCase):
    def test_sight_intro_and_post_battle_text_keep_their_own_input(self):
        for mode in ('sight','dialog','encounter','trainer_intro'):
            for post in (False,True):
                with self.subTest(mode=mode,post=post):
                    g=Course(mode,post)
                    self.assertEqual(g.battle_loop(max_iters=20)['mode'],'overworld')
                    self.assertEqual(g.actions,['a'])
                    self.assertEqual(g.reads,int(mode in ('sight','dialog'))+int(post))
                    self.assertEqual(g.battles,1)


class BossCourse:
    def __init__(self, intro_taps=0, items=1):
        self.intro_taps = intro_taps
        self.phase = 'intro' if intro_taps else 'menu'
        self.items = items
        self.actions = []

    def st(self):
        return {'mode': 'battle', 'party': [{'sp': 'CHARIZARD', 'lv': 49, 'hp': 100}],
                'bag': [f'X_ATTACKx{self.items}'] if self.items else []}

    def battle_state(self):
        return {'phase': self.phase, 'cursor': 0,
                'msg': 'CHARIZARD ATTACK rose!' if self.phase == 'turn' else ''}

    def bag_count(self, name):
        assert name == 'X_ATTACK'
        return self.items

    def in_battle_chain(self):
        return True

    def tap(self, key):
        assert key == 'a' and self.phase in ('intro', 'turn')
        if self.phase == 'intro':
            self.intro_taps -= 1
            if not self.intro_taps:
                self.phase = 'menu'
        else:
            self.phase = 'menu'

    def battle_action(self, action):
        assert self.phase == 'menu' and action == 'BAG'
        self.phase = 'bag'
        self.actions.append(action)

    def bag_use(self, name):
        assert self.phase == 'bag' and name == 'X_ATTACK' and self.items > 0
        self.items -= 1
        self.phase = 'turn'
        self.actions.append(name)


class BossPrelude(unittest.TestCase):
    def test_original_silph_intro_finishes_before_the_first_item_turn(self):
        game = BossCourse(intro_taps=66)
        driver.boss_boost(game, times=1)
        self.assertEqual(game.actions, ['BAG', 'X_ATTACK'])
        self.assertEqual(game.items, 0)
        self.assertEqual(game.phase, 'menu')

    def test_one_remaining_item_does_not_plan_a_second_use(self):
        game = BossCourse(items=1)
        driver.boss_boost(game, times=2)
        self.assertEqual(game.actions, ['BAG', 'X_ATTACK'])
        self.assertEqual(game.items, 0)

    def test_empty_bag_does_not_send_battle_input(self):
        game = BossCourse(intro_taps=66, items=0)
        driver.boss_boost(game, times=2)
        self.assertEqual(game.actions, [])
        self.assertEqual(game.intro_taps, 66)


class LeagueCourse:
    whiteouts = 0

    def __init__(self, already_choosing=False):
        self.phase = 'switch' if already_choosing else 'menu'
        self.items = 2
        self.actions = []

    def st(self):
        return {'mode': 'battle', 'battle': self.battle_state()}

    def battle_state(self):
        return {'phase': self.phase, 'hp': 0 if self.phase == 'switch' else 100,
                'max': 100, 'cursor': 0, 'msg': 'CHARIZARD\'s ATTACK rose!',
                'party_menu': {'purpose': 'Required', 'cursor': 0}
                if self.phase == 'switch' else None}

    def bag_count(self, name):
        return self.items if name == 'X_ATTACK' else 0

    def in_battle_chain(self):
        return True

    def battle_action(self, action):
        assert self.phase == 'menu' and action == 'BAG'
        self.actions.append(action)

    def bag_use(self, name):
        assert name == 'X_ATTACK'
        self.items -= 1
        self.phase = 'turn'
        self.actions.append(name)

    def tap(self, key):
        assert self.phase != 'switch', 'party input must be handed to the replacement driver'
        self.actions.append(key)
        # The free enemy strike after this item knocks out the lead.
        self.phase = 'switch'


class LeaguePrelude(unittest.TestCase):
    def test_custom_medicine_turn_that_faints_the_lead_stops_before_boost(self):
        g = LeagueCourse()
        original = g.battle_state
        g.battle_state = lambda: dict(original(), hp=0 if g.phase == 'switch' else 50)
        g.bag_count = lambda name: 1 if name in ('X_ATTACK', 'FULL_RESTORE') else 0
        def medicine(item):
            g.actions.append(item)
            g.phase = 'switch'
        g.use_item_in_battle = medicine
        result = driver.league_boost(g, boost=(('X_ATTACK', 1),), item='FULL_RESTORE')
        self.assertEqual(result['battle']['phase'], 'switch')
        self.assertEqual(g.actions, ['FULL_RESTORE'])

    def test_sapphire_preparation_hands_faint_to_shared_battle_driver(self):
        from unittest.mock import patch
        import sapphire_playthrough as sapphire
        g = LeagueCourse()
        original = g.battle_state
        g.battle_state = lambda: dict(original(), trainer='RUIN MANIAC STANLY')
        def finish(game, **kwargs):
            self.assertEqual(game.phase, 'switch')
            self.assertTrue(kwargs['revive'])
            self.assertTrue(kwargs['follow_lead'])
        with patch.object(sapphire, 'road_item', return_value='HYPER_POTION'), \
                patch.object(sapphire, 'road_battle', side_effect=finish) as battle:
            sapphire.quest_battle(g)
        battle.assert_called_once()
        self.assertEqual(g.actions, ['BAG', 'X_ATTACK', 'a'])
        self.assertEqual(g.items, 1)

    def test_existing_required_choice_is_not_mashed_while_waiting_for_next_item(self):
        g = LeagueCourse(already_choosing=True)
        result = driver.league_boost(g, boost=(('X_ATTACK', 2),))
        self.assertEqual(result['battle']['party_menu']['purpose'], 'Required')
        self.assertEqual(g.actions, [])
        self.assertEqual(g.items, 2)

    def test_faint_during_item_turn_hands_over_without_selecting_fallen_lead(self):
        g = LeagueCourse()
        result = driver.league_boost(g, boost=(('X_ATTACK', 2),))
        self.assertEqual(result['battle']['phase'], 'switch')
        self.assertEqual(g.actions, ['BAG', 'X_ATTACK', 'a'])
        self.assertEqual(g.items, 1)

if __name__=='__main__':unittest.main()
