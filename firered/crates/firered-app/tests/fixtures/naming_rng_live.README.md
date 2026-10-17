# Original naming-exit RNG trace

`naming_rng_live.csv` is a 1,200-sample BPRE trace from the user-supplied private ROM, SHA1 `41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc`.

The mGBA Lua capture tool is `firered/tools/compare/trace_naming_rng_rom.lua`. Set `RNG_TRACE_STATES` to a private directory containing `boy-ready.ss1`, `girl-ready.ss1`, and `rival-ready.ss1`, and `RNG_TRACE_OUT` to the output CSV, then invoke the tool with the private ROM through an mGBA Lua runner. It records before each `runFrame`, presses A at frame 15 and releases at 16. Neither the ROM nor the savestates are included in the fixture.

The original captures were byte-identical, SHA256 `8e7eb00ba3e25c7fa428f26d65313c08c5805b6893b848da1ea764c50afefd99`, but used an unaligned GBA bus read32 for the ID. The corrected tool reconstructs the four ID bytes with read8; two corrected captures are byte-identical, SHA256 `4a289cfd575d4c4d54fdf632bcd49652c3c8eff344a0245ac9126fe0c04e9e33`. Only trainer_id changes (800 rows); RNG, Timer1, generated lower, case and frame are unchanged. Historical data and the correction audit are retained in assets/recreation-startup-id-live. The corrected ID is zero in all 1,200 pre-NewGameInitData samples.

Addresses: RNG `03005000`, Timer1 low/control `04000104/04000106`, generated trainer-ID lower `02020000`, save-block-2 pointer `0300500c` and trainer ID at pointed address +10. The addresses were confirmed from the ROM routines in the startup arithmetic probe.

The engine test supplies each segment's observed raw RNG state and checks only the subsequent one-LCG-per-frame idle segments (boy/girl 40–399; rival 0–399). It does not reconstruct the original naming screen, Timer1 CPU cycles, player reseeding, boot phase, or final new-game ID. Those remain separate integration requirements.
