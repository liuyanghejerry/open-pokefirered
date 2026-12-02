#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Cable Club, Union Room & Joyful Game Corner Gates Suite (`cc01`–`cc10`).

Verifies all single-player Pokémon Center 2F (`Teala`, `WirelessClubAttendant`, `UnionRoomAttendant`,
`DirectCornerAttendant`) and `TwoIsland_JoyfulGameCorner` (`MinigameAttendant`, `InfoMan`) entry
gates, party filters, adapter checks, save prompts, and linkup cancellation against `pret/pokefirered`
(`data/scripts/cable_club.inc`, `src/link.c`, `src/pokemon_jump.c`):
- `cc01`: Pre-Pokédex (`!FLAG_SYS_POKEDEX_GET`) blocks all 3 Pokémon Center 2F attendants
          (`WirelessClubUndergoingAdjustments`).
- `cc02`: First-time Center 2F entry with Pokédex (`VAR_MAP_SCENE_POKEMON_CENTER_TEALA == 1 -> 2`)
          runs Teala's guided approach & wireless explanation cutscene automatically.
- `cc03`: Bad Egg (`is_bad_egg = True`) in party is rejected by both `UnionRoomAttendant` and
          `DirectCornerAttendant` (`YouHaveAMonThatCantBeTaken`).
- `cc04`: Party `< 2` non-egg Pokémon rejected for `Trade Center` (`NeedTwoMonsToTrade`) and
          `Union Room` (`NeedTwoMonsForUnionRoom`, even when carrying 1 mon + 1 Egg).
- `cc05`: Party Pokémon holding custom `ENIGMA_BERRY` (`"NUTPEA"`) rejected with `{STR_VAR_1}`
          berry name (`CantTradeEnigmaBerry` & `NoEnigmaBerryInUnionRoom`).
- `cc06`: Colosseum `DOUBLE BATTLE` rejected when `< 2` usable non-egg Pokémon
          (`NeedTwoMonsForDoubleBattle`, e.g. 1 healthy + 1 fainted + 1 Egg), while `INFO` explains
          modes and loops back to `SelectBattleMode`.
- `cc07`: Wireless Adapter unplugged (`wireless_adapter = False`) vs plugged (`True`): unplugged
          `UnionRoomAttendant` refuses (`UnionRoomAdapterNotConnected`) while `DirectCornerAttendant`
          falls back to wired Cable Club (`TRADE CENTER / COLOSSEUM / CANCEL`).
- `cc08`: `TwoIsland_JoyfulGameCorner` Minigame Attendant: Wireless Adapter unplugged refusal,
          `POKéMON JUMP` 100-species filter (`CHARIZARD` rejected vs `PIKACHU` opens picker -> `B`
          cancel), and `DODRIO BERRY-PICKING` `DODRIO` filter (`DODUO` rejected vs `DODRIO` opens picker).
- `cc09`: Wireless `DirectCorner` `BERRY CRUSH` gates: hidden before `FLAG_GOT_POWDER_JAR`, shown
          after `FLAG_GOT_POWDER_JAR`, rejected when Bag has 0 Berries (`NeedBerryForBerryCrush`),
          and proceeds to Save prompt once carrying `ORAN_BERRY`.
- `cc10`: Cable Club `SAVE` prompt -> `NO` aborts cleanly (`PleaseVisitAgain`) without saving;
          `SAVE -> YES` writes `save.json`, enters `PleaseWaitBCancel` (`CableTrade` linkup), and
          pressing `B` cancels (`LINKUP_FAILED` -> `PleaseVisitAgain`) restoring overworld & Help!

Usage:
    python3 firered/scripts/cable_club_link_gates_regression.py
    python3 firered/scripts/cable_club_link_gates_regression.py --only cc01,cc10 [--artifacts DIR]
