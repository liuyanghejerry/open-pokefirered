#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Multi-Instance Cable Link & Wireless Multiplayer Suite (`lw01`–`lw10`).

Closes the final 4 multiplayer cases in `firered/docs/playthrough-cases/cases.csv` (`E01-06`, `E01-07`,
`E01-08`, `E02-01`) by spawning 2–4 real `firered-app` processes over an isolated atomic link hub:
- `lw01` (`E01-06`): Wired 2P `TradeCenter` — sit on `Chair0`/`Chair1`, cancel trade once (`B` on
                     `ConfirmTrade`) verifying untouched parties, execute `PIKACHU <-> EEVEE` trade,
                     verify OT/ID/`traded`/`GAME_STAT_POKEMON_TRADES`, exit room, & cold `CONTINUE`.
- `lw02` (`E01-06`): Trade Evolutions — `KADABRA -> ALAKAZAM` (`EVO_TRADE`) and `SCYTHER + METAL_COAT
                     -> SCIZOR` (`EVO_TRADE_ITEM` with National Dex, consuming `METAL_COAT`).
- `lw03` (`E01-06`): Trade Evolution Negative Gates — `HAUNTER + EVERSTONE` stays `HAUNTER`;
                     pre-National-Dex `ONIX + METAL_COAT` enters `EvolutionScene`, stops at `dex_locked`
                     (`"… Huh?"`), stays `ONIX`, and retains `METAL_COAT`.
- `lw04` (`E01-07`): Cable Handshake Negative Gates — mismatched service (`Trade` vs `SingleBattle` ->
                     `LINKUP_DIFF_SELECTIONS`) & 2P selecting `MULTI BATTLE` (`LINKUP_WRONG_NUM_PLAYERS`).
- `lw05` (`E01-07`): Wired 2P `SINGLE BATTLE` (`BattleColosseum_2P`) — Bag item blocked (`"Items can't
                     be used here."`), lockstep PvP KO, `0 EXP` & `¥0` delta, full HP/PP restore on exit,
                     and `GAME_STAT_LINK_BATTLE_WINS` / `LOSSES` increment.
- `lw06` (`E01-07`): Wired 2P `DOUBLE BATTLE` (`BattleColosseum_2P`) & 4-Instance `MULTI BATTLE`
                     (`BattleColosseum_4P`, `ChooseHalfPartyForBattle` 3-mon selection, Spots `0&2` vs
                     `1&3`, full 4-mon party restored on exit).
- `lw07` (`E01-08`): Wireless 2P `POKéMON JUMP` — Leader `<2` under-quorum blocked (`SE_BOO`), 2P
                     synchronized session reaching `>= 200` jumps (`LEPPA_BERRY` reward), &
                     `ShowPokemonJumpRecords` sign at `(1, 1)`.
- `lw08` (`E01-08`): Wireless 3P `DODRIO BERRY-PICKING` — 2P `<3` under-quorum blocked, 3P session
                     reaching `>= 200` berries (`SITRUS_BERRY` reward), `ShowDodrioBerryPickingRecords`
                     sign at `(0, 1)`, & 4th Gold Trainer Card Star (`trainer_card_stars == 4`).
- `lw09` (`E02-01`): Wireless 2P `BERRY CRUSH` — pre-start `B` exit consumes 0 berries & adds 0 powder;
                     full 2P crush consumes 1 berry each, awards `berry_powder` + `berry_speeds[0]`,
                     shows `ShowBerryCrushRankings`, & exchanges `1000` powder for `PROTEIN` in Cerulean.
- `lw10` (`E02-01`): Wireless 2P `UNION ROOM` — 2 instances enter `UnionRoom`, spawn live partner avatar
                     `LOCALID_UNION_ROOM_PLAYER_1`, exchange greeting & Gold Trainer Card, and exit cleanly.

Usage:
    python3 firered/scripts/link_wireless_multiplayer_regression.py
    python3 firered/scripts/link_wireless_multiplayer_regression.py --only lw01,lw08 [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, require  # noqa: E402
from pc_storage_regression import _field_ack_ready, _record_field_text  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return wrap


def _norm(seen: list[str]) -> str:
    return " ".join(" ".join(seen).replace("\u2019", "'").split())


def _record_all_text(st: dict, seen: list[str]):
    _record_field_text(st, seen)
    for line in (st.get("dtext") or []):
        if line and (not seen or seen[-1] != line):
            seen.append(line)


def _spawn_peer(
    work: Path,
    hub: Path,
    slot: int,
    sb: SaveBuilder,
    *,
    wireless_adapter: bool = False,
) -> tuple[Game, Path]:
    pdir = work / f"peer_{slot}"
    pdir.mkdir(parents=True, exist_ok=True)
    sav = pdir / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=pdir, automatic_repels=True)
    g.wait("control_ready", 400)
    g.cmd(
        cmd="configure_link",
        hub_dir=str(hub.resolve()),
        wireless_adapter=wireless_adapter,
        player_slot=slot,
    )
    return g, sav


