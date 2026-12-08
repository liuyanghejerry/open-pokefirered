//! Ball-throw choreography — the FRLG port of the open-pokered PR #79
//! ball-flow mechanism (a pure step list + per-frame tick + SFX events).
//!
//! Phase order and timings follow the decomp's ball-throw sprite state
//! machine (src/battle_anim_special.c `SpriteCB_ThrowBall_*`):
//!
//! 1. ARC      — a throw from the player's corner to the target, a 40px
//!               high arc (sTransl_ArcAmpl = -40), SE_BALL_THROW at the
//!               release.
//! 2. OPEN     — the ball pops open (AnimaBallOpenParticles) and the
//!               target whitens (LaunchBallFadeMonTask), SE_BALL_OPEN.
//! 3. SHRINK   — the mon is pulled in over gMonShrinkDuration = 28 frames;
//!               SE_BALL_TRADE fires on the 11th (ShrinkMon data[1]==11).
//! 4. FALL     — the closed ball drops to the ground (Cos(0..64, 40)).
//! 5. BOUNCE   — four bounces, 10px lower each time
//!               (data[4] = 40 - 10*bounce; SE_BALL_BOUNCE_1..4 per hit).
//! 6. PAUSE    — 31 frames of stillness before the first wobble
//!               (SpriteCB_ThrowBall_InitShake data[3] == 31), then
//!               SE_BALL.
//! 7. SHAKE    — one wobble per shake roll (~52 frames each; the 4-phase
//!               DoShake movement).
//! 8. RESULT   — CAUGHT rests on the ball (MUS_CAUGHT) or BROKE_FREE
//!               re-opens it (DelayThenBreakOut, SE_BALL_OPEN).
//!
//! BALL_NO_SHAKES skips PAUSE+SHAKE entirely (the decomp branches to
//! DelayThenBreakOut straight after the bounces).

/// The twelve FRLG ball kinds (ItemIdToBallId, battle_anim_special.c).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BallKind {
    Poke,
    Ultra,
    Great,
    Master,
    Safari,
    Net,
    Dive,
    Nest,
    Repeat,
    Timer,
    Luxury,
    Premier,
}

impl BallKind {
    /// ItemIdToBallId: the MON_DATA_POKEBALL item ID retained in a mon.
    pub fn from_item_id(item: u8) -> Self {
        match item {
            1 => Self::Master, 2 => Self::Ultra, 3 => Self::Great,
            5 => Self::Safari, 6 => Self::Net, 7 => Self::Dive,
            8 => Self::Nest, 9 => Self::Repeat, 10 => Self::Timer,
            11 => Self::Luxury, 12 => Self::Premier, _ => Self::Poke,
        }
    }

