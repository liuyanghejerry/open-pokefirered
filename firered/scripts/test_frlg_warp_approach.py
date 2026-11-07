"""Physical stairs keep a walkable approach, then trigger their original LEFT/RIGHT pad."""
import unittest
from unittest.mock import patch
from types import SimpleNamespace
import playthrough_frlg as driver

class FakeGame:
    def __init__(self, behavior, direction):
        self.behavior=behavior;self.direction=direction;self.map='Source';self.xy=(0,0)
        self.nav_calls=[];self.presses=[];self.floor=[['.']*5 for _ in range(5)];self.occupants=[]
        self.d=SimpleNamespace(press=self.press,npcs=lambda:self.occupants)
    def grid(self):
        rows=[[0]*5 for _ in range(5)];rows[2][2]=self.behavior
        return {'behaviors':rows,'grid':self.floor}
    def nav_to(self,x,y,**kwargs):
        assert self.floor[y][x]!='#','blocked approach'
        self.xy=(x,y);self.nav_calls.append((x,y,kwargs))
    def face(self,direction):pass
    def press(self,direction):
        self.presses.append(direction)
        if self.xy==(2,2) and direction==self.direction:self.map='Destination';return
        dx,dy={'up':(0,-1),'down':(0,1),'left':(-1,0),'right':(1,0)}[direction]
        self.xy=(self.xy[0]+dx,self.xy[1]+dy)
        if self.behavior not in (0x62,0x63,0x64,0x65,0x6c,0x6d,0x6e,0x6f) and self.xy==(2,2):self.map='Destination'
    def step(self,count):pass
    def wait(self,*args,**kwargs):return self.map=='Destination'
    def st(self):return {'map':self.map}
    def pos(self):return (self.map,*self.xy)
    def in_battle_chain(self,state=None):return False

