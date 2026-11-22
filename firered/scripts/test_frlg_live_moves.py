"""Regressions for live battle moves and story interactions."""
import unittest
import frlg

class DriverCalls(unittest.TestCase):
    def test_item_ball_is_collected_even_when_another_copy_is_in_the_bag(self):
        from unittest.mock import patch
        import playthrough_frlg as driver

        class Field:
            def __init__(self):
                self.amount = 1
                self.ball = True
                self.presses = 0
                self.d = self

            def st(self):
                return {"x": 4, "y": 15, "bag": [f"MAX_ETHERx{self.amount}"]}

            def pos(self):
                return "RocketHideout_B4F", 4, 15

            def npc_at(self, x, y):
                assert (x, y) == (4, 14)
                return {"item": "MAX_ETHER"} if self.ball else None

            def bag_count(self, item):
                assert item == "MAX_ETHER"
                return self.amount

            def face(self, direction):
                assert direction == "up"

            def press(self, button):
                assert button == "a" and self.ball
                self.presses += 1
                self.amount += 1
                self.ball = False

            def step(self, frames):
                pass

        game = Field()
        with patch.object(driver, "hideout_field", side_effect=lambda g, *args: g.st()):
            driver.take_ball(game, (4, 15), "up", "MAX_ETHER")
            self.assertEqual(game.amount, 2)
            self.assertEqual(game.presses, 1)
            driver.take_ball(game, (4, 15), "up", "MAX_ETHER")
        self.assertEqual(game.amount, 2)
        self.assertEqual(game.presses, 1)

    def test_gamecorner_approaches_unloaded_guard_before_walking_to_the_poster(self):
        from unittest.mock import patch
        import playthrough_frlg as driver

        class Field:
            def __init__(self):
                self.x, self.y = 9, 12
                self.guard = True
                self.flags = []
                self.walks = []
                self.d = self

            def st(self):
                return {"x": self.x, "y": self.y, "flags": self.flags, "money": 0}

            def pos(self):
                return "CeladonCity_GameCorner", self.x, self.y

            def npc_at(self, x, y):
                return {} if self.guard and abs(self.x - x) + abs(self.y - y) <= 3 else None

            def grid(self):
                return {"behaviors": [[0x6E] * 16 for _ in range(3)]}

            def approach(self, x, y):
                assert not (self.guard and (x, y) == driver.GAMECORNER_GRUNT)
                self.walks.append((x, y))
                self.x, self.y = x, y

            def face(self, direction):
                assert direction == "up"

            def press(self, button):
                assert button == "a"
                if (self.x, self.y) == (11, 3):
                    self.guard = False
                else:
                    assert not self.guard and (self.x, self.y) == (11, 2)
                    self.flags.append("FLAG_OPENED_ROCKET_HIDEOUT")

            def step(self, frames):
                pass

            def wait(self, *args, **kwargs):
                pass

        game = Field()
        self.assertIsNone(game.npc_at(*driver.GAMECORNER_GRUNT))
        with patch.object(driver, "hideout_field", side_effect=lambda g, *args: g.st()), \
             patch.object(driver, "walk", side_effect=lambda g, x, y, **kw: g.approach(x, y)):
            driver.gamecorner_poster(game)
        self.assertEqual(game.walks, [(11, 3), (11, 2)])
        self.assertFalse(game.guard)
        self.assertIn("FLAG_OPENED_ROCKET_HIDEOUT", game.flags)

    def test_silph_heal_approaches_unloaded_healer_and_treats_full_hp_status(self):
        from unittest.mock import patch
        import playthrough_frlg as driver

        class Room:
            whiteouts = 0

            def __init__(self, hp):
                self.x, self.y = 14, 16
                self.mon = {"sp": "CHARMANDER", "lv": 12, "hp": hp, "max": 30}
                self.poisoned = True
                self.heals = 0
                self.d = self

            def st(self):
                return {"map": "SilphCo_9F", "party": [self.mon]}

            def pos(self):
                return "SilphCo_9F", self.x, self.y

            def grid(self):
                return {"grid": ["." * 24] * 22}

            def npc_at(self, x, y):
                return {} if abs(self.x - x) + abs(self.y - y) <= 3 else None

            def approach(self, x, y):
                self.x, self.y = x, y

            def face(self, direction):
                self.direction = direction

            def press(self, button):
                assert (self.x, self.y) == driver.SILPH_9F_HEAL_STAND
                assert self.direction == "up" and button == "a"
                self.heals += 1
                self.mon["hp"] = self.mon["max"]
                self.poisoned = False

            def step(self, frames):
                pass

        for hp in (20, 30):
            with self.subTest(hp=hp):
                room = Room(hp)
                self.assertIsNone(room.npc_at(*driver.SILPH_9F_HEAL))
                with patch.object(driver, "silph_step", side_effect=lambda g, x, y, **kw: g.approach(x, y)), \
                     patch.object(driver, "silph_field", side_effect=lambda g, *args: g.st()):
                    driver.silph_nap(room)
                self.assertEqual(room.heals, 1)
                self.assertFalse(room.poisoned)

    def test_tower_approaches_unloaded_grunt_and_does_not_credit_another_fight(self):
        from unittest.mock import patch
        import playthrough_frlg as driver

        class Field:
            def __init__(self):
                self.map = "PokemonTower_7F"
                self.x, self.y = 11, 16
                self.trainers = 0
                self.grunts = {body for body, _, _ in driver.TOWER_GRUNTS}
                self.talked = []
                self.d = self
                self.whiteouts = 0

            def st(self):
                return {"map": self.map, "x": self.x, "y": self.y,
                        "trainers": self.trainers, "money": 0}

            def pos(self):
                return self.map, self.x, self.y

            def npc_at(self, x, y):
                if abs(self.x - x) + abs(self.y - y) > 3:
                    return None
                return {} if (x, y) in self.grunts or (x, y) == driver.TOWER_FUJI else None

            def approach(self, x, y, **kwargs):
                # The first approach meets a DIFFERENT grunt on the way.
                if self.trainers == 0:
                    self.grunts.remove((9, 10))
                    self.trainers += 1
                self.x, self.y = x, y

            def face(self, direction):
                self.direction = direction

            def press(self, button):
                if (self.x, self.y) == driver.TOWER_FUJI_STAND:
                    self.map = "LavenderTown_VolunteerPokemonHouse"
                    return
                for body, stand, direction in driver.TOWER_GRUNTS:
                    if stand == (self.x, self.y) and direction == self.direction and body in self.grunts:
                        self.talked.append(body)
                        self.grunts.remove(body)
                        self.trainers += 1

            def step(self, count):
                pass

        game = Field()
        self.assertIsNone(game.npc_at(9, 6))
        with patch.object(driver, "tower_field", side_effect=lambda g, *args: g.st()), \
             patch.object(driver, "tower_step", side_effect=lambda g, x, y, **kw: g.approach(x, y, **kw)):
            result = driver.tower_seven(game)
        self.assertIn((9, 6), game.talked)
        self.assertEqual(game.grunts, set())
        self.assertEqual(result["map"], "LavenderTown_VolunteerPokemonHouse")

    def test_static_warp_calls_bind_to_the_actual_helper(self):
        import ast
        import inspect
        from pathlib import Path
        import playthrough_frlg as driver
        tree=ast.parse(Path(driver.__file__).read_text())
        signature=inspect.signature(driver.enter_warp)
        checked=0
        for call in ast.walk(tree):
            if not (isinstance(call,ast.Call) and isinstance(call.func,ast.Name)
                    and call.func.id=='enter_warp'):
                continue
            if any(isinstance(a,ast.Starred) for a in call.args) or any(k.arg is None for k in call.keywords):
                continue
            with self.subTest(line=call.lineno):
                signature.bind(*[None for _ in call.args],
                               **{k.arg:None for k in call.keywords})
            checked+=1
        self.assertGreater(checked,0)

