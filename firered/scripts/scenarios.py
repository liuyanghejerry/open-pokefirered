#!/usr/bin/env python3
"""Scenario-driven subsystem, side-quest, and post-game (二周目) regression suite for open-pokefirered.

Modeled on open-pokered's scripts/scenarios.py:
- s01–s11: Fast subsystem scenarios (seeding, wild run/win/catch, blackout,
           save roundtrip, START/Party/Options menus, NPCs, forced faint switch).
- s12–s15: Kanto & Sevii optional side-quest storylines (Fossils & Fighting Dojo,
           Bike/Rods/5 Oak's Aides & Binoculars, Celadon Eevee/Kanto+National
           Diplomas/Coin Case/Copycat Mimic/Mr. Psychic/Route 16 Snorlax &
           Itemfinder Leftovers & HM02, Move Deleter/Name Rater/Move Maniac/
           Cape Brink Ultimate Tutor).
- s16–s20: Post-game (二周目) storylines (Cerulean Cave Mewtwo & Power Plant Zapdos,
           Roaming Legendary Beasts starter mapping & persistent-HP capture,
           Tanoby Key 7-boulder reset/unlock & Unown chamber, Mystery Gift
           questionnaire & Birth Island Deoxys / Navel Rock Ho-Oh & Lugia,
           and Elite Four & Champion Round-2 Rematch + 2nd Hall of Fame + CONTINUE).

Usage:
    python3 scripts/scenarios.py --list
    python3 scripts/scenarios.py [--only s01,s12,s20] [--skip s19] [--artifacts DIR]
"""

import argparse
import json
import shutil
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, boot_fresh, give_starter, new_run_dir, require, required_party_input  # noqa: E402
import playthrough_frlg as p  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

SCENARIOS = []
ARTIFACTS_DIR: Path | None = None


def scenario(sid: str, desc: str):
    def deco(fn):
        SCENARIOS.append((sid, desc, fn))
        return fn
    return deco


def _record_evidence(g: Game | None, sid: str):
    if ARTIFACTS_DIR is not None and g is not None:
        ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
        g.cmd(cmd="capture_frame", path=str(ARTIFACTS_DIR / f"{sid}.png"))


def _artifact_path(sid: str) -> Path | None:
    if ARTIFACTS_DIR is None:
        return None
    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
    return ARTIFACTS_DIR / f"{sid}.png"


def _find_walk_pair(g: Game, preferred="g.") -> tuple[tuple[int, int], tuple[int, int]]:
    grid = g.grid()
    rows = grid["grid"]
    w, h = grid["w"], grid["h"]
    blocked_npcs = {(n["x"], n["y"]) for n in g.d.npcs()}
    for ch in preferred:
        for y in range(1, h - 1):
            for x in range(1, w - 2):
                if rows[y][x] == ch and rows[y][x + 1] == ch:
                    if (x, y) not in blocked_npcs and (x + 1, y) not in blocked_npcs:
                        return (x, y), (x + 1, y)
    raise AssertionError(f"no walkable pair ({preferred!r}) on {grid['map']}")


def _step_into_route1_wild_battle(g: Game, map_name: str = "Route1", max_steps: int = 120):
    """Trigger a real wild battle by stepping on actual grass/cave floor tiles."""
    g.cmd(cmd="warp", map=map_name, x=12, y=20)
    g.step(20)
    g.wait("control_ready", 300)
    a, b_tile = _find_walk_pair(g, "g.")
    g.cmd(cmd="warp", map=map_name, x=a[0], y=a[1])
    g.step(20)
    g.wait("control_ready", 300)
    for i in range(max_steps):
        target = b_tile if (i % 2 == 0) else a
        g.nav_to(target[0], target[1], fight=False, avoid_grass=False, tries=30)
        if g.in_battle_chain():
            g.wait("battle", 900)
            return g.battle_state()
    raise AssertionError(f"{map_name} did not trigger a wild battle")


def _open_start_root(g: Game):
    for _ in range(120):
        st = g.st()
        menu = st.get("menu") or {}
        if not menu:
            g.tap("start", gap=8)
            continue
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        require(menu.get("state") == "root", f"expected start root, got: {menu}")
        return menu
    raise AssertionError("START menu never reached unlocked root")


# ── s01–s11: core subsystem scenarios ────────────────────────────────────
@scenario("s01-bag-seed", "give_item populates native bag pockets; get_bag reports exact counts")
def s01_bag_seed(g: Game):
    for item, qty in (("POKE_BALL", 10), ("POTION", 3), ("ULTRA_BALL", 5)):
        g.cmd(cmd="give_item", item=item, qty=qty)
    bag = {row["item"]: row["qty"] for row in g.cmd(cmd="get_bag")}
    require(bag.get("POKE_BALL") == 10, f"expected 10 POKE_BALL: {bag}")
    require(bag.get("POTION") == 3, f"expected 3 POTION: {bag}")
    require(bag.get("ULTRA_BALL") == 5, f"expected 5 ULTRA_BALL: {bag}")
    _record_evidence(g, "s01")


@scenario("s02-party-seed", "give_pokemon appends members in order with leader at slot 0")
def s02_party_seed(g: Game):
    for sp, lv in (("BULBASAUR", 5), ("PIDGEY", 4), ("RATTATA", 3)):
        g.cmd(cmd="give_pokemon", species=sp, level=lv)
    party = g.st()["party"]
    require([m["sp"] for m in party] == ["BULBASAUR", "PIDGEY", "RATTATA"], f"party order: {party}")
    require([m["lv"] for m in party] == [5, 4, 3], f"party levels: {party}")
    _record_evidence(g, "s02")


@scenario("s03-wild-run", "wild battle: RUN escapes cleanly without moving the player")
def s03_wild_run(g: Game):
    g.automatic_repels = False
    give_starter(g, "ZAPDOS", 50)
    _step_into_route1_wild_battle(g)
    here = g.pos()
    g.battle_action("RUN")
    for _ in range(240):
        if not g.in_battle_chain():
            break
        g.tap("a", gap=4)
    g.wait("control_ready", 400)
    require(g.st()["mode"] == "overworld" and g.pos() == here, f"expected {here}, got {g.pos()}")
    _record_evidence(g, "s03")


@scenario("s04-wild-win", "wild battle: defeating wild foe grants experience and returns to field")
def s04_wild_win(g: Game):
    g.automatic_repels = False
    g.cmd(cmd="give_pokemon", species="CHARMANDER", level=12, moves=["EMBER", "SCRATCH"])
    g.save()
    exp0 = json.loads(g.save_path.read_text())["party"][0]["exp"]
    _step_into_route1_wild_battle(g)
    p.road_battle(g, item=None)
    g.wait("control_ready", 400)
    g.save()
    exp1 = json.loads(g.save_path.read_text())["party"][0]["exp"]
    require(exp1 > exp0, f"expected EXP gain: {exp0} -> {exp1}")
    _record_evidence(g, "s04")


@scenario("s05-wild-catch", "throwing Poké Balls from battle BAG catches wild mon into party")
def s05_wild_catch(g: Game):
    g.automatic_repels = False
    g.cmd(cmd="set_flag", name="FLAG_SYS_POKEDEX_GET", value=True)
    give_starter(g, "BULBASAUR", 12)
    g.cmd(cmd="give_item", item="ULTRA_BALL", qty=20)
    b = _step_into_route1_wild_battle(g)
    foe = b["foe"]
    res = g.catch_mon(ball="ULTRA_BALL", balls=20)
    require(res == "caught", f"expected catch, got {res}")
    party = g.st()["party"]
    require(len(party) == 2 and party[1]["sp"] == foe, f"caught mon missing from party: {party}")
    require(g.bag_count("ULTRA_BALL") < 20, "catching must consume at least 1 ball")
    _record_evidence(g, "s05")


