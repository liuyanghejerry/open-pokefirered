# Native move-healing controllers 003

Pinned original: `pret/pokefirered` commit
`037335f4c725d7c9aecdac87066f2002b4bd7e14`, FireRed U BPRE revision 0.

Run from any working directory:

```sh
python3 /absolute/path/to/healing-controller-native-003/reproduce.py
```

Requires Python 3 and a GNU-compatible `cc`. The runner compiles into a fresh
system temporary directory and writes no repository files. No ROM, upstream
checkout, network, Cargo or Rust result is needed to reproduce the C traces.

The native-controller source includes 46 complete original functions and nine
original structs; function hashes and locations are preserved in the inventory.
It executes the command packets, player/opponent movie controller states, native
HP-bar arithmetic and graphical tile counts, real GetMonData3/SetMonData HP
fields at nonzero party indexes, and controller acknowledgement. Original
CallCallbacks, BattleMainCB1/CB2 and RunBattleScriptCommands additionally execute
the script-before-controller order. They do not execute a whole natural battle.

| Trace | Cases | Rows | SHA256 |
| --- | ---: | ---: | --- |
| Native command gates | 37 | 768 | `c6ccc13828e664f46959cec96232596e208a272790f3a4d1fd425206af302810` |
| Native controller callbacks | 26 | 3988 | `8f54104e7aaf4a4d5fba2ddf4bd480e591620de7e641ad3b97e260e0ad4cc26f` |
| Native main callback scheduling | 16 | 980 | `656a3aca700ba85949a76a44ee0a58cc0a877ec7534c3097a9de09272e3d32a5` |
| Native SE busy timeout | 14 | 398 | `0b14ebbfc71e259a2a0d025c7bd0c4a4e1084429e9a73c47901c98e877ed14a5` |

The SE experiment executes complete original IsBattleSEPlaying, IsSEPlaying
and m4aMPlayStop bodies, including the 29th/30th busy observations, independent
battler timers, real pause-state writes and subsequent idle observation.
TrackStop is a counted one-track host leaf; this does not prove audible PCM.

Movie-VM end, substitute special-animation end and printer end are explicitly
admitted engine events. They neither run the actual animation/text engines nor
advance the script/HP/party data themselves. VRAM drawing, sound, status effects,
complete Main/IRQ/PPU and a full action/turn are outside this experiment. Exact
leaf adapters and exercised branches are listed in `provenance.json` and
`owner-boundaries.json`. Presence of a complete original body does not prove all
its branches ran. The target-heal Present case admits that original command
boundary; it does not execute Present's random choice, accuracy or type checks.
