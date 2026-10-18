# NORMAL Present base-damage evidence

Reference: `pret/pokefirered` `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
Run `python3 /absolute/path/to/present-damage-native/reproduce.py` with
Python 3 and `cc`; no ROM, checkout, network, Cargo or repository writes.

The 15,272-row trace compiles the complete original CalculateBaseDamage and
item getters. It covers native stages, critical stage bypass, Reflect/burn
integer order, single-battle badges, relevant abilities and held items, plus
explicit diagnostic u16 narrowing and zero-power-override boundaries.

This is the base before Cmd_damagecalc's external critical multiplier,
type/STAB and random damage adjustment. It does not execute accuracy, PP,
chooser, animation, HP application or MoveEnd. The host adapters reject
special/double ability branches; Link/eReader badge suppression, dynamic
Enigma hold-effect overrides and Studio retyping of Present are not proven.
Provenance and per-body hashes identify the actual native functions and inputs.

`high-packet-driver.c` separately calls that same complete native function with
declared diagnostic level100/Atk999/Def1, neutral stages, power120, no critical,
items, abilities, status or badges: base damage is 100701. Its one-row trace is
not a naturally attainable Delibird stat line or a controller replay. The real
selected-action Rust regression independently verifies that 100-percent spread
reaches the animation packet without a u16 cap; the shared HP adapter and Bide
accumulator still need a wider native damage ABI.
