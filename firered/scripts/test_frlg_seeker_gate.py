import importlib.util
import unittest
from pathlib import Path
from unittest.mock import patch

HERE=Path(__file__).resolve().parent

def load(name,path):
    spec=importlib.util.spec_from_file_location(name,path)
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return module

class Game:
    whiteouts=0
    def __init__(self,clear=False,pay=2088,level=29):
        self.pay,self.level=pay,level
        self.state={'map':'Route13','money':47988,'flags':['FLAG_SYS_GAME_CLEAR'] if clear else [],
                    'party':[{'sp':'CHARIZARD','lv':59,'hp':169,'max':169}],
                    'bag':[],'rematches':0}
        self.state['trainer_rematches']=[0]*100;self.state['trainer_rematches'][4]=4
    def st(self):return self.state
    def pos(self):return ('Route13',41,7)
    def talk(self,*args):
        return {**self.state,'battle':{'trainer':'BEAUTY SHEILA','foe':'CLEFAIRY','foe_lv':self.level}}
    def fight(self,*args,**kwargs):self.state['money']+=self.pay

class NativeGate(unittest.TestCase):
    @classmethod
    def setUpClass(cls):cls.driver=__import__('playthrough_frlg')
    def round(self,g):
        with patch.object(self.driver,'seeker_talk',side_effect=g.talk),patch.object(self.driver,'road_battle',side_effect=g.fight):
            return self.driver.seeker_fight(g)
    def test_other_trainer_ready_does_not_allow_sheila_talk(self):
        g=Game();g.state['trainer_rematches'][4]=0;g.state['trainer_rematches'][6]=1
        g.state['rematches']=51
        self.assertFalse(self.driver.seeker_target_ready(g.st()))
        with patch.object(self.driver,'seeker_talk') as talk:
            with self.assertRaisesRegex(AssertionError,'not ready'):
                self.driver.seeker_fight(g)
            talk.assert_not_called()
    def test_decline_then_accept_requires_another_natural_charge_and_use(self):
        g=Game();g.state['trainer_rematches'][4]=0
        responses=iter([False,True])
        def use(*args):g.state['trainer_rematches'][4]=4 if next(responses) else 0
        with patch.object(self.driver,'seeker_charge') as charge,patch.object(self.driver,'seeker_use',side_effect=use) as use_mock,patch.object(self.driver,'walk') as walk,patch.object(self.driver,'road_item',return_value='POTION'):
            result=self.driver.seeker_prepare_rematch(g)
        self.assertIs(result,g.state);self.assertEqual(charge.call_count,2);self.assertEqual(use_mock.call_count,2)
        self.assertEqual([c.args[1:3] for c in walk.call_args_list],[(36,11),(36,11),(41,7)])

    def test_preleague_requires_level29_and_native2088_purse(self):
        self.assertEqual(self.round(Game())['money'],50076)
    def test_postgame_requires_level49_and_native3528_purse(self):
        self.assertEqual(self.round(Game(True,3528,49))['money'],51516)
    def test_wrong_party_cannot_be_certified_by_high_purse(self):
        for clear,pay,level in [(False,3528,49),(True,3528,29)]:
            with self.subTest(clear=clear):
                with self.assertRaises(AssertionError):self.round(Game(clear,pay,level))
    def test_correct_party_with_missing_reward_is_rejected(self):
        with self.assertRaises(AssertionError):self.round(Game(False,0,29))
    def test_both_level_and_inventory_budget_are_required(self):
        d=self.driver;st=Game().st();cost=d.seeker_kit_shortfall(st)
        self.assertEqual(cost,213800)
        st['money']=cost+5000;self.assertFalse(d.seeker_preparation_ready(st))
        st['party'][0]['lv']=70;self.assertTrue(d.seeker_preparation_ready(st))
        st['money']-=1;self.assertFalse(d.seeker_preparation_ready(st))
        st['bag']=['HYPER_POTIONx100','REVIVEx10','X_ATTACKx100','X_DEFENDx24','FULL_HEALx12','GUARD_SPECx12']
        st['money']=5000;self.assertTrue(d.seeker_preparation_ready(st));self.assertEqual(d.seeker_kit_shortfall(st),0)

if __name__=='__main__':unittest.main()
