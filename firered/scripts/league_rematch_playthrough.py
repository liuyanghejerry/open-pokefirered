"""Post-game (Round 2) Pokémon League rematch driver & roster oracle.

Expected species/levels are the EliteFour*2 and ChampionRematch* parties in
pret/pokefirered src/data/trainer_parties.h. Opponent order may change with the
original replacement AI; observe every actual battler, not a presumed order.
"""

import json

from frlg import require
from sapphire_playthrough import observe_field_text, sail, scene


ROSTERS = {
    'LORELEI': (('DEWGONG', 64), ('CLOYSTER', 63), ('PILOSWINE', 63), ('JYNX', 66), ('LAPRAS', 66)),
    'BRUNO': (('STEELIX', 65), ('HITMONCHAN', 65), ('HITMONLEE', 65), ('STEELIX', 66), ('MACHAMP', 68)),
    'AGATHA': (('GENGAR', 66), ('CROBAT', 66), ('MISDREAVUS', 65), ('ARBOK', 68), ('GENGAR', 70)),
    'LANCE': (('GYARADOS', 68), ('DRAGONITE', 66), ('KINGDRA', 66), ('AERODACTYL', 70), ('DRAGONITE', 72)),
    'CHAMPION_SQUIRTLE': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                         ('ARCANINE', 73), ('EXEGGUTOR', 73), ('BLASTOISE', 75)),
    'CHAMPION_BULBASAUR': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                          ('GYARADOS', 73), ('ARCANINE', 73), ('VENUSAUR', 75)),
    'CHAMPION_CHARMANDER': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                           ('EXEGGUTOR', 73), ('GYARADOS', 73), ('CHARIZARD', 75)),
}

CHAMPION_BY_PLAYER_STARTER = {
    0: 'CHAMPION_CHARMANDER',  # Bulbasaur -> Rival chose Charmander
    1: 'CHAMPION_BULBASAUR',   # Squirtle  -> Rival chose Bulbasaur
    2: 'CHAMPION_SQUIRTLE',    # Charmander -> Rival chose Squirtle
}


class RematchRoster:
    """An observer has no game handle and cannot send input or advance RNG."""
    def __init__(self, trainer):
        self.expected = set(ROSTERS[trainer])
        self.seen = set()
        self.texts = []

    def __call__(self, state):
        observe_field_text(state, self.texts)
        battle = state.get('battle')
        if battle:
            opponent = (battle['foe'], battle['foe_lv'])
            require(opponent in self.expected, f'not the original rematch roster: {opponent}')
            self.seen.add(opponent)

    def complete(self):
        require(self.seen == self.expected,
                f'rematch evidence is missing opponents: {sorted(self.expected - self.seen)}')
        return sorted(self.seen)


def verify_pre_sapphire_guard_block(g):
    """Verify Indigo Plateau guard blocks League entry when National Dex is active
    before the Sevii Network Machine (`FLAG_SYS_CAN_LINK_WITH_RS`) is finished."""
    import playthrough_frlg as p

    st = g.st()
    if st['map'] == 'IndigoPlateau_PokemonCenter_1F' and g.npc_at(4, 2) is None:
        # In retail FireRed (`ContinueGameWarp`), CONTINUE preserves the saved visit's
        # object templates without running `MAP_SCRIPT_ON_TRANSITION`; step out and back
        # through the front door so `IndigoPlateau_PokemonCenter_1F_OnTransition` runs.
        p.leave_map_by_warp(g, 'IndigoPlateau_Exterior')
        st = g.st()
    if st['map'] == 'IndigoPlateau_Exterior':
        p.walk(g, *p.INDIGO_DOOR_STAND, tries=300)
        p.face_and_press(g, 'up', expect_map='IndigoPlateau_PokemonCenter_1F')
        st = g.st()
    require(st['map'] == 'IndigoPlateau_PokemonCenter_1F',
            f'must stand in IndigoPlateau_PokemonCenter_1F: {g.pos()}')
    require('FLAG_SYS_NATIONAL_DEX' in st['flags'], 'National Dex must be enabled')
    require('FLAG_SYS_CAN_LINK_WITH_RS' not in st['flags'],
            'Sapphire link flag must still be unset')
    p.walk(g, 4, 3, tries=300)
    guard = g.npc_at(4, 2)
    require(guard is not None, f'League door guard must block (4,2): {g.d.npcs()}')
    g.face('up')
    texts = []
    g.tap('a')
    scene(g, texts, [])
    joined = ' '.join(' '.join(texts).split())
    require('LORELEI' in joined and ('absent' in joined.lower() or 'closed' in joined.lower()),
            f'expected Lorelei-absent guard message, got: {joined!r}')
    require(g.st()['map'] == 'IndigoPlateau_PokemonCenter_1F',
            'guard must prevent entering Lorelei room while she is absent')
    return joined


