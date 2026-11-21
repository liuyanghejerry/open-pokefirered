#!/usr/bin/env python3
"""Early-Kanto content regression (M356) — fixed pret/pokefirered-source
expectations exercised through the live debug server with real inputs.

Modeled on open-pokered's content_regression MVP. Python stdlib only.
Every case boots a fresh headless game, uses debug warp / give_* only as
documented setup, and drives interactions with real button inputs.

  python3 scripts/content_regression.py --list
  python3 scripts/content_regression.py --output ../tmp/frlg-content
  python3 scripts/content_regression.py --only viridian-itemball-potion-once-reload --repeat 3
  python3 scripts/content_regression.py --calibrate
  python3 scripts/content_regression.py --probes        # known-gap probes (expected failures)

Output directory must not exist or must be empty (evidence is never
overwritten). Exit 1 when any selected case fails.
"""
import argparse
import hashlib
import json
import subprocess
import time
from pathlib import Path

from frlg import (
    FIELD_MOVES,
    ROOT,
    TURN_BEAT_FRAMES,
    Game,
    boot_fresh,
    new_run_dir,
    pocket_of,
    require,
)

FIXTURES = Path(__file__).resolve().parent / "oracle_fixtures"
ORACLE_COMMIT = "5fda11b"  # reference pokefirered snapshot these files were pinned from
CASES = {}
PROBES = {}


def case(name, probe=False):
    def register(fn):
        (PROBES if probe else CASES)[name] = fn
        return fn
    return register


class Session:
    """One case's game process + evidence trail."""

    def __init__(self, output):
        self.output = output
        output.mkdir(parents=True, exist_ok=False)
        self.observed = []
        self.trace_path = output / "protocol.jsonl"
        self.save = output / "play.json"
        self.g = None

    def boot(self, reload=False):
        """Fresh game (or --load continuation) with protocol tracing."""
        self.g = Game(save_path=self.save, trace=self.trace_path)
        self.g.wait("control_ready", 300)

    def observe(self, label):
        s = self.g.st()
        data = {
            "label": label,
            "state": s,
            "npcs": self.g.d.npcs(),
        }
        self.observed.append(data)
        (self.output / "observations.json").write_text(
            json.dumps(self.observed, indent=2))
        return data

    def qty(self, item):
        s = self.g.st()
        for slot in s["bag"]:
            name, _, count = slot.rpartition("x")
            if name == item:
                return int(count)
        return 0

    def stop_game(self):
        if self.g:
            self.g.close()
            self.g = None

    def reload(self):
        """Debug save + full process restart + --load continuation."""
        self.g.save()
        self.stop_game()
        self.boot(reload=True)

    def close(self):
        self.stop_game()

    def face_and_interact(self, direction):
        self.g.face(direction)
        self.g.d.press("a")
        self.g.step(4)
        return self.g.interact()

    def talk_until_menu(self, budget=90):
        """Talk to the object ahead (A) and page its boxes until its own menu
        (a party page, a list) is up — the shape the Day-Care man's deposit
        wants (`ChooseSendDaycareMon`'s overlay). Returns the last state."""
        self.g.face("up")
        self.g.d.press("a")
        self.g.step(6)
        for _ in range(budget):
            st = self.g.st()
            if st["mode"] == "dialog":
                self.g.interact()
                continue
            if st["mode"] == "menu":
                return st
            self.g.step(4)
        return self.g.st()

    def take_itemball(self, map_name, x, y, item, approach="up"):
        """Stand on the `approach` side of the item ball at (x, y), face it,
        press A, and page the pickup scene out. Since M749 that scene is the
        ROM's own (`finditem` → `Std_FindItem` → `EventScript_PickUpItem`): its
        fanfare's wait is a *delay*, so leaning on A alone is not enough — the
        loop below idles between presses. Returns the dialogue text when one
        opened (`Text_FoundOneItem` / `Text_ObtainedTheX` /
        `Text_TooBadBagFull`…), else the notice banner a hand-written scene
        would leave. `approach="down"` is for a ball on the room's own bottom
        row (Ship cabins), where there is no tile below to stand on."""
        below = approach == "up"
        self.g.cmd(cmd="warp", map=map_name, x=x, y=y + (1 if below else -1))
        self.g.step(20)
        self.g.wait("control_ready", 300)
        self.g.face("up" if below else "down")
        self.g.d.press("a")
        self.g.step(6)
        # Every box the scene shows is collected, not just the last one: the
        # no-room pair is two boxes in a row ("Obtained the X!" then "Too bad!
        # The BAG is full…").
        boxes: list[str] = []
        last = None
        for _ in range(240):
            st = self.g.st()
            if st["mode"] == "dialog":
                page = " ".join(st.get("dtext") or [])
                if page and page != last:
                    boxes.append(page)
                    last = page
                    continue
                self.g.tap("a")
            elif boxes:
                break
            else:
                self.g.step(3)
        require(self.g.st()["mode"] != "dialog", "the pickup box never closed")
        # The scene hands the field back on its own `releaseall`, one
        # `waitfanfare` (a *delay*) after the last box — a caller that walks
        # straight into the next pickup would press into a locked field and see
        # its `face` dropped (M795). Settle first.
        for _ in range(120):
            st = self.g.st()
            if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
                break
            self.g.step(4)
        return " ".join(" ".join(boxes).split()) if boxes else self.g.st().get("notice", "")


@case("ss-anne-departs-after-hm01")
def ss_anne_departure(s):
    """The S.S. ANNE's departure chain (M792): with HM01 in hand the deck's own
    `SSAnne_Exterior_OnFrame` row (`VAR_MAP_SCENE_VERMILION_CITY == 1`, the
    captain's own `setvar`) plays `fadenewbgm MUS_SURF` → `delay 50` →
    `special DoSSAnneDepartureCutscene` → `waitstate` → `removeobject
    LOCALID_SS_ANNE` → the walk back up and the warp to (23,34); the harbour's
    `VermilionCity_OnFrame` then takes the var to 3, where the pier's row answers
    `The ship set sail.` and walks the player back up instead of the ticket
    check."""
    g = s.g
    g.cmd(cmd="set_flag", name="FLAG_GOT_HM01", value=True)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_VERMILION_CITY", value=1)
    g.cmd(cmd="warp", map="SSAnne_Exterior", x=33, y=6)
    require(any(n.get("sprite") == "ss_anne" for n in g.d.npcs()),
            "the hull sprite is on the deck")
    # The cutscene's clock is ~11 s of game time (50 + 1100 + 40 frames); the
    # scene's own boxes are paged while it runs.
    for _ in range(2600):
        st = g.st()
        if st["map"] == "VermilionCity":
            break
        if st["mode"] == "dialog":
            g.interact()
        else:
            g.step(4)
    require(g.st()["map"] == "VermilionCity", f"the ship never left: {g.pos()}")
    require(not any(n.get("sprite") == "ss_anne" for n in g.d.npcs()),
            "the hull is still drawn after `removeobject LOCALID_SS_ANNE`")
    s.observe("the ship left the harbour")
    # …and the pier's row is the seagallop branch now.
    g.nav_to(22, 32, tries=600)
    g.face("down")
    g.d.press("down")
    g.step(24)
    said = ""
    for _ in range(60):
        st = g.st()
        if st["mode"] == "dialog":
            said += (st.get("dtext") or [""])[-1]
            g.interact()
            continue
        if st["mode"] == "overworld" and not st.get("locked"):
            break
        g.step(6)
    require("The ship set sail." in said,
            f"the harbour still boards? said {said!r}")
    s.observe("the pier answers the seagallop row")


@case("ss-anne-cabin-items")
def ss_anne_cabin_items(s):
    """The S.S. ANNE's cabin items (M795): the item balls the m13 leg walks
    past — 1F Room 2's TM31 (on the room's own bottom row: the approach is from
    above), 2F Room 4's X_ATTACK and the kitchen's GREAT_BALL (both from below).
    Each is the ROM's own `finditem` scene, and each sprite is gone afterwards
    (its `FLAG_HIDE_*`)."""
    g = s.g
    for map_name, x, y, item, approach in (
        ("SSAnne_1F_Room2", 5, 7, "TM31", "down"),
        ("SSAnne_2F_Room4", 2, 4, "X_ATTACK", "up"),
        ("SSAnne_Kitchen", 1, 10, "GREAT_BALL", "up"),
    ):
        said = s.take_itemball(map_name, x, y, item, approach=approach)
        require(s.qty(item) >= 1, f"{item} was not picked up: {g.st()['bag']} ({said!r})")
        require(not [n for n in g.d.npcs() if n.get("item") == item],
                f"the {item} ball is still on the ground")
        s.observe(f"{item} taken")


@case("route5-daycare-deposit-steps-withdraw")
def daycare_errand(s):
    """The Route 5 Day-Care's whole errand (M801): the man's own script — the
    ask, the "which POKéMON" line and `ChooseSendDaycareMon`'s party page (which
    opens on the lead) — then `daycare_step` walks the counter past the level-up
    threshold, and the return visit pays `100 + 100 x levels` and hands the mon
    back with the level it grew (`Route5_PokemonDayCare_EventScript_DaycareMan`,
    src/daycare.c)."""
    g = s.g
    # Two mons: the deposit's own guard wants at least one left behind.
    g.cmd(cmd="give_pokemon", species="PIDGEY", level=10)
    g.cmd(cmd="give_pokemon", species="RATTATA", level=9)
    g.cmd(cmd="warp", map="Route5_PokemonDayCare", x=4, y=5)
    g.step(20)
    g.wait("control_ready", 300)
    lead = g.st()["party"][0]
    money0 = g.st()["money"]
    levels_path = 3000
    # 1. the deposit: his boxes, then the party page's default row (the lead).
    st = s.talk_until_menu()
    require(st["mode"] == "menu", f"the party page never opened: {st['mode']}")
    # A *tap*: the page's own edge trigger ignores a button that was already
    # held when it opened.
    g.tap("a")
    g.step(8)
    for _ in range(90):
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            # The page's own confirm (it opens on the lead) and the boxes its
            # choice opens behind it.
            g.tap("a")
            g.step(8)
            continue
        if st.get("daycare"):
            break
        g.step(6)
    st = g.st()
    require(st.get("daycare"), "the deposit never landed")
    require(len(st["party"]) == 1, f"the mon left the party: {st['party']}")
    s.observe(f"{lead['sp']} deposited")
    # 2. steps: the counter the Day-Care reads.
    g.cmd(cmd="daycare_step", count=levels_path)
    st = g.st()
    require(st["daycare"]["steps"] >= levels_path,
            f"the counter did not move: {st['daycare']}")
    s.observe(f"{levels_path} steps walked")
    # 3. the return visit: his level/fee lines, then the mon back.
    for _ in range(240):
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("a")
            g.step(6)
            continue
        if not st.get("daycare") and len(st["party"]) >= 2:
            break
        g.tap("a")
        g.step(8)
    st = g.st()
    require(not st.get("daycare"), "the mon was never handed back")
    require(len(st["party"]) >= 2, f"the mon is not back: {st['party']}")
    back = [m for m in st["party"] if m["sp"] == lead["sp"]]
    require(back, f"a different mon came back: {st['party']}")
    require(back[0]["lv"] > lead["lv"],
            f"the steps' exp never landed: {back[0]} (was {lead})")
    require(st["money"] < money0, f"the fee never came out: {money0} -> {st['money']}")
    s.observe(f"withdrawn L{lead['lv']} -> L{back[0]['lv']}, money {money0} -> {st['money']}")


@case("every-ingame-trade-swaps-the-requested-mon")
def ingame_trades(s):
    """All eight in-game trades (M806). Each trader's own script runs from the
    corpus (M805 made it the authority): the ask's YES/NO, the party page and
    `EventScript_DoInGameTrade`'s scene — so each errand is the same drive with
    the trader's own answer checked: the mon the game asked for leaves, the one
    it promised arrives at the offered mon's level and its flag goes up. Two of
    them also pin the held item the trade hands over."""
    trades = [
        # map, player tile, wanted, received, held item, wandering trader
        ("Route2_House", (7, 3), "ABRA", "MR_MIME", None, None),
        ("UndergroundPath_NorthEntrance", (5, 7), "NIDORAN_M", "NIDORAN_F", "TINY_MUSHROOM", None),
        ("CeruleanCity_House3", (2, 3), "POLIWHIRL", "JYNX", "FAB_MAIL", None),
        ("CinnabarIsland_PokemonLab_Lounge", (4, 7), "RAICHU", "ELECTRODE", None, None),
        ("CinnabarIsland_PokemonLab_Lounge", (10, 6), "VENONAT", "TANGELA", "STARDUST", None),
        ("Route18_EastEntrance_2F", (5, 4), "GOLDUCK", "LICKITUNG", None, None),
        # Turner walks his gate house (`MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT`,
        # range x2 y1 — `Route11_EastEntrance_2F/events.json`), so the tile
        # below him is only the *first* guess: the drive re-finds him below.
        ("Route11_EastEntrance_2F", (7, 4), "NIDORINO", "NIDORINA", None,
         "Route11_EastEntrance_2F_EventScript_Turner"),
        ("VermilionCity_House2", (4, 5), "SPEAROW", "FARFETCHD", "STICK", None),
    ]
    for map_name, (x, y), want, get, held, rover in trades:
        g = s.g
        # The whole party is replaced per trade: the trader only offers when the
        # mon it wants is aboard, and the drive below takes the lead.
        g.cmd(cmd="give_pokemon", species=want, level=15)
        g.cmd(cmd="warp", map=map_name, x=x, y=y)
        g.step(20)
        g.wait("control_ready", 300, must=False)
        g.face("up")

        def stand_below_the_trader():
            """A wandering trader is wherever its own draws took it (the ROM
            wanders it too): stand on the tile below its live position."""
            nonlocal x, y
            if rover is None:
                return
            live = next((n for n in g.d.npcs() if n.get("script") == rover), None)
            if live and (live["x"], live["y"] + 1) != (x, y):
                x, y = live["x"], live["y"] + 1
                g.cmd(cmd="warp", map=map_name, x=x, y=y)
                g.step(10)
                g.wait("control_ready", 300, must=False)
                g.face("up")  # the warp drops the facing with the old tile

        for _ in range(400):
            st = g.st()
            if any(m["sp"] == get for m in st["party"]):
                break
            if st["mode"] == "dialog":
                if st.get("dchoice"):
                    g.d.press("a")  # the cursor opens on YES
                    g.step(10)
                    continue
                g.interact()
                continue
            if st["mode"] == "menu":
                g.tap("a")  # the party page: the mon just handed to the lead
                g.step(10)
                continue
            if st["mode"] == "overworld" and not st.get("locked"):
                stand_below_the_trader()
                g.tap("a")
                g.step(10)
                continue
            g.step(8)
        # The scene delivers the mon before the script's thanks and its
        # `setflag` — page the rest out before the assertions.
        for _ in range(200):
            st = g.st()
            if not (g.in_battle_chain(st) or st["mode"] == "dialog" or st.get("locked")
                    or st["mode"] == "menu"):
                break
            if st["mode"] == "dialog":
                g.interact()
                continue
            if st["mode"] == "menu":
                g.tap("a")
                g.step(10)
                continue
            g.step(8)
        st = g.st()
        require(any(m["sp"] == get for m in st["party"]),
                f"{map_name}: {get} never arrived (mode {st['mode']}): {st['party']}")
        require(not any(m["sp"] == want for m in st["party"]),
                f"{map_name}: the {want} stayed: {st['party']}")
        got = [m for m in st["party"] if m["sp"] == get][0]
        require(got["lv"] == 15,
                f"{map_name}: the level should carry over: {got}")
        # The script sets the ROM's own `FLAG_DID_<nickname>_TRADE` (the
        # hand-written fallback's `trade_<species>` is not the authority now).
        require(any(f.startswith("FLAG_DID_") and "TRADE" in f for f in st["flags"]),
                f"{map_name}: the trade's own flag missing: {st['flags'][-4:]}")
        # The ROM's trade mons *hold* their item (FARFETCHD@STICK and friends,
        # `assets/ingame_trades.json`), and the state publishes it now (M807).
        if held:
            require(got.get("item") == held,
                    f"{map_name}: the {held} should be held, state says {got.get('item')!r}")
        s.observe(f"{map_name}: {want} -> {get} L{got['lv']}" + (f" (+{held})" if held else ""))
        # Back to a clean slate for the next trader: the delivered mon leaves so
        # the next `want` is the only offer the page can take.
        g.cmd(cmd="reset_party")


@case("pallet-npc-dialogue-parity")
def pallet_npc(s):
    """PalletTown FatMan dialogue must match the pinned decomp text
    (PalletTown_Text_TechnologyIncredible), and flavor talk must not
    touch the bag."""
    s.g.cmd(cmd="warp", map="PalletTown", x=13, y=16)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = s.face_and_interact("down")
    require("Technology is incredible" in text, f"wrong FatMan text: {text!r}")
    require("store and recall items" in text, f"truncated text: {text!r}")
    require(s.qty("POTION") == 0, "flavor dialogue granted an item")
    s.observe("fatman dialogue")


@case("viridian-city-sign-parity")
def viridian_sign(s):
    """The city sign reads the pinned decomp text and grants nothing."""
    s.g.cmd(cmd="warp", map="ViridianCity", x=20, y=17)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = s.face_and_interact("up")
    require("The Eternally Green Paradise" in text, f"wrong sign text: {text!r}")
    require(s.g.st()["bag"] == [], "sign read changed the bag")
    s.observe("city sign")


@case("viridian-itemball-potion-once-reload")
def viridian_itemball(s, expected_qty=1):
    """Visible item ball (finditem ITEM_POTION, pinned scripts.inc):
    one pickup, object disappears, never re-appears — across immediate
    re-checks, map re-entry and a save/restart cycle."""
    s.take_itemball("ViridianCity", 17, 5, "POTION")
    s.observe("pickup")
    require(s.qty("POTION") == expected_qty,
            f"expected {expected_qty} POTION, bag {s.g.st()['bag']}")
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball still on the ground after pickup")
    # map re-entry: leave and come back
    s.g.cmd(cmd="warp", map="Route1", x=6, y=12)
    s.g.step(20)
    s.g.cmd(cmd="warp", map="ViridianCity", x=17, y=6)
    s.g.step(20)
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball returned on map re-entry")
    # full restart from the save file
    s.reload()
    require(not [n for n in s.g.d.npcs() if n.get("item") == "POTION"],
            "ball returned after save/restart")
    require(s.qty("POTION") == expected_qty, "quantity lost after restart")
    s.observe("after restart")


@case("route2-itemball-ether-stack-merge-reload")
def route2_ether(s):
    """ETHER ball (finditem ITEM_ETHER): a pre-existing stack absorbs the
    pickup (2 -> 3, no new slot), the ball disappears and stays gone
    after a save/restart cycle. The debug give_* setup is documented:
    two ETHER to form the stack, nothing else touched."""
    s.g.cmd(cmd="give_item", item="ETHER", qty=2)
    s.take_itemball("Route2", 17, 54, "ETHER")
    s.observe("merged pickup")
    require(s.qty("ETHER") == 3, f"stack merge expected 3, bag {s.g.st()['bag']}")
    require(len(s.g.st()["bag"]) == 1, "pickup opened a new slot")
    s.reload()
    require(s.qty("ETHER") == 3, "merged stack lost after restart")
    require(not [n for n in s.g.d.npcs() if n.get("item") == "ETHER"],
            "ball returned after restart")
    s.observe("after restart")


@case("full-bag-pickup-leaves-the-ball")
def full_bag_pickup(s):
    """A stack with no room leaves the ball on the ground (M744/M745):
    `Std_FindItem` (data/scripts/obtain_item.inc:104-120) sends a full pocket
    to `EventScript_NoRoomToPickUpItem` (:142-146) — "Obtained the X!" then
    "Too bad! The BAG is full…" — and clears `VAR_RESULT`, which is what the
    ball's own script reads before `removeobject VAR_LAST_TALKED`. Setup: the
    PARALYZE HEAL stack goes to `MAX_ITEM_QUANTITY` (999 = the starter's 1 +
    998), FR/LG's own ceiling (src/item.c:186-191)."""
    # `give_item` is capped at a byte a call, so the stack is walked up to the
    # ceiling in chunks.
    need = 999 - s.qty("PARALYZE_HEAL")
    while need > 0:
        chunk = min(need, 255)
        s.g.cmd(cmd="give_item", item="PARALYZE_HEAL", qty=chunk)
        need -= chunk
    s.g.step(4)
    require(s.qty("PARALYZE_HEAL") == 999, f"setup: bag {s.g.st()['bag']}")
    text = s.take_itemball("MtMoon_1F", 2, 22, "PARALYZE_HEAL")
    s.observe("no room")
    require("Too bad!" in text, f"the no-room line, got {text!r}")
    require("BAG is full" in text, f"the no-room line, got {text!r}")
    require(s.qty("PARALYZE_HEAL") == 999, "the bag changed anyway")
    require([n for n in s.g.d.npcs() if n.get("item") == "PARALYZE_HEAL"],
            "the ball left the ground with no room for it")
    # The ball is still there for a player with room: spend one and it goes.
    # (`take_item` is not a debug verb — the ball itself is what is re-checked,
    # so the failure above is the whole of this case's own claim.)
    require("Obtained the" in text,
            f"`Text_ObtainedTheX` opens the no-room pair, got {text!r}")


