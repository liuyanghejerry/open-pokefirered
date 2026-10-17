# PokeballsTrail side selection

Live Game now chooses the first side from its shared Random stream at
PokeballsTrail_Main, after Init. Selection consumes exactly one Random;
subsequent balls alternate sides and crossing/end callbacks consume none.
The old play_frames parity substitute is removed. Standalone state fixtures
may still provide a fixed first_side and use step without a shared stream.

The original BPRE Main at 0x080d144c was located through the ROM delay table
and checked against original source. verify_trail_random_rom.py executes
Main, memcpy and Random unchanged. FieldEffectStart at 0x08083444 is
intercepted to record the four arguments for each ball; its renderer is
excluded. Controlled RAM has no VBlank or full task scheduler.

260 seeds produce 1,300 spawn rows with one original Random per Main call,
expected alternating sides, start coordinates, y rows and delays. Repeated
runs are byte-identical. Fixture SHA256:
403a1c6ac47d18cbbce83d063578cce7e74059f22f6c6bf656665c3d0138cc1f.
Rust compares every spawn row and confirms Init/end consume no draw.
Game integration checks five seeds through complete field handover: Main
has one VBlank plus one side draw; all other transition callbacks have one
VBlank, and trainer OT creation still waits until the next battle callback.

Native save-copy verification and full test results are recorded under
assets/recreation-trail-shared-rng. This accepts Random selection and its
ported task phase, not exact original CPU/VBlank ordering or the full
transition renderer. Full story, event and platform completion remains open.
