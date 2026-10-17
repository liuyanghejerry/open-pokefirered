# Sprite subsprite modes and special movement

Subsprite table number and subsprite mode are distinct fields. Ground callbacks
write the table number. Rope/Teleport phase helpers read and write mode:
0=OFF, 1=ON, 2=IGNORE_PRIORITY; the packed field also permits3, which native OAM
emission treats as enabled with child priorities. Earlier ground-cache notes
that suggested Rope/Teleport shared the table-number field were incorrect.

A transient mode bank now accompanies the table bank for active physical
objects. Sprite creation selects ON only when graphics info has a table
pointer; release/rebuild resets the fields. Rope/Teleport capture the live mode,
refresh it before native phase steps and write resulting mode back to the bank.
They do not overwrite the table number. get_object_ground reports both fields.
NPC OFF drawing uses the primary OAM geometry. Enabled NPC children use their
own priorities except IGNORE_PRIORITY, which retains the parent's. Ordinary
non-riding player OBJ/background priority uses the same mode rule. Independent
surf blob/effect compositing and all special mode producers remain open.

## Native OAM proof

```sh
python3 firered/tools/compare/verify_subsprite_mode_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-subsprite-mode/replay
```

Original BPRE AddSpriteToOamBuffer at0x08008a64 invokes
AddSubspritesToOamBuffer at0x08008ad0. Controlled calls cover all152 graphics IDs,
4 modes, table numbers0/1/2, 4 parent priorities and4 flips:29184 cases emit29616
OAM rows. Each case starts with OAM x50/y60, tile123, palette7 and index0; the
OAM limit is128, so capacity truncation is not tested. Raw attr0/1/2 preserve
parent flags and flips, use native primary or child geometry, tile offsets and
mode-dependent priorities. The fixture SHA256 is
b8e619a9adf88a1ce79d2a8176a0ba199e087ec73f011a9026fd84cf86fd126b.

An independent Python audit derived positions/corners from the reference C
metadata and verified every emitted row before fixing the fixture. Rust
compares every row with the exported geometry, flip offsets and priority rule.
The guarded verifier resamples a private ROM and requires byte-identical output.
This proves controlled OAM emission, not natural scheduler, global order history,
capacity, palette/VRAM ownership or complete frames.

Existing original-ROM Rope vertical and Teleport phase fixtures continue to
cover phase arithmetic and mode writes; this batch does not claim newly sampled
complete natural field tasks. Runtime tests cover all four initial modes,
separate table preservation, weather-wait capture, arrival restoration, primary
ship fallback and actual player/NPC priority buffers. The first test incorrectly
expected departure to save mode into arrival's slot14; then incorrectly assumed
an arrival starting OFF always completes. BPRE compares saved mode in slot14
with cardinal direction, so synthetic mode0 stays in the final turning state.
The corrected test preserves that native behavior. Ordinary map-load arrival
starts ON and completes. Rebuilding the Sprite before the arrival test also
removes the departed Sprite's displaced base position, matching map load.

Linux QA uses private prepared checkpoints for actual rope bag/message/use,
second-member DIG, natural Route4 cave entry, and party ABRA TELEPORT. It checks
phase progression, map destination, input restoration and API Save/Continue;
rope/DIG also compare the live mode bank with the phase mode at each observation.
These are not new-game main/side/event story or in-game save-menu acceptance.
Final results, source/protected-input hashes and screenshot review are recorded
in `assets/recreation-subsprite-mode/acceptance.json`.

Remaining work includes all graphics-change/affine/buried/virtual-object mode
producers, complete player/surf/effect component ownership, global OAM order and
capacity/history, natural task/sprite scheduler, full new-game story continuity
and all dotzuki platforms. The full recreation goal remains active.

Final validation: app2416 passed / 0 failed / 11 ignored (235.47s), data494
passed / 0 failed (4.48s), Web check passed (8.29s). Four Linux flows passed
and all42 screenshots were reviewed. This is a scoped batch, not full-game
or all-platform acceptance.