def _yes_no_ready(st):
    yn = (st.get('field_interaction') or {}).get('yes_no') or {}
    return bool(yn.get('input_ready'))


def _answer_yes_no(g, choose_yes=True):
    st = g.st()
    yn = (st.get('field_interaction') or {}).get('yes_no') or {}
    cur = yn.get('cursor', 0)
    target = 0 if choose_yes else 1
    if cur != target:
        g.tap('down' if target > cur else 'up', gap=2)
    g.tap('a', gap=2)


def _go_warp(g, dest_map, item=None):
    import playthrough_frlg as p
    snap = g.d.map()
    grid = snap['grid']
    h, w = len(grid), len(grid[0])
    if any(grid[c['y']][c['x']] in '.gwi' for c in snap['warps'] if c['dest'] == dest_map):
        p.leave_map_by_warp(g, dest_map, item=item)
        return
    for cand in snap['warps']:
        if cand['dest'] != dest_map:
            continue
        wx, wy = cand['x'], cand['y']
        if grid[wy][wx] == '#':
            for dx, dy, direction in ((0, 1, 'up'), (0, -1, 'down'), (1, 0, 'left'), (-1, 0, 'right')):
                sx, sy = wx + dx, wy + dy
                if 0 <= sx < w and 0 <= sy < h and p.reachable(g, (sx, sy), npcs=True):
                    p.enter_warp(g, (wx, wy), direction, expect_map=dest_map, item=item)
                    return
    p.leave_map_by_warp(g, dest_map, item=item)


def _walk_seam(g, direction, dest_map, item=None):
    import playthrough_frlg as p
    gr = g.grid()
    rows, w, h = gr['grid'], gr['w'], gr['h']
    if direction == 'left':
        cands = [(0, y) for y in range(h) if rows[y][0] in '.g' and p.reachable(g, (0, y), npcs=True)]
    elif direction == 'down':
        cands = [(x, h - 1) for x in range(w) if rows[h - 1][x] in '.g' and p.reachable(g, (x, h - 1), npcs=True)]
    else:
        raise AssertionError(f'unsupported seam direction: {direction}')
    require(cands, f'no reachable {direction} seam tile on {g.pos()}')
    p.walk(g, *cands[0], tries=900, item=item)
    p.walk_to_map(g, direction, dest_map, presses=12, item=item)