@case("mart-buy-potion-and-insufficient-funds")
def mart_purchase(s):
    """Viridian City Mart (pokemart ViridianCity_Mart_Items): POTION at
    the pinned decomp price 300 — A asks "How many would you like?" (the
    ceiling is `money / price`), the amount takes a YES/NO "…Okay?" and only
    then do money and the bag move; the receipt waits for A/B; under the price
    the clerk refuses outright with no state change."""
    s.g.cmd(cmd="warp", map="ViridianCity_Mart", x=2, y=4)
    # The map's ON_FRAME parcel scene runs while VAR_MAP_SCENE_VIRIDIAN_CITY_
    # MART is 0 (M717); a shopper is past it, so pin the errand's own state
    # (the documented debug setup, M717).
    s.g.cmd(cmd="set_var", name="VAR_MAP_SCENE_VIRIDIAN_CITY_MART", value=2)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    s.g.face("up")
    s.g.d.press("a")
    s.g.step(4)
    s.g.wait("shop_open", 300)
    stock = s.g.st().get("shop", {}).get("stock")
    require(stock == ["POKE_BALL", "POTION", "ANTIDOTE", "PARALYZE_HEAL"],
            f"unexpected stock: {stock}")
    # cursor sits on POKE_BALL; step down to POTION (300) and ask to buy one
    s.g.d.press("down")
    s.g.step(4)
    s.g.d.press("a")
    s.g.step(6)
    shop = s.g.st()["shop"]
    prompt = shop.get("prompt")
    require(prompt is not None, "A did not open the how-many dialogue")
    # ¥3000 / 300 = 10 is the ceiling `maxQuantity`.
    require((prompt["item"], prompt["qty"], prompt["max"], prompt["confirm"])
            == ("POTION", 1, 10, False), f"prompt: {prompt}")
    require(s.g.st()["money"] == 3000, "the dialogue moved money already")
    # down walks 1 -> 10 (below 1 wraps to the ceiling), up goes back to 1
    s.g.d.press("down")
    s.g.step(4)
    require(s.g.st()["shop"]["prompt"]["qty"] == 10,
            f"down: {s.g.st()['shop']['prompt']}")
    s.g.d.press("up")
    s.g.step(4)
    require(s.g.st()["shop"]["prompt"]["qty"] == 1, "up: back to 1")
    # A takes the amount, the YES row buys it
    s.g.d.press("a")
    s.g.step(4)
    shop = s.g.st()["shop"]
    require(shop["prompt"]["confirm"] is True, f"no confirm row: {shop}")
    require(shop["message"] == "", "the confirm step printed the receipt early")
    s.g.d.press("a")
    s.g.step(6)
    st = s.g.st()
    require(st["money"] == 3000 - 300, f"money after buy: {st['money']}")
    require(s.qty("POTION") == 1, f"bag after buy: {st['bag']}")
    require(st["shop"]["message"] == "Here you are!\nThank you!",
            f"receipt: {st['shop']['message']!r}")
    require(st["shop"]["await_ack"] is True, "the receipt does not hold the screen")
    # A dismisses the receipt and hands the list back
    s.g.d.press("a")
    s.g.step(4)
    require(s.g.st()["shop"]["await_ack"] is False, "receipt still up")
    # drain the wallet below the price; the same real input must refuse
    s.g.cmd(cmd="set_money", amount=100)
    s.g.d.press("a")
    s.g.step(6)
    st = s.g.st()
    require(st.get("shop", {}).get("message") == "You don't have enough money.",
            f"expected refusal message, got {st.get('shop', {}).get('message')!r}")
    require(st.get("shop", {}).get("prompt") is None, "refusal opened the dialogue")
    require(st["money"] == 100, "refusal changed money")
    require(s.qty("POTION") == 1, "refusal granted an item")
    # leave the shop through B (once to dismiss the clerk's line)
    s.g.d.press("a")
    s.g.step(4)
    for _ in range(6):
        s.g.d.press("b")
        s.g.step(4)
    require(s.g.st()["mode"] == "overworld", "did not exit the shop")
    s.observe("mart after buy + refusal")


def clerk_talk(s):
    """Reach the wandering Route1 clerk (WANDER_UP_AND_DOWN, range ±1) and
    A-talk to it, following its live position like the decomp NPC drive."""
    def clerk():
        return next(n for n in s.g.d.npcs()
                    if n["script"] == "Route1_EventScript_MartClerk")
    for _ in range(8):
        n = clerk()
        try:
            s.g.nav_to(n["x"] + 1, n["y"])
            s.g.face("left")
        except AssertionError:
            s.g.nav_to(n["x"], n["y"] + 1)
            s.g.face("up")
        s.g.d.press("a")
        s.g.step(6)
        st = s.g.st()
        if st["mode"] == "dialog":
            return s.g.interact()
        if st.get("notice"):
            return st["notice"]
    raise AssertionError("could not reach the wandering clerk")


@case("league-endgame-ladder")
def league_endgame(s):
    """The endgame chain, driven with real inputs (audit §1.3's outstanding
    verification): seven badges open the Viridian Gym door, beating GIOVANNI
    makes eight, the Route 22 gatehouse lets the player through to the
    league, and the LORELEI -> BRUNO -> AGATHA -> LANCE -> CHAMPION ladder
    ends in the Hall of Fame. Documented setup: a champion-grade party
    (give_pokemon) and the seven badge wins (defeat_trainer); everything
    after that is walking and battles."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100,
          moves=["PSYCHIC", "ICE_BEAM", "THUNDERBOLT", "FLAMETHROWER"])
    for tid in ("LEADER_BROCK", "LEADER_MISTY", "LEADER_LT_SURGE", "LEADER_KOGA",
                "LEADER_ERIKA", "LEADER_SABRINA", "LEADER_BLAINE"):
        g.cmd(cmd="defeat_trainer", trainer_id=tid)

    def fight(max_iters=600):
        """Mash A like `battle_loop`, but step down to the next move when the
        cursor sits on a dry one (a player would), and read out any message box
        the win leaves behind — a gym leader's hand-over is one
        (`ViridianCity_Gym_EventScript_GiveTM26` after GIOVANNI,
        ViridianCity_Gym/scripts.inc:16-30)."""
        force_a = False
        dry = 0
        for _ in range(max_iters):
            st = g.st()
            mode = st.get("mode")
            if mode in ("battle", "dbattle"):
                msg = (st.get("battle") or {}).get("msg", "")
                # The refusal message lingers after the cursor moves, so the
                # step to the next slot is followed by a forced A. The slots
                # are the ROM's 2x2 grid, so the step is a bit walk, and the
                # rotation keeps a dry slot from being picked twice.
                if "PP left" in msg and not force_a:
                    dry += 1
                    moves_n = max(1, len(st["party"][0]["moves"]))
                    g.battle_move_to(dry % moves_n)
                    force_a = True
                else:
                    g.tap("a")
                    # M1067: the battle's own intro clock wants frames as well
                    # as A taps (the champion's room's scene hands the fight
                    # over with its send-out still running, and a tap-only loop
                    # spun on the state without advancing it)
                    g.step(6)
                    force_a = False
            elif mode in ("encounter", "sight", "trainer_intro"):
                g.step(10)
            elif mode == "dialog":
                # The win's own message box (a TM hand-over, the champion's
                # record line): read it out, then look again.
                g.tap("a")
            elif mode == "evolution":
                # A level-up evolution owed by the win (M822): A takes the
                # confirm and the field comes back after the scene.
                g.tap("a")
            else:
                # A win can hand off straight to the credits roll (the
                # champion's fall sets SetWarpsToRollCredits), which is not
                # `overworld` — the battle itself is over either way, so the
                # caller takes it from here.
                if mode != "credits":
                    g.wait("control_ready", 600)
                return st
        raise AssertionError(f"battle did not finish: {json.dumps(g.st().get('battle'))}")

    def walk_into(direction, target_map, tries=8):
        """Doors are walked into: tap the direction until the map changes."""
        g.face(direction)
        for _ in range(tries):
            g.d.press(direction)
            g.step(20)
            if g.st().get("map") == target_map:
                return True
        return False

    # 1) The Viridian Gym door: locked without badges, open with seven.
    g.cmd(cmd="warp", map="ViridianCity", x=36, y=12)
    g.step(20)
    g.wait("control_ready", 300)
    require(walk_into("up", "ViridianCity_Gym"),
            f"gym door did not open: {g.st().get('map')}")
    s.observe("viridian gym door open")

    # 2) GIOVANNI -> the eighth badge.
    g.cmd(cmd="warp", map="ViridianCity_Gym", x=2, y=3)
    g.step(10)
    g.face("up")
    g.d.press("a")
    g.step(6)
    g.wait("battle", 600)
    require(g.st().get("mode") in ("battle", "dbattle"), "Giovanni battle started")
    # BATTLE_TERRAIN_LEADER (battle_bg.c:32 reads the trainer class before the
    # map scene): a gym leader's battle uses the leader screen, not the gym's.
    giova_terrain = (g.st().get("battle") or {}).get("terrain")
    require(giova_terrain == 12,
            f"Giovanni terrain {giova_terrain} (expected 12/LEADER)")
    fight()
    st = g.st()
    require(st.get("mode") == "overworld", f"Giovanni battle stuck in {st.get('mode')}")
    s.observe("Giovanni beaten")

    # 3) The Route 22 gatehouse: eight badges let the player through.
    g.cmd(cmd="warp", map="Route22_NorthEntrance", x=7, y=3)
    g.step(10)
    # The guard's BOULDER-badge checkpoint sits on the doorway tile
    # (Route22_NorthEntrance/scripts.inc:12-19 -> data/scripts/route23.inc):
    # it recognizes the badge in a message box that has to be read out before
    # the walk continues. Face north first: the warp lands the player facing
    # elsewhere, and the turning press would spend the turn beat (M994) before
    # the step it is meant to be.
    g.face("up")
    g.d.press("up")
    g.step(20)
    require(g.st().get("mode") == "dialog", "gatehouse checkpoint did not fire")
    checkpoint = g.interact()
    # The guard reads the badge out of the decomp's own `STDSTRING_*_BADGE`
    # (`src/strings.c:557`) — "BOULDERBADGE", no space (M756).
    require("BOULDERBADGE" in checkpoint, f"checkpoint text: {checkpoint!r}")
    # The recognition then plays the fanfare and parks on `waitbuttonpress`
    # **with no box up** (`data/scripts/route23.inc:109-114`) — `interact`
    # stops at the box, so press the button wait out before walking on.
    for _ in range(40):
        st = g.st()
        if not st.get("script") and not st.get("locked"):
            break
        if st.get("mode") == "dialog":
            g.tap("a")
        else:
            g.d.press("a")
            g.step(4)
    require(walk_into("up", "Route23"),
            f"league gatehouse blocked: {g.st().get('map')}")
    s.observe("league gate open")

    # 4) The ladder: Lorelei -> Bruno -> Agatha -> Lance -> Champion -> HOF.
    g.cmd(cmd="warp", map="IndigoPlateau_Exterior", x=11, y=2)
    g.step(10)
    require(walk_into("up", "PokemonLeague_LoreleisRoom"),
            f"bridge to Lorelei: {g.st().get('map')}")
    # M1065: the room's own entry scene walks the player in from the doorway
    # (`..._OnFrame` → `..._EventScript_EnterRoom` → `WalkUp5` + the entry
    # closing) — the field is the script's until it ends.
    for _ in range(80):
        st = g.st()
        if not st.get("script") and not st.get("locked"):
            break
        g.step(6)
    for room, stand, terrain, ladder in (
        # Each leader stands at (6,5) — LANCE at (6,8) — so the party tile is
        # the one directly below him, which is where the room's own entry scene
        # leaves the player anyway.
        # (stand is replaced below by the room's party tile; the tuple keeps the
        # order the case's own report reads.)
        ("PokemonLeague_LoreleisRoom", 6, 15, 0),
        ("PokemonLeague_BrunosRoom", 6, 16, 1),
        ("PokemonLeague_AgathasRoom", 6, 17, 2),
        ("PokemonLeague_LancesRoom", 9, 18, 3),
    ):
        stand = {"PokemonLeague_LoreleisRoom": (6, 6),
                 "PokemonLeague_BrunosRoom": (6, 6),
                 "PokemonLeague_AgathasRoom": (6, 6),
                 "PokemonLeague_LancesRoom": (6, 9)}[room]
        # The league's Pokémon Center sits behind the plateau: heal between
        # rooms (documented setup — the long ladder otherwise runs out of PP).
        g.cmd(cmd="heal_party")
        # M1065: each room's own entry scene (`..._OnFrame` →
        # `..._EventScript_EnterRoom`) is armed by the *next* value of
        # `VAR_MAP_SCENE_POKEMON_LEAGUE` and walks the player five tiles up from
        # the warp-in tile; the room's party tile is the tile below the leader.
        # The case teleports straight onto that tile, so it marks the room as
        # already entered first — the same documented-fixture style as the
        # `give_pokemon` at the top (the walk itself is covered by
        # `the_league_rooms_walk_the_player_in_from_data`).
        g.cmd(cmd="set_var", name="VAR_MAP_SCENE_POKEMON_LEAGUE", value=ladder + 1)
        g.cmd(cmd="warp", map=room, x=stand[0], y=stand[1])
        g.step(10)
        g.face("up")
        g.d.press("a")
        g.step(6)
        # M1066: the leader's own script is what the talk runs now
        # (`PokemonLeague_*Room_EventScript_<Leader>`): its intro box comes
        # first and the battle follows once it is paged, exactly as the
        # cartridge's own talk does. Page it out, then wait for the fight.
        for _ in range(60):
            if g.st().get("mode") in ("battle", "dbattle") or g.st().get("battle"):
                break
            if g.st().get("mode") == "dialog":
                g.tap("a")
            else:
                g.step(4)
        g.wait("battle", 900)
        require(g.st().get("mode") in ("battle", "dbattle"),
                f"no battle in {room}")
        # sMapBattleSceneMapping: each league room's battle_scene picks its
        # own background palette (lorelei/bruno/agatha/lance).
        room_terrain = (g.st().get("battle") or {}).get("terrain")
        require(room_terrain == terrain,
                f"{room} terrain {room_terrain} (expected {terrain})")
        fight()
        s.observe(f"{room} cleared")

    # 5) The Champion's room plays its own scene on entry (M1067): the room's
    # `OnFrame` walks the party in from the warp tile, shows the intro and
    # starts the fight itself (`trainerbattle_no_intro`, the team picked by
    # `VAR_STARTER_MON`) — the old hand-written story binding that stood in
    # for it is gone, so the case pages the boxes and waits for the fight
    # instead of walking into a sight line.
    g.cmd(cmd="heal_party")
    g.cmd(cmd="warp", map="PokemonLeague_ChampionsRoom", x=6, y=19)
    g.step(10)
    for _ in range(600):
        st = g.st()
        if st.get("mode") in ("battle", "dbattle"):
            break
        if st.get("mode") == "dialog":
            g.tap("a")
        else:
            g.step(4)
    require(g.st().get("mode") in ("battle", "dbattle"),
            f"champion trigger did not fire: {g.st().get('mode')}")
    # TRAINER_CLASS_CHAMPION overrides the location (battle_bg.c:36).
    chmp_terrain = (g.st().get("battle") or {}).get("terrain")
    require(chmp_terrain == 19,
            f"champion terrain {chmp_terrain} (expected 19/CHAMPION)")
    # Six mons at L57-63 against one MEWTWO: the intro's own taps cost an
    # iteration each now (M1067), so the budget is the whole fight's.
    fight(max_iters=3000)
    champ_mode = g.st().get("mode")
    require(champ_mode in ("overworld", "credits"),
            f"champion battle stuck in {champ_mode}")
    s.observe(f"Champion beaten ({champ_mode})")
    # Beating the champion rolls the credits right after the record is
    # written; the Hall of Fame room is the next stop here.
    g.cmd(cmd="skip_credits")

    # 6) Hall of Fame.
    g.cmd(cmd="warp", map="PokemonLeague_ChampionsRoom", x=6, y=3)
    g.step(10)
    require(walk_into("up", "PokemonLeague_HallOfFame"),
            f"Hall of Fame door: {g.st().get('map')}")
    s.observe("Hall of Fame")
    print("    (7 badges -> gym door -> Giovanni -> Route22 gate -> E4 ladder -> HOF)")


@case("warden-hm04-gold-teeth-chain")
def warden_hm04(s):
    """The WARDEN's HM04 exchange (pinned FuchsiaCity_WardensHouse scripts.inc
    + text.inc): his gibberish YES/NO question first; with the GOLD TEETH from
    the Safari Zone the HM04 lands in the bag and the teeth leave it, and the
    STRENGTH it teaches moves his boulder off the Rare Candy. The teeth are
    supplied with the documented give_item setup (the Safari Zone ball itself
    is covered by the item-ball cases)."""
    g = s.g
    # A party mon is needed for the bag-teach step (documented setup).
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20)
    g.cmd(cmd="warp", map="FuchsiaCity_WardensHouse", x=3, y=6)
    g.step(20)
    g.wait("control_ready", 300)

    def talk_until_choice(budget=30):
        """A on the WARDEN, paging until the YES/NO row is live."""
        for _ in range(budget):
            st = g.st()
            if st.get("dchoice_live"):
                return st
            g.d.press("a")
            g.step(4)
        raise AssertionError("the WARDEN never asked his question")

    g.face("up")
    g.d.press("a")
    g.step(6)
    st = talk_until_choice()
    text = " ".join(st.get("dtext") or [])
    require("Hif fuff hefifoo" in text, f"gibberish question: {text!r}")
    require(st.get("dchoice") == ["YES", "NO"], f"choice row: {st.get('dchoice')!r}")
    s.observe("warden question")
    g.d.press("a")  # YES
    g.step(6)
    for _ in range(10):
        if "howhee" in " ".join(g.st().get("dtext") or []):
            break
        g.d.press("a")
        g.step(4)
    require("howhee" in " ".join(g.st().get("dtext") or []),
            f"gibberish reply: {g.st().get('dtext')!r}")
    require(s.qty("HM04") == 0, "no HM04 before the teeth")

    # Hand over the teeth: HM04 in, teeth out.
    g.cmd(cmd="give_item", item="GOLD_TEETH", qty=1)
    for _ in range(16):
        if g.st().get("mode") == "overworld":
            break
        g.d.press("a")
        g.step(4)
    g.d.press("a")
    g.step(6)
    require(s.qty("HM04") == 1, f"HM04 missing, bag {g.st()['bag']}")
    require(s.qty("GOLD_TEETH") == 0, "the teeth were handed over")
    require(g.st().get("notice") == "Obtained the HM04!",
            f"notice: {g.st().get('notice')!r}")
    s.observe("HM04 received")

    # The teach -> boulder -> Rare Candy consequence needs menu-driving the
    # bag's TM tab, which this headless driver cannot do reliably yet; the
    # Rust test `warden_trades_hm04_for_the_gold_teeth` proves that half
    # end-to-end (HM04 teach, STRENGTH, boulder push, candy pickup).
    print("    (gibberish question -> GOLD TEETH -> HM04 received)")


@case("warden-house-boulder-push")
def warden_boulder_push(s):
    """园长的家 (11,6) 的石头（M1063）：队伍页用 STRENGTH（M809 那条路，徽章门是
    `FLAG_BADGE04_GET`——原作 `CursorCB_FieldMove` 的七条秘传技表里 STRENGTH 排第 4）
    之后 `FLAG_SYS_USE_STRENGTH` 起来（`EventScript_UseStrength`），一按西把石头推到
    (10,6)——原作 `TryPushBoulder` + `Task_BumpBoulder` 那一幕（玩家原地 16 帧、石头
    `MOVE_SPEED_SLOWER` 一格、灰尘 + `SE_M_STRENGTH`，`DoBoulderFinish` 落账）——
    它守着的壁龛 (11,5) 随之打开，里面的 RARE CANDY 那口球可以拿。全程真按键。"""
    g = s.g
    g.cmd(cmd="warp", map="FuchsiaCity_WardensHouse", x=12, y=6)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20,
           moves=["STRENGTH", "SCRATCH"])
    g.step(4)
    boulder = lambda: [n for n in g.d.npcs() if n["sprite"] == "pushable_boulder"]
    require(boulder() and (boulder()[0]["x"], boulder()[0]["y"]) == (11, 6),
            f"the house's own boulder: {boulder()}")

    def nook_open():
        """石头原来那一格 (11,6) 能不能走到（NPC 也算挡格）——它就是壁龛的门。"""
        blocked = {(n["x"], n["y"]) for n in g.d.npcs()}
        try:
            g.bfs(g.grid(), (12, 6), (11, 6), blocked=blocked)
            return True
        except AssertionError:
            return False

    require(not nook_open(), "the boulder still guards the nook")
    # 没徽章：队伍页留在原地，石头不动。
    g.face("left")
    pick_field_move(g, "STRENGTH")
    require(g.st()["mode"] == "menu", "the page stays up when the badge is missing")
    require((boulder()[0]["x"], boulder()[0]["y"]) == (11, 6), "no badge, no push")
    back_to_field(g)
    # 彩虹徽章：这一选就 `setflag FLAG_SYS_USE_STRENGTH` 并印那句提示。
    g.cmd(cmd="set_flag", name="FLAG_BADGE04_GET", value=True)
    g.step(4)
    g.face("left")
    pick_field_move(g, "STRENGTH")
    for _ in range(240):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        g.step(4)
    require("FLAG_SYS_USE_STRENGTH" in g.st()["flags"],
            "using STRENGTH arms the field (`EventScript_UseStrength`)")
    s.observe("STRENGTH armed")
    # 一按西：石头走一格到 (10,6)。
    g.d.drive(["left"], frames=24)
    for _ in range(300):
        if (boulder()[0]["x"], boulder()[0]["y"]) == (10, 6):
            break
        g.step(4)
    require((boulder()[0]["x"], boulder()[0]["y"]) == (10, 6),
            f"one push, one tile west: {boulder()}")
    require(nook_open(), "the nook is open now")
    s.observe("boulder pushed")
    # 壁龛里的球：站到 (11,6) 面北按 A（`finditem ITEM_RARE_CANDY`）。
    g.nav_to(11, 6, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    for _ in range(240):
        st = g.st()
        if s.qty("RARE_CANDY"):
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        g.step(4)
    require(s.qty("RARE_CANDY") == 1,
            f"the nook's own prize: {g.st()['bag']}")


@case("cinnabar-gym-quiz-door")
def cinnabar_quiz_door(s):
    """Cinnabar Gym quiz door 1 (pinned scripts.inc Quiz1 + text.inc): the
    door asks its MSGBOX_YESNO question with a live YES/NO row; answering
    right opens the doorway, which the walkability grid then shows as
    walkable through. The nine doors wall Blaine off until they are answered."""
    g = s.g
    g.cmd(cmd="warp", map="CinnabarIsland_Gym", x=24, y=23)
    g.step(20)
    g.wait("control_ready", 300)

    def door_reachable():
        """The grid the debug server reports is the live collision state, so
        the audit's BFS doubles as the door sensor."""
        try:
            g.bfs(g.grid(), (24, 23), (26, 8))
            return True
        except AssertionError:
            return False

    require(not door_reachable(), "door 1 already open on entry")

    # Walk to door 1's sign (22,10) and read it: the rules pages run first.
    g.nav_to(22, 11)
    g.face("up")
    g.d.press("a")
    g.step(6)
    text = ""
    for _ in range(30):
        st = g.st()
        text = " ".join(st.get("dtext") or [])
        if st.get("dchoice_live"):
            break
        g.d.press("a")
        g.step(4)
    require("POKéMON Quiz!" in text, f"rules text missing: {text!r}")
    st = g.st()
    page = (st.get("dtext") or [""])[st.get("dpage", 0)]
    require("CATERPIE evolves into METAPOD?" in page, f"question: {page!r}")
    require(st.get("dchoice") == ["YES", "NO"], f"choice row: {st.get('dchoice')!r}")
    require(st.get("dchoice_live") is True, "the option row must be live")
    require(st.get("dchoice_cursor") == 0, "cursor starts on YES")
    g.cmd(cmd="capture_frame", path=str(s.output / "quiz-prompt.png"))
    s.observe("quiz prompt")

    # YES is quiz 1's answer: confirm it with A and the door opens.
    g.d.press("a")
    g.step(6)
    for _ in range(6):
        st = g.st()
        if "absolutely correct" in " ".join(st.get("dtext") or []):
            break
        g.d.press("a")
        g.step(4)
    st = g.st()
    require("absolutely correct" in " ".join(st.get("dtext") or []),
            f"answer feedback: {st.get('dtext')!r}")
    require(door_reachable(), "doorway not walkable after the right answer")
    path = g.bfs(g.grid(), (24, 23), (26, 8))
    s.observe("door 1 open")
    print(f"    (quiz prompt captured; door 1 opened, {len(path)} steps in)")


