# Live double action continuations

Ordinary live double turns previously executed all four selected actions
synchronously on choosing the second player move, except when Focus Punch,
faint rewards or learning interrupted them. Messages were displayed later.
This applied later PP, Random, HP and residual effects before preceding
controllers/pages finished, preventing a faithful animation handoff.

Live shared constructors now enable action continuations. After each action,
item or switch that produces controller pages, the saved action list/order
and next index remain pending until those pages finish. Later PP and Random
and the end-of-turn pass remain untouched while the current messages wait.
The existing reward/learning continuation remains intact, including Ask.
Standalone seeded component fixtures retain their synchronous resolution API.

The selected player-switch path also now runs the same weather, Intimidate
and Trace entry effects as opponent switches; it previously ran only
Intimidate. Two new tests check sequential PP/residual consumption, no later
Random during a wait, one residual pass after all four actions, and switch
weather before the partner action. Existing live learning coverage also passes.

Native QA uses a private v57 checkpoint with Twins defeat removed, a lead
GROWL fixture and unique player speeds. Actual Route14 interaction and both
move selections reach the first action. For 45 idle callbacks, only field
VBlank advances Random; partner PP and both teams' HP remain unchanged.
After normal message paging the partner resumes and spends its PP once.
The original checkpoint is unchanged. Evidence and full regression results:
assets/recreation-double-action-callbacks.

This is the action-controller prerequisite for ordinary double attack
animations, not completion of those animations. A move still calculates its
internal target/hit/secondary sequence synchronously; intra-move animation,
HP interpolation and original battle-script instruction phases remain open.
The ordinary animation path must be added with those boundaries preserved.
No whole-game completion is claimed.
