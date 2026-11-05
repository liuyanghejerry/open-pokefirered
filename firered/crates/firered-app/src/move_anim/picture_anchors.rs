//! GetBattlerYDelta/GetBattlerElevation read the graphics form, not the
//! battle type. A Transform/Forecast task changes that form at its gfx callback.
use super::MoveAnim;
use firered_data::castform::Form;

impl MoveAnim<'_> {
    pub(crate) fn bind_picture_forms(&mut self, forms: [Form; 4]) {
        self.picture_forms = forms;
    }

    pub(super) fn picture_form(&self, id: usize) -> Form {
        self.form_change
            .filter(|s| s.actor == id && s.applied)
            .map_or(self.picture_forms[id], |s| {
                [Form::Normal, Form::Sun, Form::Rain, Form::Hail][usize::from(s.form).min(3)]
            })
    }

    pub(super) fn picture_y_delta(&self, id: usize, elevation: bool) -> i32 {
        let species = self.species_at(id);
        if species.is_empty() {
            return 0;
        }
        if species == "CASTFORM" {
            if id & 1 == 0 {
                return 0;
            }
            let form = self.picture_form(id);
            return form.front_y() - if elevation { form.elevation() } else { 0 };
        }
        let (coords, height) = firered_data::battle_bg::mon_coords(species);
        if id & 1 == 0 {
            coords.back_y as i32
        } else {
            coords.front_y as i32 - if elevation { height as i32 } else { 0 }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    #[test]
    fn castform_particle_anchors_follow_native_forms_in_all_four_positions() {
        for form in [Form::Normal, Form::Sun, Form::Rain, Form::Hail] {
            for id in 0..4 {
                let mut a =
                    MoveAnim::new(MoveAnimsDb::shared(), "SWIFT", id & 1 == 0, id & 1 == 0, 0)
                        .unwrap();
                a.bind_double_participants(id, id, std::array::from_fn(|_| "CASTFORM".into()));
                a.bind_picture_forms([form; 4]);
                let (delta, size) = match form {
                    Form::Normal => (4, (32, 32)),
                    Form::Sun => (-5, (48, 48)),
                    Form::Rain => (-4, (32, 48)),
                    Form::Hail => (-5, (64, 48)),
                };
                assert_eq!(a.pic_offset_y_side(0), [88, 40 + delta, 96, 32 + delta][id]);
                if id & 1 != 0 {
                    assert_eq!(a.mon_pic_size_side(0), size);
                } else {
                    let coords = firered_data::battle_bg::mon_coords("CASTFORM").0;
                    assert_eq!(
                        a.mon_pic_size_side(0),
                        (coords.back_w as i32, coords.back_h as i32)
                    );
                }
            }
        }
    }
}
