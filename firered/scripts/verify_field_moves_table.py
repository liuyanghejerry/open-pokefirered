#!/usr/bin/env python3
"""Verify the party page's field-move table against pret/pokefirered.

The twelve rows the field party page offers (`SetPartyMonFieldSelectionActions`,
src/party_menu.c:2963-2988) and everything they print are the ROM's own tables:

  src/data/party_menu.h:1156-1182   sFieldMoves[] + sFieldMoveCursorCallbacks[]
                                    (the SetUpFieldMove_* each row calls and the
                                    PARTY_MSG_* it refuses with)
  include/constants/party_menu.h    FIELD_MOVE_* / PARTY_MSG_* ids
  src/party_menu.c:3905-3990        CursorCB_FieldMove (the badge gate and the
                                    three arms this milestone built)
  src/strings.c                     gText_* behind every PARTY_MSG_*

This script re-parses those sources and compares them, row by row, with the
port's own tables — `crates/firered-data/src/party_menu.rs` (the move list, the
message lines, the badge mapping) and the `field_move_from_party` arms in
`crates/firered-app/src/game/field_moves.rs`. It is a *source* comparison (no emulator): the
frame-level oracle for the party page lives in scripts/visual_oracle.py
(`field_party` / `field_party_menu`), and this pins the data those frames sit
on. Exit 1 on any diff.

Usage:
  verify_field_moves_table.py [decomp_repo] [--calibrate]

`--calibrate` breaks the data on purpose (the ROM's `gText_CantSurfHere` and the
FLY arm's message) and requires the comparison to catch both — a check that the
checks are live.
"""

import argparse
import os
import re
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parent.parent
DATA_RS = WORKSPACE / "crates/firered-data/src/party_menu.rs"
FIELD_MOVES_RS = WORKSPACE / "crates/firered-app/src/game/field_moves.rs"
SURF_RS = WORKSPACE / "crates/firered-app/src/game/surf.rs"
DEFAULT_DECOMP_REPO = next(
    (
        str(p)
        for p in (
            Path(os.environ["POKEFIRERED"]) if "POKEFIRERED" in os.environ else None,
            WORKSPACE.parent / "tmp" / "story-branches" / "reference",
            Path.home() / "develop" / "pokefirered",
            Path("/Users/liuyanghe02/develop/pokefirered"),
        )
        if p is not None and p.exists()
    ),
    "/Users/liuyanghe02/develop/pokefirered",
)

# [PARTY_MSG_X] = gText_Y — the ROM's own line each refusal prints
MSG_CONST = {
    "PARTY_MSG_NOTHING_TO_CUT": "gText_NothingToCut",
    "PARTY_MSG_CANT_SURF_HERE": "gText_CantSurfHere",
    "PARTY_MSG_ALREADY_SURFING": "gText_AlreadySurfing",
    "PARTY_MSG_CURRENT_TOO_FAST": "gText_CurrentIsTooFast",
    "PARTY_MSG_ENJOY_CYCLING": "gText_EnjoyCycling",
    "PARTY_MSG_ALREADY_IN_USE": "gText_InUseAlready_PM",
    "PARTY_MSG_CANT_USE_HERE": "gText_CantUseHere",
    "PARTY_MSG_NOT_ENOUGH_HP": "gText_NotEnoughHp",
}
# …and the flag line the badge gate prints (a gText_*, not a PARTY_MSG_*).
BADGE_MSG = "gText_CantUseUntilNewBadge"
# The port's constants for the above, as `crates/firered-data/src/party_menu.rs`
# names them. (The lines themselves are compared, not just the names.)
PORT_MSG = {
    "PARTY_MSG_NOTHING_TO_CUT": "NOTHING_TO_CUT",
    "PARTY_MSG_CANT_SURF_HERE": "CANT_SURF_HERE",
    "PARTY_MSG_ALREADY_SURFING": "ALREADY_SURFING",
    "PARTY_MSG_CURRENT_TOO_FAST": "CURRENT_TOO_FAST",
    "PARTY_MSG_ENJOY_CYCLING": "ENJOY_CYCLING",
    "PARTY_MSG_ALREADY_IN_USE": "ALREADY_IN_USE",
    "PARTY_MSG_CANT_USE_HERE": "CANT_USE_HERE",
    "PARTY_MSG_NOT_ENOUGH_HP": "NOT_ENOUGH_HP",
}
PORT_BADGE_MSG = "CANT_USE_UNTIL_BADGE"
# Each row's refusal as `field_move_from_party` spells it out (the arms live in
# crates/firered-app/src/game/field_moves.rs; SURF's four-way choice is its own function,
# DisplayCantUseSurfMessage, src/party_menu.c:4079-4096).
#   move -> (expected identifiers inside its arm, why)
ARM_REFUSALS = {
    "FLASH": (["ALREADY_IN_USE", "CANT_USE_HERE"], "gText_InUseAlready_PM / gText_CantUseHere"),
    "CUT": (["NOTHING_TO_CUT"], "gText_NothingToCut"),
    "FLY": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "STRENGTH": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "SURF": (
        ["ALREADY_SURFING", "CURRENT_TOO_FAST", "ENJOY_CYCLING", "CANT_SURF_HERE"],
        "DisplayCantUseSurfMessage's four",
    ),
    "ROCK_SMASH": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "WATERFALL": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "TELEPORT": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "DIG": (["CANT_USE_HERE"], "gText_CantUseHere"),
    "MILK_DRINK": (["NOT_ENOUGH_HP"], "gText_NotEnoughHp"),
    "SOFT_BOILED": (["NOT_ENOUGH_HP"], "gText_NotEnoughHp"),
    # SWEET_SCENT never refuses (src/fldeff_sweetscent.c:26-32).
}

