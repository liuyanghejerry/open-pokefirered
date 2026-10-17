# Manual region creation

Moved creation from the unselected-map inspector to a persistent toolbar button
in both region views. The dialog validates identifier, duplicate IDs, 80-character
name and 64-region limit; player atlas creation supports initial terrain.

`browser.log` proves creation in both views, duplicate rejection, undo/redo,
reload persistence, initial terrain, and shared project transaction validation.
No source save requests or page errors. Both canvas screenshots inspected.
