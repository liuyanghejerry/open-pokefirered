# Optional asset bundle overview attachments

The assistant checkbox includes four possible contact sheets from the current unsaved bundle: tiles, metatiles, prefabs and the first frame of each sprite. All items of every nonempty group are included, with numbered labels mapped to IDs and thumbnail rectangles in `attachments.json`. Larger items are explicitly marked downsampled. Selected-item and selected-sprite frame attachments retain their existing exact views.

The PNGs here are deterministic renderer fixtures, not generated art. Composite flips/layers and transparency use the same raster implementation as selected-item previews. Python tests cover all groups, maximum 1024 tiles in a bounded sheet, exact rendered pixels and unchanged source data. A test CLI process verifies six image arguments (selected item, sprite frames and four groups). Related regression: 29 passed.

The browser captures requests without invoking a model: checked includes the exact unsaved bundle and overview flag; unchecked omits the flag; other editor contexts reject the option without sending a request. No formal content or player-save writes occur. No new real-model overview task or runtime art acceptance was performed.