@case("vermilion-gym-trash-can-puzzle")
def vermilion_trash_can_puzzle(s):
    """Vermilion Gym electric locks (pinned scripts.inc SetVermilionTrashCans
    + text.inc): two random neighbouring trash cans hide the switches, and
    the beams wall Lt. Surge off until both are read. The driver warps into
    the gym (documented setup) and then WALKS can to can — real A presses,
    gym trainers fought out — re-running the fidelity audit's reachability
    BFS after every press. A wrong can after the first resets the locks and
    re-rolls the pair, so a sweep may need several attempts."""
    g = s.g
    g.cmd(cmd="warp", map="VermilionCity_Gym", x=4, y=19)
    g.step(20)
    g.wait("control_ready", 300)

    def surge_reachable():
        """BFS from the entrance (4,19) to Lt. Surge (5,2) over the live
        walkability grid the debug server reports (bfs raises when sealed)."""
        try:
            g.bfs(g.grid(), (4, 19), (5, 2))
            return True
        except AssertionError:
            return False

    require(not surge_reachable(), "beams already open on entry")
    texts = []
    presses = 0
    for _sweep in range(6):
        for n in range(1, 16):
            # can n sits at (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5))
            x = 1 + 2 * ((n - 1) % 5)
            y = 10 + 2 * ((n - 1) // 5)
            g.nav_to(x, y + 1)
            if g.in_battle_chain():
                g.battle_loop()  # a gym trainer's sight line caught us
            g.face("up")
            g.d.press("a")
            g.step(6)
            presses += 1
            st = g.st()
            if st["mode"] == "dialog":
                texts.append(g.interact())
            elif g.in_battle_chain():
                g.battle_loop()
            if texts and "second electric lock" in texts[-1]:
                break
        else:
            continue
        break
    s.observe("after trash sweeps")
    require(any("first electric lock" in t for t in texts),
            f"never found the first lock, texts: {texts}")
    require(texts and "second electric lock" in texts[-1],
            f"never opened the second lock, texts: {texts}")
    require(surge_reachable(), "locks report open but the beams still block")
    s.observe("beams open")
    first = next(i for i, t in enumerate(texts) if "first electric lock" in t)
    require(all("second electric lock" not in t for t in texts[:first]),
            "second lock opened before the first")
    print(f"    (solved after {presses} can presses; "
          f"first lock at press {first + 1}, {len(texts)} messages)")


@case("trainer-tower-single-floor")
def trainer_tower_single_floor(s):
    """M579: the Trainer Tower's one special (`CallTrainerTowerFunc`) and its
    scripts drive the whole tower — the lobby's entry tile asks
    (`TrainerTower_Lobby_EventScript_EntryTrigger`), the mode list starts the
    challenge (`StartTrainerTowerChallenge`), the floor's approach row walks
    the trainer in and fights (`ttower_dobattle`), and the win's switch runs
    `ttower_clearedfloor`. The case drives exactly that, with a party that can
    take the floor trainer down."""
    g = s.g
    # The floor trainer's own mons are built at the player's highest level
    # (`GetPartyMaxLevel`) with their table IVs/EVs, so the party has to be
    # able to win with A-mashing (the default FIGHT + move 1 flow).
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100,
          moves=["PSYCHIC", "ICE_BEAM", "THUNDERBOLT", "RECOVER"])
    g.cmd(cmd="give_pokemon", species="ZAPDOS", level=100,
          moves=["THUNDERBOLT", "DRILL_PECK", "THUNDER_WAVE", "ROOST"])
    g.cmd(cmd="warp", map="TrainerTower_Lobby", x=9, y=8)
    g.step(20)
    g.wait("control_ready", 300)
    require(g.st()["tower"] is None, "a run already exists on entry")
    # Walk onto the counter tile (9,7): the entry trigger opens.
    # The walk pages the greeting boxes out on its own (`nav_to` does that);
    # what is left are the lists and the "get set" box — A through them all the
    # way a player would.
    g.nav_to(9, 7)
    s.observe("greeting paged")
    for _ in range(24):
        if g.st()["tower"] is not None:
            break
        g.d.press("a")
        g.step(16)
    g.step(30)
    tower = g.st()["tower"]
    require(tower is not None, "the challenge never started")
    require(tower["mode"] == 0, f"mode is {tower['mode']}, wanted SINGLE")
    require(tower["floor"] == 1, f"starts on floor {tower['floor']}")
    require(not tower["spoke_to_owner"], "the run starts unspoken")
    s.observe("challenge started")
    # Onto the floor. The stairs are the lobby's (9,2) warp (the walk above
    # covers the real route; the tower's own floor is entered directly here so
    # the case stays about the scripts, not the stairs) — the row's own tile is
    # one step west of (11,13).
    g.cmd(cmd="warp", map="TrainerTower_1F", x=11, y=13)
    g.step(20)
    g.wait("control_ready", 300)
    require(g.st()["map"] == "TrainerTower_1F", f"map is {g.st()['map']}")
    g.face("left")
    g.d.press("left")
    g.step(30)
    require(g.st().get("script") == "TrainerTower_EventScript_SingleBattleTrigger",
            f"the row did not take over: {g.st().get('script')}")
    # The approach (`Common_Movement_ExclamationMark` + `Delay48` + the walk)
    # and the intro box: mash A through both, the way a player would.
    for _ in range(40):
        if g.in_battle_chain():
            break
        g.d.press("a")
        g.step(16)
    require(g.in_battle_chain(), f"the fight never came: {g.st()['mode']}")
    s.observe("floor battle")
    # Fight it out with A (the tower's own fight, not `battle_loop`: the
    # script's own continuation runs the moment the battle resolves).
    for _ in range(600):
        if not g.in_battle_chain():
            break
        g.d.press("a")
        g.step(8)
    require(not g.in_battle_chain(), f"the fight never ended: {g.st()['mode']}")
    for _ in range(60):
        if g.st()["tower"]["floors_cleared"] == 1:
            break
        g.d.press("a")
        g.step(8)
    tower = g.st()["tower"]
    require(tower["floors_cleared"] == 1,
            f"the floor did not count: {tower}")
    require(tower["floor"] == 2, f"the run is on floor {tower['floor']}")
    require(tower["clock_frames"] > 0, "the run clock never ticked")
    s.observe("floor cleared")


@case("mt-ember-braille-slab")
def mt_ember_braille_slab(s):
    """M580: the braille slabs are signs whose scripts run through the new
    trigger channel. `Braille_Text_ABC` is the "ABC" slab on Mt Ember's ruby
    path (a bg event at (3..5, 7)); `braillemessage` prints the corpus' own
    `.braille` text, which is what the case compares byte for byte."""
    g = s.g
    g.cmd(cmd="warp", map="MtEmber_RubyPath_B4F", x=4, y=8)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")
    g.d.press("a")
    g.step(6)
    text = g.interact()
    require(text == "ABC", f"the slab's own text: {text!r}")
    s.observe("ABC slab read")
    # The slab's script is `lockall; braillemessage; waitbuttonpress;
    # releaseall; end` — the box and then a button edge end it.
    g.cmd(cmd="skip_dialogue")
    g.step(10)
    g.d.press("a")
    g.step(20)
    g.d.press("a")
    g.step(20)
    s.observe("slab box closed")


@case("pewter-nidoran-call")
def pewter_nidoran_call(s):
    """The executor runs whole object scripts (M565): the house boy's script
    opens with a `msgbox` and then `call`s a shared label that plays a cry and
    shows a second line — the port used to stop after the first box."""
    g = s.g
    g.cmd(cmd="warp", map="PewterCity_House1", x=5, y=4)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")
    g.d.press("a")
    g.step(4)
    require(g.st().get("script") == "PewterCity_House1_EventScript_LittleBoy",
            f"the executor did not take the script: {g.st().get('script')}")
    # Read the box that is *already* up, then page it out: with the executor's
    # own frame semantics (M585: a script runs until it waits) the `call`'s box
    # can open in the very frame the first one closes, so `interact`'s own
    # "one box" reading is not what pins the two lines — the state is.
    opening = " ".join(g.st().get("dtext") or [])
    require("NIDORAN, sit!" in opening, f"the opening box changed: {opening!r}")
    s.observe("first box")
    called = g.interact()
    require("Bowbow!" in called, f"the called label's line is missing: {called!r}")
    s.observe("called label's line")
    # Close that box: the script's remaining `waitmoncry` (the cry's own
    # length, M585), `call EventScript_RestorePrevTextColor`, `release` and
    # `end` then run out.
    g.cmd(cmd="skip_dialogue")
    g.step(60)
    require(g.st().get("script") is None, "the script did not finish")


@case("bike-shop-flag-branch")
def bike_shop_flag_branch(s):
    """`goto_if_set FLAG_GOT_BICYCLE` picks the youngster's second line: the
    port stores that state as the lowercase `got_bicycle` story flag, which is
    what the executor resolves the ROM's flag name against (M565).

    The youngster *wanders* (`MOVEMENT_TYPE_WANDER_AROUND`, range 1; the map
    data's home tile is (9,7)), so the drive reads its live tile out of the
    object list and stands under it — the fixed (9,8) spot only reaches it
    while the wanderer happens to be home (M686)."""
    g = s.g
    g.cmd(cmd="warp", map="CeruleanCity_BikeShop", x=9, y=8)
    g.step(20)
    g.wait("control_ready", 300)

    def talk():
        """Stand under the youngster, face it and page its line out."""
        for _ in range(8):
            npc = next((n for n in g.d.npcs()
                        if n["script"] == "CeruleanCity_BikeShop_EventScript_Youngster"),
                       None)
            require(npc is not None, "the bike shop's youngster is gone")
            want = (npc["x"], npc["y"] + 1)
            if (g.pos()[1], g.pos()[2]) != want:
                g.cmd(cmd="warp", map="CeruleanCity_BikeShop", x=want[0], y=want[1])
                g.step(20)
                g.wait("control_ready", 300)
            g.face("up")
            g.d.press("a")
            g.step(4)
            if g.st()["mode"] == "dialog":
                return g.interact()
        raise AssertionError("the youngster never answered")

    before = talk()
    require("way expensive" in before, f"the pre-flag line changed: {before!r}")
    s.observe("before the flag")
    g.cmd(cmd="set_flag", name="got_bicycle", value=True)
    after = talk()
    require("BIKE is really cool" in after,
            f"the flag branch did not fire: {after!r}")
    s.observe("after the flag")


@case("credits-cutscene")
def credits_cutscene(s):
    """The ending chain runs end to end (M564): beating the champion warps
    the player to the League door (`SetWarpsToRollCredits`, hall_of_fame.c:
    699-707), the rival and Oak walk out and away, the player is pushed out
    of the doorway and runs off six tiles — and only then do the credits
    start (`special DoCredits`). Skipping the roll returns to the field."""
    g = s.g
    # A party that can actually take the champion down (his mons are ~lv60).
    for species in ("CHARIZARD", "BLASTOISE", "VENUSAUR"):
        g.cmd(cmd="give_pokemon", species=species, level=100,
              moves=["FLAMETHROWER", "SURF", "RAZOR_LEAF", "BODY_SLAM"])
    # The room's own scene (M1067) walks the party in from its warp tile and
    # starts the fight after the intro box — page it until the battle opens.
    g.cmd(cmd="warp", map="PokemonLeague_ChampionsRoom", x=6, y=19)
    g.step(20)
    for _ in range(600):
        if g.st()["mode"] in ("battle", "dbattle"):
            break
        if g.st()["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(4)
    g.wait("battle", 900)
    s.observe("champion battle")
    # The fight itself: A taps with the frames the intro's own clock needs
    # (M1067's note in `league-endgame-ladder`).
    for _ in range(4000):
        if g.st()["mode"] not in ("battle", "dbattle"):
            break
        g.tap("a")
        g.step(6)
    require(g.st()["mode"] not in ("battle", "dbattle"),
            f"the champion battle never finished: {g.st().get('battle')}")
    s.observe("champion beaten")
    # The win's own scene (M1067): the room's script pages its post-battle box,
    # OAK walks in, the party is warped into the Hall of Fame and *its* scene
    # writes the record and hands over to the plateau's roll — so the boxes are
    # paged out here and the roll is what ends the loop.
    for _ in range(9000):
        st = g.st()
        if st["mode"] == "credits":
            break
        if st["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(6)
    require(g.st()["mode"] == "credits",
            f"the credits never started: {g.st()['mode']}")
    state = g.st()
    require(state["map"] == "IndigoPlateau_Exterior",
            f"credits rolled on {state['map']}")
    require((state["x"], state["y"]) == (11, 14),
            f"the player did not run off the plateau: {(state['x'], state['y'])}")
    s.observe("credits rolling")
    # Skipping the roll hands the field back.
    g.cmd(cmd="skip_credits")
    g.wait("control_ready", 300)
    require(g.st()["mode"] == "overworld", "the field did not come back")
    require(g.st()["map"] == "IndigoPlateau_Exterior", "still at the plateau")
    s.observe("back on the field")


@case("route1-ledge-hop")
def route1_ledge_hop(s):
    """Route 1's ledge row (y=5, `MB_JUMP_SOUTH` 0x3B — 61 tiles on this map,
    962 nationwide): a held Down from (2,4) hops the two tiles to (2,6) and
    the stat counts it (`ledges` in the debug state). The ledge is one-way:
    the same column walking north is a wall."""
    g = s.g
    g.cmd(cmd="warp", map="Route1", x=2, y=4)
    g.step(20)
    g.wait("control_ready", 300)
    require(g.st().get("ledges") == 0, f"fresh save already hopped: {g.st().get('ledges')}")
    # One press starts the hop; the arc itself is 32 frames of no input
    # (the driver eats one queued button per *press* frame, so a single
    # press is what "hold the direction" means here).
    g.d.drive(["down"], frames=1)
    g.step(32)
    require(g.pos() == ("Route1", 2, 6),
            f"ledge hop landed at {g.pos()} (expected Route1 (2,6))")
    require(g.st().get("ledges") == 1, f"hop not counted: {g.st().get('ledges')}")
    s.observe("hopped the ledge")
    # One-way: pressing back up walks into the ledge and stays put.
    g.d.drive(["up"], frames=1)
    g.step(20)
    require(g.pos() == ("Route1", 2, 6),
            f"the ledge was climbed back: {g.pos()}")
    require(g.st().get("ledges") == 1, "an impossible hop was counted")
    s.observe("one-way")


@case("route1-clerk-sample-potion")
def route1_clerk(s):
    """Fixed-source Route1_EventScript_MartClerk: the sample POTION once
    per save (FLAG_GOT_POTION_ON_ROUTE_1) — pitch + grant on the first
    talk, Text_ComeSeeUsIfYouNeedPokeBalls on repeats, no duplicate after
    a save/restart cycle. (Fixed in M357; was a --probes gap probe.)"""
    s.g.cmd(cmd="warp", map="Route1", x=6, y=31)
    s.g.step(20)
    s.g.wait("control_ready", 300)
    text = clerk_talk(s)
    require("give you a sample" in text, f"pitch text changed: {text!r}")
    s.observe("sample granted")
    require(s.qty("POTION") == 1, f"sample missing, bag {s.g.st()['bag']}")
    require(s.g.st().get("notice") == "Obtained the POTION!",
            f"notice: {s.g.st().get('notice')!r}")
    text = clerk_talk(s)
    require("POKé BALLS" in text, f"repeat text: {text!r}")
    require(s.qty("POTION") == 1, "sample duplicated on repeat")
    s.reload()
    text = clerk_talk(s)
    require("POKé BALLS" in text, f"post-restart text: {text!r}")
    require(s.qty("POTION") == 1, "sample duplicated after restart")
    s.observe("after restart")


@case("route14-twins-double-battle")
def route14_twins(s):
    """Route 14's TWINS KIRI & JAN: their object script uses
    `trainerbattle_double` (data/scripts/trainers.inc:1178), the form
    extract_dialogues used to drop, so the pair had no trainer_id and never
    fought. Walking into their sight line with two healthy mons must start
    the DOUBLE engine (mode dbattle, not a trainer battle singled out)."""
    g = s.g
    # The twins field lv29 starters (trainers.json), so the pair needs a
    # party that can actually take them down for the defeat to record.
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=48, moves=["EMBER"])
    g.cmd(cmd="give_pokemon", species="SQUIRTLE", level=48, moves=["WATER_GUN"])
    g.cmd(cmd="warp", map="Route14", x=13, y=53)
    g.step(20)
    g.wait("control_ready", 300)
    for _ in range(8):
        g.face("up")
        g.d.press("up")
        g.step(20)
        if g.st()["mode"] in ("battle", "dbattle", "sight", "encounter", "trainer_intro"):
            break
    require(g.st()["mode"] in ("battle", "dbattle", "sight", "encounter", "trainer_intro"),
            f"the twins never noticed us: {g.st()['mode']}")
    g.wait("battle", 900)
    require(g.st()["mode"] == "dbattle",
            f"twins battle ran as {g.st()['mode']} (expected dbattle)")
    s.observe("twins double battle")
    g.battle_loop()
    require(g.st()["mode"] == "overworld",
            f"twins battle stuck in {g.st()['mode']}")
    s.observe("twins beaten")
    # Both halves of the couple share the trainer id: beating the pair must
    # retire them (the second object no longer starts a battle).
    g.cmd(cmd="warp", map="Route14", x=13, y=53)
    g.step(20)
    g.face("up")
    g.d.press("up")
    g.step(40)
    require(g.st()["mode"] not in ("battle", "dbattle", "sight", "encounter", "trainer_intro"),
            f"the twins re-challenged: {g.st()['mode']}")


@case("game-corner-prize-counters")
def game_corner_prizes(s):
    """The Celadon Game Corner prize room's three counters (the PrizeRoom
    script's `…_EventScript_PrizeClerkMons` / `…TMs` / `…Items`): every clerk
    wants the COIN CASE, opens his own multichoice (five prizes + NO THANKS,
    each row a `{CLEAR_TO}` label with its small-font price), one YES/NO
    confirms, `checkcoins` refuses politely and the handover takes the coins."""
    g = s.g

    def dtext():
        return " ".join(" ".join(g.st().get("dtext") or []).split())

    def tap_until(pred, what, taps=12):
        for _ in range(taps):
            if pred():
                return g.st()
            g.tap("a")
            g.step(6)
        raise AssertionError(f"never reached: {what}")

    def stage():
        return (g.st().get("prize") or {}).get("stage")

    g.cmd(cmd="set_name", who="player", value="RED")
    g.cmd(cmd="warp", map="CeladonCity_GameCorner_PrizeRoom", x=4, y=3)
    g.step(20)
    g.wait("control_ready", 300)
    # Without the COIN CASE the monsters clerk turns the player away
    # (`goto_if_unset FLAG_GOT_COIN_CASE, …_NeedCoinCase`).
    g.face("up")
    g.d.press("a")
    g.step(8)
    require(g.st().get("prize") is None,
            f"a counter opened without the CASE: {g.st().get('prize')}")
    require("COIN CASE" in dtext(), f"no COIN CASE line: {dtext()!r}")
    g.interact()
    g.cmd(cmd="give_item", item="COIN_CASE", qty=1)
    g.cmd(cmd="set_coins", amount=6000)
    g.step(4)
    # The monsters counter: the greeting hands over to the list.
    g.d.press("a")
    g.step(8)
    prize = g.st().get("prize")
    require(prize is not None, "the monsters counter did not open")
    require(prize["kind"] == "mons", f"kind: {prize['kind']}")
    require(prize["stage"] == "greeting", f"stage: {prize['stage']}")
    require("We exchange your COINS" in dtext(), f"greeting: {dtext()!r}")
    tap_until(lambda: stage() == "choose", "the monsters list")
    require("Which prize would you like?" in dtext(), f"list line: {dtext()!r}")
    rows = [(r["key"], r["coins"]) for r in g.st()["prize"]["rows"]]
    require(rows == [("ABRA", 180), ("CLEFAIRY", 500), ("DRATINI", 2800),
                     ("SCYTHER", 5500), ("PORYGON", 9999)], f"rows: {rows}")
    # Six rows: the five prizes and NO THANKS.
    for _ in range(6):
        g.d.press("down")
        g.step(4)
    require(g.st()["prize"]["cursor"] == 5,
            f"cursor: {g.st()['prize']['cursor']}")
    for _ in range(4):
        g.d.press("up")
        g.step(4)
    require(g.st()["prize"]["cursor"] == 1, "the cursor did not walk back")
    g.d.press("up")
    g.step(4)
    # A on ABRA asks "So, you want the ABRA?"; YES pays its 180 coins.
    coins = g.st()["coins"]
    party = len(g.st()["party"])
    g.tap("a")
    tap_until(lambda: stage() == "confirm", "the ABRA confirm row")
    require("you want the ABRA" in dtext(), f"confirm: {dtext()!r}")
    tap_until(lambda: stage() == "result", "the ABRA handover")
    st = g.st()
    require(st["coins"] == coins - 180, f"coins: {st['coins']}")
    require(len(st["party"]) == party + 1, "ABRA did not join the party")
    last = st["party"][-1]
    require((last["sp"], last["lv"]) == ("ABRA", 9),
            f"ABRA should arrive at level 9: {last}")
    require("RED obtained the ABRA!" in dtext(), f"handover: {dtext()!r}")
    g.interact()
    require(g.st().get("prize") is None, "the coins box stayed up")
    # The battle-item counter: SMOKE BALL 800 for the first row.
    g.cmd(cmd="warp", map="CeladonCity_GameCorner_PrizeRoom", x=2, y=3)
    g.step(20)
    g.face("up")
    g.d.press("a")
    g.step(8)
    tap_until(lambda: stage() == "choose", "the battle-item list")
    require(g.st()["prize"]["kind"] == "items", f"kind: {g.st()['prize']['kind']}")
    rows = [(r["key"], r["coins"]) for r in g.st()["prize"]["rows"]]
    require(rows == [("SMOKE_BALL", 800), ("MIRACLE_SEED", 1000), ("CHARCOAL", 1000),
                     ("MYSTIC_WATER", 1000), ("YELLOW_FLUTE", 1600)], f"rows: {rows}")
    smoke = s.qty("SMOKE_BALL")
    g.tap("a")
    tap_until(lambda: stage() == "confirm", "the SMOKE BALL confirm row")
    tap_until(lambda: stage() == "result", "the SMOKE BALL handover")
    require(s.qty("SMOKE_BALL") == smoke + 1, "SMOKE BALL not handed over")
    g.interact()
    # The TM counter: the confirm names the move ("a TM of ICE BEAM") and a
    # B-answered confirm leaves the coins alone.
    g.cmd(cmd="warp", map="CeladonCity_GameCorner_PrizeRoom", x=6, y=3)
    g.step(20)
    g.face("up")
    g.d.press("a")
    g.step(8)
    tap_until(lambda: stage() == "choose", "the TM list")
    st = g.st()
    require(st["prize"]["kind"] == "tms", f"kind: {st['prize']['kind']}")
    require(st["prize"]["rows"][0]["key"] == "TM13", f"rows: {st['prize']['rows']}")
    g.tap("a")
    tap_until(lambda: stage() == "confirm", "the TM confirm row")
    require("a TM of ICE BEAM is what you want?" in dtext(),
            f"TM confirm: {dtext()!r}")
    coins = g.st()["coins"]
    g.step(200)  # let the row finish typing onto its YES/NO
    g.tap("b")  # B on the row reads as NO
    g.step(8)
    st = g.st()
    require(st.get("prize") is None, "the exchange outlived the NO")
    require(st["coins"] == coins, f"a NO spent coins: {st['coins']}")
    require(s.qty("TM13") == 0, "a NO handed the TM over")
    s.observe("prize counters")


@case("game-corner-coin-counter")
def game_corner_coin_counter(s):
    """The Game Corner's coin counter (`…_EventScript_CoinsClerk`): the money
    box and the coin case come up, the clerk offers his own three-row
    multichoice (50 COINS ¥1,000 / 500 COINS ¥10,000 / EXIT) and the script's
    `checkcoins` / `checkmoney` gates answer; EXIT and B say goodbye."""
    g = s.g

    def st():
        return g.st()

    def dtext():
        return " ".join(" ".join(st().get("dtext") or []).split())

    def stage():
        return (st().get("coin_counter") or {}).get("stage")

    def page_greeting():
        for _ in range(10):
            if stage() == "choose":
                return
            g.tap("a")
            g.step(20)
        raise AssertionError("the greeting never handed over to the list")

    g.cmd(cmd="set_name", who="player", value="RED")
    g.cmd(cmd="set_money", amount=12000)
    g.cmd(cmd="set_coins", amount=200)
    g.cmd(cmd="give_item", item="COIN_CASE", qty=1)
    g.step(4)
    g.cmd(cmd="warp", map="CeladonCity_GameCorner", x=6, y=3)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")
    g.tap("a")
    g.step(8)
    cc = st().get("coin_counter")
    require(cc is not None, "the coin counter did not open")
    require(cc["stage"] == "greeting", f"stage: {cc['stage']}")
    require("ROCKET GAME CORNER" in dtext(), f"the welcome: {dtext()!r}")
    page_greeting()
    cc = st()["coin_counter"]
    require(cc["stage"] == "choose", f"stage: {cc['stage']}")
    require("Would you like to buy some?" in dtext(), f"the list's line: {dtext()!r}")
    require([r["label"] for r in cc["rows"]] == [" 50 COINS", "500 COINS", "EXIT"],
            f"rows: {cc['rows']}")
    require([r["tail"] for r in cc["rows"]] == ["¥1,000", "¥10,000", ""],
            f"tails: {cc['rows']}")
    # Row 1: 500 coins for ¥10,000.
    coins, money = st()["coins"], st()["money"]
    g.tap("down")
    g.step(6)
    require(st()["coin_counter"]["cursor"] == 1, "the cursor did not walk")
    g.tap("a")
    g.step(10)
    state = st()
    require(state["coins"] == coins + 500, f"coins: {state['coins']}")
    require(state["money"] == money - 10000, f"money: {state['money']}")
    require("Here are your COINS!" in dtext(), f"the receipt: {dtext()!r}")
    g.interact()
    require(st().get("coin_counter") is None, "the boxes stayed up")
    # A full case (`(MAX_COINS + 1) - 50` = 9,950) is refused outright.
    g.cmd(cmd="set_coins", amount=9990)
    g.cmd(cmd="set_money", amount=20000)
    g.step(4)
    g.tap("a")
    g.step(8)
    page_greeting()
    coins, money = st()["coins"], st()["money"]
    g.tap("a")
    g.step(10)
    require("COIN CASE is full" in dtext(), f"the full-case line: {dtext()!r}")
    require(st()["coins"] == coins and st()["money"] == money, "the refusal moved state")
    g.interact()
    # EXIT (row 2) ends the visit with the clerk's goodbye.
    g.tap("a")
    g.step(8)
    page_greeting()
    g.tap("down")
    g.step(6)
    g.tap("down")
    g.step(6)
    require(st()["coin_counter"]["cursor"] == 2, "the cursor did not reach EXIT")
    g.tap("a")
    g.step(10)
    require("Please come play sometime" in dtext(), f"the goodbye: {dtext()!r}")
    g.interact()
    require(st().get("coin_counter") is None, "EXIT left the boxes up")
    s.observe("coin counter")


@case("pewter-fatman-famechecker-page")
def pewter_fatman_famechecker_page(s):
    """The executor runs the Fat Man's script (M566): `famechecker
    FAMECHECKER_BROCK, 2` compiles to the macro's own `setvar`s plus
    `special SetFlavorTextFlagFromSpecialVars`, so his line comes from
    data/maps/PewterCity/scripts.inc and the page is recorded while the
    script runs."""
    g = s.g
    g.cmd(cmd="warp", map="PewterCity", x=21, y=29)  # the fat man at (21,28)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")
    g.d.press("a")
    g.step(4)
    st = g.st()
    require(st.get("script") == "PewterCity_EventScript_FatMan",
            f"the executor did not take the script: {st.get('script')}")
    text = g.interact()
    require("BROCK" in text, f"the script's own line changed: {text!r}")
    require("fame_BROCK_2" in st["flags"],
            f"the fame page is not recorded: {st['flags']}")
    s.observe("fat man's own line")
    g.cmd(cmd="skip_dialogue")
    g.step(30)
    require(g.st().get("script") is None, "the script did not finish")


@case("mt-moon-famechecker-page")
def mt_moon_famechecker_page(s):
    """A `famechecker` talker nobody has a hand-written line for runs through
    the executor since M566 (data/scripts/fame_checker.inc:46-52): the macro's
    own `setvar`s plus `special SetFlavorTextFlagFromSpecialVars` show the
    speaker's line and record the page the port's Fame Checker screen reads.
    Only the executor can grant it — the hand-written channel keys on labels
    it carries a row for, and this one has none."""
    g = s.g
    g.cmd(cmd="warp", map="MtMoon_1F", x=42, y=8)  # the balding man at (42,7)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")
    g.d.press("a")
    g.step(4)
    st = g.st()
    require(st.get("script") == "MtMoon_1F_EventScript_BaldingMan",
            f"the executor did not take the script: {st.get('script')}")
    text = g.interact()
    require("BROCK" in text, f"the speaker's own line changed: {text!r}")
    require("fame_BROCK_4" in st["flags"],
            f"the fame page is not recorded: {st['flags']}")
    s.observe("fame checker page")


@case("flag-driven-object-visibility")
def flag_driven_object_visibility(s):
    """Objects are on the map unless their own flag is set (M567): the map
    data's `flag` field is the rule (`TrySpawnObjectEvents`,
    src/event_object_movement.c:1792-1813). Vermilion's Oak AIDE is the live
    case — his flag is one of the reference's new-game ones, so he is absent
    until LT. SURGE falls and the gym script's `clearflag` runs."""
    g = s.g
    g.cmd(cmd="warp", map="VermilionCity", x=25, y=8)
    g.step(20)
    g.wait("control_ready", 300)
    aide = lambda: [n for n in g.d.npcs()
                    if n["script"] == "VermilionCity_EventScript_OaksAide"]
    require(not aide(), "the AIDE is off the map while his flag is up")
    # The gym's own `clearflag` (VermilionCity_Gym/scripts.inc:225).
    g.cmd(cmd="set_flag", name="FLAG_HIDE_VERMILION_CITY_OAKS_AIDE", value=False)
    g.cmd(cmd="warp", map="VermilionCity", x=25, y=8)
    g.step(20)
    g.wait("control_ready", 300)
    require(aide(), "clearing the flag puts him on the map")
    s.observe("aides' own flag")
    # …and setting it again takes him away.
    g.cmd(cmd="set_flag", name="FLAG_HIDE_VERMILION_CITY_OAKS_AIDE", value=True)
    g.cmd(cmd="warp", map="VermilionCity", x=25, y=8)
    g.step(20)
    g.wait("control_ready", 300)
    require(not aide(), "the flag keeps him away")


@case("cut-tree-grows-back-with-the-map")
def cut_tree_grows_back(s):
    """HM obstacles are `FLAG_TEMP_1x` objects (M567): cutting one sets its own
    flag, and every map load wipes the temp block
    (`ClearTempFieldEventData`, src/event_data.c:49-56) — so the tree is back
    the next visit, the way the ROM regrows them.

    Since M808 the cut itself is the ROM's own script (`EventScript_CutTree`,
    data/scripts/field_moves.inc:1-41), the shape the boulder took in M773: the
    badge gate, the party check, the YES/NO, the "… used CUT!" line, the fall
    movement and the `removeobject` are all the corpus'."""
    g = s.g
    g.cmd(cmd="warp", map="CeruleanCity", x=26, y=33)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20, moves=["CUT", "SCRATCH"])
    g.step(4)
    tree = [n for n in g.d.npcs()
            if n["sprite"] == "cut_tree" and (n["x"], n["y"]) == (26, 32)]
    require(tree, "the tree stands on Cerulean's east edge")
    # The badge gate (`goto_if_unset FLAG_BADGE02_GET → EventScript_CantCutTree`):
    # CUT in the party is not enough without BOULDERBADGE, and the tree stays.
    g.face("up")
    g.d.press("a")
    g.step(6)
    hint = g.interact()
    require("looks like it can be CUT" in hint, f"the gate's own line: {hint!r}")
    require(
        [n for n in g.d.npcs() if n["sprite"] == "cut_tree" and (n["x"], n["y"]) == (26, 32)],
        "no badge, no fall",
    )
    # With the badge the question comes up; A takes the default YES, the mon's
    # own line follows, and the fall runs on the field after that.
    g.cmd(cmd="set_flag", name="FLAG_BADGE02_GET", value=True)
    g.step(4)
    g.face("up")
    g.d.press("a")
    g.step(6)
    said = g.interact()
    require("used CUT" in said, f"the buffer commands wrote the mon: {said!r}")
    # The "show mon" beat comes first (`dofieldeffect FLDEFF_USE_CUT_ON_TREE`
    # → `Task_ShowMon_Outdoors`, M814: the toss, the streak wipe and the mon's
    # slide, ~100 frames), then the fall movement (`Movement_CutTreeDown`, 56)
    # and the script's own `removeobject`.
    g.step(260)
    require(
        not [n for n in g.d.npcs() if n["sprite"] == "cut_tree" and (n["x"], n["y"]) == (26, 32)],
        "the tree fell",
    )
    s.observe("tree cut")
    # Walk through the tile it used to hold.
    g.d.drive(["up"], frames=24)
    st = g.st()
    require((st["x"], st["y"]) == (26, 32), f"the tree still blocks: {st['x']},{st['y']}")
    # Leave and come back: the temp flag was wiped, the tree is back.
    away = "CeruleanCity_Gym"
    g.cmd(cmd="warp", map=away, x=5, y=13)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="warp", map="CeruleanCity", x=26, y=33)
    g.step(20)
    g.wait("control_ready", 300)
    tree = [n for n in g.d.npcs()
            if n["sprite"] == "cut_tree" and (n["x"], n["y"]) == (26, 32)]
    require(tree, "the tree grows back with the map (its temp flag was wiped)")
    # …and the tile blocks again.
    g.d.drive(["up"], frames=24)
    st = g.st()
    require((st["x"], st["y"]) == (26, 33), f"the regrown tree blocks: {st['x']},{st['y']}")
    s.observe("tree back")


