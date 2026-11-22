//! VBlank-published backgrounds, text and OBJ pictures of the NPC trade.
use super::trade_scene::{Moment, Phase, TradeScene};
use super::*;
use crate::ball_anim::{self, BallKind};
use firered_data::ingame_trades::graphics::Art;

type Color = [u8; 3];
const BLACK: Color = [0; 3];
const WHITE: Color = [255; 3];
const BALL_PINK: Color = [255, 181, 247]; // sBallOpenFadeColors[BALL_POKE]
type PaletteMix = (Color, u8);
const UNFADED: PaletteMix = (BLACK, 0);

// LaunchBallFadeMonTask alternates the BG and OBJ palette transfers. Its
// second task writes the monster's own bank on intervening BG updates.
fn ball_bg_white(t: u16) -> u8 {
    let even = t / 2 * 2;
    even.min(38u16.saturating_sub(even)).min(16) as u8
}

fn ball_mon_mix(t: u16) -> PaletteMix {
    if t == 0 || ((24..=40).contains(&t) && t % 2 == 0) {
        (BALL_PINK, 16u16.saturating_sub(t.saturating_sub(24)) as u8)
    } else {
        (WHITE, ball_bg_white(t.saturating_sub(1)))
    }
}

fn halfword(data: &[u8], i: usize) -> u16 {
    let i = i * 2;
    data.get(i..i + 2)
        .map_or(0, |v| u16::from_le_bytes([v[0], v[1]]))
}

fn color(data: &[u8], index: usize) -> Color {
    let value = halfword(data, index);
    [0, 5, 10].map(|shift| {
        let component = ((value >> shift) & 31) as u8;
        component << 3 | component >> 2
    })
}

fn nibble(data: &[u8], tile: usize, x: usize, y: usize) -> usize {
    let byte = data.get(tile * 32 + y * 4 + x / 2).copied().unwrap_or(0);
    usize::from(if x & 1 == 0 { byte & 15 } else { byte >> 4 })
}

fn blend(c: Color, target: Color, coeff: u8) -> Color {
    std::array::from_fn(|i| crate::fade::blend5(c[i], i32::from(target[i] >> 3), coeff))
}

fn screen_fade(fb: &mut FrameBuffer, target: Color, coefficient: u8) {
    fade_rows(fb, 0, target, coefficient);
}

fn fade_rows(fb: &mut FrameBuffer, start_y: u32, target: Color, coefficient: u8) {
    if coefficient == 0 {
        return;
    }
    for y in start_y..160 {
        let row = fb.row_slice_mut(y).unwrap();
        for p in row.chunks_exact_mut(4) {
            let faded = blend([p[0], p[1], p[2]], target, coefficient.min(16));
            p[..3].copy_from_slice(&faded);
        }
    }
}

fn text_map(map: &[u8], x: usize, y: usize) -> (usize, usize, usize, usize) {
    let entry = halfword(map, y / 8 * 32 + x / 8);
    let tx = if entry & 0x400 != 0 {
        7 - (x & 7)
    } else {
        x & 7
    };
    let ty = if entry & 0x800 != 0 {
        7 - (y & 7)
    } else {
        y & 7
    };
    ((entry & 1023) as usize, tx, ty, (entry >> 12) as usize)
}

struct ConsoleArt {
    colors: [[Color; 16]; 4],
    tiles: [Option<&'static [u8]>; firered_data::hatch::TRADE_TILES],
}

impl ConsoleArt {
    fn load() -> Self {
        Self {
            colors: std::array::from_fn(|bank| {
                std::array::from_fn(|i| firered_data::hatch::backdrop_colour(bank, i))
            }),
            tiles: std::array::from_fn(firered_data::hatch::trade_tile),
        }
    }

    fn text(&self, map: &[u8], x: usize, y: usize, white_column: bool) -> Option<Color> {
        let (tile, tx, ty, bank) = text_map(map, x, y);
        let idx = *self.tiles.get(tile)?.as_ref()?.get(ty * 8 + tx)? as usize;
        if idx == 0 {
            return None;
        }
        if bank == 3 {
            return Some(if white_column { [255; 3] } else { BLACK });
        }
        Some(self.colors[bank & 3][idx])
    }