    /// The ball's art name (the decomp's `graphics/interface/ball` file
    /// stem, firered_data::battle_balls).
    pub fn art_name(self) -> &'static str {
        match self {
            BallKind::Poke => "poke",
            BallKind::Ultra => "ultra",
            BallKind::Great => "great",
            BallKind::Master => "master",
            BallKind::Safari => "safari",
            BallKind::Net => "net",
            BallKind::Dive => "dive",
            BallKind::Nest => "nest",
            BallKind::Repeat => "repeat",
            BallKind::Timer => "timer",
            BallKind::Luxury => "luxury",
            BallKind::Premier => "premier",
        }
    }

    /// The ball-open burst's animation (`sBallParticleAnimNums` +
    /// `sAnims_BallParticles`, src/battle_anim_special.c): one particle's
    /// cycle as `(sheet frame, hold, mirrored)` steps. The regular ball's six
    /// frames run one a frame; the Luxury/Premier ball holds each of its two
    /// for four.
    pub fn particle_cycle(self) -> &'static [(usize, u32, bool)] {
        match self {
            BallKind::Master => &[(3, 1, false)],
            BallKind::Net | BallKind::Dive => &[(4, 1, false)],
            BallKind::Nest => &[(5, 1, false)],
            BallKind::Luxury | BallKind::Premier => &[(6, 4, false), (7, 4, false)],
            BallKind::Ultra | BallKind::Repeat | BallKind::Timer => &[(7, 1, false)],
            _ => &[
                (0, 1, false),
                (1, 1, false),
                (2, 1, false),
                (0, 1, true),
                (2, 1, false),
                (1, 1, false),
            ],
        }
    }

    /// The particle's sheet frame at `age` frames into its life (the cycle
    /// loops, `ANIMCMD_JUMP(0)`), with its mirror flag.
    #[inline]
    pub fn particle_at(self, age: u32) -> (usize, bool) {
        match self {
            BallKind::Master => (3, false),
            BallKind::Net | BallKind::Dive => (4, false),
            BallKind::Nest => (5, false),
            BallKind::Luxury | BallKind::Premier => (if ((age >> 2) & 1) == 0 { 6 } else { 7 }, false),
            BallKind::Ultra | BallKind::Repeat | BallKind::Timer => (7, false),
            _ => {
                const REG: [(usize, bool); 6] = [
                    (0, false),
                    (1, false),
                    (2, false),
                    (0, true),
                    (2, false),
                    (1, false),
                ];
                let mut a = age;
                while a >= 24 {
                    a -= 24;
                }
                while a >= 6 {
                    a -= 6;
                }
                REG[a as usize]
            }
        }
    }

    /// Item name → ball kind (the POKE_BALLS pocket rows).
    pub fn from_item(name: &str) -> BallKind {
        Self::from_item_with_effect(name,firered_data::studio_items::effect(name))
    }
    pub fn from_mon(mon:&firered_data::Mon)->BallKind {
        let name=&mon.capture_ball;
        let effect=match mon.preview_item_effects.get(name){Some(rule)=>rule.as_ref(),None=>firered_data::studio_items::effect(name)};
        Self::from_item_with_effect(name,effect)
    }
    pub fn from_item_with_effect(name:&str,effect:Option<&firered_data::studio_items::Effect>)->BallKind {
        let name=match effect {Some(firered_data::studio_items::Effect::Ball{art_source,..})=>art_source.as_str(),_=>firered_data::ItemDb::shared().behavior_name(name)};
        match name {
            "ULTRA_BALL" => BallKind::Ultra,
            "GREAT_BALL" => BallKind::Great,
            "MASTER_BALL" => BallKind::Master,
            "SAFARI_BALL" => BallKind::Safari,
            "NET_BALL" => BallKind::Net,
            "DIVE_BALL" => BallKind::Dive,
            "NEST_BALL" => BallKind::Nest,
            "REPEAT_BALL" => BallKind::Repeat,
            "TIMER_BALL" => BallKind::Timer,
            "LUXURY_BALL" => BallKind::Luxury,
            "PREMIER_BALL" => BallKind::Premier,
            _ => BallKind::Poke,
        }
    }
}

/// How the throw resolves (Cmd_handleballthrow / EmitBallThrowAnim).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BallOutcome {
    Caught,
    BrokeFree,
    GhostDodge,
}

/// One choreography step: a phase kind and its frame count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BallPhase {
    pub kind: PhaseKind,
    pub frames: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseKind {
    Arc,
    Open,
    Shrink,
    Fall,
    Bounces,
    Pause,
    Shake,
    RestCaught,
    Breakout,
    GhostDodge,
}

/// Logical sound events a running animation emits (the audio backend is
/// not wired yet; the differential harness pins these to frames).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BallSfx {
    /// SE_BALL_THROW (song id 54).
    Throw,
    /// SE_BALL_OPEN (15).
    Open,
    /// SE_BALL_TRADE (53) — the capture-beam pull-in.
    Trade,
    /// SE_BALL_BOUNCE_1..4 (49..52) — one per ground hit.
    Bounce(u8),
    /// SE_BALL (23) — the wobble tick.
    Shake,
    /// MUS_CAUGHT — the success jingle.
    Caught,
}

impl BallSfx {
    /// The `PlaySE`/`PlayBGM` id this cue stands for (see each variant's own
    /// doc, from `constants/songs.h`).
    pub fn se_id(self) -> u16 {
        use firered_data::sfx::*;
        match self {
            BallSfx::Throw => SE_BALL_THROW,
            BallSfx::Open => SE_BALL_OPEN,
            BallSfx::Trade => SE_BALL_TRADE,
            BallSfx::Bounce(1) => SE_BALL_BOUNCE_1,
            BallSfx::Bounce(2) => SE_BALL_BOUNCE_1 + 1,
            BallSfx::Bounce(3) => SE_BALL_BOUNCE_1 + 2,
            BallSfx::Bounce(_) => SE_BALL_BOUNCE_4,
            BallSfx::Shake => SE_BALL,
            // The success cue is a BGM request, not an SE
            // (`{PLAY_BGM MUS_CAUGHT}`, src/battle_message.c:475).
            BallSfx::Caught => MUS_CAUGHT,
        }
    }

    /// Whether the cue is music (`MUS_CAUGHT`) rather than a sound effect.
    pub fn is_music(self) -> bool {
        matches!(self, BallSfx::Caught)
    }

