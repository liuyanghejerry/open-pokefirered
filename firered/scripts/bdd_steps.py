#!/usr/bin/env python3
"""Regex-matched Gherkin step vocabulary for firered/scripts/bdd.py."""

import json
import re
import shutil

from frlg import Game, boot_fresh, new_run_dir, require
import playthrough_frlg as p
from save_builder import SaveBuilder, resolve_item, resolve_species
from scenarios import _open_start_root, _step_into_route1_wild_battle


class Context:
    def __init__(self):
        self.tmpdir = new_run_dir("frlg-bdd-")
        self.game: Game | None = None
        self.builder: SaveBuilder | None = None
        self.memory: dict = {}

    def g(self) -> Game:
        if self.game is None:
            self.fresh_game()
        return self.game

    def fresh_game(self) -> Game:
        self.close_game()
        self.game = boot_fresh(save_path=self.tmpdir / "save.json", cwd=self.tmpdir, automatic_repels=False)
        return self.game

    def close_game(self):
        if self.game is not None:
            run_dir = self.game.run_dir
            self.game.close()
            if run_dir != self.tmpdir:
                shutil.rmtree(run_dir, ignore_errors=True)
            self.game = None

    def close(self):
        self.close_game()
        shutil.rmtree(self.tmpdir, ignore_errors=True)


STEPS = {"given": [], "when": [], "then": []}


def _register(kind: str, pattern: str):
    rx = re.compile(pattern)

    def deco(fn):
        STEPS[kind].append((rx, fn))
        return fn
    return deco


def given(pattern: str):
    return _register("given", pattern)


def when(pattern: str):
    return _register("when", pattern)


def then(pattern: str):
    return _register("then", pattern)


def match(step):
    for rx, fn in STEPS[step.kind]:
        m = rx.fullmatch(step.text)
        if m:
            kwargs = {
                k: (int(v) if isinstance(v, str) and v.isdigit() else v)
                for k, v in m.groupdict().items()
            }
            return fn, kwargs
    raise AssertionError(f"no '{step.kind}' step matches: {step.text!r}")


# ── Given: live / constructed saves ─────────────────────────────────────
@given(r"a fresh game")
def _(ctx: Context):
    ctx.fresh_game()


