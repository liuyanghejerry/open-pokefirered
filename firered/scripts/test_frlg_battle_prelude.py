"""Battle driver must acknowledge a real field intro before waiting for battle."""
import unittest
import frlg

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

if __name__=='__main__':unittest.main()