@scenario("s06-blackout", "total party KO whites out to heal point with party restored to full HP")
def s06_blackout():
    work = new_run_dir("frlg-s06-")
    try:
        sav = work / "save.json"
        sb = SaveBuilder()
        sb.party_add("MAGIKARP", 2, moves=["SPLASH"])
        sb.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
        sb.position("CeruleanCave_1F", 24, 15)
        sb.write(sav)
        g = Game(save_path=sav, cwd=work, automatic_repels=False)
        try:
            g.wait("control_ready", 400)
            _step_into_route1_wild_battle(g, map_name="CeruleanCave_1F")
            for _ in range(1200):
                st = g.st()
                if st["mode"] == "overworld" and st["map"] == "PalletTown_PlayersHouse_1F" and not st.get("script") and not st.get("locked"):
                    break
                g.tap("a", gap=4)
            st = g.st()
            require(st["map"] == "PalletTown_PlayersHouse_1F", f"expected home respawn: {g.pos()}")
            require(all(m["hp"] == m["max"] for m in st["party"]), f"party must be healed: {st['party']}")
            _record_evidence(g, "s06")
        finally:
            g.close()
    finally:
        shutil.rmtree(work, ignore_errors=True)


@scenario("s07-save-roundtrip", "constructed save -> real START SAVE -> cold reboot restores world")
def s07_save_roundtrip():
    from trainer_tower_playthrough import save_with_menu
    work = new_run_dir("frlg-s07-")
    try:
        sav = work / "save.json"
        sb = SaveBuilder().postgame()
        sb.money(123456)
        sb.coins(777)
        sb.position("SaffronCity", 24, 39)
        sb.write(sav)

        g1 = Game(save_path=sav, cwd=work)
        try:
            g1.wait("control_ready", 400)
            save_with_menu(g1)
            snap1 = (g1.pos(), g1.st()["money"], g1.st()["coins"],
                     [(m["sp"], m["lv"], m["hp"]) for m in g1.st()["party"]],
                     g1.st()["bag"])
        finally:
            g1.close()

        g2 = Game(save_path=sav, cwd=work)
        try:
            g2.wait("control_ready", 400)
            snap2 = (g2.pos(), g2.st()["money"], g2.st()["coins"],
                     [(m["sp"], m["lv"], m["hp"]) for m in g2.st()["party"]],
                     g2.st()["bag"])
            require(snap2 == snap1, f"save roundtrip mismatch:\nbefore={snap1}\nafter={snap2}")
            _record_evidence(g2, "s07")
        finally:
            g2.close()
    finally:
        shutil.rmtree(work, ignore_errors=True)


@scenario("s08-start-menu", "START menu opens POKéMON party screen and EXIT restores overworld")
def s08_start_menu(g: Game):
    g.cmd(cmd="set_flag", name="FLAG_SYS_POKEMON_GET", value=True)
    give_starter(g, "BULBASAUR", 5)
    _open_start_root(g)
    g.menu_action_to("POKéMON")
    g.tap("a", gap=8)
    for _ in range(80):
        menu = g.st().get("menu") or {}
        if menu.get("state") == "party" and not menu.get("locked") and not menu.get("entry"):
            break
        g.step(4)
    require((g.st().get("menu") or {}).get("state") == "party", "Party submenu did not open")
    for _ in range(80):
        menu = g.st().get("menu") or {}
        if menu.get("state") == "root" and not menu.get("locked") and not menu.get("entry"):
            break
        if menu.get("state") == "party" and not menu.get("locked") and not menu.get("entry"):
            g.tap("b", gap=8)
        else:
            g.step(4)
    g.menu_action_to("EXIT")
    g.tap("a", gap=8)
    g.wait("control_ready", 300)
    require(g.st()["mode"] == "overworld", f"EXIT did not restore overworld: {g.st()['mode']}")
    _record_evidence(g, "s08")


@scenario("s09-options", "START -> OPTION toggles text speed and persists across reopen")
def s09_options(g: Game):
    give_starter(g, "BULBASAUR", 5)
    ts0 = g.st()["tspeed"]

    def open_option():
        _open_start_root(g)
        g.menu_action_to("OPTION")
        g.tap("a", gap=8)
        for _ in range(80):
            st = g.st()
            menu = st.get("menu") or {}
            if st.get("option_menu") is not None and not menu.get("locked") and not menu.get("entry"):
                return
            g.step(4)
        raise AssertionError(f"OPTION screen did not open: {g.st().get('menu')}")

    open_option()
    for _ in range(10):
        g.tap("right", gap=8)
        if g.st()["tspeed"] != ts0:
            break
    ts1 = g.st()["tspeed"]
    require(ts1 != ts0, f"text speed did not change from {ts0}")
    for _ in range(60):
        if g.st()["mode"] == "overworld":
            break
        g.tap("b", gap=8)
    require(g.st()["tspeed"] == ts1, f"text speed reverted on exit: {g.st()['tspeed']} != {ts1}")
    open_option()
    require(g.st()["tspeed"] == ts1, "text speed did not persist on reopen")
    for _ in range(60):
        if g.st()["mode"] == "overworld":
            break
        g.tap("b", gap=8)
    _record_evidence(g, "s09")


@scenario("s10-npcs", "get_npcs reports live NPCs with coordinates and scripts on PalletTown")
def s10_npcs(g: Game):
    g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
    g.wait("control_ready", 300)
    npcs = g.d.npcs()
    require(len(npcs) >= 2, f"expected live NPCs on PalletTown: {npcs}")
    for n in npcs:
        require("x" in n and "y" in n and "script" in n, f"malformed NPC snapshot: {n}")
    _record_evidence(g, "s10")


@scenario("s11-forced-switch", "fainted party lead opens mandatory replacement chooser and wins")
def s11_forced_switch(g: Game):
    g.automatic_repels = False
    g.cmd(cmd="give_pokemon", species="MAGIKARP", level=2, moves=["SPLASH"], hp=1)
    g.cmd(cmd="give_pokemon", species="CHARIZARD", level=60, moves=["FLAMETHROWER", "SLASH"])
    _step_into_route1_wild_battle(g)
    memo = {}
    switched = False
    for _ in range(1200):
        st = g.st()
        if not g.in_battle_chain(st):
            break
        b = st.get("battle") or {}
        handled, target = required_party_input(g, b, memo)
        if handled:
            if target is not None:
                switched = True
            continue
        if b.get("phase") == "menu":
            g.battle_menu_to(0)
        g.tap("a", gap=4)
    g.wait("control_ready", 400)
    party = g.st()["party"]
    require(switched, "mandatory faint switch chooser was never exercised")
    require(party[0]["hp"] == 0 and party[1]["hp"] > 0, f"expected fainted lead + live backup: {party}")
    _record_evidence(g, "s11")


# ── s12–s20: Kanto side-quests & Sevii / 二周目 post-game scenarios ──────
@scenario("s12-sidequest-fossils-dojo",
          "Pewter Museum Old Amber -> Cinnabar fossil revivals (Aerodactyl + Omanyte) -> Fighting Dojo Hitmonlee & greedy guard")
def s12_sidequest_fossils_dojo():
    from sidequests import s12_fossils_and_dojo
    s12_fossils_and_dojo(evidence=_artifact_path("s12"))


@scenario("s13-sidequest-bike-rods-aides",
          "Fan Club Bike Voucher -> Bicycle -> Old/Good/Super Rods -> Route 15 Articuno binoculars & all 5 Oak's Aides")
def s13_sidequest_bike_rods_aides():
    from sidequests import s13_bike_rods_aides as run
    run(evidence=_artifact_path("s13"))