@given(r"a booted game")
def _(ctx: Context):
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_1F", 8, 6)
    sb.last_heal("PalletTown_PlayersHouse_1F", 8, 6)
    sav = sb.write(ctx.tmpdir / "save.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 300)


@given(r"the player has an? (?P<species>[A-Za-z_]+) at level (?P<level>\d+)")
def _(ctx: Context, species: str, level: int):
    sp = resolve_species(species)
    ctx.g().cmd(cmd="set_flag", name="FLAG_SYS_POKEMON_GET", value=True)
    ctx.g().cmd(cmd="set_flag", name="FLAG_SYS_POKEDEX_GET", value=True)
    ctx.g().cmd(cmd="give_pokemon", species=sp, level=level)


@given(r"the player has (?P<qty>\d+) (?P<item>[A-Za-z0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    ctx.g().cmd(cmd="give_item", item=resolve_item(item), qty=qty)


@given(r"the leader's experience is recorded")
def _(ctx: Context):
    ctx.g().save()
    ctx.memory["exp0"] = json.loads(ctx.g().save_path.read_text())["party"][0]["exp"]


@given(r"the pause menu is open")
def _(ctx: Context):
    _open_start_root(ctx.g())


@given(r"a constructed save")
def _(ctx: Context):
    ctx.builder = SaveBuilder()


@given(r"a champion save")
def _(ctx: Context):
    ctx.builder = SaveBuilder().champion()


@given(r"a postgame save")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(sapphire_done=True)


@given(r"a pre-sapphire national dex save")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(sapphire_done=False)


@given(r"the save has an? (?P<species>[A-Za-z_]+) at level (?P<level>\d+)")
def _(ctx: Context, species: str, level: int):
    ctx.builder.party_add(species, level)


@given(r"the save has (?P<amount>\d+) money")
def _(ctx: Context, amount: int):
    ctx.builder.money(amount)


@given(r"the save has (?P<qty>\d+) (?P<item>[A-Za-z0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    ctx.builder.give_item(item, qty)


@given(r"the save has the flag (?P<name>FLAG_[A-Z_0-9]+)")
def _(ctx: Context, name: str):
    ctx.builder.flag(name, True)


@given(r"the save has a complete National Pokedex")
def _(ctx: Context):
    ctx.builder.dex_national_complete()


@given(r"the save starts on (?P<map_name>[A-Za-z0-9_]+) at \((?P<x>\d+),(?P<y>\d+)\)")
def _(ctx: Context, map_name: str, x: int, y: int):
    ctx.builder.position(map_name, x, y)


# ── When: real actions ──────────────────────────────────────────────────
@when(r"the game boots from the save")
def _(ctx: Context):
    require(ctx.builder is not None, "Given a constructed/champion/postgame save first")
    sav = ctx.builder.write(ctx.tmpdir / "save.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 400)


@when(r"the driver attempts to give pokemon (?P<species>[A-Za-z_]+)")
def _(ctx: Context, species: str):
    ctx.memory["last_resp"] = ctx.g().d.cmd(cmd="give_pokemon", species=species, level=5)


@when(r"the player triggers a wild battle on (?P<map_name>[A-Za-z0-9_]+)")
def _(ctx: Context, map_name: str):
    b = _step_into_route1_wild_battle(ctx.g(), map_name=map_name)
    ctx.memory["pos_at_battle"] = ctx.g().pos()
    ctx.memory["wild_foe"] = b["foe"]


@when(r"the player runs from the battle")
def _(ctx: Context):
    g = ctx.g()
    g.battle_action("RUN")
    for _ in range(240):
        if not g.in_battle_chain():
            break
        g.tap("a", gap=4)
    g.wait("control_ready", 400)


@when(r"the player fights until the battle ends")
def _(ctx: Context):
    g = ctx.g()
    for _ in range(1200):
        st = g.st()
        if not g.in_battle_chain(st):
            break
        b = st.get("battle") or {}
        if b.get("phase") == "menu":
            g.battle_menu_to(0)
        g.tap("a", gap=4)


@when(r"the whiteout settles")
def _(ctx: Context):
    g = ctx.g()
    for _ in range(900):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return
        g.tap("a", gap=4)
    raise AssertionError(f"whiteout did not settle: {g.pos()}")


@when(r"the player throws up to (?P<count>\d+) (?P<ball>[A-Za-z_ ]+)")
def _(ctx: Context, count: int, ball: str):
    res = ctx.g().catch_mon(ball=resolve_item(ball), balls=count)
    require(res == "caught", f"expected catch, got {res}")


@when(r"the player selects (?P<action>[A-Za-zéÉ_]+) from START")
def _(ctx: Context, action: str):
    g = ctx.g()
    _open_start_root(g)
    g.menu_action_to(action)
    g.tap("a", gap=8)
    for _ in range(80):
        menu = g.st().get("menu") or {}
        if not menu.get("locked") and not menu.get("entry") and menu.get("state") != "root":
            return
        if g.st()["mode"] == "overworld" and action == "EXIT":
            return
        g.step(4)


@when(r"the player backs out to START")
def _(ctx: Context):
    g = ctx.g()
    for _ in range(80):
        menu = g.st().get("menu") or {}
        if menu.get("state") == "root" and not menu.get("locked") and not menu.get("entry"):
            return
        g.tap("b", gap=8)
    raise AssertionError(f"did not return to START root: {g.st().get('menu')}")


@when(r"the player closes START via EXIT")
def _(ctx: Context):
    g = ctx.g()
    g.menu_action_to("EXIT")
    g.tap("a", gap=8)
    g.wait("control_ready", 300)


@when(r"the player opens OPTION and toggles text speed")
def _(ctx: Context):
    g = ctx.g()
    ctx.memory["ts0"] = g.st()["tspeed"]
    _open_start_root(g)
    g.menu_action_to("OPTION")
    g.tap("a", gap=8)
    for _ in range(80):
        menu = g.st().get("menu") or {}
        if g.st().get("option_menu") is not None and not menu.get("locked") and not menu.get("entry"):
            break
        g.step(4)
    for _ in range(10):
        g.tap("right", gap=8)
        if g.st()["tspeed"] != ctx.memory["ts0"]:
            break
    ctx.memory["ts1"] = g.st()["tspeed"]
    for _ in range(60):
        if g.st()["mode"] == "overworld":
            break
        g.tap("b", gap=8)


@when(r"the player saves the game via START")
def _(ctx: Context):
    from trainer_tower_playthrough import save_with_menu
    g = ctx.g()
    save_with_menu(g)
    ctx.memory["pre_save"] = (
        g.pos(),
        g.st()["money"],
        [(m["sp"], m["lv"], m["hp"]) for m in g.st()["party"]],
        g.st()["bag"],
    )


@when(r"the game is rebooted from the save")
def _(ctx: Context):
    ctx.close_game()
    ctx.game = Game(save_path=ctx.tmpdir / "save.json", cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 400)


@when(r"the player walks north out of Pallet Town")
def _(ctx: Context):
    from sidequests import walk_seam
    walk_seam(ctx.g(), "up", "Route1")


@when(r"the player talks to the Indigo League guard")
def _(ctx: Context):
    from league_rematch_playthrough import verify_pre_sapphire_guard_block
    ctx.memory["guard_text"] = verify_pre_sapphire_guard_block(ctx.g())


@when(r"the player talks to the Game Freak Designer")
def _(ctx: Context):
    g = ctx.g()
    p.walk(g, 3, 9, tries=200)
    g.face("up")
    g.tap("a", gap=2)
    for _ in range(900):
        st = g.st()
        dip = st.get("diploma")
        if dip and dip.get("ready"):
            ctx.memory["diploma_national"] = dip["national"]
            g.tap("a", gap=2)
        elif "diploma_national" in ctx.memory and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return
        elif st["mode"] == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(4)
    raise AssertionError("Diploma never opened and returned to overworld")


# ── Then: assertions ────────────────────────────────────────────────────
@then(r"the bag contains (?P<qty>\d+) (?P<item>[A-Za-z0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    actual = ctx.g().bag_count(resolve_item(item))
    require(actual == qty, f"expected {qty} {item}, got {actual}")


@then(r"the bag has fewer than (?P<qty>\d+) (?P<item>[A-Za-z0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    actual = ctx.g().bag_count(resolve_item(item))
    require(actual < qty, f"expected < {qty} {item}, got {actual}")


@then(r"the engine refuses the command")
def _(ctx: Context):
    resp = ctx.memory.get("last_resp") or {}
    require(not resp.get("ok"), f"expected command failure, got {resp}")


@then(r"the party has (?P<count>\d+) Pokemon")
def _(ctx: Context, count: int):
    party = ctx.g().st()["party"]
    require(len(party) == count, f"expected {count} party mons, got {len(party)}: {party}")


@then(r"the party contains an? (?P<species>[A-Za-z_]+)")
def _(ctx: Context, species: str):
    sp = resolve_species(species)
    party = ctx.g().st()["party"]
    require(any(m["sp"] == sp for m in party), f"{sp} not in party: {party}")


@then(r"the party leader is level (?P<level>\d+)")
def _(ctx: Context, level: int):
    lv = ctx.g().st()["party"][0]["lv"]
    require(lv == level, f"expected leader level {level}, got {lv}")


@then(r"the screen is (?P<mode>[a-z\-]+)")
def _(ctx: Context, mode: str):
    st = ctx.g().st()
    if mode == "party":
        require((st.get("menu") or {}).get("state") == "party", f"expected party menu: {st.get('menu')}")
    elif mode == "start-menu":
        require((st.get("menu") or {}).get("state") == "root", f"expected start root: {st.get('menu')}")
    else:
        require(st["mode"] == mode, f"expected mode {mode!r}, got {st['mode']!r}")


@then(r"the player has not moved from the battle tile")
def _(ctx: Context):
    require(ctx.g().pos() == ctx.memory["pos_at_battle"], f"{ctx.g().pos()} != {ctx.memory['pos_at_battle']}")


@then(r"the leader has gained experience")
def _(ctx: Context):
    ctx.g().save()
    exp1 = json.loads(ctx.g().save_path.read_text())["party"][0]["exp"]
    require(exp1 > ctx.memory["exp0"], f"EXP did not increase: {ctx.memory['exp0']} -> {exp1}")


@then(r"the player is on (?P<map_name>[A-Za-z0-9_]+)")
def _(ctx: Context, map_name: str):
    require(ctx.g().pos()[0] == map_name, f"expected {map_name}, at {ctx.g().pos()}")


@then(r"the player is at \((?P<x>\d+),(?P<y>\d+)\)")
def _(ctx: Context, x: int, y: int):
    require(ctx.g().pos()[1:] == (x, y), f"expected ({x},{y}), at {ctx.g().pos()}")


@then(r"the party is fully healed")
def _(ctx: Context):
    party = ctx.g().st()["party"]
    require(all(m["hp"] == m["max"] for m in party), f"party not healed: {party}")


@then(r"the player has (?P<amount>\d+) money")
def _(ctx: Context, amount: int):
    actual = ctx.g().st()["money"]
    require(actual == amount, f"expected ¥{amount}, got ¥{actual}")


@then(r"the flag (?P<name>FLAG_[A-Z_0-9]+) is set")
def _(ctx: Context, name: str):
    require(name in ctx.g().st()["flags"], f"flag {name} is not set")


@then(r"no story script intercepts the player")
def _(ctx: Context):
    st = ctx.g().st()
    require(st["mode"] == "overworld" and not st.get("script") and not st.get("locked"), f"intercepted: {st}")


@then(r"the text speed has changed and persists")
def _(ctx: Context):
    require(ctx.memory["ts1"] != ctx.memory["ts0"], "text speed did not change")
    require(ctx.g().st()["tspeed"] == ctx.memory["ts1"], "text speed did not persist")


@then(r"the engine reports NPCs on the current map")
def _(ctx: Context):
    npcs = ctx.g().d.npcs()
    require(len(npcs) > 0, "expected at least one NPC on map")


@then(r"the saved state matches the pre-save snapshot")
def _(ctx: Context):
    g = ctx.g()
    after = (
        g.pos(),
        g.st()["money"],
        [(m["sp"], m["lv"], m["hp"]) for m in g.st()["party"]],
        g.st()["bag"],
    )
    require(after == ctx.memory["pre_save"], f"mismatch:\nbefore={ctx.memory['pre_save']}\nafter={after}")


@then(r"the guard blocks entry because Lorelei is absent")
def _(ctx: Context):
    require("LORELEI" in ctx.memory.get("guard_text", ""), f"unexpected guard text: {ctx.memory.get('guard_text')!r}")
    require(ctx.g().pos()[0] == "IndigoPlateau_PokemonCenter_1F", "must remain in Indigo Center")


@then(r"the Cerulean Cave entrance is unguarded")
def _(ctx: Context):
    require(ctx.g().npc_at(1, 13) is None, f"Cerulean Cave guard still at (1,13): {ctx.g().npc_at(1, 13)}")


@then(r"the National Diploma was awarded")
def _(ctx: Context):
    require(ctx.memory.get("diploma_national") is True, f"expected National Diploma: {ctx.memory}")