class PhysicalWarpApproach(unittest.TestCase):
    def return_game(self, glyph, behavior=0x6f, direction='left'):
        g = FakeGame(behavior, direction)
        g.xy = (2, 3)
        g.floor[2][2] = glyph
        g.st = lambda: {'map': g.map, 'x': g.xy[0], 'y': g.xy[1], 'mode': 'overworld'}
        g.d.map = lambda: dict(g.grid(), warps=[{'dest': 'Destination', 'x': 2, 'y': 2}])
        return g

    def test_return_stair_can_be_floor_or_encounter_tile_and_requires_its_pad(self):
        # Route11's gate and Pokemon Tower 7F have declared warps, but their
        # directional stair tiles are '.' / 'g', not the navigation glyph 'w'.
        for glyph in ('.', 'g'):
            for behavior, direction in ((0x6d, 'left'), (0x6e, 'right')):
                with self.subTest(glyph=glyph, behavior=behavior):
                    g = self.return_game(glyph, behavior, direction)
                    driver.leave_map_by_warp(g, 'Destination', item='POTION')
                    self.assertEqual(g.map, 'Destination')
                    self.assertEqual(g.presses, ['up', direction])

    def test_return_does_not_treat_a_blocked_declared_warp_as_a_walkable_stair(self):
        g = self.return_game('#')
        with self.assertRaisesRegex(AssertionError, 'no warp'):
            driver.leave_map_by_warp(g, 'Destination')
        self.assertEqual(g.nav_calls, [])
        self.assertEqual(g.presses, [])

    def test_return_standing_warp_keeps_the_existing_door_driver(self):
        g = self.return_game('w', 0x69, 'up')
        def door(game, approach, direction, destination, *, item):
            self.assertEqual((approach, direction, destination, item),
                             ((2, 3), 'up', 'Destination', 'POTION'))
            game.map = destination
        with patch.object(driver, 'take_door', side_effect=door) as enter:
            driver.leave_map_by_warp(g, 'Destination', item='POTION')
        enter.assert_called_once()

    def test_stair_encounter_finishes_before_sending_the_directional_pad(self):
        class EncounterGame(FakeGame):
            active = False
            encountered = False

            def in_battle_chain(self, state=None):
                return self.active

            def press(self, direction):
                assert not self.active, 'field input must not enter the battle menu'
                super().press(direction)
                if self.pos() == ('Source', 2, 2) and not self.encountered:
                    self.encountered = self.active = True

        g = EncounterGame(0x6f, 'left')
        def finish_battle(game, *, item):
            self.assertEqual(item, 'POTION')
            self.assertEqual(game.pos(), ('Source', 2, 2))
            game.active = False
        with patch.object(driver, 'road_battle', side_effect=finish_battle) as battle:
            driver.enter_warp(g, (2, 2), 'up', expect_map='Destination', item='POTION')
        self.assertEqual(battle.call_count, 1)
        self.assertEqual(g.presses, ['up', 'left'])
        self.assertEqual(g.map, 'Destination')

    def test_destination_battle_remains_owned_by_the_arrival_scene(self):
        g = FakeGame(0x69, 'up')
        g.in_battle_chain = lambda state=None: g.map == 'Destination'
        with patch.object(driver, 'road_battle') as battle:
            driver.enter_warp(g, (2, 2), 'up', expect_map='Destination', item='POTION')
        self.assertEqual(g.map, 'Destination')
        self.assertTrue(g.in_battle_chain())
        battle.assert_not_called()

    def test_department_stair_uses_native_direction_before_trying_to_step_off(self):
        for behavior,direction in [(0x6c,'right'),(0x6d,'left'),(0x6e,'right'),(0x6f,'left')]:
            with self.subTest(behavior=behavior):
                g=FakeGame(behavior,direction);g.xy=(2,3)
                g.st=lambda:{'map':g.map,'x':g.xy[0],'y':g.xy[1],'mode':'overworld'}
                with patch.object(driver,'silph_step'), patch.object(driver,'silph_field'):
                    driver.silph_stair(g,g.map,(2,3),'up','Destination',(2,2),item=None)
                self.assertEqual(g.presses,['up',direction])
                self.assertEqual(g.map,'Destination')

    def test_arrow_exit_uses_its_pad_before_walking_off_into_another_cave_encounter(self):
        for behavior,direction in [(0x62,'right'),(0x63,'left'),(0x64,'up'),(0x65,'down')]:
            for hint in ('up','down','left','right'):
                with self.subTest(behavior=behavior,hint=hint):
                    g=FakeGame(behavior,direction)
                    driver.enter_warp(g,(2,2),hint,expect_map='Destination')
                    self.assertEqual(g.presses,[hint,direction])
                    self.assertEqual(g.map,'Destination')

    def test_tower_stair_approaches_then_uses_its_native_direction(self):
        for hint,stand in [('up',(2,3)),('down',(2,1))]:
            for behavior,direction in [(0x6c,'right'),(0x6d,'left'),(0x6e,'right'),(0x6f,'left')]:
                with self.subTest(hint=hint,behavior=behavior):
                    g=FakeGame(behavior,direction);g.xy=stand
                    g.st=lambda:{'map':g.map,'x':g.xy[0],'y':g.xy[1],'mode':'overworld'}
                    with patch.object(driver,'tower_field'):
                        driver.tower_stair(g,stand,hint,'Destination',(2,2),item=None)
                    self.assertEqual(g.presses,[hint,direction])
                    self.assertEqual(g.map,'Destination')

    def test_hideout_lane_waits_for_the_directional_stair_input(self):
        for behavior,direction in [(0x6c,'right'),(0x6d,'left'),(0x6e,'right'),(0x6f,'left')]:
            with self.subTest(behavior=behavior):
                g=FakeGame(behavior,direction)
                g.xy=(2,3)
                g.st=lambda: {'map':g.map,'x':g.xy[0],'y':g.xy[1],
                              'mode':'overworld','moving':False}
                g.in_battle_chain=lambda state:False
                driver.hideout_stair(g,(2,3),'up','Destination',(2,2),item=None)
                self.assertEqual(g.presses,['up',direction])
                self.assertEqual(g.map,'Destination')

    def test_open_poster_stair_is_not_required_to_be_a_standing_warp_glyph(self):
        rows=[['.']*18 for _ in range(4)]
        behaviors=[[0]*18 for _ in range(4)];behaviors[2][15]=0x6e
        state={'map':'CeladonCity_GameCorner','x':11,'y':2,'mode':'overworld',
               'flags':['FLAG_OPENED_ROCKET_HIDEOUT'],'money':1000}
        g=SimpleNamespace(st=lambda:state,in_battle_chain=lambda state:False,
                          npc_at=lambda x,y:None,pos=lambda:('CeladonCity_GameCorner',11,2),
                          grid=lambda:{'grid':rows,'behaviors':behaviors})
        self.assertIs(driver.gamecorner_poster(g,item=None),state)

    def test_all_four_original_stairs_allow_another_approach_then_require_their_own_pad(self):
        delta={'up':(0,-1),'down':(0,1),'left':(-1,0),'right':(1,0)}
        for behavior,direction in [(0x6c,'right'),(0x6d,'left'),(0x6e,'right'),(0x6f,'left')]:
            for hint in ('up','down','left','right'):
                with self.subTest(behavior=behavior,hint=hint):
                    g=FakeGame(behavior,direction)
                    driver.enter_warp(g,(2,2),hint,expect_map='Destination',item='POTION')
                    dx,dy=delta[hint]
                    self.assertEqual(g.nav_calls,[(2-dx,2-dy,{'item':'POTION'})])
                    self.assertEqual(g.presses,[hint,direction])
                    self.assertEqual(g.map,'Destination')
    def test_captain_stair_both_side_walls_still_allows_the_south_approach(self):
        # Observed SSAnne_2F_Corridor (30,2): (29,2) is a wall even though
        # the stair requires RIGHT. Physical approach is from (30,3).
        for hint in ('up','down','left','right'):
            with self.subTest(hint=hint):
                g=FakeGame(0x6c,'right')
                for x,y in [(1,2),(3,2),(2,1)]:g.floor[y][x]='#'
                driver.enter_warp(g,(2,2),hint,expect_map='Destination')
                self.assertEqual(g.nav_calls,[(2,3,{'item':None})])
                self.assertEqual(g.presses,['up','right'])
    def test_stair_press_also_runs_without_an_expected_map_hint(self):
        g=FakeGame(0x6d,'left')
        driver.enter_warp(g,(2,2),'up')
        self.assertEqual(g.presses,['up','left'])
        self.assertEqual(g.map,'Destination')
    def test_cabin_exit_uses_a_free_side_when_the_trainer_blocks_its_front(self):
        g=FakeGame(0x65,'down')
        g.occupants=[{'x':2,'y':1}]
        g.floor[3][2]='#'
        driver.enter_warp(g,(2,2),'down',expect_map='Destination')
        self.assertEqual(g.nav_calls,[(3,2,{'item':None})])
        self.assertEqual(g.presses,['left','down'])
        self.assertEqual(g.map,'Destination')
    def test_occupied_stand_remains_a_fallback_when_no_free_side_exists(self):
        g=FakeGame(0x65,'down')
        g.occupants=[{'x':2,'y':1}]
        for x,y in [(2,3),(1,2),(3,2)]:g.floor[y][x]='#'
        driver.enter_warp(g,(2,2),'down',expect_map='Destination')
        self.assertEqual(g.nav_calls,[(2,1,{'item':None})])
        self.assertEqual(g.presses,['down','down'])
    def test_other_warp_behaviors_keep_the_route_approach(self):
        for hint,stand in [('up',(2,3)),('down',(2,1)),('left',(3,2)),('right',(1,2))]:
            with self.subTest(hint=hint):
                g=FakeGame(0x69,hint)
                driver.enter_warp(g,(2,2),hint,expect_map='Destination')
                self.assertEqual(g.nav_calls,[(stand[0],stand[1],{'item':None})])
                self.assertEqual(g.presses,[hint])

if __name__=='__main__':unittest.main()
