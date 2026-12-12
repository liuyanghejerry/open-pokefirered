use dotzuki_engine::render::Rgba;

/// Metal Claw and Curse scroll BG1 across the attacker's OBJ window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MetallicShine {
    pub actor: usize,
    pub higher_partner: Option<usize>,
    pub restore: bool,
    pub falling: bool,
    pub age: u8,
    pub origin: (i32, i32),
}

impl MetallicShine {
    pub fn color(self, x: i32, y: i32) -> Option<Rgba> {
        if self.falling {
            // Curse uses two rows of eight identical solid/transparent
            // tiles. Only the eight white scanlines below are nonempty.
            let line = y + self.origin.1 - 4 * i32::from(self.age % 16);
            return ((0..64).contains(&(x + self.origin.0)) && matches!(line, 3 | 5..=10 | 12))
                .then_some(Rgba::rgb(255, 255, 255));
        }
        let scroll = 4 * i32::from(self.age % 32);
        firered_data::battle_bg::metal_shine_color(
            x + self.origin.0 - scroll, y + self.origin.1).map(palette_color)
    }
}

fn palette_color(color: u16) -> Rgba {
    let channel = |shift: u32| {
        let c = ((color >> shift) & 31) as u8;
        (c << 3) | (c >> 2)
    };
    Rgba::rgb(channel(0), channel(5), channel(10))
}

/// UpdateMonScrollingBgMask scrolls BG1 by 0x1A0/256 pixels per task callback.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CureBubbles {
    pub actor: usize,
    pub party: bool,
    pub partner: Option<usize>,
    pub age: u8,
}

impl CureBubbles {
    pub fn reset_color(self, x: i32, y: i32) -> Option<Rgba> {
        let scroll = i32::from(self.age) * 0x1a0 >> 8;
        firered_data::battle_bg::cure_bubbles_reset_color(x, y + scroll).map(palette_color)
    }

    pub fn alpha(self) -> u8 {
        match self.age {
            0..=30 => self.age / 3,
            31..=60 => 10,
            // The late fade writes reach BLDALPHA before the scroll
            // registers in the VBlank sampled by the BPRE capture.
            age => 10 - (age - 60 + u8::from(age >= 77 && (!self.party || age < 86))) / 3,
        }
    }

    pub fn color(self, x: i32, y: i32) -> Option<Rgba> {
        let scroll = i32::from(self.age) * 0x1a0 >> 8;
        firered_data::battle_bg::cure_bubbles_color(x, y + scroll).map(palette_color)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum PictureWindow {
    Stats(super::StatChangeMask),
    Metal(MetallicShine),
    Cure(CureBubbles),
}

impl PictureWindow {
    pub fn actor(self) -> usize {
        match self { Self::Stats(m) => m.actor, Self::Metal(m) => m.actor, Self::Cure(m) => m.actor }
    }

    pub fn higher_partner(self) -> Option<usize> {
        match self { Self::Stats(m) => m.higher_partner, Self::Metal(m) => m.higher_partner, Self::Cure(_) => None }
    }

    pub fn masked_partner(self) -> Option<usize> {
        match self { Self::Cure(m) => m.partner, _ => None }
    }
}
