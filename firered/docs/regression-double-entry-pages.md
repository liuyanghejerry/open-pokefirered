# Initial double ability pages

The former live double intro applied all entry effects together and opened
Choose immediately. Their queued messages remained until turn resolution.
Live doubles now enter DPhase::Entry, wait for both send-out materializations,
then run the initial speed sort and scan separate weather, Intimidate-target
and Trace events. Each event applies when reached, instead of applying later
weather or the second Intimidate target before the prior page finishes.
Choose and its bounce begin only after the queue is consumed.

Ability pages use the existing battle control-code printer. A/B accelerate
glyphs but do not shorten script waits; menu actions are not accepted during
Entry. Trace uses the original short pause (32) and long waitmessage (64).
Weather uses print/controller completion, then General_Rain/Sun/Sandstorm.
Intimidate uses General_StatsChange before its text, native attack-minus-one
table argument 22, then waitmessage 64. Animation sound events are forwarded.
The existing four-battler animation draw path is shared with Focus Punch.
Weather and Trace messages now use the original strings' explicit newlines,
weather wording, opponent prefix and ability-name spaces. This avoids the
sun message clipping off the right side of the textbox.

Source references: battle_scripts_1.s:3918–3924,3932–3936,3979–4019;
battle_message.c:263,279,284–285; battle_script_commands.c:3934–3955;
include/battle_anim.h STAT_ANIM_MINUS1=22.

Three tests verify sequential weather changes, animations and no actions
while entry pages remain; Intimidate target mutations on separate pages;
and unskippable Trace pause/wait with held A. Existing fixtures now wait
through Entry rather than treating four A presses as a settled menu. Separate
healthbox timing tests explicitly isolate their clock and retain old slide
position assertions. Message assertions observe initial generation, then
verify the queue is empty at Choose instead of requiring turn-one leakage.

Native QA uses a private controlled v57 fixture (Twins defeated marker
removed, fast Drizzle and slow Drought abilities/speeds). Actual Route14 NPC
interaction reaches native send-out, then rain and sun pages, weather 0->1->2,
and finally the action prompt. Screenshots are inspected. This fixture is
not a naturally acquired legal party; the source checkpoint is unchanged.
Results and source hashes: assets/recreation-double-entry-pages.

This stage verifies sequential entry behavior and visible pages, not exact
original CPU/controller callback timing. Printer registration versus the
short pause, empty/guarded Intimidate scans and per-instruction return timing
still need an original trace. Forecast changes and weather-form callbacks
are not covered. The following animation-shared-rng stage bridges implemented live MoveAnim
Random calls; see regression-animation-shared-rng.md. Missing original
callbacks and other dedicated animation systems remain separate audits. Standalone seeded
constructors retain immediate component initialization; their prequeued
messages lack the live typed animation plan. No complete renderer or
whole-game completion is claimed.