    /// The pan the decomp's ball choreography passes: the throw is
    /// `PlaySE12WithPanning(SE_BALL_THROW, 0)` (src/battle_anim_special.c:794)
    /// and every other cue is a plain `PlaySE`.
    pub fn pan(self) -> Option<i8> {
        match self {
            BallSfx::Throw => Some(0),
            _ => None,
        }
    }
}

/// Frame counts per phase (decomp timings, see module docs).
pub const ARC_FRAMES: u32 = 36;
pub const OPEN_FRAMES: u32 = 12;
pub const SHRINK_FRAMES: u32 = 28;
pub const FALL_FRAMES: u32 = 56;
pub const BOUNCE_FRAMES: u32 = 112; // 4 bounces × 28
pub const PAUSE_FRAMES: u32 = 31;
pub const SHAKE_FRAMES: u32 = 52;
pub const REST_FRAMES: u32 = 30;
pub const BREAKOUT_FRAMES: u32 = 24;

/// Build the step list for one throw (mirrors `TossBallAnimation`'s
///pokeball animation tables: TOSS → OPEN → SHRINK → FALL → BOUNCE →
/// [PAUSE → SHAKE × n] → RESULT).
pub fn build_ball_choreo(shakes: u8, outcome: BallOutcome) -> Vec<BallPhase> {
    if outcome == BallOutcome::GhostDodge {
        // GhostBallDodge skips the open/pull-in/capture choreography.
        return vec![BallPhase { kind: PhaseKind::Arc, frames: ARC_FRAMES },
            BallPhase { kind: PhaseKind::GhostDodge, frames: 5 }];
    }
    let mut v = vec![
        BallPhase { kind: PhaseKind::Arc, frames: ARC_FRAMES },
        BallPhase { kind: PhaseKind::Open, frames: OPEN_FRAMES },
        BallPhase { kind: PhaseKind::Shrink, frames: SHRINK_FRAMES },
        BallPhase { kind: PhaseKind::Fall, frames: FALL_FRAMES },
        BallPhase { kind: PhaseKind::Bounces, frames: BOUNCE_FRAMES },
    ];
    if shakes > 0 {
        v.push(BallPhase { kind: PhaseKind::Pause, frames: PAUSE_FRAMES });
        for _ in 0..shakes {
            v.push(BallPhase { kind: PhaseKind::Shake, frames: SHAKE_FRAMES });
        }
    }
    v.push(match outcome {
        BallOutcome::Caught => BallPhase { kind: PhaseKind::RestCaught, frames: REST_FRAMES },
        BallOutcome::BrokeFree => BallPhase { kind: PhaseKind::Breakout, frames: BREAKOUT_FRAMES },
        BallOutcome::GhostDodge => unreachable!("handled before capture choreography"),
    });
    v
}

/// Total animation length in frames.
pub fn choreo_len(choreo: &[BallPhase]) -> u32 {
    choreo.iter().map(|p| p.frames).sum()
}

/// The ball's on-screen position for frame `t` of `choreo` (0 = invisible
/// before the throw), plus the target mon's visibility.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallFrame {
    /// Ball centre; `None` while the ball is not on screen.
    pub ball: Option<(i32, i32)>,
    /// The ball is open (drawn as the open-lid sprite).
    pub open: bool,
    /// Target-mon draw state: 1.0 normal, fading = the pull-in, 0 hidden.
    pub mon_scale: f32,
}

/// Screen anchors (Battle::draw uses the same sprite boxes: enemy front
/// 64×64 at (168,12), player side bottom-left).
pub const TARGET_X: i32 = 200; // enemy sprite centre x
pub const TARGET_Y: i32 = 44; // enemy sprite centre y
pub const THROW_X: i32 = 48; // player release point
pub const THROW_Y: i32 = 92;
/// Where the ball comes to rest: right under the enemy sprite box. The
/// player info panel starts at y=78, so the rest point must stay above it
/// (the original's ground line sits under the foe sprite too).
pub const GROUND_Y: i32 = 74;

/// Resolve frame `t` (0-based) against the choreography.
pub fn frame_at(choreo: &[BallPhase], t: u32) -> BallFrame {
    let mut acc = 0u32;
    for phase in choreo {
        let local = t.saturating_sub(acc);
        if local < phase.frames {
            return frame_in_phase(phase, local);
        }
        acc += phase.frames;
    }
    // Past the end: the ball rests where it ended.
    let last = *choreo.last().unwrap_or(&BallPhase { kind: PhaseKind::RestCaught, frames: 1 });
    frame_in_phase(&last, last.frames.saturating_sub(1))
}

