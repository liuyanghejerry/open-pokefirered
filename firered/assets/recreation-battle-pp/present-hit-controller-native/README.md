# Original hit healthbox callbacks

Pinned FireRed decomp `037335f4c725d7c9aecdac87066f2002b4bd7e14`, `src/pokeball.c:1273–1296`. Both complete functions, `DoHitAnimHealthboxEffect` and `SpriteCB_HitAnimHealthoxEffect`, are copied verbatim into the C file; provenance records exact body hashes and line locations.

Run `python3 reproduce.py --output /absolute/new/output/directory`. No original checkout or ROM is required. The generator compiles the C source and compares its actual stdout bytes against the frozen trace. There are 88 rows: four declared battler/healthbox mappings, initialization plus21 callbacks each. The final callback writes then clears `y2` and destroys the task. It does not add an exec flag or extend the independent32-call battler blink.

Host leaves supply an allocated invisible sprite, healthbox IDs4–7, and record destruction. The driver explicitly calls the selected callback once per admitted CB2. This certifies actual C callback writes, not original allocation/reuse, full `AnimateSprites` scheduling, composite healthbox/OAM latency, or the GBA PPU. No Rust implementation or hand-coded formula generates the expected trace.
