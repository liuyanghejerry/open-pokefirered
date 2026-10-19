# Original Safari projectile, player image clock and Sway callbacks

Pinned pret/pokefirered commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
This is original C execution, not a Rust model or handwritten expected timeline.

Run without any checkout, ROM, personal SAVE, network, Cargo or product binary:

```
python3 reproduce.py --output /absolute/fresh/output
```

Optional independent byte comparison of every complete literal body/table:

```
python3 reproduce.py --output /absolute/other/fresh/output --reference /path/to/pinned/pokefirered
```

Both `cc -O0` and `cc -O2` must compile, run and reproduce the frozen C-produced
trace byte for byte. `functions.json` retains each complete original fragment,
source path, starting line, byte count and SHA256. `extract.py` is the original
extraction route; it is not needed to reproduce the self-contained package.

## Compiled fragments and actual function entries

The 53 literal fragments comprise **34 compiled complete functions**, **11
compiled declaration/data/macro fragments**, and **8 source-only fragments**.
Compilation is distinct from function-entry coverage. Independent GCC
`-finstrument-functions` observation found **29 original functions entered**
in both O0 and O2 runs. These five functions are compiled but are not entered
by the finite programs in this fixture:

- `AnimCmd_jump`
- `AnimCmd_loop`
- `BeginAnimLoop`
- `ContinueAnimLoop`
- `JumpToTopOfAnimLoop`

The entered functions cover `AnimateSprites`, image `AnimateSprite`,
`StartSpriteAnim`/`BeginAnim`/`ContinueAnim`, frame/end commands and delay
counter, `SpriteCB_PlayerThrowInit/Update`, `UpdatePlayerPosInThrowAnim`,
`SpriteCB_Idle`, the four Safari projectile callbacks, initial attacker
positioning, exact linear/arc translators and Sin, Load/Free Bait tasks,
DecideSides/Reaction tasks, and Sway init/step. Literal Red and Leaf back-image
tables, original throw-x-translation table, original sine table, rock image
table and Single battler-coordinate table are compiled unchanged.

The entry observer leaves the 1214-row stdout trace byte-identical (SHA256
`8d430b2780f2e8f01647ecd108ebe34f6a42609aabdec2f785ab71b87d405257`).
It records entries separately and does not supply callback timing or game
state. Added instrumentation work is not retail CPU-cycle evidence. The
independent attachment `safari-animation-entry-count-review-001` and its root
reproduction receipt record all 34 entry counts; their hashes are retained
in `provenance.json`. Normal `reproduce.py` verifies the fixture's input hashes
and uninstrumented frozen trace; it does **not** itself measure function entries.

The 8 projectile cases declare Bait/Rock x/y arguments exactly as in the original
General scripts, Red/Leaf, and both possible allocator-relative sprite orders.
The *literal original* `AnimateSprites` loops increasing sprite IDs and calls
each callback before its image update, so player-first/projectile-first ordering
is executed rather than rephrased. Each frame contains both sprites' data8,
xy/xy2, callback, hidden/inUse, image index/delay/end, copied image and cornerX.
Frame0 is declared sprite creation state. Frames1+ execute original scheduler
callbacks. The creator allocation itself is not run. Both orders first enter
ArcFlight at22, hide53, destroy59; the final player idle/image0 differs62/61.
These numbers are output, never used to drive the clock. Natural Bait Sway args
are also executed across declared 4 actors x 2 role slots x 2 axes; its complete
16 task data words and actual sprite offset are retained each callback.

## Bounded host leaves / not executed

This is not a full battle animation script VM, sprite heap, PPU or GPU oracle.
Sprite allocation and initial object fields are declared by the host. Sprite
IDs cover two relative orderings; no actual allocator order is claimed. Battler
positions use the literal Single xy table; pic-offset Y is a declared input,
not species/Contest geometry execution. `GetAnimBattlerSpriteId` maps the two
admitted actor/target roles only. Hardware image-copy leaves record the actual
requested image; they do not execute DMA or original image pixel copies.
Bait sheet/palette loaders and frees record native tag requests, no decompression
or palette/allocator success semantics. Sprite destroy leaf releases the one
admitted object, not the full GBA sprite resource heap. Affine is disabled in
this core scheduler; it has no role in these projectile/player/Sway functions.
No OAM matrices or particle blending pixels are proved.

`original-source-only.txt` retains original Bait/Rock templates, complete
General_BaitThrow/General_SafariRockThrow/General_SafariReaction source, and
AngerMark initializer/template/affine commands. **Anger affine interpolation and
its completion callback are source-only here, not executed.** The full General
script's 50-delay/sound/task ordering and watching/eating rotation animations
are not executed by this core callback driver. They must not be reported as a
complete game-animation, combined main-loop or playback timing equivalence.
