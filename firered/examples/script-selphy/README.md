# Resort Gorgeous request service

SampleResortGorgeousMonAndReward is now implemented and exposed through the
extractor capability list, shared authoring/AI schema, and draft preview.
Reference: field_specials.c in the local pret reference, sampler and step counter.
It preserves active request/reward/counter, buffers the requested species,
and samples again only for NONE or 65535. Rewards are 70% Luxury Ball, otherwise
uniformly one of Big Pearl, Pearl, Stardust, Star Piece, Nugget, Rare Candy.
Sampling tries 100 random catalog indices then scans backward to a seen species;
this port uses its own species catalog and RNG, not bit-identical ROM RNG IDs.
An empty seen dex safely returns NONE/zero reward/empty string instead of looping.
It neither grants the item nor changes VAR_RESULT.

Completed player steps increment VAR_RESORT_GOREGEOUS_STEP_COUNTER (the original
misspelling is retained), expiring a request at 250. Tests verify a preserved
request, reward membership, 249 steps, in-memory save/load and an actual final
player step, re-sampling and empty-dex behavior. A draft test runs the service
and confirms the bag stays unchanged. The first draft test set its seen fixture
after the entry had already executed; placing a real input wait first fixes
test ordering. Two Rust tests and the shared authoring contract test pass.

The native Selphy NPC still uses its prior fallback. Its full choreography,
reward capacity, historical request migration and draft/browser acceptance are
not yet migrated or verified; the original object script remains non-runnable.
No actual model invocation or player save modification in this change.

## Native NPC integration

The original Selphy closure is now runnable and preferred by the NPC, with no
statement changes. The actual NPC test drives ordinary inputs through the
butler movement, gives the predetermined Nugget, clears the request and sets
FLAG_TEMP_2. A 999-Nugget stack exercises the failure-to-add branch: quantity
stays 999 and the original script still clears this request. Repeat talk in the
same visit cannot issue another reward. Both paths release controls and finish
movement. Shared authoring validates the native closure. 1244 original object
scripts are runnable; six remain unconverted.

Legacy `selphy_wants_<species>` flags migrate on load (and before interaction)
to the native requested-species variable, sampling a reward once because the
old fallback only rolled it on fulfillment. Existing native request/reward and
counter take precedence; migrated legacy flags are removed. Tests cover old
load, another save/load and conflict preservation. No actual user save is used.
This supersedes the earlier pending-native-integration note. Full draft and
initial request/expiry choreography browser coverage remain separate work.

Browser test setup initially used `vars` instead of the documented `variables` seed key; the editor rejected it before opening a scene. The fixture key is corrected; this failure did not execute the script.
The browser fixture also used the old THUNDERSHOCK spelling; this is corrected to THUNDER_SHOCK (including the native fixture). FLAG_TEMP_2 is explicitly seeded false so the read-only watch includes it. These are test fixture corrections, not runtime bypasses.

Final built/WASM browser run passed normal reward and saturated reward stack: quantities 1/999, request cleared, FLAG_TEMP_2 true, script finished and control unlocked. Zero save requests/page errors and unchanged localStorage. Both final screenshots inspected. This is not full directional-choreography or original-draft coverage.

## Complete native draft support

The original closure now passes draft validation and executes both reward and
saturated-stack paths. Draft validation supports variable item/quantity tokens,
item pocket queries and standard string/item-name buffering, object addition
and permanent-position copying, bounded hex and pocket/species-none constants,
and DoesPlayerPartyContainSpecies. These are validated tokens, not arbitrary
commands. Missing item/string/object IDs, malformed variables, literal zero
quantity, invalid string destinations and overflowing hex values are rejected.
The initial full-closure test revealed FALSE setvar support was missing; boolean
constants are now accepted. The existing standard-reward regression also passes.
Native statements remain unchanged. Evidence: draft-engine.log,
draft-validation.log and draft-reward-regression.log. No model request or user
save modification in this change.

Complete original draft/WASM browser acceptance passes reward and saturated stack, verifies source=draft, exact reward quantities, request clearing and temporary flag, finished/unlocked state, zero saves/errors and unchanged storage. Final screenshots inspected. All directional approaches, initial request and expiry choreography remain beyond this check.

## Preview interaction direction

Direct script previews previously left VAR_FACING unset, so the Butler's
conditional approach was skipped despite successful rewards. Scene startup now
faces a same-row/column NPC owner and seeds the matching direction variable,
just as normal NPC interaction does. An explicit VAR_FACING seed takes
precedence (1 south, 2 north, 3 west, 4 east). Ownerless/diagonal scenes keep the
default south direction. Three reachable Selphy approaches are verified at
(4,5), (4,3), (3,4), with Butler endpoints (3,5), (4,2), (3,3). Reward and capacity
draft regressions still pass. The original west approach requires clipping
through the table and makes the Butler clip into the wall; the reference script
itself documents this. We do not bypass map collision to claim that route tested.

Rebuilt WASM browser reward/capacity paths pass with the facing fix. Reward screenshot inspected: Butler now reaches the player at (3,5), and the player turns left as the original script requests. No saves/errors/storage changes.

## Initial, missing and expired request branches

Actual NPC dialogue testing exposed a runtime bug: token_value parsed only
decimal literals, so 0xFFFF fell through to an undefined variable (zero). A new
request incorrectly took the expired branch; an expired request skipped it.
The interpreter now parses bounded 0x/0X u16 literals. The dedicated test checks
0xFFFF, mixed-case digits, decimal compatibility, overflow fallback and setvar.

The new full NPC test verifies the initial greeting/request, repeat request
without the target in the party (same reward and counter), and expired-request
apology/new species/reset counter. It advances with actual inputs, checks text
with whitespace normalized for wrapping, unchanged bag and control release.
Initial test compilation needed a borrowed dialogue string; initial substring
checks revealed the branch bug after wrap normalization. Final checks pass,
as do all Selphy engine regressions. Local WASM rebuilt. This adds engine proof,
not browser proof of the initial/expiry branches; preview seen-dex fixtures are
not exposed yet. No user save or new model request.
