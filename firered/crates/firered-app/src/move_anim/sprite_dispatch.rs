use super::*;

impl<'a> MoveAnim<'a> {
    /// Sprite destroy-decision machine by decomp template callback, driven
    /// by the spawn argv (gBattleAnimArgs); unported templates fall back to
    /// the declared default lifetimes and set `last_sprite_default` so the
    /// caller can log them for the M571 audit.  `side` is the anchor the
    /// renderer will hang the sprite on (`anchor_override` included), which the
    /// callbacks that place a sprite in *absolute* screen coordinates need to
    /// turn that placement back into an anchor-relative one.
    pub(in crate::move_anim) fn sprite_machine(&mut self, template: &str, argv: &[i32], side: i32) -> SpriteMachine {
        let arg = |i: usize| argv.get(i).copied().unwrap_or(0);

        self.last_sprite_default = false;
        self.last_sprite_variant = 0;
        self.last_sprite_flip = (false, false);
        match template {
            "gAssistPawprintSpriteTemplate" => {
                let start = (arg(0), arg(1));
                let mut flight = LinearFlight::with_fractional_bits(arg(4), start, (arg(2), arg(3)), 4);
                flight.init = ((start.0 - self.anchor(side).coord_x()) as i16,
                               (start.1 - self.pic_offset_y_side(side)) as i16);
                // In the combined controller the creation frame's AnimateSprites pass has already run.
                if self.main_move_controller && !self.native_frame_open { flight.step(); }
                SpriteMachine::LinearFlight(flight)
            }
            "gBatonPassPokeballSpriteTemplate" => {
                let id = self.battler_slot_of(ANIM_ATTACKER);
                self.picture_matrix[id] = Some((256, 0, 0, 256));
                let mut ball = baton_pass::Ball::new(self.pic_offset_y_side(ANIM_ATTACKER) as i16);
                if self.main_move_controller && !self.native_frame_open {
                    ball.step(&mut self.picture_matrix[id], &mut self.picture_alpha[id]);
                }
                SpriteMachine::BatonPass(ball)
            }
            "gSafariBaitSpriteTemplate" | "gSafariRockTemplate" => {
                let actor = self.anchor(ANIM_ATTACKER);
                let start = [(actor.coord_x() + self.initial_x_offset(arg(0))) as i16,
                    (actor.coord_y() + arg(1)) as i16];
                // The native callback always names B_POSITION_OPPONENT_LEFT,
                // independently of the script's ANIM_TARGET placement bit.
                let target = [(self.battlers[1].coord_x() + arg(2)) as i16,
                    (self.battlers[1].coord_y() + arg(3)) as i16];
                let init = (start[0].wrapping_sub(actor.coord_x() as i16),
                    start[1].wrapping_sub(self.pic_offset_y_side(ANIM_ATTACKER) as i16));
                let state = self.safari.get_or_insert_with(|| Box::new(safari::State::new(0)));
                SpriteMachine::SafariProjectile(safari::Projectile::new(start, target, init, state))
            }
            "gWeakFrustrationAngerMarkSpriteTemplate" => {
                let actor = self.attacker_slot();
                let init = (self.initial_x_offset(arg(0)) as i16,
                    (self.battlers[actor].coord_y() + arg(1) - self.pic_offset_y_side(ANIM_ATTACKER)) as i16);
                SpriteMachine::FallingAngerMark {
                    init, wait: if self.main_move_controller && !self.native_frame_open { 19 } else { 20 },
                    falling: 0, y2: 0, direction: if actor & 1 == 0 { 1 } else { -1 },
                }
            }
            "gAngerMarkSpriteTemplate" => {
                let role = if arg(0) == 0 {ANIM_ATTACKER} else {ANIM_TARGET};
                let dx = if self.battler_slot_of(role) & 1 == 0 {arg(1) as i16} else {(arg(1) as i16).wrapping_neg()};
                let pic_y = self.pic_offset_y_side(role) as i16;
                let y = pic_y.wrapping_add(arg(2) as i16).max(8);
                SpriteMachine::AffineOnMon {init:(dx, y.wrapping_sub(pic_y)), store_destroy: true}
            }
            "gSpitUpOrbSpriteTemplate" => {
                let angle = arg(0) as u8;
                SpriteMachine::SpitUpOrb {
                    delta: (crate::battle::sin_scaled(angle, 10) as i16, crate::battle::cos_scaled(angle, 7) as i16),
                    age: i16::from(self.main_move_controller && !self.native_frame_open),
                    duration: arg(1) as i16,
                }
            }
            "gSwallowBlueOrbSpriteTemplate" => {
                // InitSpritePosToAnimAttacker(FALSE) uses the unadjusted
                // battler center. The returning orb disappears at its
                // recorded picture Y, independent of later battler shaking.
                let dy = self.anchor(ANIM_ATTACKER).coord_y() - self.pic_offset_y_side(ANIM_ATTACKER) + arg(1);
                SpriteMachine::SwallowOrb {init: (self.initial_x_offset(arg(0)) as i16, dy as i16),
                    velocity: 0x900, y2: 0}
            }
            "gTrickBagSpriteTemplate" => {
                let mut bag = trick_bag::Bag::new(self.anchor(side).coord_x(), self.pic_offset_y_side(side),
                    arg(0) as i16, arg(1) as u8);
                if self.main_move_controller && !self.native_frame_open { bag.step(false); }
                SpriteMachine::TrickBag(bag)
            }
            "gRecycleSpriteTemplate" => {
                let center = self.pic_offset_y_side(ANIM_ATTACKER);
                let top = (center - self.mon_pic_size_side(ANIM_ATTACKER).1 / 2).max(16);
                self.blend_eva = Some(0);
                self.blend_evb = Some(16);
                let age = u8::from(self.main_move_controller && !self.native_frame_open);
                SpriteMachine::Recycle { age, top_offset: (top - center) as i16 }
            }
            "gConversion2SpriteTemplate" => {
                let target = self.anchor(ANIM_TARGET);
                let start = [(target.coord_x() + self.initial_x_offset(arg(0))) as i16,
                    (target.coord_y() + arg(1)) as i16];
                let mut image = SpriteImage::new(template);
                image.state.paused = true;
                SpriteMachine::Conversion2 {
                    sprite: conversion2::Sprite::new(start, arg(2) as i16), image,
                    init: ((start[0] as i32 - target.coord_x()) as i16,
                        (start[1] as i32 - self.pic_offset_y_side(ANIM_TARGET)) as i16),
                    actor_pic_delta: (self.pic_offset_y_side(ANIM_ATTACKER) - self.anchor(ANIM_ATTACKER).coord_y()) as i16,
                }
            }
            "gCuttingSliceSpriteTemplate" => {
                let direction = arg(2);
                self.last_sprite_flip.0 = direction != 0;
                let dx = if direction == 0 { arg(0) } else { -arg(0) };
                let dy = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET)
                    + arg(1) + if self.target_is_player { 8 } else { 0 };
                let mut slice = cutting_slice::Slice::new((dx as i16, dy as i16), direction);
                if !self.native_frame_open { slice.step(); }
                SpriteMachine::CuttingSlice(slice)
            }
            "gPresentSpriteTemplate" => {
                let start=(self.anchor(ANIM_ATTACKER).coord_x()+self.initial_x_offset(arg(0)),self.anchor(ANIM_ATTACKER).coord_y()+arg(1));
                let target=(self.anchor(ANIM_TARGET).coord_x(),self.anchor(ANIM_TARGET).coord_y()+10);
                let init=(self.initial_x_offset(arg(0)) as i16,(start.1-self.pic_offset_y_side(ANIM_ATTACKER)) as i16);
                let mut bag = PresentBag::new((start.0 as i16,start.1 as i16),(target.0 as i16,target.1 as i16),
                    self.battler_slot_of(ANIM_ATTACKER)^2==self.battler_slot_of(ANIM_TARGET),init);
                if self.main_move_controller && !self.native_frame_open { bag.step(); }
                SpriteMachine::PresentBag(bag)
            }
            "gPresentHealParticleSpriteTemplate" => SpriteMachine::PresentHeal {
                count:1,velocity:arg(2) as i16,y2:arg(2) as i16,image:SpriteImage::new(template),
                init:(self.initial_x_offset(arg(0)) as i16,(self.anchor(ANIM_TARGET).coord_y()+arg(1)-self.pic_offset_y_side(ANIM_TARGET)) as i16),
            },
            "gHealingBlueStarSpriteTemplate" | "gExplosionSpriteTemplate" => {
                let mut image = SpriteImage::new(template);
                // CreateSpriteAndAnimate advances the image once. AnimateSprites
                // advances it again in the same frame as a main script command.
                if self.main_move_controller && !self.native_frame_open { image.advance(); }
                SpriteMachine::PresentOnMon {
                    image,
                    init:(self.initial_x_offset(arg(0)) as i16,(arg(1)+if arg(3)==0 {0} else {self.anchor(side).coord_y()-self.pic_offset_y_side(side)}) as i16),
                }
            }
            "gGreenStarSpriteTemplate"=> {
                // This is the actual parent initialization, not a synthetic
                // per-move RNG adjustment. Shared tick commits this one draw.
                let raw=self.random()&0x3f;let dx=if raw>31 {32-raw}else {raw};
                let init=(dx as i16,(self.anchor(side).coord_y()+32-self.pic_offset_y_side(side)) as i16);
                SpriteMachine::GreenStar {group:std::sync::Arc::new(std::sync::Mutex::new(GreenStarGroup::new(arg(0) as i16,arg(1) as i16))),part:0,init}
            }
            name if name.starts_with("StudioSprite:") => SpriteMachine::Fixed {total:arg(2).clamp(1,600) as u32,age:0},
            "gConstrictBindingSpriteTemplate"=>SpriteMachine::ConstrictBinding {released:false,repeats:arg(3),restart:false,init:(self.initial_x_offset(arg(0)) as i16,(arg(1)+self.anchor(ANIM_TARGET).coord_y()-self.pic_offset_y_side(ANIM_TARGET)) as i16)},
            // AnimHitSplatBasic / AnimHitSplatHandleInvert
            // (battle_anim_normal.c:911-941): the affine variant came from
            // args[3] at creation, the placement is `args[2]`'s battler through
            // the anchor_override, and the sprite lives exactly as long as its
            // affine animation plus the two calls the stored callback costs
            // (`RunStoredCallbackWhenAffineAnimEnds` swaps, then
            // `DestroyAnimSprite`).  HandleInvert negates args[1] for an enemy
            // attacker (:937-941) before forwarding to Basic.
            "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate"
            | "gHandleInvertHitSplatSpriteTemplate" => SpriteMachine::SplatAffine {
                swapped: false,
                init: (
                    self.initial_x_offset(arg(0)) as i16,
                    if template == "gHandleInvertHitSplatSpriteTemplate"
                        && !self.attacker_is_player
                    {
                        -arg(1) as i16
                    } else {
                        arg(1) as i16
                    },
                ),
                jitter: (0, 0),
                timer: None,
            },
            // AnimHitSplatPersistent (battle_anim_normal.c:922-933): Basic's
            // first three steps plus `data[0] = args[4]`, handed to
            // `DestroyAnimSpriteAfterTimer` (:923-933 stores it; the callback
            // itself is battle_anim_flying.c:533-545) once the affine ends —
            // the splat stays up for that many more calls.
            "gPersistHitSplatSpriteTemplate" => SpriteMachine::SplatAffine {
                swapped: false,
                init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
                jitter: (0, 0),
                timer: Some(arg(4)),
            },
            // AnimHitSplatRandom (battle_anim_normal.c:944-957): the variant is
            // `args[1]` (or `Random() & 3` when it is -1 — drawn here so the
            // two jitter draws below stay in the ROM's order), the placement
            // asks for the battler's *centre* (`InitSpritePosToAnim…
            // (sprite, FALSE)`), and two more `Random()` draws become the
            // sprite's own x2/y2.
            "gRandomPosHitSplatSpriteTemplate" => {
                // `if (gBattleAnimArgs[1] == -1) gBattleAnimArgs[1] = Random()
                // & 3;` — the ROM *overwrites* the argument, so the placement's
                // `y += args[1]` is the variant itself.
                let variant = if arg(1) == -1 {
                    self.random() & 3
                } else {
                    arg(1)
                };
                self.last_sprite_variant = variant.max(0) as usize;
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let jitter = (
                    (self.random() % 48 - 24) as i16,
                    (self.random() % 24 - 12) as i16,
                );
                SpriteMachine::SplatAffine {
                    swapped: false,
                    // BATTLER_COORD_X/…_Y (the centre), not the picture-offset
                    // origin the renderer hangs sprites on.
                    init: (
                        self.initial_x_offset(arg(0)) as i16,
                        (self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                            + variant) as i16,
                    ),
                    jitter,
                    timer: None,
                }
            }
            // AnimHitSplatOnMonEdge (battle_anim_normal.c:959-969): the splat
            // is planted on the *battler sprite's* own position — its live
            // displacement included — and its x2/y2 are args[1]/args[2].
            "gMonEdgeHitSplatSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let anchor = *self.anchor(side);
                SpriteMachine::SplatAffine {
                    swapped: false,
                    init: (anchor.x2 as i16, anchor.y2 as i16),
                    jitter: (arg(1) as i16, arg(2) as i16),
                    timer: None,
                }
            }
            // AnimCrossImpact (battle_anim_normal.c:971-981): placed like a
            // splat (`InitSpritePosToAnim…(sprite, TRUE)`, args[2] picking the
            // battler) and then `WaitAnimForDuration` with `data[0] = args[3]`.
            "gCrossImpactSpriteTemplate" => SpriteMachine::CrossImpact {
                left: arg(3),
                init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
            },
            // AnimMovePowderParticle / _Step (battle_anim_effects_1.c:2227-2261):
            // Sleep Powder, Stun Spore and Poison Powder's shared particle —
            // same callback, three tags.  The placement is the raw argv (the
            // init only adds args[0]/args[1] to `Cmd_createsprite`'s own
            // position, the target's origin), the wave's amplitude flips for an
            // enemy attacker (`GetBattlerSide(gBattleAnimAttacker)` is the
            // side, 0 = the player's).
            "gSleepPowderParticleSpriteTemplate"
            | "gStunSporeParticleSpriteTemplate"
            | "gPoisonPowderParticleSpriteTemplate" => {
                let (duration, speed, wave) = (arg(2), arg(3), arg(5));
                SpriteMachine::PowderParticle {
                    // One step is already in: the ROM's own dump has the
                    // particle's `data[0]` decremented (116 for a 117-frame
                    // particle) and `data[2]` at one speed on the very frame it
                    // appears, so the creation frame carries a callback call —
                    // `CreateSpriteAndAnimate` chains one after the init
                    // (docs/regression-m874 §2).
                    left: duration - 1,
                    speed,
                    acc: speed,
                    amplitude: if self.attacker_is_player { arg(4) } else { -arg(4) },
                    wave,
                    angle: wave & 0xFF,
                    x2: 0,
                    y2: 0,
                }
            }
            // AnimStringWrap / _Step (battle_anim_bug.c:283-307): the string
            // ball hangs on the *target*'s centre (`SetAverageBattlerPositions
            // (gBattleAnimTarget, 0, …)`), x mirrored by the attacker's side,
            // y plus 8 when the target is the player's own mon.
            "gStringWrapSpriteTemplate" => {
                let (x, y) = self.average_target_position(false);
                let dx = if self.attacker_is_player { arg(0) } else { -arg(0) };
                let dy = arg(1) + if self.target_is_player { 8 } else { 0 };
                SpriteMachine::StringWrap {
                    blink: 1, age: 1, hidden: false,
                    init: ((x + dx - self.anchor(ANIM_TARGET).coord_x()) as i16,
                           (y + dy - self.pic_offset_y_side(ANIM_TARGET)) as i16),
                }
            }
            // AnimFlashingHitSplat_Step: destroy when data[0]++ > 12.
            // InitSpritePosToAnimTarget(sprite, TRUE) mirrors args[0] by the
            // attacker's side via SetAnimSpriteInitialXOffset (battle_anim_normal.c:981-996).
            "gFlashingHitSplatSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let (age, hidden) = if self.main_move_controller && !self.native_frame_open { (1, true) } else { (0, false) };
                SpriteMachine::FlashingHitSplat { age, hidden, init: (x0 as i16, arg(1) as i16) }
            }
            // AnimHelpingHandClap_Step: 9 + 4 + 12 + 2 + 12 + 6 + 9 + 1 + 5 = 60 callbacks,
            // first run in the creation frame's AnimateSprites pass.
            "gHelpingHandClapSpriteTemplate" => SpriteMachine::Fixed {
                total: if self.main_move_controller && !self.native_frame_open { 59 } else { 60 },
                age: 0,
            },
            // AnimSimplePaletteBlend: bound to the fade singleton.
            "gSimplePaletteBlendSpriteTemplate" => {
                // BeginNormalPaletteFade (returns FALSE when busy — the
                // sprite then binds to the ongoing fade).
                let attacker = self.battler_slot_of(ANIM_ATTACKER);
                let target = self.battler_slot_of(ANIM_TARGET);
                begin_script_fade(
                    &mut self.palette_fade,
                    arg(0),
                    arg(1),
                    arg(2),
                    arg(3),
                    arg(4),
                    attacker,
                    target,
                    self.double_participants.is_some(),
                );
                SpriteMachine::FadeBound
            }
            // AnimComplexPaletteBlend: delay/numBlends toggle machine.
            "gComplexPaletteBlendSpriteTemplate" => {
                let mask = self.selected_palette_mask(arg(0));
                let colors = [(3, 4), (5, 6)].map(|(color, amount)| battle_palette::PaletteWrite {
                    mask, amount: arg(amount).clamp(0, 16) as u8, color: rgb555_target(arg(color)),
                });
                colors[0].apply(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                                &self.raw_bg_base, &mut self.raw_bg_faded);
                SpriteMachine::ComplexBlend(battle_palette::ComplexBlend {
                    wait: arg(1), delay: arg(1), blends: arg(2), colors, next: 1, restoring: false,
                })
            }
            // AnimFlatterConfetti_Step: destroyed at data[3] == 31.
            "gFlatterConfettiSpriteTemplate" => SpriteMachine::Confetti { count: 0 },
            // AnimBasicFistOrFoot (battle_anim_fight.c:445-455).
            "gFistFootSpriteTemplate" => {
                self.last_sprite_variant = arg(4).max(0) as usize;
                SpriteMachine::FistFoot {
                    left: arg(2),
                    init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
                }
            }
            "gShakeMonOrTerrainSpriteTemplate" => {
                let mut delta = -arg(0);
                let delay = arg(1);
                let mut timer = delay;
                let mut left = arg(2);
                let kind = arg(3);
                let who = arg(4);
                let mut val = 0;
                if self.main_move_controller && !self.native_frame_open && left > 0 {
                    left -= 1;
                    if timer > 0 {
                        timer -= 1;
                    } else {
                        timer = delay;
                        val += delta;
                        delta = -delta;
                    }
                }
                SpriteMachine::TerrainOrMonShake { delta, timer, delay, left, kind, who, val }
            }
            // StartAnimLinearTranslation family (data[0] = args[2], first
            // step chained on the spawn frame).
            "gSandAttackDirtSpriteTemplate"
            | "gMudSlapMudSpriteTemplate"
            | "gTealAlertSpriteTemplate"
            | "gWeatherBallDownSpriteTemplate" => {
                let mut m = SpriteMachine::Countdown { left: arg(2) };
                // the immediate sprite->callback(sprite) call in the init
                if let SpriteMachine::Countdown { left } = &mut m {
                    if *left > 0 {
                        *left -= 1;
                    }
                }
                m
            }
            // AnimBlackSmoke_Step (data[1] = args[4]).
            "gBlackSmokeSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },            // TranslateSpriteLinearFixedPoint / ByIdFixedPoint (args[4]).
            "gFireSpreadSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // SlideMonToOffset (battle_anim_mon_movement.c:500-527): the mon
            // is walked from its own `x`/`y` to that plus the offset over
            // args[4] calls, so the accumulator starts at 0 and the sprite is
            // put back on its *resting* sub-pixel — whatever `x2` it had is
            // dropped on the first call.  args[0] names the battler,
            // args[1]/args[2] the offset (mirrored for a battler on the other
            // side, args[2] again when args[3] is set) and args[4] the calls.
            "gSlideMonToOffsetSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let foe_battler = self.battler_slot_of(side)%2==1;
                let (mut dx, mut dy) = (arg(1), arg(2));
                if foe_battler {
                    dx = -dx;
                    if arg(3) == 1 {
                        dy = -dy;
                    }
                }
                let frames = arg(4).max(1);
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: linear_step(dx, frames),
                    dy: linear_step(dy, frames),
                    acc_x: 0,
                    acc_y: 0,
                    base_x: 0,
                    base_y: 0,
                    end: SlideEnd::Offset,
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // SlideMonToOriginalPos (battle_anim_mon_movement.c:443-468): the
            // walk's endpoints are `x + x2` and `x`, i.e. the mon loses the
            // sub-pixel it is carrying; `data[5]`/`data[6]` hold that x2/y2 and
            // `_Step` writes `(acc >> 8) + x2` (its own callback, not
            // `TranslateSpriteLinearByIdFixedPoint`).  args[1] picks the axes:
            // 0 both, 1 x only, 2 y only.
            "gSlideMonToOriginalPosSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let dir = arg(1);
                let frames = arg(2).max(1);
                let anchor = *self.anchor(side);
                // `if (args[1] == 1) data[2] = 0; else if (args[1] == 2)
                // data[1] = 0;` — the axis args[1] does *not* name keeps a zero
                // step, so the mon rides `data[5]/data[6]` and stays where it
                // was on that axis (`_Step` writes the base back every call).
                let step_x = if dir == 2 { 0 } else { linear_step(-anchor.x2, frames) };
                let step_y = if dir == 1 { 0 } else { linear_step(-anchor.y2, frames) };
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: step_x,
                    dy: step_y,
                    acc_x: 0,
                    acc_y: 0,
                    base_x: anchor.x2,
                    base_y: anchor.y2,
                    end: SlideEnd::OriginalPos { dir },
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // AnimJumpKick / AnimSlideHandOrFootToTarget / AnimTravelDiagonally
            // (battle_anim_fight.c:428-436, :416-426,
            // battle_anim_mons.c:1482-1510): the hand/foot sits on args[5]'s
            // battler and flies from there to that same battler's anchor.
            // KARATE CHOP's `gKarateChopSpriteTemplate` is the same machine: its
            // callback *is* `AnimSlideHandOrFootToTarget` (:88-97), which is the
            // one `AnimJumpKick` forwards to (:428-436); the only thing the jump
            // kick adds is a contest-only flip, so in a battle the two templates
            // differ by args alone (the chop passes anim frame 3, the hand, and
            // args[7] = 0 so the y-flip stays off).
            // args: 0/1 the placement offsets, 2/3 the aim's own, 4 the speed,
            // 5 which battler both are (0 attacker), 6 the anim frame
            // (`StartSpriteAnim`), 7 the y-flip gate.  args[6] is zeroed before
            // the flight runs, which is what picks the
            // `respectMonPicOffsets = TRUE` arm of both init calls.
            "gJumpKickSpriteTemplate" | "gKarateChopSpriteTemplate" | "gSnoreZSpriteTemplate" => {
                self.last_sprite_variant = if template == "gSnoreZSpriteTemplate" { 0 } else { arg(6).max(0) as usize };
                let flip = template != "gSnoreZSpriteTemplate" && arg(7) == 1 && !self.attacker_is_player;
                let a1 = if flip { -arg(1) } else { arg(1) };
                let a3 = if flip { -arg(3) } else { arg(3) };
                let a2 = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let side = if arg(5) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                // `InitSpritePosToAnimAttacker`/`…Target(sprite, TRUE)` leaves
                // the sprite on that battler's X_2 / Y_PIC_OFFSET + args[0]/
                // args[1], and the unconditional second
                // `InitSpritePosToAnimTarget` (:1506) adds both once more.
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(side).coord_x() + 2 * x0,
                    self.pic_offset_y_side(side) + 2 * a1,
                );
                let dest = (
                    self.anchor(side).coord_x() + a2,
                    self.pic_offset_y_side(side) + a3,
                );
                SpriteMachine::LinearFlight(
                    LinearFlight::new(arg(4), start, dest)
                        .spawned(((2 * x0) as i16, (2 * a1) as i16)),
                )
            }
            // AnimCrossChopHand / `AnimCrossChopHand_Step`
            // (battle_anim_fight.c:512-536).  args[0]/args[1] are the
            // placement's own offsets — `InitSpritePosToAnimTarget(sprite,
            // TRUE)` (:514) adds them to the *target's* X_2/Y_PIC_OFFSET the
            // sprite was already created on — args[2] picks the side the first
            // leg's 20 px go to (and hflips the right hand, :522), and the
            // speed is the callback's own literals: 30 calls out, eleven held,
            // 8 across.
            "gCrossChopHandSpriteTemplate" => {
                let init = (self.initial_x_offset(arg(0)) as i16, arg(1) as i16);
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + init.0 as i32,
                    self.pic_offset_y_side(ANIM_TARGET) + init.1 as i32,
                );
                let dest = (
                    start.0 + if arg(2) == 0 { -20 } else { 20 },
                    start.1 - 20,
                );
                // The template's own anim table starts at
                // `sAnims_HandsAndFeet[3]` (battle_anim_fight.c:132-141) and the
                // callback never calls `StartSpriteAnim`, so the sprite stays on
                // the *left hand* frame and the right hand is the OAM's hFlip.
                self.last_sprite_variant = 3;
                self.last_sprite_flip = (arg(2) != 0, false);
                SpriteMachine::CrossChop {
                    phase: 0,
                    hold: 0,
                    flight: LinearFlight::new(30, start, dest).spawned(init),
                    carry: (0, 0),
                }
            }
            // AnimFistOrFootRandomPos / `…_Step` (battle_anim_fight.c:457-510):
            // the fist or foot lands on args[0]'s battler somewhere inside its
            // picture and counts args[1] calls down.  args[2] is the anim frame
            // (`StartSpriteAnim`), drawn from the five-entry table when the
            // script passes it negative — DOUBLE KICK and THRASH both pass one
            // outright, so the draw is only the unit-test/ROM-negative path.
            "gFistFootRandomPosSpriteTemplate" => {
                let side = if arg(0) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                let (w, h) = self.mon_pic_size_side(side);
                let anim_frame = if arg(2) < 0 {
                    self.random() % 5
                } else {
                    arg(2)
                };
                self.last_sprite_variant = anim_frame.max(0) as usize;
                // x = Random() % (width / 2), y = Random() % (height / 4), each
                // negated on another coin flip (:473-479), and a player-side
                // battler's spot sits 16 px higher (`0xFFF0` is s16's -16,
                // :480-481).
                let x = if w >= 2 { self.random() % (w / 2) } else { 0 };
                let y = if h >= 4 { self.random() % (h / 4) } else { 0 };
                let x = if self.random() & 1 != 0 { -x } else { x };
                let y = if self.random() & 1 != 0 { -y } else { y };
                let is_player = self.battler_slot_of(side)%2==0;
                let jitter = (
                    x as i16,
                    (if is_player { y - 16 } else { y }) as i16,
                );
                SpriteMachine::FistFootRandomPos {
                    // `CreateSpriteAndAnimate` does NOT call `sprite->callback`
                    // after init — the creation frame's `AnimateSprites` pass
                    // runs the first `AnimFistOrFootRandomPos_Step`, folded in
                    // when `!self.native_frame_open`.
                    left: (arg(1) - i32::from(!self.native_frame_open)).max(0),
                    jitter,
                }
            }
            // AnimSlidingKick / `AnimSlidingKick_Step`
            // (battle_anim_fight.c:547-577).  args[0]/args[1] are the placement
            // — `InitSpritePosToAnimTarget(sprite, TRUE)` only adds them to the
            // target's X_2/Y_PIC_OFFSET the sprite was already created on
            // (:550, the TRUE arm has no `sprite->x = …` of its own) — args[2]
            // is the distance the foot slides and args[3] the calls it takes,
            // args[4]/args[5] the wave's phase step and amplitude.
            "gSlidingKickSpriteTemplate" => {
                // The template's own anim table starts at
                // `sAnims_HandsAndFeet[1]` (battle_anim_fight.c:147-152), the
                // wide *foot* — the callback never calls `StartSpriteAnim`.
                self.last_sprite_variant = 1;
                let init = (self.initial_x_offset(arg(0)) as i16, arg(1) as i16);
                // `InitAnimLinearTranslation` walks from `sprite->x` to
                // `sprite->x + args[2]` (data[1]/data[2] before the call), with
                // `args[2]` negated for a foe attacker (:552-553); the y pair is
                // `sprite->y` twice, so the flight is horizontal.
                let dx = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let start = (init.0 as i32, init.1 as i32);
                SpriteMachine::SlidingKick(
                    SlidingKick::new(
                        LinearFlight::new(arg(3), start, (start.0 + dx, start.1)),
                        arg(5),
                        arg(4),
                    )
                    .spawned(init),
                )
            }
            // AnimEndureEnergy / AnimEndureEnergy_Step
            // (battle_anim_effects_1.c:4812-4840): the spark sits on args[0]'s
            // battler at args[1]/args[2] and rises for as long as its 24-frame
            // table runs (args[3] is the rise's own period).
            "gEndureEnergySpriteTemplate" => {
                let side = if arg(0) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                // 24 frames of table plus the ANIMCMD_END call that sets
                // `animEnded` (BeginAnim/ContinueAnim's own step): the callback
                // one frame after that is the one that finds it.
                let total = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                    .template("gEndureEnergySpriteTemplate")
                    .and_then(|t| t.variants.first())
                    .map(|frames| frames.iter().map(|f| f.dur.max(0) as u32).sum())
                    .unwrap_or(24)
                    + 1;
                // The init places it at the battler's *centre* + args[1]/args[2]
                // (`BATTLER_COORD_X` / `Y`), while the port's sprites are
                // offsets from the picture-offset origin.
                let init = (
                    arg(1) as i16,
                    (self.anchor(side).coord_y() - self.pic_offset_y_side(side) + arg(2)) as i16,
                );
                SpriteMachine::Endure {
                    count: 0,
                    period: arg(3),
                    dy: 0,
                    anim_left: total,
                    init,
                }
            }
            // SlideMonToOffsetAndBack (battle_anim_mon_movement.c:529-556):
            // args[0] names the battler it slides (ANIM_ATTACKER / anything
            // else = the target), args[1]/args[2] the offset (mirrored for a
            // foe's battler, and args[2] again when args[3] is set), args[4]
            // the frames and args[5] the "and back" flag.  The utility sprite
            // is invisible: what moves is the mon sprite in `data[5]`, which
            // the port carries as its anchor's x2/y2 (`Lunge`'s channel).
            "gSlideMonToOffsetAndBackSpriteTemplate" => {
                let side = if arg(0) == ANIM_ATTACKER { ANIM_ATTACKER } else { ANIM_TARGET };
                let foe_battler = self.battler_slot_of(side)%2==1;
                let (mut dx, mut dy) = (arg(1), arg(2));
                if foe_battler {
                    dx = -dx;
                    if arg(3) == 1 {
                        dy = -dy;
                    }
                }
                let frames = arg(4).max(1);
                let anchor = *self.anchor(side);
                // The accumulator is seeded with the mon's own `x2 << 8` /
                // `y2 << 8` (:553-554), which is the whole difference between
                // this one and `...ToOffset`: the walk *adds* to where the mon
                // already is instead of taking it back to its resting offset.
                let mut m = SpriteMachine::SlideMon {
                    side,
                    left: frames,
                    dx: linear_step(dx, frames),
                    dy: linear_step(dy, frames),
                    acc_x: ((anchor.x2 << 8) as i16) as i32,
                    acc_y: ((anchor.y2 << 8) as i16) as i32,
                    base_x: 0,
                    base_y: 0,
                    end: SlideEnd::Back { back: arg(5) != 0 },
                };
                self.slide_mon_spawn(&mut m);
                m
            }
            // AnimTranslateStinger (battle_anim_bug.c:350-388): Poison Sting's
            // needle.  args[1..3] mirror for an enemy attacker (:355-360; the
            // contest and same-side blocks under them never fire in a battle);
            // the init puts the needle on the attacker's own anchor (args[0]
            // through SetAnimSpriteInitialXOffset), aims it at the target's
            // centre + args[2]/args[3], rotates it onto that line and hands
            // the flight to StartAnimLinearTranslation, whose data[0] = args[4]
            // is the speed.
            "gLinearStingerSpriteTemplate" => {
                let (a1, a2, a3) = if self.attacker_is_player {
                    (arg(1), arg(2), arg(3))
                } else {
                    (-arg(1), -arg(2), -arg(3))
                };
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + a1,
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + a2,
                    self.pic_offset_y_side(ANIM_TARGET) + a3,
                );
                let rot =
                    arc_tan2_neg(dest.0 - start.0, dest.1 - start.1).wrapping_add(0xC000);
                let mut flight = LinearFlight::new(arg(4), start, dest);
                flight.rot = Some(rot);
                SpriteMachine::LinearFlight(flight.spawned((x0 as i16, a1 as i16)))
            }
            // AnimWaterGunDroplet (battle_anim_water.c:769-777): the droplet
            // starts on the *target* — `InitSpritePosToAnimTarget` keeps the
            // CreateSprite coordinates when `respectMonPicOffsets` is set — and
            // walks to that same spot shifted by args[2] and **args[4]**: the
            // decomp reads data[4] there rather than args[3], so Water Gun's
            // three droplets carry their duration as the y offset too.
            "gEllipticalGustSpriteTemplate" => {
                let dy = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET);
                let init = (self.initial_x_offset(arg(0)) as i16, (dy + arg(1) + 20) as i16);
                SpriteMachine::Gust(gust::Gust::orbit(init, !self.native_frame_open))
            }
            "gGustToTargetSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let start = (self.anchor(ANIM_ATTACKER).coord_x() + x, self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let target_x = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let end = (self.anchor(ANIM_TARGET).coord_x() + target_x, self.pic_offset_y_side(ANIM_TARGET) + arg(3));
                let mut flight = LinearFlight::new(arg(4), start, end);
                flight.init = (x as i16, arg(1) as i16);
                SpriteMachine::Gust(gust::Gust::ToTarget { flight, translating: false })
            }
            "gWaterGunDropletSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(1),
                );
                let dest = (start.0 + arg(2), start.1 + arg(4));
                let flight = LinearFlight::new(arg(4), start, dest);
                SpriteMachine::LinearFlight(flight.spawned((x0 as i16, arg(1) as i16)))
            }
            "gSpinningBoneSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let a2 = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + a2,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(3),
                );
                let flight = LinearFlight::new(arg(4), start, dest);
                SpriteMachine::LinearFlight(flight.spawned((x0 as i16, arg(1) as i16)))
            }
            // AnimThrowProjectile (battle_anim_mons.c:1463-1480): Water Gun's
            // projectile leaves the attacker (args[0]/args[1], with args[2] of
            // the target offsets mirrored for an enemy attacker) for the
            // target's centre + args[3] at args[4] frames a flight, arcing by
            // args[5] through TranslateAnimHorizontalArc's own sine.
            "gWaterGunProjectileSpriteTemplate" | "gEggThrowSpriteTemplate" => {
                let a2 = if self.attacker_is_player { arg(2) } else { -arg(2) };
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + a2,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(3),
                );
                SpriteMachine::ArcFlight(ArcFlight::new(
                    arg(4),
                    (x0 as i16, arg(1) as i16),
                    start,
                    dest,
                    arg(5),
                ))
            }
            // DoHorizontalLunge/DoVerticalDip (args[0] per leg; the decomp
            // moves the attacker's mon for Lunge, args[2]-selected side for
            // Dip; enemy-side attackers negate the velocity).
            "gHorizontalLungeSpriteTemplate" | "gVerticalDipSpriteTemplate" => {
                let vertical = template == "gVerticalDipSpriteTemplate";
                let side = if vertical { arg(2) } else { ANIM_ATTACKER };
                let velocity = if vertical || self.attacker_is_player { arg(1) } else { -arg(1) };
                SpriteMachine::Lunge {
                    leg: arg(0),
                    left: arg(0),
                    reversed: false,
                    stored_callback: false,
                    vel: velocity,
                    vertical,
                    target_side: side,
                }
            }
            "gEruptionFallingRockSpriteTemplate" => {
                let init = ((arg(0) - self.anchor(side).coord_x()) as i16,
                            (arg(1) - self.pic_offset_y_side(side)) as i16);
                let mut rock = eruption::FallingRock::new(init, arg(1), arg(3), arg(2), arg(4) * 16);
                if !self.native_frame_open {
                    rock.step();
                }
                SpriteMachine::FallingRock(rock)
            }
            "gThunderboltOrbSpriteTemplate" => {
                let dx = if self.target_is_player { -arg(1) } else { arg(1) };
                let period = arg(3);
                SpriteMachine::ElectricOrb {
                    init: (dx as i16, arg(2) as i16), left: arg(0) - i32::from(!self.native_frame_open), period,
                    blink: if period == 0 || self.native_frame_open { period } else { period - 1 },
                    hidden: period == 0 && !self.native_frame_open,
                }
            }
            "gSparkElectricityFlashingSpriteTemplate" => {
                let player_side = self.battler_slot_of(side) & 1 == 0;
                let dx = if player_side { -arg(0) } else { arg(0) };
                let mut spark = FlashingSpark {
                    init: (dx as i16, arg(1) as i16), left: arg(3), radius: arg(2),
                    angle: arg(4) as u8, increment: arg(5) as u8, tile: arg(6) * 4,
                    blink_divisor: (arg(7) & 0x7fff) as u16, offset: (0, 0), hidden: false,
                };
                // The initializer calls its step, then AnimateSprites calls it again.
                spark.step();
                if !self.native_frame_open { spark.step(); }
                SpriteMachine::FlashingSpark(spark)
            }
            "gSparkElectricitySpriteTemplate" => {
                let angle = arg(0) as u8;
                let x = firered_data::trig::sin_scaled(angle, arg(1));
                let y = firered_data::trig::cos_scaled(angle, arg(1));
                let base_y = if arg(5) == 0 {
                    self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                } else { 0 };
                SpriteMachine::StaticSpark {
                    init: (x as i16, (y + base_y) as i16),
                    rotation: arg(2) as u8,
                    remaining: arg(3) - i32::from(!self.native_frame_open),
                }
            }
            "gRazorLeafParticleSpriteTemplate" => SpriteMachine::LeafParticle(
                razor_leaf::LeafParticle::new(arg(0), arg(1), arg(2), self.attacker_is_player)
            ),
            "gThunderWaveSpriteTemplate" => SpriteMachine::ThunderWave {
                ticks: u8::from(!self.native_frame_open), right_half: false,
            },
            "gElectricitySpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let y = self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET) + arg(1);
                self.last_sprite_flip = (arg(3) == 1, arg(3) == 2);
                SpriteMachine::Electricity {
                    init: (x as i16, y as i16), tile: arg(3) * 4,
                    remaining: arg(2) + i32::from(self.native_frame_open),
                }
            }
            "gSwiftStarSpriteTemplate" | "gRazorLeafCutterSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let origin = (self.anchor(ANIM_ATTACKER).coord_x() + x,
                              self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let mut destination = self.projectile_target(arg(6) != 0);
                destination.0 += if self.attacker_is_player { arg(2) } else { -arg(2) };
                destination.1 += arg(3);
                let arc = ArcFlight::new(arg(4), (x as i16, arg(1) as i16), origin, destination, arg(5));
                SpriteMachine::SineWaveProjectile {
                    arc, origin, same_side: self.attacker_is_player == self.target_is_player,
                    blink: 0, hidden: false,
                }
            }
            // AnimTranslateWebThread takes its first linear step at creation;
            // the initial sine is zero, and the next phase is 13.
            "gWebThreadSpriteTemplate" => {
                let x = self.initial_x_offset(arg(0));
                let start = (self.anchor(ANIM_ATTACKER).coord_x() + x,
                             self.pic_offset_y_side(ANIM_ATTACKER) + arg(1));
                let dest = self.projectile_target(arg(4) != 0);
                let duration = ((dest.0 - start.0).abs() << 8).checked_div(arg(2)).unwrap_or(0);
                let flight = LinearFlight::new(duration, start, dest).spawned((x as i16, arg(1) as i16));
                SpriteMachine::WebThread { flight, angle: 13, amplitude: arg(3) }
            }
            // AnimEyeSparkle_Step (battle_anim_effects_2.c:1027-1031): dies
            // when the 4+4+4+4+4-frame sEyeSparkleAnimCmds ends.
            "gEyeSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimBubbleEffect_Step (battle_anim_poison.c:...): dies when the
            // sAffineAnim_Bubble ramp (0 + 20 frames) ends.
            "gWaterBubbleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimRockFragment (battle_anim_rock.c:...): data[0] = args[4]
            // then TranslateSpriteLinearFixedPoint's stored destroy.
            "gRockFragmentSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // AnimLargeFlame_Step (battle_anim_fire.c:...): data[0] counts to
            // args[2] and the sprite dies on that call.
            "gLargeFlameScatterSpriteTemplate" => SpriteMachine::Fixed { total: arg(2).max(0) as u32, age: 0 },
            // AnimHornHit_Step (battle_anim_effects_1.c:5146-5207): Q7 linear
            // approach to target + args[0..1], enemy attacker mirrored with H|V flip.
            "gHornHitSpriteTemplate" => {
                let n = arg(2).clamp(2, 0x7F);
                let (start_dx, start_dy, dx_q7, dy_q7) = if self.attacker_is_player {
                    (-40, 20, 0x1400 / n, -0xA00 / n)
                } else {
                    self.last_sprite_flip = (true, true);
                    (40, -20, -0x1400 / n, 0xA00 / n)
                };
                let mut x_q7 = start_dx << 7;
                let mut y_q7 = start_dy << 7;
                let mut left = n;
                let mut x2 = start_dx;
                let mut y2 = start_dy;
                if self.main_move_controller && !self.native_frame_open {
                    let _ = horn_hit_step(&mut x_q7, &mut y_q7, dx_q7, dy_q7, &mut left, &mut x2, &mut y2);
                }
                SpriteMachine::HornHit {
                    x_q7,
                    y_q7,
                    dx_q7,
                    dy_q7,
                    left,
                    x2,
                    y2,
                    init: (arg(0) as i16, arg(1) as i16),
                }
            }
            "gSharpTeethSpriteTemplate" | "gClampJawSpriteTemplate" => {
                self.last_sprite_variant = arg(2).max(0) as usize;
                let dx = arg(3) as i16;
                let dy = arg(4) as i16;
                let steps = arg(5).max(1) as i16;
                let mut count = 0i16;
                let mut outward = false;
                let mut acc_x = 0i16;
                let mut acc_y = 0i16;
                let mut x2 = 0i32;
                let mut y2 = 0i32;
                if self.main_move_controller && !self.native_frame_open {
                    let _ = bite_step(dx, dy, steps, &mut count, &mut outward, &mut acc_x, &mut acc_y, &mut x2, &mut y2);
                }
                SpriteMachine::Bite {
                    dx,
                    dy,
                    steps,
                    count,
                    outward,
                    acc_x,
                    acc_y,
                    x2,
                    y2,
                    init: (arg(0) as i16, arg(1) as i16),
                }
            }
            "gVineWhipSpriteTemplate" | "gSlamHitSpriteTemplate" => {
                if self.attacker_is_player {
                    self.last_sprite_variant = 1;
                }
                SpriteMachine::PlacedFixed {
                    total: 15 + u32::from(self.native_frame_open),
                    age: 0,
                    init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
                }
            }
            "gFurySwipesSpriteTemplate" => {
                self.last_sprite_variant = arg(2).max(0) as usize;
                SpriteMachine::PlacedFixed {
                    total: 16 + u32::from(self.native_frame_open),
                    age: 0,
                    init: (arg(0) as i16, arg(1) as i16),
                }
            }
            "gLickSpriteTemplate" => SpriteMachine::Lick {
                anim_left: 9 + u8::from(self.native_frame_open),
                stage: 0,
                timer: 0,
                flashes: 0,
                hidden: false,
                init: (self.initial_x_offset(arg(0)) as i16, arg(1) as i16),
            },
            "gViceGripSpriteTemplate" => {
                let invert = arg(0) != 0;
                let (start_off, end_off) = if invert {
                    self.last_sprite_variant = 1;
                    ((-32i16, 32i16), (-16i32, 16i32))
                } else {
                    ((32i16, -32i16), (16i32, -16i32))
                };
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + i32::from(start_off.0),
                    self.pic_offset_y_side(ANIM_TARGET) + i32::from(start_off.1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x() + end_off.0,
                    self.pic_offset_y_side(ANIM_TARGET) + end_off.1,
                );
                let flight = if self.main_move_controller && !self.native_frame_open {
                    LinearFlight::new(6, start, dest).spawned(start_off)
                } else {
                    let mut f = LinearFlight::new(6, start, dest);
                    f.init = start_off;
                    f
                };
                SpriteMachine::ViceGrip {
                    flight,
                    age: 0,
                    total: 26 + u32::from(self.native_frame_open),
                }
            }
            "gSlashSliceSpriteTemplate" => SpriteMachine::SlashSlice {
                anim_left: 16 + u8::from(self.native_frame_open),
                d0: 0,
                d1: 0,
                hidden: false,
                init: (arg(1) as i16, arg(2) as i16),
            },
            "gStompFootSpriteTemplate" => {
                self.last_sprite_variant = 1;
                let init = (self.initial_x_offset(arg(0)) as i16, arg(1) as i16);
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + i32::from(init.0),
                    self.pic_offset_y_side(ANIM_TARGET) + i32::from(init.1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x(),
                    self.pic_offset_y_side(ANIM_TARGET),
                );
                let mut flight = LinearFlight::new(6, start, dest);
                flight.init = init;
                let mut phase = 0u8;
                let mut wait = arg(2);
                if self.main_move_controller && !self.native_frame_open {
                    let _ = stomp_foot_step(&mut phase, &mut wait, &mut flight);
                }
                SpriteMachine::StompFoot { phase, wait, flight }
            }
            "gRainDropSpriteTemplate" => SpriteMachine::Raindrop {
                steps: 0,
                x2: 0,
                y2: 0,
            },
            // AnimFlyingSandCrescent: x = -64 (or 304 flying left for an
            // enemy attacker with args[3]) and args[1]/256 px a frame.
            "gFlyingSandCrescentSpriteTemplate" => {
                let leftward = arg(3) != 0 && !self.attacker_is_player;
                let vx = if leftward { -arg(1) } else { arg(1) };
                SpriteMachine::FlyingSand {
                    x: if leftward { 304 } else { -64 },
                    x2: 0,
                    frac_x: 0,
                    frac_y: 0,
                    vx,
                    vy: arg(2),
                    leftward,
                }
            }
            // AnimVoltTackleBolt: spawned by AnimTask_VoltTackleBolt, not by
            // a script, but registered so the audit never calls it a guess.
            "gVoltTackleBoltSpriteTemplate" => SpriteMachine::VoltBolt { left: 13 },
            // AnimSpinningSparkle (battle_anim_mons.c:2188-2198 +
            // sAnim_SpinningSparkle): five 3-frame cells then the stored
            // DestroyAnimSprite.
            "gSpinningSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 16, age: 0 },
            // AnimWallSparkle (battle_anim_psychic.c:538-570): one position
            // frame, then the 5+5+5+5-frame sAnim_SpecialScreenSparkle.
            "gSpecialScreenSparkleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            // AnimRedX / _Step (battle_anim_psychic.c:781-800): data[0] =
            // args[1] is the call the X dies on and data[1] counts from 0.
            // args[0] only picks the anchor (above), so nothing of the argv
            // reaches the sprite's position.
            //
            // The state starts one call in: the init callback only swaps the
            // callback, but the X's first *visible* frame already carries the
            // first step — ROCK TOMB's ROM-vs-port pixel diff has the X solid
            // from the frame it appears on, and blinking with the ROM's own
            // phase (`data[1] & 1`) from `args[1] - 9` on (M1051; with the
            // step left for the next frame the whole X trail lands one frame
            // late, 1 905 px a frame).
            "gRedXSpriteTemplate" => {
                let mut m = SpriteMachine::RedX {
                    timer: arg(1),
                    age: 0,
                    hidden: false,
                };
                if let SpriteMachine::RedX { timer, age, hidden } = &mut m {
                    let _ = red_x_step(timer, age, hidden);
                }
                m
            }
            // AnimMagentaHeart (battle_anim_effects_2.c:3083-3094):
            // destroyed on the 60th callback.
            "gMagentaHeartSpriteTemplate" => SpriteMachine::Fixed { total: 60, age: 0 },
            // AnimNeedleArmSpike_Step (battle_anim_effects_1.c:3758-3772):
            // data[0] = args[4] counts down, destroyed on the call after it
            // reaches 0.
            "gNeedleArmSpikeSpriteTemplate" => SpriteMachine::Countdown { left: arg(4) },
            // AnimSmallBubblePair_Step (battle_anim_water.c:789-798): the
            // data[7] = args[2] counter runs out on the (args[2] + 1)th call.
            "gSmallBubblePairSpriteTemplate" => SpriteMachine::Countdown { left: arg(2) },
            // AnimSparklingStars (battle_anim_effects_1.c:4173-4213):
            // data[0] = args[5] drives TranslateSpriteLinearFixedPoint into
            // the stored DestroyAnimSprite.
            "gSparklingStarsSpriteTemplate" => SpriteMachine::Countdown { left: arg(5) },
            // AnimBreathPuff (battle_anim_effects_2.c:2257-2279): placed at the
            // attacker's X_2 ± 32 and Y_PIC_OFFSET, anim 0 (hFlip = TRUE) on
            // player side or anim 1 on opponent side, translating ±64/256 px
            // per callback for data[0] = 52 calls into DestroyAnimSprite.
            "gBreathPuffSpriteTemplate" => {
                let variant = usize::from(!self.attacker_is_player);
                self.last_sprite_variant = variant;
                let x0 = if self.attacker_is_player { 32 } else { -32 };
                let vx = if self.attacker_is_player { 64 } else { -64 };
                let left = 52;
                let folded = !self.native_frame_open;
                let moved = folded && left > 0;
                let mut image = SpriteImage::new_variant(template, variant);
                if folded {
                    image.advance();
                }
                SpriteMachine::LinearFixedPoint {
                    image,
                    left: if moved { left - 1 } else { left },
                    vx,
                    vy: 0,
                    acc_x: if moved { vx } else { 0 },
                    acc_y: 0,
                    swapped: folded && !moved,
                    x2: if moved { vx >> 8 } else { 0 },
                    y2: 0,
                    init: (x0, 0),
                }
            }
            // AnimWavyMusicNotes (battle_anim_effects_1.c:5336-5383): the
            // note starts on the attacker's anchor and flies at the velocity
            // CalcVelocity derives from the target's anchor (x-offset factor
            // 40), dying when it leaves the screen.
            "gWavyMusicNotesSpriteTemplate" => {
                let from = self.anchor(ANIM_ATTACKER);
                let to = self.anchor(ANIM_TARGET);
                let (fx, fy) = (
                    from.coord_x(),
                    from.pic_offset_y(self.attacker_is_player),
                );
                let (tx, ty) = (to.coord_x(), to.pic_offset_y(self.target_is_player));
                let (vx, vy) = wavy_note_velocity(tx - fx, ty - fy, 40);
                SpriteMachine::MusicNote {
                    x: fx << 4,
                    y: fy << 4,
                    vx,
                    vy,
                }
            }
            // AnimParticleBurst (battle_anim_effects_2.c:3216-3236).
            "gRedHeartBurstSpriteTemplate" => {
                let vx = arg(0);
                let amp = arg(1);
                let mut acc_x = 0i32;
                let mut x2 = 0i32;
                let mut y2 = 0i32;
                let mut angle = 0i32;
                if self.main_move_controller && !self.native_frame_open {
                    acc_x = (vx as i16) as i32;
                    x2 = (acc_x as i16 >> 8) as i32;
                    y2 = firered_data::trig::sin_scaled(0, amp);
                    angle = 3;
                }
                SpriteMachine::ParticleBurst { vx, amp, angle, acc_x, x2, y2, hidden: false }
            }
            "gRedHeartProjectileSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x(),
                    self.pic_offset_y_side(ANIM_TARGET),
                );
                let mut flight = LinearFlight::new(95, start, dest);
                flight.init = (x0 as i16, arg(1) as i16);
                let mut angle = 0u8;
                if self.main_move_controller && !self.native_frame_open {
                    flight.step_direct();
                    flight.y2 += firered_data::trig::sin_scaled(0, 14);
                    angle = 4;
                }
                SpriteMachine::RedHeartProjectile { flight, angle }
            }
            "gRedHeartRisingSpriteTemplate" => {
                let init = (
                    (arg(0) - self.anchor(side).coord_x()) as i16,
                    (DISPLAY_HEIGHT - self.pic_offset_y_side(side)) as i16,
                );
                let mut wait = arg(2);
                let mut swapped = false;
                if self.main_move_controller && !self.native_frame_open {
                    if wait > 0 { wait -= 1; } else { swapped = true; }
                }
                SpriteMachine::RedHeartRising {
                    wait, swapped, speed: arg(1), acc_y: 0, angle: 0, x2: 0, y2: 0, hidden: false, init,
                }
            }
            "gLetterZSpriteTemplate" => {
                let x0_off = self.initial_x_offset(arg(0));
                let init = (x0_off as i16, 0);
                let sign = if self.attacker_is_player { 1 } else { -1 };
                let dx = sign * arg(2);
                let dy = sign * arg(3);
                let x0 = self.anchor(ANIM_ATTACKER).coord_x() + x0_off;
                let mut age = 1;
                let mut acc_x = (dx as i16) as i32;
                let mut acc_y = (dy as i16) as i32;
                let mut x2 = div_trunc(acc_x, 2);
                let mut y2 = firered_data::trig::sin_scaled(20, 5) + div_trunc(acc_y, 2);
                if self.main_move_controller && !self.native_frame_open {
                    age = 2;
                    acc_x = (acc_x as i16).wrapping_add(dx as i16) as i32;
                    acc_y = (acc_y as i16).wrapping_add(dy as i16) as i32;
                    x2 = div_trunc(acc_x, 2);
                    y2 = firered_data::trig::sin_scaled(40, 5) + div_trunc(acc_y, 2);
                }
                SpriteMachine::LetterZ { age, dx, dy, acc_x, acc_y, x0, x2, y2, init }
            }
            "gLeechLifeNeedleSpriteTemplate" => {
                let (a0, a1) = if self.target_is_player { (-arg(0), -arg(1)) } else { (arg(0), arg(1)) };
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + a0,
                    self.pic_offset_y_side(ANIM_TARGET) + a1,
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x(),
                    self.pic_offset_y_side(ANIM_TARGET),
                );
                SpriteMachine::LinearFlight(LinearFlight::new(arg(2), start, dest).spawned((a0 as i16, a1 as i16)))
            }
            "gElectricPuffSpriteTemplate" => {
                let mut image = SpriteImage::new(template);
                if self.main_move_controller && !self.native_frame_open {
                    image.advance();
                }
                SpriteMachine::ElectricPuff {
                    image,
                    swapped: false,
                    init: (arg(1) as i16, arg(2) as i16),
                }
            }
            // AnimSpriteOnMonPos users: destroyed when their anim table
            // ends (durations summed from the decomp ANIMCMD_FRAME delays).
            "gScratchSpriteTemplate" => SpriteMachine::Fixed { total: 20, age: 0 },
            "gClawSlashSpriteTemplate" => {
                self.last_sprite_variant = arg(2).max(0) as usize;
                SpriteMachine::Fixed { total: 21, age: 0 }
            }
            "gToxicBubbleSpriteTemplate" => {
                SpriteMachine::Fixed { total: 21, age: 0 }
            }
            "gOctazookaSmokeSpriteTemplate" => SpriteMachine::Fixed { total: 16, age: 0 },
            "gBellSpriteTemplate" => SpriteMachine::Fixed { total: 106, age: 0 },
            "gOpeningEyeSpriteTemplate" => SpriteMachine::Fixed { total: 89, age: 0 },
            "gEclipsingOrbSpriteTemplate" => SpriteMachine::Fixed { total: 43, age: 0 },
            // Affine-terminated templates (durations summed from the decomp
            // AFFINEANIMCMD_FRAME delays, +1 for the end-observing step).
            "gIceCrystalHitLargeSpriteTemplate" | "gIceCrystalHitSmallSpriteTemplate" => SpriteMachine::Fixed { total: 17, age: 0 },
            "gPoisonBubbleSpriteTemplate" => SpriteMachine::Fixed { total: 21, age: 0 },
            "gLusterPurgeCircleSpriteTemplate" | "gPsychUpSpiralSpriteTemplate" => {
                SpriteMachine::Fixed { total: 121, age: 0 }
            }
            // AnimSpriteOnMonPos destroys the ring on the first callback after affineAnimEnded.
            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate" => {
                let y = arg(1) + if arg(3) == 0 { 0 } else {
                    self.anchor(side).coord_y() - self.pic_offset_y_side(side)
                };
                SpriteMachine::AffineOnMon { init: (self.initial_x_offset(arg(0)) as i16, y as i16), store_destroy: false }
            }
            // AnimBowMon: args[0] picks the phase chain.  0 = Step1's
            // TranslateSpriteLinearById leg (data[0] = 6) then Step1_Callback's
            // four rotation frames (data[0] 0->4); 1 = Step2's four linear
            // frames straight into Step4; 2 = Step3 counting data[0] past 8
            // then Step3_Callback's three rotation frames; anything else is
            // Step4 on the first step.
            "gBowMonSpriteTemplate" => {
                let slot = self.attacker_slot();
                let player = self.attacker_is_player;
                let mut phase = match arg(0) {
                    0 => 0,
                    1 => 3,
                    2 => 5,
                    _ => 7,
                };
                let mut d0 = 0;
                let mut rot = 0;
                if phase != 7 && self.main_move_controller && !self.native_frame_open {
                    let _ = bow_mon_step(
                        slot,
                        player,
                        &mut phase,
                        &mut d0,
                        &mut rot,
                        &mut self.battlers,
                        &mut self.sprite_rot,
                        &mut self.shakes,
                    );
                }
                SpriteMachine::BowMon {
                    slot,
                    player,
                    phase,
                    d0,
                    rot,
                }
            }
            // AnimAbsorptionOrb (battle_anim_effects_1.c:2357-2372): starts on
            // the target (InitSpritePosToAnimTarget(TRUE)) and arcs to the attacker.
            "gAbsorptionOrbSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_TARGET).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_TARGET) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_ATTACKER).coord_x(),
                    self.pic_offset_y_side(ANIM_ATTACKER),
                );
                SpriteMachine::ArcFlight(ArcFlight::new(
                    arg(3),
                    (x0 as i16, arg(1) as i16),
                    start,
                    dest,
                    arg(2),
                ))
            }
            // AnimRoarNoiseLine (_Init, :1005-1034): x/y sit on the attacker
            // (`GetBattlerSpriteCoord` + args[0..1]), args[2] picks the drift
            // (0 = up-right, 1 = down-right flipped, else straight right with
            // the sheet's second half), and an enemy attacker mirrors it.
            "gRoarNoiseLineSpriteTemplate" => {
                let mut vx = 0x280;
                let vy = match arg(2) {
                    0 => -0x280,
                    1 => 0x280,
                    _ => 0,
                };
                let mut hflip = false;
                if !self.attacker_is_player {
                    vx = -vx;
                    hflip = true;
                }
                self.last_sprite_variant = usize::from(arg(2) >= 2);
                self.last_sprite_flip = (hflip, arg(2) == 1);
                SpriteMachine::NoiseLine {
                    frac_x: 0,
                    frac_y: 0,
                    vx,
                    vy,
                    x2: 0,
                    y2: 0,
                    left: 14,
                }
            }
            // AnimGrantingStars (battle_anim_effects_1.c:4159-4171): the star
            // is moved to the *attacker's* own coords unless args[2] says
            // otherwise (`SetSpriteCoordsToAnimAttackerCoords`), takes args[0]
            // through `SetAnimSpriteInitialXOffset` and args[1] down, and then
            // walks `TranslateSpriteLinearFixedPoint` for `data[0]` = args[5]
            // calls with data[1]/data[2] = args[3]/args[4] (Cosmic Power's two
            // stars pass 0/32: they only rise) into the stored
            // `DestroyAnimSprite`.
            "gGrantingStarsSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let (vx, vy) = (arg(3), arg(4));
                let left = arg(5);
                // The creation frame's own `AnimateSprites` visit runs the
                // first of those calls (the init callback left
                // `TranslateSpriteLinearFixedPoint` installed and data[0] is
                // one shorter for it): folded in here, like `spawned`.
                let folded = !self.native_frame_open;
                let moved = folded && left > 0;
                let mut image = SpriteImage::new(template);
                if folded { image.advance(); }
                SpriteMachine::LinearFixedPoint {
                    image,
                    left: if moved { left - 1 } else { left },
                    vx,
                    vy,
                    acc_x: if moved { vx } else { 0 },
                    acc_y: if moved { vy } else { 0 },
                    swapped: folded && !moved,
                    x2: if moved { vx >> 8 } else { 0 },
                    y2: if moved { vy >> 8 } else { 0 },
                    init: (x0 as i16, arg(1) as i16),
                }
            }
            // AnimVoltTackleOrbSlide (battle_anim_electric.c:900-926): the orb
            // lands on the attacker's own coords, starts the sheet's second
            // affine anim and grows for 41 calls before sliding ±16px a call.
            "gVoltTackleOrbSlideSpriteTemplate" => {
                let start_x = self.anchor(ANIM_ATTACKER).coord_x();
                self.last_sprite_variant = 1; // StartSpriteAffineAnim(sprite, 1)
                SpriteMachine::VoltOrbSlide {
                    state: 0,
                    // The creation frame's own `AnimateSprites` visit is the
                    // first of the 41 growth calls: folded in.
                    gate: 1,
                    step: if self.attacker_is_player { 16 } else { -16 },
                    x: start_x,
                    start_x,
                }
            }
            // AnimSleepLetterZ (battle_anim_effects_1.c:4242-4273): the Z sits
            // on the attacker — args[0] to the right for a player attacker and
            // to the left for a foe's, args[1] down — with `data[3]` = ±1 the
            // drift's direction; a foe's copy also starts the mirrored affine
            // anim.  The creation frame's own call is the first of the 61
            // (data[0] += data[1] with data[1] still 0, so only the drift
            // accumulator moves): folded in.
            "gSleepLetterZSpriteTemplate" => {
                let (x0, drift) = if self.attacker_is_player {
                    (arg(0), 1)
                } else {
                    (-arg(0), -1)
                };
                if !self.attacker_is_player {
                    self.last_sprite_variant = 1;
                }
                SpriteMachine::SleepLetterZ {
                    rise: 0,
                    age: 1,
                    drift,
                    acc: drift * 2,
                    x2: 0,
                    y2: 0,
                    init: (x0 as i16, arg(1) as i16),
                }
            }
            // AnimYawnCloud (battle_anim_effects_3.c:3459-3486): the cloud
            // starts on the *attacker* and walks to the *target* — where
            // `Cmd_createsprite` planted it — over 64 calls, args[0] picking
            // the affine anim.  The creation frame's own call is the first of
            // the 66 (`data[0]` reads 1 from then on): folded in.
            "gYawnCloudSpriteTemplate" => {
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x(),
                    self.pic_offset_y_side(ANIM_ATTACKER),
                );
                let dest = (
                    self.anchor(side).coord_x(),
                    self.pic_offset_y_side(side),
                );
                self.last_sprite_variant = arg(0).clamp(0, 2) as usize;
                let step_x = ((dest.0 - start.0) << 4) / 64;
                let step_y = ((dest.1 - start.1) << 4) / 64;
                let acc_x = (start.0 << 4) + step_x;
                let acc_y = (start.1 << 4) + step_y;
                SpriteMachine::YawnCloud {
                    age: 1,
                    flash: 0,
                    count: 0,
                    acc_x,
                    acc_y,
                    step_x,
                    step_y,
                    x: acc_x >> 4,
                    y: acc_y >> 4,
                    y2: firered_data::trig::sin_scaled(8, 8),
                    hidden: false,
                    start: (start.0 as i16, start.1 as i16),
                    init: (
                        (start.0 - self.anchor(side).coord_x()) as i16,
                        (start.1 - self.pic_offset_y_side(side)) as i16,
                    ),
                }
            }
            // AnimWishStar (battle_anim_effects_3.c:2077-2113): the star enters
            // from the screen edge *opposite* the attacker at y = 0 — absolute
            // coordinates, so the placement the renderer wants is that edge
            // minus the anchor it hangs the sprite on.  The creation frame's own
            // call is the first of the 65/68 (`age` reads 1, `x2` one step in):
            // folded in, and no mini star falls on it (`age % 3 != 0`).
            "gWishStarSpriteTemplate" => {
                let mirrored = !self.attacker_is_player;
                let x = if mirrored { -16 } else { DISPLAY_WIDTH + 16 };
                let cx = self.anchor(side).coord_x();
                let cy = self.pic_offset_y_side(side);
                SpriteMachine::WishStar {
                    acc_x: 72,
                    acc_y: 16,
                    age: 1,
                    x2: if mirrored { 72 >> 4 } else { -(72 >> 4) },
                    y2: 0,
                    x,
                    y: 0,
                    mirrored,
                    init: ((x - cx) as i16, -cy as i16),
                    side,
                    tag: self.cur_tag,
                }
            }
            // AnimSludgeProjectile (battle_anim_poison.c:187-205): Sludge's
            // blob leaves the *attacker* — args[0]/args[1] through
            // `InitSpritePosToAnimAttacker(sprite, 1)`, so that battler's own
            // X_2/Y_PIC_OFFSET, whatever side the script's createsprite named —
            // for the target's own centre, at args[2] frames a flight and
            // arcing by `data[5]` = -30 (upward): `InitAnimArcTranslation` +
            // `TranslateAnimHorizontalArc`, the pair AnimThrowProjectile drives.
            // args[3] == 0 also asks for the sheet's *third* animation
            // (`StartSpriteAnim(sprite, 2)`) — a table the ROM's template
            // overruns, the port keeps the first variant.
            "gSludgeProjectileSpriteTemplate" => {
                let x0 = self.initial_x_offset(arg(0));
                let start = (
                    self.anchor(ANIM_ATTACKER).coord_x() + x0,
                    self.pic_offset_y_side(ANIM_ATTACKER) + arg(1),
                );
                let dest = (
                    self.anchor(ANIM_TARGET).coord_x(),
                    self.pic_offset_y_side(ANIM_TARGET),
                );
                SpriteMachine::ArcFlight(ArcFlight::new(
                    arg(2),
                    (x0 as i16, arg(1) as i16),
                    start,
                    dest,
                    -30,
                ))
            }
            // AnimRockTomb / _Step (battle_anim_rock.c:715-744): ROCK TOMB's
            // four rocks.  `Cmd_createsprite` plants each on the target's own
            // `X_2`/`Y_PIC_OFFSET` (src/battle_anim.c:397-400), the callback
            // adds only args[0] (`x2`) — args[1] is the parabola's *base*
            // (`data[2]`), so the sprite's own y stays on the picture offset —
            // and args[2] is the launch speed with args[4] the anim frame
            // (`StartSpriteAnim`, 0 in all four calls: the port's first
            // variant, which the renderer already picks).  The creation frame
            // runs the first step (`CreateSpriteAndAnimate`'s chained
            // `AnimateSprite` — the ROM's own `gSprites` dump has `data[0]`
            // 4, `data[3]` -61 and `y2 = args[1] - args[2]` on it), so the
            // state below starts one call in.
            "gRockTombRockSpriteTemplate" => {
                let base = arg(1);
                let mut acc = -arg(2);
                let y2 = base + acc;
                acc += 3;
                if acc > 0 {
                    acc = 0;
                }
                SpriteMachine::RockTomb {
                    base,
                    acc,
                    accel: 4,
                    hold: arg(3),
                    y2,
                    init: (arg(0) as i16, 0),
                }
            }
            other => {
                let _ = other;
                self.last_sprite_default = true;
                SpriteMachine::Fixed {
                    total: self.fallback_lifetime(template, true),
                    age: 0,
                }
            }
        }
    }

}
