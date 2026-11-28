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
