# Editable trainer-card chrome tiles

The pixel editor exposes lossless 128×96 sheets: 192 native 8×8 tiles with
separate 16-colour palettes for BLUE/GREEN/BRONZE/SILVER/GOLD banks 0–2 and
FEMALE_1. Copies start unbound. Binding `trainer_card_tiles` uses the shared
asset operations and project preview. Original front/back tilemaps and flips
are retained; text, badges, photos and stickers remain independent.

Validation so far:
- `backend.log`: four tests pass, including exact repacking to native tile bytes,
  all 16 palettes, target validation and projected card assets.
- `runtime.log`: eight card tests pass, including pixel-for-pixel copied-sheet
  equivalence across both genders/five front colours and both back variants;
  modifying a bound palette changes actual card pixels.
- `browser.log`: native copy, pixel edit/undo, 16 binding targets, bind/undo/redo/
  unbind; screenshot inspected. `wasm-build.log`: local build passed.

This exposed and fixed a pre-existing female palette offset error: female_bg
contains only 16 colours at offset 240, not another 48-colour palette whose
bank 1 would start at 256 (out of bounds).

Not a card layout editor: tilemap rearrangement/text placement remain outside
this resource binding. No real AI task or isolated persisted-art acceptance
has been run for these new sheets yet. Browser scene evidence is separate.

Final browser scene check passes (`scene-browser.log`): built front/back retain
native colours; draft front/back display edited palette with independent text,
portrait and stickers. Screenshots inspected; default RED name restored in
the draft front path. No content saves or local-storage changes. The magenta
background is an intentionally obvious test palette, not finished art.
