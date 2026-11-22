"""Compare the four physical move slots against FireRed's two move-grant functions."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[3]
REFERENCE = "037335f4c725d7c9aecdac87066f2002b4bd7e14"

# The original functions only ask for move IDs and PP. Use a small move table
# and the same initial slot PP and PP Up values on both sides of the comparison.
C_TYPES = """
#include <stdint.h>
#include <stdio.h>
typedef uint16_t u16;
typedef int32_t s32;
enum { MAX_MON_MOVES = 4, MON_DATA_MOVE1 = 0, MON_DATA_PP1 = 4,
       MON_ALREADY_KNOWS_MOVE = 0xfffe, MON_HAS_MAX_MOVES = 0xffff };
struct BoxPokemon { u16 moves[4]; uint8_t pp[4], bonuses[4]; };
struct BattlePokemon { u16 moves[4]; uint8_t pp[4], bonuses[4]; };
static const struct { uint8_t pp; } gBattleMoves[] = {{0}, {35}, {25}};
static u16 GetBoxMonData(struct BoxPokemon *m, int key, void *unused) { return m->moves[key]; }
static void SetBoxMonData(struct BoxPokemon *m, int key, const void *value) {
    if (key < MON_DATA_PP1) m->moves[key] = *(const u16 *)value;
    else m->pp[key - MON_DATA_PP1] = *(const uint8_t *)value;
}
"""
C_CASES = """
int main(void) {
    for (int pattern = 0; pattern < 81; pattern++) {
        struct BoxPokemon box = {0};
        struct BattlePokemon battle = {0};
        int digits = pattern;
        for (int slot = 0; slot < 4; slot++, digits /= 3) {
            box.moves[slot] = battle.moves[slot] = digits % 3;
            box.pp[slot] = battle.pp[slot] = box.moves[slot] ? 3 + slot : 0;
            box.bonuses[slot] = battle.bonuses[slot] = slot;
        }
        u16 result = GiveMoveToBoxMon(&box, 2);
        GiveMoveToBattleMon(&battle, 2);
        printf("%d %c", pattern, result == MON_HAS_MAX_MOVES ? 'F' : result == MON_ALREADY_KNOWS_MOVE ? 'K' : '+');
        for (int i = 0; i < 4; i++) printf(" %u/%u/%u", box.moves[i], box.pp[i], box.bonuses[i]);
        for (int i = 0; i < 4; i++) printf(" %u/%u/%u", battle.moves[i], battle.pp[i], battle.bonuses[i]);
        puts("");
    }
}
"""
RUST_CASES = """
use firered_data::pokedex::{GiveMoveError, Mon, Pokedex};
const MOVES: [&str; 3] = ["NONE", "TACKLE", "EMBER"];
fn main() {
    let trim = std::env::args().nth(1).as_deref() == Some("short");
    let base = Mon::new(Pokedex::shared(), "CHARMANDER", 7, &["TACKLE"]);
    for pattern in 0..81 {
        let mut digits = pattern;
        let mut party = base.clone();
        party.moves.clear();
        for slot in 0..4 {
            let id = digits % 3;
            digits /= 3;
            party.moves.push((MOVES[id].into(), if id == 0 {0} else {3 + slot as u8}));
        }
        if trim {
            while party.moves.last().is_some_and(|entry| entry.0 == "NONE") { party.moves.pop(); }
        }
        party.pp_ups = [0, 1, 2, 3];
        let mut live = party.clone();
        let result = match party.give_level_move("EMBER", 25) {
            Ok(_) => '+', Err(GiveMoveError::AlreadyKnown) => 'K', Err(GiveMoveError::Full) => 'F',
        };
        live.give_battle_move("EMBER", 25);
        print!("{pattern} {result}");
        for mon in [&party, &live] {
            for slot in 0..4 {
                let (id, pp) = mon.moves.get(slot).map_or((0, 0), |(name, pp)|
                    (MOVES.iter().position(|mv| *mv == name).unwrap(), *pp));
                print!(" {id}/{pp}/{}", mon.pp_ups[slot]);
            }
        }
        println!();
    }
}
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True, help="local pret/pokefirered checkout")
    args = parser.parse_args()
    original = subprocess.check_output(
        ["git", "-C", args.reference, "show", f"{REFERENCE}:src/pokemon.c"], text=True)
    start = original.index("static u16 GiveMoveToBoxMon(", original.index("u16 GiveMoveToMon("))
    body = original[start:original.index("\nvoid SetMonMoveSlot(", start)]
    messages = subprocess.check_output(
        ["cargo", "build", "--locked", "--release", "-p", "firered-data", "--message-format=json"],
        cwd=ROOT / "firered", text=True)
    crate, = (Path(name) for msg in map(json.loads, messages.splitlines())
              if msg.get("target", {}).get("name") == "firered_data"
              for name in msg.get("filenames", []) if name.endswith(".rlib"))
    deps = crate.parent if crate.parent.name == "deps" else crate.parent / "deps"
    scratch = ROOT / "tmp"
    scratch.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="move-slots-", dir=scratch) as work:
        work = Path(work)
        (work / "original.c").write_text(C_TYPES + body + C_CASES)
        (work / "port.rs").write_text(RUST_CASES)
        subprocess.run(["cc", "-std=c99", "original.c", "-o", "original"], cwd=work, check=True)
        subprocess.run(["rustc", "--edition=2021", "port.rs", "--extern", f"firered_data={crate}",
                        "-L", f"dependency={deps}", "-o", "port"], cwd=work, check=True)
        expected = subprocess.check_output([work / "original"], text=True).splitlines()
        for layout in ("explicit", "short"):
            observed = subprocess.check_output([work / "port", layout], text=True).splitlines()
            if len(expected) != 81 or len(observed) != len(expected):
                raise SystemExit(f"{layout}: expected 81 rows, got {len(expected)}/{len(observed)}")
            for ref, got in zip(expected, observed):
                if ref != got:
                    raise SystemExit(f"{layout}: original {ref}\nport {got}")
        digest = hashlib.sha256("\n".join(expected).encode()).hexdigest()
        print(f"81 slot layouts × 2 owners × 2 storage forms matched, original rows SHA256 {digest}")


if __name__ == "__main__":
    main()