@scenario("s14-sidequest-celadon-saffron-diploma",
          "Celadon Eevee + Kanto & National Diplomas + Coin Case + Route 16 Snorlax/Leftovers/HM02 + Mr. Psychic + Copycat Mimic")
def s14_sidequest_celadon_saffron_diploma():
    from sidequests import s14_celadon_saffron_diploma as run
    run(evidence=_artifact_path("s14"))


@scenario("s15-sidequest-deleter-rater-relearner-brink",
          "Fuchsia Move Deleter (HM Cut) + Name Rater (Egg/Trade/Own-OT) + Two Island Move Maniac + Cape Brink Blast Burn")
def s15_sidequest_deleter_rater_relearner_brink():
    from sidequests import s15_deleter_rater_relearner_brink as run
    run(evidence=_artifact_path("s15"))


@scenario("s16-postgame-legendaries",
          "Post-Sapphire Cerulean Cave Lv70 Mewtwo + Power Plant Lv50 Zapdos + cold-load persistence")
def s16_postgame_legendaries():
    from sidequests import s16_postgame_legendaries as run
    run(evidence=_artifact_path("s16"))


@scenario("s17-postgame-roamer",
          "Celio Sapphire handover -> Bulbasaur/Charmander/Squirtle roamer species + persisted-HP Suicune capture")
def s17_postgame_roamer():
    from sidequests import s17_postgame_roamer as run
    run(evidence=_artifact_path("s17"))


@scenario("s18-postgame-sevii-tanoby",
          "Sevault Canyon Tanoby Key partial reset & 7-boulder unlock -> Monean Chamber Unown capture")
def s18_postgame_sevii_tanoby():
    from sidequests import s18_postgame_sevii_tanoby as run
    run(evidence=_artifact_path("s18"))


@scenario("s19-postgame-mystery-gift-events",
          "Mart questionnaire -> Aurora/Mystic Tickets -> Birth Island Deoxys & Navel Rock Ho-Oh/Lugia")
def s19_postgame_mystery_gift_events():
    from sidequests import s19_mystery_gift_event_islands as run
    run(evidence=_artifact_path("s19"))


@scenario("s20-postgame-league-rematch",
          "Pre-Sapphire Lorelei-absent guard block -> Round-2 Elite Four & Champion Lv63-75 + 2nd HoF + CONTINUE")
def s20_postgame_league_rematch():
    from sidequests import s20_postgame_league_rematch as run
    run(evidence=_artifact_path("s20"))


@scenario("s21-pokecenter-healing-matrix",
          "Dedicated Pokémon Center 10-case healing matrix (NO/B decline, faint/1HP/Shedinja, all 5 ailments, PP-Ups, Eggs, respawn, escalator, Mom/Purified)")
def s21_pokecenter_healing_matrix():
    from pokecenter_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"pokecenter_regression had {failed} failure(s)")


@scenario("s22-pokemart-purchase-matrix",
          "Dedicated Poké Mart 10-case purchasing matrix (clamp, short wallet, wrap/99 cap/no Premier Ball, B/NO cancel, 999 stack, 42-slot full, TM Case, Two Island, Sell->Buy, Vending/Bike)")
def s22_pokemart_purchase_matrix():
    from pokemart_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"pokemart_regression had {failed} failure(s)")


@scenario("s23-item-use-effects-matrix",
          "Dedicated 12-case Item Usage Effects matrix across all 375 FireRed items (HP/herbs, status/flutes, revives/Sacred Ash, PP/PP-Max, Vitamins/510-EV, Candy/6 Stones, TM/HM, Repel/Escape Rope, Key Items/SELECT, Battle Bag, Balls, Held triggers)")
def s23_item_use_effects_matrix():
    from item_use_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"item_use_regression had {failed} failure(s)")


@scenario("s24-move-effects-matrix",
          "Dedicated 12-case Move Effects matrix across all 354 FireRed moves & 198 EFFECT_* families (priority/variable/OHKO, multi-hit/drain, recoil/False Swipe/Explosion, status/Yawn/Safeguard, stages/Curse/Haze, two-turn/SolarBeam, weather/Brick Break/Spikes, Protect/Sub/Stockpile/Pain Split, Baton Pass/Thief/Trick, Transform/Mimic/Sketch/Conversion/Pay Day, Double Battle)")
def s24_move_effects_matrix():
    from move_effects_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"move_effects_regression had {failed} failure(s)")


@scenario("s25-ability-effects-matrix",
          "Dedicated 12-case Ability Effects matrix across all 77 Gen 3 abilities & 386 species (Drizzle/Drought/Sand Stream/Intimidate/Cloud Nine, Trace/Forecast, Levitate/Volt-Water Absorb/Flash Fire/Wonder Guard, Huge Power/Guts/pinch/weather speed, Thick Fat/Rock Head/Sturdy/Damp/Soundproof, Compound Eyes/Serene Grace/Shield Dust/Clear Body, Rough Skin/Synchronize/Liquid Ooze/Sticky Hold/Suction Cups, immunities/Natural Cure, Speed Boost/Rain Dish/Truant, Shadow Tag/Arena Trap/Magnet Pull/Run Away/Pressure, Doubles Lightning Rod/Plus-Minus, Stench/Illuminate/Pickup)")
def s25_ability_effects_matrix():
    from ability_effects_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"ability_effects_regression had {failed} failure(s)")


@scenario("s26-pc-storage-matrix",
          "Dedicated 10-case PC Pokémon & Item Storage matrix (Someone's/Bill's PC, box heal on deposit/withdraw, Move Pokémon & box scroll, Move Items Take/Give/Switch/Bag, last-healthy/Egg/Mail guards, 30-slot box & 6-slot party caps, Sevii disabled gate, Bedroom/Player's PC Item Storage, Mailbox, Oak's PC & Hall of Fame PC)")
def s26_pc_storage_matrix():
    from pc_storage_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"pc_storage_regression had {failed} failure(s)")


@scenario("s27-game-corner-matrix",
          "Dedicated 10-case Celadon Game Corner matrix (Coin Case gift & missing refusals, Coin Clerk 50/500 & 9,999 cap, hidden floor coins & busy machines, Slot Machine 1/2/3 bets + reel stops + unspun refund, 0-coin bust auto-exit, Rocket Grunt + Poster + Hideout stairs, Items/TMs/Pokémon Prize Clerks, 6-mon party -> PC Box transfer & all-boxes-full refusal)")
def s27_game_corner_matrix():
    from game_corner_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"game_corner_regression had {failed} failure(s)")


@scenario("s28-safari-zone-matrix",
          "Dedicated 10-case Fuchsia Safari Zone matrix (¥500 entry + <¥500/NO/full-PC refusals, RETIRE & South Gate NO/YES, 600-step PA expiry warp-out, Safari 2x2 menu & guaranteed RUN, BAIT eating & ROCK angry mechanics, SAFARI_BALL catch -> party & PC Box, last-ball exhaustion warp-out, West GOLD_TEETH pickup, Secret House HM03 Surf, Warden HM04 Strength + boulder)")
def s28_safari_zone_matrix():
    from safari_zone_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"safari_zone_regression had {failed} failure(s)")


@scenario("s29-field-moves-matrix",
          "Dedicated 12-case Overworld Field Moves matrix across all 12 BPRE FIELD_MOVE_* rows (7 HM badge gates, Flash cave light, Cut tree/3x3 grass/Braille, Fly map/Surf clear, Strength boulder, Surf 4 refusals, Rock Smash, Waterfall, Teleport, Dig, Softboiled/Milk Drink, Sweet Scent Repel bypass)")
def s29_field_moves_matrix():
    from field_moves_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"field_moves_regression had {failed} failure(s)")