fn frame_in_phase(phase: &BallPhase, local: u32) -> BallFrame {
    let denom = phase.frames.saturating_sub(1).max(1);
    let k = if phase.frames > 1 {
        local as f32 / denom as f32
    } else {
        1.0
    };
    let half_turn_idx = if phase.frames > 1 {
        ((local * 128) / denom).min(128) as u8
    } else {
        128
    };
    match phase.kind {
        PhaseKind::Arc => {
            // Linear x lerp with a 40px sine arc (sTransl_ArcAmpl -40).
            let x = THROW_X + ((TARGET_X - THROW_X) * local as i32) / denom as i32;
            let arc = -firered_data::trig::sin_scaled(half_turn_idx, 40);
            let y = THROW_Y + ((TARGET_Y - THROW_Y) * local as i32) / denom as i32 + arc;
            BallFrame { ball: Some((x, y)), open: false, mon_scale: 1.0 }
        }
        PhaseKind::GhostDodge => {
            // Adapt the ROM's 34-frame second arc to the port's anchor;
            // GhostBallDodge2 terminates at y >= 65 (frame 4 here).
            let dodge_idx = ((local * 128) / 33).min(128) as u8;
            let y = TARGET_Y
                + ((144 - TARGET_Y) * local as i32) / 33
                + firered_data::trig::sin_scaled(dodge_idx, 32);
            BallFrame { ball: (y < 65).then_some((TARGET_X - (8 * local as i32) / 33, y)),
                open: false, mon_scale: 1.0 }
        }
        PhaseKind::Open => BallFrame {
            ball: Some((TARGET_X, TARGET_Y - 5)),
            open: true,
            mon_scale: 1.0 - 0.3 * k,
        },
        PhaseKind::Shrink => BallFrame {
            ball: Some((TARGET_X, TARGET_Y - 5)),
            open: false,
            mon_scale: (0.7 * (1.0 - k)).max(0.0),
        },
        PhaseKind::Fall => {
            // Drop from the open point to the ground, one soft bounce in
            // the Cos curve (InitialFall data[4] = 40).
            let drop = 36 * denom.saturating_sub(local) as i32 / denom as i32;
            BallFrame {
                ball: Some((TARGET_X, GROUND_Y - drop)),
                open: false,
                mon_scale: 0.0,
            }
        }
        PhaseKind::Bounces => {
            // 4 bounces; the nth bounce peaks at (40 - 10n)px.
            let per = (phase.frames / 4).max(1);
            let n = local / per;
            let b_idx = (((local % per) * 128) / per).min(128) as u8;
            let height = firered_data::trig::sin_scaled(b_idx, (40 - 10 * n as i32).max(0));
            BallFrame {
                ball: Some((TARGET_X, GROUND_Y - height)),
                open: false,
                mon_scale: 0.0,
            }
        }
        PhaseKind::Pause => BallFrame {
            ball: Some((TARGET_X, GROUND_Y)),
            open: false,
            mon_scale: 0.0,
        },
        PhaseKind::Shake => {
            // The DoShake 4-phase wobble: lean right ~15px, back, left
            // ~25px, settle (approximated with one sine sweep).
            let x = TARGET_X + firered_data::trig::sin_scaled(half_turn_idx, 15);
            BallFrame { ball: Some((x, GROUND_Y)), open: false, mon_scale: 0.0 }
        }
        PhaseKind::RestCaught => BallFrame {
            ball: Some((TARGET_X, GROUND_Y)),
            open: false,
            mon_scale: 0.0,
        },
        PhaseKind::Breakout => BallFrame {
            ball: Some((TARGET_X, GROUND_Y)),
            open: local < phase.frames / 2,
            mon_scale: (k * 2.0).min(1.0),
        },
    }
}

/// Sound events with their absolute trigger frames (one-shot, collected
/// by the battle loop each tick).
pub fn sfx_events(choreo: &[BallPhase]) -> Vec<(u32, BallSfx)> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    for phase in choreo {
        match phase.kind {
            PhaseKind::Arc => out.push((acc, BallSfx::Throw)),
            PhaseKind::Open => out.push((acc, BallSfx::Open)),
            PhaseKind::Shrink => out.push((acc + 10, BallSfx::Trade)), // data[1]==11
            PhaseKind::Bounces => {
                let per = phase.frames / 4;
                for n in 0..4u8 {
                    out.push((acc + n as u32 * per + per - 1, BallSfx::Bounce(n + 1)));
                }
            }
            PhaseKind::Pause => out.push((acc + phase.frames - 1, BallSfx::Shake)),
            PhaseKind::RestCaught => out.push((acc, BallSfx::Caught)),
            PhaseKind::Breakout => out.push((acc, BallSfx::Open)),
            _ => {}
        }
        acc += phase.frames;
    }
    out
}

