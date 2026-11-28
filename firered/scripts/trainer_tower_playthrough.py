"""Ordinary Trainer Tower visits, using the player's real party and inventory."""

import json
from pathlib import Path

from frlg import item_price, require, required_party_input
import five_island_playthrough as island
import pc_playthrough as pc
import playthrough_frlg as p
from sapphire_playthrough import scene
from selphy_playthrough import storage_label

LOBBY = 'TrainerTower_Lobby'
MODES = ('SINGLE', 'DOUBLE', 'KNOCKOUT', 'MIXED', 'EXIT')
# Original gTrainerTowerFloors and per-mode challenge pick tables, not all six
# candidates in each trainer's data. Observe every actual sendout per floor.
SINGLE_OPPONENTS = (
    ('FERALIGATR', 'KANGASKHAN'), ('BEEDRILL', 'YANMA'),
    ('WEEZING', 'EXEGGCUTE'), ('PRIMEAPE', 'SLOWBRO'),
    ('NIDOKING', 'TAUROS'), ('DUNSPARCE', 'POLITOED'),
    ('MEOWTH', 'CHANSEY'), ('TOGEPI', 'SNORLAX'),
)
DOUBLE_OPPONENTS = (
    ('JOLTEON', 'ESPEON'), ('ALAKAZAM', 'HOUNDOOM'), ('GOLEM', 'MACHAMP'),
    ('PILOSWINE', 'CROBAT'), ('BLISSEY', 'ARCANINE'), ('URSARING', 'FURRET'),
    ('LANTURN', 'DRAGONAIR'), ('GYARADOS', 'RHYDON'),
)
KNOCKOUT_OPPONENTS = (
    ('MAGBY', 'TOGEPI', 'SMOOCHUM'), ('CHARIZARD', 'FLAREON', 'POLIWRATH'),
    ('MILTANK', 'VILEPLUME', 'LAPRAS'), ('CHANSEY', 'SEAKING', 'VAPOREON'),
    ('NIDORAN_F', 'NIDORINA', 'NIDOQUEEN'), ('AMPHAROS', 'GRANBULL', 'MISDREAVUS'),
    ('GOLDEEN', 'QWILFISH', 'MANTINE'), ('STARMIE', 'ARCANINE', 'VENUSAUR'),
)
MIXED_FLOORS = (
    ('SINGLE', ('STARMIE', 'KINGDRA')), ('SINGLE', ('HYPNO', 'GENGAR')),
    ('SINGLE', ('JOLTEON', 'PORYGON2')), ('DOUBLE', ('NIDOQUEEN', 'NIDOKING')),
    ('DOUBLE', ('CORSOLA', 'KINGLER')), ('KNOCKOUT', ('LEDIAN', 'GYARADOS', 'TYRANITAR')),
    ('DOUBLE', ('HITMONLEE', 'HITMONCHAN')), ('KNOCKOUT', ('CHARIZARD', 'NIDOQUEEN', 'POLIWRATH')),
)
PRIZES = ('UP_GRADE', 'DRAGON_SCALE', 'METAL_COAT', 'KINGS_ROCK')
MAX_TIME = 60 * 60 * 60 - 1
MEDICINES = {'POTION', 'SUPER_POTION', 'HYPER_POTION', 'MAX_POTION',
             'FULL_RESTORE', 'REVIVE', 'FULL_HEAL', 'ANTIDOTE',
             'PARALYZE_HEAL', 'AWAKENING', 'BURN_HEAL', 'ICE_HEAL', 'LEMONADE'}


def choose(g, texts, items, answer):
    """Answer a known original script menu, retaining its preceding text."""
    scene(g, texts, [], stop_when=lambda state: bool(state.get('mchoice')))
    menu = g.st().get('mchoice')
    require(menu and tuple(menu['items']) == tuple(items), f'unexpected tower menu: {menu}')
    require(answer is None or answer in items, f'unknown menu answer: {answer}')
    if answer is None:
        g.tap('b')
        return
    for _ in range(len(items) + 2):
        menu = g.st()['mchoice']
        if menu['items'][menu['cursor']] == answer:
            g.tap('a')
            return
        g.tap('down')
    raise AssertionError('the tower menu cursor did not reach the selected answer')


