use super::super::Battle;
use super::flow::Phase;
use crate::move_anim::MoveAnim;
use firered_data::{
    castform::{self, Form},
    IconDb,
};

impl Battle {
    pub(in super::super) fn single_picture_form(&self, id: usize) -> Form {
        if let Some(effect) = &self.weather_forms.active {
            if let Some(change) = effect.change.filter(|c| c.actor == id) {
                if effect.phase == Phase::FormAnimation
                    && self
                        .move_anim
                        .as_deref()
                        .and_then(MoveAnim::drawn_castform)
                        .is_some_and(|s| !s.applied)
                {
                    return change.previous;
                }
            }
        }
        self.weather_forms.forms[id]
    }

    /// Castform's palettes are form-specific, including shiny variants. The
    /// ordinary tint cache must not recolor this already-resolved picture.
    pub(in super::super) fn single_castform_art(
        &self,
        icons: &IconDb,
        player: bool,
    ) -> Option<&'static [u8]> {
        let mon = if player { &self.player } else { &self.enemy };
        (icons.graphics_source(&mon.species) == "CASTFORM"
            && icons.battle_override(&mon.species, player).is_none())
        .then(|| {
            castform::pixels(
                self.single_picture_form(usize::from(!player)),
                player,
                mon.shiny,
            )
        })
    }

    pub(in super::super) fn single_picture_origin(
        &self,
        icons: &IconDb,
        player: bool,
    ) -> (i32, i32) {
        if !player && self.ghost_art_visible() {
            // GetGhostSpriteDefault_Y ignores the concealed species' offset
            // and elevation, including after the opening hands off to Menu.
            return (144, 8);
        }
        if let Some(origin) = self.single_transform_origin(player) {return origin;}
        let mon = if player { &self.player } else { &self.enemy };
        let species = icons.graphics_source(&mon.species);
        if species == "CASTFORM" {
            if player {
                // sCastformBackSpriteYCoords is zero for all four forms;
                // gMonBackPicCoords[CASTFORM].y_offset (13) is not used.
                (40, 49)
            } else {
                let form = self.single_picture_form(1);
                (144, 8 + form.front_y() - form.elevation())
            }
        } else if player {
            firered_data::battle_bg::player_pic_origin(species)
        } else {
            firered_data::battle_bg::enemy_pic_origin(species)
        }
    }
}
