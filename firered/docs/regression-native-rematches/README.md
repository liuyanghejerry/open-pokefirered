# Native rematch slots and party selection

`native_rematches.json` preserves the original 221 sRematches rows with all
six trainer slots. SKIP (0xffff) and zero terminators are distinct; the older
flattened rematches.json cannot express the original tier indices.
`extract_native_rematches.py --check --rom` checks the deterministic asset and
all 3,536 table bytes against the unique retail FireRed table at 0x0845318c,
including map group/number words. Table SHA256:
5ed90d881a855d70c7873f89c7ec1ae497a2121baf9d9add233eb6d48ec48692.

Game's script rematch command and A-interaction fallback now select the party
from individual defeated trainer flags and the original five story gates.
The selected gate is checked once; if absent, selection falls back to the
previous non-SKIP slot without checking lower gates again. Legacy win counts
remain telemetry but no longer select the party in these two battle paths.
ShouldTryRematchBattle now checks the defeated base trainer rather than the
legacy rematch win counter.

BEN's slot 2 is SKIP. CHAZ's slots 1..4 are SKIP and slot 5 is CHAZ_2,
unlocked by FLAG_SYS_CAN_LINK_WITH_RS. Winning the same base party repeatedly
does not simulate progression to an unfought stronger party.

`TrainerRematches` represents exactly 100 bytes, with bounded local-ID access
and strict JSON length validation. This milestone initially introduced the data type only. The subsequent
regression-rematch-owner milestone wires it into Game, SaveState and scene capture.

## Validation

- Retail table verifier passed: all 221 rows and 3,536 bytes.
- Data suite: 449 passed, zero failed (3.13s). New tests cover SKIP slots,
  individual flags, single-gate fallback, repeat-base parties, terminal and
  final-slot behavior, all 100 state bytes and invalid lengths.
- Initial app rematch filter: five passed, zero failed (0.60s). This predates
  the added actual CHAZ script case that selects CHAZ_2 with the Network
  Machine flag and zero legacy wins. Final full suite: 2338 passed, zero
  failed, 11 ignored (241.88s), including the new actual script case.
- Web wasm check passed (8.42s). No new Linux visual run for this nonvisual party
  selection change; this does not claim native VS SEEKER task timing.

Evidence: ignored assets/recreation-native-rematches*. No commit/deployment.

## Remaining

The subsequent regression-rematch-owner milestone replaces the vector and
implements state persistence, response rules and step/map expiration. Original
response/idle movement tasks remain pending; see that report for validation.
Natural Quest Log capture/Continue recap, full-story new-game acceptance and
all-platform acceptance remain outstanding. Full recreation is not complete.
