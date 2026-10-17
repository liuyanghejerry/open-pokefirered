# Player-copyable movement component

`ObjectEvent.playerCopyableMovement` is byte 0x22 of the native 36-byte
record. Quest Log copies it to `animId`; it is independent of the sprite
animation number, image and held movement action.

The original BPRE CPU probe calls 17 field wrappers in four directions and
five override states (340 samples). Accepted face/turn sets 1, walk/run/current/
collision sets 2, ledge jump sets 8, spin sets 3 and shake sets 0.
Single movement and held movement (including finished but uncleared) block the
wrapper and preserve the seeded byte 90. Frozen alone does not block it.
Direct ObjectEventSetHeldMovement and ObjectEventClearHeldMovement preserve 90.

Addresses: PlayerSetAnimId 0x0805c024, getter 0x0805bfe0, direct held
0x08063ca4 and clear 0x08063d34. Wrapper addresses and override flags are in
`tools/compare/player_copyable_cpu.c`. This is isolated CPU execution from an
imported state, not proof of natural field dispatcher timing.

```sh
python3 tools/compare/verify_player_copyable_rom.py \
  --rom ../assets/recreation-oracle-resumed/rom.gba \
  --state ../assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output ../assets/recreation-copyable-rom-verified
```

The verifier uses a private ROM copy and checks the protected input hashes.
The fixed 340-row trace SHA256 is
`526f22af33a1d1d0004ea485f01cf86af721184aae905953252a4e3b1ea79c63`.

Game now owns all 16 component bytes, including retired slots. Ordinary
field face/turn, walk/run/collision, ledge and forced current/spin issue the
native class; script/held/clear/freeze operations preserve it. Allocation
clears its slot, map pool reset clears all slots, a connection retains the
issued walk, and Save/Continue retains the entire array. Trainer movement
overrides clear the byte as native SetTrainerMovementType does. Legacy saves
without the component default to zero. Wrong-width or out-of-byte values are
rejected by serde. The read-only get_copyable_movements RPC exposes this
component without changing the ordinary debug/golden schema.

Final app suite: 2357 passed, 0 failed, 11 ignored (209.76s); data: 454 passed
(3.17s); Web wasm check: passed (12.99s). Three targeted Game tests passed.
Initial missing json macro import and camera local-ID compile errors were
corrected before the final checks.

Linux actual input QA passed standing, turning, walk start/midpoint,
Continue before input, continued standing and wall collision. Seven PNGs
were inspected. Save during walking uses the debug save API, not the native
menu flow. The ready checkpoint was copied privately and remained unchanged.
Logs and protocol traces are under ignored assets/recreation-copyable-cli.

This supplies one real component for scene capture; full live native flags,
retired records, natural Quest Log admission/recording, Continue recap and
full-story/platform acceptance remain. It does not implement every native
wrapper as a natural Game action or prove all original override states in
Game. No deployment or commit.