def admission(g):
    require(g.pos()[0] == LOBBY, 'enter through the original lobby trigger')
    require(dict(island.saved(g)['vars']).get('VAR_MAP_SCENE_TRAINER_TOWER', 0) == 0,
            'the receptionist must be accepting a new challenge')
    p.walk(g, 9, 8)
    g.face('up')
    g.d.press('up')
    g.step(24)


def decline_choices(g):
    texts = []
    before = g.st()['tower']
    admission(g)
    choose(g, texts, ('YES', 'NO', 'INFO'), 'INFO')
    choose(g, texts, ('YES', 'NO', 'INFO'), 'NO')
    scene(g, texts, [])
    require(any('TIME ATTACK' in line for line in texts), 'the INFO explanation must really print')
    for answer in ('EXIT', None):
        admission(g)
        choose(g, texts, ('YES', 'NO', 'INFO'), 'YES')
        choose(g, texts, MODES, answer)
        scene(g, texts, [])
        require(g.pos() == (LOBBY, 9, 8), 'declining must walk back from the admission trigger')
        require(g.st()['tower'] == before, 'declining must not start or reset a challenge')
    return texts


def begin(g, mode='SINGLE'):
    require(mode in MODES[:-1], 'choose an actual challenge')
    texts = []
    admission(g)
    choose(g, texts, ('YES', 'NO', 'INFO'), 'YES')
    choose(g, texts, MODES, mode)
    scene(g, texts, [])
    run = g.st()['tower']
    require(run and run['mode'] == MODES.index(mode) and run['floors_cleared'] == 0,
            'the original receptionist must start the selected challenge')
    require(all(mon['hp'] == mon['max'] and mon['status'] == 'None' for mon in g.st()['party']),
            'admission must heal the actual party')
    return texts


def prepare_party(g):
    require(g.pos()[0] == 'SevenIsland_PokemonCenter_1F', 'prepare at the actual Seven Island PC')
    saved = island.saved(g)
    box = next((i for i, row in enumerate(saved['pc_boxes']) if len(row['mons']) <= 27), None)
    require(box is not None, 'three real PC spaces are required')
    depositable = [mon for mon in saved['party']
                   if mon['species'] not in ('MEWTWO', 'KRABBY', 'HORSEA')]
    require(len(depositable) >= 3, f"expected 3 depositable members: {[m['species'] for m in saved['party']]}")
    pc.open_storage(g, 1)
    for mon in depositable[:3]:
        slot = next(i for i, row in enumerate(g.st()['party']) if row['sp'] == mon['species'])
        pc.deposit(g, slot, storage_label(mon), box)
    pc.close_storage(g)
    saved = island.saved(g)
    pc.open_storage(g, 0)
    for species in ('MOLTRES', 'ARTICUNO', 'ZAPDOS'):
        box, slot, mon = pc.box_member(saved, species)
        pc.withdraw(g, box, slot, storage_label(mon))
    pc.close_storage(g)
    lead = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'MEWTWO')
    if lead:
        g.party_lead(lead)


def reach_lobby(g):
    p.enter_warp(g, (7, 8), 'down', expect_map='SevenIsland')
    island.cross_water_edge(g, 'up', 'SevenIsland_TrainerTower', range(g.grid()['w']))
    island.surf_walk(g, 58, 8, elev_aware=True)
    p.enter_warp(g, (58, 7), 'up', expect_map=LOBBY)


def stock_medicine(g):
    require(g.pos()[0] == LOBBY, 'buy from the actual tower mart')
    desired = {'HYPER_POTION': 12, 'REVIVE': 5, 'FULL_HEAL': 6}
    purchases = dict.fromkeys(desired, 0)
    money = g.st()['money']
    # Tower battles pay no prize money. Spread the remaining real budget
    # across healing, revives and cures instead of asking the amount chooser
    # for an unaffordable quantity that it can never reach.
    while True:
        bought = False
        for item, want in desired.items():
            price = item_price(item)
            if g.bag_count(item) + purchases[item] < want and price <= money:
                purchases[item] += 1
                money -= price
                bought = True
        if not bought:
            break
    if not any(purchases.values()):
        return
    p.walk(g, 14, 11)
    g.face('up')
    g.tap('a')
    texts = []
    scene(g, texts, [], stop_when=lambda state: bool(state.get('shop')))
    for item, amount in purchases.items():
        if amount:
            g.shop_buy(item, amount)
    g.shop_close()
    scene(g, texts, [])


