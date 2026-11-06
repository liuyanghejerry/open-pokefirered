"""Visit original move tutors and drive their native party/summary lessons."""

from frlg import require
import playthrough_frlg as p
from sapphire_playthrough import cave_ladder, scene

MUSHROOM_FEES = {"TINY_MUSHROOM": 2, "BIG_MUSHROOM": 1}
MUSHROOM_CHOICES = ("2 TINYMUSHROOMS", "1 BIG MUSHROOM")


def deleter_select(g, species, move):
    """After the Deleter's initial YES, select a move and stop at final YES/NO."""
    slot = next(i for i, mon in enumerate(g.st()['party']) if mon['sp'] == species)
    moves = g.st()['party'][slot]['moves'][:]
    require(move in moves and len(moves) > 1, 'choose an existing move from a multi-move member')
    for _ in range(1600):
        state = g.st()
        host = state.get('party_choose_native')
        deleter = state.get('move_deleter_native')
        menu = state.get('menu') or {}
        if deleter:
            require(deleter['mon'] == slot, 'the Deleter must own the selected member')
            # Generic menu.locked is already false during Summary setup and
            # fade-in. Only the native selection task can accept this input.
            if (menu.get('summary_selection_task') or {}).get('input_ready'):
                require(menu.get('state') == 'summary', 'the original Summary must own selection')
                cursor = menu['summary_cursor']
                target = moves.index(move)
                g.tap('down' if cursor < target else 'up' if cursor > target else 'a', gap=1)
                if cursor == target:
                    break
            else:
                g.step(4)
        elif host:
            require(host.get('purpose') == 'Single' and not host.get('error'),
                    'use the original Deleter party chooser')
            if host.get('ready') and host.get('task') == 'Picker':
                cursor = host['slot']
                g.tap('down' if cursor < slot else 'up' if cursor > slot else 'a', gap=1)
            else:
                g.step(4)
        else:
            scene(g, [], [], stop_when=lambda s: bool(s.get('party_choose_native')
                                                      or s.get('move_deleter_native')))
            require(g.st().get('locked'), 'the original script refused the Deleter request')
    else:
        raise AssertionError('the Deleter did not select the requested move')
    # Never let scene's menu cancellation press B during Summary fade-out.
    for _ in range(800):
        if not g.st().get('move_deleter_native'):
            break
        g.step(4)
    else:
        raise AssertionError('the Deleter did not return from Summary')
    ready = lambda s: bool(((s.get('field_interaction') or {}).get('yes_no') or {}).get('input_ready'))
    scene(g, [], [], stop_when=ready)
    require(ready(g.st()), 'the original final deletion confirmation must own input')
    require(g.st()['party'][slot]['moves'] == moves, 'selection must not delete before confirmation')


def relearner_wait(g, stage):
    """Wait for a real learn_move.c input stage, acknowledging printed pages."""
    for _ in range(2400):
        host = g.st().get("move_relearner_native")
        require(host and not host.get("error"), f"native Move Reminder unavailable: {host}")
        if host.get("ready") and host.get("stage") == stage:
            return host
        printer = host.get("printer") or {}
        if printer.get("waiting_new_ab"):
            g.tap("a", gap=1)
        else:
            g.step(4)
    raise AssertionError(f"Move Reminder did not reach input stage {stage}")


def relearner_member(g, species):
    """Select an owned member after the original script opens its party picker."""
    slot = next(i for i, mon in enumerate(g.st()["party"]) if mon["sp"] == species)
    for _ in range(2400):
        state = g.st()
        if state.get("move_relearner_native"):
            return relearner_wait(g, 4)
        host = state.get("party_choose_native")
        if host:
            require(not host.get("error") and host.get("purpose") == "Relearner",
                    "use the actual Move Reminder party chooser")
            if host.get("ready") and host.get("task") == "Picker":
                cursor = host["slot"]
                g.tap("down" if cursor < slot else "up" if cursor > slot else "a", gap=1)
            else:
                g.step(4)
        else:
            scene(g, [], [], stop_when=lambda s: bool(s.get("party_choose_native")
                                                     or s.get("move_relearner_native")))
            require(g.st().get("locked"), "the original script refused this member's lesson")
    raise AssertionError("Move Reminder did not open the chosen member's move list")


