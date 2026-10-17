# Player sprite animation integration

Player animation now has an independent native ObjectAnimation state. Scripted
walk/slide/run/jump/face/in-place actions and ordinary walk/run/turn/bump/push
inputs select programs at action entry; callback completion pauses before
AnimateSprite. Inanimate gates selection while an existing program continues.
The normal and bike renderers use the original Red/Green picture tables, size,
centre anchor and both OAM flips. Running uses its own pictures and 5/3 timing.

Unlike fixed NPCs, the native MOVEMENT_TYPE_PLAYER ordinary callback delegates
to NoMovement2 (`field_player_avatar.c:126-135`). It does not invent a face action
under a script lock. Input handling or a held action chooses the animation.
The museum entrance test caught an incorrect NPC-style initialization; the
original 7/7 then 2/2 museum assertions remain unchanged after fixing runtime.

The tests cover four boundaries:

- Common held actions: 248 original Oak CPU frames, nine animation fields,
  applied to the player's real ScriptMovement path. The first twenty programs
  of the original Oak and player tables are explicitly checked equal. This is
  shared callback evidence, **not an original player-scene CPU trace**.
- Running: eight original PlayerRunDown callbacks select pictures
  9,9,9,9,9,10,10,10; every opaque texel of the actual rendered result matches
  the native picture bank. This is program/source and port render validation,
  not an original ROM screen comparison.
- Inanimate + slide: preserves the previous right program while coordinates
  and logical facing move down; Continue recreates a new sprite phase.
- Slow wall bump: ordinary input and real scripted Slow in-place actions have
  identical complete animation state at every one of 32 callbacks. The final
  callback extends delay before pausing, preserving delay1. ContinueAnim loads
  FRAME duration-1, so a hand estimate of delay2 was incorrect.

The older consecutive slow-beat test now uses real ScriptMovement registration
and locks, rather than an unbound engine task that advances two instructions
in one callback. It retains all 64 picture assertions and adds held Finished
checks at callbacks 32 and 64.

Linux evidence relocates a private m36 checkpoint to Pallet (8,10), facing right.
A real Right press followed by idle callbacks advances one tile to (9,10), with
native pictures8/2 and paused landing. Initial debug input stepping includes a
release callback; the run records fifteen observations across sixteen game
callbacks. Source, trace, screenshots and protected checkpoint hash are in
`assets/recreation-player-clock-cli/`. The initial incorrect sixteen repeated
input-step sampler (which advances thirty-two callbacks and two tiles) is kept
under `initial-input/` with its failed assertion.

Final results are in `assets/recreation-player-clock-acceptance.json` and both
project ledgers. The final complete app log is `recreation-player-clock-full-app-current.log`.

Surf/fishing/show-mon and other special avatar graphics/animations, the door
warp's current task pose bridge, complete physical free-player/NPC/effect
scheduling, full object-state snapshots, natural Quest Log/Continue playback,
whole-story fresh-game acceptance and all-platform acceptance remain open.
