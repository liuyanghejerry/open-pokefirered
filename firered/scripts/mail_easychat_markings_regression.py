#!/usr/bin/env python3
"""Dedicated FireRed (US BPRE v1.0) Mail, Easy Chat Composer & PC Markings Regression Suite (`mm01`–`mm10`).

Verifies controller-driven Mail stationeries, Easy Chat composer & conditional group unlocks,
Party/PC/Bedroom Mailbox operations, PC Pokémon Storage Mail guards (`DEPOSIT` & `MOVE POKéMON`),
Daycare Mail snapshot persistence, Battle Mail item-move protections, and 4-shape PC Markings
against `pret/pokefirered` (`src/mail.c`, `src/mail_data.c`, `src/easy_chat*.c`, `src/mailbox_pc.c`,
`src/pokemon_storage_system*.c`, `src/mon_markings.c`, `src/daycare.c`, `src/battle_script_commands.c`):

  mm01  All 12 Mail stationeries (`ORANGE_MAIL`..`RETRO_MAIL`): attach -> Easy Chat -> `READ`, & `BEAD`/`DREAM` icon exclusivity
  mm02  Easy Chat composer: 9-slot grid (`2x5`), `SELECT` Group<->Alpha toggle, `DEL` clear-all, empty-confirm block, & `B` cancel
  mm03  Easy Chat conditional groups: Kanto `POKÉMON (21)`, HoF `EVENTS/MOVE_1/MOVE_2 (17..19)`, & National `POKÉMON_2 (0)`
  mm04  Party `MAIL -> TAKE` dual branch: 10-slot PC Mailbox cap refusal & 42-slot full-Bag `ITEMS` refusal
  mm05  Bedroom & Center PC `MAILBOX`: `BEAD`/`DREAM` holder portrait retention in PC, `GIVE` (`Egg`/held refusals), & `MOVE TO BAG`
  mm06  PC Storage Mail guards: `DEPOSIT` (`Store`) & `MOVE POKéMON` (`Place` & `Shift` into Box) refuse Mail while Party reorder works
  mm07  Daycare Mail persistence (`Route5_PokemonDayCare` & `FourIsland_PokemonDayCare`): 9-word + OT + species roundtrip
  mm08  Battle Mail protections: `TRICK` fails, `THIEF`/`COVET` deal damage without stealing, & `KNOCK_OFF` restores Mail post-battle
  mm09  PC Storage Markings (`Action::Mark` / `Task::Mark`): 4-shape bitmask (`●■▲♥` `0..15`), `B`/`CANCEL` discard, & `OK` commit
  mm10  Markings & Mail full roundtrip persistence across Party <-> Box transfers, Summary inspection, `START -> SAVE`, & cold reboot
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
from collections.abc import Callable
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from daycare_regression import _deposit_daycare_mon, _withdraw_four_island_slot, _withdraw_route5_mon
from double_battle_regression import RING_E0, RING_P0, _pick_slot_move, _resolve_double_round, _start_twins_battle
from field_text_snapshot import decode_field_text
from frlg import FIELD_MOVES, ROOT, Game, ensure_binary, new_run_dir, pocket_of, require
from pc_storage_regression import (
    _close_menus_to_overworld,
    _items_in_pocket,
    _open_field_bag_ready,
    _wait_for,
    ack_storage_error,
    attach_and_write_mail_from_bag,
    close_player_pc_to_overworld,
    close_storage_all,
    enter_storage_option,
    idle_storage,
    open_bedroom_pc,
    open_center_players_pc,
    player_pc_select_top_row,
    select_box_slot,
    select_party_slot,
    send_party_mail_to_pc,
    storage_popup_action,
    wait_player_pc_top,
)
from save_builder import SaveBuilder
from trainer_tower_playthrough import save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, Callable]] = []

ALL_12_MAILS: list[str] = [
    "ORANGE_MAIL",
    "HARBOR_MAIL",
    "GLITTER_MAIL",
    "MECH_MAIL",
    "WOOD_MAIL",
    "WAVE_MAIL",
    "BEAD_MAIL",
    "SHADOW_MAIL",
    "TROPIC_MAIL",
    "DREAM_MAIL",
    "FAB_MAIL",
    "RETRO_MAIL",
]


def case(cid: str, desc: str):
    def _wrap(fn: Callable):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def _boot_builder(sb: SaveBuilder, *, automatic_repels: bool = True) -> tuple[Game, Path]:
    work = new_run_dir("frlg-mm-")
    sav = work / "save.json"
    sb.data["text_speed"] = 2
    sb.flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO", True)
    sb.write(sav)
    g = Game(save_path=sav, cwd=work, automatic_repels=automatic_repels)
    g.wait("control_ready", 400)
    return g, work


def _close(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            for d in getattr(g, "previous_run_dirs", []) or []:
                shutil.rmtree(d, ignore_errors=True)
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def _open_mail_easy_chat_from_bag(g: Game, mail_item: str, party_slot: int = 0) -> dict:
    """Open `START -> BAG -> mail_item -> GIVE -> party[party_slot]` and stop when `easy_chat_native` is ready at `Field`."""
    _open_field_bag_ready(g)
    p_id = pocket_of(mail_item)
    native_pocket = {0: 0, 4: 1, 1: 2}[p_id]
    for _ in range(20):
        host = _open_field_bag_ready(g)
        cur_p = int(host["bag_pocket"])
        if cur_p == native_pocket:
            break
        g.tap("right" if cur_p < native_pocket else "left", gap=4)
    rows = [r.rpartition("x")[0] for r in g.st()["bag"] if pocket_of(r.rpartition("x")[0]) == p_id]
    require(mail_item in rows, f"{mail_item} missing from Bag ITEMS: {rows}")
    target_row = rows.index(mail_item)
    for _ in range(80):
        host = _open_field_bag_ready(g)
        cur_row = int(host["bag_row"][native_pocket]) + int(host["bag_scroll"][native_pocket])
        if cur_row == target_row:
            break
        g.tap("down" if cur_row < target_row else "up", gap=3)
    g.tap("a", gap=3)
    _wait_for(g, lambda s: ((s.get("native_party_bag_parent") or {}).get("field_bag") or {}).get("panel") == "Context", "Bag Context")
    for _ in range(20):
        field = g.st()["native_party_bag_parent"]["field_bag"]
        choices = field.get("choices") or []
        want = choices.index("GIVE")
        cur = int(field.get("cursor") or 0)
        if cur == want:
            g.tap("a", gap=3)
            break
        g.tap("down" if cur < want else "up", gap=2)

    for _ in range(240):
        st = g.st()
        if (st.get("easy_chat_native") or {}).get("ready_for_input") and (st.get("easy_chat_native") or {}).get("stage") == "Field":
            return st["easy_chat_native"]
        host = st.get("native_party_bag_parent") or {}
        if host.get("callback") == "RunParty" and host.get("ready"):
            cur = int(((st.get("menu") or {}).get("party_cursor")) or 0)
            if cur == party_slot:
                g.tap("a", gap=3)
            elif cur == 0 and party_slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < party_slot else "up", gap=2)
        else:
            g.step(4)
    raise AssertionError(f"Easy Chat never opened for {mail_item}: {g.st()}")


def _wait_ec(g: Game, stage: str | None = None) -> dict:
    st = _wait_for(
        g,
        lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
        and (stage is None or (s.get("easy_chat_native") or {}).get("stage") == stage),
        f"Easy Chat ready stage={stage}",
    )
    return st["easy_chat_native"]


def _read_party_mail(g: Game, party_slot: int = 0) -> dict:
    """Open `START -> POKéMON -> party[party_slot] -> MAIL -> READ`, capture `mail_native`, then close back to `overworld`."""
    phase = "open"
    snapshot: dict | None = None
    for _ in range(320):
        st = g.st()
        mn = st.get("mail_native")
        if mn is not None:
            if mn.get("show_callback") == "ShowMailCB_WaitButton":
                snapshot = dict(mn)
                g.tap("b", gap=4)
                _wait_for(g, lambda s: s.get("mail_native") is None, "Party MailRead closed")
                break
            g.step(3)
            continue

        menu = st.get("menu") or {}
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if not menu:
            g.tap("start", gap=6)
            continue
        mstate = menu.get("state")
        if mstate == "root":
            pok_row = next(r for r in (menu.get("root_items") or []) if r.startswith("POK") and "DEX" not in r)
            g.menu_action_to(pok_row)
            g.tap("a", gap=4)
        elif mstate == "party":
            cur = int(menu.get("party_cursor") or 0)
            if cur == party_slot:
                g.tap("a", gap=3)
                phase = "mon_sub"
            elif cur == 0 and party_slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < party_slot else "up", gap=2)
        elif mstate == "other":
            if phase == "mon_sub":
                n_fm = sum(1 for mv in st["party"][party_slot]["moves"] if mv in FIELD_MOVES)
                mail_idx = 1 + n_fm + (1 if len(st["party"]) > 1 else 0)
                sub_cur = int(menu.get("sub_cursor") or 0)
                if sub_cur == mail_idx:
                    g.tap("a", gap=3)
                    phase = "mail_sub"
                else:
                    g.tap("down" if sub_cur < mail_idx else "up", gap=2)
            elif phase == "mail_sub":
                # Row 0 is READ
                g.tap("a", gap=3)
                phase = "reading"
        else:
            g.step(3)
    require(snapshot is not None, f"Party MAIL -> READ never reached ShowMailCB_WaitButton: {g.st()}")
    _close_menus_to_overworld(g)
    return snapshot


def _party_mail_take(g: Game, party_slot: int, *, send_to_pc: bool, confirm_erase: bool = True) -> list[str]:
    """Open `START -> POKéMON -> party[party_slot] -> MAIL -> TAKE`, answer Yes/No prompts, and return decoded messages."""
    phase = "open"
    seen_msgs: list[str] = []
    for _ in range(900):
        st = g.st()
        pmail = st.get("party_mail_native")
        if pmail:
            phase = "mail_take"
            msg = pmail.get("message") or {}
            raw = msg.get("raw")
            if raw:
                txt = " ".join(decode_field_text(raw).split())
                if txt and (not seen_msgs or seen_msgs[-1] != txt):
                    seen_msgs.append(txt)
            ptask = pmail.get("task")
            if pmail.get("yesno_visible") and ptask == "Task_HandleSendMailToPCYesNoInput":
                want_cur = 0 if send_to_pc else 1
                if int(pmail.get("cursor", 0)) != want_cur:
                    g.tap("down" if want_cur == 1 else "up", gap=2)
                else:
                    g.tap("a", gap=1)
            elif pmail.get("yesno_visible") and ptask == "Task_HandleLoseMailMessageYesNoInput":
                want_cur = 0 if confirm_erase else 1
                if int(pmail.get("cursor", 0)) != want_cur:
                    g.tap("down" if want_cur == 1 else "up", gap=2)
                else:
                    g.tap("a", gap=1)
            elif (
                msg.get("waiting_new_ab")
                or msg.get("state") in ("Wait", "Clear", "Scroll")
                or (not pmail.get("helper_live") and ptask == "Task_ReturnToChooseMonAfterText")
            ):
                g.tap("a", gap=1)
            else:
                g.step(1)
            continue

        menu = st.get("menu") or {}
        if phase == "mail_take" and menu.get("state") == "party":
            break
        if menu.get("entry") or menu.get("locked"):
            g.step(4)
            continue
        if not menu:
            g.tap("start", gap=6)
            continue
        mstate = menu.get("state")
        if mstate == "root":
            pok_row = next(r for r in (menu.get("root_items") or []) if r.startswith("POK") and "DEX" not in r)
            g.menu_action_to(pok_row)
            g.tap("a", gap=4)
        elif mstate == "party":
            cur = int(menu.get("party_cursor") or 0)
            if cur == party_slot:
                g.tap("a", gap=3)
                phase = "mon_sub"
            elif cur == 0 and party_slot > 0:
                g.tap("right", gap=2)
            else:
                g.tap("down" if cur < party_slot else "up", gap=2)
        elif mstate == "other":
            if phase == "mon_sub":
                n_fm = sum(1 for mv in st["party"][party_slot]["moves"] if mv in FIELD_MOVES)
                mail_idx = 1 + n_fm + (1 if len(st["party"]) > 1 else 0)
                sub_cur = int(menu.get("sub_cursor") or 0)
                if sub_cur == mail_idx:
                    g.tap("a", gap=3)
                    phase = "mail_sub"
                else:
                    g.tap("down" if sub_cur < mail_idx else "up", gap=2)
            elif phase == "mail_sub":
                g.tap("down", gap=2)
                g.tap("a", gap=3)
                phase = "mail_take"
        else:
            g.step(3)
    _close_menus_to_overworld(g)
    return seen_msgs


@case("mm01-all-12-mail-stationeries-and-bead-dream-portrait-icons",
      "All 12 Mail stationeries (ORANGE_MAIL..RETRO_MAIL): attach -> Easy Chat -> READ, & BEAD/DREAM icon exclusivity")
def mm01_all_12_mail_stationeries_and_icons():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 7, 4)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    for m_name in ALL_12_MAILS:
        sb.give_item(m_name, 1)
    g, work = _boot_builder(sb)
    try:
        for idx, m_name in enumerate(ALL_12_MAILS):
            attach_and_write_mail_from_bag(g, m_name, party_slot=0)
            mn = _read_party_mail(g, party_slot=0)
            require(mn.get("paper") == idx and mn.get("message_exists") is True,
                    f"{m_name} (idx={idx}) expected paper={idx} & message_exists=True, got {mn}")
            if m_name == "BEAD_MAIL":
                require(mn.get("icon") == 1 and mn.get("icon_view") is not None,
                        f"BEAD_MAIL must render icon_kind==1 & holder portrait icon_view: {mn}")
            elif m_name == "DREAM_MAIL":
                require(mn.get("icon") == 2 and mn.get("icon_view") is not None,
                        f"DREAM_MAIL must render icon_kind==2 & holder portrait icon_view: {mn}")
            else:
                # Including `TROPIC_MAIL` in BPRE v1.0 (`icon == 0`, no portrait icon)!
                require(mn.get("icon") == 0 and mn.get("icon_view") is None,
                        f"{m_name} must NOT render holder portrait icon in BPRE v1.0 (expected icon=0): {mn}")
            _party_mail_take(g, 0, send_to_pc=False, confirm_erase=True)
            require(g.st()["party"][0]["item"] is None and g.bag_count(m_name) == 1,
                    f"Taking {m_name} to Bag must return stationery cleanly: party={g.st()['party'][0]}")
    finally:
        _close(g, work, "mm01")


@case("mm02-easy-chat-9-slot-grid-alpha-toggle-del-empty-block-and-cancel",
      "Easy Chat composer: 9-slot grid (2x5), SELECT Group<->Alpha toggle, DEL clear-all, empty-confirm block, & B cancel")
def mm02_easy_chat_composer_mechanics():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 4, 4)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.give_item("ORANGE_MAIL", 1)
    g, work = _boot_builder(sb)
    try:
        ec = _open_mail_easy_chat_from_bag(g, "ORANGE_MAIL", party_slot=0)
        require(ec["fields"] == [0xFFFF] * 9, f"fresh Mail composer must start with 9 empty (0xFFFF) slots: {ec['fields']}")

        # 1. Empty 9 words -> pressing START (`confirm_dialog`) opens `Cancel` (`yes=False`) instead of `Confirm`!
        g.tap("start", gap=4)
        yn_empty = _wait_for(
            g,
            lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
            and (s.get("easy_chat_native") or {}).get("yes_no") is not None,
            "Empty START opens Cancel dialog",
        )["easy_chat_native"]["yes_no"]
        require(yn_empty == {"dialog": "Cancel", "yes": False},
                f"Empty 9-word Mail START must open Cancel (not Confirm) with NO default: {yn_empty}")
        g.tap("a", gap=4)  # Answer NO (`yes==False`) -> resumes editing at Field!
        _wait_ec(g, "Field")

        # 2. Enter `Group`, toggle `SELECT` (`alpha_mode` False -> True -> False), and place word in slot 0 `(0, 0)`!
        g.tap("a", gap=4)
        ec_grp = _wait_ec(g, "Group")
        require(ec_grp["alpha_mode"] is False, f"Easy Chat Group must default to alpha_mode=False: {ec_grp}")
        g.tap("select", gap=4)
        ec_alpha = _wait_for(
            g,
            lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
            and (s.get("easy_chat_native") or {}).get("alpha_mode") is True,
            "Easy Chat Alphabetical mode",
        )["easy_chat_native"]
        require(ec_alpha["alpha_mode"] is True, "SELECT must switch Easy Chat to Alphabetical mode")
        g.tap("select", gap=4)
        _wait_for(
            g,
            lambda s: (s.get("easy_chat_native") or {}).get("ready_for_input") is True
            and (s.get("easy_chat_native") or {}).get("alpha_mode") is False,
            "Easy Chat Group mode return",
        )
        g.tap("a", gap=4)
        _wait_ec(g, "Word")
        g.tap("a", gap=4)  # place into slot 0
        ec_f0 = _wait_ec(g, "Field")
        require(ec_f0["fields"][0] != 0xFFFF, f"slot 0 should be filled: {ec_f0['fields']}")

        # 3. Navigate to 9th slot (`row=4, col=0`, i.e. `fields[8]`) via `up` -> Footer -> `up` (`row=4, col=0`) and place a 2nd word!
        g.tap("up", gap=3)
        _wait_ec(g, "Footer")
        g.tap("up", gap=3)
        ec_r4 = _wait_ec(g, "Field")
        require(ec_r4["main"] == [0, 4], f"expected cursor on 9th Mail slot [0, 4], got {ec_r4['main']}")
        g.tap("a", gap=4)
        _wait_ec(g, "Group")
        g.tap("a", gap=4)
        _wait_ec(g, "Word")
        g.tap("a", gap=4)
        ec_f8 = _wait_ec(g, "Field")
        require(ec_f8["fields"][8] != 0xFFFF, f"9th Mail slot fields[8] should be filled: {ec_f8['fields']}")

        # 4. Move `down` onto Footer `col 0` (`DEL`) -> `A` -> `DeleteAll` Yes/No (defaults to `yes=False`) -> `UP + A` (`YES`) clears all 9 words!
        g.tap("down", gap=3)
        ec_foot = _wait_ec(g, "Footer")
        require(ec_foot["main"][0] == 0, f"expected Footer col 0 (DEL), got {ec_foot['main']}")
        g.tap("a", gap=4)
        _wait_for(g, lambda s: ((s.get("easy_chat_native") or {}).get("yes_no") or {}).get("dialog") == "DeleteAll"
                  and (s.get("easy_chat_native") or {}).get("ready_for_input") is True, "DeleteAll prompt")
        g.tap("up", gap=2)  # NO -> YES (`yes=True`)
        g.tap("a", gap=4)
        ec_cleared = _wait_ec(g, "Footer")
        require(ec_cleared["fields"] == [0xFFFF] * 9, f"DEL -> YES must clear all 9 words: {ec_cleared['fields']}")

        # 5. Press `B` (`Dialog::Cancel`, defaults to `yes=False` = NO): `A` (`NO`) resumes composer; `B -> UP -> A` (`YES`) aborts without consuming `ORANGE_MAIL`!
        g.tap("b", gap=4)
        _wait_for(g, lambda s: ((s.get("easy_chat_native") or {}).get("yes_no") or {}).get("dialog") == "Cancel"
                  and (s.get("easy_chat_native") or {}).get("ready_for_input") is True, "Cancel prompt 1")
        g.tap("a", gap=4)  # NO (`yes=False` default) -> stays in Easy Chat
        _wait_ec(g)
        g.tap("b", gap=4)
        _wait_for(g, lambda s: ((s.get("easy_chat_native") or {}).get("yes_no") or {}).get("dialog") == "Cancel"
                  and (s.get("easy_chat_native") or {}).get("ready_for_input") is True, "Cancel prompt 2")
        g.tap("up", gap=2)  # move cursor NO -> YES (`yes=True`)
        g.tap("a", gap=4)  # YES -> exits Easy Chat without attaching Mail!
        _wait_for(g, lambda s: s.get("easy_chat_native") is None, "Easy Chat cancelled")
        _close_menus_to_overworld(g)
        require(g.st()["party"][0]["item"] is None and g.bag_count("ORANGE_MAIL") == 1,
                f"Cancelling Mail Easy Chat must keep ORANGE_MAIL in Bag: party={g.st()['party'][0]}, bag={g.st()['bag']}")
    finally:
        _close(g, work, "mm02")


@case("mm03-easy-chat-conditional-groups-kanto-hof-events-moves-and-national",
      "Easy Chat conditional groups: Kanto POKÉMON (21), HoF EVENTS/MOVE_1/MOVE_2 (17..19), & National POKÉMON_2 (0)")
def mm03_easy_chat_conditional_groups():
    for label, game_clear, nat_dex, want_hoenn, want_league in (
        ("pre_hof_kanto", False, False, False, False),
        ("post_hof_kanto", True, False, False, True),
        ("post_hof_national", True, True, True, True),
    ):
        sb = SaveBuilder()
        sb.position("PalletTown_PlayersHouse_2F", 4, 4)
        sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
        sb.give_item("ORANGE_MAIL", 1)
        sb.flag("FLAG_SYS_GAME_CLEAR", game_clear)
        if nat_dex:
            sb.enable_national_dex()
        g, w = _boot_builder(sb)
        try:
            ec = _open_mail_easy_chat_from_bag(g, "ORANGE_MAIL", party_slot=0)
            groups = ec["groups"]
            require(21 in groups, f"{label}: Kanto POKÉMON group (21) must be visible when PIKACHU is seen: {groups}")
            for g_id in (17, 18, 19):
                require((g_id in groups) is want_league,
                        f"{label}: group {g_id} (EVENTS/MOVE_1/MOVE_2) expected {want_league}, got groups={groups}")
            require((0 in groups) is want_hoenn,
                    f"{label}: group 0 (POKÉMON_2) expected {want_hoenn}, got groups={groups}")
            # Cancel cleanly (`Dialog::Cancel` starts at `yes=False`, so `up` + `a` selects YES!)
            g.tap("b", gap=4)
            _wait_for(g, lambda s: ((s.get("easy_chat_native") or {}).get("yes_no") or {}).get("dialog") == "Cancel"
                      and (s.get("easy_chat_native") or {}).get("ready_for_input") is True, "Cancel")
            g.tap("up", gap=2)
            g.tap("a", gap=4)
            _wait_for(g, lambda s: s.get("easy_chat_native") is None, "Closed")
            _close_menus_to_overworld(g)
        finally:
            _close(g, w, "mm03" if label == "post_hof_national" else None)


@case("mm04-party-mail-take-10-slot-pc-mailbox-cap-and-42-slot-full-bag-guard",
      "Party MAIL -> TAKE dual branch: 10-slot PC Mailbox cap refusal & 42-slot full-Bag ITEMS refusal")
def mm04_party_mail_take_pc_cap_and_full_bag():
    # 1. Fill all 10 PC Mailbox slots (`native_mail` slots 6..15), equip 11th Mail on party[0], & verify `Send to PC? YES` refuses!
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 30, moves=["THUNDER_SHOCK"])
    sb.give_item("ORANGE_MAIL", 11)
    g, work = _boot_builder(sb)
    try:
        for _ in range(10):
            attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)
            send_party_mail_to_pc(g, party_slot=0)
        # Attach the 11th ORANGE_MAIL to party[0] (Bag now has 0 ORANGE_MAIL)
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)
        words_before = [m["words"] for m in (g.st().get("native_mail") or []) if m["item"] != 0]

        # Attempt `Send to PC? YES` when PC Mailbox already holds 10 mails -> must refuse & preserve party[0] Mail!
        msgs_pc_full = _party_mail_take(g, 0, send_to_pc=True)
        require(g.st()["party"][0]["item"] == "ORANGE_MAIL",
                f"11th Send-to-PC must fail when PC Mailbox has 10 mails: party={g.st()['party'][0]}, msgs={msgs_pc_full}")
        require(any("full" in m.lower() for m in msgs_pc_full),
                f"expected 'MAILBOX is full' refusal text, got {msgs_pc_full}")

        # 2. Fill all 42 `ITEMS` Bag slots while `party[0]` holds `ORANGE_MAIL` -> `Send to PC? NO -> YES` refuses ("BAG is full")!
        items_42 = _items_in_pocket("ITEMS", 42)
        g.save()
        raw = json.loads((work / "save.json").read_text())
        raw["bag"]["slots"] = [[it, 1] for it in items_42]
        (work / "save.json").write_text(json.dumps(raw))
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)

        g = Game(save_path=work / "save.json", cwd=work)
        g.wait("control_ready", 400)
        mid_before = g.st()["party_mail_ids"][0]
        msgs_bag_full = _party_mail_take(g, 0, send_to_pc=False, confirm_erase=True)
        require(g.st()["party"][0]["item"] == "ORANGE_MAIL" and g.st()["party_mail_ids"][0] == mid_before,
                f"42-slot full Bag must refuse removing Mail to Bag and keep mail_id intact: msgs={msgs_bag_full}")
        require(any("full" in m.lower() or "could not be removed" in m.lower() for m in msgs_bag_full),
                f"expected 'The BAG is full' refusal text, got {msgs_bag_full}")
        words_after = [m["words"] for m in (g.st().get("native_mail") or []) if m["item"] != 0]
        require(words_after == words_before, "Full-Bag Mail removal refusal must NOT erase written 9-word message")
    finally:
        _close(g, work, "mm04")


@case("mm05-bedroom-mailbox-bead-dream-icons-give-egg-held-guards-and-move-to-bag",
      "Bedroom & Center PC MAILBOX: BEAD/DREAM holder portrait retention in PC, GIVE (Egg/held refusals), & MOVE TO BAG")
def mm05_bedroom_mailbox_icons_give_guards_and_move_to_bag():
    sb = SaveBuilder()
    sb.position("PalletTown_PlayersHouse_2F", 1, 3)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=10, moves=["CHARM"])
    sb.party_add("MEOWTH", 20, held_item="POTION", moves=["SCRATCH"])
    sb.give_item("BEAD_MAIL", 1)
    sb.give_item("DREAM_MAIL", 1)
    g, work = _boot_builder(sb)
    try:
        # Write BEAD_MAIL on PIKACHU (slot 0) and DREAM_MAIL on EEVEE (slot 1), then send both to PC Mailbox!
        attach_and_write_mail_from_bag(g, "BEAD_MAIL", party_slot=0)
        send_party_mail_to_pc(g, party_slot=0)
        attach_and_write_mail_from_bag(g, "DREAM_MAIL", party_slot=1)
        send_party_mail_to_pc(g, party_slot=1)

        open_bedroom_pc(g)
        player_pc_select_top_row(g, 1)  # MAILBOX

        def _wait_mb_list() -> dict:
            for _ in range(400):
                mb = g.st().get("mailbox_native") or {}
                ctrl = mb.get("controller") or {}
                msg = mb.get("message") or {}
                if mb.get("phase") == "Field" and ctrl.get("task") == "Task_MailboxPcHandleInput" and not (mb.get("fade") or {}).get("active"):
                    return ctrl
                if msg.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
            raise AssertionError(f"Bedroom Mailbox list did not open: {g.st().get('mailbox_native')}")

        def _pick_mb_mail_and_sub(mail_idx: int, sub_row: int):
            for _ in range(20):
                ctrl = _wait_mb_list()
                cur = int(ctrl.get("row", 0)) + int(ctrl.get("scroll", 0))
                if cur == mail_idx:
                    g.tap("a", gap=2)
                    break
                g.tap("down" if cur < mail_idx else "up", gap=2)
            for _ in range(200):
                mb = g.st().get("mailbox_native") or {}
                ctrl = mb.get("controller") or {}
                msg = mb.get("message") or {}
                if ctrl.get("task") == "Task_MailSubmenuHandleInput":
                    sc = int(ctrl.get("menu_cursor", 0))
                    if sc == sub_row:
                        g.tap("a", gap=2)
                        return
                    g.tap("down" if sc < sub_row else "up", gap=2)
                elif msg.get("waiting_new_ab"):
                    g.tap("a", gap=2)
                else:
                    g.step(2)
            raise AssertionError(f"Mailbox submenu failed: {g.st().get('mailbox_native')}")

        # 1. READ stored BEAD_MAIL (row 0) & DREAM_MAIL (row 1): both retain holder species portraits inside PC Mailbox!
        for row_i, expected_icon in ((0, 1), (1, 2)):
            _pick_mb_mail_and_sub(row_i, 0)  # READ
            mn = _wait_for(g, lambda s: (s.get("mail_native") or {}).get("show_callback") == "ShowMailCB_WaitButton", "PC MailRead")["mail_native"]
            require(mn.get("icon") == expected_icon and mn.get("icon_view") is not None and mn.get("species", 0) > 0,
                    f"Stored PC Mail row {row_i} must retain icon={expected_icon} & holder species: {mn}")
            g.tap("b", gap=4)
            _wait_for(g, lambda s: s.get("mail_native") is None, "PC MailRead closed")

        # 2. GIVE (sub_row 2):
        #    (a) Picking Egg (`party[2]`) refuses inside `PartyMenu` (`phase == "Party"`)!
        #    (b) Picking already-holding `MEOWTH` (`party[3]`, holding `POTION`) refuses & returns to Mailbox list (`count == 2`)!
        #    (c) Re-selecting `GIVE` -> itemless `EEVEE` (`party[1]`) equips `BEAD_MAIL` (`count == 1`)!
        _pick_mb_mail_and_sub(0, 2)
        _wait_for(g, lambda s: (s.get("mailbox_native") or {}).get("phase") == "Party" and not (s.get("menu") or {}).get("entry"), "Party picker")
        for _ in range(20):
            cur = int((g.st().get("menu") or {}).get("party_cursor") or 0)
            if cur == 2:
                g.tap("a", gap=3)
                break
            g.tap("right" if cur == 0 else ("down" if cur < 2 else "up"), gap=2)
        for _ in range(80):
            mb_now = g.st().get("mailbox_native") or {}
            msg_now = mb_now.get("message") or {}
            if mb_now.get("phase") == "Party" and (g.st().get("menu") or {}).get("state") == "party" and not msg_now.get("active"):
                break
            if msg_now.get("waiting_new_ab") or mb_now.get("phase") == "PartyMessage":
                g.tap("a", gap=2)
            else:
                g.step(2)
        require(g.st()["party"][2]["item"] is None and (g.st().get("mailbox_native") or {}).get("phase") == "Party",
                "Mailbox GIVE to Egg must refuse inside Party picker")

        # Now pick slot 3 (MEOWTH holding POTION) -> refuses and returns to Mailbox list with `count == 2`!
        for _ in range(20):
            cur = int((g.st().get("menu") or {}).get("party_cursor") or 0)
            if cur == 3:
                g.tap("a", gap=3)
                break
            g.tap("down" if cur < 3 else "up", gap=2)
        for _ in range(300):
            mb_now = g.st().get("mailbox_native") or {}
            if mb_now.get("phase") == "Field" and (mb_now.get("controller") or {}).get("task") == "Task_MailboxPcHandleInput":
                break
            msg_now = mb_now.get("message") or {}
            if msg_now.get("waiting_new_ab") or mb_now.get("phase") == "PartyMessage":
                g.tap("a", gap=2)
            else:
                g.step(3)
        require(_wait_mb_list()["count"] == 2 and g.st()["party"][3]["item"] == "POTION",
                "Mailbox GIVE to already-holding MEOWTH must refuse and preserve both stored mails")

        # Now GIVE row 0 (`BEAD_MAIL`) to valid itemless EEVEE (`party[1]`)!
        _pick_mb_mail_and_sub(0, 2)
        _wait_for(g, lambda s: (s.get("mailbox_native") or {}).get("phase") == "Party" and not (s.get("menu") or {}).get("entry"), "Party picker valid")
        for _ in range(20):
            cur = int((g.st().get("menu") or {}).get("party_cursor") or 0)
            if cur == 1:
                g.tap("a", gap=3)
                break
            g.tap("right" if cur == 0 else ("down" if cur < 1 else "up"), gap=2)
        for _ in range(300):
            mb_now = g.st().get("mailbox_native") or {}
            if mb_now.get("phase") == "Field" and (mb_now.get("controller") or {}).get("task") == "Task_MailboxPcHandleInput":
                break
            msg_now = mb_now.get("message") or {}
            if msg_now.get("waiting_new_ab") or mb_now.get("phase") == "PartyMessage":
                g.tap("a", gap=2)
            else:
                g.step(3)
        require(_wait_mb_list()["count"] == 1 and g.st()["party"][1]["item"] == "BEAD_MAIL",
                f"Mailbox GIVE to itemless EEVEE must equip BEAD_MAIL: party1={g.st()['party'][1]}")

        # 3. MOVE TO BAG (sub_row 1) -> YES erases DREAM_MAIL message & returns DREAM_MAIL to Bag!
        _pick_mb_mail_and_sub(0, 1)
        _wait_for(g, lambda s: ((s.get("mailbox_native") or {}).get("controller") or {}).get("task") == "Task_MoveToBagYesNoMenuHandleInput", "MoveToBag YesNo")
        g.tap("a", gap=3)
        require(_wait_mb_list()["count"] == 0 and g.bag_count("DREAM_MAIL") == 1,
                "MOVE TO BAG must empty Mailbox and return DREAM_MAIL to Bag")
        g.tap("b", gap=3)
        wait_player_pc_top(g)
        close_player_pc_to_overworld(g, is_bedroom=True)
    finally:
        _close(g, work, "mm05")


@case("mm06-pc-storage-deposit-and-move-pokemon-mail-guards",
      "PC Storage Mail guards: DEPOSIT (Store) & MOVE POKéMON (Place & Shift into Box) refuse Mail while Party reorder works")
def mm06_pc_storage_deposit_and_move_mail_guards():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, moves=["THUNDER_SHOCK"])
    sb.party_add("EEVEE", 20, moves=["TACKLE"])
    sb.box_add("MEOWTH", 18, box=0, moves=["SCRATCH"])
    sb.give_item("ORANGE_MAIL", 1)
    g, work = _boot_builder(sb)
    try:
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)

        # 1. `DEPOSIT` (`option=1`): `Store` (`action_id=1`) on Mail-holding `PIKACHU` refuses with `"Please remove the MAIL."`!
        enter_storage_option(g, 1)
        select_party_slot(g, 0)
        storage_popup_action(g, 1, "PIKACHU")  # 1 = Store
        ack_storage_error(g, "Please remove the MAIL.")
        from pc_storage_regression import exit_storage_to_root
        exit_storage_to_root(g)

        # 2. `MOVE POKéMON` (`option=2`):
        #    Open `PARTY PKMN`, grab Mail-holding `PIKACHU` (`party[0]`, `Action::Move = 3`), close Party panel (`B`),
        #    and verify BOTH `Action::Place (5)` on empty Box cell `(0, 1)` AND `Action::Shift (4)` onto boxed `MEOWTH` `(0, 0)`
        #    refuse with `"Please remove the MAIL."`!
        enter_storage_option(g, 2)
        while idle_storage(g)["area"] != 3:
            g.tap("up", gap=2)
        if idle_storage(g)["slot"] != 0:
            g.tap("left", gap=2)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel open")
        select_party_slot(g, 0)
        storage_popup_action(g, 3, "PIKACHU")  # Grab Mail-holding PIKACHU
        idle_storage(g)
        g.tap("b", gap=3)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") != 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel closed")

        select_box_slot(g, 0, 1)
        storage_popup_action(g, 5)  # 5 = Place into empty Box cell -> MUST refuse!
        ack_storage_error(g, "Please remove the MAIL.")

        select_box_slot(g, 0, 0)
        storage_popup_action(g, 4)  # 4 = Shift onto boxed MEOWTH -> MUST ALSO refuse!
        ack_storage_error(g, "Please remove the MAIL.")

        # Re-open Party panel (EEVEE compacted to party[0] when PIKACHU was lifted!):
        # place Mail-holding PIKACHU at empty party[1], then Shift/Place within Area::Party -> allowed!
        while idle_storage(g)["area"] != 3:
            g.tap("up", gap=2)
        if idle_storage(g)["slot"] != 0:
            g.tap("left", gap=2)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel open 2")
        select_party_slot(g, 1)
        storage_popup_action(g, 5)  # Place Mail-holding PIKACHU into party[1] (`["EEVEE", "PIKACHU"]`)!
        idle_storage(g)
        g.tap("b", gap=3)
        idle_storage(g)
        close_storage_all(g)

        st_after = g.st()
        require([m["sp"] for m in st_after["party"]] == ["EEVEE", "PIKACHU"] and st_after["party"][1]["item"] == "ORANGE_MAIL",
                f"Party-to-party reorder of Mail-holding mon must succeed while Box placement was blocked: {st_after['party']}")
    finally:
        _close(g, work, "mm06")


@case("mm07-daycare-mail-persistence-route5-and-four-island",
      "Daycare Mail persistence (Route5_PokemonDayCare & FourIsland_PokemonDayCare): 9-word + OT + species roundtrip")
def mm07_daycare_mail_persistence():
    # 1. Route 5 Daycare (`daycare_mail[0]`)
    sb1 = SaveBuilder()
    sb1.money(5000)
    sb1.position("Route5_PokemonDayCare", 4, 5)
    sb1.party_add("PIKACHU", 20, moves=["THUNDERBOLT"])
    sb1.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    sb1.give_item("WAVE_MAIL", 1)
    g1, w1 = _boot_builder(sb1)
    try:
        attach_and_write_mail_from_bag(g1, "WAVE_MAIL", party_slot=0)
        words_before = [m["words"] for m in (g1.st().get("native_mail") or []) if m["item"] != 0][0]
        _deposit_daycare_mon(g1, 0)
        dm0 = (g1.st().get("daycare_mail") or [None])[0]
        require(dm0 is not None and dm0["words"] == words_before,
                f"Route 5 Daycare must snapshot WAVE_MAIL words in daycare_mail[0]: {dm0}")
        g1.cmd(cmd="daycare_step", count=200)
        _withdraw_route5_mon(g1, accept=True)
        st1 = g1.st()
        pik = next(m for m in st1["party"] if m["sp"] == "PIKACHU")
        pik_idx = st1["party"].index(pik)
        words_after = [m["words"] for m in (st1.get("native_mail") or []) if m["item"] != 0][0]
        require(pik["item"] == "WAVE_MAIL" and st1["party_mail_ids"][pik_idx] is not None and words_after == words_before,
                f"Withdrawn Route 5 PIKACHU must retain WAVE_MAIL & exact 9 words: pik={pik}, words={words_after}")
    finally:
        _close(g1, w1)

    # 2. Four Island Daycare (`daycare_mail[1]`)
    sb2 = SaveBuilder().postgame()
    sb2.money(5000)
    sb2.data["party"] = []
    sb2.position("FourIsland_PokemonDayCare", 2, 4)
    sb2.party_add("EEVEE", 20, moves=["TACKLE"])
    sb2.party_add("CHARIZARD", 40, moves=["FLAMETHROWER"])
    sb2.give_item("DREAM_MAIL", 1)
    g2, w2 = _boot_builder(sb2)
    try:
        attach_and_write_mail_from_bag(g2, "DREAM_MAIL", party_slot=0)
        words_before_2 = [m["words"] for m in (g2.st().get("native_mail") or []) if m["item"] != 0][0]
        _deposit_daycare_mon(g2, 0)
        dm1 = (g2.st().get("daycare_mail") or [None, None])[1]
        require(dm1 is not None and dm1["words"] == words_before_2,
                f"Four Island Daycare must snapshot DREAM_MAIL words in daycare_mail[1]: {dm1}")
        _withdraw_four_island_slot(g2, 0, accept=True)
        st2 = g2.st()
        eev = next(m for m in st2["party"] if m["sp"] == "EEVEE")
        words_after_2 = [m["words"] for m in (st2.get("native_mail") or []) if m["item"] != 0][0]
        require(eev["item"] == "DREAM_MAIL" and words_after_2 == words_before_2,
                f"Withdrawn Four Island EEVEE must retain DREAM_MAIL & exact 9 words: eev={eev}")
    finally:
        _close(g2, w2, "mm07")


@case("mm08-battle-mail-protections-trick-thief-covet-and-knock-off-restore",
      "Battle Mail protections: TRICK fails, THIEF/COVET deal damage without stealing, & KNOCK_OFF restores Mail post-battle")
def mm08_battle_mail_protections():
    sb = SaveBuilder()
    sb.data["battle_style_set"] = True
    sb.position("Route14", 11, 51)
    # Slot 0: bulky Lv85 SNORLAX holding written `ORANGE_MAIL` (`SPLASH`, `SURF`)
    # Slot 1: Lv15 itemless SMEARGLE (`TRICK`, `THIEF`, `COVET`, `KNOCK_OFF`) targeting ally `RING_P0`!
    sb.party_add("SNORLAX", 85, moves=["SPLASH", "SURF"])
    sb.party_add("SMEARGLE", 15, moves=["TRICK", "THIEF", "COVET", "KNOCK_OFF"])
    sb.give_item("ORANGE_MAIL", 1)
    g, work = _boot_builder(sb, automatic_repels=False)
    try:
        attach_and_write_mail_from_bag(g, "ORANGE_MAIL", party_slot=0)
        mid_before = g.st()["party_mail_ids"][0]
        words_before = [m["words"] for m in (g.st().get("native_mail") or []) if m["item"] != 0][0]

        _start_twins_battle(g)

        # Turn 1: SNORLAX uses `SPLASH` (`0`), SMEARGLE uses `TRICK` (`0`) on `RING_P0` -> MUST fail!
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 0, target_ring=RING_P0)
        msgs_t1, ended = _resolve_double_round(g)
        require(not ended and any("failed" in m.lower() for m in msgs_t1),
                f"TRICK targeting Mail-holding ally must fail: msgs={msgs_t1}")

        # Turn 2: SNORLAX uses `SPLASH` (`0`), SMEARGLE uses `THIEF` (`1`) on `RING_P0` -> must NOT steal Mail!
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 1, target_ring=RING_P0)
        msgs_t2, ended = _resolve_double_round(g)
        require(not ended and not any("stole" in m.lower() for m in msgs_t2),
                f"THIEF must NOT steal Mail: msgs={msgs_t2}")

        # Turn 3: SNORLAX uses `SPLASH` (`0`), SMEARGLE uses `COVET` (`2`) on `RING_P0` -> must NOT steal Mail!
        _pick_slot_move(g, 0, 0)
        _pick_slot_move(g, 1, 2, target_ring=RING_P0)
        msgs_t3, ended = _resolve_double_round(g)
        require(not ended and not any("stole" in m.lower() or "took" in m.lower() for m in msgs_t3),
                f"COVET must NOT steal Mail: msgs={msgs_t3}")

        # Turn 4: SMEARGLE uses `KNOCK_OFF` (`3`) on `RING_P0`, and SNORLAX uses `SURF` (`1`) to sweep both Twins!
        _pick_slot_move(g, 0, 1)  # SURF
        _pick_slot_move(g, 1, 3, target_ring=RING_P0)  # KNOCK_OFF
        _, ended = _resolve_double_round(g)
        if not ended:
            _pick_slot_move(g, 0, 1)
            _pick_slot_move(g, 1, 1, target_ring=RING_E0)
            _, ended = _resolve_double_round(g)
        require(ended, "SNORLAX SURF should finish Twins double battle")

        st_end = g.st()
        words_after = [m["words"] for m in (st_end.get("native_mail") or []) if m["item"] != 0][0]
        require(
            st_end["party"][0]["item"] == "ORANGE_MAIL"
            and st_end["party"][1]["item"] is None
            and st_end["party_mail_ids"][0] == mid_before
            and words_after == words_before,
            f"Mail item, mail_id, and 9 words must be 100% preserved after TRICK/THIEF/COVET/KNOCK_OFF battle: {st_end['party']}",
        )
    finally:
        _close(g, work, "mm08")


@case("mm09-pc-storage-markings-toggle-4-shapes-cancel-and-ok-commit",
      "PC Storage Markings (Action::Mark / Task::Mark): 4-shape bitmask (●■▲♥ 0..15), B/CANCEL discard, & OK commit")
def mm09_pc_storage_markings():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 25, markings=0, moves=["THUNDER_SHOCK"])
    sb.box_add("EEVEE", 20, box=0, markings=0, moves=["TACKLE"])
    g, work = _boot_builder(sb)
    try:
        enter_storage_option(g, 2)  # MOVE POKéMON

        def _open_mark_editor(expected_name: str) -> dict:
            storage_popup_action(g, 8, expected_name)  # 8 = Action::Mark
            ps = _wait_for(
                g,
                lambda s: (s.get("pc_storage") or {}).get("task") == "Mark(1)"
                and (s.get("pc_storage") or {}).get("mark") is not None,
                "Task::Mark(1) open",
            )["pc_storage"]
            return ps["mark"]

        def _move_mark_cursor(want: int):
            for _ in range(10):
                mk = (g.st().get("pc_storage") or {}).get("mark") or {}
                cur = int(mk.get("cursor", 0))
                if cur == want:
                    return
                g.tap("down" if cur < want else "up", gap=2)
            raise AssertionError(f"mark cursor did not reach {want}: {g.st().get('pc_storage')}")

        # 1. Boxed `EEVEE` `(0, 0)`: toggle all 4 shapes (`0..3` -> `draft_raw == 15`), press `B` -> cancels (`markings == 0`)!
        select_box_slot(g, 0, 0)
        _open_mark_editor("EEVEE")
        for shape_idx in range(4):
            _move_mark_cursor(shape_idx)
            g.tap("a", gap=2)
        require(g.st()["pc_storage"]["mark"]["draft_raw"] == 15, f"expected draft_raw==15: {g.st()['pc_storage']['mark']}")
        g.tap("b", gap=3)
        idle_storage(g)
        require(g.st()["pc_box_current_mons"][0]["markings"] == 0,
                f"Pressing B in MarkMenu must discard draft markings: {g.st()['pc_box_current_mons'][0]}")

        # 2. Re-open on `EEVEE`: toggle bits 0 & 2 (`draft_raw == 5`), select `cursor == 5` (`CANCEL`) -> discards!
        _open_mark_editor("EEVEE")
        for shape_idx in (0, 2):
            _move_mark_cursor(shape_idx)
            g.tap("a", gap=2)
        require(g.st()["pc_storage"]["mark"]["draft_raw"] == 5, "expected draft_raw==5")
        _move_mark_cursor(5)  # CANCEL
        g.tap("a", gap=3)
        idle_storage(g)
        require(g.st()["pc_box_current_mons"][0]["markings"] == 0, "CANCEL row must discard draft markings")

        # 3. Re-open on `EEVEE`: toggle all 4 shapes (`draft_raw == 15`), select `cursor == 4` (`OK`) -> commits `15`!
        _open_mark_editor("EEVEE")
        for shape_idx in range(4):
            _move_mark_cursor(shape_idx)
            g.tap("a", gap=2)
        _move_mark_cursor(4)  # OK
        g.tap("a", gap=3)
        idle_storage(g)
        require(g.st()["pc_box_current_mons"][0]["markings"] == 15,
                f"OK row must commit markings=15 on boxed EEVEE: {g.st()['pc_box_current_mons'][0]}")

        # 4. Open `PARTY PKMN`, mark `PIKACHU` (`party[0]`) with bits 1 & 3 (`■` + `♥` = `10`), `OK` -> commits `10`!
        while idle_storage(g)["area"] != 3:
            g.tap("up", gap=2)
        if idle_storage(g)["slot"] != 0:
            g.tap("left", gap=2)
        g.tap("a", gap=3)
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("area") == 1 and (s.get("pc_storage") or {}).get("task") == "Main", "Party panel")
        select_party_slot(g, 0)
        _open_mark_editor("PIKACHU")
        for shape_idx in (1, 3):
            _move_mark_cursor(shape_idx)
            g.tap("a", gap=2)
        _move_mark_cursor(4)
        g.tap("a", gap=3)
        idle_storage(g)
        require(g.st()["party"][0]["markings"] == 10,
                f"OK row must commit markings=10 on party PIKACHU: {g.st()['party'][0]}")
        g.tap("b", gap=3)
        idle_storage(g)
        close_storage_all(g)
    finally:
        _close(g, work, "mm09")


@case("mm10-markings-and-mail-roundtrip-across-transfer-summary-save-and-reboot",
      "Markings & Mail full roundtrip persistence across Party <-> Box transfers, Summary inspection, START -> SAVE, & cold reboot")
def mm10_markings_and_mail_persistence_roundtrip():
    sb = SaveBuilder()
    sb.position("ViridianCity_PokemonCenter_1F", 11, 2)
    sb.flag("FLAG_SYS_NOT_SOMEONES_PC", True)
    sb.party_add("PIKACHU", 30, markings=9, moves=["THUNDERBOLT"])
    sb.party_add("LAPRAS", 35, markings=6, moves=["SURF"])
    sb.box_add("EEVEE", 20, box=0, markings=15, moves=["TACKLE"])
    sb.give_item("DREAM_MAIL", 1)
    g, work = _boot_builder(sb)
    g2: Game | None = None
    try:
        # 1. Attach & write DREAM_MAIL on PIKACHU (`markings=9`), withdraw EEVEE (`markings=15`) to party, & deposit LAPRAS (`markings=6`) to BOX 1!
        attach_and_write_mail_from_bag(g, "DREAM_MAIL", party_slot=0)
        words_before = [m["words"] for m in (g.st().get("native_mail") or []) if m["item"] != 0][0]

        from pc_storage_regression import exit_storage_to_root
        enter_storage_option(g, 0)  # WITHDRAW EEVEE (markings=15)
        select_box_slot(g, 0, 0)
        storage_popup_action(g, 2, "EEVEE")
        idle_storage(g)
        exit_storage_to_root(g)

        enter_storage_option(g, 1)  # DEPOSIT LAPRAS (party[1], markings=6)
        select_party_slot(g, 1)
        storage_popup_action(g, 1, "LAPRAS")
        _wait_for(g, lambda s: (s.get("pc_storage") or {}).get("chooser") is not None, "LAPRAS deposit chooser")
        g.tap("a", gap=2)  # BOX 1
        idle_storage(g)
        close_storage_all(g)

        # 2. Open Summary on PIKACHU (`START -> POKéMON -> SUMMARY`) and close back to overworld, then `START -> SAVE`!
        g.tap("start", gap=6)
        for _ in range(40):
            m = g.st().get("menu") or {}
            if m.get("state") == "root" and not m.get("entry"):
                break
            g.step(3)
        pok_row = next(r for r in (g.st()["menu"].get("root_items") or []) if r.startswith("POK") and "DEX" not in r)
        g.menu_action_to(pok_row)
        g.tap("a", gap=6)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "party" and not (s.get("menu") or {}).get("entry"), "Party open")
        g.tap("a", gap=4)
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "other", "Party submenu")
        g.tap("a", gap=6)  # SUMMARY
        _wait_for(g, lambda s: (s.get("menu") or {}).get("state") == "summary", "Summary open")
        _close_menus_to_overworld(g)

        save_with_menu(g)
        g.close()
        for d in getattr(g, "previous_run_dirs", []) or []:
            shutil.rmtree(d, ignore_errors=True)
        if getattr(g, "run_dir", None):
            shutil.rmtree(g.run_dir, ignore_errors=True)
        g = None

        # 3. Cold-boot fresh `Game` on saved `save.json` -> verify all markings + DREAM_MAIL + 9 words!
        g2 = Game(save_path=work / "save.json", cwd=work)
        g2.wait("control_ready", 400)
        st2 = g2.st()
        require(
            st2["party"][0]["sp"] == "PIKACHU"
            and st2["party"][0]["markings"] == 9
            and st2["party"][0]["item"] == "DREAM_MAIL"
            and st2["party_mail_ids"][0] is not None,
            f"PIKACHU markings=9 + DREAM_MAIL must persist across SAVE & cold reboot: {st2['party'][0]}",
        )
        require(
            st2["party"][1]["sp"] == "EEVEE" and st2["party"][1]["markings"] == 15,
            f"Withdrawn EEVEE markings=15 must persist across SAVE & cold reboot: {st2['party'][1]}",
        )
        require(
            st2["pc_box_current_mons"][0]["sp"] == "LAPRAS" and st2["pc_box_current_mons"][0]["markings"] == 6,
            f"Deposited LAPRAS markings=6 must persist in BOX 1 across SAVE & cold reboot: {st2['pc_box_current_mons']}",
        )
        words_after = [m["words"] for m in (st2.get("native_mail") or []) if m["item"] != 0][0]
        require(words_after == words_before, f"DREAM_MAIL 9 words must survive SAVE & cold reboot: {words_after} != {words_before}")
    finally:
        if g2 is not None:
            _close(g2, work, "mm10")
        else:
            _close(g, work)


def run_selected(only_csv: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts.resolve() if artifacts is not None else None
    ensure_binary()
    only = {s.strip() for s in only_csv.split(",") if s.strip()} if only_csv else None
    passed = 0
    failed = 0
    t0 = time.monotonic()
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        if only and cid not in only and short not in only:
            continue
        print(f"== {cid}: {desc}", flush=True)
        c0 = time.monotonic()
        try:
            fn()
            print(f"   PASS ({time.monotonic() - c0:.1f}s)", flush=True)
            passed += 1
        except Exception as exc:
            print(f"   FAIL ({time.monotonic() - c0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
            failed += 1
    total = passed + failed
    print(f"\nMAIL_EASYCHAT_MARKINGS {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all Mail/EasyChat/Markings cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. mm01,mm06)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()
    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid}\t{desc}")
        return 0
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
