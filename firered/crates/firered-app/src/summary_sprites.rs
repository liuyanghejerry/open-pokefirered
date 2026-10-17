//! Original SUMMARY portrait callbacks and species/ball selectors.
//! The owner calls `tick` once at AnimateSprites, including while hidden.
use firered_data::Mon;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PortraitPose {
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Callback { Still, Mon, Egg }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortraitClock {
    callback: Callback,
    pub vigor: u8,
    pub init_delay: u8,
    pub anim_frame: u8,
    pub bounces: u8,
    pose: PortraitPose,
}

impl PortraitClock {
    pub fn for_mon(mon: &Mon) -> Self {
        let friendship = if mon.summary_is_egg() {
            mon.egg_steps.min(u16::from(u8::MAX)) as u8
        } else { mon.friendship };
        Self::new(mon.summary_is_egg(), friendship,
            crate::battle::summary_ailment(mon), mon.hp, mon.max_hp)
    }

    /// PokeSum_SetMonPicSpriteCallback; freshly allocated bounce state is zero.
    pub fn new(is_egg: bool, friendship: u8, ailment: u8, hp: u16, max_hp: u16) -> Self {
        let mut state = Self { callback: Callback::Still, vigor: 0,
            init_delay: 0, anim_frame: 0, bounces: 0, pose: PortraitPose::default() };
        if is_egg {
            state.callback = Callback::Egg;
            state.vigor = if friendship <= 5 { 2 } else if friendship <= 10 { 1 } else { 0 };
        } else if ailment == 0 || ailment == 6 {
            state.callback = Callback::Mon;
            state.vigor = if hp == max_hp { 3 }
                else if u32::from(hp) * 5 >= u32::from(max_hp) * 4 { 2 }
                else if u32::from(hp) * 5 >= u32::from(max_hp) * 3 { 1 }
                else { 0 };
        }
        state
    }

    pub fn pose(self) -> PortraitPose { self.pose }

    pub fn tick(&mut self) {
        if self.bounces >= 2 || self.callback == Callback::Still { return; }
        let delay = match self.callback {
            Callback::Mon => 2,
            Callback::Egg => match self.vigor { 2 => 60, 1 => 90, _ => 120 },
            Callback::Still => unreachable!(),
        };
        let old_delay = self.init_delay;
        self.init_delay = self.init_delay.wrapping_add(1);
        if old_delay < delay { return; }
        let deltas: &[i16] = match self.callback {
            Callback::Mon => match self.vigor {
                0 => &[-1, 0, 1], 1 => &[-2, -1, 0, 1, 2],
                2 => &[-3, -2, -1, 0, 1, 2, 3], _ => &[-5, -3, -1, 0, 1, 3, 5],
            },
            Callback::Egg => match self.vigor {
                2 => &[2, 1, 1, 0, -1, -1, -2, 0, -2, -1, -1, 0, 1, 1, 2],
                1 => &[2, 1, 0, -1, -2, 0, -2, -1, 0, 1, 2],
                _ => &[1, 1, 0, -1, -1, 0, -1, -1, 0, 1, 1],
            },
            Callback::Still => unreachable!(),
        };
        if self.callback == Callback::Mon { self.pose.y += deltas[usize::from(self.anim_frame)]; }
        else { self.pose.x += deltas[usize::from(self.anim_frame)]; }
        self.anim_frame += 1;
        if usize::from(self.anim_frame) >= deltas.len() {
            self.anim_frame = 0;
            self.bounces += 1;
            if self.callback == Callback::Egg { self.init_delay = 0; }
        }
        if self.callback == Callback::Mon { self.init_delay = 0; }
    }
}

/// IsMonSpriteNotFlipped -> gSpeciesInfo[].noFlip. These are all eighteen
/// TRUE entries from the original species table; ordinary and EGG are FALSE.
pub fn no_flip(species: &str) -> bool {
    matches!(species, "POLIWAG" | "POLIWHIRL" | "POLIWRATH" | "KINGLER" |
        "ELECTABUZZ" | "CROCONAW" | "IGGLYBUFF" | "POLITOED" | "UNOWN" |
        "SNEASEL" | "TEDDIURSA" | "ELEKID" | "SPINDA" | "ROSELIA" |
        "ABSOL" | "SEVIPER" | "ZANGOOSE" | "DEOXYS")
}

/// Original ItemIdToBallId's complete twelve-item mapping and default.
pub fn ball_art(pokeball: u8, is_egg: bool) -> &'static str {
    if is_egg { return "poke"; }
    match pokeball {
        1 => "master", 2 => "ultra", 3 => "great", 5 => "safari",
        6 => "net", 7 => "dive", 8 => "nest", 9 => "repeat", 10 => "timer",
        11 => "luxury", 12 => "premier", _ => "poke",
    }
}

#[cfg(test)]
#[path = "summary_sprite_tests.rs"]
mod tests;
