//! Deterministic pixel weather for Studio maps. Drawn over world sprites but
//! below darkness, transitions, HUD and dialogue. No battle RNG is consumed.
//! This renderer is not a cycle-accurate reproduction of the ROM weather tasks.
use dotzuki_engine::render::FrameBuffer;

pub fn draw(fb: &mut FrameBuffer, weather: u8, frame: u64) {
    let (w, h) = (240i32, 160i32);
    let t = (frame % 100000) as i32;
    let tint = match weather {
        3 | 5 => Some(([55, 77, 112], 3)),
        6 | 9 => Some(([202, 215, 210], 5)),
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
        6 | 9 => {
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
mod tests {
    use super::*;
    #[test]
    fn weather_is_deterministic_animated_and_preserves_alpha() {
        let make = || {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), dotzuki_engine::render::Rgba::rgb(0,0,0));
            for px in fb.data.chunks_exact_mut(4) { px.copy_from_slice(&[100,120,140,255]); }
            fb
        };
        for weather in [3,4,6,8] {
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
