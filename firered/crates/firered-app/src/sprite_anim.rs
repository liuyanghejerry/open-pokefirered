//! The ROM's sprite-animation engine, minus the OAM: a faithful step of
//! `BeginAnim`/`ContinueAnim` (src/sprite.c:905-1060) over an
//! [`AnimCmd`](firered_data::sprite_anims::AnimCmd) table. `AnimateSprites`
//! calls it once per frame per sprite, so a consumer keeps one `SpriteAnim`
//! per animated piece and reads [`SpriteAnim::image`] each frame.

use firered_data::sprite_anims::AnimCmd;

/// `struct Sprite`'s animation fields: `animCmdIndex`, `animDelayCounter`,
/// `animBeginning` (inverted here), `animEnded`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpriteAnim {
    cmd_index: i16,
    delay: u8,
    begun: bool,
    ended: bool,
}

impl SpriteAnim {
    /// A sprite as `CreateSprite` leaves it: `animBeginning = TRUE`, so the
    /// next tick runs `BeginAnim`.
    pub const fn new() -> Self {
        Self { cmd_index: 0, delay: 0, begun: false, ended: false }
    }

    /// One `AnimateSprites` tick.
    pub fn tick(&mut self, cmds: &[AnimCmd]) {
        if !self.begun {
            self.begin(cmds);
        } else if self.delay != 0 {
            self.delay -= 1;
        } else {
            self.cmd_index += 1;
            self.enter(cmds);
        }
    }

    /// `BeginAnim`: enter at command 0 with *its* duration. The ROM reads the
    /// command's `frame.imageValue` first and, when it is `-1` (anything but a
    /// frame), leaves `animBeginning` set so the next tick tries again.
    fn begin(&mut self, cmds: &[AnimCmd]) {
        self.cmd_index = 0;
        self.ended = false;
        if let Some(AnimCmd::Frame { duration, .. }) = cmds.first() {
            self.delay = duration.saturating_sub(1);
            self.begun = true;
        }
    }

    /// Apply the command `cmd_index` now points at, the way the ROM's
    /// per-command functions do: a frame loads its duration (`duration - 1`,
    /// as in the C), `END` steps back onto the frame that was showing and
    /// stops, and `JUMP` re-points the index and applies the target — all in
    /// the same call (`AnimCmd_jump`, src/sprite.c:996).
    fn enter(&mut self, cmds: &[AnimCmd]) {
        for _ in 0..64 {
            match cmds.get(self.cmd_index.max(0) as usize) {
                Some(AnimCmd::Frame { duration, .. }) => {
                    self.delay = duration.saturating_sub(1);
                    return;
                }
                Some(AnimCmd::Jump { target }) => {
                    self.cmd_index = *target;
                }
                Some(AnimCmd::End) => {
                    self.cmd_index -= 1;
                    self.ended = true;
                    return;
                }
                None => return,
            }
        }
    }

    /// The tile offset of the frame showing now — the ROM's `oam.tileNum`
    /// minus the sheet's start, which is what a `Frame`'s `imageValue` is.
    pub fn image(&self, cmds: &[AnimCmd]) -> Option<i16> {
        match cmds.get(self.cmd_index.max(0) as usize) {
            Some(AnimCmd::Frame { image, .. }) => Some(*image),
            _ => None,
        }
    }

    /// `animCmdIndex` — the command showing. `SpriteCB_Pikachu`
    /// (src/oak_speech.c:1899) copies the body's into the ears' and eyes'
    /// `y2`, and that lands in the OAM as whole pixels (src/sprite.c:346).
    pub fn cmd_index(&self) -> i16 {
        self.cmd_index
    }

    /// Native StartSpriteAnim leaves cmd/delay until BeginAnim runs.
    pub(crate) fn native_start(&mut self) {
        self.begun = false;
        self.ended = false;
    }
    pub(crate) fn native_beginning(&self) -> bool { !self.begun }
    /// BeginAnim ignores pause; ContinueAnim and its Decrement helper both
    /// preserve the current frame when animPaused is set.
    pub(crate) fn native_tick(&mut self, cmds: &[AnimCmd], paused: bool) {
        if !self.begun || !paused { self.tick(cmds); }
    }
    pub(crate) fn native_delay(&self) -> u8 { self.delay }

