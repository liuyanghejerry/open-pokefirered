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
        cr = self.memory.pop("cold_root", None)
        if cr is not None:
            cr.close()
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


# ── zh-CN Pokémon Center & Poké Mart steps ──────────────────────────────
@given(r"构造一份自定义存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+)")
def _(ctx: Context, level: int, species: str):
    ctx.builder.party_add(species, level)


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 当前HP为 (?P<hp>\d+)")
def _(ctx: Context, level: int, species: str, hp: int):
    ctx.builder.party_add(species, level, hp=hp)


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 当前HP为 (?P<hp>\d+) 状态为 (?P<status>[A-Za-z]+)")
def _(ctx: Context, level: int, species: str, hp: int, status: str):
    st_val = {"Sleep": 2} if status == "Sleep" else status
    ctx.builder.party_add(species, level, hp=hp, status=st_val)


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 努力值为 (?P<evs>[0-9,]+)")
def _(ctx: Context, level: int, species: str, evs: str):
    ev_list = [int(x) for x in evs.split(",")]
    ctx.builder.party_add(species, level, evs=ev_list)


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 作为剩余 (?P<cycles>\d+) 周期的蛋")
def _(ctx: Context, level: int, species: str, cycles: int):
    ctx.builder.party_add(species, level, is_egg=True, egg_steps=cycles)


@given(r"存档持有 (?P<amount>\d+) 金币")
def _(ctx: Context, amount: int):
    ctx.builder.money(amount)


@given(r"存档背包持有 (?P<qty>\d+) 个 (?P<item>[A-Z_0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    ctx.builder.give_item(item, qty)


@given(r"存档起始位置在 (?P<map_name>[A-Za-z0-9_]+) 的 \((?P<x>\d+),(?P<y>\d+)\)")
def _(ctx: Context, map_name: str, x: int, y: int):
    ctx.builder.position(map_name, x, y)


@when(r"从该存档启动游戏")
def _(ctx: Context):
    require(ctx.builder is not None, "先使用 假设 构造存档")
    sav = ctx.builder.write(ctx.tmpdir / "save.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 400)


@when(r"玩家与宝可梦中心乔伊对话并选择 (?P<answer>YES|NO|B)")
def _(ctx: Context, answer: str):
    from pokecenter_regression import talk_nurse
    ctx.memory["nurse_res"] = talk_nurse(ctx.g(), answer=answer)


@when(r"玩家在友好商店尝试购买 (?P<qty>\d+) 个 (?P<item>[A-Z_0-9_ ]+)")
def _(ctx: Context, qty: int, item: str):
    from pokemart_regression import attempt_buy_expect_refusal, open_mart
    g = ctx.g()
    if g.st().get("shop") is None:
        open_mart(g)
    ctx.memory["mart_refusal"] = attempt_buy_expect_refusal(g, resolve_item(item), qty=qty)


@when(r"玩家在友好商店尝试购买 (?P<item>[A-Z_0-9_ ]+)")
def _(ctx: Context, item: str):
    from pokemart_regression import attempt_buy_expect_refusal, open_mart
    g = ctx.g()
    if g.st().get("shop") is None:
        open_mart(g)
    ctx.memory["mart_refusal"] = attempt_buy_expect_refusal(g, resolve_item(item), qty=None)
    g.shop_close()


@when(r"玩家继续在当前商店购买 (?P<qty>\d+) 个 (?P<item>[A-Z_0-9_ ]+) 并退出商店")
def _(ctx: Context, qty: int, item: str):
    g = ctx.g()
    g.shop_buy(resolve_item(item), qty)
    g.shop_close()


@then(r"队伍首宠当前HP仍为 (?P<hp>\d+) 且状态为 (?P<status>[A-Za-z]+)")
def _(ctx: Context, hp: int, status: str):
    mon = ctx.g().st()["party"][0]
    require(mon["hp"] == hp and mon["status"] == status, f"expected HP={hp} status={status}, got {mon}")


@then(r"宝可梦中心累计使用次数为 (?P<count>\d+)")
def _(ctx: Context, count: int):
    actual = ctx.g().st().get("pokecenter_uses")
    require(actual == count, f"expected pokecenter_uses == {count}, got {actual}")


@then(r"所有非蛋宝可梦HP回满且无异常状态")
def _(ctx: Context):
    non_eggs = [m for m in ctx.g().st()["party"] if not m["is_egg"]]
    require(non_eggs and all(m["hp"] == m["max"] and m["status"] == "None" for m in non_eggs),
            f"non-egg party members not healed: {non_eggs}")


@then(r"队伍中的蛋仍保持未孵化且剩余周期为 (?P<cycles>\d+)")
def _(ctx: Context, cycles: int):
    eggs = [m for m in ctx.g().st()["party"] if m["is_egg"]]
    require(len(eggs) == 1 and eggs[0]["egg_steps"] == cycles, f"egg state mismatch: {eggs}")


@then(r"店员因金币不足拒绝交易")
def _(ctx: Context):
    msg = (ctx.memory.get("mart_refusal") or "").lower()
    require("money" in msg, f"expected insufficient-money refusal, got {msg!r}")


@then(r"店员因背包空间不足拒绝交易")
def _(ctx: Context):
    msg = (ctx.memory.get("mart_refusal") or "").lower()
    require("no more room" in msg, f"expected bag-full refusal, got {msg!r}")


@then(r"玩家当前金币为 (?P<amount>\d+)")
def _(ctx: Context, amount: int):
    actual = ctx.g().st()["money"]
    require(actual == amount, f"expected ¥{amount}, got ¥{actual}")


@then(r"背包中 (?P<item>[A-Z_0-9_ ]+) 数量为 (?P<qty>\d+)")
def _(ctx: Context, item: str, qty: int):
    actual = ctx.g().bag_count(resolve_item(item))
    require(actual == qty, f"expected {qty}x {item}, got {actual}")


@then(r"友好商店累计成交次数为 (?P<count>\d+)")
def _(ctx: Context, count: int):
    actual = ctx.g().st().get("shop_uses")
    require(actual == count, f"expected shop_uses == {count}, got {actual}")


@when(r"玩家从背包对第 (?P<slot>\d+) 号宝可梦使用 (?P<item>[A-Z_0-9_]+)")
def _(ctx: Context, slot: int, item: str):
    from item_use_regression import use_party_item
    use_party_item(ctx.g(), resolve_item(item), slot=slot)


@when(r"玩家从背包尝试对第 (?P<slot>\d+) 号宝可梦使用 (?P<item>[A-Z_0-9_]+) 被拒")
def _(ctx: Context, slot: int, item: str):
    from item_use_regression import use_party_item
    use_party_item(ctx.g(), resolve_item(item), slot=slot, expect_refusal=True)


@when(r"玩家用招式机盒给第 (?P<slot>\d+) 号宝可梦教学 (?P<machine>(?:TM|HM)\d\d)")
def _(ctx: Context, slot: int, machine: str):
    ctx.g().teach_machine(machine, slot=slot)


@then(r"第 (?P<slot>\d+) 号宝可梦当前HP为 (?P<hp>\d+) 且亲密度为 (?P<friendship>\d+)")
def _(ctx: Context, slot: int, hp: int, friendship: int):
    m = ctx.g().st()["party"][slot]
    require(m["hp"] == hp and m["friendship"] == friendship,
            f"expected hp={hp} friendship={friendship}, got {m}")


@then(r"第 (?P<slot>\d+) 号宝可梦状态为 (?P<status>[A-Za-z]+)")
def _(ctx: Context, slot: int, status: str):
    m = ctx.g().st()["party"][slot]
    require(m["status"] == status, f"expected status={status}, got {m}")


@then(r"第 (?P<slot>\d+) 号宝可梦努力值总和为 (?P<total>\d+)")
def _(ctx: Context, slot: int, total: int):
    evs = ctx.g().st()["party"][slot]["evs"]
    require(sum(evs) == total, f"expected sum(evs)=={total}, got {evs}")


@then(r"第 (?P<slot>\d+) 号宝可梦已学会 (?P<m1>[A-Z_0-9]+) 与 (?P<m2>[A-Z_0-9]+)")
def _(ctx: Context, slot: int, m1: str, m2: str):
    moves = ctx.g().st()["party"][slot]["moves"]
    require(m1 in moves and m2 in moves, f"expected {m1} & {m2} in {moves}")


# ── 五大新增专题 BDD 步骤（招式 / 特性 / PC / 游戏城 / 狩猎地带） ─────────────

@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 携带招式 (?P<moves>[A-Z_0-9,]+)")
def _(ctx: Context, level: int, species: str, moves: str):
    ctx.builder.party_add(species, level, moves=[m.strip() for m in moves.split(",") if m.strip()])


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 特性为 (?P<ability>[A-Z_0-9]+) 携带招式 (?P<moves>[A-Z_0-9,]+)")
def _(ctx: Context, level: int, species: str, ability: str, moves: str):
    ctx.builder.party_add(species, level, ability=ability, moves=[m.strip() for m in moves.split(",") if m.strip()])


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 特性槽为 (?P<slot>\d+)")
def _(ctx: Context, level: int, species: str, slot: int):
    ctx.builder.party_add(species, level, ability_slot=slot)


@given(r"存档设置剧情标记 (?P<flag>FLAG_[A-Z_0-9]+)")
def _(ctx: Context, flag: str):
    ctx.builder.flag(flag, True)
    if flag == "FLAG_SYS_PC_STORAGE_DISABLED":
        ctx.builder.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 2)
    elif flag == "FLAG_HIDE_FOUR_ISLAND_RIVAL":
        ctx.builder.var("VAR_MAP_SCENE_FOUR_ISLAND", 1)


@given(r"存档持有 (?P<coins>\d+) 代币")
def _(ctx: Context, coins: int):
    ctx.builder.coins(coins)


@given(r"存档填满 6 只队伍宝可梦")
def _(ctx: Context):
    for sp in ("CHARIZARD", "LAPRAS", "ZAPDOS", "SNORLAX", "NIDOKING", "PIDGEOT"):
        if len(ctx.builder.data["party"]) < 6:
            ctx.builder.party_add(sp, 40)


@given(r"存档处于狩猎模式剩余 (?P<steps>\d+) 步且持有 (?P<balls>\d+) 颗狩猎球")
def _(ctx: Context, steps: int, balls: int):
    ctx.builder.data["safari_active"] = True
    ctx.builder.data["safari_steps"] = steps
    ctx.builder.var("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 2)
    ctx.builder.give_item("SAFARI_BALL", balls)


@when(r"玩家在草丛触发一场野生战斗")
def _(ctx: Context):
    _step_into_route1_wild_battle(ctx.g())


@when(r"玩家朝上对话触发定点野生战斗")
def _(ctx: Context):
    g = ctx.g()
    g.face("up")
    for _ in range(320):
        if g.battle_state() and g.battle_state().get("phase") == "menu":
            return
        g.tap("a", gap=4)
    raise AssertionError(f"static wild battle did not reach menu: {g.st()['mode']}")


def _use_battle_move_slot(g: Game, slot: int):
    g.battle_action("FIGHT")
    g.battle_move_to(slot)
    g.tap("a", gap=4)
    for _ in range(420):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked"):
            return
        b = st.get("battle") or {}
        if b.get("phase") == "menu":
            return
        g.tap("a", gap=3)


@when(r"玩家在战斗中使用第 (?P<slot>\d+) 格招式")
def _(ctx: Context, slot: int):
    _use_battle_move_slot(ctx.g(), slot)


@when(r"玩家在战斗中使用第 (?P<slot>\d+) 格招式击败野生对手")
def _(ctx: Context, slot: int):
    g = ctx.g()
    _use_battle_move_slot(g, slot)
    for _ in range(360):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked"):
            return
        if g.steer_level_up_learning(st):
            continue
        g.tap("a", gap=3)
    require(g.st()["mode"] == "overworld", f"expected return to overworld after KO: {g.st()['mode']}")


@when(r"玩家将第 (?P<slot>\d+) 号队伍宝可梦存入 BOX 1 并重新取出")
def _(ctx: Context, slot: int):
    import pc_playthrough as pc
    g = ctx.g()
    sp = g.st()["party"][slot]["sp"]
    pc.open_storage(g, 1)  # DEPOSIT
    pc.deposit(g, slot, sp, 0)
    pc.close_storage(g)
    pc.open_storage(g, 0)  # WITHDRAW
    pc.withdraw(g, 0, 0, sp)
    pc.close_storage(g)


@when(r"玩家在七之岛宝可梦中心尝试启动被封锁的PC终端")
def _(ctx: Context):
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=4)
    saw_dialog = False
    for _ in range(200):
        st = g.st()
        require(st.get("pc_storage") is None and st["mode"] != "pc",
                f"disabled Sevii PC must never enter pc mode: {st['mode']}")
        if st["mode"] == "dialog" or st.get("locked"):
            saw_dialog = True
            g.tap("a", gap=4)
        elif saw_dialog and st["mode"] == "overworld":
            break
        else:
            g.tap("a", gap=4)
    ctx.memory["pc_disabled_refused"] = saw_dialog and g.st()["mode"] == "overworld"


@when(r"玩家在卧室PC空仓尝试取出道具并随后存入 1 个 POTION")
def _(ctx: Context):
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=4)
    for _ in range(180):
        st = g.st()
        mb = st.get("mailbox_native") or {}
        ctrl = mb.get("controller") or mb.get("player_pc") or {}
        if "Top" in str(ctrl.get("task", "")) or st.get("pc_page") == 2:
            break
        g.tap("a", gap=4)
    # Enter ITEM STORAGE (row 0) -> pc_page == 2
    for _ in range(120):
        if g.st().get("pc_page") == 2:
            break
        g.tap("a", gap=4)
    # Cursor 0 = WITHDRAW ITEM on empty PC -> stays on page 2 with "There are no items."
    g.tap("a", gap=4)
    st_empty = g.st()
    require(st_empty.get("pc_page") == 2 and "There are no items" in (st_empty.get("pc_item_msg") or ""),
            f"expected empty PC withdraw refusal on page 2: {st_empty.get('pc_page')} / {st_empty.get('pc_item_msg')!r}")
    # Move down to DEPOSIT ITEM (cursor 1) -> page 4 -> find POTION -> deposit 1
    g.tap("down", gap=4)
    g.tap("a", gap=4)
    for _ in range(30):
        st = g.st()
        if st.get("pc_page") == 4:
            break
        g.step(4)
    bag_names = [row.split("x", 1)[0] for row in g.st()["bag"]]
    idx = bag_names.index("POTION")
    while (g.st().get("pc_cursor") or 0) < idx:
        g.tap("down", gap=3)
    g.tap("a", gap=4)  # opens quantity prompt (qty=1) for stack of 3
    if g.st().get("pc_qty") is not None:
        g.tap("a", gap=4)  # confirm qty=1
    # Back out cleanly to overworld
    for _ in range(120):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("mailbox_native"):
            break
        g.tap("b", gap=4)


@when(r"玩家与玉虹餐厅大叔对话领取硬币盒")
def _(ctx: Context):
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=4)
    for _ in range(200):
        st = g.st()
        if g.bag_count("COIN_CASE") == 1 and st["mode"] == "overworld" and not st.get("locked"):
            return
        g.tap("a", gap=4)
    require(g.bag_count("COIN_CASE") == 1, "expected COIN_CASE from Restaurant man")


@when(r"玩家前往游戏城柜台购买 50 枚代币")
def _(ctx: Context):
    g = ctx.g()
    g.cmd(cmd="warp", map="CeladonCity_GameCorner", x=6, y=4)
    g.step(16)
    g.wait("control_ready", 300)
    g.face("up")
    g.tap("a", gap=4)
    bought = False
    for _ in range(240):
        st = g.st()
        mc = st.get("mchoice")
        if mc is not None:
            if not bought:
                g.tap("a", gap=4)  # row 0 = 50 COINS ¥1,000
                bought = True
            else:
                g.tap("b", gap=4)  # exit clerk loop
        elif bought and st["mode"] == "overworld" and not st.get("locked"):
            return
        else:
            g.tap("a", gap=4)


@when(r"玩家打开左侧老虎机押注1枚后不拉杆直接退出")
def _(ctx: Context):
    g = ctx.g()
    g.face("left")
    g.tap("a", gap=4)
    for _ in range(240):
        st = g.st()
        sm = st.get("slot_machine") or {}
        if st["mode"] == "slots" and sm.get("betting_input_ready"):
            break
        if st["mode"] == "dialog":
            g.tap("a", gap=4)
        else:
            g.step(6)
    require(g.st()["mode"] == "slots", f"expected slots mode: {g.st()['mode']}")
    g.tap("down", gap=6)  # bet 1 coin (coins: 20 -> 19)
    for _ in range(60):
        if (g.st().get("slot_machine") or {}).get("betting_input_ready"):
            break
        g.step(4)
    g.tap("b", gap=6)  # open Quit prompt
    for _ in range(90):
        sm = g.st().get("slot_machine") or {}
        if sm.get("main") == "Quit" and sm.get("main_state") == 2:
            break
        g.step(4)
    g.tap("a", gap=6)  # YES -> quit & refund unspun bet
    g.wait("control_ready", 300)


@when(r"玩家在宝可梦景品柜台兑换第 0 项 ABRA")
def _(ctx: Context):
    g = ctx.g()
    coins0 = g.st()["coins"]
    g.face("up")
    g.tap("a", gap=4)
    for _ in range(320):
        st = g.st()
        paid = st["coins"] < coins0
        if paid and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            return
        if paid and (st.get("dchoice_live") or ((st.get("field_interaction") or {}).get("yes_no"))
                     or ((st.get("native_field_message") or {}).get("yes_no"))):
            g.tap("b", gap=4)  # NO to nickname
        else:
            g.tap("a", gap=4)


@when(r"玩家向上走入狩猎地带检票口并确认入园")
def _(ctx: Context):
    g = ctx.g()
    for _ in range(120):
        st = g.st()
        if st["safari"][0] and st["map"] == "SafariZone_Center" and st["mode"] == "overworld" and not st.get("locked"):
            return
        if st.get("mchoice") or st["mode"] == "dialog" or st.get("script") or st.get("locked"):
            g.tap("a", gap=4)
            continue
        g.face("up")
        g.d.press("up")
        g.step(14)
    p.page_scene(g)
    require(g.st()["map"] == "SafariZone_Center", f"expected SafariZone_Center, got {g.st()['map']}")


@when(r"玩家在狩猎地带走完600步触发广播退场")
def _(ctx: Context):
    g = ctx.g()
    # Step up 1 tile to (26, 29) non-grass floor, then oscillate (25, 29) <-> (26, 29) until 600 steps expire!
    g.face("up")
    g.d.press("up")
    g.step(18)
    dirs = ("left", "right")
    idx = 0
    for _ in range(640):
        st = g.st()
        if st["map"] != "SafariZone_Center" or not st["safari"][0] or st["mode"] != "overworld" or st.get("locked") or st.get("script"):
            break
        d_name = dirs[idx & 1]
        idx += 1
        g.d.press(d_name)
        g.step(9)  # turn in place (8 frames)
        g.d.press(d_name)
        g.step(17)  # walk 1 tile (16 frames)
    for _ in range(360):
        st = g.st()
        if st["map"] == "FuchsiaCity_SafariZone_Entrance" and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            return
        g.tap("a", gap=4)


@when(r"玩家在园长家将金假牙交还给园长")
def _(ctx: Context):
    g = ctx.g()
    g.face("right")  # from (2, 5) facing Warden at (3, 5)
    g.tap("a", gap=6)
    for _ in range(280):
        st = g.st()
        if g.bag_count("HM04") == 1 and g.bag_count("GOLD_TEETH") == 0 and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            return
        g.tap("a", gap=4)


@then(r"敌方当前HP恰好为 (?P<hp>\d+)")
def _(ctx: Context, hp: int):
    b = ctx.g().battle_state()
    require(b.get("foe_hp") == hp, f"expected foe_hp == {hp}, got {b.get('foe_hp')}")


@then(r"战斗立即结束并返回大地图")
def _(ctx: Context):
    st = ctx.g().st()
    require(st["mode"] == "overworld" and not ctx.g().battle_state(), f"expected overworld, got {st['mode']}")


@then(r"我方出战宝可梦当前属性为电属性")
def _(ctx: Context):
    b = ctx.g().battle_state()
    # TYPE_ELECTRIC == 13 in FireRed pokedex.json
    require(b.get("player_types") == [13], f"expected player_types == [13] (TYPE_ELECTRIC), got {b.get('player_types')}")


@then(r"玩家当前金币大于 (?P<amount>\d+)")
def _(ctx: Context, amount: int):
    actual = ctx.g().st()["money"]
    require(actual > amount, f"expected money > {amount}, got {actual}")


@then(r"战场当前天气编号为 (?P<weather>\d+)")
def _(ctx: Context, weather: int):
    b = ctx.g().battle_state()
    require(b.get("weather") == weather, f"expected weather == {weather}, got {b.get('weather')}")


@then(r"我方出战宝可梦HP仍为 (?P<hp>\d+)")
def _(ctx: Context, hp: int):
    b = ctx.g().battle_state()
    require(b.get("hp") == hp, f"expected player battle hp == {hp}, got {b.get('hp')}")


@then(r"存档中第 (?P<slot>\d+) 号宝可梦进化为 (?P<species>[A-Z_0-9]+) 且特性为 (?P<ability>[A-Z_0-9]+)")
def _(ctx: Context, slot: int, species: str, ability: str):
    g = ctx.g()
    g.save()
    saved_mon = json.loads(g.save_path.read_text())["party"][slot]
    require(saved_mon["species"] == species and saved_mon["ability"] == ability,
            f"expected {species}/{ability}, got {saved_mon['species']}/{saved_mon['ability']}")


@then(r"PC终端提示服务不可用并直接返回大地图")
def _(ctx: Context):
    require(ctx.memory.get("pc_disabled_refused") is True, "expected Sevii disabled PC refusal")


@then(r"PC道具仓中 (?P<item>[A-Z_0-9_]+) 数量为 (?P<qty>\d+)")
def _(ctx: Context, item: str, qty: int):
    pc_items = ctx.g().st().get("pc_items") or []
    counts = {row.split("x", 1)[0]: int(row.split("x", 1)[1]) for row in pc_items if "x" in row}
    actual = counts.get(resolve_item(item), 0)
    require(actual == qty, f"expected {qty}x {item} in pc_items, got {actual} ({pc_items})")


@then(r"玩家当前代币数为 (?P<coins>\d+)")
def _(ctx: Context, coins: int):
    actual = ctx.g().st()["coins"]
    require(actual == coins, f"expected coins == {coins}, got {actual}")


@then(r"PC盒子总寄放宝可梦数量为 (?P<count>\d+)")
def _(ctx: Context, count: int):
    total = sum(ctx.g().st().get("boxed") or [])
    require(total == count, f"expected total boxed mons == {count}, got {total}")


@then(r"玩家位于 (?P<map_name>[A-Za-z0-9_]+) 且狩猎步数为 (?P<steps>\d+)")
def _(ctx: Context, map_name: str, steps: int):
    st = ctx.g().st()
    require(st["map"] == map_name and st["safari"] == [1, steps],
            f"expected {map_name} safari=[1, {steps}], got map={st['map']} safari={st['safari']}")


@then(r"玩家退回 (?P<map_name>[A-Za-z0-9_]+) 且狩猎球清零")
def _(ctx: Context, map_name: str):
    g = ctx.g()
    st = g.st()
    require(st["map"] == map_name and st["safari"][0] == 0 and g.bag_count("SAFARI_BALL") == 0,
            f"expected {map_name} safari=[0,0] balls=0, got map={st['map']} safari={st['safari']} balls={g.bag_count('SAFARI_BALL')}")


# ── Field Moves (`field_moves.zh.feature`) ─────────────────────────────────

