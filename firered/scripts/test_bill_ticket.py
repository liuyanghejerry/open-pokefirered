"""Bill's original same-room movement must not be hidden by map reloads."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch
import playthrough_frlg as p
from playthrough_frlg import bill_receive_ticket


class Room:
    def __init__(self, y=6, visible=True):
        self.y,self.visible,self.ticket=y,visible,0
        self.events=[];self.d=self
    def st(self):return {'map':'Route25_SeaCottage','flags':['FLAG_HELPED_BILL_IN_SEA_COTTAGE']}
    def bag_count(self,item):return self.ticket
    def npcs(self):return [{'script':'Route25_SeaCottage_EventScript_Bill','sprite':'bill',
                            'sprite_invisible':not self.visible,'x':7,'y':self.y}]
    def nav_to(self,x,y,tries):
        if (x,y)==(7,self.y):raise AssertionError('walking onto occupied Bill tile')
        self.events.append(('walk',x,y))
    def face(self,direction):self.events.append(('face',direction))
    def interact(self,**kw):self.ticket=1;self.events.append(('talk',));return 'Received the S.S. TICKET from BILL!'


class BillTicket(unittest.TestCase):
    def test_live_original_endpoint_talks_from_below_without_reload(self):
        g=Room(y=6)
        self.assertIn('S.S. TICKET',bill_receive_ticket(g))
        self.assertEqual(g.events,[('walk',7,7),('face','up'),('talk',)])
        self.assertEqual(g.ticket,1)
    def test_cold_template_position_uses_its_actual_adjacent_tile(self):
        g=Room(y=5);bill_receive_ticket(g)
        self.assertEqual(g.events[0],('walk',7,6))
    def test_missing_human_is_not_replaced_by_leaving_room(self):
        g=Room(visible=False)
        with self.assertRaisesRegex(AssertionError,'human Bill'):bill_receive_ticket(g)
        self.assertEqual(g.events,[])
    def test_existing_ticket_is_not_obtained_twice(self):
        g=Room();g.ticket=1
        self.assertEqual(bill_receive_ticket(g),'');self.assertEqual(g.events,[])


class CottageReached(Exception):
    pass


class NuggetBridgeGate(unittest.TestCase):
    def approach_cottage(self, *, defeated, nuggets):
        state = {'map': 'Route24', 'party': [{'sp': 'CHARMELEON'}], 'bag': []}

        def nav_to(x, y, **kwargs):
            if (x, y) == (51, 5):
                raise CottageReached

        game = SimpleNamespace(
            st=lambda: state, pos=lambda: (state['map'], 22, 7),
            nav_to=nav_to, party_lead=lambda slot: None, face=lambda direction: None,
            step=lambda frames: None, wait=lambda *a, **kw: None,
            bag_count=lambda item: nuggets if item == 'NUGGET' else 0,
            cmd=lambda **kw: {'defeated_trainers': ['TEAM_ROCKET_GRUNT_6'] if defeated else []},
            d=SimpleNamespace(press=lambda key: state.update(map='Route25')),
        )
        with patch.object(p, 'cerulean_center'), patch.object(p, 'cerulean_to_route24'):
            p.m12_bill_ticket(game, lambda *a: None)

    def test_sold_reward_does_not_block_the_completed_bridge(self):
        with self.assertRaises(CottageReached):
            self.approach_cottage(defeated=True, nuggets=0)

    def test_nugget_received_before_a_loss_does_not_prove_victory(self):
        with self.assertRaisesRegex(AssertionError, 'Rocket.*defeated'):
            self.approach_cottage(defeated=False, nuggets=1)


if __name__=='__main__':unittest.main()