class TowerGhostScene(unittest.TestCase):
    def game(self, scene=0, scope=1, flags=(), complete=True):
        import playthrough_frlg as driver

        class Field:
            whiteouts = 0

            def __init__(self):
                self.scene = scene
                self.flags = list(flags)
                self.mode = "overworld"
                self.watch = {"FLAG_RESCUED_MR_FUJI": False}
                self.commands = []
                self.battles = 0
                self.acknowledgements = 0
                self.started = False
                self.d = self

            def cmd(self, **command):
                self.commands.append(command)
                if command["cmd"] == "script_trace":
                    self.watch = {key: False for key in command["watch"]}
                else:
                    assert command["cmd"] == "get_script_trace", command
                values = dict(self.watch)
                if "VAR_MAP_SCENE_POKEMON_TOWER_6F" in values:
                    values["VAR_MAP_SCENE_POKEMON_TOWER_6F"] = self.scene
                return {"enabled": False, "watch": values}

            def st(self):
                x, y = driver.TOWER_GHOST_STAND
                return {"map": "PokemonTower_6F", "x": x, "y": y,
                        "mode": self.mode, "flags": self.flags,
                        "bag": [], "dex": [0, 0]}

            def pos(self):
                return "PokemonTower_6F", *driver.TOWER_GHOST_STAND

            def bag_count(self, item):
                assert item == "SILPH_SCOPE"
                return scope

            def in_battle_chain(self, state=None):
                return self.mode == "battle"

            def battle_state(self):
                return {"foe": "MAROWAK", "foe_lv": 30}

            def face(self, direction):
                assert direction == "down"

            def press(self, button):
                assert button == "down"
                if not self.started:
                    self.started = True
                    self.mode = "battle"

            def step(self, frames):
                pass

            def win(self, **kwargs):
                self.battles += 1
                self.mode = "dialog"

            def interact(self):
                self.acknowledgements += 1
                self.mode = "overworld"
                if complete:
                    self.scene = 1

        return Field()

    def test_cleared_native_scene_returns_without_legacy_flag_or_another_fight(self):
        import playthrough_frlg as driver
        game = self.game(scene=1, scope=0)
        driver.tower_ghost(game)
        self.assertFalse(game.started)
        self.assertIn("FLAG_RESCUED_MR_FUJI", game.watch)
        self.assertIn("VAR_MAP_SCENE_POKEMON_TOWER_6F", game.watch)

    def test_legacy_flag_does_not_bypass_the_scope_requirement(self):
        import playthrough_frlg as driver
        game = self.game(scope=0, flags=["marowak_calmed"])
        with self.assertRaisesRegex(AssertionError, "key is not in the bag"):
            driver.tower_ghost(game)

    def test_victory_waits_for_the_original_postbattle_scene(self):
        from unittest.mock import patch
        import playthrough_frlg as driver
        game = self.game()
        with patch.object(driver, "road_battle", side_effect=lambda g, **kw: g.win(**kw)), \
             patch.object(driver, "tower_kit", return_value="SUPER_POTION"):
            driver.tower_ghost(game)
        self.assertEqual(game.battles, 1)
        self.assertEqual(game.acknowledgements, 1)
        self.assertEqual(game.scene, 1)
        self.assertNotIn("marowak_calmed", game.flags)

    def test_winning_alone_does_not_claim_the_scene_finished(self):
        from unittest.mock import patch
        import playthrough_frlg as driver
        game = self.game(complete=False)
        with patch.object(driver, "road_battle", side_effect=lambda g, **kw: g.win(**kw)), \
             patch.object(driver, "tower_kit", return_value="SUPER_POTION"), \
             self.assertRaisesRegex(AssertionError, "ghost was never calmed"):
            driver.tower_ghost(game)
        self.assertEqual(game.battles, 1)
        self.assertEqual(game.scene, 0)


class BlaineApproach(unittest.TestCase):
    def room(self, available):
        from types import SimpleNamespace
        import playthrough_frlg as driver
        pos=[25,22];flags=[];events=[]
        def npc_at(x,y):
            events.append('npc')
            return {'trainer':'LEADER_BLAINE'} if available and tuple(pos)==driver.BLAINE_STAND else None
        def press(button):
            self.assertEqual(button,'a');events.append('interact');flags.append('FLAG_BADGE07_GET')
        game=SimpleNamespace(st=lambda:{'map':'CinnabarIsland_Gym','x':pos[0],'y':pos[1],
                'mode':'overworld','flags':flags},whiteouts=0,in_battle_chain=lambda s:False,
                npc_at=npc_at,face=lambda direction:None,d=SimpleNamespace(press=press),
                step=lambda frames:None,pos=lambda:('CinnabarIsland_Gym',*pos))
        def walk(g,x,y,**kwargs):
            self.assertIs(g,game);events.append('walk');pos[:]=[x,y]
        return game,walk,events

    def test_off_camera_leader_is_checked_after_actual_approach(self):
        from unittest.mock import patch
        import playthrough_frlg as driver
        game,walk,events=self.room(True)
        with patch.object(driver,'walk',side_effect=walk),patch.object(driver,'clear_prompts',return_value=False),patch.object(driver,'page_scene',side_effect=lambda g:g.st()):
            driver.blaine_battle(game,mark=0)
        self.assertEqual(events,['walk','npc','interact'])
        self.assertEqual(game.pos()[1:],driver.BLAINE_STAND)

    def test_missing_leader_after_approach_is_not_invented_or_interacted_with(self):
        from unittest.mock import patch
        import playthrough_frlg as driver
        game,walk,events=self.room(False)
        with patch.object(driver,'walk',side_effect=walk),patch.object(driver,'clear_prompts',return_value=False):
            with self.assertRaisesRegex(AssertionError,'BLAINE is not on his own mat'):
                driver.blaine_battle(game,mark=0)
        self.assertEqual(events,['walk','npc'])