    fn affine(&self, x: i32, y: i32, matrix: i32) -> Color {
        // SetTradeBGAffine passes only the low halfwords of dx/dy to
        // SetGpuReg. The high halves of both BG2 origins still contain -1.
        let origin =
            |center: i32, screen: i32| i32::from((center * 256 - screen * matrix) as u16) - 65536;
        let sx = (origin(64, 120) + x * matrix) >> 8;
        let sy = (origin(92, 80) + y * matrix) >> 8;
        if !(0..128).contains(&sx) || !(0..128).contains(&sy) {
            return BLACK;
        }
        let (sx, sy) = (sx as usize, sy as usize);
        let tile = usize::from(Art::AffineMap.bytes()[sy / 8 * 16 + sx / 8]);
        let idx = usize::from(Art::AffineTiles.bytes()[tile * 64 + (sy & 7) * 8 + (sx & 7)]);
        if idx == 0 || idx >= 64 {
            BLACK
        } else {
            self.colors[idx / 16][idx & 15]
        }
    }
}

#[derive(Clone, Copy)]
struct Obj {
    tiles: Art,
    palette: Art,
    size: (i32, i32),
    center: (i32, i32),
    frame: usize,
    flip: bool,
    scale: (i32, i32),
    white: u8,
    core_flash: Option<usize>,
}

impl Obj {
    fn new(tiles: Art, palette: Art, w: i32, h: i32, x: i32, y: i32) -> Self {
        Self {
            tiles,
            palette,
            size: (w, h),
            center: (x, y),
            frame: 0,
            flip: false,
            scale: (256, 256),
            white: 0,
            core_flash: None,
        }
    }

    fn draw(self, fb: &mut FrameBuffer) {
        self.draw_over(fb, |_, _, _, color| color);
    }

    fn draw_over(self, fb: &mut FrameBuffer, composite: impl Fn(i32, i32, usize, Color) -> Color) {
        let (w, h) = self.size;
        let (px, py) = self.center;
        let (mx, my) = (65536 / self.scale.0.max(1), 65536 / self.scale.1.max(1));
        let sheet = self.tiles.bytes();
        let pal = self.palette.bytes();
        for dy in -h / 2..h / 2 {
            for dx in -w / 2..w / 2 {
                let (mut x, mut y) = ((dx * mx >> 8) + w / 2, (dy * my >> 8) + h / 2);
                if !(0..w).contains(&x) || !(0..h).contains(&y) {
                    continue;
                }
                if self.flip {
                    x = w - 1 - x;
                    y = h - 1 - y;
                }
                let tile =
                    self.frame * (w * h / 64) as usize + ((y / 8) * (w / 8) + x / 8) as usize;
                let i = nibble(sheet, tile, (x & 7) as usize, (y & 7) as usize);
                if i == 0 {
                    continue;
                }
                let mut c = color(pal, i);
                if i == 4 {
                    if let Some(idx) = self.core_flash {
                        c = color(Art::CoreFlashPalette.bytes(), idx);
                    }
                }
                if self.white != 0 {
                    c = blend(c, [255; 3], self.white);
                }
                hatch_put(fb, px + dx, py + dy, composite(px + dx, py + dy, i, c));
            }
        }
    }
}

fn flash(fb: &mut FrameBuffer, age: u16) {
    let mut screen = Obj::new(Art::ScreenTiles, Art::ScreenPalette, 64, 32, 120, 80);
    screen.frame = [0, 1, 2, 3, 2, 1, 0][usize::from(age / 2 % 7)];
    screen.flip = true;
    screen.draw(fb);
}

fn glow(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    age: u16,
    small: bool,
    moving: bool,
    composite: impl Fn(i32, i32, usize, Color) -> Color,
) {
    if moving {
        let mut halo = Obj::new(Art::GlowTiles, Art::LinkPalette, 32, 32, x, y);
        let step = (age + 1) % 10;
        let scale = 256 - 10 * i32::from(step.min(10 - step));
        halo.scale = (scale, scale);
        halo.draw_over(fb, &composite);
    }
    let mut core = Obj::new(Art::CoreTiles, Art::LinkPalette, 16, 32, x, y);
    core.frame = usize::from(small);
    core.flip = true;
    core.core_flash = Some(usize::from((age + 1) % 12));
    core.draw_over(fb, composite);
}

struct Signal {
    colors: &'static [u8],
    bank: usize,
    scroll_y: usize,
}

impl Signal {
    fn at(&self, x: usize, y: usize) -> Color {
        let (tile, tx, ty, _) = text_map(Art::SignalMap.bytes(), x, (y + self.scroll_y) & 511);
        let idx = nibble(Art::SignalTiles.bytes(), tile, tx, ty);
        if idx != 0 && self.bank < 16 {
            color(self.colors, self.bank * 16 + idx)
        } else {
            BLACK
        }
    }

