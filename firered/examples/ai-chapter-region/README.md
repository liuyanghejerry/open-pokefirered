# Real Codex region integration — rejected attempt

Job `6e1c92325b9d47a6ba7aff463dbd0132` received the full pending Spring Garden
chapter (including the validated AI greeting and ImageGen gardener) and was
asked to add the chapter to both authoring region layout and the player atlas.
It returned a content batch rewriting both full documents. Shared validation
rejected the result with 地区底图格无效 before application or saving.

`job.json` preserves `rejected_plan`: kanto has 300 cells, spring has 300 cells,
but the unrelated existing johto region was incorrectly copied as 310 cells.
No successful proposal.json or browser/runtime acceptance is claimed.
This is evidence for adding surgical region-creation tools that preserve
existing atlas cells rather than asking models to repeat whole documents.

`scenario-tests.log`: 14 scenario-validator tests pass after adding read-only
world_region/map_section/menu_region/fly_unlocked assertions. These cannot set
flags, open menus directly, or grant flight. Browser acceptance script has been
prepared but not run because the proposal was rejected. A menu-input scenario
preparation script remains at /tmp/prepare-spring-region-scenario.py; generate
an archived scenario only from a valid replacement proposal.

Next: add surgical world/authoring region creation tools, test preservation of
unrelated data, then launch a new real task with the unchanged chapter context.
Do not manually repair the rejected model output and label it a model success.
