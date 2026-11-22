# Project reference audit

The inspector resolves literal braille messages against the game's braille table. The regression checks a valid braille label, a missing label and a braille label incorrectly used as ordinary dialogue. A null operand in a native message command uses the script's local pointer. [Integrity regressions](../../tools/test_studio_integrity.py)

AI authoring schema now exposes native graphics constants/numeric IDs, shared
frame dimensions, and the 16 dynamic object variable slots, with instructions
to verify dynamic appearances in scene previews. The schema contract test passes.

Engine target audit: inspector now reads engine.scripts records instead of the
engine metadata keys. Regression rejects a call to metadata key compiled while
accepting an actual engine script target. The current coverage counts and remaining limitations are in the [Studio coverage audit](../editor-coverage-audit/README.md).