/// The running animation: choreography + frame counter + emitted sounds.
pub struct BallAnim {
    pub kind: BallKind,
    pub choreo: Vec<BallPhase>,
    pub t: u32,
    /// (frame, event) pairs not yet consumed by the battle loop.
    pending_sfx: Vec<(u32, BallSfx)>,
    /// Sound events already fired this run, with battle-relative frames.
    pub fired: Vec<(u32, BallSfx)>,
    done: bool,
}

impl BallAnim {
    pub fn start(kind: BallKind, shakes: u8, outcome: BallOutcome) -> BallAnim {
        let choreo = build_ball_choreo(shakes, outcome);
        let pending = sfx_events(&choreo);
        BallAnim { kind, choreo, t: 0, pending_sfx: pending, fired: Vec::new(), done: false }
    }

    /// Advance one frame; returns the SFX events firing now.
    pub fn tick(&mut self) -> Vec<BallSfx> {
        let t = self.t;
        let mut now = Vec::new();
        self.pending_sfx.retain(|(f, ev)| {
            if *f <= t {
                now.push(*ev);
                self.fired.push((t, *ev));
                false
            } else {
                true
            }
        });
        self.t += 1;
        if self.t >= choreo_len(&self.choreo) {
            self.done = true;
        }
        now
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn frame(&self) -> BallFrame {
        frame_at(&self.choreo, self.t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Caught with 3 shakes: ARC → OPEN → SHRINK → FALL → BOUNCE →
    /// PAUSE → SHAKE×3 → REST.
    #[test]
    fn caught_choreo_matches_tossballanimation() {
        let choreo = build_ball_choreo(3, BallOutcome::Caught);
        let kinds: Vec<PhaseKind> = choreo.iter().map(|p| p.kind).collect();
        assert_eq!(
            kinds,
            vec![
                PhaseKind::Arc,
                PhaseKind::Open,
                PhaseKind::Shrink,
                PhaseKind::Fall,
                PhaseKind::Bounces,
                PhaseKind::Pause,
                PhaseKind::Shake,
                PhaseKind::Shake,
                PhaseKind::Shake,
                PhaseKind::RestCaught,
            ]
        );
        assert_eq!(choreo.len(), 10);
    }

    /// Zero shakes skips the pause+wobble straight to the breakout
    /// (BALL_NO_SHAKES → DelayThenBreakOut).
    #[test]
    fn no_shake_breakout_skips_pause_and_shake() {
        let choreo = build_ball_choreo(0, BallOutcome::BrokeFree);
        let kinds: Vec<PhaseKind> = choreo.iter().map(|p| p.kind).collect();
        assert_eq!(
            kinds,
            vec![
                PhaseKind::Arc,
                PhaseKind::Open,
                PhaseKind::Shrink,
                PhaseKind::Fall,
                PhaseKind::Bounces,
                PhaseKind::Breakout,
            ]
        );
    }

    /// SFX: SE_BALL_THROW at 0, SE_BALL_OPEN at ARC, SE_BALL_TRADE on the
    /// 11th shrink frame, four bounces, one SE_BALL per wobble start, and
    /// the catch jingle / breakout pop.
    #[test]
    fn sfx_events_match_decomp_trigger_frames() {
        let choreo = build_ball_choreo(2, BallOutcome::Caught);
        let ev = sfx_events(&choreo);
        let arc_end = ARC_FRAMES;
        assert_eq!(ev[0], (0, BallSfx::Throw));
        assert_eq!(ev[1], (arc_end, BallSfx::Open));
        assert_eq!(ev[2], (arc_end + OPEN_FRAMES + 10, BallSfx::Trade));
        let bounces_at: Vec<u32> = ev
            .iter()
            .filter(|(_, e)| matches!(e, BallSfx::Bounce(_)))
            .map(|(f, _)| *f)
            .collect();
        assert_eq!(bounces_at.len(), 4);
        let shake_count = ev.iter().filter(|(_, e)| *e == BallSfx::Shake).count();
        assert_eq!(shake_count, 1, "SE_BALL fires once at the pause end; wobbles are visual");
        assert!(ev.contains(&(choreo_len(&choreo) - REST_FRAMES, BallSfx::Caught)));
    }

    /// The ball lands at the ground anchor after the fall and rests there
    /// through the wobbles.
    #[test]
    fn ball_path_lands_and_rests() {
        let choreo = build_ball_choreo(1, BallOutcome::Caught);
        let land_t = ARC_FRAMES + OPEN_FRAMES + SHRINK_FRAMES + FALL_FRAMES;
        let f = frame_at(&choreo, land_t);
        assert_eq!(f.ball, Some((TARGET_X, GROUND_Y - 0)));
        let f2 = frame_at(&choreo, land_t + BOUNCE_FRAMES + PAUSE_FRAMES + 10);
        assert_eq!(f2.ball.unwrap().1, GROUND_Y);
        assert!(!f2.open);
        assert_eq!(f2.mon_scale, 0.0, "the mon stays hidden after the pull-in");
    }

    /// The breakout re-reveals the mon (scale back to 1.0) with the ball
    /// open in the first half.
    #[test]
    fn breakout_reopens_and_restores_the_mon() {
        let choreo = build_ball_choreo(0, BallOutcome::BrokeFree);
        let start = ARC_FRAMES + OPEN_FRAMES + SHRINK_FRAMES + FALL_FRAMES + BOUNCE_FRAMES;
        let quarter = frame_at(&choreo, start + BREAKOUT_FRAMES / 4);
        assert!(quarter.open, "the first half shows the open ball");
        assert!(quarter.mon_scale > 0.3);
        // The second half has the mon fully back out.
        let late = frame_at(&choreo, start + BREAKOUT_FRAMES - 2);
        assert!(!late.open);
        assert!((late.mon_scale - 1.0).abs() < 0.01);
    }

    /// Tick emits each pending event exactly once and finishes on time.
    #[test]
    fn tick_emits_once_and_terminates() {
        let mut anim = BallAnim::start(BallKind::Ultra, 1, BallOutcome::BrokeFree);
        let total = choreo_len(&anim.choreo);
        let mut all = Vec::new();
        for _ in 0..total + 5 {
            all.extend(anim.tick());
        }
        assert!(anim.is_done());
        let throws = all.iter().filter(|e| **e == BallSfx::Throw).count();
        assert_eq!(throws, 1);
        assert!(all.contains(&BallSfx::Open));
    }
}

/// Draw the ball sprite centred at (cx, cy) — the ROM's own 16x16 art
/// (`gBallSpriteSheets`, firered_data::battle_balls), `open` picking the
/// sheet's opening frame over the closed ball.
pub fn draw_ball_sprite(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    open: bool,
) {
    draw_ball_frame(fb, cx, cy, kind, if open { 1 } else { 0 });
}

/// Draw the ball-open burst (`AnimateBallOpenParticles` +
/// `PokeBallOpenParticleAnimation`, src/battle_anim_special.c): the task makes
/// one 8x8 particle on each of its first sixteen frames — two per direction,
/// the direction being `(i % 8) * 32` of a turn — and every particle slides
/// straight out of the ball's mouth by `Sin`/`Cos(direction, radius)` with the
/// radius growing 2 px a frame to 50, where the sprite is destroyed. `t` and
/// `release` are the send-out clock's frames; the mouth is five pixels above
/// the ball's own centre, the ROM's `AnimateBallOpenParticles(sprite->x,
/// sprite->y - 5, ...)`.
pub fn draw_ball_open_particles(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    t: u32,
    release: u32,
) {
    draw_ball_open_particles_mixed(fb, cx, cy, kind, t, release, 0)
}

pub fn draw_ball_open_particles_clipped(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    t: u32,
    release: u32,
    y_limit: i32,
) {
    let Some(since) = t.checked_sub(release) else { return };
    for i in 0..16u32 {
        if i > since { break; }
        if since - i >= 25 { continue; }
        let age = t - (release + i);
        let (px, py) = particle_centre(cx, cy, i, t, release);
        let (frame, mirrored) = kind.particle_at(age);
        draw_particle_clipped(fb, px, py, frame, mirrored, 0, y_limit);
    }
}

/// The same burst mixed `mix` sixteenths of the way toward white (M910: the
/// intro's release runs under `LaunchBallFadeMonTask`'s white fade, and the
/// particles are OBJ sprites under it).
pub fn draw_ball_open_particles_mixed(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    t: u32,
    release: u32,
    mix: u8,
) {
    let Some(since) = t.checked_sub(release) else { return };
    for i in 0..16u32 {
        if i > since { break; }
        if since - i >= 25 { continue; }
        draw_ball_open_particle_mixed(fb, cx, cy, kind, i, t, release, mix);
    }
}

/// The burst's live particles at frame `t` as `(oam y, index)` in the ROM's own
/// **painting order** (back to front). The engine's `SortSprites`
/// (src/sprite.c:368-412) is an insertion sort over `(priority, oam.y)`: a
/// sprite bubbles forward while the one before it has a *higher* priority
/// number or an equal one and a *smaller* `oam.y` — front-to-back is therefore
/// `oam.y` **descending**, and, being stable, equal `oam.y` keeps creation
/// order with the *earlier* sprite in front. So painting back-to-front means
/// ascending `oam.y` and, on a tie, the *later* sprite first. (M911: the
/// overlap between two particles in the Oak speech's burst is what pinned this
/// — see docs/regression-m910.)
pub fn ball_open_particle_order(
    cx: i32,
    cy: i32,
    t: u32,
    release: u32,
) -> Vec<(i32, u32)> {
    let mut buf = [(0i32, 0u32); 16];
    let len = ball_open_particle_layers(cx, cy, t, release, &mut buf);
    let mut out = buf[..len].to_vec();
    out.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    out
}

/// Zero-heap variant collecting active burst particles `(oam_y, index)` into `out[..len]`.
#[inline]
pub fn ball_open_particle_layers(
    cx: i32,
    cy: i32,
    t: u32,
    release: u32,
    out: &mut [(i32, u32); 16],
) -> usize {
    let Some(since) = t.checked_sub(release) else {
        return 0;
    };
    let mut len = 0usize;
    for i in 0..16u32 {
        if i > since {
            break;
        }
        if since - i >= 25 {
            // The radius has reached 50: this sprite is gone.
            continue;
        }
        out[len] = (particle_centre(cx, cy, i, t, release).1 - 4, i);
        len += 1;
    }
    len
}

/// One burst particle's sprite centre at frame `t` (`Sin`/`Cos` of its own
/// direction against the radius its age has reached).
#[inline]
pub(crate) fn particle_centre(cx: i32, cy: i32, i: u32, t: u32, release: u32) -> (i32, i32) {
    let age = t - (release + i);
    // `PokeBallOpenParticleAnimation_Step1` 在精灵建出来的那一帧只把回调换成
    // Step2（`data[1]` 就是 0，不减），Step2 的**头一帧**才 `Sin/Cos(data[0],
    // data[1])` 给半径 0、之后每帧 `data[1] += 2` —— 所以同一个 `age` 上真机
    // 比 `2 * age` 少一格（= 建出来之后头两帧都贴在球口上）。
    let radius = 2 * age.saturating_sub(1) as i32;
    let angle = ((i & 7) << 5) as u8;
    (
        cx + crate::battle::sin_scaled(angle, radius),
        cy + crate::battle::cos_scaled(angle, radius),
    )
}

/// One burst particle by index (the caller has already ordered them).
pub fn draw_ball_open_particle_mixed(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    i: u32,
    t: u32,
    release: u32,
    mix: u8,
) {
    let age = t - (release + i);
    let (px, py) = particle_centre(cx, cy, i, t, release);
    let (frame, mirrored) = kind.particle_at(age);
    draw_particle(fb, px, py, frame, mirrored, mix);
}

/// One burst particle, centred on its sprite's position.
fn draw_particle(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    frame: usize,
    mirrored: bool,
    mix: u8,
) {
    draw_particle_clipped(fb, cx, cy, frame, mirrored, mix, 160);
}

fn draw_particle_clipped(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    frame: usize,
    mirrored: bool,
    mix: u8,
    y_limit: i32,
) {
    use dotzuki_engine::render::Rgba;
    let art = firered_data::battle_balls::particle_frame(frame);
    let (x0, y0) = (cx - 4, cy - 4);
    let y_lim = y_limit.clamp(0, 160);
    let fb_w = fb.width as usize;
    let aligned = fb.width == 240
        && fb.height >= y_lim as u32
        && (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= 240 * y_lim as usize * 4;
    let lut: [u8; 32] = if mix == 0 {
        [0u8; 32]
    } else {
        std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 31, mix))
    };
    let y_min = 0.max(-y0);
    let y_max = 8.min(y_lim - y0);
    let x_min = 0.max(-x0);
    let x_max = 8.min(240 - x0);
    if y_min >= y_max || x_min >= x_max {
        return;
    }
    if aligned {
        let dst_base = fb.data.as_mut_ptr() as *mut u32;
        for y in y_min..y_max {
            let dst_row = unsafe { dst_base.add((y0 + y) as usize * fb_w) };
            for x in x_min..x_max {
                let sx = if mirrored { 7 - x } else { x };
                let i = ((y * 8 + sx) as usize) * 4;
                if art[i + 3] == 0 {
                    continue;
                }
                let out = if mix == 0 {
                    u32::from_le_bytes([art[i], art[i + 1], art[i + 2], 255])
                } else {
                    u32::from_le_bytes([
                        lut[(art[i] >> 3) as usize],
                        lut[(art[i + 1] >> 3) as usize],
                        lut[(art[i + 2] >> 3) as usize],
                        255,
                    ])
                };
                unsafe {
                    *dst_row.add((x0 + x) as usize) = out;
                }
            }
        }
        return;
    }
    for y in y_min..y_max {
        for x in x_min..x_max {
            let sx = if mirrored { 7 - x } else { x };
            let i = ((y * 8 + sx) as usize) * 4;
            if art[i + 3] == 0 {
                continue;
            }
            let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
            fb.set_pixel(
                (x0 + x) as u32,
                (y0 + y) as u32,
                crate::fade::blend_rgb(c, crate::fade::FadeColor::White, mix),
            );
        }
    }
}

/// Draw one frame of a ball's sheet centred at (cx, cy): 0 the closed ball,
/// 1 the sheet's opening frame, 2 the lid-off shell the ROM loads over the
/// sheet's third frame (`SpriteCB_ReleaseMonFromBall`'s sBallAnimSeq1).
pub fn draw_ball_frame(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    frame: usize,
) {
    draw_ball_frame_mixed(fb, cx, cy, kind, frame, 0)
}

/// The same, mixed `mix` sixteenths of the way toward white — the intro's
/// NidoranF release runs under `LaunchBallFadeMonTask`'s all-palettes white
/// fade (`BeginNormalPaletteFade(selectedPalettes, 0, 0, 16, RGB_WHITE)`), and
/// the ball is one of the OBJ sprites that fade owns (M910).
pub fn draw_ball_frame_mixed(
    fb: &mut dotzuki_engine::render::FrameBuffer,
    cx: i32,
    cy: i32,
    kind: BallKind,
    frame: usize,
    mix: u8,
) {
    use dotzuki_engine::render::Rgba;
    let art = firered_data::battle_balls::frame(kind.art_name(), frame);
    let w = firered_data::battle_balls::FRAME_W as i32;
    let h = firered_data::battle_balls::FRAME_H as i32;
    // The sprite's centre is the canvas centre (sCenterToCornerVecTable: the
    // 16x16 sheet is drawn centred on the sprite's x/y).
    let x0 = cx - w / 2;
    let y0 = cy - h / 2;
    if mix == 0 && fb.height == 160 {
        crate::battle::blit_rgba(fb, art, w, h, x0, y0);
        return;
    }
    let lut: [u8; 32] = if mix == 0 {
        [0u8; 32]
    } else {
        std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 31, mix))
    };
    let fb_w = fb.width as usize;
    let aligned = fb.width == 240
        && fb.height >= 160
        && (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= 240 * 160 * 4;
    let y_min = 0.max(-y0);
    let y_max = h.min(160 - y0);
    let x_min = 0.max(-x0);
    let x_max = w.min(240 - x0);
    if y_min >= y_max || x_min >= x_max {
        return;
    }
    if aligned {
        let dst_base = fb.data.as_mut_ptr() as *mut u32;
        for y in y_min..y_max {
            let dst_row = unsafe { dst_base.add((y0 + y) as usize * fb_w) };
            for x in x_min..x_max {
                let i = ((y * w + x) as usize) * 4;
                if art[i + 3] == 0 {
                    continue;
                }
                unsafe {
                    *dst_row.add((x0 + x) as usize) = u32::from_le_bytes([
                        lut[(art[i] >> 3) as usize],
                        lut[(art[i + 1] >> 3) as usize],
                        lut[(art[i + 2] >> 3) as usize],
                        255,
                    ]);
                }
            }
        }
        return;
    }
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) as usize) * 4;
            if art[i + 3] == 0 {
                continue;
            }
            let (dx, dy) = (x0 + x, y0 + y);
            if (0..240).contains(&dx) && (0..160).contains(&dy) {
                let c = Rgba::new(art[i], art[i + 1], art[i + 2], 255);
                fb.set_pixel(
                    dx as u32,
                    dy as u32,
                    crate::fade::blend_rgb(c, crate::fade::FadeColor::White, mix),
                );
            }
        }
    }
}