    /// `animEnded`: the table reached `ANIMCMD_END` and holds its last frame.
    pub fn ended(&self) -> bool {
        self.ended
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::sprite_anims::{PIKACHU_BODY_ANIM, PIKACHU_EARS_ANIM, PIKACHU_EYES_ANIM};

    /// Run `ticks` frames and report the image showing on each.
    fn run(anim: &[AnimCmd], ticks: usize) -> Vec<Option<i16>> {
        let mut s = SpriteAnim::new();
        (0..ticks)
            .map(|_| {
                s.tick(anim);
                s.image(anim)
            })
            .collect()
    }

    #[test]
    fn a_frame_holds_for_its_own_duration() {
        // BeginAnim on tick 1, `duration - 1` counter: the frame is up for
        // exactly `duration` ticks, then the next command takes over.
        let anim = [AnimCmd::frame(0, 3), AnimCmd::frame(8, 2), AnimCmd::jump(0)];
        let seen = run(&anim, 12);
        assert_eq!(
            seen,
            vec![
                Some(0),
                Some(0),
                Some(0),
                Some(8),
                Some(8),
                // JUMP lands on command 0 and applies its frame in the same
                // tick (src/sprite.c:1003) — no extra tick lost to the jump.
                Some(0),
                Some(0),
                Some(0),
                Some(8),
                Some(8),
                Some(0),
                Some(0),
            ]
        );
    }

    #[test]
    fn the_pikachu_body_bobs_once_a_second() {
        let seen = run(PIKACHU_BODY_ANIM, 90);
        assert!(seen[..30].iter().all(|&i| i == Some(0)));
        assert!(seen[30..60].iter().all(|&i| i == Some(16)));
        assert!(seen[60..90].iter().all(|&i| i == Some(0)));
    }

    /// The `imageValue`s showing on ticks 1..=`ticks`, as run indices.
    fn images(anim: &[AnimCmd], ticks: usize) -> Vec<i16> {
        run(anim, ticks).into_iter().flatten().collect()
    }

    #[test]
    fn the_pikachu_ears_flick_twice_a_cycle() {
        let seen = images(PIKACHU_EARS_ANIM, 612);
        // src/oak_speech.c:486 — six 60-tick holds, then two 8/0/8 groups of
        // 12-tick commands, 216 ticks apart, and 180 ticks of stillness
        // between the groups.
        let flicks: Vec<usize> = (0..612).filter(|&t| seen[t] == 8).collect();
        assert_eq!(
            flicks,
            (360..372).chain(384..396).chain(576..588).chain(600..612).collect::<Vec<_>>()
        );
        // The 15th command is the jump: the body's last flick ends on tick
        // 612, and tick 613 is command 0 of the next cycle.
        let mut s = SpriteAnim::new();
        for _ in 0..612 {
            s.tick(PIKACHU_EARS_ANIM);
        }
        assert_eq!(s.cmd_index(), 14);
        s.tick(PIKACHU_EARS_ANIM);
        assert_eq!(s.cmd_index(), 0);
        assert_eq!(s.image(PIKACHU_EARS_ANIM), Some(0));
    }

    #[test]
    fn the_pikachu_eyes_blink_twice_a_cycle() {
        let seen = images(PIKACHU_EYES_ANIM, 528);
        // src/oak_speech.c:506 — five 60-tick holds, then 8/0/8 blinks at 300
        // and 504, with 180 ticks of stillness between them.
        let blinks: Vec<usize> = (0..528).filter(|&t| seen[t] == 2).collect();
        assert_eq!(
            blinks,
            (300..308).chain(316..324).chain(504..512).chain(520..528).collect::<Vec<_>>()
        );
        assert_eq!(seen[324..504].iter().all(|&i| i == 0), true);
    }

    #[test]
    fn the_ears_ride_the_body_s_step() {
        // `SpriteCB_Pikachu` copies the body's `animCmdIndex` into `y2`, so
        // the ears/eyes are one pixel lower while the body is on frame 16.
        let mut body = SpriteAnim::new();
        let mut ears = SpriteAnim::new();
        for _ in 0..30 {
            body.tick(PIKACHU_BODY_ANIM);
            ears.tick(PIKACHU_EARS_ANIM);
        }
        assert_eq!(body.cmd_index(), 0);
        body.tick(PIKACHU_BODY_ANIM);
        assert_eq!(body.cmd_index(), 1);
        assert_eq!(body.image(PIKACHU_BODY_ANIM), Some(16));
        assert_eq!(ears.cmd_index(), 0);
    }

    #[test]
    fn an_ended_animation_holds_its_last_frame() {
        let anim = [AnimCmd::frame(0, 2), AnimCmd::frame(4, 2), AnimCmd::End];
        let mut s = SpriteAnim::new();
        for _ in 0..10 {
            s.tick(&anim);
        }
        assert!(s.ended());
        assert_eq!(s.image(&anim), Some(4));
    }
}