def tower_roof_to_indigo_with_fly(g, checkpoint=lambda _name: None):
    """Travel from TrainerTower_Roof (end of m50) to IndigoPlateau_PokemonCenter_1F
    using real ferry, VS Seeker funds, Saffron Mart medicine, Celadon Dept Store
    TM31 Brick Break & X-items, Route 16 HM02 Fly, Fuchsia Move Deleter, and
    Route 23 Max Elixir."""
    import five_island_playthrough as island
    import legendary_playthrough as legendary
    import playthrough_frlg as p
    from field_travel_playthrough import fly
    from trainer_tower_playthrough import LOBBY, roof_to_lobby
    from tutor_playthrough import deleter_select

    if g.pos()[0] == 'TrainerTower_Roof':
        roof_to_lobby(g)
    if g.pos()[0] == LOBBY:
        p.enter_warp(g, (9, 15), 'down', expect_map='SevenIsland_TrainerTower')
    if g.pos()[0] == 'SevenIsland_TrainerTower':
        island.cross_water_edge(g, 'down', 'SevenIsland', range(48, 72))
    if g.pos()[0] == 'SevenIsland':
        island.surf_walk(g, 16, 12, elev_aware=True)
        p.enter_warp(g, (16, 13), 'down', expect_map='SevenIsland_Harbor')
    if g.pos()[0] == 'SevenIsland_Harbor':
        sail(g, 'SevenIsland', 'VermilionCity')
        checkpoint('rematch_vermilion')

    if g.pos()[0] == 'VermilionCity':
        p.vermilion_to_route6(g, item=p.road_item(g))
        p.enter_warp(g, (12, 5), 'up', expect_map='Route6_NorthEntrance', item=p.road_item(g))
        p.enter_warp(g, (4, 1), 'up', expect_map='SaffronCity', item=p.road_item(g))

    if g.pos()[0] in ('SaffronCity', 'SaffronCity_PokemonCenter_1F'):
        legendary.raise_capture_funds(g, lambda _n: None, target=60000)
        p.saffron_mart(g, hyper_potions=35, revives=10, full_heals=10)

    # Walk Saffron -> Route 7 -> Celadon for TM31 Brick Break, X-items & Route 16 HM02 Fly
    if g.pos()[0] == 'SaffronCity':
        p.saffron_to_west_gate(g, p.road_item(g))
    if g.pos()[0] == 'Route7_EastEntrance':
        p.gate_to_route7(g, p.road_item(g))
    if g.pos()[0] == 'Route7':
        p.route7_to_celadon(g, p.road_item(g))

    if g.pos()[0] == 'CeladonCity':
        item = p.road_item(g)
        p.walk(g, *p.DEPT_STORE_STEP, tries=900, item=item)
        g.face('up')
        g.d.press('up')
        g.step(24)
        g.wait('control_ready', 600, must=False)
        p.step_off_warp(g)

        # 2F: buy TM31 BRICK_BREAK for Mewtwo's 4x coverage vs Champion's Tyranitar
        p.silph_climb(g, p.DEPT_STORE_UP[:1], item)
        p.step_off_warp(g)
        if not any('BRICK_BREAK' in m['moves'] for m in g.st()['party']) and g.bag_count('TM31') == 0:
            if g.st()['money'] >= p.item_price('TM31'):
                p.silph_step(g, 3, 6, item=item)
                g.face('left')
                g.d.press('a')
                g.step(8)
                g.wait('shop_open', 600)
                g.shop_buy('TM31', 1)
                g.shop_close()

        # 5F: buy X_SPECIAL, X_DEFEND, X_SPEED, GUARD_SPEC
        p.silph_climb(g, p.DEPT_STORE_UP[1:], item)
        p.step_off_warp(g)
        p.silph_step(g, *p.DEPT_STORE_X_STAND, item=item)
        g.face('left')
        g.d.press('a')
        g.step(8)
        g.wait('shop_open', 600)
        for xitem, want in (('X_SPECIAL', 18), ('X_DEFEND', 15), ('X_SPEED', 5), ('GUARD_SPEC', 7)):
            need = min(max(0, want - g.bag_count(xitem)), g.st()['money'] // p.item_price(xitem))
            if need > 0:
                g.shop_buy(xitem, need)
        g.shop_close()
        p.silph_climb(g, p.DEPT_STORE_DOWN, item)
        require(g.pos()[0] == 'CeladonCity', f'expected CeladonCity after Dept Store: {g.pos()}')

        # Obtain HM02 FLY on Route 16 if not already owned
        if not any('FLY' in m['moves'] for m in g.st()['party']):
            if g.bag_count('HM02') == 0 and 'FLAG_GOT_HM02' not in g.st()['flags']:
                _walk_seam(g, 'left', 'Route16', item=p.road_item(g))
                p.walk(g, 41, 12, tries=600, item=p.road_item(g))
                if g.npc_at(41, 11) is not None:
                    p.cut_tree(g, (41, 11), item=p.road_item(g))
                p.enter_warp(g, (27, 6), 'left', expect_map='Route16_NorthEntrance_1F', item=p.road_item(g))
                p.enter_warp(g, (1, 3), 'left', expect_map='Route16', item=p.road_item(g))
                _go_warp(g, 'Route16_House', item=p.road_item(g))
                woman = next(n for n in g.d.npcs() if 'Woman' in (n.get('script') or ''))
                p.walk(g, woman['x'], woman['y'] + 1, tries=120)
                g.face('up')
                g.tap('a', gap=2)
                scene(g, [], [])
                require('FLAG_GOT_HM02' in g.st()['flags'] and g.bag_count('HM02') == 1,
                        'Route16 secret house must grant HM02 Fly')
                _go_warp(g, 'Route16', item=p.road_item(g))
            flyer = next(i for i, m in enumerate(g.st()['party'])
                         if m['sp'] in ('ARTICUNO', 'MOLTRES', 'ZAPDOS'))
            moves = g.st()['party'][flyer]['moves']
            g.teach_machine('HM02', slot=flyer, forget=0 if len(moves) == 4 else None)
            require('FLY' in g.st()['party'][flyer]['moves'], 'bird must learn HM02 Fly')

    # Replace HM04 STRENGTH on Mewtwo with TM31 BRICK_BREAK via Fuchsia Move Deleter
    mewtwo_idx = next((i for i, m in enumerate(g.st()['party']) if m['sp'] == 'MEWTWO'), None)
    if (mewtwo_idx is not None
            and 'STRENGTH' in g.st()['party'][mewtwo_idx]['moves']
            and g.bag_count('TM31') > 0):
        fly(g, 'FUCHSIA_CITY', 'FuchsiaCity')
        _go_warp(g, 'FuchsiaCity_House3', item=p.road_item(g))
        p.walk(g, 4, 5, tries=200)
        g.face('up')
        g.tap('a', gap=2)
        scene(g, [], [], stop_when=_yes_no_ready)
        _answer_yes_no(g, True)
        deleter_select(g, 'MEWTWO', 'STRENGTH')
        _answer_yes_no(g, True)
        scene(g, [], [])
        require('STRENGTH' not in g.st()['party'][mewtwo_idx]['moves'],
                'Move Deleter must delete STRENGTH from Mewtwo')
        g.teach_machine('TM31', slot=mewtwo_idx)
        require('BRICK_BREAK' in g.st()['party'][mewtwo_idx]['moves'],
                'Mewtwo must learn TM31 Brick Break')
        _go_warp(g, 'FuchsiaCity', item=p.road_item(g))

    if g.pos()[0] != 'IndigoPlateau_PokemonCenter_1F':
        if g.pos()[0] != 'IndigoPlateau_Exterior':
            fly(g, 'INDIGO_PLATEAU', 'IndigoPlateau_Exterior')
        # Pick up the hidden MAX_ELIXIR at Route23 (9,8) just south of Indigo Plateau, then Fly right back
        if 'FLAG_HIDDEN_ITEM_ROUTE23_MAX_ELIXIR' not in g.st().get('native_flags', []):
            _walk_seam(g, 'down', 'Route23', item=p.road_item(g))
            for sx, sy, fdir in ((9, 7, 'down'), (9, 9, 'up'), (10, 8, 'left'), (8, 8, 'right')):
                if p.reachable(g, (sx, sy), npcs=True):
                    p.walk(g, sx, sy, tries=900, item=p.road_item(g))
                    g.face(fdir)
                    g.tap('a', gap=2)
                    scene(g, [], [])
                    break
            fly(g, 'INDIGO_PLATEAU', 'IndigoPlateau_Exterior')
        p.walk(g, *p.INDIGO_DOOR_STAND, tries=600, item=p.road_item(g))
        p.face_and_press(g, 'up', expect_map='IndigoPlateau_PokemonCenter_1F')
        p.step_off_warp(g)

    require(g.pos()[0] == 'IndigoPlateau_PokemonCenter_1F', f'expected Indigo Center: {g.pos()}')
    require(g.npc_at(4, 2) is None, 'League rematch doorway (4,2) must be open after Sapphire')

    lead_idx = next((i for i, m in enumerate(g.st()['party']) if m['sp'] == 'MEWTWO'), 0)
    if lead_idx != 0:
        g.party_lead(lead_idx)
    p.nurse_heal(g, 'IndigoPlateau_PokemonCenter_1F', stand=p.INDIGO_NURSE_STAND, nurse_dir='up')

    # Top up FULL_RESTORE / REVIVE / FULL_HEAL at Indigo Plateau Mart if affordable
    if g.st()['money'] >= p.item_price('FULL_HEAL'):
        p.walk(g, 2, 7, tries=300)
        g.face('left')
        g.d.press('a')
        g.step(8)
        g.wait('shop_open', 600)
        for mitem, want in (('FULL_RESTORE', 10), ('REVIVE', 15), ('FULL_HEAL', 15)):
            need = min(max(0, want - g.bag_count(mitem)), g.st()['money'] // p.item_price(mitem))
            if need > 0:
                g.shop_buy(mitem, need)
        g.shop_close()
    checkpoint('rematch_indigo_ready')


def run_league_rematch_round2(
    g,
    *,
    resume=None,
    cut_fn=lambda _g, _bid: None,
    style=None,
    include_prep=False,
):
    """Beat all four Round-2 Elite Four members and the Round-2 Champion,
    verifying every opponent species/level with `RematchRoster`, then complete
    2nd Hall of Fame, credits, ending autosave, and cold-process CONTINUE."""
    import playthrough_frlg as p

    st0 = g.st()
    require('FLAG_SYS_CAN_LINK_WITH_RS' in st0['flags'],
            'Round-2 League requires FLAG_SYS_CAN_LINK_WITH_RS')
    hof_before = st0.get('hof', 0)
    starter_var = p.saved_var(g, 'VAR_STARTER_MON')
    champ_key = CHAMPION_BY_PLAYER_STARTER.get(starter_var if starter_var in (0, 1, 2) else 2,
                                               'CHAMPION_SQUIRTLE')

    if style is None:
        rematch_boost = (('GUARD_SPEC', 1), ('X_DEFEND', 2), ('X_SPECIAL', 3), ('X_ATTACK', 2))
        champ_boost = (('X_SPECIAL', 3), ('X_ATTACK', 2), ('X_SPEED', 1))
    else:
        boost_item = 'X_SPECIAL' if style == 'special' else 'X_ATTACK'
        rematch_boost = (('GUARD_SPEC', 1), ('X_DEFEND', 2), (boost_item, 3))
        champ_boost = ((boost_item, 3), ('X_DEFEND', 2), ('X_SPEED', 1))

    rosters = {}

    def prep_indigo():
        tower_roof_to_indigo_with_fly(g, lambda _n: None)
        cut_fn(g, 'm51a_indigo')

    def beat(room, who, stand, flag, cut):
        mark = g.whiteouts
        p.league_climb(g, room, item=p.road_item(g), mark=mark)
        st = g.st()
        if flag not in st['flags']:
            obs = RematchRoster(who)
            recover_flag = any('RECOVER' in m['moves'] for m in st['party'][:1])
            p.league_fight(
                g, room, who, stand, flag,
                item=p.road_item(g), mark=mark,
                floor=0.55, boost=rematch_boost,
                style=style, observe=obs, recover=recover_flag,
            )
            rosters[who] = obs.complete()
        cut_fn(g, cut)

    parts = []
    if include_prep:
        parts.append(('m51a_indigo', prep_indigo))
    parts.extend([
        ('m51b_lorelei', lambda: beat('PokemonLeague_LoreleisRoom', 'LORELEI', (6, 6),
                                      'FLAG_DEFEATED_LORELEI', 'm51b_lorelei')),
        ('m51c_bruno', lambda: beat('PokemonLeague_BrunosRoom', 'BRUNO', (6, 6),
                                    'FLAG_DEFEATED_BRUNO', 'm51c_bruno')),
        ('m51d_agatha', lambda: beat('PokemonLeague_AgathasRoom', 'AGATHA', (6, 6),
                                     'FLAG_DEFEATED_AGATHA', 'm51d_agatha')),
        ('m51e_lance', lambda: beat('PokemonLeague_LancesRoom', 'LANCE', (6, 9),
                                    'FLAG_DEFEATED_LANCE', 'm51e_lance')),
    ])

    mark = g.whiteouts
    for part in p.leg_parts(resume, parts, 'm51_league_rematch'):
        part()

    pp_item = 'MAX_ELIXIR' if g.bag_count('MAX_ELIXIR') else p.M29_PP_ITEM
    p.league_restore(g, item=pp_item)
    st = p.league_climb(g, p.CHAMPION_ROOM, item=p.road_item(g), mark=mark)
    require('FLAG_DEFEATED_LANCE' in st['flags'], 'Lance must be defeated before Champion')
    champ_obs = RematchRoster(champ_key)
    recover_flag = any('RECOVER' in m['moves'] for m in st['party'][:1])
    b = champ_boost if g.bag_count('X_SPEED') >= 1 else rematch_boost
    p.league_champion(
        g, item=p.road_item(g), mark=mark,
        floor=0.6, boost=b,
        style=style, observe=champ_obs, recover=recover_flag,
        opening_foe='HERACROSS', boost_floor=0.75,
    )
    rosters[champ_key] = champ_obs.complete()

    for _ in range(900):
        st = g.st()
        if p.clear_prompts(g):
            continue
        if st['mode'] == 'credits':
            break
        g.step(6)
    p.league_ending(g, mark)
    p.league_credits(g)
    g.continue_after_reset()
    st = p.settle_field(g)
    require('FLAG_SYS_GAME_CLEAR' in st['flags'], 'FLAG_SYS_GAME_CLEAR must remain set')
    require(st.get('hof', 0) >= max(2, hof_before + 1),
            f'Round-2 induction must append a 2nd Hall of Fame record: before={hof_before}, after={st.get("hof")}')
    require(st['map'] == 'PalletTown' and (st['x'], st['y']) == (6, 8),
            f'post-credits CONTINUE must land at PalletTown (6,8): {g.pos()}')
    g.save()
    saved = json.loads(g.save_path.read_text())
    require(len(saved.get('hall_of_fame', [])) >= 2,
            f'saved hall_of_fame must retain both inductions: {len(saved.get("hall_of_fame", []))}')
    require(dict(saved.get('vars', [])).get('VAR_MAP_SCENE_POKEMON_LEAGUE') == 0,
            'ResetEliteFour must reset VAR_MAP_SCENE_POKEMON_LEAGUE to 0 for future rematches')
    return st, rosters