@scenario("s30-daycare-breeding-matrix",
          "Dedicated 10-case Daycare, Breeding & Egg Hatching matrix (1-mon/last-healthy/Egg guards, Route 5 HM boarding & base fee, step EXP/4-move HM rotation/short wallet, Mail detach/reattach, Four Island 2-slot & ShiftDaycareSlots, incompatible pairs, Egg full-party/NO->NO reject/baby Pichu, Sea/Lax Incense Azurill/Wynaut, Egg move + father TM inheritance, real-step Egg hatching)")
def s30_daycare_breeding_matrix():
    from daycare_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"daycare_regression had {failed} failure(s)")


@scenario("s31-evolution-learn-matrix",
          "Dedicated 10-case Evolution, Level-Up Move Learning & Move Tutors matrix (Rare Candy B-cancel vs retrigger, Stone force=true vs incompatible refusal, Everstone suppression, pre-National-Dex mid-scene stop vs Sun Stone block, National-Dex Crobat + Nincada->Ninjask+Shedinja split, battle 4-move HM guard & pp_ups reset, post-evo Kadabra Confusion, Two Island Move Maniac mushrooms, Fuchsia Move Deleter HM delete, one-shot Tutors & Cape Brink Blast Burn)")
def s31_evolution_learn_matrix():
    from evolution_learn_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"evolution_learn_regression had {failed} failure(s)")


@scenario("s32-trades-obedience-matrix",
          "Dedicated 10-case In-Game Trades, Traded Obedience & Name Rater matrix (B-cancel/Egg/wrong-species refusals, all 9 Kanto trades exact IVs/PID/ability/OT/item/FAB_MAIL, 1.5x boosted EXP, 0-badge Lv10 cap, Cascade/Rainbow/Marsh/Earth obedience ladder, Nap/SelfHit/asleep Snore/Sleep Talk disobedience, Mew & Deoxys modern_fateful_encounter, Name Rater Egg & outsider refusals, own-OT unchanged vs rename, Double Battle obedience)")
def s32_trades_obedience_matrix():
    from trades_obedience_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"trades_obedience_regression had {failed} failure(s)")


@scenario("s33-double-battle-matrix",
          "Dedicated 10-case Double Battles matrix (<2 usable mons talk & LOS gate, non-compressed lead slots skipping fainted/Egg, B on choose1 cancelling slot 0, SURF 0.5x vs 2 foes & 1.0x vs 1 survivor, EARTHQUAKE ally hit & Levitate immunity, Helping Hand + Plus/Minus synergy, Follow Me redirection & Protect spread shield, Gen 3 Lightning Rod ally exclusion, Skill Swap partner & Wonder Guard failure, simultaneous dual self-KO sequential bench replacement)")
def s33_double_battle_matrix():
    from double_battle_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"double_battle_regression had {failed} failure(s)")


@scenario("s34-trainer-tower-matrix",
          "Dedicated 10-case Seven Island Trainer Tower matrix (Lobby Info/No/Exit & party heal, dynamic level scaling skipping Eggs & counting fainted, Single Battle Bag allowed + 0 EXP/¥0, Double 2-usable floor gate, Knockout 3-trainer chain, Mixed mode Single/Double/Knockout dispatch, mid-run Lobby Nurse/Mart vs exterior forfeit, battle loss ¥0/0 whiteouts + active-Tower poison whiteout to Lobby (4,11), all 4 Rooftop prizes & 1x cap, 42-slot full Bag deferred prize + Elevator + Time Board)")
def s34_trainer_tower_matrix():
    from trainer_tower_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"trainer_tower_regression had {failed} failure(s)")


@scenario("s35-fishing-capture-whiteout-matrix",
          "Dedicated 10-case Fishing Rods, Special Ball Capture Overflow & Gen 3 Whiteout matrix (land/indoor refusals + SELECT Rod, Old Rod Repel bypass & no early A cancel, Good/Super Rod pools & Surf fishing, Master Ball Lv70 Mewtwo + Trainer block + Tower Ghost dodge, Net & Luxury Ball +1 vitamin friendship, Someone's vs Bill's PC transfer, full Box 1 -> Box 2 rollover, 420/420 full boxes Battle & Safari Ball block, BPRE whiteout badge formula skipping Eggs, Home Mom vs Center Nurse recovery)")
def s35_fishing_capture_whiteout_matrix():
    from fishing_capture_whiteout_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"fishing_capture_whiteout_regression had {failed} failure(s)")


@scenario("s36-frlg-systems-matrix",
          "Dedicated 10-case FRLG-Exclusive Overworld Systems matrix (VS Seeker indoor/forest refusals & 100/65-step check, unbeaten ! exclusion & postgame rematch tier upgrade, 100-step active rematch cooldown, Fame Checker NPC rumor unlocks & UI navigation, 6-rumor completion quote & Pick Mode, Teachy TV TM Case 4-vs-6 gate & zero real-state mutation, SELECT BICYCLE register/deselect & empty-party mount, Poke Flute party/Snorlax/battle wake, Itemfinder directional & underfoot dig, Quest Log scene recording & CONTINUE playback)")
def s36_frlg_systems_matrix():
    from frlg_systems_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"frlg_systems_regression had {failed} failure(s)")


@scenario("s37-ui-cards-options-matrix",
          "Dedicated 10-case Pokédex, Party Summary, Trainer Card, Options & Questionnaire matrix (Kanto Pokedex gate/Numerical/Cry/Area/Habitat, National Pokedex TOC & Close, Summary 3 pages + Egg & Bad-Egg page/member locks, Summary Known Moves slot swap carrying cur_pp & pp_ups, Trainer Card Front/Back flip & 0..4 stars, Option all 6 rows SAVE & cold reboot persistence, Battle Scene OFF vs ON anim skip, Battle Style SHIFT vs SET, Mart Questionnaire LINK TOGETHER WITH ALL, Trainer Profile Easy Chat commit & B-cancel)")
def s37_ui_cards_options_matrix():
    from ui_cards_options_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"ui_cards_options_regression had {failed} failure(s)")


@scenario("s38-boot-intro-matrix",
          "Dedicated 10-case Cold-Boot Opening -> Red's House 2F matrix (Copyright non-skip + Game Freak/Fight A/START/SELECT skip vs B no-op + 1458f natural handoff, Title startup skip lighting all BGs without CRY & 2700f restart, Empty/Ok/Corrupt save MainMenu dispatch & B return, Controls Guide & Pikachu Intro bidirectional paging + Page 1 B guard + L Help, Oak Nidoran cutscene & GIRL playthrough, Player Naming SELECT 3-page cycle & empty/spaces preset fallback, Player Name NO/B retry, Rival 5-row presets & instant NO re-ask + empty GREEN, NEW GAME over existing save Sav2 preservation/Sav1 reset/overwrite warning, bedroom (6,6) facing up + PC 1x POTION withdraw)")
def s38_boot_intro_matrix():
    from boot_intro_regression import ensure_startup_binary, run_selected
    ensure_startup_binary()
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"boot_intro_regression had {failed} failure(s)")


@scenario("s39-female-player-matrix",
          "Dedicated 10-case Female Protagonist (GIRL / Leaf) matrix (Cold-boot GIRL SAVE + Main Menu pink CONTINUE 0x547F, Pallet 1F Mom & Wizard of Oz TV easter egg, Route 4 Magikarp Salesman & Bill 3 branches, S.S. Anne/Tower/Route 12/Copycat x2/Silph/Warden gender lines, Sevii Lostelle 3 Big girl branches, ot_female across catch/PC/gift/trade/Summary, Walk/Run/Bike/Surf/Flash/Fish/VS Seeker female avatars, Bag/Pouch/Trainer Card/Wall Town Map/Mail skins, Single/Double/Old-Man battle Leaf rules, Quest Log + Hall of Fame + Credits Leaf roll)")
