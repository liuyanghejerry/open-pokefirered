# MapMusic control states and runtime transitions

`firered-data/src/map_music.rs` implements original sound.c control storage:
current/next song halfwords, state byte and fade-in speed byte. Main state1
starts its pending song, states0/2/3/4 and unknown states hold, state5 waits for
TRACK to clear, states6/7 additionally wait for Task_Fanfare to be inactive.
State6 plays next song; state7 starts it with fade-in, then clears fade-in speed.
Setters retain unrelated storage, including stale fade-in speed. Replacing a
pending transition changes the target without restarting the current fade.

The immutable `trace.csv` contains 2520 unmodified BPRE CPU calls. Seven operations
(Main, Reset, PlayNew, Stop, FadeOut, FadeOutAndPlay, FadeOutAndFadeIn), ten initial
states0–8/255, active/inactive tracks, real present/absent Task_Fanfare, target
songs0/293/65535 and speeds0/4/255. Main samples actual hardware functions; setter
samples preserve a pre-existing fade interval9 unless a new fade should start.
Captured current/next/state/fadeIn/ready match independent original-source audits
and every Rust fixture row. SHA256:
`a33dff0e3033653556cb8b63b79d0c460f17d39ea690f34520580460e326a561`.
This is controlled function evidence, not natural full scheduler/PCM equivalence.

```sh
python3 firered/tools/compare/verify_map_music_transition_rom.py \
  --rom assets/recreation-oracle-resumed/rom.gba \
  --state assets/recreation-oracle-resumed/states/pallet_outdoor.ss1 \
  --output assets/recreation-map-music-transition-rom/replay
```

SfxBus consumes the real MapMusic control owner. `playbgm` queues state1 and
supports its save flag. `fadenewbgm`/`fadedefaultbgm` request speed8 state6 instead
of immediately replacing the fading song. Special field music checks current
music before queueing state1, avoiding unnecessary restarts. Evolution learning
uses its original StopMapMusic + SpecialMusic pair before each move row.
MapMusicMain runs after Game callbacks, as src/main.c does, then the existing
logical FadeOutBody clock advances. Ordinary fanfare counters run before this
poll, so transitions wait for the task's zero-counter destroy callback. Direct
scene/battle BGM helpers still need a complete call-site audit against original
PlayBGM versus PlayNewMapMusic; this batch does not prove every producer.

State7 emits the new song followed by a fade-in command; logical gain starts at
zero. Speed0 does not advance gain. The PCM mixer also retains a loaded loop at
zero gain for speed0 fade-in instead of forcing speed1. The prior 510-row stop
fixture remains required and covers the sound tick/poll arithmetic separately.
General temporary fades, raw track interpreter, fanfare/script wait ownership,
Quest Log playback and all native scheduler phases still need broader verification.

Linux QA exercises the real S.S. Anne OnFrame departure script from a private
checkpoint with existing map music settled before the trigger. SURF begins only
after speed8 fade. Rendering this scene exposed an existing wake-frame crash:
ANIMCMD_FRAME(8) advances eight32-byte tiles (256 bytes); old code advanced512
bytes into a512-byte sheet. Correct frame stride now renders both wake pictures,
with all four smoke pictures also exercised. This is not complete fresh-game
ship story acceptance. Rope/DIG/natural cave-entry scenarios are rerun to check
music gating, hidden arrival and restoration of input after the clock change.

Final runtime/CPU/source/check evidence is recorded in
`assets/recreation-map-music-transition-rom/acceptance.json`. No complete game
or all-platform acceptance is claimed.

Screenshot review also exposed incomplete S.S. Anne hull drawing (only a small
component is visible). Original graphics info is128x64/4096 bytes with
gObjectEventSpriteOamTables_128x64. The current ID151 dimensions are already128x64; original subsprite tables
contain four64x32 pieces with tile offsets0/32/64/96 and per-piece priorities1/2.
The subsequent [object subsprite batch](../regression-object-subsprites/README.md)
restores the complete hull and validates the full departure excerpt. The historical
music receipt retains its original scope; its audio/absence-of-crash checks alone
do not certify the full ship scene.
