//! Normal item-use presentation, sharing the PSA renderer with TM teaching.
use super::*;
#[path = "medicine_animation_tasks.rs"]
mod parent;
use parent::{Effect as E, Query as Q, Services};

#[derive(Clone, Debug)]
struct Zoom {
    state: u8,
    current: u8,
    target: u8,
    delta: i8,
    timer: u8,
}
#[derive(Clone, Debug, Default)]
struct Item {
    state: u8,
    timer: u8,
    reset: u8,
    bursts: u8,
    suppress: bool,
}
#[derive(Clone, Debug)]
struct Outward {
    age: u8,
    angle: u8,
    radius: i16,
    origin: (i16, i16),
    position: (i16, i16),
}
pub(super) struct Normal {
    parent: parent::Parent,
    target: u8,
    zoom: Option<Zoom>,
    item: Option<Item>,
    affine_age: Option<u8>,
    pub scale: i32,
    dots: Vec<Outward>,
    cant_evolve: bool,
}
impl Normal {
    fn new(friendship: u8) -> Self {
        Self {
            parent: parent::Parent::default(),
            target: match friendship {
                0..=100 => 0,
                101..=150 => 1,
                151..=200 => 2,
                _ => 3,
            },
            zoom: None,
            item: None,
            affine_age: None,
            scale: 256,
            dots: Vec::new(),
            cant_evolve: false,
        }
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"state":self.parent.state,"cleanup":self.parent.cleanup,"cancel_disabled":self.parent.cancel_disabled,"cant_evolve":self.cant_evolve,
            "target":self.target,"zoom":self.zoom.as_ref().map(|z|[z.state,z.current,z.target,z.timer]),
            "item":self.item.as_ref().map(|i|[i.state,i.timer,i.reset,i.bursts]),"scale":self.scale,
            "affine_age":self.affine_age,"dots":self.dots.len()})
    }
    fn children(&mut self, a: &mut Animation, game: &mut FireRedGame) {
        // The item task has priority 2; zoom has priority 4.
        if let Some(mut item) = self.item.take() {
            let mut keep = true;
            match item.state {
                0 => {
                    item.timer += 1;
                    if item.timer > 20 {
                        item.timer = 0;
                        game.sfx.play(187);
                        a.item_visible = true;
                        item.state = 1;
                    }
                }
                1 => {
                    item.timer += 1;
                    if item.timer > 30 {
                        item.timer = 0;
                        self.affine_age = Some(0);
                        a.fade(1 << 17, -2, 0, 12, [31; 3]);
                        item.state = 2;
                        game.sfx.play(218);
                    }
                }
                2 if self.affine_age == Some(10) => {
                    a.item_visible = false;
                    item.reset = 20;
                    item.state = 3;
                }
                3 => {
                    item.timer += 1;
                    if item.timer > item.reset {
                        item.timer = 0;
                        if !item.suppress {
                            let (x, y) = a.item_position();
                            a.blend_mask(1 << 19, 16, [31; 3]);
                            for i in 0..15 {
                                self.dots.push(Outward {
                                    age: 0,
                                    angle: i << 4,
                                    radius: 0,
                                    origin: (x - 4, y - 4),
                                    position: (x - 4, y - 4),
                                });
                            }
                        }
                        if item.bursts == 0 {
                            game.sfx.play(210);
                        }
                        item.bursts += 1;
                        if item.bursts > 2 {
                            item.state = 4;
                        } else {
                            item.reset = 8;
                        }
                    }
                }
                4 if self.dots.is_empty() => keep = false,
                _ => {}
            }
            if keep {
                self.item = Some(item);
            }
        }
        if let Some(mut z) = self.zoom.take() {
            let mut keep = true;
            match z.state {
                0 => {
                    z.current = (z.current as i8 + z.delta) as u8;
                    z.state = 1;
                }
                1 => {
                    game.sfx.play(firered_data::sfx::SE_BALL_TRAY_EXIT);
                    a.closeness = z.current;
                    keep = z.current != z.target;
                    z.timer = 0;
                    z.state = 2;
                }
                _ => {
                    z.timer += 1;
                    if z.timer > 6 {
                        z.state = 0;
                    }
                }
            }
            if keep {
                self.zoom = Some(z);
            }
        }
        // AnimateSprites follows RunTasks. The original affine interpreter
        // applies the duration-8 delta once at entry and seven more times.
        if let Some(age) = &mut self.affine_age {
            if *age == 0 {
                self.scale = SCALES[self.target as usize];
            } else if *age <= 8 {
                self.scale -= [28, 37, 47, 56][self.target as usize];
            }
            *age = (*age + 1).min(10);
        }
        self.dots.retain_mut(|d| {
            if d.age == 16 {
                return false;
            }
            d.age += 1;
            d.angle = d.angle.wrapping_add(7);
            d.radius += 4;
            let sine = firered_data::trig::sine_table();
            d.position = (
                d.origin.0
                    + ((i32::from(d.radius) * i32::from(sine[d.angle.wrapping_add(64) as usize]))
                        >> 8) as i16,
                d.origin.1
                    + ((i32::from(d.radius) * i32::from(sine[d.angle as usize])) >> 8) as i16,
            );
            true
        });
    }
    pub(super) fn draw_dots(&self, a: &Animation, fb: &mut FrameBuffer) {
        for d in &self.dots {
            // ANIMCMD_FRAME(1,4), FRAME(0,4), END retains frame zero.
            let frame = usize::from(d.age <= 4);
            for y in 0..8 {
                for x in 0..8 {
                    let index = DOTS[frame * 64 + y * 8 + x];
                    if index != 0 {
                        put(
                            fb,
                            i32::from(d.position.0) + x as i32 - 4,
                            i32::from(d.position.1) + y as i32 - 4,
                            a.color(palette(DOTS_PAL, index), 19),
                        );
                    }
                }
            }
        }
    }
}
struct Runtime<'a> {
    a: &'a mut Animation,
    n: &'a mut Normal,
    game: &'a mut FireRedGame,
}
impl Services for Runtime<'_> {
    fn query(&mut self, q: Q) -> bool {
        match q {
            Q::InitBusy | Q::Vertical => false,
            Q::Fade => self.a.fade.as_ref().is_some_and(PaletteFade::active),
            Q::Zoom => self.n.zoom.is_some(),
            Q::Item => self.n.item.is_some(),
            Q::Printer => self.a.printer.as_ref().is_some_and(MailMessage::active),
        }
    }
    fn effect(&mut self, e: E) {
        let a = &mut self.a;
        match e {
            E::Init => {
                a.initialized = true;
                a.vblank = false;
                a.closeness = 0;
            }
            E::FadeIn => {
                a.fade(u32::MAX, -1, 16, 0, [0; 3]);
                a.vblank = true;
            }
            E::Zoom(target) => {
                if target != a.closeness {
                    self.n.zoom = Some(Zoom {
                        state: 0,
                        current: a.closeness,
                        target,
                        delta: if target > a.closeness { 1 } else { -1 },
                        timer: 0,
                    });
                }
            }
            E::Item => {
                self.n.item = Some(Item::default());
                self.n.scale = SCALES[self.n.target as usize];
                a.item_visible = false;
            }
            E::Cry => {
                self.game.sfx.cry(
                    a.mon.species_data(),
                    firered_data::cries::CryMode::Normal,
                    0,
                );
            }
            E::Show => {
                a.window = true;
                a.clear();
            }
            E::Print => {
                if self.n.cant_evolve {
                    match MailMessage::special_anim(
                        include_bytes!("../../../assets/evolution_stone_native/Huh.bin").to_vec(),
                        self.game.text_speed, 0, a.printer.as_ref()) {
                        Ok(p) => a.printer = Some(p),
                        Err(e) => a.error = Some(format!("Can't evolve PSA text: {e:?}")),
                    }
                    return;
                }
                let name = self
                    .game
                    .items
                    .iter()
                    .nth(a.item as usize)
                    .map_or(String::new(), |i| self.game.items.display_name(&i.name));
                let mut raw = firered_data::quest_log::text::encode_name(&name);
                raw.pop();
                raw.extend(
                    include_bytes!("../../../assets/medicine_native/WasUsedOn.bin")
                        .iter()
                        .copied()
                        .take_while(|c| *c != 255),
                );
                raw.extend(
                    firered_data::quest_log::text::encode_name(a.mon.display_name())
                        .into_iter()
                        .take_while(|c| *c != 255),
                );
                raw.extend(include_bytes!("../../../assets/medicine_native/Period.bin"));
                match MailMessage::special_anim(raw, self.game.text_speed, 0, a.printer.as_ref()) {
                    Ok(p) => a.printer = Some(p),
                    Err(e) => a.error = Some(format!("Medicine PSA text: {e:?}")),
                }
            }
            E::FadeOut => a.fade(u32::MAX, -1, 0, 16, [0; 3]),
            E::Cancel => {
                if let Some(item) = &mut self.n.item {
                    item.suppress = true;
                }
            }
            E::Black => {
                a.vblank = true;
                a.blend_mask(u32::MAX, 16, [0; 3]);
            }
            E::Return => a.done = Some(true),
        }
    }
}
impl Animation {
    pub(in crate::game) fn medicine(game: &FireRedGame, slot: u8, item: u16) -> Self {
        let mut a = Self::new(game, slot, item, "", None);
        a.normal = Some(Normal::new(a.mon.friendship));
        a.normal_mode = true;
        a.closeness = 0;
        a
    }
    pub(in crate::game) fn cant_evolve(game: &FireRedGame, slot: u8, item: u16) -> Self {
        let mut a = Self::medicine(game, slot, item);
        a.normal.as_mut().unwrap().cant_evolve = true;
        a
    }
    pub(super) fn normal_tick(&mut self, game: &mut FireRedGame, input: &InputState) {
        let mut n = self.normal.take().unwrap();
        let mut p = n.parent.clone();
        let step = if n.cant_evolve { parent::Parent::step_cant_evolve } else { parent::Parent::step };
        step(&mut p,
            input.pressed_mask(),
            input.raw_current(),
            n.target,
            &mut Runtime {
                a: self,
                n: &mut n,
                game,
            },
        );
        n.parent = p;
        n.children(self, game);
        self.normal = Some(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medicine_motion_matches_original_c_zoom_affine_and_spiral_frames() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../assets/medicine_native/motion/frames.json"
        ))
        .unwrap();
        assert_eq!(rows.len(), 1617);
        let mut game = FireRedGame::new("PalletTown").unwrap();
        game.party = vec![Mon::new(&game.pokedex, "RATTATA", 20, &["TACKLE"])];
        for (fixture, attrs) in [[15, 34, 48], [30, 35, 8], [20, 29, 40]]
            .into_iter()
            .enumerate()
        {
            for close in 0..4u8 {
                let mut a = Animation::medicine(&game, 0, 13);
                a.attrs = [32, 32, attrs[2], attrs[0], attrs[1]];
                let mut n = a.normal.take().unwrap();
                n.target = close;
                if close > 0 {
                    n.zoom = Some(Zoom {
                        state: 0,
                        current: 0,
                        target: close,
                        delta: 1,
                        timer: 0,
                    });
                }
                let mut phase = 0;
                for row in rows.iter().filter(|r| r[0] == fixture && r[1] == close) {
                    if phase == 0 && n.zoom.is_none() {
                        phase = 1;
                        n.item = Some(Item::default());
                        n.scale = SCALES[close as usize];
                    } else if phase == 1 && n.item.is_none() {
                        phase = 2;
                        if close > 0 {
                            n.zoom = Some(Zoom {
                                state: 0,
                                current: close,
                                target: 0,
                                delta: -1,
                                timer: 0,
                            });
                        }
                    }
                    n.children(&mut a, &mut game);
                    let val = |i: usize| row[i].as_i64().unwrap();
                    assert_eq!(
                        (
                            phase,
                            a.mon_y() as i64,
                            a.closeness as i64,
                            a.item_visible,
                            n.item.is_some()
                        ),
                        (val(3), val(4), val(5), val(8) != 0, val(9) != 0),
                        "state {row}"
                    );
                    if phase == 1 {
                        assert_eq!(
                            a.item_position(),
                            (val(6) as i16, val(7) as i16),
                            "item position {row}"
                        );
                        assert_eq!(n.scale, val(10) as i32, "scale {row}");
                        if n.affine_age.is_some() {
                            assert_eq!(n.affine_age == Some(10), val(11) != 0, "affine end {row}");
                        }
                    }
                    let mut actual: Vec<_> = n
                        .dots
                        .iter()
                        .map(|d| {
                            [
                                d.position.0,
                                d.position.1,
                                d.age as i16,
                                d.angle as i16,
                                d.radius,
                            ]
                        })
                        .collect();
                    actual.sort();
                    let mut expected: Vec<[i16; 5]> =
                        serde_json::from_value(row[12].clone()).unwrap();
                    expected.sort();
                    assert_eq!(actual, expected, "particles {row}");
                }
            }
        }
    }
}
