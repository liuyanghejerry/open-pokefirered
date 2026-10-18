# Original field font half-row oracle

Pinned original C source commit:037335f4c725d7c9aecdac87066f2002b4bd7e14.
`glyph.original.c` contains the literal original LUT table, LUT generator,
DecompressGlyphTile, GetLastTextColor, and original Small/Normal/Male/Female
font decompressors. Only host input/output adapters and global byte arrays are
supplied around those functions. It reads existing tracked native font assets;
no ROM or save is included.

`python3 reproduce.py --output /outside/path` compiles that C and requires exact
byte equality with `glyphs.original.bin`. The3400 records cover font0 Latin/JP
0..511, font2/4/5 Latin0..511 and available JP width-table codes0..279. Each137B
record is font,japanese,codeLE,width,height,bg,fg,shadow,128packed4bpp bytes.
The original LUT receives male BLUE8 and female RED4, so changing all dialogue
to neutral cannot satisfy the tests. Small uses0/1/2 and Normal uses1/2/3.
GlyphInfo is reset between calls for controlled unused right-tile bytes in
8px fonts; actual width/height-cropped visible pixels are also compared.

Original DecompressGlyphTile reads the high byte of each u16 for the left four
pixels, then the low byte for the right four. Reversing these halves moves most
of a5–7px glyph beyond its original width crop. For native 'T'(code206,width6),
the incorrect path leaves3 foreground pixels rather than the original12; the
original high-byte-first path matches all128 bytes. This is a font decoding
failure, not permission to change original dialogue, text colors or palettes.

Expected pixels originate in C, never another Rust implementation. This oracle
is not a full GBA/mGBA screen or arbitrary heap/font-state persistence proof.