def relearner_move(g, move):
    """Select the named move from the runtime's scrollable learnable list."""
    for _ in range(100):
        host = relearner_wait(g, 4)
        require(move in host["moves"], f"{move} is absent from the actual relearnable list")
        cursor = host["scroll"] + host["row"]
        target = host["moves"].index(move)
        g.tap("down" if cursor < target else "up" if cursor > target else "a", gap=1)
        if cursor == target:
            return relearner_wait(g, 9)
    raise AssertionError("Move Reminder cursor did not reach the requested move")


def finish_relearning(g, species, move, forget, *, payment=None):
    """Accept the selected lesson and replace one slot through actual Summary.

    Name the payment when both materials are available. The original script
    charges after learning; its material chooser must ignore B at that point.
    """
    initial = g.st()
    before = [mon["moves"][:] for mon in initial["party"]]
    slot = next(i for i, mon in enumerate(initial["party"]) if mon["sp"] == species)
    require(0 <= forget < len(before[slot]), "choose an existing move slot")
    mushrooms = {item: g.bag_count(item) for item in MUSHROOM_FEES}
    available = [item for item, fee in MUSHROOM_FEES.items() if mushrooms[item] >= fee]
    if payment is None and len(available) == 1:
        payment = available[0]
    require(payment in available, "choose an available original mushroom payment")
    host = relearner_wait(g, 9)
    require(host["mon"] == slot and host["moves"][host["selected"]] == move,
            "confirm the actual member and selected move before teaching")
    for _ in range(2400):
        state = g.st()
        host = state.get("move_relearner_native")
        if not host:
            break
        require(not host.get("error"), f"Move Reminder error: {host.get('error')}")
        if host.get("scene") == "Summary":
            menu = state.get("menu") or {}
            if (menu.get("summary_selection_task") or {}).get("input_ready"):
                require(menu.get("state") == "summary", "the real move Summary must own replacement")
                cursor = menu["summary_cursor"]
                g.tap("down" if cursor < forget else "up" if cursor > forget else "a", gap=1)
            else:
                g.step(4)
        elif host.get("ready") and host.get("yes_no") is not None:
            require(host["stage"] in (9, 18), "do not accept an unexpected cancellation question")
            g.tap("up" if host["yes_no"] else "a", gap=1)
        elif host.get("ready") and host.get("stage") == 33:
            g.tap("a", gap=1)
        elif (host.get("printer") or {}).get("waiting_new_ab"):
            g.tap("a", gap=1)
        else:
            g.step(4)
    else:
        raise AssertionError("Move Reminder did not return to the payment script")
    before[slot][forget] = move
    require([mon["moves"] for mon in g.st()["party"]] == before,
            "relearning must replace only the chosen member's move slot")
    texts = []
    if len(available) == 2:
        scene(g, texts, [], stop_when=lambda state: bool(state.get("mchoice")))
        state = g.st()
        menu = state.get("mchoice")
        require(menu and tuple(menu["items"]) == MUSHROOM_CHOICES and state.get("locked"),
                "the completed lesson must hand off to the original material chooser")
        require({item: g.bag_count(item) for item in mushrooms} == mushrooms,
                "no material may be charged before its selection")
        g.tap("b", gap=1)
        state = g.st()
        require(state.get("mchoice") == menu and state.get("locked"),
                "B cannot cancel payment after the move was learned")
        require({item: g.bag_count(item) for item in mushrooms} == mushrooms,
                "ignored B must not charge either material")
        target = tuple(MUSHROOM_FEES).index(payment)
        for _ in range(4):
            menu = g.st().get("mchoice")
            require(menu and tuple(menu["items"]) == MUSHROOM_CHOICES,
                    "the material chooser must keep owning selection")
            cursor = menu["cursor"]
            g.tap("down" if cursor < target else "up" if cursor > target else "a", gap=1)
            if cursor == target:
                break
        else:
            raise AssertionError("the original material chooser did not select the payment")
    scene(g, texts, [])
    final = g.st()
    require(final["mode"] == "overworld" and not final.get("locked") and not final.get("script"),
            "the original payment script must return control")
    require([mon["moves"] for mon in final["party"]] == before,
            "the payment dialogue must preserve the completed lesson")
    expected = dict(mushrooms)
    expected[payment] -= MUSHROOM_FEES[payment]
    require({item: g.bag_count(item) for item in mushrooms} == expected,
            "only the chosen original mushroom fee may be charged, exactly once")
    other_items = lambda state: sorted(row for row in state["bag"]
                                      if row.rpartition("x")[0] not in MUSHROOM_FEES)
    require(other_items(final) == other_items(initial), "relearning must preserve other bag items")
    receipt = ("handed over two TINYMUSHROOMS" if payment == "TINY_MUSHROOM"
               else "handed over one BIG MUSHROOM")
    require(any(receipt in " ".join(text.split()) for text in texts),
            "the original script must print the chosen payment receipt")
    return texts


