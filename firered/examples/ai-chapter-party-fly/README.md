# Real AI chapter: party FLY

The unchanged region proposal from `../ai-chapter-region-surgical` is tested
with the entire previous chapter and 132 actual-input steps.

`runtime/report.json` passed with source assets unchanged. Starter fixture has
badge 3 and adds FLY to the lead moveset; no arbitrary quest flags are injected.
The scenario enters the party submenu through ordinary inputs. Before the
quest, FLY has no unlocked Spring destination and A stays on the map; B returns
to Party. The existing battle, rewards and egg quest then complete normally.
Afterward the actor walks off the landing tile, selects FLY through Party,
lands at (3,5), reloads and retains location and completion/egg flags.
Screenshots 052, 124 and 128 inspected: locked map, unlocked destination and
CHARMANDER flight notice. This revealed long destination labels clipping; the
follow-up renderer uses short sidebar labels and a wider selected-name line.
`runtime-labels` records the separate check of that rendering change.

The scenario validator accepts unique initial badge numbers 1–8 only. Fifteen
unit tests passed, including rejection of duplicates, bools, unknown badges,
arbitrary startup flags and mid-scenario badge mutation.

The follow-up `runtime-labels/report.json` passed all 132 steps and preserved
source assets. Screenshot 124 inspected: FLY 1/1, abbreviated sidebar label,
full SPRING GARDEN on the selected-name line, controls below without overlap.
Local WASM build also passed.
