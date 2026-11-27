"""Ordinary travel and move preparation for the Tower's mixed challenge."""

from frlg import require
import five_island_playthrough as island
import legendary_playthrough as legendary
import playthrough_frlg as p
from sapphire_playthrough import sail, scene


def thunder_for_mixed(g, checkpoint):
    """Collect the original Power Plant TM and teach it through the TM CASE.

    The normal captured Zapdos has no electric attack, and Mewtwo's initial
    attacks leave the mixed challenge's Water/Psychic opponents poorly covered.
    The unused TM25 pickup supplies coverage without changing saved stats.
    """
    from trainer_tower_playthrough import LOBBY, heal
    require(g.pos()[0] == LOBBY, 'prepare from the actual tower lobby')
    slot = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'MEWTWO')
    if 'THUNDER' in g.st()['party'][slot]['moves']:
        return
    require('FLAG_FOUGHT_ZAPDOS' in g.st()['flags'], 'the original Power Plant route must already be open')
    require('FLAG_HIDE_POWER_PLANT_TM25' not in g.st()['flags'] or g.bag_count('TM25'),
            'the one-time Thunder TM must still be available')
    heal(g)
    if not any('CUT' in mon['moves'] for mon in g.st()['party']):
        crab = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'KRABBY')
        g.teach_machine('HM01', slot=crab)
    if not g.bag_count('TM25'):
        p.enter_warp(g, (9, 15), 'down', expect_map='SevenIsland_TrainerTower')
        island.cross_water_edge(g, 'down', 'SevenIsland', range(48, 72))
        island.surf_walk(g, 16, 12, elev_aware=True)
        p.enter_warp(g, (16, 13), 'down', expect_map='SevenIsland_Harbor')
        sail(g, 'SevenIsland', 'VermilionCity')
        checkpoint('mixed_vermilion_supplies')
        return finish_thunder_preparation(g, checkpoint)
    teach_thunder(g, checkpoint)
    checkpoint('mixed_coverage_ready')


def finish_thunder_preparation(g, checkpoint):
    """Continue the real supply trip from its Kanto arrival or plant checkpoint."""
    from trainer_tower_playthrough import LOBBY, reach_lobby
    require(g.pos()[0] in ('VermilionCity', 'PowerPlant'), 'resume at a real supply-trip checkpoint')
    if g.pos()[0] == 'VermilionCity':
        p.road_to_cerulean(g, item=p.road_item(g))
        p.cerulean_center(g)
        p.cerulean_to_route9(g, item=p.road_item(g))
        p.route9_cross(g, item=p.road_item(g))
        p.walk(g, 18, 4, item=p.road_item(g))
        for target in ((19, 20), (19, 45), (18, 45), (14, 44), (7, 41)):
            island.surf_walk(g, *target, elev_aware=True)
        p.enter_warp(g, (7, 40), 'up', expect_map='PowerPlant')
        checkpoint('mixed_power_plant_entry')
    lead = next(mon for mon in g.st()['party'] if mon['sp'] == 'MEWTWO')
    if not g.bag_count('TM25') and 'THUNDER' not in lead['moves']:
        p.take_item_ball(g, 46, 37)
        scene(g, [], [])
        require(g.bag_count('TM25') == 1 and 'FLAG_HIDE_POWER_PLANT_TM25' in g.st()['flags'],
                'the real item script must award Thunder and remove its ball')
        checkpoint('mixed_thunder_pickup')
    teach_thunder(g, checkpoint)
    legendary.zapdos_to_saffron(g, lambda name: None)
    if g.pos()[0] == 'SaffronCity_PokemonCenter_1F':
        p.leave_center(g)
    p.seeker_saffron_to_vermilion(g, item=p.road_item(g))
    sail(g, 'VermilionCity', 'SevenIsland')
    p.enter_warp(g, (8, 2), 'up', expect_map='SevenIsland')
    p.heal_at_center(g, (12, 3), 'up', 'SevenIsland_PokemonCenter_1F', stand=(7, 4))
    reach_lobby(g)
    require(g.pos()[0] == LOBBY, 'the supply trip must return through the real tower entrance')
    checkpoint('mixed_coverage_ready')


def teach_thunder(g, checkpoint):
    slot = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'MEWTWO')
    moves = g.st()['party'][slot]['moves']
    if 'THUNDER' in moves:
        return
    require('SEISMIC_TOSS' in moves, 'the actual prepared Mewtwo must own the replaceable move')
    g.teach_machine('TM25', slot=slot, forget=moves.index('SEISMIC_TOSS'))
    require('THUNDER' in g.st()['party'][slot]['moves'] and g.bag_count('TM25') == 0,
            'normal teaching must replace one move and consume the TM')
    checkpoint('mixed_thunder_learned')


def fund_medicine(g):
    """Sell a limited part of the owned capture stock through the tower mart."""
    from trainer_tower_playthrough import LOBBY
    require(g.pos()[0] == LOBBY, 'use the actual tower mart')
    # Keep at least fifteen balls for later events; never sell unique rewards.
    count = min(20, max(0, g.bag_count('ULTRA_BALL') - 15))
    if g.st()['money'] >= 20000 or not count:
        return
    p.walk(g, 14, 11)
    g.face('up')
    g.tap('a')
    scene(g, [], [], stop_when=lambda state: bool(state.get('shop')))
    g.shop_sell('ULTRA_BALL', count)
    g.shop_close()
    scene(g, [], [])