class TrainerSight(unittest.TestCase):
    def test_road_acknowledges_field_intro_before_waiting_for_actual_battle(self):
        from playthrough_frlg import road_battle, road_flee, fight

        class Course:
            whiteouts = battles = 0

            def __init__(self, mode):
                self.mode = mode
                self.calls = []

            def st(self):
                return {'mode': self.mode}

            def steer_level_up_learning(self, state):
                return False

            def interact(self):
                self.calls.append('read actual field speech')
                self.mode = 'trainer_intro'

            def tap(self, button):
                assert self.mode == 'dialog' and button == 'a'
                self.interact()

            def wait(self, condition, frames, **kwargs):
                self.calls.append((condition, self.mode))
                if condition == 'battle':
                    assert self.mode == 'trainer_intro', 'idle wait cannot acknowledge field speech'
                    # This control isolates ownership handoff, not battle AI.
                    self.mode = 'overworld'

        for run in (road_battle, road_flee, fight):
            for mode in ('sight', 'dialog'):
                with self.subTest(driver=run.__name__, initial_mode=mode):
                    g = Course(mode)
                    self.assertEqual(run(g, max_iters=4)['mode'], 'overworld')
                    self.assertEqual(g.calls, ['read actual field speech',
                                              ('battle', 'trainer_intro'), ('control_ready', 'overworld')])
                    self.assertEqual(g.battles, 0, 'a handoff alone does not count as a victory')

    def test_beaten_trainer_stays_an_obstacle_without_a_sight_cone(self):
        from playthrough_frlg import sight_tiles
        rows=[{'x':7,'y':10,'facing':'left','sight':3,'defeated':True},
              {'x':2,'y':6,'facing':'down','sight':2,'defeated':False}]
        pad=type('Pad',(),{'npcs':lambda _:rows})()
        g=type('Game',(),{'d':pad})()
        self.assertEqual(sight_tiles(g),{(2,7),(2,8)})
        self.assertEqual([(n['x'],n['y']) for n in g.d.npcs()],[(7,10),(2,6)])
        # A server predating the new field conservatively retains the cone.
        rows[0].pop('defeated')
        self.assertTrue({(6,10),(5,10),(4,10)} <= sight_tiles(g))

