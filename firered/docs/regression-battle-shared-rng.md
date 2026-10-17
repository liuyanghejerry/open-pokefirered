# Battle field Random ownership

Live Game single and double battles now use the field Random stream. Each
battle-owned update adopts the latest field state, including that update's
VBlank, and commits all battle business draws before returns, field callbacks
or the next update. Single exit visual updates use the same handoff. Naming
and move-learning waits can leave the battle inactive; its next active update
adopts the intervening field VBlanks rather than resuming a detached stream.

Trainer/Tower and roamer handoffs no longer consume an arbitrary Random as a
private battle seed. Wild enemy PID remains enemy data rather than becoming
an independent combat RNG seed. Single constructors currently consume no
random calls and adopt the field audit after construction. Live double constructors receive the field stream without entry draws.
The subsequent trainer-OT stage defers entry abilities until send-out ends;
Trace then draws through the active shared update bridge.
The seeded standalone constructors remain deterministic component fixtures;
live Game uses the shared double constructor and field handoffs.

Two new integration regressions cover an actual single wild fight through
field return, with every frame's counted LCG transitions and battle/field
agreement, and shared double Trace draws. The original constructor-timing test has
since been replaced by a deferred send-out timing regression. A broader
16-test focused run passed. Final full app regression: 2,542 passed, zero
failed, 11 ignored (201.83s). Linux build and Web wasm check passed.

Golden audit changed only rng/rng_calls in the final three sight records,
each one call lower after removing the fake trainer seed. Smoke and every
other state field and original framebuffer hash remained unchanged. The
state-only golden test does not supply original visual acceptance.

A private v57 checkpoint copy used the real bag Good Rod action, hooked a
Horsea on the first cast, entered battle, idled 30 callbacks (30 shared
VBlanks), fought via ordinary A input, observed business calls entering the
field audit and returned to Route 19. The final field screenshot was captured
after the return fade settled; battle and field PNGs were inspected. The
source checkpoint was unchanged. Evidence: `assets/recreation-battle-shared-rng`.

This is the RNG ownership bridge, not complete original battle random parity.
Trainer party creation's original `OT_ID_RANDOM_NO_SHINY` uses Random32 and
retries for shiny OT values (`battle_main.c:1577–1621`, `pokemon.c:1783–1790`).
Those creation calls are now integrated after the field transition; see
regression-trainer-ot-rom/README.md. Live double abilities now wait for
send-out; precise native speed ordering and CPU timing remain pending. Animation/effect private randomness,
timer event phase and the full battle scheduler also need further audits.
No browser visual, naturally achieved League completion, complete renderer
or whole-game completion is claimed.
