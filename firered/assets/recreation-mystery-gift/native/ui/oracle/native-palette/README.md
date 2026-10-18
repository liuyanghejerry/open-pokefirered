# Literal original C control / palette oracle

The source functions and provenance are frozen from pret/pokefirered commit
037335f4c725d7c9aecdac87066f2002b4bd7e14. `oracle.c` preserves the original
normal-palette functions, DMA manager, BG-copy busy predicate and Card Enter/Exit
switches. The surrounding host hardware/render leaves are explicit stubs.

Run `python3 reproduce.py --output /outside/path` to compile C and reproduce both
`trace.csv` (315 rows) and `palette-commands.original.jsonl` (626 commands with
315 observations). The wrapper instruments top-level palette API boundaries;
it leaves original function bodies unchanged apart from definition names and
requires the original CSV to remain byte-identical. Nested Begin -> Update is
recorded once as Begin, not replayed twice. Each palette observation hashes all
512 words in each unfaded, faded and hardware PLTT bank as little-endian FNV64.

`expected-callbacks.json` maps the 50 Enter,50 Exit,55 controlled late-DMA child
callbacks to production-observable channels. One-time HandleLoadGift Init and
parent list/task callbacks are not counted. The actual application commits
VBlank before its next callback, so a late DMA through C callback28 is released
at the beginning of production callback29. BG0/BG3 are normalized to their real
setup-owned enabled state; the C child harness only tracks child Show/Hide.
One Exit PrintTop row excludes DMA-busy equality because that render leaf is
stubbed in this oracle; production correctly queues the top-window GFX. The
original gate regression still separately checks a genuinely blocked DMA queue.

Two independent Rust comparisons use these preserved C results: full155 child
callback control/palette-state observations, and all626 API commands with three
bank hashes at every C observation. Expected palette hashes are not generated
by Rust. C stub colors match the isolated Palette test inputs; they cannot be
compared to the actual source-card art palettes without equal inputs.

This proves the covered C control and palette algorithms. It does not prove
pixel fidelity, exact window/graphics DMA volume, glyph/icon art, host sound,
GBA CPU cycles, live radio transport or a full event route. Native/browser visual
acceptance and genuine GiftMan/save/reload/reward verification remain separate.
