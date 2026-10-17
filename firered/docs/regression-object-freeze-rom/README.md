# Native object animation pause backups

Native FreezeObjectEvent keeps two ObjectEvent bits separately from the live
Sprite: spriteAnimPausedBackup (native bit23) and
spriteAffineAnimPausedBackup (bit24). UnfreezeObjectEvent clears only frozen;
it restores both Sprite bits and leaves the two backups intact. A completed
held action is still heldMovementActive until explicitly cleared, so it also
blocks freezing. Single movement alone does not block the native function.

## Original CPU fixture

`tools/compare/object_freeze_cpu.c` calls original BPRE FreezeObjectEvent at
0x080688e4 and UnfreezeObjectEvent at 0x080689f4. It imports the protected field
state, uses physical object slot3 and sprite10, and executes no patched ROM
instructions. It varies eight active/inactive/held/frozen/single states,
four live Sprite pause pairs and four seeded ObjectEvent backup pairs.
Each of 128 inputs executes freeze, repeat freeze, unfreeze and repeat
unfreeze: 512 fixed records. The two unrelated native flags and the other
six Sprite byte0x2c bits must remain unchanged.

The source-derived mapping was audited against all original CPU results
before fixing trace.csv. A second protected/private-ROM run matched the fixed
fixture. SHA256:
`b3535796d5f2e01a1040edee73d89560e459c9d0c03366d80873e314400e4e8f`.
The verifier has no fixture update path.

```sh
python3 tools/compare/verify_object_freeze_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-object-freeze-verified
cargo test -p firered-data --lib
```

The Rust ObjectEvent freeze/unfreeze functions compare every fixture flag,
return value and pause pair. They preserve unrelated flags. The native direct
function can freeze an inactive record, whereas Game field callers only
request active owners, as FreezeObjectEvents does. This is isolated original
CPU function evidence, not native full scheduler or sprite recreation proof.

## Game integration

Game owns both retained backup bits for all 16 physical slots and keeps live
Sprite affine pause state separately. NPC, player and camera script freeze,
held-action unfreeze, selected-object facing and VS/UI release share the same
pause lifecycle. Repeated freeze cannot overwrite backups with the already
paused Sprite values; unfreeze restores both bits without erasing the bank.
Selected-object SetHeldMovement restores both pauses at accepted issuance,
before its first sprite callback.

Retiring an object preserves its backups; new allocation clears that slot.
Map pool reset clears all backups, and Save/Continue keeps the full bank,
including inactive physical slots. Continue independently recreates live
Sprite state. Legacy absent banks default to false; malformed widths and
nonboolean pause fields are rejected. Read-only get_object_animation_pauses
exposes the component without changing ordinary debug/golden output.

This does not provide full native ObjectEvent storage or preserve all frozen,
held, ground-effect and inactive fields through Continue. The existing frozen
owner bookkeeping still belongs to the current field runtime; only pause
backups are added to persistence here. Live affine pause state is represented,
but native affine movement/transform programs and matrix rendering remain
unimplemented. It is not a complete Quest Log scene or working Continue recap.

Four Game regressions cover all pause pairs across player/NPC/camera, repeated
freeze/held blockers, actual queued script held-start/end, immediate selected
face issuance, Save/Continue of every slot, legacy migration and retirement/
reuse/map reset. The original CPU matrix is compared in data tests; Game is
not claimed to execute all 512 direct native cases. No commit or deployment.

Continue installs the copyable/pause backup components before map callbacks,
so later restoration cannot overwrite callback changes. Legacy template
fallback reinstalls them after pool allocation and before OnResume. This
fixes ordering within the current logical object bridge; it does not turn
that bridge into native full ObjectEvent loading.

Final checks: full app 2361 passed, 0 failed, 11 ignored (256.44s); data
457 passed (3.16s); final Web wasm check passed (16.48s). The earlier full
2361 run (240.01s) predates the callback-order correction and is intermediate
only. Final Linux QA used 100 actual steps and real bag VS use with a natural
refusal response, checked freeze/release and API Save/Continue, and inspected
four PNGs. Live affine pauses returned false while retained animation backups
remained true. No visual affine transform is claimed. Original protected
ROM/state/checkpoints and the read-only QA source remain unchanged. Receipts
and logs are under ignored assets/recreation-object-freeze*.
