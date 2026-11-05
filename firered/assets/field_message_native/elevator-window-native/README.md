# Elevator current-floor window witness

Run `reproduce.py --reference /pinned/pokefirered --output /new/output`.
All16 valid original floor indices use the complete original
DrawElevatorCurrentFloorWindow, RenderText and qualified glyph decompression.
O0 and O2 must emit identical56x32indexed buffers. The source template,
frame tile0x21D/palette13 and two printer origins are checked by typed leaves.

The instant text registration and simple NORMAL string-width leaf are host
adapters. Allocation, native ABI, BG maps, DMA and frame-tile pixels are not
proved by this buffer fixture. Frame pixels are separately checked against the
existing original C fixed-standard-frame money-window RGBA witness.