def s39_female_player_matrix():
    from boot_intro_regression import ensure_startup_binary
    from female_player_regression import run_selected
    ensure_startup_binary()
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"female_player_regression had {failed} failure(s)")


@scenario("s40-mystery-ereader-berry-matrix",
          "Dedicated 10-case Mystery Gift, E-Reader, Altering Cave & Special Berry matrix (Mart Questionnaire LINK TOGETHER WITH ALL + Main Menu MYSTERY GIFT, Wonder Card receive/ereader clear/view/Toss NO vs YES, Wonder News CRC/16px scroll/non-tossable/Berry Man, 2F Deliveryman 30-slot Key guard/Aurora/Mystic Ticket, Seven Island Trainer House Room1 door & corrupt CRC wipe, E-Reader Visiting Trainer Room2 3-mon 0-EXP/0-money/party-restore battle, Six Island Altering Cave 0..8+>=9 species rotation, custom ENIGMA_BERRY Summary name & live battle HP heal, Cerulean Berry Powder Jar & Protein/PP Up exchange, Berry Crush Rankings & Two Island Jump/Berry-Picking boards + 4th Card Star)")
def s40_mystery_ereader_berry_matrix():
    from boot_intro_regression import ensure_startup_binary
    from mystery_ereader_berry_regression import run_selected
    ensure_startup_binary()
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"mystery_ereader_berry_regression had {failed} failure(s)")


@scenario("s41-dungeon-puzzles-poison-matrix",
          "Dedicated 10-case Kanto Dungeon Puzzles, Special Terrain & Overworld Field Poison matrix (FRLG 5-step field poison tick/SE_FIELD_POISON/friendship drop/non-last faint, last-mon overworld whiteout & money loss, Pokemon Tower unidentified GHOST vs Silph Scope catch, 5F Purified Zone preserving last_heal & 6F Marowak boss, Rocket Hideout spin tiles & Lift Key elevator B1F->B4F, Silph Co. Card Key doors/warp pad roundtrip/9F Heal Woman, Seafoam Islands 2-boulder Strength drop damming B4F current to Articuno, Pokemon Mansion cross-floor statue switches & Cinnabar Quiz Door NO vs YES, Vermilion Gym dual trash can reset/re-roll/open, Cycling Road forced Bike/dismount block/Route 17 downhill slope_roll/east exit)")
def s41_dungeon_puzzles_poison_matrix():
    from dungeon_puzzles_poison_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"dungeon_puzzles_poison_regression had {failed} failure(s)")


@scenario("s42-sevii-islands-matrix",
          "Dedicated 10-case Sevii Islands Exclusive Ferry, Cipher, Collectibles & Loops matrix (Seagallop Tri-Pass vs Rainbow Pass MORE pagination & cancel, Mystic/Aurora dual item+flag gate & Navel Rock HI-SPEED 7 return, Lost Cave 4-room cipher/wrong-door reset/Lax Incense/Selphy rescue, Resort Gorgeous Selphy request loop/Egg refusal/42-slot full-Bag forfeiture/250-step expiry, Water Labyrinth Togepi Egg <255 refusal/full-party promise/claim, Memorial Pillar Tectonix Lemonade -> TM42, Dotted Hole Braille CUT/wrong-pit reset/Sapphire descent, Four Island Lorelei's House 8-Doll HoF thresholds 24/25/100/200, Three Island Dunsparce Tunnel Nugget & Berry Forest 1500-step respawn, Seven Island Chansey Dance heal & Tanoby Unown chambers)")
def s42_sevii_islands_matrix():
    from sevii_islands_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"sevii_islands_regression had {failed} failure(s)")


@scenario("s43-battle-economy-sight-matrix",
          "Dedicated 10-case Battle Economy, Pokérus, Roamer, Trainer Sight & Struggle matrix (EXP_SHARE integer split/fainted 0-EXP/participant+holder stack, LUCKY_EGG 1.5x in Single & Double, AMULET_COIN non-stacking latch across KO + PAY_DAY 2x + bench non-trigger, MACHO_BRACE & Active/Cured Pokérus 4x/2x/1x EVs + FRLG frozen no-spread, Repel first alive non-Egg lead scan, White/Black Flute + Illuminate/Stench + Cleanse Tag + Bike encounter rate modifiers, Roamer Pokedex AREA/seam adjacency/FLY jump, Roamer Mean Look trap/persisted HP & Paralysis/KO & Master Ball deactivation, Trainer Sight grass LOS & SS Anne sequential 1v1 queue vs Twins 2v2, 0-PP typeless STRUGGLE vs Ghost + 1/4 recoil + GAME_STAT_USED_STRUGGLE & UPROAR/OUTRAGE 1-PP lock)")
def s43_battle_economy_sight_matrix():
    from battle_economy_sight_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"battle_economy_sight_regression had {failed} failure(s)")


@scenario("s44-help-system-matrix",
          "Dedicated 10-case FRLG L/R Help System matrix (Cold-boot BootScreens disabled + Title first-time A-only Welcome & welcome_end level=0 + Naming R-guard, BUTTON MODE HELP vs LR vs L=A persistence, Overworld progression gating & PokeCenter indoor 5/6 items, Single/Double/Safari/Old-Man battle contexts, Party/Summary/FieldBag/TMCase/BerryPouch dynamic contexts, Pokedex/RegionMap/PC Storage/Mailbox/Shop contexts, Type Matchup List 103 entries & L/R page jump, 3-level deep topic navigation, BGM ducking/restoration, Quest Log CONTINUE playback suppression & re-enable)")
def s44_help_system_matrix():
    from boot_intro_regression import ensure_startup_binary
    from help_system_regression import run_selected
    ensure_startup_binary()
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"help_system_regression had {failed} failure(s)")


@scenario("s45-npc-records-stickers-matrix",
          "Dedicated 10-case Daisy Grooming/Friendship, Size Record Keepers, Bragging Stickers, Photo Printer & Saffron Trainer Fan Club matrix (Daisy pre-HoF 30-slot KEY_ITEMS guard & TOWN_MAP gift, Daisy post-HoF +3/+4/+6 friendship math with Soothe Bell/Enigma 46/Luxury Ball/Pallet & 500-step cooldown, Daisy 7-tier friendship rater & Egg skip, Route 12 Magikarp SUPER_ROD + NET_BALL record & wall chart, Water Path Heracross NEST_BALL record & 999-ball stack commit, Four Island Sticker Man HoF 1/40/100/200, Egg 1/100/200/300 & Link-Win 1/20/50/100 + SAVE/reboot, Celadon Photo Printer 4 tints + Egg/Unown-F + immutability, Saffron Fan Club pre-HoF vs post-HoF 3 initial fans, 12h decay floor at 4 fans & Lance victory gain)")
def s45_npc_records_stickers_matrix():
    from npc_records_stickers_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"npc_records_stickers_regression had {failed} failure(s)")


@scenario("s46-quest-log-previews-matrix",
          "Dedicated 10-case Quest Log ('Previously on your quest...'), Map Previews & Map Name Popup matrix (Story Item Event 40 + DEPARTED close + 4-scene ring rollover, Wild Battle Event 31 in-place 2-KO + 1-Catch aggregation, Trainer 34 / Gym Leader 30 / Elite Four 32 deferred victories & Trainer Tower exclusion, PC Storage/Item events & ESCAPE_ROPE/DIG scene finish, SAVE + Main Menu CONTINUE playback header/footer & Help suppression, Playback START no-op vs A single-scene skip vs B cancel-all + MapNamePopup, Whiteout cuts active Quest Log, Cave Map Preview 120f->40f + B-skip + internal ladder suppression, Forest Map Preview B-non-skip & playback suppression, MapNamePopup SlideIn/Hold/SlideOut + rapid seam reshow + indoor suppression)")
