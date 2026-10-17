# Whole-sprite frame vision for Codex

The selected 64×64 frame remains attachment 1. Attachment 2 contains all three frames with zero-based labels and a display-only selected-frame star. Both are rendered from the submitted unsaved indexed asset snapshot. The fixture uses the previous visual-review bird: frame 1 mirrors frame 0; frame 2 shifts frame 0 upward by eight pixels. This is a test fixture, not new final artwork.

Real task `ceadb061b72f458c80c9edc75d620d1d` completed with exit 0 and no operations. Its unmodified answer identifies right/left/right facing, the mirror relationship and upward shift/top clipping. It correctly identifies selected frame 1 and does not claim static images establish animation playback. The returned attachment metadata and hashes exactly match `attachments.json` and archived PNGs.

The real browser restores that task without another model call, displays selected-frame and all-frame metadata and the review, and leaves the imported pixel draft unchanged. No content-save request occurs. Screenshot inspected. Python visual/assistant/request/guide regression: 27 passed, including 9-frame, 64-frame and maximum-area sprites, exact pixels/coordinates, input preservation, single-frame omission, and actual CLI image arguments via a test executable.

This covers all frames of the selected sprite, not all assets in a project or runtime animation acceptance. Extra frame context does not expand the allowed edit selection.