@when(r"玩家从队伍菜单尝试对第 (?P<slot>\d+) 号宝可梦发动场外招式 (?P<move>[A-Z_]+)")
def _(ctx: Context, slot: int, move: str):
    from playthrough_frlg import pick_field_move
    from field_moves_regression import _close_menu_to_overworld, _menu_msg
    g = ctx.g()
    pick_field_move(g, move, slot=slot)
    ctx.memory["fm_refusal"] = _menu_msg(g)
    _close_menu_to_overworld(g)


@then(r"队伍菜单因缺少徽章拒绝发动场外招式")
def _(ctx: Context):
    msg = ctx.memory.get("fm_refusal") or ""
    require("until a new BADGE is obtained" in msg, f"expected badge refusal, got {msg!r}")


@when(r"存档持有蓝色徽章重启并从队伍菜单发动场外招式 (?P<move>[A-Z_]+)")
def _(ctx: Context, move: str):
    from playthrough_frlg import pick_field_move
    from field_moves_regression import _wait_field_effect_done
    require(ctx.builder is not None, "Given a constructed save first")
    ctx.builder.badges(0x02)
    sav = ctx.builder.write(ctx.tmpdir / "save_badge2.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 400)
    pick_field_move(ctx.game, move, slot=0)
    _wait_field_effect_done(ctx.game, min_frames=220)


@then(r"角色周围3x3高草被全部割除且累计居合斩次数为 (?P<uses>\d+)")
def _(ctx: Context, uses: int):
    st = ctx.g().st()
    require(st.get("grass_3x3") == 0 and st.get("cut_uses") == uses,
            f"expected grass_3x3==0 and cut_uses=={uses}, got grass={st.get('grass_3x3')} cut_uses={st.get('cut_uses')}")


@when(r"玩家使用第 (?P<user>\d+) 号宝可梦的 SOFT_BOILED 先对第 (?P<egg_slot>\d+) 号蛋尝试再为第 (?P<recipient>\d+) 号宝可梦回血并按B退出")
def _(ctx: Context, user: int, egg_slot: int, recipient: int):
    from playthrough_frlg import pick_field_move
    from field_moves_regression import _close_menu_to_overworld, _menu_msg
    g = ctx.g()
    st0 = g.st()
    ctx.memory["sb_user_max"] = st0["party"][user]["max"]
    ctx.memory["sb_rec_before"] = st0["party"][recipient]["hp"]
    pick_field_move(g, "SOFT_BOILED", slot=user)

    def _pick(target: int):
        for _ in range(25):
            m = g.st().get("menu") or {}
            if m.get("entry") or m.get("locked"):
                g.step(4)
                continue
            cur = m.get("party_cursor", 0)
            if cur == target:
                g.tap("a", gap=4)
                return
            g.tap("down" if cur < target else "up", gap=3)
        raise AssertionError(f"failed to select slot {target}")

    _pick(egg_slot)
    require("can't be used on" in _menu_msg(g), f"Egg must refuse SOFT_BOILED: {_menu_msg(g)!r}")
    _pick(recipient)
    require("HP was restored" in _menu_msg(g), f"expected HP restored message: {_menu_msg(g)!r}")
    g.tap("b", gap=4)
    _close_menu_to_overworld(g)


@then(r"第 (?P<recipient>\d+) 号宝可梦HP增加施放者最大HP的五分之一且玩家成功退回大地图")
def _(ctx: Context, recipient: int):
    st = ctx.g().st()
    give = ctx.memory["sb_user_max"] // 5
    expected = ctx.memory["sb_rec_before"] + give
    require(st["party"][recipient]["hp"] == expected and st["mode"] == "overworld",
            f"expected hp=={expected} and mode==overworld, got hp={st['party'][recipient]['hp']} mode={st['mode']}")


@when(r"玩家从背包使用 MAX_REPEL 后原地发动场外招式 SWEET_SCENT")
def _(ctx: Context):
    from playthrough_frlg import pick_field_move
    from field_moves_regression import _flee_wild_battle, _wait_field_effect_done
    from item_use_regression import use_field_bag_direct
    g = ctx.g()
    use_field_bag_direct(g, "MAX_REPEL")
    st0 = g.st()
    ctx.memory["ss_steps_before"] = st0["steps"]
    ctx.memory["ss_pp_before"] = list(st0["party"][0]["pp"])
    pick_field_move(g, "SWEET_SCENT", slot=0)
    st_enc = _wait_field_effect_done(g, tries=500, min_frames=220)
    ctx.memory["ss_entered_battle"] = st_enc["mode"] == "battle"
    ctx.memory["ss_steps_battle"] = st_enc["steps"]
    if st_enc["mode"] == "battle":
        _flee_wild_battle(g)
        _wait_field_effect_done(g)


@then(r"玩家步数不变但成功进入野生战斗且逃跑后甜香PP不消耗")
def _(ctx: Context):
    st = ctx.g().st()
    require(ctx.memory.get("ss_entered_battle") is True
            and ctx.memory.get("ss_steps_battle") == ctx.memory.get("ss_steps_before")
            and st["party"][0]["pp"] == ctx.memory.get("ss_pp_before"),
            f"expected SWEET_SCENT battle at 0 steps & unchanged PP: {ctx.memory}")


# ── 八大收官专题 BDD 步骤（培育屋 / 进化 / 交换服从 / 双打 / 训练家之塔 / 钓竿捕捉全灭 / 火红工具 / UI卡片设置） ──

@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 亲密度为 (?P<friendship>\d+) 携带招式 (?P<moves>[A-Z_0-9_,]+)")
def _(ctx: Context, level: int, species: str, friendship: int, moves: str):
    ctx.builder.party_add(
        species,
        level,
        friendship=friendship,
        moves=[m.strip() for m in moves.split(",") if m.strip()],
    )


@given(r"存档队伍加入 (?P<level>\d+) 级外来 (?P<species>[A-Z_0-9]+) 携带招式 (?P<moves>[A-Z_0-9_,]+)")
def _(ctx: Context, level: int, species: str, moves: str):
    ctx.builder.party_add(
        species,
        level,
        ot_id=8810,
        ot_name="ELYSSA",
        moves=[m.strip() for m in moves.split(",") if m.strip()],
    )


@given(r"存档填满 6 只队伍宝可梦且 (?P<box>\d+) 号盒子填满 30 只宝可梦")
def _(ctx: Context, box: int):
    for sp in ("CHARIZARD", "LAPRAS", "ZAPDOS", "SNORLAX", "NIDOKING", "PIDGEOT"):
        if len(ctx.builder.data["party"]) < 6:
            ctx.builder.party_add(sp, 40)
    for _ in range(30):
        ctx.builder.pc_box_add(box, "PIDGEY", 5)


@given(r"存档标记已击败训练家 (?P<trainer>[A-Z_0-9]+)")
def _(ctx: Context, trainer: str):
    ctx.builder.defeat_trainer(trainer)


@given(r"存档队伍加入 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 携带招式 (?P<moves>[A-Z_0-9_,]+) 招式PP提升为 (?P<pp_ups>[0-9,]+)")
def _(ctx: Context, level: int, species: str, moves: str, pp_ups: str):
    mv_list = [m.strip() for m in moves.split(",") if m.strip()]
    up_list = [int(x) for x in pp_ups.split(",")] + [0, 0, 0, 0]
    ctx.builder.party_add(species, level, moves=mv_list, pp_ups=up_list[:4])


# 1. `daycare.zh.feature`
@when(r"玩家尝试向五号道路培育屋老爷爷寄放唯一宝可梦")
def _(ctx: Context):
    from sidequests import drive_interaction
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=2)
    ctx.memory["dc_refusal"] = drive_interaction(g, yes_no_answers=(True,))


@then(r"培育屋因仅剩一只可战宝可梦拒绝寄放且队伍人数仍为 (?P<count>\d+)")
def _(ctx: Context, count: int):
    st = ctx.g().st()
    require("only have one" in (ctx.memory.get("dc_refusal") or "").lower()
            and len(st["party"]) == count and st.get("daycare") is None,
            f"expected 1-mon daycare refusal: txt={ctx.memory.get('dc_refusal')!r} party={st['party']}")


@when(r"存档补充第2只宝可梦重启并在五号道路寄存 PIKACHU 步行 200 步后领回")
def _(ctx: Context):
    from daycare_regression import _deposit_daycare_mon, _saved, _withdraw_route5_mon
    require(ctx.builder is not None, "先构造存档")
    ctx.builder.party_add("CHARIZARD", 35, moves=["FLAMETHROWER"])
    sav = ctx.builder.write(ctx.tmpdir / "save_dc2.json")
    ctx.close_game()
    g = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game = g
    g.wait("control_ready", 400)
    ctx.memory["dc_exp0"] = _saved(g)["party"][0]["exp"]
    ctx.memory["dc_money0"] = g.st()["money"]
    _deposit_daycare_mon(g, 0)
    for i in range(200):
        d = "right" if (i % 2 == 0) else "left"
        g.face(d)
        g.d.press(d)
        g.step(20)
    p.walk(g, 4, 5)
    _withdraw_route5_mon(g, accept=True)
    ctx.memory["dc_exp1"] = _saved(g)["party"][-1]["exp"]


@then(r"领回的宝可梦经验增加 (?P<delta>\d+) 且玩家扣除培育费后成功退回大地图")
def _(ctx: Context, delta: int):
    st = ctx.g().st()
    gain = ctx.memory["dc_exp1"] - ctx.memory["dc_exp0"]
    require(gain == delta and st["money"] < ctx.memory["dc_money0"] and st["mode"] == "overworld",
            f"expected +{delta} EXP & fee deducted: gain={gain} money={st['money']} mode={st['mode']}")


@when(r"玩家在四之岛培育屋寄存 PIKACHU 与 DITTO 出门触发待领蛋先连续两次选 NO 拒领再重新步数产蛋领取")
def _(ctx: Context):
    from daycare_regression import (
        _deposit_daycare_mon,
        _produce_pending_egg,
        _talk_four_island_daycare_man,
    )
    g = ctx.g()
    _deposit_daycare_mon(g, 1, second_slot=1)
    _produce_pending_egg(g)
    p.enter_warp(g, (4, 7), "down", expect_map="FourIsland")
    require("FLAG_PENDING_DAYCARE_EGG" in g.st()["flags"], "pending Egg flag must be set")
    _talk_four_island_daycare_man(g, yes_no_answers=(False, False))
    require("FLAG_PENDING_DAYCARE_EGG" not in g.st()["flags"], "NO->NO must clear pending Egg")
    _produce_pending_egg(g)
    p.enter_warp(g, (12, 13), "up", expect_map="FourIsland_PokemonDayCare")
    p.enter_warp(g, (4, 7), "down", expect_map="FourIsland")
    _talk_four_island_daycare_man(g, yes_no_answers=(True,))


@then(r"队伍新增 1 枚宝可梦蛋且待领蛋标记已清除")
def _(ctx: Context):
    st = ctx.g().st()
    require(any(m["is_egg"] for m in st["party"])
            and "FLAG_PENDING_DAYCARE_EGG" not in st["flags"]
            and st["daycare_breeding"]["offspring_personality"] == 0,
            f"expected received Egg & cleared pending flag: party={st['party']} flags={st['flags']}")


@when(r"玩家在室内来回步行满一轮孵化周期并按B跳过起名完成孵化")
def _(ctx: Context):
    from egg_hatch_playthrough import walk_floor_steps
    g = ctx.g()
    hatched = walk_floor_steps(g, 260, tiles=((4, 5), (3, 5)), stop_on_hatch=True)
    require(hatched == 1, f"expected Egg to hatch within 260 steps, got {hatched}")


@then(r"第 (?P<slot>\d+) 号宝可梦已孵化为 (?P<level>\d+) 级 (?P<species>[A-Z_0-9]+) 亲密度为 (?P<friendship>\d+) 且累计孵蛋次数为 (?P<hatched>\d+)")
def _(ctx: Context, slot: int, level: int, species: str, friendship: int, hatched: int):
    st = ctx.g().st()
    m = st["party"][slot]
    require(not m["is_egg"] and m["sp"] == species and m["lv"] == level
            and m["friendship"] == friendship and st.get("hatched_eggs") == hatched,
            f"expected hatched {species} Lv{level} friendship={friendship} hatched_eggs={hatched}, got mon={m} hatched={st.get('hatched_eggs')}")


# 2. `evolution_learn.zh.feature`
@when(r"玩家对第 (?P<s0>\d+) 号 BULBASAUR 使用 RARE_CANDY 并在进化动画中按住B键取消同时对第 (?P<s1>\d+) 号 GROWLITHE 使用 FIRE_STONE 连按B键")
def _(ctx: Context, s0: int, s1: int):
    from evolution_learn_regression import _use_bag_evo_item
    g = ctx.g()
    _use_bag_evo_item(g, "RARE_CANDY", slot=s0, hold_b_in_evo=True)
    _use_bag_evo_item(g, "FIRE_STONE", slot=s1, hold_b_in_evo=True)


@then(r"第 (?P<s0>\d+) 号宝可梦保持 (?P<lv>\d+) 级 (?P<sp0>[A-Z_0-9]+) 而第 (?P<s1>\d+) 号宝可梦成功进化为 (?P<sp1>[A-Z_0-9]+)")
def _(ctx: Context, s0: int, lv: int, sp0: str, s1: int, sp1: str):
    party = ctx.g().st()["party"]
    require(party[s0]["sp"] == sp0 and party[s0]["lv"] == lv and party[s1]["sp"] == sp1,
            f"expected ({sp0} Lv{lv}, {sp1}), got {party}")


@when(r"玩家在未开启全国图鉴时对第 (?P<slot>\d+) 号 GOLBAT 使用 RARE_CANDY 升级观察进化中止")
def _(ctx: Context, slot: int):
    from evolution_learn_regression import _use_bag_evo_item
    r = _use_bag_evo_item(ctx.g(), "RARE_CANDY", slot=slot, hold_b_in_evo=False)
    require(r["saw_evo"] and r["saw_cancel_phase"], f"expected pre-National-Dex mid-scene cancel: {r}")


@then(r"第 (?P<slot>\d+) 号宝可梦等级升至 (?P<lv>\d+) 但物种仍保持为 (?P<sp>[A-Z_0-9]+)")
def _(ctx: Context, slot: int, lv: int, sp: str):
    m = ctx.g().st()["party"][slot]
    require(m["lv"] == lv and m["sp"] == sp, f"expected {sp} Lv{lv}, got {m}")


@when(r"开启全国图鉴存档携 19 级 NINCADA 使用 RARE_CANDY 升级进化")
def _(ctx: Context):
    from evolution_learn_regression import _use_bag_evo_item
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.position("PalletTown", 6, 8)
    sb.give_item("RARE_CANDY", 1)
    sb.party_add("NINCADA", 19, moves=["SCRATCH", "HARDEN"])
    sav = sb.write(ctx.tmpdir / "save_nincada.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game.wait("control_ready", 400)
    _use_bag_evo_item(ctx.game, "RARE_CANDY", slot=0)


@then(r"队伍拥有 20 级 NINJASK 与 1 点HP上限的 SHEDINJA")
def _(ctx: Context):
    party = ctx.g().st()["party"]
    require(len(party) == 2 and party[0]["sp"] == "NINJASK" and party[0]["lv"] == 20
            and party[1]["sp"] == "SHEDINJA" and party[1]["max"] == 1,
            f"expected NINJASK Lv20 + SHEDINJA max=1, got {party}")


@when(r"玩家找浅红市遗忘爷爷忘除 LAPRAS 的 SURF 再尝试忘除 MAGIKARP 仅有的 SPLASH")
def _(ctx: Context):
    from sapphire_playthrough import scene
    from sidequests import answer_yes_no, drive_interaction, yes_no_ready
    from tutor_playthrough import deleter_select
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=2)
    scene(g, [], [], stop_when=yes_no_ready)
    answer_yes_no(g, True)
    deleter_select(g, "LAPRAS", "SURF")
    answer_yes_no(g, True)
    scene(g, [], [])
    g.face("up")
    g.tap("a", gap=2)
    drive_interaction(g, yes_no_answers=(True,), party_slot=1)


@then(r"LAPRAS 招式列表不再包含 SURF 且 MAGIKARP 仍保留唯一招式 SPLASH")
def _(ctx: Context):
    party = ctx.g().st()["party"]
    require("SURF" not in party[0]["moves"] and party[1]["moves"] == ["SPLASH"],
            f"expected SURF deleted & SPLASH retained: {party}")


# 3. `trades_obedience.zh.feature`
@when(r"玩家与枯叶市交换女孩对话先尝试提交第 (?P<s0>\d+) 号 PIKACHU 被拒再提交第 (?P<s1>\d+) 号 SPEAROW 完成交换")
def _(ctx: Context, s0: int, s1: int):
    from trades_obedience_regression import _drive_trade_attempt
    g = ctx.g()
    txt_bad = _drive_trade_attempt(g, slot=s0, face="down")
    require("spearow" in txt_bad.lower(), f"expected wrong-species refusal: {txt_bad!r}")
    _drive_trade_attempt(g, slot=s1, face="down")


@then(r"队伍第 (?P<slot>\d+) 号变为昵称 CH'DING 且携带道具 STICK 的 (?P<lv>\d+) 级 FARFETCHD")
def _(ctx: Context, slot: int, lv: int):
    g = ctx.g()
    g.save()
    saved_mon = json.loads(g.save_path.read_text())["party"][slot]
    live_mon = g.st()["party"][slot]
    require(live_mon["sp"] == "FARFETCHD" and live_mon["lv"] == lv
            and saved_mon["nickname"] == "CH'DING" and saved_mon["held_item"] == "STICK",
            f"expected CH'DING FARFETCHD w/ STICK: live={live_mon} saved={saved_mon}")


@when(r"玩家在无徽章时携外来高等级宝可梦触发野生战斗连续下达出招指令")
def _(ctx: Context):
    from trades_obedience_regression import _command_turns_and_observe_battle_texts
    g = ctx.g()
    _step_into_route1_wild_battle(g, map_name="Route1")
    seen, _ = _command_turns_and_observe_battle_texts(g, turns=6, move_idx=0)
    ctx.memory["obed_seen"] = seen


@then(r"战斗中观察到外来宝可梦违抗指令提示")
def _(ctx: Context):
    from trades_obedience_regression import DISOBEY_CUES
    joined = " ".join(ctx.memory.get("obed_seen") or []).lower()
    require(any(cue in joined for cue in DISOBEY_CUES),
            f"expected disobedience cue at 0 badges, got {ctx.memory.get('obed_seen')}")


@when(r"存档授予全部8枚徽章重启并携同一只外来宝可梦触发野生战斗击败对手")
def _(ctx: Context):
    from trades_obedience_regression import _command_turns_and_observe_battle_texts
    require(ctx.builder is not None, "先构造存档")
    ctx.builder.badges(0xFF)
    sav = ctx.builder.write(ctx.tmpdir / "save_badge8.json")
    ctx.close_game()
    g = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game = g
    g.wait("control_ready", 400)
    g.save()
    ctx.memory["obed_exp0"] = json.loads(g.save_path.read_text())["party"][0]["exp"]
    _step_into_route1_wild_battle(g, map_name="Route1")
    seen, ended = _command_turns_and_observe_battle_texts(g, turns=4, move_idx=0)
    ctx.memory["obed8_seen"] = seen
    ctx.memory["obed8_ended"] = ended
    g.wait("control_ready", 400)
    g.save()
    ctx.memory["obed_exp1"] = json.loads(g.save_path.read_text())["party"][0]["exp"]


@then(r"外来宝可梦立即服从出招击败对手且获得 1\.5 倍加成经验")
def _(ctx: Context):
    from trades_obedience_regression import DISOBEY_CUES
    joined = " ".join(ctx.memory.get("obed8_seen") or []).lower()
    require(ctx.memory.get("obed8_ended") is True
            and not any(cue in joined for cue in DISOBEY_CUES)
            and "boosted" in joined
            and ctx.memory["obed_exp1"] > ctx.memory["obed_exp0"],
            f"expected obedience + boosted EXP at 8 badges: seen={ctx.memory.get('obed8_seen')}")


@when(r"玩家依次请姓名评定师鉴定第 (?P<egg_slot>\d+) 号蛋与第 (?P<out_slot>\d+) 号外来宝可梦再为第 (?P<own_slot>\d+) 号自抓 PIKACHU 改名")
def _(ctx: Context, egg_slot: int, out_slot: int, own_slot: int):
    from sidequests import drive_interaction
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=2)
    ctx.memory["nr_egg"] = drive_interaction(g, yes_no_answers=(True,), party_slot=egg_slot)
    g.face("up")
    g.tap("a", gap=2)
    ctx.memory["nr_out"] = drive_interaction(g, yes_no_answers=(True,), party_slot=out_slot)
    g.face("up")
    g.tap("a", gap=2)
    ctx.memory["nr_own"] = drive_interaction(g, yes_no_answers=(True, True), party_slot=own_slot, rename_to="SPARKY")


@then(r"蛋与外来宝可梦均保持原名不变且第 (?P<own_slot>\d+) 号 PIKACHU 新昵称成功写入存档")
def _(ctx: Context, own_slot: int):
    g = ctx.g()
    g.save()
    party = json.loads(g.save_path.read_text())["party"]
    nick = party[own_slot]["nickname"]
    require("egg" in (ctx.memory.get("nr_egg") or "").lower()
            and "impeccable" in (ctx.memory.get("nr_out") or "").lower()
            and len(nick) >= 1 and nick != "PIKACHU",
            f"Name Rater mismatch: egg={ctx.memory.get('nr_egg')!r} out={ctx.memory.get('nr_out')!r} nick={nick!r}")


# 4. `double_battle.zh.feature`
@when(r"玩家向右走过 14 号道路双胞胎视线格并与双胞胎对话")
def _(ctx: Context):
    from sidequests import drive_interaction
    g = ctx.g()
    p.walk(g, 13, 52)
    require(not g.in_battle_chain() and g.st()["mode"] == "overworld",
            "LOS walk past Twins with <2 usable mons must not start battle")
    p.walk(g, 12, 52)
    g.face("up")
    g.tap("a", gap=2)
    ctx.memory["twins_refusal"] = drive_interaction(g)


@then(r"玩家未进入战斗且收到至少需要两只宝可梦的提示")
def _(ctx: Context):
    txt = (ctx.memory.get("twins_refusal") or "").lower()
    require(ctx.g().st()["mode"] == "overworld" and ("two pok" in txt or "at least two" in txt),
            f"expected Twins <2 mons refusal: {ctx.memory.get('twins_refusal')!r}")


@when(r"玩家与 14 号道路双胞胎进入双打先选左槽 TACKLE 在右槽菜单按B键退回改选 EARTHQUAKE 配合右槽 PROTECT")
def _(ctx: Context):
    from double_battle_regression import (
        _pick_slot_move,
        _resolve_double_round,
        _start_twins_battle,
    )
    g = ctx.g()
    _start_twins_battle(g)
    _pick_slot_move(g, 0, 1)  # TACKLE (move idx 1)
    for _ in range(120):
        if (g.st().get("dbattle") or {}).get("phase") == "choose1":
            break
        g.tap("a", gap=2)
    g.tap("b", gap=4)  # B_ACTION_CANCEL_PARTNER -> returns to choose0!
    require((g.st().get("dbattle") or {}).get("phase") == "choose0",
            f"expected B on choose1 to return to choose0, got {g.st().get('dbattle')}")
    _pick_slot_move(g, 0, 0)  # EARTHQUAKE (move idx 0)
    _pick_slot_move(g, 1, 0)  # PROTECT (move idx 0)
    _, ended = _resolve_double_round(g)
    ctx.memory["db_won"] = ended


@then(r"双打战斗获胜且右槽宝可梦保持满血无伤")
def _(ctx: Context):
    st = ctx.g().st()
    p1 = st["party"][1]
    require(ctx.memory.get("db_won") is True and st["mode"] == "overworld" and p1["hp"] == p1["max"],
            f"expected double battle win & unharmed PROTECT partner: won={ctx.memory.get('db_won')} p1={p1}")


