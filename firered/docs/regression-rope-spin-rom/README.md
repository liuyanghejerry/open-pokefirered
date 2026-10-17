# DIG / Escape Rope spin decision and map permission

`firered-data/src/rope_spin.rs` implements ordinary-field `SpinObjectEvent`
(BPRE 0x0808576c). It requests held face movement; it does not turn the object,
run a Sprite callback or execute the complete escape task. The [runtime task](../regression-rope-task/README.md) now connects it to
the existing held face callbacks. Quest Log playback's force-clear setter behavior is outside
this fixture's scope.

`trace.csv` contains 2880 original CPU calls: facing 0–4, all eight combinations
of singleMovementActive / heldMovementActive / heldMovementFinished, six signed
delays and twelve signed turn counters. It captures returned direction, counters,
held flags, movementActionId, unchanged object facing and Sprite data[1]/data[2].
This includes status 16 when no held action exists: a single movement alone can
advance spin counters while the held setter rejects its request. Completed held
movement is cleared before delay countdown. Thumb register ASR uses the low
byte of the count, including signed counter boundaries.

Fixture SHA256:
`860119461fc5b3185f54cbbf00bed8014e55eb0374205b70866c1e61b959be54`.
The verifier audits independent original-source/Thumb arithmetic, requires the
immutable fixture hash and resamples using a private unchanged ROM copy.

```sh
python3 firered/tools/compare/verify_rope_spin_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-rope-spin-rom/replay
```

A separate runtime fix reads the real map `allow_escaping` bit for DIG and rope,
rather than treating a stored escape destination as permission. All 425 index
rows were compared with the original map JSON (98 allow escape). Converter
output includes the field so future regeneration retains it. Runtime tests
reject both actions in a house, ordinary route and Pokemon Center even with a
valid stale destination; rope is not consumed. Existing cave escape and the
party DIG menu acceptance tests remain required. The subsequent [escape WarpData implementation](../regression-escape-warp-rom/README.md)
replaces legacy tuple authority and handles Save/Continue, setters and entry
updates. The runtime task now includes use-item text, spin/vertical movement and
arrival/unlock. Natural native scheduling and complete raw Sprite ownership
remain pending; the controlled fixture alone does not prove those.

The shared vertical probe gained an include guard to reuse its CPU call helper;
its original 7680-row fixture was resampled unchanged after that refactor.
