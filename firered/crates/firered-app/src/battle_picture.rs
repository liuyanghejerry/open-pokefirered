//! Graphics identities are separate from BattlePokemon's copied data.
//! Transform loads the user's shiny palette, the target's shape/personality,
//! then permanently blends that palette toward white by 6/16.
use firered_data::{
    castform::{self, Form},
    IconDb,
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    pub species: String,
    pub personality: u32,
    pub form: Form,
    graphics_species: String,
    pictures: [[Option<Arc<[u8]>>; 2]; 4],
}

impl Snapshot {
    pub fn new(
        icons: &IconDb,
        species: &str,
        personality: u32,
        shiny: bool,
        form: Form,
        white: bool,
    ) -> Self {
        let graphics = icons.graphics_source(species);
        let mut pictures: [[Option<Arc<[u8]>>; 2]; 4] = std::array::from_fn(|_| [None, None]);
        for (bank, variant) in [Form::Normal, Form::Sun, Form::Rain, Form::Hail]
            .into_iter()
            .enumerate()
        {
            for back in [false, true] {
                let castform =
                    graphics == "CASTFORM" && icons.battle_override(species, back).is_none();
                if !castform && bank != 0 {
                    pictures[bank][usize::from(back)] = pictures[0][usize::from(back)].clone();
                    continue;
                }
                let source = if castform {
                    Some(castform::pixels(variant, back, shiny).to_vec())
                } else if back {
                    icons.back_for(species, personality).map(<[u8]>::to_vec)
                } else {
                    icons
                        .front_for(species, personality)
                        .map(|p| p.into_owned())
                };
                if let Some(mut pixels) = source {
                    if shiny && !castform {
                        if let Some(tinted) = firered_data::battle_bg::tint_shiny(species, &pixels)
                        {
                            pixels = tinted;
                        }
                    }
                    if white {
                        whiten(&mut pixels);
                    }
                    pictures[bank][usize::from(back)] = Some(pixels.into());
                }
            }
        }
        Self {
            species: species.into(),
            personality,
            form,
            graphics_species: graphics.into(),
            pictures,
        }
    }

    pub fn pixels(&self, form: Form, back: bool) -> Option<&Arc<[u8]>> {
        self.pictures[form as usize][usize::from(back)].as_ref()
    }

    pub fn origin(&self, center: (i32, i32), form: Form, back: bool) -> (i32, i32) {
        let (c, elevation) = firered_data::battle_bg::mon_coords(&self.graphics_species);
        let y = if self.graphics_species == "CASTFORM" {
            if back {
                0
            } else {
                form.front_y() - form.elevation()
            }
        } else if back {
            i32::from(c.back_y)
        } else {
            i32::from(c.front_y) - i32::from(elevation)
        };
        (center.0 - 32, center.1 - 32 + y + i32::from(back))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Transform {
    pub before: Snapshot,
    pub after: Snapshot,
    pub applied: bool,
    pub published: bool,
}

impl Transform {
    pub fn new(before: Snapshot, after: Snapshot, immediate: bool) -> Self {
        Self {
            before,
            after,
            applied: immediate,
            published: immediate,
        }
    }
    pub fn visible(&self, form: Form) -> (&Snapshot, Form) {
        if self.published {
            (&self.after, form)
        } else {
            (&self.before, self.before.form)
        }
    }
    pub fn publish(&mut self) {
        self.published = self.applied;
    }
}

fn whiten(pixels: &mut [u8]) {
    for p in pixels.chunks_exact_mut(4).filter(|p| p[3] != 0) {
        for c in &mut p[..3] {
            let five = i32::from(*c >> 3);
            let value = (five + ((31 - five) * 6 >> 4)) as u8;
            *c = (value << 3) | (value >> 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_palette_uses_original_five_bit_blend_and_keeps_alpha() {
        let mut pixels = vec![0, 82, 255, 255, 3, 5, 7, 0];
        whiten(&mut pixels);
        assert_eq!(pixels, [90, 140, 255, 255, 3, 5, 7, 0]);
    }
}