# 5. `trainer_tower.zh.feature`
@when(r"玩家在训练家之塔报名 SINGLE 赛制并登上 1F 击败首层训练家")
def _(ctx: Context):
    from trainer_tower_playthrough import ascend, begin, challenge_floor
    g = ctx.g()
    g.save()
    ctx.memory["tt_exp0"] = json.loads(g.save_path.read_text())["party"][0]["exp"]
    begin(g, "SINGLE")
    ascend(g, 1)
    challenge_floor(g, 1)
    g.save()
    ctx.memory["tt_exp1"] = json.loads(g.save_path.read_text())["party"][0]["exp"]


@then(r"塔内通关层数变为 (?P<cleared>\d+) 且队伍经验与玩家金币保持 (?P<money>\d+) 不变")
def _(ctx: Context, cleared: int, money: int):
    st = ctx.g().st()
    tw = st["tower"]
    require(tw["floors_cleared"] == cleared
            and ctx.memory["tt_exp1"] == ctx.memory["tt_exp0"]
            and st["money"] == money,
            f"expected floors_cleared=={cleared}, 0 EXP & money=={money}: tw={tw} money={st['money']}")


@when(r"玩家在训练家之塔报名 SINGLE 赛制并在 1F 对战中落败退场")
def _(ctx: Context):
    from trainer_tower_playthrough import ascend, begin
    g = ctx.g()
    begin(g, "SINGLE")
    ascend(g, 1)
    p.walk(g, 10, 13, battle_handler=lambda *a, **k: None)
    for _ in range(200):
        if g.in_battle_chain():
            break
        g.tap("a", gap=2)
    g.wait("battle", 600)
    for _ in range(1800):
        st = g.st()
        if st["map"] == "TrainerTower_Lobby" and st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            break
        b = st.get("battle") or {}
        if b.get("phase") == "menu":
            g.battle_menu_to(0)
            g.tap("a", gap=2)
        elif b.get("phase") == "moves":
            g.battle_move_to(0, 2)
            g.tap("a", gap=2)
        else:
            g.tap("a", gap=3)


@then(r"玩家回到 TrainerTower_Lobby 且金币仍为 (?P<money>\d+) 全灭计数为 (?P<whiteouts>\d+)")
def _(ctx: Context, money: int, whiteouts: int):
    st = ctx.g().st()
    require(st["map"] == "TrainerTower_Lobby" and st["money"] == money
            and st.get("whiteouts", 0) == whiteouts
            and st["party"][0]["hp"] == st["party"][0]["max"],
            f"expected Lobby w/ money=={money} whiteouts=={whiteouts}: st={st['map']} money={st['money']} wo={st.get('whiteouts')}")


@when(r"从已完成8层SINGLE挑战的存档启动并与屋顶社长对话领奖后乘电梯回B1F")
def _(ctx: Context):
    from trainer_tower_playthrough import roof_prize, roof_to_lobby
    require(ctx.builder is not None, "先构造存档")
    ctx.builder.var("VAR_MAP_SCENE_TRAINER_TOWER", 1)
    ctx.builder.data["tower_challenge"] = {
        "mode": 0,
        "floor": 8,
        "clock_frames": 3600,
        "floors_cleared": 8,
        "spoke_to_owner": False,
        "received_prize": False,
        "checked_final_time": False,
        "has_lost": False,
        "validated": True,
    }
    sav = ctx.builder.write(ctx.tmpdir / "save_tt_roof.json")
    ctx.close_game()
    g = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game = g
    g.wait("control_ready", 400)
    roof_prize(g, expect_full=False)
    roof_to_lobby(g)


@then(r"背包中 (?P<item>[A-Z_0-9]+) 数量为 (?P<qty>\d+) 且玩家抵达 (?P<map_name>[A-Za-z0-9_]+)")
def _(ctx: Context, item: str, qty: int, map_name: str):
    g = ctx.g()
    require(g.bag_count(item) == qty and g.st()["map"] == map_name,
            f"expected {qty}x {item} on {map_name}, got count={g.bag_count(item)} map={g.st()['map']}")


# 6. `fishing_capture_whiteout.zh.feature`
@when(r"玩家先在陆地使用 OLD_ROD 被拒再走到岸边水面抛竿钓起野生宝可梦")
def _(ctx: Context):
    from fishing_capture_whiteout_regression import (
        _fish_until_bite,
        _flee_battle,
        _register_key_item,
    )
    g = ctx.g()
    _register_key_item(g, "OLD_ROD")
    g.face("down")
    g.tap("select", gap=4)
    require(g.st().get("fishing") is None and "time to use that" in (g.st().get("notice") or ""),
            f"expected land OLD_ROD refusal: {g.st().get('notice')!r}")
    p.walk(g, 8, 7)
    b = _fish_until_bite(g, "OLD_ROD", face="left", via_select=True)
    ctx.memory["fished_foe"] = (b["foe"], b["foe_lv"])
    _flee_battle(g)


@then(r"成功进入 (?P<lv>\d+) 级 (?P<sp>[A-Z_0-9]+) 野生战斗且逃跑后返回岸边")
def _(ctx: Context, lv: int, sp: str):
    st = ctx.g().st()
    require(ctx.memory.get("fished_foe") == (sp, lv) and st["mode"] == "overworld",
            f"expected fished {(sp, lv)} & overworld, got {ctx.memory.get('fished_foe')} mode={st['mode']}")


@when(r"玩家在草丛触发野生战斗投掷 MASTER_BALL 捕捉宝可梦")
def _(ctx: Context):
    from fishing_capture_whiteout_regression import _catch_into_pc_and_collect_text
    g = ctx.g()
    _step_into_route1_wild_battle(g, map_name="Route1")
    _catch_into_pc_and_collect_text(g, "MASTER_BALL")


@then(r"第 (?P<b0>\d+) 号盒子仍为 (?P<c0>\d+) 只而第 (?P<b1>\d+) 号盒子新增 (?P<c1>\d+) 只宝可梦")
def _(ctx: Context, b0: int, c0: int, b1: int, c1: int):
    boxed = ctx.g().st()["boxed"]
    require(boxed[b0] == c0 and boxed[b1] == c1, f"expected boxed[{b0}]=={c0}, boxed[{b1}]=={c1}, got {boxed}")


@when(r"构造队伍满6只且全部14个PC盒子装满420只宝可梦的存档在野生战尝试使用 MASTER_BALL")
def _(ctx: Context):
    from fishing_capture_whiteout_regression import _flee_battle
    sb = SaveBuilder()
    sb.position("Route1", 12, 11)
    sb.give_item("MASTER_BALL", 1)
    for _ in range(6):
        sb.party_add("ZAPDOS", 60, moves=["THUNDERBOLT"])
    filler_mon = sb._build_mon("PIDGEY", 5, moves=["TACKLE"])
    for b_idx in range(14):
        sb.data["pc_boxes"][b_idx]["mons"] = [dict(filler_mon) for _ in range(30)]
    sav = sb.write(ctx.tmpdir / "save_420.json")
    ctx.close_game()
    g = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game = g
    g.wait("control_ready", 400)
    require(sum(g.st()["boxed"]) == 420, "all 420 PC slots must be occupied")
    _step_into_route1_wild_battle(g, map_name="Route1")
    g.battle_action("BAG")
    g.bag_use("MASTER_BALL")
    # In BPRE v1.0, `The BOX is full.` blocks throwing inside Battle Bag so foe is NOT caught & ball stays 1!
    for _ in range(80):
        if (g.st().get("battle") or {}).get("phase") == "menu":
            break
        g.tap("b", gap=3)
    ctx.memory["blocked_420_in_battle"] = g.in_battle_chain() and g.bag_count("MASTER_BALL") == 1 and len(g.st()["party"]) == 6
    _flee_battle(g)


@then(r"背包提示盒子已满禁止投球且背包中 MASTER_BALL 数量仍为 (?P<qty>\d+)")
def _(ctx: Context, qty: int):
    require(ctx.memory.get("blocked_420_in_battle") is True and ctx.g().bag_count("MASTER_BALL") == qty,
            f"expected blocked MASTER_BALL w/ {qty} remaining: blocked={ctx.memory.get('blocked_420_in_battle')} count={ctx.g().bag_count('MASTER_BALL')}")


@when(r"玩家在洞窟触发野生战斗全灭并回到家里完成妈妈治疗")
def _(ctx: Context):
    from fishing_capture_whiteout_regression import _drive_whiteout_to_overworld
    g = ctx.g()
    _step_into_route1_wild_battle(g, map_name="CeruleanCave_1F")
    _drive_whiteout_to_overworld(g)


@then(r"玩家当前金币精确扣除16变为 (?P<money>\d+) 且队伍非蛋宝可梦HP回满")
def _(ctx: Context, money: int):
    st = ctx.g().st()
    non_eggs = [m for m in st["party"] if not m["is_egg"]]
    require(st["money"] == money and all(m["hp"] == m["max"] for m in non_eggs),
            f"expected money=={money} & healed non-Eggs: money={st['money']} party={st['party']}")


# 7. `frlg_systems.zh.feature`
@when(r"玩家先在室内尝试使用 VS_SEEKER 被拒再前往 Route3 蓄电触发阿奔重战并获胜")
def _(ctx: Context):
    from frlg_systems_regression import (
        _register_item,
        _use_select_and_collect,
        _walk_horizontal_steps,
    )
    g = ctx.g()
    _register_item(g, "VS_SEEKER")
    txt_in = _use_select_and_collect(g)
    require("oak" in txt_in.lower() or "time" in txt_in.lower(), f"expected indoor VS_SEEKER refusal: {txt_in!r}")
    g.cmd(cmd="warp", map="Route3", x=17, y=5)
    g.step(20)
    g.wait("control_ready", 300)
    for _ in range(10):
        p.walk(g, 17, 5)
        if g.st()["vss"] < 100:
            _walk_horizontal_steps(g, 100 - g.st()["vss"], 17, 18, 5)
            p.walk(g, 17, 5)
        _use_select_and_collect(g)
        st = g.st()
        if "FLAG_SYS_VS_SEEKER_CHARGING" in st["native_flags"] or any(st["trainer_rematches"]):
            break
    g.face("up")
    g.tap("a", gap=2)
    for _ in range(200):
        if g.in_battle_chain():
            break
        g.tap("a", gap=3)
    g.wait("battle", 600)
    ctx.memory["vss_foe_lv"] = (g.st().get("battle") or {}).get("foe_lv", 0)
    p.road_battle(g, item=None)
    g.wait("control_ready", 400)


@then(r"重战对手等级已升至二周目档位且玩家成功返回大地图")
def _(ctx: Context):
    st = ctx.g().st()
    require(ctx.memory.get("vss_foe_lv", 0) > 11 and st["mode"] == "overworld" and st["rematches"] >= 1,
            f"expected upgraded rematch Lv > 11 & overworld: lv={ctx.memory.get('vss_foe_lv')} mode={st['mode']} rem={st['rematches']}")


@when(r"玩家将 BICYCLE 注册到 SELECT 后打开 TEACHY_TV 观看教学并按B退出")
def _(ctx: Context):
    from frlg_systems_regression import _register_item
    from item_use_regression import (
        choose_bag_context_action,
        close_to_overworld,
        open_field_bag,
        select_field_bag_item,
    )
    g = ctx.g()
    _register_item(g, "BICYCLE")
    ctx.memory["ttv_before"] = (g.st()["party"], g.st()["bag"], g.st()["registered_item"])
    open_field_bag(g)
    select_field_bag_item(g, "TEACHY_TV")
    choose_bag_context_action(g, "USE")
    for _ in range(180):
        tv = g.st().get("teachy_tv") or {}
        if tv.get("callback") == "Active" and tv.get("task") == "Menu" and not tv.get("fade_active") and not tv.get("entry"):
            break
        g.step(4)
    for _ in range(10):
        g.tap("down", gap=4)
    tv_bot = g.st().get("teachy_tv") or {}
    require(int(tv_bot.get("row", 0)) + int(tv_bot.get("scroll", 0)) == 6, "expected 6 lessons + CANCEL with TM_CASE")
    g.tap("up", gap=4)
    g.tap("a", gap=6)
    g.step(100)
    for _ in range(200):
        if not g.st().get("teachy_tv"):
            break
        g.tap("b", gap=6)
    close_to_overworld(g)


@then(r"真实队伍、背包与 SELECT 注册道具均与观看前完全一致")
def _(ctx: Context):
    st = ctx.g().st()
    after = (st["party"], st["bag"], st["registered_item"])
    require(after == ctx.memory.get("ttv_before"),
            f"Teachy TV mutated real state: before={ctx.memory.get('ttv_before')} after={after}")


@when(r"玩家站在原地使用 ITEMFINDER 挖出脚下埋藏道具并再次使用 ITEMFINDER")
def _(ctx: Context):
    from frlg_systems_regression import _register_item, _use_select_and_collect
    g = ctx.g()
    _register_item(g, "ITEMFINDER")
    ctx.memory["if_dig"] = _use_select_and_collect(g)
    ctx.memory["if_nope"] = _use_select_and_collect(g)


@then(r"背包中 LEFTOVERS 数量为 1 且第二次探测提示无反应")
def _(ctx: Context):
    nope = (ctx.memory.get("if_nope") or "").lower()
    require(ctx.g().bag_count("LEFTOVERS") == 1 and ("nope" in nope or "no response" in nope),
            f"expected 1x LEFTOVERS & 'Nope!' on 2nd scan: bag={ctx.g().st()['bag']} nope={nope!r}")


# 8. `ui_cards_options.zh.feature`
@when(r"玩家打开摘要页先确认蛋无法翻到技能页再将 CHARIZARD 第 0 槽与第 1 槽招式互换")
def _(ctx: Context):
    from ui_cards_options_regression import (
        _close_start_to_overworld,
        _open_party_summary,
    )
    g = ctx.g()
    _open_party_summary(g, slot=1)  # Egg at slot 1
    g.tap("right", gap=16)
    require((g.st().get("menu") or {}).get("summary_page") == "info", "Egg must stay locked on info page")
    g.tap("up", gap=26)  # -> CHARIZARD at slot 0
    g.tap("right", gap=26)
    g.tap("right", gap=26)
    g.tap("a", gap=24)
    for _ in range(40):
        if (g.st().get("menu") or {}).get("summary_page") == "moves_info" and not (g.st().get("menu") or {}).get("summary_details_transition"):
            break
        g.step(4)
    g.tap("a", gap=8)
    g.tap("down", gap=8)
    g.tap("a", gap=8)
    _close_start_to_overworld(g)


@then(r"CHARIZARD 招式变为 (?P<moves>[A-Z_0-9,]+) 且PP提升同步变为 (?P<pp_ups>[0-9,]+)")
def _(ctx: Context, moves: str, pp_ups: str):
    mon = ctx.g().st()["party"][0]
    want_mv = [m.strip() for m in moves.split(",") if m.strip()]
    want_up = [int(x) for x in pp_ups.split(",")]
    require(mon["moves"][:len(want_mv)] == want_mv and mon["pp_ups"][:len(want_up)] == want_up,
            f"expected moves={want_mv} pp_ups={want_up}, got {mon}")


@when(r"玩家在设置菜单将战斗风格改为 SET 文字速度改为 FAST 保存重启后击败训练家全部宝可梦")
def _(ctx: Context):
    from trainer_tower_playthrough import save_with_menu
    from ui_cards_options_regression import (
        _close_start_to_overworld,
        _open_options_menu,
    )
    g = ctx.g()
    _open_options_menu(g)
    g.tap("right", gap=4)  # TEXT SPEED: MID -> FAST (2)
    g.tap("down", gap=4)   # row 1: BATTLE SCENE
    g.tap("down", gap=4)   # row 2: BATTLE STYLE
    g.tap("right", gap=4)  # SHIFT -> SET (True)
    g.tap("b", gap=24)     # CloseAndSaveOptionMenu
    _close_start_to_overworld(g)
    save_with_menu(g)
    ctx.close_game()
    g2 = Game(save_path=ctx.tmpdir / "save.json", cwd=ctx.tmpdir, automatic_repels=False)
    ctx.game = g2
    g2.wait("control_ready", 400)
    ctx.memory["reboot_opts"] = dict(g2.st()["options"])
    g2.cmd(cmd="warp", map="Route3", x=16, y=4)
    g2.step(20)
    g2.face("right")
    g2.tap("a", gap=2)
    for _ in range(200):
        if g2.in_battle_chain():
            break
        g2.tap("a", gap=3)
    g2.wait("battle", 600)
    saw_shift = False
    for _ in range(900):
        st = g2.st()
        if st["mode"] == "overworld" and not st.get("locked"):
            break
        b = st.get("battle") or {}
        if ((b.get("replacement") or {}).get("reason")) == "ShiftOffer":
            saw_shift = True
        if b.get("phase") == "menu":
            g2.battle_menu_to(0)
            g2.tap("a", gap=2)
        elif b.get("phase") == "moves":
            g2.battle_move_to(0, 1)
            g2.tap("a", gap=2)
        else:
            g2.tap("a", gap=3)
    ctx.memory["saw_shift_offer"] = saw_shift


@then(r"战斗全程未弹出 SHIFT 换人询问且冷重启后文字速度保持 FAST")
def _(ctx: Context):
    opts = ctx.memory.get("reboot_opts") or {}
    require(ctx.memory.get("saw_shift_offer") is False
            and opts.get("text_speed") == 2
            and opts.get("battle_style_set") is True,
            f"expected no ShiftOffer & persisted FAST/SET: saw_shift={ctx.memory.get('saw_shift_offer')} opts={opts}")


@when(r"玩家在友好商店柜台填写调查问卷依次尝试任意词组与 LINK TOGETHER WITH ALL 口令")
def _(ctx: Context):
    from mystery_gift_playthrough import ENABLED, PHRASE, questionnaire
    g = ctx.g()
    questionnaire(g, words=(0x0209, 0x0209, 0x0209, 0x0209))
    ctx.memory["mg_after_wrong"] = ENABLED in g.st()["flags"]
    questionnaire(g, words=PHRASE)
    ctx.memory["mg_after_right"] = ENABLED in g.st()["flags"]


@then(r"任意词组未解锁标志而正确口令成功设置 FLAG_SYS_MYSTERY_GIFT_ENABLED")
def _(ctx: Context):
    require(ctx.memory.get("mg_after_wrong") is False and ctx.memory.get("mg_after_right") is True,
            f"expected wrong->False & PHRASE->True: {ctx.memory}")


# 9. `boot_intro.zh.feature`
@given(r"准备一个无存档的冷开机运行环境")
def _(ctx: Context):
    from boot_intro_regression import ColdRoot, ensure_startup_binary
    ensure_startup_binary()
    cr = ctx.memory.pop("cold_root", None)
    if cr is not None:
        cr.close()
    ctx.memory["cold_root"] = ColdRoot()


@when(r"从第0帧启动冷开机并在版权页连按按键后在GAME_FREAK动画按A跳至标题屏")
def _(ctx: Context):
    r = ctx.memory["cold_root"]
    st0 = r.state()
    require(st0["scene"] == "boot" and st0["phase"] == "bootup", f"expected bootup: {st0}")
    r.step(30)
    for b in ("a", "b", "start", "select"):
        r.tap(b, gap=2)
    ctx.memory["copy_after_buttons"] = r.state()
    r.step(160)
    r.tap("b", gap=4)
    ctx.memory["gf_after_b"] = r.state()
    r.tap("a", gap=2)
    ctx.memory["after_a_skip"] = r.state()


@then(r"版权页保持不可跳过而开场动画在按A后立即切入标题画面")
def _(ctx: Context):
    require(
        ctx.memory["copy_after_buttons"]["scene"] == "boot"
        and ctx.memory["copy_after_buttons"]["phase"] == "copyright"
        and ctx.memory["gf_after_b"]["phase"] == "game_freak"
        and ctx.memory["after_a_skip"]["scene"] == "title",
        f"unexpected cold-boot skip sequence: {ctx.memory}",
    )


@when(r"玩家在标题屏跳过启动幕触发喷火龙吼叫进入操作说明翻过3页并在皮卡丘导览第1页按B键")
def _(ctx: Context):
    r = ctx.memory["cold_root"]
    r.step(6)
    r.tap("a", gap=2)
    r.tap("start", gap=2)
    saw_visible_menu = False
    for _ in range(80):
        st = r.step(4)
        mm = st.get("main_menu_state") or {}
        if mm.get("ready"):
            saw_visible_menu = True
        g = st.get("game") or {}
        intro = g.get("intro") or {}
        if st.get("started") and g.get("mode") == "intro" and intro.get("page") == 0 and intro.get("guide_entry") == 0:
            break
    ctx.memory["saw_visible_menu"] = saw_visible_menu
    r.tap("a", gap=50)
    r.tap("a", gap=50)
    r.tap("a", gap=6)
    for _ in range(120):
        st = r.step(4)
        intro = st["game"].get("intro") or {}
        det = st["game"].get("intro_detail") or {}
        if intro.get("page") == 3 and not det.get("guide_exit") and det.get("printer_idle"):
            break
    r.tap("b", gap=35)
    ctx.memory["pika_after_b"] = r.state()["game"]["intro"]


@then(r"无存档自动跳过主菜单且皮卡丘导览第1页按B键仍停留在第1页")
def _(ctx: Context):
    pika = ctx.memory.get("pika_after_b") or {}
    require(
        ctx.memory.get("saw_visible_menu") is False
        and pika.get("page") == 3
        and pika.get("flip") is None,
        f"expected skipped menu & Pikachu Page 1 retained on B: menu={ctx.memory.get('saw_visible_menu')} pika={pika}",
    )


@when(r"玩家从冷开机推进到大木博士致辞选择 GIRL 并在起名键盘空名确认通过后对劲敌先选 TORU 按B否决再改选 GARY 进入卧室")
def _(ctx: Context):
    from boot_intro_regression import (
        _advance_controls_and_pikachu_to_oak,
        _advance_oak_to_gender_menu,
        _finish_sendoff_to_bedroom,
        _reach_controls_guide,
        _wait_name_confirm_open,
        _wait_naming_ready,
        _wait_rival_choices_open,
    )
    r = ctx.memory["cold_root"]
    _reach_controls_guide(r)
    _advance_controls_and_pikachu_to_oak(r)
    _advance_oak_to_gender_menu(r)
    r.tap("down", gap=4)  # GIRL
    r.tap("a", gap=6)
    _wait_naming_ready(r, rival=False)
    r.tap("start", gap=6)
    r.tap("a", gap=8)
    _wait_name_confirm_open(r)
    r.tap("a", gap=6)
    _wait_rival_choices_open(r)
    r.tap("up", gap=4)    # row 4 = TORU
    r.tap("a", gap=6)
    _wait_name_confirm_open(r)
    r.tap("b", gap=6)     # decline TORU -> instant repeat menu!
    r.tap("down", gap=4)
    r.tap("down", gap=4)  # row 2 = GARY
    r.tap("a", gap=6)
    _wait_name_confirm_open(r)
    r.tap("a", gap=6)     # confirm GARY
    ctx.memory["girl_bed"] = _finish_sendoff_to_bedroom(r)["state"]["game"]


@then(r"玩家性别为女孩名字属于火红原版19个女主预设名且劲敌名字为 (?P<rival>[A-Z]+)")
def _(ctx: Context, rival: str):
    from boot_intro_regression import BPRE_FEMALE_PRESETS
    g = ctx.memory["girl_bed"]
    require(
        g["player_female"] is True
        and g["pname"] in BPRE_FEMALE_PRESETS
        and g["rname"] == rival,
        f"unexpected GIRL/Rival state: {g['player_female']}, {g['pname']!r}, {g['rname']!r}",
    )