@case("party-menu-cut-runs-the-field-move")
def party_menu_cut(s):
    """秘传技从队伍菜单用出来（M809，原作 `CursorCB_FieldMove`，
    src/party_menu.c:3905-3990）：门是**徽章**（`FLAG_BADGE01_GET + 招式下标`），
    然后 `SetUpFieldMove_Cut` 看眼前有没有树 —— 有就跑原作的
    `EventScript_FldEffCut`（`dofieldeffect` + `waitstate` + 倒下 + `removeobject`）。
    这一幕全程真按键：START → POKéMON → 那只能学 CUT 的 → 动作窗里的 CUT 行。"""
    g = s.g
    g.cmd(cmd="warp", map="CeruleanCity", x=26, y=33)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20, moves=["CUT", "SCRATCH"])
    g.step(4)
    tree = lambda: [n for n in g.d.npcs()
                    if n["sprite"] == "cut_tree" and (n["x"], n["y"]) == (26, 32)]
    require(tree(), "the tree stands on Cerulean's east edge")
    # 没徽章：队伍页留在原地，树不动（原作那行是
    # `gText_CantUseUntilNewBadge`，端口的状态不发布页面消息，所以这里看行为）。
    g.face("up")
    pick_field_move(g, "CUT")
    require(g.st()["mode"] == "menu", "the page stays up when the badge is missing")
    require(tree(), "no badge, no fall")
    back_to_field(g)
    # 有徽章（第二枚，`FLAG_BADGE01_GET + 1`）：这一选就交给原作脚本。
    g.cmd(cmd="set_flag", name="FLAG_BADGE02_GET", value=True)
    g.step(4)
    g.face("up")
    pick_field_move(g, "CUT")
    for _ in range(240):
        st = g.st()
        if st["mode"] == "overworld" and not st["script"] and not st["locked"]:
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        g.step(4)
    require(not tree(), "`EventScript_FldEffCut` → `EventScript_CutTreeDown` felled it")
    s.observe("cut from the party page")
    # 走过头顶那一格：路真的开了。
    g.d.drive(["up"], frames=24)
    st = g.st()
    require((st["x"], st["y"]) == (26, 32), f"the tree still blocks: {st['x']},{st['y']}")


@case("party-menu-teleport-goes-back-to-the-heal-spot")
def party_menu_teleport(s):
    """秘传技从队伍菜单用出来（M809/M811）：TELEPORT 先按
    `gText_ReturnToHealingSpot` 问一句、句子里带地名，YES 才回上一次的回复点
    （`FieldCallback_Teleport`，src/fldeff_teleport.c:23-28）。全程真按键：
    START → POKéMON → TELEPORT。"""
    g = s.g
    g.cmd(cmd="warp", map="Route1", x=10, y=6)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20, moves=["TELEPORT", "SCRATCH"])
    g.step(4)
    pick_field_move(g, "TELEPORT")
    st = g.st()
    require(st["mode"] == "dialog", f"the row hands over to the ask: {st['mode']}")
    page = " ".join(st.get("dtext") or [])
    require("healing spot" in page, f"the ask's own wording: {page!r}")
    require("PALLET TOWN" in page.upper(), f"and it names the place: {page!r}")
    s.observe("teleport ask")
    g.interact()  # the default cursor is YES
    for _ in range(300):
        if g.st()["map"] == "PalletTown_PlayersHouse_1F":
            break
        g.step(4)
    require(
        g.st()["map"] == "PalletTown_PlayersHouse_1F",
        f"the warp landed on the heal spot, not {g.st()['map']}",
    )


def pick_field_move(g, move, tries=60):
    """START → POKéMON → the lead's action window → the `move` row → A. The
    rows are the ROM's own (`SetPartyMonFieldSelectionActions`): SUMMARY, then
    the mon's field moves in slot order."""
    for _ in range(tries):
        st = g.st()
        menu = st.get("menu") or {}
        state = menu.get("state")
        if state is None:
            if st["mode"] == "overworld":
                g.tap("start")
                g.step(8)
                continue
            if st["mode"] == "dialog":
                g.interact()
                continue
            raise AssertionError(f"the party page never opened: {st['mode']}")
        if state == "root":
            for _ in range(8):          # pin the cursor, then POKéMON (row 1)
                g.d.press("up")
                g.step(2)
            g.d.press("down")
            g.step(2)
            g.tap("a")
            g.step(6)
            continue
        if state == "party":
            g.tap("a")                  # the mon's action window
            g.step(6)
            continue
        if state == "other":
            mon = st["party"][0]
            rows = ["SUMMARY"] + [m for m in mon["moves"] if m in FIELD_MOVES]
            want = rows.index(move)     # the case gives the mon `move`
            for _ in range(8):          # pin, then walk to the row
                g.d.press("up")
                g.step(2)
            for _ in range(want):
                g.d.press("down")
                g.step(2)
            g.tap("a")
            g.step(6)
            return
        raise AssertionError(f"unexpected menu state {state}")


def back_to_field(g, tries=40):
    """B out of whatever page is up, until the field owns the input again."""
    for _ in range(tries):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("menu") and not st["script"]:
            return st
        g.d.press("b")
        g.step(6)
    raise AssertionError(f"the field never came back: {g.st()['mode']}")


@case("party-menu-surf-carries-the-player-onto-the-water")
def party_menu_surf(s):
    """秘传技 SURF 从队伍菜单用出来（M847，原作 `SetUpFieldMove_Surf` +
    `FieldCallback_Surf`，src/party_menu.c:4061-4076 / :4056-4059）：门是
    「眼前不是急流 + `PartyHasMonWithSurf` + 眼前是能下去的水」
    （`IsPlayerFacingSurfableFishableWater`），成了就交给 `FldEff_UseSurf`。
    全程真按键：START → POKéMON → SURF。M849 起那条链整条照原作演完（页面淡出
    → 从黑淡入 → 投掷 → 放宠 → 跳上水面，`game.rs` 的 `SurfFieldEffect`），
    所以落点是等出来的、不是按下就到；上去以后 SURF 那行照原作拒绝
    （`PartyHasMonWithSurf` 在冲浪时是 FALSE）。"""
    g = s.g
    g.cmd(cmd="warp", map="PalletTown", x=7, y=16)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="SQUIRTLE", level=20, moves=["SURF", "TACKLE"])
    g.cmd(cmd="set_flag", name="FLAG_BADGE05_GET", value=True)  # 第 5 枚（下标 4）
    g.step(4)
    # 出生朝向就是南 —— 眼前 (7,17) 是华蓝海岸外的海水（elevation 3 -> 1）。
    st = g.st()
    require(st["dir"] == "down", f"the spawn faces the water: {st['dir']}")
    pick_field_move(g, "SURF")
    # `FldEff_UseSurf` 是任务链，不是瞬移：等它把玩家送到 `UseSurfEffect_1`
    # 记下的那一格（投掷 24 帧 → 放宠 → 跳 16 帧 → 落在水上），再多走两帧
    # 让 `UseSurfEffect_5` 放开场地。
    for _ in range(200):
        st = g.st()
        if st["mode"] == "overworld" and (st["x"], st["y"]) == (7, 17):
            break
        g.step(2)
    g.step(2)
    st = g.st()
    require(st["mode"] == "overworld", f"the page closed onto the water: {st['mode']}")
    require(
        (st["x"], st["y"]) == (7, 17),
        f"`UseSurfEffect_1/4`'s tile in front: {st['x']},{st['y']}",
    )
    s.observe("surfed onto the pond")
    # 已经在冲浪：那行留着页面、人不动（原作 `PARTY_MSG_ALREADY_SURFING`）。
    pick_field_move(g, "SURF")
    st = g.st()
    require(st["mode"] == "menu", f"the surfer keeps the page up: {st['mode']}")
    require((st["x"], st["y"]) == (7, 17), "and nothing moved")
    s.observe("already surfing")
    back_to_field(g)
    # 走回岸上：`CreateStopSurfingTask` 的 32 帧高弧跳（M850，落地才换回走路的图、
    # 水花销毁、旗标与歌都回去；那条由 game.rs 的单测盯着，这里量到人回到岸上）。
    # 冲浪时人朝南，按 UP 是转向：`PlayerTurnInPlace` 的 8 帧 beat（M994）会
    # **吞掉那一按**（held movement），所以照真人的按法连点几下 —— 队列里每帧
    # 消耗一个按键（奇数帧按下、偶数帧松开），beat 之后的那个 tap 才落到跳上。
    # 8 帧 beat + 32 帧高弧跳，48 帧足够。
    g.d.drive(["up"] * 12, frames=TURN_BEAT_FRAMES + 40)
    st = g.st()
    require(
        (st["x"], st["y"]) == (7, 16),
        f"the hop lands on the beach ({st['x']},{st['y']}, {g.st()['mode']})",
    )
    # 再走一格：现在走的是走路的腿，不是冲浪的那套。落地之后人朝北，按 LEFT
    # 又是转向 —— 同样连点几下把 beat 走掉（M994）。
    g.d.drive(["left"] * 12, frames=TURN_BEAT_FRAMES + 24)
    st = g.st()
    require((st["x"], st["y"]) == (6, 16), f"walking again: {st['x']},{st['y']}")
    s.observe("back on the beach")


@case("pokemon-mansion-statue-switches")
def mansion_statue_switches(s):
    """宝可梦大宅的石像开关（M1055）：四层的雕像都是 bg sign，脚本
    `PokemonMansion_EventScript_SecretSwitch`（data/scripts/pokemon_mansion.inc:
    1-21）先问「It's a secret switch! ... Press it?」，YES 之后按 `VAR_0x8004`
    点名的那一层重写一组 `setmetatile`（第四参数 = 该格的碰撞位），并把
    `FLAG_POKEMON_MANSION_SWITCH_STATE` 翻一下；每层自己的 OnLoad 在旗标立着
    时重放它那一组（`…_OnLoad` 的 `call_if_set FLAG_…SWITCH_STATE,
    …_PressSwitch_<层>`），所以状态跨楼层是同一份。这里真按键走本片存档那条
    路：3F (12,6) 按 (12,5) → B1F (24,30) 按 (24,29) → (27,6) 按 (27,5)
    → (5,6) 面向下拿走 SECRET KEY 的球。"""
    g = s.g
    # The mansion's own floor is an encounter table (GROWLITHE/VULPIX/GRIMER…
    # at L28..36): the walk between the statues fights them, so the party is a
    # pair that can take the house's residents.
    g.cmd(cmd="give_pokemon", species="CHARIZARD", level=60,
          moves=["FLAMETHROWER", "SLASH", "EARTHQUAKE", "CUT"])
    g.cmd(cmd="give_pokemon", species="BLASTOISE", level=60,
          moves=["SURF", "ICE_BEAM", "BITE", "STRENGTH"])

    def press_statue(stand, want_up, tries=240):
        """站到 `stand`、面向北按 A，把脚本的框与问句翻完，直到旗标读作
        `want_up`（YES 是问句的第一个选项）。"""
        g.nav_to(*stand, tries=60)
        g.face("up")
        for _ in range(tries):
            if flag_up() == want_up:
                break
            st = g.st()
            if st.get("dchoice_live"):
                g.d.press("a")          # 光标就在 YES 上
                g.step(10)
                continue
            if st["mode"] == "dialog":
                g.tap("a")
                continue
            if st.get("script") or st.get("locked"):
                g.step(4)
                continue
            if (st["x"], st["y"]) != stand:
                g.nav_to(*stand, tries=60)
                g.face("up")
            g.d.press("a")
            g.step(10)
        return g.st()

    def enter(map_name, x, y):
        g.cmd(cmd="warp", map=map_name, x=x, y=y)
        g.step(20)
        g.wait("control_ready", 300)

    def flag_up():
        return "FLAG_POKEMON_MANSION_SWITCH_STATE" in g.st()["flags"]

    def corridor():
        """B1F 的 12 号走廊那一格（12,10）：旗标立着才是地板。"""
        grid = g.grid()
        return grid["grid"][10][12]

    # 3F：旗标从落着开始，按一次立起来。
    enter("PokemonMansion_3F", 12, 6)
    require(not flag_up(), "the save's own switch state starts down")
    three_f = g.grid()
    require(three_f["grid"][11][17] == "#", "the 3F barrier starts up")
    st = press_statue((12, 6), True)
    require(flag_up(), f"the statue's YES turns the state up: {st['flags'][-3:]}")
    three_f = g.grid()
    require(three_f["grid"][11][17] != "#", "the 3F barrier fell")
    s.observe("the 3F statue pressed")
    # B1F：OnLoad 把旗标那一组重放上来（12 号走廊是地板、(33..35,20..21) 是墙）。
    enter("PokemonMansion_B1F", 24, 30)
    require(flag_up(), "the state rides the floors")
    require(corridor() != "#", "the 12 column is floor with the state up")
    b1f = g.grid()
    require(b1f["grid"][20][34] == "#", "…and the north-east channel is walled")
    st = press_statue((24, 30), False)
    require(not flag_up(), "the (24,29) statue takes it down")
    require(corridor() == "#", "the 12 column closed")
    s.observe("the B1F (24,29) statue pressed")
    # (27,5)：再立起来，钥匙房那条路才开。
    enter("PokemonMansion_B1F", 27, 6)
    require(not flag_up(), "still down after the reload")
    st = press_statue((27, 6), True)
    require(flag_up(), "the (27,5) statue puts it back up")
    require(corridor() != "#", "the key's own corridor is open")
    s.observe("the B1F (27,5) statue pressed")
    # 钥匙球：站在 (5,6) 面向下（球在 (5,7)，那一格本身是墙）。
    g.nav_to(5, 6, tries=80)
    g.face("down")
    for _ in range(400):
        st = g.st()
        if s.qty("SECRET_KEY") == 1:
            break
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            g.d.press("a")
            g.step(10)
            continue
        g.step(4)
    require(s.qty("SECRET_KEY") == 1, f"the SECRET KEY: {g.st()['bag'][-4:]}")
    s.observe("the SECRET KEY taken")


