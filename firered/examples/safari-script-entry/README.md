# Safari editable entry runtime verification

The generic script executor now implements IsThereRoomInAnyBoxForMorePokemon and EnterSafariMode. The latter initializes 30 balls / 600 steps without charging the fee already handled by script commands. Native warp MAP,255,X,Y coordinates are decoded correctly; scene preview accepts this explicit no-warp-id form for warp, retaining its existing three-argument warpsilent contract.

Running the unchanged native middle entrance closure exposed a second fee: applymovement landed on the gate and triggered an automatic field warp before EnterSafariMode. Standing tile warps now use the same unlocked-input gate as coordinate events, leaving scripted warp execution in control.

Validation: 21 Safari tests passed (one existing image-dump test ignored), 82 scene preview tests passed, 24 warp tests passed; debug WASM build succeeded. Native entry tests cover a full party with space in the final PC box (one fee, 30 balls, 600 steps, destination 26,30), all PC boxes full (no payment and forced retreat), and 499 money (no payment and forced retreat). The direct special test also checks reentry does not charge twice and exit clears Safari balls.

Limits: the original three entrance records have not yet been promoted to runnable, nor has an isolated saved-content build/browser end-to-end acceptance been performed for them. This is executor/preview support, not proof that all Safari content is editable. No player saves were read or changed.

## Native entry activation and saved-content acceptance

All three native entry records are now runnable and route coordinate triggers to the generic script executor. Their original commands and text remain unchanged. A real-input regression walks onto each of the three counter tiles and covers YES with sufficient money, YES with insufficient money, and NO (nine paths), including return position and released controls.

Browser test `test_studio_safari_draft_browser.cjs` opens the actual content editor and previews each original entrance draft in WASM. All three charge 500 once, grant 30 Safari Balls, land at (26,30), and release the script lock. There are no content saves or page errors. The middle screenshot was visually inspected and shows STEPS 600 at Safari Zone Center.

`saved-proposal.json` is a manually authored test fixture, not AI output: it changes checkmoney/removemoney to 600 in the three scripts only in an isolated project copy. The normal content transaction saves it, builds it, then actual player input enters via the middle counter. The test asserts 2400 remaining money, 30 balls, correct destination and persistence after save/reload. `saved-runtime/report.json` passes and confirms source assets unchanged. Runtime scenario assertions now support read-only money checks.

The earlier limits above describe the preceding executor-only checkpoint; native activation, browser acceptance and isolated saved-content acceptance are now completed for these entrances. This does not cover every Safari feature or the remaining whole-editor requirements. Other native script gaps remain.