@when(r"玩家完成冷开机新游戏进入二楼卧室并走到个人电脑前取出预置道具")
def _(ctx: Context):
    from boot_intro_regression import (
        _advance_controls_and_pikachu_to_oak,
        _advance_oak_to_gender_menu,
        _finish_sendoff_to_bedroom,
        _reach_controls_guide,
        _wait_name_confirm_open,
        _wait_naming_ready,
        _wait_rival_choices_open,
        _walk_line,
    )
    r = ctx.memory["cold_root"]
    _reach_controls_guide(r)
    _advance_controls_and_pikachu_to_oak(r)
    _advance_oak_to_gender_menu(r)
    r.tap("a", gap=6)
    _wait_naming_ready(r, rival=False)
    r.tap("start", gap=6)
    r.tap("a", gap=8)
    _wait_name_confirm_open(r)
    r.tap("a", gap=6)
    _wait_rival_choices_open(r)
    r.tap("down", gap=4)
    r.tap("a", gap=6)
    _wait_name_confirm_open(r)
    r.tap("a", gap=6)
    _finish_sendoff_to_bedroom(r)
    _walk_line(r, "left", 4, 6)
    _walk_line(r, "up", 4, 2)
    _walk_line(r, "left", 1, 2)
    if r.state()["game"]["dir"] != "up":
        r.tap("up", hold=2, gap=10)
    r.tap("a", gap=8)
    for _ in range(60):
        g = r.state()["game"]
        mb = g.get("mailbox_native") or {}
        ctrl = mb.get("controller") or mb.get("player_pc") or {}
        if "Top" in str(ctrl.get("task", "")) or g.get("pc_page") == 2:
            break
        r.tap("a", gap=6)
    for _ in range(60):
        if r.state()["game"].get("pc_page") == 2:
            break
        r.tap("a", gap=6)
    r.tap("a", gap=10)
    for _ in range(30):
        if r.state()["game"].get("pc_page") == 3:
            break
        r.step(4)
    r.tap("a", gap=10)
    if r.state()["game"].get("pc_submenu") is not None:
        r.tap("a", gap=10)
    if r.state()["game"].get("pc_qty") is not None:
        r.tap("a", gap=10)
    for _ in range(60):
        g = r.state()["game"]
        if g["mode"] == "overworld" and not g.get("locked") and not g.get("mailbox_native"):
            break
        r.tap("b", gap=6)
    ctx.memory["bed_after_pc"] = r.state()["game"]


@then(r"玩家位于 (?P<map_name>[A-Za-z0-9_]+) 金币为 (?P<money>\d+) 队伍为空且背包仅含 (?P<qty>\d+) 个 (?P<item>[A-Z_0-9]+)")
def _(ctx: Context, map_name: str, money: int, qty: int, item: str):
    g = ctx.memory["bed_after_pc"]
    require(
        g["map"] == map_name
        and g["money"] == money
        and g["party"] == []
        and g["bag"] == [f"{item}x{qty}"]
        and g["pc_items"] == [],
        f"bedroom PC withdraw mismatch: {g}",
    )


# ── 10. `female_player.zh.feature` ───────────────────────────────────────────

def _boot_fp_ctx(ctx: Context, *, automatic_repels: bool = True):
    ctx.builder.data["text_speed"] = 2
    sav = ctx.builder.write(ctx.tmpdir / "save.json")
    ctx.close_game()
    ctx.game = Game(save_path=sav, cwd=ctx.tmpdir, automatic_repels=automatic_repels)
    ctx.game.wait("control_ready", 400)


@given(r"准备一个女性主角位于 PalletTown_PlayersHouse_1F 的新旅程环境")
def _(ctx: Context):
    ctx.builder = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    ctx.builder.position("PalletTown_PlayersHouse_1F", 6, 2, facing=1)
    _boot_fp_ctx(ctx)


@when(r"女主在一楼依次调查电视机并与妈妈对话")
def _(ctx: Context):
    from sidequests import talk_at, talk_npc
    g = ctx.g()
    ctx.memory["fp_tv"] = talk_at(g, (6, 2), "up")
    ctx.memory["fp_mom"] = talk_npc(g, "Mom")


@then(r"电视机播报扎辫子女孩走砖路彩蛋且妈妈说出女孩梦想旅行台词")
def _(ctx: Context):
    tv = (ctx.memory.get("fp_tv") or "").lower()
    mom = (ctx.memory.get("fp_mom") or "").lower()
    require(
        "pigtails" in tv
        and "brick road" in tv
        and "all girls dream of traveling" in mom,
        f"unexpected Pallet 1F female TV/Mom text: tv={tv!r}, mom={mom!r}",
    )


@given(r"准备一个女性主角位于 Route4_PokemonCenter_1F 的测试环境")
def _(ctx: Context):
    ctx.builder = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    ctx.builder.money(3000)
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    ctx.builder.position("Route4_PokemonCenter_1F", 2, 3)
    _boot_fp_ctx(ctx)


@when(r"女主向鲤鱼王大叔购买鲤鱼王并查看中心墙面上的区域地图")
def _(ctx: Context):
    from sidequests import talk_npc
    g = ctx.g()
    ctx.memory["fp_magi_txt"] = talk_npc(g, "MagikarpSalesman", yes_no_answers=[True, False])
    ctx.memory["fp_magi_ot"] = next((m for m in g.st()["party_ot"] if m["sp"] == "MAGIKARP"), None)
    p.walk(g, 12, 2, tries=240)
    g.face("up")
    g.tap("a", gap=4)
    for _ in range(60):
        if g.st()["gender_ui"]["fly_map_female"] is not None:
            break
        g.tap("a", gap=4)
    ctx.memory["fp_wall_map_female"] = g.st()["gender_ui"]["fly_map_female"]
    for _ in range(60):
        if g.st()["mode"] == "overworld" and not g.st().get("menu"):
            break
        g.tap("b", gap=6)


@then(r"鲤鱼王大叔称呼女主为 sweetie pie 且新购鲤鱼王初训家为女性且墙面地图显示女主头像")
def _(ctx: Context):
    txt = (ctx.memory.get("fp_magi_txt") or "").lower()
    ot = ctx.memory.get("fp_magi_ot") or {}
    require(
        "sweetie pie" in txt
        and ot.get("ot_female") is True
        and ot.get("ot_name") == "LEAF"
        and ctx.memory.get("fp_wall_map_female") is True,
        f"unexpected female Magikarp/WallMap result: txt={txt!r}, ot={ot}, map={ctx.memory.get('fp_wall_map_female')}",
    )


@given(r"准备一个女性主角位于 VermilionCity 水边携带破钓竿的测试环境")
def _(ctx: Context):
    ctx.builder = SaveBuilder(player_name="LEAF", rival_name="GREEN", player_female=True)
    ctx.builder.give_item("OLD_ROD", 1)
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    ctx.builder.position("VermilionCity", 8, 7)
    _boot_fp_ctx(ctx)


@when(r"女主向水面抛竿触发垂钓动画并随后通过菜单保存冷重启到主菜单")
def _(ctx: Context):
    from boot_intro_regression import ColdRoot, ensure_startup_binary
    from frlg_systems_regression import _register_item
    from trainer_tower_playthrough import save_with_menu
    ensure_startup_binary()
    g = ctx.g()
    _register_item(g, "OLD_ROD", "REGISTER")
    g.face("left")
    g.tap("select", gap=1)
    saw_fish_gfx = None
    for _ in range(45):
        g.step(2)
        if g.st()["gender_ui"]["fishing_graphics"] == 11:
            saw_fish_gfx = 11
    for _ in range(600):
        st = g.st()
        if g.in_battle_chain(st):
            if (st.get("battle") or {}).get("phase") == "menu":
                g.battle_action("RUN")
            else:
                g.tap("a", gap=3)
            continue
        if st["mode"] == "overworld" and not st.get("fishing") and not st.get("locked"):
            break
        g.tap("a", gap=4)
    ctx.memory["fp_fish_gfx"] = saw_fish_gfx
    ctx.memory["fp_restored_gfx"] = g.st()["gender_ui"]["player_graphics"]
    save_with_menu(g)
    sav_dir = g.save_path.parent
    g.close()
    ctx.game = None

    r = ColdRoot(sav_dir, cold_boot=False)
    try:
        r.step(6)
        r.tap("a", gap=2)
        r.tap("a", gap=2)
        for _ in range(90):
            mm = r.step(4).get("main_menu_state") or {}
            if mm.get("ready"):
                break
        ctx.memory["fp_mm_pal"] = r.state()["main_menu_state"]["text_pal_1"]
    finally:
        r.close()


@then(r"垂钓期间切换为女主垂钓精灵 (?P<fish_gfx>\d+) 恢复为步行精灵 (?P<walk_gfx>\d+) 且主菜单标题颜色为粉红色 (?P<pal>\d+)")
def _(ctx: Context, fish_gfx: int, walk_gfx: int, pal: int):
    require(
        ctx.memory.get("fp_fish_gfx") == fish_gfx
        and ctx.memory.get("fp_restored_gfx") == walk_gfx
        and ctx.memory.get("fp_mm_pal") == pal,
        f"unexpected female fish/menu state: {ctx.memory}",
    )


# ── s40: Mystery Gift, E-Reader, Altering Cave & Special Berries (zh-CN) ─────

