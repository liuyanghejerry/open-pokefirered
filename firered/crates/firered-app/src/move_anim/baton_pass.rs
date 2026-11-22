//! AnimBatonPassPokeball (battle_anim_effects_3.c). Its first callback runs
//! on creation; case 1 deliberately falls through into case 2.

#[derive(Clone, Debug)]
pub(super) struct Ball {
    phase: u8,
    x_scale: i16,
    y_scale: i16,
    count: u16,
    y: i16,
    pub(super) y2: i16,
}

#[cfg(test)]
mod tests {
    use crate::move_anim::{MoveAnim, MoveAnimsDb, SpriteMachine};

    #[test]
    fn baton_pass_ball_matches_unchanged_c_callback_in_all_four_positions() {
        let rows: Vec<Vec<i32>> = include_str!("../../tests/fixtures/baton_pass/trace.csv")
            .lines()
            .map(|line| line.split(',').map(|s| s.parse().unwrap()).collect())
            .collect();
        let db: MoveAnimsDb = serde_json::from_str(r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[["createsprite","gBatonPassPokeballSpriteTemplate",0,2],["end"]]}}"#).unwrap();
        for id in 0..4 {
            let expected: Vec<_> = rows.iter().filter(|r| r[0] == id as i32).collect();
            let mut a = MoveAnim::new(&db, "TEST", id & 1 == 0, id & 1 == 0, 0).unwrap();
            a.bind_double_participants(id, id, std::array::from_fn(|_| "STARMIE".into()));
            a.battlers[id].y =
                expected[0][1] - a.picture_y_delta(id, true) - if id & 1 == 0 { 8 } else { 0 };
            let mut rng = firered_data::EncounterRng::from_native_state(0);
            for row in expected {
                a.native_main_callback_shared(&mut rng);
                assert_eq!(a.sprites.len(), row[12] as usize, "{row:?}");
                if let Some(sprite) = a.sprites.first() {
                    let SpriteMachine::BatonPass(ball) = &sprite.machine else {
                        panic!("native callback")
                    };
                    assert!(!sprite.default_lifetime);
                    assert_eq!(
                        [
                            i32::from(ball.phase),
                            i32::from(ball.x_scale),
                            i32::from(ball.y_scale),
                            i32::from(ball.count),
                            i32::from(ball.y2)
                        ],
                        row[3..8],
                        "{row:?}"
                    );
                }
                assert_eq!(a.picture_alpha[id] == 0, row[8] != 0, "{row:?}");
                assert_eq!(a.picture_matrix[id].is_some(), row[9] != 0, "{row:?}");
                if let Some((x, _, _, y)) = a.picture_matrix[id] {
                    assert_eq!((x, y), (row[10], row[11]), "{row:?}");
                }
                for partner in 0..4 {
                    if partner != id {
                        assert_eq!(a.picture_alpha[partner], 16);
                        assert_eq!(a.picture_matrix[partner], None);
                    }
                }
                a.native_main_cb2_shared(&mut rng);
            }
            assert_eq!(a.rng_calls, 0);
        }
    }

    #[test]
    fn imported_baton_pass_script_has_no_fallback_visual_lifetimes() {
        let mut a = MoveAnim::new(MoveAnimsDb::shared(), "BATON_PASS", true, true, 0).unwrap();
        for _ in 0..500 {
            if a.is_done() {
                break;
            }
            a.tick();
        }
        assert!(a.is_done());
        assert!(a
            .spawn_log
            .iter()
            .any(|s| s.name == "gBatonPassPokeballSpriteTemplate"));
        assert!(a.spawn_log.iter().all(|s| !s.default_lifetime));
        assert_eq!(a.drawn_picture_alpha[0], 0);
    }
}

impl Ball {
    pub(super) fn new(y: i16) -> Self {
        Self {
            phase: 1,
            x_scale: 256,
            y_scale: 256,
            count: 0,
            y,
            y2: 0,
        }
    }

    pub(super) fn step(&mut self, matrix: &mut Option<(i32, i32, i32, i32)>, alpha: &mut u8) -> bool {
        if self.phase == 3 {
            self.y2 = self.y2.wrapping_sub(6);
            return i32::from(self.y) + i32::from(self.y2) >= -32;
        }
        if self.phase == 1 {
            self.x_scale = self.x_scale.wrapping_add(96);
            self.y_scale = self.y_scale.wrapping_sub(26);
            self.count += 1;
            if self.count == 5 {
                self.phase = 2;
            }
        }
        self.x_scale = self.x_scale.wrapping_add(96);
        self.y_scale = self.y_scale.wrapping_add(48);
        *matrix = Some((i32::from(self.x_scale), 0, 0, i32::from(self.y_scale)));
        self.count += 1;
        if self.count == 9 {
            self.count = 0;
            *alpha = 0;
            *matrix = None;
            self.phase = 3;
        }
        true
    }
}
