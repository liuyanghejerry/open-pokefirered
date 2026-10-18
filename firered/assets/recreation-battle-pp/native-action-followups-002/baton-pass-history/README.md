# Original C Baton Pass / forced-switch history and Choice witnesses

Pinned original `037335f4c725d7c9aecdac87066f2002b4bd7e14`.

```sh
python3 reproduce.py --output /absolute/fresh/output
```

This uses Python3 + GNU-compatible cc and the included literal C unit. It has no
upstream, `/tmp`, ROM/save, Rust or Cargo dependency. Optional source re-extraction
uses `extract_from_upstream.py --upstream PATH --output FRESH`.

Complete `SwitchInClearSetData`, `Cmd_moveend`, `Cmd_metronome`, target/LCG,
attackcanceler, attackstring and native PP bodies execute. The two original
MoveEnd phases are entered explicitly with native endMode1. The incoming mon's
semantic book/item at switch-clear entry, or the FAILED result on the no-switch
branch, are declared inputs; full controller party transfer, native switch
qualification, original entire script VM, animations, full end-turn and natural
prior-turn execution are not claimed. Detailed sources/hashes and host boundaries
are in provenance.json. Failed ordinary Baton Pass starts with nonzero previous
history to distinguish preserving it from clearing or overwriting it.

The 32 actual C rows show:

| Branch | Printed | Last | Resulting | Choice |
| --- | --- | --- | --- | --- |
| Ordinary BP success, incoming no Band | BP226 | NONE | NONE | NONE |
| Ordinary BP failure, previous Growl | BP226 | Growl45 | Growl45 | BP226 |
| Meta→BP success | Meta118 | Meta118 | NONE | incoming ownership dependent |
| Meta→BP failure | Meta118 | Meta118 | BP226 | Meta118 |
| Meta→Roar success | Meta118 | Meta118 | NONE | Meta118 |
| Ordinary Roar success | Roar46 | Roar46 | NONE | Roar46 |

For successful Meta→BP the incoming mon can lock Meta only when it holds Band and
its new book actually contains Meta; the original full Choice phase clears a
chosen move absent from that book. Ordinary BP success uses its explicit native
success guard. The actual forced-out target's three history registers are cleared.
The native quirk is preserved: `originallyUsedMove` derives from **Chosen**, while
switch-clear sets **Current** to NONE. A blanket rule suppressing all Meta history
on successful switch would contradict these original C results.

Meta→BP seed233 executes original chooser draws56701,3965,17633 and ends at
1155660114; original called attackstring restores PRINTED before switch-clear.
This is not a golden generated from a Rust test or a rephrased battle rules model.