def heal(g):
    require(g.pos()[0] == LOBBY, 'use the real tower nurse')
    p.walk(g, 4, 11)
    g.face('up')
    g.tap('a')
    texts = []
    choose(g, texts, ('YES', 'NO'), 'YES')
    scene(g, texts, [])
    require(all(mon['hp'] == mon['max'] and mon['status'] == 'None' for mon in g.st()['party']),
            'the tower nurse must finish treatment')


def save_with_menu(g):
    """Exercise Linux's real SAVE in an explicitly isolated process directory.

    --save only redirects the debug command, not the normal menu's fixed slot.
    The caller must launch the process in the copied save's own directory.
    """
    require(g.proc is not None and g.save_path.name == 'save.json'
            and Path(f'/proc/{g.proc.pid}/cwd').resolve() == g.save_path.parent.resolve(),
            'ordinary SAVE requires an isolated process working directory')
    before = json.loads(g.save_path.read_text())
    count = dict(before['game_stats']).get('GAME_STAT_SAVED_GAME', 0)
    for _ in range(120):
        state = g.st()
        menu = state.get('menu') or {}
        if not menu:
            require(state['mode'] == 'overworld', 'SAVE must start from the field')
            # The battle return may still consume the first START edge even
            # after its script releases. Observe the opened menu before use.
            g.tap('start')
            g.step(8)
            continue
        if menu.get('entry') or menu.get('locked'):
            g.step(4)
            continue
        require(menu.get('state') == 'root', 'SAVE must use the actual Start menu')
        items = menu.get('root_items') or []
        require('SAVE' in items, 'the original Start menu must allow saving here')
        g.menu_action_to('SAVE')
        g.tap('a')
        break
    else:
        raise AssertionError('the Start menu never selected SAVE')
    for _ in range(400):
        saved = json.loads(g.save_path.read_text())
        if dict(saved['game_stats']).get('GAME_STAT_SAVED_GAME', 0) > count:
            g.step(600)
            require(g.st()['mode'] == 'overworld', 'the real save result must return to the field')
            return saved
        g.tap('a')
    raise AssertionError('the ordinary SAVE did not write the private slot')


def ascend(g, floor):
    require(g.pos()[0] == LOBBY and 1 <= floor <= 8, 'ascend from the actual lobby')
    p.enter_warp(g, (9, 2), 'up', expect_map='TrainerTower_1F')
    for previous in range(1, floor):
        p.enter_warp(g, (15, 6), 'up', expect_map=f'TrainerTower_{previous + 1}F')


def return_to_lobby(g):
    name = g.pos()[0]
    require(name.startswith('TrainerTower_') and name.endswith('F'), 'descend from an actual floor')
    floor = int(name.removeprefix('TrainerTower_').removesuffix('F'))
    before = g.st()['tower']['floors_cleared']
    battles = g.battles
    for current in range(floor, 0, -1):
        target = LOBBY if current == 1 else f'TrainerTower_{current - 1}F'
        p.enter_warp(g, (4, 6), 'up', expect_map=target)
    require(g.battles == battles and g.st()['tower']['floors_cleared'] == before,
            'cleared floors must stay cleared during the return to the nurse')


def growth(save):
    return {(mon['ot_id'], mon['personality'], mon['species']):
            (mon['level'], mon['exp'], mon['evs']) for mon in save['party']}


def check_battle_inventory(before, after):
    require(before['money'] == after['money'], 'Tower battles must not award or deduct money')
    require(growth(before) == growth(after), 'Tower battles must not award EXP or EVs')
    old, new = dict(before['bag']['slots']), dict(after['bag']['slots'])
    for item in old.keys() | new.keys():
        if item in MEDICINES:
            require(new.get(item, 0) <= old.get(item, 0), f'battle invented medicine: {item}')
        else:
            require(old.get(item, 0) == new.get(item, 0), f'battle changed an unused item: {item}')


