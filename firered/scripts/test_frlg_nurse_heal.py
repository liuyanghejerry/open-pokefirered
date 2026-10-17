"""A full HP bar must not bypass the nurse's actual treatment choice."""
import unittest
import playthrough_frlg as driver

class NurseGame:
    def __init__(self, hp=169, pp=0):
        self.d=self
        self.phase='field'
        self.cursor=0
        self.heals=0
        self.mon={'sp':'CHARIZARD','hp':hp,'max':169,'pp':[pp,8,10,34]}
    def st(self):
        choice={'cursor':self.cursor,'items':['YES','NO'],'rows':2} if self.phase=='choice' else None
        return {'map':'SaffronCity_PokemonCenter_1F','mode':'overworld' if self.phase=='field' else 'dialog',
                'mchoice':choice,'script':None if self.phase=='field' else 'Nurse',
                'party':[self.mon],'lastheal':'MAP_SAFFRON_CITY_POKEMON_CENTER_1F'}
    def pos(self):return ('SaffronCity_PokemonCenter_1F',7,4)
    def nav_to(self,*args):pass
    def face(self,*args):pass
    def step(self,*args):pass
    def press(self,key):
        if key=='down' and self.phase=='choice':self.cursor=1
        if key=='up' and self.phase=='choice':self.cursor=0
        if key!='a':return
        if self.phase=='field':self.phase='greeting'
        elif self.phase=='greeting':self.phase='choice'
        elif self.phase=='choice':self.phase='treat' if self.cursor==0 else 'goodbye'
        elif self.phase=='treat':
            self.heals+=1;self.mon['hp']=169;self.mon['pp']=[15,30,10,35];self.phase='goodbye'
        elif self.phase=='goodbye':self.phase='field'
    def tap(self,key):self.press(key)

class NurseHeal(unittest.TestCase):
    def heal(self,g):
        driver.nurse_heal(g,'SaffronCity_PokemonCenter_1F')
        self.assertEqual(g.heals,1,'the nurse must perform HealPlayerParty')
        self.assertEqual(g.mon['pp'],[15,30,10,35])
        self.assertEqual(g.phase,'field')
    def test_full_hp_with_empty_pp_still_accepts_treatment(self):self.heal(NurseGame())
    def test_full_hp_and_full_pp_still_runs_the_requested_treatment(self):self.heal(NurseGame(pp=15))
    def test_damaged_party_runs_treatment_and_closes_goodbye(self):self.heal(NurseGame(hp=38))

if __name__=='__main__':unittest.main()
