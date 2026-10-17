"""Observe each driver's first actual root confirmation on native menu layouts."""
import unittest
import frlg,playthrough_frlg as driver
class Chosen(Exception):
    pass
class Root:
    menu_cursor_to = frlg.Game.menu_cursor_to
    menu_action_to = frlg.Game.menu_action_to
    def __init__(self, rows, cursor):
        self.rows,self.cursor=rows,cursor;self.delay=12;self.d=self
    def st(self):
        return {'mode':'menu','menu':{'state':'root','cursor':self.cursor,
                'root_items':self.rows,'locked':self.delay>0,'entry':None},
                'party':[{'sp':'CHARMANDER','moves':['SCRATCH']},
                         {'sp':'PIDGEY','moves':['GUST']}], 'bag':[], 'vss':100}
    def step(self,frames): self.delay=max(0,self.delay-frames)
    def press(self,key):
        if self.delay:return
        if key in ('up','down'):self.cursor=(self.cursor+(-1 if key=='up' else 1))%len(self.rows)
        elif key=='a':raise Chosen(self.rows[self.cursor])
    def tap(self,key):self.press(key)
    def bag_count(self,item):return 1
    def in_battle_chain(self):return False
    def pos(self):return ('CinnabarIsland',5,4)
class RootConsumers(unittest.TestCase):
    def test_action_identity_and_entry_wait(self):
        calls=[('party_lead','POKéMON',lambda g:frlg.Game.party_lead(g,1)),
               ('field_item','BAG',lambda g:frlg.Game.field_use_item(g,'POTION')),
               ('teach_machine','BAG',lambda g:frlg.Game.teach_machine(g,'HM03')),
               ('rod','BAG',lambda g:driver.cast_rod(g)),
               ('seeker','BAG',lambda g:driver.seeker_use(g))]
        layouts=[['BAG','PLAYER','SAVE','OPTION','EXIT'],
                 ['POKéMON','BAG','PLAYER','SAVE','OPTION','EXIT'],
                 ['POKéDEX','POKéMON','BAG','PLAYER','SAVE','OPTION','EXIT'],
                 ['RETIRE','POKéDEX','POKéMON','BAG','PLAYER','OPTION','EXIT']]
        for name,action,call in calls:
            for rows in layouts:
                if action not in rows:continue
                for cursor in range(len(rows)):
                    with self.subTest(name=name,rows=rows,cursor=cursor):
                        g=Root(rows,cursor)
                        with self.assertRaises(Chosen) as choice:call(g)
                        self.assertEqual(str(choice.exception),action)
if __name__=='__main__':unittest.main()
