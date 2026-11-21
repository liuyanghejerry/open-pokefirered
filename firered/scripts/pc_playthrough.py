"""Controller-only storage visits for ordinary story checkpoints."""

from frlg import require


def wait_for(g, predicate, label, frames=1200):
    for _ in range(frames // 4):
        state = g.st()
        if predicate(state):
            return state
        g.step(4)
    raise AssertionError(f"PC did not reach {label}: {g.st().get('pc_storage')}")


def idle(g):
    # party_steps is the panel's position (0 hidden, 20 shown), not a count
    # of remaining animation frames. ShowParty/HideParty own that transition.
    state = wait_for(g, lambda s: not s.get('pc_enter') and not s.get('pc_exit')
                     and (s.get('pc_storage') or {}).get('task') == 'Main'
                     and not s['pc_storage'].get('steps')
                     and not s['pc_storage'].get('box_scroll'), 'idle storage')
    return state['pc_storage']


def open_storage(g, option, terminal=(11, 1)):
    """Select WITHDRAW (0), DEPOSIT (1) or MOVE POKéMON (2) at the terminal."""
    require(option in (0, 1, 2), 'choose a Pokémon storage service')
    g.nav_to(terminal[0], terminal[1] + 1)
    g.face('up')
    g.tap('a')
    for _ in range(400):
        st = g.st()
        if st.get('pc_storage'):
            idle(g)
            return
        if st.get('pc_enter') or st.get('pc_exit'):
            g.step(4)
        elif st.get('pc_msg'):
            g.tap('a')
        elif st.get('pc_select'):
            g.tap('a' if st['pc_cursor'] == 0 else 'up')
        elif st.get('pc_page') == 0:
            g.tap('a' if st['pc_cursor'] == option else 'down')
        else:
            g.tap('a')
    raise AssertionError('center PC did not open the requested storage screen')


def action(g, action_id, name):
    idle(g)
    g.tap('a')
    st = wait_for(g, lambda s: (s.get('pc_storage') or {}).get('popup') is not None,
                  'member action menu')['pc_storage']
    require(name in st['message'], f"selected the wrong individual: {st['message']}")
    require(action_id in st['popup']['rows'], f"storage action {action_id} unavailable")
    for _ in range(10):
        popup = g.st()['pc_storage']['popup']
        if popup['rows'][popup['cursor']] == action_id:
            g.tap('a')
            return
        g.tap('down')
    raise AssertionError('storage action cursor did not reach the requested row')


def deposit(g, party_slot, name, box_id):
    require(0 <= party_slot < len(g.st()['party']), 'deposit needs an existing party member')
    before = len(g.st()['party'])
    for _ in range(10):
        state = idle(g)
        require(state['area'] == 1, 'deposit must stay in the party panel')
        if state['slot'] == party_slot:
            break
        g.tap('down')
    else:
        raise AssertionError('deposit cursor did not reach the requested member')
    action(g, 1, name)
    wait_for(g, lambda s: (s.get('pc_storage') or {}).get('chooser') is not None,
             'deposit box chooser')
    for _ in range(15):
        chooser = g.st()['pc_storage']['chooser']
        if chooser['selected_box'] == box_id:
            g.tap('a')
            break
        g.tap('right')
    else:
        raise AssertionError('deposit box chooser did not reach the requested box')
    idle(g)
    require(len(g.st()['party']) == before - 1, 'the deposit did not commit')


def box_members(save, species):
    """Resolve saved individuals through physical slot maps, including holes."""
    matches = []
    for box_id, box in enumerate(save['pc_boxes']):
        # SaveState omits an empty box's map; older dense boxes omit it too.
        # Match PcBox's load contract without treating sparse rows as dense.
        positions = box.get('slot_positions', list(range(len(box['mons']))))
        require(isinstance(positions, list), 'saved box slot map is invalid')
        require(len(positions) == len(box['mons']), 'saved box slot map is incomplete')
        require(all(type(slot) is int and 0 <= slot < 30 for slot in positions)
                and len(set(positions)) == len(positions), 'saved box slot map is invalid')
        for slot, mon in zip(positions, box['mons']):
            if mon['species'] == species:
                matches.append((box_id, slot, mon))
    return matches


def box_member(save, species):
    """Resolve a unique saved individual without guessing among duplicates."""
    matches = box_members(save, species)
    require(len(matches) == 1, f"expected one boxed {species}, got {len(matches)}")
    return matches[0]


def select_box_slot(g, box_id, slot):
    if g.st()['pc'][1] != box_id:
        idle(g)
        g.tap('start')
        for _ in range(15):
            state = idle(g)
            require(state['area'] == 2, 'box changes must use the title row')
            if g.st()['pc'][1] == box_id:
                break
            g.tap('right')
        else:
            raise AssertionError('storage did not scroll to the requested box')
        g.tap('down')
    for _ in range(20):
        state = idle(g)
        require(state['area'] == 0, 'select the individual in the box grid')
        current = state['slot']
        if current == slot:
            break
        if current // 6 != slot // 6:
            g.tap('down' if current // 6 < slot // 6 else 'up')
        else:
            g.tap('right' if current % 6 < slot % 6 else 'left')
    else:
        raise AssertionError('box cursor did not reach the requested member')


def withdraw(g, box_id, slot, name):
    require(len(g.st()['party']) < 6, 'withdraw needs a free party slot')
    before = len(g.st()['party'])
    select_box_slot(g, box_id, slot)
    action(g, 2, name)
    idle(g)
    require(len(g.st()['party']) == before + 1, 'the withdrawal did not commit')


def close_storage(g):
    idle(g)
    g.tap('b')
    state = wait_for(g, lambda s: (s.get('pc_storage') or {}).get('task') == 'Exit(false, 2)',
                     'Continue BOX question')['pc_storage']
    # Native storage owns this prompt; pc_leaving belongs to the legacy page.
    if state['choice'] != 1:
        g.tap('down')
    g.tap('a')
    wait_for(g, lambda s: s.get('pc_page') == 0 and not s.get('pc_exit'), 'storage root')
    g.tap('b')
    # EventScript_PC owns the original selector after the storage service
    # returns. The legacy PcMenu projection is no longer present there.
    wait_for(g, lambda s: s.get('pc_select') is True or (
        s.get('script') == 'EventScript_PC' and s.get('mchoice') is not None),
        'PC selector')
    g.tap('b')
    wait_for(g, lambda s: s['mode'] == 'overworld' and not any(
        s.get(k) for k in ('script', 'locked', 'locked_all')), 'field return')