def original_floor(mode, floor):
    require(0 <= mode < 4 and 1 <= floor <= 8, 'select an original challenge floor')
    if mode == 3:
        return MIXED_FLOORS[floor - 1]
    return MODES[mode], (SINGLE_OPPONENTS, DOUBLE_OPPONENTS, KNOCKOUT_OPPONENTS)[mode][floor - 1]


def challenge_floor(g, floor, *, reserve_items=0):
    require(g.pos()[0] == f'TrainerTower_{floor}F', 'walk the actual staircase before battling')
    mode = g.st()['tower']['mode']
    kind, expected = original_floor(mode, floor)
    require(g.st()['tower']['floors_cleared'] == floor - 1, 'challenge floors must advance in order')
    before = island.saved(g)
    level = max(mon['level'] for mon in before['party'] if not mon['is_egg'])
    foes = []
    trainers = []

    def battle(game, **unused):
        def observe(state):
            enemy = state.get('battle') or {}
            doubles = state.get('dbattle')
            require(not enemy or kind != 'DOUBLE', 'a DOUBLE floor must use the doubles battle engine')
            require(not doubles or kind == 'DOUBLE', 'a single opponent must use the singles engine')
            require(enemy.get('oak_page') is None, 'Tower battles must not show the OAK tutorial')
            trainer = (doubles or enemy).get('trainer')
            if trainer and trainer not in trainers:
                trainers.append(trainer)
            live = (doubles['foes'] if doubles else
                    [{'sp': enemy['foe'], 'lv': enemy['foe_lv']}] if enemy.get('foe') else [])
            for mon in live:
                require(mon['lv'] == level, 'the opponent must scale to the actual party maximum')
                if mon['sp'] not in foes:
                    foes.append(mon['sp'])
                    print(f'TOWER {MODES[mode]} {floor}: {mon["sp"]} Lv{level}', flush=True)
        # The ordinary party learns STRENGTH for Chansey/Blissey's low Defense;
        # attacking Blissey's Light Screen with Psychic wastes the lead's PP.
        style = lambda foe: 'physical' if foe in ('CHANSEY', 'BLISSEY') else None
        p.road_battle(game, item=p.road_item(game, reserve=reserve_items), floor=.6, revive=True,
                      follow_lead=True, cure_status=True, observe=observe,
                      style=style, recover=True, focus=('HOUNDOOM', 'ARCANINE', 'RHYDON'),
                      reserve_items=reserve_items)

    p.walk(g, 9 if kind == 'DOUBLE' else 10, 13, battle_handler=battle)
    # Reaching the coordinate may precede the trainer's approach script by a
    # callback. Keep its battle with this observer instead of scene's default
    # road driver, which could win without recording either opponent.
    for _ in range(4):
        scene(g, [], [], stop_when=lambda state: g.in_battle_chain(state))
        if not g.in_battle_chain():
            break
        battle(g)
    after = island.saved(g)
    require(g.st()['tower']['floors_cleared'] == floor, 'the original win script must clear this floor')
    require(tuple(foes) == expected, f'incorrect original opponents: {foes}')
    require(len(trainers) == (3 if kind == 'KNOCKOUT' else 1),
            f'incorrect number of original trainer encounters: {trainers}')
    check_battle_inventory(before, after)
    require(before['tower_records'] == after['tower_records']
            and before['tower_prize_modes'] == after['tower_prize_modes'],
            'floor battles cannot issue a roof prize or change records')
    return foes


def single_floor(g, floor):
    require(g.st()['tower']['mode'] == 0, 'the single route needs the SINGLE challenge')
    return challenge_floor(g, floor)


def require_full_prize_pocket(before):
    """Reject an invalid full-pocket setup before the owner can give anything."""
    mode = before['tower_challenge']['mode']
    prize = PRIZES[mode]
    require(mode not in before['tower_prize_modes']
            and not dict(before['bag']['slots']).get(prize, 0),
            'the pending prize must need a new ITEMS slot')
    catalog = {item['name']: item for item in
               json.loads((p.ROOT / 'assets/items.json').read_text())}
    occupied = sum(quantity > 0 and catalog[name]['pocket'] == 'ITEMS'
                   for name, quantity in before['bag']['slots'])
    require(occupied == 42, 'the original ITEMS pocket must actually be full')


