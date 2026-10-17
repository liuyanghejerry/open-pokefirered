# Revealed Marowak spirit: capture rule

The existing Tower 6F story battle now carries an explicit ghost-battle flag.
Every ball, including Master Ball, is consumed and dodged before catch odds.
The ball stays closed, the enemy stays visible, and the enemy receives its turn.
Living wild Marowak remain catchable. The animation uses the port’s anchors;
its trajectory is not claimed to be a frame-perfect ROM reproduction.

Primary references:
- https://github.com/pret/pokefirered/blob/master/src/battle_script_commands.c (`Cmd_handleballthrow`)
- https://github.com/pret/pokefirered/blob/master/src/item_use.c (`BattleUseFunc_PokeBallEtc`)
- https://github.com/pret/pokefirered/blob/master/data/battle_scripts_2.s (`BattleScript_GhostBallDodge`)
- https://github.com/pret/pokefirered/blob/master/src/battle_anim_special.c (`GhostBallDodge`, `GhostBallDodge2`)

This fixes capture in the existing revealed story encounter only. Generic
StartMarowakBattle authoring, unidentified ghosts without the Scope, revelation
art/animation, and native script result/scene-flag timing remain unfinished.
No production script was marked runnable as part of this change.
No user saves or authored content were changed. Browser visual acceptance of
the new dodge is still pending; tests cover battle update/animation completion,
consumption, enemy turn, ordinary capture, and story battle flag wiring.
