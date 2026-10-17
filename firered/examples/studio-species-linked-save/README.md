# Integrated species/progression/dex saving

Growth records use a five-file composite revision. A shared `record_value` decoder now feeds both ordinary reads and locked pending revision comparisons, with decoded snapshots cached per pass. Species stat writes can rebase unchanged progression; another species' progression can follow growth writes; stale/missing or actually changed records are not rebased. Live progression forms accept new revisions. Machine bitmap changes still require the existing explicit species-domain merge rather than pretending the species row is unchanged.

Assistant proposal links distinguish progression and dex targets and open them in the integrated species editor. Growth and dex sections have precise scroll targets.

Evidence:
- `backend.log`: four focused composite progression tests, including stat save, cross-species growth, changed TM bitmap exclusion and stale/missing progression.
- `revision-regression.log`: nine tests (four new plus five shared-source regression cases).
- `browser-verified/report.json`: real isolated API with deterministic proposal transport; growth/dex links, stats-first independent saves finishing proposal, retained progression draft values/new revisions; then growth-first with dirty base HP preserves stats and merges TM bits; reload and final save. Source unchanged. Screenshot inspected.
- `runtime-verified/report.json`: final browser values compiled into an owned game. Actual game dex loads HP37 and expected TM bitmaps; the game's Growth loader reads fast experience and all 58 machine flags; dex text loader reads final height.
- `payload-equivalence.json`: compiled species/growth/dex values match final browser values exactly.
- `current-build/report.json`: refreshed local server and current game keyboard/refresh smoke.

Initial browser diagnostic used the internal base_hp identifier as a visible label; corrected to HP. Initial runtime test assumed a growth field on FireRedGame; actual gameplay uses Growth::load(), now used by the accepted fixture. No engine change, new model call, formal game content or user save modification. This does not establish arbitrary composite-version or concurrent/cross-tab save handling, and whole-game authoring remains incomplete.
