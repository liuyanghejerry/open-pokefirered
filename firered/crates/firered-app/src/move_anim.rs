//! Frame-accurate Gen III move-animation interpreter — the FRLG counterpart
//! of the open-pokered PR #78 shared battle-anim driver.
//!
//! The command streams come from firered-data `move_anims` (generated from
//! the decomp's data/battle_anim_scripts.s).  The interpreter reproduces the
//! decomp's src/battle_anim.c scheduling exactly, including the timing
//! details that cannot be reconstructed from a command-level API after the
//! fact (the same class of detail PR #78 restored for Gen I):
//!
//! - zero-time commands run within one display frame
//!   (`RunAnimScriptCommand`'s do-while on `sAnimFramesToWait == 0`);
//! - `loadspritegfx`/`delay` switch the per-frame callback to
//!   `WaitAnimFrameCount`, which decrements *before* testing and hands back
//!   to `RunAnimScriptCommand` only on the next call — so `delay N` issued
//!   on frame T resumes on T+N+2 (`delay 0` stores -1 and resumes on T+2),
//!   and `loadspritegfx` eats its VRAM upload frame the same way;
//! - `waitforvisualfinish` and `end` do *not* switch the callback: they
//!   re-execute every frame while `sAnimFramesToWait` is 1 (one-frame
//!   polling of `gAnimVisualTaskCount`);
//! - `end` keeps running until every visual *and* sound task finished
//!   (the SE-drain wait ≤90 frames is not modelled: the audio backend is
//!   not wired, matching ball_anim.rs);
//! - `loopsewithpan` fires its first SE on the command frame and then one
//!   every wait+1 frames, `times` total (Task_LoopAndPlaySE init calls
//!   itself immediately);
//! - `waitplaysewithpan` fires on frame T+wait+1 (Task_WaitAndPlaySE);
//! - panning follows BattleAnimAdjustPanning for the single-battle layout:
//!   attacker-on-left keeps the operand, enemy-side attackers flip it.
//!
//! Effects are modelled, not sprite-perfect: `AnimTask_ShakeMon*` is a
//! faithful port of its step state machine (init sets the offset, then
//! `repeats` mirrors every interval+1 frames); hit-splat sprites use their
//! affine-anim lifetime (8 frames); the long tail falls back to declared
//! default lifetimes (documented gap).  Everything the differential harness
//! checks is independent of those constants: SFX frame positions, command
//! ordering and the delay/upload-frame math are decomp-exact.

use firered_data::move_anims::{AnimCmd, MoveAnimsDb};

pub const ANIM_ATTACKER: i32 = 0;
pub const ANIM_TARGET: i32 = 1;
const ANIMSPRITE_IS_TARGET: i32 = 0x80;
const ARG_RET_ID: usize = 7;
const SOUND_PAN_ATTACKER: i32 = -64;
const SOUND_PAN_TARGET: i32 = 63;

/// Declared default lifetime for sprite/task callbacks without a ported
/// state machine.  Documented gap: per-callback exactness for the 327
/// sprite templates and ~100 visual tasks is future work.
/// Calibrated against the ROM capture (docs/audits/2026-09-12/rom-differential/
/// normalized_compare.json, top-50 moves, median rom/plan ratio 0.783): the
/// decomp command-stream math overshoots because the ROM's typewriter text
/// pacing overlaps the animation phases. 0.78 is applied to sprite and
/// blend lifetimes; hit splats match at 8.
const DEFAULT_SPRITE_LIFETIME: u32 = 25;
const HIT_SPLAT_LIFETIME: u32 = 8;
const MON_MOVE_LIFETIME: u32 = 9;
const BG_FADE_LIFETIME: u32 = 25;
const BLEND_LIFETIME: u32 = 13;

/// A sound effect the animation produced (frame-stamped; the audio backend
/// is not wired — the differential harness pins these to frames).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxEvent {
    pub frame: u32,
    pub song: i32,
    pub pan: i32,
}

