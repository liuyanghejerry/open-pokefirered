# Ghost battle service — engine and draft integration

`StartMarowakBattle` now starts the configured scripted enemy and waits for
battle completion. It returns VAR_RESULT=0 for victory, 1 otherwise; loss uses
the existing whiteout/script-abort path. The native Tower script's victory and
retreat branches are tested with injected battle results, without changing its
instructions or enabling its coordinate dispatch.

Unidentified ghost battles cancel moves without PP expenditure; ordinary
Tower encounters without SILPH_SCOPE use this state too. The ghost dodges
balls, allows escape, suppresses Trace/Intimidate, and ignores enemy weather
chip. Rendering uses the original indexed ghost art with palette index 0
transparent. Species remains available in editor diagnostics, not the name
shown in the game. Native and draft tests are distinct from actual browser
input coverage recorded in browser.log.

Source image:
https://github.com/pret/pokefirered/blob/037335f4c725d7c9aecdac87066f2002b4bd7e14/graphics/pokemon/ghost/front.png

The asset `assets/battle_ghost.rgba` is 64×64 row-major RGBA, derived by reading
the PNG palette and assigning alpha 0 to index 0 and 255 otherwise. SHA-256:
0107c1cebf9338957c8d628f0bd7f45b8d4cfdee0652901f0c5f3be768d80bd5

Rules checked against pret/pokefirered battle_util.c (CANCELLER_GHOST,
AbilityBattleEffects), battle_main.c (TryRunFromBattle), battle_setup.c
(StartMarowakBattle/CB2_EndMarowakBattle), battle_script_commands.c
(Cmd_weatherdamage), and battle_gfx_sfx_util.c (DecompressGhostFrontPic).

Still pending: native coordinate-script migration; Scope revelation animation;
native fixed female/Serious/31-IV enemy creation; full saved-edit/real-victory
chapter acceptance; editable ghost art binding. The AI schema states the
current service limitations. No claim of whole-game completion.