class LiveMoves(unittest.TestCase):
    def test_single_recover_uses_native_eligibility_and_live_hp_before_medicine(self):
        from playthrough_frlg import road_battle
        for enabled, hp, legal, reserve, expected in (
            (True, 40, [0, 1], 0, ('move', 1)),
            (True, 80, [0, 1], 0, ('move', 0)),
            (True, 40, [0], 0, ('item', 'HYPER_POTION')),  # PP / native refusal
            (False, 40, [0, 1], 0, ('item', 'HYPER_POTION')),
            (False, 40, [0, 1], 1, ('move', 0)),  # retain the last potion
        ):
            with self.subTest(enabled=enabled, hp=hp, legal=legal):
                actions = []
                b = {'phase': 'menu', 'hp': hp, 'max': 100, 'foe': 'MACHAMP',
                     'player_species': 'MEWTWO', 'moves': ['PSYCHIC', 'RECOVER'],
                     'pp': [10, 20], 'usable_moves': legal, 'move_count': 2}
                # A transformed/switched active move book is authoritative.
                state = {'mode': 'battle', 'battle': b, 'party': [
                    {'sp': 'DITTO', 'hp': 160, 'max': 160, 'moves': ['TRANSFORM'], 'pp': [10]}]}
                g = object.__new__(frlg.Game)
                g.whiteouts = g.battles = 0
                g.st = lambda: state
                g.steer_level_up_learning = lambda state: False
                g.battle_state = lambda: b
                g.bag_count = lambda item: 1
                g.battle_menu_to = lambda slot: self.assertEqual(slot, 0)
                g.tap = lambda key: b.update(phase='moves')
                g.battle_move_to = lambda slot, count: actions.append(('move', slot))
                g.d = type('Pad', (), {'press': lambda self, key: state.update(mode='overworld')})()
                g.step = lambda frames: None
                g.wait = lambda *args, **kwargs: None

                def medicine(item):
                    actions.append(('item', item))
                    state['mode'] = 'overworld'

                g.use_item_in_battle = medicine
                road_battle(g, item='HYPER_POTION', recover=enabled, max_iters=5,
                            reserve_items=reserve)
                self.assertEqual(actions, [expected])

    def test_capacity_cure_uses_a_real_full_heal_instead_of_the_last_awakening(self):
        from playthrough_frlg import road_battle
        for reserve, expected in ((0, 'AWAKENING'), (1, 'FULL_HEAL')):
            with self.subTest(reserve=reserve):
                stock = {'AWAKENING': 1, 'FULL_HEAL': 3}
                active = {'sp': 'MEWTWO', 'hp': 100, 'max': 100, 'status': 'Sleep(2)',
                          'moves': ['PSYCHIC'], 'pp': [10]}
                state = {'mode': 'battle', 'battle': {'phase': 'menu', 'party': [active]},
                         'party': [active]}
                game = object.__new__(frlg.Game)
                game.whiteouts = game.battles = 0
                game.st = lambda: state
                game.steer_level_up_learning = lambda state: False
                game.bag_count = lambda name: stock.get(name, 0)
                game.wait = lambda *args, **kwargs: None
                uses = []

                def use(name):
                    uses.append(name)
                    stock[name] -= 1
                    active['status'] = 'None'
                    state['mode'] = 'overworld'

                game.use_item_in_battle = use
                road_battle(game, cure_status=True, reserve_items=reserve, max_iters=3)
                self.assertEqual(uses, [expected])
                self.assertEqual(stock['AWAKENING'], int(reserve == 1))
                self.assertEqual(stock['FULL_HEAL'], 3 - int(reserve == 1))

    def test_road_dismisses_disabled_slash_and_uses_live_legal_move(self):
        from playthrough_frlg import road_battle
        from unittest.mock import patch
        battle = {"foe": "HYPNO", "phase": "moves", "move_count": 4,
                  "move_cursor": 0, "moves": ["SLASH", "CUT", "EMBER", "METAL_CLAW"],
                  "pp": [13, 30, 23, 35], "msg": "CHARIZARD's SLASH\nis disabled!",
                  "party": [{"sp": "NICKNAME", "max": 150, "hp": 100}],
                  "player_species": "CHARIZARD"}
        state = {"mode": "battle", "battle": battle,
                 "party": [{"sp": "CHARIZARD", "max": 140,
                            "moves": ["WING_ATTACK", "CUT", "EMBER", "METAL_CLAW"]}]}
        actions = []
        game = object.__new__(frlg.Game)
        game.whiteouts = game.battles = 0
        game.st = lambda: state
        game.steer_level_up_learning = lambda s: False
        game.battle_state = lambda: battle
        def dismiss(key):
            actions.append(("dismiss", key))
            battle["msg"] = ""
        game.tap = dismiss
        game.battle_move_to = lambda index, count: actions.append(("move", index, count))
        def press(key):
            actions.append(("confirm", key))
            state["mode"] = "overworld"
        game.d = type("Pad", (), {"press": lambda _, key: press(key)})()
        game.step = lambda frames: None
        game.wait = lambda *a, **kw: None
        with patch("playthrough_frlg.best_move", wraps=__import__("playthrough_frlg").best_move) as choose:
            result = road_battle(game, style="physical", max_iters=4)
        self.assertEqual(result["mode"], "overworld")
        self.assertEqual(actions, [("dismiss", "a"), ("move", 1, 4), ("confirm", "a")])
        self.assertEqual(choose.call_args.kwargs["skip"], {"SLASH"})
        self.assertEqual(choose.call_args.kwargs["active"]["moves"], battle["moves"])
        self.assertEqual(choose.call_args.kwargs["active"]["sp"], 'CHARIZARD')
        # A status move must remain usable when the only attack is disabled.
        actions.clear()
        state["mode"] = "battle"
        battle.update(moves=["SLASH", "GROWL"], pp=[13, 40], move_count=2,
                      msg="CHARIZARD's SLASH\nis disabled!")
        road_battle(game, style="physical", max_iters=4)
        self.assertEqual(actions, [("dismiss", "a"), ("move", 1, 2), ("confirm", "a")])

    def setUp(self):
        self.selected=[]
        self.game=object.__new__(frlg.Game)
        self.game.battle_move_to=lambda index,count:self.selected.append((index,count))
        self.field={'party':[{'sp':'ODDISH','max':34,'moves':['ABSORB','SWEET_SCENT'],
                             'pp':[20,20]},
                            {'sp':'CHARMELEON','max':69,'moves':['SCARY_FACE','GROWL','EMBER','METAL_CLAW'],
                             'pp':[10,40,25,35]}]}

    def test_switch_uses_live_partner_moves_and_depleted_pp(self):
        battle={'foe':'GEODUDE','move_count':4,'move_cursor':0,
                'moves':['SCARY_FACE','GROWL','EMBER','METAL_CLAW'],'pp':[10,40,0,35]}
        self.assertTrue(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[(3,4)])

    def test_changed_move_set_does_not_use_original_field_book(self):
        battle={'foe':'GASTLY','move_count':2,'move_cursor':0,
                'moves':['TACKLE','LICK'],'pp':[5,5]}
        self.assertTrue(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[(1,2)])

    def test_older_binary_resolves_actual_battle_party_identity(self):
        battle={'foe':'GEODUDE','move_count':4,'move_cursor':0,
                'party':[{'sp':'CHARMELEON','max':69}]}
        self.assertTrue(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[(2,4)])

    def test_ambiguous_older_identity_does_not_guess_a_move_book(self):
        self.field['party'].append(dict(self.field['party'][1],moves=['TACKLE']))
        battle={'foe':'GEODUDE','move_count':4,'move_cursor':0,
                'party':[{'sp':'CHARMELEON','max':69}]}
        self.assertFalse(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[])

    def test_named_gym_move_missing_after_switch_uses_live_attack(self):
        from playthrough_frlg import fight
        battle={'foe':'STARYU','phase':'moves','move_count':2,'move_cursor':0,
                'moves':['SCARY_FACE','QUICK_ATTACK'],'pp':[10,30],'msg':''}
        state=dict(self.field,mode='battle',battle=battle)
        field=dict(self.field,mode='overworld')
        # Selecting now confirms in the same iteration; the next snapshot
        # must reflect the battle's transition instead of a stale move menu.
        states=iter([state,field,field]);pressed=[]
        self.game.st=lambda:next(states)
        self.game.whiteouts=0;self.game.battle_state=lambda:battle
        def choose(index,count):
            self.selected.append((index,count));battle['move_cursor']=index
        self.game.battle_move_to=choose
        self.game.tap=lambda key:pressed.append(key)
        self.game.d=type('Pad',(),{'press':lambda _,key:pressed.append(key)})()
        self.game.step=lambda frames:None
        self.game.wait=lambda *args,**kwargs:None
        self.assertEqual(fight(self.game,moves=['ABSORB'],max_iters=10)['mode'],'overworld')
        self.assertEqual(self.selected,[(1,2)])
        self.assertEqual(pressed,['a'])

    def test_active_raticate_ranks_hyper_fang_over_quick_attack(self):
        from playthrough_frlg import best_move
        self.game.st=lambda:self.field
        active={'sp':'RATICATE','moves':['QUICK_ATTACK','HYPER_FANG'], 'pp':[30,15]}
        self.assertEqual(best_move(self.game,'STARMIE',active=active),'HYPER_FANG')
        active['pp'][1]=0
        self.assertEqual(best_move(self.game,'STARMIE',active=active),'QUICK_ATTACK')

    def test_dry_attacks_select_remaining_status_pp(self):
        battle={'foe':'STARYU','move_count':2,'move_cursor':0,
                'moves':['ABSORB','SLEEP_POWDER'],'pp':[0,15]}
        self.assertTrue(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[(1,2)])
        battle['pp'][1]=0
        self.selected.clear()
        self.assertFalse(self.game.steer_to_landing_move(battle,self.field))
        self.assertEqual(self.selected,[])

