# Script resource operands

Shared typed-resource validation now runs for AI previews, atomic saves and direct script saves. It resolves explicit item/species/move/trainer/menu symbols and declared text parameters, including trainer introduction/defeat messages, using final batch/context records. Native unchanged rows remain untouched, and unrelated script drafts do not block an independent proposal. Numeric/variable operands keep existing interpreter semantics; this is not complete static interpretation.

Script reads expose `script_operands` metadata. The manual flow editor attaches resource datalists, including browser-only new resources. Trainer tokens use the stable trainer ID, not the displayed person name.

Accepted evidence:
- `backend-verified.log`: 14 tests, including invalid symbols, cross-namespace error, missing trainer dialogue, direct/batch no-write rejection, pending-record dependencies, unrelated invalid drafts and read metadata.
- `ai/report.json`: actual Codex authors a four-operation map/item/script/NPC proposal; unchanged proposal saves in isolation.
- `runtime/report.json`: compiled actual proposal; the NPC's native acquisition macro places the custom item in the bag and returns to its script.
- `browser-verified/report.json`: native/pending item and stable trainer suggestions; invalid group save is rejected with every draft retained, correction saves and survives refresh.
- `current-backend.json`: current live 8081 backend rejects an invalid item symbol with a Chinese resource error.
- `current-build/report.json`: current local preview keyboard movement, position refresh, FireRed boot and FPS.

Earlier backend diagnostics caught a stable-ID/display-name distinction for trainers and a test fixture using a noncatalog arity. The earlier browser run used the wrong accessibility role for an input with suggestions (combobox); the accepted test selects its accessible label. No source game test scene or user save was changed. Whole-game editing completion remains unproven.