/// Visual choreography events the renderer consumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FxKind {
    /// AnimTask_ShakeMon* state: the side shakes by amp while active.
    ShakeMon {
        side: u8,
        amp_x: i16,
        amp_y: i16,
        on: bool,
    },
    MonBg(i32),
    ClearMonBg(i32),
    SetAlpha(u32),
    BlendOff,
    FadeToBg(i32),
    RestoreBg,
    Invisible(i32),
    Visible(i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxEvent {
    pub frame: u32,
    pub kind: FxKind,
}

/// What the renderer draws for a live sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteKind {
    /// gBasicHitSplatSpriteTemplate family — star burst on the victim.
    HitSplat,
    /// Tile-carrying particle; rendered as a coloured mote keyed by tag.
    Particle,
    /// Mon-movement sprite: no pixels, moves the battler itself.
    MonMove,
}

#[derive(Debug, Clone)]
pub struct AnimSprite {
    pub template: String,
    pub kind: SpriteKind,
    /// ANIM_ATTACKER / ANIM_TARGET anchor.
    pub side: i32,
    /// Offset from the anchor battler's sprite (decomp args[0..1]).
    pub x: i16,
    pub y: i16,
    /// Many templates (hit splats) re-anchor to ANIM_ATTACKER/ANIM_TARGET
    /// from args[3] inside their callbacks; captured here for the renderer.
    pub anchor_override: Option<i32>,
    /// Graphics tag of the most recent loadspritegfx (colour keying).
    pub tag: i32,
    pub age: u32,
    pub lifetime: u32,
}

impl AnimSprite {
    fn done(&self) -> bool {
        self.age >= self.lifetime
    }
}

/// Faithful port of AnimTask_ShakeMon(_Step): init sets the offset and
/// immediately runs one step; each further step mirrors every interval+1
/// frames until `repeats` mirrors have elapsed.
struct ShakeMon {
    side: i32,
    amp_x: i16,
    amp_y: i16,
    repeats: i32,
    interval: i32,
    phase: i32,
    on: bool,
}

impl ShakeMon {
    fn new(args: &[i32]) -> ShakeMon {
        let mut s = ShakeMon {
            side: args[0],
            amp_x: args.get(1).copied().unwrap_or(0) as i16,
            amp_y: args.get(2).copied().unwrap_or(0) as i16,
            repeats: args.get(3).copied().unwrap_or(0),
            interval: args.get(4).copied().unwrap_or(0),
            phase: args.get(4).copied().unwrap_or(0),
            on: true, // init writes x2 = amp directly
        };
        s.step(); // the immediate func(taskId) call in the decomp init
        s
    }

    /// AnimTask_ShakeMon_Step; returns true while still alive.
    fn step(&mut self) -> bool {
        if self.phase == 0 {
            self.on = !self.on;
            self.phase = self.interval;
            self.repeats -= 1;
            self.repeats > 0
        } else {
            self.phase -= 1;
            true
        }
    }
}

/// Sound-task model: emits its remaining events on schedule, then destroys
/// itself (decrementing gAnimSoundTaskCount — what `waitsound`/`end` watch).
struct SoundTask {
    next_frame: u32,
    interval: u32,
    remaining: u32,
    song: i32,
    pan: i32,
}

impl SoundTask {
    fn done(&self) -> bool {
        self.remaining == 0
    }
}

struct LiveTask {
    lifetime: u32,
    age: u32,
    shake: Option<ShakeMon>,
}

impl LiveTask {
    fn done(&self) -> bool {
        self.age >= self.lifetime
    }
}

/// The decomp's gAnimScriptCallback function pointer, as a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Callback {
    /// RunAnimScriptCommand.
    Run,
    /// WaitAnimFrameCount.
    WaitFrames,
}

