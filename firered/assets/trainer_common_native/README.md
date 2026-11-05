# Original trainer common program

`trainer_battle.inc` is the complete original common script from
pret/pokefirered `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
`game/trainer_common_game.rs` executes its commands on the current compiled
script stack, retaining both original continuation addresses and mode.
Assembly label fallthrough is represented by an explicit zero-cost jump.
Text uses the shared raw field printer; reveal uses Task50 action 0x67;
waitmessage, waitbuttonpress, lock and waitmovement retain their callback
boundaries. Ordinary SINGLE and successful rematches release/end; continue
modes jump to the supplied beaten script; defeated/unready routes resume
after the macro. Early-rival/no-intro modes use their original shared entry.

Regenerate/check with:

```
python3 firered/scripts/extract_trainer_common.py /path/to/pinned/pokefirered --check
python3 firered/scripts/extract_movements.py /path/to/pinned/pokefirered --check
python3 firered/assets/trainer_common_native/oracle/verify.py
```

The music table preserves all 742 nonempty trainer rows and the original
PlayTrainerEncounterMusic switch. No-music modes and QuestLog playback skip
that field cue. `oracle/` preserves the complete original configure function
and eleven routing rows at O0/O2. Argument decoding, variable reset, map
updates, rematch ID selection and recording finish are declared host leaves
in that routing fixture; it does not execute the complete battle or script.

All original FireRed map object templates were checked: none uses BURIED,
TREE_DISGUISE or MOUNTAIN_DISGUISE, and map/shared script sources contain no
such movement-type writes. Ordinary reveal finishes without sprite changes.
Those unused disguise/buried callbacks remain named unsupported owners;
they are not silently approximated as ordinary reveal.

The Game integration checks exercise real field updates through Blaine's
intro and new-key acknowledgement, defeated trainer lock/face/reveal/wait,
double refusal, all ten macro modes, ordinary versus continuation outcomes,
rematches and early-rival callbacks. The existing Blaine win case checks the
badge, TM38 flag, exactly one TM38, and Bill's follow-up trigger. Generic
legacy victory story hooks stand down while this original common program
owns the battle; defeated bits, rematch bookkeeping and prize still settle
in the battle callback. Complete battle VM, every original story path and
whole-game visual parity are separate remaining acceptance requirements.
