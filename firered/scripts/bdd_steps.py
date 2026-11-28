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