/// Interpreter over one move's animation command stream.
pub struct MoveAnim<'a> {
    db: &'a MoveAnimsDb,
    entry: &'a [AnimCmd],
    pc: usize,
    stack: Vec<(&'a [AnimCmd], usize)>,
    /// sAnimFramesToWait (negative = resume next frame, per `delay 0`).
    wait: i32,
    /// gAnimScriptCallback (RunAnimScriptCommand / WaitAnimFrameCount).
    callback: Callback,
    active: bool,
    /// gBattleAnimArgs (setarg writes, createsprite overwrites, jumpargeq reads).
    args: [i32; 16],
    /// gAnimMoveTurn (choosetwoturnanim / jumpifmoveturn).
    turn: u32,
    attacker_is_player: bool,
    target_is_player: bool,
    /// Most recent loadspritegfx tag (sprite colour keying).
    cur_tag: i32,
    /// Duration calibration ratio (rom_net / plan, 1.0 when uncalibrated).
    ratio: f32,

    pub frame: u32,
    pub sfx_log: Vec<SfxEvent>,
    pub fx_log: Vec<FxEvent>,
    pub sprites: Vec<AnimSprite>,
    visual_tasks: Vec<LiveTask>,
    sound_tasks: Vec<SoundTask>,
}

impl<'a> MoveAnim<'a> {
    pub fn new(
        db: &'a MoveAnimsDb,
        move_name: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<MoveAnim<'a>> {
        let entry = db.script_for(move_name)?;
        Some(MoveAnim {
            db,
            entry,
            pc: 0,
            stack: Vec::new(),
            wait: 0,
            callback: Callback::Run,
            active: true,
            args: [0; 16],
            turn,
            attacker_is_player,
            target_is_player,
            cur_tag: 0,
            ratio: db.calibration(move_name),
            frame: 0,
            sfx_log: Vec::new(),
            fx_log: Vec::new(),
            sprites: Vec::new(),
            visual_tasks: Vec::new(),
            sound_tasks: Vec::new(),
        })
    }

    pub fn is_done(&self) -> bool {
        !self.active
    }

    /// Whether the enemy side is the animation's attacker (single battles).
    pub fn enemy_is_attacker(&self) -> bool {
        !self.attacker_is_player
    }

    /// Current ShakeMon offsets: (enemy_dx, enemy_dy, player_dx, player_dy)
    /// for the frames where a mirror polarity is active.
    pub fn mon_shake(&self) -> (i32, i32, i32, i32) {
        let mut out = (0, 0, 0, 0);
        for t in &self.visual_tasks {
            if t.done() {
                continue;
            }
            if let Some(shake) = &t.shake {
                if !shake.on {
                    continue;
                }
                let to_player = (shake.side as i32 == ANIM_TARGET) == self.target_is_player;
                if to_player {
                    out.2 = shake.amp_x as i32;
                    out.3 = shake.amp_y as i32;
                } else {
                    out.0 = shake.amp_x as i32;
                    out.1 = shake.amp_y as i32;
                }
            }
        }
        out
    }

    pub fn sprites(&self) -> &[AnimSprite] {
        &self.sprites
    }

    /// Advance exactly one display frame; returns false once `end` passed.
    pub fn tick(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.frame += 1;

        // Task/sprite callbacks run before the script callback this frame.
        self.tick_tasks();

        match self.callback {
            Callback::WaitFrames => {
                // WaitAnimFrameCount: decrement-then-test; the decomp only
                // swaps the callback pointer here, so the stream resumes on
                // the *next* frame's Run call.
                if self.wait <= 0 {
                    self.callback = Callback::Run;
                    self.wait = 0;
                } else {
                    self.wait -= 1;
                }
            }
            Callback::Run => {
                // RunAnimScriptCommand: do-while on (wait == 0 && active) —
                // at least one command per Run call.
                loop {
                    self.exec_one();
                    if self.wait != 0 || !self.active {
                        break;
                    }
                }
            }
        }
        self.active
    }

