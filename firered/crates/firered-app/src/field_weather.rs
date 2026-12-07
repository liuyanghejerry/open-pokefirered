//! Deterministic pixel weather for Studio maps. Drawn over world sprites but
//! below darkness, transitions, HUD and dialogue. No battle RNG is consumed.
//! This renderer is not a cycle-accurate reproduction of the ROM weather tasks.
use dotzuki_engine::render::FrameBuffer;

pub fn draw(fb: &mut FrameBuffer, weather: u8, frame: u64) {
    let (w, h) = (240i32, 160i32);
    let t = (frame % 100000) as i32;
    let tint = match weather {
        3 | 5 => Some(([55, 77, 112], 3)),
        9 => Some(([202, 215, 210], 5)),
        8 => Some(([179, 143, 88], 3)),
        11 => Some(([34, 42, 63], 5)),
        12 => Some(([255, 225, 148], 3)),
        _ => None,
    };
    if let Some((color, strength)) = tint {
        for px in fb.data.chunks_exact_mut(4) {
            for channel in 0..3 {
                px[channel] = ((px[channel] as u16 * (16-strength)
                    + color[channel] * strength) / 16) as u8;
            }
        }
    }
    let mut pixel = |x: i32, y: i32, color: [u8; 3]| {
        if x >= 0 && x < w && y >= 0 && y < h {
            let i = (y * w + x) as usize * 4;
            if i + 3 < fb.data.len() { fb.data[i..i+3].copy_from_slice(&color); }
        }
    };
    match weather {
        3 | 5 => for i in 0..48 {
            let x = (i * 83 - t * 2).rem_euclid(w + 12) - 6;
            let y = (i * 47 + t * 5).rem_euclid(h + 14) - 7;
            for n in 0..5 { pixel(x - n/2, y + n, [152, 190, 215]); }
        },
        4 => for i in 0..36 {
            let drift = ((t / 12 + i * 7) % 12 - 6).abs() - 3;
            let x = (i * 67 + drift).rem_euclid(w);
            let y = (i * 43 + t / 2).rem_euclid(h);
            pixel(x, y, [239, 246, 242]);
            if i % 3 == 0 {
                pixel(x+1, y, [199, 220, 226]);
                pixel(x, y+1, [199, 220, 226]);
            }
        },
        8 => for i in 0..70 {
            let x = (i * 43 - t * 4).rem_euclid(w);
            let y = (i * 29 + t / 4).rem_euclid(h);
            pixel(x, y, [191, 162, 101]);
            pixel(x+1, y, [207, 180, 117]);
        },
        9 => {
            // Broad drifting bands, blended instead of opaque streaks.
            for y in 0..h {
                let phase = (y + t/10).rem_euclid(48);
                let strength = (8 - (phase-24).abs()).max(0) as u16;
                if strength == 0 { continue; }
                for x in 0..w {
                    let i=(y*w+x) as usize*4;
                    if i+3 >= fb.data.len() { continue; }
                    for c in 0..3 {
                        fb.data[i+c]=((fb.data[i+c] as u16*(32-strength)+220*strength)/32) as u8;
                    }
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod studio_weather_tests {
    use super::*;
    #[test]
    fn weather_is_deterministic_animated_and_preserves_alpha() {
        let make = || {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), dotzuki_engine::render::Rgba::rgb(0,0,0));
            for px in fb.data.chunks_exact_mut(4) { px.copy_from_slice(&[100,120,140,255]); }
            fb
        };
        for weather in [3,4,8,9] {
            let mut a=make(); let mut b=make(); let mut later=make();
            draw(&mut a,weather,0); draw(&mut b,weather,0); draw(&mut later,weather,30);
            assert_eq!(a.data,b.data);
            assert_ne!(a.data,later.data);
            assert!(a.data.chunks_exact(4).all(|p|p[3]==255));
        }
        for weather in [0,2] {
            let mut a=make();let before=a.data.clone();draw(&mut a,weather,1);
            assert_eq!(a.data,before);
        }
        for weather in [11,12] {
            let mut a=make();let before=a.data.clone();draw(&mut a,weather,1);
            assert_ne!(a.data,before);
        }
    }
}

// Original positive weather gamma tables and palette-bank policy.
// field_weather.c BuildGammaShiftTables / ApplyGammaShift. RGB channels use
// five bits; preview/window banks 13..15 are never shifted.
use dotzuki_engine::render::Rgba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GammaType { Normal, Alternate, Unchanged }
use GammaType::{Normal as N, Alternate as A, Unchanged as U};
const BANKS: [GammaType;32] = [
    N,N,N,N,N,N,N,N,N,N,N,N,N,U,U,U,
    A,N,A,A,A,A,N,N,N,N,A,N,N,N,N,N,
];

/// ApplyGammaShift's idle path also protects the weather sprite palette.
/// ApplyGammaShiftWithBlend only consults sPaletteGammaTypes; it deliberately
/// does not use that alternate override. PreservePaletteInWeather overrides
/// either path with GAMMA_NONE.
pub(crate) fn bank_type(bank:u8, weather_sprite_slot:Option<u8>, preserved:Option<u8>, blending:bool) -> GammaType {
    if preserved==Some(bank) {return U;}
    let ty=BANKS[usize::from(bank.min(31))];
    if !blending && bank>=16 && weather_sprite_slot==Some(bank-16) && ty!=U {A} else {ty}
}

pub(crate) fn target_gamma(weather:&str) -> u8 {
    match weather {
        "WEATHER_RAIN" | "WEATHER_RAIN_THUNDERSTORM" | "WEATHER_DOWNPOUR"
        | "WEATHER_SNOW" | "WEATHER_SHADE" => 3,
        _ => 0,
    }
}

const WEATHER_NAMES: [&str; 15] = ["WEATHER_NONE", "WEATHER_SUNNY_CLOUDS", "WEATHER_SUNNY", "WEATHER_RAIN", "WEATHER_SNOW", "WEATHER_RAIN_THUNDERSTORM", "WEATHER_FOG_HORIZONTAL", "WEATHER_VOLCANIC_ASH", "WEATHER_SANDSTORM", "WEATHER_FOG_DIAGONAL", "WEATHER_UNDERWATER", "WEATHER_SHADE", "WEATHER_DROUGHT", "WEATHER_DOWNPOUR", "WEATHER_UNDERWATER_BUBBLES"];
pub(crate) fn weather_name(code:u8) -> &'static str { WEATHER_NAMES.get(usize::from(code)).copied().unwrap_or("WEATHER_NONE") }
pub(crate) fn weather_code(name:&str) -> u8 { WEATHER_NAMES.iter().position(|&n| n==name).unwrap_or(0) as u8 }

/// FogHorizontal_Main scrolls one pixel on every fourth field callback. Its OBJ
/// covers BG2 and BG3 and sits behind field objects of the same priority.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HorizontalFog {
    ticks: u32,
    origin: Option<(i32, i32)>,
    blending_in: bool,
}

impl HorizontalFog {
    fn new(blending_in: bool) -> Self {
        // InitAll loops Main synchronously. Its setup call and the 23 alternating
        // EVA/EVB updates (four calls each) also advance the horizontal scroll.
        Self {
            ticks: if blending_in { 0 } else { 1 + 23 * 4 },
            origin: None,
            blending_in,
        }
    }
    pub fn update(&mut self, x: i32, y: i32) {
        self.origin.get_or_insert((x, y));
        self.ticks = self.ticks.wrapping_add(1);
    }
    pub fn sample(self, cam_x: i32, cam_y: i32) -> FogPixels {
        let (x, y) = self.origin.unwrap_or((cam_x, cam_y));
        let blend_steps = if self.blending_in {
            self.ticks.saturating_sub(1) / 4
        } else {
            24
        };
        FogPixels {
            x: cam_x - x + (self.ticks.saturating_sub(1) / 4) as i32,
            y: cam_y - y + 40,
            eva: blend_steps.div_ceil(2).min(12) as u16,
            evb: 16 - (blend_steps / 2).min(8) as u16,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FogPixels {
    x: i32,
    y: i32,
    eva: u16,
    evb: u16,
}
impl FogPixels {
    pub fn blend(
        self,
        index: usize,
        bg: &[u8],
        dest: &mut [u8],
        obj_fade: u8,
        fade_color: crate::fade::FadeColor,
    ) {
        let x = (index as i32 % 240 + self.x).rem_euclid(64) as usize;
        let y = (index as i32 / 240 + self.y).rem_euclid(64) as usize;
        let ink = include_bytes!("../../../assets/weather/fog_horizontal.bin")[y * 64 + x] as usize;
        let pal = include_bytes!("../../../assets/weather/default.gbapal");
        let rgb = u16::from_le_bytes([pal[ink * 2], pal[ink * 2 + 1]]);
        let col = |shift: u32| {
            let v = ((rgb >> shift) & 31) as u8;
            (v << 3) | (v >> 2)
        };
        let fog = crate::fade::blend_rgb(
            dotzuki_engine::render::Rgba::rgb(col(0), col(5), col(10)),
            fade_color,
            obj_fade,
        );
        for (i, c) in [fog.r, fog.g, fog.b].into_iter().enumerate() {
            // Imported map RGB bytes are scaled by 255/31. BLDALPHA reads the
            // palette register, so expand its original five bits before mixing.
            let five = bg[i] >> 3;
            let background = (five << 3) | (five >> 2);
            dest[i] = ((u16::from(c) * self.eva + u16::from(background) * self.evb) >> 4).min(255) as u8;
        }
        dest[3] = 255;
    }
}

/// Positive gamma portion of Task_WeatherMain / UpdateWeatherGammaShift.
/// Initial/Continue screen fades use the target immediately; ordinary script
/// changes take one step every 20 weather callbacks (NONE uses delay zero).
#[derive(Clone, Copy, Debug)]
pub(crate) struct GammaClock {
    pub fog: Option<HorizontalFog>,
    index: u8,
    target: u8,
    counter: u8,
    delay: u8,
    changing: bool,
}

impl GammaClock {
    pub(crate) fn settled(weather:u8)->Self {
        let index=target_gamma(weather_name(weather));
        Self {fog:(weather==6).then(||HorizontalFog::new(false)),index,target:index,counter:0,delay:0,changing:false}
    }
    pub(crate) fn request(&mut self,weather:u8) {
        if weather!=6 { self.fog=None; } else { self.fog.get_or_insert_with(||HorizontalFog::new(true)); }
        self.target=target_gamma(weather_name(weather));self.counter=0;
        self.delay=if weather==0 {0} else {20};self.changing=true;
    }
    pub(crate) fn tick(&mut self) {
        if !self.changing {return;}
        if self.index==self.target {self.changing=false;return;}
        self.counter+=1;
        if self.counter>=self.delay {
            self.counter=0;
            if self.index<self.target {self.index+=1;} else {self.index-=1;}
        }
    }
    pub(crate) fn index(self)->u8 {self.index}
}

const fn build_gamma_tables() -> [[[u8; 32]; 19]; 2] {
    let mut result = [[[0u8; 32]; 19]; 2];
    let mut alternate = 0usize;
    while alternate < 2 {
        let mut value = 0usize;
        while value < 32 {
            let mut current = (value as u16) << 8;
            let decrement = if alternate == 0 { current / 16 } else { 0 };
            let mut row = 0usize;
            while row < 3 {
                current -= decrement;
                result[alternate][row][value] = (current >> 8) as u8;
                row += 1;
            }
            let base = current;
            let increment = (0x1f00 - current) >> 4;
            row = 3;
            while row < 19 {
                current += increment;
                if value < 12 {
                    let delta = current - base;
                    if delta > 0 {
                        current -= delta >> 1;
                    }
                }
                let shifted = (current >> 8) as u8;
                result[alternate][row][value] = if shifted > 31 { 31 } else { shifted };
                row += 1;
            }
            value += 1;
        }
        alternate += 1;
    }
    result
}

static GAMMA_TABLES: [[[u8; 32]; 19]; 2] = build_gamma_tables();

#[inline]
fn tables() -> &'static [[[u8;32];19];2] {
    &GAMMA_TABLES
}

pub(crate) fn colour(c:Rgba,ty:GammaType,index:u8) -> Rgba {
    if index==0 || ty==U || (ty==A && index<=3) {return c;}
    let table=&tables()[usize::from(ty==A)][usize::from(index.min(19)-1)];
    let ch=|v:u8| {let n=table[usize::from(v>>3)];(n<<3)|(n>>2)};
    Rgba::new(ch(c.r),ch(c.g),ch(c.b),c.a)
}

#[cfg(test)]
mod native_gamma_tests {
    use super::*;
    fn rgb(word:u16)->Rgba {
        let ch=|shift:u32|{let n=((word>>shift)&31u16) as u8;(n<<3)|(n>>2)};
        Rgba::rgb(ch(0),ch(5),ch(10))
    }
    #[test]
    fn horizontal_fog_scrolls_and_blends_on_field_callbacks() {
        let mut fog = HorizontalFog::new(true);
        fog.update(80, 48);
        let initial = fog.sample(80, 48);
        assert_eq!((initial.x, initial.y, initial.eva, initial.evb), (0, 40, 0, 16));
        for _ in 0..3 { fog.update(80, 48); }
        assert_eq!(fog.sample(80, 48).x, 0);
        fog.update(80, 48);
        let moved = fog.sample(83, 50);
        assert_eq!((moved.x, moved.y, moved.eva, moved.evb), (4, 42, 1, 16));
        for _ in 0..88 { fog.update(80, 48); }
        let full = fog.sample(80, 48);
        assert_eq!((full.x, full.eva, full.evb), (23, 12, 8));
        // White fog over the Tower's (8,13,8) floor colour. The original
        // 8-bit comparison crosses a five-bit boundary on red and blue.
        let mut pixel = [0; 4];
        FogPixels { x: 0, y: 0, eva: 12, evb: 8 }.blend(
            5323, &[65, 106, 65], &mut pixel, 0, crate::fade::FadeColor::Black,
        );
        assert_eq!(pixel, [224, 244, 224, 255]);
        let loaded = HorizontalFog::new(false).sample(0, 0);
        assert_eq!((loaded.x,loaded.eva,loaded.evb), (23,12,8));
    }

    #[test]
    fn weather_gamma_clock_keeps_native_delay_and_none_fast_return() {
        let mut c=GammaClock::settled(2);c.request(11);
        for frame in 1..=60 {c.tick();assert_eq!(c.index(),frame/20);}
        assert!(c.changing);c.tick();assert!(!c.changing);
        c.request(2);
        for frame in 1..=60 {c.tick();assert_eq!(c.index(),3-frame/20);}
        c=GammaClock::settled(11);c.request(0);
        for value in [2,1,0] {c.tick();assert_eq!(c.index(),value);}
        for code in 0..15 {assert_eq!(weather_code(weather_name(code)),code);}
    }

    #[test]
    fn field_weather_gamma_matches_original_all_palette_banks() {
        for (unfaded,faded,index) in [
            (include_bytes!("../../../assets/weather/viridian-unfaded.gbapal").as_slice(),include_bytes!("../../../assets/weather/viridian-faded.gbapal").as_slice(),3),
            (include_bytes!("../../../assets/weather/berry-unfaded.gbapal").as_slice(),include_bytes!("../../../assets/weather/berry-faded.gbapal").as_slice(),3),
            (include_bytes!("../../../assets/weather/pattern-unfaded.gbapal").as_slice(),include_bytes!("../../../assets/weather/pattern-faded.gbapal").as_slice(),0),
            (include_bytes!("../../../assets/weather/liptoo-unfaded.gbapal").as_slice(),include_bytes!("../../../assets/weather/liptoo-faded.gbapal").as_slice(),3),
        ] {
            assert_eq!(unfaded.len(),1024);assert_eq!(faded.len(),1024);
            for i in 0..512 {
                let read=|b:&[u8]|rgb(u16::from_le_bytes([b[i*2],b[i*2+1]]));
                assert_eq!(colour(read(unfaded),bank_type((i/16) as u8,Some(12),None,false),index),read(faded),"original RAM palette bank {} color {}",i/16,i%16);
            }
        }
    }
    #[test]
    fn field_weather_gamma_preserves_ui_player_and_protected_palette_rules() {
        let c=Rgba::new(255,165,82,77);
        for bank in [13,14,15,16,18,19,20,21,26,28] {
            assert_eq!(colour(c,bank_type(bank,Some(12),None,false),3),c);
        }
        assert_eq!(bank_type(28,Some(12),None,true),N,"weather blend omits idle alternate override");
        assert_eq!(bank_type(17,Some(12),Some(17),true),U);
        for bank in [0,1,12,17,22,23,24,25,27,29,30,31] {
            let out=colour(c,bank_type(bank,Some(12),None,false),3);
            assert_eq!([out.r>>3,out.g>>3,out.b>>3],[25,16,8]);assert_eq!(out.a,77);
        }
        for value in 0..32 {for index in 1..=3 {
            assert_eq!(tables()[0][index-1][value],((value*256-(index*(value*256/16)))>>8) as u8);
            assert_eq!(tables()[1][index-1][value],value as u8);
        }}
    }
}