def check_roof_prize(before, after, *, expect_full=False):
    """Check original receipt and time semantics, including a pending prize."""
    mode = before['tower_challenge']['mode']
    prize = PRIZES[mode]
    received = mode in before['tower_prize_modes']
    expected_bag = dict(before['bag']['slots'])
    if expect_full:
        require_full_prize_pocket(before)
        require(after['bag'] == before['bag'], 'full-pocket refusal must preserve the actual bag')
    awarded = not received and not expect_full
    expected_bag[prize] = expected_bag.get(prize, 0) + awarded
    if not expected_bag[prize]:
        del expected_bag[prize]  # a previous prize may have been sold or deposited
    require(dict(after['bag']['slots']) == expected_bag,
            'award the original challenge prize only once per mode')
    run = after['tower_challenge']
    require(run['mode'] == mode and run['floors_cleared'] == 8
            and run['spoke_to_owner'] and run['checked_final_time'],
            'the owner must finish checking the completed challenge even when the bag is full')
    require(run['received_prize'] == (received or awarded),
            'a refused prize must remain pending until actual delivery')
    best = dict(before['tower_records']).get(mode, MAX_TIME)
    require(dict(after['tower_records']).get(mode, MAX_TIME) == min(best, run['clock_frames']),
            'retain the better of the actual clear time and previous record')
    other_records = lambda save: {m: time for m, time in save['tower_records'] if m != mode}
    require(other_records(after) == other_records(before), 'preserve the other challenge records')
    require(after['tower_prize_modes'] == before['tower_prize_modes'] + ([mode] if awarded else []),
            'save this challenge prize receipt and retain previous receipts')
    require(after['money'] == before['money'] and after['party'] == before['party'],
            'the tower prize must not change money or the party')


def roof_prize(g, *, expect_full=False):
    """Visit the actual owner, or return after making room for a refused prize."""
    if g.pos()[0] == 'TrainerTower_8F':
        p.enter_warp(g, (15, 6), 'up', expect_map='TrainerTower_Roof')
    require(g.pos()[0] == 'TrainerTower_Roof', 'use the actual rooftop owner')
    p.walk(g, 9, 8)
    before = island.saved(g)
    old_run = before['tower_challenge']
    require(old_run['floors_cleared'] == 8, 'all eight floors must really be cleared')
    if expect_full:
        require_full_prize_pocket(before)
    texts = []
    g.face('up')
    g.tap('a', gap=1)
    if not old_run['spoke_to_owner']:
        scene(g, texts, [], stop_when=lambda state: (state.get('native_field_message') or {}).get('source')
              == 'TrainerTower_Roof_Text_ImOwnerBattledPerfectly')
        run = g.st()['tower']
        require(run['spoke_to_owner'] and run['received_prize'] == old_run['received_prize'],
                'arrival must stop the timer and retain any previous prize receipt')
        g.step(600)
        require(g.st()['tower']['clock_frames'] == run['clock_frames'], 'the owner must stop the timer')
    scene(g, texts, [])
    after = island.saved(g)
    check_roof_prize(before, after, expect_full=expect_full)
    if expect_full:
        require('the bag is full' in ' '.join(' '.join(texts).lower().split()),
                'the original full-pocket refusal message must print')
    g.step(600)
    require(g.st()['tower']['clock_frames'] == after['tower_challenge']['clock_frames'],
            'a pending or delivered prize must not resume the challenge timer')
    island.talk(g)
    repeat = island.saved(g)
    require(repeat['bag'] == after['bag'] and repeat['tower_records'] == after['tower_records']
            and repeat['tower_prize_modes'] == after['tower_prize_modes']
            and repeat['tower_challenge'] == after['tower_challenge']
            and repeat['party'] == after['party'] and repeat['money'] == after['money'],
            'talking again must not duplicate the prize or overwrite its record')
    return texts


def single_challenge(g, checkpoint):
    prepare_party(g)
    reach_lobby(g)
    decline_choices(g)
    stock_medicine(g)
    begin(g)
    checkpoint('tower_single_admitted')
    finish_challenge(g, checkpoint)