@given(r"准备一个位于 VermilionCity_Mart 且尚未解锁神秘礼物的通关存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().champion()
    ctx.builder.flag("FLAG_SYS_MYSTERY_GIFT_ENABLED", False)
    ctx.builder.position("VermilionCity_Mart", 4, 5)
    _boot_fp_ctx(ctx)


@when(r"玩家调查柜台问卷输入 LINK TOGETHER WITH ALL 暗号并存档重启到主菜单")
def _(ctx: Context):
    from boot_intro_regression import ColdRoot, ensure_startup_binary
    from mystery_gift_playthrough import ENABLED, questionnaire
    from trainer_tower_playthrough import save_with_menu
    ensure_startup_binary()
    g = ctx.g()
    questionnaire(g)
    ctx.memory["mg_enabled"] = ENABLED in g.st()["flags"]
    save_with_menu(g)
    sav_dir = g.save_path.parent
    g.close()
    ctx.game = None

    r = ColdRoot(sav_dir, cold_boot=False)
    try:
        r.step(6)
        r.tap("a", gap=2)
        r.tap("a", gap=2)
        for _ in range(90):
            mm = r.step(4).get("main_menu_state") or {}
            if mm.get("ready"):
                break
        ctx.memory["mg_menu_type"] = r.state()["main_menu_state"]["menu_type"]
    finally:
        r.close()


@then(r"存档激活 FLAG_SYS_MYSTERY_GIFT_ENABLED 且主菜单类型为包含神秘礼物的 (?P<mtype>\d+)")
def _(ctx: Context, mtype: int):
    require(
        ctx.memory.get("mg_enabled") is True and ctx.memory.get("mg_menu_type") == mtype,
        f"unexpected Mystery Gift unlock state: {ctx.memory}",
    )


@given(r"准备一个携带自定义 NUTPEA 谜芝果且体力为 (?P<hp>\d+) 点的卡比兽位于一号路")
def _(ctx: Context, hp: int):
    ctx.builder = SaveBuilder()
    ctx.builder.enigma_berry("NUTPEA", hold_effect=1, hold_effect_param=45, valid=True)
    ctx.builder.party_add("SNORLAX", 50, hp=hp, held_item="ENIGMA_BERRY", moves=["SPLASH", "TACKLE"])
    ctx.builder.position("Route1", 12, 28)
    _boot_fp_ctx(ctx)


@when(r"玩家打开能力摘要查看携带物名称并进入草丛野战渡过首回合")
def _(ctx: Context):
    from scenarios import _step_into_route1_wild_battle
    from ui_cards_options_regression import _close_start_to_overworld, _open_party_summary
    g = ctx.g()
    _open_party_summary(g, slot=0)
    ctx.memory["mg_summary_item"] = g.st()["summary_item"]
    _close_start_to_overworld(g)
    _step_into_route1_wild_battle(g)
    g.battle_action("FIGHT")
    for _ in range(90):
        if (g.battle_state() or {}).get("phase") == "moves":
            break
        g.tap("a", gap=2)
    g.tap("a", gap=4)  # SPLASH
    for _ in range(240):
        if (g.battle_state() or {}).get("phase") == "menu":
            break
        g.tap("a", gap=3)
    ctx.memory["mg_hp_after"] = g.battle_state()["hp"]
    g.battle_action("RUN")
    for _ in range(240):
        if not g.in_battle_chain():
            break
        g.tap("a", gap=3)
    g.wait("control_ready", 400)
    ctx.memory["mg_item_after"] = g.st()["party"][0]["item"]


@then(r"能力摘要显示携带物为 NUTPEA BERRY 且首回合末触发树果回复至 (?P<min_hp>\d+) 点以上并消耗树果")
def _(ctx: Context, min_hp: int):
    require(
        ctx.memory.get("mg_summary_item") == "NUTPEA BERRY"
        and (ctx.memory.get("mg_hp_after") or 0) >= min_hp
        and ctx.memory.get("mg_item_after") is None,
        f"unexpected NUTPEA Enigma Berry result: {ctx.memory}",
    )


@given(r"准备一个持有树果袋与 (?P<powder>\d+) 树果粉并位于 CeruleanCity_House5 的存档")
def _(ctx: Context, powder: int):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_GOT_BERRY_POUCH", True)
    ctx.builder.give_item("ORAN_BERRY", 1)
    ctx.builder.data["berry_powder"] = powder
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    ctx.builder.position("CeruleanCity_House5", 7, 5, facing=1)
    _boot_fp_ctx(ctx)


@when(r"玩家与树果粉老爷爷对话领取树果粉瓶并兑换一瓶增强剂 PROTEIN")
def _(ctx: Context):
    from sidequests import drive_interaction, talk_at
    g = ctx.g()
    talk_at(g, (7, 5), "up", yes_no_answers=[True])
    g.face("up")
    g.tap("a", gap=2)
    for _ in range(180):
        inter = g.st().get("field_interaction") or {}
        if inter.get("overlay") == "list_menu":
            break
        g.tap("a", gap=3)
    for _ in range(4):
        g.tap("down", gap=3)
    g.tap("a", gap=4)  # PROTEIN (1000)
    drive_interaction(g, yes_no_answers=[True, False])


@then(r"背包获得 POWDER_JAR 与 PROTEIN 各一件且剩余树果粉精确扣减至 (?P<rem>\d+)")
def _(ctx: Context, rem: int):
    g = ctx.g()
    require(
        g.bag_count("POWDER_JAR") == 1
        and g.bag_count("PROTEIN") == 1
        and g.st()["berry_powder"] == rem,
        f"unexpected Berry Powder exchange state: jar={g.bag_count('POWDER_JAR')}, protein={g.bag_count('PROTEIN')}, powder={g.st()['berry_powder']}",
    )


# ── s41: Dungeon Puzzles, Special Terrain & Field Poison (zh-CN) ─────────────

@given(r"准备一个首只皮卡丘中毒仅剩 1 点体力且后备超梦健康的真新镇存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("PalletTown", 8, 9)
    ctx.builder.party_add("PIKACHU", 20, hp=1, status="Poison", friendship=120, moves=["THUNDER_SHOCK"])
    ctx.builder.party_add("MEWTWO", 70, moves=["PSYCHIC"])
    _boot_fp_ctx(ctx)


@when(r"玩家在真新镇平坦地面先走 4 步再迈出第 5 步并确认场地提示")
def _(ctx: Context):
    from dungeon_puzzles_poison_regression import _drain_field_messages
    from egg_hatch_playthrough import walk_floor_steps
    from sapphire_playthrough import observe_field_text
    g = ctx.g()
    walk_floor_steps(g, 4, tiles=((8, 9), (9, 9)))
    ctx.memory["dp_hp4"] = g.st()["party"][0]["hp"]
    d5 = "right" if g.pos()[1:] == (8, 9) else "left"
    g.face(d5)
    g.d.press(d5)
    g.step(24)
    st5 = g.st()
    msgs = _drain_field_messages(g)
    observe_field_text(st5, msgs)
    ctx.memory["dp_msgs"] = " ".join(msgs)
    ctx.memory["dp_pika_after"] = g.st()["party"][0]
    ctx.memory["dp_whiteouts"] = g.whiteouts


@then(r"前 4 步皮卡丘保持 1 点体力且第 5 步归零清除中毒播报倒下提示且不触发白屏全灭")
def _(ctx: Context):
    pika = ctx.memory.get("dp_pika_after") or {}
    require(
        ctx.memory.get("dp_hp4") == 1
        and pika.get("hp") == 0
        and pika.get("status") == "None"
        and "fainted" in (ctx.memory.get("dp_msgs") or "").lower()
        and ctx.memory.get("dp_whiteouts") == 0,
        f"unexpected FRLG 5-step poison faint state: {ctx.memory}",
    )


@given(r"准备一个重生点设在华蓝中心且超梦中毒残血少 PP 并位于 PokemonTower_5F 结界外的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.last_heal("CeruleanCity_PokemonCenter_1F", 7, 4)
    ctx.builder.position("PokemonTower_5F", 9, 9)
    ctx.builder.party_add("MEWTWO", 70, hp=12, status="Poison", moves=["PSYCHIC", "SWIFT"], pp=[1, 2])
    _boot_fp_ctx(ctx)


@when(r"玩家向右踏入五楼净土结界格并确认结界提示")
def _(ctx: Context):
    from dungeon_puzzles_poison_regression import _drain_field_messages, _saved, _step_one_tile
    g = ctx.g()
    _step_one_tile(g, "right")
    _drain_field_messages(g)
    ctx.memory["dp_zone_mon"] = g.st()["party"][0]
    ctx.memory["dp_zone_heal"] = _saved(g)["last_heal"][0]


@then(r"超梦体力与 PP 满额恢复且异常清除且存档重生点仍保持华蓝宝可梦中心")
def _(ctx: Context):
    m = ctx.memory.get("dp_zone_mon") or {}
    require(
        m.get("hp") == m.get("max")
        and m.get("status") == "None"
        and m.get("pp") == [10, 20]
        and ctx.memory.get("dp_zone_heal") == "CeruleanCity_PokemonCenter_1F",
        f"unexpected Tower 5F Purified Zone result: {ctx.memory}",
    )


@given(r"准备一个携带自行车并位于 Route16_NorthEntrance_1F 关卡通道内的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.give_item("BICYCLE", 1)
    ctx.builder.data["registered_item"] = "BICYCLE"
    ctx.builder.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    ctx.builder.position("Route16_NorthEntrance_1F", 3, 12)
    _boot_fp_ctx(ctx)


@when(r"玩家向左走出关卡进入单车路并在十七号路坡道静置不按方向键")
def _(ctx: Context):
    g = ctx.g()
    g.face("left")
    for _ in range(8):
        g.d.drive(["left"], frames=18)
        g.step(8)
        if g.st()["map"] == "Route16":
            break
    g.wait("control_ready", 600)
    st16 = g.st()
    ctx.memory["dp_riding_gate"] = st16["riding"]
    ctx.memory["dp_songs"] = [e.get("name") for e in (st16.get("sfx") or [])]
    g.cmd(cmd="warp", map="Route17", x=6, y=10)
    g.step(20)
    g.wait("control_ready", 300)
    if not g.st()["riding"]:
        g.tap("select", gap=8)
    y0 = g.st()["y"]
    saw_roll = False
    for _ in range(45):
        g.step(2)
        if g.st().get("slope_roll"):
            saw_roll = True
    ctx.memory["dp_saw_roll"] = saw_roll
    ctx.memory["dp_y_delta"] = g.st()["y"] - y0


@then(r"出门自动进入骑车状态播放单车曲且在十七号路触发 slope_roll 自动向南位移")
def _(ctx: Context):
    require(
        ctx.memory.get("dp_riding_gate") is True
        and "MUS_CYCLING" in (ctx.memory.get("dp_songs") or [])
        and ctx.memory.get("dp_saw_roll") is True
        and (ctx.memory.get("dp_y_delta") or 0) > 0,
        f"unexpected Cycling Road / Route 17 slope state: {ctx.memory}",
    )


# ── s42: Sevii Islands Exclusive Subsystems & Loops (zh-CN) ──────────────────

@given(r"准备一个背包持有 (?P<qty>\d+) 瓶柠檬水并位于 FiveIsland_MemorialPillar 墓碑前的存档")
def _(ctx: Context, qty: int):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.give_item("LEMONADE", qty)
    ctx.builder.party_add("LAPRAS", 60, moves=["SURF", "ICE_BEAM"])
    ctx.builder.position("FiveIsland_MemorialPillar", 9, 44, facing=1)
    _boot_fp_ctx(ctx)


@when(r"玩家调查大岩蛇墓碑先拒绝再确认献上柠檬水")
def _(ctx: Context):
    from sidequests import drive_interaction
    g = ctx.g()
    g.face("up")
    g.tap("a", gap=3)
    drive_interaction(g, yes_no_answers=[False])
    g.face("up")
    g.tap("a", gap=3)
    drive_interaction(g, yes_no_answers=[True])


@then(r"柠檬水精确剩余 (?P<rem>\d+) 瓶且背包获得 1 个 TM42 并激活纪念柱领奖标记")
def _(ctx: Context, rem: int):
    g = ctx.g()
    require(
        g.bag_count("LEMONADE") == rem
        and g.bag_count("TM42") == 1
        and "FLAG_GOT_TM42_AT_MEMORIAL_PILLAR" in g.st()["flags"],
        f"unexpected Memorial Pillar state: lemonade={g.bag_count('LEMONADE')}, tm42={g.bag_count('TM42')}",
    )


@given(r"准备一个名人堂通关统计为 (?P<clears>\d+) 次且八只玩偶初始隐藏并位于 FourIsland 科拿家门口的存档")
def _(ctx: Context, clears: int):
    from sevii_islands_regression import LORELEI_DOLL_FLAGS
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.var("VAR_MAP_SCENE_FOUR_ISLAND", 1)
    for f in LORELEI_DOLL_FLAGS:
        ctx.builder.flag(f, True)
    ctx.builder.data["game_stats"] = [["GAME_STAT_ENTERED_HOF", clears]]
    ctx.builder.position("FourIsland", 33, 24)
    _boot_fp_ctx(ctx)


@when(r"玩家步入 FourIsland_LoreleisHouse 触发入场过渡脚本")
def _(ctx: Context):
    g = ctx.g()
    p.enter_warp(g, (33, 23), "up", expect_map="FourIsland_LoreleisHouse")


@then(r"科拿之家八只殿堂奖励宝可梦玩偶隐藏标记全部清除并陈列在屋内")
def _(ctx: Context):
    from sevii_islands_regression import LORELEI_DOLL_FLAGS
    fl = set(ctx.g().st()["flags"])
    require(
        all(f not in fl for f in LORELEI_DOLL_FLAGS),
        f"expected all 8 Lorelei dolls unlocked at 200 HoF clears, remaining hidden: {[f for f in LORELEI_DOLL_FLAGS if f in fl]}",
    )


@given(r"准备一个妙蛙花灼伤残血且位于 SevenIsland_SevaultCanyon 吉利蛋舞屋门前的二周目存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS", True)
    ctx.builder.give_item("MASTER_BALL", 2)
    ctx.builder.last_heal("OneIsland_PokemonCenter_1F", 5, 4)
    ctx.builder.party_add("VENUSAUR", 70, hp=14, status="Burn", moves=["SWEET_SCENT", "RAZOR_LEAF"], pp=[2, 3])
    ctx.builder.position("SevenIsland_SevaultCanyon", 14, 62)
    _boot_fp_ctx(ctx)


@when(r"玩家进屋跳完吉利蛋之舞并在解封阿斯卡纳遗迹后于 MoneanChamber 使用甜甜香气")
def _(ctx: Context):
    import json as _json
    from field_moves_regression import _wait_field_effect_done
    from sidequests import drive_interaction
    from tanoby_playthrough import unown_letter
    g = ctx.g()
    p.enter_warp(g, (14, 61), "up", expect_map="SevenIsland_SevaultCanyon_House")
    p.walk(g, 2, 5, tries=20)
    g.face("up")
    g.tap("a", gap=3)
    drive_interaction(g, yes_no_answers=[True])
    ctx.memory["sv_healed_mon"] = g.st()["party"][0]
    g.save()
    ctx.memory["sv_last_heal"] = _json.loads(g.save_path.read_text())["last_heal"][0]

    g.cmd(cmd="warp", map="SevenIsland_TanobyRuins_MoneanChamber", x=10, y=10)
    g.step(20)
    g.wait("control_ready", 300)
    p.pick_field_move(g, "SWEET_SCENT", slot=0)
    _wait_field_effect_done(g, tries=500, min_frames=220)
    g.wait("battle", 600)
    g.battle_menu_to(0)
    bu = g.battle_state()
    ctx.memory["sv_foe"] = (bu["foe"], bu["foe_lv"])
    res = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
    ctx.memory["sv_caught"] = res
    ctx.memory["sv_letter"] = unown_letter(g.st()["party"][-1]["identity"][1])


@then(r"妙蛙花体力异常与 PP 全部恢复且重生点不变且石室出现 25 级 A 或问号形态未知图腾")
def _(ctx: Context):
    m = ctx.memory.get("sv_healed_mon") or {}
    require(
        m.get("hp") == m.get("max")
        and m.get("status") == "None"
        and m.get("pp") == [20, 25]
        and ctx.memory.get("sv_last_heal") == "OneIsland_PokemonCenter_1F"
        and ctx.memory.get("sv_foe") == ("UNOWN", 25)
        and ctx.memory.get("sv_caught") == "caught"
        and ctx.memory.get("sv_letter") in {"A", "?"},
        f"unexpected Chansey Dance / Monean Unown state: {ctx.memory}",
    )


# ── s43: Battle Economy, Pokérus, Roamer, Sight & Struggle (zh-CN) ───────────

@given(r"准备一个首发出战皮卡丘与健康携带学习装置喵喵及濒死携带学习装置雷伊布的三号路存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.data["battle_style_set"] = True
    ctx.builder.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    ctx.builder.party_add("MEOWTH", 10, held_item="EXP_SHARE", moves=["SCRATCH"])
    ctx.builder.party_add("JOLTEON", 10, hp=0, held_item="EXP_SHARE", moves=["TACKLE"])
    ctx.builder.position("Route3", 11, 6, facing=4)
    _boot_fp_ctx(ctx)


@when(r"玩家向捕虫少年发起单打对战并击败其全部三只宝可梦")
def _(ctx: Context):
    from battle_economy_sight_regression import _win_single_trainer_battle
    g = ctx.g()
    e0 = [m["exp"] for m in g.st()["party_ot"]]
    _win_single_trainer_battle(g, "right")
    e1 = [m["exp"] for m in g.st()["party_ot"]]
    ctx.memory["be_exp_deltas"] = [b - a for a, b in zip(e0, e1)]


@then(r"皮卡丘与喵喵各自精确获得 (?P<share>\d+) 点经验且濒死雷伊布获得 0 点经验")
def _(ctx: Context, share: int):
    require(
        ctx.memory.get("be_exp_deltas") == [share, share, 0],
        f"unexpected EXP_SHARE split with fainted holder: {ctx.memory.get('be_exp_deltas')}",
    )


@given(r"准备一个携带强制锻炼器感染病毒皮卡丘与已免疫病毒雷伊布及无病毒喵喵的十四号路存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.flag("TRAINER_FLAGS_TWINS_KIRI_JAN", False)
    ctx.builder.party_add("PIKACHU", 50, held_item="MACHO_BRACE", pokerus=0x12, moves=["THUNDERBOLT"])
    ctx.builder.party_add("JOLTEON", 50, pokerus=0x10, moves=["THUNDERBOLT"])
    ctx.builder.party_add("MEOWTH", 20, held_item="EXP_SHARE", pokerus=0x00, moves=["SCRATCH"])
    ctx.builder.position("Route14", 11, 51, facing=4)
    _boot_fp_ctx(ctx)


@when(r"玩家挑战双胞胎赢得双打对战结算努力值")
def _(ctx: Context):
    from double_battle_regression import RING_E0, RING_E1, _pick_slot_move, _resolve_double_round, _start_twins_battle
    g = ctx.g()
    _start_twins_battle(g)
    _pick_slot_move(g, 0, 0, RING_E0)
    _pick_slot_move(g, 1, 0, RING_E1)
    _, done = _resolve_double_round(g)
    require(done, "Twins 2v2 battle must finish in 1 round")


@then(r"皮卡丘获得四倍努力值雷伊布获得双倍努力值喵喵获得单倍努力值且三者病毒字节保持不变")
def _(ctx: Context):
    party = ctx.g().st()["party"]
    require(
        party[0]["evs"] == [0, 0, 4, 4, 0, 0]
        and party[1]["evs"] == [0, 0, 2, 2, 0, 0]
        and party[2]["evs"] == [0, 0, 1, 1, 0, 0]
        and [m["pokerus"] for m in party] == [0x12, 0x10, 0x00],
        f"unexpected Macho Brace / Pokerus EV state: {party}",
    )


@given(r"准备一个空手劈剩余 0 点 PP 的火爆猴位于 PokemonTower_3F 祈祷师面前的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.give_item("SILPH_SCOPE", 1)
    ctx.builder.party_add("PRIMEAPE", 38, moves=["KARATE_CHOP"], pp=[0])
    ctx.builder.position("PokemonTower_3F", 10, 15, facing=1)
    _boot_fp_ctx(ctx)


@when(r"玩家与祈祷师开战并选择战斗直接发动挣扎击败鬼斯")
def _(ctx: Context):
    g = ctx.g()
    ctx.memory["be_max_hp"] = g.st()["party"][0]["max"]
    g.face("up")
    g.tap("a", gap=3)
    for _ in range(400):
        if (g.battle_state() or {}).get("phase") == "menu":
            break
        g.tap("a", gap=3)
    ctx.memory["be_foe_hp0"] = g.battle_state()["foe_hp"]
    g.battle_action("FIGHT")
    saw_moves = False
    for _ in range(800):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            break
        bs = st.get("battle") or {}
        if bs.get("phase") == "moves":
            saw_moves = True
        if bs.get("phase") == "menu":
            g.battle_action("FIGHT")
        else:
            g.tap("a", gap=3)
    ctx.memory["be_saw_moves"] = saw_moves


@then(r"火爆猴跳过选招菜单无视幽灵免疫击倒鬼斯并承受四分之一实际伤害反伤且挣扎统计加一")
def _(ctx: Context):
    g = ctx.g()
    max_hp = ctx.memory["be_max_hp"]
    expected_recoil = max(1, ctx.memory["be_foe_hp0"] // 4)
    hp_after = g.st()["party"][0]["hp"]
    require(
        ctx.memory.get("be_saw_moves") is False
        and hp_after == max_hp - expected_recoil
        and g.st()["struggle_uses"] >= 1,
        f"unexpected STRUGGLE result: saw_moves={ctx.memory.get('be_saw_moves')}, hp={hp_after}/{max_hp} (recoil={expected_recoil}), stat={g.st()['struggle_uses']}",
    )


# ── s44–s49: 最后六大 BPRE v1.0 专项回归中文 BDD 步骤定义 ────────────────────

# 1. help_system.zh.feature
@given(r"准备一个尚未看过帮助引导且位于真新镇的初始存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", False)
    ctx.builder.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    ctx.builder.position("PalletTown", 6, 8)
    _boot_fp_ctx(ctx)


@when(r"玩家首次按下 L 键阅读欢迎引导进入帮助顶层再将按键模式设为 L=A 后尝试按 L 键")
def _(ctx: Context):
    from help_system_regression import _close_help, _open_help, _set_option_button_mode
    g = ctx.g()
    hp_wel = _open_help(g, "l")
    ctx.memory["hs_welcome_state"] = hp_wel["menu_state"]
    ctx.memory["hs_seen_flag"] = g.st().get("help_seen_intro_flag")
    g.tap("a", gap=4)
    ctx.memory["hs_main_state"] = g.st()["help"]["menu_state"]
    _close_help(g, "b")
    _set_option_button_mode(g, 2)  # L=A
    g.tap("l", gap=6)
    ctx.memory["hs_la_in_help"] = g.st()["help"]["in_help"]


@then(r"帮助首次引导旗标被置位且 L=A 模式下按 L 键不再打开帮助覆盖层")
def _(ctx: Context):
    require(
        ctx.memory.get("hs_welcome_state") == 9
        and ctx.memory.get("hs_seen_flag") is True
        and ctx.memory.get("hs_main_state") == 0
        and ctx.memory.get("hs_la_in_help") == 0,
        f"unexpected Help intro / L=A state: {ctx.memory}",
    )


@given(r"准备一个已看过帮助引导且携带皮卡丘位于一号路草丛旁的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    ctx.builder.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    ctx.builder.position("Route1", 10, 6)
    _boot_fp_ctx(ctx)


@when(r"玩家依次在大地图、宝可梦能力摘要页与野生宝可梦战斗菜单按下 L 键查看帮助")
def _(ctx: Context):
    from help_system_regression import _close_help, _open_help
    from scenarios import _step_into_route1_wild_battle
    from ui_cards_options_regression import _close_start_to_overworld, _open_party_summary
    g = ctx.g()
    ctx.memory["hs_ow_ctx"] = _open_help(g, "l")["context"]
    _close_help(g, "b")

    _open_party_summary(g, slot=0)
    ctx.memory["hs_sum_ctx"] = _open_help(g, "l")["context"]
    _close_help(g, "b")
    _close_start_to_overworld(g)

    _step_into_route1_wild_battle(g, map_name="Route1")
    from battle_tutorials_ai_flows_regression import _wait_battle_menu
    _wait_battle_menu(g)
    ctx.memory["hs_bat_ctx"] = _open_help(g, "l")["context"]
    _close_help(g, "b")
    ctx.memory["hs_bat_phase"] = (g.battle_state() or {}).get("phase")


@then(r"三个界面分别进入大地图帮助、能力摘要帮助与单打战斗帮助上下文且按 B 键原位返回")
def _(ctx: Context):
    require(
        ctx.memory.get("hs_ow_ctx") != ctx.memory.get("hs_sum_ctx")
        and ctx.memory.get("hs_sum_ctx") != ctx.memory.get("hs_bat_ctx")
        and ctx.memory.get("hs_ow_ctx") != ctx.memory.get("hs_bat_ctx")
        and ctx.memory.get("hs_bat_phase") == "menu",
        f"unexpected dynamic Help contexts: {ctx.memory}",
    )


@given(r"准备一个已记录真新镇大木家城镇地图剧情并保存的冒险回顾存档")
def _(ctx: Context):
    from npc_records_stickers_regression import _talk_to_npc
    from quest_log_previews_regression import _walk_through_warp
    from trainer_tower_playthrough import save_with_menu
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    ctx.builder.flag("FLAG_SYS_POKEDEX_GET", True)
    ctx.builder.flag("FLAG_SYS_GAME_CLEAR", False)
    ctx.builder.flag("FLAG_HIDE_TOWN_MAP", False)
    ctx.builder.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    ctx.builder.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    ctx.builder.position("PalletTown", 15, 8, facing=1)
    _boot_fp_ctx(ctx)
    g = ctx.g()
    _walk_through_warp(g, "up", "PalletTown_RivalsHouse")
    _talk_to_npc(g, "Daisy")
    save_with_menu(g)


@when(r"玩家从主菜单选择继续游戏进入冒险回顾期间按 L 键并在按 B 键结束回顾后再按 L 键")
def _(ctx: Context):
    from boot_intro_regression import ensure_startup_binary
    from quest_log_previews_regression import _boot_continue_playback
    ensure_startup_binary()
    g = ctx.g()
    sav_dir = g.save_path.parent
    g.close()
    ctx.game = None

    r = _boot_continue_playback(sav_dir)
    try:
        ctx.memory["hs_ql_enabled"] = r.state()["game"]["help"]["enabled"]
        r.tap("l", gap=4)
        ctx.memory["hs_ql_in_help"] = r.state()["game"]["help"]["in_help"]
        r.step(20)
        r.tap("b", gap=4)
        for _ in range(180):
            gm = r.step(2)["game"]
            if gm["quest_log"]["state"] == 0 and gm["mode"] == "overworld" and gm["help"]["enabled"] == 1:
                break
        ctx.memory["hs_live_enabled"] = r.state()["game"]["help"]["enabled"]
        r.tap("l", gap=6)
        ctx.memory["hs_live_in_help"] = r.state()["game"]["help"]["in_help"]
    finally:
        r.close()


@then(r"冒险回顾期间帮助系统处于禁用状态且回到实时大地图后重新允许唤起帮助")
def _(ctx: Context):
    require(
        ctx.memory.get("hs_ql_enabled") == 0
        and ctx.memory.get("hs_ql_in_help") == 0
        and ctx.memory.get("hs_live_enabled") == 1
        and ctx.memory.get("hs_live_in_help") == 1,
        f"unexpected Quest Log Help suppression/restore: {ctx.memory}",
    )


# 2. npc_records_stickers.zh.feature
@given(r"准备一个殿堂后携带安抚之铃且装在豪华球中的真新镇伊布位于劲敌家的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.data["party"] = []
    ctx.builder.party_add("EEVEE", 25, friendship=200, held_item="SOOTHE_BELL", pokeball=11,
                          met_place="PALLET TOWN", moves=["TACKLE"])
    ctx.builder.var("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 500)
    ctx.builder.position("PalletTown_RivalsHouse", 8, 6)
    _boot_fp_ctx(ctx)


@when(r"玩家接受劲敌姐姐理毛后在未满五百步时再次对话并走满五百步后第二次理毛")
def _(ctx: Context):
    from npc_records_stickers_regression import _talk_to_npc
    g = ctx.g()
    _talk_to_npc(g, "Daisy", yesno_answer=True, party_slot=0)
    ctx.memory["nr_fr_after_1"] = g.st()["party"][0]["friendship"]
    ctx.memory["nr_cd_after_1"] = g.st()["massage_cooldown_steps"]

    # Talk immediately while cooldown < 500 -> rates friendship without grooming
    _talk_to_npc(g, "Daisy", yesno_answer=None)
    ctx.memory["nr_fr_mid"] = g.st()["party"][0]["friendship"]

    # Advance step counter to 500 via walking after seeding 494 in save reload
    g.save()
    raw = json.loads(g.save_path.read_text())
    vars_dict = dict(raw.get("vars", []))
    vars_dict["VAR_MASSAGE_COOLDOWN_STEP_COUNTER"] = 494
    raw["vars"] = list(vars_dict.items())
    g.save_path.write_text(json.dumps(raw))
    sav_path = g.save_path
    sav_dir = sav_path.parent
    g.close()
    ctx.game = Game(save_path=sav_path, cwd=sav_dir)
    ctx.game.wait("control_ready", 400)
    g2 = ctx.g()
    for _ in range(15):
        if g2.st()["massage_cooldown_steps"] >= 500:
            break
        tx = 4 if g2.pos()[1] > 4 else 7
        g2.nav_to(tx, 6)
    _talk_to_npc(g2, "Daisy", yesno_answer=True, party_slot=0)
    ctx.memory["nr_fr_after_2"] = g2.st()["party"][0]["friendship"]


@then(r"第一次理毛增加 6 点亲密度并将步数归零未满五百步仅评定亲密度且满五百步后再次理毛生效")
def _(ctx: Context):
    require(
        ctx.memory.get("nr_fr_after_1") == 206
        and ctx.memory.get("nr_cd_after_1") == 0
        and ctx.memory.get("nr_fr_mid") == 206
        and ctx.memory.get("nr_fr_after_2") == 212,
        f"unexpected Daisy grooming friendship / cooldown state: {ctx.memory}",
    )


@given(r"准备一个殿堂 200 次、孵蛋 300 枚且通信对战连胜 100 场的四之岛民宅存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.game_stat("GAME_STAT_ENTERED_HOF", 200)
    ctx.builder.game_stat("GAME_STAT_HATCHED_EGGS", 300)
    ctx.builder.game_stat("GAME_STAT_LINK_BATTLE_WINS", 100)
    ctx.builder.position("FourIsland_House2", 4, 4)
    _boot_fp_ctx(ctx)


@when(r"玩家依次向贴纸大叔炫耀殿堂纪录、孵蛋纪录与通信对战战绩后翻看训练家卡背面")
def _(ctx: Context):
    from npc_records_stickers_regression import _read_trainer_card_back, _talk_to_npc
    g = ctx.g()
    for row in (0, 1, 2):
        _talk_to_npc(g, "StickerMan", mchoice_row=row)
    ctx.memory["nr_brag"] = dict(g.st()["brag_stickers"])
    ctx.memory["nr_card_back"] = _read_trainer_card_back(g)


@then(r"三类炫耀状态全部升至第 4 档且训练家卡背面三个贴纸槽位均为最高级贴纸")
def _(ctx: Context):
    brag = ctx.memory.get("nr_brag") or {}
    back = ctx.memory.get("nr_card_back") or {}
    require(
        brag.get("hof") == 4
        and brag.get("egg") == 4
        and brag.get("link_win") == 4
        and back.get("stickers") == [4, 4, 4],
        f"unexpected Sticker Man tier-4 state: brag={brag} back={back}",
    )


@given(r"准备一个殿堂后持有 6 名粉丝且累计时长超过十二小时衰减阈值的金黄市存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.var("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2)
    # Packed fan counter: high byte `0x3F00` (6 fan bits) | `0x0080` (`got_initial_fans`) -> 6 fans!
    ctx.builder.var("VAR_FANCLUB_FAN_COUNTER", 0x3F80)
    ctx.builder.var("VAR_FANCLUB_LOSE_FAN_TIMER", 0)
    ctx.builder.data["play_frames"] = 60 * 60 * 3600  # 60 play hours -> 5 decay ticks, floors at 4!
    ctx.builder.position("SaffronCity", 47, 22, facing=2)
    _boot_fp_ctx(ctx)


@when(r"玩家推门进入金黄市训练家粉丝俱乐部触发时长衰减检查并与馆内粉丝对话")
def _(ctx: Context):
    g = ctx.g()
    g.face("up")
    g.cmd(cmd="press_sequence", buttons=["up"] * 4)
    g.step(30)
    g.wait("control_ready", 200)
    ctx.memory["nr_fans_after_decay"] = g.st()["fan_club"]["num_fans"]


@then(r"粉丝数量按时长衰减但严格保留至少 4 名粉丝的下限")
def _(ctx: Context):
    require(
        ctx.memory.get("nr_fans_after_decay") == 4,
        f"expected Fan Club decay floor == 4, got {ctx.memory}",
    )


# 3. quest_log_previews.zh.feature
@given(r"准备一个二周目携带发光特性宝石海星与大师球及白色玻璃哨的一号路存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.data["party"] = []
    ctx.builder.party_add("STARMIE", 70, ability="ILLUMINATE", moves=["SURF", "PSYCHIC"])
    ctx.builder.data["bag"]["slots"] = [["WHITE_FLUTE", 1], ["MASTER_BALL", 2]]
    ctx.builder.position("Route1", 10, 6)
    _boot_fp_ctx(ctx, automatic_repels=False)


@when(r"玩家在一号路草丛连续击败两只野生宝可梦并在第三场用大师球收服野生宝可梦")
def _(ctx: Context):
    from item_use_regression import use_field_bag_direct
    g = ctx.g()
    g.cmd(cmd="warp", map="Route1", x=10, y=6)
    g.step(2)
    g.wait("control_ready", 200)
    use_field_bag_direct(g, "WHITE_FLUTE")
    for _ in range(40):
        if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
            break
        g.tap("a", gap=2)

    for idx in range(3):
        for _ in range(40):
            if g.in_battle_chain():
                break
            d = "right" if g.pos()[1] <= 10 else "left"
            g.d.drive([d], frames=6)
            g.step(14)
        g.wait("battle", 600)
        if idx == 2:
            res = g.catch_mon(ball="MASTER_BALL", balls=1, weaken=False)
            require(res == "caught", f"expected MASTER_BALL catch, got {res!r}")
            for _ in range(160):
                st = g.st()
                if st["mode"] == "overworld" and not st.get("locked") and not st.get("caught_naming"):
                    break
                g.tap("b", gap=4)
        else:
            fought = False
            for _ in range(400):
                st = g.st()
                if g.in_battle_chain(st):
                    fought = True
                    if (st.get("battle") or {}).get("phase") == "menu":
                        g.battle_action("FIGHT")
                        g.battle_move_to(0)
                        g.tap("a", gap=2)
                    else:
                        g.tap("a", gap=2)
                elif fought and st["mode"] == "overworld" and not st.get("locked"):
                    break
                else:
                    g.step(3)
    ctx.memory["ql_ev31"] = [e for e in g.st()["quest_log"]["scenes"][0]["events"] if e["id"] == 31]


@then(r"当前冒险回顾第 0 幕仅保留单条聚合后的野生战斗事件并同时记录击败多只与收服记录")
def _(ctx: Context):
    evs = ctx.memory.get("ql_ev31") or []
    txt = " ".join((evs[0]["text"] if evs else "").split()).lower()
    require(
        len(evs) == 1 and ("2" in txt or "several" in txt or "lots" in txt) and "caught" in txt,
        f"expected single aggregated Event 31: {evs}",
    )


@given(r"准备一个已录制两幕不同地图事件并保存的关都冒险存档")
def _(ctx: Context):
    from field_moves_regression import _wait_field_effect_done, pick_field_move
    from npc_records_stickers_regression import _talk_to_npc
    from quest_log_previews_regression import _walk_through_warp
    from trainer_tower_playthrough import save_with_menu
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_POKEDEX_GET", True)
    ctx.builder.flag("FLAG_HIDE_OAK_IN_PALLET_TOWN", True)
    ctx.builder.flag("FLAG_SYS_GAME_CLEAR", False)
    ctx.builder.flag("FLAG_HIDE_TOWN_MAP", False)
    ctx.builder.flag("FLAG_BADGE03_GET", True)
    ctx.builder.flag("FLAG_WORLD_MAP_PALLET_TOWN", True)
    ctx.builder.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    ctx.builder.var("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1)
    ctx.builder.party_add("CHARIZARD", 50, moves=["FLAMETHROWER", "FLY"])
    ctx.builder.position("PalletTown", 15, 8, facing=2)
    _boot_fp_ctx(ctx)
    g = ctx.g()
    _walk_through_warp(g, "up", "PalletTown_RivalsHouse")
    _talk_to_npc(g, "Daisy")
    g.nav_to(4, 8)
    _walk_through_warp(g, "down", "PalletTown")
    pick_field_move(g, "FLY", slot=0)
    for _ in range(120):
        rm = ((g.st().get("menu") or {}).get("region_map")) or {}
        if (rm.get("native") or {}).get("ready"):
            break
        g.step(4)
    g.tap("a", gap=6)
    _wait_field_effect_done(g)

    g.cmd(cmd="warp", map="PewterCity", x=15, y=17)
    g.step(2)
    g.wait("control_ready", 200)
    _walk_through_warp(g, "up", "PewterCity_Gym")
    _walk_through_warp(g, "down", "PewterCity")
    g.nav_to(15, 19)
    save_with_menu(g)


@when(r"玩家进入继续游戏回顾先验证 START 不跳过与 A 键切至下一幕再重进按 B 键取消全部回顾")
def _(ctx: Context):
    from boot_intro_regression import ensure_startup_binary
    from quest_log_previews_regression import _boot_continue_playback
    ensure_startup_binary()
    g = ctx.g()
    sav_dir = g.save_path.parent
    g.close()
    ctx.game = None

    r1 = _boot_continue_playback(sav_dir)
    try:
        r1.step(24)
        m0 = r1.state()["game"]["map"]
        r1.tap("start", gap=6)
        r1.step(20)
        ctx.memory["ql_start_stayed"] = (r1.state()["game"]["quest_log"]["state"] == 2 and r1.state()["game"]["map"] == m0)
        r1.tap("a", gap=6)
        saw_next = False
        for _ in range(60):
            gm = r1.step(4)["game"]
            if gm["quest_log"]["state"] == 2 and gm["map"] != m0:
                saw_next = True
                break
        ctx.memory["ql_a_skipped_one"] = saw_next
    finally:
        r1.close()

    r2 = _boot_continue_playback(sav_dir)
    try:
        r2.step(24)
        r2.tap("b", gap=4)
        saw_banner = False
        settled = False
        for _ in range(120):
            gm = r2.step(2)["game"]
            if gm.get("banner") is not None:
                saw_banner = True
            if gm["quest_log"]["state"] == 0 and gm["mode"] == "overworld":
                settled = True
                if saw_banner:
                    break
        ctx.memory["ql_b_cancelled"] = settled and saw_banner
    finally:
        r2.close()


@then(r"按 A 键仅跳到第二幕继续回放而按 B 键立即结束全部回顾回到实时大地图并显示地名弹窗")
def _(ctx: Context):
    require(
        ctx.memory.get("ql_start_stayed") is True
        and ctx.memory.get("ql_a_skipped_one") is True
        and ctx.memory.get("ql_b_cancelled") is True,
        f"unexpected Quest Log playback controls: {ctx.memory}",
    )


@given(r"准备一个尚未到访月见山与常青森林的四号路入口存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_WORLD_MAP_MT_MOON_1F", False)
    ctx.builder.flag("FLAG_WORLD_MAP_VIRIDIAN_FOREST", False)
    ctx.builder.party_add("PIKACHU", 50, moves=["THUNDERBOLT"])
    ctx.builder.position("Route4", 19, 6, facing=1)
    _boot_fp_ctx(ctx)


@when(r"玩家首次进入月见山再重访按住 B 键跳过随后首次进入常青森林按住 B 键观察计时并重访")
def _(ctx: Context):
    from quest_log_previews_regression import _walk_through_warp
    g = ctx.g()
    # 1. MtMoon_1F first visit -> step out -> revisit holding B
    _walk_through_warp(g, "up", "MtMoon_1F")
    _walk_through_warp(g, "down", "Route4")
    g.face("up")
    cave_max_t = 0
    for _ in range(80):
        g.cmd(cmd="input_frame", buttons=["up", "b"] if g.st()["map"] == "Route4" else ["b"])
        mp = g.st().get("map_preview")
        if mp is not None:
            cave_max_t = max(cave_max_t, int(mp.get("timer", 0)))
        elif cave_max_t > 0 and g.st()["map"] == "MtMoon_1F":
            break
    g.cmd(cmd="input_frame", buttons=[])
    g.wait("control_ready", 300)
    ctx.memory["ql_cave_b_timer"] = cave_max_t

    # 2. ViridianForest south gate `(7, 2)` -> `'up'` onto `(7, 1)` -> holding B does NOT skip 120f; revisit has `duration == 40`!
    g.cmd(cmd="warp", map="Route2_ViridianForest_SouthEntrance", x=7, y=2)
    g.step(2)
    g.wait("control_ready", 200)
    g.face("up")
    for _ in range(90):
        g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] != "ViridianForest" else [])
        mp = g.st().get("map_preview")
        if mp is not None and mp.get("phase", 0) >= 3:
            break
    forest_max_t = 0
    for _ in range(160):
        g.cmd(cmd="input_frame", buttons=["b"])
        mp = g.st().get("map_preview")
        if mp is None:
            break
        forest_max_t = max(forest_max_t, int(mp.get("timer", 0)))
    g.cmd(cmd="input_frame", buttons=[])
    g.wait("control_ready", 300)
    ctx.memory["ql_forest_b_timer"] = forest_max_t

    _walk_through_warp(g, "down", "Route2_ViridianForest_SouthEntrance")
    g.face("up")
    revisit_dur = None
    for _ in range(90):
        g.cmd(cmd="input_frame", buttons=["up"] if g.st()["map"] != "ViridianForest" else [])
        mp = g.st().get("map_preview")
        if mp is not None:
            revisit_dur = mp.get("duration")
            break
    g.cmd(cmd="input_frame", buttons=[])
    ctx.memory["ql_forest_revisit_dur"] = revisit_dur


@then(r"月见山重访按住 B 键提前结束预览而常青森林首次按住 B 键仍跑满一百二十帧且重访缩短为四十帧")
def _(ctx: Context):
    require(
        (ctx.memory.get("ql_cave_b_timer") or 999) < 35
        and (ctx.memory.get("ql_forest_b_timer") or 0) >= 119
        and ctx.memory.get("ql_forest_revisit_dur") == 40,
        f"unexpected Cave vs Forest Map Preview behavior: {ctx.memory}",
    )


# 4. mail_easychat_markings.zh.feature
@given(r"准备一个携带皮卡丘并持有珠子信纸、梦幻信纸与热带信纸的宝可梦中心存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    ctx.builder.give_item("BEAD_MAIL", 1)
    ctx.builder.give_item("DREAM_MAIL", 1)
    ctx.builder.give_item("TROPIC_MAIL", 1)
    ctx.builder.position("ViridianCity_PokemonCenter_1F", 7, 4)
    _boot_fp_ctx(ctx)


@when(r"玩家依次为皮卡丘写好并阅读珠子信纸、梦幻信纸与热带信纸后收回背包")
def _(ctx: Context):
    from mail_easychat_markings_regression import _party_mail_take, _read_party_mail
    from pc_storage_regression import attach_and_write_mail_from_bag
    g = ctx.g()
    icons = {}
    for m_name in ("BEAD_MAIL", "DREAM_MAIL", "TROPIC_MAIL"):
        attach_and_write_mail_from_bag(g, m_name, party_slot=0)
        mn = _read_party_mail(g, party_slot=0)
        icons[m_name] = (mn.get("icon"), mn.get("icon_view") is not None)
        _party_mail_take(g, 0, send_to_pc=False, confirm_erase=True)
    ctx.memory["mm_icons"] = icons


@then(r"珠子信纸与梦幻信纸分别显示对应持信宝可梦图标而热带信纸不显示宝可梦图标")
def _(ctx: Context):
    icons = ctx.memory.get("mm_icons") or {}
    require(
        icons.get("BEAD_MAIL") == (1, True)
        and icons.get("DREAM_MAIL") == (2, True)
        and icons.get("TROPIC_MAIL") == (0, False),
        f"unexpected Mail portrait icon rules: {icons}",
    )


@given(r"准备一个殿堂后开启全国图鉴并持有橙橙信纸位于宝可梦中心的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    ctx.builder.flag("FLAG_SYS_GAME_CLEAR", True)
    ctx.builder.enable_national_dex()
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    ctx.builder.party_add("EEVEE", 20, moves=["TACKLE"])
    ctx.builder.box_add("MEOWTH", 18, box=0, moves=["SCRATCH"])
    ctx.builder.give_item("ORANGE_MAIL", 1)
    ctx.builder.position("ViridianCity_PokemonCenter_1F", 11, 2)
    _boot_fp_ctx(ctx)


@when(r"玩家为皮卡丘打开信件简易会话核对词组并写好信件后在整理盒子模式尝试放置或交换至盒子")
def _(ctx: Context):
    from mail_easychat_markings_regression import _open_mail_easy_chat_from_bag, _wait_ec
    from pc_storage_regression import (
        _close_menus_to_overworld,
        _wait_for,
        ack_storage_error,
        close_storage_all,
        enter_storage_option,
        idle_storage,
        select_box_slot,
        select_party_slot,
        storage_popup_action,
    )
    g = ctx.g()
    ec = _open_mail_easy_chat_from_bag(g, "ORANGE_MAIL", party_slot=0)
    ctx.memory["mm_groups"] = list(ec["groups"])
    g.tap("a", gap=4)
    _wait_ec(g, "Group")
    g.tap("a", gap=4)
    _wait_ec(g, "Word")
    g.tap("a", gap=4)
    _wait_ec(g, "Field")
    g.tap("start", gap=4)
    _wait_for(g, lambda s: (s.get("easy_chat_native") or {}).get("yes_no") is not None
              and (s.get("easy_chat_native") or {}).get("ready_for_input") is True, "Confirm Mail")
    g.tap("a", gap=4)
    _wait_for(g, lambda s: s.get("easy_chat_native") is None, "Easy Chat closed")
    for _ in range(180):
        st = g.st()
        p_item = st.get("party_item_native") or {}
        if p_item:
            msg = p_item.get("message") or {}
            if not p_item.get("helper_live") or msg.get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(3)
            continue
        break
    _close_menus_to_overworld(g)

    enter_storage_option(g, 2)
    while idle_storage(g)["area"] != 3:
        g.tap("up", gap=2)
    if idle_storage(g)["slot"] != 0:
        g.tap("left", gap=2)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel")
    select_party_slot(g, 0)
    storage_popup_action(g, 3, "PIKACHU")
    idle_storage(g)
    g.tap("b", gap=3)
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") != 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party closed")

    select_box_slot(g, 0, 1)
    storage_popup_action(g, 5)  # Place
    ctx.memory["mm_place_err"] = ack_storage_error(g, "Please remove the MAIL.")

    select_box_slot(g, 0, 0)
    storage_popup_action(g, 4)  # Shift
    ctx.memory["mm_shift_err"] = ack_storage_error(g, "Please remove the MAIL.")

    while idle_storage(g)["area"] != 3:
        g.tap("up", gap=2)
    if idle_storage(g)["slot"] != 0:
        g.tap("left", gap=2)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel 2")
    select_party_slot(g, 1)
    storage_popup_action(g, 5)
    idle_storage(g)
    g.tap("b", gap=3)
    idle_storage(g)
    close_storage_all(g)


@then(r"简易会话包含事件、招式一二与宝可梦二词组且整理盒子放置与交换带信宝可梦均提示先取下信件")
def _(ctx: Context):
    groups = ctx.memory.get("mm_groups") or []
    require(
        all(gid in groups for gid in (17, 18, 19, 0))
        and "remove the MAIL" in (ctx.memory.get("mm_place_err") or "")
        and "remove the MAIL" in (ctx.memory.get("mm_shift_err") or ""),
        f"unexpected Easy Chat groups / Storage Mail guards: {ctx.memory}",
    )


@given(r"准备一个同行皮卡丘与一号箱伊布初始均为零标记的宝可梦中心存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    ctx.builder.party_add("PIKACHU", 25, markings=0, moves=["THUNDER_SHOCK"])
    ctx.builder.box_add("EEVEE", 20, box=0, markings=0, moves=["TACKLE"])
    ctx.builder.position("ViridianCity_PokemonCenter_1F", 11, 2)
    _boot_fp_ctx(ctx)


@when(r"玩家在盒子标记界面先按 B 键取消草稿再将伊布设为全四枚标记、皮卡丘设为两枚标记并保存冷重启")
def _(ctx: Context):
    from pc_storage_regression import (
        _wait_for,
        close_storage_all,
        enter_storage_option,
        idle_storage,
        select_box_slot,
        select_party_slot,
        storage_popup_action,
    )
    from trainer_tower_playthrough import save_with_menu
    g = ctx.g()
    enter_storage_option(g, 2)

    def _move_mark(want: int):
        for _ in range(10):
            cur = int(((g.st().get("pc_storage") or {}).get("mark") or {}).get("cursor", 0))
            if cur == want:
                return
            g.tap("down" if cur < want else "up", gap=2)

    select_box_slot(g, 0, 0)
    storage_popup_action(g, 8, "EEVEE")
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Mark(1)", "Mark EEVEE")
    g.tap("a", gap=2)
    g.tap("b", gap=3)
    idle_storage(g)
    ctx.memory["mm_cancel_raw"] = g.st()["pc_box_current_mons"][0]["markings"]

    storage_popup_action(g, 8, "EEVEE")
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Mark(1)", "Mark EEVEE 2")
    for s_idx in range(4):
        _move_mark(s_idx)
        g.tap("a", gap=2)
    _move_mark(4)
    g.tap("a", gap=3)
    idle_storage(g)

    while idle_storage(g)["area"] != 3:
        g.tap("up", gap=2)
    if idle_storage(g)["slot"] != 0:
        g.tap("left", gap=2)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel")
    select_party_slot(g, 0)
    storage_popup_action(g, 8, "PIKACHU")
    _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("task") == "Mark(1)", "Mark PIKACHU")
    for s_idx in (1, 3):
        _move_mark(s_idx)
        g.tap("a", gap=2)
    _move_mark(4)
    g.tap("a", gap=3)
    idle_storage(g)
    g.tap("b", gap=3)
    idle_storage(g)
    close_storage_all(g)

    save_with_menu(g)
    sav_path = g.save_path
    sav_dir = sav_path.parent
    g.close()
    ctx.game = Game(save_path=sav_path, cwd=sav_dir)
    ctx.game.wait("control_ready", 400)


@then(r"按 B 键不改动原标记而确认保存重启后皮卡丘与一号箱伊布各自保留精确标记位掩码")
def _(ctx: Context):
    st = ctx.g().st()
    require(
        ctx.memory.get("mm_cancel_raw") == 0
        and st["party"][0]["markings"] == 10
        and st["pc_box_current_mons"][0]["markings"] == 15,
        f"unexpected Markings cancel / reboot state: cancel={ctx.memory.get('mm_cancel_raw')} st_party={st['party'][0]} box={st['pc_box_current_mons']}",
    )


# 5. gifts_statics_shiny.zh.feature
@given(r"准备一个六只满队且一号箱装满三十只波波而二号箱为空的玉虹大厦顶楼存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.flag("FLAG_SYS_POKEDEX_GET", True)
    ctx.builder.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    for _ in range(6):
        ctx.builder.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    for _ in range(30):
        ctx.builder.box_add("PIDGEY", 5, box=0, moves=["TACKLE"])
    ctx.builder.position("CeladonCity_Condominiums_RoofRoom", 7, 4, facing=2)
    _boot_fp_ctx(ctx)


@when(r"玩家调查桌上的精灵球领取 25 级伊布")
def _(ctx: Context):
    from sidequests import talk_npc
    ctx.memory["gs_rollover_txt"] = " ".join(talk_npc(ctx.g(), "EeveeBall", yes_no_answers=[False]).split())


@then(r"伊布自动存入二号箱保持当前箱光标仍在零号且对话明确提示一号箱已满转入二号箱")
def _(ctx: Context):
    st = ctx.g().st()
    txt = (ctx.memory.get("gs_rollover_txt") or "").lower()
    require(
        st["boxed"][0] == 30
        and st["boxed"][1] == 1
        and st["pc"][1] == 0
        and "was full" in txt
        and "box2" in txt.replace(" ", ""),
        f"unexpected gift rollover result: boxed={st['boxed']} pc={st['pc']} txt={txt!r}",
    )


@given(r"准备一个二周目携带大师球位于诞生之岛港口的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.data["party"] = []
    ctx.builder.party_add("RAYQUAZA", 95, moves=["EXTREME_SPEED", "THUNDERBOLT"])
    ctx.builder.give_item("MASTER_BALL", 1)
    ctx.builder.position("BirthIsland_Harbor", 8, 5, facing=1)
    _boot_fp_ctx(ctx)


@when(r"玩家登岛解开十一触三角谜题遭遇代欧奇希斯先逃跑重进验证复位再重新解谜用大师球收服")
def _(ctx: Context):
    import playthrough_frlg as p
    from event_island_playthrough import (
        revisit_completed_event,
        start_event_battle,
        triangle_touch,
        verify_event_outcome,
        walk_exit,
    )
    from gifts_statics_shiny_regression import _catch_master_to_overworld, _flee_to_overworld
    g = ctx.g()
    walk_exit(g, "BirthIsland_Exterior")
    for stg in range(10):
        triangle_touch(g, stg)
    start_event_battle(g, "DEOXYS")
    _flee_to_overworld(g)
    verify_event_outcome(g, "DEOXYS", "ran")
    walk_exit(g, "BirthIsland_Harbor")
    walk_exit(g, "BirthIsland_Exterior")
    p.walk(g, 15, 14)
    ctx.memory["gs_deoxys_respawned"] = g.npc_at(15, 12) is not None

    for stg in range(10):
        triangle_touch(g, stg)
    start_event_battle(g, "DEOXYS")
    _catch_master_to_overworld(g)
    verify_event_outcome(g, "DEOXYS", "caught")
    revisit_completed_event(g, "DEOXYS")
    ctx.memory["gs_deoxys_caught_absent"] = not any(
        n["script"] == "BirthIsland_Exterior_EventScript_Triangle" for n in g.d.npcs()
    )


@then(r"逃跑不会置位已战或飞走旗标且重进后三角巨石复位而收服后置位已战旗标且重进不再出现")
def _(ctx: Context):
    st = ctx.g().st()
    require(
        ctx.memory.get("gs_deoxys_respawned") is True
        and ctx.memory.get("gs_deoxys_caught_absent") is True
        and "FLAG_FOUGHT_DEOXYS" in st["flags"]
        and "FLAG_DEOXYS_FLEW_AWAY" not in st["flags"],
        f"unexpected Deoxys outcome state: {ctx.memory} flags={st['flags']}",
    )


@given(r"准备一个训练家编号固定且携带异或值为 7 与异或值为 8 两只喷火龙的一号路存档")
def _(ctx: Context):
    tid = 0x12345678
    tid_xor = (tid & 0xFFFF) ^ (tid >> 16)
    pid_7 = (0x0001 << 16) | (0x0001 ^ tid_xor ^ 7)
    pid_8 = (0x0001 << 16) | (0x0001 ^ tid_xor ^ 8)
    ctx.builder = SaveBuilder()
    ctx.builder.data["trainer_id"] = tid
    ctx.builder.party_add("CHARIZARD", 50, ability="ILLUMINATE", personality=pid_7, ot_id=tid, moves=["FLAMETHROWER"])
    ctx.builder.party_add("CHARIZARD", 50, personality=pid_8, ot_id=tid, moves=["FLAMETHROWER"])
    ctx.builder.position("Route1", 10, 6)
    _boot_fp_ctx(ctx, automatic_repels=False)


@when(r"玩家进入野生战斗先后派出两只喷火龙比对立绘像素并保存游戏冷重启核对")
def _(ctx: Context):
    from gifts_statics_shiny_regression import _flee_to_overworld
    from trainer_tower_playthrough import save_with_menu
    g = ctx.g()
    ctx.memory["gs_shiny_init"] = list(g.st()["party_shiny"])
    for _ in range(40):
        if g.in_battle_chain():
            break
        d = "right" if g.pos()[1] == 10 else "left"
        g.cmd(cmd="press_sequence", buttons=[d, d])
        g.step(18)
    g.wait("battle", 600)
    for _ in range(80):
        if (g.battle_state() or {}).get("phase") == "menu":
            break
        g.tap("a", gap=2)
    p1 = g.save_path.parent / "shiny7.png"
    p2 = g.save_path.parent / "normal8.png"
    g.cmd(cmd="capture_frame", path=str(p1))
    g.battle_action("POKEMON")
    for _ in range(60):
        if ((g.battle_state() or {}).get("party_menu") or {}).get("phase") == "Picking":
            break
        g.step(2)
    g.tap("right", gap=3)
    g.tap("a", gap=3)
    g.tap("a", gap=3)
    for _ in range(240):
        if (g.battle_state() or {}).get("phase") == "menu":
            break
        g.tap("a", gap=3)
    g.cmd(cmd="capture_frame", path=str(p2))
    ctx.memory["gs_frames_differ"] = p1.read_bytes() != p2.read_bytes()
    _flee_to_overworld(g)

    save_with_menu(g)
    sav_path = g.save_path
    sav_dir = sav_path.parent
    g.close()
    ctx.game = Game(save_path=sav_path, cwd=sav_dir)
    ctx.game.wait("control_ready", 400)


@then(r"异或值为 7 的喷火龙判定为异色而异或值为 8 判定为非异色且两者战斗画面不同并在重启后保持一致")
def _(ctx: Context):
    require(
        ctx.memory.get("gs_shiny_init") == [True, False]
        and ctx.memory.get("gs_frames_differ") is True
        and ctx.g().st()["party_shiny"] == [True, False],
        f"unexpected Gen 3 shiny boundary / render / reboot state: {ctx.memory} reboot={ctx.g().st()['party_shiny']}",
    )


# 6. battle_tutorials_ai_flows.zh.feature
@given(r"准备一个尚未触发抓宠教学的女主叶子常青市北出口存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder(player_name="LEAF", player_female=True)
    ctx.builder.flag("FLAG_SYS_POKEMON_GET", True)
    ctx.builder.flag("FLAG_SYS_POKEDEX_GET", True)
    ctx.builder.var("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1)
    ctx.builder.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    ctx.builder.data["bag"]["slots"] = [r for r in ctx.builder.data["bag"]["slots"] if r[0] != "TEACHY_TV"]
    ctx.builder.position("ViridianCity", 20, 9, facing=2)
    _boot_fp_ctx(ctx)


@when(r"玩家向北踏入教学触发格观看老人捕获独角虫并结束教学剧情")
def _(ctx: Context):
    import playthrough_frlg as p
    g = ctx.g()
    ctx.memory["bt_dex_before"] = list(g.st()["dex"])
    p.walk(g, 20, 8, tries=20)
    saw_ui = None
    for _ in range(1800):
        st = g.st()
        b_ui = (st.get("gender_ui") or {}).get("battle")
        if b_ui is not None and saw_ui is None:
            saw_ui = dict(b_ui)
        if saw_ui is not None and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        g.tap("a", gap=3)
    ctx.memory["bt_old_man_ui"] = saw_ui


@then(r"教学中强制使用老人立绘与男款背包且独角虫既不计入见过也不计入捕获并获得教学电视")
def _(ctx: Context):
    g = ctx.g()
    g.save()
    saved = json.loads(g.save_path.read_text())
    ui = ctx.memory.get("bt_old_man_ui") or {}
    require(
        ui.get("old_man") is True
        and ui.get("bag_female") is False
        and "WEEDLE" not in saved.get("dex_seen", [])
        and "WEEDLE" not in saved.get("dex_caught", [])
        and g.st()["dex"] == ctx.memory.get("bt_dex_before")
        and g.bag_count("TEACHY_TV") == 1,
        f"unexpected Old Man tutorial outcome: ui={ui} saved_seen={saved.get('dex_seen')} bag={g.st()['bag']}",
    )


@given(r"准备一个二周目携带两只满级飞天螳螂位于七之岛塞瓦峡谷精英情侣面前的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame()
    ctx.builder.data["battle_style_set"] = True
    ctx.builder.data["party"] = []
    ctx.builder.party_add("METAGROSS", 100, ability="CLEAR_BODY", held_item="SILK_SCARF",
                          evs=[0, 252, 0, 252, 0, 0], moves=["FALSE_SWIPE", "METEOR_MASH"])
    ctx.builder.party_add("METAGROSS", 100, ability="CLEAR_BODY", held_item="SILK_SCARF",
                          evs=[0, 252, 0, 252, 0, 0], moves=["FALSE_SWIPE", "LIGHT_SCREEN"])
    ctx.builder.position("SevenIsland_SevaultCanyon", 13, 13, facing=3)
    _boot_fp_ctx(ctx)


@when(r"玩家首回合用点到为止将对手双宠压至 1 点体力并在次回合待机观察对手行动")
def _(ctx: Context):
    from double_battle_regression import RING_E1, _pick_slot_move, _resolve_double_round
    g = ctx.g()
    g.face("right")
    g.tap("a", gap=2)
    for _ in range(1200):
        db = g.st().get("dbattle")
        if db and db.get("phase") == "choose0" and db.get("action_list"):
            break
        g.tap("a", gap=3)
    _pick_slot_move(g, 0, 0, target_ring=RING_E1)
    _pick_slot_move(g, 1, 0, target_ring=RING_E1)
    _resolve_double_round(g)
    msgs_all: list[str] = []
    for _ in range(4):
        _pick_slot_move(g, 0, 0, target_ring=RING_E1)
        _pick_slot_move(g, 1, 1)
        msgs_r, _ = _resolve_double_round(g)
        msgs_all.extend(msgs_r)
        if (g.st().get("double_trainer_items") or {}).get("remaining", 2) <= 1:
            break
    ctx.memory["bt_dti_after"] = g.st().get("double_trainer_items")
    ctx.memory["bt_dti_msgs"] = msgs_all


@then(r"双打对手训练家 AI 消耗全复药使剩余药量减少并展示使用全复药提示")
def _(ctx: Context):
    dti = ctx.memory.get("bt_dti_after") or {}
    msgs = ctx.memory.get("bt_dti_msgs") or []
    require(
        dti.get("remaining", 2) <= 1 and any("full restore" in m.lower() for m in msgs),
        f"unexpected Double Battle FULL_RESTORE state: dti={dti} msgs={msgs}",
    )


@given(r"准备一个携带月亮伊布位于二十二号路早期劲敌触发点旁的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.data["battle_style_set"] = True
    ctx.builder.flag("FLAG_SYS_POKEMON_GET", True)
    ctx.builder.var("VAR_MAP_SCENE_ROUTE22", 1)
    ctx.builder.var("VAR_STARTER_MON", 2)  # PIDGEY Lv9 + SQUIRTLE Lv9
    ctx.builder.party_add("UMBREON", 45, moves=["PERISH_SONG", "SPLASH", "PURSUIT"])
    ctx.builder.party_add("BLISSEY", 65, moves=["SPLASH"])
    ctx.builder.position("Route22", 34, 5, facing=2)
    _boot_fp_ctx(ctx)


@when(r"玩家对劲敌波波施放灭亡之歌倒数至 1 并在劲敌主动换出杰尼龟的回合选择追打")
def _(ctx: Context):
    import playthrough_frlg as p
    from battle_tutorials_ai_flows_regression import _use_single_move, _wait_battle_menu
    g = ctx.g()
    p.walk(g, 33, 5, tries=10)
    _wait_battle_menu(g)
    _use_single_move(g, 0)  # PERISH_SONG -> 3
    _use_single_move(g, 1)  # SPLASH -> 2
    _use_single_move(g, 1)  # SPLASH -> 1
    ctx.memory["bt_pursuit_msgs"] = _use_single_move(g, 2)  # PURSUIT intercepts switch!
    ctx.memory["bt_after_bs"] = dict(g.battle_state() or {})


@then(r"追打在波波收回前先行触发将其击倒且替补登场的杰尼龟保持满体力无伤")
def _(ctx: Context):
    bs = ctx.memory.get("bt_after_bs") or {}
    msgs = ctx.memory.get("bt_pursuit_msgs") or []
    require(
        bs.get("foe") == "SQUIRTLE"
        and bs.get("foe_hp") == bs.get("foe_max")
        and any("pursuit" in m.lower() for m in msgs),
        f"unexpected single-battle PURSUIT intercept state: bs={bs} msgs={msgs}",
    )


# ── s50..s55 Specialized BDD Acceptance Steps (18 Scenarios) ────────────────

# 1. pokedex_deep.zh.feature
@given(r"准备一个仅开启关都图鉴但已登记关都与成都代表物种的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("PalletTown", 6, 8)
    ctx.builder.party_add("PIDGEY", 12, moves=["TACKLE"])
    nine_reps = [
        "RATTATA", "CATERPIE", "GOLDEEN", "TENTACOOL", "ZUBAT",
        "GEODUDE", "SPEAROW", "MEOWTH", "MEWTWO",
    ]
    ctx.builder.dex_caught(["PIDGEY", "TYRANITAR"])
    ctx.builder.dex_seen(nine_reps + ["PIDGEY", "TYRANITAR"])
    _boot_fp_ctx(ctx)


@when(r"玩家先在关都图鉴查看目录再开启全国图鉴浏览九大栖息地与分布页")
def _(ctx: Context):
    import json
    from pokedex_deep_regression import _move_top_cursor, _open_pokedex_top, _wait_dex_main
    from ui_cards_options_regression import _close_start_to_overworld
    g = ctx.g()
    _open_pokedex_top(g)
    _move_top_cursor(g, 1)  # Kanto Numerical
    g.tap("a", gap=10)
    nk = _wait_dex_main(g, "Numerical")
    ctx.memory["pd_kanto_count"] = nk.get("ordered_count")
    g.tap("b", gap=10)
    _wait_dex_main(g, "Top")
    g.tap("b", gap=10)
    _close_start_to_overworld(g)

    # Enable National Dex in save & reload
    nine_reps = [
        "RATTATA", "CATERPIE", "GOLDEEN", "TENTACOOL", "ZUBAT",
        "GEODUDE", "SPEAROW", "MEOWTH", "MEWTWO",
    ]
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.data["dex_seen"] = []
    ctx.builder.data["dex_caught"] = []
    ctx.builder.position("PalletTown", 6, 8)
    ctx.builder.party_add("PIDGEY", 12, moves=["TACKLE"])
    ctx.builder.dex_caught(["PIDGEY", "TYRANITAR"])
    ctx.builder.dex_seen(nine_reps + ["PIDGEY", "TYRANITAR"])
    _boot_fp_ctx(ctx)
    g2 = ctx.g()

    pd_top = _open_pokedex_top(g2)
    ctx.memory["pd_habitats"] = pd_top.get("unlocked_categories")
    _move_top_cursor(g2, 2)  # National Numerical
    g2.tap("a", gap=10)
    nn = _wait_dex_main(g2, "Numerical")
    ctx.memory["pd_nat_count"] = nn.get("ordered_count")
    # Inspect #016 PIDGEY AREA markers (`Numerical` -> index 15 (#016) -> `A` -> `Mon` -> `A` -> `state == 9`)
    for _ in range(25):
        s_num = _wait_dex_main(g2, "Numerical")
        if int(s_num["ordered_scroll"]) + int(s_num["ordered_row"]) >= 15:
            break
        g2.tap("down", gap=4)
    g2.tap("a", gap=10)
    _wait_dex_main(g2, "Mon", state=5)
    g2.tap("a", gap=10)
    am = _wait_dex_main(g2, "Mon", state=9).get("area_markers") or []
    ctx.memory["pd_pidgey_markers"] = len(am)


@then(r"关都图鉴隐藏超世代编号物种而全国图鉴完整开放九大栖息地与野外分布标记")
def _(ctx: Context):
    require(
        ctx.memory.get("pd_kanto_count") == 150
        and ctx.memory.get("pd_habitats") == 0x1FF
        and ctx.memory.get("pd_nat_count") == 248
        and int(ctx.memory.get("pd_pidgey_markers") or 0) >= 5,
        f"unexpected Kanto vs National Pokédex state: {ctx.memory}",
    )


@given(r"准备一个已捕获鬼斯、地鼠与卡比兽但仅见过超梦的全国图鉴存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.data["dex_seen"] = []
    ctx.builder.data["dex_caught"] = []
    ctx.builder.position("PalletTown", 6, 8)
    ctx.builder.party_add("GASTLY", 15, moves=["LICK"])
    ctx.builder.dex_caught(["GASTLY", "DIGLETT", "SNORLAX"])
    ctx.builder.dex_seen(["GASTLY", "DIGLETT", "SNORLAX", "MEWTWO"])
    _boot_fp_ctx(ctx)


@when(r"玩家打开图鉴依次进入最轻排序与最矮排序列表并打开首项详情")
def _(ctx: Context):
    from pokedex_deep_regression import _move_top_cursor, _open_pokedex_top, _wait_dex_main
    g = ctx.g()
    _open_pokedex_top(g)
    # National TOC index 16 = LIGHTEST (order 3), index 17 = SMALLEST (order 4)
    _move_top_cursor(g, 16)
    g.tap("a", gap=10)
    ch_l = _wait_dex_main(g, "Characteristic")
    ctx.memory["pd_light_cnt"] = ch_l.get("ordered_count")
    g.tap("a", gap=10)
    cat_l = _wait_dex_main(g, "Category", state=5)
    ctx.memory["pd_light_first"] = cat_l["page_species"][cat_l["category_slot"]]
    g.tap("b", gap=10)
    _wait_dex_main(g, "Characteristic")
    g.tap("b", gap=10)
    _wait_dex_main(g, "Top")

    _move_top_cursor(g, 17)
    g.tap("a", gap=10)
    ch_s = _wait_dex_main(g, "Characteristic")
    ctx.memory["pd_small_cnt"] = ch_s.get("ordered_count")
    g.tap("a", gap=10)
    cat_s = _wait_dex_main(g, "Category", state=5)
    ctx.memory["pd_small_first"] = cat_s["page_species"][cat_s["category_slot"]]


@then(r"最轻列表首项为鬼斯、最矮列表首项为地鼠且仅见过的超梦不进入体重身高排序")
def _(ctx: Context):
    require(
        ctx.memory.get("pd_light_cnt") == 3
        and ctx.memory.get("pd_small_cnt") == 3
        and ctx.memory.get("pd_light_first") == 92   # GASTLY
        and ctx.memory.get("pd_small_first") == 50,  # DIGLETT
        f"unexpected LIGHTEST / SMALLEST Pokédex state: {ctx.memory}",
    )


@given(r"准备一个图鉴尚未见过未知图腾且身处阿之石室携带妙蛙花的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.data["dex_seen"] = ["VENUSAUR"]
    ctx.builder.data["dex_caught"] = ["VENUSAUR"]
    ctx.builder.data["dex_personalities"] = {"unown": 0, "spinda": 0}
    ctx.builder.flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS", True)
    ctx.builder.party_add("VENUSAUR", 90, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    ctx.builder.give_item("MASTER_BALL", 5)
    ctx.builder.position("SevenIsland_TanobyRuins_MoneanChamber", 10, 10)
    _boot_fp_ctx(ctx, automatic_repels=False)


@when(r"玩家使用甜甜香气遭遇首只未知图腾并投出大师球捕获保存后冷重启打开图鉴详情")
def _(ctx: Context):
    from field_moves_regression import _wait_field_effect_done
    from playthrough_frlg import pick_field_move
    g = ctx.g()
    pick_field_move(g, "SWEET_SCENT", slot=0)
    _wait_field_effect_done(g, tries=500, min_frames=220)
    g.wait("battle", 700)
    res = g.catch_mon(ball="MASTER_BALL", balls=2, weaken=False)
    require(res == "caught", f"expected MASTER_BALL catch, got {res}")
    for _ in range(240):
        if g.st()["mode"] == "overworld" and not g.st().get("locked"):
            break
        g.tap("b", gap=4)
    ctx.memory["pd_caught_pid"] = g.st()["party"][1]["identity"][1]
    g.save()
    sav = g.save_path
    sav_dir = sav.parent
    g.close()
    ctx.game = Game(save_path=sav, cwd=sav_dir, automatic_repels=True)
    ctx.game.wait("control_ready", 400)
    ctx.memory["pd_reloaded_pid"] = ((ctx.g().st().get("pokedex_screen") or {}).get("dex_personalities") or {}).get("unown")


@then(r"图鉴持久化记录该首只未知图腾的性格值并在重启后展示相同字母形态")
def _(ctx: Context):
    c_pid = ctx.memory.get("pd_caught_pid")
    r_pid = ctx.memory.get("pd_reloaded_pid")
    require(bool(c_pid) and c_pid == r_pid, f"Unown PID mismatch across cold reload: {c_pid} != {r_pid}")


# 2. bag_containers.zh.feature
@given(r"准备一个携带受伤皮卡丘并持有三枚橙橙果与两枚文柚果的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("PalletTown_PlayersHouse_2F", 4, 4)
    ctx.builder.party_add("PIKACHU", 25, hp=15, moves=["THUNDER_SHOCK"])
    ctx.builder.give_item("BERRY_POUCH", 1)
    ctx.builder.give_item("ORAN_BERRY", 3)    # #139
    ctx.builder.give_item("SITRUS_BERRY", 2)  # #142
    _boot_fp_ctx(ctx)


@when(r"玩家从重要物品袋打开树果袋依次对皮卡丘使用橙橙果、让其携带橙橙果并测试丢弃确认上下边界后丢弃一枚文柚果")
def _(ctx: Context):
    from bag_containers_regression import _open_pouch_from_bag
    from pc_storage_regression import _open_field_bag_ready, _wait_for
    g = ctx.g()
    _open_pouch_from_bag(g)
    # 1. USE ORAN_BERRY (row 0)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu")
    g.tap("a", gap=4)
    _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("pouch_use") is not None), "Pouch USE")
    for _ in range(240):
        st = g.st()
        if (st.get("native_party_bag_parent") or {}).get("pouch_use") is None and st.get("mode") == "pouch" and (st.get("pouch") or {}).get("stage") == "List":
            break
        g.tap("a", gap=4)

    # 2. GIVE ORAN_BERRY (row 0) -> Pikachu
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu 2")
    g.tap("down", gap=2)
    g.tap("a", gap=4)
    _wait_for(g, lambda s: (s.get("native_party_bag_parent") or {}).get("callback") == "RunParty" and s["native_party_bag_parent"].get("ready"), "Pouch GIVE")
    g.tap("a", gap=4)
    for _ in range(200):
        st = g.st()
        if st.get("mode") == "pouch" and (st.get("native_party_bag_parent") or {}).get("origin") == "None" and (st.get("pouch") or {}).get("stage") == "List" and not (st.get("pouch") or {}).get("notice"):
            break
        g.tap("a", gap=4)

    # 3. TOSS 1 SITRUS_BERRY (row 1) + non-wrapping Up/Down TossConfirm check
    if g.st()["pouch"]["cursor"] != 1:
        g.tap("down", gap=2)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "Menu", "Pouch Menu TOSS")
    g.tap("down", gap=2)
    g.tap("down", gap=2)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "TossHowMany", "TossHowMany")
    g.tap("a", gap=3)  # qty = 1
    _wait_for(g, lambda s: (s.get("pouch") or {}).get("stage") == "TossConfirm", "TossConfirm")
    g.tap("up", gap=2)
    up_stayed_yes = g.st()["pouch"]["yes"] is True
    g.tap("down", gap=2)
    g.tap("down", gap=2)
    down_stayed_no = g.st()["pouch"]["yes"] is False
    g.tap("up", gap=2)
    g.tap("a", gap=3)  # Confirm YES
    for _ in range(60):
        if g.st().get("mode") == "pouch" and (g.st().get("pouch") or {}).get("stage") == "List" and not g.st()["pouch"].get("notice"):
            break
        g.tap("a", gap=3)
    g.tap("b", gap=6)
    host = _open_field_bag_ready(g)
    ctx.memory["bc_pouch_nowrap"] = up_stayed_yes and down_stayed_no and host.get("bag_pocket") == 1


@then(r"皮卡丘恢复十点体力并携带橙橙果且丢弃确认光标上下不回绕并准确扣减一枚文柚果")
def _(ctx: Context):
    g = ctx.g()
    p0 = g.st()["party"][0]
    require(
        p0["hp"] == 25
        and p0["item"] == "ORAN_BERRY"
        and ctx.memory.get("bc_pouch_nowrap") is True
        and g.bag_count("SITRUS_BERRY") == 1,
        f"unexpected Berry Pouch state: p0={p0} sitrus={g.bag_count('SITRUS_BERRY')} mem={ctx.memory}",
    )


@given(r"准备一个持有十万伏特招式学习器与居合斩秘传机且位于常青友好商店柜台前的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("CeruleanCity_Mart", 4, 3)
    ctx.builder.money(500)
    ctx.builder.party_add("PIKACHU", 25, moves=["QUICK_ATTACK"])
    ctx.builder.data["bag"]["slots"] = [["TM_CASE", 1], ["HM01", 1], ["TM24", 1]]
    _boot_fp_ctx(ctx)


@when(r"玩家向店员选择卖出并从重要物品袋打开招式盒尝试点击秘传机再卖出十万伏特招式学习器")
def _(ctx: Context):
    from pc_storage_regression import _wait_for
    from pokemart_regression import open_mart
    g = ctx.g()
    open_mart(g)
    g.shop_select(sell=True)
    for _ in range(80):
        inv = (g.st().get("shop") or {}).get("inventory") or {}
        if inv.get("ready") and inv["resources"]["bag_pocket"] == 1:
            break
        if inv.get("ready"):
            g.tap("right", gap=4)
        else:
            g.step(3)
    g.tap("a", gap=6)
    _wait_for(
        g,
        lambda s: ((s.get("shop") or {}).get("inventory") or {}).get("container") == "Tm"
        and ((s.get("shop") or {}).get("inventory") or {}).get("ready") is True,
        "Mart SELL TM Case",
    )
    # Row 0 = HM01 -> Reject
    g.tap("a", gap=4)
    rejected = False
    for _ in range(200):
        sh = g.st().get("shop") or {}
        if sh.get("sell_text") == "Reject":
            rejected = True
            if (sh.get("sell_printer") or {}).get("waiting_new_ab"):
                g.tap("a", gap=2)
            else:
                g.step(2)
            continue
        if rejected and sh.get("sell_text") is None and (sh.get("inventory") or {}).get("ready"):
            break
        g.step(2)
    ctx.memory["bc_hm_rejected"] = rejected

    # Row 1 = TM24 (Thunderbolt, price ¥3000 -> sells for ¥1500 -> money 500 + 1500 = 2000!)
    g.tap("down", gap=3)
    g.tap("a", gap=4)
    for _ in range(240):
        sh = g.st().get("shop") or {}
        inv = sh.get("inventory") or {}
        if g.st()["money"] == 2000 and inv.get("container") == "Tm" and inv.get("ready"):
            break
        g.tap("a", gap=3)
    g.shop_close()


@then(r"招式盒对秘传机显示无标价并拒绝收购而十万伏特招式学习器按半价一千五百元成交入账")
def _(ctx: Context):
    g = ctx.g()
    require(
        ctx.memory.get("bc_hm_rejected") is True
        and g.bag_count("HM01") == 1
        and g.bag_count("TM24") == 0
        and g.st()["money"] == 2000,
        f"unexpected Mart TM Case sell state: hm01={g.bag_count('HM01')} tm24={g.bag_count('TM24')} money={g.st()['money']}",
    )


@given(r"准备一个持有伤药、橙橙信纸、自行车与冲浪秘传机且位于真新镇二楼个人电脑前的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("PalletTown_PlayersHouse_2F", 1, 2)
    ctx.builder.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    ctx.builder.data["bag"]["slots"] = [["ORANGE_MAIL", 1], ["BICYCLE", 1], ["HM03", 1], ["POTION", 1]]
    _boot_fp_ctx(ctx)


@when(r"玩家打开个人电脑存物菜单依次尝试存入橙橙信纸、自行车、冲浪秘传机与伤药")
def _(ctx: Context):
    from pc_storage_regression import (
        _wait_for,
        close_player_pc_to_overworld,
        open_bedroom_pc,
        open_pc_item_submenu,
        pc_item_move_cursor,
    )
    g = ctx.g()
    open_bedroom_pc(g)
    open_pc_item_submenu(g)
    pc_item_move_cursor(g, 2, 1)
    g.tap("a", gap=2)
    _wait_for(g, lambda s: s.get("pc_page") == 4, "Deposit page 4")

    pc_item_move_cursor(g, 4, 0)  # ORANGE_MAIL
    g.tap("a", gap=2)
    ctx.memory["bc_mail_msg"] = g.st().get("pc_item_msg")

    pc_item_move_cursor(g, 4, 1)  # BICYCLE
    g.tap("a", gap=2)
    ctx.memory["bc_bike_msg"] = g.st().get("pc_item_msg")

    pc_item_move_cursor(g, 4, 2)  # HM03
    g.tap("a", gap=2)
    ctx.memory["bc_hm_msg"] = g.st().get("pc_item_msg")

    pc_item_move_cursor(g, 4, 3)  # POTION
    g.tap("a", gap=2)
    close_player_pc_to_overworld(g, is_bedroom=True)


@then(r"信件提示无法寄放且重要物品与秘传机均被拒绝而伤药成功存入个人电脑仓库")
def _(ctx: Context):
    g = ctx.g()
    require(
        ctx.memory.get("bc_mail_msg") == "MAIL can't be stored!"
        and "can't be stored!" in str(ctx.memory.get("bc_bike_msg") or "")
        and "can't be stored!" in str(ctx.memory.get("bc_hm_msg") or "")
        and g.st()["pc_items"] == ["POTIONx1"]
        and g.bag_count("POTION") == 0,
        f"unexpected Player PC deposit guard state: mem={ctx.memory} pc_items={g.st()['pc_items']}",
    )


# 3. hof_credits_diploma_save.zh.feature
@given(r"准备一个已有五十届名人堂历史记录且身处冠军房间击败劲敌前夕的存档")
def _(ctx: Context):
    import copy
    import json
    from hof_credits_diploma_save_regression import _drive_hof_room_to_credits
    ctx.builder = SaveBuilder()
    ctx.builder.position("PokemonLeague_HallOfFame", 5, 12)
    for i in range(1, 9):
        ctx.builder.flag(f"FLAG_BADGE0{i}_GET", True)
    ctx.builder.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    ctx.builder.flag("FLAG_SYS_POKEDEX_GET", True)
    ctx.builder.party_add("CHARIZARD", 70, moves=["FLAMETHROWER"])
    _boot_fp_ctx(ctx)

    # Seed 1 canonical HoF entry, then expand to 50 teams (#1 = BULBASAUR=1, #2..#50 = PIKACHU=25)
    g = ctx.g()
    _drive_hof_room_to_credits(g)
    sav = g.save_path
    sav_dir = sav.parent
    g.close()
    saved = json.loads(sav.read_text())
    tmpl = saved["hall_of_fame_records"][0]
    t1 = copy.deepcopy(tmpl)
    t1["mons"][0]["species"] = 1
    t1["mons"][0]["level"] = 11
    tmid = copy.deepcopy(tmpl)
    tmid["mons"][0]["species"] = 25
    tmid["mons"][0]["level"] = 25
    saved["hall_of_fame_records"] = [t1] + [copy.deepcopy(tmid) for _ in range(49)]
    saved["hall_of_fame"] = [[["BULBASAUR", 11]]] + [[["PIKACHU", 25]] for _ in range(49)]
    gs = dict(saved.get("game_stats") or [])
    gs["GAME_STAT_ENTERED_HOF"] = 50
    saved["game_stats"] = list(gs.items())
    saved["party"][0]["champion_ribbon"] = False
    saved["map"] = "PokemonLeague_HallOfFame"
    saved["x"] = 5
    saved["y"] = 12
    saved["continue_game_warp_status"] = False
    saved["vars"] = [[k, v] for k, v in (saved.get("vars") or []) if k != "VAR_TEMP_1"]
    sav.write_text(json.dumps(saved))
    ctx.game = Game(save_path=sav, cwd=sav_dir, automatic_repels=True)


@when(r"玩家击败冠军劲敌跟随大木博士登记第五十一届名人堂观看职员表并按继续游戏回到真新镇")
def _(ctx: Context):
    import json
    from hof_credits_diploma_save_regression import _drive_hof_room_to_credits
    from playthrough_frlg import league_credits
    g = ctx.g()
    _drive_hof_room_to_credits(g)
    league_credits(g)
    g.continue_after_reset()
    g.wait("control_ready", 400)
    after = json.loads(g.save_path.read_text())
    recs = [r for r in (after.get("hall_of_fame_records") or []) if r is not None]
    ctx.memory["hd_recs_len"] = len(recs)
    ctx.memory["hd_oldest_sp"] = recs[0]["mons"][0]["species"]
    ctx.memory["hd_newest_sp"] = recs[-1]["mons"][0]["species"]
    ctx.memory["hd_ribbon"] = bool(after["party"][0].get("champion_ribbon"))


@then(r"名人堂记录总数保持五十届且首条顺延为原第二届、末条记录新阵容并为出战宝可梦授予冠军缎带")
def _(ctx: Context):
    require(
        ctx.memory.get("hd_recs_len") == 50
        and ctx.memory.get("hd_oldest_sp") == 25
        and ctx.memory.get("hd_newest_sp") == 6
        and ctx.memory.get("hd_ribbon") is True,
        f"unexpected 50-team HoF rollover state: {ctx.memory}",
    )


@given(r"准备一个先集齐关都一百五十种但不含梦幻与超世代幻之宝可梦的玉虹大厦三楼存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder().postgame(team=[])
    ctx.builder.data["dex_seen"] = []
    ctx.builder.data["dex_caught"] = []
    ctx.builder.position("CeladonCity_Condominiums_3F", 3, 9)
    ctx.builder.party_add("PIKACHU", 30, moves=["THUNDERBOLT"])
    ctx.builder.dex_kanto_complete()
    _boot_fp_ctx(ctx)


@when(r"玩家先向开发室总监领取关都奖状再补齐全国三百八十种常规物种再次对话查看奖状")
def _(ctx: Context):
    import json
    from hof_credits_diploma_save_regression import _talk_to_designer
    from save_builder import national_380_species
    g = ctx.g()
    dip1, _ = _talk_to_designer(g)
    ctx.memory["hd_dip_kanto"] = dip1

    g.save()
    sav = g.save_path
    sav_dir = sav.parent
    raw = json.loads(sav.read_text())
    sp380 = national_380_species()
    raw["dex_seen"] = sp380
    raw["dex_caught"] = sp380
    g.close()
    sav.write_text(json.dumps(raw))
    ctx.game = Game(save_path=sav, cwd=sav_dir, automatic_repels=True)
    ctx.game.wait("control_ready", 400)
    dip2, _ = _talk_to_designer(ctx.g())
    ctx.memory["hd_dip_national"] = dip2


@then(r"首次对话展示关都奖状而补齐三百八十种后无需幻之宝可梦即可切换展示全国奖状")
def _(ctx: Context):
    d1 = ctx.memory.get("hd_dip_kanto") or {}
    d2 = ctx.memory.get("hd_dip_national") or {}
    require(
        d1.get("national") is False and d2.get("national") is True,
        f"unexpected Kanto -> National Diploma transition: d1={d1} d2={d2}",
    )


@given(r"准备一个含有有效存档与名人堂记录的冷启动运行目录")
def _(ctx: Context):
    from boot_intro_regression import ensure_startup_binary
    ensure_startup_binary()
    w = ctx.tmpdir
    sb = SaveBuilder().postgame()
    sb.position("PalletTown", 6, 8)
    sb.write(w / "save.json")
    ctx.memory["hd_clear_dir"] = w


@when(r"玩家在标题画面按上加选择加 B 键先按默认否软重启保留存档再重进选是确认清除全部数据")
def _(ctx: Context):
    from boot_intro_regression import ColdRoot
    w = ctx.memory["hd_clear_dir"]
    sav = w / "save.json"
    r = ColdRoot(w, cold_boot=False)
    try:
        def _reach_title():
            for _ in range(120):
                st = r.state()
                if st.get("scene") == "title" and st.get("title_running") is True:
                    return
                if st.get("scene") == "boot":
                    if st.get("phase") in ("game_freak", "fight"):
                        r.tap("a", gap=2)
                    else:
                        r.step(10)
                elif st.get("scene") == "title":
                    if int(st.get("title_init", 0)) >= 3:
                        r.tap("a", gap=2)
                    else:
                        r.step(4)
                else:
                    r.step(4)

        _reach_title()
        r.step(2, "up", "select", "b")
        for _ in range(30):
            if (r.state().get("clear_save") or {}).get("ready"):
                break
            r.step(2)
        ctx.memory["hd_default_no"] = (r.state()["clear_save"]["cursor"] == 1)
        r.tap("a", gap=2)  # NO -> soft reset keeping save
        for _ in range(30):
            if r.state().get("scene") == "boot":
                break
            r.step(2)
        _reach_title()
        r.tap("start", gap=2)
        for _ in range(60):
            if r.state().get("main_menu") is True:
                break
            r.step(4)
        ctx.memory["hd_kept_continue"] = (r.state().get("main_menu") is True and sav.is_file())
        for _ in range(30):
            if r.state().get("scene") == "title" and r.state().get("title_running") and not r.state().get("main_menu"):
                break
            r.tap("b", gap=4)
        _reach_title()

        # Re-enter ClearSaveScreen -> Up (YES) -> A -> wipes save!
        r.step(2, "up", "select", "b")
        for _ in range(30):
            if (r.state().get("clear_save") or {}).get("ready"):
                break
            r.step(2)
        r.tap("up", gap=2)
        r.step(1, "a")
        for _ in range(30):
            if r.state().get("scene") == "boot":
                break
            r.step(2)
        ctx.memory["hd_wiped_file"] = (not sav.exists())
        _reach_title()
        r.tap("start", gap=2)
        jumped_intro = False
        for _ in range(80):
            st_a = r.step(4)
            if st_a.get("started") and (st_a.get("game") or {}).get("mode") == "intro":
                jumped_intro = True
                break
        ctx.memory["hd_jumped_intro"] = jumped_intro
    finally:
        r.close()


@then(r"选否重启后主菜单仍保留继续游戏而选是清档重启后仅剩从头开始与设置两项")
def _(ctx: Context):
    require(
        ctx.memory.get("hd_default_no") is True
        and ctx.memory.get("hd_kept_continue") is True
        and ctx.memory.get("hd_wiped_file") is True
        and ctx.memory.get("hd_jumped_intro") is True,
        f"unexpected ClearSaveScreen flow: {ctx.memory}",
    )


# 4. field_cutscenes_weather_bgm.zh.feature
@given(r"准备一个已在圣安奴号取得居合斩秘传机且刚踏出船舱回到枯叶港栈桥的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("SSAnne_1F_Corridor", 19, 2)
    ctx.builder.var("VAR_MAP_SCENE_VERMILION_CITY", 1)
    ctx.builder.give_item("SS_TICKET", 1)
    ctx.builder.give_item("HM01", 1)
    ctx.builder.party_add("PIKACHU", 28, moves=["THUNDERBOLT"])
    _boot_fp_ctx(ctx)


@when(r"玩家向北走过栈桥触发圣安奴号起航演出并再次返回检票水手处对话")
def _(ctx: Context):
    from pc_storage_regression import _record_field_text
    from playthrough_frlg import clear_prompts
    g = ctx.g()
    g.face("up")
    g.d.drive(["up"], frames=12)
    hull_positions: set[int] = set()
    for _ in range(800):
        st = g.st()
        if st.get("ss_anne") and st["ss_anne"].get("hull_x2") is not None:
            hull_positions.add(int(st["ss_anne"]["hull_x2"]))
        if st.get("map") == "VermilionCity" and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
            break
        clear_prompts(g)
        g.step(4)
    ctx.memory["cw_hull_moves"] = len(hull_positions)
    # Talk to harbor FerrySailor at `(24, 33)` from `(23, 33)` facing `right`
    from sidequests import talk_at
    ctx.memory["cw_sailor_txt"] = talk_at(g, (23, 33), "right")
    ctx.memory["cw_end_map"] = g.st()["map"]


@then(r"圣安奴号船体驶离港口消失且检票水手确认船只已经起航不再放行登船")
def _(ctx: Context):
    require(
        int(ctx.memory.get("cw_hull_moves") or 0) >= 3
        and ctx.memory.get("cw_end_map") == "VermilionCity"
        and "set sail" in str(ctx.memory.get("cw_sailor_txt") or "").lower(),
        f"unexpected S.S. Anne departure state: {ctx.memory}",
    )


@given(r"准备一个将当前场地天气设为降雨且位于一号路草丛的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("Route1", 12, 20)
    ctx.builder.party_add("VENUSAUR", 50, moves=["SWEET_SCENT", "RAZOR_LEAF"])
    ctx.builder.data["saved_weather"] = 3  # WEATHER_RAIN
    _boot_fp_ctx(ctx, automatic_repels=False)


@when(r"玩家在草丛中走动触发野生宝可梦遭遇进入战斗选招菜单")
def _(ctx: Context):
    from field_moves_regression import _wait_field_effect_done
    from playthrough_frlg import pick_field_move
    g = ctx.g()
    rows = g.grid()["grid"]
    grass = next((x, y) for y, r in enumerate(rows) for x, ch in enumerate(r) if ch == "g")
    g.nav_to(grass[0], grass[1])
    pick_field_move(g, "SWEET_SCENT", slot=0)
    _wait_field_effect_done(g, tries=500, min_frames=220)
    g.wait("battle", 700)
    g.battle_menu_to(0)
    ctx.memory["cw_battle_weather"] = (g.st().get("battle") or {}).get("weather")


@then(r"战斗状态首回合即同步为降雨天气编号一")
def _(ctx: Context):
    require(ctx.memory.get("cw_battle_weather") == 1, f"expected Rain battle weather (1), got {ctx.memory}")


@given(r"准备一个持有自行车与冲浪拉普拉斯且位于真新镇北出口的存档")
def _(ctx: Context):
    ctx.builder = SaveBuilder()
    ctx.builder.position("PalletTown", 11, 2)
    ctx.builder.var("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1)
    ctx.builder.flag("FLAG_GOT_BICYCLE", True)
    ctx.builder.flag("FLAG_BADGE05_GET", True)
    ctx.builder.data["bag"]["slots"] = [["BICYCLE", 1]]
    ctx.builder.party_add("LAPRAS", 40, moves=["SURF", "ICE_BEAM"])
    _boot_fp_ctx(ctx)


@when(r"玩家先骑自行车向北跨入一号路观察音乐再传送至十九号水路冲浪跨入二十号水路观察音乐")
def _(ctx: Context):
    from field_moves_regression import _wait_field_effect_done
    from pc_storage_regression import _wait_for
    from playthrough_frlg import pick_field_move, walk_to_map
    from sidequests import walk_seam
    g = ctx.g()
    g.tap("start", gap=6)
    _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "root" and not s["menu"].get("locked"), "START")
    g.menu_action_to("BAG")
    g.tap("a", gap=6)
    _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("stage") == "Active" and s["native_party_bag_parent"].get("ready"), "Bag")
    g.tap("right", gap=4)
    _wait_for(g, lambda s: (s.get("native_party_bag_parent") or {}).get("bag_pocket") == 1 and s["native_party_bag_parent"].get("ready"), "Key Items")
    g.tap("a", gap=3)
    _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Context", "Bike Context")
    g.tap("a", gap=4)
    _wait_for(g, lambda s: s.get("riding") is True and s.get("mode") == "overworld", "Riding")
    walk_seam(g, "up", "Route1")
    _wait_for(g, lambda s: (s.get("music") or {}).get("current_name") == "MUS_ROUTE1", "MUS_ROUTE1")
    ctx.memory["cw_bike_seam_bgm"] = (g.st().get("music") or {}).get("current_name")

    g.cmd(cmd="warp", map="PalletTown", x=6, y=14)
    g.step(6)
    p_rows = g.grid()["grid"]
    shore = next(
        (x, y)
        for y in range(len(p_rows) - 1)
        for x in range(len(p_rows[y]))
        if p_rows[y][x] == "." and all(p_rows[yy][x] == "~" for yy in range(y + 1, len(p_rows)))
    )
    g.nav_to(shore[0], shore[1])
    g.face("down")
    pick_field_move(g, "SURF", slot=0)
    _wait_field_effect_done(g, tries=300, min_frames=60)
    _wait_for(g, lambda s: s.get("surfing") is True and s.get("mode") == "overworld" and not s.get("water_action"), "Surfing")
    walk_to_map(g, "down", "Route21_North", presses=25)
    ctx.memory["cw_surf_seam_bgm"] = (g.st().get("music") or {}).get("current_name")


@then(r"骑车跨入一号路切换为一号路背景音乐而冲浪跨入二十号水路全程保持冲浪背景音乐")
def _(ctx: Context):
    require(
        ctx.memory.get("cw_bike_seam_bgm") == "MUS_ROUTE1"
        and ctx.memory.get("cw_surf_seam_bgm") == "MUS_SURF",
        f"unexpected Bike vs Surf seam BGM: {ctx.memory}",
    )


# 5. cable_club_link_gates.zh.feature
@given(r"准备一个尚未取得图鉴的常青宝可梦中心二楼存档与刚取得图鉴的一楼扶梯口存档")
def _(ctx: Context):
    ctx.memory["cc_ready"] = True


@when(r"玩家先在无图鉴档依次询问三名二楼接待员再用有图鉴档乘扶梯上二楼完成首次引导剧情")
def _(ctx: Context):
    from cable_club_link_gates_regression import cc01_pre_pokedex_gates, cc02_teala_first_time_tutorial
    cc01_pre_pokedex_gates()
    cc02_teala_first_time_tutorial()
    ctx.memory["cc_s1_ok"] = True


@then(r"无图鉴时三名接待员均提示调整中拒绝服务而首次携图鉴上楼自动走完引导并将场景变量推进为二")
def _(ctx: Context):
    require(ctx.memory.get("cc_s1_ok") is True, "cc01 & cc02 gates did not complete")


@given(r"准备一个同行宝可梦持有自定义名称谜芝果或携有坏蛋的常青中心二楼无线连接存档")
def _(ctx: Context):
    ctx.memory["cc_ready_2"] = True


@when(r"玩家先携坏蛋询问联合房间与直连柜台再换携自定义谜芝果尝试进入联合房间与无线交换")
def _(ctx: Context):
    from cable_club_link_gates_regression import cc03_bad_egg_rejected, cc05_enigma_berry_gate
    cc03_bad_egg_rejected()
    cc05_enigma_berry_gate()
    ctx.memory["cc_s2_ok"] = True


@then(r"坏蛋在打开菜单前即被两侧柜台拦截且持有谜芝果时提示文本准确插值显示该自定义果名")
def _(ctx: Context):
    require(ctx.memory.get("cc_s2_ok") is True, "cc03 & cc05 Bad Egg / Enigma Berry gates did not complete")


@given(r"准备一个仅带喷火龙与嘟嘟的二之岛游戏角存档以及带皮卡丘与嘟嘟利的对照存档")
def _(ctx: Context):
    ctx.memory["cc_ready_3"] = True


@when(r"玩家在未插无线适配器与插入后分别尝试报名跳绳与接果再用合格队伍打开选宠界面按 B 取消")
def _(ctx: Context):
    from cable_club_link_gates_regression import cc08_joyful_game_corner_gates
    cc08_joyful_game_corner_gates()
    ctx.memory["cc_s3_ok"] = True


@then(r"未插适配器与不合格物种均被拒绝并给出二十八英寸或嘟嘟利说明而合格队伍正常打开选宠界面")
def _(ctx: Context):
    require(ctx.memory.get("cc_s3_ok") is True, "cc08 Joyful Game Corner gates did not complete")


# 6. link_wireless_multiplayer.zh.feature
@given(r"启动两个共享有线连接目录的中心二楼独立实例分别携带勇基拉与持金属膜飞天螳螂且已开全国图鉴")
def _(ctx: Context):
    ctx.memory["lw_s1_ready"] = True


@when(r"两端进入交换中心入座先由一方按 B 取消交易再重新确认完成交换并走完进化动画退出冷重启")
def _(ctx: Context):
    from link_wireless_multiplayer_regression import lw01_wired_trade_center, lw02_trade_evolutions
    lw01_wired_trade_center()
    lw02_trade_evolutions()
    ctx.memory["lw_s1_ok"] = True


@then(r"取消时双方宝可梦不变而确认交换后两端分别进化为巨钳螳螂消耗金属膜与胡地并持久化交换次数")
def _(ctx: Context):
    require(ctx.memory.get("lw_s1_ok") is True, "lw01 & lw02 wired Trade Center & evolutions did not complete")


@given(r"启动四个共享有线连接目录的中心二楼独立实例各自携带四只宝可梦并选择四人多人对战")
def _(ctx: Context):
    ctx.memory["lw_s2_ready"] = True


@when(r"四端进入四人圆形竞技场各选三只参战站位由一三号联手击败二四号并离开竞技场返回中心二楼")
def _(ctx: Context):
    from link_wireless_multiplayer_regression import lw05_wired_single_colosseum, lw06_double_and_4p_multi_colosseum
    lw05_wired_single_colosseum()
    lw06_double_and_4p_multi_colosseum()
    ctx.memory["lw_s2_ok"] = True


@then(r"四端战斗中禁止使用背包道具且战后零经验零奖金变动并各自完整恢复原四只满状态同行队伍")
def _(ctx: Context):
    require(ctx.memory.get("lw_s2_ok") is True, "lw05 & lw06 Colosseum battles did not complete")


@given(r"启动三个共享无线连接目录的独立实例满足名人堂与全国图鉴满额并前往二之岛游戏角与常青中心二楼")
def _(ctx: Context):
    ctx.memory["lw_s3_ready"] = True


@when(r"三端依次完成双人跳绳两百连跳、三人嘟嘟利接果两百枚、双人树果碾碎制粉兑药及联合房间交换问候看卡")
def _(ctx: Context):
    from link_wireless_multiplayer_regression import (
        lw07_wireless_pokemon_jump,
        lw08_wireless_dodrio_and_fourth_star,
        lw09_wireless_berry_crush,
        lw10_wireless_union_room,
    )
    lw07_wireless_pokemon_jump()
    lw08_wireless_dodrio_and_fourth_star()
    lw09_wireless_berry_crush()
    lw10_wireless_union_room()
    ctx.memory["lw_s3_ok"] = True


@then(r"主端成功获得苹野果与文柚果解锁训练家卡第四颗金星并在华蓝换得营养药且联合房间显示伙伴金卡与问候")
def _(ctx: Context):
    require(ctx.memory.get("lw_s3_ok") is True, "lw07..lw10 wireless minigames, Berry Crush & Union Room did not complete")


# 7. genetics_natures_friendship_memo.zh.feature
@given(r"准备一个携带两只不同高十六位性格值刺尾虫与两只不同特性位灯笼鱼的存档")
def _(ctx: Context):
    ctx.memory["gn_s1_ready"] = True


@when(r"玩家依次对两只刺尾虫与两只灯笼鱼使用神奇糖果触发升级进化")
def _(ctx: Context):
    from genetics_natures_friendship_memo_regression import gn03_wurmple_split, gn04_gender_and_ability_slot
    gn03_wurmple_split()
    gn04_gender_and_ability_slot()
    ctx.memory["gn_s1_ok"] = True


@then(r"高十六位尾数小于等于四进化为甲壳茧、大于四进化为盾甲茧且电灯怪保持各自蓄电或发光特性")
def _(ctx: Context):
    require(ctx.memory.get("gn_s1_ok") is True, "gn03 & gn04 Wurmple split / ability slot checks did not complete")


@given(r"准备一个携带四十九级代欧奇希斯与二十五级脱壳忍者及营养剂和神奇糖果的存档")
def _(ctx: Context):
    ctx.memory["gn_s2_ready"] = True


@when(r"玩家对代欧奇希斯使用神奇糖果并对脱壳忍者依次使用生命增强剂、攻击增强剂与神奇糖果")
def _(ctx: Context):
    from genetics_natures_friendship_memo_regression import gn05_deoxys_and_shedinja
    gn05_deoxys_and_shedinja()
    ctx.memory["gn_s2_ok"] = True


@then(r"代欧奇希斯按一百八十攻防二十双防重算能力而脱壳忍者拒绝生命增强剂并在升级后维持最大体力为一")
def _(ctx: Context):
    require(ctx.memory.get("gn_s2_ok") is True, "gn05 Deoxys Attack Forme & Shedinja max_hp=1 check did not complete")


@given(r"准备一个包含自抓、自孵、命运邂逅、外来同世代及跨世代交换宝可梦的存档")
def _(ctx: Context):
    ctx.memory["gn_s3_ready"] = True


@when(r"玩家依次打开各槽位宝可梦摘要首页核对备忘录文本并保存重启验证命运孵蛋分支")
def _(ctx: Context):
    from genetics_natures_friendship_memo_regression import gn10_summary_trainer_memos
    gn10_summary_trainer_memos()
    ctx.memory["gn_s3_ok"] = True


@then(r"七种训练家备忘录模板均与火红原版文案逐项吻合且跨越冷重启保持不变")
def _(ctx: Context):
    require(ctx.memory.get("gn_s3_ok") is True, "gn10 Summary Trainer Memos check did not complete")


# 8. hidden_items_badges_rivals.zh.feature
@when(r'执行可再生隐藏道具与寻宝机器回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from hidden_items_badges_rivals_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["hb_result"] = (passed, failed)


@then(r"所选可再生隐藏道具与徽章劲敌回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("hb_result", (0, 1))
    require(passed > 0 and failed == 0, f"hidden_items_badges_rivals failed: passed={passed}, failed={failed}")


# 9. cross_version_link_union.zh.feature
@when(r'执行跨版本通信与联合房间回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from cross_version_link_union_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["cv_result"] = (passed, failed)


@then(r"所选跨版本通信与联合房间回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("cv_result", (0, 1))
    require(passed > 0 and failed == 0, f"cross_version_link_union failed: passed={passed}, failed={failed}")


# 10. battle_extreme_timing_ko.zh.feature
@when(r'执行单双打极端时序与同归于尽回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from battle_extreme_timing_ko_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["xt_result"] = (passed, failed)


@then(r"所选单双打极端时序与同归于尽回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("xt_result", (0, 1))
    require(passed > 0 and failed == 0, f"battle_extreme_timing_ko failed: passed={passed}, failed={failed}")


# 11. gba_sav_interop.zh.feature
@when(r'执行原生 GBA 存档互通回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from gba_sav_interop_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["gsav_result"] = (passed, failed)


@then(r"所选原生 GBA 存档互通回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("gsav_result", (0, 1))
    require(passed > 0 and failed == 0, f"gba_sav_interop failed: passed={passed}, failed={failed}")


# 12. link_battle_records_fanclub.zh.feature
@when(r'执行联机战绩榜与粉丝俱乐部回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from link_battle_records_fanclub_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["br_result"] = (passed, failed)


@then(r"所选联机战绩榜与粉丝俱乐部回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("br_result", (0, 1))
    require(passed > 0 and failed == 0, f"link_battle_records_fanclub failed: passed={passed}, failed={failed}")


# 13. union_chat_wireless_status.zh.feature
@when(r'执行联合房间聊天与无线状态屏回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from union_chat_wireless_status_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["uw_result"] = (passed, failed)


@then(r"所选联合房间聊天与无线状态屏回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("uw_result", (0, 1))
    require(passed > 0 and failed == 0, f"union_chat_wireless_status failed: passed={passed}, failed={failed}")


# 14. wireless_mystery_gift_ereader_tower.zh.feature
@when(r'执行神秘礼物无线分享与读卡器塔层回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from wireless_mystery_gift_ereader_tower_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["mt_result"] = (passed, failed)


@then(r"所选神秘礼物无线分享与读卡器塔层回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("mt_result", (0, 1))
    require(passed > 0 and failed == 0, f"wireless_mystery_gift_ereader_tower failed: passed={passed}, failed={failed}")


# 15. oak_dex_lighting_multi4p.zh.feature
@when(r'执行大木图鉴四天王灯光与四人双打回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from oak_dex_lighting_multi4p_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["om_result"] = (passed, failed)


@then(r"所选大木图鉴四天王灯光与四人双打回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("om_result", (0, 1))
    require(passed > 0 and failed == 0, f"oak_dex_lighting_multi4p failed: passed={passed}, failed={failed}")


# 16. audio_bus_m4a_parity.zh.feature
@when(r'执行实时音频合成与混音总线回归用例 "(?P<ids>[^"]+)"')
def _(ctx: Context, ids: str):
    from audio_bus_regression import run_selected
    passed, failed = run_selected(only=ids)
    ctx.memory["aud_result"] = (passed, failed)


@then(r"所选实时音频合成与混音总线回归用例应全部通过")
def _(ctx: Context):
    passed, failed = ctx.memory.get("aud_result", (0, 1))
    require(passed > 0 and failed == 0, f"audio_bus_m4a_parity failed: passed={passed}, failed={failed}")

