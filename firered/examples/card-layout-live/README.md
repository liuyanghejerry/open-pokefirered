# Unsaved trainer-card layout in the real scene

Projected authoring card_layout is passed alongside card_assets into the actual
WASM scene configuration. Each Game holds its own validated CardLayout; there
is no global preview replacement. Explicit disabled layout restores native
maps rather than silently falling back to saved customization. Both front and
back compose from the same draft underlay.

`backend.log`: two authoring tests passed, including projected copy isolation.
`runtime.log`: nine trainer-card tests passed, including enabled change, disable
restore, removal restore and malformed entries. Local WASM build passed.
Browser test compares built/draft front/back: edited top border must differ,
rows 16–79 remain pixel-identical; content saves and local-storage changes must
remain zero. Final rerun after back-underlay adjustment is in browser.log.

Text/control placement is not implemented by this tilemap change.

Final browser rerun passed after the underlay adjustment. Both draft screenshots
visually inspected; edited border is visible and dynamic card content remains.
