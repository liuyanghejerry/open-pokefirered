//! Trainer-block branch of battle_anim_special.c's ordinary ball controller.
//! Sprite callbacks run in AnimateSprites; its visual task polls data0 later
//! in RunTasks. The controller's gDoingBattleAnim flag drops BEFORE either
//! the sprite or the visual task is destroyed.

use crate::ball_anim::BallKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Callback {
    Init,
    Arc,
    Block,
    Block2,
    SignalEnd,
}
impl Callback {
    fn name(self) -> &'static str {
        match self {
            Self::Init => "SpriteCB_ThrowBall_Init",
            Self::Arc => "SpriteCB_ThrowBall_ArcFlight",
            Self::Block => "TrainerBallBlock",
            Self::Block2 => "TrainerBallBlock2",
            Self::SignalEnd => "BattleAnimObj_SignalEnd",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Sprite {
    pub x: i16,
    pub y: i16,
    pub x2: i16,
    pub y2: i16,
    pub data: [i16; 8],
    pub callback: Callback,
    pub in_use: bool,
}
impl Sprite {
    pub fn new(target: [u8; 2]) -> Self {
        // AnimTask_ThrowBall, not ThrowBallSpecial / the tutorial back pose.
        let mut data = [0; 8];
        data[0] = 34;
        data[1] = i16::from(target[0]);
        data[2] = i16::from(target[1]) - 16;
        Self {
            x: 32,
            y: 80,
            x2: 0,
            y2: 0,
            data,
            callback: Callback::Init,
            in_use: true,
        }
    }
    pub fn init_linear(&mut self) {
        let dx = i32::from(self.data[2]) - i32::from(self.data[1]);
        let dy = i32::from(self.data[4]) - i32::from(self.data[3]);
        // Native u16 truncation occurs BEFORE division, including spans >255.
        let x = (dx.unsigned_abs().wrapping_shl(8) as u16) / self.data[0] as u16;
        let y = (dy.unsigned_abs().wrapping_shl(8) as u16) / self.data[0] as u16;
        self.data[1] = (if dx < 0 { x | 1 } else { x & !1 }) as i16;
        self.data[2] = (if dy < 0 { y | 1 } else { y & !1 }) as i16;
        self.data[3] = 0;
        self.data[4] = 0;
    }
    pub fn translate_linear(&mut self) -> bool {
        if self.data[0] == 0 {
            return true;
        }
        let vx = self.data[1] as u16;
        let vy = self.data[2] as u16;
        let x = (self.data[3] as u16).wrapping_add(vx);
        let y = (self.data[4] as u16).wrapping_add(vy);
        // x/y are UNSIGNED in AnimTranslateLinear, even when bit15 is set.
        self.x2 = if vx & 1 != 0 {
            -((x >> 8) as i16)
        } else {
            (x >> 8) as i16
        };
        self.y2 = if vy & 1 != 0 {
            -((y >> 8) as i16)
        } else {
            (y >> 8) as i16
        };
        self.data[3] = x as i16;
        self.data[4] = y as i16;
        self.data[0] = self.data[0].wrapping_sub(1);
        false
    }
    pub fn step(&mut self, doing: &mut bool) {
        if !self.in_use {
            return;
        }
        match self.callback {
            Callback::Init => {
                let dest = [self.data[1], self.data[2]];
                self.data[1] = self.x;
                self.data[2] = dest[0];
                self.data[3] = self.y;
                self.data[4] = dest[1];
                self.data[5] = -40;
                self.init_linear();
                self.data[6] = (0x8000 / i32::from(self.data[0])) as i16;
                self.data[7] = 0;
                self.callback = Callback::Arc;
            }
            Callback::Arc => {
                if self.translate_linear() {
                    self.callback = Callback::Block;
                } else {
                    self.data[7] = self.data[7].wrapping_add(self.data[6]);
                    let angle = (self.data[7] >> 8) as u8;
                    let sin = (i32::from(firered_data::trig::sine_table()[usize::from(angle)])
                        * i32::from(self.data[5]))
                        >> 8;
                    self.y2 = self.y2.wrapping_add(sin as i16);
                }
            }
            Callback::Block => {
                self.x = self.x.wrapping_add(self.x2);
                self.y = self.y.wrapping_add(self.y2);
                self.x2 = 0;
                self.y2 = 0;
                self.data[..6].fill(0);
                self.callback = Callback::Block2;
            }
            Callback::Block2 => {
                let dy = self.data[0].wrapping_add(0x800);
                let dx = self.data[1].wrapping_add(0x680);
                self.x2 = self.x2.wrapping_sub(dx >> 8);
                self.y2 = self.y2.wrapping_add(dy >> 8);
                self.data[0] = dy & 0xff;
                self.data[1] = dx & 0xff;
                if i32::from(self.y) + i32::from(self.y2) > 160
                    || i32::from(self.x) + i32::from(self.x2) < -8
                {
                    self.data[0] = 0;
                    self.callback = Callback::SignalEnd;
                    *doing = false;
                }
            }
            Callback::SignalEnd => {
                if self.data[0] == 0 {
                    self.data[0] = -1;
                } else {
                    self.in_use = false;
                }
            }
        }
    }
}

pub(super) struct State {
    pub kind: BallKind,
    pub loaded: bool,
    pub loads: u32,
    pub frees: u32,
    pub doing: bool,
    pub sprite: Option<Sprite>,
    pub drawn: Option<(i32, i32)>,
}
impl State {
    pub fn new(kind: BallKind) -> Self {
        Self {
            kind,
            loaded: false,
            loads: 0,
            frees: 0,
            doing: true,
            sprite: None,
            drawn: None,
        }
    }
    pub fn animate_sprite(&mut self) {
        // Like the other MoveAnim OAM channels, display the preceding upload.
        self.drawn = self.sprite.as_ref().filter(|s| s.in_use).map(|s| {
            (
                i32::from(s.x) + i32::from(s.x2),
                i32::from(s.y) + i32::from(s.y2),
            )
        });
        if let Some(sprite) = &mut self.sprite {
            sprite.step(&mut self.doing);
        }
    }
    pub fn wait_task(&self) -> bool {
        self.sprite
            .as_ref()
            .is_some_and(|s| s.data[0] as u16 != 0xffff)
    }
    pub fn projection(&self) -> serde_json::Value {
        serde_json::json!({"case":5,"doing":self.doing,"loaded":self.loaded,
            "loads":self.loads,"frees":self.frees,"drawn":self.drawn,
            "sprite":self.sprite.as_ref().map(|s|serde_json::json!({
                "x":s.x,"y":s.y,"x2":s.x2,"y2":s.y2,"data":s.data,
                "callback":s.callback.name(),"in_use":s.in_use}))})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn rows() -> impl Iterator<Item = Value> {
        include_str!(
            "../../../../assets/recreation-battle-pp/trainer-ball-motion-native/trace-O2.jsonl"
        )
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
    }
    fn check(sprite: &Sprite, doing: bool, row: &Value) {
        let label = format!(
            "{} case{} frame{} {}",
            row["suite"], row["case"], row["frame"], row["phase"]
        );
        assert_eq!(
            [sprite.x, sprite.y],
            [
                row["xy"][0].as_i64().unwrap() as i16,
                row["xy"][1].as_i64().unwrap() as i16
            ],
            "{label}"
        );
        assert_eq!(
            [sprite.x2, sprite.y2],
            [
                row["xy2"][0].as_i64().unwrap() as i16,
                row["xy2"][1].as_i64().unwrap() as i16
            ],
            "{label}"
        );
        let expected: Vec<i16> = row["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_i64().unwrap() as i16)
            .collect();
        assert_eq!(sprite.data.as_slice(), expected.as_slice(), "{label}");
        assert_eq!(
            sprite.in_use,
            row["sprite_alive"].as_bool().unwrap(),
            "{label}"
        );
        assert_eq!(doing, row["doing"].as_bool().unwrap(), "{label}");
        if row["suite"] == "full-native-u8-coordinate" {
            let callback = match sprite.callback {
                Callback::Init => "Init",
                Callback::Arc => "ArcFlight",
                Callback::Block => "TrainerBallBlock",
                Callback::Block2 => "TrainerBallBlock2",
                Callback::SignalEnd => "SignalEnd",
            };
            assert_eq!(callback, row["callback"].as_str().unwrap(), "{label}");
        }
    }

    #[test]
    fn trainer_ball_original_sprite_and_task_boundaries() {
        let mut state = State::new(BallKind::Poke);
        let mut task = true;
        let mut cases = 0;
        let mut checked = 0;
        for row in rows().filter(|r| r["suite"] == "full-native-u8-coordinate") {
            match row["phase"].as_str().unwrap() {
                "after-original-task-admission" => {
                    cases += 1;
                    state = State::new(BallKind::Poke);
                    state.sprite = Some(Sprite::new([
                        row["target_coord_u8"][0].as_u64().unwrap() as u8,
                        row["target_coord_u8"][1].as_u64().unwrap() as u8,
                    ]));
                    task = true;
                }
                "after-sprite" => state.sprite.as_mut().unwrap().step(&mut state.doing),
                "after-task" => {
                    if task {
                        task = state.wait_task();
                    }
                }
                phase => panic!("unadmitted oracle phase {phase}"),
            }
            check(state.sprite.as_ref().unwrap(), state.doing, &row);
            assert_eq!(task, row["task_active"].as_bool().unwrap());
            checked += 1;
        }
        assert_eq!(cases, 12);
        assert!(
            checked > 1200,
            "all original callbacks, not only a terminal position"
        );
    }

    #[test]
    fn trainer_ball_original_linear_u16_truncation_and_accumulator_wrap() {
        let cases: Value = serde_json::from_str(include_str!(
            "../../../../assets/recreation-battle-pp/trainer-ball-motion-native/cases.json"
        ))
        .unwrap();
        let mut sprite = Sprite::new([200, 40]);
        let mut checked = 0;
        let mut admitted = 0;
        for row in rows().filter(|r| r["suite"] == "declared-linear-boundary") {
            let case = &cases["declared_linear_boundary"][row["case"].as_u64().unwrap() as usize];
            match row["phase"].as_str().unwrap() {
                "before-original-init" => {
                    admitted += 1;
                    sprite = Sprite::new([200, 40]);
                    sprite.x = case["initial_xy"][0].as_i64().unwrap() as i16;
                    sprite.y = case["initial_xy"][1].as_i64().unwrap() as i16;
                    for (i, v) in case["data_before_original_init"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .enumerate()
                    {
                        sprite.data[i] = v.as_i64().unwrap() as i16;
                    }
                }
                "after-original-init" => sprite.init_linear(),
                "before-accumulator-override" => {}
                "declared-accumulator-input" => {
                    for i in 0..2 {
                        sprite.data[3 + i] = case["declared_u16_accumulator_after_original_init"][i]
                            .as_u64()
                            .unwrap() as i16;
                    }
                }
                "after-original-linear" => {
                    sprite.translate_linear();
                }
                "original-linear-done" => assert!(sprite.translate_linear()),
                phase => panic!("unadmitted helper phase {phase}"),
            }
            check(&sprite, true, &row);
            checked += 1;
        }
        assert_eq!(admitted, 7);
        assert!(checked > 100);
    }

    #[test]
    fn trainer_ball_full_special_vm_keeps_impact_and_cleanup_after_controller_release() {
        use super::super::MoveAnim;
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        for kind in [BallKind::Poke, BallKind::Master, BallKind::Ultra] {
            let mut anim = MoveAnim::from_label(db, "Special_BallThrow", true, false, 0).unwrap();
            anim.species = ["PORYGON".into(), "NIDORAN_F".into()];
            anim.bind_trainer_ball(kind);
            let mut rng = firered_data::EncounterRng::from_native_state(0x89ab_cdef);
            let mut controller_release = None;
            let mut actual_alpha = false;
            let mut bg_copy = false;
            let mut actual_ball = false;
            for frame in 1..400 {
                anim.native_special_cb2_shared(&mut rng);
                actual_alpha |= anim.blend_eva == Some(12) && anim.blend_evb == Some(8);
                bg_copy |= anim.mon_bg_task.iter().any(|v| *v);
                actual_ball |= anim.drawn_trainer_ball().is_some_and(|(k, _, _)| k == kind);
                if !anim.trainer_ball_doing() && controller_release.is_none() {
                    assert!(
                        !anim.is_done(),
                        "gDoing clears before the visual task and VM tail"
                    );
                    controller_release = Some(frame);
                }
                if anim.is_done() {
                    break;
                }
            }
            assert!(anim.is_done() && controller_release.is_some());
            assert!(actual_alpha && bg_copy && actual_ball);
            assert!(anim
                .spawn_log
                .iter()
                .any(|s| s.name == "gBasicHitSplatSpriteTemplate"));
            assert!(
                anim.spawn_log.iter().all(|s| !s.default_lifetime),
                "no fixed lifetime replaces a native callback"
            );
            let ball = anim.trainer_ball.as_ref().unwrap();
            assert_eq!((ball.loads, ball.frees, ball.loaded), (1, 1, false));
            assert!(!ball.sprite.as_ref().unwrap().in_use);
            assert!(anim.visual_tasks.is_empty() && anim.sprites.is_empty());
            assert_eq!((anim.blend_eva, anim.blend_evb), (None, None));
            assert!(!anim.mon_bg_task.iter().any(|v| *v));
            assert_eq!((rng.state(), rng.calls()), (0x89ab_cdef, 0));
            assert_eq!(
                anim.sfx_log.iter().map(|s| s.song).collect::<Vec<_>>(),
                vec![
                    i32::from(firered_data::sfx::SE_BALL_THROW),
                    127 // native songs.h: SE_M_DOUBLE_SLAP (SE_W003)
                ]
            );
        }
    }
}