@case("party-menu-fly-opens-the-map")
def party_menu_fly(s):
    """FLY 从队伍菜单用出来（M847，原作 `SetUpFieldMove_Fly` +
    `gPartyMenu.exitCallback = CB2_OpenFlyMap`，src/party_menu.c:4099-4107 /
    :3969-3972）：门只有地图类型（`Overworld_MapTypeAllowsTeleportAndFly`
    的四种），成了就把页面交给飞行图；在飞行图上 B 回到队伍页
    （`CB2_ReturnToPartyMenuFromFlyMap` 的 `keepCursorPos`），A 选一个落点
    就真的飞过去（`SetFlyWarpDestination`）。"""
    g = s.g
    g.cmd(cmd="warp", map="MtMoon_1F", x=5, y=5)
    g.step(20)
    g.wait("control_ready", 300)
    g.cmd(cmd="give_pokemon", species="PIDGEY", level=20, moves=["FLY", "TACKLE"])
    g.cmd(cmd="set_flag", name="FLAG_BADGE03_GET", value=True)  # 第 3 枚（下标 2）
    g.step(4)
    # 地下（`MAP_TYPE_UNDERGROUND`）：那行拒绝，页面留着。
    pick_field_move(g, "FLY")
    st = g.st()
    require(st["mode"] == "menu", f"FLY stays refused underground: {st['mode']}")
    back_to_field(g)
    # 城镇里：页面交给飞行图。
    g.cmd(cmd="warp", map="CeruleanCity", x=10, y=10)
    g.step(20)
    g.wait("control_ready", 300)
    pick_field_move(g, "FLY")
    s.observe("the fly map is up")
    # B 退回队伍页（`CB2_ReturnToPartyMenuFromFlyMap`），再选一次落点。
    g.d.press("b")
    g.step(8)
    st = g.st()
    require(
        (st.get("menu") or {}).get("state") == "party",
        f"B comes back to the party page: {(st.get('menu') or {}).get('state')}",
    )
    g.d.press("b")
    g.step(8)
    back_to_field(g)
    pick_field_move(g, "FLY")
    # 飞行图上的方向键挪光标（原作的地区图光标），A 确认 = 真的换图。
    g.d.press("down")
    g.step(4)
    g.tap("a")
    st = g.st()
    require(
        st["map"] != "CeruleanCity",
        f"the destination really warps: still {st['map']}",
    )
    s.observe(f"flew to {st['map']}")


@case("bedroom-pc-flickers-on-and-opens-the-storage")
def bedroom_pc(s):
    """The player's bedroom PC (`PalletTown_PlayersHouse_2F_EventScript_PC`,
    M763): `special AnimatePcTurnOn` runs the five-state flicker, the boot line
    comes up, and `special BedroomPC` opens the item storage the script's
    `waitstate` waits on. B → "Continue BOX?" → NO runs the turn-off and the
    scene hands the field back."""
    g = s.g
    g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=1, y=2)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")  # the PC's bg event sits at (1,1)
    g.d.press("a")
    seen = []
    for _ in range(600):
        st = g.st()
        if st["mode"] == "pc":
            break
        if st["mode"] == "dialog":
            text = g.interact()
            if text and text not in seen:
                seen.append(text)
            continue
        g.step(2)
    st = g.st()
    require(st["mode"] == "pc", f"the storage never opened: {st['mode']} {seen}")
    require(any("booted up" in t for t in seen), f"no boot line: {seen}")
    s.observe("storage open")
    # The prompt's NO leaves: DOWN + A, then the turn-off chain runs itself.
    g.d.press("b")
    g.step(6)
    g.d.press("down")
    g.step(6)
    g.d.press("a")
    for _ in range(600):
        if g.st().get("mode") == "overworld":
            break
        g.d.press("b")  # swallowed while the screen turns off
    require(g.st()["mode"] == "overworld", f"the PC never closed: {g.st()['mode']}")
    s.observe("back on the field")


@case("school-blackboard-grid-menu")
def school_blackboard(s):
    """Viridian City's school blackboard (`multichoicegrid 7, 1,
    MULTICHOICE_TRAINER_SCHOOL_WHITEBOARD, 3, FALSE`, M762): the six status
    topics come up as a three-column grid (`mchoice`), the cursor walks it
    clamped, a topic reads out and the list returns, and B cancels."""
    g = s.g
    g.cmd(cmd="warp", map="ViridianCity_School", x=5, y=2)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")  # the blackboard's bg event at (5,1)
    g.d.press("a")
    # Page the two opening boxes by hand: the grid rides `mode == "dialog"`
    # (the question box stays up under it), so `interact` — which waits for
    # control — cannot be used once the grid is up.
    for _ in range(300):
        st = g.st()
        if st.get("mchoice"):
            break
        if st["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(2)
    mc = g.st().get("mchoice")
    require(mc is not None, "the topic grid never opened")
    require(mc["rows"] == 6, f"six topics: {mc}")
    require(mc["cursor"] == 0, f"the cursor opens on SLP: {mc}")
    s.observe("grid open")
    # The grid's own cursor: RIGHT moves a column, DOWN a row (three per row).
    g.d.press("right")
    g.step(4)
    require(g.st()["mchoice"]["cursor"] == 1, f"RIGHT: {g.st()['mchoice']}")
    g.d.press("down")
    g.step(4)
    require(g.st()["mchoice"]["cursor"] == 4, f"DOWN lands under PSN: {g.st()['mchoice']}")
    s.observe("cursor walked")
    # A on FRZ reads that topic out; the list comes back after the box.
    g.d.press("a")
    # The grid closes on the answer's own frame; the topic's box follows.
    for _ in range(120):
        if not g.st().get("mchoice"):
            break
        g.step(2)
    said = []
    for _ in range(300):
        st = g.st()
        if st.get("mchoice"):
            break
        if st["mode"] == "dialog":
            for t in st.get("dtext") or []:
                if t not in said:
                    said.append(t)
            g.tap("a")
            continue
        g.step(2)
    require(any("frozen" in t for t in said), f"the FRZ topic read out: {said}")
    s.observe("topic read")
    # B cancels (SCR_MENU_CANCEL): the script's own exit closes everything.
    g.d.press("b")
    for _ in range(300):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("mchoice"):
            break
        g.step(2)
    require(not g.st().get("mchoice"), "B closed the grid")
    s.observe("blackboard closed")


@case("berry-crush-rankings-screen")
def berry_crush_rankings(s):
    """Cerulean's Berry Crush house board (`special ShowBerryCrushRankings`,
    M764): the rankings screen takes the field (mode "berry"), A takes it down
    and the script's `waitstate` lets the scene finish."""
    g = s.g
    g.cmd(cmd="warp", map="CeruleanCity_House5", x=3, y=2)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")  # the board's bg event at (3,1)
    g.d.press("a")
    for _ in range(300):
        if g.st().get("mode") == "berry":
            break
        g.step(2)
    require(g.st().get("mode") == "berry", f"the rankings never opened: {g.st()['mode']}")
    s.observe("rankings up")
    g.d.press("a")
    for _ in range(300):
        if g.st().get("mode") == "overworld":
            break
        g.step(2)
    require(g.st()["mode"] == "overworld", f"the screen never closed: {g.st()['mode']}")
    s.observe("back on the field")


@case("fishing-old-rod-cast-and-hook")
def fishing_old_rod(s):
    """The rod is a bag action (M766): A on the water itself is nothing
    (`FieldUseFunc_Rod` is the KEY ITEMS page's USE), and the USE starts
    `Task_Fishing` — the lock, a one-second wait, a dot every 20 frames up to
    `Random() % 10 + 4`, then the bite's own coin (`Random() & 1`,
    src/field_player_avatar.c:1695-1960). A bite's line waits for a press and
    the press hooks the battle with no rate test at all
    (`GenerateFishingEncounter`, src/wild_encounter.c:294-302); a coin that
    comes up empty ends the cast on "Not even a nibble"."""
    g = s.g
    # A party that can take a Lv5 MAGIKARP down (the hook needs a battle to
    # end in).
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=5,
          moves=["SCRATCH", "GROWL"])
    g.cmd(cmd="give_item", item="OLD_ROD", qty=1)
    g.cmd(cmd="warp", map="VermilionCity", x=1, y=1)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("down")  # open water below (1,2)
    # The field's own A is nothing: no cast, no bite.
    g.d.press("a")
    g.step(8)
    require(g.st().get("fishing") is None, "a cast came from the field")
    require(g.st()["mode"] == "overworld", f"the water answered: {g.st()['mode']}")

    def cast_from_bag():
        """START -> BAG -> KEY ITEMS -> OLD ROD -> USE, real input only."""
        pocket = pocket_of("OLD_ROD")
        for _ in range(240):
            st = g.st()
            if st.get("fishing") is not None:
                return st["fishing"]
            menu = st.get("menu") or {}
            state = menu.get("state")
            if state is None:
                if st["mode"] == "overworld":
                    g.tap("start")
                    g.step(8)
                    continue
                if st["mode"] == "dialog":
                    g.interact()
                    continue
                raise AssertionError(f"the start menu never opened: {st['mode']}")
            if state == "root":
                for _ in range(2):      # POKéDEX, POKéMON, BAG
                    g.d.press("down")
                    g.step(4)
                g.tap("a")
                g.step(6)
                continue
            if state == "bag":
                if menu.get("pocket", 0) != pocket:
                    g.d.press("right")
                    g.step(6)
                    continue
                rows = [row.rpartition("x")[0] for row in st["bag"]
                        if pocket_of(row.rpartition("x")[0]) == pocket]
                require("OLD_ROD" in rows, f"the rod is not in KEY ITEMS: {rows}")
                row = rows.index("OLD_ROD")
                for _ in range(8):      # pin the cursor to the top row
                    g.d.press("up")
                    g.step(2)
                for _ in range(row):
                    g.d.press("down")
                    g.step(2)
                g.tap("a")              # the pocket's context menu
                g.step(6)
                g.tap("a")              # its first row: USE
                g.step(8)
                continue
            g.d.press("b")              # any other page: back out
            g.step(6)
        raise AssertionError("the rod was never used from the bag")

    bites = 0
    nibbles = 0
    for attempt in range(8):
        f = cast_from_bag()
        # The USE frame itself already ran the lock and the budget, so the task
        # is on Fishing1..Fishing3 — its states' own order is below.
        require(f["step"] <= 2, f"the task opens on Fishing1/Fishing2: {f}")
        require(f["rod"] == 0, f"OLD ROD's secondaryId is 0: {f}")
        require(g.st()["locked"], "the field is locked from Fishing1")
        # Fishing1 + Fishing2, then the one-second wait: the window comes up
        # with the round's own dot target.
        for _ in range(80):
            f = g.st()["fishing"]
            if f and f.get("window"):
                break
            g.step(1)
        f = g.st()["fishing"]
        require(f and f.get("window"), f"the window never came up: {f}")
        require(4 <= f["dots_required"] <= 10,
                f"the first round's target is outside 4..=10: {f}")
        require(f["dots"] == 0, f"dots before the first beat: {f}")
        s.observe(f"cast {attempt + 1} rounds off")
        # One dot every 20 frames.
        g.step(19)
        f = g.st()["fishing"]
        require(f["dots"] == 1, f"the first dot is 20 frames in: {f}")
        target = f["dots_required"]
        # The round ends on the beat after the last dot; the frame after that
        # is Fishing6's coin.
        g.step(20 * (target - 1) + 20)
        f = g.st()["fishing"]
        require(f["dots"] == target, f"the round's own dots: {f}")
        g.step(1)
        f = g.st()["fishing"]
        require(f["step"] in (9, 14), f"the coin landed outside its states: {f}")
        if f["step"] == 9:
            bites += 1
            # Fishing10's line, waiting for its press.
            for _ in range(60):
                f = g.st()["fishing"]
                if f and f.get("line"):
                    break
                g.step(2)
            require(f and f["line"] == ["A POKéMON's on the hook!"],
                    f"the on-hook line: {f}")
            s.observe("on the hook")
            g.step(240)                 # the line's typewriter + its park
            for _ in range(20):
                if g.st()["mode"] != "fishing":
                    break
                g.tap("a")
                g.step(30)
            # The press hooks the battle (`FishingWildEncounter` -> the wild
            # intro's own blink, then the battle itself).
            g.wait("battle", 900)
            require(g.st()["mode"] == "battle", f"no battle: {g.st()['mode']}")
            species = g.battle_state().get("foe")
            level = g.battle_state().get("foe_lv")
            # Vermilion's old-rod slots are MAGIKARP Lv5 (its two slots).
            require((species, level) == ("MAGIKARP", 5),
                    f"the old rod pulled {species} Lv{level} off the dock")
            s.observe("hooked")
            g.battle_loop(max_iters=700)
            require(g.st()["mode"] == "overworld",
                    f"the battle did not end: {g.st()['mode']}")
            require(g.st().get("fishing") is None, "the task outlived its hook")
            s.observe("battle over")
            break
        nibbles += 1
        require(f["line"] == ["Not even a nibble‥"], f"the no-bite line: {f}")
        s.observe("not even a nibble")
        # The line's own press: the first finishes the typewriter, the second
        # releases `{PAUSE_UNTIL_PRESS}` and Fishing16 hands the field back.
        for _ in range(30):
            if g.st()["mode"] == "overworld":
                break
            g.tap("a")
            g.step(60)
        require(g.st()["mode"] == "overworld",
                f"the field never came back: {g.st()['mode']}")
        require(g.st().get("fishing") is None, "the task outlived its line")
    require(bites >= 1, f"the coin came up empty in all {nibbles} casts")
    require(g.st()["map"] == "VermilionCity", "still on the dock")


@case("cycling-road-gate-forces-the-bike")
def cycling_road_gate(s):
    """The bicycle's own mount (M767): the gate house's lane coord events flip
    `VAR_MAP_SCENE_ROUTE16` (in on the road / out off it), and Route 16's
    `on_warp_into_map` table (`Route16_OnWarp`) runs `special
    ForcePlayerOntoBike` only for the row that matches — the player comes out
    of the door riding, with `MUS_CYCLING` on the sound bus, or on foot when
    the lane cleared the var first."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=20)

    def walk_out_of_the_lane(x, trigger_y):
        """The 1F is three rooms split by wall rows (y=6/7/9): the exits to
        Route 16 sit at (x,3) and (x,12), and the lane triggers at
        `(x, 11)`/`(x, 13)` — a step fires them, an arrival does not. Warp just
        south of the trigger, step onto it, then step onto the warp tile."""
        g.cmd(cmd="warp", map="Route16_NorthEntrance_1F", x=x, y=trigger_y + 1)
        g.step(20)
        g.wait("control_ready", 300)
        g.face("up")
        g.d.drive(["up"], frames=18)   # onto the trigger tile
        g.step(4)
        g.d.drive(["up"], frames=18)   # onto the warp tile
        # The door tile is an `MB_*_ARROW_WARP` (east at x=11, west at x=1):
        # the step onto it is ordinary floor and the mat answers the pad held
        # its own way (`TryArrowWarp`, src/field_control_avatar.c:826-853), so
        # the way out is a hold in the arrow's direction (M1064).
        g.d.drive(["right" if x == 11 else "left"], frames=18)
        for _ in range(40):
            if g.st()["map"] == "Route16":
                break
            g.step(10)
        st = g.st()
        require(st["map"] == "Route16",
                f"never got out of the gate: {st['map']} at {st['x']},{st['y']}")
        return st

    # The exit lane (x=11): the trigger there is `EventScript_SetExitingCyclingRoad`
    # (it fires on `VAR_MAP_SCENE_ROUTE16 == 1`), so with the road state unset it
    # leaves the var at 0 — the warp table then matches no row and runs nothing,
    # and the player walks out on foot (a table has no default body).
    st = walk_out_of_the_lane(11, 13)
    require(not st["riding"], "the exit lane leaves the player on foot")
    s.observe("out on foot")

    # The road's lane (x=1): `EventScript_SetEnteringCyclingRoad` sets the var
    # to 1, and the same door then forces the bike on with the bike's song.
    st = walk_out_of_the_lane(1, 13)
    require(st["riding"], "the road's gate forces the bike on")
    songs = [e["name"] for e in st["sfx"]]
    require("MUS_CYCLING" in songs, f"the bike's song never played: {songs[-4:]}")
    s.observe("riding out of the gate")


@case("safari-zone-exit-scene")
def safari_exit_scene(s):
    """The Safari Zone's own way out (M1054), against the pinned
    `FuchsiaCity_SafariZone_Entrance/scripts.inc` — the counter row's ask
    (`AskEnterSafariZone`, :100-134) and the three OnFrame rows the house arms
    on `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE` (`:6-9`; `ExitEarly`
    :40-52 with its `…_ReturnToSafariZone` :54-61) — and
    `data/scripts/safari_zone.inc` (`Exit`/`TimesUp`, :7-12/:24-29).

    One continuous visit: the row takes the ¥500 and hands over the visit, the
    gate warps into CENTER, walking back onto the exit mats raises the
    *early-leave* question — NO puts the player back on the mat with the visit
    still open, YES returns the SAFARI BALLs and walks them down through the
    counter row — and the walk out afterwards crosses that row silently (the
    scene holds the field, so `ProcessPlayerFieldInput` never runs for its own
    `applymovement`; the amount of money in the purse is the proof)."""
    g = s.g
    g.cmd(cmd="set_money", amount=3000)
    g.cmd(cmd="warp", map="FuchsiaCity_SafariZone_Entrance", x=4, y=4)
    g.step(20)
    g.wait("control_ready", 300)

    def text():
        return " ".join(g.st().get("dtext") or [])

    def until_choice(what, budget=600):
        """Page the box's own pages out until the YES/NO row is live — one A
        per page (`interact` would answer the row it finds)."""
        for _ in range(budget):
            st = g.st()
            if st.get("dchoice_live"):
                return st
            if st["mode"] == "dialog":
                g.tap("a")
                continue
            g.step(4)
        raise AssertionError(f"{what}: no question came up ({g.pos()}, {g.st()['mode']})")

    def answer(row):
        """Walk the live YES/NO cursor to `row` and press A."""
        for _ in range(12):
            st = g.st()
            if not st.get("dchoice_live"):
                break
            cur = st.get("dchoice_cursor", 0)
            if cur == row:
                g.d.press("a")
                g.step(8)
                return
            g.d.press("down" if cur < row else "up")
            g.step(6)
        raise AssertionError("the live YES/NO row went away before the answer")

    def settle(what, stop, budget=1200):
        """Page the scene's own boxes out (its walks run in between)."""
        for _ in range(budget):
            st = g.st()
            if stop(st):
                return st
            if st["mode"] == "dialog":
                g.interact()
                continue
            if st.get("script") or st.get("locked"):
                g.step(6)
                continue
            g.step(4)
        raise AssertionError(f"{what}: never finished ({g.pos()}, {g.st()['mode']})")

    def walk_through(approach, direction, expect_map, what):
        """Stand on `approach`, face `direction`, step into the mouth."""
        if g.pos()[0] != expect_map:
            g.nav_to(*approach)
        g.face(direction)
        g.d.press(direction)
        for _ in range(60):
            if g.st()["map"] == expect_map:
                return g.st()
            g.step(10)
        raise AssertionError(f"{what}: never reached {expect_map} ({g.pos()})")

    # 1) The counter row: ¥500 -> 30 SAFARI BALLs + the 600-step visit.
    g.face("up")
    g.d.press("up")
    st = until_choice("the counter row's ask")
    require("SAFARI GAME" in text(), f"the counter's ask: {text()!r}")
    require(st.get("dchoice") == ["YES", "NO"], f"choice row: {st.get('dchoice')!r}")
    s.observe("the counter row asks")
    answer(0)  # YES
    settle("the receipt", lambda st: st["safari"][0] and st["mode"] == "overworld")
    st = g.st()
    require(st["safari"][0] and st["safari"][1] == 600,
            f"the visit never started: safari {st['safari']}")
    require(st["money"] == 2500, f"the ¥500 ticket: money {st['money']}")
    require(s.qty("SAFARI_BALL") == 30, f"the 30 SAFARI BALLs: {st['bag']}")
    s.observe("the visit is paid")

    # 2) The gate (4,1) into the ZONE — the landing is CENTER's own exit mat.
    st = walk_through((4, 2), "up", "SafariZone_Center", "the house's own gate")
    require((st["x"], st["y"]) == (26, 30),
            f"the gate's own landing: ({st['x']},{st['y']})")
    require(st["safari"][0], "the visit is still open on the mat")
    s.observe("in the ZONE")

    # 3) Back onto the mat: with steps left the house asks whether the player
    #    really means to leave (`ExitEarly`). NO -> `ReturnToSafariZone`.
    st = walk_through((26, 29), "down", "FuchsiaCity_SafariZone_Entrance",
                      "the CENTER's exit mats")
    require((st["x"], st["y"]) == (4, 1), f"the mats' landing: ({st['x']},{st['y']})")
    until_choice("the early-leave ask")
    require("SAFARI ZONE early" in text(), f"the early-leave ask: {text()!r}")
    s.observe("the early-leave ask")
    answer(1)  # NO
    st = settle("the walk back into the ZONE",
                lambda st: st["map"] == "SafariZone_Center" and st["mode"] == "overworld")
    require((st["x"], st["y"]) == (26, 30), f"back on the mat: ({st['x']},{st['y']})")
    require(st["safari"][0], "a NO never ends the visit")
    require(s.qty("SAFARI_BALL") == 30, f"the balls stay: {st['bag']}")
    s.observe("NO: back in the ZONE")

    # 4) Again, and YES this time: "Please return any SAFARI BALLS you may
    #    have left.", the walk down through the counter row, ExitSafariMode.
    st = walk_through((26, 29), "down", "FuchsiaCity_SafariZone_Entrance",
                      "the CENTER's exit mats (second time)")
    until_choice("the early-leave ask (second time)")
    require("SAFARI ZONE early" in text(), f"the second ask: {text()!r}")
    answer(0)  # YES
    settle("the exit scene", lambda st: not st["safari"][0] and st["mode"] == "overworld")
    st = g.st()
    require((st["x"], st["y"]) == (4, 3),
            f"the scene's own walk (`Movement_Exit`): ({st['x']},{st['y']})")
    require(s.qty("SAFARI_BALL") == 0,
            f"`ExitSafariMode` returns the balls: {st['bag']}")
    require(st["money"] == 2500, f"no second ticket: money {st['money']}")
    s.observe("YES: the visit is settled")

    # 5) Out through the front door: the counter row is behind the player and
    #    the ask never comes back (a second ¥500 would show up here).
    st = walk_through((4, 6), "down", "FuchsiaCity", "the house's front door")
    require(st["money"] == 2500, f"the row asked for the fee again: money {st['money']}")
    require(not st.get("dchoice_live"), "no question on the way out")
    s.observe("out in Fuchsia City")


