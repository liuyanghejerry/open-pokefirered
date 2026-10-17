//! Original positive weather gamma tables and palette-bank policy.
//! field_weather.c BuildGammaShiftTables / ApplyGammaShift. RGB channels use
//! five bits; preview/window banks 13..15 are never shifted.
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

/// Positive gamma portion of Task_WeatherMain / UpdateWeatherGammaShift.
/// Initial/Continue screen fades use the target immediately; ordinary script
/// changes take one step every 20 weather callbacks (NONE uses delay zero).
#[derive(Clone, Copy, Debug)]
pub(crate) struct GammaClock { index:u8, target:u8, counter:u8, delay:u8, changing:bool }
impl GammaClock {
    pub(crate) fn settled(weather:u8)->Self {
        let index=target_gamma(weather_name(weather));
        Self {index,target:index,counter:0,delay:0,changing:false}
    }
    pub(crate) fn request(&mut self,weather:u8) {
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

fn tables() -> &'static [[[u8;32];19];2] {
    static TABLE:std::sync::OnceLock<[[[u8;32];19];2]>=std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut result=[[[0;32];19];2];
        for alternate in 0..2 {for value in 0..32 {
            let mut current=(value as u16)<<8;
            let decrement=if alternate==0 {current/16} else {0};
            for row in 0..3 {
                current-=decrement;result[alternate][row][value]=(current>>8) as u8;
            }
            let base=current;let increment=(0x1f00-current)>>4;
            for row in 3..19 {
                current+=increment;
                if value<12 {
                    let delta=current-base;
                    if delta>0 {current-=delta>>1;}
                }
                result[alternate][row][value]=((current>>8) as u8).min(31);
            }
        }}
        result
    })
}

pub(crate) fn colour(c:Rgba,ty:GammaType,index:u8) -> Rgba {
    if index==0 || ty==U || (ty==A && index<=3) {return c;}
    let table=&tables()[usize::from(ty==A)][usize::from(index.min(19)-1)];
    let ch=|v:u8| {let n=table[usize::from(v>>3)];(n<<3)|(n>>2)};
    Rgba::new(ch(c.r),ch(c.g),ch(c.b),c.a)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rgb(word:u16)->Rgba {
        let ch=|shift:u32|{let n=((word>>shift)&31u16) as u8;(n<<3)|(n>>2)};
        Rgba::rgb(ch(0),ch(5),ch(10))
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
