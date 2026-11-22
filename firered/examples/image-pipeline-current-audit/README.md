# Studio image import and refinement

The recorded run used the Codex import bridge. The Studio guide describes the built-in generation workflow and the service configuration for direct Images API requests. [Studio image workflows](../../docs/studio-content-tools.md)

Five backend image tests and two browser flows pass. The existing real
codex-imagegen draft 5bec1368b2d2408a827821487703b80d imports to a transparent
16x32 indexed sprite with a 16-color palette, supports pixel edits/undo/redo,
and preserves its source ID. The refinement screenshot was visually inspected.
Its final-save endpoint is mocked, so this does not prove a new persisted
resource binding. Proposal import separately checks actual storage in a temporary
directory, two retained drafts, repeated versions, invalid PNG rejection and
nine-frame 16x32 OW import; that model proposal is mocked. No generation request
or source-content save occurred in this audit.