"""

from __future__ import annotations

import argparse
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from frlg import Game, ensure_binary, new_run_dir, require  # noqa: E402
from pc_storage_regression import _field_ack_ready, _record_field_text, _wait_for  # noqa: E402
from save_builder import SaveBuilder  # noqa: E402

CASES: list[tuple[str, str, Callable[[], None]]] = []
ARTIFACTS_DIR: Path | None = None


def case(cid: str, desc: str):
    def wrap(fn: Callable[[], None]):
        CASES.append((cid, desc, fn))
        return fn
    return wrap


def _boot_builder(
    sb: SaveBuilder,
    *,
    prefix: str = "frlg-cc-",
    wireless_adapter: bool = False,
) -> tuple[Game, Path]:
    work = new_run_dir(prefix)
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    g.wait("control_ready", 400)
    g.cmd(cmd="configure_link", hub_dir=None, wireless_adapter=wireless_adapter, player_slot=0)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            run_dir = getattr(g, "run_dir", None)
            prev_dirs = list(getattr(g, "previous_run_dirs", []) or [])
            g.close()
            for d in prev_dirs:
                shutil.rmtree(d, ignore_errors=True)
            if run_dir:
                shutil.rmtree(run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _talk_and_drain(g: Game, stand_x: int, stand_y: int, *, choices: list[int | str | bool] | None = None) -> tuple[str, list[list[str]]]:
    """Walk to `(stand_x, stand_y)`, face `up`, press `A`, answer prompts in `choices`, and return `(text, menus_seen)`."""
    if (g.st()["x"], g.st()["y"]) != (stand_x, stand_y):
        g.nav_to(stand_x, stand_y)
    g.face("up")
    g.tap("a", gap=2)
    queue = list(choices or [])
    seen: list[str] = []
    menus_seen: list[list[str]] = []
    started = False
    for _ in range(900):
        st = g.st()
        _record_field_text(st, seen)
        for line in (st.get("dtext") or []):
            if line and (not seen or seen[-1] != line):
                seen.append(line)
        if st["mode"] != "overworld" or st.get("script") or st.get("locked") or st.get("mchoice"):
            started = True

        # Wireless minigame party picker (`mode == "wireless_party_pick"`):
        if st.get("mode") == "wireless_party_pick":
            menus_seen.append(["WIRELESS_PARTY_PICK"])
            act = queue.pop(0) if queue else "b"
            for _ in range(30):
                if g.st().get("mode") != "wireless_party_pick":
                    break
                g.tap("b" if act in ("b", "B", False) else "a", gap=4)
            continue

        # Multichoice (`mchoice`) or Yes/No (`dchoice_live` / `yes_no`)
        mc = st.get("mchoice")
        inter = st.get("field_interaction") or {}
        dlg = inter.get("dialogue") or {}
        yn = inter.get("yes_no") or dlg.get("yes_no")
        if mc is not None:
            items = list(mc.get("items") or [])
            menus_seen.append(items)
            ans = queue.pop(0) if queue else "b"
            g.step(18)  # Clear native 16-frame multichoice input delay (`sDelay`)
            for _ in range(40):
                cur_mc = g.st().get("mchoice")
                if cur_mc is None:
                    break
                if ans in ("b", "B"):
                    g.tap("b", gap=3)
                else:
                    if isinstance(ans, bool):
                        idx = 0 if ans else 1
                    elif isinstance(ans, str):
                        idx = next(i for i, lbl in enumerate(items) if ans.upper() in lbl.upper())
                    else:
                        idx = int(ans)
                    cur = int(cur_mc["cursor"])
                    if cur != idx:
                        g.tap("down" if cur < idx else "up", gap=2)
                    else:
                        g.tap("a", gap=3)
            continue

        if (yn and yn.get("input_ready")) or st.get("dchoice_live"):
            ans = queue.pop(0) if queue else False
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

        if started and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return " ".join(" ".join(seen).replace("\u2019", "'").split()), menus_seen

        if _field_ack_ready(st) or st["mode"] == "dialog":
            g.tap("a", gap=2)
        else:
            g.step(3)
    raise AssertionError(f"Interaction did not finish: seen={seen} menus={menus_seen} state={g.st()}")


# ── Cases cc01 .. cc10 ──────────────────────────────────────────────────────

@case("cc01-center-2f-pre-pokedex-blocks-all-three-attendants",
      "Pokémon Center 2F pre-Pokédex (!FLAG_SYS_POKEDEX_GET) blocks all 3 attendants (UndergoingAdjustments)")
def cc01_pre_pokedex_gates():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("CHARMANDER", 10, moves=["SCRATCH"])
    sb.flag("FLAG_SYS_POKEDEX_GET", False)
    g, w = _boot_builder(sb, wireless_adapter=True)
    try:
        for stand_x, label in ((2, "WirelessClub"), (6, "UnionRoom"), (10, "DirectCorner")):
            txt, menus = _talk_and_drain(g, stand_x, 4)
            require("adjustment" in txt.lower() and not menus,
                    f"{label} without Pokédex must print UndergoingAdjustments without opening menu: txt={txt!r} menus={menus}")
    finally:
        _close(g, w, "cc01")


@case("cc02-center-2f-first-time-teala-guided-tutorial-cutscene",
      "First-time Center 2F entry with Pokédex (VAR_MAP_SCENE_POKEMON_CENTER_TEALA 1 -> 2) runs Teala's guided tour")
def cc02_teala_first_time_tutorial():
    sb = SaveBuilder()
    # Spawn at Center 1F `(2, 6)` with `VAR_MAP_SCENE_POKEMON_CENTER_TEALA == 1`, ride escalator up to 2F!
    sb.position("ViridianCity_PokemonCenter_1F", 2, 6)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 1)
    sb.party_add("PIKACHU", 15, moves=["THUNDER_SHOCK"])
    work = new_run_dir("frlg-cc02-")
    sav = work / "save.json"
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=True)
    g.wait("control_ready", 400)
    try:
        g.face("left")
        seen: list[str] = []
        for i in range(1500):
            st = g.st()
            _record_field_text(st, seen)
            if st.get("map") == "ViridianCity_PokemonCenter_2F" and st.get("mode") == "overworld" and seen and not st.get("script") and not st.get("locked"):
                break
            if st.get("map") == "ViridianCity_PokemonCenter_1F" and not st.get("warp") and i % 10 == 0:
                g.tap("left", gap=2)
            elif _field_ack_ready(st) or st.get("mode") == "dialog":
                g.tap("a", gap=2)
            else:
                g.step(3)
        else:
            raise AssertionError(f"Teala tutorial did not finish in 1500 steps: {g.st()}")
        require((g.st()["x"], g.st()["y"]) == (2, 4), f"Teala tutorial must walk player to (2, 4): {(g.st()['x'], g.st()['y'])}")
        joined = " ".join(seen)
        require("first time" in joined.lower() or "wireless" in joined.lower(),
                f"expected Teala first-time tutorial text, got {joined!r}")
        g.save()
        import json
        vars_dict = dict(json.loads(sav.read_text()).get("vars") or [])
        require(vars_dict.get("VAR_MAP_SCENE_POKEMON_CENTER_TEALA") == 2,
                f"Teala tutorial must advance VAR_MAP_SCENE_POKEMON_CENTER_TEALA to 2: {vars_dict}")
    finally:
        _close(g, work, "cc02")


@case("cc03-bad-egg-in-party-rejected-by-union-room-and-direct-corner",
      "Bad Egg (is_bad_egg=True) in party is rejected by both UnionRoomAttendant and DirectCornerAttendant")
def cc03_bad_egg_rejected():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    sb.party_add("BULBASAUR", 5, moves=["TACKLE"], is_egg=True)
    sb.data["party"][2]["is_bad_egg"] = True
    g, w = _boot_builder(sb, wireless_adapter=True)
    try:
        for stand_x, label in ((6, "UnionRoom"), (10, "DirectCorner")):
            txt, menus = _talk_and_drain(g, stand_x, 4)
            require("can't be taken" in txt.lower() and not menus,
                    f"{label} must reject Bad Egg before any menu: txt={txt!r} menus={menus}")
    finally:
        _close(g, w, "cc03")


@case("cc04-under-two-non-egg-mons-rejected-for-trade-and-union-room",
      "Party < 2 non-egg Pokémon rejected for Trade Center and Union Room (including 1 mon + 1 Egg)")
def cc04_party_size_gates():
    # 1. Single Pokémon (`party_len == 1`) -> wired Trade Center refuses (`NeedTwoMonsToTrade`)!
    sb1 = SaveBuilder()
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1, wireless_adapter=False)
    try:
        txt1, _ = _talk_and_drain(g1, 10, 4, choices=["TRADE CENTER"])
        require("two pok" in txt1.lower(), f"Trade Center with 1 mon must demand two Pokémon: {txt1!r}")
    finally:
        _close(g1, w1)

    # 2. 1 healthy Pokémon + 1 Egg (`CountPartyNonEggMons == 1 < 2`) -> Union Room refuses (`NeedTwoMonsForUnionRoom`)!
    sb2 = SaveBuilder()
    sb2.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb2.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb2.party_add("TOGEPI", 5, moves=["GROWL"], is_egg=True)
    g2, w2 = _boot_builder(sb2, wireless_adapter=True)
    try:
        txt2, _ = _talk_and_drain(g2, 6, 4, choices=["YES"])
        require("enter the union room" in txt2.lower() and "two pok" in txt2.lower(),
                f"Union Room with 1 mon + 1 Egg must demand two Pokémon: {txt2!r}")
    finally:
        _close(g2, w2, "cc04")


@case("cc05-held-enigma-berry-rejected-with-custom-str-var-1-name",
      "Party Pokémon holding custom ENIGMA_BERRY ('NUTPEA') rejected with '{STR_VAR_1} BERRY' in Trade & Union Room")
def cc05_enigma_berry_gate():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.enigma_berry("NUTPEA", hold_effect=1, hold_effect_param=45, valid=True)
    sb.party_add("PIKACHU", 25, held_item="ENIGMA_BERRY", moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    g, w = _boot_builder(sb, wireless_adapter=True)
    try:
        # 1. Union Room -> `CableClub_Text_NoEnigmaBerryInUnionRoom` names `NUTPEA BERRY`!
        txt_ur, _ = _talk_and_drain(g, 6, 4, choices=["YES"])
        require("NUTPEA" in txt_ur, f"Union Room Enigma Berry refusal must interpolate custom name 'NUTPEA': {txt_ur!r}")

        # 2. Direct Corner Wireless Trade -> `CableClub_Text_CantTradeEnigmaBerry` names `NUTPEA BERRY`!
        txt_tr, _ = _talk_and_drain(g, 10, 4, choices=["TRADE", True])
        require("NUTPEA" in txt_tr, f"Trade Center Enigma Berry refusal must interpolate custom name 'NUTPEA': {txt_tr!r}")
    finally:
        _close(g, w, "cc05")


@case("cc06-colosseum-double-battle-two-usable-mons-gate-and-mode-info",
      "Colosseum DOUBLE BATTLE requires >= 2 usable non-egg mons (`HasEnoughMonsForDoubleBattle`), & INFO loops back")
def cc06_colosseum_double_and_info():
    # Party has 1 healthy mon + 1 fainted (0 HP) mon + 1 Egg -> `< 2` usable mons!
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb.party_add("BLASTOISE", 50, hp=0, moves=["SURF"])
    sb.party_add("TOGEPI", 5, moves=["GROWL"], is_egg=True)
    g, w = _boot_builder(sb, wireless_adapter=False)
    try:
        # Enter COLOSSEUM -> click INFO (explains modes & loops back) -> click DOUBLE BATTLE (refuses & loops back) -> EXIT!
        txt, menus = _talk_and_drain(g, 10, 4, choices=["COLOSSEUM", "INFO", "DOUBLE", "EXIT"])
        require("two pok" in txt.lower(), f"Double Battle with 1 healthy + 1 fainted + 1 Egg must refuse: {txt!r}")
        # Battle mode menu must have appeared 3 times (initial -> after INFO -> after DOUBLE refusal)!
        battle_menus = [m for m in menus if any("SINGLE" in x.upper() for x in m)]
        require(len(battle_menus) >= 2, f"INFO and DOUBLE refusal must loop back to SelectBattleMode: {menus}")
    finally:
        _close(g, w, "cc06")


@case("cc07-wireless-adapter-unplugged-vs-plugged-union-and-direct-corner",
      "Wireless Adapter unplugged: UnionRoom refuses while DirectCorner falls back to wired Cable Club")
def cc07_wireless_adapter_routing():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 6, 4)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 25, moves=["TACKLE"])
    g, w = _boot_builder(sb, wireless_adapter=False)
    try:
        # 1. Unplugged (`wireless_adapter=False`): Union Room refuses (`AdapterNotConnected`), Direct Corner offers wired `TRADE CENTER / COLOSSEUM / CANCEL`!
        txt_u, menus_u = _talk_and_drain(g, 6, 4)
        require("wireless adapter" in txt_u.lower() and not menus_u,
                f"Unplugged Union Room must warn about Wireless Adapter: {txt_u!r}")

        _, menus_wired = _talk_and_drain(g, 10, 4, choices=["b"])
        require(any("TRADE CENTER" in m[0].upper() for m in menus_wired),
                f"Unplugged Direct Corner must fall back to wired TRADE CENTER / COLOSSEUM: {menus_wired}")

        # 2. Plug Wireless Adapter in live (`configure_link(wireless_adapter=True)`) -> Direct Corner switches to wireless menu!
        g.cmd(cmd="configure_link", hub_dir=None, wireless_adapter=True, player_slot=0)
        txt_w, menus_w = _talk_and_drain(g, 10, 4, choices=["b"])
        require("direct corner" in txt_w.lower() and len(menus_w) >= 1,
                f"Plugged Direct Corner must greet Wireless Direct Corner: txt={txt_w!r} menus={menus_w}")
    finally:
        _close(g, w, "cc07")


@case("cc08-joyful-game-corner-adapter-poke-jump-100-species-and-dodrio-gates",
      "Two Island Joyful Game Corner: Adapter gate, Pokémon Jump 100-species filter (CHARIZARD vs PIKACHU), & DODRIO gate")
def cc08_joyful_game_corner_gates():
    # 1. Party with ONLY `CHARIZARD` + `DODUO` (neither eligible for Jump nor Dodrio Berry-Picking!)
    sb1 = SaveBuilder().postgame()
    sb1.data["party"] = []
    sb1.position("TwoIsland", 10, 7)
    sb1.flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER", True)
    sb1.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4)
    sb1.party_add("CHARIZARD", 50, moves=["FLAMETHROWER"])
    sb1.party_add("DODUO", 25, moves=["PECK"])
    g1, w1 = _boot_builder(sb1, wireless_adapter=False)
    try:
        g1.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=6, y=4)
        g1.step(20)
        g1.wait("control_ready", 300)
        # 1a. Unplugged adapter -> refuses immediately!
        txt_unplug, menus_unplug = _talk_and_drain(g1, 6, 4)
        require("wireless adapter" in txt_unplug.lower() and not menus_unplug,
                f"Minigame attendant without adapter must refuse: {txt_unplug!r}")

        # 1b. Plug in adapter -> `POKéMON JUMP` rejects `CHARIZARD`/`DODUO`; `DODRIO BERRY-PICKING` rejects `DODUO`!
        g1.cmd(cmd="configure_link", hub_dir=None, wireless_adapter=True, player_slot=0)
        txt_jump_no, _ = _talk_and_drain(g1, 6, 4, choices=[0, True])
        require("28 inches" in txt_jump_no.lower(),
                f"Ineligible party must be rejected from Pokémon Jump with 28-inch explanation: {txt_jump_no!r}")

        txt_dodrio_no, _ = _talk_and_drain(g1, 6, 4, choices=[1, True])
        require("dodrio" in txt_dodrio_no.lower(),
                f"Party without DODRIO must be rejected from Dodrio Berry-Picking: {txt_dodrio_no!r}")

        # 1c. InfoMan at `(4, 2)` explains both games!
        txt_info, menus_info = _talk_and_drain(g1, 4, 4, choices=[0])
        require(len(menus_info) >= 1 and ("jump" in txt_info.lower() or "vine" in txt_info.lower()),
                f"InfoMan must describe Pokémon Jump: {txt_info!r}")
    finally:
        _close(g1, w1)

    # 2. Party with `PIKACHU` (in `POKE_JUMP_SPECIES`!) and `DODRIO` -> opens `wireless_party_pick` for both, `B` cancels cleanly!
    sb2 = SaveBuilder().postgame()
    sb2.data["party"] = []
    sb2.position("TwoIsland", 10, 7)
    sb2.flag("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER", True)
    sb2.var("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 4)
    sb2.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb2.party_add("DODRIO", 35, moves=["TRI_ATTACK"])
    g2, w2 = _boot_builder(sb2, wireless_adapter=True)
    try:
        g2.cmd(cmd="warp", map="TwoIsland_JoyfulGameCorner", x=6, y=4)
        g2.step(20)
        g2.wait("control_ready", 300)
        _, menus_j = _talk_and_drain(g2, 6, 4, choices=[0, "b"])
        require(["WIRELESS_PARTY_PICK"] in menus_j, f"Eligible PIKACHU must open WirelessPartyPicker for Jump: {menus_j}")

        _, menus_d = _talk_and_drain(g2, 6, 4, choices=[1, "b"])
        require(["WIRELESS_PARTY_PICK"] in menus_d, f"Eligible DODRIO must open WirelessPartyPicker for Berry-Picking: {menus_d}")
    finally:
        _close(g2, w2, "cc08")


@case("cc09-direct-corner-wireless-berry-crush-powder-jar-and-berry-gates",
      "DirectCorner BERRY CRUSH: hidden before FLAG_GOT_POWDER_JAR, empty-Berry refusal, & Berry-present Save prompt")
def cc09_berry_crush_gates():
    # 1. Without `FLAG_GOT_POWDER_JAR` -> 3-row menu (`TRADE CENTER / COLOSSEUM / CANCEL`), NO `BERRY CRUSH`!
    sb1 = SaveBuilder()
    sb1.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb1.flag("FLAG_SYS_POKEDEX_GET", True)
    sb1.flag("FLAG_GOT_POWDER_JAR", False)
    sb1.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb1.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g1, w1 = _boot_builder(sb1, wireless_adapter=True)
    try:
        _, menus1 = _talk_and_drain(g1, 10, 4, choices=["b"])
        require(len(menus1) == 1 and not any("CRUSH" in x.upper() for x in menus1[0]),
                f"BERRY CRUSH must be hidden before FLAG_GOT_POWDER_JAR: {menus1}")
    finally:
        _close(g1, w1)

    # 2. With `FLAG_GOT_POWDER_JAR == True` & 0 Berries -> `BERRY CRUSH` shown, refuses (`NeedBerryForBerryCrush`) and loops back!
    sb2 = SaveBuilder()
    sb2.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb2.flag("FLAG_SYS_POKEDEX_GET", True)
    sb2.flag("FLAG_GOT_POWDER_JAR", True)
    sb2.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb2.data["bag"]["slots"] = [["POWDER_JAR", 1]]
    sb2.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g2, w2 = _boot_builder(sb2, wireless_adapter=True)
    try:
        txt2, menus2 = _talk_and_drain(g2, 10, 4, choices=["BERRY CRUSH", True, "b"])
        require("berry" in txt2.lower(), f"0 Berries must refuse Berry Crush: {txt2!r}")
        require(len(menus2) >= 2 and any("CRUSH" in x.upper() for x in menus2[0]),
                f"NeedBerryForBerryCrush must loop back to DirectCorner menu: {menus2}")
    finally:
        _close(g2, w2)

    # 3. With `ORAN_BERRY` in Berry Pouch -> passes `HasAtLeastOneBerry` and reaches `AskSaveGame` (decline `NO` -> clean abort)!
    sb3 = SaveBuilder()
    sb3.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb3.flag("FLAG_SYS_POKEDEX_GET", True)
    sb3.flag("FLAG_GOT_POWDER_JAR", True)
    sb3.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb3.give_item("POWDER_JAR", 1)
    sb3.give_item("ORAN_BERRY", 2)
    sb3.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    g3, w3 = _boot_builder(sb3, wireless_adapter=True)
    try:
        txt3, _ = _talk_and_drain(g3, 10, 4, choices=["BERRY CRUSH", True, False])
        require("save" in txt3.lower(), f"Carrying ORAN_BERRY must pass Berry gate to AskSaveGame: {txt3!r}")
    finally:
        _close(g3, w3, "cc09")


@case("cc10-cable-club-save-no-abort-vs-save-yes-await-linkup-b-cancel",
      "Cable Club SAVE -> NO aborts cleanly; SAVE -> YES writes save, enters AwaitConnection, & B cancels (LINKUP_FAILED)")
def cc10_save_and_b_cancel_linkup():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_2F", 10, 4)
    sb.flag("FLAG_SYS_POKEDEX_GET", True)
    sb.var("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2)
    sb.party_add("PIKACHU", 25, moves=["THUNDERBOLT"])
    sb.party_add("EEVEE", 25, moves=["TACKLE"])
    g, w = _boot_builder(sb, wireless_adapter=False)
    try:
        # 1. `TRADE CENTER -> SAVE NO` -> aborts cleanly (`PleaseVisitAgain`)!
        txt_no, _ = _talk_and_drain(g, 10, 4, choices=["TRADE CENTER", False])
        require("save" in txt_no.lower() and ("again" in txt_no.lower() or "visit" in txt_no.lower()),
                f"Declining save must abort cleanly: {txt_no!r}")

        # 2. `TRADE CENTER -> SAVE YES` (with an empty `hub_dir` so it waits in `CableTrade` handshake until `B` is pressed!)
        hub = w / "empty_hub"
        hub.mkdir(parents=True, exist_ok=True)
        g.cmd(cmd="configure_link", hub_dir=str(hub), wireless_adapter=False, player_slot=0)

        g.face("up")
        g.tap("a", gap=2)
        answered_trade = False
        answered_save_yes = False
        saw_handshake = False
        seen: list[str] = []
        for _ in range(900):
            st = g.st()
            _record_field_text(st, seen)
            lk = st.get("link") or {}
            if lk.get("handshake") is not None:
                saw_handshake = True
                # Press B to cancel `PleaseWaitBCancel`!
                g.tap("b", gap=4)
                continue
            if saw_handshake and st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            mc = st.get("mchoice")
            inter = st.get("field_interaction") or {}
            dlg = inter.get("dialogue") or {}
            yn = inter.get("yes_no") or dlg.get("yes_no")
            if mc is not None and not answered_trade:
                g.step(18)
                if mc.get("items") == ["YES", "NO"]:
                    g.tap("a", gap=3)
                    answered_save_yes = True
                else:
                    g.tap("a", gap=3)  # row 0 = TRADE CENTER
                    answered_trade = True
                continue
            if (yn and yn.get("input_ready")) or st.get("dchoice_live") or (mc and mc.get("items") == ["YES", "NO"]):
                if mc is not None:
                    g.step(18)
                g.tap("a", gap=3)  # YES to save & overwrite
                answered_save_yes = True
                continue
            g.tap("a", gap=2)
        else:
            raise AssertionError(f"B-cancel from CableTrade handshake never returned to overworld: {g.st()}")

        require(saw_handshake and answered_save_yes, f"expected handshake after SAVE YES: hs={saw_handshake}")
        require(g.st()["help"]["enabled"] == 1, f"AbortLink must re-enable HelpSystem: {g.st()['help']}")
    finally:
        _close(g, w, "cc10")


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
            print(f"  [PASS] {cid} ({time.time() - ct0:.2f}s) — {desc}")
        except Exception as exc:
            failed += 1
            print(f"  [FAIL] {cid}: {exc}", file=sys.stderr)
    return passed, failed


def main(argv: list[str] | None = None) -> int:
    global ARTIFACTS_DIR
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List all cases and exit")
    parser.add_argument("--only", help="Comma-separated case IDs/prefixes (e.g. cc01,cc10)")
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
    print(f"\nSUMMARY: {passed}/{total} Cable Club & wireless gate cases passed in {time.time() - t0:.2f}s.")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