@case("sevii-lostelle")
def sevii_lostelle(s):
    """M1079: the Lostelle chain is the maps' own scripts now — the Joyful
    Game Corner's OnFrame (the father's plea), his METEORITE-for-MOON-STONE
    ask, Three Island's argument row and the Berry Forest rescue with its wild
    HYPNO.  Documented setup: the scene variables each row is armed on and the
    METEORITE the game corner's own scene handed over in m30 — everything
    after each warp is the script's own run."""
    g = s.g

    def page_scene(stop, budget=1200, label=""):
        """Page a scene out with real A presses until `stop(state)` holds."""
        texts: list[str] = []
        for _ in range(budget):
            st = g.st()
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            if stop(st):
                return st, texts
            if st["mode"] == "dialog":
                g.tap("a")
            else:
                g.step(6)
        raise AssertionError(f"the scene never settled ({label}): {g.pos()} "
                             f"{g.st().get('script')!r}")

    def settled(st):
        return (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked"))

    # ① The game corner's OnFrame row 0: the father's plea, the punk's walk-in
    #    and the two writes that send the player to Three Island.
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", value=0)
    g.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=5, y=7)
    g.step(30)
    g.wait("control_ready", 300)
    st, texts = page_scene(
        lambda st: settled(st)
        and g_saved_var(g, s, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 1,
        label="the father's plea")
    text = " ".join(" ".join(texts).split())
    require("where's LOSTELLE gotten to" in text,
            f"the father's own plea: {text[:220]!r}")
    require("Is this the only THREE ISLAND" in text,
            f"the punk's own line: {text[:220]!r}")
    require(g_saved_var(g, s, "VAR_MAP_SCENE_THREE_ISLAND") == 2,
            "the scene arms Three Island's rows")
    require("FLAG_HIDE_THREE_ISLAND_LONE_BIKER" not in g.st()["flags"],
            "the gang's own `clearflag`")
    require(not any(n["x"] == 5 and n["y"] == 8 for n in g.d.npcs()),
            f"the punk's own `removeobject` left his tile empty: {g.d.npcs()}")
    s.observe("the father's plea ran")

    # ③ Three Island's argument row (y=27, armed at the var the scene set).
    g.cmd(cmd="warp", map="ThreeIsland", x=9, y=25)
    g.step(20)
    g.wait("control_ready", 300)
    for _ in range(20):
        st = g.st()
        if st.get("script") == "ThreeIsland_EventScript_BikerBossIntroTrigger":
            break
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.d.press("down")
        g.step(16)
    require(g.st().get("script") == "ThreeIsland_EventScript_BikerBossIntroTrigger",
            f"the argument row never fired: {g.pos()} "
            f"{g.st().get('script')!r}")
    require((g.st()["x"], g.st()["y"]) == (9, 27),
            f"the row's own tile: {g.pos()}")
    # …and its five boxes page out to the var the fight row is armed on.
    page_scene(lambda st: settled(st)
               and g_saved_var(g, s, "VAR_MAP_SCENE_THREE_ISLAND") == 3,
               label="the argument row")
    s.observe("the argument row fired")

    # ④ The Berry Forest rescue: the plea, the wild HYPNO, the flags and the
    #    warp home to the game corner.
    g.cmd(cmd="give_pokemon", species="CHARIZARD", level=70)
    g.cmd(cmd="warp", map="ThreeIsland_BerryForest", x=4, y=9)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")           # LOSTELLE stands at (4,8)
    g.d.press("a")
    g.step(10)
    st, texts = page_scene(lambda st: st.get("battle") is not None,
                           label="the HYPNO")
    battle = st.get("battle") or {}
    require(battle.get("foe") == "HYPNO",
            f"the wild battle in front of her: {battle.get('foe')!r}")
    require(battle.get("foe_lv") == 30,
            f"`setwildbattle SPECIES_HYPNO, 30`: L{battle.get('foe_lv')}")
    s.observe("the HYPNO battle")
    # Fight it with A (the scene's own continuation runs the moment the battle
    # resolves, so this is the tower case's own way).
    for _ in range(2000):
        if not g.in_battle_chain():
            break
        g.d.press("a")
        g.step(8)
    require(not g.in_battle_chain(), f"the fight never ended: {g.st()['mode']}")
    st, texts = page_scene(
        lambda st: settled(st) and st["map"] == "TwoIsland_JoyfulGameCorner"
        and g_saved_var(g, s, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 3,
        label="the rescue's tail")
    text = " ".join(" ".join(texts).split())
    require("Thank you" in text, f"her own thanks: {text[:220]!r}")
    flags = g.st()["flags"]
    for flag in ("FLAG_RESCUED_LOSTELLE", "FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST"):
        require(flag in flags, f"the rescue's own {flag} is not up")
    require("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE" not in flags,
            "she is home from here on")
    require(s.qty("IAPAPA_BERRY") >= 1, f"the berry: {g.st()['bag']}")
    require(g.st()["map"] == "TwoIsland_JoyfulGameCorner",
            f"the rescue's own warp (6,6): {g.pos()}")
    require((g.st()["x"], g.st()["y"]) == (6, 6),
            f"the warp's own tile: {g.pos()}")
    s.observe("the rescue done")

    # ④ The METEORITE hand-over: MOON STONE out, Bill's counter armed.
    g.cmd(cmd="give_item", item="METEORITE", qty=1)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", value=3)
    g.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=5, y=6)
    g.step(20)
    g.wait("control_ready", 300)
    g.face("up")           # he stands at (5,5)
    g.d.press("a")
    g.step(10)
    moon_before = s.qty("MOON_STONE")
    page_scene(lambda st: settled(st)
               and "FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER" in st["flags"],
               label="the moon stone")
    require(s.qty("METEORITE") == 0, f"the METEORITE went: {g.st()['bag']}")
    require(s.qty("MOON_STONE") == moon_before + 1,
            f"the MOON STONE came: {g.st()['bag']}")
    require(g_saved_var(g, s, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 2,
            "the hand-over arms Bill's own Center scene")
    s.observe("the MOON STONE handed over")


@case("sevii-return-to-kanto")
def sevii_return_to_kanto(s):
    """M1080: the post-game's way back to KANTO runs from the maps' own
    scripts — One Island's Center empties out, BILL takes the player across to
    **Cinnabar's** street, and the island harbours' Tri Pass menu gains its
    VERMILION row.

    Documented setup: the two variables the stations are armed on — the Center's
    own at 2 (the state the METEORITE hand-over leaves, m31's edge) and
    Cinnabar's at 2 (where m26's decline left it) — and the pair of hide flags
    that put BILL and CELIO behind the counter.  Everything after each warp is
    the script's own run: the four exit tiles, `LeaveOneIslandScene`,
    `EventScript_SetSail`'s crossing to `sSeag`'s Cinnabar dock, the street's
    `ReturnFromSeviiIslands`, and then the harbour menu the story's own
    `VAR_MAP_SCENE_CINNABAR_ISLAND == 4` unlocks
    (`data/scripts/seagallop.inc:3-13`)."""
    g = s.g

    def page_scene(stop, budget=1200, label=""):
        """Page a scene out with real A presses until `stop(state)` holds."""
        texts: list[str] = []
        for _ in range(budget):
            st = g.st()
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            if stop(st):
                return st, texts
            if st["mode"] == "dialog":
                g.tap("a")
            else:
                g.step(6)
        raise AssertionError(f"the scene never settled ({label}): {g.pos()} "
                             f"{g.st().get('script')!r}")

    def settled(st):
        return (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked"))

    def sailor_menu():
        """Talk the harbour's sailor up and hand back the open menu."""
        g.face("down")          # he stands at (8,6), one tile south
        g.d.press("a")
        g.step(10)
        for _ in range(300):
            st = g.st()
            mc = st.get("mchoice")
            if mc:
                return mc
            if st["mode"] == "dialog":
                g.tap("a")
            else:
                g.step(4)
        raise AssertionError(f"the Tri Pass menu never opened: {g.pos()}")

    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",
          value=2)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_CINNABAR_ISLAND", value=2)
    for flag in ("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL",
                 "FLAG_HIDE_ONE_ISLAND_POKECENTER_CELIO"):
        g.cmd(cmd="set_flag", name=flag, value=False)
    g.cmd(cmd="warp", map="OneIsland_PokemonCenter_1F", x=9, y=9)
    g.step(20)
    g.wait("control_ready", 300)
    require(g.st()["map"] == "OneIsland_PokemonCenter_1F",
            f"the Center's own floor: {g.pos()}")
    # ① The four exit tiles at x=12: the door tile (9,9) is a step west of the
    #    southern-most one (12,9), and stepping onto it is what fires the row.
    g.nav_to(11, 9)
    require((g.st()["x"], g.st()["y"]) == (11, 9),
            f"the tile before the row: {g.pos()}")
    g.face("right")
    g.d.press("right")
    g.step(6)
    for _ in range(60):
        if g.st().get("script"):
            break
        g.step(4)
    require((g.st()["x"], g.st()["y"]) == (12, 9),
            f"the exit row's own tile: {g.pos()}")
    require(str(g.st().get("script") or "").startswith(
                "OneIsland_PokemonCenter_1F_EventScript_LeaveOneIsland"),
            f"the row is the scene's own: {g.st().get('script')!r}")
    s.observe("the exit row fired at var 2")
    st, texts = page_scene(
        lambda st: st["map"] == "CinnabarIsland",
        label="the send-off and its crossing")
    text = " ".join(" ".join(texts).split())
    require("Oh, hey" in text, f"BILL's own opening: {text[:220]!r}")
    require("head back to KANTO" in text,
            f"the send-off's own line: {text[:220]!r}")
    require("show you around" in text, f"CELIO's own promise: {text[:220]!r}")
    require((st["x"], st["y"]) == (21, 7),
            f"`sSeag`'s own Cinnabar dock: {g.pos()}")
    require(g_saved_var(g, s, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 3,
            "the scene's own var write")
    require("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL" in st["flags"],
            "BILL left the counter")
    s.observe("docked on CINNABAR's street")

    # ② The street's own OnFrame row (armed at 3 by the scene that just landed
    #    the player): BILL's good-bye, his `removeobject` and the var at 4.
    st, texts = page_scene(
        lambda st: settled(st)
        and g_saved_var(g, s, "VAR_MAP_SCENE_CINNABAR_ISLAND") == 4,
        label="the return from the SEVII ISLANDS")
    text = " ".join(" ".join(texts).split())
    require("TRI-PASS" in text and "VERMILION" in text,
            f"the box that names the new row: {text[:240]!r}")
    flags = st["flags"]
    require("FLAG_HIDE_CINNABAR_BILL" in flags,
            "BILL's own `removeobject` raised his hide flag")
    require("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE" in flags,
            "the scene sends LOSTELLE home")
    require("FLAG_HIDE_LOSTELLE_IN_HER_HOME" not in flags,
            "…and clears the flag that hid her there")
    require(not any(n["x"] == 21 and 7 <= n["y"] <= 15 for n in g.d.npcs()),
            f"BILL's own `removeobject` emptied the pier: {g.d.npcs()}")
    require(not any(n["sprite"] == "seagallop" for n in g.d.npcs()),
            f"and the boat he came on is put away: {g.d.npcs()}")
    s.observe("the return scene ran: the island var is 4")

    # ③ The gate itself, at the harbour the story sails from: the same menu
    #    that read `TWO ISLAND / THREE ISLAND / EXIT` one var ago now starts
    #    with VERMILION (`EventScript_ChooseDestFromOneIsland`, seagallop.inc:
    #    3-13), and picking it sails back to KANTO — Vermilion's own pier.
    g.cmd(cmd="warp", map="OneIsland_Harbor", x=8, y=5)
    g.step(20)
    g.wait("control_ready", 300)
    mc = sailor_menu()
    require(mc["items"] == ["VERMILION", "TWO ISLAND", "THREE ISLAND", "EXIT"],
            f"`MULTICHOICE_SEAGALLOP_V23`'s own rows: {mc['items']}")
    require(mc["cursor"] == 0, f"the cursor starts on VERMILION: {mc}")
    s.observe("the Tri Pass menu's VERMILION row")
    g.d.press("a")
    g.step(10)
    for _ in range(6000):
        st = g.st()
        if st["map"] == "VermilionCity":
            break
        if st["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(6)
    require(g.st()["map"] == "VermilionCity",
            f"the crossing never docked at KANTO: {g.pos()}")
    require((g.st()["x"], g.st()["y"]) == (23, 32),
            f"`sSeag[SEAGALLOP_VERMILION_CITY]`'s own tile: {g.pos()}")
    s.observe("sailed ONE ISLAND -> VERMILION")



def g_saved_var(g, s, name):
    """One script variable as the *save file* carries it (the debug state's own
    snapshot has no `vars`) — the same round trip the playthrough legs make."""
    g.save()
    return dict(json.loads(s.save.read_text()).get("vars", [])).get(name)


# The sixty the upgrade scene's own gate counts (`goto_if_lt VAR_0x8009, 60`):
# Kanto 1..60 by the dex's own numbering, as the case's documented setup.
M33_SIXTY = [
    "BULBASAUR", "IVYSAUR", "VENUSAUR", "CHARMANDER", "CHARMELEON", "CHARIZARD",
    "SQUIRTLE", "WARTORTLE", "BLASTOISE", "CATERPIE", "METAPOD", "BUTTERFREE",
    "WEEDLE", "KAKUNA", "BEEDRILL", "PIDGEY", "PIDGEOTTO", "PIDGEOT",
    "RATTATA", "RATICATE", "SPEAROW", "FEAROW", "EKANS", "ARBOK",
    "PIKACHU", "RAICHU", "SANDSHREW", "SANDSLASH", "NIDORAN_F", "NIDORINA",
    "NIDOQUEEN", "NIDORAN_M", "NIDORINO", "NIDOKING", "CLEFAIRY", "CLEFABLE",
    "VULPIX", "NINETALES", "JIGGLYPUFF", "WIGGLYTUFF", "ZUBAT", "GOLBAT",
    "ODDISH", "GLOOM", "VILEPLUME", "PARAS", "PARASECT", "VENONAT",
    "VENOMOTH", "DIGLETT", "DUGTRIO", "MEOWTH", "PERSIAN", "PSYDUCK",
    "GOLDUCK", "MANKEY", "PRIMEAPE", "GROWLITHE", "ARCANINE", "POLIWAG",
]


@case("national-dex-upgrade")
def national_dex_upgrade(s):
    """M1081: OAK's own upgrade — the lab's `TryStartNationalDexScene`.

    Documented setup only: the two gates the scene reads (`FLAG_SYS_GAME_CLEAR`
    and `FLAG_WORLD_MAP_ONE_ISLAND`), the lab's own scene var where m18 left it
    (6 — the "which one will you choose" row), the sixty caught the count needs,
    and a clean `FLAG_SYS_NATIONAL_DEX` / `VAR_NATIONAL_DEX` pair so the case
    can see the scene write them.  Everything after the warp is the ROM's own
    run: `ProfOak` → `…_TryStartNationalDexScene` → the rating → the two dex
    units → `special EnableNationalPokedex`, which is the flag **and** the var
    it is mirrored in (src/event_data.c:99-113).

    The last two checks are the two-state point M1079 §6.1 left open: the
    port's own post-game marker (`national_dex_ready`, the Hall of Fame's) is
    *not* what this scene raises — the case runs without it and the scene
    still upgrades the dex — and the ROM's pair is what a save has to carry
    afterwards."""
    g = s.g

    def page_scene(stop, budget=4000, label=""):
        texts: list[str] = []
        for _ in range(budget):
            st = g.st()
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            if stop(st):
                return st, texts
            # A on the field *starts* the interaction and A in a box pages it:
            # the same press does both (a player leaning on A), so the loop
            # never waits for a box that only the press can open.
            g.tap("a")
        raise AssertionError(f"the scene never settled ({label}): {g.pos()} "
                             f"{g.st().get('script')!r}")

    for flag in ("FLAG_SYS_GAME_CLEAR", "FLAG_WORLD_MAP_ONE_ISLAND"):
        g.cmd(cmd="set_flag", name=flag, value=True)
    g.cmd(cmd="set_flag", name="FLAG_SYS_NATIONAL_DEX", value=False)
    g.cmd(cmd="set_var", name="VAR_NATIONAL_DEX", value=0)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB",
          value=6)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_CERULEAN_CITY_RIVAL", value=0)
    g.cmd(cmd="set_dex", seen=M33_SIXTY, caught=M33_SIXTY)
    g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=6, y=4)
    g.step(20)
    g.wait("control_ready", 300)
    st = g.st()
    require(st["map"] == "PalletTown_ProfessorOaksLab",
            f"the lab's own floor: {g.pos()}")
    require(st["dex"][1] >= 60, f"the sixty the gate counts: {st['dex']}")
    require("FLAG_SYS_NATIONAL_DEX" not in st["flags"],
            "the case starts with the dex not upgraded")
    require("national_dex_ready" not in st["flags"],
            "…and without the port's own Hall-of-Fame marker: this scene is "
            "the only thing that raises the ROM flag")
    s.observe("the lab, before OAK is asked: sixty caught, dex not upgraded")

    # Face the desk and press: `face` turns in place, the A starts the script.
    for _ in range(2):
        g.d.press("up")
        g.step(4)
    st, texts = page_scene(lambda st: "FLAG_SYS_NATIONAL_DEX" in st["flags"],
                           label="the upgrade scene")
    text = " ".join(" ".join(texts).split())
    require("WROOOAAARRR" in text or "national" in text.lower()
            or "POKéDEX" in text,
            f"the scene's own rating box: {text[:240]!r}")
    require("FLAG_SYS_NATIONAL_DEX" in st["flags"],
            "the upgrade's own `special EnableNationalPokedex`")
    s.observe("the dex upgraded: FLAG_SYS_NATIONAL_DEX is up")

    require(g_saved_var(g, s, "VAR_NATIONAL_DEX") == 0x6258,
            "`EnableNationalPokedex` writes the var the flag is mirrored in "
            "(src/event_data.c:99-104) — `IsNationalPokedexEnabled` reads "
            "both")
    # The flag is raised *mid*-scene (the `special` comes before the rival's
    # exit and the scene's own `setvar`), so the rest is paged out before the
    # var is read.
    for _ in range(900):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        g.tap("a")
    require(g_saved_var(g, s, "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") == 8,
            "the scene's own var write (the lab's OnTransition moves it to 9 "
            "on the next load)")
    saved = json.loads(s.save.read_text())
    require("national_dex_ready" not in saved.get("story_flags", []),
            "the scene did not borrow the port's own post-game marker")
    s.observe("the magic pair is written and the two states stay apart")


@case("sevii-first-trip")
def sevii_first_trip(s):
    """M1074: the post-game first visit to One Island's Pokémon Center runs
    from its own map scripts — the `MeetCelioScene`.

    The Center was the last map held behind `MAP_SCRIPTS_HAND_WRITTEN`, and
    its object script behind `special SetPostgameFlags` / `special InitRoamer`;
    with both wired, warping in with the scene var at 0 (the state the One
    Island harbor's own walk leaves) plays the ROM's whole meeting: the two
    walks, the boxes, the METEORITE and TRI PASS hand-overs, `FLAG_SYS_SEVII_MAP_123`,
    `FLAG_SYS_PC_STORAGE_DISABLED` and the var at 1.  Documented setup: the
    scene var (0) and the two object-hide flags (cleared so BILL and CELIO
    stand on the field) — everything after the warp is the script's own run."""
    g = s.g
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",
          value=0)
    # …and the champion entry is behind us (`call_if_set FLAG_SYS_GAME_CLEAR`
    # picks the meeting's reigning-champion line).
    g.cmd(cmd="set_flag", name="FLAG_SYS_GAME_CLEAR", value=True)
    for flag in ("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL",
                 "FLAG_HIDE_ONE_ISLAND_POKECENTER_CELIO"):
        g.cmd(cmd="set_flag", name=flag, value=False)
    g.cmd(cmd="warp", map="OneIsland_PokemonCenter_1F", x=9, y=9)
    g.step(30)
    g.wait("control_ready", 300)
    st = g.st()
    require(st["map"] == "OneIsland_PokemonCenter_1F",
            f"the Center's own floor: {g.pos()}")
    # The OnTransition parked the pair for the first meeting and the OnFrame
    # row is already running (BILL walks up from (9,8) to the counter, so the
    # *state* is the proof — the row's own label and the lock — not a tile
    # that is moving).
    npcs = {n["script"].rsplit("_EventScript_", 1)[-1]: (n["x"], n["y"])
            for n in g.d.npcs()}
    require("Bill" in npcs and "Celio" in npcs,
            f"the pair has to stand for the meeting: {sorted(npcs)}")
    require(npcs["Celio"] == (15, 6),
            f"CELIO's own first-meeting tile: {npcs['Celio']}")
    require(6 <= npcs["Bill"][1] <= 8 and 9 <= npcs["Bill"][0] <= 15,
            f"BILL's own first-meeting walk: {npcs['Bill']}")
    require(st.get("script") == "OneIsland_PokemonCenter_1F_OnFrame",
            f"the meeting is the map's own row: {st.get('script')!r}")
    s.observe("the pair parked for the meeting")
    # Page the scene out with real A presses: 29-odd boxes and the two walks,
    # then the field comes back.
    texts: list[str] = []
    for _ in range(1200):
        st = g.st()
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            break
        if st["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(6)
    require(not g.st().get("script") and not g.st().get("locked"),
            f"the meeting never gave the field back: {g.pos()}")
    text = " ".join(" ".join(texts).split())
    require("accepted the METEORITE" in text,
            f"the METEORITE's own box: {text[:220]!r}")
    require("Obtained the TRI-PASS" in text,
            f"the TRI PASS's own box: {text[:220]!r}")
    require("reigning POKéMON CHAMP" in text,
            f"the champion introduction: {text[:220]!r}")
    require(s.qty("METEORITE") == 1, "the METEORITE is in the bag")
    require(s.qty("TRI_PASS") == 1, "the TRI PASS is in the bag")
    g.save()
    saved = json.loads(s.save.read_text())
    scene_var = dict(saved.get("vars", [])).get(
        "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F")
    require(scene_var == 1,
            f"the scene's own var: {scene_var}, expected 1")
    flags = g.st()["flags"]
    for flag in ("FLAG_SYS_SEVII_MAP_123", "FLAG_SYS_PC_STORAGE_DISABLED"):
        require(flag in flags, f"the scene's own {flag} is not up")
    s.observe("the meeting done")


@case("cerulean-cave-guard")
def cerulean_cave_guard(s):
    """M1087: Cerulean Cave's gate is the **guard's own body**, and that is the
    original's own arrangement — pinned here because M1081 §7.1.1 left the
    question open ("(1,12) 有没有第二条进路").

    The evidence, all of it the ROM's own data:

      * `data/layouts/CeruleanCity/map.bin` (byte-identical to the port's
        `assets/maps/CeruleanCity/map.bin`) leaves the cave mouth reachable
        **only** from the tile below it — the city grid is
        `#w##` / `....` at rows 12-13, so (1,12) borders (1,13) and nothing
        else;
      * the guard (`LOCALID_CERULEAN_CAVE_GUARD`, (1,13),
        `MOVEMENT_TYPE_FACE_DOWN`) stands exactly there, and his own script is
        a bare `msgbox` + `end` (`CeruleanCity/scripts.inc:257-259`) — the
        *body* is the gate, not a check;
      * his flag `FLAG_HIDE_CERULEAN_CAVE_GUARD` is **set** by the One Island
        Pokémon Center's Network Machine scene
        (`OneIsland_PokemonCenter_1F/scripts.inc:277`, the same row that runs
        `special SetPostgameFlags`), so the cave opens at that step of the
        post-game — which is why M1081's sixty-species tour (that save has the
        scene ahead of it) could not use the cave's own ten species.

    The case drives both halves: the walk while he stands (it cannot reach the
    mouth), and the same walk after the flag the scene sets (it warps)."""
    g = s.g
    mouth = (1, 12)
    approach = (3, 13)

    def walk_to_the_mouth(tries=8):
        g.cmd(cmd="warp", map="CeruleanCity", x=approach[0], y=approach[1])
        g.step(16)
        require(g.st()["map"] == "CeruleanCity", f"the city's own street: {g.pos()}")
        try:
            g.nav_to(mouth[0], mouth[1], tries=tries)
        except AssertionError as blocked:
            return str(blocked)
        return None

    # ① the guard stands (the state every save has before that scene)
    g.cmd(cmd="set_flag", name="FLAG_HIDE_CERULEAN_CAVE_GUARD", value=False)
    blocked = walk_to_the_mouth()
    require(blocked is not None,
            f"the guard's own body is the gate — the walk reached {g.pos()}")
    require(g.st()["map"] == "CeruleanCity",
            f"and the cave stays shut: {g.pos()}")
    s.observe("the guard's body blocks the mouth")

    # ② …and the flag the Network Machine scene sets opens it
    g.cmd(cmd="set_flag", name="FLAG_HIDE_CERULEAN_CAVE_GUARD", value=True)
    blocked = walk_to_the_mouth(tries=20)
    require(blocked is None, f"the mouth's own walk: {blocked}")
    require(g.st()["map"] == "CeruleanCave_1F",
            f"the cave's own first floor: {g.pos()}")
    s.observe("the flag opens the mouth and the warp fires")


@case("dunsparce-tunnel-national-dex")
def dunsparce_tunnel_national_dex(s):
    """M1082: the Dunsparce Tunnel's own `OnTransition` is the ROM's again.

    The map sat behind `MAP_SCRIPTS_HAND_WRITTEN` since M1079, with two
    port-side writers standing in for its question
    (`data/maps/ThreeIsland_DunsparceTunnel/scripts.inc:5-20`:
    `specialvar VAR_RESULT, IsNationalPokedexEnabled` →
    `setmaplayoutindex LAYOUT_…_DUG_OUT` or `setobjectxyperm
    LOCALID_PROSPECTOR, 6, 3` + `setobjectmovementtype … FACE_RIGHT`).  M1081
    made Oak's scene write the ROM's var/flag pair together, and this slice
    moved both writers onto the same rule — so the case drives the two states
    through the **compiled row** and reads what the row itself did: its first
    statement `setworldmapflag FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL`
    is the witness that the family ran at all (nothing else writes it, M587),
    and the two halves are then the layout and the prospector's tile.

    Documented setup only: the save's National-Dex pair (what Oak's scene
    leaves) and, as the control, the port's own Hall-of-Fame marker
    (`national_dex_ready`) on its own — the divergence M1079 §6.1 left open
    must not dig the room out any more."""
    g = s.g
    witness = "FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL"

    def enter():
        g.cmd(cmd="warp", map="PalletTown", x=8, y=12)
        g.step(10)
        g.cmd(cmd="warp", map="ThreeIsland_DunsparceTunnel", x=5, y=3)
        g.step(16)
        require(g.st()["map"] == "ThreeIsland_DunsparceTunnel",
                f"the tunnel's own floor: {g.pos()}")
        return g.st()

    def prospector():
        return [(n["x"], n["y"]) for n in g.d.npcs()
                if n.get("script") == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"]

    def corridor_open():
        return g.grid()["grid"][4][25] != "#"

    # Control: the port's marker up, the ROM's pair down.
    g.cmd(cmd="set_flag", name="FLAG_SYS_NATIONAL_DEX", value=False)
    g.cmd(cmd="set_var", name="VAR_NATIONAL_DEX", value=0)
    g.cmd(cmd="set_flag", name="national_dex_ready", value=True)
    st = enter()
    require(witness in st["flags"],
            "the OnTransition's own setworldmapflag — the family has to run")
    require(prospector() == [(6, 3)],
            f"pre-Dex the prospector waits by the west wall: {prospector()}")
    require(not corridor_open(), "and the dug-out corridor stays shut")
    s.observe("pre-Dex: the marker alone leaves the room undug")

    # The ROM's pair — the two halves of `EnableNationalPokedex` (M1081).
    g.cmd(cmd="set_var", name="VAR_NATIONAL_DEX", value=0x6258)
    g.cmd(cmd="set_flag", name="FLAG_SYS_NATIONAL_DEX", value=True)
    enter()
    require(prospector() == [(23, 2)],
            f"post-Dex the prospector is back at his dig: {prospector()}")
    require(corridor_open(), "the dug-out east corridor is open")
    s.observe("post-Dex: the pair opens the room")

    # …and the pair is the *pair*: the flag without the var is still no.
    g.cmd(cmd="set_var", name="VAR_NATIONAL_DEX", value=0)
    enter()
    require(prospector() == [(6, 3)],
            f"the flag without its var is not the state: {prospector()}")
    require(not corridor_open(), "…and the corridor shuts again")
    s.observe("flag without the var: undug")


# The Dotted Hole's descent, pit by pit: the tile to stand on and the map it
# drops to (`data/maps/SixIsland_DottedHole_*/map.json`'s warps — each pit's
# `dest_warp_id` names the landing tile read back in `PIT_LANDINGS`).
PIT_HOPS = [
    ("SixIsland_DottedHole_B1F", (6, 5), (6, 7)),
    ("SixIsland_DottedHole_B2F", (6, 1), (6, 7)),
    ("SixIsland_DottedHole_B3F", (1, 5), (6, 7)),
    ("SixIsland_DottedHole_B4F", (11, 5), (6, 7)),
    ("SixIsland_DottedHole_SapphireRoom", (6, 9), (5, 9)),
]

# The Rocket Warehouse's own maze, solved against the layout's **spin arrows**
# (`MB_SPIN_*`, 0x54-0x57, and `MB_STOP_SPINNING`, 0x58 — constants/metatile_behaviors.h):
# stepping onto a spin tile forces a step its way and the chain keeps going
# while the player lands on spin tiles, so the pair of shafts at x=22/23 and
# x=26/27 is one-way *down* and the road to GIDEON climbs the west half.  Each
# row is `(stand, pad, where the chain leaves the player)`; the port's own
# planner (`nav_to`) refuses those tiles, so the walk is pressed step by step
# and every landing is checked.
WAREHOUSE_MAZE = [
    ((24, 25), "up", (24, 24)), ((24, 24), "up", (24, 23)),
    ((24, 23), "up", (24, 22)), ((24, 22), "left", (23, 22)),
    ((23, 22), "left", (22, 22)), ((22, 22), "left", (21, 22)),
    ((21, 22), "left", (20, 22)), ((20, 22), "left", (16, 22)),
    ((16, 22), "left", (14, 22)), ((14, 22), "left", (9, 21)),
    ((9, 21), "up", (9, 20)), ((9, 20), "right", (14, 20)),
    ((14, 20), "up", (14, 19)), ((14, 19), "right", (15, 19)),
    ((15, 19), "up", (15, 18)), ((15, 18), "up", (15, 17)),
    ((15, 17), "up", (15, 16)), ((15, 16), "up", (15, 15)),
    ((15, 15), "up", (15, 14)), ((15, 14), "up", (15, 13)),
    ((15, 13), "up", (15, 12)), ((15, 12), "left", (14, 12)),
    ((14, 12), "up", (14, 11)), ((14, 11), "up", (12, 10)),
    ((12, 10), "up", (12, 9)), ((12, 9), "right", (13, 9)),
    ((13, 9), "right", (14, 9)), ((14, 9), "right", (15, 9)),
    ((15, 9), "right", (16, 9)), ((16, 9), "down", (16, 10)),
    ((16, 10), "right", (17, 12)), ((17, 12), "down", (17, 13)),
    ((17, 13), "right", (18, 13)), ((18, 13), "down", (18, 14)),
    ((18, 14), "down", (18, 15)), ((18, 15), "down", (18, 16)),
    ((18, 16), "down", (20, 17)), ((20, 17), "right", (21, 17)),
    ((21, 17), "right", (22, 17)), ((22, 17), "up", (22, 16)),
    ((22, 16), "right", (23, 16)), ((23, 16), "right", (24, 16)),
    ((24, 16), "up", (24, 15)), ((24, 15), "up", (24, 14)),
    ((24, 14), "up", (24, 13)), ((24, 13), "up", (24, 12)),
    ((24, 12), "up", (24, 11)), ((24, 11), "up", (24, 10)),
    ((24, 10), "up", (24, 9)), ((24, 9), "left", (23, 9)),
    ((23, 9), "left", (22, 9)), ((22, 9), "up", (22, 8)),
    ((22, 8), "up", (22, 7)), ((22, 7), "up", (22, 6)),
    ((22, 6), "up", (22, 5)), ((22, 5), "right", (23, 5)),
    ((23, 5), "right", (24, 5)), ((24, 5), "right", (25, 5)),
    ((25, 5), "right", (26, 5)), ((26, 5), "right", (27, 5)),
]


@case("birth-island-deoxys-puzzle")
def birth_island_deoxys_puzzle(s):
    """Only the landing and party are fixtures: walk the eleven original
    approaches under their caps, then capture the level-30 event mon."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100, moves=["PSYCHIC"])
    g.cmd(cmd="give_item", item="MASTER_BALL", qty=1)
    g.cmd(cmd="warp", map="BirthIsland_Exterior", x=15, y=13)
    g.step(20)
    approaches = [((15, 13), "up"), ((12, 14), "left"), ((15, 9), "up"),
                  ((19, 13), "down"), ((13, 11), "left"), ((17, 11), "right"),
                  ((15, 13), "down"), ((12, 14), "left"), ((18, 14), "right"),
                  ((15, 14), "down"), ((15, 11), "up")]
    coords = [(15, 12), (11, 14), (15, 8), (19, 14), (12, 11), (18, 11),
              (15, 14), (11, 14), (19, 14), (15, 15), (15, 10)]
    for stage, (approach, direction) in enumerate(approaches):
        g.nav_to(*approach)
        g.face(direction)
        g.tap("a")
        if stage < 10:
            g.step(24)
            require(g_saved_var(g, s, "VAR_DEOXYS_INTERACTION_NUM") == stage + 1,
                    f"stage {stage + 1} advances with actual walking steps")
            rock = g.npc_at(*coords[stage + 1])
            require(rock and rock["script"] == "BirthIsland_Exterior_EventScript_Triangle",
                    "the rock moves to its original destination")
    for _ in range(250):
        if g.st()["mode"] == "battle":
            break
        g.step(8)
    require(g.st()["mode"] == "battle", "the destruction and approach start the encounter")
    s.observe("eleven-touch route completed through normal walking")
    g.catch_mon(ball="MASTER_BALL", weaken=False)
    for _ in range(600):
        st = g.st()
        if st.get("dtext") or st.get("script") or st.get("locked"):
            g.tap("a")
            g.step(8)
        else:
            break
    g.save()
    saved = json.loads(s.save.read_text())
    deoxys = next((m for m in saved["party"] if m["species"] == "DEOXYS"), None)
    require(deoxys and deoxys["level"] == 30 and deoxys["modern_fateful_encounter"],
            "the actual capture preserves the level and event metadata")
    require("FLAG_FOUGHT_DEOXYS" in saved["flags"], "capture takes the original fought branch")
    require("FLAG_DEOXYS_FLEW_AWAY" not in saved["flags"], "capture is distinct from knocking it out")
    s.observe("original event mon captured")


@case("mt-ember-password-and-ruby-path")
def mt_ember_password_and_ruby_path(s):
    """Celio's request is the fixture. Hearing the password, fighting both
    digging grunts, their departure and entering the cave use normal input."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100, moves=["PSYCHIC"])
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", value=4)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_MT_EMBER_EXTERIOR", value=1)
    g.cmd(cmd="warp", map="MtEmber_Exterior", x=38, y=44)
    g.step(20)
    g.face("up")
    g.d.press("up")
    g.step(20)
    require(g.st().get("script") == "MtEmber_Exterior_EventScript_RocketPasswordScene",
            "walking onto the row starts the original password scene")

    def settle():
        texts = []
        for _ in range(3000):
            st = g.st()
            texts.extend(t for t in (st.get("dtext") or []) if t not in texts)
            if g.in_battle_chain(st):
                g.tap("a")
                g.step(12)
            elif st.get("dtext") or st.get("script") or st.get("locked"):
                g.tap("a")
                g.step(6)
            else:
                return " ".join(texts)
        raise AssertionError("the Mt. Ember scene never returned the field")

    require("GOLDEEN" in settle(), "the first password is actually spoken")
    require(g_saved_var(g, s, "VAR_MAP_SCENE_MT_EMBER_EXTERIOR") == 2,
            "the password scene finishes before recording it")
    s.observe("first password heard through the original scene")
    for x, tid in [(41, "TEAM_ROCKET_GRUNT_43"), (42, "TEAM_ROCKET_GRUNT_44")]:
        g.nav_to(x, 41)
        g.face("up")
        g.tap("a")
        settle()
        g.save()
        require(tid in json.loads(s.save.read_text())["defeated_trainers"],
                f"{tid}'s actual battle was won")
    require(g.npc_at(41, 40) is None and g.npc_at(42, 40) is None,
            "both grunts depart after the second battle")
    g.nav_to(42, 40)
    g.face("up")
    g.d.press("up")
    g.step(120)
    require(g.st()["map"] == "MtEmber_RubyPath_1F", "the cave can now be entered")
    s.observe("both battles finished and the Ruby Path entered")


@case("selphy-rescue-and-request")
def selphy_rescue_and_request(s):
    """Original Lost Cave rescue, escort home, then her original request and
    butler reward. Setup supplies a battle-ready lead and the cave landing;
    scene progression, battles and conversations use normal input."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100, moves=["PSYCHIC"])
    g.cmd(cmd="warp", map="FiveIsland_ResortGorgeous_House", x=4, y=5)
    g.step(20)
    require(g.npc_at(4, 4) is None, "entering her house cannot rescue Selphy")
    g.save()
    require("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" in json.loads(s.save.read_text())["flags"],
            "she is still lost")
    g.cmd(cmd="warp", map="FiveIsland_LostCave_Room10", x=5, y=8)
    g.step(20)
    saw_battle = False

    def settle(rescue=False):
        nonlocal saw_battle
        for _ in range(3000):
            st = g.st()
            if g.in_battle_chain(st):
                saw_battle = True
                g.tap("a")
                g.step(12)
            elif st.get("dtext") or st.get("script") or st.get("locked"):
                g.tap("a")
                g.step(6)
            elif st["mode"] == "warp":
                g.step(8)
            elif not rescue or (st["map"] == "FiveIsland_ResortGorgeous"
                                and "FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in st["flags"]):
                return st
            else:
                g.step(8)
        raise AssertionError("Selphy's scene never returned the field")

    settle(rescue=True)
    g.save()
    saved = json.loads(s.save.read_text())
    require(saw_battle and "LADY_SELPHY" in saved["defeated_trainers"], "the rescue battle was played")
    require("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY" not in saved["flags"], "she is now home")
    require(dict(saved["vars"]).get("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS") == 2,
            "the escort and door animation finished")
    require((g.st()["x"], g.st()["y"]) == (39, 10), "her original warp landing")
    s.observe("Selphy rescued through battle and escorted home")
    g.cmd(cmd="warp", map="FiveIsland_ResortGorgeous_House", x=4, y=5)
    g.step(20)
    require(g.npc_at(4, 4) is not None, "now she is home")
    g.face("up")
    g.tap("a")
    settle()
    g.save()
    saved = json.loads(s.save.read_text())
    wanted = dict(saved["vars"]).get("VAR_RESORT_GORGEOUS_REQUESTED_MON", 0)
    require(0 < wanted < 387, "the original special sampled a seen species")
    names = json.loads((ROOT / "assets" / "pokedex.json").read_text())["species"]
    species = names[wanted]["name"]
    g.cmd(cmd="give_pokemon", species=species, level=5, moves=["TACKLE"])
    before = sum(int(slot.rpartition("x")[2]) for slot in g.st()["bag"])
    g.face("up")
    g.tap("a")
    settle()
    g.save()
    saved = json.loads(s.save.read_text())
    after = sum(int(slot.rpartition("x")[2]) for slot in g.st()["bag"])
    require(after == before + 1, "the butler gave exactly one preselected reward")
    require(dict(saved["vars"]).get("VAR_RESORT_GORGEOUS_REQUESTED_MON") == 0,
            "the request was fulfilled")
    g.face("up")
    g.tap("a")
    settle()
    require(sum(int(slot.rpartition("x")[2]) for slot in g.st()["bag"]) == after,
            "this visit cannot repeat the reward")
    s.observe("original request fulfilled and butler rewarded once")


@case("five-island-togepi-egg")
def five_island_togepi_egg(s):
    """Original egg gentleman scene: max friendship, party space, return
    promise and a real unhatched gift. Save seeding supplies only the initial
    friendship fixture; all conversations and receipt use normal inputs."""
    g = s.g
    g.cmd(cmd="give_pokemon", species="RATTATA", level=5, moves=["TACKLE"])
    g.cmd(cmd="warp", map="FiveIsland_WaterLabyrinth", x=14, y=12)
    g.step(20)
    g.wait("control_ready", 400)

    def friendship_fixture(value):
        nonlocal g
        g.save()
        saved = json.loads(s.save.read_text())
        s.stop_game()
        saved["party"][0]["friendship"] = value
        s.save.write_text(json.dumps(saved))
        s.boot(reload=True)
        g = s.g

    def talk():
        g.face("up")
        g.tap("a")
        for _ in range(600):
            st = g.st()
            if st.get("dtext") or st.get("script") or st.get("locked"):
                g.tap("a")
                g.step(6)
            else:
                return st
        raise AssertionError("the egg gentleman's scene never ended")

    friendship_fixture(254)
    talk()
    require("FLAG_GOT_TOGEPI_EGG" not in g.st()["flags"], "254 friendship cannot receive the egg")
    friendship_fixture(255)
    while len(g.st()["party"]) < 6:
        g.cmd(cmd="give_pokemon", species="RATTATA", level=5, moves=["TACKLE"])
    talk()
    require("FLAG_NO_ROOM_FOR_TOGEPI_EGG" in g.st()["flags"], "full party records the return promise")
    g.save()
    saved = json.loads(s.save.read_text())
    s.stop_game()
    saved["party"] = saved["party"][:1]
    saved["party"][0]["friendship"] = 0  # returning does not recheck friendship
    s.save.write_text(json.dumps(saved))
    s.boot(reload=True)
    g = s.g
    talk()
    g.save()
    saved = json.loads(s.save.read_text())
    eggs = [m for m in saved["party"] if m["species"] == "TOGEPI"]
    require(len(eggs) == 1 and eggs[0]["is_egg"], "the gift is a real TOGEPI egg")
    require(eggs[0]["met_level"] == 0 and eggs[0]["language"] == 1, "original CreateEgg metadata")
    require("TOGEPI" not in saved["dex_caught"], "the egg does not register as caught")
    talk()
    g.save()
    saved = json.loads(s.save.read_text())
    require(sum(m["species"] == "TOGEPI" for m in saved["party"]) == 1, "the gift cannot repeat")
    s.observe("original friendship and room gates, then a single saved TOGEPI egg")


@case("m35-sapphire-and-machine")
def m35_sapphire_and_machine(s):
    """M1089: the post-game's second gem — DOTTED HOLE's SAPPHIRE, GIDEON's
    warehouse, and CELIO's Network Machine (the switch that lifts Cerulean
    Cave's gate, M1087's other half).

    Station by station, all of it the ROM's own scripts:

      * **Ruin Valley (24,24) → the Dotted Hole.**  The braille door is a wall
        whose only approach is (24,25), and its gate is CUT
        (`FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE`): a party that cannot cut it is
        refused and the press into the wall does not warp; with a cutter in the
        party the door opens and the step through drops the player at 1F's
        (6,9).
      * **The pits.**  Four falls and the Sapphire Room
        (`SixIsland_DottedHole_*/map.json`): 1F (6,5) → B1F (6,7);
        B1F (6,1) → B2F (6,7); B2F (1,5) → B3F (6,7); B3F (11,5) →
        B4F (6,7); B4F (6,9) → SapphireRoom (5,9) — each landing is the
        destination warp's own tile.
      * **The gem and the thief**
        (`SixIsland_DottedHole_SapphireRoom/scripts.inc:1-55`): the pickup
        box, the thief's drop-in, his taunt, and
        `…_Text_SellToTeamRocketTellPassword` — "Yes, nah, CHANSEY" — with
        `setflag FLAG_LEARNED_YES_NAH_CHANSEY` at the scene's end.  The gem
        never reaches the bag: he takes it.
      * **The way out**: the room's stair at (11,7) up to 1F (13,5), the
        south ledge hop at (13,7), and 1F's arrow mat at (6,9) back to Ruin
        Valley.
      * **Five Island's Rocket Warehouse** (`FiveIsland_Meadow` (12,21)):
        the password is the door's own gift, and the maze is the layout's spin
        arrows.  GIDEON (`SCIENTIST_GIDEON`, (27,4)) falls and drops the
        SAPPHIRE — `…_EventScript_DefeatedGideon`'s `setflag
        FLAG_RECOVERED_SAPPHIRE` + `giveitem ITEM_SAPPHIRE`
        (`FiveIsland_RocketWarehouse/scripts.inc:55-60`).
      * **CELIO** (`OneIsland_PokemonCenter_1F/scripts.inc:203-260`), from the
        state m34's RAINBOW PASS leaves (`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_
        CENTER_1F` 5): `…_GiveCelioSapphire` hands the gem over, runs the
        machine scene, and ends on `special SetPostgameFlags` +
        `FLAG_SYS_CAN_LINK_WITH_RS` + `FLAG_HIDE_CERULEAN_CAVE_GUARD` +
        `FLAG_HIDE_LORELEI_IN_HER_HOUSE` + the scene var 6 + `special
        InitRoamer` (the beast follows VAR_STARTER_MON; CHARMANDER means SUICUNE).
      * **The payoff**: Cerulean City's cave mouth — the walk that M1087's
        `cerulean-cave-guard` case cannot make until this flag is up.

    Documented setup, and where the port is not the cartridge yet (M1089's
    notes carry these):

      * The Icefall chamber is entered at its approach tile; ordinary walking
        starts Lorelei's original poacher scene and TRAINER_TEAM_ROCKET_GRUNT_45.
        Only the last dialogue after the battle and departures may set
        FLAG_HIDE_RUIN_VALLEY_SCIENTIST and reveal Lorelei at home.
      * The door runs its original YES/NO and braille page; the badge-gated
        CUT action is selected separately from the cutter's party menu.
      * GIDEON gives exactly one SAPPHIRE through his original defeat script.


    Everything else is real input: sixty-odd maze steps, the fights, and
    CELIO's boxes."""
    g = s.g
    # ── documented setup ────────────────────────────────────────────────
    # The fighter (the warehouse's trainer row is L30s); the scene var m34's
    # hand-over leaves; the scientist's own flag (see the docstring).  The
    # party's CUT mon comes later — station ① drives the door's gate with a
    # party that *cannot* cut it first.
    g.cmd(cmd="give_pokemon", species="MEWTWO", level=100,
          moves=["PSYCHIC", "ICE_BEAM", "THUNDERBOLT", "FLAMETHROWER"])
    g.cmd(cmd="warp", map="FourIsland_IcefallCave_Back", x=12, y=19)
    g.step(16)
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" not in g.st()["flags"],
            "entering the chamber must not skip Lorelei's scene")
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F",
          value=5)

    def settle(budget=3000):
        """Page whatever is up out and hand the field back: boxes with A, a
        nested page with B, and any battle the step started with A."""
        for _ in range(budget):
            st = g.st()
            mode = st.get("mode")
            if mode == "dialog":
                g.tap("a")
                continue
            if mode in ("menu", "name", "evolution", "warp"):
                g.d.press("b")
                g.step(6)
                continue
            if g.in_battle_chain(st):
                fight()
                continue
            if st.get("script") or st.get("locked"):
                g.tap("a")  # waitbuttonpress may have no dialogue box
                g.step(6)
                continue
            return st
        raise AssertionError(f"the field never came back: {g.pos()}")

    def fight(iters=12000):
        """Mash A through a trainer battle (FIGHT + the lead's first move), and
        step the cursor to the next slot when that move runs dry — a long fight
        spends one move's PP and then answers "There's no PP left for this
        move!" forever (the rotation `league_endgame` uses)."""
        force_a = False
        dry = 0
        for _ in range(iters):
            st = g.st()
            mode = st.get("mode")
            if mode in ("battle", "dbattle"):
                msg = (st.get("battle") or {}).get("msg", "") or ""
                if "PP left" in msg and not force_a:
                    dry += 1
                    moves_n = max(1, len(st["party"][0]["moves"]))
                    g.battle_move_to(dry % moves_n)
                    force_a = True
                else:
                    g.tap("a")
                    g.step(6)
                    force_a = False
            elif mode in ("encounter", "sight", "trainer_intro"):
                g.step(10)
            elif mode in ("dialog", "evolution"):
                g.tap("a")
            else:
                if mode != "credits":
                    g.wait("control_ready", 600, must=False)
                return

    # Walk the scene trigger, play its battle and finish the rocket exits.
    g.nav_to(12, 18)
    settle()
    st = g.st()
    g.save()
    require("TEAM_ROCKET_GRUNT_45" in json.loads(s.save.read_text()).get("defeated_trainers", []),
            "the poacher battle was played")
    require("FLAG_HIDE_RUIN_VALLEY_SCIENTIST" in st["flags"], "the scene's final line unlocks Ruin Valley")
    require(dict(json.loads(s.save.read_text()).get("vars", [])).get("VAR_MAP_SCENE_ICEFALL_CAVE_BACK") == 1, "Lorelei's scene finished")

    def walk_to(x, y, tries=90, avoid_grass=False):
        """The port's own planner, for the stretches that are plain floor."""
        for _ in range(6):
            try:
                g.nav_to(x, y, tries=tries, avoid_grass=avoid_grass)
            except AssertionError:
                st = settle()
                if (st["x"], st["y"]) == (x, y):
                    return st
                continue
            st = settle()
            if (st["x"], st["y"]) == (x, y):
                return st
        raise AssertionError(f"the walk to ({x},{y}) never landed: {g.pos()}")

    def idle(st):
        return (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked"))

    def page_all(stop, budget=4000, label=""):
        """Leaning on A: the boxes accumulate and `stop(st, texts)` says when
        the scene is over (the field back, no script, and whatever the scene's
        own last box was)."""
        texts: list[str] = []
        for _ in range(budget):
            st = g.st()
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            if stop(st, texts):
                return st, texts
            mode = st.get("mode")
            if mode == "dialog":
                g.tap("a")
            elif mode in ("menu", "name", "evolution", "warp"):
                g.d.press("b")
                g.step(6)
            else:
                g.step(6)
        raise AssertionError(f"the scene never settled ({label}): {g.pos()} "
                             f"{g.st().get('script')!r}")

    def walk_maze():
        """Press the warehouse's spin-tile maze step by step: every landing is
        checked, because the chain the arrows leave is the proof the model of
        the layout is right (a spin tile sends the player on, `MB_STOP_SPINNING`
        stops the ride)."""
        for i, (stand, pad, want) in enumerate(WAREHOUSE_MAZE):
            settle()
            st = g.st()
            require((st["x"], st["y"]) == stand,
                    f"maze step {i}: standing at {g.pos()}, the row wants "
                    f"{stand}")
            for _ in range(4):
                g.face(pad)
                g.d.press(pad)
                g.step(20)
                last, still = None, 0
                for _ in range(40):
                    settled = settle()
                    here = (settled["x"], settled["y"])
                    if here == last:
                        still += 1
                        if still >= 3:
                            break
                    else:
                        still, last = 0, here
                    g.step(8)
                st = g.st()
                if (st["x"], st["y"]) == want:
                    break
            require((st["x"], st["y"]) == want,
                    f"maze step {i}: {stand} --{pad}--> "
                    f"{(st['x'], st['y'])}, expected {want} (the spin chain)")

    # ── ① the braille door and the Dotted Hole's mouth ─────────────────
    g.cmd(cmd="warp", map="SixIsland_RuinValley", x=24, y=26)
    g.step(20)
    g.wait("control_ready", 400)
    require(g.st()["map"] == "SixIsland_RuinValley",
            f"Ruin Valley's own floor: {g.pos()}")
    require(g.npc_at(24, 25) is None,
            "the setup's own flag cleared the door's approach tile")

    def knock_on_the_door(budget=900):
        """Examine the door's dots through its original YES/NO and braille scene."""
        walk_to(24, 25)
        g.face("up")
        g.d.press("a")
        g.step(20)
        texts: list[str] = []
        for _ in range(budget):
            st = g.st()
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            if st["mode"] == "dialog":
                g.tap("a")
                continue
            if st["mode"] in ("menu", "name", "evolution", "warp"):
                g.d.press("b")
                g.step(6)
                continue
            if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if st.get("script") or st.get("locked"):
                g.tap("a")
            g.step(6)
        require(not st.get("script") and not st.get("locked"), "door scene did not finish")
        return " ".join(" ".join(texts).split()), st

    # ①a the gate is CUT: the party that does not know it gets the refusal and
    # the door stays shut (the wall holds the press, so the warp never fires).
    door_text, _ = knock_on_the_door()
    g.save()
    saved = json.loads(s.save.read_text())
    require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" not in g.st()["flags"],
            f"the door cannot open without CUT: {door_text[:200]!r}")
    for _ in range(8):
        if g.st()["map"] != "SixIsland_RuinValley":
            break
        g.face("up")
        g.d.press("up")
        g.step(24)
    require(g.st()["map"] == "SixIsland_RuinValley",
            f"…and the hole is not entered behind it: {g.pos()}")
    s.observe("the braille door refuses a party that cannot cut it")

    # ①b …and the CUT mon the errand needs (documented setup: the case's party
    # is a fighter and a cutter).
    g.cmd(cmd="give_pokemon", species="SENTRET", level=5, moves=["CUT"])
    door_text, _ = knock_on_the_door()
    require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" not in g.st()["flags"],
            "examining the dots never cuts the door, even with CUT in the party")
    g.cmd(cmd="set_flag", name="FLAG_BADGE02_GET", value=True)
    g.party_lead(1)
    g.face("up")
    pick_field_move(g, "CUT")
    g.step(240)
    g.wait("control_ready", 400)
    require("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE" in g.st()["flags"],
            "the CUT field move opens the door after its show-mon effect")
    g.party_lead(1)  # restore the fighter for the warehouse
    s.observe("the original braille scene followed by the party-menu CUT action")

    for _ in range(20):
        if g.st()["map"] == "SixIsland_DottedHole_1F":
            break
        g.face("up")
        g.d.press("up")
        g.step(24)
        g.wait("control_ready", 400, must=False)
    st = g.st()
    require(st["map"] == "SixIsland_DottedHole_1F" and (st["x"], st["y"]) == (6, 9),
            f"the hole's own landing: {g.pos()}")
    s.observe("into the Dotted Hole at 1F (6,9)")

    # ── ② the pits, down to the Sapphire Room ──────────────────────────
    for dest, pit, landing in PIT_HOPS:
        st = g.st()
        require(st["map"] != dest,
                f"the pit at {pit} was already behind us: {g.pos()}")
        require(st["map"].startswith("SixIsland_DottedHole_"),
                f"the pit at {pit} is a hole of the floors above: {g.pos()}")
        # the pit tile is a warp, and `nav_to`'s warp-tile goal is the ride
        # itself: the walk lands the player on `dest`'s own warp tile
        g.nav_to(pit[0], pit[1], tries=120, item=None)
        for _ in range(200):
            if g.st()["map"] != st["map"]:
                break
            g.step(8)
        st = settle()
        require(st["map"] == dest, f"the pit at {pit} never dropped: {g.pos()}")
        require((st["x"], st["y"]) == landing,
                f"{dest}'s own landing tile: {g.pos()}, expected {landing}")
    s.observe("the four falls land on the Sapphire Room's own tile (5,9)")

    # ── ③ the gem and the thief ────────────────────────────────────────
    settle()
    walk_to(7, 8)
    g.face("up")
    g.d.press("a")
    st, thief_texts = page_all(
        # The scene is over when the field is back, the password has been said
        # *and* the thief is off the map again: the walk back from the shaft is
        # a task of its own, and the field reads idle while it plays (the box
        # that carries the password is the last one before his exit).
        lambda st, texts: idle(st)
        and any("Yes, nah, CHANSEY" in t for t in texts)
        and not g.d.npcs(),
        label="the thief's scene")
    text = " ".join(" ".join(thief_texts).split())
    require("found a SAPPHIRE" in text, f"the pickup's own box: {text[:200]!r}")
    require("tailing you" in text, f"the thief's taunt: {text[:260]!r}")
    require("Yes, nah, CHANSEY" in text,
            f"`…_Text_SellToTeamRocketTellPassword`: {text[:400]!r}")
    require(s.qty("SAPPHIRE") == 0, "the gem never reaches the bag")
    g.save()
    saved = json.loads(s.save.read_text())
    for flag in ("FLAG_HIDE_SAPPHIRE", "FLAG_LEARNED_YES_NAH_CHANSEY"):
        require(flag in saved.get("flags", []),
                f"the scene's own write: {flag}")
    require(not any(n.get("script") == "SixIsland_DottedHole_SapphireRoom_"
                    "EventScript_Sapphire" for n in g.d.npcs()),
            "the gem's own `removeobject` left its tile")
    require(not any((n.get("x"), n.get("y")) == (5, 9) for n in g.d.npcs()),
            "…and the thief is gone from the shaft he slid down")
    s.observe("the gem stolen and the password blurted")

    # ── ④ the way out: the stair, the ledge, the arrow mat ─────────────
    walk_to(11, 8)
    g.nav_to(11, 7, tries=60)
    for _ in range(120):
        if g.st()["map"] != "SixIsland_DottedHole_SapphireRoom":
            break
        g.step(6)
    st = g.st()
    require(st["map"] == "SixIsland_DottedHole_1F",
            f"the room's own stair: {g.pos()}")
    require((st["x"], st["y"]) in ((13, 4), (13, 5)),
            f"…lands in 1F's east pocket: {g.pos()}")
    # the pocket's mouth is the south ledge row at (13,7): stand above it and
    # hop (MB_JUMP_SOUTH carries two tiles)
    walk_to(13, 6)
    g.face("down")
    g.d.press("down")
    g.step(36)
    g.wait("control_ready", 600, must=False)
    st = settle()
    require((st["x"], st["y"]) == (13, 8),
            f"the ledge hop lands at (13,8): {g.pos()}")
    walk_to(6, 8)
    for _ in range(20):
        if g.st()["map"] == "SixIsland_RuinValley":
            break
        g.face("down")
        g.d.press("down")
        g.step(24)
        g.wait("control_ready", 400, must=False)
    require(g.st()["map"] == "SixIsland_RuinValley",
            f"1F's arrow mat back to the valley: {g.pos()}")
    s.observe("out of the Dotted Hole the way the room's own stairs go")

    # ── ⑤ Five Island: the warehouse, the maze, GIDEON ─────────────────
    g.cmd(cmd="warp", map="FiveIsland_Meadow", x=12, y=22)
    g.step(20)
    g.wait("control_ready", 400)
    require(g.st()["map"] == "FiveIsland_Meadow",
            f"the meadow's own floor: {g.pos()}")
    for _ in range(20):
        if g.st()["map"] == "FiveIsland_RocketWarehouse":
            break
        g.face("up")
        g.d.press("up")
        g.step(24)
        g.wait("control_ready", 400, must=False)
    st = g.st()
    require(st["map"] == "FiveIsland_RocketWarehouse",
            f"the warehouse's own door (the password is the thief's gift): "
            f"{g.pos()}")
    require((st["x"], st["y"]) == (24, 25),
            f"…and its own landing tile: {g.pos()}")
    settle()
    s.observe("into the Rocket Warehouse on the blurted password")

    walk_maze()
    st = g.st()
    require((st["x"], st["y"]) == (27, 5),
            f"the maze's own end, under GIDEON: {g.pos()}")
    g.face("up")
    g.d.press("a")
    g.step(20)
    fight()
    st, gideon_texts = page_all(lambda st, texts: idle(st),
                                label="GIDEON's defeat")
    gideon = " ".join(" ".join(gideon_texts).split())
    require("SAPPHIRE" in gideon,
            f"`…_Text_GideonPostBattle` + the gem's own box: {gideon[:300]!r}")
    g.save()
    saved = json.loads(s.save.read_text())
    require("SCIENTIST_GIDEON" in saved.get("defeated_trainers", []),
            f"the battle that has to be won: "
            f"{[t for t in saved.get('defeated_trainers', []) if 'GIDEON' in t]}")
    require("FLAG_RECOVERED_SAPPHIRE" in st["flags"],
            "`…_EventScript_DefeatedGideon`'s own `setflag "
            "FLAG_RECOVERED_SAPPHIRE`")
    require(s.qty("SAPPHIRE") == 1, "GIDEON gives one SAPPHIRE, once")
    s.observe("GIDEON down, the SAPPHIRE in the bag")

    # ── ⑥ CELIO and the Network Machine ────────────────────────────────
    before = s.qty("SAPPHIRE")
    g.cmd(cmd="warp", map="OneIsland_PokemonCenter_1F", x=15, y=7)
    g.step(30)
    g.wait("control_ready", 400)
    require(g.st()["map"] == "OneIsland_PokemonCenter_1F",
            f"CELIO's own counter: {g.pos()}")
    # CELIO stands at (15,6) behind the counter; the talk is the A press with
    # the player facing him.
    g.face("up")
    g.d.press("a")
    g.step(20)
    st, celio_texts = page_all(
        # the scene's own tail: the flag it raises and the field back
        lambda st, texts: idle(st)
        and "FLAG_HIDE_CERULEAN_CAVE_GUARD" in st["flags"],
        budget=6000, label="CELIO's scene")
    celio = " ".join(" ".join(celio_texts).split())
    require("handed the SAPPHIRE to CELIO" in celio,
            f"`…_Text_HandedSapphireToCelio`: {celio[:260]!r}")
    require("linked up with LANETTE" in celio,
            f"`…_Text_LinkedUpWithLanette`: {celio[:400]!r}")
    require("Network Machine is fully operational" in celio,
            f"the machine's own line: {celio[:400]!r}")
    require(s.qty("SAPPHIRE") == before - 1,
            f"`removeitem ITEM_SAPPHIRE` (the scene consumes the gem it was "
            f"handed: {before} -> {s.qty('SAPPHIRE')})")
    flags = g.st()["flags"]
    for flag in ("FLAG_SYS_CAN_LINK_WITH_RS", "FLAG_HIDE_CERULEAN_CAVE_GUARD",
                 "FLAG_HIDE_LORELEI_IN_HER_HOUSE"):
        require(flag in flags, f"the scene's own {flag} is not up")
    g.save()
    saved = json.loads(s.save.read_text())
    scene_var = dict(saved.get("vars", [])).get(
        "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F")
    require(scene_var == 6, f"the scene's own var: {scene_var}, expected 6")
    require("sapphire_given" in saved.get("story_flags", []),
            "the scene ran to its end")
    roamer = saved.get("roamer")
    require(isinstance(roamer, dict) and roamer.get("active"),
            f"`special InitRoamer` (the beast the machine's scene unleashes): "
            f"{roamer}")
    require(roamer.get("level") == 50, f"a level-50 beast: {roamer}")
    s.observe("CELIO's machine linked to HOENN; the beast roams")

    # ── ⑦ the payoff: Cerulean Cave's gate is the guard's body ─────────
    g.cmd(cmd="warp", map="CeruleanCity", x=3, y=13)
    g.step(16)
    require(g.st()["map"] == "CeruleanCity", f"the city's own street: {g.pos()}")
    reached = None
    try:
        g.nav_to(1, 12, tries=20)
        reached = g.pos()
    except AssertionError as blocked:
        reached = f"blocked: {blocked}"
    require(isinstance(reached, tuple) and reached[0] == "CeruleanCave_1F",
            f"the mouth M1087's case leaves shut is open now: {reached}")
    s.observe("the cave mouth the machine's flag opens")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--only", help="comma-separated case IDs")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--probes", action="store_true",
                    help="run the known-gap probes (expected failures) instead of the suite")
    ap.add_argument("--output", type=Path,
                    help="new evidence directory (default under the checkout's tmp/)")
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--calibrate", action="store_true",
                    help="mutate the Viridian POTION expectation from 1 to 2; "
                         "runs that single case — it must fail")
    args = ap.parse_args()
    if args.list:
        for section, table in (("cases", CASES), ("probes", PROBES)):
            for name in table:
                print(f"{name}{'  [probe]' if section == 'probes' else ''}")
        return 0
    if args.repeat < 1:
        ap.error("--repeat must be positive")
    table = PROBES if args.probes else CASES
    selected = args.only.split(",") if args.only else list(table)
    if args.calibrate:
        selected = ["viridian-itemball-potion-once-reload"]
    if len(set(selected)) != len(selected):
        ap.error("duplicate case ID")
    for name in selected:
        if name not in table:
            ap.error(f"unknown case ID '{name}'")

    # Oracle integrity: pinned pret/pokefirered fixtures must be byte-stable.
    oracle = json.loads((FIXTURES / "oracle.json").read_text())
    for entry in oracle["files"]:
        digest = hashlib.sha256((FIXTURES / entry["fixture"]).read_bytes()).hexdigest()
        require(digest == entry["sha256"],
                f"oracle fixture changed: {entry['fixture']}")

    output = args.output or new_run_dir("frlg-content-")
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory to preserve evidence")
    output.mkdir(parents=True, exist_ok=True)

    results = []
    start = time.monotonic()
    for attempt in range(1, args.repeat + 1):
        for name in selected:
            print(f"== {name} attempt {attempt}", flush=True)
            s = Session(output / f"{name}-{attempt}")
            began = time.monotonic()
            result = {"id": name, "attempt": attempt, "status": "pass"}
            try:
                s.boot()
                if args.calibrate:
                    # calibration: same real interaction, wrong expectation
                    viridian_itemball(s, expected_qty=2)
                else:
                    table[name](s)
                s.observe("final")
            except Exception as error:
                result.update(status="fail", error=f"{type(error).__name__}: {error}")
                if s.g:
                    try:
                        s.observe("failure")
                    except Exception as capture_error:
                        result["capture_error"] = str(capture_error)
            finally:
                s.close()
            result["wall_seconds"] = round(time.monotonic() - began, 3)
            results.append(result)
            print(json.dumps(result), flush=True)

    report = {
        "oracle_commit": oracle["commit"],
        "oracle_repository": oracle["repository"],
        "engine_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip(),
        "calibration": args.calibration if hasattr(args, "calibration") else args.calibrate,
        "setup": "fresh headless overworld, documented debug setup (warp/give_item/"
                 "set_money), real-input navigation and interaction",
        "wall_seconds": round(time.monotonic() - start, 3),
        "results": results,
    }
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Report: {output / 'report.json'}")
    return int(any(r["status"] != "pass" for r in results))


if __name__ == "__main__":
    raise SystemExit(main())