    // BLDALPHA(16, 4). Normalize authored BG and OBJ colors to the expanded
    // BGR555 palette before the emulator's RGB channel blend.
    fn behind(top: Color, bottom: Color) -> Color {
        std::array::from_fn(|i| {
            let v = top[i] >> 3;
            (v << 3 | v >> 2).saturating_add(bottom[i] / 4)
        })
    }
}

fn wireless_bg(fb: &mut FrameBuffer, moment: Moment, now: Moment) {
    use Phase::*;
    let a = moment.age;
    let art = ConsoleArt::load();
    let background = if matches!(
        (moment.phase, now.phase),
        (ZoomOut, SendFlashDelay) | (ReceiveFlash, ZoomIn)
    ) {
        now
    } else {
        moment
    };
    let aff = match background.phase {
        LoadConsole | WaitConsoleFade => Some(32),
        ZoomOut => Some(32768 / (1024 - i32::from(a) * 52).max(128)),
        ZoomIn => Some(32768 / (128 + i32::from(background.age) * 52).min(1024)),
        FadeToPartner | WaitPartnerFade => Some(32),
        _ => None,
    };
    let crossing = matches!(
        moment.phase,
        EnterCrossing
            | WaitCrossingIn
            | CrossingApproach
            | White1
            | White2
            | White3
            | CreatePictures
            | MovePictures
            | CrossingExit
            | LoadArrival
    );
    let window = match now.phase {
        White1 | White2 | White3 | CreatePictures => Some(5 * (now.phase as i32 - White1 as i32)),
        MovePictures => Some((20 + 5 * i32::from(now.age)).min(40)),
        CrossingExit if now.age < 8 => Some(40 - 5 * i32::from(now.age)),
        _ => None,
    };
    let scroll = match moment.phase {
        PanAway => 348 - usize::from(a),
        CreateLeaving => 316,
        TravelOut => 316 - usize::from(a) * 3,
        Offscreen | FadeToCrossing | WaitCrossingFade | FadeArrival | WaitArrivalFade
        | TravelIn => 166,
        PanBack => (166 + usize::from(a) * 3).min(316),
        RemoveGlow | ReceiveSignal | ArrivalDelay => 316,
        CenterConsole => 316 + usize::from(a),
        _ => 348,
    };
    let signals = match moment.phase {
        SendSignal => Some((false, a, 80)),
        PanBack if a >= 10 => Some((true, a - 10, 412 + 3 * usize::from(a))),
        RemoveGlow => Some((true, 41, 565)),
        ReceiveSignal => Some((true, a + 42, 565)),
        _ => None,
    };
    let signal_palette = signals.map(|(inbound, t, sy)| {
        let (i, _) = TradeScene::signal_frame(t);
        let bank = if inbound {
            Art::InboundPalette
        } else {
            Art::OutboundPalette
        };
        Signal {
            bank: i,
            colors: bank.bytes(),
            scroll_y: sy,
        }
    });
    for y in 0..160usize {
        let row = fb.row_slice_mut(y as u32).unwrap();
        for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
            let c = if let Some(matrix) = aff {
                art.affine(x as i32, y as i32, matrix)
            } else if crossing {
                let allowed = window.is_none_or(|w| (120 - w..120 + w).contains(&(x as i32)));
                if allowed {
                    art.text(
                        Art::CloseupMap.bytes(),
                        x,
                        y,
                        window.is_some() && moment.phase != White1,
                    )
                    .unwrap_or(BLACK)
                } else {
                    BLACK
                }
            } else {
                let front = art.text(Art::ConsoleMap.bytes(), x, (y + scroll) & 511, false);
                if let Some(signal) = &signal_palette {
                    let back = signal.at(x, y);
                    front.map_or(back, |top| Signal::behind(top, back))
                } else {
                    front.unwrap_or(BLACK)
                }
            };
            pixel.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    let black = match moment.phase {
        LoadConsole | EnterCrossing | FadeArrival => 16,
        WaitConsoleFade | WaitCrossingIn | WaitArrivalFade => 16u16.saturating_sub(2 * (a + 1)),
        WaitCrossingFade | LoadArrival => (2 * (a + 1)).min(16),
        WaitPartnerFade => ((a + 1) / 2 * 2).min(16),
        _ => 0,
    };
    screen_fade(fb, BLACK, black as u8);
    let obj_black = match moment.phase {
        WaitCrossingFade => (3 * (a / 2)).min(16),
        WaitCrossingIn => 16u16.saturating_sub(3 * (a / 2)),
        _ => black,
    } as u8;
    let composite = |x: i32, y: i32, index: usize, c: Color| {
        let core_reloaded =
            index == 4 && a % 2 == 1 && matches!(moment.phase, WaitCrossingIn | WaitCrossingFade);
        let c = if obj_black != 0 && !core_reloaded {
            blend(c, BLACK, obj_black)
        } else {
            c
        };
        if let Some(signal) = &signal_palette {
            if (0..240).contains(&x)
                && (0..160).contains(&y)
                && art
                    .text(
                        Art::ConsoleMap.bytes(),
                        x as usize,
                        (y as usize + scroll) & 511,
                        false,
                    )
                    .is_none()
            {
                return Signal::behind(c, signal.at(x as usize, y as usize));
            }
        }
        c
    };
    match moment.phase {
        SendFlash | ReceiveFlash => flash(fb, a),
        TravelOut => glow(fb, 120, 80, a, true, true, composite),
        Offscreen => glow(
            fb,
            120,
            80 - 2 * i32::from(a),
            a + 50,
            true,
            true,
            composite,
        ),
        FadeToCrossing | WaitCrossingFade => glow(
            fb,
            120,
            -10,
            95 + a + u16::from(moment.phase == WaitCrossingFade),
            true,
            true,
            composite,
        ),
        WaitCrossingIn | CrossingApproach | White1 | White2 | White3 | CreatePictures
        | MovePictures | CrossingExit => {
            let off = match moment.phase {
                WaitCrossingIn => a,
                CrossingApproach => 18 + a,
                CrossingExit => 30 + a,
                _ => 30,
            };
            let pal = if off < 30 {
                off
            } else if moment.phase == CrossingExit {
                30 + a
            } else {
                30
            };
            glow(
                fb,
                111,
                170 - 3 * i32::from(off),
                pal,
                false,
                false,
                composite,
            );
            glow(
                fb,
                129,
                -10 + 3 * i32::from(off),
                pal,
                false,
                false,
                composite,
            );
        }
        FadeArrival | WaitArrivalFade | TravelIn | PanBack | RemoveGlow => {
            let off = match moment.phase {
                TravelIn => a,
                PanBack | RemoveGlow => 21,
                _ => 0,
            };
            let age = match moment.phase {
                WaitArrivalFade => a + 1,
                TravelIn => a + 19,
                PanBack => a + 40,
                RemoveGlow => 91,
                _ => 0,
            };
            glow(
                fb,
                120,
                -20 + 4 * i32::from(off),
                age,
                true,
                true,
                composite,
            );
        }
        _ => {}
    }
}

fn draw_open_ball(fb: &mut FrameBuffer, y: i32, tile: usize, t: u32, release: u32) {
    // The trade loads the original sheet directly. Its third 16x16 picture
    // is transparent; only the battle loader copies gOpenPokeballGfx there.
    if tile < 2 {
        ball_anim::draw_ball_frame(fb, 120, y, BallKind::Poke, tile);
    }
    for (_, i) in ball_anim::ball_open_particle_order(120, y - 5, t, release) {
        ball_anim::draw_ball_open_particle_mixed(fb, 120, y - 5, BallKind::Poke, i, t, release, 0);
    }
}

fn bounce(fb: &mut FrameBuffer, age: u16, receive: bool) {
    let age = usize::from(age);
    let velocity = Art::BallVelocity.bytes();
    let sum = |range: std::ops::Range<usize>| {
        velocity[range]
            .iter()
            .map(|&v| i32::from(v as i8))
            .sum::<i32>()
    };
    let mut ball = Obj::new(Art::BallTiles, Art::BallPalette, 16, 16, 120, 32);
    if receive {
        ball.center.1 = -8 + 4 * ((age + 1).min(21) as i32);
        if age >= 21 {
            ball.center.1 += sum(22..(age + 2).min(108));
        }
        ball.scale.0 = (96 + 8 * age.saturating_sub(5) as i32).min(256);
        ball.white = 16u8.saturating_sub((age.saturating_sub(1) / 3 * 2).min(16) as u8);
        ball.frame = (age / 3 % 12).min(11);
    } else {
        ball.center.1 += sum(0..(age + 1).min(44));
        if age >= 64 {
            ball.center.1 -= sum(0..(age - 63).min(23));
            ball.scale.0 = (256 - 8 * (age - 63).min(20) as i32).max(96);
        }
        ball.white = if age < 45 {
            0
        } else {
            (3 * (1 + (age - 45) / 2)).min(16) as u8
        };
        ball.frame = if age < 72 { age / 3 % 12 } else { 0 };
    }
    ball.draw(fb);
}

impl FireRedGame {
    pub(super) fn draw_trade_scene(&self, fb: &mut FrameBuffer, scene: &TradeScene) {
        use Phase::*;
        let moment = scene.video;
        let phase = moment.phase;
        let a = moment.age;
        let icons = self.pokedex.preview_icons_ref().unwrap_or(&self.icons);
        let offer = self.party.get(scene.slot);
        let trade = firered_data::ingame_trades::TradeDb::load().get(scene.id);
        let draw_mon = |fb: &mut FrameBuffer,
                        sent: bool,
                        x: i32,
                        y: i32,
                        scale: i32,
                        flip: bool,
                        mix: PaletteMix| {
            let mon = if sent {
                offer.map(|m| (m.species.as_str(), m.personality))
            } else {
                trade.map(|m| (m.species.as_str(), m.personality))
            };
            let Some((species, pid)) = mon else {
                return;
            };
            let Some(art) = icons.front_for(species, pid) else {
                return;
            };
            let matrix = 65536 / scale;
            for dy in -32..32 {
                let sy = (dy * matrix >> 8) + 32;
                if !(0..64).contains(&sy) {
                    continue;
                }
                for dx in -32..32 {
                    let mx = if flip { -matrix } else { matrix };
                    let sx = (dx * mx >> 8) + 32;
                    if !(0..64).contains(&sx) {
                        continue;
                    }
                    let i = ((sy * 64 + sx) * 4) as usize;
                    if art[i + 3] == 0 {
                        continue;
                    }
                    let mut c = [art[i], art[i + 1], art[i + 2]];
                    if mix.1 != 0 {
                        c = blend(c, mix.0, mix.1);
                    }
                    hatch_put(fb, x + dx, y + dy, c);
                }
            }
        };
        let front_y =
            |species: &str| 60 + i32::from(firered_data::battle_bg::mon_coords(species).0.front_y);
        let oy = offer.map_or(60, |m| front_y(&m.species));
        let iy = trade.map_or(60, |m| front_y(&m.species));
        let before = matches!(
            phase,
            Slide | SendMessage | Farewell | Recall | Depart | BeginSendFade | WaitSendFade
        );
        let after = matches!(
            phase,
            LoadPartner
                | WaitPartnerIn
                | DropBall
                | FadeBall
                | Bounce
                | Release
                | ReceivedMessage
                | DelayCry
                | WaitCry
                | TakeCare
                | AfterMessage
                | CheckRibbons
                | Confirmation
                | Commit
                | EndFade
                | WaitEndFade
        );
        if before || after {
            let scroll = if phase == Slide {
                3 * (60 - a.min(60))
            } else {
                0
            };
            draw_trade_shadow_bg(fb, usize::from(scroll));
            let caption = match phase {
                Farewell | Recall if phase == Farewell || a == 0 && scene.outgoing.chars().count() >= 6 => Some(format!(
                    "{} will be\nsent to {}.",
                    scene.outgoing, scene.trainer
                )),
                Recall | Depart | BeginSendFade | WaitSendFade => {
                    Some(format!("Bye-bye, {}!", scene.outgoing))
                }
                DelayCry | WaitCry | TakeCare | AfterMessage if phase != AfterMessage || a == 0 => {
                    Some(format!("{} sent over {}.", scene.trainer, scene.incoming))
                }
                AfterMessage | CheckRibbons | Confirmation | Commit | EndFade | WaitEndFade => {
                    Some(format!("Take good care of {}!", scene.incoming))
                }
                _ => None,
            };
            let since_open = match phase {
                Recall => a.checked_sub(20),
                DelayCry => a.checked_sub(18),
                _ => None,
            };
            let (bg_target, bg_coeff) = if phase == WaitEndFade {
                (BLACK, ((a + 1) / 2 * 2).min(16) as u8)
            } else {
                (WHITE, since_open.map_or(0, ball_bg_white))
            };
            screen_fade(fb, bg_target, bg_coeff);
            match phase {
                Slide | SendMessage | Farewell => {
                    draw_mon(fb, true, 120 - i32::from(scroll), oy, 256, false, UNFADED)
                }
                Recall => {
                    if let Some(t) = since_open {
                        if t < 34 {
                            let step = i32::from(t);
                            let scale = 256 - 2 * step.min(18) - 16 * (step - 18).max(0);
                            let y = if t < 2 {
                                oy
                            } else {
                                60 - (96 * (step - 1) + 255) / 256
                            };
                            draw_mon(fb, true, 120, y, scale, false, ball_mon_mix(t));
                        }
                    } else {
                        draw_mon(fb, true, 120, oy, 256, false, UNFADED);
                    }
                    if a > 0 {
                        let tile = match a {
                            21..=25 | 54..=58 => 1,
                            26..=53 => 2,
                            _ => 0,
                        };
                        draw_open_ball(fb, 32, tile, u32::from(a), 22);
                    }
                }
                Depart => bounce(fb, a, false),
                FadeBall => bounce(fb, 0, true),
                Bounce => bounce(fb, 1 + a, true),
                Release => bounce(fb, 107, true),
                ReceivedMessage | DelayCry => {
                    if let Some(t) = since_open.filter(|&t| t > 0) {
                        let step = i32::from(t - 1);
                        let idx = (4 * (step - 1).max(0)).min(128);
                        let sine = -i32::from(firered_data::trig::sine_table()[idx as usize]) / 8;
                        draw_mon(
                            fb,
                            false,
                            120 + sine,
                            84 + (iy - 84) * idx / 128 + sine,
                            (40 + 18 * step).min(256),
                            false,
                            ball_mon_mix(t),
                        );
                    }
                    let t = since_open.unwrap_or(0);
                    let tile = match t {
                        0 => 0,
                        1..=5 => 1,
                        _ => 2,
                    };
                    draw_open_ball(fb, 84, tile, u32::from(t), 2);
                }
                WaitEndFade => draw_mon(
                    fb,
                    false,
                    120,
                    iy,
                    256,
                    false,
                    (BLACK, (a / 2 * 2).min(16) as u8),
                ),
                WaitCry | TakeCare | AfterMessage | CheckRibbons | Confirmation | Commit
                | EndFade => draw_mon(fb, false, 120, iy, 256, false, UNFADED),
                _ => {}
            }
            if before
                || !matches!(
                    phase,
                    LoadPartner | WaitPartnerIn | DropBall | FadeBall | Bounce | Release
                )
            {
                // BG0 is above the ball particles, including the ones that
                // travel into the message box during the partner release.
                draw_trade_window(fb);
                if let Some(text) = caption {
                    let ink = |n| {
                        let [r, g, b] = firered_data::battle_bg::textbox_color(n);
                        Rgba::rgb(r, g, b)
                    };
                    crate::battle::draw_text_lines(fb, 16, 122, &text, ink(1), ink(6), 16);
                }
                fade_rows(fb, 112, bg_target, bg_coeff);
            }
        } else {
            wireless_bg(fb, moment, scene.now);
            if phase == MovePictures {
                let flip = offer.is_some_and(|mon| !crate::summary::sprites::no_flip(&mon.species));
                draw_mon(fb, true, 40, 180 - 3 * i32::from(a), 256, flip, UNFADED);
                draw_mon(fb, false, 200, -32 + 3 * i32::from(a), 256, false, UNFADED);
            }
        }
        let black = match phase {
            WaitSendFade => ((a + 1) / 2 * 2).min(16),
            LoadPartner => 16,
            WaitPartnerIn => 16u16.saturating_sub((a + 1) / 2 * 2),
            _ => 0,
        };
        if black != 0 {
            screen_fade(fb, BLACK, black as u8);
        }
    }
}