def _close_peers(peers: list[Game], work: Path, cid: str | None = None):
    try:
        for i, g in enumerate(peers):
            if g is None:
                continue
            try:
                if i == 0 and cid and ARTIFACTS_DIR is not None:
                    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                    g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            except Exception:
                pass
            run_dir = getattr(g, "run_dir", None)
            prev_dirs = list(getattr(g, "previous_run_dirs", []) or [])
            try:
                g.close()
            finally:
                for d in prev_dirs:
                    shutil.rmtree(d, ignore_errors=True)
                if run_dir:
                    shutil.rmtree(run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _select_mchoice(g: Game, ans: int | str | bool):
    g.step(18)  # Native 16-frame multichoice input delay (`sDelay`)
    for _ in range(45):
        mc = g.st().get("mchoice")
        if mc is None:
            return
        items = list(mc.get("items") or [])
        if ans in ("b", "B"):
            g.tap("b", gap=3)
        else:
            if isinstance(ans, bool):
                idx = 0 if ans else 1
            elif isinstance(ans, str):
                idx = next(i for i, lbl in enumerate(items) if ans.upper() in lbl.upper())
            else:
                idx = int(ans)
            cur = int(mc["cursor"])
            if cur != idx:
                g.tap("down" if cur < idx else "up", gap=2)
            else:
                g.tap("a", gap=3)


def _drive_to_handshake(
    g: Game,
    stand_x: int,
    stand_y: int,
    choices: list[int | str | bool],
    *,
    seen: list[str] | None = None,
) -> dict:
    """Talk to an attendant at `(stand_x, stand_y)` facing `up`, answer `choices` + Save `YES`,
    and stop as soon as `st["link"]["handshake"]` becomes active."""
    if (g.st()["x"], g.st()["y"]) != (stand_x, stand_y):
        g.nav_to(stand_x, stand_y)
    g.face("up")
    g.tap("a", gap=2)
    queue = list(choices)
    log = seen if seen is not None else []
    for _ in range(900):
        st = g.st()
        _record_all_text(st, log)
        lk = st.get("link") or {}
        if lk.get("handshake") is not None and st.get("mode") != "wireless_party_pick":
            return lk["handshake"]

        if st.get("mode") == "wireless_party_pick":
            slot_pick = int(queue.pop(0)) if queue else 0
            for _ in range(30):
                st_p = g.st()
                if st_p.get("mode") != "wireless_party_pick":
                    break
                cur = int(((st_p.get("link") or {}).get("screen") or {}).get("cursor", 0))
                if cur != slot_pick:
                    g.tap("down" if cur < slot_pick else "up", gap=2)
                else:
                    g.tap("a", gap=3)
            continue

        mc = st.get("mchoice")
        if mc is not None:
            ans = queue.pop(0) if queue else True
            _select_mchoice(g, ans)
            continue

        inter = st.get("field_interaction") or {}
        dlg = inter.get("dialogue") or {}
        yn = inter.get("yes_no") or dlg.get("yes_no")
        if (yn and yn.get("input_ready")) or st.get("dchoice_live"):
            ans = queue.pop(0) if queue else True
            want_yes = bool(ans) and ans not in ("b", "B", "NO", "no")
            for _ in range(30):
                st_yn = g.st()
                inter_yn = st_yn.get("field_interaction") or {}
                dlg_yn = inter_yn.get("dialogue") or {}
                yn_cur = inter_yn.get("yes_no") or dlg_yn.get("yes_no")
                if not ((yn_cur and yn_cur.get("input_ready")) or st_yn.get("dchoice_live")):
                    break
                g.tap("a" if want_yes else "b", gap=3)
            continue

        if _field_ack_ready(st) or st.get("mode") == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(4)
    raise AssertionError(f"Did not reach link handshake: state={g.st()} log={log}")


def _complete_cable_entry(peers: list[Game], target_map: str) -> list[str]:
    """From active `CableTrade` / `CableBattle` handshake on all `peers`, confirm on `peers[0]`
    and drive all peers until they either enter `target_map` OR return to Center 2F overworld."""
    for g in peers:
        for _ in range(20):
            hs = (g.st().get("link") or {}).get("handshake") or {}
            if hs.get("prompted_ready"):
                break
            g.step(3)
    # Master (`peers[0]`) confirms with `A`!
    peers[0].tap("a", gap=4)
    logs: list[list[str]] = [[] for _ in peers]
    for _ in range(600):
        all_done = True
        for idx, g in enumerate(peers):
            st = g.st()
            _record_all_text(st, logs[idx])
            in_target = (
                st.get("map") == target_map
                and st.get("mode") == "overworld"
                and not st.get("script")
                and not st.get("locked")
                and not st.get("warp")
            )
            aborted = (
                (st.get("link") or {}).get("handshake") is None
                and st.get("map") == "ViridianCity_PokemonCenter_2F"
                and st.get("mode") == "overworld"
                and not st.get("script")
                and not st.get("locked")
                and not st.get("warp")
            )
            if in_target or aborted:
                continue
            all_done = False
            if _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(4)
        if all_done:
            return [_norm(x) for x in logs]
    raise AssertionError(f"Cable entry/abort did not settle: {[g.st().get('map') for g in peers]}")


def _complete_wireless_entry(leader: Game, joiners: list[Game], expected_mode: str):
    """Confirm wireless group on `leader` once `joiners` are in `WirelessJoin`, then step all
    instances through door entry into `expected_mode`."""
    all_peers = [leader, *joiners]
    for g in all_peers:
        for _ in range(20):
            hs = (g.st().get("link") or {}).get("handshake") or {}
            if hs.get("prompted_ready"):
                break
            g.step(3)
    leader.tap("a", gap=4)
    for _ in range(700):
        if all(g.st().get("mode") == expected_mode for g in all_peers):
            return
        for g in all_peers:
            st = g.st()
            if st.get("mode") == expected_mode:
                continue
            if _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(5)
    raise AssertionError(f"Wireless entry did not reach mode={expected_mode!r}: {[g.st().get('mode') for g in all_peers]}")


def _step_onto_trigger(
    g: Game,
    tx: int,
    ty: int,
    *,
    avoid_triggers: set[tuple[int, int]] = frozenset(),
):
    """Walk up to the neighbor of blocking coord/warp tile `(tx, ty)` via `nav_to`, then step onto
    `(tx, ty)` directly without `nav_to`'s post-step `interact()` spin."""
    st = g.st()
    cur = (int(st["x"]), int(st["y"]))
    if cur == (tx, ty):
        return
    other = set(avoid_triggers) - {(tx, ty)}
    grid = g.grid()
    npc_tiles = {(n["x"], n["y"]) for n in g.d.npcs()}
    path = g.bfs(grid, cur, (tx, ty), True, blocked=other | npc_tiles)
    if len(path) >= 2:
        px, py = path[-2]
        g.nav_to(px, py, extra_blocked=other)
    st_now = g.st()
    px, py = int(st_now["x"]), int(st_now["y"])
    dx, dy = tx - px, ty - py
    btn = {(0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right"}[(dx, dy)]
    for _ in range(8):
        if (int(g.st()["x"]), int(g.st()["y"])) == (tx, ty):
            break
        g.d.drive([btn], frames=16)


def _exit_cable_room(
    peers: list[Game],
    warp_x: int,
    warp_y: int = 8,
    *,
    avoid_triggers: set[tuple[int, int]] = frozenset(),
):
    """Walk `peers[0]` onto south warp `(warp_x, warp_y)`, confirm `TradeCenter_ConfirmLeaveRoom` (`YES`),
    and step all peers back to `ViridianCity_PokemonCenter_2F` overworld."""
    g0 = peers[0]
    _step_onto_trigger(g0, warp_x, warp_y, avoid_triggers=avoid_triggers)
    g0.face("down")
    g0.tap("down", gap=4)
    for _ in range(700):
        if all(
            g.st().get("map") == "ViridianCity_PokemonCenter_2F"
            and g.st().get("mode") == "overworld"
            and not g.st().get("script")
            and not g.st().get("locked")
            and not g.st().get("warp")
            for g in peers
        ):
            return
        for g in peers:
            st = g.st()
            if (
                st.get("map") == "ViridianCity_PokemonCenter_2F"
                and st.get("mode") == "overworld"
                and not st.get("script")
                and not st.get("locked")
                and not st.get("warp")
            ):
                continue
            inter = st.get("field_interaction") or {}
            dlg = inter.get("dialogue") or {}
            yn = inter.get("yes_no") or dlg.get("yes_no")
            mc = st.get("mchoice")
            if mc is not None:
                _select_mchoice(g, True)
            elif (yn and yn.get("input_ready")) or st.get("dchoice_live"):
                g.tap("a", gap=3)
            elif st.get("map") in ("TradeCenter", "BattleColosseum_2P", "BattleColosseum_4P") and not st.get("script") and not st.get("warp") and g is g0:
                g.tap("down", gap=3)
            elif _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(4)
    raise AssertionError(f"Cable room exit did not finish: {[(g.st().get('map'), g.st().get('mode'), g.st().get('script')) for g in peers]}")


def _seat_trade_room(g0: Game, g1: Game):
    triggers = {(4, 5), (7, 5)}
    _step_onto_trigger(g0, 4, 5, avoid_triggers=triggers)
    _step_onto_trigger(g1, 7, 5, avoid_triggers=triggers)
    for _ in range(200):
        if g0.st().get("mode") == "link_trade_room" and g1.st().get("mode") == "link_trade_room":
            return
        g0.step(4)
        g1.step(4)
    raise AssertionError(f"Peers did not enter link_trade_room: {g0.st().get('mode')}, {g1.st().get('mode')}")


def _offer_slot_zero(g: Game):
    for _ in range(40):
        scr = ((g.st().get("link") or {}).get("screen") or {})
        stage = str(scr.get("stage") or "")
        if "WaitingPartnerPick" in stage or "ConfirmTrade" in stage:
            return
        if stage == "Browse":
            cur = int(scr.get("cursor", 0))
            if cur != 0:
                g.tap("up" if cur < 6 else "left", gap=2)
            else:
                g.tap("a", gap=2)
        elif stage == "ActionMenu":
            if int(scr.get("action_cursor", 0)) != 1:
                g.tap("right", gap=2)
            else:
                g.tap("a", gap=2)
        else:
            g.step(2)
    raise AssertionError(f"Did not reach WaitingPartnerPick/ConfirmTrade: {g.st().get('link')}")


def _drive_trade_and_evo_to_browse(g0: Game, g1: Game, *, expect_epoch: int) -> tuple[bool, bool]:
    """Step both instances through `TradeScene` (and optional `EvolutionScene` WITHOUT pressing `B`!)
    until both return to `link_trade_room` `Browse` at `trade_epoch >= expect_epoch`."""
    saw_evo_0 = False
    saw_evo_1 = False
    for _ in range(1600):
        s0 = g0.st()
        s1 = g1.st()
        if s0.get("evo") is not None or s0.get("mode") == "evolution":
            saw_evo_0 = True
        if s1.get("evo") is not None or s1.get("mode") == "evolution":
            saw_evo_1 = True
        sc0 = ((s0.get("link") or {}).get("screen") or {})
        sc1 = ((s1.get("link") or {}).get("screen") or {})
        done0 = s0.get("mode") == "link_trade_room" and sc0.get("stage") == "Browse" and int(sc0.get("trade_epoch", 0)) >= expect_epoch
        done1 = s1.get("mode") == "link_trade_room" and sc1.get("stage") == "Browse" and int(sc1.get("trade_epoch", 0)) >= expect_epoch
        if done0 and done1:
            return saw_evo_0, saw_evo_1
        for g, st, done in ((g0, s0, done0), (g1, s1, done1)):
            if done:
                g.step(2)
                continue
            # Never tap `B` during EvolutionScene! `A` never cancels evolution and advances both congrats & `EVO_CANCEL_TEXT` (`……?`).
            g.tap("a", gap=5)
    raise AssertionError(f"Trade/evolution did not return to Browse: g0={g0.st().get('mode')}/{g0.st().get('evo')} g1={g1.st().get('mode')}/{g1.st().get('evo')}")


# ── Cases lw01 .. lw10 ──────────────────────────────────────────────────────

@case("lw01-wired-2p-trade-center-cancel-swap-stats-and-cold-continue",
      "Wired 2P TradeCenter (E01-06): cancel trade check, PIKACHU <-> EEVEE swap, OT/ID/trades, & cold CONTINUE")
def lw01_wired_trade_center():
    work = new_run_dir("frlg-lw01-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("BULBASAUR", 10, moves=["TACKLE"])
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("EEVEE", 25, moves=["QUICK_ATTACK"])
    sb1.party_add("SQUIRTLE", 10, moves=["TACKLE"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)

    g0, sav0 = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
    g1, _ = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        # 1. Cancel check: both offer slot 0, then `g0` taps `B` while `g1` taps `A` on `ConfirmTrade`!
        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            s0 = ((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")
            s1 = ((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")
            if "ConfirmTrade" in str(s0) and "ConfirmTrade" in str(s1):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("b", gap=3)
        g1.tap("a", gap=3)
        for _ in range(40):
            sc0 = ((g0.st().get("link") or {}).get("screen") or {})
            sc1 = ((g1.st().get("link") or {}).get("screen") or {})
            if sc0.get("stage") == "Browse" and sc1.get("stage") == "Browse":
                break
            g0.step(2)
            g1.step(2)
        require("canceled" in str(((g0.st().get("link") or {}).get("screen") or {}).get("notice") or "").lower(),
                f"expected canceled trade notice: {g0.st().get('link')}")
        require(g0.st()["party"][0]["sp"] == "PIKACHU" and g1.st()["party"][0]["sp"] == "EEVEE" and g0.st()["pokemon_trades"] == 0,
                "canceled trade must keep both parties and pokemon_trades unchanged")

        # 2. Execute real trade: `PIKACHU <-> EEVEE`!
        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            s0 = ((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")
            s1 = ((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")
            if "ConfirmTrade" in str(s0) and "ConfirmTrade" in str(s1):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=2)

        ot0 = g0.st()["party_ot"][0]
        ot1 = g1.st()["party_ot"][0]
        require(ot0["sp"] == "EEVEE" and ot0["ot_name"] == "BLUE" and ot0["ot_id"] == 22220002 and ot0["traded"] is True,
                f"g0 must hold BLUE's traded EEVEE: {ot0}")
        require(ot1["sp"] == "PIKACHU" and ot1["ot_name"] == "RED" and ot1["ot_id"] == 11110001 and ot1["traded"] is True,
                f"g1 must hold RED's traded PIKACHU: {ot1}")
        require(g0.st()["pokemon_trades"] == 1 and g1.st()["pokemon_trades"] == 1,
                f"GAME_STAT_POKEMON_TRADES must be 1 on both peers: {g0.st()['pokemon_trades']}, {g1.st()['pokemon_trades']}")

        # 3. Exit `TradeRoom` (`B` -> `A`) & exit `TradeCenter` via `(5, 8)`!
        g0.tap("b", gap=3)
        g0.tap("a", gap=4)
        for _ in range(60):
            if g0.st().get("mode") == "overworld" and g1.st().get("mode") == "overworld":
                break
            g0.step(3)
            g1.step(3)
        _exit_cable_room(peers, 5, 8, avoid_triggers={(4, 5), (7, 5)})

        # 4. Cold `CONTINUE` reload on `sav0`!
        g0.close()
        peers[0] = None  # type: ignore[assignment]
        g0_reload = Game(save_path=sav0, cwd=work / "peer_0", automatic_repels=True)
        peers[0] = g0_reload
        g0_reload.wait("control_ready", 400)
        require(g0_reload.st()["party_ot"][0]["sp"] == "EEVEE" and g0_reload.st()["party_ot"][0]["traded"] is True and g0_reload.st()["pokemon_trades"] == 1,
                f"Link trade auto-save must persist across cold reload: {g0_reload.st()['party_ot'][0]}")
    finally:
        _close_peers(peers, work, "lw01")


@case("lw02-trade-evolutions-kadabra-alakazam-and-scyther-metal-coat-scizor",
      "Trade Evolutions (E01-06): KADABRA -> ALAKAZAM & SCYTHER + METAL_COAT -> SCIZOR (consumes item)")
def lw02_trade_evolutions():
    work = new_run_dir("frlg-lw02-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001).postgame(team=[])
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("KADABRA", 30, moves=["CONFUSION"])
    sb0.party_add("CHARMANDER", 10, moves=["SCRATCH"])

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002).postgame(team=[])
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("SCYTHER", 30, held_item="METAL_COAT", moves=["SLASH"])
    sb1.party_add("SQUIRTLE", 10, moves=["TACKLE"])

    g0, _ = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
    g1, _ = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        evo0, evo1 = _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        require(evo0 and evo1, f"both peers must run EvolutionScene: evo0={evo0} evo1={evo1}")
        p0 = g0.st()["party"][0]
        p1 = g1.st()["party"][0]
        require(p0["sp"] == "SCIZOR" and p0["item"] is None,
                f"SCYTHER + METAL_COAT with National Dex must evolve into SCIZOR and consume METAL_COAT: {p0}")
        require(p1["sp"] == "ALAKAZAM",
                f"KADABRA must evolve into ALAKAZAM on trade: {p1}")
    finally:
        _close_peers(peers, work, "lw02")


@case("lw03-trade-evolution-gates-everstone-block-and-pre-national-dex-item-kept",
      "Trade Evolution Gates (E01-06): HAUNTER + EVERSTONE blocked & pre-National-Dex ONIX + METAL_COAT stops & keeps item")
def lw03_trade_evolution_negative_gates():
    work = new_run_dir("frlg-lw03-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("HAUNTER", 30, held_item="EVERSTONE", moves=["LICK"])
    sb0.party_add("PIDGEY", 10, moves=["TACKLE"])
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("ONIX", 30, held_item="METAL_COAT", moves=["TACKLE"])
    sb1.party_add("RATTATA", 10, moves=["TACKLE"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)

    g0, _ = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
    g1, _ = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["TRADE CENTER", True, True])
        _complete_cable_entry(peers, "TradeCenter")
        _seat_trade_room(g0, g1)

        _offer_slot_zero(g0)
        _offer_slot_zero(g1)
        for _ in range(30):
            if "ConfirmTrade" in str(((g0.st().get("link") or {}).get("screen") or {}).get("stage", "")) and "ConfirmTrade" in str(((g1.st().get("link") or {}).get("screen") or {}).get("stage", "")):
                break
            g0.step(2)
            g1.step(2)
        g0.tap("a", gap=3)
        g1.tap("a", gap=3)
        evo0, evo1 = _drive_trade_and_evo_to_browse(g0, g1, expect_epoch=1)

        p0 = g0.st()["party"][0]
        p1 = g1.st()["party"][0]
        require(evo0 is True and p0["sp"] == "ONIX" and p0["item"] == "METAL_COAT",
                f"pre-National-Dex ONIX + METAL_COAT must enter EvolutionScene, stop at dex_locked, stay ONIX, & retain METAL_COAT: evo0={evo0} p0={p0}")
        require(evo1 is False and p1["sp"] == "HAUNTER" and p1["item"] == "EVERSTONE",
                f"HAUNTER + EVERSTONE must suppress trade evolution completely: evo1={evo1} p1={p1}")
    finally:
        _close_peers(peers, work, "lw03")


@case("lw04-cable-handshake-mismatch-and-wrong-player-count-aborts",
      "Cable Handshake Negative Gates (E01-07): LINKUP_DIFF_SELECTIONS & 2P MULTI BATTLE LINKUP_WRONG_NUM_PLAYERS")
def lw04_cable_handshake_negative_gates():
    work = new_run_dir("frlg-lw04-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("EEVEE", 25, moves=["TACKLE"])
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb1.party_add("BLASTOISE", 50, moves=["SURF"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)

    g0, _ = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
    g1, _ = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        # 1. Mismatched selection: `g0` picks `TRADE CENTER`, `g1` picks `COLOSSEUM -> SINGLE BATTLE`!
        _drive_to_handshake(g0, 10, 4, ["TRADE CENTER", True, True])
        _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
        logs_diff = _complete_cable_entry(peers, "TradeCenter")
        require(all("different selections" in lg.lower() for lg in logs_diff),
                f"Mismatched Trade vs Battle must abort with LINKUP_DIFF_SELECTIONS: {logs_diff}")

        # 2. Wrong player count: only 2 players selecting `COLOSSEUM -> MULTI BATTLE`!
        _drive_to_handshake(g0, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        logs_cnt = _complete_cable_entry(peers, "BattleColosseum_4P")
        require(all("four players" in lg.lower() for lg in logs_cnt),
                f"2P selecting MULTI BATTLE must abort with NeedFourPlayers: {logs_cnt}")
    finally:
        _close_peers(peers, work, "lw04")


def _drive_colosseum_battle_to_finish(peers: list[Game], *, check_bag_block_on_first: bool = False):
    checked_bag = False
    for _ in range(900):
        if all(g.st().get("mode") == "overworld" for g in peers):
            return
        for idx, g in enumerate(peers):
            st = g.st()
            if st.get("mode") != "link_battle":
                g.step(2)
                continue
            scr = ((st.get("link") or {}).get("screen") or {})
            stage = str(scr.get("stage") or "")
            if idx == 0 and check_bag_block_on_first and not checked_bag and stage.startswith("RootMenu"):
                g.tap("right", gap=2)
                g.tap("a", gap=3)
                scr_bag = ((g.st().get("link") or {}).get("screen") or {})
                require("items can't be used" in str(scr_bag.get("banner") or "").lower(),
                        f"Link battle BAG must block items: {scr_bag}")
                g.tap("left", gap=2)
                checked_bag = True
                continue
            if stage.startswith("RootMenu") or stage.startswith("FightMenu"):
                g.tap("a", gap=2)
            elif stage.startswith("AnimatingTurn") or stage.startswith("Finished"):
                g.tap("a", gap=2)
            else:
                g.step(3)
    raise AssertionError(f"Colosseum battle did not finish: {[g.st().get('link') for g in peers]}")


@case("lw05-wired-2p-single-colosseum-bag-block-zero-exp-party-restore-and-stats",
      "Wired 2P SINGLE BATTLE (E01-07): Bag blocked, lockstep PvP KO, 0 EXP / ¥0 delta, party restore, & win/loss stats")
def lw05_wired_single_colosseum():
    work = new_run_dir("frlg-lw05-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb0.money(5432)
    sb0.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("ZAPDOS", 85, moves=["THUNDERBOLT"])
    sb0.party_add("LAPRAS", 60, moves=["SURF"])
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)

    sb1 = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb1.money(6789)
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("MAGIKARP", 5, moves=["SPLASH"])
    sb1.party_add("PIDGEY", 5, moves=["TACKLE"])
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)

    g0, sav0 = _spawn_peer(work, hub, 0, sb0, wireless_adapter=False)
    g1, sav1 = _spawn_peer(work, hub, 1, sb1, wireless_adapter=False)
    peers = [g0, g1]
    try:
        exp0_before = [m["exp"] for m in g0.st()["party_ot"]]
        _drive_to_handshake(g0, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
        _drive_to_handshake(g1, 10, 4, ["COLOSSEUM", "SINGLE", True, True])
        _complete_cable_entry(peers, "BattleColosseum_2P")

        _step_onto_trigger(g0, 3, 5, avoid_triggers={(3, 5), (10, 5)})
        _step_onto_trigger(g1, 10, 5, avoid_triggers={(3, 5), (10, 5)})
        for _ in range(150):
            if g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle":
                break
            g0.step(4)
            g1.step(4)
        require(g0.st().get("mode") == "link_battle" and g1.st().get("mode") == "link_battle",
                "both peers must enter link_battle on Spot0/Spot1")

        _drive_colosseum_battle_to_finish(peers, check_bag_block_on_first=True)

        # Verify 0 EXP, ¥0 delta, full HP/PP restored on loser (`g1`) & winner (`g0`), and Win/Loss stats!
        require([m["exp"] for m in g0.st()["party_ot"]] == exp0_before, "Link battle must award 0 EXP")
        require(g0.st()["money"] == 5432 and g1.st()["money"] == 6789, "Link battle must award/deduct ¥0 money")
        require(all(m["hp"] == m["max"] for m in g1.st()["party"]),
                f"Loser's fainted party must be restored to full HP on Colosseum battle end: {g1.st()['party']}")
        require(g0.st()["party"][0]["pp"] == [15],
                f"Winner's PP must be restored to pre-battle bank values: {g0.st()['party'][0]}")
        require(g0.st()["brag_stickers"]["link_battle_wins"] == 1,
                f"Winner must increment GAME_STAT_LINK_BATTLE_WINS: {g0.st()['brag_stickers']}")
        stats1 = dict(json.loads(sav1.read_text()).get("game_stats") or [])
        require(stats1.get("GAME_STAT_LINK_BATTLE_LOSSES") == 1,
                f"Loser must increment GAME_STAT_LINK_BATTLE_LOSSES in auto-save: {stats1}")

        _exit_cable_room(peers, 6, 8, avoid_triggers={(3, 5), (10, 5)})
    finally:
        _close_peers(peers, work, "lw05")


def _seat_4p_spot_with_half_party(peers: list[Game], spots: list[tuple[int, int]]):
    picked = [0 for _ in peers]
    all_spots = set(spots)
    for idx, (sx, sy) in enumerate(spots):
        _step_onto_trigger(peers[idx], sx, sy, avoid_triggers=all_spots)
    for _ in range(500):
        if all(g.st().get("mode") == "link_battle" for g in peers):
            return
        for idx, g in enumerate(peers):
            st = g.st()
            if st.get("mode") == "link_battle":
                g.step(2)
                continue
            pc_choose = st.get("party_choose_native") or {}
            if pc_choose.get("ready"):
                if picked[idx] < 3:
                    slot = int(pc_choose.get("slot", 0))
                    if pc_choose.get("actions"):
                        g.tap("a", gap=3)
                        picked[idx] += 1
                    elif slot == picked[idx]:
                        g.tap("a", gap=3)
                    else:
                        g.tap("right" if slot == 0 and picked[idx] > 0 else "down", gap=3)
                else:
                    if int(pc_choose.get("slot", 0)) != 6:
                        g.tap("start", gap=3)
                    else:
                        g.tap("a", gap=4)
                continue
            g.step(4)
    raise AssertionError(f"4P spots did not all enter link_battle: {[(g.st().get('mode'), g.st().get('link')) for g in peers]}")


@case("lw06-wired-2p-double-and-4p-multi-colosseum-battles",
      "Wired 2P DOUBLE BATTLE & 4-Instance MULTI BATTLE (E01-07): ChooseHalfPartyForBattle 3-mon pick & 4-mon restore")
def lw06_double_and_4p_multi_colosseum():
    # Part A: 2P DOUBLE BATTLE
    work2 = new_run_dir("frlg-lw06a-")
    hub2 = work2 / "hub"
    sb_a = SaveBuilder(player_name="RED", trainer_id=11110001)
    sb_a.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb_a.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb_a.party_add("ZAPDOS", 85, moves=["THUNDERBOLT"])
    sb_a.party_add("ARTICUNO", 85, moves=["ICE_BEAM"])
    sb_a.flag("FLAG_SYS_POKEDEX_GET", True)

    sb_b = SaveBuilder(player_name="BLUE", trainer_id=22220002)
    sb_b.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb_b.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb_b.party_add("CATERPIE", 5, moves=["TACKLE"])
    sb_b.party_add("WEEDLE", 5, moves=["POISON_STING"])
    sb_b.flag("FLAG_SYS_POKEDEX_GET", True)

    ga, _ = _spawn_peer(work2, hub2, 0, sb_a, wireless_adapter=False)
    gb, _ = _spawn_peer(work2, hub2, 1, sb_b, wireless_adapter=False)
    peers2 = [ga, gb]
    try:
        _drive_to_handshake(ga, 10, 4, ["COLOSSEUM", "DOUBLE", True, True])
        _drive_to_handshake(gb, 10, 4, ["COLOSSEUM", "DOUBLE", True, True])
        _complete_cable_entry(peers2, "BattleColosseum_2P")
        _step_onto_trigger(ga, 3, 5, avoid_triggers={(3, 5), (10, 5)})
        _step_onto_trigger(gb, 10, 5, avoid_triggers={(3, 5), (10, 5)})
        for _ in range(150):
            if ga.st().get("mode") == "link_battle" and gb.st().get("mode") == "link_battle":
                break
            ga.step(4)
            gb.step(4)
        require(((ga.st().get("link") or {}).get("screen") or {}).get("mode") == "Double2P",
                f"expected Double2P mode: {ga.st().get('link')}")
        _drive_colosseum_battle_to_finish(peers2)
        require(ga.st()["brag_stickers"]["link_battle_wins"] == 1, "Double2P winner must increment link_battle_wins")
    finally:
        _close_peers(peers2, work2)

    # Part B: 4-Instance MULTI BATTLE (`BattleColosseum_4P`)!
    work4 = new_run_dir("frlg-lw06b-")
    hub4 = work4 / "hub"
    peers4: list[Game] = []
    try:
        configs = [
            ("RED", 1001, [("ZAPDOS", 90, "THUNDERBOLT"), ("MOLTRES", 80, "FLAMETHROWER"), ("ARTICUNO", 80, "ICE_BEAM"), ("PIKACHU", 25, "QUICK_ATTACK")]),
            ("BLUE", 1002, [("MAGIKARP", 5, "SPLASH"), ("CATERPIE", 5, "TACKLE"), ("WEEDLE", 5, "POISON_STING"), ("RATTATA", 5, "TACKLE")]),
            ("LEAF", 1003, [("MEWTWO", 90, "PSYCHIC"), ("DRAGONITE", 80, "WING_ATTACK"), ("LAPRAS", 80, "SURF"), ("EEVEE", 25, "TACKLE")]),
            ("GARY", 1004, [("PIDGEY", 5, "TACKLE"), ("ZUBAT", 5, "LEECH_LIFE"), ("ODDISH", 5, "ABSORB"), ("MEOWTH", 5, "SCRATCH")]),
        ]
        for slot, (pname, tid, team) in enumerate(configs):
            sb = SaveBuilder(player_name=pname, trainer_id=tid)
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            for sp, lv, mv in team:
                sb.party_add(sp, lv, moves=[mv])
            sb.flag("FLAG_SYS_POKEDEX_GET", True)
            g, _ = _spawn_peer(work4, hub4, slot, sb, wireless_adapter=False)
            peers4.append(g)

        for g in peers4:
            _drive_to_handshake(g, 10, 4, ["COLOSSEUM", "MULTI", True, True])
        _complete_cable_entry(peers4, "BattleColosseum_4P")

        spots = [(3, 4), (10, 4), (3, 6), (10, 6)]
        _seat_4p_spot_with_half_party(peers4, spots)
        require(all(((g.st().get("link") or {}).get("screen") or {}).get("mode") == "Multi4P" for g in peers4),
                "all 4 instances must enter Multi4P Colosseum battle")

        _drive_colosseum_battle_to_finish(peers4)
        for idx, g in enumerate(peers4):
            require(len(g.st()["party"]) == 4 and all(m["hp"] == m["max"] for m in g.st()["party"]),
                    f"Peer {idx} must have full 4-mon party restored after 4P Multi Battle: {g.st()['party']}")
        _exit_cable_room(peers4, 5, 8, avoid_triggers=set(spots))
    finally:
        _close_peers(peers4, work4, "lw06")


@case("lw07-wireless-2p-pokemon-jump-quorum-200-streak-leppa-and-records",
      "Wireless 2P POKéMON JUMP (E01-08): <2 quorum block, >=200 jumps -> LEPPA_BERRY, & ShowPokemonJumpRecords")
def lw07_wireless_pokemon_jump():
    work = new_run_dir("frlg-lw07-")
    hub = work / "hub"
    peers: list[Game] = []
    sav0: Path | None = None
    try:
        for slot, (pname, sp) in enumerate((("RED", "PIKACHU"), ("LEAF", "EEVEE"))):
            sb = SaveBuilder(player_name=pname, trainer_id=3000 + slot).postgame(team=[])
            sb.position("TwoIsland", 10, 7)
            sb.flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER", True)
            sb.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4)
            sb.party_add(sp, 25, moves=["TACKLE"])
            g, sav = _spawn_peer(work, hub, slot, sb, wireless_adapter=True)
            if slot == 0:
                sav0 = sav
            g.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=6, y=4)
            g.step(20)
            g.wait("control_ready", 300)
            peers.append(g)

        g0, g1 = peers
        # 1. Leader (`g0`) enters `WirelessLead(4)` alone -> pressing `A` with `<2` players must block!
        _drive_to_handshake(g0, 6, 4, [0, 0, True, True, "LEADER"])
        g0.step(6)
        g0.tap("a", gap=4)
        require((g0.st().get("link") or {}).get("handshake") is not None and g0.st().get("mode") != "pokemon_jump",
                f"1P Leader must be blocked from starting Pokémon Jump (<2 players): {g0.st().get('link')}")

        # 2. Joiner (`g1`) enters `WirelessJoin(4)` -> Leader confirms -> both enter `pokemon_jump`!
        _drive_to_handshake(g1, 6, 4, [0, 0, True, True, "JOIN"])
        _complete_wireless_entry(g0, [g1], "pokemon_jump")

        # 3. Drive synchronized jumps to `>= 205` (`>= 200` threshold awards `LEPPA_BERRY`!)
        # Offset by 10 frames (`rope_phase == 50`) so each 20-frame `tap("a", gap=19)` lands at
        # `rope_phase == 55` (`jump_air_frames == 5 > 0` at `rope_phase == 95`, `0` before next tap)!
        g0.step(10)
        g1.step(10)
        for i in range(215):
            if i % 25 == 0 and int(((g0.st().get("link") or {}).get("screen") or {}).get("jumps_in_row", 0)) >= 205:
                break
            g0.tap("a", gap=19)
            if i % 10 == 0:
                g1.tap("a", gap=19)
        sc_final = ((g0.st().get("link") or {}).get("screen") or {})
        require(int(sc_final.get("jumps_in_row", 0)) >= 200, f"expected >=200 jumps, got {sc_final}")

        # Finish with `B` on `g0`, let `g1` observe `minigame_done`, then press `A` on both!
        g0.tap("b", gap=4)
        g1.step(6)
        g0.tap("a", gap=4)
        g1.tap("a", gap=4)
        for _ in range(200):
            if all(
                g.st().get("map") == "TwoIsland_JoyfulGameCorner"
                and g.st().get("mode") == "overworld"
                and not g.st().get("script")
                and not g.st().get("locked")
                for g in peers
            ):
                break
            for g in peers:
                if g.st().get("mode") == "pokemon_jump":
                    g.tap("a", gap=3)
                else:
                    g.step(4)

        require(g0.bag_count("LEPPA_BERRY") >= 1, f">=200 jumps must award LEPPA_BERRY: {g0.st()['bag']}")
        assert sav0 is not None
        saved0 = json.loads(sav0.read_text())
        require(int(saved0.get("pokemon_jump_best", 0)) >= 200,
                f"pokemon_jump_best must be >=200 in auto-save: {saved0.get('pokemon_jump_best')}")

        # 4. Read `ShowPokemonJumpRecords` sign at `(1, 1)`!
        g0.nav_to(1, 2)
        g0.face("up")
        g0.tap("a", gap=4)
        saw_board = False
        for _ in range(60):
            if ((g0.st().get("field_interaction") or {}).get("overlay")) == "pokemon_jump_records":
                saw_board = True
                break
            g0.step(2)
        require(saw_board, f"expected pokemon_jump_records overlay: {g0.st().get('field_interaction')}")
    finally:
        _close_peers(peers, work, "lw07")


@case("lw08-wireless-3p-dodrio-berry-picking-quorum-200-sitrus-and-4th-gold-star",
      "Wireless 3P DODRIO BERRY-PICKING (E01-08): 2P <3 quorum block, >=200 berries -> SITRUS_BERRY, & 4th Gold Star")
def lw08_wireless_dodrio_and_fourth_star():
    work = new_run_dir("frlg-lw08-")
    hub = work / "hub"
    peers: list[Game] = []
    sav0: Path | None = None
    try:
        for slot, pname in enumerate(("RED", "BLUE", "LEAF")):
            sb = SaveBuilder(player_name=pname, trainer_id=4000 + slot).postgame(team=[])
            if slot == 0:
                sb.dex_national_complete()
                sb.data["game_stats"] = [
                    ["GAME_STAT_ENTERED_HOF", 1],
                    ["GAME_STAT_FIRST_HOF_PLAY_TIME", (10 << 16) | (20 << 8) | 30],
                ]
                sb.data["pokemon_jump_best"] = 225
                sb.data["berry_picking_best"] = 0
            sb.position("TwoIsland", 10, 7)
            sb.flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER", True)
            sb.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4)
            sb.party_add("DODRIO", 35, moves=["TRI_ATTACK"])
            g, sav = _spawn_peer(work, hub, slot, sb, wireless_adapter=True)
            if slot == 0:
                sav0 = sav
            g.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=6, y=4)
            g.step(20)
            g.wait("control_ready", 300)
            peers.append(g)

        g0, g1, g2 = peers
        require(g0.st()["trainer_card_stars"] == 3,
                f"Before Dodrio >=200, RED with HoF + 380 National Dex + Jump>=200 must have 3 stars: {g0.st()['trainer_card_stars']}")

        # 1. `g0` Leads + `g1` Joins (only 2 players!) -> `g0` pressing `A` must be BLOCKED (`min_players == 3`)!
        _drive_to_handshake(g0, 6, 4, [1, 0, True, True, "LEADER"])
        _drive_to_handshake(g1, 6, 4, [1, 0, True, True, "JOIN"])
        g0.step(6)
        g1.step(6)
        g0.tap("a", gap=4)
        require((g0.st().get("link") or {}).get("handshake") is not None and g0.st().get("mode") != "dodrio_berry_picking",
                f"2P group must be blocked from starting 3-5P Dodrio Berry-Picking: {g0.st().get('link')}")

        # 2. `g2` Joins (now 3 players!) -> `g0` confirms -> all 3 enter `dodrio_berry_picking`!
        _drive_to_handshake(g2, 6, 4, [1, 0, True, True, "JOIN"])
        _complete_wireless_entry(g0, [g1, g2], "dodrio_berry_picking")

        # 3. Catch `>= 205` berries! Block 0 catches initial `(1, 30, 0)` with `"up"`, then block `k` catches `lane = k % 3`!
        lane_btns = ["left", "up", "right"]
        g0.d.drive(["up"], frames=12)
        for k in range(1, 230):
            if int(((g0.st().get("link") or {}).get("screen") or {}).get("berries_picked", 0)) >= 205:
                break
            g0.d.drive([lane_btns[k % 3]], frames=12)
            if k % 25 == 0:
                g1.step(12)
                g2.step(12)

        picked = int(((g0.st().get("link") or {}).get("screen") or {}).get("berries_picked", 0))
        require(picked >= 200, f"expected >=200 berries picked, got {picked}")

        # Finish (`B` on `g0`, let `g1`/`g2` observe `minigame_done`, then `A` on all 3)!
        g0.tap("b", gap=4)
        g1.step(6)
        g2.step(6)
        g0.tap("a", gap=4)
        g1.tap("a", gap=4)
        g2.tap("a", gap=4)
        for _ in range(220):
            if all(
                g.st().get("map") == "TwoIsland_JoyfulGameCorner"
                and g.st().get("mode") == "overworld"
                and not g.st().get("script")
                and not g.st().get("locked")
                for g in peers
            ):
                break
            for g in peers:
                if g.st().get("mode") == "dodrio_berry_picking":
                    g.tap("a", gap=3)
                else:
                    g.step(4)

        require(g0.bag_count("SITRUS_BERRY") >= 1, f">=200 berries must award SITRUS_BERRY: {g0.st()['bag']}")
        require(g0.st()["trainer_card_stars"] == 4,
                f"Completing Jump>=200 + BerryPick>=200 alongside HoF + 380 National Dex must unlock 4th Gold Star: {g0.st()['trainer_card_stars']}")
        assert sav0 is not None
        saved0 = json.loads(sav0.read_text())
        require(int(saved0.get("berry_picking_best", 0)) >= 200,
                f"berry_picking_best must be >=200 in auto-save: {saved0.get('berry_picking_best')}")

        # 4. Read `ShowDodrioBerryPickingRecords` sign at `(0, 1)`!
        g0.nav_to(0, 2)
        g0.face("up")
        g0.tap("a", gap=4)
        saw_board = False
        for _ in range(60):
            if ((g0.st().get("field_interaction") or {}).get("overlay")) == "dodrio_berry_picking_records":
                saw_board = True
                break
            g0.step(2)
        require(saw_board, f"expected dodrio_berry_picking_records overlay: {g0.st().get('field_interaction')}")
    finally:
        _close_peers(peers, work, "lw08")


@case("lw09-wireless-2p-berry-crush-prestart-abort-powder-rankings-and-cerulean-exchange",
      "Wireless 2P BERRY CRUSH (E02-01): pre-start B abort keeps berry, full 2P crush -> powder/speed, rankings, & PROTEIN exchange")
def lw09_wireless_berry_crush():
    work = new_run_dir("frlg-lw09-")
    hub = work / "hub"
    peers: list[Game] = []
    sav0: Path | None = None
    try:
        for slot, pname in enumerate(("RED", "LEAF")):
            sb = SaveBuilder(player_name=pname, trainer_id=5000 + slot).postgame(team=[])
            sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
            sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
            sb.flag("FLAG_GOT_POWDER_JAR", True)
            sb.give_item("POWDER_JAR", 1)
            sb.give_item("ORAN_BERRY", 2)
            sb.data["berry_powder"] = 900
            sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
            sb.party_add("EEVEE", 25, moves=["TACKLE"])
            g, sav = _spawn_peer(work, hub, slot, sb, wireless_adapter=True)
            if slot == 0:
                sav0 = sav
            peers.append(g)

        g0, g1 = peers
        # 1. Pre-start `B` abort in `SelectBerry` must consume 0 berries and gain 0 powder!
        _drive_to_handshake(g0, 10, 4, ["BERRY CRUSH", True, True, True, "LEADER"])
        _drive_to_handshake(g1, 10, 4, ["BERRY CRUSH", True, True, True, "JOIN"])
        _complete_wireless_entry(g0, [g1], "berry_crush")
        g0.tap("b", gap=4)
        g1.tap("a", gap=4)  # Partner enters WaitingBerries, sees abort, and exits without consuming berry!
        for _ in range(200):
            if all(
                g.st().get("map") == "ViridianCity_PokemonCenter_2F"
                and g.st().get("mode") == "overworld"
                and not g.st().get("script")
                and not g.st().get("locked")
                for g in peers
            ):
                break
            g0.step(4)
            g1.step(4)
        require(g0.bag_count("ORAN_BERRY") == 2 and g1.bag_count("ORAN_BERRY") == 2,
                f"Pre-start Berry Crush abort must consume 0 berries: {g0.bag_count('ORAN_BERRY')}, {g1.bag_count('ORAN_BERRY')}")
        require(g0.st()["berry_powder"] == 900 and g1.st()["berry_powder"] == 900,
                f"Pre-start Berry Crush abort must add 0 powder: {g0.st()['berry_powder']}")

        # 2. Full 2P Berry Crush session!
        _drive_to_handshake(g0, 10, 4, ["BERRY CRUSH", True, True, True, "LEADER"])
        _drive_to_handshake(g1, 10, 4, ["BERRY CRUSH", True, True, True, "JOIN"])
        _complete_wireless_entry(g0, [g1], "berry_crush")

        # Both pick `ORAN_BERRY` (`A`), mash `A` through `Crushing`, and dismiss `Results`!
        g0.tap("a", gap=2)
        g1.tap("a", gap=2)
        for _ in range(80):
            if g0.st().get("mode") != "berry_crush" and g1.st().get("mode") != "berry_crush":
                break
            if g0.st().get("mode") == "berry_crush":
                g0.tap("a", gap=1)
            if g1.st().get("mode") == "berry_crush":
                g1.tap("a", gap=1)
        for _ in range(200):
            if all(
                g.st().get("map") == "ViridianCity_PokemonCenter_2F"
                and g.st().get("mode") == "overworld"
                and not g.st().get("script")
                and not g.st().get("locked")
                for g in peers
            ):
                break
            g0.step(4)
            g1.step(4)

        powder_after = int(g0.st()["berry_powder"])
        require(g0.bag_count("ORAN_BERRY") == 1 and g1.bag_count("ORAN_BERRY") == 1,
                f"Completed Berry Crush must consume 1 ORAN_BERRY each: {g0.bag_count('ORAN_BERRY')}, {g1.bag_count('ORAN_BERRY')}")
        require(powder_after >= 1000, f"Berry Crush must increase berry_powder from 900 to >=1000: {powder_after}")
        assert sav0 is not None
        speeds = json.loads(sav0.read_text()).get("berry_pressing_speeds") or [0, 0, 0, 0]
        require(int(speeds[0]) > 0, f"2P Berry Crush must record 2P pressing speed in slot 0: {speeds}")

        # 3. Warp `g0` to `CeruleanCity_House5`: inspect Rankings sign `(3, 1)` & exchange `1000` powder for `PROTEIN` at `(7, 5)`!
        g0.cmd(cmd="warp", map="CeruleanCity_House5", x=3, y=2)
        g0.step(20)
        g0.wait("control_ready", 300)
        g0.face("up")
        g0.tap("a", gap=4)
        for _ in range(60):
            if g0.st().get("mode") == "berry":
                break
            g0.tap("a", gap=3)
        require(g0.st().get("mode") == "berry", f"expected Berry Crush rankings screen (mode='berry'), got {g0.st()['mode']}")
        for _ in range(60):
            if g0.st().get("mode") == "overworld" and not g0.st().get("locked"):
                break
            g0.tap("b", gap=4)

        g0.nav_to(7, 5)
        g0.face("up")
        g0.tap("a", gap=3)
        for _ in range(180):
            if ((g0.st().get("field_interaction") or {}).get("overlay")) == "list_menu":
                break
            g0.tap("a", gap=3)
        for _ in range(4):
            g0.tap("down", gap=3)
        g0.tap("a", gap=4)  # Row 4 = PROTEIN (1000 powder)
        # Answer YES to exchange, then NO to "trade more?"
        answered = [True, False]
        for _ in range(250):
            st = g0.st()
            if st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not answered:
                break
            inter = st.get("field_interaction") or {}
            dlg = inter.get("dialogue") or {}
            yn = inter.get("yes_no") or dlg.get("yes_no")
            if (yn and yn.get("input_ready")) or st.get("dchoice_live"):
                want = answered.pop(0) if answered else False
                g0.tap("a" if want else "b", gap=4)
            else:
                g0.tap("a", gap=3)
        require(g0.bag_count("PROTEIN") == 1 and int(g0.st()["berry_powder"]) == powder_after - 1000,
                f"Berry Powder exchange must grant PROTEIN and deduct 1000 powder: bag={g0.bag_count('PROTEIN')} powder={g0.st()['berry_powder']}")
    finally:
        _close_peers(peers, work, "lw09")


@case("lw10-wireless-2p-union-room-live-avatar-greeting-gold-card-and-exit",
      "Wireless 2P UNION ROOM (E02-01): live LOCALID_UNION_ROOM_PLAYER_1 avatar, greeting & Gold Card, and clean exit")
def lw10_wireless_union_room():
    work = new_run_dir("frlg-lw10-")
    hub = work / "hub"
    sb0 = SaveBuilder(player_name="RED", trainer_id=6001)
    sb0.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb0.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb0.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb0.party_add("EEVEE", 25, moves=["TACKLE"])
    sb0.flag("FLAG_SYS_POKEDEX_GET", True)

    sb1 = SaveBuilder(player_name="LEAF", trainer_id=6002, player_female=True).postgame(team=[])
    sb1.dex_national_complete()
    sb1.data["game_stats"] = [
        ["GAME_STAT_ENTERED_HOF", 1],
        ["GAME_STAT_FIRST_HOF_PLAY_TIME", (8 << 16) | (15 << 8) | 0],
    ]
    sb1.data["pokemon_jump_best"] = 250
    sb1.data["berry_picking_best"] = 250
    sb1.data["easy_chat_profile"] = ["PIKACHU IS AWESOME!", "", "", ""]
    sb1.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("VENUSAUR", 60, moves=["SOLAR_BEAM"])
    sb1.party_add("CLEFAIRY", 35, moves=["METRONOME"])

    g0, _ = _spawn_peer(work, hub, 0, sb0, wireless_adapter=True)
    g1, _ = _spawn_peer(work, hub, 1, sb1, wireless_adapter=True)
    peers = [g0, g1]
    try:
        # Both enter `UnionRoom` via `UnionRoomAttendant` `(6, 4)` (`YES` -> `SAVE YES`)!
        for g in peers:
            g.face("up")
            g.tap("a", gap=2)
            queue: list[bool | str] = ["YES", True, True]
            for _ in range(700):
                st = g.st()
                if st.get("map") == "UnionRoom" and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not st.get("warp"):
                    break
                mc = st.get("mchoice")
                inter = st.get("field_interaction") or {}
                dlg = inter.get("dialogue") or {}
                yn = inter.get("yes_no") or dlg.get("yes_no")
                if mc is not None:
                    _select_mchoice(g, queue.pop(0) if queue else True)
                elif (yn and yn.get("input_ready")) or st.get("dchoice_live"):
                    ans = queue.pop(0) if queue else True
                    for _ in range(30):
                        st_yn = g.st()
                        inter_yn = st_yn.get("field_interaction") or {}
                        dlg_yn = inter_yn.get("dialogue") or {}
                        yn_cur = inter_yn.get("yes_no") or dlg_yn.get("yes_no")
                        if not ((yn_cur and yn_cur.get("input_ready")) or st_yn.get("dchoice_live")):
                            break
                        g.tap("a" if ans else "b", gap=3)
                elif _field_ack_ready(st) or st.get("mode") == "dialog":
                    g.tap("a", gap=2)
                else:
                    g.step(4)
            else:
                raise AssertionError(f"Peer did not enter UnionRoom: {g.st()}")

        # Step both so `tick_union_room` discovers each other and spawns `LOCALID_UNION_ROOM_PLAYER_1`!
        g0.step(12)
        g1.step(12)
        g0.step(12)
        lk0 = g0.st().get("link") or {}
        require(lk0.get("union_room_active") is True and int(lk0.get("union_peers_count", 0)) == 1,
                f"UnionRoom must discover 1 wireless peer: {lk0}")
        require("FLAG_HIDE_UNION_ROOM_PLAYER_1" not in g0.st()["flags"],
                "LOCALID_UNION_ROOM_PLAYER_1 must be unhidden when wireless partner is in UnionRoom")

        # Locate partner avatar NPC (starts at `(4, 6)` with wander range 1) and talk to her!
        npcs = g0.st().get("npcs") or []
        # Attendant is at `(3, 2)` (`x=48, y=32`); partner is near `(4, 6)` (`y >= 64`)!
        partner_npc = next(n for n in npcs if int(round(n["y"] / 16)) >= 5)
        nx, ny = int(round(partner_npc["x"] / 16)), int(round(partner_npc["y"] / 16))
        g0.nav_to(nx, ny + 1)
        # Re-read in case NPC wandered 1 tile while walking:
        for _ in range(8):
            npcs_now = g0.st().get("npcs") or []
            partner_npc = next(n for n in npcs_now if int(round(n["y"] / 16)) >= 5)
            nx, ny = int(round(partner_npc["x"] / 16)), int(round(partner_npc["y"] / 16))
            px, py = g0.st()["x"], g0.st()["y"]
            if abs(px - nx) + abs(py - ny) == 1:
                break
            g0.nav_to(nx, ny + 1)
        px, py = g0.st()["x"], g0.st()["y"]
        face_dir = "up" if ny < py else ("down" if ny > py else ("left" if nx < px else "right"))
        g0.face(face_dir)
        g0.tap("a", gap=3)

        seen_ur: list[str] = []
        for _ in range(120):
            st = g0.st()
            _record_all_text(st, seen_ur)
            hs = (st.get("link") or {}).get("handshake")
            if seen_ur and hs is None and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked"):
                break
            if hs is not None and int(hs.get("frames", 0)) >= 10:
                g0.tap("a", gap=3)
            else:
                g0.step(3)
        joined_ur = _norm(seen_ur)
        require("LEAF" in joined_ur and "PIKACHU IS AWESOME!" in joined_ur and "GOLD CARD" in joined_ur,
                f"Union Room talk must display partner LEAF's greeting and GOLD CARD: {joined_ur!r}")

        # Walk both peers to `(7, 10)` then step `"down"` onto standing warp `(7, 11)` -> returns to Center 2F!
        for g in peers:
            if (int(g.st()["x"]), int(g.st()["y"])) == (7, 11):
                g.d.drive(["up"], frames=16)
            g.nav_to(7, 10)
            g.d.drive(["down"], frames=16)
            for _ in range(350):
                st = g.st()
                if st.get("map") == "ViridianCity_PokemonCenter_2F" and st.get("mode") == "overworld" and not st.get("script") and not st.get("locked") and not st.get("warp"):
                    break
                if st.get("map") == "UnionRoom" and not st.get("warp"):
                    g.tap("down", gap=3)
                elif _field_ack_ready(st) or st.get("mode") == "dialog":
                    g.tap("a", gap=2)
                else:
                    g.step(4)
            else:
                raise AssertionError(f"UnionRoom exit did not return to Center 2F: {g.st()}")
    finally:
        _close_peers(peers, work, "lw10")


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    if artifacts is not None:
        ARTIFACTS_DIR = Path(artifacts)
    ensure_binary()
    selected = CASES
    if only:
        tokens = [t.strip() for t in only.split(",") if t.strip()]
        selected = [c for c in CASES if any(c[0] == t or c[0].startswith(t) for t in tokens)]
    passed = 0
    failed = 0
    for cid, desc, fn in selected:
        ct0 = time.time()
        try:
            fn()
            passed += 1
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}", flush=True)
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr, flush=True)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. lw01,lw08)")
    parser.add_argument("--artifacts", help="Directory to save end-of-case PNG screenshots")
    args = parser.parse_args(argv)
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}: {desc}")
        return 0
    if args.artifacts:
        ARTIFACTS_DIR = Path(args.artifacts)

    t0 = time.time()
    passed, failed = run_selected(only=args.only, artifacts=ARTIFACTS_DIR)
    total = passed + failed
    if total == 0:
        print(f"No cases matched --only={args.only!r}", file=sys.stderr)
        return 2
    print(f"\nSUMMARY: {passed}/{total} Link & Wireless multiplayer cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