class Learning(unittest.TestCase):
    def setUp(self):
        self.actions=[]
        self.game=object.__new__(frlg.Game)
        self.game.tap=lambda key:self.actions.append(('tap',key))
        self.game.d=type('Pad',(),{'press':lambda _,key:self.actions.append(('press',key))})()
        self.game.step=lambda frames:self.actions.append(('step',frames))
        self.state={'menu':{'state':'summary','party_cursor':0,'summary_cursor':0,
                            'move_select':{'purpose':'Learn','target':0}},
                    'party':[{'moves':['ABSORB','SWEET_SCENT','POISON_POWDER','STUN_SPORE']}]}

    def test_only_attack_is_preserved_and_status_row_selected(self):
        self.assertTrue(self.game.steer_level_up_learning(self.state))
        self.assertEqual(self.actions,[('press','down'),('step',4)])
        self.actions.clear();self.state['menu']['summary_cursor']=1
        self.assertTrue(self.game.steer_level_up_learning(self.state))
        self.assertEqual(self.actions,[('tap','a')])

    def test_learning_targets_summary_party_row(self):
        self.state['party'].append({'moves':['EMBER','METAL_CLAW','GROWL','SCARY_FACE']})
        self.state['menu'].update(summary_cursor=2,move_select={'purpose':'Learn','target':1})
        self.assertTrue(self.game.steer_level_up_learning(self.state))
        self.assertEqual(self.actions,[('tap','a')])

    def test_protected_hms_decline_without_selecting_an_illegal_row(self):
        self.state['party'][0]['moves']=['CUT','FLY','SURF','STRENGTH']
        self.assertTrue(self.game.steer_level_up_learning(self.state))
        self.assertEqual(self.actions,[('tap','b')])

    def test_ordinary_summary_does_not_trigger_a_lesson(self):
        self.state['menu']['move_select'] = None
        self.assertFalse(self.game.steer_level_up_learning(self.state))
        self.assertEqual(self.actions,[])