def s46_quest_log_previews_matrix():
    from boot_intro_regression import ensure_startup_binary
    from quest_log_previews_regression import run_selected
    ensure_startup_binary()
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"quest_log_previews_regression had {failed} failure(s)")


@scenario("s47-mail-easychat-markings-matrix",
          "Dedicated 10-case Mail Stationeries, Easy Chat Composer, Mailbox & PC Markings matrix (All 12 Mail stationeries & BEAD/DREAM portrait exclusivity vs TROPIC_MAIL, Easy Chat 9-slot grid + SELECT Group/Alpha toggle + DEL clear-all + empty Cancel + B abort, Kanto/HoF EVENTS-MOVE1-MOVE2/National POKEMON_2 conditional groups, Party MAIL TAKE 10-slot PC cap & 42-slot full-Bag guards, Bedroom PC Mailbox portrait retention + GIVE Egg/held guards + MOVE TO BAG, PC Storage DEPOSIT & MOVE POKEMON Place/Shift Mail guards, Route 5 & Four Island Daycare Mail 9-word roundtrip, Battle TRICK/THIEF/COVET/KNOCK_OFF Mail protections, PC Storage 4-shape Markings B/CANCEL vs OK commit, Markings + Mail SAVE & cold-reboot persistence)")
def s47_mail_easychat_markings_matrix():
    from mail_easychat_markings_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"mail_easychat_markings_regression had {failed} failure(s)")


@scenario("s48-gifts-statics-shiny-matrix",
          "Dedicated 10-case Gift Pokémon, Static/Legendary Encounters, Wild Held Items & Gen 3 Shiny matrix (Route 4 ¥500 Magikarp Salesman guards & one-time flag, Celadon Roof Lv25 Eevee & Silph 7F Lv25 Lapras, Saffron Dojo Master Koichi & Hitmonlee vs Hitmonchan exclusivity, Cinnabar Lab Helix/Dome/Old Amber Lv5 revivals, 6-party + full BOX1 -> BOX2 sPCBoxToSendMon rollover & 426/426 full Fossil/Prize guards, Poke Flute Snorlax RUN removal vs Chesto Berry catch & Power Plant Electrode, Kanto Birds & Mewtwo RUN respawn vs KO/CAUGHT clear, Birth Island Deoxys step-cap reset + 11-step solve & Ho-Oh/Lugia RUN vs FLEW_AWAY vs FOUGHT, Mt. Moon B1F Paras mushrooms THIEF & capture, Gen 3 xor<8 Shiny xor=7 vs xor=8 + battle sprite diff + SAVE/reboot)")
def s48_gifts_statics_shiny_matrix():
    from gifts_statics_shiny_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"gifts_statics_shiny_regression had {failed} failure(s)")


@scenario("s49-battle-tutorials-ai-flows-matrix",
          "Dedicated 10-case Battle Tutorials, Early Rival Loss Divergence, Trainer AI Items/Switching & Catch/Learn Flows matrix (Oak's Lab FIRST_BATTLE RUN warning & oak_page tutorial, Oak's Lab in-place heal whiteouts=0 vs Route 22 whiteouts=1, Viridian Old Man Tutorial male Bag for Leaf + WEEDLE Dex exclusion + TEACHY_TV, Wild Lead Faint 'Use next POKEMON?' YES vs fast NO escape vs slow 'Can't escape!', Single Trainer AI Misty SUPER_POTION & Surge FULL_HEAL <=2-mon budget rule, Double Battle COOL_COUPLE_LEX_NYA FULL_RESTORE spending, Smart AI voluntary switch on Perish 1 into SPIKES, Single Player PURSUIT 2x intercept before voluntary recall, First-Time Catch dex_info -> caught_naming -> BOX2 rollover vs repeat skip, Mid-battle level-up move-learn usable on 2nd foe & post-battle evolution deferral)")
def s49_battle_tutorials_ai_flows_matrix():
    from battle_tutorials_ai_flows_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"battle_tutorials_ai_flows_regression had {failed} failure(s)")


@scenario("s50-pokedex-deep-matrix",
          "Dedicated 10-case Deep Pokédex matrix (All 9 Habitat Categories seen-only unlock bitmask 0x1FF & locked guard, Habitat 1..4-slot layouts & Mon drilldown, Habitat Left/Right pagination & boundary exit, NUMERICAL KANTO vs NATIONAL last-seen length & 9-row jump, A TO Z MODE seen-only inclusion & parent=1 Category return, TYPE/LIGHTEST/SMALLEST caught-only restriction, Mon START Cry & AREA UNKNOWN vs Kanto route markers, Active Roamer live route marker tracking, 7 Sevii World-Map Submaps 0x00->0x7F, UNOWN & SPINDA first-seen -> first-caught PID lock)")
def s50_pokedex_deep_matrix():
    from pokedex_deep_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"pokedex_deep_regression had {failed} failure(s)")


@scenario("s51-bag-containers-matrix",
          "Dedicated 10-case Bag, Berry Pouch, TM Case & Player's PC Item Storage matrix (Field Bag 3-pocket non-wrapping & SELECT slot swap + pocket memory, TOSS wrap/±10 clamp/Receipt deferred commit & Key Item REGISTER/DESELECT, Berry Pouch OPEN/USE heal+cure & CLOSE cursor memory, Berry Pouch GIVE swap & non-wrapping TossConfirm, Berry Pouch Party/Mart/PC Box contexts, TM Case HM-first sort & live move_info, TM Case USE TM consume vs HM reuse & 4-move HM forget warning, TM Case GIVE & Mart SELL TM allowed vs HM rejected, Player's PC Item Storage deposit/withdraw/GIVE & SAVE->CONTINUE, Player's PC deposit Mail/Key Item/HM/sub-container BPRE guards)")
def s51_bag_containers_matrix():
    from bag_containers_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"bag_containers_regression had {failed} failure(s)")


@scenario("s52-hof-credits-diploma-save-matrix",
          "Dedicated 10-case Hall of Fame, Credits, Diploma & Clear Save Data matrix (HoF Egg inclusion vs Champion Ribbon Egg exclusion, HoF Shiny/Unown/OT/nickname/level fidelity, Full HoF induction -> forced save -> Credits -> THE END -> cold CONTINUE, HoF PC pre/post-clear visibility & oldest-team A exit, HoF 50-team ring buffer rollover dropping Team #1 on 51st clear, HoF PC corrupted data screen B-ignored & A-exit, Celadon Designer 149/150 Kanto encouragement, Kanto Diploma at 150/150 excluding Mew, Gold National Diploma at 380/386 excluding 6 mythicals, Title Screen Up+Select+B Clear All Save Data NO soft-reset vs YES wipe)")
def s52_hof_credits_diploma_save_matrix():
    from hof_credits_diploma_save_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"hof_credits_diploma_save_regression had {failed} failure(s)")


@scenario("s53-field-cutscenes-weather-bgm-matrix",
          "Dedicated 10-case Field Cutscenes, Elevators, Escalators, Weather & BGM matrix (Celadon Dept. Store Elevator floor window & same-floor no-shake vs cross-floor shake, Rocket Hideout LIFT_KEY Elevator B1F->B4F, Silph Co. 11-floor scrolling Elevator, Trainer Tower Roof->Lobby Elevator, Pokémon Center 1F<->2F Escalator warp + SE_ESCALATOR, S.S. Anne hull-slide departure cutscene & harbor lock, Overworld field_weather Rain/Downpour/Drought/Sandstorm/Snow-noop -> Battle weather, Bicycle MUS_CYCLING & Surf MUS_SURF seam transitions + indoor reset, Trainer sight encounter music -> battle -> map restore, Nurse healing cutscene MUS_HEAL -> MUS_POKE_CENTER)")
