use super::*;
use crate::double_battle::DoubleBattler;
use firered_data::IconDb;
use std::borrow::Cow;

impl DoubleBattler {
    pub(in super::super) fn front_picture<'a>(
        &'a self,
        icons: &'a IconDb,
        form: Form,
    ) -> Option<Cow<'a, [u8]>> {
        if let Some(picture)=&self.transform_picture {
            let (snapshot, form)=picture.visible(form);
            return snapshot.pixels(form,false).map(|p|Cow::Borrowed(p.as_ref()));
        }
        if icons.graphics_source(&self.mon.species) == "CASTFORM"
            && icons.battle_override(&self.mon.species, false).is_none()
        {
            return Some(Cow::Borrowed(castform::pixels(form, false, self.mon.shiny)));
        }
        icons.front_for(&self.mon.species, self.picture_personality())
    }
    pub(in super::super) fn back_picture<'a>(
        &'a self,
        icons: &'a IconDb,
        form: Form,
    ) -> Option<&'a [u8]> {
        if let Some(picture)=&self.transform_picture {
            let (snapshot, form)=picture.visible(form);
            return snapshot.pixels(form,true).map(|p|p.as_ref());
        }
        if icons.graphics_source(&self.mon.species) == "CASTFORM"
            && icons.battle_override(&self.mon.species, true).is_none()
        {
            return Some(castform::pixels(form, true, self.mon.shiny));
        }
        icons.back_for(&self.mon.species, self.picture_personality())
    }
}

impl DoubleBattle {
    pub(in super::super) fn castform_picture_form(&self, id: usize, b: &DoubleBattler) -> Form {
        if let Some(page) = self.live_strike.as_ref().filter(|p| p.position == 0) {
            if let Some(effect) = page.weather_effect.as_ref() {
                if let Some(change) = effect.change.filter(|c| c.actor == id) {
                    if effect.phase == flow::Phase::FormAnimation
                        && !page
                            .anim
                            .as_ref()
                            .and_then(MoveAnim::drawn_castform)
                            .is_some_and(|s| s.applied)
                    {
                        return change.previous;
                    }
                }
            }
        }
        b.castform_form
    }

    pub(in super::super) fn picture_origin(
        &self,
        side: Side,
        slot: usize,
        b: &DoubleBattler,
    ) -> (i32, i32) {
        if let Some(picture)=&b.transform_picture {
            let (snapshot,form)=picture.visible(self.castform_picture_form(battler_index(side,slot),b));
            let center=match (side,slot) {(Side::Player,0)=>(32,80),(Side::Player,_)=>(90,88),(Side::Enemy,0)=>(200,40),_=>(152,32)};
            return snapshot.origin(center,form,side==Side::Player);
        }
        let icons = self
            .studio_icons
            .as_deref()
            .unwrap_or_else(|| IconDb::shared());
        let species = icons.graphics_source(&b.mon.species);
        if species != "CASTFORM" {
            return if side == Side::Player {
                firered_data::battle_bg::player_pic_origin_doubles(species, slot == 1)
            } else {
                firered_data::battle_bg::enemy_pic_origin_doubles(species, slot == 1)
            };
        }
        let form = self.castform_picture_form(battler_index(side, slot), b);
        let (x, y) = match (side, slot) {
            (Side::Player, 0) => (32, 80),
            (Side::Player, _) => (90, 88),
            (Side::Enemy, 0) => (200, 40),
            _ => (152, 32),
        };
        (
            x - 32,
            y - 32
                + if side == Side::Player {
                    1
                } else {
                    form.front_y() - form.elevation()
                },
        )
    }
}
