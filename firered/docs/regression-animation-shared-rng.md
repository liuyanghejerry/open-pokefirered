# Battle animation Random ownership

Live single battle MoveAnim updates, double initial-entry animations and
double Focus Punch setup animations now adopt the current shared battle
Random on every callback, then commit all animation draws before returning.
The existing Game-to-Battle/Double handoff includes each field VBlank and
commits the resulting state/audit back to Game.

Both implemented animation draw paths are counted: MoveAnim::random for
script-side sprite creation, and AnimCtx::random for running sprite callbacks.
MoveAnim keeps a cumulative local draw audit. tick_shared adopts the owner's
state, runs the same animation body, advances the owner by that callback's
exact draw delta and checks the two final states agree. No arbitrary seed draw
is introduced. Paused animations adopt any intervening field/business draws
on their next update. Standalone tick continues using its deterministic
fixture stream, preserving existing animation component captures.

Three tests check original Random order in random-position splat creation
(variant, x jitter, y jitter), two later Wish starlet callback draws, and
rejoining external draws/VBlanks after a pause. Original source references:
AnimHitSplatRandom (battle_anim_normal.c:944–957), AnimWishStar and
AnimMiniTwinklingStar (battle_anim_effects_3.c:2077–2160), Random (random.c).
This bridge does not change those implemented sprite algorithms.

Native evidence uses a controlled private v57 save copy with the lead's first
move changed to FLAIL, a real Good Rod cast, normal battle inputs and field
return. The FLAIL animation includes a random-position hit splat: one callback
has VBlank plus two committed draws, and all observed animation callbacks
match the counted original LCG transitions. The injected Charizard move is a
controlled engine fixture, not a naturally obtained legal party. The source
checkpoint remains unchanged. Logs, source hashes and screenshots:
assets/recreation-animation-shared-rng.

No original full CPU/scheduler animation trace is added here. This accepts
ownership and counting of implemented Random calls, not completeness of all
original sprite/task algorithms or exact callback phase. Dedicated ball,
evolution and field animation systems are separate audits. Current doubles
still lack the complete ordinary attack animation path. Whole-game parity,
complete rendering and full platform acceptance remain open.