def finish_challenge(g, checkpoint, *, expect_full=False):
    """Walk the remaining floors of an admitted challenge from the lobby."""
    require(g.pos()[0] == LOBBY, 'resume the remaining floors from the actual lobby')
    run = g.st()['tower']
    require(run and run['floors_cleared'] < 8 and not run['has_lost'] and not run['spoke_to_owner'],
            'an active challenge with remaining floors is required')
    mode_id = run['mode']
    mode_upper = MODES[mode_id]
    mode = mode_upper.lower()
    for attempt in range(4):
        cur_run = g.st()['tower']
        lost_run = False
        for floor in range(cur_run['floors_cleared'] + 1, 9):
            ascend(g, floor)
            try:
                challenge_floor(g, floor, reserve_items=int(expect_full))
            except AssertionError:
                if attempt < 3 and g.pos()[0] == LOBBY:
                    print(f'  [Tower] {mode_upper} floor {floor} lost (attempt {attempt + 1}); re-entering from lobby', flush=True)
                    finish_loss_return(g, [])
                    if not expect_full:
                        from trainer_tower_preparation import fund_medicine
                        fund_medicine(g)
                        stock_medicine(g)
                    begin(g, mode_upper)
                    lost_run = True
                    break
                raise
            checkpoint(f'tower_{mode}_floor{floor}')
            if floor < 8:
                return_to_lobby(g)
                heal(g)
                if not expect_full:
                    from trainer_tower_preparation import fund_medicine
                    fund_medicine(g)
                    stock_medicine(g)
        if not lost_run:
            break
    roof_prize(g, expect_full=expect_full)
    checkpoint(f'tower_{mode}_prize_pending' if expect_full else f'tower_{mode}_complete')


def roof_to_lobby(g):
    require(g.pos()[0] == 'TrainerTower_Roof', 'take the actual rooftop elevator')
    before = island.saved(g)
    p.enter_warp(g, (13, 5), 'up', expect_map='TrainerTower_Elevator')
    p.walk(g, 0, 3)
    g.face('up')
    # Walking to the console can cross the original 128-step friendship
    # counter. Preserve that real change; the ride itself must not alter it.
    at_console = island.saved(g)
    g.tap('a')
    texts = []
    choose(g, texts, ('ROOFTOP', 'B1F', 'EXIT'), 'B1F')
    # The warp completes before the lobby's OnFrame callback walks the player
    # through its counter barrier. Wait for that script, not just idle field.
    for _ in range(240):
        scene(g, texts, [])
        if g.pos() == (LOBBY, 17, 10) and not g.st().get('script') and not g.st().get('locked'):
            break
        g.step(1)
    else:
        raise AssertionError('the lobby elevator exit did not finish its native walk')
    after = island.saved(g)
    for key in ('bag', 'money', 'tower_records', 'tower_prize_modes'):
        require(after[key] == before[key], f'the elevator must preserve {key}')
    require(growth(after) == growth(before), 'the walk and elevator must preserve individuals and growth')
    require(after['party'] == at_console['party'], 'the elevator ride must preserve the party')
    return texts


def next_challenge(g, checkpoint, mode, *, expect_full=False):
    """Continue from a completed roof visit using real exit/re-entry and menus."""
    require(mode in MODES[:-1], 'choose an actual challenge')
    completed = g.st()['tower']
    require(completed and completed['floors_cleared'] == 8 and completed['received_prize']
            and completed['checked_final_time'], 'finish the previous challenge and prize first')
    roof_to_lobby(g)
    p.enter_warp(g, (9, 15), 'down', expect_map='SevenIsland_TrainerTower')
    p.enter_warp(g, (58, 7), 'up', expect_map=LOBBY)
    if mode in ('KNOCKOUT', 'MIXED'):
        from trainer_tower_preparation import fund_medicine, thunder_for_mixed
        thunder_for_mixed(g, checkpoint)
        fund_medicine(g)
    prepare_tower_moves(g)
    # Put the two real prepared partners in front through ordinary SWITCH
    # actions. party_lead swaps with slot zero; the intermediate swap keeps
    # ZAPDOS in slot one when MEWTWO returns to the front.
    if mode in ('DOUBLE', 'KNOCKOUT', 'MIXED'):
        from trainer_tower_preparation import fund_medicine
        fund_medicine(g)
        slot = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'ZAPDOS')
        if slot != 1:
            if slot:
                g.party_lead(slot)
            g.party_lead(1)
    lead = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'MEWTWO')
    if lead:
        g.party_lead(lead)
    stock_medicine(g)
    begin(g, mode)
    checkpoint(f'tower_{mode.lower()}_admitted')
    finish_challenge(g, checkpoint, expect_full=expect_full)