def teach(g, species, move, forget, flag, *, direction="up"):
    """Face the tutor from the actual stand; fill a slot or replace `forget`.

    Celadon's Counter clerk is reached facing down across the north counter.
    The existing outdoor tutor routes approach from the south.
    """
    slot = next(i for i, mon in enumerate(g.st()["party"]) if mon["sp"] == species)
    before = g.st()["party"][slot]["moves"][:]
    if move in before:
        return
    require(flag not in g.st()["flags"], f"the one-use {move} tutor was already spent")
    if len(before) == 4:
        require(0 <= forget < len(before), "the lesson needs an existing move slot")
    g.face(direction)
    g.tap("a")
    for _ in range(2400):
        state = g.st()
        host = state.get("field_tutor_native")
        if (flag in state["flags"] and not host and state["mode"] == "overworld"
                and not state.get("script") and not state.get("locked")):
            break
        if host:
            # The shared native lesson owner is also used by TM/HM learning.
            if g._native_tutor_step(state, slot):
                continue
            menu = state.get("menu") or {}
            if menu.get("entry") or menu.get("locked"):
                g.step(4)
            elif menu.get("state") == "summary":
                g.menu_cursor_to("summary_cursor", forget)
                g.step(4)
                g.tap("a")
                g.step(10)
            else:
                g.step(4)
            continue
        # Both original tutor questions default to YES; subsequent A presses
        # acknowledge the ordinary script's printed pages, never inject a result.
        if state["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(4)
    else:
        raise AssertionError(f"{move} lesson did not finish: {g.st().get('field_tutor_native')}")
    expected = before[:]
    if len(expected) < 4:
        expected.append(move)
    else:
        expected[forget] = move
    require(g.st()["party"][slot]["moves"] == expected, "tutor replaced the wrong move or party member")
    require(flag in g.st()["flags"], "the original tutor's one-use flag was not set")


def vermilion_to_saffron(g):
    p.vermilion_to_route6(g, item=p.road_item(g))
    p.enter_warp(g, (12, 5), "up", expect_map="Route6_NorthEntrance", item=p.road_item(g))
    p.enter_warp(g, (4, 1), "up", expect_map="SaffronCity", item=p.road_item(g))


def thunder_wave(g, checkpoint):
    if g.pos()[0] == "SaffronCity_PokemonCenter_1F":
        p.leave_center(g)
    require(g.pos()[0] == "SaffronCity", "start the Silph tutor visit in Saffron")
    p.enter_warp(g, (33, 30), "up", expect_map="SilphCo_1F", item=p.road_item(g))
    cave_ladder(g, (31, 2), "SilphCo_2F")
    p.silph_door(g, (5, 10), "up", (5, 9), item=p.road_item(g))
    p.walk(g, 10, 5, item=p.road_item(g))
    teach(g, "MEWTWO", "THUNDER_WAVE", 2, "FLAG_TUTOR_THUNDER_WAVE")
    checkpoint("mewtwo_thunder_wave")
    cave_ladder(g, (30, 2), "SilphCo_1F")
    p.leave_map_by_warp(g, "SaffronCity", item=p.road_item(g))


def seismic_toss(g, checkpoint):
    """Take Diglett's Cave to the museum's CUT-gated back entrance and return."""
    require(g.pos()[0] in ("SaffronCity", "Route2", "PewterCity"),
            "start in Saffron or resume the cave's north exit/museum city")
    if g.pos()[0] == "SaffronCity":
        p.seeker_saffron_to_vermilion(g, item=p.road_item(g))
        p.walk(g, 39, 19, tries=1600, item=p.road_item(g))
        p.walk_to_map(g, "right", "Route11", presses=12, item=p.road_item(g))
        p.enter_warp(g, (6, 7), "up", expect_map="DiglettsCave_SouthEntrance", item=p.road_item(g))
        for tile, dest in (((6, 4), "DiglettsCave_B1F"),
                           ((3, 3), "DiglettsCave_NorthEntrance"),
                           ((4, 6), "Route2")):
            cave_ladder(g, tile, dest)
    if g.pos()[0] == "Route2":
        p.cut_tree(g, (11, 13), item=p.road_item(g))
        p.walk(g, 9, 3, tries=1600, item=p.road_item(g), elev_aware=True)
        p.walk_to_map(g, "up", "PewterCity", presses=12, item=p.road_item(g))
        p.heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F")
        p.leave_center(g)
    # Its north/south tiles are walls. Approach the east side before the
    # camera-spawned tree can be mistaken for an open route into the yard.
    p.walk(g, 31, 5, tries=1600, item=p.road_item(g))
    p.cut_tree(g, (30, 5), item=p.road_item(g))
    p.walk(g, 25, 5, tries=1600, item=p.road_item(g))
    p.enter_warp(g, (25, 4), "up", expect_map="PewterCity_Museum_1F", item=p.road_item(g))
    p.walk(g, 26, 8, item=p.road_item(g))
    teach(g, "MEWTWO", "SEISMIC_TOSS", 0, "FLAG_TUTOR_SEISMIC_TOSS")
    checkpoint("mewtwo_seismic_toss")
    museum_to_saffron(g)


def museum_to_saffron(g):
    # The adjacent event at (22,9) is plain floor; the actual arrow mat is (21,9).
    if g.pos()[0] == "PewterCity_Museum_1F":
        p.enter_warp(g, (21, 9), "down", expect_map="PewterCity", item=p.road_item(g))
        p.walk(g, 29, 5, item=p.road_item(g))
        if g.npc_at(30, 5) is not None:
            p.cut_tree(g, (30, 5), item=p.road_item(g))
    if g.pos()[0] == "PewterCity":
        p.walk(g, 21, 33, item=p.road_item(g))
        p.walk_to_map(g, "down", "Route2", presses=12, item=p.road_item(g))
    p.the_kanto_road(g, item=p.road_item(g), mark=g.whiteouts)
    vermilion_to_saffron(g)
    p.saffron_center(g, item=p.road_item(g))


def prepare_capture_moves(g, checkpoint):
    """Give the surviving tank fixed damage and paralysis through real lessons."""
    moves = next(mon["moves"] for mon in g.st()["party"] if mon["sp"] == "MEWTWO")
    if "THUNDER_WAVE" not in moves:
        thunder_wave(g, checkpoint)
    if "SEISMIC_TOSS" not in moves:
        seismic_toss(g, checkpoint)
    elif g.pos()[0] in ("PewterCity_Museum_1F", "PewterCity", "Route2"):
        museum_to_saffron(g)
    checkpoint("capture_tutors_complete")
