# DIG / Escape Rope runtime task

Game now runs the shared departure and arrival task instead of switching maps
immediately after ShowMon or using the rope. DIG uses the selected party member's
ShowMon effect. Rope consumes the item and displays the player-name message
(`RED used the` / `ESCAPE ROPE.`), waiting for acknowledgement before departure.
Its field message window is drawn immediately, matching DisplayItemMessageOnField.
ResetInitialPlayerAvatarState affects the future loaded avatar: rope retains the
current bicycle through departure, then loads an on-foot avatar at arrival.

Departure requests existing held face movements, spins for 60 callbacks, plays
SE_WARP_IN at callback 20, then raises Sprite y2 through 11 callbacks to -88.
Map coordinates and step count stay unchanged. The camera locks when the vertical
helper requests CameraObjectReset2. The task waits for both palette completion
and the music transition gate, reads current escapeWarp, loads its destination,
and copies all eight bytes into the volatile warp cache.

Arrival starts map music and fade-in, hides the recreated player (fresh y2=0),
and waits for weather's fade-in state to end. It then reveals and lowers the
player through 22 callbacks, restores priority/subpriority/subsprite mode at -16,
and retains fixedPriority until landing spin reaches the saved direction and
its held face callback is finished. Only then are objects and input unlocked.
The completing frame retains task ownership so normal input does not clear the
final finished held movement early.

TryFadeOutOldMapMusic inspects the previous destination before escapeWarp copy.
Original BGMusicStopped delegates to IsNotWaitingForBGMStop: it returns true for
normal playing music, false for transition states 5/6/7. It does not require a
silent backend. The [MapMusic control owner](../regression-map-music-transition-rom/README.md)
follows that readiness rule. A
settled natural Route4 door entry test retains MtMoon music and completes escape.
States6/7 control is now integrated; full audio/fanfare ownership and general
native scheduler equivalence remain pending.

Controlled original-ROM evidence is inherited from the immutable
[vertical](../regression-rope-motion-rom/README.md),
[spin](../regression-rope-spin-rom/README.md), and
[escape WarpData](../regression-escape-warp-rom/README.md) fixtures. It proves
those helpers/owners, not the whole original task scheduler.

Runtime tests cover departure geometry for four directions, zero-speed music
waiting, separate palette/weather boundaries, invisible initialization, restored
Sprite fields with fixedPriority retained, final held callback/unfreeze/input,
item text/window/consumption, current-bike preservation and settled door entry.
Linux QA uses private checkpoints and actual START/BAG/USE or second-party
DIGLETT DIG/YES/ShowMon. It captures source spin/ascent, full black, hidden arrival,
descent, landing spin and restored input, then API Save/Continue. A third scenario
walks naturally from Route4 into MtMoon and settles the transition before use.

Run Linux QA from the worktree with the configured native audio dependencies:

```sh
FRLG_PROFILE=dev PYTHONPATH="$PWD/firered/scripts" \
  python3 assets/recreation-rope-task/run.py
```

Results and source hashes are in `assets/recreation-rope-task/acceptance.json`.
These prepared checkpoints do not prove fresh-game continuous main/side/event
story completion, original menu saving, exact native task priority 8/80 timing,
bag-return palette transition, full raw Avatar/ObjectEvent/Camera/Sprite/OAM,
raw departure direction NONE or all surf/bicycle sprite histories. Ordinary
SUNNY arrival uses the existing weather/palette clock; other weather and the
complete original scheduler still need implementation and verification.
