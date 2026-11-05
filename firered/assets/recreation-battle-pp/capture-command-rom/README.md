# Complete retail capture command

`fixtures.json` records 1061 executions of the unmodified BPRE 1.0
`Cmd_handleballthrow` at `0x0802D434`. The user's ROM is required and is never
copied into this directory. Its SHA1 and the exact command-span SHA256 are in
`provenance.json`.

Reproduce with Python and `unicorn` installed:

```
python tools/compare/verify_capture_command_rom.py "/path/to/FireRed.gba" \
  --check assets/recreation-battle-pp/capture-command-rom/fixtures.json
```

The CPU executes native Random, both division routines (including division by
zero), controller buffer-A publication, exec-bit marking, encrypted SetMonData
and CalculatePlayerPartyCount. The only replaced leaves are current-map-type
and caught-Dex queries plus BIOS integer square root. Their admitted inputs
and observed calls are recorded. There is no host-C negative array indexing:
Master Ball reads the actual preceding ROM byte at `0x08250891`.

Coverage includes all twelve balls, outcomes0–6, branch precedence, all256
Timer counter bytes, all256 Safari-factor bytes, conditional bonuses, status
bits, odds254/255, busy exec masks, all four actors, six physical enemy-party
slots, party count0/5/6, saturated catch-attempt counters and native RNG state.
The native packet must appear only in the acting battler's buffer. A caught
ball may change only the selected physical party slot's ball bits/checksum.

Inputs are prepared command-boundary states. Species0, level255, extreme Safari
factors and overlapping status bits are diagnostic controls; this does not
assert that every input is a naturally reachable battle.

The Timer multiplier is assigned to a native u8 **before** the cap at40.
Counter246 therefore gives0, counter255 gives9. The results counter itself
saturates at255 (`battle_main.c`, pinned source in provenance). These fixtures
also confirm that the retail Master Ball consumes one Random before forcing
success, and automatic odds above254 consume no shake Random.

This proves the admitted command, not its text/status-icon prefix, movie,
controller ACK timing, battle VM/result/Dex/nickname/delivery scheduler,
natural gameplay or complete pixel equivalence. Those remain separate work.

The portable calculation is `firered-data/src/capture_native.rs`. Its test
compares all 1061 existing ROM rows, including RNG state/call counts, branch
precedence, typed controller packet/script/chooser and enemy-party write
requests. This does not prove that the live game publishes those requests
through the original controller or executes the original Special movie.
The current Battle bridge shares this calculation for stock ordinary balls
and Safari balls; authored ball rules retain their separate behavior.

`safari-status.json` adds seven diagnostic Safari status inputs. Reproduce
without changing the original 1061-row fixture:

    python3 firered/tools/compare/reproduce_safari_status_rom.py "assets/Pokemon - Fire Red.GBA" --check firered/assets/recreation-battle-pp/capture-command-rom/safari-status.json

Use the same Unicorn environment as `verify_capture_command_rom.py`. These
prepared nonzero statuses, and factor bytes above the naturally reachable
Safari range, are command-boundary controls rather than natural encounters.
The original cast to u8 must wrap; replacing it with a 255 clamp changes
factor21 from an actual break-out to a catch for the recorded seed.
