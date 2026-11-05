# Elevator initial position witness

Run `reproduce.py --reference /pinned/pokefirered --output /new/output`.
The complete literal original InitElevatorFloorSelectMenuPos is compiled at O0
and O2 with every425 original map ID plus two invalid IDs. Prior globals are
seeded9 before every call, checking their reset as well as returned row and
scroll. See report.json for function/trace hashes and the pinned source.

The host Save/warp structs are typed leaves. This does not prove GBA ABI,
Task8/resource lifetime or timing.
