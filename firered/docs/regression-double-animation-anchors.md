# Double animation flank anchors

MoveAnim previously retained the single-battle centres (72,80)/(176,40)
when DoubleBattle used it for Focus Punch preparation and initial ability
animations. The pictures were drawn at doubles positions while script
particles and coordinate-dependent tasks read the single centres.

A freshly constructed animation can now bind its player/opponent pair to
the actual flanks. Original battle_anim_mons.c:31–48 sBattlerCoords contains:
player left (32,80), opponent left (200,40), player right (90,88), opponent
right (152,32). Focus setup binds its named slot; initial Intimidate uses the
actual target slot. The interpreter and existing four-picture draw path read
the same positions.

Picture offset/width/height now read the actual named side's species and
front/back attributes. The old ANIM_TARGET path assumed the opposite side
of the attacker, which was incorrect when attacker and target were the same
battler. Original GetBattlerSpriteCoordAttr selects party/coords by the
battler's side, not by whether the script calls it ANIM_TARGET.

Three tests cover eight opposite-side attacker/flank combinations against
literal original coordinates, self-target species attributes on both sides,
and both live Focus constructors plus the second Intimidate target. Native
QA uses a private v57 fixture with right-player Focus Punch and checks actual
animation anchors [90,88]/[90,88], pair [90,88]/[152,32], and no ordinary
move PP paid during preparation. The debugger now exposes current double
animation label/frame/actor/anchors for this verification.

Native screenshots and full regression results are in
assets/recreation-double-animation-anchors. The fixture alters moves/speeds
and removes the Twins defeated marker; it is not a naturally obtained legal
Oddish Focus Punch. The original checkpoint is unchanged. Capture follows
the actor through called labels rather than treating a child script label
as the end of the animation.

This fixes currently played one-battler general animations and supports
binding the chosen opposite-side pair. It does not add ordinary double move
animations or implement independent same-side partner/ANIM_*_PARTNER
identities in the interpreter's two-anchor model. Original CPU phase,
complete four-battler palette/renderer behavior and full-game completion
remain unproven. Source-backed coordinates and current native rendering are
the acceptance scope, not an original framebuffer comparison.