DIFFS = []


def diff(row, what, want, got):
    DIFFS.append(f"  {row:<12} {what:<22} rom={want!r} port={got!r}")


def c_lines(text):
    """One `name[] = _("…")` literal per name, with the printer's escapes kept."""
    out = {}
    for name, body in re.findall(
        r'(\w+)\[\]\s*=\s*_\("((?:[^"\\]|\\.)*)"\)', text
    ):
        out[name] = body
    return out


# The port writes two of the ROM's bytes as source escapes: the charmap's
# `‥` glyph and the printer control codes. Those are representations of the
# same line, so the comparison normalises them (`{PAUSE_UNTIL_PRESS}` is the
# ROM's "wait for a press here": the port's party page waits the same way,
# docs/regression-m847).
ESCAPES = {"\\u{2025}": "\u2025", "\\u{2019}": "\u2019"}
CONTROL = re.compile(r"\{[A-Z_0-9]+\}")


def normalise(line):
    for rust, char in ESCAPES.items():
        line = line.replace(rust, char)
    return CONTROL.sub("", line)


def port_consts(text):
    """`pub const NAME: &str = "…";` (the port writes the printer's escapes)."""
    out = {}
    for name, body in re.findall(r'pub const (\w+): &str = "((?:[^"\\]|\\.)*)";', text):
        out[name] = body
    return out


def parse_rom(decomp: Path):
    consts = (decomp / "include/constants/party_menu.h").read_text()
    data_h = (decomp / "src/data/party_menu.h").read_text()
    party_c = (decomp / "src/party_menu.c").read_text()
    strings = (decomp / "src/strings.c").read_text()

    ids = {m: int(v) for m, v in re.findall(r"#define (PARTY_MSG_\w+)\s+(\d+)", consts)}
    field_ids = {m: int(v) for m, v in re.findall(r"#define (FIELD_MOVE_\w+)\s+(\d+)", consts)}
    # sFieldMoves[]: the MOVE_* names in table order (its last entry is the
    # `FIELD_MOVE_END` sentinel, which is not a move).
    body = re.search(r"sFieldMoves\[\]\s*=\s*\{(.*?)\n\};", data_h, re.S).group(1)
    moves = [m for m in re.findall(r"\b(MOVE_\w+)", body) if m != "MOVE_END"]
    # sFieldMoveCursorCallbacks[]: one [FIELD_MOVE_X] = {SetUpFieldMove_Y, PARTY_MSG_Z}.
    body = re.search(
        r"sFieldMoveCursorCallbacks\[\]\s*=\s*\{(.*?)\n\};", data_h, re.S
    ).group(1)
    rows = re.findall(
        r"\[(FIELD_MOVE_\w+)\]\s*=\s*\{(\w+),\s*(PARTY_MSG_\w+)\}", body
    )
    return {
        "moves": moves,
        "rows": rows,
        "ids": ids,
        "field_ids": field_ids,
        "strings": c_lines(strings),
        "gate": re.search(r"if \(fieldMove <= (FIELD_MOVE_\w+)", party_c).group(1),
        "badge_expr": re.search(r"FlagGet\((FLAG_BADGE\d+_GET) \+ fieldMove\)", party_c).group(1),
        "waterfall_msg": re.search(
            r"Text_WallOfWaterCrashingDown::\s*\n\t\.string\s+\"([^\"]*)\"",
            (decomp / "data/scripts/field_moves.inc").read_text(),
        ).group(1),
    }


