# Town Map access separation

The bag key item resets the party-flight mode and opens a read-only map. A does
not request a flight, and the page no longer advertises a FLY list/action.
The game also rejects FlyTo outside party-flight mode. The party field-move
path retains its existing move, badge and map checks and destination picker.

Focused native checks: three town_map tests passed (read-only with FLY/badge,
Johto artwork/region isolation, Daisy item grant). The actual party menu
FLY/SURF/WATERFALL regression passed, including cave denial, return to party
and landing at Pewter coordinates. Local WASM build passed.

The previous Spring `runtime-fly` fixture used the now-removed bag shortcut;
it remains historical evidence of destination configuration, not a valid
party-FLY acceptance test. Full Spring read-only-map scenario is re-run here.

`runtime/report.json` passed the unchanged real AI proposal and 80-step Spring
chapter in an isolated build; source assets unchanged. Scenario screenshot 028
visually inspected: SPRING map with B:back, no FLY pane. Combat, custom items,
egg reward and save/reload assertions still pass. Custom-region flight via the
party menu remains a separate pending check; only native party flight is tested
here.