class DirectedNavigation(unittest.TestCase):
    def test_each_closed_edge_blocks_only_its_crossing(self):
        game = object.__new__(frlg.Game)
        for bit, goal in [(1,(1,2)),(2,(1,0)),(4,(0,1)),(8,(2,1))]:
            with self.subTest(bit=bit):
                grid={'w':3,'h':3,'grid':['...']*3,
                      'edges':['000','0'+format(bit,'x')+'0','000']}
                path=game.bfs(grid,(1,1),goal)
                self.assertNotEqual(path[0],goal)
                self.assertEqual(path[-1],goal)
                self.assertEqual(game.bfs(grid,goal,(1,1)),[(1,1)])

    def test_closed_shore_edge_is_not_bypassed_by_surf_planning(self):
        game=object.__new__(frlg.Game)
        grid={'w':1,'h':2,'grid':['~','.'],'edges':['1','0']}
        with self.assertRaisesRegex(AssertionError,'no path'):
            game.bfs(grid,(0,0),(0,1),water=True)
        grid['edges']=['0','0']
        self.assertEqual(game.bfs(grid,(0,0),(0,1),water=True),[(0,1)])

    def test_water_graphics_on_same_height_shore_walk_before_surf_prompt(self):
        # Captured Route20 shore: 34 water/elev1 -> 33 water/elev3
        # -> 32 land/elev3 -> 31 water/elev3 -> 30 water/elev1.
        # Native CanStopSurfing dismounts at 33; only 31 -> 30 meets
        # IsPlayerFacingSurfableFishableWater's elevation mismatch.
        from types import SimpleNamespace
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        grid = {'map': 'Route20', 'w': 6, 'h': 1, 'grid': ['~~~.~~'],
                'elev': ['113331'], 'edges': ['000000']}
        pos = [5, 0]
        riding = [True]
        prompts = []
        attempts = []
        def press(direction):
            self.assertEqual(direction, 'left')
            target = pos[0] - 1
            attempts.append(target)
            here, there = int(grid['elev'][0][pos[0]], 16), int(grid['elev'][0][target], 16)
            if riding[0] or here == there:
                if riding[0] and there == 3:
                    riding[0] = False
                pos[0] = target
        def interact(budget):
            prompts.append(tuple(pos))
            self.assertEqual(tuple(pos), (2, 0),
                             'same-height water graphics do not open a Surf prompt')
            riding[0] = True
            pos[0] -= 1
        game.st = lambda: {'map': 'Route20', 'x': pos[0], 'y': 0,
                           'mode': 'overworld', 'surfing': riding[0]}
        game.grid = lambda: grid
        game.step = lambda frames: None
        game.face = lambda direction: None
        game.interact = interact
        game.d = SimpleNamespace(npcs=lambda: [], press=press)
        state = game.nav_to(0, 0, water=True, elev_aware=True)
        self.assertEqual((state['x'], state['y']), (0, 0))
        self.assertTrue(state['surfing'])
        self.assertEqual(prompts, [(2, 0)])
        self.assertIn(2, attempts, 'shore water graphics are crossed on foot')

    def test_native_repel_expiry_at_shore_finishes_before_new_surf_interaction(self):
        from types import SimpleNamespace
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        grid = {'map': 'OneIsland_KindleRoad', 'w': 3, 'h': 1, 'grid': ['~..']}
        pos, pending, riding, interactions = [2], [False], [False], []
        def press(direction):
            self.assertEqual(direction, 'left')
            self.assertFalse(pending[0], 'field text still owns directional input')
            if pos[0] == 2:
                pos[0] = 1
                pending[0] = True
        def interact(budget=None):
            if pending[0]:
                interactions.append('repel')
                pending[0] = False
            else:
                self.assertEqual(pos[0], 1)
                interactions.append('surf')
                riding[0] = True
                pos[0] = 0
        game.st = lambda: {'map': grid['map'], 'x': pos[0], 'y': 0,
                           'mode': 'overworld', 'surfing': riding[0],
                           'script': 'EventScript_RepelWoreOff' if pending[0] else None,
                           'native_field_message': {'script_owner': pending[0]}}
        game.grid = lambda: grid
        game.step = lambda frames: None
        game.face = lambda direction: None
        game.interact = interact
        game.d = SimpleNamespace(npcs=lambda: [], press=press)
        result = game.nav_to(0, 0, water=True)
        self.assertEqual(interactions, ['repel', 'surf'])
        self.assertTrue(result['surfing'])
        self.assertEqual(result['x'], 0)

    def test_surf_route_replans_when_a_distant_bank_item_enters_view(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        from icefall_playthrough import surf_walk
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        grid = {'map': 'CeruleanCave_1F', 'w': 6, 'h': 3,
                'grid': ['~~~~~~', '#....#', '....##']}
        pos, direction, riding = [0, 2], ['right'], [False]
        blocked_attempts, prompts = [], []
        deltas = {'up': (0, -1), 'down': (0, 1), 'left': (-1, 0), 'right': (1, 0)}
        def step(frames):
            dx, dy = deltas[direction[0]]
            tile = (pos[0] + dx, pos[1] + dy)
            if tile == (3, 1):
                blocked_attempts.append(tile)
                return
            x, y = tile
            if 0 <= x < 6 and 0 <= y < 3 and grid['grid'][y][x] != '#':
                if grid['grid'][y][x] != '~' or riding[0]:
                    pos[:] = tile
        def interact(budget=None):
            dx, dy = deltas[direction[0]]
            self.assertEqual(grid['grid'][pos[1] + dy][pos[0] + dx], '~')
            prompts.append(tuple(pos))
            riding[0] = True
            step(1)
        game.st = lambda: {'map': grid['map'], 'x': pos[0], 'y': pos[1],
                           'mode': 'overworld', 'surfing': riding[0], 'bag': []}
        game.grid = lambda: grid
        game.step = step
        game.face = lambda key: direction.__setitem__(0, key)
        game.interact = interact
        game.d = SimpleNamespace(press=game.face, npcs=lambda:
                                 [{'x': 3, 'y': 1}] if pos[0] >= 2 else [])
        def navigate(g, x, y, **kwargs):
            return g.nav_to(x, y, water=kwargs.get('water', False), tries=60)
        with patch('icefall_playthrough.walk', side_effect=navigate):
            surf_walk(game, 5, 0)
        self.assertEqual(pos, [5, 0])
        self.assertTrue(riding[0])
        self.assertEqual(len(prompts), 1)
        self.assertEqual(blocked_attempts, [])

    def test_edge_layer_shape_must_match_the_grid(self):
        game=object.__new__(frlg.Game)
        with self.assertRaisesRegex(AssertionError,'directional edge layer'):
            game.bfs({'w':2,'h':1,'grid':['..'],'edges':['0']},(0,0),(1,0))

class NavigationNpcAndSight(unittest.TestCase):
    def test_observed_cut_tree_remains_blocked_when_camera_unloads_it(self):
        import json
        from pathlib import Path
        from types import SimpleNamespace
        fixture = json.loads((Path(__file__).parent /
                             "test_fixtures/fuchsia_tree_navigation.json").read_text())
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        pos = list(fixture["start"])
        tree = tuple(fixture["tree"])
        attempts = []
        loaded = []
        def npcs():
            visible = abs(pos[0] - tree[0]) <= 8 and abs(pos[1] - tree[1]) <= 8
            loaded.append(visible)
            return [{"x": tree[0], "y": tree[1], "sprite": "cut_tree"}] if visible else []
        def press(direction):
            dx, dy = {"down": (0,1), "up": (0,-1),
                      "left": (-1,0), "right": (1,0)}[direction]
            target = (pos[0]+dx, pos[1]+dy)
            attempts.append(target)
            if target != tree and fixture["grid"]["grid"][target[1]][target[0]] not in frlg.NAV_BLOCKED:
                pos[:] = target
        game.st = lambda: {"map": "FuchsiaCity", "x": pos[0], "y": pos[1],
                           "mode": "overworld"}
        game.grid = lambda: fixture["grid"]
        game.step = lambda frames: None
        game.d = SimpleNamespace(npcs=npcs, press=press)
        state = game.nav_to(*fixture["goal"], tries=40)
        self.assertEqual((state["x"], state["y"]), tuple(fixture["goal"]))
        self.assertIn(True, loaded)
        self.assertIn(False, loaded[loaded.index(True):])
        self.assertNotIn(tree, attempts)

    def fixture(self):
        import json
        from pathlib import Path
        return json.loads((Path(__file__).parent / "test_fixtures/route12_chip_navigation.json").read_text())

    def field(self):
        from types import SimpleNamespace
        fixture = self.fixture()
        game = object.__new__(frlg.Game)
        game.whiteouts = 0
        pos = [9, 39]
        visits = []
        npc_tiles = {(n["x"], n["y"]) for n in fixture["npcs"]}
        def press(direction):
            dx,dy={"down":(0,1),"up":(0,-1),"left":(-1,0),"right":(1,0)}[direction]
            target=(pos[0]+dx,pos[1]+dy)
            visits.append(target)
            if target not in npc_tiles and fixture["grid"]["grid"][target[1]][target[0]] == ".":
                pos[:]=target
        game.st = lambda: {"map":"Route12","x":pos[0],"y":pos[1],"mode":"overworld",
                           "party":[{"hp":100,"max":100}],"bag":[],"repel":0}
        game.grid = lambda: fixture["grid"]
        game.step = lambda frames: None
        game.d = SimpleNamespace(npcs=lambda: fixture["npcs"], press=press)
        return game,visits

    def test_sight_exclusion_does_not_relax_the_stationary_trainers_body(self):
        import playthrough_frlg as driver
        game,visits=self.field()
        self.assertIn((8,40),driver.sight_tiles(game))
        with self.assertRaisesRegex(AssertionError,"no path"):
            game.nav_to(14,68,tries=20,extra_blocked=driver.sight_tiles(game),fight=False)
        self.assertEqual(visits,[],"no invented attempt through the trainer's body")

    def test_road_walk_relaxes_sight_and_keeps_the_trainers_body_blocked(self):
        import playthrough_frlg as driver
        game,visits=self.field()
        state=driver.walk(game,14,68,tries=50)
        self.assertEqual((state["x"],state["y"]),(14,68))
        self.assertIn((8,40),visits,"the real adjacent route passes through the sight line")
        self.assertNotIn((9,40),visits,"the stationary trainer remains a physical obstacle")

class SafariGiftCompletion(unittest.TestCase):
    def test_entry_script_owns_the_automatic_warp_after_payment(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        import playthrough_frlg as driver

        state = {'map': 'FuchsiaCity_SafariZone_Entrance', 'x': 4, 'y': 4,
                 'mode': 'overworld', 'safari': [0, 0], 'money': 1500, 'bag': []}
        def press(button):
            self.assertEqual(button, 'up')
            state.update(mode='dialog', y=3)
        def tap(button):
            self.assertEqual(button, 'a')
            state.update(safari=[1, 600], money=1000, bag=['SAFARI_BALLx30'])
        def finish_script(game):
            # EnterSafariMode is followed by the script's warp, not a walk
            # planned against the entrance coordinates on the Center map.
            state.update(map='SafariZone_Center', x=26, y=30, mode='overworld')
        game = SimpleNamespace(st=lambda: state, pos=lambda: (state['map'], state['x'], state['y']),
            whiteouts=0, face=lambda direction: None, d=SimpleNamespace(press=press),
            tap=tap, step=lambda frames: None, bag_count=lambda item: 30 if state['safari'][0] else 0)
        with patch.object(driver, 'take_door') as door, \
             patch.object(driver, 'page_scene', side_effect=finish_script):
            result = driver.safari_enter(game)
        self.assertEqual((result['map'], result['x'], result['y']), ('SafariZone_Center', 26, 30))
        self.assertEqual(result['safari'], [1, 600])
        self.assertEqual(result['money'], 1000)
        self.assertEqual(door.call_count, 1, 'only the street-to-entrance walk is player controlled')

    def test_item_arrival_does_not_end_locked_fanfare_and_explanation(self):
        from playthrough_frlg import safari_hm03
        field = {'mode': 'overworld', 'flags': [], 'script': 'Attendant', 'locked': True,
                 'bag': ['HM03x1']}
        dialog = dict(field, mode='dialog')
        done = {'mode': 'overworld', 'flags': ['FLAG_GOT_HM03'], 'script': None, 'locked': False}
        class Gift:
            def __init__(self):
                self.state = field
                self.actions = []
            def st(self): return self.state
            def bag_count(self, name): return 1
            def step(self, frames):
                self.actions.append(('wait', frames))
                self.state = dialog
            def tap(self, button):
                self.actions.append(('confirm', button))
                self.state = done
        g = Gift()
        self.assertEqual(safari_hm03(g), done)
        self.assertEqual(g.actions, [('wait', 12), ('confirm', 'a')])

    def test_completed_native_gift_is_idempotent_without_legacy_alias(self):
        from playthrough_frlg import safari_hm03
        done = {'mode': 'overworld', 'flags': ['FLAG_GOT_HM03'], 'script': None, 'locked': False}
        g = type('Gift', (), {'st': lambda self: done, 'bag_count': lambda self, name: 1})()
        self.assertEqual(safari_hm03(g), done)


class DoubleRoadInputs(unittest.TestCase):
    def party(self):
        from types import SimpleNamespace
        actions = []
        game = SimpleNamespace(tap=lambda key: actions.append(key),
                               step=lambda frames: actions.append(('wait', frames)))
        # Physical row 0 can be back on the bench after a real switch. The
        # field's stale HP and the menu's display row are not its identity.
        menu = {'phase': 'Picking', 'purpose': 'Replacement', 'cursor': 0,
                'action_cursor': None, 'refusal': False, 'rows': [
                    {'index': 2, 'hp': 200, 'eligible': False},
                    {'index': 1, 'hp': 0, 'eligible': False},
                    {'index': 0, 'hp': 90, 'eligible': True},
                    {'index': 3, 'hp': 20, 'eligible': True},
                    {'index': 4, 'hp': 100, 'eligible': False},
                ]}
        state = {'dbattle': {'phase': 'party', 'party_menu': menu}}
        return game, state, menu, actions

    def test_required_double_replacement_selects_live_bench_then_send_out(self):
        from playthrough_frlg import road_double_input
        game, state, menu, actions = self.party()
        for cursor in (0, 1, 2):
            menu['cursor'] = cursor
            road_double_input(game, state)
        menu['action_cursor'] = 0
        road_double_input(game, state)
        self.assertEqual(actions, ['down', 'down', 'a', 'a'])

    def test_required_double_replacement_leaves_wrong_member_actions(self):
        from playthrough_frlg import road_double_input
        game, state, menu, actions = self.party()
        menu['action_cursor'] = 0
        road_double_input(game, state)
        menu.update(cursor=2, action_cursor=1)
        road_double_input(game, state)
        self.assertEqual(actions, ['b', 'up'])

    def test_double_replacement_waits_for_load_reshow_and_refusal_printer(self):
        from playthrough_frlg import road_double_input
        game, state, menu, actions = self.party()
        for phase in ('PartyIn', 'PartyOut', 'Reshow', 'BattleIn'):
            menu['phase'] = phase
            road_double_input(game, state)
        menu.update(phase='Picking', refusal=True,
                    backgrounds={'menus': {'printer': {'waiting_new_ab': False}}})
        road_double_input(game, state)
        menu['backgrounds']['menus']['printer']['waiting_new_ab'] = True
        road_double_input(game, state)
        self.assertEqual(actions, [('wait', 4)] * 5 + ['a'])

    def test_double_party_summary_and_voluntary_switch_can_be_cancelled(self):
        from playthrough_frlg import road_double_input
        game, state, menu, actions = self.party()
        state['dbattle']['phase'] = 'summary'
        road_double_input(game, state)
        state['dbattle']['phase'] = 'party'
        menu['purpose'] = 'Switch { slot: 0, block: None, already_selected: None }'
        road_double_input(game, state)
        self.assertEqual(actions, ['b', 'b'])

    def test_double_party_missing_observation_stops_instead_of_hammering_b(self):
        from playthrough_frlg import road_double_input
        game, state, _, actions = self.party()
        del state['dbattle']['party_menu']
        with self.assertRaisesRegex(AssertionError, 'double party menu observations missing'):
            road_double_input(game, state)
        self.assertEqual(actions, [])

    def test_depleted_first_move_reads_live_battler_and_walks_move_grid(self):
        from playthrough_frlg import road_double_input
        keys = []
        g = type('Pad', (), {'tap': lambda self, key: keys.append(key)})()
        b = {'phase': 'choose0', 'action_list': False, 'cursor': 0,
             'players': [{'sp': 'CHARIZARD', 'moves': ['SLASH', 'CUT', 'EMBER'],
                          'pp': [0, 27, 25]},
                         {'sp': 'ODDISH', 'moves': ['ABSORB'], 'pp': [20]}],
             'foes': [{'sp': 'MAGIKARP', 'hp': 30}], 'usable_moves': [[2], [0]]}
        road_double_input(g, {'dbattle': b})
        self.assertEqual(keys, ['down'])
        b['cursor'] = 2
        road_double_input(g, {'dbattle': b})
        self.assertEqual(keys, ['down', 'a'])
        b.update(phase='choose1', cursor=0)
        road_double_input(g, {'dbattle': b})
        self.assertEqual(keys[-1], 'a')

    def test_all_unusable_returns_to_native_struggle_branch(self):
        from playthrough_frlg import road_double_input
        keys = []
        g = type('Pad', (), {'tap': lambda self, key: keys.append(key)})()
        b = {'phase': 'choose0', 'action_list': False, 'cursor': 0,
             'players': [{'moves': ['SLASH'], 'pp': [0]}], 'usable_moves': [[]]}
        road_double_input(g, {'dbattle': b})
        b['action_list'] = True
        road_double_input(g, {'dbattle': b})
        b['selection_page'] = True
        road_double_input(g, {'dbattle': b})
        self.assertEqual(keys, ['b', 'a', 'a'])

    def test_double_recover_uses_live_hp_and_native_move_eligibility(self):
        from playthrough_frlg import road_double_input
        for enabled, hp, pp, legal, key in (
            (True, 40, [10, 3], [0, 1], 'right'),
            (True, 80, [10, 3], [0, 1], 'a'),
            (True, 40, [10, 0], [0], 'a'),
            (True, 40, [10, 3], [0], 'a'),  # native Disable / Taunt refusal
            (False, 40, [10, 3], [0, 1], 'a'),
        ):
            with self.subTest(enabled=enabled, hp=hp, pp=pp, legal=legal):
                keys = []
                g = type('Pad', (), {'tap': lambda self, key: keys.append(key)})()
                b = {'phase': 'choose0', 'action_list': False, 'cursor': 0,
                     'players': [{'sp': 'MEWTWO', 'hp': hp, 'max': 100,
                                  'moves': ['PSYCHIC', 'RECOVER'], 'pp': pp}],
                     'foes': [{'sp': 'MACHAMP', 'hp': 100}], 'usable_moves': [legal]}
                road_double_input(g, {'dbattle': b}, recover=enabled)
                self.assertEqual(keys, [key])

    def test_double_focus_uses_the_same_live_foe_for_move_and_target_selection(self):
        from playthrough_frlg import road_double_input
        keys = []
        g = type('Pad', (), {'tap': lambda self, key: keys.append(key)})()
        b = {'phase': 'choose0', 'action_list': False, 'cursor': 0,
             'players': [{'sp': 'MEWTWO', 'moves': ['PSYCHIC', 'STRENGTH'], 'pp': [10, 15]}],
             'foes': [{'sp': 'MACHAMP', 'hp': 100}, {'sp': 'HOUNDOOM', 'hp': 100}],
             'usable_moves': [[0, 1]]}
        road_double_input(g, {'dbattle': b}, focus=('HOUNDOOM',))
        self.assertEqual(keys, ['right'])  # STRENGTH; Psychic cannot hit the selected foe
        b.update(phase='target', target_cursor=3)
        road_double_input(g, {'dbattle': b}, focus=('HOUNDOOM',))
        b['target_cursor'] = 2
        road_double_input(g, {'dbattle': b}, focus=('HOUNDOOM',))
        self.assertEqual(keys[-2:], ['left', 'a'])
        b['foes'][1]['hp'] = 0
        road_double_input(g, {'dbattle': b}, focus=('HOUNDOOM',))
        b.update(phase='choose0', cursor=0)
        road_double_input(g, {'dbattle': b}, focus=('HOUNDOOM',))
        self.assertEqual(keys[-2:], ['right', 'a'])  # return to living Machamp and Psychic

    def test_move_style_preference_is_reselected_for_the_current_foe(self):
        from playthrough_frlg import best_move
        active = {'sp': 'MEWTWO', 'moves': ['STRENGTH', 'PSYCHIC'], 'pp': [15, 10]}
        seen = []

        def style(foe):
            seen.append(foe)
            return 'physical' if foe == 'CHANSEY' else None

        self.assertEqual(best_move(None, 'CHANSEY', style=style, active=active), 'STRENGTH')
        self.assertEqual(best_move(None, 'VAPOREON', style=style, active=active), 'PSYCHIC')
        self.assertEqual(seen, ['CHANSEY', 'VAPOREON'])

    def test_flee_hands_double_trainer_to_road_battle(self):
        from unittest.mock import patch
        import playthrough_frlg as driver
        field = {'mode': 'overworld'}
        states = iter([{'mode': 'dbattle', 'dbattle': {'trainer': 'TWINS KIRI & JAN'}}, field, field])
        g = type('Game', (), {'whiteouts': 0, 'st': lambda self: next(states),
                             'wait': lambda *a, **k: None})()
        with patch.object(driver, 'road_battle') as battle:
            self.assertEqual(driver.road_flee(g, trainer_opts={'revive': True}, item='SUPER_POTION'), field)
            battle.assert_called_once_with(g, item='SUPER_POTION', revive=True)

class FieldMoveRootSelection(unittest.TestCase):
    def test_party_selection_reads_wrapping_root_and_waits_for_unlock(self):
        import playthrough_frlg as driver
        class Field:
            menu_cursor_to = frlg.Game.menu_cursor_to
            def __init__(self, rows, cursor, delayed=False):
                self.rows, self.cursor = rows, cursor
                self.state, self.delay, self.sub = 'root', 24, 0
                self.delayed, self.pending, self.entry = delayed, None, 0
                self.d = self
                self.used = False
            def st(self):
                return {'mode': 'overworld', 'party': [{'sp': 'CHARIZARD', 'moves': ['CUT','SURF']}],
                        'menu': {'state': self.state, 'root_items': self.rows,
                                 'cursor': self.cursor, 'locked': self.delay > 0,
                                 'sub_cursor': self.sub,
                                 'entry': 'load' if self.entry else None}}
            def step(self, frames):
                self.delay = max(0, self.delay - frames)
                if self.entry:
                    self.entry = max(0, self.entry - frames)
                    if not self.entry:
                        self.state, self.pending = self.pending, None
            def tap(self, button): self.press(button)
            def press(self, button):
                if self.delay or self.entry: return
                if self.state == 'root':
                    if button in ('up','down'):
                        self.cursor = (self.cursor + (-1 if button == 'up' else 1)) % len(self.rows)
                    elif button == 'a':
                        target = 'party' if self.rows[self.cursor] == 'POKéMON' else 'wrong-page'
                        if self.delayed: self.pending, self.entry = target, 56
                        else: self.state = target
                elif self.state == 'party':
                    if button == 'a': self.state = 'other'
                elif self.state == 'other':
                    if button == 'up': self.sub = max(0, self.sub - 1)
                    elif button == 'down': self.sub = min(2, self.sub + 1)
                    elif button == 'a':
                        assert self.sub == 2, self.sub
                        self.used = True
        for rows in [['POKéMON','BAG','PLAYER','SAVE','OPTION','EXIT'],
                     ['POKéDEX','POKéMON','BAG','PLAYER','SAVE','OPTION','EXIT'],
                     ['RETIRE','POKéDEX','POKéMON','BAG','PLAYER','OPTION','EXIT']]:
            for cursor in range(len(rows)):
                for delayed in (False, True):
                    with self.subTest(rows=rows, cursor=cursor, delayed=delayed):
                        g = Field(rows, cursor, delayed)
                        driver.pick_field_move(g, 'SURF', tries=90)
                        self.assertTrue(g.used)

if __name__=='__main__':unittest.main()