def s53_field_cutscenes_weather_bgm_matrix():
    from field_cutscenes_weather_bgm_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"field_cutscenes_weather_bgm_regression had {failed} failure(s)")


@scenario("s54-cable-club-link-gates-matrix",
          "Dedicated 10-case Cable Club, Union Room & Joyful Game Corner Gates matrix (Pre-Pokédex blocks all 3 Center 2F attendants, First-time Center 2F Teala guided tutorial cutscene, Bad Egg rejected by Union Room & Direct Corner, <2 non-egg Pokémon rejected for Trade & Union Room, Custom ENIGMA_BERRY {STR_VAR_1} name interpolated in Trade & Union Room refusals, Colosseum DOUBLE BATTLE 2-usable-mons gate & INFO loop, Wireless Adapter unplugged vs plugged routing, Joyful Game Corner Adapter + 100-species Pokémon Jump + Dodrio gates, Direct Corner BERRY CRUSH Powder Jar & Berry gates, Cable Club SAVE->NO abort vs SAVE->YES AwaitConnection B-cancel)")
def s54_cable_club_link_gates_matrix():
    from cable_club_link_gates_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"cable_club_link_gates_regression had {failed} failure(s)")


@scenario("s55-link-wireless-multiplayer-matrix",
          "Dedicated 10-case Multi-Instance Cable Link & Wireless Multiplayer matrix closing E01-06..E02-01 (Wired 2P TradeCenter cancel + PIKACHU<->EEVEE swap + cold CONTINUE, Trade Evolutions KADABRA->ALAKAZAM & SCYTHER+METAL_COAT->SCIZOR, EVERSTONE block & pre-National-Dex ONIX+METAL_COAT stop keeping item, Handshake LINKUP_DIFF_SELECTIONS & 2P MULTI LINKUP_WRONG_NUM_PLAYERS, Wired 2P SINGLE Colosseum Bag block + 0 EXP/¥0 + party restore + win/loss stats, Wired 2P DOUBLE & 4-Instance MULTI Colosseum ChooseHalfPartyForBattle, Wireless 2P Pokémon Jump quorum + >=200 LEPPA_BERRY + records, Wireless 3P Dodrio Berry-Picking quorum + >=200 SITRUS_BERRY + 4th Gold Star, Wireless 2P Berry Crush pre-start abort + powder/speed + Cerulean PROTEIN exchange, Wireless 2P Union Room live avatar + greeting & Gold Card)")
def s55_link_wireless_multiplayer_matrix():
    from link_wireless_multiplayer_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"link_wireless_multiplayer_regression had {failed} failure(s)")


@scenario("s56-genetics-natures-friendship-memo-matrix",
          "Dedicated 10-case Gen 3 Genetics, 25 Natures, Hidden Power, Friendship Curves & Trainer Memos matrix (All 25 Natures 1.1x/0.9x/1.0x stat multipliers, 5 Flavor Berries 1/8 HP pinch heal + disliked-flavor confusion, Wurmple upper-16 PID % 10 <= 4 Silcoon vs >= 5 Cascoon split, Gender thresholds & abilityBit persistence across evolution, FireRed Deoxys Attack Forme 50/180/20/180/20/150 & Shedinja max_hp=1 + HP_UP refusal, Hidden Power all 16 types & 30..70 power formulas, Positive friendship 256-step/level/Vitamin/Soothe Bell/Luxury Ball/Pallet curves, Negative friendship Energy Powder/Energy Root/Heal Powder/Revival Herb/faint drops, Return & Frustration 1..102 power formulas, All 7 Summary Trainer Memo templates)")
def s56_genetics_natures_friendship_memo_matrix():
    from genetics_natures_friendship_memo_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"genetics_natures_friendship_memo_regression had {failed} failure(s)")


@scenario("s57-hidden-items-badges-rivals-matrix",
          "Dedicated 10-case Renewable Hidden Items, Itemfinder/Cut Grass, Kanto Badge Boosts & All 27 Rival/Gym/E4 R2 Teams matrix (1500-step VAR_RENEWABLE_ITEM_STEP_COUNTER cap, Berry Forest 60%/30%/10% 3-bucket resampling, CONTINUE LoadMapFromSave non-resample invariant, Itemfinder directional arrows & underfoot dig, Field Cut 3x3 tall-grass clearing, Single & Double 1.1x Boulder/Thunder/Soul/Volcano Badge stat boosts, Trainer Tower & Link Colosseum badge-boost suppression, All 27 Rival party tables & Champion Round 2 Heracross/Tyranitar, All 8 Gym Leaders + Silph/Hideout Giovanni rosters, Elite Four Lorelei/Bruno/Agatha/Lance Round 1 vs Post-Sevii Round 2 teams)")
def s57_hidden_items_badges_rivals_matrix():
    from hidden_items_badges_rivals_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"hidden_items_badges_rivals_regression had {failed} failure(s)")


@scenario("s58-cross-version-link-union-matrix",
          "Dedicated 10-case Cross-Version R/S/E/LG Link Gates, Mythical Fateful Lock, LeafGreen Diploma & Deep Union Room matrix (Pre-Sapphire R/S/E LINKUP_FOREIGN_GAME block, Post-Celio Ruby Hoenn Treecko+Liechi trade, Pre-National-Dex TradeRoom non-Kanto & Egg blocks, Non-fateful Mew/Deoxys refusal vs modern_fateful_encounter pass & last-healthy guard, Egg trade Pokedex invariant until hatch, LeafGreen-exclusive Slowpoke/Staryu/Magmar trade -> 150/150 Kanto Diploma, Ribbons/Premier Ball/OT gender/Markings persistence across trade & reboot, Union Room partner Trainer Card flip, Union Room 2-mon Lv30 capped battle, Union Room Trading Board type filter & Hoenn gate)")
def s58_cross_version_link_union_matrix():
    from cross_version_link_union_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"cross_version_link_union_regression had {failed} failure(s)")


@scenario("s59-battle-extreme-timing-ko-matrix",
          "Dedicated 10-case Single/Double Extreme End-of-Turn Timing, Simultaneous KO Matrix, Lock-Struggle & Baton Pass Volatiles matrix (Future Sight & Doom Desire typeless delayed hit bypassing Wonder Guard & Ghost/Steel immunities, Delayed hit surviving caster faint + Light Screen 0.5x, TurnValuesCleanUp clearing Protect/Endure before Future Sight vs Substitute/Focus Band survival, In-game Explosion/Recoil simultaneous KO whiteout, Trainer Tower Explosion/Recoil/Destiny Bond/Perish Song simultaneous KO losses, Wired Link Colosseum Explosion/Double-Edge/Destiny Bond/Perish Song draws vs attacker-first recoil win, Taunt + Disable forced Struggle, Choice Band + Torment forced Struggle & switch reset, Baton Pass inheriting Substitute/Ingrain/Lock-On/stat stages, Baton Pass clearing Wrap/Mean Look/Confusion/Curse/Leech Seed/Ability override)")
def s59_battle_extreme_timing_ko_matrix():
    from battle_extreme_timing_ko_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"battle_extreme_timing_ko_regression had {failed} failure(s)")


@scenario("s60-gba-sav-interop-matrix",
          "Dedicated 10-case Native 128 KiB GBA Flash SRAM (.sav) Bidirectional Interoperability & Live mGBA Co-Verification matrix (Retail BPRE .sav import & byte-exact checksums, Dual-slot wear-leveling counter + rotated sector ring + corrupt-sector backup fallback, Party & 14 PC Boxes Hoenn species/Egg/Shiny/Ribbons/Pokerus/PP-ups roundtrip, XOR-encrypted money/coins/berry_powder & 5-pocket Bag roundtrip, 3-way Pokedex seen mirror & National magic 0xDA/0xB9/0x6258, Hall of Fame sectors 28..29 & Trainer Tower best time, Dual Daycare/Roamer/Fame Checker/Enigma Berry/Mystery Gift/RAM Script roundtrip, CLI --export-sav/--import-sav/.sav/.srm auto-detection, Live headless mGBA retail FireRed ROM CONTINUE + walk + SAVE on exported .sav, firered-app native load of mGBA-saved .sav)")