def prepare_tower_moves(g):
    """Use the owned HM through the native TM CASE, retaining the real mon."""
    slot, mon = next((i, mon) for i, mon in enumerate(g.st()['party']) if mon['sp'] == 'MEWTWO')
    if 'STRENGTH' not in mon['moves']:
        require('THUNDER_WAVE' in mon['moves'], 'the prepared Mewtwo must have its replaceable status move')
        g.teach_machine('HM04', slot=slot, forget=mon['moves'].index('THUNDER_WAVE'))
        require('STRENGTH' in g.st()['party'][slot]['moves'], 'the actual HM teaching must finish')


def finish_loss_return(g, texts):
    # Warp completion precedes the callback that admits the lobby's OnFrame
    # loss greeting. Idle field alone is not evidence of completed recovery.
    for _ in range(120):
        scene(g, texts, [])
        if g.pos() == (LOBBY, 9, 8) and not g.st()['tower']['has_lost']:
            return
        g.step(1)
    raise AssertionError('the loss greeting did not release the receptionist trigger')


def lose_and_reenter(g):
    """Spend real non-damaging turns; never edit HP or inject an outcome."""
    require(g.pos()[0] == LOBBY and g.st()['tower']['floors_cleared'] == 0,
            'start with a normally admitted, untouched challenge')
    before = island.saved(g)
    whiteouts = g.st()['whiteouts']
    ascend(g, 1)
    g.nav_to(10, 13, fight=False)
    texts = []
    scene(g, texts, [], stop_when=lambda state: g.in_battle_chain(state))
    replacement, fainted = {}, set()
    for _ in range(10000):
        state = g.st()
        if not g.in_battle_chain(state):
            break
        battle = state.get('battle') or {}
        for mon in battle.get('party') or []:
            if mon['hp'] == 0:
                fainted.add(tuple(mon['identity']))
        handled, _ = required_party_input(g, battle, replacement)
        if handled:
            continue
        if battle.get('phase') == 'moves':
            moves, pp = battle['moves'], battle['pp']
            move = next((i for i, name in enumerate(moves)
                         if name in ('THUNDER_WAVE', 'SMOKESCREEN', 'LEER', 'AGILITY', 'MIST')
                         and pp[i] > 0), None)
            require(move is not None, 'the defeat route needs a real remaining status move')
            g.battle_move_to(move, len(moves))
            g.tap('a')
        else:
            if battle.get('phase') == 'menu':
                g.battle_menu_to(0)
            g.tap('a')
    else:
        raise AssertionError('the actual defeat battle did not finish')
    finish_loss_return(g, texts)
    after = island.saved(g)
    require(len(fainted) == len(before['party']), 'observe every actual party faint before the lobby heal')
    require(g.pos() == (LOBBY, 9, 8), 'the loss script must return to the receptionist')
    require(g.st()['whiteouts'] == whiteouts, 'Tower loss must not use the ordinary whiteout path')
    require(all(mon['hp'] == mon['max'] and mon['status'] == 'None' for mon in g.st()['party']),
            'the original loss script must heal the whole party')
    require(dict(after['vars']).get('VAR_MAP_SCENE_TRAINER_TOWER', 0) == 0, 'loss must reopen admission')
    require(any('try again' in line.lower() for line in texts), 'the original failure greeting must print')
    require(after['bag'] == before['bag'], 'a loss must preserve the unused bag')
    check_battle_inventory(before, after)
    begin(g)
    require(g.st()['tower']['floors_cleared'] == 0 and not g.st()['tower']['has_lost'],
            're-entry must start a fresh challenge')
    return texts