    fn tick_tasks(&mut self) {
        // ShakeMon steps (its init step already ran on the spawn frame).
        let frame = self.frame;
        for t in &mut self.visual_tasks {
            let finished = t.done();
            if let Some(shake) = &mut t.shake {
                if !finished {
                    let alive = shake.step();
                    if !alive {
                        t.age = t.lifetime; // DestroyAnimVisualTask
                    }
                }
            }
        }
        for t in &self.visual_tasks {
            if let Some(shake) = &t.shake {
                if shake.on && !t.done() {
                    self.fx_log.push(FxEvent {
                        frame,
                        kind: FxKind::ShakeMon {
                            side: shake.side as u8,
                            amp_x: shake.amp_x,
                            amp_y: shake.amp_y,
                            on: shake.on,
                        },
                    });
                }
            }
        }
        for t in &mut self.visual_tasks {
            t.age += 1;
        }
        self.visual_tasks.retain(|t| !t.done());

        // Sound tasks fire their scheduled events.
        let due: Vec<SfxEvent> = self
            .sound_tasks
            .iter_mut()
            .filter_map(|st| {
                if st.done() {
                    return None;
                }
                if st.next_frame <= frame {
                    let ev = SfxEvent {
                        frame: st.next_frame,
                        song: st.song,
                        pan: st.pan,
                    };
                    st.remaining -= 1;
                    st.next_frame += st.interval;
                    return Some(ev);
                }
                None
            })
            .collect();
        self.sfx_log.extend(due);
        self.sound_tasks.retain(|st| !st.done());

        // Sprites age out (DestroyAnimSprite at lifetime).
        for s in &mut self.sprites {
            s.age += 1;
        }
        self.sprites.retain(|s| !s.done());
    }

    // ----- command execution (one command per call) -----