def parse_port():
    data = DATA_RS.read_text()
    game = FIELD_MOVES_RS.read_text() + "\n" + SURF_RS.read_text()
    body = re.search(r"pub const FIELD_MOVES: \[&str; (\d+)\] = \[(.*?)\];", data, re.S)
    moves = re.findall(r'"(\w+)"', body.group(2))
    # The arm text of each row: from `"NAME" => {` to the next arm.
    fn = re.search(
        r"fn field_move_from_party\(.*?\n(.*?)\n    (?:pub\(super\) )?fn map_allows_teleport_and_fly",
        game,
        re.S,
    ).group(1)
    arms = {}
    for name in moves:
        m = re.search(rf'"{name}"(?: \| "\w+")* => \{{', fn)
        if not m:
            arms[name] = ""
            continue
        rest = fn[m.end():]
        nxt = re.search(r'\n            (?:"\w+"(?: \| "\w+")* => \{|_ => \{\})', rest)
        arms[name] = rest[: nxt.start()] if nxt else rest
    surf_fn = re.search(r"fn cant_use_surf_message\(.*?\n    \}", game, re.S).group(0)
    return {
        "count": int(body.group(1)),
        "moves": moves,
        "msgs": port_consts(data),
        "arms": arms,
        "surf_fn": surf_fn,
        "hm_count": int(re.search(r"pub const HM_FIELD_MOVES: usize = (\d+);", data).group(1)),
        "badge_fmt": re.search(
            r'format!\("(FLAG_BADGE\{:02\}_GET)"', data
        ).group(1),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("decomp", nargs="?", type=Path, default=Path(DEFAULT_DECOMP_REPO))
    ap.add_argument("--calibrate", action="store_true",
                    help="break both sides on purpose and require the diffs")
    args = ap.parse_args()
    rom = parse_rom(args.decomp)
    port = parse_port()
    compare(rom, port)
    print(f"{len(port['moves'])} rows checked against {args.decomp}/src/data/party_menu.h")
    print(f"badge gate: fieldMove <= {rom['gate']} -> {rom['badge_expr']} + fieldMove")
    print(f"messages: {len(MSG_CONST)} PARTY_MSG_* lines + the badge line")

    if args.calibrate:
        print("== calibration")
        before = list(DIFFS)
        rom["strings"]["gText_CantSurfHere"] = "No SWIMMING here!"
        port["arms"]["FLY"] = port["arms"]["FLY"].replace("CANT_USE_HERE", "NOTHING_TO_CUT")
        calibration = _calibrate(rom, port)
        DIFFS[:] = before
        if calibration == 2:
            print("   both injected faults caught (rom line + port arm)")
        else:
            print(f"   RESULT: calibration FAILED — {calibration}/2 faults caught")
            return 1

    if DIFFS:
        for line in DIFFS:
            print(line)
        print(f"\nRESULT: {len(DIFFS)} diff(s)")
        return 1
    print("\nRESULT: 0 diffs — the party page's field-move table matches the decompilation")
    return 0


def _calibrate(rom, port) -> int:
    """The number of injected faults the comparison catches."""
    DIFFS.clear()
    compare(rom, port)
    return len(DIFFS)


def compare(rom, port):
    # 1) The twelve rows, in the ROM's own order (setfieldeffectargument style:
    #    `sFieldMoves` is the cursor table's order, and the port copies it).
    if len(rom["moves"]) != port["count"] or len(port["moves"]) != port["count"]:
        diff("table", "row count", len(rom["moves"]), len(port["moves"]))
    for i, (want, got) in enumerate(zip(rom["moves"], port["moves"])):
        if want != f"MOVE_{got}":
            diff(got, f"row {i}", want, f"MOVE_{got}")

    # 2) Every row's (SetUpFieldMove_*, PARTY_MSG_*) pair — the ROM's table
    #    names the setup; the port's arm has to exist and print that message.
    rows = {name: (setup, msg) for name, setup, msg in rom["rows"]}
    for i, move in enumerate(port["moves"]):
        key = [k for k, v in rom["field_ids"].items() if v == i]
        if not key:
            diff(move, "FIELD_MOVE_* id", i, None)
            continue
        key = key[0]
        if key not in rows:
            diff(move, "sFieldMoveCursorCallbacks", key, None)
            continue
        setup, msg = rows[key]
        if move not in ARM_REFUSALS:
            continue
        want_ids, why = ARM_REFUSALS[move]
        arm = port["arms"].get(move, "") + (port["surf_fn"] if move == "SURF" else "")
        for ident in want_ids:
            if ident not in arm:
                diff(move, f"arm prints {ident}", f"{msg} ({why})", "<missing>")

    # 3) The lines themselves: each PARTY_MSG_* the port carries must be the
    #    ROM's own gText_* (the printer escapes included).
    for msg_id, label in MSG_CONST.items():
        want = rom["strings"].get(label)
        got = port["msgs"].get(PORT_MSG[msg_id])
        if want is None:
            diff(msg_id, "strings.c", label, "<not found in the decomp>")
        elif normalise(want) != normalise(got):
            diff(msg_id, f"= {label}", want, got)
    want = rom["strings"].get(BADGE_MSG)
    if normalise(want) != normalise(port["msgs"].get(PORT_BADGE_MSG)):
        diff("badge gate", BADGE_MSG, want, port["msgs"].get(PORT_BADGE_MSG))

    # 4) The badge gate: `fieldMove <= FIELD_MOVE_WATERFALL` and
    #    `FLAG_BADGE01_GET + fieldMove` — the port's HM count and format string.
    hm = rom["field_ids"]["FIELD_MOVE_WATERFALL"] + 1
    if port["hm_count"] != hm:
        diff("badge gate", "HM row count", hm, port["hm_count"])
    if rom["badge_expr"] != port["badge_fmt"].replace("{:02}", "01"):
        diff("badge gate", "flag format", rom["badge_expr"], port["badge_fmt"])


if __name__ == "__main__":
    sys.exit(main())