def s60_gba_sav_interop_matrix():
    from gba_sav_interop_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"gba_sav_interop_regression had {failed} failure(s)")


@scenario("s61-link-battle-records-fanclub-matrix",
          "Dedicated 10-case Center 2F Link Battle Records Board, .sav EOS & Saffron Fan Club Buffering matrix (Fresh .sav 0xFF EOS & empty Center 2F ShowBattleRecords(0), 2P Single Colosseum win recording, 2P Double loss & Explosion draw, 6-opponent descending sort + tie-order + slot-4 eviction, Union Room & 4P Multi exclusion + Union Board trade stat, 5-slot .sav & JSON cold CONTINUE roundtrip, 9999 stat & per-opponent caps, Saffron Fan Club empty NPC fallbacks, Fan Club entries[0] vs entries[1] link opponent buffering, Special_UpdateTrainerFansAfterLinkBattle gain/lose & min-1 floor)")
def s61_link_battle_records_fanclub_matrix():
    from link_battle_records_fanclub_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"link_battle_records_fanclub_regression had {failed} failure(s)")


@scenario("s62-union-chat-wireless-status-matrix",
          "Dedicated 10-case Union Room Real-Time Chat Keyboard & Wireless Communication Status Screen matrix (Center 2F 0x8D monitor Pokedex/Adapter gates, Live 16-slot wireless group tally across Trade/Battle/Union/Minigames, 6-frame wave animation & step-up exit dialogue, Union Room R-key chat entry without Help hijack, 2P live chat 15-char clamp + START broadcast, 4P chat join ordering & member leave, SELECT 5-row page swap menu + emoji broadcast, R last-char case toggle & REGISTER 10-char tail overwrite, Leader 2-step disband & solo auto-exit, Changed registered texts save prompt NO discard vs YES .sav persistence)")
def s62_union_chat_wireless_status_matrix():
    from union_chat_wireless_status_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"union_chat_wireless_status_regression had {failed} failure(s)")


@scenario("s63-wireless-mystery-gift-ereader-tower-matrix",
          "Dedicated 10-case 2-Instance Wireless Mystery Gift Friend Sharing, Stamp Cards & E-Reader Custom Trainer Tower Floors matrix (Non-shareable Wonder Card SEND refusal & 1-hop disable, Wireless shareable Wonder Card + RAM Script SEND/RECEIVE & NPC delivery, Duplicate Wonder Card & overwrite decline/accept, Stamp Wonder Card multi-peer accumulation + Trainer Card stamps + persistence, Wireless Wonder News SEND/RECEIVE + CRC & Berry Man reward, Wonder Card TOSS NO/YES confirmations, E-Reader Trainer Tower binary checksum validation & corrupt fallback, Custom Single-floor speech/level-scaling/roof-swap/prize, Custom Double & Knockout floors end-to-end, Custom E-Reader Tower .sav Sectors 30-31 roundtrip & Time Board)")
def s63_wireless_mystery_gift_ereader_tower_matrix():
    from wireless_mystery_gift_ereader_tower_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"wireless_mystery_gift_ereader_tower_regression had {failed} failure(s)")


@scenario("s64-oak-dex-lighting-multi4p-matrix",
          "Dedicated 10-case Prof. Oak 16-Tier Pokedex Rating, League BG Bank-7 Lighting & 4P Link Multi Battle matrix (All 16 Kanto caught rating brackets 0..150, Mew #151 exclusion 149+Mew vs 150 vs 151 & fanfare split, Elite Four rooms 12-step BG bank-7 spotlight cycling, Champion room 9-step BG bank-7 cycling & pause gates, Post-battle FLAG_TEMP_4 cyan unlocked-door latch & warp reset, 4P Link Multi team pairing & full-party restore, 4P ChooseHalfPartyForBattle reordered <=3-mon slice, 4P 1v2 non-deadlock when partner wipes out, 4P HELPING_HAND +5 priority & 1.5x partner boost, 4P Gen 3 SURF 0.5x vs EARTHQUAKE 1.0x + LEVITATE immunity)")
def s64_oak_dex_lighting_multi4p_matrix():
    from oak_dex_lighting_multi4p_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"oak_dex_lighting_multi4p_regression had {failed} failure(s)")


@scenario("s65-audio-bus-m4a-parity-matrix",
          "Dedicated 10-case Live m4a Sound Bus, Cry Envelope, Fanfare Ducking & MONO/STEREO Parity matrix (Poke Center MUS_HEAL Task_Fanfare pause & auto-resume, Rare Candy polled MUS_LEVEL_UP holding BGM until WaitFanfare, Wild battle sendout cry + panned move SE + faint cry, Summary rapid species-switch cry preemption & exact-frame duck restore, Pokedex BGM volume 128 + no-duck 125 cry + 256 exit restore, Options MONO vs STEREO commit & cold reboot, Script PlayMonCry + WaitMonCry Fan Club Pikachu/Seel, Help L/R overlay suspending fanfare countdown & resuming, Fan Club key-item fanfare & map music transition, Live mGBA BPRE sound-bus probe parity)")
def s65_audio_bus_m4a_parity_matrix():
    from audio_bus_regression import run_selected
    _, failed = run_selected(artifacts=ARTIFACTS_DIR)
    require(failed == 0, f"audio_bus_regression had {failed} failure(s)")


def main():
    global ARTIFACTS_DIR
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--list", action="store_true", help="list all scenarios and exit")
    ap.add_argument("--only", default=None, help="comma-separated scenario id prefixes to run")
    ap.add_argument("--skip", default=None, help="comma-separated scenario id prefixes to skip")
    ap.add_argument("--artifacts", type=Path, default=None, help="directory for captured evidence PNGs")
    args = ap.parse_args()

    if args.list:
        for sid, desc, _ in SCENARIOS:
            print(f"{sid}: {desc}")
        return 0

    ARTIFACTS_DIR = args.artifacts.resolve() if args.artifacts else None
    only = [p.strip() for p in args.only.split(",") if p.strip()] if args.only else None
    skip = [p.strip() for p in args.skip.split(",") if p.strip()] if args.skip else []

    picked = [
        (sid, desc, fn)
        for sid, desc, fn in SCENARIOS
        if (only is None or any(sid.startswith(pref) for pref in only))
        and not any(sid.startswith(pref) for pref in skip)
    ]
    if not picked:
        print("no scenarios selected", file=sys.stderr)
        return 1

    fails = []
    t_all = time.monotonic()
    for sid, desc, fn in picked:
        print(f"== {sid}: {desc}", flush=True)
        t0 = time.monotonic()
        try:
            if fn.__code__.co_argcount == 0:
                fn()
            else:
                g = boot_fresh()
                try:
                    fn(g)
                finally:
                    run_dir = g.run_dir
                    g.close()
                    shutil.rmtree(run_dir, ignore_errors=True)
            print(f"   PASS ({time.monotonic() - t0:.1f}s)", flush=True)
        except Exception as exc:
            import traceback
            print(f"   FAIL ({time.monotonic() - t0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
            traceback.print_exc()
            fails.append(sid)

    n = len(picked)
    print(
        f"SCENARIOS {n - len(fails)}/{n} PASS in {time.monotonic() - t_all:.1f}s"
        + (f" (failed: {', '.join(fails)})" if fails else ""),
        flush=True,
    )
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