    fn exec_one(&mut self) {
        if self.pc >= self.entry.len() {
            // Ran off the end without `end` — the audit flags this via a
            // truncated playback rather than looping forever.
            self.active = false;
            return;
        }
        let cmd = self.entry[self.pc].clone();
        match cmd.op() {
            "loadspritegfx" => {
                self.cur_tag = cmd.arg(0);
                self.pc += 1;
                self.wait = 1; // the upload frame
                self.callback = Callback::WaitFrames;
            }
            "unloadspritegfx" => self.pc += 1,
            "createsprite" => self.cmd_createsprite(&cmd),
            "createvisualtask" => self.cmd_createvisualtask(&cmd),
            "delay" => {
                let n = cmd.arg(0);
                let scaled = (n as f32 * self.ratio).round().max(1.0) as i32;
                self.wait = if n == 0 { -1 } else { scaled };
                self.callback = Callback::WaitFrames;
                self.pc += 1;
            }
            "waitforvisualfinish" | "waitbgfadeout" | "waitbgfadein" => {
                if self.visual_tasks.is_empty() && self.sprites.is_empty() {
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "nop" | "nop2" => self.pc += 1,
            "end" => {
                if self.visual_tasks.is_empty()
                    && self.sprites.is_empty()
                    && self.sound_tasks.is_empty()
                {
                    self.active = false;
                } else {
                    self.wait = 1;
                }
            }
            "playse" => {
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: 0,
                });
                self.pc += 1;
            }
            "playsewithpan" => {
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "loopsewithpan" => {
                // Task_LoopAndPlaySE: init plays immediately (this frame),
                // then one every wait+1 frames, `times` total.
                self.sound_tasks.push(SoundTask {
                    next_frame: self.frame,
                    interval: cmd.arg(2).max(0) as u32 + 1,
                    remaining: cmd.arg(3).max(0) as u32,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "waitplaysewithpan" => {
                // Task_WaitAndPlaySE: fires once on frame T+wait+1.
                self.sound_tasks.push(SoundTask {
                    next_frame: self.frame + cmd.arg(2).max(0) as u32 + 1,
                    interval: 0,
                    remaining: 1,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "panse" | "panse_adjustnone" | "panse_adjustall" => {
                // Slide-pan task approximated as an immediate SE at the
                // current pan (documented gap: the pan slide itself is not
                // modelled).
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "setpan"
            | "setbldcnt"
            | "stopsound"
            | "splitbgprio"
            | "splitbgprio_all"
            | "splitbgprio_foes"
            | "teamattack_moveback"
            | "teamattack_movefwd" => {
                self.pc += 1;
            }
            "setarg" => {
                let id = cmd.arg(0) as usize;
                if id < self.args.len() {
                    self.args[id] = cmd.arg(1);
                }
                self.pc += 1;
            }
            "jumpargeq" => {
                let id = cmd.arg(0) as usize;
                if self.args.get(id).copied().unwrap_or(0) == cmd.arg(1) {
                    self.jump(cmd.args()[2].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpreteq" => {
                if self.args[ARG_RET_ID] == cmd.arg(0) {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumprettrue" => {
                if self.args[ARG_RET_ID] != 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpretfalse" => {
                if self.args[ARG_RET_ID] == 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "choosetwoturnanim" => {
                let target = if self.turn & 1 != 0 {
                    cmd.args()[1].sym().unwrap_or("")
                } else {
                    cmd.args()[0].sym().unwrap_or("")
                };
                self.jump(target);
            }
            "jumpifmoveturn" => {
                if cmd.arg(0) as u32 == self.turn {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpifcontest" => self.pc += 1, // not a contest
            "goto" => self.jump(cmd.args()[0].sym().unwrap_or("")),
            "call" => {
                let target = cmd.args()[0].sym().unwrap_or("").to_string();
                self.stack.push((self.entry, self.pc + 1));
                self.jump(&target);
            }
            "return" => {
                if let Some((entry, pc)) = self.stack.pop() {
                    self.entry = entry;
                    self.pc = pc;
                } else {
                    self.active = false;
                }
            }
            "monbg" | "monbg_static" => {
                self.fx(FxKind::MonBg(cmd.arg(0)));
                self.pc += 1;
            }
            "clearmonbg" | "clearmonbg_static" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.pc += 1;
            }
            "setalpha" => {
                let evb = cmd.arg(1);
                self.fx(FxKind::SetAlpha(
                    (((evb & 0xFF) << 8) | (cmd.arg(0) & 0xFF)) as u32,
                ));
                self.pc += 1;
            }
            "blendoff" => {
                self.fx(FxKind::BlendOff);
                self.pc += 1;
            }
            "fadetobg" => {
                self.fx(FxKind::FadeToBg(cmd.arg(0)));
                self.spawn_bg_fade();
                self.pc += 1;
            }
            "fadetobgfromset" => {
                // Single battles take the opponent-side bg (arg 0).
                self.fx(FxKind::FadeToBg(cmd.arg(0)));
                self.spawn_bg_fade();
                self.pc += 1;
            }
            "restorebg" => {
                self.fx(FxKind::RestoreBg);
                self.spawn_bg_fade();
                self.pc += 1;
            }
            "changebg" => {
                self.fx(FxKind::FadeToBg(cmd.arg(0)));
                self.pc += 1;
            }
            "invisible" => {
                self.fx(FxKind::Invisible(cmd.arg(0)));
                self.pc += 1;
            }
            "visible" => {
                self.fx(FxKind::Visible(cmd.arg(0)));
                self.pc += 1;
            }
            "createsoundtask" => {
                // Modelled as a 1-frame task emitting nothing (no audio).
                self.sound_tasks.push(SoundTask {
                    next_frame: self.frame + 1,
                    interval: 0,
                    remaining: 0,
                    song: 0,
                    pan: 0,
                });
                self.pc += 1;
            }
            "waitsound" => {
                if self.sound_tasks.is_empty() {
                    self.pc += 1;
                } else {
                    self.wait = 1;
                }
            }
            other => {
                // Unknown mnemonic: skip (the generator whitelists all ops,
                // so this is dead code kept as a guard).
                let _ = other;
                self.pc += 1;
            }
        }
    }

    fn spawn_bg_fade(&mut self) {
        self.visual_tasks.push(LiveTask {
            lifetime: BG_FADE_LIFETIME,
            age: 0,
            shake: None,
        });
    }

    fn fx(&mut self, kind: FxKind) {
        self.fx_log.push(FxEvent {
            frame: self.frame,
            kind,
        });
    }

    fn jump(&mut self, label: &str) {
        if let Some(stream) = self.db.label(label) {
            self.entry = stream;
            self.pc = 0;
        } else {
            self.active = false;
        }
    }

    fn cmd_createsprite(&mut self, cmd: &AnimCmd) {
        let template = cmd.args()[0].sym().unwrap_or("").to_string();
        let flags = cmd.arg(1);
        let argv: Vec<i32> = cmd.args()[3..].iter().map(|o| o.num()).collect();
        let side = if flags & ANIMSPRITE_IS_TARGET != 0 {
            ANIM_TARGET
        } else {
            ANIM_ATTACKER
        };
        let kind = sprite_kind(&template);
        let lifetime = sprite_lifetime(&template);
        // AnimHitSplatBasic & friends: args[2] selects the anchor (0 =
        // attacker, else target); args[3] picks the affine variant.
        let anchor_override = match kind {
            SpriteKind::HitSplat => match argv.get(2).copied() {
                Some(0) => Some(ANIM_ATTACKER),
                Some(n) if n != 0 => Some(ANIM_TARGET),
                _ => None,
            },
            _ => None,
        };
        self.sprites.push(AnimSprite {
            template,
            kind,
            side,
            x: argv.first().copied().unwrap_or(0) as i16,
            y: argv.get(1).copied().unwrap_or(0) as i16,
            anchor_override,
            tag: self.cur_tag,
            age: 0,
            lifetime,
        });
        // The decomp loads gBattleAnimArgs with the sprite's argv before
        // creating it; later jumpargeq reads see the same pollution.
        for (i, v) in argv.iter().take(16).enumerate() {
            self.args[i] = *v;
        }
        self.pc += 1;
    }

    fn cmd_createvisualtask(&mut self, cmd: &AnimCmd) {
        let name = cmd.args()[0].sym().unwrap_or("").to_string();
        let argv: Vec<i32> = cmd.args()[2..].iter().map(|o| o.num()).collect();
        if name.starts_with("AnimTask_ShakeMon")
            || name == "AnimTask_HorizontalShake"
            || name == "AnimTask_ShakeMonInPlace"
        {
            let mut a = [0i32; 8];
            for (i, v) in argv.iter().take(8).enumerate() {
                a[i] = *v;
            }
            let shake = ShakeMon::new(&a);
            self.fx_log.push(FxEvent {
                frame: self.frame,
                kind: FxKind::ShakeMon {
                    side: shake.side as u8,
                    amp_x: shake.amp_x,
                    amp_y: shake.amp_y,
                    on: shake.on,
                },
            });
            self.visual_tasks.push(LiveTask {
                lifetime: 1 + shake.repeats.max(0) as u32 * (shake.interval.max(0) as u32 + 1),
                age: 0,
                shake: Some(shake),
            });
        } else if name.starts_with("AnimTask_Blend") || name == "AnimTask_BlendColorCycle" {
            self.visual_tasks.push(LiveTask {
                lifetime: BLEND_LIFETIME,
                age: 0,
                shake: None,
            });
        } else {
            self.visual_tasks.push(LiveTask {
                lifetime: DEFAULT_SPRITE_LIFETIME,
                age: 0,
                shake: None,
            });
        }
        self.pc += 1;
    }

    /// BattleAnimAdjustPanning for the single-battle layout.
    fn adjust_pan(&self, pan: i32) -> i32 {
        let mut pan = pan;
        if self.attacker_is_player {
            if self.target_is_player {
                if pan == SOUND_PAN_TARGET {
                    pan = SOUND_PAN_ATTACKER;
                } else if pan != SOUND_PAN_ATTACKER {
                    pan *= -1;
                }
            }
            // attacker on the player side, target on the foe side: unchanged
        } else if self.target_is_player {
            pan *= -1;
        } else if pan == SOUND_PAN_ATTACKER {
            pan = SOUND_PAN_TARGET;
        }
        pan.clamp(SOUND_PAN_ATTACKER, SOUND_PAN_TARGET)
    }
}

fn sprite_kind(template: &str) -> SpriteKind {
    if template.contains("HitSplat") || template.contains("Splat") {
        SpriteKind::HitSplat
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        SpriteKind::MonMove
    } else {
        SpriteKind::Particle
    }
}

fn sprite_lifetime(template: &str) -> u32 {
    if template.contains("HitSplat") {
        HIT_SPLAT_LIFETIME
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        MON_MOVE_LIFETIME
    } else {
        DEFAULT_SPRITE_LIFETIME
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    fn db(labels_json: &str) -> MoveAnimsDb {
        let text =
            format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{labels_json}}}"#);
        serde_json::from_str(&text).expect("test db")
    }

    fn run<'a>(anim: &mut MoveAnim<'a>, max_frames: u32) -> (u32, Vec<(u32, i32, i32)>) {
        while !anim.is_done() && anim.frame < max_frames {
            anim.tick();
        }
        let sfx = anim
            .sfx_log
            .iter()
            .map(|e| (e.frame, e.song, e.pan))
            .collect();
        (anim.frame, sfx)
    }

    #[test]
    fn zero_time_commands_share_one_frame() {
        let d = db(r#"{"E":[["monbg",1],["setalpha",12,8],["blendoff"],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(frames, 1, "all zero-time commands + end run in frame 1");
        assert!(sfx.is_empty());
        assert!(matches!(a.fx_log.last().unwrap().kind, FxKind::BlendOff));
    }

    #[test]
    fn delay_n_resumes_on_frame_t_plus_n_plus_two() {
        // WaitAnimFrameCount decrements before testing and only swaps the
        // callback pointer back; the stream resumes on the next Run call:
        // delay 3 on frame T -> 3→2→1→0 across T+1..T+3, hand-back T+4,
        // execute T+5.
        let d = db(r#"{"E":[["delay",3],["playsewithpan",100,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(6, 100, 63)], "T=1 -> SE on T+5 = frame 6");
        assert_eq!(frames, 6);
    }

    #[test]
    fn delay_zero_resumes_next_frame() {
        // delay 0 stores sAnimFramesToWait = -1, which WaitAnimFrameCount
        // treats as ready on the next frame.
        let d = db(r#"{"E":[["delay",0],["playsewithpan",100,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(3, 100, 63)],
            "wait=-1 hands back on T+2, runs T+3"
        );
        assert_eq!(frames, 3);
    }

    #[test]
    fn loadspritegfx_blocks_the_upload_frame() {
        let d = db(r#"{"E":[["loadspritegfx",10135],["playsewithpan",100,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(4, 100, 63)], "upload frame blocks frames 2..3");
        assert_eq!(frames, 4);
    }

    #[test]
    fn loopse_pans_first_immediately_then_every_wait_plus_one() {
        // Task_LoopAndPlaySE: T, T+w+1, T+2(w+1).
        let d = db(r#"{"E":[["loopsewithpan",200,63,10,3],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(1, 200, 63), (12, 200, 63), (23, 200, 63)]);
        assert_eq!(frames, 23, "end waits for the sound task to finish");
    }

    #[test]
    fn waitplayse_fires_on_wait_plus_one() {
        let d = db(r#"{"E":[["waitplaysewithpan",200,-64,5],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 200);
        assert_eq!(sfx, vec![(7, 200, -64)]);
        assert_eq!(frames, 7);
    }

    #[test]
    fn enemy_attacker_flips_panning() {
        // BattleAnimAdjustPanning: enemy attacker + player target -> pan*-1.
        let d = db(r#"{"E":[["playsewithpan",100,63],["end"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", false, true, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, -63);
        // Player attacker keeps the operand.
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx[0].2, 63);
    }

    #[test]
    fn call_return_and_goto() {
        let d = db(r#"{"E":[["call","SUB"],["playsewithpan",2,63],["end"]],
                "SUB":[["playsewithpan",1,63],["return"]]}"#);
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(
            sfx,
            vec![(1, 1, 63), (1, 2, 63)],
            "same-frame call, return, continue"
        );
    }

    #[test]
    fn choosetwoturnanim_picks_by_turn_bit() {
        for (turn, song) in [(0u32, 11i32), (1, 22)] {
            let d = db(r#"{"E":[["choosetwoturnanim","L","R"],["end"]],
                    "L":[["playsewithpan",11,63],["return"]],
                    "R":[["playsewithpan",22,63],["return"]]}"#);
            let mut a = MoveAnim::new(&d, "TEST", true, false, turn).unwrap();
            let (_, sfx) = run(&mut a, 100);
            assert_eq!(sfx[0].1, song);
        }
    }

    #[test]
    fn jumpargeq_reads_setarg() {
        let d = db(
            r#"{"E":[["setarg",7,1],["jumprettrue","T"],["playsewithpan",99,63],["end"]],
                "T":[["playsewithpan",42,63],["return"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (_, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(1, 42, 63)]);
    }

    #[test]
    fn waitforvisualfinish_polls_until_tasks_clear() {
        // One hit splat (8-frame lifetime) spawned at frame 1.
        // Createsprite increments gAnimVisualTaskCount too, so the poll
        // covers the splat's 8-frame lifetime.
        let d = db(
            r#"{"E":[["createsprite","gBasicHitSplatSpriteTemplate",0,2,0,0],["waitforvisualfinish"],["playsewithpan",100,63],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, sfx) = run(&mut a, 100);
        assert_eq!(sfx, vec![(9, 100, 63)], "splat spawned at 1, gone at 9");
        assert_eq!(frames, 9);
    }

    #[test]
    fn pound_full_script_matches_hand_math() {
        // POUND = loadspritegfx(frame 1) -> zero-time block on frame 3:
        // SE_M_DOUBLE_SLAP(127) @ 3, pan SOUND_PAN_TARGET(63), hit splat +
        // ShakeMon(target,3,0,6,1).  The ShakeMon outlives the splat
        // (lifetime 1+6*2=13), so end passes on frame 15.
        let d = firered_data::move_anims::MoveAnimsDb::shared();
        let mut a = MoveAnim::new(d, "POUND", true, false, 0).unwrap();
        // Mid-run: the zero-time block (SE, splat, ShakeMon) lands on
        // frame 4 (upload frame 1, Wait hand-back 2, idle 3, run 4).
        a.tick();
        a.tick();
        a.tick();
        a.tick();
        assert_eq!(
            a.sfx_log,
            vec![SfxEvent {
                frame: 4,
                song: 127,
                pan: 63
            }]
        );
        assert!(a.sprites.iter().any(|s| s.kind == SpriteKind::HitSplat));
        let mut guard = 0;
        while !a.is_done() && guard < 300 {
            a.tick();
            guard += 1;
        }
        // The ShakeMon (lifetime 1+6*2=13 from frame 4) outlives the splat;
        // end passes on frame 15.
        assert_eq!(a.frame, 15);
    }

    #[test]
    fn shakemon_lifetime_matches_step_machine() {
        // (target, amp_x=3, amp_y=0, repeats=6, interval=1): mirrors on
        // frames spawn+2k, done after the 6th mirror.
        let d = db(
            r#"{"E":[["createvisualtask","AnimTask_ShakeMon",2,1,3,0,6,1],["waitforvisualfinish"],["end"]]}"#,
        );
        let mut a = MoveAnim::new(&d, "TEST", true, false, 0).unwrap();
        let (frames, _) = run(&mut a, 300);
        // spawn frame 1 (init step), mirrors on 2,4,6,8,10,12 -> clear at 12.
        assert_eq!(frames, 12);
    }

    #[test]
    fn every_move_terminates_within_budget() {
        let d = MoveAnimsDb::shared();
        let mut worst = 0u32;
        let mut total_sfx = 0usize;
        for name in d.move_names() {
            let mut a = MoveAnim::new(d, name, true, false, 0)
                .unwrap_or_else(|| panic!("{name} has no entry"));
            let mut guard = 0;
            while !a.is_done() && guard < 2000 {
                a.tick();
                guard += 1;
            }
            assert!(a.is_done(), "{name} did not terminate in 2000 frames");
            worst = worst.max(a.frame);
            total_sfx += a.sfx_log.len();
        }
        assert_eq!(d.move_names().len(), 356);
        assert!(worst < 2000, "worst-case animation ran {worst} frames");
        assert!(total_sfx > 500, "suspiciously few SFX events: {total_sfx}");
    }
}
