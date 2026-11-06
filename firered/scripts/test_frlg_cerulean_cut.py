"""An unloaded native object is not evidence that Cerulean's CUT tree is gone."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch
import frlg
import playthrough_frlg as driver

class CeruleanCutVisibility(unittest.TestCase):
    def test_cut_uses_the_member_who_knows_it_after_the_lead_changes(self):
        state = {'mode': 'overworld', 'x': 26, 'y': 33, 'party': [
            {'sp': 'MEWTWO', 'moves': ['STRENGTH']},
            {'sp': 'KRABBY', 'moves': ['BUBBLE', 'LEER', 'SURF', 'CUT']}]}
        cut = []
        game = SimpleNamespace(st=lambda: state,
            pos=lambda: ('CeruleanCity', state['x'], state['y']),
            nav_to=lambda x, y, **kw: state.update(x=x, y=y),
            face=lambda direction: self.assertEqual(direction, 'up'),
            npc_at=lambda x, y: None if cut else {'sprite': 'cut_tree'},
            d=SimpleNamespace(press=lambda key: state.update(y=32)), step=lambda frames: None)

        def choose(g, move, *, slot):
            self.assertIs(g, game)
            self.assertEqual((move, slot), ('CUT', 1))
            cut.append(slot)

        with patch.object(driver, 'reachable', return_value=True), \
             patch.object(driver, 'pick_field_move', side_effect=choose):
            driver.cut_tree(game, (26, 32))
        self.assertEqual(cut, [1])

    def course(self, start, already_cut=False):
        g=object.__new__(frlg.Game);pos=list(start);cut=[already_cut];cut_calls=[];walked=[]
        rows=[['#']*48 for _ in range(40)]
        for y in range(40):rows[y][26]='.'
        grid={'w':48,'h':40,'grid':[''.join(r) for r in rows]}
        def npcs():
            return [{'x':26,'y':32,'sprite':'cut_tree'}] if not cut[0] and abs(pos[1]-32)<=1 else []
        g.d=SimpleNamespace(npcs=npcs);g.grid=lambda:grid
        g.st=lambda:{'map':'CeruleanCity','x':pos[0],'y':pos[1]}
        g.pos=lambda:('CeruleanCity',*pos)
        def walk(game,x,y,**kwargs):
            path=game.bfs(grid,tuple(pos),(x,y),blocked={(26,32)} if not cut[0] else set())
            self.assertNotIn((26,32),path,'the driver must approach without walking through the uncut object')
            for p in path:pos[:]=p;walked.append(p)
        def chop(game,tile,**kwargs):
            self.assertEqual(tile,(26,32));self.assertIsNotNone(game.npc_at(*tile));self.assertEqual(abs(pos[1]-32),1)
            cut_calls.append(tile);cut[0]=True
        self.assertIsNone(g.npc_at(26,32))
        with patch.object(driver,'walk',side_effect=walk),patch.object(driver,'cut_tree',side_effect=chop):
            driver.cerulean_clear_tree(g,item='POTION')
        return cut_calls,walked
    def test_unloaded_north_approach_reaches_the_tree_before_deciding_presence(self):
        cuts,walked=self.course((26,0));self.assertEqual(cuts,[(26,32)]);self.assertIn((26,31),walked)
    def test_unloaded_south_approach_does_not_try_to_walk_through_the_tree(self):
        cuts,walked=self.course((26,39));self.assertEqual(cuts,[(26,32)]);self.assertIn((26,33),walked)
    def test_already_cut_absent_object_is_never_replaced_by_a_fake_cut(self):
        cuts,_=self.course((26,0),True);self.assertEqual(cuts,[])

if __name__=='__main__':unittest.main()
