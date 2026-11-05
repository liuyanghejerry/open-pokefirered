# Script-list window raster witness

66 indexed windows cover both admitted original lists, all six scroll offsets
and every visible cursor row, including the clipped seventh powder row.

`reproduce.py --reference /path/to/pinned/pokefirered --output /new/output`
compiles complete literal original ListMenuPrint, ListMenuPrintEntries,
ListMenuDrawCursor, RenderText and its wait helpers together with qualified
original glyph decompression. Both O0 and O2 must emit the same windows.
`report.json` records the pinned reference and each source function hash.

The immediate text-printer registration and CopyGlyphToWindow are host leaves.
The witness proves indexed list contents; it does not prove GBA ABI, resource
allocation, Task8 timing, frame tiles, BG maps, OAM or VBlank. Input geometry is
computed from the original raw label/font widths and the source width formula.
